//! Polymath product surfaces: Home, Explore, World, Paths, Atlas, Notes.

use super::progress::{spark_for_today, today_key, yesterday_key};
use super::scenes::common::{self, with_alpha};
use super::ui::{fmt, icon_svg, Formula, InlineRich, Rich};
use super::{hash_for, PmCtx, PmModal};
use dioxus::prelude::*;
use mathnx_content::polymath::{
    all_concepts, concepts_of_lesson, learning_notes, lesson as poly_lesson, lessons,
    lessons_of_world, paths, sources, world as poly_world, worlds, Concept, Lesson, World,
};

fn discipline(id: &str) -> &'static str {
    match id {
        "math" => "Mathematical",
        "physics" | "chemistry" | "biology" => "Natural",
        "cs" | "data" => "Computational",
        "engineering" => "Applied",
        _ => "",
    }
}

struct LessonState {
    label: String,
    cls: &'static str,
    pct: u32,
}

fn lesson_state(progress: &super::progress::ProgressData, lesson: &Lesson) -> LessonState {
    let pct = (progress.lesson_progress(&lesson.id, lesson.steps.len()) * 100.0).round() as u32;
    if let Some(rec) = progress.lesson_record(&lesson.id) {
        if rec.completed {
            return LessonState {
                label: "Explored".into(),
                cls: "is-done",
                pct: 100,
            };
        }
        if pct > 0 || rec.steps.iter().any(|v| *v) {
            return LessonState {
                label: format!("Continue · {pct}%"),
                cls: "is-progress",
                pct,
            };
        }
    }
    LessonState {
        label: "Start".into(),
        cls: "",
        pct: 0,
    }
}

fn world_pct(progress: &super::progress::ProgressData, world: &World) -> u32 {
    let list = lessons_of_world(&world.id);
    (progress.world_progress(&list) * 100.0).round() as u32
}

#[component]
pub fn Footer() -> Element {
    let ctx = use_context::<PmCtx>();
    rsx! {
        footer { class: "site-foot",
            div { class: "site-foot-brand",
                span { dangerous_inner_html: "{icon_svg(\"spark\", 15)}" }
                " Polymath"
            }
            div { class: "site-foot-note",
                "An interactive STEM studio · real NASA, NOAA & periodic-table data · progress stays in this browser · "
                button {
                    class: "quiet-link",
                    r#type: "button",
                    onclick: move |_| ctx.open_modal(PmModal::About),
                    "sources & learning design"
                }
            }
        }
    }
}

#[component]
fn SparkCard() -> Element {
    let ctx = use_context::<PmCtx>();
    let spark = spark_for_today();
    let world = poly_world(&spark.world).cloned();
    let today = today_key();
    let yesterday = yesterday_key();
    let progress = ctx.progress.read().clone();
    let done = progress
        .spark_record(&today)
        .map(|s| s.done)
        .unwrap_or(false);
    let mut wrong_choices = use_signal(Vec::<usize>::new);
    let mut wrong_feedback = use_signal(|| Option::<(usize, String)>::None);
    let accent = world
        .as_ref()
        .map(|w| w.accent.clone())
        .unwrap_or_else(|| "#F2C14E".into());
    let glyph = world
        .as_ref()
        .map(|w| w.glyph.clone())
        .unwrap_or_else(|| "✦".into());
    let wname = world.as_ref().map(|w| w.name.clone()).unwrap_or_default();
    let lesson_title = poly_lesson(&spark.lesson_id)
        .map(|l| l.title.clone())
        .unwrap_or_default();
    let lesson_href = hash_for(&format!("lesson/{}", spark.lesson_id));
    let correct_idx = spark.options.iter().position(|o| o.correct).unwrap_or(0);
    let correct_feedback = spark
        .options
        .get(correct_idx)
        .map(|o| o.feedback.clone().unwrap_or_default())
        .unwrap_or_default();

    if done {
        return rsx! {
            div { class: "spark-card", style: "--accent:{accent};",
                div { class: "spark-meta",
                    span { class: "spark-world", "{glyph} {wname}" }
                    span { class: "spark-done",
                        span { dangerous_inner_html: "{icon_svg(\"check\", 14)}" }
                        " Completed today"
                    }
                }
                div { class: "spark-q", Rich { text: spark.prompt.clone() } }
                div { class: "spark-options",
                    for (i, o) in spark.options.iter().enumerate() {
                        div {
                            class: if o.correct { "spark-opt is-correct" } else { "spark-opt is-muted" },
                            span { class: "option-key", "{String::from_utf8_lossy(&[b'A' + i as u8])}" }
                            span { class: "rich", InlineRich { text: o.text.clone() } }
                        }
                    }
                }
                div { class: "answer-feedback is-ok",
                    strong {
                        span { dangerous_inner_html: "{icon_svg(\"check\", 15)}" }
                        " Correct"
                    }
                    " "
                    InlineRich { text: correct_feedback.clone() }
                }
                div { class: "spark-foot",
                    a { class: "btn btn-ghost btn-sm", href: "{lesson_href}",
                        "Explore the full idea · {lesson_title} →"
                    }
                }
            }
        };
    }

    let wrong_list = wrong_choices();
    rsx! {
        div { class: "spark-card", style: "--accent:{accent};",
            div { class: "spark-meta",
                span { class: "spark-world", "{glyph} {wname}" }
                span { class: "spark-xp",
                    span { dangerous_inner_html: "{icon_svg(\"bolt\", 13)}" }
                    " +15 XP"
                }
            }
            div { class: "spark-q", Rich { text: spark.prompt.clone() } }
            div { class: "spark-options",
                for (i, o) in spark.options.iter().enumerate() {
                    {
                        let is_wrong = wrong_list.contains(&i);
                        let cls = if is_wrong { "spark-opt is-wrong" } else { "spark-opt" };
                        let opt_text = o.text.clone();
                        let wrong_txt = o.wrong.clone().unwrap_or_default();
                        let correct = o.correct;
                        let today_c = today.clone();
                        let yesterday_c = yesterday.clone();
                        rsx! {
                            button {
                                r#type: "button",
                                class: "{cls}",
                                disabled: is_wrong,
                                onclick: move |_| {
                                    if correct {
                                        let gained = ctx.mutate(|p| {
                                            p.record_spark(&today_c, 15, &today_c, &yesterday_c, super::progress::now_ms())
                                        });
                                        if gained > 0 {
                                            ctx.notify(format!("Daily Spark complete · +{gained} XP"));
                                        }
                                    } else if !wrong_choices().contains(&i) {
                                        let mut v = wrong_choices();
                                        v.push(i);
                                        wrong_choices.set(v);
                                        wrong_feedback.set(Some((i, wrong_txt.clone())));
                                    }
                                },
                                span { class: "option-key", "{String::from_utf8_lossy(&[b'A' + i as u8])}" }
                                span { class: "rich", InlineRich { text: opt_text } }
                            }
                        }
                    }
                }
            }
            if let Some((_idx, txt)) = wrong_feedback() {
                div { class: "answer-feedback is-warn",
                    strong { "Not quite." }
                    " "
                    InlineRich { text: txt }
                }
            }
        }
    }
}

#[component]
fn HeroConstellation() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let ws = worlds();
    let mut points: Vec<(f64, f64)> = Vec::new();
    for i in 0..ws.len() {
        let ang =
            (i as f64 / ws.len() as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let x = 250.0 + ang.cos() * 185.0;
        let y = 215.0 + ang.sin() * 165.0;
        points.push((x, y));
    }
    let mut s = String::new();
    s.push_str("<defs><radialGradient id=\"heroGlow\" cx=\".5\" cy=\".5\" r=\".5\"><stop offset=\"0\" stop-color=\"rgba(38,57,65,.7)\"/><stop offset=\".55\" stop-color=\"rgba(18,29,34,.35)\"/><stop offset=\"1\" stop-color=\"rgba(9,14,17,0)\"/></radialGradient></defs>");
    s.push_str(&format!(
        "<rect width=\"500\" height=\"430\" fill=\"url(#heroGlow)\"/>"
    ));
    for i in 0..54 {
        let sx = ((i as f64 * 78.233).sin() * 43758.5453).fract().abs() * 500.0;
        let sy = ((i as f64 * 12.9898).sin() * 43758.5453).fract().abs() * 430.0;
        let r = if i % 7 == 0 { 1.3 } else { 0.8 };
        s.push_str(&common::circle(sx, sy, r, "rgba(230,240,234,.28)", "", 0.0));
    }
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let (ax, ay) = points[i];
            let (bx, by) = points[j];
            let d = ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt();
            if d < 280.0 {
                let alpha = 0.11 * (1.0 - d / 280.0) * 2.2;
                s.push_str(&common::line(
                    ax,
                    ay,
                    bx,
                    by,
                    &with_alpha(&ws[i].accent, alpha),
                    1.0,
                    None,
                ));
            }
        }
    }
    s.push_str(&common::circle(
        250.0,
        215.0,
        6.0,
        "rgba(244,239,228,.8)",
        "",
        0.0,
    ));
    for k in 0..3 {
        s.push_str(&common::circle(
            250.0,
            215.0,
            16.0 + k as f64 * 12.0,
            "none",
            "rgba(244,239,228,.07)",
            1.0,
        ));
    }
    for (i, w) in ws.iter().enumerate() {
        let (x, y) = points[i];
        s.push_str(&common::circle(
            x,
            y,
            36.0,
            &with_alpha(&w.accent, 0.22),
            "",
            0.0,
        ));
        s.push_str(&common::circle(x, y, 24.0, "#0E171B", &w.accent, 1.8));
        s.push_str(&common::svg_text(
            x,
            y + 1.0,
            &w.glyph,
            &w.accent,
            19.0,
            "middle",
            600,
            "Fraunces, Georgia, serif",
        ));
        let done = lessons_of_world(&w.id).iter().all(|l| {
            progress
                .lesson_record(&l.id)
                .map(|r| r.completed)
                .unwrap_or(false)
        });
        if done {
            s.push_str(&common::circle(
                x,
                y,
                29.0,
                "none",
                &with_alpha(&w.accent, 0.6),
                1.2,
            ));
        }
        let label_y = if y > 215.0 { y + 41.0 } else { y - 35.0 };
        s.push_str(&common::label_w(
            x,
            label_y,
            &w.name,
            "rgba(244,239,228,.82)",
            10.0,
            "middle",
            700,
        ));
    }
    let svg = format!(
        "<svg class=\"hero-canvas\" viewBox=\"0 0 500 430\" preserveAspectRatio=\"none\" xmlns=\"http://www.w3.org/2000/svg\" aria-hidden=\"true\">{s}</svg>"
    );
    let overlay: Vec<(String, String, String, String)> = ws
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let (x, y) = points[i];
            (
                hash_for(&format!("world/{}", w.id)),
                format!("{:.2}%", x / 500.0 * 100.0),
                format!("{:.2}%", y / 430.0 * 100.0),
                format!("Open {}", w.name),
            )
        })
        .collect();
    rsx! {
        div { class: "hero-stage",
            div { dangerous_inner_html: "{svg}" }
            div { class: "stage-tag",
                span { class: "live-dot" }
                "LIVE CONSTELLATION"
            }
            div { class: "hero-hint", "Click a world node to enter it" }
            for (href, left, top, aria) in overlay {
                a {
                    class: "hero-node-hit",
                    href: "{href}",
                    style: "left:{left};top:{top};",
                    aria_label: "{aria}",
                }
            }
        }
    }
}

#[component]
pub fn HomeView() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let all_ids: Vec<String> = lessons().iter().map(|l| l.id.clone()).collect();
    let done_lessons = progress.completed_lesson_ids().len();
    let resume_id = progress
        .resume_lesson_id(&all_ids)
        .unwrap_or_else(|| all_ids[0].clone());
    let resume_lesson = poly_lesson(&resume_id).unwrap_or(&lessons()[0]);
    let resume_completed = progress
        .lesson_record(&resume_id)
        .map(|r| r.completed)
        .unwrap_or(false);
    let started = progress.total_steps_done() > 0;
    let resume_cta = if !started {
        format!("Begin with {}", resume_lesson.title)
    } else if resume_completed {
        format!("Replay · {}", resume_lesson.title)
    } else {
        format!("Continue · {}", resume_lesson.title)
    };
    let resume_href = hash_for(&format!("lesson/{}", resume_lesson.id));
    let concepts_done = all_concepts()
        .iter()
        .filter(|c| {
            progress
                .lesson_record(&c.lesson_id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .count();
    let today = today_key();
    let yesterday = yesterday_key();
    let streak = progress.current_streak(&today, &yesterday);
    let ws = worlds();
    let ps = paths();
    let steps_total = mathnx_content::polymath::total_steps();
    let lessons_total = lessons().len();
    let concepts_total_n = all_concepts().len();
    let sparks_total = mathnx_content::polymath::sparks().len();
    let hero_progress_line = format!("{done_lessons}/{lessons_total} explorations complete · {concepts_done}/{concepts_total_n} big ideas collected");
    let manifesto_line =
        format!("{concepts_total_n} big ideas · {sparks_total} interleaved daily sparks");

    rsx! {
        div { class: "home-page",
            section { class: "hero",
                div { class: "hero-grid",
                    div { class: "hero-copy",
                        div { class: "eyebrow light",
                            span { class: "live-dot" }
                            "POLYMATH · INTERACTIVE STEM STUDIO"
                        }
                        h1 { "Learn the universe" br { em { "by turning its dials." } } }
                        p { class: "hero-lede",
                            "Seven worlds. Fourteen hands-on explorations. Real data, living simulations, and the big ideas that connect calculus to climate, atoms to algorithms."
                        }
                        div { class: "hero-actions",
                            a { class: "btn btn-primary btn-lg", href: "{resume_href}",
                                span { dangerous_inner_html: "{icon_svg(\"play\", 15)}" }
                                span { "{resume_cta}" }
                            }
                            a { class: "btn btn-ghost-light btn-lg", href: "{hash_for(\"explore\")}",
                                "Explore all worlds →"
                            }
                        }
                        div { class: "hero-stats",
                            div { strong { "{ws.len()}" } span { "worlds" } }
                            div { strong { "{lessons_total}" } span { "explorations" } }
                            div { strong { "{steps_total}" } span { "interactive steps" } }
                            div { strong { "3" } span { "real datasets" } }
                        }
                        if started {
                            div { class: "hero-progress-chip",
                                span { dangerous_inner_html: "{icon_svg(\"chart\", 15)}" }
                                span { "{hero_progress_line}" }
                            }
                        }
                    }
                    div { class: "hero-visual",
                        HeroConstellation {}
                    }
                }
            }

            section { class: "section spark-section", id: "pm-spark",
                div { class: "section-heading",
                    div {
                        div { class: "eyebrow", "TODAY'S SPARK" }
                        h2 { "One question. " em { "Every world is fair game." } }
                    }
                    div { class: "spark-streak",
                        span { dangerous_inner_html: "{icon_svg(\"flame\", 16)}" }
                        strong { " {streak} day streak" }
                    }
                }
                SparkCard {}
            }

            section { class: "section",
                div { class: "section-heading",
                    div {
                        div { class: "eyebrow", "THE MAP" }
                        h2 { "Seven worlds to " em { "wander." } }
                    }
                    a { class: "text-link", href: "{hash_for(\"explore\")}", "Explore the full curriculum →" }
                }
                div { class: "world-grid",
                    for w in ws.iter() {
                        {
                            let pct = world_pct(&progress, w);
                            let wl = lessons_of_world(&w.id);
                            let done = wl.iter().filter(|l| progress.lesson_record(&l.id).map(|r| r.completed).unwrap_or(false)).count();
                            let href = hash_for(&format!("world/{}", w.id));
                            let order = format!("{:02}", w.order);
                            let status = if done == wl.len() {
                                format!("✓ World explored")
                            } else if done > 0 {
                                format!("{done} of {} explored", wl.len())
                            } else if pct > 0 {
                                format!("In progress · {pct}%")
                            } else {
                                "Open world".to_string()
                            };
                            rsx! {
                                article { class: "world-card", style: "--accent:{w.accent};--accent2:{w.accent2};",
                                    a { class: "world-card-hit", href: "{href}", aria_label: "Open {w.name}" }
                                    div { class: "world-card-top",
                                        span { class: "world-glyph", "{w.glyph}" }
                                        span { class: "world-order", "{order}" }
                                    }
                                    div { class: "eyebrow", "{w.eyebrow}" }
                                    h3 { "{w.name}" }
                                    p { "{w.tagline}" }
                                    div { class: "world-card-foot",
                                        div { class: "world-card-meta",
                                            span { "{wl.len()} explorations" }
                                            span { "{pct}%" }
                                        }
                                        div { class: "mini-progress", i { style: "width:{pct}%;" } }
                                        div { class: "world-card-status", "{status} →" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section { class: "section",
                div { class: "section-heading",
                    div {
                        div { class: "eyebrow", "CONNECTIONS ARE THE POINT" }
                        h2 { "Follow a thread across " em { "boundaries." } }
                    }
                    a { class: "text-link", href: "{hash_for(\"paths\")}", "All constellations →" }
                }
                div { class: "home-paths",
                    for p in ps.iter().take(2) {
                        { path_mini(&progress, p) }
                    }
                }
            }

            section { class: "section home-manifesto",
                div { class: "eyebrow", "HOW THIS WORKS" }
                div { class: "manifesto-grid",
                    for n in learning_notes().iter() {
                        div { class: "manifesto-item",
                            strong { "{n.label}" }
                            p { "{n.text}" }
                        }
                    }
                }
                div { class: "home-manifesto-foot",
                    span {
                        span { dangerous_inner_html: "{icon_svg(\"book\", 15)}" }
                        " {manifesto_line}"
                    }
                    a { class: "text-link", href: "{hash_for(\"notes\")}", "Open field notes →" }
                }
            }
            Footer {}
        }
    }
}

fn path_mini(
    progress: &super::progress::ProgressData,
    p: &mathnx_content::polymath::LearningPath,
) -> Element {
    let done = p
        .lessons
        .iter()
        .filter(|id| {
            progress
                .lesson_record(id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .count();
    let pct = if p.lessons.is_empty() {
        0
    } else {
        (done * 100 / p.lessons.len()) as u32
    };
    let next_id = p
        .lessons
        .iter()
        .find(|id| {
            !progress
                .lesson_record(id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .cloned()
        .unwrap_or_else(|| p.lessons.first().cloned().unwrap_or_default());
    let next_l = poly_lesson(&next_id);
    let next_title = next_l.map(|l| l.title.clone()).unwrap_or_default();
    let next_href = hash_for(&format!("lesson/{}", next_id));
    let plen = p.lessons.len();
    let mut nodes: Vec<(String, String, String, bool, bool)> = Vec::new();
    for (i, id) in p.lessons.iter().enumerate() {
        if let Some(l) = poly_lesson(id) {
            let w = poly_world(&l.world);
            let accent = w.map(|x| x.accent.clone()).unwrap_or_default();
            let dn = progress
                .lesson_record(id)
                .map(|r| r.completed)
                .unwrap_or(false);
            nodes.push((
                format!("{:02}", i + 1),
                l.title.clone(),
                accent,
                dn,
                id == &next_id,
            ));
        }
    }
    rsx! {
        article { class: "path-mini", style: format!("--pc:{};", p.color),
            div { class: "eyebrow", "{p.eyebrow}" }
            h3 { "{p.title}" }
            p { "{p.blurb}" }
            div { class: "path-mini-chain",
                for (num, title, accent, dn, is_next) in nodes {
                    {
                        let node_cls = if dn { "mini-node is-done" } else if is_next { "mini-node is-next" } else { "mini-node" };
                        rsx! {
                            span {
                                class: "{node_cls}",
                                style: "--nc:{accent};",
                                title: "{title}",
                                "{num}"
                            }
                            i { class: "mini-link" }
                        }
                    }
                }
            }
            div { class: "path-mini-foot",
                span { "{done}/{plen} explored" }
                div { class: "mini-progress", i { style: "width:{pct}%;" } }
                a { class: "text-link", href: "{next_href}",
                    if done > 0 { "Continue" } else { "Start path" }
                    " with {next_title} →"
                }
            }
        }
    }
}

#[component]
pub fn ExploreView() -> Element {
    let ctx = use_context::<PmCtx>();
    let mut filter = use_signal(|| "All".to_string());
    let progress = ctx.progress.read().clone();
    let categories = ["All", "Mathematical", "Natural", "Computational", "Applied"];
    let current = filter();
    let lessons_n = lessons().len();
    let steps_n = mathnx_content::polymath::total_steps();
    let concepts_n = all_concepts().len();
    let list: Vec<&World> = worlds()
        .iter()
        .filter(|w| current == "All" || discipline(&w.id) == current)
        .collect();

    rsx! {
        div { class: "page explore-page",
            header { class: "page-head",
                div {
                    div { class: "eyebrow", "THE CURRICULUM" }
                    h1 { "Seven worlds. " em { "One way of thinking." } }
                    p { "Start anywhere. Each exploration is a short, hands-on sequence: manipulate a working model, make a prediction, get immediate feedback, then keep the big idea." }
                }
                div { class: "page-head-stats",
                    div { strong { "{lessons_n}" } span { "explorations" } }
                    div { strong { "{steps_n}" } span { "interactive steps" } }
                    div { strong { "{concepts_n}" } span { "big ideas" } }
                }
            }
            div { class: "filter-row", role: "group", aria_label: "Filter worlds",
                for c in categories {
                    button {
                        r#type: "button",
                        class: if c == current { "filter-chip is-active" } else { "filter-chip" },
                        onclick: move |_| filter.set(c.to_string()),
                        "{c}"
                    }
                }
            }
            div { class: "explore-list",
                for w in list {
                    {
                        let pct = world_pct(&progress, w);
                        let wl = lessons_of_world(&w.id);
                        let world_href = hash_for(&format!("world/{}", w.id));
                        let disc = discipline(&w.id);
                        let wlen = wl.len();
                        rsx! {
                            article { class: "world-row", style: "--accent:{w.accent};--accent2:{w.accent2};",
                                div { class: "world-row-mark",
                                    span { class: "world-glyph xl", "{w.glyph}" }
                                    div { class: "eyebrow", "{w.eyebrow}" }
                                    h2 { "{w.name}" }
                                    p { "{w.blurb}" }
                                    div { class: "world-row-outcomes",
                                        for o in w.outcomes.iter() {
                                            span {
                                                span { dangerous_inner_html: "{icon_svg(\"check\", 13)}" }
                                                " "
                                                InlineRich { text: o.clone() }
                                            }
                                        }
                                    }
                                    div { class: "world-row-progress",
                                        div { class: "mini-progress", i { style: "width:{pct}%;" } }
                                        span { "{pct}% explored" }
                                    }
                                }
                                div { class: "world-row-lessons",
                                    for l in wl.iter() {
                                        {
                                            let st = lesson_state(&progress, l);
                                            let href = hash_for(&format!("lesson/{}", l.id));
                                            let num = format!("{:02}", l.order);
                                            let sub = format!("{} · {} min", l.subtitle, l.minutes);
                                            rsx! {
                                                a { class: "lesson-row", href: "{href}",
                                                    span { class: "lesson-row-num", "{num}" }
                                                    span { class: "lesson-row-copy",
                                                        strong { "{l.title}" }
                                                        small { "{sub}" }
                                                    }
                                                    span { class: "lesson-row-status {st.cls}", "{st.label}" }
                                                    span { "›" }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "world-row-foot",
                                        a { class: "btn btn-ghost btn-sm", href: "{world_href}", "World overview →" }
                                        span { class: "muted mono", "{disc} · {wlen} explorations" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Footer {}
        }
    }
}

#[component]
pub fn WorldView(id: String) -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let Some(world) = poly_world(&id).cloned() else {
        return rsx! {
            div { class: "page",
                div { class: "empty-state",
                    h2 { "World not found" }
                    a { class: "btn btn-primary", href: "{hash_for(\"explore\")}", "Explore worlds" }
                }
            }
        };
    };
    let wl = lessons_of_world(&world.id);
    let pct = world_pct(&progress, &world);
    let next_l = wl
        .iter()
        .find(|l| {
            !progress
                .lesson_record(&l.id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .copied()
        .unwrap_or(wl[0]);
    let next_rec = progress.lesson_record(&next_l.id);
    let next_action = if next_rec.map(|r| r.completed).unwrap_or(false) {
        "Replay"
    } else if next_rec
        .map(|r| r.steps.iter().any(|v| *v))
        .unwrap_or(false)
    {
        "Continue"
    } else {
        "Begin"
    };
    let next_href = hash_for(&format!("lesson/{}", next_l.id));
    let concepts: Vec<Concept> = wl.iter().flat_map(|l| concepts_of_lesson(l)).collect();
    let related_paths: Vec<&mathnx_content::polymath::LearningPath> = paths()
        .iter()
        .filter(|p| {
            p.lessons
                .iter()
                .filter_map(|lid| poly_lesson(lid))
                .any(|l| l.world == world.id)
        })
        .collect();
    let hero_outcomes = world.outcomes.clone();
    let wl_len = wl.len();

    rsx! {
        div { class: "page world-page", style: "--accent:{world.accent};--accent2:{world.accent2};",
            div { class: "world-hero",
                div { class: "world-hero-bg", aria_hidden: "true", span { "{world.glyph}" } }
                div { class: "world-hero-copy",
                    a { class: "back-link", href: "{hash_for(\"explore\")}", "← All worlds" }
                    div { class: "eyebrow", span { class: "dot" } "{world.eyebrow}" }
                    h1 { "{world.name}" }
                    p { class: "world-tagline", "{world.tagline}" }
                    p { class: "world-blurb", "{world.blurb}" }
                    div { class: "world-hero-actions",
                        a { class: "btn btn-primary btn-lg", href: "{next_href}",
                            "▶ {next_action} · {next_l.title}"
                        }
                        div { class: "world-progress-ring", style: format!("--pct:{pct}%;"),
                            span { "{pct}%" }
                        }
                    }
                }
                div { class: "world-hero-side",
                    div { class: "eyebrow light", "WHAT YOU'LL LEARN" }
                    for o in hero_outcomes.iter() {
                        div { class: "outcome-item",
                            span { dangerous_inner_html: "{icon_svg(\"check\", 14)}" }
                            span { InlineRich { text: o.clone() } }
                        }
                    }
                }
            }

            section { class: "world-lessons-section",
                div { class: "section-heading",
                    div {
                        div { class: "eyebrow", "EXPLORATIONS" }
                        h2 { "{wl_len} hands-on journeys" }
                    }
                }
                div { class: "world-lessons-list",
                    for l in wl.iter() {
                        {
                            let st = lesson_state(&progress, l);
                            let href = hash_for(&format!("lesson/{}", l.id));
                            let num = format!("{:02}", l.order);
                            let action = if st.cls == "is-done" { "Replay" } else if st.cls == "is-progress" { "Continue" } else { "Start" };
                            rsx! {
                                article { class: "world-lesson-card",
                                    div { class: "wlc-num", "{num}" }
                                    div { class: "wlc-copy",
                                        div { class: "wlc-meta",
                                            span { "{l.level}" }
                                            span { "{l.minutes} min" }
                                            span { "{l.steps.len()} interactive steps" }
                                        }
                                        h3 { "{l.title}" }
                                        p { class: "wlc-sub", "{l.subtitle}" }
                                        p { class: "wlc-hook", "{l.hook}" }
                                        div { class: "wlc-outcomes",
                                            for o in l.outcomes.iter() {
                                                span { InlineRich { text: o.clone() } }
                                            }
                                        }
                                    }
                                    div { class: "wlc-side",
                                        div { class: "mini-progress", i { style: format!("width:{}%;", st.pct) } }
                                        span { class: "wlc-status {st.cls}", "{st.label}" }
                                        a { class: if st.cls == "is-done" { "btn btn-ghost" } else { "btn btn-primary" }, href: "{href}",
                                            "{action} →"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section { class: "world-extra-grid",
                div { class: "panel world-ideas-panel",
                    div { class: "eyebrow", "BIG IDEAS IN THIS WORLD" }
                    div { class: "world-ideas-list",
                        for c in concepts.iter() {
                            {
                                let got = progress.lesson_record(&c.lesson_id).map(|r| r.completed).unwrap_or(false);
                                let href = hash_for(&format!("lesson/{}", c.lesson_id));
                                let in_title = poly_lesson(&c.lesson_id).map(|l| l.title.clone()).unwrap_or_default();
                                rsx! {
                                    a { class: "idea-row", href: "{href}",
                                        div { strong { "{c.label}" } span { "{c.text}" } }
                                        if got {
                                            span { class: "idea-status is-collected", "✓ collected" }
                                        } else {
                                            span { class: "idea-status", "in {in_title}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "panel world-paths-panel",
                    div { class: "eyebrow", "CONNECTIONS" }
                    p { class: "muted", "This world shows up in these cross-disciplinary constellations." }
                    for p in related_paths.iter() {
                        {
                            let href = hash_for("paths");
                            rsx! {
                                a { class: "path-link-row", href: "{href}", style: format!("--pc:{};", p.color),
                                    span { class: "dot" }
                                    div { strong { "{p.title}" } small { "{p.eyebrow}" } }
                                    span { "›" }
                                }
                            }
                        }
                    }
                    a { class: "btn btn-ghost btn-sm", href: "{hash_for(\"atlas\")}", "Open concept atlas →" }
                }
            }
            Footer {}
        }
    }
}

#[component]
pub fn PathsView() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let ps = paths();
    let total_linked: usize = ps.iter().map(|p| p.lessons.len()).sum();
    rsx! {
        div { class: "page paths-page",
            header { class: "page-head",
                div {
                    div { class: "eyebrow", "POLYMATHS · GUIDED CONSTELLATIONS" }
                    h1 { "Follow a thread " em { "across worlds." } }
                    p { "A polymath connects what specialists keep apart. Each constellation strings lessons from different disciplines into one story — follow it in order, or hop anywhere along the chain." }
                }
                div { class: "page-head-stats",
                    div { strong { "{ps.len()}" } span { "constellations" } }
                    div { strong { "{total_linked}" } span { "linked steps" } }
                }
            }
            div { class: "paths-list",
                for p in ps.iter() {
                    {
                        let done = p.lessons.iter().filter(|id| progress.lesson_record(id).map(|r| r.completed).unwrap_or(false)).count();
                        let pct = if p.lessons.is_empty() { 0 } else { (done * 100 / p.lessons.len()) as u32 };
                        let next_id = p.lessons.iter().find(|id| !progress.lesson_record(id).map(|r| r.completed).unwrap_or(false)).cloned().unwrap_or_else(|| p.lessons.first().cloned().unwrap_or_default());
                        let next_l = poly_lesson(&next_id);
                        let next_title = next_l.map(|l| l.title.clone()).unwrap_or_default();
                        let next_href = hash_for(&format!("lesson/{}", next_id));
                        let plen = p.lessons.len();
                        rsx! {
                            article { class: "path-card", style: format!("--pc:{};", p.color),
                                div { class: "path-card-head",
                                    div {
                                        div { class: "eyebrow", "{p.eyebrow}" }
                                        h2 { "{p.title}" }
                                        p { "{p.blurb}" }
                                    }
                                    div { class: "path-progress-box",
                                        div { class: "mini-progress big", i { style: "width:{pct}%;" } }
                                        span { "{done}/{plen} explored · {pct}%" }
                                    }
                                }
                                div { class: "path-chain",
                                    for (i, lid) in p.lessons.iter().enumerate() {
                                        {
                                            if let Some(l) = poly_lesson(lid) {
                                                let w = poly_world(&l.world);
                                                let accent = w.map(|x| x.accent.clone()).unwrap_or_default();
                                                let wname = w.map(|x| x.name.clone()).unwrap_or_default();
                                                let glyph = w.map(|x| x.glyph.clone()).unwrap_or_default();
                                                let dn = progress.lesson_record(lid).map(|r| r.completed).unwrap_or(false);
                                                let is_next = lid == &next_id;
                                                let st = lesson_state(&progress, l);
                                                let href = hash_for(&format!("lesson/{}", lid));
                                                let num = format!("{:02}", i + 1);
                                                let link_cls = if dn { "chain-link is-done" } else { "chain-link" };
                                                let node_cls = if dn { "chain-node is-done" } else if is_next { "chain-node is-next" } else { "chain-node" };
                                                rsx! {
                                                    if i > 0 {
                                                        span { class: "{link_cls}" }
                                                    }
                                                    a {
                                                        class: "{node_cls}",
                                                        href: "{href}",
                                                        style: "--nc:{accent};",
                                                        title: "Open {l.title}",
                                                        span { class: "chain-dot", if dn { "✓" } else { "{num}" } }
                                                        span { class: "chain-world", "{glyph} {wname}" }
                                                        strong { "{l.title}" }
                                                        small { "{st.label}" }
                                                    }
                                                }
                                            } else {
                                                rsx! {}
                                            }
                                        }
                                    }
                                }
                                div { class: "path-card-foot",
                                    span { class: "outcome-line",
                                        span { dangerous_inner_html: "{icon_svg(\"target\", 15)}" }
                                        span { "{p.outcome}" }
                                    }
                                    a { class: "btn btn-primary", href: "{next_href}",
                                        if done > 0 { "Continue path" } else { "Start path" }
                                        " · {next_title} →"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Footer {}
        }
    }
}

#[component]
pub fn AtlasView() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let mut filter = use_signal(|| "all".to_string());
    let f = filter();
    let concepts: Vec<Concept> = all_concepts()
        .into_iter()
        .filter(|c| f == "all" || c.world == f)
        .collect();
    let collected = all_concepts()
        .iter()
        .filter(|c| {
            progress
                .lesson_record(&c.lesson_id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .count();
    let ws = worlds();
    let concepts_total = all_concepts().len();
    rsx! {
        div { class: "page atlas-page",
            header { class: "page-head",
                div {
                    div { class: "eyebrow", "THE ATLAS" }
                    h1 { "Big ideas, " em { "connected." } }
                    p { "Every exploration leaves behind a portable idea — a formula, a picture, a way of seeing. Collect them as you travel; use them as anchors for everything else." }
                }
                div { class: "page-head-stats",
                    div { strong { "{collected}/{concepts_total}" } span { "ideas collected" } }
                }
            }
            div { class: "filter-row", role: "group", aria_label: "Filter concepts by world",
                button {
                    r#type: "button",
                    class: if f == "all" { "filter-chip is-active" } else { "filter-chip" },
                    onclick: move |_| filter.set("all".into()),
                    "All worlds"
                }
                for w in ws.iter() {
                    button {
                        r#type: "button",
                        class: if f == w.id { "filter-chip is-active" } else { "filter-chip" },
                        style: format!("--fc:{};", w.accent),
                        onclick: {
                            let id = w.id.clone();
                            move |_| filter.set(id.clone())
                        },
                        "{w.glyph} {w.name}"
                    }
                }
            }
            div { class: "atlas-grid",
                for c in concepts.iter() {
                    {
                        let w = poly_world(&c.world);
                        let accent = w.map(|x| x.accent.clone()).unwrap_or_default();
                        let glyph = w.map(|x| x.glyph.clone()).unwrap_or_default();
                        let wname = w.map(|x| x.name.clone()).unwrap_or_default();
                        let got = progress.lesson_record(&c.lesson_id).map(|r| r.completed).unwrap_or(false);
                        let href = hash_for(&format!("lesson/{}", c.lesson_id));
                        let lesson_title = poly_lesson(&c.lesson_id).map(|l| l.title.clone()).unwrap_or_default();
                        rsx! {
                            a { class: if got { "atlas-card is-collected" } else { "atlas-card" }, href: "{href}", style: "--accent:{accent};",
                                div { class: "atlas-top",
                                    span { class: "atlas-glyph", "{glyph}" }
                                    span { class: "atlas-world", "{wname}" }
                                    span { class: "atlas-status", if got { "✓ collected" } else { "to discover" } }
                                }
                                h3 { "{c.label}" }
                                div { class: "atlas-formula", Formula { tex: c.formula.clone() } }
                                p { "{c.text}" }
                                div { class: "atlas-foot", "▤ {lesson_title}" }
                            }
                        }
                    }
                }
            }
            Footer {}
        }
    }
}

#[component]
pub fn NotesView() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let collected: Vec<Concept> = all_concepts()
        .into_iter()
        .filter(|c| {
            progress
                .lesson_record(&c.lesson_id)
                .map(|r| r.completed)
                .unwrap_or(false)
        })
        .collect();
    let lessons_done = progress.completed_lesson_ids().len();
    let xp = progress.xp;
    let concepts_total = all_concepts().len();
    let lessons_total = lessons().len();
    let yaml = super::progress::export_yaml(&progress);
    let copy_yaml = yaml.clone();
    let collected_n = collected.len();

    rsx! {
        div { class: "page notes-page",
            header { class: "page-head",
                div {
                    div { class: "eyebrow", "FIELD NOTES · OFFLINE & PRIVATE" }
                    h1 { "Your commonplace book of " em { "big ideas." } }
                    p { "Complete an exploration and its takeaway lands here: formula, intuition, and the one line worth remembering. Everything is stored locally in your browser as versioned YAML." }
                }
                div { class: "page-head-stats",
                    div { strong { "{collected_n}/{concepts_total}" } span { "ideas collected" } }
                    div { strong { "{lessons_done}/{lessons_total}" } span { "explorations" } }
                    div { strong { "{xp}" } span { "total XP" } }
                }
            }
            if collected.is_empty() {
                div { class: "empty-state panel",
                    div { class: "empty-glyph", span { dangerous_inner_html: "{icon_svg(\"book\", 28)}" } }
                    h2 { "Your notebook is waiting" }
                    p { "Finish any exploration and its big idea will appear here automatically." }
                    a { class: "btn btn-primary", href: "{hash_for(\"explore\")}", "Choose a world →" }
                }
            } else {
                div { class: "notes-grid",
                    for c in collected.iter() {
                        {
                            let w = poly_world(&c.world);
                            let accent = w.map(|x| x.accent.clone()).unwrap_or_default();
                            let glyph = w.map(|x| x.glyph.clone()).unwrap_or_default();
                            let wname = w.map(|x| x.name.clone()).unwrap_or_default();
                            let href = hash_for(&format!("lesson/{}", c.lesson_id));
                            let ltitle = poly_lesson(&c.lesson_id).map(|l| l.title.clone()).unwrap_or_default();
                            let date = progress
                                .lesson_record(&c.lesson_id)
                                .and_then(|r| r.completed_at)
                                .map(|_| "collected")
                                .unwrap_or("");
                            rsx! {
                                article { class: "note-entry", style: "--accent:{accent};",
                                    div { class: "note-entry-head",
                                        span { "{glyph} {wname}" }
                                        small { "{date}" }
                                    }
                                    h3 { "{c.label}" }
                                    div { class: "note-entry-formula", Formula { tex: c.formula.clone() } }
                                    p { "{c.text}" }
                                    if !c.remember.is_empty() {
                                        div { class: "note-entry-remember", "{c.remember}" }
                                    }
                                    a { class: "quiet-link", href: "{href}", "Revisit {ltitle} →" }
                                }
                            }
                        }
                    }
                }
            }

            section { class: "sources-section",
                div { class: "section-heading",
                    div {
                        div { class: "eyebrow", "PROVENANCE & SOURCES" }
                        h2 { "Where the data and ideas come from" }
                    }
                }
                for g in sources().iter() {
                    div { class: "source-group",
                        h3 { "{g.group}" }
                        div { class: "source-list",
                            for it in g.items.iter() {
                                {
                                    let is_url = it.url.starts_with("http");
                                    rsx! {
                                        div { class: "source-row",
                                            if is_url {
                                                a { href: "{it.url}", target: "_blank", rel: "noopener",
                                                    "{it.title} ↗"
                                                }
                                            } else {
                                                strong { "{it.title}" }
                                            }
                                            p { "{it.note}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section { class: "how-built",
                div { class: "panel",
                    div { class: "eyebrow", "LEARNING DESIGN" }
                    div { class: "how-grid",
                        for n in learning_notes().iter() {
                            div { strong { "{n.label}" } p { "{n.text}" } }
                        }
                    }
                }
                div { class: "panel",
                    div { class: "eyebrow", "ABOUT THIS BUILD" }
                    p { class: "muted", "Polymath is an original, zero-build-style browser studio rebuilt in pure Rust + Dioxus/WASM with canonical YAML content, hand-drawn SVG instruments, self-hosted fonts and a versioned local YAML progress envelope. No account, no tracking, no network calls at runtime — datasets are embedded from public sources above." }
                    div { class: "notes-actions",
                        button {
                            r#type: "button",
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| {
                                if super::progress::copy_text(&copy_yaml) {
                                    ctx.notify("Progress YAML copied to clipboard");
                                } else {
                                    ctx.notify("Clipboard unavailable");
                                }
                            },
                            "⧉ Copy progress YAML"
                        }
                        button {
                            r#type: "button",
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| ctx.open_modal(PmModal::Reset),
                            "↺ Reset local progress"
                        }
                    }
                    details { class: "pm-export-details",
                        summary { "Export progress YAML (schema v1)" }
                        pre { class: "pm-export-yaml", "{yaml}" }
                    }
                }
            }
            Footer {}
        }
    }
}

// Helper used in NotesView date label (kept simple, no timestamp formatting dep).
#[allow(dead_code)]
fn _fmt_helper(v: f64) -> String {
    fmt(v, 2)
}
