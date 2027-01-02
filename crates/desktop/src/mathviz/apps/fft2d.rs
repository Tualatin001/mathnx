//! 2D Inverse Fourier Transform Playground — real bundled images, real PNG mask
//! presets, load from file / drag-and-drop, interactive mask painting, six live
//! panels (original, spectrum, mask, masked spectrum, inverse result and the
//! sinusoidal basis function at the cursor frequency).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::fft::{
    basis_wave, gray_to_complex, masked_inverse_real, minmax_normalize, paint_mask_segment,
    plane_to_rgba, rgba_to_gray, rgba_to_mask, spectrum_display, Fft2d,
};
use mathnx_math::Complex32;

const IMAGES: [(&str, &[u8]); 7] = [
    ("Boat", include_bytes!("../../../../../assets/mathviz/image/boat.png")),
    ("Goldhill", include_bytes!("../../../../../assets/mathviz/image/goldhill.png")),
    ("Baboon", include_bytes!("../../../../../assets/mathviz/image/baboon.png")),
    ("Fruits", include_bytes!("../../../../../assets/mathviz/image/fruits.png")),
    ("Airplane", include_bytes!("../../../../../assets/mathviz/image/airplane.png")),
    ("2x2 spot", include_bytes!("../../../../../assets/mathviz/image/2x2spot.png")),
    ("8x8 spot", include_bytes!("../../../../../assets/mathviz/image/8x8spot.png")),
];
const MASKS: [(&str, &[u8]); 5] = [
    ("Fill (block all)", include_bytes!("../../../../../assets/mathviz/mask/fill.png")),
    ("Clear (pass all)", include_bytes!("../../../../../assets/mathviz/mask/clear.png")),
    ("High-pass square", include_bytes!("../../../../../assets/mathviz/mask/highpass_square.png")),
    ("Low-pass square", include_bytes!("../../../../../assets/mathviz/mask/lowpass_square.png")),
    ("Band-pass square", include_bytes!("../../../../../assets/mathviz/mask/bandpass_square.png")),
];

pub struct Fft2dApp {
    n: usize,
    image_idx: usize,
    image_name: String,
    image_rgba: Vec<u8>,
    source: Vec<f32>,
    mask: Vec<f32>,
    result: Vec<f32>,
    spectrum: Vec<Complex32>,
    brush: f32,
    dirty: bool,
    basis_dirty: bool,
    cursor: Option<(f64, f64)>,
    tex_source: Option<egui::TextureHandle>,
    tex_spec: Option<egui::TextureHandle>,
    tex_mask: Option<egui::TextureHandle>,
    tex_masked: Option<egui::TextureHandle>,
    tex_result: Option<egui::TextureHandle>,
    tex_basis: Option<egui::TextureHandle>,
    last_mask_xy: Option<(f32, f32)>,
    image_path: String,
    mask_path: String,
    status: String,
}

impl Fft2dApp {
    pub fn new() -> Self {
        let n = config::fft2d().size.clamp(32, 256).next_power_of_two();
        let mut s = Self {
            n,
            image_idx: 0,
            image_name: String::new(),
            image_rgba: Vec::new(),
            source: Vec::new(),
            mask: vec![1.0; n * n],
            result: Vec::new(),
            spectrum: Vec::new(),
            brush: (config::fft2d().brush.initial as f32).clamp(1.0, 32.0),
            dirty: true,
            basis_dirty: true,
            cursor: None,
            tex_source: None,
            tex_spec: None,
            tex_mask: None,
            tex_masked: None,
            tex_result: None,
            tex_basis: None,
            last_mask_xy: None,
            image_path: String::new(),
            mask_path: String::new(),
            status: "Left-drag mask to restore pass-through · right-drag or Shift-drag erases".into(),
        };
        s.load_image_bytes(IMAGES[0].1);
        s.image_name = IMAGES[0].0.to_string();
        s
    }

    fn decode_to_rgba(bytes: &[u8], n: usize) -> Option<Vec<u8>> {
        match image::load_from_memory(bytes) {
            Ok(img) => Some(
                img.resize_exact(n as u32, n as u32, image::imageops::FilterType::Triangle)
                    .to_rgba8()
                    .into_raw(),
            ),
            Err(_) => None,
        }
    }

    fn load_image_bytes(&mut self, bytes: &[u8]) {
        let n = self.n;
        match Self::decode_to_rgba(bytes, n) {
            Some(rgba) => {
                self.image_rgba = rgba;
                self.source = rgba_to_gray(&self.image_rgba, n);
                self.dirty = true;
            }
            None => self.status = "Could not decode that image (PNG expected).".into(),
        }
    }

    fn reset_image(&mut self) {
        self.mask = vec![1.0; self.n * self.n];
        let bytes = IMAGES[self.image_idx.min(IMAGES.len() - 1)].1;
        self.image_name = IMAGES[self.image_idx.min(IMAGES.len() - 1)].0.to_string();
        self.load_image_bytes(bytes);
        self.dirty = true;
    }

    fn apply_mask_preset(&mut self, idx: usize) {
        let n = self.n;
        let (name, bytes) = MASKS[idx.min(MASKS.len() - 1)];
        match Self::decode_to_rgba(bytes, n) {
            Some(rgba) => {
                self.mask = rgba_to_mask(&rgba, n);
                self.status = format!("Mask preset · {name}");
            }
            None => self.status = "Could not decode mask PNG".into(),
        }
        self.dirty = true;
    }

    fn compute(&mut self) {
        let n = self.n;
        let fft = Fft2d::new(n);
        let mut data = gray_to_complex(&self.source);
        fft.forward(&mut data);
        self.spectrum = data.clone();
        let inv = masked_inverse_real(&data, &self.mask, n, &fft);
        self.result = minmax_normalize(&inv);
        self.dirty = false;
        self.basis_dirty = true;
    }

    fn sync_textures(&mut self, ctx: &egui::Context) {
        if self.dirty {
            self.compute();
        }
        let n = self.n;
        let opts = egui::TextureOptions::NEAREST;
        let src = plane_to_rgba(&self.source);
        let spec = plane_to_rgba(&spectrum_display(&self.spectrum, n, None));
        let masked = plane_to_rgba(&spectrum_display(&self.spectrum, n, Some(&self.mask)));
        let res = plane_to_rgba(&self.result);
        let mut mask_rgba = Vec::with_capacity(n * n * 4);
        for &m in &self.mask {
            let g = (m.clamp(0.0, 1.0) * 255.0) as u8;
            mask_rgba.extend_from_slice(&[g, g, g, 255]);
        }
        let img = |bytes: &[u8]| egui::ColorImage::from_rgba_unmultiplied([n, n], bytes);
        if self.tex_source.is_none() {
            self.tex_source = Some(ctx.load_texture("fft-src", img(&src), opts));
            self.tex_spec = Some(ctx.load_texture("fft-spec", img(&spec), opts));
            self.tex_mask = Some(ctx.load_texture("fft-mask", img(&mask_rgba), opts));
            self.tex_masked = Some(ctx.load_texture("fft-masked", img(&masked), opts));
            self.tex_result = Some(ctx.load_texture("fft-result", img(&res), opts));
        } else {
            if let Some(t) = &mut self.tex_source { t.set(img(&src), opts); }
            if let Some(t) = &mut self.tex_spec { t.set(img(&spec), opts); }
            if let Some(t) = &mut self.tex_mask { t.set(img(&mask_rgba), opts); }
            if let Some(t) = &mut self.tex_masked { t.set(img(&masked), opts); }
            if let Some(t) = &mut self.tex_result { t.set(img(&res), opts); }
        }
        if self.basis_dirty || self.tex_basis.is_none() || self.dirty {
            let (cx, cy) = self.cursor.unwrap_or((0.5, 0.5));
            let basis = plane_to_rgba(&basis_wave(&self.spectrum, n, cx, cy));
            if self.cursor.is_none() {
                // Keep a neutral placeholder until the pointer visits the spectrum.
                let neutral = vec![10u8; n * n * 4];
                let _ = neutral;
            }
            if let Some(t) = &mut self.tex_basis {
                t.set(img(&basis), opts);
            } else {
                self.tex_basis = Some(ctx.load_texture("fft-basis", img(&basis), opts));
            }
            self.basis_dirty = false;
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::fft2d();
        let dropped: Vec<Vec<u8>> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| {
                    let name = f
                        .path()
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "dropped.png".into());
                    f.bytes().ok().map(|b| (name, b))
                })
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(name, bytes)| {
                    self.status = format!("Loaded dropped image · {name}");
                    bytes
                })
                .collect()
        });
        if let Some(bytes) = dropped.into_iter().next() {
            self.image_rgba = Self::decode_to_rgba(&bytes, self.n).unwrap_or_default();
            if !self.image_rgba.is_empty() {
                self.source = rgba_to_gray(&self.image_rgba, self.n);
                self.image_name = "dropped image".into();
                self.dirty = true;
            }
        }
        ui::app_header(
            ui,
            &cfg.title,
            "Real images · real mask presets · live inverse reconstruction · six live panels",
            ui::SKY,
        );
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(308.0, body_h),
                Layout::top_down(Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("fft2d-controls-mathnx")
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            ui.set_width(292.0);
                            ui::section_title(ui, "Original image");
                            egui::Grid::new("fft-images").num_columns(2).spacing([4.0, 3.0]).show(ui, |ui| {
                                for (i, (name, _)) in IMAGES.iter().enumerate() {
                                    if ui.selectable_label(self.image_idx == i, *name).clicked() {
                                        self.image_idx = i;
                                        self.image_name = (*name).to_string();
                                        let bytes = IMAGES[i].1;
                                        self.load_image_bytes(bytes);
                                    }
                                    if i % 2 == 1 { ui.end_row(); }
                                }
                            });
                            ui.label(egui::RichText::new(format!("Current: {}", self.image_name)).size(10.5).color(ui::MUTED));
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.image_path).hint_text("PNG file path…").desired_width(196.0));
                                if ui.button("Load").clicked() {
                                    match std::fs::read(self.image_path.trim()) {
                                        Ok(bytes) => {
                                            let name = std::path::Path::new(self.image_path.trim())
                                                .file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                                            if let Some(rgba) = Self::decode_to_rgba(&bytes, self.n) {
                                                self.image_rgba = rgba;
                                                self.source = rgba_to_gray(&self.image_rgba, self.n);
                                                self.image_name = name;
                                                self.dirty = true;
                                                self.status = format!("Loaded image · {}", self.image_path.trim());
                                            } else {
                                                self.status = "Could not decode image".into();
                                            }
                                        }
                                        Err(e) => self.status = format!("Image read failed: {e}"),
                                    }
                                }
                            });
                            ui.label(egui::RichText::new("Or drop a PNG anywhere on the window.").size(9.8).color(ui::MUTED));

                            ui::section_title(ui, "Transform size");
                            ui.horizontal(|ui| {
                                for &n in &[64usize, 128, 256] {
                                    if ui.selectable_label(self.n == n, format!("{n}×{n}")).clicked() && self.n != n {
                                        self.n = n;
                                        self.mask = vec![1.0; n * n];
                                        self.load_image_bytes(IMAGES[self.image_idx.min(IMAGES.len() - 1)].1);
                                        self.last_mask_xy = None;
                                    }
                                }
                            });
                            ui::section_title(ui, "Mask presets (PNG)");
                            for (i, (name, _)) in MASKS.iter().enumerate() {
                                if ui.button(*name).clicked() { self.apply_mask_preset(i); }
                            }
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.mask_path).hint_text("Mask PNG path…").desired_width(196.0));
                                if ui.button("Load").clicked() {
                                    match std::fs::read(self.mask_path.trim()) {
                                        Ok(bytes) => match Self::decode_to_rgba(&bytes, self.n) {
                                            Some(rgba) => {
                                                self.mask = rgba_to_mask(&rgba, self.n);
                                                self.dirty = true;
                                                self.status = "Loaded custom mask".into();
                                            }
                                            None => self.status = "Could not decode mask".into(),
                                        },
                                        Err(e) => self.status = format!("Mask read failed: {e}"),
                                    }
                                }
                            });
                            ui.add(egui::Slider::new(&mut self.brush, 1.0..=16.0).text("Brush radius (mask px)"));
                            ui.label(egui::RichText::new("Left-drag on the Mask panel paints pass-through (white); right-drag or Shift-drag erases. Hover the Spectrum panel to preview the sinusoidal basis function at that frequency. Frequencies are fftshifted; spectrum is log(|F|)/8.").size(10.0).color(ui::MUTED));
                            ui.add_space(8.0);
                            let rmse = (self.source.iter().zip(self.result.iter()).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / self.source.len().max(1) as f32).sqrt();
                            let pass_fraction = self.mask.iter().map(|m| *m as f64).sum::<f64>() / self.mask.len().max(1) as f64;
                            ui.label(egui::RichText::new(format!("Reconstruction RMSE: {:.4}", rmse)).size(11.5).color(ui::SKY));
                            ui.label(egui::RichText::new(format!("Mask pass-through: {:.1}% of frequency bins", pass_fraction * 100.0)).size(10.5).color(ui::MUTED));
                            ui.label(egui::RichText::new(format!("Brush: {:.1} px · grid {}×{} · {} spectral bins", self.brush, self.n, self.n, self.n * self.n)).size(10.0).color(ui::MUTED));
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new(&cfg.description).size(10.2).color(ui::MUTED));
                            if !self.status.is_empty() {
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new(&self.status).size(10.0).color(ui::TEAL));
                            }
                        });
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                self.sync_textures(ctx);
                let avail_w = ui.available_width().max(420.0);
                let avail_h = ui.available_height().max(420.0);
                let gap = 10.0;
                let label_h = 18.0;
                let cols: usize = if avail_w > avail_h * 1.15 { 3 } else { 2 };
                let rows: usize = (6 + cols - 1) / cols;
                let cell_w = (avail_w - (cols as f32 - 1.0) * gap) / cols as f32;
                let cell_h = (avail_h - rows as f32 * label_h - (rows as f32 - 1.0) * gap) / rows as f32;
                let cell = cell_w.min(cell_h).max(90.0);
                let cell_h = cell;
                let grid_w = cols as f32 * cell + (cols as f32 - 1.0) * gap;
                let (resp, p, rect) = ui::canvas(ui, Vec2::new(avail_w, avail_h), Sense::hover());
                let _ = resp;
                let titles = [
                    cfg.headings.original.as_str(),
                    cfg.headings.spectral.as_str(),
                    cfg.headings.mask.as_str(),
                    cfg.headings.masked.as_str(),
                    cfg.headings.result.as_str(),
                    cfg.headings.basis.as_str(),
                ];
                let mut rects: Vec<Rect> = Vec::with_capacity(6);
                let x0 = rect.center().x - grid_w * 0.5;
                let grid_h = rows as f32 * cell_h + (rows as f32 - 1.0) * (gap + label_h);
                let y0 = rect.top() + ((rect.height() - grid_h) * 0.5).max(0.0) + label_h;
                for i in 0..6 {
                    let col = i % cols;
                    let row = i / cols;
                    let x = x0 + col as f32 * (cell + gap);
                    let y = y0 + row as f32 * (cell_h + label_h + gap);
                    rects.push(Rect::from_min_size(Pos2::new(x, y), Vec2::new(cell, cell_h)));
                }
                // Mask and spectrum panel indices depend on the grid order (row-major):
                let mask_idx = 2usize;
                let spec_idx = 1usize;
                let texs = [&self.tex_source, &self.tex_spec, &self.tex_mask, &self.tex_masked, &self.tex_result, &self.tex_basis];
                for i in 0..6 {
                    let r = rects[i];
                    p.rect_filled(r.expand(3.0), 5.0, ui::c(0x0D1424));
                    if let Some(t) = texs[i] {
                        let tint = if i == 5 && self.cursor.is_none() {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 35)
                        } else {
                            Color32::WHITE
                        };
                        p.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
                    }
                    p.rect_stroke(r, 0.0, Stroke::new(1.0, if i == 2 { ui::ORANGE } else if i == 3 { ui::SKY } else { ui::BORDER }), egui::StrokeKind::Outside);
                    ui::text(&p, r.left(), r.top() - 14.0, Align2::LEFT_TOP, titles[i], 10.8, ui::TEXT);
                }
                let mask_rect = rects[mask_idx];
                let spec_rect = rects[spec_idx];
                let response = ui.interact(mask_rect, ui.scope_id().with("fft2d-mask-paint"), Sense::click_and_drag());
                let spec_resp = ui.interact(spec_rect, ui.scope_id().with("fft2d-spectrum-hover"), Sense::hover());
                let mut update_cursor = |pos: Pos2| {
                    let u = ((pos.x - spec_rect.left()) / spec_rect.width()).clamp(0.0, 0.9999) as f64;
                    let v = ((pos.y - spec_rect.top()) / spec_rect.height()).clamp(0.0, 0.9999) as f64;
                    if self.cursor != Some((u, v)) {
                        self.cursor = Some((u, v));
                        self.basis_dirty = true;
                    }
                };
                if let Some(pos) = spec_resp.hover_pos() { update_cursor(pos); }
                if ctx.input(|i| i.pointer.secondary_down()) || ctx.input(|i| i.modifiers.shift) {
                    // erasing handled below
                }
                if response.dragged() || response.clicked() || response.drag_started() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        let u = ((pos.x - mask_rect.left()) / mask_rect.width()).clamp(0.0, 0.9999);
                        let v = ((pos.y - mask_rect.top()) / mask_rect.height()).clamp(0.0, 0.9999);
                        let px = u as f32 * self.n as f32;
                        let py = v as f32 * self.n as f32;
                        let erase = ctx.input(|i| i.pointer.secondary_down() || i.modifiers.shift);
                        let value = if erase { 0.0 } else { 1.0 };
                        let from = self.last_mask_xy.unwrap_or((px, py));
                        paint_mask_segment(&mut self.mask, self.n, from, (px, py), self.brush, value);
                        self.last_mask_xy = Some((px, py));
                        self.dirty = true;
                        self.basis_dirty = true;
                        if let Some(sp) = response.hover_pos() {
                            let _ = sp;
                        }
                    }
                } else {
                    self.last_mask_xy = None;
                }
                let _ = Align::Min;
            });
        });
    }
}
