//! Lattice (square / hex) views for cellular automata, Ising spins and
//! prisoner's-dilemma style colour fields.
//!
//! # Example
//! ```
//! use mathnx_gfx::{palette::ColorRamp, Painter};
//! use mathnx_viz::axes::{PlotTheme, Rect};
//! use mathnx_viz::lattice::{LatticeLayout, LatticeView};
//!
//! let view = LatticeView::new(Rect::new(10.0, 10.0, 160.0, 160.0), LatticeLayout::Square { cols: 4, rows: 4 }, vec![0.5; 16], (0.0, 1.0), ColorRamp::viridis_like());
//! let mut p = Painter::new();
//! p.begin(200.0, 200.0);
//! view.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::{PlotTheme, Rect};
use mathnx_gfx::palette::ColorRamp;
use mathnx_gfx::{Col, Painter};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeLayout {
    Square { cols: usize, rows: usize },
    Hex { cols: usize, rows: usize },
}

impl LatticeLayout {
    pub fn cell_count(&self) -> usize {
        match *self {
            LatticeLayout::Square { cols, rows } | LatticeLayout::Hex { cols, rows } => cols * rows,
        }
    }
    pub fn dims(&self) -> (usize, usize) {
        match *self {
            LatticeLayout::Square { cols, rows } | LatticeLayout::Hex { cols, rows } => {
                (cols, rows)
            }
        }
    }
}

/// Rendered lattice grid with values mapped through a colour ramp.
#[derive(Clone, Debug, PartialEq)]
pub struct LatticeView {
    pub rect: Rect,
    pub layout: LatticeLayout,
    pub values: Vec<f64>,
    pub value_range: (f64, f64),
    pub ramp: ColorRamp,
    pub show_edges: bool,
    pub gap: f64,
    pub highlight: Option<usize>,
    pub highlight_color: Col,
}

impl LatticeView {
    pub fn new(
        rect: Rect,
        layout: LatticeLayout,
        values: Vec<f64>,
        value_range: (f64, f64),
        ramp: ColorRamp,
    ) -> Self {
        assert_eq!(
            values.len(),
            layout.cell_count(),
            "lattice value count does not match layout"
        );
        let (lo, hi) = if value_range.1 > value_range.0 {
            value_range
        } else {
            (value_range.0, value_range.0 + 1.0)
        };
        Self {
            rect,
            layout,
            values,
            value_range: (lo, hi),
            ramp,
            show_edges: true,
            gap: 1.0,
            highlight: None,
            highlight_color: Col::white(),
        }
    }

    #[inline]
    pub fn color_for(&self, value: f64) -> Col {
        let (lo, hi) = self.value_range;
        let t = ((value - lo) / (hi - lo).max(1e-15)).clamp(0.0, 1.0) as f32;
        self.ramp.sample(t)
    }

    /// Cell center in pixels for cell index `(col, row)`.
    pub fn cell_center(&self, col: usize, row: usize) -> (f64, f64) {
        match self.layout {
            LatticeLayout::Square { cols, rows } => {
                let cw = self.rect.w / cols.max(1) as f64;
                let ch = self.rect.h / rows.max(1) as f64;
                (
                    self.rect.x + (col as f64 + 0.5) * cw,
                    self.rect.y + (row as f64 + 0.5) * ch,
                )
            }
            LatticeLayout::Hex { cols, rows } => {
                let cell_w = self.rect.w / (cols as f64 + 0.5).max(1.0);
                let cell_h = self.rect.h / rows.max(1) as f64;
                let offset = if row % 2 == 1 { cell_w * 0.5 } else { 0.0 };
                (
                    self.rect.x + (col as f64 + 0.5) * cell_w + offset,
                    self.rect.y + (row as f64 + 0.5) * cell_h,
                )
            }
        }
    }

    pub fn render(&self, p: &mut Painter, _theme: &PlotTheme) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (cols, rows) = self.layout.dims();
        p.clip_push(r.x, r.y, r.w, r.h);
        match self.layout {
            LatticeLayout::Square { .. } => {
                let cw = r.w / cols as f64;
                let ch = r.h / rows as f64;
                let g = self.gap.max(0.0);
                for row in 0..rows {
                    for col in 0..cols {
                        let idx = row * cols + col;
                        let v = self.values[idx];
                        let colr = if v.is_finite() {
                            self.color_for(v)
                        } else {
                            Col::transparent()
                        };
                        p.fill_rrect_solid(
                            r.x + col as f64 * cw + g * 0.5,
                            r.y + row as f64 * ch + g * 0.5,
                            (cw - g).max(0.5),
                            (ch - g).max(0.5),
                            0.0,
                            colr,
                        );
                        if self.show_edges {
                            p.stroke_rrect(
                                r.x + col as f64 * cw,
                                r.y + row as f64 * ch,
                                cw,
                                ch,
                                0.0,
                                Col::new(0.0, 0.0, 0.0, 0.12),
                                1.0,
                            );
                        }
                        if self.highlight == Some(idx) {
                            p.stroke_rrect(
                                r.x + col as f64 * cw + 1.0,
                                r.y + row as f64 * ch + 1.0,
                                (cw - 2.0).max(1.0),
                                (ch - 2.0).max(1.0),
                                1.0,
                                self.highlight_color,
                                2.0,
                            );
                        }
                    }
                }
            }
            LatticeLayout::Hex { .. } => {
                let cell_w = r.w / (cols as f64 + 0.5).max(1.0);
                let cell_h = r.h / rows.max(1) as f64;
                let rad = (cell_w.min(cell_h) * 0.46).max(0.5);
                for row in 0..rows {
                    for col in 0..cols {
                        let idx = row * cols + col;
                        let (cx, cy) = self.cell_center(col, row);
                        let colr = self.color_for(self.values[idx]);
                        // Fan of six triangles avoids intermediate polygon Vecs.
                        let mut prev = (cx + rad, cy);
                        for k in 1..=6 {
                            let a = k as f64 * std::f64::consts::FRAC_PI_3;
                            let q = (cx + rad * a.cos(), cy + rad * a.sin());
                            if self.gap <= 0.5 {
                                p.tri((cx, cy), prev, q, colr, colr, colr);
                            } else {
                                let cr = (rad - self.gap).max(0.5);
                                let p0 = (
                                    cx + cr * ((k - 1) as f64 * std::f64::consts::FRAC_PI_3).cos(),
                                    cy + cr * ((k - 1) as f64 * std::f64::consts::FRAC_PI_3).sin(),
                                );
                                let p1 = (cx + cr * a.cos(), cy + cr * a.sin());
                                p.tri((cx, cy), p0, p1, colr, colr, colr);
                            }
                            prev = q;
                            let _ = prev;
                        }
                        if self.highlight == Some(idx) {
                            p.stroke_circle(cx, cy, rad + 1.5, self.highlight_color, 2.0);
                        }
                    }
                }
            }
        }
        p.clip_pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_and_hex_lattices_render() {
        let layout = LatticeLayout::Square { cols: 4, rows: 3 };
        assert_eq!(layout.cell_count(), 12);
        let values: Vec<f64> = (0..12).map(|i| i as f64 / 11.0).collect();
        let mut view = LatticeView::new(
            Rect::new(5.0, 5.0, 200.0, 150.0),
            layout,
            values,
            (0.0, 1.0),
            ColorRamp::viridis_like(),
        );
        view.highlight = Some(5);
        let (cx, cy) = view.cell_center(2, 1);
        assert!(cx > 5.0 && cy > 5.0);
        assert_eq!(view.color_for(-1.0), view.color_for(0.0));
        let mut p = Painter::new();
        p.begin(220.0, 170.0);
        view.render(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(p.cmds.chunks(12).any(|c| c[0] == mathnx_gfx::KIND_SHAPE));
        let mut p2 = Painter::new();
        p2.begin(220.0, 170.0);
        let hex = LatticeView::new(
            Rect::new(5.0, 5.0, 200.0, 150.0),
            LatticeLayout::Hex { cols: 5, rows: 5 },
            vec![0.5; 25],
            (0.0, 1.0),
            ColorRamp::magma_like(),
        );
        hex.render(&mut p2, &PlotTheme::dark());
        p2.finish();
        assert!(p2.cmds.chunks(12).any(|c| c[0] == mathnx_gfx::KIND_POLY));
    }
}
