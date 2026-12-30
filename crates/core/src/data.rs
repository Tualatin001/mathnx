//! Embedded YAML asset loading. Everything in `data/` and `config/` is compiled
//! into the WASM client, server and CLI.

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
pub const EXAMS_YAML: &str = include_str!("../../../data/exams.yaml");

macro_rules! cached {
    ($fn_name:ident, $ty:ty, $yaml:ident, $schema:expr) => {
        pub fn $fn_name() -> &'static $ty {
            static CELL: OnceLock<$ty> = OnceLock::new();
            CELL.get_or_init(|| parse_or_panic(concat!(stringify!($ty), " YAML"), $yaml, $schema))
        }
    };
}

fn parse_or_panic<T: serde::de::DeserializeOwned>(name: &str, raw: &str, schema: &str) -> T {
    crate::schema::validate_envelope(raw, schema, crate::schema::CURRENT_SCHEMA_VERSION)
        .unwrap_or_else(|e| panic!("{name} schema check failed: {e}"));
    serde_yaml_ng::from_str(raw).unwrap_or_else(|e| panic!("{name} failed to parse: {e}"))
}

/// Raw canonical YAML files keyed by their repo-relative path, used by
/// tests and content tooling to validate schema headers across every asset.
pub fn raw_assets() -> [(&'static str, &'static str); 27] {
    [
        ("config/app.yaml", APP_YAML),
        ("data/config/topics.yaml", TOPICS_YAML),
        ("data/tasks/curated.yaml", CURATED_YAML),
        ("data/tasks/templates.yaml", TEMPLATES_YAML),
        ("data/tasks/trainer_sets.yaml", TRAINER_SETS_YAML),
        (
            "data/tasks/scope.yaml",
            include_str!("../../../data/tasks/scope.yaml"),
        ),
        ("data/courses/calculus_units.yaml", CALC_UNITS_YAML),
        ("data/courses/deep_lessons.yaml", DEEP_LESSONS_YAML),
        ("data/exams.yaml", EXAMS_YAML),
        ("data/labs.yaml", LABS_YAML),
        ("data/lab_lessons.yaml", LAB_LESSONS_YAML),
        ("data/marathons.yaml", MARATHONS_YAML),
        ("data/paths.yaml", PATHS_YAML),
        ("data/playbooks.yaml", PLAYBOOKS_YAML),
        ("data/presets.yaml", PRESETS_YAML),
        ("data/trainers.yaml", TRAINERS_YAML),
        ("data/animations.yaml", ANIMATIONS_YAML),
        (
            "data/trainer_challenges.yaml",
            include_str!("../../../data/trainer_challenges.yaml"),
        ),
        (
            "data/polymath/worlds.yaml",
            include_str!("../../../data/polymath/worlds.yaml"),
        ),
        (
            "data/polymath/lessons.yaml",
            include_str!("../../../data/polymath/lessons.yaml"),
        ),
        (
            "data/polymath/paths.yaml",
            include_str!("../../../data/polymath/paths.yaml"),
        ),
        (
            "data/polymath/sparks.yaml",
            include_str!("../../../data/polymath/sparks.yaml"),
        ),
        (
            "data/polymath/sources.yaml",
            include_str!("../../../data/polymath/sources.yaml"),
        ),
        (
            "data/polymath/elements.yaml",
            include_str!("../../../data/polymath/elements.yaml"),
        ),
        (
            "data/polymath/planets.yaml",
            include_str!("../../../data/polymath/planets.yaml"),
        ),
        (
            "data/polymath/co2.yaml",
            include_str!("../../../data/polymath/co2.yaml"),
        ),
        (
            "data/saves/default.yaml",
            include_str!("../../../data/saves/default.yaml"),
        ),
    ]
}

cached!(app_config, AppConfig, APP_YAML, "lattice.config.app");
cached!(topics_file, TopicsFile, TOPICS_YAML, "lattice.topics");
cached!(
    curated_file,
    CuratedFile,
    CURATED_YAML,
    "lattice.tasks.curated"
);
cached!(
    templates_file,
    TemplatesFile,
    TEMPLATES_YAML,
    "lattice.tasks.templates"
);
cached!(
    calculus_file,
    CalculusFile,
    CALC_UNITS_YAML,
    "lattice.courses.calculus"
);
cached!(
    deep_file,
    DeepFile,
    DEEP_LESSONS_YAML,
    "lattice.courses.deep_lessons"
);
cached!(paths_file, PathsFile, PATHS_YAML, "lattice.paths");
cached!(presets_file, PresetsFile, PRESETS_YAML, "lattice.presets");
cached!(
    trainers_file,
    TrainersFile,
    TRAINERS_YAML,
    "lattice.trainers"
);
cached!(
    animations_file,
    AnimationsFile,
    ANIMATIONS_YAML,
    "lattice.animations"
);
cached!(
    playbooks_file,
    PlaybooksFile,
    PLAYBOOKS_YAML,
    "lattice.playbooks"
);
cached!(
    lab_lessons_file,
    LabLessonsFile,
    LAB_LESSONS_YAML,
    "lattice.lab_lessons"
);
cached!(
    trainer_sets_file,
    TrainerSetsFile,
    TRAINER_SETS_YAML,
    "lattice.tasks.trainer_sets"
);
cached!(
    marathons_file,
    MarathonsFile,
    MARATHONS_YAML,
    "lattice.marathons"
);

pub fn curated_tasks() -> &'static [Task] {
    &curated_file().tasks
}
pub fn templates() -> &'static [TaskTemplate] {
    &templates_file().templates
}
pub fn topics() -> &'static [TopicConfig] {
    &topics_file().topics
}
pub fn topic(id: &str) -> Option<&'static TopicConfig> {
    topics().iter().find(|t| t.id == id)
}
pub fn topic_name(id: &str) -> String {
    topic(id)
        .map(|t| t.name.clone())
        .unwrap_or_else(|| id.to_string())
}
pub fn calculus_units() -> &'static [CalculusUnit] {
    &calculus_file().units
}
pub fn calculus_unit(id: &str) -> Option<&'static CalculusUnit> {
    calculus_units().iter().find(|u| u.id == id)
}
pub fn deep_groups() -> &'static [DeepGroup] {
    &deep_file().groups
}
pub fn deep_lessons() -> Vec<&'static DeepLesson> {
    deep_groups()
        .iter()
        .flat_map(|g| g.lessons.iter())
        .collect()
}
pub fn deep_lesson(id: &str) -> Option<&'static DeepLesson> {
    deep_groups()
        .iter()
        .flat_map(|g| g.lessons.iter())
        .find(|l| l.id == id)
}
pub fn deep_group_for_lesson(id: &str) -> Option<&'static DeepGroup> {
    deep_groups()
        .iter()
        .find(|g| g.lessons.iter().any(|l| l.id == id))
}
pub fn inline_check_ids(lesson_id: &str) -> Vec<String> {
    deep_file()
        .inline_checks
        .get(lesson_id)
        .cloned()
        .unwrap_or_default()
}
pub fn paths() -> &'static [PathDef] {
    &paths_file().paths
}
pub fn path(id: &str) -> Option<&'static PathDef> {
    paths().iter().find(|p| p.id == id)
}
pub fn presets() -> &'static [Preset] {
    &presets_file().presets
}
pub fn preset(id: &str) -> Option<&'static Preset> {
    presets().iter().find(|p| p.id == id)
}
pub fn trainers() -> &'static [Trainer] {
    &trainers_file().trainers
}
pub fn animations() -> &'static [AnimationMeta] {
    &animations_file().animations
}
pub fn animation(id: &str) -> Option<&'static AnimationMeta> {
    animations().iter().find(|a| a.id == id)
}
pub fn playbooks() -> &'static std::collections::BTreeMap<String, Vec<PlaybookPage>> {
    &playbooks_file().playbooks
}
pub fn lab_lessons() -> &'static std::collections::BTreeMap<String, LabLesson> {
    &lab_lessons_file().lessons
}
pub fn trainer_tasks(mode: &str) -> Option<&'static Vec<Task>> {
    trainer_sets_file().sets.get(mode)
}
pub fn marathons() -> &'static MarathonsFile {
    marathons_file()
}
pub fn marathon_mode(id: &str) -> Option<&'static MarathonMode> {
    marathons_file().modes.iter().find(|m| m.id == id)
}

/// Validate every embedded canonical YAML asset at startup (schema header +
/// typed deserialization). Returns the number of checked files, or a list of
/// human-readable failures. Server binaries call this before binding so bad
/// content fails fast with a clear diagnostic instead of panicking mid-request.
pub fn validate_assets() -> Result<usize, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    for (file, raw) in raw_assets() {
        if let Err(e) = crate::schema::validate_file(file, raw) {
            errors.push(e);
        }
    }

    fn typed<T: serde::de::DeserializeOwned>(errors: &mut Vec<String>, file: &str, raw: &str) {
        match serde_yaml_ng::from_str::<T>(raw) {
            Ok(_) => {}
            Err(e) => errors.push(format!("{file}: typed parse failed: {e}")),
        }
    }

    typed::<AppConfig>(&mut errors, "config/app.yaml", APP_YAML);
    typed::<TopicsFile>(&mut errors, "data/config/topics.yaml", TOPICS_YAML);
    typed::<CuratedFile>(&mut errors, "data/tasks/curated.yaml", CURATED_YAML);
    typed::<TemplatesFile>(&mut errors, "data/tasks/templates.yaml", TEMPLATES_YAML);
    typed::<CalculusFile>(
        &mut errors,
        "data/courses/calculus_units.yaml",
        CALC_UNITS_YAML,
    );
    typed::<DeepFile>(
        &mut errors,
        "data/courses/deep_lessons.yaml",
        DEEP_LESSONS_YAML,
    );
    typed::<PathsFile>(&mut errors, "data/paths.yaml", PATHS_YAML);
    typed::<PresetsFile>(&mut errors, "data/presets.yaml", PRESETS_YAML);
    typed::<TrainersFile>(&mut errors, "data/trainers.yaml", TRAINERS_YAML);
    typed::<AnimationsFile>(&mut errors, "data/animations.yaml", ANIMATIONS_YAML);
    typed::<PlaybooksFile>(&mut errors, "data/playbooks.yaml", PLAYBOOKS_YAML);
    typed::<LabLessonsFile>(&mut errors, "data/lab_lessons.yaml", LAB_LESSONS_YAML);
    typed::<TrainerSetsFile>(
        &mut errors,
        "data/tasks/trainer_sets.yaml",
        TRAINER_SETS_YAML,
    );
    typed::<MarathonsFile>(&mut errors, "data/marathons.yaml", MARATHONS_YAML);

    if let Err(e) = crate::labs::LabBank::from_yaml(LABS_YAML) {
        errors.push(format!("data/labs.yaml: {e}"));
    }
    if let Err(e) =
        crate::trainer_challenges::parse(include_str!("../../../data/trainer_challenges.yaml"))
    {
        errors.push(format!("data/trainer_challenges.yaml: {e}"));
    }
    typed::<crate::polymath::WorldsFile>(
        &mut errors,
        "data/polymath/worlds.yaml",
        include_str!("../../../data/polymath/worlds.yaml"),
    );
    typed::<crate::polymath::LessonsFile>(
        &mut errors,
        "data/polymath/lessons.yaml",
        include_str!("../../../data/polymath/lessons.yaml"),
    );
    typed::<crate::polymath::PathsFile>(
        &mut errors,
        "data/polymath/paths.yaml",
        include_str!("../../../data/polymath/paths.yaml"),
    );
    typed::<crate::polymath::SparksFile>(
        &mut errors,
        "data/polymath/sparks.yaml",
        include_str!("../../../data/polymath/sparks.yaml"),
    );
    typed::<crate::polymath::SourcesFile>(
        &mut errors,
        "data/polymath/sources.yaml",
        include_str!("../../../data/polymath/sources.yaml"),
    );
    typed::<crate::polymath::ElementsFile>(
        &mut errors,
        "data/polymath/elements.yaml",
        include_str!("../../../data/polymath/elements.yaml"),
    );
    typed::<crate::polymath::PlanetsFile>(
        &mut errors,
        "data/polymath/planets.yaml",
        include_str!("../../../data/polymath/planets.yaml"),
    );
    typed::<crate::polymath::Co2File>(
        &mut errors,
        "data/polymath/co2.yaml",
        include_str!("../../../data/polymath/co2.yaml"),
    );
    let default_save = include_str!("../../../data/saves/default.yaml");
    if let Err(e) = crate::save::SaveFile::from_yaml_strict(default_save) {
        errors.push(format!("data/saves/default.yaml: {e}"));
    }

    if errors.is_empty() {
        Ok(raw_assets().len())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_asset_validation_accepts_all_canonical_assets() {
        let count = validate_assets().expect("canonical assets should validate");
        assert_eq!(count, 27);
    }

    #[test]
    fn all_canonical_yaml_has_schema_and_version() {
        for (file, raw) in raw_assets() {
            crate::schema::validate_file(file, raw)
                .unwrap_or_else(|e| panic!("schema header check failed: {e}"));
        }
    }

    #[test]
    fn default_save_document_is_a_valid_envelope() {
        let raw = include_str!("../../../data/saves/default.yaml");
        let file = crate::save::SaveFile::from_yaml_strict(raw).unwrap();
        assert_eq!(file.revision, 0);
        assert_eq!(file.save.profile.id, "default");
        assert!(!file.save.has_progress());
    }

    #[test]
    fn all_yaml_assets_parse_and_validate() {
        assert_eq!(app_config().app.name, "Lattice");
        assert_eq!(topics_file().topics.len(), 12);
        assert_eq!(topics_file().counts.procedural, 147);
        assert_eq!(topics_file().counts.curated, 36);
        assert_eq!(topics_file().counts.all, 183);
        assert_eq!(curated_tasks().len(), 36);
        assert_eq!(templates().len(), 57);
        assert_eq!(calculus_units().len(), 7);
        assert_eq!(deep_lessons().len(), 18);
        assert_eq!(paths().len(), 7);
        assert_eq!(presets().len(), 12);
        assert_eq!(trainers().len(), 6);
        assert_eq!(animations().len(), 14);
        assert_eq!(marathons().modes.len(), 9);
        assert_eq!(marathons().durations.len(), 3);
        assert_eq!(playbooks().len(), 9);
        assert_eq!(lab_lessons().len(), 7);
        for mode in ["forge", "systems", "matrix", "numberline"] {
            assert_eq!(
                trainer_tasks(mode).map(|t| t.len()),
                Some(4),
                "trainer set {mode}"
            );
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
