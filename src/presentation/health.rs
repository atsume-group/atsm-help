//! Operational endpoints: `/healthz` (liveness), `/readyz` (readiness),
//! `/metrics` (Prometheus).

use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
};

use crate::presentation::state::AppState;

/// Liveness — the process is up and the event loop is responsive.
pub async fn healthz() -> &'static str {
    "ok"
}

/// Readiness — the process can serve real traffic: manual content is loaded and
/// the database answers.
pub async fn readyz(State(state): State<AppState>) -> impl IntoResponse {
    let content_ok = state.content.kit_count() > 0;
    let db_ok = sqlx::query("SELECT 1").execute(&state.db).await.is_ok();

    if content_ok && db_ok {
        (StatusCode::OK, "ready").into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            format!("not ready (content={content_ok}, db={db_ok})"),
        )
            .into_response()
    }
}

/// Prometheus metrics exposition.
pub async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    (
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        state.metrics.render(),
    )
}
