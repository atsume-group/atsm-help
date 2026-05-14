# 001 — Four-layer clean architecture

## Status

Accepted

## Context

The Kitting OS ships in three phases from a single binary: Phase 0 (manual
viewing), Phase 1 (poka-yoke progress recording), Phase 2 (settlement). The
poka-yoke `ship_ready` rule is the safety-critical core and must be trivially
unit-testable and unchanged across phase boundaries. We need a structure that
keeps business rules independent of Axum, SQLx, and Askama so that adding Phase 1
and Phase 2 does not force rewrites of decided logic.

## Decision

Adopt a four-layer clean architecture with dependencies pointing inward only:

```
domain  ←  application  ←  infrastructure  ←  presentation
```

- **`domain/`** — pure value objects, newtype IDs, and the poka-yoke functions.
  No `async`, no I/O, no framework types. Depends on nothing.
- **`application/`** — use cases that compose domain logic. Defines `ports.rs`
  traits (`ManualRepo`, `UnitRepo`, `ProgressRepo`, `Clock`) that outer layers
  implement.
- **`infrastructure/`** — implements the ports: Postgres repositories, Argon2id
  auth, the `ManualSource` git loader, `SystemClock`.
- **`presentation/`** — Axum routers, Askama templates, middleware. Wires
  infrastructure into application use cases at startup.

The compiler enforces the direction: inner layers do not name outer types.

## Consequences

- The poka-yoke rule is a pure function tested with plain `#[test]` — no DB, no
  HTTP harness — satisfying the "block at 27/28, allow at 28/28" requirement
  cheaply and with high branch coverage.
- Phase 1 and Phase 2 are added by extending `application/` and `presentation/`;
  `domain/` stays stable, so decided logic is not rewritten.
- Tests can substitute a `FixedClock` and in-memory or local-dir port
  implementations, keeping unit tests fast and deterministic.
- Cost: more modules and explicit trait boundaries than a flat handler-and-query
  layout. Accepted — the safety-critical domain and the multi-phase roadmap make
  the isolation worth it.
