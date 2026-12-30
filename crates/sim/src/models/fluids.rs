//! Fluid dynamics: a position-based SPH liquid with GPU-field metaball rendering,
//! a Joukowski aerofoil wind tunnel, and a double-slit finite-difference ripple tank.
use crate::gfx::*;
use crate::models::Metric;
use crate::Input;
use std::f64::consts::TAU;

// ═══════════════════════════════════════════════════════════════════════
//  10 · SPH FLUID (Position-Based Fluids, allocation-free solver)
// ═══════════════════════════════════════════════════════════════════════

const DOM_W: f64 = 1.0;
const DOM_H: f64 = 0.62;
const KERNEL_H: f64 = 0.030;
const SPACING: f64 = 0.013;
const INIT_COLS: usize = 18;
const INIT_ROWS: usize = 34;
const SPH_COUNT: usize = INIT_COLS * INIT_ROWS;
const PART_R: f64 = 0.0075;
const OBS_X: f64 = 0.705;
const OBS_Y: f64 = 0.41;
const OBS_R: f64 = 0.060;
const FLD_W: usize = 200;
const FLD_H: usize = 124;

pub struct SphFluid {
    viscosity: f64,
    gravity: f64,
    cohesion: f64,
    time_scale: f64,
    // Structure-of-arrays state: no per-particle padding, no heap churn in the solver.
    x: Vec<f64>,
    y: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    ox: Vec<f64>,
    oy: Vec<f64>,
    lambda: Vec<f64>,
    new_vx: Vec<f64>,
    new_vy: Vec<f64>,
    rho0: f64,
    poly6: f64,
    spiky: f64,
    // Spatial hash: linked lists per cell, rebuilt in O(N) with zero allocations.
    cell_head: Vec<i32>,
    cell_next: Vec<i32>,
    gcols: usize,
    grows: usize,
    // Scalar density field for the GPU liquid shader.
    field: Vec<u8>,
    field_kernel: [(i32, i32, f32); 49],
    scope_v: f64,
    mean_speed: f64,
    kinetic: f64,
    sim_t: f64,
    last_w: f64,
    last_h: f64,
}

impl SphFluid {
    pub fn new() -> Self {
        let h = KERNEL_H;
        let gcols = (DOM_W / h).ceil() as usize + 1;
        let grows = (DOM_H / h).ceil() as usize + 1;
        let cells = gcols * grows;
        // Fixed 7×7 splat kernel; normalised so a dense lattice reads ≈ 1.0.
        // A wider Gaussian merges neighbouring droplets into a continuous liquid.
        let sigma = 1.75_f64;
        let mut kw = [0.0f32; 49];
        let mut sum_w = 0.0;
        let mut k = 0;
        for dy in -3..=3 {
            for dx in -3..=3 {
                let w = (-((dx * dx + dy * dy) as f64) / (2.0 * sigma * sigma)).exp();
                kw[k] = w as f32;
                sum_w += w;
                k += 1;
            }
        }
        let sx = FLD_W as f64 / DOM_W;
        let sy = FLD_H as f64 / DOM_H;
        // Lattice area per particle in field pixels (SPACING² × sx × sy).
        let cell_area = SPACING * SPACING * sx * sy;
        let norm = (cell_area / sum_w) as f32;
        let mut field_kernel = [(0i32, 0i32, 0.0f32); 49];
        let mut k = 0;
        for dy in -3..=3 {
            for dx in -3..=3 {
                field_kernel[k] = (dx, dy, kw[k] * norm * 255.0);
                k += 1;
            }
        }
        let mut f = SphFluid {
            viscosity: 0.08,
            gravity: 1.0,
            cohesion: 0.25,
            time_scale: 1.0,
            x: vec![0.0; SPH_COUNT],
            y: vec![0.0; SPH_COUNT],
            vx: vec![0.0; SPH_COUNT],
            vy: vec![0.0; SPH_COUNT],
            ox: vec![0.0; SPH_COUNT],
            oy: vec![0.0; SPH_COUNT],
            lambda: vec![0.0; SPH_COUNT],
            new_vx: vec![0.0; SPH_COUNT],
            new_vy: vec![0.0; SPH_COUNT],
            rho0: 1.0,
            poly6: 8.0 / (std::f64::consts::PI * h.powi(8)),
            spiky: -30.0 / (std::f64::consts::PI * h.powi(5)),
            cell_head: vec![-1; cells],
            cell_next: vec![-1; SPH_COUNT],
            gcols,
            grows,
            field: vec![0u8; FLD_W * FLD_H],
            field_kernel,
            scope_v: 0.0,
            mean_speed: 0.0,
            kinetic: 0.0,
            sim_t: 0.0,
            last_w: 800.0,
            last_h: 700.0,
        };
        f.init_fluid(0.55);
        f
    }

    fn init_fluid(&mut self, warm_seconds: f64) {
        let h = KERNEL_H;
        let h2 = h * h;
        let n = SPH_COUNT;
        let mut idx = 0;
        for i in 0..INIT_COLS {
            for j in 0..INIT_ROWS {
                let x = 0.032 + i as f64 * SPACING;
                let y = 0.598 - j as f64 * SPACING;
                self.x[idx] = x;
                self.y[idx] = y;
                self.vx[idx] = 0.0;
                self.vy[idx] = 0.0;
                self.ox[idx] = x;
                self.oy[idx] = y;
                self.lambda[idx] = 0.0;
                idx += 1;
            }
        }
        // rest density = dense interior density
        let mut rho_max = 0.0_f64;
        let base = self.poly6 * h2 * h2 * h2;
        for i in (0..n).step_by(7) {
            let (px, py) = (self.x[i], self.y[i]);
            let mut rho = base;
            for j in 0..n {
                if i == j {
                    continue;
                }
                let dx = px - self.x[j];
                let dy = py - self.y[j];
                let r2 = dx * dx + dy * dy;
                if r2 < h2 {
                    let q = h2 - r2;
                    rho += self.poly6 * q * q * q;
                }
            }
            rho_max = rho_max.max(rho);
        }
        self.rho0 = rho_max.max(1.0);
        self.sim_t = 0.0;
        let steps = (warm_seconds * 60.0).round().max(0.0) as usize;
        for _ in 0..steps {
            self.simulate(1.0 / 60.0);
        }
        self.measure();
        self.scope_v = self.mean_speed;
    }

    fn rebuild_grid(&mut self) {
        for h in &mut self.cell_head {
            *h = -1;
        }
        let gcols = self.gcols;
        let grows = self.grows;
        // Traverse in reverse so each cell's linked list is ascending in particle
        // index — identical neighbour order to the reference solver.
        for i in (0..self.x.len()).rev() {
            let gx =
                ((self.x[i] / KERNEL_H).floor() as isize).clamp(0, gcols as isize - 1) as usize;
            let gy =
                ((self.y[i] / KERNEL_H).floor() as isize).clamp(0, grows as isize - 1) as usize;
            let c = gy * gcols + gx;
            self.cell_next[i] = self.cell_head[c];
            self.cell_head[c] = i as i32;
        }
    }

    #[inline]
    fn project_bounds(&mut self, i: usize) {
        let minx = 0.012;
        let maxx = DOM_W - 0.012;
        let miny = 0.012;
        let maxy = DOM_H - 0.012;
        let mut px = self.x[i];
        let mut py = self.y[i];
        if px < minx {
            px = minx;
        }
        if px > maxx {
            px = maxx;
        }
        if py < miny {
            py = miny;
        }
        if py > maxy {
            py = maxy;
        }
        let dx = px - OBS_X;
        let dy = py - OBS_Y;
        let d = (dx * dx + dy * dy).sqrt();
        let rr = OBS_R + PART_R + 0.0035;
        if d < rr && d > 1e-9 {
            let k = rr / d;
            px = OBS_X + dx * k;
            py = OBS_Y + dy * k;
        }
        self.x[i] = px;
        self.y[i] = py;
    }

    fn simulate(&mut self, dt_frame: f64) {
        let dt_frame = dt_frame.clamp(0.001, 0.033) * self.time_scale;
        let sub = 2usize;
        let dt = dt_frame / sub as f64;
        let g_acc = 9.8 * self.gravity;
        let n = self.x.len();
        let h = KERNEL_H;
        let h2 = h * h;
        let poly6 = self.poly6;
        let spiky = self.spiky;
        let gcols = self.gcols;
        let grows = self.grows;
        for _ in 0..sub {
            // 1 · predict
            for i in 0..n {
                self.ox[i] = self.x[i];
                self.oy[i] = self.y[i];
                self.vy[i] += g_acc * dt;
                let sp2 = self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i];
                if sp2 > 36.0 {
                    let k = 6.0 / sp2.sqrt();
                    self.vx[i] *= k;
                    self.vy[i] *= k;
                }
                self.x[i] += self.vx[i] * dt;
                self.y[i] += self.vy[i] * dt;
                self.project_bounds(i);
            }
            // 2 · constraint iterations (3): reuse one grid for density + delta passes
            let rho0 = self.rho0;
            let rho0_sq = rho0 * rho0;
            let eps = 14.0;
            let dq2 = h2 - (0.2 * h) * (0.2 * h);
            let base = poly6 * h2 * h2 * h2;
            for _ in 0..3 {
                self.rebuild_grid();
                // densities + lambdas
                for i in 0..n {
                    let xi = self.x[i];
                    let yi = self.y[i];
                    let gx_i =
                        ((xi / KERNEL_H).floor() as isize).clamp(0, gcols as isize - 1) as usize;
                    let gy_i =
                        ((yi / KERNEL_H).floor() as isize).clamp(0, grows as isize - 1) as usize;
                    let x0 = gx_i.saturating_sub(1);
                    let x1 = (gx_i + 1).min(gcols - 1);
                    let y0 = gy_i.saturating_sub(1);
                    let y1 = (gy_i + 1).min(grows - 1);
                    let mut rho = base;
                    let mut gsx = 0.0;
                    let mut gsy = 0.0;
                    let mut sum_g2 = 0.0;
                    for cy in y0..=y1 {
                        let row = cy * gcols;
                        for cx in x0..=x1 {
                            let mut jc = self.cell_head[row + cx];
                            while jc >= 0 {
                                let j = jc as usize;
                                if j != i {
                                    let dx = xi - self.x[j];
                                    let dy = yi - self.y[j];
                                    let r2 = dx * dx + dy * dy;
                                    if r2 < h2 && r2 >= 1e-12 {
                                        let q = h2 - r2;
                                        rho += poly6 * q * q * q;
                                        let r = r2.sqrt();
                                        let hr = h - r;
                                        let gm = spiky * hr * hr / r;
                                        let gx = gm * dx;
                                        let gy = gm * dy;
                                        gsx += gx;
                                        gsy += gy;
                                        sum_g2 += gx * gx + gy * gy;
                                    }
                                }
                                jc = self.cell_next[j];
                            }
                        }
                    }
                    let dens = (rho / rho0 - 1.0).max(0.0);
                    let denom = ((gsx * gsx + gsy * gsy) + sum_g2) / rho0_sq + eps;
                    self.lambda[i] = -dens / denom;
                }
                // position deltas
                for i in 0..n {
                    let xi = self.x[i];
                    let yi = self.y[i];
                    let li = self.lambda[i];
                    let gx_i =
                        ((xi / KERNEL_H).floor() as isize).clamp(0, gcols as isize - 1) as usize;
                    let gy_i =
                        ((yi / KERNEL_H).floor() as isize).clamp(0, grows as isize - 1) as usize;
                    let x0 = gx_i.saturating_sub(1);
                    let x1 = (gx_i + 1).min(gcols - 1);
                    let y0 = gy_i.saturating_sub(1);
                    let y1 = (gy_i + 1).min(grows - 1);
                    let mut dpx = 0.0;
                    let mut dpy = 0.0;
                    for cy in y0..=y1 {
                        let row = cy * gcols;
                        for cx in x0..=x1 {
                            let mut jc = self.cell_head[row + cx];
                            while jc >= 0 {
                                let j = jc as usize;
                                if j != i {
                                    let dx = xi - self.x[j];
                                    let dy = yi - self.y[j];
                                    let r2 = dx * dx + dy * dy;
                                    if r2 < h2 && r2 >= 1e-12 {
                                        let r = r2.sqrt();
                                        let hr = h - r;
                                        let wratio = (h2 - r2) / dq2;
                                        let s_corr = -0.00018 * wratio.powi(4);
                                        let coeff = spiky * hr * hr / r
                                            * (li + self.lambda[j] + s_corr)
                                            / rho0;
                                        dpx += coeff * dx;
                                        dpy += coeff * dy;
                                    }
                                }
                                jc = self.cell_next[j];
                            }
                        }
                    }
                    self.x[i] = xi + dpx;
                    self.y[i] = yi + dpy;
                    self.project_bounds(i);
                }
            }
            // 3 · velocity update + XSPH viscosity + cohesion
            self.rebuild_grid();
            let visc = self.viscosity.clamp(0.0, 0.5);
            let coh = self.cohesion;
            for i in 0..n {
                let xi = self.x[i];
                let yi = self.y[i];
                let vxi = self.vx[i];
                let vyi = self.vy[i];
                let mut vx = (xi - self.ox[i]) / dt;
                let mut vy = (yi - self.oy[i]) / dt;
                let gx_i = ((xi / KERNEL_H).floor() as isize).clamp(0, gcols as isize - 1) as usize;
                let gy_i = ((yi / KERNEL_H).floor() as isize).clamp(0, grows as isize - 1) as usize;
                let x0 = gx_i.saturating_sub(1);
                let x1 = (gx_i + 1).min(gcols - 1);
                let y0 = gy_i.saturating_sub(1);
                let y1 = (gy_i + 1).min(grows - 1);
                let mut wsum = 0.0;
                let mut dvx = 0.0;
                let mut dvy = 0.0;
                let mut fx = 0.0;
                let mut fy = 0.0;
                for cy in y0..=y1 {
                    let row = cy * gcols;
                    for cx in x0..=x1 {
                        let mut jc = self.cell_head[row + cx];
                        while jc >= 0 {
                            let j = jc as usize;
                            if j != i {
                                let dx = xi - self.x[j];
                                let dy = yi - self.y[j];
                                let r2 = dx * dx + dy * dy;
                                if r2 < h2 && r2 >= 1e-10 {
                                    let q = h2 - r2;
                                    let w = (q * q * q) * poly6 / rho0;
                                    wsum += w;
                                    dvx += (self.vx[j] - vxi) * w;
                                    dvy += (self.vy[j] - vyi) * w;
                                    if coh > 0.0 {
                                        let r = r2.sqrt();
                                        let pull = coh * 5.0 * (h - r) / h / r;
                                        fx -= dx * pull;
                                        fy -= dy * pull;
                                    }
                                }
                            }
                            jc = self.cell_next[j];
                        }
                    }
                }
                if wsum > 1e-9 {
                    vx += visc * dvx / wsum;
                    vy += visc * dvy / wsum;
                }
                vx += fx * dt;
                vy += fy * dt;
                // boundary friction / restitution
                if xi < 0.014 || xi > DOM_W - 0.014 {
                    vx *= 0.72;
                }
                if yi > DOM_H - 0.014 {
                    vx *= 0.94;
                    vy *= 0.65;
                }
                if yi < 0.014 {
                    vy *= 0.7;
                }
                let odx = xi - OBS_X;
                let ody = yi - OBS_Y;
                let od = (odx * odx + ody * ody).sqrt();
                if od < OBS_R + PART_R + 0.006 && od > 1e-9 {
                    let nx = odx / od;
                    let ny = ody / od;
                    let vn = vx * nx + vy * ny;
                    if vn < 0.0 {
                        vx -= 1.15 * vn * nx;
                        vy -= 1.15 * vn * ny;
                    }
                    let tx = -ny;
                    let ty = nx;
                    let vt = vx * tx + vy * ty;
                    vx -= 0.06 * vt * tx;
                    vy -= 0.06 * vt * ty;
                }
                self.new_vx[i] = vx;
                self.new_vy[i] = vy;
            }
            self.vx.copy_from_slice(&self.new_vx);
            self.vy.copy_from_slice(&self.new_vy);
        }
        self.sim_t += dt_frame;
        self.measure();
    }

    fn measure(&mut self) {
        let mut sum_v = 0.0;
        let mut sum_e = 0.0;
        for i in 0..self.x.len() {
            let s2 = self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i];
            sum_v += s2.sqrt();
            sum_e += 0.5 * s2;
        }
        let n = self.x.len().max(1) as f64;
        self.mean_speed = sum_v / n;
        self.kinetic = sum_e;
        self.scope_v = self.mean_speed;
    }

    /// Splat particles into the 200×124 scalar density field consumed by the GPU.
    fn prepare_field(&mut self) {
        for b in &mut self.field {
            *b = 0;
        }
        let sx = FLD_W as f64 / DOM_W;
        let sy = FLD_H as f64 / DOM_H;
        let fw = FLD_W as i32;
        let fh = FLD_H as i32;
        for i in 0..self.x.len() {
            let cx = self.x[i] * sx;
            let cy = self.y[i] * sy;
            let ix = cx.floor() as i32;
            let iy = cy.floor() as i32;
            for &(dx, dy, w) in &self.field_kernel {
                let px = ix + dx;
                let py = iy + dy;
                if px < 0 || py < 0 || px >= fw || py >= fh {
                    continue;
                }
                let idx = (py as usize) * FLD_W + px as usize;
                let v = self.field[idx] as u32 + w as u32;
                self.field[idx] = v.min(255) as u8;
            }
        }
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.init_fluid(0.45);
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "viscosity" => self.viscosity = value.clamp(0.0, 0.5),
            "gravity" => self.gravity = value.clamp(0.0, 2.5),
            "cohesion" => self.cohesion = value.clamp(0.0, 1.0),
            "time_scale" => self.time_scale = value.clamp(0.2, 2.0),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "splash" => {
                for i in 0..self.x.len() {
                    let k = (i % 17) as f64 / 17.0 - 0.5;
                    self.vy[i] -= 2.6 + 1.4 * ((i as f64) * 0.7).sin();
                    self.vx[i] += k * 4.2 + 1.2 * ((i as f64) * 1.3).sin();
                }
                self.measure();
            }
            "refill" => self.init_fluid(0.0),
            _ => {}
        }
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let wf = if w < 560.0 { 0.91 } else { 0.86 };
        let tw = (w * wf).min(h * 0.70 * DOM_W / DOM_H).min(880.0);
        let th = tw * DOM_H / DOM_W;
        let tx = (w - tw) * 0.5;
        let ty = if w < 560.0 {
            (h - th) * 0.48
        } else {
            h * 0.52 - th * 0.5
        };
        (tx, ty, tw, th)
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.last_w = w;
        self.last_h = h;
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        let dt = dt.clamp(0.0, 0.033);
        // pointer stirring as an impulsive velocity field
        if input.down && dt > 1e-4 {
            let pxs = (input.x - tx) / tw;
            let pys = (input.y - ty) / th;
            if pxs > -0.1 && pxs < 1.1 && pys > -0.1 && pys < 1.1 {
                let pvx = (input.dx / tw / dt).clamp(-4.0, 4.0);
                let pvy = (input.dy / th / dt).clamp(-4.0, 4.0);
                let r = 0.11;
                let r2 = r * r;
                for i in 0..self.x.len() {
                    let dx = self.x[i] - pxs;
                    let dy = self.y[i] - pys;
                    let d2 = dx * dx + dy * dy;
                    if d2 < r2 {
                        let d = d2.sqrt().max(1e-4);
                        let fall = (1.0 - d / r).powi(2);
                        let nx = dx / d;
                        let ny = dy / d;
                        let tx_ = -ny;
                        let ty_ = nx;
                        self.vx[i] += (pvx * 0.75 + nx * 0.6 + tx_ * 0.9) * fall * 0.9;
                        self.vy[i] += (pvy * 0.75 + ny * 0.6 + ty_ * 0.9) * fall * 0.9;
                    }
                }
            }
        }
        self.simulate(dt);
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        self.last_w = w;
        self.last_h = h;
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        self.prepare_field();

        p.scene_bg(
            w,
            h,
            c(0x060B16),
            c(0x03050B),
            &[
                (
                    w * 0.5,
                    h * 0.52,
                    w.max(h) * 0.58,
                    w.max(h) * 0.58,
                    rgba(70.0, 120.0, 255.0, 0.10),
                ),
                (
                    w * 0.2,
                    h * 0.18,
                    w * 0.4,
                    w * 0.4,
                    rgba(100.0, 180.0, 255.0, 0.04),
                ),
            ],
            0.52,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            28.0,
            rgba(170.0, 205.0, 255.0, 0.035),
            1.0,
        );

        // glass tank interior
        p.fill_rrect(tx - 8.0, ty - 8.0, tw + 16.0, th + 16.0, 22.0, c(0x070D18));
        p.fill_rrect_grad(tx, ty, tw, th, 12.0, c(0x0B1424), c(0x050B15));

        // faint tank back-wall grid (scissor-clipped to the tank)
        p.clip_push(tx, ty, tw, th);
        grid_lines(
            p,
            tx,
            ty,
            tw,
            th,
            tw / 10.0,
            tw / 10.0,
            rgba(140.0, 185.0, 255.0, 0.045),
            1.0,
        );
        p.clip_pop();

        // fluid field → single R8 texture, smooth-thresholded + tinted on the GPU
        p.field(
            tx,
            ty,
            tw,
            th,
            12.0,
            FIELD_LIQUID,
            [0.30, 0.13, time as f32, 0.0],
            &self.field,
            FLD_W as u32,
            FLD_H as u32,
        );

        // glass pillar obstacle
        let ox = tx + OBS_X * tw;
        let oy = ty + OBS_Y * th;
        let orad = OBS_R * tw;
        p.line(
            ox,
            oy + orad * 0.7,
            ox,
            ty + th - 6.0,
            rgba(170.0, 210.0, 255.0, 0.14),
            3.0,
        );
        p.orb(ox, oy, orad, c(0xDFF1FF), c(0x2B425E), None);
        p.stroke_circle(ox, oy, orad, rgba(190.0, 228.0, 255.0, 0.55), 2.0);
        p.stroke_circle(ox, oy, orad * 0.72, rgba(190.0, 228.0, 255.0, 0.14), 1.0);
        p.fill_circle(
            ox - orad * 0.34,
            oy - orad * 0.38,
            orad * 0.14,
            ca(0xFFFFFF, 0.72),
        );

        // glass reflections, frame & ruler
        p.clip_push(tx, ty, tw, th);
        p.fill_rrect_diag(tx, ty, tw, th, 12.0, ca(0xFFFFFF, 0.07), ca(0xFFFFFF, 0.0));
        for k in 0..=12 {
            let yy = ty + th * k as f64 / 12.0;
            let major = k % 3 == 0;
            p.line(
                tx,
                yy,
                tx + if major { 10.0 } else { 5.0 },
                yy,
                rgba(210.0, 235.0, 255.0, 0.22),
                1.0,
            );
        }
        p.clip_pop();
        p.stroke_rrect(
            tx - 8.0,
            ty - 8.0,
            tw + 16.0,
            th + 16.0,
            22.0,
            rgba(185.0, 220.0, 255.0, 0.16),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 12.0, rgba(205.0, 235.0, 255.0, 0.22), 1.2);
        for (cx_, cy_, dx, dy) in [
            (tx - 8.0, ty - 8.0, 1.0, 1.0),
            (tx + tw + 8.0, ty - 8.0, -1.0, 1.0),
            (tx - 8.0, ty + th + 8.0, 1.0, -1.0),
            (tx + tw + 8.0, ty + th + 8.0, -1.0, -1.0),
        ] {
            p.line(
                cx_ + dx * 20.0,
                cy_,
                cx_,
                cy_,
                rgba(160.0, 225.0, 255.0, 0.5),
                2.0,
            );
            p.line(
                cx_,
                cy_,
                cx_,
                cy_ + dy * 20.0,
                rgba(160.0, 225.0, 255.0, 0.5),
                2.0,
            );
        }

        // stirring cue
        if input.down
            && input.x > tx - 10.0
            && input.x < tx + tw + 10.0
            && input.y > ty - 10.0
            && input.y < ty + th + 10.0
        {
            let pulse = 0.55 + 0.45 * (time * 5.0).sin();
            p.glow(
                input.x,
                input.y,
                52.0,
                rgba(180.0, 225.0, 255.0, 0.22 * pulse + 0.1),
            );
            p.stroke_circle(
                input.x,
                input.y,
                24.0 + 3.0 * pulse,
                rgba(215.0, 240.0, 255.0, 0.55),
                1.4,
            );
            p.stroke_circle(
                input.x,
                input.y,
                36.0 + 4.0 * pulse,
                rgba(215.0, 240.0, 255.0, 0.2),
                1.0,
            );
        }

        // labels & readouts
        let tx0 = 34.0;
        let ly = ty - 28.0;
        p.text_tracked(
            "HYDRODYNAMIC TANK 01",
            tx0 - 8.0,
            ly,
            Face::Mono,
            8.4,
            rgba(215.0, 235.0, 255.0, 0.55),
            "left",
            1.8,
        );
        if w >= 560.0 {
            p.text_tracked(
                "ρ₀  /  PBF  /  CUBIC SPLINE KERNEL",
                tx0 + 220.0,
                ly,
                Face::Mono,
                7.8,
                rgba(215.0, 235.0, 255.0, 0.3),
                "left",
                1.4,
            );
        }
        for k in 0..=6 {
            let yy = ty + th * k as f64 / 6.0;
            p.line(
                tx + tw + 10.0,
                yy,
                tx + tw + 16.0,
                yy,
                rgba(200.0, 230.0, 255.0, 0.3),
                1.0,
            );
        }
        if w >= 580.0 {
            p.text_tracked(
                "POSITION-BASED FLUID  ·  612 PARTICLES  ·  h = 0.030",
                w - 34.0,
                h - 34.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
        p.text(
            &format!(
                "t = {:.2} s   ·   u = {:.2} u/s",
                self.sim_t, self.mean_speed
            ),
            tx0 - 2.0,
            ty + th + 34.0,
            Face::Mono,
            8.6,
            rgba(205.0, 230.0, 255.0, 0.42),
            "left",
        );
        let kx = w * 0.5 - 60.0;
        let ky = ty + th + 32.0;
        p.fill_rrect_grad3_h(
            kx,
            ky - 4.0,
            120.0,
            4.0,
            2.0,
            c(0xB0E0FF),
            c(0x5676FF),
            c(0xC486FF),
        );
        p.text_tracked(
            "DENSITY FIELD",
            kx,
            ky + 12.0,
            Face::Mono,
            7.2,
            rgba(215.0, 235.0, 255.0, 0.36),
            "center",
            1.6,
        );
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Particles", format!("{}", self.x.len()), "active"),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
            Metric::new("Kinetic energy", format!("{:.2}", self.kinetic), "J"),
            Metric::new("Solver", "PBF 2×3", "sub·iter"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

// ═══════════════════════════════════════════════════════════════════════
//  11 · AEROFOIL WIND TUNNEL
// ═══════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug)]
struct Cx {
    re: f64,
    im: f64,
}
impl Cx {
    fn new(re: f64, im: f64) -> Self {
        Cx { re, im }
    }
    fn polar(r: f64, th: f64) -> Self {
        Cx {
            re: r * th.cos(),
            im: r * th.sin(),
        }
    }
    fn add(self, o: Cx) -> Cx {
        Cx::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Cx) -> Cx {
        Cx::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Cx) -> Cx {
        Cx::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    fn scale(self, s: f64) -> Cx {
        Cx::new(self.re * s, self.im * s)
    }
    fn div(self, o: Cx) -> Cx {
        let d = o.re * o.re + o.im * o.im;
        Cx::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
    fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    fn abs(self) -> f64 {
        self.norm2().sqrt()
    }
    fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    fn sqrt(self) -> Cx {
        let r = self.abs();
        let re = ((r + self.re) * 0.5).max(0.0).sqrt();
        let im = ((r - self.re) * 0.5).max(0.0).sqrt() * if self.im >= 0.0 { 1.0 } else { -1.0 };
        Cx::new(re, im)
    }
}

struct Streamline {
    pts: Vec<(f64, f64)>, // display coordinates (math y up)
    s: Vec<f64>,
    speed: Vec<f64>,
    len: f64,
}

struct Puff {
    line: usize,
    s: f64,
    life: f64,
    max_life: f64,
    size: f64,
}

pub struct Aerofoil {
    alpha_deg: f64,
    camber: f64,
    thickness: f64,
    wind: f64,
    // geometry
    mu: Cx,
    radius: f64,
    beta: f64,
    gamma: f64,
    alpha: f64,
    // flow
    lines: Vec<Streamline>,
    surface: Vec<(f64, f64, f64)>, // display x,y, Cp
    cl: f64,
    lift_n: f64,
    drag_n: f64,
    ld: f64,
    cp_min: f64,
    cp_max: f64,
    dirty: bool,
    puffs: Vec<Puff>,
    scratch: Vec<(f64, f64)>,
    surf_pts: Vec<(f64, f64, f64)>,
    rng: Rng,
    scope_v: f64,
    last_w: f64,
    last_h: f64,
}

const RHO_AIR: f64 = 1.225;
const CHORD_M: f64 = 4.0;

impl Aerofoil {
    pub fn new() -> Self {
        let mut a = Aerofoil {
            alpha_deg: 6.0,
            camber: 0.045,
            thickness: 0.095,
            wind: 30.0,
            mu: Cx::new(0.0, 0.0),
            radius: 1.0,
            beta: 0.0,
            gamma: 0.0,
            alpha: 0.0,
            lines: Vec::new(),
            surface: Vec::new(),
            cl: 0.0,
            lift_n: 0.0,
            drag_n: 0.0,
            ld: 0.0,
            cp_min: 0.0,
            cp_max: 0.0,
            dirty: true,
            puffs: Vec::with_capacity(128),
            scratch: Vec::with_capacity(720),
            surf_pts: Vec::with_capacity(180),
            rng: Rng::new(0x0AE20F01),
            scope_v: 0.0,
            last_w: 800.0,
            last_h: 700.0,
        };
        a.rebuild_flow();
        a
    }

    fn wprime_circle(eta: Cx, alpha: f64, r: f64, gamma: f64) -> Cx {
        let ea = Cx::polar(1.0, -alpha);
        let epa = Cx::polar(1.0, alpha);
        let term2 = epa.scale(r * r).div(eta.mul(eta));
        let term3 = Cx::new(0.0, gamma / TAU).div(eta);
        ea.sub(term2).add(term3)
    }

    fn inverse_joukowski(z: Cx, mu: Cx) -> Cx {
        let root = z.mul(z).sub(Cx::new(4.0, 0.0)).sqrt();
        let z1 = z.add(root).scale(0.5);
        let z2 = z.sub(root).scale(0.5);
        if z1.sub(mu).norm2() > z2.sub(mu).norm2() {
            z1
        } else {
            z2
        }
    }

    fn physical_velocity(&self, zeta: Cx) -> (f64, f64, f64) {
        let eta = zeta.sub(self.mu);
        let wp = Self::wprime_circle(eta, self.alpha, self.radius, self.gamma);
        let denom = Cx::new(1.0, 0.0).sub(Cx::new(1.0, 0.0).div(zeta.mul(zeta)));
        if denom.abs() < 1e-5 {
            return (0.0, 0.0, 0.15);
        }
        let wz = wp.div(denom);
        let u = wz.re;
        let v = -wz.im;
        let sp = (u * u + v * v).sqrt();
        (u, v, sp)
    }

    fn rebuild_flow(&mut self) {
        let alpha = self.alpha_deg.to_radians();
        let eps = self.thickness;
        let delta = self.camber * 0.92;
        let mu = Cx::new(-eps, delta);
        let radius = Cx::new(1.0, 0.0).sub(mu).abs();
        let beta = Cx::new(1.0, 0.0).sub(mu).arg();
        let gamma = 4.0 * std::f64::consts::PI * radius * (alpha - beta).sin();
        self.alpha = alpha;
        self.mu = mu;
        self.radius = radius;
        self.beta = beta;
        self.gamma = gamma;

        let u = self.wind.max(1.0);
        let cl = gamma / (2.0 * u * 0.0 + 2.0); // U=1 in the normalized flow, chord = 4
        self.cl = cl;
        self.lift_n = 0.5 * RHO_AIR * u * u * CHORD_M * cl;
        let cd = 0.012 + 0.048 * cl * cl;
        self.drag_n = 0.5 * RHO_AIR * u * u * CHORD_M * cd;
        self.ld = if cd > 1e-9 { cl / cd } else { 0.0 };
        self.scope_v = cl;

        // surface for drawing & Cp
        let mut surface = Vec::with_capacity(180);
        let mut cp_min = 0.0_f64;
        let mut cp_max = 0.0_f64;
        let rot_neg = Cx::polar(1.0, -alpha);
        let n_surf = 180;
        for k in 0..n_surf {
            let th = beta + 0.002 + (TAU - 0.004) * k as f64 / n_surf as f64;
            let zeta = mu.add(Cx::polar(radius, th));
            let z = zeta.add(Cx::new(1.0, 0.0).div(zeta));
            let zd = z.mul(rot_neg);
            let (_, _, sp) = self.physical_velocity(zeta);
            let cp = 1.0 - sp * sp;
            cp_min = cp_min.min(cp);
            cp_max = cp_max.max(cp);
            surface.push((zd.re, zd.im, cp));
        }
        self.cp_min = cp_min;
        self.cp_max = cp_max;
        self.surface = surface;

        // streamlines
        let mut lines: Vec<Streamline> = Vec::new();
        let n_lines = 31;
        let rot_pos = Cx::polar(1.0, alpha);
        let ds = 0.024;
        for li in 0..n_lines {
            let y0 = -1.86 + 3.72 * li as f64 / (n_lines - 1) as f64;
            let z0 = Cx::new(-4.4, y0).mul(rot_pos);
            let mut zeta = Self::inverse_joukowski(z0, mu);
            let mut pts: Vec<(f64, f64)> = Vec::with_capacity(700);
            let mut ss: Vec<f64> = Vec::with_capacity(700);
            let mut spd: Vec<f64> = Vec::with_capacity(700);
            let mut arc = 0.0;
            for step in 0..780 {
                let eta = zeta.sub(mu);
                let wp = Self::wprime_circle(eta, alpha, radius, gamma);
                let ux = wp.re;
                let uy = -wp.im;
                let um = (ux * ux + uy * uy).sqrt();
                if step > 0 {
                    let z = zeta.add(Cx::new(1.0, 0.0).div(zeta));
                    let zd = z.mul(rot_neg);
                    if zd.re < -4.4 {
                        break;
                    }
                    if zd.re > 4.2 {
                        break;
                    }
                    let (_, _, speed) = self.physical_velocity(zeta);
                    if step % 3 == 0 || (zd.re.abs() < 2.2 && step % 2 == 0) {
                        pts.push((zd.re, zd.im));
                        ss.push(arc);
                        spd.push(speed.min(3.4));
                    }
                }
                if um < 1e-8 {
                    break;
                }
                let step_c = Cx::new(ux / um, uy / um).scale(ds);
                let mut next = zeta.add(step_c);
                // keep outside the circle
                let e = next.sub(mu);
                if e.abs() < radius + 0.0015 {
                    let k = (radius + 0.002) / e.abs().max(1e-6);
                    next = mu.add(e.scale(k));
                }
                zeta = next;
                arc += ds;
            }
            if pts.len() > 8 {
                let len = *ss.last().unwrap_or(&0.0);
                lines.push(Streamline {
                    pts,
                    s: ss,
                    speed: spd,
                    len,
                });
            }
        }
        self.lines = lines;
        self.dirty = false;
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.puffs.clear();
        self.rebuild_flow();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "alpha" => {
                self.alpha_deg = value.clamp(-10.0, 20.0);
                self.dirty = true;
            }
            "camber" => {
                self.camber = value.clamp(0.0, 0.12);
                self.dirty = true;
            }
            "thickness" => {
                self.thickness = value.clamp(0.03, 0.20);
                self.dirty = true;
            }
            "wind" => {
                self.wind = value.clamp(5.0, 80.0);
                self.dirty = true;
            }
            _ => return,
        }
        // rebuild immediately so telemetry and flow stay in sync even before the next frame
        self.rebuild_flow();
    }

    fn spawn_puffs_at_line(&mut self, idx: usize, s_center: f64, count: usize) {
        let n = self.lines.len();
        if n == 0 {
            return;
        }
        for _ in 0..count {
            let off = (self.rng.next() % 5) as isize - 2;
            let li = ((idx as isize + off).rem_euclid(n as isize)) as usize;
            let len = self.lines[li].len;
            let s = (s_center + self.rng.range(-0.6, 0.9)).clamp(0.2, len - 0.1);
            self.puffs.push(Puff {
                line: li,
                s,
                life: 0.0,
                max_life: self.rng.range(1.5, 2.9),
                size: self.rng.range(0.8, 1.35),
            });
        }
        if self.puffs.len() > 480 {
            let cut = self.puffs.len() - 480;
            self.puffs.drain(0..cut);
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "puff" {
            let n = self.lines.len();
            for k in 0..10 {
                let li = (n / 3 + k * n / 25).min(n.saturating_sub(1));
                if let Some(l) = self.lines.get(li) {
                    let s = l.len * self.rng.range(0.06, 0.16);
                    self.spawn_puffs_at_line(li, s, 2);
                }
            }
        }
    }

    fn view(w: f64, h: f64) -> (f64, f64, f64) {
        if w < 560.0 {
            let scale = ((w - 66.0) / 7.0).max(24.0);
            return (scale, w * 0.5, h * 0.495);
        }
        let scale = ((w - 120.0) / 7.0).min((h - 210.0) / 4.0).max(30.0);
        (scale, w * 0.5, h * 0.505)
    }

    fn nearest_on_lines(&self, wx: f64, wy: f64) -> Option<(usize, f64)> {
        let mut best: Option<(f64, usize, f64)> = None;
        for (li, l) in self.lines.iter().enumerate() {
            for (k, &(x, y)) in l.pts.iter().enumerate() {
                let d2 = (x - wx).powi(2) + (y - wy).powi(2);
                if best.map(|b| d2 < b.0).unwrap_or(true) {
                    best = Some((d2, li, l.s[k]));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn speed_at(l: &Streamline, s: f64) -> f64 {
        let n = l.s.len();
        if n == 0 {
            return 1.0;
        }
        let mut lo = 0usize;
        let mut hi = n - 1;
        while lo < hi {
            let mid = (lo + hi) / 2;
            if l.s[mid] < s {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        l.speed[lo.min(n - 1)]
    }

    fn point_at(l: &Streamline, s: f64) -> (f64, f64) {
        let n = l.s.len();
        if n == 0 {
            return (0.0, 0.0);
        }
        let s = s.clamp(0.0, l.len.max(0.0));
        let mut lo = 0usize;
        let mut hi = n - 1;
        while lo < hi {
            let mid = (lo + hi) / 2;
            if l.s[mid] < s {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let i1 = lo.min(n - 1);
        let i0 = i1.saturating_sub(1);
        let span = (l.s[i1] - l.s[i0]).max(1e-9);
        let f = ((s - l.s[i0]) / span).clamp(0.0, 1.0);
        (
            lerp(l.pts[i0].0, l.pts[i1].0, f),
            lerp(l.pts[i0].1, l.pts[i1].1, f),
        )
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.last_w = w;
        self.last_h = h;
        if self.dirty {
            self.rebuild_flow();
        }
        let (scale, cx, cy) = Self::view(w, h);
        if input.pressed {
            let wx = (input.x - cx) / scale;
            let wy = -(input.y - cy) / scale;
            let inside_tunnel = input.y > 64.0 && input.y < h - 70.0;
            if inside_tunnel && wx > -3.4 && wx < 3.4 && wy.abs() < 2.0 {
                if let Some((li, s)) = self.nearest_on_lines(wx, wy) {
                    self.spawn_puffs_at_line(li, s, 14);
                }
            }
        }
        let rate = 1.1 + self.wind / 22.0;
        for p in &mut self.puffs {
            let l = &self.lines[p.line.min(self.lines.len().saturating_sub(1))];
            let sp = Self::speed_at(l, p.s);
            p.s = (p.s + sp * rate * dt * 0.55).min(l.len);
            p.life += dt;
        }
        self.puffs.retain(|p| p.life < p.max_life);
    }

    fn speed_color(sp: f64) -> Col {
        let t = ((sp - 0.35) / (1.75 - 0.35)).clamp(0.0, 1.0);
        let stops = [
            (0.0, 86.0, 102.0, 214.0),
            (0.45, 122.0, 167.0, 255.0),
            (0.78, 255.0, 215.0, 150.0),
            (1.0, 255.0, 152.0, 96.0),
        ];
        for w in stops.windows(2) {
            let (t0, r0, g0, b0) = w[0];
            let (t1, r1, g1, b1) = w[1];
            if t <= t1 {
                let k = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
                return rgba(lerp(r0, r1, k), lerp(g0, g1, k), lerp(b0, b1, k), 1.0);
            }
        }
        rgba(255.0, 152.0, 96.0, 1.0)
    }

    fn cp_color(cp: f64) -> Col {
        if cp >= 1.0 {
            return rgba(255.0, 118.0, 84.0, 1.0);
        }
        if cp <= -2.5 {
            return rgba(92.0, 222.0, 255.0, 1.0);
        }
        let stops = [
            (1.0, 255.0, 118.0, 84.0),
            (0.55, 255.0, 170.0, 96.0),
            (0.0, 200.0, 212.0, 232.0),
            (-1.0, 118.0, 170.0, 255.0),
            (-2.5, 92.0, 222.0, 255.0),
        ];
        for w in stops.windows(2) {
            let (c0, r0, g0, b0) = w[0];
            let (c1, r1, g1, b1) = w[1];
            if cp <= c0 && cp >= c1 {
                let k = ((c0 - cp) / (c0 - c1)).clamp(0.0, 1.0);
                return rgba(lerp(r0, r1, k), lerp(g0, g1, k), lerp(b0, b1, k), 1.0);
            }
        }
        rgba(200.0, 212.0, 232.0, 1.0)
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x060C18),
            c(0x03060C),
            &[(
                w * 0.5,
                h * 0.48,
                w.max(h) * 0.58,
                w.max(h) * 0.58,
                rgba(80.0, 130.0, 255.0, 0.08),
            )],
            0.5,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            30.0,
            rgba(170.0, 205.0, 255.0, 0.035),
            1.0,
        );

        let (scale, cx, cy) = Self::view(w, h);
        let to_s = |x: f64, y: f64| -> (f64, f64) { (cx + x * scale, cy - y * scale) };
        let tun_x = 24.0;
        let tun_y = 64.0;
        let tun_w = w - 48.0;
        let tun_h = h - 134.0;

        // tunnel chamber
        p.fill_rrect_grad3_v(
            tun_x,
            tun_y,
            tun_w,
            tun_h,
            20.0,
            rgba(13.0, 22.0, 38.0, 0.9),
            rgba(9.0, 16.0, 29.0, 0.9),
            rgba(6.0, 11.0, 21.0, 0.9),
        );
        p.clip_push(tun_x, tun_y, tun_w, tun_h);
        grid_lines(
            p,
            tun_x,
            tun_y,
            tun_w,
            tun_h,
            46.0,
            46.0,
            rgba(160.0, 200.0, 245.0, 0.035),
            1.0,
        );
        for k in 0..7 {
            let lx = tun_x + 14.0 + k as f64 * 9.0;
            p.line(
                lx,
                tun_y + 20.0,
                lx,
                tun_y + tun_h - 20.0,
                rgba(180.0, 220.0, 255.0, 0.10),
                2.0,
            );
        }
        for k in 0..5 {
            let lx = tun_x + tun_w - 16.0 - k as f64 * 9.0;
            p.line(
                lx,
                tun_y + 30.0,
                lx,
                tun_y + tun_h - 30.0,
                rgba(180.0, 220.0, 255.0, 0.07),
                1.4,
            );
        }

        // ── streamlines ─────────────────────────────────────────────────
        let rate = 1.1 + self.wind / 22.0;
        for (li, l) in self.lines.iter().enumerate() {
            let n = l.pts.len();
            if n < 2 {
                continue;
            }
            self.scratch.clear();
            for &(x, y) in &l.pts {
                self.scratch.push(to_s(x, y));
            }
            let chunks = 7usize;
            let per = ((n as f64) / chunks as f64).ceil().max(2.0) as usize;
            let mut i = 0usize;
            while i < n - 1 {
                let end = (i + per + 1).min(n);
                let mid = (i + end) / 2;
                let col = Self::speed_color(l.speed[mid.min(n - 1)]);
                p.polyline(&self.scratch[i..end], col.with_a(0.38), 1.35);
                i += per;
            }
            // animated luminous tracers riding the streamlines
            let n_tr = 4;
            for k in 0..n_tr {
                let phase =
                    (time * rate * 0.10 + k as f64 / n_tr as f64 + li as f64 * 0.137).fract();
                let s_head = phase * l.len;
                let sp = Self::speed_at(l, s_head);
                let tail_len = 0.46 + sp * 0.16;
                let s_tail = (s_head - tail_len).max(0.0);
                let steps = 5;
                let col = Self::speed_color(sp);
                for q in 0..steps {
                    let a0 = lerp(s_tail, s_head, q as f64 / steps as f64);
                    let a1 = lerp(s_tail, s_head, (q + 1) as f64 / steps as f64);
                    let (x0, y0) = Self::point_at(l, a0);
                    let (x1, y1) = Self::point_at(l, a1);
                    let p0 = to_s(x0, y0);
                    let p1 = to_s(x1, y1);
                    let f = (q + 1) as f64 / steps as f64;
                    let alpha = 0.14 + 0.78 * f.powf(1.6);
                    p.line(p0.0, p0.1, p1.0, p1.1, col.with_a(alpha), 1.0 + 1.5 * f);
                }
            }
        }

        // smoke puffs
        for puff in &self.puffs {
            let l = &self.lines[puff.line.min(self.lines.len().saturating_sub(1))];
            let env =
                (puff.life / 0.25).min(1.0) * (1.0 - puff.life / puff.max_life).clamp(0.0, 1.0);
            let tail = 0.55 + Self::speed_at(l, puff.s) * 0.25;
            let s0 = (puff.s - tail).max(0.0);
            let s1 = puff.s.min(l.len);
            let segs = 8;
            for q in 0..segs {
                let a0 = lerp(s0, s1, q as f64 / segs as f64);
                let a1 = lerp(s0, s1, (q + 1) as f64 / segs as f64);
                let p0 = Self::point_at(l, a0);
                let p1 = Self::point_at(l, a1);
                let q0 = to_s(p0.0, p0.1);
                let q1 = to_s(p1.0, p1.1);
                let f = (q + 1) as f64 / segs as f64;
                p.line(
                    q0.0,
                    q0.1,
                    q1.0,
                    q1.1,
                    rgba(255.0, 244.0, 224.0, env * f * 0.62 * puff.size),
                    1.4 + 2.2 * f * puff.size,
                );
            }
            let tip = Self::point_at(l, s1);
            let tp = to_s(tip.0, tip.1);
            p.glow(
                tp.0,
                tp.1,
                14.0 * puff.size,
                rgba(255.0, 235.0, 200.0, env * 0.42),
            );
        }

        // ── airfoil body & pressure-coloured surface ─────────────────────
        self.surf_pts.clear();
        for &(x, y, cp) in &self.surface {
            let q = to_s(x, y);
            self.surf_pts.push((q.0, q.1, cp));
        }
        if self.surf_pts.len() > 3 {
            let n = self.surf_pts.len();
            let mut body = [(0.0f64, 0.0f64); 180];
            for (i, slot) in body.iter_mut().take(n).enumerate() {
                *slot = (self.surf_pts[i].0, self.surf_pts[i].1);
            }
            p.fill_poly_vgrad(
                &body[..n],
                rgba(30.0, 48.0, 74.0, 0.94),
                rgba(8.0, 14.0, 26.0, 0.95),
            );
            for pass in 0..2 {
                for i in 0..n {
                    let a = self.surf_pts[i];
                    let b = self.surf_pts[(i + 1) % n];
                    let col = Self::cp_color((a.2 + b.2) * 0.5);
                    if pass == 0 {
                        p.line(a.0, a.1, b.0, b.1, col.with_a(0.18), 11.0);
                    } else {
                        p.line(a.0, a.1, b.0, b.1, col.with_a(0.96), 4.2);
                    }
                }
            }
            // chord line, wind axis & AoA arc
            let mut le = self.surf_pts[0];
            let mut te = self.surf_pts[0];
            for &pt in &self.surf_pts {
                if pt.0 < le.0 {
                    le = pt;
                }
                if pt.0 > te.0 {
                    te = pt;
                }
            }
            p.dashed_line(le.0, le.1, te.0, te.1, ca(IVORY, 0.36), 1.1, 4.0, 6.0);
            let na = self.alpha_deg.to_radians();
            let narrow_w = w < 560.0;
            let arc_r = if narrow_w { 32.0 } else { 82.0 };
            let ref_len = if narrow_w { 54.0 } else { 122.0 };
            let lab_r = arc_r + if narrow_w { 24.0 } else { 34.0 };
            p.line(le.0, le.1, le.0 - ref_len, le.1, ca(IVORY, 0.34), 1.1);
            p.arc(
                le.0,
                le.1,
                arc_r,
                arc_r,
                std::f64::consts::PI,
                std::f64::consts::PI + na,
                ca(ORANGE, 0.85),
                1.7,
            );
            let amid = std::f64::consts::PI + na * 0.5;
            p.text(
                &format!("α {:.1}°", self.alpha_deg),
                le.0 + amid.cos() * lab_r,
                le.1 + amid.sin() * lab_r + 5.0,
                Face::SerifItalic,
                if narrow_w { 15.0 } else { 17.5 },
                rgba(255.0, 214.0, 142.0, 0.95),
                "center",
            );
            // surface highlight
            let gp = self.surf_pts[(n * 3 / 4) % n];
            p.glow(gp.0, gp.1, 34.0, rgba(110.0, 200.0, 255.0, 0.22));

            // force vectors
            let center = to_s(-0.25, 0.0);
            let cl_abs = self.cl.abs().max(0.05);
            let lift_len = (cl_abs * 72.0).clamp(32.0, 142.0);
            let lift_dir = if self.cl >= 0.0 { -1.0 } else { 1.0 };
            let drag_arrow =
                ((self.drag_n / self.lift_n.abs().max(1.0)) * lift_len).clamp(18.0, 46.0) + 16.0;
            p.arrow(
                center.0,
                center.1,
                center.0,
                center.1 + lift_dir * lift_len,
                rgba(130.0, 242.0, 220.0, 0.94),
                2.6,
                11.0,
            );
            let tip_y = center.1 + lift_dir * lift_len;
            let lab_y = if lift_dir < 0.0 {
                tip_y + 11.0
            } else {
                tip_y - 8.0
            };
            p.text_tracked(
                "LIFT",
                center.0 - 14.0,
                lab_y,
                Face::Mono,
                8.2,
                rgba(150.0, 245.0, 225.0, 0.9),
                "right",
                1.5,
            );
            p.text(
                &format!("{} kN/m", fmt_force(self.lift_n.abs())),
                center.0 - 14.0,
                lab_y + 16.0,
                Face::MonoMed,
                10.5,
                rgba(235.0, 250.0, 246.0, 0.92),
                "right",
            );
            p.arrow(
                center.0,
                center.1,
                center.0 + drag_arrow,
                center.1,
                rgba(255.0, 150.0, 118.0, 0.92),
                2.2,
                9.0,
            );
            let dx_lab = center.0 + drag_arrow * 0.55;
            p.text_tracked(
                "DRAG",
                dx_lab,
                center.1 + 34.0,
                Face::Mono,
                7.8,
                rgba(255.0, 172.0, 148.0, 0.88),
                "center",
                1.4,
            );
            p.text(
                &format!("{:.0} N/m", self.drag_n),
                dx_lab,
                center.1 + 48.0,
                Face::Mono,
                9.8,
                rgba(255.0, 214.0, 200.0, 0.9),
                "center",
            );
            p.fill_circle(center.0, center.1, 3.2, ca(0xFFFFFF, 0.88));
        }

        p.clip_pop();
        // tunnel frame & labels
        p.stroke_rrect(
            tun_x,
            tun_y,
            tun_w,
            tun_h,
            20.0,
            rgba(185.0, 220.0, 255.0, 0.16),
            1.4,
        );
        for (x, y, dx, dy) in [
            (tun_x, tun_y, 1.0, 1.0),
            (tun_x + tun_w, tun_y, -1.0, 1.0),
            (tun_x, tun_y + tun_h, 1.0, -1.0),
            (tun_x + tun_w, tun_y + tun_h, -1.0, -1.0),
        ] {
            p.line(x + dx * 26.0, y, x, y, rgba(160.0, 220.0, 255.0, 0.5), 2.0);
            p.line(x, y, x, y + dy * 26.0, rgba(160.0, 220.0, 255.0, 0.5), 2.0);
        }
        let narrow = w < 560.0;
        if narrow {
            p.text_tracked(
                "WIND TUNNEL  ·  01",
                tun_x + 46.0,
                tun_y + 26.0,
                Face::Mono,
                7.8,
                rgba(205.0, 232.0, 255.0, 0.55),
                "left",
                1.4,
            );
        } else {
            p.text_tracked(
                "OPEN-JET WIND TUNNEL  ·  TEST SECTION 01",
                tun_x + 78.0,
                tun_y + 27.0,
                Face::Mono,
                8.2,
                rgba(205.0, 232.0, 255.0, 0.55),
                "left",
                1.6,
            );
        }
        p.text_tracked(
            &format!("U∞  {:.0} m/s", self.wind),
            tun_x + tun_w - (if narrow { 26.0 } else { 32.0 }),
            tun_y + if narrow { 26.0 } else { 27.0 },
            Face::Mono,
            8.6,
            rgba(255.0, 214.0, 150.0, 0.78),
            "right",
            1.5,
        );
        p.text(
            &format!("Γ {:.2}   ·   Cp min {:.2}", self.gamma, self.cp_min),
            tun_x + tun_w - (if narrow { 26.0 } else { 32.0 }),
            tun_y + 42.0,
            Face::Mono,
            8.2,
            rgba(205.0, 230.0, 255.0, 0.48),
            "right",
        );
        p.text_tracked(
            "INLET",
            tun_x + if narrow { 40.0 } else { 62.0 },
            tun_y + tun_h - 24.0,
            Face::Mono,
            7.5,
            rgba(200.0, 230.0, 255.0, 0.34),
            "left",
            1.5,
        );
        p.text_tracked(
            "OUTLET",
            tun_x + tun_w - (if narrow { 12.0 } else { 72.0 }),
            tun_y + tun_h - 24.0,
            Face::Mono,
            7.5,
            rgba(200.0, 230.0, 255.0, 0.34),
            "right",
            1.5,
        );
        // Cp legend inside bottom-left
        let lx = tun_x + if narrow { 116.0 } else { 150.0 };
        let ly = tun_y + tun_h - 24.0;
        let bar_w = if narrow { 78.0 } else { 150.0 };
        p.fill_rrect_grad3_h(
            lx,
            ly - 4.0,
            bar_w,
            4.0,
            2.0,
            c(0xFF7654),
            c(0xC8D4E8),
            c(0x5CDEFF),
        );
        p.text_tracked(
            "Cp +1",
            lx - 6.0,
            ly,
            Face::Mono,
            7.2,
            ca(IVORY, 0.42),
            "right",
            1.3,
        );
        p.text_tracked(
            "−3",
            lx + bar_w + 6.0,
            ly,
            Face::Mono,
            7.2,
            ca(IVORY, 0.42),
            "left",
            1.3,
        );

        if w >= 600.0 {
            p.text_tracked(
                "KUTTA–JOUKOWSKI  ·  POTENTIAL FLOW  ·  CLICK TO PUFF SMOKE",
                w - 30.0,
                h - 30.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.36),
                "right",
                1.4,
            );
        }
        if input.x > tun_x && input.x < tun_x + tun_w && input.y > tun_y && input.y < tun_y + tun_h
        {
            p.stroke_circle(input.x, input.y, 12.0, rgba(205.0, 235.0, 255.0, 0.25), 1.2);
        }
    }
    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new("Lift coefficient", format!("{:.3}", self.cl), "C_L"),
            Metric::new("Lift force", fmt_force(self.lift_n.abs()), "kN/m"),
            Metric::new("Drag force", format!("{:.0}", self.drag_n), "N/m"),
            Metric::new("Lift / drag", format!("{:.1}", self.ld), "ratio"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

fn fmt_force(n: f64) -> String {
    format!("{:.2}", n / 1000.0)
}

// ═══════════════════════════════════════════════════════════════════════
//  12 · WAVE INTERFERENCE
// ═══════════════════════════════════════════════════════════════════════

const WN_X: usize = 200;
const WN_Y: usize = 180;
const WN_C: f64 = 24.0;
const WN_DT: f64 = 0.0275;
const WN_TIME: f64 = 2.2;
const WN_SRC_X: usize = 38;
const WN_DET_X: usize = 174;
const CM_TO_CELLS: f64 = 1.8;

pub struct WaveTank {
    frequency: f64,
    separation: f64,
    phase_deg: f64,
    damping: f64,
    u: Vec<f64>,
    uprev: Vec<f64>,
    unext: Vec<f64>,
    sponge: Vec<f64>,
    accum: Vec<f64>,
    prof: Vec<f64>,
    peak_ys: Vec<usize>,
    src_w: [f64; 169],
    field: Vec<u8>,
    src_y1: f64,
    src_y2: f64,
    wave_t: f64,
    acc: f64,
    gain: f64,
    peaks: usize,
    scope_v: f64,
    last_w: f64,
    last_h: f64,
    warm_steps: usize,
}

impl WaveTank {
    pub fn new() -> Self {
        let mut src_w = [0.0f64; 169];
        let sig = 1.7;
        let inv = 1.0 / (2.0 * sig * sig);
        for dy in -6..=6 {
            for dx in -6..=6 {
                src_w[((dy + 6) * 13 + (dx + 6)) as usize] =
                    (-((dx * dx + dy * dy) as f64) * inv).exp();
            }
        }
        let mut w = WaveTank {
            frequency: 1.95,
            separation: 30.0,
            phase_deg: 0.0,
            damping: 0.85,
            u: vec![0.0; WN_X * WN_Y],
            uprev: vec![0.0; WN_X * WN_Y],
            unext: vec![0.0; WN_X * WN_Y],
            sponge: vec![1.0; WN_X * WN_Y],
            accum: vec![0.0; WN_Y],
            prof: vec![0.0; WN_Y],
            peak_ys: Vec::with_capacity(32),
            src_w,
            field: vec![0u8; WN_X * WN_Y],
            src_y1: 0.0,
            src_y2: 0.0,
            wave_t: 0.0,
            acc: 0.0,
            gain: 4.2,
            peaks: 0,
            scope_v: 0.0,
            last_w: 800.0,
            last_h: 700.0,
            warm_steps: 0,
        };
        w.build_sponge();
        w.reset(800.0, 700.0);
        w
    }

    fn build_sponge(&mut self) {
        let margin_x = 14.0;
        let margin_y = 12.0;
        for y in 0..WN_Y {
            for x in 0..WN_X {
                let dx = (margin_x - x as f64)
                    .max(x as f64 - (WN_X as f64 - 1.0 - margin_x))
                    .max(0.0);
                let dy = (margin_y - y as f64)
                    .max(y as f64 - (WN_Y as f64 - 1.0 - margin_y))
                    .max(0.0);
                let d = (dx * dx + dy * dy).sqrt();
                let t = (d / 14.0).clamp(0.0, 1.0);
                self.sponge[y * WN_X + x] = 1.0 - 0.085 * t * t;
            }
        }
    }

    fn update_sources(&mut self) {
        let sep_cells = (self.separation * CM_TO_CELLS).clamp(4.0, (WN_Y as f64) * 0.62);
        self.src_y1 = WN_Y as f64 * 0.5 - sep_cells * 0.5;
        self.src_y2 = WN_Y as f64 * 0.5 + sep_cells * 0.5;
    }

    fn add_source(&mut self, yc: f64, amp: f64) {
        // The 13×13 Gaussian kernel is precomputed around an integer centre.
        // Source rows always lie well inside the tank, so all 13 taps are valid.
        let cx = WN_SRC_X as i32;
        let cy = yc.round() as i32;
        let x0 = cx - 6;
        let y0 = (cy - 6).max(1);
        let y1 = (cy + 6).min(WN_Y as i32 - 2);
        for y in y0..=y1 {
            let wy = (y - (cy - 6)).clamp(0, 12);
            let row = (y as usize) * WN_X;
            for x in x0..=(x0 + 12) {
                let wx = x - x0;
                let k = self.src_w[(wy * 13 + wx) as usize];
                self.unext[row + x as usize] += amp * k;
            }
        }
    }

    fn add_pebble(&mut self, cx: f64, cy: f64, sigma: f64, amp: f64) {
        let r = (sigma * 3.2).ceil() as isize;
        let x0 = ((cx as isize) - r).max(2);
        let x1 = ((cx as isize) + r).min(WN_X as isize - 3);
        let y0 = ((cy as isize) - r).max(2);
        let y1 = ((cy as isize) + r).min(WN_Y as isize - 3);
        let inv = 1.0 / (2.0 * sigma * sigma);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let g = amp * (-(dx * dx + dy * dy) * inv).exp();
                let idx = y as usize * WN_X + x as usize;
                self.u[idx] += g;
                self.uprev[idx] += g * 0.35;
            }
        }
    }

    fn wave_step(&mut self) {
        let c2 = (WN_C * WN_DT) * (WN_C * WN_DT);
        let gdt = self.damping * WN_DT;
        let nx = WN_X;
        let ny = WN_Y;
        let u = &self.u;
        let uprev = &self.uprev;
        let sponge = &self.sponge;
        let unext = &mut self.unext;
        for y in 1..(ny - 1) {
            let row = y * nx;
            for x in 1..(nx - 1) {
                let i = row + x;
                let uc = u[i];
                let lap = u[i - 1] + u[i + 1] + u[i - nx] + u[i + nx] - 4.0 * uc;
                let mut un = 2.0 * uc - uprev[i] + c2 * lap - gdt * (uc - uprev[i]);
                let sp = sponge[i];
                if sp < 1.0 {
                    un *= sp;
                }
                unext[i] = un;
            }
        }
        // boundaries
        for x in 0..nx {
            unext[x] = 0.0;
            unext[(ny - 1) * nx + x] = 0.0;
        }
        for y in 0..ny {
            unext[y * nx] = 0.0;
            unext[y * nx + nx - 1] = 0.0;
        }
        // sources
        let om = TAU * self.frequency;
        let amp = 0.036;
        let s1 = (om * self.wave_t).sin() * amp;
        let s2 = (om * self.wave_t + self.phase_deg.to_radians()).sin() * amp;
        self.add_source(self.src_y1, s1);
        self.add_source(self.src_y2, s2);
        self.wave_t += WN_DT;
        // rotate buffers
        std::mem::swap(&mut self.uprev, &mut self.u);
        std::mem::swap(&mut self.u, &mut self.unext);
        // detector accumulation
        let alpha = 0.020;
        let xd = WN_DET_X;
        for y in 0..ny {
            let row = y * nx;
            let v = (self.u[row + xd - 2]
                + self.u[row + xd - 1]
                + self.u[row + xd]
                + self.u[row + xd + 1]
                + self.u[row + xd + 2])
                / 5.0;
            self.accum[y] = self.accum[y] * (1.0 - alpha) + alpha * v * v;
        }
        self.scope_v = (self.u[(ny / 2) * nx + xd] + self.u[(ny / 2 + 1) * nx + xd]) * 0.5;
    }

    fn update_peaks(&mut self) {
        for y in 0..WN_Y {
            let a = y.saturating_sub(2);
            let b = (y + 2).min(WN_Y - 1);
            let mut sm = 0.0;
            for k in a..=b {
                sm += self.accum[k].max(0.0);
            }
            self.prof[y] = (sm / (b - a + 1) as f64).sqrt();
        }
        let mut maxp = 0.0_f64;
        for &v in &self.prof {
            if v > maxp {
                maxp = v;
            }
        }
        let maxp = maxp.max(1e-9);
        let thresh = maxp * 0.16;
        self.peak_ys.clear();
        let mut y = 4usize;
        while y + 5 < WN_Y - 4 {
            if self.prof[y] > thresh
                && self.prof[y] >= self.prof[y - 1]
                && self.prof[y] > self.prof[y + 1]
            {
                self.peak_ys.push(y);
                y += 9;
            } else {
                y += 1;
            }
        }
        self.peaks = self.peak_ys.len();
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        self.u.fill(0.0);
        self.uprev.fill(0.0);
        self.unext.fill(0.0);
        self.accum.fill(0.0);
        self.prof.fill(0.0);
        self.peak_ys.clear();
        self.wave_t = 0.0;
        self.acc = 0.0;
        self.scope_v = 0.0;
        self.update_sources();
        let steps = 240;
        for _ in 0..steps {
            self.wave_step();
        }
        self.warm_steps = steps;
        self.update_peaks();
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "frequency" => {
                self.frequency = value.clamp(0.4, 5.0);
            }
            "separation" => {
                self.separation = value.clamp(4.0, 70.0);
                self.update_sources();
            }
            "phase" => {
                self.phase_deg = value;
            }
            "damping" => {
                self.damping = value.clamp(0.05, 4.0);
            }
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        if key == "pulse" {
            self.add_pebble(WN_X as f64 * 0.58, WN_Y as f64 * 0.5, 4.0, 0.17);
        }
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        if w < 560.0 {
            let tw = w * 0.90;
            let th = tw * WN_Y as f64 / WN_X as f64;
            let tx = (w - tw) * 0.5;
            let ty = (h - th) * 0.48 + 4.0;
            return (tx, ty, tw, th);
        }
        let scale = ((w * 0.665) / WN_X as f64).min((h * 0.72) / WN_Y as f64);
        let tw = WN_X as f64 * scale;
        let th = WN_Y as f64 * scale;
        let tx = w * 0.052;
        let ty = (h - th) * 0.5 + h * 0.012;
        (tx, ty, tw, th)
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        self.last_w = w;
        self.last_h = h;
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        if input.pressed
            && input.x >= tx
            && input.x <= tx + tw
            && input.y >= ty
            && input.y <= ty + th
        {
            let gx = (input.x - tx) / tw * WN_X as f64;
            let gy = (input.y - ty) / th * WN_Y as f64;
            self.add_pebble(gx, gy, 3.4, 0.16);
        }
        self.acc += dt.clamp(0.0, 0.04) * WN_TIME;
        let mut guard = 0;
        while self.acc >= WN_DT && guard < 5 {
            self.acc -= WN_DT;
            self.wave_step();
            guard += 1;
        }
        if guard > 0 {
            self.update_peaks();
        }
    }

    /// Fast rational tanh + encode the signed wave height for the GPU palette.
    fn prepare_field(&mut self) {
        let k = self.gain * 0.85;
        let field = &mut self.field;
        let u = &self.u;
        for i in 0..u.len() {
            let x = u[i] * k;
            let x2 = x * x;
            let s0 = (x * (27.0 + x2) / (27.0 + 9.0 * x2)).clamp(-1.0, 1.0);
            field[i] = ((s0 * 0.5 + 0.5) * 255.0 + 0.5) as u8;
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, time: f64, _input: &Input) {
        self.last_w = w;
        self.last_h = h;
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        self.prepare_field();

        p.scene_bg(
            w,
            h,
            c(0x050A14),
            c(0x02040A),
            &[
                (
                    w * 0.32,
                    h * 0.48,
                    w.max(h) * 0.52,
                    w.max(h) * 0.52,
                    rgba(60.0, 130.0, 255.0, 0.08),
                ),
                (
                    w * 0.8,
                    h * 0.2,
                    w * 0.36,
                    w * 0.36,
                    rgba(120.0, 90.0, 255.0, 0.04),
                ),
            ],
            0.5,
        );
        dot_grid(
            p,
            16.0,
            16.0,
            w - 32.0,
            h - 32.0,
            30.0,
            rgba(170.0, 205.0, 255.0, 0.035),
            1.0,
        );

        // ── wave field: R8 height texture + GPU palette & relief ─────────
        p.field(
            tx,
            ty,
            tw,
            th,
            10.0,
            FIELD_WAVE,
            [0.0, 0.0, 0.0, 0.0],
            &self.field,
            WN_X as u32,
            WN_Y as u32,
        );
        p.fill_rrect_diag(
            tx,
            ty,
            tw,
            th,
            10.0,
            ca(0xFFFFFF, 0.055),
            rgba(0.0, 0.0, 0.0, 0.18),
        );
        p.stroke_rrect(tx, ty, tw, th, 10.0, rgba(190.0, 225.0, 255.0, 0.28), 1.6);
        p.stroke_rrect(
            tx - 7.0,
            ty - 7.0,
            tw + 14.0,
            th + 14.0,
            16.0,
            rgba(190.0, 225.0, 255.0, 0.10),
            1.0,
        );

        // source markers
        let sx1 = tx + WN_SRC_X as f64 / WN_X as f64 * tw;
        let sy1 = ty + self.src_y1 / WN_Y as f64 * th;
        let sy2 = ty + self.src_y2 / WN_Y as f64 * th;
        let pulse = 0.5 + 0.5 * (time * 4.0).sin();
        for (sy, label, rgb) in [
            (sy1, "S₁", (255.0, 200.0, 120.0)),
            (sy2, "S₂", (140.0, 228.0, 255.0)),
        ] {
            p.glow(sx1, sy, 30.0 + 8.0 * pulse, rgba(rgb.0, rgb.1, rgb.2, 0.45));
            p.orb(
                sx1,
                sy,
                5.6,
                c(0xFFF4DC),
                c(0xE29A3E),
                Some((rgba(rgb.0, rgb.1, rgb.2, 1.0), 0.5)),
            );
            p.stroke_circle(
                sx1,
                sy,
                11.0 + 3.0 * pulse,
                rgba(rgb.0, rgb.1, rgb.2, 0.28),
                1.0,
            );
            p.text(
                label,
                sx1 - 17.0,
                sy + 4.0,
                Face::MonoMed,
                10.5,
                rgba(rgb.0, rgb.1, rgb.2, 0.9),
                "right",
            );
        }
        // separation bracket
        let bx = sx1 - 28.0;
        p.line(bx, sy1, bx, sy2, ca(IVORY, 0.4), 1.1);
        p.line(bx - 4.0, sy1, bx + 4.0, sy1, ca(IVORY, 0.4), 1.1);
        p.line(bx - 4.0, sy2, bx + 4.0, sy2, ca(IVORY, 0.4), 1.1);
        p.text_rot(
            &format!("d = {:.1} cm", self.separation),
            bx - 9.0,
            (sy1 + sy2) * 0.5,
            Face::Mono,
            8.2,
            ca(IVORY, 0.58),
            "center",
            0.0,
            -std::f64::consts::FRAC_PI_2,
        );

        // detector line
        let dxs = tx + WN_DET_X as f64 / WN_X as f64 * tw;
        p.dashed_line(
            dxs,
            ty + 6.0,
            dxs,
            ty + th - 6.0,
            rgba(255.0, 230.0, 180.0, 0.4),
            1.2,
            3.0,
            6.0,
        );
        p.text_tracked(
            "DETECTOR",
            dxs - 6.0,
            ty + 18.0,
            Face::Mono,
            7.2,
            rgba(255.0, 225.0, 170.0, 0.62),
            "right",
            1.4,
        );

        // wavelength scale bar
        let lambda_cm = (WN_C / self.frequency) / CM_TO_CELLS;
        let lambda_px = lambda_cm * CM_TO_CELLS / WN_X as f64 * tw;
        let sbx = tx + 16.0;
        let sby = ty + th - 16.0;
        p.line(sbx, sby - 4.0, sbx, sby + 4.0, ca(IVORY, 0.65), 1.4);
        p.line(sbx, sby, sbx + lambda_px, sby, ca(IVORY, 0.65), 1.4);
        p.line(
            sbx + lambda_px,
            sby - 4.0,
            sbx + lambda_px,
            sby + 4.0,
            ca(IVORY, 0.65),
            1.4,
        );
        p.text(
            &format!("λ {:.1} cm", lambda_cm),
            sbx + lambda_px + 8.0,
            sby + 3.0,
            Face::Mono,
            8.2,
            ca(IVORY, 0.62),
            "left",
        );
        p.text_tracked(
            "RIPPLE TANK  ·  DOUBLE SLIT",
            tx,
            ty - 22.0,
            Face::Mono,
            8.4,
            rgba(205.0, 232.0, 255.0, 0.52),
            "left",
            1.7,
        );

        // ── detector intensity panel ─────────────────────────────────────
        let px0 = tx + tw + 26.0;
        let px1 = w - 30.0;
        let py0 = ty;
        let py1 = ty + th;
        if px1 - px0 > 70.0 {
            p.fill_rrect(
                px0,
                py0,
                px1 - px0,
                py1 - py0,
                16.0,
                rgba(10.0, 18.0, 32.0, 0.78),
            );
            p.stroke_rrect(
                px0,
                py0,
                px1 - px0,
                py1 - py0,
                16.0,
                rgba(190.0, 225.0, 255.0, 0.11),
                1.0,
            );
            p.text_tracked(
                "DETECTOR  I(y)",
                px0 + 16.0,
                py0 + 24.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.55),
                "left",
                1.7,
            );
            p.text(
                "time-averaged |u|²",
                px0 + 16.0,
                py0 + 40.0,
                Face::SerifItalic,
                15.0,
                rgba(170.0, 200.0, 235.0, 0.45),
                "left",
            );
            let gx0 = px0 + 18.0;
            let gx1 = px1 - 18.0;
            let gy0 = py0 + 62.0;
            let gy1 = py1 - 56.0;
            let gw = gx1 - gx0;
            let gh = gy1 - gy0;
            for k in 0..=4 {
                let x = gx0 + gw * k as f64 / 4.0;
                p.line(x, gy0, x, gy1, rgba(190.0, 225.0, 255.0, 0.07), 1.0);
            }
            for k in 0..=6 {
                let y = gy0 + gh * k as f64 / 6.0;
                p.line(gx0, y, gx1, y, rgba(190.0, 225.0, 255.0, 0.055), 1.0);
            }
            let mut maxp = 0.0_f64;
            for &v in &self.prof {
                if v > maxp {
                    maxp = v;
                }
            }
            if maxp < 1e-6 {
                maxp = 1.0;
            }
            let mut curve = [(0.0f64, 0.0f64); WN_Y];
            for (y, slot) in curve.iter_mut().enumerate() {
                let yy = gy0 + (y as f64 / (WN_Y - 1) as f64) * gh;
                let amp = (self.prof[y] / maxp).clamp(0.0, 1.0);
                *slot = (gx0 + amp * gw * 0.94, yy);
            }
            let mut poly = [(0.0f64, 0.0f64); WN_Y + 2];
            poly[0] = (gx0, gy0);
            poly[1..(WN_Y + 1)].copy_from_slice(&curve);
            poly[WN_Y + 1] = (gx0, gy1);
            p.fill_poly_xgrad(
                &poly,
                gx0,
                gx1,
                rgba(90.0, 140.0, 255.0, 0.05),
                rgba(255.0, 224.0, 170.0, 0.56),
            );
            for seg in curve.windows(2) {
                p.soft_line(
                    seg[0].0,
                    seg[0].1,
                    seg[1].0,
                    seg[1].1,
                    rgba(100.0, 200.0, 255.0, 0.16),
                    6.0,
                );
            }
            for (i, seg) in curve.windows(2).enumerate() {
                let t = (i as f64 + 0.5) / (WN_Y - 1) as f64;
                let col = if t < 0.6 {
                    rgba(104.0, 150.0, 255.0, 1.0)
                        .mix(rgba(110.0, 220.0, 250.0, 1.0), (t / 0.6) as f32)
                } else {
                    rgba(110.0, 220.0, 250.0, 1.0)
                        .mix(rgba(255.0, 232.0, 182.0, 1.0), ((t - 0.6) / 0.4) as f32)
                };
                p.line(seg[0].0, seg[0].1, seg[1].0, seg[1].1, col, 2.2);
            }
            for &y in &self.peak_ys {
                let pt = curve[y.min(WN_Y - 1)];
                p.glow(pt.0, pt.1, 12.0, rgba(255.0, 220.0, 160.0, 0.45));
                p.fill_circle(pt.0, pt.1, 2.6, rgba(255.0, 240.0, 210.0, 0.95));
            }
            p.text_tracked(
                "0",
                gx0,
                gy1 + 14.0,
                Face::Mono,
                7.2,
                ca(IVORY, 0.35),
                "left",
                1.2,
            );
            p.text_tracked(
                "I max",
                gx1,
                gy1 + 14.0,
                Face::Mono,
                7.2,
                ca(IVORY, 0.35),
                "right",
                1.2,
            );
            p.text_tracked(
                "BRIGHT FRINGES",
                px0 + 16.0,
                py1 - 28.0,
                Face::Mono,
                7.6,
                rgba(205.0, 230.0, 255.0, 0.45),
                "left",
                1.5,
            );
            p.text(
                &format!("{}", self.peaks),
                px1 - 18.0,
                py1 - 24.0,
                Face::MonoMed,
                15.0,
                rgba(255.0, 224.0, 170.0, 0.9),
                "right",
            );
            p.text(
                &format!(
                    "Δy  {:.1} cm",
                    lambda_cm * ((WN_DET_X - WN_SRC_X) as f64 / CM_TO_CELLS)
                        / self.separation.max(0.1)
                ),
                px0 + 16.0,
                py1 - 12.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.42),
                "left",
            );
        }

        if w >= 580.0 {
            p.text_tracked(
                "∂²u/∂t² = c²∇²u − γ ∂u/∂t + S(x,t)",
                w - 30.0,
                h - 34.0,
                Face::Mono,
                8.2,
                ca(IVORY, 0.38),
                "right",
                1.4,
            );
        }
        p.text_tracked(
            "200 × 180 GRID  ·  CFL 0.66",
            tx,
            ty + th + 28.0,
            Face::Mono,
            8.0,
            rgba(205.0, 230.0, 255.0, 0.38),
            "left",
            1.5,
        );
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        let lambda_cm = (WN_C / self.frequency) / CM_TO_CELLS;
        let l_cm = (WN_DET_X - WN_SRC_X) as f64 / CM_TO_CELLS;
        vec![
            Metric::new("Wavelength", format!("{:.1}", lambda_cm), "cm"),
            Metric::new(
                "Fringe spacing",
                format!("{:.1}", lambda_cm * l_cm / self.separation.max(0.1)),
                "cm",
            ),
            Metric::new("Slit separation", format!("{:.1}", self.separation), "cm"),
            Metric::new("Bright fringes", format!("{}", self.peaks), "on screen"),
        ]
    }

    pub fn scope_values(&self) -> Vec<f64> {
        vec![self.scope_v]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sph_fluid_stays_bounded_inside_the_tank() {
        let mut f = SphFluid::new();
        assert_eq!(f.x.len(), SPH_COUNT);
        let inp = Input::default();
        for k in 0..180 {
            if k == 100 {
                f.action("splash");
            }
            if k == 120 {
                f.set_param("cohesion", 0.95, 800.0, 700.0);
            }
            f.step(1.0 / 60.0, &inp, 800.0, 700.0);
            if k == 150 {
                let mut p = Painter::new();
                p.begin(800.0, 700.0);
                f.draw(&mut p, 800.0, 700.0, 1.0, &inp);
                p.finish();
                assert!(
                    p.cmds.len() >= CMD_LEN && !p.tex.is_empty(),
                    "liquid field was not emitted"
                );
            }
        }
        let n = f.x.len();
        for i in 0..n {
            assert!(
                f.x[i].is_finite()
                    && f.y[i].is_finite()
                    && f.vx[i].is_finite()
                    && f.vy[i].is_finite()
            );
            assert!(
                f.x[i] >= 0.0 && f.x[i] <= DOM_W,
                "particle escaped tank in x: {}",
                f.x[i]
            );
            assert!(
                f.y[i] >= 0.0 && f.y[i] <= DOM_H,
                "particle escaped tank in y: {}",
                f.y[i]
            );
        }
        assert!(f.mean_speed.is_finite() && f.mean_speed > 0.0);
        assert!(
            f.kinetic.is_finite() && f.kinetic < 80_000.0,
            "kinetic energy blew up: {}",
            f.kinetic
        );
        // fluid should still occupy the lower tank, not collapse to a point or stick to the ceiling
        let mean_y: f64 = (0..n).map(|i| f.y[i]).sum::<f64>() / n as f64;
        assert!(
            mean_y > 0.25 && mean_y < DOM_H,
            "unexpected fluid centre of mass y = {mean_y}"
        );
        f.action("refill");
        assert_eq!(f.x.len(), SPH_COUNT);
        assert!((0..n).all(|i| f.vy[i] == 0.0 && f.vx[i] == 0.0));
    }

    #[test]
    fn ripple_tank_field_stays_finite_and_bounded() {
        let mut w = WaveTank::new();
        assert!(
            w.peaks >= 3,
            "warm start produced too few fringes: {}",
            w.peaks
        );
        let inp = Input::default();
        w.action("pulse");
        for _ in 0..180 {
            w.step(1.0 / 60.0, &inp, 800.0, 700.0);
        }
        let max_u = w.u.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        assert!(w.u.iter().all(|v| v.is_finite()));
        assert!(max_u < 2.0, "wave field grew unbounded: {max_u}");
        // sponge boundaries suppress reflections: field energy near the walls stays small
        let edge = w.u[WN_X + 2].abs() + w.u[(WN_Y - 3) * WN_X + WN_X / 2].abs();
        assert!(edge < 0.05, "absorbing boundary leaked: {edge}");
    }

    #[test]
    fn aerofoil_symmetric_section_is_symmetric() {
        let mut a = Aerofoil::new();
        a.set_param("camber", 0.0, 800.0, 700.0);
        a.set_param("alpha", 0.0, 800.0, 700.0);
        assert!(
            a.cl.abs() < 1e-6,
            "symmetric section at zero alpha should have zero lift, got {}",
            a.cl
        );
        a.set_param("alpha", 8.0, 800.0, 700.0);
        let cl8 = a.cl;
        a.set_param("alpha", -8.0, 800.0, 700.0);
        assert!((a.cl + cl8).abs() < 1e-6);
        assert!(
            cl8 > 0.85 && cl8 < 1.05,
            "unexpected CL at 8 degrees: {cl8}"
        );
        assert!(a.cp_min < -1.0 && a.cp_max <= 1.0 + 1e-6);
    }
}
