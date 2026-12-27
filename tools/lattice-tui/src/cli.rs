//! Headless CLI: every engine and exercise bank is scriptable without a
//! browser. Commands return an exit code (0 ok, 1 wrong answer, 2 error).

use crate::blitz::{
    AnswerRequest, BLITZ_INFO, BLITZ_MODES, BlitzStore, Rng, StartRequest, expected_to_answers,
    mode_info, task_preview,
};
use crate::data::{DATA_FILES, DataSet};
use crate::exams::{CheckRequest, SubmitRequest, build_report, check_question};
use crate::labs::{Lab, LabTask, check_lab_task, format_number, letter_for, split_answer_tokens};
use crate::render::{expected_display, fields_guide, task_lines};
use crate::store::Store;
use crate::tex;
use crate::util::wrap_plain;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Clone, Debug, Default)]
pub struct Globals {
    pub data: Option<PathBuf>,
    pub state: Option<PathBuf>,
    pub json: bool,
    pub no_color: bool,
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn help_text() -> String {
    format!(
        r#"Lattice {VERSION} — a debloated Linux math trainer (TUI + CLI + data tools)

USAGE
  lattice [GLOBAL OPTIONS] [COMMAND]

  With no command on an interactive terminal, the TUI opens.
  Global options: --data DIR · --state FILE · --json · --no-color · -h/--help · -V/--version

COMMANDS
  tui                                   Interactive terminal app (default on a TTY)
  selftest [--seeds N] [--json]         Audit data, generators, graders, exams and labs
  data path                             Print the active exercise-data directory
  data list                             List data files and sources
  data stats                            Counts for exams, labs, drills and playbooks
  data validate                         Validate all JSON banks + cross-references
  data show <exams|labs|playbooks> [--id ID]
  data init [DIR] [--force]             Write editable copies of the embedded data
  blitz list [--json]                   List the nine blitz modes
  blitz task <mode> [--level 1-3] [--seed N] [--show-answer] [--json]
  blitz check <mode> --level N --seed N --answer "..." [--json]
  blitz play <mode> [--duration SECS] [--seed N] [--json] [--no-save]
  blitz sim <mode> [--runs N] [--tasks N] [--seed N] [--with-miss] [--json]
  exams list [--json]
  exams show <exam-id> [--raw] [--full] [--json]
  exams check <exam-id> <question-id> <answer...> [--json]
  exams grade <exam-id> --answers <file|-> [--elapsed SECS] [--save] [--json]
  labs list [--json]
  labs show <lab-id> [--raw] [--solutions] [--json]
  labs check <lab-id> <task-id> <answer...> [--json]
  labs play <lab-id> [--category ID] [--limit N] [--seed N] [--json] [--no-save]
  stats [--json]                        Show local progress
  reset --yes                           Clear local progress

EXAMPLES
  lattice blitz task gauss --level 2 --seed 7 --show-answer
  lattice blitz check quaternion --level 1 --seed 3 --answer "0 1 0"
  echo "3" | lattice exams check linear-algebra-midterm la1
  lattice labs play graphs --category euler
  lattice data init ./my-data && lattice --data ./my-data data validate
"#
    )
}

pub fn parse_globals(args: Vec<String>) -> Result<(Globals, Vec<String>), String> {
    let mut g = Globals::default();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "--data" => {
                i += 1;
                let v = args.get(i).ok_or("--data needs a directory")?;
                g.data = Some(PathBuf::from(v));
            }
            "--state" => {
                i += 1;
                let v = args.get(i).ok_or("--state needs a file path")?;
                g.state = Some(PathBuf::from(v));
            }
            "--json" => g.json = true,
            "--no-color" => g.no_color = true,
            _ => {
                if let Some(v) = a.strip_prefix("--data=") {
                    g.data = Some(PathBuf::from(v));
                } else if let Some(v) = a.strip_prefix("--state=") {
                    g.state = Some(PathBuf::from(v));
                } else {
                    rest.push(a.clone());
                }
            }
        }
        i += 1;
    }
    Ok((g, rest))
}

pub struct Args {
    pub pos: Vec<String>,
    vals: HashMap<String, String>,
    flags: HashSet<String>,
}

impl Args {
    pub fn parse(args: &[String], value_opts: &[&str], bool_opts: &[&str]) -> Result<Self, String> {
        let mut out = Args {
            pos: Vec::new(),
            vals: HashMap::new(),
            flags: HashSet::new(),
        };
        let mut i = 0;
        while i < args.len() {
            let a = &args[i];
            if a == "--" {
                out.pos.extend(args[i + 1..].iter().cloned());
                break;
            }
            if let Some(rest) = a.strip_prefix("--") {
                let (name, inline) = match rest.split_once('=') {
                    Some((n, v)) => (n, Some(v.to_string())),
                    None => (rest, None),
                };
                if bool_opts.contains(&name) {
                    if inline.is_some() {
                        return Err(format!("--{name} does not take a value"));
                    }
                    out.flags.insert(name.to_string());
                } else if value_opts.contains(&name) {
                    let val = if let Some(v) = inline {
                        v
                    } else {
                        i += 1;
                        args.get(i)
                            .cloned()
                            .ok_or_else(|| format!("--{name} needs a value"))?
                    };
                    out.vals.insert(name.to_string(), val);
                } else {
                    return Err(format!("unknown option --{name}"));
                }
            } else if a.starts_with('-') && a.len() > 1 && !a.as_bytes()[1].is_ascii_digit() {
                match a.as_str() {
                    "-h" => {
                        out.flags.insert("help".into());
                    }
                    "-V" => {
                        out.flags.insert("version".into());
                    }
                    _ => return Err(format!("unknown option {a}")),
                }
            } else {
                out.pos.push(a.clone());
            }
            i += 1;
        }
        Ok(out)
    }

    pub fn val(&self, k: &str) -> Option<&str> {
        self.vals.get(k).map(|s| s.as_str())
    }

    pub fn flag(&self, k: &str) -> bool {
        self.flags.contains(k)
    }

    pub fn need_pos(&self, idx: usize, what: &str) -> Result<&str, String> {
        self.pos
            .get(idx)
            .map(|s| s.as_str())
            .ok_or_else(|| format!("missing {what}"))
    }
}

// ===========================================================================
// Top-level dispatch
// ===========================================================================

pub fn run(globals: &Globals, rest: &[String]) -> Result<i32, String> {
    if rest.is_empty() {
        return Err("no command".into());
    }
    let cmd = rest[0].as_str();
    let args = &rest[1..];
    match cmd {
        "help" | "--help" | "-h" => {
            println!("{}", help_text());
            Ok(0)
        }
        "version" | "--version" | "-V" => {
            println!("lattice {VERSION}");
            Ok(0)
        }
        "tui" => crate::tui::run(globals),
        "selftest" => cmd_selftest(globals, args),
        "data" => cmd_data(globals, args),
        "blitz" => cmd_blitz(globals, args),
        "exams" => cmd_exams(globals, args),
        "labs" => cmd_labs(globals, args),
        "stats" => cmd_stats(globals, args),
        "reset" => cmd_reset(globals, args),
        other => Err(format!("unknown command '{other}'. Run `lattice help`.")),
    }
}

/// Resolve an answer from `--answer`, positional words, or piped stdin.
fn resolve_answer(a: &Args, pos_start: usize) -> Result<String, String> {
    if let Some(v) = a.val("answer")
        && !v.trim().is_empty()
    {
        return Ok(v.to_string());
    }
    if a.pos.len() > pos_start {
        let joined = a.pos[pos_start..].join(" ");
        if !joined.trim().is_empty() {
            return Ok(joined);
        }
    }
    if !io::stdin().is_terminal() {
        let mut line = String::new();
        let n = io::stdin()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if n > 0 && !line.trim().is_empty() {
            return Ok(line.trim().to_string());
        }
    }
    Err("missing answer (pass it as an argument, with --answer, or via piped stdin)".into())
}

fn load_data(globals: &Globals) -> Result<DataSet, String> {
    DataSet::load(globals.data.as_deref())
}

fn load_store(globals: &Globals) -> Store {
    Store::load(globals.state.clone())
}

fn fmt_duration(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

fn print_wrapped(text: &str, width: usize, indent: &str) {
    for line in wrap_plain(text, width.saturating_sub(indent.chars().count())) {
        if line.is_empty() {
            println!();
        } else {
            println!("{indent}{line}");
        }
    }
}

// ===========================================================================
// data
// ===========================================================================

fn raw_bank(globals: &Globals, kind: &str) -> Result<(String, String), String> {
    let dir = crate::data::resolve_data_dir(globals.data.as_deref())?;
    let (file, embedded) = match kind {
        "exams" | "exams.yaml" | "exams.json" => ("exams.yaml", crate::data::EMBEDDED_EXAMS),
        "labs" | "labs.yaml" | "labs.json" => ("labs.yaml", crate::data::EMBEDDED_LABS),
        "playbooks" | "playbooks.yaml" | "playbooks.json" => {
            ("playbooks.yaml", crate::data::EMBEDDED_PLAYBOOKS)
        }
        other => {
            return Err(format!(
                "unknown data bank '{other}' (use exams, labs or playbooks)"
            ));
        }
    };
    if let Some(d) = dir {
        let p = d.join(file);
        if p.is_file() {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            return Ok((text, p.display().to_string()));
        }
    }
    Ok((embedded.to_string(), "embedded".to_string()))
}

fn cmd_data(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return Err("usage: lattice data <path|list|stats|validate|show|init>".into());
    };
    let rest = &args[1..];
    match sub {
        "path" => {
            match crate::data::resolve_data_dir(globals.data.as_deref())? {
                Some(p) => println!("{}", p.display()),
                None => println!("embedded defaults (no external data directory found)"),
            }
            Ok(0)
        }
        "list" => {
            let dir = crate::data::resolve_data_dir(globals.data.as_deref())?;
            println!(
                "Data directory: {}",
                dir.as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "embedded defaults".into())
            );
            for f in DATA_FILES {
                let src = dir.as_ref().map(|d| d.join(f)).filter(|p| p.is_file());
                match src {
                    Some(p) => println!("  {f:<16} external  {}", p.display()),
                    None => println!("  {f:<16} embedded  (compiled default)"),
                }
            }
            Ok(0)
        }
        "stats" => {
            let ds = load_data(globals)?;
            if globals.json {
                let v = json!({
                    "data_dir": ds.dir_label(),
                    "sources": ds.sources,
                    "exams": ds.exams.exams().iter().map(|e| json!({"id": e.id, "title": e.title, "questions": e.questions.len()})).collect::<Vec<_>>(),
                    "labs": ds.labs.labs().iter().map(|l| json!({"id": l.id, "title": l.title, "categories": l.categories.len(), "tasks": l.categories.iter().map(|c| c.tasks.len()).sum::<usize>(), "formulas": l.formulas.len(), "facts": l.facts.len()})).collect::<Vec<_>>(),
                    "playbooks": ds.playbooks.modes(),
                    "blitz_modes": BLITZ_MODES,
                    "totals": {
                        "exams": ds.exams.exams().len(),
                        "exam_questions": ds.exams.exams().iter().map(|e| e.questions.len()).sum::<usize>(),
                        "labs": ds.labs.labs().len(),
                        "lab_tasks": ds.labs.task_count(),
                        "blitz_modes": BLITZ_MODES.len(),
                    }
                });
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
                return Ok(0);
            }
            println!("Data source: {}", ds.dir_label());
            println!(
                "\nExam Hall ({} papers, {} questions)",
                ds.exams.exams().len(),
                ds.exams
                    .exams()
                    .iter()
                    .map(|e| e.questions.len())
                    .sum::<usize>()
            );
            for e in ds.exams.exams() {
                println!(
                    "  {:<28} {:<34} {:>2} q · {} min · {}",
                    e.id,
                    e.title,
                    e.questions.len(),
                    e.duration_minutes,
                    e.difficulty
                );
            }
            println!(
                "\nLabs ({} labs, {} drills)",
                ds.labs.labs().len(),
                ds.labs.task_count()
            );
            for l in ds.labs.labs() {
                let cats: Vec<String> = l
                    .categories
                    .iter()
                    .map(|c| format!("{}:{}", c.id, c.tasks.len()))
                    .collect();
                println!("  {:<12} {:<18} {}", l.id, l.title, cats.join("  "));
                println!(
                    "               formulas: {} · facts: {}",
                    l.formulas.len(),
                    l.facts.len()
                );
            }
            println!(
                "\nBlitz playbooks ({} modes × pages):",
                ds.playbooks.modes().len()
            );
            for m in BLITZ_MODES {
                let pages: Vec<&str> = ds
                    .playbooks
                    .pages(m)
                    .iter()
                    .map(|p| p.label.as_str())
                    .collect();
                println!("  {m:<12} {}", pages.join(" / "));
            }
            Ok(0)
        }
        "validate" => {
            let result = DataSet::load(globals.data.as_deref());
            match result {
                Ok(ds) => {
                    let audit = ds.audit();
                    let tasks = ds.labs.task_count();
                    let questions: usize = ds.exams.exams().iter().map(|e| e.questions.len()).sum();
                    if audit.is_empty() {
                        if globals.json {
                            println!(
                                "{}",
                                json!({"ok": true, "data_dir": ds.dir_label(), "exams": ds.exams.exams().len(), "exam_questions": questions, "labs": ds.labs.labs().len(), "lab_tasks": tasks, "playbooks": ds.playbooks.modes().len()})
                            );
                        } else {
                            println!(
                                "OK  {} — {} exams ({} questions), {} labs ({} drills), {} playbooks",
                                ds.dir_label(),
                                ds.exams.exams().len(),
                                questions,
                                ds.labs.labs().len(),
                                tasks,
                                ds.playbooks.modes().len()
                            );
                        }
                        Ok(0)
                    } else {
                        for e in &audit {
                            eprintln!("error: {e}");
                        }
                        Ok(1)
                    }
                }
                Err(e) => {
                    if globals.json {
                        println!(
                            "{}",
                            json!({"ok": false, "errors": e.lines().collect::<Vec<_>>()})
                        );
                    } else {
                        for line in e.lines() {
                            eprintln!("error: {line}");
                        }
                    }
                    Ok(1)
                }
            }
        }
        "show" => {
            let a = Args::parse(rest, &["id"], &["raw", "json", "help"])?;
            let kind = a.need_pos(0, "bank (exams|labs|playbooks)")?;
            let (raw, src) = raw_bank(globals, kind)?;
            let mut val: Value = serde_json::from_str(&raw)
                .or_else(|_| serde_yaml_ng::from_str(&raw).map_err(|e| e.to_string()))
                .map_err(|e| format!("{kind}: invalid YAML/JSON: {e}"))?;
            if let Some(id) = a.val("id") {
                let key: &str = match kind {
                    "exams" | "exams.yaml" | "exams.json" => "exams",
                    "labs" | "labs.yaml" | "labs.json" => "labs",
                    _ => "playbooks",
                };
                if key == "playbooks" {
                    val = val
                        .get("playbooks")
                        .and_then(|p| p.get(id))
                        .cloned()
                        .ok_or_else(|| format!("no playbook for mode '{id}' (source: {src})"))?;
                } else {
                    val = val
                        .get_mut(key)
                        .and_then(|arr| arr.as_array_mut())
                        .and_then(|arr| {
                            arr.iter()
                                .find(|x| x.get("id").and_then(|v| v.as_str()) == Some(id))
                                .cloned()
                        })
                        .ok_or_else(|| {
                            format!("no entry with id '{id}' in {kind} (source: {src})")
                        })?;
                }
            }
            println!("{}", serde_json::to_string_pretty(&val).unwrap());
            Ok(0)
        }
        "init" => {
            let a = Args::parse(rest, &[], &["force", "json", "help"])?;
            let dir = PathBuf::from(a.pos.first().cloned().unwrap_or_else(|| "data".into()));
            let written = DataSet::init_dir(&dir, a.flag("force"))?;
            if globals.json {
                println!(
                    "{}",
                    json!({"dir": dir.display().to_string(), "written": written.iter().map(|p| p.display().to_string()).collect::<Vec<_>>()})
                );
            } else {
                for p in &written {
                    println!("wrote {}", p.display());
                }
                println!(
                    "Edit those files, then run: lattice --data {} data validate",
                    dir.display()
                );
                println!("(or set LATTICE_DATA={})", dir.display());
            }
            Ok(0)
        }
        other => Err(format!("unknown data command '{other}'")),
    }
}

// ===========================================================================
// blitz
// ===========================================================================

fn cmd_blitz(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return Err("usage: lattice blitz <list|task|check|play|sim>".into());
    };
    let rest = &args[1..];
    match sub {
        "list" => {
            let a = Args::parse(rest, &[], &["json", "help"])?;
            let a_json = globals.json || a.flag("json");
            if a_json {
                let arr: Vec<Value> = BLITZ_INFO.iter().map(|m| json!({
                    "id": m.id, "name": m.name, "short": m.short, "tag": m.tag, "blurb": m.blurb,
                    "tip": m.tip, "points": m.points,
                })).collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({"modes": arr})).unwrap()
                );
            } else {
                println!(
                    "Marathon blitzes ({} modes, default 5:00):",
                    BLITZ_INFO.len()
                );
                for (i, m) in BLITZ_INFO.iter().enumerate() {
                    println!("  {:>2}. {:<12} {:<22} {}", i + 1, m.id, m.name, m.tag);
                    print_wrapped(m.blurb, 96, "      ");
                }
            }
            Ok(0)
        }
        "task" => cmd_blitz_task(globals, rest),
        "check" => cmd_blitz_check(globals, rest),
        "play" => cmd_blitz_play(globals, rest),
        "sim" => cmd_blitz_sim(globals, rest),
        other => Err(format!("unknown blitz command '{other}'")),
    }
}

fn parse_mode_level_seed(a: &Args) -> Result<(String, u8, u64), String> {
    let mode = a.need_pos(0, "mode")?.to_string();
    let level: u8 = match a.val("level") {
        Some(v) => v.parse().map_err(|_| "--level must be 1, 2 or 3")?,
        None => 1,
    };
    if !(1..=3).contains(&level) {
        return Err("--level must be 1, 2 or 3".into());
    }
    let seed: u64 = match a.val("seed") {
        Some(v) => v
            .parse()
            .map_err(|_| "--seed must be a non-negative integer")?,
        None => 1,
    };
    Ok((mode, level, seed))
}

fn cmd_blitz_task(globals: &Globals, rest: &[String]) -> Result<i32, String> {
    let a = Args::parse(rest, &["level", "seed"], &["show-answer", "json", "help"])?;
    let (mode, level, seed) = parse_mode_level_seed(&a)?;
    let dt = task_preview(&mode, level, seed)?;
    let as_json = globals.json || a.flag("json");
    if as_json {
        if a.flag("show-answer") {
            println!("{}", serde_json::to_string_pretty(&dt).unwrap());
        } else {
            println!("{}", serde_json::to_string_pretty(&dt.task).unwrap());
        }
        return Ok(0);
    }
    let info = mode_info(&mode).unwrap();
    println!(
        "{} · Tier {} · {} ({})",
        info.name, dt.task.level, dt.task.title, dt.task.kind
    );
    println!("{}", dt.task.instruction);
    println!("seed {seed} · level {level}");
    println!();
    for line in task_lines(&dt.task) {
        println!("    {line}");
    }
    println!();
    println!("Fields: {}", fields_guide(&dt.task));
    if a.flag("show-answer") {
        println!("Answer: {}", expected_display(&dt.expected));
        println!("Hint:   {}", dt.hint);
        println!("Worked: {}", dt.explanation);
    }
    Ok(0)
}

fn cmd_blitz_check(globals: &Globals, rest: &[String]) -> Result<i32, String> {
    let a = Args::parse(rest, &["level", "seed", "answer"], &["json", "help"])?;
    let (mode, level, seed) = parse_mode_level_seed(&a)?;
    let raw = resolve_answer(&a, 1)?;
    let dt = task_preview(&mode, level, seed)?;
    let answers: Vec<String> = if dt.task.fields.len() <= 1 {
        vec![raw.trim().to_string()]
    } else {
        split_answer_tokens(&raw)
    };
    let correct = crate::blitz::grade_expected(&dt.expected, &answers);
    let as_json = globals.json || a.flag("json");
    if as_json {
        let v = json!({
            "correct": correct,
            "your_answer": answers,
            "expected": dt.expected,
            "expected_display": expected_display(&dt.expected),
            "task": dt.task,
            "hint": dt.hint,
            "explanation": dt.explanation,
        });
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
    } else {
        if correct {
            println!("✓ Correct!");
        } else {
            println!("✗ Not quite.");
            println!("Hint: {}", dt.hint);
        }
        println!("Expected: {}", expected_display(&dt.expected));
        println!("Worked:   {}", dt.explanation);
    }
    Ok(if correct { 0 } else { 1 })
}

fn cmd_blitz_play(globals: &Globals, rest: &[String]) -> Result<i32, String> {
    let a = Args::parse(rest, &["duration", "seed"], &["json", "no-save", "help"])?;
    let mode = a.need_pos(0, "mode")?.to_string();
    let duration: u32 = match a.val("duration") {
        Some(v) => v
            .parse()
            .map_err(|_| "--duration must be seconds (10–1800)")?,
        None => 300,
    };
    let seed: Option<u64> = match a.val("seed") {
        Some(v) => Some(
            v.parse()
                .map_err(|_| "--seed must be a non-negative integer")?,
        ),
        None => None,
    };
    let as_json = globals.json || a.flag("json");
    let info = *mode_info(&mode).ok_or_else(|| {
        format!(
            "Unknown blitz mode '{mode}'. Valid modes: {}",
            BLITZ_MODES.join(", ")
        )
    })?;
    let mut store = BlitzStore::new();
    let start = store
        .start(StartRequest {
            mode: mode.clone(),
            duration_secs: Some(duration),
            seed,
        })
        .map_err(|e| e.message)?;
    let duration = start.duration_secs;
    let mut session_id = start.session_id.clone();
    let mut task = start.task.clone();
    let started = Instant::now();
    let mut task_shown = Instant::now();
    let save = !a.flag("no-save");
    let mut progress = if save {
        Some(load_store(globals))
    } else {
        None
    };

    if !as_json {
        println!("{} · {} · {}", info.name, fmt_duration(duration), info.tag);
        println!("Type answers and press Enter. Esc/Ctrl-C or EOF ends the run.");
        if let Some(s) = seed {
            println!("seed {s}");
        }
        println!();
    } else {
        println!(
            "{}",
            json!({"event": "start", "mode": mode, "duration_secs": duration, "task": task})
        );
    }
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        if started.elapsed().as_secs_f64() >= duration as f64 {
            break;
        }
        if !as_json {
            println!("{}", "-".repeat(72));
            println!(
                "[{}] {}  (Tier {})  ·  fields: {}",
                task.title,
                task.instruction,
                task.level,
                fields_guide(&task)
            );
            for line in task_lines(&task) {
                println!("    {line}");
            }
            print!("> ");
            let _ = io::stdout().flush();
        }
        let Some(line) = lines.next() else {
            break;
        };
        let line = line.map_err(|e| e.to_string())?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == ":quit" || trimmed == ":q" {
            break;
        }
        let answers: Vec<String> = if task.fields.len() <= 1 {
            vec![trimmed.to_string()]
        } else {
            split_answer_tokens(trimmed)
        };
        let elapsed = task_shown.elapsed().as_millis() as u64;
        let resp = store
            .answer(AnswerRequest {
                session_id: session_id.clone(),
                task_id: task.id.clone(),
                answer: answers.clone(),
                elapsed_ms: Some(elapsed),
            })
            .map_err(|e| e.message)?;
        if as_json {
            println!(
                "{}",
                json!({
                    "event": "answer", "correct": resp.correct, "your_answer": answers,
                    "expected": resp.expected, "hint": resp.hint, "show_solution": resp.show_solution,
                    "explanation": resp.explanation, "xp_gained": resp.xp_gained, "xp_total": resp.xp_total,
                    "combo": resp.combo, "solved": resp.solved, "level": resp.level, "time_left_ms": resp.time_left_ms,
                    "late": resp.late, "finished": resp.finished,
                })
            );
        }
        if resp.late || resp.finished {
            break;
        }
        if !resp.correct {
            if !as_json {
                if resp.show_solution {
                    println!("✗ Worked answer unlocked — type it in to finish the task.");
                    println!("  Answer: {}", expected_display(&resp.expected));
                    println!("  {}", resp.explanation);
                } else {
                    println!("✗ Not quite — {}", resp.hint);
                    println!(
                        "  Combo reset. The task stays open: fix your answer and press Enter."
                    );
                }
            }
            continue;
        }
        if !as_json {
            println!(
                "✓ Correct! +{} XP · combo ×{} · solved {} · tier {}",
                resp.xp_gained, resp.combo, resp.solved, resp.level
            );
            println!("  {}", resp.explanation);
        }
        task_shown = Instant::now();
        match resp.next_task {
            Some(next) if (started.elapsed().as_secs_f64() < duration as f64) => {
                task = next;
                if as_json {
                    println!("{}", json!({"event": "task", "task": task}));
                }
            }
            _ => {
                break;
            }
        }
    }
    let summary = store.finish(&session_id).map_err(|e| e.message)?;
    if as_json {
        println!("{}", json!({"event": "summary", "summary": summary}));
    } else {
        print_blitz_summary(&summary);
    }
    if let Some(st) = progress.as_mut() {
        st.record_blitz(
            &summary.mode,
            summary.solved,
            summary.attempts,
            summary.accuracy,
            summary.best_combo,
            summary.xp,
            summary.duration_secs,
        );
        if !as_json {
            println!("\nSaved to {}", st.path.display());
        }
    }
    let _ = &mut session_id;
    Ok(0)
}

pub fn print_blitz_summary(s: &crate::blitz::BlitzSummary) {
    let info = mode_info(&s.mode);
    println!(
        "\n=== {} · {} ===",
        info.map(|m| m.name).unwrap_or(&s.mode),
        s.rank
    );
    println!(
        "Solved {} · first-try {} · accuracy {:.1}% · best combo ×{} · XP +{} · tier {}",
        s.solved, s.first_try_solved, s.accuracy, s.best_combo, s.xp, s.level
    );
    println!(
        "Pace targets: bronze {} · silver {} · gold {}",
        s.targets.bronze, s.targets.silver, s.targets.gold
    );
    if !s.by_kind.is_empty() {
        println!("By kind:");
        for k in &s.by_kind {
            println!(
                "  {:<26} {}/{} · {:.0}% · {}",
                k.label,
                k.correct,
                k.attempts,
                k.accuracy,
                fmt_ms(k.avg_time_ms)
            );
        }
    }
    if !s.coach.is_empty() {
        println!("Coach:");
        for c in &s.coach {
            print_wrapped(c, 96, "  • ");
        }
    }
}

fn fmt_ms(ms: u64) -> String {
    if ms == 0 {
        "—".into()
    } else {
        format!("{:.1}s avg", ms as f64 / 1000.0)
    }
}

fn cmd_blitz_sim(globals: &Globals, rest: &[String]) -> Result<i32, String> {
    let a = Args::parse(
        rest,
        &["runs", "tasks", "seed"],
        &["with-miss", "json", "help"],
    )?;
    let mode = a.need_pos(0, "mode")?.to_string();
    if mode_info(&mode).is_none() {
        return Err(format!(
            "Unknown blitz mode '{mode}'. Valid modes: {}",
            BLITZ_MODES.join(", ")
        ));
    }
    let runs: u32 = a
        .val("runs")
        .map(|v| v.parse().map_err(|_| "--runs must be an integer"))
        .transpose()?
        .unwrap_or(3)
        .clamp(1, 500);
    let tasks: u32 = a
        .val("tasks")
        .map(|v| v.parse().map_err(|_| "--tasks must be an integer"))
        .transpose()?
        .unwrap_or(12)
        .clamp(1, 500);
    let seed0: u64 = a
        .val("seed")
        .map(|v| v.parse().map_err(|_| "--seed must be an integer"))
        .transpose()?
        .unwrap_or(1);
    let with_miss = a.flag("with-miss");
    let as_json = globals.json || a.flag("json");
    let mut summaries = Vec::new();
    let mut total_solved = 0u32;
    let mut total_attempts = 0u32;
    let mut total_xp = 0u32;
    for r in 0..runs {
        let mut store = BlitzStore::new();
        let start = store
            .start(StartRequest {
                mode: mode.clone(),
                duration_secs: Some(300),
                seed: Some(seed0 + r as u64),
            })
            .map_err(|e| e.message)?;
        let sid = start.session_id.clone();
        let mut task = start.task.clone();
        let mut missed = false;
        for _ in 0..tasks {
            let expected = store
                .peek_expected(&sid)
                .ok_or("no active task in simulation")?;
            if with_miss && !missed {
                let wrong: Vec<String> = expected.iter().map(|v| (v + 1).to_string()).collect();
                let resp = store
                    .answer(AnswerRequest {
                        session_id: sid.clone(),
                        task_id: task.id.clone(),
                        answer: wrong,
                        elapsed_ms: Some(1200),
                    })
                    .map_err(|e| e.message)?;
                if resp.correct {
                    return Err("engine bug: wrong answer graded correct".into());
                }
                if resp.next_task.is_some()
                    || !resp.expected.is_empty()
                    || resp.show_solution
                    || resp.hint.is_empty()
                {
                    return Err("engine bug: first miss must keep task open with hint only".into());
                }
                missed = true;
            }
            let answers = expected_to_answers(&expected);
            let resp = store
                .answer(AnswerRequest {
                    session_id: sid.clone(),
                    task_id: task.id.clone(),
                    answer: answers,
                    elapsed_ms: Some(1100),
                })
                .map_err(|e| e.message)?;
            if !resp.correct {
                return Err(format!(
                    "engine bug: expected answer rejected in mode {mode}"
                ));
            }
            total_solved += 1;
            match resp.next_task {
                Some(t) => task = t,
                None => break,
            }
        }
        let summary = store.finish(&sid).map_err(|e| e.message)?;
        total_attempts += summary.attempts;
        total_xp += summary.xp;
        summaries.push(summary);
    }
    if as_json {
        let v = json!({
            "mode": mode, "runs": runs, "tasks_per_run": tasks, "seed": seed0, "with_miss": with_miss,
            "totals": {"solved": total_solved, "attempts": total_attempts, "xp": total_xp},
            "summaries": summaries,
        });
        println!("{}", serde_json::to_string_pretty(&v).unwrap());
    } else {
        let tasks_label = format!("{tasks} tasks");
        println!(
            "Simulated {} × {} on {}: {} solved, {} submissions, {} XP",
            runs, tasks_label, mode, total_solved, total_attempts, total_xp
        );
        for (i, s) in summaries.iter().enumerate() {
            println!(
                "  run {}: solved {} · attempts {} · acc {:.1}% · xp {} · tier {} · {}",
                i + 1,
                s.solved,
                s.attempts,
                s.accuracy,
                s.xp,
                s.level,
                s.rank
            );
        }
    }
    Ok(0)
}

// ===========================================================================
// exams
// ===========================================================================

fn cmd_exams(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return Err("usage: lattice exams <list|show|check|grade>".into());
    };
    let rest = &args[1..];
    let ds = load_data(globals)?;
    match sub {
        "list" => {
            let a = Args::parse(rest, &[], &["json", "help"])?;
            if globals.json || a.flag("json") {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({"exams": ds.exams.summaries()})).unwrap()
                );
            } else {
                println!("Exam Hall ({} papers):", ds.exams.exams().len());
                for e in ds.exams.exams() {
                    println!(
                        "  {:<28} {:<32} {:>2} q · {:>2} min · {}",
                        e.id,
                        e.title,
                        e.questions.len(),
                        e.duration_minutes,
                        e.difficulty
                    );
                    print_wrapped(&e.subtitle, 96, "      ");
                }
            }
            Ok(0)
        }
        "show" => {
            let a = Args::parse(rest, &[], &["raw", "full", "json", "help"])?;
            let id = a.need_pos(0, "exam id")?;
            let exam = ds
                .exams
                .get(id)
                .ok_or_else(|| format!("No exam with id '{id}'. Try `lattice exams list`."))?;
            let raw = a.flag("raw");
            if globals.json || a.flag("json") {
                if a.flag("full") {
                    println!("{}", serde_json::to_string_pretty(exam).unwrap());
                } else {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&crate::exams::ExamBank::public_exam(exam))
                            .unwrap()
                    );
                }
                return Ok(0);
            }
            println!("{}  ({})", exam.title, exam.id);
            println!(
                "{} · {} min · {} questions · {}",
                exam.difficulty,
                exam.duration_minutes,
                exam.questions.len(),
                exam.source
            );
            if !raw {
                print_wrapped(&exam.description, 96, "");
            }
            println!("\nTopics: {}", exam.topics.join(" · "));
            if !exam.formula_sheet.is_empty() {
                println!("\nFormula sheet:");
                for sec in &exam.formula_sheet {
                    println!("  {}", sec.title);
                    for line in &sec.lines {
                        let text = if raw { line.clone() } else { tex::render(line) };
                        print_wrapped(&text, 94, "    • ");
                    }
                }
            }
            println!("\nQuestions:");
            for (i, q) in exam.questions.iter().enumerate() {
                println!(
                    "  {}. [{}] {} · {} · {} · {}",
                    i + 1,
                    q.id,
                    q.topic,
                    q.skill,
                    q.qtype,
                    q.difficulty
                );
                let prompt = if raw {
                    q.prompt.clone()
                } else {
                    tex::render(&q.prompt)
                };
                print_wrapped(&prompt, 94, "     ");
                if let Some(fig) = &q.figure {
                    print_wrapped(&format!("Figure: {fig}"), 94, "     ");
                }
                if let Some(opts) = &q.options {
                    for (oi, opt) in opts.iter().enumerate() {
                        let text = if raw { opt.clone() } else { tex::render(opt) };
                        print_wrapped(&format!("{}) {text}", letter_for(oi)), 94, "       ");
                    }
                }
                if a.flag("full") {
                    println!("     Answer: {}", q.display);
                    let sol = if raw {
                        q.solution.clone()
                    } else {
                        tex::render(&q.solution)
                    };
                    print_wrapped(&format!("Solution: {sol}"), 94, "     ");
                }
            }
            Ok(0)
        }
        "check" => {
            let a = Args::parse(rest, &["answer"], &["json", "help"])?;
            let exam_id = a.need_pos(0, "exam id")?;
            let qid = a.need_pos(1, "question id")?;
            let answer = resolve_answer(&a, 2)?;
            let exam = ds
                .exams
                .get(exam_id)
                .ok_or_else(|| format!("No exam with id '{exam_id}'"))?;
            let resp = check_question(
                exam,
                CheckRequest {
                    question_id: qid.to_string(),
                    answer,
                },
            )
            .map_err(|(_, m)| m)?;
            let as_json = globals.json || a.flag("json");
            if as_json {
                println!("{}", serde_json::to_string_pretty(&resp).unwrap());
            } else {
                println!(
                    "{}",
                    if resp.correct {
                        "✓ Correct"
                    } else {
                        "✗ Not quite"
                    }
                );
                println!(
                    "Question: {} · {} · {}",
                    resp.question_id, resp.topic, resp.skill
                );
                println!("Your answer: {}", resp.your_display);
                println!("Expected:    {}", tex::render(&resp.expected_display));
                if !resp.correct {
                    print_wrapped(
                        &format!("Suggestion: {}", tex::render(&resp.suggestion)),
                        96,
                        "",
                    );
                }
                print_wrapped(
                    &format!("Worked solution: {}", tex::render(&resp.solution)),
                    96,
                    "",
                );
            }
            Ok(if resp.correct { 0 } else { 1 })
        }
        "grade" => {
            let a = Args::parse(rest, &["answers", "elapsed"], &["save", "json", "help"])?;
            let exam_id = a.need_pos(0, "exam id")?;
            let exam = ds
                .exams
                .get(exam_id)
                .ok_or_else(|| format!("No exam with id '{exam_id}'"))?;
            let src = a
                .val("answers")
                .ok_or("provide --answers <file|-> (JSON map or qid=answer lines)")?;
            let raw = if src == "-" {
                let mut s = String::new();
                io::Read::read_to_string(&mut io::stdin(), &mut s).map_err(|e| e.to_string())?;
                s
            } else {
                std::fs::read_to_string(src).map_err(|e| format!("{src}: {e}"))?
            };
            let answers = parse_answers_input(&raw)?;
            let elapsed: Option<u64> = a
                .val("elapsed")
                .map(|v| v.parse().map_err(|_| "--elapsed must be seconds"))
                .transpose()?;
            let report = build_report(
                exam,
                SubmitRequest {
                    answers,
                    elapsed_secs: elapsed,
                },
            );
            let as_json = globals.json || a.flag("json");
            if as_json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap());
            } else {
                print_exam_report(&report);
            }
            if a.flag("save") {
                let mut st = load_store(globals);
                let xp = st.record_exam(
                    &report.exam_id,
                    &report.title,
                    report.correct_count,
                    report.total,
                    report.score_pct,
                    report.elapsed_secs,
                );
                if !as_json {
                    println!("\nSaved to {} (+{xp} XP)", st.path.display());
                }
            }
            Ok(0)
        }
        other => Err(format!("unknown exams command '{other}'")),
    }
}

fn parse_answers_input(raw: &str) -> Result<HashMap<String, String>, String> {
    if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(raw) {
        return Ok(map);
    }
    let mut map = HashMap::new();
    for (i, line) in raw.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let (k, v) = t.split_once('=').ok_or_else(|| {
            format!(
                "answers line {}: expected qid=answer (or JSON object)",
                i + 1
            )
        })?;
        map.insert(k.trim().to_string(), v.trim().to_string());
    }
    Ok(map)
}

pub fn print_exam_report(r: &crate::exams::ExamReport) {
    println!("\n=== {} — {} ===", r.title, r.rank);
    println!(
        "Score {:.1}% · {}/{} correct · {} answered · {} skipped · {} / {}",
        r.score_pct,
        r.correct_count,
        r.total,
        r.answered_count,
        r.skipped_count,
        fmt_secs(r.elapsed_secs),
        fmt_secs(r.duration_secs)
    );
    if !r.by_topic.is_empty() {
        println!("By topic:");
        for t in &r.by_topic {
            println!(
                "  {:<24} {}/{} · {:.0}%",
                t.topic, t.correct, t.total, t.pct
            );
        }
    }
    if !r.suggestions.is_empty() {
        println!("Suggestions:");
        for s in &r.suggestions {
            println!("  • {}", s.title);
            print_wrapped(&tex::render(&s.body), 94, "      ");
        }
    }
    println!("\nWorked review:");
    for (i, q) in r.questions.iter().enumerate() {
        let mark = if q.correct { "✓" } else { "✗" };
        println!("  {}. {mark} [{}] {} · {}", i + 1, q.id, q.topic, q.skill);
        let prompt = tex::render(&q.prompt);
        print_wrapped(&prompt, 92, "       ");
        println!(
            "       Your answer: {}  ·  Expected: {}",
            q.your_answer,
            tex::render(&q.expected_display)
        );
        if !q.correct {
            print_wrapped(
                &format!("Suggestion: {}", tex::render(&q.suggestion)),
                92,
                "       ",
            );
        }
        print_wrapped(
            &format!("Solution: {}", tex::render(&q.solution)),
            92,
            "       ",
        );
    }
}

fn fmt_secs(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

// ===========================================================================
// labs
// ===========================================================================

fn cmd_labs(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        return Err("usage: lattice labs <list|show|check|play>".into());
    };
    let rest = &args[1..];
    let ds = load_data(globals)?;
    match sub {
        "list" => {
            let a = Args::parse(rest, &[], &["json", "help"])?;
            if globals.json || a.flag("json") {
                let arr: Vec<Value> = ds.labs.labs().iter().map(|l| json!({
                    "id": l.id, "title": l.title, "tagline": l.tagline, "blurb": l.blurb,
                    "drills": l.categories.iter().map(|c| c.tasks.len()).sum::<usize>(),
                    "categories": l.categories.iter().map(|c| json!({"id": c.id, "title": c.title, "tasks": c.tasks.len()})).collect::<Vec<_>>(),
                    "formulas": l.formulas.len(), "facts": l.facts.len(),
                })).collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({"labs": arr})).unwrap()
                );
            } else {
                println!(
                    "Interactive labs ({} labs, {} drills):",
                    ds.labs.labs().len(),
                    ds.labs.task_count()
                );
                for l in ds.labs.labs() {
                    let cats: Vec<String> = l
                        .categories
                        .iter()
                        .map(|c| format!("{} ({})", c.id, c.tasks.len()))
                        .collect();
                    println!("  {:<12} {:<18} {}", l.id, l.title, l.tagline);
                    println!("               {}", cats.join(" · "));
                }
            }
            Ok(0)
        }
        "show" => {
            let a = Args::parse(rest, &[], &["raw", "solutions", "json", "help"])?;
            let id = a.need_pos(0, "lab id")?;
            let lab = ds
                .labs
                .get(id)
                .ok_or_else(|| format!("No lab with id '{id}'. Try `lattice labs list`."))?;
            if globals.json || a.flag("json") {
                println!("{}", serde_json::to_string_pretty(lab).unwrap());
                return Ok(0);
            }
            println!("{}  ({})", lab.title, lab.id);
            println!("{}", lab.tagline);
            print_wrapped(&lab.blurb, 96, "");
            for cat in &lab.categories {
                println!("\n[{}] {}", cat.id, cat.title);
                for (i, t) in cat.tasks.iter().enumerate() {
                    println!("  {}. {} ({})", i + 1, t.prompt, t.id);
                    if t.qtype == "choice" {
                        for (oi, opt) in t.options.iter().enumerate() {
                            println!("       {}) {}", letter_for(oi), opt);
                        }
                    }
                    if a.flag("solutions") {
                        println!("       Answer: {}", lab_task_answer_text(t));
                        println!("       Hint: {}", t.hint);
                        println!("       Solution: {}", t.solution);
                    }
                }
            }
            if !lab.formulas.is_empty() {
                println!("\nFormulas:");
                for f in &lab.formulas {
                    println!("  • {f}");
                }
            }
            if !lab.facts.is_empty() {
                println!("\nFacts:");
                for f in &lab.facts {
                    println!("  • {} — {}", f.title, f.body);
                }
            }
            Ok(0)
        }
        "check" => {
            let a = Args::parse(rest, &["answer"], &["json", "help"])?;
            let lab_id = a.need_pos(0, "lab id")?;
            let task_id = a.need_pos(1, "task id")?;
            let answer = resolve_answer(&a, 2)?;
            let (_, _, task) = ds
                .labs
                .find_task(lab_id, task_id)
                .ok_or_else(|| format!("No task '{task_id}' in lab '{lab_id}'"))?;
            let res = check_lab_task(task, &answer);
            if globals.json || a.flag("json") {
                println!("{}", serde_json::to_string_pretty(&json!({
                    "correct": res.correct, "your_answer": res.your_display, "expected_display": res.expected_display,
                    "hint": task.hint, "solution": task.solution, "explain": task.explain, "task_id": task.id,
                })).unwrap());
            } else {
                println!(
                    "{}",
                    if res.correct {
                        "✓ Correct"
                    } else {
                        "✗ Not quite"
                    }
                );
                println!("Your answer: {}", res.your_display);
                println!("Expected:    {}", res.expected_display);
                if !res.correct {
                    println!("Hint: {}", task.hint);
                }
                println!("Solution: {}", task.solution);
                println!("Note: {}", task.explain);
            }
            Ok(if res.correct { 0 } else { 1 })
        }
        "play" => cmd_labs_play(globals, rest, &ds),
        other => Err(format!("unknown labs command '{other}'")),
    }
}

fn lab_task_answer_text(t: &LabTask) -> String {
    if t.qtype == "choice" {
        t.correct
            .and_then(|i| {
                t.options
                    .get(i)
                    .map(|o| format!("{} — {}", letter_for(i), o))
            })
            .unwrap_or_else(|| "?".into())
    } else if !t.display.trim().is_empty() {
        t.display.clone()
    } else {
        t.answer
            .iter()
            .map(|v| format_number(*v))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn cmd_labs_play(globals: &Globals, rest: &[String], ds: &DataSet) -> Result<i32, String> {
    let a = Args::parse(
        rest,
        &["category", "limit", "seed"],
        &["json", "no-save", "help"],
    )?;
    let lab_id = a.need_pos(0, "lab id")?;
    let lab: &Lab = ds
        .labs
        .get(lab_id)
        .ok_or_else(|| format!("No lab with id '{lab_id}'. Try `lattice labs list`."))?;
    let mut tasks: Vec<&LabTask> = Vec::new();
    if let Some(cat_id) = a.val("category") {
        let cat = lab
            .categories
            .iter()
            .find(|c| c.id == cat_id)
            .ok_or_else(|| {
                format!(
                    "Lab '{}' has no category '{cat_id}'. Categories: {}",
                    lab.id,
                    lab.categories
                        .iter()
                        .map(|c| c.id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
        tasks.extend(cat.tasks.iter());
    } else {
        for c in &lab.categories {
            tasks.extend(c.tasks.iter());
        }
    }
    if let Some(seed) = a.val("seed") {
        let seed: u64 = seed
            .parse()
            .map_err(|_| "--seed must be a non-negative integer")?;
        let mut rng = Rng::new(seed);
        for i in (1..tasks.len()).rev() {
            let j = rng.below((i + 1) as u64) as usize;
            tasks.swap(i, j);
        }
    }
    if let Some(limit) = a.val("limit") {
        let n: usize = limit.parse().map_err(|_| "--limit must be an integer")?;
        tasks.truncate(n);
    }
    let as_json = globals.json || a.flag("json");
    let save = !a.flag("no-save");
    let mode = format!("lab:{}", lab.id);
    let mut progress = if save {
        Some(load_store(globals))
    } else {
        None
    };
    if !as_json {
        println!("{} · {} · {} drills", lab.title, lab.tagline, tasks.len());
        println!(
            "Type answers and press Enter. On a miss the task stays open with a hint; a second miss reveals the solution. :quit ends."
        );
        println!();
    }
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let mut solved = 0u32;
    let mut attempts = 0u32;
    let mut xp_total = 0u32;
    let mut first_tries = 0u32;
    for (idx, task) in tasks.iter().enumerate() {
        let mut misses = 0u32;
        loop {
            if !as_json {
                println!("{}", "-".repeat(72));
                println!("[{}/{}] {} · {}", idx + 1, tasks.len(), lab.title, task.id);
                print_wrapped(&task.prompt, 96, "");
                if task.qtype == "choice" {
                    for (oi, opt) in task.options.iter().enumerate() {
                        println!("   {}  {}", letter_for(oi), opt);
                    }
                } else {
                    println!(
                        "   Fields: {}",
                        task.fields
                            .iter()
                            .enumerate()
                            .map(|(i, f)| format!("{}: {}", letter_for(i), f))
                            .collect::<Vec<_>>()
                            .join(" · ")
                    );
                }
                print!("> ");
                let _ = io::stdout().flush();
            }
            let Some(line) = lines.next() else { break };
            let line = line.map_err(|e| e.to_string())?;
            let raw = line.trim();
            if raw.is_empty() {
                continue;
            }
            if raw == ":quit" || raw == ":q" {
                break;
            }
            let res = check_lab_task(task, raw);
            attempts += 1;
            if res.correct {
                let xp = if misses == 0 { 10 } else { 5 };
                if misses == 0 {
                    first_tries += 1;
                }
                solved += 1;
                xp_total += xp;
                if let Some(st) = progress.as_mut() {
                    st.record_answer(&mode, true, xp);
                }
                if as_json {
                    println!(
                        "{}",
                        json!({"event": "answer", "lab": lab.id, "task_id": task.id, "correct": true, "xp": xp, "explain": task.explain})
                    );
                } else {
                    println!("✓ Correct! +{xp} XP  {}", task.explain);
                }
                break;
            } else {
                misses += 1;
                if let Some(st) = progress.as_mut() {
                    st.record_answer(&mode, false, 0);
                }
                if as_json {
                    if misses >= 2 {
                        println!(
                            "{}",
                            json!({"event": "answer", "lab": lab.id, "task_id": task.id, "correct": false, "show_solution": true, "expected": res.expected_display, "solution": task.solution})
                        );
                    } else {
                        println!(
                            "{}",
                            json!({"event": "answer", "lab": lab.id, "task_id": task.id, "correct": false, "show_solution": false, "hint": task.hint})
                        );
                    }
                } else if misses >= 2 {
                    println!("✗ Worked answer unlocked — type it in to finish the task.");
                    println!("  Answer: {}", res.expected_display);
                    println!("  Solution: {}", task.solution);
                } else {
                    println!("✗ Not quite — {}", task.hint);
                    println!("  Task stays open: fix your answer and press Enter.");
                }
            }
        }
    }
    if !as_json {
        println!("\n=== {} lab round complete ===", lab.title);
        println!(
            "Solved {solved} · first-try {first_tries} · submissions {attempts} · XP +{xp_total}"
        );
        if let Some(st) = progress.as_ref() {
            println!("Saved to {}", st.path.display());
        }
    } else {
        println!(
            "{}",
            json!({"event": "summary", "lab": lab.id, "solved": solved, "first_try": first_tries, "attempts": attempts, "xp": xp_total})
        );
    }
    Ok(0)
}

// ===========================================================================
// stats / reset
// ===========================================================================

fn cmd_stats(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let a = Args::parse(args, &[], &["json", "help"])?;
    let st = load_store(globals);
    if globals.json || a.flag("json") {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &json!({"path": st.path.display().to_string(), "progress": st.p})
            )
            .unwrap()
        );
        return Ok(0);
    }
    let (dxp, goal, pct) = st.daily_progress();
    println!("Profile: {}", st.path.display());
    println!(
        "XP {} · day streak {} · solved {} · attempts {} · sessions {}",
        st.p.xp, st.p.day_streak, st.p.solved, st.p.attempts, st.p.sessions
    );
    println!("Daily goal: {dxp}/{goal} XP ({:.0}%)", pct * 100.0);
    if !st.p.modes.is_empty() {
        println!("Modes:");
        for (k, v) in &st.p.modes {
            println!(
                "  {:<24} solved {} · sessions/attempts {}",
                k, v.solved, v.attempts
            );
        }
    }
    if !st.p.blitz_runs.is_empty() {
        println!("Recent blitzes:");
        for r in st.p.blitz_runs.iter().take(6) {
            println!(
                "  {}  {:<12} {} solved · {:.0}% · ×{} combo · +{} XP · {}",
                &r.date[..10.min(r.date.len())],
                r.mode,
                r.solved,
                r.accuracy,
                r.best_combo,
                r.xp,
                fmt_duration(r.duration_secs)
            );
        }
    }
    if !st.p.exam_attempts.is_empty() {
        println!("Recent exams:");
        for r in st.p.exam_attempts.iter().take(6) {
            println!(
                "  {}  {} · {}/{} · {:.1}%",
                &r.date[..10.min(r.date.len())],
                r.title,
                r.correct,
                r.total,
                r.pct
            );
        }
    }
    Ok(0)
}

fn cmd_reset(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let a = Args::parse(args, &[], &["yes", "json", "help"])?;
    let mut st = load_store(globals);
    if !a.flag("yes") {
        return Err(format!(
            "this clears {} — re-run with `lattice reset --yes`",
            st.path.display()
        ));
    }
    st.reset();
    if globals.json || a.flag("json") {
        println!(
            "{}",
            json!({"reset": true, "path": st.path.display().to_string()})
        );
    } else {
        println!("Progress cleared: {}", st.path.display());
    }
    Ok(0)
}

// ===========================================================================
// selftest
// ===========================================================================

fn cmd_selftest(globals: &Globals, args: &[String]) -> Result<i32, String> {
    let a = Args::parse(args, &["seeds"], &["json", "help"])?;
    let seeds: u64 = a
        .val("seeds")
        .map(|v| v.parse().map_err(|_| "--seeds must be a positive integer"))
        .transpose()?
        .unwrap_or(25)
        .clamp(1, 500);
    let as_json = globals.json || a.flag("json");
    let ds = load_data(globals)?;
    let mut failures: Vec<String> = Vec::new();
    failures.extend(ds.audit());
    let mut checks = 0u64;

    // ---- Blitz generators & graders ----
    let mut blitz_tasks = 0u64;
    for mode in BLITZ_MODES {
        for level in 1..=3u8 {
            for seed in 0..seeds {
                checks += 1;
                let dt = match task_preview(mode, level, seed) {
                    Ok(d) => d,
                    Err(e) => {
                        failures.push(format!("blitz {mode} L{level} seed {seed}: {e}"));
                        continue;
                    }
                };
                blitz_tasks += 1;
                let t = &dt.task;
                if t.fields.len() != dt.expected.len() {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: fields {} != expected {}",
                        t.fields.len(),
                        dt.expected.len()
                    ));
                }
                if let (Some(rows), Some(cols)) = (t.answer_shape.rows, t.answer_shape.cols)
                    && rows * cols != dt.expected.len()
                {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: grid {rows}x{cols} != expected count"
                    ));
                }
                if dt.explanation.is_empty() || dt.hint.is_empty() || t.instruction.is_empty() {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: missing instruction/hint/explanation"
                    ));
                }
                let answers = expected_to_answers(&dt.expected);
                if !crate::blitz::grade_expected(&dt.expected, &answers) {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: expected answer rejected"
                    ));
                }
                let wrong: Vec<String> = dt.expected.iter().map(|v| (v + 1).to_string()).collect();
                if crate::blitz::grade_expected(&dt.expected, &wrong) {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: wrong answer accepted"
                    ));
                }
                if let Ok(again) = task_preview(mode, level, seed)
                    && serde_json::to_value(&again.task).ok() != serde_json::to_value(t).ok()
                {
                    failures.push(format!(
                        "blitz {mode} L{level} s{seed}: generator is not deterministic"
                    ));
                }
                let lines = task_lines(t);
                if lines.is_empty() || lines.iter().any(|l| l.trim().is_empty()) {
                    failures.push(format!("blitz {mode} L{level} s{seed}: empty task display"));
                }
            }
        }
    }

    // ---- Blitz session: first miss gives hint and keeps task open; second reveals; retry solves ----
    {
        checks += 1;
        let mut store = BlitzStore::new();
        let start = store
            .start(StartRequest {
                mode: "det".into(),
                duration_secs: Some(300),
                seed: Some(77),
            })
            .map_err(|e| e.message)?;
        let sid = start.session_id.clone();
        let expected = store
            .peek_expected(&sid)
            .ok_or("selftest: no active task")?;
        let wrong: Vec<String> = expected.iter().map(|v| (v + 10).to_string()).collect();
        let miss1 = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: start.task.id.clone(),
                answer: wrong.clone(),
                elapsed_ms: Some(800),
            })
            .map_err(|e| e.message)?;
        if miss1.correct
            || miss1.show_solution
            || !miss1.expected.is_empty()
            || miss1.hint.is_empty()
            || miss1.next_task.is_some()
        {
            failures
                .push("blitz session: first miss must keep task open and show only a hint".into());
        }
        if store.peek_expected(&sid).as_deref() != Some(expected.as_slice()) {
            failures.push("blitz session: first miss changed the active task".into());
        }
        let miss2 = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: start.task.id.clone(),
                answer: wrong,
                elapsed_ms: Some(800),
            })
            .map_err(|e| e.message)?;
        if miss2.correct
            || !miss2.show_solution
            || miss2.expected != expected
            || miss2.explanation.is_empty()
            || miss2.next_task.is_some()
        {
            failures.push(
                "blitz session: second miss must reveal worked answer without skipping".into(),
            );
        }
        let solve = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: start.task.id.clone(),
                answer: expected_to_answers(&expected),
                elapsed_ms: Some(600),
            })
            .map_err(|e| e.message)?;
        if !solve.correct
            || solve.xp_gained != 5
            || solve.solved != 1
            || solve.first_try_solved != 0
        {
            failures.push("blitz session: retry solve should earn 5 XP and count as solved".into());
        }
        let summary = store.finish(&sid).map_err(|e| e.message)?;
        if summary.solved != 1 || summary.attempts != 3 || (summary.accuracy - 33.3).abs() > 0.2 {
            failures.push(format!(
                "blitz session: summary mismatch solved {} attempts {} acc {}",
                summary.solved, summary.attempts, summary.accuracy
            ));
        }
    }

    // ---- Exam Hall: every question verified against its stored answer ----
    let mut exam_questions = 0u64;
    for exam in ds.exams.exams() {
        for q in &exam.questions {
            checks += 1;
            exam_questions += 1;
            let correct_answer = if q.qtype == "choice" {
                letter_for(q.answer_index.unwrap_or(0)).to_string()
            } else {
                q.display.clone()
            };
            let resp = match check_question(
                exam,
                CheckRequest {
                    question_id: q.id.clone(),
                    answer: correct_answer,
                },
            ) {
                Ok(r) => r,
                Err((_, e)) => {
                    failures.push(format!("exam {} q {}: {e}", exam.id, q.id));
                    continue;
                }
            };
            if !resp.correct {
                failures.push(format!(
                    "exam {} q {}: stored answer '{}' rejected",
                    exam.id, q.id, q.display
                ));
            }
            let wrong_answer = if q.qtype == "choice" {
                letter_for(
                    (q.answer_index.unwrap_or(0) + 1)
                        % q.options.as_ref().map(|o| o.len()).unwrap_or(2).max(2),
                )
                .to_string()
            } else {
                "999999".to_string()
            };
            if let Ok(bad) = check_question(
                exam,
                CheckRequest {
                    question_id: q.id.clone(),
                    answer: wrong_answer,
                },
            ) && bad.correct
            {
                failures.push(format!(
                    "exam {} q {}: wrong answer accepted",
                    exam.id, q.id
                ));
            }
            if q.solution.trim().is_empty()
                || q.suggestion_wrong.trim().is_empty()
                || q.suggestion_right.trim().is_empty()
            {
                failures.push(format!(
                    "exam {} q {}: missing solution or suggestions",
                    exam.id, q.id
                ));
            }
            let rendered = tex::render(&q.prompt);
            if rendered.trim().is_empty() {
                failures.push(format!(
                    "exam {} q {}: rendered prompt is empty",
                    exam.id, q.id
                ));
            }
            if rendered.contains('$') {
                failures.push(format!(
                    "exam {} q {}: stray '$' in rendered prompt",
                    exam.id, q.id
                ));
            }
        }
        // Full paper of correct answers must score 100%.
        checks += 1;
        let mut answers = HashMap::new();
        for q in &exam.questions {
            let a = if q.qtype == "choice" {
                letter_for(q.answer_index.unwrap_or(0)).to_string()
            } else {
                q.display.clone()
            };
            answers.insert(q.id.clone(), a);
        }
        let report = build_report(
            exam,
            SubmitRequest {
                answers,
                elapsed_secs: Some(600),
            },
        );
        if report.correct_count as usize != exam.questions.len()
            || (report.score_pct - 100.0).abs() > 0.01
        {
            failures.push(format!(
                "exam {}: perfect paper did not score 100%",
                exam.id
            ));
        }
        let blank = build_report(
            exam,
            SubmitRequest {
                answers: HashMap::new(),
                elapsed_secs: Some(60),
            },
        );
        if blank.correct_count != 0 || blank.skipped_count as usize != exam.questions.len() {
            failures.push(format!(
                "exam {}: blank paper should score 0 and count skips",
                exam.id
            ));
        }
    }

    // ---- Labs: every drill answer verified via the same grader used by TUI/CLI ----
    let mut lab_tasks = 0u64;
    for lab in ds.labs.labs() {
        for cat in &lab.categories {
            for task in &cat.tasks {
                checks += 1;
                lab_tasks += 1;
                let good = if task.qtype == "choice" {
                    letter_for(task.correct.unwrap_or(0)).to_string()
                } else {
                    task.answer
                        .iter()
                        .map(|v| format_number(*v))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let res = check_lab_task(task, &good);
                if !res.correct {
                    failures.push(format!(
                        "lab {} task {}: stored answer '{}' rejected",
                        lab.id, task.id, good
                    ));
                }
                let bad = if task.qtype == "choice" {
                    letter_for((task.correct.unwrap_or(0) + 1) % task.options.len().max(2))
                        .to_string()
                } else {
                    task.answer
                        .iter()
                        .map(|v| format_number(v + 1.0))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                if check_lab_task(task, &bad).correct {
                    failures.push(format!(
                        "lab {} task {}: wrong answer accepted",
                        lab.id, task.id
                    ));
                }
                if task.explain.trim().is_empty() {
                    failures.push(format!(
                        "lab {} task {}: missing explanation",
                        lab.id, task.id
                    ));
                }
            }
        }
        if lab.formulas.is_empty() || lab.facts.is_empty() {
            failures.push(format!("lab {}: missing formulas or facts", lab.id));
        }
    }

    // ---- Playbooks ----
    let mut playbook_pages = 0u64;
    for mode in BLITZ_MODES {
        let pages = ds.playbooks.pages(mode);
        if pages.len() < 4 {
            failures.push(format!(
                "playbook '{mode}': expected at least 4 pages, found {}",
                pages.len()
            ));
        }
        for p in pages {
            checks += 1;
            playbook_pages += 1;
            if p.lines.is_empty() {
                failures.push(format!("playbook '{mode}' page '{}' is empty", p.label));
            }
        }
    }

    let ok = failures.is_empty();
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "ok": ok,
                "checks": checks,
                "seeds_per_mode_level": seeds,
                "blitz_tasks": blitz_tasks,
                "exam_questions": exam_questions,
                "exam_papers": ds.exams.exams().len(),
                "lab_drills": lab_tasks,
                "labs": ds.labs.labs().len(),
                "playbook_pages": playbook_pages,
                "failures": failures,
            }))
            .unwrap()
        );
    } else {
        println!("Lattice selftest — {} checks", checks);
        println!(
            "  blitz: {} generated tasks ({} modes × 3 tiers × {} seeds) + session miss/retry flow",
            blitz_tasks,
            BLITZ_MODES.len(),
            seeds
        );
        println!(
            "  exams: {} papers · {} questions verified + perfect/blank papers",
            ds.exams.exams().len(),
            exam_questions
        );
        println!(
            "  labs:  {} labs · {} drills verified",
            ds.labs.labs().len(),
            lab_tasks
        );
        println!(
            "  playbooks: {} pages across {} modes",
            playbook_pages,
            BLITZ_MODES.len()
        );
        if ok {
            println!("RESULT: OK ✓");
        } else {
            println!("RESULT: {} FAILURE(S)", failures.len());
            for f in &failures {
                println!("  ✗ {f}");
            }
        }
    }
    Ok(if ok { 0 } else { 1 })
}
