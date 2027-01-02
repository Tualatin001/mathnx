use super::common::*;
use crate::polymath::ui::fmt;
use dioxus::prelude::*;
use mathnx_content::polymath::{cfg_f64, cfg_string};
use std::sync::OnceLock;

const COLS: usize = 50;
const ROWS: usize = 20;
const N: usize = 1000;

fn order() -> &'static [usize] {
    static CELL: OnceLock<Vec<usize>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut arr: Vec<usize> = (0..N).collect();
        let mut s: u32 = 1_234_567;
        if N > 1 {
            for i in (1..N).rev() {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let r = (s as f64) / 4_294_967_296.0;
                let j = ((r * (i + 1) as f64).floor() as usize).min(i);
                arr.swap(i, j);
            }
        }
        arr
    })
}

struct Counts {
    tp: f64,
    fn_: f64,
    fp: f64,
    tn: f64,
    ppv: f64,
}

fn counts(prev: f64, sens: f64, fpr: f64) -> Counts {
    let sick = N as f64 * prev;
    let healthy = N as f64 * (1.0 - prev);
    let tp = sick * sens;
    let fn_ = sick * (1.0 - sens);
    let fp = healthy * fpr;
    let tn = healthy * (1.0 - fpr);
    let ppv = if tp + fp > 0.0 { tp / (tp + fp) } else { 0.0 };
    Counts {
        tp,
        fn_,
        fp,
        tn,
        ppv,
    }
}

#[component]
pub fn BayesScene(
    config: Option<serde_yaml_ng::Value>,
    accent: String,
    on_solve: EventHandler<()>,
) -> Element {
    let cfg = config.as_ref();
    let mode = cfg_string(cfg, "mode").unwrap_or_else(|| "explore".into());
    let init_prev = cfg_f64(cfg, "prevalence", 0.01);
    let init_sens = cfg_f64(cfg, "sensitivity", 0.95);
    let init_fpr = cfg_f64(cfg, "fpr", 0.05);
    let target_ppv = cfg_f64(cfg, "targetPpv", 0.75);
    let accent_c = if accent.is_empty() {
        C_ROSE.to_string()
    } else {
        accent.clone()
    };
    let is_target = mode == "target";

    let mut prev = use_signal(|| init_prev);
    let mut sens = use_signal(|| init_sens);
    let mut fpr = use_signal(|| init_fpr);
    let mut solved = use_signal(|| false);

    use_effect(move || {
        let c = counts(prev(), sens(), fpr());
        if is_target && c.ppv >= target_ppv && !solved() {
            solved.set(true);
            on_solve.call(());
        }
    });

    let pv = prev();
    let sv = sens();
    let fv = fpr();
    let c = counts(pv, sv, fv);

    // build 1000-dot grid
    let mut cats: Vec<(usize, &'static str)> = vec![
        (c.tp.round().max(0.0) as usize, "tp"),
        (c.fn_.round().max(0.0) as usize, "fn"),
        (c.fp.round().max(0.0) as usize, "fp"),
        (c.tn.round().max(0.0) as usize, "tn"),
    ];
    let mut total: usize = cats.iter().map(|(n, _)| *n).sum();
    while total < N {
        cats[3].0 += 1;
        total += 1;
    }
    while total > N {
        if cats[3].0 > 0 {
            cats[3].0 -= 1;
            total -= 1;
        } else {
            break;
        }
    }
    let mut kind_for_cell = vec!["tn"; N];
    let ord = order();
    let mut cell_idx = 0usize;
    for (num, kind) in &cats {
        for _ in 0..*num {
            if cell_idx < N {
                kind_for_cell[ord[cell_idx]] = kind;
                cell_idx += 1;
            }
        }
    }
    let w: f64 = 600.0;
    let h: f64 = 380.0;
    let pad_x = (w * 0.05).max(20.0);
    let top = 38.0;
    let grid_w = w - pad_x * 2.0;
    let cell = (grid_w / COLS as f64).min((h - top - 46.0) / ROWS as f64);
    let ox = (w - cell * COLS as f64) / 2.0;
    let oy = top + ((h - top - 46.0) - cell * ROWS as f64) / 2.0;
    let mut s = String::new();
    for i in 0..N {
        let col = (i % COLS) as f64;
        let row = (i / COLS) as f64;
        let x = ox + col * cell + cell / 2.0;
        let y = oy + row * cell + cell / 2.0;
        match kind_for_cell[i] {
            "tp" => s.push_str(&circle(x, y, cell * 0.45, &accent_c, "#0A0F12", 0.8)),
            "fn" => s.push_str(&circle(
                x,
                y,
                cell * 0.42,
                &with_alpha(&accent_c, 0.32),
                &accent_c,
                0.8,
            )),
            "fp" => s.push_str(&circle(x, y, cell * 0.45, "#FF8A65", "#0A0F12", 0.8)),
            _ => s.push_str(&circle(x, y, cell * 0.3, "rgba(205,228,221,.12)", "", 0.0)),
        }
    }
    s.push_str(&label(ox, 20.0, "1,000 PEOPLE", C_MUTED, 10.0, "start"));
    s.push_str(&label(
        w - pad_x,
        20.0,
        &format!("disease {}% · test +", fmt(pv * 100.0, 1)),
        C_INK2,
        10.0,
        "end",
    ));
    let ly = h - 20.0;
    let items = [
        ("true +", accent_c.clone(), c.tp),
        ("false −", with_alpha(&accent_c, 0.32), c.fn_),
        ("false +", "#FF8A65".to_string(), c.fp),
        ("true −", "rgba(205,228,221,.35)".to_string(), c.tn),
    ];
    let mut lx = ox;
    for (name, color, num) in items.iter() {
        s.push_str(&circle(lx + 5.0, ly, 4.0, color, "", 0.0));
        s.push_str(&label(
            lx + 15.0,
            ly,
            &format!("{} {}", name, num.round() as i32),
            C_INK2,
            10.0,
            "start",
        ));
        lx += 118.0;
    }
    let ppv_good = c.ppv >= target_ppv && is_target;
    s.push_str(&label_w(
        ox,
        h - 44.0,
        &format!("P(condition | +) = {}%", fmt(c.ppv * 100.0, 1)),
        if ppv_good { C_GREEN } else { C_INK },
        13.0,
        "start",
        700,
    ));
    let svg = svg_wrap(
        w,
        h,
        "One thousand people grid showing true and false test positives",
        &s,
    );

    let (status_text, status_kind) = if is_target {
        if c.ppv >= target_ppv {
            (
                format!(
                    "● PPV {}% ≥ {}% — positive results are now more likely true than false",
                    fmt(c.ppv * 100.0, 1),
                    fmt(target_ppv * 100.0, 0)
                ),
                "is-ok".to_string(),
            )
        } else {
            (
                format!(
                    "PPV {}% — false positives outnumber true positives. Lower FPR and/or raise prevalence.",
                    fmt(c.ppv * 100.0, 1)
                ),
                String::new(),
            )
        }
    } else {
        ("Each dot is one person".to_string(), String::new())
    };
    let ppv_cls = if c.ppv >= target_ppv { "is-ok" } else { "" };

    rsx! {
        div { class: "sim", style: "--accent:{accent_c};",
            div { class: "sim-canvas-wrap", style: "aspect-ratio:1.55;", dangerous_inner_html: "{svg}" }
            div { class: "sim-controls",
                SimSlider {
                    label: "prevalence".to_string(), min: 0.1, max: 20.0, step: 0.1,
                    value: pv * 100.0, display: format!("{}%", fmt(pv * 100.0, 1)),
                    accent: accent_c.clone(), on_input: move |v| prev.set(v / 100.0),
                }
                SimSlider {
                    label: "sensitivity".to_string(), min: 50.0, max: 100.0, step: 1.0,
                    value: sv * 100.0, display: format!("{}%", fmt(sv * 100.0, 0)),
                    accent: accent_c.clone(), on_input: move |v| sens.set(v / 100.0),
                }
                SimSlider {
                    label: "false-positive rate".to_string(), min: 0.0, max: 20.0, step: 0.5,
                    value: fv * 100.0, display: format!("{}%", fmt(fv * 100.0, 1)),
                    accent: accent_c.clone(), on_input: move |v| fpr.set(v / 100.0),
                }
            }
            div { class: "sim-readouts",
                SimReadout { label: "P(condition | positive)".to_string(), value: format!("{}%", fmt(c.ppv * 100.0, 1)), class: ppv_cls.to_string() }
                SimReadout { label: "true positives".to_string(), value: format!("{}", c.tp.round() as i32) }
                SimReadout { label: "false positives".to_string(), value: format!("{}", c.fp.round() as i32) }
                SimReadout { label: "prevalence".to_string(), value: format!("{}%", fmt(pv * 100.0, 1)) }
            }
            SimStatus { text: status_text, kind: status_kind }
            if is_target {
                div { class: "sim-actions sim-reset-row",
                    SimButton {
                        label: "↺ Reset to rare-disease defaults".to_string(),
                        on_click: move |_| {
                            prev.set(0.01);
                            sens.set(0.95);
                            fpr.set(0.05);
                        },
                    }
                }
            }
        }
    }
}
