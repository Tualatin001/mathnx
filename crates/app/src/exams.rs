//! Exam Hall — 7 YAML papers / 56 questions via the Rust YAML API:
//! list → timed paper → instant check (YAML POST) → submit → diagnostic report.

use crate::api;
use crate::persist;
use crate::state::AppCtx;
use crate::ui::RichText;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
struct ExamSummary {
    id: String,
    title: String,
    subtitle: String,
    description: String,
    source: String,
    duration_minutes: u32,
    difficulty: String,
    accent: Option<String>,
    topics: Vec<String>,
    question_count: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct ExamsList {
    exams: Vec<ExamSummary>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
struct FormulaSection {
    title: String,
    lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct PublicQuestion {
    id: String,
    topic: String,
    skill: String,
    difficulty: String,
    #[serde(rename = "type")]
    qtype: String,
    prompt: String,
    figure: Option<String>,
    hints: Vec<String>,
    options: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
#[serde(default)]
struct PublicExam {
    id: String,
    title: String,
    subtitle: String,
    description: String,
    source: String,
    duration_minutes: u32,
    difficulty: String,
    accent: Option<String>,
    topics: Vec<String>,
    question_count: usize,
    formula_sheet: Vec<FormulaSection>,
    questions: Vec<PublicQuestion>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct CheckResponse {
    question_id: String,
    correct: bool,
    expected_display: String,
    expected_choice_index: Option<usize>,
    your_display: String,
    solution: String,
    suggestion: String,
    skill: String,
    topic: String,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(default)]
struct CheckRequest {
    question_id: String,
    answer: String,
}

#[derive(Clone, Debug, Serialize, Default)]
#[serde(default)]
struct SubmitRequest {
    answers: BTreeMap<String, String>,
    elapsed_secs: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct TopicStat {
    topic: String,
    correct: u32,
    total: u32,
    pct: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct Suggestion {
    title: String,
    body: String,
    action_kind: String,
    action_target: String,
    action_label: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct ReportQuestion {
    id: String,
    topic: String,
    skill: String,
    difficulty: String,
    prompt: String,
    your_answer: String,
    correct: bool,
    answered: bool,
    expected_display: String,
    expected_choice_index: Option<usize>,
    options: Option<Vec<String>>,
    solution: String,
    suggestion: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Default)]
#[serde(default)]
pub(crate) struct ExamReport {
    exam_id: String,
    title: String,
    subtitle: String,
    total: usize,
    correct_count: u32,
    answered_count: u32,
    skipped_count: u32,
    score_pct: f64,
    elapsed_secs: u64,
    duration_secs: u64,
    rank: String,
    rank_tier: String,
    by_topic: Vec<TopicStat>,
    suggestions: Vec<Suggestion>,
    questions: Vec<ReportQuestion>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct AnswerState {
    raw: String,
    checked: bool,
    correct: Option<bool>,
    feedback: Option<CheckResponse>,
    hint_open: bool,
}

#[component]
pub fn ExamsHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let mut exams = use_signal(Vec::<ExamSummary>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| Option::<String>::None);
    use_future(move || async move {
        match api::api_get_yaml("/api/exams").await {
            Ok(raw) => match serde_yaml_ng::from_str::<ExamsList>(&raw) {
                Ok(list) => {
                    exams.set(list.exams);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(format!("Invalid exams YAML: {e}")));
                    loading.set(false);
                }
            },
            Err(e) => {
                error.set(Some(e));
                loading.set(false);
            }
        }
    });
    let list = exams();
    let total_q: usize = list.iter().map(|e| e.question_count).sum();
    let attempts = save.exams.attempts.len();
    let avg_best = if save.exams.bests.is_empty() {
        None
    } else {
        Some(save.exams.bests.values().map(|b| b.pct).sum::<f64>() / save.exams.bests.len() as f64)
    };
    let best_text = if let Some(v) = avg_best {
        format!("{v:.0}%")
    } else {
        "—".into()
    };
    rsx! {
        div { class: "page exams-page",
            header { class: "quiet-head",
                div {
                    div { class: "eyebrow", span { class: "dot pink" } "EXAM HALL · YAML API" }
                    h1 { "Sit a real " em { "mock exam." } }
                    p { "Timed papers with instant checking, worked solutions and targeted next moves. Grading runs in Rust; requests and reports are YAML." }
                }
                div { class: "quiet-head-side",
                    div { class: "mini-stat", strong { "{list.len()}" } span { "papers" } }
                    div { class: "mini-stat", strong { "{total_q}" } span { "questions" } }
                    div { class: "mini-stat", strong { "{best_text}" } span { "{attempts} attempts" } }
                }
            }
            if loading() {
                div { class: "empty-panel", "Loading exam bank from YAML API…" }
            } else if let Some(err) = error() {
                div { class: "empty-panel",
                    div { class: "inline-error", "{err}" }
                    p { class: "muted", "Start the Rust server: cargo run -p mathnx-native --bin mathnx-server (YAML API + static host)." }
                }
            } else {
                div { class: "exam-steps",
                    div { class: "step-card", span { class: "step-ico", "◷" } div { strong { "1 · Attempt under the clock" } p { "The countdown auto-submits at zero; finish early any time." } } }
                    div { class: "step-card", span { class: "step-ico is-green", "✓" } div { strong { "2 · Check with worked solutions" } p { "Check any answer for a full solution and skill suggestion." } } }
                    div { class: "step-card", span { class: "step-ico is-amber", "◎" } div { strong { "3 · Get your next moves" } p { "The report breaks down topics, review and targeted drills." } } }
                }
                div { class: "exam-grid",
                    for exam in list.iter() {
                        {
                            let best = save.exams.bests.get(&exam.id).cloned();
                            let accent = exam.accent.clone().unwrap_or_else(|| "#3B63F6".into());
                            let href = format!("#/exams/{}?run={}", exam.id, crate::state::fresh_seed());
                            rsx! {
                                article { class: "exam-card", style: "--ec:{accent};",
                                    div { class: "exam-card-top",
                                        span { class: "level-chip", "{exam.difficulty.to_uppercase()}" }
                                        span { class: "meta-chip", "◷ {exam.duration_minutes} min" }
                                        span { class: "meta-chip", "◫ {exam.question_count} questions" }
                                        if let Some(b) = &best { span { class: "best-chip", "★ Best {b.pct:.0}% · {b.correct}/{b.total}" } }
                                        else { span { class: "best-chip", "Not attempted" } }
                                    }
                                    h2 { "{exam.title}" }
                                    div { class: "exam-sub", "{exam.subtitle}" }
                                    p { class: "exam-desc", "{exam.description}" }
                                    div { class: "topic-chips",
                                        for t in exam.topics.iter() { span { "{t}" } }
                                    }
                                    div { class: "exam-card-foot",
                                        span { class: "exam-source", "▤ {exam.source}" }
                                        a { class: "btn btn-primary btn-sm", href: "{href}", if best.is_some() { "Retake paper →" } else { "Start paper →" } }
                                    }
                                }
                            }
                        }
                    }
                }
                footer { class: "source-note", "Endpoint: GET /api/exams · GET /api/exams/:id · data/exams.yaml" }
            }
        }
    }
}

fn submit_exam(
    ctx: AppCtx,
    id: String,
    exam: PublicExam,
    answers: Signal<BTreeMap<String, AnswerState>>,
    mut report: Signal<Option<ExamReport>>,
    mut submitting: Signal<bool>,
    started_at: f64,
) {
    if submitting() || report.read().is_some() {
        return;
    }
    submitting.set(true);
    let map: BTreeMap<String, String> = answers
        .read()
        .iter()
        .filter(|(_, a)| !a.raw.trim().is_empty())
        .map(|(k, a)| (k.clone(), a.raw.trim().to_string()))
        .collect();
    let req = SubmitRequest {
        answers: map,
        elapsed_secs: Some(((api::now_ms() - started_at) / 1000.0).max(0.0) as u64),
    };
    let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
    let id_c = id.clone();
    let _ = exam;
    spawn(async move {
        match api::api_post_yaml(&format!("/api/exams/{id_c}/submit"), &yaml).await {
            Ok(raw) => match serde_yaml_ng::from_str::<ExamReport>(&raw) {
                Ok(rep) => {
                    let day = ctx.day.read().clone();
                    let exam_id = rep.exam_id.clone();
                    let title = rep.title.clone();
                    let correct = rep.correct_count;
                    let total = rep.total as u32;
                    let pct = rep.score_pct;
                    let elapsed = rep.elapsed_secs;
                    let perfect = rep.total > 0 && rep.correct_count as usize == rep.total;
                    let xp = rep.correct_count * 10 + if perfect { 20 } else { 0 };
                    ctx.commit(|s| {
                        s.record_answer(&format!("exam:{exam_id}"), correct > 0, xp, &day);
                        s.save_exam(&exam_id, &title, correct, total, pct, elapsed, &day);
                        s.record_session();
                    });
                    report.set(Some(rep));
                    submitting.set(false);
                }
                Err(e) => {
                    ctx.notify(format!("Invalid report YAML: {e}"));
                    submitting.set(false);
                }
            },
            Err(e) => {
                ctx.notify(format!("Submit failed: {e}"));
                submitting.set(false);
            }
        }
    });
}

fn action_hash(kind: &str, target: &str) -> String {
    match kind {
        "marathon" => format!("#/marathons/run/{target}?duration=300"),
        "track" => format!("#/practice/{target}"),
        "lab" => format!("#/labs/{target}"),
        "unit" => format!("#/calculus/{target}"),
        "recipe" => format!("#/studio/{target}"),
        "quiz" => "#/practice/quiz".to_string(),
        _ => "#/practice".into(),
    }
}

#[component]
pub fn ExamPlayerView(id: String, #[props(default)] run: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let session_key = persist::exam_session_key(&id, &run);
    let restored = use_hook(|| persist::load_exam_snapshot(&session_key));
    let restored_idx = restored.as_ref().map(|s| s.idx).unwrap_or(0);
    let restored_answers = restored
        .as_ref()
        .map(|s| s.answers.clone())
        .unwrap_or_default();
    let restored_remaining = restored.as_ref().and_then(|s| s.remaining_secs);
    let restored_report = restored.as_ref().and_then(|s| s.report.clone());
    let restored_started = restored
        .as_ref()
        .map(|s| s.started_at_ms)
        .filter(|v| *v > 0.0);
    let mut exam = use_signal(|| Option::<PublicExam>::None);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| Option::<String>::None);
    let mut idx = use_signal(move || restored_idx);
    let mut answers = use_signal(move || restored_answers);
    let mut remaining = use_signal(move || restored_remaining);
    let report = use_signal(move || restored_report);
    let submitting = use_signal(|| false);
    let mut checking = use_signal(|| false);
    let mut show_confirm = use_signal(|| false);
    let started_at = use_hook(move || restored_started.unwrap_or_else(api::now_ms));

    // H toggles the hint for the current exam question even while typing.
    let key_guard = use_hook(move || {
        std::rc::Rc::new(api::listen_keydown(move |ev: web_sys::KeyboardEvent| {
            if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                return;
            }
            if !ev.key().eq_ignore_ascii_case("h") {
                return;
            }
            let Some(ex) = exam.read().clone() else {
                return;
            };
            let i = idx();
            let Some(q) = ex.questions.get(i) else {
                return;
            };
            if q.hints.is_empty() {
                return;
            }
            let qid = q.id.clone();
            let mut map = answers.write();
            let entry = map.entry(qid).or_default();
            if entry.checked {
                return;
            }
            ev.prevent_default();
            entry.hint_open = !entry.hint_open;
        }))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let id_load = id.clone();
    use_future(move || {
        let id_load = id_load.clone();
        async move {
            match api::api_get_yaml(&format!("/api/exams/{id_load}")).await {
                Ok(raw) => match serde_yaml_ng::from_str::<PublicExam>(&raw) {
                    Ok(ex) => {
                        if remaining.read().is_none() {
                            remaining.set(Some((ex.duration_minutes * 60) as f64));
                        }
                        if idx() >= ex.questions.len() {
                            idx.set(0);
                        }
                        exam.set(Some(ex));
                        loading.set(false);
                    }
                    Err(e) => {
                        error.set(Some(format!("Invalid exam YAML: {e}")));
                        loading.set(false);
                    }
                },
                Err(e) => {
                    error.set(Some(e));
                    loading.set(false);
                }
            }
        }
    });

    // Persist in-progress paper state across reloads. Fingerprint avoids
    // rewriting on every 250 ms tick; answer/idx changes and 1 s timer buckets
    // still flush immediately.
    let persist_key = session_key.clone();
    let persist_exam_id = id.clone();
    let last_persisted = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<String>)));
    use_effect(move || {
        let ready = !loading();
        let report_val = report.read().clone();
        let idx_val = idx();
        let answers_val = answers.read().clone();
        let rem_val = remaining();
        if !ready {
            return;
        }
        if report_val.is_some() {
            persist::clear_exam_snapshot(&persist_key);
            return;
        }
        let bucket = rem_val.map(|v| v.ceil() as i64);
        let fp = format!("{}|{:?}|{:?}", idx_val, bucket, answers_val);
        if last_persisted.borrow().as_deref() == Some(fp.as_str()) {
            return;
        }
        *last_persisted.borrow_mut() = Some(fp);
        persist::save_exam_snapshot(&persist::ExamSessionSnapshot {
            schema: persist::SESSION_SCHEMA.into(),
            version: persist::SESSION_VERSION,
            key: persist_key.clone(),
            exam_id: persist_exam_id.clone(),
            idx: idx_val,
            answers: answers_val,
            remaining_secs: rem_val,
            started_at_ms: started_at,
            report: None,
        });
    });

    // Countdown
    let id_timer = id.clone();
    use_future(move || {
        let id_timer = id_timer.clone();
        async move {
            loop {
                TimeoutFuture::new(250).await;
                if report.read().is_some() {
                    break;
                }
                let mut fire = false;
                let cur = *remaining.read();
                if let Some(v) = cur {
                    let nv = (v - 0.25).max(0.0);
                    remaining.set(Some(nv));
                    if nv <= 0.0 {
                        fire = true;
                    }
                }
                if fire {
                    if let Some(ex) = exam.read().clone() {
                        ctx.notify("Time is up — submitting your YAML paper");
                        submit_exam(
                            ctx,
                            id_timer.clone(),
                            ex,
                            answers,
                            report,
                            submitting,
                            started_at,
                        );
                    }
                    break;
                }
            }
        }
    });

    let id_check = id.clone();
    let do_check = move |qid: String, raw: String| {
        if checking() {
            return;
        }
        checking.set(true);
        let req = CheckRequest {
            question_id: qid.clone(),
            answer: raw.clone(),
        };
        let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
        let id_c = id_check.clone();
        spawn(async move {
            match api::api_post_yaml(&format!("/api/exams/{id_c}/check"), &yaml).await {
                Ok(resp) => match serde_yaml_ng::from_str::<CheckResponse>(&resp) {
                    Ok(fb) => {
                        let mut map = answers.write();
                        let entry = map.entry(qid.clone()).or_default();
                        entry.raw = raw;
                        entry.checked = true;
                        entry.correct = Some(fb.correct);
                        entry.feedback = Some(fb);
                        checking.set(false);
                    }
                    Err(e) => {
                        ctx.notify(format!("Invalid check YAML: {e}"));
                        checking.set(false);
                    }
                },
                Err(e) => {
                    ctx.notify(format!("Check failed: {e}"));
                    checking.set(false);
                }
            }
        });
    };
    let do_check_rc = std::rc::Rc::new(std::cell::RefCell::new(do_check));

    if loading() {
        return rsx! { div { class: "page", div { class: "empty-panel", "Printing your YAML paper…" } } };
    }
    if let Some(err) = error() {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel",
                    h2 { "Could not load paper" }
                    div { class: "inline-error", "{err}" }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/exams"), "← Exam Hall" }
                }
            }
        };
    }
    let Some(ex) = exam.read().clone() else {
        return rsx! { div { class: "page", div { class: "empty-panel", "No paper loaded." } } };
    };

    if let Some(rep) = report.read().clone() {
        let perfect = rep.total > 0 && rep.correct_count as usize == rep.total;
        let report_accent = ex.accent.clone().unwrap_or_else(|| "#3B63F6".into());
        let report_style = format!("--accent:{report_accent};");
        let score_pill = format!(
            "Score {:.1}% · rank {} ({})",
            rep.score_pct, rep.rank, rep.rank_tier
        );
        let score_line = if rep.score_pct >= 70.0 {
            "is-pass"
        } else {
            "is-fail"
        };
        let suggestions = rep.suggestions.clone();
        let questions = rep.questions.clone();
        let by_topic = rep.by_topic.clone();
        return rsx! {
            div { class: "runner-view exam-report-view", style: "{report_style}",
                header { class: "runner-top",
                    button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/exams"), "← Exam Hall" }
                    div { class: "runner-title", "{rep.title}" }
                }
                main { class: "runner-summary",
                    div { class: "summary-card",
                        div { class: "eyebrow", "EXAM REPORT · YAML SUBMISSION" }
                        h1 { if rep.score_pct >= 90.0 { "Excellent paper." } else if rep.score_pct >= 70.0 { "Passed — strong work." } else if rep.score_pct >= 50.0 { "Solid attempt — review the gaps." } else { "Diagnostic report ready." } }
                        div { class: "pass-pill {score_line}", "{score_pill}" }
                        div { class: "summary-stats",
                            div { strong { "{rep.correct_count}/{rep.total}" } span { "correct" } }
                            div { strong { "{rep.answered_count}" } span { "answered" } }
                            div { strong { "{rep.skipped_count}" } span { "blank" } }
                            div { strong { "{rep.elapsed_secs}s" } span { "time" } }
                        }
                        if perfect { div { class: "cert-pill", "★ Perfect paper · +20 bonus XP" } }
                        div { class: "summary-actions",
                            button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/exams"), "Back to Exam Hall" }
                            button { class: "btn btn-ghost", onclick: move |_| ctx.navigate(&format!("#/exams/{}?run={}", rep.exam_id, crate::state::fresh_seed())), "Retake this paper" }
                        }
                    }
                    if !by_topic.is_empty() {
                        section { class: "review-block",
                            div { class: "eyebrow", "TOPIC BREAKDOWN" }
                            for t in by_topic.iter() {
                                {
                                    let w = format!("width:{:.0}%;", t.pct);
                                    rsx! {
                                        div { class: "topic-row",
                                            span { class: "topic-name", "{t.topic}" }
                                            div { class: "bar", i { style: "{w}" } }
                                            span { class: "topic-count", "{t.correct}/{t.total}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !suggestions.is_empty() {
                        section { class: "review-block",
                            div { class: "eyebrow", "NEXT MOVES" }
                            for s in suggestions.iter() {
                                {
                                    let href = action_hash(&s.action_kind, &s.action_target);
                                    let label = s.action_label.clone();
                                    let title = s.title.clone();
                                    let body = s.body.clone();
                                    rsx! {
                                        div { class: "suggestion-card",
                                            div { strong { "{title}" } p { "{body}" } }
                                            button { class: "btn btn-dark btn-sm", onclick: move |_| ctx.navigate(&href), "{label} →" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    section { class: "review-block",
                        div { class: "eyebrow", "FULL REVIEW · {questions.len()} QUESTIONS" }
                        for q in questions.iter() {
                            {
                                let your_ans = if q.your_answer.is_empty() { "(blank)".to_string() } else { q.your_answer.clone() };
                                let status_cls = if q.correct { "status-chip is-done" } else if q.answered { "status-chip is-wrong" } else { "status-chip" };
                                let status_txt = if q.correct { "✓ Correct" } else if q.answered { "✕ Review" } else { "— Blank" };
                                rsx! {
                                    article { class: "review-item",
                                        div { class: "review-head",
                                            span { class: "{status_cls}", "{status_txt}" }
                                            span { class: "skill-tag", "{q.topic} · {q.skill}" }
                                        }
                                        RichText { text: q.prompt.clone() }
                                        div { class: "review-answer", "Your answer: " strong { "{your_ans}" } " · Correct: " strong { "{q.expected_display}" } }
                                        if !q.correct {
                                            div { class: "review-diag", RichText { text: q.suggestion.clone() } }
                                        }
                                        details { class: "review-details", open: !q.correct,
                                            summary { "Worked solution" }
                                            RichText { text: q.solution.clone() }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        };
    }

    let total = ex.questions.len();
    let i = idx().min(total.saturating_sub(1));
    let q = ex.questions[i].clone();
    let qid = q.id.clone();
    let state = answers.read().get(&qid).cloned().unwrap_or_default();
    let accent = ex.accent.clone().unwrap_or_else(|| "#3B63F6".into());
    let secs = remaining()
        .unwrap_or((ex.duration_minutes * 60) as f64)
        .max(0.0) as u32;
    let clock = format!("{:02}:{:02}", secs / 60, secs % 60);
    let timer_low = secs <= 60;
    let checked = state.checked;
    let is_choice = q.qtype == "choice";
    let options = q.options.clone().unwrap_or_default();
    let fb = state.feedback.clone();
    let raw_val = state.raw.clone();
    let hint_open = state.hint_open;
    let hints = q.hints.clone();
    let answered_count = answers
        .read()
        .values()
        .filter(|a| !a.raw.trim().is_empty())
        .count();

    let mut go_prev = move || {
        if idx() > 0 {
            idx.set(idx() - 1);
        }
    };

    rsx! {
        div { class: "runner-view exam-player-view", style: "--accent:{accent};",
            header { class: "runner-top exam-top",
                button { class: "btn-quiet", onclick: move |_| { if answered_count == 0 { ctx.navigate("#/exams"); } else { show_confirm.set(true); } }, "← Exam Hall" }
                div { class: "runner-title", "{ex.title}" }
                if timer_low { span { class: "runner-timer is-low", "◷ {clock}" } }
                else { span { class: "runner-timer", "◷ {clock}" } }
                button { class: "btn btn-dark btn-sm", disabled: submitting(), onclick: move |_| show_confirm.set(true), if submitting() { "Submitting…" } else { "Finish exam" } }
            }
            div { class: "exam-layout",
                aside { class: "exam-side",
                    section { class: "side-card",
                        div { class: "eyebrow", "QUESTION MAP · {answered_count}/{total} answered" }
                        div { class: "exam-map",
                            for (qi, qq) in ex.questions.iter().enumerate() {
                                {
                                    let st = answers.read().get(&qq.id).cloned().unwrap_or_default();
                                    let cls = if qi == i { "map-btn is-current" }
                                        else if st.checked && st.correct == Some(true) { "map-btn is-ok" }
                                        else if st.checked { "map-btn is-bad" }
                                        else if !st.raw.trim().is_empty() { "map-btn is-touched" }
                                        else { "map-btn" };
                                    rsx! {
                                        button { class: "{cls}", onclick: move |_| idx.set(qi), "{qi + 1}" }
                                    }
                                }
                            }
                        }
                        div { class: "map-legend", span { "■ current" } span { "■ correct" } span { "■ review" } span { "■ in progress" } }
                    }
                    if !ex.formula_sheet.is_empty() {
                        section { class: "side-card",
                            div { class: "eyebrow", "FORMULA SHEET" }
                            for (fi, sec) in ex.formula_sheet.iter().enumerate() {
                                details { class: "formula-sec", open: fi == 0,
                                    summary { "{sec.title}" }
                                    for line in sec.lines.iter() { div { class: "formula-line", dangerous_inner_html: "{crate::state::tex_inline_html(line)}" } }
                                }
                            }
                        }
                    }
                    section { class: "side-card",
                        div { class: "eyebrow", "PAPER DETAILS" }
                        p { class: "muted small", "▤ {ex.source}" }
                        p { class: "muted small", "Check answers as you go to unlock worked solutions. Unchecked typed answers are still graded; blanks score 0." }
                    }
                }
                main { class: "exam-main",
                    article { class: "task-card exam-question",
                        div { class: "card-kicker",
                            span { class: "topic-chip", "QUESTION {i + 1} / {total}" }
                            span { class: "picked-chip", "{q.topic} · {q.skill}" }
                            span { class: "muted small", "{q.difficulty.to_uppercase()}" }
                        }
                        div { class: "task-prompt is-long", RichText { text: q.prompt.clone() } }
                        if let Some(_fig) = &q.figure { div { class: "muted small", "(figure referenced in prompt)" } }
                        if is_choice {
                            div { class: "choices",
                                for (oi, opt) in options.iter().enumerate() {
                                    {
                                        let letter = char::from(b'A' + oi as u8).to_string();
                                        let chosen = state.raw == letter || state.raw == oi.to_string() || state.raw == *opt;
                                        let correct_idx = fb.as_ref().and_then(|f| f.expected_choice_index);
                                        let cls = if checked && correct_idx == Some(oi) { "choice is-correct" }
                                            else if checked && chosen && !state.correct.unwrap_or(false) { "choice is-wrong" }
                                            else if chosen { "choice is-selected" }
                                            else { "choice" };
                                        let qid_c = qid.clone();
                                        let letter_c = letter.clone();
                                        let dc = do_check_rc.clone();
                                        rsx! {
                                            button {
                                                class: "{cls}", disabled: checked || checking(),
                                                onclick: move |_| {
                                                    answers.write().entry(qid_c.clone()).or_default().raw = letter_c.clone();
                                                    (dc.borrow_mut())(qid_c.clone(), letter_c.clone());
                                                },
                                                span { class: "choice-key", "{letter}" }
                                                span { class: "choice-text", dangerous_inner_html: "{crate::state::tex_inline_html(opt)}" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "answer-row",
                                input {
                                    class: "answer-input",
                                    r#type: "text",
                                    inputmode: "decimal",
                                    placeholder: "Your answer",
                                    disabled: checked,
                                    value: "{raw_val}",
                                    oninput: { let qid_in = qid.clone(); move |e: FormEvent| { answers.write().entry(qid_in.clone()).or_default().raw = e.value(); } },
                                    onkeydown: {
                                        let qid_k = qid.clone();
                                        let dc = do_check_rc.clone();
                                        move |e: KeyboardEvent| {
                                            if e.key() == Key::Enter && !checked {
                                                e.prevent_default();
                                                let raw_now = answers.read().get(&qid_k).map(|a| a.raw.clone()).unwrap_or_default();
                                                (dc.borrow_mut())(qid_k.clone(), raw_now);
                                            }
                                        }
                                    },
                                }
                                if !checked {
                                    {
                                        let qid_b = qid.clone();
                                        let dc = do_check_rc.clone();
                                        rsx! {
                                            button { class: "btn btn-primary check-btn", disabled: checking(), onclick: move |_| {
                                                let raw_now = answers.read().get(&qid_b).map(|a| a.raw.clone()).unwrap_or_default();
                                                (dc.borrow_mut())(qid_b.clone(), raw_now);
                                            }, "Check" }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "quiet-row",
                            if !hints.is_empty() && !checked {
                                button { class: "hint-link", onclick: { let qid_h = qid.clone(); move |_| { let mut map = answers.write(); let e = map.entry(qid_h.clone()).or_default(); e.hint_open = !e.hint_open; } },
                                    if hint_open { "Hide hint" } else { "Need a hint?" }
                                }
                            } else { span {} }
                            span { class: "quiet-tip", if checked { "Checked" } else if !hints.is_empty() { "Enter to check · H hint" } else { "Enter to check" } }
                        }
                        if hint_open && !checked {
                            div { class: "hint-list",
                                for h in hints.iter() { div { class: "hint-line", dangerous_inner_html: "{crate::state::tex_inline_html(h)}" } }
                            }
                        }
                        if let Some(f) = fb {
                            if state.correct == Some(true) {
                                div { class: "feedback is-ok",
                                    div { class: "feedback-head", strong { "Correct — nicely done" } span { class: "muted small", "Answer: {f.expected_display}" } }
                                    div { class: "feedback-body",
                                        RichText { text: f.solution.clone() }
                                        div { class: "concept-line", dangerous_inner_html: "{crate::state::tex_inline_html(&f.suggestion)}", span { class: "mini-tag", "SUGGESTION" } }
                                    }
                                }
                            } else {
                                div { class: "feedback is-hint is-solution",
                                    div { class: "feedback-head", strong { "Not quite — here is the full picture" } span { class: "attempt-tag", "Your answer: {f.your_display}" } }
                                    div { class: "solution-box",
                                        div { class: "answer-reveal", "Correct answer: " strong { "{f.expected_display}" } }
                                        RichText { text: f.solution.clone() }
                                    }
                                    div { class: "diagnosis", span { class: "next-step", dangerous_inner_html: "{crate::state::tex_inline_html(&f.suggestion)}", span { "Suggestion" } } }
                                }
                            }
                        }
                        div { class: "exam-actions",
                            button { class: "btn btn-ghost btn-sm", disabled: i == 0, onclick: move |_| go_prev(), "← Previous" }
                            div { class: "exam-actions-mid",
                                button {
                                    class: "btn btn-ghost btn-sm",
                                    onclick: {
                                        let qid_h = qid.clone();
                                        move |_| {
                                            let mut map = answers.write();
                                            let e = map.entry(qid_h.clone()).or_default();
                                            e.hint_open = !e.hint_open;
                                        }
                                    },
                                    "Hint"
                                }
                                button { class: "btn btn-ghost btn-sm", onclick: {
                                    let total_c = total;
                                    move |_| { if idx() + 1 < total_c && total_c > 0 { idx.set(idx() + 1); } }
                                }, "Skip →" }
                            }
                            if i + 1 >= total {
                                button { class: "btn btn-primary", onclick: move |_| show_confirm.set(true), "Finish paper →" }
                            } else {
                                button { class: "btn btn-primary", onclick: {
                                    let total_c = total;
                                    move |_| { if idx() + 1 < total_c && total_c > 0 { idx.set(idx() + 1); } }
                                }, "Next →" }
                            }
                        }
                    }
                }
            }
            if show_confirm() {
                div { class: "modal-overlay",
                    div { class: "modal-card confirm-modal",
                        div { class: "eyebrow", "SUBMIT PAPER" }
                        h2 { "Finish and grade this paper?" }
                        p { class: "muted", "You have answered {answered_count} of {total} questions. Unchecked typed answers are still graded; blanks score 0. Time left: {clock}." }
                        div { class: "modal-actions",
                            button { class: "btn btn-ghost", onclick: move |_| show_confirm.set(false), "Keep working" }
                            button { class: "btn btn-primary", disabled: submitting(), onclick: {
                                let ex_sub = ex.clone();
                                move |_| {
                                    show_confirm.set(false);
                                    submit_exam(ctx, id.clone(), ex_sub.clone(), answers, report, submitting, started_at);
                                }
                            }, "Submit paper" }
                        }
                    }
                }
            }
        }
    }
}
