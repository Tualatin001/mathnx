//! Signal generation and transforms for the Fractional FFT cube.
//!
//! Port of the original `svelte-rust-fft` Rust backend using `rustfft` and
//! `frfft1d`.
//!
//! General DSP entry points: [`FftPlan`] (reusable, allocation-free transforms),
//! [`fft`]/[`ifft`]/[`rfft`]/[`irfft`], [`FractionalDft`], [`window`] and
//! [`StftPlan`]/[`stft`]/[`istft`].
//!
//! ```
//! use mathnx_math::signal::{FftPlan, WindowKind, window};
//! use mathnx_math::Complex64;
//!
//! let mut plan = FftPlan::new(8);
//! let mut data = vec![Complex64::new(1.0, 0.0); 8];
//! plan.forward_in_place(&mut data);
//! plan.inverse_in_place(&mut data);
//! assert!((data[0].re - 1.0).abs() < 1e-9);
//! assert_eq!(window(WindowKind::Hann, 5).len(), 5);
//! ```

use crate::Complex32;
use frfft1d::strategy::faster::FastFrft;
use rustfft::num_complex::Complex64;
use rustfft::{Fft, FftPlanner};
use std::f32::consts::PI;
use std::sync::Arc;

/// Signal shapes available in the FFT cube, configured by `fft_cube.yaml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    Constant,
    Dirac,
    DiracPair,
    Cos,
    Rect,
    Sinc,
    Gauss,
    Sha,
    Saw,
    Tri,
    Exp,
    Couchy,
    Chirp,
    Phimod,
}

impl ShapeKind {
    pub fn from_kind(kind: &str) -> Option<Self> {
        Some(match kind {
            "constant" => Self::Constant,
            "dirac" => Self::Dirac,
            "dirac_pair" => Self::DiracPair,
            "cos" => Self::Cos,
            "rect" => Self::Rect,
            "sinc" => Self::Sinc,
            "gauss" => Self::Gauss,
            "sha" => Self::Sha,
            "saw" => Self::Saw,
            "tri" => Self::Tri,
            "exp" => Self::Exp,
            "couchy" => Self::Couchy,
            "chirp" => Self::Chirp,
            "phimod" => Self::Phimod,
            _ => return None,
        })
    }

    /// Evaluate the shape at `x`. `minx` is the sample-to-x ratio used by `dirac_pair`.
    pub fn eval(self, x: f64, minx: f64) -> f64 {
        let pi = std::f64::consts::PI;
        let finite_or_zero = |v: f64| if v.is_finite() { v } else { 0.0 };
        match self {
            Self::Constant => 1.0,
            Self::Dirac => {
                if x == 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::DiracPair => {
                if (minx < 1.0 && x == 0.0) || x.abs() == 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Cos => (pi / 2.0 * x).cos(),
            Self::Rect => {
                if x.abs() <= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Sinc => {
                if !x.is_finite() {
                    0.0
                } else if x == 0.0 {
                    1.0
                } else {
                    let y = pi / 2.0 * x;
                    y.sin() / y
                }
            }
            Self::Gauss => finite_or_zero((-0.5 * x * x * 2.0f64.sqrt()).exp()),
            Self::Sha => {
                if (1.5 * x) % 1.0 == 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Saw => {
                let v = (x / 2.0 + 0.5) % 1.0;
                ((v + 1.0) % 1.0 + 1.0) % 1.0
            }
            Self::Tri => (((x.abs() % 2.0) + 2.0) % 2.0 - 1.0).abs(),
            Self::Exp => (-x.abs() / (2.0f64.sqrt() * 0.5)).exp(),
            Self::Couchy => {
                let s = 2.0f64.sqrt() * 0.5;
                s / (x * x + s)
            }
            Self::Chirp => ((x * x / 4.0) * pi).cos(),
            Self::Phimod => {
                let v = ((x / 2.0) * 1.618033988749895) % 1.0;
                ((v + 1.0) % 1.0) - 0.5
            }
        }
    }
}

/// Generate the complex time-domain signal for a built-in shape.
///
/// Mirrors the JavaScript loop:
/// `t = i/samples - 0.5`, `mag = amplitude * shape(2^(stretch+2) * t * 16, ...)`,
/// `phi = 2π (freq * 2t + phase/360)`, sample `(i - time_shift) mod samples`.
pub fn generate_signal(
    shape: ShapeKind,
    amplitude: f64,
    time_stretch: f64,
    time_shift: i32,
    phase_deg: f64,
    freq: f64,
    samples: usize,
) -> Vec<Complex32> {
    let mut out = vec![Complex32::new(0.0, 0.0); samples];
    let stretch_exp = 2.0f64.powf(time_stretch + 2.0);
    let minx = samples as f64 / (stretch_exp * 16.0);
    let phase_rad = phase_deg / 360.0;
    for i in 0..samples {
        let t = i as f64 / samples as f64 - 0.5;
        let mag = amplitude * shape.eval(stretch_exp * t * 16.0, minx);
        let phi = 2.0 * std::f64::consts::PI * (freq * 2.0 * t + phase_rad);
        let idx = (i as i64 - time_shift as i64).rem_euclid(samples as i64) as usize;
        out[idx] = Complex32::new((mag * phi.cos()) as f32, (mag * phi.sin()) as f32);
    }
    out
}

fn do_fft(fft: &Arc<dyn Fft<f32>>, source: &[Complex32], target: &mut Vec<Complex32>) {
    let len = source.len();
    target.clear();
    target.extend_from_slice(source);
    target.rotate_right(len / 2);
    fft.process(target);
    target.rotate_right(len / 2);

    let max_norm = |data: &[Complex32]| -> f32 {
        data.iter()
            .map(|z| z.norm())
            .filter(|v| !v.is_nan())
            .fold(0.0f32, f32::max)
    };
    let scale_numerator = max_norm(source);
    let scale_denom = max_norm(target);
    let scale = if scale_denom != 0.0 {
        scale_numerator / scale_denom
    } else {
        1.0
    };
    for v in target.iter_mut() {
        *v *= scale;
    }
}

fn fftshift<T>(data: &mut [T]) {
    let n = data.len();
    data.rotate_left(n / 2);
}

fn ifftshift<T>(data: &mut [T]) {
    let n = data.len();
    data.rotate_right(n / 2);
}

pub fn chunked_ifftshift(data: &mut [Complex32], k: usize) {
    let chunk_size = 1usize << k;
    assert_eq!(data.len() % chunk_size, 0);
    for chunk in data.chunks_exact_mut(chunk_size) {
        ifftshift(chunk);
    }
}

pub fn chunked_fftshift(data: &mut [Complex32], k: usize) {
    let chunk_size = 1usize << k;
    assert_eq!(data.len() % chunk_size, 0);
    for chunk in data.chunks_exact_mut(chunk_size) {
        fftshift(chunk);
    }
}

/// Hann window over chunks of `2^k` samples (available for experimentation; the
/// original UI uses the Gaussian window).
pub fn apply_hann_chunks(data: &mut [Complex32], k: usize) {
    let n = 1usize << k;
    assert_eq!(data.len() % n, 0);
    match n {
        0 => unreachable!(),
        1 | 2 => return,
        _ => {}
    }
    let denom = n as f32 - 1.0;
    for chunk in data.chunks_exact_mut(n) {
        for (i, x) in chunk.iter_mut().enumerate() {
            let w = 0.5 * (1.0 - (2.0 * PI * i as f32 / denom).cos());
            *x *= w;
        }
    }
}

fn apply_gaussian_chunks(data: &mut [Complex32], k: usize) {
    let n = 1usize << k;
    assert_eq!(data.len() % n, 0);
    if n <= 1 {
        return;
    }
    let n_f32 = n as f32;
    let mu = (n_f32 - 1.0) * 0.5;
    let sigma = 0.4 * mu;
    for chunk in data.chunks_exact_mut(n) {
        for (i, x) in chunk.iter_mut().enumerate() {
            let d = i as f32 - mu;
            let w = (-0.5 * (d * d) / (sigma * sigma)).exp();
            *x *= w;
        }
    }
}

/// Holds the time, frequency, fractional and short-time domains of a signal.
pub struct Signal {
    pub log_length: usize,
    fft_integer: Arc<dyn Fft<f32>>,
    stft_bank: Vec<Arc<dyn Fft<f32>>>,
    frft: FastFrft<f32>,
    pub time: Vec<Complex32>,
    pub freq: Vec<Complex32>,
    pub frac: Vec<Complex32>,
    /// Short-time transforms for bins `0..=log_length`, each of length `len`.
    pub stft: Vec<Complex32>,
}

impl Signal {
    pub fn new(log_length: usize) -> Self {
        let length = 1usize << log_length;
        let mut planner = FftPlanner::<f32>::new();
        let fft_integer = planner.plan_fft_forward(length);
        let stft_bank = (0..=log_length)
            .map(|b| planner.plan_fft_forward(1usize << b))
            .collect();
        Self {
            log_length,
            fft_integer,
            stft_bank,
            frft: FastFrft::new(length),
            time: vec![Complex32::default(); length],
            freq: vec![Complex32::default(); length],
            frac: vec![Complex32::default(); length],
            stft: vec![Complex32::default(); length * (log_length + 1)],
        }
    }

    pub fn len(&self) -> usize {
        self.time.len()
    }

    pub fn is_empty(&self) -> bool {
        self.time.is_empty()
    }

    pub fn stft_len(&self) -> usize {
        self.stft.len()
    }

    pub fn set_time(&mut self, samples: &[Complex32]) {
        self.time.clear();
        self.time.extend_from_slice(samples);
    }

    /// Forward FFT with centring and peak-magnitude normalisation.
    pub fn update_freq(&mut self) {
        let Self {
            fft_integer,
            time,
            freq,
            ..
        } = self;
        do_fft(fft_integer, time, freq);
    }

    /// Inverse FFT (using the same FFT routine, as in the 4-cyclic DFT cube).
    pub fn update_time(&mut self) {
        let Self {
            fft_integer,
            time,
            freq,
            ..
        } = self;
        do_fft(fft_integer, freq, time);
    }

    /// Fractional Fourier transform of `time` with order `fraction` (1 = DFT).
    pub fn update_frac(&mut self, fraction: f32) {
        self.frac.clear();
        self.frac.extend_from_slice(&self.time);
        self.frft.process(&mut self.frac, fraction);

        let max_norm = |data: &[Complex32]| -> f32 {
            data.iter()
                .map(|z| z.norm())
                .filter(|v| !v.is_nan())
                .fold(0.0f32, f32::max)
        };
        let scale_numerator = max_norm(&self.time);
        let scale_denom = max_norm(&self.frac);
        let scale = if scale_denom != 0.0 {
            scale_numerator / scale_denom
        } else {
            1.0
        };
        for v in self.frac.iter_mut() {
            *v *= scale;
        }
    }

    /// Compute all short-time transforms (window sizes 2^0 .. 2^log_length).
    pub fn update_stft(&mut self) {
        let len = self.time.len();
        let denorm = self
            .time
            .iter()
            .map(|z| z.norm())
            .filter(|v| !v.is_nan())
            .fold(0.0f32, f32::max);
        for bin in 0..=self.log_length {
            let base = bin * len;
            let slice = &mut self.stft[base..base + len];
            slice.copy_from_slice(&self.time);
            if let Some(bank) = self.stft_bank.get(bin) {
                apply_gaussian_chunks(slice, bin);
                chunked_fftshift(slice, bin);
                bank.process(slice);
                chunked_ifftshift(slice, bin);
                let norm = slice
                    .iter()
                    .map(|z| z.norm())
                    .filter(|v| !v.is_nan())
                    .fold(0.0f32, f32::max);
                if norm > 0.0 && norm.is_finite() {
                    for x in slice.iter_mut() {
                        *x /= norm;
                        *x *= denorm;
                    }
                }
            }
        }
    }

    /// Cepstral interpolation of the spectrum, then back to the time domain.
    /// Kept for feature parity with the original backend.
    pub fn update_freq_with_cepstrum(&mut self, interp: f32) {
        self.update_freq();
        let max_norm = |data: &[Complex32]| -> f32 {
            data.iter()
                .map(|z| z.norm())
                .filter(|v| !v.is_nan())
                .fold(0.0f32, f32::max)
        };
        let scale_numerator = max_norm(&self.freq);
        for bin in self.freq.iter_mut() {
            *bin = *bin * (1.0 - interp)
                + Complex32::new(bin.norm().max(0.0001).ln(), bin.arg()) * interp;
        }
        let scale_denom = max_norm(&self.freq);
        let scale = if scale_denom != 0.0 {
            scale_numerator / scale_denom
        } else {
            1.0
        };
        for v in self.freq.iter_mut() {
            *v *= scale;
        }
        let Self {
            fft_integer,
            time,
            freq,
            ..
        } = self;
        do_fft(fft_integer, freq, time);
        time.reverse();
    }
}

// ───────────────────────── general DSP kernels ─────────────────────────

/// Window functions used by FFT / STFT kernels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKind {
    Rectangular,
    Hann,
    Hamming,
    Blackman,
    Bartlett,
    FlatTop,
}

/// Evaluate a window of length `n` into `out`; reuses caller storage.
pub fn window_into(kind: WindowKind, out: &mut [f64]) {
    let n = out.len();
    if n == 0 {
        return;
    }
    let denom = if n > 1 { (n - 1) as f64 } else { 1.0 };
    for (i, w) in out.iter_mut().enumerate() {
        let x = i as f64 / denom;
        let two_pi_x = std::f64::consts::TAU * x;
        *w = match kind {
            WindowKind::Rectangular => 1.0,
            WindowKind::Hann => 0.5 - 0.5 * two_pi_x.cos(),
            WindowKind::Hamming => 0.54 - 0.46 * two_pi_x.cos(),
            WindowKind::Blackman => 0.42 - 0.5 * two_pi_x.cos() + 0.08 * (2.0 * two_pi_x).cos(),
            WindowKind::Bartlett => 1.0 - (2.0 * x - 1.0).abs(),
            WindowKind::FlatTop => {
                0.21557895 - 0.41663158 * two_pi_x.cos() + 0.277263158 * (2.0 * two_pi_x).cos()
                    - 0.083578947 * (3.0 * two_pi_x).cos()
                    + 0.006947368 * (4.0 * two_pi_x).cos()
            }
        };
    }
}

/// Convenience window returning a fresh vector.
pub fn window(kind: WindowKind, n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n];
    window_into(kind, &mut out);
    out
}

/// Multiply `data` by `kind` in place.
pub fn apply_window(data: &mut [f64], kind: WindowKind) {
    let n = data.len();
    if n == 0 {
        return;
    }
    let denom = if n > 1 { (n - 1) as f64 } else { 1.0 };
    for (i, x) in data.iter_mut().enumerate() {
        let t = i as f64 / denom;
        let a = std::f64::consts::TAU * t;
        let w = match kind {
            WindowKind::Rectangular => 1.0,
            WindowKind::Hann => 0.5 - 0.5 * a.cos(),
            WindowKind::Hamming => 0.54 - 0.46 * a.cos(),
            WindowKind::Blackman => 0.42 - 0.5 * a.cos() + 0.08 * (2.0 * a).cos(),
            WindowKind::Bartlett => 1.0 - (2.0 * t - 1.0).abs(),
            WindowKind::FlatTop => {
                0.21557895 - 0.41663158 * a.cos() + 0.277263158 * (2.0 * a).cos()
                    - 0.083578947 * (3.0 * a).cos()
                    + 0.006947368 * (4.0 * a).cos()
            }
        };
        *x *= w;
    }
}

/// Reusable complex FFT plan for arbitrary lengths with owned scratch.
///
/// `forward_in_place`/`inverse_in_place` allocate nothing after construction;
/// inverse includes the `1/n` normalisation.
pub struct FftPlan {
    n: usize,
    forward: Arc<dyn Fft<f64>>,
    inverse: Arc<dyn Fft<f64>>,
    scratch_fwd: Vec<Complex64>,
    scratch_inv: Vec<Complex64>,
}

impl FftPlan {
    pub fn new(n: usize) -> Self {
        assert!(n > 0, "FFT length must be positive");
        let mut planner = FftPlanner::<f64>::new();
        let forward = planner.plan_fft_forward(n);
        let inverse = planner.plan_fft_inverse(n);
        let sf = forward.get_inplace_scratch_len();
        let si = inverse.get_inplace_scratch_len();
        Self {
            n,
            forward,
            inverse,
            scratch_fwd: vec![Complex64::new(0.0, 0.0); sf],
            scratch_inv: vec![Complex64::new(0.0, 0.0); si],
        }
    }
    pub fn len(&self) -> usize {
        self.n
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
    pub fn forward_in_place(&mut self, data: &mut [Complex64]) {
        assert_eq!(data.len(), self.n, "FFT input length mismatch");
        self.forward
            .process_with_scratch(data, &mut self.scratch_fwd);
    }
    pub fn inverse_in_place(&mut self, data: &mut [Complex64]) {
        assert_eq!(data.len(), self.n, "IFFT input length mismatch");
        self.inverse
            .process_with_scratch(data, &mut self.scratch_inv);
        let scale = 1.0 / self.n as f64;
        for v in data.iter_mut() {
            *v *= scale;
        }
    }
}

/// Forward complex DFT.
pub fn fft(input: &[Complex64]) -> Vec<Complex64> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut plan = FftPlan::new(input.len());
    let mut out = input.to_vec();
    plan.forward_in_place(&mut out);
    out
}

/// Inverse complex DFT (normalised by `1/n`).
pub fn ifft(input: &[Complex64]) -> Vec<Complex64> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut plan = FftPlan::new(input.len());
    let mut out = input.to_vec();
    plan.inverse_in_place(&mut out);
    out
}

/// Real-input FFT returning the non-redundant bins `0..=n/2`.
pub fn rfft(input: &[f64]) -> Vec<Complex64> {
    if input.is_empty() {
        return Vec::new();
    }
    let n = input.len();
    let mut buf: Vec<Complex64> = input.iter().map(|&x| Complex64::new(x, 0.0)).collect();
    let mut plan = FftPlan::new(n);
    plan.forward_in_place(&mut buf);
    buf.truncate(n / 2 + 1);
    buf
}

/// Reconstruct a real signal of length `n` from `rfft` bins.
pub fn irfft(spectrum: &[Complex64], n: usize) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    assert!(
        spectrum.len() >= n / 2 + 1,
        "rfft spectrum too short for length {n}"
    );
    let mut buf = vec![Complex64::new(0.0, 0.0); n];
    for (i, &v) in spectrum.iter().take(n / 2 + 1).enumerate() {
        buf[i] = v;
    }
    for i in 1..n {
        if i <= n / 2 && i < spectrum.len() {
            continue;
        }
        let j = (n - i) % n;
        if j < spectrum.len() && j <= n / 2 {
            buf[i] = spectrum[j].conj();
        }
    }
    // Ensure Hermitian symmetry regardless of caller-supplied bins.
    if n > 1 {
        buf[0].im = 0.0;
        if n % 2 == 0 {
            buf[n / 2].im = 0.0;
        }
    }
    let mut plan = FftPlan::new(n);
    plan.inverse_in_place(&mut buf);
    buf.into_iter().map(|z| z.re).collect()
}

/// Reusable fractional Fourier transform wrapper around `frfft1d`.
pub struct FractionalDft {
    frft: FastFrft<f32>,
}

impl FractionalDft {
    pub fn new(n: usize) -> Self {
        Self {
            frft: FastFrft::new(n),
        }
    }
    /// Transform `data` in place by `order` (1 = ordinary DFT convention).
    pub fn process(&mut self, data: &mut [Complex64], order: f64) {
        let mut buf: Vec<Complex32> = data
            .iter()
            .map(|z| Complex32::new(z.re as f32, z.im as f32))
            .collect();
        self.frft.process(&mut buf, order as f32);
        for (dst, src) in data.iter_mut().zip(buf.iter()) {
            *dst = Complex64::new(src.re as f64, src.im as f64);
        }
    }
}

/// Convenience fractional DFT returning a new vector.
pub fn fractional_dft(input: &[Complex64], order: f64) -> Vec<Complex64> {
    let mut out = input.to_vec();
    if !out.is_empty() {
        FractionalDft::new(out.len()).process(&mut out, order);
    }
    out
}

/// Streaming STFT plan: allocate once, then process frames into a flat output
/// buffer (`frames * frame_len` complex values).
pub struct StftPlan {
    pub frame_len: usize,
    pub hop: usize,
    pub window: Vec<f64>,
    fft: FftPlan,
    frame_buf: Vec<Complex64>,
    windowed: Vec<f64>,
}

impl StftPlan {
    pub fn new(frame_len: usize, hop: usize, kind: WindowKind) -> Self {
        assert!(
            frame_len > 0 && hop > 0,
            "STFT frame and hop must be positive"
        );
        Self {
            frame_len,
            hop,
            window: window(kind, frame_len),
            fft: FftPlan::new(frame_len),
            frame_buf: vec![Complex64::new(0.0, 0.0); frame_len],
            windowed: vec![0.0; frame_len],
        }
    }
    pub fn frame_count(&self, input_len: usize) -> usize {
        if input_len == 0 {
            0
        } else if self.hop >= self.frame_len {
            if input_len < self.frame_len {
                1
            } else {
                (input_len - self.frame_len) / self.hop + 1
            }
        } else {
            ((input_len.saturating_sub(1)) / self.hop) + 1
        }
    }
    /// Compute STFT frames into `out` (zero-padding short tail frames).
    pub fn process(&mut self, signal: &[f64], out: &mut [Complex64]) -> usize {
        let frames = self.frame_count(signal.len());
        assert!(
            out.len() >= frames * self.frame_len,
            "STFT output buffer too small"
        );
        for f in 0..frames {
            let start = f * self.hop;
            self.windowed.fill(0.0);
            for i in 0..self.frame_len {
                let idx = start + i;
                if idx < signal.len() {
                    self.windowed[i] = signal[idx] * self.window[i];
                }
            }
            for i in 0..self.frame_len {
                self.frame_buf[i] = Complex64::new(self.windowed[i], 0.0);
            }
            self.fft.forward_in_place(&mut self.frame_buf);
            let base = f * self.frame_len;
            out[base..base + self.frame_len].copy_from_slice(&self.frame_buf);
        }
        frames
    }
}

/// Convenience STFT returning a vector of spectrum frames.
pub fn stft(signal: &[f64], frame_len: usize, hop: usize, kind: WindowKind) -> Vec<Vec<Complex64>> {
    let mut plan = StftPlan::new(frame_len, hop, kind);
    let frames = plan.frame_count(signal.len());
    let mut flat = vec![Complex64::new(0.0, 0.0); frames * frame_len];
    let n = plan.process(signal, &mut flat);
    (0..n)
        .map(|f| flat[f * frame_len..(f + 1) * frame_len].to_vec())
        .collect()
}

/// Inverse STFT using overlap-add with the same synthesis window (normalised
/// by the accumulated squared window envelope).
pub fn istft(
    frames: &[Vec<Complex64>],
    frame_len: usize,
    hop: usize,
    kind: WindowKind,
    out_len: usize,
) -> Vec<f64> {
    if frames.is_empty() || frame_len == 0 {
        return vec![0.0; out_len];
    }
    let win = window(kind, frame_len);
    let mut out = vec![0.0; out_len];
    let mut norm = vec![0.0; out_len];
    let mut plan = FftPlan::new(frame_len);
    for (f, frame) in frames.iter().enumerate() {
        let mut buf = frame.clone();
        plan.inverse_in_place(&mut buf);
        let start = f * hop;
        for i in 0..frame_len {
            let idx = start + i;
            if idx < out_len {
                out[idx] += buf[i].re * win[i];
                norm[idx] += win[i] * win[i];
            }
        }
    }
    for i in 0..out_len {
        if norm[i] > 1e-12 {
            out[i] /= norm[i];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_basic_values() {
        assert_eq!(ShapeKind::Constant.eval(0.3, 1.0), 1.0);
        assert_eq!(ShapeKind::Dirac.eval(0.0, 1.0), 1.0);
        assert_eq!(ShapeKind::Dirac.eval(0.1, 1.0), 0.0);
        assert_eq!(ShapeKind::Rect.eval(1.0, 1.0), 1.0);
        assert_eq!(ShapeKind::Rect.eval(1.1, 1.0), 0.0);
        assert!((ShapeKind::Sinc.eval(0.0, 1.0) - 1.0).abs() < 1e-12);
        assert!((ShapeKind::Gauss.eval(0.0, 1.0) - 1.0).abs() < 1e-12);
        assert_eq!(ShapeKind::Sha.eval(2.0 / 3.0, 1.0), 1.0);
        assert!((ShapeKind::Tri.eval(0.0, 1.0) - 1.0).abs() < 1e-12);
        assert!((ShapeKind::Tri.eval(1.0, 1.0) - 0.0).abs() < 1e-12);
    }

    #[test]
    fn generate_rect_has_expected_shift() {
        let s = generate_signal(ShapeKind::Rect, 1.0, 0.0, 0, 0.0, 0.0, 1024);
        // rect |16*4*t| <= 1 -> |t| <= 1/64 -> about 32 samples in the middle.
        let nonzero: Vec<usize> = s
            .iter()
            .enumerate()
            .filter(|(_, z)| z.re.abs() > 0.5)
            .map(|(i, _)| i)
            .collect();
        assert!(nonzero.contains(&512));
        assert!(!nonzero.contains(&0));
        // Shifting by 10 moves samples by 10 modulo 1024.
        let s2 = generate_signal(ShapeKind::Rect, 1.0, 0.0, 10, 0.0, 0.0, 1024);
        for i in 0..1024 {
            let j = (i as i64 - 10).rem_euclid(1024) as usize;
            assert!((s[i].re - s2[j].re).abs() < 1e-6);
        }
    }

    #[test]
    fn fft_cube_transforms() {
        let mut sig = Signal::new(8);
        let samples = generate_signal(ShapeKind::Gauss, 1.0, 0.0, 0, 0.0, 0.0, sig.len());
        sig.set_time(&samples);
        sig.update_freq();
        sig.update_frac(0.0);
        sig.update_stft();

        assert_eq!(sig.len(), 256);
        assert_eq!(sig.stft.len(), 256 * 9);
        // Fractional order 0 should reproduce the input magnitude.
        for (a, b) in sig.time.iter().zip(sig.frac.iter()) {
            assert!(
                (a.norm() - b.norm()).abs() < 1e-2,
                "{} vs {}",
                a.norm(),
                b.norm()
            );
        }
        // Order 4 returns to the original signal.
        sig.update_frac(4.0);
        for (a, b) in sig.time.iter().zip(sig.frac.iter()) {
            assert!(
                (a.norm() - b.norm()).abs() < 5e-2,
                "{} vs {}",
                a.norm(),
                b.norm()
            );
        }
        // Peak magnitude of frequency domain equals time domain peak.
        let peak_t = sig.time.iter().map(|z| z.norm()).fold(0.0f32, f32::max);
        sig.update_freq();
        let peak_f = sig.freq.iter().map(|z| z.norm()).fold(0.0f32, f32::max);
        assert!((peak_t - peak_f).abs() < 1e-3);
        assert!(sig
            .stft
            .iter()
            .all(|z| z.re.is_finite() && z.im.is_finite()));
    }

    #[test]
    fn order_one_is_dft_like() {
        let mut sig = Signal::new(6);
        let samples = generate_signal(ShapeKind::Gauss, 1.0, 0.0, 0, 0.0, 0.0, sig.len());
        sig.set_time(&samples);
        sig.update_frac(1.0);
        sig.update_freq();
        // Compare magnitudes (fractional DFT implementations may differ by sign/phase conventions).
        let n = sig.len();
        let mut err = 0.0f32;
        for i in 0..n {
            err += (sig.frac[i].norm() - sig.freq[i].norm()).abs();
        }
        assert!(
            err / (n as f32) < 1e-2,
            "avg magnitude error {}",
            err / n as f32
        );
    }
}

#[cfg(test)]
mod dsp_tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn fft_roundtrip_parseval_and_rfft() {
        let n = 64;
        let input: Vec<Complex64> = (0..n)
            .map(|i| Complex64::new((i as f64 * 0.37).sin(), 0.25 * (i as f64 * 0.11).cos()))
            .collect();
        let mut plan = FftPlan::new(n);
        let mut buf = input.clone();
        plan.forward_in_place(&mut buf);
        let mut back = buf.clone();
        plan.inverse_in_place(&mut back);
        for (a, b) in input.iter().zip(back.iter()) {
            assert!(close(a.re, b.re, 1e-9) && close(a.im, b.im, 1e-9));
        }
        let time_energy: f64 = input.iter().map(|z| z.norm_sqr()).sum();
        let freq_energy: f64 = buf.iter().map(|z| z.norm_sqr()).sum::<f64>() / n as f64;
        assert!(close(time_energy, freq_energy, 1e-8));

        // A cosine at bin 5 recovers its amplitude at bin 5 and n-5.
        let real: Vec<f64> = (0..n)
            .map(|i| (std::f64::consts::TAU * 5.0 * i as f64 / n as f64).cos())
            .collect();
        let spec = rfft(&real);
        assert_eq!(spec.len(), n / 2 + 1);
        assert!(close(spec[5].re, n as f64 * 0.5, 1e-8));
        let rec = irfft(&spec, n);
        for (a, b) in real.iter().zip(rec.iter()) {
            assert!(close(*a, *b, 1e-8));
        }
        let w = fft(&input);
        let wb = ifft(&w);
        assert!(close(wb[3].re, input[3].re, 1e-9));
    }

    #[test]
    fn windows_and_fractional_dft() {
        for kind in [
            WindowKind::Rectangular,
            WindowKind::Hann,
            WindowKind::Hamming,
            WindowKind::Blackman,
            WindowKind::Bartlett,
            WindowKind::FlatTop,
        ] {
            let w = window(kind, 17);
            assert_eq!(w.len(), 17);
            assert!(w.iter().all(|v| v.is_finite()));
            assert!(w[8].abs() > 0.5, "{kind:?} midpoint too small");
        }
        assert_eq!(window(WindowKind::Rectangular, 5), vec![1.0; 5]);
        let mut data = vec![2.0; 9];
        apply_window(&mut data, WindowKind::Hann);
        assert!(close(data[0], 0.0, 1e-12));
        assert!(close(data[4], 2.0, 1e-12));

        let n = 32;
        let mut sig: Vec<Complex64> = (0..n)
            .map(|i| {
                let d = i as f64 - n as f64 * 0.5;
                Complex64::new((-0.08 * d * d).exp(), 0.0)
            })
            .collect();
        let original = sig.clone();
        let mut fr = FractionalDft::new(n);
        fr.process(&mut sig, 0.0);
        for (a, b) in original.iter().zip(sig.iter()) {
            assert!(close(a.re, b.re, 1e-2) && close(a.im, b.im, 1e-2));
        }
        let f0 = fractional_dft(&original, 0.0);
        let f4 = fractional_dft(&original, 4.0);
        for (a, b) in original.iter().zip(f0.iter()) {
            assert!((a.re - b.re).abs() < 1e-2 && (a.im - b.im).abs() < 1e-2);
        }
        for (a, b) in original.iter().zip(f4.iter()) {
            assert!((a.re - b.re).abs() < 1e-1 && (a.im - b.im).abs() < 1e-1);
        }
        assert!(f0.iter().all(|z| z.re.is_finite() && z.im.is_finite()));
    }

    #[test]
    fn stft_plan_and_overlap_add_roundtrip() {
        let frame_len = 64;
        let hop = 16;
        let n = 512;
        let signal: Vec<f64> = (0..n)
            .map(|i| {
                (std::f64::consts::TAU * 7.0 * i as f64 / frame_len as f64).sin()
                    + 0.3 * (std::f64::consts::TAU * 3.0 * i as f64 / frame_len as f64).cos()
            })
            .collect();
        let mut plan = StftPlan::new(frame_len, hop, WindowKind::Hann);
        let frames = plan.frame_count(n);
        let mut out = vec![Complex64::new(0.0, 0.0); frames * frame_len];
        let got = plan.process(&signal, &mut out);
        assert_eq!(got, frames);
        assert!(out.iter().all(|z| z.re.is_finite() && z.im.is_finite()));
        let frames_vec = stft(&signal, frame_len, hop, WindowKind::Hann);
        assert_eq!(frames_vec.len(), frames);
        let rec = istft(&frames_vec, frame_len, hop, WindowKind::Hann, n);
        // Ignore the first/last window taper; interior reconstructs well.
        for i in frame_len..n - frame_len {
            assert!(
                close(signal[i], rec[i], 1e-6),
                "sample {i}: {} vs {}",
                signal[i],
                rec[i]
            );
        }
    }
}
