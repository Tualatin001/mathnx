//! Graph Studio expression engine: parses editable lines (sliders, functions,
//! parametric/polar curves, points, circles/segments/polygons/transforms,
//! implicit equations) and produces projected-agnostic draw primitives.

use crate::eval::eval_expr;
use crate::model::{Preset, PresetItem};
use std::collections::BTreeMap;

const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "sec", "csc", "cot", "sinh", "cosh", "tanh", "sqrt", "cbrt", "abs", "exp",
    "ln", "log", "log2", "log10", "floor", "ceil", "round", "sign", "min", "max", "hypot", "pow",
    "atan2", "atan", "asin", "acos", "mod", "gcd", "lcm",
];

pub fn normalize_expr(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for (from, to) in [
        ("θ", "theta"),
        ("π", "pi"),
        ("²", "^2"),
        ("³", "^3"),
        ("−", "-"),
        ("–", "-"),
        ("—", "-"),
        ("×", "*"),
        ("÷", "/"),
        ("·", "*"),
        ("≤", "<="),
        ("≥", ">="),
    ] {
        s = s.replace(from, to);
    }
    // Degrees: `60°` → `60*(pi/180)`
    let mut deg_out = String::new();
    for ch in s.chars() {
        if ch == '°' {
            deg_out.push_str("*(pi/180)");
        } else {
            deg_out.push(ch);
        }
    }
    let chars: Vec<char> = deg_out.chars().collect();
    let mut out = String::with_capacity(deg_out.len() + 16);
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
            if matches!(prev, Prev::Num | Prev::Ident(_) | Prev::RParen) {
                // digit after number/rparen/ident (rare) → multiply
                if matches!(prev, Prev::RParen) || matches!(prev, Prev::Ident(_)) {
                    out.push('*');
                }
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
            let is_func = FUNCS.contains(&word.as_str());
            // lookahead for '('
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let next_paren = j < chars.len() && chars[j] == '(';
            let need_mul = match &prev {
                Prev::Num | Prev::RParen => true,
                Prev::Ident(prev_word) => !FUNCS.contains(&prev_word.as_str()),
                Prev::Func | Prev::None => false,
            };
            if need_mul {
                out.push('*');
            }
            out.push_str(&word);
            if is_func && next_paren {
                // function name binds directly to the following `(`
                prev = Prev::Func;
            } else {
                prev = Prev::Ident(word);
            }
            continue;
        }
        match c {
            '(' => {
                if matches!(prev, Prev::Num | Prev::RParen) {
                    out.push('*');
                } else if let Prev::Ident(w) = &prev {
                    if !FUNCS.contains(&w.as_str()) {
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

fn eval_norm(norm: &str, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    eval_expr(norm, vars)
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

#[derive(Clone, Debug)]
pub enum LineKind {
    Constant {
        name: String,
        expr: String,
    },
    Function {
        body: String,
    },
    Implicit {
        body: String,
    },
    Parametric {
        name: String,
        xt: String,
        yt: String,
    },
    Polar {
        r: String,
    },
    Point {
        name: String,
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

#[derive(Clone, Debug)]
pub enum ShapeExpr {
    Named(String),
    Polygon(Vec<PointExpr>),
    Circle(PointExpr, String),
    Segment(PointExpr, PointExpr),
    Rotate(Box<ShapeExpr>, String, PointExpr),
    Translate(Box<ShapeExpr>, String, String),
    Scale(Box<ShapeExpr>, String, PointExpr),
}

#[derive(Clone, Debug)]
pub enum PointExpr {
    Named(String),
    Coord(String, String),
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

#[derive(Clone, Debug, Default)]
pub struct GraphScene {
    pub draws: Vec<Draw>,
    pub values: BTreeMap<String, f64>,
    pub errors: Vec<String>,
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
    let open = s.find('(')?;
    if !s.ends_with(')') {
        return None;
    }
    let name = s[..open].trim().to_string();
    if !is_ident(&name) {
        return None;
    }
    let inner = &s[open + 1..s.len() - 1];
    Some((name, split_top_level(inner, ',')))
}

fn parse_point_expr(s: &str) -> PointExpr {
    let t = s.trim();
    if t.starts_with('(') && t.ends_with(')') {
        let inner = &t[1..t.len() - 1];
        let parts = split_top_level(inner, ',');
        if parts.len() == 2 {
            return PointExpr::Coord(normalize_expr(&parts[0]), normalize_expr(&parts[1]));
        }
    }
    PointExpr::Named(t.to_string())
}

fn parse_shape(s: &str) -> Option<ShapeExpr> {
    let (name, args) = parse_call(s)?;
    match name.as_str() {
        "Polygon" => Some(ShapeExpr::Polygon(
            args.iter().map(|a| parse_point_expr(a)).collect(),
        )),
        "Circle" if args.len() == 2 => Some(ShapeExpr::Circle(
            parse_point_expr(&args[0]),
            normalize_expr(&args[1]),
        )),
        "Segment" if args.len() == 2 => Some(ShapeExpr::Segment(
            parse_point_expr(&args[0]),
            parse_point_expr(&args[1]),
        )),
        "Rotate" if args.len() == 3 => {
            let inner = if args[0].contains('(') {
                parse_shape(&args[0])?
            } else {
                ShapeExpr::Named(args[0].trim().to_string())
            };
            Some(ShapeExpr::Rotate(
                Box::new(inner),
                normalize_expr(&args[1]),
                parse_point_expr(&args[2]),
            ))
        }
        "Translate" if args.len() == 2 => {
            let inner = if args[0].contains('(') {
                parse_shape(&args[0])?
            } else {
                ShapeExpr::Named(args[0].trim().to_string())
            };
            let v = args[1].trim().trim_start_matches('(').trim_end_matches(')');
            let parts = split_top_level(v, ',');
            if parts.len() == 2 {
                Some(ShapeExpr::Translate(
                    Box::new(inner),
                    normalize_expr(&parts[0]),
                    normalize_expr(&parts[1]),
                ))
            } else {
                None
            }
        }
        "Scale" if args.len() == 2 || args.len() == 3 => {
            let inner = if args[0].contains('(') {
                parse_shape(&args[0])?
            } else {
                ShapeExpr::Named(args[0].trim().to_string())
            };
            let center = if args.len() == 3 {
                parse_point_expr(&args[2])
            } else {
                PointExpr::Coord("0".into(), "0".into())
            };
            Some(ShapeExpr::Scale(
                Box::new(inner),
                normalize_expr(&args[1]),
                center,
            ))
        }
        _ => None,
    }
}

pub fn parse_line(item: &PresetItem) -> GraphLine {
    let text = item.text.trim().to_string();
    let mut line = GraphLine {
        id: item.id.clone(),
        text: text.clone(),
        color: item.color.clone(),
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
        kind: LineKind::Unknown,
        error: None,
    };
    // Split at first top-level '='.
    let eq_pos = {
        let mut depth = 0i32;
        let mut found = None;
        for (i, c) in text.char_indices() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                '=' if depth == 0 => {
                    found = Some(i);
                    break;
                }
                _ => {}
            }
        }
        found
    };
    let Some(eq) = eq_pos else {
        // bare function expression like `Sine = sin(x)` handled below; shape call without assignment
        if let Some(shape) = parse_shape(&text) {
            line.kind = LineKind::Shape { name: None, shape };
        } else if let Some((name, _args)) = parse_call(&text) {
            if name == "Circle" || name == "Segment" || name == "Polygon" {
                line.kind = LineKind::Shape {
                    name: None,
                    shape: parse_shape(&text).unwrap_or(ShapeExpr::Named(String::new())),
                };
            } else {
                line.kind = LineKind::Function {
                    body: normalize_expr(&text),
                };
            }
        } else {
            line.kind = LineKind::Function {
                body: normalize_expr(&text),
            };
        }
        return line;
    };
    let lhs_raw = text[..eq].trim();
    let rhs_raw = text[eq + 1..].trim();
    let rhs = normalize_expr(rhs_raw);

    // Function notation: `f(x) = ...`
    if let Some((fname, args)) = parse_call(lhs_raw) {
        if args.len() == 1 && args[0].trim() == "x" && fname.len() <= 3 {
            line.kind = LineKind::Function { body: rhs };
            return line;
        }
    }
    if !is_ident(lhs_raw) {
        // implicit equation: lhs = rhs  →  lhs - (rhs)
        line.kind = LineKind::Implicit {
            body: format!("({}) - ({})", normalize_expr(lhs_raw), rhs),
        };
        return line;
    }
    let name = lhs_raw.to_string();
    if name == "y" {
        line.kind = LineKind::Function { body: rhs };
        return line;
    }
    if name == "r" && (rhs.contains("theta") || rhs_raw.contains('θ')) {
        line.kind = LineKind::Polar { r: rhs };
        return line;
    }
    if let Some(shape) = parse_shape(rhs_raw) {
        line.kind = LineKind::Shape {
            name: Some(name),
            shape,
        };
        return line;
    }
    if token_contains(&rhs, "x") {
        line.kind = LineKind::Function { body: rhs };
        return line;
    }
    if rhs_raw.starts_with('(') && rhs_raw.ends_with(')') {
        let inner = &rhs_raw[1..rhs_raw.len() - 1];
        let parts = split_top_level(inner, ',');
        if parts.len() == 2 {
            let x = normalize_expr(&parts[0]);
            let y = normalize_expr(&parts[1]);
            if token_contains(&x, "t") || token_contains(&y, "t") {
                line.kind = LineKind::Parametric { name, xt: x, yt: y };
            } else {
                line.kind = LineKind::Point { name, x, y };
            }
            return line;
        }
    }
    // numeric constant / slider
    if let Some(sl) = &mut line.slider {
        sl.name = name.clone();
    }
    line.kind = LineKind::Constant { name, expr: rhs };
    line
}

fn token_contains(expr: &str, var: &str) -> bool {
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if word == var && !FUNCS.contains(&word.as_str()) {
                return true;
            }
        } else {
            i += 1;
        }
    }
    false
}

pub fn parse_preset(preset: &Preset) -> Vec<GraphLine> {
    preset.items.iter().map(parse_line).collect()
}

#[derive(Clone, Debug)]
enum Geom {
    Polygon(Vec<(f64, f64)>),
    Circle { center: (f64, f64), r: f64 },
    Segment((f64, f64), (f64, f64)),
}

fn eval_point(
    p: &PointExpr,
    points: &BTreeMap<String, (f64, f64)>,
    vars: &BTreeMap<String, f64>,
) -> Option<(f64, f64)> {
    match p {
        PointExpr::Named(n) => points.get(n).copied(),
        PointExpr::Coord(x, y) => Some((eval_norm(x, vars).ok()?, eval_norm(y, vars).ok()?)),
    }
}

fn resolve_shape(
    shape: &ShapeExpr,
    named: &BTreeMap<String, ShapeExpr>,
    points: &BTreeMap<String, (f64, f64)>,
    vars: &BTreeMap<String, f64>,
    depth: usize,
) -> Vec<Geom> {
    if depth > 12 {
        return Vec::new();
    }
    match shape {
        ShapeExpr::Named(n) => named
            .get(n)
            .map(|s| resolve_shape(s, named, points, vars, depth + 1))
            .unwrap_or_default(),
        ShapeExpr::Polygon(ps) => {
            let pts: Vec<(f64, f64)> = ps
                .iter()
                .filter_map(|p| eval_point(p, points, vars))
                .collect();
            if pts.len() >= 2 {
                vec![Geom::Polygon(pts)]
            } else {
                Vec::new()
            }
        }
        ShapeExpr::Circle(p, r) => {
            let Some(c) = eval_point(p, points, vars) else {
                return Vec::new();
            };
            let Some(r) = eval_norm(r, vars).ok() else {
                return Vec::new();
            };
            vec![Geom::Circle { center: c, r }]
        }
        ShapeExpr::Segment(a, b) => {
            let Some(a) = eval_point(a, points, vars) else {
                return Vec::new();
            };
            let Some(b) = eval_point(b, points, vars) else {
                return Vec::new();
            };
            vec![Geom::Segment(a, b)]
        }
        ShapeExpr::Rotate(inner, angle, center) => {
            let c = eval_point(center, points, vars).unwrap_or((0.0, 0.0));
            let ang = eval_norm(angle, vars).unwrap_or(0.0);
            let (s, co) = ang.sin_cos();
            resolve_shape(inner, named, points, vars, depth + 1)
                .into_iter()
                .map(|g| {
                    transform_geom(g, |x, y| {
                        let dx = x - c.0;
                        let dy = y - c.1;
                        (c.0 + dx * co - dy * s, c.1 + dx * s + dy * co)
                    })
                })
                .collect()
        }
        ShapeExpr::Translate(inner, dx, dy) => {
            let dx = eval_norm(dx, vars).unwrap_or(0.0);
            let dy = eval_norm(dy, vars).unwrap_or(0.0);
            resolve_shape(inner, named, points, vars, depth + 1)
                .into_iter()
                .map(|g| transform_geom(g, |x, y| (x + dx, y + dy)))
                .collect()
        }
        ShapeExpr::Scale(inner, k, center) => {
            let c = eval_point(center, points, vars).unwrap_or((0.0, 0.0));
            let k = eval_norm(k, vars).unwrap_or(1.0);
            resolve_shape(inner, named, points, vars, depth + 1)
                .into_iter()
                .map(|g| transform_geom(g, |x, y| (c.0 + (x - c.0) * k, c.1 + (y - c.1) * k)))
                .collect()
        }
    }
}

fn transform_geom<F: Fn(f64, f64) -> (f64, f64) + Copy>(geom: Geom, f: F) -> Geom {
    match geom {
        Geom::Polygon(pts) => Geom::Polygon(pts.into_iter().map(|(x, y)| f(x, y)).collect()),
        Geom::Segment(a, b) => Geom::Segment(f(a.0, a.1), f(b.0, b.1)),
        Geom::Circle { center, r } => Geom::Circle {
            center: f(center.0, center.1),
            r,
        },
    }
}

/// Build the drawable scene for the current slider values.
pub fn build_scene(
    lines: &[GraphLine],
    slider_values: &BTreeMap<String, f64>,
    view: (f64, f64, f64, f64),
) -> GraphScene {
    let mut scene = GraphScene::default();
    let mut vars: BTreeMap<String, f64> = BTreeMap::new();
    let mut points: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut point_lines: Vec<(&GraphLine, String, f64, f64)> = Vec::new();
    let mut named_shapes: BTreeMap<String, ShapeExpr> = BTreeMap::new();
    let mut shape_lines: Vec<&GraphLine> = Vec::new();
    let (xmin, xmax, ymin, ymax) = view;
    let mut errors = Vec::new();

    // Pass 1: constants/sliders & named shapes; evaluate points in line order.
    for line in lines {
        match &line.kind {
            LineKind::Constant { name, expr } => {
                let v = if let Some(v) = slider_values.get(name) {
                    *v
                } else {
                    match eval_norm(expr, &vars) {
                        Ok(v) if v.is_finite() => v,
                        Ok(_) => 0.0,
                        Err(e) => {
                            errors.push(format!("{}: {e}", line.text));
                            0.0
                        }
                    }
                };
                vars.insert(name.clone(), v);
            }
            LineKind::Point { name, x, y } => {
                let xv = eval_norm(x, &vars);
                let yv = eval_norm(y, &vars);
                match (xv, yv) {
                    (Ok(xv), Ok(yv)) if xv.is_finite() && yv.is_finite() => {
                        points.insert(name.clone(), (xv, yv));
                        if !line.hidden {
                            point_lines.push((line, name.clone(), xv, yv));
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => errors.push(format!("{}: {e}", line.text)),
                    _ => {}
                }
            }
            LineKind::Shape { name, shape } => {
                if let Some(n) = name {
                    named_shapes.insert(n.clone(), shape.clone());
                }
                if !line.hidden {
                    shape_lines.push(line);
                }
            }
            _ => {}
        }
    }
    scene.values = vars.clone();

    // Points
    for (line, name, x, y) in &point_lines {
        scene.draws.push(Draw::Dot {
            x: *x,
            y: *y,
            r: line.point_radius.max(line.point_radius) * 0.5 + 2.0,
            color: line.color.clone(),
            label: Some(name.clone()),
        });
    }
    // Shape lines
    for line in shape_lines {
        if let LineKind::Shape { name: None, shape } = &line.kind {
            for geom in resolve_shape(shape, &named_shapes, &points, &vars, 0) {
                push_geom(&mut scene.draws, geom, line);
            }
        }
    }

    // Curves. Track the first evaluation error per line and surface it when
    // the line produced no drawable geometry (so invalid custom expressions in
    // Studio are reported instead of silently disappearing).
    let n = 260usize;
    for line in lines {
        if line.hidden {
            continue;
        }
        match &line.kind {
            LineKind::Function { body } => {
                let mut pts: Vec<(f64, f64)> = Vec::new();
                let mut drawn = false;
                let mut first_err: Option<String> = None;
                let span = (xmax - xmin).max(1e-6);
                let y_cap = (ymax - ymin).abs() * 30.0 + 50.0;
                for i in 0..=n {
                    let x = xmin + span * i as f64 / n as f64;
                    let mut v = vars.clone();
                    v.insert("x".into(), x);
                    match eval_norm(body, &v) {
                        Ok(y) if y.is_finite() && y.abs() < y_cap => pts.push((x, y)),
                        Ok(_) => {
                            if pts.len() > 1 {
                                scene.draws.push(polyline(
                                    line,
                                    std::mem::take(&mut pts),
                                    false,
                                    false,
                                ));
                                drawn = true;
                            } else {
                                pts.clear();
                            }
                        }
                        Err(e) => {
                            if first_err.is_none() {
                                first_err = Some(e);
                            }
                            if pts.len() > 1 {
                                scene.draws.push(polyline(
                                    line,
                                    std::mem::take(&mut pts),
                                    false,
                                    false,
                                ));
                                drawn = true;
                            } else {
                                pts.clear();
                            }
                        }
                    }
                }
                if pts.len() > 1 {
                    scene.draws.push(polyline(line, pts, false, false));
                    drawn = true;
                }
                if !drawn {
                    if let Some(e) = first_err {
                        errors.push(format!("{}: {e}", line.text));
                    }
                }
            }
            LineKind::Parametric { xt, yt, .. } => {
                let mut pts = Vec::new();
                let mut first_err: Option<String> = None;
                for i in 0..=n {
                    let t = std::f64::consts::TAU * i as f64 / n as f64;
                    let mut v = vars.clone();
                    v.insert("t".into(), t);
                    match (eval_norm(xt, &v), eval_norm(yt, &v)) {
                        (Ok(x), Ok(y)) => {
                            if x.is_finite() && y.is_finite() {
                                pts.push((x, y));
                            }
                        }
                        (Err(e), _) | (_, Err(e)) => {
                            if first_err.is_none() {
                                first_err = Some(e);
                            }
                        }
                    }
                }
                if pts.len() > 1 {
                    scene.draws.push(polyline(line, pts, true, false));
                } else if let Some(e) = first_err {
                    errors.push(format!("{}: {e}", line.text));
                }
            }
            LineKind::Polar { r } => {
                let mut pts = Vec::new();
                let mut first_err: Option<String> = None;
                for i in 0..=360 {
                    let theta = std::f64::consts::TAU * i as f64 / 360.0;
                    let mut v = vars.clone();
                    v.insert("theta".into(), theta);
                    match eval_norm(r, &v) {
                        Ok(rv) => {
                            if rv.is_finite() && rv.abs() < 100.0 {
                                pts.push((rv * theta.cos(), rv * theta.sin()));
                            }
                        }
                        Err(e) => {
                            if first_err.is_none() {
                                first_err = Some(e);
                            }
                        }
                    }
                }
                if pts.len() > 1 {
                    scene.draws.push(polyline(line, pts, true, false));
                } else if let Some(e) = first_err {
                    errors.push(format!("{}: {e}", line.text));
                }
            }
            LineKind::Implicit { body } => {
                let before = scene.draws.len();
                let segs = contour_segments(body, &vars, (xmin, xmax, ymin, ymax), 64);
                for (a, b) in segs {
                    scene.draws.push(Draw::Polyline {
                        points: vec![a, b],
                        color: line.color.clone(),
                        width: line.width,
                        dash: line.dash.clone(),
                        closed: false,
                        fill: false,
                    });
                }
                if scene.draws.len() == before {
                    // Distinguish "no contour in view" from a parse/unknown-symbol error.
                    let mut first_err: Option<String> = None;
                    let probes = [(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0), (0.5, -0.5)];
                    let mut any_ok = false;
                    for (x, y) in probes {
                        let mut v = vars.clone();
                        v.insert("x".into(), x);
                        v.insert("y".into(), y);
                        match eval_norm(body, &v) {
                            Ok(_) => any_ok = true,
                            Err(e) => {
                                if first_err.is_none() {
                                    first_err = Some(e);
                                }
                            }
                        }
                    }
                    if !any_ok {
                        if let Some(e) = first_err {
                            errors.push(format!("{}: {e}", line.text));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    scene.errors = errors;
    scene
}

fn polyline(line: &GraphLine, points: Vec<(f64, f64)>, closed: bool, fill: bool) -> Draw {
    Draw::Polyline {
        points,
        color: line.color.clone(),
        width: line.width,
        dash: line.dash.clone(),
        closed,
        fill,
    }
}

fn push_geom(draws: &mut Vec<Draw>, geom: Geom, line: &GraphLine) {
    match geom {
        Geom::Polygon(pts) => draws.push(Draw::Polyline {
            points: pts,
            color: line.color.clone(),
            width: line.width,
            dash: line.dash.clone(),
            closed: true,
            fill: true,
        }),
        Geom::Segment(a, b) => draws.push(Draw::Polyline {
            points: vec![a, b],
            color: line.color.clone(),
            width: line.width,
            dash: line.dash.clone(),
            closed: false,
            fill: false,
        }),
        Geom::Circle { center, r } => {
            let mut pts = Vec::with_capacity(73);
            for i in 0..72 {
                let a = std::f64::consts::TAU * i as f64 / 72.0;
                pts.push((center.0 + r * a.cos(), center.1 + r * a.sin()));
            }
            draws.push(Draw::Polyline {
                points: pts,
                color: line.color.clone(),
                width: line.width,
                dash: line.dash.clone(),
                closed: true,
                fill: false,
            });
        }
    }
}

#[allow(clippy::needless_range_loop)]
fn contour_segments(
    expr: &str,
    vars: &BTreeMap<String, f64>,
    (xmin, xmax, ymin, ymax): (f64, f64, f64, f64),
    n: usize,
) -> Vec<((f64, f64), (f64, f64))> {
    let mut grid = vec![vec![0.0f64; n + 1]; n + 1];
    for iy in 0..=n {
        let y = ymin + (ymax - ymin) * iy as f64 / n as f64;
        for ix in 0..=n {
            let x = xmin + (xmax - xmin) * ix as f64 / n as f64;
            let mut v = vars.clone();
            v.insert("x".into(), x);
            v.insert("y".into(), y);
            grid[iy][ix] = eval_norm(expr, &v).unwrap_or(f64::NAN);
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
                // pair consecutive entry/exit crossings
                for chunk in pts.chunks(2) {
                    if chunk.len() == 2 {
                        segs.push((chunk[0], chunk[1]));
                    }
                }
            }
        }
    }
    segs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data;

    #[test]
    fn normalization_inserts_implicit_multiplication() {
        assert_eq!(normalize_expr("4e"), "4*e");
        assert_eq!(normalize_expr("2x"), "2*x");
        assert_eq!(normalize_expr("7a"), "7*a");
        assert_eq!(normalize_expr("a t"), "a*t");
        assert_eq!(normalize_expr("2 sin(x)"), "2*sin(x)");
        assert_eq!(normalize_expr("60°"), "60*(pi/180)");
        assert_eq!(normalize_expr("theta"), "theta");
    }

    #[test]
    fn invalid_custom_line_surfaces_parser_error_and_valid_line_draws() {
        let bad = PresetItem {
            id: "bad".into(),
            text: "y = sin(".into(),
            color: "#000".into(),
            ..Default::default()
        };
        let bad_scene = build_scene(
            &[parse_line(&bad)],
            &BTreeMap::new(),
            (-5.0, 5.0, -5.0, 5.0),
        );
        assert!(bad_scene.draws.is_empty());
        assert!(
            !bad_scene.errors.is_empty(),
            "invalid expression should report an error"
        );
        assert!(
            bad_scene.errors[0].contains("sin("),
            "error should name the line: {:?}",
            bad_scene.errors
        );

        let good = PresetItem {
            id: "good".into(),
            text: "y = sin(x)".into(),
            color: "#000".into(),
            ..Default::default()
        };
        let good_scene = build_scene(
            &[parse_line(&good)],
            &BTreeMap::new(),
            (-5.0, 5.0, -5.0, 5.0),
        );
        assert!(!good_scene.draws.is_empty());
        assert!(
            good_scene.errors.is_empty(),
            "valid expression errors: {:?}",
            good_scene.errors
        );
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
        }
    }
}
