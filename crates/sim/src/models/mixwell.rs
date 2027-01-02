//! 18 · MIXWELL — sharp marbled-pigment brushes in an incompressible flow.
//!
//! Method basis (SIGGRAPH 2026 Best Paper):
//!   Doug L. James & Ethan James, "Mixwell: Sharp 2D Fluid Brushes with
//!   Reverse-Drift Functions", ACM TOG 45(4), Art. 79, July 2026,
//!   DOI 10.1145/3811312.
//!
//! Mixwell transports crisp 2D shapes through a fluid using reverse-drift
//! brushes whose procedural fields remain sharp under advection. This CPU
//! adaptation keeps the key ingredients inside a real incompressible solver:
//!   · a bounded MacCormack transport with a reverse-drift corrector so
//!     pigment filaments resist numerical diffusion (sharpness slider),
//!   · calligraphic procedural brushes that deposit pigment and momentum as
//!     the paper's brushes do, alternating with drift phases,
//!   · an RGBA8 pigment map shaded by the Mixwell "silk" GPU mode.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;
use std::f64::consts::TAU;

const NX: usize = 192;
const NY: usize = 120;
const N: usize = NX * NY;

#[inline]
fn id(i: usize, j: usize) -> usize {
    j * NX + i
}

/// Five high-chroma pigments cycling through the brush.
fn palette(k: usize) -> [f64; 3] {
    const P: [[f64; 3]; 5] = [
        [0.92, 0.16, 0.34], // carmine
        [0.98, 0.55, 0.12], // cadmium orange
        [0.98, 0.84, 0.26], // saffron
        [0.10, 0.66, 0.88], // cerulean
        [0.52, 0.26, 0.94], // violet
    ];
    P[k % P.len()]
}

pub struct Mixwell {
    flow: f64,
    sharp: f64,
    visc: f64,
    brush: f64,
    // velocity (cell-centred), scratch, pressure
    u: Vec<f64>,
    v: Vec<f64>,
    u1: Vec<f64>,
    v1: Vec<f64>,
    p: Vec<f64>,
    div: Vec<f64>,
    // pigment channels + transport scratch
    pr: Vec<f64>,
    pg: Vec<f64>,
    pb: Vec<f64>,
    tr: Vec<f64>,
    tg: Vec<f64>,
    tb: Vec<f64>,
    fr: Vec<f64>,
    fg: Vec<f64>,
    fb: Vec<f64>,
    rgba: Vec<u8>,
    // brush state
    time: f64,
    seed: f64,
    // diagnostics
    mean_speed: f64,
    coverage: f64,
    peak_vort: f64,
    scope_v: [f64; 2],
}

impl Mixwell {
    pub fn new() -> Self {
        let mut m = Mixwell {
            flow: 0.78,
            sharp: 0.82,
            visc: 0.09,
            brush: 0.46,
            u: vec![0.0; N],
            v: vec![0.0; N],
            u1: vec![0.0; N],
            v1: vec![0.0; N],
            p: vec![0.0; N],
            div: vec![0.0; N],
            pr: vec![0.0; N],
            pg: vec![0.0; N],
            pb: vec![0.0; N],
            tr: vec![0.0; N],
            tg: vec![0.0; N],
            tb: vec![0.0; N],
            fr: vec![0.0; N],
            fg: vec![0.0; N],
            fb: vec![0.0; N],
            rgba: vec![0u8; N * 4],
            time: 0.0,
            seed: 0.0,
            mean_speed: 0.0,
            coverage: 0.0,
            peak_vort: 0.0,
            scope_v: [0.0, 0.0],
        };
        m.reset(800.0, 600.0);
        m
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.time = 0.0;
        self.seed += 1.0;
        self.u.fill(0.0);
        self.v.fill(0.0);
        self.p.fill(0.0);
        // Start from a deep inky paper so the first brush ribbons read clearly.
        self.pr.fill(0.022);
        self.pg.fill(0.030);
        self.pb.fill(0.070);
        let idle = Input::default();
        // A short prologue paints the opening marbling so the canvas is alive
        // the instant the model opens, then the loop continues from there.
        // 46 half-rate steps at 2× dt paint a full opening composition while
        // keeping reset latency short (~0.25 s).
        for _ in 0..46 {
            self.advance(0.0334, &idle, 800.0, 600.0, true);
        }
        self.time = 0.0;
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "flow" => self.flow = value.clamp(0.0, 1.5),
            "sharp" => self.sharp = value.clamp(0.0, 1.0),
            "visc" => self.visc = value.clamp(0.0, 0.5),
            "brush" => self.brush = value.clamp(0.15, 1.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "comb" => {
                // A raked shear field: the classic marbling "comb" pass.
                let t = self.time;
                for j in 0..NY {
                    let y = (j as f64 + 0.5) / NY as f64;
                    for i in 0..NX {
                        let x = (i as f64 + 0.5) / NX as f64;
                        let k = id(i, j);
                        let wave = (x * 26.0 + 1.6 * (y * 7.0 + t)).sin()
                            * (-((y - 0.5) * 3.2).powi(2)).exp();
                        self.u[k] += 2.5 * wave;
                        self.v[k] += 1.4
                            * (x * TAU * 1.5 + t * 0.4).sin()
                            * (-((x - 0.5) * 2.6).powi(2)).exp();
                    }
                }
                self.u1.copy_from_slice(&self.u);
                self.v1.copy_from_slice(&self.v);
                self.project();
            }
            "new_canvas" | "reset" => self.reset(800.0, 600.0),
            _ => {}
        }
    }

    fn project(&mut self) {
        let h = 1.0 / NX as f64;
        let dt = 1.0 / 60.0;
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let ul = if i > 0 { self.u[k - 1] } else { -self.u[k] };
                let ur = if i + 1 < NX {
                    self.u[k + 1]
                } else {
                    -self.u[k]
                };
                let vd = if j > 0 { self.v[k - NX] } else { -self.v[k] };
                let vu = if j + 1 < NY {
                    self.v[k + NX]
                } else {
                    -self.v[k]
                };
                self.div[k] = (ur - ul + vu - vd) * (0.5 / h);
                self.p[k] = 0.0;
            }
        }
        // Red–black Gauss–Seidel pressure solve; walls are pure Neumann.
        let rhs = 1.0 / dt;
        let h2 = h * h;
        for _ in 0..14 {
            for color in 0..2usize {
                for j in 0..NY {
                    for i in 0..NX {
                        if ((i + j) & 1) != color {
                            continue;
                        }
                        let k = id(i, j);
                        let mut sum = 0.0;
                        let mut cnt = 0.0;
                        if i > 0 {
                            sum += self.p[k - 1];
                            cnt += 1.0;
                        }
                        if i + 1 < NX {
                            sum += self.p[k + 1];
                            cnt += 1.0;
                        }
                        if j > 0 {
                            sum += self.p[k - NX];
                            cnt += 1.0;
                        }
                        if j + 1 < NY {
                            sum += self.p[k + NX];
                            cnt += 1.0;
                        }
                        if cnt > 0.0 {
                            self.p[k] = (sum - rhs * self.div[k] * h2) / cnt;
                        }
                    }
                }
            }
        }
        let ps = dt / (2.0 * h);
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let pl = if i > 0 { self.p[k - 1] } else { self.p[k] };
                let pr = if i + 1 < NX { self.p[k + 1] } else { self.p[k] };
                let pd = if j > 0 { self.p[k - NX] } else { self.p[k] };
                let pu = if j + 1 < NY {
                    self.p[k + NX]
                } else {
                    self.p[k]
                };
                self.u[k] -= ps * (pr - pl);
                self.v[k] -= ps * (pu - pd);
            }
        }
        // Free-slip solid walls.
        for j in 0..NY {
            self.u[id(0, j)] = 0.0;
            self.u[id(NX - 1, j)] = 0.0;
        }
        for i in 0..NX {
            self.v[id(i, 0)] = 0.0;
            self.v[id(i, NY - 1)] = 0.0;
        }
    }

    fn pointer_brush(&mut self, input: &Input, w: f64, h: f64, dt: f64) {
        if let Some((mx, my)) = Self::to_sim(input.x, input.y, w, h) {
            let inside = mx > 0.0 && mx < 1.0 && my > 0.0 && my < 1.0;
            if inside && input.down {
                let r = 0.026 + 0.070 * self.brush;
                let dvx = input.dx / w;
                let dvy = -input.dy / h;
                let rot = if dvx * dvx + dvy * dvy > 1e-8 {
                    (dvy * 1.6).atan2(dvx)
                } else {
                    self.time * 0.8
                };
                let ci = (self.time * 0.75).floor() as usize;
                let col = palette(ci);
                let col_b = palette(ci + 2);
                let vx = (dvx * 3.4).clamp(-4.5, 4.5);
                let vy = (dvy * 3.4).clamp(-4.5, 4.5);
                self.inject(
                    mx,
                    my,
                    r * 2.5,
                    r * 0.72,
                    rot,
                    col,
                    col_b,
                    3.0,
                    self.time * 3.0,
                    vx,
                    vy,
                    dt,
                    1.0,
                );
            }
        }
    }

    fn advance(&mut self, dt: f64, input: &Input, w: f64, h: f64, autopaint: bool) {
        let dt = dt.clamp(0.0, 0.0334).max(1e-4);
        self.time += dt;
        // `seed` shifts brush trajectories and palette start, never the
        // painting duty cycle, so every reset begins with an active brush.
        let t = self.time;
        let ph = self.seed * 1.618;
        // ── 1 · Flow forcing: a slowly mutating swirl field keeps the bath alive
        let flow = self.flow;
        if flow > 0.001 {
            for j in 0..NY {
                let y = (j as f64 + 0.5) / NY as f64;
                for i in 0..NX {
                    let x = (i as f64 + 0.5) / NX as f64;
                    let k = id(i, j);
                    let a = (y * 5.2 + t * 0.55 + 1.4 * (x * 2.6 - t * 0.23).sin()).sin();
                    let b = (x * 6.4 - t * 0.41 + 1.3 * (y * 3.7 + t * 0.31).cos()).cos();
                    let env = ((x - 0.5).powi(2) * 2.4 + (y - 0.5).powi(2) * 3.4).min(1.0);
                    let strength = 1.35 * flow * (0.25 + 0.75 * env);
                    self.u[k] += (a * 0.85 + b * 0.35) * strength * dt * 0.62;
                    self.v[k] += (-b * 0.80 + a * 0.30) * strength * dt * 0.62;
                }
            }
        }
        // ── 2 · Calligraphic brushes (paper's procedural sharp brush idea) ──
        if autopaint {
            // The brush alternates drift and painting windows; pigmented
            // ribbons are dragged, stretched and folded during the drift.
            let duty = 0.5 + 0.5 * (t * 0.62).sin();
            let active = duty > 0.34;
            if active {
                let bx =
                    0.5 + 0.30 * (t * 0.37 + ph).sin() + 0.07 * (t * 0.93 + 0.4 + ph * 0.6).sin();
                let by = 0.5
                    + 0.28 * (t * 0.52 + 0.8 + ph * 1.3).sin()
                    + 0.05 * (t * 1.31 + ph * 0.4).cos();
                let bvx = 0.30 * 0.37 * (t * 0.37 + ph).cos()
                    + 0.07 * 0.93 * (t * 0.93 + 0.4 + ph * 0.6).cos();
                let bvy = 0.28 * 0.52 * (t * 0.52 + 0.8 + ph * 1.3).cos()
                    - 0.05 * 1.31 * (t * 1.31 + ph * 0.4).sin();
                // brush orientation follows the stroke tangent; stripes run along it
                let rot = bvy.atan2(bvx * 1.6);
                let ci = (t * 0.23).floor() as usize + (self.seed as usize);
                let mx = (t * 0.23).fract();
                let c1 = palette(ci);
                let c2 = palette(ci + 1);
                let ca = [
                    c1[0] * (1.0 - mx) + c2[0] * mx,
                    c1[1] * (1.0 - mx) + c2[1] * mx,
                    c1[2] * (1.0 - mx) + c2[2] * mx,
                ];
                let cb = palette(ci + 3);
                let r = 0.022 + 0.052 * self.brush;
                self.inject(
                    bx,
                    by,
                    r * 2.7,
                    r * 0.74,
                    rot,
                    ca,
                    cb,
                    3.0,
                    t * 4.0,
                    bvx * 2.0,
                    bvy * 2.0,
                    dt,
                    0.97,
                );
                // thin secondary calligraphy pen lays a cream highlight beside it
                let ca2 = palette(ci + 2);
                self.inject(
                    bx - bvy * 0.075,
                    by + bvx * 0.075,
                    r * 1.7,
                    r * 0.28,
                    rot,
                    ca2,
                    [0.98, 0.92, 0.82],
                    2.0,
                    -t * 3.0,
                    bvx * 1.5,
                    bvy * 1.5,
                    dt,
                    0.78,
                );
            }
            if (t * 0.31).sin() > 0.968 {
                // Occasional broad rake pours a striped ribbon from the top edge.
                let px = 0.20 + 0.60 * (0.5 + 0.5 * (t * 0.73 + ph).sin());
                let ci = (t * 0.41).floor() as usize + (self.seed as usize);
                self.inject(
                    px,
                    0.93,
                    0.19,
                    0.045 + 0.03 * self.brush,
                    0.35 * (t * 0.3).sin(),
                    palette(ci + 2),
                    palette(ci + 4),
                    5.0,
                    t * 2.0,
                    0.25 * (t * 0.9).sin(),
                    -0.65,
                    dt,
                    0.9,
                );
            }
        }
        // ── 3 · Pointer brush ────────────────────────────────────────────
        self.pointer_brush(input, w, h, dt);
        let damp = (-(0.36 + self.visc * 3.0) * dt).exp();
        for k in 0..N {
            self.u[k] = (self.u[k] * damp).clamp(-4.5, 4.5);
            self.v[k] = (self.v[k] * damp).clamp(-4.5, 4.5);
        }
        // ── 4 · Velocity self-advection (semi-Lagrangian), then one
        // incompressibility projection. Advecting the damped forced field first
        // and projecting once afterwards saves a full pressure solve per frame.
        let vx_dt = dt * NX as f64;
        let vy_dt = dt * NY as f64;
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let x = i as f64 - 0.5 * self.u[k] * vx_dt;
                let y = j as f64 - 0.5 * self.v[k] * vy_dt;
                self.u1[k] = bilerp(&self.u, x, y, 0.0);
                self.v1[k] = bilerp(&self.v, x, y, 0.0);
            }
        }
        std::mem::swap(&mut self.u, &mut self.u1);
        std::mem::swap(&mut self.v, &mut self.v1);
        self.project();
        // ── 5 · Pigment transport: bounded MacCormack + reverse-drift correction
        // First pass: pull pigment to x − Δt v(x).
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let x = i as f64 - self.u[k] * vx_dt;
                let y = j as f64 - self.v[k] * vy_dt;
                self.tr[k] = bilerp(&self.pr, x, y, 0.025);
                self.tg[k] = bilerp(&self.pg, x, y, 0.028);
                self.tb[k] = bilerp(&self.pb, x, y, 0.065);
            }
        }
        // Reverse-drift pass: estimate the diffused value by marching back
        // along +Δt v, then add the correction and clamp it to a monotone
        // neighbourhood (the limiter is what keeps filaments crisp).
        let sharp = self.sharp;
        // Reuse scratch buffers so the hot transport pass never allocates.
        self.fr.copy_from_slice(&self.tr);
        self.fg.copy_from_slice(&self.tg);
        self.fb.copy_from_slice(&self.tb);
        let (tr_r, tr_g, tr_b) = (&self.fr, &self.fg, &self.fb);
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let x = i as f64 + self.u[k] * vx_dt;
                let y = j as f64 + self.v[k] * vy_dt;
                let br = bilerp(&tr_r, x, y, 0.025);
                let bg = bilerp(&tr_g, x, y, 0.028);
                let bb = bilerp(&tr_b, x, y, 0.065);
                let mut nr = tr_r[k] + sharp * 0.56 * (self.pr[k] - br);
                let mut ng = tr_g[k] + sharp * 0.56 * (self.pg[k] - bg);
                let mut nb = tr_b[k] + sharp * 0.56 * (self.pb[k] - bb);
                // min/max limiter over the 3×3 forward-advected neighbourhood
                let (mut rlo, mut rhi) = (f64::INFINITY, f64::NEG_INFINITY);
                let (mut glo, mut ghi) = (f64::INFINITY, f64::NEG_INFINITY);
                let (mut blo, mut bhi) = (f64::INFINITY, f64::NEG_INFINITY);
                for dj in -1i32..=1 {
                    let jj = (j as i32 + dj).clamp(0, NY as i32 - 1) as usize;
                    for di in -1i32..=1 {
                        let ii = (i as i32 + di).clamp(0, NX as i32 - 1) as usize;
                        let q = id(ii, jj);
                        rlo = rlo.min(tr_r[q]);
                        rhi = rhi.max(tr_r[q]);
                        glo = glo.min(tr_g[q]);
                        ghi = ghi.max(tr_g[q]);
                        blo = blo.min(tr_b[q]);
                        bhi = bhi.max(tr_b[q]);
                    }
                }
                nr = nr.clamp(rlo, rhi);
                ng = ng.clamp(glo, ghi);
                nb = nb.clamp(blo, bhi);
                // Tiny bit of pigment diffusion so colours blend into each other.
                let bl = 0.018 + 0.05 * (1.0 - sharp);
                let kr = 0.25
                    * ((tr_r[(k + NX - 1) % N]
                        + tr_r[(k + 1) % N]
                        + tr_r[(k + NX) % N]
                        + tr_r[(k + N - NX) % N])
                        - 4.0 * tr_r[k]);
                let kg = 0.25
                    * ((tr_g[(k + NX - 1) % N]
                        + tr_g[(k + 1) % N]
                        + tr_g[(k + NX) % N]
                        + tr_g[(k + N - NX) % N])
                        - 4.0 * tr_g[k]);
                let kb = 0.25
                    * ((tr_b[(k + NX - 1) % N]
                        + tr_b[(k + 1) % N]
                        + tr_b[(k + NX) % N]
                        + tr_b[(k + N - NX) % N])
                        - 4.0 * tr_b[k]);
                self.pr[k] = (nr + bl * kr).clamp(0.0, 1.2);
                self.pg[k] = (ng + bl * kg).clamp(0.0, 1.2);
                self.pb[k] = (nb + bl * kb).clamp(0.0, 1.2);
            }
        }
        self.measure();
    }

    /// Deposit a striped, hard-edged pigment stroke plus momentum. This is
    /// our CPU counterpart of a Mixwell brush: an elongated ribbon footprint
    /// with alternating pigment bands and a sharp coverage edge.
    #[allow(clippy::too_many_arguments)]
    fn inject(
        &mut self,
        cx: f64,
        cy: f64,
        ra: f64,
        rb: f64,
        rot: f64,
        col_a: [f64; 3],
        col_b: [f64; 3],
        bands: f64,
        phase: f64,
        vx: f64,
        vy: f64,
        dt: f64,
        strength: f64,
    ) {
        let (sr, cr) = rot.sin_cos();
        let reach_x = ra * NX as f64 * 1.08;
        let reach_y = ra * NY as f64 * 1.08;
        let cxp = cx * NX as f64;
        let cyp = cy * NY as f64;
        let i0 = ((cxp - reach_x).floor()).max(0.0) as i32;
        let i1 = ((cxp + reach_x).ceil()).min(NX as f64) as i32;
        let j0 = ((cyp - reach_y).floor()).max(0.0) as i32;
        let j1 = ((cyp + reach_y).ceil()).min(NY as f64) as i32;
        for j in j0..j1 {
            let y = (j as f64 + 0.5) / NY as f64;
            let dy = y - cy;
            for i in i0..i1 {
                let x = (i as f64 + 0.5) / NX as f64;
                let dx = x - cx;
                // rotate the offset into the stroke frame (along, across)
                let along = dx * cr + dy * sr;
                let across = -dx * sr + dy * cr;
                let d2 = (along * along) / (ra * ra) + (across * across) / (rb * rb);
                if d2 > 1.45 {
                    continue;
                }
                let k = id(i as usize, j as usize);
                // momentum: broad soft Gaussian footprint
                let fall = (-d2 * 1.15).exp();
                self.u[k] += (vx * fall - dy * 2.2 * fall * (self.flow + 0.4)) * (dt * 2.6);
                self.v[k] += (vy * fall + dx * 2.2 * fall * (self.flow + 0.4)) * (dt * 2.6);
                // pigment: sharp-edged ribbon with alternating colour bands
                let d = d2.sqrt();
                let edge = smooth(1.16, 0.86, d);
                if edge <= 0.001 {
                    continue;
                }
                let band = ((across / rb) * bands * std::f64::consts::PI + phase).sin();
                let mix_t = smooth(-0.22, 0.22, band);
                let cr_ = col_a[0] * (1.0 - mix_t) + col_b[0] * mix_t;
                let cg_ = col_a[1] * (1.0 - mix_t) + col_b[1] * mix_t;
                let cb_ = col_a[2] * (1.0 - mix_t) + col_b[2] * mix_t;
                let alpha = (edge * strength * (0.84 + 0.16 * (d * 9.0 + phase).sin().abs()))
                    .clamp(0.0, 0.97);
                self.pr[k] += (cr_ - self.pr[k]) * alpha;
                self.pg[k] += (cg_ - self.pg[k]) * alpha;
                self.pb[k] += (cb_ - self.pb[k]) * alpha;
            }
        }
    }

    fn measure(&mut self) {
        let mut speed = 0.0;
        let mut covered = 0.0;
        let mut vort = 0.0_f64;
        for j in 0..NY {
            for i in 0..NX {
                let k = id(i, j);
                let s2 = self.u[k] * self.u[k] + self.v[k] * self.v[k];
                speed += s2.sqrt();
                let dr = (self.pr[k] - 0.022).abs();
                let dg = (self.pg[k] - 0.030).abs();
                let db = (self.pb[k] - 0.070).abs();
                if dr + dg + db > 0.22 {
                    covered += 1.0;
                }
                if i > 0 && i + 1 < NX && j > 0 && j + 1 < NY {
                    let du_dy = self.u[k + NX] - self.u[k - NX];
                    let dv_dx = self.v[k + 1] - self.v[k - 1];
                    vort = vort.max((dv_dx - du_dy).abs());
                }
            }
        }
        self.mean_speed = speed / N as f64;
        self.coverage = covered / N as f64;
        self.peak_vort = vort;
        self.scope_v = [self.mean_speed, self.coverage * 4.0];
    }

    fn pack_rgba(&mut self) {
        for k in 0..N {
            let p = k * 4;
            self.rgba[p] = (self.pr[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            self.rgba[p + 1] = (self.pg[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            self.rgba[p + 2] = (self.pb[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            self.rgba[p + 3] = 255;
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.pointer_brush(input, w, h, 1.0 / 60.0);
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        if dt > 1e-5 {
            self.advance(dt, input, w, h, true);
        }
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let aspect = NX as f64 / NY as f64;
        let margin_x = if w < 620.0 { 34.0 } else { 64.0 };
        let tw = (w - margin_x * 2.0).min((h * 0.72) * aspect).max(250.0);
        let th = tw / aspect;
        let tx = (w - tw) * 0.5;
        let ty = (h - th) * 0.5 + 12.0;
        (tx, ty, tw, th)
    }

    fn to_sim(mx: f64, my: f64, w: f64, h: f64) -> Option<(f64, f64)> {
        if !mx.is_finite() || !my.is_finite() {
            return None;
        }
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        Some(((mx - tx) / tw, 1.0 - (my - ty) / th))
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x0A0714),
            c(0x04030A),
            &[
                (
                    w * 0.32,
                    h * 0.36,
                    w * 0.56,
                    w * 0.56,
                    rgba(255.0, 70.0, 130.0, 0.075),
                ),
                (
                    w * 0.72,
                    h * 0.72,
                    w * 0.52,
                    w * 0.52,
                    rgba(60.0, 190.0, 255.0, 0.07),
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
            ca(IVORY, 0.03),
            1.0,
        );
        let (tx, ty, tw, th) = Self::tank_rect(w, h);

        // outer mat + drop shadow
        p.fill_rrect(
            tx - 18.0,
            ty - 12.0,
            tw + 36.0,
            th + 48.0,
            26.0,
            c(0x06040D),
        );
        p.fill_rrect_grad(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            20.0,
            c(0x1A1326),
            c(0x0B0814),
        );

        // RGBA pigment field → Mixwell silk shader
        self.pack_rgba();
        p.field_rgba(
            tx,
            ty,
            tw,
            th,
            14.0,
            FIELD_MIXWELL,
            [0.0; 4],
            &self.rgba,
            NX as u32,
            NY as u32,
        );

        // cloth/paper frame
        p.stroke_rrect(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            20.0,
            rgba(255.0, 235.0, 225.0, 0.13),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 14.0, rgba(255.0, 240.0, 230.0, 0.26), 1.2);
        for (cx, cy, dx, dy) in [
            (tx - 10.0, ty - 10.0, 1.0, 1.0),
            (tx + tw + 10.0, ty - 10.0, -1.0, 1.0),
            (tx - 10.0, ty + th + 10.0, 1.0, -1.0),
            (tx + tw + 10.0, ty + th + 10.0, -1.0, -1.0),
        ] {
            p.line(
                cx + dx * 24.0,
                cy,
                cx,
                cy,
                rgba(255.0, 196.0, 150.0, 0.48),
                2.0,
            );
            p.line(
                cx,
                cy,
                cx,
                cy + dy * 24.0,
                rgba(255.0, 196.0, 150.0, 0.48),
                2.0,
            );
        }

        // live brush & pointer rings
        if let Some((mx, my)) = Self::to_sim(input.x, input.y, w, h) {
            if input.inside && mx > 0.0 && mx < 1.0 && my > 0.0 && my < 1.0 {
                let r = (0.028 + 0.085 * self.brush) * tw * 1.15;
                let pulse = 0.5 + 0.5 * (self.time * 5.0).sin();
                p.glow(input.x, input.y, r * 2.0, rgba(255.0, 240.0, 220.0, 0.08));
                p.stroke_circle(
                    input.x,
                    input.y,
                    r,
                    rgba(255.0, 244.0, 230.0, 0.42 + 0.25 * pulse),
                    1.3,
                );
            }
        }
        // floating label strip above the mat
        let narrow = w < 580.0;
        p.text_tracked(
            if narrow {
                "MIXWELL · SHARP FLUID BRUSHES"
            } else {
                "MIXWELL  ·  SHARP 2D FLUID BRUSHES  ·  REVERSE-DRIFT TRANSPORT"
            },
            tx - 10.0,
            ty - 34.0,
            Face::Mono,
            if narrow { 7.4 } else { 8.2 },
            rgba(255.0, 226.0, 214.0, 0.56),
            "left",
            if narrow { 1.2 } else { 1.6 },
        );
        p.text(
            &format!("{:.0}% INK", self.coverage * 100.0),
            tx + tw + 10.0,
            ty - 34.0,
            Face::MonoMed,
            if narrow { 8.0 } else { 9.0 },
            rgba(255.0, 212.0, 160.0, 0.85),
            "right",
        );

        // pigment chips + readouts under the mat
        let by = ty + th + 32.0;
        for k in 0..5 {
            let col = palette(k);
            let x = tx + 4.0 + k as f64 * 22.0;
            p.fill_rrect(
                x,
                by - 12.0,
                14.0,
                14.0,
                5.0,
                Col::new(col[0] as f32, col[1] as f32, col[2] as f32, 0.95),
            );
            p.stroke_rrect(
                x,
                by - 12.0,
                14.0,
                14.0,
                5.0,
                rgba(255.0, 255.0, 255.0, 0.18),
                1.0,
            );
        }
        if !narrow {
            p.text_tracked(
                "DRAG TO PAINT PIGMENT & MOMENTUM   ·   COMB ACTION RAKES THE BATH",
                tx + 122.0,
                by,
                Face::Mono,
                7.4,
                ca(IVORY, 0.40),
                "left",
                1.3,
            );
        }
        p.text_tracked(
            "JAMES & JAMES  ·  SIGGRAPH 2026 BEST PAPER  ·  TOG 45(4) ART. 79",
            tx,
            h - 34.0,
            Face::Mono,
            if narrow { 6.8 } else { 7.6 },
            rgba(255.0, 200.0, 190.0, 0.34),
            "left",
            1.2,
        );
        p.text(
            &format!("|v| {:.2}  ·  Ω {:.1}", self.mean_speed, self.peak_vort),
            tx + tw,
            h - 34.0,
            Face::Mono,
            8.0,
            rgba(230.0, 220.0, 255.0, 0.46),
            "right",
        );
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Grid", format!("{}×{}", NX, NY), "RGBA8"),
            Metric::new(
                "Mean speed",
                format!("{:.2}", self.mean_speed),
                "cells/frame",
            ),
            Metric::new("Ink coverage", format!("{:.0}", self.coverage * 100.0), "%"),
            Metric::new("Peak vorticity", format!("{:.1}", self.peak_vort), "1/Δt"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v[0], self.scope_v[1]]
    }
}

#[inline]
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bilerp(data: &[f64], x: f64, y: f64, _fill: f64) -> f64 {
    sample(data, x, y)
}

/// Bilinear sample with clamped edges.
fn sample(data: &[f64], x: f64, y: f64) -> f64 {
    let x = x.clamp(0.0, (NX - 1) as f64);
    let y = y.clamp(0.0, (NY - 1) as f64);
    let i0 = x.floor() as usize;
    let j0 = y.floor() as usize;
    let i1 = (i0 + 1).min(NX - 1);
    let j1 = (j0 + 1).min(NY - 1);
    let fx = x - i0 as f64;
    let fy = y - j0 as f64;
    let a = data[j0 * NX + i0] * (1.0 - fx) + data[j0 * NX + i1] * fx;
    let b = data[j1 * NX + i0] * (1.0 - fx) + data[j1 * NX + i1] * fx;
    a * (1.0 - fy) + b * fy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixwell_stays_bounded_and_paints() {
        let mut m = Mixwell::new();
        let idle = Input::default();
        m.action("comb");
        for _ in 0..90 {
            m.step(1.0 / 60.0, &idle, 800.0, 600.0);
            assert!(m.u.iter().all(|v| v.is_finite()) && m.v.iter().all(|v| v.is_finite()));
            assert!(m
                .pr
                .iter()
                .all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.21));
        }
        m.pack_rgba();
        assert_eq!(m.rgba.len(), N * 4);
        assert!(m.coverage > 0.08, "brush painted nothing: {}", m.coverage);
        assert!(m.mean_speed < 12.0);
        m.set_param("flow", 0.0, 800.0, 600.0);
        m.set_param("sharp", 0.1, 800.0, 600.0);
        m.set_param("visc", 0.4, 800.0, 600.0);
        m.set_param("brush", 0.9, 800.0, 600.0);
        for _ in 0..30 {
            m.step(1.0 / 60.0, &idle, 800.0, 600.0);
        }
        assert!(m.scope_values().len() == 2);
    }
}
