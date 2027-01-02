//! 2D line / scatter / bar charts rendered to a [`Painter`] paint list.
//!
//! # Example
//! ```
//! use mathnx_gfx::{c, Painter};
//! use mathnx_viz::axes::{Axes, PlotTheme, Rect};
//! use mathnx_viz::plot2d::{Plot2D, Series2D};
//!
//! let axes = Axes::new(Rect::new(40.0, 20.0, 300.0, 200.0), (0.0, 1.0), (0.0, 1.0));
//! let mut plot = Plot2D::new(axes);
//! plot.add_line(vec![(0.0, 0.0), (0.5, 0.8), (1.0, 0.2)], c(0xFFC15E), 2.0);
//! let mut p = Painter::new();
//! p.begin(380.0, 240.0);
//! plot.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::{Axes, PlotTheme};
use mathnx_gfx::{Col, Face, Painter};

/// A data series inside a [`Plot2D`].
#[derive(Clone, Debug, PartialEq)]
pub enum Series2D {
    Line {
        points: Vec<(f64, f64)>,
        color: Col,
        width: f64,
        soft_glow: bool,
    },
    Points {
        points: Vec<(f64, f64)>,
        color: Col,
        radius: f64,
    },
    Bars {
        points: Vec<(f64, f64)>,
        color: Col,
        width_px: Option<f64>,
    },
}

/// Cartesian 2D plot composed of axes plus data series.
#[derive(Clone, Debug, PartialEq)]
pub struct Plot2D {
    pub axes: Axes,
    pub series: Vec<Series2D>,
    pub title: Option<String>,
    pub theme: PlotTheme,
    pub panel: bool,
}

impl Plot2D {
    pub fn new(axes: Axes) -> Self {
        Self {
            axes,
            series: Vec::new(),
            title: None,
            theme: PlotTheme::dark(),
            panel: true,
        }
    }

    pub fn with_theme(mut self, theme: PlotTheme) -> Self {
        self.theme = theme;
        self
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        let title = title.into();
        self.title = Some(title.clone());
        self.axes.title = Some(title);
        self
    }

    pub fn add_line(&mut self, points: Vec<(f64, f64)>, color: Col, width: f64) {
        self.series.push(Series2D::Line {
            points,
            color,
            width,
            soft_glow: false,
        });
    }

    pub fn add_glow_line(&mut self, points: Vec<(f64, f64)>, color: Col, width: f64) {
        self.series.push(Series2D::Line {
            points,
            color,
            width,
            soft_glow: true,
        });
    }

    pub fn add_points(&mut self, points: Vec<(f64, f64)>, color: Col, radius: f64) {
        self.series.push(Series2D::Points {
            points,
            color,
            radius,
        });
    }

    pub fn add_bars(&mut self, points: Vec<(f64, f64)>, color: Col, width_px: Option<f64>) {
        self.series.push(Series2D::Bars {
            points,
            color,
            width_px,
        });
    }

    pub fn clear_series(&mut self) {
        self.series.clear();
    }

    /// Paint panel, axes, series and labels.  Per-segment drawing avoids
    /// intermediate `Vec` allocations in the replay loop.
    pub fn render(&self, p: &mut Painter, theme: &PlotTheme) {
        let th = if self.theme == PlotTheme::default() {
            *theme
        } else {
            self.theme
        };
        let r = self.axes.rect;
        if self.panel {
            p.fill_rrect_grad(
                r.x - 48.0,
                r.y - 28.0,
                r.w + 62.0,
                r.h + 64.0,
                th.border_radius,
                th.panel,
                th.background,
            );
        }
        self.axes.draw(p, &th);
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        p.clip_push(r.x, r.y, r.w, r.h);
        for series in &self.series {
            match series {
                Series2D::Line {
                    points,
                    color,
                    width,
                    soft_glow,
                } => {
                    for seg in points.windows(2) {
                        let (x0, y0) = self.axes.map(seg[0].0, seg[0].1);
                        let (x1, y1) = self.axes.map(seg[1].0, seg[1].1);
                        if *soft_glow {
                            p.soft_line(x0, y0, x1, y1, color.with_a(0.16), width * 4.5);
                        }
                        p.line(x0, y0, x1, y1, *color, *width);
                    }
                    if let Some(last) = points.last() {
                        let (lx, ly) = self.axes.map(last.0, last.1);
                        p.fill_circle(lx, ly, (width * 1.25).max(2.2), color.lighten(0.2));
                    }
                }
                Series2D::Points {
                    points,
                    color,
                    radius,
                } => {
                    for &(x, y) in points {
                        let (px, py) = self.axes.map(x, y);
                        p.fill_circle(px, py, *radius, *color);
                    }
                }
                Series2D::Bars {
                    points,
                    color,
                    width_px,
                } => {
                    let base_y = if self.axes.y_range.0 <= 0.0 && self.axes.y_range.1 >= 0.0 {
                        self.axes.y_to_px(0.0)
                    } else {
                        self.axes.y_to_px(self.axes.y_range.0)
                    };
                    let n = points.len().max(1) as f64;
                    let bw = width_px.unwrap_or_else(|| (r.w / n * 0.62).max(2.0));
                    for &(x, y) in points {
                        let cx = self.axes.x_to_px(x);
                        let py = self.axes.y_to_px(y);
                        let top = py.min(base_y);
                        let h = (py - base_y).abs().max(1.0);
                        p.fill_rrect_solid(cx - bw * 0.5, top, bw, h, 2.0, *color);
                    }
                }
            }
        }
        p.clip_pop();
        if let Some(title) = &self.title {
            p.text_tracked(
                title,
                r.x,
                r.y - 12.0,
                Face::MonoMed,
                th.font_size + 2.0,
                th.text,
                "left",
                0.6,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::axes::Rect;
    use mathnx_gfx::c;

    #[test]
    fn plot_renders_all_series_kinds_with_clip() {
        let axes = Axes::new(
            Rect::new(30.0, 20.0, 200.0, 150.0),
            (0.0, 10.0),
            (-1.0, 1.0),
        );
        let mut plot = Plot2D::new(axes).with_title("signals");
        plot.add_line(vec![(0.0, 0.0), (5.0, 0.9), (10.0, -0.4)], c(0x62E3C4), 2.0);
        plot.add_glow_line(vec![(0.0, -0.5), (10.0, 0.5)], c(0xFF7A62), 1.5);
        plot.add_points(vec![(2.0, 0.2), (7.0, -0.3)], c(0xFFC15E), 3.0);
        plot.add_bars(vec![(3.0, 0.5), (6.0, -0.2)], c(0x7AA7FF), Some(8.0));
        let mut p = Painter::new();
        p.begin(280.0, 220.0);
        plot.render(&mut p, &PlotTheme::dark());
        p.finish();
        let cmds: Vec<&[i32]> = p.cmds.chunks(12).collect();
        assert!(cmds.iter().any(|c| c[0] == mathnx_gfx::KIND_LINE));
        assert!(cmds.iter().any(|c| c[0] == mathnx_gfx::KIND_SHAPE));
        assert!(cmds.iter().any(|c| c[0] == mathnx_gfx::KIND_TEXT));
        // Clipping commands carry the plot rect.
        assert!(cmds
            .iter()
            .any(|c| c[4] == 30 && c[5] == 20 && c[6] == 200 && c[7] == 150));
        // Glow line emits soft line with soft flag (f[5] == 1.0).
        assert!(p.data.chunks(12).any(|seg| seg[5] == 1.0));
        plot.clear_series();
        assert!(plot.series.is_empty());
        let mut p2 = Painter::new();
        p2.begin(280.0, 220.0);
        plot.with_theme(PlotTheme::light())
            .render(&mut p2, &PlotTheme::dark());
        p2.finish();
        assert!(!p2.cmds.is_empty());
    }
}
