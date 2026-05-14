//! `TenantSession` — an axum extractor that proves the request carries a valid
//! Phase 0 tenant-gate session. Extraction failure redirects to `/pin`, so
//! gating a route is just adding `_: TenantSession` to the handler signature.

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::PrivateCookieJar;
use time::OffsetDateTime;

use crate::{
    infrastructure::auth::session::{Session, SessionKind, COOKIE_NAME},
    presentation::state::AppState,
};

/// Proof of a valid Phase 0 tenant-gate session.
pub struct TenantSession(pub Session);

/// Rejection: bounce to the PIN gate.
pub struct RedirectToPin;

impl IntoResponse for RedirectToPin {
    fn into_response(self) -> Response {
        Redirect::to("/pin").into_response()
    }
}

#[axum::async_trait]
impl FromRequestParts<AppState> for TenantSession {
    type Rejection = RedirectToPin;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = PrivateCookieJar::from_headers(&parts.headers, state.cookie_key.clone());
        let cookie = jar.get(COOKIE_NAME).ok_or(RedirectToPin)?;

        let session = Session::from_cookie_value(cookie.value()).map_err(|_| RedirectToPin)?;

        if session.kind != SessionKind::TenantGate || !session.is_valid(OffsetDateTime::now_utc()) {
            return Err(RedirectToPin);
        }

        Ok(TenantSession(session))
    }
}
