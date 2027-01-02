//! Matrix Multiplication — editable real/complex matrices with shared
//! mathnx-math kernels: step-through dot products, 2x2 complex-matrix
//! representation, align mode, transpose-conjugate swap, diagonal/clear/shuffle
//! and share-link hash encode/decode (compatible with the web version).
use crate::mathviz::ui;
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, ScrollArea, TextEdit, Vec2};
use mathnx_math::config;
use mathnx_math::matrix::{
    format_decimal, format_plain, multiply_entry, number_to_string, parse_complex_input,
    transpose_conjugate_swap, Cnum, Focus, ShareState, MAX_CELLS, MAX_DIM,
};

#[derive(Clone)]
struct Drafts {
    a: Vec<String>,
    b: Vec<String>,
    sub_a: Vec<[String; 4]>,
    sub_b: Vec<[String; 4]>,
    valid_a: Vec<bool>,
    valid_b: Vec<bool>,
}

pub struct MatrixApp {
    limit: usize,
    rows_a: usize,
    cols_a: usize,
    cols_b: usize,
    grid_align: bool,
    complex: bool,
    complex_as_matrix: bool,
    values_a: Vec<Cnum>,
    values_b: Vec<Cnum>,
    drafts: Drafts,
    focus: Option<Focus>,
    share_edit: String,
    share_applied: bool,
    status: String,
    seed: u64,
}

impl MatrixApp {
    pub fn new() -> Self {
        let cfg = config::matrix();
        let d = cfg.defaults;
        let mut m = Self {
            limit: cfg.row_limit.clamp(1, MAX_DIM),
            rows_a: d.rows_a.clamp(1, MAX_DIM),
            cols_a: d.columns_a.clamp(1, MAX_DIM),
            cols_b: d.columns_b.clamp(1, MAX_DIM),
            grid_align: d.grid_align,
            complex: d.complex,
            complex_as_matrix: d.complex_as_matrix,
            values_a: vec![[0.0, 0.0]; MAX_CELLS],
            values_b: vec![[0.0, 0.0]; MAX_CELLS],
            drafts: Drafts {
                a: vec![String::new(); MAX_CELLS],
                b: vec![String::new(); MAX_CELLS],
                sub_a: vec![Default::default(); MAX_CELLS],
                sub_b: vec![Default::default(); MAX_CELLS],
                valid_a: vec![true; MAX_CELLS],
                valid_b: vec![true; MAX_CELLS],
            },
            focus: None,
            share_edit: String::new(),
            share_applied: false,
            status: "Edit entries, click a result cell, or use the step slider.".into(),
            seed: 0x9E3779B97F4A7C15,
        };
        for i in 0..MAX_CELLS {
            m.values_a[i] = [m.rand_int() as f64, 0.0];
            m.values_b[i] = [m.rand_int() as f64, 0.0];
        }
        m.sync_drafts();
        m.refresh_share();
        m
    }
    fn rand_int(&mut self) -> i64 {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.seed >> 33) % 10) as i64
    }
    fn rand_cell(&mut self) -> Cnum {
        [self.rand_int() as f64, if self.complex { self.rand_int() as f64 } else { 0.0 }]
    }
    fn show_complex_matrix(&self) -> bool {
        self.complex && self.complex_as_matrix
    }
    fn max_focus(&self) -> usize {
        self.rows_a * self.cols_b * if self.show_complex_matrix() { 4 } else { 1 }
    }
    fn focus_number(&self) -> usize {
        let mult_col = if self.show_complex_matrix() { 2 } else { 1 };
        let mult_all = if self.show_complex_matrix() { 4 } else { 1 };
        match self.focus {
            Some(f) => f.row * self.cols_b * mult_all + f.column * mult_col + f.subcolumn + f.subrow * self.cols_b * mult_col,
            None => 0,
        }
    }
    fn set_focus_step(&mut self, num: i64) {
        if num < 0 || num as usize >= self.max_focus() {
            self.focus = None;
            return;
        }
        let num = num as usize;
        let mult = if self.show_complex_matrix() { 2 } else { 1 };
        let col = num % (self.cols_b * mult);
        let row = num / (self.cols_b * mult);
        self.focus = Some(Focus {
            column: col / mult,
            row: row / mult,
            subrow: row % mult,
            subcolumn: col % mult,
        });
    }
    fn sync_drafts(&mut self) {
        for i in 0..MAX_CELLS {
            self.drafts.a[i] = number_to_string(self.values_a[i], self.complex);
            self.drafts.b[i] = number_to_string(self.values_b[i], self.complex);
            let sa = self.values_a[i];
            let sb = self.values_b[i];
            self.drafts.sub_a[i] = [
                format_plain(sa[0], 4),
                format_plain(-sa[1], 4),
                format_plain(sa[1], 4),
                format_plain(sa[0], 4),
            ];
            self.drafts.sub_b[i] = [
                format_plain(sb[0], 4),
                format_plain(-sb[1], 4),
                format_plain(sb[1], 4),
                format_plain(sb[0], 4),
            ];
        }
        self.drafts.valid_a = vec![true; MAX_CELLS];
        self.drafts.valid_b = vec![true; MAX_CELLS];
    }
    fn to_share(&self) -> ShareState {
        ShareState {
            rows_a: self.rows_a,
            columns_a: self.cols_a,
            columns_b: self.cols_b,
            focus: self.focus,
            grid_align: self.grid_align,
            complex: self.complex,
            complex_as_matrix: self.complex_as_matrix,
            values_a: self.values_a.clone(),
            values_b: self.values_b.clone(),
        }
    }
    fn refresh_share(&mut self) {
        if self.share_applied {
            self.share_edit = format!("#{}", self.to_share().encode_hash());
        }
    }
    fn apply_share_text(&mut self, raw: &str) {
        let text = raw.trim();
        let hash = text.rsplit('#').next().unwrap_or(text).trim();
        match ShareState::decode_hash(hash) {
            Some(share) => {
                self.rows_a = share.rows_a;
                self.cols_a = share.columns_a;
                self.cols_b = share.columns_b;
                self.grid_align = share.grid_align;
                self.complex = share.complex;
                self.complex_as_matrix = share.complex_as_matrix;
                self.values_a = share.values_a;
                self.values_b = share.values_b;
                self.focus = share.focus;
                self.sync_drafts();
                self.share_applied = true;
                self.refresh_share();
                self.status = "Share link loaded".into();
            }
            None => self.status = "Invalid share link / hash".into(),
        }
    }
    fn change_dims(&mut self, which: usize, delta: i64) {
        self.focus = None;
        self.share_applied = false;
        let lim = self.limit as i64;
        match which {
            0 => self.rows_a = (self.rows_a as i64 + delta).clamp(1, lim) as usize,
            1 => {
                self.cols_a = (self.cols_a as i64 + delta).clamp(1, lim) as usize;
            }
            2 => self.cols_b = (self.cols_b as i64 + delta).clamp(1, lim) as usize,
            _ => {}
        }
    }

    fn cell_edit(
        ui: &mut egui::Ui,
        buf: &mut String,
        w: f32,
        h: f32,
        bg: Color32,
        font_size: f32,
        valid: bool,
        salt: impl std::hash::Hash + std::fmt::Debug,
    ) -> egui::Response {
        let fg = if valid { ui::TEXT } else { Color32::from_rgb(0xF8, 0x71, 0x71) };
        ui.push_id(salt, |ui| {
            ui.add_sized(
                [w, h],
                TextEdit::singleline(buf)
                    .font(FontId::monospace(font_size))
                    .text_color(fg)
                    .background_color(bg)
                    .horizontal_align(Align::Center)
                    .vertical_align(Align::Center)
                    .margin(egui::Margin::symmetric(1, 1)),
            )
        })
        .inner
    }

    fn draw_ab_grid(&mut self, ui: &mut egui::Ui, is_a: bool, unit_w: f32, unit_h: f32) -> f32 {
        let subdiv = if self.show_complex_matrix() { 2 } else { 1 };
        let cols = if is_a { self.cols_a } else { self.cols_b };
        let rows = if is_a { self.rows_a } else { self.cols_a };
        let focus = self.focus;
        let accent = if is_a { ui::GOLD } else { ui::SKY };
        let font_size = if subdiv == 2 { 9.2 } else if self.complex { 10.2 } else { 11.4 };
        let mut cell_responses: Vec<(usize, usize, egui::Response)> = Vec::new();
        let mut edited_unit: Option<(usize, usize)> = None;
        let grid = egui::Grid::new(if is_a { "matrix-a-grid" } else { "matrix-b-grid" })
            .spacing([2.0, 2.0])
            .show(ui, |ui| {
                for r in 0..rows {
                    for sr in 0..subdiv {
                        for c in 0..cols {
                            for sc in 0..subdiv {
                                let id = r * MAX_DIM + c;
                                let k = sr * 2 + sc;
                                let hl = if let Some(f) = focus {
                                    if is_a {
                                        f.row == r && (subdiv == 1 || (f.subrow == sr && f.column == c && f.subcolumn == sc))
                                    } else {
                                        f.column == c && (subdiv == 1 || (f.subcolumn == sc && f.row == r && f.subrow == sr))
                                    }
                                } else {
                                    false
                                };
                                let row_hl = focus.map(|f| if is_a { f.row == r } else { f.column == c }).unwrap_or(false);
                                let bg = if hl {
                                    accent.linear_multiply(0.42)
                                } else if row_hl {
                                    accent.linear_multiply(0.16)
                                } else {
                                    ui::CARD
                                };
                                let resp = if subdiv == 2 {
                                    let valid = if is_a { self.drafts.valid_a[id] } else { self.drafts.valid_b[id] };
                                    let buf = if is_a { &mut self.drafts.sub_a[id][k] } else { &mut self.drafts.sub_b[id][k] };
                                    Self::cell_edit(ui, buf, unit_w, unit_h, bg, font_size, valid, ("ms", is_a, id, k))
                                } else {
                                    let valid = if is_a { self.drafts.valid_a[id] } else { self.drafts.valid_b[id] };
                                    let buf = if is_a { &mut self.drafts.a[id] } else { &mut self.drafts.b[id] };
                                    Self::cell_edit(ui, buf, unit_w, unit_h, bg, font_size, valid, ("me", is_a, id))
                                };
                                if resp.changed() {
                                    edited_unit = Some((id, k));
                                }
                                if subdiv == 1 {
                                    cell_responses.push((id, k, resp));
                                }
                            }
                        }
                        ui.end_row();
                    }
                }
            });
        let _ = cell_responses;
        if let Some((id, k)) = edited_unit {
            if subdiv == 2 {
                let text = if is_a { self.drafts.sub_a[id][k].clone() } else { self.drafts.sub_b[id][k].clone() };
                let parsed = text.trim().parse::<f64>().ok().filter(|v| v.is_finite());
                if is_a {
                    if let Some(v) = parsed {
                        let mut val = self.values_a[id];
                        match k {
                            0 => { val[0] = v; self.drafts.sub_a[id][3] = format_plain(v, 4); }
                            1 => { val[1] = -v; self.drafts.sub_a[id][2] = format_plain(-v, 4); }
                            2 => { val[1] = v; self.drafts.sub_a[id][1] = format_plain(-v, 4); }
                            _ => { val[0] = v; self.drafts.sub_a[id][0] = format_plain(v, 4); }
                        }
                        self.values_a[id] = val;
                        self.drafts.valid_a[id] = true;
                    } else {
                        self.drafts.valid_a[id] = false;
                    }
                } else if let Some(v) = parsed {
                    let mut val = self.values_b[id];
                    match k {
                        0 => { val[0] = v; self.drafts.sub_b[id][3] = format_plain(v, 4); }
                        1 => { val[1] = -v; self.drafts.sub_b[id][2] = format_plain(-v, 4); }
                        2 => { val[1] = v; self.drafts.sub_b[id][1] = format_plain(-v, 4); }
                        _ => { val[0] = v; self.drafts.sub_b[id][0] = format_plain(v, 4); }
                    }
                    self.values_b[id] = val;
                    self.drafts.valid_b[id] = true;
                } else {
                    self.drafts.valid_b[id] = false;
                }
            } else {
                let text = if is_a { self.drafts.a[id].clone() } else { self.drafts.b[id].clone() };
                let parsed = if self.complex {
                    parse_complex_input(&text)
                } else {
                    text.trim().parse::<f64>().ok().filter(|v| v.is_finite()).map(|v| [v, 0.0])
                };
                match parsed {
                    Some(v) => {
                        if is_a { self.values_a[id] = v; self.drafts.valid_a[id] = true; }
                        else { self.values_b[id] = v; self.drafts.valid_b[id] = true; }
                    }
                    None => {
                        if is_a { self.drafts.valid_a[id] = false; } else { self.drafts.valid_b[id] = false; }
                    }
                }
            }
            self.share_applied = false;
        }
        grid.response.rect.width()
    }

    fn draw_result(&mut self, ui: &mut egui::Ui, unit_w: f32, unit_h: f32) {
        let subdiv = if self.show_complex_matrix() { 2 } else { 1 };
        let rows = self.rows_a;
        let cols = self.cols_b;
        let mut result = vec![[0.0, 0.0]; rows * cols];
        for r in 0..rows {
            for c in 0..cols {
                result[r * cols + c] = multiply_entry(self.cols_a, r, c, &self.values_a, &self.values_b, self.complex);
            }
        }
        let focus = self.focus;
        let mut new_focus: Option<Focus> = None;
        let font_size = if subdiv == 2 { 9.0 } else if self.complex { 10.2 } else { 11.4 };
        egui::Grid::new("matrix-result-grid").spacing([2.0, 2.0]).show(ui, |ui| {
            for r in 0..rows {
                for sr in 0..subdiv {
                    for c in 0..cols {
                        for sc in 0..subdiv {
                            let v = result[r * cols + c];
                            let txt = if subdiv == 2 {
                                let vals = [v[0], -v[1], v[1], v[0]];
                                format_decimal(vals[sr * 2 + sc])
                            } else {
                                number_to_string(v, self.complex)
                            };
                            let selected = focus.map(|f| f.row == r && f.column == c && (subdiv == 1 || (f.subrow == sr && f.subcolumn == sc))).unwrap_or(false);
                            let bg = if selected { ui::TEAL.linear_multiply(0.45) } else { ui::c(0x111927) };
                            ui.push_id(("res", r, c, sr, sc), |ui| {
                                let resp = ui.add_sized(
                                    [unit_w, unit_h],
                                    egui::Button::new(RichText::new(&txt).monospace().size(font_size).color(if selected { Color32::from_rgb(8, 15, 24) } else { ui::TEXT }))
                                        .fill(bg)
                                        .stroke(egui::Stroke::new(if selected { 1.2 } else { 0.6 }, if selected { ui::TEAL } else { ui::BORDER })),
                                );
                                if resp.clicked() {
                                    new_focus = Some(Focus { row: r, column: c, subrow: sr, subcolumn: sc });
                                }
                            });
                        }
                    }
                    ui.end_row();
                }
            }
        });
        if let Some(f) = new_focus {
            self.focus = Some(f);
            self.share_applied = false;
        }
    }

    fn equation(&self) -> Option<Vec<(String, Color32)>> {
        let f = self.focus?;
        let cm = self.show_complex_matrix();
        let mut out: Vec<(String, Color32)> = Vec::new();
        let head = if cm {
            let tile = match (f.subrow, f.subcolumn) {
                (0, 0) => "real",
                (0, 1) => "-imag",
                (1, 0) => "+imag",
                _ => "real",
            };
            format!("C[{},{}] {} = ", f.row + 1, f.column + 1, tile)
        } else {
            format!("C[{},{}] = ", f.row + 1, f.column + 1)
        };
        out.push((head, ui::TEXT));
        for x in 0..self.cols_a {
            let a_id = f.row * MAX_DIM + x;
            let b_id = x * MAX_DIM + f.column;
            if x > 0 {
                out.push((" + ".into(), ui::MUTED));
            }
            if cm {
                let a1 = format_decimal(self.values_a[a_id][f.subrow.min(1)]);
                let b1 = format_decimal((1 - 2 * f.subcolumn as i32) as f64 * self.values_b[b_id][f.subcolumn.min(1)]);
                let a2 = format_decimal((2 * f.subrow as i32 - 1) as f64 * self.values_a[a_id][(f.subrow + 1) % 2]);
                let b2 = format_decimal(self.values_b[b_id][(f.subcolumn + 1) % 2]);
                out.push((format!("({a1})×({b1}) + ({a2})×({b2})"), ui::TEXT));
            } else {
                let a_txt = number_to_string(self.values_a[a_id], self.complex);
                let b_txt = number_to_string(self.values_b[b_id], self.complex);
                out.push((format!("A[{},{}] ({a_txt}) × B[{},{}] ({b_txt})", f.row + 1, x + 1, x + 1, f.column + 1), if x % 2 == 0 { ui::GOLD } else { ui::SKY }));
            }
        }
        let rv = multiply_entry(self.cols_a, f.row, f.column, &self.values_a, &self.values_b, self.complex);
        let rhs = if cm {
            if f.subrow == f.subcolumn { format_decimal(rv[0]) }
            else if f.subrow == 1 { format_decimal(rv[1]) }
            else { format_decimal(-rv[1]) }
        } else {
            number_to_string(rv, self.complex)
        };
        out.push((" = ".into(), ui::MUTED));
        out.push((rhs, ui::TEAL));
        Some(out)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::matrix();
        let d = &cfg.defaults;
        let _ = d;
        let cm = self.show_complex_matrix();
        let subdiv = if cm { 2 } else { 1 };
        let max_focus = self.max_focus();
        let focus_number = self.focus_number();
        ui::app_header(ui, "Matrix Multiplication", "A · B with editable entries and entry-by-entry focus", ui::GOLD);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(306.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("matrix-mathnx-controls").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(290.0);
                    ui.label(RichText::new(&cfg.intro).size(10.5).color(ui::MUTED));
                    ui::section_title(ui, "Dimensions");
                    let dim_row = |ui: &mut egui::Ui, label: &str, value: usize, which: usize, can_dec: bool, can_inc: bool, app: &mut MatrixApp| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(11.0));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.add_enabled(can_inc, egui::Button::new("+")).clicked() { app.change_dims(which, 1); }
                                ui.label(RichText::new(format!("{value}")).monospace().size(12.0).color(ui::TEXT));
                                if ui.add_enabled(can_dec, egui::Button::new("-")).clicked() { app.change_dims(which, -1); }
                            });
                        });
                    };
                    let lim = self.limit;
                    dim_row(ui, "A rows", self.rows_a, 0, self.rows_a > 1, self.rows_a < lim, self);
                    dim_row(ui, "A cols = B rows", self.cols_a, 1, self.cols_a > 1, self.cols_a < lim, self);
                    dim_row(ui, "B cols", self.cols_b, 2, self.cols_b > 1, self.cols_b < lim, self);

                    ui::section_title(ui, "Domain");
                    ui.horizontal(|ui| {
                        if ui.selectable_label(!self.complex, "Real").clicked() && self.complex {
                            self.complex = false;
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                        if ui.selectable_label(self.complex, "Complex").clicked() && !self.complex {
                            self.complex = true;
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                    });
                    if self.complex {
                        ui.horizontal(|ui| {
                            if ui.selectable_label(!self.complex_as_matrix, "a + bj").clicked() && self.complex_as_matrix {
                                self.complex_as_matrix = false;
                                self.focus = None;
                                self.share_applied = false;
                            }
                            if ui.selectable_label(self.complex_as_matrix, "2×2 matrix").clicked() && !self.complex_as_matrix {
                                self.complex_as_matrix = true;
                                self.focus = None;
                                self.share_applied = false;
                            }
                        });
                    }
                    ui::section_title(ui, "Matrix A");
                    ui.horizontal(|ui| {
                        if ui.button("Clear").clicked() {
                            self.values_a = vec![[0.0, 0.0]; MAX_CELLS];
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                        if ui.button("Diagonal").clicked() {
                            self.values_a = (0..MAX_CELLS).map(|i| if i % MAX_DIM == i / MAX_DIM { [1.0, 0.0] } else { [0.0, 0.0] }).collect();
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                        if ui.button("Shuffle").clicked() {
                            for i in 0..MAX_CELLS { self.values_a[i] = self.rand_cell(); }
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                    });
                    ui::section_title(ui, "Matrix B");
                    ui.horizontal(|ui| {
                        if ui.button("Clear").clicked() {
                            self.values_b = vec![[0.0, 0.0]; MAX_CELLS];
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                        if ui.button("Diagonal").clicked() {
                            self.values_b = (0..MAX_CELLS).map(|i| if i % MAX_DIM == i / MAX_DIM { [1.0, 0.0] } else { [0.0, 0.0] }).collect();
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                        if ui.button("Shuffle").clicked() {
                            for i in 0..MAX_CELLS { self.values_b[i] = self.rand_cell(); }
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                    });
                    ui::section_title(ui, "Focus & transpose");
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut self.grid_align, "Align matrices");
                        if ui.button("Transpose A·B").on_hover_text("Swap A and B and transpose each — transpose of the result").clicked() {
                            let (ra, ca, cb, na, nb) = transpose_conjugate_swap(self.rows_a, self.cols_a, self.cols_b, &self.values_a, &self.values_b);
                            self.rows_a = ra;
                            self.cols_a = ca;
                            self.cols_b = cb;
                            self.values_a = na;
                            self.values_b = nb;
                            self.focus = None;
                            self.sync_drafts();
                            self.share_applied = false;
                        }
                    });
                    let mut step = if self.focus.is_some() { focus_number + 1 } else { 0 };
                    let step_label = if self.focus.is_some() { format!("{}/{}", focus_number + 1, max_focus) } else { format!("- / {max_focus}") };
                    ui.label(RichText::new(format!("Step: {step_label}")).size(11.0).color(ui::TEXT));
                    if ui.add(egui::Slider::new(&mut step, 0..=max_focus).show_value(false)).changed() {
                        self.set_focus_step(step as i64 - 1);
                        self.share_applied = false;
                    }
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.focus.is_some(), egui::Button::new("< Prev")).clicked() {
                            self.set_focus_step(focus_number as i64 - 1);
                            self.share_applied = false;
                        }
                        if ui.add_enabled(self.focus.is_none() || focus_number + 1 < max_focus, egui::Button::new("Next >")).clicked() {
                            let next = if self.focus.is_some() { focus_number as i64 + 1 } else { 0 };
                            self.set_focus_step(next);
                            self.share_applied = false;
                        }
                        if ui.add_enabled(self.focus.is_some(), egui::Button::new("Clear focus")).clicked() {
                            self.focus = None;
                            self.share_applied = false;
                        }
                    });
                    ui.label(RichText::new("Click any result cell to see the dot product that produces it. In complex mode, a+ bj entries parse as complex numbers; the 2×2 matrix mode shows each complex entry as [[a, -b], [b, a]].").size(10.0).color(ui::MUTED));
                    ui.add_space(6.0);
                    ui::section_title(ui, "Share this matrix");
                    ui.add(TextEdit::singleline(&mut self.share_edit).font(FontId::monospace(9.5)).desired_width(f32::INFINITY));
                    ui.horizontal(|ui| {
                        if ui.button("Copy hash").clicked() {
                            let hash = format!("#{}", self.to_share().encode_hash());
                            ctx.copy_text(hash.clone());
                            self.share_edit = hash;
                            self.share_applied = true;
                            self.status = "Share hash copied to clipboard".into();
                        }
                        if ui.button("Apply hash").clicked() {
                            let raw = self.share_edit.clone();
                            self.apply_share_text(&raw);
                        }
                        if ui.button("Refresh").clicked() {
                            self.share_edit = format!("#{}", self.to_share().encode_hash());
                        }
                    });
                    ui.label(RichText::new("The hash fragment is compatible with the original web matrix-multiplication tool: paste a share link or #hash and press Apply.").size(9.8).color(ui::MUTED));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&self.status).size(10.0).color(ui::TEAL));
                    ui.add_space(4.0);
                    ui.label(RichText::new(&cfg.align_help).size(9.8).color(ui::MUTED));
                    ui.label(RichText::new(&cfg.transpose_help).size(9.8).color(ui::MUTED));
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                let avail = ui.available_width().max(360.0);
                let op_w = 44.0;
                let units = (subdiv * (self.cols_a + self.cols_b)).max(1) as f32;
                let unit_w = ((avail - op_w - 26.0) / units - 2.0).clamp(
                    if subdiv == 2 { 23.0 } else if self.complex { 56.0 } else { 36.0 },
                    if subdiv == 2 { 40.0 } else if self.complex { 88.0 } else { 60.0 },
                );
                let unit_h = if subdiv == 2 { 22.0 } else { 27.0 };
                ScrollArea::horizontal().id_salt("matrix-mathnx-eq").auto_shrink([false, true]).show(ui, |ui| {
                    let mut a_w = 0.0;
                    let mut b_w = 0.0;
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("MATRIX A").size(10.5).strong().color(ui::GOLD));
                                ui.label(RichText::new(format!("{}×{}", self.rows_a, self.cols_a)).monospace().size(10.0).color(ui::MUTED));
                            });
                            ui.add_space(2.0);
                            a_w = self.draw_ab_grid(ui, true, unit_w, unit_h);
                        });
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(Vec2::new(op_w, 58.0), Layout::top_down(Align::Center), |ui| {
                            ui.add_space(18.0);
                            ui.label(RichText::new("×").size(20.0).color(ui::MUTED));
                        });
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("MATRIX B").size(10.5).strong().color(ui::SKY));
                                ui.label(RichText::new(format!("{}×{}", self.cols_a, self.cols_b)).monospace().size(10.0).color(ui::MUTED));
                            });
                            ui.add_space(2.0);
                            b_w = self.draw_ab_grid(ui, false, unit_w, unit_h);
                        });
                    });
                    ui.add_space(10.0);
                    let indent = if self.grid_align { a_w + op_w + 12.0 } else { 0.0 };
                    ui.horizontal(|ui| {
                        if indent > 0.0 { ui.add_space(indent); }
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("RESULT A·B").size(10.5).strong().color(ui::TEAL));
                                ui.label(RichText::new(format!("{}×{}", self.rows_a, self.cols_b)).monospace().size(10.0).color(ui::MUTED));
                                ui.label(RichText::new("click a cell to focus").size(9.5).color(ui::MUTED));
                            });
                            ui.add_space(2.0);
                            self.draw_result(ui, unit_w, unit_h);
                        });
                    });
                    let _ = b_w;
                });
                ui.add_space(10.0);
                match self.equation() {
                    Some(parts) => {
                        egui::Frame::new().fill(ui::CARD).stroke(egui::Stroke::new(1.0, ui::BORDER)).corner_radius(8.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                            ui.label(RichText::new("Dot-product expansion").size(10.0).strong().color(ui::MUTED));
                            ui.horizontal_wrapped(|ui| {
                                for (txt, col) in parts {
                                    ui.label(RichText::new(txt).monospace().size(12.5).color(col));
                                }
                            });
                        });
                    }
                    None => {
                        ui.label(RichText::new("Select a cell in the result matrix to see how it is calculated, or use the step slider to iterate through all cells in the result matrix.").size(11.0).color(ui::MUTED));
                    }
                }
                ui.add_space(8.0);
                if self.complex {
                    egui::Frame::new().fill(ui::CARD).stroke(egui::Stroke::new(1.0, ui::BORDER)).corner_radius(8.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        ui.label(RichText::new("Complex numbers?").size(11.0).strong().color(ui::TEXT));
                        for p in &cfg.complex_help {
                            ui.label(RichText::new(p).size(10.2).color(ui::MUTED));
                        }
                    });
                }
            });
        });
    }
}
