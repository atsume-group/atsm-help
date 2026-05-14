# Atsume THE HELP / Kitting OS

Serial-traced, poka-yoke kitting workflow system for Atsume Inc.'s IoT / edge-device
kitting line (~1,000 units/month).

This is the **application repository** (`atsm-help`, GitHub org `atsume-group`).
Manual content lives in a **separate repository**, [`kitting-manuals`](https://github.com/atsume-group/atsm-help-kitting-manuals),
which is cloned at startup and hot-reloaded via a GitHub webhook. See
[`docs/manual-repo-setup.md`](docs/manual-repo-setup.md).

## Core ideas

1. **Serial trace** — the unit of management is the SN (serial number). Every record
   is keyed on the SN.
2. **Poka-yoke** — `ship_ready` never becomes true until all 28 KIT-A1 step checks
   are complete. Exceptions require two-person approval and an audit log entry.

Phases ship from one binary:

| Phase | Scope | State |
|---|---|---|
| **Phase 0** | Manual viewing only (3 layouts), tenant PIN gate | production target |
| **Phase 1** | Worker PIN + QR, poka-yoke progress recording | scaffolding |
| **Phase 2** | Settlement / invoicing | DB tables only |

## Tech stack

| Layer | Technology |
|---|---|
| Language | Rust (stable, pinned in `rust-toolchain.toml`) |
| HTTP | Axum 0.7 |
| Templates | Askama 0.12 |
| DB driver | SQLx 0.7 (`runtime-tokio-rustls`, `postgres`, `macros`, `migrate`) |
| Database | PostgreSQL 15+ |
| Logging | `tracing` + `tracing-subscriber` (JSON output) |
| Frontend | htmx 1.9 + `bold.css` / `portal.css` |
| Auth | Argon2id PIN hashing |
| Infra | Fly.io (`nrt` / Tokyo primary region, Managed Postgres) |

## Architecture

Four-layer clean architecture; dependencies point inward only:

```
domain  ←  application  ←  infrastructure  ←  presentation
```

- `domain/` — pure value objects + the poka-yoke `is_ship_ready` function. No I/O.
- `application/` — use cases composed from domain logic; ports (traits) live here.
- `infrastructure/` — Postgres repositories, auth, the `ManualSource` git loader.
- `presentation/` — Axum routers, Askama templates, middleware.

Full spec: [`docs/00-architecture.md`](docs/00-architecture.md).
Design decisions: [`docs/decisions/`](docs/decisions/).

## Local development

Prerequisites: Rust (via `rustup`, toolchain auto-selected), Docker (for local
Postgres), `sqlx-cli` (`cargo install sqlx-cli --no-default-features --features postgres`).

```bash
# 1. Environment
cp .env.example .env
#    The defaults work for local dev. COOKIE_KEY / PIN_PEPPER may be left empty
#    in development; generate real values for staging/production.

# 2. Local Postgres
docker run --name help-pg -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=help_dev -p 5432:5432 -d postgres:15
sqlx migrate run                     # applies migrations/0001..0003

# 3. Manual content
#    MANUAL_SOURCE=local (the default) reads MANUAL_LOCAL_PATH, which points at
#    the sibling kitting-manuals checkout (../../kitting-manuals). Clone it there:
#      git clone https://github.com/atsume-group/atsm-help-kitting-manuals.git ../../kitting-manuals

# 4. Run
cargo run                            # serves on http://0.0.0.0:8080

# 5. Test
cargo test                           # unit + integration
cargo test --all                     # everything, all targets
```

## QA gates

These run in CI on every push and must all pass before deploy:

```bash
cargo fmt --check                    # formatting
cargo clippy -- -D warnings          # lints, warnings are errors
cargo test --all                     # unit + integration + e2e
cargo audit                          # no High/Critical advisories
```

Coverage targets: domain layer ≥ 90%, application layer ≥ 70%
(measured with `cargo llvm-cov` branch coverage).

## Deploy

Production runs on Fly.io in the `nrt` (Tokyo) region as Fly app `atsm-help`.
Deploy is `fly deploy`; secrets are injected with `fly secrets set` and are never
committed. The full deploy, rollback, secret-rotation, and incident-response
procedures are in [`docs/runbook.md`](docs/runbook.md).
