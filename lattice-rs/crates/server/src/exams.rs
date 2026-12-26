//! Exam Hall: bundled mock exams, instant question checking with worked
//! solutions, and a diagnostic report with personalised next steps.

use lattice_core::linalg::parse_number;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FormulaSection {
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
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

#[derive(Clone, Debug, Deserialize)]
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
    exams: Vec<Exam>,
}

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
pub struct CheckRequest {
    pub question_id: String,
    #[serde(default)]
    pub answer: String,
}

#[derive(Debug, Serialize)]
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

pub struct ExamBank {
    exams: Vec<Exam>,
}

impl ExamBank {
    pub fn load() -> Self {
        let raw = include_str!("../../../data/exams.yaml");
        let file: ExamsFile = serde_yaml::from_str(raw).expect("data/exams.yaml is not valid");
        assert!(!file.exams.is_empty(), "exam bank must not be empty");
        let mut ids = HashSet::new();
        for exam in &file.exams {
            assert!(ids.insert(exam.id.clone()), "duplicate exam id {}", exam.id);
            let mut qids = HashSet::new();
            for q in &exam.questions {
                assert!(qids.insert(q.id.clone()), "duplicate question id {} in {}", q.id, exam.id);
                assert!(q.qtype == "numeric" || q.qtype == "choice", "unsupported question type {}", q.qtype);
                if q.qtype == "numeric" {
                    assert!(q.answer.is_some(), "numeric question {} needs answer", q.id);
                } else {
                    let idx = q.answer_index.expect("choice question needs answer_index");
                    assert!(q.options.as_ref().map(|o| idx < o.len()).unwrap_or(false), "choice index out of range for {}", q.id);
                }
            }
        }
        ExamBank { exams: file.exams }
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
            Some(i) => options.get(i).map(|o| format!("{} — {}", (b'A' + i as u8) as char, o)).unwrap_or_else(|| "(blank)".into()),
            None => "(blank)".into(),
        };
        (picked == Some(correct_idx), your_display, String::new())
    } else {
        let expected = q.answer.unwrap_or(f64::NAN);
        let tol = q.tolerance.unwrap_or(1e-6);
        let parsed = parse_number(raw);
        let correct = parsed.map(|v| (v - expected).abs() <= tol).unwrap_or(false);
        let your_display = if raw.trim().is_empty() { "(blank)".into() } else { raw.trim().to_string() };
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
    let suggestion = if correct { &q.suggestion_right } else { &q.suggestion_wrong }.clone();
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
            body: "Run Gauss Blitz for five minutes. Focus on choosing a pivot, clearing its column and back-substituting without sign slips.".into(),
            action_kind: "marathon".into(),
            action_target: "gauss".into(),
            action_label: "Start Gauss Blitz".into(),
        },
        "Determinants" => Suggestion {
            title: "Drill: determinants at speed".into(),
            body: "Determinant Rush builds fluent cofactor expansion. In 3×3 and sparse 4×4 matrices, look for zeros before expanding.".into(),
            action_kind: "marathon".into(),
            action_target: "det".into(),
            action_label: "Start Determinant Rush".into(),
        },
        "Matrix algebra" | "Vectors" => Suggestion {
            title: "Drill: matrix & vector products".into(),
            body: "Product Blitz mixes dot products, cross products, scalar–vector and matrix–matrix products so the index patterns become automatic.".into(),
            action_kind: "marathon".into(),
            action_target: "products".into(),
            action_label: "Start Product Blitz".into(),
        },
        "Eigenvalues" => Suggestion {
            title: "Warm up linear maps in Matrix Forge".into(),
            body: "Eigenvalues solve det(A − λI) = 0. Matrix Forge keeps determinants, traces and basis images sharp so the characteristic equation feels natural.".into(),
            action_kind: "track".into(),
            action_target: "matrix".into(),
            action_label: "Practice Matrix Forge".into(),
        },
        "Number theory" | "Modular arithmetic" | "Diophantine equations" => Suggestion {
            title: "Drill: number theory patterns in the lab".into(),
            body: "Open the Number Theory Lab: follow modular multiplication orbits on the clock, then drill power cycles, divisors, totients and linear congruences with 21 guided tasks.".into(),
            action_kind: "lab".into(),
            action_target: "numbertheory".into(),
            action_label: "Open Number Theory Lab".into(),
        },
        "Trigonometry" => Suggestion {
            title: "Spin the unit circle in the Trig Lab".into(),
            body: "Use the interactive unit circle and wave plotter to check quadrant signs, amplitudes and periods, then drill identities, equations and applications with instant hints.".into(),
            action_kind: "lab".into(),
            action_target: "trig".into(),
            action_label: "Open Trig Lab".into(),
        },
        "Complex numbers" => Suggestion {
            title: "See z·w and z/w on the Argand plane".into(),
            body: "The Complex Lab visualises multiplication, division, modulus and argument live. Drill products, quotients, powers and roots of unity afterwards.".into(),
            action_kind: "lab".into(),
            action_target: "complex".into(),
            action_label: "Open Complex Lab".into(),
        },
        "Quaternions" => Suggestion {
            title: "Rotate 3D vectors with quaternions".into(),
            body: "The Quaternion Lab shows the Hamilton product step by step and lets you rotate a 3D axis with q = cos(θ/2) + u sin(θ/2), then drills norms, products and rotation actions.".into(),
            action_kind: "lab".into(),
            action_target: "quaternion".into(),
            action_label: "Open Quaternion Lab".into(),
        },
        "Geometry" => Suggestion {
            title: "Drag a triangle in the Geometry Lab".into(),
            body: "Move the vertices to watch centroids, circumcentres, incentres, ratios and radii update live, then drill the section formula, conics, circles and point–line distance.".into(),
            action_kind: "lab".into(),
            action_target: "geometry".into(),
            action_label: "Open Geometry Lab".into(),
        },
        "Graphs" => Suggestion {
            title: "Count faces live in the Graph Lab".into(),
            body: "Build and drag planar graphs, watch faces light up and inspect the dual graph to see why V − E + F = 2, then drill Euler, trees, degrees, planar bounds and planarity.".into(),
            action_kind: "lab".into(),
            action_target: "graphs".into(),
            action_label: "Open Graph Lab".into(),
        },
        "Functions & calculus" => {
            if skill_l.contains("series") || skill_l.contains("taylor") || skill_l.contains("maclaurin") || skill_l.contains("geometric") {
                Suggestion {
                    title: "Work through the Calculus course".into(),
                    body: "The new Calculus course pairs animated explanations with procedural practice, unit tests and a timed final — start with the Sequences & Series unit to rebuild convergence and Maclaurin coefficients.".into(),
                    action_kind: "course".into(),
                    action_target: "series".into(),
                    action_label: "Open Series unit".into(),
                }
            } else {
                Suggestion {
                    title: "Work through the Calculus course".into(),
                    body: "Seven units from limits to ODEs: read the animated lesson, then drill fresh procedural problems with mistake-specific feedback and a timed unit test.".into(),
                    action_kind: "course".into(),
                    action_target: "".into(),
                    action_label: "Open Calculus course".into(),
                }
            }
        }
        "Limits" => Suggestion {
            title: "Limits: see the hole, then cancel it".into(),
            body: "Start with the Limits & Continuity lesson and its animated explanation, then drill 0/0 factoring, infinity limits, special trig/exponential limits and continuity problems until they are automatic.".into(),
            action_kind: "course".into(),
            action_target: "limits".into(),
            action_label: "Open Limits unit".into(),
        },
        "Series" | "Sequences & series" => Suggestion {
            title: "Series: approximations you can see".into(),
            body: "The Sequences & Series unit includes a Taylor-polynomial animation, geometric/telescoping sums, convergence tests and radius of convergence, plus a shadowed unit test.".into(),
            action_kind: "course".into(),
            action_target: "series".into(),
            action_label: "Open Series unit".into(),
        },
        "Combinatorics" | "Discrete math" | "Probability" => Suggestion {
            title: "Sharpen operative thinking in the Gauntlet".into(),
            body: "Operative Gauntlet mixes mental arithmetic, remainders, gcd, determinants and products. Fast mixed retrieval makes counting and case-work more reliable.".into(),
            action_kind: "marathon".into(),
            action_target: "gauntlet".into(),
            action_label: "Start Operative Gauntlet".into(),
        },
        "Algebra" => Suggestion {
            title: "Cross-train with a mixed auto quiz".into(),
            body: "Generate a fresh Mixed Everything quiz, or focus number theory/geometry in the Auto Quiz builder. Every seed produces new variants with hints and slip diagnoses.".into(),
            action_kind: "quiz".into(),
            action_target: "mixed".into(),
            action_label: "Open Auto Quiz".into(),
        },
        _ => Suggestion {
            title: "Cross-train with the Operative Gauntlet".into(),
            body: "A mixed five-minute blitz sharpens speed and switching between representations, then come back and retake this paper.".into(),
            action_kind: "marathon".into(),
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
        let (correct, your_display, _) = if answered { grade_question(q, &raw) } else { (false, "(blank)".into(), String::new()) };
        if answered {
            answered_count += 1;
        }
        if correct {
            correct_count += 1;
        }
        let entry = topic_stats.get_mut(&q.topic).unwrap();
        entry.1 += 1;
        if correct {
            entry.0 += 1;
        }
        let suggestion = if correct { &q.suggestion_right } else { &q.suggestion_wrong }.clone();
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
                pct: if n == 0 { 0.0 } else { (c as f64 / n as f64 * 1000.0).round() / 10.0 },
            })
        })
        .collect();
    let score_pct = if total == 0 { 0.0 } else { (correct_count as f64 / total as f64 * 1000.0).round() / 10.0 };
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
    if let Some(weakest) = by_topic
        .iter()
        .filter(|t| t.pct < 100.0)
        .min_by(|a, b| a.pct.partial_cmp(&b.pct).unwrap_or(std::cmp::Ordering::Equal).then(a.total.cmp(&b.total)))
    {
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
            action_kind: "marathon".into(),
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
                action_kind: "marathon".into(),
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

    #[test]
    fn exam_bank_loads_and_has_expected_shape() {
        let bank = ExamBank::load();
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
        let bank = ExamBank::load();
        let exam = bank.get("linear-algebra-midterm").unwrap();
        // Build a perfect submission and a blank one.
        let mut answers = HashMap::new();
        for q in &exam.questions {
            let a = if q.qtype == "choice" { q.answer_index.unwrap().to_string() } else { format!("{}", q.answer.unwrap()) };
            answers.insert(q.id.clone(), a);
        }
        let perfect = build_report(exam, SubmitRequest { answers, elapsed_secs: Some(120) });
        assert_eq!(perfect.correct_count as usize, exam.questions.len());
        assert_eq!(perfect.score_pct, 100.0);
        let blank = build_report(exam, SubmitRequest { answers: HashMap::new(), elapsed_secs: Some(0) });
        assert_eq!(blank.correct_count, 0);
        assert_eq!(blank.skipped_count as usize, exam.questions.len());
        assert!(!blank.suggestions.is_empty());
        let q = &exam.questions[0];
        let resp = check_question(exam, CheckRequest { question_id: q.id.clone(), answer: String::new() }).unwrap();
        assert!(!resp.correct);
        assert!(!resp.solution.is_empty());
    }

    #[test]
    fn fraction_answers_are_accepted() {
        let bank = ExamBank::load();
        let exam = bank.get("amc-aime-sprint").unwrap();
        let q = exam.questions.iter().find(|q| q.id == "amc6").unwrap();
        let ok = check_question(exam, CheckRequest { question_id: q.id.clone(), answer: "2/9".into() }).unwrap();
        assert!(ok.correct, "2/9 should be accepted");
        let no = check_question(exam, CheckRequest { question_id: q.id.clone(), answer: "1/4".into() }).unwrap();
        assert!(!no.correct);
    }
}
