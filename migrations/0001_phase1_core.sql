-- 0001_phase1_core.sql
-- Phase 1 core schema for the Atsume THE HELP / Kitting OS.
-- Multi-tenant kitting workflow: tenants own kits, manual versions, steps,
-- workers, units and their per-step progress + evidence.
-- Every table is tenant-scoped (tenant_id first column) for row isolation.

-- ---------------------------------------------------------------------------
-- updated_at trigger function: bumps updated_at on every UPDATE.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- ---------------------------------------------------------------------------
-- tenants: top-level account boundary; every other row references a tenant.
-- ---------------------------------------------------------------------------
CREATE TABLE tenants (
    id         UUID        PRIMARY KEY,
    name       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
COMMENT ON TABLE tenants IS 'Top-level account boundary; all domain rows are scoped to a tenant for isolation.';

CREATE TRIGGER trg_tenants_updated_at
    BEFORE UPDATE ON tenants
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- kits: a product/assembly type that gets kitted (KitId = validated TEXT).
-- ---------------------------------------------------------------------------
CREATE TABLE kits (
    tenant_id  UUID        NOT NULL,
    id         TEXT        NOT NULL,
    name       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, id)
);
COMMENT ON TABLE kits IS 'A product/assembly type that gets kitted; identified by a tenant-scoped KitId.';

CREATE TRIGGER trg_kits_updated_at
    BEFORE UPDATE ON kits
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- manual_versions: a versioned work instruction (ManualRef) for a kit, with
-- a publication lifecycle (draft -> published -> archived).
-- ---------------------------------------------------------------------------
CREATE TABLE manual_versions (
    tenant_id    UUID        NOT NULL,
    kit_id       TEXT        NOT NULL,
    manual_ref   TEXT        NOT NULL,
    public_state TEXT        NOT NULL CHECK (public_state IN ('draft', 'published', 'archived')),
    published_at TIMESTAMPTZ NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, kit_id, manual_ref),
    FOREIGN KEY (tenant_id, kit_id) REFERENCES kits (tenant_id, id)
);
COMMENT ON TABLE manual_versions IS 'Versioned work instruction (ManualRef) for a kit, with a draft/published/archived lifecycle.';

CREATE INDEX idx_manual_versions_kit ON manual_versions (tenant_id, kit_id);
CREATE INDEX idx_manual_versions_state ON manual_versions (tenant_id, public_state, updated_at);

CREATE TRIGGER trg_manual_versions_updated_at
    BEFORE UPDATE ON manual_versions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- steps: ordered checklist entries within a manual version; each step belongs
-- to a phase and may require evidence to be captured on check.
-- ---------------------------------------------------------------------------
CREATE TABLE steps (
    tenant_id         UUID        NOT NULL,
    kit_id            TEXT        NOT NULL,
    manual_ref        TEXT        NOT NULL,
    step_no           INT         NOT NULL CHECK (step_no >= 1),
    phase             TEXT        NOT NULL CHECK (phase IN ('preparation', 'assembly', 'software', 'inspection')),
    title             TEXT        NOT NULL,
    requires_evidence BOOLEAN     NOT NULL DEFAULT false,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, kit_id, manual_ref, step_no),
    FOREIGN KEY (tenant_id, kit_id, manual_ref)
        REFERENCES manual_versions (tenant_id, kit_id, manual_ref)
);
COMMENT ON TABLE steps IS 'Ordered checklist entries within a manual version; each belongs to a phase and may require evidence.';

CREATE INDEX idx_steps_manual ON steps (tenant_id, kit_id, manual_ref);
CREATE INDEX idx_steps_phase ON steps (tenant_id, phase);

CREATE TRIGGER trg_steps_updated_at
    BEFORE UPDATE ON steps
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- workers: shop-floor operators who check off steps; PIN auth + lockout
-- counters (pin_hash is an Argon2id PHC string, NULL until set in Phase 1).
-- ---------------------------------------------------------------------------
CREATE TABLE workers (
    tenant_id       UUID        NOT NULL,
    id              TEXT        NOT NULL,
    display_name    TEXT        NOT NULL,
    pin_hash        TEXT        NULL,
    active          BOOLEAN     NOT NULL DEFAULT true,
    failed_attempts INT         NOT NULL DEFAULT 0,
    locked_until    TIMESTAMPTZ NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, id)
);
COMMENT ON TABLE workers IS 'Shop-floor operators who check off steps; pin_hash is an Argon2id PHC string with lockout counters.';

CREATE INDEX idx_workers_active ON workers (tenant_id, active);

CREATE TRIGGER trg_workers_updated_at
    BEFORE UPDATE ON workers
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- units: a physical serial-numbered item being kitted against a manual;
-- status moves registered -> in_progress -> ship_ready -> shipped.
-- ---------------------------------------------------------------------------
CREATE TABLE units (
    tenant_id  UUID        NOT NULL,
    sn         TEXT        NOT NULL,
    kit_id     TEXT        NOT NULL,
    manual_ref TEXT        NOT NULL,
    status     TEXT        NOT NULL DEFAULT 'registered'
                   CHECK (status IN ('registered', 'in_progress', 'ship_ready', 'shipped')),
    worker_id  TEXT        NULL,
    started_at TIMESTAMPTZ NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, sn),
    FOREIGN KEY (tenant_id, kit_id) REFERENCES kits (tenant_id, id)
);
COMMENT ON TABLE units IS 'A physical serial-numbered item being kitted against a manual; status tracks its lifecycle.';

CREATE INDEX idx_units_kit ON units (tenant_id, kit_id);
CREATE INDEX idx_units_worker ON units (tenant_id, worker_id);
CREATE INDEX idx_units_status ON units (tenant_id, status, updated_at);

CREATE TRIGGER trg_units_updated_at
    BEFORE UPDATE ON units
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- unit_progress: one row per (unit, step) check. The UNIQUE constraint
-- enforces the poka-yoke "no duplicate check" rule at the DB layer.
-- ---------------------------------------------------------------------------
CREATE TABLE unit_progress (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id  UUID        NOT NULL,
    sn         TEXT        NOT NULL,
    step_no    INT         NOT NULL,
    worker_id  TEXT        NOT NULL,
    checked_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, sn) REFERENCES units (tenant_id, sn),
    UNIQUE (tenant_id, sn, step_no)
);
COMMENT ON TABLE unit_progress IS 'One row per (unit, step) check; UNIQUE (tenant_id, sn, step_no) enforces the poka-yoke no-duplicate-check rule.';

CREATE INDEX idx_unit_progress_sn ON unit_progress (tenant_id, sn);

-- ---------------------------------------------------------------------------
-- evidence: photo / scan / auto_value captured for a step check; sha256 is a
-- 64-hex content hash, relative_path points into the uploads store.
-- ---------------------------------------------------------------------------
CREATE TABLE evidence (
    id            UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id     UUID        NOT NULL,
    progress_id   UUID        NOT NULL REFERENCES unit_progress (id) ON DELETE CASCADE,
    kind          TEXT        NOT NULL CHECK (kind IN ('photo', 'scan', 'auto_value')),
    sha256        TEXT        NOT NULL CHECK (char_length(sha256) = 64),
    relative_path TEXT        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
COMMENT ON TABLE evidence IS 'Photo/scan/auto_value captured for a step check; sha256 is a 64-hex content hash, relative_path points into the uploads store.';

CREATE INDEX idx_evidence_progress ON evidence (progress_id);
CREATE INDEX idx_evidence_tenant ON evidence (tenant_id);
