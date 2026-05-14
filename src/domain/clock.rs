//! Time abstraction. Production wiring lives in `infrastructure::time`;
//! `FixedClock` makes time deterministic in tests.

use time::OffsetDateTime;

pub trait Clock: Send + Sync {
    fn now(&self) -> OffsetDateTime;
}

/// A clock frozen at a fixed instant — for tests.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub OffsetDateTime);

impl FixedClock {
    pub fn new(at: OffsetDateTime) -> Self {
        Self(at)
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OffsetDateTime {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_does_not_move() {
        let frozen = OffsetDateTime::UNIX_EPOCH;
        let clock = FixedClock::new(frozen);
        assert_eq!(clock.now(), frozen);
        assert_eq!(clock.now(), frozen); // still the same on a second read
    }
}
