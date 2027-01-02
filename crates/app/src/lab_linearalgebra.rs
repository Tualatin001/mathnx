//! Linear Algebra Lab — editable 2×2 matrix grid (shared `.matrix-input`
//! contract), live transformed grid/unit square/eigenlines/basis vectors,
//! determinant/trace/eigenvalue/classification readouts and YAML presets.

use super::{clamp, fmt, next_uid, svg_shell};
use dioxus::prelude::*;
use mathnx_content::data;
use mathnx_content::lab_math::{EigenKind, Mat2};
use mathnx_content::labs::LabTask;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::OnceLock;

const PRESETS: [(&str, f64, f64, f64, f64, &str); 7] = [
    ("symmetric", 1.5, 1.0, 1.0, 1.5, "Symmetric stretch"),
    ("rotation", 0.0, -1.0, 1.0, 0.0, "Rotate 90°"),
    ("shear", 1.0, 1.0, 0.0, 1.0, "Horizontal shear"),
    ("stretch", 2.0, 0.0, 0.0, 0.5, "Axis stretch"),
    ("reflect", 0.0, 1.0, 1.0, 0.0, "Reflect y = x"),
    ("fibonacci", 1.0, 1.0, 1.0, 0.0, "Fibonacci matrix"),
    ("collapse", 1.0, 0.5, 2.0, 1.0, "Collapse (det 0)"),
];

#[derive(Default, serde::Deserialize)]
struct VisFile {
    #[serde(default)]
    labs: Vec<VisLab>,
}
#[derive(Default, serde::Deserialize)]
struct VisLab {
    #[serde(default)]
    categories: Vec<VisCat>,
}
#[derive(Default, serde::Deserialize)]
struct VisCat {
    #[serde(default)]
    tasks: Vec<VisTask>,
}
#[derive(Default, serde::Deserialize)]
struct VisTask {
    #[serde(default)]
    id: String,
    #[serde(default)]
    visual: Option<VisMatrix>,
}
#[derive(Clone, Copy, Default, serde::Deserialize)]
struct VisMatrix {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
}

fn visual_map() -> &'static HashMap<String, [f64; 4]> {
    static MAP: OnceLock<HashMap<String, [f64; 4]>> = OnceLock::new();
    MAP.get_or_init(|| {
        let parsed: VisFile = serde_yaml_ng::from_str(data::LABS_YAML).unwrap_or_default();
        let mut map = HashMap::new();
        for lab in parsed.labs {
            for cat in lab.categories {
                for task in cat.tasks {
                    if let Some(m) = task.visual {
                        map.insert(task.id, [m.a, m.b, m.c, m.d]);
                    }
                }
            }
        }
        map
    })
}

#[allow(dead_code)]
fn parse_cell(s: &str) -> f64 {
    let v = s.trim().parse::<f64>().unwrap_or(0.0);
    clamp(v, -20.0, 20.0)
}

#[component]
pub fn LinearAlgebraWorkbench(active_task: Signal<Option<LabTask>>) -> Element {
    let raws = use_signal(|| {
        [
            "1.5".to_string(),
            "1".to_string(),
            "1".to_string(),
            "1.5".to_string(),
        ]
    });
    let vals = use_signal(|| [1.5f64, 1.0, 1.0, 1.5]);

    let active_task_eff = active_task;
    let mut raws_eff = raws;
    let mut vals_eff = vals;
    use_effect(move || {
        let id_opt = active_task_eff.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some(v) = visual_map().get(&id) {
                vals_eff.set(*v);
                raws_eff.set([fmt(v[0], 1), fmt(v[1], 1), fmt(v[2], 1), fmt(v[3], 1)]);
            }
        }
    });

    let r = raws();
    let cur_vals = vals();
    let [a, b, c, d] = cur_vals;
    let mat = Mat2::new(a, b, c, d);
    let det = mat.det();
    let tr = mat.trace();
    let eig = mat.eigen();

    let w = 760.0;
    let h = 470.0;
    let cx = 380.0;
    let cy = 235.0;
    let scale = 52.0;
    let x_of = |x: f64| cx + x * scale;
    let y_of = |y: f64| cy - y * scale;
    let p_str = |x: f64, y: f64| format!("{:.1} {:.1}", x_of(x), y_of(y));

    let uid = next_uid();
    let clip_id = format!("la-clip-{uid}");
    let coral_id = format!("la-arrow-coral-{uid}");
    let green_id = format!("la-arrow-green-{uid}");
    let mut g = String::new();
    let _ = write!(
        g,
        "<defs><clipPath id=\"{clip_id}\"><rect x=\"12\" y=\"12\" width=\"736\" height=\"446\" rx=\"20\"/></clipPath><marker id=\"{coral_id}\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M0 0L10 5L0 10z\" fill=\"#FF6B4A\"/></marker><marker id=\"{green_id}\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M0 0L10 5L0 10z\" fill=\"#0E9E7B\"/></marker></defs>"
    );
    g.push_str(
        "<rect x=\"12\" y=\"12\" width=\"736\" height=\"446\" rx=\"20\" class=\"lab-svg-panel\"/>",
    );
    let _ = write!(g, "<g clip-path=\"url(#{clip_id})\">");
    for k in -5..=5 {
        let kf = k as f64;
        let vx1 = a * kf + b * -5.0;
        let vy1 = c * kf + d * -5.0;
        let vx2 = a * kf + b * 5.0;
        let vy2 = c * kf + d * 5.0;
        let cls = if k == 0 {
            "la-grid-line is-axis"
        } else {
            "la-grid-line"
        };
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"{cls}\"/>",
            x_of(vx1),
            y_of(vy1),
            x_of(vx2),
            y_of(vy2)
        );
        let hx1 = a * -5.0 + b * kf;
        let hy1 = c * -5.0 + d * kf;
        let hx2 = a * 5.0 + b * kf;
        let hy2 = c * 5.0 + d * kf;
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"{cls}\"/>",
            x_of(hx1),
            y_of(hy1),
            x_of(hx2),
            y_of(hy2)
        );
    }
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"la-orig-axis\"/><line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"la-orig-axis\"/>",
        x_of(-7.0),
        y_of(0.0),
        x_of(7.0),
        y_of(0.0),
        x_of(0.0),
        y_of(-5.0),
        x_of(0.0),
        y_of(5.0)
    );
    let sq = [
        p_str(0.0, 0.0),
        p_str(a, c),
        p_str(a + b, c + d),
        p_str(b, d),
    ]
    .join(" ");
    let _ = write!(
        g,
        "<polygon points=\"{sq}\" fill=\"var(--lc)\" fill-opacity=\"0.18\" stroke=\"var(--lc)\" stroke-width=\"2.4\" stroke-linejoin=\"round\"/>"
    );
    if eig.kind != EigenKind::Complex {
        let mut drawn_dirs: Vec<(f64, f64)> = Vec::new();
        for (ri, (lam, v)) in eig.rows.iter().enumerate() {
            let len = (v.0 * v.0 + v.1 * v.1).sqrt();
            if len < 1e-6 {
                continue;
            }
            let ux = v.0 / len;
            let uy = v.1 / len;
            if drawn_dirs.iter().any(|(dx, dy)| dx * ux + dy * uy > 0.999) {
                continue;
            }
            drawn_dirs.push((ux, uy));
            let t = 6.5;
            let _ = write!(
                g,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"la-eigenline\"/>",
                x_of(ux * -t),
                y_of(uy * -t),
                x_of(ux * t),
                y_of(uy * t)
            );
            let lx = ux * 4.2;
            let ly = uy * 4.2;
            let tx = x_of(lx).clamp(18.0, w - 92.0);
            let ty = y_of(ly).clamp(30.0, h - 22.0);
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"#855CF8\"/>",
                x_of(lx * 0.62),
                y_of(ly * 0.62)
            );
            let sub = if eig.rows.len() > 1 {
                if ri == 0 {
                    "₁"
                } else {
                    "₂"
                }
            } else {
                ""
            };
            let _ = write!(
                g,
                "<text x=\"{:.1}\" y=\"{:.1}\" class=\"la-eigen-label\">λ{sub} = {}</text>",
                tx + 9.0,
                ty - 8.0,
                fmt(*lam, 2)
            );
        }
    }
    let ox = x_of(0.0);
    let oy = y_of(0.0);
    let _ = write!(
        g,
        "<line x1=\"{ox:.1}\" y1=\"{oy:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#FF6B4A\" stroke-width=\"3.2\" stroke-linecap=\"round\" marker-end=\"url(#{coral_id})\"/><line x1=\"{ox:.1}\" y1=\"{oy:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#0E9E7B\" stroke-width=\"3.2\" stroke-linecap=\"round\" marker-end=\"url(#{green_id})\"/><circle cx=\"{ox:.1}\" cy=\"{oy:.1}\" r=\"5\" fill=\"var(--ink)\"/>",
        x_of(a),
        y_of(c),
        x_of(b),
        y_of(d)
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"la-vec-label\" style=\"fill:#FF6B4A\">Ae₁ = ({}, {})</text>",
        x_of(a * 0.55 + 0.15),
        y_of(c * 0.55 + 0.28),
        fmt(a, 1),
        fmt(c, 1)
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"la-vec-label\" style=\"fill:#0E9E7B\">Ae₂ = ({}, {})</text>",
        x_of(b * 0.55 - 0.2),
        y_of(d * 0.55 - 0.35),
        fmt(b, 1),
        fmt(d, 1)
    );
    if eig.kind == EigenKind::Complex {
        let _ = write!(
            g,
            "<text x=\"{cx}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"la-complex-note\">No real eigen-directions · complex conjugate eigenvalues {} ± {}i</text>",
            h - 28.0,
            fmt(eig.re, 2),
            fmt(eig.im, 2)
        );
    }
    g.push_str("</g>");
    let svg_doc = svg_shell("la-svg", 760, 470, &g);

    let det_text = fmt(det, 2);
    let tr_text = fmt(tr, 2);
    let eig_text = match eig.kind {
        EigenKind::Real => format!("λ = {}, {}", fmt(eig.l1, 2), fmt(eig.l2, 2)),
        EigenKind::Repeated => format!("λ = {} (repeated)", fmt(eig.l1, 2)),
        EigenKind::Complex => format!("{} ± {}i", fmt(eig.re, 2), fmt(eig.im, 2)),
    };
    let behaviour = mat.classification();

    rsx! {
        section { class: "lab-stage la-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "2×2 LINEAR MAP · LIVE WORKBENCH" } h3 { "Drag the entries. " em { "Watch the plane respond." } } }
                div { class: "stage-chips", id: "la-readout",
                    span { class: "chip coral", "det = {det_text}" }
                    span { class: "chip blue", "tr = {tr_text}" }
                    span { class: "chip violet", "{eig_text}" }
                }
            }
            div { class: "lab-canvas-wrap la-canvas", id: "la-stage", dangerous_inner_html: "{svg_doc}" }
            div { class: "lab-controls la-controls",
                div { class: "matrix-card la-matrix-card",
                    div { class: "matrix-card-head",
                        span { class: "mini-label", "Matrix A" }
                        span { class: "mini-hint", "columns = images of î and ĵ" }
                    }
                    div { class: "matrix-input-wrap",
                        span { class: "matrix-input is-lab",
                            span { class: "mat-bracket left" }
                            div { class: "mat-grid matrix-input-grid matrix-fields", style: "grid-template-columns:repeat(2,auto)",
                                for (idx, key) in ["a", "b", "c", "d"].iter().enumerate() {
                                    {
                                        let row = idx / 2;
                                        let col = idx % 2;
                                        let aria = format!("{key} — row {}, column {}", row + 1, col + 1);
                                        let val = r[idx].clone();
                                        let mut raws_input = raws;
                                        let mut vals_input = vals;
                                        rsx! {
                                            input {
                                                class: "matrix-cell-input",
                                                r#type: "number",
                                                step: "0.1",
                                                min: "-20",
                                                max: "20",
                                                inputmode: "decimal",
                                                autocomplete: "off",
                                                "data-r": "{row}",
                                                "data-c": "{col}",
                                                "data-idx": "{idx}",
                                                aria_label: "{aria}",
                                                value: "{val}",
                                                oninput: move |e| {
                                                    let raw = e.value();
                                                    let mut next_raw = raws_input();
                                                    next_raw[idx] = raw.clone();
                                                    raws_input.set(next_raw);
                                                    if let Ok(v) = raw.trim().parse::<f64>() {
                                                        if v.is_finite() {
                                                            let mut next_val = vals_input();
                                                            next_val[idx] = clamp(v, -20.0, 20.0);
                                                            vals_input.set(next_val);
                                                        }
                                                    }
                                                },
                                                onblur: move |_| {
                                                    let mut next_raw = raws_input();
                                                    let v = vals_input()[idx];
                                                    next_raw[idx] = fmt(v, 1);
                                                    raws_input.set(next_raw);
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                            span { class: "mat-bracket right" }
                        }
                    }
                }
                div { class: "matrix-presets la-presets", id: "la-presets",
                    for (id, pa, pb, pc, pd, name) in PRESETS {
                        {
                            let same = (pa - a).abs() < 1e-9
                                && (pb - b).abs() < 1e-9
                                && (pc - c).abs() < 1e-9
                                && (pd - d).abs() < 1e-9;
                            let mut raws_click = raws;
                            let mut vals_click = vals;
                            rsx! {
                                button {
                                    class: if same { "matrix-preset is-active" } else { "matrix-preset" },
                                    "data-la-preset": id,
                                    title: name,
                                    onclick: move |_| {
                                        vals_click.set([pa, pb, pc, pd]);
                                        raws_click.set([
                                            fmt(pa, 1),
                                            fmt(pb, 1),
                                            fmt(pc, 1),
                                            fmt(pd, 1),
                                        ]);
                                    },
                                    span { "{name}" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "lab-facts-row la-facts-row",
                div { class: "lab-fact", span { class: "fact-k", "Determinant" } strong { id: "la-fact-det", "{det_text}" } small { "signed area scale · det = ad − bc" } }
                div { class: "lab-fact", span { class: "fact-k", "Trace" } strong { id: "la-fact-trace", "{tr_text}" } small { "sum of eigenvalues · a + d" } }
                div { class: "lab-fact", span { class: "fact-k", "Eigenvalues" } strong { id: "la-fact-eig", "{eig_text}" } small { "roots of λ² − tr·λ + det = 0" } }
                div { class: "lab-fact", span { class: "fact-k", "Behaviour" } strong { id: "la-fact-type", "{behaviour}" } small { "what the map does to the plane" } }
            }
        }
    }
}
