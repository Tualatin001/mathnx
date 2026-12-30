use std::process::Command;

fn lattice() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lattice"))
}

#[test]
fn version_and_help_work() {
    let out = lattice().arg("--version").output().expect("run lattice");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("lattice-cli"));
    let help = lattice().arg("--help").output().expect("run lattice help");
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("lattice verify"));
}

#[test]
fn verify_cli_reports_success_and_json() {
    let out = lattice()
        .args(["verify", "--seeds", "1", "--json"])
        .output()
        .expect("verify");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = serde_json::from_str(&stdout).expect("verify emits JSON");
    assert_eq!(v["ok"], true, "verify failures: {stdout}");
    assert!(v["passed"].as_u64().unwrap_or(0) > 20_000);
}

#[test]
fn sim_list_and_run_are_headless() {
    let list = lattice()
        .args(["sim", "list", "--json"])
        .output()
        .expect("sim list");
    assert!(list.status.success());
    let models: serde_json::Value = serde_json::from_slice(&list.stdout).expect("catalog json");
    assert_eq!(models.as_array().map(|a| a.len()), Some(21));
    let run = lattice()
        .args(["sim", "run", "orrery", "--steps", "5", "--json"])
        .output()
        .expect("sim run");
    assert!(run.status.success());
    let v: serde_json::Value = serde_json::from_slice(&run.stdout).expect("run json");
    assert_eq!(v["model"], "orrery");
    assert!(v["stage_cmds_len"].as_u64().unwrap_or(0) > 0);
}

#[test]
fn quiz_generate_produces_yaml() {
    let out = lattice()
        .args([
            "quiz", "generate", "--topic", "calculus", "--count", "3", "--seed", "cli-test",
        ])
        .output()
        .expect("quiz");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("prompt:"), "{stdout}");
    assert!(stdout.contains("hints:"), "{stdout}");
}
