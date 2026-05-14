//! Atsume THE HELP / Kitting OS.
//!
//! Clean-architecture layering, dependencies point inward only:
//! `domain` <- `application` <- `infrastructure` / `presentation`.

pub mod config;
pub mod error;
pub mod telemetry;

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
