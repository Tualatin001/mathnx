//! Lattice Rust backend — axum API for marathon blitzes and the Exam Hall,
//! plus static hosting for the zero-build frontend.

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lattice_engine::{blitz, exams};
use lattice_engine::blitz::{
    AnswerRequest, AnswerResponse, BlitzErr, BlitzStore, BlitzSummary, FinishRequest, StartRequest,
    StartResponse,
};
use lattice_engine::exams::{
    CheckRequest, CheckResponse, ExamBank, ExamReport, PublicExam, SubmitRequest,
};
use serde_json::{json, Value};
use std::path::{Component, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct AppState {
    bank: Arc<ExamBank>,
    blitz: Arc<Mutex<BlitzStore>>,
    static_root: Arc<PathBuf>,
}

type ApiError = (StatusCode, Json<Value>);

fn api_error(status: u16, message: impl Into<String>) -> ApiError {
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(json!({ "error": message.into() })),
    )
}

fn blitz_error(err: BlitzErr) -> ApiError {
    api_error(err.status, err.message)
}

async fn health(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "service": "lattice-rust",
        "version": env!("CARGO_PKG_VERSION"),
        "exams": state.bank.summaries().len(),
        "blitz_modes": blitz::BLITZ_MODES,
    }))
}

async fn blitz_start(State(state): State<AppState>, Json(req): Json<StartRequest>) -> Result<Json<StartResponse>, ApiError> {
    let mut store = state.blitz.lock().map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.start(req).map(Json).map_err(blitz_error)
}

async fn blitz_answer(State(state): State<AppState>, Json(req): Json<AnswerRequest>) -> Result<Json<AnswerResponse>, ApiError> {
    let mut store = state.blitz.lock().map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.answer(req).map(Json).map_err(blitz_error)
}

async fn blitz_finish(State(state): State<AppState>, Json(req): Json<FinishRequest>) -> Result<Json<BlitzSummary>, ApiError> {
    let mut store = state.blitz.lock().map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.finish(&req.session_id).map(Json).map_err(blitz_error)
}

async fn exams_list(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "exams": state.bank.summaries() }))
}

async fn exams_get(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<PublicExam>, ApiError> {
    let exam = state.bank.get(&id).ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
    Ok(Json(ExamBank::public_exam(exam)))
}

async fn exams_check(State(state): State<AppState>, Path(id): Path<String>, Json(req): Json<CheckRequest>) -> Result<Json<CheckResponse>, ApiError> {
    let exam = state.bank.get(&id).ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
    exams::check_question(exam, req)
        .map(Json)
        .map_err(|(status, msg)| api_error(status, msg))
}

async fn exams_submit(State(state): State<AppState>, Path(id): Path<String>, Json(req): Json<SubmitRequest>) -> Result<Json<ExamReport>, ApiError> {
    let exam = state.bank.get(&id).ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
    Ok(Json(exams::build_report(exam, req)))
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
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

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(CONTENT_TYPE, "text/plain; charset=utf-8")],
        "Not found",
    )
        .into_response()
}

async fn static_handler(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return (StatusCode::METHOD_NOT_ALLOWED, "Method not allowed").into_response();
    }
    let raw_path = uri.path().trim_start_matches('/');
    let rel = if raw_path.is_empty() { "index.html" } else { raw_path };
    let Some(decoded) = percent_decode(rel) else {
        return not_found();
    };
    if decoded.contains('\0') || decoded.contains('\\') {
        return not_found();
    }
    let rel_path = std::path::Path::new(&decoded);
    let mut components = rel_path.components();
    let first_ok = match components.next() {
        Some(Component::Normal(first)) => {
            let first = first.to_string_lossy();
            !first.starts_with('.') && !matches!(first.as_ref(), "server" | "src" | "target" | "tools" | "aux")
        }
        _ => false,
    };
    let rest_ok = components.all(|c| matches!(c, Component::Normal(_)));
    if !first_ok || !rest_ok {
        return not_found();
    }
    let file_path = state.static_root.join(rel_path);
    let meta = match tokio::fs::metadata(&file_path).await {
        Ok(m) if m.is_file() => m,
        _ => return not_found(),
    };
    if method == Method::HEAD {
        let mime = mime_guess::from_path(&file_path).first_or_octet_stream();
        return Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime.as_ref())
            .header(CACHE_CONTROL, "no-store, max-age=0")
            .body(Body::empty())
            .unwrap_or_else(|_| not_found());
    }
    let bytes = match tokio::fs::read(&file_path).await {
        Ok(b) => b,
        Err(_) => return not_found(),
    };
    let mime = mime_guess::from_path(&file_path).first_or_octet_stream();
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, mime.as_ref())
        .header(CACHE_CONTROL, "no-store, max-age=0")
        .header("X-Content-Type-Options", "nosniff")
        .header("Content-Length", meta.len().to_string())
        .body(Body::from(bytes))
        .unwrap_or_else(|_| not_found())
}

fn resolve_static_root() -> PathBuf {
    if let Ok(v) = std::env::var("LATTICE_STATIC") {
        return PathBuf::from(v);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("index.html").exists() {
            return cwd;
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().map(|p| p.to_path_buf()).unwrap_or(manifest)
}

#[tokio::main]
async fn main() {
    let arg_port = std::env::args().nth(1).and_then(|s| s.parse::<u16>().ok());
    let port = arg_port
        .or_else(|| std::env::var("PORT").ok().and_then(|s| s.parse::<u16>().ok()))
        .unwrap_or(4173);
    let static_root = resolve_static_root();
    let bank = ExamBank::from_yaml(include_str!("../../lattice-rs/data/exams.yaml"))
        .expect("canonical lattice-rs/data/exams.yaml is valid");
    let exams_count = bank.summaries().len();

    let state = AppState {
        bank: Arc::new(bank),
        blitz: Arc::new(Mutex::new(BlitzStore::new())),
        static_root: Arc::new(static_root.clone()),
    };

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/blitz/start", post(blitz_start))
        .route("/api/blitz/answer", post(blitz_answer))
        .route("/api/blitz/finish", post(blitz_finish))
        .route("/api/exams", get(exams_list))
        .route("/api/exams/{id}", get(exams_get))
        .route("/api/exams/{id}/check", post(exams_check))
        .route("/api/exams/{id}/submit", post(exams_submit))
        .fallback(static_handler)
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("Lattice could not bind {addr}: {err}");
            eprintln!("Is another server already using port {port}? Try: cargo run --manifest-path server/Cargo.toml --release -- {next}", next = port + 1);
            std::process::exit(1);
        }
    };
    println!("Lattice (Rust API + static host) → http://127.0.0.1:{port}");
    println!("Static root: {}", static_root.display());
    println!("Exams loaded: {exams_count}");
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("Server error: {err}");
    }
}
