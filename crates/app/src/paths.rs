//! Guided learning paths — progress inferred live from the YAML save.

use crate::state::AppCtx;
use dioxus::prelude::*;
use mathnx_content::data;
use mathnx_content::quiz::path_progress;

#[component]
pub fn PathsHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let paths = data::paths();
    let total_steps: usize = paths.iter().map(|p| p.steps.len()).sum();
    let done_steps: usize = paths
        .iter()
        .map(|p| path_progress(p, &save).done_count)
        .sum();
    rsx! {
        div { class: "page paths-page",
            header { class: "quiet-head",
                div {
                    div { class: "eyebrow", "GUIDED LEARNING PATHS · YAML" }
                    h1 { "One idea at a time. " em { "Then connect everything." } }
                    p { "Follow a path like a short course: visual idea → manipulation → generated check → timed proof. Steps launch existing MathNX experiences; progress is inferred from your save." }
                }
                div { class: "quiet-head-side",
                    div { class: "mini-stat", strong { "{paths.len()}" } span { "paths" } }
                    div { class: "mini-stat", strong { "{total_steps}" } span { "steps" } }
                    div { class: "mini-stat", strong { "{done_steps}/{total_steps}" } span { "done" } }
                }
            }
            div { class: "paths-grid",
                for p in paths.iter() {
                    {
                        let prog = path_progress(p, &save);
                        let href = format!("#/practice/paths/{}", p.id);
                        let next_title = prog.next_index.and_then(|i| p.steps.get(i)).map(|s| s.title.clone()).unwrap_or_else(|| "All steps complete".into());
                        rsx! {
                            a { class: if prog.complete { "path-card is-complete" } else { "path-card" }, href: "{href}", style: "--pc:{p.color};",
                                div { class: "path-top",
                                    span { class: "path-ico", "{p.icon.chars().next().unwrap_or('◆')}" }
                                    span { class: "path-eyebrow", "{p.eyebrow}" }
                                    if prog.complete { span { class: "path-done-badge", "✓ Complete" } }
                                }
                                h2 { "{p.title}" }
                                p { "{p.blurb}" }
                                div { class: "path-progress",
                                    div { class: "bar", i { style: "width:{prog.pct}%;" } }
                                    span { "{prog.done_count} / {prog.total} steps · {prog.pct}%" }
                                }
                                div { class: "path-next", if prog.complete { "↻ Revisit anytime" } else { "→ Next: {next_title}" } }
                                span { class: "path-foot", "Open path ↗" }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note", "Source: " code { "data/paths.yaml" } " · progress inferred from " code { "mathnx.rs.save.v1" } }
        }
    }
}

#[component]
pub fn PathDetailView(id: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let Some(path) = data::path(&id) else {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel",
                    h2 { "Path not found" }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/practice/paths"), "All paths" }
                }
            }
        };
    };
    let prog = path_progress(path, &save);
    let status_text = if prog.complete {
        "complete"
    } else {
        "in progress"
    };
    let next_step = prog.next_index.and_then(|i| path.steps.get(i));
    let next_href = next_step.map(|s| s.href.clone()).unwrap_or_else(|| {
        path.steps
            .first()
            .map(|s| s.href.clone())
            .unwrap_or_else(|| "#/practice".into())
    });
    let next_title = next_step
        .map(|s| s.title.clone())
        .unwrap_or_else(|| "Revisit first step".into());
    let start_label = if prog.done_count > 0 {
        "Continue path"
    } else {
        "Start path"
    };
    rsx! {
        div { class: "page path-detail-page", style: "--pc:{path.color};",
            header { class: "detail-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/practice/paths"), "← All paths" }
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/practice"), "⌂ Practice" }
            }
            section { class: "path-hero",
                div {
                    div { class: "eyebrow", span { class: "dot", style: "background:{path.color};" } "{path.eyebrow}" }
                    h1 { "{path.title}" }
                    p { "{path.blurb}" }
                    div { class: "outcome", "◎ ", strong { "Outcome: " } "{path.outcome}" }
                    div { class: "hero-actions",
                        a { class: "btn btn-primary btn-lg", href: "{next_href}", "{start_label} → {next_title}" }
                        a { class: "btn btn-ghost", href: "#/practice/paths", "← All paths" }
                    }
                }
                div { class: "path-hero-side",
                    div { class: "big-pct", "{prog.pct}%" }
                    div { class: "bar", i { style: "width:{prog.pct}%;" } }
                    span { "{prog.done_count}/{prog.total} steps · {status_text}" }
                }
            }
            div { class: "path-layout",
                main { class: "steps-list",
                    div { class: "eyebrow", "THE PATH · {path.steps.len()} STEPS" }
                    for (i, step) in path.steps.iter().enumerate() {
                        {
                            let done = *prog.done.get(i).unwrap_or(&false);
                            let is_next = prog.next_index == Some(i);
                            let cls = if is_next { "path-step is-next" } else if done { "path-step is-done" } else { "path-step" };
                            let step_num = format!("{:02}", i + 1);
                            rsx! {
                                article { class: "{cls}",
                                    span { class: "step-num", if done { "✓" } else { "{step_num}" } }
                                    div { class: "step-body",
                                        div { class: "step-meta",
                                            span { class: "step-kind", "{step.kind}" }
                                            if done { span { class: "step-status is-done", "Done" } }
                                            else if is_next { span { class: "step-status is-next", "Up next" } }
                                            else { span { class: "step-status", "Upcoming" } }
                                        }
                                        h3 { "{step.title}" }
                                        p { "{step.desc}" }
                                        a {
                                            class: if is_next { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" },
                                            href: "{step.href}",
                                            if done { "Revisit →" } else if is_next { "Start this step →" } else { "Open →" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                aside { class: "path-side",
                    div { class: "side-card",
                        div { class: "eyebrow", "HOW THIS PATH WORKS" }
                        p { "Every step is an existing app experience — no duplicated content. Progress is read from your YAML save." }
                        ul {
                            li { "◎ Watch / explore a visual idea or lab." }
                            li { "⚡ Drill with procedural feedback and slip diagnosis." }
                            li { "★ Prove it in a timed test, blitz, exam or curated gem." }
                        }
                    }
                    div { class: "side-card",
                        div { class: "eyebrow", "NEIGHBOURING PATHS" }
                        div { class: "neighbors",
                            for p in data::paths().iter().filter(|p| p.id != path.id).take(4) {
                                {
                                    let pr = path_progress(p, &save);
                                    let href = format!("#/practice/paths/{}", p.id);
                                    rsx! {
                                        a { href: "{href}", style: "--nc:{p.color};",
                                            div { strong { "{p.title}" } small { "{pr.done_count}/{pr.total} steps" } }
                                            span { "›" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
