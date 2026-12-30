#![allow(clippy::all)]
//! Native deterministic Rust ports of the 95 procedural quiz generator
//! families that are not covered by YAML task templates in
//! `data/tasks/templates.yaml`.
//!
//! Each family mirrors the topic/unit/subtopic/title/prompt/difficulty
//! semantics of the original Lattice quiz families, and produces a complete
//! `Task` with staged hints, worked solution, insight/explain text, cleaned
//! mistake diagnostics and a concept card. Generation is seeded and
//! deterministic for `(family id, level, seed)`.

use crate::eval::fmt_num;
use crate::model::*;
use crate::rng::{hash_seed, Rng};

pub const NATIVE_FAMILY_COUNT: usize = 95;

#[derive(Clone, Copy, Debug)]
pub struct NativeFamily {
    pub id: &'static str,
    pub topic: &'static str,
    pub unit: Option<&'static str>,
    pub subtopic: &'static str,
    pub title: &'static str,
    pub make: fn(&mut Rng, u8) -> Task,
}

// ── Small helper layer ──────────────────────────────────────────────────────
pub type RawMistake = (f64, String, String);

pub fn mt(value: f64, tag: impl Into<String>, reason: impl Into<String>) -> RawMistake {
    (value, tag.into(), reason.into())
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

pub fn lcm_i64(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a * b).abs() / gcd_i64(a, b)
    }
}

pub fn mod_pow(base: i64, exp: i64, m: i64) -> i64 {
    if m <= 0 {
        return 0;
    }
    let mut b = base.rem_euclid(m);
    let mut e = exp;
    let mut r = 1i64 % m;
    while e > 0 {
        if e & 1 == 1 {
            r = (r * b).rem_euclid(m);
        }
        b = (b * b).rem_euclid(m);
        e >>= 1;
    }
    r
}

pub fn choose_i64(n: i64, k: i64) -> i64 {
    if n < 0 || k < 0 || k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut r: i128 = 1;
    for i in 1..=k {
        r = r * (n - k + i) as i128 / i as i128;
    }
    r as i64
}

pub fn factorial_i64(n: i64) -> i64 {
    if n < 0 {
        return 1;
    }
    let mut r: i128 = 1;
    for i in 2..=n {
        r *= i as i128;
    }
    r as i64
}

pub fn frac_reduce(n: i64, d: i64) -> (i64, i64) {
    if d == 0 {
        return (0, 1);
    }
    let (mut nn, mut dd) = (n, d);
    if dd < 0 {
        nn = -nn;
        dd = -dd;
    }
    let g = gcd_i64(nn, dd);
    if g == 0 {
        (0, 1)
    } else {
        (nn / g, dd / g)
    }
}

pub fn frac_str(n: i64, d: i64) -> String {
    let (n, d) = frac_reduce(n, d);
    if d == 1 {
        n.to_string()
    } else {
        format!("{n}/{d}")
    }
}

pub fn frac_tex(n: i64, d: i64) -> String {
    let (n, d) = frac_reduce(n, d);
    if d == 1 {
        n.to_string()
    } else if n < 0 {
        format!("-\\frac{{{}}}{{{}}}", -n, d)
    } else {
        format!("\\frac{{{n}}}{{{d}}}")
    }
}

pub fn frac_display(n: i64, d: i64) -> String {
    let (n, d) = frac_reduce(n, d);
    if d == 1 {
        n.to_string()
    } else {
        format!("${}$", frac_tex(n, d))
    }
}

pub fn frac_num(n: i64, d: i64) -> f64 {
    n as f64 / d as f64
}

pub fn frac_add(n1: i64, d1: i64, n2: i64, d2: i64) -> (i64, i64) {
    frac_reduce(n1 * d2 + n2 * d1, d1 * d2)
}

pub fn frac_sub(n1: i64, d1: i64, n2: i64, d2: i64) -> (i64, i64) {
    frac_reduce(n1 * d2 - n2 * d1, d1 * d2)
}

pub fn frac_mul(n1: i64, d1: i64, n2: i64, d2: i64) -> (i64, i64) {
    frac_reduce(n1 * n2, d1 * d2)
}

pub fn poly_tex(coeffs: &[i64], var: &str) -> String {
    let deg = coeffs.len().saturating_sub(1);
    let mut out = String::new();
    let mut first = true;
    for (i, &c) in coeffs.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let p = deg - i;
        let abs = c.abs();
        let body = if p == 0 {
            abs.to_string()
        } else if p == 1 {
            if abs == 1 {
                var.to_string()
            } else {
                format!("{abs}{var}")
            }
        } else if abs == 1 {
            format!("{var}^{p}")
        } else {
            format!("{abs}{var}^{p}")
        };
        if first {
            if c < 0 {
                out.push('-');
            }
            out.push_str(&body);
            first = false;
        } else {
            if c < 0 {
                out.push_str(" - ");
            } else {
                out.push_str(" + ");
            }
            out.push_str(&body);
        }
    }
    if out.is_empty() {
        "0".to_string()
    } else {
        out
    }
}

pub fn lin_tex(m: i64, b: i64, var: &str) -> String {
    let lead = if m == 1 {
        var.to_string()
    } else if m == -1 {
        format!("-{var}")
    } else {
        format!("{m}{var}")
    };
    if b == 0 {
        lead
    } else if b > 0 {
        format!("{lead} + {b}")
    } else {
        format!("{lead} - {}", -b)
    }
}

fn tex_signed(n: i64) -> String {
    if n < 0 {
        format!(" - {}", -n)
    } else {
        format!(" + {n}")
    }
}

fn nz(rng: &mut Rng, lo: i64, hi: i64) -> i64 {
    if hi <= lo {
        return if lo == 0 { 1 } else { lo };
    }
    for _ in 0..80 {
        let v = rng.int(lo, hi);
        if v != 0 {
            return v;
        }
    }
    if lo < 0 {
        lo
    } else if hi > 0 {
        hi
    } else {
        1
    }
}

fn pick<'a, T>(rng: &mut Rng, arr: &'a [T]) -> &'a T {
    &arr[(rng.next_u64() as usize) % arr.len()]
}

fn pick_i(rng: &mut Rng, arr: &[i64]) -> i64 {
    *pick(rng, arr)
}

fn sample_distinct(rng: &mut Rng, len: usize, k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..len).collect();
    rng.shuffle(&mut idx);
    idx.truncate(k.min(len));
    idx
}

fn clean_mistakes(answer: f64, tolerance: f64, raw: Vec<RawMistake>) -> Vec<Mistake> {
    let eps = (answer.abs() * 1e-7).max(1e-7).max(tolerance * 1.5);
    let mut out: Vec<Mistake> = Vec::new();
    for (v, tag, reason) in raw {
        if !v.is_finite() || reason.trim().len() < 3 {
            continue;
        }
        if (v - answer).abs() <= eps {
            continue;
        }
        if out.iter().any(|x| (x.value - v).abs() <= eps) {
            continue;
        }
        out.push(Mistake {
            value: v,
            tag: if tag.trim().is_empty() {
                "common slip".into()
            } else {
                tag
            },
            reason,
            hint: "Recheck the step that produced this value.".into(),
        });
    }
    if out.is_empty() {
        let v = if answer.abs() > 1e-6 { 0.0 } else { 1.0 };
        out.push(Mistake {
            value: v,
            tag: "off-by-one".into(),
            reason: "Recheck the setup and final arithmetic — this is a common off-by-one trap."
                .into(),
            hint: "Try the worked solution step by step.".into(),
        });
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn num_task(
    topic: &'static str,
    unit: Option<&'static str>,
    subtopic: &'static str,
    title: &str,
    prompt: String,
    answer: f64,
    display: Option<String>,
    tolerance: f64,
    hints: Vec<String>,
    solution: String,
    explain: String,
    raw_mistakes: Vec<RawMistake>,
    concept: (&str, &str),
) -> Task {
    let tolerance = tolerance.max(1e-4);
    let display = display.unwrap_or_else(|| fmt_num(answer));
    let mistakes = clean_mistakes(answer, tolerance, raw_mistakes);
    Task {
        id: String::new(),
        qtype: "numeric".into(),
        topic: topic.into(),
        unit: unit.map(str::to_string),
        subtopic: subtopic.into(),
        title: title.into(),
        prompt,
        difficulty: 2,
        answer: Some(answer),
        answer_display: Some(display),
        tolerance: Some(tolerance),
        options: Vec::new(),
        correct_index: None,
        hints,
        solution: solution.clone(),
        explain: if explain.is_empty() {
            solution
        } else {
            explain
        },
        mistakes,
        concept: Some(Concept {
            label: concept.0.into(),
            formula: concept.1.into(),
        }),
        meta: None,
        tags: Vec::new(),
        source: None,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn choice_task(
    topic: &'static str,
    unit: Option<&'static str>,
    subtopic: &'static str,
    title: &str,
    prompt: String,
    correct_text: String,
    correct_reason: String,
    wrongs: Vec<(String, String)>,
    rng: &mut Rng,
    hints: Vec<String>,
    solution: String,
    explain: String,
    concept: (&str, &str),
) -> Task {
    let mut items: Vec<(String, String, bool)> = vec![(correct_text.clone(), correct_reason, true)];
    for (text, reason) in wrongs {
        if text == correct_text || items.iter().any(|x| x.0 == text) {
            continue;
        }
        items.push((text, reason, false));
    }
    if items.len() < 2 {
        items.push((
            "None of these".into(),
            "Compare each choice with the governing rule.".into(),
            false,
        ));
    }
    rng.shuffle(&mut items);
    let idx = items.iter().position(|x| x.2).unwrap_or(0);
    let options: Vec<ChoiceOption> = items
        .iter()
        .map(|(text, reason, _)| ChoiceOption {
            text: text.clone(),
            reason: reason.clone(),
            source: text.clone(),
            html: String::new(),
        })
        .collect();
    Task {
        id: String::new(),
        qtype: "choice".into(),
        topic: topic.into(),
        unit: unit.map(str::to_string),
        subtopic: subtopic.into(),
        title: title.into(),
        prompt,
        difficulty: 2,
        answer: None,
        answer_display: Some(correct_text),
        tolerance: None,
        options,
        correct_index: Some(idx),
        hints,
        solution: solution.clone(),
        explain: if explain.is_empty() {
            solution
        } else {
            explain
        },
        mistakes: Vec::new(),
        concept: Some(Concept {
            label: concept.0.into(),
            formula: concept.1.into(),
        }),
        meta: None,
        tags: Vec::new(),
        source: None,
    }
}

// ── Calculus: limits & derivatives ──────────────────────────────────────────
fn g_calc_lim_exp_log(rng: &mut Rng, level: u8) -> Task {
    let k = nz(rng, 1, 6);
    let mut m = nz(rng, 1, 5);
    while m == k {
        m = nz(rng, 1, 5);
    }
    let mut forms = vec!["exp", "log"];
    if level >= 3 {
        forms.push("exp-ratio");
    }
    let form = *pick(rng, &forms);
    let unit = Some("limits");
    match form {
        "exp" => {
            let ans = k as f64;
            num_task("calculus", unit, "lim-exp-log", "Exponential limit",
                format!("Evaluate $\\lim_{{x \\to 0}} \\frac{{e^{{{k}x}} - 1}}{{x}}$."),
                ans, Some(k.to_string()), 1e-6,
                vec![
                    "Compare with the standard limit $\\lim_{u\\to 0}\\frac{e^u-1}{u}=1$.".into(),
                    format!("Let $u={k}x$; then $x=u/{k}$ and the expression becomes ${k}\\frac{{e^u-1}}{{u}}$."),
                ],
                format!("Near 0, $e^{{{k}x}} - 1 \\sim {k}x$, so the quotient tends to ${k}$."),
                "e^(kx) − 1 ≈ kx near 0.".into(),
                vec![
                    mt(1.0, "used e^u − 1 ~ u with u = x", format!("The exponent is ${k}x$, not $x$. Since $e^{{{k}x}} - 1 \\sim {k}x$, the limit is {k}.")),
                    mt(1.0 / k as f64, "reciprocal slip", format!("$e^{{{k}x}} \\approx 1 + {k}x$; dividing by $x$ leaves {k}.")),
                    mt(0.0, "0/0", "0/0 is indeterminate; use the linear approximation of $e^u$."),
                ],
                ("Linearisation of exp", "e^(kx) − 1 ~ kx"))
        }
        "log" => {
            let ans = k as f64;
            num_task("calculus", unit, "lim-exp-log", "Logarithmic limit",
                format!("Evaluate $\\lim_{{x \\to 0}} \\frac{{\\ln(1 + {k}x)}}{{x}}$."),
                ans, Some(k.to_string()), 1e-6,
                vec![
                    "Use $\\ln(1+u) \\sim u$ as $u \\to 0$.".into(),
                    format!("Here $u = {k}x$, so $\\ln(1+{k}x) \\sim {k}x$."),
                ],
                format!("Since $\\ln(1+{k}x) = {k}x + O(x^2)$, dividing by $x$ gives a limit of ${k}$."),
                "ln(1 + kx) ≈ kx as x → 0.".into(),
                vec![
                    mt(1.0, "used ln(1+u) ~ u with u = x", format!("The argument is $1+{k}x$; $\\ln(1+{k}x) \\sim {k}x$, so the limit is {k}.")),
                    mt(1.0 / k as f64, "reciprocal slip", format!("Replace $\\ln(1+{k}x)$ by its linear term ${k}x$; divided by $x$ this is {k}.")),
                    mt(0.0, "0/0", "0/0 is indeterminate — keep the linear term."),
                ],
                ("Linearisation of log", "ln(1 + kx) ~ kx"))
        }
        _ => {
            let (n, d) = frac_reduce(k, m);
            let ans = frac_num(k, m);
            num_task("calculus", unit, "lim-exp-log", "Ratio of exponentials",
                format!("Evaluate $\\lim_{{x \\to 0}} \\frac{{e^{{{k}x}} - 1}}{{e^{{{m}x}} - 1}}$."),
                ans, Some(frac_display(n, d)), 1e-6,
                vec![
                    "Divide numerator and denominator by x and use $\\frac{e^{ax}-1}{x}\\to a$.".into(),
                    format!("Numerator behaves like ${k}x$, denominator like ${m}x$."),
                ],
                format!("$\\frac{{e^{{{k}x}}-1}}{{e^{{{m}x}}-1}} = \\frac{{(e^{{{k}x}}-1)/x}}{{(e^{{{m}x}}-1)/x}} \\to \\frac{{{k}}}{{{m}}}$."),
                "Ratio of linear terms kx / mx.".into(),
                vec![
                    mt(frac_num(m, k), "flipped ratio", format!("Numerator linear term is ${k}x$, denominator is ${m}x$; the ratio is ${k}/{m}$.")),
                    mt(1.0, "assumed equal exponents", format!("The scales differ: ${k}x$ versus ${m}x$.")),
                    mt((k * m) as f64, "multiplied", "Divide the two linear coefficients rather than multiplying them."),
                ],
                ("Exponential ratio", "(e^(kx)−1)/(e^(mx)−1) → k/m"))
        }
    }
}

fn g_calc_lim_sqrt(rng: &mut Rng, level: u8) -> Task {
    let unit = Some("limits");
    let use_inf = level >= 2 && rng.chance(0.45);
    if use_inf {
        let k = nz(rng, 1, 8);
        let (n, d) = frac_reduce(k, 2);
        let ans = frac_num(k, 2);
        return num_task("calculus", unit, "lim-sqrt", "Rationalise at infinity",
            format!("Evaluate $\\lim_{{x \\to \\infty}} \\left(\\sqrt{{x^2 + {k}x}} - x\\right)$."),
            ans, Some(frac_display(n, d)), 1e-6,
            vec![
                format!("Multiply and divide by the conjugate $\\sqrt{{x^2+{k}x}} + x$."),
                format!("The numerator becomes $(x^2+{k}x) - x^2 = {k}x$; the denominator behaves like $2x$ for large x."),
            ],
            format!("$\\sqrt{{x^2+{k}x}}-x = \\frac{{{k}x}}{{\\sqrt{{x^2+{k}x}}+x}} = \\frac{{{k}}}{{\\sqrt{{1+{k}/x}}+1}} \\to \\frac{{{k}}}{{2}}$."),
            format!("Multiplying by the conjugate leaves kx/(2x) = {k}/2."),
            vec![
                mt(k as f64, "forgot denominator 2x", format!("After rationalising, the numerator is {k}x but the denominator is about 2x, so the limit is {k}/2.")),
                mt(0.0, "∞ − ∞ treated as 0", format!("∞ − ∞ is indeterminate. Rationalising shows the difference behaves like {}x/x.", k as f64 / 2.0)),
                mt(frac_num(2, k), "flipped", "Divide the numerator coefficient by 2, not 2 by k."),
            ],
            ("Conjugate at infinity", "√(x²+kx) − x → k/2"));
    }
    let s = rng.int(1, 3);
    let k = nz(rng, 1, 6);
    let (n, d) = frac_reduce(k, 2 * s);
    let ans = frac_num(k, 2 * s);
    num_task("calculus", unit, "lim-sqrt", "Rationalise a radical",
        format!("Evaluate $\\lim_{{x \\to 0}} \\frac{{\\sqrt{{{s2} + {k}x}} - {s}}}{{x}}$, where ${s2} = {s}^2$.", s2 = s * s),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            format!("Multiply numerator and denominator by the conjugate $\\sqrt{{{s2} + {k}x}} + {s}$.", s2 = s * s),
            format!("The numerator becomes $({s2}+{k}x) - {s2} = {k}x$; the denominator still has a conjugate that tends to ${ts}$.", s2 = s * s, ts = 2 * s),
        ],
        format!("$\\frac{{\\sqrt{{{s2}+{k}x}}-{s}}}{{x}}\\cdot\\frac{{\\sqrt{{{s2}+{k}x}}+{s}}}{{\\sqrt{{{s2}+{k}x}}+{s}}} = \\frac{{{k}x}}{{x(\\sqrt{{{s2}+{k}x}}+{s})}} \\to \\frac{{{k}}}{{{ts}}}$.", s2 = s * s, ts = 2 * s),
        format!("Conjugate leaves {k}/(2·{s})."),
        vec![
            mt(frac_num(k, s), "forgot factor 2", format!("After rationalising, the denominator is $\\sqrt{{{s2}}}+{s} = {ts}$, not {s}.", s2 = s * s, ts = 2 * s)),
            mt(0.0, "0/0", "0/0 is indeterminate; rationalise before substituting."),
            mt(-ans, "sign flip", format!("The conjugate has a plus sign on the bottom; the numerator becomes positive {k}x.")),
        ],
        ("Rationalising", "(√(a+kx)−√a)/x → k/(2√a)"))
}

fn g_calc_lim_piecewise(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 4 } else { 3 };
    let a = nz(rng, -lim, lim);
    let cubic = level >= 3;
    let k = if cubic { 3 * a * a } else { 2 * a };
    let poly = if cubic {
        format!("x^3{}", tex_signed(-(a * a * a)))
    } else {
        format!("x^2 - {}", a * a)
    };
    let lin = lin_tex(1, -a, "x");
    num_task("calculus", Some("limits"), "lim-piecewise", "Make a piecewise function continuous",
        format!("The function $f(x) = \\begin{{cases}} \\dfrac{{{poly}}}{{{lin}}} & x \\ne {a} \\\\ k & x = {a} \\end{{cases}}$ is continuous at $x={a}$. Find $k$."),
        k as f64, Some(k.to_string()), 1e-6,
        vec![
            format!("For continuity at $x={a}$, we need $k = \\lim_{{x \\to {a}}} f(x)$. The quotient is $0/0$ at $x={a}$."),
            if cubic {
                format!("Factor $x^3 - ({a})^3 = (x - ({a}))(x^2 + {a}x + {aa})$; after cancelling, substitute $x={a}$.", aa = a * a)
            } else {
                format!("Factor $x^2 - ({a})^2 = (x - ({a}))(x + ({a}))$; cancel ${lin}$ and substitute $x={a}$.")
            },
        ],
        if cubic {
            format!("$x^3 - ({a})^3 = ({lin})(x^2 + {a}x + {aa})$; the limit is ${aa} + {aa} + {aa} = {k}$.", aa = a * a)
        } else {
            format!("$x^2 - ({a})^2 = ({lin})(x - ({}) )$; after cancelling, the limit is ${a} + ({a}) = {k}$.", -a)
        },
        if cubic {
            "Cancel and evaluate x² + ax + a² at x = a → 3a².".into()
        } else {
            "Cancel and evaluate x + a at x = a → 2a.".into()
        },
        vec![
            mt(0.0, "set k = 0", format!("Plugging $x={a}$ directly gives 0/0. Continuity requires the cancelled limit, which is {k}.")),
            mt(if cubic { (a * a) as f64 } else { a as f64 }, "missed a factor", if cubic { format!("After factoring $x^3-a^3$, three terms survive: $a^2+a^2+a^2=3a^2={k}$.") } else { format!("After cancelling $x-a$, both $x$ and $a$ remain: $a+a=2a={k}$.") }),
            mt((-k) as f64, "sign error", format!("Be careful with the sign of $a={a}$; work out the limit directly.")),
        ],
        ("Continuity condition", "lim(x→a) f(x) = f(a)"))
}

fn g_calc_deriv_poly(rng: &mut Rng, level: u8) -> Task {
    let deg: usize = if level == 1 { 2 } else { 3 };
    let mut coeffs: Vec<i64> = Vec::new();
    for i in 0..=deg {
        if i == 0 {
            coeffs.push(nz(rng, -3, 3));
        } else {
            coeffs.push(rng.int(-4, 4));
        }
    }
    let x0 = nz(rng, -2, 3);
    let dcoeffs: Vec<i64> = coeffs[..coeffs.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, &c)| c * (deg - i) as i64)
        .collect();
    let mut answer = 0i64;
    for (i, &c) in dcoeffs.iter().enumerate() {
        answer += c * x0.pow((deg - 1 - i) as u32);
    }
    let mut fval = 0i64;
    for (i, &c) in coeffs.iter().enumerate() {
        fval += c * x0.pow((deg - i) as u32);
    }
    let constant = *coeffs.last().unwrap_or(&0);
    let f_tex = poly_tex(&coeffs, "x");
    let d_tex = poly_tex(&dcoeffs, "x");
    num_task("calculus", Some("derivatives"), "deriv-poly", "Polynomial derivative at a point",
        format!("If $f(x) = {f_tex}$, find $f'({x0})$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Differentiate term by term using the power rule; the constant term disappears.".into(),
            format!("$f'(x) = {d_tex}$; substitute $x={x0}$."),
        ],
        format!("$f'(x) = {d_tex}$. Evaluating at $x={x0}$ gives ${answer}$."),
        format!("Differentiate term by term, then substitute x = {x0}."),
        vec![
            mt(fval as f64, "computed f(x₀)", format!("That is $f({x0})$, the function value. The derivative is $f'(x) = {d_tex}$, then evaluate at ${x0}$.")),
            mt((answer + constant) as f64, "constant term survived", "The derivative of a constant is 0 — it disappears before substituting."),
            mt((-answer) as f64, "sign error", format!("Recheck the signs when substituting $x={x0}$ into ${d_tex}$.")),
        ],
        ("Term-by-term differentiation", "(xⁿ)′ = n xⁿ⁻¹"))
}

fn g_calc_deriv_exp_log(rng: &mut Rng, level: u8) -> Task {
    let mut forms = vec!["exp", "log"];
    if level >= 3 {
        forms.push("log-quad");
    }
    let form = *pick(rng, &forms);
    let unit = Some("derivatives");
    match form {
        "exp" => {
            let a = nz(rng, 1, 5);
            let k = nz(rng, 1, 5);
            let ans = (a * k) as f64;
            num_task("calculus", unit, "deriv-exp-log", "Derivative of an exponential",
                format!("If $f(x) = {a}e^{{{k}x}}$, find $f'(0)$."),
                ans, Some(ans.to_string()), 1e-6,
                vec![
                    "The derivative of $e^{kx}$ is $k e^{kx}$ — the chain rule brings the exponent coefficient down.".into(),
                    format!("So $f'(x) = {a} \\cdot {k}e^{{{k}x}}$; evaluate at $x=0$ using $e^0=1$."),
                ],
                format!("$f'(x) = {}e^{{{k}x}}$, so $f'(0) = {}\\cdot 1 = {ans}$.", a * k, a * k),
                "Chain rule: derivative of e^(kx) is k e^(kx).".into(),
                vec![
                    mt(a as f64, "forgot exponent coefficient", format!("$\\frac{{d}}{{dx}}e^{{{k}x}} = {k}e^{{{k}x}}$, not $e^{{{k}x}}$.")),
                    mt((a * k * k) as f64, "extra k", format!("At $x=0$, $e^{{{k}\\cdot 0}} = 1$, so only one factor {k} survives.")),
                    mt(0.0, "e^0 mistaken", "$e^0 = 1$, not 0."),
                ],
                ("Exponential rule", "(e^(kx))′ = k e^(kx)"))
        }
        "log" => {
            let a = nz(rng, 1, 4);
            let b = rng.int(1, 6);
            let mut x0 = nz(rng, -2, 3);
            if a * x0 + b <= 0 {
                x0 = 0;
            }
            let inner = a * x0 + b;
            let (n, d) = frac_reduce(a, inner);
            let ans = frac_num(n, d);
            num_task("calculus", unit, "deriv-exp-log", "Derivative of a logarithm",
                format!("If $f(x) = \\ln({ax})$, find $f'({x0})$.", ax = lin_tex(a, b, "x")),
                ans, Some(frac_display(n, d)), 1e-6,
                vec![
                    "Chain rule for logarithms: $\\frac{d}{dx}\\ln(u) = \\frac{u'}{u}$.".into(),
                    format!("Here $u = {}$ and $u' = {a}$. At $x={x0}$, $u = {inner}$.", lin_tex(a, b, "x")),
                ],
                format!("$f'(x) = \\frac{{{a}}}{{{}}}$. At $x={x0}$: $\\frac{{{a}}}{{{inner}}} = {}$.", lin_tex(a, b, "x"), frac_tex(n, d)),
                format!("u′/u = {a}/{inner}."),
                vec![
                    mt(frac_num(1, inner), "forgot chain-rule numerator", format!("The derivative of $\\ln(u)$ is $u'/u$, and $u'={a}$, so the numerator is {a}, not 1.")),
                    mt(frac_num(a, x0 + b), "denominator not ax+b", format!("The denominator must be the whole inside ${}$, which at $x={x0}$ is {inner}.", lin_tex(a, b, "x"))),
                    mt(-ans, "sign slip", "Check the sign of both numerator and inside."),
                ],
                ("Log derivative", "(ln u)′ = u′/u"))
        }
        _ => {
            let a = nz(rng, 1, 3);
            let b = nz(rng, 1, 6);
            let x0 = nz(rng, 1, 2);
            let inner = a * x0 * x0 + b;
            let (n, d) = frac_reduce(2 * a * x0, inner);
            let ans = frac_num(n, d);
            num_task("calculus", unit, "deriv-exp-log", "Logarithm of a quadratic",
                format!("If $f(x) = \\ln({})$, find $f'({x0})$.", poly_tex(&[a, 0, b], "x")),
                ans, Some(frac_display(n, d)), 1e-6,
                vec![
                    format!("$\\frac{{d}}{{dx}}\\ln(u) = \\frac{{u'}}{{u}}$ with $u = {}$ and $u'={}x = {}$ at $x={x0}$.", poly_tex(&[a, 0, b], "x"), 2 * a, 2 * a * x0),
                ],
                format!("$f'(x) = \\frac{{{ta}x}}{{{polytex}}}$. At $x={x0}$: $\\frac{{{tanum}}}{{{inner}}} = {frac}$.", ta = 2 * a, polytex = poly_tex(&[a, 0, b], "x"), tanum = 2 * a * x0, frac = frac_tex(n, d)),
                "u′/u with u = ax² + b.".into(),
                vec![
                    mt(frac_num(1, inner), "forgot u′", format!("The numerator must be $u' = {ta}x = {}$ at $x={x0}$.", 2 * a * x0, ta = 2 * a)),
                    mt(frac_num(2 * a, inner), "forgot x in chain", format!("The derivative of ${a}x^2+{b}$ is ${ta}x$, which equals {} at $x={x0}$.", 2 * a * x0, ta = 2 * a)),
                    mt(-ans, "sign slip", "Both u and u′ are positive here."),
                ],
                ("Log derivative", "(ln u)′ = u′/u"))
        }
    }
}

fn g_calc_deriv_trig(rng: &mut Rng, level: u8) -> Task {
    let mut forms = vec!["sin+lin", "tan"];
    if level >= 2 {
        forms.push("cos+sin");
    }
    let form = *pick(rng, &forms);
    let unit = Some("derivatives");
    match form {
        "sin+lin" => {
            let a = nz(rng, 1, 4);
            let k = nz(rng, 1, 5);
            let b = rng.int(-4, 4);
            let ans = (a * k + b) as f64;
            num_task("calculus", unit, "deriv-trig", "Trig derivative at zero",
                format!("If $f(x) = {a}\\sin({k}x){}$, find $f'(0)$.", if b == 0 { String::new() } else { format!("{}x", tex_signed(b)) }),
                ans, Some(fmt_num(ans)), 1e-6,
                vec![
                    "$\\frac{d}{dx}\\sin(kx) = k\\cos(kx)$; the derivative of $bx$ is just $b$.".into(),
                    format!("At $x=0$, $\\cos 0 = 1$, so the trig term contributes ${}$ and the linear term contributes ${b}$.", a * k),
                ],
                format!("$f'(x) = {ak}\\cos({k}x){}$, so $f'(0) = {ak}(1){} = {ans}$.", if b == 0 { String::new() } else { tex_signed(b) }, if b == 0 { String::new() } else { format!("{}", tex_signed(b)) }, ak = a * k),
                "Chain rule for sin(kx) plus the linear derivative.".into(),
                vec![
                    mt((a + b) as f64, "forgot k", format!("$\\sin({k}x)$ differentiates to ${k}\\cos({k}x)$, contributing ${}$ at 0.", a * k)),
                    mt((a * k) as f64, "forgot linear term", format!("The derivative of ${b}x$ is ${b}$; don’t drop it.")),
                    mt((-a * k + b) as f64, "sign error", format!("The derivative of sine is +cosine; $\\cos 0=1$, so the trig term is +{}.", a * k)),
                ],
                ("Trig derivatives", "(sin kx)′ = k cos(kx)"))
        }
        "tan" => {
            let a = nz(rng, 1, 4);
            let k = nz(rng, 1, 4);
            let ans = (a * k) as f64;
            num_task("calculus", unit, "deriv-trig", "Derivative of tangent",
                format!("If $f(x) = {a}\\tan({k}x)$, find $f'(0)$."),
                ans, Some(fmt_num(ans)), 1e-6,
                vec![
                    "$\\frac{d}{dx}\\tan(kx) = k\\sec^2(kx)$.".into(),
                    "At $x=0$, $\\sec^2 0 = 1$, so the derivative is the coefficient of the inner argument times a.".into(),
                ],
                format!("$f'(x) = {ak}\\sec^2({k}x)$, so $f'(0) = {ak}\\cdot 1 = {ans}$.", ak = a * k),
                "d/dx tan(kx) = k sec²(kx); sec²0 = 1.".into(),
                vec![
                    mt(a as f64, "forgot k", format!("The chain rule multiplies by the inner derivative {k}, giving {}.", a * k)),
                    mt(0.0, "tan 0 = 0 confusion", "The derivative of tan at 0 is sec²0 = 1, not tan 0 = 0."),
                    mt(frac_num(a, k), "divided by k", "Chain rule multiplies by k, it does not divide by it."),
                ],
                ("Tangent derivative", "(tan kx)′ = k sec²(kx)"))
        }
        _ => {
            let a = nz(rng, 1, 4);
            let k = nz(rng, 1, 4);
            let b = nz(rng, 1, 4);
            let m = nz(rng, 1, 4);
            let ans = (a * k) as f64;
            num_task("calculus", unit, "deriv-trig", "Mixed trig derivative at zero",
                format!("If $f(x) = {a}\\sin({k}x) + {b}\\cos({m}x)$, find $f'(0)$."),
                ans, Some(fmt_num(ans)), 1e-6,
                vec![
                    "Differentiate each term with the chain rule: $(\\sin kx)' = k\\cos(kx)$ and $(\\cos mx)' = -m\\sin(mx)$.".into(),
                    "At $x=0$, the cosine term in the derivative of the sine survives ($\\cos 0=1$); the sine term from the cosine part vanishes ($\\sin 0=0$).".into(),
                ],
                format!("$f'(x) = {ak}\\cos({k}x) - {bm}\\sin({m}x)$. At $x=0$: ${ak}(1) - {bm}(0) = {ans}$.", ak = a * k, bm = b * m),
                "Only the sin(kx) term contributes at x = 0: its derivative is a·k·cos 0 = a·k, while the derivative of cos(mx) vanishes.".into(),
                vec![
                    mt((b * m) as f64, "used the cosine coefficient", format!("The $\\cos({m}x)$ term differentiates to -{bm}\\sin({m}x)$, whose value at $x=0$ is 0. The surviving term comes from $\\sin({k}x)$: ${ak}\\cos 0 = {ans}$.", bm = b * m, ak = a * k)),
                    mt((a * k - b * m) as f64, "kept the vanishing term", format!("At $x=0$, $\\sin 0 = 0$ kills the -{bm}\\sin({m}x)$ term; only the sine term contributes ${ak}$.", bm = b * m, ak = a * k)),
                    mt(0.0, "assumed all trig vanishes", "The derivative of sin(kx) is k cos(kx), and cos 0 = 1."),
                ],
                ("Trig derivatives", "(sin kx)′ = k cos kx, (cos mx)′ = −m sin mx"))
        }
    }
}

fn g_calc_deriv_implicit(rng: &mut Rng, level: u8) -> Task {
    let unit = Some("derivatives");
    if level >= 3 && rng.chance(0.5) {
        let mut x0 = nz(rng, -2, 2);
        let mut y0 = nz(rng, -2, 2);
        while x0 + 2 * y0 == 0 {
            y0 = nz(rng, -2, 2);
        }
        let c = x0 * x0 + x0 * y0 + y0 * y0;
        let num = -(2 * x0 + y0);
        let den = x0 + 2 * y0;
        let (n, d) = frac_reduce(num, den);
        let ans = frac_num(num, den);
        let _ = &mut x0;
        return num_task("calculus", unit, "deriv-implicit", "Implicit curve x² + xy + y²",
            format!("For the curve $x^2 + xy + y^2 = {c}$, find $\\frac{{dy}}{{dx}}$ at the point $({x0}, {y0})$."),
            ans, Some(frac_display(n, d)), 1e-6,
            vec![
                "Differentiate both sides in x, treating y as a function of x: $2x + y + x y' + 2y y' = 0$.".into(),
                format!("At $({x0}, {y0})$, group y′ terms: $(x+2y)y' = -(2x+y)$."),
            ],
            format!("Differentiating: $2x + y + xy' + 2yy' = 0$. So $y' = -\\frac{{2x+y}}{{x+2y}}$. At $({x0},{y0})$: $y' = -\\frac{{{tx}+({y0})}}{{{x0}+2({y0})}} = {frac}$.", tx = 2 * x0, frac = frac_tex(n, d)),
            "Differentiate implicitly, group y′ and substitute the point.".into(),
            vec![
                mt(frac_num(2 * x0 + y0, x0 + 2 * y0), "missing minus sign", "Moving the non-y′ terms to the other side introduces a minus sign: y′ = −(2x+y)/(x+2y)."),
                mt(frac_num(-(x0 + 2 * y0), 2 * x0 + y0), "flipped derivative", "The coefficient of y′ is x + 2y, so divide by x + 2y, not by 2x + y."),
                mt(frac_num(-2 * x0 - y0, x0 + y0), "missed 2y from y²", "The derivative of $y^2$ is $2y\\,y'$, so the y′ coefficient includes 2y."),
            ],
            ("Implicit differentiation", "d/dx(y²) = 2y·y′"));
    }
    let triples: [[i64; 3]; 6] = [
        [3, 4, 5],
        [4, 3, 5],
        [6, 8, 10],
        [8, 6, 10],
        [5, 12, 13],
        [12, 5, 13],
    ];
    let t = *pick(rng, &triples);
    let mut x0 = t[0];
    let mut y0 = t[1];
    let r = t[2];
    if rng.chance(0.5) {
        x0 = -x0;
    }
    if rng.chance(0.5) {
        y0 = -y0;
    }
    let (n, d) = frac_reduce(-x0, y0);
    let ans = frac_num(n, d);
    num_task("calculus", unit, "deriv-implicit", "Implicit slope on a circle",
        format!("For the circle $x^2 + y^2 = {}$, find $\\frac{{dy}}{{dx}}$ at the point $({x0}, {y0})$.", r * r),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "Differentiate both sides in x: $2x + 2y y' = 0$.".into(),
            "Solve for y′: $y' = -x/y$, then substitute the given point.".into(),
        ],
        format!("$2x + 2yy' = 0 \\Rightarrow y' = -\\frac{{x}}{{y}}$. At $({x0},{y0})$: $y' = -\\frac{{{x0}}}{{{y0}}} = {}$.", frac_tex(n, d)),
        "Implicit differentiation of x²+y²=R² gives y′ = −x/y.".into(),
        vec![
            mt(frac_num(x0, y0), "missing minus sign", "From $2x + 2yy' = 0$ we get $y' = -x/y$: the minus sign is essential."),
            mt(frac_num(-y0, x0), "flipped coordinates", "The slope is $-(horizontal)/(vertical) = -x/y$, not $-y/x$."),
            mt(frac_num(-y0, -x0), "sign slip", format!("Check the signs carefully: $x={x0}$, $y={y0}$, so $-x/y = {}$.", frac_tex(n, d))),
        ],
        ("Circle slope", "x²+y²=R² ⇒ dy/dx = −x/y"))
}

fn g_calc_deriv_second(rng: &mut Rng, level: u8) -> Task {
    let deg: usize = if level == 1 { 2 } else { 3 };
    let mut coeffs: Vec<i64> = Vec::new();
    for i in 0..=deg {
        if i == 0 {
            coeffs.push(nz(rng, -3, 3));
        } else {
            coeffs.push(rng.int(-4, 4));
        }
    }
    let x0 = nz(rng, -2, 2);
    let first: Vec<i64> = coeffs[..coeffs.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, &c)| c * (deg - i) as i64)
        .collect();
    let d2: Vec<i64> = first[..first.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, &c)| c * (deg - 1 - i) as i64)
        .collect();
    let eval = |arr: &[i64], x: i64| -> i64 {
        let mut s = 0;
        for (i, &c) in arr.iter().enumerate() {
            s += c * x.pow((arr.len() - 1 - i) as u32);
        }
        s
    };
    let answer = eval(&d2, x0);
    let first_val = eval(&first, x0);
    let fval = eval(&coeffs, x0);
    let no_dec: i64 = coeffs[..coeffs.len() - 1]
        .iter()
        .enumerate()
        .map(|(i, &c)| c * (deg - i) as i64 * x0.pow((deg - i) as u32))
        .sum();
    num_task("calculus", Some("derivatives"), "deriv-second", "Second derivative at a point",
        format!("If $f(x) = {}$, find $f''({x0})$.", poly_tex(&coeffs, "x")),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Differentiate once, then differentiate the result again.".into(),
            format!("First derivative: $f'(x) = {}$. Differentiate that to get $f''(x) = {}$.", poly_tex(&first, "x"), poly_tex(&d2, "x")),
        ],
        format!("$f'(x) = {}$, then $f''(x) = {}$. At $x={x0}$: ${answer}$.", poly_tex(&first, "x"), poly_tex(&d2, "x")),
        format!("Differentiate twice and substitute x = {x0}."),
        vec![
            mt(first_val as f64, "used the first derivative", format!("You computed $f'({x0})={first_val}$. Differentiate once more to get $f''(x)={}$.", poly_tex(&d2, "x"))),
            mt(fval as f64, "used the function value", format!("That is $f({x0})$, not a derivative. First find $f'(x)={}$, then differentiate again.", poly_tex(&first, "x"))),
            mt(no_dec as f64, "did not decrement the power", format!("When differentiating $x^{deg}$ you get ${deg}x^{}$, not ${deg}x^{deg}$. Apply the power rule carefully both times.", deg - 1)),
        ],
        ("Higher derivatives", "(xⁿ)″ = n(n−1)xⁿ⁻²"))
}

// ── Calculus: applications ──────────────────────────────────────────────────
fn g_calc_app_normal(rng: &mut Rng, level: u8) -> Task {
    let _ = level;
    let mut x0 = nz(rng, -2, 2);
    let a = nz(rng, 1, 3);
    let b = rng.int(-4, 4);
    let c = rng.int(-4, 4);
    let mut m = 2 * a * x0 + b;
    if m == 0 {
        x0 = if x0 >= 0 { x0 + 1 } else { x0 - 1 };
        m = 2 * a * x0 + b;
    }
    let f_tex = poly_tex(&[a, b, c], "x");
    let (n, d) = frac_reduce(-1, m);
    let ans = frac_num(-1, m);
    num_task("calculus", Some("applications"), "app-normal", "Slope of a normal line",
        format!("For $y = {f_tex}$ at $x = {x0}$, what is the slope of the line normal (perpendicular) to the curve?"),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            format!("First find the tangent slope $m = f'({x0})$."),
            "Perpendicular slopes satisfy $m_1 m_2 = -1$; the normal slope is $-1/m$.".into(),
        ],
        format!("$f'(x) = {}$, so the tangent slope at $x={x0}$ is $m={m}$. The normal slope is $-\\frac{{1}}{{{m}}} = {}$.", poly_tex(&[2 * a, b], "x"), frac_tex(n, d)),
        "Normal slope = −1/(tangent slope).".into(),
        vec![
            mt(m as f64, "used tangent slope", "That is the tangent slope; the normal line is perpendicular to the tangent, so its slope is −1/m."),
            mt(frac_num(1, m), "missing minus sign", "Perpendicular slopes multiply to −1, so the normal slope is −1/m."),
            mt((-m) as f64, "used negative, not reciprocal", "Perpendicular means negative reciprocal: −1/m, not −m."),
        ],
        ("Normal line", "m_normal = −1 / f′(x₀)"))
}

fn g_calc_app_extrema(rng: &mut Rng, level: u8) -> Task {
    let _ = level;
    let c = rng.int(1, 4);
    let d = rng.int(-5, 5);
    let ask_max = rng.chance(0.5);
    let coeffs = [1, 0, -3 * c * c, d];
    let answer = if ask_max {
        d + 2 * c * c * c
    } else {
        d - 2 * c * c * c
    };
    let other = if ask_max {
        d - 2 * c * c * c
    } else {
        d + 2 * c * c * c
    };
    let title = if ask_max {
        "Local maximum of a cubic"
    } else {
        "Local minimum of a cubic"
    };
    num_task("calculus", Some("applications"), "app-extrema", title,
        format!("Let $f(x) = {}$. Find the value of its local {}.", poly_tex(&coeffs, "x"), if ask_max { "maximum" } else { "minimum" }),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Find $f'(x) = 3x^2 - {}$ = $3(x-{c})(x+{c})$; the critical points are $x = \\pm {c}$.", 3 * c * c),
            format!("Use the second derivative $f''(x) = 6x$: positive means a minimum, negative means a maximum. The local {} is at $x={}$.", if ask_max { "maximum" } else { "minimum" }, if ask_max { format!("-{c}") } else { format!("+{c}") }),
        ],
        format!("$f'(x) = 3(x-{c})(x+{c})$; critical points are $x=\\pm {c}$. $f''(x)=6x$, so $x={}$ is the local {}. Value: $f({}) = {answer}$.", if ask_max { format!("-{c}") } else { format!("+{c}") }, if ask_max { "maximum" } else { "minimum" }, if ask_max { format!("-{c}") } else { format!("{c}") }),
        format!("Critical points ±{c}; second derivative picks the {}.", if ask_max { "maximum" } else { "minimum" }),
        vec![
            mt(other as f64, "other extremum", format!("That is the local {} value. The second derivative $6x$ picks the correct point: x={}.", if ask_max { "minimum" } else { "maximum" }, if ask_max { format!("-{c}") } else { format!("+{c}") })),
            mt(if ask_max { (d + c * c * c) as f64 } else { (d - c * c * c) as f64 }, "sign error in x³", format!("At $x={}$, $x^3 = {}$ and $-3{c}^2 x = {}$; combining gives ${answer}$.", if ask_max { format!("-{c}") } else { format!("{c}") }, if ask_max { format!("-{}", c * c * c) } else { format!("{}", c * c * c) }, if ask_max { format!("+{}", 3 * c * c * c) } else { format!("-{}", 3 * c * c * c) })),
            mt(d as f64, "used x = 0", "x = 0 is not a critical point here: f′(0) = −3c² ≠ 0."),
        ],
        ("Extrema of a cubic", "f′(x)=0; f″>0 ⇒ min, f″<0 ⇒ max"))
}

fn g_calc_app_kinematics(rng: &mut Rng, level: u8) -> Task {
    let a = nz(rng, 1, 2);
    let b = rng.int(-3, 3);
    let c = rng.int(-4, 4);
    let d = rng.int(-3, 3);
    let t0 = rng.int(1, 3);
    let ask_acc = level >= 2 && rng.chance(0.5);
    let vel = 3 * a * t0 * t0 + 2 * b * t0 + c;
    let acc = 6 * a * t0 + 2 * b;
    let answer = if ask_acc { acc } else { vel };
    let s_tex = poly_tex(&[a, b, c, d], "t");
    let v_tex = poly_tex(&[3 * a, 2 * b, c], "t");
    let a_tex = poly_tex(&[6 * a, 2 * b], "t");
    let title = if ask_acc {
        "Acceleration from position"
    } else {
        "Velocity from position"
    };
    let mut raw = vec![
        mt(
            if ask_acc {
                vel as f64
            } else {
                (a * t0.pow(3) + b * t0 * t0 + c * t0 + d) as f64
            },
            if ask_acc {
                "used velocity"
            } else {
                "used position"
            },
            if ask_acc {
                format!("You computed $s'({t0})={vel}$. Acceleration is the second derivative $s''(t)={a_tex}$.")
            } else {
                format!("That is $s({t0})$. Velocity is the derivative $s'(t)={v_tex}$.")
            },
        ),
        mt(
            if ask_acc {
                (6 * a * t0) as f64
            } else {
                (3 * a * t0 * t0 + 2 * b * t0) as f64
            },
            if ask_acc { "dropped 2b" } else { "dropped c" },
            if ask_acc {
                format!(
                    "The derivative of ${}t$ is ${}$, which contributes to acceleration.",
                    2 * b,
                    2 * b
                )
            } else {
                format!("The derivative of ${c}t$ is ${c}$; do not drop it.")
            },
        ),
        mt(
            -answer as f64,
            "sign slip",
            format!("Recheck the signs when substituting t = {t0}."),
        ),
    ];
    raw.push(mt(
        -answer as f64 + 1.5,
        "arithmetic slip",
        "Re-add the terms carefully.",
    ));
    num_task("calculus", Some("applications"), "app-kinematics", title,
        format!("A particle moves along a line with position $s(t) = {s_tex}$ (metres, t in seconds). Find its {} at $t={t0}$.", if ask_acc { "acceleration" } else { "velocity" }),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            if ask_acc { "Acceleration is the derivative of velocity, so differentiate s(t) twice: a(t) = s″(t).".into() } else { "Velocity is the derivative of position: v(t) = s′(t).".into() },
            if ask_acc {
                format!("s′(t) = {v_tex}; now differentiate again: s″(t) = {a_tex}.")
            } else {
                format!("s′(t) = {v_tex}.")
            },
        ],
        if ask_acc {
            format!("$s'(t)={v_tex}$ and $s''(t)={a_tex}$. At $t={t0}$: ${answer}$ m/s².")
        } else {
            format!("$s'(t)={v_tex}$. At $t={t0}$: ${answer}$ m/s.")
        },
        if ask_acc { "Acceleration = s″(t).".into() } else { "Velocity = s′(t).".into() },
        raw,
        ("Motion", "v(t)=s′(t), a(t)=s″(t)"))
}

fn g_calc_app_mvt(rng: &mut Rng, level: u8) -> Task {
    let _ = level;
    let a = rng.int(-2, 3);
    let b = a + 2 * rng.int(1, 3);
    let c = (a + b) / 2;
    let avg = a + b;
    num_task("calculus", Some("applications"), "app-mvt", "Mean Value Theorem point",
        format!("For $f(x) = x^2$ on the interval $[{a}, {b}]$, find the value $c$ guaranteed by the Mean Value Theorem with $f'(c) = \\frac{{f({b}) - f({a})}}{{{b} - ({a})}}$."),
        c as f64, Some(c.to_string()), 1e-6,
        vec![
            format!("The average rate of change is $\\frac{{{b}^2 - ({a})^2}}{{{b} - ({a})}} = {avg}$."),
            format!("Set $f'(c) = 2c$ equal to {avg} and solve for c."),
        ],
        format!("$\\frac{{f({b})-f({a})}}{{{b}-({a})}} = \\frac{{{} - {}}}{{{}}} = {avg}$. Set $f'(c)=2c={avg}$: $c={c}$, which lies in $[{a},{b}]$.", b * b, a * a, b - a),
        "Average slope on [a,b] for x² is a+b; 2c = a+b ⇒ c=(a+b)/2.".into(),
        vec![
            mt(avg as f64, "forgot to divide by 2", format!("You found the average slope a+b = {avg}, but f′(c)=2c, so c = (a+b)/2 = {c}.")),
            mt((b - a) as f64, "used interval length", "The interval length is not the average slope. Compute (b²−a²)/(b−a) = a+b first."),
            mt(((b - a) / 2) as f64, "midpoint offset", format!("The c-value is measured from 0: c=(a+b)/2={c}, not half the interval length.")),
        ],
        ("Mean Value Theorem", "f′(c) = (f(b)−f(a))/(b−a)"))
}

// ── Calculus: integrals ─────────────────────────────────────────────────────
fn g_calc_int_trig(rng: &mut Rng, _level: u8) -> Task {
    let form = *pick(rng, &["sin-half", "sin-pi", "sin-cos"]);
    let k = rng.int(1, 6);
    let unit = Some("integrals");
    match form {
        "sin-half" => num_task("calculus", unit, "int-trig", "Integral of sine",
            format!("Evaluate $\\int_0^{{\\pi/2}} {k}\\sin x\\,dx$."),
            k as f64, Some(k.to_string()), 1e-6,
            vec![
                "An antiderivative of $\\sin x$ is $-\\cos x$.".into(),
                format!("Evaluate $-{k}\\cos x$ from 0 to π/2: $\\cos(\\pi/2)=0$ and $\\cos 0=1$."),
            ],
            format!("$\\int_0^{{\\pi/2}} {k}\\sin x\\,dx = [-{k}\\cos x]_0^{{\\pi/2}} = -{k}(0) - (-{k}(1)) = {k}$."),
            "∫₀^{π/2} sin x dx = 1; scale by k.".into(),
            vec![
                mt((2 * k) as f64, "used interval [0,π]", "Over [0, π/2], cos goes from 1 to 0, giving 1 × k. Factor 2 would come from [0, π]."),
                mt((-k) as f64, "sign error", "$-\\cos(\\pi/2) - (-\\cos 0) = 0 + 1 = 1$, so the result is positive."),
                mt(0.0, "cos 0 mistaken", "cos 0 = 1, not 0."),
            ],
            ("Sine integral", "∫₀^(π/2) sin x dx = 1")),
        "sin-pi" => {
            let ans = 2 * k;
            num_task("calculus", unit, "int-trig", "Integral of sine over a full half-wave",
                format!("Evaluate $\\int_0^{{\\pi}} {k}\\sin x\\,dx$."),
                ans as f64, Some(ans.to_string()), 1e-6,
                vec![
                    "Antiderivative: $-\\cos x$.".into(),
                    "At π, cos π = −1; at 0, cos 0 = 1. The difference is 2, times k.".into(),
                ],
                format!("$[-{k}\\cos x]_0^{{\\pi}} = -{k}(-1) - (-{k}(1)) = {k} + {k} = {ans}$."),
                "The area under one arch of sin x is 2; scale by k.".into(),
                vec![
                    mt(k as f64, "forgot factor 2", "On [0, π], both halves of the arch contribute: cos π = −1 and cos 0 = 1 give a difference of 2, not 1."),
                    mt(-ans as f64, "sign error", "sin x is positive on (0, π), so the integral must be positive."),
                    mt(0.0, "assumed cancellation", "sin x does not change sign on (0, π); nothing cancels."),
                ],
                ("Sine arch", "∫₀^π sin x dx = 2"))
        }
        _ => {
            let (n, d) = frac_reduce(k, 2);
            let ans = frac_num(k, 2);
            num_task("calculus", unit, "int-trig", "Integral of sin x cos x",
                format!("Evaluate $\\int_0^{{\\pi/2}} {k}\\sin x\\cos x\\,dx$."),
                ans, Some(frac_display(n, d)), 1e-6,
                vec![
                    "Use $\\sin x\\cos x = \\frac{1}{2}\\sin(2x)$, or substitute $u=\\sin x$ with $du=\\cos x\\,dx$.".into(),
                    format!("With $u=\\sin x$, the integral is ${k}\\int_0^1 u\\,du = {k}\\cdot\\frac{{1}}{{2}}$."),
                ],
                format!("Let $u=\\sin x$, $du=\\cos x\\,dx$. Then $\\int_0^{{\\pi/2}} {k}\\sin x\\cos x\\,dx = {k}\\int_0^1 u\\,du = {k}\\cdot\\frac12 = {}$.", frac_tex(n, d)),
                "Substitute u = sin x; the integral becomes k∫₀¹ u du = k/2.".into(),
                vec![
                    mt(k as f64, "missing 1/2", "∫₀¹ u du = 1/2, so the answer is k/2, not k."),
                    mt(0.0, "thought it cancels", "sin x and cos x are both positive on (0, π/2), so the integral is positive."),
                    mt(frac_num(k, 4), "extra 1/2", "The substitution u = sin x has du = cos x dx with no extra constant; ∫₀¹ u du = 1/2, giving k/2."),
                ],
                ("Sine-cosine integral", "∫₀^(π/2) sin x cos x dx = 1/2"))
        }
    }
}

fn g_calc_int_log_exp(rng: &mut Rng, level: u8) -> Task {
    let unit = Some("integrals");
    if level >= 2 && rng.chance(0.5) {
        let k = rng.int(1, 5) * 2;
        let (n, d) = frac_reduce(k, 2);
        let ans = frac_num(k, 2);
        return num_task("calculus", unit, "int-log-exp", "Exponential with a linear exponent",
            format!("If $\\int_0^1 {k}e^{{2x}}\\,dx = c(e^2 - 1)$, find $c$."),
            ans, Some(frac_display(n, d)), 1e-6,
            vec![
                "Substitute $u=2x$, $du=2\\,dx$, so $dx=du/2$.".into(),
                format!("The integral becomes $\\frac{{{k}}}{{2}}\\int_0^2 e^u\\,du = \\frac{{{k}}}{{2}}(e^2 - 1)$."),
            ],
            format!("Let $u=2x$: $\\int_0^1 {k}e^{{2x}}dx = \\frac{{{k}}}{{2}}\\int_0^2 e^u du = \\frac{{{k}}}{{2}}(e^2-1)$, so $c={}$.", frac_tex(n, d)),
            "u = 2x gives a factor 1/2; ∫ e^u du = e^u.".into(),
            vec![
                mt(k as f64, "forgot du factor", format!("$du=2\\,dx$ gives a factor $1/2$, so $c={k}/2$.")),
                mt((2 * k) as f64, "multiplied instead of dividing", "dx = du/2, so divide by 2, not multiply."),
                mt(frac_num(k, 4), "double-counted 1/2", format!("Substituting $u=2x$ contributes one factor 1/2; ∫₀² e^u du = e²−1. So c={k}/2.")),
            ],
            ("Exponential integral", "∫ e^(2x) dx = ½ e^(2x)"));
    }
    let m = rng.int(1, 5);
    let k = rng.int(1, 6);
    let ans = k * m;
    num_task("calculus", unit, "int-log-exp", "Integral giving a logarithm",
        format!("Evaluate $\\int_1^{{e^{{{m}}}}} \\frac{{{k}}}{{x}}\\,dx$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "An antiderivative of $1/x$ is $\\ln x$.".into(),
            format!("Evaluate ${k}\\ln x$ from 1 to $e^{{{m}}}$; use $\\ln(e^{{{m}}})={m}$ and $\\ln 1=0$."),
        ],
        format!("$\\int_1^{{e^{{{m}}}}} \\frac{{{k}}}{{x}}dx = [{k}\\ln x]_1^{{e^{{{m}}}}} = {k}\\cdot {m} - 0 = {ans}$."),
        "∫(1/x) dx = ln x; ln(e^m) = m.".into(),
        vec![
            mt(k as f64, "ignored exponent m", format!("The upper limit is $e^{{{m}}}$, so $\\ln x$ evaluates to ln(e^{m}) = {m}, not 1. Multiply by k.")),
            mt(frac_num(k, m), "divided by m", "ln(e^m) = m is a multiplier, not a divisor."),
            mt((k + m) as f64, "added instead of multiplying", format!("${k}\\ln(e^{{{m}}}) = {k}\\cdot {m}$, not {k}+{m}.")),
        ],
        ("Reciprocal integral", "∫ₐᵇ dx/x = ln(b/a)"))
}

fn g_calc_int_ftc(rng: &mut Rng, level: u8) -> Task {
    let a = rng.int(1, 3);
    let k = nz(rng, 1, 4);
    let c = rng.int(-4, 4);
    let x0 = nz(rng, 1, 2);
    let unit = Some("integrals");
    if level >= 3 {
        let inner = x0 * x0;
        let f_inner = inner.pow(3) + k * inner + c;
        let answer = f_inner * 2 * x0;
        num_task("calculus", unit, "int-ftc", "FTC with a variable upper limit",
            format!("If $F(x) = \\int_{{{a}}}^{{x^2}} (t^3 + {k}t{})\\,dt$, find $F'({x0})$.", if c == 0 { String::new() } else { tex_signed(c) }),
            answer as f64, Some(answer.to_string()), 1e-6,
            vec![
                "FTC part 1: $\\frac{d}{dx}\\int_a^{g(x)} f(t)dt = f(g(x))\\,g'(x)$.".into(),
                format!("Here $g(x)=x^2$, so $F'(x) = ((x^2)^3 + {k}x^2{})\\cdot 2x$. At $x={x0}$, $x^2={inner}$.", if c == 0 { String::new() } else { tex_signed(c) }),
            ],
            format!("$F'(x) = ((x^2)^3 + {k}x^2{})\\cdot 2x$. At $x={x0}$: $({inner}^3 + {k}({inner}){})\\cdot {} = {f_inner}\\cdot {} = {answer}$.", if c == 0 { String::new() } else { tex_signed(c) }, if c == 0 { String::new() } else { tex_signed(c) }, 2 * x0, 2 * x0),
            "FTC plus the chain rule for the upper limit x².".into(),
            vec![
                mt(f_inner as f64, "forgot chain rule", format!("You evaluated $f(x^2)$ but forgot to multiply by the derivative of $x^2$, which is $2x={}$ at $x={x0}$.", 2 * x0)),
                mt((x0.pow(3) + k * x0 + c) as f64, "used x instead of x²", format!("The upper limit is $x^2$, so the integrand is evaluated at $t=x^2={inner}$, not $t={x0}$.")),
                mt((3 * inner * inner + k) as f64, "differentiated integrand", "Differentiate the integral with respect to its upper limit (FTC); do not differentiate the integrand in t."),
            ],
            ("FTC + chain rule", "d/dx ∫ₐ^{g(x)} f(t)dt = f(g(x))g′(x)"))
    } else {
        let answer = x0.pow(3) + k * x0 + c;
        num_task("calculus", unit, "int-ftc", "Fundamental Theorem, part 1",
            format!("If $F(x) = \\int_{{{a}}}^{{x}} (t^3 + {k}t{})\\,dt$, find $F'({x0})$.", if c == 0 { String::new() } else { tex_signed(c) }),
            answer as f64, Some(answer.to_string()), 1e-6,
            vec![
                "FTC part 1: the derivative of $\\int_a^x f(t)dt$ is $f(x)$.".into(),
                format!("So $F'(x) = x^3 + {k}x{}$; substitute $x={x0}$.", if c == 0 { String::new() } else { tex_signed(c) }),
            ],
            format!("By the Fundamental Theorem, $F'(x) = x^3 + {k}x{}$. At $x={x0}$: ${x0}^3 + {k}({x0}){} = {answer}$.", if c == 0 { String::new() } else { tex_signed(c) }, if c == 0 { String::new() } else { tex_signed(c) }),
            "FTC part 1 undoes the integral: F′(x) = f(x).".into(),
            vec![
                mt((a.pow(3) + k * a + c) as f64, "used lower limit a", "The lower limit is a constant; differentiating with respect to the upper limit x gives f(x), not f(a)."),
                mt((3 * x0 * x0 + k) as f64, "differentiated integrand", "You differentiated f(x). FTC says F′(x) = f(x) itself."),
                mt(0.0, "assumed integral differentiates to 0", "F(x) is an accumulation function, not a constant; its derivative is the integrand."),
            ],
            ("FTC part 1", "d/dx ∫ₐˣ f(t)dt = f(x)"))
    }
}

fn g_calc_int_trig_power(rng: &mut Rng, level: u8) -> Task {
    let k = rng.int(1, 8);
    let unit = Some("techniques");
    if level >= 3 && rng.chance(0.5) {
        let (n, d) = frac_reduce(k, 2);
        let ans = frac_num(k, 2);
        return num_task("calculus", unit, "int-trig-power", "Half-angle integral",
            format!("If $\\int_0^{{\\pi}} {k}\\sin^2 x\\,dx = c\\pi$, find $c$."),
            ans, Some(frac_display(n, d)), 1e-6,
            vec![
                "Use the half-angle identity $\\sin^2 x = \\frac{1-\\cos 2x}{2}$.".into(),
                format!("$\\int_0^{{\\pi}} \\frac{{1-\\cos 2x}}{{2}}dx = \\frac{{\\pi}}{{2}}$, multiply by {k}."),
            ],
            format!("$\\int_0^{{\\pi}} {k}\\sin^2 x\\,dx = {k}\\int_0^{{\\pi}} \\frac{{1-\\cos 2x}}{{2}}dx = {k}\\cdot\\frac{{\\pi}}{{2}} = {}\\pi$, so $c={}$.", frac_tex(n, d), frac_tex(n, d)),
            "sin²x averages to 1/2 over a period; ∫₀^π sin²x dx = π/2.".into(),
            vec![
                mt(k as f64, "forgot half-angle 1/2", "$\\sin^2 x = (1-\\cos 2x)/2$; the 1/2 is essential, giving $c=k/2$."),
                mt(frac_num(k, 4), "extra 1/2 from 2x?", "The cos 2x term integrates to zero over [0, π]; only the constant 1/2 times interval length π survives, so $c=k/2$."),
                mt(0.0, "thought it cancels", "sin² x ≥ 0 and is not zero on (0, π), so the integral is positive."),
            ],
            ("Half-angle", "sin²x = (1−cos 2x)/2"));
    }
    let (n, d) = frac_reduce(k, 2);
    let ans = frac_num(k, 2);
    num_task("calculus", unit, "int-trig-power", "Trig product integral",
        format!("Evaluate $\\int_0^{{\\pi/2}} {k}\\sin x\\cos x\\,dx$."),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "Use $\\sin x\\cos x = \\frac{1}{2}\\sin 2x$, or substitute $u = \\sin x$ with $du = \\cos x\\,dx$.".into(),
            format!("With $u=\\sin x$, the limits become $0$ to $1$ and the integral is ${k}\\int_0^1 u\\,du = \\frac{{{k}}}{{2}}$."),
        ],
        format!("Let $u=\\sin x$: $\\int_0^{{\\pi/2}} {k}\\sin x\\cos x\\,dx = {k}\\int_0^1 u\\,du = \\frac{{{k}}}{{2}}$."),
        "u = sin x gives k∫₀¹ u du = k/2.".into(),
        vec![
            mt(k as f64, "missing 1/2", "∫₀¹ u du = 1/2, so the answer is k/2."),
            mt(frac_num(k, 4), "extra 1/2", "After u = sin x, the integral is simply k∫₀¹ u du = k/2."),
            mt(0.0, "thought it cancels", "Both factors are positive on (0, π/2), so no cancellation."),
        ],
        ("Double-angle", "sin x cos x = ½ sin 2x"))
}

fn g_calc_int_partial(rng: &mut Rng, _level: u8) -> Task {
    let p = rng.int(1, 3);
    let q = p + rng.int(1, 4);
    let k = rng.int(1, 5);
    let (n, d) = frac_reduce(k, q - p);
    let ans = frac_num(n, d);
    num_task("calculus", Some("techniques"), "int-partial", "Partial-fraction constant",
        format!("Find the constant $A$ in $\\frac{{{k}}}{{(x+{p})(x+{q})}} = \\frac{{A}}{{x+{p}}} + \\frac{{B}}{{x+{q}}}$."),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            format!("Multiply both sides by the denominator: ${k} = A(x+{q}) + B(x+{p})$."),
            format!("Cover-up: set $x=-{p}$ to kill B. Then $A({q}-{p}) = {k}$."),
        ],
        format!("Multiply by $(x+{p})(x+{q})$: ${k} = A(x+{q}) + B(x+{p})$. Setting $x=-{p}$ gives $A({q}-{p}) = {k}$, so $A = \\frac{{{k}}}{{{}}} = {}$.", q - p, frac_tex(n, d)),
        format!("Cover up (x+{p}) and evaluate at x = −{p}: A = {k}/({q}−{p}) = {}.", frac_tex(n, d)),
        vec![
            mt(frac_num(k, p - q), "sign error in q − p", format!("At $x=-{p}$, the factor $x+{q}$ equals ${q} - {p} = {}$, not {}.", q - p, p - q)),
            mt(frac_num(k, p + q), "added instead of subtracted", format!("At $x=-{p}$, $x+{q} = {q} - {p}$, not {q}+{p}.")),
            mt((k * (q - p)) as f64, "multiplied instead of dividing", format!("The equation is $A({}) = {k}$, so divide by {}, giving {}.", q - p, q - p, frac_tex(n, d))),
        ],
        ("Cover-up method", "A = k/(q−p)"))
}

fn g_calc_int_volume(rng: &mut Rng, level: u8) -> Task {
    let k = rng.int(1, 4);
    let b = if level >= 3 {
        rng.int(1, 5)
    } else {
        rng.int(1, 4)
    };
    let (n, d) = frac_reduce(k * k * b * b, 2);
    let ans = frac_num(n, d);
    num_task("calculus", Some("techniques"), "int-volume", "Volume of a solid of revolution",
        format!("The region under $y = {k}\\sqrt{{x}}$ from $x=0$ to $x={b}$ is rotated about the x-axis. Its volume is $c\\pi$. Find $c$."),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "Disk method: $V = \\pi\\int_a^b y^2\\,dx$.".into(),
            format!("Here $y^2 = {kx}$, so $V/\\pi = \\int_0^{{{b}}} {kx}\\,dx$.", kx = if k == 1 { "x".to_string() } else { format!("{k}x") }),
        ],
        format!("$V = \\pi\\int_0^{{{b}}} ({k}\\sqrt{{x}})^2dx = \\pi\\int_0^{{{b}}} {kx}\\,dx = \\pi\\cdot {kx}\\cdot\\frac{{{b}^2}}{{2}} = {frac}\\pi$, so $c={frac}$.", frac = frac_tex(n, d), kx = if k == 1 { "x".to_string() } else { format!("{k}x") }),
        "V = π∫ y² dx = π∫ k²x dx = π k²b²/2.".into(),
        vec![
            mt((k * k * b * b) as f64, "forgot 1/2 from integrating x", format!("∫₀ᵇ x dx = b²/2, so $c = k²b²/2 = {}$, not $k²b²$.", frac_tex(n, d))),
            mt(frac_num(k * b * b, 2), "forgot to square k", format!("In the disk method you square $y={k}\\sqrt{{x}}$: $y^2 = {kx}$, not {k}x.", kx = if k == 1 { "x".to_string() } else { format!("{k}x") })),
            mt(frac_num(k * k * b, 2), "integrated x as x²/2 wrong limit", "∫₀ᵇ k²x dx = k²b²/2; the b must be squared."),
        ],
        ("Disk method", "V = π∫ₐᵇ f(x)² dx"))
}

fn g_calc_int_arc(rng: &mut Rng, level: u8) -> Task {
    let b = if level >= 3 && rng.chance(0.35) { 8 } else { 3 };
    let (num, den) = if b == 8 { (52, 3) } else { (14, 3) };
    let ans = frac_num(num, den);
    let no_root = frac_num(2 * b, 3);
    let lower = frac_num(2, 3) * ((b + 1) as f64).powf(1.5);
    let no_one = frac_num(2, 3) * (b as f64).powf(1.5);
    num_task("calculus", Some("techniques"), "int-arc", "Arc length of a power curve",
        format!("Find the arc length of $y = \\frac{{2}}{{3}}x^{{3/2}}$ from $x = 0$ to $x = {b}$."),
        ans, Some(frac_display(num, den)), 1e-5,
        vec![
            "Arc length: $L = \\int_a^b \\sqrt{1+(y')^2}\\,dx$.".into(),
            format!("$y' = x^{{1/2}}$, so $1+(y')^2 = 1+x$ and $L = \\int_0^{{{b}}} \\sqrt{{1+x}}\\,dx$."),
        ],
        format!("$y'=\\sqrt{{x}}$, so $L=\\int_0^{{{b}}} \\sqrt{{1+x}}\\,dx = \\left[\\frac{{2}}{{3}}(1+x)^{{3/2}}\\right]_0^{{{b}}} = \\frac{{2}}{{3}}(({bp})^{{3/2}}-1) = {frac}$.", bp = b + 1, frac = frac_tex(num, den)),
        format!("y′ = √x; integrate √(1+x) from 0 to {b}."),
        vec![
            mt(no_root, "dropped square root", format!("$\\sqrt{{1+(y')^2}} = \\sqrt{{1+x}}$, not $1+x$; integrating without the root gives {} instead of {}.", frac_tex(2 * b, 3), frac_tex(num, den))),
            mt(lower, "forgot lower limit", "At x=0, $\\frac{2}{3}(1+x)^{3/2}=\\frac{2}{3}$, so subtract $\\frac{2}{3}$ from the upper value."),
            mt(no_one, "forgot +1 under root?", "The integrand is $\\sqrt{1+x}$, not $\\sqrt{x}$; the +1 comes from the 1 in the arc-length formula."),
        ],
        ("Arc length", "L = ∫ₐᵇ √(1+(y′)²) dx"))
}

// ── Calculus: series & ODEs ─────────────────────────────────────────────────
fn g_calc_series_geom_finite(rng: &mut Rng, level: u8) -> Task {
    let r: i64 = if level >= 3 && rng.chance(0.4) { 3 } else { 2 };
    let terms = if level >= 3 {
        rng.int(4, 6)
    } else {
        rng.int(4, 5)
    };
    let a = rng.int(1, 4);
    let rp = r.pow(terms as u32);
    let answer = a * (rp - 1) / (r - 1);
    num_task("calculus", Some("series"), "series-geom-finite", "Finite geometric sum",
        format!("Evaluate $\\sum_{{n=0}}^{{{p}}} {a}\\cdot {r}^{{\\,n}}$.", p = terms - 1),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Finite geometric sum: $\\sum_{n=0}^{N-1} a r^n = a\\frac{r^N-1}{r-1}$.".into(),
            format!("Here $a={a}$, $r={r}$, $N={terms}$: compute ${a}\\frac{{{r}^{{{terms}}}-1}}{{{r}-1}}$."),
        ],
        format!("The sum has {terms} terms with first term {a} and ratio {r}. $S = {a}\\frac{{{r}^{{{terms}}}-1}}{{{r}-1}} = {a}\\cdot\\frac{{{rp}-1}}{{{rd}}} = {answer}$.", rd = r - 1),
        format!("Use a(r^N − 1)/(r − 1) with N = {terms}."),
        vec![
            mt((a * (rp - 1)) as f64, "forgot to divide by r−1", format!("The geometric formula includes a factor $\\frac{{1}}{{r-1}} = \\frac{{1}}{{{rd}}}$; dividing gives {answer}.", rd = r - 1)),
            mt((a * rp) as f64, "counted one extra term", format!("The sum runs from n=0 to n={} (that is {terms} terms), so the highest power is ${r}^{{{}}}$, not ${r}^{{{terms}}}$.", terms - 1, terms - 1)),
            mt((a * (r.pow((terms - 1) as u32) - 1) / (r - 1)) as f64, "off-by-one in N", format!("There are N terms for n=0,...,N−1; with the last exponent {}, N = {terms}.", terms - 1)),
        ],
        ("Finite geometric series", "Σ_{n=0}^{N−1} arⁿ = a(r^N−1)/(r−1)"))
}

fn g_calc_series_telescoping(rng: &mut Rng, level: u8) -> Task {
    let gap = if level >= 3 { 2 } else { 1 };
    let a = if level >= 3 {
        rng.int(0, 2)
    } else {
        rng.int(0, 4)
    };
    let k = rng.int(1, 5);
    let (num, den, ans, den_str) = if gap == 1 {
        let (n, d) = frac_reduce(k, a + 1);
        (n, d, frac_num(n, d), format!("(n+{a})(n+{})", a + 1))
    } else {
        let n = k * (2 * a + 3);
        let d = 2 * (a + 1) * (a + 2);
        let (n, d) = frac_reduce(n, d);
        (n, d, frac_num(n, d), format!("(n+{a})(n+{})", a + 2))
    };
    let mut mistakes = vec![
        mt(
            frac_num(k, a + 2),
            "off by one",
            if gap == 1 {
                format!(
                    "For n=1 the first term is $1/(1+{a}) = 1/{}$, not $1/{}$.",
                    a + 1,
                    a + 2
                )
            } else {
                format!(
                    "The two surviving terms are $1/{}$ and $1/{}$, not just one of them.",
                    a + 1,
                    a + 2
                )
            },
        ),
        mt(
            frac_num(1, a + 1),
            "dropped numerator k",
            format!("The numerator {k} multiplies the whole sum."),
        ),
    ];
    if gap == 2 {
        mistakes.push(mt(
            frac_num(k * (2 * a + 3), (a + 1) * (a + 2)),
            "forgot 1/2 from partial fractions",
            "With a gap of 2, the partial-fraction decomposition carries a factor 1/2.",
        ));
    }
    num_task(
        "calculus",
        Some("series"),
        "series-telescoping",
        "Telescoping series",
        format!("Evaluate $\\sum_{{n=1}}^{{\\infty}} \\frac{{{k}}}{{{den_str}}}$."),
        ans,
        Some(frac_display(num, den)),
        1e-6,
        vec![
            if gap == 1 {
                format!("Partial fractions: $\\frac{{1}}{{(n+{a})(n+{})}} = \\frac{{1}}{{n+{a}}} - \\frac{{1}}{{n+{}}}$ (check the gap of 1).", a + 1, a + 1)
            } else {
                format!("Partial fractions with a gap of 2: $\\frac{{1}}{{(n+{a})(n+{})}} = \\frac{{1}}{{2}}\\left(\\frac{{1}}{{n+{a}}} - \\frac{{1}}{{n+{}}}\\right)$.", a + 2, a + 2)
            },
            if gap == 1 {
                "Write the first few terms: everything cancels except the first term; the tail tends to 0.".into()
            } else {
                "After cancellation, two initial terms survive from each of the two shifted sequences; multiply by k.".into()
            },
        ],
        if gap == 1 {
            format!("$\\frac{{1}}{{(n+{a})(n+{})}} = \\frac{{1}}{{n+{a}}} - \\frac{{1}}{{n+{}}}$. The partial sum telescopes to $\\frac{{1}}{{{}}} - \\frac{{1}}{{N+{}}} \\to \\frac{{1}}{{{}}}$; multiply by {k}: {}$.", a + 1, a + 1, a + 1, a + 1, a + 1, frac_tex(num, den))
        } else {
            format!("$\\frac{{1}}{{(n+{a})(n+{})}} = \\frac12\\left(\\frac{{1}}{{n+{a}}}-\\frac{{1}}{{n+{}}}\\right)$. Summing: $\\frac12\\left(\\frac{{1}}{{{}}}+\\frac{{1}}{{{}}}\\right) = \\frac{{{}}}{{2({})({})}}$; times {k} gives {}$.", a + 2, a + 2, a + 1, a + 2, 2 * a + 3, a + 1, a + 2, frac_tex(num, den))
        },
        if gap == 1 {
            format!("Telescopes to k/(a+1) with a={a}.")
        } else {
            "Gap-2 telescopes leaving two terms.".into()
        },
        mistakes,
        ("Telescoping", "Σ 1/((n+a)(n+a+1)) = 1/(a+1)"),
    )
}

fn g_calc_series_convergence(rng: &mut Rng, level: u8) -> Task {
    let p_good = rng.int(2, 5);
    let r_num = rng.int(1, 3);
    let r_den = r_num + rng.int(1, 3);
    let kind = if level >= 3 {
        *pick(rng, &["p", "geom", "ratio"])
    } else {
        "p"
    };
    let (correct_text, correct_reason, wrongs) = match kind {
        "p" => (
            format!("$\\sum_{{n=1}}^{{\\infty}} \\frac{{1}}{{n^{{{p_good}}}}}$"),
            format!("This is a p-series with p = {p_good} > 1, so it converges."),
            vec![
                ("$\\sum_{n=1}^{\\infty} \\frac{1}{n}$".into(), "The harmonic series (p = 1) diverges, even though its terms go to 0.".into()),
                ("$\\sum_{n=1}^{\\infty} \\frac{1}{\\sqrt{n}}$".into(), "This is a p-series with p = 1/2 ≤ 1, so it diverges.".into()),
                ("$\\sum_{n=1}^{\\infty} \\frac{1}{n^{1/3}}$".into(), "Here p = 1/3 ≤ 1, so the p-series diverges.".into()),
            ],
        ),
        "geom" => (
            format!("$\\sum_{{n=0}}^{{\\infty}} \\left(\\frac{{{r_num}}}{{{r_den}}}\\right)^n$"),
            format!("Geometric with |r| = {r_num}/{r_den} < 1, so it converges."),
            vec![
                (format!("$\\sum_{{n=0}}^{{\\infty}} \\left(\\frac{{{r_den}}}{{{r_num}}}\\right)^n$"), format!("Geometric with ratio {r_den}/{r_num} > 1, so the terms grow and the series diverges.")),
                ("$\\sum_{n=1}^{\\infty} \\frac{1}{n}$".into(), "The harmonic series diverges.".into()),
                ("$\\sum_{n=1}^{\\infty} \\frac{n}{n+1}$".into(), "The terms tend to 1, not 0, so the series diverges by the nth-term test.".into()),
            ],
        ),
        _ => (
            format!("$\\sum_{{n=1}}^{{\\infty}} \\frac{{{r_num}^n}}{{n!}}$"),
            format!("Factorial growth beats exponential growth; the ratio test gives limit 0 < 1, so it converges (it is part of e^{r_num})."),
            vec![
                (format!("$\\sum_{{n=1}}^{{\\infty}} \\frac{{n!}}{{{r_num}^n}}$"), "Factorials grow faster than exponentials, so the terms do not tend to 0; the series diverges.".into()),
                ("$\\sum_{n=1}^{\\infty} \\frac{1}{n}$".into(), "The harmonic series (p = 1) diverges.".into()),
                ("$\\sum_{n=1}^{\\infty} \\left(1+\\frac{1}{n}\\right)^n$".into(), "The terms tend to e ≠ 0, so the nth-term test shows divergence.".into()),
            ],
        ),
    };
    let solution = format!(
        "{} {} {}",
        correct_reason,
        wrongs.get(0).map(|w| w.1.clone()).unwrap_or_default(),
        wrongs.get(1).map(|w| w.1.clone()).unwrap_or_default()
    );
    choice_task("calculus", Some("series"), "series-convergence", "Which series converges?",
        "Which of the following series converges?".into(),
        correct_text, correct_reason.clone(), wrongs, rng,
        vec![
            "Check p-series ($\\sum 1/n^p$ converges iff p>1), geometric series (|r|<1), and the nth-term test.".into(),
            "Remember: if the terms do not tend to 0, the series diverges immediately.".into(),
        ],
        solution,
        correct_reason,
        ("Convergence tests", "p-series: p > 1; geometric: |r| < 1"))
}

fn g_calc_ode_parametric(rng: &mut Rng, _level: u8) -> Task {
    let a = nz(rng, 1, 3);
    let b = rng.int(-3, 3);
    let c = nz(rng, 1, 3);
    let mut t0 = rng.int(1, 2);
    let mut dx = 2 * a * t0 + b;
    let mut guard = 0;
    while dx == 0 && guard < 20 {
        t0 = if t0 == 1 { 2 } else { 3 };
        dx = 2 * a * t0 + b;
        guard += 1;
    }
    if dx == 0 {
        return g_calc_ode_parametric(rng, _level);
    }
    let dy = 3 * c * t0 * t0;
    let (n, d) = frac_reduce(dy, dx);
    let ans = frac_num(n, d);
    num_task("calculus", Some("odes"), "ode-parametric", "Derivative of a parametric curve",
        format!("A curve is given parametrically by $x(t) = {}$ and $y(t) = {c}t^3$. Find $\\frac{{dy}}{{dx}}$ at $t = {t0}$.", poly_tex(&[a, b, 0], "t")),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "Use the parametric derivative formula $\\frac{dy}{dx} = \\frac{dy/dt}{dx/dt}$.".into(),
            format!("$x'(t) = {ta}t{}$, $y'(t) = {tc}t^2$. At $t={t0}$: $x'={dx}$, $y'={dy}$.", tex_signed(b), ta = 2 * a, tc = 3 * c),
        ],
        format!("$\\frac{{dy}}{{dx}} = \\frac{{{tc}t^2}}{{{ta}t{}}}$. At $t={t0}$: $\\frac{{{dy}}}{{{dx}}} = {}$.", tex_signed(b), frac_tex(n, d), ta = 2 * a, tc = 3 * c),
        format!("(dy/dt)/(dx/dt), evaluated at t = {t0}."),
        vec![
            mt(dy as f64, "used dy/dt", format!("That is $dy/dt = {dy}$. For a parametric curve, divide by $dx/dt = {dx}$.")),
            mt(dx as f64, "used dx/dt", format!("That is $dx/dt = {dx}$; the slope is $dy/dx = (dy/dt)/(dx/dt)$.")),
            mt(frac_num(dx, dy), "flipped ratio", "The formula is (dy/dt)/(dx/dt), derivative of y over derivative of x."),
        ],
        ("Parametric slope", "dy/dx = (dy/dt)/(dx/dt)"))
}

fn g_calc_ode_polar(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 5) * 2;
    let ans = (a * a / 4) as f64;
    num_task("calculus", Some("odes"), "ode-polar", "Area of a polar circle",
        format!("The curve $r = {a}\\cos\\theta$ (for $-\\pi/2 \\le \\theta \\le \\pi/2$) is a circle. Its area is $c\\pi$. Find $c$."),
        ans, Some(ans.to_string()), 1e-6,
        vec![
            "Polar area: $A = \\frac{1}{2}\\int_\\alpha^\\beta r(\\theta)^2\\,d\\theta$.".into(),
            format!("$A = \\frac{{1}}{{2}}\\int_{{-\\pi/2}}^{{\\pi/2}} {} \\cos^2\\theta\\,d\\theta$; over an interval of length π, the average of $\\cos^2\\theta$ is $\\frac12$.", a * a),
        ],
        format!("$A = \\frac12\\int_{{-\\pi/2}}^{{\\pi/2}} {aa} \\cos^2\\theta\\,d\\theta = \\frac{{{aa}}}{{2}}\\cdot\\frac{{\\pi}}{{2}} = \\frac{{{aa}}}{{4}}\\pi$, so $c={ans}$.", aa = a * a),
        format!("r = a cos θ traces a circle of radius a/2; area = π(a/2)²."),
        vec![
            mt((a * a) as f64, "radius a instead of a/2", format!("$r={a}\\cos\\theta$ traces a circle of diameter {a} (radius {}), so its area is $\\pi({})^2 = {} \\pi$.", a / 2, a / 2, frac_tex(a * a, 4))),
            mt((a * a / 2) as f64, "forgot second 1/2 from average of cos²", "$\\int_{-\\pi/2}^{\\pi/2}\\cos^2\\theta\\,d\\theta = \\pi/2$, not π; with the outer $1/2$ this gives $a^2/4$."),
            mt((a * a / 8) as f64, "extra factor 1/2", format!("The integral gives $\\int_{{-\\pi/2}}^{{\\pi/2}}\\cos^2\\theta\\,d\\theta=\\pi/2$; with the outer $1/2$ and $r^2={}\\cos^2\\theta$ the area is $\\pi a^2/4 = {}\\pi$.", a * a, frac_tex(a * a, 4))),
        ],
        ("Polar area", "A = ½ ∫ r² dθ; r = a cos θ ⇒ A = πa²/4"))
}

fn g_calc_ode_stability(rng: &mut Rng, _level: u8) -> Task {
    let r1 = rng.int(-3, 1);
    let r2 = r1 + rng.int(2, 4);
    let k = rng.int(1, 3);
    let lin_r1 = lin_tex(1, -r1, "y");
    let mid = (r1 + r2) as f64 / 2.0;
    let mid_text = if (r1 + r2) % 2 == 0 {
        format!("$y = {}$", (r1 + r2) / 2)
    } else {
        format!("$y = {}$", mid)
    };
    let prompt = format!(
        "For the autonomous differential equation $\\frac{{dy}}{{dt}} = {} ({})({r2} - y)$, which equilibrium solution is stable?",
        if k == 1 { String::new() } else { k.to_string() },
        lin_r1
    );
    let correct_text = format!("$y = {r2}$");
    let correct_reason = format!("For y slightly below {r2} (and above {r1}), ({lin_r1})>0 and ({r2}−y)>0, so y′>0 and solutions move up toward {r2}; for y slightly above {r2}, y′<0 and they move down toward {r2}. Hence y={r2} is stable.");
    let wrongs = vec![
        (format!("$y = {r1}$"), format!("Near y={r1}, if y is below {r1}, ({lin_r1})<0 while ({r2}−y)>0, so y′<0 and solutions move away from {r1}. It is unstable.")),
        (mid_text, "The midpoint is not an equilibrium: the right-hand side is positive there, so y′ > 0 ≠ 0.".into()),
        ("There is no stable equilibrium".into(), format!("One of the two equilibria is stable: sign analysis shows solutions are attracted to y={r2}.")),
    ];
    choice_task("calculus", Some("odes"), "ode-stability", "Stable equilibrium",
        prompt, correct_text, correct_reason, wrongs, rng,
        vec![
            "Equilibria are the zeros of the right-hand side.".into(),
            format!("Check the sign of y′ just below and just above each equilibrium. Near y={r2}, y′ points toward {r2}."),
        ],
        format!("The equilibria are $y={r1}$ and $y={r2}$. For $y$ just below {r2} (but above {r1}), the product $({lin_r1})({r2}-y)$ is positive, so $y$ increases toward {r2}; just above {r2}, it is negative, so $y$ decreases toward {r2}. Thus $y={r2}$ is stable."),
        format!("For dy/dt = (y−r₁)(r₂−y) with r₁<r₂, r₂ is the stable equilibrium."),
        ("Stability", "Equilibrium y*: stable if f′(y*) < 0"))
}

// ── Auxiliary calculus families (from auxgen pack) ──────────────────────────
fn g_aux_limit_factor(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 7);
    let c = rng.int(1, 4);
    let ans = 2 * c * a;
    let ca = c * a * a;
    let coef = if c == 1 { String::new() } else { c.to_string() };
    num_task("calculus", Some("limits"), "aux-limit-factor", "Factoring 0/0 limits",
        format!("Evaluate $\\lim_{{x\\to {a}}}\\frac{{{coef}x^2 - {ca}}}{{x - {a}}}$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Direct substitution gives $0/0$ — an indeterminate form.".into(),
            format!("Factor the numerator: ${coef}x^2-{ca} = {coef}(x-{a})(x+{a})$."),
            format!("Cancel $x-{a}$ (valid for $x\\ne{a}$) and evaluate the remaining linear factor at $x={a}$."),
        ],
        format!("Factor the numerator: ${coef}x^2-{ca}={coef}(x-{a})(x+{a})$. For $x\\ne{a}$, the fraction equals ${coef}(x+{a})$. Letting $x\\to{a}$ gives ${coef}(2\\cdot{a})={ans}$."),
        "A removable 0/0 usually hides a common factor; cancel it before substituting.".into(),
        vec![
            mt((c * a) as f64, "Forgot the factor 2", format!("Expanding $(x-{a})(x+{a})$ gives $x+{a}$ after cancelling, which at $x={a}$ is ${ta}$, then multiply by {c}.", ta = 2 * a)),
            mt((2 * a) as f64, "Dropped coefficient c", format!("The original numerator had a factor {c}; it survives the cancellation.")),
            mt(0.0, "Stopped at 0/0", "0/0 is indeterminate, not the limit. Factor and cancel first."),
        ],
        ("Factoring out 0/0", "$\\frac{x^2-a^2}{x-a}=x+a$"))
}

fn g_aux_limit_conjugate(rng: &mut Rng, _level: u8) -> Task {
    let n = rng.int(2, 8);
    let a = n * n;
    let (num, den) = frac_reduce(1, 2 * n);
    let ans = frac_num(1, 2 * n);
    num_task("calculus", Some("limits"), "aux-limit-conjugate", "Conjugate limits",
        format!("Evaluate $\\lim_{{x\\to0}}\\frac{{\\sqrt{{x+{a}}}-{n}}}{{x}}$."),
        ans, Some(frac_display(num, den)), 1e-6,
        vec![
            "Substituting $x=0$ gives $0/0$.".into(),
            format!("Multiply numerator and denominator by the conjugate $\\sqrt{{x+{a}}}+{n}$."),
            format!("The numerator becomes $(x+{a})-{a}=x$; cancel $x$ and substitute $x=0$."),
        ],
        format!("Multiply by $\\frac{{\\sqrt{{x+{a}}}+{n}}}{{\\sqrt{{x+{a}}}+{n}}}$. The numerator becomes $(x+{a})-{n}^2=x$, so the expression is $\\frac{{1}}{{\\sqrt{{x+{a}}}+{n}}}$ for $x\\ne0$. Letting $x\\to0$ gives $\\frac{{1}}{{{n}+{n}}}=\\frac{{1}}{{{tn}}}$.", tn = 2 * n),
        "Conjugates turn a difference of square roots into a factorable expression.".into(),
        vec![
            mt(1.0 / n as f64, "Lost the factor 2", format!("The denominator after multiplying by the conjugate is $\\sqrt{{{a}}}+{n}=2\\cdot{n}$, not {n}.", a = a)),
            mt(0.0, "Stopped at 0/0", "Multiply by the conjugate to resolve the indeterminate form."),
            mt(1.0 / a as f64, "Used a instead of √a", format!("Here $a={a}={n}^2$, so $\\sqrt a={n}$, not {a}.")),
        ],
        ("Rationalising", "(√(x+a)−√a)/x → 1/(2√a)"))
}

fn g_aux_limit_sinc(rng: &mut Rng, _level: u8) -> Task {
    let mut k = rng.int(1, 6);
    let m = rng.int(1, 5);
    while k == m {
        k = rng.int(1, 7);
    }
    let (num, den) = frac_reduce(k, m);
    let ans = frac_num(k, m);
    let kx = if k == 1 {
        "x".to_string()
    } else {
        format!("{k}x")
    };
    let mx = if m == 1 {
        "x".to_string()
    } else {
        format!("{m}x")
    };
    num_task("calculus", Some("limits"), "aux-limit-sinc", "Special trig limit",
        format!("Evaluate $\\lim_{{x\\to0}}\\frac{{\\sin({kx})}}{{{mx}}}$."),
        ans, Some(frac_display(num, den)), 1e-6,
        vec![
            "Use the special limit $\\lim_{u\\to0}\\frac{\\sin u}{u}=1$ (radians).".into(),
            format!("Rewrite with $u={kx}$: $\\frac{{\\sin({kx})}}{{{mx}}}=\\frac{{{k}}}{{{m}}}\\cdot\\frac{{\\sin({kx})}}{{{kx}}}$."),
            "Let $x\\to0$ (so $u\\to0$) and simplify the constant factor.".into(),
        ],
        format!("Write $\\frac{{\\sin({kx})}}{{{mx}}}=\\frac{{{k}}}{{{m}}}\\cdot\\frac{{\\sin({kx})}}{{{kx}}}$. As $x\\to0$, the fraction $\\frac{{\\sin({kx})}}{{{kx}}}\\to1$, so the limit is $\\frac{{{k}}}{{{m}}}={}$.", frac_str(k, m)),
        "The factor k comes from the chain rule; sin(0)=0 alone would miss the leading linear term.".into(),
        vec![
            mt((k * m) as f64, "Multiplied instead of divided", format!("The coefficient is $\\frac{{{k}}}{{{m}}}$, not ${k}\\cdot{m}$.")),
            mt(frac_num(m, k), "Inverted the ratio", format!("The numerator has {kx} and the denominator {mx}; the ratio is {k}/{m}.")),
            mt(0.0, "Assumed sin(→0) makes the limit 0", "Both numerator and denominator vanish; the ratio has a finite nonzero limit."),
        ],
        ("Standard sine limit", "lim u→0 sin u/u = 1"))
}

fn g_aux_limit_exp_inf(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 5);
    let b = rng.int(1, 4);
    let ans = a * b;
    let bx = if b == 1 {
        "x".to_string()
    } else {
        format!("{b}x")
    };
    let ab = a * b;
    num_task("calculus", Some("limits"), "aux-limit-exp-inf", "Exponential limits · e",
        format!("If $L=\\lim_{{x\\to\\infty}}\\left(1+\\frac{{{a}}}{{x}}\\right)^{{{bx}}}$, what is $\\ln L$?"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("Write the exponent {bx} as $\\frac{{{ab}}}{{{a}}}x$ and use $(1+u)^{{1/u}}\\to e$ with $u={a}/x$."),
            format!("$\\left(1+\\frac{{{a}}}{{x}}\\right)^{{{bx}}}=\\left[\\left(1+\\frac{{{a}}}{{x}}\\right)^{{x/{a}}}\\right]^{{{a}\\cdot{b}}}$."),
            "The bracket tends to e, so L = e^(ab) and ln L = ab.".into(),
        ],
        format!("Let $u={a}/x\\to0$. Then $\\left(1+\\frac{{{a}}}{{x}}\\right)^{{{bx}}}=\\left[(1+u)^{{1/u}}\\right]^{{{ab}}}\\to e^{{{ab}}}$. Hence $\\ln L={ans}$."),
        "The exponent multiplier b and the base numerator a multiply in the limit: L = e^(ab).".into(),
        vec![
            mt((a + b) as f64, "Added instead of multiplying", "The exponent becomes ab, not a+b: the base parameter a sits in the exponent after rewriting with u=a/x."),
            mt(a as f64, "Forgot factor b", format!("The outer exponent contributes a factor {b} as well as the base coefficient {a}.")),
            mt(0.0, "Took ln L = 0 (assumed L=1)", "The base is 1+a/x > 1 raised to a growing power, so the limit is e^(ab), not 1."),
        ],
        ("Exponential limit", "(1 + a/x)^(bx) → e^(ab)"))
}

fn g_aux_deriv_poly(rng: &mut Rng, _level: u8) -> Task {
    let c3 = rng.int(1, 4);
    let c2 = rng.int(-4, 4);
    let c1 = rng.int(-5, 5);
    let c0 = rng.int(-5, 5);
    let x = rng.int(-3, 3);
    let f = |t: i64| c3 * t.pow(3) + c2 * t * t + c1 * t + c0;
    let df = |t: i64| 3 * c3 * t * t + 2 * c2 * t + c1;
    let ans = df(x);
    num_task("calculus", Some("derivatives"), "aux-deriv-poly", "Polynomial derivatives at a point",
        format!("If $f(x)={}$, find $f'({x})$.", poly_tex(&[c3, c2, c1, c0], "x")),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Differentiate term by term with the power rule.".into(),
            format!("The derivative is $f'(x)={}$.", poly_tex(&[3 * c3, 2 * c2, c1], "x")),
            format!("Substitute $x={x}$ and simplify."),
        ],
        format!("By the power rule, $f'(x)={}$. Evaluating at $x={x}$ gives $f'({x})={ans}$.", poly_tex(&[3 * c3, 2 * c2, c1], "x")),
        "The constant term disappears under differentiation; every power drops by one and gains its old exponent as a factor.".into(),
        vec![
            mt(f(x) as f64, "Answered f(x) instead of f′(x)", format!("You evaluated the original function at {x}: f({x})={}. The question asks for the derivative.", f(x))),
            mt((3 * c3 * x * x + c2 * x + c1) as f64, "Forgot the factor 2 on x² term", "The derivative of $c_2x^2$ is $2c_2x$, not $c_2x$."),
            mt((3 * c3 * x * x + 2 * c2 * x + c1 + c0) as f64, "Added the constant back", "The derivative of a constant is 0."),
            mt((3 * c3 * x * x + 2 * c2 * x) as f64, "Forgot the linear term derivative c₁", format!("The derivative of {c1}x is {c1}.")),
        ],
        ("Power rule", "(axⁿ)′ = a·n·xⁿ⁻¹"))
}

fn g_aux_deriv_product(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 4);
    let b = rng.int(-5, 5);
    let c = rng.int(1, 3);
    let d = rng.int(-4, 4);
    let e = rng.int(-4, 4);
    let x = rng.int(-2, 2);
    let u = |t: i64| a * t + b;
    let v = |t: i64| c * t * t + d * t + e;
    let dv = |t: i64| 2 * c * t + d;
    let ans = a * v(x) + u(x) * dv(x);
    let lin = lin_tex(a, b, "x");
    let quad = poly_tex(&[c, d, e], "x");
    num_task("calculus", Some("derivatives"), "aux-deriv-product", "Product rule",
        format!("If $f(x)=({lin})({quad})$, find $f'({x})$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Use the product rule: $(uv)'=u'v+uv'$.".into(),
            format!("Here $u={lin}$ so $u'={a}$, and $v={quad}$ so $v'={}$." , poly_tex(&[2 * c, d], "x")),
            format!("Evaluate $u'v+uv'$ at $x={x}$."),
        ],
        format!("With $u(x)={lin}$ and $v(x)={quad}$, $u'={a}$ and $v'(x)={}$. Then $f'(x)=u'v+uv'$, so at $x={x}$: $f'({x})={a}\\cdot({}) + ({})\\cdot({})={ans}$.", poly_tex(&[2 * c, d], "x"), v(x), u(x), dv(x)),
        "The product rule has two terms; omitting either one loses part of the change.".into(),
        vec![
            mt((a * dv(x)) as f64, "Used f′g′", format!("You multiplied the derivatives {a} and {}. The product rule is $u'v+uv'$, not $u'v'$.", dv(x))),
            mt((a * v(x)) as f64, "Dropped the second product-rule term", format!("You kept only $u'v={}$; add $uv'={}$.", a * v(x), u(x) * dv(x))),
            mt((u(x) * dv(x)) as f64, "Dropped the first product-rule term", format!("You kept only $uv'={}$; add $u'v={}$.", u(x) * dv(x), a * v(x))),
        ],
        ("Product rule", "(uv)′ = u′v + uv′"))
}

fn g_aux_deriv_quotient(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 5);
    let b = rng.int(-4, 4);
    let c = rng.int(1, 4);
    let d = rng.int(-4, 4);
    let mut x = rng.int(-2, 2);
    while c * x + d == 0 {
        x = rng.int(-2, 2);
    }
    let num = a * d - b * c;
    let den = (c * x + d) * (c * x + d);
    let (n, dd) = frac_reduce(num, den);
    let ans = frac_num(n, dd);
    let lin1 = lin_tex(a, b, "x");
    let lin2 = lin_tex(c, d, "x");
    num_task("calculus", Some("derivatives"), "aux-deriv-quotient", "Quotient rule",
        format!("If $f(x)=\\frac{{{lin1}}}{{{lin2}}}$, find $f'({x})$."),
        ans, Some(frac_display(n, dd)), 1e-6,
        vec![
            "Use the quotient rule: $\\left(\\frac uv\\right)'=\\frac{u'v-uv'}{v^2}$.".into(),
            format!("Here $u'={a}$, $v'={c}$, so the numerator is ${a}({lin2})-{c}({lin1})={num}$."),
            format!("Evaluate the denominator $({lin2})^2$ at $x={x}$ and divide."),
        ],
        format!("With $u={lin1}$ and $v={lin2}$, $u'={a}$, $v'={c}$, the numerator is $u'v-uv'={a}({lin2})-{c}({lin1})={num}$ (constant!). Therefore $f'(x)=\\frac{{{num}}}{{({lin2})^2}}$ and $f'({x})=\\frac{{{num}}}{{{den}}}={}$.", frac_str(num, den)),
        "For a Möbius function (linear over linear), the derivative numerator is the constant ad−bc.".into(),
        vec![
            mt((-num as f64) / den as f64, "Reversed numerator order", format!("The quotient rule numerator is $u'v-uv'={num}$, not its negative.")),
            mt(num as f64 / (c * x + d) as f64, "Forgot to square the denominator", "The quotient rule denominator is $(cx+d)^2$."),
            mt(a as f64 / c as f64, "Derivative of ratio of slopes", format!("The derivative of a quotient is not $a/c$; apply the quotient rule.")),
        ],
        ("Quotient rule", "(u/v)′ = (u′v − uv′)/v²"))
}

fn g_aux_deriv_chain(rng: &mut Rng, _level: u8) -> Task {
    let n = rng.int(2, 4);
    let a = rng.int(1, 3);
    let b = rng.int(-3, 3);
    let c = rng.int(0, 4);
    let mut x = rng.int(-2, 2);
    let mut inner = a * x * x + b * x + c;
    let mut guard = 0;
    while inner == 0 && guard < 30 {
        x = rng.int(-2, 2);
        inner = a * x * x + b * x + c;
        guard += 1;
    }
    if inner == 0 {
        inner = 1;
    }
    let dinner = 2 * a * x + b;
    let ans = n * inner.pow((n - 1) as u32) * dinner;
    let poly = poly_tex(&[a, b, c], "x");
    let dpoly = poly_tex(&[2 * a, b], "x");
    num_task("calculus", Some("derivatives"), "aux-deriv-chain", "Chain rule (power of a quadratic)",
        format!("If $f(x)=({poly})^{{{n}}}$, find $f'({x})$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("Let $u={poly}$, so $f=u^{{{n}}}$. Use $f'={n}u^{{{}}}\\cdot u'$.", n - 1),
            format!("Here $u'={dpoly}$, which at $x={x}$ is {dinner}."),
            format!("The inner value is $u={inner}$; compute ${n}\\cdot{}^{{{}}}\\cdot{}$.", if inner < 0 { format!("({inner})") } else { inner.to_string() }, n - 1, if dinner < 0 { format!("({dinner})") } else { dinner.to_string() }),
        ],
        format!("Let $u={poly}$. Then $f=u^{{{n}}}$, so $f'={n}u^{{{}}}u'$. At $x={x}$, $u={inner}$ and $u'={dinner}$. Hence $f'({x})={n}\\cdot{}^{{{}}}\\cdot{}= {ans}$.", n - 1, if inner < 0 { format!("({inner})") } else { inner.to_string() }, n - 1, if dinner < 0 { format!("({dinner})") } else { dinner.to_string() }),
        "The outer power decrement and the inner derivative must both appear.".into(),
        vec![
            mt((n * inner.pow((n - 1) as u32)) as f64, "Forgot the inner derivative", format!("You computed the outer derivative ${n}u^{{{}}}$, but the chain rule also multiplies by $u'={dinner}$.", n - 1)),
            mt(dinner as f64, "Only differentiated the inside", format!("You kept u'={dinner} but forgot the outer power rule ${n}u^{{{}}}$.", n - 1)),
            mt((n * inner.pow(n as u32) * dinner) as f64, "Forgot to decrease the exponent", format!("The power rule changes $u^{{{n}}}$ to ${n}u^{{{}}}$, not ${n}u^{{{n}}}$.", n - 1)),
        ],
        ("Chain rule", "(uⁿ)′ = n uⁿ⁻¹ · u′"))
}

fn g_aux_deriv_implicit(rng: &mut Rng, _level: u8) -> Task {
    let mut x = 0i64;
    let mut y = 0i64;
    while x == 0 || y == 0 {
        x = rng.int(-5, 5);
        y = rng.int(-5, 5);
    }
    let r2 = x * x + y * y;
    let (n, d) = frac_reduce(-x, y);
    let ans = frac_num(n, d);
    num_task("calculus", Some("derivatives"), "aux-deriv-implicit", "Implicit differentiation (circle)",
        format!("For the curve $x^2+y^2={r2}$, find $\\frac{{dy}}{{dx}}$ at the point $({x}, {y})$."),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "Differentiate both sides with respect to x, treating y as a function of x.".into(),
            "You get $2x+2y\\,y'=0$.".into(),
            format!("Solve for $y'=-x/y$ and substitute $(x,y)=({x},{y})$."),
        ],
        format!("Differentiating $x^2+y^2={r2}$ in x gives $2x+2y\\frac{{dy}}{{dx}}=0$, so $\\frac{{dy}}{{dx}}=-\\frac{{x}}{{y}}$. At $({x},{y})$ this is $-\\frac{{{x}}}{{{y}}}={}$.", frac_str(-x, y)),
        "The tangent to a circle is perpendicular to its radius: slope = −x/y.".into(),
        vec![
            mt(frac_num(x, y), "Sign error", "Differentiating gives 2x + 2y y′ = 0, so y′ = −x/y. The negative sign comes from moving 2x to the other side."),
            mt(frac_num(-y, x), "Inverted the ratio", "You used −y/x; solve 2x+2y y'=0 for y' to see it is −x/y."),
            mt((-x * y) as f64, "Multiplied instead of divided", "The derivative is −x/y, a ratio, not a product."),
        ],
        ("Circle slope", "x²+y²=R² ⇒ dy/dx = −x/y"))
}

fn g_aux_deriv_log(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 3);
    let b = rng.int(1, 5);
    let x = rng.int(1, 3);
    let u = a * x * x + b;
    let (n, d) = frac_reduce(2 * a * x, u);
    let ans = frac_num(n, d);
    let ax2 = if a == 1 {
        "x^2".to_string()
    } else {
        format!("{a}x^2")
    };
    num_task("calculus", Some("derivatives"), "aux-deriv-log", "Logarithm + chain rule",
        format!("If $f(x)=\\ln({ax2}+{b})$, find $f'({x})$."),
        ans, Some(frac_display(n, d)), 1e-6,
        vec![
            "For $\\ln(u(x))$, the derivative is $u'(x)/u(x)$.".into(),
            format!("Here $u={ax2}+{b}$ and $u'={ta}x$.", ta = 2 * a),
            format!("Evaluate $\\frac{{{ta}x}}{{{ax2}+{b}}}$ at $x={x}$.", ta = 2 * a),
        ],
        format!("With $u={ax2}+{b}$, $u'={ta}x$. Thus $f'(x)=\\frac{{u'}}{{u}}=\\frac{{{ta}x}}{{{ax2}+{b}}}$. At $x={x}$: $f'({x})=\\frac{{{ta}}}{{{u}}}={}$.", frac_str(2 * a * x, u), ta = 2 * a),
        "ln(u) adds a chain-layer: the derivative of the inside divides the result.".into(),
        vec![
            mt(1.0 / u as f64, "Forgot the chain numerator u′", format!("You wrote only 1/u; for $\\ln(ax^2+b)$ multiply by $u'={ta}x$.", ta = 2 * a)),
            mt(1.0 / x as f64, "Treated it as ln x", format!("The argument is {a}x^2+{b}, not x.")),
            mt((2 * a) as f64 / u as f64, "Forgot the factor x", format!("The derivative of {a}x²+{b} is {ta}x, not {ta}.", ta = 2 * a)),
        ],
        ("Log derivative", "(ln u)′ = u′/u"))
}

fn g_aux_deriv_ftc(rng: &mut Rng, _level: u8) -> Task {
    let c = rng.int(1, 4);
    let p = pick_i(rng, &[2, 3]);
    let x = pick_i(rng, &[1, 2]);
    let x2p = x.pow((2 * p) as u32);
    let gp = p * x.pow((p - 1) as u32);
    let inner_val = x2p + c;
    let ans = inner_val * gp;
    let xp_tex = format!("x^{{{p}}}");
    let xpp = x.pow(p as u32);
    num_task("calculus", Some("integrals"), "aux-deriv-ftc", "FTC with a variable upper limit",
        format!("If $A(x)=\\int_0^{{{xp_tex}}}(t^2+{c})\\,dt$, find $A'({x})$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("FTC Part 1 with upper limit $g(x)$: $\\frac{{d}}{{dx}}\\int_0^{{g(x)}}f(t)\\,dt=f(g(x))g'(x)$."),
            format!("Here $f(t)=t^2+{c}$ and $g(x)={xp_tex}$, so $g'(x)={p}x^{{{}}}$.", p - 1),
            format!("Evaluate $f({xp_tex})\\,g'(x)$ at $x={x}$: $f({x}^{{{p}}})={inner_val}$, $g'({x})={gp}$."),
        ],
        format!("By FTC and the chain rule, $A'(x)=({xpp}+{c})\\cdot {p}x^{{{}}}$. At $x={x}$: $(({x})^{{{xppow}}}+{c})\\cdot {gp}={inner_val}\\cdot {gp}={ans}$.", p - 1, xppow = 2 * p),
        "The upper limit is a function of x; the chain factor is what makes FTC work with variable limits.".into(),
        vec![
            mt(inner_val as f64, "Forgot the chain factor g′(x)", format!("You evaluated the integrand at the upper limit but forgot to multiply by $g'({x})={gp}$.")),
            mt(gp as f64, "Forgot the integrand factor", format!("You kept only $g'({x})$; multiply by $f(g(x))=t^2+{c}$ at $t={x}^{{{p}}}$.")),
            mt((x * x + c) as f64, "Used f(x) instead of f(g(x))", format!("The integrand is evaluated at the upper limit ${xp_tex}$, not at x. At x={x}, the upper limit is {xpp}.")),
        ],
        ("FTC + chain rule", "d/dx ∫ f(t)dt = f(g(x))g′(x)"))
}

fn g_aux_deriv_choice_rules(rng: &mut Rng, _level: u8) -> Task {
    let mut templates: Vec<(
        &str,
        String,
        String,
        Vec<(&str, &str, &str)>,
        Vec<String>,
        String,
        &str,
    )> = Vec::new();
    {
        let a = rng.int(1, 5);
        let prompt = format!("Which expression is the derivative of $f(x)=(x^2+{a})\\sin x$?");
        let correct = format!("2x\\sin x + (x^2+{a})\\cos x");
        let wrongs = vec![
            ("2x\\cos x".to_string(), "Used f′·g′".to_string(), "You multiplied the derivatives (2x)(cos x). The product rule is u'v+uv', with two terms.".to_string()),
            (format!("2x\\sin x + (x^2+{a})\\sin x"), "Derivative of sin is cos, not sin".into(), "The derivative of $\\sin x$ is $\\cos x$, not $\\sin x$.".into()),
            (format!("(x^2+{a})\\cos x"), "Dropped the u′v term".into(), "You kept only $uv'$; the first term $u'v=2x\\sin x$ is missing.".into()),
        ];
        let _ = (prompt.clone(), correct.clone());
        templates.push(("Product rule", prompt, correct, vec![], vec![
            "Use the product rule: $(uv)'=u'v+uv'$.".into(),
            format!("With $u=x^2+{a}$ and $v=\\sin x$, find $u'=2x$ and $v'=\\cos x$."),
        ], format!("With $u=x^2+{a}$ and $v=\\sin x$, $u'=2x$ and $v'=\\cos x$. The product rule gives $2x\\sin x+(x^2+{a})\\cos x$."), "Product rule: differentiate one factor at a time, keeping the other."));
        // store wrongs separately via conversion below
        let _ = wrongs;
    }
    // Build all four templates cleanly, each as (skill, prompt, correct, wrongs, hints, solution, insight).
    let a1 = rng.int(1, 5);
    let a2 = rng.int(2, 6);
    let a4 = rng.int(2, 5);
    let b4 = rng.int(1, 5);
    let all: Vec<(&str, String, String, Vec<(String, String)>, Vec<String>, String, &str)> = vec![
        (
            "Product rule",
            format!("Which expression is the derivative of $f(x)=(x^2+{a1})\\sin x$?"),
            format!("$2x\\sin x + (x^2+{a1})\\cos x$"),
            vec![
                ("$2x\\cos x$".into(), "You multiplied the derivatives (2x)(cos x). The product rule is u'v+uv', with two terms.".into()),
                (format!("$2x\\sin x + (x^2+{a1})\\sin x$"), "The derivative of $\\sin x$ is $\\cos x$, not $\\sin x$.".into()),
                (format!("$(x^2+{a1})\\cos x$"), "You kept only $uv'$; the first term $u'v=2x\\sin x$ is missing.".into()),
            ],
            vec![
                "Use the product rule: $(uv)'=u'v+uv'$.".into(),
                format!("With $u=x^2+{a1}$ and $v=\\sin x$, find $u'=2x$ and $v'=\\cos x$."),
            ],
            format!("With $u=x^2+{a1}$ and $v=\\sin x$, $u'=2x$ and $v'=\\cos x$. The product rule gives $2x\\sin x+(x^2+{a1})\\cos x$."),
            "Product rule: differentiate one factor at a time, keeping the other.",
        ),
        (
            "Quotient rule",
            format!("Which expression is the derivative of $f(x)=\\frac{{x}}{{x+{a2}}}$?"),
            format!("$\\frac{{{a2}}}{{(x+{a2})^2}}$"),
            vec![
                (format!("$\\frac{{1}}{{(x+{a2})^2}}$"), format!("The quotient-rule numerator is $1\\cdot(x+{a2})-x\\cdot1={a2}$, not 1.")),
                (format!("$\\frac{{{a2}}}{{x+{a2}}}$"), format!("The quotient rule denominator is $(x+{a2})^2$, not $x+{a2}$.")),
                (format!("$-\\frac{{{a2}}}{{(x+{a2})^2}}$"), "You used $uv'-u'v$; the rule is $u'v-uv'$, which is positive here.".into()),
            ],
            vec![
                "Use the quotient rule: $(u/v)'=(u'v-uv')/v^2$.".into(),
                "u = x, v = x+a so u′=1, v′=1.".into(),
            ],
            format!("With $u=x$, $v=x+{a2}$: $u'v-uv'=(x+{a2})-x={a2}$, and the denominator is $(x+{a2})^2$. Thus $f'(x)=\\frac{{{a2}}}{{(x+{a2})^2}}$."),
            "Quotient rule numerator order matters for the sign.",
        ),
        (
            "Chain rule · trig",
            "Which expression is the derivative of $f(x)=\\cos(x^2)$?".into(),
            "$-2x\\sin(x^2)$".into(),
            vec![
                ("$-\\sin(x^2)$".into(), "You differentiated the outer function cos but missed the chain factor $2x$ from the inside $x^2$.".into()),
                ("$2x\\sin(x^2)$".into(), "The derivative of cos u is −sin u, times u′ = 2x. The result is negative.".into()),
                ("$-2x\\cos(x^2)$".into(), "The derivative of cos is −sin, not −cos.".into()),
            ],
            vec![
                "Outer function is cos, inner is x².".into(),
                "Chain rule: −sin(x²)·2x.".into(),
            ],
            "Let $u=x^2$; then $u'=2x$. The chain rule gives $\\frac{d}{dx}\\cos u=-\\sin u\\cdot u'=-2x\\sin(x^2)$.".into(),
            "The chain rule multiplies the outer derivative by the inner derivative.",
        ),
        (
            "Log derivative · chain rule",
            format!("Which expression is the derivative of $f(x)=\\ln({a4}x+{b4})$?"),
            format!("$\\frac{{{a4}}}{{{a4}x+{b4}}}$"),
            vec![
                (format!("$\\frac{{1}}{{{a4}x+{b4}}}$"), format!("You wrote 1/u but u'={a4}; the derivative is u'/u.")),
                (format!("$\\frac{{{a4}}}{{({a4}x+{b4})^2}}$"), "The derivative of ln(u) is u'/u, not u'/u².".into()),
                (format!("$-\\frac{{{a4}}}{{{a4}x+{b4}}}$"), "For positive argument, ln(ax+b) is increasing, so its derivative is positive.".into()),
            ],
            vec![
                "ln(u) has derivative u′/u.".into(),
                format!("Here u = {a4}x+{b4}, so u′ = {a4}."),
            ],
            format!("With $u={a4}x+{b4}$, $u'={a4}$. Therefore $f'(x)=\\frac{{u'}}{{u}}=\\frac{{{a4}}}{{{a4}x+{b4}}}$."),
            "The chain rule supplies the numerator u′ in the logarithm derivative.",
        ),
    ];
    // avoid unused variable warning from the preliminary template block
    let _ = templates;
    let idx = (rng.next_u64() as usize) % all.len();
    let (skill, prompt, correct_text, wrongs, hints, solution, insight) = &all[idx];
    choice_task(
        "calculus",
        Some("derivatives"),
        "aux-deriv-choice-rules",
        skill,
        prompt.clone(),
        correct_text.clone(),
        (*insight).to_string(),
        wrongs.clone(),
        rng,
        hints.clone(),
        solution.clone(),
        (*insight).to_string(),
        (
            "Derivative rules",
            "(uv)′=u′v+uv′ · (u/v)′=(u′v−uv′)/v² · (f(g))′=f′(g)g′",
        ),
    )
}

fn g_aux_tangent_line(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 3);
    let b = rng.int(-3, 3);
    let c = rng.int(-4, 4);
    let x0 = rng.int(-2, 2);
    let delta = pick_i(rng, &[1, -1]);
    let x1 = x0 + delta;
    let f = |t: i64| a * t * t + b * t + c;
    let df = |t: i64| 2 * a * t + b;
    let ans = f(x0) + df(x0) * (x1 - x0);
    let f_tex = poly_tex(&[a, b, c], "x");
    let df_tex = poly_tex(&[2 * a, b], "x");
    num_task("calculus", Some("derivatives"), "aux-tangent-line", "Tangent line value & linearisation",
        format!("For $f(x)={f_tex}$, the tangent line at $x={x0}$ is drawn. What is its y-value at $x={x1}$?"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("The tangent line is $y=f({x0})+f'({x0})(x-({x0}))$."),
            format!("Compute $f({x0})={}$ and $f'({x0})={}$.", f(x0), df(x0)),
            format!("Substitute $x={x1}$: $y={}+({})({}-({}))$.", f(x0), df(x0), x1, x0),
        ],
        format!("The tangent line at $x={x0}$ is $y=f({x0})+f'({x0})(x-({x0}))$. Here $f({x0})={}$ and $f'(x)={df_tex}$, so $f'({x0})={}$. At $x={x1}$: $y={}+({})\\cdot({}-({}))={ans}$.", f(x0), df(x0), f(x0), df(x0), x1, x0),
        "The tangent line is the linear approximation to f near x0; away from x0 it drifts from the curve.".into(),
        vec![
            mt(f(x1) as f64, "Answered f(x1)", format!("You evaluated the curve at x={x1} ({}); the tangent line only touches at x={x0}.", f(x1))),
            mt(df(x0) as f64, "Gave the slope", format!("{} is the slope f'({x0}), not the y-value of the line.", df(x0))),
            mt(f(x0) as f64, "Gave the value at the tangency point", format!("That is the y-value at x={x0}; evaluate the line at x={x1}.")),
            mt((df(x0) * (x1 - x0)) as f64, "Forgot f(x0)", "The line is $f(x_0)+m(x-x_0)$, not just $m(x-x_0)$."),
        ],
        ("Tangent line", "y = f(x₀) + f′(x₀)(x − x₀)"))
}

fn g_aux_motion_velocity(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 3);
    let b = rng.int(-4, 4);
    let c = rng.int(-4, 4);
    let t = rng.int(1, 4);
    let kind = *pick(rng, &["velocity", "acceleration"]);
    let s = |x: i64| a * x.pow(3) + b * x * x + c * x;
    let v = |x: i64| 3 * a * x * x + 2 * b * x + c;
    let acc = |x: i64| 6 * a * x + 2 * b;
    let ans = if kind == "velocity" { v(t) } else { acc(t) };
    let other = if kind == "velocity" { acc(t) } else { v(t) };
    let s_tex = poly_tex(&[a, b, c, 0], "t");
    let v_tex = poly_tex(&[3 * a, 2 * b, c], "t");
    let a_tex = poly_tex(&[6 * a, 2 * b], "t");
    let title = "Motion: velocity & acceleration";
    let prompt = format!("A particle's position (in metres) is $s(t)={s_tex}$, with $t$ in seconds. Find its {kind} at $t={t}$ seconds.");
    let mut raw = vec![
        mt(
            s(t) as f64,
            "Gave position",
            format!("{} is s({t}), not the {kind}.", s(t)),
        ),
        mt(
            other as f64,
            format!(
                "Gave {} instead",
                if kind == "velocity" {
                    "acceleration"
                } else {
                    "velocity"
                }
            ),
            format!("You computed the other derivative ({other})."),
        ),
        mt(
            (-ans) as f64,
            "Sign error",
            format!(
                "Check the signs of the coefficients when differentiating and substituting t={t}."
            ),
        ),
    ];
    raw.push(mt(
        (ans + 2) as f64,
        "arithmetic slip",
        "Re-add the derivative terms carefully.",
    ));
    num_task("calculus", Some("applications"), "aux-motion-velocity", title, prompt,
        ans as f64, Some(format!("{ans}")), 1e-6,
        vec![
            if kind == "velocity" { "$v(t)=s'(t)$.".into() } else { "$a(t)=v'(t)=s''(t)$.".into() },
            if kind == "velocity" {
                format!("Differentiate term by term: $v(t)={v_tex}$.")
            } else {
                format!("First $v(t)={v_tex}$, then differentiate again: $a(t)={a_tex}$.")
            },
            format!("Evaluate at $t={t}$."),
        ],
        format!("With $s(t)={s_tex}$, the velocity is $v(t)=s'(t)={v_tex}$ and the acceleration is $a(t)=v'(t)={a_tex}$. At $t={t}$, the {kind} is {ans} m/s{}.", if kind == "acceleration" { "²" } else { "" }),
        "Velocity is the first derivative of position; acceleration is the second derivative.".into(),
        raw,
        ("Motion", "v(t)=s′(t), a(t)=s″(t)"))
}

fn g_aux_optimize_rect(rng: &mut Rng, _level: u8) -> Task {
    let p = pick_i(rng, &[12, 16, 20, 24, 28, 32, 36, 40]);
    let side = p / 4;
    let ans = side * side;
    num_task("calculus", Some("applications"), "aux-optimize-rect", "Optimization: maximum rectangle area",
        format!("A rectangle has perimeter ${p}$ metres. What is the maximum possible area, in square metres?"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("Let sides be x and y with 2x+2y={p}, so y={}−x.", p / 2),
            format!("Area $A(x)=x({}-x)={}x-x^2$.", p / 2, p / 2),
            format!("Set $A'(x)={}-2x=0$ and verify the sides.", p / 2),
        ],
        format!("Let the sides be x and y, with $2x+2y={p}$, so $x+y={}$ and $y={}-x$. The area is $A=x({}-x)={}x-x^2$. Then $A'={}-2x=0$ gives $x={side}=y$, a square (A''=−2<0). Maximum area $={side}^2={ans}$.", p / 2, p / 2, p / 2, p / 2, p / 2),
        "Among rectangles with fixed perimeter, the square maximizes area.".into(),
        vec![
            mt(side as f64, "Gave the side length", format!("The optimum side is {side} m; the question asks for the area ${side}^2$.")),
            mt((p * p / 4) as f64, "Used half-perimeter as side", format!("P/2={} is the sum of two sides, not one side. Max side is P/4={side}.", p / 2)),
            mt((p * p) as f64, "Squared the perimeter", format!("Area is measured in m², but the side is only P/4={side} at the optimum, not P.")),
        ],
        ("Fixed perimeter", "perimeter P ⇒ max rectangle area (P/4)²"))
}

fn g_aux_related_circle(rng: &mut Rng, _level: u8) -> Task {
    let r = rng.int(2, 7);
    let rate = rng.int(1, 4);
    let ans = 2 * r * rate;
    num_task("calculus", Some("applications"), "aux-related-circle", "Related rates: growing circle",
        format!("A circle's radius grows at ${rate}$ cm/s. When the radius is ${r}$ cm, its area is increasing at $k\\pi$ cm²/s. Find $k$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Write the area as a function of time: $A=\\pi r^2$.".into(),
            "Differentiate with respect to time: $dA/dt=2\\pi r\\,dr/dt$.".into(),
            format!("Substitute $r={r}$ and $dr/dt={rate}$; the coefficient of π is $2\\cdot{r}\\cdot{rate}$."),
        ],
        format!("$A=\\pi r^2$, so $\\frac{{dA}}{{dt}}=2\\pi r\\frac{{dr}}{{dt}}$. At $r={r}$ and $dr/dt={rate}$, $\\frac{{dA}}{{dt}}=2\\pi\\cdot{r}\\cdot{rate}={ans}\\pi$ cm²/s, hence $k={ans}$."),
        "Even at constant dr/dt, the area grows faster as the radius grows because the circumference factor r increases.".into(),
        vec![
            mt((r * rate) as f64, "Forgot the factor 2", "Differentiating $\\pi r^2$ gives $2\\pi r\\,dr/dt$; the 2 is missing."),
            mt((2 * r) as f64, "Forgot dr/dt", "You multiplied by r but not by the rate at which r changes."),
            mt((4 * r * rate) as f64, "Used diameter-like factor 4", "Area is $\\pi r^2$, not $\\pi(2r)^2$; the coefficient is 2r, not 4r."),
        ],
        ("Related rates: circle", "dA/dt = 2πr·dr/dt"))
}

fn g_aux_integral_poly(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 4);
    let c = rng.int(1, 5);
    let b = pick_i(rng, &[3, 6]);
    let ans = a * b * b * b / 3 + c * b;
    let ax2 = if a == 1 {
        "x^2".to_string()
    } else {
        format!("{a}x^2")
    };
    let cx = if c == 1 {
        "x".to_string()
    } else {
        format!("{c}x")
    };
    num_task("calculus", Some("integrals"), "aux-integral-poly", "Definite integrals of polynomials",
        format!("Evaluate $\\int_0^{{{b}}} ({ax2} + {c})\\,dx$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Find an antiderivative term by term: $\\int x^2\\,dx=x^3/3$ and $\\int c\\,dx=cx$.".into(),
            format!("Here $F(x)=\\frac{{{a}}}{{3}}x^3+{c}x$."),
            format!("Evaluate $F({b})-F(0)$."),
        ],
        format!("An antiderivative is $F(x)=\\frac{{{a}}}{{3}}x^3+{cx}$. Therefore $\\int_0^{{{b}}}({ax2}+{c})\\,dx=F({b})-F(0)=\\frac{{{a}\\cdot{b}^3}}{{3}}+{c}\\cdot{b}={}+{}={ans}$.", a * b * b * b / 3, c * b),
        "Polynomials integrate term by term; the power rises by one and divides by the new power.".into(),
        vec![
            mt((a * b * b * b + c * b) as f64, "Forgot to divide by 3", format!("The integral of {ax2} is $\\frac{{{a}}}{{3}}x^3$, not ${a}x^3$.")),
            mt((a * b * b * b / 3) as f64, "Forgot the constant term integral", format!("You integrated the x² term but missed $\\int_0^{{{b}}}{c}\\,dx={}$.", c * b)),
            mt((2 * a * b + c) as f64, "Differentiated instead of integrating", format!("You evaluated the derivative at x={b}; the question asks for a definite integral.")),
        ],
        ("Fundamental Theorem of Calculus", "∫ₐᵇ f = F(b) − F(a)"))
}

fn g_aux_integral_usub(rng: &mut Rng, _level: u8) -> Task {
    let b = rng.int(1, 3);
    let c = rng.int(1, 4);
    let n = rng.int(1, 2);
    let upper = b * b + c;
    let numerator = upper.pow((n + 1) as u32) - c.pow((n + 1) as u32);
    let denom = n + 1;
    let (num, den) = frac_reduce(numerator, denom);
    let ans = frac_num(num, den);
    num_task("calculus", Some("techniques"), "aux-integral-usub", "u-substitution (definite)",
        format!("Evaluate $\\int_0^{{{b}}} 2x(x^2+{c})^{{{n}}}\\,dx$."),
        ans, Some(frac_display(num, den)), 1e-6,
        vec![
            format!("Let $u=x^2+{c}$; then $du=2x\\,dx$ — exactly the factor outside."),
            format!("Change the bounds: $x=0\\Rightarrow u={c}$ and $x={b}\\Rightarrow u={upper}$."),
            format!("Compute $\\int_{{{c}}}^{{{upper}}} u^{{{n}}}\\,du=\\left[\\frac{{u^{{{np}}}}}{{{denom}}}\\right]_{{{c}}}^{{{upper}}}$.", np = n + 1),
        ],
        format!("Let $u=x^2+{c}$, so $du=2x\\,dx$. The bounds become $u={c}$ (at x=0) and $u={upper}$ (at x={b}). Thus the integral is $\\int_{{{c}}}^{{{upper}}}u^{{{n}}}\\,du=\\frac{{u^{{{np}}}}}{{{denom}}}\\Big|_{{{c}}}^{{{upper}}}=\\frac{{{upper}^{{{np}}}-{c}^{{{np}}}}}{{{denom}}}={frac}$.", np = n + 1, frac = frac_str(numerator, denom)),
        "A substitution works when the derivative of the inside is already present up to a constant factor.".into(),
        vec![
            mt(numerator as f64, "Forgot to divide by n+1", format!("The antiderivative is $u^{{{np}}}/{denom}$, so divide the numerator by {denom}.", np = n + 1)),
            mt((upper.pow((n + 1) as u32) as f64) / denom as f64, "Forgot the lower bound", format!("You evaluated the $u$-antiderivative only at the upper bound u={upper}. Subtract the value at u={c}: ${c}^{{{np}}}/{denom}$.", np = n + 1)),
            mt((2 * b * upper.pow(n as u32)) as f64, "Differentiated instead / plugged in", format!("You computed the integrand times 2 at x={b}, not the accumulated integral.")),
        ],
        ("u-substitution", "u = x² + c, du = 2x dx"))
}

fn g_aux_area_between(rng: &mut Rng, _level: u8) -> Task {
    let k = rng.int(2, 7);
    let (num, den) = frac_reduce(k.pow(3), 6);
    let ans = frac_num(num, den);
    num_task("calculus", Some("techniques"), "aux-area-between", "Area between curves",
        format!("Find the area of the bounded region between $y={k}x$ and $y=x^2$."),
        ans, Some(frac_display(num, den)), 1e-6,
        vec![
            format!("Intersections: set $x^2={k}x\\Rightarrow x=0$ or $x={k}$."),
            format!("For $0<x<{k}$, the line ${k}x$ lies above $x^2$ (check x=1)."),
            format!("Integrate top minus bottom: $\\int_0^{{{k}}}({k}x-x^2)\\,dx$."),
        ],
        format!("The curves meet at $x=0$ and $x={k}$. On $(0,{k})$, {k}x>x^2, so the area is $\\int_0^{{{k}}}({k}x-x^2)\\,dx=\\left[\\frac{{{k}x^2}}{{2}}-\\frac{{x^3}}{{3}}\\right]_0^{{{k}}}={}-{}={}$.", frac_tex(k.pow(3), 2), frac_tex(k.pow(3), 3), frac_tex(num, den)),
        "The region is a parabolic segment; its area is one-sixth of the cube of the intersection width.".into(),
        vec![
            mt((k.pow(3) as f64) / 2.0, "Gave the triangle area under the line", format!("The area under {k}x alone is {}/2; you must subtract the area under x² ({}/3).", k.pow(3), k.pow(3))),
            mt((k.pow(3) as f64) / 3.0, "Gave the area under the parabola", format!("The area under x² alone is {}/3; the region is the difference of the two areas.", k.pow(3))),
            mt((k * k) as f64 / 2.0, "Used endpoints/product instead of integrating", format!("Area is an integral, not a triangle formula; evaluate top minus bottom from 0 to {k}.")),
        ],
        ("Area between curves", "∫₀ᵏ (kx − x²) dx = k³/6"))
}

fn g_aux_riemann_estimate(rng: &mut Rng, _level: u8) -> Task {
    let b = rng.int(1, 4);
    let n = rng.int(2, 5);
    let num = b.pow(3) * (n + 1) * (2 * n + 1);
    let den = 6 * n * n;
    let (rn, rd) = frac_reduce(num, den);
    let ans = frac_num(num, den);
    let exact = b.pow(3) as f64 / 3.0;
    let left_num = b.pow(3) * (n - 1) * (2 * n - 1);
    let left = left_num as f64 / den as f64;
    num_task("calculus", Some("integrals"), "aux-riemann-estimate", "Right-endpoint Riemann sums",
        format!("Use $n={n}$ right-endpoint rectangles to estimate $\\int_0^{{{b}}} x^2\\,dx$."),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            format!("Step size $\\Delta x={b}/{n}$; sample points $x_i=i\\cdot{b}/{n}$ for i=1..{n}."),
            format!("Sum $=\\sum_{{i=1}}^{{{n}}} (i\\cdot{b}/{n})^2\\cdot{b}/{n}=\\frac{{{b3}}}{{{n3}}}\\sum_{{i=1}}^{{{n}}} i^2$.", b3 = b.pow(3), n3 = n.pow(3)),
            format!("Use $\\sum_{{i=1}}^{{{n}}} i^2=\\frac{{{n}({n}+1)({tn}+1)}}{{6}}$.", tn = 2 * n),
        ],
        format!("With $\\Delta x={b}/{n}$ and right endpoints $x_i=i\\Delta x$, the sum is $\\sum_{{i=1}}^{{{n}}}(i\\Delta x)^2\\Delta x=\\Delta x^3\\sum i^2=\\frac{{{b3}}}{{{n3}}}\\cdot\\frac{{{n}\\cdot{np}\\cdot{tn}}}{{6}}={}$ (exact value: {}).", frac_tex(rn, rd), frac_tex(b.pow(3), 3), b3 = b.pow(3), n3 = n.pow(3), np = n + 1, tn = 2 * n),
        "Right endpoints overestimate an increasing integrand; the error shrinks like 1/n as rectangles multiply.".into(),
        vec![
            mt(exact, "Gave the exact integral", format!("The question asks for the {n}-rectangle right-endpoint estimate, not the exact integral {}. Use the finite sum.", fmt_num(exact))),
            mt(left, "Used left endpoints", format!("Left endpoints use i=0..n−1, giving $\\sum i^2$ up to n−1; you subtracted a whole extra term. Use i=1..{n} for right endpoints.")),
            mt((b * b * b) as f64 / n as f64, "Used one rectangle only", format!("You divided the exact integral by n instead of summing the {n} rectangle areas.")),
        ],
        ("Riemann sums", "right endpoints: Δx Σ f(xᵢ)"))
}

fn g_aux_average_value(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 4);
    let b = rng.int(0, 5);
    let c_end = pick_i(rng, &[3, 6]);
    let ans = a * c_end * c_end / 3 + b;
    let ax2 = if a == 1 {
        "x^2".to_string()
    } else {
        format!("{a}x^2")
    };
    let bterm = if b == 0 {
        String::new()
    } else {
        format!(" + {b}")
    };
    let f_tex = format!("{ax2}{bterm}");
    let antideriv = if b == 0 {
        format!("\\frac{{{a}}}{{3}}x^3")
    } else {
        format!("\\frac{{{a}}}{{3}}x^3 + {b}x")
    };
    num_task("calculus", Some("integrals"), "aux-average-value", "Average value of a polynomial",
        format!("Find the average value of $f(x)={f_tex}$ on $[0,{c_end}]$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("Average value $=\\frac{{1}}{{{c_end}-0}}\\int_0^{{{c_end}}} f(x)\\,dx$."),
            format!("Antiderivative: ${antideriv}$."),
            format!("Integral $={}$; divide by {c_end}.", a * c_end * c_end * c_end / 3 + b * c_end),
        ],
        format!("The average value is $\\frac{{1}}{{{c_end}}}\\int_0^{{{c_end}}}({f_tex})\\,dx=\\frac{{1}}{{{c_end}}}\\left[{antideriv}\\right]_0^{{{c_end}}}=\\frac{{1}}{{{c_end}}}\\left({}\\right)={ans}$.", a * c_end * c_end * c_end / 3 + b * c_end),
        "Average value is the integral divided by interval length — the height of a rectangle with equal area.".into(),
        vec![
            mt((a * c_end * c_end * c_end / 3 + b * c_end) as f64, "Gave the integral, not the average", format!("You computed $\\int_0^{{{c_end}}}f\\,dx={}$ but forgot to divide by the interval length {c_end}.", a * c_end * c_end * c_end / 3 + b * c_end)),
            mt((a * c_end * c_end + b) as f64, "Gave the endpoint value", format!("$f({c_end})={}$ is a single value, not the average.", a * c_end * c_end + b)),
            mt((a * c_end * c_end / 3) as f64, "Forgot the constant term", format!("The average of the constant {b} over the interval is {b}; add it back.")),
        ],
        ("Average value", "avg = 1/(b−a) ∫ₐᵇ f"))
}

fn g_aux_volume_revolution(rng: &mut Rng, _level: u8) -> Task {
    let k = rng.int(1, 4);
    let b = pick_i(rng, &[2, 4, 6]);
    let big_k = k * b * b / 2;
    let ks = if k == 1 {
        "x".to_string()
    } else {
        format!("{k}x")
    };
    num_task("calculus", Some("techniques"), "aux-volume-revolution", "Volume by disks",
        format!("The region under $y=\\sqrt{{{ks}}}$ on $[0,{b}]$ is rotated about the x-axis. Its volume is $K\\pi$. Find $K$."),
        big_k as f64, Some(big_k.to_string()), 1e-6,
        vec![
            format!("A disk at position x has radius $R(x)=\\sqrt{{{ks}}}$ and area $\\pi R(x)^2=\\pi {ks}$."),
            format!("Volume $=\\pi\\int_0^{{{b}}}({ks})\\,dx$."),
            format!("Integrate: $\\pi\\cdot {k}\\left[\\frac{{x^2}}{{2}}\\right]_0^{{{b}}}={big_k}\\pi$, so K={big_k}."),
        ],
        format!("Each vertical slice is a disk of radius $\\sqrt{{{ks}}}$, so its area is $\\pi({ks})$. Thus $V=\\pi\\int_0^{{{b}}}{ks}\\,dx=\\pi\\cdot {k}\\cdot\\frac{{{b}^2}}{{2}}={big_k}\\pi$, hence $K={big_k}$."),
        "Rotation turns $y=f(x)$ into disks of radius f(x): $V=\\pi\\int f(x)^2dx$.".into(),
        vec![
            mt((k * b * b) as f64, "Forgot the factor 1/2", format!("$\\int_0^{{{b}}}x\\,dx={}/2$, not {}.", b * b, b * b)),
            mt((k * b) as f64, "Integrated as if radius not squared", format!("The disk area is $\\pi R^2=\\pi\\cdot {ks}$; you seem to have integrated $\\sqrt{{x}}$ without squaring.")),
            mt((k * b * b * b / 3) as f64, "Used x² instead of x", format!("Squaring $\\sqrt{{{ks}}}$ gives {ks}, not {k}x^2.")),
        ],
        ("Disk method", "V = π∫ₐᵇ f(x)² dx"))
}

fn g_aux_series_geometric(rng: &mut Rng, _level: u8) -> Task {
    let ratios: [[i64; 2]; 5] = [[1, 2], [1, 3], [2, 3], [1, 4], [3, 4]];
    let pq = *pick(rng, &ratios);
    let (p, q) = (pq[0], pq[1]);
    let mult = rng.int(2, 5);
    let a = mult * (q - p);
    let ans = mult * q;
    num_task("calculus", Some("series"), "aux-series-geometric", "Infinite geometric series",
        format!("Evaluate $\\sum_{{n=0}}^{{\\infty}} {a}\\left(\\frac{{{p}}}{{{q}}}\\right)^n$."),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "A geometric series $\\sum_{n=0}^\\infty ar^n$ sums to $a/(1-r)$ when $|r|<1$.".into(),
            format!("Here $a={a}$ and $r={p}/{q}$; check $|r|<1$."),
            format!("Compute $\\frac{{{a}}}{{1-{p}/{q}}}=\\frac{{{a}\\cdot{q}}}{{{q}-{p}}}$."),
        ],
        format!("The first term is $a={a}$ and the ratio is $r={p}/{q}$, with $|r|<1$. Therefore the sum is $\\frac{{a}}{{1-r}}=\\frac{{{a}}}{{1-{p}/{q}}}=\\frac{{{a}\\cdot{q}}}{{{q}-{p}}}={ans}$."),
        "Geometric series converge exactly when |r|<1; the sum is first term divided by 1−r.".into(),
        vec![
            mt((a * q) as f64 / (q + p) as f64, "Used 1+r in the denominator", format!("The formula is $a/(1-r)$, not $a/(1+r)$. Here $1-r=1-{p}/{q}=({}/{q})$.", q - p)),
            mt((mult * p) as f64, "Started at n = 1", format!("The series starts at n=0, so the first term is {a}, not {a}·{p}/{q}. Using n=1 gives ar/(1−r)={}.", mult * p)),
            mt(a as f64, "Used only the first term", format!("You gave only the n=0 term {a}; the infinite tail adds more.")),
        ],
        ("Infinite geometric series", "Σ arⁿ = a/(1−r) for |r|<1"))
}

fn g_aux_series_taylor_coeff(rng: &mut Rng, _level: u8) -> Task {
    let k = rng.int(1, 3);
    let n = rng.int(2, 5);
    let num = k.pow(n as u32);
    let den = factorial_i64(n);
    let (rn, rd) = frac_reduce(num, den);
    let ans = frac_num(num, den);
    num_task("calculus", Some("series"), "aux-series-taylor-coeff", "Taylor coefficients of e^{kx}",
        format!("Find the coefficient of $x^{{{n}}}$ in the Maclaurin series of $e^{{{}x}}$.", if k == 1 { String::new() } else { k.to_string() }),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            format!("$e^u=\\sum_{{m=0}}^{{\\infty}}\\frac{{u^m}}{{m!}}$; substitute $u={}x$.", if k == 1 { String::new() } else { k.to_string() }),
            format!("The $x^{{{n}}}$ term is $\\frac{{({}x)^{{{n}}}}}{{{n}!}}$.", if k == 1 { String::new() } else { k.to_string() }),
            format!("Coefficient $=\\frac{{{k}^{{{n}}}}}{{{n}!}}=\\frac{{{num}}}{{{den}}}$."),
        ],
        format!("Since $e^{{{}x}}=\\sum_{{m=0}}^\\infty\\frac{{({}x)^m}}{{m!}}$, the $x^{{{n}}}$ coefficient is $\\frac{{{k}^{{{n}}}}}{{{n}!}}=\\frac{{{num}}}{{{den}}}={}$.", if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }, frac_str(num, den)),
        "Replacing x by kx multiplies the degree-n coefficient by kⁿ.".into(),
        vec![
            mt(num as f64 / n as f64, "Forgot factorial in denominator", format!("The denominator is {n}!, not {n}.")),
            mt((k.pow((n - 1) as u32) as f64) / den as f64, "Used k^(n−1)", format!("The numerator is k^{n}={num}, not k^{}={}.", n - 1, k.pow((n - 1) as u32))),
            mt(1.0 / den as f64, "Ignored k^n", format!("There is also the factor {k}^{{{n}}} from ({}x)^n.", if k == 1 { String::new() } else { k.to_string() })),
        ],
        ("Maclaurin: exponential", "e^(kx) = Σ kⁿxⁿ/n!"))
}

fn g_aux_series_convergence(rng: &mut Rng, _level: u8) -> Task {
    let p = *pick(rng, &[0.5_f64, 1.0, 1.5, 2.0, 3.0, 4.0]);
    let converges = p > 1.0;
    let p_label = if (p - 0.5).abs() < 1e-9 {
        "1/2".to_string()
    } else {
        format!("{}", p as i64)
    };
    let prompt = format!("Does the series $\\sum_{{n=1}}^{{\\infty}}\\frac{{1}}{{n^{{{p_label}}}}}$ converge or diverge?");
    let correct_text = if converges {
        "Converges absolutely"
    } else {
        "Diverges"
    };
    let correct_reason = format!(
        "The p-series $\\sum 1/n^p$ converges exactly when $p>1$. Here p={p_label}, so it {} .",
        if converges { "converges" } else { "diverges" }
    );
    let wrongs = vec![
        ("Converges conditionally".into(), "All terms $1/n^p$ are positive, so conditional convergence (which only happens for some alternating/signed series) cannot occur here.".into()),
        (if converges { "Diverges" } else { "Converges absolutely" }.into(), format!("The p-series test: $\\sum 1/n^p$ diverges for $p\\le1$ and converges for $p>1$. Here p={p_label}, so it {}.", if converges { "converges" } else { "diverges" })),
        ("Converges only at x = 0".into(), "This is a numerical series (no x), not a power series; it either converges to a number or diverges.".into()),
    ];
    choice_task("calculus", Some("series"), "aux-series-convergence", "Convergence of p-series",
        prompt, correct_text.into(), correct_reason.clone(), wrongs, rng,
        vec![
            "This is a p-series $\\sum 1/n^p$.".into(),
            "The p-series converges iff p > 1 (diverges for p ≤ 1).".into(),
            format!("Here p = {p_label}."),
        ],
        format!("By the p-series test, $\\sum_{{n=1}}^\\infty n^{{-p}}$ converges iff $p>1$. Here $p={p_label}$, so the series {}.", if converges { "converges" } else { "diverges" }),
        "p > 1 is the exact convergence threshold for p-series; the harmonic case p=1 diverges.".into(),
        ("p-series test", "Σ 1/nᵖ converges iff p > 1"))
}

fn g_aux_diffeq_growth(rng: &mut Rng, _level: u8) -> Task {
    let k = rng.int(1, 3);
    let y0 = rng.int(1, 5);
    let t = rng.int(1, 2);
    let ans = y0 as f64 * ((k * t) as f64).exp();
    let mut raw = vec![
        mt(
            y0 as f64 * (1.0 + (k * t) as f64),
            "Used linear growth",
            format!(
                "Exponential growth is ${y0}e^{{{}}}$, not linear ${y0}(1+{})$ .",
                k * t,
                k * t
            ),
        ),
        mt(
            y0 as f64 + (k * t) as f64,
            "Added instead of multiplying exponent",
            format!(
                "The solution multiplies by $e^{{{}}}$, not adds {}.",
                k * t,
                k * t
            ),
        ),
    ];
    if t != 1 {
        raw.push(mt(
            y0 as f64 * (k as f64).exp(),
            "Forgot the time t",
            format!("You evaluated at t=1 instead of t={t}."),
        ));
    } else {
        raw.push(mt(
            y0 as f64 * 2.0f64.powf(k as f64),
            "Doubled instead of exponentiating",
            format!("The base is e, not 2: $y(t)=y_0 e^{{kt}}$."),
        ));
    }
    num_task("calculus", Some("odes"), "aux-diffeq-growth", "Exponential growth IVP",
        format!("Solve the initial value problem $y'={}y$ with $y(0)={y0}$. Find $y({t})$. Give a decimal to at least 2 decimal places.", if k == 1 { String::new() } else { k.to_string() }),
        ans, Some(format!("{y0}e^{} ≈ {}", k * t, fmt_num(ans))), 0.02,
        vec![
            "Separate: $dy/y = k\\,dt$.".into(),
            "Integrate: $\\ln|y|=kt+C$, so $y=Ae^{kt}$.".into(),
            format!("Use $y(0)={y0}$ to get $A={y0}$, then evaluate at $t={t}$."),
        ],
        format!("Separating gives $\\frac{{dy}}{{y}}={}dt$, so $\\ln|y|={}t+C$ and $y=Ae^{{{}t}}$. From $y(0)={y0}$ we get $A={y0}$. Therefore $y({t})={y0}e^{{{}}} \\approx {}$.", if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }, k * t, fmt_num(ans)),
        "The solution of y′=ky with y(0)=y0 is y(t)=y0 e^{kt}; exponential growth compounds continuously.".into(),
        raw,
        ("Separable ODE", "y(t) = y₀ e^(kt)"))
}

fn g_aux_diffeq_separable(rng: &mut Rng, _level: u8) -> Task {
    let k = rng.int(1, 2);
    let c = rng.int(1, 3);
    let mut y0 = rng.int(1, 6);
    while y0 == c {
        y0 = rng.int(1, 7);
    }
    let ans = c as f64 + (y0 - c) as f64 * (k as f64).exp();
    let sign = if y0 - c >= 0 { "+" } else { "-" };
    num_task("calculus", Some("odes"), "aux-diffeq-separable", "Separable shifted exponential",
        format!("Solve $\\frac{{dy}}{{dt}}={}(y-{c})$ with $y(0)={y0}$. Find $y(1)$ to at least 2 decimal places.", if k == 1 { String::new() } else { k.to_string() }),
        ans, Some(format!("{c}{sign}{}e^{k} ≈ {}", (y0 - c).abs(), fmt_num(ans))), 0.03,
        vec![
            format!("Let $u=y-{c}$; then $du/dt={}u$ — pure exponential growth.", if k == 1 { String::new() } else { k.to_string() }),
            format!("So $u(t)=u(0)e^{{{}t}}=({y0}-{c})e^{{{}t}}$.", if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }),
            format!("Add {c} back: $y(t)={c}+({y0}-{c})e^{{{}t}}$; evaluate at t=1.", if k == 1 { String::new() } else { k.to_string() }),
        ],
        format!("Set $u=y-{c}$. Then $u'={}u$, so $u=({y0}-{c})e^{{{}t}}$ and $y(t)={c}+({y0}-{c})e^{{{}t}}$. At $t=1$: $y(1)={c}+({y0}-{c})e^{{{}}} \\approx {}$.", if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }, if k == 1 { String::new() } else { k.to_string() }, k, fmt_num(ans)),
        "Shifting by the equilibrium turns any linear equation y′=k(y−c) into plain exponential growth.".into(),
        vec![
            mt(y0 as f64 + (k * (y0 - c)) as f64, "Linearised the exponential", format!("The exponential is $e^{k}$, not the linear approximation $1+k$.")),
            mt((y0 as f64) * (k as f64).exp(), "Ignored the equilibrium shift c", format!("You solved y′=ky instead of y′={}(y−{c}); subtract {c}, solve, then add it back.", k)),
            mt(c as f64, "Gave the equilibrium", format!("{c} is the constant equilibrium solution; the initial value {y0}≠{c} means the solution moves.")),
        ],
        ("Shifted exponential", "y(t) = c + (y₀ − c)e^(kt)"))
}

fn g_aux_mvt_quadratic(rng: &mut Rng, _level: u8) -> Task {
    let a = rng.int(1, 4);
    let b = rng.int(0, 5);
    let c_end = pick_i(rng, &[2, 4, 6, 8]);
    let ans = c_end as f64 / 2.0;
    let f_tex = poly_tex(&[a, b, 0], "x");
    let fp_tex = poly_tex(&[2 * a, b], "x");
    let avg = a * c_end + b;
    num_task("calculus", Some("applications"), "aux-mvt-quadratic", "Mean Value Theorem point",
        format!("For $f(x)={f_tex}$ on $[0,{c_end}]$, find the value $x=c$ guaranteed by the Mean Value Theorem with $0<c<{c_end}$."),
        ans, Some(fmt_num(ans)), 1e-6,
        vec![
            format!("Average slope $=\\frac{{f({c_end})-f(0)}}{{{c_end}}}$."),
            format!("Compute $f({c_end})={}$; divide by {c_end} to get the average slope.", a * c_end * c_end + b * c_end),
            format!("Set $f'(c)={fp_tex}$ equal to the average slope and solve."),
        ],
        format!("The average slope is $\\frac{{f({c_end})-f(0)}}{{{c_end}-0}}=\\frac{{{integral}}}{{{c_end}}}={avg}$. Since $f'(x)={fp_tex}$, setting $f'(c)={avg}$ gives ${tc}c{bterm}= {avg}$, so $c={answer_tex}$.", integral = a * c_end * c_end + b * c_end, tc = 2 * a, bterm = if b == 0 { String::new() } else { tex_signed(b) }, answer_tex = fmt_num(ans)),
        "For any quadratic, the MVT point is the midpoint of the interval — the tangent slope at the midpoint equals the secant slope.".into(),
        vec![
            mt(c_end as f64, "Used an endpoint", format!("The MVT guarantees c strictly inside (0,{c_end}), and at the endpoint the tangent slope does not generally equal the secant slope.")),
            mt(0.0, "Used the other endpoint", "c must lie strictly inside the interval; the endpoint x=0 is not allowed."),
            mt(c_end as f64 / 4.0, "Divided by 4 instead of 2", format!("For ax²+bx, f'(c)=2ac+b and the average slope is a·{c_end}+b; solving gives c={c_end}/2.")),
        ],
        ("Mean Value Theorem", "f′(c) = (f(b)−f(a))/(b−a)"))
}

// ── Linear algebra ──────────────────────────────────────────────────────────
fn mat2_tex(a: i64, b: i64, c: i64, d: i64) -> String {
    format!("\\begin{{pmatrix}}{a}&{b}\\\\{c}&{d}\\end{{pmatrix}}")
}

fn g_la_det_3x3(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 5 } else { 3 };
    let mut a;
    let mut b;
    let mut c;
    let mut d;
    let mut e;
    let mut f;
    let mut g;
    let mut h;
    let mut i;
    loop {
        a = nz(rng, -lim, lim);
        b = nz(rng, -lim, lim);
        c = nz(rng, -lim, lim);
        d = nz(rng, -lim, lim);
        e = nz(rng, -lim, lim);
        f = nz(rng, -lim, lim);
        g = nz(rng, -lim, lim);
        h = nz(rng, -lim, lim);
        i = nz(rng, -lim, lim);
        let det = a * (e * i - f * h) + b * (d * i - f * g) + c * (d * h - e * g);
        if det.abs() >= 2 {
            break;
        }
    }
    let m1 = e * i - f * h;
    let m2 = d * i - f * g;
    let m3 = d * h - e * g;
    let answer = a * m1 - b * m2 + c * m3;
    let wrong_sign = a * m1 + b * m2 + c * m3;
    let forgot = a * m1 + b * m2 - c * m3;
    let mat =
        format!("\\begin{{pmatrix}}{a}&{b}&{c}\\\\{d}&{e}&{f}\\\\{g}&{h}&{i}\\end{{pmatrix}}");
    num_task("linearalgebra", None, "la-det-3x3", "Determinant of a 3×3 matrix",
        format!("Compute $\\det {mat}$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Expand along the first row: $\\det A = a(ei-fh) - b(di-fg) + c(dh-eg)$.".into(),
            format!("The three 2×2 minors are $ei-fh={m1}$, $di-fg={m2}$, and $dh-eg={m3}$."),
            format!("Substitute the first row $({a}, {b}, {c})$ with alternating signs $+,-,+$."),
        ],
        format!("Expanding along the first row: $\\det A = {a}(({e}\\cdot {i}) - ({f}\\cdot {h})) - {b}(({d}\\cdot {i}) - ({f}\\cdot {g})) + {c}(({d}\\cdot {h}) - ({e}\\cdot {g})) = {a}({m1}) - {b}({m2}) + {c}({m3}) = {answer}$."),
        "Cofactor expansion along the first row with signs +, −, +.".into(),
        vec![
            mt(wrong_sign as f64, "all-plus cofactor signs", "The cofactor signs alternate +, −, + along the first row; the middle term is subtracted."),
            mt(forgot as f64, "sign error on the third term", "The third term $c(dh-eg)$ has a + sign in the first-row expansion."),
            mt((a * m1) as f64, "kept only the first term", "A 3×3 determinant has three cofactor terms along the first row, not just the first."),
        ],
        ("3×3 determinant", "det A = a(ei−fh) − b(di−fg) + c(dh−eg)"))
}

fn g_la_inverse_entry(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 4 } else { 3 };
    let mut a = 1;
    let mut b = 1;
    let mut c = 1;
    let mut d = 2;
    let mut det = 1;
    for attempt in 0..80 {
        a = nz(rng, -lim, lim);
        b = nz(rng, -lim, lim);
        c = nz(rng, -lim, lim);
        d = nz(rng, -lim, lim);
        det = a * d - b * c;
        if det == 0 {
            continue;
        }
        if attempt < 60 && ![d, a, -b, -c].iter().any(|num| num % det == 0) {
            continue;
        }
        break;
    }
    if det == 0 {
        a = 1;
        b = 1;
        c = 1;
        d = 2;
        det = 1;
    }
    let cells = [
        ("(1,1)", d, "top-left"),
        ("(2,2)", a, "bottom-right"),
        ("(1,2)", -b, "top-right"),
        ("(2,1)", -c, "bottom-left"),
    ];
    let ints: Vec<usize> = (0..4).filter(|&idx| cells[idx].1 % det == 0).collect();
    let idx = if !ints.is_empty() && rng.chance(0.85) {
        ints[(rng.next_u64() as usize) % ints.len()]
    } else {
        (rng.next_u64() as usize) % 4
    };
    let (key, num, label) = cells[idx];
    let (rn, rd) = frac_reduce(num, det);
    let ans = frac_num(rn, rd);
    let no_div = num as f64;
    let sign_flip = frac_num(-num, det);
    let other_num = if key == "(1,1)" || key == "(2,2)" {
        if num == d {
            a
        } else {
            d
        }
    } else {
        -num
    };
    let other_diag = frac_num(other_num, det);
    num_task("linearalgebra", None, "la-inverse-entry", "Entry of a matrix inverse",
        format!("For $A = {}$, find the {label} entry (row/column {key}) of $A^{{-1}}$.", mat2_tex(a, b, c, d)),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            "For $A=\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}$ with determinant $\\Delta=ad-bc$: $A^{-1}=\\frac1\\Delta\\begin{pmatrix}d&-b\\\\-c&a\\end{pmatrix}$.".into(),
            format!("Here $\\Delta = ({a})({d})-({b})({c}) = {det}$."),
            format!("The raw entry at {key} before dividing is ${num}$."),
        ],
        format!("$\\Delta = ad-bc = ({a})({d})-({b})({c}) = {det}$. The adjugate is $\\begin{{pmatrix}}{d}&{} \\\\ {} & {a}\\end{{pmatrix}}$, so the {label} entry of $A^{{-1}}$ is $\\frac{{{num}}}{{{det}}} = {}$.", -b, -c, frac_tex(rn, rd)),
        "Swap the diagonal entries, negate the off-diagonal entries, then divide by det A.".into(),
        vec![
            mt(no_div, "forgot to divide by det A", format!("You used the adjugate entry ${num}$ without dividing by $\\det A = {det}$.")),
            mt(sign_flip, "sign slip in the adjugate", format!("The inverse formula is $\\frac1\\Delta\\begin{{pmatrix}}d&-b\\\\-c&a\\end{{pmatrix}}$; the {label} entry works out to ${num}/{det}$.")),
            mt(other_diag, "used the wrong diagonal entry", format!("For $\\Delta={det}$, the adjugate entry at {key} is ${num}$; check the swap/negation pattern.")),
        ],
        ("2×2 inverse", "A⁻¹ = (1/det A) · [[d, −b], [−c, a]]"))
}

fn g_la_eigen_reciprocal(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 4 } else { 3 };
    let want_zero = rng.chance(0.25);
    let mut a = 2;
    let mut b = 1;
    let mut c = 1;
    let mut d = 1;
    let mut t = 3;
    let mut det = 1;
    for attempt in 0..80 {
        a = nz(rng, -lim, lim);
        b = nz(rng, -lim, lim);
        c = nz(rng, -lim, lim);
        d = if want_zero { -a } else { nz(rng, -lim, lim) };
        t = a + d;
        det = a * d - b * c;
        if det == 0 {
            continue;
        }
        if want_zero {
            break;
        }
        if t == 0 {
            continue;
        }
        if attempt < 55 && t % det != 0 {
            continue;
        }
        break;
    }
    if det == 0 || (!want_zero && t == 0) {
        a = 2;
        b = 1;
        c = 1;
        d = 1;
        t = 3;
        det = 1;
    }
    let (rn, rd) = frac_reduce(t, det);
    let ans = frac_num(rn, rd);
    let flipped = if t == 0 { det as f64 } else { frac_num(det, t) };
    let just_t = t as f64;
    let product = det as f64;
    num_task("linearalgebra", None, "la-eigen-reciprocal", "Reciprocal eigenvalue sum",
        format!("For $A = {}$ with eigenvalues $\\lambda_1,\\lambda_2$, compute $\\dfrac{{1}}{{\\lambda_1}} + \\dfrac{{1}}{{\\lambda_2}}$.", mat2_tex(a, b, c, d)),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            "Vieta for eigenvalues: $\\lambda_1+\\lambda_2=\\operatorname{tr}A$ and $\\lambda_1\\lambda_2=\\det A$.".into(),
            "Combine the fractions: $\\dfrac{1}{\\lambda_1}+\\dfrac{1}{\\lambda_2}=\\dfrac{\\lambda_1+\\lambda_2}{\\lambda_1\\lambda_2}$.".into(),
            format!("Here the trace is ${t}$ and the determinant is ${det}$."),
        ],
        format!("$\\operatorname{{tr}}A = {a}+({d}) = {t}$ and $\\det A = ({a})({d})-({b})({c}) = {det}$. Since $\\lambda_1+\\lambda_2={t}$ and $\\lambda_1\\lambda_2={det}$, $\\frac1{{\\lambda_1}}+\\frac1{{\\lambda_2}} = \\frac{{\\lambda_1+\\lambda_2}}{{\\lambda_1\\lambda_2}} = \\frac{{{t}}}{{{det}}} = {}$.", frac_tex(rn, rd)),
        "Use sum = trace and product = determinant: reciprocal sum = trace / determinant.".into(),
        vec![
            mt(flipped, "inverted the ratio", format!("The reciprocal sum is (sum)/(product) = trace/det = {t}/{det}, not det/trace.")),
            mt(just_t, "forgot to divide by det A", format!("That is $\\lambda_1+\\lambda_2={t}$; the product of eigenvalues {det} must divide it.")),
            mt(product, "gave the determinant", format!("det A = {det} is the product λ1λ2, not the reciprocal sum.")),
        ],
        ("Eigenvalue Vieta", "λ₁+λ₂ = tr A; λ₁λ₂ = det A; 1/λ₁+1/λ₂ = tr A / det A"))
}

// ── Probability & counting ──────────────────────────────────────────────────
fn g_prob_birthday_pairs(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(6, 15)
    } else {
        rng.int(4, 10)
    };
    let pairs = n * (n - 1) / 2;
    let (rn, rd) = frac_reduce(pairs, 365);
    let ans = frac_num(rn, rd);
    let ordered = (n * (n - 1)) as f64 / 365.0;
    let forgot = n as f64 / 365.0;
    num_task("probability", None, "prob-birthday-pairs", "Expected shared-birthday pairs",
        format!("Assuming 365 equally likely birthdays and independence, what is the expected number of unordered pairs of people sharing a birthday among ${n}$ people?"),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            "Use indicator variables: let $I_{ij}=1$ if persons $i$ and $j$ share a birthday.".into(),
            "Each pair matches with probability $\\frac1{365}$. By linearity of expectation, add the probabilities over all $\\binom{n}{2}$ pairs.".into(),
            format!("There are $\\binom{{{n}}}{{2}} = {pairs}$ pairs, so $E = {pairs}\\cdot\\frac1{{365}}$."),
        ],
        format!("There are $\\binom{{n}}{{2}}=\\binom{{{n}}}{{2}}={pairs}$ unordered pairs. Each pair shares a birthday with probability $1/365$. By linearity of expectation (no independence between pairs required), $E = \\frac{{{pairs}}}{{365}} = {}\\approx {}$.", frac_tex(rn, rd), fmt_num(ans)),
        "Linearity of expectation: sum 1/365 over all C(n,2) pairs.".into(),
        vec![
            mt(ordered, "ordered pairs instead of unordered", "There are $n(n-1)/2$ unordered pairs, not $n(n-1)$ ordered pairs."),
            mt(forgot, "divided n by 365", "Each pair contributes probability 1/365; multiply 1/365 by the number of pairs C(n,2), not by n."),
            mt(pairs as f64, "forgot the probability 1/365", format!("You counted the {pairs} pairs; each matches with probability 1/365, so divide by 365.")),
        ],
        ("Linearity of expectation", "E[# matches] = C(n,2) / 365"))
}

fn g_prob_coupon(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(5, 9)
    } else {
        rng.int(4, 7)
    };
    let mut num = 0i64;
    let mut den = 1i64;
    for k in 1..=n {
        let (nn, dd) = frac_add(num, den, 1, k);
        num = nn;
        den = dd;
    }
    let (rn, rd) = frac_reduce(n * num, den);
    let ans = frac_num(rn, rd);
    let missing = frac_num(rn - rd, rd);
    num_task("probability", None, "prob-coupon", "Coupon collector expectation",
        format!("A fair ${n}$-sided die (or ${n}$ equally likely coupons) is rolled until every face has appeared at least once. What is the expected number of rolls? Give a decimal to 3 places."),
        ans, Some(format!("${}$ = {:.4}", frac_tex(rn, rd), ans)), 0.01,
        vec![
            format!("When $k$ distinct faces have been seen, the chance the next roll is new is $\\frac{{{n}-k}}{{{n}}}$."),
            format!("The wait for a new face is geometric with success probability $p_k=(n-k)/n$, whose expectation is $1/p_k=n/(n-k)$."),
            format!("Sum over $k=0,\\ldots,{}$: $n\\left(1+\\frac12+\\cdots+\\frac1{{{n}}}\\right)={n}H_{{{n}}}$.", n - 1),
        ],
        format!("After seeing $k$ faces, the waiting time for a new face is geometric with success probability $\\frac{{{n}-k}}{{{n}}}$, so expected wait $\\frac{{{n}}}{{{n}-k}}$. Summing: $\\sum_{{k=0}}^{{{}}} \\frac{{{n}}}{{{n}-k}}={n}H_{{{n}}}={}\\approx {:.3}$.", n - 1, frac_tex(rn, rd), ans),
        format!("Expected rolls = n H_n = {n}·H_{n} = {} ≈ {:.3}.", frac_tex(rn, rd), ans),
        vec![
            mt(n as f64, "one roll per coupon", "Rolls repeat faces; collecting all coupons requires far more than n rolls in expectation. Sum the geometric waits n/(n−k)."),
            mt((n * n) as f64, "used n²", format!("The expectation is {n}H_{n} = {}, not n².", frac_tex(rn, rd))),
            mt(missing, "stopped one stage early", format!("The last new face still takes an expected {n} rolls (probability 1/{n}), so include the k={n}−1 waiting time.")),
        ],
        ("Coupon collector", "E = n Hₙ = n(1 + 1/2 + ⋯ + 1/n)"))
}

fn g_prob_catalan(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(3, 8)
    } else {
        rng.int(3, 6)
    };
    let total = choose_i64(2 * n, n);
    let answer = total / (n + 1);
    num_task("probability", None, "prob-catalan-paths", "Catalan lattice paths",
        format!("How many monotone lattice paths from $(0,0)$ to $({n},{n})$ (using only right/up steps) never go above the diagonal $y=x$?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("The total number of monotone paths is $\\binom{{{}}}{{{n}}}={total}$.", 2 * n),
            "By the reflection principle, the number that rise above the diagonal equals $\\binom{2n}{n-1}$, leaving the Catalan number.".into(),
            format!("Use $C_n=\\frac{{1}}{{n+1}}\\binom{{2n}}{{n}}$."),
        ],
        format!("The paths that never rise above $y=x$ are counted by the Catalan number $C_{{{n}}}=\\frac{{1}}{{{n}+1}}\\binom{{{tn}}}{{{n}}}=\\frac{{{total}}}{{{np}}}={answer}$.", tn = 2 * n, np = n + 1),
        format!("Catalan C_{n} = binom(2n,n)/(n+1) = {answer}."),
        vec![
            mt(total as f64, "counted all monotone paths", format!("The total $\\binom{{{tn}}}{{{n}}}={total}$ includes paths that rise above the diagonal; apply the reflection principle / Catalan formula.", tn = 2 * n)),
            mt(total as f64 / n as f64, "divided by n instead of n + 1", format!("Catalan divides by $n+1={np}$, not by n.", np = n + 1)),
            mt(choose_i64(2 * n, n - 1) as f64, "counted bad paths", format!("That is the number of paths that go above the diagonal; subtract from {total} to get {answer}.")),
        ],
        ("Catalan numbers", "Cₙ = (1/(n+1)) · C(2n,n)"))
}

fn g_prob_derangements(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(6, 9)
    } else {
        rng.int(4, 7)
    };
    let der = [1i64, 0, 1, 2, 9, 44, 265, 1854, 14833, 133496, 1334961];
    let answer = der[n as usize];
    let total = factorial_i64(n);
    num_task("probability", None, "prob-derangements", "Counting derangements",
        format!("In how many ways can ${n}$ distinct letters be placed into ${n}$ addressed envelopes so that no letter goes into its own envelope?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Total bijections: {n}! = {total}. Subtract those with at least one fixed point using inclusion–exclusion."),
            "Inclusion–exclusion: $!n = n!\\sum_{j=0}^n\\frac{(-1)^j}{j!}$.".into(),
            "Equivalently $!n=(n-1)(!(n-1)+!(n-2))$ with $!1=0,\\ !2=1$.".into(),
        ],
        format!("The number of derangements of ${n}$ objects is $!{n} = {n}!\\sum_{{j=0}}^{{{n}}}\\frac{{(-1)^j}}{{j!}} = {answer}$."),
        format!("Derangements follow !n = (n−1)(!(n−1)+!(n−2)); !{n} = {answer}."),
        vec![
            mt(total as f64, "counted all bijections", format!("${total}$ is ${n}!$; exclude arrangements with one or more fixed points.")),
            mt((total - 1) as f64, "only excluded one fixed point", "You must exclude arrangements with any fixed point; inclusion–exclusion handles overlaps."),
            mt((total as f64 / 2.0).round(), "assumed exactly half avoid", format!("The derangement count is {answer}, not roughly half of {total}.")),
        ],
        ("Derangements", "!n = n! Σ (−1)^j / j!"))
}

fn g_prob_inclusion_exclusion(rng: &mut Rng, level: u8) -> Task {
    let pairs: [[i64; 2]; 8] = [
        [3, 5],
        [4, 6],
        [5, 7],
        [6, 8],
        [4, 9],
        [6, 10],
        [8, 12],
        [9, 15],
    ];
    let ab = *pick(rng, &pairs);
    let (a, b) = (ab[0], ab[1]);
    let n = if level >= 3 {
        rng.int(120, 400)
    } else {
        rng.int(60, 220)
    };
    let l = lcm_i64(a, b);
    let ca = n / a;
    let cb = n / b;
    let cl = n / l;
    let answer = ca + cb - cl;
    num_task("probability", None, "prob-inclusion-exclusion", "Divisibility by inclusion–exclusion",
        format!("How many integers from $1$ to ${n}$ (inclusive) are divisible by ${a}$ or ${b}$?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Count multiples of a, multiples of b, then subtract those counted twice (multiples of lcm(a,b)).".into(),
            format!("$\\lfloor {n}/{a}\\rfloor={ca}$ and $\\lfloor {n}/{b}\\rfloor={cb}$."),
            format!("$\\operatorname{{lcm}}({a},{b}) = {l}$, so $\\lfloor {n}/{l}\\rfloor={cl}$ multiples are counted twice."),
        ],
        format!("By inclusion–exclusion, the count is $\\lfloor {n}/{a}\\rfloor + \\lfloor {n}/{b}\\rfloor - \\lfloor {n}/{l}\\rfloor = {ca} + {cb} - {cl} = {answer}$, where $L=\\operatorname{{lcm}}({a},{b})={l}$."),
        format!("Add multiples of {a} and {b}, subtract the {cl} multiples of {l} counted twice."),
        vec![
            mt((ca + cb) as f64, "forgot to subtract overlap", format!("Multiples of lcm({a},{b})={l} were counted twice; subtract {cl}.")),
            mt(cl as f64, "only counted the overlap", format!("You found the {cl} multiples of {l}; apply inclusion–exclusion to include all multiples of {a} or {b}.")),
            mt((n / (a * b)) as f64, "divided by a·b instead of lcm", format!("Multiples common to both are multiples of lcm({a},{b})={l}, not of a·b={}.", a * b)),
        ],
        ("Inclusion–exclusion", "|A ∪ B| = |A| + |B| − |A ∩ B|"))
}

// ── Number theory ───────────────────────────────────────────────────────────
fn g_nt_units_digit(rng: &mut Rng, level: u8) -> Task {
    let base = pick_i(rng, &[2, 3, 7, 8, 9]);
    let exp = if level >= 3 {
        rng.int(25, 180)
    } else {
        rng.int(12, 90)
    };
    let mut ord = 1i64;
    let mut x = base % 10;
    while x != 1 && ord <= 8 {
        x = (x * base) % 10;
        ord += 1;
    }
    let answer = mod_pow(base, exp, 10);
    let mut cycle = Vec::new();
    x = base % 10;
    for _ in 1..=ord {
        cycle.push(x);
        x = (x * base) % 10;
    }
    let rem = exp % ord;
    let rem_idx = if rem == 0 { ord } else { rem };
    let suffix = match rem_idx {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    let cyc_tex = cycle
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    num_task("numbertheory", None, "nt-units-digit", "Units digit of a power",
        format!("What is the units digit of ${base}^{{{exp}}}$?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Only the units digit matters. Compute the powers of ${base}$ modulo 10: ${cyc_tex}, \\ldots$"),
            format!("The cycle has length ${ord}$. Reduce the exponent: ${exp} \\equiv {rem} \\pmod{{{ord}}}$."),
        ],
        format!("Powers of ${base}$ end in the repeating cycle ${cyc_tex}$ (period ${ord}$). Since ${exp} \\equiv {rem} \\pmod{{{ord}}}$, ${base}^{{{exp}}}$ ends in the {rem_idx}{suffix} cycle digit: ${answer}$."),
        format!("Units digits repeat with period {ord}; {base}^{exp} ends in {answer}."),
        vec![
            mt(mod_pow(base, rem + 1, 10) as f64, "shifted one step in the cycle", format!("Exponent {exp} leaves remainder {rem} modulo {ord}, so take the {rem_idx}{suffix} entry of ${cyc_tex}$.")),
            mt(((base * exp) % 10) as f64, "multiplied base by exponent", "You cannot multiply the base and exponent — find the repeating units-digit cycle and reduce the exponent modulo its length."),
            mt((base % 10) as f64, "gave the units digit of the base", format!("That is the units digit of ${base}$, not of ${base}^{{{exp}}}$. Apply the cycle.")),
        ],
        ("Units digit cycle", &format!("period {ord}: {}", cycle.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" → "))))
}

fn g_nt_trailing_zeros(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(40, 300)
    } else {
        rng.int(25, 200)
    };
    let mut t = 0i64;
    let mut p = 5i64;
    let mut terms = Vec::new();
    while p <= n {
        t += n / p;
        terms.push(format!("\\lfloor {n}/{p} \\rfloor = {}", n / p));
        p *= 5;
    }
    num_task("numbertheory", None, "nt-trailing-zeros", "Trailing zeros of a factorial",
        format!("How many trailing zeros does ${n}!$ have?"),
        t as f64, Some(t.to_string()), 1e-6,
        vec![
            "Every trailing zero is a factor of 10 = 2·5. There are more factors of 2 than 5 in n!, so count the factors of 5.".into(),
            format!("Use Legendre's formula: $\\lfloor {n}/5\\rfloor + \\lfloor {n}/25\\rfloor + \\lfloor {n}/125\\rfloor + \\cdots$"),
        ],
        format!("Count factors of 5 in ${n}!$: ${} = {t}$. Each 5 pairs with a factor of 2, so there are {t} trailing zeros.", terms.join(" + ")),
        format!("Zeros = number of 5s in {n}! = {t}."),
        vec![
            mt((n / 5) as f64, "stopped at 5", format!("Multiples of 25, 125, … contribute extra factors of 5. Add $\\lfloor {n}/25\\rfloor + \\cdots$ as well.")),
            mt((n / 10) as f64, "divided by 10", "Trailing zeros come from factors of 5 paired with 2s, not from dividing n by 10. Use Legendre's formula for 5s."),
            mt((n / 5 + n / 25 + 1) as f64, "extra power of 5", format!("Only include powers of 5 up to {n}; count each $\\lfloor {n}/5^k\\rfloor$ once.")),
        ],
        ("Legendre for 5s", "v₅(n!) = Σ ⌊n/5ᵏ⌋"))
}

fn g_nt_crt(rng: &mut Rng, _level: u8) -> Task {
    let pairs: [[i64; 2]; 8] = [
        [3, 4],
        [3, 5],
        [4, 5],
        [3, 7],
        [5, 7],
        [4, 9],
        [5, 8],
        [7, 9],
    ];
    let mn = *pick(rng, &pairs);
    let (m, n) = (mn[0], mn[1]);
    let a = rng.int(0, m - 1);
    let b = rng.int(0, n - 1);
    let modulus = m * n;
    let mut x = 0i64;
    for cand in 0..modulus {
        if cand % m == a && cand % n == b {
            x = cand;
            break;
        }
    }
    let mut t = 0i64;
    for cand in 0..n {
        if (a + m * cand) % n == b {
            t = cand;
            break;
        }
    }
    let naive = (a * n + b * m) % modulus;
    num_task("numbertheory", None, "nt-crt", "Chinese Remainder Theorem",
        format!("Find the smallest nonnegative integer $x$ such that $x \\equiv {a} \\pmod{{{m}}}$ and $x \\equiv {b} \\pmod{{{n}}}$."),
        x as f64, Some(x.to_string()), 1e-6,
        vec![
            format!("Write $x = {a} + {m}t$. Substitute into the second congruence: ${a} + {m}t \\equiv {b} \\pmod{{{n}}}$."),
            format!("Solve for $t$ modulo ${n}$ — the moduli ${m}$ and ${n}$ are coprime, so there is a unique solution modulo ${modulus}$."),
        ],
        format!("Write $x = {a} + {m}t$. Then ${a} + {m}t \\equiv {b} \\pmod{{{n}}}$, which gives $t \\equiv {t} \\pmod{{{n}}}$. Hence $x = {a} + {m}\\cdot {t} = {x} \\pmod{{{modulus}}}$, and the smallest nonnegative solution is ${x}$."),
        format!("Combine x ≡ {a} (mod {m}) and x ≡ {b} (mod {n}): x = {x} (mod {modulus})."),
        vec![
            mt(((a + b) % modulus) as f64, "added the residues", "The CRT solution is not the sum of the residues; substitute $x = a + mt$ into the second congruence."),
            mt(((b - a + modulus) % modulus) as f64, "used the residue difference", format!("$b-a$ does not generally satisfy both congruences; solve ${m}t \\equiv {} \\pmod{{{n}}}$ first.", b - a)),
            mt(naive as f64, "forgot the modular inverses", "Weights n and m must be multiplied by the inverses of n mod m and m mod n, not used directly."),
        ],
        ("Chinese Remainder Theorem", "coprime moduli ⇒ unique solution mod mn"))
}

fn g_nt_linear_congruence(rng: &mut Rng, level: u8) -> Task {
    let candidates = [8i64, 9, 10, 12, 14, 15, 16, 18, 20, 21, 24];
    let mut m = *pick(rng, &candidates);
    let mut guard = 0;
    while level >= 3 && m < 12 && guard < 30 {
        m = *pick(rng, &candidates);
        guard += 1;
    }
    let mut divisors = Vec::new();
    let mut g = 2i64;
    while g * g <= m {
        if m % g == 0 {
            divisors.push(g);
            if m / g != g {
                divisors.push(m / g);
            }
        }
        g += 1;
    }
    if divisors.is_empty() {
        divisors.push(2);
    }
    let g = *pick(rng, &divisors);
    let reduced = m / g;
    let mut ks = Vec::new();
    for k in 1..reduced {
        if gcd_i64(k, reduced) == 1 {
            ks.push(k);
        }
    }
    if ks.is_empty() {
        ks.push(1);
    }
    let a = g * *pick(rng, &ks);
    let solvable = rng.chance(0.55);
    let b = if solvable {
        g * rng.int(0, reduced - 1)
    } else {
        let mut bb;
        loop {
            bb = rng.int(0, m - 1);
            if bb % g != 0 {
                break;
            }
        }
        bb
    };
    let answer = if solvable { g } else { 0 };
    let m1 = if solvable { 1.0 } else { g as f64 };
    let m2 = if solvable { 0.0 } else { 1.0 };
    let m3 = if solvable { reduced as f64 } else { m as f64 };
    num_task("numbertheory", None, "nt-linear-congruence", "Linear congruence count",
        format!("How many solutions $x$ modulo ${m}$ satisfy ${a}x \\equiv {b} \\pmod{{{m}}}$?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Let $g = \\gcd({a}, {m})$. The congruence is solvable exactly when $g$ divides ${b}$."),
            format!("Here $g = {g}$. {} ", if solvable { format!("Since ${g} \\mid {b}$, there are exactly {g} solutions modulo {m}.") } else { format!("Since ${g} \\nmid {b}$, there are no solutions.") }),
        ],
        if solvable {
            format!("$\\gcd({a}, {m}) = {g}$. Because ${g} \\mid {b}$, divide through by {g}: the resulting congruence modulo {reduced} has a unique solution, which lifts to {g} solutions modulo {m}.")
        } else {
            format!("$\\gcd({a}, {m}) = {g}$. Because ${g} \\nmid {b}$, the left side is always a multiple of {g} modulo {m}, so it can never equal {b}. Hence 0 solutions.")
        },
        if solvable { format!("g = gcd(a,m) divides b ⇒ exactly g = {g} solutions mod {m}.") } else { format!("g = gcd(a,m) does not divide b ⇒ no solutions.") },
        vec![
            mt(m1, "ignored the gcd condition", format!("$\\gcd({a}, {m}) = {g}$. {}", if solvable { format!("Every residue modulo {m} has {g} lifts, so there are {g} solutions, not 1.") } else { format!("Because {g} does not divide {b}, there are 0 solutions.") })),
            mt(m2, "misjudged solvability", format!("Check whether $\\gcd({a}, {m}) = {g}$ divides {b}: {}.", if solvable { "it does, so solutions exist." } else { "it does not, so there are no solutions." })),
            mt(m3, "counted residues modulo m/g", format!("The reduced modulus is {reduced}; each solution there lifts to g = {g} solutions modulo {m}.")),
        ],
        ("Linear congruence", "ax ≡ b (mod m) has gcd(a,m) solutions iff gcd(a,m) | b"))
}

fn g_aux_nt_power_cycle(rng: &mut Rng, _level: u8) -> Task {
    let a = pick_i(rng, &[3, 7, 9, 11, 13, 17, 19, 21]);
    let e = rng.int(120, 260);
    let ans = mod_pow(a, e, 100);
    num_task("numbertheory", None, "aux-nt-power-cycle", "Modular power cycles",
        format!("What is the remainder when ${a}^{{{e}}}$ is divided by $100$? (Give an integer from 0 to 99.)"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("Work modulo 100. Since $\\gcd({a},100)=1$, Euler's theorem gives ${a}^{{\\varphi(100)}}={a}^{{40}}\\equiv1\\pmod{{100}}$."),
            format!("Reduce the exponent modulo 40: ${e}=40\\cdot{}+{}$.", e / 40, e % 40),
            format!("Compute ${a}^{{{}}}\\bmod 100$ by repeated squaring (take residues at each step).", e % 40),
        ],
        format!("Since $\\gcd({a},100)=1$ and $\\varphi(100)=40$, ${a}^{{40}}\\equiv1\\pmod{{100}}$. Now ${e}=40\\cdot{}+{}$, so ${a}^{{{e}}}\\equiv{a}^{{{}}}\\pmod{{100}}$. Repeated squaring modulo 100 gives ${a}^{{{}}}\\bmod100={ans}$.", e / 40, e % 40, e % 40, e % 40),
        "Euler's theorem shrinks huge exponents modulo φ(100)=40; never compute the full power.".into(),
        vec![
            mt(mod_pow(a, e, 10) as f64, "Gave only the units digit", format!("${a}^{{{e}}}\\bmod10={}$ is only the last digit, not the remainder mod 100.", mod_pow(a, e, 10))),
            mt(mod_pow(a, e % 4, 100) as f64, "Reduced the exponent mod 4", "There is no universal period 4 mod 100; the exponent reduces modulo φ(100)=40."),
            mt((a % 100) as f64, "Gave the base", format!("You answered the base {a}; the huge exponent changes the residue.")),
        ],
        ("Euler's theorem", "a^φ(100) ≡ 1 (mod 100), φ(100) = 40"))
}

fn g_aux_nt_crt(rng: &mut Rng, _level: u8) -> Task {
    let pairs: [[i64; 2]; 6] = [[3, 5], [3, 7], [4, 5], [5, 7], [3, 8], [5, 8]];
    let mn = *pick(rng, &pairs);
    let (m, n) = (mn[0], mn[1]);
    let a = rng.int(1, m - 1);
    let b = rng.int(1, n - 1);
    let big_m = m * n;
    let mut x = 0i64;
    while !(x % m == a && x % n == b) {
        x += 1;
    }
    let k = (x - b) / n;
    num_task("numbertheory", None, "aux-nt-crt", "Chinese Remainder Theorem",
        format!("Find the integer $x$ with $0\\le x<{big_m}$ satisfying $x\\equiv{a}\\pmod{{{m}}}$ and $x\\equiv{b}\\pmod{{{n}}}$."),
        x as f64, Some(x.to_string()), 1e-6,
        vec![
            format!("List numbers congruent to {b} mod {n}: {b}, {}, {}, …", b + n, b + 2 * n),
            format!("For each candidate, test whether it leaves remainder {a} mod {m}."),
            format!("The moduli {m} and {n} are coprime, so the solution is unique modulo {big_m}."),
        ],
        format!("Numbers congruent to {b} mod {n} are ${b}+{n}k$. Testing k=0,1,2,…: for $k={k}$, $x={b}+{n}\\cdot{k}={x}$ and ${x}\\bmod {m}={a}$. Since $\\gcd({m},{n})=1$, CRT guarantees a unique solution mod {big_m}: $x={x}$."),
        "CRT combines independent clock constraints into one residue modulo the product when moduli are coprime.".into(),
        vec![
            mt(((a + b) % big_m) as f64, "Added the residues", format!("Adding the residues happens to give {}, which does not satisfy both congruences in general. Solve one congruence and test the other.", (a + b) % big_m)),
            mt(b as f64, "Ignored the first congruence", format!("x={b} satisfies mod {n} but {b} mod {m}={}≠{a}.", b % m)),
            mt((a * n + b) as f64, "Guessed a linear combination", format!("There is a unique solution mod {big_m}; follow the candidate list from x≡{b} (mod {n}).")),
        ],
        ("Chinese Remainder Theorem", "coprime moduli ⇒ unique solution mod mn"))
}

// ── Trigonometry ────────────────────────────────────────────────────────────
fn g_trig_exact_ratio(rng: &mut Rng, level: u8) -> Task {
    let triples: [[i64; 3]; 6] = [
        [3, 4, 5],
        [5, 12, 13],
        [8, 15, 17],
        [7, 24, 25],
        [9, 40, 41],
        [20, 21, 29],
    ];
    let t = *pick(rng, &triples);
    let (u, v, h) = (t[0], t[1], t[2]);
    let scale = rng.int(1, if level >= 3 { 3 } else { 2 });
    let sin_leg = if rng.chance(0.5) {
        u * scale
    } else {
        v * scale
    };
    let cos_leg = if sin_leg == u * scale {
        v * scale
    } else {
        u * scale
    };
    let hyp = h * scale;
    let quad = rng.int(1, 4);
    let sin_sign = if quad <= 2 { 1i64 } else { -1 };
    let cos_sign = if quad == 1 || quad == 4 { 1 } else { -1 };
    let know_sin = rng.chance(0.5);
    let (known_leg, other_leg, known_sign, other_sign) = if know_sin {
        (sin_leg, cos_leg, sin_sign, cos_sign)
    } else {
        (cos_leg, sin_leg, cos_sign, sin_sign)
    };
    let answer = other_sign * other_leg;
    let known_name = if know_sin { "\\sin" } else { "\\cos" };
    let other_name = if know_sin { "\\cos" } else { "\\sin" };
    let quad_roman = ["I", "II", "III", "IV"][(quad - 1) as usize];
    let signed_frac = |num: i64, den: i64, sign: i64| -> String {
        format!(
            "{}\\frac{{{num}}}{{{den}}}",
            if sign < 0 { "-" } else { "" }
        )
    };
    let known_frac = signed_frac(known_leg, hyp, known_sign);
    let other_frac = signed_frac(other_leg, hyp, other_sign);
    num_task("trig", None, "trig-exact-ratio", "Exact trig ratio in a quadrant",
        format!("Suppose ${known_name}\\theta = {known_frac}$ and $\\theta$ lies in quadrant {quad_roman}. What is ${hyp}{other_name}\\theta$?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Use $\\sin^2\\theta + \\cos^2\\theta = 1$ with denominator ${hyp}$: the missing leg comes from a Pythagorean triple."),
            format!("The missing leg is ${other_leg}$. In quadrant {quad_roman}, ${other_name}\\theta$ is {}.", if other_sign > 0 { "positive" } else { "negative" }),
        ],
        format!("The reference triangle has legs ${sin_leg}, {cos_leg}$ and hypotenuse ${hyp}$ (scaled from a Pythagorean triple). In quadrant {quad_roman}, ${other_name}\\theta = {other_frac}$, so ${hyp}{other_name}\\theta = {answer}$."),
        format!("Pythagoras gives leg {other_leg}; the quadrant fixes the sign {}.", if other_sign > 0 { "+" } else { "−" }),
        vec![
            mt((-answer) as f64, "wrong quadrant sign", format!("In quadrant {quad_roman}, ${other_name}\\theta$ is {}, not the opposite sign.", if other_sign > 0 { "positive" } else { "negative" })),
            mt((known_sign * known_leg) as f64, "used the given leg", format!("${known_frac}$ is the {} ratio; you need the other leg ${other_leg}$ from the Pythagorean triple.", if know_sin { "sine" } else { "cosine" })),
            mt((sin_leg + cos_leg) as f64, "added the legs", "The legs of a right triangle add linearly only for the perimeter; the missing ratio uses the other leg, not a sum."),
        ],
        ("Reference triangle + ASTC", "sin²θ + cos²θ = 1; quadrant determines sign"))
}

fn g_trig_equation_count(rng: &mut Rng, level: u8) -> Task {
    let k = rng.int(1, if level >= 3 { 4 } else { 3 });
    struct Form {
        id: &'static str,
        expr: String,
        count: i64,
        sol: String,
        reason: String,
        wrong: Vec<(i64, String)>,
    }
    let forms = vec![
        Form { id: "sin-zero", expr: format!("\\sin({}\\theta) = 0", if k == 1 { String::new() } else { k.to_string() }), count: 2 * k,
            sol: format!("$\\sin u = 0$ at $u = 0°, 180°, 360°, \\ldots$. With $u = {}\\theta$ in $[0°, {}°)$, there are {} angles $\\theta$.", if k == 1 { String::new() } else { k.to_string() }, 360 * k, 2 * k),
            reason: format!("u = {}θ runs over {k} full turns, so sin u = 0 occurs {} times.", if k == 1 { String::new() } else { k.to_string() }, 2 * k),
            wrong: vec![(k, "That is only one zero per full turn of u — sine hits zero twice per turn, so double it.".into()), (2 * k - 1, "Do not drop a zero at the boundary; count both u = 0° and u = 180° in each turn.".into())] },
        Form { id: "cos-zero", expr: format!("\\cos({}\\theta) = 0", if k == 1 { String::new() } else { k.to_string() }), count: 2 * k,
            sol: format!("$\\cos u = 0$ at $u = 90°, 270°, 450°, \\ldots$. In $[0°, {}°)$ there are {} such $u$, hence {} values of $\\theta$.", 360 * k, 2 * k, 2 * k),
            reason: format!("Each full turn has two cosine zeros, giving {}.", 2 * k),
            wrong: vec![(k, "Each full turn has two zeros of cosine (at 90° and 270°), not one.".into()), (2 * k + 1, "Do not add extra zeros outside the half-open interval [0°, 360°).".into())] },
        Form { id: "sin-half", expr: "\\sin\\theta = \\tfrac{1}{2}".into(), count: 2,
            sol: "The reference angle is 30°. Sine is positive in quadrants I and II, giving θ = 30° and 150°: 2 solutions.".into(),
            reason: "sin θ = 1/2 has reference angle 30°, with solutions 30° and 150° in [0°, 360°).".into(),
            wrong: vec![(1, "Sine is positive in two quadrants (I and II), so 30° and 150° both solve sin θ = 1/2.".into()), (4, "Only two quadrants make sine positive; 210° and 330° make sine −1/2.".into())] },
        Form { id: "cos-neg-half", expr: "\\cos\\theta = -\\tfrac{1}{2}".into(), count: 2,
            sol: "The reference angle is 60°. Cosine is negative in quadrants II and III, giving θ = 120° and 240°: 2 solutions.".into(),
            reason: "cos θ = −1/2 has reference angle 60° in quadrants II and III (120°, 240°).".into(),
            wrong: vec![(1, "Cosine is negative in two quadrants (II and III), so both 120° and 240° work.".into()), (4, "Only two quadrants make cosine negative; the other two give +1/2.".into())] },
        Form { id: "tan-one", expr: "\\tan\\theta = 1".into(), count: 2,
            sol: "tan θ = 1 at θ = 45° and, one period later, 225°: 2 solutions in [0°, 360°).".into(),
            reason: "tan θ = 1 has period 180°, so 45° and 225° both lie in [0°, 360°).".into(),
            wrong: vec![(1, "Tangent has period 180°, not 360°; 45° and 225° are two solutions in [0°, 360°).".into()), (4, "tan θ = -1 would give the other two quadrants; tan θ = 1 has only 2 solutions per full turn.".into())] },
        Form { id: "sin-sq-quarter", expr: "\\sin^2\\theta = \\tfrac{1}{4}".into(), count: 4,
            sol: "Take both square roots: sin θ = ±1/2. Each sign gives two angles (30°, 150° and 210°, 330°): 4 solutions.".into(),
            reason: "sin²θ = 1/4 means sin θ = 1/2 or −1/2, giving four reference angles.".into(),
            wrong: vec![(2, "You only solved sin θ = 1/2; sin θ = −1/2 adds two more solutions (210°, 330°).".into()), (3, "Both signs ±1/2 contribute two angles each, giving 4 total.".into())] },
        Form { id: "cos-double", expr: "2\\cos^2\\theta - 1 = 0".into(), count: 4,
            sol: "2cos²θ − 1 = cos(2θ) = 0. Over [0°, 360°), 2θ runs over [0°, 720°), where cos(2θ) = 0 four times, giving 45°, 135°, 225°, 315°: 4 solutions.".into(),
            reason: "cos(2θ) = 0 doubles the number of zeros in a full turn: 4 solutions.".into(),
            wrong: vec![(2, "cos(2θ) has twice the frequency of cos θ, so it completes two cycles in [0°, 360°) and hits zero 4 times.".into()), (8, "In one full turn of θ, 2θ makes only two full turns, so 2·2 = 4 zeros.".into())] },
    ];
    let target = if level >= 3 && rng.chance(0.5) {
        *pick(
            rng,
            &["cos-double", "sin-sq-quarter", "sin-zero", "cos-zero"],
        )
    } else {
        *pick(
            rng,
            &[
                "sin-half",
                "cos-neg-half",
                "tan-one",
                "sin-zero",
                "cos-zero",
                "sin-sq-quarter",
            ],
        )
    };
    let chosen = forms.into_iter().find(|f| f.id == target).unwrap_or(Form {
        id: "sin-half",
        expr: "\\sin\\theta = \\tfrac{1}{2}".into(),
        count: 2,
        sol: String::new(),
        reason: String::new(),
        wrong: vec![],
    });
    let raw: Vec<RawMistake> = chosen
        .wrong
        .iter()
        .map(|(v, r)| mt(*v as f64, "typical count slip", r.clone()))
        .collect();
    num_task(
        "trig",
        None,
        "trig-equation-count",
        "Counting trig equation solutions",
        format!(
            "How many solutions does ${}$ have for $0° \\le \\theta < 360°$?",
            chosen.expr
        ),
        chosen.count as f64,
        Some(chosen.count.to_string()),
        1e-6,
        vec![
            "Solve the basic equation first, then account for the frequency / sign / interval."
                .into(),
            chosen.sol.clone(),
        ],
        format!(
            "{} Therefore there are ${}$ solutions.",
            chosen.sol, chosen.count
        ),
        chosen.reason,
        raw,
        (
            "Trig equations",
            "Check frequency and signs before counting in [0°, 360°)",
        ),
    )
}

fn g_trig_identity_choice(rng: &mut Rng, _level: u8) -> Task {
    struct Tpl {
        prompt: &'static str,
        correct: &'static str,
        correct_reason: &'static str,
        wrong: [(&'static str, &'static str); 3],
        solution: &'static str,
    }
    let templates = [
        Tpl { prompt: "Which expression is identically equal to $\\frac{1 - \\cos 2\\theta}{2}$?", correct: "$\\sin^2\\theta$",
            correct_reason: "$\\cos 2\\theta = 1 - 2\\sin^2\\theta$, so $\\frac{1-\\cos 2\\theta}{2} = \\sin^2\\theta$.",
            wrong: [("$\\cos^2\\theta$", "That equals $\\frac{1+\\cos 2\\theta}{2}$ — the sign of cos 2θ is wrong."), ("$\\tan^2\\theta$", "Tangent is sine over cosine; this expression is a square of sine."), ("$1$", "The expression varies with θ; sin²θ ranges from 0 to 1.")],
            solution: "Use $\\cos 2\\theta = 1 - 2\\sin^2\\theta$; rearranging gives $\\sin^2\\theta = \\frac{1 - \\cos 2\\theta}{2}$." },
        Tpl { prompt: "Which expression is identically equal to $2\\sin\\theta\\cos\\theta$?", correct: "$\\sin 2\\theta$",
            correct_reason: "The double-angle identity is $\\sin 2\\theta = 2\\sin\\theta\\cos\\theta$.",
            wrong: [("$\\sin^2\\theta$", "Squaring sine is not the double-angle identity; 2 sinθ cosθ is sin 2θ."), ("$\\cos 2\\theta$", "$\\cos 2\\theta = \\cos^2\\theta - \\sin^2\\theta$, not twice the product."), ("$\\tan 2\\theta$", "tan 2θ is a quotient of sine and cosine, not 2 sinθ cosθ.")],
            solution: "$\\sin(2\\theta) = \\sin(\\theta + \\theta) = \\sin\\theta\\cos\\theta + \\cos\\theta\\sin\\theta = 2\\sin\\theta\\cos\\theta$." },
        Tpl { prompt: "Which expression is identically equal to $\\cos^2\\theta - \\sin^2\\theta$?", correct: "$\\cos 2\\theta$",
            correct_reason: "$\\cos 2\\theta = \\cos^2\\theta - \\sin^2\\theta$ — the cosine double-angle identity.",
            wrong: [("$\\sin 2\\theta$", "sin 2θ is 2 sinθ cosθ; the difference of squares is cos 2θ."), ("$1$", "cos²θ − sin²θ varies with θ; it equals 1 only when θ is a multiple of 180°."), ("$\\cos^2\\theta$", "You dropped the −sin²θ term; the full double-angle is cos²θ − sin²θ.")],
            solution: "$\\cos(2\\theta) = \\cos^2\\theta - \\sin^2\\theta$." },
        Tpl { prompt: "Which expression is identically equal to $1 + \\tan^2\\theta$ (where cos θ ≠ 0)?", correct: "$\\sec^2\\theta$",
            correct_reason: "Divide $\\sin^2\\theta + \\cos^2\\theta = 1$ by $\\cos^2\\theta$: $\\tan^2\\theta + 1 = \\sec^2\\theta$.",
            wrong: [("$\\csc^2\\theta$", "csc²θ = 1 + cot²θ, not 1 + tan²θ."), ("$\\cot^2\\theta$", "cot θ is 1/tan θ; adding 1 to tan²θ gives sec²θ."), ("$0$", "1 + tan²θ is at least 1, never 0.")],
            solution: "Divide the Pythagorean identity by $\\cos^2\\theta$: $\\tan^2\\theta + 1 = \\sec^2\\theta$." },
        Tpl { prompt: "Which expression is identically equal to $\\sin\\left(\\frac{\\pi}{2} - \\theta\\right)$?", correct: "$\\cos\\theta$",
            correct_reason: "Sine and cosine are cofunctions: $\\sin(\\frac{\\pi}{2}-\\theta)=\\cos\\theta$.",
            wrong: [("$-\\cos\\theta$", "The cofunction identity has a plus sign: sin(90° − θ) = cos θ."), ("$\\sin\\theta$", "sin(90° − θ) is the cosine of θ, not sine; test θ = 0°: sin 90° = 1 = cos 0°."), ("$-\\sin\\theta$", "Plugging θ = 0° gives sin 90° = 1, while −sin 0° = 0.")],
            solution: "Use $\\sin(A-B)=\\sin A\\cos B-\\cos A\\sin B$ with $A=90°, B=\\theta$: $1\\cdot\\cos\\theta - 0 = \\cos\\theta$." },
        Tpl { prompt: "Which expression is identically equal to $\\sec^2\\theta - \\tan^2\\theta$?", correct: "$1$",
            correct_reason: "Divide $\\sin^2\\theta+\\cos^2\\theta=1$ by $\\cos^2\\theta$: $\\tan^2\\theta+1=\\sec^2\\theta$, so the difference is 1.",
            wrong: [("$0$", "sec²θ − tan²θ is not zero; check θ = 0°: 1 − 0 = 1."), ("$\\cos^2\\theta$", "That is the result of a different rearrangement; sec²θ − tan²θ is the constant 1."), ("$\\sin^2\\theta$", "Test θ = 0°: sec²0 − tan²0 = 1, not sin²0 = 0.")],
            solution: "$\\sec^2\\theta - \\tan^2\\theta = \\frac{1}{\\cos^2\\theta} - \\frac{\\sin^2\\theta}{\\cos^2\\theta} = \\frac{1-\\sin^2\\theta}{\\cos^2\\theta} = 1$." },
        Tpl { prompt: "Which expression is identically equal to $\\cos 2\\theta + 2\\sin^2\\theta$?", correct: "$1$",
            correct_reason: "$\\cos 2\\theta = 1 - 2\\sin^2\\theta$, and adding $2\\sin^2\\theta$ leaves 1.",
            wrong: [("$\\cos^2\\theta$", "Use cos 2θ = 1 − 2sin²θ; the 2sin²θ terms cancel completely."), ("$2\\cos^2\\theta$", "Check θ = 0°: cos 0° + 0 = 1, not 2."), ("$\\sin 2\\theta$", "This expression is identically 1, while sin 2θ varies with θ.")],
            solution: "$\\cos 2\\theta + 2\\sin^2\\theta = (1-2\\sin^2\\theta)+2\\sin^2\\theta = 1$." },
    ];
    let t = &templates[(rng.next_u64() as usize) % templates.len()];
    let mut wrongs: Vec<(String, String)> = t
        .wrong
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    rng.shuffle(&mut wrongs);
    choice_task("trig", None, "trig-identity-choice", "Trig identity recognition",
        t.prompt.into(), t.correct.into(), t.correct_reason.into(), wrongs, rng,
        vec![
            "Try a special angle such as θ = 0° or 30° to eliminate wrong options, then confirm with an identity.".into(),
            "Rewrite everything with sine and cosine if you are unsure.".into(),
        ],
        t.solution.into(), t.correct_reason.into(),
        ("Core trig identities", "double-angle, Pythagorean & cofunction identities"))
}

fn g_trig_law_cosines(rng: &mut Rng, level: u8) -> Task {
    let angle = pick_i(rng, &[60, 90, 120]);
    let lim = if level >= 3 { 12 } else { 9 };
    let a = rng.int(3, lim);
    let b = rng.int(3, lim);
    let cos_c = if angle == 60 {
        0.5
    } else if angle == 90 {
        0.0
    } else {
        -0.5
    };
    let answer = (a * a + b * b) as f64 - 2.0 * a as f64 * b as f64 * cos_c;
    let wrong_sign = (a * a + b * b) as f64 + 2.0 * a as f64 * b as f64 * cos_c;
    let no_angle = (a * a + b * b) as f64;
    let collinear = ((a + b) * (a + b)) as f64;
    let cos_tex = if angle == 60 {
        "\\tfrac12"
    } else if angle == 90 {
        "0"
    } else {
        "-\\tfrac12"
    };
    num_task("trig", None, "trig-law-cosines", "Law of cosines",
        format!("In a triangle, sides $a = {a}$ and $b = {b}$ meet at angle $C = {angle}°$. Find the square of the opposite side, $c^2$."),
        answer, Some(fmt_num(answer)), 1e-6,
        vec![
            "Law of cosines: $c^2 = a^2 + b^2 - 2ab\\cos C$.".into(),
            format!("Here $\\cos {angle}° = {cos_tex}$, so substitute $a={a}$, $b={b}$."),
        ],
        format!("$c^2 = {a}^2 + {b}^2 - 2({a})({b})\\cos {angle}° = {} + {} - {}({cos_tex}) = {}$.", a * a, b * b, 2 * a * b, fmt_num(answer)),
        format!("c² = a² + b² − 2ab cos C = {}.", fmt_num(answer)),
        vec![
            mt(wrong_sign, "wrong sign on the cosine term", format!("The law of cosines subtracts $2ab\\cos C$. With $\\cos {angle}° = {cos_tex}$, the sign matters.")),
            mt(no_angle, "ignored the included angle", format!("$a^2+b^2$ is only correct for a right angle (C = 90°); here C = {angle}°.")),
            mt(collinear, "treated the sides as collinear", format!("$(a+b)^2$ would make C = 180°; the actual angle is {angle}°.")),
        ],
        ("Law of cosines", "c² = a² + b² − 2ab cos C"))
}

fn g_trig_special_value(rng: &mut Rng, _level: u8) -> Task {
    let which = if rng.chance(0.5) { "sin" } else { "cos" };
    let degrees = if which == "sin" {
        pick_i(rng, &[30, 90, 150, 210, 270, 330])
    } else {
        pick_i(rng, &[60, 120, 180, 240, 300, 360])
    };
    let rad = (degrees as f64).to_radians();
    let answer = if which == "sin" {
        (2.0 * rad.sin()).round() as i64
    } else {
        (2.0 * rad.cos()).round() as i64
    };
    let other = if which == "sin" {
        (2.0 * rad.cos()).round() as i64
    } else {
        (2.0 * rad.sin()).round() as i64
    };
    let other_name = if which == "sin" { "cos" } else { "sin" };
    num_task("trig", None, "trig-special-value", "Unit-circle special values",
        format!("Evaluate $2\\{which}({degrees}°)$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Locate the angle on the unit circle and recall the exact value of sine (y-coordinate) or cosine (x-coordinate).".into(),
            format!("At {degrees}°, $\\{which}({degrees}°)$ is one of $0, \\pm\\tfrac12, \\pm 1$."),
        ],
        format!("On the unit circle, the angle {degrees}° has coordinates $(\\cos {degrees}°, \\sin {degrees}°)$. Thus $2\\{which}({degrees}°) = {answer}$."),
        format!("2 {which}({degrees}°) = {answer}."),
        vec![
            mt((-answer) as f64, "wrong quadrant sign", format!("Check the quadrant of {degrees}°: the {}-coordinate has sign {}.", if which == "sin" { "y" } else { "x" }, if answer > 0 { "+" } else { "−" })),
            mt(other as f64, format!("computed {other_name} instead"), format!("You found $2\\{other_name}({degrees}°) = {other}$; the question asks for $2\\{which}({degrees}°)$.")),
            mt(0.0, "used the wrong axis", format!("The requested trig function is not zero at {degrees}°.")),
        ],
        ("Unit circle", "point = (cos θ, sin θ)"))
}

// ── Complex numbers ─────────────────────────────────────────────────────────
fn cx_str(a: i64, b: i64) -> String {
    if b == 0 {
        format!("{a}")
    } else if a == 0 {
        if b == 1 {
            "i".into()
        } else if b == -1 {
            "-i".into()
        } else {
            format!("{b}i")
        }
    } else {
        format!(
            "{a}{}i",
            if b < 0 {
                format!(" - {}", -b)
            } else {
                format!(" + {b}")
            }
        )
    }
}

fn g_cx_quotient(rng: &mut Rng, _level: u8) -> Task {
    let which_real = rng.chance(0.5);
    let mut a = 3;
    let mut b = 1;
    let mut c = 2;
    let mut d = 1;
    let mut den = 5;
    let mut real_num = 7;
    let mut imag_num = -1;
    for attempt in 0..80 {
        a = nz(rng, -4, 4);
        b = nz(rng, -4, 4);
        c = nz(rng, -4, 4);
        d = nz(rng, -4, 4);
        if c * c == d * d {
            continue;
        }
        den = c * c + d * d;
        real_num = a * c + b * d;
        imag_num = b * c - a * d;
        if attempt < 60 {
            let target = if which_real { real_num } else { imag_num };
            if target % den != 0 {
                continue;
            }
        }
        break;
    }
    if den == 0 || c * c == d * d {
        a = 3;
        b = 1;
        c = 2;
        d = 1;
        den = 5;
        real_num = 7;
        imag_num = -1;
    }
    let chosen_num = if which_real { real_num } else { imag_num };
    let (rn, rd) = frac_reduce(chosen_num, den);
    let ans = frac_num(rn, rd);
    let which = if which_real { "real" } else { "imaginary" };
    let wrong_num = if which_real {
        a * c - b * d
    } else {
        a * d + b * c
    };
    let (wn, wd) = frac_reduce(wrong_num, den);
    let wrong_den_num = if which_real { real_num } else { imag_num };
    let (wdn, wdd) = frac_reduce(wrong_den_num, c * c - d * d);
    let other_num = if which_real { imag_num } else { real_num };
    let (on, od) = frac_reduce(other_num, den);
    num_task("complex", None, "cx-quotient", "Complex division",
        format!("Let $z = {}$ and $w = {}$. What is the {which} part of $\\frac{{z}}{{w}}$?", cx_str(a, b), cx_str(c, d)),
        ans, Some(frac_display(rn, rd)), 1e-6,
        vec![
            "Multiply numerator and denominator by the conjugate $w^* = c - di$ to make the denominator real.".into(),
            format!("The denominator becomes $|w|^2 = {c}^2 + {d}^2 = {den}$; expand $({a} + {b}i)({c} - {d}i)$."),
        ],
        format!("$\\frac{{z}}{{w}} = \\frac{{({a} + {b}i)({c} - {d}i)}}{{{c}^2 + {d}^2}} = \\frac{{{real_num} + {imag_num}i}}{{{den}}} = {} + {}i$. The {which} part is ${}$.", frac_tex(real_num, den), frac_tex(imag_num, den), frac_tex(rn, rd)),
        format!("Multiply by the conjugate: z/w = ({real_num} + {imag_num}i)/{den}."),
        vec![
            mt(frac_num(wn, wd), "wrong sign in the conjugate product", format!("Use $w^* = {c} - {d}i$ in the numerator: the {} is {}.", if which_real { "real part is ac + bd" } else { "imaginary part is bc − ad" }, frac_tex(wn, wd))),
            mt(frac_num(wdn, wdd), "used c² − d² as the denominator", format!("$|w|^2 = c^2 + d^2 = {den}$, not $c^2-d^2$.")),
            mt(frac_num(on, od), format!("gave the {}", if which_real { "imaginary" } else { "real" }), format!("Check which component the question asks for: z/w = {} {} {}i.", frac_tex(real_num, den), if imag_num < 0 { "-" } else { "+" }, format!("{}/{}", imag_num.abs(), den))),
        ],
        ("Complex quotient", "(a+bi)/(c+di) = ((a+bi)(c−di))/(c²+d²)"))
}

fn g_cx_polar_power(rng: &mut Rng, level: u8) -> Task {
    let a = pick_i(rng, &[1, -1]);
    let b = pick_i(rng, &[1, -1]);
    let n = if level >= 3 {
        rng.int(6, 12)
    } else {
        rng.int(3, 8)
    };
    let mut re = 1i64;
    let mut im = 0i64;
    for _ in 0..n {
        let nr = re * a - im * b;
        im = re * b + im * a;
        re = nr;
    }
    let which_real = rng.chance(0.5);
    let answer = if which_real { re } else { im };
    let mut cre = 1i64;
    let mut cim = 0i64;
    for _ in 0..n {
        let nr = cre * a - cim * (-b);
        cim = cre * (-b) + cim * a;
        cre = nr;
    }
    let conj_val = if which_real { cre } else { cim };
    let next_val = if which_real {
        re * a - im * b
    } else {
        re * b + im * a
    };
    let other = if which_real { im } else { re };
    let which = if which_real { "real" } else { "imaginary" };
    let arg = if a > 0 {
        if b > 0 {
            "45°"
        } else {
            "-45°"
        }
    } else if b > 0 {
        "135°"
    } else {
        "-135°"
    };
    num_task("complex", None, "cx-polar-power", "Power of a complex number",
        format!("Find the {which} part of $({})^{{{n}}}$.", cx_str(a, b)),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            format!("Write $z = a + bi$ in polar form: $|z| = \\sqrt2$ and $\\arg z = {arg}$."),
            "Apply De Moivre: $(r e^{i\\theta})^n = r^n e^{in\\theta}$, then convert back to rectangular form — or multiply repeatedly and track exact integers.".into(),
        ],
        format!("Here $z = {} = \\sqrt2\\,e^{{i\\theta}}$ with $\\arg z = {arg}$. De Moivre gives $z^{{{n}}} = 2^{{{n}/2}} e^{{i {n}\\theta}}$. Expanding exactly: $({})^{{{n}}} = {}$, so the {which} part is $${answer}$.", cx_str(a, b), cx_str(a, b), cx_str(re, im)),
        format!("Multiply repeatedly (or use De Moivre): ({})^{n} = {}.", cx_str(a, b), cx_str(re, im)),
        vec![
            mt(conj_val as f64, "used the conjugate angle", format!("Flipping the sign of the imaginary part conjugates the angle; here $({})^{{{n}}}$ has {which} part ${answer}$.", cx_str(a, b))),
            mt(next_val as f64, "one extra factor of z", format!("You computed $z^{{{}}}$ instead of $z^{{{n}}}$; apply the power exactly {n} times.", n + 1)),
            mt(other as f64, format!("gave the {}", if which_real { "imaginary" } else { "real" }), format!("The full power is ${}$; report the {which} component requested.", cx_str(re, im))),
        ],
        ("De Moivre", "(cos θ + i sin θ)ⁿ = cos nθ + i sin nθ"))
}

fn g_cx_roots_unity(rng: &mut Rng, level: u8) -> Task {
    let n = if level >= 3 {
        rng.int(6, 14)
    } else {
        rng.int(5, 10)
    };
    let even = n % 2 == 0;
    let answer = if even { n - 2 } else { n - 1 };
    let real_roots = if even { 2 } else { 1 };
    let wrong_assume = if even { n - 1 } else { n - 2 };
    num_task("complex", None, "cx-roots-unity", "Non-real roots of unity",
        format!("How many solutions of $z^{{{n}}} = 1$ are non-real complex numbers?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "The $n$th roots of unity are $n$ equally spaced points on the unit circle — the vertices of a regular $n$-gon.".into(),
            format!("One root is $z=1$. The root $z=-1$ also lies on the circle only when $n$ is even: $(-1)^{{{n}}} = {}$.", if even { 1 } else { -1 }),
        ],
        format!("The equation $z^{{{n}}}=1$ has the {n} roots $e^{{2\\pi i k/{n}}}$ for $k=0,\\ldots,{}$ on the unit circle. The real ones are $z=1$ and, since $n={n}$ is {}, {}. Thus {n} − {real_roots} = {answer} roots are non-real.", n - 1, if even { "even" } else { "odd" }, if even { "also z = −1" } else { "no z = −1" }),
        format!("{n} roots total minus {real_roots} real root{} (1{}) = {answer}.", if even { "s" } else { "" }, if even { " and −1" } else { "" }),
        vec![
            mt(n as f64, "counted all roots", format!("The roots of unity include real roots ($z=1${}); subtract {real_roots}.", if even { " and $z=-1$" } else { "" })),
            mt(wrong_assume as f64, "forgot z = −1 is real when n is even", format!("Since {n} is {}, $-1$ is {}; count carefully.", if even { "even" } else { "odd" }, if even { "also a solution" } else { "not a solution" })),
            mt((n / 2).max(1) as f64, "counted only the upper half-plane", "Every non-real root on the upper half has a conjugate partner below the real axis — count the full circle."),
        ],
        ("Roots of unity", "zⁿ = 1 has n roots on the unit circle; real roots are ±1 when n is even, only 1 when odd"))
}

fn g_cx_argument(rng: &mut Rng, level: u8) -> Task {
    let angle = pick_i(rng, &[45, 90, 135, 180, 225, 270, 315]);
    let unit = match angle {
        45 => [1, 1],
        90 => [0, 1],
        135 => [-1, 1],
        180 => [-1, 0],
        225 => [-1, -1],
        270 => [0, -1],
        _ => [1, -1],
    };
    let k = rng.int(1, if level >= 3 { 5 } else { 4 });
    let a = unit[0] * k;
    let b = unit[1] * k;
    let reflected = (360 - angle) % 360;
    let opposite = (angle + 180) % 360;
    let principal = if angle > 180 { angle - 360 } else { angle };
    num_task("complex", None, "cx-argument", "Argument of a complex number",
        format!("Find the argument of $z = {}$ in degrees, with $0° \\le \\arg z < 360°$.", cx_str(a, b)),
        angle as f64, Some(format!("{angle}°")), 1e-6,
        vec![
            "Plot the point $(a, b)$ in the complex plane and identify its quadrant.".into(),
            "The reference angle is $45°$ (or the point lies on an axis); adjust for the quadrant using $0° \\le \\arg z < 360°$.".into(),
        ],
        format!("The point $({a}, {b})$ lies at angle {angle}° from the positive real axis, so $\\arg z = {angle}°$."),
        format!("Plotting ({a}, {b}) gives angle {angle}°."),
        vec![
            mt(reflected as f64, "reflected across the real axis", format!("Reflecting the point changes the sign of the imaginary part; $({a}, {b})$ is at {angle}°, not {reflected}°.")),
            mt(opposite as f64, "pointed the opposite direction", "Adding 180° rotates to the opposite ray; check the quadrant of the given point."),
            mt(principal as f64, "used the principal negative angle", "The question asks for an angle in [0°, 360°), so add 360° to negative principal arguments."),
        ],
        ("Argument", "arg(a+bi) = atan2(b, a) in [0°, 360°)"))
}

fn g_aux_complex_roots_unity(rng: &mut Rng, _level: u8) -> Task {
    let n = rng.int(5, 12);
    let real_roots = if n % 2 == 0 { 2 } else { 1 };
    let ans = n - real_roots;
    num_task("complex", None, "aux-complex-roots-unity", "Roots of unity",
        format!("How many distinct solutions of $z^{{{n}}}=1$ are **not** real?"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            format!("The {n} roots are equally spaced on the unit circle: $e^{{2\\pi ik/{n}}}$ for $k=0,1,\\ldots,{}$.", n - 1),
            "Which roots lie on the real axis? z=1 always; z=−1 only when n is even.".into(),
            if n % 2 == 0 { format!("Both 1 and −1 are roots ({n} is even), so subtract 2.") } else { format!("Only 1 is real ({n} is odd), so subtract 1.") },
        ],
        format!("The solutions of $z^{{{n}}}=1$ are the {n} equally spaced roots $e^{{2\\pi ik/{n}}}$. The real roots are $z=1$ always{} . Hence the number of non-real roots is ${n}-{real_roots}={ans}$.", if n % 2 == 0 { format!(", plus $z=-1$ because $n$ is even") } else { "; when $n$ is odd, $z=-1$ is not an $n$-th root".into() }),
        "Roots of unity form a regular n-gon on the unit circle; real roots depend on parity of n.".into(),
        vec![
            mt(n as f64, "Counted all roots", format!("All {n} roots include the real one(s); exclude the {real_roots} real root(s).")),
            mt((n - 1) as f64, "Assumed −1 is always a root", format!("−1 is an n-th root only when n is even. Here n={n} is {}.", if n % 2 == 0 { "even, so both ±1 are real (subtract 2)." } else { "odd, so only 1 is real (subtract 1)." })),
            mt(((n - 1) / 2) as f64, "Halved the count", "All non-real roots occur in conjugate pairs, but the question asks how many roots, not pairs."),
        ],
        ("Roots of unity", "n roots on unit circle; real roots 1 (n odd) or 2 (n even)"))
}

fn g_aux_complex_modulus(rng: &mut Rng, _level: u8) -> Task {
    let mut a = 0i64;
    let mut b = 0i64;
    let mut c = 0i64;
    let mut d = 0i64;
    while a == 0 && b == 0 {
        a = rng.int(-4, 4);
        b = rng.int(-4, 4);
    }
    while c == 0 && d == 0 {
        c = rng.int(-4, 4);
        d = rng.int(-4, 4);
    }
    let z2 = a * a + b * b;
    let w2 = c * c + d * d;
    let ans = z2 * w2;
    num_task("complex", None, "aux-complex-modulus", "Modulus of a product",
        format!("For $z={}$ and $w={}$, find $|zw|^2$.", cx_str(a, b), cx_str(c, d)),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "Use the multiplicative property of modulus: $|zw|=|z||w|$.".into(),
            "Therefore $|zw|^2=|z|^2|w|^2=(a^2+b^2)(c^2+d^2)$.".into(),
            format!("Here $|z|^2={z2}$ and $|w|^2={w2}$."),
        ],
        format!("$|zw|^2=|z|^2|w|^2=(a^2+b^2)(c^2+d^2)$. Substituting $a={a}, b={b}, c={c}, d={d}$: $({}+{})({}+{})={z2}\\cdot{w2}={ans}$.", a * a, b * b, c * c, d * d),
        "Modulus is multiplicative — multiply lengths and rotate arguments, so squared moduli multiply too.".into(),
        vec![
            mt((z2 + w2) as f64, "Added the squared moduli", format!("$|zw|^2$ multiplies the squared moduli, not adds them: $|zw|^2=|z|^2|w|^2$. Multiply {z2} and {w2}.")),
            mt(((a + b) * (c + d)) as f64, "Multiplied coordinate sums", format!("Modulus squared is a²+b², not (a+b)². Compute a²+b²={z2} and c²+d²={w2}.")),
            mt(((a * c).pow(2) + (b * d).pow(2)) as f64, "Multiplied components separately", "Complex products mix real and imaginary parts; use the modulus property or multiply z and w then take modulus squared."),
        ],
        ("Modulus of product", "|zw|² = |z|² |w|² = (a²+b²)(c²+d²)"))
}

// ── Quaternions ─────────────────────────────────────────────────────────────
fn g_quat_pure_square(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 5 } else { 4 };
    let b = nz(rng, -lim, lim);
    let c = nz(rng, -lim, lim);
    let d = nz(rng, -lim, lim);
    let s = b * b + c * c + d * d;
    let answer = -s;
    let v_str = format!(
        "{b}i{}j{}k",
        if c < 0 {
            format!(" - {}", -c)
        } else {
            format!(" + {c}")
        },
        if d < 0 {
            format!(" - {}", -d)
        } else {
            format!(" + {d}")
        }
    );
    num_task("quaternion", None, "quat-pure-square", "Square of a pure quaternion",
        format!("Let $v = {v_str}$ be a pure quaternion. Compute $v^2$ (it is a real number)."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Square the vector part: the cross terms $ij+ji$, $ik+ki$, $jk+kj$ cancel by anti-commutativity.".into(),
            "Only the squares $i^2=j^2=k^2=-1$ survive, so $v^2 = -(b^2+c^2+d^2)$ for $v=bi+cj+dk$.".into(),
        ],
        format!("$v^2 = ({b}i + {c}j + {d}k)^2$. All cross terms cancel because $ij=-ji$ etc.; using $i^2=j^2=k^2=-1$ leaves $v^2 = -({b}^2 + {c}^2 + {d}^2) = -({} + {} + {}) = {answer}$.", b * b, c * c, d * d),
        format!("For a pure quaternion v, v² = −|v|² = {answer}."),
        vec![
            mt(s as f64, "forgot the minus sign", "Each basis quaternion squares to −1, so a pure quaternion squares to a negative real number."),
            mt(0.0, "assumed everything cancels", "The cross terms cancel, but the squares i², j², k² survive and are all −1."),
            mt((-b * b + c * c + d * d) as f64, "wrong sign on a component", "All three terms contribute with the same minus sign: −(b²+c²+d²)."),
        ],
        ("Pure quaternion square", "(bi+cj+dk)² = −(b²+c²+d²)"))
}

fn rotate_basis(axis: &str, deg: i64, vec: [i64; 3]) -> [i64; 3] {
    let rad = (deg as f64).to_radians();
    let c = rad.cos().round() as i64;
    let s = rad.sin().round() as i64;
    let [x, y, z] = vec;
    match axis {
        "i" => [x, c * y - s * z, s * y + c * z],
        "j" => [c * x + s * z, y, -s * x + c * z],
        _ => [c * x - s * y, s * x + c * y, z],
    }
}

fn signed_basis_name(v: [i64; 3]) -> String {
    let names = ["i", "j", "k"];
    for idx in 0..3 {
        if v[idx] != 0 {
            return format!("{}{}", if v[idx] < 0 { "-" } else { "" }, names[idx]);
        }
    }
    "0".into()
}

fn g_quat_rotation_action(rng: &mut Rng, _level: u8) -> Task {
    let axis = *pick(rng, &["i", "j", "k"]);
    let deg = pick_i(rng, &[90, 180, 270]);
    let vec_name = *pick(rng, &["i", "j", "k"]);
    let basis_vec = match vec_name {
        "i" => [1, 0, 0],
        "j" => [0, 1, 0],
        _ => [0, 0, 1],
    };
    let result = rotate_basis(axis, deg, basis_vec);
    let correct = signed_basis_name(result);
    let neg_correct = if let Some(stripped) = correct.strip_prefix('-') {
        stripped.to_string()
    } else {
        format!("-{correct}")
    };
    let pool = ["i", "-i", "j", "-j", "k", "-k"];
    let mut distractors = Vec::new();
    if pool.contains(&neg_correct.as_str()) && neg_correct != correct {
        distractors.push(neg_correct.clone());
    }
    let mut shuffled: Vec<&str> = pool
        .iter()
        .copied()
        .filter(|x| *x != correct && *x != neg_correct)
        .collect();
    rng.shuffle(&mut shuffled);
    for candidate in shuffled {
        if distractors.len() >= 3 {
            break;
        }
        distractors.push(candidate.to_string());
    }
    let wrongs: Vec<(String, String)> = distractors
        .iter()
        .map(|d| {
            let reason = if d == vec_name {
                format!("That is the starting vector {vec_name}; a {deg}° rotation about {axis} does not leave it fixed unless {vec_name} is parallel to {axis}.")
            } else if *d == neg_correct {
                "That has the opposite sign — check the right-hand rule orientation.".into()
            } else {
                format!("That is a different axis vector; rotate {vec_name} by {deg}° around {axis}.")
            };
            (format!("$\\mathbf{{{d}}}$"), reason)
        })
        .collect();
    let prompt = format!("The quaternion $q = \\cos {}° + \\mathbf{{{axis}}}\\sin {}°$ rotates 3D vectors by {deg}° about the $\\mathbf{{{axis}}}$-axis (right-hand rule). Where does the basis vector $\\mathbf{{{vec_name}}}$ go?", deg / 2, deg / 2);
    let correct_text = format!("$\\mathbf{{{correct}}}$");
    let correct_reason = format!("Rotating {vec_name} by {deg}° about the {axis}-axis (right-hand rule) sends it to {correct}.");
    choice_task("quaternion", None, "quat-rotation-action", "Quaternion rotation action",
        prompt, correct_text, correct_reason, wrongs, rng,
        vec![
            "A rotation about an axis leaves that axis fixed and rotates the plane perpendicular to it by the right-hand rule.".into(),
            format!("For {deg}° about {axis}: use the coordinate rotation matrix or curl the fingers of your right hand around {axis}."),
        ],
        format!("Using the right-hand rotation matrix for {deg}° about the {axis}-axis, $\\mathbf{{{vec_name}}} \\to \\mathbf{{{correct}}}$."),
        format!("{deg}° about {axis} sends {vec_name} to {correct}."),
        ("Quaternion rotation", "q v q* rotates v by θ about axis u"))
}

fn g_quat_basis_product(rng: &mut Rng, _level: u8) -> Task {
    let basis = ["i", "j", "k"];
    let left = *pick(rng, &basis);
    let mut right = *pick(rng, &basis);
    while right == left {
        right = *pick(rng, &basis);
    }
    let positive_order = |l: &str, r: &str| -> Option<&'static str> {
        match (l, r) {
            ("i", "j") => Some("k"),
            ("j", "k") => Some("i"),
            ("k", "i") => Some("j"),
            _ => None,
        }
    };
    let positive = positive_order(left, right).is_some();
    let result_axis = if positive {
        positive_order(left, right).unwrap()
    } else {
        positive_order(right, left).unwrap()
    };
    let correct = format!("{}{result_axis}", if positive { "" } else { "-" });
    let neg = format!("{}{result_axis}", if positive { "-" } else { "" });
    let pool = ["i", "-i", "j", "-j", "k", "-k"];
    let mut others: Vec<&str> = pool
        .iter()
        .copied()
        .filter(|x| *x != correct && *x != neg)
        .collect();
    rng.shuffle(&mut others);
    let mut wrongs = vec![(
        format!("$\\mathbf{{{neg}}}$"),
        "That has the opposite sign — order matters: ji = −ij, kj = −jk, ik = −ki.".into(),
    )];
    for x in others.into_iter().take(2) {
        wrongs.push((
            format!("$\\mathbf{{{x}}}$"),
            format!("Check the cyclic order i → j → k → i; {left}{right} gives the third basis unit, not {x}."),
        ));
    }
    let correct_text = format!("$\\mathbf{{{correct}}}$");
    let correct_reason = if positive {
        format!("Hamilton's rule: {left}{right} = {result_axis}.")
    } else {
        format!("Hamilton's rule: {right}{left} = {result_axis}, so {left}{right} = -{result_axis} by anti-commutativity.")
    };
    choice_task(
        "quaternion",
        None,
        "quat-basis-product",
        "Basis quaternion multiplication",
        format!("Compute the quaternion product $\\mathbf{{{left}}}\\cdot\\mathbf{{{right}}}$."),
        correct_text,
        correct_reason,
        wrongs,
        rng,
        vec![
            "Use i² = j² = k² = ijk = −1 and the cyclic rules ij = k, jk = i, ki = j.".into(),
            "Reversing the order flips the sign: ji = −k, kj = −i, ik = −j.".into(),
        ],
        format!(
            "The cyclic rule gives {left}{right} = {correct}; equivalently {right}{left} = {}{}.",
            result_axis,
            if positive {
                ""
            } else {
                " with the sign flipped"
            }
        ),
        format!("{left}{right} = {correct} from the cyclic multiplication table."),
        (
            "Quaternion basis",
            "ij=k, jk=i, ki=j; reverse order changes sign",
        ),
    )
}

fn g_aux_quat_rotation_angle(rng: &mut Rng, _level: u8) -> Task {
    let alpha = pick_i(rng, &[30, 45, 60, 75, 90, 120]);
    let ans = 2 * alpha;
    num_task("quaternion", None, "aux-quat-rotation-angle", "Quaternion half-angle",
        format!("Let $q=\\cos({alpha}°)+\\mathbf u\\sin({alpha}°)$ where $\\mathbf u$ is a unit axis. The map $v\\to qvq^*$ rotates 3D vectors by an angle of how many degrees?"),
        ans as f64, Some(ans.to_string()), 1e-6,
        vec![
            "A unit quaternion is written as $\\cos(\\theta/2)+u\\sin(\\theta/2)$ for rotation angle θ.".into(),
            format!("Here the quaternion angle is {alpha}°, which equals θ/2."),
            "Rotate by θ = 2 × (quaternion angle).".into(),
        ],
        format!("For a unit quaternion $q=\\cos\\alpha+u\\sin\\alpha$, the sandwich $qvq^*$ rotates vectors by $2\\alpha$ about axis $u$. With $\\alpha={alpha}°$, the rotation angle is $2\\cdot{alpha}°={ans}°$."),
        "The quaternion stores half the rotation angle; q and −q represent the same rotation (double cover).".into(),
        vec![
            mt(alpha as f64, "Forgot to double the angle", format!("The quaternion angle is the half-angle: rotation = 2·{alpha}°.")),
            mt((360 - ans) as f64, "Used the complementary angle", format!("The rotation angle is 2α={ans}°, not 360°−2α.")),
            mt((4 * alpha) as f64, "Quadrupled", "The formula has factor 2, not 4: rotation angle = 2α."),
        ],
        ("Quaternion rotation", "q = cos(θ/2) + u sin(θ/2) rotates by θ about u"))
}

// ── Geometry ────────────────────────────────────────────────────────────────
fn g_geo_centroid(rng: &mut Rng, _level: u8) -> Task {
    let mut cx;
    let mut cy;
    let mut ax;
    let mut ay;
    let mut bx;
    let mut by;
    let mut acx;
    let mut acy;
    let mut bcx;
    let mut bcy;
    let mut ccx;
    let mut ccy;
    loop {
        cx = rng.int(-4, 4);
        cy = rng.int(-4, 4);
        ax = rng.int(-4, 4);
        ay = rng.int(-4, 4);
        bx = rng.int(-4, 4);
        by = rng.int(-4, 4);
        acx = cx + ax;
        acy = cy + ay;
        bcx = cx + bx;
        bcy = cy + by;
        ccx = cx - ax - bx;
        ccy = cy - ay - by;
        if (bcx - acx) * (ccy - acy) - (bcy - acy) * (ccx - acx) != 0 {
            break;
        }
    }
    let which_x = rng.chance(0.5);
    let answer = if which_x { cx } else { cy };
    let which = if which_x { "x" } else { "y" };
    let sum = if which_x {
        acx + bcx + ccx
    } else {
        acy + bcy + ccy
    };
    let avg_two = if which_x {
        (acx + bcx) as f64 / 2.0
    } else {
        (acy + bcy) as f64 / 2.0
    };
    num_task("geometry", None, "geo-centroid", "Centroid of a triangle",
        format!("A triangle has vertices $A({acx}, {acy})$, $B({bcx}, {bcy})$ and $C({ccx}, {ccy})$. Find the {which}-coordinate of its centroid."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "The centroid is the average of the three vertices: $G = \\frac{A+B+C}{3}$.".into(),
            format!("Add the {which}-coordinates and divide by 3."),
        ],
        format!("$G_{{{which}}} = \\frac{{{sum}}}{{3}} = {answer}$."),
        format!("The centroid averages the three coordinates, giving {answer}."),
        vec![
            mt(sum as f64, "forgot to divide by 3", "The centroid is the average of all three vertices; divide the sum by 3."),
            mt(avg_two, "averaged only two vertices", "The centroid averages all three vertices, not just A and B — that would be the midpoint of side AB."),
            mt((-answer) as f64, "sign slip", format!("Re-add the three {which}-coordinates carefully and divide by 3.")),
        ],
        ("Centroid", "G = (A + B + C)/3"))
}

fn g_geo_inradius(rng: &mut Rng, level: u8) -> Task {
    let triples: [[i64; 4]; 7] = [
        [3, 4, 5, 1],
        [6, 8, 10, 2],
        [5, 12, 13, 2],
        [8, 15, 17, 3],
        [7, 24, 25, 3],
        [9, 40, 41, 4],
        [12, 16, 20, 4],
    ];
    let t = *pick(rng, &triples);
    let k = rng.int(1, if level >= 3 { 2 } else { 1 });
    let a = t[0] * k;
    let b = t[1] * k;
    let c = t[2] * k;
    let r = t[3] * k;
    let (leg1, leg2) = if rng.chance(0.5) { (a, b) } else { (b, a) };
    let semi = (a + b + c) / 2;
    num_task("geometry", None, "geo-inradius", "Inradius of a right triangle",
        format!("A right triangle has legs ${leg1}$ and ${leg2}$. Find the radius of its inscribed circle."),
        r as f64, Some(r.to_string()), 1e-6,
        vec![
            "For a right triangle, area = ½·legs = r·s, where s is the semiperimeter and r the inradius.".into(),
            format!("The hypotenuse is ${c}$; use $r = \\frac{{a+b-c}}{{2}}$."),
        ],
        format!("The hypotenuse is $\\sqrt{{{a}^2+{b}^2}}={c}$ (a Pythagorean triple). Semiperimeter $s = \\frac{{{a}+{b}+{c}}}{{2}} = {semi}$ and area $= \\tfrac12({a})({b}) = {}$ . Since area $= rs$, $r = \\frac{{{}}}{{{semi}}} = {r}$. Equivalently $r=\\frac{{a+b-c}}{{2}}={r}$.", a * b / 2, a * b / 2),
        format!("r = (a + b − c)/2 = {r}."),
        vec![
            mt((c as f64) / 2.0, "gave the circumradius", format!("${c}/2 = {}$ is the circumradius (half the hypotenuse); the inradius is $(a+b-c)/2 = {r}$.", c / 2)),
            mt((a + b - c) as f64, "forgot to divide by 2", "For a right triangle, r = (a + b − c)/2; divide by 2."),
            mt(semi as f64, "gave the semiperimeter", format!("The semiperimeter is {semi}; divide the area by it to get the inradius {r}.")),
        ],
        ("Right-triangle inradius", "r = (a + b − c)/2"))
}

fn g_geo_conic(rng: &mut Rng, level: u8) -> Task {
    let kind = if rng.chance(0.5) {
        "ellipse"
    } else {
        "hyperbola"
    };
    let lim_a = if level >= 3 { 9 } else { 7 };
    let lim_b = if level >= 3 { 8 } else { 6 };
    let mut a;
    let mut b;
    loop {
        a = rng.int(2, lim_a);
        b = rng.int(1, lim_b);
        if if kind == "ellipse" { a > b } else { a != b } {
            break;
        }
    }
    let answer = if kind == "ellipse" {
        a * a - b * b
    } else {
        a * a + b * b
    };
    let wrong = if kind == "ellipse" {
        a * a + b * b
    } else {
        a * a - b * b
    };
    let sign = if kind == "ellipse" { "+" } else { "-" };
    num_task("geometry", None, "geo-conic", "Conic focal distance",
        format!("For the {kind} $\\frac{{x^2}}{{{aa}}}{sign}\\frac{{y^2}}{{{bb}}} = 1$, find $c^2$, where $c$ is the distance from the centre to either focus.", aa = a * a, bb = b * b),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            if kind == "ellipse" { "For an ellipse, $a^2 = b^2 + c^2$, so $c^2 = a^2 - b^2$.".into() } else { "For a hyperbola, $c^2 = a^2 + b^2$ (the foci lie outside the vertices).".into() },
            format!("Here $a^2 = {}$ and $b^2 = {}$.", a * a, b * b),
        ],
        format!("Here $a^2 = {}$ and $b^2 = {}$. For a{kind}, $c^2 = a^2 {sign} b^2 = {answer}$.", a * a, b * b),
        format!("c² = a² {} b² = {answer}.", if kind == "ellipse" { "−" } else { "+" }),
        vec![
            mt(wrong as f64, "used the wrong conic relation", format!("For {}, the opposite sign applies to the other conic.", if kind == "ellipse" { "an ellipse c² = a² − b²" } else { "a hyperbola c² = a² + b²" })),
            mt((a - b) as f64, "used a − b instead of squares", format!("The relation involves squares: $a^2={}$ and $b^2={}$.", a * a, b * b)),
            mt((a * a) as f64, "forgot the b² term", "Both $a^2$ and $b^2$ enter the focal relation."),
        ],
        ("Conic focal relation", if kind == "ellipse" { "ellipse: c² = a² − b²" } else { "hyperbola: c² = a² + b²" }))
}

fn g_geo_line_distance(rng: &mut Rng, level: u8) -> Task {
    let triples: [[i64; 3]; 5] = [[3, 4, 5], [6, 8, 10], [5, 12, 13], [8, 15, 17], [7, 24, 25]];
    let t = *pick(rng, &triples);
    let (mut a, mut b, h) = (t[0], t[1], t[2]);
    if rng.chance(0.5) {
        std::mem::swap(&mut a, &mut b);
    }
    let x0 = rng.int(-5, 5);
    let y0 = rng.int(-5, 5);
    let d = rng.int(1, if level >= 3 { 6 } else { 4 }) * pick_i(rng, &[1, -1]);
    let c = -a * x0 - b * y0 + d * h;
    let answer = d.abs();
    let num = (a * x0 + b * y0 + c).abs();
    let line_str = format!(
        "{}{}{}{}= 0",
        if a == 1 {
            String::new()
        } else {
            format!("{a}")
        },
        if b < 0 { "x - " } else { "x + " },
        if b.abs() == 1 {
            String::new()
        } else {
            format!("{}", b.abs())
        },
        format!(
            "y{}",
            if c < 0 {
                format!(" - {}", -c)
            } else {
                format!(" + {c}")
            }
        )
    );
    num_task("geometry", None, "geo-line-distance", "Distance from a point to a line",
        format!("Find the distance from $P({x0}, {y0})$ to the line ${line_str}$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Distance from $(x_0,y_0)$ to $Ax+By+C=0$ is $\\frac{|Ax_0+By_0+C|}{\\sqrt{A^2+B^2}}$.".into(),
            format!("Here $A={a}$, $B={b}$, $C={c}$, and $\\sqrt{{A^2+B^2}}={h}$."),
        ],
        format!("$|A x_0 + B y_0 + C| = |{a}({x0}) + {b}({y0}) + ({c})| = {num}$, and $\\sqrt{{{a}^2+{b}^2}} = {h}$. Distance $= \\frac{{{num}}}{{{h}}} = {answer}$."),
        format!("|Ax₀+By₀+C|/√(A²+B²) = {answer}."),
        vec![
            mt(num as f64 / (a * a + b * b) as f64, "did not take the square root", format!("The denominator is $\\sqrt{{A^2+B^2}} = {h}$, not $A^2+B^2 = {}$.", a * a + b * b)),
            mt(num as f64, "forgot to divide by √(A²+B²)", format!("Divide the numerator by the norm of the normal vector, ${h}$.")),
            mt((a * x0 + b * y0).abs() as f64, "dropped the constant C", format!("Include $C={c}$ in $Ax_0+By_0+C$ before taking absolute value.")),
        ],
        ("Point–line distance", "d = |Ax₀ + By₀ + C| / √(A² + B²)"))
}

fn g_geo_parallelogram(rng: &mut Rng, level: u8) -> Task {
    let lim = if level >= 3 { 6 } else { 4 };
    let mut a;
    let mut b;
    let mut c;
    let mut d;
    loop {
        a = nz(rng, -lim, lim);
        b = nz(rng, -lim, lim);
        c = nz(rng, -lim, lim);
        d = nz(rng, -lim, lim);
        if a * d - b * c != 0 {
            break;
        }
    }
    let det = a * d - b * c;
    let answer = det.abs();
    let dot = a * c + b * d;
    num_task("geometry", None, "geo-parallelogram", "Area via determinant",
        format!("Find the area of the parallelogram spanned by vectors $\\mathbf{{u}} = ({a}, {b})$ and $\\mathbf{{v}} = ({c}, {d})$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "The area is the absolute value of the 2×2 determinant $\\det\\begin{pmatrix} a & c \\\\ b & d \\end{pmatrix} = ad - bc$.".into(),
            format!("Compute $({a})({d}) - ({b})({c})$."),
        ],
        format!("$\\text{{Area}} = |ad - bc| = |({a})({d}) - ({b})({c})| = |{det}| = {answer}$."),
        format!("|det(u,v)| = |{det}| = {answer}."),
        vec![
            mt(dot as f64, "computed the dot product", format!("The dot product $ac+bd={dot}$ gives $|u||v|\\cos\\theta$; the area uses the cross determinant $ad-bc$.")),
            mt(det as f64, "forgot the absolute value", format!("Area is $|ad-bc|$; the determinant is {det}, so the area is {answer}.")),
            mt((a * c - b * d).abs() as f64, "used the wrong diagonal", "The determinant is $ad - bc$, multiplying the diagonal entries of the matrix with columns u and v."),
        ],
        ("Parallelogram area", "Area = |ad − bc| for u=(a,b), v=(c,d)"))
}

fn g_aux_geo_point_plane(rng: &mut Rng, _level: u8) -> Task {
    let normals: [[i64; 3]; 4] = [[2, -1, 2], [1, 2, 2], [2, 2, -1], [-2, 1, 2]];
    let n = *pick(rng, &normals);
    let (a, b, c) = (n[0], n[1], n[2]);
    let x0 = rng.int(-4, 4);
    let y0 = rng.int(-4, 4);
    let z0 = rng.int(-4, 4);
    let k = pick_i(rng, &[-3, -2, -1, 1, 2, 3]);
    let d = a * x0 + b * y0 + c * z0 - 3 * k;
    let answer = k.abs();
    let numerator = 3 * k;
    let plane_tex = format!(
        "{}{}{}{}{}",
        if a == 1 {
            String::new()
        } else if a == -1 {
            "-".into()
        } else {
            format!("{a}")
        },
        if b < 0 { " - " } else { " + " },
        if b.abs() == 1 {
            String::new()
        } else {
            format!("{}", b.abs())
        },
        "y",
        ""
    );
    // Build ax + by + cz explicitly to keep signs clear.
    let _ = plane_tex;
    let ax = if a == 1 {
        "x".to_string()
    } else if a == -1 {
        "-x".into()
    } else {
        format!("{a}x")
    };
    let by = if b == 1 {
        " + y".to_string()
    } else if b == -1 {
        " - y".into()
    } else if b < 0 {
        format!(" - {}y", -b)
    } else {
        format!(" + {b}y")
    };
    let cz = if c == 1 {
        " + z".to_string()
    } else if c == -1 {
        " - z".into()
    } else if c < 0 {
        format!(" - {}z", -c)
    } else {
        format!(" + {c}z")
    };
    let plane = format!("{ax}{by}{cz}");
    num_task("geometry", None, "aux-geo-point-plane", "Point-to-plane distance",
        format!("Find the distance from $P({x0}, {y0}, {z0})$ to the plane ${plane}={d}$."),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Distance from $(x_0,y_0,z_0)$ to $ax+by+cz=d$ is $\\frac{|ax_0+by_0+cz_0-d|}{\\sqrt{a^2+b^2+c^2}}$.".into(),
            format!("Numerator: $|({a})({x0})+({b})({y0})+({c})({z0})-({d})|$."),
            format!("The normal vector $({a},{b},{c})$ has length $\\sqrt{{{}+{}+{}}}=3$. Divide.", a * a, b * b, c * c),
        ],
        {
            let lc = a * x0 + b * y0 + c * z0;
            let absnum = numerator.abs();
            format!("The normal vector $({a},{b},{c})$ has length $\\sqrt{{{}+{}+{}}}=3$. Evaluating the left side at P gives $({a})({x0})+({b})({y0})+({c})({z0})={lc}$, so the numerator is $|{lc}-({d})|={absnum}$, and the distance is $\\frac{{{absnum}}}{{3}}={answer}$.", a * a, b * b, c * c)
        },
        "Point-to-plane distance is the absolute projection of a displacement vector onto the unit normal.".into(),
        vec![
            mt(numerator.abs() as f64, "Forgot to divide by the normal length", format!("You computed the numerator {}; divide by $|n|=3$.", numerator.abs())),
            mt((numerator.abs() as f64) / 9.0, "Used |n|² instead of |n|", "The denominator is $\\sqrt{a^2+b^2+c^2}=3$, not $a^2+b^2+c^2=9$."),
            mt(k as f64, "Sign dropped/added", "Distance is nonnegative: use the absolute value of the numerator."),
        ],
        ("Point–plane distance", "d = |ax₀ + by₀ + cz₀ − d| / |n|"))
}

// ── Graphs ──────────────────────────────────────────────────────────────────
fn g_graph_planar_bound(rng: &mut Rng, level: u8) -> Task {
    let v = rng.int(4, if level >= 3 { 16 } else { 11 });
    let mode_edges = rng.chance(0.5);
    let answer = if mode_edges { 3 * v - 6 } else { 2 * v - 4 };
    let prompt = if mode_edges {
        format!("What is the maximum number of edges in a simple connected planar graph with ${v}$ vertices ($V \\ge 3$)?")
    } else {
        format!("What is the maximum number of faces (including the outer face) in a simple connected planar graph with ${v}$ vertices ($V \\ge 3$)?")
    };
    num_task("graphs", None, "graph-planar-bound", "Planar graph edge bound",
        prompt, answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "In a simple planar graph with $V \\ge 3$, every face has at least 3 boundary edges, so $3F \\le 2E$. Combine with Euler: $V - E + F = 2$.".into(),
            if mode_edges { "This gives $E \\le 3V - 6$, achieved by a triangulation.".into() } else { "The bound $E \\le 3V - 6$ together with $F = E - V + 2$ gives $F \\le 2V - 4$.".into() },
        ],
        format!("From $3F \\le 2E$ and $V-E+F=2$: $E \\le 3V-6 = {}$. Hence $F = E-V+2 \\le (3V-6)-V+2 = 2V-4 = {}$. The requested maximum is ${answer}$.", 3 * v - 6, 2 * v - 4),
        if mode_edges { format!("E ≤ 3V − 6 = {answer}.") } else { format!("F ≤ 2V − 4 = {answer}.") },
        vec![
            mt(if mode_edges { (3 * v) as f64 } else { (2 * v) as f64 }, "forgot the −6 / −4 correction", "Euler’s formula and face-triple counting subtract constants: E ≤ 3V−6 and F ≤ 2V−4."),
            mt(if mode_edges { (3 * v - 5) as f64 } else { (2 * v - 3) as f64 }, "off by one", "Check the standard bounds: E ≤ 3V−6 and F ≤ 2V−4."),
            mt(if mode_edges { (2 * v - 4) as f64 } else { (3 * v - 6) as f64 }, "confused faces and edges bounds", "The edge bound is 3V−6 and the face bound is 2V−4; you swapped them."),
        ],
        ("Planar bounds", "E ≤ 3V − 6, F ≤ 2V − 4 (simple planar, V ≥ 3)"))
}

fn g_graph_platonic(rng: &mut Rng, level: u8) -> Task {
    let solids = [
        ("tetrahedron", 4i64, 6i64, 4i64),
        ("cube", 8, 12, 6),
        ("octahedron", 6, 12, 8),
        ("dodecahedron", 20, 30, 12),
        ("icosahedron", 12, 30, 20),
    ];
    let choices = if level >= 3 {
        &solids[..]
    } else {
        &solids[..4]
    };
    let s = *pick(rng, choices);
    let (name, v, e, f) = s;
    let mode = *pick(rng, &["F", "V", "E"]);
    let (answer, noun, n1, n2, noun1, noun2) = match mode {
        "F" => (f, "faces", v, e, "vertices", "edges"),
        "V" => (v, "vertices", e, f, "edges", "faces"),
        _ => (e, "edges", v, f, "vertices", "faces"),
    };
    let wrong_a = (e - v).abs() + if mode == "F" { 2 } else { 0 };
    let wrong_b = if mode == "F" { f + 2 } else { answer + 2 };
    let wrong_c = if mode == "V" { v * 2 } else { answer / 2 };
    let wrong_d = v + e + f;
    num_task("graphs", None, "graph-platonic", "Platonic solids & Euler",
        format!("A regular {name} has {n1} {noun1} and {n2} {noun2}. How many {noun} does it have?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Every Platonic solid is a connected planar graph, so $V - E + F = 2$.".into(),
            "Substitute the known values into $V - E + F = 2$ and solve for the missing quantity.".into(),
        ],
        format!("For the {name}, Euler’s formula gives $V - E + F = {v} - {e} + {f} = 2$, so the number of {noun} is ${answer}$."),
        format!("{name}: V = {v}, E = {e}, F = {f}."),
        vec![
            mt(wrong_a as f64, "sign slip in Euler", "Use $F = 2 - V + E$, $V = 2 - F + E$, or $E = V + F - 2$ depending on the missing quantity."),
            mt(wrong_b as f64, "off by two", "Check the substitution into $V - E + F = 2$ carefully."),
            mt(wrong_c as f64, "guessed a multiple", format!("Euler’s formula fixes the value directly: V − E + F = 2 for the {name}.")),
            mt(wrong_d as f64, "added V + E + F", "Euler relates the quantities by V − E + F = 2, not their sum."),
        ],
        ("Platonic solids", "V − E + F = 2"))
}

fn g_graph_dual(rng: &mut Rng, _level: u8) -> Task {
    let v = rng.int(5, 11);
    let e = rng.int(v, (3 * v - 6).min(v + 7));
    let f = e - v + 2;
    let mode = *pick(rng, &["vertices", "faces", "edges"]);
    let answer = match mode {
        "vertices" => f,
        "faces" => v,
        _ => e,
    };
    let unswapped = match mode {
        "vertices" => v,
        "faces" => f,
        _ => e,
    };
    let wrong_euler = if mode == "vertices" {
        e - v + 1
    } else if mode == "faces" {
        v + 1
    } else {
        e + 1
    };
    num_task("graphs", None, "graph-dual", "Planar dual graph",
        format!("A connected planar graph has ${v}$ vertices, ${e}$ edges and ${f}$ faces. How many ${mode} does its planar dual graph have?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "The planar dual has one vertex per face of the original graph, one face per original vertex, and the same number of edges (each edge crosses its dual edge).".into(),
            format!("So the dual has $V^* = F = {f}$, $E^* = E = {e}$, $F^* = V = {v}$."),
        ],
        format!("For a connected planar graph, the dual swaps vertices and faces and keeps edges: $V^* = F = {f}$, $E^* = E = {e}$, $F^* = V = {v}$. Therefore the dual has ${answer}$ {mode}."),
        "Dual: V* = F, E* = E, F* = V.".into(),
        vec![
            mt(unswapped as f64, "did not swap vertices and faces", "The dual has a vertex in each face of the original, and a face around each original vertex."),
            mt(wrong_euler as f64, "forgot the outer face / Euler", format!("Faces include the outer face: F = E − V + 2 = {f}.")),
            mt((e + v) as f64, "added vertices and edges", "Dual edges equal original edges; dual vertices and faces swap with original faces and vertices."),
        ],
        ("Planar dual", "V* = F, E* = E, F* = V"))
}

fn g_graph_bipartite_bound(rng: &mut Rng, level: u8) -> Task {
    let v = rng.int(4, if level >= 3 { 16 } else { 12 });
    let answer = 2 * v - 4;
    num_task("graphs", None, "graph-bipartite-bound", "Bipartite planar bound",
        format!("What is the maximum number of edges in a simple connected bipartite planar graph with ${v}$ vertices ($V \\ge 3$)?"),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Bipartite graphs have no odd cycles, so every face has at least 4 boundary edges: $4F \\le 2E$.".into(),
            "Combine $4F \\le 2E$ with Euler $V-E+F=2$ to bound E.".into(),
        ],
        format!("Every face has length at least 4, so $4F \\le 2E$. With $F = E - V + 2$: $4(E-V+2) \\le 2E \\Rightarrow 2E \\le 4V-8 \\Rightarrow E \\le 2V-4 = {answer}$."),
        format!("Bipartite planar graphs satisfy E ≤ 2V − 4 = {answer}."),
        vec![
            mt((3 * v - 6) as f64, "used the general planar bound", "Bipartite graphs have no triangles, so faces are at least 4-sided and the sharper bound is E ≤ 2V−4."),
            mt((2 * v) as f64, "forgot the −4 correction", "Euler’s formula contributes the constant −4 in the bipartite planar bound."),
            mt((2 * v - 2) as f64, "off by two", "Check the derivation: 4F ≤ 2E and F = E−V+2 gives E ≤ 2V−4."),
        ],
        ("Bipartite planar bound", "E ≤ 2V − 4"))
}

fn g_graph_planarity_choice(rng: &mut Rng, _level: u8) -> Task {
    let planar = [
        ("$K_4$ (complete graph on 4 vertices)", "K₄ embeds in the plane: place 3 vertices in a triangle and the fourth inside, connected to all three."),
        ("a 5-cycle $C_5$", "Any cycle is planar — draw it as a pentagon."),
        ("the cube graph $Q_3$", "The cube graph is the skeleton of a 3D cube, which projects to the plane without crossings."),
        ("$K_{2,3}$", "K₂,₃ is bipartite and small enough to draw without crossings; the forbidden bipartite graph is K₃,₃."),
        ("a tree with 9 vertices", "Every tree is planar — draw it without cycles and no edges need to cross."),
        ("the octahedron graph", "The octahedron is a Platonic solid; its skeleton embeds on the plane."),
    ];
    let nonplanar = [
        ("$K_5$ (complete graph on 5 vertices)", "K₅ has V=5, E=10, but a simple planar graph with 5 vertices has at most 3(5)−6 = 9 edges — impossible."),
        ("$K_{3,3}$", "K₃,₃ violates the bipartite planar bound: V=6, E=9, but 2V−4 = 8."),
        ("the Petersen graph", "The Petersen graph contains a minor of K₅ / K₃,₃ and cannot be drawn without crossings."),
        ("$K_6$ (complete graph on 6 vertices)", "$K_6$ contains $K_5$ and has E=15 > 3(6)−6=12, so it is nonplanar."),
        ("$K_{3,4}$", "K₃,₄ contains K₃,₃ as a subgraph and exceeds the bipartite planar bound."),
    ];
    let ask_nonplanar = rng.chance(0.5);
    let (pool, other_pool) = if ask_nonplanar {
        (&nonplanar[..], &planar[..])
    } else {
        (&planar[..], &nonplanar[..])
    };
    let correct = *pick(rng, pool);
    let mut wrongs: Vec<(String, String)> = Vec::new();
    // Prefer three distinct wrong options.
    let mut idxs = sample_distinct(rng, other_pool.len(), 3);
    for idx in idxs.drain(..) {
        wrongs.push((other_pool[idx].0.to_string(), other_pool[idx].1.to_string()));
    }
    let prompt = if ask_nonplanar {
        "Which of the following graphs is **non-planar**?"
    } else {
        "Which of the following graphs is **planar**?"
    };
    choice_task("graphs", None, "graph-planarity-choice", "Planar or nonplanar?",
        prompt.into(), correct.0.into(), correct.1.into(), wrongs, rng,
        vec![
            "Use $E \\le 3V - 6$ for simple planar graphs, and the sharper bound $E \\le 2V - 4$ for triangle-free graphs. Kuratowski’s theorem says a graph is nonplanar iff it contains a subdivision of $K_5$ or $K_{3,3}$.".into(),
            if ask_nonplanar { "K₅ and K₃,₃ are the fundamental forbidden graphs.".into() } else { "Small graphs, cycles, trees and cube skeletons embed without crossings.".into() },
        ],
        format!("{} is {}: {}", correct.0, if ask_nonplanar { "non-planar" } else { "planar" }, correct.1),
        correct.1.into(),
        ("Planarity", "Kuratowski: nonplanar ⇔ contains K₅ or K₃,₃ minor"))
}

fn g_aux_graph_euler_count(rng: &mut Rng, _level: u8) -> Task {
    let v = rng.int(4, 12);
    let max_e = 3 * v - 6;
    let e = rng.int(v - 1, (v - 1).max(max_e.min(v + 7)));
    let f = 2 - v + e;
    num_task("graphs", None, "aux-graph-euler-count", "Euler faces with outer face",
        format!("A connected planar graph has $V={v}$ vertices and $E={e}$ edges. How many faces $F$ does a planar drawing have, counting the outer face?"),
        f as f64, Some(f.to_string()), 1e-6,
        vec![
            "Use Euler's formula for a connected planar graph: $V-E+F=2$.".into(),
            "Solve for F: $F=2-V+E$.".into(),
            format!("Substitute: $2-{v}+{e}$."),
        ],
        format!("Euler's formula gives $V-E+F=2$, so $F=2-V+E=2-{v}+{e}={f}$. This count includes the unbounded outer face."),
        "For C connected components the formula becomes V−E+F=1+C; don't forget the outer face.".into(),
        vec![
            mt((f - 1) as f64, "Forgot the outer face", format!("You counted only bounded faces; add 1 for the outer face: {}+1={f}.", f - 1)),
            mt((e - v) as f64, "Off by 2 in Euler rearrangement", format!("From V−E+F=2, F=E−V+2={e}-{v}+2={f}. You used E−V={}.", e - v)),
            mt((v - e + 2) as f64, "Flipped signs", "Solve V−E+F=2 for F: F=2−V+E, not 2+V−E."),
        ],
        ("Euler’s formula", "V − E + F = 2"))
}

// ── Patterns ────────────────────────────────────────────────────────────────
fn g_pat_range_sum(rng: &mut Rng, level: u8) -> Task {
    let a = if level >= 3 {
        rng.int(15, 60)
    } else {
        rng.int(5, 35)
    };
    let len = if level >= 3 {
        rng.int(5, 25)
    } else {
        rng.int(5, 15)
    };
    let b = a + len - 1;
    let answer = (a + b) * len / 2;
    let full = b * (b + 1) / 2;
    let tri = len * (len + 1) / 2;
    num_task("patterns", None, "pat-range-sum", "Sum a consecutive range",
        format!("Compute ${a} + {} + \\cdots + {b}$.", a + 1),
        answer as f64, Some(answer.to_string()), 1e-6,
        vec![
            "Pair the first and last terms: every pair sums to $a+b$.".into(),
            format!("There are ${len}$ terms, so the sum is $\\frac{{({a}+{b})\\cdot {len}}}{{2}}$."),
        ],
        format!("This arithmetic series has ${len}$ terms with first term ${a}$ and last term ${b}$. Sum $= \\frac{{{a}+{b}}}{{2}}\\cdot {len} = {answer}$."),
        format!("Average term {} × {len} terms = {answer}.", (a + b) as f64 / 2.0),
        vec![
            mt(((a + b) * len) as f64, "forgot to divide by 2", format!("$({a}+{b}){len}$ counts each pair twice; divide by 2.")),
            mt(tri as f64, "summed 1 through the number of terms", format!("The series starts at {a}, not 1; use the average term $({a}+{b})/2$.")),
            mt(full as f64, "summed from 1 to b", format!("That includes 1 through {}; subtract $\\frac{{{}({})}}{{2}}$ from it.", a - 1, a - 1, a)),
        ],
        ("Consecutive sum", "a + (a+1) + ⋯ + b = (a+b)(b−a+1)/2"))
}

// ── Registry ────────────────────────────────────────────────────────────────
pub const NATIVE_FAMILIES: &[NativeFamily] = &[
    // Calculus: limits
    NativeFamily {
        id: "calc-lim-exp-log",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "lim-exp-log",
        title: "Limit with exponentials or logarithms",
        make: g_calc_lim_exp_log,
    },
    NativeFamily {
        id: "calc-lim-sqrt",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "lim-sqrt",
        title: "Rationalise a radical limit",
        make: g_calc_lim_sqrt,
    },
    NativeFamily {
        id: "calc-lim-piecewise",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "lim-piecewise",
        title: "Make a piecewise function continuous",
        make: g_calc_lim_piecewise,
    },
    // Calculus: derivatives
    NativeFamily {
        id: "calc-deriv-poly",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "deriv-poly",
        title: "Polynomial derivative at a point",
        make: g_calc_deriv_poly,
    },
    NativeFamily {
        id: "calc-deriv-exp-log",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "deriv-exp-log",
        title: "Derivative of an exponential or logarithm",
        make: g_calc_deriv_exp_log,
    },
    NativeFamily {
        id: "calc-deriv-trig",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "deriv-trig",
        title: "Trig derivative at zero",
        make: g_calc_deriv_trig,
    },
    NativeFamily {
        id: "calc-deriv-implicit",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "deriv-implicit",
        title: "Implicit differentiation",
        make: g_calc_deriv_implicit,
    },
    NativeFamily {
        id: "calc-deriv-second",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "deriv-second",
        title: "Second derivative at a point",
        make: g_calc_deriv_second,
    },
    // Calculus: applications
    NativeFamily {
        id: "calc-app-normal",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "app-normal",
        title: "Slope of a normal line",
        make: g_calc_app_normal,
    },
    NativeFamily {
        id: "calc-app-extrema",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "app-extrema",
        title: "Local extrema of a cubic",
        make: g_calc_app_extrema,
    },
    NativeFamily {
        id: "calc-app-kinematics",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "app-kinematics",
        title: "Motion: velocity and acceleration",
        make: g_calc_app_kinematics,
    },
    NativeFamily {
        id: "calc-app-mvt",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "app-mvt",
        title: "Mean Value Theorem point",
        make: g_calc_app_mvt,
    },
    // Calculus: integrals
    NativeFamily {
        id: "calc-int-trig",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "int-trig",
        title: "Trigonometric integrals",
        make: g_calc_int_trig,
    },
    NativeFamily {
        id: "calc-int-log-exp",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "int-log-exp",
        title: "Exponential and logarithmic integrals",
        make: g_calc_int_log_exp,
    },
    NativeFamily {
        id: "calc-int-ftc",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "int-ftc",
        title: "Fundamental Theorem of Calculus",
        make: g_calc_int_ftc,
    },
    // Calculus: techniques
    NativeFamily {
        id: "calc-int-trig-power",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "int-trig-power",
        title: "Trigonometric power integral",
        make: g_calc_int_trig_power,
    },
    NativeFamily {
        id: "calc-int-partial",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "int-partial",
        title: "Partial-fraction constant",
        make: g_calc_int_partial,
    },
    NativeFamily {
        id: "calc-int-volume",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "int-volume",
        title: "Volume by disks",
        make: g_calc_int_volume,
    },
    NativeFamily {
        id: "calc-int-arc",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "int-arc",
        title: "Arc length of a power curve",
        make: g_calc_int_arc,
    },
    // Calculus: series
    NativeFamily {
        id: "calc-series-geom-finite",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "series-geom-finite",
        title: "Finite geometric sum",
        make: g_calc_series_geom_finite,
    },
    NativeFamily {
        id: "calc-series-telescoping",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "series-telescoping",
        title: "Telescoping series",
        make: g_calc_series_telescoping,
    },
    NativeFamily {
        id: "calc-series-convergence",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "series-convergence",
        title: "Which series converges?",
        make: g_calc_series_convergence,
    },
    // Calculus: ODEs
    NativeFamily {
        id: "calc-ode-parametric",
        topic: "calculus",
        unit: Some("odes"),
        subtopic: "ode-parametric",
        title: "Derivative of a parametric curve",
        make: g_calc_ode_parametric,
    },
    NativeFamily {
        id: "calc-ode-polar",
        topic: "calculus",
        unit: Some("odes"),
        subtopic: "ode-polar",
        title: "Area of a polar circle",
        make: g_calc_ode_polar,
    },
    NativeFamily {
        id: "calc-ode-stability",
        topic: "calculus",
        unit: Some("odes"),
        subtopic: "ode-stability",
        title: "Stable equilibrium",
        make: g_calc_ode_stability,
    },
    // Aux calculus: limits
    NativeFamily {
        id: "aux-limit-factor",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "aux-limit-factor",
        title: "Factoring 0/0 limits",
        make: g_aux_limit_factor,
    },
    NativeFamily {
        id: "aux-limit-conjugate",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "aux-limit-conjugate",
        title: "Conjugate limits",
        make: g_aux_limit_conjugate,
    },
    NativeFamily {
        id: "aux-limit-sinc",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "aux-limit-sinc",
        title: "Special trig limit",
        make: g_aux_limit_sinc,
    },
    NativeFamily {
        id: "aux-limit-exp-inf",
        topic: "calculus",
        unit: Some("limits"),
        subtopic: "aux-limit-exp-inf",
        title: "Exponential limits · e",
        make: g_aux_limit_exp_inf,
    },
    // Aux calculus: derivatives
    NativeFamily {
        id: "aux-deriv-poly",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-poly",
        title: "Polynomial derivatives at a point",
        make: g_aux_deriv_poly,
    },
    NativeFamily {
        id: "aux-deriv-product",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-product",
        title: "Product rule",
        make: g_aux_deriv_product,
    },
    NativeFamily {
        id: "aux-deriv-quotient",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-quotient",
        title: "Quotient rule",
        make: g_aux_deriv_quotient,
    },
    NativeFamily {
        id: "aux-deriv-chain",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-chain",
        title: "Chain rule (power of a quadratic)",
        make: g_aux_deriv_chain,
    },
    NativeFamily {
        id: "aux-deriv-implicit",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-implicit",
        title: "Implicit differentiation (circle)",
        make: g_aux_deriv_implicit,
    },
    NativeFamily {
        id: "aux-deriv-log",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-log",
        title: "Logarithm + chain rule",
        make: g_aux_deriv_log,
    },
    NativeFamily {
        id: "aux-deriv-ftc",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "aux-deriv-ftc",
        title: "FTC with a variable upper limit",
        make: g_aux_deriv_ftc,
    },
    NativeFamily {
        id: "aux-deriv-choice-rules",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-deriv-choice-rules",
        title: "Identifying derivative rules",
        make: g_aux_deriv_choice_rules,
    },
    // Aux calculus: applications
    NativeFamily {
        id: "aux-tangent-line",
        topic: "calculus",
        unit: Some("derivatives"),
        subtopic: "aux-tangent-line",
        title: "Tangent line value & linearisation",
        make: g_aux_tangent_line,
    },
    NativeFamily {
        id: "aux-motion-velocity",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "aux-motion-velocity",
        title: "Motion: velocity & acceleration",
        make: g_aux_motion_velocity,
    },
    NativeFamily {
        id: "aux-optimize-rect",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "aux-optimize-rect",
        title: "Optimization: maximum rectangle area",
        make: g_aux_optimize_rect,
    },
    NativeFamily {
        id: "aux-related-circle",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "aux-related-circle",
        title: "Related rates: growing circle",
        make: g_aux_related_circle,
    },
    // Aux calculus: integrals & techniques
    NativeFamily {
        id: "aux-integral-poly",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "aux-integral-poly",
        title: "Definite integrals of polynomials",
        make: g_aux_integral_poly,
    },
    NativeFamily {
        id: "aux-integral-usub",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "aux-integral-usub",
        title: "u-substitution (definite)",
        make: g_aux_integral_usub,
    },
    NativeFamily {
        id: "aux-area-between",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "aux-area-between",
        title: "Area between curves",
        make: g_aux_area_between,
    },
    NativeFamily {
        id: "aux-riemann-estimate",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "aux-riemann-estimate",
        title: "Right-endpoint Riemann sums",
        make: g_aux_riemann_estimate,
    },
    NativeFamily {
        id: "aux-average-value",
        topic: "calculus",
        unit: Some("integrals"),
        subtopic: "aux-average-value",
        title: "Average value of a polynomial",
        make: g_aux_average_value,
    },
    NativeFamily {
        id: "aux-volume-revolution",
        topic: "calculus",
        unit: Some("techniques"),
        subtopic: "aux-volume-revolution",
        title: "Volume by disks",
        make: g_aux_volume_revolution,
    },
    // Aux calculus: series
    NativeFamily {
        id: "aux-series-geometric",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "aux-series-geometric",
        title: "Infinite geometric series",
        make: g_aux_series_geometric,
    },
    NativeFamily {
        id: "aux-series-taylor-coeff",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "aux-series-taylor-coeff",
        title: "Taylor coefficients of e^{kx}",
        make: g_aux_series_taylor_coeff,
    },
    NativeFamily {
        id: "aux-series-convergence",
        topic: "calculus",
        unit: Some("series"),
        subtopic: "aux-series-convergence",
        title: "Convergence of p-series",
        make: g_aux_series_convergence,
    },
    // Aux calculus: differential equations & MVT
    NativeFamily {
        id: "aux-diffeq-growth",
        topic: "calculus",
        unit: Some("odes"),
        subtopic: "aux-diffeq-growth",
        title: "Exponential growth IVP",
        make: g_aux_diffeq_growth,
    },
    NativeFamily {
        id: "aux-diffeq-separable",
        topic: "calculus",
        unit: Some("odes"),
        subtopic: "aux-diffeq-separable",
        title: "Separable shifted exponential",
        make: g_aux_diffeq_separable,
    },
    NativeFamily {
        id: "aux-mvt-quadratic",
        topic: "calculus",
        unit: Some("applications"),
        subtopic: "aux-mvt-quadratic",
        title: "Mean Value Theorem point",
        make: g_aux_mvt_quadratic,
    },
    // Linear algebra
    NativeFamily {
        id: "la-det-3x3",
        topic: "linearalgebra",
        unit: None,
        subtopic: "la-det-3x3",
        title: "Determinant of a 3×3 matrix",
        make: g_la_det_3x3,
    },
    NativeFamily {
        id: "la-inverse-entry",
        topic: "linearalgebra",
        unit: None,
        subtopic: "la-inverse-entry",
        title: "Entry of a matrix inverse",
        make: g_la_inverse_entry,
    },
    NativeFamily {
        id: "la-eigen-reciprocal",
        topic: "linearalgebra",
        unit: None,
        subtopic: "la-eigen-reciprocal",
        title: "Reciprocal eigenvalue sum",
        make: g_la_eigen_reciprocal,
    },
    // Probability
    NativeFamily {
        id: "prob-birthday-pairs",
        topic: "probability",
        unit: None,
        subtopic: "prob-birthday-pairs",
        title: "Expected shared-birthday pairs",
        make: g_prob_birthday_pairs,
    },
    NativeFamily {
        id: "prob-coupon",
        topic: "probability",
        unit: None,
        subtopic: "prob-coupon",
        title: "Coupon collector expectation",
        make: g_prob_coupon,
    },
    NativeFamily {
        id: "prob-catalan-paths",
        topic: "probability",
        unit: None,
        subtopic: "prob-catalan-paths",
        title: "Catalan lattice paths",
        make: g_prob_catalan,
    },
    NativeFamily {
        id: "prob-derangements",
        topic: "probability",
        unit: None,
        subtopic: "prob-derangements",
        title: "Counting derangements",
        make: g_prob_derangements,
    },
    NativeFamily {
        id: "prob-inclusion-exclusion",
        topic: "probability",
        unit: None,
        subtopic: "prob-inclusion-exclusion",
        title: "Divisibility by inclusion–exclusion",
        make: g_prob_inclusion_exclusion,
    },
    // Number theory
    NativeFamily {
        id: "nt-units-digit",
        topic: "numbertheory",
        unit: None,
        subtopic: "nt-units-digit",
        title: "Units digit of a power",
        make: g_nt_units_digit,
    },
    NativeFamily {
        id: "nt-trailing-zeros",
        topic: "numbertheory",
        unit: None,
        subtopic: "nt-trailing-zeros",
        title: "Trailing zeros of a factorial",
        make: g_nt_trailing_zeros,
    },
    NativeFamily {
        id: "nt-crt",
        topic: "numbertheory",
        unit: None,
        subtopic: "nt-crt",
        title: "Chinese Remainder Theorem",
        make: g_nt_crt,
    },
    NativeFamily {
        id: "nt-linear-congruence",
        topic: "numbertheory",
        unit: None,
        subtopic: "nt-linear-congruence",
        title: "Linear congruence count",
        make: g_nt_linear_congruence,
    },
    NativeFamily {
        id: "aux-nt-power-cycle",
        topic: "numbertheory",
        unit: None,
        subtopic: "aux-nt-power-cycle",
        title: "Modular power cycles",
        make: g_aux_nt_power_cycle,
    },
    NativeFamily {
        id: "aux-nt-crt",
        topic: "numbertheory",
        unit: None,
        subtopic: "aux-nt-crt",
        title: "Chinese Remainder Theorem",
        make: g_aux_nt_crt,
    },
    // Trigonometry
    NativeFamily {
        id: "trig-exact-ratio",
        topic: "trig",
        unit: None,
        subtopic: "trig-exact-ratio",
        title: "Exact trig ratio in a quadrant",
        make: g_trig_exact_ratio,
    },
    NativeFamily {
        id: "trig-equation-count",
        topic: "trig",
        unit: None,
        subtopic: "trig-equation-count",
        title: "Counting trig equation solutions",
        make: g_trig_equation_count,
    },
    NativeFamily {
        id: "trig-identity-choice",
        topic: "trig",
        unit: None,
        subtopic: "trig-identity-choice",
        title: "Trig identity recognition",
        make: g_trig_identity_choice,
    },
    NativeFamily {
        id: "trig-law-cosines",
        topic: "trig",
        unit: None,
        subtopic: "trig-law-cosines",
        title: "Law of cosines",
        make: g_trig_law_cosines,
    },
    NativeFamily {
        id: "trig-special-value",
        topic: "trig",
        unit: None,
        subtopic: "trig-special-value",
        title: "Unit-circle special values",
        make: g_trig_special_value,
    },
    // Complex numbers
    NativeFamily {
        id: "cx-quotient",
        topic: "complex",
        unit: None,
        subtopic: "cx-quotient",
        title: "Complex division",
        make: g_cx_quotient,
    },
    NativeFamily {
        id: "cx-polar-power",
        topic: "complex",
        unit: None,
        subtopic: "cx-polar-power",
        title: "Power of a complex number",
        make: g_cx_polar_power,
    },
    NativeFamily {
        id: "cx-roots-unity",
        topic: "complex",
        unit: None,
        subtopic: "cx-roots-unity",
        title: "Non-real roots of unity",
        make: g_cx_roots_unity,
    },
    NativeFamily {
        id: "cx-argument",
        topic: "complex",
        unit: None,
        subtopic: "cx-argument",
        title: "Argument of a complex number",
        make: g_cx_argument,
    },
    NativeFamily {
        id: "aux-complex-roots-unity",
        topic: "complex",
        unit: None,
        subtopic: "aux-complex-roots-unity",
        title: "Roots of unity",
        make: g_aux_complex_roots_unity,
    },
    NativeFamily {
        id: "aux-complex-modulus",
        topic: "complex",
        unit: None,
        subtopic: "aux-complex-modulus",
        title: "Modulus of a product",
        make: g_aux_complex_modulus,
    },
    // Quaternions
    NativeFamily {
        id: "quat-pure-square",
        topic: "quaternion",
        unit: None,
        subtopic: "quat-pure-square",
        title: "Square of a pure quaternion",
        make: g_quat_pure_square,
    },
    NativeFamily {
        id: "quat-rotation-action",
        topic: "quaternion",
        unit: None,
        subtopic: "quat-rotation-action",
        title: "Quaternion rotation action",
        make: g_quat_rotation_action,
    },
    NativeFamily {
        id: "quat-basis-product",
        topic: "quaternion",
        unit: None,
        subtopic: "quat-basis-product",
        title: "Basis quaternion multiplication",
        make: g_quat_basis_product,
    },
    NativeFamily {
        id: "aux-quat-rotation-angle",
        topic: "quaternion",
        unit: None,
        subtopic: "aux-quat-rotation-angle",
        title: "Quaternion half-angle",
        make: g_aux_quat_rotation_angle,
    },
    // Geometry
    NativeFamily {
        id: "geo-centroid",
        topic: "geometry",
        unit: None,
        subtopic: "geo-centroid",
        title: "Centroid of a triangle",
        make: g_geo_centroid,
    },
    NativeFamily {
        id: "geo-inradius",
        topic: "geometry",
        unit: None,
        subtopic: "geo-inradius",
        title: "Inradius of a right triangle",
        make: g_geo_inradius,
    },
    NativeFamily {
        id: "geo-conic",
        topic: "geometry",
        unit: None,
        subtopic: "geo-conic",
        title: "Conic focal distance",
        make: g_geo_conic,
    },
    NativeFamily {
        id: "geo-line-distance",
        topic: "geometry",
        unit: None,
        subtopic: "geo-line-distance",
        title: "Distance from a point to a line",
        make: g_geo_line_distance,
    },
    NativeFamily {
        id: "geo-parallelogram",
        topic: "geometry",
        unit: None,
        subtopic: "geo-parallelogram",
        title: "Area via determinant",
        make: g_geo_parallelogram,
    },
    NativeFamily {
        id: "aux-geo-point-plane",
        topic: "geometry",
        unit: None,
        subtopic: "aux-geo-point-plane",
        title: "Point-to-plane distance",
        make: g_aux_geo_point_plane,
    },
    // Graphs
    NativeFamily {
        id: "graph-planar-bound",
        topic: "graphs",
        unit: None,
        subtopic: "graph-planar-bound",
        title: "Planar graph edge bound",
        make: g_graph_planar_bound,
    },
    NativeFamily {
        id: "graph-platonic",
        topic: "graphs",
        unit: None,
        subtopic: "graph-platonic",
        title: "Platonic solids & Euler",
        make: g_graph_platonic,
    },
    NativeFamily {
        id: "graph-dual",
        topic: "graphs",
        unit: None,
        subtopic: "graph-dual",
        title: "Planar dual graph",
        make: g_graph_dual,
    },
    NativeFamily {
        id: "graph-bipartite-bound",
        topic: "graphs",
        unit: None,
        subtopic: "graph-bipartite-bound",
        title: "Bipartite planar bound",
        make: g_graph_bipartite_bound,
    },
    NativeFamily {
        id: "graph-planarity-choice",
        topic: "graphs",
        unit: None,
        subtopic: "graph-planarity-choice",
        title: "Planar or nonplanar?",
        make: g_graph_planarity_choice,
    },
    NativeFamily {
        id: "aux-graph-euler-count",
        topic: "graphs",
        unit: None,
        subtopic: "aux-graph-euler-count",
        title: "Euler faces with outer face",
        make: g_aux_graph_euler_count,
    },
    // Patterns
    NativeFamily {
        id: "pat-range-sum",
        topic: "patterns",
        unit: None,
        subtopic: "pat-range-sum",
        title: "Sum a consecutive range",
        make: g_pat_range_sum,
    },
];

pub fn families() -> &'static [NativeFamily] {
    NATIVE_FAMILIES
}

pub fn family_by_id(id: &str) -> Option<&'static NativeFamily> {
    NATIVE_FAMILIES.iter().find(|f| f.id == id)
}

pub fn native_generator_ids() -> Vec<&'static str> {
    NATIVE_FAMILIES.iter().map(|f| f.id).collect()
}

pub fn families_for_topic(topic: &str, unit: Option<&str>) -> Vec<&'static NativeFamily> {
    NATIVE_FAMILIES
        .iter()
        .filter(|f| {
            f.topic == topic
                && match unit {
                    Some(u) => f.unit == Some(u),
                    None => true,
                }
        })
        .collect()
}

pub fn native_topic_count(topic: &str) -> usize {
    NATIVE_FAMILIES.iter().filter(|f| f.topic == topic).count()
}

/// Generate one native family task deterministically from `(family, level, seed)`.
pub fn generate_family(family: &NativeFamily, level: u8, seed: &str) -> Task {
    let lvl = level.clamp(1, 3);
    let token = format!("{}:{}:{}", family.id, lvl, seed);
    let mut rng = Rng::from_str(&format!("native:{token}"));
    let mut task = (family.make)(&mut rng, lvl);
    task.id = format!("{}#{}", family.id, hash_seed(&token) % 1_000_000);
    task.topic = family.topic.to_string();
    task.unit = family.unit.map(str::to_string);
    task.subtopic = family.subtopic.to_string();
    if task.title.trim().is_empty() {
        task.title = family.title.to_string();
    }
    task.difficulty = lvl;
    if task.tags.is_empty() {
        task.tags.push(family.topic.to_string());
        if let Some(u) = family.unit {
            if u != family.topic {
                task.tags.push(u.to_string());
            }
        }
        task.tags.push("native".into());
    }
    if task.source.is_none() {
        task.source = Some("native".into());
    }
    if task.explain.trim().is_empty() {
        task.explain = task.solution.clone();
    }
    if task.hints.is_empty() {
        task.hints
            .push("Re-read the setup and apply the relevant definition.".into());
    }
    if task.concept.is_none() {
        task.concept = Some(Concept {
            label: "Key idea".into(),
            formula: String::new(),
        });
    }
    task
}

/// Look up a native family by id and generate a deterministic task.
pub fn generate_family_by_id(id: &str, level: u8, seed: &str) -> Option<Task> {
    family_by_id(id).map(|f| generate_family(f, level, seed))
}

/// Public convenience: generate a native task from its family id.
pub fn generate(id: &str, level: u8, seed: &str) -> Option<Task> {
    generate_family_by_id(id, level, seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quiz::{grade_choice, grade_numeric, parse_numeric};
    use std::collections::BTreeSet;

    #[test]
    fn registry_has_all_95_unique_native_families() {
        assert_eq!(families().len(), NATIVE_FAMILY_COUNT);
        let mut ids = BTreeSet::new();
        for f in families() {
            assert!(ids.insert(f.id), "duplicate native id {}", f.id);
            assert!(!f.id.is_empty());
            assert!(!f.topic.is_empty());
            assert!(!f.subtopic.is_empty());
            assert!(!f.title.is_empty());
            assert!(matches!(
                f.topic,
                "calculus"
                    | "linearalgebra"
                    | "probability"
                    | "numbertheory"
                    | "trig"
                    | "complex"
                    | "quaternion"
                    | "geometry"
                    | "graphs"
                    | "patterns"
            ));
            if f.topic == "calculus" {
                assert!(
                    matches!(
                        f.unit,
                        Some(
                            "limits"
                                | "derivatives"
                                | "applications"
                                | "integrals"
                                | "techniques"
                                | "series"
                                | "odes"
                        )
                    ),
                    "bad unit for {}",
                    f.id
                );
            }
        }
        assert_eq!(native_topic_count("calculus"), 53);
        assert_eq!(native_topic_count("linearalgebra"), 3);
        assert_eq!(native_topic_count("probability"), 5);
        assert_eq!(native_topic_count("numbertheory"), 6);
        assert_eq!(native_topic_count("trig"), 5);
        assert_eq!(native_topic_count("complex"), 6);
        assert_eq!(native_topic_count("quaternion"), 4);
        assert_eq!(native_topic_count("geometry"), 6);
        assert_eq!(native_topic_count("graphs"), 6);
        assert_eq!(native_topic_count("patterns"), 1);
    }

    #[test]
    fn every_native_family_is_valid_across_levels_and_seeds() {
        for family in families() {
            let mut prompts = BTreeSet::new();
            for level in 1..=3u8 {
                for seed_idx in 0..30 {
                    let seed = format!("seed-{seed_idx}");
                    let task = generate_family(family, level, &seed);
                    let tag = format!("{} L{level} {seed}", family.id);
                    assert_eq!(task.difficulty, level, "{tag}: difficulty");
                    assert_eq!(task.topic, family.topic, "{tag}: topic");
                    assert_eq!(task.subtopic, family.subtopic, "{tag}: subtopic");
                    assert_eq!(task.unit.as_deref(), family.unit, "{tag}: unit");
                    assert!(!task.title.trim().is_empty(), "{tag}: title");
                    assert!(task.prompt.len() > 8, "{tag}: prompt");
                    assert!(!task.solution.trim().is_empty(), "{tag}: solution");
                    assert!(!task.explain.trim().is_empty(), "{tag}: explain");
                    assert!(!task.hints.is_empty(), "{tag}: hints");
                    assert!(
                        task.hints.iter().all(|h| !h.trim().is_empty()),
                        "{tag}: empty hint"
                    );
                    assert!(task.concept.is_some(), "{tag}: concept");
                    assert!(!task.id.is_empty(), "{tag}: id");
                    assert!(
                        !task.prompt.contains("undefined") && !task.prompt.contains("NaN"),
                        "{tag}: suspicious prompt: {}",
                        task.prompt
                    );
                    assert!(
                        !task.solution.contains("undefined"),
                        "{tag}: solution undefined"
                    );
                    assert!(
                        !task.explain.contains("undefined"),
                        "{tag}: explain undefined"
                    );
                    if task.is_choice() {
                        let idx = task.correct_index.expect("correct index");
                        assert!(idx < task.options.len(), "{tag}: index range");
                        assert!(task.options.len() >= 2, "{tag}: options");
                        let texts: BTreeSet<&str> =
                            task.options.iter().map(|o| o.text.as_str()).collect();
                        assert_eq!(texts.len(), task.options.len(), "{tag}: duplicate options");
                        for (i, opt) in task.options.iter().enumerate() {
                            assert!(!opt.text.trim().is_empty(), "{tag}: option text");
                            assert!(!opt.reason.trim().is_empty(), "{tag}: option reason");
                            let out = grade_choice(&task, i);
                            assert_eq!(out.correct, i == idx, "{tag}: choice grade");
                            if i != idx {
                                assert!(out.diagnosis.is_some(), "{tag}: choice diagnosis");
                            }
                        }
                    } else {
                        let ans = task.answer.expect("numeric answer");
                        assert!(ans.is_finite(), "{tag}: finite answer");
                        let display = task.answer_display.clone().unwrap_or_default();
                        assert!(!display.trim().is_empty(), "{tag}: display");
                        assert!(
                            parse_numeric(&display).is_some()
                                || display.contains('$')
                                || display.contains('π')
                                || display.contains('°')
                                || display.contains("e^"),
                            "{tag}: unparseable display {display}"
                        );
                        assert!(parse_numeric(&fmt_num(ans)).is_some(), "{tag}: fmt answer");
                        let out = grade_numeric(&task, &fmt_num(ans));
                        assert!(
                            out.correct,
                            "{tag}: answer {ans} rejected from {}",
                            task.prompt
                        );
                        assert!(!task.mistakes.is_empty(), "{tag}: mistakes empty");
                        let mut seen: Vec<f64> = Vec::new();
                        for m in &task.mistakes {
                            assert!(m.value.is_finite(), "{tag}: mistake finite");
                            assert!((m.value - ans).abs() > 1e-7, "{tag}: mistake equals answer");
                            assert!(
                                !seen.iter().any(|v| (v - m.value).abs() < 1e-7),
                                "{tag}: duplicate mistake"
                            );
                            seen.push(m.value);
                            assert!(!m.reason.trim().is_empty(), "{tag}: mistake reason");
                            assert!(!m.tag.trim().is_empty(), "{tag}: mistake tag");
                            let out = grade_numeric(&task, &fmt_num(m.value));
                            assert!(!out.correct, "{tag}: mistake graded correct");
                            assert!(out.diagnosis.is_some(), "{tag}: mistake diagnosis missing");
                        }
                    }
                    prompts.insert(format!(
                        "{}|{:?}|{}",
                        task.prompt,
                        task.answer,
                        task.options
                            .iter()
                            .map(|o| o.text.as_str())
                            .collect::<Vec<_>>()
                            .join(",")
                    ));
                }
            }
            assert!(
                prompts.len() >= 2,
                "{} produced no variation across seeds",
                family.id
            );
        }
    }

    #[test]
    fn native_generation_is_deterministic() {
        for family in families() {
            let a = generate_family(family, 2, "determinism");
            let b = generate_family(family, 2, "determinism");
            assert_eq!(a.id, b.id, "{}", family.id);
            assert_eq!(a.prompt, b.prompt, "{}", family.id);
            assert_eq!(a.answer, b.answer, "{}", family.id);
            assert_eq!(a.options, b.options, "{}", family.id);
        }
        assert!(generate("missing-family", 2, "s").is_none());
    }
}
