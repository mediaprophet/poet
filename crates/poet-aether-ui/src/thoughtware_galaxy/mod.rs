//! Flagship "Thoughtware Galaxy" Ontology Studio, `VirtualEntity` / `VirtualProperty`
//! Engine, `Q42LEX` v4 UTF/BiDi Unrecorded-Term Studio, and 40-Modality Solver Workbench
//! (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

pub mod galaxy_manifold;
pub mod galaxy_presets;
pub mod lexicon_engine;
pub mod modality_lab;
pub mod ui;
pub mod ui_panels;
pub mod unrecorded_utf_lexicon;

#[cfg(test)]
mod tests;

pub use galaxy_manifold::{
    div_round_bankers, pick_beacon_at_screen_pos, project_stars_into_slice, ConstituencyTier,
    FilamentInferenceKind, HoloBeaconDescriptor, HoloProxyLensKind, Manifold10DPoint,
    PhysicalTwinLink, ProjectedStar2D, PropertyFilament, TwinDomain, VirtualEntity,
    VirtualEntityKind, VirtualProperty, VirtualPropertyEvaluator, HOLO_FIELD_KIND,
    MAX_RAYMARCH_STEPS_TDR, PARACONSISTENT_OP_0X30, Q42_EMF64_MAGIC,
};
pub use galaxy_presets::{
    evaluate_virtual_entity, evaluate_virtual_property, resolve_anvil_execution_route,
    AnvilExecutionProfile, HardwareBackendKind, ThoughtwareGalaxyManifold,
};
pub use lexicon_engine::{
    GazetteerMatchHit, InternOutcome, LexiconInternerV4, LexiconRecognitionResult,
    UnrecordedLexiconEngine,
};
pub use modality_lab::{
    check_qudt_dimension_match, check_sheaf_cohomology, convert_qudt_integer,
    evaluate_ltl_slice, evaluate_three_stage_shex_n3_shacl, export_galaxy_qecp_pdf_brief,
    inspect_top_level_triad, manufacture_instrument_package, solve_dung_grounded,
    trace_pearl_do_intervention, AgentTriadKind, BelnapTruth, DepthMode, GuardianshipRegimeKind,
    JuralPosition, LtlOp, ModalityDescriptor, ModalityFamily, QudtDimension, ReviewStatus,
    ReviewableAssertion, SemanticInstrumentPackagePreview, ThreeStageValidationReport,
    TriadInspectionResult, ALL_MODALITIES,
};
pub use ui::ThoughtwareGalaxyStudioBay;
pub use unrecorded_utf_lexicon::{
    analyze_utf_and_bidi, generate_60bit_token, BidiDirection, CompositionalSemioticsContext,
    CulturalCustodianshipGuard, CustodianshipKind, IntensionalRelation, IntensionalRelationKind,
    OntologicalGrapheme, ScriptFamily, SemanticModality, UnrecordedTermDefinition,
    UtfAnalysisReport, LEX_MAGIC_V4, LEX_TAG_NAMESPACED, LEX_TAG_STRING, LEX_VERSION_V4,
};

use crate::wordnet_q42_ontology::{
    compile_ontology_to_q42_pack, CompiledQ42OntologyArtifact, OntologySourcePreset,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GalaxyTheme {
    DaylightBotanical,
    StarlightGalaxy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GalaxyStudioSection {
    GalaxyManifold,
    UnrecordedUtfLexicon,
    ModalityLab,
    ReviewAndExport,
}

impl GalaxyStudioSection {
    pub const ALL: [Self; 4] = [
        Self::GalaxyManifold,
        Self::UnrecordedUtfLexicon,
        Self::ModalityLab,
        Self::ReviewAndExport,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::GalaxyManifold => "1. Thoughtware Galaxy (10D & Virtuals)",
            Self::UnrecordedUtfLexicon => "2. Unrecorded-Term & UTF/BiDi Studio",
            Self::ModalityLab => "3. 40-Modality & SHACL Solver Lab",
            Self::ReviewAndExport => "4. Review, Align & QECP Package",
        }
    }
}

/// Complete coordinated state for `ThoughtwareGalaxyStudioBay`.
#[derive(Clone, Debug)]
pub struct ThoughtwareGalaxyState {
    pub theme: GalaxyTheme,
    pub active_section: GalaxyStudioSection,
    pub daemon_4242_online: bool,
    pub depth_mode: DepthMode,
    pub selected_family: Option<ModalityFamily>,
    pub galaxy: ThoughtwareGalaxyManifold,
    pub lexicon: UnrecordedLexiconEngine,
    pub review_items: Vec<ReviewableAssertion>,
    pub compiled_ontologies: Vec<CompiledQ42OntologyArtifact>,
    pub last_package: Option<SemanticInstrumentPackagePreview>,
    pub last_pdf_summary: Option<String>,
}

impl Default for ThoughtwareGalaxyState {
    fn default() -> Self {
        let mut compiled_ontologies = Vec::new();
        if let Ok(a) = compile_ontology_to_q42_pack(
            OntologySourcePreset::UnCrpdHumanRights.slug(),
            OntologySourcePreset::UnCrpdHumanRights.title(),
            OntologySourcePreset::UnCrpdHumanRights.default_turtle_source(),
            true,
        ) {
            compiled_ontologies.push(a);
        }
        Self {
            theme: GalaxyTheme::StarlightGalaxy,
            active_section: GalaxyStudioSection::GalaxyManifold,
            daemon_4242_online: true,
            depth_mode: DepthMode::EverydayCommunity,
            selected_family: None,
            galaxy: ThoughtwareGalaxyManifold::homelessness_civics_preset(),
            lexicon: UnrecordedLexiconEngine::default(),
            review_items: vec![
                ReviewableAssertion {
                    assertion_id: "REV-01".into(),
                    subject_label: "doid:2055 (PTSD)".into(),
                    predicate: "skos:closeMatch".into(),
                    object_label: "crpd:Article19_IndependentLivingAndSanctuary".into(),
                    status: ReviewStatus::Proposed,
                    reviewer_did: None,
                    close_match_score_bps: 9_420,
                },
                ReviewableAssertion {
                    assertion_id: "REV-02".into(),
                    subject_label: "Automated Portal Determination".into(),
                    predicate: "qualia:contradicts (0x30)".into(),
                    object_label: "cml:DutyOfInquiry".into(),
                    status: ReviewStatus::ContestedRetained,
                    reviewer_did: Some("did:qi:sanctuary:steward".into()),
                    close_match_score_bps: 9_850,
                },
            ],
            compiled_ontologies,
            last_package: None,
            last_pdf_summary: None,
        }
    }
}

impl ThoughtwareGalaxyState {
    pub fn advance_review_status(&mut self, idx: usize) {
        if let Some(item) = self.review_items.get_mut(idx) {
            item.status = match item.status {
                ReviewStatus::Proposed => {
                    item.reviewer_did = Some("did:qi:peer:reviewer".into());
                    ReviewStatus::Reviewed
                }
                ReviewStatus::Reviewed => {
                    item.reviewer_did = Some("did:qi:sanctuary:attestor".into());
                    ReviewStatus::Attested
                }
                ReviewStatus::Attested => ReviewStatus::Attested,
                ReviewStatus::ContestedRetained => ReviewStatus::ContestedRetained,
            };
        }
    }
}
