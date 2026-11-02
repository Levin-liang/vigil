use std::net::TcpListener;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::core::{Core, CoreError};
use crate::model::TaskLevel;

pub const DEFAULT_PORT: u16 = 47653;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterRequest {
    #[serde(default)]
    client_name: String,
    #[serde(default)]
    client_version: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BeginTaskRequest {
    session_id: String,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    level: Option<TaskLevel>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionRequest {
    session_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StatusQuery {
    session_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HealthResponse {
    ok: bool,
    version: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionResponse {
    session_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorPayload {
    code: String,
    message: String,
}

struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
}

impl ApiError {
    fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "UNAUTHORIZED",
            message: "Missing or invalid bridge token.".into(),
        }
    }
}

impl From<CoreError> for ApiError {
    fn from(error: CoreError) -> Self {
        let status = match &error {
            CoreError::SessionNotFound | CoreError::TaskNotFound => StatusCode::NOT_FOUND,
            CoreError::LowBattery { .. } => StatusCode::CONFLICT,
            CoreError::InvalidArgument(_) => StatusCode::BAD_REQUEST,
        };
        Self {
            status,
            code: error.code(),
            message: error.message(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(json!({
            "error": ErrorPayload {
                code: self.code.to_string(),
                message: self.message,
            }
        }));
        (self.status, body).into_response()
    }
}

pub fn bind(preferred: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", preferred)).or_else(|_| TcpListener::bind(("127.0.0.1", 0)))
}

pub fn spawn(listener: TcpListener, core: Arc<Core>) {
    let _ = listener.set_nonblocking(true);
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
        {
            Ok(runtime) => runtime,
            Err(error) => {
                eprintln!("vigil: failed to start IPC runtime: {error}");
                return;
            }
        };
        runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::from_std(listener) {
                Ok(listener) => listener,
                Err(error) => {
                    eprintln!("vigil: failed to adopt IPC listener: {error}");
                    return;
                }
            };
            let router = router(core);
            if let Err(error) = axum::serve(listener, router).await {
                eprintln!("vigil: IPC server stopped: {error}");
            }
        });
    });
}

fn router(core: Arc<Core>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/sessions", post(register))
        .route("/v1/sessions/:id/heartbeat", post(heartbeat))
        .route("/v1/sessions/:id", delete(close_session))
        .route("/v1/tasks", post(begin_task))
        .route("/v1/tasks/end-all", post(end_all_tasks))
        .route("/v1/tasks/:id/end", post(end_task))
        .route("/v1/status", get(status))
        .with_state(core)
}

fn authorize(core: &Core, headers: &HeaderMap) -> Result<(), ApiError> {
    let expected = format!("Bearer {}", core.token);
    match headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
    {
        Some(value) if value == expected => Ok(()),
        _ => Err(ApiError::unauthorized()),
    }
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        version: env!("CARGO_PKG_VERSION"),
    })
}

async fn register(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<SessionResponse>, ApiError> {
    authorize(&core, &headers)?;
    let session_id = core.register_session(&request.client_name, request.client_version.as_deref());
    Ok(Json(SessionResponse { session_id }))
}

async fn heartbeat(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    authorize(&core, &headers)?;
    core.heartbeat(&id)?;
    Ok(Json(json!({ "ok": true })))
}

async fn close_session(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    authorize(&core, &headers)?;
    let ended = core.close_session(&id)?;
    Ok(Json(json!({ "ended": ended })))
}

async fn begin_task(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Json(request): Json<BeginTaskRequest>,
) -> Result<Json<crate::model::TaskStarted>, ApiError> {
    authorize(&core, &headers)?;
    let started = core.begin_task(&request.session_id, request.label, request.level)?;
    Ok(Json(started))
}

async fn end_task(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(request): Json<SessionRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    authorize(&core, &headers)?;
    let active = core.end_task(&request.session_id, &id)?;
    Ok(Json(json!({ "activeCount": active })))
}

async fn end_all_tasks(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Json(request): Json<SessionRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    authorize(&core, &headers)?;
    let ended = core.end_all_tasks(&request.session_id)?;
    Ok(Json(json!({ "ended": ended })))
}

async fn status(
    State(core): State<Arc<Core>>,
    headers: HeaderMap,
    Query(query): Query<StatusQuery>,
) -> Result<Json<crate::model::AgentStatus>, ApiError> {
    authorize(&core, &headers)?;
    let status = core.agent_status(&query.session_id)?;
    Ok(Json(status))
}
