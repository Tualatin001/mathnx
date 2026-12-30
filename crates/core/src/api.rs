//! YAML API contracts shared by the Rust server and the Dioxus client.
//! Every request and response is a YAML document (`application/yaml`).

use crate::model::{AppConfig, Task, TopicsFile};
use crate::quiz::{generate_quiz, GenerateRequest};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct QuizGenerateRequest {
    pub topic: Option<String>,
    pub unit: Option<String>,
    pub level: Option<u8>,
    pub count: Option<usize>,
    pub seed: Option<String>,
}

impl QuizGenerateRequest {
    /// Strict bounds for YAML API requests (mirrors `openapi.yaml`).
    pub fn validate(&self) -> Result<(), String> {
        if let Some(level) = self.level {
            if !(1..=3).contains(&level) {
                return Err(format!("level must be 1..=3 (got {level})"));
            }
        }
        if let Some(count) = self.count {
            if !(1..=40).contains(&count) {
                return Err(format!("count must be 1..=40 (got {count})"));
            }
        }
        if let Some(topic) = &self.topic {
            if topic.len() > 40 || !crate::data::topics().iter().any(|t| t.id == *topic) {
                return Err(format!("unknown topic '{topic}'"));
            }
        }
        if let Some(unit) = &self.unit {
            if unit.len() > 40 || !crate::data::calculus_units().iter().any(|u| u.id == *unit) {
                return Err(format!("unknown calculus unit '{unit}'"));
            }
        }
        if let Some(seed) = &self.seed {
            if seed.len() > 128 {
                return Err("seed must be at most 128 characters".into());
            }
        }
        Ok(())
    }

    pub fn generate(self) -> Vec<Task> {
        generate_quiz(&GenerateRequest {
            topic: self.topic,
            unit: self.unit,
            level: self.level,
            count: self.count,
            seed: self.seed,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QuizGenerateResponse {
    pub ok: bool,
    pub version: u32,
    pub topic: String,
    pub level: u8,
    pub count: usize,
    pub seed: String,
    pub source: String,
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct HealthResponse {
    pub ok: bool,
    pub service: String,
    pub version: String,
    pub edition: String,
    pub exams: usize,
    pub blitz_modes: Vec<String>,
    pub media_type: String,
    pub yaml: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ConfigResponse {
    pub app: AppConfig,
    pub topics: TopicsFile,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SaveResponse {
    pub ok: bool,
    pub path: String,
    pub version: u32,
    pub revision: u64,
    pub updated_at: u64,
    pub bytes: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ErrorResponse {
    pub error: String,
}

impl ErrorResponse {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { error: msg.into() }
    }
}

pub fn yaml_ok<T: Serialize>(value: &T) -> Result<String, String> {
    serde_yaml_ng::to_string(value).map_err(|e| e.to_string())
}

pub fn yaml_parse<T: serde::de::DeserializeOwned>(raw: &str) -> Result<T, String> {
    serde_yaml_ng::from_str(raw).map_err(|e| e.to_string())
}
