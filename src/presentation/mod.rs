//! Presentation layer — HTTP routing and HTML rendering (Axum + Askama).
//!
//! This module owns process startup: build the dependency graph, assemble the
//! router, and serve until SIGINT/SIGTERM.

pub mod admin;
pub mod health;
pub mod landing;
pub mod metrics;
pub mod middleware;
pub mod onboarding;
pub mod phase0;
pub mod phase1;
pub mod router;
pub mod session_ext;
pub mod state;
pub mod webhook;

use std::sync::Arc;

use anyhow::Context;
use axum_extra::extract::cookie::Key;
use time::OffsetDateTime;

use crate::{
    application::view_manual::ViewManual,
    config::{Config, ManualSourceKind},
    domain::ids::TenantId,
    infrastructure::{
        auth::{pin, throttle::LoginThrottle},
        content::{
            git_loader::{GitManualSource, LocalDirManualSource, ManualSource},
            ContentStore,
        },
        db,
        repository::manual_repo::ContentManualRepo,
        time::SystemClock,
    },
    presentation::{metrics::Metrics, state::AppState},
};

/// Build the dependency graph, bind the listener, and serve until shutdown.
pub async fn serve(config: Config) -> anyhow::Result<()> {
    let config = Arc::new(config);

    // 1. Database — establish the pool and run migrations. Phase 0 holds the
    //    pool even though the manual viewer serves content from git.
    let pool = db::connect(&config.database_url)
        .await
        .context("connecting to the database")?;
    db::migrate(&pool)
        .await
        .context("running database migrations")?;
    tracing::info!("database pool established, migrations applied");

    // 2. Manual content — load from the configured source. A load failure does
    //    not abort startup; `/readyz` reports not-ready until content is present.
    let content = Arc::new(ContentStore::new());
    let source: Arc<dyn ManualSource> = match config.manual_source {
        ManualSourceKind::Local => Arc::new(LocalDirManualSource::new(&config.manual_local_path)),
        ManualSourceKind::Git => Arc::new(GitManualSource::new(
            &config.manual_git_url,
            &config.manual_data_dir,
        )),
    };
    match content.reload(source.as_ref()).await {
        Ok(n) => tracing::info!(kits = n, "manual content loaded at startup"),
        Err(e) => tracing::error!(error = %e, "failed to load manual content at startup"),
    }

    // 3. Tenant PIN — hashed once, plaintext discarded.
    let tenant_pin_hash = pin::hash_pin(&config.initial_tenant_pin, config.pin_pepper.as_deref())
        .context("hashing the initial tenant PIN")?;

    // 4. Assemble shared state.
    let manuals = Arc::new(ContentManualRepo::new(content.clone()));
    let state = AppState {
        config: config.clone(),
        content: content.clone(),
        manual_source: source,
        view_manual: ViewManual::new(manuals),
        throttle: Arc::new(LoginThrottle::new()),
        clock: Arc::new(SystemClock),
        metrics: Arc::new(Metrics::new()),
        tenant_pin_hash: Arc::new(tenant_pin_hash),
        // Phase 0 single tenant — the nil UUID is the well-known default tenant.
        tenant_id: TenantId(uuid::Uuid::nil()),
        db: pool,
        cookie_key: Key::from(&config.cookie_key),
        started_at: OffsetDateTime::now_utc(),
    };

    // 5. Router + serve.
    let app = router::build(state);
    let addr = config.bind_addr();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("binding {addr}"))?;
    tracing::info!(%addr, "listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => tracing::error!(error = %e, "failed to install SIGTERM handler"),
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("shutdown signal received — draining");
}
