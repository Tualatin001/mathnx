//! Shared UI primitives: TeX-rich text, task runner (calm focus flow),
//! feedback blocks and summary/review.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::model::Task;
use mathnx_content::quiz::{grade_choice, grade_numeric};
use mathnx_content::tex_html::{render_inline, render_rich};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::rc::Rc;

#[component]
pub fn Tex(#[props(default)] text: String, #[props(default)] inline: bool) -> Element {
    let out = if inline {
        render_inline(&text)
    } else {
        render_rich(&text)
    };
    if inline {
        rsx! { span { class: "tex-inline", dangerous_inner_html: "{out}" } }
    } else {
        rsx! { div { class: "rich", dangerous_inner_html: "{out}" } }
    }
}

/// Rich typesetter: paragraphs, inline/display math,
/// bold/code and real matrix grids, all as shared `.tex-*` DOM.
#[component]
pub fn RichText(#[props(default)] text: String, #[props(default)] inline: bool) -> Element {
    let out = if inline {
        render_inline(&text)
    } else {
        render_rich(&text)
    };
    if inline {
        rsx! { span { class: "tex-inline", dangerous_inner_html: "{out}" } }
    } else {
        rsx! { div { class: "rich", dangerous_inner_html: "{out}" } }
    }
}

#[component]
pub fn InlineHtml(#[props(default)] text: String) -> Element {
    let out = render_inline(&text);
    rsx! { span { dangerous_inner_html: "{out}" } }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DiagnosisLite {
    pub title: String,
    pub reason: String,
    pub hint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TaskResultLite {
    pub task_index: usize,
    pub first_try: bool,
    pub attempts: u32,
    pub xp: u32,
    pub revealed: bool,
    pub raw: String,
    pub diagnosis: Option<String>,
}

/// Serializable snapshot of a TaskRunner in progress, used by the YAML/local
/// session store to restore a session after a browser reload.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RunnerProgress {
    pub idx: usize,
    pub phase: Phase,
    pub raw: String,
    pub attempts: u32,
    pub hints_shown: usize,
    pub diagnosis: Option<DiagnosisLite>,
    pub revealed: bool,
    pub failed_choices: Vec<usize>,
    pub results: Vec<TaskResultLite>,
    pub finished: bool,
    pub last_xp: u32,
    pub started_at_ms: f64,
    pub remaining_secs: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct SessionResult {
    pub total: usize,
    pub first_try: usize,
    pub xp: u32,
    pub attempts: u32,
    pub timed_out: bool,
    pub seconds: u32,
    pub results: Vec<TaskResultLite>,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct AnswerEvent {
    pub task_index: usize,
    pub task: Task,
    pub correct: bool,
    pub xp: u32,
    pub first_try: bool,
    pub attempts: u32,
    pub revealed: bool,
    pub subtopic: String,
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    #[default]
    Answering,
    Hint,
    Success,
}

fn build_summary(
    task_count: usize,
    results: &[TaskResultLite],
    timed_out: bool,
    started_at: f64,
) -> SessionResult {
    let first_try = results.iter().filter(|r| r.first_try).count();
    let xp = results.iter().map(|r| r.xp).sum();
    let attempts = results.iter().map(|r| r.attempts).sum();
    let secs = ((crate::api::now_ms() - started_at) / 1000.0)
        .max(1.0)
        .round() as u32;
    SessionResult {
        total: task_count.max(results.len()),
        first_try,
        xp,
        attempts,
        timed_out,
        seconds: secs,
        results: results.to_vec(),
    }
}

#[component]
pub fn TaskRunner(
    tasks: Vec<Task>,
    mode: String,
    title: String,
    #[props(default)] accent: String,
    #[props(default)] back_label: String,
    #[props(default)] timer_seconds: Option<u32>,
    #[props(default)] pass_mark: Option<u32>,
    #[props(default)] inline: bool,
    #[props(default)] retry_label: Option<String>,
    #[props(default)] summary_note: Option<String>,
    #[props(default)] initial: Option<RunnerProgress>,
    #[props(default)] on_progress: EventHandler<RunnerProgress>,
    on_back: EventHandler<()>,
    on_retry: EventHandler<()>,
    on_answer: EventHandler<AnswerEvent>,
    on_finish: EventHandler<SessionResult>,
) -> Element {
    let task_count = tasks.len();
    let accent_c = if accent.is_empty() {
        "#2F5D50".to_string()
    } else {
        accent.clone()
    };
    let init_idx = initial
        .as_ref()
        .map(|p| p.idx)
        .unwrap_or(0)
        .min(task_count.saturating_sub(1));
    let init_phase = initial
        .as_ref()
        .map(|p| p.phase)
        .unwrap_or(Phase::Answering);
    let init_raw = initial.as_ref().map(|p| p.raw.clone()).unwrap_or_default();
    let init_attempts = initial.as_ref().map(|p| p.attempts).unwrap_or(0);
    let init_hints = initial.as_ref().map(|p| p.hints_shown).unwrap_or(0);
    let init_diag = initial.as_ref().and_then(|p| p.diagnosis.clone());
    let init_revealed = initial.as_ref().map(|p| p.revealed).unwrap_or(false);
    let init_failed = initial
        .as_ref()
        .map(|p| p.failed_choices.clone())
        .unwrap_or_default();
    let init_results = initial
        .as_ref()
        .map(|p| p.results.clone())
        .unwrap_or_default();
    let init_last_xp = initial.as_ref().map(|p| p.last_xp).unwrap_or(0);
    let init_remaining = initial
        .as_ref()
        .and_then(|p| p.remaining_secs)
        .or_else(|| timer_seconds.map(|v| v as f64));
    let init_started = initial
        .as_ref()
        .map(|p| p.started_at_ms)
        .filter(|v| *v > 0.0)
        .unwrap_or_else(crate::api::now_ms);
    let mut idx = use_signal(move || init_idx);
    let mut phase = use_signal(move || init_phase);
    let mut raw = use_signal(move || init_raw);
    let mut attempts = use_signal(move || init_attempts);
    let mut hints_shown = use_signal(move || init_hints);
    let mut diagnosis = use_signal(move || init_diag);
    let mut revealed = use_signal(move || init_revealed);
    let mut failed_choices = use_signal(move || init_failed);
    let mut results = use_signal(move || init_results);
    let mut finished = use_signal(|| false);
    let mut summary = use_signal(|| Option::<SessionResult>::None);
    let mut last_xp = use_signal(move || init_last_xp);
    let mut remaining = use_signal(move || init_remaining);
    let started_at = use_hook(move || init_started);
    let tasks_rc = Rc::new(tasks.clone());

    // Global H shortcut: reveal the next hint even while the answer input or a
    // choice button has focus (the listener removes itself on unmount).
    let key_guard = {
        let tasks_key = tasks_rc.clone();
        use_hook(move || {
            Rc::new(crate::api::listen_keydown(
                move |ev: web_sys::KeyboardEvent| {
                    if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                        return;
                    }
                    if !ev.key().eq_ignore_ascii_case("h") {
                        return;
                    }
                    if phase() == Phase::Success || revealed() {
                        return;
                    }
                    if let Some(task) = tasks_key.get(idx()) {
                        if task.hints.is_empty() {
                            return;
                        }
                        let cur = hints_shown();
                        if cur < task.hints.len() {
                            ev.prevent_default();
                            hints_shown.set(cur + 1);
                        }
                    }
                },
            ))
        })
    };
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    // Persist every meaningful state change for reload restoration. The parent
    // decides where the snapshot lives; a finished snapshot clears storage.
    use_effect(move || {
        let snapshot = RunnerProgress {
            idx: idx(),
            phase: phase(),
            raw: raw(),
            attempts: attempts(),
            hints_shown: hints_shown(),
            diagnosis: diagnosis(),
            revealed: revealed(),
            failed_choices: failed_choices(),
            results: results(),
            finished: finished(),
            last_xp: last_xp(),
            started_at_ms: started_at,
            remaining_secs: remaining(),
        };
        on_progress.call(snapshot);
    });

    // Countdown future (paused automatically while component is unmounted).
    let timer_c = timer_seconds;
    let on_finish_timer = on_finish;
    let tasks_for_timer = tasks_rc.clone();
    use_future(move || {
        let tasks_for_timer = tasks_for_timer.clone();
        async move {
            if timer_c.is_none() {
                return;
            }
            loop {
                TimeoutFuture::new(250).await;
                if finished() {
                    break;
                }
                let expired = {
                    let mut r = remaining.write();
                    if let Some(v) = *r {
                        let nv = (v - 0.25).max(0.0);
                        *r = Some(nv);
                        nv <= 0.0
                    } else {
                        false
                    }
                };
                if expired && !finished() {
                    let res =
                        build_summary(tasks_for_timer.len(), &results.read(), true, started_at);
                    finished.set(true);
                    summary.set(Some(res.clone()));
                    on_finish_timer.call(res);
                    break;
                }
            }
        }
    });

    let mut finish_after_last = {
        let tasks_c = tasks_rc.clone();
        move || {
            if finished() {
                return;
            }
            let res = build_summary(tasks_c.len(), &results.read(), false, started_at);
            finished.set(true);
            summary.set(Some(res.clone()));
            on_finish.call(res);
        }
    };

    let submit_numeric = {
        let tasks = tasks_rc.clone();
        let on_answer = on_answer;
        move || {
            if finished() || revealed() || phase() == Phase::Success {
                return;
            }
            let Some(task) = tasks.get(idx()).cloned() else {
                return;
            };
            if task.is_choice() {
                return;
            }
            let raw_val = raw();
            // Empty answer fields assume value 0 when submitted explicitly.
            let raw_val = if raw_val.trim().is_empty() {
                "0".to_string()
            } else {
                raw_val
            };
            let outcome = grade_numeric(&task, &raw_val);
            if outcome.correct {
                let att = attempts();
                let first_try = att == 0;
                let xp = if first_try { 10 } else { 5 };
                let rec = TaskResultLite {
                    task_index: idx(),
                    first_try,
                    attempts: att,
                    xp,
                    revealed: false,
                    raw: raw_val.clone(),
                    diagnosis: diagnosis.read().as_ref().map(|d| d.reason.clone()),
                };
                results.write().push(rec);
                last_xp.set(xp);
                phase.set(Phase::Success);
                on_answer.call(AnswerEvent {
                    task_index: idx(),
                    task: task.clone(),
                    correct: true,
                    xp,
                    first_try,
                    attempts: att,
                    revealed: false,
                    subtopic: task.subtopic.clone(),
                });
            } else {
                let att = attempts() + 1;
                attempts.set(att);
                let diag = outcome.diagnosis.map(|d| DiagnosisLite {
                    title: d.title,
                    reason: d.reason,
                    hint: d.hint,
                });
                let specific = diag.is_some();
                diagnosis.set(diag);
                if att >= 2 {
                    revealed.set(true);
                } else if !specific {
                    hints_shown.set(hints_shown().max(1));
                }
                phase.set(Phase::Hint);
                on_answer.call(AnswerEvent {
                    task_index: idx(),
                    task: task.clone(),
                    correct: false,
                    xp: 0,
                    first_try: false,
                    attempts: att,
                    revealed: att >= 2,
                    subtopic: task.subtopic.clone(),
                });
            }
        }
    };
    let submit_numeric: Rc<RefCell<dyn FnMut()>> = Rc::new(RefCell::new(submit_numeric));

    let submit_choice = {
        let tasks = tasks_rc.clone();
        let on_answer = on_answer;
        move |choice: usize| {
            if finished() || revealed() || phase() == Phase::Success {
                return;
            }
            let Some(task) = tasks.get(idx()).cloned() else {
                return;
            };
            if !task.is_choice() {
                return;
            }
            let outcome = grade_choice(&task, choice);
            if outcome.correct {
                let att = attempts();
                let first_try = att == 0;
                let xp = if first_try { 10 } else { 5 };
                let rec = TaskResultLite {
                    task_index: idx(),
                    first_try,
                    attempts: att,
                    xp,
                    revealed: false,
                    raw: String::new(),
                    diagnosis: diagnosis.read().as_ref().map(|d| d.reason.clone()),
                };
                results.write().push(rec);
                last_xp.set(xp);
                phase.set(Phase::Success);
                on_answer.call(AnswerEvent {
                    task_index: idx(),
                    task: task.clone(),
                    correct: true,
                    xp,
                    first_try,
                    attempts: att,
                    revealed: false,
                    subtopic: task.subtopic.clone(),
                });
            } else {
                failed_choices.write().push(choice);
                let att = attempts() + 1;
                attempts.set(att);
                let diag = outcome.diagnosis.map(|d| DiagnosisLite {
                    title: d.title,
                    reason: d.reason,
                    hint: d.hint,
                });
                diagnosis.set(diag);
                if att >= 2 {
                    revealed.set(true);
                }
                phase.set(Phase::Hint);
                on_answer.call(AnswerEvent {
                    task_index: idx(),
                    task: task.clone(),
                    correct: false,
                    xp: 0,
                    first_try: false,
                    attempts: att,
                    revealed: att >= 2,
                    subtopic: task.subtopic.clone(),
                });
            }
        }
    };
    let submit_choice: Rc<RefCell<dyn FnMut(usize)>> = Rc::new(RefCell::new(submit_choice));

    let mut continue_revealed = {
        let tasks = tasks_rc.clone();
        let on_answer = on_answer;
        move || {
            if phase() != Phase::Hint || !revealed() || finished() {
                return;
            }
            let Some(task) = tasks.get(idx()).cloned() else {
                return;
            };
            let att = attempts();
            let rec = TaskResultLite {
                task_index: idx(),
                first_try: false,
                attempts: att,
                xp: 5,
                revealed: true,
                raw: raw(),
                diagnosis: diagnosis.read().as_ref().map(|d| d.reason.clone()),
            };
            results.write().push(rec);
            last_xp.set(5);
            phase.set(Phase::Success);
            on_answer.call(AnswerEvent {
                task_index: idx(),
                task: task.clone(),
                correct: true,
                xp: 5,
                first_try: false,
                attempts: att,
                revealed: true,
                subtopic: task.subtopic.clone(),
            });
        }
    };

    let mut next_task = move || {
        if phase() != Phase::Success || finished() {
            return;
        }
        if idx() + 1 >= task_count {
            finish_after_last();
        } else {
            idx.set(idx() + 1);
            phase.set(Phase::Answering);
            raw.set(String::new());
            attempts.set(0);
            hints_shown.set(0);
            diagnosis.set(None);
            revealed.set(false);
            failed_choices.set(Vec::new());
        }
    };

    let num_keys = task_count;
    let elapsed_readout = match remaining() {
        Some(v) => format!(
            "{:02}:{:02}",
            (v.max(0.0) as u32) / 60,
            (v.max(0.0) as u32) % 60
        ),
        None => String::new(),
    };

    if let Some(res) = summary() {
        let pct = (res.first_try * 100).checked_div(res.total).unwrap_or(0);
        if inline {
            return rsx! {
                div { class: "runner-inline-done",
                    strong { "Quick check complete · {res.first_try}/{res.total} first try" }
                    span { " +{res.xp} XP · lesson progress saved" }
                }
            };
        }
        let passed = pass_mark.map(|m| pct >= m as usize).unwrap_or(false);
        return rsx! {
            div { class: "runner-view", style: "--accent:{accent_c};",
                header { class: "runner-top",
                    button { class: "btn-quiet", onclick: move |_| on_back.call(()), "← {back_label}" }
                    div { class: "runner-title", "{title}" }
                }
                main { class: "runner-summary",
                    div { class: "summary-card",
                        div { class: "eyebrow", "ROUND COMPLETE" }
                        h1 {
                            if res.timed_out { "Time is up." }
                            else if pct == 100 { "Flawless run." }
                            else if passed || pass_mark.is_none() && pct >= 70 { "Strong work." }
                            else { "Done — review the slips." }
                        }
                        if let Some(mark) = pass_mark {
                            div { class: "pass-pill", class: if passed { "is-pass" } else { "is-fail" },
                                if passed { "Passed · {pct}% first-try (mark {mark}%)" } else { "Not passed yet · {pct}% (need {mark}%)" }
                            }
                        }
                        if let Some(note) = summary_note.clone() {
                            p { class: "summary-sub", "{note}" }
                        }
                        div { class: "summary-stats",
                            div { strong { "{res.first_try}/{res.total}" } span { "first try" } }
                            div { strong { "{pct}%" } span { "accuracy" } }
                            div { strong { "+{res.xp} XP" } span { "earned" } }
                            div { strong { "{res.seconds}s" } span { "time" } }
                        }
                        div { class: "summary-actions",
                            if let Some(label) = retry_label.clone() {
                                button { class: "btn btn-primary", onclick: move |_| on_retry.call(()), "{label}" }
                            }
                            button { class: "btn btn-ghost", onclick: move |_| on_back.call(()), "← {back_label}" }
                        }
                    }
                    section { class: "review-block",
                        div { class: "eyebrow", "MISTAKE REVIEW" }
                        if res.results.iter().any(|r| !r.first_try) {
                            for r in res.results.iter().filter(|r| !r.first_try) {
                                if let Some(q) = tasks.get(r.task_index) {
                                    article { class: "review-item",
                                        div { class: "review-status", "{r.attempts} miss(es) · solved after hint" }
                                        RichText { text: q.prompt.clone() }
                                        div { class: "review-answer", "Correct answer: " strong { "{q.display_answer()}" } }
                                        if let Some(dg) = &r.diagnosis {
                                            div { class: "review-diag", RichText { text: dg.clone() } }
                                        }
                                        details { class: "review-details",
                                            summary { "Worked solution" }
                                            RichText { text: q.solution.clone() }
                                        }
                                    }
                                }
                            }
                        } else {
                            p { class: "muted", "No misses to review — every completed task was solved first try." }
                        }
                    }
                }
            }
        };
    }

    let Some(task) = tasks.get(idx()).cloned() else {
        return rsx! { div { class: "runner-view", "No tasks available." } };
    };
    let ph = phase();
    let is_choice = task.is_choice();
    let hints = task.hints.clone();
    let hints_all_shown = hints_shown() >= hints.len() && !hints.is_empty();
    let fail_list = failed_choices();
    let topic = mathnx_content::quiz::topic_of(&task);
    let curated = task.meta.as_ref().map(|m| m.curated).unwrap_or(false);
    let is_last = idx() + 1 >= num_keys;
    let prompt_long = task.prompt.chars().count() > 240;
    let diag = diagnosis();

    let root_cls = if inline {
        "runner-view is-inline"
    } else {
        "runner-view"
    };
    rsx! {
        div { class: "{root_cls}", style: "--accent:{accent_c};",
            header { class: "runner-top",
                if !inline {
                    button { class: "btn-quiet", onclick: move |_| on_back.call(()), "← {back_label}" }
                }
                div { class: "runner-title", "{title}" }
                div { class: "runner-progress",
                    div { class: "runner-rail",
                        for i in 0..num_keys {
                            {
                                let done = results.read().iter().find(|r| r.task_index == i).cloned();
                                let cls = if let Some(r) = done {
                                    if r.first_try { "seg is-ok" } else { "seg is-retry" }
                                } else if i == idx() && !finished() { "seg is-current" } else { "seg" };
                                rsx! { span { class: "{cls}" } }
                            }
                        }
                    }
                    span { class: "progress-label", "{idx() + 1} of {num_keys}" }
                }
                if timer_seconds.is_some() {
                    span { class: "runner-timer", "⏱ {elapsed_readout}" }
                }
            }
            main { class: "runner-main",
                section { class: "task-card", "data-phase": "{ph:?}",
                    div { class: "card-kicker",
                        span { class: "topic-chip", "{topic}" }
                        if curated { span { class: "picked-chip", "★ Picked" } }
                    }
                    div { class: if prompt_long { "task-prompt is-long" } else { "task-prompt" },
                        RichText { text: task.prompt.clone() }
                    }

                    if is_choice {
                        div { class: "choices",
                            for (i, opt) in task.options.iter().enumerate() {
                                {
                                    let failed = fail_list.contains(&i);
                                    let correct_idx = task.correct_index.unwrap_or(0);
                                    let is_correct = i == correct_idx;
                                    let cls = if (ph == Phase::Success || revealed()) && is_correct { "choice is-correct" }
                                        else if failed { "choice is-wrong" }
                                        else if ph == Phase::Success { "choice is-muted" }
                                        else { "choice" };
                                    let disabled = ph == Phase::Success || failed || revealed();
                                    let idx_num = idx();
                                    let submit_choice = submit_choice.clone();
                                    rsx! {
                                        button {
                                            class: "{cls}",
                                            disabled: disabled,
                                            onclick: move |_| { let _ = idx_num; (submit_choice.borrow_mut())(i); },
                                            span { class: "choice-key", "{char::from(b'A' + i as u8)}" }
                                            span { class: "choice-text", RichText { text: opt.label(), inline: true } }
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
                                autocomplete: "off",
                                spellcheck: "false",
                                placeholder: "Your answer",
                                disabled: ph == Phase::Success || revealed(),
                                value: "{raw}",
                                oninput: move |e| raw.set(e.value()),
                                onkeydown: {
                                    let submit_numeric = submit_numeric.clone();
                                    move |e: KeyboardEvent| {
                                        if e.key() == Key::Enter { e.prevent_default(); (submit_numeric.borrow_mut())(); }
                                    }
                                },
                            }
                            if ph != Phase::Success && !revealed() {
                                button {
                                    class: "btn btn-primary check-btn",
                                    onclick: { let submit_numeric = submit_numeric.clone(); move |_| (submit_numeric.borrow_mut())() },
                                    "Check"
                                }
                            }
                        }
                    }

                    if ph != Phase::Success {
                        div { class: "quiet-row",
                            if !revealed() && !hints.is_empty() && !hints_all_shown {
                                button {
                                    class: "hint-link",
                                    onclick: { let hints_len = hints.len(); move |_| hints_shown.set((hints_shown() + 1).min(hints_len)) },
                                    if hints_shown() == 0 { "Need a hint?" } else { "Another hint ({hints_shown() + 1}/{hints.len()})" }
                                }
                            } else { span {} }
                            span { class: "quiet-tip",
                                if revealed() { "Worked answer shown — continue below" }
                                else if is_choice { "A–D choose · H hint" }
                                else if !hints.is_empty() { "Enter to check · H hint" }
                                else { "Enter to check" }
                            }
                        }
                        if !revealed() && hints_shown() > 0 {
                            div { class: "hint-list",
                                for h in hints.iter().take(hints_shown()) {
                                    div { class: "hint-line", RichText { text: h.clone(), inline: true } }
                                }
                            }
                        }
                    }

                    if ph == Phase::Hint {
                        div { class: if revealed() { "feedback is-hint is-solution" } else { "feedback is-hint" },
                            div { class: "feedback-head",
                                strong {
                                    if revealed() { "Worked answer" }
                                    else if let Some(d) = &diag { RichText { text: d.title.clone(), inline: true } }
                                    else { "Not quite" }
                                }
                                span { class: "attempt-tag", "Attempt {attempts()}" }
                            }
                            if revealed() {
                                if let Some(d) = &diag {
                                    p { class: "feedback-reason", RichText { text: d.reason.clone(), inline: true } }
                                }
                                div { class: "solution-box",
                                    div { class: "answer-reveal", "Correct answer: " strong { "{task.display_answer()}" } }
                                    RichText { text: task.solution.clone() }
                                }
                                div { class: "reveal-actions",
                                    button { class: "btn btn-primary", onclick: move |_| continue_revealed(),
                                        if is_last { "See results" } else { "Continue" }
                                    }
                                    span { "Worked answer shown — continue when ready" }
                                }
                            } else if let Some(d) = &diag {
                                div { class: "diagnosis",
                                    p { RichText { text: d.reason.clone(), inline: true } }
                                    if let Some(h) = &d.hint {
                                        div { class: "next-step", span { "Next step" } RichText { text: h.clone(), inline: true } }
                                    }
                                }
                            }
                        }
                    } else if ph == Phase::Success {
                        div { class: "feedback is-ok",
                            div { class: "feedback-head",
                                strong {
                                    if attempts() == 0 { "Correct" } else if revealed() { "Solution reviewed" } else { "Solved with the hint" }
                                }
                                span { class: "xp-tag", "+{last_xp()} XP" }
                            }
                            div { class: "feedback-body",
                                RichText { text: if task.explain.is_empty() { task.solution.clone() } else { task.explain.clone() } }
                                if let Some(c) = &task.concept {
                                    if !c.formula.is_empty() && c.formula.trim() != task.explain.trim() {
                                        div { class: "concept-line",
                                            span { class: "mini-tag", "{c.label}" }
                                            RichText { text: c.formula.clone(), inline: true }
                                        }
                                    }
                                }
                            }
                            div { class: "next-row",
                                button {
                                    class: "btn btn-primary next-btn",
                                    onclick: move |_| next_task(),
                                    if is_last { "See results →" } else { "Next →" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Small inline quick-check wrapper for deep lessons.
#[component]
pub fn InlineCheck(
    tasks: Vec<Task>,
    mode: String,
    accent: String,
    on_answer: EventHandler<AnswerEvent>,
    on_done: EventHandler<()>,
) -> Element {
    let mut done = use_signal(|| false);
    let on_finish = move |_res: SessionResult| {
        if !done() {
            done.set(true);
            on_done.call(());
        }
    };
    rsx! {
        div { class: "inline-check",
            TaskRunner {
                tasks,
                mode,
                title: "Quick check · try it before moving on".to_string(),
                accent,
                inline: true,
                back_label: String::new(),
                on_back: move |_| {},
                on_retry: move |_| {},
                on_answer,
                on_finish,
            }
        }
    }
}
