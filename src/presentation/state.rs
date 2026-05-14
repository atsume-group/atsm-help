//! Shared application state, cloned into every handler.

use std::sync::Arc;

use axum::extract::FromRef;
use axum_extra::extract::cookie::Key;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::{
    application::{ports::Clock, view_manual::ViewManual},
    config::{AppEnv, Config},
    domain::ids::TenantId,
    infrastructure::{
        auth::throttle::LoginThrottle,
        content::{git_loader::ManualSource, ContentStore},
    },
    presentation::metrics::Metrics,
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub content: Arc<ContentStore>,
    /// The manual content source — reused by the reload webhook.
    pub manual_source: Arc<dyn ManualSource>,
    pub view_manual: ViewManual,
    pub throttle: Arc<LoginThrottle>,
    pub clock: Arc<dyn Clock>,
    pub metrics: Arc<Metrics>,
    /// Argon2id hash of the tenant PIN — verified by the PIN gate. The plaintext
    /// PIN is hashed once at startup and never kept.
    pub tenant_pin_hash: Arc<String>,
    /// Phase 0 operates as a single tenant; the id is fixed at startup.
    pub tenant_id: TenantId,
    /// Connection pool — established in Phase 0, exercised in Phase 1.
    pub db: PgPool,
    /// Key for encrypted (private) cookies.
    pub cookie_key: Key,
    pub started_at: OffsetDateTime,
}

impl AppState {
    /// Whether to set the `Secure` flag on cookies — true everywhere except
    /// local-dev over plain HTTP.
    pub fn cookies_secure(&self) -> bool {
        !matches!(self.config.app_env, AppEnv::Development)
    }
}

// `PrivateCookieJar` pulls its key out of state via `FromRef`.
impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.cookie_key.clone()
    }
}
