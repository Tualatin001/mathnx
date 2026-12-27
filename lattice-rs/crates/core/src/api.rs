//! YAML API contracts shared by the Rust server and the Dioxus client.
//! Every request and response is a YAML document (`application/yaml`).

use crate::model::{AppConfig, Task, TopicsFile};
use crate::quiz::{generate_quiz, GenerateRequest};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct QuizGenerateRequest {
    pub topic: Option<String>,
    pub unit: Option<String>,
    pub level: Option<u8>,
    pub count: Option<usize>,
    pub seed: Option<String>,
}

impl QuizGenerateRequest {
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
    pub fn new(msg: impl Into<String>) -> Self { Self { error: msg.into() } }
}

pub fn yaml_ok<T: Serialize>(value: &T) -> Result<String, String> {
    serde_yaml::to_string(value).map_err(|e| e.to_string())
}

pub fn yaml_parse<T: serde::de::DeserializeOwned>(raw: &str) -> Result<T, String> {
    serde_yaml::from_str(raw).map_err(|e| e.to_string())
}
