//! Shared visual helpers for the MathViz Desktop EGUI application.
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

pub const BG: Color32 = Color32::from_rgb(9, 13, 23);
pub const PANEL: Color32 = Color32::from_rgb(14, 20, 34);
pub const CARD: Color32 = Color32::from_rgb(17, 25, 42);
pub const BORDER: Color32 = Color32::from_rgb(38, 52, 78);
pub const TEXT: Color32 = Color32::from_rgb(226, 232, 240);
pub const MUTED: Color32 = Color32::from_rgb(133, 150, 176);
pub const SKY: Color32 = Color32::from_rgb(125, 211, 252);
pub const TEAL: Color32 = Color32::from_rgb(45, 212, 191);
pub const ORANGE: Color32 = Color32::from_rgb(251, 146, 60);
pub const PINK: Color32 = Color32::from_rgb(244, 114, 182);
pub const GOLD: Color32 = Color32::from_rgb(250, 204, 21);
pub const PURPLE: Color32 = Color32::from_rgb(167, 139, 250);

pub fn c(hex: u32) -> Color32 {
    Color32::from_rgb(((hex >> 16) & 255) as u8, ((hex >> 8) & 255) as u8, (hex & 255) as u8)
}
pub fn ca(hex: u32, a: u8) -> Color32 {
    let col = c(hex);
    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), a)
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(9.0)
        .inner_margin(10.0)
        .show(ui, add)
        .inner
}

pub fn panel_card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(PANEL)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(9.0)
        .inner_margin(10.0)
        .show(ui, add)
        .inner
}

pub fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(egui::RichText::new(text.to_uppercase()).size(10.5).strong().color(MUTED));
    ui.add_space(1.0);
}

pub fn app_header(ui: &mut Ui, title: &str, subtitle: &str, accent: Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).size(23.0).strong().color(TEXT));
        ui.add_space(6.0);
        ui.label(egui::RichText::new(subtitle).size(12.0).color(accent));
    });
    ui.add_space(2.0);
}

/// Allocate a canvas of `size` and return its response and painter.
pub fn canvas(ui: &mut Ui, size: Vec2, sense: Sense) -> (Response, egui::Painter, Rect) {
    let (resp, painter) = ui.allocate_painter(size, sense);
    let rect = resp.rect;
    (resp, painter, rect)
}

/// Draw a 2D plot frame with axes, grid and tick labels.
pub fn plot_frame(
    p: &egui::Painter,
    rect: Rect,
    xr: (f64, f64),
    yr: (f64, f64),
    bg: Color32,
) {
    p.rect_filled(rect, 6.0, bg);
    p.rect_stroke(rect, 6.0, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
    let (x0, x1) = xr;
    let (y0, y1) = yr;
    for k in 1..4 {
        let t = k as f32 / 4.0;
        let x = rect.left() + rect.width() * t;
        let y = rect.top() + rect.height() * t;
        p.line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(1.0, ca(0x94A3B8, 22)));
        p.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0, ca(0x94A3B8, 22)));
    }
    p.text(Pos2::new(rect.left() + 4.0, rect.bottom() - 3.0), Align2::LEFT_BOTTOM, format!("{:.1}", x0), FontId::monospace(9.0), ca(0x94A3B8, 200));
    p.text(Pos2::new(rect.right() - 4.0, rect.bottom() - 3.0), Align2::RIGHT_BOTTOM, format!("{:.1}", x1), FontId::monospace(9.0), ca(0x94A3B8, 200));
    p.text(Pos2::new(rect.left() + 4.0, rect.top() + 3.0), Align2::LEFT_TOP, format!("{:.2}", y1), FontId::monospace(9.0), ca(0x94A3B8, 200));
    p.text(Pos2::new(rect.left() + 4.0, rect.bottom() - 13.0), Align2::LEFT_BOTTOM, format!("{:.2}", y0), FontId::monospace(9.0), ca(0x94A3B8, 200));
}

pub fn map_plot(rect: Rect, xr: (f64, f64), yr: (f64, f64), x: f64, y: f64) -> Pos2 {
    let tx = ((x - xr.0) / (xr.1 - xr.0).max(1e-12)).clamp(0.0, 1.0) as f32;
    let ty = ((y - yr.0) / (yr.1 - yr.0).max(1e-12)).clamp(0.0, 1.0) as f32;
    Pos2::new(rect.left() + tx * rect.width(), rect.bottom() - ty * rect.height())
}

pub fn inv_map_plot(rect: Rect, xr: (f64, f64), yr: (f64, f64), p: Pos2) -> (f64, f64) {
    let tx = ((p.x - rect.left()) / rect.width().max(1e-6)).clamp(0.0, 1.0) as f64;
    let ty = ((rect.bottom() - p.y) / rect.height().max(1e-6)).clamp(0.0, 1.0) as f64;
    (xr.0 + tx * (xr.1 - xr.0), yr.0 + ty * (yr.1 - yr.0))
}

/// Draw a polyline from data points, clipped to the plot rect.
pub fn curve(p: &egui::Painter, rect: Rect, xr: (f64, f64), yr: (f64, f64), data: &[(f64, f64)], col: Color32, width: f32) {
    let mut pts = Vec::with_capacity(data.len());
    for &(x, y) in data {
        if x.is_finite() && y.is_finite() {
            pts.push(map_plot(rect, xr, yr, x, y));
        }
    }
    if pts.len() >= 2 {
        p.add(egui::Shape::line(pts, Stroke::new(width, col)));
    }
}

pub fn upload_texture(ctx: &egui::Context, name: &str, rgba: &[u8], w: usize, h: usize) -> egui::TextureHandle {
    let img = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
    ctx.load_texture(name.to_string(), img, egui::TextureOptions::LINEAR)
}

pub fn rgba_from_rgb(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 4);
    for px in rgb.chunks_exact(3) {
        out.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    out
}

/// Format a float compactly.
pub fn fmt(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        "-".to_string()
    } else {
        format!("{:.*}", digits, v)
    }
}

/// Common dark palette installation for Dioxus-web parity.
pub fn install_style(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = PANEL;
        style.visuals.window_fill = PANEL;
        style.visuals.extreme_bg_color = BG;
        style.visuals.faint_bg_color = CARD;
        style.visuals.override_text_color = Some(TEXT);
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    });
}

/// Draw text with the EGUI 0.38 painter API.
pub fn text(p: &egui::Painter, x: f32, y: f32, align: Align2, s: impl ToString, size: f32, col: Color32) {
    p.text(Pos2::new(x, y), align, s, FontId::proportional(size), col);
}
pub fn mono(p: &egui::Painter, x: f32, y: f32, align: Align2, s: impl ToString, size: f32, col: Color32) {
    p.text(Pos2::new(x, y), align, s, FontId::monospace(size), col);
}

pub fn accent_line(c: Color32) -> Color32 { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 180) }
