//! Local progress store: XP, daily goal, streak, per-mode stats, recent blitz
//! runs and exam attempts. Stored as plain JSON so it is easy to inspect/mod.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn default_goal() -> u32 {
    60
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ModeStat {
    #[serde(default)]
    pub solved: u32,
    #[serde(default)]
    pub attempts: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlitzRecord {
    pub mode: String,
    pub solved: u32,
    pub attempts: u32,
    pub accuracy: f64,
    pub best_combo: u32,
    pub xp: u32,
    pub duration_secs: u32,
    pub date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExamRecord {
    pub exam_id: String,
    pub title: String,
    pub correct: u32,
    pub total: usize,
    pub pct: f64,
    pub elapsed_secs: u64,
    pub date: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub xp: u64,
    #[serde(default)]
    pub solved: u64,
    #[serde(default)]
    pub attempts: u64,
    #[serde(default)]
    pub sessions: u64,
    #[serde(default)]
    pub day_streak: u32,
    #[serde(default)]
    pub last_day: Option<String>,
    #[serde(default)]
    pub daily_date: String,
    #[serde(default)]
    pub daily_xp: u32,
    #[serde(default = "default_goal")]
    pub daily_goal: u32,
    #[serde(default)]
    pub modes: BTreeMap<String, ModeStat>,
    #[serde(default)]
    pub blitz_runs: Vec<BlitzRecord>,
    #[serde(default)]
    pub exam_attempts: Vec<ExamRecord>,
    #[serde(default)]
    pub best_exams: BTreeMap<String, f64>,
}

impl Default for Progress {
    fn default() -> Self {
        Progress {
            xp: 0,
            solved: 0,
            attempts: 0,
            sessions: 0,
            day_streak: 0,
            last_day: None,
            daily_date: today_key(),
            daily_xp: 0,
            daily_goal: default_goal(),
            modes: BTreeMap::new(),
            blitz_runs: Vec::new(),
            exam_attempts: Vec::new(),
            best_exams: BTreeMap::new(),
        }
    }
}

pub struct Store {
    pub path: PathBuf,
    pub p: Progress,
}

pub fn resolve_state_path(cli: Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli {
        return p;
    }
    if let Ok(p) = std::env::var("LATTICE_STATE")
        && !p.trim().is_empty()
    {
        return PathBuf::from(p);
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("lattice/progress.json");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".local/share/lattice/progress.json");
    }
    PathBuf::from("lattice-progress.json")
}

fn local_tm(offset_secs: i64) -> Option<libc::tm> {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        if now < 0 {
            return None;
        }
        let t = now.saturating_add(offset_secs);
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            None
        } else {
            Some(tm)
        }
    }
}

fn tm_key(tm: &libc::tm) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday
    )
}

pub fn today_key() -> String {
    local_tm(0)
        .map(|t| tm_key(&t))
        .unwrap_or_else(|| "1970-01-01".into())
}

pub fn yesterday_key() -> String {
    local_tm(-86400)
        .map(|t| tm_key(&t))
        .unwrap_or_else(|| "1970-01-01".into())
}

/// UTC timestamp `YYYY-MM-DDTHH:MM:SSZ` without external date crates.
pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

impl Store {
    pub fn load(cli_path: Option<PathBuf>) -> Self {
        let path = resolve_state_path(cli_path);
        let p = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Progress>(&s).ok())
            .unwrap_or_default();
        let mut st = Store { path, p };
        st.ensure_today();
        st
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Store {
            path: PathBuf::new(),
            p: Progress::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        if self.path.as_os_str().is_empty() {
            return Ok(());
        }
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("could not create '{}': {e}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(&self.p).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, text + "\n")
            .map_err(|e| format!("could not write '{}': {e}", self.path.display()))
    }

    pub fn ensure_today(&mut self) {
        let today = today_key();
        if self.p.daily_date != today {
            self.p.daily_date = today;
            self.p.daily_xp = 0;
        }
        if self.p.daily_goal == 0 {
            self.p.daily_goal = default_goal();
        }
    }

    fn touch_day(&mut self) {
        let today = today_key();
        if self.p.last_day.as_deref() == Some(today.as_str()) {
            return;
        }
        if self.p.last_day.as_deref() == Some(yesterday_key().as_str()) {
            self.p.day_streak = self.p.day_streak.saturating_add(1);
        } else {
            self.p.day_streak = 1;
        }
        self.p.last_day = Some(today);
    }

    pub fn daily_progress(&self) -> (u32, u32, f64) {
        let goal = self.p.daily_goal.max(1);
        let pct = (self.p.daily_xp as f64 / goal as f64).clamp(0.0, 1.0);
        (self.p.daily_xp, goal, pct)
    }

    /// Record one drill/exam/blitz answer. XP is added only on correct.
    pub fn record_answer(&mut self, mode: &str, correct: bool, xp: u32) {
        self.ensure_today();
        self.p.attempts += 1;
        let entry = self.p.modes.entry(mode.to_string()).or_default();
        entry.attempts += 1;
        if correct {
            let gained = xp as u64;
            entry.solved += 1;
            self.p.solved += 1;
            self.p.xp += gained;
            self.p.daily_xp = self.p.daily_xp.saturating_add(xp);
            self.touch_day();
        }
        let _ = self.save();
    }

    /// Add the outcome of a finished blitz run.
    #[allow(clippy::too_many_arguments)]
    pub fn record_blitz(
        &mut self,
        mode: &str,
        solved: u32,
        attempts: u32,
        accuracy: f64,
        best_combo: u32,
        xp: u32,
        duration_secs: u32,
    ) {
        self.ensure_today();
        self.p.xp += xp as u64;
        self.p.daily_xp = self.p.daily_xp.saturating_add(xp);
        self.p.sessions += 1;
        self.p.solved += solved as u64;
        self.p.attempts += attempts as u64;
        let entry = self.p.modes.entry(format!("marathon:{mode}")).or_default();
        entry.solved += solved;
        entry.attempts += 1;
        if solved > 0 || xp > 0 {
            self.touch_day();
        }
        self.p.blitz_runs.insert(
            0,
            BlitzRecord {
                mode: mode.to_string(),
                solved,
                attempts,
                accuracy: (accuracy * 10.0).round() / 10.0,
                best_combo,
                xp,
                duration_secs,
                date: now_iso(),
            },
        );
        self.p.blitz_runs.truncate(24);
        let _ = self.save();
    }

    /// Record a graded exam paper; returns XP gained.
    pub fn record_exam(
        &mut self,
        exam_id: &str,
        title: &str,
        correct: u32,
        total: usize,
        pct: f64,
        elapsed_secs: u64,
    ) -> u32 {
        self.ensure_today();
        let xp = correct * 10
            + if total > 0 && correct as usize == total {
                20
            } else {
                0
            };
        self.p.xp += xp as u64;
        self.p.daily_xp = self.p.daily_xp.saturating_add(xp);
        self.p.sessions += 1;
        self.p.solved += correct as u64;
        self.p.attempts += total as u64;
        let best = self.p.best_exams.entry(exam_id.to_string()).or_insert(0.0);
        if pct > *best {
            *best = pct;
        }
        if correct > 0 || xp > 0 {
            self.touch_day();
        }
        self.p.exam_attempts.insert(
            0,
            ExamRecord {
                exam_id: exam_id.to_string(),
                title: title.to_string(),
                correct,
                total,
                pct: (pct * 10.0).round() / 10.0,
                elapsed_secs,
                date: now_iso(),
            },
        );
        self.p.exam_attempts.truncate(24);
        let _ = self.save();
        xp
    }

    pub fn reset(&mut self) {
        self.p = Progress::default();
        let _ = self.save();
    }

    pub fn mode_solved(&self, mode: &str) -> u32 {
        self.p.modes.get(mode).map(|m| m.solved).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_tracks_daily_and_streak() {
        let mut st = Store::in_memory();
        st.p.daily_date = today_key();
        // A mutated copy writes to a temp path so tests never touch the real profile.
        let path =
            std::env::temp_dir().join(format!("lattice-store-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        st.path = path.clone();
        st.record_answer("lab:trig", true, 10);
        assert_eq!(st.p.xp, 10);
        assert_eq!(st.p.daily_xp, 10);
        assert_eq!(st.p.day_streak, 1);
        assert_eq!(st.mode_solved("lab:trig"), 1);
        let loaded = Store::load(Some(path.clone()));
        assert_eq!(loaded.p.xp, 10);
        let _ = std::fs::remove_file(&path);
    }
}
