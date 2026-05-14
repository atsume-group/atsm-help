# 6. SQLx 0.8 upgrade for security advisories

## Status

Accepted — 2026-05-14

## Context

The implementation handoff pinned SQLx to the 0.7 line. The first `cargo audit`
run flagged five advisories, all rooted in `sqlx 0.7.4` and its transitive
dependencies:

- **RUSTSEC-2024-0363** — SQLx binary-protocol misinterpretation via truncating
  / overflowing casts. Fixed in `sqlx >= 0.8.1`.
- **RUSTSEC-2026-0098 / 0099 / 0104** — `rustls-webpki` certificate-validation
  bugs and a reachable parser panic.
- **RUSTSEC-2023-0071** — `rsa` "Marvin" timing side-channel (medium, 5.9). `rsa`
  is dragged in by `sqlx-mysql`, which `sqlx-macros-core` pulls in unconditionally
  to support the `query!` macros — even though this project only uses Postgres.

Phase 0 scorecard **category D (Security)** is a hard release gate and requires a
clean audit; non-negotiable #7 forbids deploying without green CI.

## Decision

Upgrade to `sqlx 0.8`. RUSTSEC-2024-0363 is fixed in 0.8.1, and 0.8 moves to a
current `rustls` stack that clears the `rustls-webpki` advisories. The feature
set changes accordingly: `runtime-tokio-rustls` → `runtime-tokio` + `tls-rustls`.

A published security advisory is new information that postdates the planning-time
version pin. A documented CVE outranks a version preference; the pin is
superseded and this ADR is the record of why.

## Consequences

- The "SQLx 0.7系" line in `HANDOFF_PROMPT.md` §2 is superseded by this ADR.
- The SQLx API surface this project uses — `PgPoolOptions`, `sqlx::query`,
  `sqlx::migrate!`, `sqlx::Error` — is unchanged between 0.7 and 0.8, so the
  upgrade is mechanical (Cargo.toml feature names only).
- Any residual advisory with no fixed upgrade available (e.g. `rsa`, if it
  remains via the MySQL macro path) is tracked in `audit.toml` with an explicit
  rationale, so `cargo audit` stays green in CI without hiding real issues.
