//! A kit and its versioned manual. A `ManualVersion` is the ordered set of
//! steps a unit of that kit must pass to ship.

use crate::domain::ids::{KitId, ManualRef, StepNo};

/// The four kitting phases (準備 / 物理組み立て / ソフト導入 / 最終検査).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Preparation,
    Assembly,
    Software,
    Inspection,
}

impl Phase {
    /// All phases in kitting order.
    pub const ORDERED: [Phase; 4] = [
        Phase::Preparation,
        Phase::Assembly,
        Phase::Software,
        Phase::Inspection,
    ];

    /// Field-facing Japanese label.
    pub fn label(self) -> &'static str {
        match self {
            Phase::Preparation => "準備",
            Phase::Assembly => "物理組み立て",
            Phase::Software => "ソフト導入",
            Phase::Inspection => "最終検査",
        }
    }

    /// 1-based phase number (Preparation = 1 … Inspection = 4).
    pub fn number(self) -> u8 {
        match self {
            Phase::Preparation => 1,
            Phase::Assembly => 2,
            Phase::Software => 3,
            Phase::Inspection => 4,
        }
    }

    /// Stable slug for CSS classes / manifest keys.
    pub fn slug(self) -> &'static str {
        match self {
            Phase::Preparation => "preparation",
            Phase::Assembly => "assembly",
            Phase::Software => "software",
            Phase::Inspection => "inspection",
        }
    }

    pub fn parse_slug(s: &str) -> Option<Phase> {
        match s {
            "preparation" => Some(Phase::Preparation),
            "assembly" => Some(Phase::Assembly),
            "software" => Some(Phase::Software),
            "inspection" => Some(Phase::Inspection),
            _ => None,
        }
    }
}

/// Lifecycle of a manual version. Only `Published` versions may be assigned to
/// new units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublicState {
    Draft,
    Published,
    Archived,
}

/// A reference image for a step. `alt` is mandatory — accessible images are a
/// Phase 0 acceptance criterion, so the type makes the alt text non-optional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepImage {
    /// Path relative to the kit's `images/` directory. `None` while the photo
    /// is still a planned placeholder (no file shot yet) — the viewer then
    /// renders a captioned placeholder box.
    pub path: Option<String>,
    /// Role tag from the BOLD design system: `hero` / `detail` / `before` /
    /// `after` / `ok` / `dont`.
    pub role: String,
    /// Alt text — also the placeholder caption. Never empty.
    pub alt: String,
}

impl StepImage {
    /// True once a real file has been shot and referenced.
    pub fn is_placeholder(&self) -> bool {
        self.path.is_none()
    }
}

/// A single manual step.
///
/// `requires_evidence` is what the poka-yoke gate keys on to demand a photo/scan
/// before the step can count as done. `note`, `body` and `images` are
/// presentation content for the viewer — the poka-yoke rule ignores them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub no: StepNo,
    pub phase: Phase,
    pub title: String,
    /// Short requirement hint shown in the viewer, e.g. `📷 必須 ×1`.
    pub note: Option<String>,
    /// Optional long-form body (markdown) — shown in the Article layout.
    pub body: Option<String>,
    /// Reference photos for this step.
    pub images: Vec<StepImage>,
    pub requires_evidence: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    pub id: KitId,
    pub name: String,
}

/// Spec-card metadata for a kit's manual — the "KIT · 仕様一覧" card.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KitMeta {
    pub standard_time: Option<String>,
    pub qc_level: Option<String>,
    pub fw_version: Option<String>,
    pub ship_weight: Option<String>,
}

/// One line of the kit's bill of materials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomItem {
    pub code: String,
    pub name: String,
    pub sku: String,
    pub qty: String,
}

/// Display metadata for one phase, from the manifest's `[[phases]]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseInfo {
    pub no: u8,
    pub slug: String,
    pub label: String,
    pub en: String,
    pub standard_time: String,
}

/// One immutable, git-tagged version of a kit's manual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualVersion {
    pub kit_id: KitId,
    /// Carried alongside `kit_id` so the version is self-sufficient for the
    /// viewer without a second lookup.
    pub kit_name: String,
    pub manual_ref: ManualRef,
    pub public_state: PublicState,
    /// Spec-card metadata (standard time, QC level, FW, ship weight).
    pub meta: KitMeta,
    /// Bill of materials shown before the work instructions.
    pub bom: Vec<BomItem>,
    /// Phase display metadata, in kitting order.
    pub phases: Vec<PhaseInfo>,
    pub steps: Vec<Step>,
}

impl ManualVersion {
    pub fn step_count(&self) -> usize {
        self.steps.len()
    }

    pub fn step(&self, no: StepNo) -> Option<&Step> {
        self.steps.iter().find(|s| s.no == no)
    }

    pub fn has_step(&self, no: StepNo) -> bool {
        self.step(no).is_some()
    }

    pub fn is_published(&self) -> bool {
        matches!(self.public_state, PublicState::Published)
    }

    /// Steps belonging to one phase, in step order.
    pub fn steps_in_phase(&self, phase: Phase) -> Vec<&Step> {
        self.steps.iter().filter(|s| s.phase == phase).collect()
    }
}
