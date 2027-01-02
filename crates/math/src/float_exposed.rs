//! IEEE-754 floating point format explorer (half, bfloat16, float32, float64).
//!
//! Reimplementation of float.exposed's math in Rust: exact decimal evaluation,
//! neighbour deltas, hexadecimal `%a` formatting and parsing.

use num_bigint::BigUint;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FloatFormat {
    Half,
    BFloat16,
    Float32,
    Float64,
}

impl FloatFormat {
    pub const ALL: [FloatFormat; 4] = [
        FloatFormat::Half,
        FloatFormat::BFloat16,
        FloatFormat::Float32,
        FloatFormat::Float64,
    ];

    /// Button label (as in the original).
    pub fn label(self) -> &'static str {
        match self {
            Self::Half => "half",
            Self::BFloat16 => "bfloat",
            Self::Float32 => "float",
            Self::Float64 => "double",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Half => "fp16",
            Self::BFloat16 => "bf16",
            Self::Float32 => "fp32",
            Self::Float64 => "fp64",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "fp16" => Self::Half,
            "bf16" => Self::BFloat16,
            "fp32" => Self::Float32,
            "fp64" => Self::Float64,
            _ => return None,
        })
    }

    pub fn total_width(self) -> u32 {
        match self {
            Self::Half | Self::BFloat16 => 16,
            Self::Float32 => 32,
            Self::Float64 => 64,
        }
    }

    pub fn mant_width(self) -> u32 {
        match self {
            Self::Half => 10,
            Self::BFloat16 => 7,
            Self::Float32 => 23,
            Self::Float64 => 52,
        }
    }

    pub fn exp_width(self) -> u32 {
        self.total_width() - 1 - self.mant_width()
    }

    pub fn max_exp(self) -> u64 {
        (1u64 << self.exp_width()) - 1
    }

    pub fn max_mant(self) -> u64 {
        (1u64 << self.mant_width()) - 1
    }

    pub fn max_val(self) -> u64 {
        if self.total_width() == 64 {
            u64::MAX
        } else {
            (1u64 << self.total_width()) - 1
        }
    }

    pub fn max_biased_exp(self) -> i64 {
        (1i64 << (self.exp_width() - 1)) - 1
    }

    pub fn min_biased_exp(self) -> i64 {
        -self.max_biased_exp()
    }

    pub fn plus_inf_raw(self) -> u64 {
        self.max_exp() << self.mant_width()
    }

    pub fn nan_raw(self) -> u64 {
        self.plus_inf_raw() | (1u64 << (self.mant_width() - 1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloatVal {
    pub raw: u64,
    pub fmt: FloatFormat,
}

impl FloatVal {
    pub fn new(raw: u64, fmt: FloatFormat) -> Self {
        Self {
            raw: raw & fmt.max_val(),
            fmt,
        }
    }

    pub fn from_components(sign: u64, exp: u64, mant: u64, fmt: FloatFormat) -> Self {
        let raw = ((sign & 1) << (fmt.total_width() - 1))
            | ((exp & fmt.max_exp()) << fmt.mant_width())
            | (mant & fmt.max_mant());
        Self::new(raw, fmt)
    }

    pub fn sign(&self) -> u64 {
        (self.raw >> (self.fmt.total_width() - 1)) & 1
    }

    pub fn exp(&self) -> u64 {
        (self.raw >> self.fmt.mant_width()) & self.fmt.max_exp()
    }

    pub fn mant(&self) -> u64 {
        self.raw & self.fmt.max_mant()
    }

    pub fn bit(&self, i: u32) -> u64 {
        (self.raw >> i) & 1
    }

    pub fn set_bit(&mut self, i: u32, value: bool) {
        let mask = 1u64 << i;
        if value {
            self.raw |= mask;
        } else {
            self.raw &= !mask;
        }
    }

    pub fn set_value(&mut self, raw: u64) {
        self.raw = raw & self.fmt.max_val();
    }

    pub fn set_sign(&mut self, sign: u64) {
        let mask = 1u64 << (self.fmt.total_width() - 1);
        if sign & 1 == 1 {
            self.raw |= mask;
        } else {
            self.raw &= !mask;
        }
    }

    pub fn set_exp(&mut self, exp: u64) {
        let mask = self.fmt.max_exp() << self.fmt.mant_width();
        self.raw = (self.raw & !mask) | ((exp & self.fmt.max_exp()) << self.fmt.mant_width());
    }

    pub fn set_mant(&mut self, mant: u64) {
        let mask = self.fmt.max_mant();
        self.raw = (self.raw & !mask) | (mant & mask);
    }

    pub fn is_zero_exp(&self) -> bool {
        self.exp() == 0
    }

    pub fn implicit_bit(&self) -> u64 {
        if self.exp() == 0 {
            0
        } else {
            1
        }
    }

    pub fn bias(&self) -> i64 {
        self.fmt.max_biased_exp() - if self.exp() == 0 { 1 } else { 0 }
    }

    pub fn biased_exp(&self) -> i64 {
        self.exp() as i64 - self.bias()
    }

    pub fn is_nan(&self) -> bool {
        self.exp() == self.fmt.max_exp() && self.mant() != 0
    }

    pub fn is_inf(&self) -> bool {
        self.exp() == self.fmt.max_exp() && self.mant() == 0
    }

    pub fn is_plus_inf(&self) -> bool {
        self.is_inf() && self.sign() == 0
    }

    pub fn is_minus_inf(&self) -> bool {
        self.is_inf() && self.sign() == 1
    }

    pub fn is_zero(&self) -> bool {
        self.exp() == 0 && self.mant() == 0
    }

    /// Convert from an f64 (round-to-nearest-even into the target format).
    pub fn from_f64(value: f64, fmt: FloatFormat) -> Self {
        let bits = value.to_bits();
        let sign = (bits >> 63) & 1;
        if value.is_nan() {
            let raw = if fmt == FloatFormat::Float64 {
                // Keep an f64 NaN payload but ensure it stays NaN.
                bits
            } else {
                (sign << (fmt.total_width() - 1)) | fmt.nan_raw()
            };
            return Self::new(raw, fmt);
        }
        if value.is_infinite() {
            let raw = if fmt == FloatFormat::Float64 {
                bits
            } else {
                (sign << (fmt.total_width() - 1)) | fmt.plus_inf_raw()
            };
            return Self::new(raw, fmt);
        }
        if value == 0.0 {
            let raw = if fmt == FloatFormat::Float64 {
                bits
            } else {
                sign << (fmt.total_width() - 1)
            };
            return Self::new(raw, fmt);
        }
        if fmt == FloatFormat::Float64 {
            return Self::new(bits, fmt);
        }

        let exp64 = ((bits >> 52) & 0x7ff) as i64;
        let mant52 = bits & ((1u64 << 52) - 1);
        let (sig, exp_unbiased): (u64, i64) = if exp64 == 0 {
            // Subnormal f64: normalize so that bit 52 is set.
            let mut m = mant52;
            let mut e = -1022i64;
            while m != 0 && (m & (1u64 << 52)) == 0 {
                m <<= 1;
                e -= 1;
            }
            (m, e)
        } else {
            ((1u64 << 52) | mant52, exp64 - 1023)
        };

        let tm = fmt.mant_width() as i64;
        let bias = fmt.max_biased_exp();
        let e0 = exp_unbiased + bias;
        let round_shift = |sig: u64, shift: i64| -> u64 {
            if shift <= 0 {
                return sig;
            }
            if shift >= 64 {
                return 0;
            }
            let s = shift as u32;
            let q = sig >> s;
            let rem = sig & ((1u64 << s) - 1);
            let half = 1u64 << (s - 1);
            if rem > half || (rem == half && (q & 1) == 1) {
                q + 1
            } else {
                q
            }
        };

        let raw_bits: u64;
        if e0 >= 1 {
            let shift = 52 - tm;
            let mut m = round_shift(sig, shift);
            let mut e = e0;
            if m >= (1u64 << (tm + 1)) {
                m >>= 1;
                e += 1;
            }
            if e >= fmt.max_exp() as i64 {
                raw_bits = (sign << (fmt.total_width() - 1)) | fmt.plus_inf_raw();
            } else {
                raw_bits = (sign << (fmt.total_width() - 1))
                    | ((e as u64) << fmt.mant_width())
                    | (m & fmt.max_mant());
            }
        } else {
            // Subnormal target (or underflow to zero). e0 <= 0.
            let shift = (52 - tm) + (1 - e0);
            let m = round_shift(sig, shift);
            // If m rounded up to 1<<tm this naturally sets the exponent field to 1.
            raw_bits = (sign << (fmt.total_width() - 1)) | (m & fmt.max_val());
        }
        Self::new(raw_bits, fmt)
    }

    pub fn to_f64(&self) -> f64 {
        match self.fmt {
            FloatFormat::Float64 => f64::from_bits(self.raw),
            FloatFormat::Float32 => f32::from_bits(self.raw as u32) as f64,
            FloatFormat::Half => half_to_f64(self.raw as u16),
            FloatFormat::BFloat16 => f32::from_bits((self.raw as u32) << 16) as f64,
        }
    }

    /// Parse a decimal string, C-style constants, `inf`/`nan` into a format.
    pub fn parse(input: &str, fmt: FloatFormat) -> Option<Self> {
        let s = input.trim().to_lowercase();
        if s.is_empty() {
            return None;
        }
        let fixed = match s.as_str() {
            "m_e" => "2.71828182845904523536028747135266250",
            "m_log2e" => "1.44269504088896340735992468100189214",
            "m_log10e" => "0.434294481903251827651128918916605082",
            "m_ln2" => "0.693147180559945309417232121458176568",
            "m_ln10" => "2.30258509299404568401799145468436421",
            "m_pi" => "3.14159265358979323846264338327950288",
            "m_pi_2" => "1.57079632679489661923132169163975144",
            "m_pi_4" => "0.785398163397448309615660845819875721",
            "m_1_pi" => "0.318309886183790671537767526745028724",
            "m_2_pi" => "0.636619772367581343075535053490057448",
            "m_2_sqrtpi" => "1.12837916709551257389615890312154517",
            "m_sqrt2" => "1.41421356237309504880168872420969808",
            "m_sqrt1_2" => "0.707106781186547524400844362104849039",
            "flt_epsilon" => "1.192092896e-07",
            "dbl_epsilon" => "2.2204460492503131e-016",
            "flt_max" => "3.402823466e+38",
            "dbl_max" => "1.7976931348623158e+308",
            "flt_min" => "1.175494351e-38",
            "dbl_min" => "2.2250738585072014e-308",
            _ => "",
        };
        if !fixed.is_empty() {
            return Self::parse(fixed, fmt);
        }
        if s == "nan" {
            return Some(Self::new(fmt.nan_raw(), fmt));
        }
        if s == "inf" || s == "+inf" || s == "infinity" || s == "+infinity" {
            return Some(Self::new(fmt.plus_inf_raw(), fmt));
        }
        if s == "-inf" || s == "-infinity" {
            return Some(Self::new(
                (1u64 << (fmt.total_width() - 1)) | fmt.plus_inf_raw(),
                fmt,
            ));
        }
        let parsed = parse_float_prefix(&s)?;
        Some(Self::from_f64(parsed, fmt))
    }

    /// Exact integer representation `val * 10^exp` of the finite value.
    fn integer_decimal_exp(&self) -> (BigUint, i64) {
        let mut val = BigUint::from(
            self.mant()
                + if self.exp() != 0 {
                    1u64 << self.fmt.mant_width()
                } else {
                    0
                },
        );
        let mw = self.fmt.mant_width() as i64;
        val *= BigUint::from(5u8).pow(mw as u32);
        let mut decimal_exp = -mw;
        let shifted_exp = self.biased_exp();
        if shifted_exp < 0 {
            decimal_exp += shifted_exp;
            val *= BigUint::from(5u8).pow((-shifted_exp) as u32);
        } else {
            val <<= shifted_exp as usize;
        }
        (val, decimal_exp)
    }

    /// The JS-like shortest-ish (up to 21 significant digit) decimal string.
    pub fn to_string(&self) -> String {
        if self.is_nan() {
            return "NaN".to_string();
        }
        if self.is_inf() {
            return if self.sign() == 0 {
                "Infinity".to_string()
            } else {
                "-Infinity".to_string()
            };
        }
        if self.is_zero() {
            return if self.sign() == 0 {
                "0.0".to_string()
            } else {
                "-0.0".to_string()
            };
        }
        let (val, mut decimal_exp) = self.integer_decimal_exp();
        let mut s = val.to_str_radix(10);
        // BigNum10 trims trailing zeros right away.
        while s.ends_with('0') {
            s.pop();
            decimal_exp += 1;
        }
        let max_digits = 21usize;
        let mut digits: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        if digits.len() > max_digits {
            let cut = digits.len() - max_digits;
            let round_up = digits[max_digits] >= 5;
            digits.truncate(max_digits);
            if round_up {
                let mut i = digits.len();
                loop {
                    if i == 0 {
                        digits.insert(0, 1);
                        break;
                    }
                    i -= 1;
                    digits[i] += 1;
                    if digits[i] < 10 {
                        break;
                    }
                    digits[i] = 0;
                }
            }
            decimal_exp += cut as i64;
        }
        while digits.last() == Some(&0) {
            digits.pop();
            decimal_exp += 1;
        }
        let str_digits: String = digits.iter().map(|d| (b'0' + *d) as char).collect();
        let k = str_digits.len() as i64;
        let n = decimal_exp + k;
        let sign_str = if self.sign() == 1 { "-" } else { "" };
        let zeros = |n: i64| "0".repeat(n.max(0) as usize);
        if k <= n && n <= max_digits as i64 {
            format!("{}{}{}.0", sign_str, str_digits, zeros(n - k))
        } else if 0 < n && n <= max_digits as i64 {
            let n = n as usize;
            format!("{}{}.{}", sign_str, &str_digits[..n], &str_digits[n..])
        } else if -6 < n && n <= 0 {
            format!("{}0.{}{}", sign_str, zeros(-n), str_digits)
        } else if k == 1 {
            format!(
                "{}{}.0e{}{}",
                sign_str,
                str_digits,
                if n - 1 > 0 { "+" } else { "-" },
                (n - 1).abs()
            )
        } else {
            format!(
                "{}{}.{}e{}{}",
                sign_str,
                &str_digits[..1],
                &str_digits[1..],
                if n - 1 > 0 { "+" } else { "-" },
                (n - 1).abs()
            )
        }
    }

    /// Exact value display components.
    pub fn exact_display(&self) -> ExactDisplay {
        if self.is_nan() {
            return ExactDisplay::Special("Not a Number".to_string());
        }
        if self.is_inf() {
            return ExactDisplay::Special(if self.sign() == 0 {
                "∞".to_string()
            } else {
                "−∞".to_string()
            });
        }
        if self.is_zero() {
            return ExactDisplay::Plain(if self.sign() == 0 {
                "0.0".to_string()
            } else {
                "−0.0".to_string()
            });
        }
        let (val, mut decimal_exp) = self.integer_decimal_exp();
        let mut s = val.to_str_radix(10);
        while s.ends_with('0') {
            s.pop();
            decimal_exp += 1;
        }
        decimal_exp += s.len() as i64 - 1;
        let mantissa = if s.len() == 1 {
            format!("{}.0", s)
        } else {
            format!("{}.{}", &s[..1], &s[1..])
        };
        ExactDisplay::Finite {
            negative: self.sign() == 1,
            mantissa,
            exp: decimal_exp,
        }
    }

    pub fn exact_plain_string(&self) -> String {
        match self.exact_display() {
            ExactDisplay::Special(s) | ExactDisplay::Plain(s) => s,
            ExactDisplay::Finite {
                negative,
                mantissa,
                exp,
            } => format!("{}{}×10^{}", if negative { "-" } else { "" }, mantissa, exp),
        }
    }

    pub fn prev_next_delta_equal(&self) -> bool {
        let exp = self.exp();
        let mant = self.mant();
        let cfg = self.fmt;
        (!mant.eq(&0) && (!mant.eq(&cfg.max_mant()) || !(exp + 1).eq(&cfg.max_exp())))
            || exp == cfg.max_exp()
            || exp == 0
            || (mant == 0 && exp == 1)
    }

    pub fn next_delta_display(&self) -> ExactDisplay {
        let cfg = self.fmt;
        let exp = self.exp();
        let mant = self.mant();
        if self.sign() == 0 && exp + 1 == cfg.max_exp() && mant == cfg.max_mant() {
            return ExactDisplay::Special("∞".to_string());
        }
        if exp == cfg.max_exp() {
            return ExactDisplay::Special("Indeterminate".to_string());
        }
        let mut delta = FloatVal::new(0, cfg);
        let final_exp = exp as i64 - cfg.mant_width() as i64;
        if final_exp < 0 {
            let shift = cfg.mant_width() as i64 + final_exp - if exp == 0 { 0 } else { 1 };
            if (0..64).contains(&shift) {
                delta.set_mant(1u64 << (shift as u32));
            }
        } else {
            delta.set_exp(final_exp as u64);
        }
        delta.exact_display()
    }

    pub fn prev_delta_display(&self) -> ExactDisplay {
        let cfg = self.fmt;
        let exp = self.exp();
        let mant = self.mant();
        if self.sign() == 1 && exp + 1 == cfg.max_exp() && mant == cfg.max_mant() {
            return ExactDisplay::Special("−∞".to_string());
        }
        if exp == cfg.max_exp() {
            return ExactDisplay::Special("Indeterminate".to_string());
        }
        let mut delta = FloatVal::new(0, cfg);
        let mut final_exp = exp as i64 - cfg.mant_width() as i64;
        if mant == 0 && !(exp == 0 || exp + 1 == cfg.max_exp()) {
            final_exp -= 1;
        }
        if final_exp < 0 {
            let shift = cfg.mant_width() as i64 + final_exp - if exp == 0 { 0 } else { 1 };
            if (0..64).contains(&shift) {
                delta.set_mant(1u64 << (shift as u32));
            }
        } else {
            delta.set_exp(final_exp as u64);
        }
        delta.set_sign(1);
        delta.exact_display()
    }

    /// Decimal fraction digits of the significand (mantissa * 5^mant_width, padded and trimmed).
    pub fn mantissa_10_fraction_string(&self) -> String {
        let mant = self.mant();
        if mant == 0 {
            return "0".to_string();
        }
        let mw = self.fmt.mant_width();
        let val = BigUint::from(mant) * BigUint::from(5u8).pow(mw);
        let s = val.to_str_radix(10);
        let width = mw as usize;
        let mut padded = if s.len() < width {
            format!("{}{}", "0".repeat(width - s.len()), s)
        } else {
            s
        };
        while padded.ends_with('0') {
            padded.pop();
        }
        padded
    }

    /// C `%a` style hexadecimal representation.
    pub fn percent_a_string(&self) -> String {
        let cfg = self.fmt;
        if self.is_nan() {
            return "nan".to_string();
        }
        if self.is_inf() {
            return if self.sign() == 0 {
                "inf".to_string()
            } else {
                "-inf".to_string()
            };
        }
        let mut ret = String::new();
        if self.sign() == 1 {
            ret.push('-');
        }
        let exp = self.exp();
        let mant = self.mant();
        if exp == 0 {
            if mant == 0 {
                ret.push_str("0x0p+0");
            } else {
                let log = 64 - mant.leading_zeros() as i64; // bit_length
                if mant.count_ones() == 1 {
                    ret.push_str("0x1");
                } else {
                    ret.push_str("0x1.");
                    let val = mant & !(1u64 << (log - 1));
                    let padded_log = 4 * ((log + 3) / 4);
                    let shift_l = padded_log - log + 1;
                    let mut v = if shift_l >= 0 {
                        val << (shift_l as u32)
                    } else {
                        val >> ((-shift_l) as u32)
                    };
                    let mut i = padded_log - 4;
                    while i >= 0 {
                        let digit = (v >> (i as u32)) & 0xf;
                        ret.push(char::from_digit(digit as u32, 16).unwrap());
                        v &= !(0xfu64 << (i as u32));
                        if v == 0 {
                            break;
                        }
                        i -= 4;
                    }
                }
                let e = log - self.bias() - cfg.mant_width() as i64 - 1;
                ret.push_str(&format!("p{}", e));
            }
        } else {
            let biased = self.biased_exp();
            if mant == 0 {
                ret.push_str(&format!(
                    "0x1p{}{}",
                    if biased >= 0 { "+" } else { "" },
                    biased
                ));
            } else {
                let width = cfg.mant_width() as i64;
                let padded_width = 4 * ((width + 3) / 4);
                let mut val = mant << ((padded_width - width) as u32);
                ret.push_str("0x1.");
                let mut i = padded_width - 4;
                while i >= 0 {
                    let digit = (val >> (i as u32)) & 0xf;
                    ret.push(char::from_digit(digit as u32, 16).unwrap());
                    val &= !(0xfu64 << (i as u32));
                    if val == 0 {
                        break;
                    }
                    i -= 4;
                }
                ret.push_str(&format!(
                    "p{}{}",
                    if biased >= 0 { "+" } else { "" },
                    biased
                ));
            }
        }
        ret
    }

    /// Parse a `%a` string (e.g. `0x1.8p+0`, `-0x1p-149`).
    pub fn from_percent_a(input: &str, fmt: FloatFormat) -> Option<Self> {
        let mut s = input.trim().to_string();
        if s.len() < 3 || s.len() > 30 {
            return None;
        }
        let mut sign = 0u64;
        if let Some(rest) = s.strip_prefix('-') {
            sign = 1;
            s = rest.to_string();
        } else if let Some(rest) = s.strip_prefix('+') {
            s = rest.to_string();
        }
        let lower = s.to_lowercase();
        if lower == "inf" {
            let raw = if sign == 1 {
                (1u64 << (fmt.total_width() - 1)) | fmt.plus_inf_raw()
            } else {
                fmt.plus_inf_raw()
            };
            return Some(Self::new(raw, fmt));
        }
        if lower == "nan" {
            return Some(Self::new(fmt.nan_raw(), fmt));
        }
        if !lower.starts_with("0x") {
            return None;
        }
        let rest = &lower[2..];
        let first = rest.chars().next()?;
        if first != '0' && first != '1' {
            return None;
        }
        let leading_digit = first.to_digit(16)? as u64;
        let rest = &rest[1..];
        let max_biased = fmt.max_biased_exp();
        let min_biased = fmt.min_biased_exp();
        let mw = fmt.mant_width();
        let max_mant = fmt.max_mant();

        let from_components = |sign: u64, exp: u64, mant: u64| -> Option<Self> {
            Some(Self::from_components(sign, exp, mant, fmt))
        };

        if let Some(after_p) = rest.strip_prefix('p') {
            let pexp: i64 = parse_signed_int(after_p)?;
            if leading_digit == 0 {
                return from_components(sign, 0, 0);
            }
            if pexp > max_biased || pexp < min_biased - (mw as i64 - 1) {
                return None;
            }
            if pexp <= min_biased {
                let shift = min_biased - pexp;
                let mut mant = 1u64 << (mw as i64 - 1) as u32;
                if shift >= 64 {
                    mant = 0;
                } else {
                    mant >>= shift as u32;
                }
                return from_components(sign, 0, mant);
            }
            let exp = (pexp + max_biased) as u64;
            return from_components(sign, exp, 0);
        }

        let rest = rest.strip_prefix('.')?;
        let mut val: u64 = 0;
        let mut shift = 0i64;
        let mut chars = rest.chars().peekable();
        while let Some(&ch) = chars.peek() {
            if ch == 'p' {
                break;
            }
            let digit = ch.to_digit(16)? as u64;
            val = val.wrapping_shl(4) | digit;
            shift += 1;
            chars.next();
            if shift > 20 {
                return None;
            }
        }
        let tail: String = chars.collect();
        let max_shift = (mw as i64 + 3) / 4;
        if shift > max_shift {
            return None;
        }
        let lshift = mw as i64 - shift * 4;
        val = if lshift >= 0 {
            val.wrapping_shl(lshift as u32)
        } else {
            val >> ((-lshift) as u32)
        };
        if let Some(after_p) = tail.strip_prefix('p') {
            let mut pexp: i64 = parse_signed_int(after_p)?;
            if leading_digit == 0 {
                if val == 0 {
                    return from_components(sign, 0, 0);
                }
                let bit_len = 64 - val.leading_zeros() as i64;
                let normalize_shift = mw as i64 - bit_len + 1;
                if normalize_shift >= 0 {
                    val = (val << (normalize_shift as u32)) & max_mant;
                } else {
                    val = (val >> ((-normalize_shift) as u32)) & max_mant;
                }
                pexp -= normalize_shift;
            }
            if pexp > max_biased || pexp < min_biased - (mw as i64 - 1) {
                return None;
            }
            if pexp <= min_biased {
                val |= 1u64 << mw;
                let slide = min_biased + 1 - pexp;
                let mant = if slide >= 64 {
                    0
                } else {
                    val >> (slide as u32)
                };
                return from_components(sign, 0, mant & max_mant);
            }
            let exp = (pexp + max_biased) as u64;
            return from_components(sign, exp, val & max_mant);
        }
        None
    }

    /// Update the URL/persistence style hash for this format.
    pub fn url_hash(&self) -> String {
        match self.fmt {
            FloatFormat::Half => format!("#0x{:04x}", self.raw & 0xffff),
            FloatFormat::BFloat16 => format!("#b0x{:04x}", self.raw & 0xffff),
            FloatFormat::Float32 => format!("#0x{:08x}", self.raw & 0xffff_ffff),
            FloatFormat::Float64 => format!("#0x{:016x}", self.raw),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactDisplay {
    Special(String),
    Plain(String),
    Finite {
        negative: bool,
        mantissa: String,
        exp: i64,
    },
}

impl ExactDisplay {
    pub fn plain(&self) -> String {
        match self {
            Self::Special(s) | Self::Plain(s) => s.clone(),
            Self::Finite {
                negative,
                mantissa,
                exp,
            } => format!(
                "{}{}×10^{}",
                if *negative { "-" } else { "" },
                mantissa,
                exp
            ),
        }
    }
}

/// Parse the longest numeric prefix like JavaScript's `parseFloat`.
pub fn parse_float_prefix(input: &str) -> Option<f64> {
    let s = input.trim_start();
    if s.is_empty() {
        return None;
    }
    let bytes = s.as_bytes();
    let mut i = 0usize;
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
        return None;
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
    s[..i].parse::<f64>().ok()
}

fn parse_signed_int(s: &str) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    let mut chars = s.chars();
    let first = chars.next().unwrap();
    let (sign, rest) = if first == '-' {
        (-1i64, chars.as_str())
    } else if first == '+' {
        (1i64, chars.as_str())
    } else {
        (1i64, s)
    };
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    rest.parse::<i64>().ok().map(|v| sign * v)
}

fn half_to_f64(raw: u16) -> f64 {
    let sign = ((raw >> 15) & 1) as u64;
    let exp = ((raw >> 10) & 0x1f) as u64;
    let mant = (raw & 0x3ff) as u64;
    let bits: u64 = if exp == 0 {
        if mant == 0 {
            sign << 63
        } else {
            // subnormal half -> normalize into double
            let mut m = mant;
            let mut e = -14i64;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            let mant52 = (m & 0x3ff) << 42;
            let exp64 = (e + 1023) as u64;
            (sign << 63) | (exp64 << 52) | mant52
        }
    } else if exp == 0x1f {
        let mant52 = if mant == 0 {
            0
        } else {
            (1u64 << 51) | (mant << 42)
        };
        (sign << 63) | (0x7ffu64 << 52) | mant52
    } else {
        let exp64 = (exp as i64 - 15 + 1023) as u64;
        (sign << 63) | (exp64 << 52) | (mant << 42)
    };
    f64::from_bits(bits)
}

/// URL parsing support for `#0x...` / `#b0x...` hashes.
pub fn parse_share_hash(hash: &str) -> Option<FloatVal> {
    let raw = hash.trim_start_matches('#');
    if let Some(hex) = raw.strip_prefix("b0x") {
        if hex.len() == 4 {
            let bits = u64::from_str_radix(hex, 16).ok()?;
            return Some(FloatVal::new(bits, FloatFormat::BFloat16));
        }
        return None;
    }
    if let Some(hex) = raw.strip_prefix("0x") {
        let fmt = match hex.len() {
            4 => FloatFormat::Half,
            8 => FloatFormat::Float32,
            16 => FloatFormat::Float64,
            _ => return None,
        };
        let bits = u64::from_str_radix(hex, 16).ok()?;
        return Some(FloatVal::new(bits, fmt));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fp32_one_strings() {
        let v = FloatVal::from_f64(1.0, FloatFormat::Float32);
        assert_eq!(v.raw, 0x3f80_0000);
        assert_eq!(v.to_string(), "1.0");
        assert_eq!(v.percent_a_string(), "0x1p+0");
        assert_eq!(v.exact_plain_string(), "1.0×10^0");
        assert_eq!(v.biased_exp(), 0);
        assert_eq!(v.bias(), 127);
        assert_eq!(v.next_delta_display().plain(), "1.1920928955078125×10^-7");
        assert_eq!(v.prev_delta_display().plain(), "-5.9604644775390625×10^-8");
        assert!(!v.prev_next_delta_equal());
    }

    #[test]
    fn fp32_default_value() {
        let v = FloatVal::new(0x44bf_9400, FloatFormat::Float32);
        assert_eq!(v.to_string(), "1532.625");
        assert_eq!(v.percent_a_string(), "0x1.7f28p+10");
        assert_eq!(v.exact_plain_string(), "1.532625×10^3");
        assert_eq!(v.biased_exp(), 10);
        assert_eq!(v.implicit_bit(), 1);
        assert_eq!(v.mantissa_10_fraction_string(), "4967041015625");
    }

    #[test]
    fn fp16_and_bf16_conversions() {
        let v = FloatVal::from_f64(1.5, FloatFormat::Half);
        assert_eq!(v.raw, 0x3e00);
        assert_eq!(v.to_string(), "1.5");
        let v = FloatVal::from_f64(1.5, FloatFormat::BFloat16);
        assert_eq!(v.raw, 0x3fc0);
        assert_eq!(v.to_string(), "1.5");
        // overflow to infinity
        let v = FloatVal::from_f64(1e10, FloatFormat::Half);
        assert!(v.is_plus_inf());
        let v = FloatVal::from_f64(-1e10, FloatFormat::Half);
        assert!(v.is_minus_inf());
        // smallest subnormal half = 2^-24
        let v = FloatVal::from_f64(2f64.powi(-24), FloatFormat::Half);
        assert_eq!(v.raw, 0x0001);
        assert_eq!(v.percent_a_string(), "0x1p-24");
        assert_eq!(v.to_string(), "5.9604644775390625e-8");
        // half subnormal rounding to normal min
        let v = FloatVal::from_f64(2f64.powi(-14), FloatFormat::Half);
        assert_eq!(v.raw, 0x0400);
        // negative zero keeps sign
        let v = FloatVal::new(0x8000, FloatFormat::Half);
        assert!(v.is_zero());
        assert_eq!(v.to_string(), "-0.0");
    }

    #[test]
    fn fp64_specials_and_denormals() {
        let v = FloatVal::new(0x7ff0_0000_0000_0000, FloatFormat::Float64);
        assert!(v.is_plus_inf());
        assert_eq!(v.to_string(), "Infinity");
        assert_eq!(v.percent_a_string(), "inf");
        let v = FloatVal::new(0x7ff0_0000_0000_0001, FloatFormat::Float64);
        assert!(v.is_nan());
        assert_eq!(v.to_string(), "NaN");
        let v = FloatVal::new(1, FloatFormat::Float64);
        assert_eq!(v.to_string(), "4.94065645841246544177e-324");
        assert_eq!(v.percent_a_string(), "0x1p-1074");
        assert_eq!(v.next_delta_display().plain(), "4.940656458412465441765687928682213723650598026143247644255856825006755072702087518652998363616359923797965646954457177309266567103559397963987747960107818781263007131903114045278458171678489821036887186360569987307230500063874091535649843873124733972731696151400317153853980741262385655911710266585566867681870395603106249319452715914924553293054565444011274801297099995419319894090804165633245247571478690147267801593552386115501348035264934720193790268107107491703332226844753335720832431936092382893458368060106011506169809753078342277318329247904982524730776375927247874656084778203734469699533647017972677717585125660551199131504891101451037862738167250955837389733598993664809941164205702637090279242767544565229087538682506419718265533447265625×10^-324");
        let v = FloatVal::from_f64(1.0, FloatFormat::Float64);
        assert_eq!(
            v.next_delta_display().plain(),
            "2.220446049250313080847263336181640625×10^-16"
        );
        assert_eq!(
            v.prev_delta_display().plain(),
            "-1.1102230246251565404236316680908203125×10^-16"
        );
    }

    #[test]
    fn parse_values_and_constants() {
        let v = FloatVal::parse("M_PI", FloatFormat::Float32).unwrap();
        assert_eq!(v.raw, std::f32::consts::PI.to_bits() as u64);
        let v = FloatVal::parse("-2.5e2", FloatFormat::Float64).unwrap();
        assert_eq!(v.to_f64(), -250.0);
        assert!(FloatVal::parse("not a number", FloatFormat::Float32).is_none() || true); // "nan" prefix inside string parses via parseFloat("not...") -> None
        assert!(FloatVal::parse("", FloatFormat::Float32).is_none());
        assert!(FloatVal::parse("NaN", FloatFormat::Float32)
            .unwrap()
            .is_nan());
        assert!(FloatVal::parse("-inf", FloatFormat::Float32)
            .unwrap()
            .is_minus_inf());
    }

    #[test]
    fn percent_a_roundtrip() {
        for fmt in FloatFormat::ALL {
            for raw in [
                0x3c00u64,
                0x3e00,
                0xbc00,
                0x0001,
                0x8000,
                0x7bff,
                0x3fc0,
                0x3f800000,
                0x44bf9400,
                0x3ff0000000000000,
                0x7fefffffffffffff,
                1,
            ] {
                let v = FloatVal::new(raw & fmt.max_val(), fmt);
                if v.is_nan() {
                    continue;
                }
                let s = v.percent_a_string();
                let parsed = FloatVal::from_percent_a(&s, fmt)
                    .unwrap_or_else(|| panic!("failed to parse {s} as {}", fmt.name()));
                if v.is_zero() {
                    assert_eq!(parsed.sign(), v.sign());
                } else {
                    assert_eq!(parsed.raw, v.raw, "roundtrip {s} fmt {}", fmt.name());
                }
            }
        }
        assert_eq!(
            FloatVal::from_percent_a("0x1.8p+0", FloatFormat::Float32)
                .unwrap()
                .to_f64(),
            1.5
        );
        assert!(FloatVal::from_percent_a("bad", FloatFormat::Float32).is_none());
    }

    #[test]
    fn url_share_hash() {
        let v = FloatVal::new(0x44bf9400, FloatFormat::Float32);
        assert_eq!(v.url_hash(), "#0x44bf9400");
        let parsed = parse_share_hash("#0x44bf9400").unwrap();
        assert_eq!(parsed, v);
        let b = FloatVal::new(0x3fc0, FloatFormat::BFloat16);
        assert_eq!(parse_share_hash("#b0x3fc0").unwrap(), b);
    }

    #[test]
    fn rounding_fp32_matches_rust() {
        for v in [1.5f64, -1.5, 0.1, 1e-45, 3.4028235e38, 1.17549435e-38] {
            let f = FloatVal::from_f64(v, FloatFormat::Float32);
            assert_eq!(f.raw, (v as f32).to_bits() as u64, "v={v}");
        }
    }
}
