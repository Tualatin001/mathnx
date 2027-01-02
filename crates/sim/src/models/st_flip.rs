//! 18 · ST-FLIP — spatiotemporally sampled free-surface liquid.
//!
//! Method basis (SIGGRAPH 2026 Honorable Mention):
//!   Braun, Winchenbach, Bender & Thuerey, "Spatiotemporal FLIP for Fast
//!   Free-Surface and Two-Phase Simulation With Very Large Time Steps",
//!   ACM TOG 45(4), July 2026, DOI 10.1145/3811289.
//!
//! ST-FLIP treats particles as Monte-Carlo samples in 4D space–time: every
//! particle carries a random time-offset attribute τ, its deposition point is
//! jittered along its motion inside the time slab, and the separable 4D kernel
//! collapses to slab-integrated MAC grid fields for the pressure projection.
//! That suppresses the temporal aliasing that normally limits FLIP at large
//! CFL numbers. This 2D adaptation keeps the complete plug-in pipeline:
//! APIC particle→face transfer, free-surface pressure solve, FLIP/PIC blend,
//! affine velocity-gradient reload, and a configurable spatiotemporal jitter.
use crate::models::Metric;
use crate::Input;
use mathnx_gfx::*;

const NX: usize = 64;
const NY: usize = 40;
const H: f64 = 1.0 / NX as f64;
const W_DOM: f64 = 1.0;
const H_DOM: f64 = NY as f64 * H;
const PCOLS: usize = 32;
const PROWS: usize = 48;
const NP: usize = PCOLS * PROWS;
const RHO: f64 = 1.0;

pub struct StFlip {
    step_scale: f64,
    gravity: f64,
    flip: f64,
    jitter: f64,
    // particle SoA: position, velocity, APIC affine C, temporal sample offset τ
    px: Vec<f64>,
    py: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    c00: Vec<f64>,
    c01: Vec<f64>,
    c10: Vec<f64>,
    c11: Vec<f64>,
    tau: Vec<f64>,
    pm: f64,
    // MAC grids
    u: Vec<f64>,
    v: Vec<f64>,
    u_prev: Vec<f64>,
    v_prev: Vec<f64>,
    u_acc: Vec<f64>,
    u_w: Vec<f64>,
    v_acc: Vec<f64>,
    v_w: Vec<f64>,
    cm: Vec<f64>,
    fluid: Vec<u8>,
    pressure: Vec<f64>,
    rng: Rng,
    sim_t: f64,
    mean_speed: f64,
    max_cfl: f64,
    pressure_iters: usize,
    scope_v: [f64; 2],
}

impl StFlip {
    pub fn new() -> Self {
        let block_area = 0.29 * 0.50;
        let mut f = StFlip {
            step_scale: 1.8,
            gravity: 1.0,
            flip: 0.92,
            jitter: 1.0,
            px: vec![0.0; NP],
            py: vec![0.0; NP],
            vx: vec![0.0; NP],
            vy: vec![0.0; NP],
            c00: vec![0.0; NP],
            c01: vec![0.0; NP],
            c10: vec![0.0; NP],
            c11: vec![0.0; NP],
            tau: vec![0.0; NP],
            pm: block_area / NP as f64,
            u: vec![0.0; (NX + 1) * NY],
            v: vec![0.0; NX * (NY + 1)],
            u_prev: vec![0.0; (NX + 1) * NY],
            v_prev: vec![0.0; NX * (NY + 1)],
            u_acc: vec![0.0; (NX + 1) * NY],
            u_w: vec![0.0; (NX + 1) * NY],
            v_acc: vec![0.0; NX * (NY + 1)],
            v_w: vec![0.0; NX * (NY + 1)],
            cm: vec![0.0; NX * NY],
            fluid: vec![0u8; NX * NY],
            pressure: vec![0.0; NX * NY],
            rng: Rng::new(0x57F11F00),
            sim_t: 0.0,
            mean_speed: 0.0,
            max_cfl: 0.0,
            pressure_iters: 52,
            scope_v: [0.0, 0.0],
        };
        f.refill(0.0);
        f
    }

    #[inline]
    fn uid(i: usize, j: usize) -> usize {
        j * (NX + 1) + i
    }
    #[inline]
    fn vid(i: usize, j: usize) -> usize {
        j * NX + i
    }
    #[inline]
    fn cid(i: usize, j: usize) -> usize {
        j * NX + i
    }

    fn refill(&mut self, warm: f64) {
        self.rng = Rng::new(0x57F11F00);
        let x0 = 0.045;
        let y0 = 0.032;
        let bw = 0.29;
        let bh = 0.50;
        let mut k = 0;
        for j in 0..PROWS {
            for i in 0..PCOLS {
                let u = (i as f64 + 0.5) / PCOLS as f64;
                let v = (j as f64 + 0.5) / PROWS as f64;
                self.px[k] = x0 + bw * u + (self.rng.f() - 0.5) * 0.004;
                self.py[k] = y0 + bh * v + (self.rng.f() - 0.5) * 0.004;
                self.vx[k] = 0.0;
                self.vy[k] = 0.0;
                self.c00[k] = 0.0;
                self.c01[k] = 0.0;
                self.c10[k] = 0.0;
                self.c11[k] = 0.0;
                self.tau[k] = self.rng.f();
                k += 1;
            }
        }
        self.sim_t = 0.0;
        self.u.fill(0.0);
        self.v.fill(0.0);
        self.pressure.fill(0.0);
        self.measure();
        let idle = Input::default();
        let steps = warm.round() as usize;
        for _ in 0..steps {
            self.simulate(1.0 / 60.0, &idle, 800.0, 700.0);
        }
        self.sim_t = 0.0;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.refill(26.0);
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "step" => self.step_scale = value.clamp(0.35, 2.5),
            "gravity" => self.gravity = value.clamp(0.2, 2.2),
            "flip" => self.flip = value.clamp(0.0, 0.98),
            "jitter" => self.jitter = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "slosh" => {
                for k in 0..NP {
                    let w = (self.py[k] - 0.1).max(0.0);
                    self.vx[k] += 1.25 + 0.65 * w * (k as f64 * 0.37).sin();
                    self.vy[k] += 0.55 * (k as f64 * 0.21).cos();
                }
            }
            "refill" => self.refill(0.0),
            _ => {}
        }
    }

    fn stir_pointer(&mut self, input: &Input, w: f64, h: f64, dt_frame: f64) {
        if !input.down || dt_frame <= 1e-5 {
            return;
        }
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        let mx = (input.x - tx) / tw * W_DOM;
        let my = (1.0 - (input.y - ty) / th) * H_DOM;
        let radius = 0.14;
        let r2 = radius * radius;
        let pvx = (input.dx / tw * W_DOM / dt_frame).clamp(-5.0, 5.0);
        let pvy = (-input.dy / th * H_DOM / dt_frame).clamp(-5.0, 5.0);
        for k in 0..NP {
            let dx = self.px[k] - mx;
            let dy = self.py[k] - my;
            let d2 = dx * dx + dy * dy;
            if d2 < r2 {
                let fall = 1.0 - d2 / r2;
                self.vx[k] += (pvx * 0.65 - dy * 4.0) * fall * 0.5;
                self.vy[k] += (pvy * 0.65 + dx * 4.0) * fall * 0.5;
            }
        }
    }

    pub fn interact(&mut self, input: &Input, w: f64, h: f64) {
        self.stir_pointer(input, w, h, 1.0 / 60.0);
    }

    fn simulate(&mut self, dt_frame: f64, input: &Input, w: f64, h: f64) {
        let dt = (dt_frame.clamp(0.0, 0.0334) + 1e-4) * self.step_scale;
        if dt <= 1e-6 {
            return;
        }
        let g = 9.8 * self.gravity;
        // pointer stirring in physical tank coordinates
        self.stir_pointer(input, w, h, dt_frame);
        // ── 1 · Unload: particle → MAC faces (spatiotemporal 4D sample) ──
        self.u_acc.fill(0.0);
        self.u_w.fill(0.0);
        self.v_acc.fill(0.0);
        self.v_w.fill(0.0);
        self.cm.fill(0.0);
        let m = self.pm;
        let inv_h = 1.0 / H;
        let jit = self.jitter;
        for k in 0..NP {
            // Time-offset sample inside the slab: x_τ = x + (τ−½) Δt v
            let frac = (self.tau[k] - 0.5) * jit;
            let sx = (self.px[k] + frac * dt * self.vx[k]).clamp(0.0001, W_DOM - 0.0001);
            let sy = (self.py[k] + frac * dt * self.vy[k]).clamp(0.0001, H_DOM - 0.0001);
            let vx = self.vx[k];
            let vy = self.vy[k];
            let c00 = self.c00[k];
            let c01 = self.c01[k];
            let c10 = self.c10[k];
            let c11 = self.c11[k];
            let px = self.px[k];
            let py = self.py[k];
            // u faces: x at integer cells, y at half cells
            {
                let gx = sx * inv_h;
                let i0 = gx.floor() as i32;
                let wx = gx - i0 as f64;
                let gy = sy * inv_h - 0.5;
                let j0 = gy.floor() as i32;
                let wy = gy - j0 as f64;
                for dj in 0..2 {
                    let uj = j0 + dj;
                    if uj < 0 || uj >= NY as i32 {
                        continue;
                    }
                    let w_y = if dj == 0 { 1.0 - wy } else { wy };
                    let yf = (uj as f64 + 0.5) * H;
                    for di in 0..2 {
                        let ui = i0 + di;
                        if ui < 0 || ui > NX as i32 {
                            continue;
                        }
                        let ww = w_y * if di == 0 { 1.0 - wx } else { wx };
                        let xf = ui as f64 * H;
                        let idx = Self::uid(ui as usize, uj as usize);
                        let mom = m * (vx + c00 * (xf - px) + c01 * (yf - py));
                        self.u_acc[idx] += ww * mom;
                        self.u_w[idx] += ww * m;
                    }
                }
            }
            // v faces: x at half cells, y at integer cells
            {
                let gx = sx * inv_h - 0.5;
                let i0 = gx.floor() as i32;
                let wx = gx - i0 as f64;
                let gy = sy * inv_h;
                let j0 = gy.floor() as i32;
                let wy = gy - j0 as f64;
                for dj in 0..2 {
                    let uj = j0 + dj;
                    if uj < 0 || uj > NY as i32 {
                        continue;
                    }
                    let w_y = if dj == 0 { 1.0 - wy } else { wy };
                    let yf = uj as f64 * H;
                    for di in 0..2 {
                        let ui = i0 + di;
                        if ui < 0 || ui >= NX as i32 {
                            continue;
                        }
                        let ww = w_y * if di == 0 { 1.0 - wx } else { wx };
                        let xf = (ui as f64 + 0.5) * H;
                        let idx = Self::vid(ui as usize, uj as usize);
                        let mom = m * (vy + c10 * (xf - px) + c11 * (yf - py));
                        self.v_acc[idx] += ww * mom;
                        self.v_w[idx] += ww * m;
                    }
                }
            }
            // cell-center mass for free-surface classification
            {
                let gx = sx * inv_h - 0.5;
                let i0 = gx.floor() as i32;
                let wx = gx - i0 as f64;
                let gy = sy * inv_h - 0.5;
                let j0 = gy.floor() as i32;
                let wy = gy - j0 as f64;
                for dj in 0..2 {
                    let cj = j0 + dj;
                    if cj < 0 || cj >= NY as i32 {
                        continue;
                    }
                    let w_y = if dj == 0 { 1.0 - wy } else { wy };
                    for di in 0..2 {
                        let ci = i0 + di;
                        if ci < 0 || ci >= NX as i32 {
                            continue;
                        }
                        let ww = w_y * if di == 0 { 1.0 - wx } else { wx };
                        self.cm[Self::cid(ci as usize, cj as usize)] += ww * m;
                    }
                }
            }
        }
        for idx in 0..self.u.len() {
            self.u[idx] = if self.u_w[idx] > 1e-12 {
                self.u_acc[idx] / self.u_w[idx]
            } else {
                0.0
            };
        }
        for idx in 0..self.v.len() {
            self.v[idx] = if self.v_w[idx] > 1e-12 {
                self.v_acc[idx] / self.v_w[idx]
            } else {
                0.0
            };
        }
        // solid wall boundary faces
        for j in 0..NY {
            self.u[Self::uid(0, j)] = 0.0;
            self.u[Self::uid(NX, j)] = 0.0;
        }
        for i in 0..NX {
            self.v[Self::vid(i, 0)] = 0.0;
            self.v[Self::vid(i, NY)] = 0.0;
        }
        self.u_prev.copy_from_slice(&self.u);
        self.v_prev.copy_from_slice(&self.v);

        // ── 2 · slab-integrated grid fields: fluid mask, gravity, pressure ──
        let fill_thresh = 0.30 * H * H;
        for c in 0..NX * NY {
            self.fluid[c] = if self.cm[c] > fill_thresh { 1 } else { 0 };
            self.pressure[c] = 0.0;
        }
        for j in 1..NY {
            for i in 0..NX {
                let below = Self::cid(i, j - 1);
                let above = Self::cid(i, j);
                if self.fluid[below] != 0 || self.fluid[above] != 0 {
                    self.v[Self::vid(i, j)] -= g * dt;
                }
            }
        }
        // pressure Poisson: free-surface Dirichlet (air p=0), wall Neumann
        let rhs_scale = RHO * H / dt;
        let omega = 1.72_f64;
        for _ in 0..self.pressure_iters {
            for color in 0..2usize {
                for j in 0..NY {
                    for i in 0..NX {
                        if ((i + j) & 1) != color {
                            continue;
                        }
                        let c = Self::cid(i, j);
                        if self.fluid[c] == 0 {
                            self.pressure[c] = 0.0;
                            continue;
                        }
                        let mut sum = 0.0;
                        let mut diag = 0.0;
                        if i > 0 {
                            diag += 1.0;
                            let n = c - 1;
                            if self.fluid[n] != 0 {
                                sum += self.pressure[n];
                            }
                        }
                        if i + 1 < NX {
                            diag += 1.0;
                            let n = c + 1;
                            if self.fluid[n] != 0 {
                                sum += self.pressure[n];
                            }
                        }
                        if j > 0 {
                            diag += 1.0;
                            let n = c - NX;
                            if self.fluid[n] != 0 {
                                sum += self.pressure[n];
                            }
                        }
                        if j + 1 < NY {
                            diag += 1.0;
                            let n = c + NX;
                            if self.fluid[n] != 0 {
                                sum += self.pressure[n];
                            }
                        }
                        if diag > 0.0 {
                            let div = self.u[Self::uid(i + 1, j)] - self.u[Self::uid(i, j)]
                                + self.v[Self::vid(i, j + 1)]
                                - self.v[Self::vid(i, j)];
                            let target = (sum - rhs_scale * div) / diag;
                            self.pressure[c] += omega * (target - self.pressure[c]);
                        }
                    }
                }
            }
        }
        // projection
        let dt_over_rho_h = dt / (RHO * H);
        for j in 0..NY {
            for i in 1..NX {
                let cl = Self::cid(i - 1, j);
                let cr = Self::cid(i, j);
                if self.fluid[cl] == 0 && self.fluid[cr] == 0 {
                    continue;
                }
                let pl = if self.fluid[cl] != 0 {
                    self.pressure[cl]
                } else {
                    0.0
                };
                let pr = if self.fluid[cr] != 0 {
                    self.pressure[cr]
                } else {
                    0.0
                };
                self.u[Self::uid(i, j)] -= dt_over_rho_h * (pr - pl);
            }
        }
        for j in 1..NY {
            for i in 0..NX {
                let cb = Self::cid(i, j - 1);
                let ct = Self::cid(i, j);
                if self.fluid[cb] == 0 && self.fluid[ct] == 0 {
                    continue;
                }
                let pb = if self.fluid[cb] != 0 {
                    self.pressure[cb]
                } else {
                    0.0
                };
                let pt = if self.fluid[ct] != 0 {
                    self.pressure[ct]
                } else {
                    0.0
                };
                self.v[Self::vid(i, j)] -= dt_over_rho_h * (pt - pb);
            }
        }
        for j in 0..NY {
            self.u[Self::uid(0, j)] = 0.0;
            self.u[Self::uid(NX, j)] = 0.0;
        }
        for i in 0..NX {
            self.v[Self::vid(i, 0)] = 0.0;
            self.v[Self::vid(i, NY)] = 0.0;
        }

        // ── 3 · Load: grid → particles (FLIP/PIC blend + APIC affine) ──
        let c_scale = 4.0 * inv_h * inv_h;
        let flip = self.flip;
        let mut sum_speed = 0.0;
        let mut max_v = 0.0_f64;
        for k in 0..NP {
            let px = self.px[k];
            let py = self.py[k];
            // u interpolation (new grid, affine C) at actual particle position
            let gx_u = px * inv_h;
            let i0u = gx_u.floor() as i32;
            let wxu = gx_u - i0u as f64;
            let gy_u = py * inv_h - 0.5;
            let j0u = gy_u.floor() as i32;
            let wyu = gy_u - j0u as f64;
            let mut un = 0.0;
            let mut c00 = 0.0;
            let mut c01 = 0.0;
            for dj in 0..2 {
                let uj = (j0u + dj).clamp(0, NY as i32 - 1) as usize;
                let wy = if dj == 0 { 1.0 - wyu } else { wyu };
                let yf = (uj as f64 + 0.5) * H;
                for di in 0..2 {
                    let ui = (i0u + di).clamp(0, NX as i32) as usize;
                    let ww = wy * if di == 0 { 1.0 - wxu } else { wxu };
                    let uval = self.u[Self::uid(ui, uj)];
                    let xf = ui as f64 * H;
                    un += ww * uval;
                    c00 += ww * uval * (xf - px) * c_scale;
                    c01 += ww * uval * (yf - py) * c_scale;
                }
            }
            // old grid u interpolation for FLIP delta
            let mut uo = 0.0;
            for dj in 0..2 {
                let uj = (j0u + dj).clamp(0, NY as i32 - 1) as usize;
                let wy = if dj == 0 { 1.0 - wyu } else { wyu };
                for di in 0..2 {
                    let ui = (i0u + di).clamp(0, NX as i32) as usize;
                    let ww = wy * if di == 0 { 1.0 - wxu } else { wxu };
                    uo += ww * self.u_prev[Self::uid(ui, uj)];
                }
            }
            // v interpolation
            let gx_v = px * inv_h - 0.5;
            let i0v = gx_v.floor() as i32;
            let wxv = gx_v - i0v as f64;
            let gy_v = py * inv_h;
            let j0v = gy_v.floor() as i32;
            let wyv = gy_v - j0v as f64;
            let mut vn = 0.0;
            let mut c10 = 0.0;
            let mut c11 = 0.0;
            for dj in 0..2 {
                let uj = (j0v + dj).clamp(0, NY as i32) as usize;
                let wy = if dj == 0 { 1.0 - wyv } else { wyv };
                let yf = uj as f64 * H;
                for di in 0..2 {
                    let ui = (i0v + di).clamp(0, NX as i32 - 1) as usize;
                    let ww = wy * if di == 0 { 1.0 - wxv } else { wxv };
                    let vval = self.v[Self::vid(ui, uj)];
                    let xf = (ui as f64 + 0.5) * H;
                    vn += ww * vval;
                    c10 += ww * vval * (xf - px) * c_scale;
                    c11 += ww * vval * (yf - py) * c_scale;
                }
            }
            let mut vo = 0.0;
            for dj in 0..2 {
                let uj = (j0v + dj).clamp(0, NY as i32) as usize;
                let wy = if dj == 0 { 1.0 - wyv } else { wyv };
                for di in 0..2 {
                    let ui = (i0v + di).clamp(0, NX as i32 - 1) as usize;
                    let ww = wy * if di == 0 { 1.0 - wxv } else { wxv };
                    vo += ww * self.v_prev[Self::vid(ui, uj)];
                }
            }
            // FLIP + PIC blend: v_new = v_grid + flip·(v_particle − v_old_grid)
            let mut nvx = un + flip * (self.vx[k] - uo);
            let mut nvy = vn + flip * (self.vy[k] - vo);
            // advection
            let mut nx = px + nvx * dt;
            let mut ny = py + nvy * dt;
            let minb = H * 0.55;
            let maxx = W_DOM - H * 0.55;
            let maxy = H_DOM - H * 0.55;
            if nx < minb {
                nx = minb;
                if nvx < 0.0 {
                    nvx = 0.0;
                }
            }
            if nx > maxx {
                nx = maxx;
                if nvx > 0.0 {
                    nvx = 0.0;
                }
            }
            if ny < minb {
                ny = minb;
                if nvy < 0.0 {
                    nvy = 0.0;
                }
            }
            if ny > maxy {
                ny = maxy;
                if nvy > 0.0 {
                    nvy = 0.0;
                }
            }
            // velocity safety clamp
            let sp = (nvx * nvx + nvy * nvy).sqrt();
            if sp > 9.0 {
                let s = 9.0 / sp;
                nvx *= s;
                nvy *= s;
            }
            self.px[k] = nx;
            self.py[k] = ny;
            self.vx[k] = nvx;
            self.vy[k] = nvy;
            self.c00[k] = c00;
            self.c01[k] = c01;
            self.c10[k] = c10;
            self.c11[k] = c11;
            self.tau[k] = self.rng.f();
            let s2 = nvx * nvx + nvy * nvy;
            sum_speed += s2.sqrt();
            max_v = max_v.max(s2.sqrt());
        }
        self.mean_speed = sum_speed / NP as f64;
        self.max_cfl = max_v * dt * inv_h;
        self.sim_t += dt;
        self.scope_v = [self.mean_speed, self.max_cfl];
        let _ = (w, h);
    }

    fn measure(&mut self) {
        let mut ss = 0.0;
        for k in 0..NP {
            ss += (self.vx[k] * self.vx[k] + self.vy[k] * self.vy[k]).sqrt();
        }
        self.mean_speed = ss / NP as f64;
        self.scope_v = [self.mean_speed, self.max_cfl];
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.simulate(dt, input, w, h);
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let aspect = W_DOM / H_DOM;
        let tw = (w * 0.80).min((h * 0.72) * aspect).max(250.0);
        let th = tw / aspect;
        let tx = (w - tw) * 0.5;
        let ty = (h - th) * 0.5 + 8.0;
        (tx, ty, tw, th)
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        p.scene_bg(
            w,
            h,
            c(0x060B17),
            c(0x02040A),
            &[
                (
                    w * 0.38,
                    h * 0.42,
                    w * 0.55,
                    w * 0.55,
                    rgba(48.0, 140.0, 255.0, 0.085),
                ),
                (
                    w * 0.75,
                    h * 0.72,
                    w * 0.44,
                    w * 0.44,
                    rgba(90.0, 80.0, 230.0, 0.05),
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
            ca(IVORY, 0.03),
            1.0,
        );

        // glass tank
        p.fill_rrect(tx - 9.0, ty - 9.0, tw + 18.0, th + 18.0, 22.0, c(0x060C17));
        p.fill_rrect_grad(tx, ty, tw, th, 14.0, c(0x0A1628), c(0x050A14));
        p.clip_push(tx, ty, tw, th);
        for gx in 1..8 {
            let x = tx + tw * gx as f64 / 8.0;
            p.line(x, ty, x, ty + th, rgba(130.0, 180.0, 255.0, 0.045), 1.0);
        }
        for gy in 1..5 {
            let y = ty + th * gy as f64 / 5.0;
            p.line(tx, y, tx + tw, y, rgba(130.0, 180.0, 255.0, 0.045), 1.0);
        }
        p.clip_pop();

        let sx = tw / W_DOM;
        let _sy = th / H_DOM;
        // particle halos then crisp FLIP beads, colour-mapped by speed
        for k in 0..NP {
            let px = tx + self.px[k] * sx;
            let py = ty + (1.0 - self.py[k] / H_DOM) * th;
            let sp = (self.vx[k] * self.vx[k] + self.vy[k] * self.vy[k]).sqrt();
            let c_ = Self::speed_color(sp);
            p.glow(px, py, 12.0 + sp * 2.6, c_.with_a(0.085));
        }
        for k in 0..NP {
            let px = tx + self.px[k] * sx;
            let py = ty + (1.0 - self.py[k] / H_DOM) * th;
            let sp = (self.vx[k] * self.vx[k] + self.vy[k] * self.vy[k]).sqrt();
            let c_ = Self::speed_color(sp);
            let r = 2.1 + (sp * 0.42).min(1.7);
            p.fill_circle(px, py, r, c_);
            p.fill_circle(
                px - r * 0.28,
                py - r * 0.30,
                r * 0.42,
                Col::new(1.0, 1.0, 1.0, 0.72),
            );
        }

        // glass reflections / frame
        p.fill_rrect_diag(tx, ty, tw, th, 14.0, ca(0xFFFFFF, 0.045), ca(0xFFFFFF, 0.0));
        p.stroke_rrect(
            tx - 9.0,
            ty - 9.0,
            tw + 18.0,
            th + 18.0,
            22.0,
            rgba(190.0, 225.0, 255.0, 0.16),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 14.0, rgba(200.0, 232.0, 255.0, 0.24), 1.2);
        for (cx, cy, dx, dy) in [
            (tx - 9.0, ty - 9.0, 1.0, 1.0),
            (tx + tw + 9.0, ty - 9.0, -1.0, 1.0),
            (tx - 9.0, ty + th + 9.0, 1.0, -1.0),
            (tx + tw + 9.0, ty + th + 9.0, -1.0, -1.0),
        ] {
            p.line(
                cx + dx * 22.0,
                cy,
                cx,
                cy,
                rgba(170.0, 224.0, 255.0, 0.45),
                2.0,
            );
            p.line(
                cx,
                cy,
                cx,
                cy + dy * 22.0,
                rgba(170.0, 224.0, 255.0, 0.45),
                2.0,
            );
        }

        // pointer stir cue
        if input.down && input.x > tx && input.x < tx + tw && input.y > ty && input.y < ty + th {
            let pulse = 0.5 + 0.5 * (time * 5.0).sin();
            p.glow(
                input.x,
                input.y,
                46.0,
                rgba(150.0, 210.0, 255.0, 0.16 + 0.08 * pulse),
            );
            p.stroke_circle(
                input.x,
                input.y,
                22.0 + 3.0 * pulse,
                rgba(205.0, 235.0, 255.0, 0.5),
                1.3,
            );
        }

        // labels
        let narrow = w < 560.0;
        p.text_tracked(
            if narrow {
                "ST-FLIP · 1,536 PARTICLES"
            } else {
                "SPATIOTEMPORAL FLIP  ·  4D-KERNEL FREE-SURFACE LIQUID  ·  1,536 PARTICLES"
            },
            tx - 6.0,
            ty - 26.0,
            Face::Mono,
            if narrow { 7.6 } else { 8.2 },
            rgba(210.0, 235.0, 255.0, 0.55),
            "left",
            if narrow { 1.2 } else { 1.6 },
        );
        p.text(
            &format!(
                "Δt {:.0} ms  ·  CFL {:.1}",
                1000.0 / 60.0 * self.step_scale,
                self.max_cfl
            ),
            tx + tw + 6.0,
            ty - 26.0,
            Face::MonoMed,
            if narrow { 8.0 } else { 9.0 },
            rgba(255.0, 220.0, 160.0, 0.85),
            "right",
        );

        // velocity colour key
        let gy = ty + th + 34.0;
        let gx = tx;
        let key_w = if narrow { 90.0 } else { 140.0 };
        p.fill_rrect_grad3_h(
            gx,
            gy - 4.0,
            key_w,
            5.0,
            2.5,
            c(0x2A4B9B),
            c(0x42D5E8),
            c(0xFFD98C),
        );
        if !narrow {
            p.text_tracked(
                "|v|  0 → 3+ u/s",
                gx + key_w + 10.0,
                gy,
                Face::Mono,
                7.4,
                ca(IVORY, 0.42),
                "left",
                1.3,
            );
        }
        p.text(
            &format!(
                "{} / 52 SOR SWEEPS  ·  JITTER {:.2}",
                self.pressure_iters, self.jitter
            ),
            tx + tw,
            gy,
            Face::Mono,
            8.0,
            rgba(200.0, 230.0, 255.0, 0.5),
            "right",
        );
        p.text_tracked("PAPER: ST-FLIP · BRAUN, WINCHENBACH, BENDER & THUEREY · SIGGRAPH 2026 HONORABLE MENTION", tx, h - 34.0, Face::Mono, if narrow { 6.8 } else { 7.6 }, rgba(180.0, 205.0, 255.0, 0.32), "left", 1.2);
    }

    fn speed_color(sp: f64) -> Col {
        let t = (sp / 2.8).clamp(0.0, 1.0);
        let a = c(0x2B4D9F);
        let b = c(0x45D4EC);
        let c_ = c(0xFFD27A);
        if t < 0.5 {
            a.mix(b, (t * 2.0) as f32)
        } else {
            b.mix(c_, ((t - 0.5) * 2.0) as f32)
        }
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Particles", format!("{}", NP), "FLIP/APIC"),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
            Metric::new("Max CFL", format!("{:.2}", self.max_cfl), "cells/step"),
            Metric::new(
                "Pressure solve",
                format!("{}", self.pressure_iters),
                "SOR sweeps",
            ),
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
    fn stflip_stays_bounded_for_extreme_steps_and_jitter() {
        let idle = Input::default();
        for &(st, jit) in &[(2.4_f64, 1.0_f64), (0.4, 0.0), (2.0, 0.0)] {
            let mut s = StFlip::new();
            s.set_param("step", st, 800.0, 700.0);
            s.set_param("jitter", jit, 800.0, 700.0);
            s.action("refill");
            s.action("slosh");
            for _ in 0..90 {
                s.step(1.0 / 60.0, &idle, 800.0, 700.0);
            }
            assert!(s.vx.iter().all(|v| v.is_finite()) && s.vy.iter().all(|v| v.is_finite()));
            for k in 0..NP {
                assert!(
                    s.px[k] >= 0.0 && s.px[k] <= W_DOM && s.py[k] >= 0.0 && s.py[k] <= H_DOM,
                    "particle escaped"
                );
            }
            assert!(
                s.mean_speed < 8.0 && s.max_cfl < 40.0,
                "runaway fluid: speed {} cfl {}",
                s.mean_speed,
                s.max_cfl
            );
        }
    }
}
