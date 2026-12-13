//! Oklab Cross-Shot Continuity, Linear `CIE XYZ -> Rec.2020 -> AgX` Scopes & `gate_story_v3` QC Bay.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorScopesQcBayState {
    pub cross_shot_oklab_delta_e00: f64,
    pub measured_max_flash_hz: f64,
    pub integrated_lufs: f64,
    pub true_peak_dbtp: f64,
    pub working_gamut: String,
    pub mobile_webgl2_max_tu: u8,
    pub luma_waveform_peak_bins: Vec<u32>,
    pub cie_xy_gamut_coverage: f32,
}

impl ColorScopesQcBayState {
    pub fn gate_story_v3_passed(&self) -> bool {
        self.cross_shot_oklab_delta_e00 < 1.2
            && self.measured_max_flash_hz < 3.0
            && (self.integrated_lufs - (-23.0)).abs() <= 1.0
            && self.true_peak_dbtp <= -1.0
            && self.mobile_webgl2_max_tu <= 14
            && (0.0..=1.0).contains(&self.cie_xy_gamut_coverage)
    }
}

#[component]
pub fn ColorScopesQcBayPanel(state: ColorScopesQcBayState) -> Element {
    let passed = state.gate_story_v3_passed();
    let badge = if passed {
        "GATE_STORY_V3 PASSED"
    } else {
        "GATE_STORY_V3 BLOCKED"
    };
    let bins_len = state.luma_waveform_peak_bins.len();

    rsx! {
        section {
            class: "poet-story-color-scopes-qc",
            header {
                h3 { "Color Scopes & Broadcast QC Bay ({state.working_gamut})" }
                span { "{badge}" }
            }
            p {
                "Oklab Cross-Shot DeltaE00: {state.cross_shot_oklab_delta_e00:.2} (< 1.20) | STU-27 Flash: {state.measured_max_flash_hz:.2} Hz (< 3.00 Hz) | EBU R128: {state.integrated_lufs:.1} LUFS / {state.true_peak_dbtp:.1} dBTP | STU-26 Waveform Bins: {bins_len} | CIE xy Coverage: {state.cie_xy_gamut_coverage:.2} | WebGL2 Max TU: {state.mobile_webgl2_max_tu}/14"
            }
        }
    }
}
