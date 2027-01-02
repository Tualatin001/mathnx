//! Number Theory Lab — modular multiplication clock with live orbit, cycle
//! length and totient readouts.

use super::{next_uid, svg_shell, LabAnimFold};
use dioxus::prelude::*;
use mathnx_content::lab_math::mod_orbit;
use std::fmt::Write as _;

#[component]
pub fn NumberTheoryWorkbench() -> Element {
    let mut m_s = use_signal(|| 7i64);
    let mut a_s = use_signal(|| 3i64);
    let m = m_s().clamp(5, 12);
    let a = a_s().clamp(1, (m - 1).max(1));
    let orbit = mod_orbit(m, a);
    let uid = next_uid();
    let colors = [
        "#3B63F6", "#0E9E7B", "#E29212", "#FF6B4A", "#855CF8", "#0D9FBD",
    ];
    let cx = 380.0;
    let cy = 215.0;
    let radius = 156.0;
    let point = |v: f64| -> (f64, f64) {
        let ang = (v / m as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
        (cx + radius * ang.cos(), cy + radius * ang.sin())
    };
    let mut g = String::new();
    let mut defs = String::from("<defs>");
    for (i, c) in colors.iter().enumerate() {
        let _ = write!(
            defs,
            "<marker id=\"nt-arrow-{i}-{uid}\" viewBox=\"0 0 10 10\" refX=\"8\" refY=\"5\" markerWidth=\"6\" markerHeight=\"6\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{c}\"/></marker>"
        );
    }
    defs.push_str("</defs>");
    g.push_str(&defs);
    let _ = write!(
        g,
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{radius}\" fill=\"none\" stroke=\"var(--line-strong)\" stroke-width=\"2\"/>"
    );
    let _ = write!(
        g,
        "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"54\" fill=\"color-mix(in srgb, var(--lc) 8%, var(--panel))\" stroke=\"var(--line)\" stroke-width=\"1.5\" stroke-dasharray=\"4 4\"/>"
    );
    let _ = write!(
        g,
        "<text x=\"{cx}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"nt-center-main\">a = {a} mod {m}</text>",
        cy - 4.0
    );
    let center_sub = if orbit.invertible {
        format!("φ({m}) = {}", orbit.phi)
    } else {
        format!("gcd({a}, {m}) = {}", orbit.gcd)
    };
    let _ = write!(
        g,
        "<text x=\"{cx}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"nt-center-sub\">{center_sub}</text>",
        cy + 14.0
    );
    // orbit edges
    for (i, &from) in orbit.seq.iter().enumerate() {
        let nxt = (from * a).rem_euclid(m);
        let (x1, y1) = point(from as f64);
        let (x2, y2) = point(nxt as f64);
        let is_cycle_edge = orbit.invertible || i >= orbit.repeat_at;
        let col = colors[i % colors.len()];
        let mx = (x1 + x2) / 2.0;
        let my = (y1 + y2) / 2.0;
        let nx = -(y2 - y1);
        let ny = x2 - x1;
        let nl = (nx * nx + ny * ny).sqrt().max(1e-9);
        let bend = if is_cycle_edge { 26.0 } else { 10.0 };
        let cxx = mx + (nx / nl) * bend;
        let cyy = my + (ny / nl) * bend;
        let _ = write!(
            g,
            "<path d=\"M {x1:.1} {y1:.1} Q {cxx:.1} {cyy:.1} {x2:.1} {y2:.1}\" fill=\"none\" stroke=\"{col}\" stroke-width=\"{}\" opacity=\"{}\" marker-end=\"url(#nt-arrow-{}-{uid})\"/>",
            if is_cycle_edge { 2.4 } else { 1.4 },
            if is_cycle_edge { 0.86 } else { 0.35 },
            i % colors.len()
        );
    }
    // nodes
    for v in 0..m {
        let (x, y) = point(v as f64);
        let in_orbit = orbit.seq.contains(&v);
        let idx = orbit.seq.iter().position(|&s| s == v);
        let col = if in_orbit {
            colors[idx.unwrap_or(0) % colors.len()]
        } else {
            "var(--line-strong)"
        };
        let r = if in_orbit { 18.0 } else { 13.0 };
        let _ = write!(
            g,
            "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r}\" fill=\"{}\" stroke=\"{col}\" stroke-width=\"{}\"/><text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"nt-node-label\" style=\"fill:{}\">{v}</text>",
            if in_orbit { "var(--panel)" } else { "var(--panel-2)" },
            if in_orbit { 3.0 } else { 1.6 },
            y + 4.5,
            if in_orbit { "var(--ink)" } else { "var(--muted)" }
        );
        if let Some(step_idx) = idx {
            if orbit.invertible {
                let ang =
                    (v as f64 / m as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
                let lx = cx + (radius + 36.0) * ang.cos();
                let ly = cy + (radius + 36.0) * ang.sin() + 4.0;
                let _ = write!(
                    g,
                    "<text x=\"{lx:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\" class=\"nt-step-label\">{}</text>",
                    step_idx + 1
                );
            }
        }
    }
    let svg_doc = svg_shell("nt-clock", 760, 430, &g);

    let mut orbit_parts: Vec<String> = orbit.seq.iter().map(|v| v.to_string()).collect();
    if orbit.invertible {
        orbit_parts.push("1".into());
    } else {
        orbit_parts.push(orbit.next.to_string());
    }
    let orbit_str = orbit_parts.join(" → ");
    let order_chip = if orbit.invertible {
        format!("order {}", orbit.length)
    } else {
        "not a unit".to_string()
    };
    let len_txt = if orbit.invertible {
        format!("{}", orbit.length)
    } else {
        format!("{} (preperiod)", orbit.length)
    };
    let orbit_fact = orbit_str.clone();

    rsx! {
        section { class: "lab-stage nt-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "MODULAR CLOCK · MULTIPLICATION ORBITS" } h3 { "Follow the powers of a modulo m" } }
                div { class: "stage-chips", id: "nt-readout",
                    span { class: "chip blue", "a = {a}" }
                    span { class: "chip green", "m = {m}" }
                    span { class: "chip coral", "{order_chip}" }
                }
            }
            div { class: "lab-canvas-wrap nt-canvas", id: "nt-stage", dangerous_inner_html: "{svg_doc}" }
            div { class: "lab-controls",
                label { class: "lab-slider-row",
                    span { class: "lab-control-label", "modulus m " b { id: "nt-val-m", "{m}" } }
                    input { id: "nt-m", r#type: "range", min: "5", max: "12", step: "1", value: "{m}", oninput: move |e| {
                        let next_m = e.value().parse::<i64>().unwrap_or(7).clamp(5, 12);
                        m_s.set(next_m);
                        if a_s() > next_m - 1 { a_s.set(next_m - 1); }
                    } }
                }
                label { class: "lab-slider-row",
                    span { class: "lab-control-label", "multiplier a " b { id: "nt-val-a", "{a}" } }
                    input { id: "nt-a", r#type: "range", min: "1", max: "{m - 1}", step: "1", value: "{a}", oninput: move |e| {
                        let next_a = e.value().parse::<i64>().unwrap_or(3).clamp(1, (m_s().clamp(5, 12) - 1).max(1));
                        a_s.set(next_a);
                    } }
                }
                div { class: "nt-preset-row",
                    button { class: if (m, a) == (7, 3) { "chip-btn is-active" } else { "chip-btn" }, "data-nt-preset": "7,3", onclick: move |_| { m_s.set(7); a_s.set(3); }, "3 mod 7" }
                    button { class: if (m, a) == (5, 3) { "chip-btn is-active" } else { "chip-btn" }, "data-nt-preset": "5,3", onclick: move |_| { m_s.set(5); a_s.set(3); }, "3 mod 5" }
                    button { class: if (m, a) == (9, 2) { "chip-btn is-active" } else { "chip-btn" }, "data-nt-preset": "9,2", onclick: move |_| { m_s.set(9); a_s.set(2); }, "2 mod 9" }
                    button { class: if (m, a) == (8, 3) { "chip-btn is-active" } else { "chip-btn" }, "data-nt-preset": "8,3", onclick: move |_| { m_s.set(8); a_s.set(3); }, "3 mod 8" }
                }
            }
            div { class: "lab-facts-row nt-readout-facts",
                div { class: "lab-fact", span { class: "fact-k", "Orbit of 1" } strong { id: "nt-fact-orbit", "{orbit_fact}" } small { "multiply by a, reduce mod m" } }
                div { class: "lab-fact", span { class: "fact-k", "Cycle length" } strong { id: "nt-fact-len", "{len_txt}" } small { "multiplicative order of a mod m" } }
                div { class: "lab-fact", span { class: "fact-k", "Euler φ(m)" } strong { id: "nt-fact-phi", "{orbit.phi}" } small { "units modulo m" } }
                div { class: "lab-fact", span { class: "fact-k", "GCD(a, m)" } strong { id: "nt-fact-gcd", "{orbit.gcd}" } small { "invertible iff gcd = 1" } }
            }
            LabAnimFold { title: "modular multiplication orbits".to_string(), anim_id: "modular-clock".to_string() }
        }
    }
}
