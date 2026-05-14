//! Infrastructure layer — adapters to the outside world: PostgreSQL, the
//! filesystem, the system clock, git, Argon2. Implements the
//! `application::ports` traits. Nothing in `domain` or `application` may depend
//! on this module.

pub mod auth;
pub mod content;
pub mod db;
pub mod photo_store;
pub mod repository;
pub mod time;
