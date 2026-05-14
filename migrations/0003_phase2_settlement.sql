-- 0003_phase2_settlement.sql
-- Phase 2 settlement schema: per-kit pricing, per-worker coefficients, and
-- monthly worker invoices with line items. DDL is complete and
-- forward-compatible; no application code uses these tables yet.

-- ---------------------------------------------------------------------------
-- prices: effective-dated price (in minor currency units) per kit.
-- ---------------------------------------------------------------------------
CREATE TABLE prices (
    tenant_id      UUID        NOT NULL,
    kit_id         TEXT        NOT NULL,
    minor_units    BIGINT      NOT NULL,
    effective_from TIMESTAMPTZ NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, kit_id, effective_from)
);
COMMENT ON TABLE prices IS 'Effective-dated price (minor currency units) per kit, used to value completed units.';

CREATE INDEX idx_prices_kit ON prices (tenant_id, kit_id);

CREATE TRIGGER trg_prices_updated_at
    BEFORE UPDATE ON prices
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- coefficients: effective-dated per-worker pay multiplier in basis points
-- (10000 = 1.0x).
-- ---------------------------------------------------------------------------
CREATE TABLE coefficients (
    tenant_id      UUID        NOT NULL,
    worker_id      TEXT        NOT NULL,
    basis_points   INT         NOT NULL DEFAULT 10000,
    effective_from TIMESTAMPTZ NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, worker_id, effective_from)
);
COMMENT ON TABLE coefficients IS 'Effective-dated per-worker pay multiplier in basis points (10000 = 1.0x).';

CREATE INDEX idx_coefficients_worker ON coefficients (tenant_id, worker_id);

CREATE TRIGGER trg_coefficients_updated_at
    BEFORE UPDATE ON coefficients
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- invoices: a monthly settlement statement for one worker; finalized_at is
-- set once the invoice is closed.
-- ---------------------------------------------------------------------------
CREATE TABLE invoices (
    id                UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id         UUID        NOT NULL,
    worker_id         TEXT        NOT NULL,
    period_year       INT         NOT NULL,
    period_month      INT         NOT NULL CHECK (period_month BETWEEN 1 AND 12),
    total_minor_units BIGINT      NOT NULL DEFAULT 0,
    finalized_at      TIMESTAMPTZ NULL,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, worker_id, period_year, period_month)
);
COMMENT ON TABLE invoices IS 'Monthly settlement statement for one worker; finalized_at is set when the invoice is closed.';

CREATE INDEX idx_invoices_worker ON invoices (tenant_id, worker_id);
CREATE INDEX idx_invoices_period ON invoices (tenant_id, period_year, period_month);

CREATE TRIGGER trg_invoices_updated_at
    BEFORE UPDATE ON invoices
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ---------------------------------------------------------------------------
-- invoice_lines: one line per shipped unit on an invoice; records the base
-- price, the applied coefficient, and the resulting paid amount.
-- ---------------------------------------------------------------------------
CREATE TABLE invoice_lines (
    invoice_id               UUID        NOT NULL REFERENCES invoices (id) ON DELETE CASCADE,
    tenant_id                UUID        NOT NULL,
    sn                       TEXT        NOT NULL,
    base_minor_units         BIGINT      NOT NULL,
    coefficient_basis_points INT         NOT NULL,
    paid_minor_units         BIGINT      NOT NULL,
    created_at               TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (invoice_id, sn)
);
COMMENT ON TABLE invoice_lines IS 'One line per unit on an invoice; records base price, applied coefficient, and resulting paid amount.';

CREATE INDEX idx_invoice_lines_tenant ON invoice_lines (tenant_id);
CREATE INDEX idx_invoice_lines_sn ON invoice_lines (tenant_id, sn);
