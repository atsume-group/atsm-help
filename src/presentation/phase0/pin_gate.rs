//! The Phase 0 tenant PIN gate.
//!
//! `GET /pin` shows the form; `POST /pin` verifies the PIN against the
//! Argon2id hash held in state, throttled per client IP (5 failures → 15-minute
//! lockout). On success it issues an encrypted session cookie and redirects to
//! the manual index. The submitted PIN is never logged, never echoed, never put
//! in a URL.

use askama::Template;
use axum::{
    extract::{ConnectInfo, Form, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::PrivateCookieJar;
use serde::Deserialize;
use std::net::SocketAddr;

use crate::{
    error::AppError,
    infrastructure::auth::{
        pin,
        session::{self, Session},
        throttle::ThrottleState,
    },
    presentation::state::AppState,
};

#[derive(Template)]
#[template(path = "phase0/pin_gate.html")]
pub struct PinGateTemplate {
    pub error: Option<String>,
}

/// `GET /pin`
pub async fn show() -> PinGateTemplate {
    PinGateTemplate { error: None }
}

#[derive(Deserialize)]
pub struct PinForm {
    pub pin: String,
}

/// `POST /pin`
pub async fn submit(
    State(state): State<AppState>,
    jar: PrivateCookieJar,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Form(form): Form<PinForm>,
) -> Response {
    let ip = addr.ip().to_string();
    let now = state.clock.now();

    if let ThrottleState::Locked { retry_after_secs } = state.throttle.check(&ip, now) {
        let mins = (retry_after_secs / 60) + 1;
        return (
            StatusCode::TOO_MANY_REQUESTS,
            PinGateTemplate {
                error: Some(format!(
                    "試行回数の上限に達しました。約 {mins} 分後に再試行してください。"
                )),
            },
        )
            .into_response();
    }

    let verified = pin::verify_pin(
        &form.pin,
        &state.tenant_pin_hash,
        state.config.pin_pepper.as_deref(),
    )
    .unwrap_or_else(|e| {
        tracing::error!(error = %e, "pin verification errored");
        false
    });

    if !verified {
        state.throttle.record_failure(&ip, now);
        state.metrics.record_pin_failure();
        // Note: the PIN itself is deliberately absent from this log line.
        tracing::warn!(client_ip = %ip, "pin gate: failed attempt");
        return (
            StatusCode::UNAUTHORIZED,
            PinGateTemplate {
                error: Some("PIN が正しくありません。".to_string()),
            },
        )
            .into_response();
    }

    state.throttle.record_success(&ip);
    let session = Session::tenant_gate(state.tenant_id, now);
    match session.to_cookie_value() {
        Ok(value) => {
            let jar = jar.add(session::build_cookie(value, state.cookies_secure()));
            tracing::info!(client_ip = %ip, "pin gate: passed");
            (jar, Redirect::to("/m")).into_response()
        }
        Err(e) => AppError::Internal(e).into_response(),
    }
}

/// `POST /logout`
pub async fn logout(jar: PrivateCookieJar) -> Response {
    (jar.add(session::clear_cookie()), Redirect::to("/pin")).into_response()
}
