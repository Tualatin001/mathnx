//! Interactive Labs — 7 full Rust/SVG workbenches + canonical YAML drills
//! (161 tasks), mini-lessons, formula sheets, facts and animation folds.

#[path = "lab_complex.rs"]
mod lab_complex;
#[path = "lab_geometry.rs"]
mod lab_geometry;
#[path = "lab_graphs.rs"]
mod lab_graphs;
#[path = "lab_linearalgebra.rs"]
mod lab_linearalgebra;
#[path = "lab_numbertheory.rs"]
mod lab_numbertheory;
#[path = "lab_quaternion.rs"]
mod lab_quaternion;
#[path = "lab_trig.rs"]
mod lab_trig;

use crate::state::AppCtx;
use dioxus::prelude::*;
use mathnx_content::data;
pub use mathnx_content::lab_math::clamp;
use mathnx_content::labs::{check_lab_task, LabBank, LabTask};
use mathnx_content::tex_html::{render_inline, render_rich};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

// ───────────────────────────────────────────────────────────────────────────
// Shared helpers for lab workbenches
// ───────────────────────────────────────────────────────────────────────────

/// Unique SVG id source so repeated renders never duplicate ids.
pub fn next_uid() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// Numeric formatter mirroring the legacy `fmt()` helper.
pub fn fmt(v: f64, digits: usize) -> String {
    if !v.is_finite() {
        return "—".into();
    }
    let mut s = format!("{:.*}", digits, v);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s
    }
}

pub fn cm(v: (f64, f64)) -> String {
    format!("({}, {})", fmt(v.0, 2), fmt(v.1, 2))
}

pub fn c3(v: (f64, f64, f64)) -> String {
    format!("({}, {}, {})", fmt(v.0, 2), fmt(v.1, 2), fmt(v.2, 2))
}

pub fn svg_shell(id: &str, w: u32, h: u32, inner: &str) -> String {
    format!(
        "<svg id=\"{id}\" viewBox=\"0 0 {w} {h}\" role=\"img\" xmlns=\"http://www.w3.org/2000/svg\" class=\"lab-svg\">{inner}</svg>"
    )
}

/// Convert a browser pointer client coordinate to SVG viewBox coordinates.
pub fn view_point(client_x: f64, client_y: f64, el_id: &str, w: f64, h: f64) -> Option<(f64, f64)> {
    let doc = web_sys::window()?.document()?;
    let el = doc.get_element_by_id(el_id)?;
    let rect = el.get_bounding_client_rect();
    let rw = rect.width();
    let rh = rect.height();
    if rw <= 0.0 || rh <= 0.0 {
        return None;
    }
    Some((
        (client_x - rect.left()) * w / rw,
        (client_y - rect.top()) * h / rh,
    ))
}

pub fn pointer_client(evt: &PointerEvent) -> (f64, f64) {
    let p = evt.client_coordinates();
    (p.x, p.y)
}

pub fn active_text_input() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(el) = doc.active_element() else {
        return false;
    };
    let tag = el.tag_name();
    tag.eq_ignore_ascii_case("input")
        || tag.eq_ignore_ascii_case("textarea")
        || tag.eq_ignore_ascii_case("select")
}

pub fn active_drill_input() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(el) = doc.active_element() else {
        return false;
    };
    el.get_attribute("class")
        .map(|c| c.split_whitespace().any(|part| part == "drill-input"))
        .unwrap_or(false)
}

pub fn active_control() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(el) = doc.active_element() else {
        return false;
    };
    if el.has_attribute("disabled") {
        return false;
    }
    let tag = el.tag_name();
    if tag.eq_ignore_ascii_case("button") || tag.eq_ignore_ascii_case("a") {
        return true;
    }
    el.get_attribute("role")
        .map(|r| r.eq_ignore_ascii_case("button"))
        .unwrap_or(false)
}

pub fn has_modal_open() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(".modal-overlay").ok().flatten())
        .is_some()
}

/// Render an inline rich-text fragment through the shared TeX-HTML renderer.
#[allow(dead_code)]
pub fn rich_inline(text: &str) -> String {
    render_inline(text)
}

/// Render a block rich-text fragment through the shared TeX-HTML renderer.
#[allow(dead_code)]
pub fn rich_block(text: &str) -> String {
    render_rich(text)
}

#[component]
pub fn LabAnimFold(title: String, anim_id: String) -> Element {
    let anim_attr = anim_id.clone();
    let anim_prop = anim_id;
    rsx! {
        details { class: "nt-anim-fold lab-anim-fold", "data-lab-anim": "{anim_attr}",
            summary {
                span { class: "anim-fold-ico", "▶" }
                " Animated explanation · {title}"
            }
            div { class: "nt-anim-host",
                crate::animations::AnimationPlayer { id: anim_prop }
            }
        }
    }
}

#[component]
fn RichTextSimple(text: String) -> Element {
    let t = render_rich(&text);
    rsx! { div { class: "rich", dangerous_inner_html: "{t}" } }
}

// ───────────────────────────────────────────────────────────────────────────
// Labs hub
// ───────────────────────────────────────────────────────────────────────────

#[component]
pub fn LabsHub() -> Element {
    let ctx = use_context::<AppCtx>();
    let save = ctx.save.read().clone();
    let bank = LabBank::load();
    let labs = bank.labs();
    let total_solved: u64 = labs
        .iter()
        .map(|l| save.mode_solved(&format!("lab:{}", l.id)))
        .sum();
    rsx! {
        div { class: "page labs-page labs-hub",
            header { class: "quiet-head labs-quiet",
                div {
                    div { class: "eyebrow", span { class: "dot violet" } "INTERACTIVE LABS · YAML BANKS" }
                    h1 { "See the structure. " em { "Play with it." } }
                    p { "7 live workbenches with instant readouts, a collapsible mini-lesson and 161 drills." }
                }
                div { class: "quiet-head-side",
                    div { class: "mini-stat", strong { "{labs.len()}" } span { "labs" } }
                    div { class: "mini-stat", strong { "{total_solved}" } span { "drills solved" } }
                }
            }
            div { class: "labs-grid labs-quiet-grid",
                for (i, lab) in labs.iter().enumerate() {
                    {
                        let solved = save.mode_solved(&format!("lab:{}", lab.id));
                        let color = lab.color.clone().unwrap_or_else(|| "#7A54E8".into());
                        let tasks: usize = lab.categories.iter().map(|c| c.tasks.len()).sum();
                        let href = format!("#/labs/{}", lab.id);
                        let glyph = match lab.id.as_str() { "trig" => "∿", "complex" => "◉", "quaternion" => "◈", "geometry" => "△", "graphs" => "⬡", "numbertheory" => "⟳", _ => "▱" };
                        let preview = lab_preview_svg(&lab.id);
                        rsx! {
                            article { class: "lab-card lab-quiet-card", style: "--lc:{color}; --i:{i};", "data-lab": "{lab.id}",
                                div { class: "lab-card-top lqc-top",
                                    span { class: "lab-ico lqc-ico", "{glyph}" }
                                    span { class: "lab-preview lqc-preview", dangerous_inner_html: "{preview}" }
                                }
                                h2 { "{lab.title}" }
                                div { class: "lab-tagline lqc-tagline", "{lab.tagline}" }
                                div { class: "lab-foot lqc-foot",
                                    span { class: "lab-solved lqc-solved", if solved > 0 { "{solved}/{tasks} solved" } else { "{tasks} drills · new" } }
                                    a { class: "lab-open", href: "{href}", "Open lab →" }
                                }
                            }
                        }
                    }
                }
            }
            footer { class: "source-note", "Source: " code { "data/labs.yaml" } " + " code { "data/lab_lessons.yaml" } " · 161 drills across 7 workbenches" }
        }
    }
}

fn lab_preview_svg(id: &str) -> String {
    let body = match id {
        "trig" => {
            r##"<line x1="16" y1="62" x2="204" y2="62" class="pv-axis"/><path d="M16 62 C40 8, 62 8, 86 62 S132 116, 156 62 S196 24, 204 46" fill="none" class="pv-curve" style="stroke:#3B63F6"/><circle cx="170" cy="50" r="28" fill="none" class="pv-soft" style="stroke:#3B63F6"/><line x1="170" y1="50" x2="190" y2="30" style="stroke:#FF6B4A;stroke-width:2.4;stroke-linecap:round"/>"##
        }
        "complex" => {
            r##"<line x1="18" y1="62" x2="202" y2="62" class="pv-axis"/><line x1="110" y1="10" x2="110" y2="102" class="pv-axis"/><circle cx="110" cy="62" r="32" fill="none" class="pv-soft" style="stroke:#7A54E8"/><line x1="110" y1="62" x2="150" y2="40" style="stroke:#7A54E8;stroke-width:3;stroke-linecap:round"/><line x1="110" y1="62" x2="140" y2="84" style="stroke:#FF6B4A;stroke-width:2.4;stroke-linecap:round"/><line x1="110" y1="62" x2="82" y2="26" style="stroke:#0E9E7B;stroke-width:2.4;stroke-linecap:round"/>"##
        }
        "quaternion" => {
            r##"<circle cx="110" cy="58" r="30" fill="none" class="pv-soft" style="stroke:#D6820B"/><line x1="110" y1="58" x2="162" y2="42" style="stroke:#FF6B4A;stroke-width:3;stroke-linecap:round"/><line x1="110" y1="58" x2="70" y2="28" style="stroke:#3B63F6;stroke-width:3;stroke-linecap:round"/><path d="M156 50 Q136 16 82 30" fill="none" style="stroke:#0E9E7B;stroke-width:2.2;stroke-dasharray:4 4"/>"##
        }
        "geometry" => {
            r##"<polygon points="40,88 180,82 96,20" fill="rgba(14,158,123,.10)" style="stroke:#0E9E7B;stroke-width:2.5;stroke-linejoin:round"/><circle cx="106" cy="62" r="30" fill="none" style="stroke:#3B63F6;stroke-width:1.8;stroke-dasharray:4 4"/><line x1="96" y1="20" x2="112" y2="85" style="stroke:#FF6B4A;stroke-width:2.2"/>"##
        }
        "graphs" => {
            r##"<polygon points="110,20 172,54 172,88 110,84 48,88 48,54" fill="rgba(13,159,189,.10)" style="stroke:#0D9FBD;stroke-width:2.4;stroke-linejoin:round"/><line x1="110" y1="20" x2="110" y2="84" style="stroke:#0D9FBD;stroke-width:2"/><line x1="48" y1="54" x2="172" y2="54" style="stroke:#0D9FBD;stroke-width:2"/><text x="16" y="106" style="font:700 9px 'JetBrains Mono';fill:var(--muted)">V − E + F = 2</text>"##
        }
        "numbertheory" => {
            r##"<circle cx="110" cy="58" r="36" fill="none" style="stroke:#10B981;stroke-width:2"/><line x1="110" y1="22" x2="141" y2="40" style="stroke:#10B981;stroke-width:1.8"/><line x1="146" y1="58" x2="110" y2="58" style="stroke:#10B981;stroke-width:1.8"/><line x1="110" y1="94" x2="79" y2="76" style="stroke:#10B981;stroke-width:1.8"/><line x1="79" y1="76" x2="110" y2="22" style="stroke:#10B981;stroke-width:1.8"/><text x="110" y="62" text-anchor="middle" style="font:800 10px 'JetBrains Mono';fill:#10B981">×3</text>"##
        }
        _ => {
            r##"<g style="stroke:#FF6B4A;stroke-width:1.4;opacity:.35"><line x1="30" y1="88" x2="190" y2="20"/><line x1="70" y1="104" x2="198" y2="54"/><line x1="20" y1="42" x2="162" y2="96"/></g><polygon points="72,78 132,50 166,82 106,106" fill="rgba(255,107,74,.14)" style="stroke:#FF6B4A;stroke-width:2.2;stroke-linejoin:round"/><line x1="72" y1="78" x2="132" y2="50" style="stroke:#FF6B4A;stroke-width:3;stroke-linecap:round"/><line x1="72" y1="78" x2="106" y2="106" style="stroke:#0E9E7B;stroke-width:3;stroke-linecap:round"/>"##
        }
    };
    format!("<svg viewBox=\"0 0 220 112\" aria-hidden=\"true\">{body}</svg>")
}

// ───────────────────────────────────────────────────────────────────────────
// Lab view shell
// ───────────────────────────────────────────────────────────────────────────

#[component]
pub fn LabView(id: String) -> Element {
    let ctx = use_context::<AppCtx>();
    let bank = LabBank::load();
    let Some(lab) = bank.get(&id).cloned() else {
        return rsx! { div { class: "page", div { class: "empty-panel", h2 { "Lab not found" } button { class: "btn btn-primary", onclick: move |_| ctx.navigate("#/labs"), "All labs" } } } };
    };
    let accent = lab.color.clone().unwrap_or_else(|| "#7A54E8".into());
    let lesson = data::lab_lessons().get(&id).cloned();
    let mut cat_idx = use_signal(|| 0usize);
    let active_task = use_signal(|| Option::<LabTask>::None);
    let cats = lab.categories.clone();
    let ci = cat_idx().min(cats.len().saturating_sub(1));
    let active_cat = cats
        .get(ci)
        .cloned()
        .unwrap_or_else(|| mathnx_content::labs::LabCategory {
            id: String::new(),
            title: String::new(),
            tasks: vec![],
        });
    let lab_id_work = id.clone();
    let accent_drill = accent.clone();
    let cats_id = match id.as_str() {
        "trig" => "trig-cats",
        "complex" => "cx-cats",
        "quaternion" => "qt-cats",
        "geometry" => "geo-cats",
        "graphs" => "gr-cats",
        "numbertheory" => "nt-cats",
        "linearalgebra" => "la-cats",
        _ => "lab-cats",
    };
    let cats_class = if cats.len() >= 4 {
        "lab-cats four"
    } else {
        "lab-cats"
    };
    let refs_class = if id == "numbertheory" {
        "lab-refs nt-facts-section"
    } else {
        "lab-refs"
    };
    let facts_grid_class = if id == "numbertheory" {
        "facts-grid nt-facts-grid"
    } else {
        "facts-grid"
    };
    let fact_card_class = if id == "numbertheory" {
        "fact-card nt-fact-card"
    } else {
        "fact-card"
    };
    let full_lesson = match id.as_str() {
        "complex" => Some("complex-euler"),
        "quaternion" => Some("quaternion-rotation"),
        "geometry" => Some("geometry-pythagoras"),
        "graphs" => Some("graphs-euler"),
        "numbertheory" => Some("nt-modular"),
        "linearalgebra" => Some("la-eigen"),
        _ => None,
    };

    // Esc returns to the Labs hub unless a modal is open.
    let key_guard = use_hook(move || {
        std::rc::Rc::new(crate::api::listen_keydown(
            move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                    return;
                }
                if ev.key() == "Escape" && !has_modal_open() {
                    ctx.navigate("#/labs");
                }
            },
        ))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    rsx! {
        div { class: "page lab-view", style: "--lc:{accent};",
            header { class: "lab-top",
                button { class: "btn-quiet", id: "lab-back", onclick: move |_| ctx.navigate("#/labs"), "← Labs" }
                div { class: "lab-title",
                    span { class: "lab-ico", match id.as_str() { "trig" => "∿", "complex" => "◉", "quaternion" => "◈", "geometry" => "△", "graphs" => "⬡", "numbertheory" => "⟳", _ => "▱" } }
                    div { div { class: "eyebrow", "{lab.eyebrow}" } h1 { "{lab.title}" } }
                }
                div { class: "lab-tagline", "{lab.tagline}" }
            }
            if let Some(l) = &lesson {
                details { class: "lab-lesson-fold",
                    summary {
                        span { class: "llf-label", "Mini-lesson" }
                        strong { "{l.title}" }
                        span { class: "llf-hint", "open for intuition, formulas, a worked example & pitfalls" }
                    }
                    div { class: "lab-lesson-body",
                        div { class: "llb-intro", dangerous_inner_html: "{render_rich(&l.intro)}" }
                        div { class: "llb-cols",
                            div { class: "llb-block",
                                div { class: "eyebrow", "BIG IDEAS" }
                                ul { for b in l.big_ideas.iter() { li { dangerous_inner_html: "{render_inline(b)}" } } }
                            }
                            div { class: "llb-block",
                                div { class: "eyebrow", "FORMULAS" }
                                div { class: "llb-formulas",
                                    for f in l.formulas.iter() { div { class: "llb-formula", dangerous_inner_html: "{render_inline(f)}" } }
                                }
                            }
                        }
                        div { class: "llb-cols",
                            div { class: "llb-block",
                                div { class: "eyebrow", "WORKED EXAMPLE · {l.example.title}" }
                                if !l.example.problem.is_empty() {
                                    p { class: "llb-intro", dangerous_inner_html: "{render_inline(&l.example.problem)}" }
                                }
                                ol { class: "llb-steps",
                                    for st in l.example.steps.iter() { li { dangerous_inner_html: "{render_inline(st)}" } }
                                }
                                if !l.example.answer.is_empty() {
                                    div { class: "answer-box", strong { dangerous_inner_html: "{render_inline(&l.example.answer)}" } }
                                }
                            }
                            div { class: "llb-block",
                                div { class: "eyebrow", "PITFALLS" }
                                ul { class: "llb-pitfalls",
                                    for p in l.pitfalls.iter() { li { dangerous_inner_html: "{render_inline(p)}" } }
                                }
                            }
                        }
                        div { class: "llb-full-link",
                            if let Some(full) = full_lesson {
                                a { class: "btn btn-dark btn-sm", href: "#/calculus/lessons/{full}", "Read the full deep-dive lesson →" }
                            } else {
                                span { class: "llb-full-note", "✓ Lab lesson card · use the workbench and drills below to practise." }
                            }
                        }
                    }
                }
            }
            div { class: "lab-layout",
                section { class: "lab-panel",
                    div { class: "{cats_class}", id: "{cats_id}", role: "tablist",
                        for (i, c) in cats.iter().enumerate() {
                            button {
                                class: if i == ci { "lab-cat is-active" } else { "lab-cat" },
                                role: "tab",
                                aria_selected: if i == ci { "true" } else { "false" },
                                onclick: move |_| cat_idx.set(i),
                                "{c.title}"
                            }
                        }
                    }
                    LabDrill {
                        key: "{id}-{ci}",
                        lab_id: id.clone(),
                        category_title: active_cat.title.clone(),
                        tasks: active_cat.tasks.clone(),
                        accent: accent_drill.clone(),
                        active_task: active_task,
                    }
                    if !lab.formulas.is_empty() {
                        div { class: "lab-formula-card",
                            div { class: "eyebrow", "FORMULA SHEET" }
                            div { class: "lab-formula-grid",
                                for f in lab.formulas.iter() {
                                    span { class: "formula-line", dangerous_inner_html: "{render_inline(f)}" }
                                }
                            }
                        }
                    }
                }
                { workbench(&lab_id_work, cat_idx, active_task) }
            }
            if !lab.facts.is_empty() {
                div { class: "{refs_class}",
                    section { class: "panel fact-sheet",
                        div { class: "eyebrow", "BEAUTIFUL FACTS" }
                        div { class: "{facts_grid_class}",
                            for f in lab.facts.iter() {
                                div { class: "{fact_card_class}",
                                    strong { "{f.title}" }
                                    p { dangerous_inner_html: "{render_inline(&f.body)}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn workbench(id: &str, cat_idx: Signal<usize>, active_task: Signal<Option<LabTask>>) -> Element {
    match id {
        "trig" => rsx! { lab_trig::TrigWorkbench { active_task } },
        "complex" => rsx! { lab_complex::ComplexWorkbench { active_task } },
        "quaternion" => rsx! { lab_quaternion::QuaternionWorkbench { active_task } },
        "geometry" => rsx! { lab_geometry::GeometryWorkbench { cat_idx, active_task } },
        "graphs" => rsx! { lab_graphs::GraphsWorkbench { active_task } },
        "numbertheory" => rsx! { lab_numbertheory::NumberTheoryWorkbench {} },
        "linearalgebra" => rsx! { lab_linearalgebra::LinearAlgebraWorkbench { active_task } },
        _ => {
            rsx! { section { class: "lab-stage", div { class: "empty-panel", "Workbench not available" } } }
        }
    }
}

// ───────────────────────────────────────────────────────────────────────────
// Drill runner — QWERTY field keys, H hints, empty fields = 0, second-miss
// worked solution, XP/store recording, Enter/Esc, responsive layout.
// ───────────────────────────────────────────────────────────────────────────

const FIELD_KEYS: [char; 16] = [
    'Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P', 'A', 'S', 'D', 'F', 'G', 'Z',
];
const FIELD_DIGITS: [char; 10] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'];

fn field_key_char(idx: usize) -> char {
    FIELD_KEYS.get(idx).copied().unwrap_or('?')
}

fn field_key_label(idx: usize) -> String {
    let key = field_key_char(idx);
    if let Some(d) = FIELD_DIGITS.get(idx) {
        format!("{key}/{d}")
    } else {
        key.to_string()
    }
}

fn field_index_for_key(key: &str) -> Option<usize> {
    let mut chars = key.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let up = ch.to_ascii_uppercase();
    if let Some(i) = FIELD_KEYS.iter().position(|k| *k == up) {
        return Some(i);
    }
    FIELD_DIGITS.iter().position(|k| *k == ch)
}

#[derive(Clone, Debug, PartialEq)]
struct DrillFeedback {
    ok: bool,
    title: String,
    body: String,
    solution: String,
    revealed: bool,
    xp: u32,
}

#[component]
fn LabDrill(
    lab_id: String,
    category_title: String,
    tasks: Vec<LabTask>,
    accent: String,
    active_task: Signal<Option<LabTask>>,
) -> Element {
    let ctx = use_context::<AppCtx>();
    let total = tasks.len();
    let first_task = tasks.first().cloned();
    let initial_fields = first_task
        .as_ref()
        .map(|t| {
            if t.qtype == "choice" {
                1
            } else {
                t.fields.len().max(1)
            }
        })
        .unwrap_or(1);
    let mut idx = use_signal(|| 0usize);
    let mut raws = use_signal(move || vec![String::new(); initial_fields]);
    let mut attempts = use_signal(|| 0u32);
    let mut phase = use_signal(|| 0u8); // 0 answering, 1 hint, 2 success
    let mut feedback = use_signal(|| Option::<DrillFeedback>::None);
    let mut revealed = use_signal(|| false);
    let mut last_xp = use_signal(|| 0u32);
    let mut failed = use_signal(Vec::<usize>::new);
    let mut solved_count = use_signal(|| 0usize);
    let mut streak = use_signal(|| 0u32);
    let mut hint_open = use_signal(|| false);

    if total == 0 {
        // Keep hook order stable: hooks above always run.
        return rsx! { div { class: "empty-panel", "No drills in this category." } };
    }
    let i = idx() % total;
    let task = tasks[i].clone();
    let is_choice = task.qtype == "choice";
    let fields: Vec<String> = if is_choice {
        Vec::new()
    } else if task.fields.is_empty() {
        vec!["answer".into()]
    } else {
        task.fields.clone()
    };
    let field_count = fields.len().max(1);
    let ph = phase();
    let fail_list = failed();
    let fb = feedback();
    let prompt = render_rich(&task.prompt);
    let accent_style = format!("--drill-accent:{accent};");
    let persisted_solved = ctx.save.read().mode_solved(&format!("lab:{lab_id}"));

    // Let an enclosing workbench (e.g. Linear Algebra) mirror the active task.
    let mut active_task_eff = active_task;
    let task_eff = task.clone();
    let idx_eff = idx;
    use_effect(move || {
        let _ = idx_eff();
        active_task_eff.set(Some(task_eff.clone()));
    });

    // Shared actions kept in Rc<RefCell<...>> so buttons and global keys agree.
    // They resolve the current task from the stable tasks list + index signal so
    // the global key listener keeps working after advancing to the next drill.
    let submit: Rc<RefCell<dyn FnMut(Option<String>)>> = {
        let tasks_submit = Rc::new(tasks.clone());
        let lab_id_submit = lab_id.clone();
        Rc::new(RefCell::new(move |raw_choice: Option<String>| {
            if phase() == 2 || tasks_submit.is_empty() {
                return;
            }
            let task_submit = tasks_submit[idx() % tasks_submit.len()].clone();
            let is_choice_now = task_submit.qtype == "choice";
            let answer_raw = if let Some(s) = raw_choice {
                s
            } else {
                let n = if is_choice_now {
                    1
                } else {
                    task_submit.fields.len().max(1)
                };
                let vals = raws();
                let mut parts: Vec<String> = (0..n)
                    .map(|fi| {
                        vals.get(fi)
                            .map(|s| s.trim().to_string())
                            .unwrap_or_default()
                    })
                    .map(|s| if s.is_empty() { "0".to_string() } else { s })
                    .collect();
                if parts.is_empty() {
                    parts.push("0".into());
                }
                parts.join(" ")
            };
            let check = check_lab_task(&task_submit, &answer_raw);
            if check.correct {
                let att = attempts();
                let first = att == 0;
                let xp = if first { 10 } else { 5 };
                last_xp.set(xp);
                phase.set(2);
                revealed.set(false);
                feedback.set(Some(DrillFeedback {
                    ok: true,
                    title: if first {
                        "Correct".into()
                    } else {
                        "Solved with the hint".into()
                    },
                    body: task_submit.explain.clone(),
                    solution: String::new(),
                    revealed: false,
                    xp,
                }));
                solved_count.set(solved_count() + 1);
                if first {
                    streak.set(streak() + 1);
                } else {
                    streak.set(0);
                }
                let day = ctx.day.read().clone();
                let mode = format!("lab:{lab_id_submit}");
                ctx.commit(|s| s.record_answer(&mode, true, xp, &day));
            } else {
                let att = attempts() + 1;
                attempts.set(att);
                if att >= 2 {
                    revealed.set(true);
                }
                phase.set(1);
                streak.set(0);
                let title = if att >= 2 {
                    "Worked answer".into()
                } else {
                    "Not quite".into()
                };
                let body = if att >= 2 {
                    format!("Correct answer: {}", check.expected_display)
                } else if !task_submit.hint.is_empty() {
                    task_submit.hint.clone()
                } else {
                    "Re-read the prompt and check one step before trying again.".into()
                };
                let solution = if att >= 2 {
                    task_submit.solution.clone()
                } else {
                    String::new()
                };
                feedback.set(Some(DrillFeedback {
                    ok: false,
                    title,
                    body,
                    solution,
                    revealed: att >= 2,
                    xp: 0,
                }));
                let day = ctx.day.read().clone();
                let mode = format!("lab:{lab_id_submit}");
                ctx.commit(|s| s.record_answer(&mode, false, 0, &day));
            }
        }))
    };

    let review: Rc<RefCell<dyn FnMut()>> = {
        let tasks_review = Rc::new(tasks.clone());
        let lab_id_review = lab_id.clone();
        Rc::new(RefCell::new(move || {
            if phase() != 1 || !revealed() || tasks_review.is_empty() {
                return;
            }
            let task_review = tasks_review[idx() % tasks_review.len()].clone();
            let day = ctx.day.read().clone();
            let mode = format!("lab:{lab_id_review}");
            ctx.commit(|s| s.record_answer(&mode, true, 5, &day));
            last_xp.set(5);
            phase.set(2);
            revealed.set(false);
            streak.set(0);
            feedback.set(Some(DrillFeedback {
                ok: true,
                title: "Solution reviewed".into(),
                body: task_review.explain.clone(),
                solution: task_review.solution.clone(),
                revealed: false,
                xp: 5,
            }));
            solved_count.set(solved_count() + 1);
        }))
    };

    let advance: Rc<RefCell<dyn FnMut()>> = {
        let tasks_adv = Rc::new(tasks.clone());
        Rc::new(RefCell::new(move || {
            if phase() != 2 {
                return;
            }
            let next_idx = idx() + 1;
            idx.set(next_idx);
            let next_task = &tasks_adv[next_idx % tasks_adv.len().max(1)];
            let n = if next_task.qtype == "choice" {
                1
            } else {
                next_task.fields.len().max(1)
            };
            raws.set(vec![String::new(); n]);
            attempts.set(0);
            phase.set(0);
            feedback.set(None);
            revealed.set(false);
            failed.set(Vec::new());
            last_xp.set(0);
            hint_open.set(false);
        }))
    };

    // Global drill keys: H hint, QWERTY field jumps, A–H/1–9 choices, Enter.
    let key_guard = {
        let tasks_key = Rc::new(tasks.clone());
        let submit_key = submit.clone();
        let review_key = review.clone();
        let advance_key = advance.clone();
        use_hook(move || {
            Rc::new(crate::api::listen_keydown(
                move |ev: web_sys::KeyboardEvent| {
                    if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                        return;
                    }
                    let key = ev.key();
                    if key == "Escape" || has_modal_open() {
                        return;
                    }
                    let ph_now = phase();
                    let typing = active_text_input();
                    let in_drill = active_drill_input();
                    if typing && !in_drill {
                        return;
                    }
                    let task_now = tasks_key
                        .get(idx() % tasks_key.len().max(1))
                        .cloned()
                        .unwrap_or_else(|| tasks_key[0].clone());
                    let is_choice_now = task_now.qtype == "choice";
                    let field_count_now = if is_choice_now {
                        1
                    } else {
                        task_now.fields.len().max(1)
                    };
                    if key == "Enter" {
                        if ph_now == 2 {
                            ev.prevent_default();
                            (advance_key.borrow_mut())();
                            return;
                        }
                        if is_choice_now {
                            return;
                        }
                        if ph_now == 0 || ph_now == 1 {
                            if active_control() && !in_drill {
                                return;
                            }
                            ev.prevent_default();
                            if revealed() && ph_now == 1 {
                                (review_key.borrow_mut())();
                            } else {
                                (submit_key.borrow_mut())(None);
                            }
                        }
                        return;
                    }
                    if key.eq_ignore_ascii_case("h") {
                        if ph_now != 2 && !task_now.hint.is_empty() {
                            ev.prevent_default();
                            hint_open.set(!hint_open());
                        }
                        return;
                    }
                    if key.chars().count() != 1 {
                        return;
                    }
                    let ch = key.chars().next().unwrap();
                    if is_choice_now {
                        if ph_now == 2 || active_control() || revealed() {
                            return;
                        }
                        let upper = ch.to_ascii_uppercase();
                        let mut pick: Option<usize> = None;
                        if ('A'..='H').contains(&upper) {
                            pick = Some((upper as u8 - b'A') as usize);
                        }
                        if ch.is_ascii_digit() {
                            let n = ch.to_digit(10).unwrap_or(0) as usize;
                            if (1..=9).contains(&n) {
                                pick = Some(n - 1);
                            }
                        }
                        if let Some(oi) = pick {
                            if oi < task_now.options.len() && !failed().contains(&oi) {
                                ev.prevent_default();
                                let is_correct = task_now.correct.unwrap_or(usize::MAX) == oi;
                                if !is_correct {
                                    failed.write().push(oi);
                                }
                                let letter = ((b'A' + oi as u8) as char).to_string();
                                (submit_key.borrow_mut())(Some(letter));
                            }
                        }
                        return;
                    }
                    if in_drill && ch.is_ascii_digit() {
                        return;
                    }
                    if let Some(fi) = field_index_for_key(&key) {
                        if fi < field_count_now && (ph_now == 0 || ph_now == 1) && !revealed() {
                            ev.prevent_default();
                            crate::api::focus_nth(".drill-input", fi);
                        }
                    }
                },
            ))
        })
    };
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    let submit_choice = submit.clone();
    let advance_click = advance.clone();
    let review_click = review.clone();
    let raws_now = raws();
    let phase_attr = if ph == 2 {
        "success"
    } else if ph == 1 {
        "hint"
    } else {
        "answering"
    };
    let auto_dot_style = if ph == 0 {
        format!("background:{accent};")
    } else {
        String::new()
    };
    let fb_cls = match &fb {
        Some(f) => {
            if f.ok {
                "drill-feedback is-ok"
            } else if f.revealed {
                "drill-feedback is-hint is-solution"
            } else {
                "drill-feedback is-hint"
            }
        }
        None => "",
    };

    rsx! {
        div {
            class: "drill-card",
            style: "{accent_style}",
            "data-phase": "{phase_attr}",
            div { class: "drill-top",
                span { class: "eyebrow", "{category_title.to_uppercase()} · {i + 1} / {total}" }
                span { class: "drill-score",
                    "✓ {persisted_solved} solved"
                    if solved_count() > 0 { " · {solved_count()} this session" }
                    if streak() > 1 { " · streak {streak()}" }
                }
            }
            div { class: "drill-prompt", dangerous_inner_html: "{prompt}" }
            if is_choice {
                div { class: "drill-choices", role: "group", aria_label: "Answer choices",
                    for (oi, opt) in task.options.iter().enumerate() {
                        {
                            let failed_o = fail_list.contains(&oi);
                            let correct_o = task.correct.unwrap_or(0) == oi;
                            let cls = if ph == 2 && correct_o { "drill-choice is-correct" }
                                else if failed_o { "drill-choice is-wrong" }
                                else if ph == 2 { "drill-choice is-muted" }
                                else { "drill-choice" };
                            let disabled = ph == 2 || failed_o || revealed();
                            let letter = char::from(b'A' + oi as u8).to_string();
                            let s = submit_choice.clone();
                            rsx! {
                                button {
                                    class: "{cls}", disabled,
                                    onclick: move |_| {
                                        if failed_o { return; }
                                        if !correct_o { failed.write().push(oi); }
                                        (s.borrow_mut())(Some(letter.clone()));
                                    },
                                    span { class: "drill-choice-key", "{letter}" }
                                    span { class: "drill-choice-text", dangerous_inner_html: "{render_inline(opt)}" }
                                    if ph == 2 && correct_o { span { class: "drill-choice-mark", "✓" } }
                                    else if failed_o { span { class: "drill-choice-mark", "✕" } }
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "drill-answer-row",
                    div { class: "drill-fields",
                        for (fi, field) in fields.iter().enumerate() {
                            {
                                let val = raws_now.get(fi).cloned().unwrap_or_default();
                                let kchar = field_key_char(fi).to_string();
                                let klab = field_key_label(fi);
                                let aria = format!("{} (shortcut {})", field, klab);
                                let placeholder = if fields.len() == 1 { "Your answer" } else { "" };
                                rsx! {
                                    span { class: "drill-field-wrap",
                                        span { class: "field-key", style: "background:{accent};", "{kchar}" }
                                        input {
                                            class: if attempts() > 0 && ph == 1 { "drill-input is-wrong" } else { "drill-input" },
                                            r#type: "text",
                                            inputmode: "decimal",
                                            autocomplete: "off",
                                            autocapitalize: "off",
                                            spellcheck: "false",
                                            placeholder: "{placeholder}",
                                            aria_label: "{aria}",
                                            "data-idx": "{fi}",
                                            "data-key": "{kchar}",
                                            disabled: ph == 2 || revealed(),
                                            value: "{val}",
                                            oninput: move |e| {
                                                let normalized = e.value().replace(['−', '–', '—'], "-");
                                                let cleaned: String = normalized.chars().filter(|c| {
                                                    c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | '/')
                                                }).collect();
                                                let mut v = raws.read().clone();
                                                if v.len() <= fi { v.resize(fi + 1, String::new()); }
                                                v[fi] = cleaned;
                                                raws.set(v);
                                            },
                                            onkeydown: move |e: KeyboardEvent| {
                                                if e.key() == Key::ArrowDown {
                                                    e.prevent_default();
                                                    crate::api::focus_nth(".drill-input", (fi + 1).min(field_count.saturating_sub(1)));
                                                } else if e.key() == Key::ArrowUp {
                                                    e.prevent_default();
                                                    crate::api::focus_nth(".drill-input", fi.saturating_sub(1));
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if ph != 2 && !revealed() {
                        {
                            let s = submit.clone();
                            rsx! {
                                button { class: "btn btn-primary check-btn", onclick: move |_| (s.borrow_mut())(None), "Check" }
                            }
                        }
                    }
                }
                div { class: "drill-autoline",
                    span { class: "auto-dot", style: "{auto_dot_style}" }
                    span {
                        if fields.len() > 1 {
                            "Q–{field_key_char(fields.len() - 1)} jump · empty fields = 0 · H hint · Enter check"
                        } else {
                            "Enter to check · empty = 0 · H hint"
                        }
                    }
                }
            }
            if ph != 2 && !revealed() {
                div { class: "drill-hint-row",
                    if !task.hint.is_empty() {
                        button {
                            class: "quiz-hint-btn",
                            onclick: move |_| hint_open.set(!hint_open()),
                            if hint_open() { "Hide hint" } else { "Need a hint?" } " " kbd { "H" }
                        }
                    }
                }
                if hint_open() && !task.hint.is_empty() {
                    div { class: "drill-hint-box", dangerous_inner_html: "{render_inline(&task.hint)}" }
                }
            }
            if let Some(f) = fb {
                div { class: "{fb_cls}",
                    div { class: "drill-fb-head",
                        span { class: "fb-ico", if f.ok { "✓" } else { "!" } }
                        strong { "{f.title}" }
                        if f.xp > 0 { span { class: "fb-xp", "+{f.xp} XP" } }
                        if f.ok { span { class: "fb-next", "Enter for next →" } }
                    }
                    if !f.body.is_empty() {
                        div { class: "drill-fb-body",
                            if f.revealed {
                                div { class: "drill-answer-reveal", dangerous_inner_html: "{render_inline(&f.body)}" }
                            } else { RichTextSimple { text: f.body.clone() } }
                        }
                    }
                    if !f.solution.is_empty() {
                        div { class: "drill-fb-solution",
                            span { class: "mini-label", "WORKED SOLUTION" }
                            RichTextSimple { text: f.solution.clone() }
                        }
                    }
                    if f.revealed && ph == 1 {
                        div { class: "reveal-actions",
                            {
                                let rc = review_click.clone();
                                rsx! {
                                    button {
                                        class: "btn btn-primary",
                                        onclick: move |_| (rc.borrow_mut())(),
                                        "Continue →"
                                    }
                                }
                            }
                        }
                    }
                    if f.ok && ph == 2 {
                        div { class: "next-row",
                            button {
                                class: "btn btn-primary next-btn",
                                onclick: move |_| (advance_click.borrow_mut())(),
                                if i + 1 >= total { "Practice again →" } else { "Next drill →" }
                                kbd { "Enter" }
                            }
                        }
                    }
                }
            }
        }
    }
}
