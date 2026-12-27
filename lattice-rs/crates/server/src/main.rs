//! lattice-server — pure Rust axum server:
//!   • YAML REST API (`application/yaml`) for quiz generation, saves, exams & blitz
//!   • static host for the built Dioxus/WASM frontend (`dist/`)
//!   • YAML save persistence (`saves/<profile>.yaml`, versioned revisions)
//!
//! Incoming YAML is extracted through strict typed extractors with explicit
//! body-size and content-type limits; all responses carry security headers.

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Query, Request, State};
use axum::http::header::{
    ALLOW, CACHE_CONTROL, CONTENT_LENGTH, CONTENT_SECURITY_POLICY, CONTENT_TYPE,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
mod save;
use lattice_core::api::*;
use lattice_core::data;
use lattice_core::model::Task;
use lattice_core::save::SAVE_VERSION;
use lattice_engine::blitz::{
    self, AnswerRequest, BlitzErr, BlitzStore, FinishRequest, StartRequest,
};
use lattice_engine::exams::{self, CheckRequest, ExamBank, SubmitRequest};
use save::{parse_save_envelope, read_or_default, validate_profile_id, SaveWrite};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const YAML_TYPE: &str = "application/yaml; charset=utf-8";
const YAML_BODY_LIMIT: usize = 64 * 1024;
const SAVE_BODY_LIMIT: usize = 256 * 1024;
const SECURITY_CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src 'self'; media-src 'self'; worker-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; form-action 'self'";

#[derive(Clone)]
struct AppState {
    bank: Arc<ExamBank>,
    blitz: Arc<Mutex<BlitzStore>>,
    static_dir: Arc<PathBuf>,
    saves_dir: Arc<PathBuf>,
    save_lock: Arc<tokio::sync::Mutex<()>>,
}

#[derive(Serialize)]
struct ExamsList {
    exams: Vec<exams::ExamSummary>,
}

#[derive(serde::Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct SaveQuery {
    profile: Option<String>,
}

/// Typed YAML extractor for API request bodies. Enforces:
/// - `Content-Type` is a YAML media type (`application/yaml`, `text/yaml`, ...)
/// - body <= [`YAML_BODY_LIMIT`] bytes (checked via Content-Length + streaming)
/// - valid UTF-8 + strict typed YAML deserialization
struct Yaml<T>(T);

struct RawYaml<const MAX: usize>(String);

fn is_yaml_content_type(headers: &HeaderMap) -> bool {
    let Some(value) = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let media = value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    matches!(
        media.as_str(),
        "application/yaml" | "application/x-yaml" | "text/yaml" | "text/x-yaml"
    )
}

fn yaml_parse_error(status: StatusCode, msg: impl Into<String>) -> Response {
    err(status, msg)
}

impl<S, const MAX: usize> FromRequest<S> for RawYaml<MAX>
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let _ = state;
        let (parts, body) = req.into_parts();
        if !is_yaml_content_type(&parts.headers) {
            return Err(err(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Content-Type must be application/yaml",
            ));
        }
        if let Some(len) = parts
            .headers
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
        {
            if len > MAX as u64 {
                return Err(err(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    format!("YAML body exceeds the {MAX} byte limit"),
                ));
            }
        }
        let bytes = axum::body::to_bytes(body, MAX).await.map_err(|e| {
            let msg = e.to_string();
            let status = if msg.to_ascii_lowercase().contains("length limit")
                || msg.to_ascii_lowercase().contains("too large")
            {
                StatusCode::PAYLOAD_TOO_LARGE
            } else {
                StatusCode::BAD_REQUEST
            };
            err(status, format!("could not read YAML body: {msg}"))
        })?;
        let text = String::from_utf8(bytes.to_vec())
            .map_err(|_| err(StatusCode::BAD_REQUEST, "YAML body must be valid UTF-8"))?;
        Ok(RawYaml(text))
    }
}

impl<S, T> FromRequest<S> for Yaml<T>
where
    S: Send + Sync,
    T: serde::de::DeserializeOwned,
{
    type Rejection = Response;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let RawYaml(text) = RawYaml::<YAML_BODY_LIMIT>::from_request(req, state).await?;
        if text.trim().is_empty() {
            return Err(yaml_parse_error(
                StatusCode::BAD_REQUEST,
                "empty YAML request body",
            ));
        }
        let value = serde_yaml_ng::from_str::<T>(&text).map_err(|e| {
            yaml_parse_error(
                StatusCode::BAD_REQUEST,
                format!("invalid YAML request body: {e}"),
            )
        })?;
        Ok(Yaml(value))
    }
}

fn err(status: StatusCode, msg: impl Into<String>) -> Response {
    let body = serde_yaml_ng::to_string(&ErrorResponse::new(msg))
        .unwrap_or_else(|_| "error: internal serialization failure\n".into());
    Response::builder()
        .status(status)
        .header(CONTENT_TYPE, YAML_TYPE)
        .header(CACHE_CONTROL, "no-store")
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn yaml_ok<T: Serialize>(value: &T) -> Response {
    match serde_yaml_ng::to_string(value) {
        Ok(body) => Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, YAML_TYPE)
            .header(CACHE_CONTROL, "no-store")
            .body(Body::from(body))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(e) => err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("YAML serialization failed: {e}"),
        ),
    }
}

fn api_error(e: BlitzErr) -> Response {
    err(
        StatusCode::from_u16(e.status).unwrap_or(StatusCode::BAD_REQUEST),
        e.message,
    )
}

fn exam_error((status, message): (u16, String)) -> Response {
    err(
        StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
        message,
    )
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

async fn quiz_generate(Yaml(req): Yaml<QuizGenerateRequest>) -> Response {
    if let Err(e) = req.validate() {
        return err(StatusCode::BAD_REQUEST, e);
    }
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
    match serde_yaml_ng::to_string(value) {
        Ok(body) => Response::builder()
            .status(status)
            .header(CONTENT_TYPE, YAML_TYPE)
            .header(CACHE_CONTROL, "no-store")
            .body(Body::from(body))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        Err(e) => err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("YAML serialization failed: {e}"),
        ),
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

async fn post_save(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SaveQuery>,
    RawYaml(body): RawYaml<SAVE_BODY_LIMIT>,
) -> Response {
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
        Ok(SaveWrite::Written {
            envelope,
            path,
            bytes,
        }) => yaml_ok(&SaveResponse {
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
    yaml_ok(&ExamsList {
        exams: state.bank.summaries(),
    })
}

async fn exams_get(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    match state.bank.get(&id) {
        Some(exam) => yaml_ok(&ExamBank::public_exam(exam)),
        None => err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'.")),
    }
}

async fn exams_check(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Yaml(req): Yaml<CheckRequest>,
) -> Response {
    let Some(exam) = state.bank.get(&id) else {
        return err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'."));
    };
    match exams::check_question(exam, req) {
        Ok(resp) => yaml_ok(&resp),
        Err(e) => exam_error(e),
    }
}

async fn exams_submit(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Yaml(req): Yaml<SubmitRequest>,
) -> Response {
    let Some(exam) = state.bank.get(&id) else {
        return err(StatusCode::NOT_FOUND, format!("No exam with id '{id}'."));
    };
    yaml_ok(&exams::build_report(exam, req))
}

async fn blitz_start(
    State(state): State<Arc<AppState>>,
    Yaml(req): Yaml<StartRequest>,
) -> Response {
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => {
            return err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "blitz engine lock poisoned",
            )
        }
    };
    match store.start(req) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

async fn blitz_answer(
    State(state): State<Arc<AppState>>,
    Yaml(req): Yaml<AnswerRequest>,
) -> Response {
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => {
            return err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "blitz engine lock poisoned",
            )
        }
    };
    match store.answer(req) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

async fn blitz_finish(
    State(state): State<Arc<AppState>>,
    Yaml(req): Yaml<FinishRequest>,
) -> Response {
    let mut store = match state.blitz.lock() {
        Ok(s) => s,
        Err(_) => {
            return err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "blitz engine lock poisoned",
            )
        }
    };
    match store.finish(&req.session_id) {
        Ok(r) => yaml_ok(&r),
        Err(e) => api_error(e),
    }
}

fn static_error(status: StatusCode, code: &str, message: &str) -> Response {
    let mut response = err(status, message);
    response.headers_mut().insert(
        HeaderName::from_static("x-error-code"),
        HeaderValue::from_str(code).unwrap_or(HeaderValue::from_static("error")),
    );
    response
}

async fn static_handler(State(state): State<Arc<AppState>>, method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        let mut response = static_error(
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
            "Method not allowed",
        );
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static("GET, HEAD"));
        return response;
    }
    let raw = uri.path().trim_start_matches('/');
    let rel = if raw.is_empty() { "index.html" } else { raw };
    let Some(decoded) = percent_decode(rel) else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    if decoded.contains('\0') || decoded.contains('\\') || decoded.chars().any(|c| c.is_control()) {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    }
    let rel_path = std::path::Path::new(&decoded);
    if rel_path
        .components()
        .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    }
    if rel_path
        .components()
        .next()
        .map(|c| c.as_os_str().to_string_lossy().starts_with('.'))
        .unwrap_or(true)
    {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    }
    let candidate = state.static_dir.join(rel_path);
    // Canonicalize and verify containment so symlinks can never escape dist/.
    let Ok(canonical) = tokio::fs::canonicalize(&candidate).await else {
        return static_error(StatusCode::NOT_FOUND, "not_found", "Not found");
    };
    if !canonical.starts_with(state.static_dir.as_ref()) {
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
        .body(Body::from(bytes))
        .unwrap_or_else(|_| {
            static_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "Response error",
            )
        })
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

fn resolve_static_dir(cli: &Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli {
        return p.clone();
    }
    if let Ok(v) = std::env::var("LATTICE_DIST") {
        return PathBuf::from(v);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("dist").exists() {
            return cwd.join("dist");
        }
        if cwd.join("lattice-rs/dist").exists() {
            return cwd.join("lattice-rs/dist");
        }
    }
    PathBuf::from("dist")
}

fn resolve_saves_dir(cli: &Option<PathBuf>) -> PathBuf {
    if let Some(p) = cli {
        return p.clone();
    }
    if let Ok(v) = std::env::var("LATTICE_SAVES") {
        return PathBuf::from(v);
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("Cargo.toml").exists() && cwd.join("crates").exists() {
            return cwd.join("saves");
        }
        if cwd.join("lattice-rs").exists() {
            return cwd.join("lattice-rs/saves");
        }
    }
    PathBuf::from("saves")
}

async fn validate_static_dir(dir: &PathBuf) -> Result<PathBuf, String> {
    let canonical = tokio::fs::canonicalize(dir).await.map_err(|e| {
        format!(
            "static dist directory {} is not accessible: {e}. Build it with `cargo xtask build`.",
            dir.display()
        )
    })?;
    if !canonical.is_dir() {
        return Err(format!(
            "static dist path {} is not a directory",
            canonical.display()
        ));
    }
    for required in [
        "index.html",
        "boot.js",
        "app.css",
        "lattice-web.js",
        "lattice-web_bg.wasm",
    ] {
        let path = canonical.join(required);
        let meta = tokio::fs::metadata(&path).await.map_err(|e| {
            format!(
                "static asset {required} missing from {}: {e}. Run `cargo xtask build`.",
                canonical.display()
            )
        })?;
        if !meta.is_file() {
            return Err(format!("static asset {required} is not a file"));
        }
    }
    Ok(canonical)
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
            "--port" | "-p" => {
                i += 1;
                port_cli = args.get(i).and_then(|s| s.parse().ok());
            }
            "--host" => {
                i += 1;
                host_cli = args.get(i).cloned();
            }
            "--dist" => {
                i += 1;
                dist_cli = args.get(i).map(PathBuf::from);
            }
            "--saves" => {
                i += 1;
                saves_cli = args.get(i).map(PathBuf::from);
            }
            other => {
                if let Ok(p) = other.parse::<u16>() {
                    port_cli = Some(p);
                }
            }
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

    // Validate all canonical YAML + static assets before binding. No panics in
    // the request path; startup fails with a clear, itemized diagnostic.
    let core_assets = match data::validate_assets() {
        Ok(n) => n,
        Err(errors) => {
            eprintln!("lattice-server: canonical YAML validation failed:");
            for e in errors {
                eprintln!("  - {e}");
            }
            std::process::exit(1);
        }
    };
    let bank = match ExamBank::from_yaml(data::EXAMS_YAML) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("lattice-server: data/exams.yaml failed to load: {e}");
            std::process::exit(1);
        }
    };
    let static_dir = match validate_static_dir(&resolve_static_dir(&dist_cli)).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("lattice-server: {e}");
            std::process::exit(1);
        }
    };
    let saves_dir = resolve_saves_dir(&saves_cli);
    if let Err(e) = tokio::fs::create_dir_all(&saves_dir).await {
        eprintln!(
            "lattice-server: cannot create saves dir {}: {e}",
            saves_dir.display()
        );
        std::process::exit(1);
    }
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
        .layer(DefaultBodyLimit::max(SAVE_BODY_LIMIT))
        .layer(middleware::from_fn(security_headers))
        .with_state(state);
    let addr = format!("{host}:{port}");
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("lattice-server could not bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    println!("lattice-server (Rust + Dioxus edition) → http://{addr}");
    println!(
        "static: {} | saves: {} | exams: {} | assets: {} | API: YAML",
        static_dir.display(),
        saves_dir.display(),
        exams_count,
        core_assets
    );
    if let Err(e) = axum::serve(listener, app).await {
        eprintln!("server error: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_media_types_are_accepted_and_json_is_rejected() {
        let mut h = HeaderMap::new();
        assert!(!is_yaml_content_type(&h));
        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/yaml"));
        assert!(is_yaml_content_type(&h));
        h.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/yaml; charset=utf-8"),
        );
        assert!(is_yaml_content_type(&h));
        h.insert(CONTENT_TYPE, HeaderValue::from_static("text/yaml"));
        assert!(is_yaml_content_type(&h));
        h.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        assert!(!is_yaml_content_type(&h));
    }

    #[test]
    fn percent_decode_rejects_bad_sequences() {
        assert_eq!(percent_decode("a%20b").as_deref(), Some("a b"));
        assert_eq!(percent_decode("a%2"), None);
        assert_eq!(percent_decode("%GG"), None);
    }

    #[test]
    fn typed_yaml_rejects_unknown_fields() {
        let ok: QuizGenerateRequest =
            serde_yaml_ng::from_str("topic: mixed\nlevel: 2\ncount: 5\n").expect("valid request");
        assert!(ok.validate().is_ok());
        let err = serde_yaml_ng::from_str::<QuizGenerateRequest>("topic: mixed\nbogus: 1\n");
        assert!(err.is_err(), "unknown fields must be rejected");
        let bad = QuizGenerateRequest {
            count: Some(999),
            ..Default::default()
        };
        assert!(bad.validate().is_err());
    }
}
