//! Phase 1 use case — record a worker's check of one manual step, then
//! re-evaluate the poka-yoke gate.
//!
//! **Phase 0 scaffold status:** the use-case trait, the input/output types, and
//! the method signature are defined and wired into the router. The body
//! intentionally returns `NotImplemented` — the real implementation lands in
//! Phase 1 (persist the check via `ProgressRepo`, reload all checks + the
//! manual, run `domain::poka_yoke::evaluate`, return the readiness).

use async_trait::async_trait;
use time::OffsetDateTime;

use crate::domain::{
    ids::{SerialNo, StepNo, TenantId, WorkerId},
    poka_yoke::{PokaYokeError, ShipReadiness},
    progress::Evidence,
};

#[derive(Debug, thiserror::Error)]
pub enum RecordCheckError {
    #[error("not implemented yet (Phase 1)")]
    NotImplemented,
    #[error(transparent)]
    PokaYoke(#[from] PokaYokeError),
    #[error(transparent)]
    Infra(#[from] anyhow::Error),
}

/// Everything needed to record one step check.
#[derive(Debug, Clone)]
pub struct RecordCheckInput {
    pub tenant: TenantId,
    pub sn: SerialNo,
    pub step_no: StepNo,
    pub worker_id: WorkerId,
    pub checked_at: OffsetDateTime,
    pub evidence: Vec<Evidence>,
}

/// Persist a step check and return the unit's updated ship readiness.
#[async_trait]
pub trait RecordCheckUseCase: Send + Sync {
    async fn execute(&self, input: RecordCheckInput) -> Result<ShipReadiness, RecordCheckError>;
}

/// Phase 1 skeleton implementation.
pub struct RecordCheck;

#[async_trait]
impl RecordCheckUseCase for RecordCheck {
    async fn execute(&self, _input: RecordCheckInput) -> Result<ShipReadiness, RecordCheckError> {
        Err(RecordCheckError::NotImplemented)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ids::{SerialNo, StepNo};

    #[tokio::test]
    async fn phase1_skeleton_reports_not_implemented() {
        let input = RecordCheckInput {
            tenant: TenantId::random(),
            sn: SerialNo::new("SN-001").unwrap(),
            step_no: StepNo::new(1).unwrap(),
            worker_id: WorkerId::new("w-0042").unwrap(),
            checked_at: OffsetDateTime::UNIX_EPOCH,
            evidence: vec![],
        };
        assert!(matches!(
            RecordCheck.execute(input).await,
            Err(RecordCheckError::NotImplemented)
        ));
    }
}
