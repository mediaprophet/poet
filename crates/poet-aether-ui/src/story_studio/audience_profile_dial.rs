//! 5-Axis Audience Adaptation & Duty-of-Care (`OUT-05` `< 3.0 Hz` Harding) Profile Dial.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StudioAudiencePreset {
    EarlyChildhood,
    CitizenExplainer,
    PractitionerTechnician,
    ExecutiveBrief,
    TraumaSafe,
}

impl StudioAudiencePreset {
    pub const fn label(self) -> &'static str {
        match self {
            Self::EarlyChildhood => "Early Childhood",
            Self::CitizenExplainer => "Citizen Explainer",
            Self::PractitionerTechnician => "Practitioner & Technician",
            Self::ExecutiveBrief => "Executive Brief",
            Self::TraumaSafe => "Trauma-Safe & Neurodivergent Comfort",
        }
    }

    pub const fn default_wpm_and_max_flash_hz(self) -> (u16, f32) {
        match self {
            Self::EarlyChildhood => (105, 1.8),
            Self::CitizenExplainer => (140, 2.5),
            Self::PractitionerTechnician => (165, 2.9),
            Self::ExecutiveBrief => (155, 2.5),
            Self::TraumaSafe => (110, 1.5),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudienceProfileDialState {
    pub preset: StudioAudiencePreset,
    pub pacing_wpm: u16,
    pub quantitative_permille: u16,
    pub max_flash_hz: f32,
    pub mandatory_causal_nodes_preserved: bool,
}

impl AudienceProfileDialState {
    pub fn for_preset(preset: StudioAudiencePreset) -> Self {
        let (pacing_wpm, max_flash_hz) = preset.default_wpm_and_max_flash_hz();
        let quantitative_permille = match preset {
            StudioAudiencePreset::EarlyChildhood => 100,
            StudioAudiencePreset::CitizenExplainer => 320,
            StudioAudiencePreset::PractitionerTechnician => 720,
            StudioAudiencePreset::ExecutiveBrief => 500,
            StudioAudiencePreset::TraumaSafe => 240,
        };
        Self {
            preset,
            pacing_wpm,
            quantitative_permille,
            max_flash_hz,
            mandatory_causal_nodes_preserved: true,
        }
    }

    pub fn shacl_proportionality_valid(&self) -> bool {
        self.mandatory_causal_nodes_preserved
            && self.max_flash_hz > 0.0
            && self.max_flash_hz < 3.0
            && (60..=230).contains(&self.pacing_wpm)
            && self.quantitative_permille <= 1000
    }
}

#[component]
pub fn AudienceProfileDialPanel(state: AudienceProfileDialState) -> Element {
    let valid = state.shacl_proportionality_valid();
    rsx! {
        section {
            class: "poet-story-audience-dial",
            h3 { "Audience Adaptation Dial: {state.preset.label()}" }
            p {
                "Pacing: {state.pacing_wpm} WPM | Quantitative Ratio: {state.quantitative_permille}/1000 | OUT-05 Flash Cap: {state.max_flash_hz:.2} Hz | SHACL Valid: {valid}"
            }
        }
    }
}
