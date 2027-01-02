//! Phase-portrait view: sampled direction field, nullcline-style arrows and
//! trajectories over 2D axes.
//!
//! # Example
//! ```
//! use mathnx_gfx::{c, Painter};
//! use mathnx_viz::axes::{Axes, PlotTheme, Rect};
//! use mathnx_viz::phase::PhasePortrait;
//!
//! let axes = Axes::new(Rect::new(20.0, 20.0, 200.0, 200.0), (-2.0, 2.0), (-2.0, 2.0));
//! let mut phase = PhasePortrait::new(axes);
//! // Harmonic oscillator: dx = y, dy = -x
//! phase.sample_field(14, 14, |x, y| (y, -x));
//! phase.add_trajectory(vec![(1.0, 0.0), (0.5, 0.8), (-0.5, 0.8), (-1.0, 0.0)]);
//! let mut p = Painter::new();
//! p.begin(240.0, 240.0);
//! phase.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::{Axes, PlotTheme};
use mathnx_gfx::{Col, Painter};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseArrow {
    pub origin: (f64, f64),
    pub vector: (f64, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseTrajectory {
    pub points: Vec<(f64, f64)>,
    pub color: Col,
    pub width: f64,
    pub arrow: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PhasePortrait {
    pub axes: Axes,
    pub arrows: Vec<PhaseArrow>,
    pub trajectories: Vec<PhaseTrajectory>,
    pub arrow_color: Col,
    pub arrow_scale: f64,
    pub show_arrows: bool,
    pub background: Option<Col>,
}

impl PhasePortrait {
    pub fn new(axes: Axes) -> Self {
        Self {
            axes,
            arrows: Vec::new(),
            trajectories: Vec::new(),
            arrow_color: Col::new(0.72, 0.82, 0.78, 0.45),
            arrow_scale: 0.42,
            show_arrows: true,
            background: None,
        }
    }

    /// Sample `f(x, y) -> (dx, dy)` on an `nx × ny` grid inside the axes range.
    pub fn sample_field<F>(&mut self, nx: usize, ny: usize, mut f: F)
    where
        F: FnMut(f64, f64) -> (f64, f64),
    {
        self.arrows.clear();
        let nx = nx.max(1);
        let ny = ny.max(1);
        let (x0, x1) = self.axes.x_range;
        let (y0, y1) = self.axes.y_range;
        for iy in 0..ny {
            let fy = if ny == 1 {
                0.5
            } else {
                iy as f64 / (ny - 1) as f64
            };
            let y = y0 + fy * (y1 - y0);
            for ix in 0..nx {
                let fx = if nx == 1 {
                    0.5
                } else {
                    ix as f64 / (nx - 1) as f64
                };
                let x = x0 + fx * (x1 - x0);
                let v = f(x, y);
                if v.0.is_finite() && v.1.is_finite() {
                    self.arrows.push(PhaseArrow {
                        origin: (x, y),
                        vector: v,
                    });
                }
            }
        }
    }

    pub fn add_trajectory(&mut self, points: Vec<(f64, f64)>) {
        self.trajectories.push(PhaseTrajectory {
            points,
            color: self.axes_color(),
            width: 1.8,
            arrow: false,
        });
    }

    pub fn add_styled_trajectory(
        &mut self,
        points: Vec<(f64, f64)>,
        color: Col,
        width: f64,
        arrow: bool,
    ) {
        self.trajectories.push(PhaseTrajectory {
            points,
            color,
            width,
            arrow,
        });
    }

    fn axes_color(&self) -> Col {
        Col::from_hex_str("#FFC15E")
    }

    pub fn clear(&mut self) {
        self.arrows.clear();
        self.trajectories.clear();
    }

    pub fn render(&self, p: &mut Painter, theme: &PlotTheme) {
        let r = self.axes.rect;
        if let Some(bg) = self.background {
            p.fill_rrect_solid(
                r.x - 46.0,
                r.y - 26.0,
                r.w + 60.0,
                r.h + 60.0,
                theme.border_radius,
                bg,
            );
        }
        self.axes.draw(p, theme);
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        p.clip_push(r.x, r.y, r.w, r.h);
        if self.show_arrows {
            let cw = r.w / (self.axes.x_ticks.max(1) as f64 + 5.0);
            let ch = r.h / (self.axes.y_ticks.max(1) as f64 + 4.0);
            let base_len = cw.min(ch) * self.arrow_scale * 2.0;
            for a in &self.arrows {
                let mag = (a.vector.0 * a.vector.0 + a.vector.1 * a.vector.1).sqrt();
                if !mag.is_finite() || mag < 1e-12 {
                    continue;
                }
                let (ox, oy) = self.axes.map(a.origin.0, a.origin.1);
                // Normalize in world space then map direction to pixels.
                let ux = a.vector.0 / mag;
                let uy = a.vector.1 / mag;
                let len = base_len * ((mag / (mag + 1.0)).sqrt().min(1.0));
                let ex = ox + ux * len;
                let ey = oy - uy * len;
                p.line(
                    ox - ux * len * 0.45,
                    oy + uy * len * 0.45,
                    ex,
                    ey,
                    self.arrow_color,
                    1.0,
                );
                let head = 3.0_f64.max(len * 0.22);
                let ax = ex - ux * head - uy * head * 0.5;
                let ay = ey + uy * head - ux * head * 0.5;
                let bx = ex - ux * head + uy * head * 0.5;
                let by = ey + uy * head + ux * head * 0.5;
                p.line(ex, ey, ax, ay, self.arrow_color, 1.0);
                p.line(ex, ey, bx, by, self.arrow_color, 1.0);
            }
        }
        for tr in &self.trajectories {
            for seg in tr.points.windows(2) {
                let (x0, y0) = self.axes.map(seg[0].0, seg[0].1);
                let (x1, y1) = self.axes.map(seg[1].0, seg[1].1);
                p.line(x0, y0, x1, y1, tr.color, tr.width);
            }
            if tr.arrow {
                if let (Some(&a), Some(&b)) = (
                    tr.points.get(tr.points.len().saturating_sub(2)),
                    tr.points.last(),
                ) {
                    if tr.points.len() >= 2 {
                        let (ax, ay) = self.axes.map(a.0, a.1);
                        let (bx, by) = self.axes.map(b.0, b.1);
                        p.arrow(ax, ay, bx, by, tr.color, tr.width, 8.0);
                    }
                }
            }
            if let Some(&last) = tr.points.last() {
                let (hx, hy) = self.axes.map(last.0, last.1);
                p.fill_circle(hx, hy, (tr.width * 1.4).max(2.0), tr.color.lighten(0.15));
            }
        }
        p.clip_pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::axes::Rect;
    use mathnx_gfx::c;

    #[test]
    fn phase_portrait_samples_and_renders() {
        let axes = Axes::new(
            Rect::new(30.0, 20.0, 200.0, 180.0),
            (-2.0, 2.0),
            (-2.0, 2.0),
        );
        let mut phase = PhasePortrait::new(axes);
        phase.background = Some(c(0x0C1418));
        phase.sample_field(11, 9, |x, y| (y, -x));
        assert_eq!(phase.arrows.len(), 99);
        phase.add_trajectory(vec![(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]);
        phase.add_styled_trajectory(
            vec![(0.0, 0.0), (0.5, 0.5), (1.0, 0.2)],
            c(0x62E3C4),
            2.0,
            true,
        );
        let mut p = Painter::new();
        p.begin(280.0, 240.0);
        phase.render(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_LINE));
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_POLY));
        phase.clear();
        assert!(phase.arrows.is_empty() && phase.trajectories.is_empty());
    }
}
