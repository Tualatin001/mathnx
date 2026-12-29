//! Interactive Labs — 7 workbenches + 161 YAML drills + mini-lessons.
//! Workbenches are interactive Rust/SVG readouts; drills use the shared
//! calm answer grammar and YAML grading helpers.

use crate::state::{tex_plain, AppCtx};
use dioxus::prelude::*;
use lattice_core::data;
use lattice_core::labs::{check_lab_task, LabBank, LabTask};

fn wb_svg(h: u32, inner: &str) -> String {
    format!("<svg viewBox=\"0 0 560 {h}\" class=\"anim-svg\" xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"560\" height=\"{h}\" rx=\"12\" fill=\"var(--paper)\"/>{inner}</svg>")
}

#[component]
pub fn LabsHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let bank = LabBank::load();
    let labs = bank.labs();
    let total_solved: u64 = labs
        .iter()
        .map(|l| save.mode_solved(&format!("lab:{}", l.id)))
        .sum();
    rsx! {
        div { class: "page labs-page",
            header { class: "quiet-head",
                div {
                    div { class: "eyebrow", span { class: "dot violet" } "INTERACTIVE LABS · YAML BANKS" }
                    h1 { "See the structure. " em { "Play with it." } }
                    p { "7 live workbenches with instant readouts, a collapsible mini-lesson and 161 drills." }
                }
                div { class: "quiet-head-side",
                    div { class: "mini-stat", strong { "{labs.len()}" } span { "labs" } }
                    div { class: "mini-stat", strong { "{total_solved}" } span { "drills solved" } }
                }
            }
            div { class: "labs-grid",
                for (i, lab) in labs.iter().enumerate() {
                    {
                        let solved = save.mode_solved(&format!("lab:{}", lab.id));
                        let color = lab.color.clone().unwrap_or_else(|| "#7A54E8".into());
                        let tasks: usize = lab.categories.iter().map(|c| c.tasks.len()).sum();
                        let href = format!("#/labs/{}", lab.id);
                        let glyph = match lab.id.as_str() { "trig" => "∿", "complex" => "◉", "quaternion" => "◈", "geometry" => "△", "graphs" => "⬡", "numbertheory" => "⟳", _ => "▱" };
                        rsx! {
                            a { class: "lab-card", href: "{href}", style: "--lc:{color}; --i:{i};",
                                div { class: "lab-card-top",
                                    span { class: "lab-ico", "{glyph}" }
                                    span { class: "lab-preview" }
                                }
                                h2 { "{lab.title}" }
                                div { class: "lab-tagline", "{lab.tagline}" }
                                div { class: "lab-foot",
                                    span { class: "lab-solved", if solved > 0 { "{solved}/{tasks} solved" } else { "{tasks} drills · new" } }
                                    span { class: "lab-open", "Open lab →" }
                                }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note", "Source: " code { "data/labs.yaml" } " + " code { "data/lab_lessons.yaml" } }
        }
    }
}

#[component]
pub fn LabView(id: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let bank = LabBank::load();
    let Some(lab) = bank.get(&id).cloned() else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "Lab not found" } button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/labs"), "All labs" } } } };
    };
    let accent = lab.color.clone().unwrap_or_else(|| "#7A54E8".into());
    let lesson = data::lab_lessons().get(&id).cloned();
    let mut cat_idx = use_signal(|| 0usize);
    let cats = lab.categories.clone();
    let ci = cat_idx().min(cats.len().saturating_sub(1));
    let active_cat = cats
        .get(ci)
        .cloned()
        .unwrap_or_else(|| lattice_core::labs::LabCategory {
            id: String::new(),
            title: String::new(),
            tasks: vec![],
        });
    let lab_id_work = id.clone();
    let color_work = accent.clone();
    let lesson_id = id.clone();
    let accent_lesson = accent.clone();
    let accent_drill = accent.clone();
    rsx! {
        div { class: "page lab-page", style: "--lc:{accent};",
            header { class: "lesson-top lab-top",
                button { class: "btn-quiet", onclick: move |_| ctx.navigate("#/labs"), "← Labs" }
                div { class: "lesson-id",
                    span { class: "lesson-badge", "{lab.short.to_uppercase()}" }
                    div { div { class: "eyebrow", "{lab.eyebrow}" } h1 { "{lab.title}" } }
                }
                div { class: "lab-tagline-pill", "{lab.tagline}" }
            }
            if let Some(l) = &lesson {
                details { class: "mini-lesson-fold",
                    summary {
                        span { class: "mini-tag", "MINI-LESSON" }
                        strong { "{l.title}" }
                        span { class: "fold-hint", "intuition · formulas · worked example · pitfalls" }
                    }
                    div { class: "mini-lesson-body",
                        RichTextSimple { text: l.intro.clone() }
                        div { class: "mini-cols",
                            div {
                                div { class: "eyebrow", "BIG IDEAS" }
                                ul { for b in l.big_ideas.iter() { li { "{tex_plain(b)}" } } }
                            }
                            div {
                                div { class: "eyebrow", "FORMULAS" }
                                div { class: "formula-list",
                                    for f in l.formulas.iter() { div { class: "formula-line", "{tex_plain(f)}" } }
                                }
                            }
                        }
                        div { class: "worked-mini",
                            div { class: "eyebrow", "WORKED EXAMPLE" }
                            strong { "{l.example.title}" }
                            p { "{tex_plain(&l.example.problem)}" }
                            ol { for st in l.example.steps.iter() { li { "{tex_plain(st)}" } } }
                            if !l.example.answer.is_empty() { div { class: "answer-box", strong { "{tex_plain(&l.example.answer)}" } } }
                        }
                        div {
                            div { class: "eyebrow", "PITFALLS" }
                            div { class: "pitfalls",
                                for p in l.pitfalls.iter() { div { class: "pitfall", span { class: "xmark", "✕" } span { "{tex_plain(p)}" } } }
                            }
                        }
                    }
                }
            }
            div { class: "lab-layout",
                section { class: "panel lab-workbench",
                    { workbench(&lab_id_work, &color_work) }
                }
                section { class: "panel lab-drill-panel",
                    div { class: "drill-head",
                        div { class: "eyebrow", "DRILL · {active_cat.title.to_uppercase()} · {ci + 1}/{cats.len()}" }
                        div { class: "lab-cats",
                            for (i, c) in cats.iter().enumerate() {
                                button {
                                    class: if i == ci { "cat-tab is-active" } else { "cat-tab" },
                                    onclick: move |_| cat_idx.set(i),
                                    "{c.title}"
                                }
                            }
                        }
                    }
                    LabDrill {
                        key: "{id}-{ci}",
                        lab_id: id.clone(),
                        category_title: active_cat.title.clone(),
                        tasks: active_cat.tasks.clone(),
                        accent: accent_drill.clone(),
                    }
                }
            }
            if !lab.formulas.is_empty() || !lab.facts.is_empty() {
                div { class: "lab-refs",
                    if !lab.formulas.is_empty() {
                        section { class: "panel",
                            div { class: "eyebrow", "FORMULA SHEET" }
                            div { class: "formula-list",
                                for f in lab.formulas.iter() { div { class: "formula-line", "{tex_plain(f)}" } }
                            }
                        }
                    }
                    if !lab.facts.is_empty() {
                        section { class: "panel",
                            div { class: "eyebrow", "BEAUTIFUL FACTS" }
                            div { class: "facts-grid",
                                for f in lab.facts.iter() {
                                    div { class: "fact-card", strong { "{f.title}" } p { "{tex_plain(&f.body)}" } }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "sr-hidden", "{lesson_id}{accent_lesson}" }
        }
    }
}

#[component]
fn RichTextSimple(text: String) -> Element {
    let t = tex_plain(&text);
    rsx! { div { class: "rich", "{t}" } }
}

fn workbench(id: &str, _accent: &str) -> Element {
    match id {
        "trig" => rsx! { TrigWorkbench {} },
        "complex" => rsx! { ComplexWorkbench {} },
        "quaternion" => rsx! { QuaternionWorkbench {} },
        "geometry" => rsx! { GeometryWorkbench {} },
        "graphs" => rsx! { GraphsWorkbench {} },
        "numbertheory" => rsx! { NumberTheoryWorkbench {} },
        "linearalgebra" => rsx! { LinearAlgebraWorkbench {} },
        _ => rsx! { div { class: "empty-panel", "Workbench not available" } },
    }
}

#[component]
fn TrigWorkbench() -> Element {
    let mut deg = use_signal(|| 40.0f64);
    let mut amp = use_signal(|| 1.0f64);
    let mut freq = use_signal(|| 1.0f64);
    let th = deg().to_radians();
    let a = amp();
    let b = freq();
    let cx = 140.0;
    let cy = 140.0;
    let r = 88.0;
    let px = cx + r * th.cos();
    let py = cy - r * th.sin();
    let mut svg = String::new();
    svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.6\"/><line x1=\"{}\" y1=\"{cy}\" x2=\"{}\" y2=\"{cy}\" stroke=\"var(--line-strong)\"/><line x1=\"{cx}\" y1=\"{}\" x2=\"{cx}\" y2=\"{}\" stroke=\"var(--line-strong)\"/>", cx - r - 12.0, cx + r + 12.0, cy - r - 12.0, cy + r + 12.0));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{px:.1}\" y2=\"{py:.1}\" stroke=\"var(--accent)\" stroke-width=\"3\"/>"));
    svg.push_str(&format!("<line x1=\"{px:.1}\" y1=\"{cy}\" x2=\"{px:.1}\" y2=\"{py:.1}\" stroke=\"var(--emerald)\" stroke-width=\"2\"/><line x1=\"{cx}\" y1=\"{cy}\" x2=\"{cx}\" y2=\"{py:.1}\" stroke=\"var(--coral)\" stroke-width=\"2\"/>"));
    svg.push_str(&format!(
        "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"5\" fill=\"var(--accent)\"/>"
    ));
    // wave plot
    let x0 = 270.0;
    let mid = 140.0;
    svg.push_str(&format!(
        "<line x1=\"{x0}\" y1=\"{mid}\" x2=\"520\" y2=\"{mid}\" stroke=\"var(--line-strong)\"/>"
    ));
    let mut d = String::new();
    for i in 0..=180 {
        let x = (i as f64 / 180.0) * std::f64::consts::TAU * 1.5;
        let sx = x0 + (i as f64 / 180.0) * 240.0;
        let sy = mid - 78.0 * a * (b * x).sin();
        if i == 0 {
            d.push_str(&format!("M {sx:.1} {sy:.1}"));
        } else {
            d.push_str(&format!(" L {sx:.1} {sy:.1}"));
        }
    }
    svg.push_str(&format!(
        "<path d=\"{d}\" fill=\"none\" stroke=\"var(--accent)\" stroke-width=\"2.4\"/>"
    ));
    let sin_v = a * th.sin();
    let cos_v = a * th.cos();
    let deg_txt = format!("{:.0}°", deg());
    let amp_txt = format!("{a:.2}");
    let freq_txt = format!("{b:.1}");
    let sin_txt = format!("sin θ = {sin_v:.3}");
    let cos_txt = format!("cos θ = {cos_v:.3}");
    let tan_txt = format!("tan θ = {:.3}", th.tan());
    let period_txt = format!("period = {:.2}", std::f64::consts::TAU / b);
    let svg_doc = wb_svg(280, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "UNIT CIRCLE · WAVE" } h3 { "Spin the circle, bend the wave" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls",
                label { "θ " input { r#type: "range", min: "0", max: "360", step: "1", value: "{deg}", oninput: move |e| deg.set(e.value().parse().unwrap_or(0.0)) } span { "{deg_txt}" } }
                label { "amplitude A " input { r#type: "range", min: "0.2", max: "1.8", step: "0.05", value: "{amp}", oninput: move |e| amp.set(e.value().parse().unwrap_or(1.0)) } span { "{amp_txt}" } }
                label { "frequency B " input { r#type: "range", min: "0.5", max: "3", step: "0.1", value: "{freq}", oninput: move |e| freq.set(e.value().parse().unwrap_or(1.0)) } span { "{freq_txt}" } }
            }
            div { class: "anim-readouts",
                span { "{sin_txt}" } span { "{cos_txt}" } span { "{tan_txt}" } span { "{period_txt}" }
            }
        }
    }
}

#[component]
fn ComplexWorkbench() -> Element {
    let mut zr_s = use_signal(|| 2.0f64);
    let mut zi_s = use_signal(|| 1.0f64);
    let mut wr_s = use_signal(|| 0.5f64);
    let mut wi_s = use_signal(|| 1.5f64);
    let (zr, zi, wr, wi) = (zr_s(), zi_s(), wr_s(), wi_s());
    let pr = zr * wr - zi * wi;
    let pi = zr * wi + zi * wr;
    let qr = (zr * wr + zi * wi) / (wr * wr + wi * wi).max(1e-9);
    let qi = (zi * wr - zr * wi) / (wr * wr + wi * wi).max(1e-9);
    let cx = 180.0;
    let cy = 150.0;
    let scale = 32.0;
    let mod_z_txt = format!("|z| = {:.3}", (zr * zr + zi * zi).sqrt());
    let arg_z_txt = format!("arg z = {:.1}°", zi.atan2(zr).to_degrees());
    let mod_w_txt = format!("|w| = {:.3}", (wr * wr + wi * wi).sqrt());
    let mut svg = String::new();
    svg.push_str(&format!("<line x1=\"20\" y1=\"{cy}\" x2=\"540\" y2=\"{cy}\" stroke=\"var(--line-strong)\"/><line x1=\"{cx}\" y1=\"20\" x2=\"{cx}\" y2=\"280\" stroke=\"var(--line-strong)\"/>"));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"3\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"var(--accent)\"/>", cx + zr * scale, cy - zi * scale, cx + zr * scale, cy - zi * scale));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--coral)\" stroke-width=\"2.6\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.2\" fill=\"var(--coral)\"/>", cx + wr * scale, cy - wi * scale, cx + wr * scale, cy - wi * scale));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--violet)\" stroke-width=\"2.2\" stroke-dasharray=\"5 4\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.2\" fill=\"var(--violet)\"/>", cx + pr * scale, cy - pi * scale, cx + pr * scale, cy - pi * scale));
    svg.push_str(&format!("<text x=\"340\" y=\"70\" font-size=\"12\" fill=\"var(--ink-2)\">z = {zr:.2} + {zi:.2}i</text><text x=\"340\" y=\"90\" font-size=\"12\" fill=\"var(--coral)\">w = {wr:.2} + {wi:.2}i</text><text x=\"340\" y=\"110\" font-size=\"12\" fill=\"var(--violet)\">z·w = {pr:.2} + {pi:.2}i</text><text x=\"340\" y=\"130\" font-size=\"12\" fill=\"var(--muted)\">z/w = {qr:.2} + {qi:.2}i</text>"));
    let svg_doc = wb_svg(300, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "ARGAND PLANE" } h3 { "Multiply, divide, rotate" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls grid2",
                label { "Re z " input { r#type: "range", min: "-4", max: "4", step: "0.1", value: "{zr}", oninput: move |e| zr_s.set(e.value().parse().unwrap_or(0.0)) } span { "{zr:.2}" } }
                label { "Im z " input { r#type: "range", min: "-4", max: "4", step: "0.1", value: "{zi}", oninput: move |e| zi_s.set(e.value().parse().unwrap_or(0.0)) } span { "{zi:.2}" } }
                label { "Re w " input { r#type: "range", min: "-4", max: "4", step: "0.1", value: "{wr}", oninput: move |e| wr_s.set(e.value().parse().unwrap_or(0.0)) } span { "{wr:.2}" } }
                label { "Im w " input { r#type: "range", min: "-4", max: "4", step: "0.1", value: "{wi}", oninput: move |e| wi_s.set(e.value().parse().unwrap_or(0.0)) } span { "{wi:.2}" } }
            }
            div { class: "anim-readouts", span { "{mod_z_txt}" } span { "{arg_z_txt}" } span { "{mod_w_txt}" } }
        }
    }
}

#[component]
fn QuaternionWorkbench() -> Element {
    let mut ax_s = use_signal(|| 0.0f64);
    let mut ay_s = use_signal(|| 1.0f64);
    let mut az_s = use_signal(|| 0.0f64);
    let mut deg_s = use_signal(|| 90.0f64);
    let (ax, ay, az, deg) = (ax_s(), ay_s(), az_s(), deg_s());
    let n = (ax * ax + ay * ay + az * az).sqrt().max(1e-9);
    let th = deg.to_radians();
    let w = (th / 2.0).cos();
    let s = (th / 2.0).sin();
    let (qx, qy, qz) = (s * ax / n, s * ay / n, s * az / n);
    let cx = 160.0;
    let cy = 150.0;
    let mut svg = String::new();
    svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"92\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-dasharray=\"4 5\"/><line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--amber)\" stroke-width=\"2.6\"/>", cx + 72.0 * ax / n, cy - 72.0 * ay / n));
    // rotate vector (1,0,0) around axis by angle using Rodrigues
    let v = [1.0, 0.0, 0.0];
    let dot = v[0] * ax / n + v[1] * ay / n + v[2] * az / n;
    let cross = [
        ay / n * v[2] - az / n * v[1],
        az / n * v[0] - ax / n * v[2],
        ax / n * v[1] - ay / n * v[0],
    ];
    let cosv = th.cos();
    let sinv = th.sin();
    let rv = [
        v[0] * cosv + cross[0] * sinv + ax / n * dot * (1.0 - cosv),
        v[1] * cosv + cross[1] * sinv + ay / n * dot * (1.0 - cosv),
        v[2] * cosv + cross[2] * sinv + az / n * dot * (1.0 - cosv),
    ];
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\" stroke-dasharray=\"3 3\"/><line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"3\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"var(--accent)\"/>", cx + 72.0 * rv[0], cy - 72.0 * rv[1], cx + 80.0 * rv[0], cy - 80.0 * rv[1], cx + 80.0 * rv[0], cy - 80.0 * rv[1]));
    svg.push_str(&format!("<text x=\"300\" y=\"80\" font-size=\"12\" fill=\"var(--ink-2)\">q = {w:.3} + {qx:.3}i + {qy:.3}j + {qz:.3}k</text><text x=\"300\" y=\"102\" font-size=\"12\" fill=\"var(--muted)\">|q| = {:.3}</text><text x=\"300\" y=\"124\" font-size=\"12\" fill=\"var(--muted)\">axis = ({:.2}, {:.2}, {:.2}) · angle {deg:.0}°</text><text x=\"300\" y=\"146\" font-size=\"12\" fill=\"var(--accent)\">v = (1,0,0) → ({:.2}, {:.2}, {:.2})</text>", (w*w+qx*qx+qy*qy+qz*qz).sqrt(), ax/n, ay/n, az/n, rv[0], rv[1], rv[2]));
    let svg_doc = wb_svg(300, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "QUATERNIONS · 3D ROTATION" } h3 { "q = cos(θ/2) + sin(θ/2)u rotates v" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls grid2",
                label { "axis x " input { r#type: "range", min: "-1", max: "1", step: "0.1", value: "{ax}", oninput: move |e| ax_s.set(e.value().parse().unwrap_or(0.0)) } span { "{ax:.1}" } }
                label { "axis y " input { r#type: "range", min: "-1", max: "1", step: "0.1", value: "{ay}", oninput: move |e| ay_s.set(e.value().parse().unwrap_or(1.0)) } span { "{ay:.1}" } }
                label { "axis z " input { r#type: "range", min: "-1", max: "1", step: "0.1", value: "{az}", oninput: move |e| az_s.set(e.value().parse().unwrap_or(0.0)) } span { "{az:.1}" } }
                label { "angle θ " input { r#type: "range", min: "0", max: "360", step: "5", value: "{deg}", oninput: move |e| deg_s.set(e.value().parse().unwrap_or(90.0)) } span { "{deg:.0}°" } }
            }
        }
    }
}

#[component]
fn GeometryWorkbench() -> Element {
    let mut ax_s = use_signal(|| 90.0f64);
    let mut ay_s = use_signal(|| 230.0f64);
    let mut bx_s = use_signal(|| 400.0f64);
    let mut by_s = use_signal(|| 210.0f64);
    let mut cx_s = use_signal(|| 250.0f64);
    let mut cy_s = use_signal(|| 60.0f64);
    let (ax, ay, bx, by, cx, cy) = (ax_s(), ay_s(), bx_s(), by_s(), cx_s(), cy_s());
    let gx = (ax + bx + cx) / 3.0;
    let gy = (ay + by + cy) / 3.0;
    let area = ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)).abs() / 2.0;
    let side = |x1: f64, y1: f64, x2: f64, y2: f64| ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
    let ab = side(ax, ay, bx, by);
    let bc = side(bx, by, cx, cy);
    let ca = side(cx, cy, ax, ay);
    // circumcenter
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    let (ux, uy) = if d.abs() < 1e-6 {
        (gx, gy)
    } else {
        let a2 = ax * ax + ay * ay;
        let b2 = bx * bx + by * by;
        let c2 = cx * cx + cy * cy;
        (
            ((a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by)) / d),
            ((a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax)) / d),
        )
    };
    let mut svg = String::new();
    svg.push_str(&format!(r#"<polygon points="{ax:.1},{ay:.1} {bx:.1},{by:.1} {cx:.1},{cy:.1}" fill="color-mix(in srgb, var(--accent) 10%, transparent)" stroke="var(--accent)" stroke-width="2.4"/>"#));
    svg.push_str(&format!(r#"<circle cx="{ux:.1}" cy="{uy:.1}" r="{:.1}" fill="none" stroke="var(--violet)" stroke-width="1.4" stroke-dasharray="4 4"/><circle cx="{ux:.1}" cy="{uy:.1}" r="4" fill="var(--violet)"/><circle cx="{gx:.1}" cy="{gy:.1}" r="4.5" fill="var(--coral)"/>"#, side(ux, uy, ax, ay)));
    for (x, y, name, col) in [
        (ax, ay, "A", "var(--ink)"),
        (bx, by, "B", "var(--ink)"),
        (cx, cy, "C", "var(--ink)"),
    ] {
        svg.push_str(&format!(r#"<circle cx="{x:.1}" cy="{y:.1}" r="5" fill="{col}"/><text x="{:.1}" y="{:.1}" font-size="11" fill="var(--ink-2)">{name}</text>"#, x + 8.0, y - 8.0));
    }
    let perim = ab + bc + ca;
    svg.push_str(&format!(r#"<text x="360" y="40" font-size="12" fill="var(--ink-2)">area = {area:.1} · perimeter = {perim:.1}</text><text x="360" y="60" font-size="12" fill="var(--coral)">centroid G ({gx:.0}, {gy:.0})</text><text x="360" y="80" font-size="12" fill="var(--violet)">circumcentre O ({ux:.0}, {uy:.0})</text><text x="360" y="100" font-size="11" fill="var(--muted)">sides {ab:.1} · {bc:.1} · {ca:.1}</text>"#));
    let svg_doc = wb_svg(300, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "TRIANGLE CENTRES" } h3 { "Drag vertices — centres & ratios follow" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls grid3",
                label { "A.x " input { r#type: "range", min: "0", max: "520", step: "5", value: "{ax}", oninput: move |e| ax_s.set(e.value().parse().unwrap_or(90.0)) } }
                label { "A.y " input { r#type: "range", min: "0", max: "280", step: "5", value: "{ay}", oninput: move |e| ay_s.set(e.value().parse().unwrap_or(230.0)) } }
                label { "B.x " input { r#type: "range", min: "0", max: "520", step: "5", value: "{bx}", oninput: move |e| bx_s.set(e.value().parse().unwrap_or(400.0)) } }
                label { "B.y " input { r#type: "range", min: "0", max: "280", step: "5", value: "{by}", oninput: move |e| by_s.set(e.value().parse().unwrap_or(210.0)) } }
                label { "C.x " input { r#type: "range", min: "0", max: "520", step: "5", value: "{cx}", oninput: move |e| cx_s.set(e.value().parse().unwrap_or(250.0)) } }
                label { "C.y " input { r#type: "range", min: "0", max: "280", step: "5", value: "{cy}", oninput: move |e| cy_s.set(e.value().parse().unwrap_or(60.0)) } }
            }
        }
    }
}

#[component]
#[allow(clippy::type_complexity)]
fn GraphsWorkbench() -> Element {
    let mut preset = use_signal(|| 0usize);
    let presets = ["Cycle C₄", "Complete K₄", "Cube", "Wheel W₅"];
    let p = preset();
    let (v_count, e_count, f_count, pts, edges): (
        i32,
        i32,
        i32,
        Vec<(f64, f64)>,
        Vec<(usize, usize)>,
    ) = match p {
        1 => (
            4,
            6,
            4,
            vec![(150.0, 60.0), (360.0, 70.0), (330.0, 220.0), (140.0, 210.0)],
            vec![(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)],
        ),
        2 => (
            8,
            12,
            6,
            vec![
                (120.0, 55.0),
                (250.0, 55.0),
                (320.0, 100.0),
                (190.0, 105.0),
                (170.0, 180.0),
                (300.0, 180.0),
                (370.0, 225.0),
                (240.0, 230.0),
            ],
            vec![
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
            ],
        ),
        3 => (
            5,
            8,
            5,
            vec![
                (180.0, 120.0),
                (60.0, 75.0),
                (300.0, 75.0),
                (270.0, 225.0),
                (90.0, 225.0),
            ],
            vec![
                (0, 1),
                (0, 2),
                (0, 3),
                (0, 4),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 1),
            ],
        ),
        _ => (
            4,
            4,
            2,
            vec![(150.0, 80.0), (340.0, 80.0), (340.0, 230.0), (150.0, 230.0)],
            vec![(0, 1), (1, 2), (2, 3), (3, 0)],
        ),
    };
    let mut svg = String::new();
    for &(a, b) in &edges {
        let (x1, y1) = pts[a];
        let (x2, y2) = pts[b];
        svg.push_str(&format!("<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"var(--accent)\" stroke-width=\"2.2\"/>"));
    }
    for (i, (x, y)) in pts.iter().enumerate() {
        svg.push_str(&format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"11\" fill=\"var(--panel)\" stroke=\"var(--accent)\" stroke-width=\"2\"/><text x=\"{x}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10\" fill=\"var(--ink)\">{i}</text>", y + 3.5));
    }
    svg.push_str(&format!(r#"<text x="430" y="120" text-anchor="middle" font-size="20" fill="var(--ink)" font-family="ui-monospace, monospace">V − E + F = 2</text><text x="430" y="146" text-anchor="middle" font-size="13" fill="var(--ink-2)">{v_count} − {e_count} + {f_count} = 2</text>"#));
    let svg_doc = wb_svg(300, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "PLANAR GRAPHS · EULER" } h3 { "V − E + F = 2" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "anim-controls-row",
                for (i, name) in presets.iter().enumerate() {
                    button { class: if p == i { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" }, onclick: move |_| preset.set(i), "{name}" }
                }
            }
        }
    }
}

fn totient(n: i32) -> i32 {
    let mut x = n;
    let mut res = n;
    let mut p = 2;
    while p * p <= x {
        if x % p == 0 {
            while x % p == 0 {
                x /= p;
            }
            res -= res / p;
        }
        p += 1;
    }
    if x > 1 {
        res -= res / x;
    }
    res
}

#[component]
fn NumberTheoryWorkbench() -> Element {
    let mut m = use_signal(|| 7i32);
    let mut a = use_signal(|| 3i32);
    let mv = m().clamp(3, 14);
    let av = a().rem_euclid(mv).max(1);
    let (cx, cy, rad) = (170.0, 145.0, 88.0);
    let mut orbit = Vec::new();
    let mut cur = 1i32;
    for _ in 0..=mv {
        if orbit.contains(&cur) {
            break;
        }
        orbit.push(cur);
        cur = (cur * av).rem_euclid(mv);
    }
    let mut svg = String::new();
    svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{rad}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"1.6\"/>"));
    for i in 0..mv {
        let ang = (i as f64 / mv as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let x = cx + rad * ang.cos();
        let y = cy + rad * ang.sin();
        svg.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"11\" fill=\"var(--panel)\" stroke=\"var(--line-strong)\"/><text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"10\" fill=\"var(--ink)\">{i}</text>", y + 3.5));
    }
    for w in orbit.windows(2) {
        let n1 = w[0] as f64 / mv as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        let n2 = w[1] as f64 / mv as f64 * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--accent)\" stroke-width=\"2.2\"/>", cx + rad*n1.cos(), cy + rad*n1.sin(), cx + rad*n2.cos(), cy + rad*n2.sin()));
    }
    let orb_txt = format!("{orbit:?}");
    svg.push_str(&format!("<text x=\"{cx}\" y=\"{cy}\" text-anchor=\"middle\" font-size=\"14\" font-weight=\"700\" fill=\"var(--ink)\">×{av} mod {mv}</text><text x=\"350\" y=\"95\" font-size=\"12\" fill=\"var(--ink-2)\">orbit: {orb_txt}</text><text x=\"350\" y=\"118\" font-size=\"12\" fill=\"var(--muted)\">cycle length = {}</text><text x=\"350\" y=\"141\" font-size=\"12\" fill=\"var(--muted)\">φ({mv}) = {}</text>", orbit.len(), totient(mv)));
    let svg_doc = wb_svg(300, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "MODULAR CLOCK" } h3 { "Follow the powers of a modulo m" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls",
                label { "modulus m " input { r#type: "range", min: "3", max: "14", step: "1", value: "{mv}", oninput: move |e| m.set(e.value().parse().unwrap_or(7)) } span { "{mv}" } }
                label { "multiplier a " input { r#type: "range", min: "1", max: "14", step: "1", value: "{av}", oninput: move |e| a.set(e.value().parse().unwrap_or(3)) } span { "{av}" } }
            }
        }
    }
}

#[component]
fn LinearAlgebraWorkbench() -> Element {
    let mut a_s = use_signal(|| 1.5f64);
    let mut b_s = use_signal(|| 1.0f64);
    let mut c_s = use_signal(|| 1.0f64);
    let mut d_s = use_signal(|| 1.5f64);
    let (a, b, c, d) = (a_s(), b_s(), c_s(), d_s());
    let det = a * d - b * c;
    let tr = a + d;
    let disc = tr * tr - 4.0 * det;
    let eig = if disc >= 0.0 {
        format!(
            "real: {:.2}, {:.2}",
            (tr + disc.sqrt()) / 2.0,
            (tr - disc.sqrt()) / 2.0
        )
    } else {
        format!("complex: {:.2} ± {:.2}i", tr / 2.0, (-disc).sqrt() / 2.0)
    };
    let cx = 270.0;
    let cy = 160.0;
    let sc = 34.0;
    let mut svg = String::new();
    // transformed grid lines
    for i in -4..=4 {
        let t = i as f64;
        let p1 = (cx + (a * t + b * -4.0) * sc, cy - (c * t + d * -4.0) * sc);
        let p2 = (cx + (a * t + b * 4.0) * sc, cy - (c * t + d * 4.0) * sc);
        svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", p1.0, p1.1, p2.0, p2.1));
        let q1 = (cx + (a * -4.0 + b * t) * sc, cy - (c * -4.0 + d * t) * sc);
        let q2 = (cx + (a * 4.0 + b * t) * sc, cy - (c * 4.0 + d * t) * sc);
        svg.push_str(&format!("<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-width=\"1\"/>", q1.0, q1.1, q2.0, q2.1));
    }
    svg.push_str(&format!("<line x1=\"20\" y1=\"{cy}\" x2=\"540\" y2=\"{cy}\" stroke=\"var(--line-strong)\"/><line x1=\"{cx}\" y1=\"20\" x2=\"{cx}\" y2=\"300\" stroke=\"var(--line-strong)\"/>"));
    let pts = [
        (cx, cy),
        (cx + a * sc, cy - c * sc),
        (cx + (a + b) * sc, cy - (c + d) * sc),
        (cx + b * sc, cy - d * sc),
    ];
    let pstr = pts
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    svg.push_str(&format!(r#"<polygon points="{pstr}" fill="color-mix(in srgb, var(--accent) 22%, transparent)" stroke="var(--accent)" stroke-width="2.2"/>"#));
    svg.push_str(&format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--coral)\" stroke-width=\"3\"/><line x1=\"{cx}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--emerald)\" stroke-width=\"3\"/>", cx + a*sc, cy - c*sc, cx + b*sc, cy - d*sc));
    svg.push_str(&format!("<text x=\"410\" y=\"60\" font-size=\"12\" fill=\"var(--ink-2)\">A = [[{a:.1}, {b:.1}], [{c:.1}, {d:.1}]]</text><text x=\"410\" y=\"82\" font-size=\"12\" fill=\"var(--ink-2)\">det = {det:.2} · trace = {tr:.2}</text><text x=\"410\" y=\"104\" font-size=\"12\" fill=\"var(--violet)\">eigenvalues: {eig}</text><text x=\"410\" y=\"126\" font-size=\"11\" fill=\"var(--muted)\">area scale |det| = {:.2}</text>", det.abs()));
    let svg_doc = wb_svg(320, &svg);
    rsx! {
        div { class: "workbench",
            div { class: "wb-head", div { div { class: "eyebrow", "LINEAR MAP · 2×2" } h3 { "Drag entries — grid, area, eigenvalues update" } } }
            div { class: "anim-host", dangerous_inner_html: "{svg_doc}" }
            div { class: "wb-controls grid2",
                label { "a " input { r#type: "range", min: "-2", max: "2", step: "0.1", value: "{a}", oninput: move |e| a_s.set(e.value().parse().unwrap_or(1.5)) } span { "{a:.1}" } }
                label { "b " input { r#type: "range", min: "-2", max: "2", step: "0.1", value: "{b}", oninput: move |e| b_s.set(e.value().parse().unwrap_or(1.0)) } span { "{b:.1}" } }
                label { "c " input { r#type: "range", min: "-2", max: "2", step: "0.1", value: "{c}", oninput: move |e| c_s.set(e.value().parse().unwrap_or(1.0)) } span { "{c:.1}" } }
                label { "d " input { r#type: "range", min: "-2", max: "2", step: "0.1", value: "{d}", oninput: move |e| d_s.set(e.value().parse().unwrap_or(1.5)) } span { "{d:.1}" } }
            }
            div { class: "anim-controls-row",
                button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(1.5); b_s.set(1.0); c_s.set(1.0); d_s.set(1.5); }, "Symmetric stretch" }
                button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(0.0); b_s.set(-1.0); c_s.set(1.0); d_s.set(0.0); }, "Rotate 90°" }
                button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(1.0); b_s.set(1.0); c_s.set(0.0); d_s.set(1.0); }, "Shear" }
                button { class: "btn btn-ghost btn-sm", onclick: move |_| { a_s.set(0.0); b_s.set(1.0); c_s.set(1.0); d_s.set(0.0); }, "Reflect y=x" }
            }
        }
    }
}

#[component]
fn LabDrill(
    lab_id: String,
    category_title: String,
    tasks: Vec<LabTask>,
    accent: String,
) -> Element {
    let ctx = use_context::<AppCtx>();
    let total = tasks.len();
    let mut idx = use_signal(|| 0usize);
    let mut raw = use_signal(String::new);
    let mut attempts = use_signal(|| 0u32);
    let mut phase = use_signal(|| 0u8); // 0 answering, 1 hint, 2 success
    let mut feedback = use_signal(|| Option::<(bool, String, String, String)>::None); // correct, title, body, solution
    let mut revealed = use_signal(|| false);
    let mut last_xp = use_signal(|| 0u32);
    let mut failed = use_signal(Vec::<usize>::new);
    let mut solved_count = use_signal(|| 0usize);
    let mut hint_open = use_signal(|| false);
    let key_guard = {
        let tasks_key = std::rc::Rc::new(tasks.clone());
        use_hook(move || {
            std::rc::Rc::new(crate::api::listen_keydown(
                move |ev: web_sys::KeyboardEvent| {
                    if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                        return;
                    }
                    if !ev.key().eq_ignore_ascii_case("h") {
                        return;
                    }
                    if phase() == 2 {
                        return;
                    }
                    let Some(t) = tasks_key.get(idx() % tasks_key.len().max(1)) else {
                        return;
                    };
                    if t.hint.is_empty() {
                        return;
                    }
                    ev.prevent_default();
                    hint_open.set(!hint_open());
                },
            ))
        })
    };
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });
    if total == 0 {
        return rsx! { div { class: "empty-panel", "No drills in this category." } };
    }
    let i = idx() % total;
    let task = tasks[i].clone();
    let is_choice = task.qtype == "choice";
    let ph = phase();
    let fail_list = failed();
    let fb = feedback();
    let prompt = tex_plain(&task.prompt);
    let field_label = task
        .fields
        .first()
        .cloned()
        .unwrap_or_else(|| "answer".into());

    let task_explain_cont = task.explain.clone();
    let task_solution_cont = task.solution.clone();
    let submit = {
        let task = task.clone();
        let lab_id_submit = lab_id.clone();
        let cat_submit = category_title.clone();
        move |raw_choice: Option<String>| {
            if phase() == 2 {
                return;
            }
            let fallback_raw = raw();
            let mut answer_raw = raw_choice.unwrap_or(fallback_raw);
            // Empty fields assume value 0 when submitted explicitly.
            if answer_raw.trim().is_empty() {
                let n = task.answer.len().max(1);
                answer_raw = vec!["0"; n].join(" ");
            }
            let check = check_lab_task(&task, &answer_raw);
            if check.correct {
                let att = attempts();
                let first = att == 0;
                let xp = if first { 10 } else { 5 };
                last_xp.set(xp);
                phase.set(2);
                revealed.set(false);
                feedback.set(Some((
                    true,
                    if first {
                        "Correct".into()
                    } else {
                        "Solved with the hint".into()
                    },
                    task.explain.clone(),
                    task.solution.clone(),
                )));
                solved_count.set(solved_count() + 1);
                let day = ctx.day.read().clone();
                let mode = format!("lab:{lab_id_submit}");
                let sub = if task.id.is_empty() {
                    cat_submit.clone()
                } else {
                    task.id.clone()
                };
                ctx.commit(|s| s.record_answer(&mode, true, xp, &day));
                let _ = sub;
            } else {
                let att = attempts() + 1;
                attempts.set(att);
                if att >= 2 {
                    revealed.set(true);
                }
                phase.set(1);
                let title = if att >= 2 {
                    "Worked answer".to_string()
                } else {
                    "Not quite".to_string()
                };
                let body = if att >= 2 {
                    format!("Correct answer: {}", check.expected_display)
                } else if !task.hint.is_empty() {
                    task.hint.clone()
                } else {
                    "Re-read the prompt and check one step before trying again.".into()
                };
                feedback.set(Some((
                    false,
                    title,
                    body,
                    if att >= 2 {
                        task.solution.clone()
                    } else {
                        String::new()
                    },
                )));
                let day = ctx.day.read().clone();
                let mode = format!("lab:{lab_id_submit}");
                ctx.commit(|s| s.record_answer(&mode, false, 0, &day));
            }
        }
    };
    let submit = std::rc::Rc::new(std::cell::RefCell::new(submit));
    let reset_next = move || {
        idx.set(idx() + 1);
        raw.set(String::new());
        attempts.set(0);
        phase.set(0);
        feedback.set(None);
        revealed.set(false);
        failed.set(Vec::new());
        last_xp.set(0);
        hint_open.set(false);
    };
    let mut reset_next = reset_next;
    let submit_choice = submit.clone();

    rsx! {
        div { class: "drill-card", style: "--drill-accent:{accent};",
            div { class: "drill-top",
                span { class: "eyebrow", "{category_title.to_uppercase()} · {i + 1} / {total}" }
                span { class: "drill-score", "✓ {solved_count()} solved in session" }
            }
            div { class: "drill-prompt", "{prompt}" }
            if is_choice {
                div { class: "choices",
                    for (oi, opt) in task.options.iter().enumerate() {
                        {
                            let failed_o = fail_list.contains(&oi);
                            let correct_o = task.correct.unwrap_or(0) == oi;
                            let cls = if ph == 2 && correct_o { "choice is-correct" }
                                else if failed_o { "choice is-wrong" }
                                else if ph == 2 { "choice is-muted" }
                                else { "choice" };
                            let disabled = ph == 2 || failed_o || revealed();
                            let letter = char::from(b'A' + oi as u8).to_string();
                            let s = submit_choice.clone();
                            rsx! {
                                button {
                                    class: "{cls}", disabled,
                                    onclick: move |_| {
                                        if failed_o { return; }
                                        failed.write().push(oi);
                                        (s.borrow_mut())(Some(letter.clone()));
                                    },
                                    span { class: "choice-key", "{char::from(b'A' + oi as u8)}" }
                                    span { class: "choice-text", "{tex_plain(opt)}" }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "answer-row",
                    input {
                        class: "answer-input",
                        r#type: "text",
                        placeholder: if task.fields.len() > 1 { "values (space/comma separated)" } else { field_label.as_str() },
                        disabled: ph == 2 || revealed(),
                        value: "{raw}",
                        oninput: move |e| raw.set(e.value()),
                        onkeydown: { let s = submit.clone(); move |e: KeyboardEvent| { if e.key() == Key::Enter { e.prevent_default(); (s.borrow_mut())(None); } } },
                    }
                    if ph != 2 && !revealed() {
                        button { class: "btn btn-primary check-btn", onclick: { let s = submit.clone(); move |_| (s.borrow_mut())(None) }, "Check" }
                    }
                }
                if task.fields.len() > 1 {
                    div { class: "muted small", "Fields: {task.fields.join(\" · \")} — separate with spaces or commas." }
                }
            }
            if ph != 2 {
                div { class: "quiet-row",
                    if !task.hint.is_empty() && !revealed() {
                        button {
                            class: "hint-link",
                            onclick: move |_| hint_open.set(!hint_open()),
                            if hint_open() { "Hide hint" } else { "Need a hint? · H" }
                        }
                    } else { span {} }
                    span { class: "quiet-tip", if revealed() { "Enter/Continue to finish" } else if is_choice { "A–D choose" } else if task.hint.is_empty() { "Enter to check" } else { "Enter to check · H hint" } }
                }
                if hint_open() && !revealed() && !task.hint.is_empty() {
                    div { class: "hint-list",
                        div { class: "hint-line", "{tex_plain(&task.hint)}" }
                    }
                }
            }
            if let Some((ok, title, body, solution)) = fb {
                if ph == 1 {
                    div { class: if revealed() { "feedback is-hint is-solution" } else { "feedback is-hint" },
                        div { class: "feedback-head", strong { "{title}" } span { class: "attempt-tag", "Attempt {attempts()}" } }
                        if revealed() {
                            p { class: "feedback-reason", "{tex_plain(&body)}" }
                            div { class: "solution-box", RichTextSimple { text: solution.clone() } }
                            div { class: "reveal-actions",
                                button { class: "btn btn-primary", onclick: {
                                    let lab_id_cont = lab_id.clone();
                                    move |_| {
                                        let day = ctx.day.read().clone();
                                        let mode = format!("lab:{lab_id_cont}");
                                        ctx.commit(|s| s.record_answer(&mode, true, 5, &day));
                                        last_xp.set(5);
                                        phase.set(2);
                                        revealed.set(false);
                                        feedback.set(Some((true, "Solution reviewed".into(), task_explain_cont.clone(), task_solution_cont.clone())));
                                        solved_count.set(solved_count() + 1);
                                    }
                                }, "Continue →" }
                            }
                        } else {
                            p { class: "feedback-reason", "{tex_plain(&body)}" }
                        }
                    }
                } else if ph == 2 && ok {
                    div { class: "feedback is-ok",
                        div { class: "feedback-head", strong { "{title}" } span { class: "xp-tag", "+{last_xp()} XP" } }
                        div { class: "feedback-body", RichTextSimple { text: body.clone() } }
                        div { class: "next-row",
                            button { class: "btn btn-primary next-btn", onclick: move |_| reset_next(), if i + 1 >= total { "Practice again →" } else { "Next drill →" } }
                        }
                    }
                }
            }
        }
    }
}
