//! Interactive lab drill banks (7 labs / 161 drills): canonical YAML loading with
//! legacy JSON support for external data directories. Pure Rust, shared by TUI and CLI.

use crate::linalg::parse_number;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Fact {
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LabTask {
    pub id: String,
    #[serde(rename = "type")]
    pub qtype: String,
    pub prompt: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub solution: String,
    #[serde(default)]
    pub explain: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub correct: Option<usize>,
    #[serde(default)]
    pub fields: Vec<String>,
    #[serde(default)]
    pub answer: Vec<f64>,
    #[serde(default)]
    pub display: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LabCategory {
    pub id: String,
    pub title: String,
    pub tasks: Vec<LabTask>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Lab {
    pub id: String,
    pub title: String,
    pub short: String,
    #[serde(default)]
    pub eyebrow: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub blurb: String,
    #[serde(default)]
    pub color: Option<String>,
    pub categories: Vec<LabCategory>,
    #[serde(default)]
    pub formulas: Vec<String>,
    #[serde(default)]
    pub facts: Vec<Fact>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct LabsFile {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    version: Option<u32>,
    labs: Vec<Lab>,
}

#[derive(Clone, Debug)]
pub struct LabBank {
    labs: Vec<Lab>,
}

impl LabBank {
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let file: LabsFile = serde_yaml_ng::from_str(raw).map_err(|e| format!("labs.yaml: {e}"))?;
        match file.schema.as_deref() {
            Some("lattice.labs") => {}
            Some(other) => return Err(format!("labs.yaml: unsupported schema '{other}'")),
            None => return Err("labs.yaml: missing schema header".into()),
        }
        match file.version {
            Some(1) => {}
            Some(other) => return Err(format!("labs.yaml: unsupported version {other}")),
            None => return Err("labs.yaml: missing version".into()),
        }
        let errors = validate_labs(&file.labs);
        if errors.is_empty() {
            Ok(LabBank { labs: file.labs })
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn from_json(raw: &str) -> Result<Self, String> {
        let file: LabsFile = serde_json::from_str(raw).map_err(|e| format!("labs.json: {e}"))?;
        let errors = validate_labs(&file.labs);
        if errors.is_empty() {
            Ok(LabBank { labs: file.labs })
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn labs(&self) -> &[Lab] {
        &self.labs
    }

    pub fn get(&self, id: &str) -> Option<&Lab> {
        self.labs.iter().find(|l| l.id == id)
    }

    pub fn task_count(&self) -> usize {
        self.labs
            .iter()
            .flat_map(|l| l.categories.iter())
            .map(|c| c.tasks.len())
            .sum()
    }

    pub fn find_task(&self, lab_id: &str, task_id: &str) -> Option<(&Lab, &LabCategory, &LabTask)> {
        let lab = self.get(lab_id)?;
        for cat in &lab.categories {
            if let Some(task) = cat.tasks.iter().find(|t| t.id == task_id) {
                return Some((lab, cat, task));
            }
        }
        None
    }
}

pub fn validate_labs(labs: &[Lab]) -> Vec<String> {
    let mut errors = Vec::new();
    if labs.is_empty() {
        errors.push("labs.yaml: no labs defined".to_string());
    }
    let mut lab_ids = HashSet::new();
    let mut task_ids = HashSet::new();
    for lab in labs {
        if !lab_ids.insert(lab.id.clone()) {
            errors.push(format!("labs.yaml: duplicate lab id '{}'", lab.id));
        }
        if lab.title.trim().is_empty() {
            errors.push(format!("lab '{}': title is empty", lab.id));
        }
        if lab.categories.is_empty() {
            errors.push(format!("lab '{}': no categories", lab.id));
        }
        let mut cat_ids = HashSet::new();
        for cat in &lab.categories {
            if !cat_ids.insert(cat.id.clone()) {
                errors.push(format!(
                    "lab '{}': duplicate category id '{}'",
                    lab.id, cat.id
                ));
            }
            if cat.tasks.is_empty() {
                errors.push(format!("lab '{}' category '{}': no tasks", lab.id, cat.id));
            }
            for t in &cat.tasks {
                let w = format!("lab '{}' task '{}'", lab.id, t.id);
                if !task_ids.insert(t.id.clone()) {
                    errors.push(format!("{w}: duplicate task id"));
                }
                if t.prompt.trim().is_empty() {
                    errors.push(format!("{w}: prompt is empty"));
                }
                if t.hint.trim().is_empty() {
                    errors.push(format!("{w}: hint is empty"));
                }
                if t.solution.trim().is_empty() {
                    errors.push(format!("{w}: solution is empty"));
                }
                match t.qtype.as_str() {
                    "numeric" => {
                        if !t.options.is_empty() {
                            errors.push(format!("{w}: numeric task must not have options"));
                        }
                        if t.answer.is_empty() {
                            errors.push(format!("{w}: numeric task needs answers"));
                        }
                        if t.answer.len() != t.fields.len().max(1) {
                            errors.push(format!(
                                "{w}: {} answers but {} fields",
                                t.answer.len(),
                                t.fields.len()
                            ));
                        }
                        if t.answer.iter().any(|v| !v.is_finite()) {
                            errors.push(format!("{w}: non-finite answer"));
                        }
                        if t.display.trim().is_empty() {
                            errors.push(format!("{w}: numeric task needs a display answer"));
                        }
                    }
                    "choice" => {
                        if t.options.len() < 2 {
                            errors.push(format!("{w}: choice task needs at least two options"));
                        }
                        match t.correct {
                            Some(i) if i < t.options.len() => {}
                            Some(i) => errors.push(format!("{w}: correct index {i} out of range")),
                            None => errors.push(format!("{w}: choice task needs a correct index")),
                        }
                        if t.options.iter().any(|o| o.trim().is_empty()) {
                            errors.push(format!("{w}: empty option"));
                        }
                    }
                    other => errors.push(format!("{w}: unsupported task type '{other}'")),
                }
            }
        }
    }
    errors
}

/// Split a numeric answer entry like `-10 11`, `-10, 11`, `(3, 3)` or `1,2,3`
/// into individual value tokens.
pub fn split_answer_tokens(raw: &str) -> Vec<String> {
    raw.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '[' | ']'))
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

pub fn letter_for(idx: usize) -> char {
    (b'A' + idx.min(25) as u8) as char
}

pub fn format_number(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Clone, Debug)]
pub struct LabCheck {
    pub correct: bool,
    pub expected_display: String,
    pub your_display: String,
}

pub fn parse_choice(task: &LabTask, raw: &str) -> Option<usize> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    let up = t.to_uppercase();
    if up.chars().count() == 1 {
        let c = up.chars().next().unwrap();
        if c.is_ascii_alphabetic() {
            let idx = (c as u8 - b'A') as usize;
            if idx < task.options.len() {
                return Some(idx);
            }
        }
    }
    if let Ok(n) = t.parse::<usize>()
        && n >= 1
        && n <= task.options.len()
    {
        return Some(n - 1);
    }
    task.options
        .iter()
        .position(|o| o.trim().eq_ignore_ascii_case(t))
}

pub fn parse_numeric_answer(task: &LabTask, raw: &str) -> Option<Vec<f64>> {
    let n = task.answer.len();
    let trimmed = raw.trim();
    if trimmed.is_empty() || n == 0 {
        return None;
    }
    if n == 1 {
        // A single field accepts anything parse_number understands (fractions,
        // decimals, unicode minus). If extra separators were used, fall back
        // to token parsing when it yields exactly one value.
        if let Some(v) = parse_number(trimmed) {
            return Some(vec![v]);
        }
    }
    let tokens = split_answer_tokens(trimmed);
    if tokens.len() != n {
        return None;
    }
    let mut vals = Vec::with_capacity(n);
    for tok in tokens {
        let v = parse_number(&tok)?;
        vals.push(v);
    }
    Some(vals)
}

pub fn check_lab_task(task: &LabTask, raw: &str) -> LabCheck {
    if task.qtype == "choice" {
        let expected_idx = task.correct.unwrap_or(usize::MAX);
        let expected_display = task
            .options
            .get(expected_idx)
            .map(|o| format!("{} — {}", letter_for(expected_idx), o))
            .unwrap_or_else(|| "?".into());
        let picked = parse_choice(task, raw);
        let your_display = match picked {
            Some(i) => {
                let opt = task.options.get(i).cloned().unwrap_or_default();
                format!("{} — {}", letter_for(i), opt)
            }
            None => {
                if raw.trim().is_empty() {
                    "(blank)".into()
                } else {
                    raw.trim().to_string()
                }
            }
        };
        LabCheck {
            correct: picked == Some(expected_idx),
            expected_display,
            your_display,
        }
    } else {
        let expected_display = if task.display.trim().is_empty() {
            task.answer
                .iter()
                .map(|v| format_number(*v))
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            task.display.clone()
        };
        let parsed = parse_numeric_answer(task, raw);
        let correct = match &parsed {
            Some(vals) => {
                vals.len() == task.answer.len()
                    && vals
                        .iter()
                        .zip(task.answer.iter())
                        .all(|(a, b)| (a - b).abs() <= 1e-6)
            }
            None => false,
        };
        let your_display = if raw.trim().is_empty() {
            "(blank)".into()
        } else {
            raw.trim().to_string()
        };
        LabCheck {
            correct,
            expected_display,
            your_display,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_labs_are_valid() {
        let bank = LabBank::from_yaml(include_str!("../../../lattice-rs/data/labs.yaml")).unwrap();
        assert_eq!(bank.labs().len(), 7);
        assert_eq!(bank.task_count(), 161);
    }

    #[test]
    fn numeric_tokens_and_fractions() {
        let task = LabTask {
            id: "t".into(),
            qtype: "numeric".into(),
            prompt: "p".into(),
            hint: "h".into(),
            solution: "s".into(),
            explain: "e".into(),
            options: vec![],
            correct: None,
            fields: vec!["x".into(), "y".into()],
            answer: vec![-10.0, 11.0],
            display: "".into(),
        };
        assert!(check_lab_task(&task, "-10 11").correct);
        assert!(check_lab_task(&task, "(−10, 11)").correct);
        assert!(!check_lab_task(&task, "10, 11").correct);
        let one = LabTask {
            fields: vec!["r".into()],
            answer: vec![0.5],
            display: "1/2".into(),
            ..task.clone()
        };
        assert!(check_lab_task(&one, "1/2").correct);
        assert!(check_lab_task(&one, "0.5").correct);
        assert!(!check_lab_task(&one, "2").correct);
    }

    #[test]
    fn choice_accepts_letter_number_or_text() {
        let task = LabTask {
            id: "c".into(),
            qtype: "choice".into(),
            prompt: "p".into(),
            hint: "h".into(),
            solution: "s".into(),
            explain: "e".into(),
            options: vec![
                "Hyperbola".into(),
                "Ellipse".into(),
                "Circle".into(),
                "Parabola".into(),
            ],
            correct: Some(0),
            fields: vec![],
            answer: vec![],
            display: "".into(),
        };
        assert!(check_lab_task(&task, "a").correct);
        assert!(check_lab_task(&task, "1").correct);
        assert!(check_lab_task(&task, "Hyperbola").correct);
        assert!(!check_lab_task(&task, "B").correct);
        assert_eq!(check_lab_task(&task, "b").expected_display, "A — Hyperbola");
    }
}
