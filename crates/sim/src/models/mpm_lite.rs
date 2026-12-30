//! 20 · MPM LITE — linear-APIC material point method with rotation-free stretch.
//!
//! Method basis (SIGGRAPH 2026):
//!   Xiang Feng et al., "MPM Lite", arXiv:2602.07853 (SIGGRAPH 2026).
//!
//! The paper rebuilds MPM around a minimal, GPU-friendly kit: linear APIC
//! kernels, cell-centre quadrature, an unload → integrate → load transfer, and
//! a Kirchhoff stress built from the rotation-free stretch S = RᵀF. This CPU
//! implementation follows that recipe directly on a cell-centred grid:
//!   · unload: particles scatter mass, momentum (with affine C) and Kirchhoff
//!     internal forces to the four nearest cell centres,
//!   · integrate: gravity + internal forces on the grid, static dome/floor/wall
//!     boundary conditions,
//!   · load: grid velocities and affine matrices come back to particles,
//!     positions advance, and F ← (I + Δt C) F absorbs the velocity gradient.
//! A polar decomposition R of F removes rigid rotation before a von-Mises-style
//! return map limits the deviatoric stretch — that is the elasto-plastic
//! "yield" slider. Particles are splatted every frame into an RGBA8 field for
//! the GPU `FIELD_MPM` metaball shader.
use crate::gfx::*;
use crate::models::Metric;
use crate::Input;
use std::f64::consts::PI;

const NX: usize = 56;
const NY: usize = 36;
const H: f64 = 1.0 / NX as f64;
const W_DOM: f64 = NX as f64 * H;
const H_DOM: f64 = NY as f64 * H;
const PCOLS: usize = 48;
const PROWS: usize = 36;
const NP: usize = PCOLS * PROWS;
const SUBSTEPS: usize = 16;
const FLOOR_Y: f64 = 0.040;
const DOME_CX: f64 = 0.50;
const DOME_RX: f64 = 0.195;
const DOME_RY: f64 = 0.150;
const DOME_BASE: f64 = 0.016;
const FW: usize = 140;
const FH: usize = 90;

#[inline]
fn nid(i: usize, j: usize) -> usize {
    j * NX + i
}

/// Height of the static rounded pedestal at horizontal position x.
fn dome_height(x: f64) -> f64 {
    let u = (x - DOME_CX) / DOME_RX;
    if u.abs() >= 1.0 {
        DOME_BASE
    } else {
        DOME_BASE + DOME_RY * (1.0 - u * u).sqrt()
    }
}

pub struct MpmLite {
    stiffness: f64,
    yield_s: f64,
    gravity: f64,
    bulk: f64,
    // particles
    px: Vec<f64>,
    py: Vec<f64>,
    vx: Vec<f64>,
    vy: Vec<f64>,
    // deformation gradient F (row-major) and affine C
    f: Vec<[f64; 4]>,
    c: Vec<[f64; 4]>,
    stress: Vec<[f64; 4]>,
    col: Vec<[f32; 3]>,
    has_yielded: Vec<u8>,
    yield_count: usize,
    mass: f64,
    volume: f64,
    // grid
    gm: Vec<f64>,
    gvx: Vec<f64>,
    gvy: Vec<f64>,
    gfx: Vec<f64>,
    gfy: Vec<f64>,
    // render buffer + diagnostics
    rgba: Vec<u8>,
    buf_r: Vec<f32>,
    buf_g: Vec<f32>,
    buf_b: Vec<f32>,
    buf_w: Vec<f32>,
    mean_speed: f64,
    peak_j: f64,
    peak_dev: f64,
    yield_frac: f64,
    scope_v: [f64; 2],
}

impl MpmLite {
    pub fn new() -> Self {
        let block_w = 0.40;
        let block_h = 0.30;
        let volume = (block_w * block_h) / NP as f64;
        let mut m = MpmLite {
            stiffness: 0.78,
            yield_s: 0.72,
            gravity: 0.90,
            bulk: 0.80,
            px: vec![0.0; NP],
            py: vec![0.0; NP],
            vx: vec![0.0; NP],
            vy: vec![0.0; NP],
            f: vec![[1.0, 0.0, 0.0, 1.0]; NP],
            c: vec![[0.0; 4]; NP],
            stress: vec![[0.0; 4]; NP],
            col: vec![[1.0, 1.0, 1.0]; NP],
            has_yielded: vec![0; NP],
            yield_count: 0,
            mass: volume,
            volume,
            gm: vec![0.0; NX * NY],
            gvx: vec![0.0; NX * NY],
            gvy: vec![0.0; NX * NY],
            gfx: vec![0.0; NX * NY],
            gfy: vec![0.0; NX * NY],
            rgba: vec![0u8; FW * FH * 4],
            buf_r: vec![0.0; FW * FH],
            buf_g: vec![0.0; FW * FH],
            buf_b: vec![0.0; FW * FH],
            buf_w: vec![0.0; FW * FH],
            mean_speed: 0.0,
            peak_j: 0.0,
            peak_dev: 0.0,
            yield_frac: 0.0,
            scope_v: [0.0, 0.0],
        };
        m.reset(800.0, 600.0);
        m
    }

    pub fn reset(&mut self, _w: f64, _h: f64) {
        let block_w = 0.40;
        let block_h = 0.30;
        let x0 = DOME_CX - block_w * 0.5;
        let y0 = 0.315;
        let c_a = c(0xFFAB2E);
        let c_b = c(0xFF2E5A);
        let c_c = c(0x5B3DFF);
        let mut k = 0;
        for j in 0..PROWS {
            for i in 0..PCOLS {
                let u = (i as f64 + 0.5) / PCOLS as f64;
                let v = (j as f64 + 0.5) / PROWS as f64;
                self.px[k] = x0 + block_w * u;
                self.py[k] = y0 + block_h * v;
                // drop straight onto the dome so the block drapes symmetrically
                self.vx[k] = 0.03 + 0.04 * (v - 0.5);
                self.vy[k] = 0.0;
                self.f[k] = [1.0, 0.0, 0.0, 1.0];
                self.c[k] = [0.0; 4];
                // Material colour: a warm gradient with a cool band woven in.
                let mut col = c_a.mix(c_b, u as f32);
                if ((i / 6) + (j / 6)) % 2 == 0 {
                    col = col.mix(c_c, 0.30 * (u * PI).sin().abs() as f32);
                }
                col = col.mix(Col::new(1.0, 1.0, 1.0, 1.0), ((1.0 - v) * 0.08) as f32);
                self.col[k] = [col.r, col.g, col.b];
                k += 1;
            }
        }
        self.has_yielded.fill(0);
        self.yield_count = 0;
        self.mean_speed = 0.0;
        self.peak_j = 1.0;
        self.peak_dev = 0.0;
        self.yield_frac = 0.0;
        self.scope_v = [0.0, 0.0];
    }

    pub fn set_param(&mut self, key: &str, value: f64, _w: f64, _h: f64) {
        match key {
            "stiff" => self.stiffness = value.clamp(0.15, 1.0),
            "yield" => self.yield_s = value.clamp(0.05, 1.0),
            "gravity" => self.gravity = value.clamp(0.1, 2.0),
            "bulk" => self.bulk = value.clamp(0.1, 1.5),
            _ => {}
        }
    }

    pub fn action(&mut self, key: &str) {
        match key {
            "slam" => {
                // A downward hammer impulse plus a lateral shove.
                for k in 0..NP {
                    let u = self.px[k];
                    self.vx[k] += 0.55 + 0.9 * (u * 4.0).sin();
                    self.vy[k] -= 2.6 + 0.9 * (self.py[k] * 9.0).cos();
                }
            }
            "drop" | "reset" => self.reset(800.0, 600.0),
            _ => {}
        }
    }

    fn tank_rect(w: f64, h: f64) -> (f64, f64, f64, f64) {
        let aspect = W_DOM / H_DOM;
        let margin_x = if w < 620.0 { 40.0 } else { 92.0 };
        let tw = (w - margin_x * 2.0).min((h * 0.72) * aspect).max(250.0);
        let th = tw / aspect;
        let tx = (w - tw) * 0.5;
        let ty = (h - th) * 0.5 + 12.0;
        (tx, ty, tw, th)
    }

    fn to_sim(mx: f64, my: f64, w: f64, h: f64) -> Option<(f64, f64, bool)> {
        if !mx.is_finite() || !my.is_finite() {
            return None;
        }
        let (tx, ty, tw, th) = Self::tank_rect(w, h);
        let x = (mx - tx) / tw * W_DOM;
        let y = (1.0 - (my - ty) / th) * H_DOM;
        Some((x, y, x > 0.0 && x < W_DOM && y > 0.0 && y < H_DOM))
    }

    /// Polar rotation R of a 2×2 F, plus the reconstructed stretch S = RᵀF.
    #[inline]
    fn polar(f: [f64; 4]) -> ([f64; 4], [f64; 4], f64) {
        // For F = R(θ)S with S symmetric positive definite, atan2 gives θ
        // directly from the off-diagonal asymmetry and the trace.
        let theta = (f[2] - f[1]).atan2(f[0] + f[3]);
        let (s, c) = theta.sin_cos();
        let r = [c, -s, s, c];
        // S = Rᵀ F  (Rᵀ = [[c, s], [−s, c]], F = [[f0, f1], [f2, f3]])
        let s00 = c * f[0] + s * f[2];
        let s01 = c * f[1] + s * f[3];
        let s10 = -s * f[0] + c * f[2];
        let s11 = -s * f[1] + c * f[3];
        // symmetrise S (round-off asymmetries are tiny)
        let st = [s00, 0.5 * (s01 + s10), 0.5 * (s01 + s10), s11];
        let det = f[0] * f[3] - f[1] * f[2];
        (r, st, det)
    }

    fn stress_and_return_map(&mut self, k: usize, dt: f64) -> f64 {
        let mu = 3.0 + 24.0 * self.stiffness;
        let lambda = mu * (0.60 + 1.4 * self.bulk);
        let (r, s, _det) = Self::polar(self.f[k]);
        // Rotation-free strain E = S − I; split into volumetric + deviatoric.
        let e00 = s[0] - 1.0;
        let e01 = s[1];
        let e11 = s[3] - 1.0;
        let tr = 0.5 * (e00 + e11);
        let d00 = e00 - tr;
        let d11 = e11 - tr;
        let d01 = e01;
        let dev_norm = (d00 * d00 + d11 * d11 + 2.0 * d01 * d01).sqrt();
        // Yield: if deviatoric stretch exceeds the material limit, return-map
        // F ← R (I + trace part + scaled deviator. part). Material yields
        // permanently, which is what gives snow-slump / clay behaviour.
        let limit = 0.035 + 0.55 * self.yield_s;
        let mut yielded = 0.0;
        if dev_norm > limit {
            if self.has_yielded[k] == 0 {
                self.has_yielded[k] = 1;
                self.yield_count += 1;
            }
            let scale = limit / dev_norm;
            yielded = (dev_norm - limit) / dev_norm.max(1e-9);
            // The volumetric part of the returned map must stay positive;
            // clamp 1+tr into a safe compaction band.
            let vol = (1.0 + tr).clamp(0.78, 1.28);
            let n00 = vol + d00 * scale;
            let n01 = d01 * scale;
            let n11 = vol + d11 * scale;
            // S_el = R S_new
            let s00 = r[0] * n00 + r[1] * n01;
            let s01 = r[0] * n01 + r[1] * n11;
            let s10 = r[2] * n00 + r[3] * n01;
            let s11 = r[2] * n01 + r[3] * n11;
            self.f[k] = [s00, s01, s10, s11];
        }
        // Kirchhoff stress τ = 2μ(S − R) Fᵀ + λ(J−1)J I, evaluated on the
        // updated F. S_el is symmetric, so R S_el Fᵀ = S_el S_elᵀ·? — using
        // F = R S gives F Fᵀ = R S² Rᵀ; compute directly for clarity.
        let fk = self.f[k];
        let det2 = (fk[0] * fk[3] - fk[1] * fk[2]).max(0.05);
        let (r2, s2, _) = Self::polar(fk);
        // S2 − R2 is not right: P = 2μ(F − R) + λ(J−1)J F⁻ᵀ, τ = P Fᵀ.
        let p00 = 2.0 * mu * (fk[0] - r2[0]);
        let p01 = 2.0 * mu * (fk[1] - r2[1]);
        let p10 = 2.0 * mu * (fk[2] - r2[2]);
        let p11 = 2.0 * mu * (fk[3] - r2[3]);
        let press = lambda * (det2 - 1.0) * det2;
        let inv_det = 1.0 / det2;
        // F⁻ᵀ = [[f11, −f10], [−f01, f00]] / det
        let pinv00 = fk[3] * inv_det;
        let pinv01 = -fk[2] * inv_det;
        let pinv10 = -fk[1] * inv_det;
        let pinv11 = fk[0] * inv_det;
        let q00 = p00 + press * pinv00;
        let q01 = p01 + press * pinv01;
        let q10 = p10 + press * pinv10;
        let q11 = p11 + press * pinv11;
        // τ = Q Fᵀ
        let t00 = q00 * fk[0] + q01 * fk[1];
        let t01 = q00 * fk[2] + q01 * fk[3];
        let t10 = q10 * fk[0] + q11 * fk[1];
        let t11 = q10 * fk[2] + q11 * fk[3];
        let _ = (s2, dt);
        self.stress[k] = [t00, t01, t10, t11];
        yielded
    }

    fn substep(&mut self, dt: f64, pointer: Option<(f64, f64, f64, f64, bool)>) {
        // ── pointer brush: momentum injected straight into particles ─────
        if let Some((mx, my, mvx, mvy, down)) = pointer {
            if down {
                let r2 = 0.015;
                let m2 = 0.014;
                for k in 0..NP {
                    let dx = self.px[k] - mx;
                    let dy = self.py[k] - my;
                    let d2 = dx * dx + dy * dy;
                    if d2 < m2 {
                        let fall = 1.0 - d2 / m2;
                        self.vx[k] += (mvx * 0.55 - dy * 12.0) * fall;
                        self.vy[k] += (mvy * 0.55 + dx * 12.0) * fall;
                    }
                    let _ = r2;
                }
            }
        }
        // ── 1 · UNLOAD (P2G): mass + affine momentum + Kirchhoff force ───
        self.gm.fill(0.0);
        self.gfx.fill(0.0);
        self.gfy.fill(0.0);
        // reuse gm & gv*? we need momentum separately; use gvx/gvy as momentum
        self.gvx.fill(0.0);
        self.gvy.fill(0.0);
        let inv_h = 1.0 / H;
        let vol = self.volume;
        for k in 0..NP {
            let x = self.px[k];
            let y = self.py[k];
            let gx = x * inv_h - 0.5;
            let gy = y * inv_h - 0.5;
            let i0 = gx.floor() as i32;
            let j0 = gy.floor() as i32;
            let mut fx = gx - i0 as f64;
            let mut fy = gy - j0 as f64;
            // Linear kernels are centred on cell centres, so the four support
            // nodes are i0/i0+1, j0/j0+1 with fractional offsets fx, fy.
            fx = fx.clamp(1e-3, 1.0 - 1e-3);
            fy = fy.clamp(1e-3, 1.0 - 1e-3);
            let c = self.c[k];
            let vx = self.vx[k];
            let vy = self.vy[k];
            let s = self.stress[k];
            let m = self.mass;
            // affine momentum: v_p + C (x_i − x_p)
            // offsets to the four nodes:
            let ox = [-fx * H, (1.0 - fx) * H];
            let oy = [-fy * H, (1.0 - fy) * H];
            let wx = [1.0 - fx, fx];
            let wy = [1.0 - fy, fy];
            // grad w_x = [-1/H, +1/H], grad w_y = [-1/H, +1/H]
            for dj in 0..2usize {
                let j = j0 + dj as i32;
                if j < 0 || j >= NY as i32 {
                    continue;
                }
                for di in 0..2usize {
                    let i = i0 + di as i32;
                    if i < 0 || i >= NX as i32 {
                        continue;
                    }
                    let w = wx[di] * wy[dj];
                    let idx = nid(i as usize, j as usize);
                    self.gm[idx] += w * m;
                    self.gvx[idx] += w * m * (vx + c[0] * ox[di] + c[1] * oy[dj]);
                    self.gvy[idx] += w * m * (vy + c[2] * ox[di] + c[3] * oy[dj]);
                    let gwx = if di == 0 { -inv_h } else { inv_h } * wy[dj];
                    let gwy = if dj == 0 { -inv_h } else { inv_h } * wx[di];
                    // f_i = −V_p τ ∇w_i
                    self.gfx[idx] -= vol * (s[0] * gwx + s[1] * gwy);
                    self.gfy[idx] -= vol * (s[2] * gwx + s[3] * gwy);
                }
            }
        }
        // ── 2 · INTEGRATE on the grid ────────────────────────────────────
        let g = 9.8 * self.gravity;
        for j in 0..NY {
            let y = (j as f64 + 0.5) * H;
            for i in 0..NX {
                let idx = nid(i, j);
                let m = self.gm[idx];
                if m <= 1e-12 {
                    continue;
                }
                let inv_m = 1.0 / m;
                let x = (i as f64 + 0.5) * H;
                // static obstacles: floor slab, dome and walls
                let solid = y < FLOOR_Y
                    || (x > DOME_CX - DOME_RX && x < DOME_CX + DOME_RX && y < dome_height(x));
                if solid {
                    self.gvx[idx] = 0.0;
                    self.gvy[idx] = 0.0;
                    continue;
                }
                let mut vx = self.gvx[idx] * inv_m + dt * self.gfx[idx] * inv_m;
                let mut vy = self.gvy[idx] * inv_m + dt * (self.gfy[idx] * inv_m - g);
                // separation / slip boundaries at domain walls and ceiling
                if i == 0 && vx < 0.0 {
                    vx = 0.0;
                }
                if i == NX - 1 && vx > 0.0 {
                    vx = 0.0;
                }
                if j == NY - 1 && vy > 0.0 {
                    vy = 0.0;
                }
                // weak drag keeps the simulation calm and bounded
                let sp = (vx * vx + vy * vy).sqrt();
                if sp > 11.0 {
                    let k = 11.0 / sp;
                    vx *= k;
                    vy *= k;
                }
                self.gvx[idx] = vx;
                self.gvy[idx] = vy;
            }
        }
        // ── 3 · LOAD (G2P): velocities, affine C, advection, F update ────
        let mut sum_speed = 0.0;
        let mut peak_j = 0.0_f64;
        let mut peak_dev = 0.0_f64;
        for k in 0..NP {
            let x = self.px[k];
            let y = self.py[k];
            let gx = x * inv_h - 0.5;
            let gy = y * inv_h - 0.5;
            let i0 = gx.floor() as i32;
            let j0 = gy.floor() as i32;
            let fx = (gx - i0 as f64).clamp(1e-3, 1.0 - 1e-3);
            let fy = (gy - j0 as f64).clamp(1e-3, 1.0 - 1e-3);
            // APIC compensation uses the regular D = ¼H² I. The raw hat
            // variance H²fx(1−fx) vanishes on a node and makes C explode, so
            // the regular form is essential for stable linear-kernel APIC.
            let d00 = 0.25 * H * H;
            let d11 = 0.25 * H * H;
            let wx = [1.0 - fx, fx];
            let wy = [1.0 - fy, fy];
            let ox = [-fx * H, (1.0 - fx) * H];
            let oy = [-fy * H, (1.0 - fy) * H];
            let mut vx = 0.0;
            let mut vy = 0.0;
            let mut cc = [0.0; 4];
            for dj in 0..2usize {
                let j = (j0 + dj as i32).clamp(0, NY as i32 - 1) as usize;
                for di in 0..2usize {
                    let i = (i0 + di as i32).clamp(0, NX as i32 - 1) as usize;
                    let w = wx[di] * wy[dj];
                    let idx = nid(i, j);
                    let gvx = self.gvx[idx];
                    let gvy = self.gvy[idx];
                    vx += w * gvx;
                    vy += w * gvy;
                    // APIC affine matrix: C = Σ w v_i (x_i − x_p)ᵀ D⁻¹
                    cc[0] += w * gvx * ox[di] / d00;
                    cc[1] += w * gvx * oy[dj] / d11;
                    cc[2] += w * gvy * ox[di] / d00;
                    cc[3] += w * gvy * oy[dj] / d11;
                }
            }
            // advance particle and update deformation gradient F ← (I+ΔtC)F
            let mut nx = x + dt * vx;
            let mut ny = y + dt * vy;
            // keep particles inside the tank and out of static solids
            nx = nx.clamp(H * 0.35, W_DOM - H * 0.35);
            ny = ny.clamp(FLOOR_Y + H * 0.15, H_DOM - H * 0.35);
            if nx > DOME_CX - DOME_RX && nx < DOME_CX + DOME_RX {
                let dh = dome_height(nx) + H * 0.12;
                if ny < dh {
                    ny = dh;
                }
            }
            self.px[k] = nx;
            self.py[k] = ny;
            self.vx[k] = vx;
            self.vy[k] = vy;
            self.c[k] = cc;
            let fk = self.f[k];
            // (I + Δt C) F
            let a = 1.0 + dt * cc[0];
            let b = dt * cc[1];
            let c_ = dt * cc[2];
            let d = 1.0 + dt * cc[3];
            let nf = [
                a * fk[0] + b * fk[2],
                a * fk[1] + b * fk[3],
                c_ * fk[0] + d * fk[2],
                c_ * fk[1] + d * fk[3],
            ];
            // Guard J: explicit MPM can overshoot volume under a hard
            // substep; rescaling the volumetric part keeps F in a stable band.
            let det = nf[0] * nf[3] - nf[1] * nf[2];
            let mut nf = nf;
            if det.is_finite() && det > 0.05 {
                if det > 1.45 {
                    let sc = (1.45 / det).sqrt();
                    nf = [nf[0] * sc, nf[1] * sc, nf[2] * sc, nf[3] * sc];
                } else if det < 0.50 {
                    let sc = (0.50 / det).sqrt();
                    nf = [nf[0] * sc, nf[1] * sc, nf[2] * sc, nf[3] * sc];
                }
            }
            let det_ok = nf[0] * nf[3] - nf[1] * nf[2];
            self.f[k] = if det_ok.is_finite() && det_ok > 0.2 && det_ok < 4.0 {
                nf
            } else {
                fk
            };
            // Kirchhoff stress + return mapping for the next substep
            let _ = self.stress_and_return_map(k, dt);
            let (_, s, det_now) = Self::polar(self.f[k]);
            let e00 = s[0] - 1.0;
            let e11 = s[3] - 1.0;
            let tr = 0.5 * (e00 + e11);
            let d00v = e00 - tr;
            let d11v = e11 - tr;
            let dev = (d00v * d00v + d11v * d11v + 2.0 * s[1] * s[1]).sqrt();
            peak_dev = peak_dev.max(dev);
            peak_j = peak_j.max((det_now - 1.0).abs());
            sum_speed += (vx * vx + vy * vy).sqrt();
        }
        self.mean_speed = sum_speed / NP as f64;
        self.peak_j = peak_j;
        self.peak_dev = peak_dev;
        self.yield_frac = self.yield_count as f64 / NP as f64;
        self.scope_v = [self.mean_speed, self.peak_dev * 6.0];
    }

    pub fn step(&mut self, dt: f64, input: &Input, w: f64, h: f64) {
        let dt = dt.clamp(0.0, 1.0 / 30.0);
        if dt <= 1e-5 {
            return;
        }
        // Pointer state is converted once per frame and shared by substeps.
        let pointer = Self::to_sim(input.x, input.y, w, h).map(|(mx, my, inside)| {
            let pvx = (input.dx / w * W_DOM).clamp(-4.0, 4.0) / dt.clamp(1e-3, 1.0 / 30.0) * 0.10;
            let pvy = (-input.dy / h * H_DOM).clamp(-4.0, 4.0) / dt.clamp(1e-3, 1.0 / 30.0) * 0.10;
            (mx, my, pvx, pvy, inside && input.down)
        });
        let sub = dt / SUBSTEPS as f64;
        for _ in 0..SUBSTEPS {
            self.substep(sub, pointer);
        }
    }

    fn pack_field(&mut self) {
        self.buf_r.fill(0.0);
        self.buf_g.fill(0.0);
        self.buf_b.fill(0.0);
        self.buf_w.fill(0.0);
        let inv_fw = FW as f64 / W_DOM;
        let inv_fh = FH as f64 / H_DOM;
        for k in 0..NP {
            let fx = self.px[k] * inv_fw - 0.5;
            let fy = (H_DOM - self.py[k]) * inv_fh - 0.5;
            let ci = fx.round() as i32;
            let cj = fy.round() as i32;
            // colour responds to rotation-free deviatoric strain + volume loss
            let (_, s, det) = Self::polar(self.f[k]);
            let e00 = s[0] - 1.0;
            let e11 = s[3] - 1.0;
            let tr = 0.5 * (e00 + e11);
            let dev = ((e00 - tr).powi(2) + (e11 - tr).powi(2) + 2.0 * s[1] * s[1]).sqrt();
            let heat = (dev * 1.15 + (1.0 - det.min(1.0)) * 2.4).clamp(0.0, 1.0);
            let base = self.col[k];
            // hot compressed regions glow toward cyan; stretched ones stay warm
            let ht = heat as f32;
            let r = base[0] * (1.0 - 0.16 * ht) + 0.20 * ht;
            let g = base[1] * (1.0 - 0.16 * ht) + 0.46 * ht;
            let b = base[2] * (1.0 - 0.10 * ht) + 0.72 * ht;
            for dj in -2i32..=2 {
                let j = cj + dj;
                if j < 0 || j >= FH as i32 {
                    continue;
                }
                for di in -2i32..=2 {
                    let i = ci + di;
                    if i < 0 || i >= FW as i32 {
                        continue;
                    }
                    let dx = i as f64 - fx;
                    let dy = j as f64 - fy;
                    let w = (-(dx * dx + dy * dy) / (2.0 * 1.18 * 1.18)).exp();
                    if w < 0.002 {
                        continue;
                    }
                    let idx = j as usize * FW + i as usize;
                    self.buf_r[idx] += (r as f32) * (w as f32);
                    self.buf_g[idx] += (g as f32) * (w as f32);
                    self.buf_b[idx] += (b as f32) * (w as f32);
                    self.buf_w[idx] += w as f32;
                }
            }
        }
        for idx in 0..FW * FH {
            let w = self.buf_w[idx];
            let p = idx * 4;
            if w < 1e-4 {
                self.rgba[p] = 0;
                self.rgba[p + 1] = 0;
                self.rgba[p + 2] = 0;
                self.rgba[p + 3] = 0;
            } else {
                let inv = 1.0 / w;
                self.rgba[p] = ((self.buf_r[idx] * inv).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.rgba[p + 1] = ((self.buf_g[idx] * inv).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.rgba[p + 2] = ((self.buf_b[idx] * inv).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let a = 1.0 - (-w * 0.52).exp();
                self.rgba[p + 3] = ((a.clamp(0.0, 1.0)) * 255.0 + 0.5) as u8;
            }
        }
    }

    pub fn draw(&mut self, p: &mut Painter, w: f64, h: f64, _time: f64, input: &Input) {
        p.scene_bg(
            w,
            h,
            c(0x0B0A1A),
            c(0x04040B),
            &[
                (
                    w * 0.34,
                    h * 0.36,
                    w * 0.56,
                    w * 0.56,
                    rgba(255.0, 120.0, 90.0, 0.07),
                ),
                (
                    w * 0.72,
                    h * 0.72,
                    w * 0.50,
                    w * 0.50,
                    rgba(90.0, 160.0, 255.0, 0.07),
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
        p.fill_rrect(
            tx - 18.0,
            ty - 12.0,
            tw + 36.0,
            th + 50.0,
            24.0,
            c(0x05050E),
        );
        p.fill_rrect_grad(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            18.0,
            c(0x141428),
            c(0x090916),
        );
        // glass interior
        p.fill_rrect_grad(tx, ty, tw, th, 14.0, c(0x0C0C20), c(0x070712));

        // floor & dome pedestal, drawn in scene coordinates (behind the splat)
        let sx = tw / W_DOM;
        let sy = th / H_DOM;
        let to_px = |x: f64, y: f64| -> (f64, f64) { (tx + x * sx, ty + (1.0 - y / H_DOM) * th) };
        let floor_y = to_px(0.0, FLOOR_Y).1;
        p.fill_rrect_grad(
            tx,
            floor_y,
            tw,
            ty + th - floor_y,
            0.0,
            c(0x1A1B38),
            c(0x0A0A18),
        );
        p.line(
            tx + 8.0,
            floor_y,
            tx + tw - 8.0,
            floor_y,
            rgba(170.0, 190.0, 255.0, 0.28),
            1.4,
        );
        // pedestal half-dome built from a polyline silhouette + lit orb
        let base_y = to_px(0.0, DOME_BASE).1;
        let top_y = to_px(0.0, DOME_BASE + DOME_RY).1;
        let cx = to_px(DOME_CX, 0.0).0;
        let rx = DOME_RX * sx;
        p.glow_ellipse(cx, base_y, rx * 1.45, 20.0, rgba(90.0, 110.0, 240.0, 0.14));
        let ry = DOME_RY * sy;
        p.fill_ellipse_grad(cx, base_y, rx, ry, 0.0, c(0xAAB8FF), c(0x1A1C46));
        p.fill_ellipse(
            cx - rx * 0.28,
            base_y - ry * 0.42,
            rx * 0.34,
            ry * 0.26,
            -0.35,
            rgba(235.0, 242.0, 255.0, 0.16),
        );
        p.arc(
            cx,
            base_y,
            rx,
            ry,
            std::f64::consts::PI,
            std::f64::consts::TAU,
            rgba(205.0, 220.0, 255.0, 0.34),
            1.3,
        );
        // mask the lower half below the floor line
        p.fill_rrect(
            tx + 6.0,
            base_y,
            tw - 12.0,
            ty + th - base_y - 5.0,
            0.0,
            c(0x0B0C1B),
        );
        p.line(
            tx + 8.0,
            floor_y,
            tx + tw - 8.0,
            floor_y,
            rgba(170.0, 190.0, 255.0, 0.22),
            1.2,
        );
        let _ = top_y;

        // particle field
        self.pack_field();
        p.field_rgba(
            tx, ty, tw, th, 14.0, FIELD_MPM, [0.0; 4], &self.rgba, FW as u32, FH as u32,
        );

        p.stroke_rrect(
            tx - 10.0,
            ty - 10.0,
            tw + 20.0,
            th + 20.0,
            18.0,
            rgba(215.0, 225.0, 255.0, 0.13),
            1.4,
        );
        p.stroke_rrect(tx, ty, tw, th, 14.0, rgba(220.0, 230.0, 255.0, 0.25), 1.2);
        for (qx, qy, dx, dy) in [
            (tx - 10.0, ty - 10.0, 1.0, 1.0),
            (tx + tw + 10.0, ty - 10.0, -1.0, 1.0),
            (tx - 10.0, ty + th + 10.0, 1.0, -1.0),
            (tx + tw + 10.0, ty + th + 10.0, -1.0, -1.0),
        ] {
            p.line(
                qx + dx * 24.0,
                qy,
                qx,
                qy,
                rgba(190.0, 205.0, 255.0, 0.45),
                2.0,
            );
            p.line(
                qx,
                qy,
                qx,
                qy + dy * 24.0,
                rgba(190.0, 205.0, 255.0, 0.45),
                2.0,
            );
        }

        // pointer push cue
        if let Some((_, _, inside)) = Self::to_sim(input.x, input.y, w, h) {
            if input.inside && inside {
                let pulse = 0.5 + 0.5 * (_time * 5.0).sin();
                p.glow(input.x, input.y, 36.0, rgba(255.0, 180.0, 130.0, 0.13));
                p.stroke_circle(
                    input.x,
                    input.y,
                    20.0 + 3.0 * pulse,
                    rgba(255.0, 222.0, 190.0, 0.58),
                    1.3,
                );
            }
        }

        // annotations
        let narrow = w < 600.0;
        p.text_tracked(
            if narrow {
                "MPM LITE · LINEAR APIC · ROTATION-FREE STRETCH"
            } else {
                "MPM LITE  ·  LINEAR APIC  ·  UNLOAD → INTEGRATE → LOAD  ·  ROTATION-FREE STRESS"
            },
            tx - 10.0,
            ty - 34.0,
            Face::Mono,
            if narrow { 7.2 } else { 8.1 },
            rgba(218.0, 226.0, 255.0, 0.56),
            "left",
            if narrow { 1.1 } else { 1.5 },
        );
        p.text(
            &format!("F max|J−1| {:.2}", self.peak_j),
            tx + tw + 10.0,
            ty - 34.0,
            Face::MonoMed,
            if narrow { 7.6 } else { 8.8 },
            rgba(255.0, 212.0, 160.0, 0.86),
            "right",
        );
        let by = ty + th + 34.0;
        p.text_tracked(
            "DRAG TO SHOVE THE JELLY   ·   SLAM APPLIES A HAMMER IMPULSE",
            tx + 2.0,
            by,
            Face::Mono,
            7.4,
            ca(IVORY, 0.42),
            "left",
            1.3,
        );
        p.text(
            &format!(
                "YIELD {:>3.0}%  ·  {} SUBSTEPS",
                self.yield_frac * 100.0,
                SUBSTEPS
            ),
            tx + tw,
            by,
            Face::Mono,
            8.0,
            rgba(205.0, 222.0, 255.0, 0.55),
            "right",
        );
        p.text_tracked(
            "FENG ET AL.  ·  MPM LITE  ·  SIGGRAPH 2026  ·  ARXIV:2602.07853",
            tx,
            h - 34.0,
            Face::Mono,
            if narrow { 6.6 } else { 7.6 },
            rgba(190.0, 205.0, 255.0, 0.32),
            "left",
            1.2,
        );
    }

    pub fn telemetry(&self) -> Vec<Metric> {
        vec![
            Metric::new(
                "Particles",
                format!("{} × {}", NP, SUBSTEPS),
                "particles × substeps",
            ),
            Metric::new("Mean speed", format!("{:.2}", self.mean_speed), "u/s"),
            Metric::new("Volume error", format!("{:.3}", self.peak_j), "|J − 1|"),
            Metric::new(
                "Plastic yield",
                format!("{:.0}", self.yield_frac * 100.0),
                "% particles",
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
    fn mpm_stays_finite_and_yields_when_soft() {
        let idle = Input::default();
        let mut s = MpmLite::new();
        for _ in 0..150 {
            s.step(1.0 / 60.0, &idle, 800.0, 600.0);
            assert!(s.px.iter().all(|v| v.is_finite()) && s.py.iter().all(|v| v.is_finite()));
            assert!(s.vx.iter().all(|v| v.is_finite()) && s.vy.iter().all(|v| v.is_finite()));
            assert!(s.f.iter().all(|f| f.iter().all(|v| v.is_finite())));
            assert!(s.mean_speed < 10.0, "mpm exploded: {}", s.mean_speed);
        }
        for k in 0..NP {
            assert!(s.px[k] > 0.0 && s.px[k] < W_DOM, "particle left tank");
            assert!(s.py[k] > 0.0 && s.py[k] < H_DOM, "particle fell out");
        }
        assert!(s.peak_j < 2.0 && s.peak_j.is_finite());
        // soft clay: low yield threshold should accumulate plastic deformation
        let mut clay = MpmLite::new();
        clay.set_param("yield", 0.08, 800.0, 600.0);
        clay.set_param("stiff", 0.4, 800.0, 600.0);
        clay.action("slam");
        for _ in 0..150 {
            clay.step(1.0 / 60.0, &idle, 800.0, 600.0);
        }
        assert!(
            clay.yield_frac > 0.05,
            "soft clay never yielded: {}",
            clay.yield_frac
        );
        clay.pack_field();
        assert_eq!(clay.rgba.len(), FW * FH * 4);
        assert!(clay.scope_values().len() == 2);
    }
}
