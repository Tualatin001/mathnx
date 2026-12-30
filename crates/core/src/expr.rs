#![allow(clippy::all)]
//! Graph Studio expression engine (pure Rust).
//!
//! Parses editable expression lines into functions, implicit equations/regions,
//! parametric/polar curves, numeric definitions (sliders, derived numbers) and
//! geometry objects (points, segments, lines, rays, vectors, circles, polygons,
//! midpoints, intersections and rigid/scaling transforms). Evaluation supports
//! numeric and geometry dependencies with cycle detection and produces
//! projection-agnostic draw primitives plus per-line diagnostics/metadata.

use crate::eval::eval_expr;
use crate::model::{Preset, PresetItem};
use std::collections::{BTreeMap, BTreeSet};

pub const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "sec", "csc", "cot", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh",
    "sqrt", "cbrt", "abs", "exp", "ln", "log", "log2", "log10", "floor", "ceil", "round", "sign",
    "min", "max", "hypot", "pow", "atan2", "atan", "asin", "acos", "mod", "gcd", "lcm",
];

pub const BUILTIN_CONSTANTS: &[(&str, f64)] = &[
    ("pi", std::f64::consts::PI),
    ("tau", std::f64::consts::TAU),
    ("phi", 1.618033988749895),
    ("e", std::f64::consts::E),
];

fn builtin_value(name: &str) -> Option<f64> {
    BUILTIN_CONSTANTS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

pub fn is_builtin(name: &str) -> bool {
    builtin_value(name).is_some()
}

const GEO_NAMES: &[&str] = &[
    "segment",
    "line",
    "ray",
    "vector",
    "circle",
    "polygon",
    "rotate",
    "translate",
    "reflect",
    "scale",
    "midpoint",
    "intersection",
];

fn is_geo_name(name: &str) -> bool {
    GEO_NAMES.contains(&name.to_ascii_lowercase().as_str())
}

/// Unicode/pretty-math normalisation without implicit multiplication.
pub fn normalize_math_chars(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for (from, to) in [
        ("θ", "theta"),
        ("ϑ", "theta"),
        ("π", "pi"),
        ("²", "^2"),
        ("³", "^3"),
        ("⁴", "^4"),
        ("−", "-"),
        ("–", "-"),
        ("—", "-"),
        ("×", "*"),
        ("·", "*"),
        ("∙", "*"),
        ("⋅", "*"),
        ("÷", "/"),
        ("≤", "<="),
        ("≥", ">="),
        ("**", "^"),
    ] {
        s = s.replace(from, to);
    }
    s
}

/// Normalise a scalar expression: unicode math, degrees and implicit
/// multiplication (`2x`, `2(x+1)`, `(x+1)(x-1)`, `4e`, `a t`).
pub fn normalize_expr(raw: &str) -> String {
    let mut s = normalize_math_chars(raw);
    // Degrees: `60°` → `60*(pi/180)`.
    let mut deg_out = String::new();
    for ch in s.chars() {
        if ch == '°' {
            deg_out.push_str("*(pi/180)");
        } else {
            deg_out.push(ch);
        }
    }
    s = deg_out;
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 16);
    let mut i = 0;
    #[derive(Clone, PartialEq)]
    enum Prev {
        None,
        Num,
        Ident(String),
        RParen,
        Func,
    }
    let mut prev = Prev::None;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if matches!(prev, Prev::RParen | Prev::Ident(_)) {
                out.push('*');
            }
            for ch in &chars[start..i] {
                out.push(*ch);
            }
            prev = Prev::Num;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_ascii_lowercase();
            let is_func = FUNCS.contains(&lower.as_str());
            // lookahead for '('
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let next_paren = j < chars.len() && chars[j] == '(';
            let need_mul = match &prev {
                Prev::Num | Prev::RParen => true,
                Prev::Ident(prev_word) => !FUNCS.contains(&prev_word.to_ascii_lowercase().as_str()),
                Prev::Func | Prev::None => false,
            };
            if need_mul {
                out.push('*');
            }
            if is_func {
                out.push_str(&lower);
            } else {
                out.push_str(&word);
            }
            if is_func && next_paren {
                prev = Prev::Func;
            } else {
                prev = Prev::Ident(if is_func { lower } else { word });
            }
            continue;
        }
        match c {
            '(' => {
                if matches!(prev, Prev::Num | Prev::RParen) {
                    out.push('*');
                } else if let Prev::Ident(w) = &prev {
                    if !FUNCS.contains(&w.to_ascii_lowercase().as_str()) {
                        out.push('*');
                    }
                }
                out.push('(');
                prev = Prev::None;
            }
            ')' => {
                out.push(')');
                prev = Prev::RParen;
            }
            '+' | '-' | '*' | '/' | '^' | '%' | ',' => {
                out.push(c);
                prev = Prev::None;
            }
            _ => {
                out.push(c);
                prev = Prev::None;
            }
        }
        i += 1;
    }
    out
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        if c == '(' || c == '[' || c == '{' {
            depth += 1;
        }
        if c == ')' || c == ']' || c == '}' {
            depth -= 1;
        }
        if c == sep && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    if !cur.trim().is_empty() || !out.is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn parse_call(s: &str) -> Option<(String, Vec<String>)> {
    let s = s.trim();
    if !s.ends_with(')') {
        return None;
    }
    let open = s.find('(')?;
    // Ensure the opening paren matches the final closing paren (no trailing text).
    let mut depth = 0i32;
    for (idx, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && idx != s.len() - 1 {
                    return None;
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return None;
    }
    let name = s[..open].trim().to_string();
    if !is_ident(&name) {
        return None;
    }
    let inner = &s[open + 1..s.len() - 1];
    Some((name, split_top_level(inner, ',')))
}

fn unwrap_parens(s: &str) -> Option<&str> {
    let t = s.trim();
    if !t.starts_with('(') || !t.ends_with(')') {
        return None;
    }
    let mut depth = 0i32;
    for (idx, ch) in t.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && idx != t.len() - 1 {
                    return None;
                }
            }
            _ => {}
        }
    }
    if depth == 0 {
        Some(&t[1..t.len() - 1])
    } else {
        None
    }
}

fn split_tuple(s: &str) -> Option<(String, String)> {
    let inner = unwrap_parens(s)?;
    let parts = split_top_level(inner, ',');
    if parts.len() == 2 {
        Some((normalize_expr(&parts[0]), normalize_expr(&parts[1])))
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Relation {
    left: String,
    op: String,
    right: String,
}

fn find_top_level_relation(s: &str) -> Option<Relation> {
    let chars: Vec<char> = s.chars().collect();
    let mut depth = 0i32;
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        match ch {
            '(' | '[' | '{' => {
                depth += 1;
                i += 1;
                continue;
            }
            ')' | ']' | '}' => {
                depth = (depth - 1).max(0);
                i += 1;
                continue;
            }
            _ => {}
        }
        if depth != 0 {
            i += 1;
            continue;
        }
        if ch == '<' || ch == '>' {
            let mut op = ch.to_string();
            let mut end = i + 1;
            if end < chars.len() && chars[end] == '=' {
                op.push('=');
                end += 1;
            }
            let left: String = chars[..i].iter().collect();
            let right: String = chars[end..].iter().collect();
            return Some(Relation {
                left: left.trim().to_string(),
                op,
                right: right.trim().to_string(),
            });
        }
        if ch == '=' {
            let left: String = chars[..i].iter().collect();
            let right: String = chars[i + 1..].iter().collect();
            return Some(Relation {
                left: left.trim().to_string(),
                op: "=".into(),
                right: right.trim().to_string(),
            });
        }
        i += 1;
    }
    None
}

/// Collect free variable identifiers (function names and syntax keywords are
/// skipped; builtin constants are included and can be filtered by callers).
pub fn free_vars(expr: &str) -> BTreeSet<String> {
    let norm = normalize_expr(expr);
    let chars: Vec<char> = norm.chars().collect();
    let mut out = BTreeSet::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c.is_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_ascii_lowercase();
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let is_call = j < chars.len() && chars[j] == '(';
            if is_call && (FUNCS.contains(&lower.as_str()) || is_geo_name(&lower)) {
                continue;
            }
            if !FUNCS.contains(&lower.as_str()) {
                out.insert(word);
            }
        } else {
            i += 1;
        }
    }
    out
}

fn translate_eval_error(err: String) -> String {
    if let Some(rest) = err.strip_prefix("unknown variable '") {
        if let Some(name) = rest.strip_suffix('\'') {
            return format!("Unknown symbol “{name}”. Define it with {name} = 1 to make a slider.");
        }
    }
    if let Some(rest) = err.strip_prefix("unknown function '") {
        if let Some(name) = rest.strip_suffix('\'') {
            return format!("Unknown function “{name}()”.");
        }
    }
    if err == "unexpected end of expression" {
        return "The expression ends too soon.".into();
    }
    if err == "missing ')'" {
        return "Missing closing “)”.".into();
    }
    if let Some(rest) = err.strip_prefix("unexpected char '") {
        if let Some(ch) = rest.strip_suffix('\'') {
            return format!("Unexpected character “{ch}”.");
        }
    }
    if let Some(rest) = err.strip_prefix("bad function arguments for ") {
        return format!("Bad function arguments for {rest}.");
    }
    if let Some(rest) = err.strip_prefix("bad number '") {
        if let Some(num) = rest.strip_suffix('\'') {
            return format!("I can't read the number “{num}”.");
        }
    }
    err
}

fn eval_expr_with(expr: &str, values: &BTreeMap<String, f64>) -> Result<f64, String> {
    let mut vars = values.clone();
    vars.entry("phi".to_string()).or_insert(1.618033988749895);
    eval_expr(expr, &vars).map_err(translate_eval_error)
}

/// Try to read a line like `a = 2` as a direct slider literal.
pub fn read_slider_literal(text: &str) -> Option<(String, f64)> {
    let clean = normalize_math_chars(text);
    let rel = find_top_level_relation(&clean)?;
    if rel.op != "=" {
        return None;
    }
    let name = rel.left.trim();
    if !is_ident(name) || matches!(name, "x" | "y" | "t" | "theta") || is_builtin(name) {
        return None;
    }
    if rel.right.trim().is_empty() {
        return None;
    }
    if split_tuple(&rel.right).is_some() {
        return None;
    }
    if parse_shape(&rel.right).is_some() {
        return None;
    }
    let expr = normalize_expr(&rel.right);
    let vars = free_vars(&expr);
    if vars.iter().any(|v| !is_builtin(v)) {
        return None;
    }
    let val = eval_expr_with(&expr, &BTreeMap::new()).ok()?;
    if val.is_finite() {
        Some((name.to_string(), val))
    } else {
        None
    }
}

/// Parse `text` as a direct numeric literal and sync `item.slider` the same way
/// the legacy MathWorld does (create defaults, expand range, or remove slider).
pub fn sync_slider_from_text(item: &mut PresetItem) -> Option<(String, f64)> {
    let lit = read_slider_literal(&item.text);
    match lit {
        Some((name, value)) => {
            if let Some(s) = item.slider.as_mut() {
                s.value = value;
                if value < s.min {
                    s.min = value;
                }
                if value > s.max {
                    s.max = value;
                }
            } else {
                let mut min = -5.0;
                let mut max = 5.0;
                if value < min {
                    min = value;
                }
                if value > max {
                    max = value;
                }
                item.slider = Some(crate::model::SliderDef {
                    min,
                    max,
                    step: 0.1,
                    value,
                    speed: 0.6,
                    looping: true,
                    animate: false,
                });
            }
            Some((name, value))
        }
        None => {
            item.slider = None;
            None
        }
    }
}

/// Rewrite a literal point line after dragging it to `(x, y)`.
pub fn point_drag_text(current_text: &str, x: f64, y: f64) -> String {
    let nx = round_to(x, 2);
    let ny = round_to(y, 2);
    let clean = normalize_math_chars(current_text);
    match find_top_level_relation(&clean) {
        Some(rel) if rel.op == "=" => {
            format!(
                "{} = ({}, {})",
                rel.left.trim(),
                fmt_coord(nx),
                fmt_coord(ny)
            )
        }
        _ => format!("({}, {})", fmt_coord(nx), fmt_coord(ny)),
    }
}

fn round_to(v: f64, digits: i32) -> f64 {
    let f = 10f64.powi(digits);
    let r = (v * f).round() / f;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

/// Format a number with at most `digits` decimals (no trailing zeros).
pub fn fmt_num(v: f64, digits: usize) -> String {
    if v.is_nan() {
        return "undefined".into();
    }
    if !v.is_finite() {
        return if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    let factor = 10f64.powi(digits as i32);
    let mut r = (v * factor).round() / factor;
    if r == 0.0 {
        r = 0.0;
    }
    let s = format!("{r}");
    if s == "-0" {
        "0".into()
    } else {
        s
    }
}

/// Format a coordinate rounded to 2 decimals with trailing zeros trimmed.
pub fn fmt_coord(v: f64) -> String {
    if !v.is_finite() {
        return "?".into();
    }
    let r = round_to(v, 2);
    let s = format!("{r:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s
    }
}

#[derive(Clone, Debug)]
pub struct SliderState {
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub speed: f64,
    pub looping: bool,
    pub animate: bool,
}

// ── Geometry AST ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeoFn {
    Segment,
    Line,
    Ray,
    Vector,
    Circle,
    Polygon,
    Midpoint,
    Intersection,
    Rotate,
    Translate,
    Reflect,
    Scale,
}

impl GeoFn {
    fn from_lower(lower: &str) -> Option<Self> {
        Some(match lower {
            "segment" => GeoFn::Segment,
            "line" => GeoFn::Line,
            "ray" => GeoFn::Ray,
            "vector" => GeoFn::Vector,
            "circle" => GeoFn::Circle,
            "polygon" => GeoFn::Polygon,
            "midpoint" => GeoFn::Midpoint,
            "intersection" => GeoFn::Intersection,
            "rotate" => GeoFn::Rotate,
            "translate" => GeoFn::Translate,
            "reflect" => GeoFn::Reflect,
            "scale" => GeoFn::Scale,
            _ => return None,
        })
    }
    fn canon(self) -> &'static str {
        match self {
            GeoFn::Segment => "Segment",
            GeoFn::Line => "Line",
            GeoFn::Ray => "Ray",
            GeoFn::Vector => "Vector",
            GeoFn::Circle => "Circle",
            GeoFn::Polygon => "Polygon",
            GeoFn::Midpoint => "Midpoint",
            GeoFn::Intersection => "Intersection",
            GeoFn::Rotate => "Rotate",
            GeoFn::Translate => "Translate",
            GeoFn::Reflect => "Reflect",
            GeoFn::Scale => "Scale",
        }
    }
}

#[derive(Clone, Debug)]
pub enum GeoArg {
    Pair(String, String),
    Name(String),
    Call(Box<ShapeExpr>),
    Expr(String),
}

#[derive(Clone, Debug)]
pub enum ShapeExpr {
    Named(String),
    Call(GeoFn, Vec<GeoArg>),
}

fn parse_geo_arg(raw: &str) -> GeoArg {
    let t = raw.trim();
    if let Some((x, y)) = split_tuple(t) {
        return GeoArg::Pair(x, y);
    }
    if is_ident(t) {
        return GeoArg::Name(t.to_string());
    }
    if let Some((name, _)) = parse_call(t) {
        if is_geo_name(&name) {
            if let Some(call) = parse_shape(t) {
                return GeoArg::Call(Box::new(call));
            }
        }
    }
    GeoArg::Expr(normalize_expr(t))
}

fn parse_shape(s: &str) -> Option<ShapeExpr> {
    let (raw_name, raw_args) = parse_call(s)?;
    let f = GeoFn::from_lower(&raw_name.to_ascii_lowercase())?;
    let args = raw_args.iter().map(|a| parse_geo_arg(a)).collect();
    Some(ShapeExpr::Call(f, args))
}

// ── Classified lines ────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub enum LineKind {
    Constant {
        name: String,
        expr: String,
    },
    Function {
        name: Option<String>,
        body: String,
    },
    FunctionY {
        body: String,
    },
    Implicit {
        body: String,
    },
    Region {
        body: String,
        op: String,
    },
    Parametric {
        name: Option<String>,
        xt: String,
        yt: String,
    },
    Polar {
        r: String,
    },
    Point {
        name: Option<String>,
        x: String,
        y: String,
    },
    Shape {
        name: Option<String>,
        shape: ShapeExpr,
    },
    Unknown,
}

#[derive(Clone, Debug)]
pub struct GraphLine {
    pub id: String,
    pub text: String,
    pub color: String,
    pub hidden: bool,
    pub dash: Option<Vec<f64>>,
    pub width: f64,
    pub point_radius: f64,
    pub slider: Option<SliderState>,
    pub kind: LineKind,
    pub error: Option<String>,
}

fn relation_side(src: &str, label: &str) -> Result<String, String> {
    let t = src.trim();
    if t.is_empty() {
        Err(format!(
            "Add something on the {label} side of the expression."
        ))
    } else {
        Ok(t.to_string())
    }
}

fn classify_item(text: &str, _item: &PresetItem) -> (LineKind, Option<String>) {
    let raw = text.trim();
    if raw.is_empty() {
        return (LineKind::Unknown, None);
    }
    let clean = normalize_math_chars(raw);
    let rel = find_top_level_relation(&clean);

    if let Some(rel) = rel {
        if rel.op == "=" {
            let lhs = rel.left.trim();
            let rhs = rel.right.trim();
            if is_ident(lhs) {
                let name = lhs.to_string();
                let right = match relation_side(rhs, "right") {
                    Ok(v) => v,
                    Err(e) => return (LineKind::Unknown, Some(e)),
                };
                if name == "y" {
                    return (
                        LineKind::Function {
                            name: None,
                            body: normalize_expr(&right),
                        },
                        None,
                    );
                }
                if name == "x" {
                    return (
                        LineKind::FunctionY {
                            body: normalize_expr(&right),
                        },
                        None,
                    );
                }
                if let Some((x, y)) = split_tuple(&right) {
                    let vars = free_vars(&format!("{x},{y}"));
                    if vars.contains("t") {
                        return (
                            LineKind::Parametric {
                                name: Some(name),
                                xt: x,
                                yt: y,
                            },
                            None,
                        );
                    }
                    return (
                        LineKind::Point {
                            name: Some(name),
                            x,
                            y,
                        },
                        None,
                    );
                }
                if let Some(shape) = parse_shape(&right) {
                    return (
                        LineKind::Shape {
                            name: Some(name),
                            shape,
                        },
                        None,
                    );
                }
                let expr = normalize_expr(&right);
                let vars = free_vars(&expr);
                if name == "r" && vars.contains("theta") && !vars.contains("t") {
                    return (LineKind::Polar { r: expr }, None);
                }
                if name == "t" || name == "theta" {
                    return (
                        LineKind::Unknown,
                        Some(format!("“{name}” is reserved. Try “y = …” or “r = …”.")),
                    );
                }
                if vars.contains("t") || vars.contains("theta") {
                    return (
                        LineKind::Unknown,
                        Some(
                            "“t” and “θ” only work in parametric curves like Orbit = (cos(t), sin(t)) or in r = f(θ)."
                                .into(),
                        ),
                    );
                }
                if vars.contains("y") {
                    let msg = if vars.contains("x") {
                        "Use “y = …” for a function of x, or write the full equation like x^2 + y^2 = 25."
                    } else {
                        "Use “x = …” for x written in terms of y."
                    };
                    return (LineKind::Unknown, Some(msg.into()));
                }
                if vars.contains("x") {
                    return (
                        LineKind::Function {
                            name: Some(name),
                            body: expr,
                        },
                        None,
                    );
                }
                return (LineKind::Constant { name, expr }, None);
            }
            if let Some((fname, args)) = parse_call(lhs) {
                if args.len() == 1 && args[0].trim() == "x" {
                    if let Ok(right) = relation_side(rhs, "right") {
                        return (
                            LineKind::Function {
                                name: Some(fname),
                                body: normalize_expr(&right),
                            },
                            None,
                        );
                    } else {
                        return (
                            LineKind::Unknown,
                            Some("Add something on the right side of the expression.".into()),
                        );
                    }
                }
                if is_ident(&fname) {
                    return (
                        LineKind::Unknown,
                        Some("Function definitions look like f(x) = x^2.".into()),
                    );
                }
            }
            // General equation → implicit curve.
            let left = match relation_side(lhs, "left") {
                Ok(v) => v,
                Err(e) => return (LineKind::Unknown, Some(e)),
            };
            let right = match relation_side(rhs, "right") {
                Ok(v) => v,
                Err(e) => return (LineKind::Unknown, Some(e)),
            };
            let l = normalize_expr(&left);
            let r = normalize_expr(&right);
            let vars = free_vars(&format!("{l},{r}"));
            if vars.contains("t") || vars.contains("theta") {
                return (
                    LineKind::Unknown,
                    Some("Equations can only use x and y (plus sliders).".into()),
                );
            }
            if !vars.contains("x") && !vars.contains("y") {
                return (
                    LineKind::Unknown,
                    Some(
                        "This has no x or y to graph. Try “y = …” or “a = 2” for a slider.".into(),
                    ),
                );
            }
            return (
                LineKind::Implicit {
                    body: format!("({l}) - ({r})"),
                },
                None,
            );
        }
        // Inequality → shaded region.
        let left = match relation_side(&rel.left, "left") {
            Ok(v) => v,
            Err(e) => return (LineKind::Unknown, Some(e)),
        };
        let right = match relation_side(&rel.right, "right") {
            Ok(v) => v,
            Err(e) => return (LineKind::Unknown, Some(e)),
        };
        let l = normalize_expr(&left);
        let r = normalize_expr(&right);
        let vars = free_vars(&format!("{l},{r}"));
        if vars.contains("t") || vars.contains("theta") {
            return (
                LineKind::Unknown,
                Some("Inequalities can only use x and y (plus sliders).".into()),
            );
        }
        if !vars.contains("x") && !vars.contains("y") {
            return (
                LineKind::Unknown,
                Some("Inequalities need x or y to shade a region.".into()),
            );
        }
        return (
            LineKind::Region {
                body: format!("({l}) - ({r})"),
                op: rel.op,
            },
            None,
        );
    }

    // No relation.
    if let Some((x, y)) = split_tuple(&clean) {
        let vars = free_vars(&format!("{x},{y}"));
        if vars.contains("t") {
            return (
                LineKind::Parametric {
                    name: None,
                    xt: x,
                    yt: y,
                },
                None,
            );
        }
        return (LineKind::Point { name: None, x, y }, None);
    }
    if let Some(shape) = parse_shape(&clean) {
        return (LineKind::Shape { name: None, shape }, None);
    }
    let expr = normalize_expr(&clean);
    let vars = free_vars(&expr);
    if vars.contains("t") {
        return (
            LineKind::Unknown,
            Some(
                "Parametric curves look like (cos(t), sin(t)) or Orbit = (cos(t), sin(t)).".into(),
            ),
        );
    }
    if vars.contains("theta") {
        return (
            LineKind::Unknown,
            Some("Polar curves look like r = 3 cos(4θ).".into()),
        );
    }
    if vars.contains("x") && vars.contains("y") {
        return (
            LineKind::Unknown,
            Some("Write an equation, like x^2 + y^2 = 25.".into()),
        );
    }
    if vars.contains("y") {
        return (
            LineKind::Unknown,
            Some("Did you mean x = … (for x in terms of y) or an equation like y^2 = x?".into()),
        );
    }
    if vars.contains("x") {
        return (
            LineKind::Function {
                name: None,
                body: expr,
            },
            None,
        );
    }
    (
        LineKind::Unknown,
        Some(
            "Bare constants don’t draw. Try “y = 2” for a horizontal line, or “a = 2” for a slider."
                .into(),
        ),
    )
}

pub fn parse_line(item: &PresetItem) -> GraphLine {
    let text = item.text.trim().to_string();
    let (kind, error) = classify_item(&text, item);
    let mut line = GraphLine {
        id: item.id.clone(),
        text,
        color: if item.color.is_empty() {
            "#3B63F6".into()
        } else {
            item.color.clone()
        },
        hidden: item.hidden,
        dash: item.dash.clone(),
        width: item.line_width,
        point_radius: item.point_radius,
        slider: item.slider.as_ref().map(|s| SliderState {
            name: String::new(),
            min: s.min,
            max: s.max,
            step: s.step,
            value: s.value,
            speed: s.speed,
            looping: s.looping,
            animate: s.animate,
        }),
        kind,
        error,
    };
    if let LineKind::Constant { name, .. } = &line.kind {
        if let Some(sl) = &mut line.slider {
            sl.name = name.clone();
        }
    }
    line
}

pub fn parse_preset(preset: &Preset) -> Vec<GraphLine> {
    preset.items.iter().map(parse_line).collect()
}

// ── Scene output ────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum InfoKind {
    #[default]
    Empty,
    Number,
    Geometry,
    Curve,
    Unknown,
}

#[derive(Clone, Debug, Default)]
pub struct LineInfo {
    pub kind: InfoKind,
    pub error: Option<String>,
    pub derived: Option<String>,
    pub value: Option<f64>,
    pub name: Option<String>,
    pub direct: bool,
    pub draggable: bool,
    pub object_type: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PointHandle {
    pub item_id: String,
    pub x: f64,
    pub y: f64,
    pub color: String,
    pub radius: f64,
    pub draggable: bool,
}

#[derive(Clone, Debug)]
pub enum Draw {
    Polyline {
        points: Vec<(f64, f64)>,
        color: String,
        width: f64,
        dash: Option<Vec<f64>>,
        closed: bool,
        fill: bool,
    },
    Dot {
        x: f64,
        y: f64,
        r: f64,
        color: String,
        label: Option<String>,
    },
}

/// Extra drawable primitives used by Studio/Library renderers. Kept separate
/// from the legacy [`Draw`] enum so existing trainer/CLI renderers keep their
/// exhaustive matches working while Studio gets full vector/region/label output.
#[derive(Clone, Debug)]
pub enum ExtraDraw {
    Segments {
        segments: Vec<((f64, f64), (f64, f64))>,
        color: String,
        width: f64,
        dash: Option<Vec<f64>>,
    },
    RegionCells {
        x0: f64,
        y0: f64,
        cw: f64,
        ch: f64,
        cols: usize,
        rows: usize,
        mask: Vec<bool>,
        color: String,
        opacity: f64,
    },
    Vector {
        a: (f64, f64),
        b: (f64, f64),
        color: String,
        width: f64,
        dash: Option<Vec<f64>>,
    },
    Label {
        x: f64,
        y: f64,
        text: String,
        color: String,
    },
}

#[derive(Clone, Debug, Default)]
pub struct GraphScene {
    pub draws: Vec<Draw>,
    pub extras_back: Vec<ExtraDraw>,
    pub extras_front: Vec<ExtraDraw>,
    pub values: BTreeMap<String, f64>,
    pub errors: Vec<String>,
    pub infos: Vec<LineInfo>,
    pub points: Vec<PointHandle>,
}

// ── Geometry value ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
enum Geom {
    Point(f64, f64),
    Segment((f64, f64), (f64, f64)),
    Line((f64, f64), (f64, f64)),
    Ray((f64, f64), (f64, f64)),
    Vector((f64, f64), (f64, f64)),
    Circle { center: (f64, f64), r: f64 },
    Polygon(Vec<(f64, f64)>),
}

impl Geom {
    fn type_name(&self) -> &'static str {
        match self {
            Geom::Point(..) => "point",
            Geom::Segment(..) => "segment",
            Geom::Line(..) => "line",
            Geom::Ray(..) => "ray",
            Geom::Vector(..) => "vector",
            Geom::Circle { .. } => "circle",
            Geom::Polygon(..) => "polygon",
        }
    }
}

fn polygon_area(pts: &[(f64, f64)]) -> f64 {
    let mut s = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        s += a.0 * b.1 - b.0 * a.1;
    }
    s / 2.0
}

fn polygon_perimeter(pts: &[(f64, f64)]) -> f64 {
    let mut s = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        s += (b.0 - a.0).hypot(b.1 - a.1);
    }
    s
}

fn geometry_meta(obj: &Geom) -> String {
    match obj {
        Geom::Point(x, y) => format!("({}, {})", fmt_num(*x, 2), fmt_num(*y, 2)),
        Geom::Circle { r, .. } => format!(
            "r = {} · area = {}",
            fmt_num(*r, 2),
            fmt_num(std::f64::consts::PI * r * r, 2)
        ),
        Geom::Polygon(pts) => format!(
            "area = {} · perimeter = {}",
            fmt_num(polygon_area(pts).abs(), 2),
            fmt_num(polygon_perimeter(pts), 2)
        ),
        Geom::Segment(a, b) => {
            format!("length = {}", fmt_num((b.0 - a.0).hypot(b.1 - a.1), 2))
        }
        Geom::Vector(a, b) => {
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            format!(
                "⟨{}, {}⟩ · length = {}",
                fmt_num(dx, 2),
                fmt_num(dy, 2),
                fmt_num(dx.hypot(dy), 2)
            )
        }
        Geom::Line(a, b) => {
            let dx = b.0 - a.0;
            let dy = b.1 - a.1;
            if dx.abs() < 1e-10 {
                return format!("x = {}", fmt_num(a.0, 2));
            }
            let m = dy / dx;
            let c = a.1 - m * a.0;
            format!(
                "y = {}x {} {}",
                fmt_num(m, 2),
                if c >= 0.0 { '+' } else { '−' },
                fmt_num(c.abs(), 2)
            )
        }
        Geom::Ray(..) => "ray".into(),
    }
}

fn map_geom<F: Fn(f64, f64) -> (f64, f64) + Copy>(obj: &Geom, f: F, radius_scale: f64) -> Geom {
    match obj {
        Geom::Point(x, y) => {
            let q = f(*x, *y);
            Geom::Point(q.0, q.1)
        }
        Geom::Segment(a, b) => Geom::Segment(f(a.0, a.1), f(b.0, b.1)),
        Geom::Line(a, b) => Geom::Line(f(a.0, a.1), f(b.0, b.1)),
        Geom::Ray(a, b) => Geom::Ray(f(a.0, a.1), f(b.0, b.1)),
        Geom::Vector(a, b) => Geom::Vector(f(a.0, a.1), f(b.0, b.1)),
        Geom::Circle { center, r } => Geom::Circle {
            center: f(center.0, center.1),
            r: (*r * radius_scale).abs(),
        },
        Geom::Polygon(pts) => Geom::Polygon(pts.iter().map(|&(x, y)| f(x, y)).collect()),
    }
}

fn cross2(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn line_param_allowed(kind: &str, t: f64) -> bool {
    match kind {
        "segment" => (-1e-9..=1.0 + 1e-9).contains(&t),
        "ray" => t >= -1e-9,
        _ => true,
    }
}

fn line_like(obj: &Geom) -> Option<((f64, f64), (f64, f64), &'static str)> {
    match obj {
        Geom::Line(a, b) => Some((*a, *b, "line")),
        Geom::Segment(a, b) => Some((*a, *b, "segment")),
        Geom::Ray(a, b) => Some((*a, *b, "ray")),
        _ => None,
    }
}

fn intersect_objects(o1: &Geom, o2: &Geom) -> Result<(f64, f64), String> {
    let l1 = line_like(o1);
    let l2 = line_like(o2);
    if let (Some((p, q, k1)), Some((r, s, k2))) = (l1, l2) {
        let rv = (q.0 - p.0, q.1 - p.1);
        let sv = (s.0 - r.0, s.1 - r.1);
        let den = cross2(rv, sv);
        if den.abs() < 1e-10 {
            return Err("These lines are parallel — they do not intersect.".into());
        }
        let qp = (r.0 - p.0, r.1 - p.1);
        let t = cross2(qp, sv) / den;
        let u = cross2(qp, rv) / den;
        if !line_param_allowed(k1, t) || !line_param_allowed(k2, u) {
            return Err("The segments/rays do not meet inside their allowed range.".into());
        }
        return Ok((p.0 + rv.0 * t, p.1 + rv.1 * t));
    }
    let line_circle = match (l1, o1, o2) {
        (Some(l), _, Geom::Circle { center, r }) => Some((l, *center, *r)),
        _ => None,
    }
    .or_else(|| match (l2, o2, o1) {
        (Some(l), _, Geom::Circle { center, r }) => Some((l, *center, *r)),
        _ => None,
    });
    if let Some(((p, q, kind), c, r)) = line_circle {
        let rv = (q.0 - p.0, q.1 - p.1);
        let fx = p.0 - c.0;
        let fy = p.1 - c.1;
        let aa = rv.0 * rv.0 + rv.1 * rv.1;
        if aa < 1e-12 {
            return Err("The line needs two different points.".into());
        }
        let bb = 2.0 * (fx * rv.0 + fy * rv.1);
        let cc = fx * fx + fy * fy - r * r;
        let disc = bb * bb - 4.0 * aa * cc;
        if disc < -1e-9 {
            return Err("The line and circle do not intersect.".into());
        }
        let sq = disc.max(0.0).sqrt();
        let mut ts = [(-bb - sq) / (2.0 * aa), (-bb + sq) / (2.0 * aa)];
        ts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for t in ts {
            if line_param_allowed(kind, t) {
                return Ok((p.0 + rv.0 * t, p.1 + rv.1 * t));
            }
        }
        return Err("The segment/ray does not meet the circle.".into());
    }
    if let (Geom::Circle { center: c1, r: r1 }, Geom::Circle { center: c2, r: r2 }) = (o1, o2) {
        let dx = c2.0 - c1.0;
        let dy = c2.1 - c1.1;
        let d = dx.hypot(dy);
        if d < 1e-9 {
            return Err("Concentric circles do not have isolated intersection points.".into());
        }
        if d > r1 + r2 + 1e-9 || d < (r1 - r2).abs() - 1e-9 {
            return Err("The circles do not intersect.".into());
        }
        let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
        let h2 = r1 * r1 - a * a;
        let mx = c1.0 + a * dx / d;
        let my = c1.1 + a * dy / d;
        if h2 <= 1e-12 {
            return Ok((mx, my));
        }
        let h = h2.sqrt();
        let rx = -dy * h / d;
        let ry = dx * h / d;
        let p_a = (mx + rx, my + ry);
        let p_b = (mx - rx, my - ry);
        return if p_a.0 < p_b.0 - 1e-9 || ((p_a.0 - p_b.0).abs() <= 1e-9 && p_a.1 <= p_b.1) {
            Ok(p_a)
        } else {
            Ok(p_b)
        };
    }
    Err("Intersection() expects lines, segments, rays or circles.".into())
}

enum ArgVal {
    Num(f64),
    Obj(Geom),
}

struct SceneBuilder<'a> {
    lines: &'a [GraphLine],
    slider_values: &'a BTreeMap<String, f64>,
    infos: Vec<LineInfo>,
    values: BTreeMap<String, f64>,
    numeric_defs: BTreeMap<String, usize>,
    resolved: BTreeSet<String>,
    resolving: BTreeSet<String>,
    geo_defs: BTreeMap<String, usize>,
    geo_cache: BTreeMap<String, Result<Geom, String>>,
    geo_visiting: BTreeSet<String>,
    points: Vec<PointHandle>,
}

impl<'a> SceneBuilder<'a> {
    fn new(lines: &'a [GraphLine], slider_values: &'a BTreeMap<String, f64>) -> Self {
        let mut infos = Vec::with_capacity(lines.len());
        for line in lines {
            let mut info = LineInfo::default();
            info.kind = match &line.kind {
                LineKind::Constant { .. } => InfoKind::Number,
                LineKind::Point { .. } | LineKind::Shape { .. } => InfoKind::Geometry,
                LineKind::Function { .. }
                | LineKind::FunctionY { .. }
                | LineKind::Implicit { .. }
                | LineKind::Region { .. }
                | LineKind::Parametric { .. }
                | LineKind::Polar { .. } => InfoKind::Curve,
                LineKind::Unknown => {
                    if line.text.trim().is_empty() {
                        InfoKind::Empty
                    } else {
                        InfoKind::Unknown
                    }
                }
            };
            if let Some(err) = &line.error {
                info.error = Some(err.clone());
            }
            infos.push(info);
        }
        Self {
            lines,
            slider_values,
            infos,
            values: BTreeMap::new(),
            numeric_defs: BTreeMap::new(),
            resolved: BTreeSet::new(),
            resolving: BTreeSet::new(),
            geo_defs: BTreeMap::new(),
            geo_cache: BTreeMap::new(),
            geo_visiting: BTreeSet::new(),
            points: Vec::new(),
        }
    }

    fn assert_numbers(&self, expr: &str) -> Result<(), String> {
        for v in free_vars(expr) {
            if self.numeric_defs.contains_key(&v) && !self.values.contains_key(&v) {
                return Err(format!("“{v}” isn't defined correctly."));
            }
        }
        Ok(())
    }

    fn scalar_eval(&self, expr: &str) -> Result<f64, String> {
        self.assert_numbers(expr)?;
        eval_expr_with(expr, &self.values)
    }

    fn eval_with_extra(&self, expr: &str, extras: &[(&str, f64)]) -> Result<f64, String> {
        let mut vars = self.values.clone();
        vars.entry("phi".to_string()).or_insert(1.618033988749895);
        for (k, v) in extras {
            vars.insert((*k).to_string(), *v);
        }
        eval_expr(expr, &vars).map_err(translate_eval_error)
    }

    fn resolve_all_numeric(&mut self) {
        let mut names = Vec::new();
        for (idx, line) in self.lines.iter().enumerate() {
            if let LineKind::Constant { name, .. } = &line.kind {
                if self.infos[idx].error.is_none() && !name.is_empty() {
                    self.numeric_defs.insert(name.clone(), idx);
                    names.push(name.clone());
                }
            }
        }
        for name in names {
            let _ = self.resolve_numeric(&name);
        }
    }

    fn resolve_numeric(&mut self, name: &str) -> Result<(), String> {
        if self.resolved.contains(name) {
            return Ok(());
        }
        if self.resolving.contains(name) {
            return Err(format!("“{name}” depends on itself."));
        }
        let Some(&idx) = self.numeric_defs.get(name) else {
            return Err(format!("Unknown symbol “{name}”."));
        };
        if let Some(e) = self.infos[idx].error.clone() {
            return Err(e);
        }
        let expr = match &self.lines[idx].kind {
            LineKind::Constant { expr, .. } => expr.clone(),
            _ => return Err(format!("Unknown symbol “{name}”.")),
        };
        let vars = free_vars(&expr);
        let deps: Vec<String> = vars
            .iter()
            .filter(|v| self.numeric_defs.contains_key(*v))
            .cloned()
            .collect();
        if let Some(u) = vars
            .iter()
            .find(|v| !self.numeric_defs.contains_key(*v) && !is_builtin(v))
            .cloned()
        {
            let err = format!("Unknown symbol “{u}”. Define it first with {u} = 1.");
            self.infos[idx].error = Some(err.clone());
            return Err(err);
        }
        self.resolving.insert(name.to_string());
        for dep in &deps {
            if let Err(e) = self.resolve_numeric(dep) {
                self.resolving.remove(name);
                let msg = self.infos[idx].error.clone().unwrap_or(e);
                self.infos[idx].error = Some(msg.clone());
                return Err(msg);
            }
        }
        let direct = deps.is_empty();
        let result: Result<(bool, f64), String> = if direct {
            match eval_expr_with(&expr, &BTreeMap::new()) {
                Ok(literal) if literal.is_finite() => {
                    let line = &self.lines[idx];
                    let (min, max) = line
                        .slider
                        .as_ref()
                        .map(|s| (s.min, s.max))
                        .unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
                    let raw = self
                        .slider_values
                        .get(name)
                        .copied()
                        .or_else(|| line.slider.as_ref().map(|s| s.value));
                    let val = match raw {
                        Some(v) if v.is_finite() => v.max(min).min(max),
                        _ => literal,
                    };
                    if val.is_finite() {
                        Ok((true, val))
                    } else {
                        Err("This does not evaluate to a finite number.".into())
                    }
                }
                Ok(_) => Err("This does not evaluate to a finite number.".into()),
                Err(e) => Err(e),
            }
        } else {
            match eval_expr_with(&expr, &self.values) {
                Ok(v) if v.is_finite() => Ok((false, v)),
                Ok(_) => Err("This does not evaluate to a finite number.".into()),
                Err(e) => Err(e),
            }
        };
        self.resolving.remove(name);
        match result {
            Ok((is_direct, val)) => {
                self.values.insert(name.to_string(), val);
                self.resolved.insert(name.to_string());
                let info = &mut self.infos[idx];
                info.kind = InfoKind::Number;
                info.error = None;
                info.direct = is_direct;
                info.value = Some(val);
                info.name = Some(name.to_string());
                info.derived = Some(format!("{} = {}", name, fmt_num(val, 4)));
                Ok(())
            }
            Err(e) => {
                self.infos[idx].error = Some(e.clone());
                Err(e)
            }
        }
    }

    fn resolve_all_geo(&mut self) {
        let mut names = Vec::new();
        for (idx, line) in self.lines.iter().enumerate() {
            if self.infos[idx].error.is_some() {
                continue;
            }
            match &line.kind {
                LineKind::Point { name: Some(n), .. } | LineKind::Shape { name: Some(n), .. } => {
                    self.geo_defs.insert(n.clone(), idx);
                    names.push(n.clone());
                }
                _ => {}
            }
        }
        for name in names {
            let _ = self.get_geo(&name);
        }
    }

    fn build_point(&self, x: &str, y: &str) -> Result<Geom, String> {
        let xv = self.scalar_eval(x)?;
        let yv = self.scalar_eval(y)?;
        if !xv.is_finite() || !yv.is_finite() {
            return Err("Point coordinates must be finite numbers.".into());
        }
        Ok(Geom::Point(xv, yv))
    }

    fn get_geo(&mut self, name: &str) -> Result<Geom, String> {
        if let Some(entry) = self.geo_cache.get(name) {
            return entry.clone();
        }
        if self.geo_visiting.contains(name) {
            return Err(format!("“{name}” refers to itself."));
        }
        let Some(&idx) = self.geo_defs.get(name) else {
            return Err(format!("Unknown shape “{name}”."));
        };
        if let Some(e) = self.infos[idx].error.clone() {
            return Err(e);
        }
        self.geo_visiting.insert(name.to_string());
        let res = match &self.lines[idx].kind {
            LineKind::Point { x, y, .. } => {
                let x = x.clone();
                let y = y.clone();
                self.build_point(&x, &y)
            }
            LineKind::Shape { shape, .. } => {
                let shape = shape.clone();
                self.eval_shape(&shape)
            }
            _ => Err(format!("Unknown shape “{name}”.")),
        };
        self.geo_visiting.remove(name);
        if let Err(e) = &res {
            self.infos[idx].error = Some(e.clone());
        }
        self.geo_cache.insert(name.to_string(), res.clone());
        res
    }

    fn eval_shape(&mut self, shape: &ShapeExpr) -> Result<Geom, String> {
        match shape {
            ShapeExpr::Named(n) => self.get_geo(n),
            ShapeExpr::Call(f, args) => self.eval_geo_call(*f, args),
        }
    }

    fn eval_arg(&mut self, arg: &GeoArg) -> Result<ArgVal, String> {
        match arg {
            GeoArg::Pair(x, y) => {
                let p = self.build_point(x, y)?;
                Ok(ArgVal::Obj(p))
            }
            GeoArg::Name(n) => {
                if self.geo_defs.contains_key(n) {
                    let g = self.get_geo(n)?;
                    Ok(ArgVal::Obj(g))
                } else {
                    let v = self.scalar_eval(n)?;
                    Ok(ArgVal::Num(v))
                }
            }
            GeoArg::Call(call) => {
                let g = self.eval_shape(call)?;
                Ok(ArgVal::Obj(g))
            }
            GeoArg::Expr(e) => {
                let v = self.scalar_eval(e)?;
                Ok(ArgVal::Num(v))
            }
        }
    }

    fn arg_point(&mut self, arg: &GeoArg, canon: &str, label: &str) -> Result<(f64, f64), String> {
        match self.eval_arg(arg)? {
            ArgVal::Obj(Geom::Point(x, y)) => Ok((x, y)),
            _ => Err(format!("{canon}() expected {label}.")),
        }
    }

    fn arg_obj(&mut self, arg: &GeoArg, message: &str) -> Result<Geom, String> {
        match self.eval_arg(arg)? {
            ArgVal::Obj(g) => Ok(g),
            ArgVal::Num(_) => Err(message.to_string()),
        }
    }

    fn arg_num(&mut self, arg: &GeoArg, message: &str) -> Result<f64, String> {
        match self.eval_arg(arg)? {
            ArgVal::Num(v) => Ok(v),
            ArgVal::Obj(_) => Err(message.to_string()),
        }
    }

    fn need(&self, got: usize, min: usize, max: usize, canon: &str) -> Result<(), String> {
        if got < min || got > max {
            return Err(if min == max {
                format!(
                    "{canon}() takes {min} argument{}.",
                    if min == 1 { "" } else { "s" }
                )
            } else {
                format!("{canon}() takes {min}–{max} arguments.")
            });
        }
        Ok(())
    }

    fn eval_geo_call(&mut self, f: GeoFn, args: &[GeoArg]) -> Result<Geom, String> {
        let canon = f.canon();
        match f {
            GeoFn::Segment | GeoFn::Line | GeoFn::Ray => {
                self.need(args.len(), 2, 2, canon)?;
                let a = self.arg_point(&args[0], canon, "two points")?;
                let b = self.arg_point(&args[1], canon, "two points")?;
                Ok(match f {
                    GeoFn::Segment => Geom::Segment(a, b),
                    GeoFn::Line => Geom::Line(a, b),
                    _ => Geom::Ray(a, b),
                })
            }
            GeoFn::Vector => {
                self.need(args.len(), 1, 2, canon)?;
                if args.len() == 1 {
                    let b = self.arg_point(&args[0], canon, "a point")?;
                    Ok(Geom::Vector((0.0, 0.0), b))
                } else {
                    let a = self.arg_point(&args[0], canon, "two points")?;
                    let b = self.arg_point(&args[1], canon, "two points")?;
                    Ok(Geom::Vector(a, b))
                }
            }
            GeoFn::Midpoint => {
                self.need(args.len(), 2, 2, canon)?;
                let a = self.arg_point(&args[0], canon, "two points")?;
                let b = self.arg_point(&args[1], canon, "two points")?;
                Ok(Geom::Point((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0))
            }
            GeoFn::Intersection => {
                self.need(args.len(), 2, 2, canon)?;
                let g1 = self.arg_obj(
                    &args[0],
                    "Intersection() expects lines, segments, rays or circles.",
                )?;
                let g2 = self.arg_obj(
                    &args[1],
                    "Intersection() expects lines, segments, rays or circles.",
                )?;
                let (x, y) = intersect_objects(&g1, &g2)?;
                Ok(Geom::Point(x, y))
            }
            GeoFn::Circle => {
                self.need(args.len(), 2, 2, canon)?;
                let c = self.arg_point(&args[0], canon, "a center point")?;
                let r = match self.eval_arg(&args[1])? {
                    ArgVal::Obj(Geom::Point(x, y)) => (x - c.0).hypot(y - c.1),
                    ArgVal::Num(v) => v,
                    ArgVal::Obj(_) => {
                        return Err("Circle() needs a radius or a point on the circle.".into())
                    }
                };
                if !r.is_finite() {
                    return Err("Circle radius must be finite.".into());
                }
                if r <= 0.0 {
                    return Err("Circle radius must be greater than 0.".into());
                }
                Ok(Geom::Circle { center: c, r })
            }
            GeoFn::Polygon => {
                self.need(args.len(), 3, 24, canon)?;
                let mut pts = Vec::with_capacity(args.len());
                for (i, a) in args.iter().enumerate() {
                    let p = self.arg_point(a, canon, &format!("point {}", i + 1))?;
                    pts.push(p);
                }
                Ok(Geom::Polygon(pts))
            }
            GeoFn::Rotate => {
                self.need(args.len(), 2, 3, canon)?;
                let obj =
                    self.arg_obj(&args[0], "Rotate() needs a point, shape or curve first.")?;
                let angle = self.arg_num(
                    &args[1],
                    "Rotation angle must be a number (use ° for degrees).",
                )?;
                let center = if args.len() >= 3 {
                    self.arg_point(&args[2], canon, "a center point")?
                } else {
                    (0.0, 0.0)
                };
                let (sn, cs) = angle.sin_cos();
                Ok(map_geom(
                    &obj,
                    |x, y| {
                        let dx = x - center.0;
                        let dy = y - center.1;
                        (center.0 + dx * cs - dy * sn, center.1 + dx * sn + dy * cs)
                    },
                    1.0,
                ))
            }
            GeoFn::Translate => {
                self.need(args.len(), 2, 3, canon)?;
                let obj = self.arg_obj(&args[0], "Translate() needs a point or shape first.")?;
                let (dx, dy) = if args.len() == 2 {
                    self.arg_point(&args[1], canon, "a translation vector like (2, 1)")?
                } else {
                    let a = self.arg_point(&args[1], canon, "two points")?;
                    let b = self.arg_point(&args[2], canon, "two points")?;
                    (b.0 - a.0, b.1 - a.1)
                };
                Ok(map_geom(&obj, |x, y| (x + dx, y + dy), 1.0))
            }
            GeoFn::Reflect => {
                self.need(args.len(), 2, 3, canon)?;
                let obj = self.arg_obj(&args[0], "Reflect() needs a point or shape first.")?;
                let (a, b) = if args.len() == 3 {
                    (
                        self.arg_point(&args[1], canon, "two points on the mirror line")?,
                        self.arg_point(&args[2], canon, "two points on the mirror line")?,
                    )
                } else {
                    let line_obj = self.arg_obj(
                        &args[1],
                        "Reflect() needs a line, or two points for the mirror line.",
                    )?;
                    match line_obj {
                        Geom::Line(p, q) | Geom::Segment(p, q) | Geom::Ray(p, q) => (p, q),
                        _ => {
                            return Err(
                                "Reflect() needs a line, or two points for the mirror line.".into(),
                            )
                        }
                    }
                };
                let dx = b.0 - a.0;
                let dy = b.1 - a.1;
                let len2 = dx * dx + dy * dy;
                if len2 < 1e-14 {
                    return Err("The mirror line needs two different points.".into());
                }
                Ok(map_geom(
                    &obj,
                    |x, y| {
                        let t = ((x - a.0) * dx + (y - a.1) * dy) / len2;
                        let px = a.0 + t * dx;
                        let py = a.1 + t * dy;
                        (2.0 * px - x, 2.0 * py - y)
                    },
                    1.0,
                ))
            }
            GeoFn::Scale => {
                self.need(args.len(), 2, 3, canon)?;
                let obj = self.arg_obj(&args[0], "Scale() needs a point or shape first.")?;
                let k = self.arg_num(&args[1], "Scale factor must be a number.")?;
                if !k.is_finite() {
                    return Err("Scale factor must be a number.".into());
                }
                let center = if args.len() >= 3 {
                    self.arg_point(&args[2], canon, "a center point")?
                } else {
                    (0.0, 0.0)
                };
                Ok(map_geom(
                    &obj,
                    |x, y| (center.0 + (x - center.0) * k, center.1 + (y - center.1) * k),
                    k.abs(),
                ))
            }
        }
    }

    fn is_literal_point_coords(&self, x: &str, y: &str) -> bool {
        let mut vars = free_vars(x);
        vars.extend(free_vars(y));
        vars.iter()
            .all(|v| !self.numeric_defs.contains_key(v) && is_builtin(v))
    }

    fn point_label(&self, name: Option<&str>, x: f64, y: f64) -> String {
        let coords = format!("({}, {})", fmt_coord(x), fmt_coord(y));
        match name {
            Some(n) => format!("{n} {coords}"),
            None => coords,
        }
    }

    fn compile(mut self, view: (f64, f64, f64, f64)) -> GraphScene {
        let (xmin, xmax, ymin, ymax) = view;
        self.resolve_all_numeric();
        self.resolve_all_geo();

        let mut regions: Vec<ExtraDraw> = Vec::new();
        let mut implicits: Vec<Draw> = Vec::new();
        let mut implicit_extras: Vec<ExtraDraw> = Vec::new();
        let mut fills: Vec<Draw> = Vec::new();
        let mut curves: Vec<Draw> = Vec::new();
        let mut curve_extras: Vec<ExtraDraw> = Vec::new();
        let mut strokes: Vec<Draw> = Vec::new();
        let mut stroke_extras: Vec<ExtraDraw> = Vec::new();
        let mut points: Vec<Draw> = Vec::new();

        for idx in 0..self.lines.len() {
            let line = self.lines[idx].clone();
            if self.infos[idx].error.is_some() {
                continue;
            }
            match &line.kind {
                LineKind::Constant { .. } => {}
                LineKind::Point { name, x, y } => {
                    let res = match name {
                        Some(n) => self.get_geo(n),
                        None => self.build_point(x, y),
                    };
                    match res {
                        Err(e) => self.infos[idx].error = Some(e),
                        Ok(obj) => {
                            if let Geom::Point(px, py) = obj {
                                let literal = self.is_literal_point_coords(x, y);
                                {
                                    let info = &mut self.infos[idx];
                                    info.kind = InfoKind::Geometry;
                                    info.object_type = Some("point".into());
                                    info.name = name.clone();
                                    info.draggable = literal;
                                    info.derived = None;
                                }
                                if !line.hidden {
                                    let label = self.point_label(name.as_deref(), px, py);
                                    points.push(Draw::Dot {
                                        x: px,
                                        y: py,
                                        r: line.point_radius,
                                        color: line.color.clone(),
                                        label: Some(label),
                                    });
                                    self.points.push(PointHandle {
                                        item_id: line.id.clone(),
                                        x: px,
                                        y: py,
                                        color: line.color.clone(),
                                        radius: line.point_radius,
                                        draggable: literal,
                                    });
                                }
                            } else {
                                self.infos[idx].error =
                                    Some("Point coordinates must be finite numbers.".into());
                            }
                        }
                    }
                }
                LineKind::Shape { name, shape } => {
                    let res = match name {
                        Some(n) => self.get_geo(n),
                        None => {
                            let sh = shape.clone();
                            self.eval_shape(&sh)
                        }
                    };
                    match res {
                        Err(e) => {
                            if self.infos[idx].error.is_none() {
                                self.infos[idx].error = Some(e);
                            }
                        }
                        Ok(obj) => {
                            let meta = geometry_meta(&obj);
                            let is_point = matches!(obj, Geom::Point(..));
                            {
                                let info = &mut self.infos[idx];
                                info.kind = InfoKind::Geometry;
                                info.object_type = Some(obj.type_name().into());
                                info.name = name.clone();
                                info.draggable = false;
                                info.derived = if is_point { None } else { Some(meta) };
                            }
                            if !line.hidden {
                                push_geom(
                                    &obj,
                                    &line,
                                    name.as_deref(),
                                    view,
                                    &mut fills,
                                    &mut strokes,
                                    &mut stroke_extras,
                                    &mut points,
                                    &mut self.points,
                                );
                            }
                        }
                    }
                }
                LineKind::Function { name, body } => {
                    if let Err(e) = self.assert_numbers(body) {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    let n = 480usize;
                    let span = (xmax - xmin).max(1e-6);
                    let yspan = (ymax - ymin).abs().max(1.0);
                    let mut line_curves: Vec<Draw> = Vec::new();
                    let mut pts: Vec<(f64, f64)> = Vec::new();
                    let mut first_err: Option<String> = None;
                    let mut drawn = false;
                    let mut prev_y: Option<f64> = None;
                    let flush =
                        |pts: &mut Vec<(f64, f64)>, drawn: &mut bool, out: &mut Vec<Draw>| {
                            if pts.len() > 1 {
                                out.push(Draw::Polyline {
                                    points: std::mem::take(pts),
                                    color: line.color.clone(),
                                    width: line.width,
                                    dash: line.dash.clone(),
                                    closed: false,
                                    fill: false,
                                });
                                *drawn = true;
                            } else {
                                pts.clear();
                            }
                        };
                    for i in 0..=n {
                        let x = xmin + span * i as f64 / n as f64;
                        match self.eval_with_extra(body, &[("x", x)]) {
                            Ok(y) if y.is_finite() && y.abs() < yspan * 200.0 => {
                                if let Some(py) = prev_y {
                                    if (y - py).abs() > yspan * 40.0 {
                                        flush(&mut pts, &mut drawn, &mut line_curves);
                                    }
                                }
                                prev_y = Some(y);
                                pts.push((x, y));
                            }
                            Ok(_) => {
                                flush(&mut pts, &mut drawn, &mut line_curves);
                                prev_y = None;
                            }
                            Err(e) => {
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                                flush(&mut pts, &mut drawn, &mut line_curves);
                                prev_y = None;
                            }
                        }
                    }
                    flush(&mut pts, &mut drawn, &mut line_curves);
                    if !drawn {
                        if let Some(e) = first_err {
                            self.infos[idx].error = Some(e);
                        }
                    } else if !line.hidden {
                        if let Some(nm) = name {
                            for k in 0..18 {
                                let frac = 0.025 + k as f64 * 0.022;
                                let x = xmax - (xmax - xmin) * frac;
                                if let Ok(y) = self.eval_with_extra(body, &[("x", x)]) {
                                    if y.is_finite()
                                        && x >= xmin
                                        && x <= xmax
                                        && y >= ymin
                                        && y <= ymax
                                    {
                                        curve_extras.push(ExtraDraw::Label {
                                            x,
                                            y,
                                            text: nm.clone(),
                                            color: line.color.clone(),
                                        });
                                        break;
                                    }
                                }
                            }
                        }
                        curves.extend(line_curves);
                    }
                }
                LineKind::FunctionY { body } => {
                    if let Err(e) = self.assert_numbers(body) {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    let n = 480usize;
                    let span = (ymax - ymin).max(1e-6);
                    let xspan = (xmax - xmin).abs().max(1.0);
                    let mut line_curves: Vec<Draw> = Vec::new();
                    let mut pts: Vec<(f64, f64)> = Vec::new();
                    let mut first_err: Option<String> = None;
                    let mut drawn = false;
                    let mut prev_x: Option<f64> = None;
                    let flush =
                        |pts: &mut Vec<(f64, f64)>, drawn: &mut bool, out: &mut Vec<Draw>| {
                            if pts.len() > 1 {
                                out.push(Draw::Polyline {
                                    points: std::mem::take(pts),
                                    color: line.color.clone(),
                                    width: line.width,
                                    dash: line.dash.clone(),
                                    closed: false,
                                    fill: false,
                                });
                                *drawn = true;
                            } else {
                                pts.clear();
                            }
                        };
                    for i in 0..=n {
                        let y = ymin + span * i as f64 / n as f64;
                        match self.eval_with_extra(body, &[("y", y)]) {
                            Ok(x) if x.is_finite() && x.abs() < xspan * 200.0 => {
                                if let Some(px) = prev_x {
                                    if (x - px).abs() > xspan * 40.0 {
                                        flush(&mut pts, &mut drawn, &mut line_curves);
                                    }
                                }
                                prev_x = Some(x);
                                pts.push((x, y));
                            }
                            Ok(_) => {
                                flush(&mut pts, &mut drawn, &mut line_curves);
                                prev_x = None;
                            }
                            Err(e) => {
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                                flush(&mut pts, &mut drawn, &mut line_curves);
                                prev_x = None;
                            }
                        }
                    }
                    flush(&mut pts, &mut drawn, &mut line_curves);
                    if !drawn {
                        if let Some(e) = first_err {
                            self.infos[idx].error = Some(e);
                        }
                    } else if !line.hidden {
                        curves.extend(line_curves);
                    }
                }
                LineKind::Parametric { name, xt, yt } => {
                    if let Err(e) = self
                        .assert_numbers(xt)
                        .and_then(|_| self.assert_numbers(yt))
                    {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    let n = 840usize;
                    let mut pts = Vec::new();
                    let mut first_err: Option<String> = None;
                    for i in 0..=n {
                        let t = std::f64::consts::TAU * i as f64 / n as f64;
                        match (
                            self.eval_with_extra(xt, &[("t", t)]),
                            self.eval_with_extra(yt, &[("t", t)]),
                        ) {
                            (Ok(x), Ok(y)) if x.is_finite() && y.is_finite() => pts.push((x, y)),
                            (Err(e), _) | (_, Err(e)) => {
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                            }
                            _ => {}
                        }
                    }
                    if pts.len() > 1 {
                        if !line.hidden {
                            curves.push(Draw::Polyline {
                                points: pts.clone(),
                                color: line.color.clone(),
                                width: line.width,
                                dash: line.dash.clone(),
                                closed: true,
                                fill: false,
                            });
                            if let Some(nm) = name {
                                let anchor = pts
                                    .iter()
                                    .find(|(x, y)| {
                                        *x >= xmin && *x <= xmax && *y >= ymin && *y <= ymax
                                    })
                                    .copied();
                                if let Some((ax, ay)) = anchor {
                                    curve_extras.push(ExtraDraw::Label {
                                        x: ax,
                                        y: ay,
                                        text: nm.clone(),
                                        color: line.color.clone(),
                                    });
                                }
                            }
                        }
                    } else if let Some(e) = first_err {
                        self.infos[idx].error = Some(e);
                    }
                }
                LineKind::Polar { r } => {
                    if let Err(e) = self.assert_numbers(r) {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    let n = 1000usize;
                    let mut line_curves: Vec<Draw> = Vec::new();
                    let mut pts = Vec::new();
                    let mut first_err: Option<String> = None;
                    let mut drawn = false;
                    let flush =
                        |pts: &mut Vec<(f64, f64)>, drawn: &mut bool, out: &mut Vec<Draw>| {
                            if pts.len() > 1 {
                                out.push(Draw::Polyline {
                                    points: std::mem::take(pts),
                                    color: line.color.clone(),
                                    width: line.width,
                                    dash: line.dash.clone(),
                                    closed: true,
                                    fill: false,
                                });
                                *drawn = true;
                            } else {
                                pts.clear();
                            }
                        };
                    for i in 0..=n {
                        let theta = std::f64::consts::TAU * i as f64 / n as f64;
                        match self.eval_with_extra(r, &[("theta", theta)]) {
                            Ok(rv) if rv.is_finite() && rv.abs() < 500.0 => {
                                pts.push((rv * theta.cos(), rv * theta.sin()));
                            }
                            Ok(_) => flush(&mut pts, &mut drawn, &mut line_curves),
                            Err(e) => {
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                                flush(&mut pts, &mut drawn, &mut line_curves);
                            }
                        }
                    }
                    flush(&mut pts, &mut drawn, &mut line_curves);
                    if !drawn {
                        if let Some(e) = first_err {
                            self.infos[idx].error = Some(e);
                        }
                    } else if !line.hidden {
                        curves.extend(line_curves);
                    }
                }
                LineKind::Implicit { body } => {
                    if let Err(e) = self.assert_numbers(body) {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    match contour_segments_checked(body, &self.values, view, 64) {
                        Err(e) => self.infos[idx].error = Some(e),
                        Ok(segs) => {
                            if !segs.is_empty() && !line.hidden {
                                let mut extra_segs = Vec::new();
                                for (a, b) in segs {
                                    if a.0.is_finite()
                                        && a.1.is_finite()
                                        && b.0.is_finite()
                                        && b.1.is_finite()
                                    {
                                        extra_segs.push((a, b));
                                    }
                                }
                                for chain in chain_contour_segments(&extra_segs) {
                                    if chain.len() >= 2 {
                                        implicits.push(Draw::Polyline {
                                            points: chain,
                                            color: line.color.clone(),
                                            width: line.width,
                                            dash: line.dash.clone(),
                                            closed: false,
                                            fill: false,
                                        });
                                    }
                                }
                                if !extra_segs.is_empty() {
                                    implicit_extras.push(ExtraDraw::Segments {
                                        segments: extra_segs,
                                        color: line.color.clone(),
                                        width: line.width,
                                        dash: line.dash.clone(),
                                    });
                                }
                            }
                        }
                    }
                }
                LineKind::Region { body, op } => {
                    if let Err(e) = self.assert_numbers(body) {
                        self.infos[idx].error = Some(e);
                        continue;
                    }
                    let cols = 96usize;
                    let rows = 64usize;
                    let cw = (xmax - xmin) / cols as f64;
                    let ch = (ymax - ymin) / rows as f64;
                    let mut mask = vec![false; cols * rows];
                    let mut any_ok = false;
                    let mut first_err: Option<String> = None;
                    for j in 0..rows {
                        let wy = ymin + (j as f64 + 0.5) * ch;
                        for i in 0..cols {
                            let wx = xmin + (i as f64 + 0.5) * cw;
                            match self.eval_with_extra(body, &[("x", wx), ("y", wy)]) {
                                Ok(v) if v.is_finite() => {
                                    any_ok = true;
                                    let inside = if op == "<" || op == "<=" {
                                        v <= 0.0
                                    } else {
                                        v >= 0.0
                                    };
                                    mask[j * cols + i] = inside;
                                }
                                Ok(_) => any_ok = true,
                                Err(e) => {
                                    if first_err.is_none() {
                                        first_err = Some(e);
                                    }
                                }
                            }
                        }
                    }
                    if !any_ok {
                        if let Some(e) = first_err {
                            self.infos[idx].error = Some(e);
                        }
                        continue;
                    }
                    let boundary =
                        contour_segments_checked(body, &self.values, view, 64).unwrap_or_default();
                    if !line.hidden {
                        regions.push(ExtraDraw::RegionCells {
                            x0: xmin,
                            y0: ymin,
                            cw,
                            ch,
                            cols,
                            rows,
                            mask,
                            color: line.color.clone(),
                            opacity: 0.17,
                        });
                        let dash = line.dash.clone().or_else(|| {
                            if op == "<" || op == ">" {
                                Some(vec![5.0, 5.0])
                            } else {
                                None
                            }
                        });
                        if !boundary.is_empty() {
                            let finite: Vec<((f64, f64), (f64, f64))> = boundary
                                .into_iter()
                                .filter(|(a, b)| {
                                    a.0.is_finite()
                                        && a.1.is_finite()
                                        && b.0.is_finite()
                                        && b.1.is_finite()
                                })
                                .collect();
                            for chain in chain_contour_segments(&finite) {
                                if chain.len() >= 2 {
                                    implicits.push(Draw::Polyline {
                                        points: chain,
                                        color: line.color.clone(),
                                        width: line.width,
                                        dash: dash.clone(),
                                        closed: false,
                                        fill: false,
                                    });
                                }
                            }
                        }
                    }
                }
                LineKind::Unknown => {}
            }
        }

        let mut extras_back = regions;
        extras_back.extend(implicit_extras);
        let mut extras_front = Vec::new();
        extras_front.extend(curve_extras);
        extras_front.extend(stroke_extras);
        let mut draws = Vec::new();
        draws.extend(implicits);
        draws.extend(fills);
        draws.extend(curves);
        draws.extend(strokes);
        draws.extend(points);

        let mut errors = Vec::new();
        for (idx, info) in self.infos.iter().enumerate() {
            if let Some(err) = &info.error {
                let text = self.lines[idx].text.trim();
                errors.push(if text.is_empty() {
                    err.clone()
                } else {
                    format!("{text}: {err}")
                });
            }
        }
        GraphScene {
            draws,
            extras_back,
            extras_front,
            values: self.values,
            errors,
            infos: self.infos,
            points: self.points,
        }
    }
}

fn push_geom(
    obj: &Geom,
    line: &GraphLine,
    name: Option<&str>,
    view: (f64, f64, f64, f64),
    fills: &mut Vec<Draw>,
    strokes: &mut Vec<Draw>,
    stroke_extras: &mut Vec<ExtraDraw>,
    points: &mut Vec<Draw>,
    handles: &mut Vec<PointHandle>,
) {
    match obj {
        Geom::Polygon(pts) => fills.push(Draw::Polyline {
            points: pts.clone(),
            color: line.color.clone(),
            width: line.width,
            dash: line.dash.clone(),
            closed: true,
            fill: true,
        }),
        Geom::Circle { center, r } => {
            let mut pts = Vec::with_capacity(72);
            for i in 0..72 {
                let a = std::f64::consts::TAU * i as f64 / 72.0;
                pts.push((center.0 + r * a.cos(), center.1 + r * a.sin()));
            }
            fills.push(Draw::Polyline {
                points: pts,
                color: line.color.clone(),
                width: line.width,
                dash: line.dash.clone(),
                closed: true,
                fill: true,
            });
        }
        Geom::Segment(a, b) => strokes.push(Draw::Polyline {
            points: vec![*a, *b],
            color: line.color.clone(),
            width: line.width,
            dash: line.dash.clone(),
            closed: false,
            fill: false,
        }),
        Geom::Line(a, b) => {
            if let Some((pa, pb)) = clip_line(*a, *b, view, "line") {
                strokes.push(Draw::Polyline {
                    points: vec![pa, pb],
                    color: line.color.clone(),
                    width: line.width,
                    dash: line.dash.clone(),
                    closed: false,
                    fill: false,
                });
            }
        }
        Geom::Ray(a, b) => {
            if let Some((pa, pb)) = clip_line(*a, *b, view, "ray") {
                strokes.push(Draw::Polyline {
                    points: vec![pa, pb],
                    color: line.color.clone(),
                    width: line.width,
                    dash: line.dash.clone(),
                    closed: false,
                    fill: false,
                });
            }
        }
        Geom::Vector(a, b) => stroke_extras.push(ExtraDraw::Vector {
            a: *a,
            b: *b,
            color: line.color.clone(),
            width: line.width,
            dash: line.dash.clone(),
        }),
        Geom::Point(x, y) => {
            let coords = format!("({}, {})", fmt_coord(*x), fmt_coord(*y));
            let label = match name {
                Some(n) => format!("{n} {coords}"),
                None => coords,
            };
            points.push(Draw::Dot {
                x: *x,
                y: *y,
                r: line.point_radius,
                color: line.color.clone(),
                label: Some(label),
            });
            handles.push(PointHandle {
                item_id: line.id.clone(),
                x: *x,
                y: *y,
                color: line.color.clone(),
                radius: line.point_radius,
                draggable: false,
            });
        }
    }
}

fn clip_line(
    a: (f64, f64),
    b: (f64, f64),
    bounds: (f64, f64, f64, f64),
    mode: &str,
) -> Option<((f64, f64), (f64, f64))> {
    let (xmin, xmax, ymin, ymax) = bounds;
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    if dx.abs() < 1e-12 && dy.abs() < 1e-12 {
        return None;
    }
    let mut t0 = f64::NEG_INFINITY;
    let mut t1 = f64::INFINITY;
    let clip = |p: f64, q: f64, t0: &mut f64, t1: &mut f64| -> bool {
        if p.abs() < 1e-14 {
            return q >= 0.0;
        }
        let r = -q / p;
        if p > 0.0 {
            if r > *t0 {
                *t0 = r;
            }
        } else if r < *t1 {
            *t1 = r;
        }
        *t0 <= *t1
    };
    if !clip(dx, a.0 - xmin, &mut t0, &mut t1) {
        return None;
    }
    if !clip(-dx, xmax - a.0, &mut t0, &mut t1) {
        return None;
    }
    if !clip(dy, a.1 - ymin, &mut t0, &mut t1) {
        return None;
    }
    if !clip(-dy, ymax - a.1, &mut t0, &mut t1) {
        return None;
    }
    if mode == "ray" {
        t0 = t0.max(0.0);
    }
    if mode == "segment" {
        t0 = t0.max(0.0);
        t1 = t1.min(1.0);
    }
    if t0 > t1 || !t0.is_finite() || !t1.is_finite() {
        return None;
    }
    Some((
        (a.0 + dx * t0, a.1 + dy * t0),
        (a.0 + dx * t1, a.1 + dy * t1),
    ))
}

fn chain_contour_segments(segs: &[((f64, f64), (f64, f64))]) -> Vec<Vec<(f64, f64)>> {
    if segs.is_empty() {
        return Vec::new();
    }
    let key =
        |p: (f64, f64)| -> (i64, i64) { ((p.0 * 1e6).round() as i64, (p.1 * 1e6).round() as i64) };
    let mut buckets: BTreeMap<(i64, i64), Vec<(usize, u8)>> = BTreeMap::new();
    for (i, (a, b)) in segs.iter().enumerate() {
        buckets.entry(key(*a)).or_default().push((i, 0));
        buckets.entry(key(*b)).or_default().push((i, 1));
    }
    let mut used = vec![false; segs.len()];
    let mut out = Vec::new();
    for i in 0..segs.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let (mut a, mut b) = segs[i];
        let mut front: Vec<(f64, f64)> = Vec::new();
        let mut back: Vec<(f64, f64)> = Vec::new();
        // Extend forward from b.
        loop {
            let k = key(b);
            let mut next = None;
            if let Some(list) = buckets.get(&k) {
                for &(si, side) in list.iter() {
                    if used[si] {
                        continue;
                    }
                    next = Some((si, side));
                    break;
                }
            }
            let Some((si, side)) = next else { break };
            used[si] = true;
            let (sa, sb) = segs[si];
            if side == 0 {
                back.push(b);
                b = sb;
            } else {
                back.push(b);
                b = sa;
            }
        }
        // Extend backward from a.
        loop {
            let k = key(a);
            let mut next = None;
            if let Some(list) = buckets.get(&k) {
                for &(si, side) in list.iter() {
                    if used[si] {
                        continue;
                    }
                    next = Some((si, side));
                    break;
                }
            }
            let Some((si, side)) = next else { break };
            used[si] = true;
            let (sa, sb) = segs[si];
            if side == 0 {
                front.push(a);
                a = sb;
            } else {
                front.push(a);
                a = sa;
            }
        }
        let mut pts = Vec::new();
        pts.extend(front.into_iter().rev());
        pts.push(a);
        pts.push(b);
        pts.extend(back);
        out.push(pts);
    }
    out
}

fn contour_segments_checked(
    expr: &str,
    values: &BTreeMap<String, f64>,
    (xmin, xmax, ymin, ymax): (f64, f64, f64, f64),
    n: usize,
) -> Result<Vec<((f64, f64), (f64, f64))>, String> {
    let mut base = values.clone();
    base.entry("phi".to_string()).or_insert(1.618033988749895);
    let mut grid = vec![vec![f64::NAN; n + 1]; n + 1];
    let mut any_ok = false;
    let mut first_err: Option<String> = None;
    for iy in 0..=n {
        let y = ymin + (ymax - ymin) * iy as f64 / n as f64;
        for ix in 0..=n {
            let x = xmin + (xmax - xmin) * ix as f64 / n as f64;
            let mut v = base.clone();
            v.insert("x".into(), x);
            v.insert("y".into(), y);
            match eval_expr(expr, &v) {
                Ok(val) => {
                    any_ok = true;
                    grid[iy][ix] = val;
                }
                Err(e) => {
                    if first_err.is_none() {
                        first_err = Some(translate_eval_error(e));
                    }
                }
            }
        }
    }
    if !any_ok {
        if let Some(e) = first_err {
            return Err(e);
        }
    }
    let mut segs = Vec::new();
    for iy in 0..n {
        for ix in 0..n {
            let a = grid[iy][ix];
            let b = grid[iy][ix + 1];
            let c = grid[iy + 1][ix + 1];
            let d = grid[iy + 1][ix];
            if [a, b, c, d].iter().any(|v| !v.is_finite()) {
                continue;
            }
            let x0 = xmin + (xmax - xmin) * ix as f64 / n as f64;
            let x1 = xmin + (xmax - xmin) * (ix + 1) as f64 / n as f64;
            let y0 = ymin + (ymax - ymin) * iy as f64 / n as f64;
            let y1 = ymin + (ymax - ymin) * (iy + 1) as f64 / n as f64;
            let mut pts = Vec::new();
            let mut edge = |p: (f64, f64), va: f64, q: (f64, f64), vb: f64| {
                if (va <= 0.0) != (vb <= 0.0) {
                    let t = va / (va - vb);
                    pts.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
                }
            };
            edge((x0, y0), a, (x1, y0), b);
            edge((x1, y0), b, (x1, y1), c);
            edge((x1, y1), c, (x0, y1), d);
            edge((x0, y1), d, (x0, y0), a);
            if pts.len() >= 2 {
                for chunk in pts.chunks(2) {
                    if chunk.len() == 2 {
                        segs.push((chunk[0], chunk[1]));
                    }
                }
            }
        }
    }
    Ok(segs)
}

/// Build the drawable scene for the current slider values.
pub fn build_scene(
    lines: &[GraphLine],
    slider_values: &BTreeMap<String, f64>,
    view: (f64, f64, f64, f64),
) -> GraphScene {
    let builder = SceneBuilder::new(lines, slider_values);
    builder.compile(view)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data;

    fn item(id: &str, text: &str) -> PresetItem {
        PresetItem {
            id: id.into(),
            text: text.into(),
            color: "#3B63F6".into(),
            line_width: 2.6,
            point_radius: 5.5,
            ..Default::default()
        }
    }

    fn scene_of(texts: &[&str], view: (f64, f64, f64, f64)) -> GraphScene {
        let items: Vec<PresetItem> = texts
            .iter()
            .enumerate()
            .map(|(i, t)| item(&format!("e{i}"), t))
            .collect();
        let lines: Vec<GraphLine> = items.iter().map(parse_line).collect();
        build_scene(&lines, &BTreeMap::new(), view)
    }

    #[test]
    fn normalization_inserts_implicit_multiplication() {
        assert_eq!(normalize_expr("4e"), "4*e");
        assert_eq!(normalize_expr("2x"), "2*x");
        assert_eq!(normalize_expr("7a"), "7*a");
        assert_eq!(normalize_expr("a t"), "a*t");
        assert_eq!(normalize_expr("2 sin(x)"), "2*sin(x)");
        assert_eq!(normalize_expr("60°"), "60*(pi/180)");
        assert_eq!(normalize_expr("theta"), "theta");
        assert_eq!(normalize_expr("x**2"), "x^2");
    }

    #[test]
    fn construction_preset_draws_lines_circles_vectors_and_intersections() {
        let preset = data::presets()
            .iter()
            .find(|p| p.id == "construction")
            .expect("construction preset");
        let view = (
            preset.view.x_min,
            preset.view.x_max,
            preset.view.y_min,
            preset.view.y_max,
        );
        let scene = build_scene(&parse_preset(preset), &BTreeMap::new(), view);
        assert!(
            scene.errors.is_empty(),
            "construction errors: {:?}",
            scene.errors
        );
        assert!(
            scene.draws.len() >= 12,
            "expected shapes + intersection dots"
        );
        let x_idx = preset
            .items
            .iter()
            .position(|i| i.text.starts_with("X ="))
            .unwrap();
        assert_eq!(scene.infos[x_idx].object_type.as_deref(), Some("point"));
        assert!(!scene.infos[x_idx].draggable);
    }

    #[test]
    fn invalid_custom_line_surfaces_parser_error_and_valid_line_draws() {
        let bad_scene = scene_of(&["y = sin("], (-5.0, 5.0, -5.0, 5.0));
        assert!(bad_scene.draws.is_empty());
        assert!(!bad_scene.errors.is_empty());
        assert!(
            bad_scene.errors[0].contains("sin("),
            "{:?}",
            bad_scene.errors
        );
        assert!(bad_scene.infos[0].error.is_some());

        let good_scene = scene_of(&["y = sin(x)"], (-5.0, 5.0, -5.0, 5.0));
        assert!(!good_scene.draws.is_empty());
        assert!(good_scene.errors.is_empty(), "{:?}", good_scene.errors);
    }

    #[test]
    fn all_presets_parse_and_draw_something() {
        for preset in data::presets() {
            let lines = parse_preset(preset);
            assert_eq!(lines.len(), preset.items.len(), "{} lines", preset.id);
            let view = (
                preset.view.x_min,
                preset.view.x_max,
                preset.view.y_min,
                preset.view.y_max,
            );
            let scene = build_scene(&lines, &BTreeMap::new(), view);
            assert!(
                !scene.draws.is_empty(),
                "preset {} produced no draws; errors: {:?}",
                preset.id,
                scene.errors
            );
            assert!(
                scene.errors.is_empty(),
                "preset {} errors: {:?}",
                preset.id,
                scene.errors
            );
            for d in scene.draws.iter() {
                match d {
                    Draw::Polyline { points, .. } => {
                        assert!(
                            points.iter().all(|(x, y)| x.is_finite() && y.is_finite()),
                            "preset {} produced non-finite polyline",
                            preset.id
                        );
                    }
                    Draw::Dot { x, y, .. } => {
                        assert!(
                            x.is_finite() && y.is_finite(),
                            "preset {} produced non-finite dot",
                            preset.id
                        );
                    }
                }
            }
            for d in scene.extras_back.iter().chain(scene.extras_front.iter()) {
                match d {
                    ExtraDraw::Segments { segments, .. } => {
                        assert!(
                            segments.iter().all(|(a, b)| a.0.is_finite()
                                && a.1.is_finite()
                                && b.0.is_finite()
                                && b.1.is_finite()),
                            "preset {} produced non-finite segment",
                            preset.id
                        );
                    }
                    ExtraDraw::RegionCells {
                        x0,
                        y0,
                        cw,
                        ch,
                        mask,
                        ..
                    } => {
                        assert!(
                            x0.is_finite()
                                && y0.is_finite()
                                && cw.is_finite()
                                && ch.is_finite()
                                && !mask.is_empty(),
                            "preset {} produced non-finite region",
                            preset.id
                        );
                    }
                    ExtraDraw::Vector { a, b, .. } => {
                        assert!(
                            a.0.is_finite()
                                && a.1.is_finite()
                                && b.0.is_finite()
                                && b.1.is_finite(),
                            "preset {} produced non-finite vector",
                            preset.id
                        );
                    }
                    ExtraDraw::Label { x, y, .. } => {
                        assert!(
                            x.is_finite() && y.is_finite(),
                            "preset {} produced non-finite label",
                            preset.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn numeric_dependencies_resolve_with_cycles_and_unknowns_flagged() {
        let scene = scene_of(
            &["a = 2", "b = 2a + 1", "c = sin(pi/2) + b"],
            (-5.0, 5.0, -5.0, 5.0),
        );
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert_eq!(scene.values.get("a"), Some(&2.0));
        assert_eq!(scene.values.get("b"), Some(&5.0));
        assert!((scene.values.get("c").copied().unwrap() - 6.0).abs() < 1e-9);
        assert!(scene.infos[0].direct);
        assert!(!scene.infos[1].direct);
        assert!(scene.infos[1].derived.as_deref().unwrap().contains("b = 5"));

        let cyc = scene_of(&["a = b", "b = a"], (-5.0, 5.0, -5.0, 5.0));
        assert!(cyc
            .errors
            .iter()
            .any(|e| e.contains("depends on itself") || e.contains("isn't defined")));
        let unk = scene_of(&["y = q x"], (-5.0, 5.0, -5.0, 5.0));
        assert!(unk.errors[0].contains("Unknown symbol"), "{:?}", unk.errors);
    }

    #[test]
    fn geometry_objects_and_transforms_evaluate_with_live_dependencies() {
        let scene = scene_of(
            &[
                "A = (0, 0)",
                "B = (4, 0)",
                "M = Midpoint(A, B)",
                "C = Rotate(M, 90°, A)",
                "T = Translate(C, (1, 2))",
                "R = Reflect(B, Line(A, (0, 1)))",
                "S = Scale(B, 0.5, A)",
                "V = Vector(A, B)",
                "X = Intersection(Line(A, B), Circle(A, 2))",
            ],
            (-6.0, 6.0, -6.0, 6.0),
        );
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let obj_type = |name: &str| {
            let idx = scene
                .infos
                .iter()
                .position(|i| i.name.as_deref() == Some(name))
                .unwrap();
            scene.infos[idx].object_type.clone().unwrap()
        };
        assert_eq!(obj_type("M"), "point");
        assert_eq!(obj_type("C"), "point");
        assert_eq!(obj_type("T"), "point");
        assert_eq!(obj_type("R"), "point");
        assert_eq!(obj_type("S"), "point");
        assert_eq!(obj_type("V"), "vector");
        assert_eq!(obj_type("X"), "point");

        let moved = scene_of(
            &["A = (2, 0)", "B = (4, 0)", "M = Midpoint(A, B)"],
            (-6.0, 6.0, -6.0, 6.0),
        );
        assert!(moved.errors.is_empty());
        let dots: Vec<(f64, f64)> = moved
            .draws
            .iter()
            .filter_map(|d| match d {
                Draw::Dot { x, y, .. } => Some((*x, *y)),
                _ => None,
            })
            .collect();
        assert!(dots
            .iter()
            .any(|p| (p.0 - 2.0).abs() < 1e-9 && p.1.abs() < 1e-9));
        assert!(dots
            .iter()
            .any(|p| (p.0 - 3.0).abs() < 1e-9 && p.1.abs() < 1e-9));
    }

    #[test]
    fn point_drag_text_rewrites_lhs_and_coordinates() {
        assert_eq!(
            point_drag_text("A = (-3, -2)", 1.234, -0.5),
            "A = (1.23, -0.5)"
        );
        assert_eq!(point_drag_text("(1, 2)", 2.0, 3.0), "(2, 3)");
        assert_eq!(fmt_coord(-0.0), "0");
    }

    #[test]
    fn slider_sync_creates_updates_and_removes_slider() {
        let mut it = item("e0", "a = 2");
        assert_eq!(sync_slider_from_text(&mut it), Some(("a".into(), 2.0)));
        let s = it.slider.as_ref().unwrap();
        assert_eq!(s.value, 2.0);
        assert_eq!((s.min, s.max), (-5.0, 5.0));
        it.text = "a = 12".into();
        let _ = sync_slider_from_text(&mut it);
        assert_eq!(it.slider.as_ref().unwrap().max, 12.0);
        it.text = "b = 2a + 1".into();
        assert_eq!(sync_slider_from_text(&mut it), None);
        assert!(it.slider.is_none());
        assert_eq!(
            read_slider_literal("a = pi"),
            Some(("a".into(), std::f64::consts::PI))
        );
        assert_eq!(read_slider_literal("y = x^2"), None);
    }

    #[test]
    fn regions_and_implicit_curves_produce_primitives() {
        let scene = scene_of(
            &["x^2 + y^2 = 4", "x^2/9 + y^2/4 <= 1"],
            (-4.0, 4.0, -4.0, 4.0),
        );
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert!(scene
            .extras_back
            .iter()
            .any(|d| matches!(d, ExtraDraw::RegionCells { .. })));
        assert!(scene
            .extras_back
            .iter()
            .any(|d| matches!(d, ExtraDraw::Segments { .. })));
    }

    #[test]
    fn hidden_geometry_point_still_defines_dependents() {
        let mut hidden = item("a", "O = (0, 0)");
        hidden.hidden = true;
        let items = vec![hidden, item("b", "Circle(O, 2)")];
        let lines: Vec<GraphLine> = items.iter().map(parse_line).collect();
        let scene = build_scene(&lines, &BTreeMap::new(), (-4.0, 4.0, -4.0, 4.0));
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        assert!(scene
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Polyline { fill: true, .. })));
        assert!(!scene.draws.iter().any(|d| matches!(d, Draw::Dot { .. })));
    }

    #[test]
    fn transforms_midpoints_and_intersections_compute_expected_positions() {
        let scene = scene_of(
            &[
                "A = (0, 0)",
                "B = (2, 0)",
                "M = Midpoint(A, B)",
                "T = Translate((1, 0), A, B)",
                "R = Rotate((1, 0), 180°, A)",
                "F = Reflect((1, 0), Line(A, (0, 1)))",
                "S = Scale(Circle(A, 1), 2)",
                "I = Intersection(Circle(A, 2), Circle(B, 2))",
            ],
            (-4.0, 4.0, -4.0, 4.0),
        );
        assert!(scene.errors.is_empty(), "{:?}", scene.errors);
        let dot_positions: Vec<(f64, f64)> = scene
            .draws
            .iter()
            .filter_map(|d| match d {
                Draw::Dot { x, y, .. } => Some((*x, *y)),
                _ => None,
            })
            .collect();
        let has = |px: f64, py: f64| {
            dot_positions
                .iter()
                .any(|(x, y)| (x - px).abs() < 1e-6 && (y - py).abs() < 1e-6)
        };
        assert!(
            has(1.0, 0.0),
            "midpoint A,B should be (1,0): {dot_positions:?}"
        );
        assert!(has(3.0, 0.0), "Translate 3-arg should be (3,0)");
        assert!(has(-1.0, 0.0), "Rotate 180° should be (-1,0)");
        assert!(has(-1.0, 0.0), "Reflect across y axis should be (-1,0)");
        assert!(
            has(1.0, -3.0f64.sqrt()),
            "circle-circle intersection should pick leftmost then lowest (1, −√3)"
        );
        let j_idx = 7usize;
        assert_eq!(scene.infos[j_idx].object_type.as_deref(), Some("point"));
        let s_idx = 6usize;
        assert!(scene.infos[s_idx]
            .derived
            .as_deref()
            .unwrap_or("")
            .contains("r = 2"));
        // Parallel lines are reported cleanly instead of crashing.
        let par = scene_of(
            &["X = Intersection(Line((0, 0), (1, 1)), Line((0, 1), (1, 2)))"],
            (-2.0, 2.0, -2.0, 2.0),
        );
        assert!(par.errors[0].contains("parallel"), "{:?}", par.errors);
    }
}
