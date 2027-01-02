#![allow(clippy::all)]
//! Pure-Rust math kernels shared by the interactive lab workbenches.
//!
//! Everything here is deterministic and side-effect free so the geometry,
//! graph, quaternion, complex, number-theory and matrix workbenches can be
//! unit-tested natively (`cargo test -p mathnx-content`) and then
//! reused from the Dioxus/WASM frontend.

use std::collections::{HashMap, HashSet};

pub type V2 = (f64, f64);
pub type V3 = (f64, f64, f64);

#[inline]
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v.is_nan() {
        lo
    } else {
        v.max(lo).min(hi)
    }
}

#[inline]
pub fn round_to(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

// ───────────────────────────────────────────────────────────────────────────
// Complex numbers
// ───────────────────────────────────────────────────────────────────────────

/// Complex number wrapper used by the Complex Lab; arithmetic delegates to
/// `mathnx_math::linalg::Complex64` so there is one canonical kernel.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    #[inline]
    fn canonical(self) -> mathnx_math::linalg::Complex64 {
        mathnx_math::linalg::Complex64::new(self.re, self.im)
    }
    #[inline]
    fn from_canonical(z: mathnx_math::linalg::Complex64) -> Self {
        Self::new(z.re, z.im)
    }
    pub fn add(self, o: Self) -> Self {
        Self::from_canonical(self.canonical() + o.canonical())
    }
    pub fn sub(self, o: Self) -> Self {
        Self::from_canonical(self.canonical() - o.canonical())
    }
    pub fn mul(self, o: Self) -> Self {
        Self::from_canonical(self.canonical() * o.canonical())
    }
    pub fn div(self, o: Self) -> Self {
        let den = o.norm_sq();
        if den.abs() < 1e-12 {
            Self::new(f64::NAN, f64::NAN)
        } else {
            Self::from_canonical(self.canonical() / o.canonical())
        }
    }
    pub fn conj(self) -> Self {
        Self::from_canonical(self.canonical().conj())
    }
    pub fn norm_sq(self) -> f64 {
        self.canonical().norm_sqr()
    }
    pub fn norm(self) -> f64 {
        self.canonical().norm()
    }
    pub fn arg_deg(self) -> f64 {
        self.canonical().arg().to_degrees()
    }
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.re * s, self.im * s)
    }
}

/// Apply one of the Complex Lab's function maps to `z`.
/// Returns `None` where the map has a pole (1/z and z + 1/z near 0).
pub fn complex_map(kind: &str, z: Complex) -> Option<Complex> {
    let r2 = z.norm_sq();
    match kind {
        "z2" => Some(z.mul(z)),
        "z3" => Some(z.mul(z).mul(z)),
        "conj" => Some(z.conj()),
        "inv" => {
            if r2 < 0.01 {
                None
            } else {
                Some(Complex::new(z.re / r2, -z.im / r2))
            }
        }
        "jouk" => {
            if r2 < 0.03 {
                None
            } else {
                Some(Complex::new(z.re + z.re / r2, z.im - z.im / r2))
            }
        }
        _ => Some(z),
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Quaternions
// ───────────────────────────────────────────────────────────────────────────

/// Quaternion stored as `[a, b, c, d]` = a + bi + cj + dk.
pub fn quat_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

pub fn quat_conj(q: [f64; 4]) -> [f64; 4] {
    [q[0], -q[1], -q[2], -q[3]]
}

pub fn quat_norm(q: [f64; 4]) -> f64 {
    (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt()
}

pub fn quat_add(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

pub fn quat_sub(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

pub fn quat_scale(q: [f64; 4], s: f64) -> [f64; 4] {
    [q[0] * s, q[1] * s, q[2] * s, q[3] * s]
}

pub fn quat_normalize(q: [f64; 4]) -> [f64; 4] {
    let n = quat_norm(q);
    if n < 1e-12 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        quat_scale(q, 1.0 / n)
    }
}

/// Unit quaternion for a rotation of `angle_deg` about `axis`.
/// The axis is normalised; a zero axis falls back to the z-axis.
pub fn quat_from_axis_angle(axis: [f64; 3], angle_deg: f64) -> [f64; 4] {
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let u = if len < 1e-12 {
        [0.0, 0.0, 1.0]
    } else {
        [axis[0] / len, axis[1] / len, axis[2] / len]
    };
    let half = angle_deg.to_radians() / 2.0;
    let s = half.sin();
    [half.cos(), u[0] * s, u[1] * s, u[2] * s]
}

/// Rotate a pure vector `v` by quaternion `q` via `q v q*`.
pub fn quat_rotate_vec(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let p = [0.0, v[0], v[1], v[2]];
    let r = quat_mul(quat_mul(q, p), quat_conj(q));
    [r[1], r[2], r[3]]
}

/// Composition of two rotations: `q1` then `q2` equals the quaternion `q2 * q1`.
pub fn quat_compose(q1: [f64; 4], q2: [f64; 4]) -> [f64; 4] {
    quat_normalize(quat_mul(q2, q1))
}

// ───────────────────────────────────────────────────────────────────────────
// 2D Geometry
// ───────────────────────────────────────────────────────────────────────────

pub fn sub2(a: V2, b: V2) -> V2 {
    (a.0 - b.0, a.1 - b.1)
}
pub fn add2(a: V2, b: V2) -> V2 {
    (a.0 + b.0, a.1 + b.1)
}
pub fn scale2(a: V2, s: f64) -> V2 {
    (a.0 * s, a.1 * s)
}
pub fn dot2(a: V2, b: V2) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
pub fn cross2(a: V2, b: V2) -> f64 {
    a.0 * b.1 - a.1 * b.0
}
pub fn dist2(a: V2, b: V2) -> f64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

pub fn angle_at(p: V2, q: V2, r: V2) -> f64 {
    let u = sub2(q, p);
    let v = sub2(r, p);
    let lu = (u.0 * u.0 + u.1 * u.1).sqrt();
    let lv = (v.0 * v.0 + v.1 * v.1).sqrt();
    if lu < 1e-9 || lv < 1e-9 {
        return 0.0;
    }
    clamp(dot2(u, v) / (lu * lv), -1.0, 1.0).acos().to_degrees()
}

pub fn foot_on_line(p: V2, x: V2, y: V2) -> V2 {
    let d = sub2(y, x);
    let dd = dot2(d, d);
    if dd < 1e-12 {
        return x;
    }
    let t = dot2(sub2(p, x), d) / dd;
    (x.0 + t * d.0, x.1 + t * d.1)
}

pub fn centroid(a: V2, b: V2, c: V2) -> V2 {
    ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0)
}

/// Internal division point P with AP : PB = m : n.
pub fn section_point(a: V2, b: V2, m: f64, n: f64) -> V2 {
    let den = m + n;
    if den.abs() < 1e-12 {
        return a;
    }
    ((n * a.0 + m * b.0) / den, (n * a.1 + m * b.1) / den)
}

#[derive(Clone, Debug, PartialEq)]
pub struct TriangleSolution {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub area: f64,
    pub centroid: V2,
    pub circumcenter: Option<V2>,
    pub orthocenter: Option<V2>,
    pub incenter: Option<V2>,
    pub circumradius: f64,
    pub inradius: f64,
    /// Feet of the internal angle bisectors from A, B, C on the opposite sides.
    pub bisector_a: Option<V2>,
    pub bisector_b: Option<V2>,
    pub bisector_c: Option<V2>,
    pub midpoint_bc: V2,
    pub midpoint_ca: V2,
    pub midpoint_ab: V2,
    pub alt_foot_a: V2,
    pub alt_foot_b: V2,
    pub alt_foot_c: V2,
    pub angles: (f64, f64, f64),
    pub degenerate: bool,
}

pub fn circumcenter(a: V2, b: V2, c: V2) -> Option<V2> {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d.abs() < 1e-9 {
        return None;
    }
    let a2 = a.0 * a.0 + a.1 * a.1;
    let b2 = b.0 * b.0 + b.1 * b.1;
    let c2 = c.0 * c.0 + c.1 * c.1;
    Some((
        (a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d,
        (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d,
    ))
}

pub fn incenter(a: V2, b: V2, c: V2) -> Option<V2> {
    let sa = dist2(b, c);
    let sb = dist2(c, a);
    let sc = dist2(a, b);
    let p = sa + sb + sc;
    if p < 1e-9 {
        return None;
    }
    Some((
        (sa * a.0 + sb * b.0 + sc * c.0) / p,
        (sa * a.1 + sb * b.1 + sc * c.1) / p,
    ))
}

pub fn solve_triangle(a: V2, b: V2, c: V2) -> TriangleSolution {
    let side_a = dist2(b, c);
    let side_b = dist2(c, a);
    let side_c = dist2(a, b);
    let area = cross2(sub2(b, a), sub2(c, a)).abs() / 2.0;
    let g = centroid(a, b, c);
    let o = circumcenter(a, b, c);
    let h = o.map(|o| (a.0 + b.0 + c.0 - 2.0 * o.0, a.1 + b.1 + c.1 - 2.0 * o.1));
    let i = if area > 1e-6 { incenter(a, b, c) } else { None };
    let big_r = o.map(|o| dist2(o, a)).unwrap_or(0.0);
    let in_r = if area > 1e-6 {
        area / ((side_a + side_b + side_c) / 2.0)
    } else {
        0.0
    };
    let bisector = |q: V2, r: V2, weight_q: f64, weight_r: f64| -> Option<V2> {
        if area <= 1e-6 || (weight_q + weight_r) < 1e-12 {
            None
        } else {
            Some((
                (weight_q * q.0 + weight_r * r.0) / (weight_q + weight_r),
                (weight_q * q.1 + weight_r * r.1) / (weight_q + weight_r),
            ))
        }
    };
    // Bisector from A meets BC at (b·B + c·C)/(b + c).
    let bisector_a = bisector(b, c, side_b, side_c);
    // Bisector from B meets CA at (c·C + a·A)/(c + a).
    let bisector_b = bisector(c, a, side_c, side_a);
    // Bisector from C meets AB at (a·A + b·B)/(a + b).
    let bisector_c = bisector(a, b, side_a, side_b);
    let midpoint_bc = ((b.0 + c.0) / 2.0, (b.1 + c.1) / 2.0);
    let midpoint_ca = ((c.0 + a.0) / 2.0, (c.1 + a.1) / 2.0);
    let midpoint_ab = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    TriangleSolution {
        a: side_a,
        b: side_b,
        c: side_c,
        area,
        centroid: g,
        circumcenter: o,
        orthocenter: h,
        incenter: i,
        circumradius: big_r,
        inradius: in_r,
        bisector_a,
        bisector_b,
        bisector_c,
        midpoint_bc,
        midpoint_ca,
        midpoint_ab,
        alt_foot_a: foot_on_line(a, b, c),
        alt_foot_b: foot_on_line(b, c, a),
        alt_foot_c: foot_on_line(c, a, b),
        angles: (angle_at(a, b, c), angle_at(b, c, a), angle_at(c, a, b)),
        degenerate: area < 0.05,
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Conics
// ───────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConicKind {
    Circle,
    Ellipse,
    Hyperbola,
    Parabola,
}

impl ConicKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ConicKind::Circle => "circle",
            ConicKind::Ellipse => "ellipse",
            ConicKind::Hyperbola => "hyperbola",
            ConicKind::Parabola => "parabola",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "circle" => Some(ConicKind::Circle),
            "ellipse" => Some(ConicKind::Ellipse),
            "hyperbola" => Some(ConicKind::Hyperbola),
            "parabola" => Some(ConicKind::Parabola),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConicParams {
    pub kind: ConicKind,
    pub a: f64,
    pub b: f64,
    pub p: f64,
    pub h: f64,
    pub k: f64,
}

impl Default for ConicParams {
    fn default() -> Self {
        Self {
            kind: ConicKind::Ellipse,
            a: 5.0,
            b: 3.0,
            p: 1.5,
            h: 0.0,
            k: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConicFeatures {
    pub center: V2,
    pub foci: Vec<V2>,
    pub vertices: Vec<V2>,
    pub c: f64,
    pub eccentricity: f64,
    pub latus_rectum: f64,
    pub directrix_x: Option<f64>,
    pub asymptote_slope: Option<f64>,
}

pub fn conic_scale_for(kind: ConicKind, a: f64, b: f64) -> f64 {
    match kind {
        ConicKind::Circle => 28.0_f64.min(300.0 / (a + 0.8)).min(190.0 / (a + 0.8)),
        ConicKind::Ellipse => 28.0_f64.min(300.0 / (a + 0.8)).min(190.0 / (b + 0.8)),
        ConicKind::Hyperbola => 28.0_f64
            .min(300.0 / ((a * a + b * b).sqrt() + 1.0))
            .min(190.0 / 4.6),
        ConicKind::Parabola => 28.0_f64.min(300.0 / 8.8).min(190.0 / 7.8),
    }
}

pub fn normalize_conic(params: ConicParams) -> ConicParams {
    let mut p = params;
    if !p.h.is_finite() {
        p.h = 0.0;
    }
    if !p.k.is_finite() {
        p.k = 0.0;
    }
    match p.kind {
        ConicKind::Circle => p.a = clamp(p.a, 1.5, 6.0),
        ConicKind::Ellipse => {
            p.a = clamp(p.a, 2.5, 13.0);
            p.b = clamp(p.b, 1.0, 8.0_f64.min(p.a - 0.5));
        }
        ConicKind::Hyperbola => {
            p.a = clamp(p.a, 1.5, 4.5);
            p.b = clamp(p.b, 1.0, 4.0);
        }
        ConicKind::Parabola => p.p = clamp(p.p, 0.5, 3.0),
    }
    let sc = conic_scale_for(p.kind, p.a, p.b);
    let (ext_x, ext_y) = match p.kind {
        ConicKind::Circle => (p.a, p.a),
        ConicKind::Ellipse => (p.a, p.b),
        ConicKind::Hyperbola => (
            9.0_f64.min((p.a * p.a + p.b * p.b).sqrt()),
            6.0_f64.min(p.b * 1.6),
        ),
        ConicKind::Parabola => (7.5, 7.2),
    };
    let max_h = 0.25_f64.max((360.0 - 34.0) / sc - ext_x);
    let max_k = 0.25_f64.max((240.0 - 30.0) / sc - ext_y);
    p.h = clamp(p.h, -max_h, max_h);
    p.k = clamp(p.k, -max_k, max_k);
    p
}

pub fn conic_features(p: &ConicParams) -> ConicFeatures {
    let (h, k) = (p.h, p.k);
    match p.kind {
        ConicKind::Circle => ConicFeatures {
            center: (h, k),
            foci: Vec::new(),
            vertices: vec![(h + p.a, k), (h - p.a, k), (h, k + p.a), (h, k - p.a)],
            c: 0.0,
            eccentricity: 0.0,
            latus_rectum: 2.0 * p.a,
            directrix_x: None,
            asymptote_slope: None,
        },
        ConicKind::Ellipse => {
            let b = p.b.min(p.a - 0.25).min(8.0);
            let c = (p.a * p.a - b * b).max(0.0).sqrt();
            ConicFeatures {
                center: (h, k),
                foci: vec![(h + c, k), (h - c, k)],
                vertices: vec![(h + p.a, k), (h - p.a, k)],
                c,
                eccentricity: c / p.a,
                latus_rectum: 2.0 * b * b / p.a,
                directrix_x: None,
                asymptote_slope: None,
            }
        }
        ConicKind::Hyperbola => {
            let c = (p.a * p.a + p.b * p.b).sqrt();
            ConicFeatures {
                center: (h, k),
                foci: vec![(h + c, k), (h - c, k)],
                vertices: vec![(h + p.a, k), (h - p.a, k)],
                c,
                eccentricity: c / p.a,
                latus_rectum: 2.0 * p.b * p.b / p.a,
                directrix_x: None,
                asymptote_slope: Some(p.b / p.a),
            }
        }
        ConicKind::Parabola => ConicFeatures {
            center: (h, k),
            foci: vec![(h + p.p, k)],
            vertices: vec![(h, k)],
            c: p.p,
            eccentricity: 1.0,
            latus_rectum: 4.0 * p.p,
            directrix_x: Some(h - p.p),
            asymptote_slope: None,
        },
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Planes in 3D
// ───────────────────────────────────────────────────────────────────────────

pub fn vsub3(a: V3, b: V3) -> V3 {
    (a.0 - b.0, a.1 - b.1, a.2 - b.2)
}
pub fn vadd3(a: V3, b: V3) -> V3 {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2)
}
pub fn vscale3(a: V3, s: f64) -> V3 {
    (a.0 * s, a.1 * s, a.2 * s)
}
pub fn vdot3(a: V3, b: V3) -> f64 {
    a.0 * b.0 + a.1 * b.1 + a.2 * b.2
}
pub fn vcross3(a: V3, b: V3) -> V3 {
    (
        a.1 * b.2 - a.2 * b.1,
        a.2 * b.0 - a.0 * b.2,
        a.0 * b.1 - a.1 * b.0,
    )
}
pub fn vlen3(a: V3) -> f64 {
    (a.0 * a.0 + a.1 * a.1 + a.2 * a.2).sqrt()
}
pub fn vnorm3(a: V3) -> V3 {
    let l = vlen3(a);
    if l < 1e-12 {
        (0.0, 0.0, 1.0)
    } else {
        (a.0 / l, a.1 / l, a.2 / l)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaneData {
    pub normal: V3,
    pub len: f64,
    pub unit_normal: V3,
    pub e1: V3,
    pub e2: V3,
    pub foot: V3,
    pub distance: f64,
}

pub fn plane_data(a: f64, b: f64, c: f64, d: f64) -> Option<PlaneData> {
    let normal = (a, b, c);
    let len = vlen3(normal);
    if len < 1e-6 {
        return None;
    }
    let unit_normal = vscale3(normal, 1.0 / len);
    let reference = if unit_normal.0.abs() < 0.85 {
        (1.0, 0.0, 0.0)
    } else {
        (0.0, 1.0, 0.0)
    };
    let e1 = vnorm3(vcross3(unit_normal, reference));
    let e2 = vnorm3(vcross3(unit_normal, e1));
    let foot = vscale3(normal, d / (len * len));
    let distance = d.abs() / len;
    Some(PlaneData {
        normal,
        len,
        unit_normal,
        e1,
        e2,
        foot,
        distance,
    })
}

pub fn plane_equation(a: f64, b: f64, c: f64, d: f64) -> String {
    let mut lhs = String::new();
    for (coef, var) in [(a, "x"), (b, "y"), (c, "z")] {
        if coef == 0.0 {
            continue;
        }
        let abs = coef.abs();
        let body = if (abs - 1.0).abs() < 1e-9 {
            var.to_string()
        } else {
            format!("{}{var}", trim_num(abs))
        };
        if lhs.is_empty() {
            lhs.push_str(if coef < 0.0 { "−" } else { "" });
            lhs.push_str(&body);
        } else if coef < 0.0 {
            lhs.push_str(" − ");
            lhs.push_str(&body);
        } else {
            lhs.push_str(" + ");
            lhs.push_str(&body);
        }
    }
    if lhs.is_empty() {
        lhs.push('0');
    }
    let d_part = if d < 0.0 {
        format!("−{}", trim_num(d.abs()))
    } else {
        trim_num(d)
    };
    format!("{lhs} = {d_part}")
}

pub fn trim_num(v: f64) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let rounded = (v * 1_000_000.0).round() / 1_000_000.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{rounded:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Planar graph analysis and Euler faces
// ───────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct GraphFace {
    pub cycle: Vec<usize>,
    pub area: f64,
    pub bounded: bool,
    pub centroid: V2,
    /// 1-based display number assigned only to bounded faces.
    pub num: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct GraphAnalysis {
    pub n: usize,
    pub edge_count: usize,
    pub adj: Vec<Vec<usize>>,
    /// Deduplicated undirected edges expressed as vertex indices.
    pub edge_ends: Vec<(usize, usize)>,
    pub faces: Vec<GraphFace>,
    pub half_face: HashMap<(usize, usize), usize>,
    /// Pairs of bounded face indices whose regions share an edge.
    pub dual_edges: Vec<(usize, usize)>,
    /// Pairs of edge indices whose interiors cross (no shared endpoint).
    pub crossings: Vec<(usize, usize)>,
    pub comp_count: usize,
    pub is_connected: bool,
    /// Total faces including the outer face (0 for an empty graph).
    pub face_count: usize,
    /// `V − E + F`
    pub euler: i64,
    pub degree_sum: usize,
}

impl GraphAnalysis {
    pub fn bounded_faces(&self) -> Vec<&GraphFace> {
        self.faces.iter().filter(|f| f.bounded).collect()
    }
    pub fn bounded_count(&self) -> usize {
        self.faces.iter().filter(|f| f.bounded).count()
    }
    pub fn has_crossings(&self) -> bool {
        !self.crossings.is_empty()
    }
}

fn orient(a: V2, b: V2, c: V2) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

pub fn segments_cross(a: V2, b: V2, c: V2, d: V2) -> bool {
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    ((o1 > 1e-6 && o2 < -1e-6) || (o1 < -1e-6 && o2 > 1e-6))
        && ((o3 > 1e-6 && o4 < -1e-6) || (o3 < -1e-6 && o4 > 1e-6))
}

pub fn poly_centroid(pts: &[V2]) -> V2 {
    if pts.is_empty() {
        return (0.0, 0.0);
    }
    let mut area = 0.0;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        let cr = p.0 * q.1 - q.0 * p.1;
        area += cr;
        cx += (p.0 + q.0) * cr;
        cy += (p.1 + q.1) * cr;
    }
    if area.abs() < 1e-6 {
        let sx: f64 = pts.iter().map(|p| p.0).sum();
        let sy: f64 = pts.iter().map(|p| p.1).sum();
        return (sx / pts.len() as f64, sy / pts.len() as f64);
    }
    (cx / (3.0 * area), cy / (3.0 * area))
}

pub fn analyze_graph(vertices: &[V2], edges: &[(usize, usize)]) -> GraphAnalysis {
    let n = vertices.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut edge_ends: Vec<(usize, usize)> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for &(a, b) in edges {
        if a >= n || b >= n || a == b {
            continue;
        }
        let key = if a < b { (a, b) } else { (b, a) };
        if !seen.insert(key) {
            continue;
        }
        adj[a].push(b);
        adj[b].push(a);
        edge_ends.push((a, b));
    }
    // crossings between edges without shared endpoints
    let mut crossings: Vec<(usize, usize)> = Vec::new();
    for i in 0..edge_ends.len() {
        for j in (i + 1)..edge_ends.len() {
            let (a, b) = edge_ends[i];
            let (c, d) = edge_ends[j];
            if a == c || a == d || b == c || b == d {
                continue;
            }
            if segments_cross(vertices[a], vertices[b], vertices[c], vertices[d]) {
                crossings.push((i, j));
            }
        }
    }
    // connected components
    let mut comp = vec![-1i32; n];
    let mut comp_count = 0usize;
    for i in 0..n {
        if comp[i] >= 0 {
            continue;
        }
        let mut stack = vec![i];
        comp[i] = comp_count as i32;
        while let Some(u) = stack.pop() {
            for &v in &adj[u] {
                if comp[v] < 0 {
                    comp[v] = comp_count as i32;
                    stack.push(v);
                }
            }
        }
        comp_count += 1;
    }
    // sort neighbors by angle around each vertex (screen coordinates)
    for v in 0..n {
        adj[v].sort_by(|&p, &q| {
            let ap = (vertices[p].1 - vertices[v].1).atan2(vertices[p].0 - vertices[v].0);
            let aq = (vertices[q].1 - vertices[v].1).atan2(vertices[q].0 - vertices[v].0);
            ap.partial_cmp(&aq).unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    // half-edge face traversal
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut faces: Vec<GraphFace> = Vec::new();
    let mut half_face: HashMap<(usize, usize), usize> = HashMap::new();
    for u in 0..n {
        for idx_v in 0..adj[u].len() {
            let v = adj[u][idx_v];
            if visited.contains(&(u, v)) {
                continue;
            }
            let mut cycle: Vec<usize> = Vec::new();
            let mut cu = u;
            let mut cv = v;
            let mut guard = 0usize;
            while !visited.contains(&(cu, cv)) && guard < 8000 {
                visited.insert((cu, cv));
                cycle.push(cu);
                let list = &adj[cv];
                let pos = list.iter().position(|&x| x == cu).unwrap_or(0);
                let next_w = list[(pos + list.len() - 1) % list.len()];
                cu = cv;
                cv = next_w;
                guard += 1;
            }
            let mut area = 0.0;
            for i in 0..cycle.len() {
                let p = vertices[cycle[i]];
                let q = vertices[cycle[(i + 1) % cycle.len()]];
                area += p.0 * q.1 - q.0 * p.1;
            }
            area /= 2.0;
            let bounded = area > 1e-4;
            let pts: Vec<V2> = cycle.iter().map(|&i| vertices[i]).collect();
            let centroid = poly_centroid(&pts);
            let face_idx = faces.len();
            faces.push(GraphFace {
                cycle: cycle.clone(),
                area,
                bounded,
                centroid,
                num: None,
            });
            for i in 0..cycle.len() {
                half_face.insert((cycle[i], cycle[(i + 1) % cycle.len()]), face_idx);
            }
        }
    }
    let mut bounded_num = 0usize;
    for f in faces.iter_mut() {
        if f.bounded {
            bounded_num += 1;
            f.num = Some(bounded_num);
        }
    }
    // dual graph over bounded faces only (matching the legacy workbench)
    let mut dual_edges: Vec<(usize, usize)> = Vec::new();
    let mut dual_seen: HashSet<(usize, usize)> = HashSet::new();
    for &(a, b) in &edge_ends {
        let f1 = half_face.get(&(a, b)).copied();
        let f2 = half_face.get(&(b, a)).copied();
        if let (Some(f1), Some(f2)) = (f1, f2) {
            if f1 != f2 && faces[f1].bounded && faces[f2].bounded {
                let (lo, hi) = if f1 < f2 { (f1, f2) } else { (f2, f1) };
                if dual_seen.insert((lo, hi)) {
                    dual_edges.push((lo, hi));
                }
            }
        }
    }
    let bounded_count = faces.iter().filter(|f| f.bounded).count();
    let face_count = if n == 0 { 0 } else { bounded_count + 1 };
    let edge_count = edge_ends.len();
    let degree_sum: usize = adj.iter().map(|v| v.len()).sum();
    let is_connected = n > 0 && comp_count == 1;
    let euler = n as i64 - edge_count as i64 + face_count as i64;
    GraphAnalysis {
        n,
        edge_count,
        adj,
        edge_ends,
        faces,
        half_face,
        dual_edges,
        crossings,
        comp_count,
        is_connected,
        face_count,
        euler,
        degree_sum,
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Number theory
// ───────────────────────────────────────────────────────────────────────────

pub fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

pub fn totient(n: i64) -> i64 {
    let mut x = n.max(1);
    let mut result = x;
    let mut p = 2i64;
    while p * p <= x {
        if x % p == 0 {
            while x % p == 0 {
                x /= p;
            }
            result -= result / p;
        }
        p += 1;
    }
    if x > 1 {
        result -= result / x;
    }
    result
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModOrbit {
    pub m: i64,
    pub a: i64,
    pub seq: Vec<i64>,
    pub repeat_at: usize,
    pub next: i64,
    pub gcd: i64,
    pub phi: i64,
    pub invertible: bool,
    pub length: usize,
}

/// Multiplicative orbit of 1 modulo `m` under repeated multiplication by `a`.
pub fn mod_orbit(m: i64, a: i64) -> ModOrbit {
    let m = m.max(1);
    let a = a.rem_euclid(m);
    let g = gcd_i64(a, m);
    let mut seq: Vec<i64> = Vec::new();
    let mut seen: HashMap<i64, usize> = HashMap::new();
    let mut x = 1 % m;
    while !seen.contains_key(&x) {
        seen.insert(x, seq.len());
        seq.push(x);
        x = (x * a).rem_euclid(m);
    }
    let repeat_at = *seen.get(&x).unwrap_or(&0);
    let length = seq.len();
    ModOrbit {
        m,
        a,
        seq,
        repeat_at,
        next: x,
        gcd: g,
        phi: totient(m),
        invertible: g == 1,
        length,
    }
}

// ───────────────────────────────────────────────────────────────────────────
// 2×2 matrices
// ───────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat2 {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
}

impl Mat2 {
    pub const fn new(a: f64, b: f64, c: f64, d: f64) -> Self {
        Self { a, b, c, d }
    }
    #[inline]
    fn canonical(self) -> mathnx_math::linalg::Mat2 {
        mathnx_math::linalg::Mat2::new([[self.a, self.b], [self.c, self.d]])
    }
    pub fn det(self) -> f64 {
        self.canonical().determinant()
    }
    pub fn trace(self) -> f64 {
        self.canonical().trace()
    }
    pub fn apply(self, v: V2) -> V2 {
        let r = self.canonical() * mathnx_math::linalg::Vec2::new(v.0, v.1);
        (r.x, r.y)
    }
    pub fn inverse(self) -> Option<Mat2> {
        let det = self.det();
        if det.abs() < 1e-9 {
            return None;
        }
        let inv = self.canonical().inverse()?;
        Some(Mat2::new(
            inv.0[0][0],
            inv.0[0][1],
            inv.0[1][0],
            inv.0[1][1],
        ))
    }
    pub fn eigen(self) -> EigenInfo {
        let tr = self.trace();
        let det = self.det();
        let disc = tr * tr - 4.0 * det;
        if disc > 1e-7 {
            let r = disc.sqrt();
            let l1 = (tr + r) / 2.0;
            let l2 = (tr - r) / 2.0;
            EigenInfo {
                kind: EigenKind::Real,
                trace: tr,
                det,
                disc,
                l1,
                l2,
                re: l1,
                im: 0.0,
                rows: vec![
                    (l1, eigenvector_for(l1, self.a, self.b, self.c, self.d)),
                    (l2, eigenvector_for(l2, self.a, self.b, self.c, self.d)),
                ],
            }
        } else if disc.abs() <= 1e-7 {
            let l = tr / 2.0;
            EigenInfo {
                kind: EigenKind::Repeated,
                trace: tr,
                det,
                disc,
                l1: l,
                l2: l,
                re: l,
                im: 0.0,
                rows: vec![(l, eigenvector_for(l, self.a, self.b, self.c, self.d))],
            }
        } else {
            let re = tr / 2.0;
            let im = (-disc).sqrt() / 2.0;
            EigenInfo {
                kind: EigenKind::Complex,
                trace: tr,
                det,
                disc,
                l1: re,
                l2: re,
                re,
                im,
                rows: Vec::new(),
            }
        }
    }
    pub fn classification(self) -> &'static str {
        classify_matrix(&self.eigen())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EigenKind {
    Real,
    Repeated,
    Complex,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EigenInfo {
    pub kind: EigenKind,
    pub trace: f64,
    pub det: f64,
    pub disc: f64,
    pub l1: f64,
    pub l2: f64,
    pub re: f64,
    pub im: f64,
    /// `(eigenvalue, direction vector)` pairs for real/repeated cases.
    pub rows: Vec<(f64, V2)>,
}

pub fn eigenvector_for(lambda: f64, a: f64, b: f64, c: f64, d: f64) -> V2 {
    if b.abs() > 1e-6 {
        (b, lambda - a)
    } else if c.abs() > 1e-6 {
        (lambda - d, c)
    } else if (a - d).abs() < 1e-6 {
        (1.0, 0.0)
    } else if a > d {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    }
}

pub fn classify_matrix(eig: &EigenInfo) -> &'static str {
    let det = eig.det;
    if det.abs() < 1e-6 {
        "Singular · collapses area"
    } else if (det - 1.0).abs() < 1e-6 && eig.kind != EigenKind::Real {
        "Area-preserving rotation"
    } else if (det - 1.0).abs() < 1e-6 {
        "Area-preserving"
    } else if (det + 1.0).abs() < 1e-6 {
        "Area-preserving reflection"
    } else if eig.kind == EigenKind::Complex {
        if det > 0.0 {
            if (det - 1.0).abs() < 0.05 {
                "Rotation"
            } else {
                "Rotation + scale"
            }
        } else {
            "Rotation + reflection"
        }
    } else if eig.kind == EigenKind::Repeated {
        "Repeated eigenvalue"
    } else if eig.l1 * eig.l2 < 0.0 {
        "Saddle · flips orientation"
    } else if det < 0.0 {
        "Flips orientation"
    } else {
        "Stretch / squash"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn complex_arithmetic_and_maps() {
        let z = Complex::new(2.0, 3.0);
        let w = Complex::new(1.0, 4.0);
        let p = z.mul(w);
        assert!(close(p.re, -10.0, 1e-9) && close(p.im, 11.0, 1e-9));
        let q = Complex::new(5.0, 10.0).div(Complex::new(2.0, 1.0));
        assert!(close(q.re, 4.0, 1e-9) && close(q.im, 3.0, 1e-9));
        let sq = complex_map("z2", Complex::new(1.0, 1.0)).unwrap();
        assert!(close(sq.re, 0.0, 1e-9) && close(sq.im, 2.0, 1e-9));
        let inv = complex_map("inv", Complex::new(0.0, 1.0)).unwrap();
        assert!(close(inv.re, 0.0, 1e-9) && close(inv.im, -1.0, 1e-9));
        assert!(complex_map("inv", Complex::new(0.0, 0.0)).is_none());
        let c = complex_map("conj", Complex::new(3.0, -2.0)).unwrap();
        assert!(close(c.re, 3.0, 1e-9) && close(c.im, 2.0, 1e-9));
        assert!(close(Complex::new(3.0, 4.0).norm(), 5.0, 1e-9));
        assert!(close(Complex::new(0.0, 1.0).arg_deg(), 90.0, 1e-9));
    }

    #[test]
    fn quaternion_algebra_and_rotation() {
        let q = quat_from_axis_angle([0.0, 0.0, 1.0], 90.0);
        let v = quat_rotate_vec(q, [1.0, 0.0, 0.0]);
        assert!(close(v[0], 0.0, 1e-9) && close(v[1], 1.0, 1e-9) && close(v[2], 0.0, 1e-9));
        let qx = quat_from_axis_angle([1.0, 0.0, 0.0], 90.0);
        let vy = quat_rotate_vec(qx, [0.0, 1.0, 0.0]);
        assert!(close(vy[0], 0.0, 1e-9) && close(vy[1], 0.0, 1e-9) && close(vy[2], 1.0, 1e-9));
        let diag = quat_from_axis_angle([1.0, 1.0, 1.0], 120.0);
        let vd = quat_rotate_vec(diag, [1.0, 0.0, 0.0]);
        assert!(close(vd[0], 0.0, 1e-9) && close(vd[1], 1.0, 1e-9) && close(vd[2], 0.0, 1e-9));
        // q and -q encode the same rotation
        let neg = quat_scale(q, -1.0);
        let vn = quat_rotate_vec(neg, [1.0, 0.0, 0.0]);
        assert!(close(vn[1], 1.0, 1e-9));
        // Hamilton basis product and norm
        let ij = quat_mul([0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(ij, [0.0, 0.0, 0.0, 1.0]);
        let ji = quat_mul([0.0, 0.0, 1.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(ji, [0.0, 0.0, 0.0, -1.0]);
        let n = quat_mul([1.0, 2.0, 3.0, 4.0], [1.0, -2.0, -3.0, -4.0]);
        assert!(close(n[0], 30.0, 1e-9) && close(quat_norm(n), 30.0, 1e-9));
        // composition: 180° = 90° * 90°
        let half = quat_from_axis_angle([0.0, 0.0, 1.0], 90.0);
        let full = quat_compose(half, half);
        let vf = quat_rotate_vec(full, [1.0, 0.0, 0.0]);
        assert!(close(vf[0], -1.0, 1e-9) && close(vf[1], 0.0, 1e-9));
    }

    #[test]
    fn triangle_centres_and_section_formula() {
        let a = (0.0, 0.0);
        let b = (3.0, 0.0);
        let c = (0.0, 4.0);
        let s = solve_triangle(a, b, c);
        assert!(close(s.area, 6.0, 1e-9));
        assert!(close(s.a, 5.0, 1e-9));
        assert!(close(s.b, 4.0, 1e-9));
        assert!(close(s.c, 3.0, 1e-9));
        assert!(close(s.centroid.0, 1.0, 1e-9) && close(s.centroid.1, 4.0 / 3.0, 1e-9));
        let o = s.circumcenter.unwrap();
        assert!(close(o.0, 1.5, 1e-9) && close(o.1, 2.0, 1e-9));
        assert!(close(s.circumradius, 2.5, 1e-9));
        let h = s.orthocenter.unwrap();
        assert!(close(h.0, 0.0, 1e-9) && close(h.1, 0.0, 1e-9));
        let i = s.incenter.unwrap();
        assert!(close(i.0, 1.0, 1e-9) && close(i.1, 1.0, 1e-9));
        assert!(close(s.inradius, 1.0, 1e-9));
        assert!(close(s.angles.0, 90.0, 1e-6));
        assert!(close(s.angles.1 + s.angles.2, 90.0, 1e-6));
        // angle bisector theorem: BD/DC = AB/AC = 3/4
        let d = s.bisector_a.unwrap();
        assert!(close(d.0, 12.0 / 7.0, 1e-9) && close(d.1, 12.0 / 7.0, 1e-9));
        let bd = dist2(b, d);
        let dc = dist2(d, c);
        assert!(close(bd / dc, 3.0 / 4.0, 1e-9));
        // collinear degeneracy
        let deg = solve_triangle((0.0, 0.0), (1.0, 1.0), (2.0, 2.0));
        assert!(deg.degenerate);
        assert!(deg.circumcenter.is_none());
        assert!(deg.orthocenter.is_none());
        // section formula and midpoint
        let p = section_point((1.0, 2.0), (7.0, 5.0), 2.0, 1.0);
        assert!(close(p.0, 5.0, 1e-9) && close(p.1, 4.0, 1e-9));
        let mid = section_point((1.0, 2.0), (7.0, 5.0), 1.0, 1.0);
        assert!(close(mid.0, 4.0, 1e-9) && close(mid.1, 3.5, 1e-9));
    }

    #[test]
    fn conic_features_and_normalization() {
        let ellipse = ConicParams {
            kind: ConicKind::Ellipse,
            a: 5.0,
            b: 3.0,
            p: 1.5,
            h: 0.0,
            k: 0.0,
        };
        let f = conic_features(&ellipse);
        assert!(close(f.c, 4.0, 1e-9));
        assert!(close(f.eccentricity, 0.8, 1e-9));
        assert!(close(f.latus_rectum, 18.0 / 5.0, 1e-9));
        assert_eq!(f.foci.len(), 2);
        assert!(close(f.foci[0].0, 4.0, 1e-9));

        let hyper = ConicParams {
            kind: ConicKind::Hyperbola,
            a: 3.0,
            b: 4.0,
            p: 1.5,
            h: 0.0,
            k: 0.0,
        };
        let hf = conic_features(&hyper);
        assert!(close(hf.c, 5.0, 1e-9));
        assert!(close(hf.eccentricity, 5.0 / 3.0, 1e-9));
        assert!(close(hf.asymptote_slope.unwrap(), 4.0 / 3.0, 1e-9));

        let para = ConicParams {
            kind: ConicKind::Parabola,
            a: 5.0,
            b: 3.0,
            p: 3.0,
            h: 0.0,
            k: 0.0,
        };
        let pf = conic_features(&para);
        assert_eq!(pf.foci, vec![(3.0, 0.0)]);
        assert_eq!(pf.directrix_x, Some(-3.0));
        assert!(close(pf.latus_rectum, 12.0, 1e-9));

        let circle = ConicParams {
            kind: ConicKind::Circle,
            a: 5.0,
            b: 3.0,
            p: 1.5,
            h: 1.0,
            k: -2.0,
        };
        let cf = conic_features(&circle);
        assert_eq!(cf.center, (1.0, -2.0));
        assert!(cf.foci.is_empty());

        // normalization clamps b below a and keeps the curve inside the view
        let norm = normalize_conic(ConicParams {
            kind: ConicKind::Ellipse,
            a: 4.0,
            b: 9.0,
            p: 1.5,
            h: 99.0,
            k: -99.0,
        });
        assert!(norm.b <= norm.a - 0.5 + 1e-9);
        assert!(norm.b <= 8.0);
        assert!(norm.h.abs() <= 10.0 && norm.k.abs() <= 10.0);
    }

    #[test]
    fn plane_normal_distance_and_basis() {
        let d = plane_data(2.0, -3.0, 6.0, 14.0).unwrap();
        assert!(close(d.len, 7.0, 1e-9));
        assert!(close(d.distance, 2.0, 1e-9));
        assert!(close(d.foot.0, 4.0 / 7.0, 1e-9));
        assert!(close(d.foot.1, -6.0 / 7.0, 1e-9));
        assert!(close(d.foot.2, 12.0 / 7.0, 1e-9));
        assert!(close(vdot3(d.unit_normal, d.e1), 0.0, 1e-9));
        assert!(close(vdot3(d.unit_normal, d.e2), 0.0, 1e-9));
        assert!(close(vdot3(d.e1, d.e2), 0.0, 1e-9));
        assert!(close(vlen3(d.e1), 1.0, 1e-9));
        assert!(close(vlen3(d.e2), 1.0, 1e-9));
        assert!(plane_data(0.0, 0.0, 0.0, 5.0).is_none());
        assert_eq!(plane_equation(2.0, -3.0, 6.0, 14.0), "2x − 3y + 6z = 14");
        assert_eq!(plane_equation(1.0, 0.0, -1.0, 0.0), "x − z = 0");
    }

    #[test]
    fn graph_analysis_euler_faces_and_duals() {
        // single vertex: V - E + F = 1 - 0 + 1 = 2
        let single = analyze_graph(&[(100.0, 100.0)], &[]);
        assert_eq!(single.n, 1);
        assert_eq!(single.edge_count, 0);
        assert_eq!(single.face_count, 1);
        assert_eq!(single.euler, 2);
        assert!(single.is_connected);

        // square C4: V=4, E=4, F=2; one bounded face
        let square_pts = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let square_edges = [(0, 1), (1, 2), (2, 3), (3, 0)];
        let c4 = analyze_graph(&square_pts, &square_edges);
        assert_eq!(c4.n, 4);
        assert_eq!(c4.edge_count, 4);
        assert_eq!(c4.face_count, 2);
        assert_eq!(c4.bounded_count(), 1);
        assert_eq!(c4.euler, 2);
        assert_eq!(c4.degree_sum, 8);
        assert!(!c4.has_crossings());
        assert!(c4.faces.iter().any(|f| f.bounded && f.num == Some(1)));
        // duplicate/reversed edge is ignored
        let dup = analyze_graph(&square_pts, &[(0, 1), (1, 0), (1, 2), (2, 3), (3, 0)]);
        assert_eq!(dup.edge_count, 4);

        // K4 drawn with one vertex inside the outer triangle: 4 faces
        let k4_pts = [
            (360.0, 75.0),
            (195.0, 385.0),
            (525.0, 385.0),
            (360.0, 265.0),
        ];
        let k4_edges = [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)];
        let k4 = analyze_graph(&k4_pts, &k4_edges);
        assert_eq!(k4.n, 4);
        assert_eq!(k4.edge_count, 6);
        assert_eq!(k4.bounded_count(), 3);
        assert_eq!(k4.face_count, 4);
        assert_eq!(k4.euler, 2);
        assert_eq!(k4.dual_edges.len(), 3);

        // tree path: F = 1, euler = 2, no bounded faces
        let tree_pts = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (30.0, 0.0)];
        let tree = analyze_graph(&tree_pts, &[(0, 1), (1, 2), (2, 3)]);
        assert_eq!(tree.edge_count, 3);
        assert_eq!(tree.face_count, 1);
        assert_eq!(tree.bounded_count(), 0);
        assert_eq!(tree.euler, 2);
        assert!(tree.is_connected);

        // graph with C=2 components: V - E + F = 1 + C
        let two = analyze_graph(
            &[
                (0.0, 0.0),
                (10.0, 0.0),
                (10.0, 10.0),
                (0.0, 10.0),
                (100.0, 0.0),
                (110.0, 0.0),
                (110.0, 10.0),
                (100.0, 10.0),
            ],
            &[
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
            ],
        );
        assert_eq!(two.comp_count, 2);
        assert!(!two.is_connected);
        assert_eq!(two.face_count, 3);
        assert_eq!(two.euler, 1 + 2);

        // crossing edges without shared endpoints are detected
        let bow = analyze_graph(
            &[(0.0, 0.0), (10.0, 10.0), (0.0, 10.0), (10.0, 0.0)],
            &[(0, 1), (2, 3)],
        );
        assert_eq!(bow.crossings.len(), 1);
        assert!(bow.has_crossings());

        // cube preset
        let cube_pts = [
            (170.0, 85.0),
            (550.0, 85.0),
            (550.0, 385.0),
            (170.0, 385.0),
            (255.0, 150.0),
            (465.0, 150.0),
            (465.0, 320.0),
            (255.0, 320.0),
        ];
        let cube_edges = [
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
        let cube = analyze_graph(&cube_pts, &cube_edges);
        assert_eq!(cube.edge_count, 12);
        assert_eq!(cube.bounded_count(), 5);
        assert_eq!(cube.face_count, 6);
        assert_eq!(cube.euler, 2);
        assert!(!cube.has_crossings());
    }

    #[test]
    fn number_theory_orbit_phi_and_gcd() {
        assert_eq!(gcd_i64(1071, 462), 21);
        assert_eq!(totient(36), 12);
        assert_eq!(totient(7), 6);
        let o = mod_orbit(7, 3);
        assert_eq!(o.seq, vec![1, 3, 2, 6, 4, 5]);
        assert_eq!(o.repeat_at, 0);
        assert_eq!(o.next, 1);
        assert_eq!(o.length, 6);
        assert_eq!(o.phi, 6);
        assert!(o.invertible);
        let non = mod_orbit(8, 2);
        assert_eq!(non.seq, vec![1, 2, 4, 0]);
        assert_eq!(non.repeat_at, 3);
        assert_eq!(non.next, 0);
        assert!(!non.invertible);
        assert_eq!(non.gcd, 2);
        assert_eq!(non.length, 4);
    }

    #[test]
    fn matrix_stats_eigenvalues_and_classification() {
        let m = Mat2::new(1.5, 1.0, 1.0, 1.5);
        assert!(close(m.det(), 1.25, 1e-9));
        assert!(close(m.trace(), 3.0, 1e-9));
        let e = m.eigen();
        assert_eq!(e.kind, EigenKind::Real);
        assert!(close(e.l1, 2.5, 1e-9) && close(e.l2, 0.5, 1e-9));
        assert_eq!(m.classification(), "Stretch / squash");
        // eigen-directions (1,1) and (1,-1)
        let v1 = e.rows[0].1;
        assert!(close(v1.0, 1.0, 1e-9) && close(v1.1, 1.0, 1e-9));
        let v2 = e.rows[1].1;
        assert!(close(v2.0, 1.0, 1e-9) && close(v2.1, -1.0, 1e-9));

        let r = Mat2::new(0.0, -1.0, 1.0, 0.0);
        let re = r.eigen();
        assert_eq!(re.kind, EigenKind::Complex);
        assert!(close(re.re, 0.0, 1e-9) && close(re.im, 1.0, 1e-9));
        assert_eq!(r.classification(), "Area-preserving rotation");

        let shear = Mat2::new(1.0, 1.0, 0.0, 1.0);
        assert_eq!(shear.eigen().kind, EigenKind::Repeated);
        let refl = Mat2::new(0.0, 1.0, 1.0, 0.0);
        assert_eq!(refl.det(), -1.0);
        assert_eq!(refl.classification(), "Area-preserving reflection");

        let collapse = Mat2::new(1.0, 0.5, 2.0, 1.0);
        assert!(close(collapse.det(), 0.0, 1e-9));
        assert_eq!(collapse.classification(), "Singular · collapses area");
        assert!(collapse.inverse().is_none());

        let inv = Mat2::new(4.0, 3.0, 2.0, 1.0).inverse().unwrap();
        assert!(close(inv.a, -0.5, 1e-9) && close(inv.b, 1.5, 1e-9));
        assert!(close(inv.c, 1.0, 1e-9) && close(inv.d, -2.0, 1e-9));
        let applied = Mat2::new(4.0, 1.0, 2.0, 3.0).apply((2.0, 3.0));
        assert!(close(applied.0, 11.0, 1e-9) && close(applied.1, 13.0, 1e-9));
    }
}
