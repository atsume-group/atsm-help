//! Domain layer — pure business types and rules.
//!
//! No I/O, no framework types, no `async`. Everything here is deterministic and
//! exhaustively unit-testable. Outer layers depend on this; it depends on nothing.

pub mod clock;
pub mod ids;
pub mod kit;
pub mod poka_yoke;
pub mod progress;
pub mod settlement;
pub mod unit;
pub mod worker;
