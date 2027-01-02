//! Calculus course: hub path, tight unit sheets, deep-dive library (18 full
//! lessons), course practice/test/final runners and inline quick checks.

use crate::animations::AnimationPlayer;
use crate::state::{fresh_seed, AppCtx};
use crate::ui::{AnswerEvent, InlineCheck, RichText, SessionResult, TaskRunner};
use dioxus::prelude::*;
use mathnx_content::data;
use mathnx_content::model::DeepLesson;
use mathnx_content::quiz::{generate_final_tasks, generate_unit_tasks, inline_check_tasks};

fn unit_templates(unit_id: &str) -> Vec<&'static mathnx_content::model::TaskTemplate> {
    data::templates()
        .iter()
        .filter(|t| t.unit.as_deref() == Some(unit_id))
        .collect()
}

#[component]
pub fn CalculusHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let units = data::calculus_units();
    let fin = &data::calculus_file().final_exam;
    let first_open = units
        .iter()
        .find(|u| !save.unit_test_passed(&u.id))
        .unwrap_or(&units[0]);
    let passed = units
        .iter()
        .filter(|u| save.unit_test_passed(&u.id))
        .count();
    let practice_solves: u64 = units.iter().map(|u| save.unit_save(&u.id).solved).sum();
    let deep_ids: Vec<String> = data::deep_lessons().iter().map(|l| l.id.clone()).collect();
    let (deep_done, deep_total) = save.deep_progress(&deep_ids);
    let complete = passed == units.len() && save.final_passed();
    let final_best_text = if save.course.final_exam.best_pct > 0 {
        format!("{}%", save.course.final_exam.best_pct)
    } else {
        "—".to_string()
    };
    let final_row_width = format!("width:{}%;", save.course.final_exam.best_pct);
    let continue_id = first_open.id.clone();
    let continue_label = if passed > 0 {
        "Continue"
    } else {
        "Start Unit 1"
    };
    let continue_title = first_open.title.clone();
    rsx! {
        div { class: "page calc-hub", style: "--uc:#7A54E8;",
            header { class: "quiet-head calc-quiet-head",
                div {
                    div { class: "eyebrow", span { class: "dot", style: "background:#7A54E8;" } "CALCULUS COURSE · YAML" }
                    h1 { "Calculus, " em { "start to final." } }
                    p { "Seven units: tight lessons, interactive animated explanations, fresh practice, unit tests and a timed final." }
                }
                div { class: "quiet-head-actions",
                    button { class: "btn btn-primary btn-lg", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", continue_id)),
                        "▷ {continue_label} " span { class: "btn-meta", "{continue_title}" }
                    }
                    button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/calculus/lessons"), "▤ Lesson library · 18" }
                    button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/calculus/final"), "★ Final exam" }
                }
            }
            div { class: "meta-strip",
                span { strong { "{passed}/7" } " units passed" }
                span { strong { "{practice_solves}" } " practice solves" }
                span { strong { "{deep_done}/{deep_total}" } " deep lessons" }
                span { strong { "{final_best_text}" } " final best" }
                if complete { span { class: "cert-pill", "★ Course complete — all unit tests + final passed" } }
            }
            section { class: "calc-path",
                for u in units.iter() {
                    {
                        let m = save.unit_mastery(&u.id);
                        let passed_u = save.unit_test_passed(&u.id);
                        let us = save.unit_save(&u.id);
                        let status = if passed_u { format!("Passed{}", if us.best_test_pct > 0 { format!(" · {}%", us.best_test_pct) } else { String::new() }) }
                            else if us.solved > 0 { format!("{} solved", us.solved) } else { "New".into() };
                        let pct = if passed_u { 100 } else { (m * 100.0).round() as u32 };
                        let id_lesson = u.id.clone();
                        let id_practice = u.id.clone();
                        let id_row = u.id.clone();
                        let num = format!("{:02}", u.n);
                        rsx! {
                            article { class: if passed_u { "calc-row is-passed" } else { "calc-row" }, style: "--uc:{u.color};",
                                span { class: "calc-row-num", "{num}" }
                                span { class: "calc-row-ico", "{u.icon.chars().next().unwrap_or('◆')}" }
                                div { class: "calc-row-copy",
                                    strong { "{u.title}" }
                                    small { "{u.blurb}" }
                                }
                                div { class: "calc-row-progress",
                                    span { class: "row-status", if passed_u { "✓ {status}" } else { "{status}" } }
                                    div { class: "bar", i { style: "width:{pct}%;" } }
                                }
                                div { class: "calc-row-actions",
                                    button { class: "btn btn-primary btn-sm", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", id_lesson)),
                                        if us.solved > 0 || passed_u { "Open →" } else { "Start →" }
                                    }
                                    button { class: "btn btn-ghost btn-sm", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/practice", id_practice)), "Practice" }
                                }
                                button { class: "row-hit", aria_label: "Open {u.title}", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", id_row)) }
                            }
                        }
                    }
                }
                article { class: "calc-row calc-row-final", style: "--uc:#C0266D;",
                    span { class: "calc-row-num", "★" }
                    span { class: "calc-row-ico", "★" }
                    div { class: "calc-row-copy",
                        strong { "{fin.title}" }
                        small { "{fin.minutes} min · 32 mixed questions · 70% to pass" }
                    }
                    div { class: "calc-row-progress",
                        span { class: "row-status", if save.final_passed() { "✓ Passed" } else if save.course.final_exam.best_pct > 0 { "Best {save.course.final_exam.best_pct}%" } else { "Not attempted" } }
                        div { class: "bar", i { style: "{final_row_width}" } }
                    }
                    div { class: "calc-row-actions",
                        button { class: "btn btn-primary btn-sm", onclick: move |_| ctx.navigate("#/calculus/final"), "Open final →" }
                    }
                }
            }
            section { class: "library-strip",
                div {
                    div { class: "eyebrow", "LESSON LIBRARY · 18 FULL LESSONS" }
                    strong { "Go deeper when you want the full story." }
                    span { "12 calculus deep dives + 6 beyond-calculus lessons, with worked examples and quick checks." }
                }
                div { class: "library-strip-side",
                    span { "{deep_done}/{deep_total} complete" }
                    button { class: "btn btn-dark btn-sm", onclick: move |_| ctx.navigate("#/calculus/lessons"), "Open library →" }
                }
            }
            footer { class: "source-note", "Data: " code { "data/courses/calculus_units.yaml" } " · " code { "data/tasks/templates.yaml" } }
        }
    }
}

#[component]
pub fn UnitLessonView(id: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let Some(unit) = data::calculus_unit(&id).cloned() else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "Unit not found" } button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/calculus"), "Course map" } } } };
    };
    let lesson = &unit.lesson;
    let passed = save.unit_test_passed(&unit.id);
    let mastery = save.unit_mastery(&unit.id);
    let us = save.unit_save(&unit.id);
    let pct = if passed {
        100
    } else {
        (mastery * 100.0).round() as u32
    };
    let weak: Vec<(String, u32)> = {
        let mut v: Vec<(String, u32)> = us
            .subtopics
            .iter()
            .filter(|(_, s)| s.misses > 0)
            .map(|(k, s)| (k.clone(), s.misses))
            .collect();
        v.sort_by_key(|a| std::cmp::Reverse(a.1));
        v.truncate(4);
        v
    };
    let gens = unit_templates(&unit.id);
    let unit_id_prev = data::calculus_units()
        .iter()
        .find(|u| u.n == unit.n - 1)
        .map(|u| u.id.clone());
    let unit_id_next = data::calculus_units()
        .iter()
        .find(|u| u.n == unit.n + 1)
        .map(|u| (u.id.clone(), u.n, u.title.clone()));
    let accent = unit.color.clone();
    let unit_num = format!("{:02}", unit.n);
    let unit_id_practice = unit.id.clone();
    let unit_id_test = unit.id.clone();
    let unit_id_progress = unit.id.clone();
    rsx! {
        div { class: "page calc-lesson", style: "--uc:{accent};",
            header { class: "lesson-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/calculus"), "← Course" }
                div { class: "lesson-id",
                    span { class: "lesson-badge", "UNIT {unit_num}" }
                    div {
                        div { class: "eyebrow", "CALCULUS COURSE" }
                        h1 { "{unit.title}" }
                    }
                }
                div { class: "lesson-progress",
                    div { class: "progress-line",
                        span { if passed { "Test passed · best {us.best_test_pct}%" } else if us.solved > 0 { "{us.solved} practice solves" } else { "New unit" } }
                        strong { "{pct}%" }
                    }
                    div { class: "bar", i { style: "width:{pct}%;" } }
                }
            }
            section { class: "lesson-hero quiet-hero",
                p { class: "lesson-lede", "{unit.blurb}" }
                div { class: "hero-actions",
                    button { class: "btn btn-primary btn-lg", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/practice", unit_id_practice)), "⚡ Practice " span { class: "btn-meta", "{gens.len()} families · 20 Q" } }
                    button { class: "btn btn-dark btn-lg", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/test", unit_id_test)), "◎ Unit test " span { class: "btn-meta", "24 Q · 70% to pass" } }
                }
                if !weak.is_empty() {
                    div { class: "weak-inline",
                        "Focus next: "
                        for (sub, miss) in weak.iter() {
                            span { "{sub} ×{miss}" }
                        }
                    }
                }
            }
            div { class: "lesson-layout",
                main { class: "lesson-main",
                    section { class: "panel",
                        div { class: "eyebrow", "THE BIG PICTURE" }
                        RichText { text: lesson.intro.clone() }
                    }
                    section { class: "panel",
                        div { class: "eyebrow", "CORE IDEAS" }
                        ol { class: "ideas-list",
                            for (i, idea) in lesson.big_ideas.iter().enumerate() {
                                li {
                                    span { class: "num", "{i + 1}" }
                                    RichText { text: idea.clone(), inline: true }
                                }
                            }
                        }
                    }
                    section { class: "panel",
                        div { class: "eyebrow", "WORKED EXAMPLE" }
                        h2 { "{lesson.example.title}" }
                        ol { class: "example-steps",
                            for (i, step) in lesson.example.steps.iter().enumerate() {
                                li {
                                    span { class: "num", "{i + 1}" }
                                    RichText { text: step.clone() }
                                }
                            }
                        }
                    }
                    for (i, anim) in lesson.animations.iter().enumerate() {
                        AnimationPlayer { key: "{anim}-{i}", id: anim.clone(), note: String::new() }
                    }
                    if !lesson.deep_dive_lessons.is_empty() {
                        section { class: "panel deep-links-panel",
                            div { class: "eyebrow", "DEEP DIVES FOR THIS UNIT" }
                            div { class: "deep-links",
                                for d_id in lesson.deep_dive_lessons.iter() {
                                    {
                                        let title = data::deep_lesson(d_id).map(|l| l.title.clone()).unwrap_or_else(|| d_id.clone());
                                        let nav_id = d_id.clone();
                                        rsx! {
                                            button { class: "deep-link", onclick: move |_| ctx.navigate(&format!("#/calculus/lessons/{}", nav_id)),
                                                "{title} →"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    section { class: "panel",
                        div { class: "eyebrow", "PITFALLS TO AVOID" }
                        div { class: "pitfalls",
                            for p in lesson.pitfalls.iter() {
                                div { class: "pitfall",
                                    span { class: "xmark", "✕" }
                                    RichText { text: p.clone(), inline: true }
                                }
                            }
                        }
                    }
                    nav { class: "lesson-nav",
                        if let Some(prev) = &unit_id_prev {
                            { let p = prev.clone(); rsx! { button { class: "btn btn-ghost", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", p)), "← Previous unit" } } }
                        } else { span {} }
                        if let Some((nid, n, ntitle)) = &unit_id_next {
                            { let nid = nid.clone(); let label = format!("Unit {n}: {ntitle} →"); rsx! { button { class: "btn btn-ghost", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", nid)), "{label}" } } }
                        } else {
                            button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/calculus/final"), "Capstone final →" }
                        }
                    }
                }
                aside { class: "lesson-side",
                    div { class: "side-card",
                        div { class: "eyebrow", "FORMULA SHEET" }
                        div { class: "formula-list",
                            for f in lesson.formulas.iter() {
                                div { class: "formula-line", RichText { text: f.clone(), inline: true } }
                            }
                        }
                    }
                    div { class: "side-card",
                        details { class: "gen-fold",
                            summary { "What you'll practice · {gens.len()} YAML templates" }
                            div { class: "gen-chips",
                                for g in gens.iter() {
                                    span { "{g.title}" }
                                }
                            }
                        }
                        div { class: "side-cta",
                            strong { "Ready to prove it?" }
                            span { "The unit test draws 24 fresh questions from all {gens.len()} families. 70% first-try passes the unit." }
                            button { class: "btn btn-primary btn-sm", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/test", unit_id_progress)), "Take the unit test →" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CourseRunnerView(unit: String, test: bool) -> Element {
    let ctx = use_context::<AppCtx>();
    let Some(meta) = data::calculus_unit(&unit).cloned() else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "Unit not found" } } } };
    };
    let seed0 = use_hook(fresh_seed);
    let count = if test { 24 } else { 20 };
    let mut seed = use_signal(|| seed0.clone());
    let mut tasks = use_signal(|| generate_unit_tasks(&unit, count, &seed0, test));
    let accent = meta.color.clone();
    let title = if test {
        format!("{} · Unit Test", meta.title)
    } else {
        format!("{} · Practice", meta.title)
    };
    let mode = if test {
        format!("course-test:{unit}")
    } else {
        format!("course:{unit}")
    };
    let unit_ans = unit.clone();
    let unit_retry = unit.clone();
    let unit_fin = unit.clone();
    let unit_back = unit.clone();
    let retry_label = if test {
        "Fresh unit test"
    } else {
        "New practice set"
    }
    .to_string();
    rsx! {
        TaskRunner {
            key: "{seed()}",
            tasks: tasks(),
            mode: mode.clone(),
            title,
            accent,
            back_label: "Unit lesson".to_string(),
            timer_seconds: if test { Some(40 * 60) } else { None },
            pass_mark: if test { Some(70) } else { None },
            retry_label: Some(retry_label),
            summary_note: Some(if test {
                "Timed unit test · fresh 24-question YAML paper every retake · 70% first-try to pass".into()
            } else {
                "Adaptive YAML practice · weak subtopics are tracked in your save".into()
            }),
            on_back: move |_| ctx.navigate(&format!("#/calculus/{}", unit_back)),
            on_retry: move |_| {
                let s = fresh_seed();
                seed.set(s.clone());
                tasks.set(generate_unit_tasks(&unit_retry, count, &s, test));
                ctx.notify(if test { "Fresh unit test generated" } else { "New practice set generated" });
            },
            on_answer: {
                let mode_ans = mode.clone();
                let unit_ans = unit_ans.clone();
                move |ev: AnswerEvent| {
                    let day = ctx.day.read().clone();
                    let m = mode_ans.clone();
                    let u = unit_ans.clone();
                    ctx.commit(|s| {
                        s.record_answer(&m, ev.correct, ev.xp, &day);
                        if !test && ev.correct {
                            s.record_practice(&u, &ev.subtopic, ev.first_try, ev.attempts, &day);
                        }
                    });
                }
            },
            on_finish: {
                let unit_fin = unit_fin.clone();
                move |res: SessionResult| {
                    let day = ctx.day.read().clone();
                    let u = unit_fin.clone();
                    ctx.commit(|s| {
                        s.record_session();
                        if test {
                            let pct = if res.total == 0 { 0 } else { ((res.first_try as u32) * 100 / res.total as u32).min(100) };
                            s.record_unit_test(&u, pct, res.first_try as u32, res.total as u32, &day);
                        }
                    });
                }
            },
        }
    }
}

#[component]
pub fn FinalOverviewView() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let fin = data::calculus_file().final_exam.clone();
    let units = data::calculus_units();
    let passed_units = units
        .iter()
        .filter(|u| save.unit_test_passed(&u.id))
        .count();
    let final_width = format!("width:{}%;", save.course.final_exam.best_pct);
    let final_best = if save.course.final_exam.best_pct > 0 {
        format!("{}%", save.course.final_exam.best_pct)
    } else {
        "—".to_string()
    };
    rsx! {
        div { class: "page final-page", style: "--uc:#C0266D;",
            header { class: "lesson-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/calculus"), "← Course" }
                div { class: "lesson-id",
                    span { class: "lesson-badge", "FINAL" }
                    div { div { class: "eyebrow", "CALCULUS COURSE · CAPSTONE" } h1 { "{fin.title}" } }
                }
                div { class: "lesson-progress",
                    div { class: "progress-line", span { "Best score" } strong { "{final_best}" } }
                    div { class: "bar", i { style: "{final_width}" } }
                }
            }
            section { class: "panel final-overview",
                div {
                    div { class: "eyebrow", "{fin.minutes} MINUTES · 32 QUESTIONS · 70% TO PASS" }
                    h2 { "One timed paper. " em { "All seven units." } }
                    p { "{fin.blurb} Two to three questions come from each unit at mixed difficulty; every attempt uses a fresh YAML seed. First-try score is the mark; hints keep tasks open and a second miss reveals the worked answer." }
                    div { class: "hero-actions",
                        button { class: "btn btn-primary btn-lg", onclick: move |_| ctx.navigate("#/calculus/final/test"), "★ Start final exam " span { class: "btn-meta", "{fin.minutes}:00 on the clock" } }
                        button { class: "btn btn-ghost", onclick: move |_| {
                            let open = units.iter().find(|u| !save.unit_test_passed(&u.id)).unwrap_or(&units[0]);
                            ctx.navigate(&format!("#/calculus/{}/practice", open.id));
                        }, "Practice a unit first" }
                    }
                }
                div { class: "checklist-card",
                    div { class: "eyebrow", "UNIT READINESS · {passed_units}/7 PASSED" }
                    for u in units.iter() {
                        {
                            let ok = save.unit_test_passed(&u.id);
                            let us = save.unit_save(&u.id);
                            let uid = u.id.clone();
                            let sub = if ok { format!("Unit test passed · {}%", us.best_test_pct) } else if us.solved > 0 { format!("{} solved · best test {}%", us.solved, us.best_test_pct) } else { "Not started yet".into() };
                            rsx! {
                                button { class: if ok { "check-row is-done" } else { "check-row" }, onclick: move |_| ctx.navigate(&format!("#/calculus/{}", uid)),
                                    span { class: "check-ico", if ok { "✓" } else { "{u.n}" } }
                                    span { class: "check-copy", strong { "{u.title}" } small { "{sub}" } }
                                    span { class: "chev", "›" }
                                }
                            }
                        }
                    }
                    p { class: "muted small", "Unit tests are recommended preparation, not a hard lock — the final draws from all units regardless." }
                }
            }
        }
    }
}

#[component]
pub fn FinalRunnerView() -> Element {
    let ctx = use_context::<AppCtx>();
    let fin = data::calculus_file().final_exam.clone();
    let seed0 = use_hook(fresh_seed);
    let mut seed = use_signal(|| seed0.clone());
    let mut tasks = use_signal(|| generate_final_tasks(&seed0));
    let title = fin.title.clone();
    rsx! {
        TaskRunner {
            key: "{seed()}",
            tasks: tasks(),
            mode: "course-final".to_string(),
            title,
            accent: "#C0266D".to_string(),
            back_label: "Final overview".to_string(),
            timer_seconds: Some(fin.minutes * 60),
            pass_mark: Some(70),
            retry_label: Some("Retake final · fresh seed".to_string()),
            summary_note: Some("Comprehensive timed final · 32 mixed YAML questions · 70% first-try to pass".into()),
            on_back: move |_| ctx.navigate("#/calculus/final"),
            on_retry: move |_| {
                let s = fresh_seed();
                seed.set(s.clone());
                tasks.set(generate_final_tasks(&s));
                ctx.notify("Fresh final paper generated");
            },
            on_answer: move |ev: AnswerEvent| {
                let day = ctx.day.read().clone();
                ctx.commit(|s| s.record_answer("course-final", ev.correct, ev.xp, &day));
            },
            on_finish: move |res: SessionResult| {
                let day = ctx.day.read().clone();
                ctx.commit(|s| {
                    s.record_session();
                    let pct = if res.total == 0 { 0 } else { ((res.first_try as u32) * 100 / res.total as u32).min(100) };
                    s.record_final(pct, res.first_try as u32, res.total as u32, &day);
                });
            },
        }
    }
}

#[component]
pub fn DeepLibraryView() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let all: Vec<&DeepLesson> = data::deep_lessons();
    let ids: Vec<String> = all.iter().map(|l| l.id.clone()).collect();
    let (done, total) = save.deep_progress(&ids);
    let pct = (done * 100).checked_div(total).unwrap_or(0) as u32;
    let first_incomplete = all
        .iter()
        .find(|l| !save.deep_done(&l.id))
        .copied()
        .unwrap_or(all[0]);
    let continue_id = first_incomplete.id.clone();
    let continue_label = if done > 0 {
        format!("Continue: {}", first_incomplete.title)
    } else {
        format!("Start with {}", all[0].title)
    };
    rsx! {
        div { class: "page deep-index", style: "--uc:#7A54E8;",
            header { class: "lesson-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/calculus"), "← Course" }
                div { class: "lesson-id",
                    span { class: "lesson-badge", "{total} LESSONS" }
                    div { div { class: "eyebrow", "DEEP-DIVE LESSON LIBRARY" } h1 { "Full lessons beyond the unit sheets" } }
                }
            }
            section { class: "quiet-head",
                div {
                    div { class: "eyebrow", "{total} FULL LESSONS · 12 CALCULUS + 6 BEYOND CALCULUS" }
                    h2 { "Read the story. " em { "Then drill the idea." } }
                    p { "Every lesson includes objectives, teaching sections, worked examples, quick checks, mistakes + fixes and further reading. Solving both quick checks marks it complete." }
                    div { class: "hero-actions",
                        button { class: "btn btn-primary btn-lg", onclick: move |_| ctx.navigate(&format!("#/calculus/lessons/{}", continue_id)), "▶ {continue_label}" }
                        button { class: "btn btn-ghost", onclick: move |_| ctx.navigate("#/calculus"), "← Course map" }
                    }
                }
                div { class: "quiet-head-side",
                    div { class: "big-pct", "{pct}%" }
                    div { class: "bar", i { style: "width:{pct}%;" } }
                    span { "{done}/{total} lessons complete" }
                }
            }
            for g in data::deep_groups().iter() {
                section { class: "deep-group", style: "--gc:{g.accent};",
                    div { class: "deep-group-head",
                        div {
                            div { class: "eyebrow", "{g.title.to_uppercase()}" }
                            h2 { "{g.title}" }
                            p { "{g.subtitle}" }
                        }
                        span { class: "count-pill", "{g.lessons.len()} lessons" }
                    }
                    for m in g.modules.iter() {
                        div { class: "deep-module",
                            div { class: "module-head",
                                span { class: "eyebrow", "{m.title}" }
                                span { "{m.blurb}" }
                            }
                            div { class: "deep-grid",
                                for lid in m.lessons.iter() {
                                    if let Some(l) = g.lessons.iter().find(|l| &l.id == lid) {
                                        {
                                            let is_done = save.deep_done(&l.id);
                                            let lhref = format!("#/calculus/lessons/{}", l.id);
                                            let order = format!("{:02}", l.order);
                                            let mins = l.minutes;
                                            let level = l.level.clone();
                                            let title = l.title.clone();
                                            let subtitle = l.subtitle.clone();
                                            let has_anim = l.animation.is_some();
                                            rsx! {
                                                a { class: if is_done { "deep-card is-complete" } else { "deep-card" }, href: "{lhref}", style: "--dc:{g.accent};",
                                                    div { class: "deep-card-top",
                                                        span { class: "deep-num", "{order}" }
                                                        span { class: "chip", "{level.to_uppercase()}" }
                                                        span { class: "chip", "{mins} min" }
                                                        if has_anim { span { class: "chip is-anim", "▶ animation" } }
                                                        if is_done { span { class: "chip is-done", "✓ done" } }
                                                    }
                                                    strong { "{title}" }
                                                    em { "{subtitle}" }
                                                    span { class: "deep-card-foot", if is_done { "✓ Completed · revisit →" } else { "Open lesson →" } }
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
            footer { class: "source-note", "Source: " code { "data/courses/deep_lessons.yaml" } " · progress in " code { "mathnx.rs.save.v1" } }
        }
    }
}

#[component]
pub fn DeepLessonView(id: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let Some(lesson) = data::deep_lesson(&id).cloned() else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "Lesson not found" } button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/calculus/lessons"), "Lesson library" } } } };
    };
    let group = data::deep_group_for_lesson(&id).cloned();
    let accent = group
        .as_ref()
        .map(|g| g.accent.clone())
        .unwrap_or_else(|| "#7A54E8".into());
    let module_title = group
        .as_ref()
        .and_then(|g| {
            g.modules
                .iter()
                .find(|m| m.id == lesson.module)
                .map(|m| m.title.clone())
        })
        .unwrap_or_default();
    let done = save.deep_done(&lesson.id);
    let checked_done = save.deep_done(&lesson.id);
    let seed = use_hook(|| format!("inline:{}", fresh_seed()));
    let check_tasks = inline_check_tasks(&lesson.id, &seed);
    let lesson_id_complete = lesson.id.clone();
    let lesson_id_ans = lesson.id.clone();
    let lesson_id_done = lesson.id.clone();
    let first_example = lesson.examples.first().cloned();
    let rest_examples: Vec<_> = lesson.examples.iter().skip(1).cloned().collect();
    // unit/lab links by curated mapping
    let unit_link = match lesson.id.as_str() {
        "calc-limits" => Some("limits"),
        "calc-derivatives" | "calc-rules" => Some("derivatives"),
        "calc-applications" | "calc-curve-analysis" => Some("applications"),
        "calc-integrals" | "calc-ftc" => Some("integrals"),
        "calc-techniques" | "calc-integration-apps" => Some("techniques"),
        "calc-series" => Some("series"),
        "calc-diffeq" | "calc-capstone" => Some("odes"),
        _ => None,
    };
    let lab_link = match lesson.id.as_str() {
        "nt-modular" => Some("numbertheory"),
        "complex-euler" => Some("complex"),
        "quaternion-rotation" => Some("quaternion"),
        "geometry-pythagoras" => Some("geometry"),
        "graphs-euler" => Some("graphs"),
        "la-eigen" => Some("linearalgebra"),
        _ => None,
    };
    let quiz_topic = match lesson.id.as_str() {
        "nt-modular" => "numbertheory",
        "complex-euler" => "complex",
        "quaternion-rotation" => "quaternion",
        "geometry-pythagoras" => "geometry",
        "graphs-euler" => "graphs",
        "la-eigen" => "linearalgebra",
        "calc-capstone" => "curated",
        _ => "calculus",
    };
    let anim_id = lesson.animation.as_ref().map(|a| a.id.clone());
    let anim_note = lesson
        .animation
        .as_ref()
        .map(|a| a.note.clone())
        .unwrap_or_default();
    let lesson_order = format!("{:02}", lesson.order);
    let objectives = lesson.objectives.clone();
    let sections = lesson.sections.clone();
    let mistakes_list = lesson.common_mistakes.clone();
    let recap = lesson.recap.clone();
    let further = lesson.further_reading.clone();
    let tools = lesson.tools.clone();
    let practice = lesson.practice.clone();
    let done_width = format!("width:{}%;", if done { 100 } else { 0 });

    rsx! {
        div { class: "page deep-lesson", style: "--uc:{accent};",
            header { class: "lesson-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/calculus/lessons"), "← Lesson library" }
                div { class: "lesson-id",
                    span { class: "lesson-badge", "LESSON {lesson_order}" }
                    div {
                        div { class: "eyebrow", "{group.as_ref().map(|g| g.title.clone()).unwrap_or_default().to_uppercase()} · {lesson.level.to_uppercase()} · {lesson.minutes} MIN" }
                        h1 { "{lesson.title}" }
                    }
                }
                div { class: "lesson-progress",
                    div { class: "progress-line", span { "{module_title}" } strong { "{lesson.minutes} min" } }
                    div { class: "bar", i { style: "{done_width}" } }
                }
            }
            section { class: "deep-hero", style: "--uc:{accent};",
                div { class: "deep-hero-main",
                    div { class: "eyebrow", "{module_title}" }
                    h2 { "{lesson.title}" }
                    p { class: "subtitle", "{lesson.subtitle}" }
                    RichText { text: lesson.hook.clone() }
                    div { class: "hero-actions",
                        if let Some(u) = unit_link {
                            { let u_id = u.to_string(); let u_title = data::calculus_unit(u).map(|x| x.title.clone()).unwrap_or_default(); rsx! {
                                button { class: "btn btn-primary", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/practice", u_id)), "⚡ Practice {u_title}" }
                            } }
                        }
                        if let Some(l) = lab_link {
                            { let l_id = l.to_string(); rsx! {
                                button { class: "btn btn-primary", onclick: move |_| ctx.navigate(&format!("#/labs/{}", l_id)), "◎ Open lab" }
                            } }
                        }
                        if lesson.id == "calc-capstone" {
                            button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/calculus/final"), "★ Open final" }
                        }
                        button {
                            class: if checked_done { "btn btn-ghost is-done" } else { "btn btn-ghost" },
                            onclick: move |_| {
                                let next = !ctx.save.read().deep_done(&lesson_id_complete);
                                let id_c = lesson_id_complete.clone();
                                ctx.commit(|s| s.record_deep_lesson(&id_c, next));
                                ctx.notify(if next { "Lesson marked complete" } else { "Lesson reopened" });
                            },
                            if checked_done { "✓ Lesson complete — click to reopen" } else { "○ Mark lesson complete" }
                        }
                    }
                }
                div { class: "deep-hero-side",
                    div { class: "glance-card",
                        span { class: "mini-tag", "LESSON AT A GLANCE" }
                        strong { "{module_title}" }
                        small { "{lesson.sections.len()} sections · {lesson.examples.len()} worked examples · {objectives.len()} objectives" }
                        if let Some(a) = &anim_id {
                            span { class: "anim-chip", "▶ {a}" }
                        }
                        span { class: if checked_done { "status-chip is-done" } else { "status-chip" }, if checked_done { "✓ Completed" } else { "Not completed yet" } }
                    }
                }
            }
            div { class: "lesson-layout",
                main { class: "lesson-main",
                    if let Some(aid) = anim_id.clone() {
                        AnimationPlayer { id: aid, note: anim_note }
                    }
                    section { class: "panel",
                        div { class: "eyebrow", "OBJECTIVES" }
                        ul { class: "objectives",
                            for o in objectives.iter() {
                                li { span { class: "tick", "✓" } RichText { text: o.clone(), inline: true } }
                            }
                        }
                    }
                    for sec in sections.iter() {
                        section { class: "panel deep-section", "data-kind": "{sec.kind}",
                            div { class: "section-top", span { class: "kind-chip", "{sec.kind.to_uppercase()}" } }
                            h2 { RichText { text: sec.heading.clone(), inline: true } }
                            RichText { text: sec.body.clone() }
                            if !sec.bullets.is_empty() {
                                ul { class: "bullets",
                                    for b in sec.bullets.iter() { li { RichText { text: b.clone(), inline: true } } }
                                }
                            }
                        }
                    }
                    if !lesson.examples.is_empty() {
                        section { class: "panel",
                            div { class: "eyebrow", "WORKED EXAMPLES" }
                            if let Some(ex) = first_example {
                                {example_card(&ex, 1)}
                            }
                            for (i, ex) in rest_examples.iter().enumerate() {
                                details { class: "example-fold",
                                    summary { span { class: "num", "{i + 2}" } span { "{ex.title}" } span { class: "chev", "+" } }
                                    {example_card(ex, i + 2)}
                                }
                            }
                        }
                    }
                    if !check_tasks.is_empty() {
                        section { class: "panel inline-panel",
                            div { class: "eyebrow", "QUICK CHECK · TRY IT BEFORE MOVING ON" }
                            p { class: "muted", "Two fresh YAML questions. Solve both to mark the lesson complete automatically — hints, slip diagnosis and the worked answer are here when you need them." }
                            InlineCheck {
                                tasks: check_tasks,
                                mode: format!("lesson-check:{lesson_id_done}"),
                                accent: accent.clone(),
                                on_answer: {
                                    let lid = lesson_id_ans.clone();
                                    move |ev: AnswerEvent| {
                                        let day = ctx.day.read().clone();
                                        let m = format!("lesson-check:{lid}");
                                        ctx.commit(|s| s.record_answer(&m, ev.correct, ev.xp, &day));
                                    }
                                },
                                on_done: {
                                    let lid = lesson_id_done.clone();
                                    move |_| {
                                        let lid = lid.clone();
                                        ctx.commit(|s| s.record_deep_lesson(&lid, true));
                                        ctx.notify("Both quick checks solved — lesson marked complete");
                                    }
                                },
                            }
                        }
                    }
                    if !mistakes_list.is_empty() {
                        section { class: "panel",
                            div { class: "eyebrow", "COMMON MISTAKES & EXACT FIXES" }
                            div { class: "mistakes-grid",
                                for m in mistakes_list.iter() {
                                    div { class: "mistake-card",
                                        div { class: "mistake-head", "✕ " strong { RichText { text: m.mistake.clone(), inline: true } } }
                                        p { span { class: "mini-tag", "WHY" } " " RichText { text: m.why.clone(), inline: true } }
                                        p { span { class: "mini-tag is-fix", "FIX" } " " RichText { text: m.fix.clone(), inline: true } }
                                    }
                                }
                            }
                        }
                    }
                    if !recap.is_empty() {
                        section { class: "panel",
                            div { class: "eyebrow", "RECAP" }
                            ul { class: "recap",
                                for r in recap.iter() { li { RichText { text: r.clone(), inline: true } } }
                            }
                        }
                    }
                    section { class: "panel",
                        div { class: "eyebrow", "PRACTICE THIS LESSON" }
                        p { class: "muted", "Turn reading into reflex with generated YAML tasks and curated gems." }
                        if !practice.interesting.is_empty() {
                            div { class: "interesting-list",
                                span { class: "mini-tag", "CURATED GEMS" }
                                for slug in practice.interesting.iter() {
                                    {
                                        let q = mathnx_content::quiz::curated_by_slug(slug);
                                        if let Some(q) = q {
                                            let sid = slug.clone();
                                            let title = q.title.clone();
                                            rsx! {
                                                button { class: "gem-chip", onclick: move |_| {
                                                    let q2 = mathnx_content::quiz::curated_by_slug(&sid).unwrap();
                                                    let mode = format!("potd:{}", q2.meta.as_ref().and_then(|m| m.problem_id.clone()).unwrap_or_else(|| sid.clone()));
                                                    let sess = crate::state::QuizSession { title: "Interesting problem".into(), mode, topic: "curated".into(), level: 2, seed: fresh_seed(), tasks: vec![q2], timer_seconds: None, retry_hash: Some("#/practice/quiz".into()), notice: None };
                                                    ctx.set_quiz_play(Some(sess));
                                                    ctx.navigate("#/practice/quiz/play");
                                                }, "★ {title}" }
                                            }
                                        } else { rsx! { span { class: "gem-chip", "{slug}" } } }
                                    }
                                }
                            }
                        }
                        div { class: "practice-actions",
                            if let Some(u) = unit_link {
                                { let u_id = u.to_string(); rsx! { button { class: "btn btn-primary", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/practice", u_id)), "⚡ Practice unit" } } }
                            }
                            button { class: "btn btn-dark", onclick: move |_| { ctx.set_quiz_topic(quiz_topic); ctx.navigate("#/practice/quiz"); }, "⇄ Auto Quiz on this topic" }
                            if let Some(l) = lab_link {
                                { let l_id = l.to_string(); rsx! { button { class: "btn btn-ghost", onclick: move |_| ctx.navigate(&format!("#/labs/{}", l_id)), "◎ Open lab" } } }
                            }
                            if let Some(u) = unit_link {
                                { let u_id = u.to_string(); rsx! { button { class: "btn btn-ghost", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", u_id)), "▤ Unit lesson sheet" } } }
                            }
                        }
                    }
                    if !further.is_empty() || !tools.is_empty() {
                        details { class: "panel more-fold",
                            summary { "Further reading & tools" }
                            div { class: "more-grid",
                                if !further.is_empty() {
                                    div {
                                        div { class: "eyebrow", "FURTHER READING" }
                                        ul { class: "reading-list",
                                            for r in further.iter() {
                                                match r {
                                                    mathnx_content::model::ReadingItem::Text(t) => rsx! { li { "{t}" } },
                                                    mathnx_content::model::ReadingItem::Card { label, note } => rsx! { li { strong { "{label}" } span { "{note}" } } },
                                                }
                                            }
                                        }
                                    }
                                }
                                if !tools.is_empty() {
                                    div {
                                        div { class: "eyebrow", "TOOLS IN MATHNX" }
                                        div { class: "tool-list",
                                            for t in tools.iter() {
                                                a { class: "tool-link", href: "{t.href}",
                                                    strong { "{t.label}" }
                                                    small { "{t.note}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                aside { class: "lesson-side",
                    div { class: "side-card",
                        div { class: "eyebrow", "{module_title}" }
                        p { class: "muted", "{group.as_ref().map(|g| g.short.clone()).unwrap_or_default()}" }
                    }
                    if let Some(u) = unit_link {
                        div { class: "side-card side-cta",
                            strong { "{data::calculus_unit(u).map(|x| x.title.clone()).unwrap_or_default()}" }
                            span { "This deep dive belongs to the matching unit. Jump straight to its practice set or tight lesson sheet." }
                            button { class: "btn btn-primary btn-sm", onclick: move |_| ctx.navigate(&format!("#/calculus/{}/practice", u)), "⚡ Unit practice" }
                            button { class: "btn btn-ghost btn-sm", onclick: move |_| ctx.navigate(&format!("#/calculus/{}", u)), "Unit lesson sheet" }
                        }
                    }
                    div { class: "side-card",
                        div { class: "eyebrow", "ALL 18 DEEP DIVES" }
                        p { class: "muted", "12 calculus deep dives in 4 modules + 6 cross-topic lessons linked to labs." }
                        button { class: "btn btn-ghost btn-sm", onclick: move |_| ctx.navigate("#/calculus/lessons"), "Open lesson library →" }
                    }
                }
            }
        }
    }
}

fn example_card(ex: &mathnx_content::model::DeepExample, n: usize) -> Element {
    rsx! {
        article { class: "example-card",
            div { class: "example-head", span { class: "num", "{n}" } h3 { "{ex.title}" } }
            RichText { text: ex.problem.clone() }
            ol { class: "example-steps-list",
                for st in ex.steps.iter() { li { RichText { text: st.clone(), inline: true } } }
            }
            if !ex.answer.is_empty() {
                div { class: "answer-box", span { class: "mini-tag", "ANSWER" } strong { RichText { text: ex.answer.clone(), inline: true } } }
            }
            if !ex.takeaway.is_empty() {
                div { class: "takeaway", "💡 " RichText { text: ex.takeaway.clone(), inline: true } }
            }
        }
    }
}
