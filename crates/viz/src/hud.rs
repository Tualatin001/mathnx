//! HUD, legend and declarative control descriptors shared by native and web
//! visualization surfaces.
//!
//! Control descriptors are plain data (sliders, toggles, choices, buttons,
//! readouts, separators) rendered either by a UI toolkit or by the lightweight
//! paint-list panel in this module.
//!
//! # Example
//! ```
//! use mathnx_gfx::{c, Painter};
//! use mathnx_viz::axes::PlotTheme;
//! use mathnx_viz::hud::{ControlDescriptor, Hud, Legend, LegendItem};
//!
//! let hud = Hud::new("FIELD INSPECTOR");
//! let legend = Legend::new("signals").with_item(LegendItem::new("u", c(0xFFC15E)));
//! let slider = ControlDescriptor::slider("speed", "Speed", 0.0, 2.0, 0.05, 1.0);
//! assert_eq!(slider.clamped(3.0), 2.0);
//! assert_eq!(legend.items.len(), 1);
//! let mut p = Painter::new();
//! p.begin(320.0, 200.0);
//! hud.render(&mut p, &PlotTheme::dark());
//! p.finish();
//! assert!(!p.cmds.is_empty());
//! ```

use super::axes::PlotTheme;
use mathnx_gfx::{Col, Face, Painter};

/// Key/value HUD panel drawn as a translucent rounded card.
#[derive(Clone, Debug, PartialEq)]
pub struct Hud {
    pub title: String,
    pub rows: Vec<(String, String)>,
    pub origin: (f64, f64),
    pub width: f64,
    pub font_size: f64,
    pub accent: Col,
    pub visible: bool,
}

impl Hud {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            rows: Vec::new(),
            origin: (14.0, 14.0),
            width: 250.0,
            font_size: 9.0,
            accent: Col::from_hex_str("#9FE870"),
            visible: true,
        }
    }
    pub fn with_row(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.rows.push((key.into(), value.into()));
        self
    }
    pub fn set_value(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        if let Some(row) = self.rows.iter_mut().find(|(k, _)| k == key) {
            row.1 = value;
        } else {
            self.rows.push((key.to_string(), value));
        }
    }
    /// Height needed for the panel at the current font size.
    pub fn height(&self) -> f64 {
        let row_h = self.font_size * 1.9;
        18.0 + row_h * (self.rows.len() as f64 + 1.0) + 8.0
    }
    pub fn render(&self, p: &mut Painter, theme: &PlotTheme) {
        if !self.visible {
            return;
        }
        let (x, y) = self.origin;
        let h = self.height();
        p.fill_rrect_solid(x, y, self.width, h, 12.0, Col::new(0.02, 0.03, 0.06, 0.82));
        p.stroke_rrect(
            x,
            y,
            self.width,
            h,
            12.0,
            Col::new(0.62, 0.91, 0.44, 0.40),
            1.0,
        );
        let fs = self.font_size;
        p.text_tracked(
            &self.title,
            x + 11.0,
            y + 17.0,
            Face::MonoMed,
            fs + 0.8,
            self.accent,
            "left",
            0.45,
        );
        let row_h = fs * 1.9;
        for (i, (k, v)) in self.rows.iter().enumerate() {
            let yy = y + 17.0 + row_h * (i as f64 + 1.0);
            p.text(k, x + 11.0, yy, Face::Mono, fs - 0.8, theme.muted, "left");
            p.text(v, x + 62.0, yy, Face::Mono, fs, theme.text, "left");
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct LegendItem {
    pub label: String,
    pub color: Col,
    pub dashed: bool,
}

impl LegendItem {
    pub fn new(label: impl Into<String>, color: Col) -> Self {
        Self {
            label: label.into(),
            color,
            dashed: false,
        }
    }
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }
}

/// Compact chart/model legend with optional title.
#[derive(Clone, Debug, PartialEq)]
pub struct Legend {
    pub title: Option<String>,
    pub items: Vec<LegendItem>,
    pub swatch: f64,
    pub font_size: f64,
}

impl Legend {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            items: Vec::new(),
            swatch: 9.0,
            font_size: 9.0,
        }
    }
    pub fn without_title() -> Self {
        Self {
            title: None,
            items: Vec::new(),
            swatch: 9.0,
            font_size: 9.0,
        }
    }
    pub fn with_item(mut self, item: LegendItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn push(&mut self, item: LegendItem) {
        self.items.push(item);
    }
    pub fn height(&self) -> f64 {
        let rows = self.items.len() as f64 + if self.title.is_some() { 1.0 } else { 0.0 };
        rows * self.font_size * 1.65 + 8.0
    }
    /// Draw the legend anchored at `origin` and return its `(width, height)`.
    pub fn render(&self, p: &mut Painter, origin: (f64, f64)) -> (f64, f64) {
        let (x, y) = origin;
        let fs = self.font_size;
        let mut max_w: f64 = self
            .title
            .as_ref()
            .map(|t| p.measure_tracked(t, Face::MonoMed, fs + 0.4, 0.4))
            .unwrap_or(0.0);
        let swatch = self.swatch;
        for it in &self.items {
            let w = p.measure_tracked(&it.label, Face::Mono, fs, 0.0);
            max_w = max_w.max(swatch + 7.0 + w);
        }
        let box_w = max_w + 22.0;
        let box_h = self.height();
        p.fill_rrect_solid(x, y, box_w, box_h, 8.0, Col::new(0.06, 0.09, 0.12, 0.82));
        p.stroke_rrect(
            x,
            y,
            box_w,
            box_h,
            8.0,
            Col::new(0.8, 0.87, 0.85, 0.16),
            1.0,
        );
        let mut cy = y + 8.0 + fs * 0.8;
        if let Some(title) = &self.title {
            p.text_tracked(
                title,
                x + 10.0,
                cy,
                Face::MonoMed,
                fs + 0.4,
                Col::white(),
                "left",
                0.4,
            );
            cy += fs * 1.65;
        }
        for it in &self.items {
            let mid = cy - fs * 0.32;
            p.line(x + 10.0, mid, x + 10.0 + swatch, mid, it.color, 2.2);
            if it.dashed {
                p.fill_circle(x + 10.0, mid, 2.2, it.color);
            }
            p.text(
                &it.label,
                x + 10.0 + swatch + 7.0,
                cy,
                Face::Mono,
                fs,
                Col::new(0.92, 0.94, 0.95, 0.9),
                "left",
            );
            cy += fs * 1.65;
        }
        (box_w, box_h)
    }
}

/// Declarative UI control description (pure data, no platform dependency).
#[derive(Clone, Debug, PartialEq)]
pub enum ControlKind {
    Slider {
        min: f64,
        max: f64,
        step: f64,
    },
    Toggle {
        value: bool,
    },
    Choice {
        options: Vec<String>,
        selected: usize,
    },
    Button,
    Readout {
        value: String,
    },
    Separator,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ControlDescriptor {
    pub id: String,
    pub label: String,
    pub kind: ControlKind,
    /// Numeric value for sliders (also optional initial value for readouts).
    pub value: f64,
    pub unit: String,
    pub help: Option<String>,
    pub enabled: bool,
    pub accent: Option<Col>,
}

impl ControlDescriptor {
    pub fn slider(
        id: impl Into<String>,
        label: impl Into<String>,
        min: f64,
        max: f64,
        step: f64,
        value: f64,
    ) -> Self {
        let (lo, hi) = if max >= min { (min, max) } else { (max, min) };
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Slider {
                min: lo,
                max: hi,
                step: step.abs().max(1e-9),
            },
            value: value.clamp(lo, hi),
            unit: String::new(),
            help: None,
            enabled: true,
            accent: None,
        }
    }
    pub fn toggle(id: impl Into<String>, label: impl Into<String>, value: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Toggle { value },
            value: if value { 1.0 } else { 0.0 },
            unit: String::new(),
            help: None,
            enabled: true,
            accent: None,
        }
    }
    pub fn choice(
        id: impl Into<String>,
        label: impl Into<String>,
        options: Vec<String>,
        selected: usize,
    ) -> Self {
        let selected = if options.is_empty() {
            0
        } else {
            selected.min(options.len() - 1)
        };
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Choice { options, selected },
            value: selected as f64,
            unit: String::new(),
            help: None,
            enabled: true,
            accent: None,
        }
    }
    pub fn button(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Button,
            value: 0.0,
            unit: String::new(),
            help: None,
            enabled: true,
            accent: None,
        }
    }
    pub fn readout(
        id: impl Into<String>,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Readout {
                value: value.into(),
            },
            value: 0.0,
            unit: String::new(),
            help: None,
            enabled: true,
            accent: None,
        }
    }
    pub fn separator() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            kind: ControlKind::Separator,
            value: 0.0,
            unit: String::new(),
            help: None,
            enabled: false,
            accent: None,
        }
    }
    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }
    pub fn with_accent(mut self, color: Col) -> Self {
        self.accent = Some(color);
        self
    }

    /// Clamp an arbitrary value to this control's valid range.
    pub fn clamped(&self, value: f64) -> f64 {
        match &self.kind {
            ControlKind::Slider { min, max, .. } => value.clamp(*min, *max),
            ControlKind::Toggle { .. } => {
                if value >= 0.5 {
                    1.0
                } else {
                    0.0
                }
            }
            ControlKind::Choice { options, .. } => {
                if options.is_empty() {
                    0.0
                } else {
                    value.round().clamp(0.0, (options.len() - 1) as f64)
                }
            }
            _ => value,
        }
    }

    /// Normalized slider position in `[0, 1]` (or toggle/choice position).
    pub fn normalized(&self) -> f64 {
        match &self.kind {
            ControlKind::Slider { min, max, .. } => {
                if (max - min).abs() < 1e-15 {
                    0.0
                } else {
                    ((self.value - min) / (max - min)).clamp(0.0, 1.0)
                }
            }
            ControlKind::Toggle { value } => {
                if *value {
                    1.0
                } else {
                    0.0
                }
            }
            ControlKind::Choice { options, selected } => {
                if options.len() <= 1 {
                    0.0
                } else {
                    *selected as f64 / (options.len() - 1) as f64
                }
            }
            _ => 0.0,
        }
    }

    /// Update a slider/toggle/choice from a numeric value, returning the stored
    /// value (clamped/snapped to the slider step).
    pub fn set_value(&mut self, value: f64) -> f64 {
        match &mut self.kind {
            ControlKind::Slider { min, max, step } => {
                let v = value.clamp(*min, *max);
                let snapped = ((v - *min) / *step).round() * *step + *min;
                let final_v = snapped.clamp(*min, *max);
                self.value = final_v;
                final_v
            }
            ControlKind::Toggle { value: v } => {
                *v = value >= 0.5;
                self.value = if *v { 1.0 } else { 0.0 };
                self.value
            }
            ControlKind::Choice { options, selected } => {
                if options.is_empty() {
                    self.value = 0.0;
                    *selected = 0;
                } else {
                    let sel =
                        (value.round() as isize).clamp(0, options.len() as isize - 1) as usize;
                    *selected = sel;
                    self.value = sel as f64;
                }
                self.value
            }
            _ => value,
        }
    }

    /// Display text for readouts or current choice/toggle.
    pub fn display_value(&self) -> String {
        match &self.kind {
            ControlKind::Slider { .. } => {
                if self.unit.is_empty() {
                    format!("{:.2}", self.value)
                } else {
                    format!("{:.2} {}", self.value, self.unit)
                }
            }
            ControlKind::Toggle { value } => if *value { "ON" } else { "OFF" }.into(),
            ControlKind::Choice { options, selected } => {
                options.get(*selected).cloned().unwrap_or_default()
            }
            ControlKind::Button => self.label.clone(),
            ControlKind::Readout { value } => value.clone(),
            ControlKind::Separator => String::new(),
        }
    }
}

/// Vertical stack of declarative controls rendered into the paint list.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlPanel {
    pub title: Option<String>,
    pub controls: Vec<ControlDescriptor>,
    pub width: f64,
    pub row_height: f64,
    pub font_size: f64,
}

impl ControlPanel {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            controls: Vec::new(),
            width: 250.0,
            row_height: 34.0,
            font_size: 9.0,
        }
    }
    pub fn push(&mut self, control: ControlDescriptor) {
        self.controls.push(control);
    }
    pub fn height(&self) -> f64 {
        let header = if self.title.is_some() { 28.0 } else { 8.0 };
        header + self.controls.len() as f64 * self.row_height + 8.0
    }
    pub fn render(&self, p: &mut Painter, origin: (f64, f64), theme: &PlotTheme) {
        let (x, y) = origin;
        let h = self.height();
        p.fill_rrect_solid(x, y, self.width, h, 12.0, theme.panel);
        p.stroke_rrect(x, y, self.width, h, 12.0, theme.axis, 1.0);
        let mut cy = y + 8.0;
        if let Some(title) = &self.title {
            p.text_tracked(
                title,
                x + 12.0,
                cy + self.font_size,
                Face::MonoMed,
                self.font_size + 0.8,
                theme.text,
                "left",
                0.5,
            );
            cy += 20.0;
        }
        for c in &self.controls {
            match &c.kind {
                ControlKind::Separator => {
                    p.line(
                        x + 10.0,
                        cy + self.row_height * 0.5,
                        x + self.width - 10.0,
                        cy + self.row_height * 0.5,
                        theme.grid,
                        1.0,
                    );
                }
                ControlKind::Slider { .. } => {
                    let accent = c.accent.unwrap_or(theme.accent);
                    p.text(
                        &c.label,
                        x + 12.0,
                        cy + 12.0,
                        Face::Mono,
                        self.font_size,
                        theme.text,
                        "left",
                    );
                    p.text(
                        &c.display_value(),
                        x + self.width - 12.0,
                        cy + 12.0,
                        Face::Mono,
                        self.font_size,
                        theme.muted,
                        "right",
                    );
                    let tx = x + 12.0;
                    let tw = self.width - 24.0;
                    let ty = cy + 23.0;
                    p.fill_rrect_solid(tx, ty, tw, 3.0, 1.5, theme.grid);
                    let fill = tw * c.normalized();
                    p.fill_rrect_solid(tx, ty, fill.max(0.001), 3.0, 1.5, accent);
                    p.fill_circle(tx + fill, ty + 1.5, 4.2, accent.lighten(0.15));
                }
                _ => {
                    p.text(
                        &c.label,
                        x + 12.0,
                        cy + 19.0,
                        Face::Mono,
                        self.font_size,
                        theme.text,
                        "left",
                    );
                    let val = c.display_value();
                    if !val.is_empty() && c.label != val {
                        p.text(
                            &val,
                            x + self.width - 12.0,
                            cy + 19.0,
                            Face::Mono,
                            self.font_size,
                            theme.muted,
                            "right",
                        );
                    }
                }
            }
            cy += self.row_height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::axes::PlotTheme;
    use mathnx_gfx::c;

    #[test]
    fn hud_and_legend_render() {
        let mut hud = Hud::new("INSPECTOR").with_row("fps", "60");
        hud.set_value("fps", "59");
        hud.set_value("calls", "12");
        assert!(hud.height() > 40.0);
        hud.set_value("x", "1");
        assert_eq!(hud.rows.len(), 3);
        let legend = Legend::new("series")
            .with_item(LegendItem::new("u", c(0xFFC15E)))
            .with_item(LegendItem::new("v", c(0x62E3C4)).dashed());
        assert!(legend.height() > 20.0);
        let mut p = Painter::new();
        p.begin(400.0, 300.0);
        let (w, h) = legend.render(&mut p, (20.0, 20.0));
        assert!(w > 40.0 && h > 20.0);
        hud.render(&mut p, &PlotTheme::dark());
        p.finish();
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_TEXT));
        let mut hidden = hud.clone();
        hidden.visible = false;
        let mut p2 = Painter::new();
        p2.begin(100.0, 100.0);
        hidden.render(&mut p2, &PlotTheme::dark());
        p2.finish();
        assert!(p2.cmds.is_empty());
    }

    #[test]
    fn control_descriptors_validate_and_render() {
        let mut s = ControlDescriptor::slider("speed", "Speed", 0.0, 1.0, 0.05, 0.4).with_unit("x");
        assert_eq!(s.display_value(), "0.40 x");
        assert_eq!(s.set_value(3.0), 1.0);
        assert_eq!(s.set_value(0.124), 0.1);
        assert_eq!(s.clamped(-2.0), 0.0);
        assert!((s.normalized() - 0.1).abs() < 1e-9);

        let mut t = ControlDescriptor::toggle("live", "Live", true);
        assert_eq!(t.display_value(), "ON");
        t.set_value(0.0);
        assert_eq!(t.display_value(), "OFF");
        assert_eq!(t.normalized(), 0.0);

        let mut choice = ControlDescriptor::choice(
            "ramp",
            "Ramp",
            vec!["viridis".into(), "magma".into(), "ice".into()],
            0,
        );
        choice.set_value(2.0);
        assert_eq!(choice.display_value(), "ice");
        assert_eq!(choice.set_value(99.0), 2.0);
        assert!((choice.normalized() - 1.0).abs() < 1e-9);

        assert_eq!(
            ControlDescriptor::button("reset", "Reset").display_value(),
            "Reset"
        );
        assert_eq!(
            ControlDescriptor::readout("t", "t", "1.2 s").display_value(),
            "1.2 s"
        );
        assert!(ControlDescriptor::separator().display_value().is_empty());

        let mut panel = ControlPanel::new("CONTROLS");
        panel.push(
            ControlDescriptor::slider("a", "A", 0.0, 10.0, 1.0, 5.0).with_accent(c(0xFFC15E)),
        );
        panel.push(t);
        panel.push(choice);
        panel.push(ControlDescriptor::separator());
        panel.push(ControlDescriptor::button("b", "Run"));
        panel.push(ControlDescriptor::readout("r", "R", "42"));
        assert!(panel.height() > 100.0);
        let mut p = Painter::new();
        p.begin(400.0, 400.0);
        panel.render(&mut p, (10.0, 10.0), &PlotTheme::dark());
        p.finish();
        assert!(p
            .cmds
            .chunks(12)
            .any(|cmd| cmd[0] == mathnx_gfx::KIND_SHAPE));
        assert!(p.cmds.chunks(12).any(|cmd| cmd[0] == mathnx_gfx::KIND_TEXT));
    }
}
