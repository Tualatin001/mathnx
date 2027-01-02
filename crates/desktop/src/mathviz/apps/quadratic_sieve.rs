//! Quadratic Sieve — interactive visualisation of the quadratic sieve over
//! x² − N: CPU software renderer equivalent to the WebGL shader, prime-by-prime
//! sieving with residue highlighting, smooth-relation detection, hover tooltip,
//! auto-sieve, help and GF(2) factorisation via mathnx_math::sieve::analyze.
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::sieve::{analyze, get_sieve_residues, isqrt, primes_up_to, LinalgError};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};
use std::sync::OnceLock;

fn primes_cached(limit: usize) -> &'static Vec<u32> {
    static PRIMES: OnceLock<Vec<u32>> = OnceLock::new();
    PRIMES.get_or_init(|| primes_up_to(limit))
}
fn parse_positive_bigint(text: &str) -> Option<BigInt> {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value = BigInt::parse_bytes(trimmed.as_bytes(), 10)?;
    if value > BigInt::zero() { Some(value) } else { None }
}
fn ln_abs_bigint(v: &BigInt) -> f64 {
    if v.is_zero() {
        return 0.0;
    }
    let s = v.magnitude().to_string();
    if s.len() <= 300 {
        return (s.parse::<f64>().unwrap_or(1.0)).ln();
    }
    let lead: f64 = s[..16].parse().unwrap_or(1.0);
    lead.ln() + (s.len() - 16) as f64 * std::f64::consts::LN_10
}

#[derive(Clone)]
enum LinalgResult {
    Working,
    Success { a: String, b: String, p: String, q: String, combined: usize },
    TooManyBad { bad: usize },
    Failed,
}

pub struct SieveApp {
    n_text: String,
    n: BigInt,
    base: BigInt,
    cell_size: usize,
    cell_text: String,
    n_error: String,
    cell_error: String,
    p_idx: usize,
    factor_base: Vec<i64>,
    relations: Vec<i64>,
    grid_w: usize,
    grid_h: usize,
    base_offset: i64,
    values: Vec<f32>,
    last_canvas: (f32, f32),
    tex: Option<egui::TextureHandle>,
    tex_dirty: bool,
    last_highlight: (u32, u32, u32),
    hover_loc: Option<i64>,
    hover_pos: Option<Pos2>,
    autosieve: bool,
    show_help: bool,
    linalg_open: bool,
    linalg: LinalgResult,
    last_auto_step: f64,
    status: String,
}

impl SieveApp {
    pub fn new() -> Self {
        let cfg = config::sieve();
        let n = BigInt::parse_bytes(cfg.default_n.as_bytes(), 10).unwrap_or_else(|| BigInt::from(8051u32));
        let base = isqrt(&n);
        let mut s = Self {
            n_text: cfg.default_n.clone(),
            n,
            base,
            cell_size: cfg.default_cell_size.clamp(cfg.cell_size_min, cfg.cell_size_max),
            cell_text: cfg.default_cell_size.to_string(),
            n_error: String::new(),
            cell_error: String::new(),
            p_idx: 0,
            factor_base: vec![-1],
            relations: Vec::new(),
            grid_w: 1,
            grid_h: 1,
            base_offset: 0,
            values: Vec::new(),
            last_canvas: (0.0, 0.0),
            tex: None,
            tex_dirty: true,
            last_highlight: (0, 0, 0),
            hover_loc: None,
            hover_pos: None,
            autosieve: false,
            show_help: true,
            linalg_open: false,
            linalg: LinalgResult::Working,
            last_auto_step: 0.0,
            status: String::new(),
        };
        s.rebuild_for_canvas(900.0, 600.0);
        s
    }
    fn reset_sieve(&mut self, w: f32, h: f32) {
        self.p_idx = 0;
        self.factor_base = vec![-1];
        self.relations.clear();
        self.hover_loc = None;
        self.hover_pos = None;
        self.prepare_grid(w, h);
    }
    fn prepare_grid(&mut self, sw: f32, sh: f32) {
        let sw = sw.max(80.0) as f64;
        let sh = sh.max(80.0) as f64;
        let cs = self.cell_size.max(1) as f64;
        let mut w = ((4.0 * sw / cs).ceil() as usize).max(8);
        let mut h = ((4.0 * sh / cs).ceil() as usize).max(8);
        if w * h > 60_000 {
            let f = (60_000.0 / (w * h) as f64).sqrt();
            w = ((w as f64 * f).floor() as usize).max(8);
            h = ((h as f64 * f).floor() as usize).max(8);
        }
        self.grid_w = w;
        self.grid_h = h;
        self.base_offset = (w as i64 * h as i64) / 2;
        self.values = vec![0.0f32; w * h];
        for idx in 0..w * h {
            let loc = idx as i64 - self.base_offset;
            let x = &self.base + BigInt::from(loc);
            let y = &x * &x - &self.n;
            self.values[idx] = ln_abs_bigint(&y.abs()) as f32;
        }
        self.last_canvas = (sw as f32, sh as f32);
        self.last_highlight = (0, 0, 0);
        self.tex_dirty = true;
    }
    fn rebuild_for_canvas(&mut self, w: f32, h: f32) {
        self.reset_sieve(w, h);
    }
    fn next_prime(&self, limit: usize) -> Option<u32> {
        primes_cached(limit).get(self.p_idx).copied()
    }
    fn sieve_step(&mut self) {
        let cfg = config::sieve();
        let primes = primes_cached(cfg.prime_limit);
        let Some(&p) = primes.get(self.p_idx) else { return; };
        let p64 = p as u64;
        let [t1, t2] = get_sieve_residues(&self.n, p, &self.base);
        if let (Some(a), Some(b)) = (t1, t2) {
            let log_p = (p as f32).ln();
            for (idx, v) in self.values.iter_mut().enumerate() {
                let loc = idx as i64 - self.base_offset;
                let r = loc.rem_euclid(p as i64) as u64;
                if r == a || r == b {
                    *v -= log_p;
                }
            }
            self.factor_base.push(p as i64);
            self.relations.clear();
            for (idx, v) in self.values.iter().enumerate() {
                if *v < 0.6 {
                    self.relations.push(idx as i64 - self.base_offset);
                }
            }
            self.tex_dirty = true;
        }
        self.p_idx += 1;
    }
    fn needed(&self) -> usize {
        let cfg = config::sieve();
        self.factor_base.len() + 1 + cfg.safety_margin
    }
    fn done(&self) -> bool {
        let cfg = config::sieve();
        self.relations.len() > self.factor_base.len() + cfg.safety_margin
    }
    fn finish_factorization(&mut self) {
        self.autosieve = false;
        self.linalg_open = true;
        let rels = self.relations.clone();
        let fb = self.factor_base.clone();
        let n = self.n.clone();
        let base = self.base.clone();
        self.linalg = match analyze(&rels, &fb, &n, &base) {
            Ok(f) => LinalgResult::Success {
                a: f.a.to_string(),
                b: f.b.to_string(),
                p: f.p.to_string(),
                q: f.q.to_string(),
                combined: f.combined,
            },
            Err(LinalgError::NoNontrivialFactor) => LinalgResult::Failed,
            Err(LinalgError::NoRelations { bad }) | Err(LinalgError::InsufficientRelations { bad }) => LinalgResult::TooManyBad { bad },
        };
    }

    fn build_texture(&mut self, ctx: &egui::Context) {
        if !self.tex_dirty {
            return;
        }
        let w = self.grid_w;
        let h = self.grid_h;
        let mut rgba = vec![0u8; w * h * 4];
        // Highlight the next prime's residue classes (or hovered cell).
        let next_p = self.next_prime(config::sieve().prime_limit);
        let hover = self.hover_loc;
        let mut hl_res = (0u32, 0u32, 0u32, 0.0f32); // prime, r1, r2, logp
        if let Some(p) = next_p {
            let [t1, t2] = get_sieve_residues(&self.n, p, &self.base);
            if let (Some(a), Some(b)) = (t1, t2) {
                hl_res = (p, a as u32, b as u32, (p as f32).ln());
            }
        }
        let hl_active = hl_res.0 != 0;
        for row in 0..h {
            let iy = h - 1 - row;
            for col in 0..w {
                let idx = iy * w + col;
                let loc = idx as i64 - self.base_offset;
                let value = self.values[idx];
                let (mut r, mut g, mut b, mut a) = if value < 0.6 {
                    (255.0f32, 0.0, 0.0, 0.98f32)
                } else {
                    let v = (value / 50.0).clamp(0.0, 1.0);
                    (v, v, v, 1.0)
                };
                if let Some(hl) = hover {
                    if hl == loc {
                        r = 0.4; g = 0.6; b = 0.9;
                    }
                } else if hl_active {
                    let r0 = loc.rem_euclid(hl_res.0 as i64) as u32;
                    if r0 == hl_res.1 || r0 == hl_res.2 {
                        let v = ((value - hl_res.3) / 50.0).clamp(0.0, 1.0);
                        r = v; g = v; b = v;
                    }
                }
                let o = (row * w + col) * 4;
                rgba[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
                rgba[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
                rgba[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
                rgba[o + 3] = (a.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
        let hl_key = (
            self.hover_loc.map(|l| l as u32).unwrap_or(hl_res.0),
            hl_res.1,
            hl_res.2,
        );
        let _ = self.last_highlight;
        if let Some(t) = &mut self.tex {
            t.set(img, egui::TextureOptions::NEAREST);
        } else {
            self.tex = Some(ctx.load_texture("sieve-grid", img, egui::TextureOptions::NEAREST));
        }
        self.last_highlight = hl_key;
        self.tex_dirty = false;
    }

    fn loc_from_pos(&self, rect: Rect, pos: Pos2) -> Option<i64> {
        if !rect.contains(pos) || self.grid_w == 0 || self.grid_h == 0 {
            return None;
        }
        let nx = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 0.9999);
        let ny = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 0.9999);
        let col = (nx * self.grid_w as f32) as usize;
        let row = (ny * self.grid_h as f32) as usize;
        let iy = self.grid_h - 1 - row;
        let idx = iy * self.grid_w + col;
        Some(idx as i64 - self.base_offset)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::sieve();
        let now = ctx.input(|i| i.time);
        // Auto sieve: run a few primes per frame until enough relations exist.
        if self.autosieve {
            if now - self.last_auto_step > 0.006 {
                self.last_auto_step = now;
                let mut budget = std::time::Instant::now();
                while self.autosieve && !self.done() && budget.elapsed().as_millis() < 8 {
                    let before = self.p_idx;
                    self.sieve_step();
                    if self.p_idx == before {
                        self.autosieve = false;
                        break;
                    }
                    if self.p_idx >= primes_cached(cfg.prime_limit).len() {
                        self.autosieve = false;
                        break;
                    }
                }
                if self.done() {
                    self.autosieve = false;
                }
            }
            ctx.request_repaint();
        }

        ui::app_header(ui, &cfg.title, "An interactive visualization of the quadratic sieve", ui::PINK);
        // Controls bar.
        let mut restart = false;
        egui::Frame::new().fill(ui::CARD).stroke(Stroke::new(1.0, ui::BORDER)).corner_radius(10.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("N =").strong().size(13.0).color(ui::TEXT));
                let n_edit = ui.add_enabled(!self.autosieve, egui::TextEdit::singleline(&mut self.n_text).font(FontId::monospace(13.0)).desired_width(180.0));
                if n_edit.changed() {
                    match parse_positive_bigint(&self.n_text) {
                        Some(v) => {
                            self.n = v;
                            self.base = isqrt(&self.n);
                            self.n_error.clear();
                            self.autosieve = false;
                            restart = true;
                            if self.n_text.trim().len() > 30 {
                                self.status = cfg.large_number.clone();
                            } else {
                                self.status.clear();
                            }
                        }
                        None => self.n_error = cfg.invalid_number.clone(),
                    }
                }
                ui.label(RichText::new("Cell size").size(11.0).color(ui::MUTED));
                let cell_edit = ui.add_enabled(!self.autosieve, egui::TextEdit::singleline(&mut self.cell_text).font(FontId::monospace(12.5)).desired_width(44.0));
                if cell_edit.changed() {
                    match self.cell_text.trim().parse::<i64>() {
                        Ok(v) if v >= cfg.cell_size_min as i64 && v <= cfg.cell_size_max as i64 => {
                            self.cell_size = v as usize;
                            self.cell_error.clear();
                            restart = true;
                        }
                        _ => self.cell_error = format!("{}–{}", cfg.cell_size_min, cfg.cell_size_max),
                    }
                }
                let p_display = self.next_prime(cfg.prime_limit).map(|p| p.to_string()).unwrap_or_else(|| "-".into());
                let sieve_btn = ui.add_enabled(!self.autosieve && self.p_idx < primes_cached(cfg.prime_limit).len(), egui::Button::new(RichText::new(format!("{}   p = {}", cfg.sieve_button, p_display)).strong().size(12.5)).fill(ui::PINK.linear_multiply(0.35)).stroke(Stroke::new(1.0, ui::PINK)));
                if sieve_btn.clicked() {
                    self.sieve_step();
                }
                let auto_resp = ui.add_enabled(true, egui::Checkbox::new(&mut self.autosieve, &cfg.auto_sieve));
                if auto_resp.changed() && self.autosieve {
                    self.sieve_step();
                    self.last_auto_step = now;
                }
                if ui.button("Help").clicked() {
                    self.show_help = true;
                }
            });
            if !self.n_error.is_empty() || !self.cell_error.is_empty() || !self.status.is_empty() {
                ui.horizontal(|ui| {
                    if !self.n_error.is_empty() { ui.colored_label(ui::c(0xF87171), &self.n_error); }
                    if !self.cell_error.is_empty() { ui.colored_label(ui::c(0xF87171), format!("Cell size must be in {}", self.cell_error)); }
                    if !self.status.is_empty() { ui.label(RichText::new(&self.status).size(10.5).color(ui::ORANGE)); }
                });
            }
            ui.horizontal(|ui| {
                let fb = self.factor_base.len();
                let needed = fb + 1 + cfg.safety_margin;
                let done = self.done();
                ui.label(RichText::new("Relations needed").size(10.5).color(ui::MUTED));
                ui.label(RichText::new(format!("{needed}")).monospace().strong().size(13.0).color(ui::TEXT));
                ui.separator();
                ui.label(RichText::new("Relations found").size(10.5).color(ui::MUTED));
                ui.label(RichText::new(format!("{}", self.relations.len())).monospace().strong().size(13.0).color(if done { ui::TEAL } else { ui::GOLD }));
                ui.separator();
                ui.label(RichText::new(format!("Factor base {}", fb)).size(10.5).color(ui::MUTED));
                ui.separator();
                if ui.add_enabled(done, egui::Button::new(RichText::new(&cfg.complete_factorization).strong().color(if done { ui::TEAL } else { ui::MUTED }))).clicked() {
                    self.finish_factorization();
                }
                if !done {
                    ui.label(RichText::new(&cfg.not_enough_relations).size(10.0).color(ui::ORANGE));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&cfg.credit).size(9.5).color(ui::MUTED));
                });
            });
        });
        ui.add_space(6.0);
        // Grid canvas fills the rest.
        let avail = ui.available_size().max(Vec2::new(400.0, 300.0));
        let (resp, p) = ui.allocate_painter(avail, Sense::click_and_drag());
        let rect = resp.rect;
        if (rect.width() - self.last_canvas.0).abs() > 8.0 || (rect.height() - self.last_canvas.1).abs() > 8.0 {
            self.rebuild_for_canvas(rect.width(), rect.height());
        }
        if restart {
            // Keep the visible canvas size for the rebuilt grid.
            self.rebuild_for_canvas(rect.width(), rect.height());
        }
        let hover = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
        if let Some(pos) = hover {
            let loc = self.loc_from_pos(rect, pos);
            if loc != self.hover_loc {
                self.hover_loc = loc;
                self.hover_pos = Some(pos);
                self.tex_dirty = true;
            } else {
                self.hover_pos = Some(pos);
            }
        } else if self.hover_loc.is_some() {
            self.hover_loc = None;
            self.hover_pos = None;
            self.tex_dirty = true;
        }
        self.build_texture(ctx);
        p.rect_filled(rect, 10.0, ui::c(0x05080F));
        if let Some(t) = &self.tex {
            p.image(t.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        p.rect_stroke(rect, 10.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        // Hover highlight outline + tooltip.
        if let (Some(loc), Some(pos)) = (self.hover_loc, self.hover_pos) {
            let rel = loc + self.base_offset;
            if rel >= 0 && (rel as usize) < self.grid_w * self.grid_h {
                let idx = rel as usize;
                let iy = idx / self.grid_w;
                let col = idx % self.grid_w;
                let row = self.grid_h - 1 - iy;
                let cw = rect.width() / self.grid_w as f32;
                let ch = rect.height() / self.grid_h as f32;
                let cell = Rect::from_min_size(Pos2::new(rect.left() + col as f32 * cw, rect.top() + row as f32 * ch), Vec2::new(cw, ch));
                p.rect_stroke(cell.expand(1.0), 0.0, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Outside);
            }
            let x = &self.base + BigInt::from(loc);
            let y = &x * &x - &self.n;
            let line1 = format!("x = {x}");
            let line2 = format!("x² - N = {y}");
            let gal1 = ctx.fonts_mut(|f| f.layout_no_wrap(line1.clone(), FontId::monospace(10.5), ui::TEXT));
            let gal2 = ctx.fonts_mut(|f| f.layout_no_wrap(line2.clone(), FontId::monospace(10.5), ui::TEXT));
            let tw = gal1.size().x.max(gal2.size().x) + 20.0;
            let th = 42.0;
            let mut tp = Pos2::new(pos.x + 14.0, pos.y + 14.0);
            if tp.x + tw > rect.right() - 6.0 { tp.x = pos.x - tw - 14.0; }
            if tp.y + th > rect.bottom() - 6.0 { tp.y = pos.y - th - 14.0; }
            let tr = Rect::from_min_size(tp, Vec2::new(tw, th));
            p.rect_filled(tr, 6.0, Color32::from_rgba_unmultiplied(8, 13, 24, 238));
            p.rect_stroke(tr, 6.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
            ui::text(&p, tr.left() + 10.0, tr.top() + 6.0, Align2::LEFT_TOP, line1, 10.5, ui::TEXT);
            ui::text(&p, tr.left() + 10.0, tr.top() + 22.0, Align2::LEFT_TOP, line2, 10.5, ui::SKY);
        }
        // Legend in lower-left.
        ui::text(&p, rect.left() + 12.0, rect.top() + 10.0, Align2::LEFT_TOP, format!("{} × {} cells · cell size {} · prime index {}", self.grid_w, self.grid_h, self.cell_size, self.p_idx), 10.0, ui::MUTED);
        ui::text(&p, rect.left() + 12.0, rect.bottom() - 10.0, Align2::LEFT_BOTTOM, "brightness = log|(x²-N)/50| · red = smooth (residual < 1) · white columns = next prime residues · hover for x and x²-N", 10.0, ui::MUTED);

        // Help window (initially open, like the web app).
        let mut open_help = self.show_help;
        if open_help {
            let mut close = false;
            egui::Window::new(format!("Σ  {}", cfg.help.title)).collapsible(false).resizable(false).open(&mut open_help).default_width(500.0).show(ctx, |ui| {
                ui.label(RichText::new(&cfg.subtitle).size(11.0).color(ui::MUTED));
                ui.separator();
                ui.label(RichText::new(&cfg.help.intro).size(12.0).color(ui::TEXT));
                for b in &cfg.help.bullets {
                    ui.label(RichText::new(format!("• {b}")).size(11.5).color(ui::MUTED));
                }
                ui.add_space(4.0);
                ui.label(RichText::new(&cfg.help.outro).size(11.5).color(ui::TEXT));
                ui.add_space(6.0);
                if ui.button(&cfg.help.close).clicked() { close = true; }
            });
            if close { open_help = false; }
        }
        self.show_help = open_help;

        // Linalg / factorisation result window.
        if self.linalg_open {
            let mut open = true;
            let mut close = false;
            egui::Window::new("Complete Factorization").collapsible(false).resizable(false).default_width(480.0).open(&mut open).show(ctx, |ui| {
                match &self.linalg {
                    LinalgResult::Working => { ui.label(&cfg.linalg.working); }
                    LinalgResult::Success { a, b, p, q, combined } => {
                        ui.label(RichText::new(format!("Combining {combined} of the relations gives the congruence")).size(11.5).color(ui::MUTED));
                        ui.label(RichText::new(format!("{a}² ≡ {b}² (mod N)")).monospace().size(12.0).color(ui::SKY));
                        ui.label(RichText::new("which produces the nontrivial factorization").size(11.5).color(ui::MUTED));
                        ui.label(RichText::new(format!("N = {p} × {q}")).monospace().strong().size(17.0).color(ui::TEAL));
                        if let (Ok(pp), Ok(qq)) = (p.parse::<BigInt>(), q.parse::<BigInt>()) {
                            let prod = &pp * &qq;
                            ui.label(RichText::new(format!("Check: {pp} × {qq} = {prod}")).size(11.0).color(ui::MUTED));
                        }
                    }
                    LinalgResult::TooManyBad { bad } => {
                        ui.label(RichText::new(format!("{} ({bad}) {}", cfg.linalg.too_many_bad_prefix, cfg.linalg.too_many_bad_suffix)).size(12.0).color(ui::ORANGE));
                        ui.label(RichText::new(&cfg.linalg.small_cell_hint).size(11.0).color(ui::MUTED));
                    }
                    LinalgResult::Failed => {
                        ui.label(RichText::new(&cfg.linalg.failed_message).size(12.0).color(ui::ORANGE));
                        ui.label(RichText::new(&cfg.linalg.failed_hint).size(11.0).color(ui::MUTED));
                    }
                }
                ui.add_space(6.0);
                if ui.button(&cfg.linalg.close).clicked() { close = true; }
            });
            self.linalg_open = open && !close;
        }
    }
}

/// Headless audit used by `--selftest`: run the interactive sieve until enough
/// relations are collected, then verify the complete factorization.
pub fn audit() -> Result<(), String> {
    let cfg = config::sieve();
    for text in ["8051", cfg.default_n.as_str()] {
        let mut app = SieveApp::new();
        app.n_text = text.to_string();
        let n = parse_positive_bigint(text).ok_or("bad audit N")?;
        app.n = n.clone();
        app.base = isqrt(&n);
        app.autosieve = false;
        app.rebuild_for_canvas(720.0, 480.0);
        let primes = primes_cached(cfg.prime_limit);
        let mut guard = 0usize;
        while !app.done() && app.p_idx < primes.len() && guard < 200_000 {
            app.sieve_step();
            guard += 1;
        }
        if !app.done() {
            return Err(format!("sieve audit for {text}: not enough relations ({} found, p_idx {})", app.relations.len(), app.p_idx));
        }
        app.finish_factorization();
        match &app.linalg {
            LinalgResult::Success { p, q, .. } => {
                let pp: BigInt = p.parse().map_err(|_| "bad p")?;
                let qq: BigInt = q.parse().map_err(|_| "bad q")?;
                if pp <= BigInt::from(1u32) || qq <= BigInt::from(1u32) || pp * qq != n {
                    return Err(format!("sieve audit product mismatch for {text}"));
                }
            }
            _ => return Err(format!("sieve audit failed to factor {text} after {} primes", app.p_idx)),
        }
    }
    Ok(())
}
