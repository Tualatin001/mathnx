use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string};

const TARGET_SQUARE: [f64; 5] = [1.0, 0.0, 1.0 / 3.0, 0.0, 1.0 / 5.0];
const TARGET_SAW: [f64; 5] = [1.0, -0.5, 1.0 / 3.0, -0.25, 1.0 / 5.0];
const TARGET_TRIANGLE: [f64; 5] = [1.0, 0.0, -1.0 / 9.0, 0.0, 1.0 / 25.0];
const TARGET_PURE: [f64; 5] = [1.0, 0.0, 0.0, 0.0, 0.0];

fn sum_at(x: f64, amps: &[f64; 5]) -> f64 {
    let mut y = 0.0;
    for n in 1..=5 {
        y += amps[n - 1] * (n as f64 * x).sin();
    }
    y
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            T[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn wav_data_uri(amps: &[f64; 5]) -> String {
    let sample_rate: u32 = 16_000;
    let duration = 0.65f64;
    let n_samples = (sample_rate as f64 * duration) as usize;
    let sum_abs: f64 = amps.iter().map(|a| a.abs()).sum::<f64>().max(1e-6);
    let scale = 0.28 / sum_abs;
    let data_size = (n_samples * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_size as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());
    for i in 0..n_samples {
        let t = i as f64 / sample_rate as f64;
        let mut v = 0.0;
        for n in 1..=5 {
            v += amps[n - 1] * (2.0 * std::f64::consts::PI * 196.0 * n as f64 * t).sin();
        }
        let sample = (v * scale).clamp(-1.0, 1.0);
        let pcm = (sample * 32767.0) as i16;
        bytes.extend_from_slice(&pcm.to_le_bytes());
    }
    format!("data:audio/wav;base64,{}", base64(&bytes))
}

#[component]
pub fn WavesScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let target_name = cfg_string(cfg, "target").unwrap_or_else(|| "square".into());
    let tolerance = cfg_f64(cfg, "tolerance", 0.05);
    let accent_c = if accent.is_empty() {
        "#FB923C".to_string()
    } else {
        accent.clone()
    };
    let is_match = mode == "match";
    let target_amps = match target_name.as_str() {
        "saw" => TARGET_SAW,
        "triangle" => TARGET_TRIANGLE,
        "pure" => TARGET_PURE,
        _ => TARGET_SQUARE,
    };

    let mut amps = use_signal(|| TARGET_PURE);
    let mut sound_on = use_signal(|| false);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        if is_match && !solved() {
            let a = amps();
            let mut rms = 0.0;
            for i in 0..=160 {
                let x = 2.0 * std::f64::consts::PI * i as f64 / 160.0;
                let diff = sum_at(x, &a) - sum_at(x, &target_amps);
                rms += diff * diff;
            }
            rms = (rms / 161.0).sqrt();
            if rms <= tolerance {
                solved.set(true);
                on_solve.call(());
            }
        }
    });

    let cur = amps();
    let sound = sound_on();
    let mut peak = 0.0f64;
    for i in 0..=320 {
        let x = 2.0 * std::f64::consts::PI * i as f64 / 320.0;
        peak = peak.max(sum_at(x, &cur).abs());
    }
    let mut rms = 0.0f64;
    if is_match {
        for i in 0..=160 {
            let x = 2.0 * std::f64::consts::PI * i as f64 / 160.0;
            let diff = sum_at(x, &cur) - sum_at(x, &target_amps);
            rms += diff * diff;
        }
        rms = (rms / 161.0).sqrt();
    }

    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let pad_l = 30.0;
    let pad_r = 24.0;
    let pad_t = 26.0;
    let pad_b = 32.0;
    let plot_w = w - pad_l - pad_r;
    let plot_h = h - pad_t - pad_b;
    let x0 = pad_l;
    let y0 = pad_t;
    let xm = |x: f64| x0 + (x / (2.0 * std::f64::consts::PI)) * plot_w;
    let ymax = 2.2f64
        .max(sum_at(std::f64::consts::FRAC_PI_2, &target_amps).abs() + 0.6)
        .max(cur.iter().map(|v| v.abs() * 1.2).fold(0.0, f64::max));
    let ym = |v: f64| y0 + (1.0 - (v + ymax) / (2.0 * ymax)) * plot_h;
    let mut s = String::new();
    for i in 0..=4 {
        let gy = y0 + plot_h * i as f64 / 4.0;
        s.push_str(&line(x0, gy, x0 + plot_w, gy, C_GRID, 1.0, None));
        let gx = x0 + plot_w * i as f64 / 4.0;
        s.push_str(&line(gx, y0, gx, y0 + plot_h, C_GRID, 1.0, None));
    }
    s.push_str(&line(x0, ym(0.0), x0 + plot_w, ym(0.0), C_LINE, 1.2, None));
    s.push_str(&label(x0 - 4.0, ym(0.0), "0", C_MUTED, 9.0, "end"));
    s.push_str(&label(
        xm(std::f64::consts::PI),
        y0 + plot_h + 16.0,
        "π",
        C_MUTED,
        9.0,
        "middle",
    ));
    s.push_str(&label(
        xm(2.0 * std::f64::consts::PI),
        y0 + plot_h + 16.0,
        "2π",
        C_MUTED,
        9.0,
        "end",
    ));
    s.push_str(&label(
        x0,
        y0 - 12.0,
        "SUPERPOSITION",
        C_MUTED,
        10.0,
        "start",
    ));
    for n in 1..=5 {
        let amp = cur[n - 1];
        if amp.abs() < 0.03 {
            continue;
        }
        let pts: Vec<(f64, f64)> = (0..=220)
            .map(|i| {
                let x = 2.0 * std::f64::consts::PI * i as f64 / 220.0;
                (xm(x), ym(amp * (n as f64 * x).sin()))
            })
            .collect();
        s.push_str(&polyline(
            &pts,
            &with_alpha(&accent_c, 0.22),
            1.2,
            Some("3 4"),
        ));
    }
    if is_match {
        let pts: Vec<(f64, f64)> = (0..=220)
            .map(|i| {
                let x = 2.0 * std::f64::consts::PI * i as f64 / 220.0;
                (xm(x), ym(sum_at(x, &target_amps)))
            })
            .collect();
        s.push_str(&polyline(&pts, "rgba(244,239,228,.55)", 2.0, Some("6 5")));
    }
    let pts: Vec<(f64, f64)> = (0..=320)
        .map(|i| {
            let x = 2.0 * std::f64::consts::PI * i as f64 / 320.0;
            (xm(x), ym(sum_at(x, &cur)))
        })
        .collect();
    s.push_str(&polyline(&pts, &accent_c, 2.8, None));
    s.push_str(&label(
        x0 + plot_w,
        y0 - 12.0,
        "synthesized",
        &accent_c,
        10.0,
        "end",
    ));
    if is_match {
        s.push_str(&label(
            x0 + plot_w,
            y0 + 6.0,
            "dashed = ghost target",
            C_MUTED,
            9.0,
            "end",
        ));
    }
    let svg = svg_wrap(
        w,
        h,
        "Sum of five sine harmonics and target ghost waveform",
        &s,
    );

    let (status_text, status_kind) = if is_match {
        if rms <= tolerance {
            (
                format!("● Ghost matched (error {})", fmt(rms, 3)),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "Match the ghost — error {} (need ≤ {})",
                    fmt(rms, 3),
                    fmt(tolerance, 2)
                ),
                String::new(),
            )
        }
    } else {
        (
            "Slide the harmonics or try a preset".to_string(),
            String::new(),
        )
    };
    let error_display = if is_match {
        format!("{} / tol {}", fmt(rms, 3), fmt(tolerance, 2))
    } else {
        "—".to_string()
    };
    let sound_state = if sound {
        "playing".to_string()
    } else {
        "off".to_string()
    };
    let sound_btn_label = if sound {
        "Mute".to_string()
    } else {
        "Hear it".to_string()
    };
    let audio_html = if sound && cur.iter().any(|a| a.abs() >= 0.02) {
        format!(
            "<audio controls autoplay src=\"{}\"></audio>",
            wav_data_uri(&cur)
        )
    } else {
        String::new()
    };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.7;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                div { class: "sim-controls-grid five",
                    for (i, label_txt) in ["harmonic 1", "harmonic 2", "harmonic 3", "harmonic 4", "harmonic 5"].iter().enumerate() {
                        SimSlider {
                            label: label_txt.to_string(),
                            min: -1.0, max: 1.0, step: 0.05,
                            value: cur[i],
                            display: fmt(cur[i], 2),
                            accent: accent_c.clone(),
                            on_input: move |v: f64| {
                                let mut next = amps();
                                next[i] = v;
                                amps.set(next);
                            },
                        }
                    }
                }
                div { class: "sim-actions",
                    if !is_match {
                        SimButton { label: "Pure".to_string(), on_click: move |_| amps.set(TARGET_PURE) }
                        SimButton { label: "Square".to_string(), on_click: move |_| amps.set(TARGET_SQUARE) }
                        SimButton { label: "Saw".to_string(), on_click: move |_| amps.set(TARGET_SAW) }
                        SimButton { label: "Triangle".to_string(), on_click: move |_| amps.set(TARGET_TRIANGLE) }
                    }
                    SimButton { label: "↺ Reset".to_string(), on_click: move |_| amps.set(TARGET_PURE) }
                    SimButton {
                        label: sound_btn_label,
                        on_click: move |_| sound_on.set(!sound_on()),
                    }
                }
            }
            if !audio_html.is_empty() {
                div { class: "sim-audio", dangerous_inner_html: "{audio_html}" }
            }
            div { class: "sim-readouts",
                SimReadout { label: "peak value".to_string(), value: fmt(peak, 2) }
                SimReadout { label: "error vs ghost".to_string(), value: error_display }
                SimReadout { label: "sound".to_string(), value: sound_state }
            }
            SimStatus { text: status_text, kind: status_kind }
        }
    }
}
