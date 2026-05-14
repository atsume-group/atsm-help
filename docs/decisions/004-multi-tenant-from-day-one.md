# 004 — Multi-tenant from day one

## Status

Accepted

## Context

Phase 0 through Phase 2 serve a single tenant: Atsume Inc.'s own kitting line.
Phase 3, however, is to offer the Kitting OS as a SaaS to other manufacturers.
Retrofitting tenancy onto a single-tenant schema later is a high-risk migration:
backfilling a `tenant_id` onto populated tables, rewriting every query and index,
and re-auditing every access path. Doing it up front costs almost nothing because
there is exactly one tenant to seed.

## Decision

Every table carries `tenant_id UUID NOT NULL` from the first migration
(`0001_phase1_core.sql`) onward, including audit and settlement tables:

- `tenant_id` is part of the primary or natural key and leads every multi-column
  index — e.g. `(tenant_id, sn)`, `(tenant_id, status, updated_at)`.
- Every query filters by `tenant_id`. The `presentation/middleware/tenant.rs`
  middleware resolves the tenant from the host or path and injects a `TenantId`
  into the request context; no use case runs without one.
- In Phases 0–2 there is a single seeded tenant row; the column is present but
  effectively constant.

## Consequences

- Phase 3 SaaS needs **no DDL change** — no schema migration, no index rebuild,
  no backfill on production data.
- Tenant isolation is enforced uniformly: a query that forgets `tenant_id` is a
  reviewable, greppable defect rather than a silent cross-tenant leak introduced
  during a future migration.
- Indexes are correctly shaped for multi-tenant access from the start, so query
  plans do not regress when a second tenant is added.
- Cost: every table definition, every query, and every index is slightly more
  verbose, and Phases 0–2 carry a column they do not vary. Accepted — the column
  is cheap now and the migration it avoids is expensive and risky later.
