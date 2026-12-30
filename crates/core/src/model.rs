//! Serde models for every YAML asset: config, topics, tasks, templates,
//! courses, paths, presets, labs metadata, playbooks, animations, trainers.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub fn default_difficulty() -> u8 {
    2
}
pub fn default_tolerance() -> f64 {
    1e-6
}
fn default_qtype() -> String {
    "numeric".into()
}

// ── App config ───────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AppConfig {
    pub app: AppInfo,
    pub save: SaveConfig,
    pub daily: DailyConfig,
    pub server: ServerConfig,
    pub theme: ThemeConfig,
    pub routes: Vec<RouteConfig>,
    pub features: BTreeMap<String, bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppInfo {
    pub name: String,
    pub tagline: String,
    pub edition: String,
    pub version: String,
    pub subtitle: String,
}
impl Default for AppInfo {
    fn default() -> Self {
        Self {
            name: "Lattice".into(),
            tagline: "See the math. Then solve it.".into(),
            edition: "Rust + Dioxus".into(),
            version: "0.4.0".into(),
            subtitle: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SaveConfig {
    pub key: String,
    pub format: String,
    pub autosave_ms: u32,
    pub server_sync: bool,
}
impl Default for SaveConfig {
    fn default() -> Self {
        Self {
            key: "lattice.rs.save.v1".into(),
            format: "yaml".into(),
            autosave_ms: 300,
            server_sync: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DailyConfig {
    pub goal_xp: u32,
}
impl Default for DailyConfig {
    fn default() -> Self {
        Self { goal_xp: 60 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub static_dir: String,
    pub saves_dir: String,
    pub api_media_type: String,
}
impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 4180,
            static_dir: "dist".into(),
            saves_dir: "saves".into(),
            api_media_type: "application/yaml".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ThemeConfig {
    pub default: String,
    pub paper: BTreeMap<String, String>,
    pub midnight: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct RouteConfig {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub hash: String,
}

// ── Topics ───────────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TopicsFile {
    pub counts: Counts,
    pub topics: Vec<TopicConfig>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Counts {
    pub procedural: usize,
    pub curated: usize,
    pub all: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TopicConfig {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub desc: String,
    pub count: usize,
    pub is_procedural: bool,
}

// ── Tasks ────────────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Task {
    pub id: String,
    #[serde(rename = "type")]
    pub qtype: String,
    pub topic: String,
    pub unit: Option<String>,
    pub subtopic: String,
    pub title: String,
    pub prompt: String,
    pub difficulty: u8,
    pub answer: Option<f64>,
    pub answer_display: Option<String>,
    pub tolerance: Option<f64>,
    pub options: Vec<ChoiceOption>,
    pub correct_index: Option<usize>,
    pub hints: Vec<String>,
    pub solution: String,
    pub explain: String,
    pub mistakes: Vec<Mistake>,
    pub concept: Option<Concept>,
    pub meta: Option<TaskMeta>,
    pub tags: Vec<String>,
    pub source: Option<String>,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            id: String::new(),
            qtype: default_qtype(),
            topic: String::new(),
            unit: None,
            subtopic: String::new(),
            title: String::new(),
            prompt: String::new(),
            difficulty: 2,
            answer: None,
            answer_display: None,
            tolerance: None,
            options: Vec::new(),
            correct_index: None,
            hints: Vec::new(),
            solution: String::new(),
            explain: String::new(),
            mistakes: Vec::new(),
            concept: None,
            meta: None,
            tags: Vec::new(),
            source: None,
        }
    }
}

impl Task {
    pub fn is_choice(&self) -> bool {
        self.qtype == "choice"
    }
    pub fn tolerance(&self) -> f64 {
        self.tolerance.unwrap_or(1e-6)
    }
    pub fn display_answer(&self) -> String {
        if let Some(d) = &self.answer_display {
            if !d.is_empty() {
                return d.clone();
            }
        }
        if self.is_choice() {
            return self
                .options
                .get(self.correct_index.unwrap_or(0))
                .map(|o| o.text.clone())
                .unwrap_or_default();
        }
        self.answer.map(crate::eval::fmt_num).unwrap_or_default()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ChoiceOption {
    pub text: String,
    pub reason: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub html: String,
}

impl ChoiceOption {
    pub fn label(&self) -> &str {
        if !self.text.is_empty() {
            &self.text
        } else if !self.source.is_empty() {
            &self.source
        } else {
            &self.html
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Mistake {
    pub value: f64,
    pub tag: String,
    pub reason: String,
    pub hint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Concept {
    pub label: String,
    pub formula: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TaskMeta {
    pub curated: bool,
    pub problem_id: Option<String>,
    pub minutes: Option<u32>,
    pub animation: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CuratedFile {
    pub version: u32,
    pub tasks: Vec<Task>,
}

// ── Procedural templates ─────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TemplatesFile {
    pub version: u32,
    pub templates: Vec<TaskTemplate>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TaskTemplate {
    pub id: String,
    pub topic: String,
    pub unit: Option<String>,
    pub category: String,
    pub title: String,
    pub variables: Vec<VarDef>,
    pub derived: Vec<DerivedDef>,
    pub prompt: String,
    pub answer: String,
    pub answer_display: Option<String>,
    pub tolerance: Option<f64>,
    pub hints: Vec<String>,
    pub solution: String,
    pub explain: String,
    pub mistakes: Vec<TemplateMistake>,
    pub concept: Option<Concept>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct VarDef {
    pub name: String,
    pub kind: String, // int | float | choice
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub choices: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DerivedDef {
    pub name: String,
    pub expr: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TemplateMistake {
    pub value: String,
    pub tag: String,
    pub reason: String,
    pub hint: String,
}

// ── Calculus units ───────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CalculusFile {
    pub version: u32,
    pub units: Vec<CalculusUnit>,
    #[serde(rename = "final")]
    pub final_exam: FinalMeta,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct FinalMeta {
    pub id: String,
    pub title: String,
    pub blurb: String,
    pub minutes: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CalculusUnit {
    pub id: String,
    pub n: u32,
    pub title: String,
    pub icon: String,
    pub color: String,
    pub blurb: String,
    pub lesson: UnitLesson,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct UnitLesson {
    pub title: String,
    pub intro: String,
    pub big_ideas: Vec<String>,
    pub formulas: Vec<String>,
    pub example: UnitExample,
    pub pitfalls: Vec<String>,
    pub animations: Vec<String>,
    pub deep_dive_lessons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct UnitExample {
    pub title: String,
    pub steps: Vec<String>,
}

// ── Deep lessons ─────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepFile {
    pub version: u32,
    pub groups: Vec<DeepGroup>,
    pub inline_checks: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepGroup {
    pub id: String,
    pub short: String,
    pub title: String,
    pub subtitle: String,
    pub level: String,
    pub estimated_hours: String,
    pub accent: String,
    pub outcomes: Vec<String>,
    pub how_to_use: Vec<String>,
    pub modules: Vec<DeepModule>,
    pub lessons: Vec<DeepLesson>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepModule {
    pub id: String,
    pub title: String,
    pub blurb: String,
    pub lessons: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepLesson {
    pub id: String,
    pub order: u32,
    pub module: String,
    pub title: String,
    pub subtitle: String,
    pub minutes: u32,
    pub level: String,
    pub hook: String,
    pub objectives: Vec<String>,
    pub sections: Vec<DeepSection>,
    pub animation: Option<AnimationRef>,
    pub examples: Vec<DeepExample>,
    pub common_mistakes: Vec<MistakeCard>,
    pub practice: LessonPractice,
    pub recap: Vec<String>,
    pub further_reading: Vec<ReadingItem>,
    pub tools: Vec<LessonTool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepSection {
    pub kind: String,
    pub heading: String,
    pub body: String,
    pub bullets: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AnimationRef {
    pub id: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct DeepExample {
    pub title: String,
    pub problem: String,
    pub steps: Vec<String>,
    pub answer: String,
    pub takeaway: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MistakeCard {
    pub mistake: String,
    pub why: String,
    pub fix: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct LessonPractice {
    pub generators: Vec<String>,
    pub interesting: Vec<String>,
    pub target: f64,
    pub mastery: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ReadingItem {
    Text(String),
    Card {
        label: String,
        #[serde(default)]
        note: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct LessonTool {
    pub label: String,
    pub href: String,
    pub note: String,
}

// ── Paths ────────────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PathsFile {
    pub version: u32,
    pub paths: Vec<PathDef>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PathDef {
    pub id: String,
    pub title: String,
    pub eyebrow: String,
    pub color: String,
    pub icon: String,
    pub blurb: String,
    pub outcome: String,
    pub steps: Vec<PathStep>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PathStep {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub desc: String,
    pub href: String,
}

// ── Presets ──────────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PresetsFile {
    pub version: u32,
    pub presets: Vec<Preset>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Preset {
    pub id: String,
    pub title: String,
    pub category: String,
    pub blurb: String,
    pub short: String,
    pub autoplay: bool,
    pub view: PresetView,
    pub items: Vec<PresetItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PresetView {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PresetItem {
    pub id: String,
    pub text: String,
    pub color: String,
    pub hidden: bool,
    pub dash: Option<Vec<f64>>,
    pub line_width: f64,
    pub point_radius: f64,
    pub slider: Option<SliderDef>,
}
impl Default for PresetItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            text: String::new(),
            color: "#3B63F6".into(),
            hidden: false,
            dash: None,
            line_width: 2.6,
            point_radius: 5.5,
            slider: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SliderDef {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    pub speed: f64,
    #[serde(rename = "loop")]
    pub looping: bool,
    pub animate: bool,
}

// ── Trainers / animations / playbooks ────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TrainersFile {
    pub version: u32,
    pub trainers: Vec<Trainer>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Trainer {
    pub mode: String,
    pub title: String,
    pub tag: String,
    pub icon: String,
    pub color: String,
    pub desc: String,
    pub meta: String,
    pub preview: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AnimationsFile {
    pub version: u32,
    pub animations: Vec<AnimationMeta>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AnimationMeta {
    pub id: String,
    pub topic: String,
    pub title: String,
    pub blurb: String,
    pub prompt: String,
    pub lesson: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PlaybooksFile {
    pub version: u32,
    pub playbooks: BTreeMap<String, Vec<PlaybookPage>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct PlaybookPage {
    pub label: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TrainerSetsFile {
    pub version: u32,
    pub sets: BTreeMap<String, Vec<Task>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct LabLessonsFile {
    pub version: u32,
    pub lessons: BTreeMap<String, LabLesson>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct LabLesson {
    pub lab_id: String,
    pub title: String,
    pub intro: String,
    pub big_ideas: Vec<String>,
    pub formulas: Vec<String>,
    pub example: LessonExample,
    pub pitfalls: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct LessonExample {
    pub title: String,
    pub problem: String,
    pub steps: Vec<String>,
    pub answer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MarathonsFile {
    pub version: u32,
    pub durations: Vec<BlitzDuration>,
    pub modes: Vec<MarathonMode>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct BlitzDuration {
    pub secs: u32,
    pub label: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MarathonMode {
    pub id: String,
    pub name: String,
    pub short: String,
    pub color: String,
    pub icon: String,
    pub tag: String,
    pub blurb: String,
    pub tip: String,
}
