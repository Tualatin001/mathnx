//! Native EGUI desktop application for MathNX simulations.
//!
//! Model gallery, live paint-list canvas, full transport controls, presets,
//! actions, parameter sliders, telemetry, rolling scope, pointer drag/drop
//! (also while paused), wheel zoom, YAML scene export/import and a built-in
//! backend audit panel — all pure Rust without any browser or JavaScript.

use crate::mathviz;
use crate::render::EguiPaintRenderer;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use mathnx_runtime::World;
use mathnx_sim::{catalog, model_by_id, ModelMeta};
use std::time::Instant;

const DEFAULT_W: f64 = 960.0;
const DEFAULT_H: f64 = 600.0;

pub struct DesktopApp {
    catalog: Vec<ModelMeta>,
    viz_catalog: Vec<mathviz::VizMeta>,
    viz: mathviz::MathVizState,
    active_viz: Option<usize>,
    meta: ModelMeta,
    world: World,
    stage_renderer: EguiPaintRenderer,
    scope_renderer: EguiPaintRenderer,
    stage_rect: Option<Rect>,
    dragging: bool,
    paused: bool,
    time_scale: f64,
    tick_rate: f64,
    active_preset: Option<usize>,
    status: String,
    search: String,
    last_tick: Instant,
    fps_smooth: f32,
    last_frame_ms: f32,
    rust_ms: f32,
    show_scene: bool,
    show_help: bool,
    show_backend: bool,
    scene_text: String,
    max_frames: Option<u32>,
    frames: u32,
}

impl DesktopApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_model: Option<String>,
        initial_app: Option<String>,
        max_frames: Option<u32>,
    ) -> Self {
        configure_style(&cc.egui_ctx);
        Self::with_options(initial_model, initial_app, max_frames)
    }

    /// Construct the full desktop shell without an eframe window (used by the
    /// headless selftest). The caller installs the EGUI style on `ctx`.
    pub fn new_headless(
        initial_model: Option<String>,
        initial_app: Option<String>,
        max_frames: Option<u32>,
    ) -> Self {
        Self::with_options(initial_model, initial_app, max_frames)
    }

    fn with_options(
        initial_model: Option<String>,
        initial_app: Option<String>,
        max_frames: Option<u32>,
    ) -> Self {
        let meta_list = catalog();
        let viz_catalog = mathviz::catalog();
        let active_viz = initial_app.as_deref().and_then(mathviz::index_of);
        let model_choice = if active_viz.is_some() { None } else { initial_model };
        let start = model_choice
            .as_deref()
            .and_then(|id| meta_list.iter().find(|m| m.id == id).cloned())
            .unwrap_or_else(|| meta_list[0].clone());
        let world = World::new(start.id, DEFAULT_W, DEFAULT_H).expect("catalog model");
        let paused = world.is_paused();
        let time_scale = world.time_scale();
        let tick_rate = world.tick_rate_hz();
        let scene_text = world.scene_yaml();
        Self {
            catalog: meta_list,
            viz_catalog,
            viz: mathviz::MathVizState::new(),
            active_viz,
            meta: start,
            world,
            stage_renderer: EguiPaintRenderer::new(),
            scope_renderer: EguiPaintRenderer::new(),
            stage_rect: None,
            dragging: false,
            paused,
            time_scale,
            tick_rate,
            active_preset: None,
            status: "Ready".into(),
            search: String::new(),
            last_tick: Instant::now(),
            fps_smooth: 60.0,
            last_frame_ms: 16.7,
            rust_ms: 0.0,
            show_scene: false,
            show_help: false,
            show_backend: false,
            scene_text,
            max_frames,
            frames: 0,
        }
    }

    fn select_viz(&mut self, idx: usize) {
        if idx < self.viz_catalog.len() {
            self.active_viz = Some(idx);
            self.stage_rect = None;
            self.dragging = false;
            self.status = format!("Loaded MathViz · {}", self.viz_catalog[idx].id);
        }
    }

    fn select_model(&mut self, id: &str) {
        self.active_viz = None;
        if id == self.meta.id {
            return;
        }
        let Some(meta) = model_by_id(id) else {
            return;
        };
        match World::new(id, DEFAULT_W, DEFAULT_H) {
            Ok(mut world) => {
                world.set_paused(self.paused);
                let _ = world.set_time_scale(self.time_scale);
                let _ = world.set_tick_rate(self.tick_rate);
                self.world = world;
                self.meta = meta;
                self.active_preset = None;
                self.dragging = false;
                self.status = format!("Loaded {}", self.meta.id);
                self.scene_text = self.world.scene_yaml();
            }
            Err(err) => self.status = format!("Could not load {id}: {err}"),
        }
    }

    fn cycle_model(&mut self, delta: isize) {
        if let Some(cur) = self.active_viz {
            let n = self.viz_catalog.len() as isize;
            if n > 0 {
                let next = ((cur as isize + delta).rem_euclid(n)) as usize;
                self.select_viz(next);
            }
            return;
        }
        let Some(pos) = self.catalog.iter().position(|m| m.id == self.meta.id) else {
            return;
        };
        let n = self.catalog.len() as isize;
        let next = ((pos as isize + delta).rem_euclid(n)) as usize;
        let id = self.catalog[next].id.to_string();
        self.select_model(&id);
    }

    fn reset_model(&mut self) {
        self.world.reset();
        self.active_preset = None;
        self.status = "Reset physics & scope".into();
        self.scene_text = self.world.scene_yaml();
    }

    fn step_once(&mut self) {
        if let Err(err) = self.world.step_once() {
            self.status = format!("Step failed: {err}");
        } else {
            self.status = "Single fixed tick".into();
        }
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.world.set_paused(self.paused);
        self.status = if self.paused { "Paused" } else { "Running" }.into();
    }

    fn world_from_stage_pos(&self, rect: Rect, pos: Pos2) -> Option<(f64, f64)> {
        if rect.width() <= 1.0 || rect.height() <= 1.0 {
            return None;
        }
        let u = (pos.x - rect.min.x) / rect.width();
        let v = (pos.y - rect.min.y) / rect.height();
        Some((
            (u as f64) * self.world.width(),
            (v as f64) * self.world.height(),
        ))
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        if self.active_viz.is_some() {
            // While a MathViz screen is open the pointer belongs to that screen;
            // keep global Help / Backend / model-switch shortcuts available.
            let typing = ctx.egui_wants_keyboard_input();
            if !typing {
                let keys = ctx.input(|i| {
                    [
                        i.key_pressed(egui::Key::ArrowRight),
                        i.key_pressed(egui::Key::ArrowLeft),
                        i.key_pressed(egui::Key::H),
                        i.key_pressed(egui::Key::D),
                    ]
                });
                if keys[0] { self.cycle_model(1); }
                if keys[1] { self.cycle_model(-1); }
                if keys[2] { self.show_help = !self.show_help; }
                if keys[3] { self.show_backend = !self.show_backend; }
            }
            return;
        }
        let (pressed, down, released) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
            )
        });
        let pointer_pos = ctx.input(|i| i.pointer.interact_pos());
        let scroll = ctx.input(|i| i.smooth_scroll_delta.y);

        if let Some(rect) = self.stage_rect {
            let hovered = pointer_pos.map(|p| rect.contains(p)).unwrap_or(false);
            if pressed && hovered {
                if let Some(pos) = pointer_pos {
                    if let Some((wx, wy)) = self.world_from_stage_pos(rect, pos) {
                        self.world.pointer_down(wx, wy);
                        self.dragging = true;
                    }
                }
            } else if self.dragging && down {
                if let Some(pos) = pointer_pos {
                    if let Some((wx, wy)) = self.world_from_stage_pos(rect, pos) {
                        self.world.pointer_move(wx, wy);
                    }
                }
            } else if self.dragging && (released || !down) {
                let (wx, wy) = pointer_pos
                    .and_then(|p| self.world_from_stage_pos(rect, p))
                    .unwrap_or_else(|| {
                        let inp = self.world.input();
                        (inp.x, inp.y)
                    });
                self.world.pointer_up(wx, wy);
                self.dragging = false;
            }
            if hovered && scroll.abs() > 0.01 {
                self.world.wheel(scroll as f64);
            }
        }

        let typing = ctx.egui_wants_keyboard_input();
        if !typing {
            let keys = ctx.input(|i| {
                [
                    i.key_pressed(egui::Key::Space),
                    i.key_pressed(egui::Key::R),
                    i.key_pressed(egui::Key::Period),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::H),
                    i.key_pressed(egui::Key::D),
                ]
            });
            if keys[0] {
                self.toggle_pause();
            }
            if keys[1] {
                self.reset_model();
            }
            if keys[2] {
                self.step_once();
            }
            if keys[3] {
                self.cycle_model(1);
            }
            if keys[4] {
                self.cycle_model(-1);
            }
            if keys[5] {
                self.show_help = !self.show_help;
            }
            if keys[6] {
                self.show_backend = !self.show_backend;
            }
        }
    }

    fn advance(&mut self) {
        let now = Instant::now();
        let dt = (now.duration_since(self.last_tick).as_secs_f64()).clamp(0.0, 0.1);
        self.last_tick = now;
        if dt > 0.0 {
            let inst = 1.0 / dt as f32;
            self.fps_smooth = self.fps_smooth * 0.9 + inst.min(240.0) * 0.1;
            self.last_frame_ms = dt as f32 * 1000.0;
        }
        let t0 = Instant::now();
        if self.active_viz.is_none() {
            let _ = self.world.advance(dt);
        }
        self.rust_ms = t0.elapsed().as_secs_f32() * 1000.0;
        if self.world.is_paused() != self.paused {
            self.paused = self.world.is_paused();
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("MathNX")
                    .strong()
                    .size(18.0)
                    .color(Color32::from_rgb(0x62, 0xE3, 0xC4)),
            );
            ui.label(
                RichText::new("Desktop Computation Observatory")
                    .size(13.0)
                    .color(Color32::from_gray(175)),
            );
            ui.separator();
            if let Some(vi) = self.active_viz {
                let m = &self.viz_catalog[vi];
                ui.label(
                    RichText::new(format!(
                        "MathViz {:02}/{:02}",
                        vi + 1,
                        self.viz_catalog.len()
                    ))
                    .monospace()
                    .size(11.0)
                    .color(Color32::from_rgb(0x62, 0xE3, 0xC4)),
                );
                ui.label(RichText::new(&m.title).strong().size(13.0).color(m.accent));
                if !m.source.is_empty() {
                    ui.label(
                        RichText::new(format!("· {}", m.source))
                            .size(10.5)
                            .color(Color32::from_gray(150)),
                    );
                }
            } else {
                ui.label(
                    RichText::new(self.meta.kicker)
                        .monospace()
                        .size(11.0)
                        .color(Color32::from_gray(150)),
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Help · H").clicked() {
                    self.show_help = true;
                }
                if ui.button("Backend · D").clicked() {
                    self.show_backend = true;
                }
                if self.active_viz.is_none() && ui.button("Scene YAML").clicked() {
                    self.scene_text = self.world.scene_yaml();
                    self.show_scene = true;
                }
                ui.label(
                    RichText::new(format!(
                        "{:.0} fps · {:.1} ms",
                        self.fps_smooth, self.last_frame_ms
                    ))
                    .monospace()
                    .size(10.0)
                    .color(Color32::from_gray(160)),
                );
            });
        });
    }

    fn gallery_panel(&mut self, ui: &mut egui::Ui) {
        enum Pick {
            Model(String),
            Viz(usize),
        }
        let mut clicked: Option<Pick> = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new("SIMULATIONS").strong().size(11.0));
            ui.label(
                RichText::new(format!("{}", self.catalog.len()))
                    .monospace()
                    .size(10.0)
                    .color(Color32::from_gray(150)),
            );
            ui.label(RichText::new("· MATHVIZ").strong().size(11.0));
            ui.label(
                RichText::new(format!("{}", self.viz_catalog.len()))
                    .monospace()
                    .size(10.0)
                    .color(Color32::from_rgb(0x62, 0xE3, 0xC4)),
            );
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search models & visualizations…"),
        );
        ui.add_space(4.0);
        let query = self.search.trim().to_lowercase();
        let mut categories: Vec<(String, String)> = Vec::new();
        for m in &self.catalog {
            let key = m.category.to_string();
            if !categories.iter().any(|(k, _)| *k == key) {
                categories.push((key, m.category_label.to_string()));
            }
        }
        egui::ScrollArea::vertical()
            .id_salt("mathnx-gallery-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (cat, label) in &categories {
                    let models: Vec<&ModelMeta> = self
                        .catalog
                        .iter()
                        .filter(|m| m.category == cat)
                        .filter(|m| {
                            query.is_empty()
                                || m.id.to_lowercase().contains(&query)
                                || m.title_plain.to_lowercase().contains(&query)
                                || m.title_serif.to_lowercase().contains(&query)
                                || m.kicker.to_lowercase().contains(&query)
                        })
                        .collect();
                    if models.is_empty() {
                        continue;
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(label.to_uppercase())
                            .size(9.5)
                            .strong()
                            .color(Color32::from_gray(135)),
                    );
                    for m in models {
                        let selected = self.active_viz.is_none() && m.id == self.meta.id;
                        let accent = parse_hex(m.accent);
                        let text = format!("{} {}", m.title_plain, m.title_serif);
                        let resp = ui.add(
                            egui::Button::new(RichText::new(text).size(12.5).color(if selected {
                                Color32::WHITE
                            } else {
                                Color32::from_gray(205)
                            }))
                            .fill(if selected {
                                accent.linear_multiply(0.45)
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if selected {
                                Stroke::new(1.0, accent)
                            } else {
                                Stroke::NONE
                            })
                            .min_size(Vec2::new(ui.available_width(), 26.0)),
                        );
                        if resp.clicked() {
                            clicked = Some(Pick::Model(m.id.to_string()));
                        }
                    }
                }

                // MathViz suite (config/apps.yaml drives titles, sources, accents).
                ui.add_space(8.0);
                ui.separator();
                let viz_matches: Vec<usize> = self
                    .viz_catalog
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| {
                        query.is_empty()
                            || v.id.to_lowercase().contains(&query)
                            || v.title.to_lowercase().contains(&query)
                            || v.short.to_lowercase().contains(&query)
                            || v.blurb.to_lowercase().contains(&query)
                            || v.source.to_lowercase().contains(&query)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if !viz_matches.is_empty() {
                    ui.label(
                        RichText::new("MATHVIZ VISUALIZATIONS")
                            .size(9.5)
                            .strong()
                            .color(Color32::from_rgb(0x62, 0xE3, 0xC4)),
                    );
                    for i in viz_matches {
                        let v = &self.viz_catalog[i];
                        let selected = self.active_viz == Some(i);
                        let accent = v.accent;
                        let text = format!("{:02}  {}", i + 1, v.title);
                        let resp = ui.add(
                            egui::Button::new(RichText::new(text).size(12.0).color(if selected {
                                Color32::from_rgb(8, 15, 24)
                            } else {
                                Color32::from_gray(205)
                            }))
                            .fill(if selected {
                                accent
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if selected {
                                Stroke::new(1.0, accent)
                            } else {
                                Stroke::NONE
                            })
                            .min_size(Vec2::new(ui.available_width(), 25.0)),
                        );
                        if resp.clicked() {
                            clicked = Some(Pick::Viz(i));
                        }
                    }
                }
            });
        match clicked {
            Some(Pick::Model(id)) => self.select_model(&id),
            Some(Pick::Viz(i)) => self.select_viz(i),
            None => {}
        }
        ui.add_space(4.0);
        ui.separator();
        ui.label(
            RichText::new(
                "Sims: drag to grab/orbit · scroll zoom · Space pause · R reset · . step\nMathViz: ←/→ switch visualization · each screen has its own controls & hints",
            )
            .size(9.0)
            .color(Color32::from_gray(130)),
        );
    }

    fn controls_panel(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // transport
                ui.horizontal(|ui| {
                    let play_label = if self.paused {
                        "▶ Play"
                    } else {
                        "❚❚ Pause"
                    };
                    if ui.button(play_label).clicked() {
                        self.toggle_pause();
                    }
                    if ui.button("↺ Reset").clicked() {
                        self.reset_model();
                    }
                    if ui.button("⏭ Step").clicked() {
                        self.step_once();
                    }
                });
                ui.add_space(4.0);
                let mut ts = self.time_scale;
                if ui
                    .add(
                        egui::Slider::new(&mut ts, 0.0..=4.0)
                            .step_by(0.05)
                            .text("Time scale"),
                    )
                    .changed()
                {
                    if let Ok(applied) = self.world.set_time_scale(ts) {
                        self.time_scale = applied;
                    }
                }
                let mut hz = self.tick_rate;
                if ui
                    .add(
                        egui::Slider::new(&mut hz, 10.0..=240.0)
                            .step_by(5.0)
                            .text("Tick rate (Hz)"),
                    )
                    .changed()
                {
                    if let Ok(applied) = self.world.set_tick_rate(hz) {
                        self.tick_rate = applied;
                    }
                }
                if !self.status.is_empty() {
                    ui.label(
                        RichText::new(&self.status)
                            .size(10.0)
                            .color(Color32::from_gray(155)),
                    );
                }
                ui.separator();

                // presets
                if !self.meta.presets.is_empty() {
                    ui.label(
                        RichText::new("PRESETS")
                            .strong()
                            .size(10.5)
                            .color(Color32::from_gray(160)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for (i, preset) in self.meta.presets.iter().enumerate() {
                            let selected = self.active_preset == Some(i);
                            if ui.selectable_label(selected, preset.name).clicked()
                                && self.world.apply_preset_index(i).is_ok()
                            {
                                self.active_preset = Some(i);
                                self.status = format!("Preset · {}", preset.name);
                            }
                        }
                    });
                    ui.add_space(4.0);
                }

                // actions
                if !self.meta.actions.is_empty() {
                    ui.label(
                        RichText::new("ACTIONS")
                            .strong()
                            .size(10.5)
                            .color(Color32::from_gray(160)),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for action in &self.meta.actions {
                            if ui.button(format!("⚡ {}", action.label)).clicked()
                                && self.world.action(action.key).is_ok()
                            {
                                self.status = format!("Action · {}", action.label);
                            }
                        }
                    });
                    ui.add_space(4.0);
                }

                // parameters
                ui.separator();
                ui.label(
                    RichText::new("PARAMETERS")
                        .strong()
                        .size(10.5)
                        .color(Color32::from_gray(160)),
                );
                let mut changed: Option<(String, f64)> = None;
                for p in &self.meta.params {
                    let mut val = self.world.param_value(p.key).unwrap_or(p.default);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(p.label).size(11.0));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{:.*} {}",
                                    p.decimals as usize, val, p.unit
                                ))
                                .monospace()
                                .size(10.5)
                                .color(Color32::from_rgb(0x9F, 0xE8, 0x70)),
                            );
                        });
                    });
                    let slider = ui.add(
                        egui::Slider::new(&mut val, p.min..=p.max)
                            .step_by(p.step)
                            .show_value(false),
                    );
                    if slider.changed() {
                        changed = Some((p.key.to_string(), val));
                    }
                }
                if let Some((key, value)) = changed {
                    if let Ok(applied) = self.world.set_param(&key, value) {
                        self.active_preset = None;
                        self.status = format!("{key} = {applied:.3}");
                    }
                }
                ui.separator();

                // scope
                let legend = self.meta.scope_title;
                ui.label(
                    RichText::new(format!("SCOPE · {legend}"))
                        .strong()
                        .size(10.0)
                        .color(Color32::from_gray(160)),
                );
                let scope_size = Vec2::new(ui.available_width().max(120.0), 104.0);
                let (resp, painter) = ui.allocate_painter(scope_size, Sense::hover());
                let rect = resp.rect;
                painter.rect_filled(rect, 8.0, Color32::from_rgb(7, 12, 18));
                painter.rect_stroke(
                    rect,
                    8.0,
                    Stroke::new(1.0, Color32::from_gray(45)),
                    egui::StrokeKind::Inside,
                );
                let ctx = ui.ctx().clone();
                self.scope_renderer.draw(
                    &ctx,
                    &painter,
                    rect.shrink(2.0),
                    self.world.scope_painter(),
                );
                ui.horizontal_wrapped(|ui| {
                    for (i, leg) in self.meta.scope_legend.iter().enumerate() {
                        let col = if i == 0 {
                            Color32::from_rgb(0xFF, 0xC1, 0x5E)
                        } else {
                            Color32::from_rgb(0xFF, 0x7A, 0x62)
                        };
                        ui.label(RichText::new("●").color(col).size(9.0));
                        ui.label(RichText::new(*leg).size(9.5).color(Color32::from_gray(160)));
                    }
                });
                ui.separator();

                // telemetry
                ui.label(
                    RichText::new("OBSERVABLES")
                        .strong()
                        .size(10.5)
                        .color(Color32::from_gray(160)),
                );
                let telemetry = self.world.telemetry();
                egui::Grid::new("telemetry_grid")
                    .num_columns(2)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        for row in telemetry {
                            ui.label(
                                RichText::new(row.label)
                                    .size(10.5)
                                    .color(Color32::from_gray(150)),
                            );
                            ui.label(
                                RichText::new(format!("{} {}", row.value, row.unit))
                                    .monospace()
                                    .size(11.0)
                                    .color(Color32::from_rgb(0xE8, 0xEE, 0xF5)),
                            );
                            ui.end_row();
                        }
                    });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{}×{} · {} stage calls · {} fields · {:.1} KB paint",
                        self.world.width().round() as i64,
                        self.world.height().round() as i64,
                        self.world.stats().stage_draw_calls,
                        self.world.stats().field_count,
                        self.world.stats().stage_data_len as f64 * 4.0 / 1024.0
                    ))
                    .monospace()
                    .size(9.0)
                    .color(Color32::from_gray(120)),
                );
            });
    }

    fn stage_panel(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let aspect = self.world.width() as f32 / self.world.height().max(1.0) as f32;
        let width = avail.x.max(320.0);
        let height = (width / aspect).min((avail.y - 54.0).max(220.0));
        let width = height * aspect;
        let desired = Vec2::new(width.min(avail.x.max(320.0)), height);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    self.meta.title_plain, self.meta.title_serif
                ))
                .strong()
                .size(18.0),
            );
            ui.label(
                RichText::new(self.meta.kicker)
                    .size(10.5)
                    .color(Color32::from_gray(145)),
            );
        });
        ui.add_space(4.0);
        ui.vertical_centered(|ui| {
            let (resp, painter) = ui.allocate_painter(desired, Sense::click_and_drag());
            let rect = resp.rect;
            self.stage_rect = Some(rect);
            painter.rect_filled(rect, 14.0, Color32::from_rgb(5, 9, 15));
            let ctx = ui.ctx().clone();
            self.stage_renderer
                .draw(&ctx, &painter, rect, self.world.stage());
            // border + live/paused pill + title
            painter.rect_stroke(
                rect,
                14.0,
                Stroke::new(1.0, Color32::from_gray(45)),
                egui::StrokeKind::Inside,
            );
            let pill_rect =
                Rect::from_min_size(rect.min + Vec2::new(12.0, 12.0), Vec2::new(98.0, 22.0));
            painter.rect_filled(
                pill_rect,
                11.0,
                Color32::from_rgba_unmultiplied(8, 14, 20, 185),
            );
            painter.text(
                pill_rect.center(),
                Align2::CENTER_CENTER,
                if self.paused {
                    "❚❚ PAUSED"
                } else {
                    "● LIVE"
                },
                FontId::monospace(9.5),
                if self.paused {
                    Color32::from_rgb(0xFF, 0xC9, 0x8B)
                } else {
                    Color32::from_rgb(0x89, 0xF0, 0xD8)
                },
            );
            if self.dragging {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                    if rect.contains(pos) {
                        painter.circle_stroke(
                            pos,
                            10.0,
                            Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                    }
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(self.meta.hint)
                    .size(10.5)
                    .color(Color32::from_gray(170)),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Rust {:.2} ms/frame", self.rust_ms))
                        .monospace()
                        .size(9.5)
                        .color(Color32::from_gray(125)),
                );
            });
        });
    }

    fn scene_window(&mut self, ctx: &egui::Context) {
        if !self.show_scene {
            return;
        }
        let mut open = true;
        egui::Window::new("Scene / Settings YAML")
            .open(&mut open)
            .default_size([440.0, 380.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Copy").clicked() {
                        ctx.copy_text(self.scene_text.clone());
                        self.status = "Scene YAML copied".into();
                    }
                    if ui.button("Refresh from world").clicked() {
                        self.scene_text = self.world.scene_yaml();
                    }
                    if ui.button("Apply").clicked() {
                        match self.world.load_scene_yaml(&self.scene_text) {
                            Ok(()) => {
                                self.paused = self.world.is_paused();
                                self.time_scale = self.world.time_scale();
                                self.tick_rate = self.world.tick_rate_hz();
                                self.active_preset = None;
                                self.status = "Scene YAML applied".into();
                            }
                            Err(err) => self.status = format!("Scene error: {err}"),
                        }
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.scene_text)
                        .code_editor()
                        .desired_rows(18)
                        .desired_width(f32::INFINITY),
                );
            });
        self.show_scene = open;
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let mut open = true;
        egui::Window::new("MathNX Desktop · Help").open(&mut open).show(ctx, |ui| {
            ui.label(RichText::new("Pure-Rust MathNX backend & CLI").strong());
            ui.label("Every simulation runs the pure-Rust mathnx-runtime::World backend: deterministic fixed-step physics, catalog parameters, presets, actions, telemetry, scope history and packed paint lists. This native shell replays that paint list directly with egui, with no webview or JavaScript.");
            ui.separator();
            ui.label(RichText::new("Interaction").strong());
            ui.label("• Drag on the canvas to grab bodies/cloth, paint fluids, perturb orbits, orbit 3D cloth, aim the gravity assist, push towers or rev the engine.\n• Interaction keeps working while paused (the simulation clock stays frozen).\n• Scroll over the canvas to zoom.\n• Space pause/resume · R reset · . single tick · ←/→ switch model · H help · D backend.");
            ui.separator();
            ui.label(RichText::new("Scene YAML").strong());
            ui.label("Use Scene YAML to copy, edit and apply the exact backend scene/settings document (model, params, pause, time scale, tick rate, viewport).");
        });
        self.show_help = open;
    }

    fn backend_window(&mut self, ctx: &egui::Context) {
        if !self.show_backend {
            return;
        }
        let mut open = true;
        let apps_config = mathnx_math::config::apps();
        let configs = [
            "apps",
            "fft2d",
            "complex_exp",
            "gaussian",
            "matrix",
            "quad_ellipse",
            "quadratic_sieve",
            "fft_cube",
            "sevensets",
            "float_exposed",
            "planisphere",
            "mind",
            "attention",
            "lattices",
            "prisoners_kaleidoscope",
        ];
        egui::Window::new("MathNX backend status")
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(RichText::new("Pure-Rust native stack").strong());
                ui.label(format!(
                    "Embedded math apps config: \"{}\" · {} app entries",
                    apps_config.title,
                    apps_config.apps.len()
                ));
                ui.label(format!(
                    "Simulation catalog: {} models · {} categories",
                    self.catalog.len(),
                    self.catalog
                        .iter()
                        .map(|m| m.category)
                        .collect::<std::collections::BTreeSet<_>>()
                        .len()
                ));
                ui.label(format!(
                    "Paint-layer protocol: mathnx-gfx · runtime ABI v{}",
                    mathnx_runtime::ABI_VERSION
                ));
                ui.label(format!(
                    "Math kernels: mathnx-math · {} embedded YAML configs",
                    configs.len()
                ));
                ui.label(format!(
                    "Catalog YAML: {} lines · {} bytes (serde_yaml)",
                    mathnx_sim::catalog_yaml().lines().count(),
                    mathnx_sim::catalog_yaml().len()
                ));
                ui.separator();
                ui.label(RichText::new("Current simulation").strong());
                egui::Grid::new("backend_grid")
                    .num_columns(2)
                    .spacing([12.0, 3.0])
                    .show(ui, |ui| {
                        for (label, value) in [
                            ("Model", self.meta.id.to_string()),
                            ("Category", self.meta.category_label.to_string()),
                            (
                                "Viewport",
                                format!(
                                    "{} × {}",
                                    self.world.width().round() as i64,
                                    self.world.height().round() as i64
                                ),
                            ),
                            ("Tick rate", format!("{:.0} Hz", self.tick_rate)),
                            ("Time scale", format!("{:.2}×", self.time_scale)),
                            (
                                "Paint list",
                                format!(
                                    "{} cmds · {} fields · {:.1} KB",
                                    self.world.stats().stage_cmds_len,
                                    self.world.stats().field_count,
                                    self.world.stats().stage_data_len as f64 * 4.0 / 1024.0
                                ),
                            ),
                        ] {
                            ui.label(RichText::new(label).color(Color32::from_gray(150)));
                            ui.label(RichText::new(value).monospace());
                            ui.end_row();
                        }
                    });
                ui.separator();
                ui.label(
                    RichText::new(
                        "All data documents are YAML; the application links no web, WASM, JS or JSON stack.",
                    )
                    .size(10.0)
                    .color(Color32::from_gray(150)),
                );
            });
        self.show_backend = open;
    }
}

impl eframe::App for DesktopApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_input(&ctx);
        self.advance();

        egui::Panel::top("topbar")
            .frame(
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .fill(Color32::from_rgb(9, 14, 21)),
            )
            .show(ui, |ui| self.top_bar(ui));
        egui::Panel::left("gallery")
            .resizable(true)
            .default_size(228.0)
            .frame(
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(8))
                    .fill(Color32::from_rgb(11, 16, 23)),
            )
            .show(ui, |ui| self.gallery_panel(ui));
        if self.active_viz.is_none() {
            egui::Panel::right("controls")
                .resizable(true)
                .default_size(320.0)
                .frame(
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(8))
                        .fill(Color32::from_rgb(11, 16, 23)),
                )
                .show(ui, |ui| self.controls_panel(ui));
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(10))
                    .fill(Color32::from_rgb(7, 11, 17)),
            )
            .show(ui, |ui| {
                if let Some(vi) = self.active_viz {
                    let ctx = ui.ctx().clone();
                    self.viz.ui(vi, ui, &ctx);
                } else {
                    self.stage_panel(ui);
                }
            });

        self.scene_window(&ctx);
        self.help_window(&ctx);
        self.backend_window(&ctx);

        self.frames += 1;
        if let Some(max) = self.max_frames {
            if self.frames >= max {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn parse_hex(hex: &str) -> Color32 {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        if let Ok(v) = u32::from_str_radix(h, 16) {
            return Color32::from_rgb(
                ((v >> 16) & 255) as u8,
                ((v >> 8) & 255) as u8,
                (v & 255) as u8,
            );
        }
    }
    Color32::from_rgb(0x62, 0xE3, 0xC4)
}

fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(10, 15, 22);
    visuals.window_fill = Color32::from_rgb(13, 19, 27);
    visuals.extreme_bg_color = Color32::from_rgb(6, 10, 16);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x62, 0xE3, 0xC4, 55);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(17, 25, 35);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(26, 38, 52);
    visuals.widgets.active.bg_fill = Color32::from_rgb(30, 48, 62);
    ctx.set_visuals(visuals);
}
