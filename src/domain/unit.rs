//! A `Unit` is one physical device, keyed by its serial number. It is the
//! aggregate root: every progress record and every piece of evidence hangs off
//! a serial.

use time::OffsetDateTime;

use crate::domain::ids::{KitId, ManualRef, SerialNo, TenantId, WorkerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitStatus {
    /// Serial issued, work not yet started.
    Registered,
    /// A worker has begun kitting this serial.
    InProgress,
    /// Poka-yoke gate passed — eligible for the ship list.
    ShipReady,
    /// Has left the floor.
    Shipped,
}

impl UnitStatus {
    /// Has the unit been started? The poka-yoke gate refuses to evaluate
    /// anything still `Registered`.
    pub fn is_started(self) -> bool {
        !matches!(self, UnitStatus::Registered)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub tenant_id: TenantId,
    pub sn: SerialNo,
    pub kit_id: KitId,
    /// The manual version this unit is being built against (git tag).
    pub manual_ref: ManualRef,
    pub status: UnitStatus,
    pub worker_id: Option<WorkerId>,
    pub started_at: Option<OffsetDateTime>,
}

impl Unit {
    /// A freshly registered unit: serial issued, nothing started.
    pub fn registered(
        tenant_id: TenantId,
        sn: SerialNo,
        kit_id: KitId,
        manual_ref: ManualRef,
    ) -> Self {
        Self {
            tenant_id,
            sn,
            kit_id,
            manual_ref,
            status: UnitStatus::Registered,
            worker_id: None,
            started_at: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_unit_is_not_started() {
        let unit = Unit::registered(
            TenantId::random(),
            SerialNo::new("SN-001").unwrap(),
            KitId::new("KIT-A1").unwrap(),
            ManualRef::new("kit-a1-v1.0").unwrap(),
        );
        assert_eq!(unit.status, UnitStatus::Registered);
        assert!(unit.worker_id.is_none());
        assert!(unit.started_at.is_none());
        assert!(!unit.status.is_started());
    }

    #[test]
    fn only_registered_counts_as_not_started() {
        assert!(!UnitStatus::Registered.is_started());
        assert!(UnitStatus::InProgress.is_started());
        assert!(UnitStatus::ShipReady.is_started());
        assert!(UnitStatus::Shipped.is_started());
    }
}
