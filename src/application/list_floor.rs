//! Admin use case — list in-progress units for the floor dashboard.
//!
//! **Phase 0 scaffold status:** types + signature defined; body returns
//! `NotImplemented`. Phase 1 fills in: `UnitRepo::list_in_progress` plus a
//! per-unit `ShipReadiness` summary from `domain::poka_yoke`.

use crate::domain::{ids::TenantId, unit::Unit};

#[derive(Debug, thiserror::Error)]
pub enum ListFloorError {
    #[error("not implemented yet (Phase 1)")]
    NotImplemented,
    #[error(transparent)]
    Infra(#[from] anyhow::Error),
}

/// Phase 1 skeleton.
pub struct ListFloor;

impl ListFloor {
    pub async fn execute(&self, _tenant: TenantId) -> Result<Vec<Unit>, ListFloorError> {
        Err(ListFloorError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn phase1_skeleton_reports_not_implemented() {
        assert!(matches!(
            ListFloor.execute(TenantId::random()).await,
            Err(ListFloorError::NotImplemented)
        ));
    }
}
