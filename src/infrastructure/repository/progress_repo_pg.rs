//! Phase 1 — Postgres-backed `ProgressRepo`.
//!
//! **Phase 0 scaffold status:** holds the connection pool; query methods return
//! an error until Phase 1 wires them to the `unit_progress` / `evidence` tables.
//! Note that `unit_progress` already carries a `UNIQUE (tenant_id, sn, step_no)`
//! constraint, so the "no duplicate check" poka-yoke rule is enforced at the DB
//! layer too.

use async_trait::async_trait;
use sqlx::PgPool;

use crate::{
    application::ports::ProgressRepo,
    domain::{
        ids::{SerialNo, TenantId},
        progress::StepCheck,
    },
};

pub struct PgProgressRepo {
    #[allow(dead_code)]
    pool: PgPool,
}

impl PgProgressRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProgressRepo for PgProgressRepo {
    async fn checks_for(
        &self,
        _tenant: TenantId,
        _sn: &SerialNo,
    ) -> anyhow::Result<Vec<StepCheck>> {
        anyhow::bail!("PgProgressRepo::checks_for is not implemented yet (Phase 1)")
    }

    async fn record(&self, _tenant: TenantId, _check: &StepCheck) -> anyhow::Result<()> {
        anyhow::bail!("PgProgressRepo::record is not implemented yet (Phase 1)")
    }
}
