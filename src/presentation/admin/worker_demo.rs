//! 作業者画面（デモ） — an interactive demo of the worker's smartphone
//! checklist screen. Static page; the walkthrough is driven client-side by
//! `static/worker-demo.js`. Gated by the Phase 0 tenant session.

use askama::Template;

use crate::presentation::session_ext::TenantSession;

#[derive(Template)]
#[template(path = "admin/worker_demo.html")]
pub struct WorkerDemoTemplate;

/// `GET /admin/worker`
pub async fn show(_gate: TenantSession) -> WorkerDemoTemplate {
    WorkerDemoTemplate
}
