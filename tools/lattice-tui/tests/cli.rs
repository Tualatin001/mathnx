//! End-to-end checks through the real `lattice` binary: every exercise bank,
//! generator, grader and data-modding path is exercised headlessly.

use serde_json::Value;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn tmp_path(tag: &str) -> PathBuf {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("lattice-it-{tag}-{}-{n}-{seq}", std::process::id()))
}

fn lattice(args: &[&str], stdin: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_lattice"));
    cmd.args(args);
    cmd.env_remove("LATTICE_DATA");
    cmd.env_remove("LATTICE_STATE");
    cmd.env_remove("NO_COLOR");
    if let Some(input) = stdin {
        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        let mut child = cmd.spawn().expect("spawn lattice");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    } else {
        cmd.stdin(Stdio::null());
        cmd.output().expect("run lattice")
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn json(out: &Output) -> Value {
    serde_json::from_str(&stdout(out))
        .unwrap_or_else(|e| panic!("bad JSON ({e}):\n{}\nstderr:\n{}", stdout(out), stderr(out)))
}

#[test]
fn help_and_blitz_list() {
    let h = lattice(&["--help"], None);
    assert!(h.status.success());
    let text = stdout(&h);
    for needle in ["blitz", "exams", "labs", "data", "selftest", "tui"] {
        assert!(text.contains(needle), "help missing {needle}");
    }
    let out = lattice(&["blitz", "list", "--json"], None);
    assert!(out.status.success(), "{}", stderr(&out));
    let v = json(&out);
    let modes: Vec<&str> = v["modes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        modes,
        [
            "gauss",
            "det",
            "products",
            "gauntlet",
            "trig",
            "complex",
            "quaternion",
            "geometry",
            "graphs"
        ]
    );
}

#[test]
fn blitz_tasks_are_deterministic_and_checkable() {
    for (mode, level, seed) in [
        ("gauss", "2", "11"),
        ("quaternion", "1", "7"),
        ("graphs", "3", "5"),
        ("trig", "2", "3"),
        ("complex", "2", "4"),
        ("geometry", "3", "8"),
        ("products", "2", "6"),
    ] {
        let a = lattice(
            &[
                "blitz",
                "task",
                mode,
                "--level",
                level,
                "--seed",
                seed,
                "--json",
                "--show-answer",
            ],
            None,
        );
        assert!(a.status.success(), "{mode}: {}", stderr(&a));
        let va = json(&a);
        let b = lattice(
            &[
                "blitz",
                "task",
                mode,
                "--level",
                level,
                "--seed",
                seed,
                "--json",
                "--show-answer",
            ],
            None,
        );
        assert_eq!(
            va,
            json(&b),
            "{mode}: generator must be deterministic for a seed"
        );
        let expected: Vec<String> = va["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap().to_string())
            .collect();
        assert!(!expected.is_empty());
        assert!(!va["explanation"].as_str().unwrap().is_empty());
        assert!(!va["hint"].as_str().unwrap().is_empty());
        let answer = expected.join(" ");
        let ok = lattice(
            &[
                "blitz", "check", mode, "--level", level, "--seed", seed, "--answer", &answer,
                "--json",
            ],
            None,
        );
        assert!(
            ok.status.success(),
            "{mode}: expected answer rejected:\n{}\n{}",
            stdout(&ok),
            stderr(&ok)
        );
        assert_eq!(json(&ok)["correct"], Value::Bool(true));
        let wrong_ans: Vec<String> = va["expected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| (x.as_i64().unwrap() + 1).to_string())
            .collect();
        let bad = lattice(
            &[
                "blitz",
                "check",
                mode,
                "--level",
                level,
                "--seed",
                seed,
                "--answer",
                &wrong_ans.join(" "),
            ],
            None,
        );
        assert_eq!(
            bad.status.code(),
            Some(1),
            "{mode}: wrong answer should exit 1"
        );
        assert!(stdout(&bad).contains("Not quite"));
        // Task without --show-answer must not expose the answer fields.
        let plain = lattice(
            &[
                "blitz", "task", mode, "--level", level, "--seed", seed, "--json",
            ],
            None,
        );
        let vp = json(&plain);
        assert!(vp.get("expected").is_none() && vp.get("explanation").is_none());
        assert!(vp.get("instruction").is_some());
    }
}

#[test]
fn blitz_sim_runs_the_engine_with_a_miss_and_retry() {
    let out = lattice(
        &[
            "blitz",
            "sim",
            "complex",
            "--runs",
            "2",
            "--tasks",
            "6",
            "--seed",
            "4",
            "--with-miss",
            "--json",
        ],
        None,
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let v = json(&out);
    assert_eq!(v["totals"]["solved"], 12);
    assert_eq!(
        v["totals"]["attempts"], 14,
        "one miss per run adds 2 submissions"
    );
    let summaries = v["summaries"].as_array().unwrap();
    assert_eq!(summaries.len(), 2);
    for s in summaries {
        assert_eq!(s["solved"], 6);
        assert_eq!(s["attempts"], 7);
        assert_eq!(s["first_try_solved"], 5);
    }
    let empty = lattice(
        &["blitz", "play", "det", "--json", "--no-save", "--seed", "1"],
        Some(""),
    );
    assert!(empty.status.success(), "{}", stderr(&empty));
    let text = stdout(&empty);
    assert!(text.contains("\"event\":\"start\""));
    assert!(text.contains("\"event\":\"summary\""));
}

#[test]
fn exams_list_show_check_and_grade() {
    let list = lattice(&["exams", "list", "--json"], None);
    assert!(list.status.success());
    let v = json(&list);
    let exams = v["exams"].as_array().unwrap();
    assert_eq!(exams.len(), 7);
    let total_q: u64 = exams
        .iter()
        .map(|e| e["question_count"].as_u64().unwrap())
        .sum();
    assert_eq!(total_q, 56);

    let show = lattice(&["exams", "show", "linear-algebra-midterm", "--json"], None);
    assert!(show.status.success());
    let pub_exam = json(&show);
    assert!(pub_exam["questions"].as_array().unwrap().len() == 8);
    assert!(
        pub_exam["questions"][0].get("answer").is_none(),
        "public exam must not leak answers"
    );
    let full = lattice(
        &[
            "exams",
            "show",
            "linear-algebra-midterm",
            "--json",
            "--full",
        ],
        None,
    );
    assert!(full.status.success());
    assert!(
        json(&full)["questions"][0].get("answer").is_some(),
        "--full exposes answers for modding"
    );

    // Piped stdin answer works without browser/intermediary.
    let ok = lattice(
        &["exams", "check", "linear-algebra-midterm", "la1"],
        Some("3\n"),
    );
    assert!(
        ok.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&ok),
        stderr(&ok)
    );
    assert!(stdout(&ok).contains("Correct"));
    let bad = lattice(
        &["exams", "check", "linear-algebra-midterm", "la1"],
        Some("5\n"),
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(stdout(&bad).contains("Not quite"));
    let choice = lattice(
        &[
            "exams",
            "check",
            "linear-algebra-midterm",
            "la7",
            "b",
            "--json",
        ],
        None,
    );
    assert!(choice.status.success());
    assert_eq!(json(&choice)["correct"], Value::Bool(true));

    // Grade a full paper from a JSON answer map.
    let answers =
        r#"{"la1":"3","la2":"2","la3":"18","la4":"40","la5":"-4","la6":"-8","la7":"B","la8":"5"}"#;
    let graded = lattice(
        &[
            "exams",
            "grade",
            "linear-algebra-midterm",
            "--answers",
            "-",
            "--elapsed",
            "120",
            "--json",
        ],
        Some(answers),
    );
    assert!(graded.status.success(), "{}", stderr(&graded));
    let rep = json(&graded);
    assert_eq!(rep["correct_count"], 8);
    assert_eq!(rep["score_pct"], 100.0);
    // qid=answer lines work too, and one wrong answer lowers the score.
    let lines = "la1=3\nla2=2\nla3=18\nla4=40\nla5=-4\nla6=-8\nla7=A\nla8=5\n";
    let partial = lattice(
        &[
            "exams",
            "grade",
            "linear-algebra-midterm",
            "--answers",
            "-",
            "--json",
        ],
        Some(lines),
    );
    assert!(partial.status.success());
    let rep2 = json(&partial);
    assert_eq!(rep2["correct_count"], 7);
    assert_eq!(rep2["answered_count"], 8);
}

#[test]
fn labs_check_play_and_progress() {
    let list = lattice(&["labs", "list", "--json"], None);
    assert!(list.status.success());
    let v = json(&list);
    let labs = v["labs"].as_array().unwrap();
    assert_eq!(labs.len(), 7);
    let drills: u64 = labs.iter().map(|l| l["drills"].as_u64().unwrap()).sum();
    assert_eq!(drills, 161);

    let ok = lattice(
        &["labs", "check", "graphs", "graphs-euler-1", "6", "--json"],
        None,
    );
    assert!(ok.status.success());
    assert_eq!(json(&ok)["correct"], Value::Bool(true));
    let ok_vec = lattice(
        &[
            "labs",
            "check",
            "quaternion",
            "quaternion-rotation-1",
            "0",
            "1",
            "0",
        ],
        None,
    );
    assert!(ok_vec.status.success());
    let wrong = lattice(&["labs", "check", "graphs", "graphs-euler-1", "7"], None);
    assert_eq!(wrong.status.code(), Some(1));
    assert!(stdout(&wrong).contains("Hint:"));

    // Play two choice drills: wrong then right (+5), then first-try right (+10).
    let state = tmp_path("state.json");
    let state_s = state.to_str().unwrap();
    let play = lattice(
        &[
            "--state",
            state_s,
            "labs",
            "play",
            "trig",
            "--category",
            "identity",
            "--limit",
            "2",
        ],
        Some("b\nA\nB\n"),
    );
    assert!(
        play.status.success(),
        "{}\n{}",
        stdout(&play),
        stderr(&play)
    );
    let text = stdout(&play);
    assert!(
        text.contains("Not quite"),
        "first miss should show a hint:\n{text}"
    );
    assert!(
        text.contains("Solved 2 · first-try 1 · submissions 3 · XP +15"),
        "unexpected play summary:\n{text}"
    );
    assert!(text.contains("Saved to"));

    let stats = lattice(&["--state", state_s, "stats", "--json"], None);
    assert!(stats.status.success());
    let sv = json(&stats);
    assert_eq!(sv["progress"]["xp"], 15);
    assert_eq!(sv["progress"]["daily_xp"], 15);
    assert_eq!(sv["progress"]["modes"]["lab:trig"]["solved"], 2);
    assert_eq!(sv["progress"]["modes"]["lab:trig"]["attempts"], 3);

    let reset_bad = lattice(&["--state", state_s, "reset"], None);
    assert!(!reset_bad.status.success());
    let reset = lattice(&["--state", state_s, "reset", "--yes", "--json"], None);
    assert!(reset.status.success());
    let stats2 = lattice(&["--state", state_s, "stats", "--json"], None);
    assert_eq!(json(&stats2)["progress"]["xp"], 0);
    let _ = std::fs::remove_file(&state);
}

#[test]
fn data_init_override_and_validation() {
    let dir = tmp_path("data");
    let dir_s = dir.to_str().unwrap();
    let init = lattice(&["data", "init", dir_s, "--json"], None);
    assert!(init.status.success(), "{}", stderr(&init));
    for f in ["exams.yaml", "labs.yaml", "playbooks.yaml"] {
        assert!(dir.join(f).is_file(), "missing {f}");
    }
    let val = lattice(&["--data", dir_s, "data", "validate"], None);
    assert!(val.status.success(), "{}", stderr(&val));
    assert!(stdout(&val).contains("OK"));
    let path = lattice(&["--data", dir_s, "data", "path"], None);
    assert_eq!(stdout(&path).trim(), dir_s);

    // Edit a lab title: the custom data directory must override the embedded bank.
    let labs_path = dir.join("labs.yaml");
    let labs_raw = std::fs::read_to_string(&labs_path).unwrap();
    assert!(labs_raw.contains("title: Trig Lab"));
    std::fs::write(
        &labs_path,
        labs_raw.replace("title: Trig Lab", "title: Custom Trig"),
    )
    .unwrap();
    let list = lattice(&["--data", dir_s, "labs", "list", "--json"], None);
    assert!(list.status.success());
    assert_eq!(json(&list)["labs"][0]["title"], "Custom Trig");
    let shown = lattice(
        &["--data", dir_s, "data", "show", "labs", "--id", "trig"],
        None,
    );
    assert!(shown.status.success());
    assert_eq!(json(&shown)["title"], "Custom Trig");

    // Removing one file falls back to the embedded copy.
    std::fs::remove_file(dir.join("playbooks.yaml")).unwrap();
    let val2 = lattice(&["--data", dir_s, "data", "validate"], None);
    assert!(
        val2.status.success(),
        "partial override should fall back per file: {}",
        stderr(&val2)
    );

    // Invalid data produces a readable failure, not a crash.
    std::fs::write(
        dir.join("playbooks.yaml"),
        "schema: lattice.playbooks\nversion: 1\nplaybooks: {}\n",
    )
    .unwrap();
    let bad = lattice(&["--data", dir_s, "data", "validate"], None);
    assert_eq!(bad.status.code(), Some(1));
    assert!(stderr(&bad).contains("missing playbook for blitz mode"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn selftest_json_is_green() {
    let out = lattice(&["selftest", "--seeds", "3", "--json"], None);
    assert!(out.status.success(), "{}\n{}", stdout(&out), stderr(&out));
    let v = json(&out);
    assert_eq!(v["ok"], Value::Bool(true));
    assert_eq!(v["failures"].as_array().unwrap().len(), 0);
    assert_eq!(v["exam_questions"], 56);
    assert_eq!(v["labs"], 7);
    assert_eq!(v["lab_drills"], 161);
    assert_eq!(v["blitz_tasks"], 9 * 3 * 3);
}

#[test]
fn tui_requires_a_real_terminal() {
    let out = lattice(&["tui"], Some(""));
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("interactive terminal"));
}
