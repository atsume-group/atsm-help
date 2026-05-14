//! `POST /webhook/manual-reload` — GitHub webhook that re-syncs manual content
//! after a merge to the `kitting-manuals` repo.
//!
//! The raw body is verified against `WEBHOOK_SECRET` with HMAC-SHA256
//! (`X-Hub-Signature-256`) before anything else happens. A bad or missing
//! signature is a flat `401` — no reload, no information leak.

use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::{infrastructure::content::webhook_verify, presentation::state::AppState};

pub async fn reload(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
    let signature = headers
        .get("x-hub-signature-256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();

    if !webhook_verify::verify(state.config.webhook_secret.as_bytes(), &body, signature) {
        state.metrics.record_webhook_rejected();
        tracing::warn!("manual-reload webhook rejected — invalid signature");
        return (StatusCode::UNAUTHORIZED, "invalid signature").into_response();
    }

    match state.content.reload(state.manual_source.as_ref()).await {
        Ok(kits) => {
            state.metrics.record_webhook_reload();
            tracing::info!(kits, "manual content reloaded via webhook");
            (StatusCode::OK, format!("reloaded {kits} kit(s)")).into_response()
        }
        Err(e) => {
            tracing::error!(error = %e, "manual reload failed after valid webhook");
            (StatusCode::INTERNAL_SERVER_ERROR, "reload failed").into_response()
        }
    }
}
