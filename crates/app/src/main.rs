#![allow(clippy::all)]
//! MathNX (Rust + Dioxus edition) — root app, YAML-backed topbar, hash router,
//! save modal, focus shell and route dispatch.

mod animations;
mod api;
mod calculus;
mod exams;
mod home;
mod labs;
mod marathons;
mod paths;
mod persist;
mod quiz_view;
pub mod simulations;
mod state;
mod studio;
mod trainers;
mod ui;

mod polymath;

use crate::state::{AppCtx, Route};
use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use mathnx_content::data;
use mathnx_content::save::SaveFile;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let initial = use_hook(state::load_initial_state);
    let initial_save = initial.save.clone();
    let initial_revision = initial.revision;
    let initial_updated_at = initial.updated_at;
    let migrated = initial.migrated;
    let save = use_signal(move || initial_save);
    let revision = use_signal(move || initial_revision);
    let updated_at = use_signal(move || initial_updated_at);
    let sync_due = use_signal(|| 0.0f64);
    let syncing = use_signal(|| false);
    let retry_backoff = use_signal(|| 1000u32);
    let day = use_signal(api::today_string);
    let route = use_signal(|| Route::parse(&state::current_hash()));
    let toast = use_signal(|| Option::<String>::None);
    let api_status = use_signal(|| "Saved · local");
    let initial_quiz = persist::load_quiz_session().map(|(session, _)| session);
    let quiz_play = use_signal(move || initial_quiz);
    let quiz_topic = use_signal(|| "mixed".to_string());
    let blitz_duration = use_signal(|| 300u32);
    let ctx = AppCtx {
        save,
        revision,
        updated_at,
        sync_due,
        syncing,
        retry_backoff,
        route,
        toast,
        api_status,
        quiz_play,
        quiz_topic,
        day,
        blitz_duration,
    };
    use_context_provider(|| ctx);
    let mut show_save = use_signal(|| false);
    let mut save_yaml_text = use_signal(String::new);
    let mut server_yaml_text = use_signal(String::new);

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
                if t.read().as_deref() == Some(msg.as_str()) {
                    t.set(None);
                }
            });
        }
    });
    // Cross-tab localStorage sync: adopt newer YAML saves written by another tab.
    use_hook(move || {
        let sync_ctx = ctx;
        api::on_storage_change(move |key, value| {
            let (Some(key), Some(value)) = (key, value) else {
                return;
            };
            let profile = sync_ctx.current_profile_id();
            if key != state::local_save_key(&profile) {
                return;
            }
            let Ok(file) = SaveFile::from_yaml(&value) else {
                return;
            };
            let current_rev = *sync_ctx.revision.read();
            let current_upd = *sync_ctx.updated_at.read();
            if file.revision > current_rev
                || (file.revision == current_rev && file.updated_at > current_upd)
            {
                let target_profile = sync_ctx.current_profile_id();
                let pending = !state::load_outbox(&target_profile).is_empty();
                if pending {
                    let mut merged = sync_ctx.save.read().clone();
                    merged.merge_progress(&file.save);
                    let new_rev = file.revision.max(current_rev).saturating_add(1);
                    let now = state::now_ms_u64();
                    let env = state::envelope_from_parts(merged.clone(), new_rev, now);
                    let mut sig = sync_ctx.save;
                    sig.set(merged);
                    let mut rev = sync_ctx.revision;
                    rev.set(new_rev);
                    let mut upd = sync_ctx.updated_at;
                    upd.set(now);
                    state::write_local_envelope(&target_profile, &env);
                    let _ = state::enqueue_outbox(&target_profile, env);
                    let mut due = sync_ctx.sync_due;
                    due.set(api::now_ms() + 50.0);
                    let mut status = sync_ctx.api_status;
                    status.set("Merged another tab · sync pending");
                } else {
                    sync_ctx.adopt_envelope(&file, "Synced from another tab");
                }
            }
        });
    });
    // Initial reconcile with the server save, then legacy / offline notices.
    use_hook(move || {
        let boot_ctx = ctx;
        if let Some(kind) = migrated {
            if kind == "legacy-js" {
                boot_ctx.notify("Imported legacy progress into versioned YAML save");
            } else {
                boot_ctx.notify("Migrated save to per-profile YAML key");
            }
        }
        spawn(async move {
            state::initial_sync(boot_ctx).await;
        });
    });
    // Debounced sync worker: flushes the offline outbox after save.autosave_ms.
    let worker_ctx = ctx;
    use_future(move || async move {
        loop {
            TimeoutFuture::new(50).await;
            let due = *worker_ctx.sync_due.read();
            let busy = *worker_ctx.syncing.read();
            if due > 0.0 && api::now_ms() >= due && !busy {
                state::flush_sync(worker_ctx).await;
            }
        }
    });

    let current = route.read().clone();
    let theme_now = save.read().profile.theme.clone();
    let streak = save.read().day_streak;
    let xp = save.read().xp;
    let status_str = *api_status.read();
    let toast_val = toast.read().clone();
    let nav_routes = data::app_config().routes.clone();
    let profile_now = save.read().profile_id();
    let local_key_now = state::local_save_key(&profile_now);
    let rev_now = *revision.read();
    let updated_now = *updated_at.read();

    rsx! {
        div { class: if current.root() == "polymath" { "shell shell-polymath" } else { "shell" },
            if current.root() != "polymath" {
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
                            let file = state::envelope_from_parts(save.read().clone(), *revision.read(), *updated_at.read());
                            save_yaml_text.set(file.to_yaml());
                            server_yaml_text.set(String::new());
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
                                div { class: "eyebrow", "YAML SAVE · mathnx.save v1 · REV {rev_now}" }
                                h2 { "Save, sync & inspect" }
                            }
                            button { class: "icon-btn", onclick: move |_| show_save.set(false), "✕" }
                        }
                        p { class: "muted",
                            "Profile "
                            strong { "{profile_now}" }
                            " · local key "
                            code { "{local_key_now}" }
                            " · revision {rev_now} · updated_at {updated_now} ms · {status_str}"
                        }
                        p { class: "muted", "Local save is a versioned YAML envelope in localStorage. Commits sync after save.autosave_ms ({data::app_config().save.autosave_ms} ms); offline changes stay in the per-profile outbox until the YAML API is reachable. Revisions resolve conflicts monotonically." }
                        textarea {
                            class: "yaml-box",
                            rows: "14",
                            spellcheck: "false",
                            value: "{save_yaml_text}",
                            oninput: move |e| save_yaml_text.set(e.value()),
                        }
                        if !server_yaml_text.read().is_empty() {
                            div { class: "eyebrow", "YAML API RESPONSE" }
                            pre { class: "yaml-pre", "{server_yaml_text}" }
                        }
                        div { class: "modal-actions",
                            button {
                                class: "btn btn-primary",
                                onclick: move |_| {
                                    let yaml = save_yaml_text.read().clone();
                                    match SaveFile::from_yaml_strict(&yaml) {
                                        Ok(file) => {
                                            let env = ctx.apply_edited_envelope(file);
                                            save_yaml_text.set(env.to_yaml());
                                            ctx.notify("Save YAML applied — sync queued");
                                        }
                                        Err(e) => ctx.notify(format!("Invalid save YAML: {e}")),
                                    }
                                },
                                "Apply & sync YAML"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    let profile = save.read().profile_id();
                                    let mut srv = server_yaml_text;
                                    spawn(async move {
                                        match api::api_request_yaml("GET", &format!("/api/save?profile={profile}"), None).await {
                                            Ok(resp) if resp.status == 200 => {
                                                srv.set(resp.body.clone());
                                                match SaveFile::from_yaml(&resp.body) {
                                                    Ok(file) => {
                                                        ctx.adopt_server_envelope(&file);
                                                        save_yaml_text.set(resp.body.clone());
                                                        ctx.notify("Loaded server save");
                                                    }
                                                    Err(e) => ctx.notify(format!("Invalid server save YAML: {e}")),
                                                }
                                            }
                                            Ok(resp) => srv.set(format!("HTTP {}: {}", resp.status, resp.body)),
                                            Err(e) => srv.set(format!("error: {e}")),
                                        }
                                    });
                                },
                                "Load server save"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    let yaml = ctx.envelope().to_yaml();
                                    api::copy_to_clipboard(&yaml);
                                    ctx.notify("YAML save copied to clipboard");
                                },
                                "Copy YAML"
                            }
                            button {
                                class: "btn btn-ghost",
                                onclick: move |_| {
                                    ctx.reset_progress();
                                    save_yaml_text.set(ctx.envelope().to_yaml());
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
        Route::PathDetail(id) => {
            let key = id.clone();
            rsx! { paths::PathDetailView { key: "{key}", id } }
        }
        Route::Trainer(mode) => {
            let key = mode.clone();
            rsx! { trainers::TrainerView { key: "{key}", mode } }
        }
        Route::Calculus => rsx! { calculus::CalculusHub {} },
        Route::CalculusUnit(id) => {
            let key = id.clone();
            rsx! { calculus::UnitLessonView { key: "{key}", id } }
        }
        Route::CourseRunner { unit, test } => {
            let key = format!("{unit}-{test}");
            rsx! { calculus::CourseRunnerView { key: "{key}", unit, test } }
        }
        Route::FinalOverview => rsx! { calculus::FinalOverviewView {} },
        Route::FinalRunner => rsx! { calculus::FinalRunnerView {} },
        Route::DeepLibrary => rsx! { calculus::DeepLibraryView {} },
        Route::DeepLesson(id) => {
            let key = id.clone();
            rsx! { calculus::DeepLessonView { key: "{key}", id } }
        }
        Route::Studio { preset } => {
            let key = preset.clone().unwrap_or_default();
            rsx! { studio::StudioView { key: "{key}", preset } }
        }
        Route::Transform => rsx! { studio::TransformView {} },
        Route::Library => rsx! { studio::LibraryView {} },
        Route::Simulations { id } => rsx! { simulations::SimulationsView { id } },
        Route::Polymath { sub } => {
            let subroute = if sub.is_empty() { None } else { Some(sub) };
            rsx! { polymath::PolymathApp { subroute } }
        }
        Route::Marathons => rsx! { marathons::MarathonHub {} },
        Route::MarathonsRun {
            mode,
            duration,
            run,
        } => {
            let key = format!("{mode}-{duration}-{run}");
            rsx! { marathons::BlitzRunnerView { key: "{key}", mode, duration, run } }
        }
        Route::Labs => rsx! { labs::LabsHub {} },
        Route::LabDetail(id) => {
            let key = id.clone();
            rsx! { labs::LabView { key: "{key}", id } }
        }
        Route::Exams => rsx! { exams::ExamsHub {} },
        Route::ExamDetail { id, run } => {
            let key = format!("{id}-{run}");
            rsx! { exams::ExamPlayerView { key: "{key}", id, run } }
        }
    }
}
