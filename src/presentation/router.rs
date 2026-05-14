//! Router assembly.
//!
//! `/m/*` is the Phase 0 manual viewer (tenant-PIN gated via the `TenantSession`
//! extractor inside the handlers). `/work/*` and `/admin/*` are nested Phase 1
//! routers — present but skeletal — so Phase 1 slots in without touching Phase 0
//! URLs. Operational endpoints and `/static` are public.

use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;

use crate::presentation::{
    admin, health, landing,
    middleware::{security_headers, trace_id},
    phase0::{manual_view, pin_gate},
    phase1,
    state::AppState,
    webhook,
};

pub fn build(state: AppState) -> Router {
    Router::new()
        // Public — project brief / landing.
        .route("/", get(landing::index))
        // Operational.
        .route("/healthz", get(health::healthz))
        .route("/readyz", get(health::readyz))
        .route("/metrics", get(health::metrics))
        // Phase 0 — tenant PIN gate.
        .route("/pin", get(pin_gate::show).post(pin_gate::submit))
        .route("/logout", post(pin_gate::logout))
        // Phase 0 — manual viewer (gated inside the handlers).
        .route("/m", get(manual_view::kit_index))
        .route("/m/:kit", get(manual_view::view_current))
        .route("/m/:kit/:manual_ref", get(manual_view::view_version))
        // GitHub manual-reload webhook.
        .route("/webhook/manual-reload", post(webhook::reload))
        // Phase 1 — nested skeleton routers.
        .nest("/work", phase1::router())
        .nest("/admin", admin::router())
        // Static assets — vendored, no CDN.
        .nest_service("/static", ServeDir::new("static"))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers::apply,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            trace_id::apply,
        ))
        .with_state(state)
}
