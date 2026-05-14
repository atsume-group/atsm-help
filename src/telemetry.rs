//! Structured logging / tracing setup.
//!
//! JSON lines to stdout so Fly's log shipper and `grep` both work. Every
//! request span carries a `request_id` (see `presentation::middleware::trace_id`).

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Initialise the global tracing subscriber. Call once, early in `main`.
pub fn init() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,atsm_help=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .json()
                .with_current_span(true)
                .with_target(true),
        )
        .init();
}
