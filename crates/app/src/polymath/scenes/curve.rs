use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string, cfg_usize};

fn f(x: f64) -> f64 {
    x * x / 4.0
}
fn df(x: f64) -> f64 {
    x / 2.0
}
fn area_f(x: f64) -> f64 {
    0.25 * x * x + 1.0
}
const AREA_EXACT: f64 = 28.0 / 3.0;

#[component]
pub fn CurveScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "secant".into());
    let init_a = cfg_f64(cfg, "start", 1.4);
    let init_n = cfg_usize(cfg, "startN", 4) as f64;
    let init_x = cfg_f64(cfg, "start", 1.0);
    let target_slope = cfg_f64(cfg, "targetSlope", 2.0);
    let slope_tol = cfg_f64(cfg, "tol", 0.08);
    let tolerance = cfg_f64(cfg, "tolerance", 0.025);
    let accent_c = if accent.is_empty() {
        C_GOLD.to_string()
    } else {
        accent.clone()
    };

    let mut a = use_signal(|| init_a);
    let mut h = use_signal(|| 1.3f64);
    let mut n = use_signal(|| init_n);
    let mut xpt = use_signal(|| init_x);
    let mut solved = use_signal(|| false);

    let mode_eff = mode.clone();
    use_effect(move || {
        let hit = match mode_eff.as_str() {
            "tangent" => (df(xpt()) - target_slope).abs() <= slope_tol,
            "riemann" => {
                let count = n().max(1.0) as usize;
                let dx = 4.0 / count as f64;
                let sum: f64 = (0..count).map(|i| area_f(i as f64 * dx) * dx).sum();
                ((sum - AREA_EXACT).abs() / AREA_EXACT) <= tolerance
            }
            _ => false,
        };
        if hit && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    if mode == "tangent" {
        let xv = xpt();
        let m = df(xv);
        let err = (m - target_slope).abs();
        let p = Plot::new(42.0, 22.0, 540.0, 328.0, 0.0, 5.0, 0.0, 6.6);
        let mut s = p.grid(5, 4, |v| fmt(v, 0), |v| fmt(v, 0));
        let pts: Vec<(f64, f64)> = (0..=160)
            .map(|i| {
                let x = 5.0 * i as f64 / 160.0;
                (p.x(x), p.y(f(x)))
            })
            .collect();
        s.push_str(&polyline(&pts, &accent_c, 2.6, None));
        let ext = 1.8f64.min(xv).min(5.0 - xv);
        let tan_color = if m > 0.0 {
            C_INK.to_string()
        } else {
            with_alpha(&accent_c, 0.35)
        };
        s.push_str(&line(
            p.x(xv - ext),
            p.y(f(xv) - m * ext),
            p.x(xv + ext),
            p.y(f(xv) + m * ext),
            &tan_color,
            2.2,
            None,
        ));
        s.push_str(&circle(p.x(xv), p.y(f(xv)), 6.5, &accent_c, C_BG, 2.4));
        s.push_str(&label(
            p.x(xv) + 10.0,
            p.y(f(xv)) - 14.0,
            &format!("a = {}", fmt(xv, 2)),
            C_INK,
            11.0,
            "start",
        ));
        let gx = 54.0;
        let gy = 38.0;
        let gw = 160.0;
        s.push_str(&line(
            gx,
            gy + 14.0,
            gx + gw,
            gy + 14.0,
            C_GRID_STRONG,
            4.0,
            None,
        ));
        let frac = ((m + 1.0) / 5.0).clamp(0.0, 1.0);
        s.push_str(&line(
            gx,
            gy + 14.0,
            gx + gw * frac,
            gy + 14.0,
            &accent_c,
            4.0,
            None,
        ));
        let tpos = ((target_slope + 1.0) / 5.0).clamp(0.0, 1.0);
        s.push_str(&circle(gx + gw * tpos, gy + 14.0, 4.5, "#F5F0E6", "", 0.0));
        s.push_str(&label(gx, gy - 2.0, "slope", C_MUTED, 10.0, "start"));
        let svg = svg_wrap(600.0, 380.0, "Calculus curve graph", &s);
        let status = if err <= slope_tol {
            ("● Tangent slope matched".to_string(), "is-ok".to_string())
        } else {
            (
                format!(
                    "Target {} — {} to match",
                    fmt(target_slope, 2),
                    if m < target_slope {
                        "raise a"
                    } else {
                        "lower a"
                    }
                ),
                String::new(),
            )
        };
        return rsx! {
            div { class: "sim", style: "--accent:{accent_c};",
                div { class: "sim-canvas-wrap", style: "aspect-ratio:1.6;", dangerous_inner_html: "{svg}" }
                div { class: "sim-controls",
                    SimSlider {
                        label: "point a".to_string(), min: 0.4, max: 4.4, step: 0.02, value: xv,
                        display: fmt(xv, 2), accent: accent_c.clone(),
                        on_input: move |v: f64| xpt.set(v),
                    }
                }
                div { class: "sim-readouts",
                    SimReadout { label: "tangent slope f′(a)".to_string(), value: fmt(m, 3) }
                    SimReadout { label: "target slope".to_string(), value: fmt(target_slope, 2) }
                    SimReadout { label: "difference".to_string(), value: fmt(err, 3) }
                }
                SimStatus { text: status.0, kind: status.1 }
            }
        };
    }

    if mode == "riemann" {
        let nv = n().max(1.0).round() as usize;
        let p = Plot::new(42.0, 22.0, 540.0, 328.0, 0.0, 4.4, 0.0, 5.5);
        let mut s = p.grid(4, 4, |v| fmt(v, 0), |v| fmt(v, 0));
        let dx = 4.0 / nv as f64;
        let mut sum = 0.0;
        for i in 0..nv {
            let x0 = i as f64 * dx;
            let yv = area_f(x0);
            sum += yv * dx;
            let px = p.x(x0);
            let pw = ((dx / 4.4) * p.w).max(1.0);
            let py = p.y(yv);
            let fill = with_alpha(&accent_c, if i % 2 == 1 { 0.28 } else { 0.16 });
            s.push_str(&rect(
                px,
                py,
                pw,
                p.y(0.0) - py,
                &fill,
                &with_alpha(&accent_c, 0.55),
                1.0,
                0.0,
            ));
        }
        let pts: Vec<(f64, f64)> = (0..=160)
            .map(|i| {
                let x = 4.0 * i as f64 / 160.0;
                (p.x(x), p.y(area_f(x)))
            })
            .collect();
        s.push_str(&polyline(&pts, C_INK, 2.4, None));
        s.push_str(&label(
            p.x(0.15),
            p.y(area_f(0.5)) - 32.0,
            "f(x) = 0.25x² + 1",
            C_INK2,
            11.0,
            "start",
        ));
        let svg = svg_wrap(600.0, 380.0, "Riemann sum accumulation", &s);
        let rel_err = (sum - AREA_EXACT).abs() / AREA_EXACT;
        let status = if rel_err <= tolerance {
            ("● Accumulation converged".to_string(), "is-ok".to_string())
        } else {
            (
                format!(
                    "Left sum underestimates — error {}% · need ≤ {}%",
                    fmt(rel_err * 100.0, 1),
                    fmt(tolerance * 100.0, 1)
                ),
                String::new(),
            )
        };
        return rsx! {
            div { class: "sim", style: "--accent:{accent_c};",
                div { class: "sim-canvas-wrap", style: "aspect-ratio:1.6;", dangerous_inner_html: "{svg}" }
                div { class: "sim-controls",
                    SimSlider {
                        label: "slices n".to_string(), min: 1.0, max: 160.0, step: 1.0, value: nv as f64,
                        display: nv.to_string(), accent: accent_c.clone(),
                        on_input: move |v: f64| n.set(v),
                    }
                }
                div { class: "sim-readouts",
                    SimReadout { label: "rectangle sum".to_string(), value: fmt(sum, 3) }
                    SimReadout { label: "exact integral".to_string(), value: fmt(AREA_EXACT, 3) }
                    SimReadout { label: "error".to_string(), value: format!("{}%", fmt(rel_err * 100.0, 2)) }
                }
                SimStatus { text: status.0, kind: status.1 }
            }
        };
    }

    // secant mode
    let av = a();
    let hv = h();
    let x0 = av.min(4.5);
    let x1 = 5.0f64.min(x0 + hv);
    let m_sec = (f(x1) - f(x0)) / (x1 - x0).max(1e-9);
    let m_tan = df(x0);
    let p = Plot::new(42.0, 22.0, 540.0, 328.0, 0.0, 5.0, 0.0, 6.6);
    let mut s = p.grid(5, 4, |v| fmt(v, 0), |v| fmt(v, 0));
    let mut area_pts = vec![(p.x(0.0), p.y(0.0))];
    for i in 0..=120 {
        let x = 5.0 * i as f64 / 120.0;
        area_pts.push((p.x(x), p.y(f(x))));
    }
    area_pts.push((p.x(5.0), p.y(0.0)));
    s.push_str(&polygon(&area_pts, &with_alpha(&accent_c, 0.06), "", 0.0));
    let curve: Vec<(f64, f64)> = (0..=160)
        .map(|i| {
            let x = 5.0 * i as f64 / 160.0;
            (p.x(x), p.y(f(x)))
        })
        .collect();
    s.push_str(&polyline(&curve, &accent_c, 2.6, None));
    let span = 1.8;
    let lx0 = 0.0f64.max(x0 - span);
    let lx1 = 5.0f64.min(x0 + span);
    s.push_str(&line(
        p.x(lx0),
        p.y(f(x0) - m_tan * (x0 - lx0)),
        p.x(lx1),
        p.y(f(x0) + m_tan * (lx1 - x0)),
        &with_alpha(&accent_c, 0.35),
        1.2,
        Some("3 5"),
    ));
    let ext = 0.8;
    let sx0 = 0.0f64.max(x0 - ext);
    let sx1 = 5.0f64.min(x1 + ext);
    s.push_str(&line(
        p.x(sx0),
        p.y(f(x0) - m_sec * (x0 - sx0)),
        p.x(sx1),
        p.y(f(x0) + m_sec * (sx1 - x0)),
        "#F5F0E6",
        2.0,
        Some("7 5"),
    ));
    s.push_str(&circle(p.x(x0), p.y(f(x0)), 5.0, &accent_c, C_BG, 2.0));
    s.push_str(&circle(p.x(x1), p.y(f(x1)), 5.0, "#F5F0E6", C_BG, 2.0));
    s.push_str(&label(
        p.x(x0) - 14.0,
        p.y(f(x0)) - 12.0,
        "P",
        &accent_c,
        11.0,
        "middle",
    ));
    s.push_str(&label(
        p.x(x1) + 8.0,
        p.y(f(x1)) - 12.0,
        "Q",
        C_INK,
        11.0,
        "start",
    ));
    s.push_str(&label(
        582.0,
        30.0,
        "y = x² / 4",
        &with_alpha(&accent_c, 0.85),
        11.0,
        "end",
    ));
    let svg = svg_wrap(600.0, 380.0, "Calculus curve graph", &s);
    let gap = if x1 - x0 <= 0.09 {
        "→ 0".to_string()
    } else {
        fmt(x1 - x0, 2)
    };
    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.6;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "point a".to_string(), min: 0.4, max: 4.2, step: 0.05, value: av,
                    display: fmt(av, 2), accent: accent_c.clone(),
                    on_input: move |v: f64| a.set(v),
                }
                SimSlider {
                    label: "gap h".to_string(), min: 0.08, max: 2.0, step: 0.02, value: hv,
                    display: fmt(hv, 2), accent: accent_c.clone(),
                    on_input: move |v: f64| h.set(v),
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "secant slope".to_string(), value: fmt(m_sec, 3) }
                SimReadout { label: "tangent f′(a)".to_string(), value: fmt(m_tan, 3) }
                SimReadout { label: "gap h".to_string(), value: gap }
            }
            SimStatus { text: "Drag the sliders to inspect the secant".to_string() }
        }
    }
}
