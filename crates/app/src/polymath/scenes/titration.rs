use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::polymath::{cfg_f64, cfg_string};

const CA: f64 = 0.1;
const V0: f64 = 25.0;
const VEQ: f64 = 25.0;

fn ph_at(v: f64, pka: f64) -> f64 {
    if v <= 0.02 {
        return 0.5 * (pka - CA.log10());
    }
    if v < VEQ - 0.05 {
        let n_a = CA * (V0 - v);
        let n_b = CA * v;
        return pka + (n_b.max(1e-9) / n_a.max(1e-9)).log10();
    }
    if (v - VEQ).abs() <= 0.05 {
        return 7.0 + 0.5 * pka + 0.5 * (0.05f64).log10();
    }
    let excess = CA * (v - VEQ);
    if excess <= 0.0 {
        return 7.0 + 0.5 * pka + 0.5 * (0.05f64).log10();
    }
    let c_oh = excess / (V0 + v);
    (14.0 + c_oh.max(1e-9).log10()).clamp(7.0, 12.6)
}

fn indicator_color(ph: f64) -> (String, String) {
    if ph < 8.0 {
        return (
            "rgba(120, 190, 220, .14)".into(),
            "rgba(160,210,230,.35)".into(),
        );
    }
    let t = ((ph - 8.0) / 2.2).clamp(0.0, 1.0);
    let r = (120.0 + (255.0 - 120.0) * t).round() as i32;
    let g = (190.0 - 120.0 * t).round() as i32;
    let b = (220.0 - 70.0 * t).round() as i32;
    (
        format!("rgba({r}, {g}, {b}, {})", 0.2 + 0.32 * t),
        format!("rgba({r}, {g}, {b}, .7)"),
    )
}

#[component]
pub fn TitrationScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let pka = cfg_f64(cfg, "pKa", 4.76);
    let target_vol = cfg_f64(cfg, "targetVolume", 25.0);
    let tol = cfg_f64(cfg, "tol", 0.6);
    let accent_c = if accent.is_empty() {
        "#FF6B4A".to_string()
    } else {
        accent.clone()
    };
    let is_target = mode == "target";

    let mut v = use_signal(|| 0.0f64);
    let mut auto = use_signal(|| false);
    let mut solved = use_signal(|| false);

    use_future(move || async move {
        loop {
            TimeoutFuture::new(40).await;
            if auto() {
                let nv = (v() + 40.0 * (40.0 / 2800.0)).min(40.0);
                v.set(nv);
                if nv >= 40.0 {
                    auto.set(false);
                }
            }
        }
    });

    use_effect(move || {
        if is_target && (v() - target_vol).abs() <= tol && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let vv = v();
    let auto_on = auto();
    let ph = ph_at(vv, pka);
    let (liq_fill, liq_stroke) = indicator_color(ph);
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let bx = 18.0;
    let by = 34.0;
    let beaker_w = 170.0f64.min(w * 0.24);
    let bh = h - 62.0;
    let liq_top = by + bh * 0.22;
    let glass_bottom = by + bh;
    let mut s = String::new();
    // liquid
    let x0 = bx + 8.0;
    let x1 = bx + beaker_w - 8.0;
    s.push_str(&format!(
        "<path d=\"M {} {} L {} {} Q {} {} {} {} L {} {} Q {} {} {} {} L {} {} Z\" fill=\"{}\"/>",
        num(x0),
        num(liq_top),
        num(x0),
        num(glass_bottom - 10.0),
        num(x0),
        num(glass_bottom),
        num(x0 + 12.0),
        num(glass_bottom),
        num(x1 - 12.0),
        num(glass_bottom),
        num(x1),
        num(glass_bottom),
        num(x1),
        num(glass_bottom - 10.0),
        num(x1),
        num(liq_top),
        liq_fill
    ));
    // liquid surface shimmer
    let surf: Vec<(f64, f64)> = (0..=30)
        .map(|i| {
            let x = bx + 8.0 + (beaker_w - 16.0) * i as f64 / 30.0;
            let y = liq_top + (i as f64 * 0.5 + vv * 0.2).sin() * 1.6;
            (x, y)
        })
        .collect();
    s.push_str(&polyline(&surf, &liq_stroke, 1.5, None));
    // glass outline
    s.push_str(&format!(
        "<path d=\"M {} {} L {} {} Q {} {} {} {} L {} {} Q {} {} {} {} L {} {} Z\" fill=\"none\" stroke=\"rgba(205,228,221,.38)\" stroke-width=\"2\"/>",
        num(bx), num(by), num(bx), num(glass_bottom - 8.0),
        num(bx), num(glass_bottom), num(bx + 12.0), num(glass_bottom),
        num(bx + beaker_w - 12.0), num(glass_bottom), num(bx + beaker_w), num(glass_bottom),
        num(bx + beaker_w), num(glass_bottom - 8.0), num(bx + beaker_w), num(by)
    ));
    for i in 1..=4 {
        let gy = by + bh - 12.0 - (bh - 24.0) * i as f64 / 5.0;
        s.push_str(&line(
            bx + 2.0,
            gy,
            bx + 16.0,
            gy,
            "rgba(205,228,221,.24)",
            1.0,
            None,
        ));
    }
    let mid = bx + beaker_w / 2.0;
    s.push_str(&label(mid, by - 12.0, "pH", C_MUTED, 10.0, "middle"));
    s.push_str(&svg_text(
        mid,
        by + 6.0,
        &fmt(ph, 2),
        C_INK,
        18.0,
        "middle",
        700,
        "Fraunces, serif",
    ));
    let region = if vv == 0.0 {
        "weak acid"
    } else if vv < 24.4 {
        "buffer"
    } else if vv <= 25.6 {
        "equivalence jump"
    } else {
        "excess base"
    };
    s.push_str(&svg_text(
        mid,
        by + bh - 16.0,
        region,
        &liq_stroke,
        10.0,
        "middle",
        600,
        "JetBrains Mono, monospace",
    ));
    // curve
    let pad_r = 18.0;
    let pad_t = 24.0;
    let pad_b = 34.0;
    let curve_x0 = bx + beaker_w + 26.0;
    let plot_w = w - curve_x0 - pad_r;
    let plot_h = h - pad_t - pad_b;
    let cx = |val: f64| curve_x0 + (val / 40.0) * plot_w;
    let cy = |val: f64| pad_t + (1.0 - val / 14.0) * plot_h;
    for i in 0..=4 {
        let gy = pad_t + plot_h * i as f64 / 4.0;
        s.push_str(&line(
            curve_x0,
            gy,
            curve_x0 + plot_w,
            gy,
            C_GRID,
            1.0,
            None,
        ));
        s.push_str(&label(
            curve_x0 - 8.0,
            gy,
            &fmt(14.0 - i as f64 * 3.5, 1),
            C_MUTED,
            9.0,
            "end",
        ));
        let gx = curve_x0 + plot_w * i as f64 / 4.0;
        s.push_str(&line(gx, pad_t, gx, pad_t + plot_h, C_GRID, 1.0, None));
        s.push_str(&label(
            gx,
            pad_t + plot_h + 16.0,
            &format!("{}", i * 10),
            C_MUTED,
            9.0,
            "middle",
        ));
    }
    s.push_str(&label(
        curve_x0 - 8.0,
        pad_t - 12.0,
        "pH",
        C_MUTED,
        9.0,
        "end",
    ));
    s.push_str(&label(
        curve_x0 + plot_w,
        pad_t + plot_h + 30.0,
        "base added (mL)",
        C_MUTED,
        9.0,
        "end",
    ));
    let pts: Vec<(f64, f64)> = (0..=240)
        .map(|i| {
            let val = 40.0 * i as f64 / 240.0;
            (cx(val), cy(ph_at(val, pka)))
        })
        .collect();
    s.push_str(&polyline(&pts, &accent_c, 2.6, None));
    if !is_target || solved() {
        let ex = cx(25.0);
        s.push_str(&line(
            ex,
            pad_t,
            ex,
            pad_t + plot_h,
            &with_alpha(C_INK2, 0.35),
            1.3,
            Some("4 5"),
        ));
        s.push_str(&label(
            ex + 6.0,
            pad_t + 10.0,
            "equivalence 25 mL",
            &with_alpha(C_INK2, 0.75),
            9.0,
            "start",
        ));
    }
    let px = cx(vv);
    let py = cy(ph);
    s.push_str(&line(
        px,
        pad_t,
        px,
        pad_t + plot_h,
        &with_alpha(&accent_c, 0.28),
        1.0,
        None,
    ));
    s.push_str(&circle(px, py, 6.0, &accent_c, C_BG, 2.0));
    let svg = svg_wrap(w, h, "Titration curve and indicator beaker", &s);

    let (status_text, status_kind) = if is_target {
        if (vv - target_vol).abs() <= tol {
            (
                format!(
                    "● Equivalence point at {} mL — pH {}",
                    fmt(vv, 1),
                    fmt(ph, 2)
                ),
                "is-ok".to_string(),
            )
        } else {
            (
                format!("Aim for the steepest climb ({} mL)", fmt(target_vol, 1)),
                String::new(),
            )
        }
    } else {
        (
            "Move the slider or press Auto-titrate".to_string(),
            String::new(),
        )
    };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.65;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "base added".to_string(), min: 0.0, max: 40.0, step: 0.1, value: vv,
                    display: format!("{} mL", fmt(vv, 1)), accent: accent_c.clone(),
                    on_input: move |val| { auto.set(false); v.set(val); },
                }
                div { class: "sim-actions",
                    SimButton {
                        label: if auto_on { "Pause".to_string() } else { "Auto-titrate".to_string() },
                        primary: true,
                        on_click: move |_| {
                            if auto() {
                                auto.set(false);
                            } else {
                                if v() >= 40.0 { v.set(0.0); }
                                auto.set(true);
                            }
                        },
                    }
                    SimButton {
                        label: "Reset".to_string(),
                        on_click: move |_| { auto.set(false); v.set(0.0); },
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "pH".to_string(), value: fmt(ph, 2) }
                SimReadout { label: "base added".to_string(), value: format!("{} mL", fmt(vv, 1)) }
                SimReadout { label: "region".to_string(), value: region.to_string() }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
