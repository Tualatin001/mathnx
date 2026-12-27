//! Auto Quiz builder, focused play session and Daily Mix.

use crate::api;
use crate::persist;
use crate::state::{fresh_seed, AppCtx, QuizSession, Route};
use crate::ui::{AnswerEvent, RunnerProgress, SessionResult, TaskRunner};
use dioxus::prelude::*;
use lattice_core::api::{QuizGenerateRequest, QuizGenerateResponse};
use lattice_core::data;
use lattice_core::model::Task;
use lattice_core::quiz::generate_daily_mix;

pub fn actual_topic_count(topic: &str) -> usize {
    let templates = data::templates();
    let curated = data::curated_tasks();
    let proc_count = templates
        .iter()
        .filter(|t| match topic {
            "mixed" => t.topic != "mental",
            "curated" => false,
            other => t.topic == other,
        })
        .count();
    let cur_count = curated
        .iter()
        .filter(|t| match topic {
            "curated" | "mixed" => true,
            other => t.topic == other,
        })
        .count();
    proc_count + cur_count
}

#[allow(clippy::too_many_arguments)]
pub fn start_quiz_async(
    ctx: AppCtx,
    req: QuizGenerateRequest,
    title: String,
    mode: String,
    timer: Option<u32>,
    retry_hash: Option<String>,
    notice: Option<String>,
    loading: Signal<bool>,
    error: Signal<Option<String>>,
) {
    let mut loading = loading;
    let mut error = error;
    loading.set(true);
    error.set(None);
    let yaml = serde_yaml_ng::to_string(&req).unwrap_or_default();
    spawn(async move {
        let (tasks, source): (Vec<Task>, String) =
            match api::api_post_yaml("/api/quiz/generate", &yaml).await {
                Ok(raw) => match serde_yaml_ng::from_str::<QuizGenerateResponse>(&raw) {
                    Ok(resp) if !resp.tasks.is_empty() => {
                        (resp.tasks, "tasks from YAML API".into())
                    }
                    _ => (
                        req.clone().generate(),
                        "tasks generated locally (API response invalid)".into(),
                    ),
                },
                Err(_) => (
                    req.clone().generate(),
                    "tasks generated locally (YAML API offline)".into(),
                ),
            };
        let seed = req.seed.clone().unwrap_or_default();
        let topic = req.topic.clone().unwrap_or_else(|| "mixed".into());
        let level = req.level.unwrap_or(2);
        let session = QuizSession {
            title,
            mode: mode.clone(),
            topic,
            level,
            seed,
            tasks,
            timer_seconds: timer,
            retry_hash,
            notice: notice.clone(),
        };
        loading.set(false);
        if session.tasks.is_empty() {
            persist::clear_session(persist::QUIZ_KEY);
            error.set(Some("No tasks generated for this topic.".into()));
            return;
        }
        persist::save_quiz(&session, None);
        ctx.set_quiz_play(Some(session));
        if ctx.route.read().clone() != Route::QuizPlay {
            ctx.navigate("#/practice/quiz/play");
        }
        ctx.notify(source);
    });
}

fn record_session_answer(ctx: AppCtx, mode: &str, ev: &AnswerEvent, extra: Option<(&str, bool)>) {
    let day = ctx.day.read().clone();
    let mode = mode.to_string();
    let correct = ev.correct;
    let xp = ev.xp;
    let first_try = ev.first_try;
    let attempts = ev.attempts;
    let subtopic = ev.subtopic.clone();
    ctx.commit(|s| {
        s.record_answer(&mode, correct, xp, &day);
        if correct {
            if let Some((unit, _)) = extra {
                s.record_practice(unit, &subtopic, first_try, attempts, &day);
            }
        }
    });
}

pub fn topic_accent(topic: &str) -> String {
    data::topic(topic)
        .map(|t| t.color.clone())
        .unwrap_or_else(|| "#2F5D50".into())
}

#[component]
pub fn QuizBuilder() -> Element {
    let ctx = use_context::<AppCtx>();
    let mut topic = ctx.quiz_topic;
    let mut level = use_signal(|| 2u8);
    let mut count = use_signal(|| 10usize);
    let mut seed = use_signal(fresh_seed);
    let mut show_more = use_signal(|| false);
    let mut show_options = use_signal(|| false);
    let loading = use_signal(|| false);
    let error = use_signal(|| Option::<String>::None);
    let topics = data::topics();
    let primary_ids = [
        "mixed",
        "calculus",
        "curated",
        "linearalgebra",
        "probability",
        "numbertheory",
    ];
    let sel_topic = topic.read().clone();
    let sel_name = data::topic_name(&sel_topic);
    let lvl_name = match level() {
        1 => "Guided",
        3 => "Challenge",
        _ => "Standard",
    };
    let summary_line = format!("{} tasks · {} · {}", count(), sel_name, lvl_name);
    let accent = topic_accent(&sel_topic);

    let make_start = move |_| {
        let topic_val = topic.read().clone();
        let lvl = level();
        let cnt = count();
        let sd = {
            let v = seed.read().trim().to_string();
            if v.is_empty() {
                fresh_seed()
            } else {
                v
            }
        };
        let req = QuizGenerateRequest {
            topic: Some(topic_val.clone()),
            unit: None,
            level: Some(lvl),
            count: Some(cnt),
            seed: Some(sd),
        };
        let title = data::topic_name(&topic_val);
        let mode = format!("autoquiz:{topic_val}");
        start_quiz_async(
            ctx,
            req,
            title,
            mode,
            None,
            Some("#/practice/quiz".into()),
            None,
            loading,
            error,
        );
    };

    rsx! {
        div { class: "page quiz-builder-page",
            header { class: "builder-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/practice"), "← Practice" }
                div { class: "eyebrow", "AUTO QUIZ · YAML TASK SETS" }
            }
            section { class: "builder-sheet", style: "--accent:{accent};",
                div { class: "builder-head",
                    div {
                        h1 { "New practice set" }
                        p { "Fresh numbers every time. Hints and slip feedback included." }
                    }
                    button { class: "btn btn-primary btn-lg", disabled: loading(), onclick: make_start,
                        if loading() { "Generating…" } else { "Start →" }
                    }
                }
                if let Some(err) = error.read().clone() {
                    div { class: "inline-error", "{err}" }
                }
                div { class: "field-block",
                    span { class: "field-label", "Topic" }
                    div { class: "chips", role: "radiogroup",
                        for t in topics.iter().filter(|t| primary_ids.contains(&t.id.as_str())) {
                            {
                                let id = t.id.clone();
                                let on = sel_topic == id;
                                let n = actual_topic_count(&id);
                                rsx! {
                                    button {
                                        class: if on { "chip is-active" } else { "chip" },
                                        style: "--tc:{t.color};",
                                        onclick: move |_| topic.set(id.clone()),
                                        span { class: "chip-ico", "{t.icon.chars().next().unwrap_or('◆')}" }
                                        span { "{t.name}" }
                                        span { class: "chip-count", "{n}" }
                                    }
                                }
                            }
                        }
                    }
                    button { class: "quiet-link more-toggle", onclick: move |_| show_more.set(!show_more()),
                        if show_more() { "− Fewer topics" } else { "+ More topics" }
                    }
                    if show_more() {
                        div { class: "chips chips-more",
                            for t in topics.iter().filter(|t| !primary_ids.contains(&t.id.as_str())) {
                                {
                                    let id = t.id.clone();
                                    let on = sel_topic == id;
                                    let n = actual_topic_count(&id);
                                    rsx! {
                                        button {
                                            class: if on { "chip is-active" } else { "chip" },
                                            style: "--tc:{t.color};",
                                            onclick: move |_| topic.set(id.clone()),
                                            span { "{t.name}" }
                                            span { class: "chip-count", "{n}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "field-block options-block",
                    button { class: "options-summary", onclick: move |_| show_options.set(!show_options()),
                        span { class: "field-label", "Options" }
                        small { "{summary_line}" }
                        span { class: "chev", if show_options() { "⌃" } else { "⌄" } }
                    }
                    if show_options() {
                        div { class: "options-grid",
                            div {
                                span { class: "field-label", "Difficulty" }
                                div { class: "seg",
                                    for (val, name) in [(1u8, "Guided"), (2, "Standard"), (3, "Challenge")] {
                                        button {
                                            class: if level() == val { "is-active" } else { "" },
                                            onclick: move |_| level.set(val),
                                            strong { "{name}" }
                                            small { "Level {val}" }
                                        }
                                    }
                                }
                            }
                            div {
                                span { class: "field-label", "Length" }
                                div { class: "seg",
                                    for (val, name) in [(5usize, "Quick"), (10, "Standard"), (15, "Deep")] {
                                        button {
                                            class: if count() == val { "is-active" } else { "" },
                                            onclick: move |_| count.set(val),
                                            strong { "{name}" }
                                            small { "{val} tasks" }
                                        }
                                    }
                                }
                            }
                            div { class: "opt-wide",
                                span { class: "field-label", "Seed (YAML request)" }
                                div { class: "seed-row",
                                    input {
                                        class: "seed-input",
                                        r#type: "text",
                                        value: "{seed}",
                                        oninput: move |e| seed.set(e.value()),
                                    }
                                    button { class: "btn btn-ghost btn-sm", onclick: move |_| seed.set(fresh_seed()), "Shuffle" }
                                }
                            }
                        }
                    }
                }
                div { class: "builder-foot",
                    button { class: "quiet-link", onclick: move |_| ctx.navigate("#/practice/daily"), "✦ Daily mix" }
                    span { class: "muted", "No timer · hints keep the task open · POST /api/quiz/generate (YAML)" }
                }
            }
            div { class: "source-note",
                "Data: "
                code { "data/config/topics.yaml" }
                " + "
                code { "data/tasks/templates.yaml" }
                " + "
                code { "data/tasks/curated.yaml" }
            }
        }
    }
}

#[component]
pub fn QuizPlay() -> Element {
    let ctx = use_context::<AppCtx>();
    let loading = use_signal(|| false);
    let error = use_signal(|| Option::<String>::None);
    let session_opt = ctx.quiz_play.read().clone();
    let Some(session) = session_opt else {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel",
                    h2 { "No active YAML session" }
                    p { "Build a set to start practicing." }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/practice/quiz"), "Open Auto Quiz builder" }
                }
            }
        };
    };
    let accent = topic_accent(&session.topic);
    let mode_answer = session.mode.clone();
    let mode_finish = session.mode.clone();
    let retry_session = session.clone();
    let back_hash = session
        .retry_hash
        .clone()
        .unwrap_or_else(|| "#/practice/quiz".into());
    let notice = session
        .notice
        .clone()
        .unwrap_or_else(|| "YAML-seeded procedural set".into());
    let progress_session = session.clone();
    let progress_seed = session.seed.clone();
    let back_seed = session.seed.clone();
    let retry_seed = session.seed.clone();
    let finish_seed = session.seed.clone();
    let initial_progress = persist::quiz_for_seed(&session.seed).and_then(|(_, p)| p);
    rsx! {
        TaskRunner {
            key: "{session.seed}",
            tasks: session.tasks.clone(),
            mode: session.mode.clone(),
            title: session.title.clone(),
            accent,
            back_label: "Leave".to_string(),
            timer_seconds: session.timer_seconds,
            pass_mark: None,
            retry_label: Some("Fresh set".to_string()),
            summary_note: Some(notice),
            initial: initial_progress,
            on_progress: move |prog: RunnerProgress| {
                if prog.finished {
                    persist::clear_quiz_for(&progress_seed);
                } else {
                    persist::save_quiz(&progress_session, Some(&prog));
                }
            },
            on_back: {
                let hash = back_hash.clone();
                move |_| {
                    persist::clear_quiz_for(&back_seed);
                    ctx.set_quiz_play(None);
                    ctx.navigate(&hash);
                }
            },
            on_retry: move |_| {
                persist::clear_quiz_for(&retry_seed);
                let req = QuizGenerateRequest {
                    topic: Some(retry_session.topic.clone()),
                    unit: None,
                    level: Some(retry_session.level),
                    count: Some(retry_session.tasks.len().max(1)),
                    seed: Some(fresh_seed()),
                };
                start_quiz_async(ctx, req, retry_session.title.clone(), retry_session.mode.clone(), retry_session.timer_seconds, retry_session.retry_hash.clone(), None, loading, error);
            },
            on_answer: move |ev: AnswerEvent| record_session_answer(ctx, &mode_answer, &ev, None),
            on_finish: move |_res: SessionResult| {
                persist::clear_quiz_for(&finish_seed);
                ctx.commit(|s| s.record_session());
                let _ = &mode_finish;
            },
        }
    }
}

fn daily_session(day: &str, attempt: u32) -> QuizSession {
    let seed = format!("daily-{day}-{attempt}");
    let tasks = generate_daily_mix(&seed, 10);
    QuizSession {
        title: "Daily Mix".into(),
        mode: "daily".into(),
        topic: "mixed".into(),
        level: 2,
        seed,
        tasks,
        timer_seconds: None,
        retry_hash: Some("#/practice".into()),
        notice: Some(format!(
            "8 procedural + 2 curated YAML tasks · {day} · set {}",
            attempt + 1
        )),
    }
}

#[component]
pub fn DailyMix() -> Element {
    let ctx = use_context::<AppCtx>();
    let day = ctx.day.read().clone();
    let attempt0 = ctx.save.read().daily_attempt;
    let first_session = daily_session(&day, attempt0);
    let first_progress = persist::quiz_for_seed(&first_session.seed).and_then(|(_, p)| p);
    let mut session = use_signal(move || first_session);
    let mut initial_progress = use_signal(move || first_progress);
    let mut loading = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    let sess = session();
    let mode_answer = sess.mode.clone();
    let progress_session = sess.clone();
    let progress_seed = sess.seed.clone();
    let finish_seed = sess.seed.clone();
    let back_seed = sess.seed.clone();
    let retry_seed = sess.seed.clone();
    let accent = "#3B63F6".to_string();
    rsx! {
        TaskRunner {
            key: "{sess.seed}",
            tasks: sess.tasks.clone(),
            mode: sess.mode.clone(),
            title: sess.title.clone(),
            accent,
            back_label: "Practice".to_string(),
            timer_seconds: None,
            pass_mark: None,
            retry_label: Some("Fresh mix".to_string()),
            summary_note: sess.notice.clone(),
            initial: initial_progress(),
            on_progress: move |prog: RunnerProgress| {
                if prog.finished {
                    persist::clear_quiz_for(&progress_seed);
                } else {
                    persist::save_quiz(&progress_session, Some(&prog));
                }
            },
            on_back: move |_| {
                persist::clear_quiz_for(&back_seed);
                ctx.navigate("#/practice");
            },
            on_retry: move |_| {
                persist::clear_quiz_for(&retry_seed);
                initial_progress.set(None);
                let mut next_attempt = 0u32;
                ctx.commit(|s| { s.daily_attempt = s.daily_attempt.saturating_add(1); next_attempt = s.daily_attempt; });
                let d = ctx.day.read().clone();
                session.set(daily_session(&d, next_attempt));
                loading.set(false);
                error.set(None);
                ctx.notify("Fresh Daily Mix generated from YAML templates");
            },
            on_answer: move |ev: AnswerEvent| record_session_answer(ctx, &mode_answer, &ev, None),
            on_finish: move |_res: SessionResult| {
                persist::clear_quiz_for(&finish_seed);
                ctx.commit(|s| s.record_session());
            },
        }
    }
}
