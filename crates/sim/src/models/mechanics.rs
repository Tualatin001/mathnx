//! Mechanics: a chaotic double pendulum, a 24-bob pendulum wave,
//! and a quincunx / Galton board that grows a bell curve in real time.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use std::collections::VecDeque;
use std::f64::consts::TAU;

// ═══════════════════════════════════════════════════════════════════════
//  04 · DOUBLE PENDULUM
// ═══════════════════════════════════════════════════════════════════════

pub struct DoublePendulum {
    gravity: f64,
    mass_ratio: f64,
    length_ratio: f64,
    damping: f64,
    th1: f64,
    th2: f64,
    w1: f64,
    w2: f64,
    trail: VecDeque<(f64, f64)>,
    scratch: Vec<(f64, f64)>,
    grab: Option<u8>,
    grab_last: f64,
    grab_w: f64,
    kick_dir: f64,
    scope_v: f64,
}

impl DoublePendulum {
    pub fn new() -> Self {
        let mut d = DoublePendulum {
            gravity: 9.81,
            mass_ratio: 1.0,
            length_ratio: 1.0,
            damping: 0.02,
            th1: 2.10,
            th2: 1.78,
            w1: 0.0,
            w2: 0.0,
            trail: VecDeque::with_capacity(1500),
            scratch: Vec::with_capacity(1500),
            grab: None,
            grab_last: 0.0,
            grab_w: 0.0,
            kick_dir: 1.0,
            scope_v: 0.0,
        };
        d.reset(800.0, 700.0);
        d
    }

    fn deriv(
        th1: f64,
        th2: f64,
        w1: f64,
        w2: f64,
        m2: f64,
        l2: f64,
        g: f64,
        damp: f64,
    ) -> (f64, f64) {
        let m1 = 1.0;
        let l1 = 1.0;
        let d = th1 - th2;
        let den = 2.0 * m1 + m2 - m2 * (2.0 * d).cos();
        let dw1 = (-g * (2.0 * m1 + m2) * th1.sin()
            - m2 * g * (th1 - 2.0 * th2).sin()
            - 2.0 * d.sin() * m2 * (w2 * w2 * l2 + w1 * w1 * l1 * d.cos()))
            / (l1 * den)
            - damp * w1;
        let dw2 = (2.0
            * d.sin()
            * (w1 * w1 * l1 * (m1 + m2) + g * (m1 + m2) * th1.cos() + w2 * w2 * l2 * m2 * d.cos()))
            / (l2 * den)
            - damp * w2;
        (dw1, dw2)
    }

    fn integrate(&mut self, dt: f64, record: bool) {
        let sub = 6;
        let h = dt / sub as f64;
        for _ in 0..sub {
            let (a1, a2) = Self::deriv(
                self.th1,
                self.th2,
                self.w1,
                self.w2,
                self.mass_ratio,
                self.length_ratio,
                self.gravity,
                self.damping,
            );
            let k1 = [self.w1, self.w2, a1, a2];
            let (b1, b2) = Self::deriv(
                self.th1 + 0.5 * h * k1[0],
                self.th2 + 0.5 * h * k1[1],
                self.w1 + 0.5 * h * k1[2],
                self.w2 + 0.5 * h * k1[3],
                self.mass_ratio,
                self.length_ratio,
                self.gravity,
                self.damping,
            );
            let k2 = [self.w1 + 0.5 * h * k1[2], self.w2 + 0.5 * h * k1[3], b1, b2];
            let (c1, c2) = Self::deriv(
                self.th1 + 0.5 * h * k2[0],
                self.th2 + 0.5 * h * k2[1],
                self.w1 + 0.5 * h * k2[2],
                self.w2 + 0.5 * h * k2[3],
                self.mass_ratio,
                self.length_ratio,
                self.gravity,
                self.damping,
            );
            let k3 = [self.w1 + 0.5 * h * k2[2], self.w2 + 0.5 * h * k2[3], c1, c2];
            let (d1, d2) = Self::deriv(
                self.th1 + h * k3[0],
                self.th2 + h * k3[1],
                self.w1 + h * k3[2],
                self.w2 + h * k3[3],
                self.mass_ratio,
                self.length_ratio,
                self.gravity,
                self.damping,
            );
            let k4 = [self.w1 + h * k3[2], self.w2 + h * k3[3], d1, d2];
            self.th1 += h / 6.0 * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0]);
            self.th2 += h / 6.0 * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1]);
            self.w1 += h / 6.0 * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2]);
            self.w2 += h / 6.0 * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3]);
            self.w1 = self.w1.clamp(-30.0, 30.0);
            self.w2 = self.w2.clamp(-30.0, 30.0);
        }
        if record {
            let (bx, by) = self.bob2_pos();
            let push = match self.trail.back() {
                None => true,
                Some(l) => (l.0 - bx).powi(2) + (l.1 - by).powi(2) > 0.013 * 0.013,
            };
            if push {
                self.trail.push_back((bx, by));
                if self.trail.len() > 1500 {
                    self.trail.pop_front();
                }
            }
        }
        self.scope_v = self.th2.to_degrees();
    }

    fn bob1_pos(&self) -> (f64, f64) {
        (self.th1.sin(), self.th1.cos())
    }
    fn bob2_pos(&self) -> (f64, f64) {
        let (x1, y1) = self.bob1_pos();
        let l2 = self.length_ratio;
        (x1 + l2 * self.th2.sin(), y1 + l2 * self.th2.cos())
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.th1 = 2.10;
        self.th2 = 1.78;
        self.w1 = 0.0;
        self.w2 = 0.0;
        self.trail.clear();
        self.grab = None;
        self.grab_w = 0.0;
        // pre-roll so the chaotic ribbon already blooms on arrival
        for _ in 0..132 {
            self.integrate(1.0 / 60.0, true);
        }
        self.scope_v = self.th2.to_degrees();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "gravity" => self.gravity = value,
            "mass_ratio" => self.mass_ratio = value,
            "length_ratio" => {
                self.length_ratio = value;
                self.trail.clear();
                self.grab = None;
            }
            "damping" => self.damping = value,
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "kick" {
            let d = self.kick_dir;
            self.kick_dir = -self.kick_dir;
            self.w1 += 2.3 * d;
            self.w2 -= 4.8 * d;
        }
    }

    fn view(w: f64, h: f64, lr: f64) -> (f64, f64, f64) {
        let denom = 1.0 + lr;
        let scale = (w * 0.475 / denom).min(h * 0.60 / denom);
        (scale, w * 0.5, h * 0.315)
    }

    fn pointer_grab(&mut self, input: &Input, w: f64, h: f64, dt: f64) -> bool {
        let (scale, cx, cy) = Self::view(w, h, self.length_ratio);
        let (x1, y1) = self.bob1_pos();
        let (x2, y2) = self.bob2_pos();
        let p1 = (cx + x1 * scale, cy + y1 * scale);
        let p2 = (cx + x2 * scale, cy + y2 * scale);
        if input.pressed && self.grab.is_none() {
            let d2 = (p2.0 - input.x).powi(2) + (p2.1 - input.y).powi(2);
            let d1 = (p1.0 - input.x).powi(2) + (p1.1 - input.y).powi(2);
            if d2 < 48.0 * 48.0 && d2 <= d1 {
                self.grab = Some(2);
                self.grab_last = (input.x - p1.0).atan2(input.y - p1.1);
                self.grab_w = 0.0;
                self.w1 = 0.0;
                self.w2 = 0.0;
            } else if d1 < 40.0 * 40.0 {
                self.grab = Some(1);
                self.grab_last = (input.x - cx).atan2(input.y - cy);
                self.grab_w = 0.0;
                self.w1 = 0.0;
                self.w2 = 0.0;
            }
        }
        if let Some(which) = self.grab {
            if input.down {
                if which == 2 {
                    let ang = (input.x - p1.0).atan2(input.y - p1.1);
                    let d = wrap_pi(ang - self.grab_last);
                    if !input.pressed {
                        self.grab_w = (d / dt.max(1e-4)).clamp(-16.0, 16.0);
                    }
                    self.grab_last = ang;
                    self.th2 = ang;
                } else {
                    let ang = (input.x - cx).atan2(input.y - cy);
                    let d = wrap_pi(ang - self.grab_last);
                    if !input.pressed {
                        self.grab_w = (d / dt.max(1e-4)).clamp(-16.0, 16.0);
                    }
                    self.grab_last = ang;
                    self.th1 = ang;
                    self.th2 += d;
                }
                self.w1 = 0.0;
                self.w2 = 0.0;
            } else {
                let w = self.grab_w.clamp(-15.0, 15.0) * 0.82;
                if which == 2 {
                    self.w2 = w;
                    self.w1 = 0.0;
                } else {
                    self.w1 = w;
                    self.w2 = w;
                }
                self.grab = None;
                self.grab_w = 0.0;
            }
            return true;
        }
        false
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        let _ = self.pointer_grab(input, w, h, 1.0 / 60.0);
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        if self.pointer_grab(input, w, h, dt) {
            return;
        }
        self.integrate(dt, true);
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x0D0A11),
            c(0x060609),
            &[
                (
                    w * 0.5,
                    h * 0.3,
                    w.max(h) * 0.55,
                    w.max(h) * 0.55,
                    rgba(255.0, 120.0, 90.0, 0.07),
                ),
                (
                    w * 0.2,
                    h * 0.7,
                    w * 0.4,
                    w * 0.4,
                    rgba(255.0, 180.0, 90.0, 0.035),
                ),
            ],
            0.58,
        );
        dot_grid(
            p,
            18.0,
            18.0,
            w - 36.0,
            h - 36.0,
            28.0,
            ca(IVORY, 0.055),
            1.0,
        );

        let (scale, cx, cy) = Self::view(w, h, self.length_ratio);
        let l1p = scale;
        let l2p = scale * self.length_ratio;
        let reach = l1p + l2p;

        let (x1, y1) = self.bob1_pos();
        let (x2, y2) = self.bob2_pos();
        let p1 = (cx + x1 * l1p, cy + y1 * l1p);
        let p2 = (cx + x2 * l1p, cy + y2 * l1p);

        // background protractor rings
        p.stroke_circle(cx, cy, l1p, rgba(198.0, 210.0, 255.0, 0.10), 1.0);
        p.dashed_circle(
            cx,
            cy,
            reach,
            rgba(198.0, 210.0, 255.0, 0.085),
            1.0,
            4.0,
            8.0,
        );
        for k in 0..36 {
            let th = k as f64 / 36.0 * TAU;
            let (s, c_) = th.sin_cos();
            let r0 = reach + 4.0;
            let r1 = reach + if k % 3 == 0 { 14.0 } else { 8.5 };
            let a = if k % 3 == 0 { 0.3 } else { 0.14 };
            p.line(
                cx + c_ * r0,
                cy + s * r0,
                cx + c_ * r1,
                cy + s * r1,
                rgba(198.0, 210.0, 255.0, a),
                1.0,
            );
        }
        p.dashed_line(
            cx,
            cy - reach * 0.95,
            cx,
            cy + reach * 0.95,
            rgba(198.0, 210.0, 255.0, 0.085),
            1.0,
            3.0,
            7.0,
        );
        p.line(
            cx - reach,
            cy,
            cx + reach,
            cy,
            rgba(198.0, 210.0, 255.0, 0.035),
            1.0,
        );

        // chaotic ribbon trail
        if self.trail.len() > 1 {
            self.scratch.clear();
            for pt in &self.trail {
                self.scratch.push((cx + pt.0 * l1p, cy + pt.1 * l1p));
            }
            p.fading_trail(
                &self.scratch,
                rgba(255.0, 122.0, 98.0, 1.0),
                8.0,
                0.11,
                true,
            );
            p.fading_trail(
                &self.scratch,
                rgba(255.0, 132.0, 104.0, 1.0),
                2.4,
                0.95,
                false,
            );
            p.fading_trail(
                &self.scratch,
                rgba(255.0, 214.0, 170.0, 1.0),
                1.0,
                0.35,
                false,
            );
        }

        // ceiling rail & bracket
        let rail_y = cy - 44.0;
        let rail_w = 150.0;
        p.fill_rrect_grad(
            cx - rail_w * 0.5,
            rail_y,
            rail_w,
            13.0,
            5.0,
            c(0x242938),
            c(0x10131C),
        );
        p.stroke_rrect(
            cx - rail_w * 0.5,
            rail_y,
            rail_w,
            13.0,
            5.0,
            ca(0xFFFFFF, 0.16),
            1.0,
        );
        p.line(
            cx - rail_w * 0.5 + 6.0,
            rail_y + 1.0,
            cx + rail_w * 0.5 - 6.0,
            rail_y + 1.0,
            ca(0xFFFFFF, 0.16),
            1.0,
        );
        p.polyline(
            &[
                (cx - 24.0, rail_y + 12.0),
                (cx, cy - 12.0),
                (cx + 24.0, rail_y + 12.0),
            ],
            ca(IVORY, 0.3),
            2.4,
        );
        p.orb(cx, cy, 10.0, c(0xE9E4D6), c(0x4C5568), None);
        p.fill_circle(cx, cy, 3.2, c(0x0B0D14));
        p.stroke_circle(cx, cy, 10.0, ca(0xFFFFFF, 0.25), 1.0);

        // vertical reference dashed line for theta 1
        p.dashed_line(cx, cy, cx, cy + l1p * 0.72, ca(ORANGE, 0.22), 1.0, 3.0, 6.0);

        // rods with depth underlay
        p.line(cx, cy, p1.0, p1.1, ca(0x000000, 0.55), 8.0);
        p.line(p1.0, p1.1, p2.0, p2.1, ca(0x000000, 0.55), 8.0);
        p.line(cx, cy, p1.0, p1.1, ca(IVORY, 0.86), 3.2);
        p.line(p1.0, p1.1, p2.0, p2.1, rgba(255.0, 235.0, 220.0, 0.92), 3.4);
        p.line(cx, cy, p1.0, p1.1, ca(0xFFFFFF, 0.35), 1.0);
        p.line(p1.0, p1.1, p2.0, p2.1, ca(0xFFFFFF, 0.35), 1.0);

        // angle arcs
        let th1n = wrap_pi(self.th1);
        let a1r = 62.0;
        p.arc(
            cx,
            cy,
            a1r,
            a1r,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2 - th1n,
            ca(ORANGE, 0.55),
            1.6,
        );
        let mid1 = std::f64::consts::FRAC_PI_2 - th1n * 0.5;
        p.text(
            "θ₁",
            cx + mid1.cos() * (a1r + 17.0),
            cy + mid1.sin() * (a1r + 17.0) + 4.0,
            Face::SerifItalic,
            18.0,
            rgba(255.0, 209.0, 140.0, 0.88),
            "center",
        );

        let th2n = wrap_pi(self.th2);
        let a2r = 46.0;
        p.dashed_line(
            p1.0,
            p1.1,
            p1.0,
            p1.1 + l2p * 0.5,
            ca(CORAL, 0.18),
            1.0,
            3.0,
            6.0,
        );
        p.arc(
            p1.0,
            p1.1,
            a2r,
            a2r,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::FRAC_PI_2 - th2n,
            ca(CORAL, 0.6),
            1.6,
        );
        let mid2 = std::f64::consts::FRAC_PI_2 - th2n * 0.5;
        p.text(
            "θ₂",
            p1.0 + mid2.cos() * (a2r + 16.0),
            p1.1 + mid2.sin() * (a2r + 16.0) + 4.0,
            Face::SerifItalic,
            17.0,
            rgba(255.0, 150.0, 126.0, 0.9),
            "center",
        );

        // elbow bob
        let r1 = 15.0;
        let pulse = 0.5 + 0.5 * (time * 2.0).sin();
        p.glow(p1.0, p1.1, 42.0 + pulse * 4.0, ca(ORANGE, 0.22));
        p.orb(
            p1.0,
            p1.1,
            r1,
            c(0xFFF0D2),
            c(0xB98648),
            Some((c(ORANGE), 0.25)),
        );
        p.stroke_circle(p1.0, p1.1, r1 + 5.0, ca(ORANGE, 0.22), 1.0);
        if self.grab == Some(1) {
            p.dashed_circle(p1.0, p1.1, r1 + 12.0, ca(ORANGE, 0.8), 1.4, 3.0, 4.0);
        }

        // lower bob
        let r2 = (13.5 + 5.2 * self.mass_ratio.sqrt()).clamp(12.0, 29.0);
        p.glow(
            p2.0,
            p2.1,
            (56.0 + r2 * 1.4) * (0.93 + 0.07 * pulse),
            ca(CORAL, 0.42),
        );
        p.orb(
            p2.0,
            p2.1,
            r2,
            c(0xFFD3C1),
            c(0xFF6548),
            Some((c(CORAL), 0.5)),
        );
        p.stroke_circle(p2.0, p2.1, r2 + 6.0, rgba(255.0, 140.0, 110.0, 0.28), 1.1);
        p.stroke_circle(p2.0, p2.1, r2, ca(0xFFFFFF, 0.32), 0.9);
        if self.grab == Some(2) {
            p.dashed_circle(p2.0, p2.1, r2 + 13.0, ca(CORAL, 0.85), 1.5, 4.0, 5.0);
        }
        if self.grab.is_some() {
            p.text_tracked(
                "HOLDING · RELEASE TO THROW",
                w - 36.0,
                98.0,
                Face::Mono,
                8.2,
                ca(ORANGE, 0.8),
                "right",
                1.5,
            );
        }

        // corner annotations
        if w >= 580.0 {
            p.text_tracked(
                "DOUBLE PENDULUM  ·  RK4  ·  LAGRANGIAN CHAOS",
                w - 36.0,
                h - 38.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
            p.text(
                &format!(
                    "m₂/m₁ {:.2}   ·   L₂/L₁ {:.2}",
                    self.mass_ratio, self.length_ratio
                ),
                36.0,
                h - 68.0,
                Face::Mono,
                8.5,
                ca(IVORY, 0.34),
                "left",
            );
        }
    }

    fn energy(&self) -> f64 {
        let m1 = 1.0;
        let m2 = self.mass_ratio;
        let l1 = 1.0;
        let l2 = self.length_ratio;
        let (s1, c1) = self.th1.sin_cos();
        let (s2, c2) = self.th2.sin_cos();
        let _ = (s1, s2);
        let t = 0.5 * m1 * (self.w1 * self.w1)
            + 0.5
                * m2
                * (self.w1 * self.w1
                    + l2 * l2 * self.w2 * self.w2
                    + 2.0 * l1 * l2 * self.w1 * self.w2 * (self.th1 - self.th2).cos());
        let v = -(m1 + m2) * self.gravity * l1 * c1 - m2 * self.gravity * l2 * c2;
        t + v
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("θ₁", fmt(self.th1.to_degrees(), 1), "°"),
            Metric::new("θ₂", fmt(self.th2.to_degrees(), 1), "°"),
            Metric::new("Angular speed ω₂", fmt(self.w2, 2), "rad/s"),
            Metric::new("Total energy", fmt(self.energy(), 2), "J"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  05 · PENDULUM WAVE
// ═══════════════════════════════════════════════════════════════════════

const WAVE_N: usize = 24;
const GHOSTS: usize = 26;
const REALIGN_T: f64 = 32.0;

fn wave_palette(i: usize) -> (f64, f64, f64) {
    let t = i as f64 / (WAVE_N - 1) as f64;
    let c0 = (1.0, 122.0 / 255.0, 98.0 / 255.0);
    let c1 = (1.0, 193.0 / 255.0, 94.0 / 255.0);
    let c2 = (1.0, 230.0 / 255.0, 188.0 / 255.0);
    if t < 0.5 {
        let k = t * 2.0;
        (
            lerp(c0.0, c1.0, k),
            lerp(c0.1, c1.1, k),
            lerp(c0.2, c1.2, k),
        )
    } else {
        let k = (t - 0.5) * 2.0;
        (
            lerp(c1.0, c2.0, k),
            lerp(c1.1, c2.1, k),
            lerp(c1.2, c2.2, k),
        )
    }
}

pub struct PendulumWave {
    gravity: f64,
    spread: f64,
    damping: f64,
    release_deg: f64,
    theta: [f64; WAVE_N],
    omega: [f64; WAVE_N],
    ghosts: [[f64; GHOSTS]; WAVE_N],
    ghost_len: [usize; WAVE_N],
    phase_time: f64,
    strike_dir: f64,
    scope_v: f64,
    w: f64,
    h: f64,
}

impl PendulumWave {
    pub fn new(w: f64, h: f64) -> Self {
        let mut m = PendulumWave {
            gravity: 9.81,
            spread: 30.0,
            damping: 0.012,
            release_deg: 22.0,
            theta: [0.0; WAVE_N],
            omega: [0.0; WAVE_N],
            ghosts: [[0.0; GHOSTS]; WAVE_N],
            ghost_len: [0; WAVE_N],
            phase_time: 0.0,
            strike_dir: 1.0,
            scope_v: 0.0,
            w,
            h,
        };
        m.reset(w, h);
        m
    }

    fn omega_of(&self, i: usize) -> f64 {
        TAU * (self.spread + i as f64) / REALIGN_T * (self.gravity / 9.81).sqrt()
    }

    fn geom(&self, w: f64, h: f64) -> (f64, f64, f64, f64) {
        let max_len = h * 0.635;
        let amp = self.release_deg.max(8.0).to_radians().sin();
        let margin = (w * 0.055).max(max_len * amp * 0.92 + 18.0).min(w * 0.31);
        let spacing = (w - 2.0 * margin) / WAVE_N as f64;
        let pivot_y = h * 0.172;
        (margin, spacing, pivot_y, max_len)
    }

    fn length_px(&self, i: usize, max_len: f64) -> f64 {
        let ratio = self.spread / (self.spread + i as f64);
        max_len * ratio * ratio
    }

    fn bob_xy(&self, i: usize, w: f64, h: f64) -> (f64, f64, f64) {
        let (margin, spacing, pivot_y, max_len) = self.geom(w, h);
        let x0 = margin + (i as f64 + 0.5) * spacing;
        let l = self.length_px(i, max_len);
        (
            x0 + l * self.theta[i].sin(),
            pivot_y + l * self.theta[i].cos(),
            x0,
        )
    }

    fn integrate(&mut self, dt: f64, push_ghost: bool) {
        let sub = 2;
        let hstep = dt / sub as f64;
        let scale = (self.gravity / 9.81).sqrt();
        for _ in 0..sub {
            for i in 0..WAVE_N {
                let w0 = TAU * (self.spread + i as f64) / REALIGN_T * scale;
                let alpha = -self.damping * self.omega[i] - w0 * w0 * self.theta[i].sin();
                self.omega[i] += alpha * hstep;
                self.theta[i] += self.omega[i] * hstep;
            }
            self.phase_time += hstep * scale;
        }
        if push_ghost {
            for i in 0..WAVE_N {
                let n = self.ghost_len[i];
                if n < GHOSTS {
                    self.ghosts[i][n] = self.theta[i];
                    self.ghost_len[i] = n + 1;
                } else {
                    self.ghosts[i].copy_within(1..GHOSTS, 0);
                    self.ghosts[i][GHOSTS - 1] = self.theta[i];
                }
            }
        }
        self.scope_v = wrap_pi(self.theta[0] - self.theta[WAVE_N - 1]).to_degrees();
    }

    pub fn reset(&mut self, w: f64, h: f64) {
        self.w = w;
        self.h = h;
        let a = self.release_deg.to_radians();
        for i in 0..WAVE_N {
            self.theta[i] = a;
            self.omega[i] = 0.0;
            self.ghost_len[i] = 0;
        }
        self.phase_time = 0.0;
        self.scope_v = 0.0;
        for _ in 0..138 {
            self.integrate(1.0 / 60.0, true);
        }
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "gravity" => {
                self.gravity = value;
                self.scope_v = wrap_pi(self.theta[0] - self.theta[WAVE_N - 1]).to_degrees();
            }
            "spread" => {
                self.spread = value.round().clamp(20.0, 46.0);
                self.ghost_len = [0; WAVE_N];
            }
            "damping" => self.damping = value,
            "release_angle" => {
                let old = self.release_deg.to_radians().max(0.02);
                let new = value.to_radians();
                let k = (new / old).clamp(0.2, 2.5);
                for i in 0..WAVE_N {
                    self.theta[i] *= k;
                    self.omega[i] *= k;
                    self.ghost_len[i] = 0;
                }
                self.release_deg = value;
            }
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "sync" => {
                let a = self.release_deg.to_radians();
                for i in 0..WAVE_N {
                    self.theta[i] = a;
                    self.omega[i] = 0.0;
                    self.ghost_len[i] = 0;
                }
                self.phase_time = 0.0;
                self.scope_v = 0.0;
            }
            "strike" => {
                let d = self.strike_dir;
                self.strike_dir = -self.strike_dir;
                for i in 0..WAVE_N {
                    let x = (i as f64 - 11.5) / 2.4;
                    self.omega[i] += 2.6 * d * (-0.5 * x * x).exp();
                }
            }
            _ => {}
        }
    }

    fn apply_drag(&mut self, input: &Input, w: f64, h: f64) {
        self.w = w;
        self.h = h;
        if input.down && input.dx.abs() > 0.05 {
            for i in 0..WAVE_N {
                let (_, _, x0) = self.bob_xy(i, w, h);
                let dist = (input.x - x0).abs();
                if dist < 62.0 {
                    let fall = 1.0 - dist / 62.0;
                    self.omega[i] = (self.omega[i] + input.dx * 0.095 * fall).clamp(-14.0, 14.0);
                }
            }
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.apply_drag(input, w, h);
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.apply_drag(input, w, h);
        self.integrate(dt.clamp(0.0, 0.04), true);
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        self.w = w;
        self.h = h;
        p.scene_bg(
            w,
            h,
            c(0x0E0A11),
            c(0x060609),
            &[
                (
                    w * 0.5,
                    h * 0.12,
                    w * 0.52,
                    w * 0.52,
                    rgba(255.0, 160.0, 95.0, 0.075),
                ),
                (
                    w * 0.5,
                    h * 0.72,
                    w * 0.5,
                    w * 0.5,
                    rgba(255.0, 110.0, 90.0, 0.045),
                ),
            ],
            0.55,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            26.0,
            ca(IVORY, 0.035),
            1.0,
        );

        let (margin, spacing, pivot_y, max_len) = self.geom(w, h);
        let ghost_scale = (spacing / 18.0).clamp(0.55, 1.05);
        let bob_r =
            (spacing * 0.37).clamp(3.6, 7.0) + 0.35 * (self.gravity / 9.81).sqrt().min(1.25);
        let pivot_r = (spacing * 0.17).clamp(2.1, 3.2);

        // floor glow line under the longest bobs
        let floor_y = pivot_y + max_len + 22.0;
        p.fill_rrect_grad3_h(
            w * 0.08,
            floor_y - 1.0,
            w * 0.84,
            2.0,
            1.0,
            ca(CORAL, 0.0),
            ca(ORANGE, 0.16),
            ca(CORAL, 0.0),
        );

        // suspension cables from rail ends toward the top corners
        let beam_x0 = margin - 20.0;
        let beam_x1 = w - margin + 20.0;
        p.line(
            beam_x0 + 8.0,
            pivot_y - 8.0,
            beam_x0 + 76.0,
            0.0,
            ca(IVORY, 0.16),
            1.0,
        );
        p.line(
            beam_x1 - 8.0,
            pivot_y - 8.0,
            beam_x1 - 76.0,
            0.0,
            ca(IVORY, 0.16),
            1.0,
        );

        // ghost afterimages — the braided wave — in one additive batch
        for i in 0..WAVE_N {
            let (r, g, b) = wave_palette(i);
            let n = self.ghost_len[i];
            if n == 0 {
                continue;
            }
            let l = self.length_px(i, max_len);
            let x0 = margin + (i as f64 + 0.5) * spacing;
            for (k, &ang) in self.ghosts[i][..n].iter().enumerate() {
                let f = (k + 1) as f64 / n as f64;
                let gx = x0 + l * ang.sin();
                let gy = pivot_y + l * ang.cos();
                let gr = (2.1 + 4.8 * f) * ghost_scale;
                let ga = 0.035 + 0.22 * f * f;
                p.fill_circle(
                    gx,
                    gy,
                    gr,
                    Col::new(r as f32, g as f32, b as f32, ga as f32),
                );
            }
        }

        // rail
        p.fill_rrect_grad3_v(
            beam_x0,
            pivot_y - 15.0,
            beam_x1 - beam_x0,
            14.0,
            6.5,
            c(0x28303F),
            c(0x161B26),
            c(0x0D1018),
        );
        p.stroke_rrect(
            beam_x0,
            pivot_y - 15.0,
            beam_x1 - beam_x0,
            14.0,
            6.5,
            ca(0xFFFFFF, 0.15),
            1.0,
        );
        p.line(
            beam_x0 + 10.0,
            pivot_y - 13.0,
            beam_x1 - 10.0,
            pivot_y - 13.0,
            ca(0xFFFFFF, 0.18),
            1.0,
        );
        for k in 0..5 {
            let bx = beam_x0 + 16.0 + k as f64 * (beam_x1 - beam_x0 - 32.0) / 4.0;
            p.fill_circle(bx, pivot_y - 8.0, 1.8, ca(ORANGE, 0.45));
        }

        // strings pass, then pivots pass (keeps each primitive kind in one batch)
        let mut current = [(0.0f64, 0.0f64, 0.0f64); WAVE_N];
        for i in 0..WAVE_N {
            let (bx, by, x0) = self.bob_xy(i, w, h);
            current[i] = (bx, by, x0);
            let active = (input.x - x0).abs() < 60.0 && input.down;
            p.line(
                x0,
                pivot_y,
                bx,
                by,
                if active {
                    rgba(255.0, 235.0, 205.0, 0.7)
                } else {
                    ca(IVORY, 0.27)
                },
                if active { 1.5 } else { 1.0 },
            );
        }
        for i in 0..WAVE_N {
            let x0 = current[i].2;
            p.fill_circle(x0, pivot_y, pivot_r, c(0x0A0C12));
            let pal = wave_palette(i);
            p.stroke_circle(
                x0,
                pivot_y,
                pivot_r,
                Col::new(pal.0 as f32, pal.1 as f32, pal.2 as f32, 0.7),
                1.1,
            );
        }

        // current bobs: glows first (single additive batch), then lit bodies
        for i in 0..WAVE_N {
            let (r, g, b) = wave_palette(i);
            let (bx, by, x0) = current[i];
            let active = (input.x - x0).abs() < 60.0 && input.down;
            p.glow(
                bx,
                by,
                bob_r * (2.8 + 0.5 * active as u8 as f64),
                Col::new(r as f32, g as f32, b as f32, 0.22),
            );
        }
        for i in 0..WAVE_N {
            let (r, g, b) = wave_palette(i);
            let (bx, by, x0) = current[i];
            let active = (input.x - x0).abs() < 60.0 && input.down;
            let rf = r as f32;
            let gf = g as f32;
            let bf = b as f32;
            let light = Col::new(
                (rf + 0.118).min(1.0),
                (gf + 0.133).min(1.0),
                (bf + 0.157).min(1.0),
                1.0,
            );
            let dark = Col::new(rf * 0.78, gf * 0.48, bf * 0.40, 1.0);
            p.orb(
                bx,
                by,
                bob_r,
                light,
                dark,
                Some((Col::new(rf, gf, bf, 1.0), 0.22)),
            );
            p.stroke_circle(bx, by, bob_r + 0.4, ca(0xFFFFFF, 0.26), 0.8);
            if active {
                p.stroke_circle(bx, by, bob_r + 7.0, Col::new(rf, gf, bf, 0.6), 1.1);
            }
        }

        // subtle phase-wave curve through bob centres (horizontal gradient additive)
        let stops: [(f64, f64, f64, f64, f64); 5] = [
            (0.0, 255.0, 122.0, 98.0, 0.0),
            (0.15, 255.0, 150.0, 110.0, 0.24),
            (0.5, 255.0, 205.0, 130.0, 0.32),
            (0.85, 255.0, 220.0, 165.0, 0.24),
            (1.0, 255.0, 193.0, 94.0, 0.0),
        ];
        for seg in current.windows(2) {
            let mid = ((seg[0].0 + seg[1].0) * 0.5 - w * 0.06) / (w * 0.88);
            let t = mid.clamp(0.0, 1.0);
            let mut col = stops[0];
            for w2 in stops.windows(2) {
                if t <= w2[1].0 {
                    let k = ((t - w2[0].0) / (w2[1].0 - w2[0].0)).clamp(0.0, 1.0);
                    col = (
                        t,
                        lerp(w2[0].1, w2[1].1, k),
                        lerp(w2[0].2, w2[1].2, k),
                        lerp(w2[0].3, w2[1].3, k),
                        lerp(w2[0].4, w2[1].4, k),
                    );
                    break;
                }
            }
            p.line_add(
                seg[0].0,
                seg[0].1,
                seg[1].0,
                seg[1].1,
                rgba(col.1, col.2, col.3, col.4),
                1.2,
            );
        }

        // annotations
        let realign = 32.0 - self.phase_time.rem_euclid(REALIGN_T);
        if w >= 580.0 {
            p.text_tracked(
                "HARMONIC POLYPHONY  ·  24 PHASES",
                w - 36.0,
                h - 38.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
            p.text_tracked(
                &format!(
                    "REALIGN IN {:.1}s  ·  N = {}",
                    realign,
                    self.spread.round() as i32
                ),
                w - 36.0,
                h - 54.0,
                Face::Mono,
                8.2,
                ca(ORANGE, 0.6),
                "right",
                1.4,
            );
            p.text_tracked(
                "PIVOT RAIL",
                margin,
                h - 68.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.32),
                "left",
                1.4,
            );
        }
        let _ = time;
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let w_slow = self.omega_of(0);
        let w_fast = self.omega_of(WAVE_N - 1);
        let realign = REALIGN_T - self.phase_time.rem_euclid(REALIGN_T);
        vec![
            Metric::new("Slowest period", fmt(TAU / w_slow, 2), "s"),
            Metric::new(
                "Phase spread",
                format!("{:.2}", w_fast / w_slow),
                "× slowest",
            ),
            Metric::new("Realign in", fmt(realign, 1), "s"),
            Metric::new("Swinging bobs", format!("{}", WAVE_N), "pendula"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  06 · GALTON BOARD
// ═══════════════════════════════════════════════════════════════════════

const GDY: f64 = 0.74;
const BALL_R: f64 = 0.135;
const PEG_R: f64 = 0.130;

#[derive(Clone)]
struct Bead {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    cool: f64,
    tone: u8,
    px: f64,
    py: f64,
}

struct BoardLayout {
    scale: f64,
    cx: f64,
    apex_y: f64,
    bin_top_px: f64,
    bin_bottom_px: f64,
    bin_h_px: f64,
    board_left: f64,
    board_right: f64,
    spawn_top: f64,
}

pub struct GaltonBoard {
    rows: usize,
    gravity: f64,
    elasticity: f64,
    rate: f64,
    balls: Vec<Bead>,
    counts: [u32; 12],
    bar_anim: [f64; 12],
    landed: u64,
    sum_k: f64,
    sum_k2: f64,
    spawn_acc: f64,
    pending_burst: usize,
    burst_acc: f64,
    rng: Rng,
    scratch: Vec<(f64, f64)>,
    scope_v: f64,
    drag_dist: f64,
    w: f64,
    h: f64,
}

impl GaltonBoard {
    pub fn new(w: f64, h: f64) -> Self {
        let mut g = GaltonBoard {
            rows: 9,
            gravity: 1.0,
            elasticity: 0.72,
            rate: 9.0,
            balls: Vec::with_capacity(512),
            counts: [0; 12],
            bar_anim: [0.0; 12],
            landed: 0,
            sum_k: 0.0,
            sum_k2: 0.0,
            spawn_acc: 0.0,
            pending_burst: 0,
            burst_acc: 0.0,
            rng: Rng::new(0x6A17B0A2),
            scratch: Vec::with_capacity(160),
            scope_v: 0.0,
            drag_dist: 0.0,
            w,
            h,
        };
        g.reset(w, h);
        g
    }

    fn bin_top_w(&self) -> f64 {
        (self.rows as f64 - 1.0) * GDY + 0.95
    }

    fn layout(&self, w: f64, h: f64) -> BoardLayout {
        let n = self.rows as f64;
        let total_h = self.bin_top_w() + 1.95 + 0.10 + 1.45;
        let scale = ((h * 0.675) / total_h)
            .min((w * 0.72) / (n + 1.0))
            .max(18.0);
        let cx = w * 0.5;
        let spawn_top = h * 0.155;
        let apex_y = spawn_top + 1.45 * scale;
        let bin_top_px = apex_y + self.bin_top_w() * scale;
        let bin_bottom_px = bin_top_px + 1.95 * scale;
        let bin_h_px = 1.95 * scale * 0.85;
        let half = (n * 0.5 + 0.5) * scale;
        BoardLayout {
            scale,
            cx,
            apex_y,
            bin_top_px,
            bin_bottom_px,
            bin_h_px,
            board_left: cx - half,
            board_right: cx + half,
            spawn_top,
        }
    }

    fn spawn_top(&mut self) {
        let x = self.rng.range(-0.28, 0.28);
        let vx = self.rng.range(-0.10, 0.10);
        let tone = (self.rng.next() % 3) as u8;
        self.balls.push(Bead {
            x,
            y: -1.45,
            vx,
            vy: 0.4,
            cool: 0.0,
            tone,
            px: x,
            py: -1.45,
        });
    }

    fn spawn_at(&mut self, x: f64, y: f64) {
        let tone = (self.rng.next() % 3) as u8;
        let vx = self.rng.range(-0.15, 0.15);
        self.balls.push(Bead {
            x,
            y,
            vx,
            vy: 0.25,
            cool: 0.06,
            tone,
            px: x,
            py: y,
        });
    }

    fn update_scope(&mut self) {
        if self.landed >= 8 {
            let t = self.landed as f64;
            let mean = self.sum_k / t;
            let var = (self.sum_k2 / t - mean * mean).max(0.0);
            self.scope_v = var.sqrt();
        } else {
            self.scope_v = 0.5 * (self.rows as f64).sqrt() * 0.0;
        }
    }

    fn physics_sub(&mut self, hstep: f64) {
        let n = self.rows;
        let g_acc = 18.0 * self.gravity;
        let e = self.elasticity;
        let rr = BALL_R + PEG_R;
        let rr2 = rr * rr;
        let lim = n as f64 * 0.5 + 0.5;
        let dy = GDY;
        for b in &mut self.balls {
            b.cool = (b.cool - hstep).max(0.0);
            b.px = b.x;
            b.py = b.y;
            b.vy += g_acc * hstep;
            b.x += b.vx * hstep;
            b.y += b.vy * hstep;
            if b.cool <= 0.0 {
                // Only pegs inside the bead's interaction box can collide.
                let pad = rr + 0.05;
                let r_lo_f = ((b.y - pad) / dy).ceil();
                let r_hi_f = ((b.y + pad) / dy).floor();
                let r_lo = r_lo_f.max(0.0) as i64;
                let r_hi = (r_hi_f.min((n - 1) as f64)) as i64;
                'pegs: for r_i in r_lo..=r_hi {
                    let r = r_i as usize;
                    let py = r as f64 * dy;
                    if (b.y - py).abs() > pad {
                        continue;
                    }
                    // peg x = j - r/2  →  j in [b.x + r/2 - rr, b.x + r/2 + rr]
                    let jc = b.x + r as f64 * 0.5;
                    let j_lo = (jc - rr).ceil().max(0.0) as i64;
                    let j_hi = (jc + rr).floor().min(r as f64) as i64;
                    if j_lo > j_hi {
                        continue;
                    }
                    for j_i in j_lo..=j_hi {
                        let j = j_i as usize;
                        let px = j as f64 - r as f64 * 0.5;
                        let dx = b.x - px;
                        let dyy = b.y - py;
                        let d2 = dx * dx + dyy * dyy;
                        if d2 < rr2 {
                            let d = d2.sqrt().max(1e-6);
                            let nx = dx / d;
                            let ny = dyy / d;
                            b.x = px + nx * rr;
                            b.y = py + ny * rr;
                            let coin = if self.rng.f() < 0.5 { -1.0 } else { 1.0 };
                            let target_x = px + coin * 0.5;
                            let u = 0.38
                                * 0.85
                                * (0.35 + 0.65 * e)
                                * g_acc.sqrt()
                                * self.rng.range(0.90, 1.10);
                            let tfall = (u + (u * u + 2.0 * g_acc * dy).sqrt()) / g_acc;
                            b.vx = (target_x - b.x) / tfall * self.rng.range(0.95, 1.05);
                            b.vy = -u;
                            b.cool = 0.045;
                            break 'pegs;
                        }
                    }
                }
            }
            if b.x < -lim {
                b.x = -lim;
                b.vx = b.vx.abs() * 0.6;
            }
            if b.x > lim {
                b.x = lim;
                b.vx = -b.vx.abs() * 0.6;
            }
        }
        // collect landed beads
        let bin_top = self.bin_top_w();
        let mut i = 0;
        while i < self.balls.len() {
            if self.balls[i].y > bin_top {
                let x = self.balls[i].x;
                let mut k = (x + n as f64 * 0.5 + 0.5).floor() as i32;
                k = k.clamp(0, n as i32);
                let ku = k as usize;
                self.counts[ku] += 1;
                self.landed += 1;
                let rel = k as f64 - n as f64 * 0.5;
                self.sum_k += rel;
                self.sum_k2 += rel * rel;
                self.balls.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn simulate_time(&mut self, dt: f64) {
        self.spawn_acc += dt * self.rate;
        let mut guard = 0;
        while self.spawn_acc >= 1.0 && guard < 8 {
            self.spawn_acc -= 1.0;
            self.spawn_top();
            guard += 1;
        }
        if self.pending_burst > 0 {
            self.burst_acc += dt * 75.0;
            while self.burst_acc >= 1.0 && self.pending_burst > 0 {
                self.burst_acc -= 1.0;
                self.pending_burst -= 1;
                self.spawn_top();
            }
        }
        let sub = 3;
        for _ in 0..sub {
            self.physics_sub(dt / sub as f64);
        }
    }

    pub fn reset(&mut self, w: f64, h: f64) {
        self.w = w;
        self.h = h;
        self.rows = self.rows.clamp(6, 11);
        self.balls.clear();
        self.counts = [0; 12];
        self.bar_anim = [0.0; 12];
        self.landed = 0;
        self.sum_k = 0.0;
        self.sum_k2 = 0.0;
        self.spawn_acc = 0.0;
        self.pending_burst = 0;
        self.burst_acc = 0.0;
        self.rng = Rng::new(0x6A17B0A2 + self.rows as u64 * 7919);
        // warm start: let the bell take shape and keep a lively stream in flight
        let warm_frames = (11.0 * 60.0) as usize;
        for _ in 0..warm_frames {
            self.simulate_time(1.0 / 60.0);
        }
        let maxc = self.counts[..=self.rows]
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(1) as f64;
        for k in 0..=self.rows {
            self.bar_anim[k] = self.counts[k] as f64 / maxc;
        }
        self.update_scope();
    }

    pub fn set_param(&mut self, key: &str, value: f64, w: f64, h: f64) {
        match key {
            "rows" => {
                let nr = value.round() as usize;
                if nr != self.rows {
                    self.rows = nr.clamp(6, 11);
                    self.reset(w, h);
                }
            }
            "gravity" => self.gravity = value,
            "elasticity" => self.elasticity = value,
            "rate" => self.rate = value,
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "burst" => self.pending_burst += 100,
            "clear" => {
                self.balls.clear();
                self.counts = [0; 12];
                self.bar_anim = [0.0; 12];
                self.landed = 0;
                self.sum_k = 0.0;
                self.sum_k2 = 0.0;
                self.spawn_acc = 0.0;
                self.pending_burst = 0;
                self.burst_acc = 0.0;
                self.update_scope();
            }
            _ => {}
        }
    }

    fn pointer_spawn(&mut self, input: &Input, w: f64, h: f64) {
        let lay = self.layout(w, h);
        let in_board = input.x > lay.board_left - 20.0
            && input.x < lay.board_right + 20.0
            && input.y > 64.0
            && input.y < lay.bin_bottom_px;
        if !in_board {
            self.drag_dist = 0.0;
            return;
        }
        let moved = input.dx.abs() + input.dy.abs();
        let spawn = input.pressed
            || (input.down && {
                self.drag_dist += moved;
                if self.drag_dist > 10.0 {
                    self.drag_dist = 0.0;
                    true
                } else {
                    false
                }
            });
        if spawn {
            let wx = ((input.x - lay.cx) / lay.scale).clamp(
                -(self.rows as f64 * 0.5 + 0.35),
                self.rows as f64 * 0.5 + 0.35,
            );
            let wy = ((input.y - lay.apex_y) / lay.scale).clamp(-1.45, self.bin_top_w() - 0.4);
            self.spawn_at(wx, wy);
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.pointer_spawn(input, w, h);
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.w = w;
        self.h = h;
        self.pointer_spawn(input, w, h);
        let dt = dt.clamp(0.0, 0.033);
        // physics substeps
        let sub = 3;
        self.spawn_acc += dt * self.rate;
        while self.spawn_acc >= 1.0 {
            self.spawn_acc -= 1.0;
            self.spawn_top();
        }
        if self.pending_burst > 0 {
            self.burst_acc += dt * 75.0;
            while self.burst_acc >= 1.0 && self.pending_burst > 0 {
                self.burst_acc -= 1.0;
                self.pending_burst -= 1;
                self.spawn_top();
            }
        }
        for _ in 0..sub {
            self.physics_sub(dt / sub as f64);
        }
        // smooth bar heights
        let maxc = self.counts[..=self.rows]
            .iter()
            .copied()
            .max()
            .unwrap_or(0)
            .max(1) as f64;
        for k in 0..=self.rows {
            let target = self.counts[k] as f64 / maxc;
            self.bar_anim[k] += (target - self.bar_anim[k]) * 0.16;
        }
        self.update_scope();
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        self.w = w;
        self.h = h;
        let n = self.rows;
        let lay = self.layout(w, h);
        let scale = lay.scale;
        let cx = lay.cx;
        let nf = n as f64;

        p.scene_bg(
            w,
            h,
            c(0x0E0A10),
            c(0x060609),
            &[
                (
                    w * 0.5,
                    h * 0.22,
                    w * 0.55,
                    w * 0.55,
                    rgba(255.0, 165.0, 90.0, 0.075),
                ),
                (
                    w * 0.5,
                    h * 0.85,
                    w * 0.45,
                    w * 0.45,
                    rgba(255.0, 110.0, 90.0, 0.05),
                ),
            ],
            0.56,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            28.0,
            ca(IVORY, 0.035),
            1.0,
        );

        // ── lattice ghost lines ──────────────────────────────────────────
        for r in 0..(n - 1) {
            for j in 0..=r {
                let x = j as f64 - r as f64 * 0.5;
                let y = r as f64 * GDY;
                for &side in &[-0.5_f64, 0.5_f64] {
                    let x2 = x + side;
                    let y2 = y + GDY;
                    p.line(
                        cx + x * scale,
                        lay.apex_y + y * scale,
                        cx + x2 * scale,
                        lay.apex_y + y2 * scale,
                        rgba(255.0, 200.0, 120.0, 0.065),
                        1.0,
                    );
                }
            }
        }

        // ── left vertical annotations ────────────────────────────────────
        let left_space = lay.board_left;
        if left_space > 105.0 {
            for r in 0..n {
                let y = lay.apex_y + r as f64 * GDY * scale;
                let lx = lay.board_left - 28.0;
                p.line(lx, y, lx + 12.0, y, ca(IVORY, 0.14), 1.0);
                p.text(
                    &format!("{:02}", r + 1),
                    lx - 6.0,
                    y + 3.0,
                    Face::Mono,
                    8.0,
                    ca(IVORY, 0.35),
                    "right",
                );
            }
            p.text_tracked_rot(
                "PLINKO MATHNX  ·  PASCAL ARRAY",
                left_space * 0.32,
                (lay.apex_y + lay.bin_top_px) * 0.5 + 20.0,
                Face::Mono,
                8.5,
                ca(IVORY, 0.26),
                "center",
                2.2,
                -std::f64::consts::FRAC_PI_2,
            );
        }

        // ── pegs: halos in one additive batch, then lit brass bodies ─────
        for r in 0..n {
            for j in 0..=r {
                let px = j as f64 - r as f64 * 0.5;
                let sx = cx + px * scale;
                let sy = lay.apex_y + r as f64 * GDY * scale;
                p.glow(sx, sy, 15.0, ca(ORANGE, 0.11));
            }
        }
        for r in 0..n {
            for j in 0..=r {
                let px = j as f64 - r as f64 * 0.5;
                let sx = cx + px * scale;
                let sy = lay.apex_y + r as f64 * GDY * scale;
                p.orb(sx, sy, PEG_R * scale, c(0xFFE9BA), c(0xA67330), None);
                p.stroke_circle(sx, sy, PEG_R * scale, ca(0xFFFFFF, 0.22), 0.8);
            }
        }

        // ── histogram panel ──────────────────────────────────────────────
        let panel_x = lay.board_left - 6.0;
        let panel_w = lay.board_right - lay.board_left + 12.0;
        let panel_y = lay.bin_top_px - 34.0;
        let panel_h = lay.bin_bottom_px - lay.bin_top_px + 66.0;
        p.fill_rrect(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            16.0,
            ca(0xFFFFFF, 0.024),
        );
        p.stroke_rrect(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            16.0,
            ca(0xFFFFFF, 0.07),
            1.0,
        );
        p.text_tracked(
            "DISTRIBUTION",
            panel_x + 16.0,
            panel_y + 21.0,
            Face::Mono,
            8.2,
            ca(IVORY, 0.45),
            "left",
            1.7,
        );
        p.text_tracked(
            &format!("{} BEADS LANDED", fmt(self.landed as f64, 0)),
            panel_x + panel_w - 16.0,
            panel_y + 21.0,
            Face::Mono,
            8.2,
            ca(ORANGE, 0.75),
            "right",
            1.5,
        );

        // bin dividers & base
        let bin_bottom = lay.bin_bottom_px;
        for k in 0..=(n + 1) {
            let bx = cx + (k as f64 - nf * 0.5 - 0.5) * scale;
            p.line(
                bx,
                lay.bin_top_px,
                bx,
                bin_bottom + 10.0,
                ca(IVORY, 0.10),
                1.0,
            );
        }
        p.line(
            lay.board_left,
            bin_bottom + 10.0,
            lay.board_right,
            bin_bottom + 10.0,
            ca(IVORY, 0.18),
            1.2,
        );
        for k in 0..=(n + 1) {
            let bx = cx + (k as f64 - nf * 0.5 - 0.5) * scale;
            p.line(
                bx,
                bin_bottom + 10.0,
                bx,
                bin_bottom + 15.0,
                ca(IVORY, 0.25),
                1.0,
            );
        }

        // bars
        let maxc = self.counts[..=n].iter().copied().max().unwrap_or(0).max(1) as f64;
        for k in 0..=n {
            let frac = self.bar_anim[k].clamp(0.0, 1.0);
            let bh = frac * lay.bin_h_px;
            let bx = cx + (k as f64 - nf * 0.5) * scale;
            let bw = scale - 9.0;
            let x = bx - bw * 0.5;
            let y = bin_bottom - bh;
            let t = (k as f64 - nf * 0.5).abs() / (nf * 0.5);
            let r = 1.0f32;
            let g = lerp(193.0, 122.0, t) as f32 / 255.0;
            let b = lerp(94.0, 98.0, t) as f32 / 255.0;
            let bar_col = Col::new(r, g, b, 1.0);
            if bh > 1.0 {
                p.fill_rrect_grad3_v(
                    x,
                    y,
                    bw,
                    bh,
                    5.0,
                    bar_col.with_a(0.72),
                    bar_col.with_a(0.34),
                    bar_col.with_a(0.08),
                );
                p.stroke_rrect(x, y, bw, bh, 5.0, bar_col.with_a(0.72), 1.2);
            }
        }
        // glossy top edges in a separate line batch (after all bar fills)
        {
            let mut segs: [(f64, f64, f64, f64); 12] = [(0.0, 0.0, 0.0, 0.0); 12];
            let mut ns = 0usize;
            for k in 0..=n {
                let frac = self.bar_anim[k].clamp(0.0, 1.0);
                let bh = frac * lay.bin_h_px;
                if bh > 1.0 {
                    let bx = cx + (k as f64 - nf * 0.5) * scale;
                    let bw = scale - 9.0;
                    let y = bin_bottom - bh;
                    segs[ns] = (bx - bw * 0.5 + 5.0, y + 1.0, bx + bw * 0.5 - 5.0, y + 1.0);
                    ns += 1;
                }
            }
            for k in 0..ns {
                let s = segs[k];
                p.line(s.0, s.1, s.2, s.3, rgba(255.0, 235.0, 200.0, 0.8), 1.5);
            }
        }
        for k in 0..=n {
            let frac = self.bar_anim[k].clamp(0.0, 1.0);
            let bh = frac * lay.bin_h_px;
            let bx = cx + (k as f64 - nf * 0.5) * scale;
            let y = bin_bottom - bh;
            let cnt = self.counts[k];
            if cnt > 0 && bh > 4.0 {
                p.text(
                    &format!("{}", cnt),
                    bx,
                    y - 7.0,
                    Face::MonoMed,
                    9.5,
                    ca(IVORY, 0.86),
                    "center",
                );
            }
            p.text(
                &format!("{}", k + 1),
                bx,
                bin_bottom + 28.0,
                Face::Mono,
                7.6,
                ca(IVORY, 0.32),
                "center",
            );
        }

        // expected binomial / Gaussian curve
        if self.landed >= 6 {
            let sigma = 0.5 * nf.sqrt();
            let peak_p = binom_peak(n);
            let peak_obs = self.counts[..=n].iter().copied().max().unwrap_or(1).max(1) as f64;
            let peak_h = ((self.landed as f64 * peak_p) / peak_obs) * lay.bin_h_px * 0.96;
            let peak_h = peak_h.min(lay.bin_h_px * 1.03);
            self.scratch.clear();
            for i in 0..=140 {
                let u = -(nf * 0.5 + 0.5) + (nf + 1.0) * i as f64 / 140.0;
                let yv = bin_bottom - peak_h * (-0.5 * (u / sigma).powi(2)).exp();
                self.scratch.push((cx + u * scale, yv));
            }
            p.polyline_add(&self.scratch, rgba(255.0, 230.0, 185.0, 0.13), 5.0);
            p.dashed_polyline(
                &self.scratch,
                rgba(255.0, 234.0, 196.0, 0.82),
                1.7,
                5.0,
                6.0,
            );
        }

        // ── feed hopper ──────────────────────────────────────────────────
        let hx = cx;
        let hy = lay.spawn_top;
        p.fill_rrect_grad(
            hx - 48.0,
            hy - 27.0,
            96.0,
            16.0,
            6.0,
            c(0x2B3345),
            c(0x12151E),
        );
        p.stroke_rrect(
            hx - 48.0,
            hy - 27.0,
            96.0,
            16.0,
            6.0,
            ca(0xFFFFFF, 0.15),
            1.0,
        );
        let trap = [
            (hx - 34.0, hy - 11.0),
            (hx - 15.0, hy + 5.0),
            (hx + 15.0, hy + 5.0),
            (hx + 34.0, hy - 11.0),
        ];
        p.fill_poly(&trap, c(0x10131C));
        p.polyline_closed(&trap, ca(ORANGE, 0.4), 1.0);
        p.glow(
            hx,
            hy - 18.0,
            24.0,
            ca(ORANGE, 0.22 + 0.08 * (time * 3.0).sin()),
        );
        p.text_tracked(
            "FEED",
            hx,
            hy - 33.0,
            Face::Mono,
            7.6,
            ca(IVORY, 0.45),
            "center",
            1.8,
        );
        for k in 0..3 {
            let blink = 0.35 + 0.55 * (0.5 + 0.5 * (time * 2.2 + k as f64 * 0.7).sin());
            p.fill_circle(
                hx - 18.0 + k as f64 * 18.0,
                hy - 19.0,
                1.8,
                rgba(255.0, 193.0, 94.0, blink),
            );
        }

        // ── falling beads: motion ticks, halos, then lit beads ───────────
        let tones = [
            (0xFFF1D8u32, 0xFFC15Eu32, 255.0f64, 193.0f64, 94.0f64),
            (0xFFD8CB, 0xFF7A62, 255.0, 122.0, 98.0),
            (0xFFF0D0, 0xF2A84B, 255.0, 200.0, 110.0),
        ];
        let br = BALL_R * scale;
        let many = self.balls.len() >= 70;
        for b in &self.balls {
            let sx = cx + b.x * scale;
            let sy = lay.apex_y + b.y * scale;
            let spx = cx + b.px * scale;
            let spy = lay.apex_y + b.py * scale;
            let (_, _, r_, g_, b_) = tones[(b.tone as usize) % 3];
            if (sx - spx).powi(2) + (sy - spy).powi(2) > 4.0 {
                p.line(spx, spy, sx, sy, rgba(r_, g_, b_, 0.28), 2.2);
            }
        }
        if !many {
            for b in &self.balls {
                let sx = cx + b.x * scale;
                let sy = lay.apex_y + b.y * scale;
                let (_, _, r_, g_, b_) = tones[(b.tone as usize) % 3];
                p.glow(sx, sy, br * 3.2, rgba(r_, g_, b_, 0.22));
            }
        }
        for b in &self.balls {
            let sx = cx + b.x * scale;
            let sy = lay.apex_y + b.y * scale;
            let (light, dark, _, _, _) = tones[(b.tone as usize) % 3];
            p.orb(sx, sy, br, c(light), c(dark), None);
            p.stroke_circle(sx, sy, br, ca(0xFFFFFF, 0.35), 0.7);
        }

        // ── theory card on the right ─────────────────────────────────────
        let right_space = w - lay.board_right;
        let sigma_th = 0.5 * nf.sqrt();
        if right_space > 124.0 {
            let card_w = 110.0;
            let rx =
                (lay.board_right + ((right_space - card_w) * 0.5).max(14.0)).min(w - 18.0 - card_w);
            let cy0 = lay.bin_top_px - 6.0;
            p.text_tracked(
                "THEORY",
                rx,
                cy0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.38),
                "left",
                1.8,
            );
            p.text(
                &format!("σ {:.2}", sigma_th),
                rx,
                cy0 + 27.0,
                Face::MonoMed,
                17.0,
                ca(0xFFE2B0, 0.9),
                "left",
            );
            p.text(
                "ideal binomial",
                rx,
                cy0 + 42.0,
                Face::Sans,
                10.2,
                ca(IVORY, 0.45),
                "left",
            );
            p.line(rx, cy0 + 56.0, rx + card_w, cy0 + 56.0, ca(IVORY, 0.1), 1.0);
            let lines = [
                ("ROWS", format!("n = {}", n)),
                ("TRIALS", format!("{}", self.landed)),
                ("OBSERVED σ", format!("{:.2}", self.observed_std())),
                ("PEAK BIN", format!("{}", maxc as u32)),
            ];
            for (i, (k, v)) in lines.iter().enumerate() {
                let y = cy0 + 76.0 + i as f64 * 22.0;
                p.text_tracked(k, rx, y, Face::Mono, 7.3, ca(IVORY, 0.35), "left", 1.3);
                p.text(
                    v,
                    rx + card_w,
                    y,
                    Face::MonoMed,
                    9.6,
                    ca(IVORY, 0.78),
                    "right",
                );
            }
            let ly = cy0 + 176.0;
            p.dashed_line(
                rx,
                ly,
                rx + 24.0,
                ly,
                rgba(255.0, 234.0, 196.0, 0.85),
                1.7,
                4.0,
                4.0,
            );
            p.text(
                "expected bell",
                rx + 31.0,
                ly + 3.5,
                Face::Sans,
                9.8,
                ca(IVORY, 0.55),
                "left",
            );
            p.fill_rrect(rx, ly + 17.0, 24.0, 8.0, 3.0, rgba(255.0, 193.0, 94.0, 0.6));
            p.text(
                "observed bins",
                rx + 31.0,
                ly + 24.5,
                Face::Sans,
                9.8,
                ca(IVORY, 0.55),
                "left",
            );
        }
    }

    fn observed_std(&self) -> f64 {
        self.scope_v
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let t = self.landed.max(1) as f64;
        let mean = if self.landed == 0 {
            0.0
        } else {
            self.sum_k / t
        };
        let var = if self.landed == 0 {
            0.0
        } else {
            (self.sum_k2 / t - mean * mean).max(0.0)
        };
        let std = var.sqrt();
        let mean_s = format!("{}{:.2}", if mean >= 0.0 { "+" } else { "−" }, mean.abs());
        vec![
            Metric::new("Beads landed", fmt(self.landed as f64, 0), ""),
            Metric::new("Mean bin", mean_s, "bins"),
            Metric::new("Std. deviation", format!("{:.2}", std), "bins"),
            Metric::new(
                "Ideal binomial",
                format!("{:.2}", 0.5 * (self.rows as f64).sqrt()),
                "bins",
            ),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

fn binom_peak(n: usize) -> f64 {
    let k = n / 2;
    let mut c = 1.0;
    for i in 1..=k {
        c *= (n - k + i) as f64 / i as f64;
    }
    c / 2f64.powi(n as i32)
}
