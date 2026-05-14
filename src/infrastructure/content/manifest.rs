//! Parse a kit's `manifest.toml` (from the manuals repo) into domain types.
//!
//! The manifest is the source of truth for a kit's procedure. This parser is
//! deliberately strict: it re-checks the same invariants the manuals-repo CI
//! enforces (contiguous step numbers, known phase slugs, non-empty image alt
//! text) so a malformed manifest can never reach a worker even if CI is
//! bypassed.

use anyhow::{anyhow, bail, Context};
use serde::Deserialize;

use crate::domain::{
    ids::{KitId, ManualRef, StepNo},
    kit::{BomItem, Kit, KitMeta, ManualVersion, Phase, PhaseInfo, PublicState, Step, StepImage},
};

/// A fully parsed kit manual: the kit identity plus its current version.
#[derive(Debug, Clone)]
pub struct ParsedManual {
    pub kit: Kit,
    pub version: ManualVersion,
}

#[derive(Debug, Deserialize)]
struct ManifestDoc {
    kit: KitSection,
    #[serde(default)]
    bom: Vec<BomSection>,
    #[serde(default)]
    phases: Vec<PhaseSection>,
    #[serde(default)]
    steps: Vec<StepSection>,
}

#[derive(Debug, Deserialize)]
struct KitSection {
    id: String,
    name: String,
    manual_ref: String,
    #[serde(default = "default_published")]
    public_state: String,
    #[serde(default)]
    standard_time: Option<String>,
    #[serde(default)]
    qc_level: Option<String>,
    #[serde(default)]
    fw_version: Option<String>,
    #[serde(default)]
    ship_weight: Option<String>,
}

fn default_published() -> String {
    "published".to_string()
}

#[derive(Debug, Deserialize)]
struct BomSection {
    code: String,
    name: String,
    sku: String,
    qty: String,
}

#[derive(Debug, Deserialize)]
struct PhaseSection {
    slug: String,
    #[serde(default)]
    no: u8,
    #[serde(default)]
    label: String,
    #[serde(default)]
    en: String,
    #[serde(default)]
    standard_time: String,
}

#[derive(Debug, Deserialize)]
struct StepSection {
    no: u16,
    phase: String,
    title: String,
    #[serde(default)]
    requires_evidence: bool,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    body: Option<String>,
    /// Real image files, relative to the kit's `images/` dir. Empty until
    /// photos are actually shot.
    #[serde(default)]
    images: Vec<String>,
    /// Planned-shot placeholders carried over from the design — role + caption.
    #[serde(default)]
    photos: Vec<PhotoSection>,
}

#[derive(Debug, Deserialize)]
struct PhotoSection {
    #[serde(default = "default_role")]
    role: String,
    /// The planned-shot caption — doubles as alt text for the placeholder box.
    label: String,
    /// Path to the generated image file, relative to the manuals repo's
    /// `kits/` directory. Absent until the photo is actually shot/generated —
    /// then the viewer renders a real `<img>` instead of a captioned box.
    #[serde(default)]
    file: Option<String>,
}

fn default_role() -> String {
    "detail".to_string()
}

pub fn parse_manifest(raw: &str) -> anyhow::Result<ParsedManual> {
    let doc: ManifestDoc = toml::from_str(raw).context("invalid manifest.toml")?;

    let kit_id = KitId::new(doc.kit.id.clone()).map_err(|e| anyhow!("kit.id: {e}"))?;
    let manual_ref =
        ManualRef::new(doc.kit.manual_ref.clone()).map_err(|e| anyhow!("kit.manual_ref: {e}"))?;
    let public_state = match doc.kit.public_state.as_str() {
        "draft" => PublicState::Draft,
        "published" => PublicState::Published,
        "archived" => PublicState::Archived,
        other => bail!("kit.public_state: unknown value '{other}'"),
    };

    // `[[phases]]` carries display metadata; the authoritative phase is still
    // per-step. We validate the slugs so a typo is caught at load time.
    let mut phases = Vec::with_capacity(doc.phases.len());
    for p in &doc.phases {
        if Phase::parse_slug(&p.slug).is_none() {
            bail!("phases: unknown slug '{}'", p.slug);
        }
        phases.push(PhaseInfo {
            no: p.no,
            slug: p.slug.clone(),
            label: p.label.clone(),
            en: p.en.clone(),
            standard_time: p.standard_time.clone(),
        });
    }

    let meta = KitMeta {
        standard_time: doc.kit.standard_time.clone(),
        qc_level: doc.kit.qc_level.clone(),
        fw_version: doc.kit.fw_version.clone(),
        ship_weight: doc.kit.ship_weight.clone(),
    };
    let bom = doc
        .bom
        .iter()
        .map(|b| BomItem {
            code: b.code.clone(),
            name: b.name.clone(),
            sku: b.sku.clone(),
            qty: b.qty.clone(),
        })
        .collect();

    let mut steps = Vec::with_capacity(doc.steps.len());
    for s in &doc.steps {
        let no = StepNo::new(s.no).map_err(|e| anyhow!("step {}: {e}", s.no))?;
        let phase = Phase::parse_slug(&s.phase)
            .ok_or_else(|| anyhow!("step {}: unknown phase slug '{}'", s.no, s.phase))?;

        let mut images = Vec::new();
        for path in &s.images {
            if path.trim().is_empty() {
                bail!("step {}: empty image path", s.no);
            }
            images.push(StepImage {
                path: Some(path.clone()),
                role: "detail".to_string(),
                alt: path.clone(),
            });
        }
        for ph in &s.photos {
            if ph.label.trim().is_empty() {
                bail!("step {}: a photo is missing its label/alt text", s.no);
            }
            images.push(StepImage {
                path: ph.file.clone(),
                role: ph.role.clone(),
                alt: ph.label.clone(),
            });
        }

        steps.push(Step {
            no,
            phase,
            title: s.title.clone(),
            note: s.note.clone(),
            body: s.body.clone(),
            images,
            requires_evidence: s.requires_evidence,
        });
    }

    // Step numbers must be exactly 1..=N — contiguous, no gaps, no dupes.
    steps.sort_by_key(|s| s.no.get());
    for (idx, step) in steps.iter().enumerate() {
        let expected = (idx as u16) + 1;
        if step.no.get() != expected {
            bail!(
                "step numbers must be contiguous 1..N — expected {expected}, found {}",
                step.no.get()
            );
        }
    }

    let version = ManualVersion {
        kit_id: kit_id.clone(),
        kit_name: doc.kit.name.clone(),
        manual_ref,
        public_state,
        meta,
        bom,
        phases,
        steps,
    };
    let kit = Kit {
        id: kit_id,
        name: doc.kit.name.clone(),
    };
    Ok(ParsedManual { kit, version })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[kit]
id = "KIT-A1"
name = "IoT Hub Box"
manual_ref = "kit-a1-v1.0"
public_state = "published"

[[phases]]
slug = "preparation"
label = "準備"

[[steps]]
no = 1
phase = "preparation"
title = "Clean the bench"
requires_evidence = false

[[steps]]
no = 2
phase = "assembly"
title = "Scan the serial"
requires_evidence = true
note = "📷 scan"
body = "Scan SN-001."
  [[steps.photos]]
  role = "hero"
  label = "scan screen"
"#;

    #[test]
    fn parses_a_well_formed_manifest() {
        let parsed = parse_manifest(SAMPLE).unwrap();
        assert_eq!(parsed.kit.id.as_str(), "KIT-A1");
        assert_eq!(parsed.kit.name, "IoT Hub Box");
        assert!(parsed.version.is_published());
        assert_eq!(parsed.version.step_count(), 2);
        let step2 = parsed.version.step(StepNo::new(2).unwrap()).unwrap();
        assert!(step2.requires_evidence);
        assert_eq!(step2.images.len(), 1);
        assert!(step2.images[0].is_placeholder());
        assert_eq!(step2.images[0].alt, "scan screen");
    }

    #[test]
    fn rejects_non_contiguous_step_numbers() {
        let bad = r#"
[kit]
id = "KIT-A1"
name = "x"
manual_ref = "kit-a1-v1.0"
[[steps]]
no = 1
phase = "preparation"
title = "a"
[[steps]]
no = 3
phase = "preparation"
title = "c"
"#;
        let err = parse_manifest(bad).unwrap_err().to_string();
        assert!(err.contains("contiguous"), "got: {err}");
    }

    #[test]
    fn rejects_unknown_phase_slug() {
        let bad = r#"
[kit]
id = "KIT-A1"
name = "x"
manual_ref = "kit-a1-v1.0"
[[steps]]
no = 1
phase = "teleportation"
title = "a"
"#;
        assert!(parse_manifest(bad).is_err());
    }

    #[test]
    fn rejects_photo_without_alt() {
        let bad = r#"
[kit]
id = "KIT-A1"
name = "x"
manual_ref = "kit-a1-v1.0"
[[steps]]
no = 1
phase = "preparation"
title = "a"
  [[steps.photos]]
  role = "hero"
  label = "  "
"#;
        let err = parse_manifest(bad).unwrap_err().to_string();
        assert!(err.contains("alt text"), "got: {err}");
    }
}
