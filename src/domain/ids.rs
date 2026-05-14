//! Identifier newtypes. Constructing one validates it, so the rest of the
//! codebase can treat a `SerialNo` as definitely non-empty and bounded.

use std::fmt;

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum IdError {
    #[error("{kind} must not be empty")]
    Empty { kind: &'static str },
    #[error("{kind} exceeds max length {max} (got {got})")]
    TooLong {
        kind: &'static str,
        max: usize,
        got: usize,
    },
    #[error("step number must be >= 1")]
    ZeroStep,
    #[error("invalid tenant id: {0}")]
    InvalidUuid(String),
}

/// Defines a validated `String` newtype: trimmed, non-empty, length-bounded.
macro_rules! string_id {
    ($name:ident, $kind:literal, $max:literal) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(raw: impl Into<String>) -> Result<Self, IdError> {
                let raw = raw.into();
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(IdError::Empty { kind: $kind });
                }
                if trimmed.len() > $max {
                    return Err(IdError::TooLong {
                        kind: $kind,
                        max: $max,
                        got: trimmed.len(),
                    });
                }
                Ok(Self(trimmed.to_string()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }
    };
}

string_id!(KitId, "kit id", 64);
string_id!(SerialNo, "serial number", 64);
string_id!(WorkerId, "worker id", 64);
string_id!(ManualRef, "manual ref", 128);

/// Tenant identifier. Present on every persisted row from day one so the
/// schema never has to change to go multi-tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TenantId(pub Uuid);

impl TenantId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn random() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn parse(s: &str) -> Result<Self, IdError> {
        Uuid::parse_str(s.trim())
            .map(Self)
            .map_err(|_| IdError::InvalidUuid(s.to_string()))
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A 1-based manual step number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StepNo(u16);

impl StepNo {
    pub fn new(n: u16) -> Result<Self, IdError> {
        if n == 0 {
            return Err(IdError::ZeroStep);
        }
        Ok(Self(n))
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

impl fmt::Display for StepNo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_serial() {
        assert_eq!(
            SerialNo::new("   "),
            Err(IdError::Empty {
                kind: "serial number"
            })
        );
    }

    #[test]
    fn trims_and_accepts_serial() {
        let sn = SerialNo::new("  SN-001 ").unwrap();
        assert_eq!(sn.as_str(), "SN-001");
    }

    #[test]
    fn rejects_overlong_kit_id() {
        let long = "K".repeat(65);
        assert!(matches!(
            KitId::new(long),
            Err(IdError::TooLong { max: 64, .. })
        ));
    }

    #[test]
    fn step_no_rejects_zero() {
        assert_eq!(StepNo::new(0), Err(IdError::ZeroStep));
        assert_eq!(StepNo::new(1).unwrap().get(), 1);
    }

    #[test]
    fn tenant_id_round_trips() {
        let t = TenantId::random();
        assert_eq!(TenantId::parse(&t.to_string()).unwrap(), t);
        assert!(TenantId::parse("not-a-uuid").is_err());
    }
}
