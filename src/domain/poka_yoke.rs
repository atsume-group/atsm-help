//! The poka-yoke gate — the single source of truth for "can this unit ship?".
//!
//! A unit is `ship_ready` only when *every* step of its manual has exactly one
//! valid check recorded against its own serial. There is no skip, no override
//! path in this function: exceptions are a separate, audited, two-person flow
//! that never reaches here.
//!
//! Pure: no I/O, no clock, no framework. That is deliberate — it makes the rule
//! exhaustively unit-testable and unchanged across Phase 0 → 1 → 2.

use std::collections::BTreeSet;

use crate::domain::{ids::StepNo, kit::ManualVersion, progress::StepCheck, unit::Unit};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PokaYokeError {
    #[error("unit has not been started — cannot evaluate ship readiness")]
    UnitNotStarted,

    #[error("check targets serial {found} but the unit is {expected}")]
    WrongSerial { expected: String, found: String },

    #[error("step {0} was checked more than once")]
    DuplicateCheck(StepNo),

    #[error("step {0} is not part of this manual version")]
    UnknownStep(StepNo),

    #[error("step {0} requires evidence but no valid digest was recorded")]
    MissingEvidence(StepNo),
}

/// Result of a successful poka-yoke evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipReadiness {
    /// True iff every manual step is checked.
    pub ready: bool,
    pub completed: usize,
    pub total: usize,
    /// Steps still missing a check, in ascending order.
    pub missing_steps: Vec<StepNo>,
}

/// Evaluate ship readiness for `unit` given its `manual` and every `StepCheck`
/// recorded so far.
///
/// Hard rules — any violation is an error, never a silent pass:
/// 1. the unit must have been started;
/// 2. every check must target this unit's serial;
/// 3. every check must reference a step that exists in the manual;
/// 4. a step may be checked at most once;
/// 5. a step flagged `requires_evidence` must carry at least one valid digest;
/// 6. `ready` is true iff all manual steps (and at least one) are checked.
pub fn evaluate(
    unit: &Unit,
    manual: &ManualVersion,
    checks: &[StepCheck],
) -> Result<ShipReadiness, PokaYokeError> {
    if !unit.status.is_started() {
        return Err(PokaYokeError::UnitNotStarted);
    }

    let mut checked: BTreeSet<StepNo> = BTreeSet::new();

    for check in checks {
        if check.sn != unit.sn {
            return Err(PokaYokeError::WrongSerial {
                expected: unit.sn.to_string(),
                found: check.sn.to_string(),
            });
        }

        let step = manual
            .step(check.step_no)
            .ok_or(PokaYokeError::UnknownStep(check.step_no))?;

        if !checked.insert(check.step_no) {
            return Err(PokaYokeError::DuplicateCheck(check.step_no));
        }

        if step.requires_evidence && !check.has_valid_evidence() {
            return Err(PokaYokeError::MissingEvidence(check.step_no));
        }
    }

    let missing_steps: Vec<StepNo> = manual
        .steps
        .iter()
        .map(|s| s.no)
        .filter(|no| !checked.contains(no))
        .collect();

    let total = manual.step_count();
    let completed = total - missing_steps.len();

    Ok(ShipReadiness {
        ready: total > 0 && missing_steps.is_empty(),
        completed,
        total,
        missing_steps,
    })
}

/// Convenience wrapper that discards the detail and answers the yes/no question.
pub fn is_ship_ready(
    unit: &Unit,
    manual: &ManualVersion,
    checks: &[StepCheck],
) -> Result<bool, PokaYokeError> {
    evaluate(unit, manual, checks).map(|r| r.ready)
}

#[cfg(test)]
mod tests {
    use time::OffsetDateTime;

    use super::*;
    use crate::domain::{
        ids::{KitId, ManualRef, SerialNo, StepNo, TenantId, WorkerId},
        kit::{KitMeta, ManualVersion, Phase, PublicState, Step},
        progress::{Evidence, EvidenceKind, StepCheck},
        unit::{Unit, UnitStatus},
    };

    const KIT_STEPS: u16 = 28;

    fn step_no(n: u16) -> StepNo {
        StepNo::new(n).unwrap()
    }

    /// A manual with `n` steps. Steps 16 and 24 require evidence (mirrors the
    /// real KIT-A1: photo steps), the rest do not.
    fn manual(n: u16) -> ManualVersion {
        let steps = (1..=n)
            .map(|i| Step {
                no: step_no(i),
                phase: match i {
                    1..=4 => Phase::Preparation,
                    5..=17 => Phase::Assembly,
                    18..=24 => Phase::Software,
                    _ => Phase::Inspection,
                },
                title: format!("step {i}"),
                note: None,
                body: None,
                images: vec![],
                requires_evidence: i == 16 || i == 24,
            })
            .collect();
        ManualVersion {
            kit_id: KitId::new("KIT-A1").unwrap(),
            kit_name: "Test Kit".to_string(),
            manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
            public_state: PublicState::Published,
            meta: KitMeta::default(),
            bom: vec![],
            phases: vec![],
            steps,
        }
    }

    fn unit_with(status: UnitStatus) -> Unit {
        Unit {
            tenant_id: TenantId::random(),
            sn: SerialNo::new("SN-001").unwrap(),
            kit_id: KitId::new("KIT-A1").unwrap(),
            manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
            status,
            worker_id: Some(WorkerId::new("w-0042").unwrap()),
            started_at: Some(OffsetDateTime::UNIX_EPOCH),
        }
    }

    fn valid_digest() -> String {
        "a".repeat(64)
    }

    fn check(sn: &str, step: u16, with_evidence: bool) -> StepCheck {
        StepCheck {
            sn: SerialNo::new(sn).unwrap(),
            step_no: step_no(step),
            worker_id: WorkerId::new("w-0042").unwrap(),
            checked_at: OffsetDateTime::UNIX_EPOCH,
            evidence: if with_evidence {
                vec![Evidence {
                    kind: EvidenceKind::Photo,
                    sha256: valid_digest(),
                    relative_path: "SN-001/step-16.jpg".into(),
                }]
            } else {
                vec![]
            },
        }
    }

    /// All 28 checks, evidence attached to the steps that require it.
    fn all_checks(n: u16) -> Vec<StepCheck> {
        (1..=n)
            .map(|i| check("SN-001", i, i == 16 || i == 24))
            .collect()
    }

    #[test]
    fn ship_ready_rejects_check_before_unit_started() {
        let err =
            evaluate(&unit_with(UnitStatus::Registered), &manual(KIT_STEPS), &[]).unwrap_err();
        assert_eq!(err, PokaYokeError::UnitNotStarted);
    }

    #[test]
    fn zero_checks_is_not_ready() {
        let r = evaluate(&unit_with(UnitStatus::InProgress), &manual(KIT_STEPS), &[]).unwrap();
        assert!(!r.ready);
        assert_eq!(r.completed, 0);
        assert_eq!(r.total, 28);
        assert_eq!(r.missing_steps.len(), 28);
    }

    #[test]
    fn ship_ready_blocked_when_27_of_28() {
        let checks = all_checks(27); // steps 1..=27, step 28 missing
        let r = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap();
        assert!(!r.ready);
        assert_eq!(r.completed, 27);
        assert_eq!(r.total, 28);
        assert_eq!(r.missing_steps, vec![step_no(28)]);
    }

    #[test]
    fn ship_ready_true_when_all_28() {
        let checks = all_checks(28);
        let r = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap();
        assert!(r.ready);
        assert_eq!(r.completed, 28);
        assert_eq!(r.total, 28);
        assert!(r.missing_steps.is_empty());
    }

    #[test]
    fn is_ship_ready_convenience_matches_evaluate() {
        let checks = all_checks(28);
        assert_eq!(
            is_ship_ready(
                &unit_with(UnitStatus::InProgress),
                &manual(KIT_STEPS),
                &checks
            ),
            Ok(true)
        );
    }

    #[test]
    fn ship_ready_rejects_duplicate_check() {
        let mut checks = all_checks(28);
        checks.push(check("SN-001", 14, false)); // step 14 checked twice
        let err = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap_err();
        assert_eq!(err, PokaYokeError::DuplicateCheck(step_no(14)));
    }

    #[test]
    fn ship_ready_rejects_check_for_wrong_sn() {
        let mut checks = all_checks(27);
        checks.push(check("SN-999", 28, false)); // belongs to a different unit
        let err = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap_err();
        assert_eq!(
            err,
            PokaYokeError::WrongSerial {
                expected: "SN-001".into(),
                found: "SN-999".into(),
            }
        );
    }

    #[test]
    fn ship_ready_rejects_unknown_step() {
        let mut checks = all_checks(28);
        checks.push(check("SN-001", 99, false)); // step 99 not in a 28-step manual
        let err = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap_err();
        assert_eq!(err, PokaYokeError::UnknownStep(step_no(99)));
    }

    #[test]
    fn step_requiring_evidence_without_evidence_is_error() {
        let mut checks = all_checks(28);
        // step 16 requires evidence — strip it.
        checks[15] = check("SN-001", 16, false);
        let err = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap_err();
        assert_eq!(err, PokaYokeError::MissingEvidence(step_no(16)));
    }

    #[test]
    fn ship_ready_records_evidence_sha256() {
        let checks = all_checks(28);
        let evidenced = &checks[15]; // step 16
        assert_eq!(evidenced.step_no, step_no(16));
        assert!(evidenced.has_valid_evidence());
        assert_eq!(evidenced.evidence[0].sha256.len(), 64);
        // and the whole unit passes with that evidence in place
        assert_eq!(
            is_ship_ready(
                &unit_with(UnitStatus::InProgress),
                &manual(KIT_STEPS),
                &checks
            ),
            Ok(true)
        );
    }

    #[test]
    fn evidence_with_invalid_digest_is_rejected() {
        let mut checks = all_checks(28);
        checks[15].evidence[0].sha256 = "deadbeef".into(); // too short — not 64 hex chars
        let err = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap_err();
        assert_eq!(err, PokaYokeError::MissingEvidence(step_no(16)));
    }

    #[test]
    fn non_evidence_step_passes_without_evidence() {
        // step 1 does not require evidence; a check with no evidence is fine.
        let checks = vec![check("SN-001", 1, false)];
        let r = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap();
        assert_eq!(r.completed, 1);
        assert!(!r.ready);
    }

    #[test]
    fn missing_steps_are_reported_in_order() {
        let mut checks = all_checks(28);
        checks.remove(20); // drop step 21
        checks.remove(4); // drop step 5
        let r = evaluate(
            &unit_with(UnitStatus::InProgress),
            &manual(KIT_STEPS),
            &checks,
        )
        .unwrap();
        assert!(!r.ready);
        assert_eq!(r.missing_steps, vec![step_no(5), step_no(21)]);
        assert_eq!(r.completed, 26);
    }

    #[test]
    fn empty_manual_is_never_ready() {
        let r = evaluate(&unit_with(UnitStatus::InProgress), &manual(0), &[]).unwrap();
        assert!(!r.ready);
        assert_eq!(r.total, 0);
    }

    #[test]
    fn already_shipped_unit_still_evaluates() {
        // status past InProgress must not block evaluation — only Registered does.
        let checks = all_checks(28);
        let r = evaluate(&unit_with(UnitStatus::Shipped), &manual(KIT_STEPS), &checks).unwrap();
        assert!(r.ready);
    }
}
