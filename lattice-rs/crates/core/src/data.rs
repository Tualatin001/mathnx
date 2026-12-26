//! Embedded YAML asset loading. Everything in `lattice-rs/data` and
//! `lattice-rs/config` is compiled into the WASM client and the server.

use crate::model::*;
use std::sync::OnceLock;

pub const APP_YAML: &str = include_str!("../../../config/app.yaml");
pub const TOPICS_YAML: &str = include_str!("../../../data/config/topics.yaml");
pub const CURATED_YAML: &str = include_str!("../../../data/tasks/curated.yaml");
pub const TEMPLATES_YAML: &str = include_str!("../../../data/tasks/templates.yaml");
pub const CALC_UNITS_YAML: &str = include_str!("../../../data/courses/calculus_units.yaml");
pub const DEEP_LESSONS_YAML: &str = include_str!("../../../data/courses/deep_lessons.yaml");
pub const PATHS_YAML: &str = include_str!("../../../data/paths.yaml");
pub const PRESETS_YAML: &str = include_str!("../../../data/presets.yaml");
pub const TRAINERS_YAML: &str = include_str!("../../../data/trainers.yaml");
pub const ANIMATIONS_YAML: &str = include_str!("../../../data/animations.yaml");
pub const PLAYBOOKS_YAML: &str = include_str!("../../../data/playbooks.yaml");
pub const LABS_YAML: &str = include_str!("../../../data/labs.yaml");
pub const LAB_LESSONS_YAML: &str = include_str!("../../../data/lab_lessons.yaml");
pub const TRAINER_SETS_YAML: &str = include_str!("../../../data/tasks/trainer_sets.yaml");
pub const MARATHONS_YAML: &str = include_str!("../../../data/marathons.yaml");

macro_rules! cached {
    ($fn_name:ident, $ty:ty, $yaml:ident) => {
        pub fn $fn_name() -> &'static $ty {
            static CELL: OnceLock<$ty> = OnceLock::new();
            CELL.get_or_init(|| parse_or_panic(concat!(stringify!($ty), " YAML"), $yaml))
        }
    };
}

fn parse_or_panic<T: serde::de::DeserializeOwned>(name: &str, raw: &str) -> T {
    serde_yaml::from_str(raw).unwrap_or_else(|e| panic!("{name} failed to parse: {e}"))
}

cached!(app_config, AppConfig, APP_YAML);
cached!(topics_file, TopicsFile, TOPICS_YAML);
cached!(curated_file, CuratedFile, CURATED_YAML);
cached!(templates_file, TemplatesFile, TEMPLATES_YAML);
cached!(calculus_file, CalculusFile, CALC_UNITS_YAML);
cached!(deep_file, DeepFile, DEEP_LESSONS_YAML);
cached!(paths_file, PathsFile, PATHS_YAML);
cached!(presets_file, PresetsFile, PRESETS_YAML);
cached!(trainers_file, TrainersFile, TRAINERS_YAML);
cached!(animations_file, AnimationsFile, ANIMATIONS_YAML);
cached!(playbooks_file, PlaybooksFile, PLAYBOOKS_YAML);
cached!(lab_lessons_file, LabLessonsFile, LAB_LESSONS_YAML);
cached!(trainer_sets_file, TrainerSetsFile, TRAINER_SETS_YAML);
cached!(marathons_file, MarathonsFile, MARATHONS_YAML);

pub fn curated_tasks() -> &'static [Task] { &curated_file().tasks }
pub fn templates() -> &'static [TaskTemplate] { &templates_file().templates }
pub fn topics() -> &'static [TopicConfig] { &topics_file().topics }
pub fn topic(id: &str) -> Option<&'static TopicConfig> { topics().iter().find(|t| t.id == id) }
pub fn topic_name(id: &str) -> String { topic(id).map(|t| t.name.clone()).unwrap_or_else(|| id.to_string()) }
pub fn calculus_units() -> &'static [CalculusUnit] { &calculus_file().units }
pub fn calculus_unit(id: &str) -> Option<&'static CalculusUnit> { calculus_units().iter().find(|u| u.id == id) }
pub fn deep_groups() -> &'static [DeepGroup] { &deep_file().groups }
pub fn deep_lessons() -> Vec<&'static DeepLesson> {
    deep_groups().iter().flat_map(|g| g.lessons.iter()).collect()
}
pub fn deep_lesson(id: &str) -> Option<&'static DeepLesson> {
    deep_groups().iter().flat_map(|g| g.lessons.iter()).find(|l| l.id == id)
}
pub fn deep_group_for_lesson(id: &str) -> Option<&'static DeepGroup> {
    deep_groups().iter().find(|g| g.lessons.iter().any(|l| l.id == id))
}
pub fn inline_check_ids(lesson_id: &str) -> Vec<String> {
    deep_file().inline_checks.get(lesson_id).cloned().unwrap_or_default()
}
pub fn paths() -> &'static [PathDef] { &paths_file().paths }
pub fn path(id: &str) -> Option<&'static PathDef> { paths().iter().find(|p| p.id == id) }
pub fn presets() -> &'static [Preset] { &presets_file().presets }
pub fn preset(id: &str) -> Option<&'static Preset> { presets().iter().find(|p| p.id == id) }
pub fn trainers() -> &'static [Trainer] { &trainers_file().trainers }
pub fn animations() -> &'static [AnimationMeta] { &animations_file().animations }
pub fn animation(id: &str) -> Option<&'static AnimationMeta> { animations().iter().find(|a| a.id == id) }
pub fn playbooks() -> &'static std::collections::BTreeMap<String, Vec<PlaybookPage>> { &playbooks_file().playbooks }
pub fn lab_lessons() -> &'static std::collections::BTreeMap<String, LabLesson> { &lab_lessons_file().lessons }
pub fn trainer_tasks(mode: &str) -> Option<&'static Vec<Task>> { trainer_sets_file().sets.get(mode) }
pub fn marathons() -> &'static MarathonsFile { marathons_file() }
pub fn marathon_mode(id: &str) -> Option<&'static MarathonMode> { marathons_file().modes.iter().find(|m| m.id == id) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_yaml_assets_parse_and_validate() {
        assert_eq!(app_config().app.name, "Lattice");
        assert_eq!(topics_file().topics.len(), 12);
        assert_eq!(curated_tasks().len(), 36);
        assert_eq!(templates().len(), 57);
        assert_eq!(calculus_units().len(), 7);
        assert_eq!(deep_lessons().len(), 18);
        assert_eq!(paths().len(), 7);
        assert_eq!(presets().len(), 11);
        assert_eq!(trainers().len(), 6);
        assert_eq!(animations().len(), 14);
        assert_eq!(marathons().modes.len(), 9);
        assert_eq!(marathons().durations.len(), 3);
        assert_eq!(playbooks().len(), 9);
        assert_eq!(lab_lessons().len(), 7);
        for mode in ["forge", "systems", "matrix", "numberline"] {
            assert_eq!(trainer_tasks(mode).map(|t| t.len()), Some(4), "trainer set {mode}");
        }
    }
    #[test]
    fn inline_checks_cover_all_lessons() {
        for lesson in deep_lessons() {
            let ids = inline_check_ids(&lesson.id);
            assert_eq!(ids.len(), 2, "lesson {} inline checks", lesson.id);
        }
    }
    #[test]
    fn every_template_has_required_fields_and_topic() {
        for t in templates() {
            assert!(!t.id.is_empty());
            assert!(!t.prompt.is_empty(), "{} prompt", t.id);
            assert!(!t.answer.is_empty(), "{} answer", t.id);
            assert!(!t.hints.is_empty(), "{} hints", t.id);
            assert!(!t.solution.is_empty(), "{} solution", t.id);
        }
    }
}
