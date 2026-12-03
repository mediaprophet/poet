//! `VirtualEntity` / `VirtualProperty` Evaluators, Anvil Hardware Routing
//! (`Vulkan`/`CUDA`/`Metal`/`DX12` vs `:4242`-Absent WASM Fallback), and
//! Homelessness / Civics Service-Pattern Inquiry Preset (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::galaxy_manifold::{
    div_round_bankers, project_stars_into_slice, ConstituencyTier, FilamentInferenceKind,
    HoloBeaconDescriptor, HoloProxyLensKind, Manifold10DPoint, PhysicalTwinLink,
    ProjectedStar2D, PropertyFilament, TwinDomain, VirtualEntity, VirtualEntityKind,
    VirtualProperty, VirtualPropertyEvaluator, HOLO_FIELD_KIND, MAX_RAYMARCH_STEPS_TDR,
    PARACONSISTENT_OP_0X30, Q42_EMF64_MAGIC,
};
use crate::engine::PoetCapabilityHost;
use crate::etalon_bridge::{workbench_frame_camera_pod, workbench_manifold_projection_pod};
use serde::{Deserialize, Serialize};

/// Evaluate a `VirtualEntity` deterministically over existing stars/filaments with zero triple duplication.
pub fn evaluate_virtual_entity(
    entity: &mut VirtualEntity,
    stars: &[HoloBeaconDescriptor],
    filaments: &[PropertyFilament],
) {
    let q = entity.query_predicate.to_ascii_lowercase();
    let mut members = Vec::new();
    let mut tension_found = false;

    for star in stars {
        let hay = format!("{} {} {}", star.label, star.iri, star.rdf_class).to_ascii_lowercase();
        let hit = q.split_whitespace().any(|tok| tok.len() >= 3 && hay.contains(tok));
        if hit && !members.contains(&star.iri) {
            members.push(star.iri.clone());
        }
    }
    for fil in filaments {
        if fil.is_paraconsistent_tension()
            && (q.contains("gap") || q.contains("0x30") || q.contains("inquiry"))
        {
            tension_found = true;
            if let Some(src) = stars.iter().find(|s| s.id == fil.source_id) {
                if !members.contains(&src.iri) {
                    members.push(src.iri.clone());
                }
            }
        }
    }
    if members.is_empty() && !stars.is_empty() {
        members.push(stars[0].iri.clone());
    }
    entity.evaluated_count = members.len();
    entity.evaluated_member_iris = members;
    entity.requires_human_review = tension_found || entity.pearl_do_intervention.is_some();
}

/// Evaluate a `VirtualProperty` via Vibe VM, Hohfeld correlatives, QUDT integer math, N3, or 10D similarity.
pub fn evaluate_virtual_property(
    prop: &mut VirtualProperty,
    stars: &[HoloBeaconDescriptor],
    filaments: &[PropertyFilament],
) {
    match prop.evaluator {
        VirtualPropertyEvaluator::VibeReactiveCell => {
            let expr = if prop.expression.trim_start().starts_with('=') {
                prop.expression.clone()
            } else {
                format!("= {}", prop.expression)
            };
            let mut host = PoetCapabilityHost::default();
            let mut env = vibe::Env::default();
            match vibe::eval_cell(&expr, &mut host, &mut env) {
                Ok(val) => {
                    prop.evaluated_value_display = format!("vibe => {val}");
                    prop.confidence_bps = 9_600;
                }
                Err(diag) => {
                    prop.evaluated_value_display = format!("vibe diagnostic: {diag}");
                    prop.confidence_bps = 5_000;
                }
            }
        }
        VirtualPropertyEvaluator::HohfeldianCorrelative => {
            let low = prop.expression.to_ascii_lowercase();
            let corr = if low.contains("claim") {
                "Claim ↔ Duty (counterparty Duty of Inquiry & accommodation required)"
            } else if low.contains("privilege") {
                "Privilege ↔ No-Right"
            } else if low.contains("power") {
                "Power ↔ Liability"
            } else {
                "Immunity ↔ Disability (non-derogable dignity core)"
            };
            prop.evaluated_value_display = corr.into();
            prop.confidence_bps = 10_000;
        }
        VirtualPropertyEvaluator::QudtUnitConversion => {
            let val_milli: i128 = prop.evaluated_numeric_minor.unwrap_or(21_500) as i128;
            if prop.expression.contains("C->K") {
                let kelvin_milli = val_milli + 273_150;
                prop.evaluated_numeric_minor = Some(kelvin_milli as i64);
                prop.evaluated_value_display = format!("{}.{:03} K (QUDT exact integer)", kelvin_milli / 1000, (kelvin_milli % 1000).abs());
            } else {
                let scaled_ft2 = div_round_bankers(val_milli * 107_639, 10_000).unwrap_or(0);
                prop.evaluated_numeric_minor = Some(scaled_ft2 as i64);
                prop.evaluated_value_display = format!("{}.{:02} ft^2 (QUDT integer banker's)", scaled_ft2 / 100, (scaled_ft2 % 100).abs());
            }
            prop.confidence_bps = 10_000;
        }
        VirtualPropertyEvaluator::Tensor10DSimilarity => {
            let a = stars.iter().find(|s| s.id == prop.source_beacon_id);
            let b = stars.iter().find(|s| s.id == prop.target_beacon_id);
            if let (Some(sa), Some(sb)) = (a, b) {
                let bps = sa.coords_10d.similarity_bps(&sb.coords_10d);
                prop.confidence_bps = bps;
                prop.evaluated_numeric_minor = Some(bps as i64);
                prop.evaluated_value_display = format!("10D similarity: {}.{:02}% ({} bps)", bps / 100, bps % 100, bps);
            }
        }
        VirtualPropertyEvaluator::N3LogicEntailment => {
            let tension = filaments.iter().any(|f| {
                f.is_paraconsistent_tension()
                    && (f.source_id == prop.source_beacon_id || f.target_id == prop.target_beacon_id)
            });
            prop.emits_paraconsistent_0x30 = tension;
            prop.confidence_bps = if tension { 7_400 } else { 9_400 };
            prop.evaluated_value_display = if tension {
                "N3 ~> entailment active with 0x30 contradiction quarantine".into()
            } else {
                "N3 => strict entailment satisfied".into()
            };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardwareBackendKind {
    Vulkan,
    Cuda,
    Metal,
    Dx12,
    Npu,
    WasmWebGpu,
    WasmWebGl2,
}

impl HardwareBackendKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vulkan => "Anvil -> Etalon Vulkan (Native)",
            Self::Cuda => "Anvil -> Etalon CUDA cuda_lane + Vulkan Surface (Native)",
            Self::Metal => "Anvil -> Etalon Metal Unified Memory (Native)",
            Self::Dx12 => "Anvil -> Etalon DX12 (Native)",
            Self::Npu => "Anvil -> NPU Lane (Native)",
            Self::WasmWebGpu => "Browser WASM + WebGPU Fallback (No :4242 Local Runtime)",
            Self::WasmWebGl2 => "Browser WASM + WebGL2 Fallback (No :4242 Local Runtime)",
        }
    }
}

/// Anvil hardware routing status enforcing native-first execution over WASM fallback.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnvilExecutionProfile {
    pub daemon_4242_reachable: bool,
    pub selected_backend: HardwareBackendKind,
    pub is_wasm_fallback: bool,
    pub node_profile_magic: String,
    pub roofline_bandit_policy: String,
    pub warp_scan_shader: String,
    pub reason: String,
}

pub fn resolve_anvil_execution_route(
    daemon_4242_reachable: bool,
    host_os_hint: &str,
    has_nvidia_cuda: bool,
    is_wasm_target: bool,
) -> AnvilExecutionProfile {
    if daemon_4242_reachable || !is_wasm_target {
        let os = host_os_hint.to_ascii_lowercase();
        let backend = if has_nvidia_cuda && (os.contains("win") || os.contains("linux")) {
            HardwareBackendKind::Cuda
        } else if os.contains("mac") || os.contains("ios") || os.contains("darwin") {
            HardwareBackendKind::Metal
        } else if os.contains("win") {
            HardwareBackendKind::Dx12
        } else {
            HardwareBackendKind::Vulkan
        };
        return AnvilExecutionProfile {
            daemon_4242_reachable,
            selected_backend: backend,
            is_wasm_fallback: false,
            node_profile_magic: ".np64 (NodeProfile64 verified)".into(),
            roofline_bandit_policy: "etalon-wgsl-forge roofline + bandit.rs".into(),
            warp_scan_shader: "nquin_warp_scan.wgsl + holographic_standalone.wgsl".into(),
            reason: "Local :4242 / native Anvil runtime active — WASM execution bypassed.".into(),
        };
    }
    AnvilExecutionProfile {
        daemon_4242_reachable: false,
        selected_backend: HardwareBackendKind::WasmWebGpu,
        is_wasm_fallback: true,
        node_profile_magic: "browser-adapter".into(),
        roofline_bandit_policy: "etalon-wasm fallback".into(),
        warp_scan_shader: "nquin_warp_scan.wgsl (WebGPU/WebGL2)".into(),
        reason: "No local native runtime reachable on 127.0.0.1:4242 — running WASM fallback.".into(),
    }
}

/// Complete live state for the 10D Thoughtware Galaxy canvas & projection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThoughtwareGalaxyManifold {
    pub workspace_title: String,
    pub stars: Vec<HoloBeaconDescriptor>,
    pub filaments: Vec<PropertyFilament>,
    pub virtual_entities: Vec<VirtualEntity>,
    pub virtual_properties: Vec<VirtualProperty>,
    pub selected_beacon_id: Option<String>,
    pub orbit_rx_deg: f64,
    pub orbit_ry_deg: f64,
    pub orbit_rz_deg: f64,
    pub zoom: f64,
    pub time_progress: f64,
}

impl ThoughtwareGalaxyManifold {
    /// Pre-seeded Homelessness / Civics Service-Pattern Inquiry Thoughtware Galaxy preset.
    pub fn homelessness_civics_preset() -> Self {
        let stars = vec![
            HoloBeaconDescriptor {
                id: "STAR-PERSON-01".into(), iri: "did:qi:sanctuary:natural-person-01".into(),
                label: "Natural Person (Lived Experience)".into(), rdf_class: "values:NaturalPerson / self:HumanBeing".into(),
                holo_field_kind: HOLO_FIELD_KIND, proxy_lens_kind: HoloProxyLensKind::Sphere, harmonic_lod_k: 2,
                max_raymarch_steps: MAX_RAYMARCH_STEPS_TDR, stationary_action_delta_s: 0.0,
                coords_10d: Manifold10DPoint::new(0.95, 0.92, 0.2, -0.72, 0.15, 0.10, 0.72, 0.98, 0.90, 0.34),
                constituency_tier: ConstituencyTier::Leaf10d, is_virtual: false,
                physical_twin: Some(PhysicalTwinLink {
                    twin_id: "TWIN-ANAT-01".into(), domain: TwinDomain::Anatomy,
                    asset_uri: "qualia://twins/sensory-autonomic-stress.10d".into(),
                    semantic_model_q42: "semantic_model.q42#autonomic-regulation".into(),
                    m64_record_ref: "m64://anatomy/autonomic-vagal-01".into(),
                    summary: "Sensory & trauma autonomic baseline (.10d HOLO SDF envelope)".into(),
                }),
            },
            HoloBeaconDescriptor {
                id: "STAR-CLIN-02".into(), iri: "http://purl.obolibrary.org/obo/DOID_2055".into(),
                label: "Clinical PTSD & ADHD Accommodation".into(), rdf_class: "si:SemanticInstrument".into(),
                holo_field_kind: HOLO_FIELD_KIND, proxy_lens_kind: HoloProxyLensKind::Capsule, harmonic_lod_k: 3,
                max_raymarch_steps: MAX_RAYMARCH_STEPS_TDR, stationary_action_delta_s: 0.0,
                coords_10d: Manifold10DPoint::new(0.84, 0.78, 0.35, -0.25, 0.62, -0.15, 0.68, 0.94, 0.85, 0.48),
                constituency_tier: ConstituencyTier::ArefInstTwoTier, is_virtual: false,
                physical_twin: None,
            },
            HoloBeaconDescriptor {
                id: "STAR-HOUSING-03".into(), iri: "https://ns.webcivics.net/rights/icescr#Article11".into(),
                label: "Safe Sanctuary Housing (ICESCR 11 / CRPD 19)".into(), rdf_class: "qtop:ArtefactOrApparatusEntity".into(),
                holo_field_kind: HOLO_FIELD_KIND, proxy_lens_kind: HoloProxyLensKind::RoundedBox, harmonic_lod_k: 4,
                max_raymarch_steps: MAX_RAYMARCH_STEPS_TDR, stationary_action_delta_s: 0.0,
                coords_10d: Manifold10DPoint::new(0.91, 0.96, 0.25, 0.38, 0.44, 0.20, 0.85, 0.96, 0.82, 0.22),
                constituency_tier: ConstituencyTier::ArefInstTwoTier, is_virtual: false,
                physical_twin: Some(PhysicalTwinLink {
                    twin_id: "TWIN-POIESIS-SHELTER".into(), domain: TwinDomain::MadeWorldArtefact,
                    asset_uri: "qualia-poiesis://shelter/quiet-thermal-pod.10d".into(),
                    semantic_model_q42: "semantic_model.q42#quiet-sanctuary-pod".into(),
                    m64_record_ref: "m64://poiesis/acoustic-thermal-envelope".into(),
                    summary: "Acoustic-isolated modular housing sanctuary twin (.10d / .m64)".into(),
                }),
            },
            HoloBeaconDescriptor {
                id: "STAR-PORTAL-04".into(), iri: "urn:civics:pattern:automated-housing-intake".into(),
                label: "Automated Portal Claim (Disputed Refusal)".into(), rdf_class: "qtop:ClinicalOrWelfareEntity".into(),
                holo_field_kind: HOLO_FIELD_KIND, proxy_lens_kind: HoloProxyLensKind::MetaballCluster, harmonic_lod_k: 1,
                max_raymarch_steps: MAX_RAYMARCH_STEPS_TDR, stationary_action_delta_s: 0.0,
                coords_10d: Manifold10DPoint::new(0.32, 0.18, 0.60, 0.72, -0.38, -0.25, 0.50, 0.41, 0.65, 0.89),
                constituency_tier: ConstituencyTier::Leaf10d, is_virtual: false,
                physical_twin: None,
            },
            HoloBeaconDescriptor {
                id: "STAR-BIOME-05".into(), iri: "intenteco://vic/urban-watershed-shelter-01".into(),
                label: "Local Country & Bioregion Shelter Commons".into(), rdf_class: "qtop:PlaceOrEcosystemEntity".into(),
                holo_field_kind: HOLO_FIELD_KIND, proxy_lens_kind: HoloProxyLensKind::HyperbolicCanopy, harmonic_lod_k: 5,
                max_raymarch_steps: MAX_RAYMARCH_STEPS_TDR, stationary_action_delta_s: 0.0,
                coords_10d: Manifold10DPoint::new(0.76, 0.85, 0.18, 0.12, -0.64, 0.32, 0.90, 0.88, 0.74, 0.56),
                constituency_tier: ConstituencyTier::ArefInstTwoTier, is_virtual: false,
                physical_twin: Some(PhysicalTwinLink {
                    twin_id: "TWIN-ECO-05".into(), domain: TwinDomain::BiosphereTaxon,
                    asset_uri: "intenteco://yarra-birrarung/canopy-watershed.10d".into(),
                    semantic_model_q42: "semantic_model.q42#birrarung-watershed".into(),
                    m64_record_ref: "m64://intenteco/riparian-microclimate".into(),
                    summary: "Bioregional cooling canopy & watershed safe-site twin (.10d / .m64)".into(),
                }),
            },
        ];

        let filaments = vec![
            PropertyFilament {
                id: "FIL-01".into(), source_id: "STAR-CLIN-02".into(), target_id: "STAR-HOUSING-03".into(),
                predicate_iri: "qualia:obligates".into(), label: "Clinical attestation => Safe Housing Duty".into(),
                emf_magic: Q42_EMF64_MAGIC, inference_kind: FilamentInferenceKind::StrictN3Implication,
                binding_weight_bps: 9_600, opcode: 0x10, energy_flux: 0.92,
            },
            PropertyFilament {
                id: "FIL-02".into(), source_id: "STAR-PERSON-01".into(), target_id: "STAR-PORTAL-04".into(),
                predicate_iri: "qualia:contradicts".into(), label: "0x30 Contradiction: Portal non-compliance vs Duty of Inquiry".into(),
                emf_magic: Q42_EMF64_MAGIC, inference_kind: FilamentInferenceKind::ParaconsistentTension0x30,
                binding_weight_bps: 9_850, opcode: PARACONSISTENT_OP_0X30, energy_flux: 1.0,
            },
            PropertyFilament {
                id: "FIL-03".into(), source_id: "STAR-HOUSING-03".into(), target_id: "STAR-BIOME-05".into(),
                predicate_iri: "grd:custodianshipOf".into(), label: "Hohfeldian Claim <-> Duty anchored in Place".into(),
                emf_magic: Q42_EMF64_MAGIC, inference_kind: FilamentInferenceKind::HohfeldianCorrelative,
                binding_weight_bps: 8_800, opcode: 0x31, energy_flux: 0.78,
            },
        ];

        let mut virtual_entities = vec![
            VirtualEntity {
                id: "VE-HOMELESS-GAP".into(),
                iri: "ont:VirtualEntity/automated-housing-policy-gap".into(),
                label: "Virtual Cohort: Caught in Automated Housing Portal Gap".into(),
                kind: VirtualEntityKind::CivicsPolicyGapCohort,
                query_predicate: "housing inquiry portal 0x30".into(),
                observer_did: "did:qi:civics:homelessness-inquiry".into(),
                pearl_do_intervention: Some(("async_written_intake".into(), "true".into())),
                coords_10d: Manifold10DPoint::new(0.88, 0.70, 0.45, 0.05, 0.12, 0.08, 0.78, 0.89, 0.86, 0.72),
                evaluated_member_iris: Vec::new(), evaluated_count: 0, requires_human_review: true,
            },
        ];
        for ve in &mut virtual_entities {
            evaluate_virtual_entity(ve, &stars, &filaments);
        }

        let mut virtual_properties = vec![
            VirtualProperty {
                id: "VP-VIBE-PRIORITY".into(), iri: "ont:VirtualProperty/accommodation-urgency".into(),
                label: "Vibe Cell: Sanctuary Priority Index".into(),
                evaluator: VirtualPropertyEvaluator::VibeReactiveCell,
                expression: "math.min(100, 62 + 34)".into(),
                source_beacon_id: "STAR-PERSON-01".into(), target_beacon_id: "STAR-HOUSING-03".into(),
                evaluated_value_display: String::new(), evaluated_numeric_minor: Some(96),
                confidence_bps: 9_600, emits_paraconsistent_0x30: false,
            },
            VirtualProperty {
                id: "VP-HOHFELD-DUTY".into(), iri: "ont:VirtualProperty/jural-duty-correlative".into(),
                label: "Hohfeld Correlative: Housing Claim <-> Duty".into(),
                evaluator: VirtualPropertyEvaluator::HohfeldianCorrelative,
                expression: "Claim: Safe accessible housing inquiry".into(),
                source_beacon_id: "STAR-PERSON-01".into(), target_beacon_id: "STAR-PORTAL-04".into(),
                evaluated_value_display: String::new(), evaluated_numeric_minor: None,
                confidence_bps: 10_000, emits_paraconsistent_0x30: true,
            },
            VirtualProperty {
                id: "VP-QUDT-AREA".into(), iri: "ont:VirtualProperty/shelter-floor-area".into(),
                label: "QUDT Integer Area (28.00 m2 -> ft2)".into(),
                evaluator: VirtualPropertyEvaluator::QudtUnitConversion,
                expression: "m2->ft2".into(),
                source_beacon_id: "STAR-HOUSING-03".into(), target_beacon_id: "STAR-BIOME-05".into(),
                evaluated_value_display: String::new(), evaluated_numeric_minor: Some(2800),
                confidence_bps: 10_000, emits_paraconsistent_0x30: false,
            },
        ];
        for vp in &mut virtual_properties {
            evaluate_virtual_property(vp, &stars, &filaments);
        }

        Self {
            workspace_title: "Thoughtware Galaxy — Homelessness & Civics Service-Pattern Inquiry".into(),
            stars,
            filaments,
            virtual_entities,
            virtual_properties,
            selected_beacon_id: Some("STAR-PERSON-01".into()),
            orbit_rx_deg: 12.0,
            orbit_ry_deg: -18.0,
            orbit_rz_deg: 0.0,
            zoom: 1.0,
            time_progress: 0.72,
        }
    }

    pub fn project_beacons(&self, width: u32, height: u32, out: &mut [ProjectedStar2D]) -> usize {
        let cam = workbench_frame_camera_pod(self.orbit_rx_deg, self.orbit_ry_deg, self.zoom, width, height);
        let man = workbench_manifold_projection_pod(
            self.orbit_rx_deg, self.orbit_ry_deg, self.orbit_rz_deg, self.zoom, 1.0, self.time_progress,
        );
        project_stars_into_slice(&self.stars, &cam, &man, width as f32, height as f32, out)
    }

    pub fn add_virtual_entity(&mut self, label: &str, query_predicate: &str, pearl_var: Option<&str>) {
        let idx = self.virtual_entities.len() + 1;
        let mut ve = VirtualEntity {
            id: format!("VE-CUSTOM-{idx:02}"),
            iri: format!("ont:VirtualEntity/custom-{idx:02}"),
            label: label.trim().to_string(),
            kind: if pearl_var.is_some() {
                VirtualEntityKind::PearlCounterfactualScenario
            } else {
                VirtualEntityKind::IntensionalQueryCohort
            },
            query_predicate: query_predicate.trim().to_string(),
            observer_did: "did:qi:sanctuary:operator".into(),
            pearl_do_intervention: pearl_var.filter(|v| !v.trim().is_empty()).map(|v| (v.trim().to_string(), "enabled".into())),
            coords_10d: Manifold10DPoint::new(0.82, 0.80, 0.4, -0.1, 0.48, 0.15, 0.8, 0.91, 0.85, 0.64),
            evaluated_member_iris: Vec::new(),
            evaluated_count: 0,
            requires_human_review: false,
        };
        evaluate_virtual_entity(&mut ve, &self.stars, &self.filaments);
        self.virtual_entities.push(ve);
    }

    pub fn add_virtual_property(&mut self, label: &str, evaluator: VirtualPropertyEvaluator, expr: &str) {
        let idx = self.virtual_properties.len() + 1;
        let mut vp = VirtualProperty {
            id: format!("VP-CUSTOM-{idx:02}"),
            iri: format!("ont:VirtualProperty/custom-{idx:02}"),
            label: label.trim().to_string(),
            evaluator,
            expression: expr.trim().to_string(),
            source_beacon_id: self.stars.first().map(|s| s.id.clone()).unwrap_or_default(),
            target_beacon_id: self.stars.get(2).or_else(|| self.stars.last()).map(|s| s.id.clone()).unwrap_or_default(),
            evaluated_value_display: String::new(),
            evaluated_numeric_minor: None,
            confidence_bps: 9_000,
            emits_paraconsistent_0x30: false,
        };
        evaluate_virtual_property(&mut vp, &self.stars, &self.filaments);
        self.virtual_properties.push(vp);
    }
}
