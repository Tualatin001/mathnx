use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string};

const DT: f64 = 0.25;
const TOTAL: f64 = 90.0;
const C_ROOM: f64 = 2.0;
const LOSS: f64 = 2.5;
const AMBIENT: f64 = 15.0;

#[derive(Clone, Copy)]
struct FbPoint {
    t: f64,
    temp: f64,
    u: f64,
}

struct FbSim {
    pts: Vec<FbPoint>,
    peak: f64,
}

fn simulate(kp: f64, ki: f64, setpoint: f64) -> FbSim {
    let mut t_room = AMBIENT;
    let mut integ = 0.0;
    let mut pts = Vec::new();
    let mut peak = t_room;
    let steps = (TOTAL / DT).round() as usize;
    for i in 0..=steps {
        let t = i as f64 * DT;
        let e = setpoint - t_room;
        let u = (kp * e + ki * integ).clamp(0.0, 100.0);
        pts.push(FbPoint { t, temp: t_room, u });
        if t_room > peak {
            peak = t_room;
        }
        integ = (integ + e * DT).clamp(-50.0, 50.0);
        t_room += ((u - LOSS * (t_room - AMBIENT)) / C_ROOM) * DT;
    }
    FbSim { pts, peak }
}

fn settling_time(pts: &[FbPoint], setpoint: f64, tol: f64) -> Option<f64> {
    let last_bad = pts.iter().rposition(|p| (p.temp - setpoint).abs() > tol);
    match last_bad {
        None => pts.first().map(|p| p.t),
        Some(i) => pts.get(i + 1).map(|p| p.t),
    }
}

#[component]
pub fn FeedbackScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let is_tune = mode == "tune";
    let setpoint = cfg_f64(cfg, "setpoint", 25.0);
    let deadline = cfg_f64(cfg, "targetTime", 45.0);
    let tolerance = cfg_f64(cfg, "tolerance", 0.4);
    let max_peak = cfg_f64(cfg, "maxPeak", 26.2);
    let accent_c = if accent.is_empty() {
        "#FB923C".to_string()
    } else {
        accent.clone()
    };

    let mut kp = use_signal(|| if is_tune { 2.0 } else { 4.0 });
    let mut ki = use_signal(|| 0.0f64);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        if is_tune && !solved() {
            let sim = simulate(kp(), ki(), setpoint);
            let last = sim.pts.last().map(|p| p.temp).unwrap_or(AMBIENT);
            let final_err = (last - setpoint).abs();
            let settle = settling_time(&sim.pts, setpoint, tolerance);
            if final_err <= tolerance
                && settle.map(|s| s <= deadline).unwrap_or(false)
                && sim.peak <= max_peak
            {
                solved.set(true);
                on_solve.call(());
            }
        }
    });

    let kp_v = kp();
    let ki_v = ki();
    let sim = simulate(kp_v, ki_v, setpoint);
    let last = sim.pts.last().copied().unwrap_or(FbPoint {
        t: TOTAL,
        temp: AMBIENT,
        u: 0.0,
    });
    let final_err = (last.temp - setpoint).abs();
    let settle = settling_time(&sim.pts, setpoint, tolerance);

    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let pad_l = 48.0;
    let pad_r = 22.0;
    let pad_t = 26.0;
    let pad_b = 54.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let x0 = pad_l;
    let y0 = pad_t;
    let xm = |t: f64| x0 + (t / TOTAL) * plot_w;
    let ymin = 12.0f64;
    let ymax = 30.0f64;
    let ym = |temp: f64| y0 + (1.0 - (temp - ymin) / (ymax - ymin)) * plot_h;
    let mut s = String::new();
    for i in 0..=4 {
        let temp = ymin + (ymax - ymin) * i as f64 / 4.0;
        let gy = ym(temp);
        s.push_str(&line(x0, gy, x0 + plot_w, gy, C_GRID, 1.0, None));
        s.push_str(&label(
            x0 - 8.0,
            gy,
            &format!("{}°", fmt(temp, 0)),
            C_MUTED,
            9.0,
            "end",
        ));
        let gx = x0 + plot_w * i as f64 / 4.0;
        s.push_str(&line(gx, y0, gx, y0 + plot_h, C_GRID, 1.0, None));
        s.push_str(&label(
            gx,
            y0 + plot_h + 16.0,
            &format!("{}s", (TOTAL * i as f64 / 4.0).round() as i32),
            C_MUTED,
            9.0,
            "middle",
        ));
    }
    s.push_str(&label(
        x0,
        y0 - 12.0,
        "temperature °C",
        C_MUTED,
        9.0,
        "start",
    ));
    let band_top = ym(setpoint + tolerance);
    let band_bottom = ym(setpoint - tolerance);
    s.push_str(&rect(
        x0,
        band_top,
        plot_w,
        (band_bottom - band_top).max(1.0),
        &with_alpha(C_GREEN, 0.10),
        "",
        0.0,
        0.0,
    ));
    s.push_str(&line(
        x0,
        ym(setpoint),
        x0 + plot_w,
        ym(setpoint),
        &with_alpha(C_INK2, 0.55),
        1.4,
        Some("5 4"),
    ));
    s.push_str(&label(
        x0 + 8.0,
        ym(setpoint) - 8.0,
        &format!("target {}°C", fmt(setpoint, 0)),
        C_INK2,
        10.0,
        "start",
    ));
    if is_tune {
        s.push_str(&line(
            xm(deadline),
            y0,
            xm(deadline),
            y0 + plot_h,
            &with_alpha(C_WARM, 0.55),
            1.2,
            Some("3 4"),
        ));
        s.push_str(&label(
            xm(deadline) + 5.0,
            y0 + 12.0,
            &format!("{}s deadline", fmt(deadline, 0)),
            C_WARM,
            9.0,
            "start",
        ));
        s.push_str(&line(
            x0,
            ym(max_peak),
            x0 + plot_w,
            ym(max_peak),
            &with_alpha(C_WARM, 0.5),
            1.1,
            Some("4 4"),
        ));
        s.push_str(&label(
            x0 + plot_w - 4.0,
            ym(max_peak) - 8.0,
            &format!("max {}°C", fmt(max_peak, 0)),
            C_WARM,
            9.0,
            "end",
        ));
    }
    // heater power strip
    let strip_y = y0 + plot_h + 26.0;
    let strip_h = 12.0;
    s.push_str(&rect(
        x0,
        strip_y,
        plot_w,
        strip_h,
        "rgba(205,228,221,.07)",
        "",
        0.0,
        0.0,
    ));
    let bw = plot_w / sim.pts.len().max(1) as f64;
    for (i, p) in sim.pts.iter().enumerate() {
        let hu = ((p.u / 100.0) * strip_h).max(0.5);
        s.push_str(&rect(
            x0 + i as f64 * bw,
            strip_y + strip_h - hu,
            (bw + 0.4).max(1.0),
            hu,
            &with_alpha(C_GOLD, 0.72),
            "",
            0.0,
            0.0,
        ));
    }
    s.push_str(&label(
        x0 - 8.0,
        strip_y + strip_h / 2.0,
        "heater",
        C_GOLD,
        9.0,
        "end",
    ));
    s.push_str(&label(
        x0 + plot_w,
        strip_y + strip_h + 11.0,
        "power 0–100%",
        C_MUTED,
        8.0,
        "end",
    ));
    let pts: Vec<(f64, f64)> = sim.pts.iter().map(|p| (xm(p.t), ym(p.temp))).collect();
    s.push_str(&polyline(&pts, &accent_c, 2.7, None));
    s.push_str(&circle(xm(TOTAL), ym(last.temp), 5.0, &accent_c, C_BG, 1.5));
    let sample_idx = ((sim.pts.len() as f64) * 0.2).floor() as usize;
    let glow = sim
        .pts
        .get(sample_idx)
        .map(|p| (p.u / 100.0).min(1.0))
        .unwrap_or(0.0);
    s.push_str(&circle(
        w - 28.0,
        y0 + 18.0,
        8.0 + glow * 2.0,
        &with_alpha(C_WARM, 0.2 + 0.5 * glow),
        "",
        0.0,
    ));
    s.push_str(&label(
        w - 28.0,
        y0 + 36.0,
        "heater",
        C_MUTED,
        9.0,
        "middle",
    ));
    let svg = svg_wrap(
        w,
        h,
        "Room temperature and heater power over time under PI control",
        &s,
    );

    let settle_display = settle
        .map(|x| format!("{} s", fmt(x, 1)))
        .unwrap_or_else(|| "—".into());
    let (status_text, status_kind) = if is_tune {
        let ok = final_err <= tolerance
            && settle.map(|s| s <= deadline).unwrap_or(false)
            && sim.peak <= max_peak;
        if ok {
            (
                format!(
                    "● Settled in {} s · peak {}°C — tuned",
                    fmt(settle.unwrap_or(0.0), 1),
                    fmt(sim.peak, 2)
                ),
                "is-ok".to_string(),
            )
        } else if sim.peak > max_peak {
            (
                format!(
                    "Overshoot: peak {}°C exceeds {}°C — ease the gains",
                    fmt(sim.peak, 2),
                    fmt(max_peak, 1)
                ),
                "is-warn".to_string(),
            )
        } else if ki_v == 0.0 {
            (
                format!(
                    "Proportional-only leaves {}°C error — add integral gain ki",
                    fmt(final_err, 2)
                ),
                String::new(),
            )
        } else if settle.map(|s| s > deadline).unwrap_or(true) {
            (
                "Still settling — increase speed gently or tune ki".to_string(),
                String::new(),
            )
        } else {
            (
                format!(
                    "Peak {}°C · settle {} — keep tuning",
                    fmt(sim.peak, 2),
                    settle
                        .map(|s| format!("{}s", fmt(s, 1)))
                        .unwrap_or_else(|| "—".into())
                ),
                String::new(),
            )
        }
    } else {
        (
            "Adjust gains and watch the room respond".to_string(),
            String::new(),
        )
    };
    let err_cls = if final_err <= tolerance { "is-ok" } else { "" };
    let settle_cls = if settle.map(|s| s <= deadline).unwrap_or(false) {
        "is-ok"
    } else {
        ""
    };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.65;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "proportional gain kp".to_string(), min: 0.0, max: 12.0, step: 0.5,
                    value: kp_v, display: fmt(kp_v, 1), accent: accent_c.clone(),
                    on_input: move |v| kp.set(v),
                }
                SimSlider {
                    label: "integral gain ki".to_string(), min: 0.0, max: 4.0, step: 0.1,
                    value: ki_v, display: fmt(ki_v, 1), accent: accent_c.clone(),
                    on_input: move |v| ki.set(v),
                }
                if is_tune {
                    div { class: "sim-actions",
                        SimButton {
                            label: "↺ Reset gains".to_string(),
                            on_click: move |_| {
                                kp.set(2.0);
                                ki.set(0.0);
                            },
                        }
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "final temperature".to_string(), value: format!("{}°C", fmt(last.temp, 2)) }
                SimReadout { label: "final error".to_string(), value: format!("{}°C", fmt(final_err, 2)), class: err_cls.to_string() }
                SimReadout { label: "peak temperature".to_string(), value: format!("{}°C", fmt(sim.peak, 2)) }
                SimReadout { label: "settling time".to_string(), value: settle_display, class: settle_cls.to_string() }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
