//! Colab Wave `v3.0` Burst Cost Governor & Fail-Closed `SanctuaryScrubberGate` Modal.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BurstCostGovernorState {
    pub provider_id: String,
    pub total_duration_seconds: f64,
    pub quoted_cost_aud: f64,
    pub quoted_colab_cu: f64,
    pub budget_ceiling_aud: f64,
    pub colab_cu_ceiling: f64,
    pub has_sanctuary_tainted_shots: bool,
}

impl BurstCostGovernorState {
    pub fn quote(
        provider_id: &str,
        total_duration_seconds: f64,
        budget_ceiling_aud: f64,
        colab_cu_ceiling: f64,
        has_sanctuary_tainted_shots: bool,
    ) -> Self {
        let (aud_rate, cu_rate) = match provider_id {
            "local_sanctuary_gpu" => (0.0, 0.0),
            "colab_wave_v3_profile_a1" => (0.045, 0.22),
            "colab_wave_v3_profile_a2" => (0.140, 0.68),
            _ => (0.185, 0.0),
        };
        Self {
            provider_id: provider_id.to_string(),
            total_duration_seconds,
            quoted_cost_aud: (total_duration_seconds * aud_rate * 1000.0).round() / 1000.0,
            quoted_colab_cu: (total_duration_seconds * cu_rate * 1000.0).round() / 1000.0,
            budget_ceiling_aud,
            colab_cu_ceiling,
            has_sanctuary_tainted_shots,
        }
    }

    pub fn is_external_provider(&self) -> bool {
        self.provider_id != "local_sanctuary_gpu"
    }

    pub fn dispatch_permitted(&self) -> bool {
        if self.is_external_provider() && self.has_sanctuary_tainted_shots {
            return false;
        }
        self.quoted_cost_aud <= self.budget_ceiling_aud
            && self.quoted_colab_cu <= self.colab_cu_ceiling
    }
}

#[component]
pub fn BurstCostGovernorModal(state: BurstCostGovernorState) -> Element {
    let permitted = state.dispatch_permitted();
    let gate_msg = if state.is_external_provider() && state.has_sanctuary_tainted_shots {
        "BLOCKED BY SANCTUARY SCRUBBER GATE (Sphere::Selfhood TaintedLocalOnly)"
    } else if !permitted {
        "BLOCKED BY HARD BUDGET CEILING"
    } else {
        "ADMITTED FOR QUARANTINED BURST"
    };

    rsx! {
        section {
            class: "poet-story-burst-governor-modal",
            h3 { "Colab Wave v3.0 & External Burst Cost Governor ({state.provider_id})" }
            p {
                "Quote: ${state.quoted_cost_aud:.3} AUD (cap ${state.budget_ceiling_aud:.2}) | {state.quoted_colab_cu:.3} CU (cap {state.colab_cu_ceiling:.2}) — {gate_msg}"
            }
        }
    }
}
