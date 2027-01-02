use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string, co2, co2_stats, Co2Observation};

fn stats(data: &[Co2Observation], slope: f64, intercept: f64) -> (f64, f64) {
    if data.is_empty() {
        return (0.0, 0.0);
    }
    let mean = data.iter().map(|d| d.ppm).sum::<f64>() / data.len() as f64;
    let mut sse = 0.0;
    let mut sst = 0.0;
    for d in data {
        let x = d.year.saturating_sub(1959) as f64;
        let pred = intercept + slope * x;
        sse += (d.ppm - pred).powi(2);
        sst += (d.ppm - mean).powi(2);
    }
    let rmse = (sse / data.len() as f64).sqrt();
    let r2 = if sst > 0.0 { 1.0 - sse / sst } else { 0.0 };
    (rmse, r2)
}

#[component]
pub fn RegressionScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let tolerance = cfg_f64(cfg, "tolerance", 5.2);
    let accent_c = if accent.is_empty() {
        C_ROSE.to_string()
    } else {
        accent.clone()
    };
    let is_fit = mode == "fit";
    let data = co2();
    let best = co2_stats(data);

    let mut slope = use_signal(|| 1.0f64);
    let mut intercept = use_signal(|| 300.0f64);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        if is_fit && !solved() {
            let (rmse, _) = stats(data, slope(), intercept());
            if rmse <= tolerance {
                solved.set(true);
                on_solve.call(());
            }
        }
    });

    let sv = slope();
    let iv = intercept();
    let (rmse, r2) = stats(data, sv, iv);
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let pad_l = 48.0;
    let pad_r = 66.0;
    let pad_t = 26.0;
    let pad_b = 38.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let xmin = 1959.0;
    let xmax = 2025.0;
    let ymin = 300.0;
    let ymax = 440.0;
    let x = |yr: f64| pad_l + ((yr - xmin) / (xmax - xmin)) * plot_w;
    let y = |ppm: f64| pad_t + (1.0 - (ppm - ymin) / (ymax - ymin)) * plot_h;
    let mut s = String::new();
    for i in 0..=4 {
        let ppm = ymin + (ymax - ymin) * i as f64 / 4.0;
        let gy = y(ppm);
        s.push_str(&line(pad_l, gy, pad_l + plot_w, gy, C_GRID, 1.0, None));
        s.push_str(&label(
            pad_l - 8.0,
            gy,
            &format!("{}", ppm.round() as i32),
            C_MUTED,
            9.0,
            "end",
        ));
        let yr = xmin + (xmax - xmin) * i as f64 / 4.0;
        let gx = x(yr);
        s.push_str(&line(gx, pad_t, gx, pad_t + plot_h, C_GRID, 1.0, None));
        s.push_str(&label(
            gx,
            pad_t + plot_h + 16.0,
            &format!("{}", yr.round() as i32),
            C_MUTED,
            9.0,
            "middle",
        ));
    }
    s.push_str(&label(
        pad_l,
        pad_t - 12.0,
        "CO₂ (ppm)",
        C_MUTED,
        9.0,
        "start",
    ));
    s.push_str(&label(
        pad_l + plot_w,
        pad_t + plot_h + 30.0,
        "year",
        C_MUTED,
        9.0,
        "end",
    ));
    for d in data {
        let pred = iv + sv * (d.year.saturating_sub(1959) as f64);
        s.push_str(&line(
            x(d.year as f64),
            y(d.ppm),
            x(d.year as f64),
            y(pred),
            &with_alpha(C_WARM, 0.32),
            1.3,
            None,
        ));
    }
    for d in data {
        s.push_str(&circle(
            x(d.year as f64),
            y(d.ppm),
            3.4,
            &with_alpha(&accent_c, 0.9),
            C_BG,
            1.0,
        ));
    }
    let y1 = iv;
    let y2 = iv + sv * 66.0;
    s.push_str(&line(
        x(1959.0),
        y(y1),
        x(2025.0),
        y(y2),
        "#F5F0E6",
        2.3,
        None,
    ));
    s.push_str(&circle(x(1959.0), y(y1), 4.5, "#F5F0E6", C_BG, 1.5));
    s.push_str(&circle(x(2025.0), y(y2), 4.5, "#F5F0E6", C_BG, 1.5));
    s.push_str(&label(
        pad_l + 8.0,
        pad_t + 13.0,
        "NOAA GML · Mauna Loa annual mean",
        C_MUTED,
        9.0,
        "start",
    ));
    s.push_str(&label(
        pad_l + plot_w + 10.0,
        pad_t + 8.0,
        "observed",
        &with_alpha(&accent_c, 0.95),
        10.0,
        "start",
    ));
    s.push_str(&circle(
        pad_l + plot_w + 3.0,
        pad_t + 8.0,
        3.5,
        &accent_c,
        "",
        0.0,
    ));
    s.push_str(&label(
        pad_l + plot_w + 10.0,
        pad_t + 26.0,
        "model",
        C_INK,
        10.0,
        "start",
    ));
    s.push_str(&line(
        pad_l + plot_w - 2.0,
        pad_t + 26.0,
        pad_l + plot_w + 8.0,
        pad_t + 26.0,
        "#F5F0E6",
        2.2,
        None,
    ));
    let svg = svg_wrap(
        w,
        h,
        "Scatter plot of annual CO₂ observations with a tunable line of best fit",
        &s,
    );

    let (status_text, status_kind) = if is_fit {
        if rmse <= tolerance {
            (
                format!(
                    "● RMSE {} ppm — found the trend (best possible {})",
                    fmt(rmse, 2),
                    fmt(best.rmse, 2)
                ),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "Goal: RMSE ≤ {} ppm — currently {} ppm",
                    fmt(tolerance, 1),
                    fmt(rmse, 2)
                ),
                String::new(),
            )
        }
    } else {
        (
            "Move the line or press Fit least squares".to_string(),
            String::new(),
        )
    };

    let best_slope = (best.slope * 100.0).round() / 100.0;
    let best_intercept = best.intercept.round();

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.65;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "slope".to_string(), min: 0.3, max: 3.0, step: 0.05,
                    value: sv, display: format!("{} ppm/yr", fmt(sv, 2)),
                    accent: accent_c.clone(), on_input: move |v| slope.set(v),
                }
                SimSlider {
                    label: "line at 1959".to_string(), min: 240.0, max: 420.0, step: 1.0,
                    value: iv, display: format!("{} ppm", fmt(iv, 0)),
                    accent: accent_c.clone(), on_input: move |v| intercept.set(v),
                }
                if !is_fit {
                    div { class: "sim-actions",
                        SimButton {
                            label: "Fit least squares".to_string(), primary: true,
                            on_click: move |_| {
                                slope.set(best_slope);
                                intercept.set(best_intercept);
                            },
                        }
                        SimButton {
                            label: "Random line".to_string(),
                            on_click: move |_| {
                                slope.set(0.8);
                                intercept.set(340.0);
                            },
                        }
                    }
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "slope".to_string(), value: format!("{} ppm/yr", fmt(sv, 2)) }
                SimReadout { label: "predicted 1959".to_string(), value: format!("{} ppm", fmt(iv, 1)) }
                SimReadout { label: "RMSE".to_string(), value: format!("{} ppm", fmt(rmse, 2)) }
                SimReadout { label: "R²".to_string(), value: fmt(r2, 3) }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
