//! Request-id, tracing span, and request/response metrics for every request.
//!
//! Each request runs inside an `http` span carrying a `request_id` — reused
//! from an inbound `X-Request-Id` (e.g. set by Fly's proxy) or freshly minted.
//! The id is echoed back on the response so a user-visible error can be grepped
//! straight out of the JSON logs.

use axum::{
    body::Body,
    extract::State,
    http::{HeaderName, HeaderValue, Request},
    middleware::Next,
    response::Response,
};
use tracing::Instrument;
use uuid::Uuid;

use crate::presentation::state::AppState;

const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Request id, stored in request extensions for handlers/extractors that want it.
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

pub async fn apply(State(state): State<AppState>, mut req: Request<Body>, next: Next) -> Response {
    let request_id = req
        .headers()
        .get(&REQUEST_ID_HEADER)
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    state.metrics.record_request();

    let method = req.method().clone();
    let path = req.uri().path().to_owned();
    let span = tracing::info_span!("http", request_id = %request_id, %method, path = %path);

    req.extensions_mut().insert(RequestId(request_id.clone()));

    let metrics = state.metrics.clone();
    async move {
        let mut res = next.run(req).await;
        let status = res.status();
        metrics.record_response(status.as_u16());

        if status.is_server_error() {
            tracing::error!(status = status.as_u16(), "request failed");
        } else {
            tracing::info!(status = status.as_u16(), "request completed");
        }

        if let Ok(value) = HeaderValue::from_str(&request_id) {
            res.headers_mut().insert(REQUEST_ID_HEADER, value);
        }
        res
    }
    .instrument(span)
    .await
}
