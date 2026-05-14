//! Signed QR tokens for Phase 1 worker-id prefill.
//!
//! A token is `worker_id.exp.sig` where `sig = HMAC-SHA256(secret,
//! "worker_id.exp")`. The QR only *prefills* the worker id on the login screen
//! — the worker still enters their PIN, so a leaked QR is not a credential.
//!
//! Implemented now (small, self-contained); consumed by the Phase 1 router.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use time::OffsetDateTime;

type HmacSha256 = Hmac<Sha256>;

/// Issue a token for `worker_id` valid until `expires_at`.
pub fn issue(secret: &[u8], worker_id: &str, expires_at: OffsetDateTime) -> anyhow::Result<String> {
    let exp = expires_at.unix_timestamp();
    let payload = format!("{worker_id}.{exp}");
    let sig = sign(secret, payload.as_bytes())?;
    Ok(format!("{payload}.{sig}"))
}

/// Verify a token. Returns the worker id if the signature is valid and the
/// token has not expired, otherwise `None`. `Err` is a config problem.
pub fn verify(secret: &[u8], token: &str, now: OffsetDateTime) -> anyhow::Result<Option<String>> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Ok(None);
    }
    let (worker_id, exp_str, sig_hex) = (parts[0], parts[1], parts[2]);

    let payload = format!("{worker_id}.{exp_str}");
    if !verify_sig(secret, payload.as_bytes(), sig_hex)? {
        return Ok(None);
    }

    let exp: i64 = match exp_str.parse() {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    if exp <= now.unix_timestamp() {
        return Ok(None);
    }

    Ok(Some(worker_id.to_string()))
}

fn sign(secret: &[u8], msg: &[u8]) -> anyhow::Result<String> {
    let mut mac =
        HmacSha256::new_from_slice(secret).map_err(|e| anyhow::anyhow!("hmac key: {e}"))?;
    mac.update(msg);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

/// Constant-time signature check (delegated to the `hmac` crate).
fn verify_sig(secret: &[u8], msg: &[u8], sig_hex: &str) -> anyhow::Result<bool> {
    let sig = match hex::decode(sig_hex) {
        Ok(s) => s,
        Err(_) => return Ok(false),
    };
    let mut mac =
        HmacSha256::new_from_slice(secret).map_err(|e| anyhow::anyhow!("hmac key: {e}"))?;
    mac.update(msg);
    Ok(mac.verify_slice(&sig).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    #[test]
    fn issued_token_verifies() {
        let secret = b"qr-signing-secret";
        let now = OffsetDateTime::UNIX_EPOCH;
        let token = issue(secret, "w-0042", now + Duration::hours(1)).unwrap();
        assert_eq!(
            verify(secret, &token, now).unwrap().as_deref(),
            Some("w-0042")
        );
    }

    #[test]
    fn expired_token_rejected() {
        let secret = b"qr-signing-secret";
        let now = OffsetDateTime::UNIX_EPOCH;
        let token = issue(secret, "w-0042", now + Duration::hours(1)).unwrap();
        let later = now + Duration::hours(2);
        assert_eq!(verify(secret, &token, later).unwrap(), None);
    }

    #[test]
    fn tampered_token_rejected() {
        let secret = b"qr-signing-secret";
        let now = OffsetDateTime::UNIX_EPOCH;
        let token = issue(secret, "w-0042", now + Duration::hours(1)).unwrap();
        let forged = token.replace("w-0042", "w-9999");
        assert_eq!(verify(secret, &forged, now).unwrap(), None);
    }

    #[test]
    fn wrong_secret_rejected() {
        let now = OffsetDateTime::UNIX_EPOCH;
        let token = issue(b"secret-a", "w-0042", now + Duration::hours(1)).unwrap();
        assert_eq!(verify(b"secret-b", &token, now).unwrap(), None);
    }
}
