//! Ports — the traits the application layer depends on. Infrastructure provides
//! the adapters (`infrastructure::repository::*`, `infrastructure::time`).
//!
//! Repository methods return `anyhow::Result` for plumbing failures; domain
//! rule violations are surfaced as typed errors by the use cases themselves.

use async_trait::async_trait;

use crate::domain::{
    ids::{KitId, ManualRef, SerialNo, TenantId, WorkerId},
    kit::{Kit, ManualVersion},
    progress::StepCheck,
    unit::Unit,
    worker::Worker,
};

/// Re-exported so use cases can `use ports::Clock` without reaching into domain.
pub use crate::domain::clock::Clock;

/// Read/write access to kits and their versioned manuals.
#[async_trait]
pub trait ManualRepo: Send + Sync {
    /// The currently-published manual version for a kit, if any.
    async fn published_version(
        &self,
        tenant: TenantId,
        kit: &KitId,
    ) -> anyhow::Result<Option<ManualVersion>>;

    /// A specific manual version by git ref, regardless of publish state.
    async fn version(
        &self,
        tenant: TenantId,
        kit: &KitId,
        manual_ref: &ManualRef,
    ) -> anyhow::Result<Option<ManualVersion>>;

    /// Every kit known to a tenant.
    async fn list_kits(&self, tenant: TenantId) -> anyhow::Result<Vec<Kit>>;
}

/// Persistence for units (serial-keyed aggregate roots).
#[async_trait]
pub trait UnitRepo: Send + Sync {
    async fn find(&self, tenant: TenantId, sn: &SerialNo) -> anyhow::Result<Option<Unit>>;
    async fn save(&self, unit: &Unit) -> anyhow::Result<()>;
    async fn list_in_progress(&self, tenant: TenantId) -> anyhow::Result<Vec<Unit>>;
}

/// Persistence for step checks and their evidence.
#[async_trait]
pub trait ProgressRepo: Send + Sync {
    async fn checks_for(&self, tenant: TenantId, sn: &SerialNo) -> anyhow::Result<Vec<StepCheck>>;

    async fn record(&self, tenant: TenantId, check: &StepCheck) -> anyhow::Result<()>;
}

/// Read access to workers. PIN verification is a separate concern
/// (`infrastructure::auth::pin`) — this port only resolves identity.
#[async_trait]
pub trait WorkerRepo: Send + Sync {
    async fn find(&self, tenant: TenantId, id: &WorkerId) -> anyhow::Result<Option<Worker>>;
}
