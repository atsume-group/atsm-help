//! GitHub webhook signature verification.
//!
//! GitHub signs each webhook delivery with `X-Hub-Signature-256: sha256=<hex>`,
//! an HMAC-SHA256 of the raw request body keyed by the configured secret. The
//! manual-reload endpoint rejects any request that does not verify.

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Verify a GitHub webhook delivery. `signature_header` is the raw
/// `X-Hub-Signature-256` value (e.g. `sha256=ab12...`). Returns `false` for a
/// missing/empty secret, a malformed header, or a signature mismatch — the
/// caller turns `false` into `401`.
pub fn verify(secret: &[u8], payload: &[u8], signature_header: &str) -> bool {
    // No secret configured -> reject everything. Fail closed.
    if secret.is_empty() {
        return false;
    }

    let hex_sig = match signature_header.strip_prefix("sha256=") {
        Some(s) => s,
        None => return false,
    };
    let sig = match hex::decode(hex_sig) {
        Ok(s) => s,
        Err(_) => return false,
    };

    let mut mac = match HmacSha256::new_from_slice(secret) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(payload);
    // `verify_slice` is constant-time.
    mac.verify_slice(&sig).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hmac::Mac;

    fn sign(secret: &[u8], payload: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret).unwrap();
        mac.update(payload);
        format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
    }

    #[test]
    fn accepts_a_valid_signature() {
        let secret = b"webhook-secret";
        let payload = br#"{"ref":"refs/heads/main"}"#;
        let header = sign(secret, payload);
        assert!(verify(secret, payload, &header));
    }

    #[test]
    fn rejects_a_tampered_payload() {
        let secret = b"webhook-secret";
        let header = sign(secret, br#"{"ref":"refs/heads/main"}"#);
        assert!(!verify(secret, br#"{"ref":"refs/heads/evil"}"#, &header));
    }

    #[test]
    fn rejects_wrong_secret() {
        let payload = b"payload";
        let header = sign(b"secret-a", payload);
        assert!(!verify(b"secret-b", payload, &header));
    }

    #[test]
    fn rejects_missing_prefix() {
        let secret = b"webhook-secret";
        let payload = b"payload";
        let bare = sign(secret, payload).replace("sha256=", "");
        assert!(!verify(secret, payload, &bare));
    }

    #[test]
    fn rejects_when_no_secret_configured() {
        assert!(!verify(b"", b"payload", "sha256=whatever"));
    }
}
