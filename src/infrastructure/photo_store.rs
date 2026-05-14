//! Evidence photo storage.
//!
//! Photo bytes live on a Fly Volume; the database keeps only the SHA-256 digest
//! and the relative path. Phase 1 consumes this to back step evidence; Phase 0
//! just establishes the store directory.

use std::path::PathBuf;

use sha2::{Digest, Sha256};

pub struct PhotoStore {
    root: PathBuf,
}

impl PhotoStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Store `bytes` at `<sn>/<filename>` under the store root. Returns the
    /// `(sha256_hex, relative_path)` pair that the DB will persist.
    pub async fn store(
        &self,
        sn: &str,
        filename: &str,
        bytes: &[u8],
    ) -> anyhow::Result<(String, String)> {
        let digest = sha256_hex(bytes);
        let relative = format!("{sn}/{filename}");
        let absolute = self.root.join(&relative);

        if let Some(parent) = absolute.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&absolute, bytes).await?;

        Ok((digest, relative))
    }
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vector() {
        // SHA-256("abc")
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(sha256_hex(b"abc").len(), 64);
    }
}
