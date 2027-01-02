//! Float Exposed — complete IEEE-754 explorer for half, bfloat16, float and
//! double: clickable bit pattern, editable value + sign/exponent/significand/
//! raw-hex/raw-decimal/%a fields with steppers, draggable significand–exponent
//! position chart, exact base-2/base-10 evaluations and prev/next deltas.
use crate::mathviz::ui;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use mathnx_math::config;
use mathnx_math::float_exposed::{ExactDisplay, FloatFormat, FloatVal};

fn field_strings(v: &FloatVal) -> [String; 6] {
    [
        v.sign().to_string(),
        v.exp().to_string(),
        v.mant().to_string(),
        format!("0x{:x}", v.raw),
        v.raw.to_string(),
        v.percent_a_string(),
    ]
}
fn parse_unsigned(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse::<u64>().ok()
}
fn parse_field_value(v: &FloatVal, index: usize, input: &str) -> Option<FloatVal> {
    let fmt = v.fmt;
    let trimmed = input.trim();
    match index {
        0 => {
            let s = trimmed.trim_start_matches('+');
            let n: i64 = s.parse().ok()?;
            if n != 0 && n != 1 {
                return None;
            }
            let mut out = *v;
            out.set_sign(n as u64);
            Some(out)
        }
        1 => {
            let n = parse_unsigned(trimmed)?;
            if n > fmt.max_exp() {
                return None;
            }
            let mut out = *v;
            out.set_exp(n);
            Some(out)
        }
        2 => {
            let n = parse_unsigned(trimmed)?;
            if n > fmt.max_mant() {
                return None;
            }
            let mut out = *v;
            out.set_mant(n);
            Some(out)
        }
        3 => {
            let hex = trimmed.trim_start_matches("0x").trim_start_matches("0X");
            if hex.is_empty() || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return None;
            }
            let n = u64::from_str_radix(hex, 16).ok()?;
            if n > fmt.max_val() {
                return None;
            }
            let mut out = *v;
            out.set_value(n);
            Some(out)
        }
        4 => {
            let n = parse_unsigned(trimmed)?;
            if n > fmt.max_val() {
                return None;
            }
            let mut out = *v;
            out.set_value(n);
            Some(out)
        }
        5 => FloatVal::from_percent_a(trimmed, fmt),
        _ => None,
    }
}
fn field_numeric_value(v: &FloatVal, index: usize) -> Option<u64> {
    match index {
        0 => Some(v.sign()),
        1 => Some(v.exp()),
        2 => Some(v.mant()),
        3 | 4 => Some(v.raw),
        _ => None,
    }
}
fn exact_text(e: &ExactDisplay, prefix: &str) -> String {
    match e {
        ExactDisplay::Special(s) | ExactDisplay::Plain(s) => format!("{prefix}{s}"),
        ExactDisplay::Finite { negative, mantissa, exp } => {
            format!("{prefix}{}{mantissa} × 10^{exp}", if *negative { "-" } else { "" })
        }
    }
}

pub struct FloatExposedApp {
    fmt: FloatFormat,
    val: FloatVal,
    main_text: String,
    main_invalid: bool,
    drafts: [String; 6],
    invalid: [bool; 6],
    status: String,
}

impl FloatExposedApp {
    pub fn new() -> Self {
        let cfg = config::float_exposed();
        let fmt = FloatFormat::from_name(&cfg.default_format).unwrap_or(FloatFormat::Float32);
        let raw = u64::from_str_radix(cfg.default_hex.trim_start_matches("0x").trim_start_matches("0X"), 16).unwrap_or(0x44bf9400);
        let val = FloatVal::new(raw & fmt.max_val(), fmt);
        let mut s = Self {
            fmt,
            val,
            main_text: String::new(),
            main_invalid: false,
            drafts: field_strings(&val),
            invalid: [false; 6],
            status: String::new(),
        };
        s.sync();
        s
    }
    fn sync(&mut self) {
        self.main_text = self.val.to_string();
        self.main_invalid = false;
        self.drafts = field_strings(&self.val);
        self.invalid = [false; 6];
    }
    fn set_value(&mut self, v: FloatVal) {
        self.val = v;
        self.fmt = v.fmt;
        self.sync();
    }
    fn switch_format(&mut self, fmt: FloatFormat) {
        if self.fmt == fmt {
            return;
        }
        let parsed = FloatVal::parse(&self.val.to_string(), fmt).unwrap_or_else(|| FloatVal::new(self.val.raw & fmt.max_val(), fmt));
        self.set_value(parsed);
        self.status = format!("Switched to {}", fmt.label());
    }
    fn commit_main(&mut self) {
        if let Some(v) = FloatVal::parse(&self.main_text, self.fmt) {
            self.set_value(v);
            self.status = "Parsed decimal value".into();
        } else {
            self.main_invalid = true;
        }
    }
    fn commit_field(&mut self, index: usize, raw: &str) {
        if let Some(v) = parse_field_value(&self.val, index, raw) {
            self.set_value(v);
            self.status = format!("Updated {}", index + 1);
        } else {
            self.invalid[index] = true;
        }
    }
    fn apply_delta(&mut self, index: usize, delta: i64) {
        let cur = self.val;
        let Some(current) = field_numeric_value(&cur, index) else { return };
        let fmt = cur.fmt;
        let max = match index {
            0 => 1,
            1 => fmt.max_exp(),
            2 => fmt.max_mant(),
            3 | 4 => fmt.max_val(),
            _ => return,
        };
        let next_num = (current as i128 + delta as i128).clamp(0, max as i128) as u64;
        let mut next = cur;
        match index {
            0 => next.set_sign(next_num),
            1 => next.set_exp(next_num),
            2 => next.set_mant(next_num),
            3 | 4 => next.set_value(next_num),
            _ => {}
        }
        self.set_value(next);
    }
    fn set_from_chart(&mut self, chart: Rect, pos: Pos2) {
        let cur = self.val;
        let fmt = cur.fmt;
        let u = ((pos.x - chart.left()) / chart.width().max(1.0)).clamp(0.0, 1.0) as f64;
        let v = (pos.y - chart.top()) / chart.height().max(1.0);
        let scaled = (u * 4_503_599_627_370_496.0).round() as u128;
        let mant = ((fmt.max_mant() as u128 * scaled) >> 52) as u64;
        let exp: u64 = if v < 0.0 {
            0
        } else if v > 1.0 {
            fmt.max_exp()
        } else {
            let scaled_exp = (v * 65536.0).round() as u64;
            (((fmt.max_exp().saturating_sub(2)) * scaled_exp) >> 16) + 1
        };
        let mut next = cur;
        next.set_mant(mant);
        next.set_exp(exp);
        self.set_value(next);
    }

    fn draw_chart(&mut self, ui: &mut egui::Ui) {
        let fmt = self.fmt;
        let v = self.val;
        let mant_width = fmt.mant_width();
        let max_exp = fmt.max_exp();
        let mant_pct = if max_exp > 0 { v.mant() as f64 / fmt.max_mant().max(1) as f64 } else { 0.0 };
        let exp = v.exp();
        let exp_pct = if exp == 0 {
            0.0
        } else if exp == max_exp {
            1.0
        } else {
            (exp as f64 - 1.0) / ((max_exp.saturating_sub(2)) as f64).max(1.0)
        };
        let (resp, p) = ui.allocate_painter(Vec2::new(ui.available_width().max(260.0), 190.0), Sense::click_and_drag());
        let rect = resp.rect;
        let plot = Rect::from_min_size(Pos2::new(rect.left() + 34.0, rect.top() + 10.0), Vec2::new(rect.width() - 82.0, 148.0));
        p.rect_filled(rect, 8.0, ui::c(0x0B1120));
        p.rect_filled(plot, 4.0, ui::c(0x0E1729));
        for k in 0..=4 {
            let x = plot.left() + plot.width() * k as f32 / 4.0;
            let y = plot.top() + plot.height() * k as f32 / 4.0;
            p.line_segment([Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())], Stroke::new(1.0, ui::ca(0x64748B, 45)));
            p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, ui::ca(0x64748B, 45)));
        }
        p.rect_stroke(plot, 4.0, Stroke::new(1.0, ui::BORDER), egui::StrokeKind::Inside);
        // Axis labels.
        ui::text(&p, plot.left(), plot.bottom() + 6.0, Align2::LEFT_TOP, "0", 9.5, ui::MUTED);
        ui::text(&p, plot.center().x, plot.bottom() + 6.0, Align2::CENTER_TOP, format!("significand 0 .. 2^{}-1", mant_width), 9.5, ui::MUTED);
        ui::text(&p, plot.right(), plot.top() - 4.0, Align2::RIGHT_BOTTOM, format!("exp {}", max_exp), 9.0, ui::MUTED);
        ui::text(&p, plot.right(), plot.bottom() + 6.0, Align2::RIGHT_TOP, format!("{}", max_exp.saturating_sub(1)), 9.0, ui::MUTED);
        ui::text(&p, plot.left() - 6.0, plot.top() + 2.0, Align2::RIGHT_TOP, "0", 9.0, ui::MUTED);
        ui::text(&p, plot.left() - 6.0, plot.top() + plot.height() * 0.5, Align2::RIGHT_CENTER, "1", 9.0, ui::MUTED);
        ui::text(&p, plot.left() - 6.0, plot.bottom() - 2.0, Align2::RIGHT_BOTTOM, format!("{}", max_exp.saturating_sub(1)), 9.0, ui::MUTED);
        let knob = Pos2::new(plot.left() + mant_pct as f32 * plot.width(), plot.top() + exp_pct as f32 * plot.height());
        p.line_segment([Pos2::new(knob.x, plot.top()), Pos2::new(knob.x, plot.bottom())], Stroke::new(1.0, ui::ca(0x38BDF8, 90)));
        p.line_segment([Pos2::new(plot.left(), knob.y), Pos2::new(plot.right(), knob.y)], Stroke::new(1.0, ui::ca(0xFBBF24, 90)));
        p.circle_filled(knob, 10.0, ui::ca(0x38BDF8, 50));
        p.circle_filled(knob, 6.0, ui::SKY);
        p.circle_stroke(knob, 6.0, Stroke::new(1.4, ui::TEXT));
        ui::text(&p, rect.left() + 10.0, rect.top() + 10.0, Align2::LEFT_TOP, "Position within significand–exponent range", 10.0, ui::TEXT);
        ui::text(&p, rect.right() - 10.0, rect.bottom() - 6.0, Align2::RIGHT_BOTTOM, "drag knob or click plot", 9.0, ui::MUTED);
        if resp.clicked() || resp.dragged() {
            if let Some(pos) = resp.interact_pointer_pos() {
                let clamped = Pos2::new(pos.x.clamp(plot.left(), plot.right()), pos.y.clamp(plot.top() - 14.0, plot.bottom() + 14.0));
                self.set_from_chart(plot, clamped);
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let cfg = config::float_exposed();
        let fmt = self.fmt;
        let v = self.val;
        ui::app_header(ui, &cfg.title, "Bit-level IEEE-754 explorer for half, bfloat16, float and double precision numbers", ui::SKY);
        let body_h = ui.available_height().max(360.0);
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(374.0, body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("float-mathnx-left").auto_shrink([false; 2]).show(ui, |ui| {
                    ui.set_width(360.0);
                    ui::section_title(ui, "Format");
                    ui.horizontal(|ui| {
                        for def in &cfg.formats {
                            let ff = FloatFormat::from_name(&def.name).unwrap_or(FloatFormat::Float32);
                            if ui.selectable_label(self.fmt == ff, &def.label).clicked() && self.fmt != ff {
                                self.switch_format(ff);
                            }
                        }
                    });
                    ui::section_title(ui, &cfg.value_label);
                    let main_col = if self.main_invalid { ui::c(0xF87171) } else { ui::TEXT };
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.main_text).font(FontId::monospace(14.0)).text_color(main_col).desired_width(f32::INFINITY));
                    if resp.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.commit_main();
                    } else if resp.changed() {
                        self.main_invalid = FloatVal::parse(&self.main_text, fmt).is_none();
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Set value").clicked() {
                            self.commit_main();
                        }
                        if ui.button("Reset").clicked() {
                            *self = Self::new();
                        }
                        ui.label(RichText::new(if self.main_invalid { "Invalid value" } else { "Press Enter to commit" }).size(9.8).color(if self.main_invalid { ui::c(0xF87171) } else { ui::MUTED }));
                    });
                    ui::section_title(ui, &cfg.bit_pattern_label);
                    let total = fmt.total_width();
                    let exp_w = fmt.exp_width();
                    let mut toggle: Option<u32> = None;
                    // Group into 16-bit chunks, each as two bytes.
                    let mut start = total;
                    while start > 0 {
                        let chunk_top = start;
                        let chunk_bot = start.saturating_sub(16);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            for byte_hi in (0..16u32).step_by(8) {
                                let hi = chunk_top.saturating_sub(byte_hi);
                                let lo = chunk_top.saturating_sub(byte_hi + 8).max(chunk_bot);
                                if hi <= lo {
                                    continue;
                                }
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 2.0;
                                    for pos_idx in 0..(hi - lo) {
                                        let bit = hi - 1 - pos_idx;
                                        let one = v.bit(bit) == 1;
                                        let col = if bit == total - 1 {
                                            ui::PINK
                                        } else if bit >= fmt.mant_width() {
                                            ui::GOLD
                                        } else {
                                            ui::SKY
                                        };
                                        let bg = if one { col } else { ui::c(0x172033) };
                                        let txt = RichText::new(if one { "1" } else { "0" })
                                            .monospace()
                                            .strong()
                                            .size(11.5)
                                            .color(if one { ui::c(0x0A0F18) } else { ui::MUTED });
                                        if ui
                                            .add(egui::Button::new(txt).min_size(Vec2::new(19.0, 23.0)).fill(bg).stroke(Stroke::new(0.5, ui::ca(0x334155, 160))))
                                            .on_hover_text(format!("Bit {} ({})", bit + 1, if bit == total - 1 { "sign" } else if bit >= fmt.mant_width() { "exponent" } else { "significand" }))
                                            .clicked()
                                        {
                                            toggle = Some(bit);
                                        }
                                    }
                                });
                            }
                        });
                        start = chunk_bot;
                    }
                    if let Some(bit) = toggle {
                        let mut next = self.val;
                        let cur = next.bit(bit) == 1;
                        next.set_bit(bit, !cur);
                        self.set_value(next);
                        self.status = format!("Toggled bit {}", bit + 1);
                    }
                    ui.horizontal(|ui| {
                        ui.colored_label(ui::PINK, "sign");
                        ui.colored_label(ui::GOLD, "exponent");
                        ui.colored_label(ui::SKY, "significand");
                    });
                    let _ = exp_w;
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("-1 ulp").clicked() {
                            let raw = self.val.raw.saturating_sub(1);
                            let f = self.fmt;
                            self.set_value(FloatVal::new(raw, f));
                        }
                        if ui.button("+1 ulp").clicked() {
                            let raw = (self.val.raw + 1).min(fmt.max_val());
                            let f = self.fmt;
                            self.set_value(FloatVal::new(raw, f));
                        }
                        if ui.button("+inf").clicked() {
                            let f = self.fmt;
                            self.set_value(FloatVal::new(f.plus_inf_raw(), f));
                        }
                        if ui.button("NaN").clicked() {
                            let f = self.fmt;
                            self.set_value(FloatVal::new(f.nan_raw(), f));
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(RichText::new(&cfg.hint).size(10.0).color(ui::MUTED));
                    ui.add_space(2.0);
                    ui.label(RichText::new(format!("{} {}", cfg.credit_prefix, cfg.credit_name)).size(9.5).color(ui::MUTED));
                    if !self.status.is_empty() {
                        ui.label(RichText::new(&self.status).size(10.0).color(ui::TEAL));
                    }
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Share hash:").size(9.8).color(ui::MUTED));
                        ui.label(RichText::new(self.val.url_hash()).monospace().size(9.5).color(ui::SKY));
                        if ui.small_button("Copy").clicked() {
                            ctx.copy_text(self.val.url_hash());
                            self.status = "Hash copied".into();
                        }
                    });
                });
            });
            ui.separator();
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), body_h), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("float-mathnx-right").auto_shrink([false; 2]).show(ui, |ui| {
                    ui::section_title(ui, "Fields — edit and press Enter, or use +/- steppers");
                    egui::Grid::new("float-field-grid").num_columns(2).spacing([12.0, 10.0]).show(ui, |ui| {
                        for i in 0..6 {
                            let max_val = match i {
                                0 => 1u64,
                                1 => fmt.max_exp(),
                                2 => fmt.max_mant(),
                                3 | 4 => fmt.max_val(),
                                _ => u64::MAX,
                            };
                            let num = field_numeric_value(&v, i);
                            let title = cfg.field_titles.get(i).cloned().unwrap_or_default();
                            ui.vertical(|ui| {
                                ui.set_width(300.0);
                                let col = match i {
                                    0 => ui::PINK,
                                    1 => ui::GOLD,
                                    2 => ui::SKY,
                                    _ => ui::MUTED,
                                };
                                ui.label(RichText::new(&title).size(10.0).strong().color(col));
                                ui.horizontal(|ui| {
                                    let can_minus = num.map(|n| n > 0).unwrap_or(false);
                                    let can_plus = num.map(|n| n < max_val).unwrap_or(false);
                                    if ui.add_enabled(can_minus, egui::Button::new("-").min_size(Vec2::new(24.0, 24.0))).clicked() {
                                        self.apply_delta(i, -1);
                                    }
                                    let txt_col = if self.invalid[i] { ui::c(0xF87171) } else { ui::TEXT };
                                    let resp = ui.add(egui::TextEdit::singleline(&mut self.drafts[i]).font(FontId::monospace(11.5)).text_color(txt_col).desired_width(196.0));
                                    if resp.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                                        let raw = self.drafts[i].clone();
                                        self.commit_field(i, &raw);
                                    } else if resp.changed() {
                                        let raw = self.drafts[i].clone();
                                        self.invalid[i] = parse_field_value(&self.val, i, &raw).is_none();
                                    }
                                    if ui.add_enabled(can_plus, egui::Button::new("+").min_size(Vec2::new(24.0, 24.0))).clicked() {
                                        self.apply_delta(i, 1);
                                    }
                                });
                            });
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui::section_title(ui, &cfg.position_label);
                    self.draw_chart(ui);
                    ui.add_space(8.0);
                    ui::section_title(ui, &cfg.base2_label);
                    let exp_is_max = v.exp() == fmt.max_exp();
                    let eval_col = if exp_is_max { ui::ca(0x94A3B8, 130) } else { ui::TEXT };
                    let sign_bits = if v.sign() == 1 { "1" } else { "0" };
                    let exp_bits = format!("{:0width$b}", v.exp(), width = fmt.exp_width() as usize);
                    let bias_bits = format!("{:0width$b}", v.bias(), width = fmt.exp_width() as usize);
                    let mant_bits = format!("{:0width$b}", v.mant(), width = fmt.mant_width() as usize);
                    let line2 = format!("(-1)^{sign_bits} × 2^({exp_bits}_2 - {bias_bits}_2) × {}.{}_2", v.implicit_bit(), mant_bits);
                    ui.label(RichText::new(line2).monospace().size(12.5).color(eval_col));
                    ui.add_space(6.0);
                    ui::section_title(ui, &cfg.base10_label);
                    let sign10 = if v.sign() == 0 { "1" } else { "-1" };
                    let line10 = format!("{sign10} × 2^{} × {}.{}", v.biased_exp(), v.implicit_bit(), v.mantissa_10_fraction_string());
                    ui.label(RichText::new(line10).monospace().size(12.5).color(eval_col));
                    ui.add_space(6.0);
                    ui::section_title(ui, &cfg.exact_label);
                    ui.label(RichText::new(exact_text(&v.exact_display(), "")).monospace().size(12.5).color(ui::TEXT));
                    ui.add_space(6.0);
                    if v.prev_next_delta_equal() {
                        ui::section_title(ui, &cfg.delta_prev_next_label);
                        ui.label(RichText::new(exact_text(&v.next_delta_display(), "±")).monospace().size(12.5).color(ui::SKY));
                    } else {
                        ui::section_title(ui, &cfg.delta_next_label);
                        ui.label(RichText::new(exact_text(&v.next_delta_display(), "")).monospace().size(12.5).color(ui::SKY));
                        ui::section_title(ui, &cfg.delta_prev_label);
                        ui.label(RichText::new(exact_text(&v.prev_delta_display(), "")).monospace().size(12.5).color(ui::TEAL));
                    }
                    ui.add_space(6.0);
                    egui::Frame::new().fill(ui::CARD).stroke(Stroke::new(1.0, ui::BORDER)).corner_radius(8.0).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                        ui.label(RichText::new(format!("value = {}", self.val.to_string())).monospace().size(12.0).color(ui::TEXT));
                        ui.label(RichText::new(format!("raw = 0x{:0width$x} = {}   |   as f64 = {:.17e}", v.raw, v.raw, v.to_f64(), width = (fmt.total_width() / 4) as usize)).monospace().size(11.0).color(ui::MUTED));
                        ui.label(RichText::new(format!("%a = {}   |   biased exponent {}   |   bias {}", v.percent_a_string(), v.biased_exp(), v.bias())).monospace().size(11.0).color(ui::MUTED));
                    });
                });
            });
        });
    }
}
