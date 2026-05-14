//! Phase 0 use case — resolve a manual version for the read-only viewer.
//!
//! This is the whole of Phase 0's "business logic": pick the right
//! `ManualVersion` (a specific git ref, or the current published one) and hand
//! it to the presentation layer to render. No auth, no mutation.

use std::sync::Arc;

use crate::{
    application::ports::ManualRepo,
    domain::{
        ids::{KitId, ManualRef, TenantId},
        kit::{Kit, ManualVersion},
    },
};

#[derive(Debug, thiserror::Error)]
pub enum ViewManualError {
    #[error("manual not found")]
    NotFound,
    #[error(transparent)]
    Infra(#[from] anyhow::Error),
}

#[derive(Clone)]
pub struct ViewManual {
    manuals: Arc<dyn ManualRepo>,
}

impl ViewManual {
    pub fn new(manuals: Arc<dyn ManualRepo>) -> Self {
        Self { manuals }
    }

    /// Resolve a manual for viewing. `manual_ref = None` means "the current
    /// published version of this kit".
    pub async fn resolve(
        &self,
        tenant: TenantId,
        kit: &KitId,
        manual_ref: Option<&ManualRef>,
    ) -> Result<ManualVersion, ViewManualError> {
        let found = match manual_ref {
            Some(r) => self.manuals.version(tenant, kit, r).await?,
            None => self.manuals.published_version(tenant, kit).await?,
        };
        found.ok_or(ViewManualError::NotFound)
    }

    /// List the kits available to a tenant — the manual viewer's index page.
    pub async fn list_kits(&self, tenant: TenantId) -> Result<Vec<Kit>, ViewManualError> {
        Ok(self.manuals.list_kits(tenant).await?)
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;

    use super::*;
    use crate::domain::kit::PublicState;

    struct FakeManualRepo {
        version: Option<ManualVersion>,
    }

    #[async_trait]
    impl ManualRepo for FakeManualRepo {
        async fn published_version(
            &self,
            _t: TenantId,
            _k: &KitId,
        ) -> anyhow::Result<Option<ManualVersion>> {
            Ok(self.version.clone())
        }

        async fn version(
            &self,
            _t: TenantId,
            _k: &KitId,
            _r: &ManualRef,
        ) -> anyhow::Result<Option<ManualVersion>> {
            Ok(self.version.clone())
        }

        async fn list_kits(&self, _t: TenantId) -> anyhow::Result<Vec<Kit>> {
            Ok(vec![Kit {
                id: KitId::new("KIT-A1").unwrap(),
                name: "IoT Hub Box".into(),
            }])
        }
    }

    fn sample_manual() -> ManualVersion {
        ManualVersion {
            kit_id: KitId::new("KIT-A1").unwrap(),
            kit_name: "IoT Hub Box".to_string(),
            manual_ref: ManualRef::new("kit-a1-v1.0").unwrap(),
            public_state: PublicState::Published,
            meta: crate::domain::kit::KitMeta::default(),
            bom: vec![],
            phases: vec![],
            steps: vec![],
        }
    }

    #[tokio::test]
    async fn resolves_published_when_ref_omitted() {
        let uc = ViewManual::new(Arc::new(FakeManualRepo {
            version: Some(sample_manual()),
        }));
        let m = uc
            .resolve(TenantId::random(), &KitId::new("KIT-A1").unwrap(), None)
            .await
            .unwrap();
        assert_eq!(m.manual_ref.as_str(), "kit-a1-v1.0");
    }

    #[tokio::test]
    async fn resolves_specific_ref() {
        let uc = ViewManual::new(Arc::new(FakeManualRepo {
            version: Some(sample_manual()),
        }));
        let r = ManualRef::new("kit-a1-v1.0").unwrap();
        let m = uc
            .resolve(TenantId::random(), &KitId::new("KIT-A1").unwrap(), Some(&r))
            .await
            .unwrap();
        assert!(m.is_published());
    }

    #[tokio::test]
    async fn missing_manual_maps_to_not_found() {
        let uc = ViewManual::new(Arc::new(FakeManualRepo { version: None }));
        let r = uc
            .resolve(TenantId::random(), &KitId::new("KIT-A1").unwrap(), None)
            .await;
        assert!(matches!(r, Err(ViewManualError::NotFound)));
    }

    #[tokio::test]
    async fn lists_kits() {
        let uc = ViewManual::new(Arc::new(FakeManualRepo { version: None }));
        let kits = uc.list_kits(TenantId::random()).await.unwrap();
        assert_eq!(kits.len(), 1);
        assert_eq!(kits[0].id.as_str(), "KIT-A1");
    }
}
