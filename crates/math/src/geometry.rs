//! Computational geometry: Bézier curves, SVG path parsing/flattening, convex
//! hulls, convex polygon helpers, quad→ellipse fitting and simple projections.
//!
//! Existing `ellipse` kernels are re-exported here so visualization code has a
//! single geometry module.  All algorithms are pure Rust and host-testable.
//!
//! # Example
//! ```
//! use mathnx_math::geometry::{convex_hull, cubic_bezier};
//! use mathnx_math::linalg::Vec2;
//!
//! let mid = cubic_bezier(Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0), 0.5);
//! assert!((mid.y - 0.75).abs() < 1e-12);
//! let hull = convex_hull(&[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5), (0.5, 1.0)]);
//! assert_eq!(hull.len(), 3);
//! ```

use crate::linalg::{Vec2, Vec3};

pub use crate::ellipse::{
    check_convex, is_convex, quad_area, quad_ellipse, quad_to_ellipse, Ellipse, Point, Quad,
};

// ───────────────────────────── Bézier ──────────────────────────────────

/// Evaluate a quadratic Bézier curve.
#[inline]
pub fn quadratic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, t: f64) -> Vec2 {
    let u = 1.0 - t;
    p0 * (u * u) + p1 * (2.0 * u * t) + p2 * (t * t)
}

/// Derivative of a quadratic Bézier curve.
#[inline]
pub fn quadratic_bezier_derivative(p0: Vec2, p1: Vec2, p2: Vec2, t: f64) -> Vec2 {
    (p1 - p0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)
}

/// Evaluate a cubic Bézier curve.
pub fn cubic_bezier(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f64) -> Vec2 {
    let u = 1.0 - t;
    p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t)
}

/// Derivative of a cubic Bézier curve.
pub fn cubic_bezier_derivative(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f64) -> Vec2 {
    let u = 1.0 - t;
    (p1 - p0) * (3.0 * u * u) + (p2 - p1) * (6.0 * u * t) + (p3 - p2) * (3.0 * t * t)
}

/// de Casteljau split of a cubic curve at parameter `t`.
pub fn cubic_subdivide(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    t: f64,
) -> ((Vec2, Vec2, Vec2, Vec2), (Vec2, Vec2, Vec2, Vec2)) {
    let a = p0.lerp(p1, t);
    let b = p1.lerp(p2, t);
    let c = p2.lerp(p3, t);
    let d = a.lerp(b, t);
    let e = b.lerp(c, t);
    let f = d.lerp(e, t);
    ((p0, a, d, f), (f, e, c, p3))
}

/// Append a flattened cubic Bézier polyline (excluding `p0`, including `p3`)
/// using adaptive subdivision to `tolerance` pixels.
pub fn flatten_cubic(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    tolerance: f64,
    out: &mut Vec<(f64, f64)>,
) {
    fn recurse(
        p0: Vec2,
        p1: Vec2,
        p2: Vec2,
        p3: Vec2,
        tol: f64,
        depth: usize,
        out: &mut Vec<(f64, f64)>,
    ) {
        let chord = (p3 - p0).length();
        let d1 = point_line_distance(p1, p0, p3);
        let d2 = point_line_distance(p2, p0, p3);
        if depth >= 16 || (d1.max(d2) <= tol && chord <= tol * 4.0) || chord < 1e-9 {
            out.push((p3.x, p3.y));
            return;
        }
        let ((a0, a1, a2, a3), (b0, b1, b2, b3)) = cubic_subdivide(p0, p1, p2, p3, 0.5);
        recurse(a0, a1, a2, a3, tol, depth + 1, out);
        recurse(b0, b1, b2, b3, tol, depth + 1, out);
    }
    out.push((p0.x, p0.y));
    recurse(p0, p1, p2, p3, tolerance.max(1e-6), 0, out);
}

fn point_line_distance(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 < 1e-20 {
        return (p - a).length();
    }
    ab.cross(p - a).abs() / len2.sqrt()
}

// ─────────────────────────── SVG path utils ────────────────────────────

/// Absolute SVG path command subset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCommand {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    QuadTo(f64, f64, f64, f64),
    CubicTo(f64, f64, f64, f64, f64, f64),
    Close,
}

fn parse_numbers(args: &str) -> Result<Vec<f64>, String> {
    let bytes = args.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        if bytes[i] == b'+' || bytes[i] == b'-' {
            i += 1;
        }
        let mut digits = false;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
                digits = true;
            }
        }
        if !digits {
            return Err(format!("expected number at '{}'", &args[start..]));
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
        let num: f64 = args[start..i]
            .parse()
            .map_err(|_| format!("bad coordinate '{}'", &args[start..i]))?;
        out.push(num);
    }
    Ok(out)
}

/// Parse an SVG path data string (`M/L/H/V/Q/T/C/S/Z`, absolute and relative).
pub fn parse_svg_path(d: &str) -> Result<Vec<PathCommand>, String> {
    let mut commands = Vec::new();
    let mut current = Vec2::ZERO;
    let mut start = Vec2::ZERO;
    let mut last_ctrl: Option<Vec2> = None;
    let mut last_cmd: Option<char> = None;
    let bytes = d.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let ch = bytes[i] as char;
        i += 1;
        let cmd = ch;
        let relative = cmd.is_ascii_lowercase();
        let up = cmd.to_ascii_uppercase();
        // Read argument string up to the next command letter.
        let arg_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
            i += 1;
        }
        let arg_str = &d[arg_start..i];
        let nums = parse_numbers(arg_str)?;
        match up {
            'Z' => {
                commands.push(PathCommand::Close);
                current = start;
                last_ctrl = None;
                last_cmd = Some('Z');
                continue;
            }
            'M' | 'L' | 'Q' | 'C' | 'H' | 'V' | 'S' | 'T' => {}
            _ => return Err(format!("unsupported SVG path command '{cmd}'")),
        }
        if nums.is_empty() {
            return Err(format!("missing arguments for path command '{cmd}'"));
        }
        if up == 'M' || up == 'L' || up == 'T' {
            if nums.len() % 2 != 0 {
                return Err(format!("command '{cmd}' needs coordinate pairs"));
            }
            let mut idx = 0;
            let mut first = true;
            while idx < nums.len() {
                let mut p = Vec2::new(nums[idx], nums[idx + 1]);
                if relative {
                    p += current;
                }
                if up == 'M' && first {
                    commands.push(PathCommand::MoveTo(p.x, p.y));
                    current = p;
                    start = p;
                    first = false;
                } else if up == 'M' {
                    commands.push(PathCommand::LineTo(p.x, p.y));
                    current = p;
                } else if up == 'T' {
                    let ctrl = match (last_cmd, last_ctrl) {
                        (Some('Q'), Some(c)) => current * 2.0 - c,
                        _ => current,
                    };
                    commands.push(PathCommand::QuadTo(ctrl.x, ctrl.y, p.x, p.y));
                    last_ctrl = Some(ctrl);
                    current = p;
                } else {
                    commands.push(PathCommand::LineTo(p.x, p.y));
                    current = p;
                    last_ctrl = None;
                }
                last_cmd = Some(if up == 'M' && idx == 0 {
                    'M'
                } else if up == 'T' {
                    'T'
                } else {
                    'L'
                });
                idx += 2;
            }
        } else if up == 'H' {
            for v in nums {
                let x = if relative { current.x + v } else { v };
                current.x = x;
                commands.push(PathCommand::LineTo(current.x, current.y));
                last_ctrl = None;
                last_cmd = Some('H');
            }
        } else if up == 'V' {
            for v in nums {
                let y = if relative { current.y + v } else { v };
                current.y = y;
                commands.push(PathCommand::LineTo(current.x, current.y));
                last_ctrl = None;
                last_cmd = Some('V');
            }
        } else if up == 'Q' {
            if nums.len() % 4 != 0 {
                return Err(format!("command '{cmd}' needs quads of 4 numbers"));
            }
            let mut idx = 0;
            while idx < nums.len() {
                let mut c = Vec2::new(nums[idx], nums[idx + 1]);
                let mut p = Vec2::new(nums[idx + 2], nums[idx + 3]);
                if relative {
                    c += current;
                    p += current;
                }
                commands.push(PathCommand::QuadTo(c.x, c.y, p.x, p.y));
                last_ctrl = Some(c);
                last_cmd = Some('Q');
                current = p;
                idx += 4;
            }
        } else if up == 'C' {
            if nums.len() % 6 != 0 {
                return Err(format!("command '{cmd}' needs sextuples of 6 numbers"));
            }
            let mut idx = 0;
            while idx < nums.len() {
                let mut c1 = Vec2::new(nums[idx], nums[idx + 1]);
                let mut c2 = Vec2::new(nums[idx + 2], nums[idx + 3]);
                let mut p = Vec2::new(nums[idx + 4], nums[idx + 5]);
                if relative {
                    c1 += current;
                    c2 += current;
                    p += current;
                }
                commands.push(PathCommand::CubicTo(c1.x, c1.y, c2.x, c2.y, p.x, p.y));
                last_ctrl = Some(c2);
                last_cmd = Some('C');
                current = p;
                idx += 6;
            }
        } else if up == 'S' {
            if nums.len() % 4 != 0 {
                return Err(format!("command '{cmd}' needs quads of 4 numbers"));
            }
            let mut idx = 0;
            while idx < nums.len() {
                let c1 = match (last_cmd, last_ctrl) {
                    (Some('C'), Some(c)) => {
                        let c2 = current * 2.0 - c;
                        c2
                    }
                    _ => current,
                };
                let mut c2 = Vec2::new(nums[idx], nums[idx + 1]);
                let mut p = Vec2::new(nums[idx + 2], nums[idx + 3]);
                if relative {
                    c2 += current;
                    p += current;
                }
                commands.push(PathCommand::CubicTo(c1.x, c1.y, c2.x, c2.y, p.x, p.y));
                last_ctrl = Some(c2);
                last_cmd = Some('S');
                current = p;
                idx += 4;
            }
        }
    }
    Ok(commands)
}

/// Flatten an SVG path command list into polylines (one per subpath).
pub fn flatten_path(commands: &[PathCommand], tolerance: f64) -> Vec<Vec<(f64, f64)>> {
    let mut polylines: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut current_poly: Vec<(f64, f64)> = Vec::new();
    let mut current = Vec2::ZERO;
    let mut start = Vec2::ZERO;
    for cmd in commands {
        match *cmd {
            PathCommand::MoveTo(x, y) => {
                if !current_poly.is_empty() {
                    polylines.push(std::mem::take(&mut current_poly));
                }
                current = Vec2::new(x, y);
                start = current;
                current_poly.push((x, y));
            }
            PathCommand::LineTo(x, y) => {
                if current_poly.is_empty() {
                    current_poly.push((current.x, current.y));
                }
                current_poly.push((x, y));
                current = Vec2::new(x, y);
            }
            PathCommand::QuadTo(cx, cy, x, y) => {
                if current_poly.is_empty() {
                    current_poly.push((current.x, current.y));
                }
                let ctrl = Vec2::new(cx, cy);
                let end = Vec2::new(x, y);
                let steps = (((ctrl - current).length() + (end - ctrl).length())
                    / tolerance.max(1e-3))
                .ceil()
                .clamp(2.0, 512.0) as usize;
                for s in 1..=steps {
                    let t = s as f64 / steps as f64;
                    let p = quadratic_bezier(current, ctrl, end, t);
                    current_poly.push((p.x, p.y));
                }
                current = end;
            }
            PathCommand::CubicTo(c1x, c1y, c2x, c2y, x, y) => {
                if current_poly.is_empty() {
                    current_poly.push((current.x, current.y));
                }
                let c1 = Vec2::new(c1x, c1y);
                let c2 = Vec2::new(c2x, c2y);
                let end = Vec2::new(x, y);
                let mut pts = Vec::new();
                flatten_cubic(current, c1, c2, end, tolerance, &mut pts);
                current_poly.extend_from_slice(&pts[1..]);
                current = end;
            }
            PathCommand::Close => {
                if !current_poly.is_empty() {
                    current_poly.push((start.x, start.y));
                    polylines.push(std::mem::take(&mut current_poly));
                }
                current = start;
            }
        }
    }
    if !current_poly.is_empty() {
        polylines.push(current_poly);
    }
    polylines
}

/// Serialise commands back to a compact SVG path string.
pub fn path_to_svg(commands: &[PathCommand]) -> String {
    let mut out = String::new();
    for cmd in commands {
        if !out.is_empty() {
            out.push(' ');
        }
        match *cmd {
            PathCommand::MoveTo(x, y) => out.push_str(&format!("M {x} {y}")),
            PathCommand::LineTo(x, y) => out.push_str(&format!("L {x} {y}")),
            PathCommand::QuadTo(cx, cy, x, y) => out.push_str(&format!("Q {cx} {cy} {x} {y}")),
            PathCommand::CubicTo(a, b, c, d, e, f) => {
                out.push_str(&format!("C {a} {b} {c} {d} {e} {f}"))
            }
            PathCommand::Close => out.push('Z'),
        }
    }
    out
}

// ──────────────────────────── polygons ─────────────────────────────────

/// Andrew's monotone-chain convex hull; returns vertices counter-clockwise
/// without repeating the first vertex at the end.
pub fn convex_hull(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    let mut pts: Vec<(f64, f64)> = points.to_vec();
    pts.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    });
    pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-15 && (a.1 - b.1).abs() < 1e-15);
    if pts.len() <= 2 {
        return pts;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| -> f64 {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    let mut lower: Vec<(f64, f64)> = Vec::with_capacity(pts.len());
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 1e-15
        {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<(f64, f64)> = Vec::with_capacity(pts.len());
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 1e-15
        {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Signed area (shoelace; positive for counter-clockwise in y-up coordinates).
pub fn polygon_signed_area(points: &[(f64, f64)]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut s = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        s += a.0 * b.1 - b.0 * a.1;
    }
    s * 0.5
}

pub fn polygon_area(points: &[(f64, f64)]) -> f64 {
    polygon_signed_area(points).abs()
}

/// Area-weighted polygon centroid (falls back to vertex mean for degenerates).
pub fn polygon_centroid(points: &[(f64, f64)]) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let a = polygon_signed_area(points);
    if a.abs() < 1e-14 {
        let n = points.len() as f64;
        return (
            points.iter().map(|p| p.0).sum::<f64>() / n,
            points.iter().map(|p| p.1).sum::<f64>() / n,
        );
    }
    let mut cx = 0.0;
    let mut cy = 0.0;
    for i in 0..points.len() {
        let p = points[i];
        let q = points[(i + 1) % points.len()];
        let f = p.0 * q.1 - q.0 * p.1;
        cx += (p.0 + q.0) * f;
        cy += (p.1 + q.1) * f;
    }
    (cx / (6.0 * a), cy / (6.0 * a))
}

/// Even-odd point-in-polygon test.
pub fn point_in_polygon(p: (f64, f64), poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        let hit = ((a.1 > p.1) != (b.1 > p.1))
            && (p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1 + 1e-30) + a.0);
        if hit {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Euclidean distance from `p` to segment `a-b`.
pub fn distance_point_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = p.0 - a.0;
    let wy = p.1 - a.1;
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 1e-20 {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = wx - vx * t;
    let dy = wy - vy * t;
    (dx * dx + dy * dy).sqrt()
}

/// Proper segment intersection point (excluding parallel/collinear cases).
pub fn segment_intersection(
    a1: (f64, f64),
    a2: (f64, f64),
    b1: (f64, f64),
    b2: (f64, f64),
) -> Option<(f64, f64)> {
    let dax = a2.0 - a1.0;
    let day = a2.1 - a1.1;
    let dbx = b2.0 - b1.0;
    let dby = b2.1 - b1.1;
    let denom = dax * dby - day * dbx;
    if denom.abs() < 1e-14 {
        return None;
    }
    let t = ((b1.0 - a1.0) * dby - (b1.1 - a1.1) * dbx) / denom;
    let u = ((b1.0 - a1.0) * day - (b1.1 - a1.1) * dax) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some((a1.0 + dax * t, a1.1 + day * t))
    } else {
        None
    }
}

// ───────────────────────────── projections ─────────────────────────────

/// Perspective-project a world point into normalized device coordinates.
/// Returns `(ndc_x, ndc_y, view_depth)` where `ndc_*` lie in `[-1, 1]` for
/// points inside the frustum and depth is positive along the view direction.
pub fn project_perspective(
    point: Vec3,
    eye: Vec3,
    target: Vec3,
    up: Vec3,
    fov_y_deg: f64,
    aspect: f64,
    near: f64,
) -> Option<(f64, f64, f64)> {
    let forward = (target - eye).normalized();
    let right = forward.cross(up).normalized();
    let true_up = right.cross(forward);
    let rel = point - eye;
    let depth = rel.dot(forward);
    if depth <= near || !depth.is_finite() {
        return None;
    }
    let f = 1.0 / (fov_y_deg.to_radians() * 0.5).tan();
    let ndc_x = (rel.dot(right) * f / aspect.max(1e-9)) / depth;
    let ndc_y = (rel.dot(true_up) * f) / depth;
    if ndc_x.is_finite() && ndc_y.is_finite() {
        Some((ndc_x, ndc_y, depth))
    } else {
        None
    }
}

/// Orthographic projection into normalized device coordinates.
pub fn project_orthographic(
    point: Vec3,
    eye: Vec3,
    target: Vec3,
    up: Vec3,
    half_height: f64,
    aspect: f64,
    near: f64,
) -> Option<(f64, f64, f64)> {
    let forward = (target - eye).normalized();
    let right = forward.cross(up).normalized();
    let true_up = right.cross(forward);
    let rel = point - eye;
    let depth = rel.dot(forward);
    if depth <= near || half_height <= 0.0 || aspect <= 0.0 {
        return None;
    }
    let ndc_x = rel.dot(right) / (half_height * aspect);
    let ndc_y = rel.dot(true_up) / half_height;
    Some((ndc_x, ndc_y, depth))
}

/// Map normalized device coordinates into a pixel viewport (y flipped down).
pub fn ndc_to_viewport(ndc_x: f64, ndc_y: f64, width: f64, height: f64) -> (f64, f64) {
    ((ndc_x * 0.5 + 0.5) * width, (0.5 - ndc_y * 0.5) * height)
}

/// Wrap an angle in radians into `(-π, π]`.
#[inline]
pub fn wrap_angle(a: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let mut x = a % TAU;
    if x > PI {
        x -= TAU;
    }
    if x <= -PI {
        x += TAU;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-8
    }

    #[test]
    fn bezier_endpoints_and_derivatives() {
        let p0 = Vec2::new(0.0, 0.0);
        let p1 = Vec2::new(0.0, 1.0);
        let p2 = Vec2::new(1.0, 1.0);
        let p3 = Vec2::new(1.0, 0.0);
        assert_eq!(cubic_bezier(p0, p1, p2, p3, 0.0), p0);
        assert_eq!(cubic_bezier(p0, p1, p2, p3, 1.0), p3);
        let d0 = cubic_bezier_derivative(p0, p1, p2, p3, 0.0);
        assert!(close(d0.x, 0.0) && close(d0.y, 3.0));
        let mid = cubic_bezier(p0, p1, p2, p3, 0.5);
        assert!(close(mid.x, 0.5) && close(mid.y, 0.75));
        let qmid = quadratic_bezier(p0, p1, p3, 0.5);
        assert!(close(qmid.y, 0.5));
        let mut pts = Vec::new();
        flatten_cubic(p0, p1, p2, p3, 0.01, &mut pts);
        assert!(pts.len() > 5 && pts.len() < 200);
        assert_eq!(pts.first().copied(), Some((0.0, 0.0)));
        assert_eq!(pts.last().copied(), Some((1.0, 0.0)));
        let ((_, _, _, f), (_, _, _, _)) = cubic_subdivide(p0, p1, p2, p3, 0.5);
        assert!(close(f.x, mid.x) && close(f.y, mid.y));
    }

    #[test]
    fn svg_path_parsing_flattening_and_roundtrip() {
        let cmds = parse_svg_path("M 0 0 L 10 0 l 0 10 H 0 V 0 Z").unwrap();
        assert_eq!(cmds.len(), 6);
        assert!(matches!(cmds[0], PathCommand::MoveTo(0.0, 0.0)));
        assert!(matches!(cmds[1], PathCommand::LineTo(10.0, 0.0)));
        assert!(matches!(cmds[2], PathCommand::LineTo(10.0, 10.0)));
        assert!(matches!(cmds[3], PathCommand::LineTo(0.0, 10.0)));
        assert_eq!(cmds[5], PathCommand::Close);
        let lines = flatten_path(&cmds, 0.1);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].len() >= 5);
        let svg = path_to_svg(&cmds);
        let reparsed = parse_svg_path(&svg).unwrap();
        assert_eq!(reparsed.len(), cmds.len());
        let curve = parse_svg_path("M0,0 C 0,1 1,1 1,0 Q 0.5,-0.5 0,0 Z").unwrap();
        assert_eq!(curve.len(), 4);
        let flat = flatten_path(&curve, 0.05);
        assert!(!flat.is_empty() && flat[0].len() > 8);
        assert!(parse_svg_path("M 0 0 A 5 5 0 0 1 10 10").is_err());
        assert!(parse_svg_path("M 0 0 L 10").is_err());
    }

    #[test]
    fn hull_area_centroid_and_intersections() {
        let pts = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (0.0, 2.0),
            (1.0, 1.0),
            (1.0, 0.5),
        ];
        let hull = convex_hull(&pts);
        assert_eq!(hull.len(), 4);
        assert!(close(polygon_area(&hull), 4.0));
        let c = polygon_centroid(&hull);
        assert!(close(c.0, 1.0) && close(c.1, 1.0));
        assert!(point_in_polygon((1.0, 1.0), &hull));
        assert!(!point_in_polygon((3.0, 1.0), &hull));
        assert!(close(
            distance_point_segment((0.0, 1.0), (0.0, 0.0), (2.0, 0.0)),
            1.0
        ));
        let hit = segment_intersection((0.0, 0.0), (2.0, 2.0), (0.0, 2.0), (2.0, 0.0)).unwrap();
        assert!(close(hit.0, 1.0) && close(hit.1, 1.0));
        assert!(segment_intersection((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)).is_none());
        let q = Quad {
            a: Point::new(0.0, 0.0),
            b: Point::new(2.0, 0.0),
            c: Point::new(2.0, 2.0),
            d: Point::new(0.0, 2.0),
        };
        assert!(quad_ellipse(&q).is_some());
    }

    #[test]
    fn perspective_and_orthographic_projection() {
        let eye = Vec3::new(0.0, 0.0, 5.0);
        let target = Vec3::ZERO;
        let up = Vec3::new(0.0, 1.0, 0.0);
        let (x, y, depth) =
            project_perspective(Vec3::ZERO, eye, target, up, 60.0, 1.0, 0.1).unwrap();
        assert!(close(x, 0.0) && close(y, 0.0) && close(depth, 5.0));
        let (sx, sy) = ndc_to_viewport(x, y, 800.0, 600.0);
        assert!(close(sx, 400.0) && close(sy, 300.0));
        assert!(
            project_perspective(Vec3::new(0.0, 0.0, 4.9), eye, target, up, 60.0, 1.0, 0.2)
                .is_none()
        );
        let (ox, oy, od) =
            project_orthographic(Vec3::new(1.0, 1.0, 0.0), eye, target, up, 2.0, 2.0, 0.1).unwrap();
        assert!(close(ox, 0.25) && close(oy, 0.5) && close(od, 5.0));
    }
}
