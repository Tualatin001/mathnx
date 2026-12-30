//! 08 · CLOTH DYNAMICS — a 30×22 XPBD/position-based cloth lattice (660 nodes,
//! 3,702 distance constraints) pinned at the top corners and driven by a
//! turbulent wind field. Rendered as a vertex-coloured GPU triangle mesh.
use crate::gfx::*;
use crate::models::Metric;
use crate::Input;

const COLS: usize = 30;
const ROWS: usize = 22;
const NODES: usize = COLS * ROWS;
const CLOTH_W: f64 = 1.0;
const CLOTH_H: f64 = 1.32;

#[derive(Clone, Copy)]
struct Link {
    a: u16,
    b: u16,
    rest: f64,
    stiff: f64,
}

pub struct Cloth {
    wind: f64,
    stiffness: f64,
    gravity: f64,
    damping: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    px: Vec<f64>,
    py: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    inv_mass: Vec<f64>,
    links: Vec<Link>,
    // reusable render scratch
    sx: Vec<f64>,
    sy: Vec<f64>,
    // interaction
    grab: Option<usize>,
    grab_target: (f64, f64),
    gust: f64,
    sim_t: f64,
    mean_speed: f64,
    peak_strain: f64,
    mean_x: f64,
    scope_v: [f64; 2],
}

impl Cloth {
    pub fn new() -> Self {
        let mut c = Cloth {
            wind: 0.52,
            stiffness: 0.8,
            gravity: 0.86,
            damping: 0.020,
            x: vec![0.0; NODES],
            y: vec![0.0; NODES],
            px: vec![0.0; NODES],
            py: vec![0.0; NODES],
            vx: vec![0.0; NODES],
            vy: vec![0.0; NODES],
            inv_mass: vec![1.0; NODES],
            links: Vec::with_capacity(4096),
            sx: vec![0.0; NODES],
            sy: vec![0.0; NODES],
            grab: None,
            grab_target: (0.0, 0.0),
            gust: 0.0,
            sim_t: 0.0,
            mean_speed: 0.0,
            peak_strain: 0.0,
            mean_x: 0.5,
            scope_v: [0.0, 0.0],
        };
        c.build_links();
        c.reset(800.0, 700.0);
        c
    }

    fn idx(i: usize, j: usize) -> usize {
        j * COLS + i
    }

    fn build_links(&mut self) {
        self.links.clear();
        let dx = CLOTH_W / (COLS - 1) as f64;
        let dy = CLOTH_H / (ROWS - 1) as f64;
        let diag = (dx * dx + dy * dy).sqrt();
        for j in 0..ROWS {
            for i in 0..COLS {
                let a = Self::idx(i, j);
                if i + 1 < COLS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i + 1, j) as u16,
                        rest: dx,
                        stiff: 1.0,
                    });
                }
                if j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i, j + 1) as u16,
                        rest: dy,
                        stiff: 1.0,
                    });
                }
                if i + 1 < COLS && j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i + 1, j + 1) as u16,
                        rest: diag,
                        stiff: 0.09,
                    });
                }
                if i > 0 && j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i - 1, j + 1) as u16,
                        rest: diag,
                        stiff: 0.09,
                    });
                }
                if i + 2 < COLS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i + 2, j) as u16,
                        rest: dx * 2.0,
                        stiff: 0.16,
                    });
                }
                if j + 2 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i, j + 2) as u16,
                        rest: dy * 2.0,
                        stiff: 0.16,
                    });
                }
            }
        }
    }

    fn view(w: f64, h: f64) -> (f64, f64, f64) {
        let scale = (w * 0.62).min((h * 0.64) / CLOTH_H).max(60.0);
        let left = (w - CLOTH_W * scale) * 0.5;
        let top = h * 0.20;
        (scale, left, top)
    }

    fn to_world(w: f64, h: f64, sx: f64, sy: f64) -> (f64, f64) {
        let (scale, left, top) = Self::view(w, h);
        ((sx - left) / scale, (sy - top) / scale)
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        let dx = CLOTH_W / (COLS - 1) as f64;
        let dy = CLOTH_H / (ROWS - 1) as f64;
        for j in 0..ROWS {
            for i in 0..COLS {
                let k = Self::idx(i, j);
                let x = i as f64 * dx;
                let y = j as f64 * dy;
                self.x[k] = x;
                self.y[k] = y;
                self.px[k] = x;
                self.py[k] = y;
                self.vx[k] = 0.0;
                self.vy[k] = 0.0;
                self.inv_mass[k] = 1.0;
            }
        }
        // pin the two top corners
        self.inv_mass[Self::idx(0, 0)] = 0.0;
        self.inv_mass[Self::idx(COLS - 1, 0)] = 0.0;
        self.grab = None;
        self.gust = 0.0;
        self.sim_t = 0.0;
        let idle = Input::default();
        for _ in 0..70 {
            self.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "wind" => self.wind = value.clamp(0.0, 1.0),
            "stiffness" => self.stiffness = value.clamp(0.15, 1.0),
            "gravity" => self.gravity = value.clamp(0.0, 2.4),
            "damping" => self.damping = value.clamp(0.0, 0.12),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "gust" => {
                self.gust = 1.0;
                for k in 0..NODES {
                    if self.inv_mass[k] == 0.0 {
                        continue;
                    }
                    let phase = k as f64 * 0.73;
                    self.vx[k] += 1.25 + 0.55 * phase.sin();
                    self.vy[k] += 0.35 * (phase * 1.7).cos();
                }
            }
            "reset" => self.reset(800.0, 700.0),
            _ => {}
        }
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let dt = dt.clamp(0.0, 0.0334);
        if input.pressed && self.grab.is_none() {
            let (wx, wy) = Self::to_world(w, h, input.x, input.y);
            let mut best: Option<(f64, usize)> = None;
            for k in 0..NODES {
                if self.inv_mass[k] == 0.0 {
                    continue;
                }
                let d2 = (self.x[k] - wx).powi(2) + (self.y[k] - wy).powi(2);
                if d2 < 0.20 * 0.20 && best.map(|b| d2 < b.0).unwrap_or(true) {
                    best = Some((d2, k));
                }
            }
            if let Some((_, k)) = best {
                self.grab = Some(k);
                self.grab_target = (wx, wy);
            }
        }
        if let Some(k) = self.grab {
            if input.down {
                let (wx, wy) = Self::to_world(w, h, input.x, input.y);
                self.grab_target = (wx.clamp(-0.35, 1.45), wy.clamp(-0.05, 2.3));
                let _ = k;
            } else {
                self.grab = None;
            }
        }
        if dt > 0.0 {
            let sub = 2usize;
            let hstep = dt / sub as f64;
            for _ in 0..sub {
                self.substep(hstep);
            }
            self.sim_t += dt;
        }
        self.measure();
    }

    fn substep(&mut self, dt: f64) {
        let grav = 1.55 * self.gravity;
        self.gust *= (-1.4 * dt).exp();
        let t = self.sim_t;
        let gust = self.gust;
        let wind_amp = self.wind * (5.6 + 3.4 * gust);
        let damp = (-self.damping * dt * 3.0).exp();
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                continue;
            }
            let j = (k / COLS) as f64;
            let i = (k % COLS) as f64;
            // turbulent wind: travelling gust front + fine ripples
            let traveller = (t * 2.0 - j * 0.30 + 0.6 * (t * 1.3 + i * 0.35).sin()).sin();
            let wv =
                wind_amp * (0.56 + 0.48 * traveller + 0.30 * (t * 5.4 + i * 0.72 - j * 0.20).sin());
            let wu = wind_amp * 0.34 * (t * 4.1 + i * 0.55 + j * 1.15).cos();
            self.vx[k] = (self.vx[k] + wv * dt) * damp;
            self.vy[k] = (self.vy[k] + (grav + wu) * dt) * damp;
            self.px[k] = self.x[k];
            self.py[k] = self.y[k];
            self.x[k] += self.vx[k] * dt;
            self.y[k] += self.vy[k] * dt;
        }
        if let Some(g) = self.grab {
            self.x[g] = self.grab_target.0;
            self.y[g] = self.grab_target.1;
        }
        let iters = 18usize;
        let stiff = self.stiffness;
        let nlinks = self.links.len();
        for _ in 0..iters {
            for li in 0..nlinks {
                let l = self.links[li];
                let a = l.a as usize;
                let b = l.b as usize;
                let wa = self.inv_mass[a];
                let wb = self.inv_mass[b];
                let wsum = wa + wb;
                if wsum <= 0.0 {
                    continue;
                }
                let dx = self.x[b] - self.x[a];
                let dy = self.y[b] - self.y[a];
                let d2 = dx * dx + dy * dy;
                if d2 < 1e-12 {
                    continue;
                }
                let d = d2.sqrt();
                let diff = (d - l.rest) / d * (l.stiff * stiff);
                let cx = dx * diff;
                let cy = dy * diff;
                let fa = wa / wsum;
                let fb = wb / wsum;
                self.x[a] += cx * fa;
                self.y[a] += cy * fa;
                self.x[b] -= cx * fb;
                self.y[b] -= cy * fb;
            }
            if let Some(g) = self.grab {
                self.x[g] = self.grab_target.0;
                self.y[g] = self.grab_target.1;
            }
        }
        // bounds (soft walls of the display tank)
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                continue;
            }
            if self.x[k] < -0.45 {
                self.x[k] = -0.45;
            }
            if self.x[k] > 1.75 {
                self.x[k] = 1.75;
            }
            if self.y[k] > 2.5 {
                self.y[k] = 2.5;
            }
            if self.y[k] < -0.25 {
                self.y[k] = -0.25;
            }
        }
        let inv_dt = 1.0 / dt;
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                self.vx[k] = 0.0;
                self.vy[k] = 0.0;
            } else {
                self.vx[k] = (self.x[k] - self.px[k]) * inv_dt;
                self.vy[k] = (self.y[k] - self.py[k]) * inv_dt;
            }
        }
    }

    fn measure(&mut self) {
        let mut sv = 0.0;
        let mut sy = 0.0;
        let mut free = 0usize;
        for k in 0..NODES {
            sv += (self.vx[k] * self.vx[k] + self.vy[k] * self.vy[k]).sqrt();
            if self.inv_mass[k] != 0.0 {
                sy += self.x[k];
                free += 1;
            }
        }
        self.mean_speed = sv / NODES as f64;
        self.mean_x = if free > 0 { sy / free as f64 } else { 0.5 };
        // peak strain over structural + bend links
        let mut peak = 0.0_f64;
        for l in &self.links {
            if l.stiff < 0.9 {
                continue;
            }
            let a = l.a as usize;
            let b = l.b as usize;
            let dx = self.x[b] - self.x[a];
            let dy = self.y[b] - self.y[a];
            let d = (dx * dx + dy * dy).sqrt();
            if l.rest > 1e-6 {
                peak = peak.max(((d - l.rest) / l.rest).abs());
            }
        }
        self.peak_strain = peak;
        self.scope_v = [self.mean_speed, self.mean_x - 0.5];
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x0D0911),
            c(0x05060B),
            &[
                (
                    w * 0.46,
                    h * 0.34,
                    w * 0.52,
                    w * 0.52,
                    rgba(255.0, 120.0, 80.0, 0.075),
                ),
                (
                    w * 0.72,
                    h * 0.78,
                    w * 0.46,
                    w * 0.46,
                    rgba(130.0, 90.0, 220.0, 0.05),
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

        let (scale, left, top) = Self::view(w, h);

        // wind streaks in the background
        for k in 0..18 {
            let kf = k as f64;
            let phase =
                (time * (0.14 + self.wind * 0.22) * (0.65 + (kf * 0.371).sin().abs() * 0.7)
                    + kf * 0.173)
                    .fract();
            let x = -40.0 + phase * (w + 80.0);
            let y = top + (kf / 18.0) * (CLOTH_H * scale) + (time * 0.9 + kf * 1.7).sin() * 10.0;
            let len = 26.0 + 34.0 * (kf * 1.3).sin().abs() + self.wind * 34.0;
            let a = (0.03 + self.wind * 0.12) * (0.25 + 2.2 * phase * (1.0 - phase));
            p.line(
                x,
                y,
                x + len,
                y - 2.0 * (kf * 0.7).cos(),
                rgba(255.0, 225.0, 195.0, a),
                1.1,
            );
        }

        // map cloth nodes to screen
        for k in 0..NODES {
            self.sx[k] = left + self.x[k] * scale;
            self.sy[k] = top + self.y[k] * scale;
        }

        // soft bloom behind the cloth
        let mid_x =
            0.5 * (self.sx[Self::idx(0, ROWS / 2)] + self.sx[Self::idx(COLS - 1, ROWS / 2)]);
        let mid_y = top + CLOTH_H * scale * 0.56;
        p.glow_ellipse(
            mid_x,
            mid_y,
            scale * 0.62,
            CLOTH_H * scale * 0.48,
            rgba(255.0, 115.0, 85.0, 0.10),
        );

        // cloth vertex colours: wine → coral → gold, brightened by billow/speed
        let wine = c(0x3E1447);
        let rose = c(0xBE2A5C);
        let coral = c(0xFF6E4E);
        let gold = c(0xFFD18A);
        let n = COLS * ROWS;
        // reusable colour cache on the stack (NODES = 660)
        let mut cols = [Col::transparent(); NODES];
        for k in 0..n {
            let j = k / COLS;
            let i = k % COLS;
            let ty = j as f64 / (ROWS - 1) as f64;
            let speed = (self.vx[k] * self.vx[k] + self.vy[k] * self.vy[k]).sqrt();
            let rest_x = i as f64 / (COLS - 1) as f64;
            let dx = self.x[k] - rest_x;
            let billow = (dx * 1.35
                + 0.11 * (time * 2.4 + i as f64 * 0.31 + j as f64 * 0.45).sin())
            .clamp(-1.0, 1.0);
            let mut col = wine.mix(rose, (0.18 + ty * 0.92).clamp(0.0, 1.0) as f32);
            col = col.mix(
                coral,
                ((0.10 + ty * 0.52 + billow * 0.34).clamp(0.0, 1.0)) as f32,
            );
            let hi = ((billow * 0.62 + 0.30) * (0.45 + 0.55 * ty) + (speed * 0.055).min(0.18))
                .clamp(0.0, 1.0);
            col = col.mix(gold, (hi * 0.78) as f32);
            cols[k] = col.with_a(0.96);
        }
        // drop shadow on the wall behind the cloth (still inside the same POLY batch)
        let shadow = ca(0x02030A, 0.34);
        for j in 0..(ROWS - 1) {
            for i in 0..(COLS - 1) {
                let a = Self::idx(i, j);
                let b = Self::idx(i + 1, j);
                let c_ = Self::idx(i + 1, j + 1);
                let d = Self::idx(i, j + 1);
                p.quad_colors(
                    [
                        (self.sx[a] + 14.0, self.sy[a] + 16.0),
                        (self.sx[b] + 14.0, self.sy[b] + 16.0),
                        (self.sx[c_] + 14.0, self.sy[c_] + 16.0),
                        (self.sx[d] + 14.0, self.sy[d] + 16.0),
                    ],
                    [shadow, shadow, shadow, shadow],
                );
            }
        }
        // cells: 29 × 21 = 609 quads (1,218 triangles) in one POLY batch
        for j in 0..(ROWS - 1) {
            for i in 0..(COLS - 1) {
                let a = Self::idx(i, j);
                let b = Self::idx(i + 1, j);
                let c_ = Self::idx(i + 1, j + 1);
                let d = Self::idx(i, j + 1);
                p.quad_colors(
                    [
                        (self.sx[a], self.sy[a]),
                        (self.sx[b], self.sy[b]),
                        (self.sx[c_], self.sy[c_]),
                        (self.sx[d], self.sy[d]),
                    ],
                    [cols[a], cols[b], cols[c_], cols[d]],
                );
            }
        }
        // woven mesh lines (structural weave) in a single LINE batch
        for j in 0..ROWS {
            for i in 0..COLS {
                let k = Self::idx(i, j);
                if i + 1 < COLS {
                    let q = Self::idx(i + 1, j);
                    p.line(
                        self.sx[k],
                        self.sy[k],
                        self.sx[q],
                        self.sy[q],
                        rgba(30.0, 8.0, 20.0, 0.30),
                        0.9,
                    );
                }
                if j + 1 < ROWS {
                    let q = Self::idx(i, j + 1);
                    p.line(
                        self.sx[k],
                        self.sy[k],
                        self.sx[q],
                        self.sy[q],
                        rgba(30.0, 8.0, 20.0, 0.30),
                        0.9,
                    );
                }
            }
        }
        // bright selvedge edges (top, bottom, left, right borders)
        for i in 0..(COLS - 1) {
            let a = Self::idx(i, 0);
            let b = Self::idx(i + 1, 0);
            p.line(
                self.sx[a],
                self.sy[a],
                self.sx[b],
                self.sy[b],
                rgba(255.0, 215.0, 170.0, 0.55),
                1.4,
            );
            let c = Self::idx(i, ROWS - 1);
            let d = Self::idx(i + 1, ROWS - 1);
            p.line(
                self.sx[c],
                self.sy[c],
                self.sx[d],
                self.sy[d],
                rgba(255.0, 190.0, 140.0, 0.42),
                1.2,
            );
        }
        for j in 0..(ROWS - 1) {
            let a = Self::idx(0, j);
            let b = Self::idx(0, j + 1);
            p.line(
                self.sx[a],
                self.sy[a],
                self.sx[b],
                self.sy[b],
                rgba(255.0, 190.0, 140.0, 0.34),
                1.1,
            );
            let c = Self::idx(COLS - 1, j);
            let d = Self::idx(COLS - 1, j + 1);
            p.line(
                self.sx[c],
                self.sy[c],
                self.sx[d],
                self.sy[d],
                rgba(255.0, 190.0, 140.0, 0.34),
                1.1,
            );
        }

        // gantry rail with the two pins
        let rail_y = top - 16.0;
        let px0 = self.sx[Self::idx(0, 0)];
        let py0 = self.sy[Self::idx(0, 0)];
        let px1 = self.sx[Self::idx(COLS - 1, 0)];
        let py1 = self.sy[Self::idx(COLS - 1, 0)];
        p.fill_rrect_grad(
            px0 - 44.0,
            rail_y - 8.0,
            (px1 - px0) + 88.0,
            13.0,
            6.0,
            c(0x232B3A),
            c(0x0D111A),
        );
        p.stroke_rrect(
            px0 - 44.0,
            rail_y - 8.0,
            (px1 - px0) + 88.0,
            13.0,
            6.0,
            ca(0xFFFFFF, 0.14),
            1.0,
        );
        for k in 0..6 {
            let bx = px0 - 26.0 + k as f64 * ((px1 - px0) + 52.0) / 5.0;
            p.fill_circle(bx, rail_y - 1.5, 1.8, ca(ORANGE, 0.45));
        }
        for (px, py) in [(px0, py0), (px1, py1)] {
            p.line(px, rail_y + 4.0, px, py, ca(IVORY, 0.55), 2.0);
            p.glow(px, py, 30.0, ca(ORANGE, 0.28));
            p.orb(
                px,
                py,
                6.4,
                c(0xFFE9C6),
                c(0xA9692E),
                Some((c(ORANGE), 0.25)),
            );
            p.stroke_circle(px, py, 10.0, ca(ORANGE, 0.25), 1.0);
        }

        // pointer tether cue
        if let Some(g) = self.grab {
            let gx = self.sx[g];
            let gy = self.sy[g];
            p.line(
                gx,
                gy,
                input.x,
                input.y,
                rgba(255.0, 220.0, 170.0, 0.35),
                1.2,
            );
            p.stroke_circle(gx, gy, 12.0, ca(ORANGE, 0.6), 1.2);
            p.fill_circle(input.x, input.y, 3.2, c(0xFFE6BE));
        } else if input.inside {
            p.stroke_circle(input.x, input.y, 7.0, ca(IVORY, 0.18), 1.0);
        }

        // wind indicator top-right
        let narrow = w < 620.0;
        let wx = if narrow { w - 96.0 } else { w - 118.0 };
        let wy = 98.0;
        let wind_len = if narrow {
            16.0 + self.wind * 34.0
        } else {
            22.0 + self.wind * 58.0
        };
        p.arrow(wx, wy, wx + wind_len, wy, ca(ORANGE, 0.78), 1.6, 6.5);
        p.text_tracked(
            "WIND",
            wx,
            wy - 11.0,
            Face::Mono,
            7.4,
            ca(IVORY, 0.42),
            "left",
            1.4,
        );
        if !narrow {
            p.text(
                &format!("{:.0}%", self.wind * 100.0),
                wx + wind_len + 8.0,
                wy + 3.0,
                Face::MonoMed,
                9.6,
                ca(ORANGE, 0.85),
                "left",
            );
        }

        // annotations (top-left, clear of the HTML hint pill)
        if narrow {
            p.text_tracked(
                "XPBD CLOTH  ·  660 NODES",
                30.0,
                102.0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.42),
                "left",
                1.3,
            );
        } else {
            p.text_tracked(
                "POSITION-BASED CLOTH  ·  660 NODES  ·  3,702 CONSTRAINTS",
                30.0,
                98.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.42),
                "left",
                1.4,
            );
            p.text_tracked(
                "XPBD  ·  VERLET PREDICT  ·  18 GAUSS–SEIDEL PASSES  ·  DRAG TO PULL",
                30.0,
                113.0,
                Face::Mono,
                7.4,
                ca(IVORY, 0.27),
                "left",
                1.3,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Nodes", format!("{}", NODES), "XPBD"),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
            Metric::new(
                "Peak strain",
                format!("{:.1}", self.peak_strain * 100.0),
                "%",
            ),
            Metric::new("Mean sway", format!("{:+.2}", self.mean_x - 0.5), "u"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_corners_stay_fixed_and_nodes_stay_bounded() {
        let mut c = Cloth::new();
        let p0 = (c.x[0], c.y[0]);
        let p1 = (c.x[COLS - 1], c.y[COLS - 1]);
        let idle = Input::default();
        c.action("gust");
        for _ in 0..180 {
            c.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
        assert_eq!((c.x[0], c.y[0]), p0, "left pin moved");
        assert_eq!((c.x[COLS - 1], c.y[COLS - 1]), p1, "right pin moved");
        for k in 0..NODES {
            assert!(c.x[k].is_finite() && c.y[k].is_finite());
            assert!(
                c.x[k] >= -0.46 && c.x[k] <= 1.76,
                "node {} left the tank in x: {}",
                k,
                c.x[k]
            );
            assert!(
                c.y[k] >= -0.26 && c.y[k] <= 2.51,
                "node {} left the tank in y: {}",
                k,
                c.y[k]
            );
        }
        assert!(c.mean_speed.is_finite() && c.mean_speed < 25.0);
    }
}
