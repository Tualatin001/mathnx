//! Lattice (Rust + Dioxus edition) — root app, YAML-backed topbar, hash router,
//! save modal, focus shell and route dispatch.

mod animations;
mod api;
mod calculus;
mod exams;
mod home;
mod labs;
mod marathons;
mod paths;
mod quiz_view;
mod state;
mod studio;
mod trainers;
mod ui;

use crate::state::{AppCtx, Route};
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use lattice_core::data;
use lattice_core::save::{SaveData, SaveFile};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let save = use_signal(state::load_initial_save);
    let day = use_signal(api::today_string);
    let route = use_signal(|| Route::parse(&state::current_hash()));
    let toast = use_signal(|| Option::<String>::None);
    let api_status = use_signal(|| "YAML saved · local");
    let quiz_play = use_signal(|| Option::<state::QuizSession>::None);
    let quiz_topic = use_signal(|| "mixed".to_string());
    let blitz_duration = use_signal(|| 300u32);
    let ctx = AppCtx { save, route, toast, api_status, quiz_play, quiz_topic, day, blitz_duration };
    use_context_provider(|| ctx);
    let mut show_save = use_signal(|| false);
    let mut save_yaml_text = use_signal(String::new);
    let server_yaml_text = use_signal(String::new);

    // Browser back/forward + manual hash edits update the route signal.
    use_hook(move || {
        let mut route = route;
        api::on_hashchange(move || {
            route.set(Route::parse(&state::current_hash()));
            api::scroll_top();
        });
    });
    // Ensure daily bucket belongs to today.
    use_effect(move || {
        let today = day.read().clone();
        let needs_reset = { save.read().daily.date != today };
        if needs_reset {
            let mut sig = save;
            let mut copy = sig.read().clone();
            copy.ensure_day(&today);
            sig.set(copy);
        }
    });
    // Theme + focus shell follow state.
    use_effect(move || {
        let theme = save.read().profile.theme.clone();
        api::set_document_theme(&theme);
    });
    use_effect(move || {
        let focus = route.read().is_focus();
        api::set_focus_mode(focus);
    });
    // Close the YAML save modal whenever the route changes.
    use_effect(move || {
        let _ = route.read();
        show_save.set(false);
    });
    // Toast auto-clear in the root scope (so it runs even after route changes).
    use_effect(move || {
        let current = toast.read().clone();
        if let Some(msg) = current {
            let mut t = toast;
            spawn(async move {
                TimeoutFuture::new(2200).await;
                if t.read().as_deref() == Some(msg.as_str()) { t.set(None); }
            });
        }
    });
    // Best-effort initial sync with the YAML server save (only if local save is fresh).
    use_hook(move || {
        let mut api_status = api_status;
        spawn(async move {
            let fresh = save.read().xp == 0 && save.read().solved == 0;
            if !fresh { return; }
            if let Ok(raw) = api::api_get_yaml("/api/save").await {
                if let Ok(file) = SaveFile::from_yaml(&raw) {
                    if file.save.xp > 0 || file.save.solved > 0 {
                        let mut sig = save;
                        sig.set(file.save);
                        api_status.set("Loaded YAML save ← server");
                    }
                }
            }
        });
    });

    let current = route.read().clone();
    let theme_now = save.read().profile.theme.clone();
    let streak = save.read().day_streak;
    let xp = save.read().xp;
    let status_str = *api_status.read();
    let toast_val = toast.read().clone();
    let nav_routes = data::app_config().routes.clone();

    rsx! {
        div { class: "shell",
            header { class: "topbar",
                a { class: "brand", href: "#/practice",
                    span { class: "brand-mark", "◈" }
                    span { class: "brand-word", "lattice" }
                    span { class: "brand-tag", "RUST · YAML" }
                }
                nav { class: "main-nav", aria_label: "Primary navigation",
                    for r in nav_routes.iter() {
                        a {
                            class: if current.root() == r.id { "nav-link is-active" } else { "nav-link" },
                            href: "{r.hash}",
                            span { class: "nav-ico", "{r.icon}" }
                            span { "{r.label}" }
                        }
                    }
                }
                div { class: "top-actions",
                    span { class: "stat-pill streak", title: "Day streak", "🔥 {streak}" }
                    span { class: "stat-pill xp", title: "Total XP", "⚡ {xp} XP" }
                    button {
                        class: "pill-btn",
                        title: "{status_str}",
                        onclick: move |_| {
                            let file = SaveFile { version: 1, saved_at: None, save: save.read().clone() };
                            save_yaml_text.set(file.to_yaml());
                            show_save.set(true);
                        },
                        "YAML"
                    }
                    button {
                        class: "icon-btn",
                        title: "Switch theme",
                        onclick: move |_| ctx.toggle_theme(),
                        if theme_now == "midnight" { "☀" } else { "☾" }
                    }
                }
            }
            main { id: "view-root", class: format!("view-root route-{}", current.root()),
                { render_route(ctx) }
            }
            if let Some(msg) = toast_val {
                div { class: "toast", "{msg}" }
            }

            if show_save() {
                div { class: "modal-overlay",
                    div { class: "modal-card save-modal",
                        header { class: "modal-head",
                            div {
                                div { class: "eyebrow", "YAML SAVE · lattice.rs.save.v1" }
                                h2 { "Save, sync & inspect" }
                            }
                            button { class: "icon-btn", onclick: move |_| show_save.set(false), "✕" }
                        }
                        p { class: "muted", "Local save is YAML in localStorage; the same YAML document syncs to /api/save via POST." }
                        textarea {
                            class: "yaml-box",
                            rows: "14",
                            spellcheck: "false",
                            value: "{save_yaml_text}",
                            oninput: move |e| save_yaml_text.set(e.value()),
                        }
                        if !server_yaml_text.read().is_empty() {
                            div { class: "eyebrow", "SERVER RESPONSE" }
                            pre { class: "yaml-pre", "{server_yaml_text}" }
                        }
                        div { class: "modal-actions",
                            button {
                                class: "btn btn-primary",
                                onclick: move |_| {
                                    let yaml = save_yaml_text.read().clone();
                                    match SaveFile::from_yaml(&yaml) {
                                        Ok(file) => {
                                            let text = file.to_yaml();
                                            api::save_local_yaml(state::SAVE_KEY, &text);
                                            ctx.set_save(file.save);
                                            let mut st = api_status;
                                            let mut srv = server_yaml_text;
                                            spawn(async move {
                                                match api::api_post_yaml("/api/save", &text).await {
                                                    Ok(resp) => { srv.set(resp); st.set("YAML saved · server synced"); }
                                                    Err(e) => { srv.set(format!("error: {e}")); st.set("YAML saved · local"); }
                                                }
                                            });
                                            ctx.notify("Save YAML applied");
                                        }
                                        Err(e) => ctx.notify(format!("Invalid save YAML: {e}")),
                                    }
                                },
                                "Apply & sync YAML"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    let mut srv = server_yaml_text;
                                    spawn(async move {
                                        match api::api_get_yaml("/api/save").await {
                                            Ok(raw) => {
                                                srv.set(raw.clone());
                                                if let Ok(file) = SaveFile::from_yaml(&raw) {
                                                    ctx.set_save(file.save.clone());
                                                    api::save_local_yaml(state::SAVE_KEY, &raw);
                                                    ctx.notify("Loaded YAML save from server");
                                                }
                                            }
                                            Err(e) => srv.set(format!("error: {e}")),
                                        }
                                    });
                                },
                                "Load server save"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    let yaml = SaveFile { version: 1, saved_at: None, save: save.read().clone() }.to_yaml();
                                    api::copy_to_clipboard(&yaml);
                                    ctx.notify("YAML save copied to clipboard");
                                },
                                "Copy YAML"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    let fresh = SaveData::default();
                                    ctx.set_save(fresh);
                                    let yaml = SaveFile { version: 1, saved_at: None, save: SaveData::default() }.to_yaml();
                                    api::save_local_yaml(state::SAVE_KEY, &yaml);
                                    save_yaml_text.set(yaml);
                                    ctx.notify("Progress reset");
                                },
                                "Reset progress"
                            }
                            button { class: "btn btn-ghost", onclick: move |_| show_save.set(false), "Close" }
                        }
                    }
                }
            }
        }
    }
}

fn render_route(ctx: AppCtx) -> Element {
    let route = ctx.route.read().clone();
    match route {
        Route::Home => rsx! { home::Home {} },
        Route::QuizBuilder => rsx! { quiz_view::QuizBuilder {} },
        Route::QuizPlay => rsx! { quiz_view::QuizPlay {} },
        Route::Daily => rsx! { quiz_view::DailyMix {} },
        Route::Paths => rsx! { paths::PathsHub {} },
        Route::PathDetail(id) => { let key = id.clone(); rsx! { paths::PathDetailView { key: "{key}", id } } }
        Route::Trainer(mode) => { let key = mode.clone(); rsx! { trainers::TrainerView { key: "{key}", mode } } }
        Route::Calculus => rsx! { calculus::CalculusHub {} },
        Route::CalculusUnit(id) => { let key = id.clone(); rsx! { calculus::UnitLessonView { key: "{key}", id } } }
        Route::CourseRunner { unit, test } => {
            let key = format!("{unit}-{test}");
            rsx! { calculus::CourseRunnerView { key: "{key}", unit, test } }
        }
        Route::FinalOverview => rsx! { calculus::FinalOverviewView {} },
        Route::FinalRunner => rsx! { calculus::FinalRunnerView {} },
        Route::DeepLibrary => rsx! { calculus::DeepLibraryView {} },
        Route::DeepLesson(id) => { let key = id.clone(); rsx! { calculus::DeepLessonView { key: "{key}", id } } }
        Route::Studio { preset } => {
            let key = preset.clone().unwrap_or_default();
            rsx! { studio::StudioView { key: "{key}", preset } }
        }
        Route::Transform => rsx! { studio::TransformView {} },
        Route::Library => rsx! { studio::LibraryView {} },
        Route::Marathons => rsx! { marathons::MarathonHub {} },
        Route::MarathonsRun { mode, duration, run } => {
            let key = format!("{mode}-{duration}-{run}");
            rsx! { marathons::BlitzRunnerView { key: "{key}", mode, duration } }
        }
        Route::Labs => rsx! { labs::LabsHub {} },
        Route::LabDetail(id) => { let key = id.clone(); rsx! { labs::LabView { key: "{key}", id } } }
        Route::Exams => rsx! { exams::ExamsHub {} },
        Route::ExamDetail { id, run } => {
            let key = format!("{id}-{run}");
            rsx! { exams::ExamPlayerView { key: "{key}", id } }
        }
    }
}
