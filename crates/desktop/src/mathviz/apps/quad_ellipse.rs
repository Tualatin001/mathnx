//! 2D Convex Quadrilateral to Ellipse - drag the corners; mathviz-core finds the
//! unique largest inscribed ellipse.
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::ellipse::{is_convex, quad_area, quad_ellipse, Quad};
use mathnx_math::ellipse::Point;

pub struct QuadEllipseApp {
    quad: Quad,
    drag: Option<char>,
    show_labels: bool,
}

impl QuadEllipseApp {
    pub fn new() -> Self {
        let cfg = config::quad_ellipse();
        let q = Quad {
            a: Point::new(cfg.initial_quad.a.x, cfg.initial_quad.a.y),
            b: Point::new(cfg.initial_quad.b.x, cfg.initial_quad.b.y),
            c: Point::new(cfg.initial_quad.c.x, cfg.initial_quad.c.y),
            d: Point::new(cfg.initial_quad.d.x, cfg.initial_quad.d.y),
        };
        Self { quad: q, drag: None, show_labels: true }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        let cfg = config::quad_ellipse();
        ui::app_header(ui, &cfg.title, "Drag the four corners - the unique inscribed ellipse follows", ui::PINK);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(280.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(264.0);
                    ui::section_title(ui, "Controls");
                    ui.checkbox(&mut self.show_labels, "Show labels");
                    if ui.button("Reset shape").clicked() {
                        *self = Self::new();
                    }
                    ui.add_space(6.0);
                    let convex = is_convex(&self.quad);
                    if convex {
                        ui.label(egui::RichText::new(&cfg.hint).size(11.5).color(ui::TEAL));
                    } else {
                        ui.label(egui::RichText::new(&cfg.error).size(11.5).color(ui::ORANGE));
                    }
                    ui.label(egui::RichText::new(format!("Convex: {}   ·   Area: {:.0}", if convex { "yes" } else { "no" }, quad_area(&self.quad).abs())).size(11.5).color(if convex { ui::TEXT } else { ui::ORANGE }));
                    ui::section_title(ui, "Vertices (±400)");
                    for (name, p) in [('A', &mut self.quad.a), ('B', &mut self.quad.b), ('C', &mut self.quad.c), ('D', &mut self.quad.d)] {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(name.to_string()).strong().color(ui::PINK));
                            ui.add(egui::DragValue::new(&mut p.x).range(-400.0..=400.0).speed(1.0).prefix("x "));
                            ui.add(egui::DragValue::new(&mut p.y).range(-400.0..=400.0).speed(1.0).prefix("y "));
                        });
                    }
                    ui.add_space(8.0);
                    if let Some(e) = quad_ellipse(&self.quad) {
                        ui::section_title(ui, "Resulting ellipse");
                        ui.label(egui::RichText::new(format!("Center: ({:.1}, {:.1})", e.center_x, e.center_y)).monospace().color(ui::TEXT));
                        ui.label(egui::RichText::new(format!("Radius: ({:.1}, {:.1})", e.radius_a, e.radius_b)).monospace().color(ui::TEXT));
                        ui.label(egui::RichText::new(format!("Angle: {:.1}°", e.angle.to_degrees())).monospace().color(ui::TEXT));
                    } else {
                        ui.colored_label(ui::ORANGE, &cfg.error);
                    }
                    ui.add_space(8.0);
                    ui::section_title(ui, "Context");
                    for line in &cfg.context {
                        ui.label(egui::RichText::new(line).size(10.2).color(ui::MUTED));
                    }
                    ui.label(egui::RichText::new(format!("Reference: {}", cfg.reference.label)).size(10.0).color(ui::SKY));
                    ui.label(egui::RichText::new(format!("{} · MIT licensed", cfg.reference.url)).size(9.5).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(300.0), ui.available_height().max(300.0));
                let (resp, p, rect) = ui::canvas(ui, size, Sense::click_and_drag());
                p.rect_filled(rect, 8.0, ui::c(0x0D1424));
                p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
                // world [-440,440] square centered in canvas
                let side = rect.width().min(rect.height()) * 0.88;
                let origin = Pos2::new(rect.center().x - side * 0.5, rect.center().y - side * 0.5);
                let w2s = |pt: Point| -> Pos2 {
                    Pos2::new(origin.x + ((pt.x + 440.0) / 880.0) as f32 * side, origin.y + ((440.0 - pt.y) / 880.0) as f32 * side)
                };
                let s2w = |pos: Pos2| -> Point {
                    Point::new(
                        ((pos.x - origin.x) / side) as f64 * 880.0 - 440.0,
                        440.0 - ((pos.y - origin.y) / side) as f64 * 880.0,
                    )
                };
                // grid
                for k in 0..=8 {
                    let t = k as f32 / 8.0;
                    let x = origin.x + t * side;
                    let y = origin.y + t * side;
                    p.line_segment([Pos2::new(x, origin.y), Pos2::new(x, origin.y + side)], Stroke::new(1.0, ui::ca(0x94A3B8, 22)));
                    p.line_segment([Pos2::new(origin.x, y), Pos2::new(origin.x + side, y)], Stroke::new(1.0, ui::ca(0x94A3B8, 22)));
                }
                // drag interaction
                let mut changed = false;
                if resp.drag_started() || resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let mut best: Option<(char, f32)> = None;
                        for (name, pt) in [('a', self.quad.a), ('b', self.quad.b), ('c', self.quad.c), ('d', self.quad.d)] {
                            let d = w2s(pt).distance(pos);
                            if d < 26.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                                best = Some((name, d));
                            }
                        }
                        self.drag = best.map(|(n, _)| n);
                    }
                }
                if resp.dragged() {
                    if let (Some(name), Some(pos)) = (self.drag, resp.interact_pointer_pos()) {
                        let w = s2w(pos);
                        let clamped = Point::new(w.x.clamp(-400.0, 400.0), w.y.clamp(-400.0, 400.0));
                        self.quad.set(name, clamped);
                        changed = true;
                    }
                }
                if resp.drag_stopped() || !resp.dragged() { self.drag = None; }
                let _ = changed;
                // quad fill subtle
                let pts4 = [w2s(self.quad.a), w2s(self.quad.b), w2s(self.quad.c), w2s(self.quad.d)];
                p.add(egui::Shape::convex_polygon(pts4.to_vec(), ui::ca(0xF472B6, 18), Stroke::new(1.5, ui::accent_line(ui::PINK))));
                // ellipse
                if let Some(e) = quad_ellipse(&self.quad) {
                    let center = w2s(Point::new(e.center_x, e.center_y));
                    let scale = side as f32 / 880.0;
                    let ra = e.radius_a as f32 * scale;
                    let rb = e.radius_b as f32 * scale;
                    let angles = e.angle as f32;
                    let mut pts = Vec::new();
                    for i in 0..=96 {
                        let t = i as f32 / 96.0 * std::f32::consts::TAU;
                        let lx = ra * t.cos();
                        let ly = rb * t.sin();
                        let rx = lx * angles.cos() - ly * angles.sin();
                        let ry = lx * angles.sin() + ly * angles.cos();
                        pts.push(Pos2::new(center.x + rx, center.y - ry));
                    }
                    p.add(egui::Shape::line(pts.clone(), Stroke::new(2.5, ui::PINK)));
                    p.circle_filled(center, 4.0, ui::PINK);
                    for i in (0..pts.len() - 1).step_by(8) {
                        p.circle_filled(pts[i], 1.6, ui::ca(0xF472B6, 130));
                    }
                    p.line_segment([pts[0], pts[48]], Stroke::new(1.2, ui::ca(0xF472B6, 160)));
                    p.line_segment([pts[24], pts[72]], Stroke::new(1.2, ui::ca(0xF472B6, 160)));
                    if self.show_labels {
                        let legend = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.top() + 14.0), Vec2::new(224.0, 70.0));
                        p.rect_filled(legend, 8.0, ui::ca(0x0B1120, 225));
                        p.rect_stroke(legend, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
                        ui::text(&p, legend.left() + 10.0, legend.top() + 8.0, Align2::LEFT_TOP, format!("Center: ({:.1}, {:.1})", e.center_x, e.center_y), 11.0, ui::TEXT);
                        ui::text(&p, legend.left() + 10.0, legend.top() + 28.0, Align2::LEFT_TOP, format!("Radius: ({:.1}, {:.1})", e.radius_a, e.radius_b), 11.0, ui::TEXT);
                        ui::text(&p, legend.left() + 10.0, legend.top() + 48.0, Align2::LEFT_TOP, format!("Angle: {:.1} deg", e.angle.to_degrees()), 11.0, ui::TEXT);
                    }
                }
                for (name, pt) in [('A', self.quad.a), ('B', self.quad.b), ('C', self.quad.c), ('D', self.quad.d)] {
                    let sp = w2s(pt);
                    let active = self.drag.map(|c| c.to_ascii_uppercase() == name).unwrap_or(false);
                    p.circle_filled(sp, if active { 10.0 } else { 8.0 }, if active { ui::PINK } else { ui::SKY });
                    p.circle_stroke(sp, 11.0, Stroke::new(1.5, ui::ca(0xFFFFFF, 180)));
                    if self.show_labels {
                        ui::text(&p, sp.x + 12.0, sp.y - 10.0, Align2::LEFT_BOTTOM, name.to_string(), 13.0, Color32::WHITE);
                    }
                }
                if !is_convex(&self.quad) {
                    ui::text(&p, rect.center().x, rect.bottom() - 24.0, Align2::CENTER_CENTER, cfg.error, 13.0, ui::ORANGE);
                }
            });
        });
    }
}
