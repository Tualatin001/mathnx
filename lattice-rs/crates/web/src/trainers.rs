//! Six visual training grounds rendered through the calm TaskRunner.
//! mental/numbertheory draw from YAML templates; forge/systems/matrix/numberline
//! use hand-authored YAML task sets (`data/tasks/trainer_sets.yaml`).

use crate::state::{fresh_seed, AppCtx};
use crate::ui::{AnswerEvent, SessionResult, TaskRunner};
use dioxus::prelude::*;
use lattice_core::data;
use lattice_core::model::Task;
use lattice_core::quiz::{generate_quiz, GenerateRequest};
use lattice_core::rng::Rng;

fn make_tasks(mode: &str, seed: &str) -> Vec<Task> {
    match mode {
        "forge" | "systems" | "matrix" | "numberline" => {
            let mut tasks = data::trainer_tasks(mode).cloned().unwrap_or_default();
            let mut rng = Rng::from_str(seed);
            rng.shuffle(&mut tasks);
            tasks
        }
        "mental" | "numbertheory" => generate_quiz(&GenerateRequest {
            topic: Some(mode.to_string()),
            unit: None,
            level: Some(2),
            count: Some(8),
            seed: Some(seed.to_string()),
        }),
        _ => Vec::new(),
    }
}

#[component]
pub fn TrainerView(mode: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let Some(meta) = data::trainers().iter().find(|t| t.mode == mode).cloned() else {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel",
                    h2 { "Unknown training ground" }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/practice"), "Back to Practice" }
                }
            }
        };
    };
    let seed0 = use_hook(fresh_seed);
    let mut seed = use_signal(|| seed0.clone());
    let mut tasks = use_signal(|| make_tasks(&mode, &seed0));
    let mode_answer = mode.clone();
    let mode_retry = mode.clone();
    let accent = meta.color.clone();
    let retry_label = if matches!(mode.as_str(), "mental" | "numbertheory") {
        "Fresh questions"
    } else {
        "Shuffle set"
    };
    let source_note = match mode.as_str() {
        "mental" | "numbertheory" => "YAML procedural templates (data/tasks/templates.yaml)",
        _ => "YAML task set (data/tasks/trainer_sets.yaml)",
    };
    let prompt_if_empty = tasks.read().is_empty();
    let title = format!("{} · {}", meta.title, meta.tag);
    let desc = meta.desc.clone();
    let tag = meta.tag.clone();
    let color = meta.color.clone();
    let icon = meta.icon.chars().next().unwrap_or('◆');

    rsx! {
        div { class: "trainer-page", style: "--tc:{color};",
            div { class: "page trainer-head",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/practice"), "← Practice" }
                div { class: "trainer-head-row",
                    span { class: "trainer-ico", "{icon}" }
                    div {
                        div { class: "eyebrow", "TRAINING GROUND · {tag.to_uppercase()} · {source_note}" }
                        h1 { "{meta.title}" }
                        p { "{desc}" }
                    }
                }
            }
            if prompt_if_empty {
                div { class: "page",
                    div { class: "empty-panel", h2 { "No tasks for this trainer yet" } }
                }
            } else {
                TaskRunner {
                    key: "{seed()}",
                    tasks: tasks(),
                    mode: mode.clone(),
                    title,
                    accent,
                    back_label: "Practice".to_string(),
                    timer_seconds: None,
                    pass_mark: None,
                    retry_label: Some(retry_label.to_string()),
                    summary_note: Some(format!("Training ground: {tag} · saved in YAML profile")),
                    on_back: move |_| ctx.navigate("#/practice"),
                    on_retry: move |_| {
                        let s = fresh_seed();
                        seed.set(s.clone());
                        tasks.set(make_tasks(&mode_retry, &s));
                        ctx.notify("Fresh YAML task set ready");
                    },
                    on_answer: move |ev: AnswerEvent| {
                        let day = ctx.day.read().clone();
                        let m = mode_answer.clone();
                        ctx.commit(|s| s.record_answer(&m, ev.correct, ev.xp, &day));
                    },
                    on_finish: move |_res: SessionResult| { ctx.commit(|s| s.record_session()); },
                }
            }
        }
    }
}
