//! Scalar heatmap view with palette colouring and optional colour bar.
//!
//! # Example
//! ```
//! use mathnx_gfx::{palette::ColorRamp, Painter};
//! use mathnx_viz::axes::{PlotTheme, Rect};
//! use mathnx_viz::heatmap::HeatmapView;
//!
//! let h = HeatmapView::new(Rect::new(10.0, 10.0, 200.0, 120.0), 3, 2, vec![0.0, 0.5, 1.0, 0.2, 0.8, 0.4], (0.0, 1.0), ColorRamp::viridis_like());
//! let mut p = Painter::new();
//! p.begin(260.0, 160.0);
//! h.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::{PlotTheme, Rect};
use mathnx_gfx::field_texture::FieldTexture;
use mathnx_gfx::palette::ColorRamp;
use mathnx_gfx::{Col, Face, Painter};

/// Rasterized scalar heatmap backed by a dense row-major value grid.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatmapView {
    pub rect: Rect,
    pub width: usize,
    pub height: usize,
    pub values: Vec<f64>,
    pub value_range: (f64, f64),
    pub ramp: ColorRamp,
    pub show_colorbar: bool,
    pub title: Option<String>,
    pub background: Option<Col>,
}

impl HeatmapView {
    pub fn new(
        rect: Rect,
        width: usize,
        height: usize,
        values: Vec<f64>,
        value_range: (f64, f64),
        ramp: ColorRamp,
    ) -> Self {
        assert!(width > 0 && height > 0);
        assert_eq!(values.len(), width * height, "heatmap value count mismatch");
        let (lo, hi) = if value_range.1 > value_range.0 {
            value_range
        } else {
            (value_range.0, value_range.0 + 1.0)
        };
        Self {
            rect,
            width,
            height,
            values,
            value_range: (lo, hi),
            ramp,
            show_colorbar: true,
            title: None,
            background: None,
        }
    }

    /// Build a view from an R8/RGBA field texture using the red channel.
    pub fn from_field_r8(
        rect: Rect,
        texture: &FieldTexture,
        value_range: (f64, f64),
        ramp: ColorRamp,
    ) -> Self {
        let mut values = Vec::with_capacity(texture.width * texture.height);
        for y in 0..texture.height {
            for x in 0..texture.width {
                let v = texture.sample_r8(
                    x as f64 / texture.width.max(1) as f64,
                    y as f64 / texture.height.max(1) as f64,
                );
                values.push(v);
            }
        }
        Self::new(
            rect,
            texture.width,
            texture.height,
            values,
            value_range,
            ramp,
        )
    }

    #[inline]
    pub fn normalize(&self, value: f64) -> f32 {
        let (lo, hi) = self.value_range;
        ((value - lo) / (hi - lo).max(1e-15)).clamp(0.0, 1.0) as f32
    }

    #[inline]
    pub fn color_for(&self, value: f64) -> Col {
        self.ramp.sample(self.normalize(value))
    }

    #[inline]
    pub fn value_at(&self, x: usize, y: usize) -> Option<f64> {
        if x < self.width && y < self.height {
            Some(self.values[y * self.width + x])
        } else {
            None
        }
    }

    pub fn min_max(&self) -> (f64, f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &v in &self.values {
            if v.is_finite() {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        if !lo.is_finite() {
            (0.0, 1.0)
        } else {
            (lo, hi)
        }
    }

    /// Render heatmap cells, border and optional colour bar.
    pub fn render(&self, p: &mut Painter, theme: &PlotTheme) {
        let r = self.rect;
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        if let Some(bg) = self.background {
            p.fill_rrect_solid(r.x, r.y, r.w, r.h, 0.0, bg);
        }
        let cw = r.w / self.width as f64;
        let ch = r.h / self.height as f64;
        p.clip_push(r.x, r.y, r.w, r.h);
        for y in 0..self.height {
            let py = r.y + y as f64 * ch;
            for x in 0..self.width {
                let v = self.values[y * self.width + x];
                let col = if v.is_finite() {
                    self.color_for(v)
                } else {
                    Col::transparent()
                };
                p.fill_rrect_solid(r.x + x as f64 * cw, py, cw + 0.35, ch + 0.35, 0.0, col);
            }
        }
        p.clip_pop();
        p.stroke_rrect(r.x, r.y, r.w, r.h, 0.0, theme.axis, 1.0);
        if let Some(title) = &self.title {
            p.text_tracked(
                title,
                r.x,
                r.y - 10.0,
                Face::MonoMed,
                theme.font_size + 2.0,
                theme.text,
                "left",
                0.5,
            );
        }
        if self.show_colorbar {
            let bar_x = r.right() + 12.0;
            let bar_w = 9.0;
            let steps = 48usize;
            for i in 0..steps {
                let t = i as f32 / (steps - 1) as f32;
                let y = r.bottom() - (i + 1) as f64 * r.h / steps as f64;
                let col = self.ramp.sample(t);
                p.fill_rrect_solid(bar_x, y, bar_w, r.h / steps as f64 + 0.5, 0.0, col);
            }
            p.stroke_rrect(bar_x, r.y, bar_w, r.h, 0.0, theme.axis, 1.0);
            p.text(
                &format!("{:.2}", self.value_range.1),
                bar_x + bar_w + 5.0,
                r.y + 4.0,
                Face::Mono,
                theme.font_size,
                theme.muted,
                "left",
            );
            p.text(
                &format!("{:.2}", self.value_range.0),
                bar_x + bar_w + 5.0,
                r.bottom() + 3.0,
                Face::Mono,
                theme.font_size,
                theme.muted,
                "left",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathnx_gfx::c;

    #[test]
    fn heatmap_colors_and_render() {
        let values = vec![0.0, 0.5, 1.0, 0.25, 0.75, 0.5];
        let view = HeatmapView::new(
            Rect::new(10.0, 10.0, 180.0, 120.0),
            3,
            2,
            values,
            (0.0, 1.0),
            ColorRamp::viridis_like(),
        );
        assert_eq!(view.value_at(2, 1), Some(0.5));
        assert_eq!(view.value_at(3, 0), None);
        assert_eq!(view.min_max(), (0.0, 1.0));
        let lo = view.color_for(0.0);
        let hi = view.color_for(1.0);
        assert!((lo.r - 0.267).abs() < 1e-4);
        assert!((hi.r - 0.993).abs() < 1e-4);
        assert_eq!(view.normalize(-1.0), 0.0);
        assert_eq!(view.normalize(2.0), 1.0);
        let mut p = Painter::new();
        p.begin(260.0, 160.0);
        view.render(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(p
            .cmds
            .chunks(12)
            .any(|cmd| cmd[0] == mathnx_gfx::KIND_SHAPE));
        let mut view2 = view.clone();
        view2.show_colorbar = false;
        view2.background = Some(c(0x000000));
        view2.title = Some("field".into());
        let mut p2 = Painter::new();
        p2.begin(260.0, 160.0);
        view2.render(&mut p2, &PlotTheme::light());
        p2.finish();
        assert!(!p2.cmds.is_empty());

        let tex = FieldTexture::new_r8(2, 2, &[0, 128, 255, 64]).unwrap();
        let from_field = HeatmapView::from_field_r8(
            Rect::new(0.0, 0.0, 50.0, 50.0),
            &tex,
            (0.0, 1.0),
            ColorRamp::default(),
        );
        assert_eq!(from_field.width, 2);
        assert!(from_field.values.iter().all(|v| v.is_finite()));
    }
}
