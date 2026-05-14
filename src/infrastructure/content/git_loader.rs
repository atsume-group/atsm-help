//! Manual content sources.
//!
//! `ManualSource` abstracts *where* the manuals come from. Two implementations:
//! `GitManualSource` (production — clone/pull the `kitting-manuals` repo) and
//! `LocalDirManualSource` (dev / tests / CI — point at a directory on disk).
//!
//! The git implementation shells out to the `git` CLI rather than embedding a
//! git library — see ADR 005. The runtime image ships `git`.

use std::path::{Path, PathBuf};

use anyhow::Context;
use async_trait::async_trait;
use tokio::process::Command;

#[async_trait]
pub trait ManualSource: Send + Sync {
    /// Ensure the content is present locally and up to date.
    async fn sync(&self) -> anyhow::Result<()>;
    /// Filesystem root that contains the `kits/` directory.
    fn root(&self) -> &Path;
}

/// Reads manuals from a local directory. `sync` is a no-op — used for dev,
/// tests and CI where the manuals are checked out alongside the app.
pub struct LocalDirManualSource {
    root: PathBuf,
}

impl LocalDirManualSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

#[async_trait]
impl ManualSource for LocalDirManualSource {
    async fn sync(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn root(&self) -> &Path {
        &self.root
    }
}

/// Clones (depth 1) or pulls the manuals repository via the `git` CLI.
pub struct GitManualSource {
    url: String,
    dir: PathBuf,
}

impl GitManualSource {
    pub fn new(url: impl Into<String>, dir: impl Into<PathBuf>) -> Self {
        Self {
            url: url.into(),
            dir: dir.into(),
        }
    }
}

#[async_trait]
impl ManualSource for GitManualSource {
    async fn sync(&self) -> anyhow::Result<()> {
        if self.dir.join(".git").is_dir() {
            run_git(&self.dir, &["pull", "--rebase", "--quiet"]).await
        } else {
            if let Some(parent) = self.dir.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            let dir = self.dir.to_string_lossy().to_string();
            run_git(
                Path::new("."),
                &["clone", "--depth", "1", "--quiet", &self.url, &dir],
            )
            .await
        }
    }

    fn root(&self) -> &Path {
        &self.dir
    }
}

async fn run_git(cwd: &Path, args: &[&str]) -> anyhow::Result<()> {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .await
        .context("failed to spawn git — is it on PATH?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("git {:?} failed: {}", args, stderr.trim());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn local_source_sync_is_a_noop() {
        let src = LocalDirManualSource::new("/tmp/whatever");
        assert!(src.sync().await.is_ok());
        assert_eq!(src.root(), Path::new("/tmp/whatever"));
    }
}
