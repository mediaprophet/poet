//! Poet HyperCanvas — Standalone Aether UI Workbench (`POET-SPEC-001..023`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.

use aether::prelude::*;

pub mod aether_hospitality_bridge;
pub mod anchor_authoring;
pub mod bodies;
pub mod call_trust_hud;
mod chest;
mod chrome;
mod containers;
pub mod dcc_panels;
pub mod engine;
pub mod epistemic_diagnostics;
pub mod epistemic_diagnostics_view;
pub mod etalon_bridge;
pub mod evidentiary_cold_archiver_qar;
mod gpu_frame;
pub mod hmc_workspace;
pub mod host;
pub mod icons;
pub mod infosphere_studio;
mod inspector;
pub mod instrument_bay;
pub mod investigation_link_analysis;
pub mod kinds;
pub mod lens_hospitality;
pub mod lexicon_bay;
pub mod lexicon_catalog;
pub mod lookdev_presets;
pub mod lookdev_studio;
pub mod lookdev_studio_view;
mod manifolds;
pub mod mindmap_links;
pub mod modular_panel_runtime;
pub mod morphism_studio;
pub mod p64_attestation_flywheel;
pub mod qap_container_v1;
pub mod qap_space_multi_device_wm;
mod radial_menu;
pub mod semantic_instruments;
#[cfg(test)]
mod sota18_tests;
mod stage;
pub mod store;
pub mod story_studio;
mod styles;
pub mod synth_modular_containers;
pub mod telemetry_drawer;
pub mod thoughtware_galaxy;
pub mod toolchain_deck;
mod tools;
pub mod verifiable_pdf_printer;
mod vibe_console;
pub mod wordnet_q42_ontology;
mod workbench;
pub mod xyzd_gizmo;

pub use epistemic_diagnostics::{
    AssistiveDiagnosticsReport, CommonsMaturityTier, DiagnosticFinding, DiagnosticSeverity,
    EpistemicDiagnosticsState, PcPaydownStatus, SourceWhisperRecord, SpectralConservationSample,
};
pub use icons::IconBadge;
pub use infosphere_studio::{InfosphereStudioState, InfosphereStudioView};
pub use kinds::{ContainerKind, ManifoldId, ToolboxId};
pub use lens_hospitality::{
    ActivePresentationLens, AssistiveMicroLensState, HospitalityPolicy, HospitalityProfile,
    LensHospitalityState, PresentationLensSwitcherBar,
};
pub use lookdev_studio::{
    CameraLensParams, DisplayRigTopology, FaunaSensoriumProfile, GradingLutPreset,
    HardwareTierPreview, LookDevState, LookDevTonemapper, MaterialDagParams, Matter64Preset,
};
pub use radial_menu::{RadialActionRing, RadialState};
pub use workbench::PoetWorkbench;
pub use xyzd_gizmo::{GizmoMode, XyzdGizmo};

#[component]
/// Aether `PoetHarness` component.
pub fn PoetHarness() -> Element {
    rsx! { PoetWorkbench {} }
}

#[cfg(test)]
mod poet_overhaul_tests {
    use crate::investigation_link_analysis::{
        InstrumentAuthorRole, InvestigationCaseBoard, InvestigationNodeKind,
        InvestigationRelationKind,
    };
    use crate::kinds::ManifoldId;
    use crate::store::Workbench;
    use crate::verifiable_pdf_printer::{
        generate_verifiable_pdf_dossier, verify_pdf_dossier_signatures, RecipientReportProfile,
    };
    use crate::wordnet_q42_ontology::{
        compile_ontology_to_q42_pack, map_text_to_wordnet_and_ontology_triples,
        search_wordnet_synsets, OntologySourcePreset, WordNetPos,
    };

    #[test]
    fn wordnet_multilingual_lexicon_and_q42_compiler_roundtrip() {
        let adhd_hits = search_wordnet_synsets("ADHD", Some(WordNetPos::Noun));
        assert!(!adhd_hits.is_empty());
        assert_eq!(adhd_hits[0].ili_id, "i112410");
        assert!(adhd_hits[0]
            .mapped_ontology_iris
            .contains(&"http://purl.obolibrary.org/obo/DOID_1094".to_string()));

        // Multilingual lookup (French TDAH / TSPT)
        let fr_hits = search_wordnet_synsets("TDAH", None);
        assert_eq!(fr_hits.len(), 1);
        assert_eq!(fr_hits[0].synset_id, "wn31:114391926-n");

        // Natural-language text to WordNet + N3 + SHACL mapping
        let report = map_text_to_wordnet_and_ontology_triples(
            "Psychologist ADHD and PTSD attestation establishes duty of inquiry and housing sanctuary to protect human dignity.",
        );
        assert!(report.matched_synsets.len() >= 4);
        assert!(report
            .generated_turtle_n3
            .contains("qualia:LexicalGrounding"));
        assert!(report.generated_shacl_shapes.contains("sh:NodeShape"));

        // Compile all 8 ontology presets into binary Q42\0 v4 containers
        for preset in OntologySourcePreset::ALL {
            let compiled = compile_ontology_to_q42_pack(
                preset.slug(),
                preset.title(),
                preset.default_turtle_source(),
                true,
            )
            .expect("preset compiles into valid .q42");
            assert_eq!(&compiled.binary_payload_bytes[0..4], b"Q42\0");
            assert_eq!(compiled.format_version, 4);
            assert!(compiled.nquin48_triple_count >= 2);
            assert!(compiled.prolog_sentinel_42mib_ok);
            assert!(compiled
                .permissive_commons_qcdn_uri
                .as_deref()
                .unwrap_or("")
                .starts_with("qcdn://permissive-commons/ontologies/"));
        }
    }

    #[test]
    fn forensic_investigation_audit_and_workbench_canvas_projection() {
        let mut board = InvestigationCaseBoard::default();
        let audit = board.run_investigation_audit();
        assert_eq!(audit.total_nodes, 5);
        assert_eq!(audit.total_edges, 5);
        assert_eq!(audit.admitted_instrument_count, 2);
        assert_eq!(audit.quarantined_contested_count, 1);
        assert_eq!(audit.contradiction_count, 1);
        assert_eq!(audit.unfulfilled_duty_count, 1);

        // Add a supplemental co-attested GP exhibit
        board.add_node(
            "EXH-GP-06",
            InvestigationNodeKind::SemanticInstrument,
            "GP Clinical Co-Attestation for PTSD Sanctuary Housing",
            InstrumentAuthorRole::CollaborativeCoAttested,
            "did:web:clinic.example.au:gp",
            "2026-10-25T09:00:00Z",
            "qecp://sanctuary/instruments/gp-ptsd-2026.q42",
            "Co-attested GP clinical summary confirming PTSD and ADHD accommodation requirements.",
            Vec::new(),
            320,
            420,
        );
        board.add_edge(
            "EDGE-06",
            "EXH-GP-06",
            "EXH-CLIN-01",
            InvestigationRelationKind::Corroborates,
            "GP summary corroborates psychologist diagnosis.",
            "2026-10-25T09:00:00Z",
        );

        let mut wb = Workbench::new();
        board.project_onto_workbench_canvas(&mut wb, ManifoldId::Rights);
        assert_eq!(wb.active, ManifoldId::Rights);
        let projected_nodes = wb
            .nodes
            .iter()
            .filter(|n| n.id.starts_with("inv-"))
            .count();
        let projected_wires = wb
            .wires
            .iter()
            .filter(|w| w.id.starts_with("inv-wire-"))
            .count();
        assert_eq!(projected_nodes, 6);
        assert_eq!(projected_wires, 6);
    }

    #[test]
    fn verifiable_pdf_dossier_printer_and_qecp_signature_schedule_verification() {
        let board = InvestigationCaseBoard::default();
        let ontologies = vec![
            compile_ontology_to_q42_pack(
                OntologySourcePreset::Bio2RdfClinicalNeuro.slug(),
                OntologySourcePreset::Bio2RdfClinicalNeuro.title(),
                OntologySourcePreset::Bio2RdfClinicalNeuro.default_turtle_source(),
                true,
            )
            .unwrap(),
            compile_ontology_to_q42_pack(
                OntologySourcePreset::UnCrpdHumanRights.slug(),
                OntologySourcePreset::UnCrpdHumanRights.title(),
                OntologySourcePreset::UnCrpdHumanRights.default_turtle_source(),
                true,
            )
            .unwrap(),
        ];

        for profile in RecipientReportProfile::ALL {
            let pdf = generate_verifiable_pdf_dossier(
                &board,
                &ontologies,
                profile,
                "did:q42:person:timothy-holborn",
                "Timothy Charles Holborn (Natural Person Principal)",
            );
            assert!(pdf.pdf_bytes.starts_with(b"%PDF-1.7"));
            assert_eq!(pdf.page_count, 2);
            assert_eq!(pdf.exhibit_signatures.len(), 5);
            assert_eq!(pdf.compiled_q42_digests.len(), 2);

            let verification = verify_pdf_dossier_signatures(&pdf.pdf_bytes);
            assert!(verification.valid_pdf_header);
            assert!(verification.qecp_envelope_present);
            assert!(verification.master_signature_valid);
            assert_eq!(verification.verified_exhibit_count, 5);
            assert_eq!(verification.verified_q42_ontology_count, 2);
        }
    }

    #[test]
    fn qap_space_window_manager_and_multi_device_tv_tablet_hid_mesh() {
        use crate::qap_space_multi_device_wm::{
            DisplayTransportKind, QapSpaceKind, QapSpaceMultiDeviceManager, WindowLayoutMode,
        };

        let mut wm = QapSpaceMultiDeviceManager::default();
        let mut wb = Workbench::new();
        assert_eq!(wm.active_qap_space, QapSpaceKind::PersonalSanctuary);
        assert!(!wm.active_qap_space.allows_public_qcdn_export());
        assert_eq!(wm.displays.len(), 5);
        assert_eq!(wm.devices.len(), 5);

        // Switch Qap Space to WellFair Casework, then Permissive Commons
        wm.switch_qap_space(QapSpaceKind::WellFairCasework);
        assert!(!wm.active_qap_space.allows_public_qcdn_export());
        wm.switch_qap_space(QapSpaceKind::PermissiveCommonsStudio);
        assert!(wm.active_qap_space.allows_public_qcdn_export());

        // Apply Preset 1: Stream Content to TV + Laptop Tools & HID Input
        wm.apply_multi_device_preset("laptop-hid-tv-stream", &mut wb);
        assert_eq!(wm.layout_mode, WindowLayoutMode::MultiDisplayAndDeviceSplit);
        assert!(!wm.container_routes.is_empty());
        assert_eq!(wm.container_routes[0].target_display_id, "DISP-3-TV");
        assert!(wm.container_routes[0].fullscreen_on_target);
        assert!(!wm.hid_forwarding_log.is_empty());

        // Cycle TV connection across Chromecast -> Miracast -> WebRTC -> HbbTV -> Wired HDMI 2.1
        assert_eq!(wm.tv_transport(), DisplayTransportKind::WirelessCastChromecast);
        wm.cycle_tv_transport();
        assert_eq!(wm.tv_transport(), DisplayTransportKind::WirelessCastMiracastAirPlay);
        wm.cycle_tv_transport();
        assert_eq!(wm.tv_transport(), DisplayTransportKind::WebRtcLocalLanQuicStream);
        wm.cycle_tv_transport();
        assert_eq!(wm.tv_transport(), DisplayTransportKind::HbbTvCompanionBridge);
        wm.cycle_tv_transport();
        assert_eq!(wm.tv_transport(), DisplayTransportKind::HdmiOrDisplayPortWired);

        // Apply Preset 2: Main Monitor + Tablet/Phone Tool Surface
        wm.apply_multi_device_preset("tablet-tools-main-monitor", &mut wb);
        assert_eq!(wm.container_routes[0].target_display_id, "DISP-1-MAIN");

        // Apply Preset 3: Multi-Monitor Span + Window Tiling & Minimize/Restore
        wm.apply_multi_device_preset("triple-monitor-span", &mut wb);
        let first_id = wb.nodes[0].id.clone();
        wm.toggle_minimize_container(&first_id);
        assert!(wm.is_minimized(&first_id));
        wm.toggle_minimize_container(&first_id);
        assert!(!wm.is_minimized(&first_id));

        wm.tile_workbench_containers(&mut wb);
        assert_eq!(wm.layout_mode, WindowLayoutMode::TiledSplitWorkstation);
    }

    #[test]
    fn poet_capability_host_and_live_10d_holo_viewport_plumbing() {
        use crate::engine::{
            dispatch_poet_capability, synthesize_live_etalon_10d_holo_svg_uri,
        };

        let mut committed = 0usize;
        let empty_rec = vibe::Value::Record(std::collections::BTreeMap::new());
        for cap_id in [
            "Document.layout_paragraph",
            "Document.proof_check",
            "Sheet.sum_range",
            "Sheet.eval_formula",
            "Sheet.pivot_analyze",
            "GraphDatabase.lexicon_manifest",
            "GraphDatabase.volume_open",
            "GraphDatabase.sparql",
            "SHACL.extensions",
            "WgslForge.generate",
            "WgslForge.roofline",
            "ClinicalRisk.framingham",
            "ComputationalGeometry.convex_hull_2",
            "EngineeringAnalysis.kinematics",
            "Manifold.axes",
            "Econ.evaluate_peer",
            "Finance.npv",
            "Finance.portfolio_var",
            "commerce_settle",
            "Bookmarks.list",
            "Codecs.matrix",
            "Domain.info",
            "Git.status",
            "Job.list",
            "Net.peer_hash",
            "Social.lww",
            "Vibe.eval",
        ] {
            let res = dispatch_poet_capability(cap_id, &empty_rec, &mut committed)
                .expect("capability succeeds");
            if let vibe::Value::Record(m) = res {
                assert_eq!(m.get("ok"), Some(&vibe::Value::Bool(true)), "cap {cap_id} ok");
            } else {
                panic!("expected Record for {cap_id}");
            }
        }
        assert_eq!(committed, 27);

        let (uri, nodes, edges, faces) =
            synthesize_live_etalon_10d_holo_svg_uri("health", 720, 300, 45.0, 512.0);
        assert!(uri.starts_with("data:image/svg+xml;utf8,"));
        assert!(nodes > 0 && edges > 0 && faces > 0);
    }

    #[test]
    fn synth_modular_container_pcon_and_manifold_pman_file_roundtrip_and_mounting() {
        use crate::qap_space_multi_device_wm::QapSpaceMultiDeviceManager;
        use crate::synth_modular_containers::{
            builtin_industry_container_modules, mount_container_module_onto_workbench,
            mount_manifold_module_onto_workbench, synthesize_industry_manifold_module,
            IndustryDomainProfile, SynthContainerModule, SynthManifoldModule,
        };

        let modules = builtin_industry_container_modules();
        assert_eq!(modules.len(), 6);

        let mut wb = Workbench::new();
        let mut wm = QapSpaceMultiDeviceManager::default();

        for module in &modules {
            let vibe_src = module.to_pcon_vibe().expect("serializes to .pcon.vibe");
            let loaded = SynthContainerModule::from_pcon_vibe(&vibe_src)
                .expect("parses and evaluates from .pcon.vibe via vibe engine");
            assert_eq!(loaded.module_id, module.module_id);
            assert_eq!(loaded.content_digest_hex, module.content_digest_hex);
            assert!(!loaded.widgets.is_empty());

            let q42_yaml = module.to_q42_yaml();
            assert!(q42_yaml.contains("\"@context\":"));
            assert!(q42_yaml.contains("L6: \"L6QuantumPhysics\""));

            let node_id =
                mount_container_module_onto_workbench(&loaded, &mut wb, &mut wm, 40.0, 40.0);
            assert!(wb.node(&node_id).is_some());
            assert_eq!(
                wm.route_for_container(&node_id)
                    .map(|r| r.target_display_id.as_str()),
                Some(loaded.preferred_display_id.as_str())
            );
        }

        // Test full .pman.vibe manifold file roundtrip and mounting
        for ind in [
            IndustryDomainProfile::SoundAndSpatialAudio,
            IndustryDomainProfile::FilmAndMotionPicture,
            IndustryDomainProfile::ColourGradingAndLookDev,
            IndustryDomainProfile::MedicalAndClinical,
            IndustryDomainProfile::EngineeringAndCadCae,
            IndustryDomainProfile::LegalAndHumanRights,
        ] {
            let pman = synthesize_industry_manifold_module(ind);
            let pman_vibe = pman.to_pman_vibe().expect("serializes to .pman.vibe");
            let loaded_pman = SynthManifoldModule::from_pman_vibe(&pman_vibe)
                .expect("parses and evaluates from .pman.vibe via vibe engine");
            assert_eq!(loaded_pman.containers.len(), 2);
            assert_eq!(loaded_pman.wires.len(), 1);
            mount_manifold_module_onto_workbench(&loaded_pman, &mut wb, &mut wm);
            assert_eq!(wb.active, ind.default_manifold());
        }
    }

    #[test]
    fn poet_qap_container_v1_seals_and_zero_copy_loads_modular_pcon_and_pman_vibe() {
        use crate::qap_container_v1::{
            build_canonical_poet_qap_container, compute_entry_digest32, hex_encode,
            poet_identity_qecp_keypair, QapContainerReader, QAP_ENTRY_ALIGN, QAP_MAGIC,
        };

        // Verify real FIPS 180-4 SHA-256 vector ("abc")
        assert_eq!(
            hex_encode(&compute_entry_digest32(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let qap_yaml = include_str!("../../../qap.q42.yaml");
        assert!(
            !qap_yaml.contains("ed25519_ml_dsa_87_qap_poet_0_0_41_sig"),
            "placeholder signature must not remain in poet/qap.q42.yaml"
        );

        let bytes = build_canonical_poet_qap_container().expect("builds poet.qap container");
        assert_eq!(&bytes[0..4], &QAP_MAGIC);
        assert_eq!(bytes.len() % QAP_ENTRY_ALIGN, 0);

        let reader = QapContainerReader::parse(&bytes).expect("parses poet.qap");
        assert_eq!(reader.entries.len(), 7);
        for e in &reader.entries {
            assert_eq!(e.offset as usize % QAP_ENTRY_ALIGN, 0);
        }

        let author_kp = poet_identity_qecp_keypair("did:webizen:person:timothy-holborn").unwrap();
        assert!(reader.verify_qecp_signature(Some(author_kp.public_key())).is_ok());
        let wrong_kp = poet_identity_qecp_keypair("did:webizen:person:other-principal").unwrap();
        assert!(reader.verify_qecp_signature(Some(wrong_kp.public_key())).is_err());

        let mut tampered = bytes.clone();
        tampered[68] ^= 0xFF;
        assert!(QapContainerReader::parse(&tampered).is_err());

        // Zero-copy load .pcon.vibe modular container directly from the .qap byte slice
        let pcon = reader
            .load_pcon_vibe_module("vibe/containers/pcon_sound_spatial_hrtf.pcon.vibe")
            .expect("zero-copy loads and evaluates .pcon.vibe from .qap");
        assert_eq!(pcon.module_id, "pcon-sound-spatial-hrtf-01");

        // Zero-copy load .pman.vibe industry manifold directly from the .qap byte slice
        let pman = reader
            .load_pman_vibe_module("vibe/manifolds/pman_film_mastering.pman.vibe")
            .expect("zero-copy loads and evaluates .pman.vibe from .qap");
        assert_eq!(pman.containers.len(), 2);

        // Zero-copy verify embedded WordNet .q42 volume inside the .qap
        let q42_slice = reader
            .entry_slice("ontologies/wordnet31_omw_lexicon.q42")
            .expect("embedded .q42 slice");
        assert_eq!(&q42_slice[0..4], b"Q42\0");
    }

    #[test]
    fn poet_evidentiary_cold_archiver_qar_preserves_historical_pcon_and_pdf_versions() {
        use crate::evidentiary_cold_archiver_qar::{
            PreservedEvidentiaryTimestamps, QarContainerReader, QarEvidentiaryArchiver,
            QAR_ENTRY_ALIGN, QAR_MAGIC,
        };

        let mut archiver = QarEvidentiaryArchiver::new(
            "qar://cold-vault/poet-forensic-archive-2026.qar",
            "did:q42:person:timothy-holborn",
        );

        let v1_pcon = b"// Historical v0.0.40 .pcon.vibe modular container payload".to_vec();
        let v2_pcon = b"// Updated v0.0.41 .pcon.vibe modular container payload";

        let stub = archiver
            .supersede_and_archive_to_cold_storage(
                "poet:pcon:sound-spatial-hrtf",
                "pcon_sound_spatial_hrtf_v0.0.40.pcon.vibe",
                "vibe_container",
                "0.0.40",
                v1_pcon.clone(),
                v2_pcon,
                PreservedEvidentiaryTimestamps {
                    original_created_at_unix: 1_760_000_000,
                    original_modified_at_unix: 1_760_100_000,
                    sanctuary_ingested_at_unix: 1_760_100_500,
                    archived_superseded_at_unix: 1_763_960_000,
                },
                "did:q42:person:timothy-holborn",
                "Superseded by v0.0.41 spatial HRTF container; v0.0.40 archived in cold .qar",
            )
            .expect("archives v0.0.40 pcon");

        let qar_bytes = archiver
            .seal_cold_qar_container()
            .expect("seals poet .qar archive");
        assert_eq!(&qar_bytes[0..4], &QAR_MAGIC);
        assert_eq!(qar_bytes.len() % QAR_ENTRY_ALIGN, 0);
        assert_eq!(archiver.runtime_payload_bytes_freed, v1_pcon.len() as u64);

        let reader = QarContainerReader::parse(&qar_bytes).expect("verifies poet .qar");
        let cert = reader
            .recall_historical_version(&stub.archive_entry_id)
            .expect("recalls v0.0.40 pcon");
        assert_eq!(cert.recalled_payload_bytes, v1_pcon);
        assert!(cert.payload_digest_verified && cert.cumulative_chain_verified);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn morphism_catalog_1300_and_hmc_edit_roundtrip() {
        use crate::hmc_workspace::{HmcEntryMode, HmcWorkingCopy};
        use crate::morphism_studio::{
            invoke_morphism_json, list_morphism_categories, morphism_catalog_stats,
            search_morphisms,
        };

        let (m_count, c_count, q_count) = morphism_catalog_stats();
        assert_eq!(m_count, 1300, "all 1,300 canonical morphisms must be exposed");
        assert_eq!(c_count, 84, "all 84 morphism categories must be exposed");
        assert_eq!(q_count, 3900, "all 3,900 NQuin48 ontology triples must be exposed");

        let cats = list_morphism_categories();
        assert_eq!(cats.len(), 84);
        let hits = search_morphisms(Some("locus"), "construct", 10);
        assert!(hits.iter().any(|m| m.id == "hypermedia.locus.construct"));

        // Live AssetHost invocation via Poet's morphism runner
        let out = invoke_morphism_json(
            "hypermedia.locus.construct",
            r#"{"shape":"circle","radius":12.0,"segments":16}"#,
        );
        assert!(out.ok, "locus.construct failed: {:?}", out.diagnostic);
        assert_eq!(out.canonical_id, "hypermedia.locus.construct");

        // HMC container pack -> parse -> verify -> edit -> repack roundtrip
        let mut copy = HmcWorkingCopy::sample();
        copy.upsert_binary_entry("assets/model.10d", "10d", b"10D\0stub-payload".to_vec());
        let sealed = copy.to_hmc_bytes().expect("seals .hmc bundle");
        let mut reopened =
            HmcWorkingCopy::from_hmc_bytes(&sealed, Some("test.hmc".into())).expect("opens .hmc");
        assert_eq!(reopened.entries.len(), 4);
        assert!(reopened.entries.iter().all(|e| e.hash_verified));
        assert_eq!(
            reopened
                .entries
                .iter()
                .find(|e| e.key == "vibe/scene.vibe")
                .unwrap()
                .mode(),
            HmcEntryMode::VibeScript
        );
        assert_eq!(
            reopened
                .entries
                .iter()
                .find(|e| e.key == "assets/model.10d")
                .unwrap()
                .mode(),
            HmcEntryMode::Binary10d
        );

        // Edit a file inside the reopened .hmc and repack
        reopened.upsert_text_entry("vibe/scene.vibe", "vibe", "// edited in Poet\n".into());
        let repacked = reopened.to_hmc_bytes().expect("repacks edited .hmc");
        let verified = HmcWorkingCopy::from_hmc_bytes(&repacked, None).expect("re-verifies .hmc");
        assert_eq!(
            verified
                .entries
                .iter()
                .find(|e| e.key == "vibe/scene.vibe")
                .unwrap()
                .text_lossy(),
            "// edited in Poet\n"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn all_20_modular_pcon_panels_valid_and_morphisms_resolve() {
        use crate::modular_panel_runtime::{builtin_modular_panels, ModularPanelSpec};
        use crate::morphism_studio::invoke_morphism_json;

        let panels = builtin_modular_panels();
        assert_eq!(panels.len(), 20, "all 20 modular .pcon.json panels must parse");
        for p in &panels {
            assert!(!p.widgets.is_empty(), "panel {} needs widgets", p.id);
            assert!(!p.actions.is_empty(), "panel {} needs actions", p.id);
            for act in &p.actions {
                assert!(
                    asset_production_vibe::ontology::canonical_morphism_id(&act.morphism).is_some(),
                    "panel '{}' action '{}' references unknown morphism '{}'",
                    p.id,
                    act.label,
                    act.morphism
                );
                let defaults = p.default_values();
                let rendered = ModularPanelSpec::render_args(&act.args, &defaults);
                serde_json::from_str::<serde_json::Value>(&rendered).unwrap_or_else(|e| {
                    panic!(
                        "panel '{}' action '{}' produced invalid JSON '{}': {e}",
                        p.id, act.label, rendered
                    )
                });
            }
        }

        // Verify live execution of the Animation Authoring & Representation modular panel
        let anim = panels
            .iter()
            .find(|p| p.id == "anim-representation-studio")
            .expect("anim-representation-studio panel exists");
        let args = ModularPanelSpec::render_args(&anim.actions[0].args, &anim.default_values());
        let out = invoke_morphism_json(&anim.actions[0].morphism, &args);
        assert!(out.ok, "anim sample_frames failed: {:?}", out.diagnostic);
    }

    #[test]
    fn poet_engine_eval_rejects_undeclared_requires_capabilities_with_e300() {
        use std::future::Future;
        use std::pin::Pin;
        use std::task::{Context, RawWaker, RawWakerVTable, Waker};

        fn block_on_ready<F: Future>(mut fut: F) -> F::Output {
            fn clone_raw(_: *const ()) -> RawWaker {
                RawWaker::new(std::ptr::null(), &VTABLE)
            }
            fn noop(_: *const ()) {}
            static VTABLE: RawWakerVTable = RawWakerVTable::new(clone_raw, noop, noop, noop);
            let waker = unsafe { Waker::from_raw(clone_raw(std::ptr::null())) };
            let mut cx = Context::from_waker(&waker);
            // SAFETY: fut is stack-pinned and never moved before drop.
            let mut pinned = unsafe { Pin::new_unchecked(&mut fut) };
            match pinned.as_mut().poll(&mut cx) {
                std::task::Poll::Ready(out) => out,
                std::task::Poll::Pending => panic!("engine::eval is synchronous inside async fn"),
            }
        }

        // 1. Missing requires [...] completely -> rejected fail-closed with E300
        let missing_req = r#"
effect fn run() {
    return capability.invoke("ClinicalRisk.framingham", { age: 52 });
}
"#;
        let res_missing = block_on_ready(crate::engine::eval(
            missing_req.to_string(),
            false,
            Some("run".into()),
        ))
        .unwrap();
        assert!(!res_missing.ok);
        assert!(
            res_missing
                .diagnostic
                .as_deref()
                .unwrap_or("")
                .contains("E300"),
            "expected E300 diagnostic, got {:?}",
            res_missing.diagnostic
        );

        // 2. Partial requires [ capability("capability.invoke") ]; omitting target capability -> E300
        let partial_req = r#"requires [ capability("capability.invoke") ];
effect fn run() {
    return capability.invoke("WgslForge.generate", { kernel: "affine-f32" });
}
"#;
        let res_partial = block_on_ready(crate::engine::eval(
            partial_req.to_string(),
            false,
            Some("run".into()),
        ))
        .unwrap();
        assert!(!res_partial.ok);
        assert!(
            res_partial
                .diagnostic
                .as_deref()
                .unwrap_or("")
                .contains("E300"),
            "expected E300 diagnostic, got {:?}",
            res_partial.diagnostic
        );

        // 3. Explicit full requires [...] declaration succeeds cleanly
        let valid_req = r#"requires [ capability("capability.invoke"), capability("WgslForge.generate") ];
effect fn run() {
    return capability.invoke("WgslForge.generate", { kernel: "affine-f32" });
}
"#;
        let res_ok = block_on_ready(crate::engine::eval(
            valid_req.to_string(),
            false,
            Some("run".into()),
        ))
        .unwrap();
        assert!(res_ok.ok, "valid requires should succeed: {:?}", res_ok.diagnostic);
    }
}
