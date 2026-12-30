//! Marathon Arena — 9 timed blitzes. All grading, hints, adaptive tiers and
//! summaries are computed by the Rust server; requests and responses are YAML.

use crate::api;
use crate::persist;
use crate::state::AppCtx;
use crate::ui::RichText;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use serde::{Deserialize, Serialize};

const FIELD_KEYS: [char; 16] = [
    'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', 'A', 'S', 'D', 'F', 'G', 'Z',
];
const FIELD_DIGITS: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];

fn field_key_label(idx: usize) -> String {
    let key = FIELD_KEYS.get(idx).copied().unwrap_or('?');
    if let Some(d) = FIELD_DIGITS.get(idx) {
        format!("{key}/{d}")
    } else {
        key.to_string()
    }
}

fn field_key_char(idx: usize) -> char {
    FIELD_KEYS.get(idx).copied().unwrap_or('?')
}

fn field_index_for_key(key: &str) -> Option<usize> {
    let ch = key.chars().next()?;
    if key.chars().count() != 1 {
        return None;
    }
    let up = ch.to_ascii_uppercase();
    if let Some(i) = FIELD_KEYS.iter().position(|k| *k == up) {
        return Some(i);
    }
    FIELD_DIGITS.iter().position(|k| *k == ch)
}

fn task_tokens(task: &BlitzTask) -> Vec<String> {
    let Some(map) = task.data.as_mapping() else {
        return Vec::new();
    };
    let Some(serde_yaml_ng::Value::Sequence(seq)) =
        map.get(serde_yaml_ng::Value::String("tokens".into()))
    else {
        return Vec::new();
    };
    seq.iter()
        .filter_map(|v| match v {
            serde_yaml_ng::Value::String(s) => Some(s.clone()),
            serde_yaml_ng::Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct AnswerShape {
    #[serde(rename = "type")]
    kind: String,
    labels: Option<Vec<String>>,
    rows: Option<usize>,
    cols: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct BlitzTask {
    id: String,
    kind: String,
    level: u8,
    title: String,
    instruction: String,
    data: serde_yaml_ng::Value,
    answer_shape: AnswerShape,
    fields: Vec<String>,
    #[serde(default)]
    hint: String,
    #[serde(default)]
    answer_prefixes: Vec<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct StartResponse {
    session_id: String,
    mode: String,
    duration_secs: u32,
    task: BlitzTask,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(default)]
struct StartRequest {
    mode: String,
    duration_secs: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(default)]
struct AnswerRequest {
    session_id: String,
    task_id: String,
    answer: Vec<String>,
    elapsed_ms: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(default)]
struct FinishRequest {
    session_id: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct AnswerResponse {
    correct: bool,
    expected: Vec<i64>,
    explanation: String,
    hint: String,
    show_solution: bool,
    attempts_on_task: u32,
    xp_gained: u32,
    xp_total: u32,
    combo: u32,
    best_combo: u32,
    solved: u32,
    first_try_solved: u32,
    attempts: u32,
    accuracy: f64,
    level: u8,
    level_streak: u8,
    next_task: Option<BlitzTask>,
    finished: bool,
    late: bool,
    time_left_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct KindSummary {
    kind: String,
    label: String,
    attempts: u32,
    correct: u32,
    accuracy: f64,
    avg_time_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct BlitzTargets {
    gold: u32,
    silver: u32,
    bronze: u32,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct BlitzSummary {
    session_id: String,
    mode: String,
    duration_secs: u32,
    elapsed_secs: f64,
    solved: u32,
    first_try_solved: u32,
    attempts: u32,
    accuracy: f64,
    best_combo: u32,
    xp: u32,
    avg_time_ms: u64,
    level: u8,
    rank: String,
    rank_tier: String,
    targets: BlitzTargets,
    by_kind: Vec<KindSummary>,
    coach: Vec<String>,
}

fn fmt_data_value(v: &serde_yaml_ng::Value) -> String {
    match v {
        serde_yaml_ng::Value::String(s) => s.clone(),
        serde_yaml_ng::Value::Number(n) => n.to_string(),
        serde_yaml_ng::Value::Bool(b) => b.to_string(),
        serde_yaml_ng::Value::Null => "—".into(),
        serde_yaml_ng::Value::Sequence(seq) => format!(
            "[{}]",
            seq.iter()
                .map(fmt_data_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        serde_yaml_ng::Value::Mapping(m) => {
            let mut parts = Vec::new();
            for (k, val) in m {
                parts.push(format!("{}: {}", fmt_data_value(k), fmt_data_value(val)));
            }
            format!("{{{}}}", parts.join(", "))
        }
        serde_yaml_ng::Value::Tagged(t) => fmt_data_value(&t.value),
    }
}

fn fmt_matrix(v: &serde_yaml_ng::Value) -> String {
    match v {
        serde_yaml_ng::Value::Sequence(rows) => {
            let rs: Vec<String> = rows
                .iter()
                .map(|r| match r {
                    serde_yaml_ng::Value::Sequence(cells) => format!(
                        "[{}]",
                        cells
                            .iter()
                            .map(fmt_data_value)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    other => fmt_data_value(other),
                })
                .collect();
            format!("[{}]", rs.join(", "))
        }
        other => fmt_data_value(other),
    }
}

fn format_task_data(data: &serde_yaml_ng::Value) -> Vec<String> {
    let mut lines = Vec::new();
    let serde_yaml_ng::Value::Mapping(map) = data else {
        if !data.is_null() {
            lines.push(fmt_data_value(data));
        }
        return lines;
    };
    let get = |k: &str| map.get(serde_yaml_ng::Value::String(k.to_string()));
    let expr = get("expr").map(fmt_data_value).unwrap_or_default();
    if !expr.is_empty() {
        lines.push(expr.clone());
    }
    let expr_has = |needle: &str| expr.contains(needle);
    // Matrices / systems
    if let Some(m) = get("matrix") {
        if !expr_has("[") {
            let mut s = fmt_matrix(m);
            if let Some(rhs) = get("rhs") {
                s.push_str(&format!("   ·   rhs = {}", fmt_data_value(rhs)));
            }
            lines.push(s);
        }
    }
    for (key, label) in [
        ("u", "u"),
        ("v", "v"),
        ("vector", "v"),
        ("scalar", "k"),
        ("p", "p"),
        ("n", "n"),
        ("q", "q"),
        ("r", "r"),
    ] {
        if let Some(val) = get(key) {
            let shown = if matches!(key, "u" | "v" | "vector") {
                fmt_vector_column(val)
            } else {
                fmt_datapoint(val)
            };
            if !expr_has(&shown) && !shown.is_empty() {
                let dup = lines.iter().any(|l| l == &format!("{label} = {shown}"));
                if !dup {
                    lines.push(format!("{label} = {shown}"));
                }
            }
        }
    }
    if let Some(v) = get("vector") {
        let s = fmt_datapoint(v);
        lines.push(format!("vector = {s}"));
    }
    if let Some(v) = get("op") {
        lines.push(format!("operation: {}", fmt_data_value(v)));
    }
    if let Some(v) = get("text") {
        let s = fmt_data_value(v);
        if !expr_has(&s) {
            lines.push(s);
        }
    }
    if let Some(v) = get("tag") {
        let s = fmt_data_value(v);
        if !expr_has(&s) {
            lines.push(format!("kind: {s}"));
        }
    }
    if let Some(v) = get("index") {
        lines.push(format!("index n = {}", fmt_data_value(v)));
    }
    if let Some(v) = get("ask") {
        lines.push(format!("find: {}", fmt_data_value(v)));
    }
    if let Some(v) = get("solid") {
        lines.push(format!("solid: {}", fmt_data_value(v)));
    }
    if let Some(v) = get("equation") {
        lines.push(format!("equation: {}", fmt_data_value(v)));
    }
    // if nothing useful was extracted, list scalar fields
    if lines.is_empty() {
        for (k, v) in map {
            let key = fmt_data_value(k);
            if matches!(key.as_str(), "kind" | "type") {
                continue;
            }
            if !v.is_null()
                && !matches!(
                    v,
                    serde_yaml_ng::Value::Sequence(_) | serde_yaml_ng::Value::Mapping(_)
                )
            {
                lines.push(format!("{key}: {}", fmt_data_value(v)));
            }
        }
    }
    lines
}

fn yaml_num_i64(v: &serde_yaml_ng::Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f.round() as i64))
}

fn system_matrix(task: &BlitzTask) -> Option<(Vec<Vec<i64>>, Vec<i64>)> {
    let map = task.data.as_mapping()?;
    let matrix = map
        .get(serde_yaml_ng::Value::String("matrix".into()))?
        .as_sequence()?;
    let rhs = map
        .get(serde_yaml_ng::Value::String("rhs".into()))?
        .as_sequence()?;
    let rows: Vec<Vec<i64>> = matrix
        .iter()
        .map(|r| {
            r.as_sequence()
                .map(|cells| cells.iter().filter_map(yaml_num_i64).collect())
        })
        .collect::<Option<Vec<_>>>()?;
    let rhs_vals: Vec<i64> = rhs.iter().filter_map(yaml_num_i64).collect();
    if rows.is_empty() || rhs_vals.len() != rows.len() {
        return None;
    }
    Some((rows, rhs_vals))
}

fn reorder_system_task(task: &mut BlitzTask, from: usize, to: usize) -> bool {
    let Some((mut rows, mut rhs)) = system_matrix(task) else {
        return false;
    };
    if from >= rows.len() || to >= rows.len() || from == to {
        return false;
    }
    let moved_row = rows.remove(from);
    rows.insert(to, moved_row);
    let moved_rhs = rhs.remove(from);
    rhs.insert(to, moved_rhs);
    let Some(map) = task.data.as_mapping_mut() else {
        return false;
    };
    let matrix_v = serde_yaml_ng::Value::Sequence(
        rows.into_iter()
            .map(|r| {
                serde_yaml_ng::Value::Sequence(
                    r.into_iter()
                        .map(|n| serde_yaml_ng::Value::Number(serde_yaml_ng::Number::from(n)))
                        .collect(),
                )
            })
            .collect(),
    );
    let rhs_v = serde_yaml_ng::Value::Sequence(
        rhs.into_iter()
            .map(|n| serde_yaml_ng::Value::Number(serde_yaml_ng::Number::from(n)))
            .collect(),
    );
    map.insert(serde_yaml_ng::Value::String("matrix".into()), matrix_v);
    map.insert(serde_yaml_ng::Value::String("rhs".into()), rhs_v);
    true
}

fn system_row_text(row: &BlitzTask, idx: usize) -> (String, i64) {
    let Some((rows, rhs)) = system_matrix(row) else {
        return (String::new(), 0);
    };
    let vars = row
        .answer_shape
        .labels
        .clone()
        .unwrap_or_else(|| vec!["x".into(), "y".into()]);
    let r = &rows[idx];
    let mut lhs = String::new();
    for (ci, coef) in r.iter().enumerate() {
        if *coef == 0 {
            continue;
        }
        let name = vars
            .get(ci)
            .cloned()
            .unwrap_or_else(|| format!("x{}", ci + 1));
        let abs = coef.abs();
        let term = if abs == 1 {
            name
        } else {
            format!("{abs}{name}")
        };
        if lhs.is_empty() {
            lhs = if *coef < 0 {
                format!("−{term}")
            } else {
                term
            };
        } else if *coef < 0 {
            lhs.push_str(&format!(" − {term}"));
        } else {
            lhs.push_str(&format!(" + {term}"));
        }
    }
    if lhs.is_empty() {
        lhs = "0".into();
    }
    (lhs, rhs.get(idx).copied().unwrap_or(0))
}

fn fmt_vector_column(v: &serde_yaml_ng::Value) -> String {
    match v {
        serde_yaml_ng::Value::Sequence(items) => format!(
            "[{}]",
            items
                .iter()
                .map(|x| format!("[{}]", fmt_data_value(x)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => fmt_data_value(other),
    }
}

fn fmt_datapoint(v: &serde_yaml_ng::Value) -> String {
    match v {
        serde_yaml_ng::Value::Sequence(items) => format!(
            "({})",
            items
                .iter()
                .map(fmt_data_value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        serde_yaml_ng::Value::Mapping(_) => fmt_matrix(v),
        other => fmt_data_value(other),
    }
}

fn field_labels(task: &BlitzTask) -> Vec<String> {
    let mut labels = if !task.fields.is_empty() {
        task.fields.clone()
    } else if let Some(l) = &task.answer_shape.labels {
        l.clone()
    } else {
        Vec::new()
    };
    if labels.is_empty() {
        let n = match task.answer_shape.kind.as_str() {
            "matrix" => task.answer_shape.rows.unwrap_or(2) * task.answer_shape.cols.unwrap_or(2),
            "vector" => task
                .answer_shape
                .labels
                .as_ref()
                .map(|l| l.len())
                .unwrap_or(2),
            _ => 1,
        };
        labels = (0..n.max(1)).map(|i| format!("value {}", i + 1)).collect();
    }
    if labels.len() == 1 && labels[0].is_empty() {
        labels[0] = "answer".into();
    }
    labels
}

#[allow(clippy::too_many_arguments)]
fn start_blitz(
    mode: String,
    duration: u32,
    mut session_id: Signal<Option<String>>,
    mut task: Signal<Option<BlitzTask>>,
    mut remaining: Signal<f64>,
    loading: Signal<bool>,
    error: Signal<Option<String>>,
    mut stats: Signal<StatsLite>,
    mut feedback: Signal<Option<FeedbackState>>,
    mut inputs: Signal<Vec<String>>,
) {
    let mut loading = loading;
    let mut error = error;
    loading.set(true);
    error.set(None);
    feedback.set(None);
    session_id.set(None);
    task.set(None);
    stats.set(StatsLite::default());
    inputs.set(Vec::new());
    let req = StartRequest {
        mode,
        duration_secs: Some(duration),
    };
    let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
    spawn(async move {
        match api::api_post_yaml("/api/blitz/start", &yaml).await {
            Ok(raw) => match serde_yaml_ng::from_str::<StartResponse>(&raw) {
                Ok(resp) => {
                    session_id.set(Some(resp.session_id));
                    remaining.set(resp.duration_secs as f64);
                    let fl = field_labels(&resp.task);
                    inputs.set(vec![String::new(); fl.len()]);
                    task.set(Some(resp.task));
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(format!("Invalid start YAML: {e}")));
                    loading.set(false);
                }
            },
            Err(e) => {
                error.set(Some(e));
                loading.set(false);
            }
        }
    });
}

fn finish_blitz(
    ctx: AppCtx,
    mode: String,
    session_id: String,
    mut summary: Signal<Option<BlitzSummary>>,
    mut submitting: Signal<bool>,
) {
    if submitting() {
        return;
    }
    submitting.set(true);
    let req = FinishRequest { session_id };
    let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
    spawn(async move {
        match api::api_post_yaml("/api/blitz/finish", &yaml).await {
            Ok(raw) => match serde_yaml_ng::from_str::<BlitzSummary>(&raw) {
                Ok(s) => {
                    let day = ctx.day.read().clone();
                    let mode_c = mode.clone();
                    let s_save = s.clone();
                    ctx.commit(|save| {
                        save.record_answer(
                            &format!("marathon:{mode_c}"),
                            s_save.solved > 0,
                            s_save.xp,
                            &day,
                        );
                        save.save_blitz(
                            &s_save.mode,
                            s_save.solved,
                            s_save.first_try_solved,
                            s_save.attempts,
                            s_save.accuracy,
                            s_save.best_combo,
                            s_save.xp,
                            s_save.duration_secs,
                            &day,
                        );
                        save.record_session();
                    });
                    summary.set(Some(s));
                    submitting.set(false);
                }
                Err(e) => {
                    ctx.notify(format!("Invalid summary YAML: {e}"));
                    submitting.set(false);
                }
            },
            Err(e) => {
                ctx.notify(format!("Finish failed: {e}"));
                submitting.set(false);
            }
        }
    });
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct StatsLite {
    solved: u32,
    first_try: u32,
    attempts: u32,
    accuracy: f64,
    combo: u32,
    best_combo: u32,
    xp: u32,
    level: u8,
    level_streak: u8,
    time_left: u64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct FeedbackState {
    correct: bool,
    show_solution: bool,
    title: String,
    body: String,
    explanation: String,
    expected: Vec<i64>,
    xp_gained: u32,
    next_task: Option<BlitzTask>,
    finished: bool,
}

#[component]
pub fn MarathonHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let data = lattice_core::data::marathons();
    let mut duration = ctx.blitz_duration;
    let dur_secs = duration();
    let runs = save.blitz.runs.len();
    let total_solved: u32 = save.blitz.bests.values().map(|b| b.solved).sum();
    let best_combo: u32 = save
        .blitz
        .bests
        .values()
        .map(|b| b.best_combo)
        .max()
        .unwrap_or(0);
    let total_xp: u32 = save.blitz.bests.values().map(|b| b.xp).sum();
    rsx! {
        div { class: "page marathons-page",
            header { class: "arena-hero",
                div { class: "arena-hero-copy",
                    div { class: "eyebrow light", span { class: "dot amber" } "MARATHON ARENA · YAML API" }
                    h1 { "Five minutes. " br {} em { "Full focus." } }
                    p { "Timed algorithm blitzes graded by the Rust engine. Fields check instantly; a miss gives a vivid hint and keeps the task open; a second miss shows the worked answer." }
                    div { class: "hero-actions",
                        button { class: "btn btn-primary btn-lg", onclick: move |_| {
                            let m = data.modes.first().map(|m| m.id.clone()).unwrap_or_else(|| "gauss".into());
                            ctx.set_blitz_duration(dur_secs);
                            ctx.navigate(&format!("#/marathons/run/{}?duration={}&run={}", m, dur_secs, crate::state::fresh_seed()));
                        }, "▷ Start {dur_secs / 60}:00 Gauss Blitz" }
                        button { class: "btn btn-ghost-light btn-lg", onclick: move |_| ctx.navigate("#/exams"), "★ Exam Hall →" }
                    }
                }
                div { class: "arena-hero-side",
                    div { class: "arena-stats",
                        div { strong { "{runs}" } span { "blitzes run" } }
                        div { strong { "{total_solved}" } span { "tasks solved" } }
                        div { strong { "×{best_combo}" } span { "best combo" } }
                        div { strong { "{total_xp}" } span { "XP earned" } }
                    }
                    div { class: "duration-row",
                        span { class: "eyebrow light", "ROUND LENGTH" }
                        for d in data.durations.iter() {
                            button {
                                class: if d.secs == dur_secs { "dur-btn is-active" } else { "dur-btn" },
                                onclick: move |_| duration.set(d.secs),
                                "{d.label} {d.name}"
                            }
                        }
                    }
                }
            }
            section { class: "section-head",
                div { div { class: "eyebrow", "CHOOSE YOUR BLITZ" } h2 { "Pick a discipline. " em { "Beat the clock." } } }
                div { class: "section-note", "5:00 per run · auto-check & hints · 3 adaptive tiers" }
            }
            div { class: "arena-grid",
                for mode in data.modes.iter() {
                    {
                        let best = save.blitz.bests.get(&mode.id).cloned();
                        let mid = mode.id.clone();
                        let color = mode.color.clone();
                        let dur = duration();
                        rsx! {
                            article { class: "arena-card", style: "--mc:{color};",
                                div { class: "arena-card-top",
                                    span { class: "arena-ico", "{mode.icon.chars().next().unwrap_or('◆')}" }
                                    span { class: "arena-tag", "{mode.tag.to_uppercase()}" }
                                }
                                h3 { "{mode.name}" }
                                p { "{mode.blurb}" }
                                div { class: "arena-best",
                                    span { class: "eyebrow", "PERSONAL BEST" }
                                    if let Some(b) = &best { strong { "{b.solved} solved · {b.accuracy:.0}% · best combo ×{b.best_combo}" } }
                                    else { strong { "No run yet" } }
                                    small { "{mode.tip}" }
                                }
                                button { class: "btn btn-mode btn-block", onclick: move |_| {
                                    ctx.set_blitz_duration(dur);
                                    ctx.navigate(&format!("#/marathons/run/{}?duration={}&run={}", mid, dur, crate::state::fresh_seed()));
                                }, "▷ Start {mode.short} {dur / 60}:00" }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note", "Modes: " code { "data/marathons.yaml" } " · playbooks: " code { "data/playbooks.yaml" } " · engine: " code { "POST /api/blitz/*" } }
        }
    }
}

#[component]
pub fn BlitzRunnerView(mode: String, duration: u32, #[props(default)] run: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = lattice_core::data::marathon_mode(&mode).cloned();
    let title = meta
        .as_ref()
        .map(|m| m.name.clone())
        .unwrap_or_else(|| mode.clone());
    let accent = meta
        .as_ref()
        .map(|m| m.color.clone())
        .unwrap_or_else(|| "#3B63F6".into());
    let session_key = persist::blitz_session_key(&mode, duration, &run);
    let restored = use_hook(|| persist::load_blitz_snapshot(&session_key));
    let restored_present = restored.is_some();
    let restored_session_id = restored.as_ref().map(|s| s.session_id.clone());
    let restored_task = restored.as_ref().map(|s| s.task.clone());
    let restored_remaining = restored
        .as_ref()
        .map(|s| s.remaining_secs)
        .unwrap_or(duration as f64);
    let restored_stats = restored
        .as_ref()
        .map(|s| s.stats.clone())
        .unwrap_or_default();
    let restored_feedback = restored.as_ref().and_then(|s| s.feedback.clone());
    let restored_inputs = restored
        .as_ref()
        .map(|s| s.inputs.clone())
        .unwrap_or_default();
    let session_id = use_signal(move || restored_session_id);
    let mut task = use_signal(move || restored_task);
    let mut remaining = use_signal(move || restored_remaining);
    let loading = use_signal(move || !restored_present);
    let error = use_signal(|| Option::<String>::None);
    let mut stats = use_signal(move || restored_stats);
    let mut feedback = use_signal(move || restored_feedback);
    let mut inputs = use_signal(move || restored_inputs);
    let summary = use_signal(|| Option::<BlitzSummary>::None);
    let submitting = use_signal(|| false);
    let mut started = use_signal(move || restored_present);
    let mut pb_idx = use_signal(|| 0usize);
    let mut checking = use_signal(|| false);
    let mut finished_once = use_signal(|| false);
    let mut hint_open = use_signal(|| false);
    let mut drag_token = use_signal(|| Option::<String>::None);
    let mut drag_row = use_signal(|| Option::<usize>::None);

    // Global keyboard shortcuts: H toggles the pre-answer hint; Q/W/E/R… (or
    // the digit row) focuses answer fields in layout order.
    let key_guard = use_hook(move || {
        std::rc::Rc::new(api::listen_keydown(move |ev: web_sys::KeyboardEvent| {
            if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                return;
            }
            let key = ev.key();
            if key.eq_ignore_ascii_case("h") {
                let has_hint = task
                    .read()
                    .as_ref()
                    .map(|t| !t.hint.is_empty())
                    .unwrap_or(false);
                if has_hint {
                    ev.prevent_default();
                    hint_open.set(!hint_open());
                }
                return;
            }
            if key.chars().count() != 1 {
                return;
            }
            let ch = key.chars().next().unwrap_or(' ');
            if ch.is_ascii_digit() && api::active_element_is_text_input() {
                return;
            }
            if let Some(i) = field_index_for_key(&key) {
                let count = task
                    .read()
                    .as_ref()
                    .map(|t| field_labels(t).len())
                    .unwrap_or(0);
                if i < count {
                    ev.prevent_default();
                    api::focus_nth(".blitz-run .blitz-field input", i);
                }
            }
        }))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    // Persist in-progress blitz state for reload restoration (1 s timer buckets).
    let persist_key = session_key.clone();
    let persist_mode = mode.clone();
    let last_persisted = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<String>)));
    use_effect(move || {
        let ready = !loading();
        let summary_val = summary.read().clone();
        let sid = session_id.read().clone();
        let task_val = task.read().clone();
        let rem_val = remaining();
        let stats_val = stats.read().clone();
        let feedback_val = feedback.read().clone();
        let inputs_val = inputs.read().clone();
        if !ready {
            return;
        }
        if summary_val.is_some() {
            persist::clear_blitz_snapshot(&persist_key);
            return;
        }
        let (Some(sid), Some(task_val)) = (sid, task_val) else {
            return;
        };
        let bucket = rem_val.ceil() as i64;
        let fp = format!(
            "{sid}|{}|{}|{:?}|{:?}|{:?}",
            task_val.id, bucket, stats_val, feedback_val, inputs_val
        );
        if last_persisted.borrow().as_deref() == Some(fp.as_str()) {
            return;
        }
        *last_persisted.borrow_mut() = Some(fp);
        persist::save_blitz_snapshot(&persist::BlitzSessionSnapshot {
            schema: persist::SESSION_SCHEMA.into(),
            version: persist::SESSION_VERSION,
            key: persist_key.clone(),
            mode: persist_mode.clone(),
            duration_secs: duration,
            session_id: sid,
            task: task_val,
            remaining_secs: rem_val,
            stats: stats_val,
            feedback: feedback_val,
            inputs: inputs_val,
        });
    });

    // Start once.
    let mode_start = mode.clone();
    use_hook(move || {
        if !started() {
            started.set(true);
            start_blitz(
                mode_start.clone(),
                duration,
                session_id,
                task,
                remaining,
                loading,
                error,
                stats,
                feedback,
                inputs,
            );
        }
    });

    // Countdown + auto finish.
    let mode_timer = mode.clone();
    use_future(move || {
        let mode_timer = mode_timer.clone();
        async move {
            loop {
                TimeoutFuture::new(250).await;
                if summary.read().is_some() {
                    break;
                }
                if session_id.read().is_none() {
                    continue;
                }
                let nv = (remaining() - 0.25).max(0.0);
                remaining.set(nv);
                if nv <= 0.0 && !finished_once() {
                    finished_once.set(true);
                    if let Some(sid) = session_id.read().clone() {
                        finish_blitz(ctx, mode_timer.clone(), sid, summary, submitting);
                    }
                    break;
                }
            }
        }
    });

    let mode_submit = mode.clone();
    let mode_advance = mode.clone();
    let submit = {
        move || {
            if checking() || summary.read().is_some() {
                return;
            }
            // Once a task is solved, Enter / Check advances instead of
            // re-submitting the old task id (which the server has already
            // replaced with the next task -> HTTP 409).
            let fb_now = feedback.read().clone();
            if let Some(fb_now) = fb_now {
                if fb_now.correct {
                    if fb_now.finished {
                        if let Some(sid) = session_id.read().clone() {
                            finish_blitz(ctx, mode_advance.clone(), sid, summary, submitting);
                        }
                    } else if let Some(nt) = fb_now.next_task.clone() {
                        let fl = field_labels(&nt);
                        inputs.set(vec![String::new(); fl.len()]);
                        feedback.set(None);
                        hint_open.set(false);
                        task.set(Some(nt));
                    }
                    return;
                }
            }
            let Some(t) = task.read().clone() else {
                return;
            };
            let Some(sid) = session_id.read().clone() else {
                return;
            };
            let n_fields = field_labels(&t).len();
            let mut cur = inputs.read().clone();
            if cur.len() < n_fields {
                cur.resize(n_fields, String::new());
            }
            let ans: Vec<String> = cur.into_iter().map(|s| s.trim().to_string()).collect();
            if ans.is_empty() {
                return;
            }
            let req = AnswerRequest {
                session_id: sid,
                task_id: t.id.clone(),
                answer: ans,
                elapsed_ms: Some(0),
            };
            let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
            checking.set(true);
            spawn(async move {
                match api::api_post_yaml("/api/blitz/answer", &yaml).await {
                    Ok(raw) => match serde_yaml_ng::from_str::<AnswerResponse>(&raw) {
                        Ok(resp) => {
                            stats.set(StatsLite {
                                solved: resp.solved,
                                first_try: resp.first_try_solved,
                                attempts: resp.attempts,
                                accuracy: resp.accuracy,
                                combo: resp.combo,
                                best_combo: resp.best_combo,
                                xp: resp.xp_total,
                                level: resp.level,
                                level_streak: resp.level_streak,
                                time_left: resp.time_left_ms,
                            });
                            remaining.set((resp.time_left_ms as f64 / 1000.0).max(remaining()));
                            if resp.correct {
                                feedback.set(Some(FeedbackState {
                                    correct: true,
                                    show_solution: false,
                                    title: "Correct".into(),
                                    body: format!("+{} XP · combo ×{}", resp.xp_gained, resp.combo),
                                    explanation: resp.explanation.clone(),
                                    expected: resp.expected.clone(),
                                    xp_gained: resp.xp_gained,
                                    next_task: resp.next_task.clone(),
                                    finished: resp.finished,
                                }));
                                // move to next task automatically after a short beat? Show Next button.
                            } else if resp.show_solution {
                                feedback.set(Some(FeedbackState {
                                    correct: false,
                                    show_solution: true,
                                    title: "Worked answer".into(),
                                    body: resp.hint.clone(),
                                    explanation: resp.explanation.clone(),
                                    expected: resp.expected.clone(),
                                    xp_gained: 0,
                                    next_task: None,
                                    finished: false,
                                }));
                            } else {
                                feedback.set(Some(FeedbackState {
                                    correct: false,
                                    show_solution: false,
                                    title: "Not quite".into(),
                                    body: resp.hint.clone(),
                                    explanation: String::new(),
                                    expected: Vec::new(),
                                    xp_gained: 0,
                                    next_task: None,
                                    finished: false,
                                }));
                            }
                            checking.set(false);
                        }
                        Err(e) => {
                            ctx.notify(format!("Invalid answer YAML: {e}"));
                            checking.set(false);
                        }
                    },
                    Err(e) => {
                        ctx.notify(format!("Answer failed: {e}"));
                        checking.set(false);
                    }
                }
            });
        }
    };
    let submit = std::rc::Rc::new(std::cell::RefCell::new(submit));

    if let Some(s) = summary.read().clone() {
        let by_kind = s.by_kind.clone();
        let acc_pill = format!(
            "Solved {} · first-try {} · accuracy {:.0}%",
            s.solved, s.first_try_solved, s.accuracy
        );
        let avg_line = format!(
            "Mode: {} · {} attempts · avg {}ms · saved to YAML profile",
            mode, s.attempts, s.avg_time_ms
        );
        let coach = s.coach.clone();
        let sid = session_id.read().clone().unwrap_or_default();
        let _ = sid;
        let mode_retry = mode.clone();
        return rsx! {
            div { class: "runner-view blitz-summary", style: "--mc:{accent};",
                header { class: "runner-top",
                    button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/marathons"), "← Arena" }
                    div { class: "runner-title", "{title}" }
                }
                main { class: "runner-summary",
                    div { class: "summary-card",
                        div { class: "eyebrow", "BLITZ COMPLETE · YAML SUMMARY" }
                        h1 { "{s.rank} · {s.rank_tier}" }
                        div { class: "pass-pill", "{acc_pill}" }
                        div { class: "summary-stats",
                            div { strong { "{s.solved}" } span { "solved" } }
                            div { strong { "{s.first_try_solved}" } span { "first try" } }
                            div { strong { "×{s.best_combo}" } span { "best combo" } }
                            div { strong { "+{s.xp} XP" } span { "earned" } }
                        }
                        div { class: "summary-actions",
                            button { class: "btn btn-primary", onclick: move |_| ctx.navigate(&format!("#/marathons/run/{}?duration={}", mode_retry, duration)), "Run again" }
                            button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/marathons"), "← Arena hub" }
                            button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/exams"), "Exam Hall →" }
                        }
                    }
                    if !by_kind.is_empty() {
                        section { class: "review-block",
                            div { class: "eyebrow", "SKILL SPLIT" }
                            for k in by_kind.iter() {
                                {
                                    let w = format!("width:{:.0}%;", k.accuracy.clamp(0.0, 100.0));
                                    rsx! {
                                        div { class: "topic-row",
                                            span { class: "topic-name", "{k.label}" }
                                            div { class: "bar", i { style: "{w}" } }
                                            span { class: "topic-count", "{k.correct}/{k.attempts}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !coach.is_empty() {
                        section { class: "review-block",
                            div { class: "eyebrow", "COACH NOTES" }
                            for c in coach.iter() { div { class: "suggestion-card", p { "{c}" } } }
                        }
                    }
                    div { class: "review-block muted small", "{avg_line}" }
                }
            }
        };
    }

    if loading() {
        return rsx! { div { class: "runner-view", header { class: "runner-top", button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/marathons"), "← Arena" } div { class: "runner-title", "{title}" } } div { class: "empty-panel", "Preparing YAML blitz session…" } } };
    }
    if let Some(err) = error() {
        return rsx! {
            div { class: "runner-view",
                header { class: "runner-top", button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/marathons"), "← Arena" } div { class: "runner-title", "{title}" } }
                div { class: "empty-panel",
                    h2 { "Blitz engine unavailable" }
                    div { class: "inline-error", "{err}" }
                    p { class: "muted", "Marathons need the Rust server: cargo run -p lattice-server" }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/marathons"), "← Back to Arena" }
                }
            }
        };
    }
    let Some(t) = task.read().clone() else {
        return rsx! { div { class: "runner-view", div { class: "empty-panel", "No active task." } } };
    };
    let labels = field_labels(&t);
    let vals = inputs();
    let fb = feedback();
    let fb_correct = fb.as_ref().map(|f| f.correct).unwrap_or(false);
    let st = stats();
    let rem = remaining().max(0.0);
    let clock = format!("{:02}:{:02}", rem as u32 / 60, rem as u32 % 60);
    let data_lines = format_task_data(&t.data);
    let pages = lattice_core::data::playbooks()
        .get(&mode)
        .cloned()
        .unwrap_or_default();
    let pi = pb_idx().min(pages.len().saturating_sub(1));
    let page = pages.get(pi).cloned();
    let field_count = labels.len();
    let submit_btn = submit.clone();
    let is_multi = field_count > 1;
    let is_vector = t.answer_shape.kind == "vector";
    let tokens = task_tokens(&t);
    let hint_text = t.hint.clone();
    let hint_visible = hint_open();
    let tier_hint = if st.level_streak > 0 {
        format!(
            "{} first-try solve(s) toward next tier",
            2u32.saturating_sub(st.level_streak as u32)
        )
    } else {
        "Two first-try solves promote a tier; a miss drops one.".to_string()
    };
    let submit_rc = submit.clone();

    // consume feedback / next task handlers
    let has_next = fb
        .as_ref()
        .map(|f| f.next_task.is_some() || f.finished)
        .unwrap_or(false);

    rsx! {
        div { class: "runner-view blitz-run", style: "--mc:{accent};",
            header { class: "runner-top blitz-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/marathons"), "← Arena" }
                div { class: "runner-title", "{title}" }
                div { class: "blitz-hud",
                    span { class: "hud-pill", "COMBO ×{st.combo}" }
                    span { class: "hud-pill", "SOLVED {st.solved}" }
                    span { class: "hud-pill", "XP {st.xp}" }
                    span { class: if rem <= 20.0 { "runner-timer is-low" } else { "runner-timer" }, "◷ {clock}" }
                }
                button { class: "btn btn-dark btn-sm", disabled: submitting(), onclick: {
                    let sid = session_id.read().clone().unwrap_or_default();
                    let m = mode_submit.clone();
                    move |_| { let sid = sid.clone(); let m = m.clone(); finish_blitz(ctx, m, sid, summary, submitting); }
                }, "Finish" }
            }
            div { class: "blitz-layout",
                main { class: "blitz-main",
                    div { class: "task-card blitz-card",
                        div { class: "card-kicker",
                            span { class: "topic-chip", "{t.title}" }
                            span { class: "picked-chip", "TIER {t.level} · {t.kind.to_uppercase()}" }
                        }
                        div { class: "task-prompt is-long", "{t.instruction}" }
                        if t.kind == "system2" || t.kind == "system3" {
                            if let Some((rows, _rhs)) = system_matrix(&t) {
                                div { class: "blitz-data",
                                    div { class: "sys-display",
                                        for ri in 0..rows.len() {
                                            {
                                                let (lhs, rhs_val) = system_row_text(&t, ri);
                                                let from_row = drag_row();
                                                let is_drop = from_row.is_some() && from_row != Some(ri);
                                                let cls = if is_drop { "sys-row is-draggable is-drop-target" } else if from_row == Some(ri) { "sys-row is-draggable is-dragging" } else { "sys-row is-draggable" };
                                                let mut task_sig = task;
                                                rsx! {
                                                    div {
                                                        class: "{cls}",
                                                        draggable: "true",
                                                        title: "Drag to reorder rows for elimination",
                                                        ondragstart: move |_| drag_row.set(Some(ri)),
                                                        ondragend: move |_| drag_row.set(None),
                                                        ondragover: move |e| { e.prevent_default(); },
                                                        ondrop: move |e| {
                                                            e.prevent_default();
                                                            if let Some(from) = drag_row() {
                                                                if from != ri {
                                                                    let cur_opt = task_sig.read().clone();
                                                                    if let Some(mut cur) = cur_opt {
                                                                        if reorder_system_task(&mut cur, from, ri) {
                                                                            task_sig.set(Some(cur));
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            drag_row.set(None);
                                                        },
                                                        span { class: "sys-lhs", "{lhs}" }
                                                        span { class: "sys-eq", "=" }
                                                        span { class: "sys-rhs", "{rhs_val}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "sys-hint", "Drag rows to reorder them for elimination." }
                                }
                            }
                        } else if !data_lines.is_empty() {
                            div { class: "blitz-data",
                                for line in data_lines.iter() {
                                    div { class: "blitz-data-line", dangerous_inner_html: "{crate::state::tex_inline_html(line)}" }
                                }
                            }
                        }
                        if is_vector {
                            div { class: "answer-row blitz-answer-row vector-answer-row ans-line",
                                span { class: "ans-eq", "=" }
                                div { class: "matrix-input is-compact is-vector ans-bracket-wrap",
                                    span { class: "mat-bracket left" }
                                    div { class: "ans-vec-fields",
                                        for (fi, lab) in labels.iter().enumerate() {
                                            {
                                                let val = vals.get(fi).cloned().unwrap_or_default();
                                                let key_lab = field_key_label(fi);
                                                let aria = format!("{} (field {})", lab, key_lab);
                                                rsx! {
                                                    label { class: "ans-vec-row blitz-field vector-field",
                                                        span { class: "ans-field-label", "{lab}" }
                                                        span { class: "blitz-field-label", title: "{aria}", "{key_lab} · {lab}" }
                                                        span { class: "ans-field-wrap",
                                                            span { class: "field-key", "{field_key_char(fi)}" }
                                                            input {
                                                                class: "blitz-input ans-cell blitz-field-input",
                                                                r#type: "text",
                                                                disabled: fb_correct,
                                                                inputmode: "decimal",
                                                                autocomplete: "off",
                                                                ondragover: move |e| { e.prevent_default(); },
                                                                ondrop: move |e| {
                                                                    e.prevent_default();
                                                                    if let Some(val) = drag_token() {
                                                                        let mut v = inputs.read().clone();
                                                                        if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                                        v[fi] = val;
                                                                        inputs.set(v);
                                                                    }
                                                                },
                                                                value: "{val}",
                                                                oninput: move |e| {
                                                                    let mut v = inputs.read().clone();
                                                                    if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                                    v[fi] = e.value();
                                                                    inputs.set(v);
                                                                },
                                                                onkeydown: { let s = submit_rc.clone(); move |e: KeyboardEvent| { if e.key() == Key::Enter { e.prevent_default(); (s.borrow_mut())(); } } },
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    span { class: "mat-bracket right" }
                                }
                            }
                        } else if is_multi {
                            {
                                let cols = t.answer_shape.cols.unwrap_or_else(|| if field_count == 4 { 2 } else if field_count == 9 { 3 } else { field_count.max(1) }).max(1);
                                rsx! {
                                    div { class: "answer-row blitz-answer-row ans-line",
                                        span { class: "ans-eq", "=" }
                                        div { class: "matrix-input is-compact ans-bracket-wrap",
                                            span { class: "mat-bracket left" }
                                            div { class: "mat-grid ans-grid", style: "grid-template-columns:repeat({cols},auto)",
                                                for (fi, lab) in labels.iter().enumerate() {
                                                    {
                                                        let val = vals.get(fi).cloned().unwrap_or_default();
                                                        let key_lab = field_key_label(fi);
                                                        let aria = format!("{lab} (field {key_lab})");
                                                        rsx! {
                                                            span { class: "ans-field-wrap",
                                                                span { class: "field-key", "{field_key_char(fi)}" }
                                                                input {
                                                                    class: "blitz-input ans-cell blitz-field-input",
                                                                    r#type: "text",
                                                                    disabled: fb_correct,
                                                                    inputmode: "decimal",
                                                                    autocomplete: "off",
                                                                    aria_label: "{aria}",
                                                                    ondragover: move |e| { e.prevent_default(); },
                                                                    ondrop: move |e| {
                                                                        e.prevent_default();
                                                                        if let Some(val) = drag_token() {
                                                                            let mut v = inputs.read().clone();
                                                                            if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                                            v[fi] = val;
                                                                            inputs.set(v);
                                                                        }
                                                                    },
                                                                    value: "{val}",
                                                                    oninput: move |e| {
                                                                        let mut v = inputs.read().clone();
                                                                        if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                                        v[fi] = e.value();
                                                                        inputs.set(v);
                                                                    },
                                                                    onkeydown: { let s = submit_rc.clone(); move |e: KeyboardEvent| { if e.key() == Key::Enter { e.prevent_default(); (s.borrow_mut())(); } } },
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            span { class: "mat-bracket right" }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "answer-row blitz-answer-row",
                                for (fi, lab) in labels.iter().enumerate() {
                                    {
                                        let val = vals.get(fi).cloned().unwrap_or_default();
                                        let key_lab = field_key_label(fi);
                                        let aria = format!("{lab} (field {key_lab})");
                                        rsx! {
                                            label { class: "blitz-field",
                                                span { class: "blitz-field-label", "{key_lab} · {lab}" }
                                                input {
                                                    class: "answer-input blitz-field-input",
                                                    r#type: "text",
                                                    disabled: fb_correct,
                                                    inputmode: "decimal",
                                                    autocomplete: "off",
                                                    aria_label: "{aria}",
                                                    ondragover: move |e| { e.prevent_default(); },
                                                    ondrop: move |e| {
                                                        e.prevent_default();
                                                        if let Some(val) = drag_token() {
                                                            let mut v = inputs.read().clone();
                                                            if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                            v[fi] = val;
                                                            inputs.set(v);
                                                        }
                                                    },
                                                    style: "width:100%;",
                                                    value: "{val}",
                                                    oninput: move |e| {
                                                        let mut v = inputs.read().clone();
                                                        if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                        v[fi] = e.value();
                                                        inputs.set(v);
                                                    },
                                                    onkeydown: { let s = submit_rc.clone(); move |e: KeyboardEvent| { if e.key() == Key::Enter { e.prevent_default(); (s.borrow_mut())(); } } },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if !tokens.is_empty() {
                            div { class: "ans-token-tray",
                                span { class: "ans-token-label", "Drag or tap a value tile (empty cells = 0)" }
                                div { class: "ans-tokens",
                                    for tok in tokens.iter() {
                                        {
                                            let tok_c = tok.clone();
                                            let tok_drag = tok.clone();
                                            let n_fields = field_count;
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "ans-token",
                                                    draggable: "true",
                                                    ondragstart: move |_| drag_token.set(Some(tok_drag.clone())),
                                                    ondragend: move |_| drag_token.set(None),
                                                    onclick: move |_| {
                                                        let mut cur = inputs.read().clone();
                                                        if cur.len() < n_fields { cur.resize(n_fields, String::new()); }
                                                        let idx = cur.iter().position(|s| s.trim().is_empty()).unwrap_or(0);
                                                        cur[idx] = tok_c.clone();
                                                        inputs.set(cur);
                                                    },
                                                    "{tok}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if !hint_text.is_empty() {
                            div { class: "blitz-hint-row",
                                button {
                                    r#type: "button",
                                    class: if hint_visible { "quiz-hint-btn is-active" } else { "quiz-hint-btn" },
                                    aria_expanded: "{hint_visible}",
                                    onclick: move |_| hint_open.set(!hint_open()),
                                    if hint_visible { "Hide hint" } else { "Need a hint?" }
                                    kbd { "H" }
                                }
                            }
                            if hint_visible {
                                div { class: "blitz-hint-box", dangerous_inner_html: "{crate::state::tex_inline_html(&hint_text)}" }
                            }
                        }
                        if !is_multi {
                            div { class: "answer-row-action",
                                button { class: "btn btn-primary check-btn", disabled: checking() || fb_correct, onclick: { let s = submit_btn.clone(); move |_| (s.borrow_mut())() }, "Check" }
                            }
                        } else {
                            div { class: "answer-row-action",
                                button { class: "btn btn-primary check-btn", disabled: checking() || fb_correct, onclick: { let s = submit_btn.clone(); move |_| (s.borrow_mut())() }, "Check all" }
                            }
                        }
                        div { class: "quiet-row",
                            span {}
                            span { class: "quiet-tip", if has_next { "Enter / Next to continue" } else { "Keys Q–P / 1–0 focus fields · empty = 0 · H hint" } }
                        }
                        if let Some(f) = fb.clone() {
                            if f.correct {
                                div { class: "feedback is-ok",
                                    div { class: "feedback-head", strong { "{f.title}" } span { class: "xp-tag", "{f.body}" } }
                                    div { class: "feedback-body", RichText { text: f.explanation.clone() } }
                                    div { class: "next-row",
                                        button { class: "btn btn-primary next-btn", onclick: {
                                            let next = f.next_task.clone();
                                            let fin = f.finished;
                                            move |_| {
                                                if fin {
                                                    if let Some(sid) = session_id.read().clone() { finish_blitz(ctx, mode.clone(), sid, summary, submitting); }
                                                } else if let Some(nt) = next.clone() {
                                                    let fl = field_labels(&nt);
                                                    inputs.set(vec![String::new(); fl.len()]);
                                                    feedback.set(None);
                                                    hint_open.set(false);
                                                    task.set(Some(nt));
                                                }
                                            }
                                        }, if f.finished { "See results →" } else { "Next task →" } }
                                    }
                                }
                            } else if f.show_solution {
                                div { class: "feedback is-hint is-solution",
                                    div { class: "feedback-head", strong { "Worked answer" } span { class: "attempt-tag", "Second miss" } }
                                    if !f.body.is_empty() { p { class: "feedback-reason", "{f.body}" } }
                                    div { class: "solution-box",
                                        if !f.expected.is_empty() { div { class: "answer-reveal", "Correct answer: " strong { "{f.expected:?}" } } }
                                        RichText { text: f.explanation.clone() }
                                    }
                                    p { class: "muted small", "Enter the correct answer above to complete the task." }
                                }
                            } else {
                                div { class: "feedback is-hint",
                                    div { class: "feedback-head", strong { "{f.title}" } span { class: "attempt-tag", "Hint" } }
                                    p { class: "feedback-reason", "{f.body}" }
                                }
                            }
                        }
                    }
                }
                aside { class: "blitz-side",
                    section { class: "side-card playbook-card",
                        div { class: "side-head", span { class: "eyebrow", "PLAYBOOK" } span { class: "muted small", "{pi + 1} / {pages.len().max(1)}" } }
                        div { class: "playbook-tabs",
                            for (i, p) in pages.iter().enumerate() {
                                button { class: if i == pi { "cat-tab is-active" } else { "cat-tab" }, onclick: move |_| pb_idx.set(i), "{p.label}" }
                            }
                        }
                        if let Some(p) = page {
                            div { class: "pb-content",
                                for line in p.lines.iter() {
                                    div { class: "pb-line", "{line}" }
                                }
                            }
                        }
                    }
                    section { class: "side-card",
                        div { class: "eyebrow", "ADAPTIVE TIER" }
                        div { class: "tier-row", for l in 1..=3u8 { span { class: if l <= st.level { "tier-dot is-on" } else { "tier-dot" }, "{l}" } } }
                        p { class: "muted small", "{tier_hint}" }
                    }
                    section { class: "side-card",
                        div { class: "eyebrow", "KEYS" }
                        div { class: "muted small", "Enter checks · Q/W/E/R… or 1/2/3… focus fields · H hint · empty cells = 0" }
                    }
                }
            }
        }
    }
}
