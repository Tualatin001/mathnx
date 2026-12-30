//! Small expression evaluator + template renderer used by YAML task templates
//! and the Studio graph engine.
//!
//! Grammar: + - * / % ^, unary sign, parentheses, function calls, constants.
//! Variables are read from a `BTreeMap<String, f64>`.

use std::collections::BTreeMap;

pub fn eval_expr(src: &str, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    let mut p = Parser::new(src, vars);
    let v = p.parse_expr()?;
    p.skip_ws();
    if p.pos < p.chars.len() {
        return Err(format!("unexpected token at {} in '{src}'", p.pos));
    }
    Ok(v)
}

/// Render `{{ expr }}` placeholders in a template string.
pub fn render_template(src: &str, vars: &BTreeMap<String, f64>) -> Result<String, String> {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while let Some(start) = rest.find("{{") {
        // LaTeX outer braces can create a literal `{{{placeholder}}` run:
        // treat the first `{` as literal and start the placeholder one char later.
        if rest[start + 2..].starts_with('{') {
            out.push_str(&rest[..start + 1]);
            rest = &rest[start + 1..];
            continue;
        }
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return Ok(out);
        };
        let expr = after[..end].trim();
        let val = eval_expr(expr, vars)
            .map_err(|e| format!("{e} (in template expr '{{{{ {expr} }}}}')"))?;
        out.push_str(&fmt_num(val));
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "?".into();
    }
    let r = v.round();
    if (v - r).abs() < 1e-9 && r.abs() < 1e15 {
        return format!("{}", r as i64);
    }
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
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

fn factorial(n: i64) -> f64 {
    if !(0..=20).contains(&n) {
        return f64::NAN;
    }
    let mut r = 1.0f64;
    for i in 2..=n {
        r *= i as f64;
    }
    r
}

fn comb_i64(n: i64, k: i64) -> f64 {
    if k < 0 || k > n || n < 0 {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut r = 1.0f64;
    for i in 1..=k {
        r = r * (n - k + i) as f64 / i as f64;
    }
    r.round()
}

fn modpow_i64(mut base: i64, mut exp: i64, m: i64) -> f64 {
    if m <= 0 {
        return f64::NAN;
    }
    base = base.rem_euclid(m);
    let mut res = 1i64 % m;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base).rem_euclid(m);
        }
        base = (base * base).rem_euclid(m);
        exp >>= 1;
    }
    res as f64
}

fn totient_i64(n: i64) -> f64 {
    if n <= 0 {
        return 0.0;
    }
    let mut x = n;
    let mut result = n;
    let mut p = 2;
    while p * p <= x {
        if x % p == 0 {
            while x % p == 0 {
                x /= p;
            }
            result -= result / p;
        }
        p += 1;
    }
    if x > 1 {
        result -= result / x;
    }
    result as f64
}

fn divisor_count_i64(n: i64) -> f64 {
    if n <= 0 {
        return 0.0;
    }
    let mut x = n;
    let mut count = 1i64;
    let mut p = 2;
    while p * p <= x {
        if x % p == 0 {
            let mut e = 0;
            while x % p == 0 {
                x /= p;
                e += 1;
            }
            count *= e + 1;
        }
        p += 1;
    }
    if x > 1 {
        count *= 2;
    }
    count as f64
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    vars: &'a BTreeMap<String, f64>,
}

impl<'a> Parser<'a> {
    fn new(src: &str, vars: &'a BTreeMap<String, f64>) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
            vars,
        }
    }
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }
    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_term()?;
        while let Some(c) = self.peek() {
            match c {
                '+' => {
                    self.pos += 1;
                    lhs += self.parse_term()?;
                }
                '-' => {
                    self.pos += 1;
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }
    fn parse_term(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_unary()?;
        while let Some(c) = self.peek() {
            match c {
                '*' => {
                    self.pos += 1;
                    lhs *= self.parse_unary()?;
                }
                '/' => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs /= rhs;
                }
                '%' => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs %= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }
    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }
    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_primary()?;
        if self.peek() == Some('^') {
            self.pos += 1;
            let exp = self.parse_unary()?;
            return Ok(base.powf(exp));
        }
        Ok(base)
    }
    fn parse_primary(&mut self) -> Result<f64, String> {
        self.skip_ws();
        let Some(c) = self.chars.get(self.pos).copied() else {
            return Err("unexpected end of expression".into());
        };
        if c == '(' {
            self.pos += 1;
            let v = self.parse_expr()?;
            self.skip_ws();
            if self.chars.get(self.pos) != Some(&')') {
                return Err("missing ')'".into());
            }
            self.pos += 1;
            return Ok(v);
        }
        if c.is_ascii_digit() || c == '.' {
            let start = self.pos;
            while self.pos < self.chars.len()
                && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
            {
                self.pos += 1;
            }
            let s: String = self.chars[start..self.pos].iter().collect();
            return s.parse::<f64>().map_err(|_| format!("bad number '{s}'"));
        }
        if c.is_alphabetic() || c == '_' {
            let start = self.pos;
            while self.pos < self.chars.len()
                && (self.chars[self.pos].is_alphanumeric() || self.chars[self.pos] == '_')
            {
                self.pos += 1;
            }
            let name: String = self.chars[start..self.pos].iter().collect();
            self.skip_ws();
            if self.chars.get(self.pos) == Some(&'(') {
                self.pos += 1;
                let mut args = Vec::new();
                loop {
                    self.skip_ws();
                    if self.chars.get(self.pos) == Some(&')') {
                        self.pos += 1;
                        break;
                    }
                    args.push(self.parse_expr()?);
                    self.skip_ws();
                    match self.chars.get(self.pos) {
                        Some(&',') => {
                            self.pos += 1;
                        }
                        Some(&')') => {
                            self.pos += 1;
                            break;
                        }
                        _ => return Err(format!("bad function arguments for {name}")),
                    }
                }
                return call_fn(&name, &args);
            }
            if let Some(v) = self.vars.get(&name) {
                return Ok(*v);
            }
            return match name.as_str() {
                "pi" => Ok(std::f64::consts::PI),
                "tau" => Ok(std::f64::consts::TAU),
                "e" => Ok(std::f64::consts::E),
                _ => Err(format!("unknown variable '{name}'")),
            };
        }
        Err(format!("unexpected char '{c}'"))
    }
}

fn call_fn(name: &str, args: &[f64]) -> Result<f64, String> {
    let a = |i: usize| {
        args.get(i)
            .copied()
            .ok_or_else(|| format!("{name}: missing arg {i}"))
    };
    match name {
        "sqrt" => Ok(a(0)?.sqrt()),
        "cbrt" => Ok(a(0)?.cbrt()),
        "abs" => Ok(a(0)?.abs()),
        "sin" => Ok(a(0)?.sin()),
        "cos" => Ok(a(0)?.cos()),
        "tan" => Ok(a(0)?.tan()),
        "sec" => Ok(1.0 / a(0)?.cos()),
        "csc" => Ok(1.0 / a(0)?.sin()),
        "cot" => Ok(1.0 / a(0)?.tan()),
        "sinh" => Ok(a(0)?.sinh()),
        "cosh" => Ok(a(0)?.cosh()),
        "tanh" => Ok(a(0)?.tanh()),
        "asin" => Ok(a(0)?.asin()),
        "acos" => Ok(a(0)?.acos()),
        "atan" => Ok(a(0)?.atan()),
        "atan2" => Ok(a(0)?.atan2(a(1)?)),
        "ln" | "log" => Ok(a(0)?.ln()),
        "log2" => Ok(a(0)?.log2()),
        "log10" => Ok(a(0)?.log10()),
        "exp" => Ok(a(0)?.exp()),
        "floor" => Ok(a(0)?.floor()),
        "ceil" => Ok(a(0)?.ceil()),
        "round" => Ok(a(0)?.round()),
        "sign" => Ok(a(0)?.signum()),
        "pow" => Ok(a(0)?.powf(a(1)?)),
        "hypot" => Ok(a(0)?.hypot(a(1)?)),
        "min" => Ok(a(0)?.min(a(1)?)),
        "max" => Ok(a(0)?.max(a(1)?)),
        "gcd" => Ok(gcd_i64(a(0)? as i64, a(1)? as i64) as f64),
        "lcm" => {
            let g = gcd_i64(a(0)? as i64, a(1)? as i64);
            if g == 0 {
                Ok(0.0)
            } else {
                Ok(((a(0)? as i64 * a(1)? as i64) / g).abs() as f64)
            }
        }
        "mod" => {
            let m = a(1)?;
            if m == 0.0 {
                Ok(f64::NAN)
            } else {
                Ok(a(0)?.rem_euclid(m))
            }
        }
        "modpow" => Ok(modpow_i64(a(0)? as i64, a(1)? as i64, a(2)? as i64)),
        "comb" => Ok(comb_i64(a(0)? as i64, a(1)? as i64)),
        "fact" => Ok(factorial(a(0)? as i64)),
        "totient" => Ok(totient_i64(a(0)? as i64)),
        "divisors" => Ok(divisor_count_i64(a(0)? as i64)),
        "modinv" => {
            let (aa, m) = (a(0)? as i64, a(1)? as i64);
            if m <= 0 {
                return Ok(f64::NAN);
            }
            for x in 1..m {
                if (aa * x).rem_euclid(m) == 1 {
                    return Ok(x as f64);
                }
            }
            Ok(f64::NAN)
        }
        _ => Err(format!("unknown function '{name}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn arithmetic_and_precedence() {
        let v = vars(&[]);
        assert_eq!(eval_expr("2 + 3 * 4", &v).unwrap(), 14.0);
        assert_eq!(eval_expr("2^3^2", &v).unwrap(), 512.0);
        assert_eq!(eval_expr("-(3 - 5) * 2", &v).unwrap(), 4.0);
        assert!((eval_expr("1/3", &v).unwrap() - 1.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn builtins_work() {
        let v = vars(&[]);
        assert_eq!(eval_expr("gcd(84, 126)", &v).unwrap(), 42.0);
        assert_eq!(eval_expr("modpow(2, 10, 1000)", &v).unwrap(), 24.0);
        assert_eq!(eval_expr("comb(10, 3)", &v).unwrap(), 120.0);
        assert_eq!(eval_expr("totient(9)", &v).unwrap(), 6.0);
        assert_eq!(eval_expr("divisors(12)", &v).unwrap(), 6.0);
        assert_eq!(eval_expr("modinv(2, 7)", &v).unwrap(), 4.0);
    }

    #[test]
    fn templates_render() {
        let v = vars(&[("a", 3.0), ("s", 5.0)]);
        assert_eq!(
            render_template("value {{s}} and {{s - a}}", &v).unwrap(),
            "value 5 and 2"
        );
        assert_eq!(
            render_template(r"\frac{ {{a}} }{s}", &v).unwrap(),
            r"\frac{ 3 }{s}"
        );
    }
}
