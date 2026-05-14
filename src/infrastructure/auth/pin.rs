//! Argon2id PIN hashing and verification.
//!
//! Parameters are the OWASP-recommended floor: m = 19 MiB, t = 2, p = 1. An
//! optional pepper (`PIN_PEPPER`) is mixed in as the Argon2 secret. PINs and
//! their hashes are never logged.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};

/// OWASP-recommended Argon2id parameters.
const MEM_KIB: u32 = 19 * 1024;
const TIME_COST: u32 = 2;
const PARALLELISM: u32 = 1;

fn argon2(pepper: Option<&[u8]>) -> anyhow::Result<Argon2<'_>> {
    let params = Params::new(MEM_KIB, TIME_COST, PARALLELISM, None)
        .map_err(|e| anyhow::anyhow!("argon2 params: {e}"))?;
    match pepper {
        Some(secret) => {
            Argon2::new_with_secret(secret, Algorithm::Argon2id, Version::V0x13, params)
                .map_err(|e| anyhow::anyhow!("argon2 secret: {e}"))
        }
        None => Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params)),
    }
}

/// Hash a PIN, producing a PHC string safe to store in `workers.pin_hash`.
pub fn hash_pin(pin: &str, pepper: Option<&[u8]>) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = argon2(pepper)?
        .hash_password(pin.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("hash pin: {e}"))?;
    Ok(hash.to_string())
}

/// Verify a PIN against a stored PHC hash. `Ok(false)` is a wrong PIN;
/// `Err` is a malformed hash or a config problem.
pub fn verify_pin(pin: &str, phc: &str, pepper: Option<&[u8]>) -> anyhow::Result<bool> {
    let parsed = PasswordHash::new(phc).map_err(|e| anyhow::anyhow!("parse pin hash: {e}"))?;
    match argon2(pepper)?.verify_password(pin.as_bytes(), &parsed) {
        Ok(()) => Ok(true),
        Err(argon2::password_hash::Error::Password) => Ok(false),
        Err(e) => Err(anyhow::anyhow!("verify pin: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_then_verify_round_trips() {
        let phc = hash_pin("4271", None).unwrap();
        assert!(verify_pin("4271", &phc, None).unwrap());
        assert!(!verify_pin("0000", &phc, None).unwrap());
    }

    #[test]
    fn hash_is_argon2id_and_salted() {
        let a = hash_pin("4271", None).unwrap();
        let b = hash_pin("4271", None).unwrap();
        assert!(a.starts_with("$argon2id$"));
        assert_ne!(a, b, "each hash must use a fresh salt");
    }

    #[test]
    fn pepper_changes_the_outcome() {
        let phc = hash_pin("4271", Some(b"pepper-one")).unwrap();
        assert!(verify_pin("4271", &phc, Some(b"pepper-one")).unwrap());
        assert!(!verify_pin("4271", &phc, Some(b"pepper-two")).unwrap());
        assert!(!verify_pin("4271", &phc, None).unwrap());
    }
}
