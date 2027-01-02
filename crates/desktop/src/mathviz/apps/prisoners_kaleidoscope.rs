//! The Prisoner's Kaleidoscope - synchronous imitation on square and hexagonal
//! lattices (mathviz-core::prisoners + lattices).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, Sense, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::lattices::LatticeKind;
use mathnx_math::prisoners::{InitialCondition, PrisonersLattice, PrisonersModel, PrisonersParams};

fn parse_col(s: &str) -> Color32 {
    let h = s.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let Ok(v) = u32::from_str_radix(h, 16) {
            return Color32::from_rgb(((v >> 16) & 255) as u8, ((v >> 8) & 255) as u8, (v & 255) as u8);
        }
    }
    Color32::WHITE
}

const RASTER: usize = 288;

struct HexRaster {
    pixel_cell: Vec<i16>,
    rgba: Vec<u8>,
}

pub struct PrisonersApp {
    cfg: config::PrisonersConfig,
    palette: [Color32; 4],
    model: PrisonersModel,
    t: f64,
    r: f64,
    s: f64,
    p: f64,
    speed: f64,
    lattice: usize,
    initial: usize,
    transition: bool,
    conc: f64,
    playing: bool,
    accum: f64,
    last_time: f64,
    seed: u32,
    rgba: Vec<u8>,
    hex: Option<HexRaster>,
    tex: Option<egui::TextureHandle>,
    tex_tick: u64,
    tex_dirty: bool,
    hover: Option<usize>,
    pinned: Option<usize>,
}

impl PrisonersApp {
    pub fn new() -> Self {
        let cfg = config::prisoners_kaleidoscope();
        let d = cfg.defaults.clone();
        let params = PrisonersParams {
            t: d.t,
            r: d.r,
            s: d.s,
            p: d.p,
            defector_concentration: d.defector_concentration,
            initial_condition: if d.initial_condition == "random" { InitialCondition::Random } else { InitialCondition::DefectorSeed },
            lattice_type: if d.lattice == "hexagonal" { PrisonersLattice::Hexagonal } else { PrisonersLattice::Square },
            show_transition_states: d.show_transition_states,
        };
        let model = PrisonersModel::new(params, 1);
        let palette = [
            parse_col(&cfg.colors.dd),
            parse_col(&cfg.colors.cc),
            parse_col(&cfg.colors.cd),
            parse_col(&cfg.colors.dc),
        ];
        let lattice = if d.lattice == "hexagonal" { 1 } else { 0 };
        let initial = if d.initial_condition == "random" { 1 } else { 0 };
        Self {
            cfg,
            palette,
            model,
            t: d.t,
            r: d.r,
            s: d.s,
            p: d.p,
            speed: d.speed,
            lattice,
            initial,
            transition: d.show_transition_states,
            conc: d.defector_concentration,
            playing: true,
            accum: 0.0,
            last_time: 0.0,
            seed: 1,
            rgba: vec![0u8; 201 * 201 * 4],
            hex: None,
            tex: None,
            tex_tick: u64::MAX,
            tex_dirty: true,
            hover: None,
            pinned: None,
        }
    }

    fn rebuild(&mut self) {
        let params = PrisonersParams {
            t: self.t,
            r: self.r,
            s: self.s,
            p: self.p,
            defector_concentration: self.conc,
            initial_condition: if self.initial == 1 { InitialCondition::Random } else { InitialCondition::DefectorSeed },
            lattice_type: if self.lattice == 1 { PrisonersLattice::Hexagonal } else { PrisonersLattice::Square },
            show_transition_states: self.transition,
        };
        self.model = PrisonersModel::new(params, self.seed);
        self.hex = None;
        self.accum = 0.0;
        self.tex_dirty = true;
        self.hover = None;
        self.pinned = None;
    }

    fn sync_params(&mut self) {
        self.model.params.t = self.t;
        self.model.params.r = self.r;
        self.model.params.s = self.s;
        self.model.params.p = self.p;
        self.model.params.show_transition_states = self.transition;
    }

    fn reset_params(&mut self) {
        let d = self.cfg.defaults.clone();
        self.t = d.t; self.r = d.r; self.s = d.s; self.p = d.p;
        self.speed = d.speed;
        self.lattice = if d.lattice == "hexagonal" { 1 } else { 0 };
        self.initial = if d.initial_condition == "random" { 1 } else { 0 };
        self.transition = d.show_transition_states;
        self.conc = d.defector_concentration;
        self.seed = 1; self.playing = true;
        self.rebuild();
    }

    fn ensure_hex(&mut self) {
        if self.hex.is_some() { return; }
        let lat = &self.model.lattice;
        let big_n = lat.n_param as i32;
        let span = (2 * big_n + 1) as usize;
        let mut grid = vec![-1i16; span * span];
        for node in &lat.nodes {
            let gx = node.m + big_n;
            let gy = node.n + big_n;
            if gx >= 0 && gy >= 0 && (gx as usize) < span && (gy as usize) < span {
                grid[gy as usize * span + gx as usize] = node.id as i16;
            }
        }
        let dx = lat.dx;
        let b2y = 3.0f64.sqrt() / 2.0;
        let inv_dx = 1.0 / dx;
        let mut pixel_cell = vec![-1i16; RASTER * RASTER];
        for row in 0..RASTER {
            let v = (row as f64 + 0.5) / RASTER as f64 - 0.5;
            let mf = v / (dx * b2y);
            for col in 0..RASTER {
                let u = (col as f64 + 0.5) / RASTER as f64 - 0.5;
                let lf = u * inv_dx - mf * 0.5;
                let mut rl = lf.round();
                let mut rm = mf.round();
                let rn = (-lf - mf).round();
                let dl = (rl - lf).abs();
                let dm = (rm - mf).abs();
                let dn = (rn + lf + mf).abs();
                if dl > dm && dl > dn { rl = -rm - rn; } else if dm > dn { rm = -rl - rn; }
                let li = rl as i32;
                let mi = rm as i32;
                let ni = -li - mi;
                if li.abs() <= big_n && mi.abs() <= big_n && ni.abs() <= big_n {
                    let gx = (li + big_n) as usize;
                    let gy = (mi + big_n) as usize;
                    let cid = grid[gy * span + gx];
                    if cid >= 0 { pixel_cell[row * RASTER + col] = cid; }
                }
            }
        }
        self.hex = Some(HexRaster { pixel_cell, rgba: vec![0u8; RASTER * RASTER * 4] });
    }

    fn update_texture(&mut self, ctx: &egui::Context) {
        if self.tex_tick == self.model.tick && !self.tex_dirty { return; }
        if self.model.lattice.kind == LatticeKind::Hex {
            self.ensure_hex();
            if let Some(hr) = self.hex.as_mut() {
                let paper = [232u8, 237u8, 243u8];
                for px in 0..RASTER * RASTER {
                    let o = px * 4;
                    let cid = hr.pixel_cell[px];
                    let col = if cid < 0 { Color32::from_rgb(paper[0], paper[1], paper[2]) } else { self.palette[self.model.color_index(cid as usize).min(3)] };
                    let c = [col.r(), col.g(), col.b()];
                    hr.rgba[o] = c[0]; hr.rgba[o + 1] = c[1]; hr.rgba[o + 2] = c[2]; hr.rgba[o + 3] = 255;
                }
                let img = egui::ColorImage::from_rgba_unmultiplied([RASTER, RASTER], &hr.rgba);
                match &mut self.tex {
                    Some(t) => t.set(img, egui::TextureOptions::NEAREST),
                    None => self.tex = Some(ctx.load_texture("prisoners-hex", img, egui::TextureOptions::NEAREST)),
                }
            }
        } else {
            let n = self.model.lattice.side.max(1);
            let need = n * n * 4;
            if self.rgba.len() != need { self.rgba.resize(need, 0); }
            for node in &self.model.lattice.nodes {
                let col = self.palette[self.model.color_index(node.id).min(3)];
                let c = [col.r(), col.g(), col.b()];
                let m = (node.m as usize).min(n - 1);
                let row = (node.n as usize).min(n - 1);
                let o = (row * n + m) * 4;
                self.rgba[o] = c[0]; self.rgba[o + 1] = c[1]; self.rgba[o + 2] = c[2]; self.rgba[o + 3] = 255;
            }
            let img = egui::ColorImage::from_rgba_unmultiplied([n, n], &self.rgba);
            match &mut self.tex {
                Some(t) => t.set(img, egui::TextureOptions::NEAREST),
                None => self.tex = Some(ctx.load_texture("prisoners-square", img, egui::TextureOptions::NEAREST)),
            }
        }
        self.tex_tick = self.model.tick;
        self.tex_dirty = false;
    }

    fn pointer_node(&self, pos: Pos2, board: Rect) -> Option<usize> {
        if !board.contains(pos) { return None; }
        match self.model.lattice.kind {
            LatticeKind::Hex => {
                let wx = ((pos.x - board.left()) / board.width()) as f64 - 0.5;
                let wy = ((pos.y - board.top()) / board.height()) as f64 - 0.5;
                let lat = &self.model.lattice;
                let mut best = (lat.dx * 0.85).max(1e-6);
                let mut found = None;
                for node in &lat.nodes {
                    let d = ((node.x - wx).powi(2) + (node.y - wy).powi(2)).sqrt();
                    if d <= best { best = d; found = Some(node.id); }
                }
                found
            }
            _ => {
                let n = self.model.lattice.side.max(1);
                let ux = ((pos.x - board.left()) / board.width()) as f64;
                let uy = ((pos.y - board.top()) / board.height()) as f64;
                let m = (ux * n as f64).floor() as isize;
                let row = (uy * n as f64).floor() as isize;
                if m >= 0 && row >= 0 && (m as usize) < n && (row as usize) < n {
                    Some(row as usize * n + m as usize)
                } else { None }
            }
        }
    }

    fn node_screen(&self, id: usize, board: Rect) -> (Pos2, f32) {
        let lat = &self.model.lattice;
        match lat.kind {
            LatticeKind::Hex => {
                if let Some(hr) = &self.hex {
                    let _ = hr;
                }
                let node = &lat.nodes[id];
                let p = Pos2::new(board.left() + ((node.x + 0.5) * board.width() as f64) as f32, board.top() + ((node.y + 0.5) * board.height() as f64) as f32);
                (p, (lat.dx * board.width() as f64 * 0.9) as f32)
            }
            _ => {
                let n = lat.side.max(1);
                let node = &lat.nodes[id];
                let cell = board.width() / n as f32;
                (Pos2::new(board.left() + (node.m as f32 + 0.5) * cell, board.top() + (node.n as f32 + 0.5) * cell), cell * 0.9)
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let dt = (now - self.last_time).clamp(0.0, 0.1);
        self.last_time = now;
        if self.playing {
            self.accum += dt * self.speed;
            let mut guard = 0;
            while self.accum >= 1.0 && guard < 8 {
                self.model.step();
                self.accum -= 1.0;
                guard += 1;
            }
            if self.accum > 4.0 { self.accum = 0.0; }
        }
        self.sync_params();
        let cfg = self.cfg.clone();
        // Keyboard shortcuts: Space play/pause, R reinitialize, S step.
        if !ctx.egui_wants_keyboard_input() {
            let (space, rkey, skey) = ctx.input(|i| (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::R), i.key_pressed(egui::Key::S)));
            if space { self.playing = !self.playing; }
            if skey { self.model.step(); self.tex_dirty = true; }
            if rkey { self.rebuild(); }
        }
        ui::app_header(ui, &cfg.title, &cfg.subtitle, ui::ORANGE);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(330.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("prisoners-mathnx-sidebar").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(314.0);
                    for line in cfg.description.iter().take(2) {
                        ui.label(egui::RichText::new(line).size(10.2).color(ui::MUTED));
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button(if self.playing { &cfg.labels.pause } else { &cfg.labels.play }).clicked() { self.playing = !self.playing; }
                        if ui.button(&cfg.labels.step).clicked() { self.model.step(); self.tex_dirty = true; }
                        if ui.button(&cfg.labels.reset).clicked() { self.rebuild(); }
                    });
                    ui.add(egui::Slider::new(&mut self.speed, 2.0..=60.0).step_by(1.0).text(&cfg.labels.speed));
                    ui::section_title(ui, "Presets");
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Reference square").clicked() {
                            self.t = 1.85; self.r = 1.0; self.s = 0.0; self.p = 0.05; self.lattice = 0; self.initial = 0; self.transition = true; self.conc = 0.1; self.seed += 1; self.rebuild();
                        }
                        if ui.button("High temptation").clicked() { self.t = 2.25; self.lattice = 0; self.initial = 0; self.rebuild(); }
                        if ui.button("Hex kaleidoscope").clicked() { self.t = 1.85; self.lattice = 1; self.initial = 1; self.transition = true; self.conc = 0.2; self.seed += 1; self.rebuild(); }
                        if ui.button("No transition").clicked() { self.transition = false; self.initial = 1; self.conc = 0.12; self.rebuild(); }
                    });
                    ui::section_title(ui, &cfg.labels.payoffs);
                    for def in &cfg.payoffs {
                        let val = match def.key.as_str() { "T" => &mut self.t, "R" => &mut self.r, "S" => &mut self.s, _ => &mut self.p };
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&def.label).strong().color(ui::ORANGE));
                            ui.label(egui::RichText::new(&def.name).size(10.5).color(ui::MUTED));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(egui::RichText::new(format!("{:.3}", *val)).monospace().size(11.0).color(ui::TEXT));
                            });
                        });
                        ui.add(egui::Slider::new(val, def.min..=def.max).step_by(def.step).show_value(false));
                        ui.label(egui::RichText::new(&def.note).size(9.2).color(ui::MUTED));
                    }
                    ui::section_title(ui, &cfg.labels.lattice);
                    ui.horizontal(|ui| {
                        for (i, name) in [&cfg.labels.lattice_square_option, &cfg.labels.lattice_hex_option].iter().enumerate() {
                            if ui.selectable_label(self.lattice == i, *name).clicked() && self.lattice != i {
                                self.lattice = i; self.seed += 1; self.rebuild();
                            }
                        }
                    });
                    ui.label(egui::RichText::new(if self.lattice == 0 { &cfg.labels.lattice_square } else { &cfg.labels.lattice_hex }).size(9.5).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.labels.initial_condition).size(10.0).color(ui::MUTED));
                    ui.horizontal(|ui| {
                        for (i, name) in [&cfg.labels.initial_seed, &cfg.labels.initial_random].iter().enumerate() {
                            if ui.selectable_label(self.initial == i, *name).clicked() && self.initial != i {
                                self.initial = i; self.rebuild();
                            }
                        }
                    });
                    if self.initial == 1 {
                        if ui.add(egui::Slider::new(&mut self.conc, 0.0..=1.0).step_by(0.01).text(&cfg.labels.defector_concentration)).changed() {
                            self.rebuild();
                        }
                    }
                    if ui.checkbox(&mut self.transition, &cfg.labels.show_transitions).changed() { self.tex_dirty = true; }
                    ui::section_title(ui, &cfg.labels.legend);
                    if self.transition {
                        for (col, txt) in [
                            (self.palette[0], format!("{}  {}", cfg.labels.transitions.dd, cfg.labels.states.d)),
                            (self.palette[1], format!("{}  {}", cfg.labels.transitions.cc, cfg.labels.states.c)),
                            (self.palette[2], format!("{}  {}", cfg.labels.transitions.cd, "D -> C")),
                            (self.palette[3], format!("{}  {}", cfg.labels.transitions.dc, "C -> D")),
                        ] {
                            ui.horizontal(|ui| {
                                ui.add(egui::Button::new("").min_size(Vec2::new(14.0, 14.0)).fill(col).stroke(egui::Stroke::new(1.0, ui::BORDER)));
                                ui.label(egui::RichText::new(txt).monospace().size(10.0).color(ui::MUTED));
                            });
                        }
                        ui.label(egui::RichText::new(&cfg.labels.legend_transitions).size(9.2).color(ui::MUTED));
                    } else {
                        for (col, txt) in [(self.palette[0], &cfg.labels.states.d), (self.palette[1], &cfg.labels.states.c)] {
                            ui.horizontal(|ui| {
                                ui.add(egui::Button::new("").min_size(Vec2::new(14.0, 14.0)).fill(col).stroke(egui::Stroke::new(1.0, ui::BORDER)));
                                ui.label(egui::RichText::new(txt).monospace().size(10.0).color(ui::MUTED));
                            });
                        }
                        ui.label(egui::RichText::new(&cfg.labels.legend_states).size(9.2).color(ui::MUTED));
                    }
                    ui::section_title(ui, "Observables");
                    egui::Grid::new("pris-stats-grid").num_columns(2).spacing([12.0, 3.0]).show(ui, |ui| {
                        ui.label(egui::RichText::new(&cfg.labels.generation).size(10.5).color(ui::MUTED)); ui.label(egui::RichText::new(format!("{}", self.model.tick)).monospace().color(ui::TEXT)); ui.end_row();
                        ui.label(egui::RichText::new(&cfg.labels.cooperators).size(10.5).color(ui::MUTED)); ui.label(egui::RichText::new(format!("{:.1}%", self.model.cooperator_fraction() * 100.0)).monospace().color(ui::TEAL)); ui.end_row();
                        ui.label(egui::RichText::new(&cfg.labels.defectors).size(10.5).color(ui::MUTED)); ui.label(egui::RichText::new(format!("{:.1}%", self.model.defector_fraction() * 100.0)).monospace().color(ui::TEXT)); ui.end_row();
                        ui.label(egui::RichText::new(&cfg.labels.mean_score).size(10.5).color(ui::MUTED)); ui.label(egui::RichText::new(format!("{:.3}", self.model.mean_score())).monospace().color(ui::TEXT)); ui.end_row();
                        ui.label(egui::RichText::new(&cfg.labels.nodes).size(10.5).color(ui::MUTED)); ui.label(egui::RichText::new(format!("{}", self.model.nodes())).monospace().color(ui::TEXT)); ui.end_row();
                    });
                    if let Some(id) = self.pinned.or(self.hover) {
                        if id < self.model.nodes() {
                            ui::section_title(ui, &cfg.labels.inspector);
                            let st = if self.model.states[id] == 0 { &cfg.labels.states.c } else { &cfg.labels.states.d };
                            let prev = if self.model.previous[id] == 0 { &cfg.labels.states.c } else { &cfg.labels.states.d };
                            ui.label(egui::RichText::new(format!("#{id}")).monospace().color(ui::GOLD));
                            ui.label(format!("{}: {st} · {}: {prev}", cfg.labels.state, cfg.labels.previous_state));
                            ui.label(format!("{}: {:.3}", cfg.labels.score, self.model.scores[id]));
                            let neigh = &self.model.lattice.nodes[id].neighbors;
                            ui.label(egui::RichText::new(format!("{}: {} ({:?})", cfg.labels.neighbors, neigh.len(), neigh)).monospace().size(9.8).color(ui::MUTED));
                        }
                    }
                    if ui.button(&cfg.labels.reset_params).clicked() { self.reset_params(); }
                    ui.add_space(5.0);
                    ui.label(egui::RichText::new("P_c = R·n_C + S·n_D   ·   P_d = T·n_C + P·n_D   ·   0.001 jitter").monospace().size(10.0).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.labels.hover_hint).size(9.5).color(ui::MUTED));
                    ui.label(egui::RichText::new(format!("{} {} · {}", cfg.credits_prefix, cfg.credit_name, cfg.credit_url)).size(9.0).color(ui::MUTED));
                    ui.label(egui::RichText::new(&cfg.license_note).size(9.0).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                self.update_texture(ctx);
                let avail = ui.available_size();
                let (resp, p, rect) = ui::canvas(ui, Vec2::new(avail.x.max(300.0), avail.y.max(300.0)), Sense::click());
                p.rect_filled(rect, 8.0, ui::c(0x090D17));
                let side = rect.width().min(rect.height()) * 0.90;
                let board = Rect::from_center_size(rect.center(), Vec2::splat(side));
                p.rect_filled(board.expand(5.0), 5.0, ui::c(0x0D1424));
                if let Some(t) = &self.tex {
                    p.image(t.id(), board, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                }
                p.rect_stroke(board, 0.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Outside);
                let pointer = resp.hover_pos().or_else(|| resp.interact_pointer_pos());
                self.hover = pointer.and_then(|pos| self.pointer_node(pos, board));
                if resp.clicked() {
                    self.pinned = if self.hover.is_some() && self.pinned != self.hover { self.hover } else { None };
                }
                if let Some(id) = self.pinned.or(self.hover) {
                    if id < self.model.nodes() {
                        let (pos, r) = self.node_screen(id, board);
                        for &nbi in &self.model.lattice.nodes[id].neighbors {
                            let (np, nr) = self.node_screen(nbi, board);
                            p.line_segment([pos, np], Stroke::new(1.3, ui::ca(0xFDE047, 180)));
                            p.circle_stroke(np, nr.max(3.0) * 0.8, Stroke::new(1.3, ui::ca(0xFDE047, 220)));
                        }
                        p.circle_stroke(pos, r.max(4.0), Stroke::new(2.0, if self.pinned == Some(id) { ui::GOLD } else { ui::ORANGE }));
                    }
                }
                let narrow = rect.width() < 600.0;
                if !narrow {
                    let tx = board.right() + 18.0;
                    if tx + 140.0 < rect.right() {
                        ui::mono(&p, tx, board.top() + 14.0, Align2::LEFT_TOP, &cfg.labels.generation.to_uppercase(), 9.0, ui::ca(0xFB923C, 220));
                        ui::text(&p, tx, board.top() + 42.0, Align2::LEFT_TOP, format!("{}", self.model.tick), 28.0, ui::TEXT);
                        ui::text(&p, tx, board.top() + 84.0, Align2::LEFT_TOP, format!("{} {:.1}%", cfg.labels.cooperators, self.model.cooperator_fraction() * 100.0), 12.0, ui::TEAL);
                        ui::text(&p, tx, board.top() + 104.0, Align2::LEFT_TOP, format!("{} {:.3}", cfg.labels.mean_score, self.model.mean_score()), 12.0, ui::TEXT);
                        ui::text(&p, tx, board.top() + 124.0, Align2::LEFT_TOP, format!("{} {}", cfg.labels.nodes, self.model.nodes()), 11.0, ui::MUTED);
                        ui::text(&p, tx, board.top() + 142.0, Align2::LEFT_TOP, if self.model.lattice.kind == LatticeKind::Hex { "Hexagonal lattice · periodic" } else { "Square lattice · periodic" }, 10.0, ui::MUTED);
                        if let Some(id) = self.pinned.or(self.hover) {
                            if id < self.model.nodes() {
                                let st = if self.model.states[id] == 0 { "C" } else { "D" };
                                let prev = if self.model.previous[id] == 0 { "C" } else { "D" };
                                ui::mono(&p, tx, board.top() + 178.0, Align2::LEFT_TOP, format!("AGENT #{id}"), 10.0, ui::GOLD);
                                ui::mono(&p, tx, board.top() + 196.0, Align2::LEFT_TOP, format!("state {st} · previous {prev}"), 10.0, ui::TEXT);
                                ui::mono(&p, tx, board.top() + 212.0, Align2::LEFT_TOP, format!("score {:.3}", self.model.scores[id]), 10.0, ui::TEXT);
                            }
                        }
                        ui::mono(&p, tx, board.bottom() - 26.0, Align2::LEFT_BOTTOM, "P_c = R·n_C + S·n_D", 9.0, ui::ca(0xFDBA74, 200));
                        ui::mono(&p, tx, board.bottom() - 10.0, Align2::LEFT_BOTTOM, "P_d = T·n_C + P·n_D", 9.0, ui::ca(0xFDBA74, 200));
                    }
                }
                ui::text(&p, rect.left() + 12.0, board.top() - 7.0, Align2::LEFT_BOTTOM, format!("{:.0} gen/s · {}", self.speed, if self.playing { "running" } else { "paused" }), 10.5, ui::MUTED);
            });
        });
        if self.playing { ctx.request_repaint(); }
    }
}
