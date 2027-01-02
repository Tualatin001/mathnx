//! Quaternion Lab — live 3D rotation stage (q v q*), orbit-drag camera,
//! axis/angle controls, Hamilton algebra table and comprehensive readouts.

use super::{fmt, pointer_client, svg_shell};
use dioxus::prelude::*;
use mathnx_content::lab_math::{
    clamp, quat_add, quat_conj, quat_from_axis_angle, quat_mul, quat_norm, quat_rotate_vec,
    quat_sub,
};
use mathnx_content::labs::LabTask;
use std::fmt::Write as _;

const W: f64 = 720.0;
const H: f64 = 460.0;
const CX: f64 = 360.0;
const CY: f64 = 232.0;
const SCALE: f64 = 132.0;

fn quat_text(q: [f64; 4]) -> String {
    let names = ["", "i", "j", "k"];
    let mut out = String::new();
    for (i, &c) in q.iter().enumerate() {
        let r = if c.abs() < 1e-9 {
            0.0
        } else {
            (c * 1000.0).round() / 1000.0
        };
        if r == 0.0 {
            continue;
        }
        let abs = r.abs();
        let body = if i == 0 {
            fmt(abs, 2)
        } else if (abs - 1.0).abs() < 1e-9 {
            names[i].to_string()
        } else {
            format!("{}{}", fmt(abs, 2), names[i])
        };
        if out.is_empty() {
            out.push_str(if r < 0.0 { "−" } else { "" });
            out.push_str(&body);
        } else if r < 0.0 {
            out.push_str(" − ");
            out.push_str(&body);
        } else {
            out.push_str(" + ");
            out.push_str(&body);
        }
    }
    if out.is_empty() {
        "0".into()
    } else {
        out
    }
}

fn fmt_vec3(v: [f64; 3]) -> String {
    format!("({}, {}, {})", fmt(v[0], 2), fmt(v[1], 2), fmt(v[2], 2))
}

fn unit_axis(axis: [f64; 3]) -> [f64; 3] {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    if n < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [axis[0] / n, axis[1] / n, axis[2] / n]
    }
}

fn project(p: [f64; 3], yaw: f64, pitch: f64) -> (f64, f64, f64) {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let cp = pitch.cos();
    let sp = pitch.sin();
    let x1 = p[0] * cy - p[1] * sy;
    let y1 = p[0] * sy + p[1] * cy;
    let z1 = p[2];
    let up = z1 * cp - y1 * sp;
    (CX + x1 * SCALE, CY - up * SCALE, y1 * cp + z1 * sp)
}

fn line3(
    a: [f64; 3],
    b: [f64; 3],
    color: &str,
    width: f64,
    dash: &str,
    yaw: f64,
    pitch: f64,
) -> String {
    let pa = project(a, yaw, pitch);
    let pb = project(b, yaw, pitch);
    let dash_attr = if dash.is_empty() {
        String::new()
    } else {
        format!(" stroke-dasharray=\"{dash}\"")
    };
    format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{dash_attr}/>",
        pa.0, pa.1, pb.0, pb.1
    )
}

fn arrow3(from: [f64; 3], to: [f64; 3], color: &str, width: f64, yaw: f64, pitch: f64) -> String {
    let pa = project(from, yaw, pitch);
    let pb = project(to, yaw, pitch);
    let dx = pb.0 - pa.0;
    let dy = pb.1 - pa.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.5 {
        return format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{color}\"/>",
            pb.0,
            pb.1,
            width + 2.0
        );
    }
    let ux = dx / len;
    let uy = dy / len;
    let hx = pb.0 - ux * 12.0;
    let hy = pb.1 - uy * 12.0;
    let px = -uy * 5.5;
    let py = ux * 5.5;
    format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"/><path d=\"M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z\" fill=\"{color}\"/>",
        pa.0, pa.1, hx, hy, pb.0, pb.1, hx + px, hy + py, hx - px, hy - py
    )
}

fn circle3(plane: &str, color: &str, width: f64, opacity: f64, yaw: f64, pitch: f64) -> String {
    let mut d = String::new();
    for i in 0..=72 {
        let a = (i as f64 / 72.0) * std::f64::consts::TAU;
        let c = a.cos();
        let s = a.sin();
        let p = match plane {
            "xy" => [c, s, 0.0],
            "xz" => [c, 0.0, s],
            _ => [0.0, c, s],
        };
        let q = project(p, yaw, pitch);
        if i == 0 {
            let _ = write!(d, "M {:.1} {:.1}", q.0, q.1);
        } else {
            let _ = write!(d, " L {:.1} {:.1}", q.0, q.1);
        }
    }
    format!(
        "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" opacity=\"{opacity}\"/>"
    )
}

fn visual_for_task(id: &str) -> Option<([f64; 3], f64, [f64; 3])> {
    match id {
        "quaternion-rotation-1" | "quaternion-rotation-7" => {
            Some(([0.0, 0.0, 1.0], 90.0, [1.0, 0.0, 0.0]))
        }
        "quaternion-rotation-2" => Some(([1.0, 0.0, 0.0], 90.0, [0.0, 1.0, 0.0])),
        "quaternion-rotation-3" => Some(([0.0, 0.0, 1.0], 180.0, [1.0, 0.0, 0.0])),
        "quaternion-rotation-6" => Some((
            [0.5773502692, 0.5773502692, 0.5773502692],
            120.0,
            [1.0, 0.0, 0.0],
        )),
        _ => None,
    }
}

#[component]
pub fn QuaternionWorkbench(active_task: Signal<Option<LabTask>>) -> Element {
    let mut axis = use_signal(|| [0.0f64, 0.0, 1.0]);
    let mut angle = use_signal(|| 90.0f64);
    let mut v = use_signal(|| [1.0f64, 0.0, 0.0]);
    let mut yaw = use_signal(|| 0.62f64);
    let mut pitch = use_signal(|| 0.38f64);
    let mut cam_drag = use_signal(|| Option::<(f64, f64, f64, f64)>::None);
    let mut qa = use_signal(|| [1.0f64, 2.0, 3.0, 4.0]);
    let mut ra = use_signal(|| [5.0f64, 6.0, 7.0, 8.0]);

    let mut axis_eff = axis;
    let mut angle_eff = angle;
    let mut v_eff = v;
    use_effect(move || {
        let id_opt = active_task.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some((ax, ang, vec)) = visual_for_task(&id) {
                axis_eff.set(ax);
                angle_eff.set(ang);
                v_eff.set(vec);
            }
        }
    });

    let axis_now = axis();
    let u = unit_axis(axis_now);
    let ang = angle();
    let vv = v();
    let yaw_now = yaw();
    let pitch_now = pitch();
    let q = quat_from_axis_angle(axis_now, ang);
    let vp = quat_rotate_vec(q, vv);
    let qa_now = qa();
    let ra_now = ra();

    let mut g = String::new();
    let _ = write!(
        g,
        "<circle cx=\"{CX}\" cy=\"{CY}\" r=\"{SCALE}\" fill=\"rgba(182,90,31,.045)\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>"
    );
    g.push_str(&circle3(
        "xy",
        "var(--line-strong)",
        1.1,
        0.55,
        yaw_now,
        pitch_now,
    ));
    g.push_str(&circle3(
        "xz",
        "var(--line-strong)",
        1.1,
        0.4,
        yaw_now,
        pitch_now,
    ));
    g.push_str(&circle3(
        "yz",
        "var(--line-strong)",
        1.1,
        0.4,
        yaw_now,
        pitch_now,
    ));

    let ax_cols = ["#D9532B", "#0E9E7B", "#B8860B"];
    let axis_names = ["i", "j", "k"];
    for idx in 0..3 {
        let mut e = [0.0, 0.0, 0.0];
        e[idx] = 1.0;
        let a = [-1.35 * e[0], -1.35 * e[1], -1.35 * e[2]];
        let b = [1.35 * e[0], 1.35 * e[1], 1.35 * e[2]];
        g.push_str(&line3(a, b, ax_cols[idx], 1.3, "4 5", yaw_now, pitch_now));
        let tip = project([1.42 * e[0], 1.42 * e[1], 1.42 * e[2]], yaw_now, pitch_now);
        let _ = write!(
            g,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-small\" style=\"fill:{};font-weight:800\">{}</text>",
            tip.0, tip.1, ax_cols[idx], axis_names[idx]
        );
    }
    // rotation axis
    g.push_str(&line3(
        [-1.25 * u[0], -1.25 * u[1], -1.25 * u[2]],
        [1.25 * u[0], 1.25 * u[1], 1.25 * u[2]],
        "#B65A1F",
        2.4,
        "8 6",
        yaw_now,
        pitch_now,
    ));
    // arc traced by v
    if ang > 0.5 {
        let steps = ((ang.abs() / 5.0).round() as usize).max(8);
        let mut arc = String::new();
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let qi = quat_from_axis_angle(axis_now, ang * t);
            let pt = quat_rotate_vec(qi, vv);
            let pp = project(pt, yaw_now, pitch_now);
            if i == 0 {
                let _ = write!(arc, "M {:.1} {:.1}", pp.0, pp.1);
            } else {
                let _ = write!(arc, " L {:.1} {:.1}", pp.0, pp.1);
            }
        }
        let _ = write!(
            g,
            "<path d=\"{arc}\" fill=\"none\" stroke=\"#3B63F6\" stroke-width=\"2\" stroke-dasharray=\"4 5\" opacity=\".65\"/>"
        );
    }
    g.push_str(&arrow3(
        [0.0, 0.0, 0.0],
        vv,
        "#FF6B4A",
        3.6,
        yaw_now,
        pitch_now,
    ));
    g.push_str(&arrow3(
        [0.0, 0.0, 0.0],
        vp,
        "#3B63F6",
        3.8,
        yaw_now,
        pitch_now,
    ));
    let pv = project(vv, yaw_now, pitch_now);
    let pvp = project(vp, yaw_now, pitch_now);
    let _ = write!(
        g,
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"#FF6B4A\" stroke=\"var(--panel)\" stroke-width=\"2\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5.6\" fill=\"#3B63F6\" stroke=\"var(--panel)\" stroke-width=\"2\"/>",
        pv.0, pv.1, pvp.0, pvp.1
    );
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:#FF6B4A\">v = {}</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:#3B63F6\">q v q* = {}</text>",
        (pv.0 + 10.0).clamp(40.0, W - 90.0),
        (pv.1 - 10.0).clamp(24.0, H - 20.0),
        fmt_vec3(vv),
        (pvp.0 + 10.0).clamp(40.0, W - 96.0),
        (pvp.1 - 10.0).clamp(24.0, H - 20.0),
        fmt_vec3(vp)
    );
    let _ = write!(
        g,
        "<text x=\"24\" y=\"32\" class=\"lab-svg-title\">Rotate by {}° about u = {}</text><text x=\"24\" y=\"{:.1}\" class=\"lab-svg-small muted\">Drag anywhere on the stage to orbit the camera. q = cos(θ/2) + u sin(θ/2) = {}</text>",
        fmt(ang, 0),
        fmt_vec3(u),
        H - 22.0,
        quat_text(q)
    );
    let svg_doc = svg_shell("qt-svg", 720, 460, &g);

    let axis_key = if u[0].abs() > 0.9 && u[1].abs() < 0.01 {
        "x"
    } else if u[1].abs() > 0.9 && u[0].abs() < 0.01 {
        "y"
    } else if u[2].abs() > 0.9 && u[0].abs() < 0.01 {
        "z"
    } else {
        "diag"
    };
    let v_key = if (vv[0] - 1.0).abs() < 1e-6 && vv[1].abs() < 1e-6 && vv[2].abs() < 1e-6 {
        "i"
    } else if (vv[1] - 1.0).abs() < 1e-6 && vv[0].abs() < 1e-6 && vv[2].abs() < 1e-6 {
        "j"
    } else if (vv[2] - 1.0).abs() < 1e-6 && vv[0].abs() < 1e-6 && vv[1].abs() < 1e-6 {
        "k"
    } else if (vv[0] - 1.0).abs() < 1e-6 && (vv[1] - 1.0).abs() < 1e-6 && vv[2].abs() < 1e-6 {
        "diag"
    } else {
        ""
    };

    let sum = quat_add(qa_now, ra_now);
    let diff = quat_sub(qa_now, ra_now);
    let prod = quat_mul(qa_now, ra_now);
    let rprod = quat_mul(ra_now, qa_now);
    let cq = quat_conj(qa_now);
    let qcq = quat_mul(qa_now, cq);
    let alg_rows = vec![
        ("q", quat_text(qa_now), ""),
        ("r", quat_text(ra_now), ""),
        ("q + r", quat_text(sum), ""),
        ("q − r", quat_text(diff), ""),
        ("q · r", quat_text(prod), "key"),
        ("r · q", quat_text(rprod), "muted"),
        ("q*", quat_text(cq), ""),
        (
            "|q| , |r|",
            format!(
                "{}, {}",
                fmt(quat_norm(qa_now), 2),
                fmt(quat_norm(ra_now), 2)
            ),
            "",
        ),
        ("q · q*", quat_text(qcq), "muted"),
    ];

    let chips = (
        format!("θ = {}°", fmt(ang, 0)),
        format!("|q| = {}", fmt(quat_norm(q), 3)),
        format!("v′ = {}", fmt_vec3(vp)),
    );
    let live_html = format!(
        "<div class=\"cx-live-box\"><span class=\"mini-label\">SANDWICH PRODUCT</span><div class=\"cx-live-formula\">q = cos {}° + ({}i + {}j + {}k)·sin {}° &nbsp;=&nbsp; {}<br>q v q* : {} → {}</div></div>",
        fmt(ang / 2.0, 1),
        fmt(u[0], 2),
        fmt(u[1], 2),
        fmt(u[2], 2),
        fmt(ang / 2.0, 1),
        quat_text(q),
        fmt_vec3(vv),
        fmt_vec3(vp)
    );

    let axis_presets = [
        ("x", [1.0, 0.0, 0.0], "i"),
        ("y", [0.0, 1.0, 0.0], "j"),
        ("z", [0.0, 0.0, 1.0], "k"),
        (
            "diag",
            [0.5773502692, 0.5773502692, 0.5773502692],
            "(1,1,1)",
        ),
    ];
    let v_presets = [
        ("i", [1.0, 0.0, 0.0], "i"),
        ("j", [0.0, 1.0, 0.0], "j"),
        ("k", [0.0, 0.0, 1.0], "k"),
        ("diag", [1.0, 1.0, 0.0], "(1,1,0)"),
    ];
    let v_labels = [
        ("vₓ", format!("{:.2}", vv[0])),
        ("v_y", format!("{:.2}", vv[1])),
        ("v_z", format!("{:.2}", vv[2])),
    ];

    rsx! {
        section { class: "lab-stage quaternion-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "3D ROTATION STAGE · DRAG TO ORBIT" } h3 { "q v q* in " em { "real time" } } }
                div { class: "stage-chips", id: "qt-chips",
                    span { class: "chip amber", "{chips.0}" }
                    span { class: "chip blue", "{chips.1}" }
                    span { class: "chip coral", "{chips.2}" }
                }
            }
            div {
                class: "lab-canvas-wrap quaternion-canvas",
                id: "qt-stage",
                onpointerdown: move |evt: PointerEvent| {
                    let (mx, my) = pointer_client(&evt);
                    evt.prevent_default();
                    cam_drag.set(Some((mx, my, yaw(), pitch())));
                },
                onpointermove: move |evt: PointerEvent| {
                    if let Some((sx, sy, y0, p0)) = cam_drag() {
                        let (mx, my) = pointer_client(&evt);
                        evt.prevent_default();
                        let dx = mx - sx;
                        let dy = my - sy;
                        yaw.set(y0 - dx * 0.008);
                        pitch.set(clamp(p0 + dy * 0.008, -1.25, 1.3));
                    }
                },
                onpointerup: move |_| cam_drag.set(None),
                onpointercancel: move |_| cam_drag.set(None),
                dangerous_inner_html: "{svg_doc}"
            }
            div { class: "lab-controls",
                div { class: "lab-control-row wrap",
                    span { class: "lab-control-label", "axis u" }
                    div { class: "seg-toggle", id: "qt-axis",
                        for (key, vec, label) in axis_presets {
                            button { class: if axis_key == key { "is-active" } else { "" }, "data-axis": key, onclick: move |_| axis.set(vec), "{label}" }
                        }
                    }
                    span { class: "lab-control-label", "vector v" }
                    div { class: "seg-toggle", id: "qt-vpreset",
                        for (key, vec, label) in v_presets {
                            button { class: if v_key == key { "is-active" } else { "" }, "data-v": key, onclick: move |_| v.set(vec), "{label}" }
                        }
                    }
                }
                label { class: "lab-slider-row",
                    span { class: "lab-control-label", "angle θ " b { id: "qt-angle-val", "{ang:.0}°" } }
                    input { id: "qt-angle", r#type: "range", min: "0", max: "360", step: "5", value: "{ang}", oninput: move |e| angle.set(e.value().parse().unwrap_or(90.0)) }
                }
                div { class: "qt-v-sliders",
                    for (idx, (label, val_txt)) in v_labels.iter().enumerate() {
                        {
                            let axis_id = ["x", "y", "z"][idx];
                            rsx! {
                                label { class: "lab-slider-row compact",
                                    span { class: "lab-control-label", "{label} " b { id: "qt-v{axis_id}-val", "{val_txt}" } }
                                    input { id: "qt-v{axis_id}", r#type: "range", min: "-1", max: "1", step: "0.25", value: "{vv[idx]}", oninput: move |e| {
                                        let mut next = v();
                                        next[idx] = e.value().parse().unwrap_or(0.0);
                                        v.set(next);
                                    } }
                                }
                            }
                        }
                    }
                }
                div { class: "cx-live", id: "qt-live", dangerous_inner_html: "{live_html}" }
            }
            div { class: "qt-algebra-card",
                div { class: "qt-alg-head",
                    div { div { class: "eyebrow", "HAMILTON ALGEBRA · LIVE" } h3 { "Two quaternions, every operation" } }
                    span { class: "qt-alg-note", "edit the eight coefficients — all rows update instantly" }
                }
                div { class: "qt-inputs",
                    for (qname, color, vals, sig) in [("q", "#FF6B4A", qa_now, 0u8), ("r", "#3B63F6", ra_now, 1u8)] {
                        div { class: "qt-input-row", style: "--qc:{color};",
                            span { class: "qt-input-name", "{qname}" }
                            for (ci, sym) in ["1", "i", "j", "k"].iter().enumerate() {
                                label { class: "qt-in-wrap",
                                    span { "{sym}" }
                                    input {
                                        class: "qt-input",
                                        r#type: "number",
                                        step: "1",
                                        min: "-99",
                                        max: "99",
                                        "data-q": qname,
                                        "data-idx": "{ci}",
                                        aria_label: format!("{qname} coefficient of {sym}"),
                                        value: format!("{}", vals[ci].round() as i64),
                                        oninput: move |e| {
                                            let val = clamp(e.value().parse::<f64>().unwrap_or(0.0).round(), -99.0, 99.0);
                                            if sig == 0 {
                                                let mut next = qa();
                                                next[ci] = val;
                                                qa.set(next);
                                            } else {
                                                let mut next = ra();
                                                next[ci] = val;
                                                ra.set(next);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "qt-alg-grid", id: "qt-algebra",
                    for (label, value, cls) in alg_rows {
                        div { class: if cls.is_empty() { "qt-alg-row".to_string() } else { format!("qt-alg-row {cls}") },
                            span { class: "qt-alg-k", "{label}" }
                            span { class: "qt-alg-v", "{value}" }
                        }
                    }
                }
            }
            div { class: "qt-facts-grid",
                article { class: "qt-fact",
                    div { class: "eyebrow", "n-DIMENSIONAL COMPLEX" }
                    h4 { "ℝ ⊂ ℂ ⊂ ℍ ⊂ 𝕆" }
                    p { "ℂ consists of a + bi and sits inside ℍ, whose elements are a + bi + cj + dk. Hamilton searched for a 3D number system and found 4D was the price of division. Next come the octonions 𝕆 (8D, non-associative). Frobenius: the only finite-dimensional real division algebras are ℝ, ℂ and ℍ." }
                }
                article { class: "qt-fact",
                    div { class: "eyebrow", "RELATION TO ROTATION" }
                    h4 { "Half-angle sandwich" }
                    p { dangerous_inner_html: "A unit quaternion <b>cos(θ/2) + u sin(θ/2)</b> rotates any vector by θ around unit axis u via <b>q v q*</b>. Composing rotations = multiplying quaternions, with no gimbal lock and cheap renormalisation." }
                }
                article { class: "qt-fact",
                    div { class: "eyebrow", "USE-CASES" }
                    h4 { "Where ℍ earns its keep" }
                    p { "3D graphics and game engines, robotics & drones, spacecraft attitude (Apollo’s guidance computer), GPS/INS navigation, computer vision, molecular geometry, and quantum spin — where i, j, k are Pauli matrices up to a factor of i." }
                }
                article { class: "qt-fact",
                    div { class: "eyebrow", "BEAUTIFUL FACTS" }
                    h4 { "S³ double-covers SO(3)" }
                    p { dangerous_inner_html: "<b>q and −q</b> give the same rotation. A 720° loop returns to +1 while 360° reaches −1 — the belt trick / spin-½. The unit quaternions form the 3-sphere S³, and the Hopf map S³ → S² has circle fibres." }
                }
            }
        }
    }
}
