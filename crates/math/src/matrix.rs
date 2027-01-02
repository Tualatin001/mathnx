//! Complex numbers, matrix multiplication, formatting and share-link encoding.

use crate::{clamp, format_js_number};

pub const MAX_DIM: usize = 7;
pub const MAX_CELLS: usize = MAX_DIM * MAX_DIM;

/// A complex number `re + im*j`.
pub type Cnum = [f64; 2];

pub fn c_add(a: Cnum, b: Cnum) -> Cnum {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn c_mul(a: Cnum, b: Cnum, complex: bool) -> Cnum {
    if complex {
        [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
    } else {
        [a[0] * b[0], a[1] * b[1]]
    }
}

pub fn c_conj(a: Cnum) -> Cnum {
    [a[0], -a[1]]
}

/// Format a number using the Indian digit grouping (`en-IN`) with at most four
/// fraction digits and no trailing zeros, matching the original `Intl.NumberFormat`.
pub fn format_decimal(value: f64) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    let negative = value < 0.0;
    let abs = value.abs();
    let mut s = format!("{:.*}", 4, abs);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    let (int_part, frac_part) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s, None),
    };
    let grouped = group_indian(&int_part);
    let mut out = String::new();
    if negative && (abs > 0.0 || grouped != "0") {
        out.push('-');
    }
    out.push_str(&grouped);
    if let Some(frac) = frac_part {
        out.push('.');
        out.push_str(&frac);
    }
    out
}

fn group_indian(digits: &str) -> String {
    let bytes = digits.as_bytes();
    if bytes.len() <= 3 {
        return digits.to_string();
    }
    let tail = &digits[digits.len() - 3..];
    let head = &digits[..digits.len() - 3];
    let mut groups: Vec<&str> = Vec::new();
    let mut end = head.len();
    while end > 2 {
        groups.push(&head[end - 2..end]);
        end -= 2;
    }
    if end > 0 {
        groups.push(&head[..end]);
    }
    groups.reverse();
    format!("{},{}", groups.join(","), tail)
}

/// Format a number with at most 4 fraction digits (no Indian grouping).
pub fn format_plain(value: f64, max_digits: usize) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    let mut s = format!("{:.*}", max_digits, value);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" {
        s = "0".to_string();
    }
    s
}

fn drop_if_one(num: f64) -> String {
    if (num.abs() - 1.0).abs() < 1e-12 {
        String::new()
    } else {
        format_decimal(num.abs())
    }
}

fn sign_of(num: f64, drop_plus: bool) -> &'static str {
    if num > 0.0 {
        if drop_plus {
            ""
        } else {
            "+"
        }
    } else {
        "-"
    }
}

/// Format a complex (or real) number the way the matrix inputs and outputs display it.
pub fn number_to_string(num: Cnum, complex: bool) -> String {
    if complex {
        if num[0].abs() > 1e-12 && num[1].abs() > 1e-12 {
            format!(
                "{}{}{}j",
                format_decimal(num[0]),
                sign_of(num[1], false),
                drop_if_one(num[1])
            )
        } else if num[1].abs() > 1e-12 {
            format!("{}{}j", sign_of(num[1], true), drop_if_one(num[1]))
        } else {
            format_decimal(num[0])
        }
    } else {
        format_decimal(num[0])
    }
}

/// JavaScript-like `parseFloat`: parse the longest numeric prefix, returning NaN when
/// there is none.
pub fn js_parse_float(input: &str) -> f64 {
    let s = input.trim_start();
    if s.is_empty() {
        return f64::NAN;
    }
    let bytes = s.as_bytes();
    let mut i = 0;
    if bytes[i] == b'+' || bytes[i] == b'-' {
        i += 1;
    }
    let start_digits = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let mut has_digits = i > start_digits;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        has_digits = has_digits || i > frac_start;
    }
    if !has_digits {
        return f64::NAN;
    }
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let save = i;
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            i = save;
        }
    }
    s[..i].parse::<f64>().unwrap_or(f64::NAN)
}

/// Parsed imaginary literal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParsedImaginary {
    pub is_complex: bool,
    pub value: f64,
    pub invalid: bool,
}

pub fn parse_imaginary(token: &str) -> ParsedImaginary {
    let str = token.trim();
    let is_complex = str.ends_with('j');
    let mut stripped = if is_complex {
        str[..str.len() - 1].trim().to_string()
    } else {
        str.to_string()
    };
    if is_complex && (stripped.is_empty() || stripped == "+" || stripped == "-") {
        stripped.push('1');
    }
    let value = js_parse_float(&stripped);
    let invalid = (!is_complex && (stripped.is_empty() || stripped == "+" || stripped == "-"))
        || value.is_nan()
        || stripped.ends_with('.');
    ParsedImaginary {
        is_complex,
        value,
        invalid,
    }
}

/// Split an input like `"3-4j"` into summands at `+`/`-` boundaries.
fn split_summands(input: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = input.as_bytes();
    let mut start = 0usize;
    for i in 1..bytes.len() {
        if bytes[i] == b'+' || bytes[i] == b'-' {
            out.push(&input[start..i]);
            start = i;
        }
    }
    out.push(&input[start..]);
    out
}

/// Parse user input for a matrix cell into `[re, im]`.
///
/// Accepts `a`, `a+bj`, `a-bj`, `bj`, `j`, `-j`, also in real mode. Invalid input
/// returns `None`. Unlike the original, pure real input is accepted in complex mode too.
pub fn parse_complex_input(input: &str) -> Option<Cnum> {
    let value = input.trim();
    if value.is_empty() {
        return None;
    }
    let summands = split_summands(value);
    if summands.is_empty() || summands.len() > 2 {
        return None;
    }
    let dims: Vec<ParsedImaginary> = summands.iter().map(|s| parse_imaginary(s)).collect();
    if dims.iter().any(|d| d.invalid) {
        return None;
    }
    if dims.len() == 1 {
        return if dims[0].is_complex {
            Some([0.0, dims[0].value])
        } else {
            Some([dims[0].value, 0.0])
        };
    }
    // Two summands: exactly one must be imaginary.
    let complex_count = dims.iter().filter(|d| d.is_complex).count();
    if complex_count != 1 {
        return None;
    }
    let real = dims.iter().find(|d| !d.is_complex).unwrap().value;
    let imag = dims.iter().find(|d| d.is_complex).unwrap().value;
    Some([real, imag])
}

/// Multiply matrix A (`rows_a x cols_a`) by matrix B (`cols_a x cols_b`). Values are
/// stored in a 7x7 grid indexed `row * MAX_DIM + col`.
pub fn multiply_matrices(
    rows_a: usize,
    cols_a: usize,
    cols_b: usize,
    values_a: &[Cnum],
    values_b: &[Cnum],
    complex: bool,
) -> Vec<Cnum> {
    let mut result = Vec::with_capacity(rows_a * cols_b);
    for r in 0..rows_a {
        for c in 0..cols_b {
            let mut sum = [0.0, 0.0];
            for x in 0..cols_a {
                let a = values_a[r * MAX_DIM + x];
                let b = values_b[x * MAX_DIM + c];
                sum = c_add(sum, c_mul(a, b, complex));
            }
            result.push(sum);
        }
    }
    result
}

/// Compute a single entry of the product.
pub fn multiply_entry(
    cols_a: usize,
    row: usize,
    col: usize,
    values_a: &[Cnum],
    values_b: &[Cnum],
    complex: bool,
) -> Cnum {
    let mut sum = [0.0, 0.0];
    for x in 0..cols_a {
        sum = c_add(
            sum,
            c_mul(
                values_a[row * MAX_DIM + x],
                values_b[x * MAX_DIM + col],
                complex,
            ),
        );
    }
    sum
}

/// Swap A and B, transpose both and conjugate their entries. This transposes the result:
/// `(A^H B^H) = (B A)^H`... in the original tool the result is transposed by swapping the
/// operands and conjugating each entry.
pub fn transpose_conjugate_swap(
    rows_a: usize,
    cols_a: usize,
    cols_b: usize,
    values_a: &[Cnum],
    values_b: &[Cnum],
) -> (usize, usize, usize, Vec<Cnum>, Vec<Cnum>) {
    let mut new_a = vec![[0.0, 0.0]; MAX_CELLS];
    let mut new_b = vec![[0.0, 0.0]; MAX_CELLS];
    for num in 0..MAX_CELLS {
        let column = num % MAX_DIM;
        let row = num / MAX_DIM;
        new_a[num] = c_conj(values_b[column * MAX_DIM + row]);
        new_b[num] = c_conj(values_a[column * MAX_DIM + row]);
    }
    let old_rows_a = rows_a;
    let rows_b = cols_a;
    let new_rows_a = cols_b;
    let new_cols_a = rows_b;
    let new_cols_b = old_rows_a;
    (new_rows_a, new_cols_a, new_cols_b, new_a, new_b)
}

/// Focused result cell, optionally inside an expanded 2x2 complex tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Focus {
    pub row: usize,
    pub column: usize,
    pub subrow: usize,
    pub subcolumn: usize,
}

/// Complete matrix state for share-link serialization.
#[derive(Debug, Clone)]
pub struct ShareState {
    pub rows_a: usize,
    pub columns_a: usize,
    pub columns_b: usize,
    pub focus: Option<Focus>,
    pub grid_align: bool,
    pub complex: bool,
    pub complex_as_matrix: bool,
    pub values_a: Vec<Cnum>,
    pub values_b: Vec<Cnum>,
}

impl ShareState {
    /// Encode to the original hash format:
    /// `rowsA:columnsA:columnsB:focus+1[acm];valuesA*valuesB`.
    pub fn encode_hash(&self) -> String {
        let focus = match self.focus {
            Some(f) => f.row * self.columns_b + f.column + 1,
            None => 0,
        };
        let mut s = format!(
            "{}:{}:{}:{}{}{}{};",
            self.rows_a,
            self.columns_a,
            self.columns_b,
            focus,
            if self.grid_align { "a" } else { "" },
            if self.complex { "c" } else { "" },
            if self.complex_as_matrix { "m" } else { "" },
        );
        for (i, v) in self.values_a.iter().take(MAX_CELLS).enumerate() {
            if i > 0 {
                s.push(';');
            }
            s.push_str(&format_js_number(v[0]));
            s.push(',');
            s.push_str(&format_js_number(v[1]));
        }
        s.push('*');
        for (i, v) in self.values_b.iter().take(MAX_CELLS).enumerate() {
            if i > 0 {
                s.push(';');
            }
            s.push_str(&format_js_number(v[0]));
            s.push(',');
            s.push_str(&format_js_number(v[1]));
        }
        s
    }

    /// Decode a hash produced by [`encode_hash`]. Returns `None` when invalid.
    pub fn decode_hash(hash: &str) -> Option<Self> {
        let (left, right) = match hash.split_once('*') {
            Some((l, r)) => (l, r),
            None => (hash, ""),
        };
        let mut fields = left.splitn(4, ':');
        let rows_a: usize = fields.next()?.parse().ok()?;
        let columns_a: usize = fields.next()?.parse().ok()?;
        let columns_b: usize = fields.next()?.parse().ok()?;
        let tail = fields.next()?;

        let digit_end = tail
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(tail.len());
        if digit_end == 0 {
            return None;
        }
        let focus_raw: usize = tail[..digit_end].parse().ok()?;
        let mut rest = &tail[digit_end..];
        let mut grid_align = false;
        let mut complex = false;
        let mut complex_as_matrix = false;
        for flag in ["a", "c", "m"] {
            if rest.starts_with(flag) || rest.starts_with(&flag.to_ascii_uppercase()) {
                match flag {
                    "a" => grid_align = true,
                    "c" => complex = true,
                    _ => complex_as_matrix = true,
                }
                rest = &rest[1..];
            }
        }
        let values_a_str = rest.strip_prefix(';').unwrap_or(rest);
        let values_b_str = right.strip_prefix('*').unwrap_or(right);

        let parse_values = |s: &str| -> Vec<Cnum> {
            let mut out = vec![[0.0, 0.0]; MAX_CELLS];
            if s.is_empty() {
                return out;
            }
            for (i, item) in s.split(';').enumerate() {
                if i >= MAX_CELLS {
                    break;
                }
                let mut parts = item.split(',');
                let re_s = parts.next().unwrap_or("");
                let im_s = parts.next().unwrap_or("");
                let re = if re_s.trim().is_empty() {
                    0.0
                } else {
                    let v = js_parse_float(re_s);
                    if v.is_nan() {
                        0.0
                    } else {
                        v
                    }
                };
                let im = if im_s.trim().is_empty() {
                    0.0
                } else {
                    let v = js_parse_float(im_s);
                    if v.is_nan() {
                        0.0
                    } else {
                        v
                    }
                };
                out[i] = [re, im];
            }
            out
        };

        let values_a = parse_values(values_a_str);
        let values_b = parse_values(values_b_str);

        let valid = rows_a >= 1
            && rows_a <= MAX_DIM
            && columns_a >= 1
            && columns_a <= MAX_DIM
            && columns_b >= 1
            && columns_b <= MAX_DIM
            && focus_raw <= rows_a * columns_b;
        if !valid {
            return None;
        }
        let focus = if focus_raw == 0 {
            None
        } else {
            let f = focus_raw - 1;
            Some(Focus {
                column: f % columns_b,
                row: f / columns_b,
                subrow: 0,
                subcolumn: 0,
            })
        };
        Some(Self {
            rows_a,
            columns_a,
            columns_b,
            focus,
            grid_align,
            complex,
            complex_as_matrix,
            values_a,
            values_b,
        })
    }
}

/// Clamp a matrix dimension to the valid range.
pub fn clamp_dim(v: i64, limit: usize) -> usize {
    clamp(v as f64, 1.0, limit as f64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indian_grouping() {
        assert_eq!(format_decimal(1234567.89), "12,34,567.89");
        assert_eq!(format_decimal(-1000.0), "-1,000");
        assert_eq!(format_decimal(0.25), "0.25");
        assert_eq!(format_decimal(1.0 / 3.0), "0.3333");
        assert_eq!(format_decimal(123.0), "123");
    }

    #[test]
    fn complex_formatting() {
        assert_eq!(number_to_string([3.0, 4.0], true), "3+4j");
        assert_eq!(number_to_string([3.0, -4.0], true), "3-4j");
        assert_eq!(number_to_string([0.0, 1.0], true), "j");
        assert_eq!(number_to_string([0.0, -1.0], true), "-j");
        assert_eq!(number_to_string([2.0, 0.0], true), "2");
        assert_eq!(number_to_string([2.0, 3.0], false), "2");
    }

    #[test]
    fn parsing() {
        assert_eq!(parse_complex_input("3+4j"), Some([3.0, 4.0]));
        assert_eq!(parse_complex_input("3-4j"), Some([3.0, -4.0]));
        assert_eq!(parse_complex_input("4j"), Some([0.0, 4.0]));
        assert_eq!(parse_complex_input("j"), Some([0.0, 1.0]));
        assert_eq!(parse_complex_input("-j"), Some([0.0, -1.0]));
        assert_eq!(parse_complex_input("5"), Some([5.0, 0.0]));
        assert_eq!(parse_complex_input("-2.5"), Some([-2.5, 0.0]));
        assert_eq!(parse_complex_input("3+4"), None);
        assert_eq!(parse_complex_input("1+2j+3j"), None);
        assert_eq!(parse_complex_input("1."), None);
        assert_eq!(parse_complex_input(""), None);
    }

    #[test]
    fn multiplication_real_and_complex() {
        let mut a = vec![[0.0; 2]; MAX_CELLS];
        let mut b = vec![[0.0; 2]; MAX_CELLS];
        a[0] = [1.0, 2.0];
        a[1] = [3.0, 4.0];
        b[0] = [5.0, 6.0];
        b[MAX_DIM] = [7.0, 8.0];
        let res = multiply_entry(2, 0, 0, &a, &b, true);
        // (1+2j)(5+6j) + (3+4j)(7+8j) = (-7+16j) + (-11+52j) = -18+68j
        assert_eq!(res, [-18.0, 68.0]);
        let real = multiply_entry(2, 0, 0, &a, &b, false);
        assert_eq!(real, [1.0 * 5.0 + 3.0 * 7.0, 2.0 * 6.0 + 4.0 * 8.0]);
    }

    #[test]
    fn hash_roundtrip() {
        let mut state = ShareState {
            rows_a: 2,
            columns_a: 3,
            columns_b: 2,
            focus: Some(Focus {
                row: 1,
                column: 1,
                subrow: 0,
                subcolumn: 0,
            }),
            grid_align: true,
            complex: true,
            complex_as_matrix: false,
            values_a: vec![[0.0, 0.0]; MAX_CELLS],
            values_b: vec![[0.0, 0.0]; MAX_CELLS],
        };
        state.values_a[0] = [3.0, 4.0];
        state.values_a[1] = [-1.5, 0.25];
        state.values_b[0] = [5.0, -2.0];
        let hash = state.encode_hash();
        let decoded = ShareState::decode_hash(&hash).expect("decode");
        assert_eq!(decoded.rows_a, 2);
        assert_eq!(decoded.columns_a, 3);
        assert_eq!(decoded.columns_b, 2);
        assert_eq!(decoded.focus.unwrap().row, 1);
        assert_eq!(decoded.focus.unwrap().column, 1);
        assert!(decoded.grid_align && decoded.complex && !decoded.complex_as_matrix);
        assert_eq!(decoded.values_a[0], [3.0, 4.0]);
        assert_eq!(decoded.values_a[1], [-1.5, 0.25]);
        assert_eq!(decoded.values_b[0], [5.0, -2.0]);
        assert!(ShareState::decode_hash("9:3:3:0;*").is_none());
    }

    #[test]
    fn transpose_swap_result() {
        let mut a = vec![[0.0; 2]; MAX_CELLS];
        let mut b = vec![[0.0; 2]; MAX_CELLS];
        a[0] = [1.0, 1.0];
        a[1] = [2.0, 0.0];
        a[MAX_DIM] = [3.0, 0.0];
        b[0] = [4.0, 0.0];
        b[1] = [5.0, 0.0];
        b[MAX_DIM] = [6.0, 0.0];
        b[MAX_DIM + 1] = [7.0, 0.0];
        let (ra, ca, cb, na, nb) = transpose_conjugate_swap(2, 2, 2, &a, &b);
        assert_eq!((ra, ca, cb), (2, 2, 2));
        // new A[0,0] = conj(B[0,0]); new B[0,0] = conj(A[0,0])
        assert_eq!(na[0], [4.0, 0.0]);
        assert_eq!(nb[0], [1.0, -1.0]);
        // new A[0,1] = conj(B[1,0]) -> B row1 col0 originally b[MAX_DIM] = 6
        assert_eq!(na[1], [6.0, 0.0]);
    }
}
