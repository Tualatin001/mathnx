//! Plain-text rendering of blitz tasks. Shared by the TUI and CLI so a task
//! looks the same in both places.

use crate::blitz::Task;
use serde_json::Value;

pub fn um(n: i64) -> String {
    if n < 0 {
        format!("−{}", -n)
    } else {
        n.to_string()
    }
}

fn as_i64(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn as_vec_i64(v: Option<&Value>) -> Vec<i64> {
    v.and_then(|x| x.as_array())
        .map(|a| a.iter().map(as_i64).collect())
        .unwrap_or_default()
}

fn as_matrix(v: Option<&Value>) -> Vec<Vec<i64>> {
    v.and_then(|x| x.as_array())
        .map(|rows| rows.iter().map(|r| as_vec_i64(Some(r))).collect())
        .unwrap_or_default()
}

pub fn vec_inline(v: &[i64]) -> String {
    format!(
        "({})",
        v.iter().map(|x| um(*x)).collect::<Vec<_>>().join(", ")
    )
}

pub fn matrix_inline(m: &[Vec<i64>]) -> String {
    let rows: Vec<String> = m
        .iter()
        .map(|r| r.iter().map(|x| um(*x)).collect::<Vec<_>>().join(" "))
        .collect();
    format!("[{}]", rows.join("; "))
}

pub fn matrix_rows(m: &[Vec<i64>], bars: bool) -> Vec<String> {
    if m.is_empty() {
        return vec!["[]".into()];
    }
    let cols = m.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut widths = vec![0usize; cols];
    let cells: Vec<Vec<String>> = m
        .iter()
        .map(|r| r.iter().map(|x| um(*x)).collect())
        .collect();
    for row in &cells {
        for (j, c) in row.iter().enumerate() {
            widths[j] = widths[j].max(c.chars().count());
        }
    }
    cells
        .iter()
        .map(|row| {
            let padded: Vec<String> = (0..cols)
                .map(|j| {
                    let cell = row.get(j).cloned().unwrap_or_default();
                    let pad = widths[j].saturating_sub(cell.chars().count());
                    format!("{}{}", " ".repeat(pad), cell)
                })
                .collect();
            if bars {
                format!("| {} |", padded.join("  "))
            } else {
                format!("[ {} ]", padded.join("  "))
            }
        })
        .collect()
}

fn quat_text(q: &[i64]) -> String {
    let names = ["", "i", "j", "k"];
    let mut out = String::new();
    for (i, &c) in q.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let abs = c.abs();
        let body = if i == 0 {
            abs.to_string()
        } else if abs == 1 {
            names[i].to_string()
        } else {
            format!("{abs}{}", names[i])
        };
        if out.is_empty() {
            if c < 0 {
                out.push('−');
            }
            out.push_str(&body);
        } else if c < 0 {
            out.push_str(" − ");
            out.push_str(&body);
        } else {
            out.push_str(" + ");
            out.push_str(&body);
        }
    }
    if out.is_empty() { "0".into() } else { out }
}

fn system_lines(task: &Task) -> Vec<String> {
    let d = &task.data;
    let matrix = as_matrix(d.get("matrix"));
    let rhs = as_vec_i64(d.get("rhs"));
    let vars: Vec<String> = task
        .answer_shape
        .labels
        .clone()
        .unwrap_or_else(|| vec!["x".into(), "y".into()]);
    let mut rows: Vec<(String, String)> = Vec::new();
    for (ri, row) in matrix.iter().enumerate() {
        let mut lhs = String::new();
        for (ci, &coef) in row.iter().enumerate() {
            if coef == 0 {
                continue;
            }
            let var = vars
                .get(ci)
                .cloned()
                .unwrap_or_else(|| format!("x{}", ci + 1));
            let abs = coef.abs();
            let term = if abs == 1 { var } else { format!("{abs}{var}") };
            if lhs.is_empty() {
                if coef < 0 {
                    lhs.push('−');
                }
                lhs.push_str(&term);
            } else if coef < 0 {
                lhs.push_str(" − ");
                lhs.push_str(&term);
            } else {
                lhs.push_str(" + ");
                lhs.push_str(&term);
            }
        }
        if lhs.is_empty() {
            lhs = "0".into();
        }
        let r = rhs.get(ri).copied().unwrap_or(0);
        let rhs_text = if r < 0 {
            format!("−{}", -r)
        } else {
            r.to_string()
        };
        rows.push((lhs, rhs_text));
    }
    let max_lhs = rows
        .iter()
        .map(|(l, _)| l.chars().count())
        .max()
        .unwrap_or(0);
    rows.iter()
        .map(|(l, r)| {
            format!(
                "  {}{} = {}",
                " ".repeat(max_lhs.saturating_sub(l.chars().count())),
                l,
                r
            )
        })
        .collect()
}

/// Render a task's main display as plain-text lines.
pub fn task_lines(task: &Task) -> Vec<String> {
    let d = &task.data;
    match task.kind.as_str() {
        "system2" | "system3" => system_lines(task),
        "det2" | "det3" | "det4" => {
            let m = as_matrix(d.get("matrix"));
            matrix_rows(&m, true)
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    if i == 0 {
                        format!("det {line}")
                    } else {
                        format!("    {line}")
                    }
                })
                .collect()
        }
        "scalar_vec" => vec![format!(
            "{} · {}",
            um(as_i64(d.get("scalar").unwrap_or(&Value::Null))),
            vec_inline(&as_vec_i64(d.get("vector")))
        )],
        "dot" | "cross" => {
            let sep = if task.kind == "dot" { "·" } else { "×" };
            vec![format!(
                "{} {} {}",
                vec_inline(&as_vec_i64(d.get("u"))),
                sep,
                vec_inline(&as_vec_i64(d.get("v")))
            )]
        }
        "matvec" => {
            let m = as_matrix(d.get("matrix"));
            let v = as_vec_i64(d.get("vector"));
            let col = format!(
                "[{}]",
                v.iter().map(|x| um(*x)).collect::<Vec<_>>().join("; ")
            );
            vec![format!("{} · {}", matrix_inline(&m), col)]
        }
        "matmul" => {
            let a = as_matrix(d.get("a"));
            let b = as_matrix(d.get("b"));
            vec![format!("{} · {}", matrix_inline(&a), matrix_inline(&b))]
        }
        "arithmetic" => vec![
            d.get("text")
                .and_then(|v| v.as_str())
                .unwrap_or(&task.title)
                .to_string(),
        ],
        "mod" => vec![format!(
            "{} mod {}",
            um(as_i64(d.get("a").unwrap_or(&Value::Null))),
            um(as_i64(d.get("m").unwrap_or(&Value::Null)))
        )],
        "gcd" => vec![format!(
            "gcd({}, {})",
            um(as_i64(d.get("a").unwrap_or(&Value::Null))),
            um(as_i64(d.get("b").unwrap_or(&Value::Null)))
        )],
        "percent" => vec![format!(
            "{}% of {}",
            um(as_i64(d.get("p").unwrap_or(&Value::Null))),
            um(as_i64(d.get("n").unwrap_or(&Value::Null)))
        )],
        "quat_add" | "quat_mul" => {
            let q = as_vec_i64(d.get("q"));
            let r = as_vec_i64(d.get("r"));
            vec![
                format!("q = {}", quat_text(&q)),
                format!("r = {}", quat_text(&r)),
            ]
        }
        _ => {
            if let Some(expr) = d.get("expr").and_then(|v| v.as_str()) {
                vec![expr.to_string()]
            } else {
                vec![task.title.clone()]
            }
        }
    }
}

/// Human field guide for an answer: `A: Re · B: Im`.
pub fn fields_guide(task: &Task) -> String {
    let letters = "ABCDEFGH";
    task.fields
        .iter()
        .enumerate()
        .map(|(i, f)| format!("{}: {}", letters.chars().nth(i).unwrap_or('?'), f))
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn expected_display(expected: &[i64]) -> String {
    expected
        .iter()
        .map(|v| um(*v))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blitz::task_preview;

    #[test]
    fn tasks_render_for_every_mode() {
        for mode in crate::blitz::BLITZ_MODES {
            let t = task_preview(mode, 2, 42).unwrap();
            let lines = task_lines(&t.task);
            assert!(!lines.is_empty(), "mode {mode} rendered no lines");
            assert!(
                lines.iter().all(|l| !l.trim().is_empty()),
                "mode {mode}: {lines:?}"
            );
        }
    }

    #[test]
    fn matrix_and_system_shapes() {
        let t = task_preview("gauss", 1, 7).unwrap();
        let lines = task_lines(&t.task);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains('='));
        let d = task_preview("det", 2, 9).unwrap();
        let lines = task_lines(&d.task);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("det |"));
    }
}
