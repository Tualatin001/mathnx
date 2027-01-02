//! Small dense linear algebra, vector/matrix primitives and GF(2) helpers.
//!
//! The types here are deliberately dependency free and allocation-light.  They
//! cover the 2D/3D/4D transformations used by the visualization crates as well
//! as the small (<= 64) dense systems that appear in PCA, least-squares fits
//! and phase-space models.
//!
//! # Example
//! ```
//! use mathnx_math::linalg::{Dense, Mat2, Vec2};
//!
//! let m = Mat2::rotation(std::f64::consts::FRAC_PI_2);
//! let v = m * Vec2::new(1.0, 0.0);
//! assert!((v.x).abs() < 1e-12 && (v.y - 1.0).abs() < 1e-12);
//!
//! let a = Dense::from_rows(&[&[2.0, 1.0], &[1.0, 3.0]]);
//! let x = a.solve(&[3.0, 5.0]).unwrap();
//! assert!((x[0] - 0.8).abs() < 1e-12 && (x[1] - 1.4).abs() < 1e-12);
//! ```

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

pub use rustfft::num_complex::Complex32;
pub use rustfft::num_complex::Complex64;

/// Convenience alias used by the dense/signal kernels.
pub type Complex = Complex64;

/// Construct a `Complex64` from real and imaginary parts.
#[inline]
pub fn complex(re: f64, im: f64) -> Complex64 {
    Complex64::new(re, im)
}

// ───────────────────────────── vectors ─────────────────────────────────

/// Two-dimensional `f64` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

/// Three-dimensional `f64` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Four-dimensional `f64` vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

macro_rules! impl_vec2 {
    () => {
        impl Vec2 {
            pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
            pub const X: Vec2 = Vec2 { x: 1.0, y: 0.0 };
            pub const Y: Vec2 = Vec2 { x: 0.0, y: 1.0 };

            #[inline]
            pub const fn new(x: f64, y: f64) -> Self {
                Self { x, y }
            }
            #[inline]
            pub const fn splat(v: f64) -> Self {
                Self { x: v, y: v }
            }
            #[inline]
            pub fn dot(self, o: Self) -> f64 {
                self.x * o.x + self.y * o.y
            }
            #[inline]
            pub fn perp(self) -> Self {
                Self::new(-self.y, self.x)
            }
            #[inline]
            pub fn cross(self, o: Self) -> f64 {
                self.x * o.y - self.y * o.x
            }
            #[inline]
            pub fn length_sq(self) -> f64 {
                self.dot(self)
            }
            #[inline]
            pub fn length(self) -> f64 {
                self.length_sq().sqrt()
            }
            #[inline]
            pub fn normalized(self) -> Self {
                let l = self.length();
                if l > 1e-15 {
                    self * (1.0 / l)
                } else {
                    Self::ZERO
                }
            }
            #[inline]
            pub fn lerp(self, o: Self, t: f64) -> Self {
                self + (o - self) * t
            }
            #[inline]
            pub fn distance(self, o: Self) -> f64 {
                (self - o).length()
            }
            #[inline]
            pub fn angle(self) -> f64 {
                self.y.atan2(self.x)
            }
            #[inline]
            pub fn rotate(self, angle: f64) -> Self {
                let (s, c) = angle.sin_cos();
                Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
            }
            #[inline]
            pub fn into_array(self) -> [f64; 2] {
                [self.x, self.y]
            }
            #[inline]
            pub fn from_array(a: [f64; 2]) -> Self {
                Self::new(a[0], a[1])
            }
        }
    };
}
impl_vec2!();

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Vec3 = Vec3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    pub const Y: Vec3 = Vec3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    pub const Z: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    /// Common screen/world up axis (alias for [`Vec3::Y`]).
    pub const UP: Vec3 = Vec3::Y;

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    #[inline]
    pub const fn splat(v: f64) -> Self {
        Self { x: v, y: v, z: v }
    }
    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline]
    pub fn length_sq(self) -> f64 {
        self.dot(self)
    }
    #[inline]
    pub fn length(self) -> f64 {
        self.length_sq().sqrt()
    }
    #[inline]
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-15 {
            self * (1.0 / l)
        } else {
            Self::ZERO
        }
    }
    #[inline]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        self + (o - self) * t
    }
    #[inline]
    pub fn distance(self, o: Self) -> f64 {
        (self - o).length()
    }
    #[inline]
    pub fn xy(self) -> (f64, f64) {
        (self.x, self.y)
    }
    #[inline]
    pub fn xz(self) -> (f64, f64) {
        (self.x, self.z)
    }
    #[inline]
    pub fn into_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
    #[inline]
    pub fn from_array(a: [f64; 3]) -> Self {
        Self::new(a[0], a[1], a[2])
    }
    /// Compatibility aliases for legacy vector call sites.
    #[inline]
    pub fn add(self, o: Self) -> Self {
        self + o
    }
    #[inline]
    pub fn sub(self, o: Self) -> Self {
        self - o
    }
    #[inline]
    pub fn scale(self, s: f64) -> Self {
        self * s
    }
    #[inline]
    pub fn len(self) -> f64 {
        self.length()
    }
}

impl Vec4 {
    pub const ZERO: Vec4 = Vec4 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
    pub const X: Vec4 = Vec4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
    pub const Y: Vec4 = Vec4 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
        w: 0.0,
    };
    pub const Z: Vec4 = Vec4 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
        w: 0.0,
    };
    pub const W: Vec4 = Vec4 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }
    #[inline]
    pub const fn splat(v: f64) -> Self {
        Self {
            x: v,
            y: v,
            z: v,
            w: v,
        }
    }
    #[inline]
    pub fn from_vec3(v: Vec3, w: f64) -> Self {
        Self::new(v.x, v.y, v.z, w)
    }
    #[inline]
    pub fn xyz(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }
    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
    }
    #[inline]
    pub fn length_sq(self) -> f64 {
        self.dot(self)
    }
    #[inline]
    pub fn length(self) -> f64 {
        self.length_sq().sqrt()
    }
    #[inline]
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-15 {
            self * (1.0 / l)
        } else {
            Self::ZERO
        }
    }
    #[inline]
    pub fn lerp(self, o: Self, t: f64) -> Self {
        self + (o - self) * t
    }
    #[inline]
    pub fn into_array(self) -> [f64; 4] {
        [self.x, self.y, self.z, self.w]
    }
    #[inline]
    pub fn from_array(a: [f64; 4]) -> Self {
        Self::new(a[0], a[1], a[2], a[3])
    }
}

macro_rules! vec_binops {
    ($t:ident { $($f:ident),+ }) => {
        impl Add for $t {
            type Output = $t;
            #[inline]
            fn add(self, o: $t) -> $t {
                $t::new($(self.$f + o.$f),+)
            }
        }
        impl Sub for $t {
            type Output = $t;
            #[inline]
            fn sub(self, o: $t) -> $t {
                $t::new($(self.$f - o.$f),+)
            }
        }
        impl Mul<f64> for $t {
            type Output = $t;
            #[inline]
            fn mul(self, s: f64) -> $t {
                $t::new($(self.$f * s),+)
            }
        }
        impl Div<f64> for $t {
            type Output = $t;
            #[inline]
            fn div(self, s: f64) -> $t {
                $t::new($(self.$f / s),+)
            }
        }
        impl Neg for $t {
            type Output = $t;
            #[inline]
            fn neg(self) -> $t {
                $t::new($(-self.$f),+)
            }
        }
        impl AddAssign for $t {
            #[inline]
            fn add_assign(&mut self, o: $t) {
                $(self.$f += o.$f;)+
            }
        }
        impl SubAssign for $t {
            #[inline]
            fn sub_assign(&mut self, o: $t) {
                $(self.$f -= o.$f;)+
            }
        }
        impl MulAssign<f64> for $t {
            #[inline]
            fn mul_assign(&mut self, s: f64) {
                $(self.$f *= s;)+
            }
        }
    };
}
vec_binops!(Vec2 { x, y });
vec_binops!(Vec3 { x, y, z });
vec_binops!(Vec4 { x, y, z, w });

// ───────────────────────────── matrices ────────────────────────────────

/// Row-major 2x2 matrix. `m[row][col]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat2(pub [[f64; 2]; 2]);

/// Row-major 3x3 matrix. `m[row][col]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3(pub [[f64; 3]; 3]);

/// Row-major 4x4 matrix. `m[row][col]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f64; 4]; 4]);

impl Mat2 {
    pub const ZERO: Mat2 = Mat2([[0.0; 2]; 2]);
    pub const IDENTITY: Mat2 = Mat2([[1.0, 0.0], [0.0, 1.0]]);
    pub const fn new(m: [[f64; 2]; 2]) -> Self {
        Self(m)
    }
    pub fn from_cols(c0: Vec2, c1: Vec2) -> Self {
        Self([[c0.x, c1.x], [c0.y, c1.y]])
    }
    pub fn transpose(self) -> Self {
        Self([[self.0[0][0], self.0[1][0]], [self.0[0][1], self.0[1][1]]])
    }
    pub fn determinant(self) -> f64 {
        self.0[0][0] * self.0[1][1] - self.0[0][1] * self.0[1][0]
    }
    pub fn trace(self) -> f64 {
        self.0[0][0] + self.0[1][1]
    }
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() < 1e-14 {
            return None;
        }
        let inv = 1.0 / det;
        Some(Self([
            [self.0[1][1] * inv, -self.0[0][1] * inv],
            [-self.0[1][0] * inv, self.0[0][0] * inv],
        ]))
    }
    pub fn mul_vec(self, v: Vec2) -> Vec2 {
        Vec2::new(
            self.0[0][0] * v.x + self.0[0][1] * v.y,
            self.0[1][0] * v.x + self.0[1][1] * v.y,
        )
    }
    pub fn mul_mat(self, o: Self) -> Self {
        let mut out = [[0.0; 2]; 2];
        for i in 0..2 {
            for j in 0..2 {
                out[i][j] = (0..2).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        Self(out)
    }
    pub fn rotation(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self([[c, -s], [s, c]])
    }
    pub fn scaling(sx: f64, sy: f64) -> Self {
        Self([[sx, 0.0], [0.0, sy]])
    }
}

impl Mat3 {
    pub const ZERO: Mat3 = Mat3([[0.0; 3]; 3]);
    pub const IDENTITY: Mat3 = Mat3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    pub const fn new(m: [[f64; 3]; 3]) -> Self {
        Self(m)
    }
    pub fn from_cols(c0: Vec3, c1: Vec3, c2: Vec3) -> Self {
        Self([[c0.x, c1.x, c2.x], [c0.y, c1.y, c2.y], [c0.z, c1.z, c2.z]])
    }
    pub fn transpose(self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[j][i] = self.0[i][j];
            }
        }
        Self(out)
    }
    pub fn determinant(self) -> f64 {
        let m = self.0;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() < 1e-14 {
            return None;
        }
        let m = self.0;
        let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
        let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
        let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
        let c10 = m[0][2] * m[2][1] - m[0][1] * m[2][2];
        let c11 = m[0][0] * m[2][2] - m[0][2] * m[2][0];
        let c12 = m[0][1] * m[2][0] - m[0][0] * m[2][1];
        let c20 = m[0][1] * m[1][2] - m[0][2] * m[1][1];
        let c21 = m[0][2] * m[1][0] - m[0][0] * m[1][2];
        let c22 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let inv = 1.0 / det;
        Some(Self([
            [c00 * inv, c10 * inv, c20 * inv],
            [c01 * inv, c11 * inv, c21 * inv],
            [c02 * inv, c12 * inv, c22 * inv],
        ]))
    }
    pub fn mul_vec(self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.0[0][0] * v.x + self.0[0][1] * v.y + self.0[0][2] * v.z,
            self.0[1][0] * v.x + self.0[1][1] * v.y + self.0[1][2] * v.z,
            self.0[2][0] * v.x + self.0[2][1] * v.y + self.0[2][2] * v.z,
        )
    }
    pub fn mul_mat(self, o: Self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = (0..3).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        Self(out)
    }
    pub fn rotation_x(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]])
    }
    pub fn rotation_y(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])
    }
    pub fn rotation_z(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])
    }
    pub fn scaling(v: Vec3) -> Self {
        Self([[v.x, 0.0, 0.0], [0.0, v.y, 0.0], [0.0, 0.0, v.z]])
    }
}

impl Mat4 {
    pub const ZERO: Mat4 = Mat4([[0.0; 4]; 4]);
    pub const IDENTITY: Mat4 = Mat4([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);
    pub const fn new(m: [[f64; 4]; 4]) -> Self {
        Self(m)
    }
    pub fn from_cols(c0: Vec4, c1: Vec4, c2: Vec4, c3: Vec4) -> Self {
        Self([
            [c0.x, c1.x, c2.x, c3.x],
            [c0.y, c1.y, c2.y, c3.y],
            [c0.z, c1.z, c2.z, c3.z],
            [c0.w, c1.w, c2.w, c3.w],
        ])
    }
    pub fn transpose(self) -> Self {
        let mut out = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                out[j][i] = self.0[i][j];
            }
        }
        Self(out)
    }
    pub fn mul_vec(self, v: Vec4) -> Vec4 {
        let mut out = [0.0; 4];
        for i in 0..4 {
            out[i] =
                self.0[i][0] * v.x + self.0[i][1] * v.y + self.0[i][2] * v.z + self.0[i][3] * v.w;
        }
        Vec4::new(out[0], out[1], out[2], out[3])
    }
    pub fn mul_point(self, p: Vec3) -> Vec3 {
        let r = self.mul_vec(Vec4::new(p.x, p.y, p.z, 1.0));
        let w = if r.w.abs() > 1e-15 { r.w } else { 1.0 };
        Vec3::new(r.x / w, r.y / w, r.z / w)
    }
    pub fn mul_direction(self, d: Vec3) -> Vec3 {
        self.mul_vec(Vec4::new(d.x, d.y, d.z, 0.0)).xyz()
    }
    pub fn mul_mat(self, o: Self) -> Self {
        let mut out = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                out[i][j] = (0..4).map(|k| self.0[i][k] * o.0[k][j]).sum();
            }
        }
        Self(out)
    }
    pub fn translation(t: Vec3) -> Self {
        let mut m = Self::IDENTITY;
        m.0[0][3] = t.x;
        m.0[1][3] = t.y;
        m.0[2][3] = t.z;
        m
    }
    pub fn scaling(s: Vec3) -> Self {
        let mut m = Self::ZERO;
        m.0[0][0] = s.x;
        m.0[1][1] = s.y;
        m.0[2][2] = s.z;
        m.0[3][3] = 1.0;
        m
    }
    pub fn rotation_x(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[1][1] = c;
        m.0[1][2] = -s;
        m.0[2][1] = s;
        m.0[2][2] = c;
        m
    }
    pub fn rotation_y(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[0][0] = c;
        m.0[0][2] = s;
        m.0[2][0] = -s;
        m.0[2][2] = c;
        m
    }
    pub fn rotation_z(angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        m.0[0][0] = c;
        m.0[0][1] = -s;
        m.0[1][0] = s;
        m.0[1][1] = c;
        m
    }
    /// Right-handed perspective projection mapping depth into `[-1, 1]`.
    pub fn perspective(fov_y_rad: f64, aspect: f64, near: f64, far: f64) -> Self {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let mut m = Self::ZERO;
        m.0[0][0] = f / aspect.max(1e-9);
        m.0[1][1] = f;
        m.0[2][2] = (far + near) / (near - far);
        m.0[2][3] = (2.0 * far * near) / (near - far);
        m.0[3][2] = -1.0;
        m
    }
    pub fn orthographic(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> Self {
        let rl = (right - left).max(1e-12);
        let tb = (top - bottom).max(1e-12);
        let fnear = (far - near).max(1e-12);
        let mut m = Self::IDENTITY;
        m.0[0][0] = 2.0 / rl;
        m.0[1][1] = 2.0 / tb;
        m.0[2][2] = -2.0 / fnear;
        m.0[0][3] = -(right + left) / rl;
        m.0[1][3] = -(top + bottom) / tb;
        m.0[2][3] = -(far + near) / fnear;
        m
    }
    /// View matrix looking from `eye` towards `target` with `up` as the roll hint.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = (target - eye).normalized();
        let s = f.cross(up).normalized();
        let u = s.cross(f);
        let mut m = Self::IDENTITY;
        m.0[0][0] = s.x;
        m.0[0][1] = s.y;
        m.0[0][2] = s.z;
        m.0[1][0] = u.x;
        m.0[1][1] = u.y;
        m.0[1][2] = u.z;
        m.0[2][0] = -f.x;
        m.0[2][1] = -f.y;
        m.0[2][2] = -f.z;
        m.0[0][3] = -s.dot(eye);
        m.0[1][3] = -u.dot(eye);
        m.0[2][3] = f.dot(eye);
        m
    }
}

impl Mul<Vec2> for Mat2 {
    type Output = Vec2;
    fn mul(self, v: Vec2) -> Vec2 {
        self.mul_vec(v)
    }
}
impl Mul<Mat2> for Mat2 {
    type Output = Mat2;
    fn mul(self, o: Mat2) -> Mat2 {
        self.mul_mat(o)
    }
}
impl Add for Mat2 {
    type Output = Mat2;
    fn add(self, o: Mat2) -> Mat2 {
        Mat2([
            [self.0[0][0] + o.0[0][0], self.0[0][1] + o.0[0][1]],
            [self.0[1][0] + o.0[1][0], self.0[1][1] + o.0[1][1]],
        ])
    }
}
impl Sub for Mat2 {
    type Output = Mat2;
    fn sub(self, o: Mat2) -> Mat2 {
        Mat2([
            [self.0[0][0] - o.0[0][0], self.0[0][1] - o.0[0][1]],
            [self.0[1][0] - o.0[1][0], self.0[1][1] - o.0[1][1]],
        ])
    }
}
impl Mul<f64> for Mat2 {
    type Output = Mat2;
    fn mul(self, s: f64) -> Mat2 {
        Mat2([
            [self.0[0][0] * s, self.0[0][1] * s],
            [self.0[1][0] * s, self.0[1][1] * s],
        ])
    }
}
impl Mul<Vec3> for Mat3 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        self.mul_vec(v)
    }
}
impl Mul<Mat3> for Mat3 {
    type Output = Mat3;
    fn mul(self, o: Mat3) -> Mat3 {
        self.mul_mat(o)
    }
}
impl Mul<Vec4> for Mat4 {
    type Output = Vec4;
    fn mul(self, v: Vec4) -> Vec4 {
        self.mul_vec(v)
    }
}
impl Mul<Mat4> for Mat4 {
    type Output = Mat4;
    fn mul(self, o: Mat4) -> Mat4 {
        self.mul_mat(o)
    }
}

// ───────────────────────── dense linear algebra ────────────────────────

/// Row-major dense `f64` matrix with small-system solvers.
#[derive(Clone, Debug, PartialEq)]
pub struct Dense {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}

impl Dense {
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }
    pub fn from_rows(rows: &[&[f64]]) -> Self {
        let r = rows.len();
        let c = rows.first().map(|x| x.len()).unwrap_or(0);
        assert!(rows.iter().all(|row| row.len() == c), "ragged rows");
        let mut data = Vec::with_capacity(r * c);
        for row in rows {
            data.extend_from_slice(row);
        }
        Self {
            rows: r,
            cols: c,
            data,
        }
    }
    pub fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows * cols, data.len(), "dense shape mismatch");
        Self { rows, cols, data }
    }
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zeros(n, n);
        for i in 0..n {
            m.set(i, i, 1.0);
        }
        m
    }
    pub fn from_fn(rows: usize, cols: usize, mut f: impl FnMut(usize, usize) -> f64) -> Self {
        let mut m = Self::zeros(rows, cols);
        for i in 0..rows {
            for j in 0..cols {
                m.set(i, j, f(i, j));
            }
        }
        m
    }
    #[inline]
    pub fn idx(&self, r: usize, c: usize) -> usize {
        r * self.cols + c
    }
    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[self.idx(r, c)]
    }
    #[inline]
    pub fn set(&mut self, r: usize, c: usize, v: f64) {
        let i = self.idx(r, c);
        self.data[i] = v;
    }
    pub fn row(&self, r: usize) -> &[f64] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }
    pub fn transpose(&self) -> Self {
        let mut out = Self::zeros(self.cols, self.rows);
        for i in 0..self.rows {
            for j in 0..self.cols {
                out.set(j, i, self.get(i, j));
            }
        }
        out
    }
    pub fn mul(&self, o: &Self) -> Option<Self> {
        if self.cols != o.rows {
            return None;
        }
        let mut out = Self::zeros(self.rows, o.cols);
        for i in 0..self.rows {
            for k in 0..self.cols {
                let a = self.get(i, k);
                if a == 0.0 {
                    continue;
                }
                for j in 0..o.cols {
                    let idx = out.idx(i, j);
                    out.data[idx] += a * o.get(k, j);
                }
            }
        }
        Some(out)
    }
    pub fn mul_vec(&self, v: &[f64]) -> Option<Vec<f64>> {
        if v.len() != self.cols {
            return None;
        }
        let mut out = vec![0.0; self.rows];
        for i in 0..self.rows {
            let mut s = 0.0;
            for j in 0..self.cols {
                s += self.get(i, j) * v[j];
            }
            out[i] = s;
        }
        Some(out)
    }
    pub fn scale(&self, s: f64) -> Self {
        Self {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(|v| v * s).collect(),
        }
    }
    pub fn frobenius_norm(&self) -> f64 {
        self.data.iter().map(|v| v * v).sum::<f64>().sqrt()
    }
    pub fn max_abs(&self) -> f64 {
        self.data.iter().fold(0.0_f64, |a, v| a.max(v.abs()))
    }
    /// Convenience LU solve; returns `None` when singular or dimensions mismatch.
    pub fn solve(&self, b: &[f64]) -> Option<Vec<f64>> {
        Lu::decompose(self)?.solve(b)
    }
    /// Matrix inverse via LU decomposition.
    pub fn inverse(&self) -> Option<Self> {
        Lu::decompose(self)?.inverse()
    }
    pub fn det(&self) -> f64 {
        Lu::decompose(self).map(|lu| lu.det()).unwrap_or(0.0)
    }
    /// Symmetric eigendecomposition (Jacobi rotations).
    pub fn eigen_symmetric(&self) -> Option<Eigen> {
        eigen_symmetric(self, 100)
    }
    /// Householder QR decomposition.
    pub fn qr(&self) -> Option<Qr> {
        qr_decompose(self)
    }
    /// Cholesky factor `L` with `A = L L^T` for SPD matrices.
    pub fn cholesky(&self) -> Option<Self> {
        cholesky(self)
    }
}

/// LU decomposition with partial pivoting (`P A = L U`).
#[derive(Clone, Debug)]
pub struct Lu {
    pub n: usize,
    pub lu: Dense,
    pub perm: Vec<usize>,
    pub sign: f64,
}

impl Lu {
    pub fn decompose(a: &Dense) -> Option<Self> {
        if a.rows == 0 || a.rows != a.cols {
            return None;
        }
        let n = a.rows;
        let mut lu = a.clone();
        let mut perm: Vec<usize> = (0..n).collect();
        let mut sign = 1.0;
        let scale = a.max_abs().max(1.0);
        let tol = 1e-13 * scale;
        for k in 0..n {
            let mut piv = k;
            let mut best = lu.get(k, k).abs();
            for i in (k + 1)..n {
                let v = lu.get(i, k).abs();
                if v > best {
                    best = v;
                    piv = i;
                }
            }
            if best <= tol {
                return None;
            }
            if piv != k {
                for j in 0..n {
                    let tmp = lu.get(k, j);
                    lu.set(k, j, lu.get(piv, j));
                    lu.set(piv, j, tmp);
                }
                perm.swap(k, piv);
                sign = -sign;
            }
            let pivot = lu.get(k, k);
            for i in (k + 1)..n {
                let factor = lu.get(i, k) / pivot;
                lu.set(i, k, factor);
                for j in (k + 1)..n {
                    let v = lu.get(i, j) - factor * lu.get(k, j);
                    lu.set(i, j, v);
                }
            }
        }
        Some(Self { n, lu, perm, sign })
    }

    pub fn det(&self) -> f64 {
        let mut d = self.sign;
        for i in 0..self.n {
            d *= self.lu.get(i, i);
        }
        d
    }

    pub fn solve(&self, b: &[f64]) -> Option<Vec<f64>> {
        if b.len() != self.n {
            return None;
        }
        let n = self.n;
        let mut x = vec![0.0; n];
        for i in 0..n {
            x[i] = b[self.perm[i]];
        }
        // Forward substitution: L y = P b (unit diagonal).
        for i in 0..n {
            let mut s = x[i];
            for j in 0..i {
                s -= self.lu.get(i, j) * x[j];
            }
            x[i] = s;
        }
        // Back substitution: U x = y.
        for i in (0..n).rev() {
            let mut s = x[i];
            for j in (i + 1)..n {
                s -= self.lu.get(i, j) * x[j];
            }
            let d = self.lu.get(i, i);
            if d.abs() < 1e-15 {
                return None;
            }
            x[i] = s / d;
        }
        Some(x)
    }

    pub fn inverse(&self) -> Option<Dense> {
        let n = self.n;
        let mut inv = Dense::zeros(n, n);
        for j in 0..n {
            let mut e = vec![0.0; n];
            e[j] = 1.0;
            let col = self.solve(&e)?;
            for i in 0..n {
                inv.set(i, j, col[i]);
            }
        }
        Some(inv)
    }
}

/// Householder QR decomposition `A = Q R`.
#[derive(Clone, Debug)]
pub struct Qr {
    pub q: Dense,
    pub r: Dense,
}

pub fn qr_decompose(a: &Dense) -> Option<Qr> {
    if a.rows == 0 || a.cols == 0 {
        return None;
    }
    let m = a.rows;
    let n = a.cols;
    let mut r = a.clone();
    let mut q = Dense::identity(m);
    let k_max = m.min(n);
    for k in 0..k_max {
        let mut norm_sq = 0.0;
        for i in k..m {
            norm_sq += r.get(i, k) * r.get(i, k);
        }
        let norm = norm_sq.sqrt();
        if norm < 1e-14 {
            continue;
        }
        let x0 = r.get(k, k);
        let alpha = if x0 >= 0.0 { -norm } else { norm };
        let mut v = vec![0.0; m - k];
        v[0] = x0 - alpha;
        for i in (k + 1)..m {
            v[i - k] = r.get(i, k);
        }
        let vnorm_sq: f64 = v.iter().map(|x| x * x).sum();
        if vnorm_sq < 1e-28 {
            continue;
        }
        let beta = 2.0 / vnorm_sq;
        // R <- (I - beta v v^T) R
        for j in k..n {
            let mut dot = 0.0;
            for i in k..m {
                dot += v[i - k] * r.get(i, j);
            }
            let coef = beta * dot;
            for i in k..m {
                let val = r.get(i, j) - coef * v[i - k];
                r.set(i, j, val);
            }
        }
        // Q <- Q (I - beta v v^T)
        for i in 0..m {
            let mut dot = 0.0;
            for j in k..m {
                dot += q.get(i, j) * v[j - k];
            }
            let coef = beta * dot;
            for j in k..m {
                let val = q.get(i, j) - coef * v[j - k];
                q.set(i, j, val);
            }
        }
        r.set(k, k, alpha);
        for i in (k + 1)..m {
            r.set(i, k, 0.0);
        }
    }
    Some(Qr { q, r })
}

impl Qr {
    /// Minimum-norm least-squares solution of `A x ≈ b`.
    pub fn solve(&self, b: &[f64]) -> Option<Vec<f64>> {
        if b.len() != self.q.rows {
            return None;
        }
        let m = self.q.rows;
        let n = self.r.cols;
        let k = m.min(n);
        let mut qtb = vec![0.0; m];
        for i in 0..m {
            let mut s = 0.0;
            for j in 0..n.min(m) {
                s += self.q.get(j, i) * b[j];
            }
            qtb[i] = s;
        }
        // If m > n, the remaining rows of Q contribute only to residual; use full Q.
        if m > n {
            for i in 0..m {
                let mut s = 0.0;
                for j in 0..m {
                    s += self.q.get(j, i) * b[j];
                }
                qtb[i] = s;
            }
        }
        let mut x = vec![0.0; n];
        for i in (0..k).rev() {
            let mut s = qtb[i];
            for j in (i + 1)..n {
                s -= self.r.get(i, j) * x[j];
            }
            let d = self.r.get(i, i);
            if d.abs() < 1e-13 {
                return None;
            }
            x[i] = s / d;
        }
        Some(x)
    }
}

/// Cholesky factorisation of a symmetric positive-definite matrix.
pub fn cholesky(a: &Dense) -> Option<Dense> {
    if a.rows == 0 || a.rows != a.cols {
        return None;
    }
    let n = a.rows;
    let mut l = Dense::zeros(n, n);
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a.get(i, j);
            for k in 0..j {
                sum -= l.get(i, k) * l.get(j, k);
            }
            if i == j {
                if sum <= 1e-15 {
                    return None;
                }
                l.set(i, j, sum.sqrt());
            } else {
                l.set(i, j, sum / l.get(j, j));
            }
        }
    }
    Some(l)
}

/// Solve `L L^T x = b` given Cholesky factor `L`.
pub fn cholesky_solve(l: &Dense, b: &[f64]) -> Option<Vec<f64>> {
    let n = l.rows;
    if b.len() != n || l.cols != n {
        return None;
    }
    let mut y = vec![0.0; n];
    for i in 0..n {
        let mut s = b[i];
        for j in 0..i {
            s -= l.get(i, j) * y[j];
        }
        let d = l.get(i, i);
        if d.abs() < 1e-15 {
            return None;
        }
        y[i] = s / d;
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut s = y[i];
        for j in (i + 1)..n {
            s -= l.get(j, i) * x[j];
        }
        let d = l.get(i, i);
        if d.abs() < 1e-15 {
            return None;
        }
        x[i] = s / d;
    }
    Some(x)
}

/// Symmetric eigendecomposition result, sorted by descending eigenvalue.
#[derive(Clone, Debug, PartialEq)]
pub struct Eigen {
    pub values: Vec<f64>,
    /// `vectors[i]` is the unit eigenvector for `values[i]`.
    pub vectors: Vec<Vec<f64>>,
}

/// Jacobi eigendecomposition for a small symmetric dense matrix.
pub fn eigen_symmetric(a: &Dense, max_sweeps: usize) -> Option<Eigen> {
    if a.rows == 0 || a.rows != a.cols {
        return None;
    }
    let n = a.rows;
    let scale = a.max_abs().max(1.0);
    // Validate symmetry to a tolerance proportional to matrix scale.
    for i in 0..n {
        for j in 0..i {
            if (a.get(i, j) - a.get(j, i)).abs() > 1e-8 * scale {
                return None;
            }
        }
    }
    let mut m = vec![vec![0.0; n]; n];
    let mut v = vec![vec![0.0; n]; n];
    for i in 0..n {
        v[i][i] = 1.0;
        for j in 0..n {
            m[i][j] = 0.5 * (a.get(i, j) + a.get(j, i));
        }
    }
    let tol = 1e-13 * scale;
    for _ in 0..max_sweeps.max(1) {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                let val = m[i][j].abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off <= tol {
            break;
        }
        let app = m[p][p];
        let aqq = m[q][q];
        let apq = m[p][q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        for k in 0..n {
            let akp = m[k][p];
            let akq = m[k][q];
            m[k][p] = c * akp - s * akq;
            m[k][q] = s * akp + c * akq;
        }
        for k in 0..n {
            let apk = m[p][k];
            let aqk = m[q][k];
            m[p][k] = c * apk - s * aqk;
            m[q][k] = s * apk + c * aqk;
        }
        m[p][q] = 0.0;
        m[q][p] = 0.0;
        for row in &mut v {
            let vip = row[p];
            let viq = row[q];
            row[p] = c * vip - s * viq;
            row[q] = s * vip + c * viq;
        }
    }
    let mut pairs: Vec<(f64, Vec<f64>)> = (0..n)
        .map(|i| {
            let mut vec = (0..n).map(|r| v[r][i]).collect::<Vec<_>>();
            // Deterministic sign: largest-magnitude component positive.
            let (idx, max) = vec
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    a.abs()
                        .partial_cmp(&b.abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or((0, &0.0));
            if *max < 0.0 || (*max == 0.0 && idx == 0 && vec[idx] < 0.0) {
                for x in &mut vec {
                    *x = -*x;
                }
            }
            (m[i][i], vec)
        })
        .collect();
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Some(Eigen {
        values: pairs.iter().map(|(l, _)| *l).collect(),
        vectors: pairs.into_iter().map(|(_, v)| v).collect(),
    })
}

/// Analytic eigenvalues/eigenvectors for a symmetric 2x2 matrix.
pub fn eigen_2x2(m: [[f64; 2]; 2]) -> Eigen {
    let a = m[0][0];
    let b = 0.5 * (m[0][1] + m[1][0]);
    let d = m[1][1];
    let half = 0.5 * (a + d);
    let diff = 0.5 * (a - d);
    let disc = (diff * diff + b * b).sqrt();
    let l1 = half + disc;
    let l2 = half - disc;
    let v_for = |lambda: f64| -> Vec<f64> {
        if b.abs() < 1e-15 && diff.abs() < 1e-15 {
            return vec![1.0, 0.0];
        }
        let x = lambda - d;
        let y = b;
        let n = (x * x + y * y).sqrt().max(1e-15);
        let mut v = vec![x / n, y / n];
        if v[0] < 0.0 || (v[0].abs() < 1e-15 && v[1] < 0.0) {
            v[0] = -v[0];
            v[1] = -v[1];
        }
        v
    };
    let mut values = vec![l1, l2];
    let mut vectors = vec![v_for(l1), v_for(l2)];
    if l2 > l1 {
        values.swap(0, 1);
        vectors.swap(0, 1);
    }
    Eigen { values, vectors }
}

// ─────────────────────────── GF(2) helpers ─────────────────────────────

/// Row-reduced echelon form of a GF(2) matrix encoded as bitsets (`cols <= 64`).
/// Returns `(rref_rows, pivot_columns)`.
pub fn gf2_rref(rows: &[u64], cols: usize) -> (Vec<u64>, Vec<usize>) {
    let cols = cols.min(64);
    let mask = if cols == 64 {
        u64::MAX
    } else if cols == 0 {
        0
    } else {
        (1u64 << cols) - 1
    };
    let mut a: Vec<u64> = rows.iter().map(|r| r & mask).collect();
    let mut pivots = Vec::new();
    let mut pivot_row = 0usize;
    for col in 0..cols {
        let bit = 1u64 << col;
        let Some(found) = (pivot_row..a.len()).find(|&r| a[r] & bit != 0) else {
            continue;
        };
        a.swap(pivot_row, found);
        let pivot = a[pivot_row];
        for r in 0..a.len() {
            if r != pivot_row && (a[r] & bit) != 0 {
                a[r] ^= pivot;
            }
        }
        pivots.push(col);
        pivot_row += 1;
        if pivot_row == a.len() {
            break;
        }
    }
    (a, pivots)
}

/// Rank of a GF(2) matrix encoded as bitset rows.
pub fn gf2_rank(rows: &[u64], cols: usize) -> usize {
    gf2_rref(rows, cols).1.len()
}

/// Solve a GF(2) linear system. Each bit of `rhs` is the right-hand side for the
/// corresponding row; the solution is returned as a bitmask over `cols` columns.
pub fn gf2_solve(rows: &[u64], rhs: u64, cols: usize) -> Option<u64> {
    if cols > 64 {
        return None;
    }
    let n = rows.len();
    let mut aug: Vec<u64> = Vec::with_capacity(n);
    for (i, row) in rows.iter().enumerate() {
        let mut v = if cols == 64 {
            *row
        } else {
            *row & ((1u64 << cols) - 1)
        };
        if (rhs >> i) & 1 != 0 {
            v |= 1u64 << cols;
        }
        aug.push(v);
    }
    let total_cols = cols + 1;
    let mut pivot_row = 0usize;
    let mut pivot_cols = Vec::new();
    for col in 0..cols {
        let bit = 1u64 << col;
        let Some(found) = (pivot_row..aug.len()).find(|&r| aug[r] & bit != 0) else {
            continue;
        };
        aug.swap(pivot_row, found);
        let piv = aug[pivot_row];
        for r in 0..aug.len() {
            if r != pivot_row && (aug[r] & bit) != 0 {
                aug[r] ^= piv;
            }
        }
        pivot_cols.push(col);
        pivot_row += 1;
        if pivot_row == aug.len() {
            break;
        }
    }
    let rhs_bit = 1u64 << cols;
    for row in &aug {
        if *row & (rhs_bit - 1) == 0 && (*row & rhs_bit) != 0 {
            return None;
        }
    }
    let _ = total_cols;
    let mut x = 0u64;
    for (r, &col) in pivot_cols.iter().enumerate() {
        if aug[r] & rhs_bit != 0 {
            x |= 1u64 << col;
        }
    }
    Some(x)
}

/// Basis (bitmasks) of the null space of a GF(2) matrix.
pub fn gf2_nullspace(rows: &[u64], cols: usize) -> Vec<u64> {
    let cols = cols.min(64);
    let (rref, pivots) = gf2_rref(rows, cols);
    let mut is_pivot = vec![false; cols];
    for &p in &pivots {
        is_pivot[p] = true;
    }
    let mut basis = Vec::new();
    for free in 0..cols {
        if is_pivot[free] {
            continue;
        }
        let mut v = 1u64 << free;
        for (r, &p) in pivots.iter().enumerate() {
            if (rref[r] >> free) & 1 != 0 {
                v |= 1u64 << p;
            }
        }
        basis.push(v);
    }
    basis
}

/// Invert an `n x n` GF(2) matrix represented by rows (`n <= 32`).
pub fn gf2_inverse(rows: &[u64], n: usize) -> Option<Vec<u64>> {
    if n > 32 || rows.len() != n {
        return None;
    }
    let mut aug: Vec<u64> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| (r & ((1u64 << n) - 1)) | (1u64 << (n + i)))
        .collect();
    for col in 0..n {
        let bit = 1u64 << col;
        let found = (col..n).find(|&r| aug[r] & bit != 0)?;
        aug.swap(col, found);
        let piv = aug[col];
        for r in 0..n {
            if r != col && aug[r] & bit != 0 {
                aug[r] ^= piv;
            }
        }
    }
    let mask = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
    Some(aug.into_iter().map(|r| (r >> n) & mask).collect::<Vec<_>>())
}

/// Multiply two GF(2) matrices represented by bitset rows (`inner <= 64`).
pub fn gf2_mul(a: &[u64], b: &[u64], inner: usize, b_cols: usize) -> Vec<u64> {
    let mut out = vec![0u64; a.len()];
    for (i, row) in a.iter().enumerate() {
        let mut acc = 0u64;
        for k in 0..inner {
            if (row >> k) & 1 != 0 {
                if let Some(brow) = b.get(k) {
                    acc ^= *brow;
                }
            }
        }
        out[i] = if b_cols >= 64 {
            acc
        } else {
            acc & ((1u64 << b_cols) - 1)
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn vector_operations() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert!(close(a.dot(b), 32.0));
        assert_eq!(a.cross(b), Vec3::new(-3.0, 6.0, -3.0));
        assert!(close(Vec2::new(3.0, 4.0).length(), 5.0));
        assert!(close((-b).x, -4.0));
        assert!((Vec4::new(1.0, 2.0, 2.0, 0.0).length() - 3.0).abs() < 1e-12);
    }

    #[test]
    fn matrices_invert_and_transform() {
        let m = Mat2::new([[4.0, 7.0], [2.0, 6.0]]);
        let inv = m.inverse().unwrap();
        let prod = m * inv;
        assert!(close(prod.0[0][0], 1.0) && close(prod.0[1][1], 1.0));
        let m3 = Mat3::rotation_z(std::f64::consts::FRAC_PI_2);
        let v = m3 * Vec3::new(1.0, 0.0, 0.0);
        assert!(close(v.x, 0.0) && close(v.y, 1.0));
        let m4 =
            Mat4::translation(Vec3::new(1.0, 2.0, 3.0)) * Mat4::scaling(Vec3::new(2.0, 2.0, 2.0));
        let p = m4 * Vec4::new(1.0, 0.0, 0.0, 1.0);
        assert!(close(p.x, 3.0) && close(p.w, 1.0));
    }

    #[test]
    fn dense_lu_qr_cholesky() {
        let a = Dense::from_rows(&[&[4.0, 1.0, 1.0], &[1.0, 3.0, 0.5], &[1.0, 0.5, 2.0]]);
        let b = [6.0, 4.5, 3.5];
        let x = a.solve(&b).unwrap();
        let r = a.mul_vec(&x).unwrap();
        for (ri, bi) in r.iter().zip(b.iter()) {
            assert!(close(*ri, *bi));
        }
        let inv = a.inverse().unwrap();
        let id = a.mul(&inv).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(id.get(i, j), if i == j { 1.0 } else { 0.0 }));
            }
        }
        let l = a.cholesky().unwrap();
        let lt = l.transpose();
        let rec = l.mul(&lt).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                assert!(close(rec.get(i, j), a.get(i, j)));
            }
        }
        let xc = cholesky_solve(&l, &b).unwrap();
        for i in 0..3 {
            assert!(close(xc[i], x[i]));
        }
    }

    #[test]
    fn qr_least_squares_fits_line() {
        // Overdetermined y = 2x + 1 at x = 0,1,2,3.
        let a = Dense::from_rows(&[&[0.0, 1.0], &[1.0, 1.0], &[2.0, 1.0], &[3.0, 1.0]]);
        let y = [1.0, 3.0, 5.0, 7.0];
        let sol = a.qr().unwrap().solve(&y).unwrap();
        assert!(close(sol[0], 2.0) && close(sol[1], 1.0));
        let q = a.qr().unwrap();
        let qtq = q.q.transpose().mul(&q.q).unwrap();
        for i in 0..q.q.rows {
            for j in 0..q.q.rows {
                assert!(close(qtq.get(i, j), if i == j { 1.0 } else { 0.0 }));
            }
        }
    }

    #[test]
    fn symmetric_eigen_decomposition() {
        let a = Dense::from_rows(&[&[2.0, 1.0], &[1.0, 2.0]]);
        let e = eigen_symmetric(&a, 50).unwrap();
        assert!(close(e.values[0], 3.0) && close(e.values[1], 1.0));
        let v = &e.vectors[0];
        let av = a.mul_vec(v).unwrap();
        assert!(close(av[0], 3.0 * v[0]) && close(av[1], 3.0 * v[1]));
        let e2 = eigen_2x2([[2.0, 1.0], [1.0, 2.0]]);
        assert!(close(e2.values[0], 3.0));
        let b = Dense::from_rows(&[&[4.0, 1.0, 2.0], &[1.0, 3.0, 0.0], &[2.0, 0.0, 5.0]]);
        let eb = eigen_symmetric(&b, 100).unwrap();
        for (k, val) in eb.values.iter().enumerate() {
            let vi = &eb.vectors[k];
            let avi = b.mul_vec(vi).unwrap();
            for i in 0..3 {
                assert!(close(avi[i], val * vi[i]));
            }
        }
    }

    #[test]
    fn gf2_rank_solve_and_inverse() {
        // x0 + x1 = 1, x1 + x2 = 0, x0 + x2 = 1  (rank 2, consistent)
        let rows = [0b011u64, 0b110, 0b101];
        assert_eq!(gf2_rank(&rows, 3), 2);
        let rhs = 0b001u64; // row0 = 1, row1 = 0, row2 = 0? actually bit0=1 -> row0=1
        let sol = gf2_solve(&[0b011, 0b110], 0b01, 3).unwrap();
        assert_eq!((sol & 1) + ((sol >> 1) & 1) & 1, 1);
        let inv = gf2_inverse(&[0b10, 0b11], 2).unwrap();
        let prod = gf2_mul(&[0b10, 0b11], &inv, 2, 2);
        assert_eq!(prod, vec![0b01, 0b10]);
        let ns = gf2_nullspace(&[0b11], 2);
        assert_eq!(ns, vec![0b11]);
        let _ = rhs;
    }
}
