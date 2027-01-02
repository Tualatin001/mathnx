//! Quadratic sieve mathematics: modular square roots, the relation matrix over GF(2)
//! and the linear-algebra finalization step.

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive};

/// Generate all primes below `limit` with a sieve of Eratosthenes.
pub fn primes_up_to(limit: usize) -> Vec<u32> {
    if limit <= 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut i = 2usize;
    while i * i < limit {
        if is_prime[i] {
            let mut j = i * i;
            while j < limit {
                is_prime[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    is_prime
        .iter()
        .enumerate()
        .filter_map(|(i, &p)| if p { Some(i as u32) } else { None })
        .collect()
}

/// Integer square root (floor).
pub fn isqrt(n: &BigInt) -> BigInt {
    if n <= &BigInt::one() {
        return n.clone();
    }
    let bits = n.bits();
    let mut x = BigInt::one() << ((bits + 1) / 2);
    loop {
        let y = (&x + n / &x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Reduce a (possibly negative) BigInt modulo `p` into `0..p`.
pub fn mod_u64(n: &BigInt, p: u64) -> u64 {
    if p == 0 {
        return 0;
    }
    let m = n.mod_floor(&BigInt::from(p));
    m.to_u64().unwrap_or(0) % p
}

#[inline]
fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

fn pow_mod(mut base: u64, mut exp: u64, p: u64) -> u64 {
    let mut result = 1u64 % p;
    base %= p;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul_mod(result, base, p);
        }
        base = mul_mod(base, base, p);
        exp >>= 1;
    }
    result
}

/// Legendre symbol `(a/p)` for odd prime `p`, returned as `0`, `1` or `p - 1`.
pub fn legendre(a: u64, p: u64) -> u64 {
    if p == 2 {
        return a % 2;
    }
    pow_mod(a % p, (p - 1) / 2, p)
}

/// Square root of `a` modulo the prime `p`, or `None` if `a` is a quadratic non-residue.
/// Implements Tonelli–Shanks.
pub fn mod_sqrt(a: u64, p: u64) -> Option<u64> {
    if p == 2 {
        return Some(a % 2);
    }
    let a = a % p;
    if a == 0 {
        return Some(0);
    }
    if legendre(a, p) == p - 1 {
        return None;
    }
    // p - 1 = q * 2^s with q odd.
    let mut q = p - 1;
    let mut s = 0u32;
    while q % 2 == 0 {
        q /= 2;
        s += 1;
    }
    if s == 1 {
        return Some(pow_mod(a, (p + 1) / 4, p));
    }
    let mut z = 2u64;
    while legendre(z, p) != p - 1 {
        z += 1;
        if z >= p {
            return None;
        }
    }
    let mut c = pow_mod(z, q, p);
    let mut r = pow_mod(a, (q + 1) / 2, p);
    let mut t = pow_mod(a, q, p);
    let mut m = s;
    while t != 1 {
        let mut i = 1u32;
        let mut t2 = mul_mod(t, t, p);
        while i < m && t2 != 1 {
            t2 = mul_mod(t2, t2, p);
            i += 1;
        }
        if i == m {
            return None;
        }
        let exp = 1u64 << (m - i - 1);
        let b = pow_mod(c, exp, p);
        r = mul_mod(r, b, p);
        c = mul_mod(b, b, p);
        t = mul_mod(t, c, p);
        m = i;
    }
    Some(r)
}

/// Residue classes `t1, t2` such that `(base + t)² ≡ N (mod p)`, expressed as
/// offsets relative to the first cell of the sieve. `None` when `N` is not a QR mod `p`.
pub fn get_sieve_residues(n: &BigInt, p: u32, base: &BigInt) -> [Option<u64>; 2] {
    let p64 = p as u64;
    let n_mod = mod_u64(n, p64);
    let qr = match mod_sqrt(n_mod, p64) {
        Some(q) => q,
        None => return [None, None],
    };
    let res = mod_u64(base, p64);
    let t1 = (qr + p64 - res) % p64;
    let t2 = ((p64 - qr) % p64 + p64 - res) % p64;
    [Some(t1), Some(t2)]
}

// ---------------------------------------------------------------------------
// Linear algebra over GF(2)
// ---------------------------------------------------------------------------

/// In-place row reduction of a binary matrix to reduced row echelon form.
/// Returns the pivot column for every row (or `None` for zero rows).
pub fn row_reduce(mat: &mut [Vec<u8>]) -> Vec<Option<usize>> {
    let rows = mat.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = mat[0].len();
    let mut row_pivots: Vec<Option<usize>> = vec![None; rows];
    let mut rank = 0usize;
    for col in 0..cols {
        let mut pivot = None;
        for r in rank..rows {
            if mat[r][col] == 1 {
                pivot = Some(r);
                break;
            }
        }
        let Some(p) = pivot else { continue };
        mat.swap(rank, p);
        for r in 0..rows {
            if r != rank && mat[r][col] == 1 {
                for c in 0..cols {
                    mat[r][c] ^= mat[rank][c];
                }
            }
        }
        row_pivots[rank] = Some(col);
        rank += 1;
        if rank == rows {
            break;
        }
    }
    row_pivots
}

/// Basis of the null space of a matrix already in RREF. Each basis vector is a list
/// of column indices set to 1.
pub fn null_space_basis(mat: &[Vec<u8>], row_pivots: &[Option<usize>]) -> Vec<Vec<usize>> {
    if mat.is_empty() || mat[0].is_empty() {
        return Vec::new();
    }
    let cols = mat[0].len();
    let mut pivot_cols = vec![false; cols];
    for p in row_pivots.iter().flatten() {
        pivot_cols[*p] = true;
    }
    let mut basis = Vec::new();
    for free in 0..cols {
        if pivot_cols[free] {
            continue;
        }
        let mut vec = vec![free];
        for (r, p) in row_pivots.iter().enumerate() {
            if let Some(pcol) = p {
                if mat[r][free] == 1 {
                    vec.push(*pcol);
                }
            }
        }
        basis.push(vec);
    }
    basis
}

#[derive(Debug, Clone)]
pub struct Factorization {
    pub a: BigInt,
    pub b: BigInt,
    pub p: BigInt,
    pub q: BigInt,
    /// Number of collected relations combined into the square congruence.
    pub combined: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinalgError {
    /// No smooth relation passed verification.
    NoRelations { bad: usize },
    /// Not enough independent relations / primes.
    InsufficientRelations { bad: usize },
    /// Nullspace vectors did not yield a nontrivial factor.
    NoNontrivialFactor,
}

/// Build the exponent matrix, verify relations, reduce over GF(2) and try to extract
/// a nontrivial factorization of `n`.
pub fn analyze(
    relations: &[i64],
    factor_base: &[i64],
    n: &BigInt,
    base: &BigInt,
) -> Result<Factorization, LinalgError> {
    if factor_base.is_empty() {
        return Err(LinalgError::NoRelations { bad: 0 });
    }
    let max_relations = factor_base.len() + 64;
    let mut xs: Vec<BigInt> = Vec::new();
    let mut mat: Vec<Vec<u8>> = Vec::new();
    let mut bad = 0usize;

    for &r in relations {
        let xx = base + BigInt::from(r);
        let yy = &xx * &xx - n;
        let mut row = Vec::with_capacity(factor_base.len());
        row.push(if yy.sign() == num_bigint::Sign::Minus {
            1
        } else {
            0
        });
        for &p in &factor_base[1..] {
            let pm = mod_u64(&yy, p as u64);
            row.push(if pm == 0 { 1 } else { 0 });
        }
        // Verify that yy is actually smooth over the factor base.
        let mut curr = yy.clone();
        for (j, &bit) in row.iter().enumerate() {
            if bit == 1 {
                curr /= BigInt::from(factor_base[j]);
            }
        }
        if curr == BigInt::one() {
            xs.push(xx);
            mat.push(row);
        } else {
            bad += 1;
        }
        if xs.len() >= max_relations {
            break;
        }
    }

    if mat.is_empty() {
        return Err(LinalgError::NoRelations { bad });
    }

    // Transpose: rows = factor base primes, columns = relations.
    let cols = mat[0].len();
    let mut mat_t: Vec<Vec<u8>> = vec![vec![0u8; mat.len()]; cols];
    for j in 0..cols {
        for i in 0..mat.len() {
            mat_t[j][i] = mat[i][j];
        }
    }
    let mut pruned_fb: Vec<i64> = Vec::new();
    let mut pruned_mat: Vec<Vec<u8>> = Vec::new();
    for (i, row) in mat_t.into_iter().enumerate() {
        if row.contains(&1) {
            pruned_fb.push(factor_base[i]);
            pruned_mat.push(row);
        }
    }
    if pruned_mat.is_empty() || pruned_mat.len() >= pruned_mat[0].len() {
        return Err(LinalgError::InsufficientRelations { bad });
    }

    // Keep the original matrix for exponent computations, reduce a copy over GF(2).
    let mut reduced = pruned_mat.clone();
    let pivots = row_reduce(&mut reduced);
    let basis = null_space_basis(&reduced, &pivots);

    for null_vec in basis {
        // a = product of x values modulo n
        let mut a = BigInt::one();
        for &idx in &null_vec {
            a = (a * &xs[idx]) % n;
        }
        a = a.abs();

        // Exponent vector for b: half the column sum of each factor-base row
        // over the selected relations.
        let mut exp_b: Vec<u32> = Vec::with_capacity(pruned_mat.len());
        let mut valid_square = true;
        for row in &pruned_mat {
            let mut sum = 0u32;
            for &j in &null_vec {
                if row[j] == 1 {
                    sum += 1;
                }
            }
            if sum % 2 != 0 {
                valid_square = false;
                break;
            }
            exp_b.push(sum / 2);
        }
        if !valid_square {
            continue;
        }

        let mut b = BigInt::one();
        for (i, &e) in exp_b.iter().enumerate() {
            let factor = pruned_fb[i];
            if e == 0 || factor <= 1 {
                continue;
            }
            let pow = BigInt::from(factor).modpow(&BigInt::from(e), n);
            b = (b * pow) % n;
        }

        if a == b {
            continue;
        }
        let sum = &a + &b;
        let diff = (&a - &b).abs();
        let candidates = [sum.gcd(n), diff.gcd(n)];
        for p in candidates {
            if p > BigInt::one() && &p < n {
                let q = n / &p;
                return Ok(Factorization {
                    a,
                    b,
                    p,
                    q,
                    combined: null_vec.len(),
                });
            }
        }
    }
    Err(LinalgError::NoNontrivialFactor)
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_traits::Zero;

    #[test]
    fn primes() {
        let p = primes_up_to(30);
        assert_eq!(p, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn integer_sqrt() {
        let cases = [
            ("0", "0"),
            ("1", "1"),
            ("2", "1"),
            ("3", "1"),
            ("4", "2"),
            ("15", "3"),
            ("16", "4"),
            ("853972440679", "924106"),
        ];
        for (n, r) in cases {
            let n: BigInt = n.parse().unwrap();
            assert_eq!(isqrt(&n), r.parse::<BigInt>().unwrap(), "isqrt({n})");
        }
        // Perfect square with many digits
        let big: BigInt = "123456789012345678901234567890".parse().unwrap();
        let sq = &big * &big;
        assert_eq!(isqrt(&sq), big);
    }

    #[test]
    fn modular_sqrt() {
        for p in [3u64, 5, 7, 11, 13, 17, 97, 1009] {
            for a in 0..p.min(40) {
                let leg = legendre(a, p);
                let root = mod_sqrt(a, p);
                if leg == p - 1 {
                    assert!(root.is_none(), "a={a} p={p}");
                } else if let Some(r) = root {
                    assert_eq!((r * r) % p, a % p, "a={a} p={p} r={r}");
                }
            }
        }
        assert_eq!(mod_sqrt(1, 2), Some(1));
        assert_eq!(mod_sqrt(0, 2), Some(0));
    }

    #[test]
    fn sieve_residues() {
        let n: BigInt = 8051u32.into();
        let base = isqrt(&n);
        // 8051 mod 3 = ... 8+0+5+1=14 -> 2 (mod 3), non-residue.
        assert_eq!(get_sieve_residues(&n, 3, &base), [None, None]);
        // 8051 mod 5 = 1, roots ±1. base=89 mod5=4. t1=(1-4)%5=2; t2=(-1-4)%5=0.
        let [t1, t2] = get_sieve_residues(&n, 5, &base);
        assert_eq!((t1, t2), (Some(2), Some(0)));
    }

    #[test]
    fn rref_nullspace() {
        // Matrix over GF(2): rows [1 1 0], [0 1 1]
        let mut mat = vec![vec![1u8, 1, 0], vec![0, 1, 1]];
        let pivots = row_reduce(&mut mat);
        assert_eq!(pivots, vec![Some(0), Some(1)]);
        let basis = null_space_basis(&mat, &pivots);
        assert_eq!(basis.len(), 1);
        // Null vector should be [1,1,1] (all three columns)
        assert_eq!(basis[0], vec![2, 0, 1]);
    }

    #[test]
    fn factor_8051() {
        let n: BigInt = 8051u32.into();
        let base = isqrt(&n);
        let primes = primes_up_to(100);
        let mut factor_base: Vec<i64> = vec![-1];
        for &p in &primes {
            if mod_sqrt(mod_u64(&n, p as u64), p as u64).is_some() {
                factor_base.push(p as i64);
            }
        }
        // Collect smooth relations by brute force around the base.
        let mut relations = Vec::new();
        for r in -60i64..=120 {
            let x = &base + BigInt::from(r);
            let mut y = &x * &x - &n;
            if y == BigInt::zero() {
                continue;
            }
            if y.sign() == num_bigint::Sign::Minus {
                y = -y;
            }
            for &p in &factor_base[1..] {
                let bp = BigInt::from(p);
                while (&y % &bp).is_zero() {
                    y /= &bp;
                }
            }
            if y == BigInt::one() {
                relations.push(r);
            }
        }
        assert!(
            relations.len() > factor_base.len() + 2,
            "relations {relations:?}"
        );
        let result = analyze(&relations, &factor_base, &n, &base).expect("factorization");
        assert_eq!(&result.p * &result.q, n);
        assert!(result.p > BigInt::one() && result.q > BigInt::one());
    }

    #[test]
    fn no_nontrivial_factor_for_prime() {
        // A prime with no smooth relation should return an error rather than panic.
        let n: BigInt = 101u32.into();
        let base = isqrt(&n);
        assert!(analyze(&[], &[-1], &n, &base).is_err());
        assert!(analyze(&[1, 2], &[-1, 2], &n, &base).is_err());
    }
}
