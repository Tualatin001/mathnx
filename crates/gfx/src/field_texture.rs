//! Host-side simulation field textures (R8 or RGBA8) with bilinear sampling.
//!
//! The same data layout is consumed by the paint-list `FIELD` command and by
//! heatmap views; sampling is allocation free so it can run in tight loops.
//!
//! # Example
//! ```
//! use mathnx_gfx::field_texture::{FieldFormat, FieldTexture};
//!
//! let tex = FieldTexture::new_r8(2, 2, &[0, 255, 255, 0]).unwrap();
//! assert!((tex.sample_r8(0.5, 0.5) - 0.5).abs() < 1e-6);
//! assert_eq!(tex.format, FieldFormat::R8);
//! ```

/// Channel layout for a [`FieldTexture`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldFormat {
    R8,
    Rgba8,
}

impl FieldFormat {
    pub fn channels(self) -> usize {
        match self {
            FieldFormat::R8 => 1,
            FieldFormat::Rgba8 => 4,
        }
    }
}

/// Owned CPU-side field texture.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldTexture {
    pub width: usize,
    pub height: usize,
    pub format: FieldFormat,
    pub data: Vec<u8>,
}

impl FieldTexture {
    pub fn new(width: usize, height: usize, format: FieldFormat, data: &[u8]) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let expected = width.checked_mul(height)?.checked_mul(format.channels())?;
        if data.len() != expected {
            return None;
        }
        Some(Self {
            width,
            height,
            format,
            data: data.to_vec(),
        })
    }

    pub fn new_r8(width: usize, height: usize, data: &[u8]) -> Option<Self> {
        Self::new(width, height, FieldFormat::R8, data)
    }

    pub fn new_rgba(width: usize, height: usize, data: &[u8]) -> Option<Self> {
        Self::new(width, height, FieldFormat::Rgba8, data)
    }

    pub fn from_fn(
        width: usize,
        height: usize,
        format: FieldFormat,
        mut f: impl FnMut(usize, usize) -> [u8; 4],
    ) -> Self {
        let ch = format.channels();
        let mut data = vec![0u8; width * height * ch];
        for y in 0..height {
            for x in 0..width {
                let px = f(x, y);
                let base = (y * width + x) * ch;
                if ch == 1 {
                    data[base] = px[0];
                } else {
                    data[base..base + 4].copy_from_slice(&px);
                }
            }
        }
        Self {
            width,
            height,
            format,
            data,
        }
    }

    #[inline]
    pub fn channels(&self) -> usize {
        self.format.channels()
    }

    #[inline]
    pub fn texel_count(&self) -> usize {
        self.width * self.height
    }

    #[inline]
    pub fn byte_len(&self) -> usize {
        self.data.len()
    }

    fn bilinear_bytes(&self, x: f64, y: f64, out: &mut [f64; 4]) {
        let ch = self.channels();
        if self.width == 0 || self.height == 0 {
            *out = [0.0; 4];
            return;
        }
        let x = x.clamp(0.0, (self.width - 1) as f64);
        let y = y.clamp(0.0, (self.height - 1) as f64);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let fx = x - x0 as f64;
        let fy = y - y0 as f64;
        let p = |xx: usize, yy: usize| -> usize { (yy * self.width + xx) * ch };
        let i00 = p(x0, y0);
        let i10 = p(x1, y0);
        let i01 = p(x0, y1);
        let i11 = p(x1, y1);
        for k in 0..4 {
            let a = if k < ch {
                self.data[i00 + k] as f64
            } else {
                0.0
            };
            let b = if k < ch {
                self.data[i10 + k] as f64
            } else {
                0.0
            };
            let c = if k < ch {
                self.data[i01 + k] as f64
            } else {
                0.0
            };
            let d = if k < ch {
                self.data[i11 + k] as f64
            } else {
                0.0
            };
            let top = a + (b - a) * fx;
            let bot = c + (d - c) * fx;
            out[k] = top + (bot - top) * fy;
        }
    }

    /// Bilinear sample of the red channel in normalized `[0, 1]`.
    pub fn sample_r8(&self, u: f64, v: f64) -> f64 {
        let x = u * (self.width.saturating_sub(1)) as f64;
        let y = v * (self.height.saturating_sub(1)) as f64;
        let mut out = [0.0; 4];
        self.bilinear_bytes(x, y, &mut out);
        out[0] / 255.0
    }

    /// Bilinear sample in normalized texture coordinates returning RGBA/255.
    pub fn sample_rgba(&self, u: f64, v: f64) -> [f64; 4] {
        let x = u * (self.width.saturating_sub(1)) as f64;
        let y = v * (self.height.saturating_sub(1)) as f64;
        let mut out = [0.0; 4];
        self.bilinear_bytes(x, y, &mut out);
        let ch = self.channels();
        for k in 0..4 {
            if k >= ch {
                out[k] = 0.0;
            } else {
                out[k] /= 255.0;
            }
        }
        out
    }

    /// Nearest texel RGBA (alpha defaults to 255 for R8 textures).
    pub fn texel_rgba(&self, x: usize, y: usize) -> [u8; 4] {
        if x >= self.width || y >= self.height {
            return [0, 0, 0, 0];
        }
        let i = (y * self.width + x) * self.channels();
        if self.format == FieldFormat::R8 {
            [self.data[i], 0, 0, 255]
        } else {
            [
                self.data[i],
                self.data[i + 1],
                self.data[i + 2],
                self.data[i + 3],
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r8_and_rgba_sampling() {
        let r8 = FieldTexture::new_r8(2, 1, &[0, 255]).unwrap();
        assert_eq!(r8.sample_r8(0.0, 0.0), 0.0);
        assert!((r8.sample_r8(1.0, 0.0) - 1.0).abs() < 1e-12);
        assert!((r8.sample_r8(0.5, 0.0) - 0.5).abs() < 2.0 / 255.0);
        let rgba = FieldTexture::new_rgba(
            2,
            2,
            &[
                255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 255, 255, 255, 255,
            ],
        )
        .unwrap();
        assert_eq!(rgba.texel_rgba(0, 0), [255, 0, 0, 255]);
        let center = rgba.sample_rgba(0.5, 0.5);
        assert!((center[0] - 0.5).abs() < 0.05);
        assert!((center[3] - 0.625).abs() < 0.05);
        assert!(FieldTexture::new(2, 2, FieldFormat::R8, &[0, 1, 2]).is_none());
        assert!(FieldTexture::new(0, 2, FieldFormat::R8, &[]).is_none());
        let f = FieldTexture::from_fn(2, 1, FieldFormat::R8, |x, _| {
            [if x == 0 { 0 } else { 200 }, 0, 0, 255]
        });
        assert_eq!(f.data, vec![0, 200]);
    }
}
