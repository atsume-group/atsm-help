//! Phase 1 — worker work routes. **Skeleton.**
//!
//! The router and every handler signature exist and are wired into the app, so
//! Phase 1 slots in without touching Phase 0 URLs. Handler bodies return
//! `501 Not Implemented` for now. The htmx partials (`phase1/_step_row.html`,
//! `phase1/_ship_btn.html`) exist as template files for Phase 1 to wire up.

pub mod login;
pub mod qr_redeem;
pub mod ship;
pub mod step_check;
pub mod unit_work;

use axum::{
    routing::{get, post},
    Router,
};

use crate::presentation::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login::show).post(login::submit))
        .route("/qr/:token", get(qr_redeem::redeem))
        .route("/sn/:sn", get(unit_work::show))
        .route("/sn/:sn/step/:n", post(step_check::record))
        .route("/sn/:sn/ship", post(ship::ship))
}
