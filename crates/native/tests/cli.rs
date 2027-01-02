use std::process::Command;

fn mathnx() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mathnx"))
}

#[test]
fn version_and_help_work() {
    let out = mathnx().arg("--version").output().expect("run mathnx");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("mathnx-cli"));
    let help = mathnx().arg("--help").output().expect("run mathnx help");
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("mathnx verify"));
}

#[test]
fn verify_cli_reports_success_and_json() {
    let out = mathnx()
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
    let list = mathnx()
        .args(["sim", "list", "--json"])
        .output()
        .expect("sim list");
    assert!(list.status.success());
    let models: serde_json::Value = serde_json::from_slice(&list.stdout).expect("catalog json");
    assert_eq!(models.as_array().map(|a| a.len()), Some(20));
    let run = mathnx()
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
    let out = mathnx()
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
