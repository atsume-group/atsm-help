//! Admin routes. **Skeleton.**
//!
//! The Phase 1 dashboard (the `Production.html` design) and audit views land in
//! Phase 1; Phase 2 adds settlement here. The router is wired so those slot in
//! without touching Phase 0.

pub mod audit;
pub mod dashboard;
pub mod settlement;
pub mod worker_demo;

use axum::{routing::get, Router};

use crate::presentation::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(dashboard::show))
        .route("/worker", get(worker_demo::show))
        .route("/audit", get(audit::show))
        .route("/settlement", get(settlement::show))
}
