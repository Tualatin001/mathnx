#![allow(clippy::all)]
//! 3D camera / orbit projection math plus small linear-map helpers.
//!
//! The camera projection and orbit code below is adapted from the RE/mathviz
//! crate (`crates/mathviz/src/platform/gfx3d.rs`, `crates/mathviz-core/src/matrix.rs`),
//! trimmed to pure Rust (no `web-sys` canvas calls) so it can be shared by the
//! wasm client, tests and any renderer (the Transform Lab renders SVG from these
//! projected coordinates).

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f64) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn normalized(self) -> V3 {
        let l = self.len();
        if l > 1e-12 {
            self.scale(1.0 / l)
        } else {
            V3::new(0.0, 0.0, 0.0)
        }
    }
}

/// A point in camera space (right, up, forward/depth).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CamPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Orbiting perspective camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub target: V3,
    pub azimuth: f64,
    pub elevation: f64,
    pub distance: f64,
    pub fov_y_deg: f64,
    pub near: f64,
}

impl Camera {
    pub fn eye(&self) -> V3 {
        let ce = self.elevation.cos();
        self.target.add(V3::new(
            self.distance * ce * self.azimuth.sin(),
            self.distance * self.elevation.sin(),
            self.distance * ce * self.azimuth.cos(),
        ))
    }

    pub fn basis(&self) -> (V3, V3, V3) {
        let eye = self.eye();
        let forward = self.target.sub(eye).normalized();
        let world_up = V3::new(0.0, 1.0, 0.0);
        let mut right = forward.cross(world_up);
        if right.len() < 1e-9 {
            right = V3::new(1.0, 0.0, 0.0);
        }
        right = right.normalized();
        let up = right.cross(forward).normalized();
        (right, up, forward)
    }

    pub fn to_camera(&self, p: V3) -> CamPoint {
        let eye = self.eye();
        let (right, up, forward) = self.basis();
        let d = p.sub(eye);
        CamPoint {
            x: d.dot(right),
            y: d.dot(up),
            z: d.dot(forward),
        }
    }

    /// Project a camera-space point to screen pixels and camera depth.
    pub fn project_cam(&self, c: CamPoint, w: f64, h: f64) -> Option<(f64, f64, f64)> {
        if c.z <= self.near {
            return None;
        }
        let f = 1.0 / (self.fov_y_deg.to_radians() * 0.5).tan();
        let aspect = if h > 0.0 { w / h } else { 1.0 };
        let ndc_x = (f / aspect) * c.x / c.z;
        let ndc_y = f * c.y / c.z;
        let sx = (ndc_x * 0.5 + 0.5) * w;
        let sy = (1.0 - (ndc_y * 0.5 + 0.5)) * h;
        Some((sx, sy, c.z))
    }

    pub fn project(&self, p: V3, w: f64, h: f64) -> Option<(f64, f64, f64)> {
        self.project_cam(self.to_camera(p), w, h)
    }

    /// Clip a 3D segment against the near plane and return projected endpoints.
    pub fn segment(&self, a: V3, b: V3, w: f64, h: f64) -> Option<((f64, f64), (f64, f64))> {
        let mut ca = self.to_camera(a);
        let mut cb = self.to_camera(b);
        if ca.z <= self.near && cb.z <= self.near {
            return None;
        }
        if ca.z <= self.near {
            let t = (self.near - ca.z) / (cb.z - ca.z);
            ca = CamPoint {
                x: ca.x + (cb.x - ca.x) * t,
                y: ca.y + (cb.y - ca.y) * t,
                z: self.near,
            };
        } else if cb.z <= self.near {
            let t = (self.near - cb.z) / (ca.z - cb.z);
            cb = CamPoint {
                x: cb.x + (ca.x - cb.x) * t,
                y: cb.y + (ca.y - cb.y) * t,
                z: self.near,
            };
        }
        let pa = self.project_cam(ca, w, h)?;
        let pb = self.project_cam(cb, w, h)?;
        Some(((pa.0, pa.1), (pb.0, pb.1)))
    }

    /// Clip a polygon against the near plane and project its vertices.
    pub fn project_polygon(&self, pts: &[V3], w: f64, h: f64) -> Vec<(f64, f64)> {
        if pts.is_empty() {
            return Vec::new();
        }
        let cam: Vec<CamPoint> = pts.iter().map(|&p| self.to_camera(p)).collect();
        let mut clipped: Vec<CamPoint> = Vec::with_capacity(cam.len() + 1);
        for i in 0..cam.len() {
            let a = cam[i];
            let b = cam[(i + 1) % cam.len()];
            let a_in = a.z > self.near;
            let b_in = b.z > self.near;
            if a_in {
                clipped.push(a);
            }
            if a_in != b_in {
                let t = (self.near - a.z) / (b.z - a.z);
                clipped.push(CamPoint {
                    x: a.x + (b.x - a.x) * t,
                    y: a.y + (b.y - a.y) * t,
                    z: self.near,
                });
            }
        }
        clipped
            .into_iter()
            .filter_map(|c| self.project_cam(c, w, h).map(|(x, y, _)| (x, y)))
            .collect()
    }
}

/// Orbit camera interaction state with clamped elevation and zoom distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Orbit {
    pub azimuth: f64,
    pub elevation: f64,
    pub distance: f64,
    pub min_distance: f64,
    pub max_distance: f64,
    pub min_elevation: f64,
    pub max_elevation: f64,
    pub target: V3,
    pub fov_y_deg: f64,
}

impl Orbit {
    pub fn new(azimuth: f64, elevation: f64, distance: f64) -> Self {
        Self {
            azimuth,
            elevation,
            distance,
            min_distance: 0.25,
            max_distance: 120.0,
            min_elevation: -1.45,
            max_elevation: 1.45,
            target: V3::new(0.0, 0.0, 0.0),
            fov_y_deg: 55.0,
        }
    }

    pub fn camera(&self) -> Camera {
        Camera {
            target: self.target,
            azimuth: self.azimuth,
            elevation: self.elevation,
            distance: self.distance,
            fov_y_deg: self.fov_y_deg,
            near: 0.05,
        }
    }

    pub fn eye(&self) -> V3 {
        self.camera().eye()
    }

    pub fn rotate(&mut self, dx_px: f64, dy_px: f64) {
        let sensitivity = 0.008;
        self.azimuth -= dx_px * sensitivity;
        self.elevation =
            (self.elevation + dy_px * sensitivity).clamp(self.min_elevation, self.max_elevation);
    }

    pub fn zoom(&mut self, factor: f64) {
        self.distance = (self.distance * factor).clamp(self.min_distance, self.max_distance);
    }
}

// ── 2D / 3D linear-map helpers (Transform Lab) ──────────────────────────────

/// Determinant of a 2×2 row-major matrix `[a, b, c, d]`.
pub fn det2(m: &[f64; 4]) -> f64 {
    m[0] * m[3] - m[1] * m[2]
}

pub fn trace2(m: &[f64; 4]) -> f64 {
    m[0] + m[3]
}

/// Blend between the identity and `m` by `t` ∈ [0, 1].
pub fn blend2(m: &[f64; 4], t: f64) -> [f64; 4] {
    [
        1.0 + (m[0] - 1.0) * t,
        m[1] * t,
        m[2] * t,
        1.0 + (m[3] - 1.0) * t,
    ]
}

/// Apply a 2×2 matrix `[a, b, c, d]` to a vector.
pub fn apply2(m: &[f64; 4], x: f64, y: f64) -> (f64, f64) {
    (m[0] * x + m[1] * y, m[2] * x + m[3] * y)
}

/// Eigenvalues of a real 2×2 matrix: `(re1, im1, re2, im2)`.
pub fn eigenvalues2(m: &[f64; 4]) -> (f64, f64, f64, f64) {
    let tr = trace2(m);
    let det = det2(m);
    let disc = tr * tr - 4.0 * det;
    if disc >= -1e-9 {
        let sq = disc.max(0.0).sqrt();
        ((tr + sq) / 2.0, 0.0, (tr - sq) / 2.0, 0.0)
    } else {
        let re = tr / 2.0;
        let im = (-disc).sqrt() / 2.0;
        (re, im, re, -im)
    }
}

/// Determinant of a 3×3 row-major matrix.
pub fn det3(m: &[f64; 9]) -> f64 {
    m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6])
        + m[2] * (m[3] * m[7] - m[4] * m[6])
}

pub fn trace3(m: &[f64; 9]) -> f64 {
    m[0] + m[4] + m[8]
}

pub fn blend3(m: &[f64; 9], t: f64) -> [f64; 9] {
    let mut out = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            let i = r * 3 + c;
            let ident = if r == c { 1.0 } else { 0.0 };
            out[i] = ident + (m[i] - ident) * t;
        }
    }
    out
}

/// Apply a 3×3 row-major matrix to a 3-vector.
pub fn apply3(m: &[f64; 9], v: [f64; 3]) -> [f64; 3] {
    [
        m[0] * v[0] + m[1] * v[1] + m[2] * v[2],
        m[3] * v[0] + m[4] * v[1] + m[5] * v[2],
        m[6] * v[0] + m[7] * v[1] + m[8] * v[2],
    ]
}

/// Round to at most `digits` decimals and drop trailing zeros (JS-ish `fmt`).
pub fn fmt_num(v: f64, digits: usize) -> String {
    if v.is_nan() {
        return "undefined".into();
    }
    if !v.is_finite() {
        return if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    let factor = 10f64.powi(digits as i32);
    let mut r = (v * factor).round() / factor;
    if r == 0.0 {
        r = 0.0;
    }
    let s = format!("{r}");
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

/// `(x, y)` → linear expression string, e.g. `1.5x − y` (mirrors transform.js).
pub fn linear_expr2(a: f64, b: f64) -> String {
    let x_part = if a == 0.0 {
        String::new()
    } else if a == 1.0 {
        "x".into()
    } else if a == -1.0 {
        "−x".into()
    } else {
        format!("{}x", fmt_num(a, 2))
    };
    let mut out = x_part.clone();
    if b != 0.0 {
        let abs = b.abs();
        let coeff = if (abs - 1.0).abs() < 1e-12 {
            String::new()
        } else {
            fmt_num(abs, 2)
        };
        if x_part.is_empty() {
            out.push_str(if b < 0.0 { "−" } else { "" });
            out.push_str(&coeff);
            out.push('y');
        } else {
            out.push_str(if b < 0.0 { " − " } else { " + " });
            out.push_str(&coeff);
            out.push('y');
        }
    }
    if out.is_empty() {
        "0".into()
    } else {
        out
    }
}

/// `(x, y, z)` → linear expression string.
pub fn linear_expr3(a: f64, b: f64, c: f64) -> String {
    let mut out = String::new();
    for (coef, name) in [(a, "x"), (b, "y"), (c, "z")] {
        if coef.abs() < 1e-12 {
            continue;
        }
        let abs = coef.abs();
        let coeff = if (abs - 1.0).abs() < 1e-9 {
            String::new()
        } else {
            fmt_num(abs, 2)
        };
        if out.is_empty() {
            if coef < 0.0 {
                out.push('−');
            }
            out.push_str(&coeff);
            out.push_str(name);
        } else {
            out.push_str(if coef < 0.0 { " − " } else { " + " });
            out.push_str(&coeff);
            out.push_str(name);
        }
    }
    if out.is_empty() {
        "0".into()
    } else {
        out
    }
}

/// Screen-space projection helper that maps math `(x, y, z)` (z up) into the
/// camera's Y-up world. Used by the Transform Lab SVG renderer.
pub fn math_to_world(p: [f64; 3]) -> V3 {
    V3::new(p[0], p[2], p[1])
}

pub fn orbit_camera(yaw: f64, pitch: f64, zoom: f64, base_distance: f64) -> Orbit {
    let distance = (base_distance / zoom.clamp(0.5, 2.5)).max(0.05);
    let mut orbit = Orbit::new(yaw, pitch, distance);
    orbit.min_elevation = -0.12;
    orbit.max_elevation = 1.25;
    orbit.fov_y_deg = 48.0;
    orbit
}

/// Project a math-space point through the orbit camera.
pub fn project_math(orbit: &Orbit, p: [f64; 3], w: f64, h: f64) -> Option<(f64, f64, f64)> {
    orbit.camera().project(math_to_world(p), w, h)
}

/// Projected segment helper for math-space endpoints.
pub fn project_segment_math(
    orbit: &Orbit,
    a: [f64; 3],
    b: [f64; 3],
    w: f64,
    h: f64,
) -> Option<((f64, f64), (f64, f64))> {
    orbit
        .camera()
        .segment(math_to_world(a), math_to_world(b), w, h)
}

/// Projected polygon helper for math-space vertices.
pub fn project_polygon_math(orbit: &Orbit, pts: &[[f64; 3]], w: f64, h: f64) -> Vec<(f64, f64)> {
    let wp: Vec<V3> = pts.iter().map(|&p| math_to_world(p)).collect();
    orbit.camera().project_polygon(&wp, w, h)
}

#[allow(dead_code)]
pub const TWO_PI: f64 = 2.0 * PI;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_math_basics() {
        let a = V3::new(1.0, 2.0, 3.0);
        let b = V3::new(4.0, 5.0, 6.0);
        assert_eq!(a.add(b), V3::new(5.0, 7.0, 9.0));
        assert_eq!(a.sub(b), V3::new(-3.0, -3.0, -3.0));
        assert!((a.dot(b) - 32.0).abs() < 1e-12);
        assert_eq!(
            V3::new(1.0, 0.0, 0.0).cross(V3::new(0.0, 1.0, 0.0)),
            V3::new(0.0, 0.0, 1.0)
        );
        assert!((V3::new(3.0, 4.0, 0.0).len() - 5.0).abs() < 1e-12);
    }

    #[test]
    fn camera_projects_target_to_center() {
        let orbit = Orbit::new(0.0, 0.0, 5.0);
        let cam = orbit.camera();
        let (sx, sy, z) = cam.project(V3::new(0.0, 0.0, 0.0), 800.0, 600.0).unwrap();
        assert!((sx - 400.0).abs() < 1e-6);
        assert!((sy - 300.0).abs() < 1e-6);
        assert!((z - 5.0).abs() < 1e-6);
    }

    #[test]
    fn orbit_rotate_and_zoom_clamp() {
        let mut o = Orbit::new(0.0, 0.0, 5.0);
        o.min_elevation = -0.12;
        o.max_elevation = 1.25;
        o.rotate(100.0, -1000.0);
        assert!((o.azimuth + 0.8).abs() < 1e-9);
        assert!((o.elevation + 0.12).abs() < 1e-9);
        o.zoom(0.01);
        assert!((o.distance - 0.25).abs() < 1e-9);
        o.zoom(1000.0);
        assert!((o.distance - 120.0).abs() < 1e-9);
    }

    #[test]
    fn near_plane_segment_and_polygon_clip() {
        let orbit = Orbit::new(0.0, 0.0, 5.0);
        let cam = orbit.camera();
        // Behind the camera vs in front should clip to near plane, not panic.
        let seg = cam.segment(
            V3::new(0.0, 0.0, -15.0),
            V3::new(0.0, 0.0, 0.0),
            640.0,
            480.0,
        );
        assert!(seg.is_some());
        let poly = cam.project_polygon(
            &[
                V3::new(-1.0, -1.0, 0.0),
                V3::new(1.0, -1.0, 0.0),
                V3::new(1.0, 1.0, 0.0),
                V3::new(-1.0, 1.0, 0.0),
            ],
            640.0,
            480.0,
        );
        assert_eq!(poly.len(), 4);
    }

    #[test]
    fn math_mapping_and_projection_center() {
        let orbit = orbit_camera(0.0, 0.0, 1.0, 5.0);
        let (sx, sy, _) = project_math(&orbit, [0.0, 0.0, 0.0], 700.0, 500.0).unwrap();
        assert!((sx - 350.0).abs() < 1e-6);
        assert!((sy - 250.0).abs() < 1e-6);
    }

    #[test]
    fn matrix_helpers_and_eigenvalues() {
        let rot = [0.0, -1.0, 1.0, 0.0];
        assert!((det2(&rot) - 1.0).abs() < 1e-12);
        assert!((trace2(&rot)).abs() < 1e-12);
        let (r1, i1, r2, i2) = eigenvalues2(&rot);
        assert!((r1).abs() < 1e-12 && (i1 - 1.0).abs() < 1e-12);
        assert!((r2).abs() < 1e-12 && (i2 + 1.0).abs() < 1e-12);
        let b = blend2(&[2.0, 0.0, 0.0, 0.5], 0.5);
        assert_eq!(b, [1.5, 0.0, 0.0, 0.75]);
        assert_eq!(apply2(&rot, 2.0, 1.0), (-1.0, 2.0));

        let shear = [1.0, 1.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        assert!((det3(&shear) - 1.0).abs() < 1e-12);
        assert!((trace3(&shear) - 3.0).abs() < 1e-12);
        assert_eq!(apply3(&shear, [1.0, 2.0, 4.0]), [5.0, 2.0, 4.0]);
        let ident_blend = blend3(&[2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0], 0.0);
        assert_eq!(ident_blend, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn linear_expr_formatting() {
        assert_eq!(linear_expr2(1.5, 0.5), "1.5x + 0.5y");
        assert_eq!(linear_expr2(0.0, -1.0), "−y");
        assert_eq!(linear_expr2(0.0, 0.0), "0");
        assert_eq!(linear_expr2(1.0, -0.25), "x − 0.25y");
        assert_eq!(linear_expr3(1.0, 0.0, -0.5), "x − 0.5z");
        assert_eq!(linear_expr3(0.0, 0.0, 0.0), "0");
        assert_eq!(fmt_num(-0.0, 2), "0");
    }
}
