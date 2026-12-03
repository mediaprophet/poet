//! Thoughtware Galaxy 10-Axis Manifold, `.10d` `HOLO` (`0x0306`) Star Beacons,
//! `Q42EMF64` Filaments, `VirtualEntity`/`VirtualProperty` Types, and Zero-Heap
//! Slice Projection & Twin Picking (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use crate::etalon_bridge::{
    project_10d_point, spectral_wavelength_preview, FrameCameraPod, ManifoldProjectionPod,
};
use serde::{Deserialize, Serialize};

pub use super::galaxy_presets::{
    evaluate_virtual_entity, evaluate_virtual_property, resolve_anvil_execution_route,
    AnvilExecutionProfile, HardwareBackendKind, ThoughtwareGalaxyManifold,
};

pub const HOLO_FIELD_KIND: u16 = 0x0306;
pub const Q42_EMF64_MAGIC: [u8; 8] = *b"Q42EMF64";
pub const PARACONSISTENT_OP_0X30: u8 = 0x30;
pub const MAX_RAYMARCH_STEPS_TDR: u8 = 32;

/// Exact banker's rounding (round-half-to-even) over integer scaled quantities (`GATE-S3`).
pub fn div_round_bankers(num: i128, den: i128) -> Result<i128, String> {
    if den == 0 {
        return Err("Division by zero in integer banker's rounding".into());
    }
    let sign = if (num < 0) ^ (den < 0) { -1_i128 } else { 1_i128 };
    let a = num.unsigned_abs();
    let b = den.unsigned_abs();
    let q = a / b;
    let r = a % b;
    let twice_r = r.saturating_mul(2);
    let rounded = if twice_r > b || (twice_r == b && (q & 1) == 1) {
        q + 1
    } else {
        q
    };
    Ok(sign * (rounded as i128))
}

/// 10-axis Thoughtware Galaxy coordinate: `[q, v, w, x, y, z, t, alpha, mu, sigma]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifold10DPoint {
    pub q: f32,
    pub v: f32,
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub t: f32,
    pub alpha: f32,
    pub mu: f32,
    pub sigma: f32,
}

impl Manifold10DPoint {
    pub const fn new(
        q: f32, v: f32, w: f32, x: f32, y: f32, z: f32, t: f32, alpha: f32, mu: f32, sigma: f32,
    ) -> Self {
        Self { q, v, w, x, y, z, t, alpha, mu, sigma }
    }

    #[inline]
    pub fn as_array(&self) -> [f32; 10] {
        [self.q, self.v, self.w, self.x, self.y, self.z, self.t, self.alpha, self.mu, self.sigma]
    }

    #[inline]
    pub fn similarity_bps(&self, other: &Self) -> u32 {
        let a = self.as_array();
        let b = other.as_array();
        let mut sq_sum = 0.0_f32;
        let mut idx = 0;
        while idx < 10 {
            let d = a[idx] - b[idx];
            sq_sum += d * d;
            idx += 1;
        }
        let sim = 1.0 / (1.0 + sq_sum.sqrt());
        (sim * 10_000.0).clamp(0.0, 10_000.0).round() as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoloProxyLensKind {
    RoundedBox,
    Sphere,
    Capsule,
    MetaballCluster,
    HyperbolicCanopy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConstituencyTier {
    Leaf10d,
    ArefInstTwoTier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TwinDomain {
    Anatomy,
    BiosphereTaxon,
    MadeWorldArtefact,
    TerrainJurisdiction,
}

impl TwinDomain {
    pub fn label(self) -> &'static str {
        match self {
            Self::Anatomy => "Anatomy (.10d SDF)",
            Self::BiosphereTaxon => "Biosphere Taxon (intenteco)",
            Self::MadeWorldArtefact => "Made-World Artefact (qualia-poiesis)",
            Self::TerrainJurisdiction => "Terrain / Country (jur:*)",
        }
    }
}

/// Bijective `.10d` / `.m64` physical-twin link anchored via `semantic_model.q42`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicalTwinLink {
    pub twin_id: String,
    pub domain: TwinDomain,
    pub asset_uri: String,
    pub semantic_model_q42: String,
    pub m64_record_ref: String,
    pub summary: String,
}

/// Luminous `.10d` `HOLO` (`0x0306`) star beacon inside the Thoughtware Galaxy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoloBeaconDescriptor {
    pub id: String,
    pub iri: String,
    pub label: String,
    pub rdf_class: String,
    pub holo_field_kind: u16,
    pub proxy_lens_kind: HoloProxyLensKind,
    pub harmonic_lod_k: u8,
    pub max_raymarch_steps: u8,
    pub stationary_action_delta_s: f32,
    pub coords_10d: Manifold10DPoint,
    pub constituency_tier: ConstituencyTier,
    pub is_virtual: bool,
    pub physical_twin: Option<PhysicalTwinLink>,
}

/// Zero-heap screen-space projected star entry written into a caller-supplied slice (`GATE-S3`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProjectedStar2D {
    pub source_index: usize,
    pub screen_x: f32,
    pub screen_y: f32,
    pub depth_z: f32,
    pub radius_px: f32,
    pub wavelength_nm: f32,
    pub rgb: (u8, u8, u8),
    pub visible: bool,
}

/// Zero-heap projection kernel over `[q, v, w, x, y, z, t, alpha, mu, sigma]` beacons.
pub fn project_stars_into_slice(
    stars: &[HoloBeaconDescriptor],
    camera: &FrameCameraPod,
    manifold: &ManifoldProjectionPod,
    width: f32,
    height: f32,
    out: &mut [ProjectedStar2D],
) -> usize {
    let limit = stars.len().min(out.len());
    let mut written = 0usize;
    let mut idx = 0usize;
    while idx < limit {
        let s = &stars[idx];
        let pt4 = [
            s.coords_10d.x + s.coords_10d.q * 0.25,
            s.coords_10d.y + s.coords_10d.v * 0.25,
            s.coords_10d.z + (s.coords_10d.t - 0.5) * 0.3,
            s.coords_10d.w,
        ];
        let clip = project_10d_point(camera, manifold, pt4);
        let inv_w = if clip[3].abs() > 1e-4 { 1.0 / clip[3] } else { 1.0 };
        let ndc_x = (clip[0] * inv_w).clamp(-1.2, 1.2);
        let ndc_y = (clip[1] * inv_w).clamp(-1.2, 1.2);
        let screen_x = (ndc_x * 0.5 + 0.5) * width;
        let screen_y = (0.5 - ndc_y * 0.5) * height;
        let (wavelength_nm, _, _, rgb) = spectral_wavelength_preview(
            s.coords_10d.alpha,
            s.coords_10d.mu,
            s.coords_10d.sigma,
        );
        let base_r = if s.is_virtual { 12.0 } else { 9.5 };
        let radius_px = base_r + s.coords_10d.alpha * 5.0;
        out[written] = ProjectedStar2D {
            source_index: idx,
            screen_x,
            screen_y,
            depth_z: (clip[2] * inv_w).clamp(-1.0, 1.0),
            radius_px,
            wavelength_nm,
            rgb,
            visible: clip[3] > 0.01,
        };
        written += 1;
        idx += 1;
    }
    written
}

/// Zero-heap star beacon picker for pointer clicks on the galaxy canvas.
pub fn pick_beacon_at_screen_pos(
    projected: &[ProjectedStar2D],
    px: f32,
    py: f32,
    extra_hit_px: f32,
) -> Option<usize> {
    let mut best_idx: Option<usize> = None;
    let mut best_dist_sq = f32::MAX;
    for entry in projected {
        if !entry.visible {
            continue;
        }
        let dx = entry.screen_x - px;
        let dy = entry.screen_y - py;
        let r = entry.radius_px + extra_hit_px;
        let d2 = dx * dx + dy * dy;
        if d2 <= r * r && d2 < best_dist_sq {
            best_dist_sq = d2;
            best_idx = Some(entry.source_index);
        }
    }
    best_idx
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilamentInferenceKind {
    StrictN3Implication,
    DefeasibleN3,
    DefeaterN3,
    LinearConsume,
    HohfeldianCorrelative,
    QudtConversion,
    Tensor10DSimilarity,
    ParaconsistentTension0x30,
}

impl FilamentInferenceKind {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::StrictN3Implication => "=>",
            Self::DefeasibleN3 => "~>",
            Self::DefeaterN3 => "^>",
            Self::LinearConsume => "-o",
            Self::HohfeldianCorrelative => "↔",
            Self::QudtConversion => "QUDT",
            Self::Tensor10DSimilarity => "10D~",
            Self::ParaconsistentTension0x30 => "0x30⚡",
        }
    }
}

/// Directional `Q42EMF64` property filament connecting beacons in the Thoughtware Galaxy.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropertyFilament {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub predicate_iri: String,
    pub label: String,
    pub emf_magic: [u8; 8],
    pub inference_kind: FilamentInferenceKind,
    pub binding_weight_bps: u32,
    pub opcode: u8,
    pub energy_flux: f32,
}

impl PropertyFilament {
    #[inline]
    pub fn is_paraconsistent_tension(&self) -> bool {
        self.opcode == PARACONSISTENT_OP_0X30
            || self.inference_kind == FilamentInferenceKind::ParaconsistentTension0x30
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VirtualEntityKind {
    IntensionalQueryCohort,
    PearlCounterfactualScenario,
    PersonalOntologyLens,
    CivicsPolicyGapCohort,
}

/// Intensional, query-defined, or counterfactual `ont:VirtualEntity` projected without `.q42` bloat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VirtualEntity {
    pub id: String,
    pub iri: String,
    pub label: String,
    pub kind: VirtualEntityKind,
    pub query_predicate: String,
    pub observer_did: String,
    pub pearl_do_intervention: Option<(String, String)>,
    pub coords_10d: Manifold10DPoint,
    pub evaluated_member_iris: Vec<String>,
    pub evaluated_count: usize,
    pub requires_human_review: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VirtualPropertyEvaluator {
    N3LogicEntailment,
    VibeReactiveCell,
    HohfeldianCorrelative,
    QudtUnitConversion,
    Tensor10DSimilarity,
}

/// Dynamically evaluated `ont:VirtualProperty` rendered as a directional `Q42EMF64` filament.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VirtualProperty {
    pub id: String,
    pub iri: String,
    pub label: String,
    pub evaluator: VirtualPropertyEvaluator,
    pub expression: String,
    pub source_beacon_id: String,
    pub target_beacon_id: String,
    pub evaluated_value_display: String,
    pub evaluated_numeric_minor: Option<i64>,
    pub confidence_bps: u32,
    pub emits_paraconsistent_0x30: bool,
}
