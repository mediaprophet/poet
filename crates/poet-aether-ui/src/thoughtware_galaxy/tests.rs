//! Comprehensive Unit & Integration Tests for `thoughtware_galaxy` (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::galaxy_manifold::*;
use super::modality_lab::*;
use super::unrecorded_utf_lexicon::*;
use super::{GalaxyStudioSection, GalaxyTheme, ThoughtwareGalaxyState};
use crate::verifiable_pdf_printer::{verify_pdf_dossier_signatures, RecipientReportProfile};

#[test]
fn galaxy_manifold_10d_projection_twin_picking_and_anvil_routing() {
    let manifold = ThoughtwareGalaxyManifold::homelessness_civics_preset();
    assert_eq!(manifold.stars.len(), 5);
    assert!(manifold.stars.iter().all(|s| s.holo_field_kind == HOLO_FIELD_KIND));
    assert!(manifold.stars.iter().all(|s| s.max_raymarch_steps <= MAX_RAYMARCH_STEPS_TDR));
    assert!(manifold.filaments.iter().any(|f| f.is_paraconsistent_tension()));
    assert!(manifold.filaments.iter().all(|f| f.emf_magic == Q42_EMF64_MAGIC));

    // Zero-heap slice projection & bijective .10d/.m64 twin picking
    let mut buf = [ProjectedStar2D::default(); 16];
    let n = manifold.project_beacons(640, 240, &mut buf);
    assert_eq!(n, 5);
    let first = buf[0];
    assert!(first.visible);
    let picked = pick_beacon_at_screen_pos(&buf[..n], first.screen_x, first.screen_y, 2.0);
    assert_eq!(picked, Some(0));
    let twin = manifold.stars[0].physical_twin.as_ref().expect("natural person sensory twin");
    assert_eq!(twin.domain, TwinDomain::Anatomy);
    assert!(twin.asset_uri.ends_with(".10d"));

    // Anvil :4242 native-first vs :4242-absent WASM fallback
    let native_cuda = resolve_anvil_execution_route(true, "windows", true, true);
    assert!(!native_cuda.is_wasm_fallback);
    assert_eq!(native_cuda.selected_backend, HardwareBackendKind::Cuda);

    let native_metal = resolve_anvil_execution_route(true, "macos", false, false);
    assert!(!native_metal.is_wasm_fallback);
    assert_eq!(native_metal.selected_backend, HardwareBackendKind::Metal);

    let wasm_fb = resolve_anvil_execution_route(false, "wasm", false, true);
    assert!(wasm_fb.is_wasm_fallback);
    assert_eq!(wasm_fb.selected_backend, HardwareBackendKind::WasmWebGpu);
}

#[test]
fn virtual_entity_and_virtual_property_live_evaluators_with_vibe_and_qudt() {
    // Banker's rounding tie-to-even checks (GATE-S3)
    assert_eq!(div_round_bankers(5, 2).unwrap(), 2);
    assert_eq!(div_round_bankers(7, 2).unwrap(), 4);
    assert_eq!(div_round_bankers(-5, 2).unwrap(), -2);
    assert!(div_round_bankers(10, 0).is_err());

    let mut manifold = ThoughtwareGalaxyManifold::homelessness_civics_preset();
    assert!(!manifold.virtual_entities.is_empty());
    assert!(manifold.virtual_entities[0].evaluated_count >= 2);
    assert!(manifold.virtual_entities[0].requires_human_review);

    // Real Vibe VM cell VirtualProperty
    let vibe_vp = manifold.virtual_properties.iter().find(|p| p.evaluator == VirtualPropertyEvaluator::VibeReactiveCell).unwrap();
    assert!(vibe_vp.evaluated_value_display.contains("96"), "got {}", vibe_vp.evaluated_value_display);

    // QUDT integer banker's rounding conversion (28.00 m2 -> 301.39 ft2)
    let qudt_vp = manifold.virtual_properties.iter().find(|p| p.evaluator == VirtualPropertyEvaluator::QudtUnitConversion).unwrap();
    assert_eq!(qudt_vp.evaluated_numeric_minor, Some(30_139));

    // Add 10D similarity + N3 entailment virtual properties
    manifold.add_virtual_property("10D Affinity", VirtualPropertyEvaluator::Tensor10DSimilarity, "sim");
    manifold.add_virtual_property("N3 Tension Guard", VirtualPropertyEvaluator::N3LogicEntailment, "n3");
    assert!(manifold.virtual_properties.last().unwrap().emits_paraconsistent_0x30);
    manifold.add_virtual_entity("Trauma Safe Intake Cohort", "housing", Some("quiet_room"));
    assert_eq!(manifold.virtual_entities.len(), 2);
}

#[test]
fn unrecorded_utf_lexicon_bidi_harfbuzz_custodianship_collision_and_gazetteer() {
    // Multi-script UTF-8/UTF-16 & UAX #9 BiDi classification
    let ar = analyze_utf_and_bidi("ملاذ آمن");
    assert_eq!(ar.detected_bidi, BidiDirection::Rtl);
    assert_eq!(ar.detected_script, ScriptFamily::Arabic);
    assert!(ar.utf16_roundtrip_verified);

    let he = analyze_utf_and_bidi("מקלט בטוח");
    assert_eq!(he.detected_bidi, BidiDirection::Rtl);
    assert_eq!(he.detected_script, ScriptFamily::Hebrew);

    let mixed = analyze_utf_and_bidi("Sanctuary ملاذ آمن");
    assert_eq!(mixed.detected_bidi, BidiDirection::MixedBidi);
    assert_eq!(mixed.detected_script, ScriptFamily::MultiScript);

    let yol = analyze_utf_and_bidi("yolŋu garma");
    assert_eq!(yol.detected_script, ScriptFamily::IndigenousOrthography);
    assert!(yol.utf16_roundtrip_verified);

    for sample in ["安全庇護所", "आश्रय", "ที่พักพิง", "убежище"] {
        assert!(analyze_utf_and_bidi(sample).utf16_roundtrip_verified);
    }

    // Mint sacred/restricted TK term -> fails closed on public Q-CDN mirror
    let mut lex = UnrecordedLexiconEngine::default();
    let (tok, outcome, digest) = lex.mint_unrecorded_term(
        "TERM-SACRED-01", "ŋärra-country", "yol-AU",
        "https://ns.webcivics.net/lex/yolngu/ngarra", "/ˈŋæra/",
        "Ceremonial law and custodianship assembly",
        "Cannot be equated with statutory legislation; sacred custodianship restricted.",
        "https://ns.webcivics.net/values/Sanctuary", "Sanctuary",
        "M12 32 A20 20 0 1 0 52 32",
        CustodianshipKind::TkSacredOrRestricted, "TK S", "did:qi:elders:quorum", true,
    ).expect("mints valid unrecorded term");
    assert_eq!(outcome, InternOutcome::New);
    assert_ne!(tok, 0);
    assert_eq!(digest.len(), 64);

    let minted = lex.terms.iter().find(|t| t.term_id == "TERM-SACRED-01").unwrap();
    assert!(!minted.custodianship.can_publish_to_public_commons(), "TK S must block public mirror");
    assert!(!minted.custodianship.allow_external_llm_training);
    if let Some(SemanticModality::CeremonialVisual { grapheme, .. }) = minted.modalities.last() {
        assert!(grapheme.to_svg_markup().contains("<svg"));
    } else {
        panic!("expected CeremonialVisual grapheme");
    }

    // Collision-guarded 60-bit interner keeps both distinct strings sharing a 60-bit handle
    let mut interner = LexiconInternerV4::default();
    assert_eq!(interner.intern(0x42, "alpha-term"), InternOutcome::New);
    assert_eq!(interner.intern(0x42, "alpha-term"), InternOutcome::Seen);
    assert_eq!(interner.intern(0x42, "beta-colliding-term"), InternOutcome::Collision);
    assert_eq!(interner.lookup_all(0x42).len(), 2);
    let bin = interner.serialize_q42lex_v4().expect("serializes Q42LEX v4");
    assert_eq!(&bin[0..8], &LEX_MAGIC_V4);
    assert_eq!(u64::from_le_bytes(bin[24..32].try_into().unwrap()), LEX_VERSION_V4);

    // Live Gazetteer + CML recognition
    let rec = lex.recognise_text_and_cml("Community garma and ملاذ آمن uphold thoughtware dignity.");
    assert!(rec.unrecorded_hits.len() >= 3);
    assert!(rec.cml_annotated_markup.contains("<cml:ConceptRef"));
    assert!(rec.generated_n3.contains("lex:token60"));
}

#[test]
fn modality_lab_40_modalities_and_all_solvers_end_to_end() {
    assert_eq!(ALL_MODALITIES.len(), 40);

    // 3-stage ShEx -> N3Logic -> SHACL catches owl:Thing on living & values:Incorporative capture
    let bad = "self:HumanBeing rdfs:subClassOf owl:Thing .\n<urn:doc> values:personReading values:Incorporative .\n{ ?a a self:HumanBeing } => { ?a values:inherentDignity true } .";
    let rep = evaluate_three_stage_shex_n3_shacl(bad);
    assert!(!rep.shacl_passed);
    assert_eq!(rep.owl_thing_living_violations.len(), 1);
    assert!(rep.incorporative_capture_warning);
    assert!(rep.pruned_rdfs_shacl_suggestion.contains("qtop:Entity"));

    // Top-level triad accountability vacuum check
    let vacuum = inspect_top_level_triad(
        AgentTriadKind::ArtificialAgentSoftware,
        GuardianshipRegimeKind::InstrumentalApparatusGuardianship,
        &[], &["BusinessEntity"], false, true,
    );
    assert!(vacuum.accountability_vacuum_flag);
    assert!(!vacuum.valid);
    assert!(!vacuum.dignity_bearer);

    let ok_triad = inspect_top_level_triad(
        AgentTriadKind::NaturalPerson,
        GuardianshipRegimeKind::HumanSupportedAgencyGuardianship,
        &["did:qi:advocate"], &["ClinicalOrWelfareEntity", "jur:AU-VIC"], true, true,
    );
    assert!(ok_triad.valid);
    assert!(ok_triad.dignity_bearer);

    // Hohfeld involutions + Belnap 0x30
    assert_eq!(JuralPosition::Claim.correlative(), JuralPosition::Duty);
    assert_eq!(JuralPosition::Claim.correlative().correlative(), JuralPosition::Claim);
    assert_eq!(JuralPosition::Immunity.opposite(), JuralPosition::Liability);
    assert!(BelnapTruth::from_evidence(true, true).is_paraconsistent_isolated());

    // Dung grounded extension fixed point
    let (acc, def, _) = solve_dung_grounded(&["Specialist", "Refusal", "Appeal"], &[("Specialist", "Refusal")]);
    assert!(acc.contains(&"Specialist") && def.contains(&"Refusal"));

    // Pearl do(...)
    let (mut_edges, reaches) = trace_pearl_do_intervention(&[("Parent", "Policy"), ("Policy", "SafeHousing")], "Policy", "SafeHousing");
    assert!(reaches);
    assert!(!mut_edges.iter().any(|(_, dst)| *dst == "Policy"));

    // LTL
    assert!(evaluate_ltl_slice(LtlOp::Globally, &[], &[true, true, true]).0);
    assert!(!evaluate_ltl_slice(LtlOp::Globally, &[], &[true, false, true]).0);
    assert!(evaluate_ltl_slice(LtlOp::Until, &[true, true, false], &[false, false, true]).0);

    // Sheaf GTOPSHEF cohomology obstruction
    assert_eq!(check_sheaf_cohomology(&[10, 10], &[(0, 1, 1, 1)]), (0, 0));
    assert_eq!(check_sheaf_cohomology(&[10, 12], &[(0, 1, 1, 1)]), (4, 1));

    // QUDT dimensional mismatch + integer conversion
    let m2 = QudtDimension { m: 0, l: 2, t: 0, i: 0, theta: 0 };
    let sec = QudtDimension { m: 0, l: 0, t: 1, i: 0, theta: 0 };
    assert!(check_qudt_dimension_match(m2, sec).is_err());
    assert_eq!(convert_qudt_integer(1000, 3, 2).unwrap(), 1500);
}

#[test]
fn collaborative_review_instrument_package_qecp_pdf_and_gate_s4_nomenclature() {
    let mut state = ThoughtwareGalaxyState::default();
    assert_eq!(state.theme, GalaxyTheme::StarlightGalaxy);
    assert_eq!(state.active_section, GalaxyStudioSection::GalaxyManifold);

    state.advance_review_status(0);
    assert_eq!(state.review_items[0].status, ReviewStatus::Reviewed);
    state.advance_review_status(0);
    assert_eq!(state.review_items[0].status, ReviewStatus::Attested);
    state.advance_review_status(1);
    assert_eq!(state.review_items[1].status, ReviewStatus::ContestedRetained);

    let (pkg, q42) = manufacture_instrument_package("Civics Inquiry Pack", "{ :Inquiry a si:InstrumentPackage } .").unwrap();
    assert!(pkg.collect_not_activate_verified);
    assert!(pkg.holo_badge_10d_uri.contains("HOLO=0x0306"));
    state.compiled_ontologies.push(q42);

    let pdf = export_galaxy_qecp_pdf_brief(
        &state.compiled_ontologies,
        RecipientReportProfile::HumanRightsAndLegalAdvocacy,
        "did:qi:person:timothy-holborn",
        "Timothy Charles Holborn",
    );
    let ver = verify_pdf_dossier_signatures(&pdf.pdf_bytes);
    assert!(ver.valid_pdf_header && ver.master_signature_valid);

    // GATE-S4 strict vocabulary check over emitted outputs
    let banned = [
        ["sover", "eign"].concat(),
        ["non-", "custodial"].concat(),
        ["self-", "stewardship"].concat(),
        ["human-", "stewarded"].concat(),
    ];
    let corpus = format!(
        "{} {} {}",
        state.galaxy.workspace_title,
        ALL_MODALITIES.iter().map(|m| m.everyday_blurb).collect::<Vec<_>>().join(" "),
        state.lexicon.recognise_text_and_cml("thoughtware garma").generated_n3,
    ).to_ascii_lowercase();
    for term in &banned {
        assert!(!corpus.contains(term.as_str()), "banned term leaked: {term}");
    }
}
