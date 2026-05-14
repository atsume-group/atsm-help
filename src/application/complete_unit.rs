//! Phase 1 use case — the ship gate. Runs `domain::poka_yoke::evaluate` over
//! every recorded check; only a unit that passes may transition to `ShipReady`.
//!
//! **Phase 0 scaffold status:** types + signature defined; body returns
//! `NotImplemented`. The poka-yoke rule it will call is already implemented and
//! fully tested in `domain::poka_yoke`.

use crate::domain::{
    ids::{SerialNo, TenantId},
    poka_yoke::{PokaYokeError, ShipReadiness},
};

#[derive(Debug, thiserror::Error)]
pub enum CompleteUnitError {
    #[error("not implemented yet (Phase 1)")]
    NotImplemented,
    #[error(transparent)]
    PokaYoke(#[from] PokaYokeError),
    #[error(transparent)]
    Infra(#[from] anyhow::Error),
}

#[derive(Debug, Clone)]
pub struct CompleteUnitInput {
    pub tenant: TenantId,
    pub sn: SerialNo,
}

/// Phase 1 skeleton.
pub struct CompleteUnit;

impl CompleteUnit {
    pub async fn execute(
        &self,
        _input: CompleteUnitInput,
    ) -> Result<ShipReadiness, CompleteUnitError> {
        Err(CompleteUnitError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn phase1_skeleton_reports_not_implemented() {
        let input = CompleteUnitInput {
            tenant: TenantId::random(),
            sn: SerialNo::new("SN-001").unwrap(),
        };
        assert!(matches!(
            CompleteUnit.execute(input).await,
            Err(CompleteUnitError::NotImplemented)
        ));
    }
}
