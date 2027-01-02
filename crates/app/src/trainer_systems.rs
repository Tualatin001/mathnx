//! System Detective — live MathWorld-style scenes (rendered by the pure Rust
//! expression engine) beside multiple-choice property questions.

use super::{
    capture_pointer, feedback_card, pointer_local, release_pointer, render_scene_layer,
    session_top, summary_panel, svg_grid, svg_shell_start, use_keydown, use_trainer_session,
    wheel_delta_y, wheel_local, Camera, SVG_H, SVG_W,
};
use crate::state::{fresh_seed, AppCtx};
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::expr::{build_scene, parse_line, point_drag_text};
use mathnx_content::trainer_challenges as tc;
use mathnx_content::trainer_challenges::SystemChallenge;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

fn load_case_state(
    ch: &SystemChallenge,
    sliders: &mut Signal<BTreeMap<String, f64>>,
    texts: &mut Signal<Vec<String>>,
    playing: &mut Signal<bool>,
    camera: &mut Signal<Camera>,
    answered: &mut Signal<bool>,
    chosen: &mut Signal<Option<usize>>,
    drag_id: &mut Signal<Option<String>>,
) {
    sliders.set(ch.default_sliders());
    texts.set(ch.items.iter().map(|it| it.text.clone()).collect());
    playing.set(ch.autoplay);
    camera.set(Camera::fit(ch.view.tuple(), SVG_W, SVG_H, 34.0));
    answered.set(false);
    chosen.set(None);
    drag_id.set(None);
}

#[component]
pub(crate) fn SystemsView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("systems").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let meta_xp = meta.xp;
    let sess = use_trainer_session();
    let _seed = use_hook(fresh_seed);
    let cases = tc::system_challenges();
    let mut camera = use_signal(|| {
        let v = cases
            .first()
            .map(|c| c.view.tuple())
            .unwrap_or((-5.0, 5.0, -4.0, 4.0));
        Camera::fit(v, SVG_W, SVG_H, 34.0)
    });
    let mut sliders = use_signal(|| {
        cases
            .first()
            .map(|c| c.default_sliders())
            .unwrap_or_default()
    });
    let mut texts = use_signal(|| {
        cases
            .first()
            .map(|c| c.items.iter().map(|it| it.text.clone()).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let mut playing = use_signal(|| cases.first().map(|c| c.autoplay).unwrap_or(false));
    let mut answered = use_signal(|| false);
    let mut chosen = use_signal(|| Option::<usize>::None);
    let mut pan = use_signal(|| Option::<(i32, f64, f64)>::None);
    let mut drag_id = use_signal(|| Option::<String>::None);

    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let Some(ch_ref) = cases.get(idx) else {
        return rsx! {
            div { class: "page", div { class: "empty-panel", h2 { "No System Detective cases available" } } }
        };
    };
    let ch = ch_ref.clone();
    let is_answered = *answered.read();
    let chosen_now = *chosen.read();
    let cam = *camera.read();
    let is_playing = *playing.read();
    let last = idx + 1 >= cases.len();

    // Animated sliders (legacy MathWorld tick: speed * dt, looping clamp).
    use_future(move || async move {
        loop {
            TimeoutFuture::new(33).await;
            if !*playing.read() || *sess.finished.read() {
                continue;
            }
            let case_idx = *sess.index.read();
            let Some(case) = tc::system_challenges().get(case_idx) else {
                continue;
            };
            let mut map = sliders.read().clone();
            let mut moved = false;
            for it in case.items.iter() {
                let Some(sl) = it.slider.as_ref() else {
                    continue;
                };
                if !sl.animate {
                    continue;
                }
                let name = it.text.split('=').next().unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let cur = map.get(&name).copied().unwrap_or(sl.value);
                let span = sl.max - sl.min;
                if span <= 0.0 || sl.speed == 0.0 {
                    continue;
                }
                let mut v = cur + sl.speed * 0.033;
                if sl.looping {
                    if v > sl.max {
                        v = sl.min + ((v - sl.min) % span);
                    }
                    if v < sl.min {
                        v = sl.max - ((sl.max - v) % span);
                    }
                } else {
                    v = v.clamp(sl.min, sl.max);
                }
                map.insert(name, v);
                moved = true;
            }
            if moved {
                sliders.set(map);
            }
        }
    });

    let slider_map = sliders.read().clone();
    let texts_now = texts.read().clone();
    let mut items_now = ch.items.clone();
    for (i, item) in items_now.iter_mut().enumerate() {
        if let Some(t) = texts_now.get(i) {
            item.text = t.clone();
        }
    }
    let lines: Vec<_> = items_now.iter().map(parse_line).collect();
    let scene = build_scene(&lines, &slider_map, cam.bounds());
    let drag_handles = Rc::new(scene.points.clone());
    let clip_id = "trainer-systems-clip";
    let mut svg = svg_shell_start(clip_id, "systems-svg");
    svg.push_str(&svg_grid(&cam, clip_id, true));
    svg.push_str(&render_scene_layer(&scene, &cam, clip_id));
    svg.push_str("</svg>");

    let choose = move |i: usize| {
        if *answered.read() || *sess.finished.read() {
            return;
        }
        let Some(ch_now) = tc::system_challenges().get(*sess.index.read()) else {
            return;
        };
        let ok = ch_now.check_choice(i);
        answered.set(true);
        chosen.set(Some(i));
        sess.record(ctx, "systems", ok, if ok { meta_xp } else { 0 });
    };
    let choose_rc = Rc::new(RefCell::new(choose));

    let next = {
        let cases = cases;
        move || {
            if !*answered.read() || *sess.finished.read() {
                return;
            }
            let cur = *sess.index.read();
            if cur + 1 >= cases.len() {
                sess.finish(ctx);
            } else {
                sess.advance();
                let next_idx = *sess.index.read();
                if let Some(next_ch) = cases.get(next_idx) {
                    load_case_state(
                        next_ch,
                        &mut sliders,
                        &mut texts,
                        &mut playing,
                        &mut camera,
                        &mut answered,
                        &mut chosen,
                        &mut drag_id,
                    );
                    pan.set(None);
                }
            }
        }
    };
    let next_rc = Rc::new(RefCell::new(next));

    use_keydown({
        let choose_rc = choose_rc.clone();
        let next_rc = next_rc.clone();
        move |ev: web_sys::KeyboardEvent| {
            if super::modal_open() {
                return;
            }
            let key = ev.key();
            if key == "Enter" {
                if *answered.read() {
                    ev.prevent_default();
                    (next_rc.borrow_mut())();
                }
                return;
            }
            let Some(ch_now) = tc::system_challenges().get(*sess.index.read()) else {
                return;
            };
            if *answered.read() {
                if key.eq_ignore_ascii_case("r") {
                    camera.set(Camera::fit(ch_now.view.tuple(), SVG_W, SVG_H, 34.0));
                }
                return;
            }
            let lower = key.to_lowercase();
            let mut pick_idx = None;
            if lower.chars().count() == 1 {
                if let Some(c) = lower.chars().next() {
                    if c.is_ascii_alphabetic() && c != 'r' {
                        let i = (c as u8).saturating_sub(b'a') as usize;
                        if i < ch_now.options.len() {
                            pick_idx = Some(i);
                        }
                    }
                }
            }
            if let Ok(n) = key.parse::<usize>() {
                if n >= 1 && n <= ch_now.options.len() {
                    pick_idx = Some(n - 1);
                }
            }
            if let Some(i) = pick_idx {
                ev.prevent_default();
                (choose_rc.borrow_mut())(i);
                return;
            }
            if key.eq_ignore_ascii_case("r") {
                camera.set(Camera::fit(ch_now.view.tuple(), SVG_W, SVG_H, 34.0));
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            let _ = fresh_seed();
            sess.restart();
            if let Some(first) = tc::system_challenges().first() {
                load_case_state(
                    first,
                    &mut sliders,
                    &mut texts,
                    &mut playing,
                    &mut camera,
                    &mut answered,
                    &mut chosen,
                    &mut drag_id,
                );
                pan.set(None);
            }
        }
    };

    let letters = ["A", "B", "C", "D", "E"];
    let feedback_title = if is_answered {
        if chosen_now == Some(ch.correct) {
            "Sharp eye — that’s right.".to_string()
        } else {
            format!(
                "Not quite — the answer is {}.",
                letters.get(ch.correct).copied().unwrap_or("?")
            )
        }
    } else {
        String::new()
    };
    let wrong_extra = if is_answered && chosen_now != Some(ch.correct) {
        Some(format!(
            "Correct answer: {} — {}",
            letters.get(ch.correct).copied().unwrap_or("?"),
            ch.options.get(ch.correct).cloned().unwrap_or_default()
        ))
    } else {
        None
    };
    let title = ch.title.clone();
    let intro = ch.intro.clone();
    let formula = ch.formula.clone();
    let question = ch.question.clone();
    let explanation = ch.explanation.clone();
    let tag = ch.tag.clone();
    let autoplay = ch.autoplay;
    let hint_text = if autoplay {
        "Live system: drag to pan, scroll to zoom, drag points to reshape — even while it plays"
    } else {
        "Explore the graph: drag to pan, scroll to zoom, drag free points to reshape"
    };
    let chip_live = if autoplay && is_playing {
        "live-dot is-live"
    } else {
        "live-dot"
    };
    let options = ch.options.clone();

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "You read each system before choosing — that is exactly how mathematicians explore a conjecture.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "CASE {idx + 1} OF {total} · VISUAL QUIZ" }
                            h2 { class: "round-title", "{title}" }
                            p { class: "round-sub", "{intro}" }
                        }
                        div { class: "system-formula",
                            span { class: "mini-label", "THE SYSTEM" }
                            div { class: "formula-code", "{formula}" }
                        }
                        div { class: "system-question", "{question}" }
                        if !is_answered {
                            div { class: "choice-list",
                                for (i, opt) in options.iter().enumerate() {
                                    {
                                        let sc = choose_rc.clone();
                                        let letter = letters.get(i).copied().unwrap_or("?");
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: "choice-btn",
                                                onclick: move |_| (sc.borrow_mut())(i),
                                                span { class: "choice-letter", "{letter}" }
                                                span { class: "choice-text", "{opt}" }
                                                span { class: "choice-key", "{i + 1}" }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "round-foot-note",
                                "🖱 Use the live graph as evidence. Choose with "
                                kbd { "A" }
                                "–"
                                kbd { "D" }
                                " or "
                                kbd { "1" }
                                "–"
                                kbd { "4" }
                                "."
                            }
                        } else {
                            div { class: "choice-list is-answered",
                                for (i, opt) in options.iter().enumerate() {
                                    {
                                        let is_correct_opt = i == ch.correct;
                                        let is_chosen_wrong = chosen_now == Some(i) && !is_correct_opt;
                                        let cls = if is_correct_opt {
                                            "choice-btn is-correct"
                                        } else if is_chosen_wrong {
                                            "choice-btn is-wrong"
                                        } else {
                                            "choice-btn is-muted"
                                        };
                                        let mark = if is_correct_opt { "✓" } else if is_chosen_wrong { "✕" } else { "" };
                                        let letter = letters.get(i).copied().unwrap_or("?");
                                        rsx! {
                                            div { class: "{cls}",
                                                span { class: "choice-letter", "{letter}" }
                                                span { class: "choice-text", "{opt}" }
                                                span { class: "choice-mark", "{mark}" }
                                            }
                                        }
                                    }
                                }
                            }
                            {feedback_card(chosen_now == Some(ch.correct), feedback_title, explanation, wrong_extra)}
                            button {
                                class: "btn btn-primary btn-lg btn-block",
                                onclick: {
                                    let next_rc = next_rc.clone();
                                    move |_| (next_rc.borrow_mut())()
                                },
                                if last { "See my results" } else { "Next case" }
                                " → "
                                kbd { "Enter" }
                            }
                        }
                    }
                    section { class: "session-stage",
                        section { class: "canvas-panel system-canvas-panel", "aria-label": "Live system graph",
                            div {
                                class: "trainer-svg-wrap",
                                onpointerdown: move |e: PointerEvent| {
                                    let Some((px, py)) = pointer_local(&e) else {
                                        return;
                                    };
                                    let cam_now = *camera.read();
                                    let mut best: Option<(String, f64)> = None;
                                    for h in drag_handles.iter().filter(|h| h.draggable) {
                                        let (hx, hy) = cam_now.project(h.x, h.y);
                                        let d = ((px - hx).powi(2) + (py - hy).powi(2)).sqrt();
                                        if d <= (h.radius + 9.0).max(15.0)
                                            && best.as_ref().map(|b| d < b.1).unwrap_or(true)
                                        {
                                            best = Some((h.item_id.clone(), d));
                                        }
                                    }
                                    if let Some((id, _)) = best {
                                        capture_pointer(&e);
                                        drag_id.set(Some(id));
                                        pan.set(None);
                                        e.prevent_default();
                                        return;
                                    }
                                    capture_pointer(&e);
                                    pan.set(Some((e.data().pointer_id(), px, py)));
                                    e.prevent_default();
                                },
                                onpointermove: move |e: PointerEvent| {
                                    let dragging = drag_id.read().clone();
                                    if let Some(id) = dragging {
                                        if let Some((px, py)) = pointer_local(&e) {
                                            let cam_now = *camera.read();
                                            let (wx, wy) = cam_now.unproject(px, py);
                                            let case_idx = *sess.index.read();
                                            if let Some(case) = tc::system_challenges().get(case_idx) {
                                                if let Some(item_idx) =
                                                    case.items.iter().position(|it| it.id == id)
                                                {
                                                    let mut ts = texts;
                                                    let mut arr = ts.read().clone();
                                                    let cur = arr.get(item_idx).cloned().unwrap_or_default();
                                                    let next = point_drag_text(&cur, wx, wy);
                                                    if arr.get(item_idx) != Some(&next) {
                                                        arr[item_idx] = next;
                                                        ts.set(arr);
                                                    }
                                                }
                                            }
                                        }
                                        return;
                                    }
                                    let pan_now = *pan.read();
                                    if let Some((pid, lx, ly)) = pan_now {
                                        if pid == e.data().pointer_id() {
                                            if let Some((px, py)) = pointer_local(&e) {
                                                let mut c = *camera.read();
                                                c.pan_pixels(px - lx, py - ly);
                                                camera.set(c);
                                                pan.set(Some((pid, px, py)));
                                            }
                                        }
                                    }
                                },
                                onpointerup: move |e: PointerEvent| {
                                    release_pointer(&e);
                                    pan.set(None);
                                    drag_id.set(None);
                                },
                                onpointercancel: move |e: PointerEvent| {
                                    release_pointer(&e);
                                    pan.set(None);
                                    drag_id.set(None);
                                },
                                onwheel: move |e: WheelEvent| {
                                    e.prevent_default();
                                    if let Some((px, py)) = wheel_local(&e) {
                                        let dy = wheel_delta_y(&e);
                                        let factor = if dy < 0.0 { 1.18 } else { 0.85 };
                                        let mut c = *camera.read();
                                        c.zoom_at(factor, px, py);
                                        camera.set(c);
                                    }
                                },
                                dangerous_inner_html: "{svg}"
                            }
                            div { class: "canvas-overlay-top",
                                div { class: "system-chip",
                                    span { class: "{chip_live}" }
                                    span { "◉ {tag}" }
                                }
                                div { class: "canvas-tools",
                                    button {
                                        class: "tool-btn",
                                        title: "Zoom in",
                                        onclick: move |_| {
                                            let mut c = *camera.read();
                                            c.zoom_by(1.25);
                                            camera.set(c);
                                        },
                                        "＋"
                                    }
                                    button {
                                        class: "tool-btn",
                                        title: "Zoom out",
                                        onclick: move |_| {
                                            let mut c = *camera.read();
                                            c.zoom_by(0.8);
                                            camera.set(c);
                                        },
                                        "−"
                                    }
                                    button {
                                        class: "tool-btn",
                                        title: "Reset view (R)",
                                        onclick: move |_| {
                                            if let Some(c) = tc::system_challenges().get(*sess.index.read()) {
                                                camera.set(Camera::fit(c.view.tuple(), SVG_W, SVG_H, 34.0));
                                            }
                                        },
                                        "↺"
                                    }
                                }
                            }
                            div { class: "canvas-hint",
                                span { class: "hint-dot" }
                                span { "{hint_text}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
