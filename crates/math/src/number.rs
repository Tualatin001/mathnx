//! Number theory, integer arithmetic, exact float introspection and grouping
//! helpers.  Re-exports the existing MathViz `sieve` and `float_exposed`
//! modules under one stable `number` namespace.
//!
//! # Example
//! ```
//! use mathnx_math::number::{format_grouped, gcd_u64, is_prime_u64};
//!
//! assert_eq!(gcd_u64(84, 36), 12);
//! assert!(is_prime_u64(97));
//! assert_eq!(format_grouped(1234567.5, 1), "1,234,567.5");
//! ```

pub use crate::float_exposed::*;
pub use crate::sieve::*;

/// Greatest common divisor for unsigned integers.
pub fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Least common multiple, returning `0` when both inputs are zero.
pub fn lcm_u64(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        a / gcd_u64(a, b) * b
    }
}

/// Modular exponentiation for `modulus > 0`.
pub fn mod_pow_u64(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 0 {
        return 0;
    }
    base %= modulus;
    let mut acc = 1u128 % modulus as u128;
    let mut b = base as u128;
    let m = modulus as u128;
    while exp > 0 {
        if exp & 1 == 1 {
            acc = (acc * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    acc as u64
}

/// Deterministic Miller–Rabin primality test for 64-bit integers.
pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == p {
            return true;
        }
        if n % p == 0 {
            return false;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d & 1 == 0 {
        d >>= 1;
        s += 1;
    }
    // These bases are deterministic for all 64-bit unsigned integers.
    for a in [2u64, 325, 9375, 28178, 450775, 9780504, 1795265022] {
        if a % n == 0 {
            continue;
        }
        let mut x = mod_pow_u64(a % n, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        let mut composite = true;
        for _ in 1..s {
            x = ((x as u128 * x as u128) % n as u128) as u64;
            if x == n - 1 {
                composite = false;
                break;
            }
        }
        if composite {
            return false;
        }
    }
    true
}

/// Simple periodic continued fraction of `x` with `terms` coefficients.
pub fn continued_fraction(x: f64, terms: usize) -> Vec<i64> {
    let mut out = Vec::with_capacity(terms);
    let mut v = x;
    for _ in 0..terms {
        if !v.is_finite() {
            break;
        }
        let a = v.floor();
        out.push(a as i64);
        let frac = v - a;
        if frac.abs() < 1e-12 {
            break;
        }
        v = 1.0 / frac;
    }
    out
}

/// Reconstruct a rational approximation from continued-fraction terms.
pub fn convergents(terms: &[i64]) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    let (mut p_nm2, mut p_nm1) = (0i64, 1i64);
    let (mut q_nm2, mut q_nm1) = (1i64, 0i64);
    for &a in terms {
        let p = a.saturating_mul(p_nm1).saturating_add(p_nm2);
        let q = a.saturating_mul(q_nm1).saturating_add(q_nm2);
        out.push((p, q));
        p_nm2 = p_nm1;
        p_nm1 = p;
        q_nm2 = q_nm1;
        q_nm1 = q;
    }
    out
}

/// Format a number with fixed decimals and thousands separators (`1,234.50`).
/// Non-finite values render as an em dash.
pub fn format_grouped(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return "—".to_string();
    }
    let s = format!("{:.*}", decimals, v);
    let (sign, rest) = if let Some(r) = s.strip_prefix('-') {
        ("-", r)
    } else {
        ("", s.as_str())
    };
    let (int_part, frac) = match rest.split_once('.') {
        Some((a, b)) => (a, Some(b)),
        None => (rest, None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    let bytes = int_part.as_bytes();
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(*ch as char);
    }
    match frac {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_helpers_and_primes() {
        assert_eq!(gcd_u64(84, 36), 12);
        assert_eq!(lcm_u64(21, 6), 42);
        assert_eq!(mod_pow_u64(2, 10, 1000), 24);
        assert!(is_prime_u64(2));
        assert!(is_prime_u64(97));
        assert!(is_prime_u64(1_000_000_007));
        assert!(!is_prime_u64(1));
        assert!(!is_prime_u64(561));
        assert!(primes_up_to(30).contains(&29));
        assert_eq!(format_grouped(1234567.5, 1), "1,234,567.5");
        assert_eq!(format_grouped(-1000.0, 0), "-1,000");
        assert_eq!(format_grouped(f64::NAN, 2), "—");
    }

    #[test]
    fn continued_fractions_and_float_introspection() {
        let terms = continued_fraction(std::f64::consts::PI, 5);
        assert_eq!(terms, vec![3, 7, 15, 1, 292]);
        let conv = convergents(&terms);
        let (p, q) = *conv.last().unwrap();
        assert!((p as f64 / q as f64 - std::f64::consts::PI).abs() < 1e-9);
        let f = FloatVal::from_f64(0.1, FloatFormat::Float64);
        let s = f.to_string();
        assert!(!s.is_empty());
    }
}
