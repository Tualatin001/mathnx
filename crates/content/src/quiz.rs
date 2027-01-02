#![allow(clippy::all)]
//! Task engine: YAML template expansion, curated task sets, seeded mixing,
//! grading, mistake-specific diagnosis, daily mix, POTD, unit tests & paths.

use crate::data;
use crate::eval::{eval_expr, fmt_num, render_template};
use crate::model::*;
use crate::quiz_native::{self, NativeFamily};
use crate::rng::{hash_seed, Rng};
use crate::save::SaveData;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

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
    let mut concept = tpl.concept.as_ref().map(|c| Concept {
        label: render(&c.label),
        formula: render(&c.formula),
    });
    if concept.is_none() {
        concept = Some(Concept {
            label: render(&tpl.title),
            formula: tpl.category.clone(),
        });
    }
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
fn ensure_task_complete(task: &mut Task) {
    if task.concept.is_none() {
        task.concept = Some(Concept {
            label: data::topic_name(&task.topic),
            formula: task.subtopic.replace('-', " "),
        });
    }
    if task.hints.is_empty() {
        task.hints
            .push("Re-read the setup and try the staged hint.".into());
    }
    if task.solution.trim().is_empty() {
        task.solution = task.explain.clone();
    }
    if task.explain.trim().is_empty() {
        task.explain = task.solution.clone();
    }
}

pub fn curated_task_by_id(id: &str) -> Option<&'static Task> {
    let slug = id.strip_prefix("curated-").unwrap_or(id);
    data::curated_tasks().iter().find(|t| {
        t.id == id
            || t.meta.as_ref().and_then(|m| m.problem_id.as_deref()) == Some(slug)
            || t.subtopic == slug
    })
}

// ── Merged procedural family registry (YAML templates + native Rust ports) ──
///
/// The canonical family ids mirror the 147 procedural families of the legacy
/// JS quiz bank. Template-backed entries list one or more YAML template
/// variants; native entries map directly to `quiz_native::NativeFamily`.
const PORTED_FAMILIES: &[(&str, &[&str])] = &[
    ("calc-lim-factor", &["calc-lim-factor"]),
    ("calc-lim-infinity", &["calc-lim-infinity"]),
    ("aux-limit-lhopital", &["calc-lim-lhopital"]),
    ("calc-lim-trig", &["calc-lim-trig"]),
    ("calc-deriv-power", &["calc-deriv-power"]),
    ("calc-deriv-product", &["calc-deriv-product"]),
    ("calc-deriv-chain", &["calc-deriv-chain"]),
    ("calc-deriv-quotient", &["calc-deriv-quotient"]),
    ("calc-app-tangent", &["calc-app-tangent"]),
    ("calc-app-optimization", &["calc-app-optimize"]),
    ("calc-app-related-rates", &["calc-app-related"]),
    ("calc-int-poly", &["calc-int-poly"]),
    ("calc-int-area", &["calc-int-area"]),
    ("calc-int-u-sub", &["calc-int-sub"]),
    ("calc-int-average", &["calc-int-avg"]),
    ("calc-int-by-parts", &["calc-int-parts"]),
    ("calc-int-improper", &["calc-int-improper"]),
    ("calc-series-geom-infinite", &["calc-series-geom"]),
    ("calc-series-taylor", &["calc-series-taylor"]),
    ("calc-series-radius", &["calc-series-radius"]),
    ("calc-ode-growth", &["calc-ode-growth"]),
    ("calc-ode-separable", &["calc-ode-separable"]),
    ("aux-la-det-2x2", &["la-det2"]),
    ("la-matvec", &["la-matvec"]),
    ("aux-la-eigen-trace", &["la-eigen-sum"]),
    ("la-system-2x2", &["la-system"]),
    ("prob-at-least-one", &["prob-complement-dice"]),
    ("prob-dice-max", &["prob-dice-max"]),
    ("prob-binomial-count", &["prob-binomial-count", "prob-comb"]),
    ("nt-mod-pow", &["nt-modpow"]),
    ("nt-gcd-lcm", &["nt-gcd"]),
    ("nt-totient", &["nt-totient"]),
    ("nt-divisors", &["nt-divisors"]),
    ("aux-nt-mod-inverse", &["nt-modinv"]),
    (
        "trig-wave-features",
        &["trig-amplitude", "trig-period-coeff"],
    ),
    ("cx-product", &["cx-mult-real"]),
    ("cx-modulus", &["cx-mod-triple"]),
    ("aux-complex-power", &["cx-i-power-mod"]),
    ("quat-norm", &["quat-norm"]),
    ("quat-product", &["quat-real-product"]),
    ("quat-rotation-angle", &["quat-rotation-angle"]),
    ("geo-distance", &["geo-distance"]),
    ("geo-section", &["geo-midpoint"]),
    ("geo-area", &["geo-triangle-area"]),
    ("geo-circle", &["geo-circle-area"]),
    ("graph-euler-faces", &["graph-euler-faces"]),
    ("graph-tree", &["graph-tree-edges"]),
    ("graph-handshake", &["graph-kn-edges"]),
    ("pat-diff-squares", &["pat-diff-squares"]),
    ("pat-near-100", &["pat-near100"]),
    ("pat-square-ends-5", &["pat-square-end5"]),
    ("pat-first-odds", &["pat-sum-odds"]),
];

#[derive(Clone, Copy, Debug)]
pub struct GeneratorFamily {
    pub id: &'static str,
    pub topic: &'static str,
    pub unit: Option<&'static str>,
    pub subtopic: &'static str,
    pub native: Option<&'static NativeFamily>,
    pub template_ids: &'static [&'static str],
}

impl GeneratorFamily {
    pub fn is_native(&self) -> bool {
        self.native.is_some()
    }
    pub fn source_kind(&self) -> &'static str {
        if self.native.is_some() {
            "native"
        } else {
            "template"
        }
    }
}

fn static_topic(s: &str) -> &'static str {
    match s {
        "calculus" => "calculus",
        "linearalgebra" => "linearalgebra",
        "probability" => "probability",
        "numbertheory" => "numbertheory",
        "trig" => "trig",
        "complex" => "complex",
        "quaternion" => "quaternion",
        "geometry" => "geometry",
        "graphs" => "graphs",
        "patterns" => "patterns",
        "mental" => "mental",
        "curated" => "curated",
        "mixed" => "mixed",
        _ => Box::leak(s.to_string().into_boxed_str()),
    }
}

fn static_unit(s: &str) -> &'static str {
    match s {
        "limits" => "limits",
        "derivatives" => "derivatives",
        "applications" => "applications",
        "integrals" => "integrals",
        "techniques" => "techniques",
        "series" => "series",
        "odes" => "odes",
        _ => Box::leak(s.to_string().into_boxed_str()),
    }
}

/// All 147 procedural generator families: 52 template-backed JS families plus
/// the 95 native Rust generator families.
pub fn procedural_families() -> &'static [GeneratorFamily] {
    static CELL: OnceLock<Vec<GeneratorFamily>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut out: Vec<GeneratorFamily> = Vec::with_capacity(147);
        for f in quiz_native::families() {
            let nf = quiz_native::family_by_id(f.id).expect("native family lookup");
            out.push(GeneratorFamily {
                id: f.id,
                topic: f.topic,
                unit: f.unit,
                subtopic: f.subtopic,
                native: Some(nf),
                template_ids: &[],
            });
        }
        for &(id, tpls) in PORTED_FAMILIES {
            let tpl = data::templates()
                .iter()
                .find(|t| t.id == tpls[0])
                .unwrap_or_else(|| {
                    panic!("ported family {id} references missing template {}", tpls[0])
                });
            for tid in tpls {
                assert!(
                    template_by_id(tid).is_some(),
                    "ported family {id} references missing template {tid}"
                );
            }
            out.push(GeneratorFamily {
                id,
                topic: static_topic(&tpl.topic),
                unit: tpl.unit.as_deref().map(static_unit),
                subtopic: id,
                native: None,
                template_ids: tpls,
            });
        }
        out
    })
}

pub fn generator_family_by_id(id: &str) -> Option<&'static GeneratorFamily> {
    procedural_families().iter().find(|f| f.id == id)
}

/// Return one generator id per canonical procedural family (147 total),
/// covering both YAML template families and native Rust families.
/// Every returned id can be passed to [`generate_question_by_id`].
pub fn all_generator_ids() -> Vec<&'static str> {
    procedural_families().iter().map(|f| f.id).collect()
}

/// Native Rust generator family ids (95 families).
pub fn native_generator_ids() -> Vec<&'static str> {
    quiz_native::native_generator_ids()
}

/// Canonical family id backing a YAML template id, if any.
pub fn generator_id_for_template(template_id: &str) -> Option<&'static str> {
    procedural_families()
        .iter()
        .find(|f| f.template_ids.contains(&template_id))
        .map(|f| f.id)
}

/// Procedural family count for a topic (without curated gems).
pub fn procedural_topic_count(topic: &str) -> usize {
    match topic {
        "mixed" => procedural_families().len(),
        "curated" | "mental" => 0,
        other => procedural_families()
            .iter()
            .filter(|f| f.topic == other)
            .count(),
    }
}

/// Curated gem count for a topic.
pub fn curated_topic_count(topic: &str) -> usize {
    match topic {
        "mixed" | "curated" => data::curated_tasks().len(),
        other => data::curated_tasks()
            .iter()
            .filter(|t| t.topic == other)
            .count(),
    }
}

/// Total generator count (procedural + curated) for a topic, matching
/// `data/config/topics.yaml`.
pub fn topic_count(topic: &str) -> usize {
    match topic {
        "mixed" => procedural_families().len() + data::curated_tasks().len(),
        "curated" => data::curated_tasks().len(),
        other => procedural_topic_count(other) + curated_topic_count(other),
    }
}

fn variant_template_id(family: &GeneratorFamily, token: &str) -> &'static str {
    if family.template_ids.len() <= 1 {
        return family.template_ids.first().copied().unwrap_or("");
    }
    let mut rng = Rng::from_str(&format!("variant:{}:{}", family.id, token));
    family.template_ids[(rng.next_u64() as usize) % family.template_ids.len()]
}

fn make_family_task(family: &GeneratorFamily, level: u8, seed_token: &str) -> Task {
    let lvl = level.clamp(1, 3);
    if let Some(native) = family.native {
        quiz_native::generate_family(native, lvl, seed_token)
    } else {
        let tid = variant_template_id(family, seed_token);
        let tpl = template_by_id(tid).expect("template family references missing template");
        expand_template(tpl, lvl, seed_token)
    }
}

fn families_for(topic: &str, unit: Option<&str>) -> Vec<&'static GeneratorFamily> {
    procedural_families()
        .iter()
        .filter(|f| {
            if let Some(u) = unit {
                f.unit == Some(u)
            } else {
                topic == "mixed" || f.topic == topic
            }
        })
        .collect()
}

fn sample_families(
    pool: &[&'static GeneratorFamily],
    n: usize,
    level: u8,
    seed: &str,
) -> Vec<Task> {
    if pool.is_empty() || n == 0 {
        return Vec::new();
    }
    let mut rng = Rng::from_str(&format!("sample-fam:{seed}:{n}:{level}"));
    let mut out = Vec::with_capacity(n);
    let mut bag: Vec<&'static GeneratorFamily> = Vec::new();
    for i in 0..n {
        if bag.is_empty() {
            bag = pool.to_vec();
            rng.shuffle(&mut bag);
        }
        let fam = bag.pop().unwrap();
        out.push(make_family_task(
            fam,
            level,
            &format!("{seed}:{i}:{}", fam.id),
        ));
    }
    out
}

/// Generate a task by canonical family id, YAML template id, native family id
/// or curated slug/id. Deterministic for `(id, level, seed)`.
pub fn generate_question_by_id(id: &str, seed: &str, level: u8) -> Option<Task> {
    let lvl = level.clamp(1, 3);
    if let Some(fam) = generator_family_by_id(id) {
        return Some(make_family_task(fam, lvl, seed));
    }
    if let Some(tpl) = template_by_id(id) {
        return Some(expand_template(tpl, lvl, seed));
    }
    if let Some(task) = quiz_native::generate_family_by_id(id, lvl, seed) {
        return Some(task);
    }
    curated_task_by_id(id).cloned().map(|mut t| {
        ensure_task_complete(&mut t);
        t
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
        ensure_task_complete(&mut t);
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
        sample_families(&families_for(&topic, unit), count, level, &seed)
    } else if topic == "mental" {
        sample_templates(&templates_for("mental", None), count, level, &seed)
    } else {
        let mut fams = families_for(&topic, None);
        if fams.is_empty() {
            // Unknown topic behaves like the legacy app's balanced mixed mode.
            fams = families_for("mixed", None);
        }
        let cur = curated_for(&topic, None);
        if topic == "mixed" {
            let curated_n = ((count as f32) * 0.2)
                .round()
                .max(if count >= 5 { 1.0 } else { 0.0 }) as usize;
            let curated_n = curated_n.min(count / 2).min(cur.len());
            let mut out = sample_families(&fams, count - curated_n, level, &format!("{seed}:proc"));
            out.extend(sample_curated(&cur, curated_n, &seed));
            out
        } else {
            let curated_n = ((count as f32) * 0.2).floor() as usize;
            let curated_n = curated_n.min(count / 2).min(cur.len());
            let mut out = sample_families(&fams, count - curated_n, level, &format!("{seed}:proc"));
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
    let curated_n = (count / 5).clamp(1, 2).min(data::curated_tasks().len());
    let proc_target = count.saturating_sub(curated_n);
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
    let mut topic_order: Vec<&str> = topics.to_vec();
    rng.shuffle(&mut topic_order);
    let mut chosen: Vec<&'static GeneratorFamily> = Vec::new();
    let mut used: BTreeSet<&'static str> = BTreeSet::new();
    // One procedural task from every core topic first so the mix spans domains.
    for &t in &topic_order {
        if chosen.len() >= proc_target {
            break;
        }
        let pool: Vec<&'static GeneratorFamily> = procedural_families()
            .iter()
            .filter(|f| f.topic == t && !used.contains(f.id))
            .collect();
        if pool.is_empty() {
            continue;
        }
        let pick = pool[(rng.next_u64() as usize) % pool.len()];
        used.insert(pick.id);
        chosen.push(pick);
    }
    // Fill remaining slots with fresh families, cycling domains.
    let mut guard = 0;
    while chosen.len() < proc_target && guard < proc_target + 8 {
        let mut progressed = false;
        let mut order2 = topic_order.clone();
        rng.shuffle(&mut order2);
        for &t in &order2 {
            if chosen.len() >= proc_target {
                break;
            }
            let pool: Vec<&'static GeneratorFamily> = procedural_families()
                .iter()
                .filter(|f| f.topic == t && !used.contains(f.id))
                .collect();
            if pool.is_empty() {
                continue;
            }
            let pick = pool[(rng.next_u64() as usize) % pool.len()];
            used.insert(pick.id);
            chosen.push(pick);
            progressed = true;
        }
        if !progressed {
            // Recycle families from any core topic if distinct families run out.
            for &t in &topic_order {
                if chosen.len() >= proc_target {
                    break;
                }
                let pool: Vec<&'static GeneratorFamily> = procedural_families()
                    .iter()
                    .filter(|f| f.topic == t)
                    .collect();
                if pool.is_empty() {
                    continue;
                }
                chosen.push(pool[(rng.next_u64() as usize) % pool.len()]);
            }
            break;
        }
        guard += 1;
    }
    let curated_pool = curated_for("curated", None);
    let mut cur_bag = curated_pool.clone();
    rng.shuffle(&mut cur_bag);
    let mut curated_picks: Vec<Task> = Vec::new();
    for _ in 0..curated_n {
        if cur_bag.is_empty() {
            cur_bag = curated_pool.clone();
            rng.shuffle(&mut cur_bag);
        }
        if let Some(t) = cur_bag.pop() {
            curated_picks.push(t.clone());
        }
    }
    enum Item {
        Family(&'static GeneratorFamily),
        Curated(Task),
    }
    let mut items: Vec<Item> = chosen.into_iter().map(Item::Family).collect();
    items.extend(curated_picks.into_iter().map(Item::Curated));
    rng.shuffle(&mut items);
    let levels = [2u8, 2, 2, 1, 2, 3, 2, 2, 1, 2, 3, 2];
    let mut tasks = Vec::with_capacity(count);
    for (i, item) in items.into_iter().enumerate() {
        let lvl = levels[i % levels.len()];
        let mut t = match item {
            Item::Family(f) => make_family_task(f, lvl, &format!("{seed}:daily:{i}:{}", f.id)),
            Item::Curated(mut t) => {
                t.difficulty = lvl;
                t
            }
        };
        if t.id.is_empty() {
            t.id = format!("daily-{i}");
        }
        tasks.push(t);
    }
    tasks
}

pub fn problem_of_the_day(day: &str) -> Task {
    let curated = data::curated_tasks();
    let idx = (hash_seed(&format!("potd:{day}")) as usize) % curated.len();
    let mut task = curated[idx].clone();
    ensure_task_complete(&mut task);
    task
}

pub fn generate_unit_tasks(unit_id: &str, count: usize, seed: &str, test: bool) -> Vec<Task> {
    let mut pool = families_for("calculus", Some(unit_id));
    if pool.is_empty() {
        pool = families_for("calculus", None);
    }
    let mut rng = Rng::from_str(&format!("unit:{unit_id}:{seed}:{count}:{test}"));
    let mut bag = pool.clone();
    rng.shuffle(&mut bag);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        if bag.is_empty() {
            bag = pool.clone();
            rng.shuffle(&mut bag);
        }
        let fam = bag.pop().unwrap();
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
        out.push(make_family_task(
            fam,
            level,
            &format!("{seed}:{unit_id}:{i}:{}", fam.id),
        ));
    }
    out
}

pub fn generate_final_tasks(seed: &str) -> Vec<Task> {
    let counts: &[(&str, usize)] = &[
        ("limits", 4),
        ("derivatives", 6),
        ("applications", 4),
        ("integrals", 4),
        ("techniques", 4),
        ("series", 4),
        ("odes", 6),
    ];
    let mut all = Vec::new();
    for (unit, n) in counts {
        let pool = families_for("calculus", Some(unit));
        let mut tasks = sample_families(&pool, *n, 3, &format!("{seed}:{unit}"));
        if tasks.len() < *n {
            // pool fallback unlikely
            let pool2 = families_for("calculus", None);
            tasks.extend(sample_families(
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
            assert!(tasks.iter().all(|t| t.is_choice() || t.answer.is_some()));
        }
        let final_tasks = generate_final_tasks("final-seed");
        assert_eq!(final_tasks.len(), 32);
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
    fn merged_registry_covers_all_147_procedural_families_and_topics() {
        let families = procedural_families();
        assert_eq!(families.len(), 147, "total procedural families");
        let ids = all_generator_ids();
        assert_eq!(ids.len(), 147);
        let unique: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(unique.len(), 147, "duplicate canonical generator ids");
        assert_eq!(native_generator_ids().len(), 95);
        for nid in native_generator_ids() {
            assert!(
                unique.contains(nid),
                "native id {nid} missing from registry"
            );
        }
        let expected_by_topic: &[(&str, usize)] = &[
            ("calculus", 75),
            ("linearalgebra", 7),
            ("probability", 8),
            ("numbertheory", 11),
            ("trig", 6),
            ("complex", 9),
            ("quaternion", 7),
            ("geometry", 10),
            ("graphs", 9),
            ("patterns", 5),
        ];
        let mut proc_total = 0;
        for &(topic, n) in expected_by_topic {
            assert_eq!(
                procedural_topic_count(topic),
                n,
                "procedural count for {topic}"
            );
            proc_total += n;
        }
        assert_eq!(proc_total, 147);
        assert_eq!(procedural_topic_count("mixed"), 147);
        assert_eq!(curated_topic_count("curated"), 36);
        assert_eq!(topic_count("mixed"), 183);
        assert_eq!(topic_count("curated"), 36);

        // Topic registry YAML counts must agree with the generated families.
        let topics = data::topics_file();
        assert_eq!(topics.counts.procedural, 147);
        assert_eq!(topics.counts.curated, 36);
        assert_eq!(topics.counts.all, 183);
        for t in &topics.topics {
            assert_eq!(
                t.count,
                topic_count(&t.id),
                "topics.yaml count mismatch for {}",
                t.id
            );
        }

        // Every canonical id generates a valid task across levels and seeds.
        for id in all_generator_ids() {
            for level in 1..=3u8 {
                for seed in ["s1", "s2"] {
                    let task = generate_question_by_id(id, seed, level)
                        .unwrap_or_else(|| panic!("no task for {id}"));
                    assert!(!task.prompt.trim().is_empty(), "{id} prompt");
                    assert!(!task.solution.trim().is_empty(), "{id} solution");
                    assert!(!task.hints.is_empty(), "{id} hints");
                    assert!(
                        task.concept.is_some(),
                        "{id} concept missing ({} L{level})",
                        seed
                    );
                    assert_eq!(task.difficulty, level, "{id} difficulty");
                    if task.is_choice() {
                        let idx = task.correct_index.expect("choice idx");
                        assert!(idx < task.options.len(), "{id} idx range");
                        assert!(task.options.iter().all(|o| !o.reason.trim().is_empty()));
                    } else {
                        let ans = task.answer.expect("numeric answer");
                        assert!(ans.is_finite(), "{id} finite answer");
                        assert!(
                            grade_numeric(&task, &fmt_num(ans)).correct,
                            "{id} answer graded"
                        );
                        assert!(!task.mistakes.is_empty(), "{id} mistakes");
                        for m in &task.mistakes {
                            assert!(m.value.is_finite());
                            assert!((m.value - ans).abs() > 1e-7, "{id} mistake=answer");
                            assert!(m.reason.len() > 3);
                            assert!(!grade_numeric(&task, &fmt_num(m.value)).correct);
                        }
                    }
                }
            }
        }
        // Template ids and native ids remain directly addressable.
        assert!(generate_question_by_id("calc-lim-factor", "s", 2).is_some());
        assert!(generate_question_by_id("aux-limit-factor", "s", 2).is_some());
        assert!(generate_question_by_id("curated-birthday-23", "s", 2).is_some());
        assert!(generate_question_by_id("nope", "s", 2).is_none());
    }

    #[test]
    fn every_topic_generation_uses_valid_families_and_counts() {
        for topic in data::topics() {
            for level in 1..=3u8 {
                let req = GenerateRequest {
                    topic: Some(topic.id.clone()),
                    unit: None,
                    level: Some(level),
                    count: Some(12),
                    seed: Some(format!("topic-check-{}", topic.id)),
                };
                let tasks = generate_quiz(&req);
                assert_eq!(tasks.len(), 12, "topic {} count", topic.id);
                for t in &tasks {
                    assert!(!t.prompt.trim().is_empty());
                    assert!(!t.hints.is_empty());
                    assert!(!t.solution.trim().is_empty());
                    assert!(!t.explain.trim().is_empty());
                    assert!(t.concept.is_some(), "{} missing concept", t.id);
                    if topic.id != "mixed" && topic.id != "curated" {
                        assert_eq!(t.topic, topic.id, "topic mismatch for {}", t.id);
                    }
                    if t.is_choice() {
                        let idx = t.correct_index.unwrap_or(usize::MAX);
                        assert!(idx < t.options.len());
                        assert!(t.options.iter().all(|o| !o.reason.is_empty()));
                    } else {
                        let a = t.answer.expect("answer");
                        assert!(a.is_finite());
                        assert!(grade_numeric(t, &format!("{a}")).correct, "{}", t.id);
                    }
                }
            }
        }
        // Unit/final pools include the native calculus families too.
        for unit in [
            "limits",
            "derivatives",
            "applications",
            "integrals",
            "techniques",
            "series",
            "odes",
        ] {
            let tasks = generate_unit_tasks(unit, 16, "native-unit", true);
            assert_eq!(tasks.len(), 16);
            assert!(tasks
                .iter()
                .all(|t| t.topic == "calculus" && t.unit.as_deref() == Some(unit)));
        }
        let final_tasks = generate_final_tasks("native-final");
        assert_eq!(final_tasks.len(), 32);
        assert!(final_tasks.iter().all(|t| t.topic == "calculus"));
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
