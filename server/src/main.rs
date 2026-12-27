//! Lattice Rust backend — axum API for marathon blitzes and the Exam Hall,
//! plus static hosting for the zero-build frontend.
//!
//! Security posture: typed JSON extractors with a 64 KiB body limit, an
//! allow-listed static file handler that canonicalizes paths/symlinks, CSP and
//! hardening headers on every response, and structured JSON errors.

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Request, State};
use axum::http::header::{
    ALLOW, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_SECURITY_POLICY, CONTENT_TYPE,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use lattice_engine::blitz::{
    self, AnswerRequest, AnswerResponse, BlitzErr, BlitzStore, BlitzSummary, FinishRequest,
    StartRequest, StartResponse,
};
use lattice_engine::exams::{
    self, CheckRequest, CheckResponse, ExamBank, ExamReport, PublicExam, SubmitRequest,
};
use serde_json::{json, Value};
use std::path::{Component, PathBuf};
use std::sync::{Arc, Mutex};

const JSON_BODY_LIMIT: usize = 64 * 1024;
const SECURITY_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; media-src 'self'; worker-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; form-action 'self'";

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

fn api_error_code(status: StatusCode, code: &str, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(json!({
            "error": message.into(),
            "code": code,
            "status": status.as_u16(),
        })),
    )
}

fn blitz_error(err: BlitzErr) -> ApiError {
    let status = StatusCode::from_u16(err.status).unwrap_or(StatusCode::BAD_REQUEST);
    (
        status,
        Json(json!({
            "error": err.message,
            "code": "blitz_error",
            "status": status.as_u16(),
        })),
    )
}

/// Strict typed JSON request extractor: media type check, body-size limit and
/// structured errors (all failures serialize as JSON, never plain text).
struct ApiJson<T>(T);

fn is_json_content_type(headers: &HeaderMap) -> bool {
    let Some(value) = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let media = value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    media == "application/json" || media.ends_with("+json")
}

impl<S, T> FromRequest<S> for ApiJson<T>
where
    S: Send + Sync,
    T: serde::de::DeserializeOwned,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let _ = state;
        let (parts, body) = req.into_parts();
        if !is_json_content_type(&parts.headers) {
            return Err(api_error_code(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
                "Content-Type must be application/json",
            ));
        }
        if let Some(len) = parts
            .headers
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
        {
            if len > JSON_BODY_LIMIT as u64 {
                return Err(api_error_code(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "payload_too_large",
                    format!("JSON body exceeds the {JSON_BODY_LIMIT} byte limit"),
                ));
            }
        }
        let bytes = axum::body::to_bytes(body, JSON_BODY_LIMIT)
            .await
            .map_err(|e| {
                let msg = e.to_string();
                let lower = msg.to_ascii_lowercase();
                if lower.contains("length limit") || lower.contains("too large") {
                    api_error_code(
                        StatusCode::PAYLOAD_TOO_LARGE,
                        "payload_too_large",
                        format!("JSON body exceeds the {JSON_BODY_LIMIT} byte limit"),
                    )
                } else {
                    api_error_code(
                        StatusCode::BAD_REQUEST,
                        "invalid_body",
                        format!("could not read JSON body: {msg}"),
                    )
                }
            })?;
        let value = serde_json::from_slice::<T>(&bytes).map_err(|e| {
            api_error_code(
                StatusCode::BAD_REQUEST,
                "invalid_json",
                format!("invalid JSON request body: {e}"),
            )
        })?;
        Ok(ApiJson(value))
    }
}

fn apply_security_headers(response: &mut Response) {
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(SECURITY_CSP),
    );
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        HeaderName::from_static("cross-origin-resource-policy"),
        HeaderValue::from_static("same-origin"),
    );
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut response = next.run(req).await;
    apply_security_headers(&mut response);
    response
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

async fn blitz_start(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<StartRequest>,
) -> Result<Json<StartResponse>, ApiError> {
    let mut store = state
        .blitz
        .lock()
        .map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.start(req).map(Json).map_err(blitz_error)
}

async fn blitz_answer(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<AnswerRequest>,
) -> Result<Json<AnswerResponse>, ApiError> {
    let mut store = state
        .blitz
        .lock()
        .map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.answer(req).map(Json).map_err(blitz_error)
}

async fn blitz_finish(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<FinishRequest>,
) -> Result<Json<BlitzSummary>, ApiError> {
    let mut store = state
        .blitz
        .lock()
        .map_err(|_| api_error(500, "Blitz engine lock poisoned"))?;
    store.finish(&req.session_id).map(Json).map_err(blitz_error)
}

async fn exams_list(State(state): State<AppState>) -> Json<Value> {
    Json(json!({ "exams": state.bank.summaries() }))
}

async fn exams_get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PublicExam>, ApiError> {
    let exam = state
        .bank
        .get(&id)
        .ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
    Ok(Json(ExamBank::public_exam(exam)))
}

async fn exams_check(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiJson(req): ApiJson<CheckRequest>,
) -> Result<Json<CheckResponse>, ApiError> {
    let exam = state
        .bank
        .get(&id)
        .ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
    exams::check_question(exam, req)
        .map(Json)
        .map_err(|(status, msg)| api_error(status, msg))
}

async fn exams_submit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiJson(req): ApiJson<SubmitRequest>,
) -> Result<Json<ExamReport>, ApiError> {
    let exam = state
        .bank
        .get(&id)
        .ok_or_else(|| api_error(404, format!("No exam with id '{id}'.")))?;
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

fn static_error(status: StatusCode, code: &str, message: &str) -> Response {
    let body = json!({
        "error": message,
        "code": code,
        "status": status.as_u16(),
    });
    let mut response = (status, Json(body)).into_response();
    response.headers_mut().insert(
        CACHE_CONTROL,
        HeaderValue::from_static("no-store, max-age=0"),
    );
    if status == StatusCode::METHOD_NOT_ALLOWED {
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static("GET, HEAD"));
    }
    response
}

/// Static root is an explicit allow-list: only the original zero-build app's
/// public files are served. Everything else (including `lattice-rs/`, source,
/// configs, tests, docs and dotfiles) returns a structured 404.
fn static_rel_path(decoded: &str) -> Option<PathBuf> {
    let rel = if decoded.is_empty() {
        "index.html"
    } else {
        decoded
    };
    if rel.contains('%')
        || rel.contains('\0')
        || rel.contains('\\')
        || rel.chars().any(|c| c.is_control())
    {
        return None;
    }
    let path = std::path::Path::new(rel);
    let mut components = path.components();
    let first = match components.next() {
        Some(Component::Normal(first)) => first.to_string_lossy().to_string(),
        _ => return None,
    };
    if first == "index.html" {
        if components.next().is_some() {
            return None;
        }
        return Some(PathBuf::from("index.html"));
    }
    if !matches!(first.as_str(), "js" | "css" | "assets") {
        return None;
    }
    let mut clean = PathBuf::from(&first);
    for comp in components {
        match comp {
            Component::Normal(part) => {
                let part = part.to_string_lossy();
                if part.starts_with('.') {
                    return None;
                }
                clean.push(part.as_ref());
            }
            _ => return None,
        }
    }
    Some(clean)
}

async fn static_handler(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return static_error(
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
            "Method not allowed",
        );
    }
    let raw_path = uri.path().trim_start_matches('/');
    let Some(decoded) = percent_decode(raw_path) else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    let Some(rel_path) = static_rel_path(&decoded) else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    let candidate = state.static_root.join(&rel_path);
    // Canonicalize and verify containment so symlinks cannot escape the root.
    let Ok(canonical) = tokio::fs::canonicalize(&candidate).await else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    if !canonical.starts_with(state.static_root.as_ref()) {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    }
    // Re-apply the public allow-list to the canonical target so a symlink
    // inside js/ cannot point at README.md, lattice-rs/, or another private file
    // that happens to live under the repository root.
    let Ok(canonical_rel) = canonical.strip_prefix(state.static_root.as_ref()) else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    let canonical_rel_str = canonical_rel.to_string_lossy().replace('\\', "/");
    if static_rel_path(&canonical_rel_str).is_none() {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    }
    let meta = match tokio::fs::metadata(&canonical).await {
        Ok(m) if m.is_file() => m,
        _ => return static_error(StatusCode::NOT_FOUND, "not_found", "Not found"),
    };
    let mime = mime_guess::from_path(&canonical).first_or_octet_stream();
    if method == Method::HEAD {
        return Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime.as_ref())
            .header(CACHE_CONTROL, "no-store, max-age=0")
            .header(CONTENT_LENGTH, meta.len().to_string())
            .body(Body::empty())
            .unwrap_or_else(|_| {
                static_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal",
                    "Response error",
                )
            });
    }
    let bytes = match tokio::fs::read(&canonical).await {
        Ok(b) => b,
        Err(_) => return static_error(StatusCode::NOT_FOUND, "not_found", "Not found"),
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, mime.as_ref())
        .header(CACHE_CONTROL, "no-store, max-age=0")
        .header(CONTENT_LENGTH, meta.len().to_string())
        .body(Body::from(bytes))
        .unwrap_or_else(|_| {
            static_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "Response error",
            )
        })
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
    manifest
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or(manifest)
}

#[tokio::main]
async fn main() {
    let arg_port = std::env::args().nth(1).and_then(|s| s.parse::<u16>().ok());
    let port = arg_port
        .or_else(|| {
            std::env::var("PORT")
                .ok()
                .and_then(|s| s.parse::<u16>().ok())
        })
        .unwrap_or(4173);

    // Validate canonical YAML assets before binding.
    if let Err(errors) = lattice_core::data::validate_assets() {
        eprintln!("lattice-rust: canonical YAML validation failed:");
        for e in errors {
            eprintln!("  - {e}");
        }
        std::process::exit(1);
    }
    let bank = match ExamBank::from_yaml(lattice_core::data::EXAMS_YAML) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("lattice-rust: data/exams.yaml failed to load: {e}");
            std::process::exit(1);
        }
    };
    let exams_count = bank.summaries().len();

    let raw_static_root = resolve_static_root();
    let static_root = match tokio::fs::canonicalize(&raw_static_root).await {
        Ok(p) if p.is_dir() => p,
        Ok(p) => {
            eprintln!(
                "lattice-rust: static root {} is not a directory",
                p.display()
            );
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!(
                "lattice-rust: static root {} is not accessible: {e}",
                raw_static_root.display()
            );
            std::process::exit(1);
        }
    };
    if !static_root.join("index.html").is_file() {
        eprintln!(
            "lattice-rust: static root {} is missing index.html",
            static_root.display()
        );
        std::process::exit(1);
    }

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
        .layer(DefaultBodyLimit::max(JSON_BODY_LIMIT))
        .layer(middleware::from_fn(security_headers))
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("Lattice could not bind {addr}: {err}");
            eprintln!(
                "Is another server already using port {port}? Try: cargo run --manifest-path server/Cargo.toml --release -- {next}",
                next = port + 1
            );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_allowlist_blocks_private_paths() {
        assert_eq!(static_rel_path(""), Some(PathBuf::from("index.html")));
        assert_eq!(
            static_rel_path("index.html"),
            Some(PathBuf::from("index.html"))
        );
        assert_eq!(
            static_rel_path("js/app.js"),
            Some(PathBuf::from("js/app.js"))
        );
        assert_eq!(
            static_rel_path("assets/fonts/manrope.woff2"),
            Some(PathBuf::from("assets/fonts/manrope.woff2"))
        );
        for blocked in [
            "lattice-rs/Cargo.toml",
            "lattice-rs/dist/index.html",
            "server/src/main.rs",
            "target/debug/lattice-server",
            "tools/lattice-tui/Cargo.toml",
            "aux/README.md",
            "tests/quiz.test.mjs",
            "docs/API.md",
            "polymath/index.html",
            "README.md",
            "serve.py",
            "package.json",
            ".git/config",
            "js/../lattice-rs/Cargo.toml",
            "js/%2e%2e/lattice-rs/Cargo.toml",
            "js/.hidden.js",
            "js\\app.js",
            "js/\0.js",
            "css/../server/Cargo.toml",
        ] {
            assert_eq!(static_rel_path(blocked), None, "should block {blocked}");
        }
    }

    #[test]
    fn json_media_type_validation() {
        let mut h = HeaderMap::new();
        assert!(!is_json_content_type(&h));
        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        assert!(is_json_content_type(&h));
        h.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        );
        assert!(is_json_content_type(&h));
        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/yaml"));
        assert!(!is_json_content_type(&h));
    }

    #[test]
    fn unknown_request_fields_are_rejected() {
        assert!(serde_json::from_str::<StartRequest>(r#"{"mode":"gauss","extra":1}"#).is_err());
        assert!(serde_json::from_str::<StartRequest>(r#"{"mode":"gauss"}"#).is_ok());
    }
}
