use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_f64_vec, cfg_string};
use mathnx_content::tex_html::value_matrix_html;

#[component]
pub fn MatrixScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let target_det = cfg_f64(cfg, "target", 6.0);
    let det_tol = cfg_f64(cfg, "tol", 0.2);
    let target_vec = {
        let v = cfg_f64_vec(cfg, "target");
        if v.len() == 4 {
            [v[0], v[1], v[2], v[3]]
        } else {
            [0.0, -1.0, 1.0, 0.0]
        }
    };
    let mat_tol = cfg_f64(cfg, "tol", 0.12);
    let accent_c = if accent.is_empty() {
        C_GOLD.to_string()
    } else {
        accent.clone()
    };

    let init = match mode.as_str() {
        "determinant" => [1.0, 1.0, 0.2, 2.0],
        "matrix" => [1.0, 0.0, 0.0, 1.0],
        _ => [1.2, 0.4, 0.2, 1.4],
    };
    let mut a = use_signal(|| init[0]);
    let mut b = use_signal(|| init[1]);
    let mut c = use_signal(|| init[2]);
    let mut d = use_signal(|| init[3]);
    let mut solved = use_signal(|| false);

    let mode_eff = mode.clone();
    use_effect(move || {
        let av = a();
        let bv = b();
        let cv = c();
        let dv = d();
        let det = av * dv - bv * cv;
        let hit = match mode_eff.as_str() {
            "determinant" => det > 0.0 && (det - target_det).abs() <= det_tol,
            "matrix" => {
                let err = (av - target_vec[0])
                    .abs()
                    .max((bv - target_vec[1]).abs())
                    .max((cv - target_vec[2]).abs())
                    .max((dv - target_vec[3]).abs());
                err <= mat_tol
            }
            _ => false,
        };
        if hit && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let av = a();
    let bv = b();
    let cv = c();
    let dv = d();
    let det = av * dv - bv * cv;
    let trace = av + dv;
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let span = w.min(h) * 0.36;
    let sc = span / 2.2;
    let p = |x: f64, y: f64| -> (f64, f64) { (cx + x * sc, cy - y * sc) };
    let mut s = String::new();
    // original grid subtle
    for i in -3..=3 {
        let (x1, y1) = p(i as f64, -3.0);
        let (x2, y2) = p(i as f64, 3.0);
        s.push_str(&line(x1, y1, x2, y2, "rgba(205,228,221,.07)", 1.0, None));
        let (x3, y3) = p(-3.0, i as f64);
        let (x4, y4) = p(3.0, i as f64);
        s.push_str(&line(x3, y3, x4, y4, "rgba(205,228,221,.07)", 1.0, None));
    }
    // transformed grid
    for i in -3..=3 {
        let fi = i as f64;
        let (x1, y1) = p(av * fi - bv * 3.0, cv * fi - dv * 3.0);
        let (x2, y2) = p(av * fi + bv * 3.0, cv * fi + dv * 3.0);
        s.push_str(&line(
            x1,
            y1,
            x2,
            y2,
            &with_alpha(&accent_c, 0.22),
            1.1,
            None,
        ));
        let (x3, y3) = p(-av * 3.0 + bv * fi, -cv * 3.0 + dv * fi);
        let (x4, y4) = p(av * 3.0 + bv * fi, cv * 3.0 + dv * fi);
        s.push_str(&line(
            x3,
            y3,
            x4,
            y4,
            &with_alpha(&accent_c, 0.22),
            1.1,
            None,
        ));
    }
    // ghost original unit square
    let ghost = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
    s.push_str(&polygon(&ghost, "none", "rgba(244,239,228,.26)", 1.3));
    // transformed unit square
    let sq = [p(0.0, 0.0), p(av, cv), p(av + bv, cv + dv), p(bv, dv)];
    s.push_str(&polygon(&sq, &with_alpha(&accent_c, 0.2), &accent_c, 2.2));
    // axes
    let (ax1, ay1) = p(-3.0, 0.0);
    let (ax2, ay2) = p(3.0, 0.0);
    s.push_str(&line(ax1, ay1, ax2, ay2, C_LINE, 1.2, None));
    let (bx1, by1) = p(0.0, -3.0);
    let (bx2, by2) = p(0.0, 3.0);
    s.push_str(&line(bx1, by1, bx2, by2, C_LINE, 1.2, None));
    // basis vectors
    let origin = p(0.0, 0.0);
    let e1 = p(av, cv);
    let e2 = p(bv, dv);
    s.push_str(&line(origin.0, origin.1, e1.0, e1.1, C_INK, 3.1, None));
    s.push_str(&line(origin.0, origin.1, e2.0, e2.1, "#FFB088", 3.1, None));
    s.push_str(&circle(e1.0, e1.1, 5.0, C_INK, C_BG, 1.5));
    s.push_str(&circle(e2.0, e2.1, 5.0, "#FFB088", C_BG, 1.5));
    s.push_str(&label(e1.0 + 8.0, e1.1 - 9.0, "e₁", C_INK, 11.0, "start"));
    s.push_str(&label(
        e2.0 + 8.0,
        e2.1 - 9.0,
        "e₂",
        "#FFB088",
        11.0,
        "start",
    ));
    let svg = svg_wrap(w, h, "Transformed coordinate grid", &s);
    let matrix_html = format!(
        "<span class=\"sim-matrix-label\">A =</span>{}",
        value_matrix_html(&[vec![fmt(av, 1), fmt(bv, 1)], vec![fmt(cv, 1), fmt(dv, 1)],])
    );

    let kind = if det.abs() < 0.05 {
        "collapses to line"
    } else if det < 0.0 {
        "flips orientation"
    } else if trace.abs() < 0.08 && (det - 1.0).abs() < 0.1 {
        "rotation / reflection"
    } else if (av - dv).abs() < 0.08 && (bv + cv).abs() < 0.12 && det > 0.0 {
        "rotation-like"
    } else if det > 1.0 {
        "stretches area"
    } else if det < 1.0 {
        "shrinks area"
    } else {
        "area preserved"
    };

    let (status_text, status_kind) = if mode == "determinant" {
        if det > 0.0 && (det - target_det).abs() <= det_tol {
            (
                format!("● Area scale matched: det = +{}", fmt(target_det, 2)),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "Goal: det(A) = +{} — currently {}",
                    fmt(target_det, 2),
                    fmt(det, 2)
                ),
                String::new(),
            )
        }
    } else if mode == "matrix" {
        let err = (av - target_vec[0])
            .abs()
            .max((bv - target_vec[1]).abs())
            .max((cv - target_vec[2]).abs())
            .max((dv - target_vec[3]).abs());
        if err <= mat_tol {
            (
                "● Exact quarter-turn rotation".to_string(),
                "is-ok".to_string(),
            )
        } else {
            (
                "Goal: first column (0, 1), second column (−1, 0)".to_string(),
                String::new(),
            )
        }
    } else {
        (
            "Presets and sliders — discover the geometry".to_string(),
            String::new(),
        )
    };

    let presets = [
        ("Stretch", [2.0, 0.0, 0.0, 0.5]),
        ("Shear", [1.0, 1.0, 0.0, 1.0]),
        ("Rotate 90°", [0.0, -1.0, 1.0, 0.0]),
        ("Reflect y=x", [0.0, 1.0, 1.0, 0.0]),
        ("Reset", [1.2, 0.4, 0.2, 1.4]),
    ];

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.5;",
                div { class: "sim-svg-host", dangerous_inner_html: "{svg}" }
                div { class: "sim-matrix-corner", dangerous_inner_html: "{matrix_html}" }
            }
            div { class: "sim-controls sim-controls-grid",
                SimSlider { label: "a".to_string(), min: -4.0, max: 4.0, step: 0.1, value: av, display: fmt(av, 1), accent: accent_c.clone(), on_input: move |v| a.set(v) }
                SimSlider { label: "b".to_string(), min: -4.0, max: 4.0, step: 0.1, value: bv, display: fmt(bv, 1), accent: accent_c.clone(), on_input: move |v| b.set(v) }
                SimSlider { label: "c".to_string(), min: -4.0, max: 4.0, step: 0.1, value: cv, display: fmt(cv, 1), accent: accent_c.clone(), on_input: move |v| c.set(v) }
                SimSlider { label: "d".to_string(), min: -4.0, max: 4.0, step: 0.1, value: dv, display: fmt(dv, 1), accent: accent_c.clone(), on_input: move |v| d.set(v) }
            }
            if mode == "explore" {
                div { class: "sim-actions",
                    for (name, vals) in presets {
                        {
                            let mut sa = a;
                            let mut sb = b;
                            let mut sc = c;
                            let mut sd = d;
                            rsx! {
                                button {
                                    r#type: "button",
                                    class: "sim-btn",
                                    onclick: move |_| {
                                        sa.set(vals[0]);
                                        sb.set(vals[1]);
                                        sc.set(vals[2]);
                                        sd.set(vals[3]);
                                    },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "det(A)".to_string(), value: fmt(det, 2) }
                SimReadout { label: "trace".to_string(), value: fmt(trace, 2) }
                SimReadout { label: "area scale".to_string(), value: fmt(det.abs(), 2) }
                SimReadout { label: "geometry".to_string(), value: kind.to_string() }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
