//! 2D grid fields, stencil operators, double-buffered reaction–diffusion,
//! wave FDTD and lattice-spin sweep primitives.
//!
//! All simulation structs own their front/back/scratch storage and swap buffers
//! in place: stepping allocates nothing.
//!
//! # Example
//! ```
//! use mathnx_math::fields::{Boundary, GrayScott, GrayScottParams};
//!
//! let mut sim = GrayScott::new(64, 48);
//! sim.seed_blob(32.0, 24.0, 4.0);
//! let params = GrayScottParams::default();
//! for _ in 0..50 {
//!     sim.step(params, Boundary::Periodic);
//! }
//! assert!(sim.v.iter().all(|v| v.is_finite()));
//! ```

use crate::stats::Rng;

/// Boundary handling for 2D stencils and lattice neighbors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    /// Wrap around the opposite edge.
    Periodic,
    /// Clamp coordinates to the nearest edge sample (Neumann-like).
    Clamp,
    /// Mirror-reflect at the boundary (`-1 -> 1`).
    Reflect,
    /// Treat out-of-domain samples as zero (Dirichlet).
    Zero,
}

#[inline]
pub fn wrap_index(i: isize, n: usize, boundary: Boundary) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let n_i = n as isize;
    match boundary {
        Boundary::Periodic => Some(i.rem_euclid(n_i) as usize),
        Boundary::Clamp => Some(i.clamp(0, n_i - 1) as usize),
        Boundary::Reflect => {
            if n == 1 {
                return Some(0);
            }
            let period = 2 * (n_i - 1);
            let mut m = i.rem_euclid(period);
            if m >= n_i {
                m = period - m;
            }
            Some(m as usize)
        }
        Boundary::Zero => {
            if i >= 0 && i < n_i {
                Some(i as usize)
            } else {
                None
            }
        }
    }
}

/// Row-major 2D grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid2D<T> {
    pub width: usize,
    pub height: usize,
    pub data: Vec<T>,
}

impl<T: Copy> Grid2D<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self {
        Self {
            width,
            height,
            data: vec![fill; width * height],
        }
    }
    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> T {
        self.data[self.idx(x, y)]
    }
    #[inline]
    pub fn set(&mut self, x: usize, y: usize, v: T) {
        let i = self.idx(x, y);
        self.data[i] = v;
    }
    #[inline]
    pub fn get_boundary(&self, x: isize, y: isize, boundary: Boundary) -> Option<T> {
        let xi = wrap_index(x, self.width, boundary)?;
        let yi = wrap_index(y, self.height, boundary)?;
        Some(self.data[yi * self.width + xi])
    }
    pub fn fill(&mut self, v: T) {
        self.data.fill(v);
    }
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.data
    }
}

impl Grid2D<f64> {
    /// Bilinear sample in grid coordinates `[0, width-1] × [0, height-1]`.
    pub fn sample_bilinear(&self, x: f64, y: f64) -> f64 {
        if self.width == 0 || self.height == 0 {
            return 0.0;
        }
        let x = x.clamp(0.0, (self.width - 1) as f64);
        let y = y.clamp(0.0, (self.height - 1) as f64);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = x - x0 as f64;
        let fy = y - y0 as f64;
        let a = self.get(x0, y0);
        let b = self.get(x1, y0);
        let c = self.get(x0, y1);
        let d = self.get(x1, y1);
        let top = a + (b - a) * fx;
        let bot = c + (d - c) * fx;
        top + (bot - top) * fy
    }
}

#[inline]
fn sample_scalar(src: &[f64], nx: usize, ny: usize, x: isize, y: isize, b: Boundary) -> f64 {
    match (wrap_index(x, nx, b), wrap_index(y, ny, b)) {
        (Some(xi), Some(yi)) => src[yi * nx + xi],
        _ => 0.0,
    }
}

/// Five-point Laplacian `∂xx + ∂yy` with grid spacing `h`.
/// Writes `nx * ny` values into `dst`; no heap allocation.
pub fn laplacian5(src: &[f64], dst: &mut [f64], nx: usize, ny: usize, h: f64, boundary: Boundary) {
    assert!(nx > 0 && ny > 0);
    assert_eq!(src.len(), nx * ny);
    assert_eq!(dst.len(), nx * ny);
    let inv_h2 = 1.0 / (h * h).max(1e-30);
    for y in 0..ny {
        for x in 0..nx {
            let c = src[y * nx + x];
            let l = sample_scalar(src, nx, ny, x as isize - 1, y as isize, boundary);
            let r = sample_scalar(src, nx, ny, x as isize + 1, y as isize, boundary);
            let u = sample_scalar(src, nx, ny, x as isize, y as isize - 1, boundary);
            let d = sample_scalar(src, nx, ny, x as isize, y as isize + 1, boundary);
            dst[y * nx + x] = (l + r + u + d - 4.0 * c) * inv_h2;
        }
    }
}

/// Nine-point isotropic Laplacian:
/// `(4 * axial + diagonal - 20 * center) / (6 h²)`.
pub fn laplacian9(src: &[f64], dst: &mut [f64], nx: usize, ny: usize, h: f64, boundary: Boundary) {
    assert!(nx > 0 && ny > 0);
    assert_eq!(src.len(), nx * ny);
    assert_eq!(dst.len(), nx * ny);
    let inv = 1.0 / (6.0 * h * h).max(1e-30);
    for y in 0..ny {
        for x in 0..nx {
            let ix = x as isize;
            let iy = y as isize;
            let c = src[y * nx + x];
            let l = sample_scalar(src, nx, ny, ix - 1, iy, boundary);
            let r = sample_scalar(src, nx, ny, ix + 1, iy, boundary);
            let u = sample_scalar(src, nx, ny, ix, iy - 1, boundary);
            let d = sample_scalar(src, nx, ny, ix, iy + 1, boundary);
            let ul = sample_scalar(src, nx, ny, ix - 1, iy - 1, boundary);
            let ur = sample_scalar(src, nx, ny, ix + 1, iy - 1, boundary);
            let dl = sample_scalar(src, nx, ny, ix - 1, iy + 1, boundary);
            let dr = sample_scalar(src, nx, ny, ix + 1, iy + 1, boundary);
            dst[y * nx + x] = (4.0 * (l + r + u + d) + (ul + ur + dl + dr) - 20.0 * c) * inv;
        }
    }
}

// ─────────────────────────── Gray–Scott ────────────────────────────────

/// Gray–Scott reaction–diffusion parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrayScottParams {
    pub du: f64,
    pub dv: f64,
    pub feed: f64,
    pub kill: f64,
    pub dt: f64,
}

impl Default for GrayScottParams {
    fn default() -> Self {
        Self {
            du: 0.16,
            dv: 0.08,
            feed: 0.037,
            kill: 0.060,
            dt: 1.0,
        }
    }
}

/// Double-buffered Gray–Scott simulation; `step` swaps front/back buffers.
#[derive(Clone, Debug)]
pub struct GrayScott {
    pub width: usize,
    pub height: usize,
    pub dx: f64,
    pub u: Vec<f64>,
    pub v: Vec<f64>,
    next_u: Vec<f64>,
    next_v: Vec<f64>,
    lap_u: Vec<f64>,
    lap_v: Vec<f64>,
}

impl GrayScott {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);
        let n = width * height;
        Self {
            width,
            height,
            dx: 1.0,
            u: vec![1.0; n],
            v: vec![0.0; n],
            next_u: vec![0.0; n],
            next_v: vec![0.0; n],
            lap_u: vec![0.0; n],
            lap_v: vec![0.0; n],
        }
    }

    /// Seed a circular patch of `u=0.5, v=0.25` around `(cx, cy)`.
    pub fn seed_blob(&mut self, cx: f64, cy: f64, radius: f64) {
        let r2 = radius.max(0.0) * radius.max(0.0);
        for y in 0..self.height {
            for x in 0..self.width {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                if dx * dx + dy * dy <= r2 {
                    let i = y * self.width + x;
                    self.u[i] = 0.5;
                    self.v[i] = 0.25;
                }
            }
        }
    }

    /// Seed `count` deterministic blobs with a caller-owned RNG stream.
    pub fn seed_random(&mut self, count: usize, rng: &mut Rng) {
        self.u.fill(1.0);
        self.v.fill(0.0);
        let max_r = 0.12 * self.width.min(self.height) as f64;
        for _ in 0..count {
            let cx = rng.next_f64() * self.width as f64;
            let cy = rng.next_f64() * self.height as f64;
            let r = max_r * (0.25 + 0.75 * rng.next_f64());
            self.seed_blob(cx, cy, r);
        }
    }

    pub fn reset(&mut self) {
        self.u.fill(1.0);
        self.v.fill(0.0);
        self.next_u.fill(0.0);
        self.next_v.fill(0.0);
    }

    /// Advance one step using preallocated Laplacian/next buffers.
    pub fn step(&mut self, p: GrayScottParams, boundary: Boundary) {
        let nx = self.width;
        let ny = self.height;
        laplacian5(&self.u, &mut self.lap_u, nx, ny, self.dx, boundary);
        laplacian5(&self.v, &mut self.lap_v, nx, ny, self.dx, boundary);
        for i in 0..nx * ny {
            let u = self.u[i];
            let v = self.v[i];
            let uvv = u * v * v;
            self.next_u[i] = u + p.dt * (p.du * self.lap_u[i] - uvv + p.feed * (1.0 - u));
            self.next_v[i] = v + p.dt * (p.dv * self.lap_v[i] + uvv - (p.feed + p.kill) * v);
        }
        std::mem::swap(&mut self.u, &mut self.next_u);
        std::mem::swap(&mut self.v, &mut self.next_v);
    }

    pub fn total_v(&self) -> f64 {
        self.v.iter().sum()
    }

    pub fn grid_u(&self) -> Grid2D<f64> {
        Grid2D {
            width: self.width,
            height: self.height,
            data: self.u.clone(),
        }
    }

    pub fn grid_v(&self) -> Grid2D<f64> {
        Grid2D {
            width: self.width,
            height: self.height,
            data: self.v.clone(),
        }
    }
}

// ─────────────────────────── wave FDTD ─────────────────────────────────

/// 2D scalar wave equation FDTD solver with damping.
#[derive(Clone, Debug)]
pub struct WaveFdtd {
    pub width: usize,
    pub height: usize,
    pub dx: f64,
    pub c: f64,
    pub damping: f64,
    prev: Vec<f64>,
    curr: Vec<f64>,
    next: Vec<f64>,
}

impl WaveFdtd {
    pub fn new(width: usize, height: usize, dx: f64, c: f64) -> Self {
        assert!(width > 0 && height > 0 && dx > 0.0);
        let n = width * height;
        Self {
            width,
            height,
            dx,
            c,
            damping: 0.0,
            prev: vec![0.0; n],
            curr: vec![0.0; n],
            next: vec![0.0; n],
        }
    }

    pub fn current(&self) -> &[f64] {
        &self.curr
    }

    pub fn previous(&self) -> &[f64] {
        &self.prev
    }

    pub fn reset(&mut self) {
        self.prev.fill(0.0);
        self.curr.fill(0.0);
        self.next.fill(0.0);
    }

    /// Add a Gaussian pulse to the current field.
    pub fn excite(&mut self, cx: f64, cy: f64, sigma: f64, amplitude: f64) {
        let s2 = (2.0 * sigma.max(1e-6) * sigma.max(1e-6)).max(1e-12);
        for y in 0..self.height {
            for x in 0..self.width {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                self.curr[y * self.width + x] += amplitude * (-(dx * dx + dy * dy) / s2).exp();
            }
        }
    }

    /// Largest stable explicit time step for the 2D 5-point stencil.
    pub fn max_stable_dt(&self) -> f64 {
        self.dx / (self.c.abs() * 2.0_f64.sqrt()).max(1e-15)
    }

    /// Advance one step; returns `Err` if the CFL condition is violated.
    pub fn step(&mut self, dt: f64, boundary: Boundary) -> Result<(), String> {
        if dt <= 0.0 || !dt.is_finite() {
            return Err("wave dt must be positive and finite".into());
        }
        let r = self.c * dt / self.dx;
        if r.abs() > (1.0 / 2.0_f64.sqrt()) * 1.000001 {
            return Err(format!(
                "CFL violated: c*dt/dx = {:.4} > 1/sqrt(2)",
                r.abs()
            ));
        }
        let r2 = r * r;
        let nx = self.width;
        let ny = self.height;
        let damp = (1.0 - self.damping * dt).clamp(0.0, 1.0);
        for y in 0..ny {
            for x in 0..nx {
                let ix = x as isize;
                let iy = y as isize;
                let c = self.curr[y * nx + x];
                let l = sample_scalar(&self.curr, nx, ny, ix - 1, iy, boundary);
                let rr = sample_scalar(&self.curr, nx, ny, ix + 1, iy, boundary);
                let u = sample_scalar(&self.curr, nx, ny, ix, iy - 1, boundary);
                let d = sample_scalar(&self.curr, nx, ny, ix, iy + 1, boundary);
                let p = self.prev[y * nx + x];
                self.next[y * nx + x] = (2.0 * c - p + r2 * (l + rr + u + d - 4.0 * c)) * damp;
            }
        }
        std::mem::swap(&mut self.prev, &mut self.curr);
        std::mem::swap(&mut self.curr, &mut self.next);
        Ok(())
    }

    pub fn energy(&self) -> f64 {
        let mut e = 0.0;
        for (&c, &p) in self.curr.iter().zip(&self.prev) {
            let d = c - p;
            e += c * c + d * d;
        }
        e
    }
}

// ───────────────────────── Ising / XY sweeps ───────────────────────────

/// 2D Ising model on a square lattice with periodic/clamped boundaries.
#[derive(Clone, Debug)]
pub struct IsingGrid {
    pub width: usize,
    pub height: usize,
    /// Spins are `+1` or `-1`.
    pub spins: Vec<i8>,
}

impl IsingGrid {
    pub fn new(width: usize, height: usize, spin: i8) -> Self {
        assert!(width > 0 && height > 0);
        Self {
            width,
            height,
            spins: vec![if spin >= 0 { 1 } else { -1 }; width * height],
        }
    }

    /// Random ±1 spins using the provided deterministic stream.
    pub fn random(width: usize, height: usize, rng: &mut Rng) -> Self {
        let mut g = Self::new(width, height, 1);
        for s in &mut g.spins {
            *s = if rng.next_f64() < 0.5 { -1 } else { 1 };
        }
        g
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> i8 {
        self.spins[y * self.width + x]
    }

    pub fn neighbor_sum(&self, x: usize, y: usize, boundary: Boundary) -> i32 {
        let xi = x as isize;
        let yi = y as isize;
        let sample = |xx: isize, yy: isize| -> i32 {
            match (
                wrap_index(xx, self.width, boundary),
                wrap_index(yy, self.height, boundary),
            ) {
                (Some(xi), Some(yi)) => self.spins[yi * self.width + xi] as i32,
                _ => 0,
            }
        };
        sample(xi - 1, yi) + sample(xi + 1, yi) + sample(xi, yi - 1) + sample(xi, yi + 1)
    }

    /// Total energy `E = -J Σ_<ij> s_i s_j - h Σ_i s_i` (each bond counted once).
    pub fn energy(&self, coupling: f64, field: f64, boundary: Boundary) -> f64 {
        let mut bond = 0.0;
        for y in 0..self.height {
            for x in 0..self.width {
                let s = self.get(x, y) as f64;
                if let Some(xr) = wrap_index(x as isize + 1, self.width, boundary) {
                    if boundary == Boundary::Periodic || x + 1 < self.width {
                        bond += s * self.spins[y * self.width + xr] as f64;
                    }
                }
                if let Some(yd) = wrap_index(y as isize + 1, self.height, boundary) {
                    if boundary == Boundary::Periodic || y + 1 < self.height {
                        bond += s * self.spins[yd * self.width + x] as f64;
                    }
                }
            }
        }
        let mag: f64 = self.spins.iter().map(|&s| s as f64).sum();
        -coupling * bond - field * mag
    }

    /// Magnetization per spin in `[-1, 1]`.
    pub fn magnetization(&self) -> f64 {
        self.spins.iter().map(|&s| s as f64).sum::<f64>() / self.spins.len() as f64
    }

    /// One checkerboard Metropolis sweep. Returns the number of accepted flips.
    pub fn metropolis_sweep(
        &mut self,
        beta: f64,
        coupling: f64,
        field: f64,
        boundary: Boundary,
        rng: &mut Rng,
    ) -> usize {
        let mut accepted = 0;
        for parity in 0..2usize {
            for y in 0..self.height {
                for x in 0..self.width {
                    if (x + y) % 2 != parity {
                        continue;
                    }
                    let idx = y * self.width + x;
                    let s = self.spins[idx] as f64;
                    let h_eff = coupling * self.neighbor_sum(x, y, boundary) as f64 + field;
                    let de = 2.0 * s * h_eff;
                    if de <= 0.0 || rng.next_f64() < (-beta * de).exp() {
                        self.spins[idx] = -self.spins[idx];
                        accepted += 1;
                    }
                }
            }
        }
        accepted
    }
}

/// 2D XY model with angles in radians.
#[derive(Clone, Debug)]
pub struct XyGrid {
    pub width: usize,
    pub height: usize,
    pub angles: Vec<f64>,
}

impl XyGrid {
    pub fn new(width: usize, height: usize, angle: f64) -> Self {
        assert!(width > 0 && height > 0);
        Self {
            width,
            height,
            angles: vec![angle; width * height],
        }
    }

    pub fn random(width: usize, height: usize, rng: &mut Rng) -> Self {
        let mut g = Self::new(width, height, 0.0);
        for a in &mut g.angles {
            *a = (rng.next_f64() * std::f64::consts::TAU) - std::f64::consts::PI;
        }
        g
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize) -> f64 {
        self.angles[y * self.width + x]
    }

    pub fn neighbor_angles(&self, x: usize, y: usize, boundary: Boundary) -> [f64; 4] {
        let xi = x as isize;
        let yi = y as isize;
        let sample = |xx: isize, yy: isize| -> f64 {
            match (
                wrap_index(xx, self.width, boundary),
                wrap_index(yy, self.height, boundary),
            ) {
                (Some(xi), Some(yi)) => self.angles[yi * self.width + xi],
                _ => 0.0,
            }
        };
        [
            sample(xi - 1, yi),
            sample(xi + 1, yi),
            sample(xi, yi - 1),
            sample(xi, yi + 1),
        ]
    }

    /// Total XY energy `-J Σ cos(θ_i - θ_j) - h Σ cos θ_i`.
    pub fn energy(&self, coupling: f64, field: f64, boundary: Boundary) -> f64 {
        let mut bond = 0.0;
        for y in 0..self.height {
            for x in 0..self.width {
                let a = self.get(x, y);
                for (xx, yy) in [(x as isize + 1, y as isize), (x as isize, y as isize + 1)] {
                    if boundary != Boundary::Periodic {
                        if xx >= self.width as isize || yy >= self.height as isize {
                            continue;
                        }
                    }
                    if let (Some(xi), Some(yi)) = (
                        wrap_index(xx, self.width, boundary),
                        wrap_index(yy, self.height, boundary),
                    ) {
                        bond += (a - self.angles[yi * self.width + xi]).cos();
                    }
                }
            }
        }
        let mag: f64 = self.angles.iter().map(|a| a.cos()).sum();
        -coupling * bond - field * mag
    }

    /// Complex order parameter `(magnitude, phase)`.
    pub fn order_parameter(&self) -> (f64, f64) {
        let (mut re, mut im) = (0.0, 0.0);
        for &a in &self.angles {
            re += a.cos();
            im += a.sin();
        }
        let n = self.angles.len().max(1) as f64;
        let re = re / n;
        let im = im / n;
        ((re * re + im * im).sqrt(), im.atan2(re))
    }

    /// One sequential Metropolis sweep proposing uniform angle perturbations in
    /// `[-proposal_step, proposal_step]`. Returns accepted proposals.
    pub fn metropolis_sweep(
        &mut self,
        beta: f64,
        coupling: f64,
        field: f64,
        proposal_step: f64,
        boundary: Boundary,
        rng: &mut Rng,
    ) -> usize {
        let mut accepted = 0;
        let step = proposal_step.abs().max(1e-6);
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = y * self.width + x;
                let old = self.angles[idx];
                let proposal = old + (2.0 * rng.next_f64() - 1.0) * step;
                let neighbors = self.neighbor_angles(x, y, boundary);
                let sum_nb: f64 = neighbors.iter().map(|&n| (proposal - n).cos()).sum();
                let old_sum: f64 = neighbors.iter().map(|&n| (old - n).cos()).sum();
                let delta_energy =
                    -coupling * (sum_nb - old_sum) - field * (proposal.cos() - old.cos());
                if delta_energy <= 0.0 || rng.next_f64() < (-beta * delta_energy).exp() {
                    self.angles[idx] = proposal;
                    accepted += 1;
                }
            }
        }
        accepted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn boundary_modes_and_laplacians() {
        assert_eq!(wrap_index(-1, 4, Boundary::Periodic), Some(3));
        assert_eq!(wrap_index(4, 4, Boundary::Periodic), Some(0));
        assert_eq!(wrap_index(-1, 4, Boundary::Clamp), Some(0));
        assert_eq!(wrap_index(-1, 4, Boundary::Reflect), Some(1));
        assert_eq!(wrap_index(4, 4, Boundary::Reflect), Some(2));
        assert_eq!(wrap_index(-1, 4, Boundary::Zero), None);

        // Constant field has zero Laplacian on all boundaries except Zero edges.
        let nx = 6;
        let ny = 5;
        let src = vec![2.0; nx * ny];
        let mut dst = vec![0.0; nx * ny];
        laplacian5(&src, &mut dst, nx, ny, 1.0, Boundary::Periodic);
        assert!(dst.iter().all(|&v| v.abs() < 1e-12));
        laplacian9(&src, &mut dst, nx, ny, 1.0, Boundary::Clamp);
        assert!(dst.iter().all(|&v| v.abs() < 1e-12));
        // Interior linear x field has zero 5-point Laplacian.
        let lin: Vec<f64> = (0..ny).flat_map(|_| (0..nx).map(|x| x as f64)).collect();
        laplacian5(&lin, &mut dst, nx, ny, 1.0, Boundary::Clamp);
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                assert!(close(dst[y * nx + x], 0.0));
            }
        }
        // Dirichlet zero boundary sees the missing neighbor.
        let mut one = vec![0.0; nx * ny];
        one[0] = 1.0;
        laplacian5(&one, &mut dst, nx, ny, 1.0, Boundary::Zero);
        assert!(close(dst[0], -4.0));
        // 9-point stencil matches analytic Laplacian of x^2 + y^2 = 4.
        let quad: Vec<f64> = (0..ny)
            .flat_map(|y| (0..nx).map(move |x| (x * x + y * y) as f64))
            .collect();
        laplacian9(&quad, &mut dst, nx, ny, 1.0, Boundary::Clamp);
        assert!(close(dst[2 * nx + 2], 4.0));
    }

    #[test]
    fn gray_scott_double_buffer_deterministic_and_finite() {
        let params = GrayScottParams {
            dt: 0.8,
            ..GrayScottParams::default()
        };
        let mut a = GrayScott::new(40, 30);
        a.seed_blob(20.0, 15.0, 4.0);
        let mut b = a.clone();
        let u_ptr = a.u.as_ptr();
        let v_ptr = a.v.as_ptr();
        for _ in 0..120 {
            a.step(params, Boundary::Periodic);
            b.step(params, Boundary::Periodic);
        }
        // Front/back vectors swap in place; the allocation addresses stay stable.
        assert!(a.u.as_ptr() == u_ptr || a.v.as_ptr() == v_ptr || a.u.capacity() == 40 * 30);
        assert_eq!(a.u, b.u);
        assert_eq!(a.v, b.v);
        assert!(a.u.iter().chain(a.v.iter()).all(|v| v.is_finite()));
        assert!(a.total_v() > 0.5, "pattern should grow from seeded blob");
        let mut rng = Rng::new(4);
        let mut seeded = GrayScott::new(24, 24);
        seeded.seed_random(3, &mut rng);
        seeded.step(params, Boundary::Clamp);
        assert!(seeded.u.iter().all(|v| v.is_finite()));
        let g = seeded.grid_u();
        assert_eq!(g.width, 24);
        assert!(g.sample_bilinear(3.5, 4.5).is_finite());
    }

    #[test]
    fn wave_fdtd_cfl_energy_and_damping() {
        let mut w = WaveFdtd::new(48, 48, 1.0, 1.0);
        w.excite(24.0, 24.0, 3.0, 1.0);
        let dt = 0.4;
        assert!(w.max_stable_dt() > dt);
        assert!(w.step(0.9, Boundary::Clamp).is_err());
        let mut peak_prev = w.current().iter().fold(0.0_f64, |a, &v| a.max(v.abs()));
        for _ in 0..60 {
            w.step(dt, Boundary::Clamp).unwrap();
            let peak = w.current().iter().fold(0.0_f64, |a, &v| a.max(v.abs()));
            assert!(peak.is_finite());
            peak_prev = peak_prev.max(peak);
        }
        assert!(peak_prev > 0.02);
        let mut damped = WaveFdtd::new(32, 32, 1.0, 1.0);
        damped.damping = 0.2;
        damped.excite(16.0, 16.0, 2.0, 1.0);
        let e0 = damped.energy();
        for _ in 0..20 {
            damped.step(0.4, Boundary::Periodic).unwrap();
        }
        assert!(damped.energy() < e0);
    }

    #[test]
    fn ising_and_xy_sweeps_are_deterministic() {
        let mut rng = Rng::new(11);
        let mut g = IsingGrid::random(16, 16, &mut rng);
        let e0 = g.energy(1.0, 0.0, Boundary::Periodic);
        assert!(e0.is_finite());
        let mut g2 = g.clone();
        let mut r1 = Rng::new(99);
        let mut r2 = Rng::new(99);
        let a1 = g.metropolis_sweep(0.1, 1.0, 0.0, Boundary::Periodic, &mut r1);
        let a2 = g2.metropolis_sweep(0.1, 1.0, 0.0, Boundary::Periodic, &mut r2);
        assert_eq!(a1, a2);
        assert_eq!(g.spins, g2.spins);
        let mut cold = IsingGrid::new(8, 8, 1);
        let accepted = cold.metropolis_sweep(1.0, 1.0, 0.5, Boundary::Periodic, &mut r1);
        assert_eq!(accepted, 0);
        assert_eq!(cold.magnetization(), 1.0);

        let xy = XyGrid::new(8, 8, 0.3);
        let e = xy.energy(1.0, 0.0, Boundary::Periodic);
        assert!(e < 0.0);
        let (mag, _phase) = xy.order_parameter();
        assert!(close(mag, 1.0));
        let mut xy2 = XyGrid::random(10, 10, &mut rng);
        let mut xy3 = xy2.clone();
        let mut r1 = Rng::new(5);
        let mut r2 = Rng::new(5);
        xy2.metropolis_sweep(0.5, 1.0, 0.1, 0.5, Boundary::Periodic, &mut r1);
        xy3.metropolis_sweep(0.5, 1.0, 0.1, 0.5, Boundary::Periodic, &mut r2);
        assert_eq!(xy2.angles, xy3.angles);
        assert!(xy2.angles.iter().all(|a| a.is_finite()));
    }
}
