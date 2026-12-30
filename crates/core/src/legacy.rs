//! One-time migration from the legacy zero-build JS app's localStorage JSON
//! keys into the versioned YAML save model.
//!
//! Legacy keys read by the browser layer:
//! - `lattice.progress.v2`  -> xp / streak / daily / modes
//! - `lattice.course.v1`    -> course units / final / deep lessons / history
//! - `lattice.blitz.v1`     -> marathon blitz bests / runs
//! - `lattice.exams.v1`     -> exam hall bests / attempts
//! - `lattice.theme`        -> profile theme
//! - `lattice.daily.attempt.v1` -> daily mix attempt counter
//!
//! All parsing is defensive: missing or malformed legacy fields are ignored,
//! and `Ok(None)` is returned when no legacy progress exists at all.

use crate::save::*;
use serde_json::Value;
use std::collections::BTreeMap;

pub const LEGACY_PROGRESS_KEY: &str = "lattice.progress.v2";
pub const LEGACY_COURSE_KEY: &str = "lattice.course.v1";
pub const LEGACY_BLITZ_KEY: &str = "lattice.blitz.v1";
pub const LEGACY_EXAMS_KEY: &str = "lattice.exams.v1";
pub const LEGACY_THEME_KEY: &str = "lattice.theme";
pub const LEGACY_DAILY_ATTEMPT_KEY: &str = "lattice.daily.attempt.v1";

fn parse(value: Option<&str>) -> Option<Value> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    serde_json::from_str(raw).ok()
}

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key).filter(|x| !x.is_null())
}

fn u64_of(v: Option<&Value>) -> u64 {
    match v {
        Some(Value::Number(n)) => n
            .as_u64()
            .or_else(|| n.as_f64().map(|f| f.max(0.0).round() as u64))
            .unwrap_or(0),
        Some(Value::String(s)) => s
            .parse::<f64>()
            .ok()
            .map(|f| f.max(0.0).round() as u64)
            .unwrap_or(0),
        Some(Value::Bool(b)) => u64::from(*b),
        _ => 0,
    }
}

fn u32_of(v: Option<&Value>) -> u32 {
    u64_of(v).min(u32::MAX as u64) as u32
}

fn f64_of(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn bool_of(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => matches!(s.as_str(), "true" | "1" | "yes"),
        _ => false,
    }
}

fn day_of(v: Option<&Value>) -> String {
    let raw = v.and_then(Value::as_str).unwrap_or("").trim();
    if raw.len() >= 10 {
        raw[..10].to_string()
    } else {
        raw.to_string()
    }
}

/// Migrate any present legacy JS JSON documents into a `SaveData`.
pub fn migrate_legacy(
    progress_json: Option<&str>,
    course_json: Option<&str>,
    blitz_json: Option<&str>,
    exams_json: Option<&str>,
    theme: Option<&str>,
    daily_attempt: Option<&str>,
) -> Result<Option<SaveData>, String> {
    let progress = parse(progress_json);
    let course = parse(course_json);
    let blitz = parse(blitz_json);
    let exams = parse(exams_json);
    let theme_raw = theme.map(str::trim).filter(|s| !s.is_empty());
    let attempt_raw = daily_attempt.map(str::trim).filter(|s| !s.is_empty());
    if progress.is_none()
        && course.is_none()
        && blitz.is_none()
        && exams.is_none()
        && theme_raw.is_none()
        && attempt_raw.is_none()
    {
        return Ok(None);
    }

    let mut save = SaveData::default();
    save.profile.id = "default".into();
    if let Some(t) = theme_raw {
        if t == "midnight" || t == "paper" {
            save.profile.theme = t.to_string();
        }
    }
    if let Some(raw) = attempt_raw {
        save.daily_attempt = raw.parse::<u32>().unwrap_or(0);
    }

    if let Some(p) = &progress {
        save.xp = u64_of(get(p, "xp"));
        save.solved = u64_of(get(p, "solved"));
        save.attempts = u64_of(get(p, "attempts"));
        save.sessions = u64_of(get(p, "sessions"));
        save.day_streak = u32_of(get(p, "dayStreak"));
        save.last_day = get(p, "lastDay")
            .and_then(Value::as_str)
            .map(str::to_string);
        if let Some(d) = get(p, "daily") {
            save.daily = DailySave {
                date: get(d, "date")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                xp: u32_of(get(d, "xp")),
                goal: u32_of(get(d, "goal")).max(1),
            };
            save.profile.daily_goal = save.daily.goal;
        }
        if let Some(Value::Object(modes)) = get(p, "modes") {
            for (key, m) in modes {
                save.modes.insert(
                    key.clone(),
                    ModeStat {
                        solved: u64_of(get(m, "solved")),
                        attempts: u64_of(get(m, "attempts")),
                        best: u64_of(get(m, "best")),
                    },
                );
            }
        }
    }

    if let Some(c) = &course {
        if let Some(Value::Object(units)) = get(c, "units") {
            for (unit_id, u) in units {
                let mut out = UnitSave {
                    solved: u64_of(get(u, "solved")),
                    first_try: u64_of(get(u, "firstTry")),
                    attempts: u64_of(get(u, "attempts")),
                    best_test_pct: u32_of(get(u, "bestTestPct")),
                    test_passed: bool_of(get(u, "testPassed")),
                    test_attempts: u32_of(get(u, "testAttempts")),
                    last_test_pct: get(u, "lastTest")
                        .and_then(|lt| get(lt, "pct"))
                        .map(|v| u32_of(Some(v))),
                    last_practice_day: {
                        let d = day_of(get(u, "lastPractice"));
                        if d.is_empty() {
                            None
                        } else {
                            Some(d)
                        }
                    },
                    ..UnitSave::default()
                };
                if let Some(Value::Object(subs)) = get(u, "subtopics") {
                    for (sub, st) in subs {
                        out.subtopics.insert(
                            sub.clone(),
                            SubtopicSave {
                                seen: u32_of(get(st, "seen")),
                                first_try: u32_of(get(st, "firstTry")),
                                misses: u32_of(get(st, "misses")),
                            },
                        );
                    }
                }
                save.course.units.insert(unit_id.clone(), out);
            }
        }
        if let Some(f) = get(c, "final") {
            save.course.final_exam = FinalSave {
                best_pct: u32_of(get(f, "bestPct")),
                passed: bool_of(get(f, "passed")),
                attempts: u32_of(get(f, "attempts")),
                last_pct: get(f, "last")
                    .and_then(|l| get(l, "pct"))
                    .map(|v| u32_of(Some(v))),
            };
        }
        if let Some(Value::Object(lessons)) = get(c, "deepLessons") {
            for (id, entry) in lessons {
                let done = match entry {
                    Value::Bool(b) => *b,
                    _ => bool_of(get(entry, "completed")),
                };
                save.course.deep_lessons.insert(id.clone(), done);
            }
        }
        if let Some(Value::Array(history)) = get(c, "history") {
            for h in history.iter().take(80) {
                let kind = get(h, "kind")
                    .and_then(Value::as_str)
                    .unwrap_or("practice")
                    .to_string();
                let id = get(h, "unitId")
                    .or_else(|| get(h, "id"))
                    .and_then(Value::as_str)
                    .unwrap_or(if kind == "final" { "final" } else { "" })
                    .to_string();
                save.course.history.push(HistoryItem {
                    kind,
                    id,
                    pct: u32_of(get(h, "pct")),
                    passed: bool_of(get(h, "passed")),
                    day: day_of(get(h, "at")),
                });
            }
        }
    }

    if let Some(b) = &blitz {
        if let Some(Value::Object(bests)) = get(b, "bests") {
            for (mode, entry) in bests {
                save.blitz.bests.insert(
                    mode.clone(),
                    BlitzBest {
                        solved: u32_of(get(entry, "solved")),
                        first_try: u32_of(get(entry, "firstTry")),
                        accuracy: f64_of(get(entry, "accuracy")),
                        best_combo: u32_of(get(entry, "bestCombo")),
                        xp: u32_of(get(entry, "xp")),
                        day: day_of(get(entry, "date")),
                    },
                );
            }
        }
        if let Some(Value::Array(runs)) = get(b, "runs") {
            for r in runs.iter().take(40) {
                let mode = get(r, "mode")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if mode.is_empty() {
                    continue;
                }
                save.blitz.runs.push(BlitzRunSave {
                    mode,
                    solved: u32_of(get(r, "solved")),
                    first_try: u32_of(get(r, "firstTry")),
                    attempts: u32_of(get(r, "attempts")),
                    accuracy: f64_of(get(r, "accuracy")),
                    best_combo: u32_of(get(r, "bestCombo")),
                    xp: u32_of(get(r, "xp")),
                    duration_secs: u32_of(get(r, "durationSecs")),
                    day: day_of(get(r, "date")),
                });
            }
        }
    }

    if let Some(e) = &exams {
        if let Some(Value::Object(bests)) = get(e, "bests") {
            for (exam_id, entry) in bests {
                save.exams.bests.insert(
                    exam_id.clone(),
                    ExamBest {
                        pct: f64_of(get(entry, "pct")),
                        correct: u32_of(get(entry, "correct")),
                        total: u32_of(get(entry, "total")),
                        day: day_of(get(entry, "date")),
                    },
                );
            }
        }
        if let Some(Value::Array(attempts)) = get(e, "attempts") {
            for a in attempts.iter().take(40) {
                let exam_id = get(a, "examId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if exam_id.is_empty() {
                    continue;
                }
                save.exams.attempts.push(ExamAttemptSave {
                    exam_id,
                    title: get(a, "title")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    correct: u32_of(get(a, "correct")),
                    total: u32_of(get(a, "total")),
                    pct: f64_of(get(a, "pct")),
                    elapsed_secs: u64_of(get(a, "elapsedSecs")),
                    day: day_of(get(a, "date")),
                });
            }
        }
    }

    // Keep the deterministic shape expected by snapshots/serialisation.
    save.modes = save.modes.into_iter().collect::<BTreeMap<_, _>>();
    Ok(Some(save))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_all_legacy_documents() {
        let progress = r#"{
          "xp": 240, "solved": 31, "attempts": 44, "sessions": 9,
          "bestStreak": 5, "dayStreak": 3, "lastDay": "2026-12-26",
          "daily": {"date": "2026-12-26", "xp": 40, "goal": 80, "answered": 6},
          "modes": {"autoquiz:mixed": {"solved": 12, "attempts": 18, "best": 4}}
        }"#;
        let course = r#"{
          "units": {"limits": {
            "solved": 14, "firstTry": 9, "attempts": 21,
            "subtopics": {"limits": {"seen": 14, "firstTry": 9, "misses": 7}},
            "bestTestPct": 83, "testPassed": true, "testAttempts": 2,
            "lastTest": {"pct": 83}, "lastPractice": "2026-12-26T10:12:00.000Z"
          }},
          "final": {"bestPct": 75, "passed": true, "attempts": 1, "last": {"pct": 75}},
          "deepLessons": {"calc-limits": {"completed": true}, "la-eigen": {"completed": false}},
          "history": [{"kind": "unit-test", "unitId": "limits", "pct": 83, "passed": true, "at": "2026-12-26T11:00:00Z"}]
        }"#;
        let blitz = r#"{
          "bests": {"gauss": {"solved": 9, "accuracy": 81.5, "bestCombo": 6, "xp": 140, "date": "2026-12-25T12:00:00Z"}},
          "runs": [{"mode": "gauss", "solved": 9, "attempts": 11, "accuracy": 81.8, "bestCombo": 6, "xp": 140, "durationSecs": 300, "date": "2026-12-25T12:00:00Z"}]
        }"#;
        let exams = r#"{
          "bests": {"linear-algebra-midterm": {"pct": 87.5, "correct": 7, "total": 8, "date": "2026-12-24T09:00:00Z"}},
          "attempts": [{"examId": "linear-algebra-midterm", "title": "Linear Algebra Midterm", "correct": 7, "total": 8, "pct": 87.5, "elapsedSecs": 640, "date": "2026-12-24T09:00:00Z"}]
        }"#;
        let save = migrate_legacy(
            Some(progress),
            Some(course),
            Some(blitz),
            Some(exams),
            Some("midnight"),
            Some("3"),
        )
        .unwrap()
        .unwrap();
        assert_eq!(save.xp, 240);
        assert_eq!(save.day_streak, 3);
        assert_eq!(save.profile.theme, "midnight");
        assert_eq!(save.profile.daily_goal, 80);
        assert_eq!(save.daily_attempt, 3);
        assert_eq!(save.modes["autoquiz:mixed"].solved, 12);
        let unit = &save.course.units["limits"];
        assert_eq!(unit.solved, 14);
        assert_eq!(unit.first_try, 9);
        assert_eq!(unit.subtopics["limits"].misses, 7);
        assert!(unit.test_passed);
        assert_eq!(unit.best_test_pct, 83);
        assert_eq!(unit.last_practice_day.as_deref(), Some("2026-12-26"));
        assert!(save.final_passed());
        assert!(save.deep_done("calc-limits"));
        assert!(!save.deep_done("la-eigen"));
        assert_eq!(save.blitz.bests["gauss"].solved, 9);
        assert_eq!(save.blitz.runs[0].duration_secs, 300);
        assert_eq!(save.exams.bests["linear-algebra-midterm"].correct, 7);
        assert_eq!(save.exams.attempts[0].elapsed_secs, 640);
        assert_eq!(save.course.history[0].day, "2026-12-26");
    }

    #[test]
    fn empty_or_invalid_legacy_data_is_handled() {
        assert!(migrate_legacy(None, None, None, None, None, None)
            .unwrap()
            .is_none());
        let save = migrate_legacy(Some("not json"), None, None, None, Some("weird"), None)
            .unwrap()
            .unwrap();
        assert_eq!(save.xp, 0);
        assert_eq!(save.profile.theme, "paper");
    }
}
