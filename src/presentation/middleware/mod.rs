//! Cross-cutting HTTP middleware: request-id + tracing + metrics, and security
//! response headers.

pub mod security_headers;
pub mod trace_id;
