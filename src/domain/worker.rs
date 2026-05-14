//! A worker on the floor. PIN material never lives in the domain — hashing and
//! verification are an infrastructure concern (`infrastructure::auth::pin`).

use crate::domain::ids::{TenantId, WorkerId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worker {
    pub id: WorkerId,
    pub tenant_id: TenantId,
    pub display_name: String,
    pub active: bool,
}

impl Worker {
    pub fn new(id: WorkerId, tenant_id: TenantId, display_name: impl Into<String>) -> Self {
        Self {
            id,
            tenant_id,
            display_name: display_name.into(),
            active: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_worker_is_active() {
        let w = Worker::new(WorkerId::new("w-0042").unwrap(), TenantId::random(), "田中");
        assert_eq!(w.id.as_str(), "w-0042");
        assert_eq!(w.display_name, "田中");
        assert!(w.active);
    }
}
