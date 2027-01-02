//! App context, hash routing, versioned YAML save state, debounced sync,
//! offline outbox, optimistic conflict merge, multi-tab sync and legacy
//! localStorage migration.

use crate::api;
use dioxus::prelude::*;
use mathnx_content::api::SaveResponse;
use mathnx_content::data;
use mathnx_content::legacy::*;
use mathnx_content::model::Task;
use mathnx_content::save::{
    slugify_profile, OutboxFile, SaveData, SaveFile, SAVE_SCHEMA, SAVE_VERSION,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Home,
    QuizBuilder,
    QuizPlay,
    Daily,
    Paths,
    PathDetail(String),
    Trainer(String),
    Calculus,
    CalculusUnit(String),
    CourseRunner {
        unit: String,
        test: bool,
    },
    FinalOverview,
    FinalRunner,
    DeepLibrary,
    DeepLesson(String),
    Studio {
        preset: Option<String>,
    },
    Transform,
    Library,
    Simulations {
        id: Option<String>,
    },
    Polymath {
        sub: String,
    },
    Marathons,
    MarathonsRun {
        mode: String,
        duration: u32,
        run: String,
    },
    Labs,
    LabDetail(String),
    Exams,
    ExamDetail {
        id: String,
        run: String,
    },
}

impl Route {
    pub fn parse(hash: &str) -> Route {
        let raw = hash.trim_start_matches('#').trim_start_matches('/');
        let (path, query) = raw.split_once('?').unwrap_or((raw, ""));
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let q = |key: &str| -> Option<String> {
            query.split('&').find_map(|kv| {
                let (k, v) = kv.split_once('=')?;
                if k == key {
                    Some(v.to_string())
                } else {
                    None
                }
            })
        };
        match parts.as_slice() {
            [] => Route::Home,
            ["practice"] => Route::Home,
            ["practice", "quiz"] => Route::QuizBuilder,
            ["practice", "quiz", "play"] => Route::QuizPlay,
            ["practice", "daily"] => Route::Daily,
            ["practice", "paths"] => Route::Paths,
            ["practice", "paths", id] => Route::PathDetail((*id).to_string()),
            ["practice", mode] => Route::Trainer((*mode).to_string()),
            ["calculus"] => Route::Calculus,
            ["calculus", "lessons"] => Route::DeepLibrary,
            ["calculus", "lessons", id] => Route::DeepLesson((*id).to_string()),
            ["calculus", "final"] => Route::FinalOverview,
            ["calculus", "final", "test"] => Route::FinalRunner,
            ["calculus", unit] => Route::CalculusUnit((*unit).to_string()),
            ["calculus", unit, "practice"] => Route::CourseRunner {
                unit: (*unit).to_string(),
                test: false,
            },
            ["calculus", unit, "test"] => Route::CourseRunner {
                unit: (*unit).to_string(),
                test: true,
            },
            ["studio"] => Route::Studio {
                preset: q("preset"),
            },
            ["studio", id] => Route::Studio {
                preset: Some((*id).to_string()),
            },
            ["transform"] => Route::Transform,
            ["library"] => Route::Library,
            ["simulations"] => Route::Simulations { id: None },
            ["simulations", id] => Route::Simulations {
                id: Some((*id).to_string()),
            },
            ["polymath"] => Route::Polymath { sub: String::new() },
            ["polymath", rest @ ..] => Route::Polymath {
                sub: rest.join("/"),
            },
            ["marathons"] => Route::Marathons,
            ["marathons", "run", mode] => {
                let dur = q("duration").and_then(|v| v.parse().ok()).unwrap_or(300);
                Route::MarathonsRun {
                    mode: (*mode).to_string(),
                    duration: dur,
                    run: q("run").unwrap_or_default(),
                }
            }
            ["labs"] => Route::Labs,
            ["labs", id] => Route::LabDetail((*id).to_string()),
            ["exams"] => Route::Exams,
            ["exams", id] => Route::ExamDetail {
                id: (*id).to_string(),
                run: q("run").unwrap_or_default(),
            },
            _ => Route::Home,
        }
    }

    pub fn is_focus(&self) -> bool {
        matches!(
            self,
            Route::QuizPlay
                | Route::Daily
                | Route::CourseRunner { .. }
                | Route::FinalRunner
                | Route::MarathonsRun { .. }
                | Route::ExamDetail { .. }
        )
    }

    pub fn root(&self) -> &'static str {
        match self {
            Route::Home
            | Route::QuizBuilder
            | Route::QuizPlay
            | Route::Daily
            | Route::Paths
            | Route::PathDetail(_)
            | Route::Trainer(_) => "practice",
            Route::Calculus
            | Route::CalculusUnit(_)
            | Route::CourseRunner { .. }
            | Route::FinalOverview
            | Route::FinalRunner
            | Route::DeepLibrary
            | Route::DeepLesson(_) => "calculus",
            Route::Studio { .. } => "studio",
            Route::Transform => "transform",
            Route::Library => "library",
            Route::Simulations { .. } => "simulations",
            Route::Polymath { .. } => "polymath",
            Route::Marathons | Route::MarathonsRun { .. } => "marathons",
            Route::Labs | Route::LabDetail(_) => "labs",
            Route::Exams | Route::ExamDetail { .. } => "exams",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizSession {
    pub title: String,
    pub mode: String,
    pub topic: String,
    pub level: u8,
    pub seed: String,
    pub tasks: Vec<Task>,
    pub timer_seconds: Option<u32>,
    pub retry_hash: Option<String>,
    pub notice: Option<String>,
}

pub fn fresh_seed() -> String {
    let t = js_sys::Date::now() as u64;
    format!("rs-{:x}", t ^ 0x5eed_1234)
}

pub fn current_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

pub fn current_theme() -> String {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|e| e.get_attribute("data-theme"))
        .unwrap_or_else(|| "paper".into())
}

// ---------------------------------------------------------------------------
// Save keys, envelopes and outbox helpers
// ---------------------------------------------------------------------------
pub fn save_base_key() -> String {
    data::app_config().save.key.clone()
}

pub fn local_save_key(profile_id: &str) -> String {
    format!("{}.{}", save_base_key(), slugify_profile(profile_id))
}

pub fn outbox_storage_key(profile_id: &str) -> String {
    format!("mathnx.rs.outbox.v1.{}", slugify_profile(profile_id))
}

pub fn envelope_from_parts(save: SaveData, revision: u64, updated_at: u64) -> SaveFile {
    SaveFile {
        schema: SAVE_SCHEMA.into(),
        version: SAVE_VERSION,
        revision,
        updated_at,
        save,
    }
}

pub fn write_local_envelope(profile_id: &str, file: &SaveFile) {
    api::save_local_yaml(&local_save_key(profile_id), &file.to_yaml());
}

pub fn load_outbox(profile_id: &str) -> OutboxFile {
    let profile = slugify_profile(profile_id);
    if let Some(raw) = api::load_local_yaml(&outbox_storage_key(&profile)) {
        if let Ok(mut outbox) = OutboxFile::from_yaml(&raw) {
            outbox.profile_id = profile;
            return outbox;
        }
    }
    OutboxFile::new(&profile)
}

pub fn store_outbox(profile_id: &str, outbox: &OutboxFile) {
    api::save_local_yaml(&outbox_storage_key(profile_id), &outbox.to_yaml());
}

pub fn enqueue_outbox(profile_id: &str, file: SaveFile) -> OutboxFile {
    let mut outbox = load_outbox(profile_id);
    outbox.enqueue(file);
    store_outbox(profile_id, &outbox);
    outbox
}

pub fn enqueue_local_envelope(profile_id: &str, file: &SaveFile) {
    let _ = enqueue_outbox(profile_id, file.clone());
}

pub fn clear_outbox(profile_id: &str) {
    let empty = OutboxFile::new(profile_id);
    store_outbox(profile_id, &empty);
}

pub fn now_ms_u64() -> u64 {
    api::now_ms().max(0.0) as u64
}

// ---------------------------------------------------------------------------
// App context
// ---------------------------------------------------------------------------
#[derive(Clone, Copy)]
pub struct AppCtx {
    pub save: Signal<SaveData>,
    pub revision: Signal<u64>,
    pub updated_at: Signal<u64>,
    pub sync_due: Signal<f64>,
    pub syncing: Signal<bool>,
    pub retry_backoff: Signal<u32>,
    pub route: Signal<Route>,
    pub toast: Signal<Option<String>>,
    pub api_status: Signal<&'static str>,
    pub quiz_play: Signal<Option<QuizSession>>,
    pub quiz_topic: Signal<String>,
    pub day: Signal<String>,
    pub blitz_duration: Signal<u32>,
}

impl AppCtx {
    pub fn navigate(&self, hash: &str) {
        let route = self.route;
        let target = if hash.starts_with('#') {
            hash.to_string()
        } else {
            format!("#{hash}")
        };
        if let Some(win) = web_sys::window() {
            let _ = win.location().set_hash(&target);
        }
        let mut r = route;
        r.set(Route::parse(&target));
        api::scroll_top();
    }
    pub fn notify(&self, msg: impl Into<String>) {
        let mut toast = self.toast;
        toast.set(Some(msg.into()));
    }
    pub fn current_profile_id(&self) -> String {
        self.save.read().profile_id()
    }
    pub fn envelope(&self) -> SaveFile {
        let save = self.save.read().clone();
        envelope_from_parts(save, *self.revision.read(), *self.updated_at.read())
    }
    /// Local mutation: updates signals, persists the versioned YAML envelope
    /// immediately, appends to the offline outbox and schedules a debounced
    /// server sync after `save.autosave_ms`.
    pub fn commit(&self, f: impl FnOnce(&mut SaveData)) {
        let mut sig = self.save;
        let old_profile = sig.read().profile_id();
        let mut copy = sig.read().clone();
        let day = self.day.read().clone();
        copy.ensure_day(&day);
        f(&mut copy);
        let new_profile = copy.profile_id();
        let new_rev = self.revision.read().saturating_add(1);
        let now = now_ms_u64();
        let env = envelope_from_parts(copy.clone(), new_rev, now);
        sig.set(copy);
        let mut rev = self.revision;
        rev.set(new_rev);
        let mut upd = self.updated_at;
        upd.set(now);
        if old_profile != new_profile {
            api::remove_local_yaml(&local_save_key(&old_profile));
            clear_outbox(&old_profile);
        }
        write_local_envelope(&new_profile, &env);
        let _ = enqueue_outbox(&new_profile, env);
        let autosave = data::app_config().save.autosave_ms.max(50) as f64;
        let mut due = self.sync_due;
        due.set(api::now_ms() + autosave);
        let mut backoff = self.retry_backoff;
        backoff.set(1000);
        let mut status = self.api_status;
        if data::app_config().save.server_sync {
            status.set("Saved locally · sync pending");
        } else {
            status.set("Saved locally");
        }
    }
    pub fn adopt_envelope(&self, file: &SaveFile, status: &'static str) -> SaveData {
        let day = self.day.read().clone();
        let mut save = file.save.clone();
        save.ensure_day(&day);
        let mut sig = self.save;
        sig.set(save.clone());
        let mut rev = self.revision;
        rev.set(file.revision);
        let mut upd = self.updated_at;
        upd.set(file.updated_at);
        write_local_envelope(
            &save.profile_id(),
            &envelope_from_parts(save.clone(), file.revision, file.updated_at),
        );
        let mut st = self.api_status;
        st.set(status);
        save
    }
    /// Apply an explicit YAML envelope edited in the save modal. Always bumps
    /// the revision past both local and file revisions and queues a sync.
    pub fn apply_edited_envelope(&self, file: SaveFile) -> SaveFile {
        let day = self.day.read().clone();
        let old_profile = self.current_profile_id();
        let mut save = file.save;
        save.ensure_day(&day);
        let new_profile = save.profile_id();
        let new_rev = self.revision.read().max(file.revision).saturating_add(1);
        let now = now_ms_u64();
        let env = envelope_from_parts(save.clone(), new_rev, now);
        {
            let mut sig = self.save;
            sig.set(save);
            let mut rev = self.revision;
            rev.set(new_rev);
            let mut upd = self.updated_at;
            upd.set(now);
        }
        if old_profile != new_profile {
            api::remove_local_yaml(&local_save_key(&old_profile));
            clear_outbox(&old_profile);
        }
        write_local_envelope(&new_profile, &env);
        let _ = enqueue_outbox(&new_profile, env.clone());
        let mut due = self.sync_due;
        due.set(if data::app_config().save.server_sync {
            api::now_ms()
        } else {
            0.0
        });
        let mut backoff = self.retry_backoff;
        backoff.set(1000);
        let mut status = self.api_status;
        status.set("Applied YAML · sync pending");
        env
    }

    /// Replace local state with the server save (explicit "Load server save").
    pub fn adopt_server_envelope(&self, file: &SaveFile) {
        let profile = file.save.profile_id();
        let old = self.current_profile_id();
        if old != profile {
            api::remove_local_yaml(&local_save_key(&old));
        }
        self.adopt_envelope(file, "Loaded server save · YAML");
        clear_outbox(&profile);
        let mut due = self.sync_due;
        due.set(0.0);
    }

    pub fn set_quiz_play(&self, session: Option<QuizSession>) {
        let mut s = self.quiz_play;
        s.set(session);
    }
    pub fn set_quiz_topic(&self, topic: &str) {
        let mut s = self.quiz_topic;
        s.set(topic.to_string());
    }
    pub fn set_blitz_duration(&self, secs: u32) {
        let mut s = self.blitz_duration;
        s.set(secs);
    }
    pub fn toggle_theme(&self) {
        let next = {
            let cur = self.save.read().profile.theme.clone();
            if cur == "midnight" {
                "paper"
            } else {
                "midnight"
            }
        };
        api::set_document_theme(next);
        self.commit(|s| s.profile.theme = next.to_string());
    }
    pub fn reset_progress(&self) {
        let profile_id = self.save.read().profile_id();
        let theme = self.save.read().profile.theme.clone();
        let day = self.day.read().clone();
        let now = now_ms_u64();
        let new_rev = self.revision.read().saturating_add(1);
        let mut save = SaveData::default();
        save.profile.id = profile_id.clone();
        save.profile.theme = theme;
        save.ensure_day(&day);
        let env = envelope_from_parts(save.clone(), new_rev, now);
        let mut sig = self.save;
        sig.set(save);
        let mut rev = self.revision;
        rev.set(new_rev);
        let mut upd = self.updated_at;
        upd.set(now);
        write_local_envelope(&profile_id, &env);
        let _ = enqueue_outbox(&profile_id, env);
        let mut due = self.sync_due;
        due.set(if data::app_config().save.server_sync {
            api::now_ms()
        } else {
            0.0
        });
        let mut status = self.api_status;
        status.set("Progress reset · sync pending");
    }
}

// ---------------------------------------------------------------------------
// Initial load: versioned YAML key, old Rust key, legacy JS localStorage
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct InitialState {
    pub save: SaveData,
    pub revision: u64,
    pub updated_at: u64,
    pub migrated: Option<&'static str>,
}

pub fn load_initial_state() -> InitialState {
    let cfg = data::app_config().clone();
    let today = api::today_string();
    let base = cfg.save.key.clone();

    // 1) Per-profile canonical YAML key, then the pre-profile Rust key.
    let candidates = [(local_save_key("default"), false), (base.clone(), true)];
    for (key, migrated) in candidates {
        if let Some(raw) = api::load_local_yaml(&key) {
            if let Ok(file) = SaveFile::from_yaml(&raw) {
                let mut save = file.save;
                save.ensure_day(&today);
                let profile = save.profile_id();
                let env = envelope_from_parts(save.clone(), file.revision, file.updated_at);
                if migrated || profile != "default" || key != local_save_key("default") {
                    write_local_envelope(&profile, &env);
                }
                return InitialState {
                    save,
                    revision: file.revision,
                    updated_at: file.updated_at,
                    migrated: if migrated { Some("old-rs") } else { None },
                };
            }
            if let Ok(mut save) = SaveData::from_yaml(&raw) {
                save.ensure_day(&today);
                let profile = save.profile_id();
                let env = SaveFile::new(save.clone());
                write_local_envelope(&profile, &env);
                return InitialState {
                    save,
                    revision: 0,
                    updated_at: env.updated_at,
                    migrated: Some("old-rs"),
                };
            }
        }
    }

    // 2) Legacy zero-build JS app localStorage JSON keys.
    let progress = api::load_local_yaml(LEGACY_PROGRESS_KEY);
    let course = api::load_local_yaml(LEGACY_COURSE_KEY);
    let blitz = api::load_local_yaml(LEGACY_BLITZ_KEY);
    let exams = api::load_local_yaml(LEGACY_EXAMS_KEY);
    let theme = api::load_local_yaml(LEGACY_THEME_KEY);
    let daily_attempt = api::load_local_yaml(LEGACY_DAILY_ATTEMPT_KEY);
    if let Ok(Some(mut save)) = migrate_legacy(
        progress.as_deref(),
        course.as_deref(),
        blitz.as_deref(),
        exams.as_deref(),
        theme.as_deref(),
        daily_attempt.as_deref(),
    ) {
        save.profile.id = "default".into();
        save.profile.daily_goal = save.profile.daily_goal.max(cfg.daily.goal_xp).max(1);
        save.ensure_day(&today);
        let now = now_ms_u64();
        let env = envelope_from_parts(save.clone(), 0, now);
        write_local_envelope("default", &env);
        let _ = enqueue_outbox("default", env);
        return InitialState {
            save,
            revision: 0,
            updated_at: now,
            migrated: Some("legacy-js"),
        };
    }

    // 3) Fresh profile.
    let mut save = SaveData::default();
    save.profile.id = "default".into();
    save.profile.daily_goal = cfg.daily.goal_xp.max(1);
    save.daily.goal = save.profile.daily_goal;
    save.profile.theme = cfg.theme.default.clone();
    save.ensure_day(&today);
    InitialState {
        save,
        revision: 0,
        updated_at: 0,
        migrated: None,
    }
}

// ---------------------------------------------------------------------------
// Initial server reconcile + async flush worker
// ---------------------------------------------------------------------------
fn schedule_after_failure(ctx: AppCtx, message: &'static str) {
    let backoff = (ctx.retry_backoff.read().saturating_mul(2)).clamp(1000, 30_000);
    let mut b = ctx.retry_backoff;
    b.set(backoff);
    let mut due = ctx.sync_due;
    due.set(api::now_ms() + backoff as f64);
    let mut status = ctx.api_status;
    status.set(message);
}

fn normalize_save_for_compare(ctx: AppCtx, save: &SaveData) -> SaveData {
    let mut copy = save.clone();
    let day = ctx.day.read().clone();
    copy.ensure_day(&day);
    copy
}

/// Reconcile local + server state on startup; then leave any needed write to
/// the debounced worker (sync_due is set immediately when local wins/merges).
pub async fn initial_sync(ctx: AppCtx) {
    let profile = ctx.current_profile_id();
    let local = normalize_save_for_compare(ctx, &ctx.save.read().clone());
    let local_rev = *ctx.revision.read();
    let outbox = load_outbox(&profile);
    let has_pending = !outbox.is_empty();

    let resp = api::api_request_yaml("GET", &format!("/api/save?profile={profile}"), None).await;
    let server = match resp {
        Ok(r) if r.status == 200 => SaveFile::from_yaml(&r.body).ok(),
        Ok(r) if r.status == 404 => None,
        _ => {
            // Offline/unexpected status: keep local progress and queue a sync.
            if local.has_progress() || has_pending {
                if !has_pending {
                    let env = ctx.envelope();
                    enqueue_local_envelope(&profile, &env);
                }
                let mut backoff = ctx.retry_backoff;
                backoff.set(2000);
                let mut due = ctx.sync_due;
                due.set(api::now_ms() + 1500.0);
                let mut status = ctx.api_status;
                status.set("Offline · queued locally");
            }
            return;
        }
    };

    let Some(server) = server else {
        // Called only on 404 (unexpected); treat like empty server.
        if local.has_progress() || has_pending {
            let env = ctx.envelope();
            enqueue_local_envelope(&profile, &env);
            let mut due = ctx.sync_due;
            due.set(api::now_ms());
        }
        return;
    };
    let server_save = normalize_save_for_compare(ctx, &server.save);

    if !local.has_progress() && !has_pending {
        if server.save.has_progress() || server.revision > local_rev {
            ctx.adopt_envelope(&server, "Synced from server · YAML");
        } else {
            let mut status = ctx.api_status;
            status.set("Saved · local");
        }
        return;
    }

    // From here local has progress, a pending outbox, or both.
    if server.revision > local_rev && !has_pending {
        // Server is newer. Merge any local-only progress, otherwise adopt server.
        let mut merged = server_save.clone();
        merged.merge_progress(&local);
        if merged.to_yaml() == server_save.to_yaml() {
            ctx.adopt_envelope(&server, "Synced from server · YAML");
        } else {
            let new_rev = server.revision.saturating_add(1);
            let now = now_ms_u64();
            let env = envelope_from_parts(merged.clone(), new_rev, now);
            ctx.adopt_envelope(&env, "Merged newer server save · syncing");
            enqueue_local_envelope(&profile, &env);
            let mut due = ctx.sync_due;
            due.set(api::now_ms());
        }
        return;
    }

    if server.revision == local_rev && !has_pending {
        if local.to_yaml() == server_save.to_yaml() {
            let mut upd = ctx.updated_at;
            upd.set(server.updated_at);
            write_local_envelope(
                &profile,
                &envelope_from_parts(local.clone(), local_rev, server.updated_at),
            );
            let mut status = ctx.api_status;
            status.set("Synced · YAML");
            return;
        }
        // Same revision but differing content: merge and advance past the conflict.
        let mut merged = local.clone();
        merged.merge_progress(&server_save);
        let new_rev = server.revision.saturating_add(1);
        let now = now_ms_u64();
        let env = envelope_from_parts(merged, new_rev, now);
        ctx.adopt_envelope(&env, "Merged saved progress · syncing");
        enqueue_local_envelope(&profile, &env);
        let mut due = ctx.sync_due;
        due.set(api::now_ms());
        return;
    }

    // Local is ahead, offline, or has a pending outbox: merge server progress
    // defensively, bump revision past both sides, persist and sync.
    let mut merged = local.clone();
    merged.merge_progress(&server_save);
    let new_rev = server.revision.max(local_rev).saturating_add(1);
    let now = now_ms_u64();
    let env = envelope_from_parts(merged.clone(), new_rev, now);
    {
        let mut sig = ctx.save;
        sig.set(merged);
        let mut rev = ctx.revision;
        rev.set(new_rev);
        let mut upd = ctx.updated_at;
        upd.set(now);
        let mut status = ctx.api_status;
        status.set("Saved locally · sync pending");
    }
    write_local_envelope(&profile, &env);
    enqueue_local_envelope(&profile, &env);
    let mut due = ctx.sync_due;
    due.set(api::now_ms());
}

/// Flush one pending snapshot from the outbox to the YAML API. Handles
/// success, 409 conflict merge, HTTP errors and offline requeue.
pub async fn flush_sync(ctx: AppCtx) {
    if *ctx.syncing.read() {
        return;
    }
    if !data::app_config().save.server_sync {
        let mut due = ctx.sync_due;
        due.set(0.0);
        return;
    }
    let profile = ctx.current_profile_id();
    let mut outbox = load_outbox(&profile);
    let Some(sent) = outbox.pop() else {
        let mut due = ctx.sync_due;
        due.set(0.0);
        let mut status = ctx.api_status;
        status.set("Saved locally");
        return;
    };
    store_outbox(&profile, &outbox);
    {
        let mut syncing = ctx.syncing;
        syncing.set(true);
    }
    let result = api::api_request_yaml(
        "POST",
        &format!("/api/save?profile={profile}"),
        Some(&sent.to_yaml()),
    )
    .await;
    {
        let mut syncing = ctx.syncing;
        syncing.set(false);
    }

    match result {
        Ok(resp) if resp.status == 200 => {
            let parsed = serde_yaml_ng::from_str::<SaveResponse>(&resp.body).ok();
            let cur_rev = *ctx.revision.read();
            if let Some(ack) = parsed {
                if cur_rev == sent.revision || ack.revision > cur_rev {
                    let mut rev = ctx.revision;
                    rev.set(ack.revision);
                    let mut upd = ctx.updated_at;
                    upd.set(ack.updated_at);
                    let save = normalize_save_for_compare(ctx, &ctx.save.read().clone());
                    write_local_envelope(
                        &profile,
                        &envelope_from_parts(save, ack.revision, ack.updated_at),
                    );
                }
            }
            let mut backoff = ctx.retry_backoff;
            backoff.set(1000);
            let remaining = load_outbox(&profile);
            if remaining.is_empty() {
                let mut due = ctx.sync_due;
                due.set(0.0);
                let mut status = ctx.api_status;
                status.set("Synced · YAML");
            } else {
                let mut due = ctx.sync_due;
                due.set(api::now_ms());
                let mut status = ctx.api_status;
                status.set("Saved locally · sync pending");
            }
        }
        Ok(resp) if resp.status == 409 => match SaveFile::from_yaml(&resp.body) {
            Ok(server) => {
                let mut merged = normalize_save_for_compare(ctx, &ctx.save.read().clone());
                merged.merge_progress(&server.save);
                let new_rev = server.revision.max(*ctx.revision.read()).saturating_add(1);
                let now = now_ms_u64();
                let env = envelope_from_parts(merged.clone(), new_rev, now);
                {
                    let mut sig = ctx.save;
                    sig.set(merged);
                    let mut rev = ctx.revision;
                    rev.set(new_rev);
                    let mut upd = ctx.updated_at;
                    upd.set(now);
                    let mut backoff = ctx.retry_backoff;
                    backoff.set(1000);
                    let mut status = ctx.api_status;
                    status.set("Merged conflict · retrying sync");
                }
                write_local_envelope(&profile, &env);
                let _ = enqueue_outbox(&profile, env);
                let mut due = ctx.sync_due;
                due.set(api::now_ms() + 20.0);
                ctx.notify("Save conflict merged — retrying sync");
            }
            Err(_) => {
                let mut outbox = load_outbox(&profile);
                if outbox.is_empty() {
                    outbox.enqueue(sent);
                    store_outbox(&profile, &outbox);
                }
                schedule_after_failure(ctx, "Save conflict · queued");
            }
        },
        Ok(resp) => {
            let msg = serde_yaml_ng::from_str::<crate::api::YamlError>(&resp.body)
                .map(|e| e.error)
                .unwrap_or_else(|_| format!("HTTP {}", resp.status));
            let mut outbox = load_outbox(&profile);
            if outbox.is_empty() {
                outbox.enqueue(sent);
                store_outbox(&profile, &outbox);
            }
            schedule_after_failure(ctx, "Save rejected · queued");
            ctx.notify(format!("Save sync error: {msg}"));
        }
        Err(_) => {
            // Offline: keep the newer pending if a commit happened during flight.
            let mut outbox = load_outbox(&profile);
            if outbox.is_empty() {
                outbox.enqueue(sent);
                store_outbox(&profile, &outbox);
            }
            schedule_after_failure(ctx, "Offline · queued locally");
        }
    }
}

/// Inline rich HTML typesetter (hints, choices, labels).
pub fn tex_inline_html(src: &str) -> String {
    mathnx_content::tex_html::render_inline(src)
}
