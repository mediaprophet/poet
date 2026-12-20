//! Instant One-Click Multi-Lens Switcher & `serene-hospitality-default` Profile (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.
//! Canonical v1.9 nomenclature: Spatial Lens (with Assistive Micro Lens uplift), Page Lens, Map Lens,
//! Characterized Place, Characterized Form, Engineered Twin, Chronicle, and Weave.

use crate::kinds::{DimMode, ManifoldId};
use crate::store::Workbench;
use aether::prelude::*;
use serde::{Deserialize, Serialize};

/// Canonical v1.9 one-click presentation lenses (`SpatialLens`, `PageLens`, `MapLens`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActivePresentationLens {
    /// Spatial Lens for Characterized Places, Characterized Forms, Engineered Twins & Micro uplift.
    #[default]
    SpatialLens,
    /// Human-centric Knowledge Document & Context Markup Language (CML) reading/authoring lens.
    PageLens,
    /// Spatio-temporal geographic and cartographic lens.
    MapLens,
}

impl ActivePresentationLens {
    pub const ALL: [Self; 3] = [Self::SpatialLens, Self::PageLens, Self::MapLens];

    pub fn id(self) -> &'static str {
        match self {
            Self::SpatialLens => "spatial_lens",
            Self::PageLens => "page_lens",
            Self::MapLens => "map_lens",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SpatialLens => "Spatial Lens",
            Self::PageLens => "Page Lens",
            Self::MapLens => "Map Lens",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SpatialLens => {
                "Characterized Place & Form spatial viewport with smooth Assistive Micro Lens uplift"
            }
            Self::PageLens => {
                "Human-centric Knowledge Document & CML reading/authoring page lens"
            }
            Self::MapLens => {
                "Spatio-temporal geographic, catchment, and cartographic map lens"
            }
        }
    }

    pub fn ontology_iri(self) -> &'static str {
        match self {
            Self::SpatialLens => "https://ns.civics.au/qualiadb/core#SpatialLens",
            Self::PageLens => "https://ns.civics.au/qualiadb/core#PageLens",
            Self::MapLens => "https://ns.civics.au/qualiadb/core#MapLens",
        }
    }
}

/// Smooth logarithmic scale uplift state (`10^2 m -> 10^-3 m -> 10^-6 m`) for `AssistiveMicroLens`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AssistiveMicroLensState {
    pub enabled: bool,
    /// Base-10 log of physical observation scale in metres: `2.0` (`100 m`) down to `-6.0` (`1 um`).
    pub scale_log10_m: f64,
}

impl Default for AssistiveMicroLensState {
    fn default() -> Self {
        Self {
            enabled: false,
            scale_log10_m: 0.0,
        }
    }
}

impl AssistiveMicroLensState {
    pub const MIN_LOG10_M: f64 = -6.0;
    pub const MAX_LOG10_M: f64 = 2.0;

    /// Canonical scale presets covering `10^2 m -> 10^-3 m -> 10^-6 m`.
    pub const PRESET_LANDSCAPE_LOG10: f64 = 2.0;
    pub const PRESET_FORM_LOG10: f64 = 0.0;
    pub const PRESET_MICRO_ORGANISM_LOG10: f64 = -3.0;
    pub const PRESET_CELLULAR_LOG10: f64 = -6.0;

    pub fn set_scale_log10(&mut self, log10_m: f64) {
        self.scale_log10_m = log10_m.clamp(Self::MIN_LOG10_M, Self::MAX_LOG10_M);
        if self.scale_log10_m <= -2.0 {
            self.enabled = true;
        }
    }

    pub fn scale_meters(&self) -> f64 {
        10.0_f64.powf(self.scale_log10_m)
    }

    /// Maps active observation scale to canonical v1.9 `qhmc:OntologicalIndex` meronymy relation.
    pub fn meronymy_relation(&self) -> &'static str {
        if self.scale_log10_m <= -4.5 {
            "hasCellularSample"
        } else if self.scale_log10_m <= -2.0 {
            "hostsMicroOrganism"
        } else {
            "hasStructuralPart"
        }
    }

    pub fn human_scale_label(&self) -> String {
        let m = self.scale_meters();
        if m >= 1.0 {
            format!("{m:.0} m · Place / Form")
        } else if m >= 1e-3 {
            format!("{:.1} mm · Micro / Pollinator", m * 1e3)
        } else {
            format!("{:.1} µm · Cellular Sample", m * 1e6)
        }
    }
}

/// Hospitality profile governing calm, non-coercive defaults (`serene-hospitality-default`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HospitalityProfile {
    #[default]
    SereneHospitalityDefault,
    StudioWorkshopExpanded,
    HighContrastFocus,
}

/// Normative hospitality guardrails enforced by the active `HospitalityProfile`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HospitalityPolicy {
    pub profile_id: &'static str,
    pub dark_pattern_popups_allowed: bool,
    pub nagging_modals_allowed: bool,
    pub telemetry_opt_in_only: bool,
    pub auto_open_drawers_on_startup: bool,
    /// OUT-05 Harding photosensitive flash ceiling (`< 3.0 Hz`).
    pub harding_flash_hz_cap: f32,
}

impl HospitalityProfile {
    pub const ALL: [Self; 3] = [
        Self::SereneHospitalityDefault,
        Self::StudioWorkshopExpanded,
        Self::HighContrastFocus,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::SereneHospitalityDefault => "serene-hospitality-default",
            Self::StudioWorkshopExpanded => "studio-workshop-expanded",
            Self::HighContrastFocus => "high-contrast-focus",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SereneHospitalityDefault => "Serene Hospitality (Default)",
            Self::StudioWorkshopExpanded => "Studio Workshop",
            Self::HighContrastFocus => "High-Contrast Calm",
        }
    }

    pub fn policy(self) -> HospitalityPolicy {
        match self {
            Self::SereneHospitalityDefault => HospitalityPolicy {
                profile_id: "serene-hospitality-default",
                dark_pattern_popups_allowed: false,
                nagging_modals_allowed: false,
                telemetry_opt_in_only: true,
                auto_open_drawers_on_startup: false,
                harding_flash_hz_cap: 2.5,
            },
            Self::StudioWorkshopExpanded => HospitalityPolicy {
                profile_id: "studio-workshop-expanded",
                dark_pattern_popups_allowed: false,
                nagging_modals_allowed: false,
                telemetry_opt_in_only: true,
                auto_open_drawers_on_startup: false,
                harding_flash_hz_cap: 2.5,
            },
            Self::HighContrastFocus => HospitalityPolicy {
                profile_id: "high-contrast-focus",
                dark_pattern_popups_allowed: false,
                nagging_modals_allowed: false,
                telemetry_opt_in_only: true,
                auto_open_drawers_on_startup: false,
                harding_flash_hz_cap: 2.0,
            },
        }
    }
}

/// Combined reactive lens & hospitality state provided to `PoetWorkbench`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LensHospitalityState {
    pub active_lens: ActivePresentationLens,
    pub micro_lens: AssistiveMicroLensState,
    pub hospitality: HospitalityProfile,
    pub lens_switch_count: u64,
}

impl Default for LensHospitalityState {
    fn default() -> Self {
        Self {
            active_lens: ActivePresentationLens::PageLens,
            micro_lens: AssistiveMicroLensState::default(),
            hospitality: HospitalityProfile::SereneHospitalityDefault,
            lens_switch_count: 0,
        }
    }
}

impl LensHospitalityState {
    pub fn switch_lens(&mut self, lens: ActivePresentationLens) {
        self.active_lens = lens;
        self.lens_switch_count = self.lens_switch_count.saturating_add(1);
    }

    pub fn switch_to_spatial(&mut self) {
        self.switch_lens(ActivePresentationLens::SpatialLens);
    }

    pub fn switch_to_page(&mut self) {
        self.switch_lens(ActivePresentationLens::PageLens);
    }

    pub fn switch_to_map(&mut self) {
        self.switch_lens(ActivePresentationLens::MapLens);
    }

    pub fn set_micro_scale_log10(&mut self, log10_m: f64) {
        self.active_lens = ActivePresentationLens::SpatialLens;
        self.micro_lens.set_scale_log10(log10_m);
        self.lens_switch_count = self.lens_switch_count.saturating_add(1);
    }

    pub fn toggle_micro_lens(&mut self) {
        self.micro_lens.enabled = !self.micro_lens.enabled;
        if self.micro_lens.enabled {
            self.active_lens = ActivePresentationLens::SpatialLens;
            if self.micro_lens.scale_log10_m > -2.0 {
                self.micro_lens.scale_log10_m = AssistiveMicroLensState::PRESET_MICRO_ORGANISM_LOG10;
            }
        }
    }

    pub fn set_hospitality(&mut self, profile: HospitalityProfile) {
        self.hospitality = profile;
    }

    /// Synchronizes `Workbench` projection mode smoothly without destroying user containers.
    pub fn sync_workbench(&self, wb: &mut Workbench) {
        match self.active_lens {
            ActivePresentationLens::SpatialLens => {
                wb.dim = DimMode::D3;
                if self.micro_lens.enabled {
                    wb.note(format!(
                        "Spatial Lens · Assistive Micro Lens {} ({})",
                        self.micro_lens.human_scale_label(),
                        self.micro_lens.meronymy_relation()
                    ));
                } else {
                    wb.note("Switched to Spatial Lens (Characterized Place & Form)");
                }
            }
            ActivePresentationLens::PageLens => {
                wb.dim = DimMode::D2;
                wb.note("Switched to Page Lens (Knowledge Document & CML)");
            }
            ActivePresentationLens::MapLens => {
                wb.dim = DimMode::D2;
                if wb.active == ManifoldId::Media {
                    wb.note("Switched to Map Lens (Spatio-Temporal Cartographic View)");
                } else {
                    wb.note("Switched to Map Lens (Spatio-Temporal Catchment & GIS)");
                }
            }
        }
    }
}

#[component]
/// Instant one-click multi-lens switcher & `serene-hospitality-default` control bar widget.
pub fn PresentationLensSwitcherBar(wb: Signal<Workbench>) -> Element {
    let local_lens = use_signal(LensHospitalityState::default);
    let mut lens_state = try_consume_context::<Signal<LensHospitalityState>>().unwrap_or(local_lens);
    let st = lens_state();
    let policy = st.hospitality.policy();

    rsx! {
        div {
            class: "presentation-lens-switcher",
            "data-active-lens": "{st.active_lens.id()}",
            "data-hospitality-profile": "{policy.profile_id}",
            style: "display:inline-flex;align-items:center;gap:4px;padding:2px 6px;border-radius:8px;background:rgba(15,23,42,0.55);border:1px solid rgba(56,189,248,0.22);",

            for lens in ActivePresentationLens::ALL {
                button {
                    key: "{lens.id()}",
                    r#type: "button",
                    title: "{lens.description()}",
                    style: if st.active_lens == lens {
                        "padding:3px 7px;border-radius:5px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid var(--accent-cyan,#38bdf8);background:rgba(56,189,248,0.18);color:#f8fafc;"
                    } else {
                        "padding:3px 7px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid transparent;background:transparent;color:#94a3b8;"
                    },
                    onclick: move |_| {
                        let mut next = lens_state();
                        next.switch_lens(lens);
                        lens_state.set(next);
                        let mut w = wb();
                        next.sync_workbench(&mut w);
                        wb.set(w);
                    },
                    "{lens.label()}"
                }
            }

            if st.active_lens == ActivePresentationLens::SpatialLens {
                div {
                    style: "display:inline-flex;align-items:center;gap:4px;margin-left:4px;padding-left:6px;border-left:1px solid rgba(148,163,184,0.2);",
                    button {
                        r#type: "button",
                        title: "Toggle Assistive Micro Lens scale uplift (10^2 m -> 10^-3 m -> 10^-6 m)",
                        style: if st.micro_lens.enabled {
                            "padding:2px 6px;border-radius:4px;font-size:10px;cursor:pointer;border:1px solid #34d399;background:rgba(16,185,129,0.18);color:#6ee7b7;"
                        } else {
                            "padding:2px 6px;border-radius:4px;font-size:10px;cursor:pointer;border:1px solid rgba(148,163,184,0.25);background:transparent;color:#cbd5e1;"
                        },
                        onclick: move |_| {
                            let mut next = lens_state();
                            next.toggle_micro_lens();
                            lens_state.set(next);
                            let mut w = wb();
                            next.sync_workbench(&mut w);
                            wb.set(w);
                        },
                        "Micro Lens"
                    }
                    input {
                        r#type: "range",
                        min: "-6.0",
                        max: "2.0",
                        step: "0.25",
                        value: "{st.micro_lens.scale_log10_m}",
                        title: "Smooth scale uplift: 10^2 m (Place) -> 10^-3 m (Pollinator) -> 10^-6 m (Cellular)",
                        style: "width:76px;accent-color:#34d399;",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<f64>() {
                                let mut next = lens_state();
                                next.set_micro_scale_log10(v);
                                lens_state.set(next);
                            }
                        }
                    }
                    span { style: "font-size:9px;font-family:var(--font-mono);color:#94a3b8;white-space:nowrap;",
                        "{st.micro_lens.human_scale_label()}"
                    }
                }
            }

            span {
                title: "Calm non-coercive default: zero dark-pattern popups, zero nagging modals, Harding <3Hz safe",
                style: "margin-left:4px;padding:2px 6px;border-radius:999px;font-size:9px;background:rgba(16,185,129,0.12);border:1px solid rgba(16,185,129,0.28);color:#6ee7b7;white-space:nowrap;",
                "{st.hospitality.label()}"
            }
        }
    }
}
