//! Phase 1 use case — bind a worker and serial together and move a unit from
//! `Registered` to `InProgress`.
//!
//! **Phase 0 scaffold status:** types + signature defined; body returns
//! `NotImplemented`. Phase 1 fills in: load/insert the `Unit`, set
//! `worker_id` + `started_at`, persist via `UnitRepo`, write an `audit_event`.

use crate::domain::ids::{KitId, ManualRef, SerialNo, TenantId, WorkerId};

#[derive(Debug, thiserror::Error)]
pub enum StartUnitError {
    #[error("not implemented yet (Phase 1)")]
    NotImplemented,
    #[error(transparent)]
    Infra(#[from] anyhow::Error),
}

#[derive(Debug, Clone)]
pub struct StartUnitInput {
    pub tenant: TenantId,
    pub sn: SerialNo,
    pub kit_id: KitId,
    pub manual_ref: ManualRef,
    pub worker_id: WorkerId,
}

/// Phase 1 skeleton.
pub struct StartUnit;

impl StartUnit {
    pub async fn execute(&self, _input: StartUnitInput) -> Result<(), StartUnitError> {
        Err(StartUnitError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn phase1_skeleton_reports_not_implemented() {
        let input = StartUnitInput {
            tenant: TenantId::random(),
            sn: SerialNo::new("SN-001").unwrap(),
            kit_id: KitId::new("KIT-A1").unwrap(),
            manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
            worker_id: WorkerId::new("w-0042").unwrap(),
        };
        assert!(matches!(
            StartUnit.execute(input).await,
            Err(StartUnitError::NotImplemented)
        ));
    }
}
