//! Marathon blitz engine: adaptive task generation, timed sessions, server-side
//! grading, XP/combo scoring and coaching summaries.

use crate::linalg::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Instant;

/// Tiny deterministic SplitMix64 RNG. Keeping it in-tree removes the `rand`
/// dependency and makes every generated task reproducible from a seed.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng {
            state: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA076_1D64_78BD_642F,
        }
    }

    pub fn from_entropy() -> Self {
        use std::time::{SystemTime, UNIX_EPOCH};
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let pid = std::process::id() as u64;
        let addr = &t as *const u64 as u64;
        Self::new(t ^ pid.rotate_left(32) ^ addr.rotate_left(11))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Unbiased-enough multiply-high reduction in `[0, n)`.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            ((self.next_u64() as u128 * n as u128) >> 64) as u64
        }
    }

    /// Uniform integer in `[lo, hi]` (inclusive).
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        if hi <= lo {
            return lo;
        }
        lo + self.below((hi - lo + 1) as u64) as i64
    }

    pub fn gen_bool(&mut self, p: f64) -> bool {
        let p = p.clamp(0.0, 1.0);
        ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64) < p
    }

    pub fn pick<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            None
        } else {
            Some(&slice[self.below(slice.len() as u64) as usize])
        }
    }
}

pub const BLITZ_MODES: [&str; 9] = [
    "gauss",
    "det",
    "products",
    "gauntlet",
    "trig",
    "complex",
    "quaternion",
    "geometry",
    "graphs",
];

#[derive(Clone, Copy, Debug)]
pub struct BlitzModeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub short: &'static str,
    pub tag: &'static str,
    pub blurb: &'static str,
    pub tip: &'static str,
    pub points: &'static [&'static str],
}

pub const BLITZ_INFO: [BlitzModeInfo; 9] = [
    BlitzModeInfo {
        id: "gauss", name: "Gauss Blitz", short: "Gauss", tag: "Linear systems",
        blurb: "Solve 2×2 and 3×3 linear systems with Gaussian elimination. A miss gives a vivid hint and keeps the task open.",
        tip: "Look for a pivot of ±1 before eliminating. Swap rows to bring it into place, clear its column, then back-substitute.",
        points: &["2×2 warm-up → 3×3 systems", "Hints without skipping", "Auto-raise tier on a 2-solve streak"],
    },
    BlitzModeInfo {
        id: "det", name: "Determinant Rush", short: "Determinants", tag: "Determinants",
        blurb: "Blaze through 2×2 and 3×3 determinants, then crack sparse 4×4 matrices by expanding along zeros.",
        tip: "Create zeros with a row or column operation, then expand along the zero-rich line. Count every row swap as a sign flip.",
        points: &["2×2 reps → 3×3 cofactor expansion", "Sparse 4×4 matrices at Tier 3", "Cofactor-sign hints"],
    },
    BlitzModeInfo {
        id: "products", name: "Product Blitz", short: "Products", tag: "Matrices · vectors · scalars",
        blurb: "Multiply everything: dot and cross products, scalar–vector, matrix–vector and matrix–matrix products.",
        tip: "Matrices are row × column. Dot products pair matching entries. Cross products follow the cyclic i → j → k pattern.",
        points: &["Fields bound to letters A, B, C…", "Matrix × vector and matrix × matrix", "2×3 × 3×2 products at Tier 3"],
    },
    BlitzModeInfo {
        id: "gauntlet", name: "Operative Gauntlet", short: "Gauntlet", tag: "Mixed marathon",
        blurb: "A moving mix of mental arithmetic, remainders, GCD, percentages, determinants, systems and products.",
        tip: "Name the operation before you compute. If a task stalls you, apply the hint and keep the clock moving.",
        points: &["Switch modes every task", "Arithmetic + number sense + linear algebra", "Pure operative thinking"],
    },
    BlitzModeInfo {
        id: "trig", name: "Trig Blitz", short: "Trig", tag: "Identities · equations · applications",
        blurb: "Unit-circle identities, trig equations and wave applications — hints and a playbook of formulas at your side.",
        tip: "For identities, look for Pythagoras, double-angle forms or reciprocal pairs. For equations, find the reference angle, place it in each quadrant, then count inside the interval.",
        points: &["Identities, equations, applications", "Unit-circle and wave reasoning", "Playbook: identities, equations, algorithm"],
    },
    BlitzModeInfo {
        id: "complex", name: "Complex Blitz", short: "Complex", tag: "Multiply · divide · powers · modulus",
        blurb: "Multiply and divide complex numbers with FOIL and conjugates, evaluate powers of i, and spot moduli from Pythagorean triples.",
        tip: "Multiply with FOIL and i² = −1. Divide by multiplying top and bottom by the conjugate. For |a + bi|, look for a Pythagorean triple.",
        points: &["Products and quotients (Re, Im fields)", "Powers of i and squares", "Modulus using triples"],
    },
    BlitzModeInfo {
        id: "quaternion", name: "Quaternion Blitz", short: "Quaternions", tag: "Add · subtract · Hamilton product · rotations",
        blurb: "Add and subtract four-dimensional quaternions, multiply them with Hamilton’s rules, and act on vectors by rotations q v q*.",
        tip: "Use i² = j² = k² = ijk = −1 and collect 1, i, j, k. A unit quaternion cos(θ/2) + u sin(θ/2) rotates by θ around axis u via q v q*.",
        points: &["Four fields bound to 1, i, j, k", "Hamilton products at Tier 2–3", "Rotation action with axis and half-angle"],
    },
    BlitzModeInfo {
        id: "geometry", name: "Geometry Blitz", short: "Geometry", tag: "Triangles · sections · curves · planes",
        blurb: "Divide segments by ratios, average centroids, crack right-triangle radii, complete the square for circles and ellipses, and measure distance to a plane.",
        tip: "Write the formula first: cross-weight the section formula, average the centroid, use r = (a + b − c)/2 for right triangles, and complete the square for circles.",
        points: &["Section formula and centroid", "Inradius, circumradius, distances", "Circles, ellipses and normal planes"],
    },
    BlitzModeInfo {
        id: "graphs", name: "Euler Graph Blitz", short: "Graphs", tag: "V − E + F = 2 · planar graphs",
        blurb: "Apply Euler’s formula to connected planar graphs, Platonic solids, trees and triangulations. Missing faces, edges and vertices fall in seconds.",
        tip: "For a connected planar graph V − E + F = 2. A tree has E = V − 1; a triangulation has E = 3V − 6. Rearrange for the missing count.",
        points: &["V − E + F = 2 with the outer face", "Platonic solids and trees", "Triangulations: E = 3V − 6"],
    },
];

pub fn mode_info(id: &str) -> Option<&'static BlitzModeInfo> {
    BLITZ_INFO.iter().find(|m| m.id == id)
}

#[derive(Clone, Debug, Serialize)]
pub struct AnswerShape {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cols: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Task {
    pub id: String,
    pub kind: String,
    pub level: u8,
    pub title: String,
    pub instruction: String,
    pub data: Value,
    pub answer_shape: AnswerShape,
    pub fields: Vec<String>,
}

/// Public task payload: the generated task plus a method hint and per-field
/// accepted prefixes (used by clients for smart auto-check without failing
/// while the learner is still typing the correct answer).
#[derive(Clone, Debug, Serialize)]
pub struct PublicTask {
    #[serde(flatten)]
    pub task: Task,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hint: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub answer_prefixes: Vec<Vec<String>>,
}

impl std::ops::Deref for PublicTask {
    type Target = Task;
    fn deref(&self) -> &Task {
        &self.task
    }
}

impl std::ops::DerefMut for PublicTask {
    fn deref_mut(&mut self) -> &mut Task {
        &mut self.task
    }
}

#[derive(Clone, Debug)]
pub struct InternalTask {
    pub task: Task,
    pub expected: Vec<i64>,
    pub explanation: String,
}

/// Accepted numeric prefixes for one expected integer answer, e.g. -12 gives
/// ["-", "-1", "-12"]; 0 gives ["0"]. Clients treat an entry matching one of
/// these prefixes as still in progress rather than a miss.
pub fn answer_prefixes_for(expected: i64) -> Vec<String> {
    let text = expected.to_string();
    let mut out = Vec::new();
    for n in 1..=text.len() {
        out.push(text[..n].to_string());
    }
    out
}

fn public_task(internal: &InternalTask) -> PublicTask {
    PublicTask {
        hint: quick_hint(&internal.task),
        answer_prefixes: internal
            .expected
            .iter()
            .map(|v| answer_prefixes_for(*v))
            .collect(),
        task: internal.task.clone(),
    }
}

/// Recover the expected integer values encoded by a public task's
/// `answer_prefixes` (the last prefix of each field is the complete value).
pub fn expected_from_prefixes(prefixes: &[Vec<String>]) -> Option<Vec<i64>> {
    if prefixes.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(prefixes.len());
    for list in prefixes {
        let last = list.last()?;
        let n = parse_number(last)?;
        if !n.is_finite() || (n - n.round()).abs() > 1e-6 {
            return None;
        }
        out.push(n.round() as i64);
    }
    Some(out)
}

/// Smart auto-check state for a marathon answer entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoCheckState {
    /// No field has been filled yet.
    Empty,
    /// Entry can still become a correct answer (valid prefix or unfinished token).
    Pending,
    /// The entry is complete/correct, or a field already contradicts the
    /// expected value and the task can be submitted/failed without Enter.
    Ready,
}

fn normalize_answer_text(raw: &str) -> String {
    raw.trim().replace(['−', '–', '—'], "-").replace(' ', "")
}

fn is_expected_prefix(raw: &str, expected: i64) -> bool {
    let text = normalize_answer_text(raw);
    if text.is_empty() {
        return true;
    }
    let exp = expected.to_string();
    let stripped = text.strip_prefix('+').unwrap_or(&text);
    let forms = [exp.clone(), format!("+{exp}")];
    if forms
        .iter()
        .any(|candidate| candidate.len() > stripped.len() && candidate.starts_with(stripped))
    {
        return true;
    }
    matches!(text.chars().last(), Some('+' | '-' | '.' | '/'))
}

fn expected_matches(parsed: f64, expected: i64) -> bool {
    (parsed - expected as f64).abs() <= 1e-6
}

/// Auto-check state for multi-field numeric tasks (empty fields count as 0).
/// A field that parses to a number contradicting the expected value marks the
/// answer ready immediately so a wrong initial input fails without Enter;
/// correct prefixes and unfinished tokens stay pending.
pub fn auto_check_state(raws: &[String], expected: &[i64]) -> AutoCheckState {
    if raws.is_empty() || expected.is_empty() {
        return AutoCheckState::Empty;
    }
    if !raws
        .iter()
        .any(|raw| !normalize_answer_text(raw).is_empty())
    {
        return AutoCheckState::Empty;
    }
    let n = raws.len().max(expected.len());
    let mut all_correct = true;
    let mut any_wrong = false;
    for i in 0..n {
        let raw = raws.get(i).map(String::as_str).unwrap_or("");
        let text = normalize_answer_text(raw);
        let exp = expected.get(i).copied().unwrap_or(0);
        if text.is_empty() {
            if exp != 0 {
                all_correct = false;
            }
            continue;
        }
        match parse_number(&text) {
            Some(parsed) if expected_matches(parsed, exp) => {}
            Some(_) if is_expected_prefix(&text, exp) => {
                all_correct = false;
            }
            Some(_) => any_wrong = true,
            None => all_correct = false,
        }
    }
    if any_wrong || all_correct {
        AutoCheckState::Ready
    } else {
        AutoCheckState::Pending
    }
}

/// Fallback auto-check when a restored snapshot has no answer guides: wait for
/// unfinished tokens, otherwise check once all entered fields parse as numbers.
pub fn basic_auto_check_state(raws: &[String]) -> AutoCheckState {
    if raws.is_empty() || raws.iter().all(|raw| normalize_answer_text(raw).is_empty()) {
        return AutoCheckState::Empty;
    }
    let mut all_valid = true;
    for raw in raws {
        let text = normalize_answer_text(raw);
        if text.is_empty() {
            continue;
        }
        if parse_number(&text).is_none() {
            all_valid = false;
        }
    }
    if all_valid {
        AutoCheckState::Ready
    } else {
        AutoCheckState::Pending
    }
}

#[derive(Clone, Debug)]
struct KindStat {
    attempts: u32,
    correct: u32,
    total_ms: u64,
}

#[derive(Debug)]
pub struct BlitzSession {
    id: String,
    mode: String,
    duration_secs: u32,
    started_at: Instant,
    level: u8,
    level_streak: u8,
    solved: u32,
    first_try_solved: u32,
    attempts: u32,
    combo: u32,
    best_combo: u32,
    xp: u32,
    total_time_ms: u64,
    by_kind: HashMap<String, KindStat>,
    current: Option<InternalTask>,
    seq: u32,
    last_task_at_ms: u64,
    attempts_on_current: u32,
    task_elapsed_ms: u64,
    rng: Rng,
    finished: bool,
    summary: Option<BlitzSummary>,
}

#[derive(Debug)]
pub struct BlitzErr {
    pub status: u16,
    pub message: String,
}

impl BlitzErr {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        BlitzErr {
            status,
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FinishRequest {
    pub session_id: String,
}

#[derive(Default)]
pub struct BlitzStore {
    sessions: HashMap<String, BlitzSession>,
    start_seq: u64,
}

#[derive(Debug, Serialize)]
pub struct StartResponse {
    pub session_id: String,
    pub mode: String,
    pub duration_secs: u32,
    pub task: PublicTask,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartRequest {
    pub mode: String,
    #[serde(default)]
    pub duration_secs: Option<u32>,
    /// Optional deterministic seed for tests, CLI replays and modding.
    #[serde(default)]
    pub seed: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerRequest {
    pub session_id: String,
    pub task_id: String,
    #[serde(default)]
    pub answer: Vec<String>,
    #[serde(default)]
    pub elapsed_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct AnswerResponse {
    pub correct: bool,
    /// Filled on a correct answer, or on the second miss when the worked
    /// solution is revealed. Empty on a first miss so the learner can retry.
    pub expected: Vec<i64>,
    pub explanation: String,
    /// A quick, vivid method hint shown on a miss. The task is NOT skipped.
    pub hint: String,
    /// True when the expected answer + explanation are being revealed.
    pub show_solution: bool,
    /// Submissions made on the current task (1 = first try, 2+ = retry).
    pub attempts_on_task: u32,
    pub xp_gained: u32,
    pub xp_total: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub solved: u32,
    pub first_try_solved: u32,
    pub attempts: u32,
    pub accuracy: f64,
    pub level: u8,
    pub level_streak: u8,
    pub next_task: Option<PublicTask>,
    pub finished: bool,
    pub late: bool,
    pub time_left_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct KindSummary {
    pub kind: String,
    pub label: String,
    pub attempts: u32,
    pub correct: u32,
    pub accuracy: f64,
    pub avg_time_ms: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct BlitzTargets {
    pub gold: u32,
    pub silver: u32,
    pub bronze: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct BlitzSummary {
    pub session_id: String,
    pub mode: String,
    pub duration_secs: u32,
    pub elapsed_secs: f64,
    pub solved: u32,
    pub first_try_solved: u32,
    pub attempts: u32,
    pub accuracy: f64,
    pub best_combo: u32,
    pub xp: u32,
    pub avg_time_ms: u64,
    pub level: u8,
    pub rank: String,
    pub rank_tier: String,
    pub targets: BlitzTargets,
    pub by_kind: Vec<KindSummary>,
    pub coach: Vec<String>,
}

fn ri(rng: &mut Rng, lo: i64, hi: i64) -> i64 {
    rng.range(lo, hi)
}

/// Random integer in [lo, hi] that is never 0 (generated data avoids zeros).
fn nz(rng: &mut Rng, lo: i64, hi: i64) -> i64 {
    if lo > 0 || hi < 0 {
        return ri(rng, lo, hi);
    }
    loop {
        let v = ri(rng, lo, hi);
        if v != 0 {
            return v;
        }
    }
}

/// Find a nonzero vector orthogonal to `u` within [-lim, lim] (used so dot
/// products cancel to 0 often while keeping every given component nonzero).
fn orthogonal_nonzero(rng: &mut Rng, u: &[i64], lim: i64) -> Option<Vec<i64>> {
    if u.len() == 2 {
        let v = vec![-u[1], u[0]];
        if v.iter().all(|x| *x != 0 && x.abs() <= lim) {
            return Some(v);
        }
    }
    for _ in 0..400 {
        let mut v = Vec::with_capacity(u.len());
        for _ in 0..u.len() {
            v.push(nz(rng, -lim, lim));
        }
        if dot_i64(u, &v) == 0 {
            return Some(v);
        }
    }
    None
}

fn shape_scalar() -> AnswerShape {
    AnswerShape {
        kind: "scalar".into(),
        labels: None,
        rows: None,
        cols: None,
    }
}

fn shape_vector(labels: &[&str]) -> AnswerShape {
    AnswerShape {
        kind: "vector".into(),
        labels: Some(labels.iter().map(|s| s.to_string()).collect()),
        rows: None,
        cols: None,
    }
}

fn shape_grid(rows: usize, cols: usize) -> AnswerShape {
    AnswerShape {
        kind: "grid".into(),
        labels: Some(grid_labels(rows, cols)),
        rows: Some(rows),
        cols: Some(cols),
    }
}

fn grid_labels(rows: usize, cols: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(rows * cols);
    for r in 0..rows {
        for c in 0..cols {
            out.push(format!("c{}{}", r + 1, c + 1));
        }
    }
    out
}

fn vec_fields(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|s| s.to_string()).collect()
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "system2" => "2×2 systems",
        "system3" => "3×3 systems",
        "det2" => "2×2 determinants",
        "det3" => "3×3 determinants",
        "det4" => "4×4 determinants",
        "dot" => "Dot products",
        "cross" => "Cross products",
        "scalar_vec" => "Scalar × vector",
        "vec_add" => "Vector addition",
        "vec_sub" => "Vector subtraction",
        "matvec" => "Matrix × vector",
        "matmul" => "Matrix products",
        "arithmetic" => "Mental arithmetic",
        "mod" => "Remainders",
        "gcd" => "GCD",
        "percent" => "Percentages",
        "trig_identity" => "Trig identities",
        "trig_equation" => "Trig equations",
        "trig_application" => "Trig applications",
        "cx_mul" => "Complex multiplication",
        "cx_div" => "Complex division",
        "cx_mod" => "Complex modulus",
        "cx_pow" => "Complex powers",
        "quat_add" => "Quaternion sums",
        "quat_mul" => "Quaternion products",
        "quat_rot" => "Quaternion rotations",
        "geo_section" => "Section formula",
        "geo_centroid" => "Triangle centroid",
        "geo_distance" => "Distances",
        "geo_inradius" => "Right-triangle inradius",
        "geo_circumradius" => "Right-triangle circumradius",
        "geo_area" => "Triangle area",
        "geo_circle_center" => "Circle centre",
        "geo_circle_radius" => "Circle radius",
        "geo_ellipse_focus" => "Ellipse focal distance",
        "geo_plane_dist" => "Distance to a plane",
        "graph_euler" => "Euler's formula",
        "graph_platonic" => "Platonic solids",
        "graph_tree" => "Trees & triangulations",
        _ => "Tasks",
    }
}

// ---------------------------------------------------------------------------
// Task generators
// ---------------------------------------------------------------------------

fn system2(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let limit = if level >= 3 { 5 } else { 4 };
    loop {
        let (a, b, c, d) = (
            nz(rng, -limit, limit),
            nz(rng, -limit, limit),
            nz(rng, -limit, limit),
            nz(rng, -limit, limit),
        );
        let det = a * d - b * c;
        if det == 0 || det.abs() < 2 {
            continue;
        }
        let x = ri(rng, -5, 4);
        let y = ri(rng, -5, 4);
        if x == 0 && y == 0 {
            continue;
        }
        let r1 = a * x + b * y;
        let r2 = c * x + d * y;
        if r1.abs() > 40 || r2.abs() > 40 {
            continue;
        }
        let ax = format!("{}·({})", um(a), um(x));
        let by = format!("{}·({})", um(b), um(y));
        let cx = format!("{}·({})", um(c), um(x));
        let dy = format!("{}·({})", um(d), um(y));
        let explanation = format!(
            "x = {}, y = {}. Check: {ax} + {by} = {} and {cx} + {dy} = {}. Eliminate one variable, then back-substitute.",
            um(x), um(y), um(r1), um(r2)
        );
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "system2".into(),
                level,
                title: "2 × 2 system".into(),
                instruction: "Solve the system for x and y. Drag one equation onto another to subtract it from that equation, then type the solution.".into(),
                data: json!({ "matrix": [[a, b], [c, d]], "rhs": [r1, r2] }),
                answer_shape: shape_vector(&["x", "y"]),
                fields: vec_fields(&["x", "y"]),
            },
            expected: vec![x, y],
            explanation,
        };
    }
}

fn system3(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let coeff_lim = if level >= 3 { 5 } else { 3 };
    let zero_pct = if level >= 3 { 0 } else { 4 };
    loop {
        let mut m = vec![vec![0i64; 3]; 3];
        for row in m.iter_mut() {
            for cell in row.iter_mut() {
                *cell = if (rng.below(100) as i64) < zero_pct as i64 {
                    0
                } else {
                    nz(rng, -coeff_lim, coeff_lim)
                };
            }
        }
        let det = determinant_i128(&m);
        if det == 0 || det.abs() > 400 {
            continue;
        }
        let sol = [ri(rng, -4, 4), ri(rng, -4, 4), ri(rng, -4, 4)];
        if sol == [0, 0, 0] {
            continue;
        }
        let rhs = mat_vec_i64(&m, &sol);
        if rhs.iter().any(|v| v.abs() > 60) {
            continue;
        }
        // Avoid a row of all zeros (already implied by det != 0).
        let m0 = format!("{}·({})", um(m[0][0]), um(sol[0]));
        let m1 = format!("{}·({})", um(m[0][1]), um(sol[1]));
        let m2 = format!("{}·({})", um(m[0][2]), um(sol[2]));
        let explanation = format!(
            "x = {}, y = {}, z = {}. Check row 1: {m0} + {m1} + {m2} = {}. Use row operations to clear one variable at a time.",
            um(sol[0]), um(sol[1]), um(sol[2]), um(rhs[0])
        );
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "system3".into(),
                level,
                title: "3 × 3 system".into(),
                instruction: "Solve the system for x, y and z. Drag one equation onto another to subtract it from that equation, then type the solution.".into(),
                data: json!({ "matrix": m, "rhs": rhs }),
                answer_shape: shape_vector(&["x", "y", "z"]),
                fields: vec_fields(&["x", "y", "z"]),
            },
            expected: sol.to_vec(),
            explanation,
        };
    }
}

fn det2(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    loop {
        let m = vec![
            vec![nz(rng, -7, 7), nz(rng, -7, 7)],
            vec![nz(rng, -7, 7), nz(rng, -7, 7)],
        ];
        let det = determinant_i128(&m) as i64;
        if det == 0 && rng.gen_bool(0.7) {
            continue;
        }
        let explanation = format!(
            "det = ({})·({}) − ({})·({}) = {}.",
            m[0][0], m[1][1], m[0][1], m[1][0], det
        );
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "det2".into(),
                level,
                title: "2 × 2 determinant".into(),
                instruction: "Evaluate the determinant.".into(),
                data: json!({ "matrix": m }),
                answer_shape: shape_scalar(),
                fields: vec!["det".into()],
            },
            expected: vec![det],
            explanation,
        };
    }
}

fn det3(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let lim = if level >= 3 { 6 } else { 4 };
    let zero_pct = if level >= 3 { 0 } else { 4 };
    loop {
        let mut m = vec![vec![0i64; 3]; 3];
        for row in m.iter_mut() {
            for cell in row.iter_mut() {
                *cell = if (rng.below(100) as i64) < zero_pct as i64 {
                    0
                } else {
                    nz(rng, -lim, lim)
                };
            }
        }
        let det128 = determinant_i128(&m);
        if det128 == 0 && rng.gen_bool(0.75) {
            continue;
        }
        if det128.abs() > i64::MAX as i128 {
            continue;
        }
        let det = det128 as i64;
        let a = &m[0];
        let explanation = format!(
            "det = {a0}·({e}·{i} − {f}·{h}) − {b}·({d}·{i} − {f}·{g}) + {c}·({d}·{h} − {e}·{g}) = {det}.",
            a0 = a[0], b = a[1], c = a[2],
            d = m[1][0], e = m[1][1], f = m[1][2],
            g = m[2][0], h = m[2][1], i = m[2][2]
        );
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "det3".into(),
                level,
                title: "3 × 3 determinant".into(),
                instruction: "Evaluate the determinant.".into(),
                data: json!({ "matrix": m }),
                answer_shape: shape_scalar(),
                fields: vec!["det".into()],
            },
            expected: vec![det],
            explanation,
        };
    }
}

fn det4(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    for _ in 0..600 {
        let mut m = vec![vec![0i64; 4]; 4];
        let mut zeros = 0;
        for row in m.iter_mut() {
            for cell in row.iter_mut() {
                if (rng.below(100) as i64) < 16 {
                    *cell = 0;
                    zeros += 1;
                } else {
                    *cell = nz(rng, -3, 3);
                }
            }
        }
        let row_ok = m.iter().any(|r| r.contains(&0));
        let col_ok = (0..4).any(|c| (0..4).any(|r| m[r][c] == 0));
        if !(2..=6).contains(&zeros) || !row_ok || !col_ok {
            continue;
        }
        let det128 = determinant_i128(&m);
        if det128 == 0 {
            continue;
        }
        let det = det128 as i64;
        let explanation = format!(
            "det = {det}. Expand along a row or column with zeros; remember the cofactor signs + − + − and double-check each sign flip."
        );
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "det4".into(),
                level,
                title: "4 × 4 determinant".into(),
                instruction:
                    "Evaluate the determinant. Pick the row or column with the most zeros.".into(),
                data: json!({ "matrix": m }),
                answer_shape: shape_scalar(),
                fields: vec!["det".into()],
            },
            expected: vec![det],
            explanation,
        };
    }
    // Extremely unlikely fallback: a clean triangular matrix.
    let m = vec![
        vec![2, 0, 0, 0],
        vec![1, 3, 0, 0],
        vec![0, -1, 2, 0],
        vec![4, 0, 1, -2],
    ];
    let det = determinant_i128(&m) as i64;
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "det4".into(),
            level,
            title: "4 × 4 determinant".into(),
            instruction: "Evaluate the determinant.".into(),
            data: json!({ "matrix": m }),
            answer_shape: shape_scalar(),
            fields: vec!["det".into()],
        },
        expected: vec![det],
        explanation: format!(
            "det = {det}. The matrix is triangular — multiply the diagonal entries."
        ),
    }
}

fn scalar_vec(
    rng: &mut Rng,
    id: &str,
    dim: usize,
    k_lim: i64,
    v_lim: i64,
    level: u8,
) -> InternalTask {
    let k = nz(rng, -k_lim, k_lim);
    let v: Vec<i64> = (0..dim).map(|_| nz(rng, -v_lim, v_lim)).collect();
    let out: Vec<i64> = v.iter().map(|x| x * k).collect();
    let labels: Vec<&str> = if dim == 2 {
        vec!["x", "y"]
    } else {
        vec!["x", "y", "z"]
    };
    let explanation = format!(
        "{k}·({}) = ({}).",
        v.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(", "),
        out.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "scalar_vec".into(),
            level,
            title: "Scalar × vector".into(),
            instruction: "Multiply the scalar through the vector.".into(),
            data: json!({ "scalar": k, "vector": v }),
            answer_shape: shape_vector(&labels),
            fields: vec_fields(&labels),
        },
        expected: out,
        explanation,
    }
}

fn dot(rng: &mut Rng, id: &str, dim: usize, lim: i64, level: u8) -> InternalTask {
    let u: Vec<i64> = (0..dim).map(|_| nz(rng, -lim, lim)).collect();
    let mut v: Vec<i64> = (0..dim).map(|_| nz(rng, -lim, lim)).collect();
    // Often make the dot product cancel cleanly to 0 while all components stay nonzero.
    if rng.gen_bool(0.35) {
        if let Some(orth) = orthogonal_nonzero(rng, &u, lim) {
            v = orth;
        }
    }
    let value = dot_i64(&u, &v);
    let terms: Vec<String> = u
        .iter()
        .zip(v.iter())
        .map(|(a, b)| format!("({a})·({b})"))
        .collect();
    let explanation = format!("u · v = {} = {value}.", terms.join(" + "));
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "dot".into(),
            level,
            title: "Dot product".into(),
            instruction: "Compute u · v.".into(),
            data: json!({ "u": u, "v": v }),
            answer_shape: shape_scalar(),
            fields: vec!["u·v".into()],
        },
        expected: vec![value],
        explanation,
    }
}

fn cross(rng: &mut Rng, id: &str, lim: i64, level: u8) -> InternalTask {
    let u = [nz(rng, -lim, lim), nz(rng, -lim, lim), nz(rng, -lim, lim)];
    let v = if rng.gen_bool(0.32) {
        // Share the first two components with u so the k-component cancels to 0
        // while keeping every given entry nonzero.
        let mut v3 = nz(rng, -lim, lim);
        while v3 == u[2] {
            v3 = nz(rng, -lim, lim);
        }
        [u[0], u[1], v3]
    } else {
        [nz(rng, -lim, lim), nz(rng, -lim, lim), nz(rng, -lim, lim)]
    };
    let w = cross_i64(&u, &v);
    let explanation = format!(
        "u × v = (u₂v₃ − u₃v₂, u₃v₁ − u₁v₃, u₁v₂ − u₂v₁) = ({}, {}, {}).",
        w[0], w[1], w[2]
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "cross".into(),
            level,
            title: "Cross product".into(),
            instruction: "Compute u × v.".into(),
            data: json!({ "u": u, "v": v }),
            answer_shape: shape_vector(&["x", "y", "z"]),
            fields: vec_fields(&["x", "y", "z"]),
        },
        expected: w.to_vec(),
        explanation,
    }
}

fn matvec(rng: &mut Rng, id: &str, dim: usize, a_lim: i64, v_lim: i64, level: u8) -> InternalTask {
    let mut a = vec![vec![0i64; dim]; dim];
    for row in a.iter_mut() {
        for cell in row.iter_mut() {
            *cell = nz(rng, -a_lim, a_lim);
        }
    }
    let mut v: Vec<i64> = (0..dim).map(|_| nz(rng, -v_lim, v_lim)).collect();
    // Sometimes choose v perpendicular to the first row so the first output
    // component cancels to 0 (all givens remain nonzero).
    if rng.gen_bool(0.32) {
        if let Some(perp) = orthogonal_nonzero(rng, &a[0], v_lim) {
            v = perp;
        }
    }
    let out = mat_vec_i64(&a, &v);
    let labels: Vec<&str> = if dim == 2 {
        vec!["y₁", "y₂"]
    } else {
        vec!["y₁", "y₂", "y₃"]
    };
    let explanation = format!(
        "A v = ({}).",
        out.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "matvec".into(),
            level,
            title: "Matrix × vector".into(),
            instruction: "Compute A v.".into(),
            data: json!({ "matrix": a, "vector": v }),
            answer_shape: shape_vector(&labels),
            fields: vec_fields(&labels),
        },
        expected: out,
        explanation,
    }
}

#[allow(clippy::too_many_arguments)]
fn matmul(
    rng: &mut Rng,
    id: &str,
    m: usize,
    k: usize,
    n: usize,
    lim: i64,
    zero_pct: u32,
    level: u8,
) -> InternalTask {
    let mut a = vec![vec![0i64; k]; m];
    let mut b = vec![vec![0i64; n]; k];
    for row in a.iter_mut() {
        for cell in row.iter_mut() {
            *cell = if (rng.below(100) as i64) < zero_pct as i64 {
                0
            } else {
                nz(rng, -lim, lim)
            };
        }
    }
    for row in b.iter_mut() {
        for cell in row.iter_mut() {
            *cell = if (rng.below(100) as i64) < zero_pct as i64 {
                0
            } else {
                nz(rng, -lim, lim)
            };
        }
    }
    // For square 2×2 products, sometimes make the (1,1) entry cancel to 0 by
    // choosing the first column of B orthogonal to the first row of A.
    if m == 2 && k == 2 && n == 2 && rng.gen_bool(0.34) && a[0][0] != 0 && a[0][1] != 0 {
        let cand = [-a[0][1], a[0][0]];
        if cand.iter().all(|x| *x != 0 && x.abs() <= lim) {
            b[0][0] = cand[0];
            b[1][0] = cand[1];
        }
    }
    let c = mat_mul_i64(&a, &b);
    let expected: Vec<i64> = c.iter().flatten().copied().collect();
    let rows_txt: Vec<String> = c
        .iter()
        .map(|row| {
            format!(
                "[{}]",
                row.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
        .collect();
    let explanation = format!(
        "AB = [{}]. Multiply row by column, then add.",
        rows_txt.join(", ")
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "matmul".into(),
            level,
            title: "Matrix product".into(),
            instruction: "Compute A B.".into(),
            data: json!({
                "a": a, "b": b,
                "a_rows": m, "a_cols": k, "b_cols": n
            }),
            answer_shape: shape_grid(m, n),
            fields: grid_labels(m, n),
        },
        expected,
        explanation,
    }
}

fn vector_op(
    rng: &mut Rng,
    id: &str,
    dim: usize,
    lim: i64,
    subtract: bool,
    level: u8,
) -> InternalTask {
    loop {
        let u: Vec<i64> = (0..dim).map(|_| nz(rng, -lim, lim)).collect();
        let mut v: Vec<i64> = (0..dim).map(|_| nz(rng, -lim, lim)).collect();
        let cancel_idx = rng.below(dim as u64) as usize;
        v[cancel_idx] = if subtract {
            u[cancel_idx]
        } else {
            -u[cancel_idx]
        };
        let out: Vec<i64> = u
            .iter()
            .zip(v.iter())
            .map(|(a, b)| if subtract { a - b } else { a + b })
            .collect();
        if !out.iter().any(|x| *x != 0) {
            continue;
        }
        let labels: Vec<&str> = if dim == 2 {
            vec!["x", "y"]
        } else {
            vec!["x", "y", "z"]
        };
        let op = if subtract { "−" } else { "+" };
        let terms: Vec<String> = u
            .iter()
            .zip(v.iter())
            .map(|(a, b)| format!("{} {op} {}", um(*a), um(*b)))
            .collect();
        let explanation = format!(
            "({}) {op} ({}) = ({}) = ({}).",
            u.iter().map(|x| um(*x)).collect::<Vec<_>>().join(", "),
            v.iter().map(|x| um(*x)).collect::<Vec<_>>().join(", "),
            terms.join(", "),
            out.iter().map(|x| um(*x)).collect::<Vec<_>>().join(", ")
        );
        let (title, instruction, kind) = if subtract {
            (
                "Vector subtraction",
                "Subtract v from u. Enter the components of the result.",
                "vec_sub",
            )
        } else {
            (
                "Vector addition",
                "Add the vectors. Enter the components of the result.",
                "vec_add",
            )
        };
        return InternalTask {
            task: Task {
                id: id.to_string(),
                kind: kind.into(),
                level,
                title: title.into(),
                instruction: instruction.into(),
                data: json!({ "u": u, "v": v, "op": if subtract { "sub" } else { "add" } }),
                answer_shape: shape_vector(&labels),
                fields: vec_fields(&labels),
            },
            expected: out,
            explanation,
        };
    }
}

fn arithmetic(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let which = ri(rng, 0, 3);
    let (op, a, b, value, text): (&str, i64, i64, i64, String) = match which {
        0 => {
            let a = ri(rng, 12, 29);
            let b = ri(rng, 3, 9);
            ("mul", a, b, a * b, format!("{a} × {b}"))
        }
        1 => {
            let a = ri(rng, 38, 148);
            let b = ri(rng, 17, 79);
            ("add", a, b, a + b, format!("{a} + {b}"))
        }
        2 => {
            let a = ri(rng, 72, 180);
            let b = ri(rng, 17, 59);
            let b = b.min(a - 10);
            ("sub", a, b, a - b, format!("{a} − {b}"))
        }
        _ => {
            let n = ri(rng, 11, 19);
            ("square", n, 0, n * n, format!("{n}²"))
        }
    };
    let explanation = match op {
        "mul" => format!("{a} × {b} = {value}. Split {a} into tens and ones if it helps."),
        "add" => format!("{a} + {b} = {value}."),
        "sub" => format!("{a} − {b} = {value}."),
        _ => format!("{a}² = {a} × {a} = {value}."),
    };
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "arithmetic".into(),
            level,
            title: "Quick arithmetic".into(),
            instruction: "Compute the value.".into(),
            data: json!({ "op": op, "a": a, "b": b, "text": text }),
            answer_shape: shape_scalar(),
            fields: vec!["value".into()],
        },
        expected: vec![value],
        explanation,
    }
}

fn modulo(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let m = ri(rng, 4, 9);
    let k = ri(rng, 3, 17);
    let r = ri(rng, 0, m - 1);
    let a = m * k + r;
    let explanation = format!("{a} = {m}·{k} + {r}, so {a} mod {m} = {r}.");
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "mod".into(),
            level,
            title: "Remainder".into(),
            instruction: "Compute a mod m.".into(),
            data: json!({ "a": a, "m": m }),
            answer_shape: shape_scalar(),
            fields: vec!["r".into()],
        },
        expected: vec![r],
        explanation,
    }
}

fn gcd_task(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let base = ri(rng, 2, 5) * ri(rng, 2, 4);
    let a = base * ri(rng, 2, 9);
    let b = base * ri(rng, 2, 9);
    let g = gcd_i64(a, b);
    let explanation =
        format!("gcd({a}, {b}) = {g}. Factor both numbers or use Euclid's algorithm.");
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "gcd".into(),
            level,
            title: "GCD".into(),
            instruction: "Compute the greatest common divisor.".into(),
            data: json!({ "a": a, "b": b }),
            answer_shape: shape_scalar(),
            fields: vec!["gcd".into()],
        },
        expected: vec![g],
        explanation,
    }
}

fn percent_task(rng: &mut Rng, id: &str, level: u8) -> InternalTask {
    let p = *rng.pick(&[10i64, 20, 25, 50]).unwrap();
    let n = match p {
        25 => *rng.pick(&[40i64, 60, 80, 120, 160, 200]).unwrap(),
        20 => *rng.pick(&[35i64, 45, 65, 80, 120, 150]).unwrap(),
        50 => *rng.pick(&[36i64, 54, 72, 96, 128, 150]).unwrap(),
        _ => *rng.pick(&[30i64, 50, 70, 90, 120, 150, 240]).unwrap(),
    };
    let value = p * n / 100;
    let explanation = format!("{p}% of {n} = ({p}/100)·{n} = {value}.");
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "percent".into(),
            level,
            title: "Percentage".into(),
            instruction: "Compute the percentage.".into(),
            data: json!({ "p": p, "n": n }),
            answer_shape: shape_scalar(),
            fields: vec!["value".into()],
        },
        expected: vec![value],
        explanation,
    }
}

fn products_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    match level {
        1 => {
            let pick = ri(rng, 0, 3);
            let dim = if rng.gen_bool(0.5) { 2usize } else { 3usize };
            let subtract = rng.gen_bool(0.5);
            match pick {
                0 => scalar_vec(rng, id, dim, 4, 5, 1),
                1 => dot(rng, id, dim, 5, 1),
                2 => matvec(rng, id, 2, 4, 4, 1),
                _ => vector_op(rng, id, dim, 5, subtract, 1),
            }
        }
        2 => match ri(rng, 0, 5) {
            0 | 1 => matmul(rng, id, 2, 2, 2, 4, 4, 2),
            2 => matvec(rng, id, 3, 3, 4, 2),
            3 => cross(rng, id, 5, 2),
            4 => dot(rng, id, 3, 7, 2),
            _ => {
                let dim = if rng.gen_bool(0.5) { 2 } else { 3 };
                let subtract = rng.gen_bool(0.5);
                vector_op(rng, id, dim, 6, subtract, 2)
            }
        },
        _ => match ri(rng, 0, 5) {
            0 | 1 => matmul(rng, id, 2, 3, 2, 3, 3, 3),
            2 => matmul(rng, id, 2, 2, 2, 6, 2, 3),
            3 => cross(rng, id, 6, 3),
            4 => matvec(rng, id, 3, 4, 5, 3),
            _ => {
                let dim = if rng.gen_bool(0.5) { 2 } else { 3 };
                let subtract = rng.gen_bool(0.5);
                vector_op(rng, id, dim, 7, subtract, 3)
            }
        },
    }
}

fn gauntlet_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let roll = rng.below(100) as i64;
    if roll < 42 {
        return match ri(rng, 0, 3) {
            0 => arithmetic(rng, id, level),
            1 => modulo(rng, id, level),
            2 => gcd_task(rng, id, level),
            _ => percent_task(rng, id, level),
        };
    }
    match level {
        1 => {
            let pick = ri(rng, 0, 4);
            let dim = if rng.gen_bool(0.5) { 2usize } else { 3usize };
            match pick {
                0 => dot(rng, id, dim, 5, 1),
                1 => scalar_vec(rng, id, 2, 4, 5, 1),
                2 => matvec(rng, id, 2, 4, 4, 1),
                3 => det2(rng, id, 1),
                _ => system2(rng, id, 1),
            }
        }
        2 => match ri(rng, 0, 5) {
            0 => det3(rng, id, level),
            1 => matmul(rng, id, 2, 2, 2, 4, 15, level),
            2 => matvec(rng, id, 3, 3, 4, level),
            3 => cross(rng, id, 5, level),
            4 => system2(rng, id, 2),
            _ => system3(rng, id, 2),
        },
        _ => match ri(rng, 0, 5) {
            0 => det4(rng, id, level),
            1 => matmul(rng, id, 2, 3, 2, 3, 10, level),
            2 => matvec(rng, id, 3, 4, 5, level),
            3 => dot(rng, id, 3, 8, level),
            4 => system2(rng, id, 3),
            _ => system3(rng, id, 3),
        },
    }
}

// ---------------------------------------------------------------------------
// Extended modes: trigonometry, complex numbers, quaternions, geometry, graphs
// ---------------------------------------------------------------------------

fn um(n: i64) -> String {
    if n < 0 {
        format!("−{}", -n)
    } else {
        n.to_string()
    }
}

/// `12²` or `(−9)²` for readable worked arithmetic.
fn sq_term(v: i64) -> String {
    if v < 0 {
        format!("({})²", um(v))
    } else {
        format!("{v}²")
    }
}

/// Render a sum of signed terms like `2x − 3y + 6z` or `1 − 2i + k`.
fn linear_expr(terms: &[(i64, &str)]) -> String {
    let mut out = String::new();
    for &(coef, var) in terms {
        if coef == 0 {
            continue;
        }
        let abs = coef.abs();
        let body = if var.is_empty() {
            abs.to_string()
        } else if abs == 1 {
            var.to_string()
        } else {
            format!("{abs}{var}")
        };
        if out.is_empty() {
            if coef < 0 {
                out.push('−');
            }
            out.push_str(&body);
        } else {
            out.push_str(if coef < 0 { " − " } else { " + " });
            out.push_str(&body);
        }
    }
    if out.is_empty() {
        "0".into()
    } else {
        out
    }
}

fn cx_text(re: i64, im: i64) -> String {
    linear_expr(&[(re, ""), (im, "i")])
}

/// Render a sum of integers like `−3 + 4 − 1` (for worked centroid arithmetic).
fn sum_text(vals: &[i64]) -> String {
    let mut out = String::new();
    for (i, &v) in vals.iter().enumerate() {
        if i == 0 {
            out.push_str(&um(v));
        } else if v < 0 {
            out.push_str(&format!(" − {}", -v));
        } else {
            out.push_str(&format!(" + {v}"));
        }
    }
    out
}

fn quat_text(q: [i64; 4]) -> String {
    linear_expr(&[(q[0], ""), (q[1], "i"), (q[2], "j"), (q[3], "k")])
}

fn quat_mul(a: [i64; 4], b: [i64; 4]) -> [i64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

// ---- Trigonometry ----

struct TrigCase {
    tag: &'static str,
    tier: u8,
    kind: &'static str,
    expr: &'static str,
    instruction: &'static str,
    expected: i64,
    label: &'static str,
    explanation: &'static str,
}

const TRIG_CASES: &[TrigCase] = &[
    // Tier 1
    TrigCase { tag: "pyth", tier: 1, kind: "trig_identity", expr: "sin²θ + cos²θ", instruction: "Simplify the expression.", expected: 1, label: "value", explanation: "sin²θ + cos²θ = 1 for every θ — the Pythagorean identity." },
    TrigCase { tag: "sec_tan", tier: 1, kind: "trig_identity", expr: "sec²θ − tan²θ", instruction: "Simplify the expression.", expected: 1, label: "value", explanation: "Divide sin²θ + cos²θ = 1 by cos²θ: tan²θ + 1 = sec²θ, so sec²θ − tan²θ = 1." },
    TrigCase { tag: "two_sin30", tier: 1, kind: "trig_identity", expr: "2 sin 30°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "sin 30° = 1/2, so 2 sin 30° = 1." },
    TrigCase { tag: "two_cos60", tier: 1, kind: "trig_identity", expr: "2 cos 60°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "cos 60° = 1/2, so 2 cos 60° = 1." },
    TrigCase { tag: "tan45", tier: 1, kind: "trig_identity", expr: "tan 45°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "sin 45° = cos 45° = √2/2, so tan 45° = 1." },
    TrigCase { tag: "sin90", tier: 1, kind: "trig_identity", expr: "sin 90°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "The unit-circle point at 90° is (0, 1), so sin 90° = 1." },
    TrigCase { tag: "eq_sin_half_small", tier: 1, kind: "trig_equation", expr: "sin θ = 1/2,  0° ≤ θ < 360°", instruction: "Find the smallest positive solution in degrees.", expected: 30, label: "degrees", explanation: "sin 30° = 1/2, so the smallest positive solution is θ = 30° (the other in one turn is 150°)." },
    TrigCase { tag: "eq_cos_zero_count", tier: 1, kind: "trig_equation", expr: "cos θ = 0,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 2, label: "solutions", explanation: "cos θ = 0 at θ = 90° and 270°, so there are 2 solutions." },
    TrigCase { tag: "eq_tan_one", tier: 1, kind: "trig_equation", expr: "tan θ = 1,  0° ≤ θ < 360°", instruction: "Find the smallest positive solution in degrees.", expected: 45, label: "degrees", explanation: "tan 45° = 1 because sin 45° = cos 45°. The smallest positive solution is 45°." },
    TrigCase { tag: "app_345", tier: 1, kind: "trig_application", expr: "Right triangle: opposite = 3, hypotenuse = 5", instruction: "Find 5 sin θ.", expected: 3, label: "value", explanation: "sin θ = opposite/hypotenuse = 3/5, so 5 sin θ = 3." },
    TrigCase { tag: "app_amp", tier: 1, kind: "trig_application", expr: "y = 5 sin(2x)", instruction: "Find the amplitude.", expected: 5, label: "amplitude", explanation: "For y = A sin(Bx), amplitude = |A| = 5. The factor B only changes the period." },
    TrigCase { tag: "app_period", tier: 1, kind: "trig_application", expr: "y = 4 sin(3x), x in degrees", instruction: "Find the period in degrees.", expected: 120, label: "degrees", explanation: "For x in degrees, period = 360°/B = 360°/3 = 120°." },
    // Tier 2
    TrigCase { tag: "cos2_plus", tier: 2, kind: "trig_identity", expr: "cos 2θ + 2 sin²θ", instruction: "Simplify the expression.", expected: 1, label: "value", explanation: "cos 2θ = 1 − 2 sin²θ, so cos 2θ + 2 sin²θ = 1." },
    TrigCase { tag: "cos_given_sin", tier: 2, kind: "trig_identity", expr: "sin θ = 3/5,  θ in quadrant I", instruction: "Find 5 cos θ.", expected: 4, label: "value", explanation: "cos²θ = 1 − 9/25 = 16/25; in quadrant I cos θ = 4/5, so 5 cos θ = 4." },
    TrigCase { tag: "one_minus_cos2", tier: 2, kind: "trig_identity", expr: "(1 − cos²θ) / sin²θ,  sin θ ≠ 0", instruction: "Simplify the expression.", expected: 1, label: "value", explanation: "1 − cos²θ = sin²θ, so the ratio is sin²θ/sin²θ = 1." },
    TrigCase { tag: "tan60_sq", tier: 2, kind: "trig_identity", expr: "tan²60°", instruction: "Evaluate the expression.", expected: 3, label: "value", explanation: "tan 60° = √3, so tan²60° = 3." },
    TrigCase { tag: "cot45_plus", tier: 2, kind: "trig_identity", expr: "cot 45° + tan 45°", instruction: "Evaluate the expression.", expected: 2, label: "value", explanation: "tan 45° = 1 and cot 45° = 1, so the sum is 2." },
    TrigCase { tag: "sin30_cos60", tier: 2, kind: "trig_identity", expr: "sin 30° + cos 60°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "sin 30° = 1/2 and cos 60° = 1/2, so the sum is 1." },
    TrigCase { tag: "eq_sin_neg_count", tier: 2, kind: "trig_equation", expr: "sin θ = −1/2,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 2, label: "solutions", explanation: "sin θ = −1/2 at θ = 210° and 330°, so there are 2 solutions." },
    TrigCase { tag: "eq_two_sin_small", tier: 2, kind: "trig_equation", expr: "2 sin θ = 1,  0° ≤ θ < 360°", instruction: "Find the smallest positive solution in degrees.", expected: 30, label: "degrees", explanation: "Divide by 2: sin θ = 1/2. The smallest positive solution is θ = 30°." },
    TrigCase { tag: "eq_cos_half_small", tier: 2, kind: "trig_equation", expr: "cos θ = 1/2,  0° ≤ θ < 360°", instruction: "Find the smallest positive solution in degrees.", expected: 60, label: "degrees", explanation: "cos 60° = 1/2; the solutions in one turn are 60° and 300°, so the smallest positive one is 60°." },
    TrigCase { tag: "eq_sin_zero_count", tier: 2, kind: "trig_equation", expr: "sin θ = 0,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 2, label: "solutions", explanation: "sin θ = 0 at θ = 0° and 180° inside [0°, 360°); 360° is excluded. So there are 2 solutions." },
    TrigCase { tag: "app_ferris_max", tier: 2, kind: "trig_application", expr: "Ferris wheel: radius 12 m, centre 15 m above ground", instruction: "Find the maximum height above ground in metres.", expected: 27, label: "metres", explanation: "h(t) = 15 + 12 sin(ωt) has maximum 15 + 12 = 27 m." },
    TrigCase { tag: "app_51213", tier: 2, kind: "trig_application", expr: "Right triangle: legs 5 and 12, θ opposite 12", instruction: "Find 13 sin θ.", expected: 12, label: "value", explanation: "The hypotenuse is √(5² + 12²) = 13, so sin θ = 12/13 and 13 sin θ = 12." },
    TrigCase { tag: "app_max_wave", tier: 2, kind: "trig_application", expr: "y = 3 sin(2x) + 1", instruction: "Find the maximum value of y.", expected: 4, label: "value", explanation: "sin(2x) reaches 1, so the maximum is 3·1 + 1 = 4." },
    TrigCase { tag: "app_tree_shadow", tier: 2, kind: "trig_application", expr: "A 20 m tree casts a 20 m shadow on level ground", instruction: "Find the sun’s elevation angle in degrees.", expected: 45, label: "degrees", explanation: "tan(elevation) = height/shadow = 20/20 = 1, so the elevation is 45°." },
    // Tier 3
    TrigCase { tag: "tan_cot", tier: 3, kind: "trig_identity", expr: "tan 60° · cot 60°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "cot 60° = 1/tan 60°, so tan 60° · cot 60° = 1." },
    TrigCase { tag: "sin_csc", tier: 3, kind: "trig_identity", expr: "sin 45° · csc 45°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "csc 45° = 1/sin 45°, so the product is 1." },
    TrigCase { tag: "pyth_30", tier: 3, kind: "trig_identity", expr: "sin²30° + cos²30°", instruction: "Evaluate the expression.", expected: 1, label: "value", explanation: "sin²θ + cos²θ = 1 for every θ, including 30°." },
    TrigCase { tag: "cos_given_sin_q2", tier: 3, kind: "trig_identity", expr: "sin θ = 3/5,  θ in quadrant II", instruction: "Find 5 cos θ.", expected: -4, label: "value", explanation: "cos²θ = 1 − 9/25 = 16/25; in quadrant II cosine is negative, so cos θ = −4/5 and 5 cos θ = −4." },
    TrigCase { tag: "sin_given_cos", tier: 3, kind: "trig_identity", expr: "cos θ = 4/5,  θ in quadrant I", instruction: "Find 5 sin θ.", expected: 3, label: "value", explanation: "sin²θ = 1 − 16/25 = 9/25; in quadrant I sin θ = 3/5, so 5 sin θ = 3." },
    TrigCase { tag: "eq_cos2_count", tier: 3, kind: "trig_equation", expr: "2 cos²θ − 1 = 0,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 4, label: "solutions", explanation: "2 cos²θ − 1 = cos 2θ = 0 → 2θ = 90°, 270°, 450°, 630° → θ = 45°, 135°, 225°, 315°: 4 solutions." },
    TrigCase { tag: "eq_sin2_zero_count", tier: 3, kind: "trig_equation", expr: "sin 2θ = 0,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 4, label: "solutions", explanation: "For 2θ in [0°, 720°), sin 2θ = 0 at 2θ = 0°, 180°, 360°, 540° → θ = 0°, 90°, 180°, 270°: 4 solutions." },
    TrigCase { tag: "eq_cos_neg1_small", tier: 3, kind: "trig_equation", expr: "cos θ = −1,  0° ≤ θ < 360°", instruction: "Find the smallest positive solution in degrees.", expected: 180, label: "degrees", explanation: "The leftmost point of the unit circle is (−1, 0) at θ = 180°, so the smallest positive solution is 180°." },
    TrigCase { tag: "eq_sin_two_count", tier: 3, kind: "trig_equation", expr: "sin θ = 2,  0° ≤ θ < 360°", instruction: "How many solutions are there?", expected: 0, label: "solutions", explanation: "Sine only takes values in [−1, 1]; 2 is out of range, so there are 0 solutions." },
    TrigCase { tag: "app_ferris_min", tier: 3, kind: "trig_application", expr: "Ferris wheel: radius 12 m, centre 15 m above ground", instruction: "Find the minimum height above ground in metres.", expected: 3, label: "metres", explanation: "Minimum height = centre height − radius = 15 − 12 = 3 m." },
    TrigCase { tag: "app_ladder30", tier: 3, kind: "trig_application", expr: "10 m ladder leaning at 30° to the ground", instruction: "How high up the wall does it reach, in metres?", expected: 5, label: "metres", explanation: "height = 10 · sin 30° = 10 · 1/2 = 5 m." },
    TrigCase { tag: "app_min_wave", tier: 3, kind: "trig_application", expr: "y = 3 sin(2x) + 1", instruction: "Find the minimum value of y.", expected: -2, label: "value", explanation: "sin(2x) reaches −1, so the minimum is 3·(−1) + 1 = −2." },
    TrigCase { tag: "app_ferris_big", tier: 3, kind: "trig_application", expr: "Ferris wheel: radius 15 m, centre 20 m above ground", instruction: "Find the maximum height in metres.", expected: 35, label: "metres", explanation: "Maximum height = 20 + 15 = 35 m." },
    TrigCase { tag: "app_ladder60_sq", tier: 3, kind: "trig_application", expr: "10 m ladder leaning at 60° to the ground", instruction: "If the wall height is h metres, find h².", expected: 75, label: "h²", explanation: "h = 10 sin 60° = 5√3, so h² = 100 · sin²60° = 100 · 3/4 = 75." },
];

fn trig_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let tier = level.clamp(1, 3);
    let pool: Vec<&TrigCase> = TRIG_CASES.iter().filter(|c| c.tier == tier).collect();
    let c = *rng.pick(&pool).unwrap();
    let title = match c.kind {
        "trig_identity" => "Trig identity",
        "trig_equation" => "Trig equation",
        _ => "Trig application",
    };
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: c.kind.into(),
            level,
            title: title.into(),
            instruction: c.instruction.into(),
            data: json!({ "tag": c.tag, "expr": c.expr }),
            answer_shape: shape_scalar(),
            fields: vec![c.label.to_string()],
        },
        expected: vec![c.expected],
        explanation: c.explanation.into(),
    }
}

// ---- Complex numbers ----

#[allow(clippy::needless_return)]
fn cx_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let lvl = level.clamp(1, 3);
    let kinds: &[&str] = match lvl {
        1 => &["cx_mul", "cx_div", "cx_mod"],
        2 => &["cx_mul", "cx_div", "cx_mod", "cx_pow"],
        _ => &["cx_mul", "cx_div", "cx_pow", "cx_pow", "cx_mod"],
    };
    let kind = *rng.pick(kinds).unwrap();
    match kind {
        "cx_mul" => {
            let lim = match lvl {
                1 => 3,
                2 => 4,
                _ => 6,
            };
            loop {
                let a = nz(rng, -lim, lim);
                let b = nz(rng, -lim, lim);
                let (c, d) = match rng.below(4) {
                    // Conjugate pair: (a+bi)(a−bi) = a²+b² (imaginary part 0).
                    0 => (a, -b),
                    // Swapped pair: (a+bi)(b+ai) = (a²+b²)i (real part 0).
                    1 => (b, a),
                    _ => (nz(rng, -lim, lim), nz(rng, -lim, lim)),
                };
                let re = a * c - b * d;
                let im = a * d + b * c;
                if re.abs() > 90 || im.abs() > 90 {
                    continue;
                }
                let expr = format!("({})·({})", cx_text(a, b), cx_text(c, d));
                let explanation = format!(
                    "{expr} = ({}·{} − {}·{}) + ({}·{} + {}·{})i = {}.",
                    um(a),
                    um(c),
                    um(b),
                    um(d),
                    um(a),
                    um(d),
                    um(b),
                    um(c),
                    cx_text(re, im)
                );
                return InternalTask {
                    task: Task {
                        id: id.to_string(),
                        kind: "cx_mul".into(),
                        level: lvl,
                        title: "Complex product".into(),
                        instruction: "Multiply the complex numbers.".into(),
                        data: json!({ "expr": expr, "a": a, "b": b, "c": c, "d": d }),
                        answer_shape: shape_vector(&["Re", "Im"]),
                        fields: vec_fields(&["Re", "Im"]),
                    },
                    expected: vec![re, im],
                    explanation,
                };
            }
        }
        "cx_div" => {
            let dlim = match lvl {
                1 => 2,
                2 => 3,
                _ => 5,
            };
            let qlim = match lvl {
                1 => 3,
                2 => 4,
                _ => 6,
            };
            loop {
                let c = nz(rng, -dlim, dlim);
                let d = nz(rng, -dlim, dlim);
                let (mut p, mut q) = (nz(rng, -qlim, qlim), nz(rng, -qlim, qlim));
                match rng.below(4) {
                    // Zero real or imaginary quotient component while keeping
                    // every displayed integer nonzero.
                    0 => p = 0,
                    1 => q = 0,
                    _ => {}
                }
                let a = c * p - d * q;
                let b = c * q + d * p;
                if a == 0 && b == 0 {
                    continue;
                }
                if a.abs() > 90 || b.abs() > 90 {
                    continue;
                }
                let norm = c * c + d * d;
                let expr = format!("({}) ÷ ({})", cx_text(a, b), cx_text(c, d));
                let explanation = format!(
                    "Multiply numerator and denominator by the conjugate {}: the denominator becomes |{}|² = {}; the numerator becomes {}; dividing gives {}.",
                    cx_text(c, -d), cx_text(c, d), norm, cx_text(p * norm, q * norm), cx_text(p, q)
                );
                return InternalTask {
                    task: Task {
                        id: id.to_string(),
                        kind: "cx_div".into(),
                        level: lvl,
                        title: "Complex quotient".into(),
                        instruction: "Divide the complex numbers.".into(),
                        data: json!({ "expr": expr, "a": a, "b": b, "c": c, "d": d }),
                        answer_shape: shape_vector(&["Re", "Im"]),
                        fields: vec_fields(&["Re", "Im"]),
                    },
                    expected: vec![p, q],
                    explanation,
                };
            }
        }
        "cx_mod" => {
            let triples: &[(i64, i64, i64)] = match lvl {
                1 => &[(3, 4, 5), (6, 8, 10)],
                2 => &[(3, 4, 5), (6, 8, 10), (5, 12, 13), (9, 12, 15)],
                _ => &[
                    (5, 12, 13),
                    (8, 15, 17),
                    (12, 16, 20),
                    (7, 24, 25),
                    (9, 12, 15),
                ],
            };
            let (mut x, mut y, r) = *rng.pick(triples).unwrap();
            if rng.gen_bool(0.5) {
                std::mem::swap(&mut x, &mut y);
            }
            if rng.gen_bool(0.5) {
                x = -x;
            }
            if rng.gen_bool(0.5) {
                y = -y;
            }
            let expr = format!("|{}|", cx_text(x, y));
            let explanation = format!(
                "|{}| = √({}² + {}²) = √{} = {r}.",
                cx_text(x, y),
                um(x),
                um(y),
                x * x + y * y
            );
            return InternalTask {
                task: Task {
                    id: id.to_string(),
                    kind: "cx_mod".into(),
                    level: lvl,
                    title: "Complex modulus".into(),
                    instruction: "Find the modulus |z|.".into(),
                    data: json!({ "expr": expr, "x": x, "y": y }),
                    answer_shape: shape_scalar(),
                    fields: vec!["|z|".into()],
                },
                expected: vec![r],
                explanation,
            };
        }
        _ => {
            let use_i = lvl == 1 || (lvl == 2 && rng.gen_bool(0.45));
            if use_i {
                let n = ri(rng, 5, if lvl >= 2 { 60 } else { 40 });
                let (re, im, cyc) = match n.rem_euclid(4) {
                    0 => (1, 0, "1"),
                    1 => (0, 1, "i"),
                    2 => (-1, 0, "−1"),
                    _ => (0, -1, "−i"),
                };
                let expr = format!("i^{n}");
                let explanation = format!(
                    "The powers of i cycle with period 4: i¹ = i, i² = −1, i³ = −i, i⁴ = 1. Since {n} mod 4 = {}, i^{n} = {cyc}.",
                    n.rem_euclid(4)
                );
                InternalTask {
                    task: Task {
                        id: id.to_string(),
                        kind: "cx_pow".into(),
                        level: lvl,
                        title: "Complex powers".into(),
                        instruction: "Evaluate the power of i.".into(),
                        data: json!({ "expr": expr, "tag": "i_pow", "n": n }),
                        answer_shape: shape_vector(&["Re", "Im"]),
                        fields: vec_fields(&["Re", "Im"]),
                    },
                    expected: vec![re, im],
                    explanation,
                }
            } else {
                let lim = if lvl >= 3 { 5 } else { 3 };
                loop {
                    let a = nz(rng, -lim, lim);
                    let mut b = nz(rng, -lim, lim);
                    // Sometimes pick |b| = |a| so the real part cancels to 0.
                    if rng.gen_bool(0.3) {
                        b = if rng.gen_bool(0.5) { a } else { -a };
                    }
                    let re = a * a - b * b;
                    let im = 2 * a * b;
                    if re.abs() > 90 || im.abs() > 90 {
                        continue;
                    }
                    let expr = format!("({})²", cx_text(a, b));
                    let explanation = format!(
                        "{expr} = ({}² − {}²) + 2·{}·{}·i = {}.",
                        um(a),
                        um(b),
                        um(a),
                        um(b),
                        cx_text(re, im)
                    );
                    return InternalTask {
                        task: Task {
                            id: id.to_string(),
                            kind: "cx_pow".into(),
                            level: lvl,
                            title: "Complex powers".into(),
                            instruction: "Square the complex number.".into(),
                            data: json!({ "expr": expr, "tag": "square", "a": a, "b": b }),
                            answer_shape: shape_vector(&["Re", "Im"]),
                            fields: vec_fields(&["Re", "Im"]),
                        },
                        expected: vec![re, im],
                        explanation,
                    };
                }
            }
        }
    }
}

// ---- Quaternions ----

const QUAT_ROT_CASES: &[(&str, &str, [i64; 3])] = &[
    ("q = cos 45° + k sin 45°,  v = i", "A unit quaternion cos(θ/2) + u sin(θ/2) rotates by θ about axis u (right-hand rule). Here θ = 90° about k, which sends i → j.", [0, 1, 0]),
    ("q = cos 45° + k sin 45°,  v = j", "Here θ = 90° about k. Rotating the y-axis by +90° about z sends j → −i.", [-1, 0, 0]),
    ("q = cos 90° + k sin 90°,  v = i", "cos 90° = 0 and sin 90° = 1, so q = k. Conjugating i by k gives a 180° turn about k: i → −i.", [-1, 0, 0]),
    ("q = cos 45° + i sin 45°,  v = j", "Here θ = 90° about i. The right-hand rule around the x-axis sends j → k.", [0, 0, 1]),
    ("q = cos 45° + i sin 45°,  v = k", "Here θ = 90° about i. Rotating the z-axis by +90° about x sends k → −j.", [0, -1, 0]),
    ("q = cos 45° + j sin 45°,  v = i", "Here θ = 90° about j. Rotating the x-axis by +90° about y sends i → −k.", [0, 0, -1]),
    ("q = cos 45° + j sin 45°,  v = k", "Here θ = 90° about j. Rotating the z-axis by +90° about y sends k → i.", [1, 0, 0]),
    ("q = ½ + ½(i + j + k),  v = i", "This unit quaternion is a 120° rotation about (1, 1, 1). That rotation cycles the axes: i → j → k. (q and −q give the same rotation.)", [0, 1, 0]),
];

fn rand_quat(rng: &mut Rng, lim: i64) -> [i64; 4] {
    [
        nz(rng, -lim, lim),
        nz(rng, -lim, lim),
        nz(rng, -lim, lim),
        nz(rng, -lim, lim),
    ]
}

fn quat_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let lvl = level.clamp(1, 3);
    let roll = ri(rng, 0, 99);
    if roll < 30 {
        // Add or subtract two quaternions. Cancel some components to 0 on
        // purpose (rᵢ = ∓qᵢ) while keeping every displayed component nonzero.
        let lim = if lvl >= 3 { 6 } else { 5 };
        let sub = rng.gen_bool(0.5);
        let (q, r): ([i64; 4], [i64; 4]) = loop {
            let q = rand_quat(rng, lim);
            let mut r = [0i64; 4];
            for i in 0..4 {
                if rng.gen_bool(0.45) {
                    r[i] = if sub { q[i] } else { -q[i] };
                } else {
                    r[i] = nz(rng, -lim, lim);
                    if sub && r[i] == q[i] {
                        r[i] = if r[i] == lim { -lim } else { r[i] + 1 };
                    }
                    if !sub && r[i] == -q[i] {
                        r[i] = if r[i] == lim { -lim } else { r[i] + 1 };
                    }
                }
            }
            let out: Vec<i64> = q
                .iter()
                .zip(r.iter())
                .map(|(a, b)| if sub { a - b } else { a + b })
                .collect();
            if out.iter().any(|x| *x != 0) && r.iter().all(|x| *x != 0) {
                break (q, r);
            }
        };
        let expected: Vec<i64> = q
            .iter()
            .zip(r.iter())
            .map(|(a, b)| if sub { a - b } else { a + b })
            .collect();
        let expr = format!("q = {},   r = {}", quat_text(q), quat_text(r));
        let instruction = if sub {
            "Compute q − r."
        } else {
            "Compute q + r."
        };
        let explanation = format!(
            "{} matching basis components: q {} r = {}.",
            if sub { "Subtract" } else { "Add" },
            if sub { "−" } else { "+" },
            quat_text([expected[0], expected[1], expected[2], expected[3]])
        );
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "quat_add".into(),
                level: lvl,
                title: "Quaternion sum".into(),
                instruction: instruction.into(),
                data: json!({ "op": if sub { "sub" } else { "add" }, "q": q, "r": r, "expr": expr }),
                answer_shape: shape_vector(&["1", "i", "j", "k"]),
                fields: vec_fields(&["1", "i", "j", "k"]),
            },
            expected,
            explanation,
        }
    } else if roll < 82 {
        // Hamilton product.
        let lim = match lvl {
            1 => 2,
            2 => 3,
            _ => 4,
        };
        let q = rand_quat(rng, lim);
        let r = rand_quat(rng, lim);
        let p = quat_mul(q, r);
        let expr = format!("q = {},   r = {}", quat_text(q), quat_text(r));
        let explanation = format!(
            "Use i² = j² = k² = ijk = −1 and collect like basis terms: ({})·({}) = {}.",
            quat_text(q),
            quat_text(r),
            quat_text(p)
        );
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "quat_mul".into(),
                level: lvl,
                title: "Quaternion product".into(),
                instruction: "Compute the Hamilton product q·r.".into(),
                data: json!({ "op": "mul", "q": q, "r": r, "expr": expr }),
                answer_shape: shape_vector(&["1", "i", "j", "k"]),
                fields: vec_fields(&["1", "i", "j", "k"]),
            },
            expected: p.to_vec(),
            explanation,
        }
    } else {
        // Rotation action q v q*.
        let count = if lvl == 1 { 7 } else { QUAT_ROT_CASES.len() };
        let idx = ri(rng, 0, count as i64 - 1) as usize;
        let (expr, hint, ans) = QUAT_ROT_CASES[idx];
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "quat_rot".into(),
                level: lvl,
                title: "Quaternion rotation".into(),
                instruction: "Where does v land under q v q*?".into(),
                data: json!({ "expr": expr, "index": idx }),
                answer_shape: shape_vector(&["x", "y", "z"]),
                fields: vec_fields(&["x", "y", "z"]),
            },
            expected: ans.to_vec(),
            explanation: format!(
                "{hint} So q v q* = ({}, {}, {}).",
                um(ans[0]),
                um(ans[1]),
                um(ans[2])
            ),
        }
    }
}

// ---- Geometry ----

fn geo_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let lvl = level.clamp(1, 3);
    let pool: &[&str] = match lvl {
        1 => &[
            "section", "centroid", "distance", "right", "circle", "right",
        ],
        2 => &[
            "section", "centroid", "distance", "right", "circle", "ellipse", "plane",
        ],
        _ => &[
            "section", "distance", "right", "circle", "ellipse", "plane", "plane", "centroid",
        ],
    };
    match *rng.pick(pool).unwrap() {
        "section" => geo_section(rng, lvl, id),
        "centroid" => geo_centroid(rng, lvl, id),
        "distance" => geo_distance(rng, lvl, id),
        "right" => geo_right(rng, lvl, id),
        "circle" => geo_circle(rng, lvl, id),
        "ellipse" => geo_ellipse(rng, lvl, id),
        _ => geo_plane(rng, lvl, id),
    }
}

fn geo_section(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let ratios: &[(i64, i64)] = match level {
        1 => &[(1, 1), (1, 2), (2, 1)],
        2 => &[(1, 1), (1, 2), (2, 1), (1, 3), (3, 1), (2, 3)],
        _ => &[(1, 2), (2, 1), (2, 3), (3, 2), (1, 4), (4, 1), (3, 4)],
    };
    let (m, n) = *rng.pick(ratios).unwrap();
    let (px, py) = (nz(rng, -4, 4), nz(rng, -4, 4));
    let dlim = if m.max(n) >= 3 { 2 } else { 3 };
    let (dx, dy) = loop {
        let cand = (nz(rng, -dlim, dlim), nz(rng, -dlim, dlim));
        if cand.0 != 0 || cand.1 != 0 {
            break cand;
        }
    };
    let (ax, ay) = (px - m * dx, py - m * dy);
    let (bx, by) = (px + n * dx, py + n * dy);
    let expr = format!(
        "A = ({}, {}),  B = ({}, {}),  AP : PB = {} : {}",
        um(ax),
        um(ay),
        um(bx),
        um(by),
        m,
        n
    );
    let explanation = format!(
        "Section formula: P = (n·A + m·B)/(m+n). With n = {n}, m = {m}: P = ({n}·({}, {}) + {m}·({}, {})) / {} = ({}, {}).",
        um(ax), um(ay), um(bx), um(by), m + n, um(px), um(py)
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "geo_section".into(),
            level,
            title: "Divide a segment".into(),
            instruction: "Find the coordinates of P that divides AB internally in the given ratio."
                .into(),
            data: json!({ "expr": expr, "ax": ax, "ay": ay, "bx": bx, "by": by, "m": m, "n": n }),
            answer_shape: shape_vector(&["x", "y"]),
            fields: vec_fields(&["x", "y"]),
        },
        expected: vec![px, py],
        explanation,
    }
}

fn geo_centroid(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let (gx, gy) = (ri(rng, -4, 4), ri(rng, -4, 4));
    let (ax, ay, bx, by, cx, cy) = loop {
        let (px, py) = (ri(rng, -4, 4), ri(rng, -4, 4));
        let (qx, qy) = (ri(rng, -4, 4), ri(rng, -4, 4));
        if (px == 0 && py == 0) || (qx == 0 && qy == 0) {
            continue;
        }
        if px * qy - py * qx == 0 {
            continue;
        }
        let (ax, ay) = (gx + px, gy + py);
        let (bx, by) = (gx + qx, gy + qy);
        let (cx, cy) = (gx - px - qx, gy - py - qy);
        if (ax, ay) == (bx, by) || (ax, ay) == (cx, cy) || (bx, by) == (cx, cy) {
            continue;
        }
        break (ax, ay, bx, by, cx, cy);
    };
    let expr = format!(
        "A = ({}, {}),  B = ({}, {}),  C = ({}, {})",
        um(ax),
        um(ay),
        um(bx),
        um(by),
        um(cx),
        um(cy)
    );
    let explanation = format!(
        "G = ((x_A + x_B + x_C)/3, (y_A + y_B + y_C)/3) = (({})/3, ({})/3) = ({}, {}).",
        sum_text(&[ax, bx, cx]),
        sum_text(&[ay, by, cy]),
        um(gx),
        um(gy)
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "geo_centroid".into(),
            level,
            title: "Triangle centroid".into(),
            instruction: "Find the centroid G of triangle ABC.".into(),
            data: json!({ "expr": expr, "a": [ax, ay], "b": [bx, by], "c": [cx, cy] }),
            answer_shape: shape_vector(&["x", "y"]),
            fields: vec_fields(&["x", "y"]),
        },
        expected: vec![gx, gy],
        explanation,
    }
}

fn geo_distance(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let triples: &[(i64, i64, i64)] = match level {
        1 => &[(3, 4, 5), (6, 8, 10)],
        2 => &[(3, 4, 5), (6, 8, 10), (5, 12, 13), (9, 12, 15)],
        _ => &[
            (6, 8, 10),
            (5, 12, 13),
            (8, 15, 17),
            (12, 16, 20),
            (7, 24, 25),
        ],
    };
    let (mut dx, mut dy, h) = *rng.pick(triples).unwrap();
    if rng.gen_bool(0.5) {
        std::mem::swap(&mut dx, &mut dy);
    }
    if rng.gen_bool(0.5) {
        dx = -dx;
    }
    if rng.gen_bool(0.5) {
        dy = -dy;
    }
    let (ax, ay) = (ri(rng, -5, 5), ri(rng, -5, 5));
    let (bx, by) = (ax + dx, ay + dy);
    let expr = format!(
        "A = ({}, {}),  B = ({}, {})",
        um(ax),
        um(ay),
        um(bx),
        um(by)
    );
    let explanation = format!(
        "Δx = {}, Δy = {};  AB = √(Δx² + Δy²) = √({} + {}) = √{} = {h}.",
        um(dx),
        um(dy),
        sq_term(dx),
        sq_term(dy),
        dx * dx + dy * dy
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "geo_distance".into(),
            level,
            title: "Distance between points".into(),
            instruction: "Find the distance AB.".into(),
            data: json!({ "expr": expr, "ax": ax, "ay": ay, "bx": bx, "by": by, "dx": dx, "dy": dy }),
            answer_shape: shape_scalar(),
            fields: vec!["AB".into()],
        },
        expected: vec![h],
        explanation,
    }
}

fn geo_right(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let triples: &[(i64, i64, i64)] = match level {
        1 => &[(6, 8, 10), (12, 16, 20), (10, 24, 26), (18, 24, 30)],
        2 => &[
            (6, 8, 10),
            (12, 16, 20),
            (10, 24, 26),
            (16, 30, 34),
            (18, 24, 30),
            (14, 48, 50),
        ],
        _ => &[
            (12, 16, 20),
            (16, 30, 34),
            (20, 48, 52),
            (24, 32, 40),
            (32, 60, 68),
            (14, 48, 50),
            (40, 42, 58),
        ],
    };
    let (mut a, mut b, c) = *rng.pick(triples).unwrap();
    if rng.gen_bool(0.5) {
        std::mem::swap(&mut a, &mut b);
    }
    let ask = ri(rng, 0, 2);
    let expr = format!("Right triangle with legs {} and {}", um(a), um(b));
    match ask {
        0 => {
            let r = (a + b - c) / 2;
            let explanation = format!(
                "Hypotenuse c = √({}² + {}²) = {c}. For a right triangle r = (a + b − c)/2 = ({} + {} − {c})/2 = {r}.",
                um(a), um(b), um(a), um(b)
            );
            InternalTask {
                task: Task {
                    id: id.to_string(),
                    kind: "geo_inradius".into(),
                    level,
                    title: "Right-triangle inradius".into(),
                    instruction: "Find the inradius r.".into(),
                    data: json!({ "expr": expr, "leg_a": a, "leg_b": b, "hyp": c, "ask": "inradius" }),
                    answer_shape: shape_scalar(),
                    fields: vec!["r".into()],
                },
                expected: vec![r],
                explanation,
            }
        }
        1 => {
            let rr = c / 2;
            let explanation = format!(
                "Hypotenuse c = √({}² + {}²) = {c}. The circumcentre of a right triangle is the midpoint of the hypotenuse, so R = c/2 = {rr}.",
                um(a), um(b)
            );
            InternalTask {
                task: Task {
                    id: id.to_string(),
                    kind: "geo_circumradius".into(),
                    level,
                    title: "Right-triangle circumradius".into(),
                    instruction: "Find the circumradius R.".into(),
                    data: json!({ "expr": expr, "leg_a": a, "leg_b": b, "hyp": c, "ask": "circumradius" }),
                    answer_shape: shape_scalar(),
                    fields: vec!["R".into()],
                },
                expected: vec![rr],
                explanation,
            }
        }
        _ => {
            let area = a * b / 2;
            let explanation = format!("Area = ½ · leg · leg = ½ · {} · {} = {area}.", um(a), um(b));
            InternalTask {
                task: Task {
                    id: id.to_string(),
                    kind: "geo_area".into(),
                    level,
                    title: "Triangle area".into(),
                    instruction: "Find the area of the right triangle.".into(),
                    data: json!({ "expr": expr, "leg_a": a, "leg_b": b, "hyp": c, "ask": "area" }),
                    answer_shape: shape_scalar(),
                    fields: vec!["Area".into()],
                },
                expected: vec![area],
                explanation,
            }
        }
    }
}

fn shift_sq(var: &str, c: i64) -> String {
    if c == 0 {
        format!("{var}²")
    } else if c > 0 {
        format!("({var} − {c})²")
    } else {
        format!("({var} + {})²", -c)
    }
}

fn geo_circle(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let (h, k) = (nz(rng, -5, 5), nz(rng, -5, 5));
    let r = ri(rng, 1, if level >= 3 { 8 } else { 6 });
    let d = -2 * h;
    let e = -2 * k;
    let f = h * h + k * k - r * r;
    let expr = format!(
        "{} = 0",
        linear_expr(&[(1, "x²"), (1, "y²"), (d, "x"), (e, "y"), (f, "")])
    );
    let completed = format!("{} + {} = {}²", shift_sq("x", h), shift_sq("y", k), um(r));
    let ask_center = rng.gen_bool(0.5);
    if ask_center {
        let explanation = format!(
            "Complete the square: {completed}. The centre is ({}, {}).",
            um(h),
            um(k)
        );
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "geo_circle_center".into(),
                level,
                title: "Circle centre".into(),
                instruction: "Find the centre of the circle.".into(),
                data: json!({ "expr": expr, "h": h, "k": k, "r": r, "ask": "center" }),
                answer_shape: shape_vector(&["h", "k"]),
                fields: vec_fields(&["h", "k"]),
            },
            expected: vec![h, k],
            explanation,
        }
    } else {
        let explanation = format!("Complete the square: {completed}. The radius is {}.", um(r));
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "geo_circle_radius".into(),
                level,
                title: "Circle radius".into(),
                instruction: "Find the radius of the circle.".into(),
                data: json!({ "expr": expr, "h": h, "k": k, "r": r, "ask": "radius" }),
                answer_shape: shape_scalar(),
                fields: vec!["r".into()],
            },
            expected: vec![r],
            explanation,
        }
    }
}

fn geo_ellipse(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let options: &[(i64, i64, i64)] = match level {
        1 => &[(25, 16, 3), (25, 9, 4), (100, 64, 6), (100, 36, 8)],
        2 => &[
            (25, 16, 3),
            (100, 64, 6),
            (169, 144, 5),
            (169, 25, 12),
            (225, 144, 9),
            (225, 81, 12),
        ],
        _ => &[
            (169, 144, 5),
            (169, 25, 12),
            (289, 225, 8),
            (289, 64, 15),
            (625, 576, 7),
            (625, 400, 15),
            (625, 225, 20),
        ],
    };
    let (a2, b2, c) = *rng.pick(options).unwrap();
    let expr = format!("x²/{a2} + y²/{b2} = 1");
    let explanation = format!(
        "For x²/A + y²/B = 1 with A > B, c² = A − B = {a2} − {b2} = {}. So c = {c} and the foci are (±{c}, 0).",
        a2 - b2
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "geo_ellipse_focus".into(),
            level,
            title: "Ellipse focal distance".into(),
            instruction: "Find the focal distance c (foci at (±c, 0)).".into(),
            data: json!({ "expr": expr, "a2": a2, "b2": b2, "c": c }),
            answer_shape: shape_scalar(),
            fields: vec!["c".into()],
        },
        expected: vec![c],
        explanation,
    }
}

fn geo_plane(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let normals: &[(i64, i64, i64, i64)] = match level {
        1 => &[(2, -3, 6, 7), (1, 2, 2, 3), (2, -1, 2, 3)],
        2 => &[
            (2, -3, 6, 7),
            (1, 2, 2, 3),
            (2, -1, 2, 3),
            (3, 4, 0, 5),
            (1, 4, 8, 9),
        ],
        _ => &[
            (2, -3, 6, 7),
            (3, 4, 0, 5),
            (1, 4, 8, 9),
            (2, 6, 9, 11),
            (4, 4, 7, 9),
        ],
    };
    let (a, b, c, norm) = *rng.pick(normals).unwrap();
    let k = loop {
        let v = ri(rng, -4, 4);
        if v != 0 {
            break v;
        }
    };
    let d = k * norm;
    let expr = format!(
        "{} = {}",
        linear_expr(&[(a, "x"), (b, "y"), (c, "z")]),
        um(d)
    );
    let explanation = format!(
        "√({}² + {}² + {}²) = {norm}; distance = |d|/norm = {}/{} = {}.",
        um(a),
        um(b),
        um(c),
        um(d.abs()),
        norm,
        k.abs()
    );
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "geo_plane_dist".into(),
            level,
            title: "Distance to a plane".into(),
            instruction: "Find the distance from the origin to the plane.".into(),
            data: json!({ "expr": expr, "a": a, "b": b, "c": c, "d": d, "norm": norm }),
            answer_shape: shape_scalar(),
            fields: vec!["distance".into()],
        },
        expected: vec![k.abs()],
        explanation,
    }
}

// ---- Planar graphs & Euler's formula ----

fn graph_task(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let lvl = level.clamp(1, 3);
    let pool: &[&str] = match lvl {
        1 => &["euler", "tree", "platonic", "euler"],
        2 => &["euler", "platonic", "tree", "euler", "platonic"],
        _ => &["euler", "platonic", "tree", "euler", "platonic", "tree"],
    };
    match *rng.pick(pool).unwrap() {
        "euler" => graph_euler(rng, lvl, id),
        "platonic" => graph_platonic(rng, lvl, id),
        _ => graph_tree(rng, lvl, id),
    }
}

fn graph_euler(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let ask = ri(rng, 0, 2);
    let (v, e, f, expr, instruction, expected, field, explanation) = if ask == 0 {
        let v = ri(rng, 5, 8 + 2 * level as i64);
        let e = ri(rng, v, 3 * v - 6);
        let f = e - v + 2;
        (
            v,
            e,
            f,
            format!("Connected planar graph: V = {v}, E = {e}"),
            "How many faces F (including the outer face) are there?".to_string(),
            f,
            "F",
            format!("Euler's formula: V − E + F = 2 → F = E − V + 2 = {e} − {v} + 2 = {f}."),
        )
    } else if ask == 1 {
        let v = ri(rng, 5, 8 + 2 * level as i64);
        let f = ri(rng, 2, (2 * v - 4).max(2));
        let e = v + f - 2;
        (
            v,
            e,
            f,
            format!("Connected planar graph: V = {v}, F = {f}"),
            "How many edges E are there?".to_string(),
            e,
            "E",
            format!("Euler's formula: V − E + F = 2 → E = V + F − 2 = {v} + {f} − 2 = {e}."),
        )
    } else {
        let f = ri(rng, 2, 10);
        let e = ri(rng, f + 2, f + 12);
        let v = e - f + 2;
        (
            v,
            e,
            f,
            format!("Connected planar graph: E = {e}, F = {f}"),
            "How many vertices V are there?".to_string(),
            v,
            "V",
            format!("Euler's formula: V − E + F = 2 → V = E − F + 2 = {e} − {f} + 2 = {v}."),
        )
    };
    let ask_name = ["faces", "edges", "vertices"][ask as usize];
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "graph_euler".into(),
            level,
            title: "Euler's formula".into(),
            instruction,
            data: json!({ "expr": expr, "ask": ask_name, "v": v, "e": e, "f": f }),
            answer_shape: shape_scalar(),
            fields: vec![field.into()],
        },
        expected: vec![expected],
        explanation,
    }
}

fn graph_platonic(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    const SOLIDS: &[(&str, i64, i64, i64)] = &[
        ("tetrahedron", 4, 6, 4),
        ("cube", 8, 12, 6),
        ("octahedron", 6, 12, 8),
        ("dodecahedron", 20, 30, 12),
        ("icosahedron", 12, 30, 20),
    ];
    let count = match level {
        1 => 3,
        2 => 4,
        _ => 5,
    };
    let (name, v, e, f) = SOLIDS[ri(rng, 0, count - 1) as usize];
    let ask = ri(rng, 0, 2);
    let (expr, instruction, expected, field) = match ask {
        0 => (
            format!("A {name} has V = {v} vertices and E = {e} edges."),
            "How many faces F does it have?".to_string(),
            f,
            "F",
        ),
        1 => (
            format!("A {name} has V = {v} vertices and F = {f} faces."),
            "How many edges E does it have?".to_string(),
            e,
            "E",
        ),
        _ => (
            format!("A {name} has E = {e} edges and F = {f} faces."),
            "How many vertices V does it have?".to_string(),
            v,
            "V",
        ),
    };
    let explanation = format!(
        "Every Platonic solid is a connected planar graph, so V − E + F = 2. For a {name}: V = {v}, E = {e}, F = {f}; check: {v} − {e} + {f} = 2."
    );
    let ask_name = ["faces", "edges", "vertices"][ask as usize];
    InternalTask {
        task: Task {
            id: id.to_string(),
            kind: "graph_platonic".into(),
            level,
            title: "Platonic solids".into(),
            instruction,
            data: json!({ "expr": expr, "solid": name, "ask": ask_name, "v": v, "e": e, "f": f }),
            answer_shape: shape_scalar(),
            fields: vec![field.into()],
        },
        expected: vec![expected],
        explanation,
    }
}

fn graph_tree(rng: &mut Rng, level: u8, id: &str) -> InternalTask {
    let roll = if level >= 3 {
        ri(rng, 0, 2)
    } else {
        ri(rng, 0, 1)
    };
    if roll == 0 {
        let v = ri(rng, 5, 14 + 2 * level as i64);
        let e = v - 1;
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "graph_tree".into(),
                level,
                title: "Tree".into(),
                instruction: "How many edges E does the tree have?".into(),
                data: json!({ "expr": format!("A tree has V = {v} vertices."), "ask": "tree_edges", "v": v, "e": e }),
                answer_shape: shape_scalar(),
                fields: vec!["E".into()],
            },
            expected: vec![e],
            explanation: format!("A tree is connected and has no cycles, so E = V − 1 = {v} − 1 = {e}. It has F = 1 face: V − E + F = {v} − {e} + 1 = 2."),
        }
    } else if roll == 1 {
        let e = ri(rng, 4, 12 + 2 * level as i64);
        let v = e + 1;
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "graph_tree".into(),
                level,
                title: "Tree".into(),
                instruction: "How many vertices V does the tree have?".into(),
                data: json!({ "expr": format!("A tree has E = {e} edges."), "ask": "tree_vertices", "v": v, "e": e }),
                answer_shape: shape_scalar(),
                fields: vec!["V".into()],
            },
            expected: vec![v],
            explanation: format!("A tree on V vertices has V − 1 edges, so V = E + 1 = {e} + 1 = {v}. It has F = 1 face, and V − E + F = 2 checks."),
        }
    } else {
        let v = ri(rng, 4, 12);
        let e = 3 * v - 6;
        InternalTask {
            task: Task {
                id: id.to_string(),
                kind: "graph_tree".into(),
                level,
                title: "Planar triangulation".into(),
                instruction: "How many edges E does the triangulation have?".into(),
                data: json!({ "expr": format!("A triangulation is a connected planar graph where every face (including the outer face) is a triangle: V = {v} vertices."), "ask": "triangulation", "v": v, "e": e }),
                answer_shape: shape_scalar(),
                fields: vec!["E".into()],
            },
            expected: vec![e],
            explanation: format!("Each triangular face has 3 sides and each edge is shared by 2 faces, so 3F = 2E. With V − E + F = 2 this gives E = 3V − 6 = 3·{v} − 6 = {e}."),
        }
    }
}

fn generate_task(mode: &str, level: u8, id: &str, rng: &mut Rng) -> InternalTask {
    let lvl = level.clamp(1, 3);
    match mode {
        "gauss" => {
            if lvl == 1 {
                system2(rng, id, 1)
            } else {
                system3(rng, id, lvl)
            }
        }
        "det" => match lvl {
            1 => det2(rng, id, 1),
            2 => det3(rng, id, 2),
            _ => det4(rng, id, 3),
        },
        "products" => products_task(rng, lvl, id),
        "gauntlet" => gauntlet_task(rng, lvl, id),
        "trig" => trig_task(rng, lvl, id),
        "complex" => cx_task(rng, lvl, id),
        "quaternion" => quat_task(rng, lvl, id),
        "geometry" => geo_task(rng, lvl, id),
        "graphs" => graph_task(rng, lvl, id),
        _ => system2(rng, id, 1),
    }
}

// ---------------------------------------------------------------------------
// Grading & summaries
// ---------------------------------------------------------------------------

pub fn grade_expected(expected: &[i64], answers: &[String]) -> bool {
    if expected.len() != answers.len() {
        return false;
    }
    expected.iter().zip(answers.iter()).all(|(e, a)| {
        // Empty answer fields assume value 0.
        let parsed = if a.trim().is_empty() {
            Some(0.0)
        } else {
            parse_number(a)
        };
        parsed
            .map(|v| (v - *e as f64).abs() <= 1e-6)
            .unwrap_or(false)
    })
}

fn ratio_text(num: i64, den: i64) -> String {
    if den == 0 {
        return "?".into();
    }
    let (mut n, mut d) = if den < 0 { (-num, -den) } else { (num, den) };
    let g = gcd_i64(n, d);
    if g > 1 {
        n /= g;
        d /= g;
    }
    if d == 1 {
        format!("{n}")
    } else {
        format!("{n}/{d}")
    }
}

/// A short, specific method hint shown when the learner misses a task. The
/// task stays active so they can immediately apply the hint and retry.
pub fn quick_hint(task: &Task) -> String {
    let d = &task.data;
    let mat = |key: &str| -> Vec<Vec<i64>> {
        d.get(key)
            .and_then(|v| v.as_array())
            .map(|rows| {
                rows.iter()
                    .map(|row| {
                        row.as_array()
                            .map(|r| r.iter().filter_map(|x| x.as_i64()).collect())
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    match task.kind.as_str() {
        "system2" => {
            let m = mat("matrix");
            if m.len() == 2 && m[0].len() == 2 && m[1].len() == 2 {
                let (a, b, c, dd) = (m[0][0], m[0][1], m[1][0], m[1][1]);
                if c == 0 && a != 0 {
                    let r1 = d.get("rhs").and_then(|r| r.get(0)).and_then(|x| x.as_i64()).unwrap_or(0);
                    let r2 = d.get("rhs").and_then(|r| r.get(1)).and_then(|x| x.as_i64()).unwrap_or(0);
                    let _ = (b, r1);
                    format!("R₂ already has no x-term: solve {dd}y = {r2} for y first, then plug y back into R₁ to get x.")
                } else if a != 0 {
                    format!(
                        "Clear x first: R₂ ← R₂ − ({})R₁ removes x from the second equation, giving a single equation in y. Then back-substitute into R₁.",
                        ratio_text(c, a)
                    )
                } else if c != 0 {
                    "R₁ has no x-term: swap the rows (or use R₂ to eliminate x from R₁), then solve for y and back-substitute.".into()
                } else {
                    format!("x is already eliminated: solve {}y = {} for y, then plug y back into the first equation.", b, d.get("rhs").and_then(|r| r.get(0)).and_then(|x| x.as_i64()).unwrap_or(0))
                }
            } else {
                "Eliminate one variable using row operations, then back-substitute.".into()
            }
        }
        "system3" => {
            let m = mat("matrix");
            if m.len() == 3 && m[0].len() == 3 && m[1].len() == 3 && m[2].len() == 3 {
                let a = m[0][0];
                if a != 0 {
                    let mut steps = Vec::new();
                    if m[1][0] != 0 {
                        steps.push(format!("R₂ ← R₂ − ({})R₁", ratio_text(m[1][0], a)));
                    }
                    if m[2][0] != 0 {
                        steps.push(format!("R₃ ← R₃ − ({})R₁", ratio_text(m[2][0], a)));
                    }
                    if steps.is_empty() {
                        "R₂ and R₃ already have no x-term — reduce the remaining 2×2 system in y and z, then back-substitute for x.".into()
                    } else {
                        format!(
                            "Clear x with R₁: {}. That leaves a 2×2 system in y and z — solve it, then back-substitute for x.",
                            steps.join(" and ")
                        )
                    }
                } else {
                    "R₁ starts with 0x — swap it with a row that has an x-term (or eliminate y or z first), then reduce the remaining 2×2 system.".into()
                }
            } else {
                "Pick a pivot, clear its column below, then solve the remaining 2×2 system and back-substitute.".into()
            }
        }
        "det2" => {
            let m = mat("matrix");
            if m.len() == 2 && m[0].len() == 2 && m[1].len() == 2 {
                format!(
                    "Use ad − bc: ({})·({}) − ({})·({}). Watch the sign of the second product — subtracting a negative adds.",
                    m[0][0], m[1][1], m[0][1], m[1][0]
                )
            } else {
                "Use ad − bc and watch the sign of the second product.".into()
            }
        }
        "det3" => {
            let m = mat("matrix");
            if m.len() == 3 && m[0].len() == 3 {
                let mut best_row = 0;
                let mut best_zeros = 0;
                for (i, row) in m.iter().enumerate() {
                    let z = row.iter().filter(|&&v| v == 0).count();
                    if z > best_zeros {
                        best_zeros = z;
                        best_row = i;
                    }
                }
                if best_zeros > 0 {
                    format!(
                        "Expand along row {}: it has {} zero{}, leaving {} cofactor{} to compute. Cofactor signs alternate + − + along a row (row 1 starts +, row 2 starts −, row 3 starts +).",
                        best_row + 1,
                        best_zeros,
                        if best_zeros == 1 { "" } else { "s" },
                        3 - best_zeros,
                        if best_zeros == 2 { "" } else { "s" }
                    )
                } else {
                    "Expand along the first row: a₁₁(ei − fh) − a₁₂(di − fg) + a₁₃(dh − eg). Keep the middle cofactor negative.".into()
                }
            } else {
                "Expand along a row or column with alternating + − + cofactor signs.".into()
            }
        }
        "det4" => {
            "Find the row or column with two zeros, expand into three 3×3 determinants, and track the + − + − cofactor signs carefully.".into()
        }
        "dot" => "Dot product: multiply matching entries and add them. Check each sign before summing — one flipped sign is the usual miss.".into(),
        "cross" => "Use the cyclic pattern: (u₂v₃ − u₃v₂, u₃v₁ − u₁v₃, u₁v₂ − u₂v₁). The middle component is the one that catches sign slips.".into(),
        "scalar_vec" => {
            let k = d.get("scalar").and_then(|v| v.as_i64()).unwrap_or(0);
            format!("Multiply every component of the vector by {k}. Carry the sign through — a negative scalar flips every direction.")
        }
        "vec_add" | "vec_sub" => {
            let op = if task.kind == "vec_add" { "Add" } else { "Subtract" };
            format!("{op} matching components (x with x, y with y, z with z). Carry every sign carefully; one component may cancel to 0.")
        }
        "matvec" => "Each output entry is one row of A dotted with the vector: row 1 gives the top entry, row 2 gives the next.".into(),
        "matmul" => {
            let r = d.get("a_rows").and_then(|v| v.as_u64()).unwrap_or(2);
            let n = d.get("b_cols").and_then(|v| v.as_u64()).unwrap_or(2);
            format!("Entry cᵢⱼ is row i of A dotted with column j of B. Fill the {r}×{n} answer grid row by row.")
        }
        "arithmetic" => {
            let op = d.get("op").and_then(|v| v.as_str()).unwrap_or("mul");
            let a = d.get("a").and_then(|v| v.as_i64()).unwrap_or(0);
            let b = d.get("b").and_then(|v| v.as_i64()).unwrap_or(0);
            match op {
                "mul" => format!("Split the two-digit number: {a} × {b} = ({}0 × {b}) + ({} × {b}).", a / 10, a % 10),
                "add" => format!("Add tens and ones separately: {a} + {b} = {a} + {} + {}.", (b / 10) * 10, b % 10),
                "sub" => format!("Subtract in parts: {a} − {b} = {a} − {} − {}.", (b / 10) * 10, b % 10),
                _ => format!("{a}² = {a} × {a}; use (10 + {})² = 100 + 20·{} + {}².", a - 10, a - 10, a - 10),
            }
        }
        "mod" => {
            let a = d.get("a").and_then(|v| v.as_i64()).unwrap_or(0);
            let m = d.get("m").and_then(|v| v.as_i64()).unwrap_or(1);
            format!("Find the largest multiple of {m} that is at most {a}: {}·{m} = {}. The remainder is what is left over.", a / m, (a / m) * m)
        }
        "gcd" => {
            let a = d.get("a").and_then(|v| v.as_i64()).unwrap_or(0);
            let b = d.get("b").and_then(|v| v.as_i64()).unwrap_or(0);
            format!("Euclid's algorithm: gcd({a}, {b}) = gcd({b}, {a} mod {b}) = gcd({b}, {}). Keep going until the remainder is 0.", a % b)
        }
        "percent" => {
            let p = d.get("p").and_then(|v| v.as_i64()).unwrap_or(0);
            let n = d.get("n").and_then(|v| v.as_i64()).unwrap_or(0);
            let multiplier = if p == 10 { "1" } else if p == 20 { "2" } else if p == 25 { "2.5" } else { "5" };
            format!("{p}% of {n}: 10% of {n} is {}, then scale by {multiplier}; or compute ({p}/100)·{n}.", n as f64 / 10.0)
        }
        "trig_identity" | "trig_equation" | "trig_application" => {
            let tag = d.get("tag").and_then(|v| v.as_str()).unwrap_or("");
            trig_hint(tag).into()
        }
        "cx_mul" => {
            let g = |k: &str| d.get(k).and_then(|v| v.as_i64()).unwrap_or(0);
            let (a, b, c, dd) = (g("a"), g("b"), g("c"), g("d"));
            format!(
                "FOIL with i² = −1: real = {}·{} − {}·{}, imag = {}·{} + {}·{}. Substitute the four coefficients and watch the signs.",
                um(a), um(c), um(b), um(dd), um(a), um(dd), um(b), um(c)
            )
        }
        "cx_div" => {
            let c = d.get("c").and_then(|v| v.as_i64()).unwrap_or(0);
            let dd = d.get("d").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "Multiply numerator and denominator by the conjugate {}: the denominator becomes |{}|² = {} (a real number), then simplify the numerator.",
                cx_text(c, -dd), cx_text(c, dd), c * c + dd * dd
            )
        }
        "cx_mod" => {
            let x = d.get("x").and_then(|v| v.as_i64()).unwrap_or(0);
            let y = d.get("y").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "Modulus is the distance from the origin: |x + yi| = √(x² + y²). Here √({} + {}) = √{}. Look for a Pythagorean triple.",
                sq_term(x), sq_term(y), x * x + y * y
            )
        }
        "cx_pow" => {
            if d.get("tag").and_then(|v| v.as_str()) == Some("i_pow") {
                "Powers of i repeat every 4 steps: i¹ = i, i² = −1, i³ = −i, i⁴ = 1. Reduce the exponent mod 4.".into()
            } else {
                let a = d.get("a").and_then(|v| v.as_i64()).unwrap_or(0);
                let b = d.get("b").and_then(|v| v.as_i64()).unwrap_or(0);
                format!(
                    "Square as a binomial: ({} + {}i)² = {}² − {}² + 2·{}·{}·i. Careful with the sign of the real part.",
                    um(a), um(b), um(a), um(b), um(a), um(b)
                )
            }
        }
        "quat_add" => "Add or subtract matching basis components (1, i, j, k) separately — exactly like vectors in ℝ⁴.".into(),
        "quat_mul" => "Expand using i² = j² = k² = −1 and ijk = −1 (so ij = k, ji = −k). Collect the 1, i, j, k terms — keep q first, then r.".into(),
        "quat_rot" => {
            let idx = d.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            QUAT_ROT_CASES
                .get(idx)
                .map(|(_, hint, _)| (*hint).to_string())
                .unwrap_or_else(|| "For unit q = cos(θ/2) + u sin(θ/2), q v q* rotates v by θ around axis u.".into())
        }
        "geo_section" => {
            let m = d.get("m").and_then(|v| v.as_i64()).unwrap_or(1);
            let n = d.get("n").and_then(|v| v.as_i64()).unwrap_or(1);
            format!(
                "Section formula: P = (n·A + m·B)/(m+n). The ratio AP:PB = {m}:{n} weights B by {m} and A by {n} — cross-weight the endpoints."
            )
        }
        "geo_centroid" => "The centroid averages the three vertices: G = ((x_A + x_B + x_C)/3, (y_A + y_B + y_C)/3).".into(),
        "geo_distance" => {
            let dx = d.get("dx").and_then(|v| v.as_i64()).unwrap_or(0);
            let dy = d.get("dy").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "Distance = √(Δx² + Δy²). Here Δx = {}, Δy = {}; compute {} + {} and look for a perfect square.",
                um(dx), um(dy), sq_term(dx), sq_term(dy)
            )
        }
        "geo_inradius" => {
            let a = d.get("leg_a").and_then(|v| v.as_i64()).unwrap_or(0);
            let b = d.get("leg_b").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "First find the hypotenuse c = √({}² + {}²). For a right triangle the inradius is r = (leg₁ + leg₂ − c)/2.",
                um(a), um(b)
            )
        }
        "geo_circumradius" => "The circumcentre of a right triangle is the midpoint of the hypotenuse, so R = c/2. Find c = √(leg₁² + leg₂²) first.".into(),
        "geo_area" => "Area of a right triangle = ½ · leg₁ · leg₂.".into(),
        "geo_circle_center" | "geo_circle_radius" => {
            "Complete the square: group x² + Dx and y² + Ey, then write (x − h)² + (y − k)² = R². Read the centre (h, k) and radius R directly from that form.".into()
        }
        "geo_ellipse_focus" => {
            let a2 = d.get("a2").and_then(|v| v.as_i64()).unwrap_or(0);
            let b2 = d.get("b2").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "For x²/A + y²/B = 1 with A > B, the foci are (±c, 0) with c² = A − B. Here c² = {a2} − {b2} — take the square root."
            )
        }
        "geo_plane_dist" => {
            let a = d.get("a").and_then(|v| v.as_i64()).unwrap_or(0);
            let b = d.get("b").and_then(|v| v.as_i64()).unwrap_or(0);
            let c = d.get("c").and_then(|v| v.as_i64()).unwrap_or(0);
            format!(
                "Distance from the origin to ax + by + cz = d is |d| / √(a² + b² + c²). Here the root is √({}² + {}² + {}²) — evaluate it, then divide |d|.",
                um(a), um(b), um(c)
            )
        }
        "graph_euler" => "Euler's formula for a connected planar graph: V − E + F = 2 (F counts the outer face). Rearrange for the missing quantity.".into(),
        "graph_platonic" => "Every Platonic solid is a connected planar graph: V − E + F = 2. Substitute the two known counts and solve for the third.".into(),
        "graph_tree" => {
            if d.get("ask").and_then(|v| v.as_str()) == Some("triangulation") {
                "Every face is a triangle, so 3F = 2E. Combine that with V − E + F = 2 to eliminate F → E = 3V − 6.".into()
            } else {
                "A tree is connected with no cycles: it has exactly V − 1 edges and F = 1 face (so V − E + F = 2 checks).".into()
            }
        }
        _ => "Pause for one second, write down the key step, then recompute — you have the method.".into(),
    }
}

fn trig_hint(tag: &str) -> &'static str {
    match tag {
        "pyth" | "pyth_30" => "Pythagorean identity: sin²θ + cos²θ = 1 for every angle θ.",
        "sec_tan" => "Divide sin²θ + cos²θ = 1 by cos²θ: tan²θ + 1 = sec²θ.",
        "two_sin30" => "sin 30° is half of an equilateral-triangle ratio: sin 30° = 1/2. Multiply by 2.",
        "two_cos60" => "cos 60° = 1/2 (30–60–90 triangle). Multiply by 2.",
        "tan45" => "tan 45° = sin 45° / cos 45°; sin 45° and cos 45° are equal.",
        "sin90" => "At 90° the unit-circle point is (0, 1); sine is the y-coordinate.",
        "eq_sin_half_small" | "eq_two_sin_small" => "Isolate sin θ, then recall the 30–60–90 triangle: sin 30° = 1/2. Pick the smallest positive angle.",
        "eq_cos_zero_count" => "cos θ is the x-coordinate; it vanishes where the unit circle meets the y-axis — twice per turn.",
        "eq_tan_one" => "tan θ = 1 when sin θ = cos θ — the 45° diagonal.",
        "app_345" => "SOH: sin θ = opposite / hypotenuse = 3/5. Multiply by 5.",
        "app_amp" => "For y = A sin(Bx), amplitude = |A|; B only stretches the period.",
        "app_period" => "For x in degrees, period = 360° / B.",
        "cos2_plus" => "Double-angle identity: cos 2θ = 1 − 2 sin²θ. Substitute and cancel.",
        "cos_given_sin" => "cos²θ = 1 − sin²θ = 1 − 9/25. Quadrant I makes cosine positive; multiply by 5.",
        "one_minus_cos2" => "1 − cos²θ = sin²θ (Pythagorean identity). Divide by sin²θ.",
        "tan60_sq" => "tan 60° = √3 (from sin 60° / cos 60°). Square it.",
        "cot45_plus" => "tan 45° = 1 and cot 45° = 1 / tan 45°.",
        "sin30_cos60" => "Both sin 30° and cos 60° equal 1/2.",
        "eq_sin_neg_count" => "Sine is negative in quadrants III and IV; the reference angle for 1/2 is 30°.",
        "eq_cos_half_small" => "On the unit circle, cos 60° = 1/2; the other solution in one turn is 300°.",
        "eq_sin_zero_count" => "Sine is the y-coordinate; count axis crossings in [0°, 360°) — 360° itself is excluded.",
        "app_ferris_max" | "app_ferris_big" => "Rider height = centre + radius·sin(ωt); the maximum is centre + radius.",
        "app_51213" => "Find the hypotenuse from 5² + 12²; then sin θ = opposite / hypotenuse.",
        "app_max_wave" => "sin(2x) reaches 1 at its peak; substitute 1 into y = 3 sin(2x) + 1.",
        "app_tree_shadow" => "tan(elevation) = height / shadow = 20/20. Which angle has tangent 1?",
        "tan_cot" => "cot 60° = 1 / tan 60°, so the product is 1.",
        "sin_csc" => "csc 45° = 1 / sin 45°, so the product is 1.",
        "cos_given_sin_q2" => "cos²θ = 1 − 9/25 = 16/25, but cosine is negative in quadrant II.",
        "sin_given_cos" => "sin²θ = 1 − 16/25 = 9/25; sine is positive in quadrant I.",
        "eq_cos2_count" => "Recognise 2 cos²θ − 1 = cos 2θ. Set cos(2θ) = 0 for 2θ in [0°, 720°) — expect twice as many solutions.",
        "eq_sin2_zero_count" => "Let u = 2θ; u runs over [0°, 720°). sin u = 0 at 0°, 180°, 360°, 540°.",
        "eq_cos_neg1_small" => "cos θ = −1 at the leftmost unit-circle point, θ = 180°.",
        "eq_sin_two_count" => "Sine only takes values between −1 and 1. Is 2 in range?",
        "app_ferris_min" => "Minimum height = centre height − radius.",
        "app_ladder30" => "height = hypotenuse · sin 30° = 10 · 1/2.",
        "app_min_wave" => "sin(2x) reaches −1 at its trough; substitute −1 into y = 3 sin(2x) + 1.",
        "app_ladder60_sq" => "h = 10 sin 60° = 10·(√3/2). Square it: 100 · 3/4.",
        _ => "Identify the identity, equation or triangle ratio involved and write one line before computing.",
    }
}

fn mode_targets(mode: &str) -> (u32, u32, u32) {
    match mode {
        // Retry-until-solved pacing: every solved task is a completed task.
        "gauss" => (16, 10, 5),
        "det" => (24, 15, 8),
        "products" => (18, 12, 6),
        "trig" => (20, 13, 7),
        "complex" => (16, 10, 5),
        "quaternion" => (14, 9, 4),
        "geometry" => (18, 12, 6),
        "graphs" => (26, 17, 10),
        _ => (24, 15, 8),
    }
}

fn rank_for(mode: &str, solved: u32, accuracy: f64) -> (&'static str, &'static str, BlitzTargets) {
    let (gold, silver, bronze) = mode_targets(mode);
    let targets = BlitzTargets {
        gold,
        silver,
        bronze,
    };
    if solved >= gold && accuracy >= 80.0 {
        ("Gold pace — Blitz machine", "gold", targets)
    } else if solved >= gold {
        ("Gold pace — sharpen the accuracy", "gold", targets)
    } else if solved >= silver {
        ("Silver pace — in the zone", "silver", targets)
    } else if solved >= bronze {
        ("Bronze pace — warmed up", "bronze", targets)
    } else {
        ("Rookie pace — first sprint", "rookie", targets)
    }
}

fn coach_lines(
    mode: &str,
    solved: u32,
    attempts: u32,
    accuracy: f64,
    targets: &BlitzTargets,
) -> Vec<String> {
    let mut out = Vec::new();
    if attempts == 0 {
        out.push(
            "No answers yet — start with the first task and build a rhythm, one step at a time."
                .into(),
        );
        return out;
    }
    if accuracy < 70.0 {
        out.push("Hints are there to teach, but every miss costs a combo and a little accuracy. Pause for one second before the auto-check fires, pick your best move, and let the clean reps build.".into());
    } else if solved < targets.bronze {
        out.push(format!(
            "Your accuracy is solid ({:.0}%). Now push pace — the first move of each task should become automatic. Repeat this blitz over 3 minutes, then return to 5.",
            accuracy
        ));
    } else if solved < targets.gold {
        out.push(format!(
            "You are {} solved tasks from Gold pace. Chain two first-try solves to climb a tier — higher tiers unlock bigger matrices and larger numbers.",
            targets.gold - solved
        ));
    } else {
        out.push("Gold pace! You are converting speed into completed tasks. Try the Operative Gauntlet for mixed-mode thinking, or sit a mock exam in the Exam Hall.".into());
    }
    let method = match mode {
        "gauss" => "Gauss tip: look for a pivot of ±1 before eliminating. Swap rows to put it in place, clear the column, then back-substitute.",
        "det" => "Determinant tip: create zeros with a row or column operation, count each row swap as a sign flip, then expand along the zero-rich line.",
        "products" => "Product tip: matrices are row × column, dot products pair matching entries, and cross products follow the cyclic (i, j, k) pattern.",
        "trig" => "Trig tip: draw the unit circle or 30–60–90 triangle in your head. Identities turn unfamiliar expressions into 1; for equations, find the reference angle first, then place it in the right quadrants.",
        "complex" => "Complex tip: multiply with FOIL and i² = −1; divide by multiplying top and bottom by the conjugate. For modulus, look for 3–4–5 or 5–12–13 triples.",
        "quaternion" => "Quaternion tip: expand using i² = j² = k² = ijk = −1 and collect 1, i, j, k. For rotations, q = cos(θ/2) + u sin(θ/2) turns v by θ about axis u via q v q*.",
        "geometry" => "Geometry tip: write the formula before substituting — section formula, centroid average, distance from Pythagoras, and complete the square for circles.",
        "graphs" => "Graph tip: for every connected planar drawing, V − E + F = 2 with the outer face counted. Trees have E = V − 1; triangulations have E = 3V − 6.",
        _ => "Gauntlet tip: name the operation before computing. If a task stalls you, submit your best answer and keep the clock moving — read the worked review afterwards.",
    };
    out.push(method.into());
    out
}

impl BlitzStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, req: StartRequest) -> Result<StartResponse, BlitzErr> {
        let mode = req.mode.trim().to_lowercase();
        if !BLITZ_MODES.contains(&mode.as_str()) {
            return Err(BlitzErr::new(
                400,
                format!("Unknown marathon mode '{mode}'."),
            ));
        }
        let duration = req.duration_secs.unwrap_or(300).clamp(10, 1800);
        // Keep the in-memory store tidy: drop sessions older than two hours.
        self.sessions
            .retain(|_, s| s.started_at.elapsed().as_secs() < 7200);
        if self.sessions.len() > 400 {
            let mut keys: Vec<(String, Instant)> = self
                .sessions
                .iter()
                .map(|(k, v)| (k.clone(), v.started_at))
                .collect();
            keys.sort_by_key(|(_, t)| *t);
            for (k, _) in keys.into_iter().take(self.sessions.len() - 300) {
                self.sessions.remove(&k);
            }
        }
        let mut rng = match req.seed {
            Some(seed) => Rng::new(seed),
            None => Rng::from_entropy(),
        };
        self.start_seq += 1;
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let id = format!(
            "b{:x}-{:x}-{:x}",
            now_ms,
            self.start_seq,
            rng.next_u64() as u32
        );
        let internal = generate_task(&mode, 1, &format!("{id}-t1"), &mut rng);
        let public = public_task(&internal);
        let session = BlitzSession {
            id: id.clone(),
            mode: mode.clone(),
            duration_secs: duration,
            started_at: Instant::now(),
            level: 1,
            level_streak: 0,
            solved: 0,
            first_try_solved: 0,
            attempts: 0,
            combo: 0,
            best_combo: 0,
            xp: 0,
            total_time_ms: 0,
            by_kind: HashMap::new(),
            current: Some(internal),
            seq: 1,
            last_task_at_ms: 0,
            attempts_on_current: 0,
            task_elapsed_ms: 0,
            rng,
            finished: false,
            summary: None,
        };
        self.sessions.insert(id.clone(), session);
        Ok(StartResponse {
            session_id: id,
            mode,
            duration_secs: duration,
            task: public,
        })
    }

    pub fn answer(&mut self, req: AnswerRequest) -> Result<AnswerResponse, BlitzErr> {
        let session = self.sessions.get_mut(&req.session_id).ok_or_else(|| {
            BlitzErr::new(404, "This marathon session has expired. Start a new run.")
        })?;
        let now_ms = session.started_at.elapsed().as_millis() as u64;
        let limit_ms = session.duration_secs as u64 * 1000;
        let accuracy = if session.attempts == 0 {
            0.0
        } else {
            session.solved as f64 / session.attempts as f64 * 100.0
        };

        if session.finished || now_ms > limit_ms + 1500 {
            return Ok(AnswerResponse {
                correct: false,
                expected: Vec::new(),
                explanation: "Time is up! Finish the run to see your summary.".into(),
                hint: String::new(),
                show_solution: false,
                attempts_on_task: session.attempts_on_current,
                xp_gained: 0,
                xp_total: session.xp,
                combo: session.combo,
                best_combo: session.best_combo,
                solved: session.solved,
                first_try_solved: session.first_try_solved,
                attempts: session.attempts,
                accuracy,
                level: session.level,
                level_streak: session.level_streak,
                next_task: None,
                finished: true,
                late: true,
                time_left_ms: 0,
            });
        }

        let Some(internal) = session
            .current
            .as_ref()
            .filter(|t| t.task.id == req.task_id)
            .cloned()
        else {
            return Err(BlitzErr::new(409, "That task is no longer active."));
        };
        let correct = grade_expected(&internal.expected, &req.answer);
        let task_ms = req
            .elapsed_ms
            .unwrap_or_else(|| now_ms.saturating_sub(session.last_task_at_ms))
            .min(600_000);
        session.last_task_at_ms = now_ms;
        session.attempts += 1;
        session.total_time_ms += task_ms;
        session.task_elapsed_ms += task_ms;
        let prior_misses = session.attempts_on_current;
        session.attempts_on_current += 1;

        let entry = session
            .by_kind
            .entry(internal.task.kind.clone())
            .or_insert(KindStat {
                attempts: 0,
                correct: 0,
                total_ms: 0,
            });
        entry.attempts += 1;
        entry.total_ms += task_ms;
        let remaining_ms = limit_ms.saturating_sub(now_ms);

        if !correct {
            // Do NOT skip the task. Reset the combo, drop one tier on the
            // first miss, show a vivid hint, and reveal the full solution on
            // the second miss while the learner fixes the answer.
            session.combo = 0;
            session.level_streak = 0;
            if prior_misses == 0 {
                session.level = session.level.saturating_sub(1).max(1);
            }
            let show_solution = prior_misses >= 1;
            let hint = quick_hint(&internal.task);
            return Ok(AnswerResponse {
                correct: false,
                expected: if show_solution {
                    internal.expected.clone()
                } else {
                    Vec::new()
                },
                explanation: if show_solution {
                    internal.explanation.clone()
                } else {
                    String::new()
                },
                hint,
                show_solution,
                attempts_on_task: session.attempts_on_current,
                xp_gained: 0,
                xp_total: session.xp,
                combo: session.combo,
                best_combo: session.best_combo,
                solved: session.solved,
                first_try_solved: session.first_try_solved,
                attempts: session.attempts,
                accuracy: session.solved as f64 / session.attempts as f64 * 100.0,
                level: session.level,
                level_streak: session.level_streak,
                next_task: None,
                finished: false,
                late: false,
                time_left_ms: remaining_ms,
            });
        }

        // ---- Correct: the task is now solved and the next one is generated ----
        session.solved += 1;
        entry.correct += 1;
        let first_try = prior_misses == 0;
        let xp_gained = if first_try {
            session.first_try_solved += 1;
            session.combo += 1;
            session.best_combo = session.best_combo.max(session.combo);
            session.level_streak += 1;
            if session.level < 3 && session.level_streak >= 2 {
                session.level += 1;
                session.level_streak = 0;
            }
            let secs = session.task_elapsed_ms as f64 / 1000.0;
            let speed_bonus = ((6.0 - secs).clamp(0.0, 5.0)).floor() as u32;
            let combo_bonus = match session.combo {
                0 | 1 => 0,
                2..=3 => 1,
                4..=6 => 2,
                _ => 3,
            };
            10 + speed_bonus + combo_bonus
        } else {
            // Solved after a hint/retry: reward the persistence, no tier up.
            session.combo = 1;
            session.level_streak = 0;
            5
        };
        session.xp += xp_gained;
        let solved_attempts = session.attempts_on_current;

        let next_internal = if remaining_ms > 250 {
            session.seq += 1;
            let mode = session.mode.clone();
            let task_id = format!("{}-t{}", session.id, session.seq);
            let level = session.level;
            Some(generate_task(&mode, level, &task_id, &mut session.rng))
        } else {
            None
        };
        let next_task = next_internal.as_ref().map(public_task);
        session.current = next_internal;
        session.attempts_on_current = 0;
        session.task_elapsed_ms = 0;

        Ok(AnswerResponse {
            correct: true,
            expected: internal.expected,
            explanation: internal.explanation,
            hint: String::new(),
            show_solution: true,
            attempts_on_task: solved_attempts,
            xp_gained,
            xp_total: session.xp,
            combo: session.combo,
            best_combo: session.best_combo,
            solved: session.solved,
            first_try_solved: session.first_try_solved,
            attempts: session.attempts,
            accuracy: session.solved as f64 / session.attempts as f64 * 100.0,
            level: session.level,
            level_streak: session.level_streak,
            next_task,
            finished: false,
            late: false,
            time_left_ms: remaining_ms,
        })
    }

    pub fn finish(&mut self, session_id: &str) -> Result<BlitzSummary, BlitzErr> {
        let session = self
            .sessions
            .get_mut(session_id)
            .ok_or_else(|| BlitzErr::new(404, "This marathon session has expired."))?;
        if let Some(existing) = &session.summary {
            return Ok(existing.clone());
        }
        let elapsed_cap = session.duration_secs as f64;
        let elapsed_secs = session
            .started_at
            .elapsed()
            .as_secs_f64()
            .min(elapsed_cap)
            .max(0.0);
        let accuracy = if session.attempts == 0 {
            0.0
        } else {
            session.solved as f64 / session.attempts as f64 * 100.0
        };
        let (rank, rank_tier, targets) = rank_for(&session.mode, session.solved, accuracy);
        let mut by_kind: Vec<KindSummary> = session
            .by_kind
            .iter()
            .map(|(kind, st)| KindSummary {
                kind: kind.clone(),
                label: kind_label(kind).to_string(),
                attempts: st.attempts,
                correct: st.correct,
                accuracy: if st.attempts == 0 {
                    0.0
                } else {
                    st.correct as f64 / st.attempts as f64 * 100.0
                },
                avg_time_ms: if st.attempts == 0 {
                    0
                } else {
                    st.total_ms / st.attempts as u64
                },
            })
            .collect();
        by_kind.sort_by(|a, b| b.attempts.cmp(&a.attempts).then(a.label.cmp(&b.label)));
        let coach = coach_lines(
            &session.mode,
            session.solved,
            session.attempts,
            accuracy,
            &targets,
        );
        let summary = BlitzSummary {
            session_id: session.id.clone(),
            mode: session.mode.clone(),
            duration_secs: session.duration_secs,
            elapsed_secs: (elapsed_secs * 10.0).round() / 10.0,
            solved: session.solved,
            first_try_solved: session.first_try_solved,
            attempts: session.attempts,
            accuracy: (accuracy * 10.0).round() / 10.0,
            best_combo: session.best_combo,
            xp: session.xp,
            avg_time_ms: if session.solved == 0 {
                0
            } else {
                session.total_time_ms / session.solved as u64
            },
            level: session.level,
            rank: rank.to_string(),
            rank_tier: rank_tier.to_string(),
            targets,
            by_kind,
            coach,
        };
        session.finished = true;
        session.current = None;
        session.summary = Some(summary.clone());
        Ok(summary)
    }

    /// Debug/modding helper: read the expected answers of the active task.
    /// Used by `lattice blitz sim` and selftests; never sent to learners.
    pub fn peek_expected(&self, session_id: &str) -> Option<Vec<i64>> {
        self.sessions
            .get(session_id)
            .and_then(|s| s.current.as_ref())
            .map(|t| t.expected.clone())
    }
}

/// Deterministically generate one task for debugging, modding, headless
/// checks and the selftest. Includes the worked answer and quick hint.
#[derive(Clone, Debug, Serialize)]
pub struct DebugTask {
    #[serde(flatten)]
    pub task: Task,
    pub expected: Vec<i64>,
    pub explanation: String,
    pub hint: String,
}

pub fn task_preview(mode: &str, level: u8, seed: u64) -> Result<DebugTask, String> {
    let mode = mode.trim().to_lowercase();
    if !BLITZ_MODES.contains(&mode.as_str()) {
        return Err(format!(
            "Unknown blitz mode '{mode}'. Valid modes: {}",
            BLITZ_MODES.join(", ")
        ));
    }
    let lvl = level.clamp(1, 3);
    let mut rng = Rng::new(seed);
    let internal = generate_task(&mode, lvl, &format!("{mode}-L{lvl}-s{seed}"), &mut rng);
    let hint = quick_hint(&internal.task);
    Ok(DebugTask {
        task: internal.task,
        expected: internal.expected,
        explanation: internal.explanation,
        hint,
    })
}

/// Format expected integer answers exactly like the engine grades them.
pub fn expected_to_answers(expected: &[i64]) -> Vec<String> {
    expected.iter().map(|v| v.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_grade_to_integers() {
        let mut store = BlitzStore::new();
        for mode in BLITZ_MODES {
            let start = store
                .start(StartRequest {
                    mode: mode.into(),
                    duration_secs: Some(300),
                    seed: None,
                })
                .unwrap();
            let sid = start.session_id.clone();
            let task = start.task.clone();
            // Reach into the session to echo the expected answer (unit test only).
            let internal = store
                .sessions
                .get(&sid)
                .unwrap()
                .current
                .as_ref()
                .unwrap()
                .clone();
            let answers: Vec<String> = internal.expected.iter().map(|v| v.to_string()).collect();
            let resp = store
                .answer(AnswerRequest {
                    session_id: sid.clone(),
                    task_id: task.id.clone(),
                    answer: answers,
                    elapsed_ms: Some(1500),
                })
                .unwrap();
            assert!(
                resp.correct,
                "mode {mode} should grade its own answer correctly"
            );
            assert!(resp.next_task.is_some());
            assert_eq!(resp.solved, 1);
            assert!(resp.xp_gained >= 10);
            let summary = store.finish(&sid).unwrap();
            assert_eq!(summary.solved, 1);
            assert_eq!(summary.attempts, 1);
            assert_eq!(summary.accuracy, 100.0);
        }
    }

    #[test]
    fn wrong_answer_keeps_task_shows_hint_and_allows_retry() {
        let mut store = BlitzStore::new();
        let start = store
            .start(StartRequest {
                mode: "det".into(),
                duration_secs: Some(300),
                seed: None,
            })
            .unwrap();
        let sid = start.session_id.clone();
        let task_id = start.task.id.clone();
        let internal = store
            .sessions
            .get(&sid)
            .unwrap()
            .current
            .as_ref()
            .unwrap()
            .clone();
        let wrong: Vec<String> = internal
            .expected
            .iter()
            .map(|v| (v + 1).to_string())
            .collect();
        let miss = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: task_id.clone(),
                answer: wrong,
                elapsed_ms: Some(900),
            })
            .unwrap();
        assert!(!miss.correct);
        assert_eq!(miss.combo, 0);
        assert_eq!(miss.solved, 0);
        assert!(miss.next_task.is_none(), "a miss must not skip the task");
        assert!(
            !miss.show_solution,
            "first miss gives a hint, not the answer"
        );
        assert!(miss.expected.is_empty());
        assert!(!miss.hint.is_empty(), "first miss must return a vivid hint");
        assert_eq!(miss.attempts_on_task, 1);
        // The same task is still active and accepts a corrected answer.
        let right: Vec<String> = internal.expected.iter().map(|v| v.to_string()).collect();
        let solved = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id,
                answer: right,
                elapsed_ms: Some(700),
            })
            .unwrap();
        assert!(solved.correct);
        assert_eq!(solved.solved, 1);
        assert_eq!(solved.attempts, 2);
        assert_eq!(solved.first_try_solved, 0);
        assert_eq!(solved.xp_gained, 5, "retry solve earns consolidation XP");
        assert!(solved.next_task.is_some());
        let summary = store.finish(&sid).unwrap();
        assert_eq!(summary.solved, 1);
        assert_eq!(summary.first_try_solved, 0);
        assert_eq!(summary.attempts, 2);
        assert_eq!(summary.accuracy, 50.0);
        assert_eq!(summary.xp, 5);
    }

    #[test]
    fn second_miss_reveals_the_solution_without_skipping() {
        let mut store = BlitzStore::new();
        let start = store
            .start(StartRequest {
                mode: "gauss".into(),
                duration_secs: Some(300),
                seed: None,
            })
            .unwrap();
        let sid = start.session_id.clone();
        let task_id = start.task.id.clone();
        let wrong = vec!["999".to_string(), "999".to_string(), "999".to_string()];
        let first = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: task_id.clone(),
                answer: wrong.clone(),
                elapsed_ms: Some(1000),
            })
            .unwrap();
        assert!(!first.show_solution);
        let second = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id: task_id.clone(),
                answer: wrong,
                elapsed_ms: Some(1000),
            })
            .unwrap();
        assert!(!second.correct);
        assert!(second.show_solution);
        assert!(!second.expected.is_empty());
        assert!(!second.explanation.is_empty());
        assert!(second.next_task.is_none());
        assert_eq!(second.attempts_on_task, 2);
        assert_eq!(
            store
                .sessions
                .get(&sid)
                .unwrap()
                .current
                .as_ref()
                .unwrap()
                .task
                .id,
            task_id
        );
        // Second wrong attempt drops the tier once, not repeatedly.
        let internal = store
            .sessions
            .get(&sid)
            .unwrap()
            .current
            .as_ref()
            .unwrap()
            .clone();
        let third = store
            .answer(AnswerRequest {
                session_id: sid.clone(),
                task_id,
                answer: internal.expected.iter().map(|v| v.to_string()).collect(),
                elapsed_ms: Some(500),
            })
            .unwrap();
        assert!(third.correct);
        assert_eq!(third.level, 1);
        assert_eq!(third.xp_gained, 5);
    }

    #[test]
    fn empty_answer_fields_are_graded_as_zero() {
        assert!(grade_expected(&[0], &["".to_string()]));
        assert!(grade_expected(
            &[3, 0, -2],
            &["3".into(), "".into(), "-2".into()]
        ));
        assert!(!grade_expected(&[3], &["".into()]));
    }

    #[test]
    fn public_tasks_include_hint_and_answer_prefixes() {
        let mut store = BlitzStore::new();
        let start = store
            .start(StartRequest {
                mode: "gauss".into(),
                duration_secs: Some(300),
                seed: Some(7),
            })
            .unwrap();
        assert!(!start.task.hint.is_empty());
        assert_eq!(start.task.answer_prefixes.len(), start.task.fields.len());
        let prefixes = &start.task.answer_prefixes[0];
        assert!(!prefixes.is_empty());
        let expected = start
            .task
            .answer_prefixes
            .iter()
            .map(|p| p.last().unwrap().parse::<i64>().unwrap())
            .collect::<Vec<_>>();
        let solved = store
            .answer(AnswerRequest {
                session_id: start.session_id,
                task_id: start.task.id.clone(),
                answer: expected.iter().map(|v| v.to_string()).collect(),
                elapsed_ms: Some(500),
            })
            .unwrap();
        assert!(solved.correct);
        let next = solved.next_task.unwrap();
        assert!(!next.hint.is_empty());
        assert!(!next.answer_prefixes.is_empty());
    }

    #[test]
    fn new_vector_tasks_have_no_answer_options() {
        let mut rng = Rng::new(0x51a7);
        let mut add_count = 0;
        let mut sub_count = 0;
        for i in 0..160 {
            let level = (i % 3 + 1) as u8;
            let t = generate_task("products", level, &format!("vec-{i}"), &mut rng);
            if t.task.kind == "vec_add" || t.task.kind == "vec_sub" {
                if t.task.kind == "vec_add" {
                    add_count += 1;
                } else {
                    sub_count += 1;
                }
                assert!(t.task.fields.len() >= 2);
                // Every vector sum/sub task cancels at least one component to 0
                // while the displayed components stay nonzero.
                assert!(t.expected.contains(&0));
                assert!(
                    t.task.data.get("tokens").is_none(),
                    "answer option tiles must not be generated"
                );
                if let Some(u) = t.task.data.get("u").and_then(|v| v.as_array()) {
                    assert!(u.iter().all(|v| v.as_i64().unwrap_or(0) != 0));
                }
                if let Some(v) = t.task.data.get("v").and_then(|v| v.as_array()) {
                    assert!(v.iter().all(|v| v.as_i64().unwrap_or(0) != 0));
                }
            }
        }
        assert!(
            add_count > 0 && sub_count > 0,
            "expected both vector add/sub tasks"
        );
        for mode in ["gauss"] {
            for level in 1..=3u8 {
                let t = generate_task(mode, level, "gauss-options", &mut rng);
                assert!(
                    t.task.data.get("tokens").is_none(),
                    "SLE tasks must not include answer options"
                );
                assert!(!t.task.instruction.is_empty());
                assert!(t.task.instruction.contains("subtract"));
            }
        }
        for mode in BLITZ_MODES {
            for level in 1..=3u8 {
                for i in 0..12 {
                    let t = generate_task(mode, level, &format!("{mode}-{level}-{i}"), &mut rng);
                    assert!(
                        t.task.data.get("tokens").is_none(),
                        "mode {mode} still emits answer options"
                    );
                }
            }
        }
    }

    #[test]
    fn smart_auto_check_fails_wrong_initial_input_without_enter() {
        assert_eq!(
            expected_from_prefixes(&[vec!["1".into(), "12".into()], vec!["-".into(), "-4".into()]]),
            Some(vec![12, -4])
        );
        // Empty entry stays idle.
        assert_eq!(
            auto_check_state(&["".into(), "".into()], &[12, 4]),
            AutoCheckState::Empty
        );
        // A correct prefix never triggers a check.
        assert_eq!(
            auto_check_state(&["1".into(), "".into()], &[12, 4]),
            AutoCheckState::Pending
        );
        assert_eq!(
            auto_check_state(&["-".into(), "".into()], &[-4, 4]),
            AutoCheckState::Pending
        );
        // Complete correct answer is ready.
        assert_eq!(
            auto_check_state(&["12".into(), "4".into()], &[12, 4]),
            AutoCheckState::Ready
        );
        // A wrong initial symbol is ready to fail immediately, even before the
        // other cells are filled.
        assert_eq!(
            auto_check_state(&["9".into(), "".into()], &[12, 4]),
            AutoCheckState::Ready
        );
        assert_eq!(
            auto_check_state(&["13".into(), "4".into()], &[12, 4]),
            AutoCheckState::Ready
        );
        // Empty cells count as zero; expected zeros settle immediately.
        assert_eq!(
            auto_check_state(&["3".into(), "".into()], &[3, 0]),
            AutoCheckState::Ready
        );
        assert_eq!(
            auto_check_state(&["".into(), "4".into()], &[0, 4]),
            AutoCheckState::Ready
        );
        // Numeric variants normalize, unfinished tokens keep waiting.
        assert_eq!(
            auto_check_state(&["+12".into(), "4".into()], &[12, 4]),
            AutoCheckState::Ready
        );
        assert_eq!(
            auto_check_state(&["−4".into(), "4".into()], &[-4, 4]),
            AutoCheckState::Ready
        );
        assert_eq!(
            auto_check_state(&["1/".into()], &[2]),
            AutoCheckState::Pending
        );
        assert_eq!(
            auto_check_state(&["abc".into()], &[2]),
            AutoCheckState::Pending
        );
        // Fallback for old snapshots without prefixes.
        assert_eq!(
            basic_auto_check_state(&["".into(), "".into()]),
            AutoCheckState::Empty
        );
        assert_eq!(
            basic_auto_check_state(&["-".into(), "".into()]),
            AutoCheckState::Pending
        );
        assert_eq!(
            basic_auto_check_state(&["3".into(), "".into()]),
            AutoCheckState::Ready
        );
    }

    #[test]
    fn generated_data_uses_fewer_zeros_and_clean_cancellations() {
        let mut rng = Rng::new(0x0c7a);
        let mut matrix_cells = 0usize;
        let mut zero_cells = 0usize;
        for i in 0..120 {
            let level = (i % 3 + 1) as u8;
            for mode in ["gauss", "det", "products"] {
                let t = generate_task(mode, level, &format!("{mode}-{i}"), &mut rng);
                for key in ["matrix", "a", "b"] {
                    if let Some(rows) = t.task.data.get(key).and_then(|v| v.as_array()) {
                        if rows.first().and_then(|r| r.as_array()).is_some() {
                            for row in rows {
                                if let Some(cells) = row.as_array() {
                                    for cell in cells {
                                        matrix_cells += 1;
                                        if cell.as_i64() == Some(0) {
                                            zero_cells += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let ratio = zero_cells as f64 / matrix_cells.max(1) as f64;
        assert!(
            ratio < 0.12,
            "matrix task data still contains too many zeros: {ratio:.3}"
        );
    }

    #[test]
    fn quaternion_basis_rules_and_rotation_cases_hold() {
        let i = [0, 1, 0, 0];
        let j = [0, 0, 1, 0];
        let k = [0, 0, 0, 1];
        assert_eq!(quat_mul(i, j), k);
        assert_eq!(quat_mul(j, k), i);
        assert_eq!(quat_mul(k, i), j);
        assert_eq!(quat_mul(j, i), [0, 0, 0, -1]);
        assert_eq!(quat_mul(i, i), [-1, 0, 0, 0]);
        assert_eq!(quat_mul(j, j), [-1, 0, 0, 0]);
        assert_eq!(quat_mul(k, k), [-1, 0, 0, 0]);
        assert_eq!(quat_mul([1, 2, 3, 4], [5, 6, 7, 8]), [-60, 12, 30, 24]);

        fn mul_f(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
            [
                a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
                a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
                a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
                a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
            ]
        }
        let s = 1.0 / 2f64.sqrt();
        let cases: [([f64; 4], [f64; 3]); 8] = [
            ([s, 0.0, 0.0, s], [1.0, 0.0, 0.0]),
            ([s, 0.0, 0.0, s], [0.0, 1.0, 0.0]),
            ([0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ([s, s, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([s, s, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([s, 0.0, s, 0.0], [1.0, 0.0, 0.0]),
            ([s, 0.0, s, 0.0], [0.0, 0.0, 1.0]),
            ([0.5, 0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),
        ];
        for (idx, (q, v)) in cases.iter().enumerate() {
            let p = [0.0, v[0], v[1], v[2]];
            let r = mul_f(mul_f(*q, p), [q[0], -q[1], -q[2], -q[3]]);
            let expected = QUAT_ROT_CASES[idx].2;
            for c in 0..3 {
                assert!(
                    (r[c + 1] - expected[c] as f64).abs() < 1e-6,
                    "case {idx} component {c}: got {} expected {}",
                    r[c + 1],
                    expected[c]
                );
            }
        }
    }

    #[test]
    fn all_generated_kinds_are_valid() {
        let mut rng = Rng::from_entropy();
        for mode in BLITZ_MODES {
            for level in 1..=3u8 {
                for i in 0..40 {
                    let t = generate_task(mode, level, &format!("{mode}-{level}-{i}"), &mut rng);
                    assert_eq!(
                        t.task.fields.len(),
                        t.expected.len(),
                        "fields vs expected mismatch for {:?}",
                        t.task.kind
                    );
                    if let Some(rows) = t.task.answer_shape.rows {
                        assert_eq!(rows * t.task.answer_shape.cols.unwrap(), t.expected.len());
                    }
                    assert!(!t.explanation.is_empty());
                }
            }
        }
    }
}
