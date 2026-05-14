//! Phase 1 — Postgres-backed `WorkerRepo`.
//!
//! **Phase 0 scaffold status:** holds the connection pool; `find` returns an
//! error until Phase 1 wires it to the `workers` table. PIN verification is a
//! separate concern (`infrastructure::auth::pin`); this repo only resolves
//! worker identity.

use async_trait::async_trait;
use sqlx::PgPool;

use crate::{
    application::ports::WorkerRepo,
    domain::{
        ids::{TenantId, WorkerId},
        worker::Worker,
    },
};

pub struct PgWorkerRepo {
    #[allow(dead_code)]
    pool: PgPool,
}

impl PgWorkerRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl WorkerRepo for PgWorkerRepo {
    async fn find(&self, _tenant: TenantId, _id: &WorkerId) -> anyhow::Result<Option<Worker>> {
        anyhow::bail!("PgWorkerRepo::find is not implemented yet (Phase 1)")
    }
}
