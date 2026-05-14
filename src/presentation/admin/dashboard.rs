//! 生産管理 — the admin / production-control dashboard (the `Production.html`
//! design, ported to Askama).
//!
//! Rendered server-side. The figures shown are the design's representative
//! snapshot; live SN / progress / worker data flows in once the Phase 1 data
//! layer (units, `unit_progress`, workers) is recording. Gated by the Phase 0
//! tenant session — a dedicated admin session is a Phase 1 concern.

use askama::Template;

use crate::presentation::session_ext::TenantSession;

#[derive(Template)]
#[template(path = "admin/dashboard.html")]
pub struct DashboardTemplate;

/// `GET /admin`
pub async fn show(_gate: TenantSession) -> DashboardTemplate {
    DashboardTemplate
}
