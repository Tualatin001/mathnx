//! YAML save model: progress, daily goal/streak, modes, course mastery,
//! deep lessons, blitz/exam bests. One readable versioned YAML envelope is
//! used locally and over the YAML API.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

pub const SAVE_SCHEMA: &str = "lattice.save";
pub const SAVE_VERSION: u32 = 1;
pub const OUTBOX_SCHEMA: &str = "lattice.outbox";
pub const OUTBOX_VERSION: u32 = 1;

fn default_goal() -> u32 {
    60
}
fn default_theme() -> String {
    "paper".into()
}
fn default_profile_name() -> String {
    "Learner".into()
}
fn default_profile_id() -> String {
    "default".into()
}
fn default_save_schema() -> String {
    SAVE_SCHEMA.into()
}
fn default_outbox_schema() -> String {
    OUTBOX_SCHEMA.into()
}

/// Normalise a profile id into a safe storage key / filename slug.
pub fn slugify_profile(raw: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let out = out.trim_matches('-').to_string();
    let out = if out.is_empty() {
        "default".to_string()
    } else {
        out
    };
    out.chars().take(40).collect()
}

/// Versioned save envelope. `revision` implements optimistic concurrency;
/// `updated_at` is Unix epoch milliseconds. Both default to 0 so legacy local
/// saves from before the sync protocol migrate smoothly.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveFile {
    #[serde(default = "default_save_schema")]
    pub schema: String,
    pub version: u32,
    pub revision: u64,
    pub updated_at: u64,
    pub save: SaveData,
}

impl Default for SaveFile {
    fn default() -> Self {
        Self::new(SaveData::default())
    }
}

impl SaveFile {
    pub fn new(save: SaveData) -> Self {
        Self {
            schema: SAVE_SCHEMA.into(),
            version: SAVE_VERSION,
            revision: 0,
            updated_at: 0,
            save,
        }
    }
    pub fn with_meta(mut self, revision: u64, updated_at: u64) -> Self {
        self.revision = revision;
        self.updated_at = updated_at;
        self
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SAVE_SCHEMA {
            return Err(format!(
                "save schema is '{}' (expected '{SAVE_SCHEMA}')",
                self.schema
            ));
        }
        if self.version != SAVE_VERSION {
            return Err(format!(
                "save version {} is unsupported (supported: {SAVE_VERSION})",
                self.version
            ));
        }
        if self.save.version != SAVE_VERSION {
            return Err(format!(
                "save payload version {} is unsupported",
                self.save.version
            ));
        }
        Ok(())
    }
    pub fn to_yaml(&self) -> String {
        serde_yaml_ng::to_string(self).unwrap_or_default()
    }
    /// Compatibility loader for legacy local saves (missing schema defaults to
    /// `lattice.save`, missing revision/updated_at default to 0).
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let file: Self = serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())?;
        file.validate()?;
        Ok(file)
    }
    /// Strict loader for explicit API/UI documents: requires the envelope keys
    /// `schema`, `version`, `revision`, `updated_at` and `save` to be present.
    pub fn from_yaml_strict(raw: &str) -> Result<Self, String> {
        let value: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())?;
        let map = value
            .as_mapping()
            .ok_or_else(|| "save document must be a YAML mapping".to_string())?;
        const REQUIRED: [&str; 5] = ["schema", "version", "revision", "updated_at", "save"];
        for key in REQUIRED {
            if !map.contains_key(serde_yaml_ng::Value::String(key.to_string())) {
                return Err(format!("save envelope is missing top-level '{key}'"));
            }
        }
        for key in map.keys() {
            let Some(name) = key.as_str() else {
                return Err("save envelope keys must be strings".into());
            };
            if !REQUIRED.contains(&name) {
                return Err(format!("unknown top-level save envelope field '{name}'"));
            }
        }
        let file: Self = serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())?;
        file.validate()?;
        Ok(file)
    }
}

/// Local offline outbox: full-state YAML snapshots waiting to sync. Snapshots
/// are coalesced per profile (the newest snapshot already contains all prior
/// progress), while still keeping a real persisted queue for retries.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct OutboxFile {
    #[serde(default = "default_outbox_schema")]
    pub schema: String,
    pub version: u32,
    pub profile_id: String,
    pub pending: Vec<SaveFile>,
}

impl Default for OutboxFile {
    fn default() -> Self {
        Self {
            schema: default_outbox_schema(),
            version: OUTBOX_VERSION,
            profile_id: "default".into(),
            pending: Vec::new(),
        }
    }
}

impl OutboxFile {
    pub fn new(profile_id: &str) -> Self {
        Self {
            profile_id: slugify_profile(profile_id),
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != OUTBOX_SCHEMA {
            return Err(format!("outbox schema '{}' is unsupported", self.schema));
        }
        if self.version != OUTBOX_VERSION {
            return Err(format!("outbox version {} is unsupported", self.version));
        }
        Ok(())
    }
    pub fn to_yaml(&self) -> String {
        serde_yaml_ng::to_string(self).unwrap_or_default()
    }
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let out: Self = serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())?;
        out.validate()?;
        Ok(out)
    }
    pub fn enqueue(&mut self, file: SaveFile) {
        let profile = file.save.profile_id();
        self.pending
            .retain(|pending| pending.save.profile_id() != profile);
        self.pending.push(file);
        if self.pending.len() > 8 {
            let drop = self.pending.len() - 8;
            self.pending.drain(0..drop);
        }
        self.profile_id = profile;
    }
    pub fn next(&self) -> Option<&SaveFile> {
        self.pending.first()
    }
    pub fn pop(&mut self) -> Option<SaveFile> {
        if self.pending.is_empty() {
            None
        } else {
            Some(self.pending.remove(0))
        }
    }
    pub fn prepend(&mut self, file: SaveFile) {
        self.pending.insert(0, file);
    }
    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub profile: Profile,
    pub xp: u64,
    pub solved: u64,
    pub attempts: u64,
    pub sessions: u64,
    pub day_streak: u32,
    pub last_day: Option<String>,
    pub daily: DailySave,
    pub modes: BTreeMap<String, ModeStat>,
    pub course: CourseSave,
    pub blitz: BlitzSave,
    pub exams: ExamSave,
    pub daily_attempt: u32,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: SAVE_VERSION,
            profile: Profile::default(),
            xp: 0,
            solved: 0,
            attempts: 0,
            sessions: 0,
            day_streak: 0,
            last_day: None,
            daily: DailySave {
                date: String::new(),
                xp: 0,
                goal: default_goal(),
            },
            modes: BTreeMap::new(),
            course: CourseSave::default(),
            blitz: BlitzSave::default(),
            exams: ExamSave::default(),
            daily_attempt: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub theme: String,
    pub daily_goal: u32,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            id: default_profile_id(),
            name: default_profile_name(),
            theme: default_theme(),
            daily_goal: default_goal(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DailySave {
    pub date: String,
    pub xp: u32,
    pub goal: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ModeStat {
    pub solved: u64,
    pub attempts: u64,
    pub best: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CourseSave {
    pub units: BTreeMap<String, UnitSave>,
    #[serde(rename = "final")]
    pub final_exam: FinalSave,
    pub deep_lessons: BTreeMap<String, bool>,
    pub history: Vec<HistoryItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UnitSave {
    pub solved: u64,
    pub first_try: u64,
    pub attempts: u64,
    pub subtopics: BTreeMap<String, SubtopicSave>,
    pub best_test_pct: u32,
    pub test_passed: bool,
    pub test_attempts: u32,
    pub last_test_pct: Option<u32>,
    pub last_practice_day: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SubtopicSave {
    pub seen: u32,
    pub first_try: u32,
    pub misses: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FinalSave {
    pub best_pct: u32,
    pub passed: bool,
    pub attempts: u32,
    pub last_pct: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HistoryItem {
    pub kind: String,
    pub id: String,
    pub pct: u32,
    pub passed: bool,
    pub day: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BlitzSave {
    pub bests: BTreeMap<String, BlitzBest>,
    pub runs: Vec<BlitzRunSave>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BlitzBest {
    pub solved: u32,
    pub first_try: u32,
    pub accuracy: f64,
    pub best_combo: u32,
    pub xp: u32,
    pub day: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BlitzRunSave {
    pub mode: String,
    pub solved: u32,
    pub first_try: u32,
    pub attempts: u32,
    pub accuracy: f64,
    pub best_combo: u32,
    pub xp: u32,
    pub duration_secs: u32,
    pub day: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamSave {
    pub bests: BTreeMap<String, ExamBest>,
    pub attempts: Vec<ExamAttemptSave>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamBest {
    pub pct: f64,
    pub correct: u32,
    pub total: u32,
    pub day: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamAttemptSave {
    pub exam_id: String,
    pub title: String,
    pub correct: u32,
    pub total: u32,
    pub pct: f64,
    pub elapsed_secs: u64,
    pub day: String,
}

impl SaveData {
    /// True when any durable progress exists (used for initial sync/merge).
    pub fn has_progress(&self) -> bool {
        self.xp > 0
            || self.solved > 0
            || self.attempts > 0
            || self.sessions > 0
            || !self.modes.is_empty()
            || !self.course.units.is_empty()
            || self.course.deep_lessons.values().any(|v| *v)
            || !self.blitz.bests.is_empty()
            || !self.blitz.runs.is_empty()
            || !self.exams.bests.is_empty()
            || !self.exams.attempts.is_empty()
    }

    /// Stable profile slug used for local keys and server save filenames.
    pub fn profile_id(&self) -> String {
        let raw = if self.profile.id.trim().is_empty() {
            &self.profile.name
        } else {
            &self.profile.id
        };
        slugify_profile(raw)
    }

    /// Monotonic merge of two progress snapshots (used to resolve 409 conflicts
    /// and merge legacy / multi-tab saves without losing earned progress).
    pub fn merge_progress(&mut self, other: &SaveData) {
        self.xp = self.xp.max(other.xp);
        self.solved = self.solved.max(other.solved);
        self.attempts = self.attempts.max(other.attempts);
        self.sessions = self.sessions.max(other.sessions);
        self.day_streak = self.day_streak.max(other.day_streak);
        self.last_day = match (&self.last_day, &other.last_day) {
            (Some(a), Some(b)) => Some(if a >= b { a.clone() } else { b.clone() }),
            (a, b) => a.clone().or_else(|| b.clone()),
        };
        if self.profile.id.trim().is_empty()
            || (self.profile.id == "default" && other.profile.id != "default")
        {
            self.profile.id = other.profile.id.clone();
        }
        if self.profile.name == "Learner" && !other.profile.name.is_empty() {
            self.profile.name = other.profile.name.clone();
        }
        if self.profile.theme != other.profile.theme && self.profile.theme == "paper" {
            self.profile.theme = other.profile.theme.clone();
        }
        self.profile.daily_goal = self.profile.daily_goal.max(other.profile.daily_goal);
        if other.daily.date > self.daily.date {
            self.daily = other.daily.clone();
        } else if other.daily.date == self.daily.date {
            self.daily.xp = self.daily.xp.max(other.daily.xp);
            self.daily.goal = self.daily.goal.max(other.daily.goal);
        }
        self.daily.goal = self.daily.goal.max(self.profile.daily_goal);

        for (mode, om) in &other.modes {
            let entry = self.modes.entry(mode.clone()).or_default();
            entry.solved = entry.solved.max(om.solved);
            entry.attempts = entry.attempts.max(om.attempts);
            entry.best = entry.best.max(om.best);
        }
        for (unit, ou) in &other.course.units {
            let u = self.course.units.entry(unit.clone()).or_default();
            let was_passed = u.test_passed;
            u.solved = u.solved.max(ou.solved);
            u.first_try = u.first_try.max(ou.first_try);
            u.attempts = u.attempts.max(ou.attempts);
            for (sub, os) in &ou.subtopics {
                let s = u.subtopics.entry(sub.clone()).or_default();
                s.seen = s.seen.max(os.seen);
                s.first_try = s.first_try.max(os.first_try);
                s.misses = s.misses.max(os.misses);
            }
            u.best_test_pct = u.best_test_pct.max(ou.best_test_pct);
            u.test_passed = was_passed || ou.test_passed;
            u.test_attempts = u.test_attempts.max(ou.test_attempts);
            u.last_test_pct = match (u.last_test_pct, ou.last_test_pct) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
            u.last_practice_day = match (&u.last_practice_day, &ou.last_practice_day) {
                (Some(a), Some(b)) => Some(if a >= b { a.clone() } else { b.clone() }),
                (a, b) => a.clone().or_else(|| b.clone()),
            };
        }
        let fs = &mut self.course.final_exam;
        fs.best_pct = fs.best_pct.max(other.course.final_exam.best_pct);
        fs.passed = fs.passed || other.course.final_exam.passed;
        fs.attempts = fs.attempts.max(other.course.final_exam.attempts);
        fs.last_pct = match (fs.last_pct, other.course.final_exam.last_pct) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        for (lesson, done) in &other.course.deep_lessons {
            let entry = self
                .course
                .deep_lessons
                .entry(lesson.clone())
                .or_insert(false);
            *entry = *entry || *done;
        }
        {
            let mut seen = HashSet::new();
            let mut merged = Vec::new();
            for h in self
                .course
                .history
                .iter()
                .chain(other.course.history.iter())
            {
                let key = format!("{}|{}|{}|{}|{}", h.kind, h.id, h.pct, h.passed, h.day);
                if seen.insert(key) {
                    merged.push(h.clone());
                }
            }
            merged.sort_by(|a, b| b.day.cmp(&a.day));
            merged.truncate(80);
            self.course.history = merged;
        }
        for (mode, ob) in &other.blitz.bests {
            let b = self.blitz.bests.entry(mode.clone()).or_default();
            let self_better = b.solved > ob.solved
                || (b.solved == ob.solved && b.accuracy >= ob.accuracy && b.xp >= ob.xp);
            if !self_better || b.day.is_empty() {
                b.solved = b.solved.max(ob.solved);
                b.first_try = b.first_try.max(ob.first_try);
                b.accuracy = b.accuracy.max(ob.accuracy);
                b.best_combo = b.best_combo.max(ob.best_combo);
                b.xp = b.xp.max(ob.xp);
                if ob.day > b.day {
                    b.day = ob.day.clone();
                }
            }
        }
        {
            let mut seen = HashSet::new();
            let mut runs = Vec::new();
            for r in self.blitz.runs.iter().chain(other.blitz.runs.iter()) {
                let key = format!(
                    "{}|{}|{}|{}|{}|{}",
                    r.mode, r.day, r.solved, r.attempts, r.xp, r.duration_secs
                );
                if seen.insert(key) {
                    runs.push(r.clone());
                }
            }
            runs.sort_by(|a, b| b.day.cmp(&a.day));
            runs.truncate(40);
            self.blitz.runs = runs;
        }
        for (exam, ob) in &other.exams.bests {
            let b = self.exams.bests.entry(exam.clone()).or_default();
            if ob.pct > b.pct || (ob.pct == b.pct && ob.correct > b.correct) || b.day.is_empty() {
                b.pct = b.pct.max(ob.pct);
                b.correct = b.correct.max(ob.correct);
                b.total = b.total.max(ob.total);
                if ob.day > b.day {
                    b.day = ob.day.clone();
                }
            }
        }
        {
            let mut seen = HashSet::new();
            let mut attempts = Vec::new();
            for a in self
                .exams
                .attempts
                .iter()
                .chain(other.exams.attempts.iter())
            {
                let key = format!(
                    "{}|{}|{}|{}|{}",
                    a.exam_id, a.day, a.correct, a.total, a.elapsed_secs
                );
                if seen.insert(key) {
                    attempts.push(a.clone());
                }
            }
            attempts.sort_by(|a, b| b.day.cmp(&a.day));
            attempts.truncate(40);
            self.exams.attempts = attempts;
        }
        self.daily_attempt = self.daily_attempt.max(other.daily_attempt);
    }

    pub fn to_yaml(&self) -> String {
        serde_yaml_ng::to_string(self).unwrap_or_default()
    }
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())
    }
    pub fn ensure_day(&mut self, day: &str) {
        if self.daily.date != day {
            self.daily.date = day.to_string();
            self.daily.xp = 0;
            if self.daily.goal == 0 {
                self.daily.goal = self.profile.daily_goal.max(1);
            }
        }
        if self.daily.goal == 0 {
            self.daily.goal = self.profile.daily_goal.max(1);
        }
    }
    pub fn daily_pct(&self) -> f32 {
        if self.daily.goal == 0 {
            0.0
        } else {
            (self.daily.xp as f32 / self.daily.goal as f32).clamp(0.0, 1.0)
        }
    }
    fn touch_day(&mut self, day: &str) {
        if self.last_day.as_deref() == Some(day) {
            return;
        }
        // streak increments on consecutive calendar days; otherwise reset to 1.
        self.day_streak = match &self.last_day {
            Some(prev) if is_next_day(prev, day) => self.day_streak + 1,
            _ => 1,
        };
        self.last_day = Some(day.to_string());
    }
    pub fn record_answer(&mut self, mode: &str, correct: bool, xp: u32, day: &str) {
        self.ensure_day(day);
        self.attempts += 1;
        let entry = self.modes.entry(mode.to_string()).or_default();
        entry.attempts += 1;
        if correct {
            self.solved += 1;
            self.xp += xp as u64;
            self.daily.xp += xp;
            entry.solved += 1;
            self.touch_day(day);
        }
    }
    pub fn record_session(&mut self) {
        self.sessions += 1;
    }
    pub fn record_practice(
        &mut self,
        unit: &str,
        subtopic: &str,
        first_try: bool,
        attempts: u32,
        day: &str,
    ) {
        let u = self.course.units.entry(unit.to_string()).or_default();
        u.solved += 1;
        if first_try {
            u.first_try += 1;
        }
        u.attempts += attempts as u64;
        u.last_practice_day = Some(day.to_string());
        let sub = u.subtopics.entry(subtopic.to_string()).or_default();
        sub.seen += 1;
        if first_try {
            sub.first_try += 1;
        }
        sub.misses += attempts;
    }
    pub fn record_unit_test(
        &mut self,
        unit: &str,
        pct: u32,
        first_try: u32,
        total: u32,
        day: &str,
    ) {
        let passed = pct >= 70;
        let u = self.course.units.entry(unit.to_string()).or_default();
        u.test_attempts += 1;
        u.last_test_pct = Some(pct);
        u.best_test_pct = u.best_test_pct.max(pct);
        if passed {
            u.test_passed = true;
        }
        let _ = (first_try, total);
        self.course.history.insert(
            0,
            HistoryItem {
                kind: "unit-test".into(),
                id: unit.into(),
                pct,
                passed,
                day: day.into(),
            },
        );
        self.course.history.truncate(80);
    }
    pub fn record_final(&mut self, pct: u32, _first_try: u32, _total: u32, day: &str) {
        let passed = pct >= 70;
        let f = &mut self.course.final_exam;
        f.attempts += 1;
        f.last_pct = Some(pct);
        f.best_pct = f.best_pct.max(pct);
        if passed {
            f.passed = true;
        }
        self.course.history.insert(
            0,
            HistoryItem {
                kind: "final".into(),
                id: "final".into(),
                pct,
                passed,
                day: day.into(),
            },
        );
        self.course.history.truncate(80);
    }
    pub fn record_deep_lesson(&mut self, lesson_id: &str, completed: bool) {
        self.course
            .deep_lessons
            .insert(lesson_id.to_string(), completed);
    }
    pub fn deep_done(&self, lesson_id: &str) -> bool {
        self.course
            .deep_lessons
            .get(lesson_id)
            .copied()
            .unwrap_or(false)
    }
    pub fn unit_save(&self, unit: &str) -> UnitSave {
        self.course.units.get(unit).cloned().unwrap_or_default()
    }
    pub fn unit_mastery(&self, unit: &str) -> f32 {
        let u = self.unit_save(unit);
        if u.test_passed {
            1.0
        } else {
            ((u.solved as f32) * 0.08).min(0.85)
        }
    }
    pub fn deep_progress(&self, ids: &[String]) -> (usize, usize) {
        let done = ids.iter().filter(|id| self.deep_done(id)).count();
        (done, ids.len())
    }
    pub fn unit_test_passed(&self, unit: &str) -> bool {
        self.unit_save(unit).test_passed
    }
    pub fn final_passed(&self) -> bool {
        self.course.final_exam.passed
    }
    pub fn mode_solved(&self, mode: &str) -> u64 {
        self.modes.get(mode).map(|m| m.solved).unwrap_or(0)
    }
    #[allow(clippy::too_many_arguments)]
    pub fn save_blitz(
        &mut self,
        mode: &str,
        solved: u32,
        first_try: u32,
        attempts: u32,
        accuracy: f64,
        best_combo: u32,
        xp: u32,
        duration_secs: u32,
        day: &str,
    ) {
        let best = self.blitz.bests.entry(mode.to_string()).or_default();
        if solved > best.solved || best.day.is_empty() {
            best.solved = solved.max(best.solved);
            best.first_try = best.first_try.max(first_try);
            best.accuracy = accuracy;
            best.best_combo = best.best_combo.max(best_combo);
            best.xp = best.xp.max(xp);
            best.day = day.to_string();
        }
        self.blitz.runs.insert(
            0,
            BlitzRunSave {
                mode: mode.into(),
                solved,
                first_try,
                attempts,
                accuracy,
                best_combo,
                xp,
                duration_secs,
                day: day.into(),
            },
        );
        self.blitz.runs.truncate(40);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn save_exam(
        &mut self,
        exam_id: &str,
        title: &str,
        correct: u32,
        total: u32,
        pct: f64,
        elapsed_secs: u64,
        day: &str,
    ) {
        let best = self.exams.bests.entry(exam_id.to_string()).or_default();
        if pct >= best.pct || best.day.is_empty() {
            best.pct = best.pct.max(pct);
            best.correct = best.correct.max(correct);
            best.total = total;
            best.day = day.to_string();
        }
        self.exams.attempts.insert(
            0,
            ExamAttemptSave {
                exam_id: exam_id.into(),
                title: title.into(),
                correct,
                total,
                pct,
                elapsed_secs,
                day: day.into(),
            },
        );
        self.exams.attempts.truncate(40);
    }
    /// Progress inference for guided path steps.
    pub fn step_done(&self, kind: &str, id: &str) -> bool {
        match kind {
            "deep" => self.deep_done(id),
            "unit-test" => self.unit_test_passed(id),
            "final" => self.final_passed(),
            "lab" => self.mode_solved(&format!("lab:{id}")) > 0,
            "trainer" => self.mode_solved(id) > 0,
            "blitz" => self.mode_solved(&format!("marathon:{id}")) > 0,
            "quiz" => self.mode_solved(&format!("autoquiz:{id}")) > 0,
            "exam" => self.exams.bests.contains_key(id),
            "problem" => self.mode_solved(&format!("potd:{id}")) > 0,
            _ => false,
        }
    }
}

fn is_next_day(prev: &str, day: &str) -> bool {
    // YYYY-MM-DD strings: allow same-or-next by formatting via simple date math.
    let parse = |s: &str| -> Option<(i32, u32, u32)> {
        let mut it = s.split('-');
        let y = it.next()?.parse().ok()?;
        let m = it.next()?.parse().ok()?;
        let d = it.next()?.parse().ok()?;
        Some((y, m, d))
    };
    let (Some((y1, m1, d1)), Some((y2, m2, d2))) = (parse(prev), parse(day)) else {
        return false;
    };
    // Civil date to days (Howard Hinnant algorithm).
    fn days(y: i32, m: u32, d: u32) -> i64 {
        let y = y as i64 - if m <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = ((m as i64) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + (d as i64) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
    days(y2, m2, d2) - days(y1, m1, d1) == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_roundtrip_and_progress() {
        let mut s = SaveData::default();
        s.record_answer("autoquiz:mixed", true, 10, "2026-12-26");
        s.record_answer("autoquiz:mixed", false, 0, "2026-12-26");
        assert_eq!(s.xp, 10);
        assert_eq!(s.day_streak, 1);
        assert_eq!(s.daily.xp, 10);
        s.record_practice("limits", "limits", true, 0, "2026-12-26");
        s.record_unit_test("limits", 75, 9, 12, "2026-12-26");
        assert!(s.unit_test_passed("limits"));
        s.record_deep_lesson("calc-limits", true);
        assert!(s.step_done("deep", "calc-limits"));
        assert!(s.step_done("unit-test", "limits"));
        let yaml = SaveFile::new(s).with_meta(3, 1_700_000_000_000).to_yaml();
        assert!(yaml.contains("schema: lattice.save"));
        assert!(yaml.contains("revision: 3"));
        assert!(yaml.contains("deep_lessons:"));
        let parsed = SaveFile::from_yaml(&yaml).unwrap();
        assert_eq!(parsed.revision, 3);
        assert_eq!(parsed.save.xp, 10);
        assert!(parsed.save.unit_test_passed("limits"));
    }

    #[test]
    fn streak_moves_on_consecutive_days() {
        let mut s = SaveData::default();
        s.record_answer("quiz", true, 5, "2026-12-25");
        s.record_answer("quiz", true, 5, "2026-12-26");
        assert_eq!(s.day_streak, 2);
        s.record_answer("quiz", true, 5, "2026-12-28");
        assert_eq!(s.day_streak, 1);
    }

    #[test]
    fn save_envelope_rejects_bad_schema_or_version() {
        let mut file = SaveFile::new(SaveData::default());
        assert!(file.validate().is_ok());
        file.schema = "wrong".into();
        assert!(file.validate().is_err());
        let mut file = SaveFile::new(SaveData::default());
        file.version = 99;
        assert!(file.validate().is_err());
        let mut file = SaveFile::new(SaveData::default());
        file.save.version = 99;
        assert!(file.validate().is_err());
    }

    #[test]
    fn strict_loader_requires_envelope_keys() {
        let bare = SaveData::default().to_yaml();
        assert!(SaveFile::from_yaml_strict(&bare).is_err());
        let ok = SaveFile::new(SaveData::default()).to_yaml();
        assert!(SaveFile::from_yaml_strict(&ok).is_ok());
        let extra = format!("{ok}unexpected_field: 1\n");
        let err = SaveFile::from_yaml_strict(&extra).unwrap_err();
        assert!(
            err.contains("unknown top-level save envelope field"),
            "{err}"
        );
        // Compatibility loader still accepts pre-schema local saves.
        let legacy = format!(
            "version: 1\nsaved_at: null\nsave:\n{}",
            SaveData::default()
                .to_yaml()
                .lines()
                .map(|l| format!("  {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert_eq!(SaveFile::from_yaml(&legacy).unwrap().revision, 0);
    }

    #[test]
    fn profile_slugs_are_safe_and_stable() {
        assert_eq!(slugify_profile("Learner One"), "learner-one");
        assert_eq!(slugify_profile("  "), "default");
        assert_eq!(slugify_profile("../etc/passwd"), "etc-passwd");
        let mut s = SaveData::default();
        s.profile.id = "Alice_2".into();
        assert_eq!(s.profile_id(), "alice_2");
    }

    #[test]
    fn merge_progress_is_monotonic_and_deduplicates() {
        let mut a = SaveData::default();
        a.record_answer("quiz", true, 10, "2026-12-26");
        a.record_practice("limits", "limits", true, 0, "2026-12-26");
        a.record_deep_lesson("calc-limits", true);
        let mut b = SaveData::default();
        b.record_answer("quiz", true, 5, "2026-12-27");
        b.record_practice("limits", "limits", false, 2, "2026-12-27");
        b.record_unit_test("limits", 80, 9, 12, "2026-12-27");
        b.record_deep_lesson("calc-limits", true);
        b.record_deep_lesson("la-eigen", true);
        a.merge_progress(&b);
        // Progress snapshots merge monotonically (max of each counter), never summing duplicates.
        assert_eq!(a.xp, 10);
        assert_eq!(a.solved, 1);
        assert!(a.unit_test_passed("limits"));
        assert_eq!(a.course.units["limits"].solved, 1);
        assert_eq!(a.course.units["limits"].subtopics["limits"].misses, 2);
        assert!(a.deep_done("la-eigen"));
        assert_eq!(a.daily.date, "2026-12-27");
        assert_eq!(a.daily.xp, 5);
        // Idempotent + commutative on the maxima.
        let c = a.clone();
        a.merge_progress(&b);
        assert_eq!(a.xp, c.xp);
        let mut d = b.clone();
        d.merge_progress(&c);
        d.merge_progress(&a);
        assert_eq!(d.course.units["limits"].solved, 1);
        assert!(d.unit_test_passed("limits"));
    }

    #[test]
    fn outbox_coalesces_pending_snapshots() {
        let mut out = OutboxFile::new("default");
        assert!(out.is_empty());
        let s1 = SaveData {
            xp: 10,
            ..Default::default()
        };
        let s2 = SaveData {
            xp: 20,
            ..Default::default()
        };
        out.enqueue(SaveFile::new(s1).with_meta(1, 100));
        out.enqueue(SaveFile::new(s2).with_meta(2, 200));
        assert_eq!(out.len(), 1);
        assert_eq!(out.next().unwrap().save.xp, 20);
        let yaml = out.to_yaml();
        let mut parsed = OutboxFile::from_yaml(&yaml).unwrap();
        assert_eq!(parsed.next().unwrap().revision, 2);
        let popped = parsed.pop().unwrap();
        assert_eq!(popped.save.xp, 20);
    }
}
