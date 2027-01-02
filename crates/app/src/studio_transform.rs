//! Transform Lab — 2×2 / 3×3 linear maps, morph animation, orbitable 3D cube.

use crate::state::AppCtx;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::gfx3d::{
    apply3, blend2, det2, det3, linear_expr2, linear_expr3, orbit_camera, project_math,
    project_polygon_math, project_segment_math, trace2, trace3,
};
use mathnx_content::tex_html::value_matrix_html;
use std::rc::Rc;

use super::common::*;

const W2: f64 = 760.0;
const H2: f64 = 500.0;
const W3: f64 = 760.0;
const H3: f64 = 500.0;
const HOME2: (f64, f64, f64, f64) = (-2.9, 3.7, -2.5, 3.3);
const PAD2: f64 = 12.0;
const COL_I: &str = "#FF6B4A";
const COL_J: &str = "#0E9E7B";
const COL_K: &str = "#3B63F6";
const BASE_DISTANCE: f64 = 4.4;

const PRESET_2D: [(&str, &str, [f64; 4], &str); 6] = [
    (
        "rotate",
        "Rotate 90°",
        [0.0, -1.0, 1.0, 0.0],
        "(x, y) ↦ (−y, x)",
    ),
    (
        "shearx",
        "Shear x",
        [1.0, 1.0, 0.0, 1.0],
        "(x, y) ↦ (x + y, y)",
    ),
    (
        "sheary",
        "Shear y",
        [1.0, 0.0, 1.0, 1.0],
        "(x, y) ↦ (x, x + y)",
    ),
    (
        "stretch",
        "Stretch x",
        [2.0, 0.0, 0.0, 1.0],
        "(x, y) ↦ (2x, y)",
    ),
    (
        "reflect",
        "Reflect y = x",
        [0.0, 1.0, 1.0, 0.0],
        "(x, y) ↦ (y, x)",
    ),
    (
        "project",
        "Projection",
        [1.0, 0.0, 0.0, 0.0],
        "(x, y) ↦ (x, 0)",
    ),
];

fn preset_3d() -> Vec<(&'static str, &'static str, [f64; 9], &'static str)> {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    vec![
        (
            "rotate-z",
            "Rotate 90° z",
            [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            "(x, y, z) ↦ (−y, x, z)",
        ),
        (
            "rotate-x",
            "Rotate 90° x",
            [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            "(x, y, z) ↦ (x, −z, y)",
        ),
        (
            "rotate-y",
            "Rotate 90° y",
            [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0],
            "(x, y, z) ↦ (z, y, −x)",
        ),
        (
            "rotate-45z",
            "Rotate 45° z",
            [s, -s, 0.0, s, s, 0.0, 0.0, 0.0, 1.0],
            "quarter turn · (x − y, x + y, z) / √2",
        ),
        (
            "shear3",
            "Shear x by y, z",
            [1.0, 1.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            "(x, y, z) ↦ (x + y + 0.5z, y, z)",
        ),
        (
            "stretch3",
            "Stretch 2×1.5×0.5",
            [2.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.5],
            "(x, y, z) ↦ (2x, 1.5y, 0.5z)",
        ),
        (
            "reflect-xy",
            "Reflect across xy",
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0],
            "(x, y, z) ↦ (x, y, −z) · orientation flips",
        ),
        (
            "project-xy",
            "Project onto xy",
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            "(x, y, z) ↦ (x, y, 0) · volume collapses to 0",
        ),
        (
            "stretch-z",
            "Stretch z ×2",
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0],
            "(x, y, z) ↦ (x, y, 2z)",
        ),
    ]
}

const DEFAULT_M2: [f64; 4] = [1.5, 0.5, 0.25, 1.25];
const DEFAULT_M3: [f64; 9] = [1.15, 0.35, 0.15, 0.0, 0.95, 0.35, 0.25, 0.0, 1.25];

#[derive(Clone, Debug, PartialEq)]
struct View2 {
    cx: f64,
    cy: f64,
    scale: f64,
}

impl View2 {
    fn fit_home() -> Self {
        let (xmin, xmax, ymin, ymax) = HOME2;
        let iw = (W2 - PAD2 * 2.0).max(1.0);
        let ih = (H2 - PAD2 * 2.0).max(1.0);
        let sx = iw / (xmax - xmin).max(1e-6);
        let sy = ih / (ymax - ymin).max(1e-6);
        Self {
            cx: (xmin + xmax) / 2.0,
            cy: (ymin + ymax) / 2.0,
            scale: sx.min(sy).clamp(2.0, 5000.0),
        }
    }
    fn bounds(&self) -> (f64, f64, f64, f64) {
        (
            self.cx - W2 / (2.0 * self.scale),
            self.cx + W2 / (2.0 * self.scale),
            self.cy - H2 / (2.0 * self.scale),
            self.cy + H2 / (2.0 * self.scale),
        )
    }
    fn to_screen(&self, x: f64, y: f64) -> (f64, f64) {
        (
            W2 / 2.0 + (x - self.cx) * self.scale,
            H2 / 2.0 - (y - self.cy) * self.scale,
        )
    }
    fn to_world(&self, px: f64, py: f64) -> (f64, f64) {
        (
            self.cx + (px - W2 / 2.0) / self.scale,
            self.cy - (py - H2 / 2.0) / self.scale,
        )
    }
    fn zoom_at(&mut self, factor: f64, px: f64, py: f64) {
        let before = self.to_world(px, py);
        self.scale = (self.scale * factor).clamp(3.0, 8000.0);
        let after = self.to_world(px, py);
        self.cx += before.0 - after.0;
        self.cy += before.1 - after.1;
    }
}

#[derive(Clone, Debug, PartialEq)]
struct OrbitState {
    yaw: f64,
    pitch: f64,
    zoom: f64,
}

impl Default for OrbitState {
    fn default() -> Self {
        Self {
            yaw: -0.68,
            pitch: 0.48,
            zoom: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Drag2 {
    Pan {
        start_px: (f64, f64),
        cx: f64,
        cy: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct DragOrbit {
    start_px: (f64, f64),
    yaw: f64,
    pitch: f64,
}

fn mat2_html(m: &[f64; 4]) -> String {
    value_matrix_html(&[vec![fmt2(m[0]), fmt2(m[1])], vec![fmt2(m[2]), fmt2(m[3])]])
}

fn mat3_html(m: &[f64; 9]) -> String {
    value_matrix_html(&[
        vec![fmt2(m[0]), fmt2(m[1]), fmt2(m[2])],
        vec![fmt2(m[3]), fmt2(m[4]), fmt2(m[5])],
        vec![fmt2(m[6]), fmt2(m[7]), fmt2(m[8])],
    ])
}

fn clip_line(
    a: (f64, f64),
    dx: f64,
    dy: f64,
    bounds: (f64, f64, f64, f64),
) -> Option<((f64, f64), (f64, f64))> {
    let (xmin, xmax, ymin, ymax) = bounds;
    let mut t0 = f64::NEG_INFINITY;
    let mut t1 = f64::INFINITY;
    let clip = |p: f64, q: f64, t0: &mut f64, t1: &mut f64| -> bool {
        if p.abs() < 1e-14 {
            return q >= 0.0;
        }
        let r = -q / p;
        if p > 0.0 {
            if r > *t0 {
                *t0 = r;
            }
        } else if r < *t1 {
            *t1 = r;
        }
        *t0 <= *t1
    };
    if !clip(dx, a.0 - xmin, &mut t0, &mut t1) {
        return None;
    }
    if !clip(-dx, xmax - a.0, &mut t0, &mut t1) {
        return None;
    }
    if !clip(dy, a.1 - ymin, &mut t0, &mut t1) {
        return None;
    }
    if !clip(-dy, ymax - a.1, &mut t0, &mut t1) {
        return None;
    }
    if !t0.is_finite() || !t1.is_finite() || t0 > t1 {
        return None;
    }
    Some((
        (a.0 + dx * t0, a.1 + dy * t0),
        (a.0 + dx * t1, a.1 + dy * t1),
    ))
}

fn active_matrix2(m: &[f64; 4], morph: f64) -> [f64; 4] {
    if morph >= 0.9999 {
        *m
    } else {
        blend2(m, morph.clamp(0.0, 1.0))
    }
}

fn render_2d_svg(m: &[f64; 4], morph: f64, view: &View2) -> String {
    static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let clip_id = format!(
        "mat2clip-{}",
        NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let b = view.bounds();
    let mut svg = format!(
        "<svg viewBox=\"0 0 {W2} {H2}\" class=\"studio-svg\" xmlns=\"http://www.w3.org/2000/svg\" preserveAspectRatio=\"xMidYMid meet\"><defs><clipPath id=\"{clip_id}\"><rect x=\"0\" y=\"0\" width=\"{W2}\" height=\"{H2}\"/></clipPath></defs><rect width=\"{W2}\" height=\"{H2}\" fill=\"var(--paper)\"/><g clip-path=\"url(#{clip_id})\">"
    );
    // Original cartesian grid.
    let major = super::graph::grid_step_for(92.0 / view.scale);
    let mut grid_path = String::new();
    let mut x = (b.0 / major).floor() * major;
    while x <= b.1 + major * 0.5 {
        let px = view.to_screen(x, 0.0).0.round() + 0.5;
        grid_path.push_str(&format!("M{px:.1} 0V{H2:.1}"));
        x += major;
    }
    let mut y = (b.2 / major).floor() * major;
    while y <= b.3 + major * 0.5 {
        let py = view.to_screen(0.0, y).1.round() + 0.5;
        grid_path.push_str(&format!("M0 {py:.1}H{W2:.1}"));
        y += major;
    }
    svg.push_str(&format!(
        "<path d=\"{grid_path}\" stroke=\"var(--line)\" stroke-width=\"1\" fill=\"none\"/>"
    ));
    // Axes + labels.
    let origin = view.to_screen(0.0, 0.0);
    if origin.1 >= 0.0 && origin.1 <= H2 {
        svg.push_str(&format!(
            "<line x1=\"0\" y1=\"{:.1}\" x2=\"{W2:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>",
            origin.1.round() + 0.5,
            origin.1.round() + 0.5
        ));
    }
    if origin.0 >= 0.0 && origin.0 <= W2 {
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"0\" x2=\"{:.1}\" y2=\"{H2:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>",
            origin.0.round() + 0.5,
            origin.0.round() + 0.5
        ));
    }
    svg.push_str("<g font-family=\"Manrope, system-ui, sans-serif\" font-size=\"11\" font-weight=\"500\" fill=\"var(--muted)\">");
    svg.push_str("<g text-anchor=\"middle\" dominant-baseline=\"hanging\">");
    let mut x = (b.0 / major).floor() * major;
    while x <= b.1 + major * 0.5 {
        if x.abs() >= major * 1e-6 {
            let px = view.to_screen(x, 0.0).0;
            if px >= 20.0 && px <= W2 - 20.0 {
                let ty = if origin.1 >= 0.0 && origin.1 <= H2 {
                    origin.1 + 7.0
                } else if origin.1 > H2 {
                    H2 - 19.0
                } else {
                    7.0
                };
                svg.push_str(&format!(
                    "<text x=\"{px:.1}\" y=\"{ty:.1}\">{}</text>",
                    escape_text(&format_tick_step(x, major))
                ));
            }
        }
        x += major;
    }
    svg.push_str("</g><g text-anchor=\"end\" dominant-baseline=\"middle\">");
    let mut y = (b.2 / major).floor() * major;
    while y <= b.3 + major * 0.5 {
        if y.abs() >= major * 1e-6 {
            let py = view.to_screen(0.0, y).1;
            if py >= 14.0 && py <= H2 - 22.0 {
                let tx = if origin.0 >= 0.0 && origin.0 <= W2 {
                    origin.0 - 8.0
                } else if origin.0 > W2 {
                    W2 - 12.0
                } else {
                    8.0
                };
                svg.push_str(&format!(
                    "<text x=\"{tx:.1}\" y=\"{py:.1}\">{}</text>",
                    escape_text(&format_tick_step(y, major))
                ));
            }
        }
        y += major;
    }
    svg.push_str("</g></g>");

    let m_act = active_matrix2(m, morph);
    let (a, bb, c, d) = (m_act[0], m_act[1], m_act[2], m_act[3]);
    let mul = |x: f64, y: f64| (a * x + bb * y, c * x + d * y);
    // Transformed grid.
    let mut tg = String::new();
    let k_max = 14;
    for k in -k_max..=k_max {
        let kf = k as f64;
        let p = mul(kf, 0.0);
        if let Some((s0, s1)) = clip_line(p, bb, d, b) {
            let p0 = view.to_screen(s0.0, s0.1);
            let p1 = view.to_screen(s1.0, s1.1);
            tg.push_str(&format!("M{:.2} {:.2}L{:.2} {:.2}", p0.0, p0.1, p1.0, p1.1));
        }
        let q = mul(0.0, kf);
        if let Some((s0, s1)) = clip_line(q, a, c, b) {
            let p0 = view.to_screen(s0.0, s0.1);
            let p1 = view.to_screen(s1.0, s1.1);
            tg.push_str(&format!("M{:.2} {:.2}L{:.2} {:.2}", p0.0, p0.1, p1.0, p1.1));
        }
    }
    svg.push_str(&format!(
        "<path d=\"{tg}\" stroke=\"rgba(74,108,250,0.26)\" stroke-width=\"1.15\" fill=\"none\"/>"
    ));
    // Transformed axes.
    let mut axp = String::new();
    if let Some((s0, s1)) = clip_line((0.0, 0.0), a, c, b) {
        let p0 = view.to_screen(s0.0, s0.1);
        let p1 = view.to_screen(s1.0, s1.1);
        axp.push_str(&format!("M{:.2} {:.2}L{:.2} {:.2}", p0.0, p0.1, p1.0, p1.1));
    }
    if let Some((s0, s1)) = clip_line((0.0, 0.0), bb, d, b) {
        let p0 = view.to_screen(s0.0, s0.1);
        let p1 = view.to_screen(s1.0, s1.1);
        axp.push_str(&format!("M{:.2} {:.2}L{:.2} {:.2}", p0.0, p0.1, p1.0, p1.1));
    }
    svg.push_str(&format!(
        "<path d=\"{axp}\" stroke=\"rgba(74,108,250,0.38)\" stroke-width=\"1.6\" fill=\"none\"/>"
    ));

    // Original unit square ghost.
    let ghost: Vec<(f64, f64)> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .iter()
        .map(|&(x, y)| view.to_screen(x, y))
        .collect();
    let ghost_pts = ghost
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    svg.push_str(&format!(
        "<polygon points=\"{ghost_pts}\" fill=\"none\" stroke=\"var(--muted)\" stroke-opacity=\"0.7\" stroke-width=\"1.5\" stroke-dasharray=\"4 5\"/>"
    ));

    // Active unit square.
    let q0 = mul(0.0, 0.0);
    let q1 = mul(1.0, 0.0);
    let q2 = mul(1.0, 1.0);
    let q3 = mul(0.0, 1.0);
    let qs: Vec<(f64, f64)> = [q0, q1, q2, q3]
        .iter()
        .map(|&(x, y)| view.to_screen(x, y))
        .collect();
    let q_pts = qs
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    svg.push_str(&format!(
        "<polygon points=\"{q_pts}\" fill=\"rgba(59,99,246,0.16)\" stroke=\"#3B63F6\" stroke-width=\"2.8\" stroke-linejoin=\"round\"/>"
    ));

    // Basis arrows.
    let arrow = |vx: f64, vy: f64, color: &str| -> String {
        let o = view.to_screen(0.0, 0.0);
        let tip = view.to_screen(vx, vy);
        let dx = tip.0 - o.0;
        let dy = tip.1 - o.1;
        let len = dx.hypot(dy);
        if len < 1.5 {
            return String::new();
        }
        let ux = dx / len;
        let uy = dy / len;
        let head = (len * 0.28).clamp(7.0, 13.0);
        let bx = tip.0 - ux * head;
        let by = tip.1 - uy * head;
        let wing = head * 0.46;
        format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{bx:.1}\" y2=\"{by:.1}\" stroke=\"{color}\" stroke-width=\"3.2\" stroke-linecap=\"round\"/><polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{color}\"/>",
            o.0,
            o.1,
            tip.0,
            tip.1,
            bx - uy * wing,
            by + ux * wing,
            bx + uy * wing,
            by - ux * wing
        )
    };
    svg.push_str(&arrow(a, c, COL_I));
    svg.push_str(&arrow(bb, d, COL_J));

    // Basis labels.
    let tag = |vx: f64, vy: f64, text: &str, color: &str| -> String {
        let o = view.to_screen(0.0, 0.0);
        let tip = view.to_screen(vx, vy);
        if !tip.0.is_finite() || !tip.1.is_finite() {
            return String::new();
        }
        if tip.0 < 14.0 || tip.0 > W2 - 14.0 || tip.1 < 14.0 || tip.1 > H2 - 14.0 {
            return String::new();
        }
        let dx = tip.0 - o.0;
        let dy = tip.1 - o.1;
        let len = dx.hypot(dy).max(1.0);
        let ox = dx / len * 14.0;
        let oy = dy / len * 14.0;
        let tw = text.chars().count() as f64 * 6.7 + 16.0;
        let bh = 22.0;
        let mut x = tip.0 + ox + if dx >= 0.0 { 4.0 } else { -tw - 4.0 };
        let mut y = tip.1 + oy + if dy >= 0.0 { -2.0 } else { -bh + 2.0 };
        x = x.clamp(6.0, (W2 - tw - 6.0).max(6.0));
        y = y.clamp(6.0, (H2 - bh - 6.0).max(6.0));
        format!(
            "<g><rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{tw:.1}\" height=\"{bh:.1}\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.96\" stroke=\"var(--line)\"/><text x=\"{:.1}\" y=\"{:.1}\" font-family=\"'JetBrains Mono', ui-monospace, monospace\" font-size=\"12\" font-weight=\"700\" fill=\"{color}\">{}</text></g>",
            x + 8.0,
            y + bh / 2.0 + 0.5,
            escape_text(text)
        )
    };
    svg.push_str(&tag(a, c, &format!("î′ ({}, {})", fmt2(a), fmt2(c)), COL_I));
    svg.push_str(&tag(
        bb,
        d,
        &format!("ĵ′ ({}, {})", fmt2(bb), fmt2(d)),
        COL_J,
    ));

    // Origin dot.
    let o = view.to_screen(0.0, 0.0);
    svg.push_str(&format!(
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"var(--ink)\"/>",
        o.0, o.1
    ));
    svg.push_str("</g></svg>");
    svg
}

fn escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn format_tick_step(value: f64, step: f64) -> String {
    if value.abs() < step * 1e-6 {
        return "0".into();
    }
    let d = if step >= 1.0 {
        0
    } else {
        (-(step.log10().floor()) - 1.0).clamp(0.0, 4.0) as usize
    };
    format!("{:.*}", d, value).replace('-', "−")
}

const CUBE_VERTS: [[f64; 3]; 8] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 1.0],
    [0.0, 1.0, 1.0],
];
const CUBE_FACES: [[usize; 4]; 6] = [
    [0, 1, 2, 3],
    [4, 5, 6, 7],
    [0, 1, 5, 4],
    [2, 3, 7, 6],
    [1, 2, 6, 5],
    [0, 3, 7, 4],
];
const CUBE_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

fn render_3d_svg(m: &[f64; 9], orbit_state: &OrbitState) -> String {
    let mut orbit = orbit_camera(
        orbit_state.yaw,
        orbit_state.pitch,
        orbit_state.zoom,
        BASE_DISTANCE,
    );
    orbit.target = mathnx_content::gfx3d::math_to_world([0.5, 0.5, 0.5]);
    let cam = orbit.camera();
    let mut svg = format!(
        "<svg viewBox=\"0 0 {W3} {H3}\" class=\"studio-svg\" xmlns=\"http://www.w3.org/2000/svg\" preserveAspectRatio=\"xMidYMid meet\"><rect width=\"{W3}\" height=\"{H3}\" fill=\"var(--paper)\"/>"
    );

    // Ground grid on z = 0.
    let mut ground = String::new();
    for k in -2..=3 {
        let kf = k as f64;
        if let Some((a, b)) = project_segment_math(&orbit, [kf, -2.0, 0.0], [kf, 3.0, 0.0], W3, H3)
        {
            ground.push_str(&format!("M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1));
        }
        if let Some((a, b)) = project_segment_math(&orbit, [-2.0, kf, 0.0], [3.0, kf, 0.0], W3, H3)
        {
            ground.push_str(&format!("M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1));
        }
    }
    svg.push_str(&format!(
        "<path d=\"{ground}\" stroke=\"var(--line)\" stroke-width=\"1\" fill=\"none\"/>"
    ));

    let line3 = |a: [f64; 3], b: [f64; 3]| -> String {
        if let Some((p, q)) = project_segment_math(&orbit, a, b, W3, H3) {
            format!("M{:.1} {:.1}L{:.1} {:.1}", p.0, p.1, q.0, q.1)
        } else {
            String::new()
        }
    };
    // Original axes.
    svg.push_str(&format!(
        "<path d=\"{}\" stroke=\"rgba(255,107,74,0.42)\" stroke-width=\"1.3\" stroke-dasharray=\"4 5\" fill=\"none\"/>",
        line3([0.0, 0.0, 0.0], [2.2, 0.0, 0.0])
    ));
    svg.push_str(&format!(
        "<path d=\"{}\" stroke=\"rgba(14,158,123,0.42)\" stroke-width=\"1.3\" stroke-dasharray=\"4 5\" fill=\"none\"/>",
        line3([0.0, 0.0, 0.0], [0.0, 2.2, 0.0])
    ));
    svg.push_str(&format!(
        "<path d=\"{}\" stroke=\"rgba(59,99,246,0.42)\" stroke-width=\"1.3\" stroke-dasharray=\"4 5\" fill=\"none\"/>",
        line3([0.0, 0.0, 0.0], [0.0, 0.0, 2.2])
    ));
    // Ghost cube.
    let mut ghost = String::new();
    for (a, b) in CUBE_EDGES.iter() {
        ghost.push_str(&line3(CUBE_VERTS[*a], CUBE_VERTS[*b]));
    }
    svg.push_str(&format!(
        "<path d=\"{ghost}\" stroke=\"rgba(120,130,128,0.45)\" stroke-width=\"1.3\" stroke-dasharray=\"4 5\" fill=\"none\"/>"
    ));

    // Transformed cube: depth-sorted faces.
    let tv: Vec<[f64; 3]> = CUBE_VERTS.iter().map(|&v| apply3(m, v)).collect();
    let det = det3(m);
    let mut faces: Vec<(f64, Vec<(f64, f64)>)> = Vec::new();
    for face in CUBE_FACES.iter() {
        let pts3: Vec<[f64; 3]> = face.iter().map(|&i| tv[i]).collect();
        let proj = project_polygon_math(&orbit, &pts3, W3, H3);
        if proj.len() < 3 {
            continue;
        }
        let mut depth_sum = 0.0;
        let mut n = 0.0f64;
        for p in pts3.iter() {
            let c = cam.to_camera(mathnx_content::gfx3d::math_to_world(*p));
            depth_sum += c.z;
            n += 1.0;
        }
        faces.push((depth_sum / n.max(1.0), proj));
    }
    faces.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let face_fill = if det < -1e-9 {
        "rgba(255,107,74,0.12)"
    } else {
        "rgba(59,99,246,0.14)"
    };
    for (_, pts) in faces {
        let pstr = pts
            .iter()
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
        svg.push_str(&format!(
            "<polygon points=\"{pstr}\" fill=\"{face_fill}\" stroke=\"rgba(59,99,246,0.30)\" stroke-width=\"1\"/>"
        ));
    }
    let edge_color = if det < -1e-9 { "#FF6B4A" } else { "#3B63F6" };
    let mut edges = String::new();
    for (a, b) in CUBE_EDGES.iter() {
        edges.push_str(&line3(tv[*a], tv[*b]));
    }
    svg.push_str(&format!(
        "<path d=\"{edges}\" stroke=\"{edge_color}\" stroke-width=\"2.1\" stroke-linecap=\"round\" fill=\"none\"/>"
    ));

    // Basis arrows in 3D.
    let arrow3 = |to: [f64; 3], color: &str, label: String| -> String {
        let Some(o) = project_math(&orbit, [0.0, 0.0, 0.0], W3, H3) else {
            return String::new();
        };
        let Some(t) = project_math(&orbit, to, W3, H3) else {
            return String::new();
        };
        let dx = t.0 - o.0;
        let dy = t.1 - o.1;
        let len = dx.hypot(dy);
        if len < 1.5 {
            return String::new();
        }
        let ux = dx / len;
        let uy = dy / len;
        let head = (len * 0.26).clamp(8.0, 14.0);
        let bx = t.0 - ux * head;
        let by = t.1 - uy * head;
        let wing = head * 0.46;
        let mut out = format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{bx:.1}\" y2=\"{by:.1}\" stroke=\"{color}\" stroke-width=\"3.2\" stroke-linecap=\"round\"/><polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{color}\"/>",
            o.0,
            o.1,
            t.0,
            t.1,
            bx - uy * wing,
            by + ux * wing,
            bx + uy * wing,
            by - ux * wing
        );
        if !label.is_empty() {
            out.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"'JetBrains Mono', ui-monospace, monospace\" font-size=\"11\" font-weight=\"700\" fill=\"{color}\">{}</text>",
                t.0 + ux * 10.0 + 4.0,
                t.1 + uy * 10.0 + 4.0,
                escape_text(&label)
            ));
        }
        out
    };
    let ex = apply3(m, [1.0, 0.0, 0.0]);
    let ey = apply3(m, [0.0, 1.0, 0.0]);
    let ez = apply3(m, [0.0, 0.0, 1.0]);
    svg.push_str(&arrow3(
        ex,
        COL_I,
        format!("î′ ({}, {}, {})", fmt2(ex[0]), fmt2(ex[1]), fmt2(ex[2])),
    ));
    svg.push_str(&arrow3(
        ey,
        COL_J,
        format!("ĵ′ ({}, {}, {})", fmt2(ey[0]), fmt2(ey[1]), fmt2(ey[2])),
    ));
    svg.push_str(&arrow3(
        ez,
        COL_K,
        format!("k̂′ ({}, {}, {})", fmt2(ez[0]), fmt2(ez[1]), fmt2(ez[2])),
    ));

    // Origin dot.
    if let Some(o) = project_math(&orbit, [0.0, 0.0, 0.0], W3, H3) {
        svg.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.2\" fill=\"var(--ink)\" stroke=\"var(--paper)\" stroke-width=\"1.6\"/>",
            o.0, o.1
        ));
    }
    svg.push_str(&format!(
        "<text x=\"16\" y=\"16\" dominant-baseline=\"hanging\" font-family=\"Manrope, system-ui, sans-serif\" font-size=\"11\" font-weight=\"600\" fill=\"var(--muted)\">3D linear map · drag to orbit · scroll to zoom</text></svg>"
    ));
    svg
}

fn read_matrix_cell(raw: &str) -> Option<f64> {
    let v = raw.trim().parse::<f64>().ok()?;
    if v.is_finite() {
        Some(v.clamp(-20.0, 20.0))
    } else {
        None
    }
}

fn matrix_html_for_mode(space_3d: bool, m2: &[f64; 4], m3: &[f64; 9]) -> String {
    if space_3d {
        mat3_html(m3)
    } else {
        mat2_html(m2)
    }
}

fn apply_matrix2(
    mut m2: Signal<[f64; 4]>,
    mut playing: Signal<bool>,
    mut ghost_once: Signal<bool>,
    mut morph: Signal<f64>,
    new_m: [f64; 4],
    from_input: bool,
) {
    let clamped = new_m.map(|v| {
        if v.is_finite() {
            v.clamp(-20.0, 20.0)
        } else {
            0.0
        }
    });
    m2.set(clamped);
    if from_input {
        playing.set(false);
        ghost_once.set(false);
        morph.set(1.0);
    }
}

fn apply_matrix3(mut m3: Signal<[f64; 9]>, new_m: [f64; 9]) {
    let clamped = new_m.map(|v| {
        if v.is_finite() {
            v.clamp(-20.0, 20.0)
        } else {
            0.0
        }
    });
    m3.set(clamped);
}

#[component]
pub fn TransformView() -> Element {
    let ctx = use_context::<AppCtx>();
    let mut space3d = use_signal(|| false);
    let m2 = use_signal(|| DEFAULT_M2);
    let m3 = use_signal(|| DEFAULT_M3);
    let mut morph = use_signal(|| 0.0f64);
    let mut playing = use_signal(|| true);
    let mut ghost_once = use_signal(|| true);
    let mut dir = use_signal(|| 1.0f64);
    let mut view2 = use_signal(View2::fit_home);
    let mut orbit = use_signal(OrbitState::default);
    let mut drag2 = use_signal(|| Option::<Drag2>::None);
    let mut drag_orbit = use_signal(|| Option::<DragOrbit>::None);
    let mut epoch = use_signal(|| 0u64);
    let mut draft2 = use_signal(|| vec![None::<String>; 4]);
    let mut draft3 = use_signal(|| vec![None::<String>; 9]);
    let _ = epoch();

    // Morph animation loop.
    use_future(move || async move {
        loop {
            TimeoutFuture::new(33).await;
            if !playing() || space3d() {
                continue;
            }
            let dt = 0.033f64;
            let mut t = morph();
            let mut d = dir();
            let g = ghost_once();
            t += d * dt * if g { 0.72 } else { 0.55 };
            if t >= 1.0 {
                t = 1.0;
                if g {
                    playing.set(false);
                } else {
                    d = -1.0;
                }
            } else if t <= 0.0 {
                t = 0.0;
                d = 1.0;
            }
            morph.set(t);
            dir.set(d);
        }
    });

    // Keyboard shortcuts.
    let key_guard = use_hook(move || {
        Rc::new(crate::api::listen_keydown(
            move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                    return;
                }
                if crate::api::active_element_is_text_input() {
                    return;
                }
                let key = ev.key();
                if (ev.code() == "Space" || key == "Enter")
                    && super::common::active_element_is_interactive()
                {
                    return;
                }
                if ev.code() == "Space" && !space3d() {
                    ev.prevent_default();
                    if playing() {
                        playing.set(false);
                    } else {
                        ghost_once.set(false);
                        let t = morph();
                        if t >= 1.0 {
                            dir.set(-1.0);
                        } else if t <= 0.0 {
                            dir.set(1.0);
                        }
                        playing.set(true);
                    }
                } else if key == "r" || key == "R" {
                    if space3d() {
                        orbit.set(OrbitState::default());
                    } else {
                        view2.set(View2::fit_home());
                    }
                }
            },
        ))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let space3d_now = space3d();
    let m2_now = m2();
    let m3_now = m3();
    let morph_now = morph();
    let playing_now = playing();
    let view2_now = view2();
    let orbit_now = orbit();
    let drafts2 = draft2();
    let drafts3 = draft3();

    let svg2 = render_2d_svg(&m2_now, morph_now, &view2_now);
    let svg3 = render_3d_svg(&m3_now, &orbit_now);

    // 2D derived readouts.
    let det = det2(&m2_now);
    let tr = trace2(&m2_now);
    let orient = if det > 1e-9 {
        "preserved"
    } else if det < -1e-9 {
        "flipped"
    } else {
        "collapsed"
    };
    let orient_note = if det < -1e-9 {
        "mirror image"
    } else if det > 1e-9 {
        "same handedness"
    } else {
        "squashed flat"
    };
    let disc = tr * tr - 4.0 * det;
    let eig = if disc >= -1e-9 {
        let sq = disc.max(0.0).sqrt();
        let l1 = (tr + sq) / 2.0;
        let l2 = (tr - sq) / 2.0;
        if (l1 - l2).abs() < 1e-7 {
            format!("{} (double)", fmt2(l1))
        } else {
            format!("{}, {}", fmt2(l1), fmt2(l2))
        }
    } else {
        format!("{} ± {}i", fmt2(tr / 2.0), fmt2((-disc).sqrt() / 2.0))
    };
    let det_note = format!("area scale ×{}", fmt2(det.abs()));
    let formula2 = format!(
        "({}, {})",
        linear_expr2(m2_now[0], m2_now[1]),
        linear_expr2(m2_now[2], m2_now[3])
    );
    let active2 = PRESET_2D
        .iter()
        .find(|(_, _, pm, _)| (0..4).all(|i| (pm[i] - m2_now[i]).abs() < 1e-9))
        .map(|(id, _, _, _)| *id);
    let preset_note2 = active2
        .and_then(|id| PRESET_2D.iter().find(|p| p.0 == id))
        .map(|(_, name, _, note)| format!("{name}: {note}"))
        .unwrap_or_else(|| "Custom 2×2 map — edit any entry to inspect it.".into());

    // 3D derived readouts.
    let det3v = det3(&m3_now);
    let tr3 = trace3(&m3_now);
    let orient3 = if det3v > 1e-9 {
        "preserved"
    } else if det3v < -1e-9 {
        "flipped"
    } else {
        "collapsed"
    };
    let orient3_note = if det3v < -1e-9 {
        "mirror image in 3D"
    } else if det3v > 1e-9 {
        "right-handed"
    } else {
        "squashed to a plane/line"
    };
    let formula3 = format!(
        "({}, {}, {})",
        linear_expr3(m3_now[0], m3_now[1], m3_now[2]),
        linear_expr3(m3_now[3], m3_now[4], m3_now[5]),
        linear_expr3(m3_now[6], m3_now[7], m3_now[8])
    );
    let presets3 = preset_3d();
    let active3_note = presets3
        .iter()
        .find(|(_, _, pm, _)| (0..9).all(|i| (pm[i] - m3_now[i]).abs() < 1e-9))
        .map(|(_, name, _, note)| format!("{name}: {note}"))
        .unwrap_or_else(|| {
            "Custom 3×3 map — edit any entry, then drag the 3D view to inspect it.".into()
        });
    let active3_id = presets3
        .iter()
        .find(|(_, _, pm, _)| (0..9).all(|i| (pm[i] - m3_now[i]).abs() < 1e-9))
        .map(|(id, _, _, _)| *id);
    let morph_pct_style = format!("{:.1}%", morph_now * 100.0);
    let play_icon2 = if playing_now {
        icon_svg("pause", 16.0)
    } else {
        icon_svg("play", 16.0)
    };
    let m2_display = mat2_html(&m2_now);
    let m3_display = mat3_html(&m3_now);
    let _ = matrix_html_for_mode(space3d_now, &m2_now, &m3_now);

    let svg2_canvas = svg2.clone();
    let svg3_canvas = svg3.clone();
    let labels2 = ["a", "b", "c", "d"];
    let labels3 = [
        "a11", "a12", "a13", "a21", "a22", "a23", "a31", "a32", "a33",
    ];

    rsx! {
        div { class: "view transform-view",
            aside { class: "transform-panel", aria_label: "Matrix controls",
                header { class: "transform-head",
                    div { class: "eyebrow", "TRANSFORM LAB" }
                    h1 { "Matrices, " em { "made visible." } }
                    p { "Every 2×2 matrix moves the plane; every 3×3 matrix moves space. Change the numbers and watch the grid, cube and basis vectors follow." }
                }
                div { class: "space-switch", role: "tablist", aria_label: "Dimension",
                    button {
                        class: if !space3d_now { "is-active" } else { "" },
                        r#type: "button",
                        role: "tab",
                        aria_selected: if !space3d_now { "true" } else { "false" },
                        onclick: move |_| {
                            space3d.set(false);
                        },
                        "2D plane"
                    }
                    button {
                        class: if space3d_now { "is-active" } else { "" },
                        r#type: "button",
                        role: "tab",
                        aria_selected: if space3d_now { "true" } else { "false" },
                        onclick: move |_| {
                            if space3d() {
                                return;
                            }
                            playing.set(false);
                            space3d.set(true);
                        },
                        "3D space " span { class: "space-new", "3D" }
                    }
                }
                if !space3d_now {
                    div { class: "space-panel", "data-space-panel": "2d",
                        section { class: "matrix-card",
                            div { class: "matrix-card-head",
                                span { class: "mini-label", "Matrix A" }
                                span { class: "mini-hint", "columns = images of î and ĵ" }
                            }
                            div { class: "matrix-input-wrap",
                                span { class: "matrix-input",
                                    span { class: "mat-bracket left" }
                                    span { class: "mat-grid matrix-input-grid matrix-fields", style: "grid-template-columns:repeat(2,auto)",
                                        for (idx, label) in labels2.iter().enumerate() {
                                            {
                                                let idx = idx;
                                                let label = *label;
                                                let value = drafts2
                                                    .get(idx)
                                                    .and_then(|d| d.clone())
                                                    .unwrap_or_else(|| fmt2(m2_now[idx]));
                                                let aria = format!("{label} — row {}, column {}", idx / 2 + 1, idx % 2 + 1);
                                                let input_id = format!("m2-{idx}");
                                                rsx! {
                                                    input {
                                                        id: "{input_id}",
                                                        class: "matrix-cell-input",
                                                        r#type: "number",
                                                        step: "0.25",
                                                        inputmode: "decimal",
                                                        autocomplete: "off",
                                                        aria_label: "{aria}",
                                                        "data-m": "{label}",
                                                        value: "{value}",
                                                        oninput: move |e: FormEvent| {
                                                            let raw = e.value();
                                                            draft2.write()[idx] = Some(raw.clone());
                                                            if let Some(v) = read_matrix_cell(&raw) {
                                                                let mut next = m2();
                                                                next[idx] = v;
                                                                apply_matrix2(m2, playing, ghost_once, morph, next, true);
                                                            }
                                                        },
                                                        onblur: move |_| {
                                                            draft2.write()[idx] = None;
                                                            let value = fmt2(m2().get(idx).copied().unwrap_or(0.0));
                                                            super::common::set_dom_input_value(&format!("m2-{idx}"), &value);
                                                            epoch.set(epoch().wrapping_add(1));
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    span { class: "mat-bracket right" }
                                }
                            }
                            div { class: "matrix-display-row",
                                span { class: "mini-label", "A =" }
                                span { class: "tex-inline", dangerous_inner_html: "{m2_display}" }
                            }
                            div { class: "basis-readout",
                                span { class: "basis-chip i", i {} "î′ = (" b { "{fmt2(m2_now[0])}" } ", " b { "{fmt2(m2_now[2])}" } ")" }
                                span { class: "basis-chip j", i {} "ĵ′ = (" b { "{fmt2(m2_now[1])}" } ", " b { "{fmt2(m2_now[3])}" } ")" }
                            }
                        }
                        section { class: "transform-block",
                            div { class: "block-head",
                                span { class: "mini-label", "Morph from identity" }
                                span { class: "mini-value", "{(morph_now * 100.0).round() as i64}%" }
                            }
                            input {
                                class: "morph-range",
                                r#type: "range",
                                min: "0",
                                max: "1",
                                step: "0.005",
                                value: "{morph_now}",
                                style: "--pct:{morph_pct_style};",
                                aria_label: "Morph between identity and matrix A",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f64>() {
                                        playing.set(false);
                                        ghost_once.set(false);
                                        morph.set(v.clamp(0.0, 1.0));
                                    }
                                },
                            }
                            div { class: "morph-foot", span { "I" } span { "A" } }
                        }
                        section { class: "transform-block",
                            div { class: "block-head",
                                span { class: "mini-label", "Quick maps" }
                                span { class: "mini-hint", "click to load" }
                            }
                            div { class: "matrix-presets",
                                for (id, name, pm, note) in PRESET_2D.iter() {
                                    {
                                        let active = active2 == Some(*id);
                                        let pm = *pm;
                                        let name = *name;
                                        let note = *note;
                                        rsx! {
                                            button {
                                                class: if active { "matrix-preset is-active" } else { "matrix-preset" },
                                                r#type: "button",
                                                title: "{note}",
                                                onclick: move |_| {
                                                    draft2.set(vec![None::<String>; 4]);
                                                    apply_matrix2(m2, playing, ghost_once, morph, pm, true);
                                                    playing.set(false);
                                                    ghost_once.set(false);
                                                    morph.set(0.0);
                                                    ghost_once.set(true);
                                                    dir.set(1.0);
                                                    playing.set(true);
                                                    ctx.notify(format!("{name}: {note}"));
                                                },
                                                span { "{name}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        section { class: "stats-grid", aria_label: "Matrix properties",
                            div { class: "stat-box",
                                span { class: "stat-label", "determinant" }
                                strong { "{fmt2(det)}" }
                                small { "{det_note}" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "trace" }
                                strong { "{fmt2(tr)}" }
                                small { "sum of diagonal" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "orientation" }
                                strong { "data-state": "{orient}", "{orient}" }
                                small { "{orient_note}" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "eigenvalues" }
                                strong { class: "stat-eig", "{eig}" }
                                small { "real or complex" }
                            }
                        }
                        div { class: "formula-strip",
                            span { "T(x, y) =" }
                            " {formula2}"
                        }
                        div { class: "preset-note", "{preset_note2}" }
                        button {
                            class: "btn btn-primary btn-block",
                            r#type: "button",
                            onclick: move |_| ctx.navigate("#/practice/matrix"),
                            span { dangerous_inner_html: "{icon_svg(\"target\", 17.0)}" }
                            "Practice in Matrix Forge "
                            span { dangerous_inner_html: "{icon_svg(\"arrowRight\", 16.0)}" }
                        }
                    }
                } else {
                    div { class: "space-panel", "data-space-panel": "3d",
                        section { class: "matrix-card",
                            div { class: "matrix-card-head",
                                span { class: "mini-label", "Matrix A · 3 × 3" }
                                span { class: "mini-hint", "columns = images of î, ĵ, k̂" }
                            }
                            div { class: "matrix-input-wrap",
                                span { class: "matrix-input is-3x3",
                                    span { class: "mat-bracket left" }
                                    span { class: "mat-grid matrix-input-grid matrix-fields matrix3-fields", style: "grid-template-columns:repeat(3,auto)",
                                        for (idx, label) in labels3.iter().enumerate() {
                                            {
                                                let idx = idx;
                                                let _label = *label;
                                                let value = drafts3
                                                    .get(idx)
                                                    .and_then(|d| d.clone())
                                                    .unwrap_or_else(|| fmt2(m3_now[idx]));
                                                let aria = format!("row {} column {} of the 3D matrix", idx / 3 + 1, idx % 3 + 1);
                                                let input_id = format!("m3-{idx}");
                                                rsx! {
                                                    input {
                                                        id: "{input_id}",
                                                        class: "matrix-cell-input",
                                                        r#type: "number",
                                                        step: "0.25",
                                                        inputmode: "decimal",
                                                        autocomplete: "off",
                                                        aria_label: "{aria}",
                                                        "data-m3": "{idx}",
                                                        value: "{value}",
                                                        oninput: move |e: FormEvent| {
                                                            let raw = e.value();
                                                            draft3.write()[idx] = Some(raw.clone());
                                                            if let Some(v) = read_matrix_cell(&raw) {
                                                                let mut next = m3();
                                                                next[idx] = v;
                                                                apply_matrix3(m3, next);
                                                            }
                                                        },
                                                        onblur: move |_| {
                                                            draft3.write()[idx] = None;
                                                            let value = fmt2(m3().get(idx).copied().unwrap_or(0.0));
                                                            super::common::set_dom_input_value(&format!("m3-{idx}"), &value);
                                                            epoch.set(epoch().wrapping_add(1));
                                                        },
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    span { class: "mat-bracket right" }
                                }
                            }
                            div { class: "matrix-display-row",
                                span { class: "mini-label", "A =" }
                                span { class: "tex-inline", dangerous_inner_html: "{m3_display}" }
                            }
                            div { class: "basis-readout",
                                span { class: "basis-chip i", i {} "î′ = (" b { "{fmt2(m3_now[0])}" } ", " b { "{fmt2(m3_now[3])}" } ", " b { "{fmt2(m3_now[6])}" } ")" }
                                span { class: "basis-chip j", i {} "ĵ′ = (" b { "{fmt2(m3_now[1])}" } ", " b { "{fmt2(m3_now[4])}" } ", " b { "{fmt2(m3_now[7])}" } ")" }
                                span { class: "basis-chip z", i {} "k̂′ = (" b { "{fmt2(m3_now[2])}" } ", " b { "{fmt2(m3_now[5])}" } ", " b { "{fmt2(m3_now[8])}" } ")" }
                            }
                        }
                        section { class: "transform-block",
                            div { class: "block-head",
                                span { class: "mini-label", "3D maps & examples" }
                                span { class: "mini-hint", "click to load" }
                            }
                            div { class: "matrix-presets matrix3-presets",
                                for (id, name, pm, note) in presets3.iter() {
                                    {
                                        let id = *id;
                                        let name = *name;
                                        let pm = *pm;
                                        let note = *note;
                                        let active = active3_id == Some(id);
                                        rsx! {
                                            button {
                                                class: if active { "matrix-preset is-active" } else { "matrix-preset" },
                                                r#type: "button",
                                                title: "{note}",
                                                "data-preset3": "{id}",
                                                onclick: move |_| {
                                                    draft3.set(vec![None::<String>; 9]);
                                                    apply_matrix3(m3, pm);
                                                    ctx.notify(format!("{name}: {note}"));
                                                },
                                                span { "{name}" }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "preset-note", id: "preset3-note", "{active3_note}" }
                        }
                        section { class: "stats-grid", aria_label: "3D matrix properties",
                            div { class: "stat-box",
                                span { class: "stat-label", "determinant" }
                                strong { "{fmt2(det3v)}" }
                                small { "signed volume ×{fmt2(det3v)}" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "trace" }
                                strong { "{fmt2(tr3)}" }
                                small { "sum of diagonal" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "orientation" }
                                strong { "data-state": "{orient3}", "{orient3}" }
                                small { "{orient3_note}" }
                            }
                            div { class: "stat-box",
                                span { class: "stat-label", "volume scale" }
                                strong { "{fmt2(det3v.abs())}" }
                                small { "|det A| · unit cube" }
                            }
                        }
                        div { class: "formula-strip", id: "formula3-strip",
                            span { "T(x, y, z) =" }
                            " {formula3}"
                        }
                        div { class: "transform-3d-note",
                            strong { "Example maps." }
                            " A 3×3 matrix sends (x, y, z) to three linear combinations. Try a rotation, a shear, an axis stretch, a reflection (negative determinant) or a projection (zero determinant). Drag the 3D view to orbit the cube and axes."
                        }
                    }
                }
            }

            if !space3d_now {
                section { class: "canvas-panel matrix-panel matrix2-panel", aria_label: "Matrix transformation canvas",
                    div {
                        class: "canvas-host",
                        id: "matrix-canvas-wrap",
                        onpointerdown: move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "matrix-canvas-wrap", W2, H2) else { return; };
                            let v = view2();
                            drag2.set(Some(Drag2::Pan {
                                start_px: (sx, sy),
                                cx: v.cx,
                                cy: v.cy,
                            }));
                        },
                        onpointermove: move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "matrix-canvas-wrap", W2, H2) else { return; };
                            if let Some(Drag2::Pan { start_px, cx, cy }) = drag2() {
                                let dx = sx - start_px.0;
                                let dy = sy - start_px.1;
                                let mut v = view2();
                                v.cx = cx - dx / v.scale;
                                v.cy = cy + dy / v.scale;
                                view2.set(v);
                            }
                        },
                        onpointerup: move |_| drag2.set(None),
                        onpointerleave: move |_| drag2.set(None),
                        onwheel: move |e: WheelEvent| {
                            e.prevent_default();
                            let Some((sx, sy)) = local_view_coords(&*e.data, "matrix-canvas-wrap", W2, H2) else { return; };
                            let dy = wheel_delta_y(&e).clamp(-240.0, 240.0);
                            let factor = (-dy * 0.0016).exp();
                            let mut v = view2();
                            v.zoom_at(factor, sx, sy);
                            view2.set(v);
                        },
                        div { class: "canvas-svg-host", dangerous_inner_html: "{svg2_canvas}" }
                    }
                    div { class: "canvas-overlay-top",
                        div { class: "legend-pills",
                            span { class: "legend-pill", i { class: "sw square" } "unit square" }
                            span { class: "legend-pill", i { class: "sw ghost" } "original square" }
                            span { class: "legend-pill", i { class: "sw i" } "î′ image" }
                            span { class: "legend-pill", i { class: "sw j" } "ĵ′ image" }
                        }
                        div { class: "canvas-tools",
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Zoom in",
                                onclick: move |_| {
                                    let mut v = view2();
                                    v.zoom_at(1.25, W2 / 2.0, H2 / 2.0);
                                    view2.set(v);
                                },
                                span { dangerous_inner_html: "{icon_svg(\"plus\", 17.0)}" }
                            }
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Zoom out",
                                onclick: move |_| {
                                    let mut v = view2();
                                    v.zoom_at(0.8, W2 / 2.0, H2 / 2.0);
                                    view2.set(v);
                                },
                                span { dangerous_inner_html: "{icon_svg(\"minus\", 17.0)}" }
                            }
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Reset view (R)",
                                onclick: move |_| view2.set(View2::fit_home()),
                                span { dangerous_inner_html: "{icon_svg(\"reset\", 16.0)}" }
                            }
                        }
                    }
                    div { class: "canvas-dock",
                        div { class: "cursor-readout transform-eq", "T(x, y) = (1 − t)·I + t·A" }
                        div {
                            class: if playing_now { "transport is-playing" } else { "transport" },
                            button {
                                class: "transport-btn",
                                r#type: "button",
                                title: "Play / pause morph (Space)",
                                onclick: move |_| {
                                    if playing() {
                                        playing.set(false);
                                    } else {
                                        ghost_once.set(false);
                                        let t = morph();
                                        if t >= 1.0 {
                                            dir.set(-1.0);
                                        } else if t <= 0.0 {
                                            dir.set(1.0);
                                        }
                                        playing.set(true);
                                    }
                                },
                                span { dangerous_inner_html: "{play_icon2}" }
                            }
                            span { class: "transport-label",
                                if playing_now { "Morphing" } else { "Play morph" }
                            }
                        }
                        div { class: "scale-readout", "drag to pan · scroll to zoom" }
                    }
                }
            } else {
                section { class: "canvas-panel matrix-panel matrix3-panel", id: "matrix3-panel", aria_label: "3D matrix transformation canvas",
                    div {
                        class: "canvas-host",
                        id: "matrix3-canvas-wrap",
                        onpointerdown: move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "matrix3-canvas-wrap", W3, H3) else { return; };
                            let o = orbit();
                            drag_orbit.set(Some(DragOrbit {
                                start_px: (sx, sy),
                                yaw: o.yaw,
                                pitch: o.pitch,
                            }));
                        },
                        onpointermove: move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "matrix3-canvas-wrap", W3, H3) else { return; };
                            if let Some(d) = drag_orbit() {
                                let mut o = orbit();
                                o.yaw = d.yaw - (sx - d.start_px.0) * 0.008;
                                o.pitch = (d.pitch + (sy - d.start_px.1) * 0.006).clamp(-0.12, 1.25);
                                orbit.set(o);
                            }
                        },
                        onpointerup: move |_| drag_orbit.set(None),
                        onpointerleave: move |_| drag_orbit.set(None),
                        onwheel: move |e: WheelEvent| {
                            e.prevent_default();
                            let dy = wheel_delta_y(&e).clamp(-240.0, 240.0);
                            let factor = (-dy * 0.0016).exp();
                            let mut o = orbit();
                            o.zoom = (o.zoom * factor).clamp(0.5, 2.5);
                            orbit.set(o);
                        },
                        div { class: "canvas-svg-host", dangerous_inner_html: "{svg3_canvas}" }
                    }
                    div { class: "canvas-overlay-top",
                        div { class: "legend-pills",
                            span { class: "legend-pill", i { class: "sw square" } "transformed cube" }
                            span { class: "legend-pill", i { class: "sw ghost" } "original cube" }
                            span { class: "legend-pill", i { class: "sw i" } "î′ image" }
                            span { class: "legend-pill", i { class: "sw j" } "ĵ′ image" }
                            span { class: "legend-pill", i { class: "sw k" } "k̂′ image" }
                        }
                        div { class: "canvas-tools",
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Zoom in",
                                onclick: move |_| {
                                    let mut o = orbit();
                                    o.zoom = (o.zoom * 1.2).clamp(0.5, 2.5);
                                    orbit.set(o);
                                },
                                span { dangerous_inner_html: "{icon_svg(\"plus\", 17.0)}" }
                            }
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Zoom out",
                                onclick: move |_| {
                                    let mut o = orbit();
                                    o.zoom = (o.zoom * 0.84).clamp(0.5, 2.5);
                                    orbit.set(o);
                                },
                                span { dangerous_inner_html: "{icon_svg(\"minus\", 17.0)}" }
                            }
                            button {
                                class: "tool-btn",
                                r#type: "button",
                                title: "Reset 3D view",
                                onclick: move |_| orbit.set(OrbitState::default()),
                                span { dangerous_inner_html: "{icon_svg(\"reset\", 16.0)}" }
                            }
                        }
                    }
                    div { class: "canvas-dock",
                        div { class: "cursor-readout transform-eq", id: "transform3-eq", "T(x, y, z) = {formula3}" }
                        div { class: "scale-readout wide", "drag to orbit · scroll to zoom" }
                    }
                }
            }
        }
    }
}
