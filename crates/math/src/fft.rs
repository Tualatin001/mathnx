//! 2D discrete Fourier transform, masking and basis-function previews.
//!
//! The original WebGL demo applied a decimation-in-frequency FFT in fragment shaders.
//! Here the same mathematics runs on the CPU using `rustfft` FFT plans: an unnormalised
//! forward transform and a normalised inverse transform. All planes are row-major with
//! row 0 at the top of the canvas. The mask is defined in `fftshift`ed spectrum
//! coordinates, exactly like the "Mask" canvas in the original.

use crate::Complex32;
use rustfft::{Fft, FftPlanner};
use std::sync::Arc;

pub struct Fft2d {
    pub n: usize,
    forward: Arc<dyn Fft<f32>>,
    inverse: Arc<dyn Fft<f32>>,
}

impl Fft2d {
    pub fn new(n: usize) -> Self {
        assert!(n.is_power_of_two(), "FFT size must be a power of two");
        let mut planner = FftPlanner::<f32>::new();
        let forward = planner.plan_fft_forward(n);
        let inverse = planner.plan_fft_inverse(n);
        Self {
            n,
            forward,
            inverse,
        }
    }

    /// Unnormalised 2D forward DFT. Row-major layout `[y * n + x]`.
    pub fn forward(&self, data: &mut [Complex32]) {
        let n = self.n;
        debug_assert_eq!(data.len(), n * n);

        let mut scratch = vec![Complex32::new(0.0, 0.0); self.forward.get_inplace_scratch_len()];
        let mut line = vec![Complex32::new(0.0, 0.0); n];

        for y in 0..n {
            let row = &mut data[y * n..(y + 1) * n];
            self.forward.process_with_scratch(row, &mut scratch);
        }
        for x in 0..n {
            for y in 0..n {
                line[y] = data[y * n + x];
            }
            self.forward.process_with_scratch(&mut line, &mut scratch);
            for y in 0..n {
                data[y * n + x] = line[y];
            }
        }
    }

    /// Normalised 2D inverse DFT (`1 / n²` factor). Row-major layout `[y * n + x]`.
    pub fn inverse(&self, data: &mut [Complex32]) {
        let n = self.n;
        debug_assert_eq!(data.len(), n * n);

        let mut scratch = vec![Complex32::new(0.0, 0.0); self.inverse.get_inplace_scratch_len()];
        let mut line = vec![Complex32::new(0.0, 0.0); n];

        for y in 0..n {
            let row = &mut data[y * n..(y + 1) * n];
            self.inverse.process_with_scratch(row, &mut scratch);
        }
        for x in 0..n {
            for y in 0..n {
                line[y] = data[y * n + x];
            }
            self.inverse.process_with_scratch(&mut line, &mut scratch);
            for y in 0..n {
                data[y * n + x] = line[y];
            }
        }
        let scale = 1.0 / ((n * n) as f32);
        for v in data.iter_mut() {
            *v *= scale;
        }
    }
}

/// Convert RGBA pixels (row-major, top-down) into a normalised grayscale plane.
pub fn rgba_to_gray(rgba: &[u8], n: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(n * n);
    for px in rgba.chunks_exact(4).take(n * n) {
        out.push((px[0] as f32 + px[1] as f32 + px[2] as f32) / (3.0 * 255.0));
    }
    out
}

/// Convert an RGBA image into a mask plane using its red channel. Values are 0..=1.
pub fn rgba_to_mask(rgba: &[u8], n: usize) -> Vec<f32> {
    rgba.chunks_exact(4)
        .take(n * n)
        .map(|px| px[0] as f32 / 255.0)
        .collect()
}

/// Convert a normalised grayscale plane into a complex plane.
pub fn gray_to_complex(gray: &[f32]) -> Vec<Complex32> {
    gray.iter().map(|&g| Complex32::new(g, 0.0)).collect()
}

/// Min-max normalise values into `0..=1`. Constant planes become 0.5.
pub fn minmax_normalize(values: &[f32]) -> Vec<f32> {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for &v in values {
        if v.is_finite() {
            min = min.min(v);
            max = max.max(v);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        return vec![0.5; values.len()];
    }
    if (max - min).abs() < 1e-12 {
        return vec![0.5; values.len()];
    }
    let inv = 1.0 / (max - min);
    values
        .iter()
        .map(|&v| ((v - min) * inv).clamp(0.0, 1.0))
        .collect()
}

/// Plane to RGBA bytes (opaque grayscale).
pub fn plane_to_rgba(values: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len() * 4);
    for &v in values {
        let g = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        out.extend_from_slice(&[g, g, g, 255]);
    }
    out
}

/// Build the shifted spectrum magnitude display:
/// `log(|F[ky, kx]| * N) / 8`, optionally multiplied by a mask.
/// Pixel `(y, x)` shows frequency bin `ky = (y + N/2) mod N`, `kx = (x + N/2) mod N`.
pub fn spectrum_display(spectrum: &[Complex32], n: usize, mask: Option<&[f32]>) -> Vec<f32> {
    let half = n / 2;
    let mut out = vec![0.0f32; n * n];
    for y in 0..n {
        let sy = (y + half) % n;
        for x in 0..n {
            let sx = (x + half) % n;
            let v = spectrum[sy * n + sx];
            // The original shader normalised the input by N and then multiplied by N
            // again in the display: effectively log(|F|) / 8 with our unnormalised FFT.
            let mag = v.norm();
            let mut f = (mag.max(1e-20).ln() / 8.0).clamp(0.0, 1.0);
            if let Some(m) = mask {
                f *= m[y * n + x];
            }
            out[y * n + x] = f;
        }
    }
    out
}

/// Apply a mask (given in shifted/display coordinates) to the unshifted spectrum
/// and return the masked spectrum in unshifted coordinates.
pub fn apply_mask(spectrum: &[Complex32], mask: &[f32], n: usize) -> Vec<Complex32> {
    let half = n / 2;
    let mut out = vec![Complex32::new(0.0, 0.0); n * n];
    for ky in 0..n {
        let my = (ky + half) % n;
        for kx in 0..n {
            let mx = (kx + half) % n;
            out[ky * n + kx] = spectrum[ky * n + kx] * mask[my * n + mx];
        }
    }
    out
}

/// Inverse transform of the masked spectrum, returning the real part.
pub fn masked_inverse_real(
    spectrum: &[Complex32],
    mask: &[f32],
    n: usize,
    fft: &Fft2d,
) -> Vec<f32> {
    let mut masked = apply_mask(spectrum, mask, n);
    fft.inverse(&mut masked);
    masked.iter().map(|c| c.re).collect()
}

/// Paint a circular brush into the mask along the segment `from -> to`.
/// Coordinates and radius are in mask pixels (top-down). `value` is the mask value
/// written (0.0 erases, 1.0 restores).
pub fn paint_mask_segment(
    mask: &mut [f32],
    n: usize,
    from: (f32, f32),
    to: (f32, f32),
    radius: f32,
    value: f32,
) {
    let min_x = ((from.0.min(to.0) - radius).floor() as i32).max(0);
    let max_x = ((from.0.max(to.0) + radius).ceil() as i32).min(n as i32 - 1);
    let min_y = ((from.1.min(to.1) - radius).floor() as i32).max(0);
    let max_y = ((from.1.max(to.1) + radius).ceil() as i32).min(n as i32 - 1);
    if min_x > max_x || min_y > max_y {
        return;
    }
    let r2 = radius * radius;
    let sx = to.0 - from.0;
    let sy = to.1 - from.1;
    let l2 = sx * sx + sy * sy;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let d2 = if l2 <= 1e-9 {
                let dx = px - from.0;
                let dy = py - from.1;
                dx * dx + dy * dy
            } else {
                let t = (((px - from.0) * sx + (py - from.1) * sy) / l2).clamp(0.0, 1.0);
                let qx = from.0 + t * sx;
                let qy = from.1 + t * sy;
                let dx = px - qx;
                let dy = py - qy;
                dx * dx + dy * dy
            };
            if d2 <= r2 {
                mask[y as usize * n + x as usize] = value;
            }
        }
    }
}

/// The 2D sinusoidal basis wave at the cursor frequency.
///
/// The display pixel `(px, py)` underneath the cursor corresponds to frequency bin
/// `(ky, kx) = ((py + N/2) mod N, (px + N/2) mod N)`. The wave is
/// `Re(normalize(F[ky,kx]) * exp(+2πi (ky*y + kx*x) / N))`, mapped to `0..1`.
/// `mouse` is in normalised display coordinates `[0,1]` with `y` measured from the top.
/// The returned plane is indexed `[y * n + x]`, top-down.
pub fn basis_wave(spectrum: &[Complex32], n: usize, mouse_x: f64, mouse_y_top: f64) -> Vec<f32> {
    let half = n / 2;
    let px = (mouse_x.clamp(0.0, 0.999_999) * n as f64).floor() as usize;
    let py = (mouse_y_top.clamp(0.0, 0.999_999) * n as f64).floor() as usize;
    let kx = (px + half) % n;
    let ky = (py + half) % n;
    let f = spectrum[ky * n + kx];
    let norm = f.norm();
    let (fr, fi) = if norm > 1e-12 {
        (f.re / norm, f.im / norm)
    } else {
        (0.0, 0.0)
    };
    let mut out = vec![0.5f32; n * n];
    if fr == 0.0 && fi == 0.0 {
        return out;
    }
    let two_pi_over_n = 2.0 * std::f64::consts::PI / (n as f64);
    for y in 0..n {
        for x in 0..n {
            let angle = two_pi_over_n * ((ky * y + kx * x) as f64);
            let c = angle.cos() as f32;
            let s = angle.sin() as f32;
            let re = fr * c - fi * s;
            out[y * n + x] = (re * 0.5 + 0.5).clamp(0.0, 1.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_roundtrips() {
        let n = 32;
        let fft = Fft2d::new(n);
        let mut data: Vec<Complex32> = (0..n * n)
            .map(|i| Complex32::new(((i * 7) % 13) as f32 / 13.0, 0.0))
            .collect();
        let original = data.clone();
        fft.forward(&mut data);
        fft.inverse(&mut data);
        let err = original
            .iter()
            .zip(data.iter())
            .map(|(a, b)| (*a - *b).norm())
            .fold(0.0f32, f32::max);
        assert!(err < 1e-4, "roundtrip error {err}");
    }

    #[test]
    fn identity_mask_roundtrips() {
        let n = 32;
        let fft = Fft2d::new(n);
        let gray: Vec<f32> = (0..n * n).map(|i| ((i * 3) % 17) as f32 / 17.0).collect();
        let mut spectrum = gray_to_complex(&gray);
        fft.forward(&mut spectrum);
        let mask = vec![1.0f32; n * n];
        let result = masked_inverse_real(&spectrum, &mask, n, &fft);
        let err = gray
            .iter()
            .zip(result.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(err < 1e-4, "identity mask error {err}");
    }

    #[test]
    fn lowpass_mask_keeps_dc() {
        let n = 16;
        let fft = Fft2d::new(n);
        let mut spectrum = gray_to_complex(&vec![0.7f32; n * n]);
        fft.forward(&mut spectrum);
        let mut mask = vec![0.0f32; n * n];
        mask[(n / 2) * n + n / 2] = 1.0; // only DC in shifted coordinates
        let result = masked_inverse_real(&spectrum, &mask, n, &fft);
        for v in result {
            assert!((v - 0.7).abs() < 1e-3, "got {v}");
        }
    }

    #[test]
    fn paint_mask_writes_circle() {
        let n = 32;
        let mut mask = vec![1.0f32; n * n];
        paint_mask_segment(&mut mask, n, (16.0, 16.0), (16.0, 16.0), 3.0, 0.0);
        assert_eq!(mask[16 * n + 16], 0.0);
        assert_eq!(mask[0], 1.0);
        assert_eq!(mask[16 * n + 24], 1.0);
    }

    #[test]
    fn basis_wave_matches_frequency() {
        let n = 16;
        let mut spectrum = vec![Complex32::new(0.0, 0.0); n * n];
        // Put a coefficient at frequency (1, 0)
        spectrum[n] = Complex32::new(1.0, 0.0);
        // Cursor over displayed bin (ky=1, kx=0): x = (0 - 8) mod 16 = 8, y = (1 - 8) mod 16 = 9
        let wave = basis_wave(&spectrum, n, 8.5 / 16.0, 9.5 / 16.0);
        // At x=0,y=0 should be 0.5 + 0.5*cos(0) = 1.0
        assert!((wave[0] - 1.0).abs() < 1e-3, "wave[0]={}", wave[0]);
        // At y=1, x=0: cos(2π/16) -> ~0.98
        let expected = 0.5 + 0.5 * (2.0 * std::f64::consts::PI / 16.0).cos() as f32;
        assert!((wave[n] - expected).abs() < 1e-3, "wave[n]={}", wave[n]);
        // Varying x at fixed y does not change this mode.
        assert!((wave[8] - 1.0).abs() < 1e-3, "wave[8]={}", wave[8]);
        // At y=8 (half period along y): cos(π) = -1 -> 0.
        let v = wave[8 * n];
        assert!(v.abs() < 1e-3, "wave[8*n]={v}");
    }
}
