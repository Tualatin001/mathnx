//! Practice home — compact hero, Today strip (POTD), study + explore entries,
//! six training grounds. Everything reads YAML-backed data + YAML save.

use crate::state::{AppCtx, QuizSession};
use crate::ui::RichText;
use dioxus::prelude::*;
use mathnx_content::data;
use mathnx_content::quiz::{path_progress, problem_of_the_day};
use mathnx_content::save::SaveData;

#[component]
pub fn Home() -> Element {
    let ctx = use_context::<AppCtx>();
    let save_ref = ctx.save.read();
    let save: SaveData = save_ref.clone();
    drop(save_ref);
    let day = ctx.day.read().clone();
    let potd = problem_of_the_day(&day);
    let potd_slug = potd
        .meta
        .as_ref()
        .and_then(|m| m.problem_id.clone())
        .unwrap_or_else(|| potd.id.trim_start_matches("curated-").to_string());
    let potd_min = potd.meta.as_ref().and_then(|m| m.minutes).unwrap_or(4);
    let potd_topic = data::topic_name(&potd.topic);
    let daily_pct = (save.daily_pct() * 100.0).round() as u32;
    let ring_c = 2.0 * std::f64::consts::PI * 18.0;
    let ring_off = ring_c * (1.0 - save.daily_pct() as f64);
    let path_done: usize = data::paths()
        .iter()
        .map(|p| path_progress(p, &save).done_count)
        .sum();
    let path_total: usize = data::paths().iter().map(|p| p.steps.len()).sum();
    let lab_solved: u64 = data::trainers()
        .iter()
        .map(|t| save.mode_solved(&format!("lab:{}", t.mode)))
        .sum::<u64>()
        + save.mode_solved("lab:linearalgebra")
        + save.mode_solved("lab:numbertheory");
    let unit_passed = data::calculus_units()
        .iter()
        .filter(|u| save.unit_test_passed(&u.id))
        .count();
    let start_label = if save.daily.xp > 0 && save.daily_pct() < 1.0 {
        "Continue daily mix"
    } else {
        "Start daily mix"
    };
    let paths_meta = format!(
        "{} short paths linking lessons, labs, proofs and exams.",
        data::paths().len()
    );
    let lab_meta = format!("7 live laboratories · 161 drills{}", lab_note(lab_solved));

    let potd_for_click = potd.clone();
    let potd_slug_click = potd_slug.clone();
    let day_click = day.clone();

    rsx! {
        div { class: "page home-page",
            section { class: "hero",
                div { class: "hero-copy",
                    div { class: "eyebrow light", span { class: "dot" } "VISUAL MATH TRAINER · RUST + DIOXUS" }
                    h1 { "See the math." br {} em { "Then solve it." } }
                    p { class: "hero-lede",
                        "A pure Rust rebuild: YAML tasks, saves, configs and API; a Dioxus/WASM interface; the complete calculus course, labs, blitzes and exams."
                    }
                    div { class: "hero-actions",
                        button {
                            class: "btn btn-primary btn-lg",
                            onclick: move |_| ctx.navigate("#/practice/daily"),
                            "▷ {start_label} " span { class: "btn-meta", "10 tasks" }
                        }
                        button { class: "btn btn-ghost-light btn-lg", onclick: move |_| ctx.navigate("#/practice/quiz"), "⇄ Auto Quiz" }
                        button { class: "btn btn-ghost-light btn-lg", onclick: move |_| ctx.navigate("#/calculus"), "∫ Calculus course" }
                    }
                    div { class: "hero-progress",
                        div { class: "daily-ring",
                            svg { view_box: "0 0 44 44",
                                circle { cx: "22", cy: "22", r: "18", class: "ring-bg" }
                                circle { cx: "22", cy: "22", r: "18", class: "ring-fill",
                                    style: "stroke-dasharray:{ring_c:.1};stroke-dashoffset:{ring_off:.1}" }
                            }
                            span { "{daily_pct}%" }
                        }
                        div {
                            strong { if save.daily_pct() >= 1.0 { "Daily goal complete" } else { "Today's goal" } " · {save.daily.xp} / {save.daily.goal} XP" }
                            span { "Small daily reps beat cramming." }
                        }
                    }
                }
                div { class: "hero-visual",
                    div { class: "hero-graph-card",
                        div { class: "hero-graph-head",
                            span { class: "live-badge", "● LIVE" }
                            span { class: "hero-graph-title", "Rust + Dioxus · YAML world" }
                        }
                        div { class: "hero-graph-body",
                            svg { view_box: "0 0 360 220", class: "hero-svg",
                                defs {
                                    pattern { id: "hero-grid-pattern", width: "28", height: "28", pattern_units: "userSpaceOnUse",
                                        path { d: "M 28 0 L 0 0 0 28", fill: "none", stroke: "var(--line)", stroke_width: "1" }
                                    }
                                }
                                rect { x: "0", y: "0", width: "360", height: "220", fill: "url(#hero-grid-pattern)" }
                                line { x1: "16", y1: "132", x2: "344", y2: "132", stroke: "var(--line-strong)", stroke_width: "1.2" }
                                line { x1: "180", y1: "16", x2: "180", y2: "204", stroke: "var(--line-strong)", stroke_width: "1.2" }
                                ellipse { cx: "180", cy: "132", rx: "118", ry: "58", fill: "none", stroke: "#3B63F6", stroke_width: "2.4" }
                                circle { cx: "282", cy: "110", r: "6", fill: "#FF6B4A" }
                                line { x1: "208", y1: "132", x2: "282", y2: "110", stroke: "#E29212", stroke_width: "1.6", stroke_dasharray: "4 4" }
                                circle { cx: "208", cy: "132", r: "6", fill: "#E29212" }
                                path { d: "M 100 70 C 140 30, 190 54, 216 76", fill: "none", stroke: "var(--accent)", stroke_width: "1.4", stroke_dasharray: "3 5" }
                            }
                        }
                        div { class: "hero-graph-foot",
                            span { "12 Studio recipes · 147 procedural families · 36 curated gems · 20 simulations" }
                            button { onclick: move |_| ctx.navigate("#/studio/orbit"), "Open in Studio →" }
                        }
                    }
                }
            }

            section { class: "today",
                div { class: "today-copy",
                    div { class: "eyebrow", span { class: "dot pink" } "PROBLEM OF THE DAY · {potd_topic.to_uppercase()} · ~{potd_min} MIN" }
                    h2 { "{potd.title}" }
                    RichText { text: potd.prompt.clone() }
                }
                div { class: "today-actions",
                    button {
                        class: "btn btn-primary btn-lg",
                        onclick: move |_| {
                            let session = QuizSession {
                                title: "Problem of the Day".into(),
                                mode: format!("potd:{potd_slug_click}"),
                                topic: "curated".into(),
                                level: 2,
                                seed: day_click.clone(),
                                tasks: vec![potd_for_click.clone()],
                                timer_seconds: None,
                                retry_hash: Some("#/practice/quiz".into()),
                                notice: Some("Hand-picked gem · hints, slip diagnosis, worked solution".into()),
                            };
                            ctx.set_quiz_play(Some(session));
                            ctx.navigate("#/practice/quiz/play");
                        },
                        "Solve today's problem →"
                    }
                    button {
                        class: "quiet-link",
                        onclick: move |_| { ctx.set_quiz_topic("curated"); ctx.navigate("#/practice/quiz"); },
                        "All 36 interesting problems"
                    }
                }
            }

            section { class: "study-grid",
                button { class: "study-card", style: "--sc:#3B63F6;",
                    onclick: move |_| ctx.navigate("#/practice/quiz"),
                    div { class: "sc-top", span { class: "sc-ico", "⇄" } span { class: "sc-tag", "AUTO QUIZ" } }
                    strong { "Fresh practice, every time." }
                    small { "Pick a topic or mix everything. Hints and slip diagnoses adapt to every YAML-generated variant." }
                    span { class: "sc-foot", "Build a set →" }
                }
                button { class: "study-card", style: "--sc:#7A54E8;",
                    onclick: move |_| ctx.navigate("#/calculus"),
                    div { class: "sc-top", span { class: "sc-ico", "∫" } span { class: "sc-tag", "CALCULUS COURSE" } }
                    strong { "Limits to differential equations." }
                    small { "Seven units with animated lessons, adaptive practice, unit tests and a final. {unit_passed}/7 unit tests passed." }
                    span { class: "sc-foot", "Open the course →" }
                }
                button { class: "study-card", style: "--sc:#0E9E7B;",
                    onclick: move |_| ctx.navigate("#/practice/paths"),
                    div { class: "sc-top", span { class: "sc-ico", "◎" } span { class: "sc-tag", "GUIDED PATHS" } }
                    strong { "One idea at a time." }
                    small { "{paths_meta}" }
                    span { class: "sc-foot", "{path_done}/{path_total} steps done · Open paths →" }
                }
            }

            section { class: "explore-grid",
                button { class: "explore-card", style: "--ec:#7A54E8;", onclick: move |_| ctx.navigate("#/labs"),
                    span { class: "ex-ico", "◎" }
                    span { class: "ex-copy", strong { "Interactive labs" } small { "{lab_meta}" } }
                    span { class: "ex-arrow", "↗" }
                }
                button { class: "explore-card", style: "--ec:#E29212;", onclick: move |_| ctx.navigate("#/marathons"),
                    span { class: "ex-ico", "⚡" }
                    span { class: "ex-copy", strong { "Marathon arena" } small { "9 timed blitz modes · adaptive tiers · YAML API" } }
                    span { class: "ex-arrow", "↗" }
                }
                button { class: "explore-card", style: "--ec:#C0266D;", onclick: move |_| ctx.navigate("#/exams"),
                    span { class: "ex-ico", "★" }
                    span { class: "ex-copy", strong { "Exam hall" } small { "7 papers · 56 questions · instant YAML reports" } }
                    span { class: "ex-arrow", "↗" }
                }
                button { class: "explore-card", style: "--ec:#0E9E7B;", onclick: move |_| ctx.navigate("#/polymath"),
                    span { class: "ex-ico", "◈" }
                    span { class: "ex-copy", strong { "Polymath STEM studio" } small { "7 worlds · 14 explorations · 3 real datasets" } }
                    span { class: "ex-arrow", "↗" }
                }
                button { class: "explore-card", style: "--ec:#3B63F6;", onclick: move |_| ctx.navigate("#/simulations"),
                    span { class: "ex-ico", "⚛" }
                    span { class: "ex-copy", strong { "STEM simulations" } small { "21 live KINETICA models in pure Rust" } }
                    span { class: "ex-arrow", "↗" }
                }
            }

            section { class: "trainers-section",
                div { class: "section-head",
                    div {
                        div { class: "eyebrow", "TRAINING GROUNDS" }
                        h2 { "Quick visual drills." }
                    }
                    div { class: "section-note", "6 skills · YAML task sets" }
                }
                div { class: "trainer-grid",
                    for t in data::trainers().iter() {
                        {
                            let mode = t.mode.clone();
                            let solved = save.mode_solved(&t.mode);
                            rsx! {
                                button {
                                    class: "trainer-card",
                                    style: "--tc:{t.color};",
                                    onclick: move |_| ctx.navigate(&format!("#/practice/{mode}")),
                                    div { class: "tr-top",
                                        span { class: "tr-ico", "{t.icon.chars().next().unwrap_or('◆')}" }
                                        span { class: "tr-tag", "{t.tag.to_uppercase()}" }
                                    }
                                    strong { "{t.title}" }
                                    small { "{t.desc}" }
                                    div { class: "tr-foot",
                                        span { "{t.meta}" }
                                        span { class: "tr-solved", if solved > 0 { "{solved} solved" } else { "New" } }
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

fn lab_note(solved: u64) -> String {
    if solved > 0 {
        format!(" · {solved} solved")
    } else {
        String::new()
    }
}
