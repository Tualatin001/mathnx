//! Exercise data loading + modding. Canonical banks are the versioned YAML
//! assets in `lattice-rs/data/` (embedded by default). Override the directory
//! with `--data DIR` or `LATTICE_DATA=DIR`; both `.yaml` files and legacy
//! `.json` files are accepted in external directories.

use crate::blitz::BLITZ_MODES;
use crate::exams::ExamBank;
use crate::labs::LabBank;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const EMBEDDED_EXAMS: &str = include_str!("../../../lattice-rs/data/exams.yaml");
pub const EMBEDDED_LABS: &str = include_str!("../../../lattice-rs/data/labs.yaml");
pub const EMBEDDED_PLAYBOOKS: &str = include_str!("../../../lattice-rs/data/playbooks.yaml");

pub const DATA_FILES: [&str; 3] = ["exams.yaml", "labs.yaml", "playbooks.yaml"];
const LEGACY_DATA_FILES: [&str; 3] = ["exams.json", "labs.json", "playbooks.json"];

const PLAYBOOKS_SCHEMA: &str = "lattice.playbooks";
const PLAYBOOKS_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PlaybookPage {
    pub label: String,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct PlaybooksFile {
    #[serde(default)]
    schema: Option<String>,
    #[serde(default)]
    version: Option<u32>,
    playbooks: HashMap<String, Vec<PlaybookPage>>,
}

#[derive(Clone, Debug)]
pub struct Playbooks {
    map: HashMap<String, Vec<PlaybookPage>>,
}

impl Playbooks {
    pub fn from_yaml(raw: &str) -> Result<Self, String> {
        let file: PlaybooksFile =
            serde_yaml_ng::from_str(raw).map_err(|e| format!("playbooks.yaml: {e}"))?;
        match file.schema.as_deref() {
            Some(PLAYBOOKS_SCHEMA) => {}
            Some(other) => return Err(format!("playbooks.yaml: unsupported schema '{other}'")),
            None => return Err("playbooks.yaml: missing schema header".into()),
        }
        match file.version {
            Some(PLAYBOOKS_VERSION) => {}
            Some(other) => return Err(format!("playbooks.yaml: unsupported version {other}")),
            None => return Err("playbooks.yaml: missing version".into()),
        }
        Self::validate(file)
    }

    pub fn from_json(raw: &str) -> Result<Self, String> {
        let file: PlaybooksFile =
            serde_json::from_str(raw).map_err(|e| format!("playbooks.json: {e}"))?;
        Self::validate(file)
    }

    fn validate(file: PlaybooksFile) -> Result<Self, String> {
        let mut errors = Vec::new();
        for mode in BLITZ_MODES {
            match file.playbooks.get(mode) {
                None => errors.push(format!(
                    "playbooks: missing playbook for blitz mode '{mode}'"
                )),
                Some(pages) => {
                    if pages.is_empty() {
                        errors.push(format!("playbooks: playbook '{mode}' has no pages"));
                    }
                    for (i, page) in pages.iter().enumerate() {
                        if page.label.trim().is_empty() {
                            errors.push(format!("playbooks: '{mode}' page {} has no label", i + 1));
                        }
                        if page.lines.iter().all(|l| l.trim().is_empty()) {
                            errors.push(format!(
                                "playbooks: '{mode}' page '{}' is empty",
                                page.label
                            ));
                        }
                    }
                }
            }
        }
        for key in file.playbooks.keys() {
            if !BLITZ_MODES.contains(&key.as_str()) {
                errors.push(format!("playbooks: playbook for unknown mode '{key}'"));
            }
        }
        if errors.is_empty() {
            Ok(Playbooks {
                map: file.playbooks,
            })
        } else {
            Err(errors.join("\n"))
        }
    }

    pub fn pages(&self, mode: &str) -> &[PlaybookPage] {
        self.map.get(mode).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn modes(&self) -> Vec<&str> {
        let mut keys: Vec<&str> = self.map.keys().map(|s| s.as_str()).collect();
        keys.sort();
        keys
    }
}

#[derive(Clone, Debug)]
pub struct DataSet {
    /// External data directory, or `None` when using only embedded defaults.
    pub dir: Option<PathBuf>,
    pub exams: ExamBank,
    pub labs: LabBank,
    pub playbooks: Playbooks,
    /// Where each bank came from ("embedded" or a file path).
    pub sources: HashMap<String, String>,
}

fn read_bank(dir: Option<&Path>, stem: &str, embedded: &str) -> (String, String, bool) {
    if let Some(d) = dir {
        for (ext, legacy) in [("yaml", false), ("json", true)] {
            let path = d.join(format!("{stem}.{ext}"));
            if path.is_file()
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                return (text, path.display().to_string(), !legacy);
            }
        }
    }
    (embedded.to_string(), "embedded".to_string(), true)
}

pub fn resolve_data_dir(cli_data: Option<&Path>) -> Result<Option<PathBuf>, String> {
    if let Some(p) = cli_data {
        if !p.is_dir() {
            return Err(format!(
                "data directory '{}' does not exist or is not a directory",
                p.display()
            ));
        }
        return Ok(Some(p.to_path_buf()));
    }
    if let Ok(env_dir) = std::env::var("LATTICE_DATA")
        && !env_dir.trim().is_empty()
    {
        let p = PathBuf::from(&env_dir);
        if !p.is_dir() {
            return Err(format!("LATTICE_DATA='{}' is not a directory", env_dir));
        }
        return Ok(Some(p));
    }
    let mut candidates = Vec::new();
    candidates.push(PathBuf::from("data"));
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("data"));
        candidates.push(dir.join("../share/lattice/data"));
        candidates.push(dir.join("../../data"));
    }
    for cand in candidates {
        let has_new = DATA_FILES.iter().any(|f| cand.join(f).is_file());
        let has_old = LEGACY_DATA_FILES.iter().any(|f| cand.join(f).is_file());
        if has_new || has_old {
            return Ok(Some(cand));
        }
    }
    Ok(None)
}

impl DataSet {
    pub fn load(cli_data: Option<&Path>) -> Result<Self, String> {
        let dir = resolve_data_dir(cli_data)?;
        Self::load_from(dir)
    }

    pub fn load_from(dir: Option<PathBuf>) -> Result<Self, String> {
        let mut errors = Vec::new();
        let mut sources = HashMap::new();

        let (exams_raw, exams_src, exams_yaml) = read_bank(dir.as_deref(), "exams", EMBEDDED_EXAMS);
        sources.insert("exams".into(), exams_src);
        let exams_res = if exams_yaml {
            ExamBank::from_yaml(&exams_raw)
        } else {
            ExamBank::from_json(&exams_raw)
        };
        let exams = match exams_res {
            Ok(b) => b,
            Err(e) => {
                errors.push(e);
                ExamBank::from_yaml(EMBEDDED_EXAMS).expect("embedded exams.yaml is valid")
            }
        };

        let (labs_raw, labs_src, labs_yaml) = read_bank(dir.as_deref(), "labs", EMBEDDED_LABS);
        sources.insert("labs".into(), labs_src);
        let labs_res = if labs_yaml {
            LabBank::from_yaml(&labs_raw)
        } else {
            LabBank::from_json(&labs_raw)
        };
        let labs = match labs_res {
            Ok(b) => b,
            Err(e) => {
                errors.push(e);
                LabBank::from_yaml(EMBEDDED_LABS).expect("embedded labs.yaml is valid")
            }
        };

        let (pb_raw, pb_src, pb_yaml) = read_bank(dir.as_deref(), "playbooks", EMBEDDED_PLAYBOOKS);
        sources.insert("playbooks".into(), pb_src);
        let pb_res = if pb_yaml {
            Playbooks::from_yaml(&pb_raw)
        } else {
            Playbooks::from_json(&pb_raw)
        };
        let playbooks = match pb_res {
            Ok(b) => b,
            Err(e) => {
                errors.push(e);
                Playbooks::from_yaml(EMBEDDED_PLAYBOOKS).expect("embedded playbooks.yaml is valid")
            }
        };

        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        Ok(DataSet {
            dir,
            exams,
            labs,
            playbooks,
            sources,
        })
    }

    #[cfg(test)]
    pub fn embedded() -> Self {
        DataSet::load_from(None).expect("embedded exercise data is valid")
    }

    /// Cross-bank audit used by `selftest` and the TUI data screen.
    pub fn audit(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.exams.exams().is_empty() {
            errors.push("no exam papers loaded".into());
        }
        if self.labs.labs().is_empty() {
            errors.push("no labs loaded".into());
        }
        for mode in BLITZ_MODES {
            if self.playbooks.pages(mode).is_empty() {
                errors.push(format!("no playbook for mode '{mode}'"));
            }
        }
        let mut ids = HashSet::new();
        for lab in self.labs.labs() {
            if lab.formulas.is_empty() && lab.facts.is_empty() {
                errors.push(format!(
                    "lab '{}' has no reference formulas or facts",
                    lab.id
                ));
            }
            if !ids.insert(lab.id.clone()) {
                errors.push(format!("duplicate lab id '{}'", lab.id));
            }
        }
        errors
    }

    /// Write embedded canonical defaults so the user can edit them.
    pub fn init_dir(dir: &Path, force: bool) -> Result<Vec<PathBuf>, String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create '{}': {e}", dir.display()))?;
        let items = [
            ("exams.yaml", EMBEDDED_EXAMS),
            ("labs.yaml", EMBEDDED_LABS),
            ("playbooks.yaml", EMBEDDED_PLAYBOOKS),
        ];
        let mut written = Vec::new();
        for (name, content) in items {
            let path = dir.join(name);
            if path.exists() && !force {
                return Err(format!(
                    "'{}' already exists (use --force to overwrite)",
                    path.display()
                ));
            }
            std::fs::write(&path, content)
                .map_err(|e| format!("could not write '{}': {e}", path.display()))?;
            written.push(path);
        }
        Ok(written)
    }

    pub fn dir_label(&self) -> String {
        match &self.dir {
            Some(p) => p.display().to_string(),
            None => "embedded defaults".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_data_loads_and_audits_clean() {
        let ds = DataSet::embedded();
        assert!(ds.audit().is_empty(), "{:?}", ds.audit());
        assert_eq!(ds.exams.exams().len(), 7);
        assert_eq!(ds.labs.labs().len(), 7);
        assert_eq!(ds.labs.task_count(), 161);
        assert_eq!(ds.playbooks.pages("gauss").len(), 4);
    }

    #[test]
    fn custom_data_dir_overrides_and_validates() {
        let dir = std::env::temp_dir().join(format!("lattice-data-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let written = DataSet::init_dir(&dir, true).unwrap();
        assert_eq!(written.len(), 3);
        let ds = DataSet::load_from(Some(dir.clone())).unwrap();
        assert_eq!(ds.exams.exams().len(), 7);
        assert!(ds.sources["exams"].contains("exams.yaml"));
        // Corrupt one file and make sure loading reports a readable error.
        std::fs::write(
            dir.join("playbooks.yaml"),
            "schema: lattice.playbooks\nversion: 1\nplaybooks: {}\n",
        )
        .unwrap();
        let err = DataSet::load_from(Some(dir.clone())).err().unwrap();
        assert!(err.contains("missing playbook"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
