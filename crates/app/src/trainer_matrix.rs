//! Matrix Forge — read a target linear transformation from the canvas and
//! write the 2×2 matrix that produces it, watching your answer move the grid.

use super::{
    capture_pointer, clip_line_to_view, feedback_card, fmt_digits, hint_box, pointer_local,
    release_pointer, session_top, summary_panel, svg_arrow, svg_grid, svg_shell_start, use_keydown,
    use_trainer_session, wheel_delta_y, wheel_local, Camera, SVG_H, SVG_W,
};
use crate::state::{fresh_seed, AppCtx};
use dioxus::prelude::*;
use mathnx_content::trainer_challenges as tc;
use mathnx_content::trainer_challenges::{
    matrix_apply, matrix_area, matrix_det, matrix_orientation, MatrixChallenge,
};
use std::cell::RefCell;
use std::rc::Rc;

const IDENTITY: [[f64; 2]; 2] = [[1.0, 0.0], [0.0, 1.0]];
const MATRIX_HOME: (f64, f64, f64, f64) = (-2.9, 3.7, -2.5, 3.3);

fn fmt_input_num(v: f64) -> String {
    fmt_digits(v, 2).replace('−', "-")
}

fn matrix_texts(m: &[[f64; 2]; 2]) -> [String; 4] {
    [
        fmt_input_num(m[0][0]),
        fmt_input_num(m[0][1]),
        fmt_input_num(m[1][0]),
        fmt_input_num(m[1][1]),
    ]
}

fn polygon_points(pts: &[(f64, f64)], cam: &Camera) -> String {
    pts.iter()
        .map(|(x, y)| {
            let (px, py) = cam.project(*x, *y);
            format!("{px:.1},{py:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn basis_tag_svg(cam: &Camera, vx: f64, vy: f64, text: &str, color: &str) -> String {
    let (tx, ty) = cam.project(vx, vy);
    let (ox, oy) = cam.project(0.0, 0.0);
    if !tx.is_finite()
        || !ty.is_finite()
        || tx < 14.0
        || tx > cam.w - 14.0
        || ty < 14.0
        || ty > cam.h - 14.0
    {
        return String::new();
    }
    let dx = tx - ox;
    let dy = ty - oy;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let off_x = (dx / len) * 14.0;
    let off_y = (dy / len) * 14.0;
    let w = text.chars().count() as f64 * 7.2 + 16.0;
    let h = 22.0;
    let mut x = tx + off_x + if dx >= 0.0 { 4.0 } else { -w - 4.0 };
    let mut y = ty + off_y + if dy >= 0.0 { -2.0 } else { -h + 2.0 };
    x = x.clamp(6.0, (cam.w - w - 6.0).max(6.0));
    y = y.clamp(6.0, (cam.h - h - 6.0).max(6.0));
    format!(
        "<g><rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.96\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"12\" font-weight=\"700\" fill=\"{color}\" font-family=\"var(--font-mono)\">{}</text></g>",
        x + 8.0,
        y + 15.5,
        crate::trainers::svg_escape(text)
    )
}

fn render_matrix_svg(
    matrix: &[[f64; 2]; 2],
    target: &[[f64; 2]; 2],
    solved: bool,
    cam: &Camera,
) -> String {
    let clip_id = "trainer-matrix-clip";
    let mut svg = svg_shell_start(clip_id, "matrix-svg");
    svg.push_str(&svg_grid(cam, clip_id, true));
    let bounds = cam.bounds();
    let [a, b] = matrix[0];
    let [c, d] = matrix[1];

    // Image of the integer grid under the user's matrix.
    let mut grid_path = String::new();
    let mut add_seg = |p: (f64, f64), dir: (f64, f64)| {
        if let Some((s, e)) = clip_line_to_view(p.0, p.1, dir.0, dir.1, bounds) {
            let (x1, y1) = cam.project(s.0, s.1);
            let (x2, y2) = cam.project(e.0, e.1);
            grid_path.push_str(&format!("M {x1:.1} {y1:.1} L {x2:.1} {y2:.1} "));
        }
    };
    for k in -14..=14 {
        let kf = k as f64;
        let p = matrix_apply(matrix, kf, 0.0);
        add_seg(p, (b, d));
        let q = matrix_apply(matrix, 0.0, kf);
        add_seg(q, (a, c));
    }
    svg.push_str(&format!(
        "<g clip-path=\"url(#{clip_id})\"><path d=\"{grid_path}\" fill=\"none\" stroke=\"rgba(59,99,246,0.26)\" stroke-width=\"1.15\"/></g>"
    ));
    // Image axes slightly stronger.
    let mut axes_path = String::new();
    for dir in [(a, c), (b, d)] {
        if let Some((s, e)) = clip_line_to_view(0.0, 0.0, dir.0, dir.1, bounds) {
            let (x1, y1) = cam.project(s.0, s.1);
            let (x2, y2) = cam.project(e.0, e.1);
            axes_path.push_str(&format!("M {x1:.1} {y1:.1} L {x2:.1} {y2:.1} "));
        }
    }
    svg.push_str(&format!(
        "<g clip-path=\"url(#{clip_id})\"><path d=\"{axes_path}\" fill=\"none\" stroke=\"rgba(59,99,246,0.38)\" stroke-width=\"1.6\"/></g>"
    ));

    // Target ghost (amber dashed square + dashed basis arrows).
    if !solved {
        let t = target;
        let p0 = matrix_apply(t, 0.0, 0.0);
        let p1 = matrix_apply(t, 1.0, 0.0);
        let p2 = matrix_apply(t, 1.0, 1.0);
        let p3 = matrix_apply(t, 0.0, 1.0);
        let pts = polygon_points(&[p0, p1, p2, p3], cam);
        svg.push_str(&format!(
            "<g clip-path=\"url(#{clip_id})\"><polygon points=\"{pts}\" fill=\"rgba(226,146,18,0.12)\" stroke=\"#E29212\" stroke-width=\"2.8\" stroke-dasharray=\"8 6\" stroke-linejoin=\"round\"/>"
        ));
        svg.push_str(&svg_arrow(
            cam,
            t[0][0],
            t[1][0],
            "#E29212",
            2.4,
            Some("5 5"),
            12.0,
        ));
        svg.push_str(&svg_arrow(
            cam,
            t[0][1],
            t[1][1],
            "#E29212",
            2.4,
            Some("2 5"),
            12.0,
        ));
        svg.push_str("</g>");
    }

    // Active unit square.
    let q0 = matrix_apply(matrix, 0.0, 0.0);
    let q1 = matrix_apply(matrix, 1.0, 0.0);
    let q2 = matrix_apply(matrix, 1.0, 1.0);
    let q3 = matrix_apply(matrix, 0.0, 1.0);
    let qpts = polygon_points(&[q0, q1, q2, q3], cam);
    let active_stroke = if solved { "#0E9E7B" } else { "#3B63F6" };
    let active_fill = if solved {
        "rgba(14,158,123,0.17)"
    } else {
        "rgba(59,99,246,0.16)"
    };
    svg.push_str(&format!(
        "<g clip-path=\"url(#{clip_id})\"><polygon points=\"{qpts}\" fill=\"{active_fill}\" stroke=\"{active_stroke}\" stroke-width=\"2.8\" stroke-linejoin=\"round\"/>"
    ));

    // Original unit square ghost.
    let orig = polygon_points(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], cam);
    svg.push_str(&format!(
        "<polygon points=\"{orig}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.5\" stroke-dasharray=\"4 5\"/>"
    ));

    // Active basis arrows (coral î′, emerald ĵ′).
    svg.push_str(&svg_arrow(cam, a, c, "#FF6B4A", 3.2, None, 13.0));
    svg.push_str(&svg_arrow(cam, b, d, "#0E9E7B", 3.2, None, 13.0));
    let (ox, oy) = cam.project(0.0, 0.0);
    svg.push_str(&format!(
        "<circle cx=\"{ox:.1}\" cy=\"{oy:.1}\" r=\"4\" fill=\"var(--ink-2)\"/>"
    ));
    svg.push_str("</g>");

    if !solved {
        svg.push_str(&basis_tag_svg(
            cam,
            target[0][0],
            target[1][0],
            "î′",
            "#E29212",
        ));
        svg.push_str(&basis_tag_svg(
            cam,
            target[0][1],
            target[1][1],
            "ĵ′",
            "#E29212",
        ));
    }
    svg.push_str("</svg>");
    svg
}

#[component]
pub(crate) fn MatrixView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("matrix").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let meta_xp = meta.xp;
    let sess = use_trainer_session();
    let _seed = use_hook(fresh_seed);
    let cases = tc::matrix_challenges();
    let mut camera = use_signal(|| Camera::fit(MATRIX_HOME, SVG_W, SVG_H, 12.0));
    let mut matrix = use_signal(|| IDENTITY);
    let mut texts = use_signal(|| matrix_texts(&IDENTITY));
    let mut hint_open = use_signal(|| false);
    let mut feedback = use_signal(|| Option::<bool>::None);
    let mut first_checked = use_signal(|| false);
    let mut solved = use_signal(|| false);
    let mut pan = use_signal(|| Option::<(i32, f64, f64)>::None);

    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let Some(ch_ref) = cases.get(idx) else {
        return rsx! {
            div { class: "page", div { class: "empty-panel", h2 { "No Matrix Forge puzzles available" } } }
        };
    };
    let ch: MatrixChallenge = ch_ref.clone();
    let is_solved = *solved.read();
    let is_hint = *hint_open.read();
    let fb = *feedback.read();
    let first_done = *first_checked.read();
    let mat = *matrix.read();
    let text_vals = texts.read().clone();
    let cam = *camera.read();
    let last = idx + 1 >= cases.len();

    let det = matrix_det(&mat);
    let area = matrix_area(&mat);
    let orient = matrix_orientation(det);
    let ia = fmt_digits(mat[0][0], 2);
    let ib = fmt_digits(mat[0][1], 2);
    let ic = fmt_digits(mat[1][0], 2);
    let id = fmt_digits(mat[1][1], 2);
    let det_txt = fmt_digits(det, 2);
    let area_txt = fmt_digits(area, 2);

    let svg = render_matrix_svg(&mat, &ch.target, is_solved, &cam);

    let check_or_next = move || {
        if *sess.finished.read() {
            return;
        }
        if *solved.read() {
            let cur = *sess.index.read();
            if cur + 1 >= cases.len() {
                sess.finish(ctx);
            } else {
                sess.advance();
                matrix.set(IDENTITY);
                texts.set(matrix_texts(&IDENTITY));
                first_checked.set(false);
                solved.set(false);
                hint_open.set(false);
                feedback.set(None);
                camera.set(Camera::fit(MATRIX_HOME, SVG_W, SVG_H, 12.0));
                pan.set(None);
            }
            return;
        }
        let Some(ch_now) = cases.get(*sess.index.read()) else {
            return;
        };
        let pass = ch_now.check(&matrix.read());
        if !*first_checked.read() {
            first_checked.set(true);
            sess.record(ctx, "matrix", pass, if pass { meta_xp } else { 0 });
        }
        if pass {
            solved.set(true);
            feedback.set(Some(true));
            matrix.set(ch_now.target);
            texts.set(matrix_texts(&ch_now.target));
        } else {
            feedback.set(Some(false));
        }
    };
    let check_rc = Rc::new(RefCell::new(check_or_next));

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
                camera.set(Camera::fit(MATRIX_HOME, SVG_W, SVG_H, 12.0));
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            sess.restart();
            matrix.set(IDENTITY);
            texts.set(matrix_texts(&IDENTITY));
            hint_open.set(false);
            feedback.set(None);
            first_checked.set(false);
            solved.set(false);
            pan.set(None);
            camera.set(Camera::fit(MATRIX_HOME, SVG_W, SVG_H, 12.0));
        }
    };

    let reset_matrix = move |_| {
        if *solved.read() {
            return;
        }
        matrix.set(IDENTITY);
        texts.set(matrix_texts(&IDENTITY));
        if *feedback.read() == Some(false) {
            feedback.set(None);
        }
    };

    let title = ch.title.clone();
    let prompt = ch.prompt.clone();
    let hint_text = ch.hint.clone();
    let explanation = ch.explanation.clone();
    let verdict = ch.verdict.clone();

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "You translated pictures of linear maps into matrices — the core skill of linear algebra.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "MATRIX PUZZLE {idx + 1} OF {total}" }
                            h2 { class: "round-title", "{title}" }
                            p { class: "round-sub", "{prompt} Match the amber ghost on the graph." }
                        }
                        div { class: "matrix-card challenge-card",
                            div { class: "matrix-card-head",
                                span { class: "mini-label", "YOUR MATRIX" }
                                span { class: "mini-hint", "columns = images of î and ĵ" }
                            }
                            div { class: "matrix-input-wrap",
                                span { class: "matrix-input",
                                    span { class: "mat-bracket left" }
                                    span {
                                        class: "mat-grid matrix-input-grid",
                                        style: "grid-template-columns:repeat(2,auto);",
                                        for pos in 0..4usize {
                                            {
                                                let r = pos / 2;
                                                let c = pos % 2;
                                                let m_letter = ((b'a' + pos as u8) as char).to_string();
                                                let val = text_vals.get(pos).cloned().unwrap_or_default();
                                                rsx! {
                                                    input {
                                                        class: "matrix-cell-input",
                                                        r#type: "number",
                                                        step: "0.25",
                                                        inputmode: "decimal",
                                                        autocomplete: "off",
                                                        disabled: is_solved,
                                                        "data-r": "{r}",
                                                        "data-c": "{c}",
                                                        "data-idx": "{pos}",
                                                        "data-m": "{m_letter}",
                                                        "aria-label": "{m_letter} — row {r + 1}, column {c + 1}",
                                                        value: "{val}",
                                                        oninput: move |e: FormEvent| {
                                                            let raw = e.value();
                                                            let mut ts = texts;
                                                            let mut arr = ts.read().clone();
                                                            arr[pos] = raw.clone();
                                                            ts.set(arr);
                                                            if *solved.read() {
                                                                return;
                                                            }
                                                            if let Ok(v) = raw.trim().parse::<f64>() {
                                                                if v.is_finite() {
                                                                    let mut ms = matrix;
                                                                    let mut m = *ms.read();
                                                                    m[pos / 2][pos % 2] = v;
                                                                    ms.set(m);
                                                                }
                                                            }
                                                        },
                                                        onblur: move |_| {
                                                            let mut ms = matrix;
                                                            let cur = *ms.read();
                                                            let old = cur[pos / 2][pos % 2];
                                                            let mut ts = texts;
                                                            let mut arr = ts.read().clone();
                                                            if *solved.read() {
                                                                arr[pos] = fmt_input_num(old);
                                                                ts.set(arr);
                                                                return;
                                                            }
                                                            let parsed = arr
                                                                .get(pos)
                                                                .and_then(|s| s.trim().parse::<f64>().ok())
                                                                .filter(|v| v.is_finite());
                                                            match parsed {
                                                                Some(v) => {
                                                                    let clamped = v.clamp(-20.0, 20.0);
                                                                    if (clamped - old).abs() > 1e-12 {
                                                                        let mut m = *ms.read();
                                                                        m[pos / 2][pos % 2] = clamped;
                                                                        ms.set(m);
                                                                    }
                                                                    arr[pos] = fmt_input_num(clamped);
                                                                    ts.set(arr);
                                                                }
                                                                None => {
                                                                    arr[pos] = fmt_input_num(old);
                                                                    ts.set(arr);
                                                                }
                                                            }
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    span { class: "mat-bracket right" }
                                }
                            }
                            div { class: "basis-readout",
                                span { class: "basis-chip i", "î′ = ({ia}, {ic})" }
                                span { class: "basis-chip j", "ĵ′ = ({ib}, {id})" }
                            }
                        }
                        div { class: "matrix-live-readout",
                            span { class: "readout-pill", "det " strong { "{det_txt}" } }
                            span { class: "readout-pill", "area ×" strong { "{area_txt}" } }
                            span { class: "readout-pill", "orientation {orient}" }
                        }
                        if let Some(kind) = fb {
                            if kind {
                                {
                                    feedback_card(
                                        true,
                                        "Matrix unlocked!".to_string(),
                                        format!("{explanation} {verdict}"),
                                        None,
                                    )
                                }
                            } else {
                                {
                                    feedback_card(
                                        false,
                                        "Not quite — compare the arrows".to_string(),
                                        "Each column of the matrix is where a basis vector lands. Look at the amber arrowheads: the dashed amber arrow is î′ and the dotted amber arrow is ĵ′. Adjust the four numbers and check again.".to_string(),
                                        None,
                                    )
                                }
                            }
                        }
                        if is_hint {
                            {hint_box(hint_text)}
                        }
                        div { class: "forge-actions",
                            button {
                                class: if is_solved { "btn btn-primary btn-lg is-success" } else { "btn btn-primary btn-lg" },
                                onclick: {
                                    let check_rc = check_rc.clone();
                                    move |_| (check_rc.borrow_mut())()
                                },
                                if is_solved {
                                    if last { "See my results" } else { "Next matrix" }
                                } else if first_done {
                                    "Check again"
                                } else {
                                    "Check matrix"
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
                                title: "Reset to identity",
                                "aria-label": "Reset matrix to identity",
                                onclick: reset_matrix,
                                "↺"
                            }
                        }
                        div { class: "round-foot-note",
                            "💡 Read the amber arrows: first column = where î lands, second column = where ĵ lands."
                        }
                    }
                    section { class: "session-stage",
                        section { class: "canvas-panel matrix-panel challenge-matrix-panel", "aria-label": "Matrix transformation canvas",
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
                                div { class: "legend-pills",
                                    span { class: "legend-pill", i { class: "sw square" } "your map" }
                                    span { class: "legend-pill", i { class: "sw target-dash" } "target ghost" }
                                    span { class: "legend-pill", i { class: "sw i" } "î′ image" }
                                    span { class: "legend-pill", i { class: "sw j" } "ĵ′ image" }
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
                                            camera.set(Camera::fit(MATRIX_HOME, SVG_W, SVG_H, 12.0));
                                        },
                                        "↺"
                                    }
                                }
                            }
                            div { class: "canvas-hint",
                                span { class: "hint-dot" }
                                span { "Amber dashed shape = target. Colored arrows = your matrix. Drag the plane to pan, scroll to zoom." }
                            }
                        }
                    }
                }
            }
        }
    }
}
