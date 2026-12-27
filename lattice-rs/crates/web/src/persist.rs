//! Versioned YAML snapshots for in-progress client sessions (Auto Quiz, Daily
//! Mix, exams, blitz runs). Stored in localStorage beside the save envelope.

use crate::api;
use crate::exams::{AnswerState, ExamReport};
use crate::marathons::{BlitzTask, FeedbackState, StatsLite};
use crate::state::QuizSession;
use crate::ui::RunnerProgress;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SESSION_SCHEMA: &str = "lattice.session";
pub const SESSION_VERSION: u32 = 1;
pub const QUIZ_KEY: &str = "lattice.rs.session.quiz.v1";
pub const DAILY_KEY: &str = "lattice.rs.session.daily.v1";
pub const EXAM_PREFIX: &str = "lattice.rs.session.exam.v1.";
pub const BLITZ_KEY: &str = "lattice.rs.session.blitz.v1";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSession {
    schema: String,
    version: u32,
    #[serde(default)]
    session: Option<QuizSession>,
    #[serde(default)]
    progress: Option<RunnerProgress>,
}

pub fn save_session(key: &str, session: &QuizSession, progress: Option<&RunnerProgress>) -> bool {
    let doc = StoredSession {
        schema: SESSION_SCHEMA.into(),
        version: SESSION_VERSION,
        session: Some(session.clone()),
        progress: progress.cloned(),
    };
    match serde_yaml_ng::to_string(&doc) {
        Ok(yaml) => {
            api::save_local_yaml(key, &yaml);
            true
        }
        Err(_) => false,
    }
}

pub fn load_session(key: &str) -> Option<(QuizSession, Option<RunnerProgress>)> {
    let raw = api::load_local_yaml(key)?;
    let doc: StoredSession = serde_yaml_ng::from_str(&raw).ok()?;
    if doc.schema != SESSION_SCHEMA || doc.version != SESSION_VERSION {
        return None;
    }
    let session = doc.session?;
    let progress = doc.progress.filter(|p| !p.finished);
    Some((session, progress))
}

pub fn clear_session(key: &str) {
    api::remove_local_yaml(key);
}

/// Save a quiz session + optional progress under the Auto Quiz key.
pub fn save_quiz(session: &QuizSession, progress: Option<&RunnerProgress>) {
    let key = if session.mode == "daily" {
        DAILY_KEY
    } else {
        QUIZ_KEY
    };
    save_session(key, session, progress);
}

/// Load a persisted Auto Quiz session (used to restore `quiz_play` on boot).
pub fn load_quiz_session() -> Option<(QuizSession, Option<RunnerProgress>)> {
    load_session(QUIZ_KEY)
}

/// The persisted Auto Quiz session, if it matches `seed` (fresh sessions and
/// finished sessions never restore stale progress).
pub fn quiz_for_seed(seed: &str) -> Option<(QuizSession, Option<RunnerProgress>)> {
    load_session(QUIZ_KEY)
        .or_else(|| load_session(DAILY_KEY))
        .filter(|(session, _)| session.seed == seed)
}

pub fn clear_quiz_for(seed: &str) {
    for key in [QUIZ_KEY, DAILY_KEY] {
        if let Some((session, _)) = load_session(key) {
            if session.seed == seed {
                clear_session(key);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Exam sessions
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExamSessionSnapshot {
    pub schema: String,
    pub version: u32,
    pub key: String,
    pub exam_id: String,
    pub idx: usize,
    pub answers: BTreeMap<String, AnswerState>,
    pub remaining_secs: Option<f64>,
    pub started_at_ms: f64,
    pub report: Option<ExamReport>,
}

pub fn exam_session_key(id: &str, run: &str) -> String {
    format!("{EXAM_PREFIX}{id}-{run}")
}

pub fn save_exam_snapshot(snapshot: &ExamSessionSnapshot) {
    if let Ok(yaml) = serde_yaml_ng::to_string(snapshot) {
        api::save_local_yaml(&snapshot.key, &yaml);
    }
}

pub fn load_exam_snapshot(key: &str) -> Option<ExamSessionSnapshot> {
    let raw = api::load_local_yaml(key)?;
    let snap: ExamSessionSnapshot = serde_yaml_ng::from_str(&raw).ok()?;
    if snap.schema != SESSION_SCHEMA || snap.version != SESSION_VERSION || snap.key != key {
        return None;
    }
    Some(snap)
}

pub fn clear_exam_snapshot(key: &str) {
    api::remove_local_yaml(key);
}

// ---------------------------------------------------------------------------
// Blitz runs
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlitzSessionSnapshot {
    pub schema: String,
    pub version: u32,
    pub key: String,
    pub mode: String,
    pub duration_secs: u32,
    pub session_id: String,
    pub task: BlitzTask,
    pub remaining_secs: f64,
    pub stats: StatsLite,
    pub feedback: Option<FeedbackState>,
    pub inputs: Vec<String>,
}

pub fn blitz_session_key(mode: &str, duration: u32, run: &str) -> String {
    format!("{BLITZ_KEY}.{mode}-{duration}-{run}")
}

pub fn save_blitz_snapshot(snapshot: &BlitzSessionSnapshot) {
    if let Ok(yaml) = serde_yaml_ng::to_string(snapshot) {
        api::save_local_yaml(&snapshot.key, &yaml);
    }
}

pub fn load_blitz_snapshot(key: &str) -> Option<BlitzSessionSnapshot> {
    let raw = api::load_local_yaml(key)?;
    let snap: BlitzSessionSnapshot = serde_yaml_ng::from_str(&raw).ok()?;
    if snap.schema != SESSION_SCHEMA || snap.version != SESSION_VERSION || snap.key != key {
        return None;
    }
    Some(snap)
}

pub fn clear_blitz_snapshot(key: &str) {
    api::remove_local_yaml(key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_session_round_trips_through_yaml() {
        let session = QuizSession {
            title: "Mixed".into(),
            mode: "autoquiz:mixed".into(),
            topic: "mixed".into(),
            level: 2,
            seed: "seed-1".into(),
            tasks: vec![],
            timer_seconds: None,
            retry_hash: Some("#/practice/quiz".into()),
            notice: None,
        };
        let progress = RunnerProgress {
            idx: 2,
            raw: "42".into(),
            attempts: 1,
            ..Default::default()
        };
        let doc = StoredSession {
            schema: SESSION_SCHEMA.into(),
            version: SESSION_VERSION,
            session: Some(session.clone()),
            progress: Some(progress.clone()),
        };
        let yaml = serde_yaml_ng::to_string(&doc).unwrap();
        let back: StoredSession = serde_yaml_ng::from_str(&yaml).unwrap();
        assert_eq!(back.schema, SESSION_SCHEMA);
        assert_eq!(back.session.unwrap().seed, "seed-1");
        let p = back.progress.unwrap();
        assert_eq!(p.idx, 2);
        assert_eq!(p.raw, "42");
        assert_eq!(p.attempts, 1);
    }
}
