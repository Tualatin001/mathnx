//! Axes, ticks and plot theme shared by 2D visualization widgets.
//!
//! # Example
//! ```
//! use mathnx_gfx::{c, Painter};
//! use mathnx_viz::axes::{Axes, PlotTheme, Rect};
//!
//! let axes = Axes::new(Rect::new(20.0, 10.0, 300.0, 200.0), (-1.0, 1.0), (-1.0, 1.0));
//! assert!((axes.x_to_px(0.0) - 170.0).abs() < 1e-9);
//! let mut p = Painter::new();
//! p.begin(340.0, 220.0);
//! axes.draw(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use mathnx_gfx::{c, ca, Col, Face, Painter};

/// Axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    #[inline]
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    #[inline]
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    #[inline]
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    #[inline]
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.right() && py >= self.y && py <= self.bottom()
    }
    #[inline]
    pub fn inset(&self, pad: f64) -> Self {
        Self {
            x: self.x + pad,
            y: self.y + pad,
            w: (self.w - 2.0 * pad).max(0.0),
            h: (self.h - 2.0 * pad).max(0.0),
        }
    }
}

/// Theme colours for axes, plots and views.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotTheme {
    pub background: Col,
    pub panel: Col,
    pub grid: Col,
    pub axis: Col,
    pub text: Col,
    pub muted: Col,
    pub accent: Col,
    pub border_radius: f64,
    pub font_size: f64,
}

impl PlotTheme {
    pub fn dark() -> Self {
        Self {
            background: c(0x0C1418),
            panel: c(0x111C22),
            grid: ca(0xCDE4DD, 0.08),
            axis: ca(0xCDE4DD, 0.35),
            text: c(0xF4EFE4),
            muted: ca(0xC5D8D0, 0.58),
            accent: c(0x62E3C4),
            border_radius: 12.0,
            font_size: 10.0,
        }
    }
    pub fn light() -> Self {
        Self {
            background: c(0xF7F4EE),
            panel: c(0xFFFDF9),
            grid: ca(0x1A2521, 0.08),
            axis: ca(0x1A2521, 0.35),
            text: c(0x1A2521),
            muted: ca(0x46554F, 0.62),
            accent: c(0x3B63F6),
            border_radius: 12.0,
            font_size: 10.0,
        }
    }
}

impl Default for PlotTheme {
    fn default() -> Self {
        Self::dark()
    }
}

/// Compute a human-friendly tick step near `raw`.
pub fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 || !raw.is_finite() {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let frac = raw / 10f64.powf(exp);
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * 10f64.powf(exp)
}

/// Tick values spanning `[min, max]` with a nice step near `target_count`.
pub fn nice_ticks(min: f64, max: f64, target_count: usize) -> Vec<f64> {
    let span = max - min;
    if !span.is_finite() || span <= 1e-15 {
        return vec![min];
    }
    let count = target_count.max(1);
    let step = nice_step(span / count as f64);
    let start = (min / step).ceil() * step;
    let mut out = Vec::new();
    let mut v = start;
    let mut guard = 0;
    while v <= max + step * 1e-6 && guard < 512 {
        out.push(if v.abs() < step * 1e-9 { 0.0 } else { v });
        v += step;
        guard += 1;
    }
    if out.is_empty() {
        out.push(min);
    }
    out
}

/// Number of decimals suitable for tick labels with step `step`.
pub fn tick_decimals(step: f64) -> usize {
    if step >= 1.0 {
        0
    } else {
        (-(step.log10().floor())).clamp(0.0, 6.0) as usize
    }
}

/// Format a tick value without trailing zeroes.
pub fn format_tick(value: f64, step: f64) -> String {
    if !value.is_finite() {
        return "—".into();
    }
    let decimals = tick_decimals(step.abs());
    let s = format!("{:.*}", decimals, value);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

/// 2D plot axes with data→pixel mapping, nice ticks and grid rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct Axes {
    pub rect: Rect,
    pub x_range: (f64, f64),
    pub y_range: (f64, f64),
    pub x_ticks: usize,
    pub y_ticks: usize,
    pub show_grid: bool,
    pub show_labels: bool,
    pub title: Option<String>,
    pub x_label: Option<String>,
    pub y_label: Option<String>,
}

impl Axes {
    pub fn new(rect: Rect, x_range: (f64, f64), y_range: (f64, f64)) -> Self {
        let xr = normalize_range(x_range);
        let yr = normalize_range(y_range);
        Self {
            rect,
            x_range: xr,
            y_range: yr,
            x_ticks: 6,
            y_ticks: 5,
            show_grid: true,
            show_labels: true,
            title: None,
            x_label: None,
            y_label: None,
        }
    }

    pub fn with_ticks(mut self, x_ticks: usize, y_ticks: usize) -> Self {
        self.x_ticks = x_ticks.max(1);
        self.y_ticks = y_ticks.max(1);
        self
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[inline]
    pub fn x_to_px(&self, x: f64) -> f64 {
        let (a, b) = self.x_range;
        self.rect.x + (x - a) / (b - a).max(1e-15) * self.rect.w
    }

    #[inline]
    pub fn y_to_px(&self, y: f64) -> f64 {
        let (a, b) = self.y_range;
        self.rect.y + (1.0 - (y - a) / (b - a).max(1e-15)) * self.rect.h
    }

    #[inline]
    pub fn map(&self, x: f64, y: f64) -> (f64, f64) {
        (self.x_to_px(x), self.y_to_px(y))
    }

    #[inline]
    pub fn x_from_px(&self, px: f64) -> f64 {
        let (a, b) = self.x_range;
        a + (px - self.rect.x) / self.rect.w.max(1e-15) * (b - a)
    }

    #[inline]
    pub fn y_from_px(&self, py: f64) -> f64 {
        let (a, b) = self.y_range;
        a + (1.0 - (py - self.rect.y) / self.rect.h.max(1e-15)) * (b - a)
    }

    pub fn x_tick_values(&self) -> Vec<f64> {
        nice_ticks(self.x_range.0, self.x_range.1, self.x_ticks)
    }

    pub fn y_tick_values(&self) -> Vec<f64> {
        nice_ticks(self.y_range.0, self.y_range.1, self.y_ticks)
    }

    /// Draw axes frame, grid and tick labels into `p`.
    pub fn draw(&self, p: &mut Painter, theme: &PlotTheme) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let xt = self.x_tick_values();
        let yt = self.y_tick_values();
        let xstep = if xt.len() >= 2 {
            (xt[1] - xt[0]).abs()
        } else {
            1.0
        };
        let ystep = if yt.len() >= 2 {
            (yt[1] - yt[0]).abs()
        } else {
            1.0
        };
        if self.show_grid {
            for &v in &xt {
                let x = self.x_to_px(v);
                p.line(x, r.y, x, r.bottom(), theme.grid, 1.0);
            }
            for &v in &yt {
                let y = self.y_to_px(v);
                p.line(r.x, y, r.right(), y, theme.grid, 1.0);
            }
        }
        // Zero axes highlighted when in range.
        if self.x_range.0 <= 0.0 && self.x_range.1 >= 0.0 {
            let x = self.x_to_px(0.0);
            p.line(x, r.y, x, r.bottom(), theme.axis, 1.2);
        }
        if self.y_range.0 <= 0.0 && self.y_range.1 >= 0.0 {
            let y = self.y_to_px(0.0);
            p.line(r.x, y, r.right(), y, theme.axis, 1.2);
        }
        p.stroke_rrect(r.x, r.y, r.w, r.h, 0.0, theme.axis, 1.0);
        if self.show_labels {
            let fs = theme.font_size;
            if let Some(title) = &self.title {
                p.text_tracked(
                    title,
                    r.x + r.w * 0.5,
                    r.y - 12.0,
                    Face::MonoMed,
                    fs + 2.0,
                    theme.text,
                    "center",
                    0.6,
                );
            }
            for &v in &xt {
                let x = self.x_to_px(v);
                p.text(
                    &format_tick(v, xstep),
                    x,
                    r.bottom() + 14.0,
                    Face::Mono,
                    fs,
                    theme.muted,
                    "center",
                );
            }
            for &v in &yt {
                let y = self.y_to_px(v);
                p.text(
                    &format_tick(v, ystep),
                    r.x - 7.0,
                    y + 3.0,
                    Face::Mono,
                    fs,
                    theme.muted,
                    "right",
                );
            }
            if let Some(label) = &self.x_label {
                p.text(
                    label,
                    r.x + r.w * 0.5,
                    r.bottom() + 28.0,
                    Face::Mono,
                    fs,
                    theme.muted,
                    "center",
                );
            }
            if let Some(label) = &self.y_label {
                p.text_rot(
                    label,
                    r.x - 34.0,
                    r.y + r.h * 0.5,
                    Face::Mono,
                    fs,
                    theme.muted,
                    "center",
                    0.0,
                    -std::f64::consts::FRAC_PI_2,
                );
            }
        }
    }
}

fn normalize_range((a, b): (f64, f64)) -> (f64, f64) {
    if b > a {
        (a, b)
    } else if a > b {
        (b, a)
    } else {
        (a - 1.0, a + 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_and_ticks() {
        let axes = Axes::new(Rect::new(10.0, 20.0, 100.0, 200.0), (-2.0, 2.0), (0.0, 4.0));
        assert!((axes.x_to_px(-2.0) - 10.0).abs() < 1e-9);
        assert!((axes.x_to_px(2.0) - 110.0).abs() < 1e-9);
        assert!((axes.y_to_px(0.0) - 220.0).abs() < 1e-9);
        assert!((axes.y_to_px(4.0) - 20.0).abs() < 1e-9);
        let (px, py) = axes.map(1.0, 2.0);
        assert!((axes.x_from_px(px) - 1.0).abs() < 1e-9);
        assert!((axes.y_from_px(py) - 2.0).abs() < 1e-9);
        assert_eq!(nice_step(0.03), 0.05);
        let ticks = nice_ticks(-1.0, 1.0, 4);
        assert!(ticks.len() >= 3 && ticks.contains(&0.0));
        assert_eq!(format_tick(1.500, 0.1), "1.5");
        assert_eq!(tick_decimals(0.01), 2);
    }

    #[test]
    fn draw_emits_paint_commands() {
        let axes = Axes::new(
            Rect::new(40.0, 20.0, 260.0, 180.0),
            (-1.0, 1.0),
            (0.0, 10.0),
        )
        .with_title("test")
        .with_ticks(4, 5);
        let mut p = Painter::new();
        p.begin(320.0, 240.0);
        axes.draw(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(!p.cmds.is_empty());
        assert!(p.cmds.chunks(12).any(|c| c[0] == mathnx_gfx::KIND_TEXT));
        assert!(p.cmds.chunks(12).any(|c| c[0] == mathnx_gfx::KIND_LINE));
        let mut p2 = Painter::new();
        p2.begin(320.0, 240.0);
        axes.draw(&mut p2, &PlotTheme::light());
        p2.finish();
        assert!(!p2.cmds.is_empty());
    }
}
