#![allow(clippy::all)]
//! Polymath content, datasets, audit and answer-checking helpers.
//!
//! All content is canonical YAML under `data/polymath/` and embedded at compile
//! time with `include_str!`, so the WASM client has no runtime network calls.

use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;
use std::sync::OnceLock;

pub const CURRENT_VERSION: u32 = 1;
pub const WORLDS_SCHEMA: &str = "lattice.polymath.worlds";
pub const LESSONS_SCHEMA: &str = "lattice.polymath.lessons";
pub const PATHS_SCHEMA: &str = "lattice.polymath.paths";
pub const SPARKS_SCHEMA: &str = "lattice.polymath.sparks";
pub const SOURCES_SCHEMA: &str = "lattice.polymath.sources";
pub const ELEMENTS_SCHEMA: &str = "lattice.polymath.elements";
pub const PLANETS_SCHEMA: &str = "lattice.polymath.planets";
pub const CO2_SCHEMA: &str = "lattice.polymath.co2";

pub const WORLDS_YAML: &str = include_str!("../../../data/polymath/worlds.yaml");
pub const LESSONS_YAML: &str = include_str!("../../../data/polymath/lessons.yaml");
pub const PATHS_YAML: &str = include_str!("../../../data/polymath/paths.yaml");
pub const SPARKS_YAML: &str = include_str!("../../../data/polymath/sparks.yaml");
pub const SOURCES_YAML: &str = include_str!("../../../data/polymath/sources.yaml");
pub const ELEMENTS_YAML: &str = include_str!("../../../data/polymath/elements.yaml");
pub const PLANETS_YAML: &str = include_str!("../../../data/polymath/planets.yaml");
pub const CO2_YAML: &str = include_str!("../../../data/polymath/co2.yaml");

pub const SCENE_NAMES: [&str; 14] = [
    "curve",
    "matrix",
    "projectile",
    "orbit",
    "periodic",
    "titration",
    "sir",
    "genetics",
    "logic",
    "sort",
    "bayes",
    "regression",
    "waves",
    "feedback",
];

// ---------------------------------------------------------------------------
// Content models
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WorldsFile {
    pub schema: String,
    pub version: u32,
    pub worlds: Vec<World>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct World {
    pub id: String,
    pub order: u32,
    pub name: String,
    pub eyebrow: String,
    pub tagline: String,
    pub blurb: String,
    pub accent: String,
    pub accent2: String,
    pub glyph: String,
    pub icon: String,
    pub lessons: Vec<String>,
    pub outcomes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LessonsFile {
    pub schema: String,
    pub version: u32,
    pub lessons: Vec<Lesson>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Lesson {
    pub id: String,
    pub world: String,
    pub order: u32,
    pub title: String,
    pub subtitle: String,
    pub minutes: u32,
    pub level: String,
    pub hook: String,
    pub outcomes: Vec<String>,
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    Explore,
    Challenge,
    Choice,
    Numeric,
    Insight,
}

impl StepKind {
    pub fn as_str(self) -> &'static str {
        match self {
            StepKind::Explore => "explore",
            StepKind::Challenge => "challenge",
            StepKind::Choice => "choice",
            StepKind::Numeric => "numeric",
            StepKind::Insight => "insight",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            StepKind::Explore => "Explore",
            StepKind::Challenge => "Challenge",
            StepKind::Choice => "Check",
            StepKind::Numeric => "Calculate",
            StepKind::Insight => "Big idea",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Panel {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub formula: String,
    #[serde(default)]
    pub caption: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct Insight {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub formula: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub remember: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct ChoiceOption {
    pub text: String,
    #[serde(default)]
    pub correct: bool,
    #[serde(default)]
    pub feedback: Option<String>,
    #[serde(default)]
    pub wrong: Option<String>,
}

impl ChoiceOption {
    pub fn feedback_text(&self) -> &str {
        if self.correct {
            self.feedback.as_deref().unwrap_or("")
        } else {
            self.wrong.as_deref().unwrap_or("")
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Step {
    #[serde(rename = "type")]
    pub kind: StepKind,
    #[serde(default)]
    pub scene: Option<String>,
    #[serde(default)]
    pub config: Option<Value>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub success: String,
    #[serde(default)]
    pub panel: Option<Panel>,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub options: Vec<ChoiceOption>,
    #[serde(default)]
    pub explain: String,
    #[serde(default)]
    pub answer: Option<f64>,
    #[serde(default)]
    pub tolerance: Option<f64>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub solution: String,
    #[serde(default)]
    pub insight: Option<Insight>,
}

impl Step {
    pub fn panel_formula(&self) -> &str {
        self.panel
            .as_ref()
            .map(|p| p.formula.as_str())
            .unwrap_or("")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PathsFile {
    pub schema: String,
    pub version: u32,
    pub paths: Vec<LearningPath>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LearningPath {
    pub id: String,
    pub title: String,
    pub eyebrow: String,
    pub blurb: String,
    pub outcome: String,
    pub color: String,
    pub lessons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SparksFile {
    pub schema: String,
    pub version: u32,
    pub sparks: Vec<Spark>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Spark {
    pub id: String,
    pub world: String,
    pub lesson_id: String,
    pub prompt: String,
    pub options: Vec<ChoiceOption>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourcesFile {
    pub schema: String,
    pub version: u32,
    pub sources: Vec<SourceGroup>,
    pub learning_notes: Vec<LearningNote>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourceGroup {
    pub group: String,
    pub items: Vec<SourceItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourceItem {
    pub title: String,
    pub url: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LearningNote {
    pub label: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct DatasetMeta {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub citation: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ElementsFile {
    pub schema: String,
    pub version: u32,
    pub meta: DatasetMeta,
    pub elements: Vec<Element>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Element {
    pub z: u32,
    pub symbol: String,
    pub name: String,
    pub mass: f64,
    pub category: String,
    #[serde(default)]
    pub group: Option<u32>,
    pub period: u32,
    #[serde(default)]
    pub block: String,
    #[serde(default)]
    pub density: Option<f64>,
    #[serde(default)]
    pub melt: Option<f64>,
    #[serde(default)]
    pub boil: Option<f64>,
    #[serde(default)]
    pub electronegativity: Option<f64>,
    #[serde(default)]
    pub phase: String,
    #[serde(default)]
    pub shells: Vec<u32>,
    #[serde(default)]
    pub config: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PlanetsFile {
    pub schema: String,
    pub version: u32,
    pub meta: DatasetMeta,
    pub planets: Vec<Planet>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Planet {
    pub name: String,
    #[serde(default)]
    pub symbol: String,
    pub distance_mkm: f64,
    pub radius_km: f64,
    pub mass_1e24: f64,
    pub gravity: f64,
    pub rotation_h: f64,
    pub period_d: f64,
    pub velocity_kms: f64,
    pub eccentricity: f64,
    #[serde(default)]
    pub inclination_deg: f64,
    pub au: f64,
    pub period_y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Co2File {
    pub schema: String,
    pub version: u32,
    pub meta: DatasetMeta,
    pub observations: Vec<Co2Observation>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Co2Observation {
    pub year: u32,
    pub ppm: f64,
    #[serde(default)]
    pub uncertainty: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Concept {
    pub id: String,
    pub lesson_id: String,
    pub world: String,
    pub label: String,
    pub formula: String,
    pub text: String,
    pub remember: String,
    pub title: String,
}

// ---------------------------------------------------------------------------
// Embedded loading
// ---------------------------------------------------------------------------

fn parse_checked<T: serde::de::DeserializeOwned>(name: &str, raw: &str, schema: &str) -> T {
    crate::schema::validate_envelope(raw, schema, CURRENT_VERSION)
        .unwrap_or_else(|e| panic!("polymath {name} schema check failed: {e}"));
    serde_yaml_ng::from_str(raw).unwrap_or_else(|e| panic!("polymath {name} failed to parse: {e}"))
}

macro_rules! cached {
    ($fn_name:ident, $ty:ty, $yaml:ident, $schema:expr) => {
        pub fn $fn_name() -> &'static $ty {
            static CELL: OnceLock<$ty> = OnceLock::new();
            CELL.get_or_init(|| parse_checked(stringify!($ty), $yaml, $schema))
        }
    };
}

cached!(worlds_file, WorldsFile, WORLDS_YAML, WORLDS_SCHEMA);
cached!(lessons_file, LessonsFile, LESSONS_YAML, LESSONS_SCHEMA);
cached!(paths_file, PathsFile, PATHS_YAML, PATHS_SCHEMA);
cached!(sparks_file, SparksFile, SPARKS_YAML, SPARKS_SCHEMA);
cached!(sources_file, SourcesFile, SOURCES_YAML, SOURCES_SCHEMA);
cached!(elements_file, ElementsFile, ELEMENTS_YAML, ELEMENTS_SCHEMA);
cached!(planets_file, PlanetsFile, PLANETS_YAML, PLANETS_SCHEMA);
cached!(co2_file, Co2File, CO2_YAML, CO2_SCHEMA);

pub fn worlds() -> &'static [World] {
    &worlds_file().worlds
}
pub fn world(id: &str) -> Option<&'static World> {
    worlds().iter().find(|w| w.id == id)
}
pub fn lessons() -> &'static [Lesson] {
    &lessons_file().lessons
}
pub fn lesson(id: &str) -> Option<&'static Lesson> {
    lessons().iter().find(|l| l.id == id)
}
pub fn lessons_of_world(world_id: &str) -> Vec<&'static Lesson> {
    let mut list: Vec<&'static Lesson> = lessons().iter().filter(|l| l.world == world_id).collect();
    list.sort_by_key(|l| l.order);
    list
}
pub fn world_of(lesson: &Lesson) -> Option<&'static World> {
    world(&lesson.world)
}
pub fn next_lesson(id: &str) -> Option<&'static Lesson> {
    let list = lessons();
    let i = list.iter().position(|l| l.id == id)?;
    list.get(i + 1)
}
pub fn prev_lesson(id: &str) -> Option<&'static Lesson> {
    let list = lessons();
    let i = list.iter().position(|l| l.id == id)?;
    i.checked_sub(1).and_then(|j| list.get(j))
}
pub fn paths() -> &'static [LearningPath] {
    &paths_file().paths
}
pub fn path(id: &str) -> Option<&'static LearningPath> {
    paths().iter().find(|p| p.id == id)
}
pub fn sparks() -> &'static [Spark] {
    &sparks_file().sparks
}
pub fn spark(id: &str) -> Option<&'static Spark> {
    sparks().iter().find(|s| s.id == id)
}
pub fn sources() -> &'static [SourceGroup] {
    &sources_file().sources
}
pub fn learning_notes() -> &'static [LearningNote] {
    &sources_file().learning_notes
}
pub fn elements() -> &'static [Element] {
    &elements_file().elements
}
pub fn elements_meta() -> &'static DatasetMeta {
    &elements_file().meta
}
pub fn element_by_z(z: u32) -> Option<&'static Element> {
    elements().iter().find(|e| e.z == z)
}
pub fn element_by_symbol(symbol: &str) -> Option<&'static Element> {
    elements().iter().find(|e| e.symbol == symbol)
}
pub fn planets() -> &'static [Planet] {
    &planets_file().planets
}
pub fn planets_meta() -> &'static DatasetMeta {
    &planets_file().meta
}
pub fn planet(name: &str) -> Option<&'static Planet> {
    planets().iter().find(|p| p.name == name)
}
pub fn co2() -> &'static [Co2Observation] {
    &co2_file().observations
}
pub fn co2_meta() -> &'static DatasetMeta {
    &co2_file().meta
}

pub fn concepts_of_lesson(lesson: &Lesson) -> Vec<Concept> {
    lesson
        .steps
        .iter()
        .filter(|s| s.kind == StepKind::Insight)
        .filter_map(|s| s.insight.as_ref())
        .enumerate()
        .map(|(idx, ins)| Concept {
            id: format!("{}-idea-{}", lesson.id, idx + 1),
            lesson_id: lesson.id.clone(),
            world: lesson.world.clone(),
            label: if ins.label.is_empty() {
                "Big idea".into()
            } else {
                ins.label.clone()
            },
            formula: ins.formula.clone(),
            text: ins.text.clone(),
            remember: ins.remember.clone(),
            title: lesson.title.clone(),
        })
        .collect()
}

pub fn all_concepts() -> Vec<Concept> {
    lessons().iter().flat_map(concepts_of_lesson).collect()
}

pub fn total_steps() -> usize {
    lessons().iter().map(|l| l.steps.len()).sum()
}
pub fn count_kind(kind: StepKind) -> usize {
    lessons()
        .iter()
        .flat_map(|l| l.steps.iter())
        .filter(|s| s.kind == kind)
        .count()
}

// ---------------------------------------------------------------------------
// Scene config helpers (YAML map access without typed scene structs)
// ---------------------------------------------------------------------------

fn map_get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_mapping()?.get(&Value::String(key.to_string()))
}

pub fn cfg_get<'a>(config: Option<&'a Value>, key: &str) -> Option<&'a Value> {
    map_get(config?, key)
}
pub fn cfg_f64(config: Option<&Value>, key: &str, default: f64) -> f64 {
    cfg_get(config, key)
        .and_then(Value::as_f64)
        .unwrap_or(default)
}
pub fn cfg_i64(config: Option<&Value>, key: &str, default: i64) -> i64 {
    cfg_get(config, key)
        .and_then(Value::as_i64)
        .or_else(|| {
            cfg_get(config, key)
                .and_then(Value::as_f64)
                .map(|v| v as i64)
        })
        .unwrap_or(default)
}
pub fn cfg_usize(config: Option<&Value>, key: &str, default: usize) -> usize {
    let n = cfg_i64(config, key, default as i64);
    if n < 0 {
        default
    } else {
        n as usize
    }
}
pub fn cfg_str<'a>(config: Option<&'a Value>, key: &str) -> Option<&'a str> {
    cfg_get(config, key).and_then(Value::as_str)
}
pub fn cfg_string(config: Option<&Value>, key: &str) -> Option<String> {
    cfg_str(config, key).map(|s| s.to_string())
}
pub fn cfg_f64_vec(config: Option<&Value>, key: &str) -> Vec<f64> {
    cfg_get(config, key)
        .and_then(Value::as_sequence)
        .map(|seq| seq.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}
pub fn cfg_string_vec(config: Option<&Value>, key: &str) -> Vec<String> {
    cfg_get(config, key)
        .and_then(Value::as_sequence)
        .map(|seq| {
            seq.iter()
                .filter_map(Value::as_str)
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Answer checking
// ---------------------------------------------------------------------------

/// Parse the numeric input format accepted by the Polymath lesson player:
/// optional leading `=`, unicode minus signs, thousands commas, whitespace,
/// decimals, and simple fractions such as `3/4`.
pub fn parse_number(raw: &str) -> Option<f64> {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter_map(|c| match c {
            '−' | '–' | '—' => Some('-'),
            ',' => None,
            c if c.is_whitespace() => None,
            c => Some(c),
        })
        .collect();
    let s = cleaned.strip_prefix('=').unwrap_or(&cleaned);
    if s.is_empty() {
        return None;
    }
    if let Some((a, b)) = s.split_once('/') {
        if b.contains('/') {
            return None;
        }
        let n = parse_decimal(a)?;
        let d = parse_decimal(b)?;
        if d == 0.0 {
            return None;
        }
        return Some(n / d);
    }
    parse_decimal(s)
}

fn parse_decimal(s: &str) -> Option<f64> {
    if s.is_empty() {
        return None;
    }
    let mut chars = s.chars().peekable();
    if matches!(chars.peek(), Some('+') | Some('-')) {
        chars.next();
    }
    let mut digits = 0usize;
    let mut dots = 0usize;
    for c in chars {
        if c.is_ascii_digit() {
            digits += 1;
        } else if c == '.' {
            dots += 1;
            if dots > 1 {
                return None;
            }
        } else {
            return None;
        }
    }
    if digits == 0 {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumericCheck {
    Correct(f64),
    Incorrect(f64),
    Invalid,
}

pub fn numeric_is_correct(value: f64, answer: f64, tolerance: f64) -> bool {
    (value - answer).abs() <= tolerance
}

pub fn check_numeric(step: &Step, raw: &str) -> NumericCheck {
    let Some(parsed) = parse_number(raw) else {
        return NumericCheck::Invalid;
    };
    let answer = step.answer.unwrap_or(f64::NAN);
    let tol = step.tolerance.unwrap_or(0.001);
    if answer.is_finite() && numeric_is_correct(parsed, answer, tol) {
        NumericCheck::Correct(parsed)
    } else {
        NumericCheck::Incorrect(parsed)
    }
}

pub fn check_numeric_answer(step: &Step, raw: &str) -> bool {
    matches!(check_numeric(step, raw), NumericCheck::Correct(_))
}

pub fn correct_choice_index(step: &Step) -> Option<usize> {
    step.options.iter().position(|o| o.correct)
}

pub fn check_choice(step: &Step, option_index: usize) -> bool {
    step.options
        .get(option_index)
        .map(|o| o.correct)
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Dataset statistics
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegressionStats {
    pub slope: f64,
    pub intercept: f64,
    pub rmse: f64,
    pub r2: f64,
    pub sse: f64,
    pub sst: f64,
    pub n: usize,
}

/// Least-squares fit of ppm against years since 1959 for the NOAA series.
pub fn co2_stats(observations: &[Co2Observation]) -> RegressionStats {
    let n = observations.len();
    if n == 0 {
        return RegressionStats {
            slope: 0.0,
            intercept: 0.0,
            rmse: 0.0,
            r2: 0.0,
            sse: 0.0,
            sst: 0.0,
            n: 0,
        };
    }
    let xs: Vec<f64> = observations
        .iter()
        .map(|o| o.year.saturating_sub(1959) as f64)
        .collect();
    let ys: Vec<f64> = observations.iter().map(|o| o.ppm).collect();
    let mx = xs.iter().sum::<f64>() / n as f64;
    let my = ys.iter().sum::<f64>() / n as f64;
    let num: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let den: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let slope = if den > 0.0 { num / den } else { 0.0 };
    let intercept = my - slope * mx;
    let sse: f64 = xs
        .iter()
        .zip(&ys)
        .map(|(x, y)| (y - (intercept + slope * x)).powi(2))
        .sum();
    let sst: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    RegressionStats {
        slope,
        intercept,
        rmse: (sse / n as f64).sqrt(),
        r2: if sst > 0.0 { 1.0 - sse / sst } else { 0.0 },
        sse,
        sst,
        n,
    }
}

// ---------------------------------------------------------------------------
// Audit
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AuditCounts {
    pub worlds: usize,
    pub lessons: usize,
    pub steps: usize,
    pub challenges: usize,
    pub choices: usize,
    pub numerics: usize,
    pub insights: usize,
    pub concepts: usize,
    pub paths: usize,
    pub sparks: usize,
    pub elements: usize,
    pub planets: usize,
    pub co2_years: usize,
    pub source_groups: usize,
    pub source_items: usize,
    pub learning_notes: usize,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct AuditReport {
    pub counts: AuditCounts,
    pub problems: Vec<String>,
    pub warnings: Vec<String>,
}

impl AuditReport {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
    pub fn summary(&self) -> String {
        let c = &self.counts;
        format!(
            "worlds:{} lessons:{} steps:{} challenges:{} checks:{} numeric+{} choice sparks:{} paths:{} big_ideas:{} elements:{} planets:{} co2_years:{} problems:{} warnings:{}",
            c.worlds, c.lessons, c.steps, c.challenges, c.numerics, c.choices, c.sparks,
            c.paths, c.concepts, c.elements, c.planets, c.co2_years, self.problems.len(), self.warnings.len()
        )
    }
}

fn is_hex_color(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

fn url_looks_valid(url: &str) -> bool {
    if url.starts_with("http://") || url.starts_with("https://") {
        let rest = url.split_once("://").map(|(_, r)| r).unwrap_or("");
        !rest.is_empty() && !rest.contains(char::is_whitespace) && rest.contains('.')
    } else {
        true
    }
}

/// Audit content wiring, counts, choices, numeric prompts, paths, sparks,
/// provenance and all three datasets. Mirrors `polymath/scripts/audit.mjs`
/// plus deterministic dataset invariants.
pub fn audit() -> AuditReport {
    let mut rep = AuditReport::default();
    let problems = &mut rep.problems;
    let warnings = &mut rep.warnings;

    let ws = worlds();
    let ls = lessons();
    let ps = paths();
    let sps = sparks();
    let es = elements();
    let pls = planets();
    let co2s = co2();

    rep.counts.worlds = ws.len();
    rep.counts.lessons = ls.len();
    rep.counts.paths = ps.len();
    rep.counts.sparks = sps.len();
    rep.counts.elements = es.len();
    rep.counts.planets = pls.len();
    rep.counts.co2_years = co2s.len();
    rep.counts.source_groups = sources().len();
    rep.counts.source_items = sources().iter().map(|g| g.items.len()).sum();
    rep.counts.learning_notes = learning_notes().len();

    if ws.len() != 7 {
        problems.push(format!("expected 7 worlds, found {}", ws.len()));
    }
    for i in 0..ws.len() {
        if ws[..i].iter().any(|w| w.id == ws[i].id) {
            problems.push("duplicate world ids".into());
            break;
        }
    }
    for w in ws {
        let fields = [
            ("id", w.id.as_str()),
            ("name", w.name.as_str()),
            ("eyebrow", w.eyebrow.as_str()),
            ("tagline", w.tagline.as_str()),
            ("blurb", w.blurb.as_str()),
            ("accent", w.accent.as_str()),
            ("accent2", w.accent2.as_str()),
            ("glyph", w.glyph.as_str()),
            ("icon", w.icon.as_str()),
        ];
        for (key, val) in fields {
            if val.is_empty() {
                problems.push(format!("world {} missing {key}", w.id));
            }
        }
        if !is_hex_color(&w.accent) || !is_hex_color(&w.accent2) {
            problems.push(format!("world {}: accent must be 6-digit hex", w.id));
        }
        if w.lessons.len() != 2 {
            problems.push(format!("world {}: expected 2 lessons", w.id));
        }
        if w.outcomes.is_empty() {
            problems.push(format!("world {}: missing outcomes", w.id));
        }
        for id in &w.lessons {
            match lesson(id) {
                None => problems.push(format!("world {}: unknown lesson {}", w.id, id)),
                Some(l) if l.world != w.id => problems.push(format!(
                    "lesson {} listed in world {} but has world {}",
                    id, w.id, l.world
                )),
                _ => {}
            }
        }
        let wl = lessons_of_world(&w.id);
        if wl.len() != w.lessons.len() {
            problems.push(format!("world {}: lesson order/count mismatch", w.id));
        } else {
            for (a, b) in w.lessons.iter().zip(wl.iter()) {
                if a != &b.id {
                    problems.push(format!("world {}: lesson order mismatch", w.id));
                    break;
                }
            }
        }
    }

    if ls.len() != 14 {
        problems.push(format!("expected 14 lessons, found {}", ls.len()));
    }
    let mut lesson_ids = std::collections::HashSet::new();
    let mut scene_names = std::collections::HashSet::new();
    let mut challenge_count = 0usize;
    let mut choice_count = 0usize;
    let mut numeric_count = 0usize;
    let mut insight_count = 0usize;
    for l in ls {
        if !lesson_ids.insert(l.id.clone()) {
            problems.push(format!("duplicate lesson id {}", l.id));
        }
        if world(&l.world).is_none() {
            problems.push(format!("lesson {}: unknown world", l.id));
        }
        for (key, val) in [
            ("title", l.title.as_str()),
            ("subtitle", l.subtitle.as_str()),
            ("hook", l.hook.as_str()),
            ("level", l.level.as_str()),
        ] {
            if val.is_empty() {
                problems.push(format!("lesson {}: missing {key}", l.id));
            }
        }
        if l.minutes < 1 {
            problems.push(format!("lesson {}: bad minutes", l.id));
        }
        if l.outcomes.len() < 2 {
            problems.push(format!("lesson {}: needs at least 2 outcomes", l.id));
        }
        if l.steps.len() != 5 {
            problems.push(format!(
                "lesson {}: expected 5 steps, found {}",
                l.id,
                l.steps.len()
            ));
        }
        let insights = l
            .steps
            .iter()
            .filter(|s| s.kind == StepKind::Insight)
            .count();
        if insights != 1 {
            problems.push(format!("lesson {}: expected exactly 1 insight step", l.id));
        }
        if let Some(last) = l.steps.last() {
            if last.kind != StepKind::Insight {
                warnings.push(format!("lesson {}: insight is not the final step", l.id));
            }
        } else {
            problems.push(format!("lesson {}: no steps", l.id));
        }
        for (i, s) in l.steps.iter().enumerate() {
            let where_ = format!("{}[{}]", l.id, i);
            if s.title.is_empty() {
                problems.push(format!("{where_}: missing title"));
            }
            if s.body.is_empty()
                && s.question.is_empty()
                && s.insight
                    .as_ref()
                    .map(|x| x.text.is_empty())
                    .unwrap_or(true)
            {
                problems.push(format!("{where_}: missing body/question"));
            }
            if let Some(scene) = &s.scene {
                scene_names.insert(scene.clone());
                if !SCENE_NAMES.contains(&scene.as_str()) {
                    problems.push(format!("{where_}: unknown scene {scene}"));
                }
                if s.config.is_none() {
                    problems.push(format!("{where_}: scene {scene} missing config"));
                }
            }
            match s.kind {
                StepKind::Challenge => {
                    challenge_count += 1;
                    if s.scene.is_none() {
                        problems.push(format!("{where_}: challenge without scene"));
                    }
                    for (key, val) in [
                        ("goal", s.goal.as_str()),
                        ("hint", s.hint.as_str()),
                        ("success", s.success.as_str()),
                    ] {
                        if val.is_empty() {
                            problems.push(format!("{where_}: challenge missing {key}"));
                        }
                    }
                }
                StepKind::Choice => {
                    choice_count += 1;
                    if s.options.len() != 4 {
                        problems.push(format!("{where_}: choice needs 4 options"));
                    }
                    let correct = s.options.iter().filter(|o| o.correct).count();
                    if correct != 1 {
                        problems.push(format!(
                            "{where_}: choice must have exactly 1 correct option (has {correct})"
                        ));
                    }
                    for (j, o) in s.options.iter().enumerate() {
                        if o.text.is_empty() {
                            problems.push(format!("{where_}: option {j} missing text"));
                        }
                        if o.correct && o.feedback.as_deref().unwrap_or("").is_empty() {
                            problems.push(format!("{where_}: correct option missing feedback"));
                        }
                        if !o.correct && o.wrong.as_deref().unwrap_or("").is_empty() {
                            problems.push(format!("{where_}: wrong option {j} missing feedback"));
                        }
                    }
                    if s.question.is_empty() || s.explain.is_empty() {
                        problems.push(format!("{where_}: choice missing question/explain"));
                    }
                }
                StepKind::Numeric => {
                    numeric_count += 1;
                    if s.answer.is_none() {
                        problems.push(format!("{where_}: numeric answer must be number"));
                    }
                    if s.tolerance.is_none() {
                        problems.push(format!("{where_}: numeric tolerance must be number"));
                    }
                    if s.hints.is_empty() {
                        problems.push(format!("{where_}: numeric missing hints"));
                    }
                    if s.solution.is_empty() {
                        problems.push(format!("{where_}: numeric missing solution"));
                    }
                    if s.panel
                        .as_ref()
                        .map(|p| p.formula.is_empty())
                        .unwrap_or(true)
                    {
                        warnings.push(format!(
                            "{where_}: numeric missing field-note panel formula"
                        ));
                    }
                }
                StepKind::Insight => {
                    insight_count += 1;
                    match &s.insight {
                        Some(ins) if !ins.formula.is_empty() && !ins.text.is_empty() => {}
                        _ => problems.push(format!("{where_}: insight missing formula/text")),
                    }
                }
                StepKind::Explore => {}
            }
        }
    }
    rep.counts.steps = ls.iter().map(|l| l.steps.len()).sum();
    rep.counts.challenges = challenge_count;
    rep.counts.choices = choice_count;
    rep.counts.numerics = numeric_count;
    rep.counts.insights = insight_count;
    rep.counts.concepts = all_concepts().len();
    if rep.counts.steps != 70 {
        problems.push(format!(
            "expected 70 total steps, found {}",
            rep.counts.steps
        ));
    }
    if rep.counts.concepts != 14 {
        problems.push(format!(
            "expected 14 big ideas, found {}",
            rep.counts.concepts
        ));
    }
    if challenge_count != 21 {
        problems.push(format!("expected 21 challenges, found {challenge_count}"));
    }
    if choice_count != 14 {
        problems.push(format!("expected 14 choice checks, found {choice_count}"));
    }
    if numeric_count != 7 {
        problems.push(format!("expected 7 numeric checks, found {numeric_count}"));
    }
    for scene in SCENE_NAMES {
        if !scene_names.contains(scene) {
            problems.push(format!("scene {scene} is never used by a lesson"));
        }
    }

    if ps.len() != 4 {
        problems.push(format!("expected 4 paths, found {}", ps.len()));
    }
    let mut path_ids = std::collections::HashSet::new();
    for p in ps {
        if !path_ids.insert(p.id.clone()) {
            problems.push(format!("duplicate path id {}", p.id));
        }
        for (key, val) in [
            ("title", p.title.as_str()),
            ("eyebrow", p.eyebrow.as_str()),
            ("blurb", p.blurb.as_str()),
            ("outcome", p.outcome.as_str()),
            ("color", p.color.as_str()),
        ] {
            if val.is_empty() {
                problems.push(format!("path {}: missing {key}", p.id));
            }
        }
        if p.lessons.len() < 4 {
            problems.push(format!("path {}: needs at least 4 lessons", p.id));
        }
        let mut worlds_crossed = std::collections::HashSet::new();
        for id in &p.lessons {
            match lesson(id) {
                None => problems.push(format!("path {}: unknown lesson {}", p.id, id)),
                Some(l) => {
                    worlds_crossed.insert(l.world.clone());
                }
            }
        }
        if worlds_crossed.len() < 3 {
            problems.push(format!(
                "path {}: should cross at least 3 worlds (has {})",
                p.id,
                worlds_crossed.len()
            ));
        }
    }

    if sps.len() != 20 {
        problems.push(format!("expected 20 daily sparks, found {}", sps.len()));
    }
    let mut spark_ids = std::collections::HashSet::new();
    for s in sps {
        if !spark_ids.insert(s.id.clone()) {
            problems.push(format!("duplicate spark id {}", s.id));
        }
        match lesson(&s.lesson_id) {
            None => problems.push(format!("spark {}: unknown lesson {}", s.id, s.lesson_id)),
            Some(l) if l.world != s.world => problems.push(format!(
                "spark {}: world {} does not match lesson world {}",
                s.id, s.world, l.world
            )),
            _ => {}
        }
        if s.prompt.is_empty() {
            problems.push(format!("spark {}: missing prompt", s.id));
        }
        if s.options.len() != 4 {
            problems.push(format!("spark {}: needs 4 options", s.id));
        }
        if s.options.iter().filter(|o| o.correct).count() != 1 {
            problems.push(format!("spark {}: needs exactly 1 correct option", s.id));
        }
        for o in &s.options {
            if o.correct && o.feedback.as_deref().unwrap_or("").is_empty() {
                problems.push(format!("spark {}: correct option missing feedback", s.id));
            }
            if !o.correct && o.wrong.as_deref().unwrap_or("").is_empty() {
                problems.push(format!("spark {}: wrong option missing feedback", s.id));
            }
        }
    }
    for w in ws {
        if !sps.iter().any(|s| s.world == w.id) {
            problems.push(format!("no daily spark for world {}", w.id));
        }
    }

    if sources().is_empty() || learning_notes().is_empty() {
        problems.push("sources/learning notes empty".into());
    }
    for g in sources() {
        for it in &g.items {
            if it.title.is_empty() || it.url.is_empty() || it.note.is_empty() {
                problems.push(format!("source item missing fields: {}", it.title));
            }
            if !url_looks_valid(&it.url) {
                problems.push(format!("source {}: invalid URL {}", it.title, it.url));
            }
        }
    }

    // Dataset invariants.
    if es.len() != 118 {
        problems.push(format!(
            "elements: expected 118 elements, found {}",
            es.len()
        ));
    }
    let zs: std::collections::HashSet<u32> = es.iter().map(|e| e.z).collect();
    let syms: std::collections::HashSet<&str> = es.iter().map(|e| e.symbol.as_str()).collect();
    if zs.len() != 118 || syms.len() != 118 {
        problems.push("elements: duplicate atomic numbers or symbols".into());
    }
    for z in 1..=118u32 {
        if !zs.contains(&z) {
            problems.push(format!("elements: missing atomic number {z}"));
        }
    }
    for e in es {
        if e.name.is_empty() || e.symbol.is_empty() || !(e.mass > 0.0) {
            problems.push(format!("elements: bad row Z={}", e.z));
        }
        if e.category.is_empty() {
            problems.push(format!("elements: missing category Z={}", e.z));
        }
        if e.period == 0 || e.period > 7 {
            problems.push(format!("elements: bad period Z={}", e.z));
        }
    }
    if elements_meta().source.is_empty() {
        problems.push("elements: missing meta.source".into());
    }
    if let (Some(o), Some(cl)) = (element_by_symbol("O"), element_by_symbol("Cl")) {
        let oe = o.electronegativity.unwrap_or(0.0);
        let ce = cl.electronegativity.unwrap_or(0.0);
        if !(oe > ce && (oe - 3.44).abs() < 0.01 && (ce - 3.16).abs() < 0.01) {
            problems.push(format!(
                "elements: expected O (3.44) > Cl (3.16), found {oe} vs {ce}"
            ));
        }
    } else {
        problems.push("elements: missing O or Cl".into());
    }
    {
        let mut best: Option<(&Element, f64)> = None;
        for e in es.iter().filter(|e| e.period == 3) {
            if let Some(v) = e.electronegativity {
                if best.map(|(_, bv)| v > bv).unwrap_or(true) {
                    best = Some((e, v));
                }
            }
        }
        if best.map(|(e, _)| e.symbol.as_str()) != Some("Cl") {
            problems.push("elements: expected period-3 electronegativity maximum Cl".into());
        }
    }

    if pls.len() != 8 {
        problems.push(format!("planets: expected 8 planets, found {}", pls.len()));
    }
    for p in pls {
        if p.name.is_empty() {
            problems.push("planets: unnamed planet".into());
        }
        for (key, val) in [
            ("distance_mkm", p.distance_mkm),
            ("radius_km", p.radius_km),
            ("mass_1e24", p.mass_1e24),
            ("gravity", p.gravity),
            ("period_d", p.period_d),
            ("velocity_kms", p.velocity_kms),
            ("eccentricity", p.eccentricity),
        ] {
            if !(val > 0.0) {
                problems.push(format!("planets: {} bad {key}", p.name));
            }
        }
        if (p.au - p.distance_mkm / 149.6).abs() > 0.01 {
            problems.push(format!("planets: {} au mismatch", p.name));
        }
        if (p.period_y - p.period_d / 365.25).abs() > 0.01 {
            problems.push(format!("planets: {} period_y mismatch", p.name));
        }
        let kepler = p.period_y.powi(2) / p.au.powi(3);
        if (kepler - 1.0).abs() > 0.05 {
            problems.push(format!(
                "planets: {} violates Kepler T²/a³ ≈ 1 (ratio {:.3})",
                p.name, kepler
            ));
        }
    }
    if let Some(j) = planet("Jupiter") {
        let t = j.au.powf(1.5);
        if (t - 11.86).abs() > 0.1 || (j.period_y - 11.86).abs() > 0.1 {
            problems.push(format!(
                "planets: Jupiter expected T≈11.86 yr at 5.2 AU, got {:.3}/{:.3}",
                t, j.period_y
            ));
        }
    } else {
        problems.push("planets: missing Jupiter".into());
    }
    if !planets_meta().source.to_lowercase().contains("nasa") {
        problems.push("planets: missing NASA attribution".into());
    }

    if co2s.len() != 67 {
        problems.push(format!(
            "co2: expected 67 annual rows, found {}",
            co2s.len()
        ));
    }
    let mut prev_year: i64 = -1;
    for o in co2s {
        if (o.year as i64) <= prev_year {
            problems.push("co2: years not strictly increasing".into());
        }
        prev_year = o.year as i64;
        if !(o.ppm > 250.0 && o.ppm < 500.0) {
            problems.push(format!("co2: suspicious ppm at {}", o.year));
        }
    }
    if let (Some(first), Some(last)) = (co2s.first(), co2s.last()) {
        if first.year != 1959 || last.year != 2025 {
            problems.push("co2: expected 1959..2025 coverage".into());
        }
    } else {
        problems.push("co2: no observations".into());
    }
    let stats = co2_stats(co2s);
    if !(stats.slope > 1.6 && stats.slope < 1.75) {
        problems.push(format!(
            "co2: least-squares slope {:.3} outside expected range",
            stats.slope
        ));
    }
    if !(stats.rmse > 4.0 && stats.rmse < 5.0) {
        problems.push(format!(
            "co2: least-squares RMSE {:.2} outside expected range",
            stats.rmse
        ));
    }
    if !(stats.r2 > 0.97 && stats.r2 < 0.99) {
        problems.push(format!(
            "co2: least-squares R² {:.4} outside expected range",
            stats.r2
        ));
    }
    let slope_s = format!("{:.2}", stats.slope);
    if slope_s != "1.67" {
        warnings.push(format!(
            "co2: slope changed to {slope_s} — check lesson copy"
        ));
    }
    let rmse_s = format!("{:.2}", stats.rmse);
    if rmse_s != "4.55" && rmse_s != "4.56" {
        warnings.push(format!("co2: RMSE is {rmse_s} — check copy if quoted"));
    }
    if !co2_meta().source.to_lowercase().contains("noaa") {
        problems.push("co2: missing NOAA attribution".into());
    }

    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_passes_and_counts_match() {
        let rep = audit();
        assert!(rep.ok(), "audit problems: {:#?}", rep.problems);
        assert_eq!(rep.counts.worlds, 7);
        assert_eq!(rep.counts.lessons, 14);
        assert_eq!(rep.counts.steps, 70);
        assert_eq!(rep.counts.challenges, 21);
        assert_eq!(rep.counts.choices, 14);
        assert_eq!(rep.counts.numerics, 7);
        assert_eq!(rep.counts.insights, 14);
        assert_eq!(rep.counts.concepts, 14);
        assert_eq!(rep.counts.paths, 4);
        assert_eq!(rep.counts.sparks, 20);
        assert_eq!(rep.counts.elements, 118);
        assert_eq!(rep.counts.planets, 8);
        assert_eq!(rep.counts.co2_years, 67);
    }

    #[test]
    fn lookup_and_navigation_helpers() {
        assert_eq!(world("math").unwrap().name, "Mathematics");
        assert_eq!(worlds().len(), 7);
        assert_eq!(lessons_of_world("engineering").len(), 2);
        let first = lessons().first().unwrap();
        assert_eq!(first.id, "shape-of-change");
        assert!(prev_lesson(&first.id).is_none());
        assert_eq!(next_lesson(&first.id).unwrap().id, "maps-of-space");
        let last = lessons().last().unwrap();
        assert_eq!(last.id, "systems-that-correct");
        assert!(next_lesson(&last.id).is_none());
        assert_eq!(prev_lesson(&last.id).unwrap().id, "drawing-with-waves");
        assert_eq!(path("shape-of-change").unwrap().lessons.len(), 5);
        assert_eq!(spark("spark-secant").unwrap().lesson_id, "shape-of-change");
        assert_eq!(all_concepts().len(), 14);
        assert_eq!(
            concepts_of_lesson(lesson("shape-of-change").unwrap())[0].id,
            "shape-of-change-idea-1"
        );
    }

    #[test]
    fn numeric_answer_parsing_and_checking() {
        assert_eq!(parse_number("11.86"), Some(11.86));
        assert_eq!(parse_number(" 1,000 "), Some(1000.0));
        assert_eq!(parse_number("=3/4"), Some(0.75));
        assert_eq!(parse_number("−2.5"), Some(-2.5));
        assert_eq!(parse_number("1/0"), None);
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("NaN"), None);

        let jupiter = &lesson("keplers-clockwork").unwrap().steps[2];
        assert_eq!(jupiter.kind, StepKind::Numeric);
        assert!(check_numeric_answer(jupiter, "11.9"));
        assert!(check_numeric_answer(jupiter, "12"));
        assert!(!check_numeric_answer(jupiter, "10"));
        assert_eq!(
            check_numeric(&lesson("shape-of-change").unwrap().steps[2], "x"),
            NumericCheck::Invalid
        );

        let choice = &lesson("shape-of-change").unwrap().steps[2];
        assert_eq!(correct_choice_index(choice), Some(1));
        assert!(check_choice(choice, 1));
        assert!(!check_choice(choice, 0));
    }

    #[test]
    fn dataset_deterministic_values() {
        let elements = elements();
        assert_eq!(elements.len(), 118);
        assert_eq!(elements.first().unwrap().symbol, "H");
        assert_eq!(elements.last().unwrap().symbol, "Og");
        assert_eq!(elements.last().unwrap().z, 118);
        let o = element_by_symbol("O").unwrap();
        let cl = element_by_symbol("Cl").unwrap();
        assert_eq!(o.z, 8);
        assert!((o.electronegativity.unwrap() - 3.44).abs() < 1e-9);
        assert!((cl.electronegativity.unwrap() - 3.16).abs() < 1e-9);
        assert!(o.electronegativity > cl.electronegativity);
        assert_eq!(element_by_z(26).unwrap().symbol, "Fe");
        assert_eq!(element_by_z(118).unwrap().name, "Oganesson");

        let planets = planets();
        assert_eq!(planets.len(), 8);
        let earth = planet("Earth").unwrap();
        assert!((earth.au - 1.0).abs() < 1e-9);
        assert!((earth.period_y - 1.0).abs() < 1e-9);
        assert!((earth.velocity_kms - 29.8).abs() < 1e-9);
        let mercury = planet("Mercury").unwrap();
        assert!((mercury.velocity_kms - 47.4).abs() < 1e-9);
        assert_eq!(
            planets
                .iter()
                .max_by(|a, b| a.velocity_kms.partial_cmp(&b.velocity_kms).unwrap())
                .unwrap()
                .name,
            "Mercury"
        );
        let jupiter = planet("Jupiter").unwrap();
        assert!((jupiter.au - 5.204).abs() < 1e-9);
        assert!((jupiter.period_y - 11.858).abs() < 1e-9);
        assert!((jupiter.period_y - jupiter.au.powf(1.5)).abs() < 0.05);
        assert!(planets_meta().source.to_lowercase().contains("nasa"));

        let obs = co2();
        assert_eq!(obs.len(), 67);
        assert_eq!(obs.first().unwrap().year, 1959);
        assert!((obs.first().unwrap().ppm - 315.98).abs() < 1e-9);
        assert_eq!(obs.last().unwrap().year, 2025);
        assert!((obs.last().unwrap().ppm - 427.35).abs() < 1e-9);
        let stats = co2_stats(obs);
        assert!((stats.slope - 1.6719710272168569).abs() < 1e-6);
        assert!((stats.intercept - 306.0758516242318).abs() < 1e-4);
        assert!((stats.rmse - 4.55338220567541).abs() < 1e-4);
        assert!((stats.r2 - 0.9805548627609824).abs() < 1e-6);
        assert_eq!(format!("{:.2}", stats.slope), "1.67");
        assert_eq!(format!("{:.2}", stats.rmse), "4.55");
        assert!(co2_meta().source.to_lowercase().contains("noaa"));
        assert_eq!(
            format!(
                "{:.1}",
                (obs.last().unwrap().ppm - obs.first().unwrap().ppm) / 66.0
            ),
            "1.7"
        );
    }

    #[test]
    fn scene_config_helpers() {
        let l = lesson("keplers-clockwork").unwrap();
        let ch = &l.steps[3];
        assert_eq!(ch.scene.as_deref(), Some("orbit"));
        let cfg = ch.config.as_ref();
        assert_eq!(cfg_str(cfg, "mode"), Some("kepler"));
        assert!((cfg_f64(cfg, "distance", 0.0) - 4.0).abs() < 1e-9);
        assert!((cfg_f64(cfg, "targetPeriod", 0.0) - 8.0).abs() < 1e-9);
        let matrix = &lesson("maps-of-space").unwrap().steps[3];
        assert_eq!(
            cfg_f64_vec(matrix.config.as_ref(), "target"),
            vec![0.0, -1.0, 1.0, 0.0]
        );
        let periodic = &lesson("periodic-landscape").unwrap().steps[1];
        assert_eq!(
            cfg_string_vec(periodic.config.as_ref(), "pair"),
            vec!["O".to_string(), "Cl".to_string()]
        );
    }

    #[test]
    fn all_choices_numerics_and_sparks_grade_correctly() {
        for l in lessons() {
            for step in &l.steps {
                match step.kind {
                    StepKind::Choice => {
                        let correct =
                            correct_choice_index(step).expect("choice has correct option");
                        assert!(check_choice(step, correct), "{} correct choice", l.id);
                        for (i, o) in step.options.iter().enumerate() {
                            assert_eq!(check_choice(step, i), o.correct);
                        }
                        assert!(!check_choice(step, 99));
                    }
                    StepKind::Numeric => {
                        let ans = step.answer.expect("numeric answer");
                        let tol = step.tolerance.expect("numeric tolerance");
                        assert!(check_numeric_answer(step, &format!("{ans}")));
                        let wrong = ans + tol + 1.0;
                        assert!(matches!(
                            check_numeric(step, &format!("{wrong}")),
                            NumericCheck::Incorrect(_)
                        ));
                        assert_eq!(check_numeric(step, "not a number"), NumericCheck::Invalid);
                    }
                    _ => {}
                }
            }
        }
        for s in sparks() {
            let correct: Vec<usize> = s
                .options
                .iter()
                .enumerate()
                .filter(|(_, o)| o.correct)
                .map(|(i, _)| i)
                .collect();
            assert_eq!(correct.len(), 1, "spark {} correct count", s.id);
        }
    }

    #[test]
    fn sources_and_provenance_present() {
        assert!(!sources().is_empty());
        assert!(!learning_notes().is_empty());
        let all: Vec<&SourceItem> = sources().iter().flat_map(|g| g.items.iter()).collect();
        assert!(all.iter().any(|i| i.title.contains("NASA")));
        assert!(all.iter().any(|i| i.title.contains("NOAA")));
        assert!(all.iter().any(|i| i.title.contains("Periodic-Table-JSON")));
        assert!(!elements_meta().url.is_empty());
        assert!(co2_meta()
            .citation
            .as_deref()
            .unwrap_or("")
            .contains("Thoning"));
    }
}
