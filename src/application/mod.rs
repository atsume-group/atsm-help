//! Application layer — use cases that compose domain rules behind `ports`
//! traits. Depends on `domain`; knows nothing of HTTP or SQL.
//!
//! Phase 0 use cases (`view_manual`) are complete. Phase 1 use cases
//! (`start_unit`, `record_check`, `complete_unit`, `list_floor`) exist as
//! trait + signature + types only — their bodies return `NotImplemented` until
//! Phase 1 is built.

pub mod complete_unit;
pub mod list_floor;
pub mod ports;
pub mod record_check;
pub mod start_unit;
pub mod view_manual;
