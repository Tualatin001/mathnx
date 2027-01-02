//! Versioned YAML save persistence: explicit envelope validation, optimistic
//! revision conflict detection, per-profile files and async atomic writes.

use mathnx_content::save::{slugify_profile, SaveData, SaveFile, SAVE_SCHEMA, SAVE_VERSION};
use serde_yaml_ng::Value;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Result of a save write attempt.
pub enum SaveWrite {
    Written {
        envelope: SaveFile,
        path: PathBuf,
        bytes: usize,
    },
    Conflict(SaveFile),
}

/// Parse an explicit `SaveFile` envelope. Bare `SaveData` documents and
/// malformed/missing headers are rejected with actionable errors.
pub fn parse_save_envelope(raw: &str) -> Result<SaveFile, String> {
    if raw.trim().is_empty() {
        return Err("empty YAML body for save".into());
    }
    let value: Value =
        serde_yaml_ng::from_str(raw).map_err(|e| format!("invalid save YAML: {e}"))?;
    let map = value
        .as_mapping()
        .ok_or_else(|| "save body must be a YAML mapping".to_string())?;
    const REQUIRED: [&str; 5] = ["schema", "version", "revision", "updated_at", "save"];
    for key in REQUIRED {
        if !map.contains_key(Value::String(key.to_string())) {
            return Err(format!(
                "expected explicit SaveFile envelope with top-level '{key}' (bare SaveData is not accepted)"
            ));
        }
    }
    for key in map.keys() {
        let Some(name) = key.as_str() else {
            return Err("save envelope keys must be strings".into());
        };
        if !REQUIRED.contains(&name) {
            return Err(format!("unknown top-level save envelope field '{name}'"));
        }
    }
    let file: SaveFile =
        serde_yaml_ng::from_str(raw).map_err(|e| format!("invalid save envelope: {e}"))?;
    file.validate()?;
    if file.schema != SAVE_SCHEMA {
        return Err(format!("save schema must be '{SAVE_SCHEMA}'"));
    }
    if file.version != SAVE_VERSION {
        return Err(format!("save version {} is unsupported", file.version));
    }
    Ok(file)
}

pub fn validate_profile_id(raw: Option<&str>) -> Result<String, String> {
    let raw = raw.map(str::trim).filter(|s| !s.is_empty());
    match raw {
        None => Ok("default".into()),
        Some(raw) => {
            let slug = slugify_profile(raw);
            if raw != slug || raw.len() > 40 {
                return Err(format!(
                    "invalid profile id '{raw}': use lowercase ASCII letters, digits, '-' or '_' (max 40 chars)"
                ));
            }
            Ok(slug)
        }
    }
}

pub fn save_path(dir: &Path, profile: &str) -> PathBuf {
    dir.join(format!("{profile}.yaml"))
}

/// Read an envelope for a profile. New files are `<profile>.yaml`; the legacy
/// single-file `profile.yaml` is read for the default profile until overwritten.
pub async fn read_envelope(dir: &Path, profile: &str) -> Result<Option<SaveFile>, String> {
    let primary = save_path(dir, profile);
    let legacy = dir.join("profile.yaml");
    let path = match tokio::fs::try_exists(&primary).await {
        Ok(true) => Some(primary),
        Ok(false) if profile == "default" => match tokio::fs::try_exists(&legacy).await {
            Ok(true) => Some(legacy),
            _ => None,
        },
        _ => None,
    };
    let Some(path) = path else { return Ok(None) };
    let raw = tokio::fs::read_to_string(&path)
        .await
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let file = SaveFile::from_yaml(&raw)
        .map_err(|e| format!("saved YAML {} is corrupt: {e}", path.display()))?;
    Ok(Some(file))
}

pub async fn read_or_default(dir: &Path, profile: &str) -> Result<SaveFile, String> {
    if let Some(file) = read_envelope(dir, profile).await? {
        return Ok(file);
    }
    let mut save = SaveData::default();
    save.profile.id = profile.to_string();
    Ok(SaveFile::new(save))
}

pub async fn write_envelope(
    dir: &Path,
    profile: &str,
    incoming: SaveFile,
) -> Result<SaveWrite, String> {
    incoming.validate()?;
    let current = read_envelope(dir, profile).await?;
    let current_rev = current.as_ref().map(|f| f.revision).unwrap_or(0);
    if incoming.revision < current_rev {
        let Some(mut file) = current else {
            return Err("save revision conflict, but the stored save could not be read".into());
        };
        // Normalize legacy file metadata on the way out of a conflict.
        file.schema = SAVE_SCHEMA.into();
        file.version = SAVE_VERSION;
        return Ok(SaveWrite::Conflict(file));
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let new_revision = current_rev.max(incoming.revision).saturating_add(1);
    let envelope = SaveFile {
        schema: SAVE_SCHEMA.into(),
        version: SAVE_VERSION,
        revision: new_revision,
        updated_at: now_ms,
        save: incoming.save,
    };
    envelope.validate()?;
    let yaml = serde_yaml_ng::to_string(&envelope)
        .map_err(|e| format!("save serialization failed: {e}"))?;
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|e| format!("cannot create saves dir: {e}"))?;
    let path = save_path(dir, profile);
    let tmp = dir.join(format!(
        "{profile}.yaml.{}.{}.tmp",
        std::process::id(),
        now_ms
    ));
    tokio::fs::write(&tmp, yaml.as_bytes())
        .await
        .map_err(|e| format!("cannot write temp save: {e}"))?;
    tokio::fs::rename(&tmp, &path)
        .await
        .map_err(|e| format!("cannot finalize save write: {e}"))?;
    // One successful save supersedes the legacy single-file layout.
    if profile == "default" {
        let legacy = dir.join("profile.yaml");
        if tokio::fs::try_exists(&legacy).await.unwrap_or(false) {
            let _ = tokio::fs::remove_file(&legacy).await;
        }
    }
    Ok(SaveWrite::Written {
        envelope,
        path,
        bytes: yaml.len(),
    })
}

/// Helper for tests: canonical profile filename.
#[cfg(test)]
pub fn profile_filename(profile: &str) -> String {
    format!("{profile}.yaml")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mathnx-save-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn envelope_parser_rejects_bare_save_and_bad_headers() {
        let bare = SaveData::default().to_yaml();
        let err = parse_save_envelope(&bare).unwrap_err();
        assert!(err.contains("expected explicit SaveFile envelope"), "{err}");

        let file = SaveFile::new(SaveData::default());
        let ok = parse_save_envelope(&file.to_yaml()).unwrap();
        assert_eq!(ok.schema, "mathnx.save");

        let mut wrong_schema = SaveFile::new(SaveData::default());
        wrong_schema.schema = "wrong".into();
        assert!(parse_save_envelope(&wrong_schema.to_yaml()).is_err());

        let mut wrong_version = SaveFile::new(SaveData::default());
        wrong_version.version = 9;
        assert!(parse_save_envelope(&wrong_version.to_yaml()).is_err());
    }

    #[test]
    fn profile_ids_are_validated() {
        assert_eq!(validate_profile_id(None).unwrap(), "default");
        assert_eq!(validate_profile_id(Some("default")).unwrap(), "default");
        assert_eq!(validate_profile_id(Some("alice_2")).unwrap(), "alice_2");
        assert!(validate_profile_id(Some("../escape")).is_err());
        assert!(validate_profile_id(Some("Alice")).is_err());
        assert_eq!(profile_filename("default"), "default.yaml");
    }

    #[tokio::test]
    async fn revision_conflict_and_profile_isolation() {
        let dir = temp_dir("rev");
        let s = SaveData {
            xp: 10,
            ..Default::default()
        };
        let incoming = SaveFile::new(s).with_meta(0, 100);
        let SaveWrite::Written { envelope, path, .. } =
            write_envelope(&dir, "default", incoming.clone())
                .await
                .unwrap()
        else {
            panic!("expected write");
        };
        assert_eq!(path, dir.join("default.yaml"));
        assert_eq!(envelope.revision, 1);
        assert!(envelope.updated_at > 0);

        // Stale base revision conflicts and returns the current server envelope.
        let SaveWrite::Conflict(current) = write_envelope(&dir, "default", incoming).await.unwrap()
        else {
            panic!("expected conflict");
        };
        assert_eq!(current.revision, 1);
        assert_eq!(current.save.xp, 10);
        assert_eq!(parse_save_envelope(&current.to_yaml()).unwrap().revision, 1);

        // Advancing past the server revision succeeds.
        let next = SaveData {
            xp: 25,
            ..Default::default()
        };
        let SaveWrite::Written {
            envelope: second, ..
        } = write_envelope(&dir, "default", SaveFile::new(next).with_meta(2, 200))
            .await
            .unwrap()
        else {
            panic!("expected second write");
        };
        assert_eq!(second.revision, 3);
        assert_eq!(second.save.xp, 25);
        assert_eq!(read_or_default(&dir, "default").await.unwrap().save.xp, 25);

        // A second profile has its own independent file and revision.
        let mut other = SaveData::default();
        other.profile.id = "alice".into();
        other.xp = 7;
        let SaveWrite::Written {
            envelope: third, ..
        } = write_envelope(&dir, "alice", SaveFile::new(other))
            .await
            .unwrap()
        else {
            panic!("expected alice write");
        };
        assert_eq!(third.revision, 1);
        assert_eq!(read_or_default(&dir, "default").await.unwrap().save.xp, 25);
        assert_eq!(read_or_default(&dir, "alice").await.unwrap().save.xp, 7);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn legacy_profile_file_is_read_and_superseded() {
        let dir = temp_dir("legacy");
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let old = SaveData {
            xp: 42,
            ..Default::default()
        };
        let legacy_yaml = format!(
            "version: 1\nsaved_at:\n  unix: 1\nsave:\n{}",
            serde_yaml_ng::to_string(&old)
                .unwrap()
                .lines()
                .map(|l| format!("  {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        tokio::fs::write(dir.join("profile.yaml"), legacy_yaml)
            .await
            .unwrap();
        let loaded = read_or_default(&dir, "default").await.unwrap();
        assert_eq!(loaded.save.xp, 42);
        let incoming = SaveData {
            xp: 43,
            ..Default::default()
        };
        let _ = write_envelope(&dir, "default", SaveFile::new(incoming))
            .await
            .unwrap();
        assert!(!tokio::fs::try_exists(dir.join("profile.yaml"))
            .await
            .unwrap());
        assert!(tokio::fs::try_exists(dir.join("default.yaml"))
            .await
            .unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
