//! Graph Studio — interactive expression list + SVG graphing canvas.

use crate::state::AppCtx;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::data;
use mathnx_content::expr::{
    build_scene, parse_line, point_drag_text, read_slider_literal, sync_slider_from_text, Draw,
    GraphLine, GraphScene, InfoKind,
};
use mathnx_content::model::{Preset, PresetItem};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::common::*;

pub(crate) const CANVAS_W: f64 = 760.0;
pub(crate) const CANVAS_H: f64 = 500.0;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Camera2 {
    pub cx: f64,
    pub cy: f64,
    pub scale: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ViewState {
    pub cam: Camera2,
    pub home: (f64, f64, f64, f64),
    pub pad: f64,
}

impl ViewState {
    pub fn fit(bounds: (f64, f64, f64, f64), pad: f64, w: f64, h: f64) -> Self {
        let (xmin, xmax, ymin, ymax) = bounds;
        let iw = (w - pad * 2.0).max(1.0);
        let ih = (h - pad * 2.0).max(1.0);
        let sx = iw / (xmax - xmin).max(1e-6);
        let sy = ih / (ymax - ymin).max(1e-6);
        let scale = sx.min(sy).clamp(2.0, 5000.0);
        Self {
            cam: Camera2 {
                cx: (xmin + xmax) / 2.0,
                cy: (ymin + ymax) / 2.0,
                scale,
            },
            home: bounds,
            pad,
        }
    }

    pub fn zoom_at(&mut self, factor: f64, sx: f64, sy: f64, w: f64, h: f64) {
        let before = self.cam.to_world(sx, sy, w, h);
        self.cam.scale = (self.cam.scale * factor).clamp(3.0, 8000.0);
        let after = self.cam.to_world(sx, sy, w, h);
        self.cam.cx += before.0 - after.0;
        self.cam.cy += before.1 - after.1;
    }
}

impl Camera2 {
    pub fn bounds(&self, w: f64, h: f64) -> (f64, f64, f64, f64) {
        (
            self.cx - w / (2.0 * self.scale),
            self.cx + w / (2.0 * self.scale),
            self.cy - h / (2.0 * self.scale),
            self.cy + h / (2.0 * self.scale),
        )
    }
    pub fn to_screen(&self, x: f64, y: f64, w: f64, h: f64) -> (f64, f64) {
        (
            w / 2.0 + (x - self.cx) * self.scale,
            h / 2.0 - (y - self.cy) * self.scale,
        )
    }
    pub fn to_world(&self, px: f64, py: f64, w: f64, h: f64) -> (f64, f64) {
        (
            self.cx + (px - w / 2.0) / self.scale,
            self.cy - (py - h / 2.0) / self.scale,
        )
    }
}

pub(crate) struct RenderOpts {
    pub show_grid: bool,
    pub show_labels: bool,
    pub show_axis_labels: bool,
    pub target_px: f64,
    pub highlight_point: Option<String>,
    pub dragging_point: Option<String>,
}

impl Default for RenderOpts {
    fn default() -> Self {
        Self {
            show_grid: true,
            show_labels: true,
            show_axis_labels: true,
            target_px: 86.0,
            highlight_point: None,
            dragging_point: None,
        }
    }
}

pub(crate) fn grid_step_for(raw: f64) -> f64 {
    nice_step(raw)
}

fn nice_step(raw: f64) -> f64 {
    if !(raw > 0.0) || !raw.is_finite() {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let frac = raw / 10f64.powf(exp);
    let nice = if frac <= 1.0 {
        1.0
    } else if frac <= 2.0 {
        2.0
    } else if frac <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * 10f64.powf(exp)
}

fn decimals_for(step: f64) -> usize {
    if step >= 1.0 {
        return 0;
    }
    let v = -(step.log10().floor()) - 1.0;
    v.clamp(0.0, 4.0) as usize
}

fn format_tick(value: f64, step: f64) -> String {
    if value.abs() < step * 1e-6 {
        return "0".into();
    }
    let d = decimals_for(step);
    let s = format!("{:.*}", d, value);
    s.replace('-', "−")
}

fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn dash_attr(dash: &Option<Vec<f64>>) -> String {
    match dash {
        Some(d) if !d.is_empty() => format!(
            " stroke-dasharray=\"{}\"",
            d.iter()
                .map(|v| format!("{v}"))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        _ => String::new(),
    }
}

fn draw_grid_svg(
    svg: &mut String,
    cam: &Camera2,
    w: f64,
    h: f64,
    show_grid: bool,
    show_labels: bool,
    target_px: f64,
) {
    if !show_grid && !show_labels {
        return;
    }
    let b = cam.bounds(w, h);
    let major = nice_step(target_px / cam.scale);
    if show_grid {
        let exp = major.log10().floor();
        let mantissa = (major / 10f64.powf(exp)).round();
        let minor = major
            / if (mantissa - 2.0).abs() < 0.01 {
                4.0
            } else {
                5.0
            };
        let mut minor_path = String::new();
        let mut x = (b.0 / minor).floor() * minor;
        while x <= b.1 + minor * 0.5 {
            let px = cam.to_screen(x, 0.0, w, h).0.round() + 0.5;
            minor_path.push_str(&format!("M{px:.1} 0V{h:.1}"));
            x += minor;
        }
        let mut y = (b.2 / minor).floor() * minor;
        while y <= b.3 + minor * 0.5 {
            let py = cam.to_screen(0.0, y, w, h).1.round() + 0.5;
            minor_path.push_str(&format!("M0 {py:.1}H{w:.1}"));
            y += minor;
        }
        svg.push_str(&format!(
            "<path d=\"{minor_path}\" stroke=\"var(--line)\" stroke-opacity=\"0.5\" stroke-width=\"1\" fill=\"none\"/>"
        ));
        let mut major_path = String::new();
        let mut x = (b.0 / major).floor() * major;
        while x <= b.1 + major * 0.5 {
            let px = cam.to_screen(x, 0.0, w, h).0.round() + 0.5;
            major_path.push_str(&format!("M{px:.1} 0V{h:.1}"));
            x += major;
        }
        let mut y = (b.2 / major).floor() * major;
        while y <= b.3 + major * 0.5 {
            let py = cam.to_screen(0.0, y, w, h).1.round() + 0.5;
            major_path.push_str(&format!("M0 {py:.1}H{w:.1}"));
            y += major;
        }
        svg.push_str(&format!(
            "<path d=\"{major_path}\" stroke=\"var(--line)\" stroke-width=\"1\" fill=\"none\"/>"
        ));
    }
    // Axes
    let origin = cam.to_screen(0.0, 0.0, w, h);
    let show_x = origin.1 >= 0.0 && origin.1 <= h;
    let show_y = origin.0 >= 0.0 && origin.0 <= w;
    if show_x {
        svg.push_str(&format!(
            "<line x1=\"0\" y1=\"{:.1}\" x2=\"{w:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>",
            origin.1.round() + 0.5,
            origin.1.round() + 0.5
        ));
    }
    if show_y {
        svg.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"0\" x2=\"{:.1}\" y2=\"{h:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.4\"/>",
            origin.0.round() + 0.5,
            origin.0.round() + 0.5
        ));
    }
    if !show_labels {
        return;
    }
    svg.push_str("<g font-family=\"Manrope, system-ui, sans-serif\" font-size=\"11\" font-weight=\"500\" fill=\"var(--muted)\">");
    let label_ty = if show_x {
        origin.1 + 7.0
    } else if origin.1 > h {
        h - 19.0
    } else {
        7.0
    };
    svg.push_str(&format!(
        "<g text-anchor=\"middle\" dominant-baseline=\"hanging\">"
    ));
    let mut x = (b.0 / major).floor() * major;
    while x <= b.1 + major * 0.5 {
        if x.abs() >= major * 1e-6 {
            let px = cam.to_screen(x, 0.0, w, h).0;
            if px >= 20.0 && px <= w - 20.0 {
                if show_x {
                    svg.push_str(&format!(
                        "<line x1=\"{px:.1}\" y1=\"{:.1}\" x2=\"{px:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/>",
                        origin.1 - 3.0,
                        origin.1 + 3.0
                    ));
                }
                svg.push_str(&format!(
                    "<text x=\"{px:.1}\" y=\"{label_ty:.1}\">{}</text>",
                    escape_xml(&format_tick(x, major))
                ));
            }
        }
        x += major;
    }
    svg.push_str("</g>");
    let label_tx = if show_y {
        origin.0 - 8.0
    } else if origin.0 > w {
        w - 12.0
    } else {
        8.0
    };
    svg.push_str("<g text-anchor=\"end\" dominant-baseline=\"middle\">");
    let mut y = (b.2 / major).floor() * major;
    while y <= b.3 + major * 0.5 {
        if y.abs() >= major * 1e-6 {
            let py = cam.to_screen(0.0, y, w, h).1;
            if py >= 14.0 && py <= h - 22.0 {
                if show_y {
                    svg.push_str(&format!(
                        "<line x1=\"{:.1}\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1\"/>",
                        origin.0 - 3.0,
                        origin.0 + 3.0
                    ));
                }
                svg.push_str(&format!(
                    "<text x=\"{label_tx:.1}\" y=\"{py:.1}\">{}</text>",
                    escape_xml(&format_tick(y, major))
                ));
            }
        }
        y += major;
    }
    svg.push_str("</g>");
    if show_x && show_y {
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" dominant-baseline=\"hanging\">0</text>",
            origin.0 - 6.0,
            origin.1 + 6.0
        ));
    }
    svg.push_str("</g>");
}

fn render_extra_draw(
    svg: &mut String,
    d: &mathnx_content::expr::ExtraDraw,
    proj: &impl Fn(f64, f64) -> (f64, f64),
    w: f64,
    h: f64,
    cam: &Camera2,
    opts: &RenderOpts,
) {
    use mathnx_content::expr::ExtraDraw;
    match d {
        ExtraDraw::Segments { .. } => {
            // Implicit/region contours are emitted as Draw::Polyline chains in
            // scene.draws; ExtraDraw::Segments is the compatibility mirror for
            // other renderers, so skip it here to avoid double strokes.
        }
        ExtraDraw::RegionCells {
            x0,
            y0,
            cw,
            ch,
            cols,
            rows,
            mask,
            color,
            opacity,
        } => {
            let mut path = String::new();
            for j in 0..*rows {
                let mut i = 0usize;
                while i < *cols {
                    if !mask.get(j * cols + i).copied().unwrap_or(false) {
                        i += 1;
                        continue;
                    }
                    let start = i;
                    while i < *cols && mask.get(j * cols + i).copied().unwrap_or(false) {
                        i += 1;
                    }
                    let (sx0, sy1) = proj(*x0 + start as f64 * *cw, *y0 + j as f64 * *ch);
                    let (_, sy0) = proj(*x0, *y0 + (j as f64 + 1.0) * *ch);
                    let rw = (i - start) as f64 * *cw * cam.scale;
                    let rh = (sy1 - sy0).abs();
                    path.push_str(&format!(
                        "M {sx0:.2} {sy0:.2} h {rw:.2} v {rh:.2} h -{rw:.2} Z"
                    ));
                }
            }
            if !path.is_empty() {
                svg.push_str(&format!(
                    "<path d=\"{path}\" fill=\"{color}\" fill-opacity=\"{opacity:.3}\" stroke=\"none\" shape-rendering=\"crispEdges\"/>"
                ));
            }
        }
        ExtraDraw::Vector {
            a,
            b,
            color,
            width,
            dash,
        } => {
            if !a.0.is_finite() || !a.1.is_finite() || !b.0.is_finite() || !b.1.is_finite() {
                return;
            }
            let (ax, ay) = proj(a.0, a.1);
            let (bx, by) = proj(b.0, b.1);
            let dx = bx - ax;
            let dy = by - ay;
            let len = dx.hypot(dy);
            if len <= 0.5 {
                return;
            }
            let ux = dx / len;
            let uy = dy / len;
            let head = (len * 0.35).clamp(8.0, 15.0);
            let hx = bx - ux * head;
            let hy = by - uy * head;
            let wing = head * 0.48;
            svg.push_str(&format!(
                "<line x1=\"{ax:.2}\" y1=\"{ay:.2}\" x2=\"{hx:.2}\" y2=\"{hy:.2}\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{}/>",
                dash_attr(dash)
            ));
            svg.push_str(&format!(
                "<polygon points=\"{bx:.2},{by:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"{color}\"/>",
                hx - uy * wing,
                hy + ux * wing,
                hx + uy * wing,
                hy - ux * wing
            ));
        }
        ExtraDraw::Label { x, y, text, color } => {
            if !opts.show_labels || !x.is_finite() || !y.is_finite() {
                return;
            }
            let (px, py) = proj(*x, *y);
            if px < -50.0 || px > w + 50.0 || py < -50.0 || py > h + 50.0 {
                return;
            }
            let tw = text.chars().count() as f64 * 7.0 + 22.0;
            let lx = (px + 8.0).clamp(6.0, (w - tw - 6.0).max(6.0));
            let ly = (py - 28.0).clamp(6.0, (h - 24.0).max(6.0));
            svg.push_str(&format!(
                "<g><rect x=\"{lx:.1}\" y=\"{ly:.1}\" width=\"{tw:.1}\" height=\"21\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.94\" stroke=\"var(--line)\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Manrope, system-ui, sans-serif\" font-size=\"12\" font-weight=\"700\" fill=\"{color}\">{}</text></g>",
                lx + 7.0,
                ly + 10.5,
                lx + 14.0,
                ly + 14.5,
                escape_xml(text)
            ));
        }
    }
}

pub(crate) fn render_scene_svg(
    lines: &[GraphLine],
    sliders: &BTreeMap<String, f64>,
    cam: &Camera2,
    w: f64,
    h: f64,
    opts: &RenderOpts,
) -> (String, GraphScene) {
    static NEXT_SVG_ID: AtomicU64 = AtomicU64::new(1);
    let clip_id = format!(
        "studio-plotclip-{}",
        NEXT_SVG_ID.fetch_add(1, Ordering::Relaxed)
    );
    let view = cam.bounds(w, h);
    let scene = build_scene(lines, sliders, view);
    let mut svg = format!(
        "<svg viewBox=\"0 0 {w} {h}\" class=\"studio-svg\" xmlns=\"http://www.w3.org/2000/svg\" preserveAspectRatio=\"xMidYMid meet\"><defs><clipPath id=\"{clip_id}\"><rect x=\"0\" y=\"0\" width=\"{w}\" height=\"{h}\"/></clipPath></defs><rect x=\"0\" y=\"0\" width=\"{w}\" height=\"{h}\" fill=\"var(--paper)\"/><g clip-path=\"url(#{clip_id})\">"
    );
    draw_grid_svg(
        &mut svg,
        cam,
        w,
        h,
        opts.show_grid,
        opts.show_axis_labels,
        opts.target_px,
    );

    let proj = |x: f64, y: f64| cam.to_screen(x, y, w, h);

    for d in scene.extras_back.iter() {
        render_extra_draw(&mut svg, d, &proj, w, h, cam, opts);
    }
    for d in scene.draws.iter() {
        match d {
            Draw::Polyline {
                points,
                color,
                width,
                dash,
                closed,
                fill,
            } => {
                if points.len() < 2 {
                    continue;
                }
                let mut path = String::new();
                let mut pen_down = false;
                for (x, y) in points.iter() {
                    if !x.is_finite() || !y.is_finite() {
                        pen_down = false;
                        continue;
                    }
                    let (px, py) = proj(*x, *y);
                    if !px.is_finite()
                        || !py.is_finite()
                        || px < -4000.0
                        || px > w + 4000.0
                        || py < -4000.0
                        || py > h + 4000.0
                    {
                        pen_down = false;
                        continue;
                    }
                    if !pen_down {
                        path.push_str(&format!("M {px:.2} {py:.2}"));
                        pen_down = true;
                    } else {
                        path.push_str(&format!(" L {px:.2} {py:.2}"));
                    }
                }
                if path.is_empty() {
                    continue;
                }
                if *closed {
                    path.push_str(" Z");
                }
                let fill_attr = if *fill {
                    format!("fill=\"{color}\" fill-opacity=\"0.13\"")
                } else {
                    "fill=\"none\"".into()
                };
                svg.push_str(&format!(
                    "<path d=\"{path}\" {fill_attr} stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{}/>",
                    dash_attr(dash)
                ));
            }
            Draw::Dot {
                x,
                y,
                r,
                color,
                label,
            } => {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (px, py) = proj(*x, *y);
                if px < -30.0 || px > w + 30.0 || py < -30.0 || py > h + 30.0 {
                    continue;
                }
                svg.push_str(&format!(
                    "<circle cx=\"{px:.2}\" cy=\"{py:.2}\" r=\"{r:.2}\" fill=\"{color}\" stroke=\"var(--paper)\" stroke-width=\"2.2\"/>"
                ));
                if opts.show_labels {
                    if let Some(l) = label {
                        let tw = l.chars().count() as f64 * 6.7 + 24.0;
                        let mut lx = px + r + 8.0;
                        let mut ly = py - r - 24.0;
                        lx = lx.clamp(6.0, (w - tw - 6.0).max(6.0));
                        ly = ly.clamp(6.0, (h - 24.0).max(6.0));
                        svg.push_str(&format!(
                            "<g><rect x=\"{lx:.1}\" y=\"{ly:.1}\" width=\"{tw:.1}\" height=\"22\" rx=\"7\" fill=\"var(--panel)\" fill-opacity=\"0.96\" stroke=\"var(--line)\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-family=\"'JetBrains Mono', ui-monospace, monospace\" font-size=\"11.5\" font-weight=\"600\" fill=\"var(--ink)\">{}</text></g>",
                            lx + 9.0,
                            ly + 11.0,
                            lx + 16.0,
                            ly + 15.5,
                            escape_xml(l)
                        ));
                    }
                }
            }
        }
    }
    for d in scene.extras_front.iter() {
        render_extra_draw(&mut svg, d, &proj, w, h, cam, opts);
    }

    // Highlight rings for hovered/dragged points.
    for p in scene.points.iter() {
        let hovered = opts
            .highlight_point
            .as_deref()
            .map(|id| id == p.item_id)
            .unwrap_or(false);
        let dragging = opts
            .dragging_point
            .as_deref()
            .map(|id| id == p.item_id)
            .unwrap_or(false);
        if hovered || dragging {
            let (px, py) = proj(p.x, p.y);
            svg.push_str(&format!(
                "<circle cx=\"{px:.2}\" cy=\"{py:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2.5\" stroke-opacity=\"0.75\"/>",
                p.radius + 6.0,
                p.color
            ));
        }
    }
    svg.push_str("</g></svg>");
    (svg, scene)
}

#[derive(Clone, Debug)]
struct StudioMemo {
    items: Vec<PresetItem>,
    preset_id: Option<String>,
    edited: bool,
    view: ViewState,
    show_grid: bool,
}

thread_local! {
    static STUDIO_MEMORY: RefCell<Option<StudioMemo>> = const { RefCell::new(None) };
    static REQUEST_BLANK: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn request_blank_studio() {
    REQUEST_BLANK.with(|b| b.set(true));
}

static NEXT_ITEM_ID: AtomicU64 = AtomicU64::new(1);

fn next_item_id() -> String {
    format!("rs{}", NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed))
}

fn new_blank_item(color: &str) -> PresetItem {
    PresetItem {
        id: next_item_id(),
        text: String::new(),
        color: color.to_string(),
        hidden: false,
        dash: None,
        line_width: 2.6,
        point_radius: 5.5,
        slider: None,
    }
}

fn preset_items(preset: &Preset) -> Vec<PresetItem> {
    preset
        .items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let mut copy = it.clone();
            if copy.id.is_empty() {
                copy.id = format!("{}_{}", preset.id, i);
            }
            copy
        })
        .collect()
}

fn animated_direct_items(items: &[PresetItem]) -> bool {
    items.iter().any(|it| {
        it.slider.as_ref().map(|s| s.animate).unwrap_or(false)
            && read_slider_literal(&it.text).is_some()
    })
}

fn initial_studio(
    preset: Option<String>,
) -> (Vec<PresetItem>, Option<String>, bool, ViewState, bool, bool) {
    let blank = REQUEST_BLANK.with(|b| b.replace(false));
    let default_view = || ViewState::fit((-7.0, 7.0, -5.0, 5.0), 32.0, CANVAS_W, CANVAS_H);
    if let Some(pid) = preset {
        let p = data::preset(&pid)
            .or_else(|| data::presets().first())
            .cloned();
        if let Some(p) = p {
            let items = preset_items(&p);
            let view = ViewState::fit(
                (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max),
                34.0,
                CANVAS_W,
                CANVAS_H,
            );
            let playing = p.autoplay && animated_direct_items(&items);
            return (items, Some(p.id.clone()), false, view, true, playing);
        }
    }
    if blank {
        let items = vec![new_blank_item(PALETTE[0])];
        return (items, None, true, default_view(), true, false);
    }
    let restored = STUDIO_MEMORY.with(|m| m.borrow().clone());
    if let Some(m) = restored {
        if !m.items.is_empty() {
            let playing = animated_direct_items(&m.items);
            return (m.items, m.preset_id, m.edited, m.view, m.show_grid, playing);
        }
    }
    // Default recipe: orbit.
    if let Some(p) = data::presets().first() {
        let items = preset_items(p);
        let view = ViewState::fit(
            (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max),
            34.0,
            CANVAS_W,
            CANVAS_H,
        );
        let playing = p.autoplay && animated_direct_items(&items);
        return (items, Some(p.id.clone()), false, view, true, playing);
    }
    let items = vec![new_blank_item(PALETTE[0])];
    (items, None, true, default_view(), true, false)
}

fn load_preset_into(
    pid: &str,
    mut items: Signal<Vec<PresetItem>>,
    mut preset_id: Signal<Option<String>>,
    mut edited: Signal<bool>,
    mut view: Signal<ViewState>,
    mut show_grid: Signal<bool>,
    mut playing: Signal<bool>,
    mut dirs: Signal<BTreeMap<String, f64>>,
    mut color_open: Signal<Option<String>>,
    mut settings_open: Signal<Option<String>>,
) -> bool {
    let Some(p) = data::preset(pid).or_else(|| data::presets().first()) else {
        return false;
    };
    let list = preset_items(p);
    let play = p.autoplay && animated_direct_items(&list);
    items.set(list);
    preset_id.set(Some(p.id.clone()));
    edited.set(false);
    view.set(ViewState::fit(
        (p.view.x_min, p.view.x_max, p.view.y_min, p.view.y_max),
        34.0,
        CANVAS_W,
        CANVAS_H,
    ));
    show_grid.set(true);
    playing.set(play);
    dirs.set(BTreeMap::new());
    color_open.set(None);
    settings_open.set(None);
    true
}

fn load_blank_into(
    mut items: Signal<Vec<PresetItem>>,
    mut preset_id: Signal<Option<String>>,
    mut edited: Signal<bool>,
    mut view: Signal<ViewState>,
    mut show_grid: Signal<bool>,
    mut playing: Signal<bool>,
    mut dirs: Signal<BTreeMap<String, f64>>,
    mut focus_req: Signal<Option<String>>,
    mut color_open: Signal<Option<String>>,
    mut settings_open: Signal<Option<String>>,
) {
    let item = new_blank_item(PALETTE[0]);
    let id = item.id.clone();
    items.set(vec![item]);
    preset_id.set(None);
    edited.set(true);
    view.set(ViewState::fit(
        (-7.0, 7.0, -5.0, 5.0),
        32.0,
        CANVAS_W,
        CANVAS_H,
    ));
    show_grid.set(true);
    playing.set(false);
    dirs.set(BTreeMap::new());
    color_open.set(None);
    settings_open.set(None);
    focus_req.set(Some(id));
}

fn add_row_after_last(
    mut items: Signal<Vec<PresetItem>>,
    mut edited: Signal<bool>,
    mut focus_req: Signal<Option<String>>,
) {
    let mut list = items();
    if let Some(last) = list.last() {
        if last.text.trim().is_empty() {
            focus_req.set(Some(last.id.clone()));
            return;
        }
    }
    let color = PALETTE[list.len() % PALETTE.len()];
    let item = new_blank_item(color);
    let id = item.id.clone();
    list.push(item);
    items.set(list);
    focus_req.set(Some(id));
    edited.set(true);
}

fn insert_row_after(
    after_id: &str,
    mut items: Signal<Vec<PresetItem>>,
    mut edited: Signal<bool>,
    mut focus_req: Signal<Option<String>>,
) {
    let mut list = items();
    let idx = list.iter().position(|it| it.id == after_id);
    let item = new_blank_item(PALETTE[list.len() % PALETTE.len()]);
    let id = item.id.clone();
    match idx {
        Some(i) => list.insert(i + 1, item),
        None => list.push(item),
    }
    items.set(list);
    focus_req.set(Some(id));
    edited.set(true);
}

#[derive(Clone, Debug, PartialEq)]
enum DragState {
    Point {
        id: String,
    },
    Pan {
        start_px: (f64, f64),
        start_cx: f64,
        start_cy: f64,
    },
}

#[derive(Clone, Copy)]
enum SliderField {
    Min,
    Max,
    Step,
    Speed,
    Animate,
    Loop,
}

fn patch_slider_meta(
    list: &mut [PresetItem],
    id: &str,
    field: SliderField,
    numeric: Option<f64>,
    checked: bool,
) -> Result<(), String> {
    let Some(it) = list.iter_mut().find(|i| i.id == id) else {
        return Ok(());
    };
    let Some(s) = it.slider.as_mut() else {
        return Ok(());
    };
    match field {
        SliderField::Min => {
            if let Some(v) = numeric.filter(|v| v.is_finite()) {
                if v >= s.max {
                    return Err("Max must be greater than min".into());
                }
                s.min = v;
            }
        }
        SliderField::Max => {
            if let Some(v) = numeric.filter(|v| v.is_finite()) {
                if v <= s.min {
                    return Err("Max must be greater than min".into());
                }
                s.max = v;
            }
        }
        SliderField::Step => {
            if let Some(v) = numeric.filter(|v| v.is_finite()) {
                s.step = if v > 0.0 { v.max(1e-4) } else { 0.1 };
            }
        }
        SliderField::Speed => {
            if let Some(v) = numeric.filter(|v| v.is_finite()) {
                s.speed = v.max(0.0);
            }
        }
        SliderField::Animate => s.animate = checked,
        SliderField::Loop => s.looping = checked,
    }
    if s.max <= s.min {
        s.max = s.min + 1.0;
    }
    s.value = s.value.clamp(s.min, s.max);
    if !s.value.is_finite() {
        s.value = s.min;
    }
    Ok(())
}

#[component]
pub fn StudioView(preset: Option<String>) -> Element {
    let ctx = use_context::<AppCtx>();
    let init = use_hook(move || initial_studio(preset.clone()));
    let init_focus = init.0.first().and_then(|it| {
        if it.text.trim().is_empty() && init.1.is_none() {
            Some(it.id.clone())
        } else {
            None
        }
    });
    let initial_items = init.0.clone();
    let mut items = use_signal(move || init.0.clone());
    let preset_id = use_signal(move || init.1.clone());
    let mut edited = use_signal(move || init.2);
    let mut view = use_signal(move || init.3.clone());
    let mut show_grid = use_signal(move || init.4);
    let mut playing = use_signal(move || init.5);
    let mut dirs = use_signal(BTreeMap::<String, f64>::new);
    let mut cursor = use_signal(|| Option::<(f64, f64)>::None);
    let mut hover_point = use_signal(|| Option::<String>::None);
    let mut drag = use_signal(|| Option::<DragState>::None);
    let mut menu_open = use_signal(|| false);
    let mut help_open = use_signal(|| false);
    let mut help_tab = use_signal(|| "shortcuts".to_string());
    let mut color_open = use_signal(|| Option::<String>::None);
    let mut settings_open = use_signal(|| Option::<String>::None);
    let mut confirm_new = use_signal(|| false);
    let mut focus_req = use_signal(move || init_focus.clone());
    let mut slider_draft = use_signal(BTreeMap::<String, String>::new);
    let _ = initial_items;

    // Persist Studio work across route changes.
    use_effect(move || {
        let snap = StudioMemo {
            items: items.read().clone(),
            preset_id: preset_id.read().clone(),
            edited: edited(),
            view: view(),
            show_grid: show_grid(),
        };
        STUDIO_MEMORY.with(|m| *m.borrow_mut() = Some(snap));
    });

    // Focus newly created inputs.
    use_effect(move || {
        if let Some(id) = focus_req() {
            spawn(async move {
                TimeoutFuture::new(24).await;
                focus_by_id(&format!("expr-{id}"));
            });
            focus_req.set(None);
        }
    });

    // Pause when no animated slider remains.
    use_effect(move || {
        let has = animated_direct_items(&items.read());
        if !has && playing() {
            playing.set(false);
        }
    });

    // Animation loop for animated direct sliders.
    use_future(move || async move {
        loop {
            TimeoutFuture::new(33).await;
            if !playing() {
                continue;
            }
            let dt = 0.033f64;
            let mut snapshot = items();
            let mut ds = dirs();
            let mut moved = false;
            for it in snapshot.iter_mut() {
                let Some(s) = it.slider.clone() else {
                    continue;
                };
                if !s.animate {
                    continue;
                }
                let Some((name, _)) = read_slider_literal(&it.text) else {
                    continue;
                };
                let span = s.max - s.min;
                if span <= 0.0 || s.speed == 0.0 {
                    continue;
                }
                let mut v = s.value;
                let dir = *ds.entry(name.clone()).or_insert(1.0);
                v += s.speed * dt * dir;
                let mut next_dir = dir;
                if s.looping {
                    if v > s.max {
                        v = s.min + ((v - s.min) % span);
                    }
                    if v < s.min {
                        v = s.max - ((s.max - v) % span);
                    }
                } else if v >= s.max {
                    v = s.max;
                    next_dir = -1.0;
                } else if v <= s.min {
                    v = s.min;
                    next_dir = 1.0;
                }
                if let Some(entry) = ds.get_mut(&name) {
                    *entry = next_dir;
                }
                if let Some(sm) = it.slider.as_mut() {
                    sm.value = v;
                }
                moved = true;
            }
            if moved {
                items.set(snapshot);
                dirs.set(ds);
            }
        }
    });

    // Global keyboard shortcuts.
    let key_guard = use_hook(move || {
        Rc::new(crate::api::listen_keydown(
            move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                    return;
                }
                let key = ev.key();
                if key == "Escape" {
                    if help_open() {
                        help_open.set(false);
                        return;
                    }
                    if confirm_new() {
                        confirm_new.set(false);
                        return;
                    }
                    if menu_open() {
                        menu_open.set(false);
                        return;
                    }
                    if color_open().is_some() {
                        color_open.set(None);
                        return;
                    }
                    if settings_open().is_some() {
                        settings_open.set(None);
                        return;
                    }
                    if crate::api::active_element_is_text_input() {
                        super::common::blur_active_element();
                    }
                    return;
                }
                if crate::api::active_element_is_text_input() {
                    return;
                }
                if ev.code() == "Space" && super::common::active_element_is_interactive() {
                    return;
                }
                if key == "?" {
                    ev.prevent_default();
                    help_open.set(true);
                    help_tab.set("shortcuts".into());
                    return;
                }
                if ev.code() == "Space" {
                    ev.prevent_default();
                    if animated_direct_items(&items.read()) {
                        playing.set(!playing());
                    } else {
                        ctx.notify(
                            "No animated slider yet — enable Animate in a slider’s settings.",
                        );
                    }
                    return;
                }
                match key.as_str() {
                    "r" | "R" => {
                        let mut v = view();
                        v.cam = ViewState::fit(v.home, v.pad, CANVAS_W, CANVAS_H).cam;
                        view.set(v);
                    }
                    "g" | "G" => show_grid.set(!show_grid()),
                    "n" | "N" => {
                        ev.prevent_default();
                        add_row_after_last(items, edited, focus_req);
                    }
                    "/" => {
                        ev.prevent_default();
                        let list = items();
                        if let Some(last) = list.last() {
                            focus_req.set(Some(last.id.clone()));
                        } else {
                            add_row_after_last(items, edited, focus_req);
                        }
                    }
                    "+" | "=" => {
                        let mut v = view();
                        v.zoom_at(1.25, CANVAS_W / 2.0, CANVAS_H / 2.0, CANVAS_W, CANVAS_H);
                        view.set(v);
                    }
                    "-" | "_" => {
                        let mut v = view();
                        v.zoom_at(0.8, CANVAS_W / 2.0, CANVAS_H / 2.0, CANVAS_W, CANVAS_H);
                        view.set(v);
                    }
                    _ => {}
                }
            },
        ))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let items_now = items();
    let lines: Vec<GraphLine> = items_now.iter().map(parse_line).collect();
    let empty_sliders = BTreeMap::new();
    let view_now = view();
    let highlight = hover_point();
    let dragging_id = match drag() {
        Some(DragState::Point { id }) => Some(id),
        _ => None,
    };
    let opts = RenderOpts {
        show_grid: show_grid(),
        show_labels: true,
        show_axis_labels: true,
        target_px: 86.0,
        highlight_point: highlight,
        dragging_point: dragging_id,
    };
    let (svg, scene) = render_scene_svg(
        &lines,
        &empty_sliders,
        &view_now.cam,
        CANVAS_W,
        CANVAS_H,
        &opts,
    );
    let has_animated = animated_direct_items(&items_now);
    let pct = ((view_now.cam.scale / 60.0) * 100.0).round() as i64;
    let count = items_now
        .iter()
        .filter(|it| !it.text.trim().is_empty())
        .count();

    let (title, category): (String, Option<String>) = if let Some(pid) = preset_id() {
        match data::preset(&pid).or_else(|| data::presets().first()) {
            Some(p) => (p.title.clone(), Some(p.category.clone())),
            None => ("Untitled graph".into(), None),
        }
    } else if items_now.iter().any(|it| !it.text.trim().is_empty()) {
        ("Custom graph".into(), None)
    } else {
        ("Untitled graph".into(), None)
    };
    let chip_small = if let Some(cat) = &category {
        format!("{cat}{}", if edited() { " · edited" } else { "" })
    } else if title == "Custom graph" {
        "Editable graph".into()
    } else {
        "Blank canvas".into()
    };
    let chip_color = category.as_deref().map(cat_color).unwrap_or("#64748B");
    let chip_glyph = category.as_deref().map(cat_glyph).unwrap_or("ƒ");
    let hint_text = match category.as_deref() {
        Some("Orbits & Motion") => {
            "Play the system, drag sliders, or edit any line · scroll to zoom · drag the plane to pan"
        }
        Some("Geometry") => {
            "Drag any point, centre, endpoint or vector — intersections and formulas update live · scroll to zoom"
        }
        _ => "Drag points or pan the plane · scroll to zoom · click a swatch to recolour",
    };
    let cursor_txt = match cursor() {
        Some((x, y)) => (
            mathnx_content::expr::fmt_num(x, 2).replace('-', "−"),
            mathnx_content::expr::fmt_num(y, 2).replace('-', "−"),
        ),
        None => ("—".into(), "—".into()),
    };
    let presets = data::presets().to_vec();
    let playing_now = playing();
    let grid_on = show_grid();
    let menu_now = menu_open();
    let help_now = help_open();
    let confirm_now = confirm_new();
    let color_now = color_open();
    let settings_now = settings_open();
    let shortcuts_groups: Vec<(&str, Vec<(&str, &str)>)> = vec![
        (
            "Graph Studio",
            vec![
                ("Space", "Play or pause animated sliders"),
                ("N", "Add a new expression line"),
                ("/", "Jump to the last expression input"),
                ("Enter", "While editing a line: add the next line"),
                ("R", "Reset the view to fit the recipe"),
                ("G", "Toggle the graph-paper grid"),
                ("+ / −", "Zoom in and out"),
                ("Drag · Scroll", "Pan the plane · zoom around the pointer · drag points, centres, line/vector endpoints — formulas and intersections update live"),
                ("Esc", "Close popovers, menus and modals"),
            ],
        ),
        (
            "Move around",
            vec![
                ("1 … 8", "Practice · Calculus · Studio · Transform · Library · Marathons · Labs · Exams"),
                ("?", "Open this help sheet"),
                ("Esc", "Close popovers, menus, modals — or exit a blitz / lab"),
            ],
        ),
        (
            "Practice & Calculus",
            vec![
                ("Q / 1", "Focus field"),
                ("Enter", "Check / continue"),
                ("H", "Reveal a hint (works even while typing)"),
            ],
        ),
        (
            "Marathons & Exam Hall",
            vec![
                ("Q / W / E …", "Blitz: jump to answer cells in layout order"),
                ("Tab / ↑ ↓", "Move between answer cells"),
                ("A–D / 1–4", "Exam Hall: pick a multiple-choice option"),
                ("Enter", "Check now · advance after a correct answer"),
            ],
        ),
    ];
    let transport_class = if !has_animated {
        "transport is-disabled"
    } else if playing_now {
        "transport is-playing"
    } else {
        "transport"
    };
    let play_icon = if !has_animated || !playing_now {
        icon_svg("play", 16.0)
    } else {
        icon_svg("pause", 16.0)
    };
    let chip_glyph_span = chip_glyph.to_string();

    let svg_for_canvas = svg.clone();
    let scene_for_canvas = scene.clone();
    let items_for_rows = items_now.clone();
    let view_for_pointer = view_now.clone();

    rsx! {
        div { class: "view studio-view",
            section { class: "expr-panel", aria_label: "Expressions",
                header { class: "expr-head",
                    div { class: "expr-title-wrap",
                        div { class: "eyebrow", "GRAPH STUDIO" }
                        h1 { class: "expr-title", "Expressions " span { class: "count-badge", "{count}" } }
                    }
                    div { class: "expr-head-actions",
                        button {
                            id: "new-btn",
                            class: "btn btn-ghost btn-sm",
                            title: "Start a blank graph",
                            onclick: move |_| {
                                let has_work = items().iter().any(|it| !it.text.trim().is_empty());
                                if has_work {
                                    confirm_new.set(true);
                                } else {
                                    load_blank_into(items, preset_id, edited, view, show_grid, playing, dirs, focus_req, color_open, settings_open);
                                }
                            },
                            "New"
                        }
                        button {
                            id: "add-btn",
                            class: "btn btn-primary btn-sm",
                            title: "Add an expression (N)",
                            onclick: move |_| add_row_after_last(items, edited, focus_req),
                            span { dangerous_inner_html: "{icon_svg(\"plus\", 15.0)}" }
                            "Add"
                        }
                    }
                }
                p { class: "expr-hint", "Type functions, equations, points or shapes — every line draws itself live." }
                div { class: "expr-list", id: "expr-list",
                    for (idx, item) in items_for_rows.iter().enumerate() {
                        {
                            let item = item.clone();
                            let id = item.id.clone();
                            let info = scene.infos.get(idx).cloned().unwrap_or_default();
                            let is_hidden = item.hidden;
                            let is_number = info.kind == InfoKind::Number;
                            let is_empty_kind = info.kind == InfoKind::Empty;
                            let has_error = info.error.is_some();
                            let row_class = format!(
                                "expr-item{}{}{}{}",
                                if is_hidden { " is-hidden" } else { "" },
                                if has_error { " has-error" } else { "" },
                                if is_number { " is-number" } else { "" },
                                if is_empty_kind && !has_error { " is-empty" } else { "" }
                            );
                            let is_slider = is_number
                                && info.direct
                                && item.slider.is_some()
                                && !has_error;
                            let derived = if info.error.is_none() {
                                info.derived.clone()
                            } else {
                                None
                            };
                            let color_is_open = color_now.as_deref() == Some(id.as_str());
                            let settings_is_open =
                                settings_now.as_deref() == Some(id.as_str());
                            let slider_name = info.name.clone().unwrap_or_default();
                            let item_id_input = id.clone();
                            let item_id_eye = id.clone();
                            let item_id_del = id.clone();
                            let item_id_swatch = id.clone();
                            let item_id_color = id.clone();
                            let item_id_gear = id.clone();
                            let item_id_settings = id.clone();
                            let text_value = item.text.clone();
                            let item_color = item.color.clone();
                            let item_color_input = item.color.clone();
                            rsx! {
                                div {
                                    class: "{row_class}",
                                    style: "--expr-color:{item_color};",
                                    button {
                                        class: "expr-swatch",
                                        r#type: "button",
                                        title: "Change colour",
                                        aria_label: "Change colour",
                                        onclick: move |e| {
                                            e.stop_propagation();
                                            if color_open().as_deref() == Some(item_id_swatch.as_str()) {
                                                color_open.set(None);
                                            } else {
                                                color_open.set(Some(item_id_swatch.clone()));
                                            }
                                        },
                                    }
                                    if color_is_open {
                                        div { class: "color-popover-inline",
                                            for c in PALETTE.iter() {
                                                {
                                                    let c = *c;
                                                    let cid = item_id_color.clone();
                                                    let active = c.eq_ignore_ascii_case(&item_color_input);
                                                    rsx! {
                                                        button {
                                                            class: if active { "color-dot active" } else { "color-dot" },
                                                            r#type: "button",
                                                            style: "--dot:{c};",
                                                            aria_label: "Use colour {c}",
                                                            onclick: move |e| {
                                                                e.stop_propagation();
                                                                let mut list = items();
                                                                if let Some(it) = list.iter_mut().find(|it| it.id == cid) {
                                                                    it.color = c.to_string();
                                                                }
                                                                items.set(list);
                                                                edited.set(true);
                                                                color_open.set(None);
                                                            },
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    div { class: "expr-main",
                                        textarea {
                                            class: "expr-input",
                                            id: "expr-{id}",
                                            rows: 1,
                                            spellcheck: false,
                                            autocomplete: "off",
                                            aria_label: "Expression",
                                            placeholder: "Type an expression… e.g. y = sin(x)",
                                            value: "{text_value}",
                                            oninput: {
                                                let iid = item_id_input.clone();
                                                move |e: FormEvent| {
                                                    let mut list = items();
                                                    if let Some(it) = list.iter_mut().find(|it| it.id == iid) {
                                                        it.text = e.value();
                                                        let _ = sync_slider_from_text(it);
                                                    }
                                                    items.set(list);
                                                    edited.set(true);
                                                }
                                            },
                                            onkeydown: {
                                                let iid = item_id_input.clone();
                                                move |e: KeyboardEvent| {
                                                    e.stop_propagation();
                                                    if e.key() == Key::Enter {
                                                        e.prevent_default();
                                                        insert_row_after(&iid, items, edited, focus_req);
                                                    } else if e.key() == Key::Escape {
                                                        super::common::blur_active_element();
                                                    }
                                                }
                                            },
                                        }
                                        if let Some(err) = info.error.clone() {
                                            div { class: "expr-msg", role: "alert",
                                                span { dangerous_inner_html: "{icon_svg(\"info\", 13.0)}" }
                                                span { "{err}" }
                                            }
                                        }
                                        if is_slider {
                                            {
                                                let s = item.slider.as_ref().unwrap().clone();
                                                let val = s.value;
                                                let span = if (s.max - s.min).abs() < 1e-12 { 1.0 } else { s.max - s.min };
                                                let pct_val = (((val - s.min) / span) * 100.0).clamp(0.0, 100.0);
                                                let dec = slider_decimals(s.step);
                                                let val_txt = format_slider_value(val, dec);
                                                let numeric_txt = slider_draft()
                                                    .get(&id)
                                                    .cloned()
                                                    .unwrap_or_else(|| val_txt.clone());
                                                let sid = id.clone();
                                                let sid2 = id.clone();
                                                let sname = slider_name.clone();
                                                let sname2 = slider_name.clone();
                                                rsx! {
                                                    div {
                                                        class: if s.animate { "slider-wrap is-animating" } else { "slider-wrap" },
                                                        input {
                                                            class: "slider-range",
                                                            r#type: "range",
                                                            min: "{s.min}",
                                                            max: "{s.max}",
                                                            step: "{s.step}",
                                                            value: "{val}",
                                                            style: "--pct:{pct_val:.1}%;",
                                                            aria_label: "Slider value",
                                                            aria_valuetext: "{val_txt}",
                                                            oninput: {
                                                                let sid = sid.clone();
                                                                let sname = sname.clone();
                                                                move |e: FormEvent| {
                                                                    if let Ok(v) = e.value().parse::<f64>() {
                                                                        let mut list = items();
                                                                        if let Some(it) = list.iter_mut().find(|it| it.id == sid) {
                                                                            if let Some(sm) = it.slider.as_mut() {
                                                                                let nv = v.clamp(sm.min, sm.max);
                                                                                if nv.is_finite() {
                                                                                    sm.value = nv;
                                                                                }
                                                                            }
                                                                        }
                                                                        items.set(list);
                                                                        dirs.write().insert(sname.clone(), 1.0);
                                                                        edited.set(true);
                                                                    }
                                                                }
                                                            },
                                                        }
                                                        input {
                                                            id: "expr-value-{id}",
                                                            class: "slider-value",
                                                            r#type: "number",
                                                            inputmode: "decimal",
                                                            step: "{s.step}",
                                                            value: "{numeric_txt}",
                                                            aria_label: "Slider numeric value",
                                                            title: if s.animate { "Animated slider — click the sliders icon for settings" } else { "Click the sliders icon for range, speed and animation" },
                                                            oninput: {
                                                                let sid = sid2.clone();
                                                                let sname = sname2.clone();
                                                                move |e: FormEvent| {
                                                                    let raw = e.value();
                                                                    slider_draft.write().insert(sid.clone(), raw.clone());
                                                                    if let Ok(v) = raw.parse::<f64>() {
                                                                        if v.is_finite() {
                                                                            let mut list = items();
                                                                            if let Some(it) = list.iter_mut().find(|it| it.id == sid) {
                                                                                if let Some(sm) = it.slider.as_mut() {
                                                                                    sm.value = v.clamp(sm.min, sm.max);
                                                                                }
                                                                            }
                                                                            items.set(list);
                                                                            dirs.write().insert(sname.clone(), 1.0);
                                                                            edited.set(true);
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                            onblur: {
                                                                let sid = sid2.clone();
                                                                move |_| {
                                                                    slider_draft.write().remove(&sid);
                                                                    let txt = items()
                                                                        .iter()
                                                                        .find(|it| it.id == sid)
                                                                        .and_then(|it| it.slider.as_ref())
                                                                        .map(|s| {
                                                                            let d = slider_decimals(s.step);
                                                                            format_slider_value(s.value, d)
                                                                        })
                                                                        .unwrap_or_default();
                                                                    super::common::set_dom_input_value(
                                                                        &format!("expr-value-{sid}"),
                                                                        &txt,
                                                                    );
                                                                }
                                                            },
                                                        }
                                                        button {
                                                            class: if settings_is_open { "slider-gear is-active" } else { "slider-gear" },
                                                            r#type: "button",
                                                            title: "Slider settings",
                                                            aria_label: "Slider settings",
                                                            onclick: {
                                                                let gid = item_id_gear.clone();
                                                                move |e: MouseEvent| {
                                                                    e.stop_propagation();
                                                                    if settings_open().as_deref() == Some(gid.as_str()) {
                                                                        settings_open.set(None);
                                                                    } else {
                                                                        settings_open.set(Some(gid.clone()));
                                                                    }
                                                                }
                                                            },
                                                            span { dangerous_inner_html: "{icon_svg(\"sliders\", 15.0)}" }
                                                        }
                                                    }
                                                    if settings_is_open {
                                                        div { class: "slider-settings",
                                                            label {
                                                                span { "min" }
                                                                input {
                                                                    r#type: "number",
                                                                    step: "any",
                                                                    value: "{s.min}",
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let res = patch_slider_meta(&mut list, &sid, SliderField::Min, e.value().parse::<f64>().ok(), false);
                                                                            if let Err(msg) = res {
                                                                                ctx.notify(msg);
                                                                            } else {
                                                                                items.set(list);
                                                                                edited.set(true);
                                                                            }
                                                                        }
                                                                    },
                                                                }
                                                            }
                                                            label {
                                                                span { "max" }
                                                                input {
                                                                    r#type: "number",
                                                                    step: "any",
                                                                    value: "{s.max}",
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let res = patch_slider_meta(&mut list, &sid, SliderField::Max, e.value().parse::<f64>().ok(), false);
                                                                            if let Err(msg) = res {
                                                                                ctx.notify(msg);
                                                                            } else {
                                                                                items.set(list);
                                                                                edited.set(true);
                                                                            }
                                                                        }
                                                                    },
                                                                }
                                                            }
                                                            label {
                                                                span { "step" }
                                                                input {
                                                                    r#type: "number",
                                                                    step: "any",
                                                                    min: "0.0001",
                                                                    value: "{s.step}",
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let _ = patch_slider_meta(&mut list, &sid, SliderField::Step, e.value().parse::<f64>().ok(), false);
                                                                            items.set(list);
                                                                            edited.set(true);
                                                                        }
                                                                    },
                                                                }
                                                            }
                                                            label {
                                                                span { "speed" }
                                                                input {
                                                                    r#type: "number",
                                                                    step: "any",
                                                                    min: "0",
                                                                    value: "{s.speed}",
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let _ = patch_slider_meta(&mut list, &sid, SliderField::Speed, e.value().parse::<f64>().ok(), false);
                                                                            items.set(list);
                                                                            edited.set(true);
                                                                        }
                                                                    },
                                                                }
                                                            }
                                                            label { class: "setting-check",
                                                                input {
                                                                    r#type: "checkbox",
                                                                    checked: s.animate,
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let _ = patch_slider_meta(&mut list, &sid, SliderField::Animate, None, e.checked());
                                                                            items.set(list);
                                                                            edited.set(true);
                                                                        }
                                                                    },
                                                                }
                                                                span { "Animate on play" }
                                                            }
                                                            label { class: "setting-check",
                                                                input {
                                                                    r#type: "checkbox",
                                                                    checked: s.looping,
                                                                    onchange: {
                                                                        let sid = item_id_settings.clone();
                                                                        move |e: FormEvent| {
                                                                            let mut list = items();
                                                                            let _ = patch_slider_meta(&mut list, &sid, SliderField::Loop, None, e.checked());
                                                                            items.set(list);
                                                                            edited.set(true);
                                                                        }
                                                                    },
                                                                }
                                                                span { "Loop (off = bounce)" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else if let Some(meta) = derived {
                                            div { class: "expr-derived", "{meta}" }
                                        }
                                    }
                                    div { class: "expr-actions",
                                        {
                                            let hide_eye = is_number || is_empty_kind;
                                            let eye_icon = if is_hidden { icon_svg("eyeOff", 16.0) } else { icon_svg("eye", 16.0) };
                                            let eye_title = if is_hidden { "Show on graph" } else { "Hide from graph" };
                                            rsx! {
                                                button {
                                                    class: "row-btn eye-btn",
                                                    r#type: "button",
                                                    title: "{eye_title}",
                                                    style: if hide_eye { "visibility:hidden;" } else { "" },
                                                    onclick: {
                                                        let eid = item_id_eye.clone();
                                                        move |_| {
                                                            let mut list = items();
                                                            if let Some(it) = list.iter_mut().find(|it| it.id == eid) {
                                                                it.hidden = !it.hidden;
                                                            }
                                                            items.set(list);
                                                        }
                                                    },
                                                    span { dangerous_inner_html: "{eye_icon}" }
                                                }
                                            }
                                        }
                                        button {
                                            class: "row-btn del-btn",
                                            r#type: "button",
                                            title: "Delete expression",
                                            onclick: {
                                                let did = item_id_del.clone();
                                                move |_| {
                                                    let mut list = items();
                                                    list.retain(|it| it.id != did);
                                                    items.set(list);
                                                    if preset_id().is_some() {
                                                        edited.set(true);
                                                    }
                                                    if color_open().as_deref() == Some(did.as_str()) {
                                                        color_open.set(None);
                                                    }
                                                    if settings_open().as_deref() == Some(did.as_str()) {
                                                        settings_open.set(None);
                                                    }
                                                }
                                            },
                                            span { dangerous_inner_html: "{icon_svg(\"trash\", 16.0)}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                footer { class: "expr-foot",
                    button {
                        id: "syntax-btn",
                        class: "syntax-btn",
                        r#type: "button",
                        onclick: move |_| {
                            help_tab.set("syntax".into());
                            help_open.set(true);
                        },
                        span { dangerous_inner_html: "{icon_svg(\"keyboard\", 15.0)}" }
                        span { "Syntax & shortcuts" }
                    }
                    span { class: "kbd-hint", kbd { "Space" } " play · " kbd { "R" } " reset" }
                }
            }
            section { class: "canvas-panel", aria_label: "Graph canvas",
                div {
                    class: "canvas-host",
                    id: "studio-canvas-wrap",
                    onpointerdown: {
                        let scene = scene_for_canvas.clone();
                        let view_now = view_for_pointer.clone();
                        move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "studio-canvas-wrap", CANVAS_W, CANVAS_H) else { return; };
                            menu_open.set(false);
                            color_open.set(None);
                            settings_open.set(None);
                            let mut best: Option<(f64, String)> = None;
                            for p in scene.points.iter() {
                                if !p.draggable {
                                    continue;
                                }
                                let (px, py) = view_now.cam.to_screen(p.x, p.y, CANVAS_W, CANVAS_H);
                                let d = (px - sx).hypot(py - sy);
                                if d < 13.0 && best.as_ref().map(|b| d < b.0).unwrap_or(true) {
                                    best = Some((d, p.item_id.clone()));
                                }
                            }
                            if let Some((_, id)) = best {
                                drag.set(Some(DragState::Point { id: id.clone() }));
                                hover_point.set(Some(id));
                            } else {
                                drag.set(Some(DragState::Pan {
                                    start_px: (sx, sy),
                                    start_cx: view_now.cam.cx,
                                    start_cy: view_now.cam.cy,
                                }));
                            }
                        }
                    },
                    onpointermove: {
                        let scene = scene_for_canvas.clone();
                        let view_now = view_for_pointer.clone();
                        move |e: PointerEvent| {
                            let Some((sx, sy)) = local_view_coords(&*e.data, "studio-canvas-wrap", CANVAS_W, CANVAS_H) else { return; };
                            let (wx, wy) = view_now.cam.to_world(sx, sy, CANVAS_W, CANVAS_H);
                            cursor.set(Some((wx, wy)));
                            match drag() {
                                Some(DragState::Pan { start_px, start_cx, start_cy }) => {
                                    let dx = sx - start_px.0;
                                    let dy = sy - start_px.1;
                                    let mut v = view();
                                    v.cam.cx = start_cx - dx / v.cam.scale;
                                    v.cam.cy = start_cy + dy / v.cam.scale;
                                    view.set(v);
                                    hover_point.set(None);
                                }
                                Some(DragState::Point { id }) => {
                                    let rx = (wx * 100.0).round() / 100.0;
                                    let ry = (wy * 100.0).round() / 100.0;
                                    let mut list = items();
                                    if let Some(it) = list.iter_mut().find(|it| it.id == id) {
                                        it.text = point_drag_text(&it.text, rx, ry);
                                        let _ = sync_slider_from_text(it);
                                    }
                                    items.set(list);
                                    cursor.set(Some((rx, ry)));
                                    hover_point.set(Some(id));
                                }
                                None => {
                                    let mut best: Option<(f64, String)> = None;
                                    for p in scene.points.iter() {
                                        if !p.draggable {
                                            continue;
                                        }
                                        let (px, py) = view_now.cam.to_screen(p.x, p.y, CANVAS_W, CANVAS_H);
                                        let d = (px - sx).hypot(py - sy);
                                        if d < 13.0 && best.as_ref().map(|b| d < b.0).unwrap_or(true) {
                                            best = Some((d, p.item_id.clone()));
                                        }
                                    }
                                    hover_point.set(best.map(|b| b.1));
                                }
                            }
                        }
                    },
                    onpointerup: move |_| {
                        if matches!(drag(), Some(DragState::Point { .. })) {
                            edited.set(true);
                        }
                        drag.set(None);
                    },
                    onpointerleave: move |_| {
                        cursor.set(None);
                        hover_point.set(None);
                        drag.set(None);
                    },
                    onwheel: move |e: WheelEvent| {
                        e.prevent_default();
                        let Some((sx, sy)) = local_view_coords(&*e.data, "studio-canvas-wrap", CANVAS_W, CANVAS_H) else { return; };
                        let dy = wheel_delta_y(&e).clamp(-240.0, 240.0);
                        let factor = (-dy * 0.0016).exp();
                        let mut v = view();
                        v.zoom_at(factor, sx, sy, CANVAS_W, CANVAS_H);
                        view.set(v);
                    },
                    div { class: "canvas-svg-host", dangerous_inner_html: "{svg_for_canvas}" }
                }
                div { class: "canvas-overlay-top",
                    button {
                        id: "preset-chip",
                        class: if menu_now { "preset-chip is-open" } else { "preset-chip" },
                        r#type: "button",
                        aria_haspopup: "true",
                        aria_expanded: if menu_now { "true" } else { "false" },
                        onclick: move |e| {
                            e.stop_propagation();
                            menu_open.set(!menu_open());
                            color_open.set(None);
                            settings_open.set(None);
                        },
                        span { class: "chip-mark", style: "--c:{chip_color};", span { "{chip_glyph_span}" } }
                        span { class: "chip-copy",
                            strong { "{title}" }
                            small { "{chip_small}" }
                        }
                        span { dangerous_inner_html: "{icon_svg(\"chevronDown\", 15.0)}" }
                    }
                    div { class: "canvas-tools", role: "toolbar", aria_label: "Canvas controls",
                        button {
                            class: "tool-btn",
                            r#type: "button",
                            title: "Zoom in (+)",
                            onclick: move |_| {
                                let mut v = view();
                                v.zoom_at(1.25, CANVAS_W / 2.0, CANVAS_H / 2.0, CANVAS_W, CANVAS_H);
                                view.set(v);
                            },
                            span { dangerous_inner_html: "{icon_svg(\"plus\", 17.0)}" }
                        }
                        button {
                            class: "tool-btn",
                            r#type: "button",
                            title: "Zoom out (−)",
                            onclick: move |_| {
                                let mut v = view();
                                v.zoom_at(0.8, CANVAS_W / 2.0, CANVAS_H / 2.0, CANVAS_W, CANVAS_H);
                                view.set(v);
                            },
                            span { dangerous_inner_html: "{icon_svg(\"minus\", 17.0)}" }
                        }
                        span { class: "tool-sep" }
                        button {
                            class: "tool-btn",
                            r#type: "button",
                            title: "Reset view (R)",
                            onclick: move |_| {
                                let mut v = view();
                                v.cam = ViewState::fit(v.home, v.pad, CANVAS_W, CANVAS_H).cam;
                                view.set(v);
                            },
                            span { dangerous_inner_html: "{icon_svg(\"reset\", 16.0)}" }
                        }
                        button {
                            id: "grid-btn",
                            class: if grid_on { "tool-btn is-active" } else { "tool-btn" },
                            r#type: "button",
                            title: if grid_on { "Toggle grid (G) — on" } else { "Toggle grid (G) — off" },
                            onclick: move |_| show_grid.set(!show_grid()),
                            span { dangerous_inner_html: "{icon_svg(\"grid\", 16.0)}" }
                        }
                    }
                }
                if menu_now {
                    div { id: "recipes-menu", class: "recipes-menu", onclick: move |e| e.stop_propagation(),
                        div { class: "recipes-head",
                            div {
                                div { class: "eyebrow", "RECIPES" }
                                strong { "Start from a living system" }
                            }
                            button {
                                class: "icon-close",
                                r#type: "button",
                                aria_label: "Close recipes",
                                onclick: move |_| menu_open.set(false),
                                span { dangerous_inner_html: "{icon_svg(\"x\", 16.0)}" }
                            }
                        }
                        div { class: "recipes-body",
                            for p in presets.iter() {
                                {
                                    let pid = p.id.clone();
                                    let current = preset_id().as_deref() == Some(p.id.as_str());
                                    let c = cat_color(&p.category);
                                    let glyph = cat_glyph(&p.category);
                                    let autoplay = p.autoplay;
                                    let title = p.title.clone();
                                    let category = p.category.clone();
                                    let nlines = p.items.len();
                                    rsx! {
                                        button {
                                            class: if current { "recipe-row is-current" } else { "recipe-row" },
                                            r#type: "button",
                                            onclick: {
                                                let pid = pid.clone();
                                                let title_load = title.clone();
                                                move |_| {
                                                    let p = data::preset(&pid).or_else(|| data::presets().first());
                                                    if let Some(p) = p {
                                                        let loaded = load_preset_into(
                                                            &pid,
                                                            items,
                                                            preset_id,
                                                            edited,
                                                            view,
                                                            show_grid,
                                                            playing,
                                                            dirs,
                                                            color_open,
                                                            settings_open,
                                                        );
                                                        if loaded {
                                                            ctx.notify(format!(
                                                                "Loaded “{}” — edit any line to make it yours",
                                                                p.title
                                                            ));
                                                        }
                                                    }
                                                    let _ = &title_load;
                                                    menu_open.set(false);
                                                }
                                            },
                                            span { class: "recipe-ico", style: "--c:{c};", span { "{glyph}" } }
                                            span { class: "recipe-copy",
                                                strong { "{title}" }
                                                small { "{category} · {nlines} lines" }
                                            }
                                            if autoplay { span { class: "recipe-live", "live" } }
                                        }
                                    }
                                }
                            }
                        }
                        button {
                            class: "recipes-all",
                            r#type: "button",
                            onclick: move |_| {
                                menu_open.set(false);
                                ctx.navigate("#/library");
                            },
                            "Browse the full recipe library "
                            span { dangerous_inner_html: "{icon_svg(\"arrowRight\", 15.0)}" }
                        }
                    }
                }
                div { class: "canvas-hint", id: "canvas-hint",
                    span { class: "hint-dot" }
                    span { id: "canvas-hint-text", "{hint_text}" }
                }
                div { class: "canvas-dock",
                    div { class: "cursor-readout", id: "cursor-readout",
                        span { "x" }
                        " {cursor_txt.0} "
                        i { "·" }
                        span { "y" }
                        " {cursor_txt.1} "
                    }
                    div {
                        class: "{transport_class}",
                        button {
                            id: "play-btn",
                            class: "transport-btn",
                            r#type: "button",
                            disabled: !has_animated,
                            title: if has_animated { "Play / pause animation (Space)" } else { "No animated slider yet — open a slider’s settings to animate it" },
                            onclick: move |_| {
                                if animated_direct_items(&items.read()) {
                                    playing.set(!playing());
                                }
                            },
                            span { dangerous_inner_html: "{play_icon}" }
                        }
                        span { class: "transport-label", id: "play-label",
                            if !has_animated { "Static" } else if playing_now { "Pause" } else { "Play" }
                        }
                    }
                    div { class: "scale-readout", id: "scale-readout", "{pct}%" }
                }
            }
        }

        if help_now {
            div { class: "modal-overlay", onclick: move |_| help_open.set(false),
                div { class: "modal-card modal-help", onclick: move |e| e.stop_propagation(),
                    header { class: "help-head",
                        div {
                            div { class: "eyebrow", "FIELD GUIDE" }
                            h2 { "How MathNX works" }
                        }
                        button {
                            class: "icon-close",
                            r#type: "button",
                            aria_label: "Close help",
                            onclick: move |_| help_open.set(false),
                            span { dangerous_inner_html: "{icon_svg(\"x\", 18.0)}" }
                        }
                    }
                    div { class: "help-tabs", role: "tablist",
                        button {
                            class: if help_tab() == "shortcuts" { "help-tab is-active" } else { "help-tab" },
                            r#type: "button",
                            role: "tab",
                            onclick: move |_| help_tab.set("shortcuts".into()),
                            "Shortcuts"
                        }
                        button {
                            class: if help_tab() == "syntax" { "help-tab is-active" } else { "help-tab" },
                            r#type: "button",
                            role: "tab",
                            onclick: move |_| help_tab.set("syntax".into()),
                            "Graph syntax"
                        }
                    }
                    div { class: "help-body",
                        if help_tab() == "shortcuts" {
                            for (group, rows) in shortcuts_groups.iter() {
                                div { class: "help-group",
                                    h3 { "{group}" }
                                    div { class: "help-rows",
                                        for (title, desc) in rows.iter() {
                                            div { class: "help-row",
                                                span { class: "help-keys", kbd { "{title}" } }
                                                span { "{desc}" }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            div { class: "syntax-group",
                                h3 { "Functions of x" }
                                div { class: "syntax-row",
                                    code { "y = 2 sin(x) + 1" }
                                    code { "f(x) = x^2 / 3" }
                                    code { "x = y^2 - 2" }
                                }
                            }
                            div { class: "syntax-group",
                                h3 { "Equations & shading" }
                                div { class: "syntax-row",
                                    code { "x^2 + y^2 = 25" }
                                    code { "x^2/16 + y^2/9 <= 1" }
                                    code { "(x^2+y^2-1)^3 - x^2 y^3 = 0" }
                                }
                            }
                            div { class: "syntax-group",
                                h3 { "Parametric & polar" }
                                div { class: "syntax-row",
                                    code { "Orbit = (4 cos(t), 3 sin(t))" }
                                    code { "r = 3 cos(4θ)" }
                                    code { "P = (cos(3t), sin(2t))" }
                                }
                            }
                            div { class: "syntax-group",
                                h3 { "Points & shapes" }
                                div { class: "syntax-row",
                                    code { "A = (2, 1)" }
                                    code { "Circle(A, 1.5)" }
                                    code { "Polygon(A, B, C)" }
                                    code { "Segment(A, B)" }
                                    code { "Vector((0,0), (2,1))" }
                                    code { "Line(A, B)" }
                                    code { "Midpoint(A, B)" }
                                    code { "Intersection(Line(A,B), Line(C,D))" }
                                }
                            }
                            div { class: "syntax-group",
                                h3 { "Transform shapes" }
                                div { class: "syntax-row",
                                    code { "Rotate(Petal, 60°, O)" }
                                    code { "Translate(tri, (2, 1))" }
                                    code { "Reflect(tri, Line(A, B))" }
                                    code { "Scale(tri, 1.5, O)" }
                                }
                            }
                            div { class: "syntax-group",
                                h3 { "Sliders & animation" }
                                div { class: "syntax-row",
                                    code { "a = 2" }
                                    code { "b = 2a + 1" }
                                }
                                p { "Any plain number line becomes a slider — open its settings for range, speed, looping and animation." }
                            }
                            div { class: "syntax-group",
                                h3 { "Good to know" }
                                p { "Implicit multiplication: " code { "2x" } ", " code { "2(x+1)" } " · Powers: " code { "x^2" } " · Degrees: " code { "sin(30°)" } " · Constants & functions: " code { "pi" } ", " code { "e" } ", " code { "sqrt" } ", " code { "abs" } ", " code { "ln" } ", " code { "log" } ", " code { "floor" } "." }
                                p { "Drag any literal point like " code { "A = (2, 1)" } " directly on the canvas — dependent shapes, circles, lines, vectors and intersections update live while their formulas follow." }
                            }
                        }
                    }
                    footer { class: "help-foot",
                        span {
                            span { dangerous_inner_html: "{icon_svg(\"spark\", 15.0)}" }
                            " Tip: every recipe is just editable text — change a number and the whole system responds."
                        }
                        button { class: "btn btn-primary btn-sm", r#type: "button", onclick: move |_| help_open.set(false), "Got it" }
                    }
                }
            }
        }

        if confirm_now {
            div { class: "modal-overlay", onclick: move |_| confirm_new.set(false),
                div { class: "modal-card modal-confirm", onclick: move |e| e.stop_propagation(),
                    div { class: "confirm-card",
                        div { class: "confirm-icon", dangerous_inner_html: "{icon_svg(\"spark\", 22.0)}" }
                        h2 { "Start a blank graph?" }
                        p { "This clears the current expressions. If you loaded a recipe, you can bring it back any time from the recipe menu." }
                        div { class: "confirm-actions",
                            button { class: "btn btn-ghost", r#type: "button", onclick: move |_| confirm_new.set(false), "Keep editing" }
                            button {
                                class: "btn btn-primary",
                                r#type: "button",
                                onclick: move |_| {
                                    confirm_new.set(false);
                                    load_blank_into(items, preset_id, edited, view, show_grid, playing, dirs, focus_req, color_open, settings_open);
                                },
                                "Start fresh"
                            }
                        }
                    }
                }
            }
        }
    }
}
