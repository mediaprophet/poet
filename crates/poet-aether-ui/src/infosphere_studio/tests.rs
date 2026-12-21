// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

//! Comprehensive unit tests for Poet's Infosphere Studio (`WP-V19-05`).

use super::model::{
    ArtisticCraftForm, EpistemicModality, InfosphereStudioState, NarrativeGenre,
};
use crate::kinds::ContainerKind;

#[test]
fn soap_tree_praxis_preset_validates_and_emits_canonical_v19_n3() {
    let state = InfosphereStudioState::soap_tree_praxis_preset();
    let report = state.validate();
    assert!(report.valid, "expected valid Soap Tree preset, got: {:?}", report.issues);

    let n3 = state.to_v19_n3().expect("Soap Tree N3 emission succeeds");
    assert!(n3.contains("@prefix qctx:    <https://ns.civics.au/qualiadb/infosphere-layers#> ."));
    assert!(n3.contains("@prefix poiesis: <https://ns.civics.au/qualia-poiesis/biosphere-techne#> ."));
    assert!(n3.contains("poiesis:Praxis_AustralianSoapTreeCleanser a poiesis:HolisticPraxisConcept ;"));
    assert!(n3.contains("<urn:qualiadb:steme:Alphitonia_excelsa>"));
    assert!(n3.contains("jikiringi (Tiwi Country)"));
    assert!(n3.contains("poiesis:SoapTreeMatterInteraction a qfmt:M64_MatterRecord ;"));
    assert!(n3.contains("poiesis:SoapTreeEmbodiedWeave a qdb:CausalTemporalWeave ;"));
    assert!(n3.contains("qdb:hasProvenanceNquin <urn:qualiadb:q42:CustodialEthnobotanyProvenance>"));
    assert!(n3.contains("qdb:epistemicModality qdb:EpistemicModality_Documentary ;"));
    assert!(n3.contains("poiesis:hasArtisticCraftForm poiesis:CraftForm_VolumetricForm10dM64 ;"));
    assert!(n3.contains("poiesis:hasNarrativeGenre poiesis:Genre_FieldMonograph ;"));
    assert!(n3.contains("skos:inScheme poiesis:NarrativeGenreScheme"));
    assert!(n3.contains("qtool:disclosedAgentInvolvement true ;"));
    assert!(!n3.contains("owl:Thing"));
    assert!(!n3.contains("owl:sameAs"));
}

#[test]
fn streets_gaytime_1959_fossilization_preset_validates_and_emits_v19_n3() {
    let state = InfosphereStudioState::streets_gaytime_1959_preset();
    let report = state.validate();
    assert!(report.valid, "expected valid 1959 Gaytime preset, got: {:?}", report.issues);

    let n3 = state.to_v19_n3().expect("1959 Gaytime N3 emission succeeds");
    assert!(n3.contains("qctx:orthographicToken \"gay\" ;"));
    assert!(n3.contains("qctx:temporalValidityInterval \"1800/1965\" ;"));
    assert!(n3.contains("poiesis:StreetsGaytimeFossilization a qctx:LexicalFossilization ;"));
    assert!(n3.contains("qctx:crystallizedEpoch \"1959\" ;"));
    assert!(n3.contains("qctx:geographicLocus \"Australia\" ;"));
    assert!(n3.contains("poiesis:Artifact_StreetsGaytime_1959 a poiesis:EngineeredTwin ;"));
    assert!(n3.contains("qctx:exhibitsLexicalFossilization poiesis:StreetsGaytimeFossilization ."));
}

#[test]
fn n3_emission_is_strictly_deterministic_and_json_roundtrips() {
    let state = InfosphereStudioState::streets_gaytime_1959_preset();
    let n3_a = state.to_v19_n3().expect("first emit");
    let n3_b = state.to_v19_n3().expect("second emit");
    assert_eq!(n3_a, n3_b, "v1.9 N3 emission must be byte-for-byte deterministic");

    let json = serde_json::to_string(&state).expect("serialize InfosphereStudioState");
    let restored: InfosphereStudioState =
        serde_json::from_str(&json).expect("deserialize InfosphereStudioState");
    assert_eq!(restored, state);
    assert_eq!(restored.to_v19_n3().unwrap(), n3_a);
}

#[test]
fn rejects_missing_epistemic_modality_fail_closed() {
    let mut state = InfosphereStudioState::soap_tree_praxis_preset();
    state.creative_work.epistemic_modality = None;

    let report = state.validate();
    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == "CREATIVE_WORK_MISSING_EPISTEMIC_MODALITY"),
        "expected CREATIVE_WORK_MISSING_EPISTEMIC_MODALITY, got: {:?}",
        report.issues
    );
    assert!(state.to_v19_n3().is_err(), "to_v19_n3 must fail closed when epistemicModality is missing");
}

#[test]
fn rejects_stripped_disclosed_agent_involvement_on_agent_assisted_draft() {
    let mut state = InfosphereStudioState::soap_tree_praxis_preset();
    state.tool_disclosure.agent_assisted_draft = true;
    state.tool_disclosure.disclosed_agent_involvement = false;

    let report = state.validate();
    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == "TOOL_DISCLOSURE_STRIPPED"),
        "expected TOOL_DISCLOSURE_STRIPPED, got: {:?}",
        report.issues
    );
    assert!(
        state.to_v19_n3().is_err(),
        "to_v19_n3 must fail closed when disclosedAgentInvolvement is stripped"
    );
}

#[test]
fn strictly_separates_epistemic_modality_craft_form_and_narrative_genre() {
    let mut state = InfosphereStudioState::soap_tree_praxis_preset();
    state.creative_work.epistemic_modality = Some(EpistemicModality::Allegory);
    state.creative_work.artistic_craft_form = ArtisticCraftForm::AcousticMusicQac;
    state.creative_work.narrative_genre = NarrativeGenre::FableParable;

    let n3 = state.to_v19_n3().expect("allegory + acoustic music + fable is valid");
    assert!(n3.contains("qdb:epistemicModality qdb:EpistemicModality_Allegory ;"));
    assert!(n3.contains("poiesis:hasArtisticCraftForm poiesis:CraftForm_AcousticMusicQac ;"));
    assert!(n3.contains("poiesis:hasNarrativeGenre poiesis:Genre_FableParable ;"));
}

#[test]
fn rejects_incomplete_holistic_praxis_and_dangling_statute_and_forbidden_terms() {
    let mut state = InfosphereStudioState::soap_tree_praxis_preset();
    state.holistic_praxis.living_organism_uris.clear();
    state.jurisdictional_layer.interpretations[0].construes_statute_id =
        "qjur:Statute_NonExistent".into();
    state.tool_disclosure.adversarial_provocation_detected = true;
    state.tool_disclosure.extracts_behavioral_qualia_score = true;
    state.creative_work.title = "Attempted owl:sameAs reduction".into();

    let report = state.validate();
    assert!(!report.valid);
    let codes: Vec<&str> = report.issues.iter().map(|i| i.code).collect();
    assert!(codes.contains(&"PRAXIS_MISSING_ORGANISM"));
    assert!(codes.contains(&"JURISDICTION_DANGLING_STATUTE_LINK"));
    assert!(codes.contains(&"TOOL_ADVERSARIAL_PROVOCATION"));
    assert!(codes.contains(&"QUALIA_BEHAVIORAL_EXTRACTION"));
    assert!(codes.contains(&"FORBIDDEN_OWL_REDUCTION"));
}

#[test]
fn container_kind_infosphere_studio_registers_cleanly() {
    assert_eq!(ContainerKind::InfosphereStudio.id(), "infosphere_studio");
    assert_eq!(
        ContainerKind::from_id("infosphere_studio"),
        Some(ContainerKind::InfosphereStudio)
    );
    assert_eq!(ContainerKind::InfosphereStudio.honesty(), "live");
}
