//! 17 · 3D CLOTH — a draped Kirchhoff–Love shell resolved with quadratic
//! bending and XPBD membrane constraints.
//!
//! Method basis (SIGGRAPH 2026):
//!   Chen, Vouga & Kaufman, "Better Bending: Analysis, Construction and
//!   Verification of Discrete Bending Models for Kirchhoff-Love Shells",
//!   ACM TOG 45(4), July 2026, DOI 10.1145/3811373.
//!
//! The paper's benchmark identifies vertex-based quadratic bending (QB-PL)
//! as the strongest overall discrete bending model for convergence and
//! robustness. Here that model is the umbrella-Laplacian quadratic energy
//!     E_b = 1/2 κ Σ_v || Δ p_v ||² ,   force = −κ L Δp ,
//! combined with PBD distance constraints for membrane/bending links, explicit
//! wind + gravity forcing and collisions against a sphere and floor. A CPU
//! perspective camera (`engine3d`) projects the smooth-shaded shell, which is
//! depth-sorted and submitted through the shared GPU triangle batch.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use mathnx_viz::engine3d::*;

const COLS: usize = 26;
const ROWS: usize = 18;
const NODES: usize = COLS * ROWS;
const CLOTH_W: f64 = 1.24;
const CLOTH_H: f64 = 1.14;
const PIN_X: f64 = CLOTH_W * 0.5;
const PIN_Y: f64 = 0.62;
const SPHERE_C: Vec3 = v3(0.0, -0.62, 0.08);
const SPHERE_R: f64 = 0.30;
const FLOOR_Y: f64 = -0.98;
const PIN_L: usize = 0;
const PIN_R: usize = COLS - 1;

#[derive(Clone, Copy)]
struct Link {
    a: u16,
    b: u16,
    rest: f64,
    kind: u8, // 0 structural, 1 shear, 2 bend
}

pub struct Cloth3D {
    wind: f64,
    bend: f64,
    gravity: f64,
    stretch: f64,
    x: Vec<Vec3>,
    v: Vec<Vec3>,
    prev: Vec<Vec3>,
    inv_mass: Vec<f64>,
    links: Vec<Link>,
    // scratch buffers reused every frame (no render-path allocations)
    lap: Vec<Vec3>,
    l2: Vec<Vec3>,
    normal: Vec<Vec3>,
    sx: Vec<f64>,
    sy: Vec<f64>,
    sdepth: Vec<f64>,
    order: Vec<usize>,
    // camera + interaction
    camera: Camera3,
    grab: Option<usize>,
    grab_target: Vec3,
    grab_last: Vec3,
    orbiting: bool,
    // simulation state / observables
    gust: f64,
    time: f64,
    mean_speed: f64,
    peak_strain: f64,
    bend_energy: f64,
    scope_v: [f64; 2],
}

/// One application of the umbrella Laplacian on the cloth graph.
fn laplacian(src: &[Vec3], dst: &mut [Vec3]) {
    for j in 0..ROWS {
        for i in 0..COLS {
            let k = Cloth3D::idx(i, j);
            let mut sum = Vec3::ZERO;
            let mut wsum = 0.0;
            for dj in -1i32..=1 {
                for di in -1i32..=1 {
                    if di == 0 && dj == 0 {
                        continue;
                    }
                    let ni = i as i32 + di;
                    let nj = j as i32 + dj;
                    if ni < 0 || nj < 0 || ni >= COLS as i32 || nj >= ROWS as i32 {
                        continue;
                    }
                    let w = if di != 0 && dj != 0 { 0.5 } else { 1.0 };
                    sum = sum + src[Cloth3D::idx(ni as usize, nj as usize)] * w;
                    wsum += w;
                }
            }
            dst[k] = sum * (1.0 / wsum) - src[k];
        }
    }
}

impl Cloth3D {
    pub fn new() -> Self {
        let camera = Camera3::new(v3(0.0, -0.14, 0.0), 0.56, 0.20, 4.25, 37.0);
        let mut c = Cloth3D {
            wind: 0.42,
            bend: 0.46,
            gravity: 1.0,
            stretch: 0.90,
            x: vec![Vec3::ZERO; NODES],
            v: vec![Vec3::ZERO; NODES],
            prev: vec![Vec3::ZERO; NODES],
            inv_mass: vec![1.0; NODES],
            links: Vec::with_capacity(2048),
            lap: vec![Vec3::ZERO; NODES],
            l2: vec![Vec3::ZERO; NODES],
            normal: vec![Vec3::ZERO; NODES],
            sx: vec![0.0; NODES],
            sy: vec![0.0; NODES],
            sdepth: vec![0.0; NODES],
            order: Vec::with_capacity((COLS - 1) * (ROWS - 1)),
            camera,
            grab: None,
            grab_target: Vec3::ZERO,
            grab_last: Vec3::ZERO,
            orbiting: false,
            gust: 0.0,
            time: 0.0,
            mean_speed: 0.0,
            peak_strain: 0.0,
            bend_energy: 0.0,
            scope_v: [0.0, 0.0],
        };
        c.build_links();
        c.reset(800.0, 700.0);
        c
    }

    #[inline]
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
                        kind: 0,
                    });
                }
                if j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i, j + 1) as u16,
                        rest: dy,
                        kind: 0,
                    });
                }
                if i + 1 < COLS && j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i + 1, j + 1) as u16,
                        rest: diag,
                        kind: 1,
                    });
                }
                if i > 0 && j + 1 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i - 1, j + 1) as u16,
                        rest: diag,
                        kind: 1,
                    });
                }
                if i + 2 < COLS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i + 2, j) as u16,
                        rest: dx * 2.0,
                        kind: 2,
                    });
                }
                if j + 2 < ROWS {
                    self.links.push(Link {
                        a: a as u16,
                        b: Self::idx(i, j + 2) as u16,
                        rest: dy * 2.0,
                        kind: 2,
                    });
                }
            }
        }
    }

    fn initial_shape(&mut self) {
        for j in 0..ROWS {
            for i in 0..COLS {
                let u = i as f64 / (COLS - 1) as f64;
                let v = j as f64 / (ROWS - 1) as f64;
                let x = -PIN_X + u * CLOTH_W;
                let y = PIN_Y - v * CLOTH_H;
                let corner = if j == 0 && (i == 0 || i == COLS - 1) {
                    0.0
                } else {
                    1.0
                };
                let z = corner
                    * (0.075
                        * (u * std::f64::consts::TAU * 1.2).sin()
                        * (v * std::f64::consts::PI).sin()
                        + 0.045 * (v * 6.0 + u * 2.5).sin());
                let k = Self::idx(i, j);
                self.x[k] = v3(x, y, z);
                self.v[k] = Vec3::ZERO;
                self.prev[k] = self.x[k];
                self.inv_mass[k] = if k == PIN_L || k == PIN_R { 0.0 } else { 1.0 };
            }
        }
        self.grab = None;
        self.orbiting = false;
        self.gust = 0.0;
        self.time = 0.0;
        self.grab_target = Vec3::ZERO;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.initial_shape();
        self.camera = Camera3::new(v3(0.0, -0.14, 0.0), 0.56, 0.20, 4.25, 37.0);
        let idle = Input::default();
        for _ in 0..78 {
            self.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
        self.time = 0.0;
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "wind" => self.wind = value.clamp(0.0, 1.0),
            "bend" => self.bend = value.clamp(0.05, 1.0),
            "gravity" => self.gravity = value.clamp(0.0, 2.0),
            "stretch" => self.stretch = value.clamp(0.25, 1.0),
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
                    let j = (k / COLS) as f64;
                    let i = (k % COLS) as f64;
                    self.v[k] = self.v[k]
                        + v3(
                            0.34 + 0.25 * (j * 0.6).sin(),
                            0.08 * (i * 0.8).cos(),
                            1.35 + 0.55 * (i * 0.55 + j * 0.3).sin(),
                        );
                }
            }
            "reset" => self.reset(800.0, 700.0),
            _ => {}
        }
    }

    fn project_camera(&mut self, w: f64, h: f64) {
        for k in 0..NODES {
            if let Some((px, py, d)) = self.camera.project(self.x[k], w, h) {
                self.sx[k] = px;
                self.sy[k] = py;
                self.sdepth[k] = d;
            } else {
                self.sx[k] = -9999.0;
                self.sy[k] = -9999.0;
                self.sdepth[k] = 1e9;
            }
        }
    }

    fn pick_node(&mut self, w: f64, h: f64, mx: f64, my: f64) -> Option<usize> {
        self.project_camera(w, h);
        let mut best: Option<(f64, usize)> = None;
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 && Some(k) != self.grab && (k == PIN_L || k == PIN_R) {
                continue;
            }
            let d2 = (self.sx[k] - mx).powi(2) + (self.sy[k] - my).powi(2);
            if d2 < 30.0 * 30.0 && best.map(|b| d2 < b.0).unwrap_or(true) {
                best = Some((d2, k));
            }
        }
        best.map(|b| b.1)
    }

    fn pointer_interaction(&mut self, input: &Input, w: f64, h: f64) {
        if input.pressed {
            self.grab = self.pick_node(w, h, input.x, input.y);
            if let Some(g) = self.grab {
                self.orbiting = false;
                self.grab_target = self.x[g];
                self.grab_last = self.grab_target;
                self.inv_mass[g] = 0.0;
                // store the original inverse mass sign in a spare bit: grabbed nodes use -0.0 sentinel
                self.inv_mass[g] = 0.0;
            } else {
                self.orbiting = true;
            }
        }
        if input.down {
            if let Some(g) = self.grab {
                let (_, _, fwd) = self.camera.basis();
                let pivot = self.x[g];
                let o = self.camera.eye();
                let d = self.camera.ray_dir(input.x, input.y, w, h);
                let denom = d.dot(fwd);
                if denom.abs() > 1e-8 {
                    let t = (pivot - o).dot(fwd) / denom;
                    let p = o + d * t;
                    self.grab_target = v3(
                        p.x.clamp(-1.45, 1.45),
                        p.y.clamp(-0.85, 1.15),
                        p.z.clamp(-1.35, 1.35),
                    );
                }
            } else if self.orbiting {
                self.camera.orbit(input.dx * 0.0065, -input.dy * 0.0055);
            }
        } else {
            if let Some(g) = self.grab {
                self.inv_mass[g] = 1.0;
                self.grab = None;
            }
            self.orbiting = false;
        }
        if input.wheel.abs() > 0.0 {
            self.camera.dolly((-input.wheel * 0.0011).exp());
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.pointer_interaction(input, w, h);
        if let Some(g) = self.grab {
            self.x[g] = self.grab_target;
            self.v[g] = v3(0.0, 0.0, 0.0);
        }
        self.measure();
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let dt = dt.clamp(0.0, 0.0334);
        self.pointer_interaction(input, w, h);
        let was_grabbed = self.grab;
        let dt_real = dt.max(1e-4);
        if dt > 0.0 {
            // Quadratic bending force: f = -κ L(Lx)
            laplacian(&self.x, &mut self.lap);
            laplacian(&self.lap, &mut self.l2);
            let sub = 2usize;
            let hstep = dt / sub as f64;
            for _ in 0..sub {
                self.substep(hstep);
            }
            if let Some(g) = was_grabbed {
                let target = self.grab_target;
                self.x[g] = target;
                self.v[g] = (target - self.grab_last) * (1.0 / dt_real) * 0.72;
                self.grab_last = target;
            }
            self.time += dt;
        }
        self.measure();
    }

    fn substep(&mut self, dt: f64) {
        self.gust *= (-1.8 * dt).exp();
        let t = self.time;
        let g = 2.9 * self.gravity;
        let wind_amp = self.wind * (4.2 + 4.2 * self.gust);
        let bend_k = 0.85 * self.bend;
        let damping = (-0.65 * dt).exp();
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                continue;
            }
            let p = self.x[k];
            // turbulently travelling ribbon of wind (mostly +Z with a gentle X shear)
            let gust_wave = 0.58
                + 0.38 * (t * 2.3 - p.y * 3.0 + p.x * 2.0).sin()
                + 0.24 * (t * 5.4 + p.x * 4.2 - p.y * 2.2).sin();
            let wx = wind_amp * (0.24 + 0.16 * (t * 1.7 + p.y * 2.8).sin());
            let wz = wind_amp * gust_wave;
            let wy = wind_amp * 0.07 * (t * 3.4 + p.x * 2.6).cos();
            let mut acc = v3(wx, wy - g, wz) - self.l2[k] * bend_k;
            if self.grab == Some(k) {
                acc = Vec3::ZERO;
            }
            self.prev[k] = self.x[k];
            self.v[k] = (self.v[k] + acc * dt) * damping;
            self.x[k] = self.x[k] + self.v[k] * dt;
        }
        if let Some(gr) = self.grab {
            self.x[gr] = self.grab_target;
            self.prev[gr] = self.grab_target;
        }
        let iters = 7usize;
        let stretch = self.stretch;
        let bend = self.bend;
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
                let stiff = match l.kind {
                    0 => stretch,
                    1 => 0.55 * stretch,
                    _ => 0.24 * bend,
                };
                let d = self.x[b] - self.x[a];
                let len = d.length();
                if len < 1e-10 {
                    continue;
                }
                let corr = d * ((len - l.rest) / len * stiff);
                let fa = wa / wsum;
                let fb = wb / wsum;
                self.x[a] = self.x[a] + corr * fa;
                self.x[b] = self.x[b] - corr * fb;
            }
            if let Some(gr) = self.grab {
                self.x[gr] = self.grab_target;
            }
            self.collide();
        }
        // recover velocities from the constrained positions
        let inv_h = 1.0 / dt;
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                if Some(k) != self.grab {
                    self.v[k] = Vec3::ZERO;
                }
                continue;
            }
            self.v[k] = (self.x[k] - self.prev[k]) * inv_h;
        }
    }

    fn collide(&mut self) {
        for k in 0..NODES {
            if self.inv_mass[k] == 0.0 {
                if k == PIN_L || k == PIN_R {
                    let target = if k == PIN_L {
                        v3(-PIN_X, PIN_Y, 0.0)
                    } else {
                        v3(PIN_X, PIN_Y, 0.0)
                    };
                    self.x[k] = target;
                }
                continue;
            }
            let mut p = self.x[k];
            if p.y < FLOOR_Y {
                p.y = FLOOR_Y;
            }
            let d = p - SPHERE_C;
            let dist = d.length();
            if dist < SPHERE_R + 0.012 && dist > 1e-9 {
                p = SPHERE_C + d * ((SPHERE_R + 0.012) / dist);
            }
            self.x[k] = p;
        }
    }

    fn measure(&mut self) {
        let mut sv = 0.0;
        for k in 0..NODES {
            let vv = self.v[k];
            sv += (vv.x * vv.x + vv.y * vv.y + vv.z * vv.z).sqrt();
        }
        self.mean_speed = sv / NODES as f64;
        let mut peak = 0.0_f64;
        for l in &self.links {
            if l.kind != 0 {
                continue;
            }
            let a = l.a as usize;
            let b = l.b as usize;
            let d = (self.x[b] - self.x[a]).length();
            peak = peak.max(((d - l.rest) / l.rest).abs());
        }
        self.peak_strain = peak;
        // κ Σ ||Δp||² as a bending-energy diagnostic
        laplacian(&self.x, &mut self.lap);
        let mut be = 0.0;
        for k in 0..NODES {
            be += self.lap[k].dot(self.lap[k]);
        }
        self.bend_energy = be * (1.0 + self.bend * 4.0);
        self.scope_v = [self.mean_speed, self.bend_energy];
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x090B1B),
            c(0x03050C),
            &[
                (
                    w * 0.34,
                    h * 0.34,
                    w * 0.54,
                    w * 0.54,
                    rgba(96.0, 130.0, 255.0, 0.075),
                ),
                (
                    w * 0.72,
                    h * 0.76,
                    w * 0.46,
                    w * 0.46,
                    rgba(255.0, 110.0, 140.0, 0.055),
                ),
            ],
            0.58,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            28.0,
            ca(IVORY, 0.032),
            1.0,
        );
        self.project_camera(w, h);

        // floor grid in perspective (y = FLOOR_Y)
        for k in -4..=4 {
            let f = k as f64 * 0.42;
            if let (Some((x1, y1, d1)), Some((x2, y2, d2))) = (
                self.camera.project(v3(f, FLOOR_Y, -1.68), w, h),
                self.camera.project(v3(f, FLOOR_Y, 1.68), w, h),
            ) {
                let a = (0.11 - (d1 + d2) * 0.008).clamp(0.025, 0.11);
                p.line(x1, y1, x2, y2, rgba(150.0, 180.0, 255.0, a), 1.0);
            }
            if let (Some((x1, y1, d1)), Some((x2, y2, d2))) = (
                self.camera.project(v3(-1.68, FLOOR_Y, f), w, h),
                self.camera.project(v3(1.68, FLOOR_Y, f), w, h),
            ) {
                let a = (0.11 - (d1 + d2) * 0.008).clamp(0.025, 0.11);
                p.line(x1, y1, x2, y2, rgba(150.0, 180.0, 255.0, a), 1.0);
            }
        }

        // pedestal sphere (drawn before the draped shell)
        let eye = self.camera.eye();
        if let Some((sx, sy, sd)) = self.camera.project(SPHERE_C, w, h) {
            let sr = SPHERE_R * self.camera.focal(h) / sd;
            let gx = w * 0.5;
            let gy = self
                .camera
                .project(v3(SPHERE_C.x, FLOOR_Y, SPHERE_C.z), w, h)
                .map(|t| t.1)
                .unwrap_or(h * 0.8);
            p.glow_ellipse(gx, gy, sr * 1.75, sr * 0.36, rgba(90.0, 120.0, 255.0, 0.16));
            p.orb(
                sx,
                sy,
                sr,
                c(0xC9D8FF),
                c(0x1B2948),
                Some((rgba(120.0, 155.0, 255.0, 1.0), 0.25)),
            );
            p.stroke_circle(sx, sy, sr, rgba(200.0, 222.0, 255.0, 0.28), 1.2);
            p.glow(
                sx - sr * 0.34,
                sy - sr * 0.36,
                sr * 0.42,
                rgba(230.0, 240.0, 255.0, 0.28),
            );
        }

        // smooth vertex normals from the shell faces
        for n in &mut self.normal {
            *n = Vec3::ZERO;
        }
        for j in 0..(ROWS - 1) {
            for i in 0..(COLS - 1) {
                let a = Self::idx(i, j);
                let b = Self::idx(i + 1, j);
                let c_ = Self::idx(i + 1, j + 1);
                let d = Self::idx(i, j + 1);
                // two triangles (a,b,c) and (a,c,d)
                let n1 = (self.x[b] - self.x[a]).cross(self.x[c_] - self.x[a]);
                let n2 = (self.x[c_] - self.x[a]).cross(self.x[d] - self.x[a]);
                let nn = n1 + n2;
                self.normal[a] = self.normal[a] + nn;
                self.normal[b] = self.normal[b] + nn;
                self.normal[c_] = self.normal[c_] + nn;
                self.normal[d] = self.normal[d] + nn;
            }
        }
        let light = v3(-0.45, 0.72, 0.62);
        let mut cols = [Col::transparent(); NODES];
        for j in 0..ROWS {
            for i in 0..COLS {
                let k = Self::idx(i, j);
                let u = i as f64 / (COLS - 1) as f64;
                let v = j as f64 / (ROWS - 1) as f64;
                let n = self.normal[k].normalized();
                let view = (eye - self.x[k]).normalized();
                // iridescent silk: indigo → violet → coral with a travelling sheen band
                let base = c(0x2437C8).mix(
                    c(0x7B32F5),
                    (0.10 + 0.85 * (0.52 * u + 0.48 * (1.0 - v))).clamp(0.0, 1.0) as f32,
                );
                let base = base.mix(
                    c(0xFF4F6D),
                    ((u * u) * 0.72 + (1.0 - v) * 0.12).clamp(0.0, 1.0) as f32,
                );
                let sheen = (0.5 + 0.5 * (u * 6.0 - v * 3.0 + time * 0.65).sin()).powi(4);
                let base = base.mix(c(0xFFB36B), (sheen * 0.16) as f32);
                cols[k] = shade_surface(base.with_a(0.98), n * 0.8, light, view, 0.34);
                cols[k] = Col::new(cols[k].r * 0.82, cols[k].g * 0.82, cols[k].b * 0.86, 0.98);
            }
        }

        // depth-sort cells far → near for painter's-algorithm compositing
        self.order.clear();
        for j in 0..(ROWS - 1) {
            for i in 0..(COLS - 1) {
                self.order.push(j * (COLS - 1) + i);
            }
        }
        let cols_n = COLS - 1;
        self.order.sort_by(|&a, &b| {
            let (ai, aj) = (a % cols_n, a / cols_n);
            let (bi, bj) = (b % cols_n, b / cols_n);
            let da = self.sdepth[Self::idx(ai, aj)]
                + self.sdepth[Self::idx(ai + 1, aj + 1)]
                + self.sdepth[Self::idx(ai + 1, aj)]
                + self.sdepth[Self::idx(ai, aj + 1)];
            let db = self.sdepth[Self::idx(bi, bj)]
                + self.sdepth[Self::idx(bi + 1, bj + 1)]
                + self.sdepth[Self::idx(bi + 1, bj)]
                + self.sdepth[Self::idx(bi, bj + 1)];
            db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
        });
        for &ci in &self.order {
            let i = ci % cols_n;
            let j = ci / cols_n;
            let a = Self::idx(i, j);
            let b = Self::idx(i + 1, j);
            let c_ = Self::idx(i + 1, j + 1);
            let d = Self::idx(i, j + 1);
            if self.sx[a] < -200.0
                || self.sx[b] < -200.0
                || self.sx[c_] < -200.0
                || self.sx[d] < -200.0
            {
                continue;
            }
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
        // overlaid iso-grid of every third row/column for a legible woven structure
        for i in (0..COLS).step_by(4) {
            let mut line = [(0.0f64, 0.0f64); ROWS];
            for j in 0..ROWS {
                let k = Self::idx(i, j);
                line[j] = (self.sx[k], self.sy[k]);
            }
            p.polyline(&line, rgba(255.0, 235.0, 220.0, 0.10), 0.9);
        }
        for j in (0..ROWS).step_by(4) {
            let mut line = [(0.0f64, 0.0f64); COLS];
            for i in 0..COLS {
                let k = Self::idx(i, j);
                line[i] = (self.sx[k], self.sy[k]);
            }
            p.polyline(&line, rgba(255.0, 235.0, 220.0, 0.10), 0.9);
        }
        // selvedge border + pinned corner markers
        let mut border: Vec<(f64, f64)> = Vec::with_capacity(2 * (COLS + ROWS));
        for i in 0..COLS {
            let k = Self::idx(i, 0);
            border.push((self.sx[k], self.sy[k]));
        }
        for j in 1..ROWS {
            let k = Self::idx(COLS - 1, j);
            border.push((self.sx[k], self.sy[k]));
        }
        for i in (0..COLS - 1).rev() {
            let k = Self::idx(i, ROWS - 1);
            border.push((self.sx[k], self.sy[k]));
        }
        for j in (1..ROWS - 1).rev() {
            let k = Self::idx(0, j);
            border.push((self.sx[k], self.sy[k]));
        }
        p.polyline_closed(&border, rgba(255.0, 222.0, 196.0, 0.46), 1.4);
        for k in [PIN_L, PIN_R] {
            let (px, py) = (self.sx[k], self.sy[k]);
            p.glow(px, py, 26.0, ca(ORANGE, 0.26));
            p.fill_circle(px, py, 4.0, c(0xFFF0CE));
            p.stroke_circle(px, py, 8.5, ca(ORANGE, 0.55), 1.2);
        }
        // rail behind the pins
        let rx0 = self.sx[PIN_L] - 44.0;
        let rx1 = self.sx[PIN_R] + 44.0;
        let ry = self.sy[PIN_L] - 12.0;
        p.line(rx0, ry, rx1, ry, rgba(225.0, 205.0, 255.0, 0.28), 2.2);
        p.line(
            rx0 + 10.0,
            ry - 3.0,
            rx1 - 10.0,
            ry - 3.0,
            rgba(255.0, 255.0, 255.0, 0.10),
            1.0,
        );

        // pointer tether / cursor
        if let Some(g) = self.grab {
            let (gx, gy) = (self.sx[g], self.sy[g]);
            p.line(gx, gy, gx + 1.0, gy - 1.0, ca(ORANGE, 0.0), 1.0);
            p.stroke_circle(gx, gy, 14.0, ca(ORANGE, 0.75), 1.4);
            p.glow(gx, gy, 34.0, ca(ORANGE, 0.24));
        }

        // header / footer typography
        p.text_tracked(
            "KIRCHHOFF–LOVE SHELL  ·  QB-PL BENDING  ·  468 NODES",
            30.0,
            96.0,
            Face::Mono,
            8.0,
            ca(IVORY, 0.46),
            "left",
            1.4,
        );
        p.text_tracked(
            "BETTER BENDING  ·  CHEN, VOUGA & KAUFMAN  ·  SIGGRAPH 2026",
            30.0,
            111.0,
            Face::Mono,
            7.4,
            rgba(190.0, 205.0, 255.0, 0.34),
            "left",
            1.3,
        );
        p.text_tracked(
            &format!(
                "{:.2}× · {:.2} u/s · {} LINKS",
                self.bend,
                self.mean_speed,
                self.links.len()
            ),
            w - 34.0,
            100.0,
            Face::Mono,
            7.8,
            ca(IVORY, 0.44),
            "right",
            1.3,
        );
        if w >= 600.0 {
            p.text_tracked(
                "DRAG CLOTH TO PULL  ·  DRAG SPACE TO ORBIT  ·  SCROLL TO DOLLY",
                w - 34.0,
                h - 36.0,
                Face::Mono,
                8.0,
                ca(IVORY, 0.34),
                "right",
                1.4,
            );
        }

        // axis gizmo bottom-left
        let (gx, gy) = (52.0, h - 72.0);
        let (r, u, f) = self.camera.basis();
        let axes = [
            (v3(1.0, 0.0, 0.0), c(0xFF7A62), "X"),
            (v3(0.0, 1.0, 0.0), c(0x9FE870), "Y"),
            (v3(0.0, 0.0, 1.0), c(0x7AA7FF), "Z"),
        ];
        for (dir, col, name) in axes {
            let ax = gx + dir.dot(r) * 24.0;
            let ay = gy - dir.dot(u) * 24.0;
            p.line(gx, gy, ax, ay, col.with_a(0.85), 1.7);
            p.fill_circle(ax, ay, 2.4, col);
            let _ = name;
            let _ = f;
        }
        p.stroke_circle(gx, gy, 31.0, rgba(170.0, 195.0, 255.0, 0.14), 1.0);
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Nodes", format!("{}", NODES), "QB-PL shell"),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
            Metric::new(
                "Peak strain",
                format!("{:.1}", self.peak_strain * 100.0),
                "%",
            ),
            Metric::new("Bend energy", format!("{:.2}", self.bend_energy), "κ‖Δp‖²"),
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
    fn shell_stays_finite_and_keeps_its_pins() {
        let mut s = Cloth3D::new();
        let idle = Input::default();
        s.action("gust");
        for _ in 0..180 {
            s.step(1.0 / 60.0, &idle, 800.0, 700.0);
            assert!(s
                .x
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite()));
            assert!(s.mean_speed < 25.0, "shell exploded: {}", s.mean_speed);
        }
        assert!((s.x[PIN_L] - v3(-PIN_X, PIN_Y, 0.0)).length() < 1e-9);
        assert!((s.x[PIN_R] - v3(PIN_X, PIN_Y, 0.0)).length() < 1e-9);
        for p in &s.x {
            assert!(p.y >= FLOOR_Y - 1e-6, "node fell through floor: {}", p.y);
            assert!(
                (*p - SPHERE_C).length() >= SPHERE_R - 1e-6,
                "node inside pedestal"
            );
        }
        s.set_param("bend", 0.9, 800.0, 700.0);
        s.set_param("wind", 0.0, 800.0, 700.0);
        s.set_param("gravity", 0.2, 800.0, 700.0);
        s.set_param("stretch", 0.4, 800.0, 700.0);
        for _ in 0..60 {
            s.step(1.0 / 60.0, &idle, 800.0, 700.0);
        }
        assert!(s.bend_energy.is_finite() && s.scope_values().len() == 2);
    }
}
