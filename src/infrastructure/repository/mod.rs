//! Repository adapters implementing the `application::ports` traits.
//!
//! - `manual_repo` — Phase 0, fully implemented, backed by the in-memory
//!   `ContentStore` (manuals come from git, not the database).
//! - `*_repo_pg` — Phase 1, Postgres-backed. Skeletons: they hold the pool that
//!   Phase 0 establishes, but their methods return errors until Phase 1.

pub mod manual_repo;
pub mod progress_repo_pg;
pub mod unit_repo_pg;
pub mod worker_repo_pg;
