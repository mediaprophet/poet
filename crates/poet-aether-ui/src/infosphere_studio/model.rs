// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

//! Authoring state types and worked-example presets for Poet's Infosphere Studio (`WP-V19-05`).

use crate::epistemic_diagnostics::PcPaydownStatus;
use serde::{Deserialize, Serialize};

/// Active authoring section inside `InfosphereStudioView`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfosphereStudioTab {
    #[default]
    UtteranceAndFossilization,
    JurisdictionalLayer,
    HolisticPraxis,
    CreativeWork,
    ToolDisclosure,
    N3Preview,
}

impl InfosphereStudioTab {
    pub const ALL: [Self; 6] = [
        Self::UtteranceAndFossilization,
        Self::JurisdictionalLayer,
        Self::HolisticPraxis,
        Self::CreativeWork,
        Self::ToolDisclosure,
        Self::N3Preview,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::UtteranceAndFossilization => "Utterance & Fossilization",
            Self::JurisdictionalLayer => "Jurisdiction (qjur)",
            Self::HolisticPraxis => "Holistic Praxis",
            Self::CreativeWork => "Creative Work",
            Self::ToolDisclosure => "Tool Disclosure (qtool)",
            Self::N3Preview => "v1.9 N3 / Turtle",
        }
    }
}

/// Authoring state for `qctx:UtteranceContextFrame` (`qctx:InfosphereLayer`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UtteranceContextFrame {
    pub id: String,
    pub orthographic_token: String,
    pub language_tag: String,
    pub temporal_epoch: String,
    pub geographic_locus: String,
    pub medium_class: String,
    pub genealogical_vernacular: String,
    pub contextual_sense_uri: String,
    pub sense_definition: String,
    pub conflation_hazard_with: Vec<String>,
}

/// Authoring state for `qctx:LexicalFossilization` (`qctx:InfosphereLayer`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexicalFossilization {
    pub id: String,
    pub artifact_uri: String,
    pub human_centric_name: String,
    pub crystallized_epoch: String,
    pub geographic_locus: String,
    pub preserved_historical_sense: String,
}

/// Statutory enactment record (`qjur:LegislativeEnactment`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LegislativeEnactment {
    pub id: String,
    pub citation: String,
    pub jurisdiction_locus: String,
    pub enacted_epoch: String,
    pub governed_place_uri: String,
}

/// Judicial construction record (`qjur:JudicialInterpretation`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudicialInterpretation {
    pub id: String,
    pub case_citation: String,
    pub court_or_tribunal: String,
    pub decided_epoch: String,
    pub construes_statute_id: String,
    pub holding_summary: String,
}

/// Composable jurisdictional layer (`qjur:JurisdictionalLayer`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JurisdictionalLayer {
    pub id: String,
    pub title: String,
    pub governed_by_place_history_uri: String,
    pub enactments: Vec<LegislativeEnactment>,
    pub interpretations: Vec<JudicialInterpretation>,
}

/// Place-rooted ethnobotanical / custodial praxis (`poiesis:HolisticPraxisConcept`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HolisticPraxisConcept {
    pub id: String,
    pub human_centric_name: String,
    pub recorded_custodial_lexemes: Vec<String>,
    pub living_organism_uris: Vec<String>,
    pub anatomical_part: String,
    pub matter_interaction_id: String,
    pub active_compounds: String,
    pub reagent_medium: String,
    pub emergent_physical_state: String,
    pub embodied_action_weave_id: String,
    pub embodied_action_weave_definition: String,
    pub provenance_q42_uri: String,
}

/// Strict evidentiary truth claim (`qdb:epistemicModality`), kept separate from
/// artistic craft form and narrative genre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EpistemicModality {
    Documentary,
    Reconstruction,
    OralWitness,
    Allegory,
    Counterfactual,
    SpeculativeFiction,
}

impl EpistemicModality {
    pub const ALL: [Self; 6] = [
        Self::Documentary,
        Self::Reconstruction,
        Self::OralWitness,
        Self::Allegory,
        Self::Counterfactual,
        Self::SpeculativeFiction,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Documentary => "Documentary",
            Self::Reconstruction => "Reconstruction",
            Self::OralWitness => "Oral Witness",
            Self::Allegory => "Allegory",
            Self::Counterfactual => "Counterfactual",
            Self::SpeculativeFiction => "Speculative Fiction",
        }
    }

    pub fn curie(self) -> &'static str {
        match self {
            Self::Documentary => "qdb:EpistemicModality_Documentary",
            Self::Reconstruction => "qdb:EpistemicModality_Reconstruction",
            Self::OralWitness => "qdb:EpistemicModality_OralWitness",
            Self::Allegory => "qdb:EpistemicModality_Allegory",
            Self::Counterfactual => "qdb:EpistemicModality_Counterfactual",
            Self::SpeculativeFiction => "qdb:EpistemicModality_SpeculativeFiction",
        }
    }
}

/// Artistic medium & craft discipline (`poiesis:ArtisticCraftForm`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArtisticCraftForm {
    LiteraryProse,
    AcousticMusicQac,
    VolumetricForm10dM64,
    ChoreographyWeaveCth,
    CartographyMapLens,
    EcologicalArchitecture,
    CorrespondenceLetter,
}

impl ArtisticCraftForm {
    pub const ALL: [Self; 7] = [
        Self::LiteraryProse,
        Self::AcousticMusicQac,
        Self::VolumetricForm10dM64,
        Self::ChoreographyWeaveCth,
        Self::CartographyMapLens,
        Self::EcologicalArchitecture,
        Self::CorrespondenceLetter,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::LiteraryProse => "Literary Prose",
            Self::AcousticMusicQac => "Acoustic Music (.qac)",
            Self::VolumetricForm10dM64 => "Volumetric Form (.10d / .m64)",
            Self::ChoreographyWeaveCth => "Choreography Weave (CTH)",
            Self::CartographyMapLens => "Cartography (Map Lens)",
            Self::EcologicalArchitecture => "Ecological Architecture",
            Self::CorrespondenceLetter => "Correspondence Letter",
        }
    }

    pub fn curie(self) -> &'static str {
        match self {
            Self::LiteraryProse => "poiesis:CraftForm_LiteraryProse",
            Self::AcousticMusicQac => "poiesis:CraftForm_AcousticMusicQac",
            Self::VolumetricForm10dM64 => "poiesis:CraftForm_VolumetricForm10dM64",
            Self::ChoreographyWeaveCth => "poiesis:CraftForm_ChoreographyWeaveCth",
            Self::CartographyMapLens => "poiesis:CraftForm_CartographyMapLens",
            Self::EcologicalArchitecture => "poiesis:CraftForm_EcologicalArchitecture",
            Self::CorrespondenceLetter => "poiesis:CraftForm_CorrespondenceLetter",
        }
    }
}

/// Cross-cultural narrative & dramatic genre (`poiesis:NarrativeGenre` in `poiesis:NarrativeGenreScheme`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NarrativeGenre {
    OralHistory,
    FieldMonograph,
    CivicChronicle,
    FableParable,
    EcologicalDrama,
    SpeculativeFable,
    AdministrativeCorrespondence,
}

impl NarrativeGenre {
    pub const ALL: [Self; 7] = [
        Self::OralHistory,
        Self::FieldMonograph,
        Self::CivicChronicle,
        Self::FableParable,
        Self::EcologicalDrama,
        Self::SpeculativeFable,
        Self::AdministrativeCorrespondence,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OralHistory => "Oral History",
            Self::FieldMonograph => "Field Monograph",
            Self::CivicChronicle => "Civic Chronicle",
            Self::FableParable => "Fable / Parable",
            Self::EcologicalDrama => "Ecological Drama",
            Self::SpeculativeFable => "Speculative Fable",
            Self::AdministrativeCorrespondence => "Administrative Correspondence",
        }
    }

    pub fn curie(self) -> &'static str {
        match self {
            Self::OralHistory => "poiesis:Genre_OralHistory",
            Self::FieldMonograph => "poiesis:Genre_FieldMonograph",
            Self::CivicChronicle => "poiesis:Genre_CivicChronicle",
            Self::FableParable => "poiesis:Genre_FableParable",
            Self::EcologicalDrama => "poiesis:Genre_EcologicalDrama",
            Self::SpeculativeFable => "poiesis:Genre_SpeculativeFable",
            Self::AdministrativeCorrespondence => "poiesis:Genre_AdministrativeCorrespondence",
        }
    }
}

/// Authoring metadata for `poiesis:CreativeWork` with strict separation between
/// `qdb:epistemicModality`, `poiesis:ArtisticCraftForm`, and `poiesis:NarrativeGenre`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreativeWorkMeta {
    pub work_id: String,
    pub title: String,
    pub prov_was_attributed_to: String,
    pub epistemic_modality: Option<EpistemicModality>,
    pub artistic_craft_form: ArtisticCraftForm,
    pub narrative_genre: NarrativeGenre,
    pub license_uri: String,
    pub paydown_status: PcPaydownStatus,
    pub protect_correspondence_policy: bool,
}

/// Supportive tool disclosure & purpose-limitation state (`qtool:*`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDisclosureState {
    pub activity_id: String,
    pub agent_assisted_draft: bool,
    pub disclosed_agent_involvement: bool,
    pub associated_agent_uri: String,
    pub charter_id: String,
    pub mandated_purpose_scope: String,
    pub interaction_posture: String,
    pub preserves_human_discretion: bool,
    pub prohibits_secondary_training_or_harvesting: bool,
    pub adversarial_provocation_detected: bool,
    pub extracts_behavioral_qualia_score: bool,
}

/// Single fail-closed validation issue detected in `InfosphereStudioState`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InfosphereValidationIssue {
    pub code: &'static str,
    pub field: &'static str,
    pub message: String,
}

/// Result of fail-closed v1.9 validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InfosphereValidationReport {
    pub valid: bool,
    pub issues: Vec<InfosphereValidationIssue>,
}

/// Complete authoring state for Poet's Infosphere Studio (`WP-V19-05`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfosphereStudioState {
    pub active_section: InfosphereStudioTab,
    pub utterance_frame: UtteranceContextFrame,
    pub lexical_fossilization: Option<LexicalFossilization>,
    pub jurisdictional_layer: JurisdictionalLayer,
    pub holistic_praxis: HolisticPraxisConcept,
    pub creative_work: CreativeWorkMeta,
    pub tool_disclosure: ToolDisclosureState,
}

impl Default for InfosphereStudioState {
    fn default() -> Self {
        Self::soap_tree_praxis_preset()
    }
}

impl InfosphereStudioState {
    /// Worked Example 1: Australian Soap Tree (*Alphitonia excelsa*) custodial ethnobotanical praxis.
    pub fn soap_tree_praxis_preset() -> Self {
        Self {
            active_section: InfosphereStudioTab::HolisticPraxis,
            utterance_frame: UtteranceContextFrame {
                id: "qctx:Frame_TiwiSoapTreePraxis".into(),
                orthographic_token: "jikiringi".into(),
                language_tag: "tiw".into(),
                temporal_epoch: "1900/2026".into(),
                geographic_locus: "Tiwi Country, Northern Australia".into(),
                medium_class: "OralCustodialTransmission".into(),
                genealogical_vernacular: "Tiwi & mainland Australian ethnobotanical stewardship".into(),
                contextual_sense_uri: "qctx:Sense_Jikiringi_SoapTreeCleanser".into(),
                sense_definition: "Place-rooted bush cleanser praxis uniting Alphitonia excelsa leaves, water/saliva, and antiseptic saponin lather.".into(),
                conflation_hazard_with: vec!["qctx:Sense_CommercialDetergent_Synthetic".into()],
            },
            lexical_fossilization: None,
            jurisdictional_layer: JurisdictionalLayer {
                id: "qjur:Layer_CustodialEthnobotanyAustralia".into(),
                title: "Australian Cultural & Biological Heritage Stewardship".into(),
                governed_by_place_history_uri: "urn:qualiadb:step:NorthernAustraliaBioregion".into(),
                enactments: vec![LegislativeEnactment {
                    id: "qjur:Statute_EPBCAct1999_Cth".into(),
                    citation: "Environment Protection and Biodiversity Conservation Act 1999 (Cth)".into(),
                    jurisdiction_locus: "Commonwealth of Australia".into(),
                    enacted_epoch: "1999".into(),
                    governed_place_uri: "urn:qualiadb:step:NorthernAustraliaBioregion".into(),
                }],
                interpretations: vec![JudicialInterpretation {
                    id: "qjur:Judgment_BiodiversityCustody_2024".into(),
                    case_citation: "Custodial Knowledge Stewardship Reference [2024]".into(),
                    court_or_tribunal: "Federal Court of Australia".into(),
                    decided_epoch: "2024".into(),
                    construes_statute_id: "qjur:Statute_EPBCAct1999_Cth".into(),
                    holding_summary: "Affirms free, prior, and informed custodial attribution for ethnobotanical records.".into(),
                }],
            },
            holistic_praxis: HolisticPraxisConcept {
                id: "poiesis:Praxis_AustralianSoapTreeCleanser".into(),
                human_centric_name: "Soap Tree / Red Ash Bush Cleanser Praxis".into(),
                recorded_custodial_lexemes: vec![
                    "jikiringi (Tiwi Country)".into(),
                    "jikiringini (Tiwi Country)".into(),
                    "murrung (recorded mainland usage)".into(),
                    "culgera-culgera (recorded mainland usage)".into(),
                ],
                living_organism_uris: vec![
                    "urn:qualiadb:steme:Alphitonia_excelsa".into(),
                    "urn:qualiadb:steme:Acacia_holosericea".into(),
                ],
                anatomical_part: "Mature saponin-rich leaves / foliage".into(),
                matter_interaction_id: "poiesis:SoapTreeMatterInteraction".into(),
                active_compounds: "Triterpenoid saponins, antiseptic and anti-inflammatory phytochemicals".into(),
                reagent_medium: "Creek or rain water, or human saliva when travelling dry Country".into(),
                emergent_physical_state: "Foaming surfactant micelle soap lather and soothing medicinal wash".into(),
                embodied_action_weave_id: "poiesis:SoapTreeEmbodiedWeave".into(),
                embodied_action_weave_definition: "Crushing and scrunching mature leaves between palms with water or saliva to raise antiseptic saponin lather for cleansing skin, wounds, headache, or sore eyes.".into(),
                provenance_q42_uri: "urn:qualiadb:q42:CustodialEthnobotanyProvenance".into(),
            },
            creative_work: CreativeWorkMeta {
                work_id: "poiesis:Work_SoapTreeEthnobotanyChronicle".into(),
                title: "Australian Soap Tree (Alphitonia excelsa) Custodial Praxis Chronicle".into(),
                prov_was_attributed_to: "did:q42:person:timothy-holborn".into(),
                epistemic_modality: Some(EpistemicModality::Documentary),
                artistic_craft_form: ArtisticCraftForm::VolumetricForm10dM64,
                narrative_genre: NarrativeGenre::FieldMonograph,
                license_uri: "https://ns.civics.au/license/pc-paydown-1.0#policy".into(),
                paydown_status: PcPaydownStatus::default(),
                protect_correspondence_policy: true,
            },
            tool_disclosure: ToolDisclosureState {
                activity_id: "qtool:Activity_SoapTreeAuthoringAssist".into(),
                agent_assisted_draft: true,
                disclosed_agent_involvement: true,
                associated_agent_uri: "urn:qualiadb:agent:poet-supportive-assistant".into(),
                charter_id: "qtool:Charter_PoetAuthoringSupport".into(),
                mandated_purpose_scope: "poiesis:Scope_EthnobotanicalProvenanceDrafting".into(),
                interaction_posture: "supportive-proposal".into(),
                preserves_human_discretion: true,
                prohibits_secondary_training_or_harvesting: true,
                adversarial_provocation_detected: false,
                extracts_behavioral_qualia_score: false,
            },
        }
    }

    /// Worked Example 2: 1959 Streets Gaytime diachronic lexical fossilization.
    pub fn streets_gaytime_1959_preset() -> Self {
        let mut state = Self::soap_tree_praxis_preset();
        state.active_section = InfosphereStudioTab::UtteranceAndFossilization;
        state.utterance_frame = UtteranceContextFrame {
            id: "qctx:Frame_Australian1959ConfectioneryPrint".into(),
            orthographic_token: "gay".into(),
            language_tag: "en-AU".into(),
            temporal_epoch: "1800/1965".into(),
            geographic_locus: "Australia".into(),
            medium_class: "ArchivalNewspaperArticle".into(),
            genealogical_vernacular: "Mid-20th-century Australian popular print vernacular".into(),
            contextual_sense_uri: "qctx:Sense_Gay_Early20thCenturyPrint".into(),
            sense_definition: "Joyful, festive, light-hearted, carefree in early-20th-century print.".into(),
            conflation_hazard_with: vec!["qctx:Sense_Gay_ContemporaryIdentityTerm".into()],
        };
        state.lexical_fossilization = Some(LexicalFossilization {
            id: "poiesis:StreetsGaytimeFossilization".into(),
            artifact_uri: "poiesis:Artifact_StreetsGaytime_1959".into(),
            human_centric_name: "Gaytime (1959) / Golden Gaytime (1970)".into(),
            crystallized_epoch: "1959".into(),
            geographic_locus: "Australia".into(),
            preserved_historical_sense: "qctx:Sense_Gay_Early20thCenturyPrint".into(),
        });
        state.creative_work = CreativeWorkMeta {
            work_id: "poiesis:Work_StreetsGaytime1959FossilizationNote".into(),
            title: "Diachronic Lexical Fossilization in 1959 Australian Confectionery Naming".into(),
            prov_was_attributed_to: "did:q42:person:timothy-holborn".into(),
            epistemic_modality: Some(EpistemicModality::Documentary),
            artistic_craft_form: ArtisticCraftForm::LiteraryProse,
            narrative_genre: NarrativeGenre::CivicChronicle,
            license_uri: "https://ns.civics.au/license/pc-paydown-1.0#policy".into(),
            paydown_status: PcPaydownStatus::default(),
            protect_correspondence_policy: true,
        };
        state
    }
}
