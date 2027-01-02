#![allow(clippy::all)]
//! Pure-Rust mathematical core for the MathViz applications.
//!
//! Everything in this crate is platform independent and unit tested on the host.

pub mod astro;
pub mod astronomy;
pub mod config;
pub mod ellipse;
pub mod expr;
pub mod fft;
pub mod fields;
pub mod float_exposed;
pub mod gaussian;
pub mod geometry;
pub mod graph;
pub mod lattices;
pub mod linalg;
pub mod matrix;
pub mod mind;
pub mod number;
pub mod ode;
pub mod prisoners;
pub mod rng;
pub mod sieve;
pub mod signal;
pub mod stats;

pub use rustfft::num_complex::{Complex32, Complex64};

/// Linear interpolation.
#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Clamp a value into `[min, max]`.
#[inline]
pub fn clamp(v: f64, min: f64, max: f64) -> f64 {
    if v < min {
        min
    } else if v > max {
        max
    } else {
        v
    }
}

/// Format a floating point number with a fixed number of fraction digits.
pub fn format_fixed(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    format!("{:.*}", digits, v)
}

/// Format a number with a leading sign, always displaying the sign of non-negative
/// values (like `Intl.NumberFormat` with `signDisplay: "always"`).
pub fn format_signed(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    let s = format!("{:.*}", digits, v);
    if s.starts_with('-') || s.starts_with('+') {
        s
    } else {
        format!("+{}", s)
    }
}

/// Format a number like JavaScript's default number-to-string conversion (used in share URLs).
pub fn format_js_number(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{}", v);
        s
    }
}
