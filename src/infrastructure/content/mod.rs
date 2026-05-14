//! Manual content — sourced from the `kitting-manuals` git repository, parsed
//! from `manifest.toml`, and cached in memory. Reloaded at startup and on the
//! GitHub manual-reload webhook.

pub mod git_loader;
pub mod manifest;
pub mod webhook_verify;

use std::{collections::BTreeMap, sync::RwLock};

use anyhow::Context;

use crate::domain::{
    ids::KitId,
    kit::{Kit, ManualVersion},
};
use git_loader::ManualSource;
use manifest::ParsedManual;

/// In-memory cache of parsed kit manuals. Loaded at startup and atomically
/// swapped on the manual-reload webhook.
#[derive(Default)]
pub struct ContentStore {
    manuals: RwLock<BTreeMap<String, ParsedManual>>,
}

impl ContentStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sync the source, re-scan `kits/*/manifest.toml`, parse every manifest,
    /// and atomically swap in the new set. Returns the number of kits loaded.
    /// A parse failure aborts the swap — a bad manifest never replaces a good
    /// one in memory.
    pub async fn reload(&self, source: &dyn ManualSource) -> anyhow::Result<usize> {
        source.sync().await.context("syncing manual source")?;

        let kits_dir = source.root().join("kits");
        let mut next: BTreeMap<String, ParsedManual> = BTreeMap::new();

        if kits_dir.is_dir() {
            let mut entries = tokio::fs::read_dir(&kits_dir)
                .await
                .with_context(|| format!("reading {}", kits_dir.display()))?;
            while let Some(entry) = entries.next_entry().await? {
                let manifest_path = entry.path().join("manifest.toml");
                if manifest_path.is_file() {
                    let raw = tokio::fs::read_to_string(&manifest_path)
                        .await
                        .with_context(|| format!("reading {}", manifest_path.display()))?;
                    let parsed = manifest::parse_manifest(&raw)
                        .with_context(|| format!("parsing {}", manifest_path.display()))?;
                    next.insert(parsed.kit.id.as_str().to_string(), parsed);
                }
            }
        }

        let count = next.len();
        {
            let mut guard = self.manuals.write().unwrap_or_else(|p| p.into_inner());
            *guard = next;
        }
        tracing::info!(kits = count, "manual content reloaded");
        Ok(count)
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, BTreeMap<String, ParsedManual>> {
        self.manuals.read().unwrap_or_else(|p| p.into_inner())
    }

    /// The manual version for a kit, if loaded.
    pub fn get(&self, kit: &KitId) -> Option<ManualVersion> {
        self.read().get(kit.as_str()).map(|p| p.version.clone())
    }

    /// Every kit currently loaded.
    pub fn list_kits(&self) -> Vec<Kit> {
        self.read().values().map(|p| p.kit.clone()).collect()
    }

    /// Number of kits loaded — used by `/readyz`.
    pub fn kit_count(&self) -> usize {
        self.read().len()
    }
}
