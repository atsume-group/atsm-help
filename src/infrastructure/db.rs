//! PostgreSQL connection pool and migrations.
//!
//! Phase 0 establishes the pool and runs migrations even though the manual
//! viewer itself serves content from git, not the database — this satisfies the
//! "conn pool established" acceptance criterion and means Phase 1 needs no
//! wiring changes.

use std::time::Duration;

use sqlx::postgres::{PgPool, PgPoolOptions};

/// Build the connection pool. Fails fast if the database is unreachable.
pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;
    Ok(pool)
}

/// Run pending migrations from the `migrations/` directory.
///
/// Uses the runtime `Migrator` (reads the `.sql` files on startup) rather than
/// the `sqlx::migrate!` macro: the macro needs SQLx's `macros` feature, which
/// drags in `sqlx-mysql` and the `rsa` advisory (RUSTSEC-2023-0071). The
/// `migrations/` directory is shipped next to the binary (see the Dockerfile).
pub async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    let migrator = sqlx::migrate::Migrator::new(std::path::Path::new("./migrations")).await?;
    migrator.run(pool).await?;
    Ok(())
}
