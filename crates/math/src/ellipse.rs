//! Largest inscribed ellipse of a convex quadrilateral.
//!
//! Port of the algorithm described by Christopher Brierley Jones: reconstruct the
//! projective matrix mapping the unit square to the quadrilateral, invert it, and
//! read the ellipse parameters from the resulting conic coefficients.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quad {
    pub a: Point,
    pub b: Point,
    pub c: Point,
    pub d: Point,
}

impl Quad {
    /// Vertex by name (`a`, `b`, `c` or `d`).
    pub fn get(&self, name: char) -> Option<Point> {
        match name {
            'a' => Some(self.a),
            'b' => Some(self.b),
            'c' => Some(self.c),
            'd' => Some(self.d),
            _ => None,
        }
    }

    pub fn set(&mut self, name: char, p: Point) -> bool {
        match name {
            'a' => self.a = p,
            'b' => self.b = p,
            'c' => self.c = p,
            'd' => self.d = p,
            _ => return false,
        }
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    pub center_x: f64,
    pub center_y: f64,
    pub radius_a: f64,
    pub radius_b: f64,
    pub angle: f64,
}

/// Check whether the quadrilateral `A, B, C, D` is convex (in the orientation
/// assumed by the original implementation).
pub fn check_convex(a: Point, b: Point, c: Point, d: Point) -> bool {
    let denom = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
    if denom == 0.0 {
        return false;
    }
    let alpha = ((b.y - c.y) * (d.x - c.x) + (c.x - b.x) * (d.y - c.y)) / denom;
    let beta = ((c.y - a.y) * (d.x - c.x) + (a.x - c.x) * (d.y - c.y)) / denom;
    let gamma = 1.0 - alpha - beta;
    alpha > 0.0 && beta < 0.0 && gamma > 0.0
}

pub fn is_convex(q: &Quad) -> bool {
    check_convex(q.a, q.b, q.c, q.d)
}

/// Convert the convex quadrilateral `W, X, Y, Z` into its largest inscribed ellipse.
/// Returns `None` when the transformation matrix is singular or the result is not finite.
pub fn quad_to_ellipse(w: Point, x: Point, y: Point, z: Point) -> Option<Ellipse> {
    // Reconstruct the matrix that transforms the unit square ((-1,-1), (1,1))
    // into the quad (W, X, Y, Z).
    let m00 = x.x * y.x * z.y - w.x * y.x * z.y - x.x * y.y * z.x + w.x * y.y * z.x
        - w.x * x.y * z.x
        + w.y * x.x * z.x
        + w.x * x.y * y.x
        - w.y * x.x * y.x;
    let m01 = w.x * y.x * z.y - w.x * x.x * z.y - x.x * y.y * z.x + x.y * y.x * z.x
        - w.y * y.x * z.x
        + w.y * x.x * z.x
        + w.x * x.x * y.y
        - w.x * x.y * y.x;
    let m02 = x.x * y.x * z.y - w.x * x.x * z.y - w.x * y.y * z.x - x.y * y.x * z.x
        + w.y * y.x * z.x
        + w.x * x.y * z.x
        + w.x * x.x * y.y
        - w.y * x.x * y.x;
    let m10 = x.y * y.x * z.y - w.y * y.x * z.y - w.x * x.y * z.y + w.y * x.x * z.y
        - x.y * y.y * z.x
        + w.y * y.y * z.x
        + w.x * x.y * y.y
        - w.y * x.x * y.y;
    let m11 =
        -x.x * y.y * z.y + w.x * y.y * z.y + x.y * y.x * z.y - w.x * x.y * z.y - w.y * y.y * z.x
            + w.y * x.y * z.x
            + w.y * x.x * y.y
            - w.y * x.y * y.x;
    let m12 =
        x.x * y.y * z.y - w.x * y.y * z.y + w.y * y.x * z.y - w.y * x.x * z.y - x.y * y.y * z.x
            + w.y * x.y * z.x
            + w.x * x.y * y.y
            - w.y * x.y * y.x;
    let m20 = x.x * z.y - w.x * z.y - x.y * z.x + w.y * z.x - x.x * y.y + w.x * y.y + x.y * y.x
        - w.y * y.x;
    let m21 = y.x * z.y - x.x * z.y - y.y * z.x + x.y * z.x + w.x * y.y - w.y * y.x - w.x * x.y
        + w.y * x.x;
    let m22 = y.x * z.y - w.x * z.y - y.y * z.x + w.y * z.x + x.x * y.y - x.y * y.x + w.x * x.y
        - w.y * x.x;

    // Invert the matrix.
    let determinant = m00 * (m11 * m22 - m21 * m12) - m01 * (m10 * m22 - m12 * m20)
        + m02 * (m10 * m21 - m11 * m20);
    if determinant == 0.0 || !determinant.is_finite() {
        return None;
    }
    let invdet = 1.0 / determinant;
    let j = (m11 * m22 - m21 * m12) * invdet;
    let k = -(m01 * m22 - m02 * m21) * invdet;
    let l = (m01 * m12 - m02 * m11) * invdet;
    let m = -(m10 * m22 - m12 * m20) * invdet;
    let n = (m00 * m22 - m02 * m20) * invdet;
    let o = -(m00 * m12 - m10 * m02) * invdet;
    let p = (m10 * m21 - m20 * m11) * invdet;
    let q = -(m00 * m21 - m20 * m01) * invdet;
    let r = (m00 * m11 - m10 * m01) * invdet;

    // Extract ellipse coefficients from the matrix.
    let a = j * j + m * m - p * p;
    let b = j * k + m * n - p * q;
    let c = k * k + n * n - q * q;
    let d = j * l + m * o - p * r;
    let f = k * l + n * o - q * r;
    let g = l * l + o * o - r * r;

    // Centre.
    let denom = b * b - a * c;
    if denom == 0.0 || !denom.is_finite() {
        return None;
    }
    let center_x = (c * d - b * f) / denom;
    let center_y = (a * f - b * d) / denom;

    // Radii.
    let common = a * f * f + c * d * d + g * b * b - 2.0 * b * d * f - a * c * g;
    let root = ((a - c) * (a - c) + 4.0 * b * b).sqrt();
    let radius_a = (2.0 * common / (denom * (root - (a + c)))).sqrt();
    let radius_b = (2.0 * common / (denom * (-root - (a + c)))).sqrt();

    // Rotation.
    let angle = if b == 0.0 && a <= c {
        0.0
    } else if b == 0.0 && a >= c {
        std::f64::consts::PI / 2.0
    } else {
        std::f64::consts::PI / 2.0 + 0.5 * (std::f64::consts::PI / 2.0 - (a - c).atan2(2.0 * b))
    };

    let ellipse = Ellipse {
        center_x,
        center_y,
        radius_a,
        radius_b,
        angle,
    };
    if ellipse.center_x.is_finite()
        && ellipse.center_y.is_finite()
        && ellipse.radius_a.is_finite()
        && ellipse.radius_b.is_finite()
        && ellipse.angle.is_finite()
    {
        Some(ellipse)
    } else {
        None
    }
}

/// Apply the quadrilateral formula to a whole quad (returns `None` when not convex).
pub fn quad_ellipse(q: &Quad) -> Option<Ellipse> {
    if !is_convex(q) {
        return None;
    }
    quad_to_ellipse(q.a, q.b, q.c, q.d)
}

/// Signed area (shoelace); positive for clockwise in screen coordinates.
pub fn quad_area(q: &Quad) -> f64 {
    let pts = [q.a, q.b, q.c, q.d];
    let mut s = 0.0;
    for i in 0..4 {
        let p = pts[i];
        let n = pts[(i + 1) % 4];
        s += p.x * n.y - n.x * p.y;
    }
    s * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Quad {
        Quad {
            a: Point::new(-200.0, -200.0),
            b: Point::new(200.0, -200.0),
            c: Point::new(200.0, 200.0),
            d: Point::new(-200.0, 200.0),
        }
    }

    #[test]
    fn square_is_convex_and_inscribes_circle() {
        let q = square();
        assert!(is_convex(&q));
        let e = quad_ellipse(&q).unwrap();
        assert!(e.center_x.abs() < 1e-6, "cx {}", e.center_x);
        assert!(e.center_y.abs() < 1e-6, "cy {}", e.center_y);
        assert!((e.radius_a - 200.0).abs() < 1e-6, "ra {}", e.radius_a);
        assert!((e.radius_b - 200.0).abs() < 1e-6, "rb {}", e.radius_b);
    }

    #[test]
    fn rectangle_inscribes_ellipse_with_semi_axes() {
        let q = Quad {
            a: Point::new(0.0, 0.0),
            b: Point::new(400.0, 0.0),
            c: Point::new(400.0, 200.0),
            d: Point::new(0.0, 200.0),
        };
        assert!(is_convex(&q));
        let e = quad_ellipse(&q).unwrap();
        assert!((e.center_x - 200.0).abs() < 1e-6, "cx {}", e.center_x);
        assert!((e.center_y - 100.0).abs() < 1e-6, "cy {}", e.center_y);
        let mut radii = [e.radius_a, e.radius_b];
        radii.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!((radii[0] - 100.0).abs() < 1e-6, "small {}", radii[0]);
        assert!((radii[1] - 200.0).abs() < 1e-6, "large {}", radii[1]);
    }

    #[test]
    fn dart_is_not_convex() {
        let q = Quad {
            a: Point::new(-200.0, -200.0),
            b: Point::new(200.0, -200.0),
            c: Point::new(0.0, 0.0),
            d: Point::new(-200.0, 200.0),
        };
        assert!(!is_convex(&q));
        assert!(quad_ellipse(&q).is_none());
    }

    #[test]
    fn degenerate_quad_returns_none() {
        let q = Quad {
            a: Point::new(0.0, 0.0),
            b: Point::new(1.0, 0.0),
            c: Point::new(2.0, 0.0),
            d: Point::new(3.0, 0.0),
        };
        assert!(!is_convex(&q));
        assert!(quad_to_ellipse(q.a, q.b, q.c, q.d).is_none());
    }
}
