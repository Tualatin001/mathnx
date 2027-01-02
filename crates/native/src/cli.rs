//! `mathnx` — headless CLI and automated exercise verifier.
//!
//! The browser page is the human interface; every exercise bank, generator,
//! drill, exam question, blitz mode, course session and STEM simulation is
//! exercised deterministically here and in `cargo test`.

use mathnx_content::blitz::{self, AnswerRequest, BlitzStore, StartRequest, BLITZ_MODES};
use mathnx_content::data;
use mathnx_content::exams::{self, CheckRequest, ExamBank};
use mathnx_content::labs::{check_lab_task, LabBank};
use mathnx_content::quiz;
use mathnx_content::trainer_challenges;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Suite {
    passed: usize,
    failed: usize,
    failures: Vec<String>,
    seed: String,
    detail: bool,
}

impl Suite {
    fn new(seed: String, detail: bool) -> Self {
        Self {
            passed: 0,
            failed: 0,
            failures: Vec::new(),
            seed,
            detail,
        }
    }
    fn check(&mut self, ok: bool, label: impl Into<String>, detail: impl Into<String>) {
        let label = label.into();
        if ok {
            self.passed += 1;
            if self.detail {
                println!("  ✓ {label}");
            }
        } else {
            self.failed += 1;
            let msg = format!("{label}: {}", detail.into());
            println!("  ✗ {msg}");
            self.failures.push(msg);
        }
    }
    fn section(&self, title: &str) {
        if self.detail {
            println!("\n{title}");
        }
    }
}

fn repo_root() -> Option<PathBuf> {
    let from_manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if from_manifest.join("data").is_dir() {
        return Some(from_manifest.canonicalize().unwrap_or(from_manifest));
    }
    let cwd = std::env::current_dir().ok()?;
    if cwd.join("data").is_dir() {
        Some(cwd)
    } else {
        None
    }
}

fn validate_task_shape(s: &mut Suite, where_: &str, t: &mathnx_content::model::Task) {
    s.check(!t.id.is_empty(), format!("{where_}: id"), "empty id");
    s.check(
        !t.topic.is_empty(),
        format!("{where_}: topic"),
        "empty topic",
    );
    s.check(
        !t.title.trim().is_empty(),
        format!("{where_}: title"),
        "empty title",
    );
    s.check(
        !t.prompt.trim().is_empty(),
        format!("{where_}: prompt"),
        "empty prompt",
    );
    s.check(
        !t.solution.trim().is_empty(),
        format!("{where_}: solution"),
        "empty solution",
    );
    s.check(
        !t.explain.trim().is_empty(),
        format!("{where_}: explain"),
        "empty explain",
    );
    s.check(!t.hints.is_empty(), format!("{where_}: hints"), "no hints");
    s.check(
        !t.prompt.contains("undefined") && !t.prompt.contains("NaN"),
        format!("{where_}: prompt finite"),
        "undefined/NaN in prompt",
    );
    for (i, h) in t.hints.iter().enumerate() {
        s.check(
            !h.contains("undefined") && !h.contains("NaN"),
            format!("{where_}: hint {i} finite"),
            "undefined/NaN in hint",
        );
    }
    if t.is_choice() {
        let options = &t.options;
        s.check(
            options.len() >= 2,
            format!("{where_}: choices"),
            "fewer than two choices",
        );
        let idx = t.correct_index.unwrap_or(usize::MAX);
        s.check(
            idx < options.len(),
            format!("{where_}: correct_index"),
            format!("index {idx} out of range {}", options.len()),
        );
        s.check(
            options.iter().all(|o| !o.label().trim().is_empty()),
            format!("{where_}: option labels"),
            "empty option label",
        );
        s.check(
            options.iter().all(|o| !o.reason.trim().is_empty()),
            format!("{where_}: option reasons"),
            "empty option reason",
        );
    } else {
        let a = t.answer.unwrap_or(f64::NAN);
        s.check(
            a.is_finite(),
            format!("{where_}: answer finite"),
            format!("answer {a}"),
        );
        s.check(
            !t.display_answer().trim().is_empty(),
            format!("{where_}: display answer"),
            "empty display",
        );
        for (i, m) in t.mistakes.iter().enumerate() {
            s.check(
                m.value.is_finite(),
                format!("{where_}: mistake {i} finite"),
                format!("{}", m.value),
            );
            let scale = t.tolerance().max(1e-6);
            s.check(
                (m.value - a).abs() > scale,
                format!("{where_}: mistake {i} differs from answer"),
                format!("{} vs {a}", m.value),
            );
            s.check(
                !m.reason.trim().is_empty() && !m.reason.contains("undefined"),
                format!("{where_}: mistake {i} reason"),
                "empty/undefined reason",
            );
        }
    }
}

fn grade_task(s: &mut Suite, where_: &str, t: &mathnx_content::model::Task) {
    if t.is_choice() {
        let correct = t.correct_index.unwrap_or(0);
        let g = quiz::grade_choice(t, correct);
        s.check(
            g.correct,
            format!("{where_}: correct choice accepted"),
            g.expected_display.clone(),
        );
        if t.options.len() > 1 {
            let wrong = (correct + 1) % t.options.len();
            let g = quiz::grade_choice(t, wrong);
            s.check(
                !g.correct,
                format!("{where_}: wrong choice rejected"),
                "wrong choice accepted",
            );
        }
    } else {
        let a = t.answer.unwrap_or(f64::NAN);
        let raw = if let Some(d) = &t.answer_display {
            if mathnx_content::quiz::parse_numeric(d).is_some() {
                d.clone()
            } else {
                format!("{a}")
            }
        } else {
            format!("{a}")
        };
        let g = quiz::grade_numeric(t, &raw);
        s.check(
            g.correct,
            format!("{where_}: answer {raw} accepted"),
            format!("expected {}", t.display_answer()),
        );
        if let Some(m) = t.mistakes.first() {
            let g = quiz::grade_numeric(t, &format!("{}", m.value));
            s.check(
                !g.correct,
                format!("{where_}: mistake rejected"),
                "mistake accepted as correct",
            );
            s.check(
                g.diagnosis.is_some(),
                format!("{where_}: mistake diagnosis"),
                "no diagnosis for known mistake",
            );
        }
        let wrong_raw = "999999".to_string();
        let g = quiz::grade_numeric(t, &wrong_raw);
        s.check(
            !g.correct,
            format!("{where_}: wrong value rejected"),
            "wrong value accepted",
        );
    }
}

fn verify_quiz(s: &mut Suite, seeds: usize) {
    s.section("Quiz templates, curated gems & topic generation");
    let seed_list: Vec<String> = (0..seeds).map(|i| format!("{}:{}", s.seed, i)).collect();
    let templates = data::templates();
    s.check(
        templates.len() >= 57,
        "template count",
        format!("found {}", templates.len()),
    );
    for tpl in templates {
        for level in 1..=3u8 {
            for seed in &seed_list {
                let task = quiz::expand_template(tpl, level, seed);
                let w = format!("template {} L{level} seed {seed}", tpl.id);
                validate_task_shape(s, &w, &task);
                grade_task(s, &w, &task);
            }
        }
    }
    let curated = data::curated_tasks();
    s.check(
        curated.len() >= 36,
        "curated count",
        format!("found {}", curated.len()),
    );
    for t in curated {
        validate_task_shape(s, &format!("curated {}", t.id), t);
        grade_task(s, &format!("curated {}", t.id), t);
    }
    // Canonical procedural registry: all 147 families across levels & seeds.
    let family_ids = quiz::all_generator_ids();
    s.check(
        family_ids.len() == 147,
        "procedural registry 147 families",
        format!("{}", family_ids.len()),
    );
    let mut unique = BTreeSet::new();
    let mut per_topic: BTreeMap<String, usize> = BTreeMap::new();
    for id in &family_ids {
        s.check(
            unique.insert(id.to_string()),
            format!("unique generator id {id}"),
            "duplicate id",
        );
        for level in 1..=3u8 {
            for seed in &seed_list {
                let Some(task) = quiz::generate_question_by_id(id, &format!("{seed}:{id}"), level)
                else {
                    s.check(
                        false,
                        format!("family {id} L{level} seed {seed}"),
                        "generator missing",
                    );
                    continue;
                };
                let w = format!("family {id} L{level} seed {seed}");
                validate_task_shape(s, &w, &task);
                grade_task(s, &w, &task);
                if level == 2 && seed == &seed_list[0] {
                    *per_topic.entry(task.topic.clone()).or_default() += 1;
                }
            }
        }
    }
    let topic_ids: BTreeSet<String> = data::topics().iter().map(|t| t.id.clone()).collect();
    for (topic, actual) in &per_topic {
        s.check(
            topic_ids.contains(topic),
            format!("family topic {topic} registered"),
            "not in topics.yaml",
        );
        let meta_count = data::topic(topic).map(|t| t.count).unwrap_or(0);
        let curated_n = data::curated_tasks()
            .iter()
            .filter(|t| &t.topic == topic)
            .count()
            + if topic == "mixed" {
                data::curated_tasks().len()
            } else {
                0
            };
        let expected = if topic == "mixed" {
            147 + data::curated_tasks().len()
        } else {
            *actual + curated_n
        };
        s.check(
            meta_count >= *actual && meta_count <= expected.max(meta_count),
            format!("topic {topic} count metadata"),
            format!("meta {meta_count}, procedural {actual}"),
        );
    }
    // Topic builder paths
    for topic in data::topics() {
        let tasks = quiz::generate_quiz(&quiz::GenerateRequest {
            topic: Some(topic.id.clone()),
            unit: None,
            level: Some(2),
            count: Some(8),
            seed: Some(format!("{}-{}", s.seed, topic.id)),
        });
        s.check(
            !tasks.is_empty(),
            format!("topic {} generates tasks", topic.id),
            "empty quiz",
        );
        for (i, t) in tasks.iter().enumerate() {
            validate_task_shape(s, &format!("topic {} task {i}", topic.id), t);
            grade_task(s, &format!("topic {} task {i}", topic.id), t);
        }
    }
    // Daily mix & POTD
    let daily = quiz::generate_daily_mix(&s.seed, 10);
    s.check(
        daily.len() == 10,
        "daily mix length",
        format!("{}", daily.len()),
    );
    for (i, t) in daily.iter().enumerate() {
        validate_task_shape(s, &format!("daily {i}"), t);
        grade_task(s, &format!("daily {i}"), t);
    }
    let potd = quiz::problem_of_the_day("2026-12-30");
    validate_task_shape(s, "potd", &potd);
    grade_task(s, "potd", &potd);
    // Topic count metadata consistency
    let totals = data::topics_file().counts.clone();
    s.check(
        totals.curated == curated.len(),
        "topic count curated",
        format!("{} != {}", totals.curated, curated.len()),
    );
    s.check(
        totals.procedural == 147,
        "procedural count preserved",
        format!("{}", totals.procedural),
    );
    s.check(
        totals.all == 183 && totals.curated == 36,
        "topic totals 183",
        format!("{} / {}", totals.all, totals.curated),
    );
}

fn verify_courses_and_paths(s: &mut Suite) {
    s.section("Calculus course, deep lessons, guided paths");
    let units = data::calculus_units();
    s.check(
        units.len() == 7,
        "calculus units",
        format!("{}", units.len()),
    );
    let animations: BTreeSet<&str> = data::animations().iter().map(|a| a.id.as_str()).collect();
    for unit in units {
        s.check(
            !unit.lesson.intro.trim().is_empty(),
            format!("unit {} intro", unit.id),
            "empty",
        );
        s.check(
            unit.lesson.big_ideas.len() >= 3,
            format!("unit {} ideas", unit.id),
            "too few ideas",
        );
        s.check(
            !unit.lesson.formulas.is_empty(),
            format!("unit {} formulas", unit.id),
            "none",
        );
        s.check(
            !unit.lesson.example.steps.is_empty(),
            format!("unit {} example", unit.id),
            "none",
        );
        for anim in &unit.lesson.animations {
            s.check(
                animations.contains(anim.as_str()),
                format!("unit {} animation {anim}", unit.id),
                "unknown animation",
            );
        }
        for lesson in &unit.lesson.deep_dive_lessons {
            s.check(
                data::deep_lesson(lesson).is_some(),
                format!("unit {} deep lesson {lesson}", unit.id),
                "missing deep lesson",
            );
        }
        let practice = quiz::generate_unit_tasks(&unit.id, 20, &s.seed, false);
        s.check(
            practice.len() == 20,
            format!("unit {} practice 20", unit.id),
            format!("{}", practice.len()),
        );
        for (i, t) in practice.iter().enumerate() {
            validate_task_shape(s, &format!("practice {} {i}", unit.id), t);
            grade_task(s, &format!("practice {} {i}", unit.id), t);
        }
        let test = quiz::generate_unit_tasks(&unit.id, 24, &s.seed, true);
        s.check(
            test.len() == 24,
            format!("unit {} test 24", unit.id),
            format!("{}", test.len()),
        );
        for (i, t) in test.iter().enumerate() {
            validate_task_shape(s, &format!("test {} {i}", unit.id), t);
            grade_task(s, &format!("test {} {i}", unit.id), t);
        }
    }
    let final_tasks = quiz::generate_final_tasks(&s.seed);
    s.check(
        final_tasks.len() == 32,
        "final 32 tasks",
        format!("{}", final_tasks.len()),
    );
    for (i, t) in final_tasks.iter().enumerate() {
        validate_task_shape(s, &format!("final {i}"), t);
        grade_task(s, &format!("final {i}"), t);
    }
    let lessons = data::deep_lessons();
    s.check(
        lessons.len() == 18,
        "deep lessons 18",
        format!("{}", lessons.len()),
    );
    for lesson in &lessons {
        let ids = data::inline_check_ids(&lesson.id);
        s.check(
            ids.len() == 2,
            format!("lesson {} inline checks", lesson.id),
            format!("{}", ids.len()),
        );
        let checks = quiz::inline_check_tasks(&lesson.id, &s.seed);
        s.check(
            checks.len() == ids.len(),
            format!("lesson {} inline generated", lesson.id),
            format!("{}", checks.len()),
        );
        for (i, t) in checks.iter().enumerate() {
            validate_task_shape(s, &format!("inline {} {i}", lesson.id), t);
            grade_task(s, &format!("inline {} {i}", lesson.id), t);
        }
        if let Some(a) = &lesson.animation {
            s.check(
                animations.contains(a.id.as_str()),
                format!("lesson {} animation {}", lesson.id, a.id),
                "unknown animation ref",
            );
        }
        let js_names = known_js_generator_ids();
        for g in &lesson.practice.generators {
            let known = data::templates()
                .iter()
                .any(|t| &t.id == g || t.tags.iter().any(|tag| tag == g))
                || data::curated_tasks().iter().any(|t| {
                    &t.id == g
                        || t.meta.as_ref().and_then(|m| m.problem_id.as_deref()) == Some(g.as_str())
                })
                || js_names.contains(g.as_str());
            s.check(
                known,
                format!("lesson {} generator {g}", lesson.id),
                "unknown practice generator",
            );
        }
    }
    let paths = data::paths();
    s.check(
        paths.len() == 7,
        "guided paths 7",
        format!("{}", paths.len()),
    );
    for path in paths {
        s.check(
            !path.steps.is_empty(),
            format!("path {} steps", path.id),
            "none",
        );
        for step in &path.steps {
            s.check(
                step.href.starts_with('#'),
                format!("path {} step {} href", path.id, step.id),
                step.href.clone(),
            );
            s.check(
                !step.title.trim().is_empty(),
                format!("path {} step {} title", path.id, step.id),
                "empty",
            );
            let kind_ok = matches!(
                step.kind.as_str(),
                "deep"
                    | "lab"
                    | "trainer"
                    | "blitz"
                    | "quiz"
                    | "problem"
                    | "unit-test"
                    | "final"
                    | "exam"
                    | "animation"
                    | "lesson"
                    | "path"
            );
            s.check(
                kind_ok,
                format!("path {} step {} kind", path.id, step.id),
                step.kind.clone(),
            );
        }
    }
}

fn verify_lessons_labs(s: &mut Suite) {
    s.section("Lab banks & interactive labs data");
    let bank = LabBank::load();
    s.check(
        bank.labs().len() == 7,
        "labs count",
        format!("{}", bank.labs().len()),
    );
    s.check(
        bank.task_count() == 161,
        "lab drills 161",
        format!("{}", bank.task_count()),
    );
    for lab in bank.labs() {
        s.check(
            !lab.categories.is_empty(),
            format!("lab {} categories", lab.id),
            "none",
        );
        s.check(
            !lab.formulas.is_empty(),
            format!("lab {} formulas", lab.id),
            "none",
        );
        s.check(
            !lab.facts.is_empty(),
            format!("lab {} facts", lab.id),
            "none",
        );
        for cat in &lab.categories {
            for t in &cat.tasks {
                let w = format!("lab {} / {} / {}", lab.id, cat.id, t.id);
                s.check(!t.prompt.trim().is_empty(), format!("{w}: prompt"), "empty");
                s.check(!t.hint.trim().is_empty(), format!("{w}: hint"), "empty");
                s.check(
                    !t.solution.trim().is_empty(),
                    format!("{w}: solution"),
                    "empty",
                );
                let raw = if t.qtype == "choice" {
                    let idx = t.correct.unwrap_or(usize::MAX);
                    s.check(
                        idx < t.options.len(),
                        format!("{w}: correct"),
                        format!("{idx} out of range"),
                    );
                    ((b'A' + idx.min(25) as u8) as char).to_string()
                } else {
                    t.answer
                        .iter()
                        .map(|v| format!("{v}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let check = check_lab_task(t, &raw);
                s.check(
                    check.correct,
                    format!("{w}: expected answer accepted"),
                    format!("raw '{raw}' expected {}", check.expected_display),
                );
                if t.qtype == "choice" {
                    let wrong = (t.correct.unwrap_or(0) + 1) % t.options.len().max(1);
                    let c = check_lab_task(t, &((b'A' + wrong as u8) as char).to_string());
                    s.check(
                        !c.correct,
                        format!("{w}: wrong choice rejected"),
                        "wrong accepted",
                    );
                } else {
                    let mut bad = t.answer.clone();
                    if let Some(first) = bad.first_mut() {
                        *first += 1000.0;
                    }
                    let bad_raw = bad
                        .iter()
                        .map(|v| format!("{v}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let c = check_lab_task(t, &bad_raw);
                    s.check(
                        !c.correct,
                        format!("{w}: wrong answer rejected"),
                        "wrong numeric accepted",
                    );
                }
            }
        }
    }
    let lessons = data::lab_lessons();
    s.check(
        lessons.len() == 7,
        "lab mini lessons",
        format!("{}", lessons.len()),
    );
    for lab in bank.labs() {
        let l = lessons.get(&lab.id);
        s.check(
            l.is_some(),
            format!("lab {} mini-lesson", lab.id),
            "missing",
        );
        if let Some(l) = l {
            s.check(
                !l.big_ideas.is_empty() && !l.formulas.is_empty(),
                format!("lab {} mini-lesson content", lab.id),
                "empty",
            );
        }
    }
}

fn verify_exams(s: &mut Suite) {
    s.section("Exam Hall canonical papers");
    let bank = match ExamBank::from_yaml(data::EXAMS_YAML) {
        Ok(b) => b,
        Err(e) => {
            s.check(false, "exam bank parses", e);
            return;
        }
    };
    s.check(
        bank.exams().len() == 7,
        "exam papers 7",
        format!("{}", bank.exams().len()),
    );
    let mut total_q = 0usize;
    for exam in bank.exams() {
        s.check(
            !exam.questions.is_empty(),
            format!("exam {} questions", exam.id),
            "none",
        );
        let mut answers = HashMap::new();
        for q in &exam.questions {
            total_q += 1;
            let w = format!("exam {} / {}", exam.id, q.id);
            s.check(!q.prompt.trim().is_empty(), format!("{w}: prompt"), "empty");
            s.check(
                !q.solution.trim().is_empty(),
                format!("{w}: solution"),
                "empty",
            );
            s.check(!q.hints.is_empty(), format!("{w}: hints"), "none");
            let raw = if q.qtype == "choice" {
                let idx = q.answer_index.unwrap_or(usize::MAX);
                s.check(
                    idx < q.options.as_ref().map(|o| o.len()).unwrap_or(0),
                    format!("{w}: answer_index"),
                    format!("{idx}"),
                );
                ((b'A' + idx.min(25) as u8) as char).to_string()
            } else {
                q.display.clone()
            };
            let resp = exams::check_question(
                exam,
                CheckRequest {
                    question_id: q.id.clone(),
                    answer: raw.clone(),
                },
            );
            match resp {
                Ok(r) => s.check(
                    r.correct,
                    format!("{w}: correct answer accepted"),
                    format!("raw '{raw}' expected {}", r.expected_display),
                ),
                Err((code, e)) => s.check(
                    false,
                    format!("{w}: check API"),
                    format!("HTTP {code}: {e}"),
                ),
            }
            answers.insert(q.id.clone(), raw);
        }
        let rep = exams::build_report(
            exam,
            exams::SubmitRequest {
                answers,
                elapsed_secs: Some(1),
            },
        );
        s.check(
            rep.correct_count as usize == rep.total,
            format!("exam {} perfect report", exam.id),
            format!("{} / {}", rep.correct_count, rep.total),
        );
    }
    s.check(
        total_q >= 50,
        "exam questions preserved",
        format!("{total_q}"),
    );
}

fn known_js_generator_ids() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(root) = repo_root() else { return out };
    let Ok(raw) = std::fs::read_to_string(root.join("data/tasks/scope.yaml")) else {
        return out;
    };
    let Ok(v) = serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&raw) else {
        return out;
    };
    if let Some(ported) = v.get("ported_templates").and_then(|x| x.as_sequence()) {
        for entry in ported {
            if let Some(covers) = entry.get("covers_js").and_then(|x| x.as_sequence()) {
                for c in covers {
                    if let Some(s) = c.as_str() {
                        out.insert(s.to_string());
                        if let Some(t) = s.strip_prefix("aux-") {
                            out.insert(t.to_string());
                        }
                    }
                }
            }
        }
    }
    if let Some(scoped) = v
        .get("scoped_out")
        .and_then(|x| x.get("js_generator_families"))
        .and_then(|x| x.as_sequence())
    {
        for c in scoped {
            if let Some(s) = c.as_str() {
                out.insert(s.to_string());
                if let Some(t) = s.strip_prefix("aux-") {
                    out.insert(t.to_string());
                }
            }
        }
    }
    out
}

fn verify_blitz(s: &mut Suite, seeds: usize) {
    s.section("Marathon blitz engine (all modes, levels, sessions)");
    for mode in BLITZ_MODES {
        s.check(
            blitz::mode_info(mode).is_some(),
            format!("blitz mode info {mode}"),
            "missing metadata",
        );
        for level in 1..=3u8 {
            for i in 0..seeds {
                let seed = (hash(&format!("{}:{}:{}", s.seed, mode, i)) % 9_000_000) + 1000;
                let dbg = match blitz::task_preview(mode, level, seed) {
                    Ok(t) => t,
                    Err(e) => {
                        s.check(false, format!("blitz {mode} L{level} task"), e);
                        continue;
                    }
                };
                s.check(
                    !dbg.task.instruction.trim().is_empty(),
                    format!("blitz {mode} L{level}: instruction"),
                    "empty",
                );
                s.check(
                    !dbg.hint.trim().is_empty(),
                    format!("blitz {mode} L{level}: hint"),
                    "empty",
                );
                s.check(
                    !dbg.explanation.trim().is_empty(),
                    format!("blitz {mode} L{level}: explanation"),
                    "empty",
                );
                s.check(
                    !dbg.expected.is_empty(),
                    format!("blitz {mode} L{level}: expected"),
                    "empty",
                );
                s.check(
                    dbg.expected.len() == dbg.task.fields.len(),
                    format!("blitz {mode} L{level}: field count"),
                    format!("{} vs {}", dbg.expected.len(), dbg.task.fields.len()),
                );
                let ok = blitz::grade_expected(
                    &dbg.expected,
                    &blitz::expected_to_answers(&dbg.expected),
                );
                s.check(
                    ok,
                    format!("blitz {mode} L{level}: grade expected"),
                    "expected answers rejected",
                );
                let mut wrong: Vec<String> =
                    dbg.expected.iter().map(|v| (v + 7).to_string()).collect();
                if wrong.is_empty() {
                    wrong.push("1".into());
                }
                s.check(
                    !blitz::grade_expected(&dbg.expected, &wrong),
                    format!("blitz {mode} L{level}: reject wrong"),
                    "wrong answers accepted",
                );
            }
        }
    }
    // Full session exercise for every mode
    for mode in BLITZ_MODES {
        let mut store = BlitzStore::new();
        let seed = (hash(&format!("session:{}:{}", s.seed, mode)) % 100_000) + 7;
        let start = match store.start(StartRequest {
            mode: mode.into(),
            duration_secs: Some(300),
            seed: Some(seed),
        }) {
            Ok(v) => v,
            Err(e) => {
                s.check(false, format!("blitz session start {mode}"), e.message);
                continue;
            }
        };
        s.check(
            !start.task.hint.is_empty(),
            format!("blitz session {mode}: hint"),
            "empty",
        );
        let sid = start.session_id.clone();
        let task = start.task.clone();
        let expected = store.peek_expected(&sid).unwrap_or_default();
        s.check(
            start.task.answer_prefixes.len() == expected.len(),
            format!("blitz session {mode}: prefixes"),
            "count mismatch",
        );
        let answer = blitz::expected_to_answers(&expected);
        let resp = store.answer(AnswerRequest {
            session_id: sid.clone(),
            task_id: task.id.clone(),
            answer,
            elapsed_ms: Some(100),
        });
        match resp {
            Ok(r) => {
                s.check(
                    r.correct && r.solved >= 1,
                    format!("blitz session {mode}: correct answer"),
                    "not accepted",
                );
                if let Some(next) = r.next_task {
                    let expected2 = store.peek_expected(&sid).unwrap_or_default();
                    let resp2 = store.answer(AnswerRequest {
                        session_id: sid.clone(),
                        task_id: next.id.clone(),
                        answer: blitz::expected_to_answers(&expected2),
                        elapsed_ms: Some(120),
                    });
                    match resp2 {
                        Ok(r2) => s.check(
                            r2.correct,
                            format!("blitz session {mode}: second task"),
                            "not accepted",
                        ),
                        Err(e) => s.check(
                            false,
                            format!("blitz session {mode}: second answer"),
                            e.message,
                        ),
                    }
                }
            }
            Err(e) => s.check(false, format!("blitz session {mode}: answer"), e.message),
        }
        match store.finish(&sid) {
            Ok(sum) => s.check(
                sum.solved >= 1 && sum.attempts >= 1 && !sum.rank.is_empty(),
                format!("blitz session {mode}: summary"),
                "bad summary",
            ),
            Err(e) => s.check(false, format!("blitz session {mode}: finish"), e.message),
        }
    }
}

fn hash(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn verify_presets(s: &mut Suite) {
    s.section("Graph Studio presets & expression engine");
    let presets = data::presets();
    s.check(
        presets.len() >= 12,
        "preset count",
        format!("{}", presets.len()),
    );
    for p in presets {
        s.check(
            !p.title.trim().is_empty() && !p.items.is_empty(),
            format!("preset {} content", p.id),
            "empty",
        );
        let lines = mathnx_content::expr::parse_preset(p);
        s.check(
            lines.len() == p.items.len(),
            format!("preset {} lines", p.id),
            format!("{} vs {}", lines.len(), p.items.len()),
        );
        let errs: Vec<String> = lines.iter().flat_map(|l| l.error.clone()).collect();
        s.check(
            errs.is_empty(),
            format!("preset {} parses cleanly", p.id),
            errs.join("; "),
        );
        let sliders: BTreeMap<String, f64> = lines
            .iter()
            .filter_map(|l| l.slider.as_ref().map(|sl| (sl.name.clone(), sl.value)))
            .collect();
        let view = (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max);
        let scene = mathnx_content::expr::build_scene(&lines, &sliders, view);
        s.check(
            !scene.draws.is_empty(),
            format!("preset {} draws", p.id),
            "no draws",
        );
        let mut sampled = 0;
        for d in &scene.draws {
            match d {
                mathnx_content::expr::Draw::Polyline { points, .. } => {
                    if points.iter().all(|(x, y)| x.is_finite() && y.is_finite()) {
                        sampled += 1;
                    }
                }
                mathnx_content::expr::Draw::Dot { x, y, .. } => {
                    if x.is_finite() && y.is_finite() {
                        sampled += 1;
                    }
                }
            }
        }
        s.check(
            sampled > 0,
            format!("preset {} finite geometry", p.id),
            "no finite draw primitives",
        );
    }
}

fn verify_trainers(s: &mut Suite) {
    s.section("Training grounds");
    let trainers = data::trainers();
    s.check(
        trainers.len() == 6,
        "trainer count",
        format!("{}", trainers.len()),
    );
    let modes: Vec<&str> = trainers.iter().map(|t| t.mode.as_str()).collect();
    for m in ["forge", "systems", "matrix", "numberline"] {
        s.check(
            modes.contains(&m),
            format!("interactive trainer {m} metadata"),
            "missing",
        );
    }
    for t in trainers {
        if matches!(t.mode.as_str(), "mental" | "numbertheory") {
            let generated = quiz::generate_quiz(&quiz::GenerateRequest {
                topic: Some(t.mode.clone()),
                unit: None,
                level: Some(2),
                count: Some(8),
                seed: Some(format!("{}-{}", s.seed, t.mode)),
            });
            s.check(
                generated.len() == 8,
                format!("trainer {} generated tasks", t.mode),
                format!("{}", generated.len()),
            );
            continue;
        }
        let tasks = data::trainer_tasks(&t.mode);
        s.check(
            tasks.is_some(),
            format!("trainer {} task set", t.mode),
            "missing set",
        );
        if let Some(tasks) = tasks {
            s.check(
                !tasks.is_empty(),
                format!("trainer {} has tasks", t.mode),
                "empty",
            );
            for (i, task) in tasks.iter().enumerate() {
                validate_task_shape(s, &format!("trainer {} task {i}", t.mode), task);
                grade_task(s, &format!("trainer {} task {i}", t.mode), task);
            }
        }
    }
    let animations = data::animations();
    s.check(
        animations.len() == 14,
        "animations 14",
        format!("{}", animations.len()),
    );
    for a in animations {
        s.check(
            !a.title.trim().is_empty() && !a.blurb.trim().is_empty() && !a.prompt.trim().is_empty(),
            format!("animation {} metadata", a.id),
            "empty",
        );
    }
    let marathons = data::marathons();
    s.check(
        marathons.modes.len() == 9 && marathons.durations.len() == 3,
        "marathon metadata",
        format!(
            "{} modes {} durations",
            marathons.modes.len(),
            marathons.durations.len()
        ),
    );
    for m in &marathons.modes {
        let pb = data::playbooks().get(&m.id);
        s.check(pb.is_some(), format!("playbook {}", m.id), "missing");
        if let Some(pages) = pb {
            s.check(
                pages.len() >= 3 && pages.iter().all(|p| !p.lines.is_empty()),
                format!("playbook {} pages", m.id),
                "empty",
            );
        }
    }
}

fn verify_trainer_challenges(s: &mut Suite) {
    s.section("Interactive trainer challenges (forge / systems / matrix / number line)");
    let file = trainer_challenges::file();
    s.check(
        trainer_challenges::validate(file).is_ok(),
        "trainer_challenges.yaml validates",
        format!("{:?}", trainer_challenges::validate(file).err()),
    );
    s.check(
        file.forge.len() == 8,
        "forge challenges",
        format!("{}", file.forge.len()),
    );
    s.check(
        file.systems.len() == 5,
        "systems challenges",
        format!("{}", file.systems.len()),
    );
    s.check(
        file.matrix.len() == 5,
        "matrix challenges",
        format!("{}", file.matrix.len()),
    );
    s.check(
        file.numberline.len() == 5,
        "numberline challenges",
        format!("{}", file.numberline.len()),
    );
    for ch in &file.forge {
        let expr = trainer_challenges::build_forge_expression(&ch.base, &ch.blocks);
        let m = trainer_challenges::compute_forge_match(&expr, &ch.target_expr, &ch.view);
        s.check(
            m.pass,
            format!("forge {} reference solution matches target", ch.id),
            format!("{}%", m.pct),
        );
        s.check(
            !ch.hint.is_empty() && !ch.brief.is_empty(),
            format!("forge {} copy", ch.id),
            "empty hint/brief",
        );
    }
    for ch in &file.systems {
        s.check(
            ch.correct < ch.options.len(),
            format!("systems {} correct option", ch.id),
            format!("{} / {}", ch.correct, ch.options.len()),
        );
        s.check(
            ch.check_choice(ch.correct),
            format!("systems {} correct accepted", ch.id),
            "rejected",
        );
        if ch.options.len() > 1 {
            let wrong = (ch.correct + 1) % ch.options.len();
            s.check(
                !ch.check_choice(wrong),
                format!("systems {} wrong rejected", ch.id),
                "accepted",
            );
        }
        let scene = ch.scene(&ch.default_sliders());
        s.check(
            !scene.draws.is_empty(),
            format!("systems {} renders", ch.id),
            "no draw primitives",
        );
    }
    for ch in &file.matrix {
        let target = ch.target;
        s.check(
            ch.check(&target),
            format!("matrix {} target accepted", ch.id),
            "rejected",
        );
        let mut wrong = target;
        wrong[0][0] += 1.0;
        s.check(
            !ch.check(&wrong),
            format!("matrix {} wrong matrix rejected", ch.id),
            "accepted",
        );
        s.check(
            ch.det().is_finite() && ch.area().is_finite(),
            format!("matrix {} stats finite", ch.id),
            "non-finite",
        );
    }
    for ch in &file.numberline {
        let start = (ch.start.x, ch.start.y);
        let end = (ch.end.x, ch.end.y);
        let target_endpoints = (
            (ch.target.a.x, ch.target.a.y),
            (ch.target.b.x, ch.target.b.y),
        );
        s.check(
            trainer_challenges::numberline_solved(
                target_endpoints.0,
                target_endpoints.1,
                &ch.target,
            ),
            format!("numberline {} target solved", ch.id),
            "target not aligned",
        );
        s.check(
            !ch.hint.is_empty() && !ch.explanation.is_empty(),
            format!("numberline {} copy", ch.id),
            "empty",
        );
        // Non-target start must not count as solved unless target == start.
        if (start.0 - target_endpoints.0 .0).abs() > 0.5
            || (start.1 - target_endpoints.0 .1).abs() > 0.5
        {
            s.check(
                !trainer_challenges::numberline_solved(start, end, &ch.target),
                format!("numberline {} initial unsolved", ch.id),
                "initial state already solved",
            );
        }
        let snapped = trainer_challenges::snap_numberline_endpoint(
            target_endpoints.0 .0 + 0.1,
            target_endpoints.0 .1,
            target_endpoints.0,
        );
        s.check(
            (snapped.0 - target_endpoints.0 .0).abs() < 1e-9,
            format!("numberline {} magnet snap", ch.id),
            "did not magnetise",
        );
    }
}

fn verify_polymath(s: &mut Suite) {
    s.section("Polymath STEM studio content, lessons, datasets & scenes");
    let rep = mathnx_content::polymath::audit();
    s.check(rep.ok(), "polymath audit", rep.problems.join("; "));
    let c = &rep.counts;
    s.check(c.worlds == 7, "polymath worlds 7", format!("{}", c.worlds));
    s.check(
        c.lessons == 14,
        "polymath lessons 14",
        format!("{}", c.lessons),
    );
    s.check(c.steps == 70, "polymath steps 70", format!("{}", c.steps));
    s.check(
        c.challenges == 21,
        "polymath challenges 21",
        format!("{}", c.challenges),
    );
    s.check(c.paths == 4, "polymath paths 4", format!("{}", c.paths));
    s.check(
        c.sparks == 20,
        "polymath sparks 20",
        format!("{}", c.sparks),
    );
    s.check(
        c.elements == 118,
        "polymath elements 118",
        format!("{}", c.elements),
    );
    s.check(
        c.planets == 8,
        "polymath planets 8",
        format!("{}", c.planets),
    );
    s.check(
        c.co2_years == 67,
        "polymath NOAA CO2 years 67",
        format!("{}", c.co2_years),
    );
    // Exercise every choice and numeric check in the lesson steps using the core helpers.
    let _ = c;
    for lesson in mathnx_content::polymath::lessons() {
        let mut challenges = 0;
        for (si, step) in lesson.steps.iter().enumerate() {
            let w = format!("polymath {}/step{}", lesson.id, si);
            match step.kind {
                mathnx_content::polymath::StepKind::Challenge => {
                    challenges += 1;
                    if !step.options.is_empty() {
                        for (i, o) in step.options.iter().enumerate() {
                            let expected = o.correct;
                            s.check(
                                mathnx_content::polymath::check_choice(step, i) == expected,
                                format!("{w} challenge option {i}"),
                                "choice check mismatch",
                            );
                        }
                        s.check(
                            mathnx_content::polymath::correct_choice_index(step).is_some(),
                            format!("{w} challenge correct option"),
                            "missing correct option",
                        );
                    }
                }
                mathnx_content::polymath::StepKind::Choice => {
                    s.check(
                        !step.options.is_empty(),
                        format!("{w} choice options"),
                        "none",
                    );
                    for (i, o) in step.options.iter().enumerate() {
                        let expected = o.correct;
                        s.check(
                            mathnx_content::polymath::check_choice(step, i) == expected,
                            format!("{w} choice option {i}"),
                            "choice check mismatch",
                        );
                    }
                    s.check(
                        mathnx_content::polymath::correct_choice_index(step).is_some(),
                        format!("{w} choice correct option"),
                        "missing correct option",
                    );
                }
                mathnx_content::polymath::StepKind::Numeric => {
                    let ans = step.answer.unwrap_or(f64::NAN);
                    s.check(ans.is_finite(), format!("{w} numeric answer"), "non-finite");
                    s.check(
                        mathnx_content::polymath::check_numeric_answer(step, &format!("{ans}")),
                        format!("{w} numeric accepted"),
                        "answer rejected",
                    );
                    s.check(
                        !mathnx_content::polymath::check_numeric_answer(
                            step,
                            &format!("{}", ans + 12345.0),
                        ),
                        format!("{w} numeric wrong rejected"),
                        "wrong accepted",
                    );
                }
                _ => {}
            }
        }
        s.check(
            challenges >= 1,
            format!("polymath {} challenges", lesson.id),
            "none",
        );
    }
    // Daily Sparks: verify every spark has a valid answerable payload.
    for sp in mathnx_content::polymath::sparks() {
        s.check(
            !sp.prompt.trim().is_empty(),
            format!("polymath spark {}", sp.id),
            "empty prompt",
        );
        s.check(
            !sp.options.is_empty(),
            format!("polymath spark {} options", sp.id),
            "none",
        );
        s.check(
            sp.options.iter().any(|o| o.correct),
            format!("polymath spark {} correct option", sp.id),
            "no correct option",
        );
        s.check(
            sp.options.iter().filter(|o| o.correct).count() == 1,
            format!("polymath spark {} unique answer", sp.id),
            "multiple correct",
        );
        for o in &sp.options {
            s.check(
                !o.text.trim().is_empty(),
                format!("polymath spark {} option copy", sp.id),
                "empty option",
            );
        }
    }
    // Dataset invariants.
    let reg = mathnx_content::polymath::co2_stats(mathnx_content::polymath::co2());
    s.check(
        (reg.slope - 1.67).abs() < 0.08,
        "NOAA CO2 slope",
        format!("{:.3}", reg.slope),
    );
    s.check(reg.r2 > 0.97, "NOAA CO2 R²", format!("{:.4}", reg.r2));
    s.check(
        (reg.rmse - 4.55).abs() < 0.6,
        "NOAA CO2 RMSE",
        format!("{:.3}", reg.rmse),
    );
    let o = mathnx_content::polymath::element_by_symbol("O")
        .map(|e| e.electronegativity.unwrap_or(0.0))
        .unwrap_or(0.0);
    let cl = mathnx_content::polymath::element_by_symbol("Cl")
        .map(|e| e.electronegativity.unwrap_or(0.0))
        .unwrap_or(0.0);
    s.check(
        o > cl && o > 3.3 && cl > 3.0,
        "periodic electronegativity trend",
        format!("O={o} Cl={cl}"),
    );
    let jup = mathnx_content::polymath::planet("Jupiter");
    s.check(jup.is_some(), "NASA planets Jupiter", "missing");
    if let Some(p) = jup {
        let period = p.period_y;
        s.check(
            (period - 11.86).abs() < 0.4,
            "Kepler Jupiter period",
            format!("{period}"),
        );
    }
}

fn verify_sims(s: &mut Suite, steps: usize) {
    s.section("STEM simulation lab (20 models: 18 KINETICA + 2 MathViz world simulations)");
    let catalog = mathnx_sim::catalog();
    s.check(
        catalog.len() == 20,
        "simulation catalog 20 models",
        format!("{}", catalog.len()),
    );
    let ids: BTreeSet<&str> = catalog.iter().map(|m| m.id).collect();
    s.check(
        ids.len() == catalog.len(),
        "simulation catalog unique ids",
        "duplicates found",
    );
    for meta in &catalog {
        let w = format!("sim {}", meta.id);
        s.check(!meta.params.is_empty(), format!("{w}: params"), "no params");
        s.check(
            !meta.presets.is_empty(),
            format!("{w}: presets"),
            "no presets",
        );
        s.check(
            !meta.formula.trim().is_empty() && !meta.description.trim().is_empty(),
            format!("{w}: metadata"),
            "empty metadata",
        );
        let mut world = match mathnx_runtime::World::new(meta.id, 800.0, 600.0) {
            Ok(w) => w,
            Err(e) => {
                s.check(false, format!("{w}: create"), e.to_string());
                continue;
            }
        };
        // Exercise each preset and action.
        for preset in &meta.presets {
            if let Err(e) = world.apply_preset(preset.name) {
                s.check(false, format!("{w}: preset {}", preset.name), e.to_string());
            }
        }
        for action in &meta.actions {
            if let Err(e) = world.action(action.key) {
                s.check(false, format!("{w}: action {}", action.key), e.to_string());
            }
        }
        // Boundary values for every parameter should stay finite and clamped.
        for p in &meta.params {
            let _ = world.set_param(p.key, p.min);
            let _ = world.set_param(p.key, p.max);
            let _ = world.set_param(p.key, p.default);
        }
        for _ in 0..steps {
            if let Err(e) = world.step(1.0 / 60.0) {
                s.check(false, format!("{w}: step"), e.to_string());
                break;
            }
        }
        let mut non_finite = Vec::new();
        let tele: serde_json::Value =
            serde_json::from_str(&world.telemetry_json()).unwrap_or(serde_json::Value::Null);
        if let Some(items) = tele.as_array() {
            for m in items {
                let label = m.get("label").and_then(|v| v.as_str()).unwrap_or("?");
                let value = m.get("value").and_then(|v| v.as_str()).unwrap_or("?");
                if !value.chars().any(|c| c.is_ascii_digit())
                    || value.contains("NaN")
                    || value.contains("inf")
                    || value.contains("undefined")
                {
                    non_finite.push(format!("{label}={value}"));
                }
            }
        } else {
            non_finite.push("telemetry JSON not an array".into());
        }
        s.check(
            non_finite.is_empty(),
            format!("{w}: telemetry finite after {steps} steps"),
            non_finite.join(", "),
        );
        s.check(
            world.stats().stage_cmds_len > 0,
            format!("{w}: paint list non-empty"),
            "empty paint list",
        );
        let scene_json = world.scene_json();
        s.check(
            scene_json.contains(meta.id),
            format!("{w}: scene JSON"),
            "missing model id",
        );
        // Reset returns to a working state.
        world.reset();
        s.check(
            world.stats().ticks == 0,
            format!("{w}: reset ticks"),
            format!("{}", world.stats().ticks),
        );
    }
}

fn verify_filesystem_yaml(s: &mut Suite) {
    s.section("Canonical YAML files");
    let Some(root) = repo_root() else {
        s.check(false, "repository root", "data/ directory not found");
        return;
    };
    let mut files = Vec::new();
    for sub in ["config", "data", "api", "schemas"] {
        collect_yaml(&root.join(sub), &mut files);
    }
    files.sort();
    s.check(
        files.len() >= 18,
        "yaml files found",
        format!("{}", files.len()),
    );
    for file in files {
        let raw = match std::fs::read_to_string(&file) {
            Ok(r) => r,
            Err(e) => {
                s.check(false, format!("read {}", file.display()), e.to_string());
                continue;
            }
        };
        match serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&raw) {
            Ok(serde_yaml_ng::Value::Mapping(map)) => {
                let rel = file
                    .strip_prefix(&root)
                    .unwrap_or(&file)
                    .display()
                    .to_string();
                s.check(true, format!("yaml parses {rel}"), "");
                let is_canonical = rel.starts_with("config/") || rel.starts_with("data/");
                if is_canonical {
                    let has_schema = map
                        .get(serde_yaml_ng::Value::String("schema".into()))
                        .and_then(|v| v.as_str())
                        .map(|v| !v.is_empty())
                        .unwrap_or(false);
                    let has_version = map
                        .get(serde_yaml_ng::Value::String("version".into()))
                        .and_then(|v| v.as_u64())
                        .map(|v| v >= 1)
                        .unwrap_or(false);
                    s.check(
                        has_schema && has_version,
                        format!("canonical header {rel}"),
                        "missing schema/version",
                    );
                }
            }
            Ok(_) => s.check(
                false,
                format!("yaml mapping {}", file.display()),
                "top-level is not a mapping",
            ),
            Err(e) => s.check(
                false,
                format!("yaml parses {}", file.display()),
                e.to_string(),
            ),
        }
    }
    match data::validate_assets() {
        Ok(n) => s.check(n >= 18, "embedded asset validation", format!("{n} files")),
        Err(errs) => s.check(false, "embedded asset validation", errs.join("; ")),
    }
}

fn collect_yaml(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_yaml(&p, out);
        } else if matches!(
            p.extension().and_then(|e| e.to_str()),
            Some("yaml") | Some("yml")
        ) {
            out.push(p);
        }
    }
}

fn run_verify(seed: String, seeds: usize, detail: bool) -> Suite {
    let mut s = Suite::new(seed, detail);
    verify_filesystem_yaml(&mut s);
    verify_quiz(&mut s, seeds);
    verify_courses_and_paths(&mut s);
    verify_lessons_labs(&mut s);
    verify_exams(&mut s);
    verify_blitz(&mut s, seeds.clamp(1, 3));
    verify_presets(&mut s);
    verify_trainers(&mut s);
    verify_trainer_challenges(&mut s);
    verify_polymath(&mut s);
    verify_sims(&mut s, 20);
    s
}

fn cmd_verify(seed: Option<String>, seeds: usize, json_out: bool, detail: bool) -> i32 {
    let seed = seed.unwrap_or_else(|| "verify-2026".into());
    let s = run_verify(seed, seeds.max(1), detail && !json_out);
    if json_out {
        println!(
            "{}",
            json!({
                "ok": s.failed == 0,
                "passed": s.passed,
                "failed": s.failed,
                "failures": s.failures,
            })
        );
    } else {
        println!("\n{} checks passed, {} failed", s.passed, s.failed);
        for f in &s.failures {
            eprintln!("FAIL {f}");
        }
    }
    if s.failed == 0 {
        0
    } else {
        1
    }
}

fn cmd_quiz_generate(topic: &str, level: u8, count: usize, seed: &str, json_out: bool) -> i32 {
    let tasks = quiz::generate_quiz(&quiz::GenerateRequest {
        topic: Some(topic.into()),
        unit: None,
        level: Some(level),
        count: Some(count),
        seed: Some(seed.into()),
    });
    if json_out {
        println!("{}", serde_json::to_string_pretty(&tasks).unwrap());
    } else {
        print!("{}", serde_yaml_ng::to_string(&tasks).unwrap_or_default());
    }
    0
}

fn cmd_lab_check(lab_id: &str, task_id: &str, answer: &[String], json_out: bool) -> i32 {
    let bank = LabBank::load();
    let Some((_, _, task)) = bank.find_task(lab_id, task_id) else {
        eprintln!("unknown lab task {lab_id}/{task_id}");
        return 2;
    };
    let raw = answer.join(" ");
    let res = check_lab_task(task, &raw);
    if json_out {
        println!(
            "{}",
            json!({"correct": res.correct, "expected": res.expected_display, "your": res.your_display})
        );
    } else {
        println!("{}", if res.correct { "correct" } else { "incorrect" });
        println!("expected: {}", res.expected_display);
        println!("your:     {}", res.your_display);
    }
    if res.correct {
        0
    } else {
        1
    }
}

fn cmd_exam_check(exam_id: &str, question_id: &str, answer: &[String], json_out: bool) -> i32 {
    let Ok(bank) = ExamBank::from_yaml(data::EXAMS_YAML) else {
        eprintln!("exam bank invalid");
        return 2;
    };
    let Some(exam) = bank.get(exam_id) else {
        eprintln!("unknown exam {exam_id}");
        return 2;
    };
    let raw = answer.join(" ");
    match exams::check_question(
        exam,
        CheckRequest {
            question_id: question_id.into(),
            answer: raw,
        },
    ) {
        Ok(r) => {
            if json_out {
                println!("{}", serde_json::to_string_pretty(&r).unwrap());
            } else {
                println!("{}", if r.correct { "correct" } else { "incorrect" });
                println!("expected: {}", r.expected_display);
                println!("{}", r.solution);
            }
            if r.correct {
                0
            } else {
                1
            }
        }
        Err((_, e)) => {
            eprintln!("{e}");
            2
        }
    }
}

fn cmd_blitz_task(mode: &str, level: u8, seed: u64, show_answer: bool, json_out: bool) -> i32 {
    match blitz::task_preview(mode, level, seed) {
        Ok(t) => {
            if json_out {
                println!("{}", serde_json::to_string_pretty(&t).unwrap());
            } else {
                println!("# {} ({})", t.task.title, t.task.kind);
                println!("{}", t.task.instruction);
                println!("data: {}", t.task.data);
                println!("hint: {}", t.hint);
                if show_answer {
                    println!("answer: {:?}", t.expected);
                }
            }
            0
        }
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}

fn cmd_sim_list(json_out: bool) -> i32 {
    let cat = mathnx_sim::catalog();
    if json_out {
        println!("{}", serde_json::to_string_pretty(&cat).unwrap());
    } else {
        for m in cat {
            println!("{:<16} {:<22} {}", m.id, m.category, m.title_plain);
        }
    }
    0
}

fn cmd_sim_run(id: &str, steps: usize, json_out: bool) -> i32 {
    let mut world = match mathnx_runtime::World::new(id, 800.0, 600.0) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    for _ in 0..steps {
        if let Err(e) = world.step(1.0 / 60.0) {
            eprintln!("{e}");
            return 2;
        }
    }
    let telemetry: serde_json::Value =
        serde_json::from_str(&world.telemetry_json()).unwrap_or(serde_json::Value::Null);
    let stats = world.stats();
    if json_out {
        println!(
            "{}",
            json!({"model": id, "steps": steps, "telemetry": telemetry, "stage_cmds_len": stats.stage_cmds_len, "scope_cmds_len": stats.scope_cmds_len})
        );
    } else {
        println!("{} · {} steps", world.meta().title_plain, steps);
        if let Some(items) = telemetry.as_array() {
            for m in items {
                println!(
                    "  {}: {} {}",
                    m.get("label").and_then(|v| v.as_str()).unwrap_or("?"),
                    m.get("value").and_then(|v| v.as_str()).unwrap_or("?"),
                    m.get("unit").and_then(|v| v.as_str()).unwrap_or("")
                );
            }
        }
    }
    0
}

fn cmd_list() -> i32 {
    println!("MathNX exercise inventory");
    println!(
        "  topics:        {} ({} procedural / {} curated)",
        data::topics().len(),
        data::topics_file().counts.procedural,
        data::topics_file().counts.curated
    );
    println!("  templates:     {}", data::templates().len());
    println!("  curated:       {}", data::curated_tasks().len());
    println!(
        "  calculus:      {} units · {} deep lessons",
        data::calculus_units().len(),
        data::deep_lessons().len()
    );
    println!("  paths:         {}", data::paths().len());
    println!(
        "  labs:          {} ({} drills)",
        LabBank::load().labs().len(),
        LabBank::load().task_count()
    );
    println!("  blitz modes:   {}", BLITZ_MODES.len());
    println!(
        "  exams:         {}",
        ExamBank::from_yaml(data::EXAMS_YAML)
            .map(|b| b.exams().len())
            .unwrap_or(0)
    );
    println!("  trainers:      {}", data::trainers().len());
    println!("  animations:    {}", data::animations().len());
    println!("  presets:       {}", data::presets().len());
    println!("  simulations:   {}", mathnx_sim::catalog().len());
    0
}

fn usage() -> &'static str {
    "MathNX — pure Rust math studio CLI & automated exercise verifier

USAGE
  mathnx verify [--seed S] [--seeds N] [--json] [-v]
  mathnx list
  mathnx quiz generate [--topic T] [--level 1-3] [--count N] [--seed S] [--json]
  mathnx lab check <lab> <task> <answer...> [--json]
  mathnx exam check <exam> <question> <answer...> [--json]
  mathnx blitz task <mode> [--level 1-3] [--seed N] [--show-answer] [--json]
  mathnx sim list [--json]
  mathnx sim run <model> [--steps N] [--json]
  mathnx polymath audit [--json]
  mathnx --version | --help

Every exercise bank (templates, curated gems, courses, deep lessons, inline checks,
paths, 161 lab drills, 56 exam questions, 9 blitz modes, trainers, presets and
20 simulations — 18 KINETICA models and 2 MathViz world simulations) is validated deterministically by `mathnx verify`.
"
}

fn parse_flag(args: &[String], name: &str) -> Option<String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name && i + 1 < args.len() {
            return Some(args[i + 1].clone());
        }
        if let Some(v) = args[i].strip_prefix(&format!("{name}=")) {
            return Some(v.to_string());
        }
        i += 1;
    }
    None
}
fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(|s| s.as_str()) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print!("{}", usage());
            0
        }
        Some("--version") | Some("-V") => {
            println!("mathnx-cli {VERSION}");
            0
        }
        Some("list") => cmd_list(),
        Some("verify") | Some("selftest") => {
            let seed = parse_flag(&args, "--seed");
            let seeds = parse_flag(&args, "--seeds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(2);
            cmd_verify(
                seed,
                seeds,
                has_flag(&args, "--json"),
                has_flag(&args, "-v") || has_flag(&args, "--verbose"),
            )
        }
        Some("quiz") => {
            let topic = parse_flag(&args, "--topic").unwrap_or_else(|| "mixed".into());
            let level = parse_flag(&args, "--level")
                .and_then(|v| v.parse().ok())
                .unwrap_or(2);
            let count = parse_flag(&args, "--count")
                .and_then(|v| v.parse().ok())
                .unwrap_or(5);
            let seed = parse_flag(&args, "--seed").unwrap_or_else(|| "cli".into());
            cmd_quiz_generate(&topic, level, count, &seed, has_flag(&args, "--json"))
        }
        Some("lab") if args.get(1).map(|s| s.as_str()) == Some("check") => {
            if args.len() < 5 {
                eprintln!("usage: mathnx lab check <lab> <task> <answer...>");
                2
            } else {
                cmd_lab_check(&args[2], &args[3], &args[4..], has_flag(&args, "--json"))
            }
        }
        Some("exam") if args.get(1).map(|s| s.as_str()) == Some("check") => {
            if args.len() < 5 {
                eprintln!("usage: mathnx exam check <exam> <question> <answer...>");
                2
            } else {
                cmd_exam_check(&args[2], &args[3], &args[4..], has_flag(&args, "--json"))
            }
        }
        Some("blitz") if args.get(1).map(|s| s.as_str()) == Some("task") => {
            let Some(mode) = args.get(2) else {
                eprintln!("usage: mathnx blitz task <mode>");
                std::process::exit(2)
            };
            let level = parse_flag(&args, "--level")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);
            let seed = parse_flag(&args, "--seed")
                .and_then(|v| v.parse().ok())
                .unwrap_or(7);
            cmd_blitz_task(
                mode,
                level,
                seed,
                has_flag(&args, "--show-answer"),
                has_flag(&args, "--json"),
            )
        }
        Some("polymath") => {
            let rep = mathnx_content::polymath::audit();
            if has_flag(&args, "--json") {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap_or_default());
            } else {
                println!("{}", rep.summary());
                for p in &rep.problems {
                    eprintln!("PROBLEM {p}");
                }
                for w in &rep.warnings {
                    eprintln!("WARN {w}");
                }
            }
            if rep.ok() {
                0
            } else {
                1
            }
        }
        Some("sim") => match args.get(1).map(|s| s.as_str()) {
            Some("list") => cmd_sim_list(has_flag(&args, "--json")),
            Some("run") => {
                let Some(id) = args.get(2) else {
                    eprintln!("usage: mathnx sim run <model> [--steps N]");
                    std::process::exit(2)
                };
                let steps = parse_flag(&args, "--steps")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(120);
                cmd_sim_run(id, steps, has_flag(&args, "--json"))
            }
            _ => {
                eprintln!("usage: mathnx sim <list|run>");
                2
            }
        },
        Some(other) => {
            eprintln!("unknown command '{other}'\n\n{}", usage());
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_verify_passes_every_exercise_bank() {
        let s = run_verify("cargo-test".into(), 1, false);
        assert_eq!(s.failed, 0, "verify failures:\n{}", s.failures.join("\n"));
        assert!(s.passed > 20_000, "too few checks: {}", s.passed);
    }
}
