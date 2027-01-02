//! Number Line — drag the endpoints of a number line (markers 0…4) onto the
//! amber target. Covers reposition, stretch, reflection, shear and composites.

use super::{
    capture_pointer, feedback_card, fmt_digits, hint_box, pointer_local, release_pointer,
    session_top, summary_panel, svg_escape, svg_grid, svg_shell_start, use_keydown,
    use_trainer_session, wheel_delta_y, wheel_local, Camera, SVG_H, SVG_W,
};
use crate::state::{fresh_seed, AppCtx};
use dioxus::prelude::*;
use mathnx_content::trainer_challenges as tc;
use mathnx_content::trainer_challenges::NumberLineChallenge;
use std::cell::RefCell;
use std::rc::Rc;

const NL_HOME: (f64, f64, f64, f64) = (-5.2, 7.2, -3.1, 3.1);

fn load_round_state(
    ch: &NumberLineChallenge,
    start: &mut Signal<(f64, f64)>,
    end: &mut Signal<(f64, f64)>,
    solved: &mut Signal<bool>,
    hint_open: &mut Signal<bool>,
    drag: &mut Signal<Option<char>>,
    hover: &mut Signal<Option<char>>,
    camera: &mut Signal<Camera>,
    pan: &mut Signal<Option<(i32, f64, f64)>>,
) {
    start.set((ch.start.x, ch.start.y));
    end.set((ch.end.x, ch.end.y));
    solved.set(false);
    hint_open.set(false);
    drag.set(None);
    hover.set(None);
    pan.set(None);
    camera.set(Camera::fit(NL_HOME, SVG_W, SVG_H, 20.0));
}

fn find_handle(pt: (f64, f64), cam: &Camera, start: (f64, f64), end: (f64, f64)) -> Option<char> {
    let (ax, ay) = cam.project(start.0, start.1);
    let (bx, by) = cam.project(end.0, end.1);
    let da = ((pt.0 - ax).powi(2) + (pt.1 - ay).powi(2)).sqrt();
    let db = ((pt.0 - bx).powi(2) + (pt.1 - by).powi(2)).sqrt();
    let mut best: Option<(char, f64)> = None;
    if da < 24.0 {
        best = Some(('a', da));
    }
    if db < 24.0 && best.map(|b| db < b.1).unwrap_or(true) {
        best = Some(('b', db));
    }
    best.map(|b| b.0)
}

fn loop_tag_svg(x: f64, y: f64, text: &str, color: &str) -> String {
    let w = text.chars().count() as f64 * 6.8 + 20.0;
    let h = 22.0;
    let bx = (x - w / 2.0).clamp(6.0, (SVG_W - w - 6.0).max(6.0));
    let by = (y - h / 2.0).clamp(6.0, (SVG_H - h - 6.0).max(6.0));
    format!(
        "<g><rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.95\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11.5\" font-weight=\"700\" fill=\"{color}\" font-family=\"var(--font-sans)\">{}</text></g>",
        bx + 10.0,
        by + h / 2.0,
        bx + 18.0,
        by + 15.5,
        svg_escape(text)
    )
}

fn loop_pill_svg(cx: f64, cy: f64, text: &str, color: &str) -> String {
    let w = text.chars().count() as f64 * 6.4 + 16.0;
    let h = 22.0;
    let bx = (cx - w / 2.0).clamp(6.0, (SVG_W - w - 6.0).max(6.0));
    let by = (cy - h / 2.0).clamp(6.0, (SVG_H - h - 6.0).max(6.0));
    format!(
        "<g><rect x=\"{bx:.1}\" y=\"{by:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.95\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"600\" fill=\"{color}\" font-family=\"var(--font-mono)\">{}</text></g>",
        bx + 8.0,
        by + 15.5,
        svg_escape(text)
    )
}

fn render_numberline_svg(
    ch: &NumberLineChallenge,
    start: (f64, f64),
    end: (f64, f64),
    cam: &Camera,
    solved: bool,
    drag: Option<char>,
    hover: Option<char>,
) -> String {
    let clip_id = "trainer-nl-clip";
    let mut svg = svg_shell_start(clip_id, "nl-svg");
    svg.push_str(&svg_grid(cam, clip_id, true));
    svg.push_str(&format!("<g clip-path=\"url(#{clip_id})\">"));

    // Original line ghost.
    let (oax, oay) = cam.project(ch.start.x, ch.start.y);
    let (obx, oby) = cam.project(ch.end.x, ch.end.y);
    svg.push_str(&format!(
        "<line x1=\"{oax:.1}\" y1=\"{oay:.1}\" x2=\"{obx:.1}\" y2=\"{oby:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"2\" stroke-dasharray=\"3 6\" opacity=\"0.55\"/>"
    ));

    // Target line and markers.
    let (tax, tay) = cam.project(ch.target.a.x, ch.target.a.y);
    let (tbx, tby) = cam.project(ch.target.b.x, ch.target.b.y);
    svg.push_str(&format!(
        "<line x1=\"{tax:.1}\" y1=\"{tay:.1}\" x2=\"{tbx:.1}\" y2=\"{tby:.1}\" stroke=\"#E29212\" stroke-width=\"4\" stroke-linecap=\"round\" stroke-dasharray=\"10 9\"/>"
    ));
    let target_markers = tc::numberline_target_markers(ch);
    let tdx = tbx - tax;
    let tdy = tby - tay;
    let tlen = (tdx * tdx + tdy * tdy).sqrt().max(1.0);
    let mut tnx = -tdy / tlen;
    let mut tny = tdx / tlen;
    if tny < 0.0 {
        tnx = -tnx;
        tny = -tny;
    }
    for (i, (mx, my)) in target_markers.iter().enumerate() {
        let (px, py) = cam.project(*mx, *my);
        svg.push_str(&format!(
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"9.5\" fill=\"var(--amber-soft)\" stroke=\"#E29212\" stroke-width=\"2.6\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"700\" fill=\"#E29212\" text-anchor=\"middle\" dominant-baseline=\"central\" font-family=\"var(--font-sans)\">{i}</text>",
            px + tnx * 22.0,
            py + tny * 22.0
        ));
    }

    // Active line.
    let active_color = if solved { "#0E9E7B" } else { "#3B63F6" };
    let (ax, ay) = cam.project(start.0, start.1);
    let (bx, by) = cam.project(end.0, end.1);
    svg.push_str(&format!(
        "<line x1=\"{ax:.1}\" y1=\"{ay:.1}\" x2=\"{bx:.1}\" y2=\"{by:.1}\" stroke=\"{active_color}\" stroke-width=\"4.5\" stroke-linecap=\"round\"/>"
    ));
    let dx = bx - ax;
    let dy = by - ay;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let nx = -dy / len;
    let ny = dx / len;
    let markers = tc::numberline_markers(start, end);
    for (i, (mx, my)) in markers.iter().enumerate() {
        let (px, py) = cam.project(*mx, *my);
        let is_handle = i == 0 || i == tc::NUMBERLINE_STEPS;
        let tick_len = if is_handle { 14.0 } else { 8.0 };
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{active_color}\" stroke-width=\"{}\" stroke-linecap=\"round\"/>",
            px - nx * tick_len,
            py - ny * tick_len,
            px + nx * tick_len,
            py + ny * tick_len,
            if is_handle { 3.0 } else { 2.2 }
        ));
        svg.push_str(&format!(
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{}\" fill=\"{active_color}\" stroke=\"var(--panel)\" stroke-width=\"2.2\"/>",
            if is_handle { 11.0 } else { 7.5 }
        ));
        svg.push_str(&format!(
            "<text x=\"{px:.1}\" y=\"{py:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"{}\" font-weight=\"800\" fill=\"#FFFFFF\" font-family=\"var(--font-sans)\">{i}</text>",
            if is_handle { 11.5 } else { 10.0 }
        ));
    }

    // Handles outside halo + coordinate pills.
    for which in ['a', 'b'] {
        let (px, py) = if which == 'a' { (ax, ay) } else { (bx, by) };
        let active = drag == Some(which) || hover == Some(which);
        let halo_fill = if active {
            if solved {
                "rgba(14,158,123,0.20)"
            } else {
                "rgba(59,99,246,0.20)"
            }
        } else if solved {
            "rgba(14,158,123,0.12)"
        } else {
            "rgba(59,99,246,0.10)"
        };
        svg.push_str(&format!(
            "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{}\" fill=\"{halo_fill}\" stroke=\"{active_color}\" stroke-width=\"{}\"/>",
            if active { 19.0 } else { 17.0 },
            if active { 2.6 } else { 2.0 }
        ));
        let val = if which == 'a' { start } else { end };
        let pill = format!(
            "T({}) = ({}, {})",
            if which == 'a' {
                0
            } else {
                tc::NUMBERLINE_STEPS
            },
            fmt_digits(val.0, 2),
            fmt_digits(val.1, 2)
        );
        svg.push_str(&loop_pill_svg(px, py + 36.0, &pill, active_color));
    }

    // Tags for target/active lines.
    if !solved {
        let mid = (tax + tbx) / 2.0;
        let midy = (tay + tby) / 2.0;
        svg.push_str(&loop_tag_svg(
            mid - tnx * 28.0,
            midy - tny * 28.0,
            "target",
            "#E29212",
        ));
    }
    let mid = (ax + bx) / 2.0;
    let midy = (ay + by) / 2.0;
    let mut anx = -dy / len;
    let mut any = dx / len;
    if any > 0.0 {
        anx = -anx;
        any = -any;
    }
    svg.push_str(&loop_tag_svg(
        mid + anx * 28.0,
        midy + any * 28.0,
        if solved { "matched" } else { "your line" },
        active_color,
    ));

    if solved {
        svg.push_str(&format!(
            "<circle cx=\"{mid:.1}\" cy=\"{midy:.1}\" r=\"22\" fill=\"#0E9E7B\" stroke=\"var(--panel)\" stroke-width=\"3.5\"/><path d=\"M {:.1} {midy:.1} L {:.1} {:.1} L {:.1} {:.1}\" fill=\"none\" stroke=\"#fff\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            mid - 8.0,
            mid - 2.0,
            midy + 6.0,
            mid + 9.0,
            midy - 6.0
        ));
    }
    svg.push_str("</g></svg>");
    svg
}

#[component]
pub(crate) fn NumberLineView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("numberline").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let meta_xp = meta.xp;
    let sess = use_trainer_session();
    let _seed = use_hook(fresh_seed);
    let cases = tc::numberline_challenges();
    let init_start = cases
        .first()
        .map(|c| (c.start.x, c.start.y))
        .unwrap_or((0.0, 0.0));
    let init_end = cases
        .first()
        .map(|c| (c.end.x, c.end.y))
        .unwrap_or((4.0, 0.0));
    let mut start = use_signal(move || init_start);
    let mut end = use_signal(move || init_end);
    let mut solved = use_signal(|| false);
    let mut hint_open = use_signal(|| false);
    let mut drag = use_signal(|| Option::<char>::None);
    let mut hover = use_signal(|| Option::<char>::None);
    let mut camera = use_signal(|| Camera::fit(NL_HOME, SVG_W, SVG_H, 20.0));
    let mut pan = use_signal(|| Option::<(i32, f64, f64)>::None);

    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let Some(ch_ref) = cases.get(idx) else {
        return rsx! {
            div { class: "page", div { class: "empty-panel", h2 { "No Number Line challenges available" } } }
        };
    };
    let ch: NumberLineChallenge = ch_ref.clone();
    let is_solved = *solved.read();
    let is_hint = *hint_open.read();
    let drag_now = *drag.read();
    let hover_now = *hover.read();
    let start_now = *start.read();
    let end_now = *end.read();
    let cam = *camera.read();
    let last = idx + 1 >= cases.len();

    let markers = tc::numberline_markers(start_now, end_now);
    let target_markers = tc::numberline_target_markers(&ch);
    let aligned = tc::numberline_alignment(start_now, end_now, &ch.target);
    let marker_ok: Vec<bool> = markers
        .iter()
        .zip(target_markers.iter())
        .map(|((x1, y1), (x2, y2))| {
            let dx = x1 - x2;
            let dy = y1 - y2;
            (dx * dx + dy * dy).sqrt() <= tc::NUMBERLINE_TOL
        })
        .collect();
    let vx = (end_now.0 - start_now.0) / tc::NUMBERLINE_STEPS as f64;
    let vy = (end_now.1 - start_now.1) / tc::NUMBERLINE_STEPS as f64;
    let svg = render_numberline_svg(
        &ch, start_now, end_now, &cam, is_solved, drag_now, hover_now,
    );

    let next = {
        let cases = cases;
        move || {
            if !*solved.read() || *sess.finished.read() {
                return;
            }
            let cur = *sess.index.read();
            if cur + 1 >= cases.len() {
                sess.finish(ctx);
            } else {
                sess.advance();
                let next_idx = *sess.index.read();
                if let Some(next_ch) = cases.get(next_idx) {
                    load_round_state(
                        next_ch,
                        &mut start,
                        &mut end,
                        &mut solved,
                        &mut hint_open,
                        &mut drag,
                        &mut hover,
                        &mut camera,
                        &mut pan,
                    );
                }
            }
        }
    };
    let next_rc = Rc::new(RefCell::new(next));

    use_keydown({
        let next_rc = next_rc.clone();
        move |ev: web_sys::KeyboardEvent| {
            if super::modal_open() {
                return;
            }
            let key = ev.key();
            if key == "Enter" {
                if *solved.read() {
                    ev.prevent_default();
                    (next_rc.borrow_mut())();
                }
                return;
            }
            if key.eq_ignore_ascii_case("h") {
                if !*solved.read() {
                    hint_open.set(!hint_open());
                }
                return;
            }
            if key.eq_ignore_ascii_case("r") {
                camera.set(Camera::fit(NL_HOME, SVG_W, SVG_H, 20.0));
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            sess.restart();
            if let Some(first) = tc::numberline_challenges().first() {
                load_round_state(
                    first,
                    &mut start,
                    &mut end,
                    &mut solved,
                    &mut hint_open,
                    &mut drag,
                    &mut hover,
                    &mut camera,
                    &mut pan,
                );
            }
        }
    };

    let reset_line = move |_| {
        if *solved.read() {
            return;
        }
        if let Some(c) = tc::numberline_challenges().get(*sess.index.read()) {
            start.set((c.start.x, c.start.y));
            end.set((c.end.x, c.end.y));
            hover.set(None);
            drag.set(None);
        }
    };

    let title = ch.title.clone();
    let kind = ch.kind.to_uppercase();
    let prompt = ch.prompt.clone();
    let hint_text = ch.hint.clone();
    let explanation = ch.explanation.clone();
    let a_txt = format!(
        "({}, {})",
        fmt_digits(start_now.0, 2),
        fmt_digits(start_now.1, 2)
    );
    let b_txt = format!(
        "({}, {})",
        fmt_digits(end_now.0, 2),
        fmt_digits(end_now.1, 2)
    );
    let rule_txt = format!(
        "T(n) = ({}, {}) + n · ({}, {})",
        fmt_digits(start_now.0, 2),
        fmt_digits(start_now.1, 2),
        fmt_digits(vx, 2),
        fmt_digits(vy, 2)
    );

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "You moved a whole number line with just two handles — shift, scale, reflection and shear are all the same idea.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "CHALLENGE {idx + 1} OF {total} · {kind}" }
                            h2 { class: "round-title", "{title}" }
                            p { class: "round-sub", "{prompt}" }
                        }
                        div { class: "nl-readout-card",
                            div { class: "nl-endpoints",
                                div { class: "nl-endpoint",
                                    span { class: "endpoint-tag i", "T(0)" }
                                    span { class: "mono", "{a_txt}" }
                                }
                                span { class: "nl-link", "→" }
                                div { class: "nl-endpoint",
                                    span { class: "endpoint-tag j", "T(4)" }
                                    span { class: "mono", "{b_txt}" }
                                }
                            }
                            div { class: "nl-match-row",
                                span { "{aligned} of 5 markers on target" }
                                span { class: "nl-match-dots",
                                    for ok in marker_ok.iter() {
                                        i { class: if *ok { "is-on" } else { "" } }
                                    }
                                }
                            }
                            div { class: "nl-rule",
                                span { class: "mini-label", "LIVE RULE" }
                                code { "{rule_txt}" }
                            }
                        }
                        if is_solved {
                            {feedback_card(true, "Perfect alignment!".to_string(), explanation, None)}
                        }
                        if is_hint {
                            {hint_box(hint_text)}
                        }
                        div { class: "forge-actions",
                            button {
                                class: if is_solved { "btn btn-primary btn-lg is-success" } else { "btn btn-primary btn-lg" },
                                disabled: !is_solved,
                                onclick: {
                                    let next_rc = next_rc.clone();
                                    move |_| (next_rc.borrow_mut())()
                                },
                                if is_solved {
                                    if last { "See my results" } else { "Next challenge" }
                                } else {
                                    "Match the target to continue"
                                }
                                if is_solved {
                                    " "
                                    kbd { "Enter" }
                                }
                            }
                            button {
                                class: if is_hint { "btn btn-ghost btn-lg is-active" } else { "btn btn-ghost btn-lg" },
                                onclick: move |_| {
                                    if !*solved.read() {
                                        hint_open.set(!hint_open());
                                    }
                                },
                                "💡 Hint"
                            }
                            button {
                                class: "btn btn-ghost btn-icon",
                                title: "Reset the line",
                                "aria-label": "Reset the number line",
                                onclick: reset_line,
                                "↺"
                            }
                        }
                        div { class: "round-foot-note",
                            "🖱 Both handles have to land on their amber rings. Intermediate markers follow automatically."
                        }
                    }
                    section { class: "session-stage",
                        section { class: "canvas-panel nl-panel", "aria-label": "Number line canvas",
                            div {
                                class: "trainer-svg-wrap",
                                onpointerdown: move |e: PointerEvent| {
                                    let Some(pt) = pointer_local(&e) else {
                                        return;
                                    };
                                    if !*solved.read() {
                                        let cur_start = *start.read();
                                        let cur_end = *end.read();
                                        let cam_now = *camera.read();
                                        if let Some(h) = find_handle(pt, &cam_now, cur_start, cur_end) {
                                            capture_pointer(&e);
                                            drag.set(Some(h));
                                            hover.set(Some(h));
                                            e.prevent_default();
                                            return;
                                        }
                                    }
                                    capture_pointer(&e);
                                    pan.set(Some((e.data().pointer_id(), pt.0, pt.1)));
                                    e.prevent_default();
                                },
                                onpointermove: move |e: PointerEvent| {
                                    let drag_now = *drag.read();
                                    if let Some(h) = drag_now {
                                        if *solved.read() {
                                            return;
                                        }
                                        if let Some(pt) = pointer_local(&e) {
                                            let cam_now = *camera.read();
                                            let (wx, wy) = cam_now.unproject(pt.0, pt.1);
                                            let case_idx = *sess.index.read();
                                            let Some(ch_now) = tc::numberline_challenges().get(case_idx).cloned() else {
                                                return;
                                            };
                                            let target = if h == 'a' {
                                                (ch_now.target.a.x, ch_now.target.a.y)
                                            } else {
                                                (ch_now.target.b.x, ch_now.target.b.y)
                                            };
                                            let (sx, sy) = tc::snap_numberline_endpoint(wx, wy, target);
                                            let mut a = *start.read();
                                            let mut b = *end.read();
                                            if h == 'a' {
                                                a = (sx, sy);
                                            } else {
                                                b = (sx, sy);
                                            }
                                            start.set(a);
                                            end.set(b);
                                            if !*solved.read()
                                                && tc::numberline_solved(a, b, &ch_now.target)
                                            {
                                                solved.set(true);
                                                drag.set(None);
                                                hover.set(None);
                                                release_pointer(&e);
                                                sess.record(ctx, "numberline", true, meta_xp);
                                            }
                                        }
                                    } else {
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
                                        } else if !*solved.read() {
                                            if let Some(pt) = pointer_local(&e) {
                                                let cur_start = *start.read();
                                                let cur_end = *end.read();
                                                let cam_now = *camera.read();
                                                let h = find_handle(pt, &cam_now, cur_start, cur_end);
                                                if h != *hover.read() {
                                                    hover.set(h);
                                                }
                                            }
                                        }
                                    }
                                },
                                onpointerup: move |e: PointerEvent| {
                                    release_pointer(&e);
                                    drag.set(None);
                                    pan.set(None);
                                },
                                onpointercancel: move |e: PointerEvent| {
                                    release_pointer(&e);
                                    drag.set(None);
                                    pan.set(None);
                                },
                                onpointerleave: move |_| {
                                    if drag.read().is_none() {
                                        hover.set(None);
                                    }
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
                                div { class: "legend-pills",
                                    span { class: "legend-pill", i { class: "sw active-line" } "your line" }
                                    span { class: "legend-pill", i { class: "sw target-dash" } "target" }
                                    span { class: "legend-pill", i { class: "sw handle-ring" } "drag handles 0 & 4" }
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
                                            camera.set(Camera::fit(NL_HOME, SVG_W, SVG_H, 20.0));
                                        },
                                        "↺"
                                    }
                                }
                            }
                            div { class: "canvas-hint",
                                span { class: "hint-dot" }
                                span { "Drag the round handles at marker 0 and marker 4. Handles snap to the quarter grid and magnetise near the target." }
                            }
                        }
                    }
                }
            }
        }
    }
}
