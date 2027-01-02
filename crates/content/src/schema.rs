//! Canonical YAML schema headers and version checks.
//!
//! Every canonical asset in `config/` and `data/` starts
//! with:
//! ```yaml
//! schema: mathnx.<kind>
//! version: 1
//! ```
//! The Rust loaders validate these headers before deserialising so an unsupported
//! future schema/version fails loudly instead of being partially interpreted.

use serde_yaml_ng::Value;

/// Schema version currently supported for every canonical YAML asset.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug)]
pub struct SchemaSpec {
    pub file: &'static str,
    pub schema: &'static str,
}

/// Registry of canonical YAML assets and their expected schema names.
pub const SCHEMA_SPECS: &[SchemaSpec] = &[
    SchemaSpec {
        file: "config/app.yaml",
        schema: "mathnx.config.app",
    },
    SchemaSpec {
        file: "data/config/topics.yaml",
        schema: "mathnx.topics",
    },
    SchemaSpec {
        file: "data/tasks/curated.yaml",
        schema: "mathnx.tasks.curated",
    },
    SchemaSpec {
        file: "data/tasks/templates.yaml",
        schema: "mathnx.tasks.templates",
    },
    SchemaSpec {
        file: "data/tasks/trainer_sets.yaml",
        schema: "mathnx.tasks.trainer_sets",
    },
    SchemaSpec {
        file: "data/tasks/scope.yaml",
        schema: "mathnx.content.scope",
    },
    SchemaSpec {
        file: "data/courses/calculus_units.yaml",
        schema: "mathnx.courses.calculus",
    },
    SchemaSpec {
        file: "data/courses/deep_lessons.yaml",
        schema: "mathnx.courses.deep_lessons",
    },
    SchemaSpec {
        file: "data/exams.yaml",
        schema: "mathnx.exams",
    },
    SchemaSpec {
        file: "data/labs.yaml",
        schema: "mathnx.labs",
    },
    SchemaSpec {
        file: "data/lab_lessons.yaml",
        schema: "mathnx.lab_lessons",
    },
    SchemaSpec {
        file: "data/marathons.yaml",
        schema: "mathnx.marathons",
    },
    SchemaSpec {
        file: "data/paths.yaml",
        schema: "mathnx.paths",
    },
    SchemaSpec {
        file: "data/playbooks.yaml",
        schema: "mathnx.playbooks",
    },
    SchemaSpec {
        file: "data/presets.yaml",
        schema: "mathnx.presets",
    },
    SchemaSpec {
        file: "data/trainers.yaml",
        schema: "mathnx.trainers",
    },
    SchemaSpec {
        file: "data/animations.yaml",
        schema: "mathnx.animations",
    },
    SchemaSpec {
        file: "data/trainer_challenges.yaml",
        schema: "mathnx.trainer_challenges",
    },
    SchemaSpec {
        file: "data/polymath/worlds.yaml",
        schema: "mathnx.polymath.worlds",
    },
    SchemaSpec {
        file: "data/polymath/lessons.yaml",
        schema: "mathnx.polymath.lessons",
    },
    SchemaSpec {
        file: "data/polymath/paths.yaml",
        schema: "mathnx.polymath.paths",
    },
    SchemaSpec {
        file: "data/polymath/sparks.yaml",
        schema: "mathnx.polymath.sparks",
    },
    SchemaSpec {
        file: "data/polymath/sources.yaml",
        schema: "mathnx.polymath.sources",
    },
    SchemaSpec {
        file: "data/polymath/elements.yaml",
        schema: "mathnx.polymath.elements",
    },
    SchemaSpec {
        file: "data/polymath/planets.yaml",
        schema: "mathnx.polymath.planets",
    },
    SchemaSpec {
        file: "data/polymath/co2.yaml",
        schema: "mathnx.polymath.co2",
    },
    SchemaSpec {
        file: "data/saves/default.yaml",
        schema: "mathnx.save",
    },
];

pub fn expected_schema_for(file: &str) -> Option<&'static str> {
    SCHEMA_SPECS
        .iter()
        .find(|s| s.file == file)
        .map(|s| s.schema)
}

/// Validate a raw YAML envelope against an expected schema name/version.
pub fn validate_envelope(
    raw: &str,
    expected_schema: &str,
    expected_version: u32,
) -> Result<(), String> {
    let value: Value = serde_yaml_ng::from_str(raw).map_err(|e| format!("invalid YAML: {e}"))?;
    let map = value
        .as_mapping()
        .ok_or_else(|| "top-level YAML value must be a mapping".to_string())?;
    let schema_key = Value::String("schema".into());
    let version_key = Value::String("version".into());
    let schema = map
        .get(&schema_key)
        .and_then(Value::as_str)
        .ok_or_else(|| "missing or non-string 'schema' header".to_string())?;
    let version = map
        .get(&version_key)
        .and_then(Value::as_u64)
        .ok_or_else(|| "missing or non-integer 'version' header".to_string())?;
    if schema != expected_schema {
        return Err(format!(
            "unsupported schema '{schema}' (expected '{expected_schema}')"
        ));
    }
    if version != expected_version as u64 {
        return Err(format!(
            "unsupported schema version {version} (supported: {expected_version})"
        ));
    }
    Ok(())
}

/// Validate a raw YAML asset using its registered file path.
pub fn validate_file(file: &str, raw: &str) -> Result<(), String> {
    let expected =
        expected_schema_for(file).ok_or_else(|| format!("no schema registered for '{file}'"))?;
    validate_envelope(raw, expected, CURRENT_SCHEMA_VERSION).map_err(|e| format!("{file}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_wrong_or_future_headers() {
        assert!(validate_envelope("a: 1\n", "mathnx.topics", 1).is_err());
        assert!(validate_envelope("schema: wrong\nversion: 1\n", "mathnx.topics", 1).is_err());
        assert!(
            validate_envelope("schema: mathnx.topics\nversion: 1\n", "mathnx.topics", 1).is_ok()
        );
        assert!(
            validate_envelope("schema: mathnx.topics\nversion: 2\n", "mathnx.topics", 1).is_err()
        );
        assert!(
            validate_envelope("schema: mathnx.topics\nversion: nope\n", "mathnx.topics", 1)
                .is_err()
        );
    }
}
