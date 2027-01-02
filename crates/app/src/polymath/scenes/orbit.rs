use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string, planets};

const COLORS: [&str; 8] = [
    "#C9B8A8", "#F2C14E", "#5CC8F5", "#FF7A59", "#F4A261", "#E9C46A", "#7DD3FC", "#6D9BFF",
];
const ANGLES: [f64; 8] = [0.4, 2.3, 4.2, 5.4, 0.9, 3.3, 5.0, 1.8];

#[component]
pub fn OrbitScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let is_kepler = mode == "kepler";
    let a_dist = cfg_f64(cfg, "distance", 4.0);
    let target_period = cfg_f64(cfg, "targetPeriod", 8.0);
    let tol = cfg_f64(cfg, "tol", 0.25);
    let accent_c = if accent.is_empty() {
        C_BLUE.to_string()
    } else {
        accent.clone()
    };
    let planets_list = planets();

    let mut selected = use_signal(|| 2usize.min(planets_list.len().saturating_sub(1)));
    let mut period = use_signal(|| 4.0f64);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        if is_kepler && (period() - target_period).abs() <= tol && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    if is_kepler {
        let t_val = period();
        let a3 = a_dist * a_dist * a_dist;
        let t2 = t_val * t_val;
        let w: f64 = 600.0;
        let h: f64 = 380.0;
        let cx = w * 0.35;
        let cy = h * 0.5;
        let r = (w * 0.27).min(h * 0.38);
        let mut s = String::new();
        s.push_str("<defs><radialGradient id=\"sunGradK\"><stop offset=\"0\" stop-color=\"rgba(255,210,120,.95)\"/><stop offset=\"1\" stop-color=\"rgba(255,170,70,0)\"/></radialGradient></defs>");
        s.push_str(&circle(
            cx,
            cy,
            r,
            "none",
            &with_alpha(&accent_c, 0.55),
            2.0,
        ));
        s.push_str(&circle(cx, cy, 28.0, "url(#sunGradK)", "", 0.0));
        s.push_str(&circle(cx, cy, 8.0, "#FFD47A", "", 0.0));
        s.push_str(&label(
            cx,
            cy + 17.0,
            "Sun",
            &with_alpha(C_GOLD, 0.8),
            10.0,
            "middle",
        ));
        let ang = -0.6f64;
        let ox = cx + ang.cos() * r;
        let oy = cy - ang.sin() * r;
        s.push_str(&circle(ox, oy, 8.0, &accent_c, C_BG, 2.0));
        s.push_str(&label(
            cx + r * 0.72,
            cy - 8.0,
            &format!("a = {} AU", fmt(a_dist, 0)),
            C_INK2,
            10.0,
            "middle",
        ));
        s.push_str(&line(
            cx,
            cy,
            ox,
            oy,
            &with_alpha(C_INK2, 0.35),
            1.2,
            Some("3 4"),
        ));
        s.push_str(&label(
            16.0,
            24.0,
            &format!("assumed T = {} yr", fmt(t_val, 1)),
            C_INK,
            11.0,
            "start",
        ));
        // balance bars
        let bx = w * 0.6;
        let by = h * 0.28;
        let bw = (w * 0.33).min(260.0);
        let max_v = a3.max(t2).max(80.0);
        s.push_str(&label(
            bx,
            by - 22.0,
            "KEPLER BALANCE",
            C_MUTED,
            10.0,
            "start",
        ));
        s.push_str(&label(
            bx,
            by - 4.0,
            &format!("a³ = {}", fmt(a3, 1)),
            C_INK2,
            11.0,
            "start",
        ));
        s.push_str(&rect(
            bx,
            by + 6.0,
            bw,
            12.0,
            "rgba(205,228,221,.1)",
            "",
            0.0,
            0.0,
        ));
        s.push_str(&rect(
            bx,
            by + 6.0,
            bw * (a3 / max_v).min(1.0),
            12.0,
            &with_alpha(&accent_c, 0.85),
            "",
            0.0,
            0.0,
        ));
        s.push_str(&label(
            bx,
            by + 40.0,
            &format!("T² = {}", fmt(t2, 1)),
            C_INK2,
            11.0,
            "start",
        ));
        s.push_str(&rect(
            bx,
            by + 50.0,
            bw,
            12.0,
            "rgba(205,228,221,.1)",
            "",
            0.0,
            0.0,
        ));
        let diff = (t2 - a3).abs();
        let t2_color = if diff < 0.5 {
            with_alpha(C_GREEN, 0.95)
        } else {
            with_alpha(C_WARM, 0.85)
        };
        s.push_str(&rect(
            bx,
            by + 50.0,
            bw * (t2 / max_v).min(1.0),
            12.0,
            &t2_color,
            "",
            0.0,
            0.0,
        ));
        if diff < 0.5 {
            s.push_str(&label(bx, by + 86.0, "Balanced ✓", C_GREEN, 11.0, "start"));
        } else {
            s.push_str(&label(
                bx,
                by + 86.0,
                &format!("difference {}", fmt(diff, 1)),
                C_INK2,
                11.0,
                "start",
            ));
        }
        let svg = svg_wrap(w, h, "Orbit balance simulation", &s);
        let ok = (t_val - target_period).abs() <= tol;
        let status = if ok {
            (
                "● Balanced: T² = a³ for a = 4 AU".to_string(),
                "is-ok".to_string(),
            )
        } else {
            (
                format!("Make T² equal a³ = {} — adjust the period", fmt(a3, 1)),
                String::new(),
            )
        };
        return rsx! {
            div { class: "sim", style: "--accent:{accent_c};",
                div { class: "sim-canvas-wrap", style: "aspect-ratio:1.62;", dangerous_inner_html: "{svg}" }
                div { class: "sim-controls",
                    SimSlider {
                        label: "assumed orbital period T".to_string(), min: 2.0, max: 24.0, step: 0.1,
                        value: t_val, display: format!("{} yr", fmt(t_val, 1)),
                        accent: accent_c.clone(), on_input: move |v| period.set(v),
                    }
                }
                div { class: "sim-readouts",
                    SimReadout { label: "T²".to_string(), value: fmt(t2, 2) }
                    SimReadout { label: format!("a³ (a={})", fmt(a_dist, 0)), value: fmt(a3, 1) }
                    SimReadout { label: "period".to_string(), value: format!("{} yr", fmt(t_val, 1)) }
                }
                SimStatus { text: status.0, kind: status.1 }
            }
        };
    }

    // Explore: orrery + log-log Kepler chart
    let sel = selected().min(planets_list.len().saturating_sub(1));
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let orrery_w = w * 0.57;
    let cx = orrery_w * 0.5;
    let cy = h * 0.5;
    let max_r = (orrery_w * 0.43).min(h * 0.43);
    let radius_of = |au: f64| 14.0 + (max_r - 14.0) * ((1.0 + au).log10() / 31.0_f64.log10());
    let mut s = String::new();
    s.push_str("<defs><radialGradient id=\"sunGradE\"><stop offset=\"0\" stop-color=\"rgba(255,210,120,.95)\"/><stop offset=\".5\" stop-color=\"rgba(255,170,70,.35)\"/><stop offset=\"1\" stop-color=\"rgba(255,170,70,0)\"/></radialGradient></defs>");
    for i in 0..28 {
        let x = (i as f64 * 197.3) % orrery_w;
        let y = (i as f64 * 91.7) % h;
        s.push_str(&circle(x, y, 0.9, "rgba(220,235,230,.14)", "", 0.0));
    }
    s.push_str(&circle(cx, cy, 26.0, "url(#sunGradE)", "", 0.0));
    s.push_str(&circle(cx, cy, 8.0, "#FFD47A", "", 0.0));
    s.push_str(&label(
        cx,
        cy + 17.0,
        "Sun",
        &with_alpha(C_GOLD, 0.8),
        10.0,
        "middle",
    ));
    for (i, pl) in planets_list.iter().enumerate() {
        let r = radius_of(pl.au);
        let is_sel = i == sel;
        let orbit_stroke = if is_sel {
            with_alpha(&accent_c, 0.55)
        } else {
            "rgba(205,228,221,.12)".to_string()
        };
        s.push_str(&circle(
            cx,
            cy,
            r,
            "none",
            &orbit_stroke,
            if is_sel { 1.6 } else { 1.0 },
        ));
        let a = ANGLES[i % ANGLES.len()];
        let px = cx + a.cos() * r;
        let py = cy - a.sin() * r;
        let col = COLORS[i % COLORS.len()];
        s.push_str(&circle(
            px,
            py,
            if is_sel { 6.0 } else { 4.2 },
            col,
            C_BG,
            1.6,
        ));
        if is_sel {
            s.push_str(&circle(px, py, 12.0, "none", &with_alpha(col, 0.55), 1.5));
        }
        s.push_str(&label(
            px + 8.0,
            py - 7.0,
            &pl.name.chars().take(2).collect::<String>().to_uppercase(),
            if is_sel { C_INK } else { C_MUTED },
            9.0,
            "start",
        ));
    }
    s.push_str(&label(
        16.0,
        22.0,
        "SOLAR SYSTEM · NASA DATA",
        C_MUTED,
        10.0,
        "start",
    ));
    s.push_str(&label(
        16.0,
        37.0,
        "radial scale compressed (log)",
        &with_alpha(C_MUTED, 0.7),
        9.0,
        "start",
    ));

    // log-log chart
    let cxl = orrery_w + 18.0;
    let cw = w - cxl - 14.0;
    let pad_l = 40.0;
    let pad_r = 12.0;
    let pad_t = 36.0;
    let pad_b = 36.0;
    let plot_w = cw - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let x0 = cxl + pad_l;
    let y0 = pad_t;
    let xmin = -0.5f64;
    let xmax = 1.65f64;
    let ymin = -1.0f64;
    let ymax = 3.0f64;
    let mx = |au: f64| x0 + ((au.log10() - xmin) / (xmax - xmin)) * plot_w;
    let my = |py: f64| y0 + (1.0 - (py.log10() - ymin) / (ymax - ymin)) * plot_h;
    for i in 0..=4 {
        let gy = y0 + plot_h * i as f64 / 4.0;
        s.push_str(&line(x0, gy, x0 + plot_w, gy, C_GRID, 1.0, None));
        let val = 10f64.powf(ymin + (ymax - ymin) * (1.0 - i as f64 / 4.0));
        let txt = if val >= 1.0 {
            format!("{}y", fmt(val, if val < 10.0 { 1 } else { 0 }))
        } else {
            format!("{}d", fmt(val * 365.0, 0))
        };
        s.push_str(&label(x0 - 6.0, gy, &txt, C_MUTED, 9.0, "end"));
        let gx = x0 + plot_w * i as f64 / 4.0;
        s.push_str(&line(gx, y0, gx, y0 + plot_h, C_GRID, 1.0, None));
        let val = 10f64.powf(xmin + (xmax - xmin) * i as f64 / 4.0);
        s.push_str(&label(
            gx,
            y0 + plot_h + 18.0,
            &format!("{} AU", fmt(val, if val < 10.0 { 1 } else { 0 })),
            C_MUTED,
            9.0,
            "middle",
        ));
    }
    let kp: Vec<(f64, f64)> = (0..=40)
        .map(|i| {
            let au = 10f64.powf(xmin + (xmax - xmin) * i as f64 / 40.0);
            (mx(au), my(au.powf(1.5)))
        })
        .collect();
    s.push_str(&polyline(
        &kp,
        &with_alpha(&accent_c, 0.45),
        1.4,
        Some("4 4"),
    ));
    for (i, pl) in planets_list.iter().enumerate() {
        let px = mx(pl.au);
        let py = my(pl.period_y);
        let on = i == sel;
        let col = COLORS[i % COLORS.len()];
        if on {
            s.push_str(&circle(px, py, 11.0, &with_alpha(col, 0.18), "", 0.0));
        }
        s.push_str(&circle(px, py, if on { 5.5 } else { 3.8 }, col, C_BG, 1.4));
        s.push_str(&label(
            px + 7.0,
            py - 8.0,
            &pl.name.chars().take(2).collect::<String>(),
            if on { C_INK } else { C_MUTED },
            9.0,
            "start",
        ));
    }
    s.push_str(&label(
        x0 + 4.0,
        y0 - 14.0,
        "T² = a³  (dashed)",
        &with_alpha(&accent_c, 0.8),
        10.0,
        "start",
    ));
    s.push_str(&label(
        x0 + plot_w,
        y0 - 14.0,
        "period vs distance · log–log",
        C_MUTED,
        9.0,
        "end",
    ));
    let svg = svg_wrap(w, h, "Solar system orrery and Kepler chart", &s);

    let sel_planet = planets_list.get(sel);
    let (pname, pdist, pperiod, pspeed, pmass) = if let Some(pl) = sel_planet {
        (
            pl.name.clone(),
            format!("{} AU", fmt(pl.au, 2)),
            if pl.period_y < 1.0 {
                format!("{} d", fmt(pl.period_d, 1))
            } else {
                format!("{} yr", fmt(pl.period_y, 1))
            },
            format!("{} km/s", fmt(pl.velocity_kms, 1)),
            format!(
                "{} ×10²⁴ kg",
                fmt(pl.mass_1e24, if pl.mass_1e24 > 100.0 { 0 } else { 2 })
            ),
        )
    } else {
        ("—".into(), "—".into(), "—".into(), "—".into(), "—".into())
    };

    let tabs: Vec<TabItem> = planets_list
        .iter()
        .enumerate()
        .map(|(i, pl)| TabItem::new(i.to_string(), pl.name.clone()))
        .collect();

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.62;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                div { class: "sim-selector",
                    SimTabs {
                        items: tabs,
                        active: sel.to_string(),
                        on_pick: move |id: String| {
                            if let Ok(v) = id.parse::<usize>() {
                                selected.set(v);
                            }
                        },
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "planet".to_string(), value: pname }
                SimReadout { label: "distance".to_string(), value: pdist }
                SimReadout { label: "orbital period".to_string(), value: pperiod }
                SimReadout { label: "orbital speed".to_string(), value: pspeed }
                SimReadout { label: "mass".to_string(), value: pmass }
            }
            SimStatus { text: "Pick a planet in the selector to inspect its NASA data".to_string() }
        }
    }
}
