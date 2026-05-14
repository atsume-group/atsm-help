//! Progress records: a `StepCheck` is the durable fact that a worker completed
//! one manual step on one serial, optionally backed by `Evidence`.

use time::OffsetDateTime;

use crate::domain::ids::{SerialNo, StepNo, WorkerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceKind {
    /// A photo taken by the worker.
    Photo,
    /// A scanned code (IMEI, MAC, barcode).
    Scan,
    /// A value read automatically from a jig/tool.
    AutoValue,
}

/// A piece of evidence backing a step check. The bytes themselves live in the
/// photo store (Fly Volume); the domain only holds the digest + relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub kind: EvidenceKind,
    /// Lower-case hex SHA-256 of the stored artifact.
    pub sha256: String,
    /// Path under the photo-store root.
    pub relative_path: String,
}

impl Evidence {
    /// A digest is well-formed if it is 64 lower-case hex chars.
    pub fn has_valid_digest(&self) -> bool {
        self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }
}

/// The fact that `worker_id` completed `step_no` on `sn` at `checked_at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCheck {
    pub sn: SerialNo,
    pub step_no: StepNo,
    pub worker_id: WorkerId,
    pub checked_at: OffsetDateTime,
    pub evidence: Vec<Evidence>,
}

impl StepCheck {
    pub fn has_valid_evidence(&self) -> bool {
        self.evidence.iter().any(Evidence::has_valid_digest)
    }
}
