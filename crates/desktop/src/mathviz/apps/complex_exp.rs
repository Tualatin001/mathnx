//! Sum of Two Complex Exponentials — orbitable 3D curves of two rotating
//! phasors and their sum with the full control set from the web app:
//! frequencies/amplitudes/phases, conjugate, same-as-A, sum visibility,
//! hide-parts, single period, polar wrap, phase animation, playback and
//! per-wave propagation speeds.
use crate::mathviz::gfx3d::{Cam3, Orbit, V3};
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Sense, Shape, Stroke, Vec2};
use mathnx_math::config;
use std::f64::consts::TAU;

fn parse_color(s: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    if h.len() >= 6 {
        let v = u32::from_str_radix(&h[..6], 16).unwrap_or(0xFFFFFF);
        Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
    } else {
        ui::TEXT
    }
}
fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub struct ComplexExpApp {
    freq_a: i32,
    amp_a: f64,
    phase_a: f64,
    freq_b: i32,
    amp_b: f64,
    phase_b: f64,
    show_b: bool,
    show_sum: bool,
    hide_parts: bool,
    conjugate: bool,
    same_as_a: bool,
    single_period: bool,
    wrap_axis: bool,
    show_grid: bool,
    animate: bool,
    speed: f64,
    speed_a: f64,
    speed_b: f64,
    orbit: Orbit,
    last_t: f64,
}

impl ComplexExpApp {
    pub fn new() -> Self {
        let d = config::complex_exp().defaults;
        Self {
            freq_a: d.freq_a,
            amp_a: d.amp_a,
            phase_a: d.phase_a,
            freq_b: d.freq_b,
            amp_b: d.amp_b,
            phase_b: d.phase_b,
            show_b: d.show_b,
            show_sum: d.show_sum,
            hide_parts: false,
            conjugate: false,
            same_as_a: false,
            single_period: false,
            wrap_axis: false,
            show_grid: true,
            animate: true,
            speed: d.playback_speed,
            speed_a: d.speed_a,
            speed_b: d.speed_b,
            orbit: Orbit::new(0.62, 0.42, 86.0, 42.0),
            last_t: 0.0,
        }
    }
    fn eff_b(&self) -> (i32, f64, f64) {
        if self.conjugate {
            (-self.freq_a, self.amp_a, -self.phase_a)
        } else if self.same_as_a {
            (self.freq_a, self.amp_b, self.phase_a)
        } else {
            (self.freq_b, self.amp_b, self.phase_b)
        }
    }
    fn gcd(a: i32, b: i32) -> i32 {
        let (mut x, mut y) = (a.abs(), b.abs());
        while y != 0 {
            let t = x % y;
            x = y;
            y = t;
        }
        x.max(1)
    }
    fn wrap_phase(p: f64) -> f64 {
        let mut v = p % 1.0;
        if v > 0.5 { v -= 1.0; }
        if v < -0.5 { v += 1.0; }
        v
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::complex_exp();
        let col_a = parse_color(&cfg.colors.a);
        let col_b = parse_color(&cfg.colors.b);
        let col_sum = parse_color(&cfg.colors.sum);
        let col_grid = parse_color(&cfg.colors.grid);
        let now = ctx.input(|i| i.time);
        let dt = if self.last_t == 0.0 { 0.0 } else { (now - self.last_t).clamp(0.0, 0.1) };
        self.last_t = now;
        if self.animate {
            // Matches the web app: 1/1000 cycle per frame at 60 fps times
            // frequency * playback * speed.
            self.phase_a = Self::wrap_phase(self.phase_a + self.freq_a as f64 * self.speed * self.speed_a * 0.06 * dt);
            if !self.conjugate && !self.same_as_a {
                self.phase_b = Self::wrap_phase(self.phase_b + self.freq_b as f64 * self.speed * self.speed_b * 0.06 * dt);
            }
            if self.conjugate {
                self.phase_b = -self.phase_a;
            } else if self.same_as_a {
                self.phase_b = self.phase_a;
            }
        }
        let (fb, ab, pb) = self.eff_b();
        let ctrl = &cfg.controls;
        ui::app_header(ui, &cfg.title, "Two rotating complex exponentials, their interference and summed wave in orbit view", col_a);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(312.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("complex-mathnx-controls").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(296.0);
                    ui::section_title(ui, &ctrl.oscillation_a);
                    ui.add(egui::Slider::new(&mut self.freq_a, -30..=30).text(&ctrl.frequency));
                    ui.add(egui::Slider::new(&mut self.amp_a, 0.0..=3.0).step_by(0.2).text(&ctrl.amplitude));
                    ui.add(egui::Slider::new(&mut self.phase_a, -1.0..=1.0).step_by(0.005).text(&ctrl.phase));
                    ui::section_title(ui, &ctrl.oscillation_b);
                    ui.checkbox(&mut self.show_b, &ctrl.enable);
                    ui.checkbox(&mut self.conjugate, &ctrl.conjugate);
                    ui.checkbox(&mut self.same_as_a, &ctrl.same_as_a);
                    ui.add_enabled_ui(!self.conjugate && !self.same_as_a, |ui| {
                        ui.add(egui::Slider::new(&mut self.freq_b, -30..=30).text(&ctrl.frequency));
                        ui.add(egui::Slider::new(&mut self.phase_b, -1.0..=1.0).step_by(0.005).text(&ctrl.phase));
                    });
                    ui.add(egui::Slider::new(&mut self.amp_b, 0.0..=3.0).step_by(0.2).text(format!("{} B", ctrl.amplitude)));
                    ui::section_title(ui, &ctrl.sum);
                    ui.checkbox(&mut self.show_sum, &ctrl.show_sum);
                    ui.checkbox(&mut self.hide_parts, &ctrl.hide_parts);
                    ui::section_title(ui, &ctrl.periodicity);
                    ui.checkbox(&mut self.single_period, &ctrl.single_period);
                    ui.checkbox(&mut self.wrap_axis, &ctrl.wrap_axis);
                    ui::section_title(ui, &ctrl.play);
                    ui.checkbox(&mut self.animate, &ctrl.animate_phase);
                    ui.add(egui::Slider::new(&mut self.speed, 0.0..=3.0).step_by(0.01).text(&ctrl.playback_speed));
                    ui.add(egui::Slider::new(&mut self.speed_a, -1.0..=1.0).step_by(0.01).text(&ctrl.speed_a));
                    ui.add(egui::Slider::new(&mut self.speed_b, -1.0..=1.0).step_by(0.01).text(&ctrl.speed_b));
                    ui::section_title(ui, &ctrl.more);
                    ui.checkbox(&mut self.show_grid, &ctrl.show_grid);
                    if ui.button("Reset parameters & camera").clicked() {
                        *self = Self::new();
                    }
                    ui.add_space(8.0);
                    ui::section_title(ui, "Readout at phase t");
                    let aa = TAU * self.phase_a;
                    let ba = TAU * pb;
                    let re_a = aa.cos() * self.amp_a;
                    let im_a = aa.sin() * self.amp_a;
                    let re_b = ba.cos() * ab;
                    let im_b = ba.sin() * ab;
                    ui.label(format!("A: {:.3} {:+.3}i   |A| = {:.3}   phase {:.2} cyc", re_a, im_a, self.amp_a, self.phase_a));
                    if self.show_b {
                        ui.label(format!("B: {:.3} {:+.3}i   |B| = {:.3}   phase {:.2} cyc", re_b, im_b, ab, pb));
                    }
                    if self.show_b && self.show_sum {
                        let sre = re_a + re_b;
                        let sim = im_a + im_b;
                        ui.label(format!("A+B: {:.3} {:+.3}i   |A+B| = {:.3}   phase {:.2} cyc", sre, sim, (sre * sre + sim * sim).sqrt(), (sim.atan2(sre) / TAU).rem_euclid(1.0)));
                    }
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(&cfg.periodicity_note).size(10.3).color(ui::MUTED));
                    ui.label(egui::RichText::new("Drag to orbit · scroll to zoom · double-click resets the camera. Negative propagation speeds reverse the travelling wave.").size(10.2).color(ui::MUTED));
                    ui::section_title(ui, &ctrl.explanation);
                    for line in cfg.explanation.iter().take(2) {
                        ui.label(egui::RichText::new(line).size(10.2).color(ui::MUTED));
                    }
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(400.0), ui.available_height().max(400.0));
                let (resp, p) = ui.allocate_painter(size, Sense::click_and_drag());
                let rect = resp.rect;
                if resp.double_clicked() {
                    self.orbit = Orbit::new(0.62, 0.42, 86.0, 42.0);
                }
                self.orbit.handle(ui, &resp);
                p.rect_filled(rect, 8.0, ui::c(0x0B1120));
                p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
                let cam = Cam3::from_orbit(&self.orbit, rect);
                if self.show_grid {
                    let extent = 40.0;
                    for k in -10..=10 {
                        let c = k as f64 * 4.0;
                        let col = if k == 0 { with_alpha(col_grid, 0.9) } else { with_alpha(col_grid, 0.55) };
                        let w = if k == 0 { 1.4 } else { 1.0 };
                        for line in [
                            [V3::new(c, 0.0, -extent), V3::new(c, 0.0, extent)],
                            [V3::new(-extent, 0.0, c), V3::new(extent, 0.0, c)],
                        ] {
                            if let (Some((x0, y0, _)), Some((x1, y1, _))) = (cam.project(line[0]), cam.project(line[1])) {
                                p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(w, col));
                            }
                        }
                    }
                }
                let samples = cfg.samples.max(2).min(2000);
                let scale_freq = if self.single_period { Self::gcd(self.freq_a, fb) as f64 } else { 1.0 };
                let curve_position = |re_scaled: f64, im_scaled: f64, x: f64| -> V3 {
                    if self.wrap_axis {
                        let radius_scale = 1.0 / scale_freq.sqrt();
                        let angle = x * TAU * scale_freq;
                        let radius = radius_scale * (40.0 / std::f64::consts::PI + re_scaled);
                        V3::new(angle.cos() * radius, im_scaled, angle.sin() * radius)
                    } else {
                        V3::new(x * 40.0, im_scaled, -re_scaled)
                    }
                };
                let mut pts_a = Vec::with_capacity(samples);
                let mut pts_b = Vec::with_capacity(samples);
                let mut pts_s = Vec::with_capacity(samples);
                for i in 0..samples {
                    let x = (i as f64 / samples as f64 - 0.5) * 2.0 / scale_freq;
                    let aa = x * TAU * self.freq_a as f64 + self.phase_a * TAU;
                    let ba = x * TAU * fb as f64 + pb * TAU;
                    let re_a = aa.cos() * self.amp_a * 3.0;
                    let im_a = aa.sin() * self.amp_a * 3.0;
                    let re_b = ba.cos() * ab * 3.0;
                    let im_b = ba.sin() * ab * 3.0;
                    pts_a.push(cam.project(curve_position(re_a, im_a, x)));
                    pts_b.push(cam.project(curve_position(re_b, im_b, x)));
                    pts_s.push(cam.project(curve_position(re_a + re_b, im_a + im_b, x)));
                }
                let draw_curve = |p: &egui::Painter, pts: &[Option<(f32, f32, f32)>], color: Color32, width: f32| {
                    let mut run: Vec<Pos2> = Vec::new();
                    let flush = |p: &egui::Painter, run: &mut Vec<Pos2>| {
                        if run.len() >= 2 {
                            p.add(Shape::line(run.clone(), Stroke::new(width * 3.4, with_alpha(color, 0.16))));
                            p.add(Shape::line(run.clone(), Stroke::new(width, color)));
                        }
                        run.clear();
                    };
                    for pt in pts {
                        match pt {
                            Some((x, y, _)) if x.is_finite() && y.is_finite() && *x > rect.left() - 800.0 && *x < rect.right() + 800.0 && *y > rect.top() - 800.0 && *y < rect.bottom() + 800.0 => {
                                run.push(Pos2::new(*x, *y));
                            }
                            _ => flush(p, &mut run),
                        }
                    }
                    flush(p, &mut run);
                };
                let parts_visible = !self.show_sum || !self.hide_parts;
                if parts_visible {
                    if self.show_b {
                        draw_curve(&p, &pts_b, col_b, 3.2);
                    }
                    draw_curve(&p, &pts_a, col_a, 3.2);
                }
                if self.show_b && self.show_sum {
                    draw_curve(&p, &pts_s, col_sum, 3.4);
                }
                if let Some((ox, oy, _)) = cam.project(V3::default()) {
                    let origin = Pos2::new(ox, oy);
                    for (dir, col) in [
                        (V3::new(6.0, 0.0, 0.0), ui::c(0xF87171)),
                        (V3::new(0.0, 5.0, 0.0), ui::c(0x4ADE80)),
                        (V3::new(0.0, 0.0, 6.0), ui::c(0x60A5FA)),
                    ] {
                        if let Some((x, y, _)) = cam.project(dir) {
                            p.line_segment([origin, Pos2::new(x, y)], Stroke::new(1.4, with_alpha(col, 0.65)));
                        }
                    }
                }
                let mut ly = rect.bottom() - 22.0;
                let mut lx = rect.right() - 16.0;
                for (label, col, on) in [
                    ("Sum", col_sum, self.show_b && self.show_sum),
                    ("B", col_b, parts_visible && self.show_b),
                    ("A", col_a, parts_visible),
                ] {
                    if !on { continue; }
                    lx -= 52.0;
                    p.circle_filled(Pos2::new(lx, ly), 4.5, col);
                    p.text(Pos2::new(lx + 8.0, ly), Align2::LEFT_CENTER, label, egui::FontId::proportional(11.0), ui::TEXT);
                }
                let mode_note = if self.wrap_axis {
                    "Polar wrap: time winds around the axis; radius and height show A, B and A+B"
                } else {
                    "3D curve view: time runs along the depth axis; height = imaginary part; lateral = real part"
                };
                ui::text(&p, rect.left() + 14.0, rect.top() + 12.0, Align2::LEFT_TOP, mode_note, 11.0, ui::MUTED);
                if self.single_period && self.wrap_axis {
                    ui::text(&p, rect.left() + 14.0, rect.top() + 28.0, Align2::LEFT_TOP, format!("Common period 1/{}", Self::gcd(self.freq_a, fb)), 10.5, ui::MUTED);
                }
                let _ = Align::Min;
                if self.animate {
                    ctx.request_repaint();
                }
            });
        });
    }
}
