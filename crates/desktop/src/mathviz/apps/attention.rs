//! Attention - transformer attention as arcs, an adjacency matrix or a text
//! heatmap over four precomputed passages (assets/attention/*.json).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use mathnx_math::config;
use serde::Deserialize;
use std::sync::Arc;

const CAT_COLORS: [u32; 8] = [0xFF2DAA, 0x00DCFF, 0x00F58C, 0xFFC800, 0xB455FF, 0xFF4155, 0x8CA0B9, 0xFFFFFF];
const CAT_NAMES: [&str; 8] = ["Coreference", "Syntactic Dependency", "Modification", "Semantic Association", "Discourse & Logic", "Poetic & Prosody", "None", "Self"];

#[derive(Deserialize)]
struct Compact {
    words: Vec<String>,
    text_size: f64,
    i0: Vec<usize>,
    i1: Vec<usize>,
    score: Vec<f64>,
    cat: Vec<u8>,
}

struct TextData {
    words: Vec<String>,
    breaks: Vec<usize>,
    text_size: f64,
    n: usize,
    score: Vec<f32>,
    cat: Vec<u8>,
    related: Vec<Vec<(usize, f32, u8)>>,
    relations: Vec<(usize, usize, f32, u8)>,
    counts: [usize; 8],
    author: String,
    description: String,
}

impl TextData {
    fn parse(raw: &str, author: &str, description: &str) -> Result<Self, String> {
        let c: Compact = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        let n = c.words.len();
        let mut words = Vec::with_capacity(n);
        let mut breaks = Vec::with_capacity(n);
        for w in &c.words {
            breaks.push(w.chars().filter(|&ch| ch == '*').count());
            words.push(w.chars().filter(|&ch| ch != '*').collect::<String>());
        }
        let mut score = vec![0.0f32; n * n];
        let mut cat = vec![6u8; n * n];
        for i in 0..n {
            score[i * n + i] = 1.0;
            cat[i * n + i] = 7;
        }
        for k in 0..c.i0.len() {
            let (a, b) = (c.i0[k], c.i1[k]);
            if a < n && b < n {
                score[a * n + b] = c.score.get(k).copied().unwrap_or(0.0) as f32;
                cat[a * n + b] = c.cat.get(k).copied().unwrap_or(6).min(6);
            }
        }
        let mut counts = [0usize; 8];
        for &cc in &cat {
            counts[(cc as usize).min(7)] += 1;
        }
        let mut relations = Vec::new();
        for k in 0..c.i0.len() {
            let (a, b) = (c.i0[k], c.i1[k]);
            if a < n && b < n && a != b {
                let sc = c.score.get(k).copied().unwrap_or(0.0) as f32;
                if sc > 0.0 {
                    relations.push((a, b, sc, c.cat.get(k).copied().unwrap_or(6).min(6)));
                }
            }
        }
        relations.sort_by(|x, y| y.2.partial_cmp(&x.2).unwrap_or(std::cmp::Ordering::Equal));
        let mut related = vec![Vec::new(); n];
        for h in 0..n {
            for w in 0..n {
                related[h].push((w, score[w * n + h], cat[w * n + h]));
            }
        }
        Ok(Self {
            words,
            breaks,
            text_size: if c.text_size > 0.0 { c.text_size } else { 18.0 },
            n,
            score,
            cat,
            related,
            relations,
            counts,
            author: author.to_string(),
            description: description.to_string(),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View { Arcs, Matrix, Text }

pub struct AttentionApp {
    texts: Vec<Arc<TextData>>,
    names: Vec<String>,
    text_idx: usize,
    view: View,
    widths: Vec<f64>,
    widths_for: usize,
    hover: Option<usize>,
    pinned: Option<usize>,
    mat_hover: Option<(usize, usize)>,
    mat_tex: Option<egui::TextureHandle>,
    mat_tex_for: usize,
    arcs_zoom: f64,
    arcs_pan: f64,
    mat_zoom: f64,
    mat_pan: (f64, f64),
    show_docs: bool,
    stitched: bool,
}

impl AttentionApp {
    pub fn new() -> Self {
        let cfg = config::attention();
        let files = [
            include_str!("../../../../../assets/mathviz/attention/intro.json"),
            include_str!("../../../../../assets/mathviz/attention/one_hundred.json"),
            include_str!("../../../../../assets/mathviz/attention/poem.json"),
            include_str!("../../../../../assets/mathviz/attention/yesterday.json"),
        ];
        let mut texts = Vec::new();
        for (i, t) in cfg.texts.iter().enumerate() {
            let raw = files.get(i).copied().unwrap_or(files[0]);
            texts.push(Arc::new(TextData::parse(raw, &t.author, &t.description).unwrap_or_else(|_| TextData::parse(files[0], "", "").unwrap())));
        }
        let names: Vec<String> = cfg.texts.iter().map(|t| t.name.clone()).collect();
        Self {
            texts,
            names,
            text_idx: 0,
            view: View::Arcs,
            widths: Vec::new(),
            widths_for: usize::MAX,
            hover: None,
            pinned: None,
            mat_hover: None,
            mat_tex: None,
            mat_tex_for: usize::MAX,
            arcs_zoom: 1.0,
            arcs_pan: 0.0,
            mat_zoom: 1.0,
            mat_pan: (0.0, 0.0),
            show_docs: false,
            stitched: false,
        }
    }

    fn ensure_widths(&mut self, ctx: &egui::Context) {
        let d = &self.texts[self.text_idx];
        if self.widths_for == self.text_idx && self.widths.len() == d.n { return; }
        let words = d.words.clone();
        self.widths = ctx.fonts_mut(|f| {
            words.iter().map(|w| {
                let gal = f.layout_no_wrap(format!("{w} "), FontId::proportional(12.0), Color32::WHITE);
                gal.size().x as f64
            }).collect()
        });
        self.widths_for = self.text_idx;
    }

    fn ensure_matrix_texture(&mut self, ctx: &egui::Context) {
        let d = &self.texts[self.text_idx];
        if self.mat_tex_for == self.text_idx && self.mat_tex.is_some() { return; }
        let n = d.n;
        let mut rgba = vec![0u8; n * n * 4];
        for y in 0..n {
            for x in 0..n {
                let s = d.score[x * n + y].clamp(0.0, 1.0);
                let c = ui::c(CAT_COLORS[(d.cat[x * n + y] as usize).min(7)]);
                let a = if x == y { 0.9 } else { (s.powf(0.6) * 0.95) as f32 };
                let br = 10.0 + 22.0 * a;
                let rr = (br + c.r() as f32 * a).min(255.0) as u8;
                let gg = (br + c.g() as f32 * a).min(255.0) as u8;
                let bb = (br + c.b() as f32 * a).min(255.0) as u8;
                let o = (y * n + x) * 4;
                rgba[o] = rr; rgba[o + 1] = gg; rgba[o + 2] = bb; rgba[o + 3] = 255;
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([n, n], &rgba);
        self.mat_tex = Some(ctx.load_texture("attention-matrix", img, egui::TextureOptions::NEAREST));
        self.mat_tex_for = self.text_idx;
    }

    fn hover_hud(&self, h: usize) -> String {
        let d = &self.texts[self.text_idx];
        let mut rels: Vec<(usize, f32, u8)> = d.related[h].iter().copied().filter(|&(w, s, _)| w != h && s > 0.01).collect();
        rels.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut s = format!("{} - top attention relations", d.words[h]);
        for (w, sc, c) in rels.into_iter().take(6) {
            s.push_str(&format!("\n  {}  {:.2}  [{}]", d.words[w], sc, CAT_NAMES[(c as usize).min(7)]));
        }
        s
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.ensure_widths(ctx);
        if self.view == View::Matrix { self.ensure_matrix_texture(ctx); }
        let cfg = config::attention();
        let d = self.texts[self.text_idx].clone();
        ui::app_header(ui, "Attention", "Arcs, adjacency matrix and text heatmap over precomputed transformer attention", ui::GOLD);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(320.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(304.0);
                    ui::section_title(ui, "Passage");
                    for (i, n) in self.names.iter().enumerate() {
                        if ui.selectable_label(self.text_idx == i, n).clicked() && self.text_idx != i {
                            self.text_idx = i; self.hover = None; self.pinned = None; self.mat_hover = None; self.widths_for = usize::MAX;
                        }
                    }
                    let d = &self.texts[self.text_idx];
                    ui.label(egui::RichText::new(format!("{} · {}", d.author, d.description)).size(11.0).color(ui::TEAL));
                    ui::section_title(ui, "View");
                    ui.horizontal(|ui| {
                        for (v, name) in [(View::Arcs, "arcs"), (View::Matrix, "matrix"), (View::Text, "text")] {
                            if ui.selectable_label(self.view == v, name).clicked() { self.view = v; self.hover = None; self.mat_hover = None; }
                        }
                    });
                    ui::section_title(ui, "Categories");
                    ui.label(egui::RichText::new(format!("{} words · {} relations", d.n, d.counts.iter().sum::<usize>())).size(10.5).color(ui::MUTED));
                    for (k, name) in CAT_NAMES.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let (r, g, b) = ((CAT_COLORS[k] >> 16) as u8, (CAT_COLORS[k] >> 8) as u8, CAT_COLORS[k] as u8);
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.5, Color32::from_rgb(r, g, b));
                            ui.label(egui::RichText::new(*name).size(11.0).color(ui::TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(egui::RichText::new(format!("{}", d.counts[k])).monospace().size(10.5).color(ui::MUTED));
                            });
                        });
                    }
                    if ui.button("Documentation").clicked() { self.show_docs = true; }
                    ui.add_space(6.0);
                    match self.view {
                        View::Text => { ui.label(egui::RichText::new("Hover a word to tint every other word by its relation to it. The text auto-fits and keeps its stanza breaks.").size(10.5).color(ui::MUTED)); }
                        View::Arcs => {
                            ui.label(egui::RichText::new("All attention relations are drawn as arcs above the baseline. Drag horizontally to pan, use the wheel to zoom, hover or click a word to emphasise the relations that drive it.").size(10.5).color(ui::MUTED));
                            ui.horizontal(|ui| {
                                if ui.button("Reset arcs view").clicked() { self.arcs_zoom = 1.0; self.arcs_pan = 0.0; }
                                ui.label(egui::RichText::new(format!("zoom {:.2}x", self.arcs_zoom)).size(10.0).color(ui::MUTED));
                            });
                        }
                        View::Matrix => {
                            ui.label(egui::RichText::new("Rows are source words, columns target words. Drag to pan, use the wheel to zoom, hover cells for the score, category and word pair; double-click resets.").size(10.5).color(ui::MUTED));
                            ui.horizontal(|ui| {
                                if ui.button("Reset matrix view").clicked() { self.mat_zoom = 1.0; self.mat_pan = (0.0, 0.0); }
                                ui.label(egui::RichText::new(format!("zoom {:.2}x", self.mat_zoom)).size(10.0).color(ui::MUTED));
                            });
                        }
                    };
                    if let Some(vd) = cfg.views.iter().find(|v| v.id == match self.view { View::Arcs => "arcs", View::Matrix => "matrix", View::Text => "text" }) {
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(&vd.description).size(9.8).color(ui::MUTED));
                        ui.label(egui::RichText::new(&vd.instructions).size(9.5).color(ui::ca(0x94A3B8, 180)));
                    }
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let size = Vec2::new(ui.available_width().max(400.0), ui.available_height().max(400.0));
                let (resp, p, rect) = ui::canvas(ui, size, Sense::click_and_drag());
                p.rect_filled(rect, 8.0, ui::c(0x0B0F19));
                p.rect_stroke(rect, 8.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
                let pointer = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
                match self.view {
                    View::Text => {
                        let margin = 28.0f32;
                        let avail_h = (rect.height() - margin * 2.0 - 24.0).max(80.0);
                        let mut font_size = d.text_size as f32;
                        let mut layout: Vec<(Pos2, f32, f32)> = Vec::new(); // top-left x, y, width, line_h stored via tuple
                        let mut line_h = 0.0f32;
                        loop {
                            let scale = (font_size / 12.0) as f64;
                            let lh = font_size * 1.55;
                            let step = lh + 3.0;
                            let mut x = rect.left() + margin;
                            let mut line = 0usize;
                            layout.clear();
                            for i in 0..d.n {
                                let w = (self.widths.get(i).copied().unwrap_or(30.0) * scale) as f32;
                                if x + w > rect.right() - margin && x > rect.left() + margin {
                                    x = rect.left() + margin;
                                    line += 1;
                                }
                                layout.push((Pos2::new(x, rect.top() + margin + line as f32 * step), w, lh));
                                x += w;
                                let breaks = d.breaks[i].max(0);
                                if breaks > 0 { x = rect.left() + margin; line += breaks; }
                            }
                            let total_h = (line + 1) as f32 * step;
                            line_h = lh;
                            if total_h <= avail_h || font_size <= 8.0 { break; }
                            font_size = (font_size * (avail_h / total_h) * 0.995).max(8.0);
                        }
                        let total_h = layout.last().map(|(pos, _, _)| pos.y - rect.top() + line_h).unwrap_or(0.0);
                        let shift = ((rect.height() - 24.0 - total_h) * 0.5).max(margin + 4.0) - margin;
                        // hover
                        let hovered = pointer.and_then(|pos| {
                            layout.iter().position(|&(wp, w, h)| {
                                pos.x >= wp.x && pos.x <= wp.x + w && pos.y >= wp.y + shift - 2.0 && pos.y <= wp.y + shift + h
                            })
                        });
                        self.hover = hovered;
                        if resp.clicked() {
                            self.pinned = if hovered.is_some() && self.pinned != hovered { hovered } else { None };
                        }
                        let focus = self.pinned.or(self.hover);
                        // highlight backgrounds from focus relations
                        if let Some(h) = focus {
                            for (i, &(wp, w, lh)) in layout.iter().enumerate() {
                                let (_, s, c) = d.related[h][i];
                                if s > 0.01 {
                                    let col = ui::c(CAT_COLORS[(c as usize).min(7)]);
                                    let alpha = (s.clamp(0.0, 1.0).powf(0.7) * 235.0) as u8;
                                    p.rect_filled(Rect::from_min_size(Pos2::new(wp.x - 2.0, wp.y + shift - 2.0), Vec2::new(w + 2.0, lh + 2.0)), 3.0, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha));
                                }
                                let _ = i;
                            }
                        }
                        let font = FontId::proportional(font_size);
                        for (i, &(wp, _w, _lh)) in layout.iter().enumerate() {
                            let (_, s, _c) = focus.map(|h| d.related[h][i]).unwrap_or((0, 0.0, 6));
                            let col = if focus.is_some() && s > 0.25 { Color32::from_rgb(8, 12, 20) } else if focus == Some(i) { Color32::from_rgb(8, 12, 20) } else { ui::TEXT };
                            p.text(Pos2::new(wp.x, wp.y + shift), Align2::LEFT_TOP, &d.words[i], font.clone(), col);
                        }
                        if let Some(h) = focus {
                            let (wp, w, lh) = layout[h];
                            p.rect_stroke(Rect::from_min_size(Pos2::new(wp.x - 2.0, wp.y + shift - 2.0), Vec2::new(w + 2.0, lh + 2.0)), 3.0, Stroke::new(2.0, ui::GOLD), egui::StrokeKind::Outside);
                        }
                        ui::text(&p, rect.left() + 16.0, rect.bottom() - 16.0, Align2::LEFT_CENTER, "text: hover a word to reveal the relations that shape it", 11.0, ui::MUTED);
                        if let Some(h) = focus {
                            self.draw_hud(&p, rect, &self.hover_hud(h));
                        }
                    }
                    View::Arcs => {
                        if resp.hovered() {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll.abs() > 0.01 {
                                self.arcs_zoom = (self.arcs_zoom * (scroll as f64 * 0.0014).exp()).clamp(0.5, 6.0);
                            }
                        }
                        if resp.dragged() {
                            let d = ui.input(|i| i.pointer.delta());
                            self.arcs_pan += d.x as f64;
                        }
                        if resp.double_clicked() {
                            self.arcs_zoom = 1.0;
                            self.arcs_pan = 0.0;
                        }
                        let margin = 22.0f32;
                        let total_w: f64 = self.widths.iter().sum::<f64>().max(1.0);
                        let scale_f = (((rect.width() - margin * 2.0) as f64 / total_w * 12.0) * self.arcs_zoom).clamp(3.0, 60.0);
                        let scale = scale_f as f32;
                        let mut xs = Vec::with_capacity(d.n);
                        let total_px = (total_w * scale_f / 12.0) as f32;
                        let mut x = rect.center().x - total_px * 0.5 + self.arcs_pan as f32;
                        let baseline = rect.center().y + 18.0;
                        for i in 0..d.n {
                            let w = (self.widths[i] * scale_f / 12.0) as f32;
                            xs.push((x, w));
                            x += w;
                        }
                        let hovered = pointer.and_then(|pos| {
                            xs.iter().position(|&(wx, w)| pos.x >= wx && pos.x <= wx + w && pos.y >= baseline - scale * 1.9 && pos.y <= baseline + 10.0)
                        });
                        self.hover = hovered;
                        if resp.clicked() {
                            self.pinned = if hovered.is_some() && self.pinned != hovered { hovered } else { None };
                        }
                        let focus = self.pinned.or(self.hover);
                        let max_height = (baseline - rect.top() - 24.0).max(20.0);
                        let threshold = 0.03 + d.n as f32 / 600.0;
                        let mut drawn = 0usize;
                        for &(src, dst, sc, cat) in &d.relations {
                            if sc < threshold || drawn >= 1100 {
                                break;
                            }
                            let (x0, w0) = xs[src];
                            let (x1, w1) = xs[dst];
                            if (x0 + w0 < rect.left() && x1 + w1 < rect.left()) || (x0 > rect.right() && x1 > rect.right()) {
                                continue;
                            }
                            let xa = x0 + w0 * 0.5;
                            let xb = x1 + w1 * 0.5;
                            if (xa - xb).abs() < 1.0 {
                                continue;
                            }
                            let height = ((xa - xb).abs() * 0.5).min(max_height);
                            let col = ui::c(CAT_COLORS[(cat as usize).min(7)]);
                            let alpha = ((sc * 0.85 + 0.08).clamp(0.0, 1.0) * 190.0) as u8;
                            let stroke_col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
                            let mut pts = Vec::with_capacity(18);
                            for k in 0..=16 {
                                let t = k as f32 / 16.0;
                                let xx = xa + (xb - xa) * t;
                                let yy = baseline - 6.0 - (std::f32::consts::PI * t).sin() * height;
                                pts.push(Pos2::new(xx, yy));
                            }
                            p.add(Shape::line(pts, Stroke::new(0.55 + sc * 2.6, stroke_col)));
                            drawn += 1;
                        }
                        if let Some(h) = focus {
                            let hx = xs[h].0 + xs[h].1 * 0.5;
                            for (w, s, c) in &d.related[h] {
                                if *w == h || *s <= 0.015 {
                                    continue;
                                }
                                let wx = xs[*w].0 + xs[*w].1 * 0.5;
                                let height = ((hx - wx).abs() * 0.5).min(max_height);
                                let col = ui::c(CAT_COLORS[(*c as usize).min(7)]);
                                let alpha = (110.0 + 145.0 * s.clamp(0.0, 1.0)) as u8;
                                let mut pts = Vec::with_capacity(22);
                                for k in 0..=20 {
                                    let t = k as f32 / 20.0;
                                    let xx = wx + (hx - wx) * t;
                                    let yy = baseline - 6.0 - (std::f32::consts::PI * t).sin() * height;
                                    pts.push(Pos2::new(xx, yy));
                                }
                                p.add(Shape::line(pts, Stroke::new(1.2 + s * 3.2, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha))));
                                if *s > 0.08 {
                                    p.circle_filled(Pos2::new(wx, baseline - 12.0), 2.2 + s * 2.4, col);
                                }
                            }
                            p.line_segment([Pos2::new(hx, baseline + 4.0), Pos2::new(hx, rect.top() + 20.0)], Stroke::new(1.0, ui::ca(0x94A3B8, 70)));
                        }
                        p.line_segment([Pos2::new(rect.left() + margin, baseline + 8.0), Pos2::new(rect.right() - margin, baseline + 8.0)], Stroke::new(1.0, ui::BORDER));
                        let font = FontId::proportional(scale);
                        for i in 0..d.n {
                            let (wx, w) = xs[i];
                            if wx + w < rect.left() || wx > rect.right() {
                                continue;
                            }
                            let is_focus = focus == Some(i);
                            if is_focus {
                                p.rect_filled(Rect::from_min_size(Pos2::new(wx - 1.0, baseline - scale * 1.25), Vec2::new(w + 2.0, scale * 1.7)), 3.0, ui::GOLD);
                            }
                            p.text(Pos2::new(wx, baseline), Align2::LEFT_BOTTOM, &d.words[i], font.clone(), if is_focus { ui::c(0x0B1220) } else { ui::TEXT });
                        }
                        ui::text(&p, rect.left() + 16.0, rect.bottom() - 16.0, Align2::LEFT_CENTER, format!("arcs: {} relations drawn · drag to pan · wheel to zoom · hover or click a word · double-click resets", drawn), 11.0, ui::MUTED);
                        if let Some(h) = focus { self.draw_hud(&p, rect, &self.hover_hud(h)); }
                    }
                    View::Matrix => {
                        let base_side = rect.width().min(rect.height()) * 0.84;
                        let side = base_side * self.mat_zoom as f32;
                        let board = Rect::from_center_size(
                            Pos2::new(rect.center().x + self.mat_pan.0 as f32, rect.center().y + self.mat_pan.1 as f32),
                            Vec2::splat(side),
                        );
                        if let Some(t) = &self.mat_tex {
                            p.image(t.id(), board, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        }
                        p.rect_stroke(board, 0.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Outside);
                        let cell = pointer.and_then(|pos| {
                            if board.contains(pos) {
                                let ux = (pos.x - board.left()) / board.width();
                                let uy = (pos.y - board.top()) / board.height();
                                let x = ((ux * d.n as f32).floor() as usize).min(d.n - 1);
                                let y = ((uy * d.n as f32).floor() as usize).min(d.n - 1);
                                Some((x, y))
                            } else {
                                None
                            }
                        });
                        self.mat_hover = cell;
                        if resp.dragged() {
                            let delta = ui.input(|i| i.pointer.delta());
                            self.mat_pan.0 += delta.x as f64;
                            self.mat_pan.1 += delta.y as f64;
                        }
                        if resp.hovered() {
                            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                            if scroll.abs() > 0.01 {
                                let old = self.mat_zoom;
                                let new = (old * (scroll as f64 * 0.0014).exp()).clamp(0.35, 8.0);
                                if let Some(pos) = pointer {
                                    let c = rect.center();
                                    let bx = c.x as f64 + ((pos.x - c.x) as f64 - self.mat_pan.0) / old;
                                    let by = c.y as f64 + ((pos.y - c.y) as f64 - self.mat_pan.1) / old;
                                    self.mat_pan.0 = pos.x as f64 - c.x as f64 - (bx - c.x as f64) * new;
                                    self.mat_pan.1 = pos.y as f64 - c.y as f64 - (by - c.y as f64) * new;
                                    self.mat_zoom = new;
                                }
                            }
                        }
                        if resp.double_clicked() {
                            self.mat_zoom = 1.0;
                            self.mat_pan = (0.0, 0.0);
                        }
                        if let Some((x, y)) = cell {
                            let cw = board.width() / d.n as f32;
                            let r = Rect::from_min_size(Pos2::new(board.left() + x as f32 * cw, board.top() + y as f32 * cw), Vec2::splat(cw.max(1.0)));
                            p.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
                            let s = d.score[x * d.n + y];
                            let c = d.cat[x * d.n + y] as usize;
                            let hud = format!("{} -> {}\nscore {:.3} · {}", d.words[x], d.words[y], s, CAT_NAMES[c.min(7)]);
                            self.draw_hud(&p, rect, &hud);
                        }
                        ui::text(&p, rect.left() + 16.0, rect.bottom() - 16.0, Align2::LEFT_CENTER, "matrix: rows -> columns · drag to pan · wheel to zoom · hover cells for details · double-click resets", 11.0, ui::MUTED);
                    }
                }
            });
        });
        let ctx2 = ui.ctx().clone();
        self.draw_docs(&ctx2);
    }

    fn draw_docs(&mut self, ctx: &egui::Context) {
        if !self.show_docs {
            return;
        }
        let cfg = config::attention();
        let mut open = true;
        let mut close = false;
        egui::Window::new(&cfg.labels.doc_title)
            .collapsible(false)
            .resizable(true)
            .default_width(520.0)
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(&cfg.labels.doc_intro).size(11.5).color(ui::TEXT));
                    for m in &cfg.labels.doc_modes {
                        ui.label(egui::RichText::new(format!("• {m}")).size(11.0).color(ui::MUTED));
                    }
                    ui.label(egui::RichText::new(&cfg.labels.doc_categories).size(11.0).color(ui::TEXT));
                    for (k, cat) in cfg.categories.iter().enumerate() {
                        let col = ui::c(CAT_COLORS[k.min(7)]);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                            ui.painter().circle_filled(r.center(), 4.0, col);
                            ui.label(egui::RichText::new(&cat.label).strong().size(11.0).color(ui::TEXT));
                            ui.label(egui::RichText::new(&cat.meaning).size(10.5).color(ui::MUTED));
                        });
                    }
                });
                if ui.button(&cfg.labels.close).clicked() {
                    close = true;
                }
            });
        self.show_docs = open && !close;
    }

    fn draw_hud(&self, p: &egui::Painter, rect: Rect, text: &str) {
        let lines: Vec<&str> = text.lines().collect();
        let w = 250.0f32.min(rect.width() - 24.0);
        let h = 16.0 + lines.len() as f32 * 16.0;
        let r = Rect::from_min_size(Pos2::new(rect.right() - w - 12.0, rect.top() + 12.0), Vec2::new(w, h));
        p.rect_filled(r, 7.0, ui::ca(0x0B1220, 235));
        p.rect_stroke(r, 7.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        for (i, line) in lines.iter().enumerate() {
            p.text(Pos2::new(r.left() + 10.0, r.top() + 8.0 + i as f32 * 16.0), Align2::LEFT_TOP, *line, if i == 0 { FontId::proportional(12.0) } else { FontId::monospace(10.5) }, if i == 0 { ui::GOLD } else { ui::TEXT });
        }
        let _ = self.stitched;
    }
}
