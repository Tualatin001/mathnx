//! 04 · GALAXY COLLISION — two 384-star disc galaxies on a merging encounter,
//! integrated with a symplectic drift-kick-drift scheme and a Barnes–Hut
//! quadtree (O(N log N)) rebuilt every substep.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use std::f64::consts::TAU;

const HALF: usize = 384;
const STARS: usize = HALF * 2;
const G: f64 = 1.0;
const THETA2: f64 = 0.65 * 0.65;
const MAX_DEPTH: u32 = 16;
const STAR_MASS: f64 = 1.0 / HALF as f64;

#[derive(Clone, Copy)]
struct Node {
    cx: f64,
    cy: f64,
    half: f64,
    mass: f64,
    mx: f64,
    my: f64,
    child: [i32; 4],
    star: i32, // >=0 leaf star, -1 empty, -2 internal, -3 sink
}

impl Node {
    fn empty(cx: f64, cy: f64, half: f64) -> Self {
        Node {
            cx,
            cy,
            half,
            mass: 0.0,
            mx: 0.0,
            my: 0.0,
            child: [-1; 4],
            star: -1,
        }
    }
}

pub struct GalaxyCollision {
    time_flow: f64,
    spin: f64,
    impact: f64,
    softening: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    ax: Vec<f64>,
    ay: Vec<f64>,
    size: Vec<f32>,
    bright: Vec<f32>,
    nodes: Vec<Node>,
    stack: Vec<usize>,
    sim_t: f64,
    core0: (f64, f64),
    core1: (f64, f64),
    mean_speed: f64,
    scope_v: [f64; 2],
}

impl GalaxyCollision {
    pub fn new() -> Self {
        let mut g = GalaxyCollision {
            time_flow: 1.0,
            spin: 1.0,
            impact: 0.25,
            softening: 0.06,
            x: vec![0.0; STARS],
            y: vec![0.0; STARS],
            vx: vec![0.0; STARS],
            vy: vec![0.0; STARS],
            ax: vec![0.0; STARS],
            ay: vec![0.0; STARS],
            size: vec![1.0; STARS],
            bright: vec![1.0; STARS],
            nodes: Vec::with_capacity(8192),
            stack: Vec::with_capacity(256),
            sim_t: 0.0,
            core0: (-1.3, 0.0),
            core1: (1.3, 0.0),
            mean_speed: 0.0,
            scope_v: [2.6, 0.0],
        };
        g.build_initial();
        g.reset(800.0, 700.0);
        g
    }

    fn view(w: f64, h: f64) -> (f64, f64, f64) {
        let scale = (w * 0.29).min(h * 0.35).min(330.0);
        (scale, w * 0.5, h * 0.50)
    }

    fn build_initial(&mut self) {
        let mut rng = Rng::new(0x6A1A4759);
        let off = 0.58 * self.impact;
        let v_enc = 0.31;
        let v_tan = 0.07 * self.impact;
        let a = 0.40_f64;
        let rmax = 1.14_f64;
        let m_norm = 1.0 - (1.0 + rmax / a) * (-rmax / a).exp();
        let eps2 = 0.10 * 0.10;
        for g in 0..2 {
            let sign = if g == 0 { -1.0 } else { 1.0 };
            let gcx = sign * 1.42;
            let gcy = if g == 0 { -off } else { off };
            let gvx = -sign * v_enc;
            let gvy = if g == 0 { v_tan } else { -v_tan };
            for k in 0..HALF {
                let i = g * HALF + k;
                // exponential-disc radius (inverse-CDF, truncated)
                let mut r = 0.035;
                for _ in 0..8 {
                    let u = rng.f().clamp(1e-4, 0.985);
                    let rr = -a * (1.0 - u * (1.0 - (-rmax / a).exp())).ln();
                    if rr <= rmax {
                        r = rr.max(0.035);
                        break;
                    }
                }
                // two logarithmic spiral arms with angular scatter
                let arm = (k & 1) as f64 * std::f64::consts::PI;
                let scatter = (rng.f() + rng.f() - 1.0) * 0.62;
                let th = arm + 2.30 * (r / a + 0.30).ln() + scatter;
                let (s, c_) = th.sin_cos();
                let m_enc = ((1.0 - (1.0 + r / a) * (-r / a).exp()) / m_norm).clamp(0.0, 1.0);
                // softened circular speed: v² = G M(<r) r² / (r² + ε²)^(3/2)
                let vcirc = (G * m_enc * r * r / (r * r + eps2).powf(1.5)).sqrt();
                let vc = vcirc * self.spin;
                let gx = gcx + r * c_;
                let gy = gcy + r * s;
                let disp_x = (rng.f() - 0.5) * 0.07;
                let disp_y = (rng.f() - 0.5) * 0.07;
                self.x[i] = gx;
                self.y[i] = gy;
                self.vx[i] = gvx - s * vc + disp_x;
                self.vy[i] = gvy + c_ * vc + disp_y;
                self.size[i] = (0.75 + 1.45 * rng.f().powf(2.2)) as f32;
                self.bright[i] = (0.5 + 0.5 * rng.f()) as f32;
            }
        }
        // deterministic per-star jitter for the render size so reset is stable
        for i in 0..STARS {
            let seed = ((i as f64 + 1.0) * 12.9898).sin().abs();
            self.size[i] = (0.8 + 1.2 * seed * seed) as f32;
        }
        for i in 0..STARS {
            self.ax[i] = 0.0;
            self.ay[i] = 0.0;
        }
        self.sim_t = 0.0;
    }

    fn insert(&mut self, node: usize, star: usize, depth: u32) {
        let m = STAR_MASS;
        let sx = self.x[star];
        let sy = self.y[star];
        {
            let n = &mut self.nodes[node];
            n.mass += m;
            n.mx += m * sx;
            n.my += m * sy;
            if n.star == -3 {
                return;
            }
        }
        let leaf = self.nodes[node].star;
        if leaf == -1 {
            self.nodes[node].star = star as i32;
            return;
        }
        if leaf >= 0 {
            if depth >= MAX_DEPTH {
                self.nodes[node].star = -3;
                return;
            }
            let old = leaf as usize;
            {
                let n = &mut self.nodes[node];
                n.star = -2;
                n.half *= 0.5;
            }
            let ncx = self.nodes[node].cx;
            let ncy = self.nodes[node].cy;
            let nhalf = self.nodes[node].half;
            let base = self.nodes.len();
            self.nodes
                .push(Node::empty(ncx - nhalf, ncy - nhalf, nhalf));
            self.nodes
                .push(Node::empty(ncx + nhalf, ncy - nhalf, nhalf));
            self.nodes
                .push(Node::empty(ncx - nhalf, ncy + nhalf, nhalf));
            self.nodes
                .push(Node::empty(ncx + nhalf, ncy + nhalf, nhalf));
            self.nodes[node].child = [
                base as i32,
                (base + 1) as i32,
                (base + 2) as i32,
                (base + 3) as i32,
            ];
            self.insert_child(node, old, depth + 1);
            self.insert_child(node, star, depth + 1);
        } else {
            self.insert_child(node, star, depth + 1);
        }
    }

    fn insert_child(&mut self, node: usize, star: usize, depth: u32) {
        let n = self.nodes[node];
        let q =
            (if self.x[star] >= n.cx { 1 } else { 0 }) | (if self.y[star] >= n.cy { 2 } else { 0 });
        let child = n.child[q];
        if child >= 0 {
            self.insert(child as usize, star, depth);
        }
    }

    fn build_tree(&mut self) {
        let mut xmin = f64::INFINITY;
        let mut xmax = f64::NEG_INFINITY;
        let mut ymin = f64::INFINITY;
        let mut ymax = f64::NEG_INFINITY;
        for i in 0..STARS {
            xmin = xmin.min(self.x[i]);
            xmax = xmax.max(self.x[i]);
            ymin = ymin.min(self.y[i]);
            ymax = ymax.max(self.y[i]);
        }
        let cx = 0.5 * (xmin + xmax);
        let cy = 0.5 * (ymin + ymax);
        let half = (0.5 * (xmax - xmin).max(ymax - ymin) + 0.02).max(0.1);
        self.nodes.clear();
        self.nodes.push(Node::empty(cx, cy, half));
        for i in 0..STARS {
            self.insert(0, i, 0);
        }
    }

    fn accelerations(&mut self) {
        let eps2 = self.softening * self.softening;
        for i in 0..STARS {
            let xi = self.x[i];
            let yi = self.y[i];
            let mut axi = 0.0;
            let mut ayi = 0.0;
            self.stack.clear();
            self.stack.push(0);
            while let Some(ni) = self.stack.pop() {
                let nd = self.nodes[ni];
                if nd.mass <= 0.0 {
                    continue;
                }
                if nd.star >= 0 {
                    let j = nd.star as usize;
                    if j == i {
                        continue;
                    }
                    let dx = self.x[j] - xi;
                    let dy = self.y[j] - yi;
                    let r2 = dx * dx + dy * dy + eps2;
                    let inv = G * STAR_MASS / (r2 * r2.sqrt());
                    axi += dx * inv;
                    ayi += dy * inv;
                } else {
                    let inv_m = 1.0 / nd.mass;
                    let dx = nd.mx * inv_m - xi;
                    let dy = nd.my * inv_m - yi;
                    let r2 = dx * dx + dy * dy + eps2;
                    let size = 4.0 * nd.half * nd.half;
                    if nd.star == -3 || size < THETA2 * r2 {
                        let inv = G * nd.mass / (r2 * r2.sqrt());
                        axi += dx * inv;
                        ayi += dy * inv;
                    } else {
                        for &c in &nd.child {
                            if c >= 0 {
                                self.stack.push(c as usize);
                            }
                        }
                    }
                }
            }
            self.ax[i] = axi;
            self.ay[i] = ayi;
        }
    }

    fn advance(&mut self, dt: f64) {
        let sub = 2;
        let h = dt / sub as f64;
        for _ in 0..sub {
            let half_h = 0.5 * h;
            for i in 0..STARS {
                self.x[i] += self.vx[i] * half_h;
                self.y[i] += self.vy[i] * half_h;
            }
            self.build_tree();
            self.accelerations();
            for i in 0..STARS {
                self.vx[i] += self.ax[i] * h;
                self.vy[i] += self.ay[i] * h;
                self.x[i] += self.vx[i] * half_h;
                self.y[i] += self.vy[i] * half_h;
            }
            self.sim_t += h;
        }
        let _ = dt;
    }

    fn refresh_readouts(&mut self) {
        let mut c0x = 0.0;
        let mut c0y = 0.0;
        let mut c1x = 0.0;
        let mut c1y = 0.0;
        for i in 0..HALF {
            c0x += self.x[i];
            c0y += self.y[i];
            c1x += self.x[HALF + i];
            c1y += self.y[HALF + i];
        }
        let inv = 1.0 / HALF as f64;
        self.core0 = (c0x * inv, c0y * inv);
        self.core1 = (c1x * inv, c1y * inv);
        let sep =
            ((self.core1.0 - self.core0.0).powi(2) + (self.core1.1 - self.core0.1).powi(2)).sqrt();
        let mut sv = 0.0;
        for i in 0..STARS {
            sv += (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt();
        }
        self.mean_speed = sv / STARS as f64;
        self.scope_v = [sep, self.mean_speed];
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.build_initial();
        let idle = Input::default();
        // Pre-roll the infall so the discs are already interacting on arrival.
        for _ in 0..46 {
            self.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "time_flow" => {
                self.time_flow = value.clamp(0.2, 2.5);
            }
            "spin" => {
                self.spin = value.clamp(0.5, 1.6);
                self.reset(800.0, 700.0);
            }
            "impact" => {
                self.impact = value.clamp(-1.0, 1.0);
                self.reset(800.0, 700.0);
            }
            "softening" => {
                self.softening = value.clamp(0.015, 0.18);
            }
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "replay" {
            self.reset(800.0, 700.0);
        }
    }

    fn pointer_kick(&mut self, input: &Input, w: f64, h: f64) {
        if !(input.down && (input.dx != 0.0 || input.dy != 0.0)) {
            return;
        }
        let (scale, cx, cy) = Self::view(w, h);
        let wx = (input.x - cx) / scale;
        let wy = (input.y - cy) / scale;
        let kick_x = (input.dx / scale).clamp(-2.5, 2.5) * 0.20;
        let kick_y = (input.dy / scale).clamp(-2.5, 2.5) * 0.20;
        let r2 = 0.62 * 0.62;
        for i in 0..STARS {
            let dx = self.x[i] - wx;
            let dy = self.y[i] - wy;
            let d2 = dx * dx + dy * dy;
            if d2 < r2 {
                let fall = 1.0 - d2 / r2;
                self.vx[i] += kick_x * fall;
                self.vy[i] += kick_y * fall;
            }
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.pointer_kick(input, w, h);
        self.refresh_readouts();
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let dt = dt.clamp(0.0, 0.0334) * self.time_flow;
        if dt > 0.0 {
            self.advance(dt);
        }
        self.pointer_kick(input, w, h);
        self.refresh_readouts();
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x060812),
            c(0x03040A),
            &[
                (
                    w * 0.26,
                    h * 0.46,
                    w * 0.44,
                    w * 0.44,
                    rgba(255.0, 150.0, 80.0, 0.055),
                ),
                (
                    w * 0.74,
                    h * 0.54,
                    w * 0.44,
                    w * 0.44,
                    rgba(90.0, 130.0, 255.0, 0.065),
                ),
            ],
            0.62,
        );
        star_field(p, w, h, 0x611A5E, 250, c(0xE6EAFF), 0.62);

        let (scale, cx, cy) = Self::view(w, h);

        // instrument reticle
        p.stroke_circle(cx, cy, scale * 3.05, rgba(170.0, 195.0, 255.0, 0.055), 1.0);
        p.dashed_circle(
            cx,
            cy,
            scale * 2.3,
            rgba(170.0, 195.0, 255.0, 0.045),
            1.0,
            2.0,
            11.0,
        );
        p.line(
            cx - scale * 3.25,
            cy,
            cx + scale * 3.25,
            cy,
            rgba(170.0, 195.0, 255.0, 0.045),
            1.0,
        );
        p.line(
            cx,
            cy - scale * 3.25,
            cx,
            cy + scale * 3.25,
            rgba(170.0, 195.0, 255.0, 0.045),
            1.0,
        );
        for k in 0..48 {
            let th = k as f64 / 48.0 * TAU + time * 0.01;
            let (s, c_) = th.sin_cos();
            let r0 = scale * 3.05;
            let r1 = r0 + if k % 4 == 0 { 8.0 } else { 4.0 };
            p.line(
                cx + c_ * r0,
                cy + s * r0,
                cx + c_ * r1,
                cy + s * r1,
                rgba(180.0, 200.0, 255.0, if k % 4 == 0 { 0.18 } else { 0.08 }),
                1.0,
            );
        }

        // galaxy A — warm gold, galaxy B — cobalt blue
        let warm = c(0xFFC15E);
        let warm_light = c(0xFFE8BE);
        let cool = c(0x7AA7FF);
        let cool_light = c(0xD6E4FF);

        // core halos behind the stars
        let (c0x, c0y) = (cx + self.core0.0 * scale, cy + self.core0.1 * scale);
        let (c1x, c1y) = (cx + self.core1.0 * scale, cy + self.core1.1 * scale);
        p.glow(c0x, c0y, scale * 0.82, rgba(255.0, 150.0, 70.0, 0.085));
        p.glow(c1x, c1y, scale * 0.82, rgba(90.0, 140.0, 255.0, 0.095));
        p.glow(c0x, c0y, scale * 0.62, ca(0xFFB45E, 0.20));
        p.glow(c0x, c0y, scale * 0.26, ca(0xFFE7BE, 0.42));
        p.glow(c1x, c1y, scale * 0.62, ca(0x6F9BFF, 0.22));
        p.glow(c1x, c1y, scale * 0.26, ca(0xD8E4FF, 0.42));
        // per-star halo + crisp core (single merged shape batch, zero allocations)
        for i in 0..STARS {
            let sx = cx + self.x[i] * scale;
            let sy = cy + self.y[i] * scale;
            if sx < -20.0 || sx > w + 20.0 || sy < -20.0 || sy > h + 20.0 {
                continue;
            }
            let g = i / HALF;
            let glow_col = if g == 0 {
                rgba(255.0, 180.0, 95.0, 0.12)
            } else {
                rgba(115.0, 165.0, 255.0, 0.13)
            };
            let r = self.size[i] as f64 * 1.15;
            p.glow(sx, sy, r * 4.2, glow_col.mul_a(self.bright[i] as f64));
            let core_col = if g == 0 {
                warm.mix(warm_light, (0.55 + 0.35 * self.bright[i] as f64) as f32)
            } else {
                cool.mix(cool_light, (0.5 + 0.35 * self.bright[i] as f64) as f32)
            };
            p.fill_circle(sx, sy, r, core_col);
        }
        // bright nuclei
        p.fill_circle(c0x, c0y, 3.2, c(0xFFF3D9));
        p.fill_circle(c1x, c1y, 3.2, c(0xF1F6FF));

        // barycentre marker
        let comx = cx + 0.5 * (self.core0.0 + self.core1.0) * scale;
        let comy = cy + 0.5 * (self.core0.1 + self.core1.1) * scale;
        p.line(comx - 5.0, comy, comx + 5.0, comy, ca(IVORY, 0.35), 1.0);
        p.line(comx, comy - 5.0, comx, comy + 5.0, ca(IVORY, 0.35), 1.0);

        // core tags + separation chord (chord hides once the cores overlap visually)
        let sep_px = ((c1x - c0x).powi(2) + (c1y - c0y).powi(2)).sqrt();
        if sep_px > 132.0 {
            p.dashed_line(c0x, c0y, c1x, c1y, ca(IVORY, 0.25), 1.0, 3.0, 7.0);
            let midx = 0.5 * (c0x + c1x);
            let midy = 0.5 * (c0y + c1y);
            p.text(
                &format!("{:.2} u", self.scope_v[0]),
                midx,
                midy - 10.0,
                Face::Mono,
                8.4,
                ca(IVORY, 0.55),
                "center",
            );
        }
        let mut ay = c0y + 30.0;
        let mut by = c1y + 30.0;
        if (c0x - c1x).abs() < 104.0 && (ay - by).abs() < 22.0 {
            if ay <= by {
                ay = c0y - 22.0;
                by = c1y + 30.0;
            } else {
                by = c1y - 22.0;
                ay = c0y + 30.0;
            }
        }
        p.fill_rrect(c0x - 44.0, ay, 88.0, 17.0, 5.0, rgba(5.0, 8.0, 14.0, 0.72));
        p.stroke_rrect(c0x - 44.0, ay, 88.0, 17.0, 5.0, ca(ORANGE, 0.25), 0.8);
        p.text_tracked(
            "A · VESPER",
            c0x,
            ay + 12.0,
            Face::Mono,
            7.8,
            ca(ORANGE, 0.9),
            "center",
            1.2,
        );
        p.fill_rrect(c1x - 44.0, by, 88.0, 17.0, 5.0, rgba(5.0, 8.0, 14.0, 0.72));
        p.stroke_rrect(c1x - 44.0, by, 88.0, 17.0, 5.0, ca(BLUE, 0.25), 0.8);
        p.text_tracked(
            "B · BOREAS",
            c1x,
            by + 12.0,
            Face::Mono,
            7.8,
            ca(BLUE, 0.9),
            "center",
            1.2,
        );

        // top-left legend
        if w < 600.0 {
            p.text_tracked(
                "BARNES–HUT  ·  768 STARS",
                30.0,
                98.0,
                Face::Mono,
                7.8,
                ca(IVORY, 0.42),
                "left",
                1.3,
            );
        } else {
            p.text_tracked(
                "BARNES–HUT QUADTREE  ·  θ = 0.65  ·  768 STARS",
                30.0,
                96.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.42),
                "left",
                1.4,
            );
            p.text_tracked(
                "SYMPLECTIC DRIFT–KICK–DRIFT  ·  O(N log N)",
                30.0,
                110.0,
                Face::Mono,
                7.6,
                ca(IVORY, 0.28),
                "left",
                1.3,
            );
        }

        if w >= 600.0 {
            p.text_tracked(
                "GRAVITATIONAL MERGER  ·  768-BODY SELF-CONSISTENT N-BODY",
                w - 34.0,
                h - 36.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Stars", format!("{}", STARS), "self-gravitating"),
            Metric::new("Sim time", fmt(self.sim_t, 2), "τ"),
            Metric::new("Core separation", format!("{:.2}", self.scope_v[0]), "u"),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}
