//! YAML save model: progress, daily goal/streak, modes, course mastery,
//! deep lessons, blitz/exam bests. Serialises to one readable YAML document.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SAVE_VERSION: u32 = 1;

fn default_goal() -> u32 { 60 }
fn default_theme() -> String { "paper".into() }
fn default_profile_name() -> String { "Learner".into() }

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SaveFile {
    pub version: u32,
    pub saved_at: Option<String>,
    pub save: SaveData,
}

impl SaveFile {
    pub fn new(save: SaveData) -> Self { Self { version: SAVE_VERSION, saved_at: None, save } }
    pub fn to_yaml(&self) -> String { serde_yaml::to_string(self).unwrap_or_default() }
    pub fn from_yaml(raw: &str) -> Result<Self, String> { serde_yaml::from_str(raw).map_err(|e| e.to_string()) }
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
            xp: 0, solved: 0, attempts: 0, sessions: 0, day_streak: 0, last_day: None,
            daily: DailySave { date: String::new(), xp: 0, goal: default_goal() },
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
    pub name: String,
    pub theme: String,
    pub daily_goal: u32,
}
impl Default for Profile {
    fn default() -> Self {
        Self { name: default_profile_name(), theme: default_theme(), daily_goal: default_goal() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DailySave { pub date: String, pub xp: u32, pub goal: u32 }

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ModeStat { pub solved: u64, pub attempts: u64, pub best: u64 }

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
pub struct SubtopicSave { pub seen: u32, pub first_try: u32, pub misses: u32 }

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
pub struct BlitzBest { pub solved: u32, pub first_try: u32, pub accuracy: f64, pub best_combo: u32, pub xp: u32, pub day: String }
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct BlitzRunSave {
    pub mode: String, pub solved: u32, pub first_try: u32, pub attempts: u32,
    pub accuracy: f64, pub best_combo: u32, pub xp: u32, pub duration_secs: u32, pub day: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamSave {
    pub bests: BTreeMap<String, ExamBest>,
    pub attempts: Vec<ExamAttemptSave>,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamBest { pub pct: f64, pub correct: u32, pub total: u32, pub day: String }
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExamAttemptSave {
    pub exam_id: String, pub title: String, pub correct: u32, pub total: u32,
    pub pct: f64, pub elapsed_secs: u64, pub day: String,
}

impl SaveData {
    pub fn to_yaml(&self) -> String {
        serde_yaml::to_string(self).unwrap_or_default()
    }
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        serde_yaml::from_str(raw).map_err(|e| e.to_string())
    }
    pub fn ensure_day(&mut self, day: &str) {
        if self.daily.date != day {
            self.daily.date = day.to_string();
            self.daily.xp = 0;
            if self.daily.goal == 0 { self.daily.goal = self.profile.daily_goal.max(1); }
        }
        if self.daily.goal == 0 { self.daily.goal = self.profile.daily_goal.max(1); }
    }
    pub fn daily_pct(&self) -> f32 {
        if self.daily.goal == 0 { 0.0 } else { (self.daily.xp as f32 / self.daily.goal as f32).clamp(0.0, 1.0) }
    }
    fn touch_day(&mut self, day: &str) {
        if self.last_day.as_deref() == Some(day) { return; }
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
    pub fn record_session(&mut self) { self.sessions += 1; }
    pub fn record_practice(&mut self, unit: &str, subtopic: &str, first_try: bool, attempts: u32, day: &str) {
        let u = self.course.units.entry(unit.to_string()).or_default();
        u.solved += 1;
        if first_try { u.first_try += 1; }
        u.attempts += attempts as u64;
        u.last_practice_day = Some(day.to_string());
        let sub = u.subtopics.entry(subtopic.to_string()).or_default();
        sub.seen += 1;
        if first_try { sub.first_try += 1; }
        sub.misses += attempts;
    }
    pub fn record_unit_test(&mut self, unit: &str, pct: u32, first_try: u32, total: u32, day: &str) {
        let passed = pct >= 70;
        let u = self.course.units.entry(unit.to_string()).or_default();
        u.test_attempts += 1;
        u.last_test_pct = Some(pct);
        u.best_test_pct = u.best_test_pct.max(pct);
        if passed { u.test_passed = true; }
        let _ = (first_try, total);
        self.course.history.insert(0, HistoryItem { kind: "unit-test".into(), id: unit.into(), pct, passed, day: day.into() });
        self.course.history.truncate(80);
    }
    pub fn record_final(&mut self, pct: u32, _first_try: u32, _total: u32, day: &str) {
        let passed = pct >= 70;
        let f = &mut self.course.final_exam;
        f.attempts += 1;
        f.last_pct = Some(pct);
        f.best_pct = f.best_pct.max(pct);
        if passed { f.passed = true; }
        self.course.history.insert(0, HistoryItem { kind: "final".into(), id: "final".into(), pct, passed, day: day.into() });
        self.course.history.truncate(80);
    }
    pub fn record_deep_lesson(&mut self, lesson_id: &str, completed: bool) {
        self.course.deep_lessons.insert(lesson_id.to_string(), completed);
    }
    pub fn deep_done(&self, lesson_id: &str) -> bool {
        self.course.deep_lessons.get(lesson_id).copied().unwrap_or(false)
    }
    pub fn unit_save(&self, unit: &str) -> UnitSave {
        self.course.units.get(unit).cloned().unwrap_or_default()
    }
    pub fn unit_mastery(&self, unit: &str) -> f32 {
        let u = self.unit_save(unit);
        if u.test_passed { 1.0 } else { ((u.solved as f32) * 0.08).min(0.85) }
    }
    pub fn deep_progress(&self, ids: &[String]) -> (usize, usize) {
        let done = ids.iter().filter(|id| self.deep_done(id)).count();
        (done, ids.len())
    }
    pub fn unit_test_passed(&self, unit: &str) -> bool { self.unit_save(unit).test_passed }
    pub fn final_passed(&self) -> bool { self.course.final_exam.passed }
    pub fn mode_solved(&self, mode: &str) -> u64 { self.modes.get(mode).map(|m| m.solved).unwrap_or(0) }
    pub fn save_blitz(&mut self, mode: &str, solved: u32, first_try: u32, attempts: u32, accuracy: f64, best_combo: u32, xp: u32, duration_secs: u32, day: &str) {
        let best = self.blitz.bests.entry(mode.to_string()).or_default();
        if solved > best.solved || best.day.is_empty() {
            best.solved = solved.max(best.solved);
            best.first_try = best.first_try.max(first_try);
            best.accuracy = accuracy;
            best.best_combo = best.best_combo.max(best_combo);
            best.xp = best.xp.max(xp);
            best.day = day.to_string();
        }
        self.blitz.runs.insert(0, BlitzRunSave {
            mode: mode.into(), solved, first_try, attempts, accuracy, best_combo, xp, duration_secs, day: day.into(),
        });
        self.blitz.runs.truncate(40);
    }
    pub fn save_exam(&mut self, exam_id: &str, title: &str, correct: u32, total: u32, pct: f64, elapsed_secs: u64, day: &str) {
        let best = self.exams.bests.entry(exam_id.to_string()).or_default();
        if pct >= best.pct || best.day.is_empty() {
            best.pct = best.pct.max(pct);
            best.correct = best.correct.max(correct);
            best.total = total;
            best.day = day.to_string();
        }
        self.exams.attempts.insert(0, ExamAttemptSave {
            exam_id: exam_id.into(), title: title.into(), correct, total, pct, elapsed_secs, day: day.into(),
        });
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
    let (Some((y1, m1, d1)), Some((y2, m2, d2))) = (parse(prev), parse(day)) else { return false };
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
        let yaml = SaveFile { version: 1, saved_at: None, save: s }.to_yaml();
        assert!(yaml.contains("deep_lessons:"));
        let parsed = SaveFile::from_yaml(&yaml).unwrap();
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
}
