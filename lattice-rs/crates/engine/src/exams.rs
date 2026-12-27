//! Exam Hall: bundled mock exams, instant question checking with worked
//! solutions, and a diagnostic report with personalised next steps.

use crate::linalg::parse_number;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FormulaSection {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    pub topic: String,
    pub skill: String,
    pub difficulty: String,
    #[serde(rename = "type")]
    pub qtype: String,
    pub prompt: String,
    #[serde(default)]
    pub figure: Option<String>,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub options: Option<Vec<String>>,
    #[serde(default)]
    pub answer: Option<f64>,
    #[serde(default)]
    pub answer_index: Option<usize>,
    pub display: String,
    #[serde(default)]
    pub tolerance: Option<f64>,
    pub solution: String,
    pub suggestion_wrong: String,
    pub suggestion_right: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Exam {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub source: String,
    pub duration_minutes: u32,
    pub difficulty: String,
    #[serde(default)]
    pub accent: Option<String>,
    pub topics: Vec<String>,
    #[serde(default)]
    pub formula_sheet: Vec<FormulaSection>,
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug, Deserialize)]
struct ExamsFile {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    version: Option<u32>,
    exams: Vec<Exam>,
}

/// Canonical exam YAML schema name and version (see `lattice-rs/schemas/`).
pub const EXAMS_SCHEMA: &str = "lattice.exams";
pub const EXAMS_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize)]
pub struct ExamSummary {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub source: String,
    pub duration_minutes: u32,
    pub difficulty: String,
    pub accent: Option<String>,
    pub topics: Vec<String>,
    pub question_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct PublicQuestion {
    pub id: String,
    pub topic: String,
    pub skill: String,
    pub difficulty: String,
    #[serde(rename = "type")]
    pub qtype: String,
    pub prompt: String,
    pub figure: Option<String>,
    pub hints: Vec<String>,
    pub options: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PublicExam {
    #[serde(flatten)]
    pub summary: ExamSummary,
    pub formula_sheet: Vec<FormulaSection>,
    pub questions: Vec<PublicQuestion>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRequest {
    pub question_id: String,
    #[serde(default)]
    pub answer: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct CheckResponse {
    pub question_id: String,
    pub correct: bool,
    pub expected_display: String,
    pub expected_choice_index: Option<usize>,
    pub your_display: String,
    pub solution: String,
    pub suggestion: String,
    pub skill: String,
    pub topic: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubmitRequest {
    #[serde(default)]
    pub answers: HashMap<String, String>,
    #[serde(default)]
    pub elapsed_secs: Option<u64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TopicStat {
    pub topic: String,
    pub correct: u32,
    pub total: u32,
    pub pct: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Suggestion {
    pub title: String,
    pub body: String,
    pub action_kind: String,
    pub action_target: String,
    pub action_label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReportQuestion {
    pub id: String,
    pub topic: String,
    pub skill: String,
    pub difficulty: String,
    pub prompt: String,
    pub figure: Option<String>,
    pub your_answer: String,
    pub correct: bool,
    pub answered: bool,
    pub expected_display: String,
    pub expected_choice_index: Option<usize>,
    pub options: Option<Vec<String>>,
    pub solution: String,
    pub suggestion: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ExamReport {
    pub exam_id: String,
    pub title: String,
    pub subtitle: String,
    pub total: usize,
    pub correct_count: u32,
    pub answered_count: u32,
    pub skipped_count: u32,
    pub score_pct: f64,
    pub elapsed_secs: u64,
    pub duration_secs: u64,
    pub rank: String,
    pub rank_tier: String,
    pub by_topic: Vec<TopicStat>,
    pub suggestions: Vec<Suggestion>,
    pub questions: Vec<ReportQuestion>,
}

#[derive(Clone, Debug)]
pub struct ExamBank {
    exams: Vec<Exam>,
}

impl ExamBank {
    /// Parse the canonical versioned YAML exam bank. Requires the
    /// `lattice.exams` schema header and a supported version.
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let file: ExamsFile =
            serde_yaml_ng::from_str(raw).map_err(|e| format!("exams.yaml: {e}"))?;
        match file.schema.as_deref() {
            Some(EXAMS_SCHEMA) => {}
            Some(other) => {
                return Err(format!(
                    "exams.yaml: unsupported schema '{other}' (expected '{EXAMS_SCHEMA}')"
                ))
            }
            None => return Err("exams.yaml: missing schema header".into()),
        }
        match file.version {
            Some(v) if v == EXAMS_SCHEMA_VERSION => {}
            Some(v) => {
                return Err(format!(
                    "exams.yaml: unsupported version {v} (supported: {EXAMS_SCHEMA_VERSION})"
                ))
            }
            None => return Err("exams.yaml: missing schema version".into()),
        }
        Self::validate(file)
    }

    /// Legacy JSON loader (used by external JSON data directories). Validates
    /// the same structural rules so modded banks give readable errors.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let file: ExamsFile = serde_json::from_str(raw).map_err(|e| format!("exams.json: {e}"))?;
        Self::validate(file)
    }

    fn validate(file: ExamsFile) -> Result<Self, String> {
        let mut errors = Vec::new();
        if file.exams.is_empty() {
            errors.push("exam bank must contain at least one exam".to_string());
        }
        let mut ids = HashSet::new();
        for exam in &file.exams {
            if !ids.insert(exam.id.clone()) {
                errors.push(format!("duplicate exam id '{}'", exam.id));
            }
            if exam.title.trim().is_empty() {
                errors.push(format!("exam '{}': title is empty", exam.id));
            }
            if exam.questions.is_empty() {
                errors.push(format!("exam '{}': has no questions", exam.id));
            }
            let mut qids = HashSet::new();
            for q in &exam.questions {
                let where_ = format!("exam '{}' question '{}'", exam.id, q.id);
                if !qids.insert(q.id.clone()) {
                    errors.push(format!("{where_}: duplicate question id"));
                }
                if q.prompt.trim().is_empty() {
                    errors.push(format!("{where_}: prompt is empty"));
                }
                if q.display.trim().is_empty() {
                    errors.push(format!("{where_}: display answer is empty"));
                }
                if q.solution.trim().is_empty() {
                    errors.push(format!("{where_}: solution is empty"));
                }
                match q.qtype.as_str() {
                    "numeric" => match q.answer {
                        Some(a) if a.is_finite() => {
                            if let Some(v) = parse_number(&q.display) {
                                let tol = q.tolerance.unwrap_or(1e-6);
                                if (v - a).abs() > tol.max(1e-9) {
                                    errors.push(format!(
                                        "{where_}: display '{v}' disagrees with answer {a}"
                                    ));
                                }
                            } else {
                                errors.push(format!(
                                    "{where_}: numeric display '{}' is not parseable",
                                    q.display
                                ));
                            }
                        }
                        _ => {
                            errors.push(format!("{where_}: numeric question needs a finite answer"))
                        }
                    },
                    "choice" => {
                        let options = q.options.as_ref().map(|o| o.len()).unwrap_or(0);
                        if options == 0 {
                            errors.push(format!("{where_}: choice question needs options"));
                        }
                        match q.answer_index {
                            Some(idx) if idx < options => {}
                            Some(idx) => errors.push(format!(
                                "{where_}: answer_index {idx} out of range (options {options})"
                            )),
                            None => {
                                errors.push(format!("{where_}: choice question needs answer_index"))
                            }
                        }
                    }
                    other => errors.push(format!("{where_}: unsupported question type '{other}'")),
                }
            }
        }
        if errors.is_empty() {
            Ok(ExamBank { exams: file.exams })
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn exams(&self) -> &[Exam] {
        &self.exams
    }

    pub fn summaries(&self) -> Vec<ExamSummary> {
        self.exams.iter().map(summary_of).collect()
    }

    pub fn get(&self, id: &str) -> Option<&Exam> {
        self.exams.iter().find(|e| e.id == id)
    }

    pub fn public_exam(exam: &Exam) -> PublicExam {
        PublicExam {
            summary: summary_of(exam),
            formula_sheet: exam.formula_sheet.clone(),
            questions: exam
                .questions
                .iter()
                .map(|q| PublicQuestion {
                    id: q.id.clone(),
                    topic: q.topic.clone(),
                    skill: q.skill.clone(),
                    difficulty: q.difficulty.clone(),
                    qtype: q.qtype.clone(),
                    prompt: q.prompt.clone(),
                    figure: q.figure.clone(),
                    hints: q.hints.clone(),
                    options: q.options.clone(),
                })
                .collect(),
        }
    }
}

fn summary_of(exam: &Exam) -> ExamSummary {
    ExamSummary {
        id: exam.id.clone(),
        title: exam.title.clone(),
        subtitle: exam.subtitle.clone(),
        description: exam.description.clone(),
        source: exam.source.clone(),
        duration_minutes: exam.duration_minutes,
        difficulty: exam.difficulty.clone(),
        accent: exam.accent.clone(),
        topics: exam.topics.clone(),
        question_count: exam.questions.len(),
    }
}

fn parse_choice_index(raw: &str) -> Option<usize> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(i) = t.parse::<usize>() {
        return Some(i);
    }
    let up = t.to_uppercase();
    if up.len() == 1 {
        let c = up.as_bytes()[0] as usize;
        if (b'A' as usize..=b'F' as usize).contains(&c) {
            return Some(c - b'A' as usize);
        }
    }
    None
}

fn grade_question(q: &Question, raw: &str) -> (bool, String, String) {
    if q.qtype == "choice" {
        let picked = parse_choice_index(raw);
        let options = q.options.clone().unwrap_or_default();
        let correct_idx = q.answer_index.unwrap_or(usize::MAX);
        let your_display = match picked {
            Some(i) => options
                .get(i)
                .map(|o| format!("{} — {}", (b'A' + i as u8) as char, o))
                .unwrap_or_else(|| "(blank)".into()),
            None => "(blank)".into(),
        };
        (picked == Some(correct_idx), your_display, String::new())
    } else {
        let expected = q.answer.unwrap_or(f64::NAN);
        let tol = q.tolerance.unwrap_or(1e-6);
        let parsed = parse_number(raw);
        let correct = parsed.map(|v| (v - expected).abs() <= tol).unwrap_or(false);
        let your_display = if raw.trim().is_empty() {
            "(blank)".into()
        } else {
            raw.trim().to_string()
        };
        (correct, your_display, String::new())
    }
}

pub fn check_question(exam: &Exam, req: CheckRequest) -> Result<CheckResponse, (u16, String)> {
    let q = exam
        .questions
        .iter()
        .find(|q| q.id == req.question_id)
        .ok_or_else(|| (404u16, "Question not found in this exam.".to_string()))?;
    let (correct, your_display, _) = grade_question(q, &req.answer);
    let suggestion = if correct {
        &q.suggestion_right
    } else {
        &q.suggestion_wrong
    }
    .clone();
    Ok(CheckResponse {
        question_id: q.id.clone(),
        correct,
        expected_display: q.display.clone(),
        expected_choice_index: q.answer_index,
        your_display,
        solution: q.solution.clone(),
        suggestion,
        skill: q.skill.clone(),
        topic: q.topic.clone(),
    })
}

fn drill_for_topic(topic: &str, skill: &str) -> Suggestion {
    let skill_l = skill.to_lowercase();
    match topic {
        "Linear systems" => Suggestion {
            title: "Drill: Gaussian elimination under the clock".into(),
            body: "Run Gauss Blitz. Focus on choosing a pivot, clearing its column and back-substituting without sign slips.".into(),
            action_kind: "blitz".into(),
            action_target: "gauss".into(),
            action_label: "Start Gauss Blitz".into(),
        },
        "Determinants" => Suggestion {
            title: "Drill: determinants at speed".into(),
            body: "Determinant Rush builds fluent cofactor expansion. In 3×3 and sparse 4×4 matrices, look for zeros before expanding.".into(),
            action_kind: "blitz".into(),
            action_target: "det".into(),
            action_label: "Start Determinant Rush".into(),
        },
        "Matrix algebra" | "Vectors" => Suggestion {
            title: "Drill: matrix & vector products".into(),
            body: "Product Blitz mixes dot products, cross products, scalar–vector and matrix–matrix products so the index patterns become automatic.".into(),
            action_kind: "blitz".into(),
            action_target: "products".into(),
            action_label: "Start Product Blitz".into(),
        },
        "Eigenvalues" => Suggestion {
            title: "Solidify matrix algebra with Product Blitz".into(),
            body: "Eigenvalues solve det(A − λI) = 0. Sharpen determinants and matrix products first, then revisit the worked solution and re-attempt this question.".into(),
            action_kind: "blitz".into(),
            action_target: "products".into(),
            action_label: "Start Product Blitz".into(),
        },
        "Number theory" | "Modular arithmetic" | "Diophantine equations" => Suggestion {
            title: "Drill: mixed number-theory patterns".into(),
            body: "Operative Gauntlet mixes remainders, gcd and quick arithmetic so modular patterns become automatic.".into(),
            action_kind: "blitz".into(),
            action_target: "gauntlet".into(),
            action_label: "Start Operative Gauntlet".into(),
        },
        "Functions & calculus" | "Limits" | "Series" => {
            let body = if skill_l.contains("series") || skill_l.contains("taylor") || skill_l.contains("maclaurin") || skill_l.contains("geometric") {
                "Memorise the standard expansions (geometric, e^x, sin, cos) and their radii of convergence. Read the worked solution line by line, then retake the paper."
            } else {
                "Read the worked solution, note the first step you missed, and redo the question from scratch. The Trig Lab wave applications and formulas are a useful warm-up for limits."
            };
            Suggestion {
                title: "Review the worked steps, then retake".into(),
                body: body.into(),
                action_kind: String::new(),
                action_target: String::new(),
                action_label: String::new(),
            }
        }
        "Combinatorics" | "Discrete math" | "Probability" | "Sequences & series" | "Algebra" => Suggestion {
            title: "Sharpen operative thinking in the Gauntlet".into(),
            body: "Operative Gauntlet mixes mental arithmetic, remainders, gcd, determinants and products. Fast mixed retrieval makes counting and case-work more reliable.".into(),
            action_kind: "blitz".into(),
            action_target: "gauntlet".into(),
            action_label: "Start Operative Gauntlet".into(),
        },
        _ => Suggestion {
            title: "Cross-train with the Operative Gauntlet".into(),
            body: "A mixed five-minute blitz sharpens speed and switching between representations, then come back and retake this paper.".into(),
            action_kind: "blitz".into(),
            action_target: "gauntlet".into(),
            action_label: "Start Operative Gauntlet".into(),
        },
    }
}

fn rank_exam(pct: f64) -> (&'static str, &'static str) {
    if pct >= 90.0 {
        ("Exam-ready — outstanding paper", "gold")
    } else if pct >= 75.0 {
        ("Strong pass — polish the edges", "silver")
    } else if pct >= 50.0 {
        ("Building — the ideas are landing", "bronze")
    } else {
        ("Foundation lap — review and retake", "rookie")
    }
}

pub fn build_report(exam: &Exam, req: SubmitRequest) -> ExamReport {
    let total = exam.questions.len();
    let mut report_questions = Vec::with_capacity(total);
    let mut correct_count = 0u32;
    let mut answered_count = 0u32;
    let mut topic_order: Vec<String> = exam.topics.clone();
    let mut topic_stats: HashMap<String, (u32, u32)> = HashMap::new();

    for q in &exam.questions {
        if !topic_stats.contains_key(&q.topic) {
            topic_stats.insert(q.topic.clone(), (0, 0));
            if !topic_order.contains(&q.topic) {
                topic_order.push(q.topic.clone());
            }
        }
        let raw = req.answers.get(&q.id).cloned().unwrap_or_default();
        let answered = !raw.trim().is_empty();
        let (correct, your_display, _) = if answered {
            grade_question(q, &raw)
        } else {
            (false, "(blank)".into(), String::new())
        };
        if answered {
            answered_count += 1;
        }
        if correct {
            correct_count += 1;
        }
        if let Some(entry) = topic_stats.get_mut(&q.topic) {
            entry.1 += 1;
            if correct {
                entry.0 += 1;
            }
        }
        let suggestion = if correct {
            &q.suggestion_right
        } else {
            &q.suggestion_wrong
        }
        .clone();
        report_questions.push(ReportQuestion {
            id: q.id.clone(),
            topic: q.topic.clone(),
            skill: q.skill.clone(),
            difficulty: q.difficulty.clone(),
            prompt: q.prompt.clone(),
            figure: q.figure.clone(),
            your_answer: your_display,
            correct,
            answered,
            expected_display: q.display.clone(),
            expected_choice_index: q.answer_index,
            options: q.options.clone(),
            solution: q.solution.clone(),
            suggestion,
        });
    }

    let by_topic: Vec<TopicStat> = topic_order
        .iter()
        .filter_map(|t| {
            topic_stats.get(t).map(|&(c, n)| TopicStat {
                topic: t.clone(),
                correct: c,
                total: n,
                pct: if n == 0 {
                    0.0
                } else {
                    (c as f64 / n as f64 * 1000.0).round() / 10.0
                },
            })
        })
        .collect();
    let score_pct = if total == 0 {
        0.0
    } else {
        (correct_count as f64 / total as f64 * 1000.0).round() / 10.0
    };
    let (rank, rank_tier) = rank_exam(score_pct);
    let duration_secs = exam.duration_minutes as u64 * 60;
    let elapsed_secs = req.elapsed_secs.unwrap_or(0).min(duration_secs);

    // ---- Build personalised suggestions ----
    let mut suggestions: Vec<Suggestion> = Vec::new();
    let mut seen_review: HashSet<String> = HashSet::new();
    let wrong: Vec<&ReportQuestion> = report_questions.iter().filter(|r| !r.correct).collect();
    for wrong_q in wrong.iter().take(3) {
        if seen_review.insert(wrong_q.skill.clone()) {
            suggestions.push(Suggestion {
                title: format!("Review skill: {}", wrong_q.skill),
                body: wrong_q.suggestion.clone(),
                action_kind: String::new(),
                action_target: String::new(),
                action_label: String::new(),
            });
        }
    }

    // Weakest topic → targeted drill.
    if let Some(weakest) = by_topic.iter().filter(|t| t.pct < 100.0).min_by(|a, b| {
        a.pct
            .partial_cmp(&b.pct)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.total.cmp(&b.total))
    }) {
        let related_skill = wrong
            .iter()
            .find(|r| r.topic == weakest.topic)
            .map(|r| r.skill.as_str())
            .unwrap_or("");
        suggestions.push(drill_for_topic(&weakest.topic, related_skill));
    } else {
        suggestions.push(Suggestion {
            title: "You aced this paper — step up to the Gauntlet".into(),
            body: "Everything is correct. Raise the intensity with a 5-minute Operative Gauntlet, or sit a different exam paper to test transfer.".into(),
            action_kind: "blitz".into(),
            action_target: "gauntlet".into(),
            action_label: "Start Operative Gauntlet".into(),
        });
    }

    // Time / completeness advice.
    let skipped = total as u32 - answered_count;
    if skipped > 0 {
        suggestions.push(Suggestion {
            title: format!("{skipped} question{} left blank", if skipped == 1 { "" } else { "s" }),
            body: "In a timed paper, never leave a blank if you can eliminate options or estimate. After the review below, retake the paper and aim to attempt every question.".into(),
            action_kind: String::new(),
            action_target: String::new(),
            action_label: String::new(),
        });
    } else if duration_secs > 0 && elapsed_secs > 0 {
        let ratio = elapsed_secs as f64 / duration_secs as f64;
        if ratio > 0.93 {
            suggestions.push(Suggestion {
                title: "Pace check: you used nearly all the time".into(),
                body: "Your reasoning held up under time pressure. Try a 5-minute blitz to make the routine moves automatic, then return with more time for the hard questions.".into(),
                action_kind: "blitz".into(),
                action_target: "gauntlet".into(),
                action_label: "Start Operative Gauntlet".into(),
            });
        }
    }

    ExamReport {
        exam_id: exam.id.clone(),
        title: exam.title.clone(),
        subtitle: exam.subtitle.clone(),
        total,
        correct_count,
        answered_count,
        skipped_count: skipped,
        score_pct,
        elapsed_secs,
        duration_secs,
        rank: rank.to_string(),
        rank_tier: rank_tier.to_string(),
        by_topic,
        suggestions,
        questions: report_questions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANONICAL_EXAMS_YAML: &str = include_str!("../../../data/exams.yaml");

    fn bank() -> ExamBank {
        ExamBank::from_yaml(CANONICAL_EXAMS_YAML).expect("canonical exams.yaml is valid")
    }

    #[test]
    fn schema_version_is_enforced() {
        assert!(ExamBank::from_yaml("exams: []\n").is_err());
        let bad_schema = CANONICAL_EXAMS_YAML.replace("schema: lattice.exams", "schema: wrong");
        assert!(ExamBank::from_yaml(&bad_schema).is_err());
        let bad_version = CANONICAL_EXAMS_YAML.replace("version: 1", "version: 99");
        assert!(ExamBank::from_yaml(&bad_version).is_err());
    }

    #[test]
    fn exam_bank_loads_and_has_expected_shape() {
        let bank = bank();
        let summaries = bank.summaries();
        assert!(summaries.len() >= 5);
        for s in summaries {
            assert!(s.question_count >= 6);
            let exam = bank.get(&s.id).unwrap();
            let public = ExamBank::public_exam(exam);
            assert_eq!(public.questions.len(), exam.questions.len());
        }
    }

    #[test]
    fn checking_and_report_work() {
        let bank = bank();
        let exam = bank.get("linear-algebra-midterm").unwrap();
        // Build a perfect submission and a blank one.
        let mut answers = HashMap::new();
        for q in &exam.questions {
            let a = if q.qtype == "choice" {
                q.answer_index.unwrap().to_string()
            } else {
                format!("{}", q.answer.unwrap())
            };
            answers.insert(q.id.clone(), a);
        }
        let perfect = build_report(
            exam,
            SubmitRequest {
                answers,
                elapsed_secs: Some(120),
            },
        );
        assert_eq!(perfect.correct_count as usize, exam.questions.len());
        assert_eq!(perfect.score_pct, 100.0);
        let blank = build_report(
            exam,
            SubmitRequest {
                answers: HashMap::new(),
                elapsed_secs: Some(0),
            },
        );
        assert_eq!(blank.correct_count, 0);
        assert_eq!(blank.skipped_count as usize, exam.questions.len());
        assert!(!blank.suggestions.is_empty());
        let q = &exam.questions[0];
        let resp = check_question(
            exam,
            CheckRequest {
                question_id: q.id.clone(),
                answer: String::new(),
            },
        )
        .unwrap();
        assert!(!resp.correct);
        assert!(!resp.solution.is_empty());
    }

    #[test]
    fn fraction_answers_are_accepted() {
        let bank = bank();
        let exam = bank.get("amc-aime-sprint").unwrap();
        let q = exam.questions.iter().find(|q| q.id == "amc6").unwrap();
        let ok = check_question(
            exam,
            CheckRequest {
                question_id: q.id.clone(),
                answer: "2/9".into(),
            },
        )
        .unwrap();
        assert!(ok.correct, "2/9 should be accepted");
        let no = check_question(
            exam,
            CheckRequest {
                question_id: q.id.clone(),
                answer: "1/4".into(),
            },
        )
        .unwrap();
        assert!(!no.correct);
    }
}
