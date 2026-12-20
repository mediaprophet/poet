//! Unit tests for `WP-SOTA-18` Phase 1 (Standalone Poet Slice):
//! - Zero-rebuild live `LookDevState` mutations & `Matter64Record` inspection
//! - `H0Phone..H6MultiDisplay` tier switching & unbounded `DisplayRigTopology`
//! - `FaunaSensoriumProfile` & `AssistiveCrossSpectrumLens` selection
//! - One-click `SpatialLens` (`AssistiveMicroLens` `10^2 m -> 10^-3 m -> 10^-6 m`), `PageLens`, `MapLens`
//! - `serene-hospitality-default` non-coercive policy invariants
//! - `M0-M3` fail-closed diagnostics (HEX/sRGB, AI self-attestation, blind mesh, `.m64` ranges, `rho+tau+alpha==1`)
//! - `Source Whisper` (`oa:Annotation` -> `.q42`) & `PC-PAYDOWN-1.0` recoupment / discharged status
//! - Nomenclature hygiene across `crates/poet-aether-ui/src/`
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use crate::epistemic_diagnostics::{
    evaluate_assistive_diagnostics, CommonsMaturityTier, DiagnosticSeverity,
    EpistemicDiagnosticsState, PcPaydownStatus, SpectralConservationSample,
};
use crate::kinds::{ContainerKind, DimMode};
use crate::lens_hospitality::{
    ActivePresentationLens, AssistiveMicroLensState, HospitalityProfile, LensHospitalityState,
};
use crate::lookdev_studio::{
    DisplayRigTopology, FaunaSensoriumProfile, GradingLutPreset, HardwareTierPreview,
    LookDevState, LookDevTonemapper, Matter64Preset,
};
use crate::store::Workbench;
use etalon_render::output_adaptation::OutputTonemapCurve;
use etalon_render::spectral::Matter64Record;

#[test]
fn live_lookdev_state_updates_all_controls_with_zero_rebuilds() {
    let mut ld = LookDevState::default();
    assert_eq!(ld.live_revision, 0);
    assert!(!ld.rebuild_required);
    assert!(ld.matter64_valid());

    ld.set_sun_azimuth(405.0);
    assert!((ld.sun_azimuth_deg - 45.0).abs() < 1e-9);
    ld.set_sun_elevation(62.5);
    assert!((ld.sun_elevation_deg - 62.5).abs() < 1e-9);
    ld.set_sky_turbidity(4.5);
    assert!((ld.sky_turbidity - 4.5).abs() < 1e-9);

    ld.set_exposure_ev(1.0);
    assert!((ld.linear_exposure_scale() - 2.0).abs() < 1e-4);
    ld.set_tonemapper(LookDevTonemapper::Aces);
    assert_eq!(ld.tonemapper.to_etalon_curve(), OutputTonemapCurve::AcesFilmic);
    ld.set_tonemapper(LookDevTonemapper::Neutral);
    assert_eq!(ld.tonemapper.to_etalon_curve(), OutputTonemapCurve::PbrNeutral);
    ld.set_tonemapper(LookDevTonemapper::AgxPunchy);
    assert_eq!(ld.tonemapper.to_etalon_curve(), OutputTonemapCurve::Agx);

    ld.set_grading_lut(GradingLutPreset::EucalyptusDaylight);
    assert_eq!(ld.grading_lut.id(), "eucalyptus_daylight");

    ld.set_material_dag_sliders(0.35, 0.45, 0.25, 0.15, 2.5);
    assert!((ld.material_dag.roughness - 0.35).abs() < 1e-6);
    assert!((ld.material_dag.clearcoat - 0.45).abs() < 1e-6);
    assert!((ld.material_dag.subsurface_scattering - 0.25).abs() < 1e-6);
    assert!((ld.material_dag.sheen - 0.15).abs() < 1e-6);
    assert!((ld.material_dag.micro_detail_scale - 2.5).abs() < 1e-6);

    ld.apply_matter64_preset(Matter64Preset::CarbonBlackPanel);
    assert!((ld.material_dag.solar_band_absorptance - 0.95).abs() < 1e-6);
    assert!(ld.matter64_valid());

    ld.apply_matter64_preset(Matter64Preset::TitaniumWhitePanel);
    assert!((ld.material_dag.solar_band_absorptance - 0.18).abs() < 1e-6);
    assert!(ld.matter64_valid());

    ld.set_biome_scatter_density(2.25);
    assert!((ld.biome_scatter_density - 2.25).abs() < 1e-6);

    ld.set_camera_lens(50.0, 2.8, 6.0);
    assert!((ld.camera_lens.focal_length_mm - 50.0).abs() < 1e-6);
    assert!(ld.camera_lens.vertical_fov_deg() > 20.0 && ld.camera_lens.vertical_fov_deg() < 35.0);
    assert!(ld.camera_lens.hyperfocal_distance_m() > 10.0);

    assert!(ld.live_revision >= 12);
    assert!(!ld.rebuild_required);

    let json = ld.to_live_uniform_snapshot_json();
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid uniform snapshot json");
    assert_eq!(parsed["rebuild_required"], false);
    assert_eq!(parsed["tonemapper"], "agx_punchy");
    assert_eq!(parsed["grading_lut"], "eucalyptus_daylight");
}

#[test]
fn hardware_tier_emulator_and_unbounded_display_rig_topology() {
    let mut ld = LookDevState::default();
    for tier in HardwareTierPreview::ALL {
        ld.set_hardware_tier(tier);
        assert_eq!(ld.hardware_tier, tier);
        assert!(!ld.rebuild_required);
        assert!(tier.target_meshlet_error_px() <= 4.0);
        assert!(tier.shadow_cascade_count() == 2 || tier.shadow_cascade_count() == 4);
    }

    // Switching to H6MultiDisplay promotes default single monitor to multi-frustum topology
    assert!(ld.display_rig.display_count() >= 3);
    assert!(ld.display_rig.requires_seam_safe_gi());

    ld.set_display_rig(DisplayRigTopology::Wall4x4);
    assert_eq!(ld.display_rig.display_count(), 16);

    ld.set_display_rig(DisplayRigTopology::FullDome);
    assert!(ld.display_rig.requires_seam_safe_gi());

    // Zero hardcoded display cap: arbitrary 12x8 wall (96 frustums) works cleanly
    ld.set_display_rig(DisplayRigTopology::CustomGrid {
        cols: 12,
        rows: 8,
        label: "Civic Planetarium Array".into(),
    });
    assert_eq!(ld.display_rig.display_count(), 96);
    assert!(ld.display_rig.requires_seam_safe_gi());
}

#[test]
fn fauna_sensorium_profiles_and_assistive_cross_spectrum_lens() {
    let mut ld = LookDevState::default();
    for profile in FaunaSensoriumProfile::ALL {
        ld.set_fauna_sensorium(profile);
        assert_eq!(ld.fauna_sensorium, profile);
        assert!(profile.ontology_iri().starts_with("https://ns.civics.au/qualiadb/core#"));
        assert!(!profile.waveband_summary().is_empty());
    }
    assert!(!ld.assistive_cross_spectrum_lens);
    ld.set_assistive_cross_spectrum(true);
    assert!(ld.assistive_cross_spectrum_lens);
    assert!(!ld.rebuild_required);
}

#[test]
fn multi_lens_one_click_switching_micro_uplift_and_serene_hospitality_default() {
    let mut lens = LensHospitalityState::default();
    assert_eq!(lens.hospitality, HospitalityProfile::SereneHospitalityDefault);
    let policy = lens.hospitality.policy();
    assert_eq!(policy.profile_id, "serene-hospitality-default");
    assert!(!policy.dark_pattern_popups_allowed);
    assert!(!policy.nagging_modals_allowed);
    assert!(policy.telemetry_opt_in_only);
    assert!(!policy.auto_open_drawers_on_startup);
    assert!(policy.harding_flash_hz_cap < 3.0);

    let mut wb = Workbench::new();
    let initial_nodes = wb.nodes.len();

    lens.switch_to_spatial();
    lens.sync_workbench(&mut wb);
    assert_eq!(lens.active_lens, ActivePresentationLens::SpatialLens);
    assert_eq!(wb.dim, DimMode::D3);
    assert_eq!(wb.nodes.len(), initial_nodes);

    // Smooth scale uplift 10^2 m -> 10^-3 m -> 10^-6 m
    lens.set_micro_scale_log10(AssistiveMicroLensState::PRESET_LANDSCAPE_LOG10);
    assert!((lens.micro_lens.scale_meters() - 100.0).abs() < 1e-6);
    assert_eq!(lens.micro_lens.meronymy_relation(), "hasStructuralPart");

    lens.set_micro_scale_log10(AssistiveMicroLensState::PRESET_MICRO_ORGANISM_LOG10);
    assert!((lens.micro_lens.scale_meters() - 1e-3).abs() < 1e-9);
    assert!(lens.micro_lens.enabled);
    assert_eq!(lens.micro_lens.meronymy_relation(), "hostsMicroOrganism");

    lens.set_micro_scale_log10(AssistiveMicroLensState::PRESET_CELLULAR_LOG10);
    assert!((lens.micro_lens.scale_meters() - 1e-6).abs() < 1e-12);
    assert_eq!(lens.micro_lens.meronymy_relation(), "hasCellularSample");

    lens.switch_to_page();
    lens.sync_workbench(&mut wb);
    assert_eq!(lens.active_lens, ActivePresentationLens::PageLens);
    assert_eq!(wb.dim, DimMode::D2);

    lens.switch_to_map();
    lens.sync_workbench(&mut wb);
    assert_eq!(lens.active_lens, ActivePresentationLens::MapLens);
    assert_eq!(wb.dim, DimMode::D2);
    assert!(lens.lens_switch_count >= 5);
}

#[test]
fn m0_m3_fail_closed_diagnostics_matter64_ranges_and_spectral_conservation() {
    let m64 = Matter64Preset::EucalyptusBark.record();
    let mut diag = EpistemicDiagnosticsState::default();

    // Baseline M2 passes cleanly
    let ok_report = diag.evaluate(&m64);
    assert!(ok_report.gate_passed);
    assert_eq!(ok_report.effective_tier, CommonsMaturityTier::M2PhysicsCoupled);
    assert!(ok_report.spectral_conservation_valid);
    assert_eq!(ok_report.m64_range_helpers.len(), 6);
    assert!(ok_report.m64_range_helpers.iter().all(|r| r.within_range));

    // 1. Legacy HEX/sRGB fallback blocks M2/M3 fail-closed
    diag.uses_legacy_hex_color_fallback = true;
    let hex_report = diag.evaluate(&m64);
    assert!(!hex_report.gate_passed);
    assert_eq!(hex_report.effective_tier, CommonsMaturityTier::M1CohortParameterized);
    assert!(hex_report.findings.iter().any(|f| {
        f.code == "DIAG_HEX_SRGB_FALLBACK" && f.severity == DiagnosticSeverity::FailClosedBlocker
    }));
    diag.uses_legacy_hex_color_fallback = false;

    // 2. Probabilistic AI self-attestation blocks M3 fail-closed
    diag.claimed_tier = CommonsMaturityTier::M3SpecialistAttested;
    diag.attested_solely_by_probabilistic_agent = true;
    let ai_report = diag.evaluate(&m64);
    assert!(!ai_report.gate_passed);
    assert_eq!(ai_report.effective_tier, CommonsMaturityTier::M1CohortParameterized);
    assert!(ai_report.findings.iter().any(|f| {
        f.code == "DIAG_PROBABILISTIC_SELF_ATTESTATION"
            && f.severity == DiagnosticSeverity::FailClosedBlocker
    }));
    diag.attested_solely_by_probabilistic_agent = false;

    // 3. Blind mesh (missing .m64 / .emf coupling) blocks M2/M3 fail-closed
    diag.has_matter64_and_emf_coupling = false;
    let blind_report = diag.evaluate(&m64);
    assert!(!blind_report.gate_passed);
    assert!(blind_report.findings.iter().any(|f| {
        f.code == "DIAG_BLIND_MESH_UNCOUPLED" && f.severity == DiagnosticSeverity::FailClosedBlocker
    }));
    diag.has_matter64_and_emf_coupling = true;

    // 4. Spectral conservation violation (rho + tau + alpha != 1) fails closed
    diag.spectral_sample = SpectralConservationSample {
        rho: 0.60,
        tau: 0.20,
        alpha: 0.35,
    };
    let energy_report = diag.evaluate(&m64);
    assert!(!energy_report.gate_passed);
    assert!(!energy_report.spectral_conservation_valid);
    assert!(energy_report.findings.iter().any(|f| {
        f.code == "DIAG_SPECTRAL_CONSERVATION" && f.severity == DiagnosticSeverity::FailClosedBlocker
    }));
    diag.spectral_sample = SpectralConservationSample::default();

    // 5. Invalid Matter64Record fails closed
    let mut bad_m64 = Matter64Record::default();
    bad_m64.mass_density = -5.0;
    let bad_m64_report = evaluate_assistive_diagnostics(&diag, &bad_m64);
    assert!(!bad_m64_report.gate_passed);
    assert!(bad_m64_report
        .findings
        .iter()
        .any(|f| f.code == "DIAG_MATTER64_INVALID"));
}

#[test]
fn source_whisper_provenance_and_pc_paydown_discharged_lifecycle() {
    let mut diag = EpistemicDiagnosticsState::default();
    assert!(!diag.source_whisper_open, "serene-hospitality-default keeps drawer closed initially");
    diag.toggle_source_whisper();
    assert!(diag.source_whisper_open);

    assert!(diag.source_whisper.annotation_uri.starts_with("urn:oa:annotation:"));
    assert!(diag.source_whisper.q42_did_anchor.starts_with("did:q42:"));
    assert!(diag.source_whisper.prov_was_attributed_to.starts_with("did:q42:"));

    let mut pd = PcPaydownStatus::default();
    assert_eq!(pd.licence_id, "PC-PAYDOWN-1.0");
    assert!(pd.free_for_natural_persons);
    assert!(pd.perpetual_fees_prohibited);
    assert_eq!(pd.recoupment_cap_cents(), 180_000);
    assert!(!pd.is_discharged());
    assert!(pd.status_label().contains("Free for Natural Persons"));

    pd.accumulated_pool_cents = 180_000;
    assert!(pd.is_discharged());
    assert!(pd.status_label().contains("$0 PermissiveCommons"));
}

#[test]
fn nomenclature_hygiene_zero_legacy_3d_or_forbidden_terms_in_poet_ui() {
    assert!(!ContainerKind::SceneOutliner.title().contains(concat!("3D ", "Scene")));
    assert!(!ContainerKind::Mesh3d.title().contains("3D "));

    let forbidden = [
        concat!("3d ", "scene"),
        concat!("3d ", "asset"),
        concat!("3d ", "view"),
        concat!("sovere", "ign"),
    ];

    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_dir];
    let mut checked_files = 0usize;
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read poet-aether-ui/src") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                checked_files += 1;
                let text = std::fs::read_to_string(&path).expect("read rs file");
                let lower = text.to_ascii_lowercase();
                for term in forbidden {
                    assert!(
                        !lower.contains(term),
                        "Forbidden legacy term `{term}` found in {}",
                        path.display()
                    );
                }
            }
        }
    }
    assert!(checked_files >= 40, "expected to audit all poet-aether-ui Rust files");
}

#[test]
fn matter64_preset_switch_syncs_solar_absorptance_and_lwir_emissivity_into_diagnostics() {
    let mut ld = LookDevState::default();
    let diag = EpistemicDiagnosticsState::default();

    ld.apply_matter64_preset(Matter64Preset::CarbonBlackPanel);
    let black_report = diag.evaluate_with_material_dag(&ld.material_dag);
    assert!(black_report.gate_passed);
    let black_alpha = black_report
        .m64_range_helpers
        .iter()
        .find(|r| r.symbol == "alpha_solar")
        .expect("alpha_solar row")
        .current_value;
    let black_eps = black_report
        .m64_range_helpers
        .iter()
        .find(|r| r.symbol == "eps_lwir")
        .expect("eps_lwir row")
        .current_value;
    assert!((black_alpha - 0.95).abs() < 1e-6);
    assert!((black_eps - 0.95).abs() < 1e-6);

    ld.apply_matter64_preset(Matter64Preset::TitaniumWhitePanel);
    let white_report = diag.evaluate_with_material_dag(&ld.material_dag);
    assert!(white_report.gate_passed);
    let white_alpha = white_report
        .m64_range_helpers
        .iter()
        .find(|r| r.symbol == "alpha_solar")
        .expect("alpha_solar row")
        .current_value;
    let white_eps = white_report
        .m64_range_helpers
        .iter()
        .find(|r| r.symbol == "eps_lwir")
        .expect("eps_lwir row")
        .current_value;
    assert!((white_alpha - 0.18).abs() < 1e-6);
    assert!((white_eps - 0.93).abs() < 1e-6);
}

#[test]
fn poet_aether_hospitality_bridge_roundtrips_with_zero_divergence() {
    use crate::aether_hospitality_bridge::to_aether_lookdev_revision;
    use aether::hospitality_components::{
        fauna_sensorium_label, format_micro_scale_label, hardware_tier_label,
    };
    use aether::hospitality_lens::{
        CommonsMaturityLevel, FaunaSensoriumTag, HardwareTierPreviewTag, PresentationLensKind,
        validate_maturity_admission,
    };

    for lens in ActivePresentationLens::ALL {
        let aether_lens: PresentationLensKind = lens.to_aether_lens();
        assert_eq!(ActivePresentationLens::from(aether_lens), lens);
        assert_eq!(aether_lens.ontology_iri(), lens.ontology_iri());
        assert_eq!(aether_lens.label(), lens.label());
    }

    for tier in CommonsMaturityTier::ALL {
        let aether_lvl: CommonsMaturityLevel = tier.into();
        assert_eq!(CommonsMaturityTier::from(aether_lvl), tier);
        assert_eq!(aether_lvl.tag(), tier.code());
        assert_eq!(aether_lvl.ontology_iri(), tier.ontology_iri());
    }

    for hw in HardwareTierPreview::ALL {
        let tag: HardwareTierPreviewTag = hw.into();
        assert_eq!(HardwareTierPreview::from(tag), hw);
        assert_eq!(tag.tag(), hw.id());
        assert_eq!(hardware_tier_label(tag), hw.label());
    }

    for sensorium in FaunaSensoriumProfile::ALL {
        let tag: FaunaSensoriumTag = sensorium.into();
        assert_eq!(FaunaSensoriumProfile::from(tag), sensorium);
        assert_eq!(tag.tag(), sensorium.id());
        assert!(!fauna_sensorium_label(tag).is_empty());
    }

    let mut ld = LookDevState::default();
    ld.set_hardware_tier(HardwareTierPreview::H6MultiDisplay);
    ld.set_fauna_sensorium(FaunaSensoriumProfile::PollinatorAvianUv300_400nm);
    ld.set_assistive_cross_spectrum(true);

    let mut lens_state = LensHospitalityState::default();
    lens_state.set_micro_scale_log10(AssistiveMicroLensState::PRESET_MICRO_ORGANISM_LOG10);
    let tokens = lens_state.hospitality.to_aether_tokens();
    assert!(tokens.validate().is_ok());

    let rev = to_aether_lookdev_revision(&ld, &lens_state);
    assert!(!rev.requires_rebuild);
    assert_eq!(rev.revision, ld.live_revision);
    assert_eq!(rev.hardware_tier, HardwareTierPreviewTag::H6MultiDisplay);
    assert_eq!(rev.fauna_sensorium, FaunaSensoriumTag::PollinatorAvianUv300_400nm);
    assert!(rev.assistive_cross_spectrum_overlay);
    assert_eq!(format_micro_scale_label(rev.micro_scale), "1.0 mm");
    assert_eq!(rev.micro_scale.meronymy_relation(), "hostsMicroOrganism");

    let diag = EpistemicDiagnosticsState::default();
    let report = diag.evaluate_with_material_dag(&ld.material_dag);
    let badge = diag.to_aether_maturity_badge(&report);
    assert_eq!(badge.tag, "M2");
    assert_eq!(badge.confidence_pct, 92);
    assert!(validate_maturity_admission(
        badge.level,
        diag.attested_solely_by_probabilistic_agent,
        diag.uses_legacy_hex_color_fallback
    )
    .is_ok());

    let sw_token = diag.to_aether_source_whisper().expect("valid SourceWhisperToken");
    assert!(!sw_token.open);
    assert!(sw_token.validate().is_ok());
    assert!(sw_token.paydown.free_for_natural_persons);
    assert!(sw_token.paydown.perpetual_fees_prohibited);
}

