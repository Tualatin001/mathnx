use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string};

const GAMMA: f64 = 1.0 / 10.0;
const DAYS: f64 = 160.0;

struct SimPoint {
    day: f64,
    s: f64,
    i: f64,
    r: f64,
}

struct SimResult {
    pts: Vec<SimPoint>,
    peak: f64,
    #[allow(dead_code)]
    peak_day: f64,
    final_size: f64,
    re: f64,
}

fn simulate(r0: f64, v: f64) -> SimResult {
    let beta = 0.0f64.max(r0 * GAMMA * (1.0 - v));
    let dt = 0.15;
    let steps = (DAYS / dt).round() as usize;
    let mut s = 1.0 - 0.002;
    let mut i = 0.002;
    let mut r = 0.0;
    let mut pts = vec![SimPoint { day: 0.0, s, i, r }];
    let mut peak = i;
    let mut peak_day = 0.0;
    let step_push = (1.0 / dt).round() as usize;
    for step in 1..=steps {
        let ds = -beta * s * i;
        let di = beta * s * i - GAMMA * i;
        let dr = GAMMA * i;
        s = 0.0f64.max(s + ds * dt);
        i = 0.0f64.max(i + di * dt);
        r = 0.0f64.max(r + dr * dt);
        if i > peak {
            peak = i;
            peak_day = step as f64 * dt;
        }
        if step % step_push == 0 {
            pts.push(SimPoint {
                day: (step as f64 * dt).round(),
                s,
                i,
                r,
            });
        }
    }
    SimResult {
        pts,
        peak,
        peak_day,
        final_size: 1.0 - s,
        re: r0 * (1.0 - v),
    }
}

#[component]
pub fn SirScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let init_r0 = cfg_f64(cfg, "r0", 3.0);
    let capacity = cfg_f64(cfg, "capacity", 0.08);
    let accent_c = if accent.is_empty() {
        C_GREEN.to_string()
    } else {
        accent.clone()
    };
    let is_flatten = mode == "flatten";
    let is_threshold = mode == "threshold";

    let mut r0 = use_signal(|| init_r0);
    let mut vacc = use_signal(|| 0.0f64);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        let r0v = r0();
        let vv = vacc();
        let sim = simulate(r0v, vv);
        let hit = if is_flatten {
            sim.peak <= capacity
        } else if is_threshold {
            sim.re < 0.999
        } else {
            false
        };
        if hit && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let r0v = r0();
    let vf = vacc();
    let sim = simulate(r0v, vf);
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let pad_l = 44.0;
    let pad_r = 18.0;
    let pad_t = 26.0;
    let pad_b = 34.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let x = |day: f64| pad_l + (day / DAYS) * plot_w;
    let y = |val: f64| pad_t + (1.0 - val) * plot_h;
    let mut s = String::new();
    for i in 0..=4 {
        let gy = pad_t + plot_h * i as f64 / 4.0;
        s.push_str(&line(pad_l, gy, pad_l + plot_w, gy, C_GRID, 1.0, None));
        s.push_str(&label(
            pad_l - 8.0,
            gy,
            &format!("{}%", ((1.0 - i as f64 / 4.0) * 100.0).round() as i32),
            C_MUTED,
            9.0,
            "end",
        ));
        let gx = pad_l + plot_w * i as f64 / 4.0;
        s.push_str(&line(gx, pad_t, gx, pad_t + plot_h, C_GRID, 1.0, None));
        s.push_str(&label(
            gx,
            pad_t + plot_h + 16.0,
            &format!("{}d", (DAYS * i as f64 / 4.0).round() as i32),
            C_MUTED,
            9.0,
            "middle",
        ));
    }
    if is_flatten {
        let cy_cap = y(capacity);
        s.push_str(&line(
            pad_l,
            cy_cap,
            pad_l + plot_w,
            cy_cap,
            &with_alpha(C_WARM, 0.8),
            1.6,
            Some("6 4"),
        ));
        s.push_str(&label(
            pad_l + 8.0,
            cy_cap - 9.0,
            &format!("hospital capacity {}%", (capacity * 100.0).round() as i32),
            C_WARM,
            10.0,
            "start",
        ));
    }
    // fill infectious area
    let mut area: Vec<(f64, f64)> = vec![(x(0.0), y(0.0))];
    for p in &sim.pts {
        area.push((x(p.day), y(p.i)));
    }
    area.push((x(DAYS), y(0.0)));
    s.push_str(&polygon(&area, &with_alpha(&accent_c, 0.12), "", 0.0));
    let curve = |key: &str, color: &str, lw: f64| -> String {
        let pts: Vec<(f64, f64)> = sim
            .pts
            .iter()
            .map(|p| {
                let val = match key {
                    "S" => p.s,
                    "R" => p.r,
                    _ => p.i,
                };
                (x(p.day), y(val))
            })
            .collect();
        polyline(&pts, color, lw, None)
    };
    s.push_str(&curve("S", C_BLUE, 2.0));
    s.push_str(&curve("R", C_GREEN, 2.0));
    s.push_str(&curve("I", &accent_c, 2.8));
    if let Some(peak_p) = sim.pts.iter().max_by(|a, b| a.i.partial_cmp(&b.i).unwrap()) {
        s.push_str(&circle(
            x(peak_p.day),
            y(peak_p.i),
            4.5,
            &accent_c,
            C_BG,
            1.5,
        ));
        if peak_p.i > 0.035 {
            s.push_str(&label(
                x(peak_p.day) + 8.0,
                y(peak_p.i) - 10.0,
                &format!(
                    "peak {}% on day {}",
                    fmt(peak_p.i * 100.0, 1),
                    peak_p.day.round() as i32
                ),
                C_INK2,
                10.0,
                "start",
            ));
        }
    }
    // legend
    s.push_str(&rect(
        pad_l + 4.0,
        pad_t + 3.0,
        322.0,
        22.0,
        "rgba(10, 17, 20, .82)",
        "",
        0.0,
        7.0,
    ));
    for (idx, (name, col)) in [
        ("Susceptible", C_BLUE),
        ("Infectious", accent_c.as_str()),
        ("Recovered", C_GREEN),
    ]
    .iter()
    .enumerate()
    {
        let lx = pad_l + 14.0 + idx as f64 * 104.0;
        let ly = pad_t + 14.0;
        s.push_str(&line(lx, ly, lx + 16.0, ly, col, 2.4, None));
        s.push_str(&label(lx + 21.0, ly, name, C_INK2, 10.0, "start"));
    }
    let svg = svg_wrap(w, h, "SIR epidemic curves", &s);

    let herd = if r0v > 1.0 {
        format!("{}%", fmt((1.0 - 1.0 / r0v) * 100.0, 0))
    } else {
        "—".into()
    };
    let (status_text, status_kind) = if is_flatten {
        if sim.peak <= capacity {
            (
                format!(
                    "● Peak {}% is below capacity {}%",
                    fmt(sim.peak * 100.0, 1),
                    fmt(capacity * 100.0, 0)
                ),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "Peak {}% exceeds capacity — lower R₀ or raise vaccination",
                    fmt(sim.peak * 100.0, 1)
                ),
                "is-warn".to_string(),
            )
        }
    } else if is_threshold {
        if sim.re < 0.999 {
            (
                format!("● R_eff = {} < 1 — herd immunity crossed", fmt(sim.re, 2)),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "R_eff = {} — need above {}% coverage",
                    fmt(sim.re, 2),
                    fmt((1.0 - 1.0 / r0v) * 100.0, 0)
                ),
                String::new(),
            )
        }
    } else {
        (
            "Adjust R₀ and vaccination to compare outbreaks".to_string(),
            String::new(),
        )
    };

    let r0_min = if is_threshold { 4.0 } else { 1.2 };
    let r0_max = if is_threshold { 4.0 } else { 4.5 };
    let vacc_max = if is_threshold { 100.0 } else { 80.0 };
    let peak_cls = if is_flatten && sim.peak > capacity {
        "is-warn"
    } else {
        ""
    };
    let re_cls = if sim.re < 1.0 { "is-ok" } else { "" };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.65;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "R₀ (transmission)".to_string(), min: r0_min, max: r0_max, step: 0.1,
                    value: r0v, display: fmt(r0v, 1), accent: accent_c.clone(),
                    disabled: is_threshold,
                    on_input: move |v| r0.set(v),
                }
                SimSlider {
                    label: "vaccinated".to_string(), min: 0.0, max: vacc_max, step: 1.0,
                    value: vf * 100.0, display: format!("{}%", fmt(vf * 100.0, 0)),
                    accent: accent_c.clone(), on_input: move |v| vacc.set(v / 100.0),
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "peak infectious".to_string(), value: format!("{}%", fmt(sim.peak * 100.0, 1)), class: peak_cls.to_string() }
                SimReadout { label: "ever infected".to_string(), value: format!("{}%", fmt(sim.final_size * 100.0, 1)) }
                SimReadout { label: "R_eff".to_string(), value: fmt(sim.re, 2), class: re_cls.to_string() }
                SimReadout { label: "herd threshold".to_string(), value: herd }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
