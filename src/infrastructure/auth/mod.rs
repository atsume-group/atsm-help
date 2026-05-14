//! Authentication primitives: Argon2id PIN hashing, brute-force throttling,
//! signed QR tokens, and cookie sessions.

pub mod pin;
pub mod qr_token;
pub mod session;
pub mod throttle;
