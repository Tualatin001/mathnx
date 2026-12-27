//! Task engine: YAML template expansion, curated task sets, seeded mixing,
//! grading, mistake-specific diagnosis, daily mix, POTD, unit tests & paths.

use crate::data;
use crate::eval::{eval_expr, fmt_num, render_template};
use crate::model::*;
use crate::rng::{hash_seed, Rng};
use crate::save::SaveData;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct GenerateRequest {
    pub topic: Option<String>,
    pub unit: Option<String>,
    pub level: Option<u8>,
    pub count: Option<usize>,
    pub seed: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Diagnosis {
    pub title: String,
    pub reason: String,
    pub hint: Option<String>,
    pub specific: bool,
}

#[derive(Clone, Debug)]
pub struct GradeOutcome {
    pub correct: bool,
    pub diagnosis: Option<Diagnosis>,
    pub expected_display: String,
}

pub fn parse_numeric(raw: &str) -> Option<f64> {
    if let Some(v) = crate::linalg::parse_number(raw) {
        return Some(v);
    }
    let s: String = raw
        .trim()
        .chars()
        .filter_map(|c| match c {
            '−' | '–' | '—' => Some('-'),
            ',' | ' ' => None,
            other => Some(other),
        })
        .collect();
    let s = s.strip_prefix('=').unwrap_or(&s);
    if let Some((a, b)) = s.split_once('/') {
        let n: f64 = a.parse().ok()?;
        let d: f64 = b.parse().ok()?;
        if d == 0.0 {
            return None;
        }
        return Some(n / d);
    }
    s.parse().ok()
}

fn approx(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

pub fn grade_numeric(task: &Task, raw: &str) -> GradeOutcome {
    let expected_display = task.display_answer();
    let Some(ans) = task.answer else {
        return GradeOutcome {
            correct: false,
            diagnosis: None,
            expected_display,
        };
    };
    let Some(parsed) = parse_numeric(raw) else {
        return GradeOutcome {
            correct: false,
            diagnosis: None,
            expected_display,
        };
    };
    let tol = task.tolerance().max(1e-9);
    if approx(parsed, ans, tol) {
        return GradeOutcome {
            correct: true,
            diagnosis: None,
            expected_display,
        };
    }
    for m in &task.mistakes {
        let mtol = (tol * 2.0).max(0.000_5);
        if approx(parsed, m.value, mtol) {
            return GradeOutcome {
                correct: false,
                diagnosis: Some(Diagnosis {
                    title: if m.tag.is_empty() {
                        "Close — specific slip spotted".into()
                    } else {
                        format!("Looks like: {}", m.tag)
                    },
                    reason: m.reason.clone(),
                    hint: if m.hint.is_empty() {
                        None
                    } else {
                        Some(m.hint.clone())
                    },
                    specific: true,
                }),
                expected_display,
            };
        }
    }
    GradeOutcome {
        correct: false,
        diagnosis: None,
        expected_display,
    }
}

pub fn grade_choice(task: &Task, chosen: usize) -> GradeOutcome {
    let correct_idx = task.correct_index.unwrap_or(0);
    let expected_display = task.display_answer();
    if chosen == correct_idx {
        return GradeOutcome {
            correct: true,
            diagnosis: None,
            expected_display,
        };
    }
    let diag = task.options.get(chosen).map(|o| Diagnosis {
        title: "Not this one — this trap has a name".into(),
        reason: if o.reason.is_empty() {
            "That option does not match the condition.".into()
        } else {
            o.reason.clone()
        },
        hint: None,
        specific: true,
    });
    GradeOutcome {
        correct: false,
        diagnosis: diag,
        expected_display,
    }
}

/// Expand one YAML template with a deterministic seed.
pub fn expand_template(tpl: &TaskTemplate, level: u8, seed: &str) -> Task {
    let token = format!("{}:{}:{}", tpl.id, level, seed);
    let mut rng = Rng::from_str(&token);
    let mut vars: BTreeMap<String, f64> = BTreeMap::new();
    for v in &tpl.variables {
        let val = match v.kind.as_str() {
            "choice" => {
                if v.choices.is_empty() {
                    0.0
                } else {
                    let idx = (rng.next_u64() as usize) % v.choices.len();
                    v.choices[idx]
                }
            }
            "float" => {
                let lo = v.min.unwrap_or(0.0);
                let hi = v.max.unwrap_or(lo + 1.0);
                rng.f64_range(lo, hi)
            }
            _ => {
                let lo = v.min.unwrap_or(0.0).round() as i64;
                let hi = v.max.unwrap_or(lo as f64 + 1.0).round() as i64;
                let step = v.step.unwrap_or(1.0).round().max(1.0) as i64;
                rng.int_step(lo, hi, step) as f64
            }
        };
        vars.insert(v.name.clone(), val);
    }
    for d in &tpl.derived {
        if let Ok(v) = eval_expr(&d.expr, &vars) {
            vars.insert(d.name.clone(), v);
        }
    }
    let render = |s: &str| render_template(s, &vars).unwrap_or_else(|_| s.to_string());
    let answer = eval_expr(&tpl.answer, &vars).unwrap_or(f64::NAN);
    let answer_display = tpl
        .answer_display
        .as_deref()
        .map(&render)
        .filter(|s| !s.is_empty());
    let mut mistakes: Vec<Mistake> = Vec::new();
    for m in &tpl.mistakes {
        if let Ok(value) = eval_expr(&m.value, &vars) {
            if !value.is_finite() || approx(value, answer, 1e-7) {
                continue;
            }
            if mistakes.iter().any(|x| approx(x.value, value, 1e-7)) {
                continue;
            }
            mistakes.push(Mistake {
                value,
                tag: render(&m.tag),
                reason: render(&m.reason),
                hint: render(&m.hint),
            });
        }
    }
    let concept = tpl.concept.as_ref().map(|c| Concept {
        label: render(&c.label),
        formula: render(&c.formula),
    });
    let solution = render(&tpl.solution);
    let explain = if tpl.explain.is_empty() {
        solution.clone()
    } else {
        render(&tpl.explain)
    };
    Task {
        id: format!("{}#{}", tpl.id, hash_seed(&token) % 1_000_000),
        qtype: "numeric".into(),
        topic: tpl.topic.clone(),
        unit: tpl.unit.clone(),
        subtopic: tpl.category.clone(),
        title: render(&tpl.title),
        prompt: render(&tpl.prompt),
        difficulty: level.clamp(1, 3),
        answer: Some(answer),
        answer_display,
        tolerance: Some(tpl.tolerance.unwrap_or(1e-4)),
        options: Vec::new(),
        correct_index: None,
        hints: tpl.hints.iter().map(|h| render(h)).collect(),
        solution,
        explain,
        mistakes,
        concept,
        meta: None,
        tags: tpl.tags.clone(),
        source: Some("template".into()),
    }
}

pub fn template_by_id(id: &str) -> Option<&'static TaskTemplate> {
    data::templates().iter().find(|t| t.id == id)
}
pub fn curated_task_by_id(id: &str) -> Option<&'static Task> {
    let slug = id.strip_prefix("curated-").unwrap_or(id);
    data::curated_tasks().iter().find(|t| {
        t.id == id
            || t.meta.as_ref().and_then(|m| m.problem_id.as_deref()) == Some(slug)
            || t.subtopic == slug
    })
}

fn templates_for(topic: &str, unit: Option<&str>) -> Vec<&'static TaskTemplate> {
    data::templates()
        .iter()
        .filter(|t| {
            if let Some(u) = unit {
                t.unit.as_deref() == Some(u)
            } else {
                match topic {
                    "mixed" => t.topic != "mental",
                    "curated" => false,
                    other => t.topic == other,
                }
            }
        })
        .collect()
}

fn curated_for(topic: &str, unit: Option<&str>) -> Vec<&'static Task> {
    if unit.is_some() {
        return Vec::new();
    }
    data::curated_tasks()
        .iter()
        .filter(|t| match topic {
            "curated" | "mixed" => true,
            other => t.topic == other,
        })
        .collect()
}

/// Pick `n` tasks from a pool (without replacement, wrapping when pool is small)
/// using distinct generation seeds so repeated templates vary.
fn sample_templates(pool: &[&'static TaskTemplate], n: usize, level: u8, seed: &str) -> Vec<Task> {
    if pool.is_empty() || n == 0 {
        return Vec::new();
    }
    let mut rng = Rng::from_str(&format!("sample:{seed}:{n}:{level}"));
    let mut out = Vec::with_capacity(n);
    let mut bag: Vec<&'static TaskTemplate> = Vec::new();
    for i in 0..n {
        if bag.is_empty() {
            bag = pool.to_vec();
            rng.shuffle(&mut bag);
        }
        let tpl = bag.pop().unwrap();
        out.push(expand_template(
            tpl,
            level,
            &format!("{seed}:{i}:{}", tpl.id),
        ));
    }
    out
}

fn sample_curated(pool: &[&'static Task], n: usize, seed: &str) -> Vec<Task> {
    if pool.is_empty() || n == 0 {
        return Vec::new();
    }
    let mut rng = Rng::from_str(&format!("curated:{seed}:{n}"));
    let mut bag = pool.to_vec();
    rng.shuffle(&mut bag);
    let mut out = Vec::new();
    for i in 0..n {
        if bag.is_empty() {
            bag = pool.to_vec();
            rng.shuffle(&mut bag);
        }
        let mut t = bag.pop().unwrap().clone();
        if i >= pool.len() {
            t.id = format!("{}#v{i}", t.id);
        }
        out.push(t);
    }
    out
}

pub fn generate_quiz(req: &GenerateRequest) -> Vec<Task> {
    let topic = req.topic.clone().unwrap_or_else(|| "mixed".into());
    let level = req.level.unwrap_or(2).clamp(1, 3);
    let count = req.count.unwrap_or(10).clamp(1, 40);
    let seed = req.seed.clone().unwrap_or_else(|| "lattice".into());
    let unit = req.unit.as_deref();

    let mut tasks: Vec<Task> = if topic == "curated" && unit.is_none() {
        sample_curated(&curated_for("curated", None), count, &seed)
    } else if unit.is_some() {
        sample_templates(&templates_for(&topic, unit), count, level, &seed)
    } else {
        let tpls = templates_for(&topic, None);
        let cur = curated_for(&topic, None);
        if topic == "mixed" {
            let curated_n = ((count as f32) * 0.2)
                .round()
                .max(if count >= 5 { 1.0 } else { 0.0 }) as usize;
            let curated_n = curated_n.min(count / 2).min(cur.len());
            let mut out =
                sample_templates(&tpls, count - curated_n, level, &format!("{seed}:proc"));
            out.extend(sample_curated(&cur, curated_n, &seed));
            out
        } else {
            let curated_n = ((count as f32) * 0.2).floor() as usize;
            let curated_n = curated_n.min(count / 2).min(cur.len());
            let mut out =
                sample_templates(&tpls, count - curated_n, level, &format!("{seed}:proc"));
            out.extend(sample_curated(&cur, curated_n, &seed));
            out
        }
    };

    let mut rng = Rng::from_str(&format!("order:{seed}:{topic}:{count}"));
    rng.shuffle(&mut tasks);
    // Ensure unique ids within the run.
    let mut seen = BTreeSet::new();
    for (i, t) in tasks.iter_mut().enumerate() {
        if !seen.insert(t.id.clone()) {
            t.id = format!("{}#{}", t.id, i);
            seen.insert(t.id.clone());
        }
    }
    tasks
}

pub fn generate_daily_mix(seed: &str, count: usize) -> Vec<Task> {
    let count = count.max(4);
    let curated_n = 2usize.min(count / 3).max(1);
    let mut rng = Rng::from_str(&format!("daily-topics:{seed}"));
    let topics = [
        "calculus",
        "linearalgebra",
        "probability",
        "numbertheory",
        "trig",
        "complex",
        "quaternion",
        "geometry",
        "graphs",
        "patterns",
    ];
    let mut pool: Vec<&'static TaskTemplate> = data::templates()
        .iter()
        .filter(|t| topics.contains(&t.topic.as_str()))
        .collect();
    rng.shuffle(&mut pool);
    let mut tasks = sample_templates(&pool, count - curated_n, 2, &format!("{seed}:proc"));
    tasks.extend(sample_curated(
        &curated_for("curated", None),
        curated_n,
        seed,
    ));
    rng.shuffle(&mut tasks);
    for (i, t) in tasks.iter_mut().enumerate() {
        if t.id.is_empty() {
            t.id = format!("daily-{i}");
        }
    }
    tasks
}

pub fn problem_of_the_day(day: &str) -> Task {
    let curated = data::curated_tasks();
    let idx = (hash_seed(&format!("potd:{day}")) as usize) % curated.len();
    curated[idx].clone()
}

pub fn generate_unit_tasks(unit_id: &str, count: usize, seed: &str, test: bool) -> Vec<Task> {
    let pool = templates_for("calculus", Some(unit_id));
    let mut rng = Rng::from_str(&format!("unit:{unit_id}:{seed}:{count}:{test}"));
    let mut bag = pool.clone();
    rng.shuffle(&mut bag);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        if bag.is_empty() {
            bag = pool.clone();
            rng.shuffle(&mut bag);
        }
        let tpl = bag.pop().unwrap();
        let level = if test {
            if i % 4 == 0 {
                3
            } else {
                2
            }
        } else {
            match i % 4 {
                0 => 1,
                3 => 3,
                _ => 2,
            }
        };
        out.push(expand_template(
            tpl,
            level,
            &format!("{seed}:{unit_id}:{i}"),
        ));
    }
    out
}

pub fn generate_final_tasks(seed: &str) -> Vec<Task> {
    let counts: &[(&str, usize)] = &[
        ("limits", 2),
        ("derivatives", 3),
        ("applications", 2),
        ("integrals", 2),
        ("techniques", 2),
        ("series", 2),
        ("odes", 3),
    ];
    let mut all = Vec::new();
    for (unit, n) in counts {
        let pool = templates_for("calculus", Some(unit));
        let mut tasks = sample_templates(&pool, *n, 3, &format!("{seed}:{unit}"));
        if tasks.len() < *n {
            // pool fallback unlikely
            let pool2 = templates_for("calculus", None);
            tasks.extend(sample_templates(
                &pool2,
                *n - tasks.len(),
                3,
                &format!("{seed}:{unit}:fb"),
            ));
        }
        all.extend(tasks);
    }
    let mut rng = Rng::from_str(&format!("final-order:{seed}"));
    rng.shuffle(&mut all);
    for (i, t) in all.iter_mut().enumerate() {
        t.id = format!("{}#final-{i}", t.id);
        t.unit = t.unit.clone();
    }
    all
}

pub fn inline_check_tasks(lesson_id: &str, seed: &str) -> Vec<Task> {
    let ids = data::inline_check_ids(lesson_id);
    let mut out = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        if let Some(tpl) = template_by_id(id) {
            out.push(expand_template(tpl, 2, &format!("{seed}:{lesson_id}:{i}")));
        }
    }
    if out.is_empty() {
        let all = data::templates();
        if let Some(tpl) = all.first() {
            out.push(expand_template(
                tpl,
                2,
                &format!("{seed}:{lesson_id}:fallback"),
            ));
        }
    }
    out
}

pub fn curated_by_slug(slug: &str) -> Option<Task> {
    curated_task_by_id(slug).cloned()
}

// ── Guided paths ─────────────────────────────────────────────────────────────
#[derive(Clone, Debug)]
pub struct PathProgress {
    pub done: Vec<bool>,
    pub done_count: usize,
    pub total: usize,
    pub pct: u32,
    pub next_index: Option<usize>,
    pub complete: bool,
}

pub fn path_progress(path: &PathDef, save: &SaveData) -> PathProgress {
    let done: Vec<bool> = path
        .steps
        .iter()
        .map(|s| save.step_done(&s.kind, &s.id))
        .collect();
    let done_count = done.iter().filter(|d| **d).count();
    let total = path.steps.len();
    let pct = (done_count * 100).checked_div(total).unwrap_or(0) as u32;
    let next_index = done.iter().position(|d| !*d);
    PathProgress {
        done,
        done_count,
        total,
        pct,
        next_index,
        complete: done_count == total && total > 0,
    }
}

/// Topic display name for a task.
pub fn topic_of(task: &Task) -> String {
    if task.meta.as_ref().map(|m| m.curated).unwrap_or(false) {
        if task.topic == "calculus" || task.topic.is_empty() {
            "Interesting Problems".into()
        } else {
            data::topic_name(&task.topic)
        }
    } else {
        data::topic_name(&task.topic)
    }
}

pub fn render_answer_note(task: &Task, v: f64) -> String {
    task.answer_display.clone().unwrap_or_else(|| fmt_num(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_expand_with_valid_answers_and_diagnoses() {
        for tpl in data::templates() {
            let task = expand_template(tpl, 2, "test-seed");
            assert!(task.prompt.len() > 4, "prompt for {}", tpl.id);
            assert!(!task.hints.is_empty(), "hints for {}", tpl.id);
            assert!(!task.solution.is_empty(), "solution for {}", tpl.id);
            let ans = task.answer.expect("answer");
            assert!(ans.is_finite(), "finite answer for {}: {ans}", tpl.id);
            assert!(
                !task.prompt.contains("{{"),
                "unrendered placeholder in {}: {}",
                tpl.id,
                task.prompt
            );
            assert!(
                !task.solution.contains("{{"),
                "unrendered placeholder in solution for {}",
                tpl.id
            );
            let correct = grade_numeric(&task, &fmt_num(ans));
            assert!(
                correct.correct,
                "canonical answer rejected for {} ({ans})",
                tpl.id
            );
            for m in &task.mistakes {
                assert!(m.reason.len() > 3, "reason {}", tpl.id);
                let out = grade_numeric(&task, &fmt_num(m.value));
                let diag = out.diagnosis.expect("diagnosis for mistake");
                assert!(diag.specific, "specific diag {}", tpl.id);
                assert!(!out.correct, "mistake equals answer {}", tpl.id);
            }
        }
    }

    #[test]
    fn quiz_generation_is_deterministic_and_varied() {
        let req = GenerateRequest {
            topic: Some("mixed".into()),
            level: Some(2),
            count: Some(10),
            seed: Some("abc".into()),
            unit: None,
        };
        let a = generate_quiz(&req);
        let b = generate_quiz(&req);
        assert_eq!(a.len(), 10);
        assert_eq!(
            a.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            b.iter().map(|t| t.id.clone()).collect::<Vec<_>>()
        );
        let c = generate_quiz(&GenerateRequest {
            seed: Some("xyz".into()),
            ..req.clone()
        });
        assert_ne!(
            a.iter().map(|t| t.prompt.clone()).collect::<Vec<_>>(),
            c.iter().map(|t| t.prompt.clone()).collect::<Vec<_>>()
        );
        assert!(
            a.iter()
                .any(|t| t.meta.as_ref().map(|m| m.curated).unwrap_or(false)),
            "mixed includes curated"
        );
    }

    #[test]
    fn curated_and_daily_and_potd_work() {
        assert_eq!(data::curated_tasks().len(), 36);
        let curated_req = GenerateRequest {
            topic: Some("curated".into()),
            count: Some(5),
            seed: Some("s".into()),
            ..Default::default()
        };
        let curated = generate_quiz(&curated_req);
        assert_eq!(curated.len(), 5);
        let daily = generate_daily_mix("2026-12-26", 10);
        assert_eq!(daily.len(), 10);
        assert_eq!(
            daily
                .iter()
                .filter(|t| t.meta.as_ref().map(|m| m.curated).unwrap_or(false))
                .count(),
            2
        );
        let p1 = problem_of_the_day("2026-12-26");
        let p2 = problem_of_the_day("2026-12-26");
        assert_eq!(p1.id, p2.id);
    }

    #[test]
    fn unit_and_final_pools_are_covered() {
        for (unit, min) in [
            ("limits", 2),
            ("derivatives", 4),
            ("applications", 3),
            ("integrals", 3),
            ("techniques", 2),
            ("series", 3),
            ("odes", 2),
        ] {
            let pool = templates_for("calculus", Some(unit));
            assert!(
                pool.len() >= min,
                "unit {unit} only {} templates",
                pool.len()
            );
            let tasks = generate_unit_tasks(unit, 12, "unit-seed", true);
            assert_eq!(tasks.len(), 12);
            assert!(tasks.iter().all(|t| t.answer.is_some()));
        }
        let final_tasks = generate_final_tasks("final-seed");
        assert_eq!(final_tasks.len(), 16);
    }

    #[test]
    fn inline_checks_map_to_real_templates() {
        for lesson in data::deep_lessons() {
            let ids = data::inline_check_ids(&lesson.id);
            assert_eq!(ids.len(), 2);
            for id in ids {
                assert!(
                    template_by_id(&id).is_some(),
                    "missing template {id} for {}",
                    lesson.id
                );
            }
            assert_eq!(inline_check_tasks(&lesson.id, "s").len(), 2);
        }
    }

    #[test]
    fn huge_curated_smoke_all_answerable() {
        for t in data::curated_tasks() {
            if t.is_choice() {
                let idx = t.correct_index.unwrap_or(0);
                assert!(grade_choice(t, idx).correct, "{}", t.id);
                for i in 0..t.options.len() {
                    if i != idx {
                        let out = grade_choice(t, i);
                        assert!(!out.correct);
                        assert!(out.diagnosis.is_some(), "option reason {}", t.id);
                    }
                }
            } else {
                let ans = t.answer.expect("curated answer");
                assert!(
                    grade_numeric(t, &format!("{ans}")).correct,
                    "{} answer {ans}",
                    t.id
                );
                for m in &t.mistakes {
                    let out = grade_numeric(t, &format!("{}", m.value));
                    assert!(!out.correct, "{} mistake equals answer", t.id);
                }
            }
        }
    }
}
