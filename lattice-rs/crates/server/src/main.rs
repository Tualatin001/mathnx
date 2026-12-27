//! lattice-server — pure Rust axum server:
//!   • YAML REST API (`application/yaml`) for quiz generation, saves, exams & blitz
//!   • static host for the built Dioxus/WASM frontend (`dist/`)
//!   • YAML save persistence (`saves/<profile>.yaml`, versioned revisions)

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
mod save;
use save::{parse_save_envelope, read_or_default, validate_profile_id, SaveWrite};
use lattice_engine::blitz::{self, AnswerRequest, BlitzErr, BlitzStore, FinishRequest, StartRequest};
use lattice_core::api::*;
use lattice_engine::exams::{self, CheckRequest, ExamBank, SubmitRequest};
use lattice_core::data;
use lattice_core::model::Task;
use lattice_core::save::SAVE_VERSION;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const YAML_TYPE: &str = "application/yaml; charset=utf-8";

#[derive(Clone)]
struct AppState {
    bank: Arc<ExamBank>,
    blitz: Arc<Mutex<BlitzStore>>,
    static_dir: Arc<PathBuf>,
    saves_dir: Arc<PathBuf>,
    save_lock: Arc<tokio::sync::Mutex<()>>,
}

#[derive(Serialize)]
struct ExamsList { exams: Vec<exams::ExamSummary> }

#[derive(serde::Deserialize, Default)]
struct SaveQuery { profile: Option<String> }

fn err(status: StatusCode, msg: impl Into<String>) -> Response {
    let body = serde_yaml::to_string(&ErrorResponse::new(msg)).unwrap_or_else(|_| "error: unknown\n".into());
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, YAML_TYPE)
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn yaml_ok<T: Serialize>(value: &T) -> Response {
    match serde_yaml::to_string(value) {
        Ok(body) => Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, YAML_TYPE)
            .header(CACHE_CONTROL, "no-store")
            .body(Body::from(body))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, format!("YAML serialization failed: {e}")),
    }
}

fn parse_yaml<T: serde::de::DeserializeOwned>(body: &str, what: &str) -> Result<T, Response> {
    if body.trim().is_empty() {
        return Err(err(StatusCode::BAD_REQUEST, format!("empty YAML body for {what}")));
    }
    serde_yaml::from_str::<T>(body).map_err(|e| err(StatusCode::BAD_REQUEST, format!("invalid YAML {what}: {e}")))
}

fn api_error(e: BlitzErr) -> Response {
    err(StatusCode::from_u16(e.status).unwrap_or(StatusCode::BAD_REQUEST), e.message)
}

fn exam_error((status, message): (u16, String)) -> Response {
    err(StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST), message)
}

async fn health(State(state): State<Arc<AppState>>) -> Response {
    let cfg = data::app_config();
    yaml_ok(&HealthResponse {
        ok: true,
        service: "lattice-server".into(),
        version: cfg.app.version.clone(),
        edition: cfg.app.edition.clone(),
        exams: state.bank.summaries().len(),
        blitz_modes: blitz::BLITZ_MODES.iter().map(|s| s.to_string()).collect(),
        media_type: "application/yaml".into(),
        yaml: true,
    })
}

async fn get_config() -> Response {
    yaml_ok(&ConfigResponse {
        app: data::app_config().clone(),
        topics: data::topics_file().clone(),
    })
}

async fn get_topics() -> Response {
    yaml_ok(data::topics_file())
}

async fn get_openapi() -> Response {
    let body = include_str!("../../../api/openapi.yaml");
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, YAML_TYPE)
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn quiz_generate(body: String) -> Response {
    let req: QuizGenerateRequest = if body.trim().is_empty() {
        QuizGenerateRequest::default()
    } else {
        match parse_yaml::<QuizGenerateRequest>(&body, "quiz request") {
            Ok(r) => r,
            Err(resp) => return resp,
        }
    };
    let topic = req.topic.clone().unwrap_or_else(|| "mixed".into());
    let level = req.level.unwrap_or(2);
    let seed = req.seed.clone().unwrap_or_else(|| "lattice".into());
    let tasks: Vec<Task> = req.generate();
    yaml_ok(&QuizGenerateResponse {
        ok: true,
        version: 1,
        topic,
        level,
        count: tasks.len(),
        seed,
        source: "yaml-api:lattice-core::quiz".into(),
        tasks,
    })
}

fn yaml_status<T: Serialize>(status: StatusCode, value: &T) -> Response {
    match serde_yaml::to_string(value) {
        Ok(body) => Response::builder()
            .status(status)
            .header(CONTENT_TYPE, YAML_TYPE)
            .header(CACHE_CONTROL, "no-store")
            .body(Body::from(body))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, format!("YAML serialization failed: {e}")),
    }
}

async fn get_save(State(state): State<Arc<AppState>>, Query(query): Query<SaveQuery>) -> Response {
    let profile = match validate_profile_id(query.profile.as_deref()) {
        Ok(p) => p,
        Err(e) => return err(StatusCode::BAD_REQUEST, e),
    };
    let _guard = state.save_lock.lock().await;
    match read_or_default(&state.saves_dir, &profile).await {
        Ok(file) => yaml_ok(&file),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn post_save(State(state): State<Arc<AppState>>, Query(query): Query<SaveQuery>, body: String) -> Response {
    let profile = match validate_profile_id(query.profile.as_deref()) {
        Ok(p) => p,
        Err(e) => return err(StatusCode::BAD_REQUEST, e),
    };
    let incoming = match parse_save_envelope(&body) {
        Ok(file) => file,
        Err(e) => return err(StatusCode::BAD_REQUEST, e),
    };
    let _guard = state.save_lock.lock().await;
    match save::write_envelope(&state.saves_dir, &profile, incoming).await {
        Ok(SaveWrite::Written { envelope, path, bytes }) => yaml_ok(&SaveResponse {
            ok: true,
            path: path.display().to_string(),
            version: SAVE_VERSION,
            revision: envelope.revision,
            updated_at: envelope.updated_at,
            bytes,
        }),
        Ok(SaveWrite::Conflict(current)) => yaml_status(StatusCode::CONFLICT, &current),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, e),
    }
}

async fn exams_list(State(state): State<Arc<AppState>>) -> Response {
    yaml_ok(&ExamsList { exams: state.bank.summaries() })
}

async fn exams_get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    match state.bank.get(&id) {
        Some(exam) => yaml_ok(&ExamBank::public_exam(exam)),
        None => err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'.")),
    }
}

async fn exams_check(State(state): State<Arc<AppState>>, Path(id): Path<String>, body: String) -> Response {
    let Some(exam) = state.bank.get(&id) else {
        return err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'."));
    };
    let req: CheckRequest = match parse_yaml(&body, "exam check request") {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    match exams::check_question(exam, req) {
        Ok(resp) => yaml_ok(&resp),
        Err(e) => exam_error(e),
    }
}

async fn exams_submit(State(state): State<Arc<AppState>>, Path(id): Path<String>, body: String) -> Response {
    let Some(exam) = state.bank.get(&id) else {
        return err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'."));
    };
    let req: SubmitRequest = match parse_yaml(&body, "exam submit request") {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    yaml_ok(&exams::build_report(exam, req))
}

async fn blitz_start(State(state): State<Arc<AppState>>, body: String) -> Response {
    let req: StartRequest = match parse_yaml(&body, "blitz start request") {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => return err(StatusCode::INTERNAL_SERVER_ERROR, "blitz engine lock poisoned"),
    };
    match store.start(req) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

async fn blitz_answer(State(state): State<Arc<AppState>>, body: String) -> Response {
    let req: AnswerRequest = match parse_yaml(&body, "blitz answer request") {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => return err(StatusCode::INTERNAL_SERVER_ERROR, "blitz engine lock poisoned"),
    };
    match store.answer(req) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

async fn blitz_finish(State(state): State<Arc<AppState>>, body: String) -> Response {
    let req: FinishRequest = match parse_yaml(&body, "blitz finish request") {
        Ok(r) => r,
        Err(resp) => return resp,
    };
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => return err(StatusCode::INTERNAL_SERVER_ERROR, "blitz engine lock poisoned"),
    };
    match store.finish(&req.session_id) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, [(CONTENT_TYPE, "text/plain; charset=utf-8")], "Not found").into_response()
}

async fn static_handler(State(state): State<Arc<AppState>>, method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "Method not allowed").into_response();
    }
    let raw = uri.path().trim_start_matches('/');
    let rel = if raw.is_empty() { "index.html" } else { raw };
    // percent decode
    let decoded = match percent_decode(rel) { Some(d) => d, None => return not_found() };
    if decoded.contains('\0') || decoded.contains('\\') { return not_found(); }
    let rel_path = std::path::Path::new(&decoded);
    if rel_path.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return not_found();
    }
    let file_path = state.static_dir.join(rel_path);
    let bytes = match tokio::fs::read(&file_path).await { Ok(b) => b, Err(_) => return not_found() };
    let mime = mime_guess::from_path(&file_path).first_or_octet_stream();
    if method == Method::HEAD {
        return Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime.as_ref())
            .header(CACHE_CONTROL, "no-store, max-age=0")
            .body(Body::empty())
            .unwrap_or_else(|_| not_found());
    }
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, mime.as_ref())
        .header(CACHE_CONTROL, "no-store, max-age=0")
        .header("X-Content-Type-Options", "nosniff")
        .body(Body::from(bytes))
        .unwrap_or_else(|_| not_found())
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() { return None; }
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            out.push((hi * 16 + lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn resolve_static_dir(cli: &Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli { return p.clone(); }
    if let Ok(v) = std::env::var("LATTICE_DIST") { return PathBuf::from(v); }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("dist").exists() { return cwd.join("dist"); }
        if cwd.join("lattice-rs/dist").exists() { return cwd.join("lattice-rs/dist"); }
    }
    PathBuf::from("dist")
}

fn resolve_saves_dir(cli: &Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli { return p.clone(); }
    if let Ok(v) = std::env::var("LATTICE_SAVES") { return PathBuf::from(v); }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("Cargo.toml").exists() && cwd.join("crates").exists() { return cwd.join("saves"); }
        if cwd.join("lattice-rs").exists() { return cwd.join("lattice-rs/saves"); }
    }
    PathBuf::from("saves")
}

#[tokio::main]
async fn main() {
    let mut port_cli: Option<u16> = None;
    let mut host_cli: Option<String> = None;
    let mut dist_cli: Option<PathBuf> = None;
    let mut saves_cli: Option<PathBuf> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" | "-p" => { i += 1; port_cli = args.get(i).and_then(|s| s.parse().ok()); }
            "--host" => { i += 1; host_cli = args.get(i).cloned(); }
            "--dist" => { i += 1; dist_cli = args.get(i).map(PathBuf::from); }
            "--saves" => { i += 1; saves_cli = args.get(i).map(PathBuf::from); }
            other => { if let Ok(p) = other.parse::<u16>() { port_cli = Some(p); } }
        }
        i += 1;
    }
    let cfg = data::app_config().clone();
    let port = port_cli
        .or_else(|| std::env::var("PORT").ok().and_then(|s| s.parse().ok()))
        .unwrap_or(cfg.server.port);
    let host = host_cli
        .or_else(|| std::env::var("LATTICE_HOST").ok())
        .unwrap_or_else(|| cfg.server.host.clone());
    let static_dir = resolve_static_dir(&dist_cli);
    let saves_dir = resolve_saves_dir(&saves_cli);
    let bank = ExamBank::from_yaml(lattice_core::data::EXAMS_YAML)
        .expect("canonical data/exams.yaml is valid");
    let exams_count = bank.summaries().len();
    let state = Arc::new(AppState {
        bank: Arc::new(bank),
        blitz: Arc::new(Mutex::new(BlitzStore::new())),
        static_dir: Arc::new(static_dir.clone()),
        saves_dir: Arc::new(saves_dir.clone()),
        save_lock: Arc::new(tokio::sync::Mutex::new(())),
    });
    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/config", get(get_config))
        .route("/api/topics", get(get_topics))
        .route("/api/openapi.yaml", get(get_openapi))
        .route("/api/quiz/generate", post(quiz_generate))
        .route("/api/save", get(get_save).post(post_save))
        .route("/api/exams", get(exams_list))
        .route("/api/exams/{id}", get(exams_get))
        .route("/api/exams/{id}/check", post(exams_check))
        .route("/api/exams/{id}/submit", post(exams_submit))
        .route("/api/blitz/start", post(blitz_start))
        .route("/api/blitz/answer", post(blitz_answer))
        .route("/api/blitz/finish", post(blitz_finish))
        .fallback(static_handler)
        .with_state(state);
    let addr = format!("{host}:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => { eprintln!("lattice-server could not bind {addr}: {e}"); std::process::exit(1); }
    };
    println!("lattice-server (Rust + Dioxus edition) → http://{addr}");
    println!("static: {} | saves: {} | exams: {} | API: YAML", static_dir.display(), saves_dir.display(), exams_count);
    if let Err(e) = axum::serve(listener, app).await { eprintln!("server error: {e}"); }
}
