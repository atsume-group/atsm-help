//! The Phase 0 manual viewer — `GET /m`, `GET /m/:kit`, `GET /m/:kit/:ref`.
//!
//! Every route is gated by the `TenantSession` extractor: no valid session ->
//! 302 to `/pin`. The manual page renders the design's shell (hero + KIT spec
//! card + BOM + 3-layout toggle) server-side, and injects the kit's phases +
//! steps as JSON for `manual-views.js` to render the three view layouts —
//! exactly the design's rendering code, but driven by backend content.

use askama::Template;
use axum::extract::{Path, State};
use serde::Serialize;

use crate::{
    application::view_manual::ViewManualError,
    domain::{
        ids::{KitId, ManualRef},
        kit::{ManualVersion, Phase},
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
    pub standard_time: String,
    pub qc_level: String,
    pub fw_version: String,
    pub ship_weight: String,
    pub bom: Vec<BomRow>,
    /// Phases + steps serialised for `manual-views.js`, already escaped so it
    /// is safe to drop into a `<script type="application/json">` block.
    pub data_json: String,
}

pub struct BomRow {
    pub code: String,
    pub name: String,
    pub sku: String,
    pub qty: String,
}

// ── JSON payload consumed by manual-views.js ─────────────────────────────────

#[derive(Serialize)]
struct ViewData {
    phases: Vec<ViewPhase>,
    steps: Vec<ViewStep>,
}

#[derive(Serialize)]
struct ViewPhase {
    n: u8,
    name: String,
    en: String,
    count: usize,
    time: String,
}

#[derive(Serialize)]
struct ViewStep {
    n: u16,
    ph: u8,
    t: String,
    d: String,
    note: String,
    imgs: Vec<ViewImg>,
}

#[derive(Serialize)]
struct ViewImg {
    l: String,
    k: String,
    /// Resolved `/manual-assets/…` URL, or `null` for a not-yet-shot placeholder.
    src: Option<String>,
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

    let data_json = build_data_json(&version)?;

    Ok(ManualTemplate {
        kit_id: version.kit_id.as_str().to_string(),
        kit_name: version.kit_name.clone(),
        manual_ref: version.manual_ref.as_str().to_string(),
        total_steps: version.step_count(),
        standard_time: version.meta.standard_time.clone().unwrap_or_default(),
        qc_level: version.meta.qc_level.clone().unwrap_or_default(),
        fw_version: version.meta.fw_version.clone().unwrap_or_default(),
        ship_weight: version.meta.ship_weight.clone().unwrap_or_default(),
        bom: version
            .bom
            .iter()
            .map(|b| BomRow {
                code: b.code.clone(),
                name: b.name.clone(),
                sku: b.sku.clone(),
                qty: b.qty.clone(),
            })
            .collect(),
        data_json,
    })
}

/// Serialise the manual into the `{phases, steps}` shape `manual-views.js`
/// expects, then make it `<script>`-safe (`</` can never break out).
fn build_data_json(version: &ManualVersion) -> Result<String, AppError> {
    // Phase metadata: prefer the manifest's `[[phases]]`, otherwise derive the
    // four standard phases from whatever steps are present.
    let phases: Vec<ViewPhase> = if version.phases.is_empty() {
        Phase::ORDERED
            .iter()
            .map(|&p| ViewPhase {
                n: p.number(),
                name: p.label().to_string(),
                en: String::new(),
                count: version.steps_in_phase(p).len(),
                time: String::new(),
            })
            .filter(|p| p.count > 0)
            .collect()
    } else {
        version
            .phases
            .iter()
            .map(|p| {
                let count = Phase::parse_slug(&p.slug)
                    .map(|ph| version.steps_in_phase(ph).len())
                    .unwrap_or(0);
                ViewPhase {
                    n: p.no,
                    name: p.label.clone(),
                    en: p.en.clone(),
                    count,
                    time: p.standard_time.clone(),
                }
            })
            .collect()
    };

    let steps: Vec<ViewStep> = version
        .steps
        .iter()
        .map(|s| ViewStep {
            n: s.no.get(),
            ph: s.phase.number(),
            t: s.title.clone(),
            d: s.body.clone().unwrap_or_default(),
            note: s.note.clone().unwrap_or_default(),
            imgs: s
                .images
                .iter()
                .map(|img| ViewImg {
                    l: img.alt.clone(),
                    k: img.role.clone(),
                    src: img.path.as_ref().map(|p| format!("/manual-assets/{p}")),
                })
                .collect(),
        })
        .collect();

    let json = serde_json::to_string(&ViewData { phases, steps })
        .map_err(|e| AppError::Internal(e.into()))?;
    // Defuse any `</script>` / `<!--` inside the JSON string literals.
    Ok(json.replace('<', "\\u003c"))
}

fn view_err(e: ViewManualError) -> AppError {
    match e {
        ViewManualError::NotFound => AppError::NotFound,
        ViewManualError::Infra(err) => AppError::Internal(err),
    }
}
