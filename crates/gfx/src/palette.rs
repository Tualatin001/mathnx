//! Colour palettes and lookup ramps for plots, heatmaps and field shaders.
//!
//! Lookup is allocation free: build a [`ColorRamp`] once, then call
//! [`ColorRamp::sample`] in hot loops.
//!
//! # Example
//! ```
//! use mathnx_gfx::palette::{ColorRamp, Palette};
//! use mathnx_gfx::Col;
//!
//! let ramp = ColorRamp::new(&[(0.0, Col::black()), (1.0, Col::white())]);
//! let mid = ramp.sample(0.5);
//! assert!((mid.r - 0.5).abs() < 1e-6);
//! let wave = Palette::kinetica();
//! assert!(wave.len() >= 5);
//! ```

use crate::Col;

/// One colour stop in a [`ColorRamp`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorStop {
    pub t: f32,
    pub color: Col,
}

/// Piecewise-linear colour ramp with sorted stops.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorRamp {
    stops: Vec<ColorStop>,
}

impl ColorRamp {
    /// Build a ramp from `(t, color)` pairs.  Stops are sorted by `t`; an empty
    /// input produces a black ramp.
    pub fn new(stops: &[(f32, Col)]) -> Self {
        let mut stops: Vec<ColorStop> = stops
            .iter()
            .map(|&(t, color)| ColorStop { t, color })
            .collect();
        stops.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        if stops.is_empty() {
            stops.push(ColorStop {
                t: 0.0,
                color: Col::black(),
            });
        }
        Self { stops }
    }

    pub fn from_stops(stops: Vec<ColorStop>) -> Self {
        let pairs: Vec<(f32, Col)> = stops.into_iter().map(|s| (s.t, s.color)).collect();
        Self::new(&pairs)
    }

    pub fn stops(&self) -> &[ColorStop] {
        &self.stops
    }

    /// Sample the ramp at `t` (clamped to the first/last stop).
    #[inline]
    pub fn sample(&self, t: f32) -> Col {
        let n = self.stops.len();
        if n == 1 {
            return self.stops[0].color;
        }
        let first = self.stops[0];
        if t <= first.t {
            return first.color;
        }
        let last = self.stops[n - 1];
        if t >= last.t {
            return last.color;
        }
        // Binary search for the segment containing t.
        let mut lo = 0usize;
        let mut hi = n - 1;
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.stops[mid].t <= t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let a = self.stops[lo];
        let b = self.stops[hi];
        let span = (b.t - a.t).max(1e-12);
        let f = ((t - a.t) / span).clamp(0.0, 1.0);
        a.color.mix(b.color, f)
    }

    /// Sample into a caller-provided `[r, g, b]` buffer without allocating.
    #[inline]
    pub fn sample_rgb(&self, t: f32, out: &mut [f32; 3]) {
        let c = self.sample(t);
        *out = [c.r, c.g, c.b];
    }

    /// Built-in perceptual-ish sequential ramp (deep ocean → cyan → cream).
    pub fn viridis_like() -> Self {
        Self::new(&[
            (0.0, crate::rgb01(0.267, 0.005, 0.329)),
            (0.25, crate::rgb01(0.229, 0.322, 0.546)),
            (0.5, crate::rgb01(0.128, 0.567, 0.551)),
            (0.75, crate::rgb01(0.369, 0.789, 0.383)),
            (1.0, crate::rgb01(0.993, 0.906, 0.144)),
        ])
    }

    /// Built-in plasma/magma-like ramp.
    pub fn magma_like() -> Self {
        Self::new(&[
            (0.0, crate::rgb01(0.001, 0.000, 0.014)),
            (0.25, crate::rgb01(0.316, 0.071, 0.485)),
            (0.5, crate::rgb01(0.716, 0.215, 0.475)),
            (0.75, crate::rgb01(0.987, 0.535, 0.382)),
            (1.0, crate::rgb01(0.988, 0.998, 0.645)),
        ])
    }

    /// Cool→warm diverging ramp centred on white/ivory.
    pub fn cool_warm() -> Self {
        Self::new(&[
            (0.0, crate::rgb01(0.230, 0.299, 0.754)),
            (0.5, crate::rgb01(0.865, 0.865, 0.865)),
            (1.0, crate::rgb01(0.706, 0.016, 0.150)),
        ])
    }

    /// KINETICA reaction–diffusion palette (deep ocean → electric cyan → cream).
    pub fn reaction_diffusion() -> Self {
        Self::new(&[
            (0.0, crate::rgb01(0.024, 0.043, 0.094)),
            (0.24, crate::rgb01(0.075, 0.165, 0.470)),
            (0.50, crate::rgb01(0.110, 0.560, 0.870)),
            (0.76, crate::rgb01(0.350, 0.920, 0.860)),
            (1.0, crate::rgb01(1.000, 0.925, 0.760)),
        ])
    }
}

impl Default for ColorRamp {
    fn default() -> Self {
        Self::new(&[(0.0, Col::black()), (1.0, Col::white())])
    }
}

/// Named / ad-hoc palette of discrete or cyclic colours.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<Col>,
}

impl Palette {
    pub fn new(name: impl Into<String>, colors: Vec<Col>) -> Self {
        Self {
            name: name.into(),
            colors,
        }
    }

    /// Build from sRGB hex strings (`#RRGGBB`).
    pub fn from_hex(name: impl Into<String>, hex: &[&str]) -> Self {
        let colors = hex.iter().map(|s| Col::from_hex_str(s)).collect::<Vec<_>>();
        Self::new(name, colors)
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }
    pub fn get(&self, i: usize) -> Option<Col> {
        self.colors.get(i).copied()
    }

    /// Cycle through the palette; empty palettes return `fallback`.
    #[inline]
    pub fn cycle(&self, index: usize, fallback: Col) -> Col {
        if self.colors.is_empty() {
            fallback
        } else {
            self.colors[index % self.colors.len()]
        }
    }

    /// Sample a normalized `t` across the discrete palette (no wrapping).
    #[inline]
    pub fn sample(&self, t: f32, fallback: Col) -> Col {
        let n = self.colors.len();
        if n == 0 {
            return fallback;
        }
        if n == 1 {
            return self.colors[0];
        }
        let pos = t.clamp(0.0, 1.0) * (n - 1) as f32;
        let i = pos.floor() as usize;
        let f = pos - i as f32;
        let a = self.colors[i.min(n - 1)];
        let b = self.colors[(i + 1).min(n - 1)];
        a.mix(b, f)
    }

    /// Convert the palette into a continuous [`ColorRamp`].
    pub fn to_ramp(&self) -> ColorRamp {
        let n = self.colors.len();
        if n == 0 {
            return ColorRamp::default();
        }
        let pairs: Vec<(f32, Col)> = self
            .colors
            .iter()
            .enumerate()
            .map(|(i, &c)| (i as f32 / (n - 1).max(1) as f32, c))
            .collect();
        ColorRamp::new(&pairs)
    }

    /// KINETICA's warm/cool scientific accent palette.
    pub fn kinetica() -> Self {
        Self::new(
            "kinetica",
            vec![
                crate::c(crate::IVORY),
                crate::c(crate::ORANGE),
                crate::c(crate::CORAL),
                crate::c(crate::MINT),
                crate::c(crate::BLUE),
            ],
        )
    }
}

/// KINETICA ripple-tank signed palette (matches the GPU wave shader exactly).
/// `s` is in `[-1, 1]`: negative values are deep indigo currents, positive
/// values run ocean blue → cyan → cream crests.
#[inline]
pub fn wave_palette(s: f64) -> Col {
    const C0: Col = crate::rgb01(0.024, 0.047, 0.102);
    if s >= 0.0 {
        const C1: Col = crate::rgb01(0.110, 0.322, 0.588);
        const C2: Col = crate::rgb01(0.322, 0.816, 0.941);
        const C3: Col = crate::rgb01(0.588, 0.965, 0.941);
        const C4: Col = crate::rgb01(1.000, 0.957, 0.839);
        if s < 0.22 {
            C0.mix(C1, (s / 0.22) as f32)
        } else if s < 0.55 {
            C1.mix(C2, ((s - 0.22) / 0.33) as f32)
        } else if s < 0.82 {
            C2.mix(C3, ((s - 0.55) / 0.27) as f32)
        } else {
            C3.mix(C4, ((s - 0.82) / 0.18).clamp(0.0, 1.0) as f32)
        }
    } else {
        let t = -s;
        const C1: Col = crate::rgb01(0.110, 0.157, 0.470);
        const C2: Col = crate::rgb01(0.227, 0.290, 0.863);
        const C3: Col = crate::rgb01(0.541, 0.376, 1.000);
        if t < 0.30 {
            C0.mix(C1, (t / 0.30) as f32)
        } else if t < 0.68 {
            C1.mix(C2, ((t - 0.30) / 0.38) as f32)
        } else {
            C2.mix(C3, ((t - 0.68) / 0.32).clamp(0.0, 1.0) as f32)
        }
    }
}

/// KINETICA reaction–diffusion palette (deep ocean → electric cyan → cream),
/// allocation-free for hot CPU field shading.
#[inline]
pub fn reaction_diffusion_color(t: f64) -> Col {
    let t = t.clamp(0.0, 1.0);
    const C0: Col = crate::rgb01(0.024, 0.043, 0.094);
    const C1: Col = crate::rgb01(0.075, 0.165, 0.470);
    const C2: Col = crate::rgb01(0.110, 0.560, 0.870);
    const C3: Col = crate::rgb01(0.350, 0.920, 0.860);
    const C4: Col = crate::rgb01(1.000, 0.925, 0.760);
    if t < 0.24 {
        C0.mix(C1, (t / 0.24) as f32)
    } else if t < 0.50 {
        C1.mix(C2, ((t - 0.24) / 0.26) as f32)
    } else if t < 0.76 {
        C2.mix(C3, ((t - 0.50) / 0.26) as f32)
    } else {
        C3.mix(C4, ((t - 0.76) / 0.24) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn ramp_endpoints_midpoint_and_unsorted_stops() {
        let ramp = ColorRamp::new(&[
            (1.0, Col::white()),
            (0.0, Col::black()),
            (0.5, Col::new(1.0, 0.0, 0.0, 1.0)),
        ]);
        let a = ramp.sample(-1.0);
        assert!(close(a.r, 0.0) && close(a.g, 0.0));
        let b = ramp.sample(2.0);
        assert!(close(b.r, 1.0) && close(b.g, 1.0));
        let mid = ramp.sample(0.25);
        assert!(close(mid.r, 0.5) && close(mid.g, 0.0));
        let mut rgb = [0.0; 3];
        ramp.sample_rgb(0.75, &mut rgb);
        assert!(close(rgb[0], 1.0) && close(rgb[1], 0.5));
        assert_eq!(ColorRamp::default().sample(0.5).a, 1.0);
        assert_eq!(ColorRamp::viridis_like().stops().len(), 5);
        assert_eq!(ColorRamp::reaction_diffusion().sample(1.0).r, 1.0);
    }

    #[test]
    fn palette_cycling_sampling_and_wave_shader_match() {
        let p = Palette::from_hex("test", &["#000000", "#ffffff"]);
        assert_eq!(p.len(), 2);
        assert_eq!(p.cycle(3, Col::black()), p.get(1).unwrap());
        let mid = p.sample(0.5, Col::black());
        assert!(close(mid.r, 0.5) && close(mid.g, 0.5));
        assert!(Palette::kinetica().len() >= 5);
        assert_eq!(
            Palette::new("empty", vec![]).sample(0.4, Col::white()),
            Col::white()
        );
        let ramp = p.to_ramp();
        assert!(close(ramp.sample(0.5).r, 0.5));

        let w0 = wave_palette(0.0);
        assert!(close(w0.r, 0.024) && close(w0.g, 0.047) && close(w0.b, 0.102));
        let w1 = wave_palette(1.0);
        assert!(close(w1.r, 1.0) && close(w1.g, 0.957) && close(w1.b, 0.839));
        let wn = wave_palette(-1.0);
        assert!(close(wn.r, 0.541) && close(wn.g, 0.376) && close(wn.b, 1.0));
        assert!(wave_palette(0.3).a > 0.0);
    }
}
