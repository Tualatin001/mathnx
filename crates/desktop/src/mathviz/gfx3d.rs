//! Shared 3D maths and orbiting camera for the native MathViz screens.
#![allow(dead_code)]
use eframe::egui::{Pos2, Rect};
use std::f64::consts::PI;

#[derive(Clone, Copy, Default, Debug)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl V3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn add(self, o: V3) -> V3 { V3::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn sub(self, o: V3) -> V3 { V3::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    pub fn mul(self, s: f64) -> V3 { V3::new(self.x * s, self.y * s, self.z * s) }
    pub fn dot(self, o: V3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { V3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f64 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-12 { self.mul(1.0 / l) } else { V3::default() } }
    pub fn lerp(self, o: V3, t: f64) -> V3 { self.add(o.sub(self).mul(t)) }
}

/// Orbit camera around the origin, matching the interactive web viewers.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
    pub fov: f64,
}
impl Default for Orbit {
    fn default() -> Self {
        Self { yaw: 0.62, pitch: 0.42, distance: 3.4, fov: 42.0 }
    }
}
impl Orbit {
    pub fn new(yaw: f64, pitch: f64, distance: f64, fov: f64) -> Self { Self { yaw, pitch, distance, fov } }
    pub fn handle(&mut self, ui: &eframe::egui::Ui, response: &eframe::egui::Response) {
        if response.dragged() {
            let d = response.drag_delta();
            self.yaw -= d.x as f64 * 0.008;
            self.pitch = (self.pitch + d.y as f64 * 0.006).clamp(-1.35, 1.35);
        }
        if response.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y) as f64;
            if scroll.abs() > 0.1 {
                self.distance = (self.distance * (-scroll * 0.0012).exp()).clamp(0.5, 400.0);
            }
        }
    }
    pub fn eye(&self) -> V3 {
        let cp = self.pitch.cos();
        V3::new(self.yaw.cos() * cp, self.pitch.sin(), self.yaw.sin() * cp).mul(self.distance)
    }
    pub fn basis(&self) -> (V3, V3, V3) {
        let eye = self.eye();
        let fwd = eye.mul(-1.0).norm();
        let right = fwd.cross(V3::new(0.0, 1.0, 0.0)).norm();
        let up = right.cross(fwd).norm();
        (eye, right, up)
    }
}

#[derive(Clone, Copy)]
pub struct Cam3 {
    pub eye: V3,
    pub right: V3,
    pub up: V3,
    pub fwd: V3,
    pub focal: f64,
    pub center: Pos2,
}
impl Cam3 {
    pub fn from_orbit(o: &Orbit, rect: Rect) -> Self {
        let (eye, right, up) = o.basis();
        let fwd = eye.mul(-1.0).norm();
        let focal = 0.5 * rect.height().min(rect.width()) as f64 / (o.fov.to_radians() * 0.5).tan();
        Self { eye, right, up, fwd, focal, center: rect.center() }
    }
    pub fn project(&self, p: V3) -> Option<(f32, f32, f32)> {
        let d = p.sub(self.eye);
        let z = d.dot(self.fwd);
        if z < 0.05 { return None; }
        let x = d.dot(self.right);
        let y = d.dot(self.up);
        Some((self.center.x + (x * self.focal / z) as f32, self.center.y - (y * self.focal / z) as f32, z as f32))
    }
    pub fn poly(&self, pts: &[V3]) -> Option<Vec<Pos2>> {
        let mut out = Vec::with_capacity(pts.len());
        for p in pts {
            let (x, y, _) = self.project(*p)?;
            out.push(Pos2::new(x, y));
        }
        Some(out)
    }
}

pub fn rad(deg: f64) -> f64 { deg * PI / 180.0 }
