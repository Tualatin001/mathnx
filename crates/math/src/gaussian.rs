//! Sample statistics for the Gaussian estimator: mean, covariance, eigen-decomposition
//! and 2D Gaussian PDF / CDF grids.

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sample {
    /// X coordinate in units of `min(width, height)`.
    pub x: f64,
    /// Y coordinate in units of `min(width, height)`.
    pub y: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Stats {
    pub n: usize,
    pub mean: [f64; 2],
    pub var: [f64; 2],
    pub cov: f64,
    pub corr: f64,
    /// Row-major 2x2 covariance matrix `[vx, cov, cov, vy]`.
    pub cov_matrix: [f64; 4],
    /// Eigenvalues, largest first.
    pub eigvals: [f64; 2],
    /// Eigenvectors `(d - λ, -c)` as in the original, not normalised.
    pub eigvecs_raw: [[f64; 2]; 2],
    /// Unit eigenvectors for drawing.
    pub eigvecs_unit: [[f64; 2]; 2],
    /// Rotation angle of the principal eigenvector.
    pub theta: f64,
}

fn eigen_values(m: [f64; 4]) -> [f64; 2] {
    let [a, b, c, d] = m;
    let trace = a + d;
    let det = a * d - b * c;
    let disc = (trace * trace / 4.0 - det).max(0.0).sqrt();
    [trace / 2.0 + disc, trace / 2.0 - disc]
}

fn eigen_vector(lambda: f64, m: [f64; 4]) -> [f64; 2] {
    let [_a, _b, c, d] = m;
    // Original JavaScript: return [d - lambda, -c]
    [d - lambda, -c]
}

fn eigen_angle(lambda: f64, m: [f64; 4]) -> f64 {
    let [a, b, c, _d] = m;
    if b == 0.0 && a >= c {
        0.0
    } else if b == 0.0 && a < c {
        std::f64::consts::PI
    } else {
        (lambda - a).atan2(b)
    }
}

impl Stats {
    pub fn from_samples(samples: &[Sample]) -> Self {
        let n = samples.len();
        let denom_mean = if n == 0 { 1.0 } else { n as f64 };
        let mean_x = samples.iter().map(|s| s.x).sum::<f64>() / denom_mean;
        let mean_y = samples.iter().map(|s| s.y).sum::<f64>() / denom_mean;
        let denom_var = if n <= 1 { 1.0 } else { (n - 1) as f64 };
        let var_x = samples.iter().map(|s| (s.x - mean_x).powi(2)).sum::<f64>() / denom_var;
        let var_y = samples.iter().map(|s| (s.y - mean_y).powi(2)).sum::<f64>() / denom_var;
        let cov = samples
            .iter()
            .map(|s| (s.x - mean_x) * (s.y - mean_y))
            .sum::<f64>()
            / denom_var;
        let corr_denom = (var_x * var_y).sqrt();
        let corr = if corr_denom == 0.0 {
            0.0
        } else {
            cov / corr_denom
        };
        let cov_matrix = [var_x, cov, cov, var_y];
        let eigvals = eigen_values(cov_matrix);
        let raw0 = eigen_vector(eigvals[0], cov_matrix);
        let raw1 = eigen_vector(eigvals[1], cov_matrix);
        let unitize = |v: [f64; 2], fallback: [f64; 2]| -> [f64; 2] {
            let len = (v[0] * v[0] + v[1] * v[1]).sqrt();
            if len > 1e-12 {
                [v[0] / len, v[1] / len]
            } else {
                fallback
            }
        };
        // If the covariance matrix is (nearly) isotropic the raw vectors vanish;
        // pick orthonormal axes deterministically.
        let u0 = unitize(raw0, [1.0, 0.0]);
        let u1 = unitize(raw1, [-u0[1], u0[0]]);
        let theta = eigen_angle(eigvals[0], cov_matrix);
        Self {
            n,
            mean: [mean_x, mean_y],
            var: [var_x, var_y],
            cov,
            corr,
            cov_matrix,
            eigvals,
            eigvecs_raw: [raw0, raw1],
            eigvecs_unit: [u0, u1],
            theta,
        }
    }

    /// The Gaussian fit is only well defined for non-degenerate, non-collinear samples.
    pub fn surface_valid(&self) -> bool {
        self.var[0] > 1e-12 && self.var[1] > 1e-12 && self.corr.abs() < 0.9999
    }

    /// 2D Gaussian density at `(x, y)` (in sample coordinate units).
    pub fn pdf(&self, x: f64, y: f64) -> f64 {
        if !self.surface_valid() {
            return 0.0;
        }
        let vx = self.var[0];
        let vy = self.var[1];
        let r = self.corr;
        let one_minus_r2 = (1.0 - r * r).max(1e-12);
        let a = 1.0 / (2.0 * std::f64::consts::PI * (vx * vy).sqrt() * one_minus_r2.sqrt());
        let dx = x - self.mean[0];
        let dy = y - self.mean[1];
        let exponent = -0.5 / one_minus_r2
            * (dx * dx / vx + dy * dy / vy - 2.0 * r * dx * dy / (vx * vy).sqrt());
        a * exponent.exp()
    }
}

/// Square grid of Gaussian surface heights spanning `[0, extent]²`.
#[derive(Debug, Clone)]
pub struct SurfaceGrid {
    /// Number of grid cells along one axis; vertices are `(n + 1)²`.
    pub n: usize,
    /// Row-major heights `[(ix * (n + 1)) + iy]` (x outer, y inner, like the original).
    pub heights: Vec<f32>,
    pub max_height: f32,
    pub valid: bool,
}

/// Evaluate the PDF on a grid with `(n + 1)²` vertices covering `[0, extent]²`.
pub fn pdf_surface(stats: &Stats, n: usize, extent: f64) -> SurfaceGrid {
    let side = n + 1;
    let mut heights = vec![0.0f32; side * side];
    let mut max_height = 0.0f32;
    let valid = stats.surface_valid();
    if valid {
        for ix in 0..side {
            let x = ix as f64 / n as f64 * extent;
            for iy in 0..side {
                let y = iy as f64 / n as f64 * extent;
                let h = stats.pdf(x, y) as f32;
                heights[ix * side + iy] = h;
                if h > max_height {
                    max_height = h;
                }
            }
        }
    }
    if max_height <= 0.0 {
        max_height = 1.0;
    }
    SurfaceGrid {
        n,
        heights,
        max_height,
        valid,
    }
}

/// Evaluate the CDF on a grid by cumulative integration of the PDF. Heights are
/// normalised to `[0, 1]`.
pub fn cdf_surface(stats: &Stats, n: usize, extent: f64) -> SurfaceGrid {
    let side = n + 1;
    let mut heights = vec![0.0f32; side * side];
    let valid = stats.surface_valid();
    if valid {
        let dx = extent / n as f64;
        let mut cum = 0.0f64;
        // Trapezoidal-like cumulative sum along x then y. The resulting ordering is
        // monotone in both directions.
        for ix in 0..side {
            let x = ix as f64 * dx;
            for iy in 0..side {
                let y = iy as f64 * dx;
                let weight = if ix == 0 || iy == 0 { 0.5 } else { 1.0 };
                cum += stats.pdf(x, y) * weight * dx * dx;
                heights[ix * side + iy] = cum as f32;
            }
        }
        let total = heights.iter().cloned().fold(0.0f32, f32::max);
        if total > 0.0 {
            for h in heights.iter_mut() {
                *h /= total;
            }
        }
    }
    SurfaceGrid {
        n,
        heights,
        max_height: 1.0,
        valid,
    }
}

/// Marginal PDF of one axis on `n + 1` samples over `[0, extent]`.
pub fn marginal_pdf(stats: &Stats, axis_x: bool, n: usize, extent: f64) -> Vec<f32> {
    let mut out = vec![0.0f32; n + 1];
    if !stats.surface_valid() {
        return out;
    }
    let var = if axis_x { stats.var[0] } else { stats.var[1] };
    let mean = if axis_x { stats.mean[0] } else { stats.mean[1] };
    let norm = 1.0 / (2.0 * std::f64::consts::PI * var).sqrt();
    for i in 0..=n {
        let v = i as f64 / n as f64 * extent;
        let d = v - mean;
        out[i] = (norm * (-0.5 * d * d / var).exp()) as f32;
    }
    out
}

/// Marginal CDF of one axis, normalised to [0, 1].
pub fn marginal_cdf(stats: &Stats, axis_x: bool, n: usize, extent: f64) -> Vec<f32> {
    let pdf = marginal_pdf(stats, axis_x, n, extent);
    let mut out = vec![0.0f32; n + 1];
    let mut sum = 0.0f32;
    for i in 0..=n {
        sum += pdf[i];
        out[i] = sum;
    }
    if sum > 0.0 {
        for v in out.iter_mut() {
            *v /= sum;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_stats() {
        let s = Stats::from_samples(&[]);
        assert_eq!(s.n, 0);
        assert_eq!(s.mean, [0.0, 0.0]);
        assert_eq!(s.var, [0.0, 0.0]);
        assert_eq!(s.cov, 0.0);
        assert!(!s.surface_valid());
    }

    #[test]
    fn known_samples() {
        let samples = [
            Sample { x: 0.0, y: 0.0 },
            Sample { x: 1.0, y: 1.0 },
            Sample { x: 0.0, y: 1.0 },
        ];
        let s = Stats::from_samples(&samples);
        assert!((s.mean[0] - 1.0 / 3.0).abs() < 1e-12);
        assert!((s.mean[1] - 2.0 / 3.0).abs() < 1e-12);
        assert!((s.var[0] - 1.0 / 3.0).abs() < 1e-12);
        assert!((s.cov - 1.0 / 6.0).abs() < 1e-12);
        assert!((s.corr - 0.5).abs() < 1e-12);
        // Eigenvalues of [[1/3, 1/6], [1/6, 1/3]] are 1/2 and 1/6.
        assert!((s.eigvals[0] - 0.5).abs() < 1e-12);
        assert!((s.eigvals[1] - 1.0 / 6.0).abs() < 1e-12);
        assert!((s.eigvecs_unit[0][0].abs() - 1.0 / 2.0f64.sqrt()).abs() < 1e-12);
        assert!((s.eigvecs_unit[0][1].abs() - 1.0 / 2.0f64.sqrt()).abs() < 1e-12);
        assert!(s.surface_valid());
    }

    #[test]
    fn collinear_samples_are_invalid_surface() {
        let samples = [
            Sample { x: 0.0, y: 0.0 },
            Sample { x: 1.0, y: 1.0 },
            Sample { x: 2.0, y: 2.0 },
        ];
        let s = Stats::from_samples(&samples);
        assert!((s.corr.abs() - 1.0).abs() < 1e-12);
        assert!(!s.surface_valid());
        let grid = pdf_surface(&s, 8, 1.0);
        assert!(!grid.valid);
        assert!(grid.heights.iter().all(|&h| h == 0.0));
    }

    #[test]
    fn isotropic_has_orthonormal_eigenvectors() {
        let samples = [
            Sample { x: -1.0, y: 0.0 },
            Sample { x: 1.0, y: 0.0 },
            Sample { x: 0.0, y: -1.0 },
            Sample { x: 0.0, y: 1.0 },
        ];
        let s = Stats::from_samples(&samples);
        assert!((s.var[0] - s.var[1]).abs() < 1e-12);
        let v0 = s.eigvecs_unit[0];
        let v1 = s.eigvecs_unit[1];
        assert!((v0[0] * v1[0] + v0[1] * v1[1]).abs() < 1e-9);
    }

    #[test]
    fn cdf_is_monotone_and_bounded() {
        let samples = [
            Sample { x: 0.2, y: 0.3 },
            Sample { x: 0.4, y: 0.5 },
            Sample { x: 0.6, y: 0.4 },
            Sample { x: 0.5, y: 0.7 },
            Sample { x: 0.3, y: 0.6 },
        ];
        let s = Stats::from_samples(&samples);
        let grid = cdf_surface(&s, 16, 1.0);
        assert!(grid.valid);
        assert!(grid.heights.iter().all(|&h| (0.0..=1.0001).contains(&h)));
        let last = *grid.heights.last().unwrap();
        assert!((last - 1.0).abs() < 1e-4, "last={last}");
        let cdf = marginal_cdf(&s, true, 32, 1.0);
        assert!((cdf[32] - 1.0).abs() < 1e-5);
    }
}
