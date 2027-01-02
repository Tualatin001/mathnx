#![allow(clippy::all)]
//! Native MathNX runtime for embedding the simulation library.
//!
//! This module is the safe Rust core behind the C ABI. A [`World`] owns one of
//! the 20 catalog simulation modules, a fixed-timestep accumulator, pointer
//! input, the packed stage/scope paint lists and simulation-field textures.
//!
//! Game-loop contract:
//!   * call [`World::advance`] once per rendered frame with the real elapsed
//!     seconds — it converts time into deterministic 1/tick_rate simulation
//!     ticks (scaled by `time_scale`) and refreshes the paint lists;
//!   * or drive physics manually with [`World::step`] / [`World::step_once`];
//!   * mutations (`set_param`, `action`, `apply_preset`, `reset`, ...)
//!     refresh the paint lists immediately so buffers are always current.
//!
//! All paint-list buffers are owned by the world and stay valid until the next
//! call that mutates or renders that world.

use mathnx_gfx::{Painter, KIND_FIELD};
use mathnx_sim::{catalog, draw_scope_panel, Input, Metric, ModelMeta, Sim, SCOPE_CAP};
use serde::Serialize;
use serde_json::{json, Map, Value as JsonValue};
use serde_yaml_ng::Value;
use std::collections::{BTreeMap, VecDeque};
use std::fmt;

/// C ABI / runtime contract version. Increment on breaking layout or API changes.
pub const ABI_VERSION: u32 = 1;

pub const KN_OK: i32 = 0;
pub const KN_ERR_INVALID_ARGUMENT: i32 = 1;
pub const KN_ERR_UNKNOWN_MODEL: i32 = 2;
pub const KN_ERR_UNKNOWN_PARAM: i32 = 3;
pub const KN_ERR_UNKNOWN_PRESET: i32 = 4;
pub const KN_ERR_UNKNOWN_ACTION: i32 = 5;
pub const KN_ERR_INVALID_VALUE: i32 = 6;
pub const KN_ERR_INVALID_YAML: i32 = 7;
/// Legacy alias for the invalid scene-document error code.
pub const KN_ERR_INVALID_JSON: i32 = KN_ERR_INVALID_YAML;
pub const KN_ERR_NULL_POINTER: i32 = 8;
pub const KN_ERR_PANIC: i32 = 100;
pub const KN_ERR_INTERNAL: i32 = 101;

pub const MIN_WORLD_DIM: f64 = 16.0;
pub const MAX_WORLD_DIM: f64 = 16_384.0;
pub const MIN_TICK_RATE: f64 = 10.0;
pub const MAX_TICK_RATE: f64 = 240.0;
pub const DEFAULT_TICK_RATE: f64 = 60.0;
pub const MIN_TIME_SCALE: f64 = 0.0;
pub const MAX_TIME_SCALE: f64 = 16.0;
pub const DEFAULT_MAX_SUBSTEPS: u32 = 8;
pub const MAX_MAX_SUBSTEPS: u32 = 64;
pub const MAX_RAW_DT: f64 = 0.25;

/// Errors returned by the safe runtime and mapped onto C status codes.
#[derive(Debug, Clone, PartialEq)]
pub enum WorldError {
    InvalidArgument(String),
    UnknownModel(String),
    UnknownParam(String),
    UnknownPreset(String),
    UnknownAction(String),
    InvalidValue(String),
    InvalidYaml(String),
    /// Legacy JSON scene-document error (kept for old app/CLI compatibility).
    InvalidJson(String),
}

impl WorldError {
    pub fn code(&self) -> i32 {
        match self {
            WorldError::InvalidArgument(_) => KN_ERR_INVALID_ARGUMENT,
            WorldError::UnknownModel(_) => KN_ERR_UNKNOWN_MODEL,
            WorldError::UnknownParam(_) => KN_ERR_UNKNOWN_PARAM,
            WorldError::UnknownPreset(_) => KN_ERR_UNKNOWN_PRESET,
            WorldError::UnknownAction(_) => KN_ERR_UNKNOWN_ACTION,
            WorldError::InvalidValue(_) => KN_ERR_INVALID_VALUE,
            WorldError::InvalidYaml(_) | WorldError::InvalidJson(_) => KN_ERR_INVALID_YAML,
        }
    }
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorldError::InvalidArgument(m) => write!(f, "invalid argument: {}", m),
            WorldError::UnknownModel(m) => write!(f, "unknown model: {}", m),
            WorldError::UnknownParam(m) => write!(f, "unknown parameter: {}", m),
            WorldError::UnknownPreset(m) => write!(f, "unknown preset: {}", m),
            WorldError::UnknownAction(m) => write!(f, "unknown action: {}", m),
            WorldError::InvalidValue(m) => write!(f, "invalid value: {}", m),
            WorldError::InvalidYaml(m) => write!(f, "invalid YAML: {}", m),
            WorldError::InvalidJson(m) => write!(f, "invalid JSON: {}", m),
        }
    }
}

impl std::error::Error for WorldError {}

/// Plain snapshot of runtime and paint-list counters.
#[derive(Debug, Clone)]
pub struct WorldStats {
    pub abi_version: u32,
    pub paused: bool,
    pub ticks: u64,
    pub frames: u64,
    pub last_ticks: u32,
    pub fixed_hz: f64,
    pub fixed_dt: f64,
    pub time_scale: f64,
    pub accumulator: f64,
    pub sim_time: f64,
    pub wall_time: f64,
    pub width: f64,
    pub height: f64,
    pub scope_width: f64,
    pub scope_height: f64,
    pub stage_draw_calls: u32,
    pub scope_draw_calls: u32,
    pub stage_cmds_len: i32,
    pub stage_data_len: i32,
    pub stage_tex_len: i32,
    pub scope_cmds_len: i32,
    pub scope_data_len: i32,
    pub scope_tex_len: i32,
    pub field_count: i32,
}

/// One embedded simulation instance with its own clock, input and paint lists.
pub struct World {
    meta: ModelMeta,
    index: usize,
    sim: Sim,
    width: f64,
    height: f64,
    scope_w: f64,
    scope_h: f64,
    stage: Painter,
    scope: Painter,
    input: Input,
    paused: bool,
    time_scale: f64,
    fixed_hz: f64,
    fixed_dt: f64,
    max_substeps: u32,
    accumulator: f64,
    sim_time: f64,
    wall_time: f64,
    ticks: u64,
    frames: u64,
    last_ticks: u32,
    param_values: BTreeMap<String, f64>,
    scope_hist: Vec<VecDeque<f64>>,
    scope_lo: f64,
    scope_hi: f64,
    scope_init: bool,
}

fn valid_dim(v: f64) -> bool {
    v.is_finite() && (MIN_WORLD_DIM..=MAX_WORLD_DIM).contains(&v)
}

impl World {
    /// Create a world for `model_id` at a logical viewport size.
    pub fn new(model_id: &str, width: f64, height: f64) -> Result<World, WorldError> {
        if !valid_dim(width) || !valid_dim(height) {
            return Err(WorldError::InvalidArgument(format!(
                "width and height must be finite and within [{MIN_WORLD_DIM}, {MAX_WORLD_DIM}]"
            )));
        }
        let meta_list = catalog();
        let index = meta_list
            .iter()
            .position(|m| m.id == model_id)
            .ok_or_else(|| WorldError::UnknownModel(model_id.to_string()))?;
        let meta = meta_list[index].clone();
        let mut w = World {
            meta,
            index,
            sim: Sim::new(model_id, width, height),
            width,
            height,
            scope_w: 240.0,
            scope_h: 96.0,
            stage: Painter::new(),
            scope: Painter::new(),
            input: Input::default(),
            paused: false,
            time_scale: 1.0,
            fixed_hz: DEFAULT_TICK_RATE,
            fixed_dt: 1.0 / DEFAULT_TICK_RATE,
            max_substeps: DEFAULT_MAX_SUBSTEPS,
            accumulator: 0.0,
            sim_time: 0.0,
            wall_time: 0.0,
            ticks: 0,
            frames: 0,
            last_ticks: 0,
            param_values: BTreeMap::new(),
            scope_hist: Vec::new(),
            scope_lo: 0.0,
            scope_hi: 1.0,
            scope_init: false,
        };
        w.init_params();
        w.clear_scope();
        w.push_scope();
        w.render();
        Ok(w)
    }

    /// Create a world from a catalog index.
    pub fn from_index(index: usize, width: f64, height: f64) -> Result<World, WorldError> {
        let meta = catalog();
        let m = meta
            .get(index)
            .ok_or_else(|| WorldError::UnknownModel(format!("#{index}")))?;
        World::new(m.id, width, height)
    }

    pub fn model_id(&self) -> &'static str {
        self.meta.id
    }

    pub fn model_index(&self) -> usize {
        self.index
    }

    pub fn meta(&self) -> &ModelMeta {
        &self.meta
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn time_scale(&self) -> f64 {
        self.time_scale
    }

    pub fn tick_rate_hz(&self) -> f64 {
        self.fixed_hz
    }

    pub fn fixed_dt(&self) -> f64 {
        self.fixed_dt
    }

    pub fn max_substeps(&self) -> u32 {
        self.max_substeps
    }

    pub fn sim_time(&self) -> f64 {
        self.sim_time
    }

    pub fn wall_time(&self) -> f64 {
        self.wall_time
    }

    /// Current telemetry observables as structured rows.
    pub fn telemetry(&self) -> Vec<Metric> {
        self.sim.telemetry()
    }

    pub fn param_value(&self, key: &str) -> Option<f64> {
        self.param_values.get(key).copied()
    }

    pub fn param_values(&self) -> &BTreeMap<String, f64> {
        &self.param_values
    }

    pub fn stage(&self) -> &Painter {
        &self.stage
    }

    pub fn scope_painter(&self) -> &Painter {
        &self.scope
    }

    pub fn input(&self) -> &Input {
        &self.input
    }

    fn init_params(&mut self) {
        self.param_values.clear();
        for p in &self.meta.params {
            let v = p.default;
            self.param_values.insert(p.key.to_string(), v);
            self.sim.set_param(p.key, v, self.width, self.height);
        }
    }

    fn set_model_inner(&mut self, id: &str) -> Result<(), WorldError> {
        let meta_list = catalog();
        let index = meta_list
            .iter()
            .position(|m| m.id == id)
            .ok_or_else(|| WorldError::UnknownModel(id.to_string()))?;
        self.meta = meta_list[index].clone();
        self.index = index;
        self.sim = Sim::new(id, self.width, self.height);
        self.input = Input::default();
        self.accumulator = 0.0;
        self.sim_time = 0.0;
        self.ticks = 0;
        self.last_ticks = 0;
        self.init_params();
        self.clear_scope();
        self.push_scope();
        Ok(())
    }

    /// Switch the embedded model, resetting physics, parameters and clocks.
    pub fn load_model(&mut self, model_id: &str) -> Result<(), WorldError> {
        self.set_model_inner(model_id)?;
        self.render();
        Ok(())
    }

    /// Update the logical viewport. Rebuilds the simulation layout at the new
    /// size while preserving parameter values and playback settings.
    pub fn resize(&mut self, width: f64, height: f64) -> Result<(), WorldError> {
        if !valid_dim(width) || !valid_dim(height) {
            return Err(WorldError::InvalidArgument(format!(
                "width and height must be finite and within [{MIN_WORLD_DIM}, {MAX_WORLD_DIM}]"
            )));
        }
        self.width = width;
        self.height = height;
        self.input = Input::default();
        let (w, h) = (self.width, self.height);
        self.sim.reset(w, h);
        for p in &self.meta.params {
            if let Some(v) = self.param_values.get(p.key) {
                self.sim.set_param(p.key, *v, w, h);
            }
        }
        self.accumulator = 0.0;
        self.sim_time = 0.0;
        self.ticks = 0;
        self.last_ticks = 0;
        self.clear_scope();
        self.push_scope();
        self.render();
        Ok(())
    }

    /// Resize the offscreen scope painter (default 240 × 96 logical units).
    pub fn set_scope_size(&mut self, width: f64, height: f64) -> Result<(), WorldError> {
        if !valid_dim(width) || !valid_dim(height) {
            return Err(WorldError::InvalidArgument(
                "scope width/height out of range".into(),
            ));
        }
        self.scope_w = width;
        self.scope_h = height;
        self.render();
        Ok(())
    }

    pub fn scope_size(&self) -> (f64, f64) {
        (self.scope_w, self.scope_h)
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    pub fn set_time_scale(&mut self, scale: f64) -> Result<f64, WorldError> {
        if !scale.is_finite() {
            return Err(WorldError::InvalidValue("time scale must be finite".into()));
        }
        self.time_scale = scale.clamp(MIN_TIME_SCALE, MAX_TIME_SCALE);
        Ok(self.time_scale)
    }

    pub fn set_tick_rate(&mut self, hz: f64) -> Result<f64, WorldError> {
        if !hz.is_finite() {
            return Err(WorldError::InvalidValue("tick rate must be finite".into()));
        }
        self.fixed_hz = hz.clamp(MIN_TICK_RATE, MAX_TICK_RATE);
        self.fixed_dt = 1.0 / self.fixed_hz;
        if self.accumulator > self.fixed_dt * self.max_substeps as f64 {
            self.accumulator = 0.0;
        }
        Ok(self.fixed_hz)
    }

    pub fn set_max_substeps(&mut self, n: u32) -> Result<u32, WorldError> {
        if n == 0 || n > MAX_MAX_SUBSTEPS {
            return Err(WorldError::InvalidValue(format!(
                "max_substeps must be in 1..={MAX_MAX_SUBSTEPS}"
            )));
        }
        self.max_substeps = n;
        Ok(n)
    }

    fn apply_param_inner(&mut self, key: &str, value: f64) -> Result<f64, WorldError> {
        let def = self
            .meta
            .params
            .iter()
            .find(|p| p.key == key)
            .ok_or_else(|| WorldError::UnknownParam(key.to_string()))?;
        if !value.is_finite() {
            return Err(WorldError::InvalidValue(format!(
                "parameter {key} must be finite"
            )));
        }
        let v = value.clamp(def.min, def.max);
        self.sim.set_param(key, v, self.width, self.height);
        self.param_values.insert(key.to_string(), v);
        Ok(v)
    }

    /// Set a model parameter (clamped to its catalog range), then refresh the
    /// paint lists.
    pub fn set_param(&mut self, key: &str, value: f64) -> Result<f64, WorldError> {
        let applied = self.apply_param_inner(key, value)?;
        self.render();
        Ok(applied)
    }

    pub fn get_param(&self, key: &str) -> Result<f64, WorldError> {
        self.param_values
            .get(key)
            .copied()
            .ok_or_else(|| WorldError::UnknownParam(key.to_string()))
    }

    /// Apply every value of preset `index`, then refresh the paint lists.
    pub fn apply_preset_index(&mut self, index: usize) -> Result<(), WorldError> {
        let preset = self
            .meta
            .presets
            .get(index)
            .cloned()
            .ok_or_else(|| WorldError::UnknownPreset(format!("#{index}")))?;
        for (key, value) in preset.values {
            self.apply_param_inner(key, value)?;
        }
        self.render();
        Ok(())
    }

    /// Apply a preset by case-insensitive name, then refresh the paint lists.
    pub fn apply_preset(&mut self, name: &str) -> Result<(), WorldError> {
        let idx = self
            .meta
            .presets
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| WorldError::UnknownPreset(name.to_string()))?;
        self.apply_preset_index(idx)
    }

    /// Trigger a model action (gust, monsoon, hammer slam, ...), then refresh.
    pub fn action(&mut self, key: &str) -> Result<(), WorldError> {
        if !self.meta.actions.iter().any(|a| a.key == key) {
            return Err(WorldError::UnknownAction(key.to_string()));
        }
        self.sim.action(key);
        self.render();
        Ok(())
    }

    /// Reset physics and scope history while keeping parameters and settings.
    pub fn reset(&mut self) {
        self.sim.reset(self.width, self.height);
        self.input = Input::default();
        self.accumulator = 0.0;
        self.sim_time = 0.0;
        self.ticks = 0;
        self.last_ticks = 0;
        for p in &self.meta.params {
            if let Some(v) = self.param_values.get(p.key) {
                self.sim.set_param(p.key, *v, self.width, self.height);
            }
        }
        self.clear_scope();
        self.push_scope();
        self.render();
    }

    // ── input ───────────────────────────────────────────────────────────
    pub fn pointer_down(&mut self, x: f64, y: f64) {
        self.input.x = x;
        self.input.y = y;
        self.input.px = x;
        self.input.py = y;
        self.input.down = true;
        self.input.pressed = true;
        self.input.inside = x >= 0.0 && y >= 0.0 && x <= self.width && y <= self.height;
    }

    pub fn pointer_move(&mut self, x: f64, y: f64) {
        self.input.x = x;
        self.input.y = y;
        self.input.inside = x >= 0.0 && y >= 0.0 && x <= self.width && y <= self.height;
    }

    pub fn pointer_up(&mut self, x: f64, y: f64) {
        self.input.x = x;
        self.input.y = y;
        self.input.down = false;
        self.input.released = true;
    }

    pub fn wheel(&mut self, delta_y: f64) {
        self.input.wheel += delta_y;
    }

    pub fn clear_input(&mut self) {
        self.input = Input::default();
    }

    /// Force the pointer state in one call (useful for synthetic input).
    pub fn set_pointer_state(&mut self, x: f64, y: f64, down: bool) {
        let was_down = self.input.down;
        if down && !was_down {
            self.input.pressed = true;
        }
        if !down && was_down {
            self.input.released = true;
        }
        self.input.x = x;
        self.input.y = y;
        self.input.down = down;
        self.input.inside = x >= 0.0 && y >= 0.0 && x <= self.width && y <= self.height;
        if !was_down && down {
            self.input.px = x;
            self.input.py = y;
        }
    }

    fn consume_input(&mut self) {
        self.input.pressed = false;
        self.input.released = false;
        self.input.wheel = 0.0;
        self.input.px = self.input.x;
        self.input.py = self.input.y;
        self.input.dx = 0.0;
        self.input.dy = 0.0;
    }

    // ── scope & rendering ───────────────────────────────────────────────
    fn clear_scope(&mut self) {
        let ch = self.meta.scope_legend.len().max(1);
        self.scope_hist = (0..ch)
            .map(|_| VecDeque::with_capacity(SCOPE_CAP))
            .collect();
        self.scope_init = false;
        self.scope_lo = 0.0;
        self.scope_hi = 1.0;
    }

    fn push_scope(&mut self) {
        let vals = self.sim.scope_values();
        if self.scope_hist.len() < vals.len() {
            while self.scope_hist.len() < vals.len() {
                self.scope_hist.push(VecDeque::with_capacity(SCOPE_CAP));
            }
        }
        for (i, v) in vals.iter().enumerate() {
            let q = &mut self.scope_hist[i];
            let val = if v.is_finite() { *v } else { 0.0 };
            q.push_back(val);
            if q.len() > SCOPE_CAP {
                q.pop_front();
            }
        }
    }

    /// Rebuild the stage paint list and scope paint list for the current state.
    /// Rendering never advances physics and does not consume input events.
    pub fn render(&mut self) {
        let (w, h, wt) = (self.width, self.height, self.wall_time);
        self.stage.begin(w, h);
        self.sim.draw(&mut self.stage, w, h, wt, &self.input);
        self.stage.finish();

        self.scope.begin(self.scope_w, self.scope_h);
        if self.scope_w >= 12.0 && self.scope_h >= 12.0 {
            let (sw, sh) = (self.scope_w, self.scope_h);
            let accent = self.meta.accent;
            let hist = &self.scope_hist;
            draw_scope_panel(
                &mut self.scope,
                hist,
                &mut self.scope_lo,
                &mut self.scope_hi,
                &mut self.scope_init,
                accent,
                sw,
                sh,
            );
        }
        self.scope.finish();
        self.frames += 1;
    }

    /// Advance the simulation using the internal fixed timestep and render.
    /// Returns the number of physics ticks executed. While paused, only the
    /// wall clock and paint lists advance (0 ticks).
    pub fn advance(&mut self, delta_seconds: f64) -> Result<u32, WorldError> {
        if !delta_seconds.is_finite() || delta_seconds < 0.0 {
            return Err(WorldError::InvalidValue(
                "delta_seconds must be finite and >= 0".into(),
            ));
        }
        self.wall_time += delta_seconds;
        self.last_ticks = 0;
        if self.paused {
            self.sync_pointer_delta();
            self.sim.interact(&self.input, self.width, self.height);
            self.consume_input();
            self.render();
            return Ok(0);
        }
        self.accumulator += delta_seconds * self.time_scale;
        let mut n = 0u32;
        while self.accumulator + 1e-9 >= self.fixed_dt && n < self.max_substeps {
            self.tick_internal(self.fixed_dt);
            self.accumulator -= self.fixed_dt;
            if self.accumulator < 0.0 {
                self.accumulator = 0.0;
            }
            n += 1;
        }
        if n == self.max_substeps && self.accumulator >= self.fixed_dt {
            // Drop the unserviceable backlog so a slow frame cannot spiral.
            self.accumulator = 0.0;
        }
        self.last_ticks = n;
        if n == 0 {
            self.sync_pointer_delta();
            self.sim.interact(&self.input, self.width, self.height);
            self.consume_input();
        }
        self.render();
        Ok(n)
    }

    fn sync_pointer_delta(&mut self) {
        self.input.dx = self.input.x - self.input.px;
        self.input.dy = self.input.y - self.input.py;
    }

    fn tick_internal(&mut self, dt: f64) {
        let (w, h) = (self.width, self.height);
        self.input.dx = self.input.x - self.input.px;
        self.input.dy = self.input.y - self.input.py;
        self.sim.step(dt, &self.input, w, h);
        self.push_scope();
        self.ticks += 1;
        self.sim_time += dt;
        self.consume_input();
    }

    /// Step exactly one physics tick of `dt` seconds, ignoring pause/accumulator
    /// and the time-scale setting. Refreshes the paint lists.
    pub fn step(&mut self, dt: f64) -> Result<(), WorldError> {
        if !dt.is_finite() || dt <= 0.0 || dt > MAX_RAW_DT {
            return Err(WorldError::InvalidValue(format!(
                "dt must be finite and within (0, {MAX_RAW_DT}]"
            )));
        }
        self.tick_internal(dt);
        self.last_ticks = 1;
        self.render();
        Ok(())
    }

    /// Execute one fixed timestep even while paused (single-frame debugger step).
    pub fn step_once(&mut self) -> Result<(), WorldError> {
        let dt = self.fixed_dt;
        self.tick_internal(dt);
        self.last_ticks = 1;
        self.render();
        Ok(())
    }

    // ── diagnostics / serialization ──────────────────────────────────────
    pub fn stats(&self) -> WorldStats {
        let stage_cmds = self.stage.cmds();
        let mut field_count = 0i32;
        for c in stage_cmds.chunks_exact(12) {
            if c[0] == KIND_FIELD {
                field_count += 1;
            }
        }
        let s_cmds = self.scope.cmds();
        WorldStats {
            abi_version: ABI_VERSION,
            paused: self.paused,
            ticks: self.ticks,
            frames: self.frames,
            last_ticks: self.last_ticks,
            fixed_hz: self.fixed_hz,
            fixed_dt: self.fixed_dt,
            time_scale: self.time_scale,
            accumulator: self.accumulator,
            sim_time: self.sim_time,
            wall_time: self.wall_time,
            width: self.width,
            height: self.height,
            scope_width: self.scope_w,
            scope_height: self.scope_h,
            stage_draw_calls: self.stage.draw_calls() as u32,
            scope_draw_calls: self.scope.draw_calls() as u32,
            stage_cmds_len: stage_cmds.len() as i32,
            stage_data_len: self.stage.data().len() as i32,
            stage_tex_len: self.stage.tex().len() as i32,
            scope_cmds_len: s_cmds.len() as i32,
            scope_data_len: self.scope.data().len() as i32,
            scope_tex_len: self.scope.tex().len() as i32,
            field_count,
        }
    }

    /// Telemetry observables serialized as YAML.
    pub fn telemetry_yaml(&self) -> String {
        serde_yaml_ng::to_string(&self.sim.telemetry()).unwrap_or_else(|_| "[]\n".into())
    }

    /// Current parameter values serialized as YAML.
    pub fn params_yaml(&self) -> String {
        serde_yaml_ng::to_string(&self.param_values).unwrap_or_else(|_| "{}\n".into())
    }

    /// Settings snapshot as a canonical YAML document. This stores model,
    /// parameters and pause/time-scale/tick settings — not the dynamic
    /// positions/velocities of every simulated body.
    pub fn scene_yaml(&self) -> String {
        #[derive(Serialize)]
        struct Scene<'a> {
            app: &'static str,
            version: u32,
            model: &'a str,
            params: &'a BTreeMap<String, f64>,
            paused: bool,
            time_scale: f64,
            tick_rate: f64,
            width: f64,
            height: f64,
        }
        let scene = Scene {
            app: "mathnx",
            version: 1,
            model: self.meta.id,
            params: &self.param_values,
            paused: self.paused,
            time_scale: self.time_scale,
            tick_rate: self.fixed_hz,
            width: self.width,
            height: self.height,
        };
        serde_yaml_ng::to_string(&scene).unwrap_or_else(|_| "app: mathnx\nversion: 1\n".into())
    }

    /// Load a YAML scene/settings document (missing fields keep current values,
    /// unknown fields are ignored, malformed YAML / wrong types / unknown model
    /// are errors). The document is fully validated before the world is
    /// mutated, so a failed load leaves the world untouched. Refreshes paint lists.
    pub fn load_scene_yaml(&mut self, text: &str) -> Result<(), WorldError> {
        let v: Value = serde_yaml_ng::from_str(text)
            .map_err(|e| WorldError::InvalidYaml(format!("scene parse error: {e}")))?;
        let Value::Mapping(obj) = v else {
            return Err(WorldError::InvalidYaml(
                "scene root must be a YAML mapping".into(),
            ));
        };

        // ── validate everything first (transactional load) ───────────────
        let mut new_model: Option<String> = None;
        if let Some(model) = obj.get("model") {
            let id = model
                .as_str()
                .ok_or_else(|| WorldError::InvalidYaml("scene.model must be a string".into()))?;
            if !catalog().iter().any(|m| m.id == id) {
                return Err(WorldError::UnknownModel(id.to_string()));
            }
            new_model = Some(id.to_string());
        }
        // Validate params against the target model's schema (which may differ
        // from the current model when the scene switches models).
        let target_meta_all = catalog();
        let target_meta = target_meta_all
            .iter()
            .find(|m| m.id == new_model.as_deref().unwrap_or(self.meta.id))
            .cloned()
            .ok_or_else(|| WorldError::UnknownModel(new_model.clone().unwrap_or_default()))?;
        let mut new_params: Vec<(String, f64)> = Vec::new();
        if let Some(params) = obj.get("params") {
            let map = params
                .as_mapping()
                .ok_or_else(|| WorldError::InvalidYaml("scene.params must be a mapping".into()))?;
            for (k, val) in map {
                let Some(k) = k.as_str() else {
                    return Err(WorldError::InvalidYaml(
                        "scene.params keys must be strings".into(),
                    ));
                };
                // Unknown keys are ignored so scenes from newer builds load.
                if !target_meta.params.iter().any(|p| p.key == k) {
                    continue;
                }
                let num = val.as_f64().ok_or_else(|| {
                    WorldError::InvalidValue(format!("scene.params.{k} must be a number"))
                })?;
                if !num.is_finite() {
                    return Err(WorldError::InvalidValue(format!(
                        "scene.params.{k} must be finite"
                    )));
                }
                new_params.push((k.to_string(), num));
            }
        }
        let new_paused =
            match obj.get("paused") {
                Some(v) => Some(v.as_bool().ok_or_else(|| {
                    WorldError::InvalidYaml("scene.paused must be a boolean".into())
                })?),
                None => None,
            };
        let time_value = obj.get("time_scale").or_else(|| obj.get("timeScale"));
        let new_scale = match time_value {
            Some(v) => {
                let n = v.as_f64().ok_or_else(|| {
                    WorldError::InvalidYaml("scene.time_scale must be a number".into())
                })?;
                if !n.is_finite() {
                    return Err(WorldError::InvalidValue(
                        "scene.time_scale must be finite".into(),
                    ));
                }
                Some(n.clamp(MIN_TIME_SCALE, MAX_TIME_SCALE))
            }
            None => None,
        };
        let rate_value = obj.get("tick_rate").or_else(|| obj.get("tickRate"));
        let new_hz = match rate_value {
            Some(v) => {
                let n = v.as_f64().ok_or_else(|| {
                    WorldError::InvalidYaml("scene.tick_rate must be a number".into())
                })?;
                if !n.is_finite() {
                    return Err(WorldError::InvalidValue(
                        "scene.tick_rate must be finite".into(),
                    ));
                }
                Some(n.clamp(MIN_TICK_RATE, MAX_TICK_RATE))
            }
            None => None,
        };

        // ── commit validated settings ────────────────────────────────────
        if let Some(id) = new_model {
            if id != self.meta.id {
                self.set_model_inner(&id)?;
            }
        }
        for (k, num) in new_params {
            self.apply_param_inner(&k, num)?;
        }
        if let Some(paused) = new_paused {
            self.paused = paused;
        }
        if let Some(scale) = new_scale {
            self.time_scale = scale;
        }
        if let Some(hz) = new_hz {
            self.fixed_hz = hz;
            self.fixed_dt = 1.0 / hz;
        }
        self.accumulator = 0.0;
        self.render();
        Ok(())
    }

    /// Structured descriptors for stage field textures referenced by the
    /// current paint list.
    pub fn fields(&self) -> Vec<FieldDescriptor> {
        let cmds = self.stage.cmds();
        let data = self.stage.data();
        let mut fields = Vec::new();
        for c in cmds.chunks_exact(12) {
            if c[0] != KIND_FIELD {
                continue;
            }
            let off = c[2].max(0) as usize;
            if off + 9 > data.len() {
                continue;
            }
            let rgba = (c[1] & 2) != 0;
            let fw = c[9].max(0);
            let fh = c[10].max(0);
            let channels = if rgba { 4 } else { 1 };
            fields.push(FieldDescriptor {
                tex_offset: c[8],
                width: fw,
                height: fh,
                format: if rgba { "rgba8" } else { "r8" },
                channels,
                mode: c[11],
                tex_bytes: fw * fh * channels,
                x: data[off],
                y: data[off + 1],
                w: data[off + 2],
                h: data[off + 3],
                radius: data[off + 4],
                params: [data[off + 5], data[off + 6], data[off + 7], data[off + 8]],
            });
        }
        fields
    }

    /// Field texture descriptors serialized as YAML.
    pub fn fields_yaml(&self) -> String {
        serde_yaml_ng::to_string(&self.fields()).unwrap_or_else(|_| "[]\n".into())
    }

    pub fn telemetry_json(&self) -> String {
        serde_json::to_string(&self.sim.telemetry()).unwrap_or_else(|_| "[]".into())
    }

    pub fn params_json(&self) -> String {
        let mut map = Map::new();
        for (k, v) in &self.param_values {
            map.insert(k.clone(), json!(v));
        }
        serde_json::to_string(&JsonValue::Object(map)).unwrap_or_else(|_| "{}".into())
    }

    /// Settings snapshot compatible with the web app's scene JSON. This stores
    /// model, parameters, pause/time-scale/tick settings — not the dynamic
    /// positions/velocities of every simulated body.
    pub fn scene_json(&self) -> String {
        let v = json!({
            "app": "kinetica",
            "version": 1,
            "model": self.meta.id,
            "params": self.param_values,
            "paused": self.paused,
            "timeScale": self.time_scale,
            "tickRate": self.fixed_hz,
            "width": self.width,
            "height": self.height,
        });
        serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".into())
    }

    /// Load a scene/settings JSON document (missing fields keep current values,
    /// unknown fields are ignored, malformed JSON / wrong types / unknown model
    /// are errors). The document is fully validated before the world is
    /// mutated, so a failed load leaves the world untouched. Refreshes paint lists.
    pub fn load_scene_json(&mut self, text: &str) -> Result<(), WorldError> {
        let v: JsonValue = serde_json::from_str(text)
            .map_err(|e| WorldError::InvalidJson(format!("scene parse error: {e}")))?;
        let obj = v
            .as_object()
            .ok_or_else(|| WorldError::InvalidJson("scene root must be a JSON object".into()))?;

        // ── validate everything first (transactional load) ───────────────
        let mut new_model: Option<String> = None;
        if let Some(model) = obj.get("model") {
            let id = model
                .as_str()
                .ok_or_else(|| WorldError::InvalidJson("scene.model must be a string".into()))?;
            if !catalog().iter().any(|m| m.id == id) {
                return Err(WorldError::UnknownModel(id.to_string()));
            }
            new_model = Some(id.to_string());
        }
        // Validate params against the target model's schema (which may differ
        // from the current model when the scene switches models).
        let target_meta_all = catalog();
        let target_meta = target_meta_all
            .iter()
            .find(|m| m.id == new_model.as_deref().unwrap_or(self.meta.id))
            .cloned()
            .ok_or_else(|| WorldError::UnknownModel(new_model.clone().unwrap_or_default()))?;
        let mut new_params: Vec<(String, f64)> = Vec::new();
        if let Some(params) = obj.get("params") {
            let map = params
                .as_object()
                .ok_or_else(|| WorldError::InvalidJson("scene.params must be an object".into()))?;
            for (k, val) in map {
                // Unknown keys are ignored so scenes from newer web builds load.
                if !target_meta.params.iter().any(|p| p.key == k.as_str()) {
                    continue;
                }
                let num = val.as_f64().ok_or_else(|| {
                    WorldError::InvalidValue(format!("scene.params.{k} must be a number"))
                })?;
                if !num.is_finite() {
                    return Err(WorldError::InvalidValue(format!(
                        "scene.params.{k} must be finite"
                    )));
                }
                new_params.push((k.clone(), num));
            }
        }
        let new_paused =
            match obj.get("paused") {
                Some(v) => Some(v.as_bool().ok_or_else(|| {
                    WorldError::InvalidJson("scene.paused must be a boolean".into())
                })?),
                None => None,
            };
        let new_scale = match obj.get("timeScale") {
            Some(v) => {
                let n = v.as_f64().ok_or_else(|| {
                    WorldError::InvalidJson("scene.timeScale must be a number".into())
                })?;
                if !n.is_finite() {
                    return Err(WorldError::InvalidValue(
                        "scene.timeScale must be finite".into(),
                    ));
                }
                Some(n.clamp(MIN_TIME_SCALE, MAX_TIME_SCALE))
            }
            None => None,
        };
        let new_hz = match obj.get("tickRate") {
            Some(v) => {
                let n = v.as_f64().ok_or_else(|| {
                    WorldError::InvalidJson("scene.tickRate must be a number".into())
                })?;
                if !n.is_finite() {
                    return Err(WorldError::InvalidValue(
                        "scene.tickRate must be finite".into(),
                    ));
                }
                Some(n.clamp(MIN_TICK_RATE, MAX_TICK_RATE))
            }
            None => None,
        };

        // ── commit validated settings ────────────────────────────────────
        if let Some(id) = new_model {
            if id != self.meta.id {
                self.set_model_inner(&id)?;
            }
        }
        for (k, num) in new_params {
            self.apply_param_inner(&k, num)?;
        }
        if let Some(paused) = new_paused {
            self.paused = paused;
        }
        if let Some(scale) = new_scale {
            self.time_scale = scale;
        }
        if let Some(hz) = new_hz {
            self.fixed_hz = hz;
            self.fixed_dt = 1.0 / hz;
        }
        self.accumulator = 0.0;
        self.render();
        Ok(())
    }

    /// Describe stage field textures referenced by the current paint list.
    pub fn fields_json(&self) -> String {
        let cmds = self.stage.cmds();
        let data = self.stage.data();
        let mut fields = Vec::new();
        for c in cmds.chunks_exact(12) {
            if c[0] != KIND_FIELD {
                continue;
            }
            let off = c[2].max(0) as usize;
            if off + 9 > data.len() {
                continue;
            }
            let rgba = (c[1] & 2) != 0;
            let fw = c[9].max(0);
            let fh = c[10].max(0);
            let channels = if rgba { 4 } else { 1 };
            fields.push(json!({
                "tex_offset": c[8],
                "width": fw,
                "height": fh,
                "format": if rgba { "rgba8" } else { "r8" },
                "channels": channels,
                "mode": c[11],
                "tex_bytes": fw * fh * channels,
                "x": data[off],
                "y": data[off + 1],
                "w": data[off + 2],
                "h": data[off + 3],
                "radius": data[off + 4],
                "params": [data[off + 5], data[off + 6], data[off + 7], data[off + 8]],
            }));
        }
        serde_json::to_string(&fields).unwrap_or_else(|_| "[]".into())
    }
}

/// Description of one packed simulation field texture in the stage paint list.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct FieldDescriptor {
    pub tex_offset: i32,
    pub width: i32,
    pub height: i32,
    pub format: &'static str,
    pub channels: i32,
    pub mode: i32,
    pub tex_bytes: i32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
    pub params: [f32; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}

    #[test]
    fn world_is_send_and_has_full_fixed_step_contract() {
        assert_send::<World>();
        let mut w = World::new("mpm_lite", 640.0, 480.0).unwrap();
        assert_eq!(w.advance(1.0 / 60.0).unwrap(), 1);
        assert_eq!(w.advance(1.0 / 120.0).unwrap(), 0);
        assert_eq!(w.advance(1.0 / 120.0).unwrap(), 1);
        w.set_paused(true);
        assert_eq!(w.advance(1.0).unwrap(), 0);
        w.step_once().unwrap();
        let t = w.stats().ticks;
        w.step(0.01).unwrap();
        assert_eq!(w.stats().ticks, t + 1);
    }
}
