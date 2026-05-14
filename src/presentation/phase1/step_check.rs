//! Phase 1 — record one step check, returning an htmx partial.
//!
//! When implemented this will: persist the check via `ProgressRepo`, re-run
//! `domain::poka_yoke::evaluate` over all checks, and return the
//! `phase1/_step_row.html` partial together with the updated ship-readiness
//! banner. Skeleton: returns `501 Not Implemented` until Phase 1.

use crate::error::AppError;

/// `POST /work/sn/:sn/step/:n`
pub async fn record() -> AppError {
    AppError::NotImplemented
}
