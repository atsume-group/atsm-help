-- 0002_audit_log.sql
-- Append-only audit trail for the Kitting OS.

-- ---------------------------------------------------------------------------
-- audit_events: immutable record of every consequential action (who did what
-- to which subject, with a JSONB payload of details).
-- Retention intent: events are kept for 10 years for compliance/traceability.
-- Append-only: rows are INSERTed only; no UPDATE or DELETE in normal operation.
-- ---------------------------------------------------------------------------
CREATE TABLE audit_events (
    id           UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id    UUID        NOT NULL,
    actor        TEXT        NOT NULL,
    event        TEXT        NOT NULL,
    subject_type TEXT        NOT NULL,
    subject_id   TEXT        NOT NULL,
    payload      JSONB       NOT NULL DEFAULT '{}',
    occurred_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
COMMENT ON TABLE audit_events IS 'Append-only audit trail (who/what/subject + JSONB payload). Retained for 10 years for compliance; no UPDATE or DELETE in normal operation.';

CREATE INDEX idx_audit_events_occurred ON audit_events (tenant_id, occurred_at DESC);
CREATE INDEX idx_audit_events_subject ON audit_events (tenant_id, subject_type, subject_id);
