#![allow(dead_code)]
//! Minimal 3D math layer for KINETICA.
//!
//! The paint engine is fundamentally 2D (GPU-instanced quads, triangles and
//! capsule lines), so 3D scenes are projected on the CPU and submitted through
//! the same `Painter`. That keeps one rendering path, one atlas and one set of
//! shaders while still giving custom models and games a proper perspective
//! camera, ray casting and depth utilities.
//!
//! Coordinate convention: right-handed, **+Y up**. A camera with `yaw = 0`
//! sits on +Z looking toward -Z at its target.
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub const ZERO: Vec3 = v3(0.0, 0.0, 0.0);
    pub const UP: Vec3 = v3(0.0, 1.0, 0.0);

    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn normalized(self) -> Vec3 {
        let l = self.length();
        if l > 1e-12 {
            self * (1.0 / l)
        } else {
            Vec3::ZERO
        }
    }
    pub fn lerp(self, o: Vec3, t: f64) -> Vec3 {
        self + (o - self) * t
    }
    pub fn xy(self) -> (f64, f64) {
        (self.x, self.y)
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f64) -> Vec3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// Orbit camera used by interactive 3D models (3D cloth, custom games).
///
/// `yaw` rotates around +Y, `pitch` tilts above the target, and `distance`
/// controls perspective scale. Projection is a standard pinhole model with a
/// vertical field of view; points behind the near plane are rejected.
#[derive(Clone, Copy, Debug)]
pub struct Camera3 {
    pub target: Vec3,
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    pub fov_deg: f64,
}

impl Camera3 {
    pub fn new(target: Vec3, yaw: f64, pitch: f64, distance: f64, fov_deg: f64) -> Self {
        Camera3 {
            target,
            yaw,
            pitch,
            distance,
            fov_deg,
        }
    }

    pub fn eye(&self) -> Vec3 {
        let cp = self.pitch.cos();
        self.target
            + v3(
                self.distance * cp * self.yaw.sin(),
                self.distance * self.pitch.sin(),
                self.distance * cp * self.yaw.cos(),
            )
    }

    /// Returns (right, up, forward) orthonormal camera axes.
    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let forward = (self.target - self.eye()).normalized();
        let right = forward.cross(Vec3::UP).normalized();
        let up = right.cross(forward).normalized();
        (right, up, forward)
    }

    /// Pinhole focal length in pixels for a viewport of height `h`.
    pub fn focal(&self, h: f64) -> f64 {
        0.5 * h / (self.fov_deg.to_radians() * 0.5).tan()
    }

    /// Project a world point to CSS pixels. Returns `(x, y, depth)` where depth
    /// is distance along the camera forward axis (larger = farther away).
    pub fn project(&self, p: Vec3, w: f64, h: f64) -> Option<(f64, f64, f64)> {
        let eye = self.eye();
        let (r, u, f) = self.basis();
        let rel = p - eye;
        let cz = rel.dot(f);
        if cz < 0.05 {
            return None;
        }
        let px = w * 0.5 + rel.dot(r) * self.focal(h) / cz;
        let py = h * 0.5 - rel.dot(u) * self.focal(h) / cz;
        if !px.is_finite() || !py.is_finite() || !cz.is_finite() {
            return None;
        }
        Some((px, py, cz))
    }

    /// Convert a CSS-pixel ray into a normalized world-space direction.
    pub fn ray_dir(&self, sx: f64, sy: f64, w: f64, h: f64) -> Vec3 {
        let (r, u, f) = self.basis();
        let k = 1.0 / self.focal(h);
        (f + r * ((sx - w * 0.5) * k) + u * ((h * 0.5 - sy) * k)).normalized()
    }

    /// Intersect the pointer ray with the horizontal plane `y = plane_y`.
    pub fn ray_plane_y(&self, sx: f64, sy: f64, w: f64, h: f64, plane_y: f64) -> Option<Vec3> {
        let o = self.eye();
        let d = self.ray_dir(sx, sy, w, h);
        if d.y.abs() < 1e-8 {
            return None;
        }
        let t = (plane_y - o.y) / d.y;
        if t <= 0.0 {
            return None;
        }
        Some(o + d * t)
    }

    /// Closest point to the pointer ray on a camera-facing plane through `pivot`.
    pub fn ray_camera_plane(&self, sx: f64, sy: f64, w: f64, h: f64, pivot: Vec3) -> Option<Vec3> {
        let o = self.eye();
        let d = self.ray_dir(sx, sy, w, h);
        let (_, _, f) = self.basis();
        let denom = d.dot(f);
        if denom.abs() < 1e-8 {
            return None;
        }
        let t = (pivot - o).dot(f) / denom;
        Some(o + d * t)
    }

    /// Orbit by pointer deltas in radians (usually scaled by the caller).
    pub fn orbit(&mut self, dyaw: f64, dpitch: f64) {
        self.yaw = (self.yaw + dyaw).rem_euclid(std::f64::consts::TAU);
        self.pitch = (self.pitch + dpitch).clamp(-1.25, 1.35);
    }

    /// Dolly in/out multiplicatively, clamped to a useful inspection range.
    pub fn dolly(&mut self, zoom_factor: f64) {
        self.distance = (self.distance * zoom_factor).clamp(1.2, 12.0);
    }
}

/// Blinn-style directional shading for cloth/shell meshes. `base` is multiplied
/// by hemispheric ambient + Lambert diffuse and a small view-dependent specular
/// lobe, returning an opaque colour ready for the triangle batch.
pub fn shade_surface(
    base: crate::gfx::Col,
    normal: Vec3,
    light: Vec3,
    view: Vec3,
    spec: f64,
) -> crate::gfx::Col {
    let n = normal.normalized();
    let l = light.normalized();
    let v = view.normalized();
    let ndl = n.dot(l).abs(); // two-sided cloth
    let hemi = 0.34 + 0.10 * (n.y * 0.5 + 0.5) + 0.42 * ndl;
    let h = (l + v).normalized();
    let s = n.dot(h).abs().powf(22.0) * spec;
    crate::gfx::Col::new(
        (base.r * hemi as f32 + s as f32 * 0.92).min(1.0),
        (base.g * hemi as f32 + s as f32 * 0.88).min(1.0),
        (base.b * hemi as f32 + s as f32 * 0.82).min(1.0),
        base.a,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_projects_target_to_center_and_orbits() {
        let mut cam = Camera3::new(Vec3::ZERO, 0.0, 0.0, 4.0, 40.0);
        let (x, y, z) = cam.project(Vec3::ZERO, 800.0, 600.0).unwrap();
        assert!((x - 400.0).abs() < 1e-9 && (y - 300.0).abs() < 1e-9 && (z - 4.0).abs() < 1e-9);
        cam.orbit(0.6, 0.3);
        let e = cam.eye();
        assert!((e.length() - 4.0).abs() < 1e-9);
        let hit = cam.ray_plane_y(400.0, 300.0, 800.0, 600.0, 0.0).unwrap();
        assert!(hit.x.abs() < 1e-6 && hit.z.abs() < 1e-6);
    }
}
