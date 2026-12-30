//! Single build entry point for the Rust + Dioxus edition.
//!
//! Usage (from the repository root):
//!   cargo xtask build          # wasm release + wasm-bindgen + dist/ assets
//!   cargo xtask check-bindgen  # verify wasm-bindgen-cli matches Cargo.lock
//!
//! The wasm-bindgen CLI version is pinned to the `wasm-bindgen` crate version
//! resolved in `Cargo.lock`. Install it with:
//!   cargo install wasm-bindgen-cli --version <version> --locked

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives at the repo root")
        .to_path_buf()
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
/// directory. Deliberately no harness-specific fallbacks.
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
  <title>Lattice · Rust + Dioxus</title>
  <link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='9' fill='%231B2623'/%3E%3Cpath d='M7 22.5C11 22.5 11.5 9.5 16.5 9.5C20.5 9.5 20.5 18 25 18' stroke='%23FBF8F2' stroke-width='2.2' stroke-linecap='round' fill='none'/%3E%3C/svg%3E">
  <link rel="stylesheet" href="/app.css">
</head>
<body>
  <div id="main"></div>
  <noscript>Lattice needs JavaScript/WASM enabled for the Dioxus interface.</noscript>
  <script type="module" src="/boot.js"></script>
</body>
</html>
"#;

const BOOT_JS: &str = r#"import init from '/lattice-web.js';

init().catch((err) => {
  console.error(err);
  const main = document.getElementById('main');
  if (main) main.textContent = 'Failed to load WASM: ' + err;
});
"#;

fn build(root: &Path) -> Result<(), String> {
    let wb = check_bindgen(root)?;
    let cargo: OsString = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));

    println!("[1/5] cargo build lattice-web -> wasm32-unknown-unknown (release)");
    let mut build = Command::new(&cargo);
    build.current_dir(root).args([
        "build",
        "-p",
        "lattice-web",
        "--bin",
        "lattice-web",
        "--target",
        "wasm32-unknown-unknown",
        "--release",
        "--locked",
    ]);
    run_step(&mut build, "cargo build wasm")?;

    let wasm = root.join("target/wasm32-unknown-unknown/release/lattice-web.wasm");
    if !wasm.is_file() {
        return Err(format!("expected wasm artifact at {}", wasm.display()));
    }

    println!("[2/5] wasm-bindgen -> dist/");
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
        .arg("--out-dir")
        .arg("dist")
        .arg("--out-name")
        .arg("lattice-web")
        .arg(&wasm);
    run_step(&mut bindgen, "wasm-bindgen")?;

    println!("[3/5] bundle CSS (tokens → components → app → views) + self-hosted fonts");
    let assets_css = root.join("crates/web/assets");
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

    println!("[5/5] write boot.js + index.html");
    fs::write(dist.join("boot.js"), BOOT_JS).map_err(|e| format!("cannot write boot.js: {e}"))?;
    fs::write(dist.join("index.html"), INDEX_HTML)
        .map_err(|e| format!("cannot write index.html: {e}"))?;

    println!("built: {}", dist.display());
    Ok(())
}

fn main() -> ExitCode {
    let root = workspace_root();
    let command = env::args().nth(1).unwrap_or_else(|| "build".into());
    let result = match command.as_str() {
        "build" => build(&root),
        "check-bindgen" => check_bindgen(&root).map(|_| ()),
        "doctor" => {
            println!("workspace: {}", root.display());
            println!("rustc: {}", env!("CARGO_PKG_VERSION"));
            check_bindgen(&root).map(|_| ())
        }
        other => Err(format!(
            "unknown xtask command '{other}'. Use: build | check-bindgen | doctor"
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
    fn workspace_root_is_repo_root() {
        let root = workspace_root();
        assert!(root.join("Cargo.toml").is_file());
        assert!(root.join("crates/web/Cargo.toml").is_file());
    }
}
