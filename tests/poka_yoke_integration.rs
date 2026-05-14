//! Integration proof of the poka-yoke gate: a KIT-A1 unit cannot ship until
//! every one of its 28 steps is checked — and 27/28 is provably not enough.
//!
//! Pure domain, no I/O — deterministic and fast.

use atsm_help::domain::{
    ids::{KitId, ManualRef, SerialNo, StepNo, TenantId, WorkerId},
    kit::{KitMeta, ManualVersion, Phase, PublicState, Step},
    poka_yoke::{self, PokaYokeError},
    progress::{Evidence, EvidenceKind, StepCheck},
    unit::{Unit, UnitStatus},
};
use time::OffsetDateTime;

/// Steps that demand a photo/scan (mirrors the real KIT-A1 manifest).
const EVIDENCE_STEPS: [u16; 11] = [2, 4, 6, 8, 14, 17, 20, 23, 24, 25, 27];

fn requires_evidence(step: u16) -> bool {
    EVIDENCE_STEPS.contains(&step)
}

fn kit_a1_manual() -> ManualVersion {
    let steps = (1..=28u16)
        .map(|i| Step {
            no: StepNo::new(i).unwrap(),
            phase: match i {
                1..=6 => Phase::Preparation,
                7..=14 => Phase::Assembly,
                15..=22 => Phase::Software,
                _ => Phase::Inspection,
            },
            title: format!("KIT-A1 step {i}"),
            note: None,
            body: None,
            images: vec![],
            requires_evidence: requires_evidence(i),
        })
        .collect();
    ManualVersion {
        kit_id: KitId::new("KIT-A1").unwrap(),
        kit_name: "IoT Hub キッティング KIT-A1".into(),
        manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
        public_state: PublicState::Published,
        meta: KitMeta::default(),
        bom: vec![],
        phases: vec![],
        steps,
    }
}

fn started_unit() -> Unit {
    Unit {
        tenant_id: TenantId::random(),
        sn: SerialNo::new("SN-001").unwrap(),
        kit_id: KitId::new("KIT-A1").unwrap(),
        manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
        status: UnitStatus::InProgress,
        worker_id: Some(WorkerId::new("w-0042").unwrap()),
        started_at: Some(OffsetDateTime::UNIX_EPOCH),
    }
}

fn check_for(sn: &str, step: u16) -> StepCheck {
    StepCheck {
        sn: SerialNo::new(sn).unwrap(),
        step_no: StepNo::new(step).unwrap(),
        worker_id: WorkerId::new("w-0042").unwrap(),
        checked_at: OffsetDateTime::UNIX_EPOCH,
        evidence: if requires_evidence(step) {
            vec![Evidence {
                kind: EvidenceKind::Photo,
                sha256: "a".repeat(64),
                relative_path: format!("SN-001/step-{step}.jpg"),
            }]
        } else {
            vec![]
        },
    }
}

#[test]
fn unit_blocks_through_27_then_ships_at_28() {
    let manual = kit_a1_manual();
    let unit = started_unit();
    let mut checks = Vec::new();

    for step in 1..=27u16 {
        checks.push(check_for("SN-001", step));
        let r = poka_yoke::evaluate(&unit, &manual, &checks).unwrap();
        assert!(!r.ready, "must NOT be ship-ready at {step}/28");
        assert_eq!(r.completed, step as usize);
        assert_eq!(r.total, 28);
    }

    // The 28th and final check flips the gate.
    checks.push(check_for("SN-001", 28));
    let r = poka_yoke::evaluate(&unit, &manual, &checks).unwrap();
    assert!(r.ready, "must be ship-ready at 28/28");
    assert_eq!(r.completed, 28);
    assert!(r.missing_steps.is_empty());
}

#[test]
fn twenty_seven_of_twenty_eight_is_explicitly_not_ready() {
    let manual = kit_a1_manual();
    let unit = started_unit();
    let checks: Vec<StepCheck> = (1..=27u16).map(|s| check_for("SN-001", s)).collect();

    let readiness = poka_yoke::evaluate(&unit, &manual, &checks).unwrap();
    assert!(!readiness.ready);
    assert_eq!(readiness.missing_steps, vec![StepNo::new(28).unwrap()]);
    assert_eq!(poka_yoke::is_ship_ready(&unit, &manual, &checks), Ok(false));
}

#[test]
fn a_check_from_another_serial_is_rejected() {
    let manual = kit_a1_manual();
    let unit = started_unit();
    let mut checks: Vec<StepCheck> = (1..=27u16).map(|s| check_for("SN-001", s)).collect();
    checks.push(check_for("SN-999", 28)); // belongs to a different unit

    let err = poka_yoke::evaluate(&unit, &manual, &checks).unwrap_err();
    assert!(matches!(err, PokaYokeError::WrongSerial { .. }));
}

#[test]
fn a_duplicated_check_is_rejected() {
    let manual = kit_a1_manual();
    let unit = started_unit();
    let mut checks: Vec<StepCheck> = (1..=28u16).map(|s| check_for("SN-001", s)).collect();
    checks.push(check_for("SN-001", 14)); // step 14 twice

    let err = poka_yoke::evaluate(&unit, &manual, &checks).unwrap_err();
    assert_eq!(err, PokaYokeError::DuplicateCheck(StepNo::new(14).unwrap()));
}

#[test]
fn an_evidence_step_without_a_photo_blocks_shipping() {
    let manual = kit_a1_manual();
    let unit = started_unit();
    let mut checks: Vec<StepCheck> = (1..=28u16).map(|s| check_for("SN-001", s)).collect();

    // Strip the photo off step 17 (an evidence-required step).
    let i = checks
        .iter()
        .position(|c| c.step_no == StepNo::new(17).unwrap())
        .unwrap();
    checks[i].evidence.clear();

    let err = poka_yoke::evaluate(&unit, &manual, &checks).unwrap_err();
    assert_eq!(
        err,
        PokaYokeError::MissingEvidence(StepNo::new(17).unwrap())
    );
}

#[test]
fn an_unstarted_unit_cannot_be_evaluated() {
    let manual = kit_a1_manual();
    let mut unit = started_unit();
    unit.status = UnitStatus::Registered;

    let err = poka_yoke::evaluate(&unit, &manual, &[]).unwrap_err();
    assert_eq!(err, PokaYokeError::UnitNotStarted);
}
