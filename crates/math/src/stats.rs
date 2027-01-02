//! Deterministic random streams, distributions, summaries, histograms, KDE,
//! least-squares fits and PCA.
//!
//! Every random helper takes an explicit [`Rng`] (or one of its streams) so
//! results are reproducible for a given seed and input.  Hot loops can reuse
//! scratch buffers: [`Histogram::fill`], [`kde_into`] and [`pca`] avoid hidden
//! global state.
//!
//! # Example
//! ```
//! use mathnx_math::stats::{Histogram, Normal, Rng, RngStreams};
//!
//! let mut streams = RngStreams::new(7, "demo");
//! let mut rng = streams.stream("noise");
//! let n = Normal::new(0.0, 1.0);
//! let sample: Vec<f64> = (0..1000).map(|_| n.sample(&mut rng)).collect();
//! let hist = Histogram::from_slice(&sample, 20);
//! assert_eq!(hist.counts.iter().sum::<usize>(), 1000);
//! ```

pub use crate::rng::{hash_seed, Rng};

/// Small compatibility RNG matching KINETICA's xorshift64 stream.
///
/// This keeps existing `next()/f()/range()/u32()/usize()` call sites working
/// while the canonical implementation lives in the math library.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct XorShift64(pub u64);

impl XorShift64 {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        if x == 0 {
            x = 0x9e37_79b9_7f4a_7c15;
        }
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    pub fn u32(&mut self) -> u32 {
        (self.next() >> 32) as u32
    }
    pub fn usize(&mut self, n: usize) -> usize {
        (self.next() % (n.max(1) as u64)) as usize
    }
}

/// Deterministic stream factory: independent labelled streams derived from a
/// master seed without sharing mutable state.
#[derive(Clone, Debug)]
pub struct RngStreams {
    seed: u64,
    root: String,
}

impl RngStreams {
    pub fn new(seed: u64, root: impl Into<String>) -> Self {
        Self {
            seed,
            root: root.into(),
        }
    }
    /// Derive a fresh `Rng` for `label`; calling twice yields the same stream.
    pub fn stream(&self, label: &str) -> Rng {
        let key = format!("{}:{}:{}", self.root, self.seed, label);
        Rng::new(hash_seed(&key))
    }
    /// Re-key the factory while keeping its root namespace.
    pub fn with_seed(&self, seed: u64) -> Self {
        Self::new(seed, self.root.clone())
    }
}

/// Derive a deterministic child stream from `seed` and a label.
pub fn derive_rng(seed: u64, label: &str) -> Rng {
    Rng::new(hash_seed(&format!("{seed}:{label}")))
}

// ───────────────────────────── summaries ───────────────────────────────

#[inline]
pub fn mean(data: &[f64]) -> f64 {
    if data.is_empty() {
        0.0
    } else {
        data.iter().sum::<f64>() / data.len() as f64
    }
}

/// Unbiased sample variance (`n - 1` denominator).
pub fn variance(data: &[f64]) -> f64 {
    if data.len() < 2 {
        return 0.0;
    }
    let m = mean(data);
    data.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (data.len() - 1) as f64
}

pub fn std_dev(data: &[f64]) -> f64 {
    variance(data).sqrt()
}

pub fn min_max(data: &[f64]) -> Option<(f64, f64)> {
    let mut it = data.iter().filter(|v| v.is_finite());
    let first = *it.next()?;
    let mut lo = first;
    let mut hi = first;
    for &v in it {
        if v < lo {
            lo = v;
        }
        if v > hi {
            hi = v;
        }
    }
    Some((lo, hi))
}

pub fn covariance(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len().min(y.len());
    if n < 2 {
        return 0.0;
    }
    let mx = x[..n].iter().sum::<f64>() / n as f64;
    let my = y[..n].iter().sum::<f64>() / n as f64;
    x[..n]
        .iter()
        .zip(&y[..n])
        .map(|(a, b)| (a - mx) * (b - my))
        .sum::<f64>()
        / (n - 1) as f64
}

pub fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let vx = variance(x);
    let vy = variance(y);
    let d = (vx * vy).sqrt();
    if d < 1e-15 {
        0.0
    } else {
        covariance(x, y) / d
    }
}

// ──────────────────────────── distributions ────────────────────────────

#[inline]
fn erf_approx(x: f64) -> f64 {
    // Abramowitz & Stegun 7.1.26, max error ~1.5e-7.
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0
        - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
            + 0.254829592)
            * t
            * (-x * x).exp();
    sign * y
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Normal {
    pub mean: f64,
    pub std: f64,
}

impl Normal {
    pub fn new(mean: f64, std: f64) -> Self {
        Self {
            mean,
            std: std.abs(),
        }
    }
    pub fn standard() -> Self {
        Self::new(0.0, 1.0)
    }
    pub fn pdf(&self, x: f64) -> f64 {
        if self.std <= 0.0 {
            return if (x - self.mean).abs() < 1e-12 {
                f64::INFINITY
            } else {
                0.0
            };
        }
        let z = (x - self.mean) / self.std;
        (-0.5 * z * z).exp() / (self.std * (std::f64::consts::TAU).sqrt())
    }
    pub fn cdf(&self, x: f64) -> f64 {
        if self.std <= 0.0 {
            return if x >= self.mean { 1.0 } else { 0.0 };
        }
        0.5 * (1.0 + erf_approx((x - self.mean) / (self.std * std::f64::consts::SQRT_2)))
    }
    /// Box–Muller transform using two uniform draws from `rng`.
    pub fn sample(&self, rng: &mut Rng) -> f64 {
        let u1 = rng.next_f64().max(1e-300);
        let u2 = rng.next_f64();
        let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
        self.mean + self.std * z
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Uniform {
    pub low: f64,
    pub high: f64,
}

impl Uniform {
    pub fn new(low: f64, high: f64) -> Self {
        Self {
            low: low.min(high),
            high: low.max(high),
        }
    }
    pub fn pdf(&self, x: f64) -> f64 {
        if self.high <= self.low || x < self.low || x > self.high {
            0.0
        } else {
            1.0 / (self.high - self.low)
        }
    }
    pub fn cdf(&self, x: f64) -> f64 {
        if self.high <= self.low {
            return if x >= self.high { 1.0 } else { 0.0 };
        }
        ((x - self.low) / (self.high - self.low)).clamp(0.0, 1.0)
    }
    pub fn sample(&self, rng: &mut Rng) -> f64 {
        self.low + (self.high - self.low) * rng.next_f64()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exponential {
    pub rate: f64,
}

impl Exponential {
    pub fn new(rate: f64) -> Self {
        Self { rate }
    }
    pub fn pdf(&self, x: f64) -> f64 {
        if x < 0.0 || self.rate <= 0.0 {
            0.0
        } else {
            self.rate * (-self.rate * x).exp()
        }
    }
    pub fn cdf(&self, x: f64) -> f64 {
        if x < 0.0 {
            0.0
        } else {
            1.0 - (-self.rate * x).exp()
        }
    }
    pub fn sample(&self, rng: &mut Rng) -> f64 {
        if self.rate <= 0.0 {
            return f64::INFINITY;
        }
        -rng.next_f64().max(1e-300).ln() / self.rate
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bernoulli {
    pub p: f64,
}

impl Bernoulli {
    pub fn new(p: f64) -> Self {
        Self {
            p: p.clamp(0.0, 1.0),
        }
    }
    pub fn pmf(&self, k: u32) -> f64 {
        match k {
            0 => 1.0 - self.p,
            1 => self.p,
            _ => 0.0,
        }
    }
    pub fn sample(&self, rng: &mut Rng) -> bool {
        rng.next_f64() < self.p
    }
}

#[derive(Clone, Debug)]
pub struct Categorical {
    weights: Vec<f64>,
    total: f64,
}

impl Categorical {
    pub fn new(weights: &[f64]) -> Self {
        let clean: Vec<f64> = weights.iter().map(|w| w.max(0.0)).collect();
        let total: f64 = clean.iter().sum();
        Self {
            weights: clean,
            total,
        }
    }
    pub fn probabilities(&self) -> Vec<f64> {
        if self.total <= 0.0 {
            vec![0.0; self.weights.len()]
        } else {
            self.weights.iter().map(|w| w / self.total).collect()
        }
    }
    pub fn sample(&self, rng: &mut Rng) -> usize {
        if self.weights.is_empty() || self.total <= 0.0 {
            return 0;
        }
        let target = rng.next_f64() * self.total;
        let mut acc = 0.0;
        for (i, &w) in self.weights.iter().enumerate() {
            acc += w;
            if target < acc {
                return i;
            }
        }
        self.weights.len() - 1
    }
}

// ─────────────────────────── histogram / KDE ───────────────────────────

/// Fixed-bin histogram with underflow/overflow bins.
#[derive(Clone, Debug, PartialEq)]
pub struct Histogram {
    pub min: f64,
    pub max: f64,
    pub counts: Vec<usize>,
    pub underflow: usize,
    pub overflow: usize,
}

impl Histogram {
    pub fn new(min: f64, max: f64, bins: usize) -> Self {
        let bins = bins.max(1);
        let max = if max > min { max } else { min + 1.0 };
        Self {
            min,
            max,
            counts: vec![0; bins],
            underflow: 0,
            overflow: 0,
        }
    }
    pub fn from_slice(data: &[f64], bins: usize) -> Self {
        let (min, max) = min_max(data).unwrap_or((0.0, 1.0));
        let mut h = Self::new(min, max, bins);
        h.fill(data);
        h
    }
    pub fn clear(&mut self) {
        self.counts.fill(0);
        self.underflow = 0;
        self.overflow = 0;
    }
    #[inline]
    pub fn bin_index(&self, value: f64) -> Option<usize> {
        if value < self.min {
            return None;
        }
        if value > self.max {
            return None;
        }
        let span = self.max - self.min;
        let t = if span > 0.0 {
            (value - self.min) / span
        } else {
            0.0
        };
        Some(((t * self.counts.len() as f64) as usize).min(self.counts.len() - 1))
    }
    pub fn fill(&mut self, data: &[f64]) {
        self.clear();
        for &v in data {
            if !v.is_finite() {
                continue;
            }
            if v < self.min {
                self.underflow += 1;
            } else if v > self.max {
                self.overflow += 1;
            } else if let Some(i) = self.bin_index(v) {
                self.counts[i] += 1;
            }
        }
    }
    pub fn bin_edges(&self) -> Vec<f64> {
        let n = self.counts.len();
        (0..=n)
            .map(|i| self.min + (self.max - self.min) * i as f64 / n as f64)
            .collect()
    }
    pub fn density(&self) -> Vec<f64> {
        let width = (self.max - self.min) / self.counts.len() as f64;
        self.counts
            .iter()
            .map(|&c| {
                c as f64 / (width.max(1e-15) * self.counts.iter().sum::<usize>().max(1) as f64)
            })
            .collect()
    }
}

/// Gaussian KDE evaluated at `grid`; writes into `out` (which must have the
/// same length as `grid`) and returns the number of points evaluated.
pub fn kde_into(data: &[f64], bandwidth: f64, grid: &[f64], out: &mut [f64]) -> usize {
    assert_eq!(grid.len(), out.len(), "grid and out must have equal length");
    let n = data.len();
    let h = bandwidth.abs().max(1e-12);
    let inv_n = 1.0 / (n.max(1) as f64);
    let norm = inv_n / (h * (std::f64::consts::TAU).sqrt());
    for (o, &x) in out.iter_mut().zip(grid.iter()) {
        let mut sum = 0.0;
        for &v in data {
            let z = (x - v) / h;
            sum += (-0.5 * z * z).exp();
        }
        *o = sum * norm;
    }
    grid.len()
}

/// Convenience KDE returning a new vector aligned with `grid`.
pub fn kde(data: &[f64], bandwidth: f64, grid: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; grid.len()];
    kde_into(data, bandwidth, grid, &mut out);
    out
}

/// Silverman's rule-of-thumb bandwidth (falls back to `1.0` for tiny samples).
pub fn silverman_bandwidth(data: &[f64]) -> f64 {
    let n = data.len();
    if n < 2 {
        return 1.0;
    }
    let sd = std_dev(data);
    let iqr = {
        let mut sorted: Vec<f64> = data.iter().copied().filter(|v| v.is_finite()).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if sorted.len() >= 4 {
            let q1 = sorted[sorted.len() / 4];
            let q3 = sorted[(3 * sorted.len()) / 4];
            q3 - q1
        } else {
            0.0
        }
    };
    let spread = if iqr > 0.0 { iqr / 1.34 } else { sd };
    let h = 0.9 * spread.max(1e-12) * (n as f64).powf(-0.2);
    h.max(1e-12)
}

// ───────────────────────── least squares / PCA ─────────────────────────

/// Fit a polynomial of degree `degree` by least squares using a QR solve.
/// Returns coefficients `[c0, c1, ...]` lowest power first.
pub fn polyfit(x: &[f64], y: &[f64], degree: usize) -> Option<Vec<f64>> {
    let n = x.len().min(y.len());
    let m = degree + 1;
    if n == 0 || m > n {
        return None;
    }
    let a = crate::linalg::Dense::from_fn(n, m, |i, j| x[i].powi(j as i32));
    let qr = crate::linalg::qr_decompose(&a)?;
    qr.solve(&y[..n])
}

/// Ordinary linear regression returning `(slope, intercept, r²)`.
pub fn linear_regression(x: &[f64], y: &[f64]) -> Option<(f64, f64, f64)> {
    let coeff = polyfit(x, y, 1)?;
    let n = x.len().min(y.len());
    let slope = coeff[1];
    let intercept = coeff[0];
    let my = mean(&y[..n]);
    let ss_tot: f64 = y[..n].iter().map(|v| (v - my) * (v - my)).sum();
    let ss_res: f64 = x[..n]
        .iter()
        .zip(&y[..n])
        .map(|(xv, yv)| {
            let e = yv - (slope * xv + intercept);
            e * e
        })
        .sum();
    let r2 = if ss_tot < 1e-15 {
        if ss_res < 1e-15 {
            1.0
        } else {
            0.0
        }
    } else {
        1.0 - ss_res / ss_tot
    };
    Some((slope, intercept, r2))
}

/// Dense least-squares solve `A x ≈ b` via QR.
pub fn least_squares(a: &crate::linalg::Dense, b: &[f64]) -> Option<Vec<f64>> {
    crate::linalg::qr_decompose(a)?.solve(b)
}

/// Principal component analysis result.
#[derive(Clone, Debug, PartialEq)]
pub struct PcaResult {
    pub mean: Vec<f64>,
    /// Eigenvalues in descending order (sample covariance denominator `n-1`).
    pub eigenvalues: Vec<f64>,
    /// Unit principal axes, `components[i]` corresponds to `eigenvalues[i]`.
    pub components: Vec<Vec<f64>>,
    pub explained_variance_ratio: Vec<f64>,
}

/// Compute PCA of row-major points using the covariance matrix and symmetric
/// Jacobi eigendecomposition.  Returns `None` for empty/ragged input.
pub fn pca(points: &[Vec<f64>], k: Option<usize>) -> Option<PcaResult> {
    if points.is_empty() {
        return None;
    }
    let d = points[0].len();
    if d == 0 || points.iter().any(|p| p.len() != d) {
        return None;
    }
    let n = points.len();
    let mean_v: Vec<f64> = (0..d)
        .map(|j| points.iter().map(|p| p[j]).sum::<f64>() / n as f64)
        .collect();
    let denom = if n > 1 { (n - 1) as f64 } else { 1.0 };
    let mut cov = crate::linalg::Dense::zeros(d, d);
    for p in points {
        for i in 0..d {
            let di = p[i] - mean_v[i];
            for j in 0..d {
                cov.data[i * d + j] += di * (p[j] - mean_v[j]) / denom;
            }
        }
    }
    for i in 0..d {
        for j in 0..i {
            let avg = 0.5 * (cov.get(i, j) + cov.get(j, i));
            cov.set(i, j, avg);
            cov.set(j, i, avg);
        }
    }
    let eig = crate::linalg::eigen_symmetric(&cov, 200)?;
    let total: f64 = eig.values.iter().map(|v| v.max(0.0)).sum();
    let take = k.unwrap_or(d).min(eig.values.len());
    Some(PcaResult {
        mean: mean_v,
        eigenvalues: eig.values[..take].to_vec(),
        components: eig.vectors[..take].to_vec(),
        explained_variance_ratio: eig.values[..take]
            .iter()
            .map(|v| {
                if total > 1e-15 {
                    v.max(0.0) / total
                } else {
                    0.0
                }
            })
            .collect(),
    })
}

/// Project rows onto the first `k` components of a fitted PCA.
pub fn pca_transform(points: &[Vec<f64>], fit: &PcaResult) -> Vec<Vec<f64>> {
    points
        .iter()
        .map(|p| {
            fit.components
                .iter()
                .map(|axis| {
                    p.iter()
                        .zip(axis.iter())
                        .zip(fit.mean.iter())
                        .map(|((v, a), m)| (v - m) * a)
                        .sum()
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn streams_are_reproducible_and_distinct() {
        let streams = RngStreams::new(42, "test");
        let mut a = streams.stream("a");
        let mut b = streams.stream("a");
        let mut c = streams.stream("b");
        assert_eq!(a.next_u64(), b.next_u64());
        assert_ne!(streams.stream("a").next_u64(), c.next_u64());
        let mut x = XorShift64::new(7);
        let first = (x.f(), x.u32(), x.usize(10));
        let mut y = XorShift64::new(7);
        assert_eq!(first, (y.f(), y.u32(), y.usize(10)));
    }

    #[test]
    fn normal_pdf_cdf_and_sampling() {
        let n = Normal::standard();
        assert!(close(
            n.pdf(0.0),
            1.0 / (std::f64::consts::TAU).sqrt(),
            1e-12
        ));
        assert!(close(n.cdf(0.0), 0.5, 1e-7));
        assert!(close(n.cdf(1.0), 0.8413447, 1e-5));
        assert!(close(n.cdf(-1.0), 0.1586553, 1e-5));
        let mut rng = Rng::new(123);
        let values: Vec<f64> = (0..20000).map(|_| n.sample(&mut rng)).collect();
        assert!(close(mean(&values), 0.0, 0.05));
        assert!(close(std_dev(&values), 1.0, 0.05));
        let u = Uniform::new(-2.0, 4.0);
        assert!(close(u.pdf(0.0), 1.0 / 6.0, 1e-12));
        assert!(close(u.cdf(1.0), 0.5, 1e-12));
        let e = Exponential::new(2.0);
        assert!(close(e.cdf(0.5), 1.0 - (-1.0_f64).exp(), 1e-12));
        let ber = Bernoulli::new(0.25);
        let mut rng = Rng::new(9);
        let hits = (0..10000).filter(|_| ber.sample(&mut rng)).count() as f64;
        assert!((hits / 10000.0 - 0.25).abs() < 0.02);
    }

    #[test]
    fn categorical_histogram_and_kde() {
        let cat = Categorical::new(&[1.0, 2.0, 1.0]);
        let p = cat.probabilities();
        assert!(close(p[1], 0.5, 1e-12));
        let mut rng = Rng::new(3);
        let mut counts = [0usize; 3];
        for _ in 0..4000 {
            counts[cat.sample(&mut rng)] += 1;
        }
        assert!(counts[1] > counts[0] && counts[1] > counts[2]);

        let data = [-1.0, 0.0, 1.0, 2.0];
        let mut hist = Histogram::from_slice(&data, 4);
        assert_eq!(hist.counts.iter().sum::<usize>(), 4);
        assert_eq!(hist.bin_edges().len(), 5);
        hist.clear();
        assert_eq!(hist.counts.iter().sum::<usize>(), 0);

        let grid: Vec<f64> = (-20..=20).map(|i| i as f64 * 0.1).collect();
        let density = kde(&data, 0.5, &grid);
        assert!(density.iter().all(|v| v.is_finite() && *v >= 0.0));
        assert!(density.iter().sum::<f64>() * 0.1 > 0.5);
        let h = silverman_bandwidth(&data);
        assert!(h > 0.0 && h.is_finite());
    }

    #[test]
    fn least_squares_and_pca() {
        let x = [0.0, 1.0, 2.0, 3.0, 4.0];
        let y = [1.1, 2.9, 5.2, 6.8, 9.1];
        let (slope, intercept, r2) = linear_regression(&x, &y).unwrap();
        assert!(close(slope, 2.0, 0.05));
        assert!(close(intercept, 1.0, 0.1));
        assert!(r2 > 0.99);
        let poly = polyfit(&x, &[1.0, 4.0, 9.0, 16.0, 25.0], 2).unwrap();
        assert!(close(poly[0], 1.0, 1e-8));
        assert!(close(poly[2], 1.0, 1e-8));

        // Points stretched along (1,1) with small orthogonal noise.
        let points: Vec<Vec<f64>> = (-5..=5)
            .map(|i| {
                let t = i as f64;
                vec![
                    t + 0.01 * (i as f64).sin(),
                    t - 0.01 * (i as f64).sin(),
                    0.02 * t,
                ]
            })
            .collect();
        let fit = pca(&points, Some(2)).unwrap();
        assert!(fit.eigenvalues[0] > fit.eigenvalues[1]);
        let ratio: f64 = fit.explained_variance_ratio.iter().sum();
        assert!(ratio <= 1.0 + 1e-9);
        let first = &fit.components[0];
        let expected = [1.0 / 2.0_f64.sqrt(), 1.0 / 2.0_f64.sqrt(), 0.0];
        let dot: f64 = first
            .iter()
            .zip(expected.iter())
            .map(|(a, b)| a * b)
            .sum::<f64>()
            .abs();
        assert!(dot > 0.99, "dominant axis {first:?}");
        let projected = pca_transform(&points, &fit);
        assert_eq!(projected.len(), points.len());
        assert_eq!(projected[0].len(), 2);
    }
}
