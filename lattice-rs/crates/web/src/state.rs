//! App context, hash routing, YAML save commit + server sync.

use crate::api;
use dioxus::prelude::*;
use lattice_core::api::SaveResponse;
use lattice_core::data;
use lattice_core::model::Task;
use lattice_core::save::{SaveData, SaveFile};
use lattice_core::tex;

pub const SAVE_KEY: &str = "lattice.rs.save.v1";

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
    CourseRunner { unit: String, test: bool },
    FinalOverview,
    FinalRunner,
    DeepLibrary,
    DeepLesson(String),
    Studio { preset: Option<String> },
    Transform,
    Library,
    Marathons,
    MarathonsRun { mode: String, duration: u32, run: String },
    Labs,
    LabDetail(String),
    Exams,
    ExamDetail { id: String, run: String },
}

impl Route {
    pub fn parse(hash: &str) -> Route {
        let raw = hash.trim_start_matches('#').trim_start_matches('/');
        let (path, query) = raw.split_once('?').unwrap_or((raw, ""));
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let q = |key: &str| -> Option<String> {
            query.split('&').find_map(|kv| {
                let (k, v) = kv.split_once('=')?;
                if k == key { Some(v.to_string()) } else { None }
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
            ["calculus", unit, "practice"] => Route::CourseRunner { unit: (*unit).to_string(), test: false },
            ["calculus", unit, "test"] => Route::CourseRunner { unit: (*unit).to_string(), test: true },
            ["studio"] => Route::Studio { preset: q("preset") },
            ["studio", id] => Route::Studio { preset: Some((*id).to_string()) },
            ["transform"] => Route::Transform,
            ["library"] => Route::Library,
            ["marathons"] => Route::Marathons,
            ["marathons", "run", mode] => {
                let dur = q("duration").and_then(|v| v.parse().ok()).unwrap_or(300);
                Route::MarathonsRun { mode: (*mode).to_string(), duration: dur, run: q("run").unwrap_or_default() }
            }
            ["labs"] => Route::Labs,
            ["labs", id] => Route::LabDetail((*id).to_string()),
            ["exams"] => Route::Exams,
            ["exams", id] => Route::ExamDetail { id: (*id).to_string(), run: q("run").unwrap_or_default() },
            _ => Route::Home,
        }
    }

    pub fn is_focus(&self) -> bool {
        matches!(self,
            Route::QuizPlay | Route::Daily | Route::CourseRunner { .. } | Route::FinalRunner
            | Route::MarathonsRun { .. } | Route::ExamDetail { .. }
        )
    }

    pub fn root(&self) -> &'static str {
        match self {
            Route::Home | Route::QuizBuilder | Route::QuizPlay | Route::Daily | Route::Paths | Route::PathDetail(_) | Route::Trainer(_) => "practice",
            Route::Calculus | Route::CalculusUnit(_) | Route::CourseRunner { .. } | Route::FinalOverview | Route::FinalRunner | Route::DeepLibrary | Route::DeepLesson(_) => "calculus",
            Route::Studio { .. } => "studio",
            Route::Transform => "transform",
            Route::Library => "library",
            Route::Marathons | Route::MarathonsRun { .. } => "marathons",
            Route::Labs | Route::LabDetail(_) => "labs",
            Route::Exams | Route::ExamDetail { .. } => "exams",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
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
    // Best-effort sync read of data-theme attribute; state provider overrides.
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|e| e.get_attribute("data-theme"))
        .unwrap_or_else(|| "paper".into())
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub save: Signal<SaveData>,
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
        let target = if hash.starts_with('#') { hash.to_string() } else { format!("#{hash}") };
        if let Some(win) = web_sys::window() {
            if let Ok(loc) = win.location().set_hash(&target) {
                let _ = loc;
            }
        }
        let mut r = route; r.set(Route::parse(&target));
        api::scroll_top();
    }
    pub fn notify(&self, msg: impl Into<String>) {
        let mut toast = self.toast;
        toast.set(Some(msg.into()));
    }
    pub fn commit(&self, f: impl FnOnce(&mut SaveData)) {
        let mut sig = self.save;
        let mut copy = sig.read().clone();
        let day = self.day.read().clone();
        copy.ensure_day(&day);
        f(&mut copy);
        sig.set(copy.clone());
        let file = SaveFile {
            version: lattice_core::save::SAVE_VERSION,
            saved_at: Some(format!("unix:{}", (api::now_ms() / 1000.0) as u64)),
            save: copy,
        };
        let yaml = file.to_yaml();
        api::save_local_yaml(SAVE_KEY, &yaml);
        let mut status = self.api_status;
        spawn(async move {
            match api::api_post_yaml("/api/save", &yaml).await {
                Ok(resp) => {
                    if let Ok(r) = serde_yaml::from_str::<SaveResponse>(&resp) {
                        status.set(if r.ok { "YAML saved · server synced" } else { "YAML saved · local" });
                    } else {
                        status.set("YAML saved · local");
                    }
                }
                Err(_) => status.set("YAML saved · local (API offline)"),
            }
        });
    }
    pub fn set_quiz_play(&self, session: Option<QuizSession>) { let mut s = self.quiz_play; s.set(session); }
    pub fn set_save(&self, data: SaveData) { let mut s = self.save; s.set(data); }
    pub fn set_quiz_topic(&self, topic: &str) { let mut s = self.quiz_topic; s.set(topic.to_string()); }
    pub fn set_blitz_duration(&self, secs: u32) { let mut s = self.blitz_duration; s.set(secs); }
    pub fn toggle_theme(&self) {
        let mut sig = self.save;
        let next = {
            let cur = sig.read().profile.theme.clone();
            if cur == "midnight" { "paper" } else { "midnight" }
        };
        sig.write().profile.theme = next.to_string();
        api::set_document_theme(next);
        self.commit(|s| s.profile.theme = next.to_string());
    }
}

pub fn load_initial_save() -> SaveData {
    if let Some(raw) = api::load_local_yaml(SAVE_KEY) {
        if let Ok(file) = SaveFile::from_yaml(&raw) { return file.save; }
        if let Ok(save) = SaveData::from_yaml(&raw) { return save; }
    }
    let mut s = SaveData::default();
    s.profile.daily_goal = data::app_config().daily.goal_xp.max(1);
    s.daily.goal = s.profile.daily_goal;
    s.profile.theme = data::app_config().theme.default.clone();
    s
}

pub fn clean_markdown(text: &str) -> String {
    text.replace("**", "").replace("__", "").replace('`', "").replace('*', "")
}

pub fn tex_plain(src: &str) -> String {
    let t = clean_markdown(src);
    tex::render(&t)
}
