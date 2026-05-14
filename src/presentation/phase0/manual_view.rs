//! The Phase 0 manual viewer — `GET /m`, `GET /m/:kit`, `GET /m/:kit/:ref`.
//!
//! Every route is gated by the `TenantSession` extractor: no valid session ->
//! 302 to `/pin`. The viewer renders all 28 steps server-side, grouped by
//! phase; the three layouts (Step-by-step / Article / Quick Reference) are CSS
//! view-modes toggled client-side, so the content is fully present without JS.

use askama::Template;
use axum::extract::{Path, State};

use crate::{
    application::view_manual::ViewManualError,
    domain::{
        ids::{KitId, ManualRef},
        kit::{Phase, Step},
    },
    error::AppError,
    presentation::{session_ext::TenantSession, state::AppState},
};

#[derive(Template)]
#[template(path = "phase0/kit_index.html")]
pub struct KitIndexTemplate {
    pub kits: Vec<KitCard>,
}

pub struct KitCard {
    pub id: String,
    pub name: String,
}

#[derive(Template)]
#[template(path = "phase0/manual.html")]
pub struct ManualTemplate {
    pub kit_id: String,
    pub kit_name: String,
    pub manual_ref: String,
    pub total_steps: usize,
    pub phases: Vec<PhaseGroup>,
}

pub struct PhaseGroup {
    pub label: String,
    pub slug: String,
    pub steps: Vec<Step>,
}

/// `GET /m` — the kit index.
pub async fn kit_index(
    State(state): State<AppState>,
    _gate: TenantSession,
) -> Result<KitIndexTemplate, AppError> {
    let kits = state
        .view_manual
        .list_kits(state.tenant_id)
        .await
        .map_err(view_err)?;

    Ok(KitIndexTemplate {
        kits: kits
            .into_iter()
            .map(|k| KitCard {
                id: k.id.as_str().to_string(),
                name: k.name,
            })
            .collect(),
    })
}

/// `GET /m/:kit` — the current published manual for a kit.
pub async fn view_current(
    State(state): State<AppState>,
    _gate: TenantSession,
    Path(kit): Path<String>,
) -> Result<ManualTemplate, AppError> {
    render_manual(&state, &kit, None).await
}

/// `GET /m/:kit/:manual_ref` — a specific manual version.
pub async fn view_version(
    State(state): State<AppState>,
    _gate: TenantSession,
    Path((kit, manual_ref)): Path<(String, String)>,
) -> Result<ManualTemplate, AppError> {
    render_manual(&state, &kit, Some(&manual_ref)).await
}

async fn render_manual(
    state: &AppState,
    kit: &str,
    manual_ref: Option<&str>,
) -> Result<ManualTemplate, AppError> {
    let kit_id = KitId::new(kit).map_err(|e| AppError::BadRequest(e.to_string()))?;
    let parsed_ref = manual_ref
        .map(ManualRef::new)
        .transpose()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let version = state
        .view_manual
        .resolve(state.tenant_id, &kit_id, parsed_ref.as_ref())
        .await
        .map_err(view_err)?;

    let phases = Phase::ORDERED
        .iter()
        .filter_map(|&phase| {
            let steps: Vec<Step> = version.steps_in_phase(phase).into_iter().cloned().collect();
            (!steps.is_empty()).then(|| PhaseGroup {
                label: phase.label().to_string(),
                slug: phase.slug().to_string(),
                steps,
            })
        })
        .collect();

    Ok(ManualTemplate {
        kit_id: version.kit_id.as_str().to_string(),
        kit_name: version.kit_name.clone(),
        manual_ref: version.manual_ref.as_str().to_string(),
        total_steps: version.step_count(),
        phases,
    })
}

fn view_err(e: ViewManualError) -> AppError {
    match e {
        ViewManualError::NotFound => AppError::NotFound,
        ViewManualError::Infra(err) => AppError::Internal(err),
    }
}
