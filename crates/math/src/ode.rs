//! Ordinary differential equation integrators and deterministic SDE stepping.
//!
//! All steppers reuse caller-owned scratch buffers so integrating a state of
//! fixed dimension performs **zero heap allocations per step**.
//!
//! * [`rk4_step`] — classic fourth-order Runge–Kutta
//! * [`Dopri5`] — adaptive Dormand–Prince 5(4) with FSAL error estimate
//! * [`Verlet`] — symplectic velocity Verlet for separable Hamiltonian systems
//! * [`EulerMaruyama`] — seeded stochastic Euler–Maruyama step
//! * [`substeps`] — split a large `dt` into bounded substeps
//!
//! # Example
//! ```
//! use mathnx_math::ode::{rk4_step, OdeScratch};
//!
//! // y' = -y
//! let mut rhs = |_t: f64, y: &[f64], out: &mut [f64]| out[0] = -y[0];
//! let mut y = [1.0_f64];
//! let mut scratch = OdeScratch::new(1);
//! for _ in 0..100 {
//!     let mut next = [0.0_f64];
//!     rk4_step(&mut rhs, 0.0, &y, 0.01, &mut next, &mut scratch).unwrap();
//!     y = next;
//! }
//! assert!((y[0] - (-1.0_f64).exp()).abs() < 1e-6);
//! ```

use crate::stats::{Normal, Rng};

/// Reusable scratch buffers for [`rk4_step`] (and simple fixed-step loops).
#[derive(Clone, Debug, Default)]
pub struct OdeScratch {
    pub k1: Vec<f64>,
    pub k2: Vec<f64>,
    pub k3: Vec<f64>,
    pub k4: Vec<f64>,
    pub tmp: Vec<f64>,
}

impl OdeScratch {
    pub fn new(n: usize) -> Self {
        Self {
            k1: vec![0.0; n],
            k2: vec![0.0; n],
            k3: vec![0.0; n],
            k4: vec![0.0; n],
            tmp: vec![0.0; n],
        }
    }

    /// Ensure all buffers have at least `n` elements; keeps capacity.
    pub fn ensure(&mut self, n: usize) {
        for v in [
            &mut self.k1,
            &mut self.k2,
            &mut self.k3,
            &mut self.k4,
            &mut self.tmp,
        ] {
            if v.len() < n {
                v.resize(n, 0.0);
            }
        }
    }
}

fn check_state(y: &[f64], out: &[f64], scratch: &OdeScratch) -> Result<(), String> {
    let n = y.len();
    if n == 0 {
        return Err("state vector must not be empty".into());
    }
    if out.len() != n {
        return Err(format!("output length {} != state length {n}", out.len()));
    }
    if scratch.k1.len() < n || scratch.k2.len() < n || scratch.k3.len() < n {
        return Err(format!("ode scratch too small for dimension {n}"));
    }
    Ok(())
}

/// Perform one classical fourth-order Runge–Kutta step:
/// `out = y + dt/6 * (k1 + 2 k2 + 2 k3 + k4)`.
///
/// `rhs(t, y, out)` writes the derivative into `out`.  No heap allocation is
/// performed when `scratch` was created with at least `y.len()` capacity.
pub fn rk4_step<F>(
    rhs: &mut F,
    t: f64,
    y: &[f64],
    dt: f64,
    out: &mut [f64],
    scratch: &mut OdeScratch,
) -> Result<(), String>
where
    F: FnMut(f64, &[f64], &mut [f64]),
{
    scratch.ensure(y.len());
    check_state(y, out, scratch)?;
    let n = y.len();
    let k1 = &mut scratch.k1[..n];
    let k2 = &mut scratch.k2[..n];
    let k3 = &mut scratch.k3[..n];
    let k4 = &mut scratch.k4[..n];
    let tmp = &mut scratch.tmp[..n];
    rhs(t, y, k1);
    for i in 0..n {
        tmp[i] = y[i] + 0.5 * dt * k1[i];
    }
    rhs(t + 0.5 * dt, tmp, k2);
    for i in 0..n {
        tmp[i] = y[i] + 0.5 * dt * k2[i];
    }
    rhs(t + 0.5 * dt, tmp, k3);
    for i in 0..n {
        tmp[i] = y[i] + dt * k3[i];
    }
    rhs(t + dt, tmp, k4);
    for i in 0..n {
        out[i] = y[i] + dt * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    }
    Ok(())
}

/// Convenience fixed-step integrator (allocates the result once).
pub fn integrate_rk4<F>(
    rhs: &mut F,
    t0: f64,
    y0: &[f64],
    dt: f64,
    steps: usize,
) -> Result<Vec<f64>, String>
where
    F: FnMut(f64, &[f64], &mut [f64]),
{
    let mut y = y0.to_vec();
    let mut next = vec![0.0; y.len()];
    let mut scratch = OdeScratch::new(y.len());
    for i in 0..steps {
        rk4_step(rhs, t0 + i as f64 * dt, &y, dt, &mut next, &mut scratch)?;
        std::mem::swap(&mut y, &mut next);
    }
    Ok(y)
}

// ───────────────────────── adaptive Dormand–Prince ─────────────────────

/// Adaptive Dormand–Prince 5(4) controller.
#[derive(Clone, Copy, Debug)]
pub struct Dopri5 {
    pub rtol: f64,
    pub atol: f64,
    pub min_step: f64,
    pub max_step: f64,
    pub safety: f64,
}

impl Default for Dopri5 {
    fn default() -> Self {
        Self {
            rtol: 1e-6,
            atol: 1e-9,
            min_step: 1e-9,
            max_step: f64::INFINITY,
            safety: 0.9,
        }
    }
}

impl Dopri5 {
    pub fn new(rtol: f64, atol: f64) -> Self {
        Self {
            rtol: rtol.max(0.0),
            atol: atol.max(0.0),
            ..Self::default()
        }
    }

    /// One Dormand–Prince trial step.  Writes the fifth-order solution to
    /// `out` and returns the scaled error norm and the next step suggestion.
    pub fn step<F>(
        &self,
        rhs: &mut F,
        t: f64,
        y: &[f64],
        h: f64,
        out: &mut [f64],
        scratch: &mut DopriScratch,
    ) -> Result<DopriStep, String>
    where
        F: FnMut(f64, &[f64], &mut [f64]),
    {
        let n = y.len();
        if n == 0 || out.len() != n {
            return Err("invalid state/output length for Dormand–Prince".into());
        }
        scratch.ensure(n);
        let [k1, k2, k3, k4, k5, k6, k7] = &mut scratch.k;
        let k1 = &mut k1[..n];
        let k2 = &mut k2[..n];
        let k3 = &mut k3[..n];
        let k4 = &mut k4[..n];
        let k5 = &mut k5[..n];
        let k6 = &mut k6[..n];
        let k7 = &mut k7[..n];
        let tmp = &mut scratch.tmp[..n];

        rhs(t, y, k1);
        for i in 0..n {
            tmp[i] = y[i] + h * (0.2 * k1[i]);
        }
        rhs(t + 0.2 * h, tmp, k2);
        for i in 0..n {
            tmp[i] = y[i] + h * ((3.0 / 40.0) * k1[i] + (9.0 / 40.0) * k2[i]);
        }
        rhs(t + 0.3 * h, tmp, k3);
        for i in 0..n {
            tmp[i] =
                y[i] + h * ((44.0 / 45.0) * k1[i] - (56.0 / 15.0) * k2[i] + (32.0 / 9.0) * k3[i]);
        }
        rhs(t + 0.8 * h, tmp, k4);
        for i in 0..n {
            tmp[i] = y[i]
                + h * ((19372.0 / 6561.0) * k1[i] - (25360.0 / 2187.0) * k2[i]
                    + (64448.0 / 6561.0) * k3[i]
                    - (212.0 / 729.0) * k4[i]);
        }
        rhs(t + (8.0 / 9.0) * h, tmp, k5);
        for i in 0..n {
            tmp[i] = y[i]
                + h * ((9017.0 / 3168.0) * k1[i] - (355.0 / 33.0) * k2[i]
                    + (46732.0 / 5247.0) * k3[i]
                    + (49.0 / 176.0) * k4[i]
                    - (5103.0 / 18656.0) * k5[i]);
        }
        rhs(t + h, tmp, k6);
        for i in 0..n {
            out[i] = y[i]
                + h * ((35.0 / 384.0) * k1[i] + (500.0 / 1113.0) * k3[i] + (125.0 / 192.0) * k4[i]
                    - (2187.0 / 6784.0) * k5[i]
                    + (11.0 / 84.0) * k6[i]);
        }
        rhs(t + h, out, k7);

        // Error estimate b5 - b4.
        let mut err_sq = 0.0;
        for i in 0..n {
            let e = h
                * ((35.0 / 384.0 - 5179.0 / 57600.0) * k1[i]
                    + (500.0 / 1113.0 - 7571.0 / 16695.0) * k3[i]
                    + (125.0 / 192.0 - 393.0 / 640.0) * k4[i]
                    + (-2187.0 / 6784.0 + 92097.0 / 339200.0) * k5[i]
                    + (11.0 / 84.0 - 187.0 / 2100.0) * k6[i]
                    - (1.0 / 40.0) * k7[i]);
            let scale = self.atol + self.rtol * y[i].abs().max(out[i].abs());
            let r = if scale > 0.0 { e / scale } else { e.abs() };
            err_sq += r * r;
        }
        let error = (err_sq / n as f64).sqrt();
        let factor = if error == 0.0 {
            5.0
        } else {
            (self.safety * error.powf(-0.2)).clamp(0.2, 5.0)
        };
        Ok(DopriStep {
            h_used: h,
            h_next: h * factor,
            error,
            accepted: error <= 1.0,
        })
    }

    /// Integrate from `t0` to `t1`, writing the final state into `out`.
    pub fn integrate<F>(
        &self,
        rhs: &mut F,
        t0: f64,
        t1: f64,
        y0: &[f64],
        out: &mut [f64],
    ) -> Result<DopriReport, String>
    where
        F: FnMut(f64, &[f64], &mut [f64]),
    {
        let n = y0.len();
        if n == 0 || out.len() != n {
            return Err("invalid state/output length for integrate".into());
        }
        if t0 == t1 {
            out.copy_from_slice(y0);
            return Ok(DopriReport {
                steps_accepted: 0,
                steps_rejected: 0,
                evaluations: 0,
                h_last: 0.0,
            });
        }
        let dir = if t1 > t0 { 1.0 } else { -1.0 };
        let span = (t1 - t0).abs();
        let mut y = y0.to_vec();
        let mut scratch = DopriScratch::new(n);
        let mut trial_out = vec![0.0; n];
        let mut t = t0;
        let mut h = dir * (span / 8.0).min(self.max_step).max(self.min_step).min(span);
        let mut report = DopriReport::default();
        const MAX_STEPS: usize = 2_000_000;
        for _ in 0..MAX_STEPS {
            if (t1 - t).abs() <= 1e-14 * (1.0 + t1.abs()) {
                break;
            }
            let remaining = t1 - t;
            let mut trial = h;
            if (trial - remaining).abs() > 1e-15 && (trial.abs() > remaining.abs()) {
                trial = remaining;
            }
            if trial.abs() < self.min_step {
                trial = dir * self.min_step.min(remaining.abs());
            }
            let step = self.step(rhs, t, &y, trial, &mut trial_out, &mut scratch)?;
            report.evaluations += 7;
            if step.accepted {
                t += step.h_used;
                std::mem::swap(&mut y, &mut trial_out);
                report.steps_accepted += 1;
                report.h_last = step.h_used;
                h = dir * step.h_next.abs().clamp(self.min_step, self.max_step);
            } else {
                report.steps_rejected += 1;
                if trial.abs() <= self.min_step * 1.000001 {
                    // Accept the minimum step to make forward progress.
                    t += step.h_used;
                    std::mem::swap(&mut y, &mut trial_out);
                    report.steps_accepted += 1;
                    report.h_last = step.h_used;
                    h = dir * self.min_step;
                } else {
                    h = dir * step.h_next.abs().clamp(self.min_step, self.max_step);
                }
            }
            if (t - t1).abs() <= 1e-14 * (1.0 + t1.abs()) {
                break;
            }
        }
        out.copy_from_slice(&y);
        Ok(report)
    }
}

/// Result of a single adaptive trial step.
#[derive(Clone, Copy, Debug)]
pub struct DopriStep {
    pub h_used: f64,
    pub h_next: f64,
    pub error: f64,
    pub accepted: bool,
}

/// Integration summary.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DopriReport {
    pub steps_accepted: usize,
    pub steps_rejected: usize,
    pub evaluations: usize,
    pub h_last: f64,
}

/// Reusable Dormand–Prince stage buffers.
#[derive(Clone, Debug)]
pub struct DopriScratch {
    pub k: [Vec<f64>; 7],
    pub tmp: Vec<f64>,
    pub y_new: Vec<f64>,
}

impl DopriScratch {
    pub fn new(n: usize) -> Self {
        Self {
            k: std::array::from_fn(|_| vec![0.0; n]),
            tmp: vec![0.0; n],
            y_new: vec![0.0; n],
        }
    }
    pub fn ensure(&mut self, n: usize) {
        for buf in &mut self.k {
            if buf.len() < n {
                buf.resize(n, 0.0);
            }
        }
        if self.tmp.len() < n {
            self.tmp.resize(n, 0.0);
        }
        if self.y_new.len() < n {
            self.y_new.resize(n, 0.0);
        }
    }
}

impl Default for DopriScratch {
    fn default() -> Self {
        Self::new(0)
    }
}

// ─────────────────────────── symplectic Verlet ─────────────────────────

/// Reusable state for velocity Verlet.
#[derive(Clone, Debug, Default)]
pub struct Verlet {
    acc: Vec<f64>,
    next_acc: Vec<f64>,
    initialized: bool,
}

impl Verlet {
    pub fn new(n: usize) -> Self {
        Self {
            acc: vec![0.0; n],
            next_acc: vec![0.0; n],
            initialized: false,
        }
    }
    pub fn reset(&mut self) {
        self.initialized = false;
    }
    /// Advance `(q, v)` by `dt` using velocity Verlet; `accel(q, out)` writes
    /// acceleration `a(q)`.  Scratch storage is reused across steps.
    pub fn step<F>(&mut self, q: &mut [f64], v: &mut [f64], dt: f64, accel: &mut F)
    where
        F: FnMut(&[f64], &mut [f64]),
    {
        let n = q.len();
        if self.acc.len() < n {
            self.acc.resize(n, 0.0);
            self.next_acc.resize(n, 0.0);
        }
        if !self.initialized {
            accel(q, &mut self.acc[..n]);
            self.initialized = true;
        }
        for i in 0..n {
            v[i] += 0.5 * dt * self.acc[i];
            q[i] += dt * v[i];
        }
        accel(q, &mut self.next_acc[..n]);
        for i in 0..n {
            v[i] += 0.5 * dt * self.next_acc[i];
        }
        self.acc[..n].copy_from_slice(&self.next_acc[..n]);
    }
}

/// Convenience wrapper for [`Verlet::step`] when the caller owns the scratch.
pub fn verlet_step<F>(q: &mut [f64], v: &mut [f64], dt: f64, accel: &mut F, scratch: &mut Verlet)
where
    F: FnMut(&[f64], &mut [f64]),
{
    scratch.step(q, v, dt, accel);
}

// ──────────────────── stochastic Euler–Maruyama ───────────────────────

/// Reusable buffers for [`EulerMaruyama::step`].
#[derive(Clone, Debug)]
pub struct EulerMaruyama {
    drift: Vec<f64>,
    diffusion: Vec<f64>,
    normal: Normal,
}

impl EulerMaruyama {
    pub fn new(n: usize) -> Self {
        Self {
            drift: vec![0.0; n],
            diffusion: vec![0.0; n],
            normal: Normal::standard(),
        }
    }
    pub fn ensure(&mut self, n: usize) {
        if self.drift.len() < n {
            self.drift.resize(n, 0.0);
            self.diffusion.resize(n, 0.0);
        }
    }
    /// Euler–Maruyama update for `dY = drift(t,Y) dt + diffusion(t,Y) dW`.
    /// Uses a seeded Box–Muller normal increment; no allocations per step.
    pub fn step<D, G>(
        &mut self,
        y: &mut [f64],
        t: f64,
        dt: f64,
        drift: &mut D,
        diffusion: &mut G,
        rng: &mut Rng,
    ) where
        D: FnMut(f64, &[f64], &mut [f64]),
        G: FnMut(f64, &[f64], &mut [f64]),
    {
        let n = y.len();
        self.ensure(n);
        let drift_buf = &mut self.drift[..n];
        let diff_buf = &mut self.diffusion[..n];
        drift(t, y, drift_buf);
        diffusion(t, y, diff_buf);
        let sqrt_dt = dt.max(0.0).sqrt();
        for i in 0..n {
            let z = self.normal.sample(rng);
            y[i] += drift_buf[i] * dt + diff_buf[i] * sqrt_dt * z;
        }
    }
}

/// Free-function Euler–Maruyama step (requires caller scratch).
pub fn euler_maruyama_step<D, G>(
    y: &mut [f64],
    t: f64,
    dt: f64,
    drift: &mut D,
    diffusion: &mut G,
    rng: &mut Rng,
    scratch: &mut EulerMaruyama,
) where
    D: FnMut(f64, &[f64], &mut [f64]),
    G: FnMut(f64, &[f64], &mut [f64]),
{
    scratch.step(y, t, dt, drift, diffusion, rng);
}

// ───────────────────────────── substeps ────────────────────────────────

/// Number of equal substeps needed so each substep is at most `max_dt`.
pub fn substeps(dt: f64, max_dt: f64) -> usize {
    if dt <= 0.0 {
        return 0;
    }
    let max_dt = max_dt.abs().max(1e-12);
    (dt / max_dt).ceil().max(1.0) as usize
}

/// Advance a state from `t` by `dt` through bounded substeps.
pub fn for_each_substep(t: f64, dt: f64, max_dt: f64, mut f: impl FnMut(f64, f64)) {
    let n = substeps(dt, max_dt);
    if n == 0 {
        return;
    }
    let h = dt / n as f64;
    for i in 0..n {
        f(t + i as f64 * h, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn harmonic(t: f64, y: &[f64], out: &mut [f64]) {
        let _ = t;
        out[0] = y[1];
        out[1] = -y[0];
    }

    #[test]
    fn rk4_accuracy_and_zero_alloc_scratch() {
        let mut y = [0.0_f64, 1.0_f64];
        let mut next = [0.0_f64; 2];
        let mut scratch = OdeScratch::new(2);
        let cap_before: Vec<usize> = [
            &scratch.k1,
            &scratch.k2,
            &scratch.k3,
            &scratch.k4,
            &scratch.tmp,
        ]
        .iter()
        .map(|v| v.capacity())
        .collect();
        let dt = 0.01;
        for i in 0..1000 {
            rk4_step(
                &mut harmonic,
                i as f64 * dt,
                &y,
                dt,
                &mut next,
                &mut scratch,
            )
            .unwrap();
            y = next;
        }
        // Harmonic oscillator returns to initial state after 2π ~= 6.283 s.
        let t = 10.0_f64;
        let exact = [t.sin(), t.cos()];
        assert!((y[0] - exact[0]).abs() < 1e-6);
        assert!((y[1] - exact[1]).abs() < 1e-6);
        let cap_after: Vec<usize> = [
            &scratch.k1,
            &scratch.k2,
            &scratch.k3,
            &scratch.k4,
            &scratch.tmp,
        ]
        .iter()
        .map(|v| v.capacity())
        .collect();
        assert_eq!(cap_before, cap_after);
        assert_eq!(
            integrate_rk4(&mut harmonic, 0.0, &[0.0, 1.0], 0.01, 100)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn dormand_prince_adapts_to_tolerance() {
        let mut rhs = |_t: f64, y: &[f64], out: &mut [f64]| out[0] = -y[0];
        let mut out = [0.0_f64];
        let solver = Dopri5::new(1e-8, 1e-10);
        let report = solver
            .integrate(&mut rhs, 0.0, 2.0, &[1.0], &mut out)
            .unwrap();
        let exact = (-2.0_f64).exp();
        assert!((out[0] - exact).abs() < 1e-6, "got {} vs {exact}", out[0]);
        assert!(report.steps_accepted > 0);
        assert!(report.evaluations >= report.steps_accepted * 7);
        let mut scratch = DopriScratch::new(1);
        let mut step_out = [0.0];
        let st = solver
            .step(&mut rhs, 0.0, &[1.0], 0.1, &mut step_out, &mut scratch)
            .unwrap();
        assert!(st.error.is_finite() && st.accepted);
        assert!(st.h_next > 0.0);
    }

    #[test]
    fn verlet_conserves_energy_and_deterministic_maruyama() {
        let mut q = [1.0_f64];
        let mut v = [0.0_f64];
        let mut acc = |q: &[f64], out: &mut [f64]| out[0] = -q[0];
        let mut verlet = Verlet::new(1);
        let dt = 0.001;
        for _ in 0..5000 {
            verlet.step(&mut q, &mut v, dt, &mut acc);
        }
        let energy = 0.5 * (q[0] * q[0] + v[0] * v[0]);
        assert!((energy - 0.5).abs() < 1e-5, "energy drift {energy}");
        let mut q2 = [1.0];
        let mut v2 = [0.0];
        verlet.reset();
        let mut scratch = Verlet::new(1);
        for _ in 0..100 {
            verlet_step(&mut q2, &mut v2, dt, &mut acc, &mut scratch);
        }
        assert!(q2[0].is_finite());

        let mut y1 = [1.0_f64];
        let mut y2 = [1.0_f64];
        let mut drift = |_t: f64, y: &[f64], out: &mut [f64]| out[0] = -0.5 * y[0];
        let mut diff = |_t: f64, y: &[f64], out: &mut [f64]| out[0] = 0.2 * y[0];
        let mut rng1 = Rng::new(77);
        let mut rng2 = Rng::new(77);
        let mut em = EulerMaruyama::new(1);
        for _ in 0..100 {
            em.step(&mut y1, 0.0, 0.01, &mut drift, &mut diff, &mut rng1);
            em.step(&mut y2, 0.0, 0.01, &mut drift, &mut diff, &mut rng2);
        }
        assert_eq!(y1[0], y2[0]);
        assert!(y1[0].is_finite() && y1[0] > 0.0);
    }

    #[test]
    fn substeps_splitting() {
        assert_eq!(substeps(0.0, 0.1), 0);
        assert_eq!(substeps(0.25, 0.1), 3);
        assert_eq!(substeps(0.05, 0.1), 1);
        let steps = Cell::new(0usize);
        let sum = Cell::new(0.0_f64);
        for_each_substep(1.5, 1.0, 0.25, |t, h| {
            steps.set(steps.get() + 1);
            sum.set(sum.get() + t * 0.0 + h);
            let _ = t;
        });
        assert_eq!(steps.get(), 4);
        assert!((sum.get() - 1.0).abs() < 1e-12);
    }
}
