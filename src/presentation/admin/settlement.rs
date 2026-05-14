//! Phase 2 — the settlement view. Skeleton: returns `501 Not Implemented`.
//! Phase 2 is DB-only for now (see `migrations/0003_phase2_settlement.sql` and
//! `domain::settlement`); no UI or API is built yet.

use crate::error::AppError;

/// `GET /admin/settlement`
pub async fn show() -> AppError {
    AppError::NotImplemented
}
