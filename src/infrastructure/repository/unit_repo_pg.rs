//! Phase 1 — Postgres-backed `UnitRepo`.
//!
//! **Phase 0 scaffold status:** holds the connection pool that Phase 0
//! establishes; the query methods return an error until Phase 1 wires them to
//! the `units` table (migration `0001_phase1_core.sql`).

use async_trait::async_trait;
use sqlx::PgPool;

use crate::{
    application::ports::UnitRepo,
    domain::{
        ids::{SerialNo, TenantId},
        unit::Unit,
    },
};

pub struct PgUnitRepo {
    // Wired into the `units` table in Phase 1.
    #[allow(dead_code)]
    pool: PgPool,
}

impl PgUnitRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UnitRepo for PgUnitRepo {
    async fn find(&self, _tenant: TenantId, _sn: &SerialNo) -> anyhow::Result<Option<Unit>> {
        anyhow::bail!("PgUnitRepo::find is not implemented yet (Phase 1)")
    }

    async fn save(&self, _unit: &Unit) -> anyhow::Result<()> {
        anyhow::bail!("PgUnitRepo::save is not implemented yet (Phase 1)")
    }

    async fn list_in_progress(&self, _tenant: TenantId) -> anyhow::Result<Vec<Unit>> {
        anyhow::bail!("PgUnitRepo::list_in_progress is not implemented yet (Phase 1)")
    }
}
