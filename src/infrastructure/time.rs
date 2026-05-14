//! The production `Clock` — wall-clock UTC. Tests use `domain::clock::FixedClock`.

use time::OffsetDateTime;

use crate::application::ports::Clock;

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}
