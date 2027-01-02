//! KINETICA STEM simulation gallery + live stage for MathNX.
//!
//! Route component for `#/simulations` (gallery grouped by category) and
//! `#/simulations/:id` (full interactive stage). All paint lists, parameters,
//! presets, actions, telemetry and scope data come from `mathnx-sim` / `mathnx-runtime`; the
//! canvases are painted by a pure-Rust Canvas 2D paint-list renderer.

#[path = "sim_loop.rs"]
mod sim_loop;
#[path = "sim_paint.rs"]
mod sim_paint;

use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_runtime::World;
use mathnx_runtime::{MAX_TICK_RATE, MIN_TICK_RATE};
use mathnx_sim::{catalog, model_by_id, ModelMeta};
use serde::Deserialize;
use sim_loop::{canvas_by_id, capture_pointer, element_dimensions, release_pointer, RafDriver};
use sim_paint::PaintRenderer;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

// ───────────────────────────── data views ──────────────────────────────

#[derive(Clone, Debug, PartialEq, Deserialize, Default)]
struct TelemetryRow {
    #[serde(default)]
    label: String,
    #[serde(default)]
    value: String,
    #[serde(default)]
    unit: String,
}

fn read_telemetry(world: &World) -> Vec<TelemetryRow> {
    serde_json::from_str(&world.telemetry_json()).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Default)]
struct StageReadout {
    ticks: u64,
    sim_time: f64,
    last_ticks: u32,
    fps: f64,
    stage_calls: u32,
    scope_calls: u32,
    fields: i32,
    width: f64,
    height: f64,
    field_count: i32,
}

fn readout_of(world: &World, fps: f64) -> StageReadout {
    let s = world.stats();
    StageReadout {
        ticks: s.ticks,
        sim_time: s.sim_time,
        last_ticks: s.last_ticks,
        fps,
        stage_calls: s.stage_draw_calls,
        scope_calls: s.scope_draw_calls,
        fields: s.field_count,
        width: s.width,
        height: s.height,
        field_count: s.field_count,
    }
}

#[derive(Default)]
struct CanvasGeom {
    css_w: f64,
    css_h: f64,
}

fn map_pointer(
    cx: f64,
    cy: f64,
    geom: &Rc<RefCell<CanvasGeom>>,
    world: &Rc<RefCell<World>>,
) -> (f64, f64) {
    let (css_w, css_h) = {
        let g = geom.borrow();
        (g.css_w, g.css_h)
    };
    if css_w <= 1.0 || css_h <= 1.0 {
        return (cx, cy);
    }
    let wb = world.borrow();
    (cx * wb.width() / css_w, cy * wb.height() / css_h)
}

fn refresh_snapshot(
    world: &Rc<RefCell<World>>,
    mut telemetry: Signal<Vec<TelemetryRow>>,
    mut readout: Signal<StageReadout>,
    fps: f64,
) {
    let wb = world.borrow();
    telemetry.set(read_telemetry(&wb));
    readout.set(readout_of(&wb, fps));
}

// ───────────────────────────── routes ──────────────────────────────────

#[component]
pub fn SimulationsView(#[props(default)] id: Option<String>) -> Element {
    let owned = id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    match owned {
        Some(sim_id) => {
            if model_by_id(&sim_id).is_some() {
                rsx! {
                    SimStage { key: "{sim_id}", model_id: sim_id.clone() }
                }
            } else {
                rsx! {
                    SimNotFound { id: sim_id }
                }
            }
        }
        None => rsx! { SimGallery {} },
    }
}

#[component]
fn SimNotFound(id: String) -> Element {
    rsx! {
        div { class: "page sim-page",
            div { class: "empty-panel",
                div { class: "eyebrow", "SIMULATION NOT FOUND" }
                h2 { "Unknown model “{id}”" }
                p { class: "muted", "The MathNX catalog contains 20 simulations — 18 KINETICA physics models plus two MathViz world simulations. Pick one from the gallery." }
                a { class: "btn btn-primary", href: "#/simulations", "Browse all simulations" }
            }
        }
    }
}

// ───────────────────────────── gallery ─────────────────────────────────

#[component]
fn SimGallery() -> Element {
    let models = catalog();
    let mut groups: Vec<(String, String, String, Vec<ModelMeta>)> = Vec::new();
    for m in models.iter().cloned() {
        if let Some(g) = groups.iter_mut().find(|g| g.0 == m.category) {
            g.3.push(m);
        } else {
            groups.push((
                m.category.to_string(),
                m.category_label.to_string(),
                m.accent.to_string(),
                vec![m],
            ));
        }
    }
    let total = models.len();
    let category_count = groups.len();
    let preset_total: usize = models.iter().map(|m| m.presets.len()).sum();
    let action_total: usize = models.iter().map(|m| m.actions.len()).sum();

    rsx! {
        div { class: "page sim-page sim-gallery-page",
            header { class: "sim-hero",
                div { class: "sim-hero-copy",
                    div { class: "eyebrow", span { class: "dot sim-dot" } "KINETICA + MATHVIZ · PURE RUST SIMULATION SUITE" }
                    h1 { "20 living systems. " em { "Zero JavaScript." } }
                    p { "Orbital mechanics, chaos, fluids, metamaterials and SIGGRAPH 2026 research models — every frame is simulated in WebAssembly and rasterised onto Canvas 2D from a packed Rust paint list." }
                    div { class: "sim-hero-chips",
                        span { class: "sim-hero-chip", "⌁ Deterministic fixed step" }
                        span { class: "sim-hero-chip", "◈ Pure-Rust paint-list raster" }
                        span { class: "sim-hero-chip", "⚡ Live scope + telemetry" }
                    }
                }
                div { class: "sim-hero-stats",
                    div { class: "mini-stat", strong { "{total}" } span { "simulations" } }
                    div { class: "mini-stat", strong { "{category_count}" } span { "disciplines" } }
                    div { class: "mini-stat", strong { "{preset_total}" } span { "presets" } }
                    div { class: "mini-stat", strong { "{action_total}" } span { "actions" } }
                }
            }
            nav { class: "sim-group-nav", aria_label: "Simulation categories",
                for (_, label, accent, list) in groups.iter() {
                    a { class: "sim-group-link", href: format!("#sim-cat-{}", list.first().map(|m| m.category).unwrap_or("")), style: format!("--sim-accent: {accent};"),
                        span { class: "sim-group-dot" }
                        "{label}"
                        span { class: "sim-group-link-count", "{list.len()}" }
                    }
                }
            }
            for (cat, label, accent, list) in groups.iter() {
                section { class: "sim-group", id: "sim-cat-{cat}", style: "--sim-accent: {accent};",
                    div { class: "sim-group-head",
                        div { class: "sim-group-title",
                            span { class: "sim-group-bar" }
                            h2 { "{label}" }
                        }
                        span { class: "sim-group-count", "{list.len()} models" }
                    }
                    div { class: "sim-grid",
                        for m in list.iter() {
                            {
                                let href = format!("#/simulations/{}", m.id);
                                let accent_style = format!("--sim-accent: {};", m.accent);
                                let paper = m.paper_tag.to_string();
                                let model_id = m.id.to_string();
                                let index = m.index;
                                let params_n = m.params.len();
                                let presets_n = m.presets.len();
                                let actions_n = m.actions.len();
                                rsx! {
                                    a { class: "sim-card", href: "{href}", style: "{accent_style}",
                                        div { class: "sim-card-preview",
                                            SimPreview { key: "{model_id}", id: model_id.clone(), index }
                                            span { class: "sim-card-cat", "{m.category_label}" }
                                            if !paper.is_empty() {
                                                span { class: "sim-card-paper", "{paper}" }
                                            }
                                        }
                                        div { class: "sim-card-body",
                                            div { class: "sim-card-kicker", "{m.kicker}" }
                                            h2 { class: "sim-card-title", "{m.title_plain} " em { "{m.title_serif}" } }
                                            p { class: "sim-card-desc", "{m.description}" }
                                            div { class: "sim-card-formula", "{m.formula}" }
                                            div { class: "sim-card-foot",
                                                span { class: "sim-card-meta", "{params_n} params · {presets_n} presets{actions_suffix(actions_n)}" }
                                                span { class: "sim-card-open", "Open →" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note",
                "18 models adapted from KINETICA (MIT); 2 MathViz world simulations (MathNX Explorer ISC, Prisoner's Kaleidoscope CC BY 4.0). Catalog, physics, paint lists, telemetry and software rasteriser are pure Rust compiled to WebAssembly."
            }
        }
    }
}

fn actions_suffix(n: usize) -> String {
    if n == 0 {
        String::new()
    } else {
        format!(" · {n} actions")
    }
}

#[component]
fn SimPreview(id: String, index: usize) -> Element {
    let canvas_id = format!("sim-preview-{id}");
    let model_id = id.clone();
    use_future(move || {
        let model_id = model_id.clone();
        async move {
            let delay = (30 + (index.min(20) as u32) * 26).min(590);
            TimeoutFuture::new(delay).await;
            render_preview_once(&model_id);
        }
    });
    rsx! {
        canvas { id: "{canvas_id}", class: "sim-preview-canvas", aria_hidden: "true" }
    }
}

fn render_preview_once(id: &str) {
    let Some(canvas) = canvas_by_id(&format!("sim-preview-{id}")) else {
        return;
    };
    // Initialise the shared glyph metrics before the preview world builds its
    // first paint list so label spacing is measured from the real fonts.
    let Some(mut renderer) = PaintRenderer::new() else {
        return;
    };
    let Ok(mut world) = World::new(id, 360.0, 225.0) else {
        return;
    };
    for _ in 0..6 {
        let _ = world.step(1.0 / 60.0);
    }
    let _ = renderer.render_painter(&canvas, world.stage());
}

// ───────────────────────────── live stage ──────────────────────────────

#[component]
fn SimStage(model_id: String) -> Element {
    let meta = match model_by_id(&model_id) {
        Some(m) => m,
        None => return rsx! { SimNotFound { id: model_id } },
    };
    let world = use_hook({
        let id = model_id.clone();
        move || {
            Rc::new(RefCell::new(
                World::new(&id, 820.0, 520.0).expect("validated catalog model"),
            ))
        }
    });
    let renderer = use_hook(|| Rc::new(RefCell::new(PaintRenderer::new())));
    let geom = use_hook(|| Rc::new(RefCell::new(CanvasGeom::default())));

    let mut paused = use_signal(|| world.borrow().is_paused());
    let mut dragging = use_signal(|| false);
    let mut time_scale = use_signal(|| world.borrow().time_scale());
    let mut tick_rate = use_signal(|| world.borrow().tick_rate_hz());
    let mut params = use_signal(|| world.borrow().param_values().clone());
    let mut telemetry = use_signal(|| read_telemetry(&world.borrow()));
    let mut readout = use_signal(|| readout_of(&world.borrow(), 0.0));
    let mut active_preset = use_signal(|| Option::<usize>::None);
    let mut status = use_signal(String::new);

    // Animation loop: fixed-step `World::advance`, canvas resize/DPR, paint
    // both canvases, and throttle UI telemetry updates to ~11 Hz.
    let _driver = use_hook({
        let world = world.clone();
        let renderer = renderer.clone();
        let geom = geom.clone();
        move || {
            let mut last_ts = 0.0f64;
            let mut fps_smooth = 60.0f64;
            let mut last_ui = 0.0f64;
            let mut last_scope_w = 0.0f64;
            let mut last_scope_h = 0.0f64;
            RafDriver::start(move |ts| {
                let Some(stage_canvas) = canvas_by_id("sim-stage-canvas") else {
                    return;
                };
                let (css_w, css_h) = element_dimensions(&stage_canvas);
                if css_w < 16.0 || css_h < 16.0 {
                    return;
                }
                {
                    let mut g = geom.borrow_mut();
                    g.css_w = css_w;
                    g.css_h = css_h;
                }
                let scope_canvas = canvas_by_id("sim-scope-canvas");
                let (scope_w, scope_h) = scope_canvas
                    .as_ref()
                    .map(element_dimensions)
                    .unwrap_or((0.0, 0.0));

                // Keep the world's logical viewport in sync with the CSS box.
                let (ww, wh) = {
                    let wb = world.borrow();
                    (wb.width(), wb.height())
                };
                if (css_w - ww).abs() > 0.5 || (css_h - wh).abs() > 0.5 {
                    let _ = world.borrow_mut().resize(css_w, css_h);
                }
                if let Some(sc) = scope_canvas.as_ref() {
                    if scope_w >= 16.0 && scope_h >= 16.0 {
                        if (scope_w - last_scope_w).abs() > 0.5
                            || (scope_h - last_scope_h).abs() > 0.5
                        {
                            let _ = world.borrow_mut().set_scope_size(scope_w, scope_h);
                            last_scope_w = scope_w;
                            last_scope_h = scope_h;
                        }
                    }
                    let _ = sc;
                }

                let tsec = ts / 1000.0;
                let dt = if last_ts <= 0.0 {
                    1.0 / 60.0
                } else {
                    (tsec - last_ts).clamp(0.0, 0.1)
                };
                last_ts = tsec;
                if dt > 1e-4 {
                    fps_smooth = fps_smooth * 0.9 + (1.0 / dt) * 0.1;
                }
                let _ = world.borrow_mut().advance(dt);

                {
                    let wb = world.borrow();
                    if let Some(r) = renderer.borrow_mut().as_mut() {
                        let _ = r.render_painter(&stage_canvas, wb.stage());
                        if let Some(sc) = scope_canvas.as_ref() {
                            let _ = r.render_painter(sc, wb.scope_painter());
                        }
                    }
                }

                if ts - last_ui >= 90.0 || last_ui == 0.0 {
                    last_ui = ts;
                    let wb = world.borrow();
                    let tel = read_telemetry(&wb);
                    drop(wb);
                    telemetry.set(tel);
                    readout.set(readout_of(&world.borrow(), fps_smooth));
                }
            })
        }
    });

    // ── pointer / wheel handlers (forwarded to World input events) ─────
    let on_pointer_down = {
        let world = world.clone();
        let geom = geom.clone();
        move |evt: PointerEvent| {
            evt.prevent_default();
            capture_pointer("sim-stage-canvas", evt.data().pointer_id());
            dragging.set(true);
            let c = evt.data().element_coordinates();
            let (x, y) = map_pointer(c.x, c.y, &geom, &world);
            world.borrow_mut().pointer_down(x, y);
        }
    };
    let on_pointer_move = {
        let world = world.clone();
        let geom = geom.clone();
        move |evt: PointerEvent| {
            let c = evt.data().element_coordinates();
            let (x, y) = map_pointer(c.x, c.y, &geom, &world);
            world.borrow_mut().pointer_move(x, y);
        }
    };
    let on_pointer_up = {
        let world = world.clone();
        let geom = geom.clone();
        move |evt: PointerEvent| {
            release_pointer("sim-stage-canvas", evt.data().pointer_id());
            dragging.set(false);
            let c = evt.data().element_coordinates();
            let (x, y) = map_pointer(c.x, c.y, &geom, &world);
            let mut wb = world.borrow_mut();
            wb.pointer_up(x, y);
        }
    };
    let on_pointer_cancel = {
        let world = world.clone();
        let geom = geom.clone();
        move |evt: PointerEvent| {
            release_pointer("sim-stage-canvas", evt.data().pointer_id());
            dragging.set(false);
            let c = evt.data().element_coordinates();
            let (x, y) = map_pointer(c.x, c.y, &geom, &world);
            let mut wb = world.borrow_mut();
            wb.pointer_up(x, y);
        }
    };
    let on_pointer_leave = {
        let world = world.clone();
        move |_evt: PointerEvent| {
            dragging.set(false);
            let mut wb = world.borrow_mut();
            if wb.input().down {
                let (x, y) = (wb.input().x, wb.input().y);
                wb.pointer_up(x, y);
            } else {
                wb.clear_input();
            }
        }
    };
    let on_wheel = {
        let world = world.clone();
        move |evt: WheelEvent| {
            evt.prevent_default();
            let dy = match evt.data().delta() {
                WheelDelta::Pixels(v) => v.y,
                WheelDelta::Lines(v) => v.y * 16.0,
                WheelDelta::Pages(v) => v.y * 400.0,
            };
            world.borrow_mut().wheel(dy);
        }
    };

    // ── transport handlers ──────────────────────────────────────────────
    let on_play = {
        let world = world.clone();
        move |_| {
            let next = {
                let mut wb = world.borrow_mut();
                let next = !wb.is_paused();
                wb.set_paused(next);
                next
            };
            paused.set(next);
            status.set(if next {
                "Paused".to_string()
            } else {
                "Running".to_string()
            });
        }
    };
    let on_reset = {
        let world = world.clone();
        move |_| {
            world.borrow_mut().reset();
            active_preset.set(None);
            params.set(world.borrow().param_values().clone());
            let fps_now = readout.read().fps;
            refresh_snapshot(&world, telemetry, readout, fps_now);
            status.set("Reset physics & scope".to_string());
        }
    };
    let on_step = {
        let world = world.clone();
        move |_| {
            let _ = world.borrow_mut().step_once();
            let fps_now = readout.read().fps;
            refresh_snapshot(&world, telemetry, readout, fps_now);
            status.set("Single fixed tick".to_string());
        }
    };
    let on_time_scale = {
        let world = world.clone();
        move |evt: FormEvent| {
            let raw = evt.value().parse::<f64>().unwrap_or(1.0);
            if let Ok(applied) = world.borrow_mut().set_time_scale(raw) {
                time_scale.set(applied);
            }
        }
    };
    let on_tick_rate = {
        let world = world.clone();
        move |evt: FormEvent| {
            let raw = evt.value().parse::<f64>().unwrap_or(60.0);
            if let Ok(applied) = world.borrow_mut().set_tick_rate(raw) {
                tick_rate.set(applied);
            }
        }
    };

    // ── snapshot UI state ───────────────────────────────────────────────
    let params_map = params.read().clone();
    let telemetry_rows = telemetry.read().clone();
    let readout_val = readout.read().clone();
    let paused_val = *paused.read();
    let dragging_val = *dragging.read();
    let scale_val = *time_scale.read();
    let rate_val = *tick_rate.read();
    let active_preset_val = *active_preset.read();
    let status_val = status.read().clone();
    let accent = meta.accent.to_string();
    let page_style = format!("--sim-accent: {accent};");

    rsx! {
        div { class: "page sim-page sim-stage-page", style: "{page_style}",
            header { class: "sim-head",
                div { class: "sim-head-top",
                    a { class: "btn-quiet sim-back", href: "#/simulations", "← All simulations" }
                    div { class: "sim-head-badges",
                        span { class: "mini-tag", "{meta.category_label}" }
                        if !meta.paper_tag.is_empty() {
                            span { class: "sim-paper-tag", "{meta.paper_tag}" }
                        }
                        if !meta.paper_url.is_empty() {
                            a { class: "sim-paper-link", href: "{meta.paper_url}", target: "_blank", rel: "noopener noreferrer", "Paper ↗" }
                        }
                    }
                }
                div { class: "sim-title-row",
                    div { class: "sim-title-copy",
                        div { class: "eyebrow", span { class: "dot sim-dot" } "{meta.kicker}" }
                        h1 { "{meta.title_plain} " em { "{meta.title_serif}" } }
                        p { class: "sim-desc", "{meta.description}" }
                    }
                    div { class: "sim-head-stats",
                        div { class: "mini-stat", strong { "{readout_val.ticks}" } span { "ticks" } }
                        div { class: "mini-stat", strong { "{readout_val.sim_time:.2}" } span { "sim seconds" } }
                        div { class: "mini-stat", strong { "{readout_val.fps:.0}" } span { "fps" } }
                    }
                }
            }

            div { class: "sim-main",
                section { class: "sim-stage-col",
                    div { class: "sim-stage-card",
                        div { class: if dragging_val { "sim-stage-wrap sim-dragging" } else { "sim-stage-wrap" },
                            canvas {
                                id: "sim-stage-canvas",
                                class: "sim-stage-canvas",
                                onpointerdown: on_pointer_down,
                                onpointermove: on_pointer_move,
                                onpointerup: on_pointer_up,
                                onpointercancel: on_pointer_cancel,
                                onpointerleave: on_pointer_leave,
                                onwheel: on_wheel,
                            }
                            div { class: "sim-stage-topline",
                                span { class: if paused_val { "sim-live-pill is-paused" } else { "sim-live-pill" },
                                    if paused_val { "❚❚ PAUSED" } else { "● LIVE" }
                                }
                                span { class: "sim-stage-title", "{meta.title_plain} {meta.title_serif}" }
                            }
                        }
                        div { class: "sim-stage-foot",
                            span { class: "sim-hint", "{meta.hint}" }
                            span { class: "sim-perf",
                                "{readout_val.width:.0}×{readout_val.height:.0} · {readout_val.stage_calls} draw calls · {readout_val.field_count} field(s)"
                            }
                        }
                    }

                    div { class: "sim-lower",
                        div { class: "sim-scope-card",
                            div { class: "sim-scope-head",
                                div { class: "eyebrow", "SCOPE · {meta.scope_title}" }
                                div { class: "sim-scope-legend",
                                    for (i, leg) in meta.scope_legend.iter().enumerate() {
                                        span { class: if i == 0 { "sim-leg is-a" } else { "sim-leg is-b" }, "{leg}" }
                                    }
                                }
                            }
                            canvas { id: "sim-scope-canvas", class: "sim-scope-canvas" }
                            div { class: "sim-scope-foot",
                                "fixed {readout_val.ticks} ticks · {readout_val.last_ticks} last frame · {readout_val.scope_calls} scope draws"
                            }
                        }
                        div { class: "sim-telemetry",
                            for row in telemetry_rows.iter() {
                                div { class: "sim-metric",
                                    span { class: "sim-metric-label", "{row.label}" }
                                    strong { class: "sim-metric-value", "{row.value}" }
                                    span { class: "sim-metric-unit", "{row.unit}" }
                                }
                            }
                        }
                    }

                    div { class: "sim-formula-card",
                        div { class: "eyebrow", "GOVERNING MODEL" }
                        div { class: "sim-formula", "{meta.formula}" }
                        if !meta.paper_title.is_empty() {
                            p { class: "sim-paper-cite", "{meta.paper_title}" }
                        }
                    }
                }

                aside { class: "sim-side",
                    section { class: "sim-panel sim-transport",
                        div { class: "sim-transport-row",
                            button {
                                class: if paused_val { "btn btn-primary sim-play" } else { "btn btn-dark sim-play" },
                                onclick: on_play,
                                if paused_val { "▶ Play" } else { "❚❚ Pause" }
                            }
                            button { class: "btn btn-ghost", onclick: on_reset, "↺ Reset" }
                            button { class: "btn btn-ghost", onclick: on_step, title: "Advance one fixed tick", "⏭ Step" }
                        }
                        div { class: "sim-slider-row",
                            label { class: "sim-slider-label",
                                span { "Time scale" }
                                strong { "{scale_val:.2}×" }
                            }
                            input {
                                r#type: "range",
                                min: "0",
                                max: "4",
                                step: "0.05",
                                value: "{scale_val:.2}",
                                oninput: on_time_scale,
                            }
                        }
                        div { class: "sim-slider-row",
                            label { class: "sim-slider-label",
                                span { "Tick rate" }
                                strong { "{rate_val:.0} Hz" }
                            }
                            input {
                                r#type: "range",
                                min: "{MIN_TICK_RATE}",
                                max: "{MAX_TICK_RATE}",
                                step: "5",
                                value: "{rate_val:.0}",
                                oninput: on_tick_rate,
                            }
                        }
                        div { class: "sim-transport-meta",
                            span { "fixed step {1000.0 / rate_val:.2} ms" }
                            span { "scale {scale_val:.2}×" }
                            span { "substeps ≤ 8" }
                        }
                        if !status_val.is_empty() {
                            div { class: "sim-status", "{status_val}" }
                        }
                    }

                    if !meta.presets.is_empty() {
                        section { class: "sim-panel",
                            div { class: "sim-panel-head",
                                div { class: "eyebrow", "PRESETS" }
                                span { class: "sim-panel-note", "{meta.presets.len()} configurations" }
                            }
                            div { class: "sim-chips",
                                for (i, preset) in meta.presets.iter().enumerate() {
                                    {
                                        let world_p = world.clone();
                                        let name = preset.name.to_string();
                                        let is_active = active_preset_val == Some(i);
                                        rsx! {
                                            button {
                                                class: if is_active { "sim-chip is-active" } else { "sim-chip" },
                                                onclick: move |_| {
                                                    if world_p.borrow_mut().apply_preset_index(i).is_ok() {
                                                        active_preset.set(Some(i));
                                                        params.set(world_p.borrow().param_values().clone());
                                                        let fps_now = readout.read().fps;
                                                        refresh_snapshot(&world_p, telemetry, readout, fps_now);
                                                        status.set(format!("Preset · {name}"));
                                                    }
                                                },
                                                "{preset.name}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !meta.actions.is_empty() {
                        section { class: "sim-panel",
                            div { class: "sim-panel-head",
                                div { class: "eyebrow", "ACTIONS" }
                                span { class: "sim-panel-note", "live impulses" }
                            }
                            div { class: "sim-action-grid",
                                for action in meta.actions.iter() {
                                    {
                                        let world_a = world.clone();
                                        let key = action.key.to_string();
                                        let label = action.label.to_string();
                                        rsx! {
                                            button {
                                                class: "sim-action-btn",
                                                onclick: move |_| {
                                                    if world_a.borrow_mut().action(&key).is_ok() {
                                                        let fps_now = readout.read().fps;
                                                        refresh_snapshot(&world_a, telemetry, readout, fps_now);
                                                        status.set(format!("Action · {label}"));
                                                    }
                                                },
                                                "⚡ {action.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    section { class: "sim-panel",
                        div { class: "sim-panel-head",
                            div { class: "eyebrow", "PARAMETERS" }
                            span { class: "sim-panel-note", "{meta.params.len()} live controls" }
                        }
                        div { class: "sim-params",
                            for p in meta.params.iter() {
                                {
                                    let val = params_map.get(p.key).copied().unwrap_or(p.default);
                                    let val_txt = format!("{:.*}", p.decimals as usize, val);
                                    let key = p.key.to_string();
                                    let world_p = world.clone();
                                    let unit = p.unit.to_string();
                                    rsx! {
                                        div { class: "sim-param",
                                            div { class: "sim-param-head",
                                                label { class: "sim-param-label", r#for: "sim-param-{p.key}", "{p.label}" }
                                                span { class: "sim-param-value",
                                                    strong { "{val_txt}" }
                                                    if !unit.is_empty() { small { "{unit}" } }
                                                }
                                            }
                                            input {
                                                id: "sim-param-{p.key}",
                                                class: "sim-param-range",
                                                r#type: "range",
                                                min: "{p.min}",
                                                max: "{p.max}",
                                                step: "{p.step}",
                                                value: "{val}",
                                                oninput: move |evt| {
                                                    if let Ok(raw) = evt.value().parse::<f64>() {
                                                        let applied = world_p
                                                            .borrow_mut()
                                                            .set_param(&key, raw)
                                                            .unwrap_or(raw);
                                                        let mut map: BTreeMap<String, f64> = params.read().clone();
                                                        map.insert(key.clone(), applied);
                                                        params.set(map);
                                                        active_preset.set(None);
                                                        let wb = world_p.borrow();
                                                        telemetry.set(read_telemetry(&wb));
                                                        let fps_now = readout.read().fps;
                                                        readout.set(readout_of(&wb, fps_now));
                                                    }
                                                },
                                            }
                                            div { class: "sim-param-range-ends",
                                                span { "{p.min:.2}" }
                                                span { "{p.max:.2}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "sim-readout-strip",
                        span { "stage calls {readout_val.stage_calls}" }
                        span { "scope calls {readout_val.scope_calls}" }
                        span { "fields {readout_val.fields}" }
                    }
                }
            }
        }
    }
}
