//! Immersive lesson player: scene + Socratic prompt + checks + completion.

use super::progress::{listen_keydown, now_ms, today_key, yesterday_key};
use super::scenes::StepScene;
use super::ui::{icon_svg, Formula, InlineRich, Rich};
use super::{hash_for, PmCtx};
use dioxus::prelude::*;
use mathnx_content::polymath::{
    check_numeric, concepts_of_lesson, lesson as poly_lesson, lessons_of_world, next_lesson,
    world as poly_world, Lesson, NumericCheck, Step, StepKind,
};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Default)]
struct Feedback {
    kind: String,
    title: String,
    body: String,
    more: String,
}

#[derive(Clone, Copy)]
struct StepUi {
    idx: Signal<usize>,
    step_done: Signal<bool>,
    solved: Signal<bool>,
    hint_used: Signal<bool>,
    attempts: Signal<u32>,
    chosen_wrong: Signal<Vec<usize>>,
    selected_correct: Signal<Option<usize>>,
    numeric_raw: Signal<String>,
    numeric_revealed: Signal<bool>,
    feedback: Signal<Option<Feedback>>,
    finished: Signal<bool>,
}

impl StepUi {
    fn idx(&self) -> usize {
        (self.idx)()
    }
    fn step_done(&self) -> bool {
        (self.step_done)()
    }
    fn solved(&self) -> bool {
        (self.solved)()
    }
    fn hint_used(&self) -> bool {
        (self.hint_used)()
    }
    fn attempts(&self) -> u32 {
        (self.attempts)()
    }
    fn chosen_wrong(&self) -> Vec<usize> {
        (self.chosen_wrong)()
    }
    fn selected_correct(&self) -> Option<usize> {
        (self.selected_correct)()
    }
    fn numeric_raw(&self) -> String {
        (self.numeric_raw)()
    }
    fn numeric_revealed(&self) -> bool {
        (self.numeric_revealed)()
    }
    fn reset_for_step(&mut self) {
        self.step_done.set(false);
        self.solved.set(false);
        self.hint_used.set(false);
        self.attempts.set(0);
        self.chosen_wrong.set(Vec::new());
        self.selected_correct.set(None);
        self.numeric_raw.set(String::new());
        self.numeric_revealed.set(false);
        self.feedback.set(None);
    }
}

fn step_xp_for(kind: StepKind, attempts: u32, hinted: bool) -> u32 {
    if matches!(kind, StepKind::Explore | StepKind::Insight) {
        4
    } else if attempts == 0 && !hinted {
        10
    } else {
        5
    }
}

fn can_continue(lesson: &Lesson, ui: StepUi) -> bool {
    let Some(step) = lesson.steps.get(ui.idx()) else {
        return false;
    };
    match step.kind {
        StepKind::Explore | StepKind::Insight => true,
        StepKind::Challenge | StepKind::Choice => ui.solved(),
        StepKind::Numeric => ui.solved() || ui.numeric_revealed(),
    }
}

fn mark_scene_solved(step: &Step, mut ui: StepUi) {
    if ui.step_done() || ui.solved() {
        return;
    }
    ui.solved.set(true);
    ui.feedback.set(Some(Feedback {
        kind: "is-ok".into(),
        title: "✓ Goal reached.".into(),
        body: step.success.clone(),
        more: String::new(),
    }));
}

fn show_hint(step: &Step, mut ui: StepUi) {
    if ui.solved() || ui.step_done() || ui.hint_used() {
        return;
    }
    ui.hint_used.set(true);
    let body = if !step.hint.is_empty() {
        step.hint.clone()
    } else {
        step.hints.first().cloned().unwrap_or_default()
    };
    ui.feedback.set(Some(Feedback {
        kind: "is-hint".into(),
        title: "Hint.".into(),
        body,
        more: String::new(),
    }));
}

fn choose_option(step: &Step, i: usize, mut ui: StepUi) {
    if ui.step_done() || ui.chosen_wrong().contains(&i) {
        return;
    }
    let Some(opt) = step.options.get(i) else {
        return;
    };
    if opt.correct {
        if ui.selected_correct().is_some() {
            return;
        }
        ui.selected_correct.set(Some(i));
        ui.feedback.set(Some(Feedback {
            kind: "is-ok".into(),
            title: "✓ Correct.".into(),
            body: opt.feedback.clone().unwrap_or_default(),
            more: step.explain.clone(),
        }));
        ui.solved.set(true);
    } else {
        let mut attempts = ui.attempts();
        attempts += 1;
        ui.attempts.set(attempts);
        let mut wrong = ui.chosen_wrong();
        wrong.push(i);
        ui.chosen_wrong.set(wrong);
        ui.feedback.set(Some(Feedback {
            kind: "is-warn".into(),
            title: "Not quite.".into(),
            body: opt.wrong.clone().unwrap_or_default(),
            more: String::new(),
        }));
    }
}

fn numeric_hint_link(step: &Step, mut ui: StepUi) {
    if ui.solved() || ui.step_done() || ui.hint_used() {
        return;
    }
    let Some(hint) = step.hints.first() else {
        return;
    };
    ui.hint_used.set(true);
    ui.feedback.set(Some(Feedback {
        kind: "is-hint".into(),
        title: "Hint.".into(),
        body: hint.clone(),
        more: String::new(),
    }));
}

fn check_numeric_input(step: &Step, mut ui: StepUi) {
    if ui.solved() || ui.step_done() || ui.numeric_revealed() {
        return;
    }
    let raw = ui.numeric_raw();
    match check_numeric(step, &raw) {
        NumericCheck::Invalid => {
            ui.feedback.set(Some(Feedback {
                kind: "is-warn".into(),
                title: "Enter a number.".into(),
                body: "Try a decimal or a simple fraction such as 3/4.".into(),
                more: String::new(),
            }));
        }
        NumericCheck::Correct(_) => {
            ui.solved.set(true);
            ui.feedback.set(Some(Feedback {
                kind: "is-ok".into(),
                title: "✓ Correct.".into(),
                body: step.solution.clone(),
                more: String::new(),
            }));
        }
        NumericCheck::Incorrect(_) => {
            let attempts = ui.attempts() + 1;
            ui.attempts.set(attempts);
            if attempts >= 2 && !ui.numeric_revealed() {
                ui.numeric_revealed.set(true);
                ui.feedback.set(Some(Feedback {
                    kind: "is-solution".into(),
                    title: "Worked answer.".into(),
                    body: step.solution.clone(),
                    more: String::new(),
                }));
            } else {
                let body =
                    step.hints.first().cloned().unwrap_or_else(|| {
                        "Check your calculation and units, then try again.".into()
                    });
                ui.feedback.set(Some(Feedback {
                    kind: "is-warn".into(),
                    title: "Not quite.".into(),
                    body,
                    more: String::new(),
                }));
            }
        }
    }
}

fn finish_step(lesson: &Lesson, total: usize, mut ui: StepUi, ctx: PmCtx) {
    if ui.step_done() {
        return;
    }
    let i = ui.idx();
    let Some(step) = lesson.steps.get(i) else {
        return;
    };
    let xp = step_xp_for(step.kind, ui.attempts(), ui.hint_used());
    let today = today_key();
    let yesterday = yesterday_key();
    let (gained, bonus) = ctx.mutate(|p| {
        p.ensure_lesson(&lesson.id, total, now_ms());
        let gained = p.mark_step(&lesson.id, i, xp, &today, &yesterday);
        let bonus = if i + 1 >= total {
            p.complete_lesson(&lesson.id, 25, &today, &yesterday, now_ms())
        } else {
            p.set_resume_step(&lesson.id, i + 1);
            0
        };
        (gained, bonus)
    });
    ui.step_done.set(true);
    if gained > 0 {
        ctx.notify(format!("+{gained} XP · step complete"));
    }
    if i + 1 >= total {
        ui.finished.set(true);
        if bonus > 0 {
            ctx.notify_after(450, format!("+{bonus} XP · exploration complete"));
        }
    } else {
        let mut next_ui = ui;
        next_ui.idx.set(i + 1);
        next_ui.reset_for_step();
        super::scroll_top();
    }
}

fn active_is_form_control() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(el) = doc.active_element() else {
        return false;
    };
    let tag = el.tag_name().to_lowercase();
    tag == "input" || tag == "textarea" || tag == "select" || tag == "button" || tag == "a"
}

#[component]
pub fn LessonPlayer(id: String) -> Element {
    let ctx = use_context::<PmCtx>();
    let Some(lesson) = poly_lesson(&id).cloned() else {
        return rsx! {
            div { class: "pm-page page",
                div { class: "empty-state",
                    h2 { "Exploration not found" }
                    p { "That route doesn't match a Polymath lesson." }
                    a { class: "btn btn-primary", href: "{hash_for(\"explore\")}", "Explore worlds" }
                }
            }
        };
    };
    let world = poly_world(&lesson.world).cloned();
    let accent = world
        .as_ref()
        .map(|w| w.accent.clone())
        .unwrap_or_else(|| "#F2C14E".into());
    let world_name = world.as_ref().map(|w| w.name.clone()).unwrap_or_default();
    let world_glyph = world.as_ref().map(|w| w.glyph.clone()).unwrap_or_default();
    let world_icon = world.as_ref().map(|w| w.icon.clone()).unwrap_or_default();
    let total = lesson.steps.len();

    let start_idx = {
        let p = ctx.progress.read();
        if let Some(rec) = p.lesson_record(&lesson.id) {
            if rec.completed {
                0
            } else {
                rec.step.min(total.saturating_sub(1))
            }
        } else {
            0
        }
    };

    let idx = use_signal(|| start_idx);
    let step_done = use_signal(|| false);
    let solved = use_signal(|| false);
    let hint_used = use_signal(|| false);
    let attempts = use_signal(|| 0u32);
    let chosen_wrong = use_signal(Vec::<usize>::new);
    let selected_correct = use_signal(|| Option::<usize>::None);
    let mut numeric_raw = use_signal(String::new);
    let numeric_revealed = use_signal(|| false);
    let feedback = use_signal(|| Option::<Feedback>::None);
    let finished = use_signal(|| false);
    let ui = StepUi {
        idx,
        step_done,
        solved,
        hint_used,
        attempts,
        chosen_wrong,
        selected_correct,
        numeric_raw,
        numeric_revealed,
        feedback,
        finished,
    };

    // Ensure the lesson record exists / has the right step count.
    let ensured = use_signal(|| false);
    {
        let mut ensured = ensured;
        let lesson_id = lesson.id.clone();
        use_effect(move || {
            if !ensured() {
                ctx.mutate(|p| {
                    p.ensure_lesson(&lesson_id, total, now_ms());
                });
                ensured.set(true);
            }
        });
    }

    // Keyboard shortcuts: Esc leaves lesson, Enter advances/checks.
    let key_guard = {
        let lesson_key = lesson.clone();
        let world_key = lesson.world.clone();
        use_hook(move || {
            Rc::new(listen_keydown(move |ev: web_sys::KeyboardEvent| {
                if ctx.modal.read().is_some() {
                    return;
                }
                if ev.key() == "Escape" {
                    ev.prevent_default();
                    ctx.navigate(&hash_for(&format!("world/{}", world_key)));
                    return;
                }
                if ev.key() == "Enter" {
                    if active_is_form_control() {
                        return;
                    }
                    if can_continue(&lesson_key, ui) && !ui.step_done() {
                        ev.prevent_default();
                        finish_step(&lesson_key, total, ui, ctx);
                    }
                }
            }))
        })
    };
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let progress = ctx.progress.read().clone();
    let current = idx().min(total.saturating_sub(1));
    let step = lesson
        .steps
        .get(current)
        .cloned()
        .unwrap_or_else(|| lesson.steps[0].clone());
    let has_scene = step.scene.is_some();
    let show_panel = !has_scene && (step.panel.is_some() || step.kind == StepKind::Insight);
    let rec = progress.lesson_record(&lesson.id).cloned();
    let xp_total = progress.xp;
    let streak = progress.current_streak(&today_key(), &yesterday_key());

    if finished() {
        let concepts = concepts_of_lesson(&lesson);
        let next = next_lesson(&lesson.id).cloned();
        let lesson_xp = rec.as_ref().map(|r| r.xp).unwrap_or(0);
        let world_lessons = lessons_of_world(&lesson.world);
        let back_href = hash_for(&format!("world/{}", lesson.world));
        let next_href = next
            .as_ref()
            .map(|n| hash_for(&format!("lesson/{}", n.id)))
            .unwrap_or_default();
        let world_eyebrow = world
            .as_ref()
            .map(|w| w.eyebrow.clone())
            .unwrap_or_default();
        let next_title = next.as_ref().map(|n| n.title.clone()).unwrap_or_default();
        let segs: Vec<(bool, bool)> = lesson
            .steps
            .iter()
            .enumerate()
            .map(|(i, _)| {
                (
                    rec.as_ref()
                        .map(|r| r.steps.get(i).copied().unwrap_or(false))
                        .unwrap_or(false)
                        || i < lesson.steps.len(),
                    i == lesson.steps.len(),
                )
            })
            .collect();
        let _ = world_lessons;
        return rsx! {
            div { class: "lesson lesson-done", style: "--accent:{accent};",
                header { class: "lesson-bar",
                    button {
                        class: "lesson-exit",
                        aria_label: "Exit lesson",
                        onclick: {
                            let w = lesson.world.clone();
                            move |_| ctx.navigate(&hash_for(&format!("world/{}", w)))
                        },
                        span { dangerous_inner_html: "{icon_svg(\"arrowLeft\", 17)}" }
                        span { "{world_name}" }
                    }
                    div { class: "lesson-bar-title",
                        span { class: "lesson-world-dot" }
                        span { "{lesson.title}" }
                    }
                    div { class: "lesson-bar-right",
                        span { class: "lesson-xp-chip",
                            span { dangerous_inner_html: "{icon_svg(\"bolt\", 14)}" }
                            span { "{xp_total} XP" }
                        }
                    }
                }
                div { class: "lesson-rail", aria_hidden: "true",
                    for (_done, _cur) in segs {
                        span { class: "lesson-seg is-done" }
                    }
                }
                main { class: "completion",
                    div { class: "completion-orbit", aria_hidden: "true", dangerous_inner_html: "<svg viewBox=\"0 0 220 220\"><circle cx=\"110\" cy=\"110\" r=\"82\" class=\"co-ring\"/><circle cx=\"110\" cy=\"110\" r=\"56\" class=\"co-ring co-ring-2\"/><ellipse cx=\"110\" cy=\"110\" rx=\"98\" ry=\"34\" class=\"co-orbit\" transform=\"rotate(-24 110 110)\"/><ellipse cx=\"110\" cy=\"110\" rx=\"98\" ry=\"34\" class=\"co-orbit\" transform=\"rotate(36 110 110)\"/><circle cx=\"110\" cy=\"110\" r=\"16\" class=\"co-core\"/><circle cx=\"178\" cy=\"62\" r=\"5\" class=\"co-node\"/><circle cx=\"52\" cy=\"152\" r=\"4\" class=\"co-node\"/></svg>" }
                    div { class: "eyebrow", "EXPLORATION COMPLETE · {world_eyebrow}" }
                    h1 { "{lesson.title}" }
                    p { class: "completion-sub", "{lesson.hook}" }
                    div { class: "completion-stats",
                        div { strong { "+{lesson_xp}" } span { "XP earned" } }
                        div { strong { "{total}" } span { "steps explored" } }
                        div { strong { "{concepts.len()}" } span { "big ideas collected" } }
                        div { strong { "{streak}" } span { "day streak" } }
                    }
                    for c in concepts.iter() {
                        div { class: "completion-idea",
                            div { class: "eyebrow", "{c.label}" }
                            div { class: "completion-formula", Formula { tex: c.formula.clone() } }
                            p { "{c.text}" }
                        }
                    }
                    div { class: "completion-actions",
                        if let Some(_n) = &next {
                            a { class: "btn btn-primary btn-lg", href: "{next_href}",
                                "Next exploration · {next_title} →"
                            }
                        }
                        a { class: "btn btn-ghost", href: "{back_href}", "Back to {world_name}" }
                        a { class: "btn btn-ghost", href: "{hash_for(\"paths\")}", "See paths ›" }
                    }
                }
            }
        };
    }

    // Header rail segments
    let segs: Vec<(bool, bool)> = lesson
        .steps
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let done = rec
                .as_ref()
                .map(|r| r.steps.get(i).copied().unwrap_or(false))
                .unwrap_or(false)
                || i < current;
            (done, i == current)
        })
        .collect();

    let step_kind_label = step.kind.label();
    let step_no = format!("{:02}", current + 1);
    let is_last = current + 1 >= total;
    let cont_label = if is_last {
        "Finish exploration"
    } else {
        "Continue"
    };
    let cont_enabled = can_continue(&lesson, ui);
    let hint_available = step.kind == StepKind::Challenge && !step.hint.is_empty();
    let hint_shown = hint_used();
    let cont_cls = "btn btn-primary btn-lg lesson-next";
    let numeric_hint_shown = hint_used();
    let fb = feedback();
    let chosen = chosen_wrong();
    let sel_corr = selected_correct();
    let num_raw = numeric_raw();
    let num_solved = solved();
    let num_revealed = numeric_revealed();

    rsx! {
        div { class: "lesson", style: "--accent:{accent};",
            header { class: "lesson-bar",
                button {
                    class: "lesson-exit",
                    aria_label: "Exit lesson",
                    onclick: {
                        let w = lesson.world.clone();
                        move |_| ctx.navigate(&hash_for(&format!("world/{}", w)))
                    },
                    span { dangerous_inner_html: "{icon_svg(\"arrowLeft\", 17)}" }
                    span { "{world_name}" }
                }
                div { class: "lesson-bar-title",
                    span { class: "lesson-world-dot" }
                    span { "{lesson.title}" }
                }
                div { class: "lesson-bar-right",
                    span { class: "lesson-xp-chip",
                        span { dangerous_inner_html: "{icon_svg(\"bolt\", 14)}" }
                        span { "{xp_total} XP" }
                    }
                }
            }
            div { class: "lesson-rail", aria_hidden: "true",
                for (done, cur) in segs {
                    {
                        let seg_cls = if done { "lesson-seg is-done" } else if cur { "lesson-seg is-current" } else { "lesson-seg" };
                        rsx! { span { class: "{seg_cls}" } }
                    }
                }
            }
            main { class: if show_panel { "lesson-grid has-panel" } else { "lesson-grid" },
                section { class: "lesson-copy",
                    div { class: "lesson-kicker",
                        span { class: "dot" }
                        "{step_no} · {step_kind_label}"
                    }
                    h1 { class: "lesson-step-title", "{step.title}" }
                    if !step.body.is_empty() {
                        div { class: "lesson-body", Rich { text: step.body.clone() } }
                    }
                    div { class: "step-task-slot",
                        if step.kind == StepKind::Challenge {
                            div { class: "step-goal",
                                span { class: "goal-ico", dangerous_inner_html: "{icon_svg(\"target\", 15)}" }
                                div {
                                    span { class: "eyebrow", "Your mission" }
                                    strong { "{step.goal}" }
                                }
                            }
                        }
                        if step.kind == StepKind::Choice {
                            div { class: "choice-block",
                                div { class: "step-question", Rich { text: step.question.clone() } }
                                div { class: "choice-options",
                                    for (i, opt) in step.options.iter().enumerate() {
                                        {
                                            let is_wrong = chosen.contains(&i);
                                            let is_correct = sel_corr == Some(i);
                                            let locked = step_done() || is_wrong || (opt.correct && sel_corr.is_some());
                                            let mut cls = String::from("option-btn");
                                            if is_correct { cls.push_str(" is-correct"); }
                                            if is_wrong { cls.push_str(" is-wrong"); }
                                            if locked && !is_correct && !is_wrong { cls.push_str(" is-locked"); }
                                            let step_opt = step.clone();
                                            let opt_text = opt.text.clone();
                                            rsx! {
                                                button {
                                                    r#type: "button",
                                                    class: "{cls}",
                                                    disabled: locked,
                                                    onclick: move |_| choose_option(&step_opt, i, ui),
                                                    span { class: "option-key", "{String::from_utf8_lossy(&[b'A' + i as u8])}" }
                                                    span { class: "option-text", InlineRich { text: opt_text } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if step.kind == StepKind::Numeric {
                            div { class: "numeric-block",
                                div { class: "step-question", Rich { text: step.question.clone() } }
                                div { class: "numeric-row",
                                    div { class: "numeric-field",
                                        input {
                                            r#type: "text",
                                            inputmode: "decimal",
                                            autocomplete: "off",
                                            spellcheck: "false",
                                            aria_label: "Your answer",
                                            placeholder: "Your answer",
                                            value: "{num_raw}",
                                            disabled: num_solved || num_revealed,
                                            oninput: move |e| numeric_raw.set(e.value()),
                                            onkeydown: {
                                                let step_num = step.clone();
                                                move |e: KeyboardEvent| {
                                                    if e.key() == Key::Enter {
                                                        e.prevent_default();
                                                        check_numeric_input(&step_num, ui);
                                                    }
                                                }
                                            },
                                        }
                                        if let Some(unit) = &step.unit {
                                            if !unit.is_empty() {
                                                span { class: "numeric-unit", "{unit}" }
                                            }
                                        }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "btn btn-primary btn-check",
                                        disabled: num_solved || num_revealed,
                                        onclick: {
                                            let step_num = step.clone();
                                            move |_| check_numeric_input(&step_num, ui)
                                        },
                                        span { dangerous_inner_html: "{icon_svg(\"check\", 15)}" }
                                        span { "Check" }
                                    }
                                }
                                div { class: "numeric-hint",
                                    if !step.hints.is_empty() && !numeric_hint_shown && !num_solved && !num_revealed {
                                        button {
                                            r#type: "button",
                                            class: "quiet-link show-hint",
                                            onclick: {
                                                let step_num = step.clone();
                                                move |_| numeric_hint_link(&step_num, ui)
                                            },
                                            "Need a hint?"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "lesson-feedback-slot",
                        if let Some(f) = fb {
                            div { class: "answer-feedback {f.kind}",
                                strong { "{f.title}" }
                                " "
                                Rich { text: f.body }
                                if !f.more.is_empty() {
                                    div { class: "feedback-more", Rich { text: f.more } }
                                }
                            }
                        }
                    }
                    div { class: "lesson-actions",
                        if hint_available && !solved() && !step_done() {
                            {
                                let step_hint = step.clone();
                                rsx! {
                                    button {
                                        r#type: "button",
                                        class: "btn btn-ghost btn-hint",
                                        disabled: hint_shown,
                                        onclick: move |_| show_hint(&step_hint, ui),
                                        span { dangerous_inner_html: "{icon_svg(\"bulb\", 15)}" }
                                        span { if hint_shown { "Hint shown" } else { "Need a hint?" } }
                                    }
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "{cont_cls}",
                            disabled: !cont_enabled,
                            onclick: {
                                let lesson_btn = lesson.clone();
                                move |_| finish_step(&lesson_btn, total, ui, ctx)
                            },
                            span { "{cont_label}" }
                            span { dangerous_inner_html: "{icon_svg(\"arrow\", 17)}" }
                        }
                    }
                }
                section { class: "lesson-stage", aria_label: "Interactive stage",
                    if has_scene {
                        div { class: "scene-shell",
                            for scene_key in [current].into_iter() {
                                {
                                    let step_scene = step.clone();
                                    let scene_name = step_scene.scene.clone().unwrap_or_default();
                                    let scene_cfg = step_scene.config.clone();
                                    let accent_scene = accent.clone();
                                    let solve_step = step_scene.clone();
                                    rsx! {
                                        StepScene {
                                            key: "{scene_key}",
                                            scene: scene_name,
                                            config: scene_cfg,
                                            accent: accent_scene,
                                            on_solve: move |_| mark_scene_solved(&solve_step, ui),
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if show_panel {
                        div { class: "field-note", style: "--accent:{accent};",
                            if step.kind == StepKind::Insight {
                                if let Some(ins) = &step.insight {
                                    {
                                        let insight_label = if ins.label.is_empty() { "The big idea".to_string() } else { ins.label.clone() };
                                        rsx! {
                                            div { class: "note-label",
                                                span { dangerous_inner_html: "{icon_svg(\"spark\", 15)}" }
                                                " {insight_label}"
                                            }
                                        }
                                    }
                                    div { class: "note-formula", Formula { tex: ins.formula.clone() } }
                                    div { class: "note-text", "{ins.text}" }
                                    if !ins.remember.is_empty() {
                                        div { class: "note-remember",
                                            span { "Remember" }
                                            "{ins.remember}"
                                        }
                                    }
                                }
                            } else {
                                {
                                    let (p_label, p_formula, p_caption) = step
                                        .panel
                                        .as_ref()
                                        .map(|p| (p.label.clone(), p.formula.clone(), p.caption.clone()))
                                        .unwrap_or_default();
                                    let note_label = format!("Field note · {}", world_name);
                                    let caption = if p_caption.is_empty() { lesson.subtitle.clone() } else { p_caption };
                                    rsx! {
                                        div { class: "note-label",
                                            span { dangerous_inner_html: "{icon_svg(&world_icon, 15)}" }
                                            " {note_label}"
                                        }
                                        if !p_label.is_empty() {
                                            div { class: "note-eyebrow", "{p_label}" }
                                        }
                                        if !p_formula.is_empty() {
                                            div { class: "note-formula", Formula { tex: p_formula } }
                                        }
                                        div { class: "note-text", "{caption}" }
                                        div { class: "note-watermark", aria_hidden: "true", "{world_glyph}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            footer { class: "lesson-foot",
                span { kbd { "Esc" } " leave lesson" }
                span { "{world_name} · {lesson.title}" }
                span { kbd { "Enter" } " continue / check" }
            }
        }
    }
}
