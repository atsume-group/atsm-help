# 002 — PIN and QR authentication

## Status

Accepted

## Context

The system replaces a paper-based workflow on a factory floor. Workers use
shared tablets with gloves; logins must be fast and not depend on per-worker
hardware tokens or email. Phase 0 only needs to gate manual viewing for a
tenant; Phase 1 needs per-worker identity so every step check is attributable to
a person. We also need the design to be multi-tenant-ready and to resist
credential brute-forcing on a shared device.

## Decision

A PIN-based scheme, with QR as a convenience layer added in Phase 1:

- **Phase 0 — tenant PIN.** A single tenant-wide shared PIN gates `/m/...`
  (manual viewing). Bootstrapped from `INITIAL_TENANT_PIN`, changed to a real
  value in production.
- **Phase 1 — worker PIN.** Each worker has an individual PIN. QR codes encode a
  short-lived signed token that *prefills the worker ID* on the login form — the
  PIN is still required. QR is prefill only, never a credential by itself.
- **Hashing — Argon2id**, with OWASP-recommended parameters: memory `m = 19 MiB`,
  iterations `t = 2`, parallelism `p = 1` (or stronger). An optional `PIN_PEPPER`
  is applied. PINs are never logged, never put in URLs, never in error messages.
- **Lockout.** 5 failed attempts within 15 minutes locks that worker/IP pair for
  15 minutes, counted on `(IP, worker_id)`.
- **Sessions.** Server-side session with a cookie that is `HttpOnly`, `Secure`,
  `SameSite=Lax`.

## Consequences

- Fast floor logins with no per-worker hardware; QR prefill removes typo-prone ID
  entry without weakening the credential.
- Phase 0 ships with the tenant PIN alone; the worker-PIN and QR paths are
  layered in for Phase 1 without changing the Phase 0 routes.
- Argon2id with OWASP params makes offline cracking of a leaked hash expensive;
  the pepper adds defence if the DB alone leaks.
- Lockout caps online brute-force on shared devices at a known rate.
- Cost: a forgotten worker PIN needs an admin reset flow (Phase 1 scope), and
  lockout can briefly block a fat-fingered worker — an acceptable trade for the
  brute-force protection.
