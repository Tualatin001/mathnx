//! Polymath — pure Rust + Dioxus/WASM STEM studio mounted at `#/polymath`.
//!
//! Self-contained module: own topbar/nav/theme, hash subroutes, versioned YAML
//! progress persistence, 14 SVG/DOM instruments and lesson player state machine.

pub mod lesson;
pub mod progress;
pub mod scenes;
pub mod ui;
pub mod views;

use crate::polymath::progress::{
    export_yaml, listen_hashchange, listen_keydown, load_progress, now_ms, save_progress, timeout,
    today_key, yesterday_key, ProgressData,
};
use crate::polymath::ui::icon_svg;
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use lattice_core::polymath::{learning_notes, sources};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PmRoute {
    Home,
    Explore,
    World(String),
    Lesson(String),
    Paths,
    Atlas,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PmModal {
    About,
    Reset,
}

pub fn parse_pm_hash(hash: &str) -> PmRoute {
    let raw = hash.trim_start_matches('#').trim_start_matches('/');
    let path = raw.split('?').next().unwrap_or("");
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let tail: &[&str] = if parts.first() == Some(&"polymath") {
        &parts[1..]
    } else {
        &parts[..]
    };
    match tail {
        [] | ["polymath"] => PmRoute::Home,
        ["explore"] => PmRoute::Explore,
        ["world", id] => PmRoute::World((*id).to_string()),
        ["lesson", id] => PmRoute::Lesson((*id).to_string()),
        ["paths"] => PmRoute::Paths,
        ["atlas"] => PmRoute::Atlas,
        ["notes"] => PmRoute::Notes,
        _ => PmRoute::Home,
    }
}

pub fn hash_for(path: &str) -> String {
    if path.starts_with('#') {
        path.to_string()
    } else if path.is_empty() {
        "#/polymath".into()
    } else {
        format!("#/polymath/{}", path.trim_start_matches('/'))
    }
}

pub fn current_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

pub fn scroll_top() {
    if let Some(win) = web_sys::window() {
        win.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

fn scroll_to_spark() {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id("pm-spark") {
            let _ = el.scroll_into_view();
        }
    }
}

#[derive(Clone, Copy)]
pub struct PmCtx {
    pub progress: Signal<ProgressData>,
    pub route: Signal<PmRoute>,
    pub toast: Signal<Option<String>>,
    pub modal: Signal<Option<PmModal>>,
}

impl PmCtx {
    pub fn navigate(&self, hash: &str) {
        let target = if hash.starts_with('#') {
            hash.to_string()
        } else {
            format!("#/{}", hash.trim_start_matches('/'))
        };
        if let Some(win) = web_sys::window() {
            let _ = win.location().set_hash(target.trim_start_matches('#'));
        }
        let mut route = self.route;
        route.set(parse_pm_hash(&target));
        scroll_top();
    }

    pub fn open_modal(&self, kind: PmModal) {
        let mut modal = self.modal;
        modal.set(Some(kind));
    }

    pub fn close_modal(&self) {
        let mut modal = self.modal;
        modal.set(None);
    }

    pub fn go_spark(&self) {
        if matches!(self.route.read().clone(), PmRoute::Home) {
            scroll_to_spark();
        } else {
            self.navigate(&hash_for(""));
            spawn(async move {
                TimeoutFuture::new(180).await;
                scroll_to_spark();
            });
        }
    }

    pub fn notify(&self, msg: impl Into<String>) {
        let mut toast = self.toast;
        let msg = msg.into();
        toast.set(Some(msg.clone()));
        let msg_c = msg;
        timeout(2400, move || {
            if toast.read().as_deref() == Some(msg_c.as_str()) {
                let mut t = toast;
                t.set(None);
            }
        });
    }

    pub fn notify_after(&self, delay_ms: i32, msg: impl Into<String>) {
        let ctx = *self;
        let msg = msg.into();
        timeout(delay_ms, move || ctx.notify(msg));
    }

    pub fn persist(&self) {
        let data = self.progress.read().clone();
        save_progress(&data);
    }

    pub fn mutate<R>(&self, f: impl FnOnce(&mut ProgressData) -> R) -> R {
        let mut data = self.progress.read().clone();
        let out = f(&mut data);
        let mut progress = self.progress;
        progress.set(data);
        self.persist();
        out
    }

    pub fn toggle_theme(&self) {
        let next = if self.progress.read().theme == "light" {
            "dark".to_string()
        } else {
            "light".to_string()
        };
        self.mutate(|p| p.theme = next);
    }

    pub fn reset_progress(&self) {
        let mut progress = self.progress;
        progress.set(ProgressData::fresh());
        self.persist();
    }
}

#[component]
fn Topbar() -> Element {
    let ctx = use_context::<PmCtx>();
    let progress = ctx.progress.read().clone();
    let route = ctx.route.read().clone();
    let active = match &route {
        PmRoute::Explore | PmRoute::World(_) | PmRoute::Lesson(_) => "explore",
        PmRoute::Paths => "paths",
        PmRoute::Atlas => "atlas",
        PmRoute::Notes => "notes",
        _ => "",
    };
    let streak = progress.current_streak(&today_key(), &yesterday_key());
    let xp = progress.xp;
    let theme = progress.theme.clone();
    let links = [
        ("explore", "Explore"),
        ("paths", "Paths"),
        ("atlas", "Atlas"),
        ("notes", "Field notes"),
    ];
    let streak_cls = if streak > 0 {
        "stat-pill streak is-lit"
    } else {
        "stat-pill streak"
    };
    rsx! {
        header { class: "topbar",
            a { class: "brand", href: "{hash_for(\"\")}", aria_label: "Polymath home",
                span { class: "brand-mark", dangerous_inner_html: "{ui::logo_html(30)}" }
                span { class: "brand-text",
                    span { class: "brand-word", "polymath" }
                    span { class: "brand-tag", "interactive STEM" }
                }
            }
            nav { class: "main-nav", aria_label: "Primary",
                for (key, label) in links {
                    a {
                        class: if active == key { "nav-link is-active" } else { "nav-link" },
                        href: "{hash_for(key)}",
                        "{label}"
                    }
                }
            }
            div { class: "top-actions",
                button {
                    class: "top-spark",
                    r#type: "button",
                    title: "Today's Spark",
                    onclick: move |_| ctx.go_spark(),
                    span { class: "top-spark-ico", dangerous_inner_html: "{icon_svg(\"spark\", 15)}" }
                    span { "Daily Spark" }
                }
                span { class: "{streak_cls}", title: "Day streak",
                    span { dangerous_inner_html: "{icon_svg(\"flame\", 14)}" }
                    span { "{streak}" }
                }
                span { class: "stat-pill xp", title: "Total XP",
                    span { dangerous_inner_html: "{icon_svg(\"bolt\", 13)}" }
                    span { "{xp} XP" }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    title: "Switch theme",
                    onclick: move |_| ctx.toggle_theme(),
                    if theme == "light" { "☾" } else { "☀" }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    title: "About, sources & shortcuts (?)",
                    aria_label: "About, sources and shortcuts",
                    onclick: move |_| ctx.open_modal(PmModal::About),
                    "?"
                }
            }
        }
    }
}

#[component]
fn ModalView(kind: PmModal) -> Element {
    let ctx = use_context::<PmCtx>();
    let close = move |_| ctx.close_modal();
    match kind {
        PmModal::About => {
            let hero: Vec<(String, String)> = sources()
                .first()
                .map(|g| {
                    g.items
                        .iter()
                        .take(3)
                        .map(|s| {
                            let note: String = s.note.chars().take(120).collect();
                            (s.title.clone(), note)
                        })
                        .collect()
                })
                .unwrap_or_default();
            rsx! {
                div { class: "pm-overlay", onclick: move |_| ctx.close_modal(),
                    div { class: "pm-modal is-wide", role: "dialog", aria_modal: "true", aria_label: "About Polymath",
                        onclick: move |e| e.stop_propagation(),
                        header { class: "pm-modal-head",
                            div {
                                div { class: "eyebrow", "ABOUT POLYMATH" }
                                h2 { "A small studio for big connections" }
                            }
                            button { class: "icon-btn", r#type: "button", aria_label: "Close", onclick: close, "✕" }
                        }
                        div { class: "pm-modal-body",
                            p { class: "modal-copy",
                                "Polymath is an interactive STEM immersion built around one loop: "
                                strong { "predict → manipulate → notice → explain" }
                                ". Every world runs live in your browser; progress saves locally as versioned YAML."
                            }
                            div { class: "eyebrow", "REAL DATA EMBEDDED" }
                            ul { class: "modal-list",
                                for (title, note) in hero {
                                    li { strong { "{title}" } span { "{note}…" } }
                                }
                            }
                            div { class: "eyebrow", "LEARNING DESIGN" }
                            div { class: "modal-pills",
                                for n in learning_notes().iter() {
                                    span { "{n.label}" }
                                }
                            }
                            p { class: "modal-copy muted",
                                "Inspired by the active, visual spirit of Brilliant.org and PhET simulations. All lessons, simulations, writing and visual design here are original; no third-party content is reproduced. Fonts reused from the Lattice project (SIL OFL); TeX renderer adapted from Lattice."
                            }
                            p { class: "modal-copy muted",
                                "Shortcuts: " kbd { "Esc" } " leave lesson / close modal · " kbd { "Enter" } " continue or check · " kbd { "?" } " open this panel."
                            }
                            div { class: "modal-actions",
                                button {
                                    class: "btn btn-primary",
                                    r#type: "button",
                                    onclick: move |_| {
                                        ctx.close_modal();
                                        ctx.navigate(&hash_for("notes"));
                                    },
                                    "Read field notes & full sources →"
                                }
                                button {
                                    class: "btn btn-ghost",
                                    r#type: "button",
                                    onclick: move |_| ctx.close_modal(),
                                    "Close"
                                }
                            }
                        }
                    }
                }
            }
        }
        PmModal::Reset => {
            rsx! {
                div { class: "pm-overlay", onclick: move |_| ctx.close_modal(),
                    div { class: "pm-modal", role: "dialog", aria_modal: "true", aria_label: "Reset local progress",
                        onclick: move |e| e.stop_propagation(),
                        header { class: "pm-modal-head",
                            div {
                                div { class: "eyebrow", "RESET LOCAL PROGRESS" }
                                h2 { "Start with a blank notebook?" }
                            }
                            button { class: "icon-btn", r#type: "button", aria_label: "Close", onclick: close, "✕" }
                        }
                        div { class: "pm-modal-body",
                            p { class: "modal-copy",
                                "This clears your XP, streak, completed steps, daily sparks and collected big ideas from this browser. It cannot be undone."
                            }
                            div { class: "modal-actions",
                                button { class: "btn btn-ghost", r#type: "button", onclick: move |_| ctx.close_modal(), "Keep progress" }
                                button {
                                    class: "btn btn-primary",
                                    r#type: "button",
                                    onclick: move |_| {
                                        ctx.reset_progress();
                                        ctx.close_modal();
                                        ctx.notify("Progress reset");
                                    },
                                    "Reset everything"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PolymathApp(#[props(default)] subroute: Option<String>) -> Element {
    let initial = use_hook(load_progress);
    let progress = use_signal(move || initial);
    let initial_route = subroute
        .clone()
        .map(|s| parse_pm_hash(&s))
        .unwrap_or_else(|| parse_pm_hash(&current_hash()));
    let route = use_signal(move || initial_route);
    let toast = use_signal(|| Option::<String>::None);
    let modal = use_signal(|| Option::<PmModal>::None);
    let ctx = PmCtx {
        progress,
        route,
        toast,
        modal,
    };
    use_context_provider(|| ctx);

    // Hashchange listener (browser back/forward + manual hash edits).
    let hash_guard = use_hook(move || {
        let mut r = route;
        Rc::new(listen_hashchange(move || {
            r.set(parse_pm_hash(&current_hash()));
            scroll_top();
        }))
    });
    use_drop({
        let guard = hash_guard.clone();
        move || drop(guard)
    });

    // Global shortcuts: ? opens About; Esc closes modal.
    let key_guard = use_hook(move || {
        let mut modal_k = modal;
        Rc::new(listen_keydown(move |ev: web_sys::KeyboardEvent| {
            if ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
                return;
            }
            if ev.key() == "?" {
                if modal_k().is_none() {
                    ev.prevent_default();
                    modal_k.set(Some(PmModal::About));
                }
            } else if ev.key() == "Escape" && modal_k().is_some() {
                ev.prevent_default();
                modal_k.set(None);
            }
        }))
    });
    use_drop({
        let guard = key_guard.clone();
        move || drop(guard)
    });

    // Toast auto-clear.
    use_effect(move || {
        if let Some(msg) = toast.read().clone() {
            let mut toast_c = toast;
            spawn(async move {
                TimeoutFuture::new(2400).await;
                if toast_c.read().as_deref() == Some(msg.as_str()) {
                    toast_c.set(None);
                }
            });
        }
    });

    let current = route.read().clone();
    let theme = progress.read().theme.clone();
    let is_lesson = matches!(current, PmRoute::Lesson(_));
    let mut root_class = String::from("pm-app");
    if theme == "light" {
        root_class.push_str(" is-light");
    }
    if is_lesson {
        root_class.push_str(" is-lesson");
    }
    let toast_val = toast.read().clone();
    let modal_val = modal();
    let route_view = match current {
        PmRoute::Home => rsx! { views::HomeView {} },
        PmRoute::Explore => rsx! { views::ExploreView {} },
        PmRoute::World(id) => {
            rsx! {
                for world_key in [id].into_iter() {
                    {
                        let wid = world_key.clone();
                        rsx! { views::WorldView { key: "{world_key}", id: wid } }
                    }
                }
            }
        }
        PmRoute::Lesson(id) => {
            rsx! {
                for lesson_key in [id].into_iter() {
                    {
                        let lid = lesson_key.clone();
                        rsx! { lesson::LessonPlayer { key: "{lesson_key}", id: lid } }
                    }
                }
            }
        }
        PmRoute::Paths => rsx! { views::PathsView {} },
        PmRoute::Atlas => rsx! { views::AtlasView {} },
        PmRoute::Notes => rsx! { views::NotesView {} },
    };

    rsx! {
        div { class: "{root_class}",
            if !is_lesson {
                Topbar {}
            }
            main { id: "pm-view-root", class: "pm-view-root", tabindex: "-1",
                {route_view}
            }
            if let Some(msg) = toast_val {
                div { class: "pm-toast-wrap", aria_live: "polite",
                    div { class: "toast is-in",
                        span { dangerous_inner_html: "{icon_svg(\"spark\", 15)}" }
                        span { "{msg}" }
                    }
                }
            }
            if let Some(m) = modal_val {
                ModalView { kind: m }
            }
        }
    }
}

// Keep helper referenced for tooling/tests.
#[allow(dead_code)]
fn _export_yaml_helper(data: &ProgressData) -> String {
    export_yaml(data)
}

#[allow(dead_code)]
fn _now_ms_helper() -> u64 {
    now_ms()
}
