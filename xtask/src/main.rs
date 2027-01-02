//! MathNX single build/release entry point.
//!
//! Usage (from the repository root):
//!   cargo xtask build             # wasm release + wasm-bindgen --target web --no-typescript + dist assets
//!   cargo xtask test              # cargo test --workspace + headless CLI verification
//!   cargo xtask native            # build native CLI/server/cdylib + run C ABI tests
//!   cargo xtask desktop           # release EGUI desktop app -> dist/desktop + selftest
//!   cargo xtask check-bindgen     # verify wasm-bindgen-cli matches Cargo.lock
//!   cargo xtask check-boundaries  # enforce crate dependency boundaries + pinned workspace deps
//!   cargo xtask wasm-size         # enforce the dist WASM size budget
//!   cargo xtask doctor            # print workspace info and run check-bindgen
//!
//! All commands are pure Rust (std + serde_json) and are the only build path for
//! both local development and CI. There are no shell build scripts.

use serde_json::Value;
use std::collections::{BTreeSet, VecDeque};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Maximum compressed-free release WASM payload accepted by CI.
const WASM_SIZE_BUDGET_BYTES: u64 = 9_000_000;

/// Crates that must stay free of browser/Dioxus dependencies.
const PURE_CRATES: &[&str] = &[
    "mathnx-math",
    "mathnx-gfx",
    "mathnx-sim",
    "mathnx-viz",
    "mathnx-scene",
    "mathnx-content",
    "mathnx-native",
];

/// Crates permitted to depend on the web stack (runtime glue + Dioxus app).
const WEB_ALLOWED_CRATES: &[&str] = &["mathnx-runtime", "mathnx-app"];

/// Web-only crates forbidden in the dependency graph of pure crates.
const WEB_FORBIDDEN: &[&str] = &[
    "wasm-bindgen",
    "wasm-bindgen-futures",
    "web-sys",
    "js-sys",
    "dioxus",
    "gloo-net",
    "gloo-timers",
];

/// Exact dependency versions required by the MathNX workspace policy.
const PINNED_DEPS: &[(&str, &str)] = &[
    ("wasm-bindgen", "0.2.130"),
    ("web-sys", "0.3.107"),
    ("js-sys", "0.3.107"),
    ("dioxus", "0.6.3"),
    ("rustfft", "6.4.1"),
    ("frfft1d", "0.4.0"),
];

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives at the repo root")
        .to_path_buf()
}

fn cargo() -> OsString {
    env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}

/// Read the resolved version of a package from Cargo.lock without pulling in a
/// TOML parser. Cargo.lock is a flat sequence of `[[package]]` tables.
fn lock_version(lock: &str, package: &str) -> Option<String> {
    let mut in_package = false;
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    for line in lock.lines() {
        let line = line.trim();
        if line == "[[package]]" {
            if in_package && name.as_deref() == Some(package) {
                return version;
            }
            in_package = true;
            name = None;
            version = None;
            continue;
        }
        if !in_package {
            continue;
        }
        if let Some(v) = line.strip_prefix("name = \"") {
            name = Some(v.trim_end_matches('"').to_string());
        } else if let Some(v) = line.strip_prefix("version = \"") {
            version = Some(v.trim_end_matches('"').to_string());
        }
    }
    if in_package && name.as_deref() == Some(package) {
        version
    } else {
        None
    }
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Locate wasm-bindgen from an explicit `WASM_BINDGEN`, PATH, or Cargo's bin
/// directory. No harness-specific fallbacks.
fn find_wasm_bindgen() -> Result<PathBuf, String> {
    if let Some(explicit) = env::var_os("WASM_BINDGEN") {
        let path = PathBuf::from(&explicit);
        if is_executable(&path) {
            return Ok(path);
        }
        return Err(format!(
            "WASM_BINDGEN={} is not an executable file",
            path.display()
        ));
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(path_var) = env::var_os("PATH") {
        dirs.extend(env::split_paths(&path_var));
    }
    if let Some(cargo_home) = env::var_os("CARGO_HOME") {
        dirs.push(PathBuf::from(cargo_home).join("bin"));
    } else if let Some(home) = env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".cargo/bin"));
    }
    for dir in dirs {
        let candidate = dir.join(if cfg!(windows) {
            "wasm-bindgen.exe"
        } else {
            "wasm-bindgen"
        });
        if is_executable(&candidate) {
            return Ok(candidate);
        }
    }
    Err("wasm-bindgen CLI not found. Install the pinned version with `cargo install wasm-bindgen-cli --version <version> --locked` or set WASM_BINDGEN=/path/to/wasm-bindgen".into())
}

fn bindgen_version(bin: &Path) -> Result<String, String> {
    let out = Command::new(bin)
        .arg("--version")
        .output()
        .map_err(|e| format!("failed to run {} --version: {e}", bin.display()))?;
    if !out.status.success() {
        return Err(format!(
            "{} --version exited with {}",
            bin.display(),
            out.status
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .last()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("could not parse wasm-bindgen version from {text:?}"))
}

fn expected_bindgen(root: &Path) -> Result<String, String> {
    let lock_path = root.join("Cargo.lock");
    let lock = fs::read_to_string(&lock_path)
        .map_err(|e| format!("cannot read {}: {e}", lock_path.display()))?;
    lock_version(&lock, "wasm-bindgen")
        .ok_or_else(|| "wasm-bindgen is missing from Cargo.lock".to_string())
}

fn check_bindgen(root: &Path) -> Result<PathBuf, String> {
    let expected = expected_bindgen(root)?;
    let bin = find_wasm_bindgen()?;
    let actual = bindgen_version(&bin)?;
    if actual != expected {
        return Err(format!(
            "wasm-bindgen-cli version mismatch: found {actual} at {}, but Cargo.lock pins wasm-bindgen {expected}. Install it with `cargo install wasm-bindgen-cli --version {expected} --locked` (or set WASM_BINDGEN to that binary).",
            bin.display()
        ));
    }
    println!(
        "wasm-bindgen-cli {actual} matches Cargo.lock ({})",
        bin.display()
    );
    Ok(bin)
}

fn run_step(cmd: &mut Command, what: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("failed to start {what}: {e}"))?;
    if !status.success() {
        return Err(format!("{what} failed with {status}"));
    }
    Ok(())
}

fn copy_dir_files(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("cannot create {}: {e}", dst.display()))?;
    let entries = fs::read_dir(src).map_err(|e| format!("cannot read {}: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read entry in {}: {e}", src.display()))?;
        let path = entry.path();
        if path.is_file() {
            let file_name = entry.file_name();
            fs::copy(&path, dst.join(&file_name))
                .map_err(|e| format!("cannot copy {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

const INDEX_HTML: &str = r#"<!doctype html>
<html lang="en" data-theme="paper">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="color-scheme" content="light dark">
  <title>MathNX · Rust + Dioxus</title>
  <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='9' fill='%231B2623'/%3E%3Cpath d='M7 22.5C11 22.5 11.5 9.5 16.5 9.5C20.5 9.5 20.5 18 25 18' stroke='%23FBF8F2' stroke-width='2.2' stroke-linecap='round' fill='none'/%3E%3C/svg%3E">
  <link rel="stylesheet" href="/app.css">
</head>
<body>
  <div id="main"></div>
  <noscript>MathNX needs JavaScript/WASM enabled for the Dioxus interface.</noscript>
  <script type="module" src="/boot.js"></script>
</body>
</html>
"#;

const BOOT_JS: &str = r#"import init from '/mathnx-web.js';

init().catch((err) => {
  console.error(err);
  const main = document.getElementById('main');
  if (main) main.textContent = 'Failed to load WASM: ' + err;
});
"#;

fn build(root: &Path) -> Result<(), String> {
    let wb = check_bindgen(root)?;
    let cargo_bin = cargo();

    println!("[1/5] cargo build mathnx-app/mathnx-web -> wasm32-unknown-unknown (release)");
    let mut build = Command::new(&cargo_bin);
    build.current_dir(root).args([
        "build",
        "-p",
        "mathnx-app",
        "--bin",
        "mathnx-web",
        "--target",
        "wasm32-unknown-unknown",
        "--release",
        "--locked",
    ]);
    run_step(&mut build, "cargo build wasm")?;

    let wasm = root.join("target/wasm32-unknown-unknown/release/mathnx-web.wasm");
    if !wasm.is_file() {
        return Err(format!("expected wasm artifact at {}", wasm.display()));
    }

    println!("[2/5] wasm-bindgen --target web --no-typescript -> dist/");
    let dist = root.join("dist");
    if dist.exists() {
        fs::remove_dir_all(&dist).map_err(|e| format!("cannot clear {}: {e}", dist.display()))?;
    }
    fs::create_dir_all(&dist).map_err(|e| format!("cannot create {}: {e}", dist.display()))?;
    let mut bindgen = Command::new(&wb);
    bindgen
        .current_dir(root)
        .arg("--target")
        .arg("web")
        .arg("--no-typescript")
        .arg("--out-dir")
        .arg("dist")
        .arg("--out-name")
        .arg("mathnx-web")
        .arg(&wasm);
    run_step(&mut bindgen, "wasm-bindgen")?;

    println!("[3/5] bundle CSS from assets/css (single source) + self-hosted fonts");
    let assets_css = root.join("assets/css");
    let mut css_files: Vec<PathBuf> = fs::read_dir(&assets_css)
        .map_err(|e| format!("cannot read {}: {e}", assets_css.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("css"))
        .collect();
    let rank = |name: &str| match name {
        "tokens.css" => 0,
        "components.css" => 1,
        "app.css" => 2,
        _ => 3,
    };
    css_files.sort_by(|a, b| {
        let an = a.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let bn = b.file_name().and_then(|n| n.to_str()).unwrap_or("");
        (rank(an), an.to_string()).cmp(&(rank(bn), bn.to_string()))
    });
    let mut bundled_css = String::new();
    for path in css_files {
        bundled_css.push_str(&format!(
            "/* {} */\n",
            path.file_name().and_then(|n| n.to_str()).unwrap_or("")
        ));
        bundled_css.push_str(
            &fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?,
        );
        bundled_css.push('\n');
    }
    fs::write(dist.join("app.css"), bundled_css)
        .map_err(|e| format!("cannot write app.css: {e}"))?;
    copy_dir_files(&root.join("assets/fonts"), &dist.join("fonts"))?;

    println!("[4/5] write boot.js + index.html");
    fs::write(dist.join("boot.js"), BOOT_JS).map_err(|e| format!("cannot write boot.js: {e}"))?;
    fs::write(dist.join("index.html"), INDEX_HTML)
        .map_err(|e| format!("cannot write index.html: {e}"))?;

    println!("[5/5] verify servable dist artifacts");
    for required in [
        "index.html",
        "boot.js",
        "app.css",
        "mathnx-web.js",
        "mathnx-web_bg.wasm",
    ] {
        let path = dist.join(required);
        let meta = fs::metadata(&path)
            .map_err(|e| format!("missing dist artifact {}: {e}", path.display()))?;
        if meta.len() == 0 {
            return Err(format!("empty dist artifact {}", path.display()));
        }
    }
    println!("built: {}", dist.display());
    Ok(())
}

/// Validate the exact workspace pins in the resolved lockfile and manifest.
fn check_pins(root: &Path) -> Result<(), String> {
    let manifest = fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|e| format!("cannot read workspace Cargo.toml: {e}"))?;
    for (name, version) in PINNED_DEPS {
        let expected = format!("{name} = \"={version}\"");
        if !manifest.contains(&expected) {
            return Err(format!(
                "workspace dependency {name} must be exact-pinned as `{expected}` in Cargo.toml"
            ));
        }
    }
    Ok(())
}

fn metadata(root: &Path) -> Result<Value, String> {
    let out = Command::new(cargo())
        .current_dir(root)
        .args(["metadata", "--locked", "--format-version", "1"])
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("invalid cargo metadata JSON: {e}"))
}

fn check_boundaries(root: &Path) -> Result<(), String> {
    check_pins(root)?;
    let meta = metadata(root)?;
    let packages = meta["packages"]
        .as_array()
        .ok_or("metadata.packages missing")?;
    let nodes = meta["resolve"]["nodes"]
        .as_array()
        .ok_or("metadata.resolve.nodes missing")?;
    let workspace_ids: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .ok_or("metadata.workspace_members missing")?
        .iter()
        .filter_map(Value::as_str)
        .collect();

    let mut name_by_id = std::collections::BTreeMap::new();
    let mut version_by_name = std::collections::BTreeMap::new();
    let mut id_by_name = std::collections::BTreeMap::new();
    for pkg in packages {
        let id = pkg["id"].as_str().ok_or("package.id missing")?;
        let name = pkg["name"].as_str().ok_or("package.name missing")?;
        let version = pkg["version"].as_str().ok_or("package.version missing")?;
        name_by_id.insert(id, name);
        version_by_name.insert(name, version);
        id_by_name.insert(name, id);
    }
    let workspace_packages: BTreeSet<&str> = workspace_ids
        .iter()
        .filter_map(|id| name_by_id.get(*id).copied())
        .collect();
    let expected: BTreeSet<&str> = [
        "mathnx-math",
        "mathnx-gfx",
        "mathnx-sim",
        "mathnx-viz",
        "mathnx-scene",
        "mathnx-runtime",
        "mathnx-app",
        "mathnx-native",
        "mathnx-content",
        "mathnx-desktop",
        "xtask",
    ]
    .into_iter()
    .collect();
    for required in &expected {
        if !workspace_packages.contains(required) {
            return Err(format!("workspace is missing required crate `{required}`"));
        }
    }
    if workspace_packages != expected {
        return Err(format!(
            "workspace members changed: unexpected {:?}",
            workspace_packages.difference(&expected).collect::<Vec<_>>()
        ));
    }
    // Resolved lock versions for the pinned web/math stack.
    for (name, wanted) in PINNED_DEPS {
        match version_by_name.get(name) {
            Some(actual) if **actual == **wanted => {}
            Some(actual) => {
                return Err(format!(
                    "resolved {name} is {actual}, expected exact pin {wanted}"
                ))
            }
            None => {
                // Some optional deps may not appear if no crate uses them; the
                // required web/math stack must always resolve.
                return Err(format!(
                    "pinned dependency {name} is missing from Cargo.lock"
                ));
            }
        }
    }

    let node_by_id: std::collections::BTreeMap<&str, &Value> = nodes
        .iter()
        .filter_map(|n| n["id"].as_str().map(|id| (id, n)))
        .collect();

    let normal_deps = |id: &str| -> Vec<String> {
        let mut out = Vec::new();
        let Some(node) = node_by_id.get(id) else {
            return out;
        };
        let Some(deps) = node["deps"].as_array() else {
            return out;
        };
        for dep in deps {
            let Some(pkg) = dep["pkg"].as_str() else {
                continue;
            };
            // Cargo encodes normal dependencies as null `kind` (older/newer
            // metadata) or "normal"; dev-only edges are excluded from the
            // product graph, while build edges are included.
            let mut has_non_dev = false;
            if let Some(ks) = dep["dep_kinds"].as_array() {
                for k in ks {
                    let kind = k.get("kind");
                    let is_null = kind.map(|v| v.is_null()).unwrap_or(true);
                    let kind_str = kind.and_then(Value::as_str);
                    if is_null || kind_str == Some("normal") || kind_str == Some("build") {
                        has_non_dev = true;
                    }
                }
            }
            if !has_non_dev {
                continue;
            }
            if let Some(name) = name_by_id.get(pkg) {
                out.push((*name).to_string());
            }
        }
        out
    };

    let mut forbidden_edges = Vec::new();
    for crate_name in PURE_CRATES {
        let Some(root_id) = id_by_name.get(crate_name) else {
            return Err(format!("missing workspace crate {crate_name}"));
        };
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((*root_id, vec![(*crate_name).to_string()]));
        while let Some((id, path)) = queue.pop_front() {
            if !seen.insert(id) {
                continue;
            }
            for dep in normal_deps(id) {
                let mut next_path = path.clone();
                next_path.push(dep.clone());
                let is_web = WEB_FORBIDDEN
                    .iter()
                    .any(|f| dep == *f || dep.starts_with(&format!("{f}-")));
                if is_web {
                    forbidden_edges.push(next_path.join(" -> "));
                    continue;
                }
                if let Some(dep_id) = id_by_name.get(dep.as_str()) {
                    queue.push_back((*dep_id, next_path));
                }
            }
        }
    }
    if !forbidden_edges.is_empty() {
        return Err(format!(
            "dependency boundary violation (web/Dioxus crates leaked into pure crates):\n  {}",
            forbidden_edges.join("\n  ")
        ));
    }

    // Native crate must never depend on the web app (or browser stack) either.
    let native_id = id_by_name
        .get("mathnx-native")
        .ok_or("missing mathnx-native")?;
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(*native_id);
    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        for dep in normal_deps(id) {
            if dep == "mathnx-app" || WEB_FORBIDDEN.iter().any(|f| dep == *f) {
                return Err(format!(
                    "mathnx-native must not depend on web crate `{dep}`"
                ));
            }
            if let Some(dep_id) = id_by_name.get(dep.as_str()) {
                queue.push_back(*dep_id);
            }
        }
    }

    // Asset single-source + no duplicate shell build scripts.
    if root.join("crates/app/assets").exists() {
        return Err("crates/app/assets must not exist: assets/css is the single CSS source".into());
    }
    if !root.join("assets/css/tokens.css").is_file() || !root.join("assets/fonts").is_dir() {
        return Err("missing canonical assets/css or assets/fonts".into());
    }
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("sh") {
            return Err(format!(
                "unexpected shell build script {}: use cargo xtask instead",
                path.display()
            ));
        }
    }

    println!(
        "dependency boundaries OK: pure crates [{}] are web-free; web-capable [{}]; pins verified",
        PURE_CRATES.join(", "),
        WEB_ALLOWED_CRATES.join(", ")
    );
    Ok(())
}

fn wasm_size(root: &Path) -> Result<(), String> {
    let path = root.join("dist/mathnx-web_bg.wasm");
    let meta = fs::metadata(&path).map_err(|e| {
        format!(
            "missing {} ({e}); run `cargo xtask build` first",
            path.display()
        )
    })?;
    let size = meta.len();
    println!(
        "WASM size: {:.2} MB ({} bytes) / budget {:.2} MB ({} bytes)",
        size as f64 / 1_048_576.0,
        size,
        WASM_SIZE_BUDGET_BYTES as f64 / 1_048_576.0,
        WASM_SIZE_BUDGET_BYTES
    );
    if size > WASM_SIZE_BUDGET_BYTES {
        return Err(format!(
            "WASM size budget exceeded: {size} > {WASM_SIZE_BUDGET_BYTES} bytes"
        ));
    }
    Ok(())
}

fn run_cargo(root: &Path, args: &[&str], what: &str) -> Result<(), String> {
    let mut cmd = Command::new(cargo());
    cmd.current_dir(root).args(args);
    run_step(&mut cmd, what)
}

fn test(root: &Path) -> Result<(), String> {
    run_cargo(
        root,
        &["test", "--workspace", "--locked"],
        "cargo test --workspace",
    )?;
    run_cargo(
        root,
        &[
            "run",
            "-p",
            "mathnx-native",
            "--bin",
            "mathnx",
            "--locked",
            "--",
            "verify",
            "--seeds",
            "2",
        ],
        "headless mathnx verify",
    )
}

fn native(root: &Path) -> Result<(), String> {
    run_cargo(
        root,
        &["build", "-p", "mathnx-native", "--locked"],
        "native build (CLI + server + cdylib)",
    )?;
    run_cargo(
        root,
        &["test", "-p", "mathnx-native", "--test", "abi", "--locked"],
        "native ABI tests",
    )
}

fn desktop(root: &Path) -> Result<(), String> {
    run_cargo(
        root,
        &["build", "--release", "-p", "mathnx-desktop", "--locked"],
        "desktop release build (EGUI)",
    )?;
    let exe = if cfg!(windows) {
        "mathnx-desktop.exe"
    } else {
        "mathnx-desktop"
    };
    let built = root.join("target/release").join(exe);
    let dist_dir = root.join("dist/desktop");
    fs::create_dir_all(&dist_dir)
        .map_err(|e| format!("cannot create {}: {e}", dist_dir.display()))?;
    let out = dist_dir.join(exe);
    fs::copy(&built, &out)
        .map_err(|e| format!("cannot copy {} -> {}: {e}", built.display(), out.display()))?;
    let mut selftest = Command::new(&out);
    selftest.arg("--selftest");
    run_step(&mut selftest, "desktop release selftest")?;
    println!("desktop release app: {}", out.display());
    Ok(())
}

fn main() -> ExitCode {
    let root = workspace_root();
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "build".into());
    let result = match command.as_str() {
        "build" => build(&root),
        "test" => test(&root),
        "check-bindgen" => check_bindgen(&root).map(|_| ()),
        "native" => native(&root),
        "desktop" => desktop(&root),
        "check-boundaries" => check_boundaries(&root),
        "wasm-size" => wasm_size(&root),
        "doctor" => {
            println!("workspace: {}", root.display());
            println!("rustc: 1.100.1 (pinned via rust-toolchain.toml)");
            check_bindgen(&root).map(|_| ())
        }
        "help" | "--help" | "-h" => {
            println!(
                "usage: cargo xtask <build|test|native|desktop|check-bindgen|check-boundaries|wasm-size|doctor>"
            );
            Ok(())
        }
        other => Err(format!(
            "unknown xtask command '{other}'. Use: build | test | native | desktop | check-bindgen | check-boundaries | wasm-size | doctor"
        )),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_versions_from_lockfile() {
        let lock = r#"
version = 3

[[package]]
name = "foo"
version = "1.2.3"

[[package]]
name = "wasm-bindgen"
version = "0.2.130"
"#;
        assert_eq!(lock_version(lock, "foo").as_deref(), Some("1.2.3"));
        assert_eq!(
            lock_version(lock, "wasm-bindgen").as_deref(),
            Some("0.2.130")
        );
        assert_eq!(lock_version(lock, "missing"), None);
    }

    #[test]
    fn workspace_root_layout_is_mathnx() {
        let root = workspace_root();
        assert!(root.join("Cargo.toml").is_file());
        for crate_name in [
            "math", "gfx", "sim", "viz", "scene", "runtime", "app", "native", "content",
        ] {
            assert!(
                root.join(format!("crates/{crate_name}/Cargo.toml"))
                    .is_file(),
                "missing crates/{crate_name}"
            );
        }
        assert!(root.join("assets/css/tokens.css").is_file());
        assert!(root.join("assets/fonts").is_dir());
    }

    #[test]
    fn pins_are_exact_in_manifest() {
        check_pins(&workspace_root()).expect("workspace pins");
    }
}
