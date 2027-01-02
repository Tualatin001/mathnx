//! Fractional Fourier Cube — all 14 built-in waveforms plus an interactive
//! custom-waveform pad, amplitude / stretch / shift / phase / linear-phase,
//! fractional Fourier order, short-time windows, circular polar mode and a
//! rotatable 3D cube with f(t), F(w), f(-t), F(-w), fractional and STFT views.
use crate::mathviz::gfx3d::{Cam3, Orbit, V3};
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::signal::{generate_signal, ShapeKind, Signal};
use mathnx_math::Complex32;
use std::f32::consts::PI;
use std::f64::consts::TAU;

const HALF: f64 = 5.0;
const STRETCH: f64 = 1.0 / 1.618;
const HALF_H: f64 = HALF * STRETCH;

fn hex(s: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    if h.len() >= 6 {
        let v = u32::from_str_radix(&h[..6], 16).unwrap_or(0xFFFFFF);
        Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8)
    } else {
        ui::TEXT
    }
}
fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}
fn rot_y(p: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    V3::new(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}
fn polar_point(p: V3) -> V3 {
    let angle = p.z / 4.3 * std::f64::consts::PI - std::f64::consts::PI / 4.0;
    let (s, c) = angle.sin_cos();
    V3::new(
        2.5 * c - 2.5 * s + 0.5 * (p.x * c - p.x * s),
        p.y * 0.5,
        2.5 * c + 2.5 * s + 0.5 * (p.x * s + p.x * c),
    )
}
fn build_curve(data: &[Complex32], n: usize, face_rot: f64, extra_rot: f64, circular: bool) -> Vec<V3> {
    let mut world = Vec::with_capacity(n);
    let count = n.min(data.len()).max(1);
    for (i, c) in data.iter().take(count).enumerate() {
        let z = -4.3 + 8.6 * (i as f64 / count as f64);
        let mut p = V3::new(c.re as f64, c.im as f64, z);
        if circular {
            p = polar_point(p);
        }
        world.push(rot_y(p, face_rot + extra_rot));
    }
    world
}
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = (h.fract() + 1.0).fract() * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}
fn mix_rgb(a: (u8, u8, u8), b: (f32, f32, f32), t: f32) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: f32| ((x as f32) * (1.0 - t) + y * 255.0 * t).clamp(0.0, 255.0) as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CubeMode {
    Builtin(usize),
    Custom,
}

struct Face {
    corners: [V3; 4],
    center: V3,
    normal: V3,
    color: Color32,
    side: Option<usize>,
}

pub struct FftCubeApp {
    shape_idx: usize,
    custom_mode: bool,
    custom: Vec<Complex32>,
    custom_drag: bool,
    amplitude: f64,
    time_stretch: i32,
    time_shift: i32,
    phase: f64,
    freq: f64,
    fraction: f64,
    short_time: f64,
    circular: bool,
    log_len: usize,
    samples: usize,
    signal: Signal,
    dirty: bool,
    frac_dirty: bool,
    stft_dirty: bool,
    orbit: Orbit,
}

impl FftCubeApp {
    pub fn new() -> Self {
        let cfg = config::fft_cube();
        let d = cfg.defaults;
        let shape_idx = cfg.shapes.iter().position(|s| s.id == cfg.default_shape).unwrap_or(0);
        let log_len = cfg.samples_log.clamp(6, 10);
        let samples = 1usize << log_len;
        Self {
            shape_idx,
            custom_mode: false,
            custom: vec![Complex32::new(0.0, 0.0); samples],
            custom_drag: false,
            amplitude: d.amplitude,
            time_stretch: d.time_stretch.round() as i32,
            time_shift: d.time_shift.round() as i32,
            phase: d.phase,
            freq: d.freq,
            fraction: d.fraction,
            short_time: d.short_time_ratio,
            circular: d.circular,
            log_len,
            samples,
            signal: Signal::new(log_len),
            dirty: true,
            frac_dirty: true,
            stft_dirty: true,
            orbit: Orbit::new(1.1659, 0.2569, 15.75, 55.0),
        }
    }
    fn shape(&self) -> (ShapeKind, String) {
        let cfg = config::fft_cube();
        let def = &cfg.shapes[self.shape_idx.min(cfg.shapes.len() - 1)];
        (ShapeKind::from_kind(&def.kind).unwrap_or(ShapeKind::Cos), def.id.clone())
    }
    fn mode(&self) -> CubeMode {
        if self.custom_mode { CubeMode::Custom } else { CubeMode::Builtin(self.shape_idx) }
    }
    fn rebuild(&mut self) {
        if self.custom_mode {
            let mut t = self.custom.clone();
            t.resize(self.samples, Complex32::new(0.0, 0.0));
            self.signal.set_time(&t);
        } else {
            let (kind, _) = self.shape();
            let n = self.samples;
            let time = generate_signal(kind, self.amplitude, self.time_stretch as f64, self.time_shift, self.phase, self.freq, n);
            self.signal.set_time(&time);
        }
        self.signal.update_freq();
        self.signal.update_frac(self.fraction as f32);
        self.signal.update_stft();
        self.dirty = false;
        self.frac_dirty = false;
        self.stft_dirty = false;
    }
    fn swap_pair(&mut self) {
        let cfg = config::fft_cube();
        let (_, id) = self.shape();
        if let Some(pair) = cfg.transform_pairs.get(&id) {
            if let Some(i) = cfg.shapes.iter().position(|s| s.id == *pair) {
                self.shape_idx = i;
                self.custom_mode = false;
                self.dirty = true;
            }
        }
    }

    fn draw_pad(&mut self, ui: &mut egui::Ui) {
        let (resp, p) = ui.allocate_painter(Vec2::new(284.0, 128.0), Sense::click_and_drag());
        let rect = resp.rect;
        p.rect_filled(rect, 6.0, ui::c(0x0B1424));
        p.rect_stroke(rect, 6.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        p.line_segment([Pos2::new(rect.left() + 4.0, rect.center().y), Pos2::new(rect.right() - 4.0, rect.center().y)], Stroke::new(1.0, ui::ca(0x64748B, 70)));
        // Draw current custom samples as small dots around the centre line.
        let n = self.custom.len();
        for (i, c) in self.custom.iter().enumerate() {
            let x = rect.left() + 6.0 + (i as f32 / (n.max(2) - 1) as f32) * (rect.width() - 12.0);
            let y = rect.center().y - c.re / 1.2 * (rect.height() * 0.42);
            let xi = rect.center().x + c.im / 1.2 * (rect.width() * 0.35);
            if c.re != 0.0 || c.im != 0.0 {
                p.circle_filled(Pos2::new(x, y), 1.6, ui::ca(0x7DD3FC, 190));
                let _ = xi;
            }
        }
        if resp.dragged() || resp.clicked() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let n = self.custom.len();
                let u = ((pos.x - rect.left() - 6.0) / (rect.width() - 12.0)).clamp(0.0, 0.9999);
                let idx = (u * n as f32) as usize;
                self.custom_drag = true;
                let val = ((rect.center().y - pos.y) / (rect.height() * 0.42)).clamp(-1.2, 1.2) as f32;
                let right = ui.input(|i| i.pointer.secondary_down() || i.modifiers.shift);
                if right {
                    if let Some(c) = self.custom.get_mut(idx) {
                        c.im = val;
                    }
                } else if let Some(c) = self.custom.get_mut(idx) {
                    c.re = val;
                }
                self.dirty = true;
            }
        }
        ui::text(&p, rect.left() + 8.0, rect.top() + 8.0, Align2::LEFT_TOP, "Drag: draw real part · Shift/right-drag: imaginary part", 9.5, ui::MUTED);
        ui::text(&p, rect.left() + 8.0, rect.bottom() - 6.0, Align2::LEFT_BOTTOM, format!("{} samples · width = time, height = amplitude", n), 9.0, ui::MUTED);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.dirty {
            self.rebuild();
        } else if self.frac_dirty {
            self.signal.update_frac(self.fraction as f32);
            self.frac_dirty = false;
        } else if self.stft_dirty {
            self.signal.update_stft();
            self.stft_dirty = false;
        }
        let cfg = config::fft_cube();
        let theme = &cfg.color_theme;
        let (_, shape_id) = self.shape();
        let c_time = hex(&theme.curves.time);
        let c_spec = hex(&theme.curves.spectrum);
        let c_tneg = hex(&theme.curves.time_neg);
        let c_sneg = hex(&theme.curves.spectrum_neg);
        let c_frac = hex(&theme.curves.fractional);
        ui::app_header(ui, &cfg.title, "Fractional DFT, short-time analysis and the Fourier transform cube", c_time);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(314.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("fftcube-mathnx-controls").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(298.0);
                    ui::section_title(ui, "Signal shape");
                    egui::Grid::new("fftcube-shapes").num_columns(2).spacing([4.0, 3.0]).show(ui, |ui| {
                        for (i, s) in cfg.shapes.iter().enumerate() {
                            let selected = !self.custom_mode && self.shape_idx == i;
                            if ui.selectable_label(selected, &s.id).clicked() && !selected {
                                self.shape_idx = i;
                                self.custom_mode = false;
                                self.dirty = true;
                            }
                            if i % 2 == 1 { ui.end_row(); }
                        }
                        if ui.selectable_label(self.custom_mode, "custom").clicked() && !self.custom_mode {
                            self.custom_mode = true;
                            self.dirty = true;
                        }
                        ui.end_row();
                    });
                    if self.custom_mode {
                        ui.add_space(4.0);
                        self.draw_pad(ui);
                        ui.horizontal(|ui| {
                            if ui.button("Clear pad").clicked() {
                                for c in &mut self.custom { *c = Complex32::new(0.0, 0.0); }
                                self.dirty = true;
                            }
                            if ui.button("Sine burst").clicked() {
                                let n = self.custom.len();
                                for (i, c) in self.custom.iter_mut().enumerate() {
                                    let t = i as f32 / n as f32;
                                    *c = Complex32::new((t * TAU as f32 * 8.0).sin() * (-((t - 0.5) * 6.0).powi(2)).exp(), (t * TAU as f32 * 8.0).cos() * (-((t - 0.5) * 6.0).powi(2)).exp());
                                }
                                self.dirty = true;
                            }
                            if ui.button("Noise").clicked() {
                                let mut rng = mathnx_math::rng::Mulberry32::new(self.samples as u32 + 99);
                                for c in &mut self.custom {
                                    *c = Complex32::new(rng.range(-0.8, 0.8), rng.range(-0.8, 0.8));
                                }
                                self.dirty = true;
                            }
                        });
                        ui.label(egui::RichText::new("Custom samples replace the built-in waveform and feed every transform on the cube.").size(9.8).color(ui::MUTED));
                    } else {
                        if ui.button(format!("Swap transform pair ({shape_id})")).clicked() { self.swap_pair(); }
                        ui::section_title(ui, "Signal parameters");
                        if ui.add(egui::Slider::new(&mut self.amplitude, 0.0..=2.0).step_by(0.01).text("Amplitude")).changed() { self.dirty = true; }
                        if ui.add(egui::Slider::new(&mut self.time_stretch, -5..=5).text("Time stretch")).changed() { self.dirty = true; }
                        let max_shift = (self.samples * 3 / 4) as i32;
                        if ui.add(egui::Slider::new(&mut self.time_shift, -max_shift..=max_shift).text("Time shift")).changed() { self.dirty = true; }
                        if ui.add(egui::Slider::new(&mut self.phase, -180.0..=180.0).step_by(5.0).text("Constant phase (deg)")).changed() { self.dirty = true; }
                        let max_freq = (self.samples / 2) as f64;
                        if ui.add(egui::Slider::new(&mut self.freq, -3.0 * max_freq / 4.0..=3.0 * max_freq / 4.0).text("Linear phase (frequency)")).changed() { self.dirty = true; }
                    }
                    ui::section_title(ui, "Transforms");
                    if ui.add(egui::Slider::new(&mut self.fraction, -4.0..=4.0).step_by(0.001).text("Fractional order")).changed() { self.frac_dirty = true; }
                    if ui.add(egui::Slider::new(&mut self.short_time, -(self.log_len as f64)..=self.log_len as f64).text("Short-time window")).changed() { self.stft_dirty = true; }
                    ui.checkbox(&mut self.circular, "Circular polar coordinates");
                    ui::section_title(ui, "Resolution & view");
                    ui.horizontal(|ui| {
                        for &lg in &[8usize, 9, 10] {
                            if ui.selectable_label(self.log_len == lg, format!("N={}", 1 << lg)).clicked() && self.log_len != lg {
                                self.log_len = lg;
                                self.samples = 1usize << lg;
                                self.custom.resize(self.samples, Complex32::new(0.0, 0.0));
                                self.signal = Signal::new(lg);
                                self.dirty = true;
                            }
                        }
                    });
                    if ui.button("Reset camera").clicked() { self.orbit = Orbit::new(1.1659, 0.2569, 15.75, 55.0); }
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("Cube walls: front f(t), right F(w), back f(-t), left F(-w). The fractional transform rotates between the time and frequency curves; floor tiles show phase-coloured short-time magnitudes for the selected window. Drag to orbit, scroll to zoom, double-click to reset.").size(10.0).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.demo_note).size(9.8).color(ui::MUTED));
                    let bin = ((self.short_time.abs().round() as usize) % (self.log_len + 1)).min(self.log_len);
                    ui.label(egui::RichText::new(format!("Active STFT window 2^{} = {} samples · N = {} · fraction {:.3}", bin, 1usize << bin, self.samples, self.fraction)).size(10.0).color(ui::TEAL));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(400.0), ui.available_height().max(400.0));
                let (resp, p) = ui.allocate_painter(size, Sense::click_and_drag());
                let rect = resp.rect;
                if resp.double_clicked() {
                    self.orbit = Orbit::new(1.1659, 0.2569, 15.75, 55.0);
                }
                self.orbit.handle(ui, &resp);
                self.orbit.distance = self.orbit.distance.clamp(8.0, 20.0);
                // Light background like the original Fourier cube.
                p.rect_filled(rect, 8.0, Color32::from_rgb(0xE9, 0xFA, 0xFF));
                p.rect_stroke(rect, 8.0, Stroke::new(1.0, Color32::from_rgb(0xA5, 0xD8, 0xE8)), egui::StrokeKind::Inside);
                let cam = Cam3::from_orbit(&self.orbit, rect);
                let n = self.samples;
                let faces = [
                    Face { corners: [V3::new(-HALF, -HALF_H, HALF), V3::new(HALF, -HALF_H, HALF), V3::new(HALF, HALF_H, HALF), V3::new(-HALF, HALF_H, HALF)], center: V3::new(0.0, 0.0, HALF), normal: V3::new(0.0, 0.0, 1.0), color: hex(&theme.faces.front), side: Some(0) },
                    Face { corners: [V3::new(HALF, -HALF_H, HALF), V3::new(HALF, -HALF_H, -HALF), V3::new(HALF, HALF_H, -HALF), V3::new(HALF, HALF_H, HALF)], center: V3::new(HALF, 0.0, 0.0), normal: V3::new(1.0, 0.0, 0.0), color: hex(&theme.faces.right), side: Some(1) },
                    Face { corners: [V3::new(HALF, -HALF_H, -HALF), V3::new(-HALF, -HALF_H, -HALF), V3::new(-HALF, HALF_H, -HALF), V3::new(HALF, HALF_H, -HALF)], center: V3::new(0.0, 0.0, -HALF), normal: V3::new(0.0, 0.0, -1.0), color: hex(&theme.faces.back), side: Some(2) },
                    Face { corners: [V3::new(-HALF, -HALF_H, -HALF), V3::new(-HALF, -HALF_H, HALF), V3::new(-HALF, HALF_H, HALF), V3::new(-HALF, HALF_H, -HALF)], center: V3::new(-HALF, 0.0, 0.0), normal: V3::new(-1.0, 0.0, 0.0), color: hex(&theme.faces.left), side: Some(3) },
                    Face { corners: [V3::new(-HALF, HALF_H, HALF), V3::new(HALF, HALF_H, HALF), V3::new(HALF, HALF_H, -HALF), V3::new(-HALF, HALF_H, -HALF)], center: V3::new(0.0, HALF_H, 0.0), normal: V3::new(0.0, 1.0, 0.0), color: hex(&theme.faces.top), side: Some(4) },
                    Face { corners: [V3::new(-HALF, -HALF_H, -HALF), V3::new(HALF, -HALF_H, -HALF), V3::new(HALF, -HALF_H, HALF), V3::new(-HALF, -HALF_H, HALF)], center: V3::new(0.0, -HALF_H, 0.0), normal: V3::new(0.0, -1.0, 0.0), color: hex(&theme.faces.bottom), side: None },
                ];
                let eye = cam.eye;
                let (mut back, mut front): (Vec<&Face>, Vec<&Face>) = (Vec::new(), Vec::new());
                for f in &faces {
                    if f.normal.dot(eye.sub(f.center)) >= 0.0 { front.push(f); } else { back.push(f); }
                }
                for f in &back {
                    if let Some(sp) = cam.poly(&f.corners) {
                        p.add(Shape::convex_polygon(sp, alpha(f.color, 0.20), Stroke::new(1.8, alpha(f.color, 0.55))));
                    }
                }
                // STFT floor tiles.
                let len = n;
                let bin = ((self.short_time.abs().round() as usize) % (self.log_len + 1)).min(self.log_len);
                let base = bin * len;
                if let Some(slice) = self.signal.stft.get(base..base + len) {
                    let peak = slice.iter().map(|c| c.norm()).fold(0.0f32, f32::max).max(1e-6);
                    let rows = 1usize << bin;
                    let cols = (len / rows).max(1);
                    let y_plane = -HALF_H - 0.12;
                    let extent = 9.6;
                    let origin = -extent * 0.5;
                    for i in 0..len {
                        let t = i % rows;
                        let f = i / rows;
                        let mag = (slice[i].norm() / peak).clamp(0.0, 1.0) as f64;
                        let phase = slice[i].arg() as f64;
                        let hsv = hsv_to_rgb((phase / TAU) as f32, 1.0, 1.0);
                        let rgb = mix_rgb((92, 99, 110), hsv, mag.powf(0.7) as f32);
                        let a = 0.32 + 0.55 * mag;
                        let tw = 1.0 / rows as f64;
                        let th = 1.0 / cols as f64;
                        let gx = tw * 0.07;
                        let gz = th * 0.07;
                        let x0 = origin + extent * (t as f64 / rows as f64 + gx);
                        let x1 = origin + extent * (t as f64 / rows as f64 + tw - gx);
                        let z0 = origin + extent * (f as f64 / cols as f64 + gz);
                        let z1 = origin + extent * (f as f64 / cols as f64 + th - gz);
                        let pts = [V3::new(x0, y_plane, z0), V3::new(x1, y_plane, z0), V3::new(x1, y_plane, z1), V3::new(x0, y_plane, z1)];
                        if let Some(sp) = cam.poly(&pts) {
                            p.add(Shape::convex_polygon(sp, Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, (a * 255.0) as u8), Stroke::NONE));
                        }
                    }
                }
                // Curves.
                let extra_frac = self.fraction as f64 * std::f64::consts::FRAC_PI_2;
                let curves = [
                    (build_curve(&self.signal.time, n, 0.0, 0.0, self.circular), c_time),
                    (build_curve(&self.signal.freq, n, std::f64::consts::FRAC_PI_2, 0.0, self.circular), c_spec),
                    (build_curve(&self.signal.time, n, std::f64::consts::PI, 0.0, self.circular), c_tneg),
                    (build_curve(&self.signal.freq, n, 3.0 * std::f64::consts::FRAC_PI_2, 0.0, self.circular), c_sneg),
                    (build_curve(&self.signal.frac, n, 0.0, extra_frac, self.circular), c_frac),
                ];
                let draw_run = |p: &egui::Painter, pts: &[V3], col: Color32, width: f32, glow: bool| {
                    let mut run: Vec<Pos2> = Vec::new();
                    let mut flush = |p: &egui::Painter, run: &mut Vec<Pos2>| {
                        if run.len() >= 2 {
                            if glow {
                                p.add(Shape::line(run.clone(), Stroke::new(width * 2.4, alpha(col, 0.16))));
                            }
                            p.add(Shape::line(run.clone(), Stroke::new(width, col)));
                        }
                        run.clear();
                    };
                    for q in pts {
                        match cam.project(*q) {
                            Some((x, y, _)) if x.is_finite() && y.is_finite() => run.push(Pos2::new(x, y)),
                            _ => flush(p, &mut run),
                        }
                    }
                    flush(p, &mut run);
                };
                // Floor and wall reflections/shadows.
                for (pts, col) in &curves {
                    let floor_pts: Vec<V3> = pts.iter().map(|q| V3::new(q.x, -HALF_H, q.z)).collect();
                    draw_run(&p, &floor_pts, alpha(*col, 0.22), 1.6, false);
                    if !self.circular {
                        let wall_pts: Vec<V3> = pts.iter().map(|q| V3::new(q.x, q.y, -HALF + 0.03)).collect();
                        draw_run(&p, &wall_pts, alpha(*col, 0.10), 1.2, false);
                    }
                }
                for (pts, col) in &curves {
                    draw_run(&p, pts, *col, 3.2, true);
                }
                for f in &front {
                    if let Some(sp) = cam.poly(&f.corners) {
                        p.add(Shape::convex_polygon(sp, alpha(f.color, 0.09), Stroke::new(1.8, alpha(f.color, 0.55))));
                    }
                }
                // Cube outline.
                let h = HALF;
                let y = HALF_H;
                let edges = [
                    (V3::new(-h, -y, h), V3::new(h, -y, h)), (V3::new(h, -y, h), V3::new(h, -y, -h)),
                    (V3::new(h, -y, -h), V3::new(-h, -y, -h)), (V3::new(-h, -y, -h), V3::new(-h, -y, h)),
                    (V3::new(-h, y, h), V3::new(h, y, h)), (V3::new(h, y, h), V3::new(h, y, -h)),
                    (V3::new(h, y, -h), V3::new(-h, y, -h)), (V3::new(-h, y, -h), V3::new(-h, y, h)),
                    (V3::new(-h, -y, h), V3::new(-h, y, h)), (V3::new(h, -y, h), V3::new(h, y, h)),
                    (V3::new(h, -y, -h), V3::new(h, y, -h)), (V3::new(-h, -y, -h), V3::new(-h, y, -h)),
                ];
                for (a, b) in edges {
                    if let (Some((x0, y0, _)), Some((x1, y1, _))) = (cam.project(a), cam.project(b)) {
                        p.line_segment([Pos2::new(x0, y0), Pos2::new(x1, y1)], Stroke::new(2.0, Color32::from_rgba_unmultiplied(30, 41, 59, 200)));
                    }
                }
                // Side labels on visible faces.
                let side_labels = [&theme.side_labels.front, &theme.side_labels.right, &theme.side_labels.back, &theme.side_labels.left, "Fractional"];
                for f in &front {
                    if let Some(side) = f.side {
                        let anchor = if side == 4 { V3::new(0.0, HALF_H, 0.0) } else { f.center.add(V3::new(0.0, -HALF_H * 0.62, 0.0)) };
                        if let Some((x, y, _)) = cam.project(anchor) {
                            let label = side_labels.get(side).copied().unwrap_or("");
                            let gal = ctx.fonts_mut(|ft| ft.layout_no_wrap(label.to_string(), egui::FontId::proportional(13.0), ui::TEXT));
                            let r = Rect::from_center_size(Pos2::new(x, y), gal.size() + Vec2::new(16.0, 10.0));
                            p.rect_filled(r, 6.0, Color32::from_rgba_unmultiplied(255, 255, 255, 200));
                            p.text(Pos2::new(x, y), Align2::CENTER_CENTER, label, egui::FontId::proportional(13.0), ui::c(0x1E293B));
                        }
                    }
                }
                // Legend.
                let legend = [("f(t)", c_time), ("F(w)", c_spec), ("f(-t)", c_tneg), ("F(-w)", c_sneg), ("Fractional", c_frac)];
                let mut ly = rect.bottom() - 16.0;
                for (name, col) in legend.iter().rev() {
                    let lx = rect.right() - 118.0;
                    p.line_segment([Pos2::new(lx, ly), Pos2::new(lx + 20.0, ly)], Stroke::new(3.5, *col));
                    p.text(Pos2::new(lx + 26.0, ly), Align2::LEFT_CENTER, *name, egui::FontId::proportional(11.5), ui::c(0x1E293B));
                    ly -= 18.0;
                }
                // Top-left mode hint on a pill.
                let note = if self.circular { "Circular polar coordinates · phase wraps into a ring" } else { "Drag to orbit · scroll zoom · double-click reset" };
                p.text(Pos2::new(rect.left() + 14.0, rect.top() + 14.0), Align2::LEFT_TOP, note, egui::FontId::proportional(11.0), ui::c(0x334155));
                let _ = PI;
                let _ = Align::Min;
            });
        });
    }
}
