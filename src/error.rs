//! Application-wide error type and its HTTP rendering.
//!
//! Internal detail (DB errors, IO, parse failures) is logged via `tracing` but
//! never leaked to the client — the response body is always a safe, generic
//! message. `request_id` ties a user-visible error back to the logs.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,

    #[error("unauthorized")]
    Unauthorized,

    #[error("forbidden")]
    Forbidden,

    #[error("bad request: {0}")]
    BadRequest(String),

    /// Webhook signature mismatch / missing — always rendered as 401.
    #[error("invalid signature")]
    InvalidSignature,

    #[error("not implemented yet")]
    NotImplemented,

    /// Anything unexpected. The inner error is logged, never shown to the client.
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    fn status(&self) -> StatusCode {
        match self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::Unauthorized | AppError::InvalidSignature => StatusCode::UNAUTHORIZED,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::NotImplemented => StatusCode::NOT_IMPLEMENTED,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Body text shown to the client. Deliberately generic for 5xx.
    fn public_message(&self) -> &str {
        match self {
            AppError::NotFound => "Not found.",
            AppError::Unauthorized => "Authentication required.",
            AppError::InvalidSignature => "Invalid signature.",
            AppError::Forbidden => "You do not have access to this resource.",
            AppError::BadRequest(msg) => msg,
            AppError::NotImplemented => "This feature is not available yet.",
            AppError::Internal(_) => "Something went wrong on our side.",
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Internal(anyhow::Error::new(other)),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();

        // 5xx carries an internal cause — log it with the current span (request_id).
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        } else {
            tracing::debug!(error = %self, status = %status, "request rejected");
        }

        (status, self.public_message().to_owned()).into_response()
    }
}
