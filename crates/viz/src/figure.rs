//! Shared pure-Rust SVG figure helpers (palette, primitives, text, Plot).
//! Moved from the Polymath scene helpers so every visualization crate can use
//! the same figure primitives without duplicating SVG string builders.

use crate::tex_html::escape_html;

pub const C_BG: &str = "#0C1418";
pub const C_INK: &str = "#F4EFE4";
pub const C_INK2: &str = "#B7C5C0";
pub const C_MUTED: &str = "#7E918B";
pub const C_WARM: &str = "#FF8A65";
pub const C_GREEN: &str = "#4ADE9C";
pub const C_BLUE: &str = "#5CC8F5";
pub const C_VIOLET: &str = "#A78BFA";
pub const C_GOLD: &str = "#F2C14E";
pub const C_ROSE: &str = "#F472B6";
pub const C_GRID: &str = "rgba(205,228,221,.07)";
pub const C_GRID_STRONG: &str = "rgba(205,228,221,.14)";
pub const C_LINE: &str = "rgba(205,228,221,.22)";

pub fn esc(s: &str) -> String {
    escape_html(s)
}

pub fn num(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let mut s = format!("{:.2}", v);
    while s.contains('.') && s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s == "-0" {
        s = "0".into();
    }
    s
}

pub fn with_alpha(hex: &str, alpha: f64) -> String {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return format!("rgba({r}, {g}, {b}, {alpha})");
        }
    }
    format!("rgba(242, 193, 78, {alpha})")
}

pub fn svg_wrap(w: f64, h: f64, label: &str, inner: &str) -> String {
    format!(
        "<svg class=\"sim-svg\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"{}\" xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"{}\" height=\"{}\" fill=\"{C_BG}\"/>{inner}</svg>",
        num(w), num(h), esc(label), num(w), num(h)
    )
}

pub fn line(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    stroke: &str,
    lw: f64,
    dash: Option<&str>,
) -> String {
    let dash_attr = dash
        .map(|d| format!(" stroke-dasharray=\"{d}\""))
        .unwrap_or_default();
    format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"round\"{dash_attr}/>",
        num(x1), num(y1), num(x2), num(y2), stroke, num(lw)
    )
}

pub fn circle(cx: f64, cy: f64, r: f64, fill: &str, stroke: &str, sw: f64) -> String {
    if stroke.is_empty() {
        format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
            num(cx),
            num(cy),
            num(r),
            fill
        )
    } else {
        format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>",
            num(cx),
            num(cy),
            num(r),
            fill,
            stroke,
            num(sw)
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rect(x: f64, y: f64, w: f64, h: f64, fill: &str, stroke: &str, sw: f64, rx: f64) -> String {
    let stroke_attr = if stroke.is_empty() {
        String::new()
    } else {
        format!(" stroke=\"{stroke}\" stroke-width=\"{}\"", num(sw))
    };
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\"{stroke_attr}/>",
        num(x),
        num(y),
        num(w.max(0.0)),
        num(h.max(0.0)),
        num(rx),
        fill
    )
}

#[allow(clippy::too_many_arguments)]
pub fn svg_text(
    x: f64,
    y: f64,
    txt: &str,
    color: &str,
    size: f64,
    anchor: &str,
    weight: u32,
    family: &str,
) -> String {
    format!(
        "<text x=\"{}\" y=\"{}\" fill=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-family=\"{}\" text-anchor=\"{}\" dominant-baseline=\"middle\">{}</text>",
        num(x), num(y), color, num(size), weight, family, anchor, esc(txt)
    )
}

pub fn label(x: f64, y: f64, txt: &str, color: &str, size: f64, anchor: &str) -> String {
    svg_text(
        x,
        y,
        txt,
        color,
        size,
        anchor,
        600,
        "JetBrains Mono, monospace",
    )
}

pub fn label_w(
    x: f64,
    y: f64,
    txt: &str,
    color: &str,
    size: f64,
    anchor: &str,
    weight: u32,
) -> String {
    svg_text(
        x,
        y,
        txt,
        color,
        size,
        anchor,
        weight,
        "JetBrains Mono, monospace",
    )
}

pub fn polyline(points: &[(f64, f64)], stroke: &str, lw: f64, dash: Option<&str>) -> String {
    if points.is_empty() {
        return String::new();
    }
    let pts: String = points
        .iter()
        .map(|(x, y)| format!("{},{}", num(*x), num(*y)))
        .collect::<Vec<_>>()
        .join(" ");
    let dash_attr = dash
        .map(|d| format!(" stroke-dasharray=\"{d}\""))
        .unwrap_or_default();
    format!(
        "<polyline points=\"{pts}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash_attr}/>",
        num(lw)
    )
}

pub fn polygon(points: &[(f64, f64)], fill: &str, stroke: &str, lw: f64) -> String {
    if points.is_empty() {
        return String::new();
    }
    let pts: String = points
        .iter()
        .map(|(x, y)| format!("{},{}", num(*x), num(*y)))
        .collect::<Vec<_>>()
        .join(" ");
    let stroke_attr = if stroke.is_empty() {
        String::new()
    } else {
        format!(" stroke=\"{stroke}\" stroke-width=\"{}\"", num(lw))
    };
    format!("<polygon points=\"{pts}\" fill=\"{fill}\"{stroke_attr}/>")
}

pub struct Plot {
    pub l: f64,
    pub t: f64,
    pub w: f64,
    pub h: f64,
    pub xmin: f64,
    pub xmax: f64,
    pub ymin: f64,
    pub ymax: f64,
}

impl Plot {
    #[allow(clippy::too_many_arguments)]
    pub fn new(l: f64, t: f64, w: f64, h: f64, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Self {
        Self {
            l,
            t,
            w,
            h,
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }
    pub fn x(&self, v: f64) -> f64 {
        self.l + (v - self.xmin) / (self.xmax - self.xmin) * self.w
    }
    pub fn y(&self, v: f64) -> f64 {
        self.t + (1.0 - (v - self.ymin) / (self.ymax - self.ymin)) * self.h
    }
    pub fn grid(
        &self,
        x_ticks: usize,
        y_ticks: usize,
        x_fmt: impl Fn(f64) -> String,
        y_fmt: impl Fn(f64) -> String,
    ) -> String {
        let mut out = String::new();
        for i in 0..=x_ticks {
            let v = self.xmin + (self.xmax - self.xmin) * i as f64 / x_ticks.max(1) as f64;
            let px = self.x(v);
            out.push_str(&line(px, self.t, px, self.t + self.h, C_GRID, 1.0, None));
            let anchor = if i == 0 {
                "start"
            } else if i == x_ticks {
                "end"
            } else {
                "middle"
            };
            out.push_str(&label(
                px,
                self.t + self.h + 12.0,
                &x_fmt(v),
                C_MUTED,
                10.0,
                anchor,
            ));
        }
        for i in 0..=y_ticks {
            let v = self.ymin + (self.ymax - self.ymin) * i as f64 / y_ticks.max(1) as f64;
            let py = self.y(v);
            out.push_str(&line(self.l, py, self.l + self.w, py, C_GRID, 1.0, None));
            out.push_str(&label(self.l - 7.0, py, &y_fmt(v), C_MUTED, 10.0, "end"));
        }
        out
    }
}
