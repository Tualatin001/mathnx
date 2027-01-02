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
//!
//! ```
//! use mathnx_gfx::{camera3::{Camera3, Ray}, Vec3};
//!
//! let cam = Camera3::new(Vec3::new(0.0, 0.0, 0.0), 0.4, 0.3, 5.0, 45.0);
//! let (x, y, depth) = cam.project(Vec3::new(0.0, 0.0, 0.0), 800.0, 600.0).unwrap();
//! assert!((x - 400.0).abs() < 1e-9 && depth > 0.0);
//! let hit = Ray::new(Vec3::new(0.0, 2.0, 5.0), Vec3::new(0.0, -1.0, 0.0))
//!     .intersect_plane_y(0.0)
//!     .unwrap();
//! assert!((hit.y).abs() < 1e-12);
//! ```
use crate::{Col, Vec2, Vec3};

/// Construct a 3D vector.
#[inline]
pub const fn v3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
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
pub fn shade_surface(base: Col, normal: Vec3, light: Vec3, view: Vec3, spec: f64) -> Col {
    let n = normal.normalized();
    let l = light.normalized();
    let v = view.normalized();
    let ndl = n.dot(l).abs(); // two-sided cloth
    let hemi = 0.34 + 0.10 * (n.y * 0.5 + 0.5) + 0.42 * ndl;
    let h = (l + v).normalized();
    let s = n.dot(h).abs().powf(22.0) * spec;
    Col::new(
        (base.r * hemi as f32 + s as f32 * 0.92).min(1.0),
        (base.g * hemi as f32 + s as f32 * 0.88).min(1.0),
        (base.b * hemi as f32 + s as f32 * 0.82).min(1.0),
        base.a,
    )
}

/// World-space ray for picking, camera projection and simple intersections.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin,
            direction: direction.normalized(),
        }
    }
    #[inline]
    pub fn at(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }
    /// Intersect with horizontal plane `y = plane_y`; returns hit point.
    pub fn intersect_plane_y(&self, plane_y: f64) -> Option<Vec3> {
        if self.direction.y.abs() < 1e-9 {
            return None;
        }
        let t = (plane_y - self.origin.y) / self.direction.y;
        if t < 0.0 {
            None
        } else {
            Some(self.at(t))
        }
    }
    /// Nearest positive intersection with a sphere; returns `(t, point)`.
    pub fn intersect_sphere(&self, center: Vec3, radius: f64) -> Option<(f64, Vec3)> {
        let oc = self.origin - center;
        let b = oc.dot(self.direction);
        let c = oc.dot(oc) - radius * radius;
        let disc = b * b - c;
        if disc < 0.0 {
            return None;
        }
        let sq = disc.sqrt();
        let t0 = -b - sq;
        let t1 = -b + sq;
        let t = if t0 >= 0.0 {
            t0
        } else if t1 >= 0.0 {
            t1
        } else {
            return None;
        };
        Some((t, self.at(t)))
    }
    /// Slab test against an axis-aligned box; returns `(t_enter, t_exit)`.
    pub fn intersect_aabb(&self, min: Vec3, max: Vec3) -> Option<(f64, f64)> {
        let mut tmin = 0.0_f64;
        let mut tmax = f64::INFINITY;
        for (o, d, lo, hi) in [
            (self.origin.x, self.direction.x, min.x, max.x),
            (self.origin.y, self.direction.y, min.y, max.y),
            (self.origin.z, self.direction.z, min.z, max.z),
        ] {
            if d.abs() < 1e-12 {
                if o < lo || o > hi {
                    return None;
                }
            } else {
                let mut t1 = (lo - o) / d;
                let mut t2 = (hi - o) / d;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                tmin = tmin.max(t1);
                tmax = tmax.min(t2);
                if tmin > tmax {
                    return None;
                }
            }
        }
        Some((tmin, tmax))
    }
}

impl Camera3 {
    /// Pointer ray through CSS pixel `(sx, sy)`.
    pub fn ray(&self, sx: f64, sy: f64, w: f64, h: f64) -> Ray {
        Ray::new(self.eye(), self.ray_dir(sx, sy, w, h))
    }
}

/// 2D pan/zoom camera used by plots, graph studios and scientific canvases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2 {
    pub center: Vec2,
    pub scale: f64,
    pub min_scale: f64,
    pub max_scale: f64,
}

impl Camera2 {
    pub fn new(center: Vec2, scale: f64) -> Self {
        Self {
            center,
            scale: scale.max(1e-6),
            min_scale: 1e-4,
            max_scale: 1e6,
        }
    }
    /// Fit the world-space rectangle `[xmin,xmax]×[ymin,ymax]` into `w×h`
    /// pixels with uniform scale and `padding` pixels on each side.
    pub fn fit(xmin: f64, xmax: f64, ymin: f64, ymax: f64, w: f64, h: f64, padding: f64) -> Self {
        let iw = (w - 2.0 * padding).max(1.0);
        let ih = (h - 2.0 * padding).max(1.0);
        let sx = iw / (xmax - xmin).abs().max(1e-9);
        let sy = ih / (ymax - ymin).abs().max(1e-9);
        let mut cam = Self::new(
            Vec2::new((xmin + xmax) * 0.5, (ymin + ymax) * 0.5),
            sx.min(sy),
        );
        cam.min_scale = cam.scale / 256.0;
        cam.max_scale = cam.scale * 256.0;
        cam
    }
    pub fn to_screen(&self, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
        (
            w * 0.5 + (x - self.center.x) * self.scale,
            h * 0.5 - (y - self.center.y) * self.scale,
        )
    }
    pub fn to_world(&self, px: f64, py: f64, w: f64, h: f64) -> (f64, f64) {
        (
            self.center.x + (px - w * 0.5) / self.scale,
            self.center.y - (py - h * 0.5) / self.scale,
        )
    }
    pub fn bounds(&self, w: f64, h: f64) -> (f64, f64, f64, f64) {
        (
            self.center.x - w / (2.0 * self.scale),
            self.center.x + w / (2.0 * self.scale),
            self.center.y - h / (2.0 * self.scale),
            self.center.y + h / (2.0 * self.scale),
        )
    }
    /// Zoom around a screen-space anchor so the world point under the pointer
    /// stays fixed.
    pub fn zoom_at(&mut self, factor: f64, sx: f64, sy: f64, w: f64, h: f64) {
        if factor <= 0.0 || !factor.is_finite() {
            return;
        }
        let before = self.to_world(sx, sy, w, h);
        self.scale = (self.scale * factor).clamp(self.min_scale, self.max_scale);
        let after = self.to_world(sx, sy, w, h);
        self.center.x += before.0 - after.0;
        self.center.y += before.1 - after.1;
    }
    pub fn pan_by_pixels(&mut self, dx: f64, dy: f64) {
        self.center.x -= dx / self.scale;
        self.center.y += dy / self.scale;
    }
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

    #[test]
    fn ray_intersections_and_camera2_zoom() {
        let cam = Camera3::new(Vec3::ZERO, 0.34, 0.42, 6.0, 50.0);
        let ray = cam.ray(400.0, 300.0, 800.0, 600.0);
        let hit = ray.intersect_plane_y(0.0).unwrap();
        assert!(hit.x.abs() < 1e-6 && hit.z.abs() < 1e-6);
        let sphere = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let (t, p) = sphere.intersect_sphere(Vec3::ZERO, 1.0).unwrap();
        assert!((t - 4.0).abs() < 1e-9 && (p.z - 1.0).abs() < 1e-9);
        assert!(
            Ray::new(Vec3::new(3.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0))
                .intersect_sphere(Vec3::ZERO, 1.0)
                .is_none()
        );
        let ray_box = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let (t0, t1) = ray_box
            .intersect_aabb(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0))
            .unwrap();
        assert!((t0 - 4.0).abs() < 1e-9 && (t1 - 6.0).abs() < 1e-9);

        let mut c2 = Camera2::fit(-10.0, 10.0, -5.0, 5.0, 800.0, 600.0, 40.0);
        let (sx, sy) = c2.to_screen(0.0, 0.0, 800.0, 600.0);
        assert!((sx - 400.0).abs() < 1e-9 && (sy - 300.0).abs() < 1e-9);
        let before = c2.to_world(520.0, 280.0, 800.0, 600.0);
        c2.zoom_at(2.0, 520.0, 280.0, 800.0, 600.0);
        let after = c2.to_world(520.0, 280.0, 800.0, 600.0);
        assert!((before.0 - after.0).abs() < 1e-9 && (before.1 - after.1).abs() < 1e-9);
        c2.pan_by_pixels(20.0, -10.0);
        let (x0, x1, y0, y1) = c2.bounds(800.0, 600.0);
        assert!(x1 > x0 && y1 > y0);
    }
}
