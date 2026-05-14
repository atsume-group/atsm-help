//! In-memory brute-force throttle for the PIN gate.
//!
//! Five consecutive failures on a key locks it for fifteen minutes. The key is
//! caller-chosen — the Phase 0 tenant gate keys by client IP; Phase 1 keys by
//! `IP + worker_id`. State is process-local: good enough for a single Fly
//! machine; a shared store can replace it later without changing callers.

use std::{collections::HashMap, sync::Mutex};

use time::{Duration, OffsetDateTime};

const MAX_ATTEMPTS: u32 = 5;
const LOCKOUT: Duration = Duration::minutes(15);

#[derive(Debug, Clone, Copy)]
struct Attempts {
    count: u32,
    locked_until: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleState {
    /// The caller may attempt a verification.
    Allowed,
    /// The key is locked; retry after this many seconds.
    Locked { retry_after_secs: i64 },
}

#[derive(Default)]
pub struct LoginThrottle {
    inner: Mutex<HashMap<String, Attempts>>,
}

impl LoginThrottle {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Attempts>> {
        // Recover from a poisoned lock rather than panicking — a throttle map
        // left in a slightly stale state is far better than crashing the gate.
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Check whether `key` may attempt a verification right now.
    pub fn check(&self, key: &str, now: OffsetDateTime) -> ThrottleState {
        let map = self.lock();
        match map.get(key) {
            Some(a) => match a.locked_until {
                Some(until) if until > now => ThrottleState::Locked {
                    retry_after_secs: (until - now).whole_seconds().max(1),
                },
                _ => ThrottleState::Allowed,
            },
            None => ThrottleState::Allowed,
        }
    }

    /// Record a failed attempt. Locks the key once `MAX_ATTEMPTS` is reached.
    pub fn record_failure(&self, key: &str, now: OffsetDateTime) {
        let mut map = self.lock();
        let entry = map.entry(key.to_string()).or_insert(Attempts {
            count: 0,
            locked_until: None,
        });

        // A lock that has already expired resets the counter.
        if matches!(entry.locked_until, Some(until) if until <= now) {
            entry.count = 0;
            entry.locked_until = None;
        }

        entry.count += 1;
        if entry.count >= MAX_ATTEMPTS {
            entry.locked_until = Some(now + LOCKOUT);
        }
    }

    /// Clear all failure state for a key after a successful verification.
    pub fn record_success(&self, key: &str) {
        self.lock().remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t0() -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH
    }

    #[test]
    fn allows_until_five_failures() {
        let throttle = LoginThrottle::new();
        for _ in 0..4 {
            assert_eq!(throttle.check("ip-1", t0()), ThrottleState::Allowed);
            throttle.record_failure("ip-1", t0());
        }
        // 5th failure trips the lock.
        throttle.record_failure("ip-1", t0());
        match throttle.check("ip-1", t0()) {
            ThrottleState::Locked { retry_after_secs } => {
                assert!(retry_after_secs > 0 && retry_after_secs <= 15 * 60);
            }
            ThrottleState::Allowed => panic!("should be locked after 5 failures"),
        }
    }

    #[test]
    fn lock_expires_after_fifteen_minutes() {
        let throttle = LoginThrottle::new();
        for _ in 0..5 {
            throttle.record_failure("ip-2", t0());
        }
        let later = t0() + Duration::minutes(16);
        assert_eq!(throttle.check("ip-2", later), ThrottleState::Allowed);
    }

    #[test]
    fn success_clears_failures() {
        let throttle = LoginThrottle::new();
        for _ in 0..4 {
            throttle.record_failure("ip-3", t0());
        }
        throttle.record_success("ip-3");
        // counter reset — would take another 5 to lock.
        for _ in 0..4 {
            throttle.record_failure("ip-3", t0());
        }
        assert_eq!(throttle.check("ip-3", t0()), ThrottleState::Allowed);
    }
}
