//! Astronomy and orbital mechanics helpers.
//!
//! The MathViz solar-system, planisphere and horizon kernels live in
//! [`crate::astronomy`] and are re-exported here.  This module adds a compact
//! Kepler solver and two-body orbit state helper for phase portraits and
//! classroom simulations.
//!
//! # Example
//! ```
//! use mathnx_math::astro::{orbit_position, solve_kepler};
//!
//! let e = solve_kepler(0.5, 0.1);
//! assert!((e - 0.1 * e.sin() - 0.5).abs() < 1e-12);
//! let (x, y) = orbit_position(1.0, 0.1, 0.5);
//! assert!(x * x + y * y < 4.0);
//! ```

pub use crate::astronomy::*;

/// Solve Kepler's equation `M = E - e sin(E)` by Newton iteration.
pub fn solve_kepler(mean_anomaly: f64, eccentricity: f64) -> f64 {
    let e = eccentricity.clamp(0.0, 0.999_999);
    let m = mean_anomaly.rem_euclid(std::f64::consts::TAU);
    let mut ecc = if e < 0.8 { m } else { std::f64::consts::PI };
    for _ in 0..24 {
        let f = ecc - e * ecc.sin() - m;
        let fp = 1.0 - e * ecc.cos();
        let d = f / fp.max(1e-12);
        ecc -= d;
        if d.abs() < 1e-14 {
            break;
        }
    }
    ecc
}

/// Position `(x, y)` on an elliptical orbit with semi-major axis `a`, mean
/// anomaly `mean_anomaly` and eccentricity `e` (focus at the origin).
pub fn orbit_position(a: f64, mean_anomaly: f64, eccentricity: f64) -> (f64, f64) {
    let e = eccentricity.clamp(0.0, 0.999_999);
    let ecc = solve_kepler(mean_anomaly, e);
    let x = a * (ecc.cos() - e);
    let y = a * (1.0 - e * e).sqrt() * ecc.sin();
    (x, y)
}

/// Orbital speed at radius `r` for a two-body system with gravitational
/// parameter `mu` and semi-major axis `a` (vis-viva equation).
pub fn vis_viva_speed(mu: f64, r: f64, a: f64) -> f64 {
    if r <= 0.0 {
        return 0.0;
    }
    (mu * (2.0 / r - 1.0 / a)).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kepler_and_orbit_helpers() {
        for (m, e) in [(0.0, 0.0), (0.7, 0.2), (2.5, 0.75), (-1.2, 0.4)] {
            let ecc = solve_kepler(m, e);
            let mm = m.rem_euclid(std::f64::consts::TAU);
            assert!((ecc - e * ecc.sin() - mm).abs() < 1e-10);
        }
        let (x0, y0) = orbit_position(2.0, 0.0, 0.3);
        let (x1, y1) = orbit_position(2.0, std::f64::consts::PI, 0.3);
        assert!((y0).abs() < 1e-12 && y1.abs() < 1e-12);
        assert!(x0 > 0.0 && x1 < 0.0);
        assert!((vis_viva_speed(1.0, 1.0, 1.0) - 1.0).abs() < 1e-12);
        let sys = compute_solar_system(1_700_000_000_000.0, None);
        assert_eq!(sys.planets.len(), 8);
    }
}
