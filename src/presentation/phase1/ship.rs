//! Phase 1 — the ship gate (`POST /work/sn/:sn/ship`).
//!
//! When implemented this runs `application::complete_unit`, which only lets a
//! unit through if `domain::poka_yoke::evaluate` passes all 28 steps. Skeleton:
//! returns `501 Not Implemented` until Phase 1.

use crate::error::AppError;

/// `POST /work/sn/:sn/ship`
pub async fn ship() -> AppError {
    AppError::NotImplemented
}
