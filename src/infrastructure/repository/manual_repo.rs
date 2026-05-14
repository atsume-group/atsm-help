//! Phase 0 `ManualRepo` — backed by the in-memory `ContentStore` that is loaded
//! from the `kitting-manuals` git repository.
//!
//! Tenant scoping is a no-op in Phase 0 (single tenant on a shared content
//! repo); the trait signature already carries `TenantId`, so going multi-tenant
//! later needs no change here.

use std::sync::Arc;

use async_trait::async_trait;

use crate::{
    application::ports::ManualRepo,
    domain::{
        ids::{KitId, ManualRef, TenantId},
        kit::{Kit, ManualVersion},
    },
    infrastructure::content::ContentStore,
};

pub struct ContentManualRepo {
    store: Arc<ContentStore>,
}

impl ContentManualRepo {
    pub fn new(store: Arc<ContentStore>) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ManualRepo for ContentManualRepo {
    async fn published_version(
        &self,
        _tenant: TenantId,
        kit: &KitId,
    ) -> anyhow::Result<Option<ManualVersion>> {
        Ok(self.store.get(kit).filter(ManualVersion::is_published))
    }

    async fn version(
        &self,
        _tenant: TenantId,
        kit: &KitId,
        manual_ref: &ManualRef,
    ) -> anyhow::Result<Option<ManualVersion>> {
        Ok(self.store.get(kit).filter(|m| &m.manual_ref == manual_ref))
    }

    async fn list_kits(&self, _tenant: TenantId) -> anyhow::Result<Vec<Kit>> {
        Ok(self.store.list_kits())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::content::{git_loader::LocalDirManualSource, ContentStore};

    /// Loads the real `kitting-manuals` checkout that sits beside the project.
    async fn loaded_store() -> Option<Arc<ContentStore>> {
        let store = Arc::new(ContentStore::new());
        let source = LocalDirManualSource::new("../../kitting-manuals");
        match store.reload(&source).await {
            Ok(n) if n > 0 => Some(store),
            _ => None,
        }
    }

    #[tokio::test]
    async fn serves_kit_a1_from_the_manuals_repo() {
        let Some(store) = loaded_store().await else {
            // manuals checkout not present in this environment — skip.
            return;
        };
        let repo = ContentManualRepo::new(store);
        let kit = KitId::new("KIT-A1").unwrap();
        let manual = repo
            .published_version(TenantId::random(), &kit)
            .await
            .unwrap()
            .expect("KIT-A1 should be published");
        assert_eq!(manual.step_count(), 28);
        assert!(manual.is_published());
    }
}
