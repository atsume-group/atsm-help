//! Cookie session payload.
//!
//! Phase 0 carries the session in an *encrypted* cookie (`PrivateCookieJar`,
//! keyed by `COOKIE_KEY`) — tamper-proof and confidential. The cookie is
//! `HttpOnly`, `SameSite=Lax`, and `Secure` outside local dev. A server-side
//! session store is a Phase 1 enhancement; the `Session` type already carries
//! everything Phase 1 needs.

use axum_extra::extract::cookie::{Cookie, SameSite};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::domain::ids::TenantId;

pub const COOKIE_NAME: &str = "atsm_help_session";

/// Default tenant-gate session lifetime.
pub const TENANT_GATE_TTL_HOURS: i64 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionKind {
    /// Phase 0 — the holder cleared the tenant PIN gate.
    TenantGate,
    /// Phase 1 — an authenticated worker.
    Worker,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub tenant_id: Uuid,
    pub kind: SessionKind,
    /// Expiry as a Unix timestamp (seconds).
    pub expires_at: i64,
}

impl Session {
    /// A Phase 0 tenant-gate session.
    pub fn tenant_gate(tenant: TenantId, now: OffsetDateTime) -> Self {
        Self {
            tenant_id: tenant.0,
            kind: SessionKind::TenantGate,
            expires_at: (now + Duration::hours(TENANT_GATE_TTL_HOURS)).unix_timestamp(),
        }
    }

    pub fn is_valid(&self, now: OffsetDateTime) -> bool {
        self.expires_at > now.unix_timestamp()
    }

    pub fn tenant(&self) -> TenantId {
        TenantId(self.tenant_id)
    }

    /// Serialise to the cookie value (the jar encrypts it).
    pub fn to_cookie_value(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string(self)?)
    }

    /// Parse a cookie value produced by [`Session::to_cookie_value`].
    pub fn from_cookie_value(raw: &str) -> anyhow::Result<Self> {
        Ok(serde_json::from_str(raw)?)
    }
}

/// Build the session cookie with the correct security attributes. `secure`
/// should be `true` everywhere except local-dev over plain HTTP.
pub fn build_cookie(value: String, secure: bool) -> Cookie<'static> {
    let mut cookie = Cookie::new(COOKIE_NAME, value);
    cookie.set_http_only(true);
    cookie.set_same_site(SameSite::Lax);
    cookie.set_secure(secure);
    cookie.set_path("/");
    cookie.set_max_age(Duration::hours(TENANT_GATE_TTL_HOURS));
    cookie
}

/// Build an expired cookie that clears the session (logout).
pub fn clear_cookie() -> Cookie<'static> {
    let mut cookie = Cookie::new(COOKIE_NAME, "");
    cookie.set_path("/");
    cookie.set_max_age(Duration::ZERO);
    cookie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_round_trips_through_cookie_value() {
        let tenant = TenantId::random();
        let s = Session::tenant_gate(tenant, OffsetDateTime::UNIX_EPOCH);
        let raw = s.to_cookie_value().unwrap();
        let back = Session::from_cookie_value(&raw).unwrap();
        assert_eq!(back.tenant_id, tenant.0);
        assert_eq!(back.kind, SessionKind::TenantGate);
    }

    #[test]
    fn expiry_is_enforced() {
        let s = Session::tenant_gate(TenantId::random(), OffsetDateTime::UNIX_EPOCH);
        assert!(s.is_valid(OffsetDateTime::UNIX_EPOCH));
        let later = OffsetDateTime::UNIX_EPOCH + Duration::hours(TENANT_GATE_TTL_HOURS + 1);
        assert!(!s.is_valid(later));
    }
}
