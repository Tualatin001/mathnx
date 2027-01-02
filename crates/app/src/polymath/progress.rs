//! Versioned YAML progress persistence for Polymath (localStorage envelope).

use mathnx_content::polymath::Lesson;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PROGRESS_SCHEMA: &str = "mathnx.polymath.progress";
pub const PROGRESS_VERSION: u32 = 1;
pub const PROGRESS_KEY: &str = "polymath.save.yaml.v1";
/// Legacy Polymath JS store key (JSON) — read once for migration.
pub const LEGACY_PROGRESS_KEY: &str = "polymath.save.v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LessonRecord {
    pub completed: bool,
    pub step: usize,
    pub steps: Vec<bool>,
    pub xp: u32,
    pub started_at: u64,
    pub completed_at: Option<u64>,
}

impl Default for LessonRecord {
    fn default() -> Self {
        Self {
            completed: false,
            step: 0,
            steps: Vec::new(),
            xp: 0,
            started_at: 0,
            completed_at: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SparkRecord {
    pub done: bool,
    pub at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ProgressData {
    pub xp: u32,
    pub streak: u32,
    pub best_streak: u32,
    pub last_day: Option<String>,
    pub lessons: BTreeMap<String, LessonRecord>,
    pub sparks: BTreeMap<String, SparkRecord>,
    pub last_lesson: Option<String>,
    pub theme: String,
}

impl Default for ProgressData {
    fn default() -> Self {
        Self {
            xp: 0,
            streak: 0,
            best_streak: 0,
            last_day: None,
            lessons: BTreeMap::new(),
            sparks: BTreeMap::new(),
            last_lesson: None,
            theme: "dark".into(),
        }
    }
}

impl ProgressData {
    pub fn fresh() -> Self {
        Self::default()
    }

    pub fn normalized(mut self) -> Self {
        if self.theme.is_empty() {
            self.theme = "dark".into();
        }
        self
    }

    pub fn touch_day(&mut self, today: &str, yesterday: &str) {
        if self.last_day.as_deref() == Some(today) {
            return;
        }
        if self.last_day.as_deref() == Some(yesterday) {
            self.streak = self.streak.saturating_add(1);
        } else {
            self.streak = 1;
        }
        self.last_day = Some(today.to_string());
        self.best_streak = self.best_streak.max(self.streak);
    }

    pub fn current_streak(&self, today: &str, yesterday: &str) -> u32 {
        match self.last_day.as_deref() {
            Some(d) if d == today || d == yesterday => self.streak,
            _ => 0,
        }
    }

    pub fn add_xp(&mut self, amount: u32, touch: bool, today: &str, yesterday: &str) -> u32 {
        let n = amount;
        self.xp = self.xp.saturating_add(n);
        if touch {
            self.touch_day(today, yesterday);
        }
        n
    }

    pub fn ensure_lesson(&mut self, id: &str, total_steps: usize, now: u64) -> LessonRecord {
        let rec = self
            .lessons
            .entry(id.to_string())
            .or_insert_with(|| LessonRecord {
                completed: false,
                step: 0,
                steps: vec![false; total_steps],
                xp: 0,
                started_at: now,
                completed_at: None,
            });
        if rec.steps.len() != total_steps {
            let mut next = vec![false; total_steps];
            for (i, v) in rec.steps.iter().enumerate() {
                if i < total_steps {
                    next[i] = *v;
                }
            }
            rec.steps = next;
        }
        self.last_lesson = Some(id.to_string());
        rec.clone()
    }

    pub fn lesson_record(&self, id: &str) -> Option<&LessonRecord> {
        self.lessons.get(id)
    }

    pub fn set_resume_step(&mut self, id: &str, step: usize) {
        if let Some(rec) = self.lessons.get_mut(id) {
            if !rec.completed && rec.step != step {
                rec.step = step;
            }
        }
    }

    pub fn mark_step(
        &mut self,
        id: &str,
        step_index: usize,
        xp: u32,
        today: &str,
        yesterday: &str,
    ) -> u32 {
        let Some(rec) = self.lessons.get_mut(id) else {
            return 0;
        };
        if rec.steps.get(step_index).copied().unwrap_or(false) {
            if !rec.completed && !rec.steps.is_empty() {
                rec.step = (step_index + 1).min(rec.steps.len() - 1);
            }
            return 0;
        }
        if step_index >= rec.steps.len() {
            rec.steps.resize(step_index + 1, false);
        }
        rec.steps[step_index] = true;
        rec.step = (step_index + 1).min(rec.steps.len().saturating_sub(1));
        rec.xp = rec.xp.saturating_add(xp);
        self.last_lesson = Some(id.to_string());
        self.add_xp(xp, true, today, yesterday);
        xp
    }

    pub fn complete_lesson(
        &mut self,
        id: &str,
        bonus: u32,
        today: &str,
        yesterday: &str,
        now: u64,
    ) -> u32 {
        let Some(rec) = self.lessons.get_mut(id) else {
            return 0;
        };
        self.last_lesson = Some(id.to_string());
        if rec.completed {
            return 0;
        }
        rec.completed = true;
        rec.completed_at = Some(now);
        rec.xp = rec.xp.saturating_add(bonus);
        self.add_xp(bonus, true, today, yesterday);
        bonus
    }

    pub fn lesson_progress(&self, id: &str, total_steps: usize) -> f64 {
        let Some(rec) = self.lessons.get(id) else {
            return 0.0;
        };
        if rec.completed {
            return 1.0;
        }
        let done = rec.steps.iter().filter(|v| **v).count();
        (done as f64 / total_steps.max(1) as f64).min(1.0)
    }

    pub fn world_progress(&self, list: &[&Lesson]) -> f64 {
        if list.is_empty() {
            return 0.0;
        }
        let sum: f64 = list
            .iter()
            .map(|l| self.lesson_progress(&l.id, l.steps.len()))
            .sum();
        sum / list.len() as f64
    }

    pub fn completed_lesson_ids(&self) -> Vec<String> {
        self.lessons
            .iter()
            .filter(|(_, r)| r.completed)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn total_steps_done(&self) -> usize {
        self.lessons
            .values()
            .map(|r| r.steps.iter().filter(|v| **v).count())
            .sum()
    }

    pub fn resume_lesson_id(&self, all_ids: &[String]) -> Option<String> {
        let mut active: Vec<(&String, &LessonRecord)> = self
            .lessons
            .iter()
            .filter(|(_, r)| !r.completed && r.steps.iter().any(|v| *v))
            .collect();
        active.sort_by(|a, b| b.1.started_at.cmp(&a.1.started_at));
        if let Some((id, _)) = active.first() {
            return Some((*id).clone());
        }
        if let Some(last) = &self.last_lesson {
            if all_ids.contains(last)
                && !self.lessons.get(last).map(|r| r.completed).unwrap_or(false)
            {
                return Some(last.clone());
            }
        }
        all_ids
            .iter()
            .find(|id| !self.lessons.get(*id).map(|r| r.completed).unwrap_or(false))
            .or_else(|| all_ids.first())
            .cloned()
    }

    pub fn spark_record(&self, date: &str) -> Option<&SparkRecord> {
        self.sparks.get(date)
    }

    pub fn record_spark(
        &mut self,
        date: &str,
        xp: u32,
        today: &str,
        yesterday: &str,
        now: u64,
    ) -> u32 {
        if self.sparks.get(date).map(|s| s.done).unwrap_or(false) {
            return 0;
        }
        self.sparks.insert(
            date.to_string(),
            SparkRecord {
                done: true,
                at: now,
            },
        );
        self.add_xp(xp, true, today, yesterday);
        xp
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ProgressEnvelope {
    pub schema: String,
    pub version: u32,
    pub updated_at: u64,
    pub progress: ProgressData,
}

impl ProgressEnvelope {
    pub fn new(progress: ProgressData, updated_at: u64) -> Self {
        Self {
            schema: PROGRESS_SCHEMA.into(),
            version: PROGRESS_VERSION,
            updated_at,
            progress,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != PROGRESS_SCHEMA {
            return Err(format!(
                "progress schema is '{}' (expected '{PROGRESS_SCHEMA}')",
                self.schema
            ));
        }
        if self.version != PROGRESS_VERSION {
            return Err(format!(
                "progress version {} is unsupported (supported: {PROGRESS_VERSION})",
                self.version
            ));
        }
        Ok(())
    }
    pub fn to_yaml(&self) -> String {
        serde_yaml_ng::to_string(self).unwrap_or_default()
    }
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let env: Self = serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())?;
        env.validate()?;
        Ok(env)
    }
}

fn window_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn storage_get(key: &str) -> Option<String> {
    window_storage()?.get_item(key).ok().flatten()
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(ls) = window_storage() {
        let _ = ls.set_item(key, value);
    }
}

pub fn storage_remove(key: &str) {
    if let Some(ls) = window_storage() {
        let _ = ls.remove_item(key);
    }
}

/// Schedule a one-shot browser timeout without requiring a Dioxus runtime
/// context (safe from raw window keyboard listeners).
pub fn timeout(ms: i32, f: impl FnOnce() + 'static) {
    use wasm_bindgen::JsCast;
    let Some(win) = web_sys::window() else {
        return;
    };
    let mut f = Some(f);
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        if let Some(func) = f.take() {
            func();
        }
    });
    let cb: &js_sys::Function = closure.as_ref().unchecked_ref();
    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb, ms);
    closure.forget();
}

pub struct KeySubscription {
    window: web_sys::Window,
    closure: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

impl Drop for KeySubscription {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self
            .window
            .remove_event_listener_with_callback("keydown", self.closure.as_ref().unchecked_ref());
    }
}

pub fn listen_keydown<F: FnMut(web_sys::KeyboardEvent) + 'static>(f: F) -> Option<KeySubscription> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window()?;
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(f);
    let _ = window.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
    Some(KeySubscription { window, closure })
}

pub struct HashSubscription {
    window: web_sys::Window,
    closure: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

impl Drop for HashSubscription {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self.window.remove_event_listener_with_callback(
            "hashchange",
            self.closure.as_ref().unchecked_ref(),
        );
    }
}

pub fn listen_hashchange<F: FnMut() + 'static>(mut f: F) -> Option<HashSubscription> {
    use wasm_bindgen::JsCast;
    let window = web_sys::window()?;
    let closure = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || f());
    let _ = window.add_event_listener_with_callback("hashchange", closure.as_ref().unchecked_ref());
    Some(HashSubscription { window, closure })
}

pub fn now_ms() -> u64 {
    js_sys::Date::now().max(0.0) as u64
}

fn date_key(offset_days: f64) -> String {
    let ms = js_sys::Date::now() + offset_days * 86_400_000.0;
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms));
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

pub fn today_key() -> String {
    date_key(0.0)
}

pub fn yesterday_key() -> String {
    date_key(-1.0)
}

pub fn hash_str(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LegacySave {
    xp: u32,
    streak: u32,
    best_streak: u32,
    last_day: Option<String>,
    lessons: BTreeMap<String, LegacyLesson>,
    sparks: BTreeMap<String, LegacySpark>,
    last_lesson: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct LegacyLesson {
    completed: bool,
    step: usize,
    steps: Vec<bool>,
    xp: u32,
    started_at: u64,
    completed_at: Option<u64>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LegacySpark {
    done: bool,
    at: f64,
}

fn migrate_legacy_json(raw: &str) -> Option<ProgressData> {
    let legacy: LegacySave = serde_json::from_str(raw).ok()?;
    let lessons = legacy
        .lessons
        .into_iter()
        .map(|(id, r)| {
            (
                id,
                LessonRecord {
                    completed: r.completed,
                    step: r.step,
                    steps: r.steps,
                    xp: r.xp,
                    started_at: r.started_at,
                    completed_at: r.completed_at,
                },
            )
        })
        .collect();
    let sparks = legacy
        .sparks
        .into_iter()
        .map(|(date, s)| {
            (
                date,
                SparkRecord {
                    done: s.done,
                    at: s.at.max(0.0) as u64,
                },
            )
        })
        .collect();
    Some(ProgressData {
        xp: legacy.xp,
        streak: legacy.streak,
        best_streak: legacy.best_streak,
        last_day: legacy.last_day,
        lessons,
        sparks,
        last_lesson: legacy.last_lesson,
        theme: "dark".into(),
    })
}

pub fn load_progress() -> ProgressData {
    if let Some(raw) = storage_get(PROGRESS_KEY) {
        if let Ok(env) = ProgressEnvelope::from_yaml(&raw) {
            return env.progress.normalized();
        }
    }
    if let Some(raw) = storage_get(LEGACY_PROGRESS_KEY) {
        if let Some(p) = migrate_legacy_json(&raw) {
            save_progress(&p);
            storage_remove(LEGACY_PROGRESS_KEY);
            return p;
        }
    }
    ProgressData::fresh()
}

pub fn envelope_for(data: &ProgressData) -> ProgressEnvelope {
    ProgressEnvelope::new(data.clone().normalized(), now_ms())
}

pub fn export_yaml(data: &ProgressData) -> String {
    envelope_for(data).to_yaml()
}

pub fn save_progress(data: &ProgressData) {
    let env = envelope_for(data);
    storage_set(PROGRESS_KEY, &env.to_yaml());
}

pub fn copy_text(text: &str) -> bool {
    let Some(win) = web_sys::window() else {
        return false;
    };
    let _ = win.navigator().clipboard().write_text(text);
    true
}

/// Deterministic daily spark index from the local date key.
pub fn spark_for_today() -> &'static mathnx_content::polymath::Spark {
    let list = mathnx_content::polymath::sparks();
    let key = today_key();
    let idx = (hash_str(&key) as usize) % list.len().max(1);
    &list[idx]
}
