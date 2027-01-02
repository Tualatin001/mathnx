//! Six training grounds: Function Forge, System Detective, Matrix Forge,
//! Number Line, Mental Math and Number Theory.
//!
//! All challenge definitions and metadata come from the canonical
//! `data/trainer_challenges.yaml` via `mathnx_content::trainer_challenges`.
//! The four visual trainers each have their own interactive Dioxus component
//! file (`trainer_*.rs`); Mental Math and Number Theory use the existing YAML
//! procedural templates through `mathnx_content::quiz::generate_quiz` while
//! preserving their speed-bonus/scratchpad and visual-lab structure.

use crate::state::{fresh_seed, AppCtx};
use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use mathnx_content::eval::eval_expr;
use mathnx_content::expr::{normalize_expr, Draw, ExtraDraw, GraphScene};
use mathnx_content::model::Task;
use mathnx_content::quiz::{generate_quiz, GenerateRequest};
use mathnx_content::trainer_challenges as tc;
use mathnx_content::trainer_challenges::TrainerMode;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;

#[path = "trainer_forge.rs"]
mod trainer_forge;
#[path = "trainer_matrix.rs"]
mod trainer_matrix;
#[path = "trainer_numberline.rs"]
mod trainer_numberline;
#[path = "trainer_systems.rs"]
mod trainer_systems;

pub(crate) const SVG_W: f64 = 900.0;
pub(crate) const SVG_H: f64 = 580.0;

// ── Session state shared by all six trainers ─────────────────────────────────

#[derive(Clone, Copy)]
pub(crate) struct TrainerSession {
    pub index: Signal<usize>,
    pub results: Signal<Vec<bool>>,
    pub streak: Signal<u32>,
    pub best_streak: Signal<u32>,
    pub xp_earned: Signal<u32>,
    pub finished: Signal<bool>,
    pub started_at: Signal<f64>,
    pub elapsed_secs: Signal<u32>,
}

pub(crate) fn use_trainer_session() -> TrainerSession {
    let now = crate::api::now_ms();
    TrainerSession {
        index: use_signal(|| 0usize),
        results: use_signal(Vec::<bool>::new),
        streak: use_signal(|| 0u32),
        best_streak: use_signal(|| 0u32),
        xp_earned: use_signal(|| 0u32),
        finished: use_signal(|| false),
        started_at: use_signal(move || now),
        elapsed_secs: use_signal(|| 0u32),
    }
}

impl TrainerSession {
    pub fn restart(&self) {
        let mut index = self.index;
        index.set(0);
        let mut results = self.results;
        results.set(Vec::new());
        let mut streak = self.streak;
        streak.set(0);
        let mut best = self.best_streak;
        best.set(0);
        let mut xp = self.xp_earned;
        xp.set(0);
        let mut finished = self.finished;
        finished.set(false);
        let mut started = self.started_at;
        started.set(crate::api::now_ms());
        let mut elapsed = self.elapsed_secs;
        elapsed.set(0);
    }

    pub fn correct_count(&self) -> usize {
        self.results.read().iter().filter(|v| **v).count()
    }

    pub fn record(&self, ctx: AppCtx, mode: &str, correct: bool, xp: u32) {
        let idx = *self.index.read();
        let mut results = self.results;
        let mut next = results.read().clone();
        while next.len() <= idx {
            next.push(false);
        }
        next[idx] = correct;
        results.set(next);

        let old_streak = *self.streak.read();
        let new_streak = if correct { old_streak + 1 } else { 0 };
        let mut streak = self.streak;
        streak.set(new_streak);
        if correct {
            let mut best = self.best_streak;
            if new_streak > *best.read() {
                best.set(new_streak);
            }
            let mut earned = self.xp_earned;
            let next_xp = *earned.read() + xp;
            earned.set(next_xp);
        }

        let day = ctx.day.read().clone();
        let mode_s = mode.to_string();
        let gained = if correct { xp } else { 0 };
        ctx.commit(move |s| {
            s.record_answer(&mode_s, correct, gained, &day);
            if correct {
                if let Some(entry) = s.modes.get_mut(&mode_s) {
                    if new_streak as u64 > entry.best {
                        entry.best = new_streak as u64;
                    }
                }
            }
        });
    }

    pub fn advance(&self) {
        let mut index = self.index;
        let next = *index.read() + 1;
        index.set(next);
    }

    pub fn finish(&self, ctx: AppCtx) {
        if *self.finished.read() {
            return;
        }
        let mut finished = self.finished;
        finished.set(true);
        let secs = ((crate::api::now_ms() - *self.started_at.read()) / 1000.0)
            .max(1.0)
            .round() as u32;
        let mut elapsed = self.elapsed_secs;
        elapsed.set(secs);
        ctx.commit(|s| s.record_session());
    }
}

/// Register a window-level keydown listener that cleans itself up on unmount.
pub(crate) fn use_keydown<F>(handler: F)
where
    F: FnMut(web_sys::KeyboardEvent) + 'static,
{
    let guard = use_hook(move || {
        let mut handler = handler;
        Rc::new(crate::api::listen_keydown(move |ev| handler(ev)))
    });
    use_drop({
        let guard = guard.clone();
        move || drop(guard)
    });
}

fn modal_open() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(".modal-overlay").ok().flatten())
        .is_some()
}

#[allow(dead_code)]
fn active_tag_is_button() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    doc.active_element()
        .map(|el| el.tag_name().eq_ignore_ascii_case("button"))
        .unwrap_or(false)
}

fn focus_element(id: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Ok(Some(el)) = doc.query_selector(&format!("#{id}")) {
            if let Some(he) = el.dyn_ref::<web_sys::HtmlElement>() {
                let _ = he.focus();
            }
        }
    }
}

fn mode_glyph(icon: &str) -> &'static str {
    match icon {
        "function" => "ƒ",
        "orbit" => "◉",
        "transform" => "⊞",
        "numberLine" => "↔",
        "calculator" => "∑",
        "shapes" => "◆",
        _ => "◆",
    }
}

pub(crate) fn session_top(
    ctx: AppCtx,
    meta: &TrainerMode,
    sess: &TrainerSession,
    total: usize,
) -> Element {
    let idx = *sess.index.read();
    let results = sess.results.read().clone();
    let finished = *sess.finished.read();
    let streak = *sess.streak.read();
    let xp = *sess.xp_earned.read();
    let correct = results.iter().filter(|v| **v).count();
    let label = if finished {
        format!("{correct} of {total} correct")
    } else {
        format!("Question {} of {total}", (idx + 1).min(total))
    };
    let glyph = mode_glyph(&meta.icon);
    let color = meta.color.clone();
    let eyebrow = meta.eyebrow.clone();
    let title = meta.title.clone();
    let mut segs = Vec::new();
    for i in 0..total {
        let cls = match results.get(i) {
            Some(true) => "seg is-correct",
            Some(false) => "seg is-wrong",
            None if i == idx && !finished => "seg is-current",
            _ => "seg",
        };
        segs.push(cls);
    }
    rsx! {
        header { class: "session-top", style: "--mode-accent:{color};",
            button {
                class: "session-back",
                title: "Back to Practice",
                onclick: move |_| ctx.navigate("#/practice"),
                "← Practice"
            }
            div { class: "session-id",
                span { class: "session-ico", "{glyph}" }
                div {
                    div { class: "eyebrow", "{eyebrow}" }
                    h1 { "{title}" }
                }
            }
            div { class: "session-progress-wrap",
                div { class: "seg-bar", "aria-hidden": "true",
                    for cls in segs.iter() {
                        span { class: "{cls}" }
                    }
                }
                span { class: "progress-label", "{label}" }
            }
            div { class: "session-stats",
                span {
                    class: if streak >= 2 { "session-stat streak is-lit" } else { "session-stat streak" },
                    title: "Current streak",
                    "🔥 {streak}"
                }
                span { class: "session-stat xp", title: "XP earned this round", "⚡ +{xp} XP" }
            }
        }
    }
}

pub(crate) fn feedback_card(
    correct: bool,
    title: String,
    body: String,
    extra: Option<String>,
) -> Element {
    let body_html = crate::state::tex_inline_html(&body);
    let extra_html = extra.map(|e| crate::state::tex_inline_html(&e));
    rsx! {
        div { class: if correct { "feedback-card is-correct" } else { "feedback-card is-wrong" },
            div { class: "feedback-head",
                span { class: "feedback-ico", if correct { "✓" } else { "✕" } }
                strong { "{title}" }
            }
            p { dangerous_inner_html: "{body_html}" }
            if let Some(eh) = extra_html {
                div { class: "feedback-extra", dangerous_inner_html: "{eh}" }
            }
        }
    }
}

pub(crate) fn summary_panel<F>(
    ctx: AppCtx,
    meta: &TrainerMode,
    sess: &TrainerSession,
    total: usize,
    subline: String,
    mut on_retry: F,
) -> Element
where
    F: FnMut() + 'static,
{
    let total = total.max(sess.results.read().len()).max(1);
    let correct = sess.correct_count();
    let accuracy = ((correct as f64 / total as f64) * 100.0).round() as u32;
    let xp = *sess.xp_earned.read();
    let elapsed = (*sess.elapsed_secs.read()).max(1);
    let best = *sess.best_streak.read();
    let time_str = if elapsed >= 60 {
        format!("{}m {}s", elapsed / 60, elapsed % 60)
    } else {
        format!("{elapsed}s")
    };
    let headline = if accuracy == 100 {
        "Flawless round."
    } else if accuracy >= 80 {
        "Beautifully done."
    } else if accuracy >= 55 {
        "Strong progress."
    } else {
        "Good effort — keep building."
    };
    let (day_streak, total_xp) = {
        let s = ctx.save.read();
        (s.day_streak, s.xp)
    };
    let action: Option<(&str, &str)> = match meta.mode.as_str() {
        "forge" => Some(("Open Graph Studio", "#/studio")),
        "systems" => Some(("Open the recipe library", "#/library")),
        "matrix" | "numberline" => Some(("Explore Transform Lab", "#/transform")),
        _ => None,
    };
    let color = meta.color.clone();
    rsx! {
        main { class: "session-main session-main-summary", style: "--mode-accent:{color};",
            div { class: "session-summary",
                div { class: "summary-ornament", "aria-hidden": "true",
                    span { class: "orb o1" }
                    span { class: "orb o2" }
                    span { class: "orb o3" }
                    span { class: "summary-medal", if accuracy >= 70 { "🏆" } else { "✦" } }
                }
                div { class: "eyebrow", "ROUND COMPLETE" }
                h2 { "{headline}" }
                p { class: "summary-sub", "{subline}" }
                div { class: "summary-stats",
                    div { strong { "{correct}" small { "/{total}" } } span { "correct" } }
                    div { strong { "{accuracy}" small { "%" } } span { "accuracy" } }
                    div { strong { "+{xp}" small { " XP" } } span { "earned" } }
                    div { strong { "{time_str}" } span { "time" } }
                }
                div { class: "summary-foot",
                    span { class: "summary-streak",
                        "🔥 Best run: {best} · Day streak: {day_streak} · Total: {total_xp} XP"
                    }
                }
                div { class: "summary-actions",
                    button {
                        class: "btn btn-ghost",
                        onclick: move |_| ctx.navigate("#/practice"),
                        "← Back to Practice"
                    }
                    if let Some((label, hash)) = action {
                        button {
                            class: "btn btn-dark",
                            onclick: move |_| ctx.navigate(hash),
                            "{label} ↗"
                        }
                    }
                    button { class: "btn btn-primary", onclick: move |_| on_retry(), "↺ Practice again" }
                }
            }
        }
    }
}

pub(crate) fn hint_box(text: String) -> Element {
    rsx! {
        div { class: "forge-hint",
            strong { "Hint: " }
            span { "{text}" }
        }
    }
}

// ── Shared camera, SVG and pointer helpers ───────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    pub cx: f64,
    pub cy: f64,
    pub scale: f64,
    pub w: f64,
    pub h: f64,
}

impl Camera {
    pub fn fit(view: (f64, f64, f64, f64), w: f64, h: f64, pad: f64) -> Self {
        let (xmin, xmax, ymin, ymax) = view;
        let iw = (w - 2.0 * pad).max(1.0);
        let ih = (h - 2.0 * pad).max(1.0);
        let scale = (iw / (xmax - xmin).max(1e-6))
            .min(ih / (ymax - ymin).max(1e-6))
            .clamp(2.0, 5000.0);
        Camera {
            cx: (xmin + xmax) / 2.0,
            cy: (ymin + ymax) / 2.0,
            scale,
            w,
            h,
        }
    }
    pub fn project(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.w / 2.0 + (x - self.cx) * self.scale,
            self.h / 2.0 - (y - self.cy) * self.scale,
        )
    }
    pub fn unproject(&self, px: f64, py: f64) -> (f64, f64) {
        (
            self.cx + (px - self.w / 2.0) / self.scale,
            self.cy - (py - self.h / 2.0) / self.scale,
        )
    }
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        (
            self.cx - self.w / (2.0 * self.scale),
            self.cx + self.w / (2.0 * self.scale),
            self.cy - self.h / (2.0 * self.scale),
            self.cy + self.h / (2.0 * self.scale),
        )
    }
    pub fn zoom_at(&mut self, factor: f64, px: f64, py: f64) {
        let before = self.unproject(px, py);
        self.scale = (self.scale * factor).clamp(3.0, 8000.0);
        let after = self.unproject(px, py);
        self.cx += before.0 - after.0;
        self.cy += before.1 - after.1;
    }
    pub fn zoom_by(&mut self, factor: f64) {
        self.zoom_at(factor, self.w / 2.0, self.h / 2.0);
    }
    pub fn pan_pixels(&mut self, dx: f64, dy: f64) {
        self.cx -= dx / self.scale;
        self.cy += dy / self.scale;
    }
}

pub(crate) fn nice_step(raw: f64) -> f64 {
    if !(raw > 0.0) || !raw.is_finite() {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let step = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    step * mag
}

pub(crate) fn fmt_tick(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 {
        "0".into()
    } else if (r - r.round()).abs() < 1e-9 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r}").replace('-', "−")
    }
}

pub(crate) fn fmt_digits(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let p = 10f64.powi(d as i32);
    let r = (v * p).round() / p;
    if r == 0.0 {
        return "0".into();
    }
    let mut s = format!("{:.*}", d, r);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s.replace('-', "−")
}

pub(crate) fn svg_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn svg_shell_start(clip_id: &str, class_extra: &str) -> String {
    format!(
        "<svg viewBox=\"0 0 {SVG_W} {SVG_H}\" class=\"trainer-svg {class_extra}\" xmlns=\"http://www.w3.org/2000/svg\" role=\"img\"><defs><clipPath id=\"{clip_id}\"><rect x=\"0\" y=\"0\" width=\"{SVG_W}\" height=\"{SVG_H}\" rx=\"14\"/></clipPath></defs><rect width=\"{SVG_W}\" height=\"{SVG_H}\" rx=\"14\" fill=\"var(--panel)\"/>"
    )
}

pub(crate) fn svg_grid(cam: &Camera, clip_id: &str, labels: bool) -> String {
    let (xmin, xmax, ymin, ymax) = cam.bounds();
    let major = nice_step(86.0 / cam.scale);
    let mant = major / 10f64.powf(major.log10().floor());
    let minor = major / if (mant - 2.0).abs() < 0.01 { 4.0 } else { 5.0 };
    let mut lines = String::new();
    let start_min_x = (xmin / minor).floor() * minor;
    let mut x = start_min_x;
    let mut guard = 0;
    while x <= xmax + minor * 0.5 && guard < 400 {
        guard += 1;
        let (px, _) = cam.project(x, 0.0);
        if px >= 0.0 && px <= cam.w {
            lines.push_str(&format!(
                "<line x1=\"{px:.1}\" y1=\"0\" x2=\"{px:.1}\" y2=\"{:.1}\" stroke=\"var(--line)\" stroke-opacity=\"0.42\" stroke-width=\"1\"/>",
                cam.h
            ));
        }
        x += minor;
    }
    let start_min_y = (ymin / minor).floor() * minor;
    let mut y = start_min_y;
    guard = 0;
    while y <= ymax + minor * 0.5 && guard < 400 {
        guard += 1;
        let (_, py) = cam.project(0.0, y);
        if py >= 0.0 && py <= cam.h {
            lines.push_str(&format!(
                "<line x1=\"0\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" stroke=\"var(--line)\" stroke-opacity=\"0.42\" stroke-width=\"1\"/>",
                cam.w
            ));
        }
        y += minor;
    }
    // Major grid lines.
    let mut x = (xmin / major).floor() * major;
    guard = 0;
    while x <= xmax + major * 0.5 && guard < 200 {
        guard += 1;
        if x.abs() > major * 1e-6 {
            let (px, _) = cam.project(x, 0.0);
            if px >= 0.0 && px <= cam.w {
                lines.push_str(&format!(
                    "<line x1=\"{px:.1}\" y1=\"0\" x2=\"{px:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-opacity=\"0.6\" stroke-width=\"1\"/>",
                    cam.h
                ));
            }
        }
        x += major;
    }
    let mut y = (ymin / major).floor() * major;
    guard = 0;
    while y <= ymax + major * 0.5 && guard < 200 {
        guard += 1;
        if y.abs() > major * 1e-6 {
            let (_, py) = cam.project(0.0, y);
            if py >= 0.0 && py <= cam.h {
                lines.push_str(&format!(
                    "<line x1=\"0\" y1=\"{py:.1}\" x2=\"{:.1}\" y2=\"{py:.1}\" stroke=\"var(--line-strong)\" stroke-opacity=\"0.6\" stroke-width=\"1\"/>",
                    cam.w
                ));
            }
        }
        y += major;
    }
    // Axes.
    let (ox, oy) = cam.project(0.0, 0.0);
    let show_x_axis = oy >= 0.0 && oy <= cam.h;
    let show_y_axis = ox >= 0.0 && ox <= cam.w;
    if show_x_axis {
        lines.push_str(&format!(
            "<line x1=\"0\" y1=\"{oy:.1}\" x2=\"{:.1}\" y2=\"{oy:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.5\"/>",
            cam.w
        ));
    }
    if show_y_axis {
        lines.push_str(&format!(
            "<line x1=\"{ox:.1}\" y1=\"0\" x2=\"{ox:.1}\" y2=\"{:.1}\" stroke=\"var(--line-strong)\" stroke-width=\"1.5\"/>",
            cam.h
        ));
    }
    if labels {
        let label_y = if show_x_axis {
            (oy + 15.0).clamp(14.0, cam.h - 6.0)
        } else if oy > cam.h {
            cam.h - 10.0
        } else {
            16.0
        };
        let mut x = (xmin / major).floor() * major;
        guard = 0;
        while x <= xmax + major * 0.5 && guard < 200 {
            guard += 1;
            if x.abs() > major * 1e-6 {
                let (px, _) = cam.project(x, 0.0);
                if px > 14.0 && px < cam.w - 14.0 {
                    lines.push_str(&format!(
                        "<text x=\"{px:.1}\" y=\"{label_y:.1}\" font-size=\"11\" font-weight=\"600\" fill=\"var(--muted)\" text-anchor=\"middle\">{}</text>",
                        svg_escape(&fmt_tick(x))
                    ));
                }
            }
            x += major;
        }
        let label_x = if show_y_axis {
            (ox - 8.0).clamp(26.0, cam.w - 26.0)
        } else if ox > cam.w {
            cam.w - 26.0
        } else {
            26.0
        };
        let anchor = if show_y_axis && ox >= 34.0 {
            "end"
        } else {
            "start"
        };
        let mut y = (ymin / major).floor() * major;
        guard = 0;
        while y <= ymax + major * 0.5 && guard < 200 {
            guard += 1;
            if y.abs() > major * 1e-6 {
                let (_, py) = cam.project(0.0, y);
                if py > 14.0 && py < cam.h - 10.0 {
                    lines.push_str(&format!(
                        "<text x=\"{label_x:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"600\" fill=\"var(--muted)\" text-anchor=\"{anchor}\">{}</text>",
                        py + 4.0,
                        svg_escape(&fmt_tick(y))
                    ));
                }
            }
            y += major;
        }
    }
    format!("<g clip-path=\"url(#{clip_id})\">{lines}</g>")
}

pub(crate) fn svg_draws(draws: &[Draw], cam: &Camera) -> String {
    let mut svg = String::new();
    for d in draws {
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
                    let (px, py) = cam.project(*x, *y);
                    if !px.is_finite()
                        || !py.is_finite()
                        || px < -2000.0
                        || px > cam.w + 2000.0
                        || py < -2000.0
                        || py > cam.h + 2000.0
                    {
                        pen_down = false;
                        continue;
                    }
                    if !pen_down {
                        path.push_str(&format!("M {px:.1} {py:.1}"));
                        pen_down = true;
                    } else {
                        path.push_str(&format!(" L {px:.1} {py:.1}"));
                    }
                }
                if path.is_empty() {
                    continue;
                }
                if *closed {
                    path.push_str(" Z");
                }
                let dash_attr = match dash {
                    Some(d) if !d.is_empty() => format!(
                        " stroke-dasharray=\"{}\"",
                        d.iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    _ => String::new(),
                };
                let fill_attr = if *fill {
                    format!("fill=\"{color}\" fill-opacity=\"0.16\"")
                } else {
                    "fill=\"none\"".into()
                };
                svg.push_str(&format!(
                    "<path d=\"{path}\" {fill_attr} stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash_attr}/>"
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
                let (px, py) = cam.project(*x, *y);
                if px < -20.0 || px > cam.w + 20.0 || py < -20.0 || py > cam.h + 20.0 {
                    continue;
                }
                svg.push_str(&format!(
                    "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{r:.1}\" fill=\"{color}\" stroke=\"var(--panel)\" stroke-width=\"1.5\"/>"
                ));
                if let Some(l) = label {
                    svg.push_str(&format!(
                        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"700\" fill=\"{color}\">{}</text>",
                        px + 8.0,
                        py - 7.0,
                        svg_escape(l)
                    ));
                }
            }
        }
    }
    svg
}

pub(crate) fn svg_extra_draws(draws: &[ExtraDraw], cam: &Camera) -> String {
    let mut svg = String::new();
    let dash_attr = |dash: &Option<Vec<f64>>| match dash {
        Some(d) if !d.is_empty() => format!(
            " stroke-dasharray=\"{}\"",
            d.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ),
        _ => String::new(),
    };
    for d in draws {
        match d {
            ExtraDraw::Segments {
                segments,
                color,
                width,
                dash,
            } => {
                let mut path = String::new();
                for ((x1, y1), (x2, y2)) in segments.iter() {
                    if !x1.is_finite() || !y1.is_finite() || !x2.is_finite() || !y2.is_finite() {
                        continue;
                    }
                    let (px1, py1) = cam.project(*x1, *y1);
                    let (px2, py2) = cam.project(*x2, *y2);
                    if !px1.is_finite() || !py1.is_finite() || !px2.is_finite() || !py2.is_finite()
                    {
                        continue;
                    }
                    path.push_str(&format!("M {px1:.1} {py1:.1} L {px2:.1} {py2:.1} "));
                }
                if path.is_empty() {
                    continue;
                }
                svg.push_str(&format!(
                    "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{}/>",
                    dash_attr(dash)
                ));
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
                    for i in 0..*cols {
                        if mask.get(j * *cols + i) != Some(&true) {
                            continue;
                        }
                        let wx = x0 + i as f64 * cw;
                        let wy = y0 + j as f64 * ch;
                        let (left, top) = cam.project(wx, wy + ch);
                        let (right, bottom) = cam.project(wx + cw, wy);
                        if !left.is_finite()
                            || !right.is_finite()
                            || !top.is_finite()
                            || !bottom.is_finite()
                        {
                            continue;
                        }
                        let w = (right - left).max(0.5);
                        let h = (bottom - top).max(0.5);
                        path.push_str(&format!(
                            "M {left:.1} {top:.1} h {w:.1} v {h:.1} h -{w:.1} Z "
                        ));
                    }
                }
                if !path.is_empty() {
                    svg.push_str(&format!(
                        "<path d=\"{path}\" fill=\"{color}\" fill-opacity=\"{opacity:.2}\" stroke=\"none\"/>"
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
                    continue;
                }
                let (ax, ay) = cam.project(a.0, a.1);
                let (bx, by) = cam.project(b.0, b.1);
                let dx = bx - ax;
                let dy = by - ay;
                let len = (dx * dx + dy * dy).sqrt();
                if !len.is_finite() || len < 1.5 {
                    continue;
                }
                let ux = dx / len;
                let uy = dy / len;
                let head = (len * 0.28).clamp(7.0, 13.0);
                let base_x = bx - ux * head;
                let base_y = by - uy * head;
                let wing = head * 0.46;
                svg.push_str(&format!(
                    "<g><path d=\"M {ax:.1} {ay:.1} L {base_x:.1} {base_y:.1}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{}/><polygon points=\"{bx:.1},{by:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{color}\"/></g>",
                    dash_attr(dash),
                    base_x - uy * wing,
                    base_y + ux * wing,
                    base_x + uy * wing,
                    base_y - ux * wing
                ));
            }
            ExtraDraw::Label { x, y, text, color } => {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (px, py) = cam.project(*x, *y);
                if px < -20.0 || px > cam.w + 20.0 || py < -20.0 || py > cam.h + 20.0 {
                    continue;
                }
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" font-weight=\"700\" fill=\"{color}\">{}</text>",
                    px + 8.0,
                    py - 7.0,
                    svg_escape(text)
                ));
            }
        }
    }
    svg
}

pub(crate) fn render_scene_layer(scene: &GraphScene, cam: &Camera, clip_id: &str) -> String {
    let mut body = String::new();
    body.push_str(&svg_extra_draws(&scene.extras_back, cam));
    body.push_str(&svg_draws(&scene.draws, cam));
    body.push_str(&svg_extra_draws(&scene.extras_front, cam));
    format!("<g clip-path=\"url(#{clip_id})\">{body}</g>")
}

pub(crate) fn sample_function_path(
    expr: &str,
    cam: &Camera,
    color: &str,
    width: f64,
    dash: Option<&str>,
) -> String {
    let norm = normalize_expr(expr);
    let (xmin, xmax, ymin, ymax) = cam.bounds();
    let xspan = (xmax - xmin).max(1e-6);
    let y_cap = (ymax - ymin).abs() * 30.0 + 50.0;
    let n = 360usize;
    let mut vars = BTreeMap::new();
    let mut path = String::new();
    let mut pen_down = false;
    let mut prev_y: Option<f64> = None;
    for i in 0..=n {
        let x = xmin + xspan * i as f64 / n as f64;
        vars.insert("x".to_string(), x);
        let y = eval_expr(&norm, &vars)
            .ok()
            .filter(|v| v.is_finite() && v.abs() < y_cap);
        match y {
            Some(y) => {
                if let Some(py) = prev_y {
                    if (y - py).abs() > (ymax - ymin).abs() * 3.0 {
                        pen_down = false;
                    }
                }
                let (px, py_s) = cam.project(x, y);
                if !px.is_finite() || !py_s.is_finite() {
                    pen_down = false;
                } else if !pen_down {
                    path.push_str(&format!("M {px:.1} {py_s:.1}"));
                    pen_down = true;
                } else {
                    path.push_str(&format!(" L {px:.1} {py_s:.1}"));
                }
                prev_y = Some(y);
            }
            None => {
                pen_down = false;
                prev_y = None;
            }
        }
    }
    if path.is_empty() {
        return String::new();
    }
    let dash_attr = dash
        .map(|d| format!(" stroke-dasharray=\"{d}\""))
        .unwrap_or_default();
    format!(
        "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash_attr}/>"
    )
}

pub(crate) fn svg_arrow(
    cam: &Camera,
    vx: f64,
    vy: f64,
    color: &str,
    width: f64,
    dashed: Option<&str>,
    head: f64,
) -> String {
    let (ox, oy) = cam.project(0.0, 0.0);
    let (tx, ty) = cam.project(vx, vy);
    let dx = tx - ox;
    let dy = ty - oy;
    let len = (dx * dx + dy * dy).sqrt();
    if !len.is_finite() || len < 1.5 {
        return String::new();
    }
    let ux = dx / len;
    let uy = dy / len;
    let h = head.min(len * 0.6).max(6.0);
    let bx = tx - ux * h;
    let by = ty - uy * h;
    let wing = h * 0.46;
    let dash_attr = dashed
        .map(|d| format!(" stroke-dasharray=\"{d}\""))
        .unwrap_or_default();
    format!(
        "<g><path d=\"M {ox:.1} {oy:.1} L {bx:.1} {by:.1}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\"{dash_attr}/><polygon points=\"{tx:.1},{ty:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{color}\"/></g>",
        bx - uy * wing,
        by + ux * wing,
        bx + uy * wing,
        by - ux * wing
    )
}

pub(crate) fn clip_line_to_view(
    px: f64,
    py: f64,
    dx: f64,
    dy: f64,
    bounds: (f64, f64, f64, f64),
) -> Option<((f64, f64), (f64, f64))> {
    let (xmin, xmax, ymin, ymax) = bounds;
    let mut t0 = f64::NEG_INFINITY;
    let mut t1 = f64::INFINITY;
    let mut clip = |p: f64, q: f64| -> bool {
        if p.abs() < 1e-14 {
            return q >= 0.0;
        }
        let r = -q / p;
        if p > 0.0 {
            if r > t0 {
                t0 = r;
            }
        } else if r < t1 {
            t1 = r;
        }
        t0 <= t1
    };
    if !clip(dx, px - xmin) {
        return None;
    }
    if !clip(-dx, xmax - px) {
        return None;
    }
    if !clip(dy, py - ymin) {
        return None;
    }
    if !clip(-dy, ymax - py) {
        return None;
    }
    if !t0.is_finite() || !t1.is_finite() || t0 > t1 {
        return None;
    }
    Some(((px + dx * t0, py + dy * t0), (px + dx * t1, py + dy * t1)))
}

fn local_point_from_raw(
    client_x: f64,
    client_y: f64,
    target: Option<web_sys::EventTarget>,
) -> Option<(f64, f64)> {
    let target = target?;
    let el: web_sys::Element = target.dyn_into().ok()?;
    let rect = el.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    // SVG viewBox uses the default xMidYMid meet letterboxing; map client
    // pixels into viewBox coordinates exactly.
    let scale = (rect.width() / SVG_W).min(rect.height() / SVG_H);
    if scale <= 0.0 || !scale.is_finite() {
        return None;
    }
    let rendered_w = SVG_W * scale;
    let rendered_h = SVG_H * scale;
    let off_x = (rect.width() - rendered_w) / 2.0;
    let off_y = (rect.height() - rendered_h) / 2.0;
    let x = (client_x - rect.left() - off_x) / scale;
    let y = (client_y - rect.top() - off_y) / scale;
    Some((x, y))
}

pub(crate) fn pointer_local(e: &PointerEvent) -> Option<(f64, f64)> {
    let raw = e.data().as_web_event();
    local_point_from_raw(
        raw.client_x() as f64,
        raw.client_y() as f64,
        raw.current_target().or_else(|| raw.target()),
    )
}

pub(crate) fn wheel_local(e: &WheelEvent) -> Option<(f64, f64)> {
    let raw = e.data().as_web_event();
    local_point_from_raw(
        raw.client_x() as f64,
        raw.client_y() as f64,
        raw.current_target().or_else(|| raw.target()),
    )
}

pub(crate) fn capture_pointer(e: &PointerEvent) {
    let raw = e.data().as_web_event();
    if let Some(target) = raw.current_target().or_else(|| raw.target()) {
        if let Ok(el) = target.dyn_into::<web_sys::Element>() {
            let _ = el.set_pointer_capture(raw.pointer_id());
        }
    }
}

pub(crate) fn release_pointer(e: &PointerEvent) {
    let raw = e.data().as_web_event();
    if let Some(target) = raw.current_target().or_else(|| raw.target()) {
        if let Ok(el) = target.dyn_into::<web_sys::Element>() {
            let _ = el.release_pointer_capture(raw.pointer_id());
        }
    }
}

pub(crate) fn wheel_delta_y(e: &WheelEvent) -> f64 {
    let raw = e.data().as_web_event();
    raw.delta_y()
}

// ── Procedural Mental Math & Number Theory (YAML template backed) ────────────

fn make_quiz_tasks(mode: &str, seed: &str) -> Vec<Task> {
    let total = tc::mode(mode).map(|m| m.total).unwrap_or(8);
    generate_quiz(&GenerateRequest {
        topic: Some(mode.to_string()),
        unit: None,
        level: Some(2),
        count: Some(total),
        seed: Some(seed.to_string()),
    })
}

const ROW_COLORS: [&str; 8] = [
    "#3B63F6", "#FF6B4A", "#0E9E7B", "#E29212", "#855CF8", "#E44C8C", "#0D9FBD", "#64748B",
];

fn prompt_numbers(prompt: &str) -> Vec<f64> {
    let mut nums = Vec::new();
    let chars: Vec<char> = prompt.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i].is_ascii_digit()
            || (chars[i] == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            if chars[i] == '-' {
                i += 1;
            }
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            if let Ok(v) = s.parse::<f64>() {
                nums.push(v);
            }
        } else {
            i += 1;
        }
    }
    nums
}

fn plain_prompt(prompt: &str) -> String {
    prompt
        .replace('$', "")
        .replace("\\times", "×")
        .replace("\\cdot", "·")
        .replace("\\div", "÷")
        .replace("\\left", "")
        .replace("\\right", "")
        .trim()
        .to_string()
}

fn viz_wrap(inner: &str, label: &str) -> String {
    format!(
        "<svg class=\"viz-svg\" viewBox=\"0 0 640 440\" role=\"img\" aria-label=\"{}\" preserveAspectRatio=\"xMidYMid meet\">{inner}</svg>",
        svg_escape(label)
    )
}

fn viz_text(x: f64, y: f64, content: &str, class: &str, extra: &str) -> String {
    format!(
        "<text x=\"{x:.1}\" y=\"{y:.1}\" class=\"{class}\" {extra}>{}</text>",
        svg_escape(content)
    )
}

fn mental_visual_svg(task: &Task, revealed: bool) -> String {
    let nums = prompt_numbers(&task.prompt);
    let prompt = plain_prompt(&task.prompt);
    let answer = task.answer.unwrap_or(f64::NAN);
    let is_mul = prompt.contains("\\times") || prompt.contains('×') || prompt.contains('*');
    if is_mul && nums.len() >= 2 {
        let a = nums[0];
        let b = nums[1];
        let rows = b.round().clamp(1.0, 12.0) as usize;
        let cols = a.round().clamp(1.0, 30.0) as usize;
        let mut g = viz_text(
            320.0,
            48.0,
            &format!("{rows} groups of {cols}"),
            "caption muted",
            "text-anchor=\"middle\"",
        );
        let area_w = 500.0;
        let area_h = 268.0;
        let gap = (area_w / cols.max(1) as f64)
            .min(area_h / rows.max(1) as f64)
            .min(17.0);
        let r = (gap * 0.3).clamp(2.1, 5.2);
        let gw = (cols - 1) as f64 * gap;
        let gh = (rows - 1) as f64 * gap;
        let left = 70.0 + (area_w - gw) / 2.0;
        let top = 82.0 + (area_h - gh) / 2.0;
        for ri in 0..rows {
            for ci in 0..cols {
                let cx = left + ci as f64 * gap;
                let cy = top + ri as f64 * gap;
                g.push_str(&format!(
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{}\"/>",
                    ROW_COLORS[ri % ROW_COLORS.len()]
                ));
            }
        }
        let cap = if revealed {
            format!(
                "{rows} × {cols} = {}",
                crate::trainers::fmt_digits(answer, 3)
            )
        } else {
            format!("{} dots in total — what is {rows} × {cols}?", rows * cols)
        };
        g.push_str(&viz_text(
            320.0,
            400.0,
            &cap,
            if revealed { "caption green" } else { "caption" },
            "text-anchor=\"middle\"",
        ));
        return viz_wrap(&g, &format!("Dot array with {rows} rows of {cols} dots"));
    }
    if nums.len() >= 2 {
        let a = nums[0];
        let b = nums[1];
        let is_sub = prompt.contains('-') || prompt.contains('−');
        let delta = if is_sub { -b } else { b };
        let end = if is_sub { a - b } else { a + b };
        let lo = 0.0f64.min(a).min(end);
        let hi = a.max(end).max(1.0);
        let hi = (hi / 10.0).ceil() * 10.0;
        let x0 = 64.0;
        let x1 = 588.0;
        let axis_y = 300.0;
        let map_x = |val: f64| x0 + ((val - lo) / (hi - lo).max(1e-6)) * (x1 - x0);
        let step = if hi <= 100.0 {
            10.0
        } else if hi <= 250.0 {
            20.0
        } else {
            50.0
        };
        let mut g = String::new();
        g.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"{axis_y}\" x2=\"{:.1}\" y2=\"{axis_y}\" class=\"s-ink axis-line\"/><path d=\"M{:.1} {axis_y} l-9 -5 v10 z\" class=\"ink\"/>",
            x0 - 12.0,
            x1 + 16.0,
            x1 + 16.0
        ));
        let mut t = lo;
        let mut guard = 0;
        while t <= hi + 1e-9 && guard < 100 {
            guard += 1;
            let x = map_x(t);
            g.push_str(&format!(
                "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" class=\"s-ink tick-line\"/>",
                axis_y - 7.0,
                axis_y + 7.0
            ));
            g.push_str(&viz_text(
                x,
                axis_y + 34.0,
                &fmt_tick(t),
                "mono muted tick-label",
                "text-anchor=\"middle\"",
            ));
            t += step;
        }
        let sx = map_x(a);
        let ex = map_x(end);
        let mx = (sx + ex) / 2.0;
        let lift = (46.0 + (ex - sx).abs() * 0.26).min(88.0);
        let cy = axis_y - 2.0 * lift;
        g.push_str(&format!(
            "<path d=\"M{sx:.1} {:.1} Q {mx:.1} {cy:.1} {ex:.1} {:.1}\" class=\"s-coral arc\"/>",
            axis_y - 14.0,
            axis_y - 14.0
        ));
        let dir = if ex >= sx { 1.0 } else { -1.0 };
        g.push_str(&format!(
            "<path d=\"M{ex:.1} {:.1} l{:.1} -7 l{:.1} 10 z\" class=\"coral\"/>",
            axis_y - 12.0,
            -11.0 * dir,
            4.0 * dir
        ));
        g.push_str(&viz_text(
            mx,
            axis_y - lift - 14.0,
            &format!(
                "{}{}",
                if delta >= 0.0 { "+" } else { "−" },
                fmt_tick(delta.abs())
            ),
            "mono coral arc-label",
            "text-anchor=\"middle\"",
        ));
        g.push_str(&format!(
            "<circle cx=\"{sx:.1}\" cy=\"{axis_y}\" r=\"8\" fill=\"#3B63F6\" stroke=\"var(--paper)\" stroke-width=\"3\"/>"
        ));
        g.push_str(&viz_text(
            sx,
            axis_y - 26.0,
            &fmt_tick(a),
            "mono blue start-label",
            "text-anchor=\"middle\"",
        ));
        let end_color = if revealed { "#0E9E7B" } else { "#E29212" };
        g.push_str(&format!(
            "<circle cx=\"{ex:.1}\" cy=\"{axis_y}\" r=\"9\" fill=\"{}\" stroke=\"{end_color}\" stroke-width=\"3.5\"/>",
            if revealed { end_color } else { "var(--paper)" }
        ));
        if !revealed {
            g.push_str(&viz_text(
                ex,
                axis_y,
                "?",
                "mono amber end-label",
                "text-anchor=\"middle\" dominant-baseline=\"central\"",
            ));
        } else {
            g.push_str(&viz_text(
                ex,
                axis_y - 26.0,
                &fmt_tick(answer),
                "mono green end-label",
                "text-anchor=\"middle\"",
            ));
        }
        g.push_str(&viz_text(
            320.0,
            52.0,
            &prompt,
            "mono muted top-expr",
            "text-anchor=\"middle\" font-size=\"26\"",
        ));
        let cap = if revealed {
            format!("Landed on {}", fmt_tick(answer))
        } else {
            format!(
                "Start at {}, then move {} {}",
                fmt_tick(a),
                fmt_tick(b),
                if delta > 0.0 { "right" } else { "left" }
            )
        };
        g.push_str(&viz_text(
            320.0,
            402.0,
            &cap,
            if revealed { "caption green" } else { "caption" },
            "text-anchor=\"middle\"",
        ));
        return viz_wrap(
            &g,
            &format!("Number line showing a jump from {a} by {delta}"),
        );
    }
    // Fallback card for any template shape we cannot diagram.
    let mut g = viz_text(
        320.0,
        80.0,
        &prompt,
        "mono muted top-expr",
        "text-anchor=\"middle\"",
    );
    g.push_str(&format!(
        "<rect x=\"170\" y=\"150\" width=\"300\" height=\"120\" rx=\"22\" class=\"soft\"/>"
    ));
    let fallback_ans = if revealed {
        task.display_answer()
    } else {
        "?".to_string()
    };
    g.push_str(&viz_text(
        320.0,
        210.0,
        &fallback_ans,
        "mono ink",
        "text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"36\"",
    ));
    g.push_str(&viz_text(
        320.0,
        330.0,
        task.title.as_str(),
        "caption muted",
        "text-anchor=\"middle\"",
    ));
    viz_wrap(&g, &task.title)
}

fn factor_list(mut n: i64) -> Vec<i64> {
    let mut out = Vec::new();
    let mut p = 2i64;
    while p * p <= n {
        while n % p == 0 {
            out.push(p);
            n /= p;
        }
        p += 1;
    }
    if n > 1 {
        out.push(n);
    }
    out
}

fn prime_color(p: i64) -> &'static str {
    match p {
        2 => "#3B63F6",
        3 => "#FF6B4A",
        5 => "#E29212",
        7 => "#855CF8",
        11 => "#0D9FBD",
        13 => "#E44C8C",
        17 => "#0E9E7B",
        _ => "#64748B",
    }
}

fn factor_string(factors: &[i64]) -> String {
    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for p in factors {
        *counts.entry(*p).or_insert(0) += 1;
    }
    counts
        .iter()
        .map(|(p, e)| {
            if *e == 1 {
                format!("{p}")
            } else {
                format!("{p}{}", superscript(*e))
            }
        })
        .collect::<Vec<_>>()
        .join(" × ")
}

fn superscript(n: usize) -> String {
    n.to_string()
        .chars()
        .map(|c| match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            _ => c,
        })
        .collect()
}

fn nt_visual_kind(task: &Task) -> &'static str {
    let title = task.title.to_lowercase();
    let prompt = task.prompt.to_lowercase();
    if title.contains("divisor") || title.contains("totient") {
        "factorwall"
    } else if title.contains("modular") || title.contains("remainder") || prompt.contains("equiv") {
        "clock"
    } else if title.contains("gcd") || title.contains("greatest common") {
        "tiles"
    } else {
        "factorwall"
    }
}

fn nt_visual_title(kind: &str) -> &'static str {
    match kind {
        "tiles" => "Prime factor tiles",
        "clock" => "Modular clock",
        "factorwall" => "Factor wall",
        _ => "Candidate cards",
    }
}

fn nt_visual_foot(kind: &str) -> &'static str {
    match kind {
        "tiles" => "Prime factors are the building blocks of gcd and lcm. The highlighted tiles appear after you answer.",
        "clock" => "Remainders are positions on a clock with m hours. Count clockwise from 0.",
        "factorwall" => "Prime factorisation unlocks divisor counting. The wall reveals after you answer.",
        _ => "Test each candidate — the cards flip to show why after you answer.",
    }
}

fn nt_visual_svg(task: &Task, revealed: bool) -> String {
    let kind = nt_visual_kind(task);
    let nums = prompt_numbers(&task.prompt);
    let answer = task.answer.unwrap_or(f64::NAN);
    match kind {
        "tiles" if nums.len() >= 2 => {
            let a = nums[0].round().max(1.0) as i64;
            let b = nums[1].round().max(1.0) as i64;
            let fa = factor_list(a);
            let fb = factor_list(b);
            let mut used = vec![false; fb.len()];
            let mut match_a = vec![false; fa.len()];
            let mut match_b = vec![false; fb.len()];
            if revealed {
                for (i, p) in fa.iter().enumerate() {
                    for (j, q) in fb.iter().enumerate() {
                        if !used[j] && p == q {
                            used[j] = true;
                            match_a[i] = true;
                            match_b[j] = true;
                            break;
                        }
                    }
                }
            }
            let mut g = viz_text(
                320.0,
                46.0,
                "Shared prime tiles build the GCD",
                "caption muted",
                "text-anchor=\"middle\"",
            );
            for (idx, (label, value, factors, matched)) in
                [("A", a, &fa, &match_a), ("B", b, &fb, &match_b)]
                    .into_iter()
                    .enumerate()
            {
                let y = 78.0 + idx as f64 * 136.0;
                g.push_str(&format!(
                    "<rect x=\"54\" y=\"{y}\" width=\"532\" height=\"118\" rx=\"18\" class=\"soft\"/>"
                ));
                let color = if idx == 0 { "#3B63F6" } else { "#FF6B4A" };
                g.push_str(&format!(
                    "<circle cx=\"102\" cy=\"{:.1}\" r=\"28\" fill=\"{color}\"/><text x=\"102\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" style=\"font-family:var(--font-sans);font-weight:800;font-size:17px;fill:#fff\">{label}</text>",
                    y + 59.0,
                    y + 60.0
                ));
                g.push_str(&format!(
                    "<text x=\"148\" y=\"{:.1}\" style=\"font-family:var(--font-mono);font-weight:700;font-size:24px;fill:var(--ink)\">{value}</text>",
                    y + 66.0
                ));
                for (i, p) in factors.iter().enumerate() {
                    let x = 244.0 + i as f64 * 50.0;
                    let ty = y + 38.0;
                    let dim = revealed && !matched[i];
                    g.push_str(&format!(
                        "<g opacity=\"{}\"><rect x=\"{x:.1}\" y=\"{ty:.1}\" width=\"42\" height=\"42\" rx=\"11\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" style=\"font-family:var(--font-mono);font-weight:700;font-size:17px;fill:#fff\">{p}</text>",
                        if dim { 0.26 } else { 1.0 },
                        prime_color(*p),
                        x + 21.0,
                        ty + 22.0
                    ));
                    if revealed && matched[i] {
                        g.push_str(&format!(
                            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"48\" height=\"48\" rx=\"14\" fill=\"none\" stroke=\"#0E9E7B\" stroke-width=\"3.5\"/>",
                            x - 3.0,
                            ty - 3.0
                        ));
                    }
                    g.push_str("</g>");
                }
            }
            if revealed {
                g.push_str(&format!(
                    "<rect x=\"200\" y=\"356\" width=\"240\" height=\"46\" rx=\"23\" fill=\"var(--emerald-soft)\" stroke=\"var(--emerald)\" stroke-width=\"1.6\"/>"
                ));
                g.push_str(&viz_text(
                    320.0,
                    380.0,
                    &format!("gcd = {}", fmt_tick(answer)),
                    "mono green result-label",
                    "text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"18\"",
                ));
            } else {
                g.push_str(&viz_text(
                    320.0,
                    380.0,
                    "Which prime tiles appear in both rows?",
                    "caption muted",
                    "text-anchor=\"middle\"",
                ));
            }
            viz_wrap(&g, &format!("Prime factor tiles for {a} and {b}"))
        }
        "clock" if !nums.is_empty() => {
            let m = if nums.len() >= 3 {
                nums[2].round().max(2.0) as i64
            } else if nums.len() >= 2 && task.title.to_lowercase().contains("inverse") {
                nums[0].round().max(2.0) as i64
            } else {
                nums[1].round().max(2.0) as i64
            };
            let m_eff = m.clamp(2, 24);
            let ans_i = ((answer.round() as i64) % m_eff + m_eff) % m_eff;
            let cx = 320.0;
            let cy = 218.0;
            let radius = 100.0;
            let mut g = viz_text(
                320.0,
                38.0,
                &format!("{m_eff}-hour clock"),
                "caption muted",
                "text-anchor=\"middle\"",
            );
            g.push_str(&format!(
                "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{radius}\" fill=\"var(--paper)\" class=\"s-line\" style=\"stroke-width:2\"/><circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"none\" class=\"s-line\" style=\"stroke-width:1;stroke-dasharray:2 7\"/>",
                radius - 14.0
            ));
            let pos = |i: i64, rad: f64| -> (f64, f64) {
                let a = -std::f64::consts::FRAC_PI_2
                    + (i as f64 * std::f64::consts::TAU) / m_eff as f64;
                (cx + rad * a.cos(), cy + rad * a.sin())
            };
            for i in 0..m_eff {
                let (px, py) = pos(i, radius);
                let active = revealed && i == ans_i;
                g.push_str(&format!(
                    "<circle cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"{}\" fill=\"{}\" style=\"stroke:{};stroke-width:2\"/>",
                    if active { 15.0 } else { 12.0 },
                    if active { "#0E9E7B" } else { "var(--panel)" },
                    if active { "#0E9E7B" } else { "var(--line-strong)" }
                ));
                g.push_str(&format!(
                    "<text x=\"{px:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"central\" style=\"font-family:var(--font-mono);font-weight:700;font-size:14px;fill:{}\">{i}</text>",
                    py + 0.5,
                    if active { "#fff" } else { "var(--ink)" }
                ));
            }
            g.push_str(&format!(
                "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"5\" fill=\"var(--ink)\"/>"
            ));
            if revealed {
                let (ex, ey) = pos(ans_i, radius - 20.0);
                g.push_str(&format!(
                    "<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{ex:.1}\" y2=\"{ey:.1}\" stroke=\"#FF6B4A\" stroke-width=\"4\" stroke-linecap=\"round\"/><circle cx=\"{ex:.1}\" cy=\"{ey:.1}\" r=\"7\" fill=\"#FF6B4A\"/>"
                ));
                g.push_str(&format!(
                    "<rect x=\"214\" y=\"356\" width=\"212\" height=\"42\" rx=\"21\" fill=\"var(--emerald-soft)\" stroke=\"var(--emerald)\" stroke-width=\"1.6\"/>"
                ));
                g.push_str(&viz_text(
                    320.0,
                    378.0,
                    &format!("remainder {}", fmt_tick(answer)),
                    "mono green result-label",
                    "text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"17\"",
                ));
            } else {
                g.push_str(&viz_text(
                    320.0,
                    392.0,
                    "Move clockwise from 0. Where do you land?",
                    "caption muted",
                    "text-anchor=\"middle\"",
                ));
            }
            viz_wrap(&g, &format!("Clock diagram with {m_eff} positions"))
        }
        _ => {
            let n = nums
                .first()
                .copied()
                .unwrap_or_else(|| {
                    if answer.is_finite() && answer > 0.0 {
                        answer
                    } else {
                        12.0
                    }
                })
                .round()
                .max(2.0) as i64;
            let fac = factor_list(n);
            let is_divisors = task.title.to_lowercase().contains("divisor");
            let is_totient = task.title.to_lowercase().contains("totient");
            let mut g = viz_text(
                320.0,
                44.0,
                if is_divisors || is_totient {
                    "Exponent counting wall"
                } else {
                    "Prime factor wall"
                },
                "caption muted",
                "text-anchor=\"middle\"",
            );
            g.push_str(
                "<rect x=\"238\" y=\"66\" width=\"164\" height=\"62\" rx=\"18\" class=\"soft\"/>",
            );
            g.push_str(&viz_text(
                320.0,
                98.0,
                &n.to_string(),
                "mono ink",
                "text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"32\" font-weight=\"700\"",
            ));
            let tile = 50.0;
            let gap = 9.0;
            let total_w = fac.len() as f64 * tile + (fac.len().saturating_sub(1)) as f64 * gap;
            let start_x = (640.0 - total_w) / 2.0;
            if revealed || !task.title.to_lowercase().contains("factorisation") {
                for (i, p) in fac.iter().enumerate() {
                    let x = start_x + i as f64 * (tile + gap);
                    g.push_str(&format!(
                        "<rect x=\"{x:.1}\" y=\"166\" width=\"50\" height=\"50\" rx=\"14\" fill=\"{}\"/><text x=\"{:.1}\" y=\"192\" text-anchor=\"middle\" dominant-baseline=\"central\" style=\"font-family:var(--font-mono);font-weight:700;font-size:20px;fill:#fff\">{p}</text>",
                        prime_color(*p),
                        x + 25.0
                    ));
                }
                let mut i = 0usize;
                while i < fac.len() {
                    let mut j = i;
                    while j + 1 < fac.len() && fac[j + 1] == fac[i] {
                        j += 1;
                    }
                    let e = j - i + 1;
                    let bx0 = start_x + i as f64 * (tile + gap);
                    let bx1 = start_x + j as f64 * (tile + gap) + tile;
                    if is_divisors || is_totient {
                        g.push_str(&format!(
                            "<path d=\"M{bx0:.1} 232 v8 h{:.1} v-8\" fill=\"none\" stroke=\"#E29212\" stroke-width=\"2.5\" stroke-linecap=\"round\"/>",
                            bx1 - bx0
                        ));
                        g.push_str(&viz_text(
                            (bx0 + bx1) / 2.0,
                            250.0,
                            &if e > 1 {
                                format!("{} repeated {e}×", fac[i])
                            } else {
                                format!("{}", fac[i])
                            },
                            "mono amber",
                            "text-anchor=\"middle\" font-size=\"13\"",
                        ));
                    }
                    i = j + 1;
                }
            } else {
                for i in 0..4 {
                    let x = (640.0 - (4.0 * 52.0 + 3.0 * 12.0)) / 2.0 + i as f64 * 64.0;
                    g.push_str(&format!(
                        "<rect x=\"{x:.1}\" y=\"166\" width=\"52\" height=\"52\" rx=\"14\" fill=\"var(--paper)\" stroke=\"var(--line-strong)\" stroke-width=\"2\" stroke-dasharray=\"5 5\"/><text x=\"{:.1}\" y=\"192\" text-anchor=\"middle\" dominant-baseline=\"central\" style=\"font-family:var(--font-mono);font-weight:700;font-size:20px;fill:var(--muted)\">?</text>",
                        x + 26.0
                    ));
                }
            }
            if revealed {
                let formula = if is_divisors {
                    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
                    for p in &fac {
                        *counts.entry(*p).or_insert(0) += 1;
                    }
                    format!(
                        "{} = {} divisors",
                        counts
                            .values()
                            .map(|e| format!("({} + 1)", e))
                            .collect::<Vec<_>>()
                            .join(" × "),
                        fmt_tick(answer)
                    )
                } else if is_totient {
                    format!("φ({n}) = {}", fmt_tick(answer))
                } else {
                    format!("{n} = {}", factor_string(&fac))
                };
                g.push_str(
                    "<rect x=\"120\" y=\"298\" width=\"400\" height=\"62\" rx=\"20\" fill=\"var(--emerald-soft)\" stroke=\"var(--emerald)\" stroke-width=\"1.6\"/>",
                );
                g.push_str(&viz_text(
                    320.0,
                    330.0,
                    &formula,
                    "mono green result-label",
                    "text-anchor=\"middle\" dominant-baseline=\"central\" font-size=\"17\"",
                ));
            } else {
                g.push_str(&viz_text(
                    320.0,
                    352.0,
                    &format!("Split {n} into prime factor tiles."),
                    "caption muted",
                    "text-anchor=\"middle\"",
                ));
            }
            viz_wrap(&g, &format!("Factor wall for {n}"))
        }
    }
}

fn keypad_digit(raw: String, key: &str, max_len: usize) -> String {
    match key {
        "C" => String::new(),
        "⌫" => {
            let mut s = raw;
            s.pop();
            s
        }
        k => {
            let mut s = raw;
            if s.len() < max_len {
                s.push_str(k);
            }
            s
        }
    }
}

#[component]
fn MentalView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("mental").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let base_xp = meta.xp;
    let sess = use_trainer_session();
    let seed0 = use_hook(fresh_seed);
    let mut seed = use_signal(|| seed0.clone());
    let mut tasks = use_signal(|| make_quiz_tasks("mental", &seed0));
    let mut answered = use_signal(|| false);
    let mut correct = use_signal(|| false);
    let mut speed_bonus = use_signal(|| false);
    let mut raw = use_signal(String::new);
    let mut elapsed_ms = use_signal(|| 0.0f64);
    let mut q_started = use_signal(crate::api::now_ms);
    let mut shake = use_signal(|| false);
    let mut hint_open = use_signal(|| false);

    // Timer updates the visual progress bar; the speed bonus itself is computed
    // from q_started at submission time (same 7-second rule as legacy).
    use_future(move || async move {
        loop {
            gloo_timers::future::TimeoutFuture::new(100).await;
            if *answered.read() || *sess.finished.read() {
                continue;
            }
            let v = crate::api::now_ms() - *q_started.read();
            elapsed_ms.set(v);
        }
    });

    // Focus the answer box when a fresh question appears (legacy auto-focus).
    use_effect(move || {
        let _ = *sess.index.read();
        if !answered() && !*sess.finished.read() {
            spawn(async move {
                gloo_timers::future::TimeoutFuture::new(30).await;
                focus_element("mental-input");
            });
        }
    });

    let current_task = {
        let idx = *sess.index.read();
        tasks.read().get(idx).cloned()
    };
    let Some(task) = current_task else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "No Mental Math questions available" } } } };
    };
    let is_answered = answered();
    let is_correct = correct();
    let bonus = speed_bonus();
    let elapsed = *elapsed_ms.read() / 1000.0;
    let raw_val = raw.read().clone();
    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let last = idx + 1 >= total;

    let submit = move || {
        if answered() || *sess.finished.read() {
            return;
        }
        let Some(task_now) = tasks.read().get(*sess.index.read()).cloned() else {
            return;
        };
        let text = raw.read().trim().to_string();
        if text.is_empty() {
            shake.set(true);
            return;
        }
        let val = text.parse::<f64>().ok();
        let expected = task_now.answer.unwrap_or(f64::NAN);
        let ok = val
            .map(|v| (v - expected).abs() <= task_now.tolerance().max(1e-9))
            .unwrap_or(false);
        let elapsed_s = ((crate::api::now_ms() - *q_started.read()) / 1000.0).max(0.0);
        elapsed_ms.set(elapsed_s * 1000.0);
        let fast = ok && elapsed_s < 7.0;
        let xp = if ok {
            base_xp + if fast { 5 } else { 0 }
        } else {
            0
        };
        correct.set(ok);
        speed_bonus.set(fast);
        answered.set(true);
        shake.set(false);
        sess.record(ctx, "mental", ok, xp);
    };

    let next = {
        move || {
            if !answered() || *sess.finished.read() {
                return;
            }
            if *sess.index.read() + 1 >= total {
                sess.finish(ctx);
            } else {
                sess.advance();
                answered.set(false);
                correct.set(false);
                speed_bonus.set(false);
                raw.set(String::new());
                elapsed_ms.set(0.0);
                q_started.set(crate::api::now_ms());
                shake.set(false);
                hint_open.set(false);
            }
        }
    };

    let submit_rc = Rc::new(RefCell::new(submit));
    let next_rc = Rc::new(RefCell::new(next));
    use_keydown({
        let submit_rc = submit_rc.clone();
        let next_rc = next_rc.clone();
        move |ev: web_sys::KeyboardEvent| {
            if modal_open() {
                return;
            }
            if ev.key() == "Enter" {
                ev.prevent_default();
                if answered() {
                    (next_rc.borrow_mut())();
                } else {
                    (submit_rc.borrow_mut())();
                }
            } else if ev.key().eq_ignore_ascii_case("h") {
                ev.prevent_default();
                hint_open.set(!hint_open());
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            let s = fresh_seed();
            seed.set(s.clone());
            tasks.set(make_quiz_tasks("mental", &s));
            sess.restart();
            answered.set(false);
            correct.set(false);
            speed_bonus.set(false);
            raw.set(String::new());
            elapsed_ms.set(0.0);
            q_started.set(crate::api::now_ms());
            shake.set(false);
            hint_open.set(false);
        }
    };

    let timer_pct = ((elapsed_ms() / 7000.0) * 100.0).clamp(0.0, 100.0);
    let timer_color = if elapsed_ms() < 7000.0 {
        "var(--emerald)"
    } else {
        "var(--coral)"
    };
    let ans_display = task.display_answer();
    let visual = mental_visual_svg(&task, is_answered);
    let foot = if is_answered {
        "Visual revealed — compare the picture with the number sentence."
    } else {
        "Picture the quantities first, then type your answer. The diagram reveals its result after you check."
    };
    let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "C", "0", "⌫"];
    let prompt_text = plain_prompt(&task.prompt);
    let explain = task.explain.clone();
    let title = task.title.clone();
    let hints = task.hints.clone();

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "Speed and accuracy grow together — a few fast rounds make the facts automatic.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "MENTAL SPRINT" }
                            h2 { class: "round-title", "{title}" }
                            if !is_answered {
                                p { class: "round-sub",
                                    "Work it out in your head. Beat 7 seconds for a "
                                    strong { "+5 speed bonus" }
                                    "."
                                }
                            }
                        }
                        div { class: if is_answered { "mental-card is-done" } else { "mental-card" },
                            if !is_answered {
                                div { class: "mental-timer", "aria-hidden": "true",
                                    span { class: "mental-timer-fill", style: "width:{timer_pct:.1}%;background:{timer_color};" }
                                }
                                div { class: "mental-expr", "{prompt_text}" }
                                label { class: "answer-box big-answer", r#for: "mental-input",
                                    span { class: "answer-eq", "=" }
                                    input {
                                        id: "mental-input",
                                        autofocus: true,
                                        class: if shake() { "answer-input is-shake" } else { "answer-input" },
                                        r#type: "text",
                                        inputmode: "numeric",
                                        autocomplete: "off",
                                        spellcheck: "false",
                                        placeholder: "?",
                                        "aria-label": "Your answer",
                                        value: "{raw_val}",
                                        oninput: move |e| {
                                            let clean: String = e.value().chars().filter(|c| c.is_ascii_digit()).take(7).collect();
                                            raw.set(clean);
                                            shake.set(false);
                                        },
                                    }
                                }
                                div { class: "keypad", "aria-label": "Number pad",
                                    for k in keys {
                                        {
                                            let k_owned = k.to_string();
                                            rsx! {
                                                button {
                                                    class: if k == "C" || k == "⌫" { "key key-util" } else { "key" },
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let mut r = raw;
                                                        let next = keypad_digit(r.read().clone(), &k_owned, 7);
                                                        r.set(next);
                                                        shake.set(false);
                                                        focus_element("mental-input");
                                                    },
                                                    "{k}"
                                                }
                                            }
                                        }
                                    }
                                }
                                button {
                                    class: "btn btn-primary btn-lg btn-block",
                                    onclick: {
                                        let submit_rc = submit_rc.clone();
                                        move |_| (submit_rc.borrow_mut())()
                                    },
                                    "Check answer "
                                    kbd { "Enter" }
                                }
                            } else {
                                div { class: "mental-expr",
                                    "{prompt_text} "
                                    span { class: if is_correct { "expr-answer green" } else { "expr-answer coral" }, "= {ans_display}" }
                                }
                                div { class: "result-pills",
                                    span { class: if is_correct { "pill pill-green" } else { "pill pill-coral" },
                                        if is_correct { "✓ Correct" } else { "✕ Not quite" }
                                    }
                                    span { class: "pill", "⏱ {elapsed:.1}s" }
                                    if bonus { span { class: "pill pill-amber", "⚡ +5 speed bonus" } }
                                }
                            }
                        }
                        if is_answered {
                            {feedback_card(is_correct, if is_correct { if bonus { "Quick and correct!".to_string() } else { "Correct!".to_string() } } else { format!("The answer is {ans_display}.") }, explain, None)}
                            button {
                                class: "btn btn-primary btn-lg btn-block",
                                onclick: {
                                    let next_rc = next_rc.clone();
                                    move |_| (next_rc.borrow_mut())()
                                },
                                if last { "See my results" } else { "Next question" }
                                " → "
                                kbd { "Enter" }
                            }
                        }
                        if !hints.is_empty() {
                            button {
                                class: "hint-link",
                                onclick: move |_| hint_open.set(!hint_open()),
                                if hint_open() { "Hide hint" } else { "Need a hint?" }
                            }
                        }
                        if hint_open() && !hints.is_empty() {
                            {hint_box(hints[0].clone())}
                        }
                        div { class: "round-foot-note",
                            "⌨ Type digits on your keyboard or tap the keypad. "
                            kbd { "Enter" }
                            " checks, then continues."
                        }
                    }
                    section { class: "session-stage",
                        div { class: "stage-paper mental-paper",
                            div { class: "stage-paper-head",
                                div {
                                    div { class: "eyebrow", "VISUAL SCRATCHPAD" }
                                    h3 { "See the structure" }
                                }
                                span { class: "stage-pill", "∑ {prompt_text}" }
                            }
                            div { class: "viz-wrap", dangerous_inner_html: "{visual}" }
                            div { class: "stage-paper-foot", "💡 {foot}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NumberTheoryView() -> Element {
    let ctx = use_context::<AppCtx>();
    let meta = tc::mode("numbertheory").cloned().unwrap_or_default();
    let total = meta.total.max(1);
    let xp = meta.xp;
    let sess = use_trainer_session();
    let seed0 = use_hook(fresh_seed);
    let mut seed = use_signal(|| seed0.clone());
    let mut tasks = use_signal(|| make_quiz_tasks("numbertheory", &seed0));
    let mut answered = use_signal(|| false);
    let mut correct = use_signal(|| false);
    let mut raw = use_signal(String::new);
    let mut chosen = use_signal(|| Option::<usize>::None);
    let mut chosen_text = use_signal(String::new);
    let mut shake = use_signal(|| false);
    let mut hint_open = use_signal(|| false);

    use_effect(move || {
        let _ = *sess.index.read();
        if !answered() && !*sess.finished.read() {
            spawn(async move {
                gloo_timers::future::TimeoutFuture::new(30).await;
                focus_element("nt-input");
            });
        }
    });

    let current_task = {
        let idx = *sess.index.read();
        tasks.read().get(idx).cloned()
    };
    let Some(task) = current_task else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "No Number Theory questions available" } } } };
    };
    let is_choice = task.is_choice();
    let is_answered = answered();
    let is_correct = correct();
    let raw_val = raw.read().clone();
    let idx = *sess.index.read();
    let finished = *sess.finished.read();
    let last = idx + 1 >= total;

    let submit_numeric = move || {
        if answered() || *sess.finished.read() {
            return;
        }
        let Some(task_now) = tasks.read().get(*sess.index.read()).cloned() else {
            return;
        };
        let text = raw.read().trim().to_string();
        if text.is_empty() {
            shake.set(true);
            return;
        }
        let val = text.parse::<f64>().ok();
        let expected = task_now.answer.unwrap_or(f64::NAN);
        let ok = val
            .map(|v| (v - expected).abs() <= task_now.tolerance().max(1e-9))
            .unwrap_or(false);
        correct.set(ok);
        chosen.set(None);
        chosen_text.set(text);
        answered.set(true);
        shake.set(false);
        sess.record(ctx, "numbertheory", ok, if ok { xp } else { 0 });
    };
    let submit_choice = move |i: usize| {
        if answered() || *sess.finished.read() {
            return;
        }
        let Some(task_now) = tasks.read().get(*sess.index.read()).cloned() else {
            return;
        };
        let ok = i == task_now.correct_index.unwrap_or(0);
        correct.set(ok);
        chosen.set(Some(i));
        chosen_text.set(
            task_now
                .options
                .get(i)
                .map(|o| o.label().to_string())
                .unwrap_or_default(),
        );
        answered.set(true);
        sess.record(ctx, "numbertheory", ok, if ok { xp } else { 0 });
    };
    let next = move || {
        if !answered() || *sess.finished.read() {
            return;
        }
        if *sess.index.read() + 1 >= total {
            sess.finish(ctx);
        } else {
            sess.advance();
            answered.set(false);
            correct.set(false);
            raw.set(String::new());
            chosen.set(None);
            chosen_text.set(String::new());
            shake.set(false);
            hint_open.set(false);
        }
    };
    let submit_numeric_rc = Rc::new(RefCell::new(submit_numeric));
    let submit_choice_rc = Rc::new(RefCell::new(submit_choice));
    let next_rc = Rc::new(RefCell::new(next));
    use_keydown({
        let submit_numeric_rc = submit_numeric_rc.clone();
        let submit_choice_rc = submit_choice_rc.clone();
        let next_rc = next_rc.clone();
        move |ev: web_sys::KeyboardEvent| {
            if modal_open() {
                return;
            }
            let key = ev.key();
            if key == "Enter" {
                ev.prevent_default();
                if answered() {
                    (next_rc.borrow_mut())();
                } else {
                    let is_choice_now = tasks
                        .read()
                        .get(*sess.index.read())
                        .map(|t| t.is_choice())
                        .unwrap_or(false);
                    if !is_choice_now {
                        (submit_numeric_rc.borrow_mut())();
                    }
                }
                return;
            }
            if key.eq_ignore_ascii_case("h") {
                ev.prevent_default();
                hint_open.set(!hint_open());
                return;
            }
            if !answered() {
                let Some(task_now) = tasks.read().get(*sess.index.read()).cloned() else {
                    return;
                };
                if task_now.is_choice() {
                    let lower = key.to_lowercase();
                    let mut pick_idx = None;
                    if let Some(ch) = lower.chars().next() {
                        if lower.chars().count() == 1 && ch.is_ascii_alphabetic() {
                            let li = (ch as u8).saturating_sub(b'a') as usize;
                            if li < task_now.options.len() {
                                pick_idx = Some(li);
                            }
                        } else if let Ok(n) = key.parse::<usize>() {
                            if n >= 1 && n <= task_now.options.len() {
                                pick_idx = Some(n - 1);
                            }
                        }
                    }
                    if let Some(i) = pick_idx {
                        ev.prevent_default();
                        (submit_choice_rc.borrow_mut())(i);
                    }
                }
            }
        }
    });

    let on_retry = {
        let sess = sess;
        move || {
            let s = fresh_seed();
            seed.set(s.clone());
            tasks.set(make_quiz_tasks("numbertheory", &s));
            sess.restart();
            answered.set(false);
            correct.set(false);
            raw.set(String::new());
            chosen.set(None);
            chosen_text.set(String::new());
            shake.set(false);
            hint_open.set(false);
        }
    };

    let kind = nt_visual_kind(&task);
    let visual = nt_visual_svg(&task, is_answered);
    let visual_title = nt_visual_title(kind);
    let visual_foot = nt_visual_foot(kind);
    let prompt_html = crate::state::tex_inline_html(&task.prompt);
    let answer_text = task.display_answer();
    let explain = task.explain.clone();
    let title = task.title.clone();
    let hints = task.hints.clone();
    let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "C", "0", "⌫"];
    let task_for_choice = task.clone();
    let feedback_title = if is_correct {
        "Correct!".to_string()
    } else if is_choice {
        format!(
            "The answer is {} — {}.",
            char::from(b'A' + task.correct_index.unwrap_or(0) as u8),
            task.options
                .get(task.correct_index.unwrap_or(0))
                .map(|o| o.label().to_string())
                .unwrap_or_default()
        )
    } else {
        format!("The answer is {answer_text}.")
    };
    let chosen_val = chosen();
    let answered_note = if is_correct {
        "✓ Correct".to_string()
    } else {
        format!("✕ You answered {}", chosen_text())
    };

    rsx! {
        div { class: "session-view trainer-session", style: "--mode-accent:{meta.color};",
            {session_top(ctx, &meta, &sess, total)}
            if finished {
                {summary_panel(ctx, &meta, &sess, total, "Number sense is built one “aha” at a time — revisit any pattern in the library or try again.".to_string(), on_retry)}
            } else {
                main { class: "session-main",
                    section { class: "session-panel",
                        div { class: "round-head",
                            div { class: "eyebrow", "NUMBER THEORY · QUESTION {idx + 1} OF {total}" }
                            h2 { class: "round-title", "{title}" }
                            if !is_answered {
                                p { class: "round-sub",
                                    if is_choice {
                                        "Pick the one that fits — the diagram unlocks once you answer."
                                    } else {
                                        "Type your answer, then press Enter."
                                    }
                                }
                            }
                        }
                        div { class: if is_answered { "nt-card is-done" } else { "nt-card" },
                            div { class: "nt-question", dangerous_inner_html: "{prompt_html}" }
                            if is_choice {
                                div { class: if is_answered { "choice-list is-answered" } else { "choice-list" },
                                    for (i, opt) in task_for_choice.options.iter().enumerate() {
                                        {
                                            let letter = char::from(b'A' + i as u8).to_string();
                                            let is_correct_opt = i == task_for_choice.correct_index.unwrap_or(0);
                                            if is_answered {
                                                let cls = if is_correct_opt {
                                                    "choice-btn is-correct"
                                                } else if chosen_val == Some(i) {
                                                    "choice-btn is-wrong"
                                                } else {
                                                    "choice-btn is-muted"
                                                };
                                                let mark = if is_correct_opt { "✓" } else if chosen_val == Some(i) { "✕" } else { "" };
                                                let opt_html = crate::state::tex_inline_html(opt.label());
                                                rsx! {
                                                    div { class: "{cls}",
                                                        span { class: "choice-letter", "{letter}" }
                                                        span { class: "choice-text", dangerous_inner_html: "{opt_html}" }
                                                        span { class: "choice-mark", "{mark}" }
                                                    }
                                                }
                                            } else {
                                                let sc = submit_choice_rc.clone();
                                                let opt_html = crate::state::tex_inline_html(opt.label());
                                                rsx! {
                                                    button {
                                                        class: "choice-btn",
                                                        r#type: "button",
                                                        onclick: move |_| (sc.borrow_mut())(i),
                                                        span { class: "choice-letter", "{letter}" }
                                                        span { class: "choice-text", dangerous_inner_html: "{opt_html}" }
                                                        span { class: "choice-key", "{i + 1}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if !is_answered {
                                label { class: "answer-box big-answer", r#for: "nt-input",
                                    span { class: "answer-eq", "=" }
                                    input {
                                        id: "nt-input",
                                        autofocus: true,
                                        class: if shake() { "answer-input is-shake" } else { "answer-input" },
                                        r#type: "text",
                                        inputmode: "numeric",
                                        autocomplete: "off",
                                        spellcheck: "false",
                                        placeholder: "?",
                                        "aria-label": "Your answer",
                                        value: "{raw_val}",
                                        oninput: move |e| {
                                            let clean: String = e.value().chars().filter(|c| c.is_ascii_digit()).take(8).collect();
                                            raw.set(clean);
                                            shake.set(false);
                                        },
                                    }
                                }
                                div { class: "keypad", "aria-label": "Number pad",
                                    for k in keys {
                                        {
                                            let k_owned = k.to_string();
                                            rsx! {
                                                button {
                                                    class: if k == "C" || k == "⌫" { "key key-util" } else { "key" },
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        let mut r = raw;
                                                        let next = keypad_digit(r.read().clone(), &k_owned, 8);
                                                        r.set(next);
                                                        shake.set(false);
                                                        focus_element("nt-input");
                                                    },
                                                    "{k}"
                                                }
                                            }
                                        }
                                    }
                                }
                                button {
                                    class: "btn btn-primary btn-lg btn-block",
                                    onclick: {
                                        let sc = submit_numeric_rc.clone();
                                        move |_| (sc.borrow_mut())()
                                    },
                                    "Check answer "
                                    kbd { "Enter" }
                                }
                            } else {
                                div { class: "result-pills single",
                                    span { class: if is_correct { "pill pill-green" } else { "pill pill-coral" },
                                        "{answered_note}"
                                    }
                                    span { class: "pill pill-strong", "Answer: {answer_text}" }
                                }
                            }
                        }
                        if is_answered {
                            {feedback_card(is_correct, feedback_title, explain, None)}
                            button {
                                class: "btn btn-primary btn-lg btn-block",
                                onclick: {
                                    let nc = next_rc.clone();
                                    move |_| (nc.borrow_mut())()
                                },
                                if last { "See my results" } else { "Next question" }
                                " → "
                                kbd { "Enter" }
                            }
                        }
                        if !hints.is_empty() {
                            button {
                                class: "hint-link",
                                onclick: move |_| hint_open.set(!hint_open()),
                                if hint_open() { "Hide hint" } else { "Need a hint?" }
                            }
                        }
                        if hint_open() && !hints.is_empty() {
                            {hint_box(hints[0].clone())}
                        }
                        div { class: "round-foot-note",
                            if is_choice {
                                "⌨ Use A–D or 1–4 to choose. Enter continues."
                            } else {
                                "⌨ Use your keyboard or the keypad. Enter checks, then continues."
                            }
                        }
                    }
                    section { class: "session-stage",
                        div { class: "stage-paper nt-paper",
                            div { class: "stage-paper-head",
                                div {
                                    div { class: "eyebrow", "NUMBER THEORY LAB" }
                                    h3 { "{visual_title}" }
                                }
                                span { class: "stage-pill", "◆ {title}" }
                            }
                            div { class: "viz-wrap", dangerous_inner_html: "{visual}" }
                            div { class: "stage-paper-foot", "💡 {visual_foot}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TrainerView(mode: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let Some(meta) = tc::mode(&mode).cloned() else {
        return rsx! {
            div { class: "page",
                div { class: "empty-panel",
                    h2 { "Unknown training ground" }
                    button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/practice"), "Back to Practice" }
                }
            }
        };
    };
    let _ = meta;
    match mode.as_str() {
        "forge" => rsx! { trainer_forge::ForgeView {} },
        "systems" => rsx! { trainer_systems::SystemsView {} },
        "matrix" => rsx! { trainer_matrix::MatrixView {} },
        "numberline" => rsx! { trainer_numberline::NumberLineView {} },
        "mental" => rsx! { MentalView {} },
        "numbertheory" => rsx! { NumberTheoryView {} },
        _ => {
            rsx! { div { class: "page", div { class: "empty-panel", h2 { "No tasks for this trainer yet" } } } }
        }
    }
}
