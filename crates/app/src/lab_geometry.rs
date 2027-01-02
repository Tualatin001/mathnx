//! Geometry Lab — triangle centres with draggable vertices, section formula
//! segment, draggable conics with directrix and a 3D plane normal form.

use super::{c3, clamp, cm, fmt, pointer_client, svg_shell, view_point, LabAnimFold};
use dioxus::prelude::*;
use mathnx_content::lab_math::{
    conic_features, conic_scale_for, normalize_conic, plane_data, plane_equation, section_point,
    solve_triangle, vadd3, vlen3, vscale3, ConicKind, ConicParams, PlaneData, TriangleSolution,
};
use mathnx_content::labs::LabTask;
use std::fmt::Write as _;

const W: f64 = 720.0;
const H: f64 = 480.0;
const TV_OX: f64 = 90.0;
const TV_OY: f64 = 430.0;
const TV_UNIT: f64 = 36.0;
const SV_OX: f64 = 90.0;
const SV_OY: f64 = 420.0;
const SV_UNIT: f64 = 44.0;
const CV_CX: f64 = 360.0;
const CV_CY: f64 = 240.0;
const PC_CX: f64 = 360.0;
const PC_CY: f64 = 250.0;

#[derive(Clone, Debug, PartialEq)]
struct TriangleState {
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    circum: bool,
    incircle: bool,
    medians: bool,
    bisectors: bool,
    altitudes: bool,
    euler: bool,
}

impl Default for TriangleState {
    fn default() -> Self {
        Self {
            a: [1.5, 1.0],
            b: [12.5, 1.0],
            c: [5.5, 8.0],
            circum: true,
            incircle: true,
            medians: true,
            bisectors: false,
            altitudes: false,
            euler: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct SegmentState {
    a: [f64; 2],
    b: [f64; 2],
    m: i32,
    n: i32,
}

impl Default for SegmentState {
    fn default() -> Self {
        Self {
            a: [2.0, 2.5],
            b: [10.0, 5.0],
            m: 2,
            n: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct PlaneState {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    yaw: f64,
    pitch: f64,
}

impl Default for PlaneState {
    fn default() -> Self {
        Self {
            a: 2.0,
            b: -3.0,
            c: 6.0,
            d: 14.0,
            yaw: 0.65,
            pitch: 0.38,
        }
    }
}

fn tri_px(p: [f64; 2]) -> (f64, f64) {
    (TV_OX + p[0] * TV_UNIT, TV_OY - p[1] * TV_UNIT)
}
fn seg_px(p: [f64; 2]) -> (f64, f64) {
    (SV_OX + p[0] * SV_UNIT, SV_OY - p[1] * SV_UNIT)
}
fn con_px(p: (f64, f64), scale: f64) -> (f64, f64) {
    (CV_CX + p.0 * scale, CV_CY - p.1 * scale)
}

fn cartesian_grid(ox: f64, oy: f64, unit: f64, x_max: i32, y_max: i32) -> String {
    let mut g = String::new();
    for x in 0..=x_max {
        let px = ox + x as f64 * unit;
        if px < 8.0 || px > W - 8.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"{px:.1}\" y1=\"8\" x2=\"{px:.1}\" y2=\"{:.1}\" class=\"lab-svg-grid\"/>",
            H - 8.0
        );
        if x % 2 == 0 {
            let _ = write!(
                g,
                "<text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-tick\">{x}</text>",
                H - 10.0
            );
        }
    }
    for y in 0..=y_max {
        let py = oy - y as f64 * unit;
        if py < 8.0 || py > H - 8.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"8\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" class=\"lab-svg-grid\"/>",
            W - 8.0
        );
        if y > 0 && y % 2 == 0 {
            let _ = write!(
                g,
                "<text x=\"24\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-tick\">{y}</text>",
                py + 4.0
            );
        }
    }
    let _ = write!(
        g,
        "<line x1=\"8\" y1=\"{oy}\" x2=\"{:.1}\" y2=\"{oy}\" class=\"lab-svg-axis\"/><line x1=\"{ox}\" y1=\"8\" x2=\"{ox}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">x</text><text x=\"{:.1}\" y=\"24\" class=\"lab-svg-tick\">y</text>",
        W - 8.0,
        H - 8.0,
        W - 22.0,
        oy - 8.0,
        ox + 9.0
    );
    g
}

fn conic_grid(scale: f64) -> String {
    let mut g = String::new();
    let x_max = (CV_CX / scale).ceil() as i32;
    let x_min = -(((W - CV_CX) / scale).ceil() as i32);
    for x in x_min..=x_max {
        let px = CV_CX + x as f64 * scale;
        if px < 6.0 || px > W - 6.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"{px:.1}\" y1=\"8\" x2=\"{px:.1}\" y2=\"{:.1}\" class=\"lab-svg-grid\"/>",
            H - 8.0
        );
        if x != 0 && x % 2 == 0 {
            let label = if x < 0 {
                format!("−{}", -x)
            } else {
                x.to_string()
            };
            let _ = write!(
                g,
                "<text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-tick\">{label}</text>",
                H - 10.0
            );
        }
    }
    let y_max = (CV_CY / scale).ceil() as i32;
    let y_min = -(((H - CV_CY) / scale).ceil() as i32);
    for y in y_min..=y_max {
        let py = CV_CY - y as f64 * scale;
        if py < 6.0 || py > H - 6.0 {
            continue;
        }
        let _ = write!(
            g,
            "<line x1=\"8\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" class=\"lab-svg-grid\"/>",
            W - 8.0
        );
        if y != 0 && y % 2 == 0 {
            let label = if y < 0 {
                format!("−{}", -y)
            } else {
                y.to_string()
            };
            let _ = write!(
                g,
                "<text x=\"24\" y=\"{:.1}\" text-anchor=\"middle\" class=\"lab-svg-tick\">{label}</text>",
                py + 4.0
            );
        }
    }
    let _ = write!(
        g,
        "<line x1=\"8\" y1=\"{CV_CY}\" x2=\"{:.1}\" y2=\"{CV_CY}\" class=\"lab-svg-axis\"/><line x1=\"{CV_CX}\" y1=\"8\" x2=\"{CV_CX}\" y2=\"{:.1}\" class=\"lab-svg-axis\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-tick\">x</text><text x=\"{:.1}\" y=\"24\" class=\"lab-svg-tick\">y</text>",
        W - 8.0,
        H - 8.0,
        W - 22.0,
        CV_CY - 8.0,
        CV_CX + 9.0
    );
    g
}

fn render_triangle_svg(ts: &TriangleState) -> String {
    let a = (ts.a[0], ts.a[1]);
    let b = (ts.b[0], ts.b[1]);
    let c = (ts.c[0], ts.c[1]);
    let s = solve_triangle(a, b, c);
    let mut g = cartesian_grid(TV_OX, TV_OY, TV_UNIT, 15, 10);
    if ts.circum {
        if let Some(o) = s.circumcenter {
            let po = tri_px([o.0, o.1]);
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"rgba(122,84,232,.05)\" stroke=\"#7A54E8\" stroke-width=\"1.8\" stroke-dasharray=\"6 5\" opacity=\".85\"/>",
                po.0,
                po.1,
                s.circumradius * TV_UNIT
            );
        }
    }
    if let Some(i) = s.incenter {
        let pi = tri_px([i.0, i.1]);
        if ts.incircle {
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"rgba(14,158,123,.12)\" stroke=\"#0E9E7B\" stroke-width=\"2\"/>",
                pi.0,
                pi.1,
                s.inradius * TV_UNIT
            );
        }
    }
    if ts.euler {
        if let (Some(o), Some(h)) = (s.circumcenter, s.orthocenter) {
            let po = tri_px([o.0, o.1]);
            let ph = tri_px([h.0, h.1]);
            let pg = tri_px([s.centroid.0, s.centroid.1]);
            let _ = write!(
                g,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#D6820B\" stroke-width=\"1.8\" stroke-dasharray=\"7 5\"/><line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#D6820B\" stroke-width=\"1.4\" stroke-dasharray=\"2 3\"/>",
                po.0, po.1, ph.0, ph.1, po.0, po.1, pg.0, pg.1
            );
        }
    }
    let seg = |p: (f64, f64), q: (f64, f64), color: &str, width: f64, dash: &str| -> String {
        let pa = tri_px([p.0, p.1]);
        let pb = tri_px([q.0, q.1]);
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(" stroke-dasharray=\"{dash}\"")
        };
        format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{dash_attr}/>",
            pa.0, pa.1, pb.0, pb.1
        )
    };
    if ts.medians {
        g.push_str(&seg(a, s.midpoint_bc, "#3B63F6", 1.6, "4 4"));
        g.push_str(&seg(b, s.midpoint_ca, "#3B63F6", 1.6, "4 4"));
        g.push_str(&seg(c, s.midpoint_ab, "#3B63F6", 1.6, "4 4"));
    }
    if ts.bisectors {
        if let (Some(da), Some(db), Some(dc)) = (s.bisector_a, s.bisector_b, s.bisector_c) {
            g.push_str(&seg(a, da, "#0E9E7B", 1.8, "6 4"));
            g.push_str(&seg(b, db, "#0E9E7B", 1.4, "3 4"));
            g.push_str(&seg(c, dc, "#0E9E7B", 1.4, "3 4"));
        }
    }
    if ts.altitudes {
        g.push_str(&seg(a, s.alt_foot_a, "#FF6B4A", 1.6, "5 4"));
        g.push_str(&seg(b, s.alt_foot_b, "#FF6B4A", 1.4, "5 4"));
        g.push_str(&seg(c, s.alt_foot_c, "#FF6B4A", 1.4, "5 4"));
    }
    let pa = tri_px(ts.a);
    let pb = tri_px(ts.b);
    let pc = tri_px(ts.c);
    let _ = write!(
        g,
        "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"rgba(14,158,123,.13)\" stroke=\"#0E9E7B\" stroke-width=\"2.6\" stroke-linejoin=\"round\"/>",
        pa.0, pa.1, pb.0, pb.1, pc.0, pc.1
    );
    let mid = |p: (f64, f64), q: (f64, f64)| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
    let s_bc = tri_px([mid(b, c).0, mid(b, c).1]);
    let s_ca = tri_px([mid(c, a).0, mid(c, a).1]);
    let s_ab = tri_px([mid(a, b).0, mid(a, b).1]);
    let side_label = |pos: (f64, f64), text: &str, dx: f64, dy: f64| -> String {
        format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"geo-side-label\">{text}</text>",
            pos.0 + dx,
            pos.1 + dy
        )
    };
    g.push_str(&side_label(s_bc, &format!("a = {}", fmt(s.a, 2)), 0.0, 0.0));
    g.push_str(&side_label(s_ca, &format!("b = {}", fmt(s.b, 2)), 0.0, 0.0));
    g.push_str(&side_label(
        s_ab,
        &format!("c = {}", fmt(s.c, 2)),
        0.0,
        -8.0,
    ));
    let mark = |p: [f64; 2], color: &str, label: &str, r: f64, dx: f64, dy: f64| -> String {
        let q = tri_px(p);
        format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r}\" fill=\"{color}\" stroke=\"var(--panel)\" stroke-width=\"2.2\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"geo-point-label\" style=\"fill:{color}\">{label}</text>",
            q.0,
            q.1,
            q.0 + dx,
            q.1 + dy
        )
    };
    if ts.circum {
        if let Some(o) = s.circumcenter {
            g.push_str(&mark([o.0, o.1], "#7A54E8", "O", 5.5, 10.0, -8.0));
        }
    }
    if ts.euler {
        if let Some(h) = s.orthocenter {
            g.push_str(&mark([h.0, h.1], "#FF6B4A", "H", 5.5, 10.0, 16.0));
        }
    }
    if ts.incircle {
        if let Some(i) = s.incenter {
            g.push_str(&mark([i.0, i.1], "#0E9E7B", "I", 5.5, 10.0, 14.0));
        }
    }
    if ts.medians || ts.euler {
        g.push_str(&mark(
            [s.centroid.0, s.centroid.1],
            "#3B63F6",
            "G",
            5.5,
            10.0,
            4.0,
        ));
    }
    g.push_str(&mark(ts.a, "#1A2521", "A", 7.0, -18.0, 16.0));
    g.push_str(&mark(ts.b, "#1A2521", "B", 7.0, 8.0, 16.0));
    g.push_str(&mark(ts.c, "#1A2521", "C", 7.0, 8.0, -10.0));
    // draggable vertex hit circles (invisible larger targets)
    for (label, p) in [("A", ts.a), ("B", ts.b), ("C", ts.c)] {
        let q = tri_px(p);
        let _ = write!(
            g,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"20\" fill=\"transparent\" data-handle=\"tri-{label}\" style=\"cursor:grab\"/>",
            q.0, q.1
        );
    }
    if s.degenerate {
        g.push_str("<rect x=\"180\" y=\"20\" width=\"360\" height=\"34\" rx=\"10\" fill=\"var(--amber-soft)\" stroke=\"var(--amber)\"/><text x=\"360\" y=\"42\" text-anchor=\"middle\" class=\"lab-svg-small\" style=\"fill:var(--amber);font-weight:800\">A, B and C are collinear — centres are undefined.</text>");
    }
    g.push_str(
        "<text x=\"20\" y=\"28\" class=\"lab-svg-small muted\">Drag A, B or C · snap 0.5</text>",
    );
    g
}

fn render_segment_svg(ss: &SegmentState) -> String {
    let mut g = cartesian_grid(SV_OX, SV_OY, SV_UNIT, 12, 8);
    let a = (ss.a[0], ss.a[1]);
    let b = (ss.b[0], ss.b[1]);
    let m = ss.m as f64;
    let n = ss.n as f64;
    let p = section_point(a, b, m, n);
    let pa = seg_px(ss.a);
    let pb = seg_px(ss.b);
    let pp = seg_px([p.0, p.1]);
    let mid_ab = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let pm = seg_px([mid_ab.0, mid_ab.1]);
    let ap_len = ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
    let pb_len = ((b.0 - p.0).powi(2) + (b.1 - p.1).powi(2)).sqrt();
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--ink)\" stroke-width=\"2\" stroke-dasharray=\"5 5\" opacity=\".35\"/>",
        pa.0, pa.1, pb.0, pb.1
    );
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#FF6B4A\" stroke-width=\"4.4\" stroke-linecap=\"round\"/><line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#3B63F6\" stroke-width=\"4.4\" stroke-linecap=\"round\"/><line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#7A54E8\" stroke-width=\"1.5\" stroke-dasharray=\"3 4\" opacity=\".8\"/>",
        pa.0, pa.1, pp.0, pp.1, pp.0, pp.1, pb.0, pb.1, pp.0, pp.1, pm.0, pm.1
    );
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{SV_OY}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\" stroke-dasharray=\"3 4\"/><line x1=\"{SV_OX}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.2\" stroke-dasharray=\"3 4\"/>",
        pp.0, pp.1, pp.0, pp.1, pp.0, pp.1
    );
    let mark = |pos: (f64, f64), color: &str, label: &str, dx: f64, dy: f64| -> String {
        format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6.5\" fill=\"{color}\" stroke=\"var(--panel)\" stroke-width=\"2.2\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"geo-point-label\" style=\"fill:{color}\">{label}</text>",
            pos.0,
            pos.1,
            pos.0 + dx,
            pos.1 + dy
        )
    };
    let _ = write!(
        g,
        "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"var(--panel)\" stroke=\"#7A54E8\" stroke-width=\"2\"/>",
        pm.0, pm.1
    );
    g.push_str(&mark(pa, "#FF6B4A", &format!("A {}", cm(a)), -6.0, 20.0));
    g.push_str(&mark(pb, "#3B63F6", &format!("B {}", cm(b)), -20.0, 20.0));
    g.push_str(&mark(
        pp,
        "#D6820B",
        &format!("P {} ({} : {})", cm(p), ss.m, ss.n),
        10.0,
        -12.0,
    ));
    let mid_ap = ((pa.0 + pp.0) / 2.0, (pa.1 + pp.1) / 2.0);
    let mid_pb = ((pp.0 + pb.0) / 2.0, (pp.1 + pb.1) / 2.0);
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"geo-side-label\" style=\"fill:#FF6B4A\">AP = {}</text><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"geo-side-label\" style=\"fill:#3B63F6\">PB = {}</text>",
        mid_ap.0,
        mid_ap.1 - 10.0,
        fmt(ap_len, 2),
        mid_pb.0,
        mid_pb.1 - 10.0,
        fmt(pb_len, 2)
    );
    // invisible drag handles
    for (label, pos) in [("A", pa), ("B", pb), ("P", pp)] {
        let _ = write!(
            g,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"22\" fill=\"transparent\" data-handle=\"seg-{label}\" style=\"cursor:grab\"/>",
            pos.0, pos.1
        );
    }
    g.push_str("<text x=\"20\" y=\"28\" class=\"lab-svg-small muted\">Drag A or B · snap 0.25 · P follows the ratio</text>");
    g
}

#[derive(Clone, Debug)]
struct ConicMarker {
    p: (f64, f64),
    color: &'static str,
    label: String,
    drag: Option<&'static str>,
}

#[allow(dead_code)]
struct ConicRender {
    kind: ConicKind,
    equation: String,
    center: String,
    foci: String,
    extra: String,
    note: String,
    paths: Vec<Vec<(f64, f64)>>,
    markers: Vec<ConicMarker>,
    lines: Vec<((f64, f64), (f64, f64), &'static str)>,
    chips: Vec<String>,
    params: ConicParams,
    scale: f64,
}

fn shifted_x(h: f64, lead: &str) -> String {
    if h.abs() < 1e-9 {
        format!("{lead}²")
    } else {
        format!(
            "({lead} {} {})²",
            if h > 0.0 { "−" } else { "+" },
            fmt(h.abs(), 2)
        )
    }
}
fn shifted_y(k: f64, lead: &str) -> String {
    if k.abs() < 1e-9 {
        format!("{lead}²")
    } else {
        format!(
            "({lead} {} {})²",
            if k > 0.0 { "−" } else { "+" },
            fmt(k.abs(), 2)
        )
    }
}
fn shift_linear(h: f64, lead: &str) -> String {
    if h.abs() < 1e-9 {
        lead.to_string()
    } else {
        format!(
            "({lead} {} {})",
            if h > 0.0 { "−" } else { "+" },
            fmt(h.abs(), 2)
        )
    }
}

fn conic_render(p: ConicParams) -> ConicRender {
    let p = normalize_conic(p);
    let scale = conic_scale_for(p.kind, p.a, p.b);
    let f = conic_features(&p);
    let (h, k) = (p.h, p.k);
    let at = |q: (f64, f64)| (q.0 + h, q.1 + k);
    let mut paths: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut markers: Vec<ConicMarker> = Vec::new();
    let mut lines: Vec<((f64, f64), (f64, f64), &'static str)> = Vec::new();
    let mut chips: Vec<String> = Vec::new();
    let equation: String;
    let center: String;
    let foci: String;
    let extra: String;
    let note: String;
    match p.kind {
        ConicKind::Circle => {
            let r = p.a;
            equation = format!(
                "{} + {} = {}",
                shifted_x(h, "x"),
                shifted_y(k, "y"),
                fmt(r * r, 2)
            );
            center = cm((h, k));
            foci = "centre only (all points at distance r)".into();
            extra = format!(
                "centre {} · radius r = {} · diameter = {} · circumference = {}",
                cm((h, k)),
                fmt(r, 2),
                fmt(2.0 * r, 2),
                fmt(2.0 * std::f64::consts::PI * r, 2)
            );
            note = "Every point on the circle is exactly r from the centre. Drag the blue centre or the amber radius handle — the equation follows.".into();
            paths.push(
                (0..=180)
                    .map(|i| {
                        let t = i as f64 / 180.0 * std::f64::consts::TAU;
                        at((r * t.cos(), r * t.sin()))
                    })
                    .collect(),
            );
            markers.push(ConicMarker {
                p: (h, k),
                color: "#3B63F6",
                label: "centre".into(),
                drag: Some("center"),
            });
            markers.push(ConicMarker {
                p: (h + r, k),
                color: "#D6820B",
                label: "r".into(),
                drag: Some("radius"),
            });
            chips.push(format!("centre {}", cm((h, k))));
            chips.push(format!("r = {}", fmt(r, 2)));
            chips.push(format!(
                "{} + {} = {}",
                shifted_x(h, "x"),
                shifted_y(k, "y"),
                fmt(r * r, 2)
            ));
        }
        ConicKind::Ellipse => {
            let a = p.a;
            let b = p.b.min(a - 0.25).min(8.0);
            let c = f.c;
            let e = f.eccentricity;
            equation = format!(
                "{}/{} + {}/{} = 1",
                shifted_x(h, "x"),
                fmt(a * a, 2),
                shifted_y(k, "y"),
                fmt(b * b, 2)
            );
            center = cm((h, k));
            foci = format!(
                "({}, {}) and ({}, {})",
                fmt(h + c, 2),
                fmt(k, 2),
                fmt(h - c, 2),
                fmt(k, 2)
            );
            extra = format!(
                "a = {}, b = {} · c = √(a² − b²) = {} · e = {} · latus rectum {}",
                fmt(a, 2),
                fmt(b, 2),
                fmt(c, 2),
                fmt(e, 3),
                fmt(2.0 * b * b / a, 2)
            );
            note = "Sum of distances to the two foci is constant = 2a. Drag the centre, a focus or a vertex — the equation follows live.".into();
            paths.push(
                (0..=180)
                    .map(|i| {
                        let t = i as f64 / 180.0 * std::f64::consts::TAU;
                        at((a * t.cos(), b * t.sin()))
                    })
                    .collect(),
            );
            markers.push(ConicMarker {
                p: (h, k),
                color: "#3B63F6",
                label: "centre".into(),
                drag: Some("center"),
            });
            markers.push(ConicMarker {
                p: (h + c, k),
                color: "#FF6B4A",
                label: "F⁺".into(),
                drag: Some("focus+"),
            });
            markers.push(ConicMarker {
                p: (h - c, k),
                color: "#FF6B4A",
                label: "F⁻".into(),
                drag: Some("focus-"),
            });
            markers.push(ConicMarker {
                p: (h + a, k),
                color: "#0E9E7B",
                label: "V⁺".into(),
                drag: Some("vertex+"),
            });
            markers.push(ConicMarker {
                p: (h - a, k),
                color: "#0E9E7B",
                label: "V⁻".into(),
                drag: Some("vertex-"),
            });
            chips.push(format!("centre {}", cm((h, k))));
            chips.push(format!("c = {}", fmt(c, 2)));
            chips.push(format!("e = {}", fmt(e, 3)));
        }
        ConicKind::Hyperbola => {
            let a = p.a;
            let b = p.b;
            let c = f.c;
            let e = f.eccentricity;
            equation = format!(
                "{}/{} − {}/{} = 1",
                shifted_x(h, "x"),
                fmt(a * a, 2),
                shifted_y(k, "y"),
                fmt(b * b, 2)
            );
            center = cm((h, k));
            foci = format!(
                "({}, {}) and ({}, {})",
                fmt(h + c, 2),
                fmt(k, 2),
                fmt(h - c, 2),
                fmt(k, 2)
            );
            extra = format!(
                "a = {}, b = {} · c = √(a² + b²) = {} · e = {} · asymptotes y − {} = ±{}(x − {})",
                fmt(a, 2),
                fmt(b, 2),
                fmt(c, 2),
                fmt(e, 3),
                fmt(k, 2),
                fmt(b / a, 2),
                fmt(h, 2)
            );
            note = "Difference of distances to the two foci is constant = 2a. Drag the centre, focus or vertex — the equation and asymptotes follow.".into();
            for sign in [1.0, -1.0] {
                paths.push(
                    (0..=80)
                        .map(|i| {
                            let u = -1.55 + (i as f64 / 80.0) * 3.1;
                            at((sign * a * u.cosh(), b * u.sinh()))
                        })
                        .collect(),
                );
            }
            markers.push(ConicMarker {
                p: (h, k),
                color: "#3B63F6",
                label: "centre".into(),
                drag: Some("center"),
            });
            markers.push(ConicMarker {
                p: (h + c, k),
                color: "#FF6B4A",
                label: "F⁺".into(),
                drag: Some("focus+"),
            });
            markers.push(ConicMarker {
                p: (h - c, k),
                color: "#FF6B4A",
                label: "F⁻".into(),
                drag: Some("focus-"),
            });
            markers.push(ConicMarker {
                p: (h + a, k),
                color: "#0E9E7B",
                label: "V⁺".into(),
                drag: Some("vertex+"),
            });
            markers.push(ConicMarker {
                p: (h - a, k),
                color: "#0E9E7B",
                label: "V⁻".into(),
                drag: Some("vertex-"),
            });
            lines.push((at((-8.0, -8.0 * b / a)), at((8.0, 8.0 * b / a)), "#D6820B"));
            lines.push((at((-8.0, 8.0 * b / a)), at((8.0, -8.0 * b / a)), "#D6820B"));
            chips.push(format!("centre {}", cm((h, k))));
            chips.push(format!("a = {}", fmt(a, 2)));
            chips.push(format!("c = {}", fmt(c, 2)));
        }
        ConicKind::Parabola => {
            let pv = p.p;
            let y_max = 7.6_f64.min((4.0 * pv * 8.4).sqrt());
            equation = format!(
                "{} = {}{}",
                shifted_y(k, "y"),
                fmt(4.0 * pv, 2),
                shift_linear(h, "x")
            );
            center = format!("vertex ({}, {})", fmt(h, 2), fmt(k, 2));
            foci = format!("focus ({}, {})", fmt(h + pv, 2), fmt(k, 2));
            extra = format!(
                "4p = {} · p = {} · directrix x = {} · latus rectum 4p = {}",
                fmt(4.0 * pv, 2),
                fmt(pv, 2),
                fmt(h - pv, 2),
                fmt(4.0 * pv, 2)
            );
            note = "Every point on the parabola is equidistant from the focus and the directrix. Drag the vertex, focus or the directrix line — the equation follows.".into();
            paths.push(
                (0..=120)
                    .map(|i| {
                        let y = -y_max + (i as f64 / 120.0) * 2.0 * y_max;
                        at((y * y / (4.0 * pv), y))
                    })
                    .collect(),
            );
            markers.push(ConicMarker {
                p: (h, k),
                color: "#3B63F6",
                label: "vertex".into(),
                drag: Some("vertex"),
            });
            markers.push(ConicMarker {
                p: (h + pv, k),
                color: "#FF6B4A",
                label: "focus".into(),
                drag: Some("focus"),
            });
            markers.push(ConicMarker {
                p: (h - pv, k + 1.8),
                color: "#D6820B",
                label: "directrix".into(),
                drag: Some("directrix"),
            });
            lines.push(((h - pv, k - 8.0), (h - pv, k + 8.0), "#D6820B"));
            chips.push(format!("vertex ({}, {})", fmt(h, 2), fmt(k, 2)));
            chips.push(format!("p = {}", fmt(pv, 2)));
            chips.push(equation.clone());
        }
    }
    ConicRender {
        kind: p.kind,
        equation,
        center,
        foci,
        extra,
        note,
        paths,
        markers,
        lines,
        chips,
        params: p,
        scale,
    }
}

fn render_conic_svg(p: ConicParams) -> (String, ConicRender) {
    let def = conic_render(p);
    let scale = def.scale;
    let mut g = conic_grid(scale);
    for ((x1, y1), (x2, y2), color) in &def.lines {
        let p1 = con_px((*x1, *y1), scale);
        let p2 = con_px((*x2, *y2), scale);
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"1.7\" stroke-dasharray=\"6 5\" opacity=\".8\"/>",
            p1.0, p1.1, p2.0, p2.1
        );
    }
    for path in &def.paths {
        let mut d = String::new();
        for (i, pt) in path.iter().enumerate() {
            let q = con_px(*pt, scale);
            if i == 0 {
                let _ = write!(d, "M {:.1} {:.1}", q.0, q.1);
            } else {
                let _ = write!(d, " L {:.1} {:.1}", q.0, q.1);
            }
        }
        let _ = write!(
            g,
            "<path d=\"{d}\" fill=\"none\" stroke=\"var(--lc)\" stroke-width=\"3.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
        );
    }
    for m in &def.markers {
        let q = con_px(m.p, scale);
        let draggable = m.drag.is_some();
        let r = if draggable { 6.6 } else { 5.2 };
        if draggable {
            let _ = write!(
                g,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" opacity=\".14\"/>",
                q.0,
                q.1,
                r + 5.0,
                m.color
            );
        }
        let handle_attr = match m.drag {
            Some(kind) => format!(" data-handle=\"{kind}\" style=\"cursor:grab\""),
            None => String::new(),
        };
        let _ = write!(
            g,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r:.1}\" fill=\"{}\" stroke=\"var(--panel)\" stroke-width=\"2\"{handle_attr}/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:{}\">{}</text>",
            q.0,
            q.1,
            m.color,
            q.0 + 10.0,
            q.1 - 9.0,
            m.color,
            m.label
        );
    }
    g.push_str("<text x=\"20\" y=\"28\" class=\"lab-svg-small muted\">Drag centre, foci, vertices or directrix — equation follows · grid = 1 unit</text>");
    (g, def)
}

fn plane_project(p: (f64, f64, f64), yaw: f64, pitch: f64, scale: f64) -> (f64, f64, f64) {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let cp = pitch.cos();
    let sp = pitch.sin();
    let x1 = p.0 * cy - p.1 * sy;
    let y1 = p.0 * sy + p.1 * cy;
    let z1 = p.2;
    let up = z1 * cp - y1 * sp;
    (PC_CX + x1 * scale, PC_CY - up * scale, y1 * cp + z1 * sp)
}

fn render_plane_svg(ps: &PlaneState) -> (String, String, Option<PlaneData>) {
    let Some(d) = plane_data(ps.a, ps.b, ps.c, ps.d) else {
        let g = "<text x=\"360\" y=\"240\" text-anchor=\"middle\" class=\"lab-svg-title\">Normal vector is zero — move a, b or c.</text>".to_string();
        return (g, String::new(), None);
    };
    let foot_len = vlen3(d.foot);
    let scale = 62.0_f64.min(232.0 / (foot_len + 3.25).max(3.3));
    let project = |p: (f64, f64, f64)| plane_project(p, ps.yaw, ps.pitch, scale);
    let mut g = String::new();
    for (label, end, color) in [
        ("x", (3.6, 0.0, 0.0), "#D9532B"),
        ("y", (0.0, 3.6, 0.0), "#0E9E7B"),
        ("z", (0.0, 0.0, 3.6), "#B8860B"),
    ] {
        let pa = project((0.0, 0.0, 0.0));
        let pb = project(end);
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{color}\" stroke-width=\"1.35\" stroke-dasharray=\"4 5\" opacity=\".65\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-small\" style=\"fill:{color};font-weight:800\">{label}</text>",
            pa.0,
            pa.1,
            pb.0,
            pb.1,
            pb.0 + 6.0,
            pb.1 - 4.0
        );
    }
    let pfoot = d.foot;
    let u = 2.4;
    let vv = 1.8;
    let corner = |su: f64, sv: f64| -> (f64, f64, f64) {
        vadd3(pfoot, vadd3(vscale3(d.e1, su * u), vscale3(d.e2, sv * vv)))
    };
    let corners: Vec<(f64, f64)> = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ]
    .iter()
    .map(|&p| {
        let q = project(p);
        (q.0, q.1)
    })
    .collect();
    let pts_str = corners
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = write!(
        g,
        "<polygon points=\"{pts_str}\" fill=\"rgba(14,158,123,.15)\" stroke=\"#0E9E7B\" stroke-width=\"2.2\" stroke-linejoin=\"round\"/>"
    );
    for i in -2..=2 {
        let t = i as f64 / 2.0;
        let p = project(corner(t, -1.0));
        let q = project(corner(t, 1.0));
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"rgba(14,158,123,.34)\" stroke-width=\"1\"/>",
            p.0, p.1, q.0, q.1
        );
        let p = project(corner(-1.0, t));
        let q = project(corner(1.0, t));
        let _ = write!(
            g,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"rgba(14,158,123,.34)\" stroke-width=\"1\"/>",
            p.0, p.1, q.0, q.1
        );
    }
    let arrow3 = |from: (f64, f64, f64), to: (f64, f64, f64), color: &str, w: f64| -> String {
        let a = project(from);
        let b = project(to);
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let ux = dx / len;
        let uy = dy / len;
        let hx = b.0 - ux * 10.0;
        let hy = b.1 - uy * 10.0;
        let px = -uy * 5.0;
        let py = ux * 5.0;
        format!(
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{hx:.1}\" y2=\"{hy:.1}\" stroke=\"{color}\" stroke-width=\"{w}\" stroke-linecap=\"round\"/><path d=\"M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} Z\" fill=\"{color}\"/>",
            a.0, a.1, b.0, b.1, hx + px, hy + py, hx - px, hy - py
        )
    };
    g.push_str(&arrow3(
        pfoot,
        vadd3(pfoot, vscale3(d.e1, 1.5)),
        "#FF6B4A",
        2.4,
    ));
    g.push_str(&arrow3(
        pfoot,
        vadd3(pfoot, vscale3(d.e2, 1.5)),
        "#3B63F6",
        2.4,
    ));
    g.push_str(&arrow3(
        pfoot,
        vadd3(pfoot, vscale3(d.unit_normal, 1.7)),
        "#7A54E8",
        3.1,
    ));
    let po = project((0.0, 0.0, 0.0));
    let pp = project(pfoot);
    let _ = write!(
        g,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#D6820B\" stroke-width=\"2.4\" stroke-dasharray=\"6 4\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"var(--ink)\" stroke=\"var(--panel)\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"geo-point-label\">O</text><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5.6\" fill=\"#D6820B\" stroke=\"var(--panel)\" stroke-width=\"2\"/><text x=\"{:.1}\" y=\"{:.1}\" class=\"geo-point-label\" style=\"fill:#D6820B\">P foot</text>",
        po.0,
        po.1,
        pp.0,
        pp.1,
        po.0,
        po.1,
        po.0 + 9.0,
        po.1 + 17.0,
        pp.0,
        pp.1,
        pp.0 + 9.0,
        pp.1 - 8.0
    );
    let pn = project(vadd3(pfoot, vscale3(d.unit_normal, 1.7)));
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:#7A54E8\">n = ({}, {}, {})</text>",
        pn.0 + 8.0,
        pn.1 - 6.0,
        fmt(ps.a, 0),
        fmt(ps.b, 0),
        fmt(ps.c, 0)
    );
    let pe1 = project(vadd3(pfoot, vscale3(d.e1, 1.5)));
    let pe2 = project(vadd3(pfoot, vscale3(d.e2, 1.5)));
    let _ = write!(
        g,
        "<text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:#FF6B4A\">e₁</text><text x=\"{:.1}\" y=\"{:.1}\" class=\"lab-svg-label\" style=\"fill:#3B63F6\">e₂</text>",
        pe1.0 + 7.0,
        pe1.1 + 4.0,
        pe2.0 + 7.0,
        pe2.1 + 4.0
    );
    g.push_str("<text x=\"20\" y=\"28\" class=\"lab-svg-small muted\">Drag to orbit · plane patch centred at the foot P from the origin</text>");
    (g, plane_equation(ps.a, ps.b, ps.c, ps.d), Some(d))
}

fn conic_handles(p: ConicParams) -> Vec<(&'static str, (f64, f64))> {
    let def = conic_render(p);
    def.markers
        .into_iter()
        .filter_map(|m| m.drag.map(|k| (k, m.p)))
        .collect()
}

enum GeoVisual {
    Tri {
        a: Option<[f64; 2]>,
        b: Option<[f64; 2]>,
        c: Option<[f64; 2]>,
        incircle: bool,
        bisectors: bool,
        medians: bool,
        euler: bool,
    },
    Seg {
        a: [f64; 2],
        b: [f64; 2],
        m: i32,
        n: i32,
    },
    Conic {
        kind: Option<ConicKind>,
        a: Option<f64>,
        b: Option<f64>,
        p: Option<f64>,
    },
    Plane {
        a: f64,
        b: f64,
        c: f64,
        d: f64,
    },
}

fn geometry_visual(id: &str) -> Option<GeoVisual> {
    let tri = |a: Option<[f64; 2]>,
               b: Option<[f64; 2]>,
               c: Option<[f64; 2]>,
               incircle: bool,
               bisectors: bool,
               medians: bool,
               euler: bool| {
        Some(GeoVisual::Tri {
            a,
            b,
            c,
            incircle,
            bisectors,
            medians,
            euler,
        })
    };
    let seg = |a: [f64; 2], b: [f64; 2], m: i32, n: i32| Some(GeoVisual::Seg { a, b, m, n });
    let conic = |kind: ConicKind, a: Option<f64>, b: Option<f64>, p: Option<f64>| {
        Some(GeoVisual::Conic {
            kind: Some(kind),
            a,
            b,
            p,
        })
    };
    let plane = |a: f64, b: f64, c: f64, d: f64| Some(GeoVisual::Plane { a, b, c, d });
    match id {
        "geometry-triangle-1" => tri(
            Some([0.0, 0.0]),
            Some([6.0, 0.0]),
            Some([3.0, 9.0]),
            false,
            false,
            false,
            false,
        ),
        "geometry-triangle-2" => tri(
            Some([1.0, 1.0]),
            Some([7.0, 1.0]),
            Some([1.0, 9.0]),
            false,
            false,
            false,
            false,
        ),
        "geometry-triangle-3" => tri(
            Some([1.0, 1.0]),
            Some([7.0, 1.0]),
            Some([1.0, 9.0]),
            false,
            false,
            false,
            false,
        ),
        "geometry-triangle-4" => tri(
            Some([0.0, 0.0]),
            Some([6.0, 0.0]),
            Some([0.0, 8.0]),
            false,
            false,
            false,
            false,
        ),
        "geometry-triangle-5" => tri(
            Some([2.83, 4.56]),
            Some([1.0, 1.0]),
            Some([10.0, 1.0]),
            false,
            true,
            false,
            false,
        ),
        "geometry-triangle-6" => tri(None, None, None, false, false, true, true),
        "geometry-triangle-7" => tri(
            Some([1.0, 1.0]),
            Some([7.0, 1.0]),
            Some([1.0, 9.0]),
            true,
            false,
            false,
            false,
        ),
        "geometry-section-1" => seg([1.0, 2.0], [7.0, 5.0], 2, 1),
        "geometry-section-2" => seg([2.0, 1.0], [8.0, 7.0], 1, 2),
        "geometry-section-3" => seg([1.0, 2.0], [7.0, 5.0], 1, 1),
        "geometry-section-4" => seg([0.0, 0.0], [8.0, 4.0], 1, 3),
        "geometry-section-5" => seg([2.0, 1.0], [8.0, 7.0], 1, 2),
        "geometry-section-6" => seg([0.0, 1.0], [3.0, 7.0], 1, 2),
        "geometry-section-7" => seg([1.0, 1.0], [9.0, 5.0], 3, 1),
        "geometry-curves-1" => conic(ConicKind::Circle, Some(5.0), Some(3.0), None),
        "geometry-curves-2" => conic(ConicKind::Circle, Some(3.0), Some(3.0), None),
        "geometry-curves-3" => conic(ConicKind::Ellipse, Some(5.0), Some(3.0), None),
        "geometry-curves-4" => conic(ConicKind::Ellipse, Some(13.0), Some(5.0), None),
        "geometry-curves-5" => conic(ConicKind::Hyperbola, Some(3.0), Some(4.0), None),
        "geometry-curves-6" => conic(ConicKind::Parabola, None, None, Some(3.0)),
        "geometry-curves-8" => conic(ConicKind::Circle, Some(2.0), Some(2.0), None),
        "geometry-plane-1" => plane(2.0, -3.0, 6.0, 14.0),
        "geometry-plane-2" => plane(1.0, 2.0, 2.0, 9.0),
        "geometry-plane-3" => plane(3.0, 4.0, 0.0, 10.0),
        "geometry-plane-4" => plane(2.0, 6.0, 9.0, 33.0),
        "geometry-plane-5" => plane(4.0, -1.0, 2.0, 7.0),
        "geometry-plane-6" => plane(4.0, 4.0, 7.0, 18.0),
        "geometry-plane-7" => plane(2.0, -3.0, 6.0, 35.0),
        "geometry-plane-8" => plane(2.0, 2.0, 1.0, 9.0),
        _ => None,
    }
}

#[component]
pub fn GeometryWorkbench(cat_idx: Signal<usize>, active_task: Signal<Option<LabTask>>) -> Element {
    let mut tri_s = use_signal(TriangleState::default);
    let mut seg_s = use_signal(SegmentState::default);
    let mut conic_s = use_signal(ConicParams::default);
    let mut plane_s = use_signal(PlaneState::default);
    let mut drag = use_signal(|| Option::<String>::None);
    let mut cam_drag = use_signal(|| Option::<(f64, f64, f64, f64)>::None);

    let mut tri_eff = tri_s;
    let mut seg_eff = seg_s;
    let mut conic_eff = conic_s;
    let mut plane_eff = plane_s;
    use_effect(move || {
        let id_opt = active_task.read().as_ref().map(|t| t.id.clone());
        if let Some(id) = id_opt {
            if let Some(vis) = geometry_visual(&id) {
                match vis {
                    GeoVisual::Tri {
                        a,
                        b,
                        c,
                        incircle,
                        bisectors,
                        medians,
                        euler,
                    } => {
                        let mut ts = tri_eff.peek().clone();
                        if let Some(v) = a {
                            ts.a = v;
                        }
                        if let Some(v) = b {
                            ts.b = v;
                        }
                        if let Some(v) = c {
                            ts.c = v;
                        }
                        if incircle {
                            ts.incircle = true;
                        }
                        if bisectors {
                            ts.bisectors = true;
                        }
                        if medians {
                            ts.medians = true;
                        }
                        if euler {
                            ts.euler = true;
                        }
                        tri_eff.set(ts);
                    }
                    GeoVisual::Seg { a, b, m, n } => {
                        let mut ss = seg_eff.peek().clone();
                        ss.a = [clamp(a[0], 0.0, 12.0), clamp(a[1], 0.0, 7.8)];
                        ss.b = [clamp(b[0], 0.0, 12.0), clamp(b[1], 0.0, 7.8)];
                        ss.m = m;
                        ss.n = n;
                        seg_eff.set(ss);
                    }
                    GeoVisual::Conic { kind, a, b, p } => {
                        let mut cp = conic_eff.peek().clone();
                        if let Some(k) = kind {
                            cp.kind = k;
                        }
                        if let Some(v) = a {
                            cp.a = v;
                        }
                        if let Some(v) = b {
                            cp.b = v;
                        }
                        if let Some(v) = p {
                            cp.p = v;
                        }
                        cp.h = 0.0;
                        cp.k = 0.0;
                        conic_eff.set(normalize_conic(cp));
                    }
                    GeoVisual::Plane { a, b, c, d } => {
                        let mut ps = plane_eff.peek().clone();
                        ps.a = a;
                        ps.b = b;
                        ps.c = c;
                        ps.d = d;
                        plane_eff.set(ps);
                    }
                }
            }
        }
    });

    let ws = match cat_idx().min(3) {
        0 => "triangle",
        1 => "segment",
        2 => "conic",
        _ => "plane",
    };

    let tri = tri_s();
    let seg = seg_s();
    let conic = normalize_conic(conic_s());
    let plane = plane_s();

    // ---- render current workspace SVG + facts ----
    let (svg_inner, stage_title, chips, facts, metrics_extra, seg_live, _plane_fact) = match ws {
        "triangle" => {
            let a = (tri.a[0], tri.a[1]);
            let b = (tri.b[0], tri.b[1]);
            let c = (tri.c[0], tri.c[1]);
            let s: TriangleSolution = solve_triangle(a, b, c);
            let chips = vec![
                (format!("Area = {}", fmt(s.area, 2)), "chip green"),
                (format!("r = {}", fmt(s.inradius, 2)), "chip amber"),
                (format!("R = {}", fmt(s.circumradius, 2)), "chip violet"),
            ];
            let facts = vec![
                (
                    "Centroid G".to_string(),
                    cm(s.centroid),
                    "average of the three vertices".to_string(),
                ),
                (
                    "Circumcentre O".to_string(),
                    s.circumcenter.map(cm).unwrap_or_else(|| "—".into()),
                    if s.circumcenter.is_some() {
                        format!("R = {} · perpendicular bisectors", fmt(s.circumradius, 3))
                    } else {
                        "undefined when collinear".into()
                    },
                ),
                (
                    "Orthocentre H".to_string(),
                    s.orthocenter.map(cm).unwrap_or_else(|| "—".into()),
                    if s.orthocenter.is_some() {
                        "altitudes meet · H = A + B + C − 2O".into()
                    } else {
                        "undefined when collinear".into()
                    },
                ),
                (
                    "Incentre I".to_string(),
                    s.incenter.map(cm).unwrap_or_else(|| "—".into()),
                    if s.incenter.is_some() {
                        format!("r = {} · angle-bisector meeting point", fmt(s.inradius, 3))
                    } else {
                        "undefined when collinear".into()
                    },
                ),
            ];
            let metrics = vec![
                (
                    "Sides",
                    format!(
                        "a = BC = {} · b = CA = {} · c = AB = {}",
                        fmt(s.a, 2),
                        fmt(s.b, 2),
                        fmt(s.c, 2)
                    ),
                ),
                (
                    "Angles",
                    format!(
                        "A = {}° · B = {}° · C = {}° · sum = 180°",
                        fmt(s.angles.0, 1),
                        fmt(s.angles.1, 1),
                        fmt(s.angles.2, 1)
                    ),
                ),
                (
                    "Area · perimeter",
                    format!("{} · {}", fmt(s.area, 2), fmt(s.a + s.b + s.c, 2)),
                ),
                (
                    "Euler line",
                    if let (Some(o), Some(h)) = (s.circumcenter, s.orthocenter) {
                        let d = ((h.0 - o.0).powi(2) + (h.1 - o.1).powi(2)).sqrt();
                        format!("O, G, H collinear · OG : GH = 1 : 2 · OH = {}", fmt(d, 2))
                    } else {
                        "undefined for collinear points".into()
                    },
                ),
                (
                    "Angle bisector from A",
                    if let Some(d) = s.bisector_a {
                        format!(
                            "D = {} on BC · BD : DC = AB : AC = {} : {}",
                            cm(d),
                            fmt(s.c, 2),
                            fmt(s.b, 2)
                        )
                    } else {
                        "—".into()
                    },
                ),
            ];
            (
                render_triangle_svg(&tri),
                "Drag the vertices — every centre follows".to_string(),
                chips,
                facts,
                metrics,
                String::new(),
                None,
            )
        }
        "segment" => {
            let a = (seg.a[0], seg.a[1]);
            let b = (seg.b[0], seg.b[1]);
            let m = seg.m as f64;
            let n = seg.n as f64;
            let p = section_point(a, b, m, n);
            let ap_len = ((p.0 - a.0).powi(2) + (p.1 - a.1).powi(2)).sqrt();
            let pb_len = ((b.0 - p.0).powi(2) + (b.1 - p.1).powi(2)).sqrt();
            let ab_len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let chips = vec![
                (format!("AP : PB = {} : {}", seg.m, seg.n), "chip coral"),
                (format!("P = {}", cm(p)), "chip amber"),
                (format!("AB = {}", fmt(ab_len, 2)), "chip blue"),
            ];
            let facts = vec![
                (
                    "Point P".to_string(),
                    cm(p),
                    format!("{} : {} from A to B", seg.m, seg.n),
                ),
                (
                    "Lengths".to_string(),
                    format!("AP {} · PB {}", fmt(ap_len, 2), fmt(pb_len, 2)),
                    format!(
                        "AB = {} · ratio checks {} : {}",
                        fmt(ab_len, 2),
                        seg.m,
                        seg.n
                    ),
                ),
                (
                    "Midpoint M".to_string(),
                    cm(mid),
                    "the 1 : 1 point — purple ring".to_string(),
                ),
                (
                    "Vectors".to_string(),
                    format!("AP = {}", cm((p.0 - a.0, p.1 - a.1))),
                    format!(
                        "PB = {} · same direction, scale {}:{}",
                        cm((b.0 - p.0, b.1 - p.1)),
                        seg.m,
                        seg.n
                    ),
                ),
            ];
            let live = format!(
                "<span class=\"mini-label\">SECTION FORMULA</span><div class=\"cx-live-formula\">P = (n·A + m·B)/(m + n) = ({}·{} + {}·{}) / {} = {}</div>",
                seg.n,
                cm(a),
                seg.m,
                cm(b),
                seg.m + seg.n,
                cm(p)
            );
            (
                render_segment_svg(&seg),
                "Divide a segment in any internal ratio".to_string(),
                chips,
                facts,
                Vec::new(),
                live,
                None,
            )
        }
        "conic" => {
            let (inner, def) = render_conic_svg(conic);
            let chips: Vec<(String, &'static str)> = def
                .chips
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    (
                        c.clone(),
                        ["chip green", "chip amber", "chip blue", "chip violet"][i % 4],
                    )
                })
                .collect();
            let facts = vec![
                (
                    "Equation".to_string(),
                    def.equation.clone(),
                    "live equation · drag handles to move and reshape".to_string(),
                ),
                (
                    "Centre / vertex".to_string(),
                    def.center.clone(),
                    "symmetry centre of the curve".to_string(),
                ),
                (
                    "Foci".to_string(),
                    def.foci.clone(),
                    "defining points of the conic".to_string(),
                ),
                (
                    "Defining features".to_string(),
                    def.extra.clone(),
                    def.note.clone(),
                ),
            ];
            (
                inner,
                format!(
                    "Drag the {} handles — equation, centre and foci follow",
                    conic.kind.as_str()
                ),
                chips,
                facts,
                Vec::new(),
                String::new(),
                None,
            )
        }
        _ => {
            let (inner, eq, d) = render_plane_svg(&plane);
            let chips = if let Some(d) = &d {
                vec![
                    (format!("|n| = {}", fmt(d.len, 2)), "chip violet"),
                    (format!("distance = {}", fmt(d.distance, 2)), "chip amber"),
                    (format!("foot = {}", c3(d.foot)), "chip green"),
                ]
            } else {
                vec![]
            };
            let facts = if let Some(d) = &d {
                let e1 = d.e1;
                let e2 = d.e2;
                let foot = d.foot;
                let x = vadd3(foot, vadd3(vscale3(e1, 1.5), vscale3(e2, 1.0)));
                vec![
                    (
                        "Equation".to_string(),
                        eq.clone(),
                        "general form · normal form n·(r − P) = 0".to_string(),
                    ),
                    (
                        "Normal & norm".to_string(),
                        format!(
                            "n = ({}, {}, {})",
                            fmt(plane.a, 0),
                            fmt(plane.b, 0),
                            fmt(plane.c, 0)
                        ),
                        format!(
                            "|n| = √({}² + {}² + {}²) = {}",
                            fmt(plane.a, 0),
                            fmt(plane.b, 0),
                            fmt(plane.c, 0),
                            fmt(d.len, 2)
                        ),
                    ),
                    (
                        "Distance & foot".to_string(),
                        format!("{} · P = {}", fmt(d.distance, 2), c3(foot)),
                        "dist(O, plane) = |d|/|n| · foot P = d·n/|n|²".to_string(),
                    ),
                    (
                        "New basis".to_string(),
                        format!("e₁ = {}", c3(e1)),
                        format!(
                            "e₂ = {} · X = P + 1.5e₁ + 1.0e₂ = {} → basis coords (1.5, 1.0, 0)",
                            c3(e2),
                            c3(x)
                        ),
                    ),
                ]
            } else {
                vec![]
            };
            let fact = if let Some(d) = &d {
                Some((
                    plane_equation(plane.a, plane.b, plane.c, plane.d),
                    d.len,
                    d.distance,
                    d.foot,
                    d.e1,
                    d.e2,
                ))
            } else {
                None
            };
            (
                inner,
                "Write the plane equation — normal, foot, new coordinates".to_string(),
                chips,
                facts,
                Vec::new(),
                String::new(),
                fact,
            )
        }
    };
    let svg_doc = svg_shell("geo-svg", 720, 480, &svg_inner);

    // ---- event handlers ----
    let on_down = move |evt: PointerEvent| {
        let (cxp, cyp) = pointer_client(&evt);
        let Some((px, py)) = view_point(cxp, cyp, "geo-svg", W, H) else {
            return;
        };
        match ws {
            "plane" => {
                evt.prevent_default();
                let ps = plane_s();
                cam_drag.set(Some((cxp, cyp, ps.yaw, ps.pitch)));
            }
            "triangle" => {
                let ts = tri_s();
                let mut best: Option<char> = None;
                let mut bd = 26.0f64;
                for (label, p) in [('A', ts.a), ('B', ts.b), ('C', ts.c)] {
                    let q = tri_px(p);
                    let d = ((q.0 - px).powi(2) + (q.1 - py).powi(2)).sqrt();
                    if d < bd {
                        bd = d;
                        best = Some(label);
                    }
                }
                if let Some(label) = best {
                    evt.prevent_default();
                    drag.set(Some(format!("tri:{label}")));
                    let mx = (px - TV_OX) / TV_UNIT;
                    let my = (TV_OY - py) / TV_UNIT;
                    let mut ts = tri_s();
                    let new_p = [
                        clamp((mx * 2.0).round() / 2.0, 0.0, 14.5),
                        clamp((my * 2.0).round() / 2.0, 0.0, 10.0),
                    ];
                    match label {
                        'A' => ts.a = new_p,
                        'B' => ts.b = new_p,
                        _ => ts.c = new_p,
                    }
                    tri_s.set(ts);
                }
            }
            "segment" => {
                let ss = seg_s();
                let a = (ss.a[0], ss.a[1]);
                let b = (ss.b[0], ss.b[1]);
                let p = section_point(a, b, ss.m as f64, ss.n as f64);
                let mut best: Option<&'static str> = None;
                let mut bd = 26.0f64;
                for (label, pt) in [
                    ("A", seg_px([a.0, a.1])),
                    ("B", seg_px([b.0, b.1])),
                    ("P", seg_px([p.0, p.1])),
                ] {
                    let d = ((pt.0 - px).powi(2) + (pt.1 - py).powi(2)).sqrt();
                    if d < bd {
                        bd = d;
                        best = Some(label);
                    }
                }
                if let Some(label) = best {
                    evt.prevent_default();
                    drag.set(Some(format!("seg:{label}")));
                    if label != "P" {
                        let mx = (px - SV_OX) / SV_UNIT;
                        let my = (SV_OY - py) / SV_UNIT;
                        let snap = [
                            clamp((mx * 4.0).round() / 4.0, 0.0, 12.2),
                            clamp((my * 4.0).round() / 4.0, 0.0, 7.8),
                        ];
                        let mut ss = seg_s();
                        if label == "A" {
                            ss.a = snap;
                        } else {
                            ss.b = snap;
                        }
                        seg_s.set(ss);
                    }
                }
            }
            "conic" => {
                let params = normalize_conic(conic_s());
                let scale = conic_scale_for(params.kind, params.a, params.b);
                let mut best: Option<&'static str> = None;
                let mut bd = 30.0f64;
                for (kind, pt) in conic_handles(params) {
                    let q = con_px(pt, scale);
                    let d = ((q.0 - px).powi(2) + (q.1 - py).powi(2)).sqrt();
                    if d < bd {
                        bd = d;
                        best = Some(kind);
                    }
                }
                if let Some(kind) = best {
                    evt.prevent_default();
                    drag.set(Some(format!("conic:{kind}")));
                }
            }
            _ => {}
        }
    };

    let on_move = move |evt: PointerEvent| {
        if let Some((sx, sy, y0, p0)) = cam_drag() {
            let (cxp, cyp) = pointer_client(&evt);
            evt.prevent_default();
            let mut ps = plane_s();
            ps.yaw = y0 - (cxp - sx) * 0.008;
            ps.pitch = clamp(p0 + (cyp - sy) * 0.008, -1.25, 1.3);
            plane_s.set(ps);
            return;
        }
        let Some(which) = drag() else { return };
        let (cxp, cyp) = pointer_client(&evt);
        let Some((px, py)) = view_point(cxp, cyp, "geo-svg", W, H) else {
            return;
        };
        evt.prevent_default();
        if let Some(label) = which.strip_prefix("tri:") {
            let mx = (px - TV_OX) / TV_UNIT;
            let my = (TV_OY - py) / TV_UNIT;
            let snap = [
                clamp((mx * 2.0).round() / 2.0, 0.0, 14.5),
                clamp((my * 2.0).round() / 2.0, 0.0, 10.0),
            ];
            let mut ts = tri_s();
            match label {
                "A" => ts.a = snap,
                "B" => ts.b = snap,
                _ => ts.c = snap,
            }
            tri_s.set(ts);
        } else if let Some(label) = which.strip_prefix("seg:") {
            let mx = (px - SV_OX) / SV_UNIT;
            let my = (SV_OY - py) / SV_UNIT;
            let mut ss = seg_s();
            if label == "P" {
                let dx = ss.b[0] - ss.a[0];
                let dy = ss.b[1] - ss.a[1];
                let len2 = dx * dx + dy * dy;
                if len2 > 1e-9 {
                    let t = clamp(
                        ((mx - ss.a[0]) * dx + (my - ss.a[1]) * dy) / len2,
                        0.08,
                        0.92,
                    );
                    let total = ss.m + ss.n;
                    let next_m =
                        clamp((t * total as f64).round(), 1.0, (total - 1).max(1) as f64) as i32;
                    ss.m = next_m;
                    ss.n = total - next_m;
                    seg_s.set(ss);
                }
            } else {
                let snap = [
                    clamp((mx * 4.0).round() / 4.0, 0.0, 12.2),
                    clamp((my * 4.0).round() / 4.0, 0.0, 7.8),
                ];
                if label == "A" {
                    ss.a = snap;
                } else {
                    ss.b = snap;
                }
                seg_s.set(ss);
            }
        } else if let Some(kind) = which.strip_prefix("conic:") {
            let mut cp = normalize_conic(conic_s());
            let scale = conic_scale_for(cp.kind, cp.a, cp.b);
            let mx = (px - CV_CX) / scale;
            let my = (CV_CY - py) / scale;
            let snap = |v: f64| (v * 4.0).round() / 4.0;
            match kind {
                "center" => {
                    cp.h = snap(mx);
                    cp.k = snap(my);
                    cp = normalize_conic(cp);
                }
                "radius" => {
                    cp.a = clamp(((mx - cp.h).powi(2) + (my - cp.k).powi(2)).sqrt(), 1.5, 6.0);
                    cp = normalize_conic(cp);
                }
                "vertex" | "vertex+" | "vertex-" => {
                    if cp.kind == ConicKind::Ellipse {
                        cp.a = clamp((mx - cp.h).abs(), (cp.b + 0.5).max(2.5), 13.0);
                    } else if cp.kind == ConicKind::Hyperbola {
                        cp.a = clamp((mx - cp.h).abs(), 1.5, 4.5);
                    }
                    cp = normalize_conic(cp);
                }
                "focus+" | "focus-" => {
                    if cp.kind == ConicKind::Ellipse {
                        let b = cp.b;
                        let max_c = (13.0_f64 * 13.0 - b * b).max(0.0).sqrt();
                        let c = clamp((mx - cp.h).abs(), 0.25, max_c);
                        cp.a = clamp((c * c + b * b).sqrt(), (b + 0.5).max(2.5), 13.0);
                    } else if cp.kind == ConicKind::Hyperbola {
                        let c = (mx - cp.h).abs();
                        cp.b = clamp((c * c - cp.a * cp.a).max(0.0).sqrt(), 1.0, 4.0);
                    }
                    cp = normalize_conic(cp);
                }
                "focus" => {
                    if cp.kind == ConicKind::Parabola {
                        cp.p = clamp((mx - cp.h).abs(), 0.5, 3.0);
                    }
                    cp = normalize_conic(cp);
                }
                "directrix" => {
                    if cp.kind == ConicKind::Parabola {
                        cp.p = clamp(cp.h - mx, 0.5, 3.0);
                    }
                    cp = normalize_conic(cp);
                }
                _ => {}
            }
            conic_s.set(cp);
        }
    };
    let on_up = move |_| {
        drag.set(None);
        cam_drag.set(None);
    };

    let toggle_defs = [
        ("circum", "Circumcircle", tri.circum),
        ("incircle", "Incircle", tri.incircle),
        ("medians", "Medians", tri.medians),
        ("bisectors", "Bisectors", tri.bisectors),
        ("altitudes", "Altitudes", tri.altitudes),
        ("euler", "Euler line", tri.euler),
    ];
    let conic_a_txt = fmt(conic.a, 2);
    let conic_b_txt = fmt(conic.b, 2);
    let conic_p_txt = fmt(conic.p, 2);
    let conic_center_txt = format!("({}, {})", fmt(conic.h, 2), fmt(conic.k, 2));
    let plane_vals = [
        ("a", "a", plane.a, -9.0, 9.0),
        ("b", "b", plane.b, -9.0, 9.0),
        ("c", "c", plane.c, -9.0, 9.0),
        ("d", "d", plane.d, -36.0, 36.0),
    ];
    let ratio_presets = [
        ("1:1", 1, 1),
        ("2:1", 2, 1),
        ("1:2", 1, 2),
        ("3:2", 3, 2),
        ("3:1", 3, 1),
    ];
    let conic_kinds = ["circle", "ellipse", "parabola", "hyperbola"];
    let ws_tabs = [
        ("triangle", "Triangle", 0usize),
        ("segment", "Segment", 1usize),
        ("conic", "Conics", 2usize),
        ("plane", "Plane", 3usize),
    ];

    rsx! {
        section { class: "lab-stage geometry-lab-stage",
            div { class: "lab-stage-head",
                div { div { class: "eyebrow", "GEOMETRY WORKBENCH · LIVE" } h3 { id: "geo-stage-title", "{stage_title}" } }
                div { class: "stage-chips", id: "geo-chips",
                    for (txt, cls) in chips {
                        span { class: "{cls}", "{txt}" }
                    }
                }
            }
            div { class: "lab-controls geo-ws-tabs",
                div { class: "seg-toggle", id: "geo-workspace",
                    for (key, label, idx) in ws_tabs {
                        button {
                            class: if ws == key { "is-active" } else { "" },
                            "data-ws": key,
                            onclick: move |_| cat_idx.set(idx),
                            "{label}"
                        }
                    }
                }
            }
            div {
                class: "lab-canvas-wrap geometry-canvas",
                id: "geo-stage",
                onpointerdown: on_down,
                onpointermove: on_move,
                onpointerup: on_up,
                onpointercancel: move |_| {
                    drag.set(None);
                    cam_drag.set(None);
                },
                dangerous_inner_html: "{svg_doc}"
            }
            div { class: "lab-controls", id: "geo-controls",
                if ws == "triangle" {
                    div { class: "lab-control-row wrap",
                        span { class: "lab-control-label", "layers" }
                        div { class: "geo-toggles",
                            for (key, label, on) in toggle_defs {
                                button {
                                    class: if on { "chip-btn is-on" } else { "chip-btn" },
                                    "data-toggle": key,
                                    onclick: move |_| {
                                        let mut ts = tri_s();
                                        match key {
                                            "circum" => ts.circum = !ts.circum,
                                            "incircle" => ts.incircle = !ts.incircle,
                                            "medians" => ts.medians = !ts.medians,
                                            "bisectors" => ts.bisectors = !ts.bisectors,
                                            "altitudes" => ts.altitudes = !ts.altitudes,
                                            "euler" => ts.euler = !ts.euler,
                                            _ => {}
                                        }
                                        tri_s.set(ts);
                                    },
                                    if on { "✓ " } "{label}"
                                }
                            }
                        }
                        button {
                            class: "chip-btn",
                            "data-geo-act": "reset-tri",
                            onclick: move |_| tri_s.set(TriangleState::default()),
                            "Reset triangle"
                        }
                    }
                    div { class: "geo-metrics", id: "geo-metrics",
                        for (k, v) in metrics_extra {
                            div { class: "geo-metric", span { "{k}" } strong { "{v}" } }
                        }
                    }
                } else if ws == "segment" {
                    div { class: "lab-control-row wrap",
                        span { class: "lab-control-label", "ratio AP : PB" }
                        div { class: "seg-toggle", id: "geo-ratio-presets",
                            for (label, m, n) in ratio_presets {
                                button {
                                    class: if seg.m == m && seg.n == n { "is-active" } else { "" },
                                    "data-ratio": label,
                                    onclick: move |_| {
                                        let mut ss = seg_s();
                                        ss.m = m;
                                        ss.n = n;
                                        seg_s.set(ss);
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                    label { class: "lab-slider-row",
                        span { class: "lab-control-label", "m (part AP) " b { id: "geo-m-val", "{seg.m}" } }
                        input { id: "geo-m", r#type: "range", min: "1", max: "6", step: "1", value: "{seg.m}", oninput: move |e| {
                            let mut ss = seg_s();
                            ss.m = e.value().parse::<i32>().unwrap_or(2).clamp(1, 6);
                            seg_s.set(ss);
                        } }
                    }
                    label { class: "lab-slider-row",
                        span { class: "lab-control-label", "n (part PB) " b { id: "geo-n-val", "{seg.n}" } }
                        input { id: "geo-n", r#type: "range", min: "1", max: "6", step: "1", value: "{seg.n}", oninput: move |e| {
                            let mut ss = seg_s();
                            ss.n = e.value().parse::<i32>().unwrap_or(1).clamp(1, 6);
                            seg_s.set(ss);
                        } }
                    }
                    div { class: "cx-live-box", id: "geo-seg-formula", dangerous_inner_html: "{seg_live}" }
                } else if ws == "conic" {
                    div { class: "lab-control-row wrap",
                        span { class: "lab-control-label", "conic" }
                        div { class: "seg-toggle", id: "geo-conic-type",
                            for t in conic_kinds {
                                button {
                                    class: if conic.kind.as_str() == t { "is-active" } else { "" },
                                    "data-ct": t,
                                    onclick: move |_| {
                                        let kind = ConicKind::parse(t).unwrap_or(ConicKind::Ellipse);
                                        let mut cp = conic_s();
                                        cp.kind = kind;
                                        cp.h = 0.0;
                                        cp.k = 0.0;
                                        match kind {
                                            ConicKind::Circle => cp.a = clamp(cp.a, 1.5, 6.0),
                                            ConicKind::Ellipse => {
                                                cp.a = clamp(cp.a, 3.0, 6.0);
                                                cp.b = clamp(cp.b, 1.0, 4.5);
                                            }
                                            ConicKind::Hyperbola => {
                                                cp.a = clamp(cp.a, 2.0, 4.0);
                                                cp.b = clamp(cp.b, 1.0, 3.0);
                                            }
                                            ConicKind::Parabola => {}
                                        }
                                        conic_s.set(normalize_conic(cp));
                                    },
                                    "{t}"
                                }
                            }
                        }
                        span { class: "chip violet", id: "geo-conic-center", "{conic_center_txt}" }
                        button {
                            class: "chip-btn",
                            "data-geo-act": "reset-conic",
                            onclick: move |_| {
                                let kind = normalize_conic(conic_s()).kind;
                                let mut cp = ConicParams { kind, h: 0.0, k: 0.0, ..ConicParams::default() };
                                match kind {
                                    ConicKind::Circle => cp.a = 4.0,
                                    ConicKind::Ellipse => { cp.a = 5.0; cp.b = 3.0; }
                                    ConicKind::Hyperbola => { cp.a = 3.0; cp.b = 2.0; }
                                    ConicKind::Parabola => cp.p = 1.5,
                                }
                                conic_s.set(normalize_conic(cp));
                            },
                            "Reset conic"
                        }
                    }
                    if conic.kind == ConicKind::Circle {
                        label { class: "lab-slider-row",
                            span { class: "lab-control-label", "radius r " b { id: "geo-c-a-val", "{conic_a_txt}" } }
                            input { id: "geo-c-a", r#type: "range", min: "1.5", max: "6", step: "0.25", value: "{conic.a}", oninput: move |e| {
                                let mut cp = normalize_conic(conic_s());
                                cp.a = e.value().parse().unwrap_or(4.0);
                                conic_s.set(normalize_conic(cp));
                            } }
                        }
                    } else if conic.kind == ConicKind::Parabola {
                        label { class: "lab-slider-row",
                            span { class: "lab-control-label", "focal parameter p " b { id: "geo-c-p-val", "{conic_p_txt}" } }
                            input { id: "geo-c-p", r#type: "range", min: "0.5", max: "3", step: "0.25", value: "{conic.p}", oninput: move |e| {
                                let mut cp = normalize_conic(conic_s());
                                cp.p = e.value().parse().unwrap_or(1.5);
                                conic_s.set(normalize_conic(cp));
                            } }
                        }
                    } else {
                        {
                            let a_min = if conic.kind == ConicKind::Hyperbola { 1.5 } else { 2.5 };
                            let a_max = if conic.kind == ConicKind::Hyperbola { 4.5 } else { 13.0 };
                            let b_max = if conic.kind == ConicKind::Hyperbola { 4.0 } else { 8.0_f64.min(conic.a - 0.5).max(1.0) };
                            rsx! {
                                label { class: "lab-slider-row",
                                    span { class: "lab-control-label", "a " b { id: "geo-c-a-val", "{conic_a_txt}" } }
                                    input { id: "geo-c-a", r#type: "range", min: "{a_min}", max: "{a_max}", step: "0.25", value: "{conic.a}", oninput: move |e| {
                                        let mut cp = normalize_conic(conic_s());
                                        cp.a = e.value().parse().unwrap_or(5.0);
                                        if cp.kind == ConicKind::Ellipse {
                                            cp.b = cp.b.min(cp.a - 0.5);
                                        }
                                        conic_s.set(normalize_conic(cp));
                                    } }
                                }
                                label { class: "lab-slider-row",
                                    span { class: "lab-control-label", "b " b { id: "geo-c-b-val", "{conic_b_txt}" } }
                                    input { id: "geo-c-b", r#type: "range", min: "1", max: "{b_max}", step: "0.25", value: "{conic.b}", oninput: move |e| {
                                        let mut cp = normalize_conic(conic_s());
                                        cp.b = e.value().parse().unwrap_or(3.0);
                                        conic_s.set(normalize_conic(cp));
                                    } }
                                }
                            }
                        }
                    }
                } else {
                    div { class: "lab-control-row wrap",
                        span { class: "lab-control-label", "normal & offset" }
                        div { class: "geo-plane-sliders",
                            for (key, label, val, min, max) in plane_vals {
                                {
                                    let val_txt = fmt(val, 0);
                                    rsx! {
                                        label { class: "lab-slider-row compact",
                                            span { class: "lab-control-label", "{label} " b { id: "geo-p-{key}-val", "{val_txt}" } }
                                            input {
                                                id: "geo-p-{key}",
                                                r#type: "range",
                                                min: "{min}",
                                                max: "{max}",
                                                step: "1",
                                                value: "{val}",
                                                oninput: move |e| {
                                                    let v = e.value().parse::<f64>().unwrap_or(0.0);
                                                    let mut ps = plane_s();
                                                    match key {
                                                        "a" => ps.a = v,
                                                        "b" => ps.b = v,
                                                        "c" => ps.c = v,
                                                        _ => ps.d = v,
                                                    }
                                                    if ps.a.abs() + ps.b.abs() + ps.c.abs() < 1.0 {
                                                        ps.a = 1.0;
                                                    }
                                                    plane_s.set(ps);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        button {
                            class: "chip-btn",
                            "data-geo-act": "reset-plane",
                            onclick: move |_| plane_s.set(PlaneState::default()),
                            "Reset plane"
                        }
                    }
                }
            }
            div { class: if ws == "conic" || ws == "plane" { "lab-facts-row geo-facts-row geo-facts-wide" } else { "lab-facts-row geo-facts-row" }, id: "geo-facts",
                for (k, v, small) in facts {
                    div { class: "lab-fact", span { class: "fact-k", "{k}" } strong { "{v}" } small { "{small}" } }
                }
            }
            LabAnimFold { title: "Proof without words: a² + b² = c²".to_string(), anim_id: "pythagoras-pieces".to_string() }
        }
    }
}
