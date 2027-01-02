//! Trig Lab — unit circle with a draggable angle point + wave plotter.

use super::{fmt, pointer_client, svg_shell, view_point};
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::labs::LabTask;
use std::fmt::Write as _;

const W: f64 = 760.0;
const H: f64 = 470.0;

fn visual_for_task(id: &str) -> Option<(&'static str, f64, f64, f64)> {
    match id {
        "trig-equation-1" | "trig-equation-5" | "trig-equation-6" => Some(("sin", 1.0, 1.0, 0.0)),
        "trig-equation-3" => Some(("cos", 1.0, 1.0, 0.0)),
        "trig-equation-8" => Some(("cos", 1.0, 2.0, 0.0)),
        "trig-application-2" => Some(("sin", 2.0, 2.0, 0.0)),
        "trig-application-3" => Some(("sin", 2.0, 3.0, 0.0)),
        _ => None,
    }
}

#[component]
pub fn TrigWorkbench(active_task: Signal<Option<LabTask>>) -> Element {
    let mut deg = use_signal(|| 50.0f64);
    let mut amp = use_signal(|| 1.0f64);
    let mut freq = use_signal(|| 1.0f64);
    let mut phase = use_signal(|| 0.0f64);
    let mut family = use_signal(|| "sin".to_string());
    let mut orbiting = use_signal(|| false);
    let mut dragging = use_signal(|| false);
    let mut alive = use_signal(|| true);
    use_drop(move || alive.set(false));

    let mut family_eff = family;
    let mut amp_eff = amp;
    let mut freq_eff = freq;
    let mut phase_eff = phase;
    use_effect(move || {
        let id_opt = active_task.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some((fam, a, b, p)) = visual_for_task(&id) {
                family_eff.set(fam.to_string());
                amp_eff.set(a);
                freq_eff.set(b);
                phase_eff.set(p);
            }
        }
    });

    let th = deg();
    let a = amp();
    let b = freq();
    let phi = phase();
    let fam = family();
    let rad = th.to_radians();
    let c = rad.cos();
    let s = rad.sin();
    let cx = 176.0;
    let cy = 232.0;
    let r = 112.0;
    let ux = cx + c * r;
    let uy = cy - s * r;
    let y_cur = a * if fam == "sin" {
        (b * (th - phi).to_radians()).sin()
    } else {
        (b * (th - phi).to_radians()).cos()
    };
    let px0 = 392.0;
    let pw = 328.0;
    let mid_y = 232.0;
    let unit_y = 54.0;
    let x_of = |d: f64| px0 + (d / 360.0) * pw;
    let y_of = |v: f64| mid_y - v * unit_y;

    let mut g = String::new();
    // ---- unit circle panel ----
    g.push_str(
        "<rect x=\"24\" y=\"28\" width=\"300\" height=\"408\" rx=\"20\" class=\"lab-svg-panel\"/>",
    );
    g.push_str("<text x=\"46\" y=\"58\" class=\"lab-svg-title\">Unit circle</text>");
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{cy}\" x2=\"{:.1}\" y2=\"{cy}\" class=\"lab-svg-axis\"/><line x1=\"{cx}\" y1=\"{:.1}\" x2=\"{cx}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/>",
        cx - r - 26.0,
        cx + r + 28.0,
        cy - r - 24.0,
        cy + r + 26.0
    );
    let _ = write!(
        g,
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"2\"/>"
    );
    let arc_r = 34.0;
    let ex = cx + rad.cos() * arc_r;
    let ey = cy - rad.sin() * arc_r;
    let _ = write!(
        g,
        "<path d=\"M {:.1} {cy} A {arc_r} {arc_r} 0 {} 0 {ex:.1} {ey:.1}\" fill=\"none\" stroke=\"#3B63F6\" stroke-width=\"2.4\" stroke-linecap=\"round\"/>",
        cx + arc_r,
        if th > 180.0 { 1 } else { 0 }
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-small\" style=\"fill:#3B63F6\">θ = {}°</text>",
        cx + 46.0,
        cy - 12.0,
        fmt(th, 0)
    );
    let _ = write!(
        g,
        "<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{ux:.1}\" y2=\"{uy:.1}\" stroke=\"var(--ink)\" stroke-width=\"2.3\" stroke-linecap=\"round\"/>"
    );
    let _ = write!(
        g,
        "<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{ux:.1}\" y2=\"{cy}\" stroke=\"#0E9E7B\" stroke-width=\"4\" stroke-linecap=\"round\" opacity=\".88\"/>"
    );
    let _ = write!(
        g,
        "<line x1=\"{ux:.1}\" y1=\"{cy}\" x2=\"{ux:.1}\" y2=\"{uy:.1}\" stroke=\"#FF6B4A\" stroke-width=\"4\" stroke-linecap=\"round\" opacity=\".92\"/>"
    );
    let _ = write!(
        g,
        "<circle cx=\"{ux:.1}\" cy=\"{cy}\" r=\"4.5\" fill=\"#0E9E7B\"/><circle data-handle=\"theta\" cx=\"{ux:.1}\" cy=\"{uy:.1}\" r=\"7.5\" fill=\"#3B63F6\" stroke=\"var(--panel)\" stroke-width=\"2.5\" style=\"cursor:grab\"/>"
    );
    let _ = write!(
        g,
        "<text x=\"{ux:.1}\" y=\"{:.1}\" class=\"lab-svg-small\" text-anchor=\"middle\" style=\"fill:#0E9E7B\">cos θ = {}</text>",
        cy + 22.0,
        fmt(c, 2)
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-small\" style=\"fill:#FF6B4A\">sin θ = {}</text>",
        ux + 12.0,
        (cy + uy) / 2.0 + 4.0,
        fmt(s, 2)
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">1</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">i</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">−1</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">−i</text>",
        cx + r + 12.0,
        cy + 16.0,
        cx - 14.0,
        cy - r - 10.0,
        cx - r - 34.0,
        cy + 16.0,
        cx - 6.0,
        cy + r + 34.0
    );
    let _ = write!(
        g,
        "<text x=\"46\" y=\"420\" class=\"lab-svg-small muted\">(cos θ, sin θ) = ({}, {})</text>",
        fmt(c, 2),
        fmt(s, 2)
    );

    // ---- wave panel ----
    let _ = write!(
        g,
        "<rect x=\"{:.1}\" y=\"28\" width=\"{:.1}\" height=\"408\" rx=\"20\" class=\"lab-svg-panel\"/>",
        px0 - 24.0,
        pw + 48.0
    );
    let _ = write!(
        g,
        "<text x=\"{px0}\" y=\"58\" class=\"lab-svg-title\">{} wave</text>",
        if fam == "sin" { "Sine" } else { "Cosine" }
    );
    for d in [0.0, 90.0, 180.0, 270.0, 360.0] {
        let x = x_of(d);
        let _ = write!(
            g,
            "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" class=\"lab-svg-grid\"/><text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-tick\">{d}°</text>",
            mid_y - 2.1 * unit_y,
            mid_y + 2.1 * unit_y,
            mid_y + 2.1 * unit_y + 20.0
        );
    }
    for v in [-2.0, -1.0, 1.0, 2.0] {
        let y = y_of(v);
        let vi = v as i32;
        let _ = write!(
            g,
            "<line x1=\"{px0}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" class=\"lab-svg-grid\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" class=\"lab-svg-tick\">{vi}</text>",
            px0 + pw,
            px0 - 12.0,
            y + 4.0
        );
    }
    let _ = write!(
        g,
        "<line x1=\"{px0}\" y1=\"{mid_y}\" x2=\"{:.1}\" y2=\"{mid_y}\" class=\"lab-svg-axis\"/><line x1=\"{px0}\" y1=\"{:.1}\" x2=\"{px0}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/>",
        px0 + pw + 12.0,
        mid_y - 2.15 * unit_y,
        mid_y + 2.15 * unit_y
    );
    let calc = |d: f64| -> f64 {
        let arg = b * (d - phi).to_radians();
        a * if fam == "sin" { arg.sin() } else { arg.cos() }
    };
    let mut path = String::new();
    for i in 0..=240 {
        let d = i as f64 * 1.5;
        let y = calc(d).clamp(-2.4, 2.4);
        let sx = x_of(d);
        let sy = y_of(y);
        if i == 0 {
            let _ = write!(path, "M {sx:.1} {sy:.1}");
        } else {
            let _ = write!(path, " L {sx:.1} {sy:.1}");
        }
    }
    let _ = write!(
        g,
        "<path d=\"{path}\" fill=\"none\" stroke=\"#3B63F6\" stroke-width=\"3\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
    );
    let wx = x_of(th);
    let wy = y_of(y_cur.clamp(-2.4, 2.4));
    let _ = write!(
        g,
        "<line x1=\"{wx:.1}\" y1=\"{mid_y}\" x2=\"{wx:.1}\" y2=\"{wy:.1}\" stroke=\"#FF6B4A\" stroke-width=\"2\" stroke-dasharray=\"4 4\"/><line x1=\"{px0}\" y1=\"{wy:.1}\" x2=\"{wx:.1}\" y2=\"{wy:.1}\" stroke=\"#0E9E7B\" stroke-width=\"1.8\" stroke-dasharray=\"4 4\" opacity=\".75\"/>"
    );
    let _ = write!(
        g,
        "<circle cx=\"{wx:.1}\" cy=\"{wy:.1}\" r=\"7\" fill=\"#3B63F6\" stroke=\"var(--panel)\" stroke-width=\"3\"/>"
    );
    let label_x = (wx + 10.0).clamp(px0, px0 + pw - 84.0);
    let label_y = (wy - 14.0).clamp(mid_y - 2.2 * unit_y, mid_y + 2.2 * unit_y);
    let _ = write!(
        g,
        "<text x=\"{label_x:.1}\" y=\"{label_y:.1}\" class=\"lab-svg-small\" style=\"fill:#3B63F6\">({}°, {})</text>",
        fmt(th, 0),
        fmt(y_cur, 2)
    );
    let _ = write!(
        g,
        "<text x=\"{px0}\" y=\"420\" class=\"lab-svg-small muted\">y = {} {}({}(θ − {}°))</text>",
        fmt(a, 1),
        fam,
        fmt(b, 2),
        fmt(phi, 0)
    );
    let svg_doc = svg_shell("trig-svg", 760, 470, &g);

    let tan_txt = if c.abs() < 1e-9 {
        "tan θ = undefined".to_string()
    } else {
        format!("tan θ = {}", fmt(s / c, 3))
    };
    let sin_txt = format!("sin θ = {}", fmt(s, 3));
    let cos_txt = format!("cos θ = {}", fmt(c, 3));
    let y_txt = format!("y = {}", fmt(y_cur, 3));
    let period_txt = format!("{}°", fmt(360.0 / b, 1));
    let amp_txt = fmt(a, 2);
    let shift_txt = format!("{}°", fmt(phi, 0));
    let deg_txt = format!("{}°", fmt(th, 0));
    let update_from_pointer = move |cx_px: f64, cy_px: f64, deg: &mut Signal<f64>| {
        if let Some((mx, my)) = view_point(cx_px, cy_px, "trig-svg", W, H) {
            if mx <= 350.0 {
                let ang = (cy - my).atan2(mx - cx).to_degrees().rem_euclid(360.0);
                deg.set(ang.round());
            }
        }
    };

    rsx! {
        section { class: "lab-stage trig-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "UNIT CIRCLE + WAVE · LIVE" } h3 { "One angle, " em { "two views" } } }
                div { class: "stage-chips", id: "trig-readout",
                    span { class: "chip blue", "{sin_txt}" }
                    span { class: "chip green", "{cos_txt}" }
                    span { class: "chip coral", "{y_txt}" }
                }
            }
            div {
                class: "lab-canvas-wrap trig-canvas",
                id: "trig-stage",
                onpointerdown: move |evt: PointerEvent| {
                    let (mx, my) = pointer_client(&evt);
                    if let Some((sx, sy)) = view_point(mx, my, "trig-svg", W, H) {
                        if sx <= 350.0 {
                            evt.prevent_default();
                            dragging.set(true);
                            let ang = (cy - sy).atan2(sx - cx).to_degrees().rem_euclid(360.0);
                            deg.set(ang.round());
                        }
                    }
                },
                onpointermove: move |evt: PointerEvent| {
                    if dragging() {
                        let (mx, my) = pointer_client(&evt);
                        evt.prevent_default();
                        update_from_pointer(mx, my, &mut deg);
                    }
                },
                onpointerup: move |_| dragging.set(false),
                onpointercancel: move |_| dragging.set(false),
                dangerous_inner_html: "{svg_doc}"
            }
            div { class: "lab-controls trig-controls",
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "function" }
                    div { class: "seg-toggle", id: "trig-family",
                        button { class: if fam == "sin" { "is-active" } else { "" }, "data-family": "sin", onclick: move |_| family.set("sin".into()), "sin" }
                        button { class: if fam == "cos" { "is-active" } else { "" }, "data-family": "cos", onclick: move |_| family.set("cos".into()), "cos" }
                    }
                    button {
                        class: if orbiting() { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" },
                        id: "trig-orbit",
                        onclick: move |_| {
                            if orbiting() {
                                orbiting.set(false);
                            } else {
                                orbiting.set(true);
                                spawn(async move {
                                    while alive() && orbiting() {
                                        TimeoutFuture::new(33).await;
                                        if !alive() || !orbiting() { break; }
                                        deg.set((deg() + 1.4).rem_euclid(360.0));
                                    }
                                });
                            }
                        },
                        if orbiting() { "⏸ Pause orbit" } else { "▶ Auto-orbit θ" }
                    }
                }
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "presets" }
                    div { class: "stage-presets",
                        for (label, value) in [("0°", 0.0), ("30°", 30.0), ("45°", 45.0), ("60°", 60.0), ("90°", 90.0), ("180°", 180.0)] {
                            button {
                                class: "chip-btn",
                                "data-preset": "{value}",
                                onclick: move |_| { orbiting.set(false); deg.set(value); },
                                "{label}"
                            }
                        }
                    }
                }
                label { class: "lab-slider-row",
                    span { class: "lab-control-label", "θ " b { id: "val-theta", "{deg_txt}" } }
                    input { id: "r-theta", r#type: "range", min: "0", max: "360", step: "1", value: "{th}", oninput: move |e| deg.set(e.value().parse().unwrap_or(50.0)) }
                }
                label { class: "lab-slider-row",
                    span { class: "lab-control-label", "amplitude A " b { id: "val-amp", "{amp_txt}" } }
                    input { id: "r-amp", r#type: "range", min: "0.4", max: "2", step: "0.1", value: "{a}", oninput: move |e| amp.set(e.value().parse().unwrap_or(1.0)) }
                }
                div { class: "trig-slider-pair",
                    label { class: "lab-slider-row",
                        span { class: "lab-control-label", "frequency B " b { id: "val-freq", "{b:.2}" } }
                        input { id: "r-freq", r#type: "range", min: "0.5", max: "3", step: "0.25", value: "{b}", oninput: move |e| freq.set(e.value().parse().unwrap_or(1.0)) }
                    }
                    label { class: "lab-slider-row",
                        span { class: "lab-control-label", "phase shift φ " b { id: "val-phase", "{shift_txt}" } }
                        input { id: "r-phase", r#type: "range", min: "-180", max: "180", step: "15", value: "{phi}", oninput: move |e| phase.set(e.value().parse().unwrap_or(0.0)) }
                    }
                }
            }
            div { class: "lab-facts-row",
                div { class: "lab-fact", span { class: "fact-k", "Amplitude" } strong { id: "fact-amp", "{amp_txt}" } small { "|A| — half the wave’s height" } }
                div { class: "lab-fact", span { class: "fact-k", "Period" } strong { id: "fact-period", "{period_txt}" } small { "360° / B — one full cycle" } }
                div { class: "lab-fact", span { class: "fact-k", "Phase shift" } strong { id: "fact-shift", "{shift_txt}" } small { "wave starts at θ = φ" } }
                div { class: "lab-fact", span { class: "fact-k", "Tan & Euler" } strong { "{tan_txt}" } small { "e^(iθ) = cos θ + i sin θ" } }
            }
        }
    }
}
