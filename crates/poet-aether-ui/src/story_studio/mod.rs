//! Poet Story Studio — Native `Aether` RSX Multi-Scene Storytelling Workbench.
//!
//! Unites all six FRS Volume I & II authoring bays inside Poet:
//! 1. [`dual_script_editor`]: Side-by-side `Fountain` <-> `.vibe` AST editor + `STU-09` 180-deg continuity.
//! 2. [`bible_vault_panel`]: `.q42` Story Bible vault (`QECP` dual-signature living-person consent + `.emf` styles).
//! 3. [`audience_profile_dial`]: 5-axis audience adaptation & `< 3.0 Hz` `OUT-05` Harding duty-of-care dial.
//! 4. [`storyboard_otio_timeline`]: Exact `1 / 705,600,000 s` flick `.otio` NLE & 6-channel Previs AOV timeline.
//! 5. [`color_scopes_qc_bay`]: Oklab continuity, `CIE XYZ -> Rec.2020 -> AgX` scopes & `gate_story_v3` QC bay.
//! 6. [`burst_cost_governor_modal`]: Colab Wave `v3.0` dry-run `$AUD`/`CU` governor & `SanctuaryScrubberGate`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

pub mod audience_profile_dial;
pub mod bible_vault_panel;
pub mod burst_cost_governor_modal;
pub mod color_scopes_qc_bay;
pub mod dual_script_editor;
pub mod storyboard_otio_timeline;

use aether::prelude::*;

pub use audience_profile_dial::{
    AudienceProfileDialPanel, AudienceProfileDialState, StudioAudiencePreset,
};
pub use bible_vault_panel::{
    BibleVaultPanel, BibleVaultPanelState, StudioCharacterCard, StudioStyleEmfCard,
};
pub use burst_cost_governor_modal::{BurstCostGovernorModal, BurstCostGovernorState};
pub use color_scopes_qc_bay::{ColorScopesQcBayPanel, ColorScopesQcBayState};
pub use dual_script_editor::{DualScriptEditorPanel, DualScriptEditorState, StudioSceneBlock};
pub use storyboard_otio_timeline::{
    OtioGreasePencilStroke, STUDIO_FLICKS_PER_SECOND, StoryboardOtioTimelinePanel,
    StoryboardOtioTimelineState, TimelineShotClip,
};

#[component]
pub fn StoryStudioWorkbench() -> Element {
    let script = DualScriptEditorState::from_fountain_and_vibe(
        "EXT. CREEK BANK - DAY\n\nNARRATOR\nRiparian canopy cools the water.\n",
        "",
    );
    let bible = BibleVaultPanelState {
        project_did: "did:q42:story:creek-restoration-0x55".into(),
        characters: vec![StudioCharacterCard {
            character_id: "Actor_001".into(),
            display_name: "Narrator".into(),
            depicts_living_natural_person: true,
            qecp_ed25519_verified: true,
            qecp_ml_dsa_87_verified: true,
            qecp_bundle_fingerprint_hex: Some(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
            ),
            consent_revoked: false,
        }],
        styles_emf: vec![StudioStyleEmfCard {
            style_id: "Style_Riparian_D65".into(),
            emf_profile_uri: "qualia://emf/riparian-canopy.emf".into(),
            key_illuminant_kelvin: 5778,
            schema134_biophysical_valid: true,
            uses_legacy_hex_color_truth: false,
        }],
    };
    let audience = AudienceProfileDialState::for_preset(StudioAudiencePreset::CitizenExplainer);
    let timeline = StoryboardOtioTimelineState {
        fps: 24,
        playhead_flick: 0,
        clips: vec![TimelineShotClip {
            shot_id: "shot_001".into(),
            start_flick: 0,
            duration_flicks: STUDIO_FLICKS_PER_SECOND * 3,
            dirty_cache_hit: true,
            has_grease_pencil_drawover: true,
            grease_pencil_strokes: vec![OtioGreasePencilStroke {
                points_uv: vec![[0.15, 0.25], [0.42, 0.30], [0.68, 0.35]],
                stroke_radius_px: 2.5,
            }],
            sanctuary_tainted_local_only: false,
        }],
    };
    let qc = ColorScopesQcBayState {
        cross_shot_oklab_delta_e00: 0.52,
        measured_max_flash_hz: 1.80,
        integrated_lufs: -23.0,
        true_peak_dbtp: -1.4,
        working_gamut: "CIE1931_XYZ -> Rec.2020 -> AgX (Sink 0 Rgba16Float)".into(),
        mobile_webgl2_max_tu: 14,
        luma_waveform_peak_bins: vec![12, 48, 96, 144, 180, 128, 72, 24],
        cie_xy_gamut_coverage: 0.84,
    };
    let burst = BurstCostGovernorState::quote("colab_wave_v3_profile_a1", 3.0, 10.0, 20.0, false);

    rsx! {
        div {
            class: "poet-story-studio-workbench",
            DualScriptEditorPanel { state: script }
            BibleVaultPanel { state: bible }
            AudienceProfileDialPanel { state: audience }
            StoryboardOtioTimelinePanel { state: timeline }
            ColorScopesQcBayPanel { state: qc }
            BurstCostGovernorModal { state: burst }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_studio_panels_enforce_non_clobbering_sync_qecp_consent_sanctuary_and_qc() {
        let custom_vibe = "// @synth-blocking-begin:scene_01\ncamera.rig({ focal_mm: 85.0, pos_xz: [0.9, -3.1] });\n// @synth-blocking-end\n";
        let fountain = "EXT. CREEK - DAY\n/* synth:camera_xz=0.5,-2.0 */\n\nNARRATOR\nHello.\n\nEXT. RIDGE - DUSK\n/* synth:camera_xz=0.8,-1.5 */\n\nNARRATOR\nSunset.\n";
        let editor = DualScriptEditorState::from_fountain_and_vibe(fountain, custom_vibe);
        assert_eq!(editor.scenes.len(), 2);
        assert!(editor.line_of_action_180_valid);
        assert!(editor.vibe_text.contains("focal_mm: 85.0"));

        // Reverse .vibe -> Fountain propagation preserves dialogue and updates camera_xz
        let rev = DualScriptEditorState::from_vibe_to_fountain(&editor.vibe_text, fountain);
        assert!(
            rev.fountain_text
                .contains("/* synth:camera_xz=0.90,-3.10 */")
        );
        assert!(rev.fountain_text.contains("Hello."));
        assert!(rev.line_of_action_180_valid);

        // Detect 180-deg camera axis jump when camera Z flips sign across actor axis
        let bad_fountain = "EXT. CREEK - DAY\n/* synth:camera_xz=0.5,-2.0 */\n\nEXT. CREEK - DAY\n/* synth:camera_xz=0.5,2.0 */\n";
        let bad_editor = DualScriptEditorState::from_fountain_and_vibe(bad_fountain, "");
        assert!(!bad_editor.line_of_action_180_valid);
        assert_eq!(bad_editor.violating_scene_id.as_deref(), Some("scene_02"));

        // Verify QECP living-person consent, 64-hex fingerprint & .emf truth
        let mut vault = BibleVaultPanelState {
            project_did: "did:q42:story:test".into(),
            characters: vec![StudioCharacterCard {
                character_id: "Actor_001".into(),
                display_name: "Actor".into(),
                depicts_living_natural_person: true,
                qecp_ed25519_verified: true,
                qecp_ml_dsa_87_verified: false,
                qecp_bundle_fingerprint_hex: Some("bad_hex".into()),
                consent_revoked: false,
            }],
            styles_emf: vec![StudioStyleEmfCard {
                style_id: "Style_01".into(),
                emf_profile_uri: "qualia://emf/leaf.emf".into(),
                key_illuminant_kelvin: 5778,
                schema134_biophysical_valid: true,
                uses_legacy_hex_color_truth: false,
            }],
        };
        assert!(!vault.all_records_admitted());
        vault.characters[0].qecp_ml_dsa_87_verified = true;
        assert!(!vault.all_records_admitted());
        vault.characters[0].qecp_bundle_fingerprint_hex =
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".into());
        assert!(vault.all_records_admitted());

        // Verify SanctuaryScrubberGate & hard budget ceiling in BurstCostGovernorState
        let blocked_taint =
            BurstCostGovernorState::quote("colab_wave_v3_profile_a1", 10.0, 50.0, 50.0, true);
        assert!(!blocked_taint.dispatch_permitted());
        let local_taint_ok =
            BurstCostGovernorState::quote("local_sanctuary_gpu", 10.0, 0.0, 0.0, true);
        assert!(local_taint_ok.dispatch_permitted());

        // Verify gate_story_v3 QC Bay & STU-26 scopes
        let mut qc = ColorScopesQcBayState {
            cross_shot_oklab_delta_e00: 0.65,
            measured_max_flash_hz: 2.1,
            integrated_lufs: -23.0,
            true_peak_dbtp: -1.2,
            working_gamut: "Rec.2020".into(),
            mobile_webgl2_max_tu: 14,
            luma_waveform_peak_bins: vec![16, 64, 128, 64],
            cie_xy_gamut_coverage: 0.78,
        };
        assert!(qc.gate_story_v3_passed());
        qc.measured_max_flash_hz = 3.2;
        assert!(!qc.gate_story_v3_passed());
    }
}
