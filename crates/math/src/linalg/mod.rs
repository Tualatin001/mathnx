//! Exact and numeric linear-algebra kernels used for task generation, grading
//! and sanity tests. Small matrices are handled with exact fractions/i128.

use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    pub n: i128,
    pub d: i128,
}

impl Frac {
    pub fn new(n: i128, d: i128) -> Self {
        assert!(d != 0, "zero denominator");
        let (mut n, mut d) = if d < 0 { (-n, -d) } else { (n, d) };
        let g = gcd128(n.abs(), d);
        if g != 0 {
            n /= g;
            d /= g;
        }
        Frac { n, d }
    }

    pub fn int(n: i128) -> Self {
        Frac { n, d: 1 }
    }

    pub fn is_zero(self) -> bool {
        self.n == 0
    }

    #[allow(dead_code)]
    pub fn to_f64(self) -> f64 {
        self.n as f64 / self.d as f64
    }
}

fn gcd128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d + rhs.n * self.d, self.d * rhs.d)
    }
}
impl Sub for Frac {
    type Output = Frac;
    fn sub(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d - rhs.n * self.d, self.d * rhs.d)
    }
}
impl Mul for Frac {
    type Output = Frac;
    fn mul(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.n, self.d * rhs.d)
    }
}
impl Div for Frac {
    type Output = Frac;
    fn div(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d, self.d * rhs.n)
    }
}
impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

/// Fraction-free Bareiss determinant. Returns the exact determinant.
pub fn determinant_i128(matrix: &[Vec<i64>]) -> i128 {
    let n = matrix.len();
    if n == 0 {
        return 1;
    }
    if matrix.iter().any(|row| row.len() != n) {
        panic!("determinant_i128 requires a square matrix");
    }
    if n == 1 {
        return matrix[0][0] as i128;
    }
    let mut a: Vec<Vec<i128>> = matrix
        .iter()
        .map(|row| row.iter().map(|&v| v as i128).collect())
        .collect();
    let mut sign: i128 = 1;
    let mut prev_pivot: i128 = 1;
    for k in 0..n - 1 {
        let mut piv = k;
        while piv < n && a[piv][k] == 0 {
            piv += 1;
        }
        if piv == n {
            return 0;
        }
        if piv != k {
            a.swap(piv, k);
            sign = -sign;
        }
        let pivot = a[k][k];
        for i in k + 1..n {
            for j in k + 1..n {
                a[i][j] = (a[i][j] * pivot - a[i][k] * a[k][j]) / prev_pivot;
            }
            a[i][k] = 0;
        }
        prev_pivot = pivot;
    }
    sign * a[n - 1][n - 1]
}

/// Exact RREF. Returns the pivot columns of the coefficient matrix.
pub fn rref(aug: &mut [Vec<Frac>]) -> Vec<usize> {
    let rows = aug.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = aug[0].len();
    let mut pivot_cols = Vec::new();
    let mut r = 0;
    for c in 0..cols {
        if r >= rows {
            break;
        }
        let mut piv = None;
        for (i, row) in aug.iter().enumerate().take(rows).skip(r) {
            if !row[c].is_zero() {
                piv = Some(i);
                break;
            }
        }
        let Some(p) = piv else { continue };
        aug.swap(r, p);
        let pv = aug[r][c];
        for cell in aug[r].iter_mut().take(cols).skip(c) {
            *cell = *cell / pv;
        }
        for i in 0..rows {
            if i != r && !aug[i][c].is_zero() {
                let factor = aug[i][c];
                for j in c..cols {
                    let sub = factor * aug[r][j];
                    aug[i][j] = aug[i][j] - sub;
                }
            }
        }
        pivot_cols.push(c);
        r += 1;
    }
    pivot_cols
}

/// Solve A x = b exactly when the solution is unique. Returns `None` for a
/// singular or inconsistent system. Kept as a public kernel for generated
/// systems, exam verification and the unit tests.
#[allow(dead_code)]
pub fn solve_unique(a: &[Vec<i64>], b: &[i64]) -> Option<Vec<Frac>> {
    let n = a.len();
    if n == 0 || b.len() != n || a.iter().any(|row| row.len() != n) {
        return None;
    }
    let mut aug: Vec<Vec<Frac>> = a
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r: Vec<Frac> = row.iter().map(|&v| Frac::int(v as i128)).collect();
            r.push(Frac::int(b[i] as i128));
            r
        })
        .collect();
    let pivots = rref(&mut aug);
    // Check consistency: a zero coefficient row with a non-zero right side.
    for row in &aug {
        let all_zero = row[..n].iter().all(|v| v.is_zero());
        if all_zero && !row[n].is_zero() {
            return None;
        }
    }
    if pivots.len() < n || pivots.iter().any(|&c| c >= n) {
        return None;
    }
    let mut x = vec![Frac::int(0); n];
    for (r, &c) in pivots.iter().enumerate() {
        x[c] = aug[r][n];
    }
    Some(x)
}

pub fn dot_i64(u: &[i64], v: &[i64]) -> i64 {
    u.iter().zip(v.iter()).map(|(a, b)| a * b).sum()
}

pub fn cross_i64(u: &[i64; 3], v: &[i64; 3]) -> [i64; 3] {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

pub fn mat_vec_i64(a: &[Vec<i64>], v: &[i64]) -> Vec<i64> {
    a.iter().map(|row| dot_i64(row, v)).collect()
}

pub fn mat_mul_i64(a: &[Vec<i64>], b: &[Vec<i64>]) -> Vec<Vec<i64>> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let m = a.len();
    let k = b.len();
    let n = b[0].len();
    let mut out = vec![vec![0i64; n]; m];
    for i in 0..m {
        for j in 0..n {
            let mut s = 0i64;
            for t in 0..k {
                s += a[i][t] * b[t][j];
            }
            out[i][j] = s;
        }
    }
    out
}

pub fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Parse a human numeric answer: integers, decimals, fractions `a/b`, unicode
/// minus, leading `+`, and harmless whitespace/commas.
pub fn parse_number(input: &str) -> Option<f64> {
    let cleaned: String = input
        .trim()
        .replace(['−', '–', '—'], "-")
        .replace([',', ' '], "")
        .replace('÷', "/");
    if cleaned.is_empty() {
        return None;
    }
    if let Some((num, den)) = cleaned.split_once('/') {
        if den.contains('/') {
            return None;
        }
        let a = parse_plain(num)?;
        let b = parse_plain(den)?;
        if b == 0.0 {
            return None;
        }
        return Some(a / b);
    }
    parse_plain(&cleaned)
}

fn parse_plain(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let v: f64 = t.parse().ok()?;
    if v.is_finite() {
        Some(v)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn determinant_matches_small_cases() {
        assert_eq!(determinant_i128(&[vec![2, 3], vec![1, -1]]), -5);
        let m = vec![vec![2, -1, 3], vec![0, 4, -2], vec![1, 5, 1]];
        assert_eq!(determinant_i128(&m), 18);
        let m4 = vec![
            vec![1, 2, 0, 1],
            vec![0, 3, 1, 0],
            vec![2, 0, 0, 1],
            vec![0, 0, 4, 2],
        ];
        assert_eq!(determinant_i128(&m4), 20);
    }

    #[test]
    fn determinant_handles_row_swaps() {
        let m = vec![vec![0, 1, 2], vec![1, 0, 3], vec![4, 5, 6]];
        // det = -1*(1*6-2*5) ... compute directly: 0 - 1*(6-12) + 2*(5-0) = 6 + 10 = 16
        assert_eq!(determinant_i128(&m), 16);
    }

    #[test]
    fn unique_solution_works() {
        let a = vec![vec![2, 3], vec![1, -1]];
        let b = vec![12, 1];
        let x = solve_unique(&a, &b).unwrap();
        assert_eq!(x, vec![Frac::int(3), Frac::int(2)]);
        let a3 = vec![vec![1, 1, 1], vec![2, -1, 1], vec![1, 2, -1]];
        let b3 = vec![6, 3, 2];
        let x3 = solve_unique(&a3, &b3).unwrap();
        assert_eq!(x3, vec![Frac::int(1), Frac::int(2), Frac::int(3)]);
        assert!(solve_unique(&[vec![1, 2], vec![2, 4]], &[3, 6]).is_none());
        assert!(solve_unique(&[vec![1, 2], vec![2, 4]], &[3, 7]).is_none());
    }

    #[test]
    fn products_work() {
        let a = vec![vec![1, 2, 3], vec![4, 5, 6]];
        let b = vec![vec![7, 8], vec![9, 10], vec![11, 12]];
        assert_eq!(mat_mul_i64(&a, &b), vec![vec![58, 64], vec![139, 154]]);
        assert_eq!(dot_i64(&[2, -1, 3], &[1, 4, -2]), -8);
        assert_eq!(cross_i64(&[1, 2, 3], &[4, 5, 6]), [-3, 6, -3]);
        assert_eq!(gcd_i64(84, 36), 12);
    }

    #[test]
    fn number_parsing_works() {
        assert_eq!(parse_number("2/9"), Some(2.0 / 9.0));
        assert_eq!(parse_number(" -3 "), Some(-3.0));
        assert_eq!(parse_number("−4"), Some(-4.0));
        assert_eq!(parse_number("1/0"), None);
        assert_eq!(parse_number("abc"), None);
    }
}

mod dense;
pub use dense::*;
