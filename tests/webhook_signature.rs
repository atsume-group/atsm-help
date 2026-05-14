//! Integration test: GitHub manual-reload webhook HMAC-SHA256 verification.
//! A tampered body, a wrong secret, a missing prefix, or an unconfigured
//! secret must all fail closed.

use atsm_help::infrastructure::content::webhook_verify;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Produce a header value exactly as GitHub would: `sha256=<hex>`.
fn github_signature(secret: &[u8], body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret).unwrap();
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

const SECRET: &[u8] = b"the-configured-webhook-secret";
const BODY: &[u8] = br#"{"ref":"refs/heads/main","head_commit":{"id":"abc123"}}"#;

#[test]
fn a_genuine_github_signature_is_accepted() {
    let header = github_signature(SECRET, BODY);
    assert!(webhook_verify::verify(SECRET, BODY, &header));
}

#[test]
fn a_tampered_body_is_rejected() {
    let header = github_signature(SECRET, BODY);
    let tampered = br#"{"ref":"refs/heads/main","head_commit":{"id":"evil99"}}"#;
    assert!(!webhook_verify::verify(SECRET, tampered, &header));
}

#[test]
fn a_wrong_secret_is_rejected() {
    let header = github_signature(b"some-other-secret", BODY);
    assert!(!webhook_verify::verify(SECRET, BODY, &header));
}

#[test]
fn a_missing_sha256_prefix_is_rejected() {
    let header = github_signature(SECRET, BODY).replace("sha256=", "");
    assert!(!webhook_verify::verify(SECRET, BODY, &header));
}

#[test]
fn garbage_signature_is_rejected() {
    assert!(!webhook_verify::verify(
        SECRET,
        BODY,
        "sha256=not-hex-at-all"
    ));
    assert!(!webhook_verify::verify(SECRET, BODY, ""));
}

#[test]
fn an_unconfigured_secret_rejects_everything() {
    // Empty secret -> fail closed, even with an otherwise well-formed header.
    let header = github_signature(b"", BODY);
    assert!(!webhook_verify::verify(b"", BODY, &header));
}
