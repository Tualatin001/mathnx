//! Explicit glyph metrics and atlas cell helpers.
//!
//! [`TextMetrics`] is the host-testable counterpart of the paint list's
//! thread-local metric table: callers can pass metrics explicitly to measure
//! labels without touching any DOM/canvas API.
//!
//! # Example
//! ```
//! use mathnx_gfx::text::{TextMetrics, glyph_slot};
//! use mathnx_gfx::Face;
//!
//! let mut metrics = TextMetrics::default();
//! metrics.set_width(Face::Sans as usize, glyph_slot('A').unwrap(), 30.0);
//! assert!((metrics.measure("AA", Face::Sans, 48.0, 0.0) - 60.0).abs() < 1e-6);
//! ```

use crate::{
    Face, ASCII_CHARS, ATLAS_H, ATLAS_W, CELLS_PER_ROW, CELL_H, CELL_W, EXTRA_CHARS, FONT_PX,
    NFACES, NGLYPHS,
};

/// Resolve a character to its atlas glyph slot (`0..NGLYPHS`).
pub fn glyph_slot(ch: char) -> Option<usize> {
    let code = ch as u32;
    if (32..=126).contains(&code) {
        return Some((code - 32) as usize);
    }
    EXTRA_CHARS.chars().position(|x| x == ch).map(|i| 95 + i)
}

/// Resolve a glyph slot to its character (for debugging/rasterisers).
pub fn slot_char(slot: usize) -> Option<char> {
    if slot < 95 {
        char::from_u32(32 + slot as u32)
    } else {
        EXTRA_CHARS.chars().nth(slot - 95)
    }
}

/// The shared character set (`ASCII_CHARS + EXTRA_CHARS`, truncated to 144).
pub fn charset() -> Vec<char> {
    let mut out: Vec<char> = ASCII_CHARS.chars().collect();
    out.extend(EXTRA_CHARS.chars());
    out.truncate(NGLYPHS);
    out
}

/// Per-face advance widths measured at [`FONT_PX`].
#[derive(Clone, Debug, PartialEq)]
pub struct TextMetrics {
    widths: [[f32; NGLYPHS]; NFACES],
    fallback_advance: f32,
}

impl TextMetrics {
    /// Empty metrics using the paint-list fallback advance (`0.55 * FONT_PX`).
    pub fn new() -> Self {
        Self {
            widths: [[0.0; NGLYPHS]; NFACES],
            fallback_advance: FONT_PX * 0.55,
        }
    }

    pub fn from_widths(widths: &[[f32; NGLYPHS]; NFACES]) -> Self {
        Self {
            widths: *widths,
            fallback_advance: FONT_PX * 0.55,
        }
    }

    pub fn widths(&self) -> &[[f32; NGLYPHS]; NFACES] {
        &self.widths
    }

    pub fn set_width(&mut self, face: usize, slot: usize, width: f32) {
        if face < NFACES && slot < NGLYPHS {
            self.widths[face][slot] = width;
        }
    }

    pub fn set_face(&mut self, face: usize, widths: &[f32]) {
        if face < NFACES {
            for (slot, &w) in widths.iter().take(NGLYPHS).enumerate() {
                self.widths[face][slot] = w;
            }
        }
    }

    /// Advance width at 48 px for a character, falling back when unset.
    #[inline]
    pub fn advance_px(&self, face: Face, ch: char) -> f32 {
        let f = face as usize;
        match glyph_slot(ch) {
            Some(slot) if self.widths[f][slot] > 0.0 => self.widths[f][slot],
            _ => self.fallback_advance,
        }
    }

    /// Measure a string at `size` pixels with optional extra tracking.
    pub fn measure(&self, text: &str, face: Face, size: f64, tracking: f64) -> f64 {
        let scale = size / FONT_PX as f64;
        let mut total = 0.0;
        let mut count = 0usize;
        for ch in text.chars() {
            let slot = glyph_slot(ch);
            let adv = match slot {
                Some(i) if self.widths[face as usize][i] > 0.0 => {
                    self.widths[face as usize][i] as f64
                }
                _ => self.fallback_advance as f64,
            };
            total += adv * scale;
            count += 1;
        }
        if count > 0 {
            total += tracking * (count - 1) as f64;
        }
        total
    }

    /// Atlas cell UV rectangle `[u0, v0, u1, v1]` for a slot.
    pub fn glyph_uv(&self, slot: usize) -> Option<[f32; 4]> {
        if slot >= NGLYPHS {
            return None;
        }
        let col = (slot as u32) % CELLS_PER_ROW;
        let row = (slot as u32) / CELLS_PER_ROW;
        Some([
            col as f32 * CELL_W / ATLAS_W,
            row as f32 * CELL_H / ATLAS_H,
            (col as f32 + 1.0) * CELL_W / ATLAS_W,
            (row as f32 + 1.0) * CELL_H / ATLAS_H,
        ])
    }

    /// Size of one glyph cell at `size` pixels: `(width, height)`.
    pub fn cell_size(&self, size: f64) -> (f64, f64) {
        let scale = size / FONT_PX as f64;
        (CELL_W as f64 * scale, CELL_H as f64 * scale)
    }
}

impl Default for TextMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_helpers_roundtrip_ascii_and_extended() {
        assert_eq!(glyph_slot(' '), Some(0));
        assert_eq!(glyph_slot('~'), Some(94));
        assert_eq!(slot_char(65), Some('a'));
        assert!(glyph_slot('π').is_some());
        assert!(glyph_slot('π').unwrap() >= 95);
        assert_eq!(glyph_slot('☃'), None);
        let cs = charset();
        assert_eq!(cs.len(), NGLYPHS);
        assert_eq!(cs[0], ' ');
        assert_eq!(cs[65], 'a');
    }

    #[test]
    fn metrics_measure_and_uv() {
        let mut m = TextMetrics::default();
        assert!((m.measure("A", Face::Mono, 48.0, 0.0) - 26.4).abs() < 1e-5);
        m.set_width(Face::Mono as usize, glyph_slot('A').unwrap(), 30.0);
        assert!((m.measure("AA", Face::Mono, 48.0, 0.0) - 60.0).abs() < 1e-6);
        assert!((m.measure("AB", Face::Mono, 48.0, 1.0) - (30.0 + 26.4 + 1.0)).abs() < 1e-5);
        let uv = m.glyph_uv(17).unwrap();
        assert!(uv[2] > uv[0] && uv[3] > uv[1]);
        assert!(m.glyph_uv(NGLYPHS).is_none());
        let (w, h) = m.cell_size(FONT_PX as f64);
        assert_eq!((w, h), (CELL_W as f64, CELL_H as f64));
        let mut widths = [[0.0f32; NGLYPHS]; NFACES];
        widths[0][0] = 10.0;
        let m2 = TextMetrics::from_widths(&widths);
        assert_eq!(m2.widths()[0][0], 10.0);
        let mut m3 = TextMetrics::default();
        m3.set_face(0, &[12.0; NGLYPHS]);
        assert!((m3.advance_px(Face::Sans, 'A') - 12.0).abs() < 1e-6);
    }
}
