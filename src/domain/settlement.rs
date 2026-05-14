//! Phase 2 — settlement. **Skeleton only.**
//!
//! Per the Phase 2 scope: structs exist so the DDL in `migrations/0003_*` and
//! the domain stay in lockstep, but there is intentionally **no logic, no I/O,
//! and no API** here yet. Do not add behaviour until Phase 2 is scoped.

use time::OffsetDateTime;
use uuid::Uuid;

use crate::domain::ids::{KitId, SerialNo, TenantId, WorkerId};

/// Per-kit base unit price. Money is stored as integer minor units (JPY).
#[derive(Debug, Clone)]
pub struct Price {
    pub tenant_id: TenantId,
    pub kit_id: KitId,
    pub minor_units: i64,
    pub effective_from: OffsetDateTime,
}

/// Per-worker quality coefficient. `basis_points` of 10_000 == ×1.0.
#[derive(Debug, Clone)]
pub struct Coefficient {
    pub tenant_id: TenantId,
    pub worker_id: WorkerId,
    pub basis_points: i32,
    pub effective_from: OffsetDateTime,
}

/// A monthly invoice for one worker.
#[derive(Debug, Clone)]
pub struct Invoice {
    pub id: Uuid,
    pub tenant_id: TenantId,
    pub worker_id: WorkerId,
    pub period_year: i32,
    pub period_month: u8,
    pub total_minor_units: i64,
    pub finalized_at: Option<OffsetDateTime>,
}

/// One line of an invoice: a completed serial and what it paid out.
#[derive(Debug, Clone)]
pub struct InvoiceLine {
    pub invoice_id: Uuid,
    pub sn: SerialNo,
    pub base_minor_units: i64,
    pub coefficient_basis_points: i32,
    pub paid_minor_units: i64,
}
