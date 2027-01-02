//! Function Forge — build a function from a base shape and stacked
//! transformation blocks until the live curve matches the amber target.

use super::{
    capture_pointer, feedback_card, hint_box, pointer_local, release_pointer, sample_function_path,
    session_top, summary_panel, svg_grid, svg_shell_start, use_keydown, use_trainer_session,
    wheel_delta_y, wheel_local, Camera, SVG_H, SVG_W,
};
use crate::state::{fresh_seed, AppCtx};
use dioxus::prelude::*;
use mathnx_content::trainer_challenges as tc;
use mathnx_content::trainer_challenges::{ForgeBlock, ForgeChallenge, ForgeMatch};
use std::cell::RefCell;
use std::rc::Rc;

const PALETTE: [&str; 8] = [
    "shiftR", "shiftL", "shiftU", "shiftD", "scaleV", "scaleH", "reflectX", "reflectY",
];

fn palette_label(id: &str) -> &'static str {
    match id {
        "shiftR" => "Right",
        "shiftL" => "Left",
        "shiftU" => "Up",
        "shiftD" => "Down",
        "scaleV" => "Stretch y",
        "scaleH" => "Stretch x",
        "reflectX" => "Flip x",
        "reflectY" => "Flip y",
        _ => "Transform",
    }
}

fn current_challenge(
    challenges: Signal<Vec<ForgeChallenge>>,
    idx: usize,
) -> Option<ForgeChallenge> {
    challenges.read().get(idx).cloned()
}

#[component]
pub(crate) fn ForgeView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("forge").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let meta_xp = meta.xp;
    let sess = use_trainer_session();
    let seed0 = use_hook(fresh_seed);
    let mut challenges = use_signal(move || {
        tc::pick_forge_challenges(&seed0)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>()
    });
    let first_view = tc::forge_challenges()
        .first()
        .map(|c| c.view.tuple())
        .unwrap_or((-3.4, 6.4, -3.2, 7.6));
    let mut camera = use_signal(move || Camera::fit(first_view, SVG_W, SVG_H, 34.0));
    let mut base = use_signal(|| "square".to_string());
    let mut blocks = use_signal(Vec::<ForgeBlock>::new);
    let mut hint_open = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<bool>::None);
    let mut first_checked = use_signal(|| false);
    let mut solved = use_signal(|| false);
    let mut invalid_block = use_signal(|| Option::<usize>::None);
    let mut pan = use_signal(|| Option::<(i32, f64, f64)>::None);

    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let Some(ch) = current_challenge(challenges, idx) else {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel", h2 { "No Forge challenges available" } }
            }
        };
    };
    let is_solved = *solved.read();
    let is_hint = *hint_open.read();
    let fb = *feedback.read();
    let base_now = base.read().clone();
    let blocks_now = blocks.read().clone();
    let expr = tc::build_forge_expression(&base_now, &blocks_now);
    let pretty = tc::pretty_forge_expr(&expr);
    let match_res: ForgeMatch = tc::compute_forge_match(&expr, &ch.target_expr, &ch.view);
    let last = idx + 1 >= challenges.read().len().max(1);
    let cam = *camera.read();
    let invalid_idx = *invalid_block.read();
    let first_done = *first_checked.read();

    // ── SVG scene: grid + amber target + live user curve ─────────────────────
    let clip_id = "trainer-forge-clip";
    let mut svg = svg_shell_start(clip_id, "forge-svg");
    svg.push_str(&svg_grid(&cam, clip_id, true));
    svg.push_str(&format!("<g clip-path=\"url(#{clip_id})\">"));
    svg.push_str(&sample_function_path(
        &ch.target_expr,
        &cam,
        "#E29212",
        3.2,
        Some("9 7"),
    ));
    svg.push_str(&sample_function_path(
        &expr,
        &cam,
        if is_solved { "#0E9E7B" } else { "#3B63F6" },
        3.0,
        None,
    ));
    svg.push_str("</g></svg>");

    let match_pill_text = if is_solved {
        "Exact match".to_string()
    } else if match_res.pass {
        "Ready to check!".to_string()
    } else {
        format!("Match {}%", match_res.pct)
    };
    let match_pill_cls = if is_solved || match_res.pass {
        "match-pill is-perfect"
    } else if match_res.pct >= 70 {
        "match-pill is-close"
    } else {
        "match-pill"
    };
    let bar_width = if match_res.pass { 100 } else { match_res.pct };

    // ── check / next handler shared by button + Enter ────────────────────────
    let check_or_next = move || {
        if *sess.finished.read() {
            return;
        }
        if *solved.read() {
            let count = challenges.read().len();
            let cur = *sess.index.read();
            if cur + 1 >= count {
                sess.finish(ctx);
            } else {
                sess.advance();
                let next_idx = *sess.index.read();
                base.set("square".to_string());
                blocks.set(Vec::new());
                first_checked.set(false);
                solved.set(false);
                hint_open.set(false);
                feedback.set(None);
                invalid_block.set(None);
                if let Some(nch) = challenges.read().get(next_idx).cloned() {
                    camera.set(Camera::fit(nch.view.tuple(), SVG_W, SVG_H, 34.0));
                }
            }
            return;
        }
        let Some(ch_now) = challenges.read().get(*sess.index.read()).cloned() else {
            return;
        };
        let expr_now = tc::build_forge_expression(&base.read(), &blocks.read());
        let pass = tc::compute_forge_match(&expr_now, &ch_now.target_expr, &ch_now.view).pass;
        if !*first_checked.read() {
            first_checked.set(true);
            sess.record(ctx, "forge", pass, if pass { meta_xp } else { 0 });
        }
        if pass {
            solved.set(true);
            feedback.set(Some(true));
        } else {
            feedback.set(Some(false));
        }
    };
    let check_rc = Rc::new(RefCell::new(check_or_next));

    // ── keyboard shortcuts (Enter check/next, H hint, R/+/- camera) ──────────
    use_keydown({
        let check_rc = check_rc.clone();
        move |ev: web_sys::KeyboardEvent| {
            if super::modal_open() {
                return;
            }
            let key = ev.key();
            if key == "Enter" {
                ev.prevent_default();
                (check_rc.borrow_mut())();
                return;
            }
            if key.eq_ignore_ascii_case("h") {
                ev.prevent_default();
                hint_open.set(!hint_open());
                return;
            }
            if crate::api::active_element_is_text_input() {
                return;
            }
            if key.eq_ignore_ascii_case("r") {
                if let Some(ch_now) = challenges.read().get(*sess.index.read()).cloned() {
                    camera.set(Camera::fit(ch_now.view.tuple(), SVG_W, SVG_H, 34.0));
                }
            } else if key == "+" || key == "=" {
                let mut c = *camera.read();
                c.zoom_by(1.2);
                camera.set(c);
            } else if key == "-" || key == "_" {
                let mut c = *camera.read();
                c.zoom_by(0.8);
                camera.set(c);
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            let s = fresh_seed();
            let picked: Vec<ForgeChallenge> =
                tc::pick_forge_challenges(&s).into_iter().cloned().collect();
            let first_v = picked
                .first()
                .map(|c| c.view.tuple())
                .unwrap_or((-3.4, 6.4, -3.2, 7.6));
            challenges.set(picked);
            sess.restart();
            base.set("square".to_string());
            blocks.set(Vec::new());
            hint_open.set(false);
            feedback.set(None);
            first_checked.set(false);
            solved.set(false);
            invalid_block.set(None);
            pan.set(None);
            camera.set(Camera::fit(first_v, SVG_W, SVG_H, 34.0));
        }
    };

    let base_shapes = tc::base_shapes();
    let has_blocks = !blocks_now.is_empty();
    let hint_text = ch.hint.clone();
    let brief = ch.brief.clone();
    let title = ch.title.clone();
    let target_hint = ch.hint.clone();
    let reset_puzzle = move |_| {
        if *solved.read() {
            return;
        }
        base.set("square".to_string());
        blocks.set(Vec::new());
        feedback.set(None);
        invalid_block.set(None);
    };

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "You built every curve from basic shapes and transformations — that is function fluency.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "CURVE PUZZLE {idx + 1} OF {total}" }
                            h2 { class: "round-title", "{title}" }
                            p { class: "round-sub", "{brief} Stack blocks so your curve lands exactly on the amber target." }
                        }
                        div { class: "forge-formula-card",
                            div { class: "formula-head",
                                span { class: "mini-label", "YOUR FUNCTION" }
                                span { class: "{match_pill_cls}", "{match_pill_text}" }
                            }
                            div { class: "forge-formula",
                                span { class: "fx-prefix", "f(x) =" }
                                " {pretty}"
                            }
                            div { class: "match-bar",
                                span {
                                    class: if match_res.pass || is_solved { "is-perfect" } else { "" },
                                    style: "width:{bar_width}%;",
                                }
                            }
                        }
                        div { class: "forge-section",
                            div { class: "block-head",
                                span { class: "mini-label", "1 · Base shape" }
                                span { class: "mini-hint", "pick the family" }
                            }
                            div { class: "base-grid",
                                for b in base_shapes.iter() {
                                    {
                                        let id = b.id.clone();
                                        let active = base_now == b.id;
                                        let label = b.label.clone();
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: if active { "base-btn is-active" } else { "base-btn" },
                                                onclick: move |_| {
                                                    if !*solved.read() {
                                                        base.set(id.clone());
                                                    }
                                                },
                                                "{label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "forge-section",
                            div { class: "block-head",
                                span { class: "mini-label", "2 · Stack transforms" }
                                span { class: "mini-hint", "applied top to bottom" }
                            }
                            div { class: "forge-stack",
                                if !has_blocks {
                                    div { class: "stack-empty",
                                        "No transforms yet — your curve is the plain base shape. Add a block from the tray below."
                                    }
                                } else {
                                    for (bi, blk) in blocks_now.iter().enumerate() {
                                        {
                                            let def = tc::block_def(&blk.kind).cloned().unwrap_or_default();
                                            let group = def.group.clone();
                                            let kind_c = blk.kind.clone();
                                            let label = def.label.clone();
                                            let arrow = def.arrow.clone();
                                            let has_value = def.has_value;
                                            let val_str = tc::format_forge_num(blk.value.unwrap_or(0.0));
                                            let invalid = invalid_idx == Some(bi);
                                            rsx! {
                                                div { class: "stack-block group-{group}",
                                                    span { class: "stack-num", "{bi + 1}" }
                                                    span { class: "stack-arrow", "{arrow}" }
                                                    span { class: "stack-label", "{label}" }
                                                    if has_value {
                                                        label { class: "stack-value",
                                                            span { if group == "scale" { "×" } else { "by" } }
                                                            input {
                                                                r#type: "number",
                                                                inputmode: "decimal",
                                                                step: "0.25",
                                                                min: if group == "scale" { "0.05" } else { "0" },
                                                                value: "{val_str}",
                                                                class: if invalid { "is-invalid" } else { "" },
                                                                "aria-label": "{label} amount",
                                                                oninput: move |e: FormEvent| {
                                                                    if *solved.read() {
                                                                        return;
                                                                    }
                                                                    let Ok(v) = e.value().trim().parse::<f64>() else {
                                                                        invalid_block.set(Some(bi));
                                                                        return;
                                                                    };
                                                                    if !v.is_finite() {
                                                                        invalid_block.set(Some(bi));
                                                                        return;
                                                                    }
                                                                    let valid = if let Some(d) = tc::block_def(&kind_c) {
                                                                        if d.group == "scale" {
                                                                            v >= d.min.unwrap_or(0.05)
                                                                        } else {
                                                                            v >= 0.0
                                                                        }
                                                                    } else {
                                                                        false
                                                                    };
                                                                    if !valid {
                                                                        invalid_block.set(Some(bi));
                                                                        return;
                                                                    }
                                                                    let mut bs = blocks;
                                                                    let mut next = bs.read().clone();
                                                                    if let Some(b) = next.get_mut(bi) {
                                                                        b.value = Some(v);
                                                                    }
                                                                    bs.set(next);
                                                                    invalid_block.set(None);
                                                                },
                                                            }
                                                        }
                                                    } else {
                                                        span { class: "stack-novalue", "flip it" }
                                                    }
                                                    button {
                                                        r#type: "button",
                                                        class: "stack-remove",
                                                        title: "Remove block",
                                                        "aria-label": "Remove block",
                                                        onclick: move |_| {
                                                            if *solved.read() {
                                                                return;
                                                            }
                                                            let mut bs = blocks;
                                                            let mut next = bs.read().clone();
                                                            if bi < next.len() {
                                                                next.remove(bi);
                                                            }
                                                            bs.set(next);
                                                            invalid_block.set(None);
                                                        },
                                                        "✕"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "forge-palette",
                                for pid in PALETTE {
                                    {
                                        let pid_s = pid.to_string();
                                        let def = tc::block_def(pid).cloned().unwrap_or_default();
                                        let group = def.group.clone();
                                        let arrow = def.arrow.clone();
                                        let label = palette_label(pid).to_string();
                                        let title_attr = def.label.clone();
                                        rsx! {
                                            button {
                                                r#type: "button",
                                                class: "palette-btn group-{group}",
                                                title: "{title_attr}",
                                                onclick: move |_| {
                                                    if *solved.read() {
                                                        return;
                                                    }
                                                    let def = tc::block_def(&pid_s).cloned().unwrap_or_default();
                                                    let block = ForgeBlock {
                                                        kind: pid_s.clone(),
                                                        value: if def.has_value {
                                                            Some(def.default.unwrap_or(1.0))
                                                        } else {
                                                            None
                                                        },
                                                    };
                                                    let mut bs = blocks;
                                                    let mut next = bs.read().clone();
                                                    next.push(block);
                                                    bs.set(next);
                                                    invalid_block.set(None);
                                                },
                                                span { class: "pal-arrow", "{arrow}" }
                                                span { "{label}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(kind) = fb {
                            if kind {
                                {
                                    let body = format!(
                                        "Your function is f(x) = {}. {}",
                                        tc::pretty_forge_expr(&tc::build_forge_expression(&base_now, &blocks_now)),
                                        target_hint
                                    );
                                    feedback_card(true, "Exact match!".to_string(), body, None)
                                }
                            } else {
                                {
                                    feedback_card(
                                        false,
                                        "Not a match yet".to_string(),
                                        format!(
                                            "Your curve is at {}%. Compare the vertex, direction, stretch or period with the amber target and adjust a block.",
                                            match_res.pct
                                        ),
                                        None,
                                    )
                                }
                            }
                        }
                        if is_hint {
                            {hint_box(hint_text.clone())}
                        }
                        div { class: "forge-actions",
                            button {
                                class: if is_solved { "btn btn-primary btn-lg is-success" } else { "btn btn-primary btn-lg" },
                                onclick: {
                                    let check_rc = check_rc.clone();
                                    move |_| (check_rc.borrow_mut())()
                                },
                                if is_solved {
                                    if last { "See my results" } else { "Next curve" }
                                } else if first_done {
                                    "Check again"
                                } else {
                                    "Check function"
                                }
                                " "
                                kbd { "Enter" }
                            }
                            button {
                                class: if is_hint { "btn btn-ghost btn-lg is-active" } else { "btn btn-ghost btn-lg" },
                                onclick: move |_| hint_open.set(!hint_open()),
                                "💡 Hint"
                            }
                            button {
                                class: "btn btn-ghost btn-icon",
                                title: "Reset this puzzle",
                                "aria-label": "Reset this puzzle",
                                onclick: reset_puzzle,
                                "↺"
                            }
                        }
                        div { class: "round-foot-note",
                            "⌨ Click a transform to stack it, then edit its number. "
                            kbd { "Enter" }
                            " checks. "
                            kbd { "H" }
                            " toggles a hint."
                        }
                    }
                    section { class: "session-stage",
                        section { class: "canvas-panel forge-canvas-panel", "aria-label": "Function graph",
                            div {
                                class: "trainer-svg-wrap",
                                onpointerdown: move |e: PointerEvent| {
                                    if let Some((px, py)) = pointer_local(&e) {
                                        capture_pointer(&e);
                                        pan.set(Some((e.data().pointer_id(), px, py)));
                                        e.prevent_default();
                                    }
                                },
                                onpointermove: move |e: PointerEvent| {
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
                                },
                                onpointercancel: move |e: PointerEvent| {
                                    release_pointer(&e);
                                    pan.set(None);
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
                                div { class: "forge-legend",
                                    span { i { class: "sw target" } "target curve" }
                                    span { i { class: "sw yours" } "your f(x)" }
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
                                            if let Some(ch_now) = challenges
                                                .read()
                                                .get(*sess.index.read())
                                                .cloned()
                                            {
                                                camera.set(Camera::fit(ch_now.view.tuple(), SVG_W, SVG_H, 34.0));
                                            }
                                        },
                                        "↺"
                                    }
                                }
                            }
                            div { class: "canvas-hint forge-hintbar",
                                span { class: "hint-dot" }
                                span { "Drag the plane to pan · scroll to zoom · match the amber target curve" }
                            }
                        }
                    }
                }
            }
        }
    }
}
