//! Calibrated `.m64` Material Presets, Camera Lens, Fauna Sensorium & Tier Emulator Types (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use etalon_render::spectral::{Matter64Record, DEFAULT_AMBIENT_TEMP_K};
use serde::{Deserialize, Serialize};

/// Curated calibrated `.m64` physical matter presets matching `WP-SOTA-12B` / `WP-SOTA-19`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Matter64Preset {
    #[default]
    EucalyptusBark,
    CarbonBlackPanel,
    TitaniumWhitePanel,
    GraniteBoulder,
    LiquidWater,
}

impl Matter64Preset {
    pub const ALL: [Self; 5] = [
        Self::EucalyptusBark,
        Self::CarbonBlackPanel,
        Self::TitaniumWhitePanel,
        Self::GraniteBoulder,
        Self::LiquidWater,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::EucalyptusBark => "eucalyptus_bark",
            Self::CarbonBlackPanel => "carbon_black_panel",
            Self::TitaniumWhitePanel => "titanium_white_panel",
            Self::GraniteBoulder => "granite_boulder",
            Self::LiquidWater => "liquid_water",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::EucalyptusBark => "Eucalyptus Bark (Characterized Form)",
            Self::CarbonBlackPanel => "Carbon-Black Panel (alpha_solar ~ 0.95)",
            Self::TitaniumWhitePanel => "Titanium-White Panel (alpha_solar ~ 0.18)",
            Self::GraniteBoulder => "Granite Boulder (Cotter Bend)",
            Self::LiquidWater => "Liquid Water (n = 1.333)",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }

    /// Calibrated 64-byte `Matter64Record` with SI constitutive & thermal properties.
    pub fn record(self) -> Matter64Record {
        match self {
            Self::EucalyptusBark => Matter64Record {
                mass_density: 680.0,
                youngs_modulus: 9.5e9,
                shear_modulus: 3.4e9,
                poisson_ratio: 0.36,
                moisture_turgor_ratio: 0.42,
                thermal_capacity: 1_760.0,
                thermal_conductivity: 0.16,
                yield_strength: 4.5e7,
                biochemical_marker_id: 101,
                dielectric_permittivity: 3.1,
                acoustic_velocity_shear: 1_350.0,
                acoustic_velocity_bulk: 3_700.0,
                damping_loss_factor: 0.045,
                porosity: 0.48,
                temperature_k: DEFAULT_AMBIENT_TEMP_K,
                thermal_emissivity_lwir: 0.94,
            },
            Self::CarbonBlackPanel => Matter64Record {
                mass_density: 1_450.0,
                youngs_modulus: 3.2e9,
                shear_modulus: 1.15e9,
                poisson_ratio: 0.35,
                moisture_turgor_ratio: 0.0,
                thermal_capacity: 1_250.0,
                thermal_conductivity: 0.25,
                yield_strength: 6.2e7,
                biochemical_marker_id: 201,
                dielectric_permittivity: 3.8,
                acoustic_velocity_shear: 890.0,
                acoustic_velocity_bulk: 2_100.0,
                damping_loss_factor: 0.03,
                porosity: 0.02,
                temperature_k: DEFAULT_AMBIENT_TEMP_K,
                thermal_emissivity_lwir: 0.95,
            },
            Self::TitaniumWhitePanel => Matter64Record {
                mass_density: 1_520.0,
                youngs_modulus: 3.4e9,
                shear_modulus: 1.22e9,
                poisson_ratio: 0.35,
                moisture_turgor_ratio: 0.0,
                thermal_capacity: 1_210.0,
                thermal_conductivity: 0.28,
                yield_strength: 6.5e7,
                biochemical_marker_id: 202,
                dielectric_permittivity: 4.2,
                acoustic_velocity_shear: 910.0,
                acoustic_velocity_bulk: 2_150.0,
                damping_loss_factor: 0.028,
                porosity: 0.01,
                temperature_k: DEFAULT_AMBIENT_TEMP_K,
                thermal_emissivity_lwir: 0.93,
            },
            Self::GraniteBoulder => Matter64Record {
                mass_density: 2_690.0,
                youngs_modulus: 5.5e10,
                shear_modulus: 2.2e10,
                poisson_ratio: 0.25,
                moisture_turgor_ratio: 0.03,
                thermal_capacity: 790.0,
                thermal_conductivity: 2.85,
                yield_strength: 1.4e8,
                biochemical_marker_id: 301,
                dielectric_permittivity: 5.4,
                acoustic_velocity_shear: 2_860.0,
                acoustic_velocity_bulk: 5_950.0,
                damping_loss_factor: 0.008,
                porosity: 0.015,
                temperature_k: DEFAULT_AMBIENT_TEMP_K,
                thermal_emissivity_lwir: 0.91,
            },
            Self::LiquidWater => Matter64Record {
                mass_density: 998.2,
                youngs_modulus: 0.0,
                shear_modulus: 0.0,
                poisson_ratio: 0.499,
                moisture_turgor_ratio: 1.0,
                thermal_capacity: 4_184.0,
                thermal_conductivity: 0.60,
                yield_strength: 0.0,
                biochemical_marker_id: 401,
                dielectric_permittivity: 80.1,
                acoustic_velocity_shear: 0.0,
                acoustic_velocity_bulk: 1_482.0,
                damping_loss_factor: 0.001,
                porosity: 0.0,
                temperature_k: DEFAULT_AMBIENT_TEMP_K,
                thermal_emissivity_lwir: 0.96,
            },
        }
    }

    /// Reference solar-band absorptance (`0.3-2.5 um`) paired with this `.m64` preset.
    pub fn reference_solar_absorptance(self) -> f32 {
        match self {
            Self::EucalyptusBark => 0.72,
            Self::CarbonBlackPanel => 0.95,
            Self::TitaniumWhitePanel => 0.18,
            Self::GraniteBoulder => 0.64,
            Self::LiquidWater => 0.88,
        }
    }
}

/// Non-anthropocentric observer sensorium profile (`qdb:FaunaSensoriumProfile`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FaunaSensoriumProfile {
    #[default]
    HumanTrichromatic,
    PollinatorAvianUv300_400nm,
    ThermalLwir8_14um,
    StokesPolarization,
    GeomagneticInclination,
}

impl FaunaSensoriumProfile {
    pub const ALL: [Self; 5] = [
        Self::HumanTrichromatic,
        Self::PollinatorAvianUv300_400nm,
        Self::ThermalLwir8_14um,
        Self::StokesPolarization,
        Self::GeomagneticInclination,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::HumanTrichromatic => "human_trichromatic",
            Self::PollinatorAvianUv300_400nm => "pollinator_avian_uv_300_400nm",
            Self::ThermalLwir8_14um => "thermal_lwir_8_14um",
            Self::StokesPolarization => "stokes_polarization",
            Self::GeomagneticInclination => "geomagnetic_inclination",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::HumanTrichromatic => "Human Trichromatic (380-780 nm)",
            Self::PollinatorAvianUv300_400nm => "Pollinator / Avian UV (300-400 nm)",
            Self::ThermalLwir8_14um => "Thermal LWIR (8-14 um)",
            Self::StokesPolarization => "Stokes Polarization (S0-S3)",
            Self::GeomagneticInclination => "Geomagnetic Inclination (Cryptochrome)",
        }
    }

    pub fn waveband_summary(self) -> &'static str {
        match self {
            Self::HumanTrichromatic => "380-780 nm LMS trichromatic cone response",
            Self::PollinatorAvianUv300_400nm => {
                "300-400 nm UV-A floral nectar-guide band + tetrachromatic shift"
            }
            Self::ThermalLwir8_14um => "8.0-14.0 um Kirchhoff/Planck radiative-thermal exitance",
            Self::StokesPolarization => "Linear & circular polarization angle/degree (S0, S1, S2, S3)",
            Self::GeomagneticInclination => {
                "Geomagnetic field inclination vector (uT) & avian compass overlay"
            }
        }
    }

    pub fn ontology_iri(self) -> &'static str {
        match self {
            Self::HumanTrichromatic => "https://ns.civics.au/qualiadb/core#HumanTrichromaticSensorium",
            Self::PollinatorAvianUv300_400nm => {
                "https://ns.civics.au/qualiadb/core#PollinatorAvianUvSensorium"
            }
            Self::ThermalLwir8_14um => "https://ns.civics.au/qualiadb/core#ThermalLwirSensorium",
            Self::StokesPolarization => {
                "https://ns.civics.au/qualiadb/core#StokesPolarizationSensorium"
            }
            Self::GeomagneticInclination => {
                "https://ns.civics.au/qualiadb/core#GeomagneticInclinationSensorium"
            }
        }
    }
}

/// One-click Anvil hardware tier emulator preview (`H0Phone`..`H6MultiDisplay`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HardwareTierPreview {
    H0Phone,
    H1Mobile,
    #[default]
    H3Desktop,
    H5Cinema,
    H6MultiDisplay,
}

impl HardwareTierPreview {
    pub const ALL: [Self; 5] = [
        Self::H0Phone,
        Self::H1Mobile,
        Self::H3Desktop,
        Self::H5Cinema,
        Self::H6MultiDisplay,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::H0Phone => "H0Phone",
            Self::H1Mobile => "H1Mobile",
            Self::H3Desktop => "H3Desktop",
            Self::H5Cinema => "H5Cinema",
            Self::H6MultiDisplay => "H6MultiDisplay",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::H0Phone => "H0 Phone",
            Self::H1Mobile => "H1 Mobile",
            Self::H3Desktop => "H3 Desktop",
            Self::H5Cinema => "H5 Cinema",
            Self::H6MultiDisplay => "H6 Multi-Display",
        }
    }

    /// Emulated Anvil runtime budget (never mutates the immutable `.hmc` Master).
    pub fn budget_summary(self) -> &'static str {
        match self {
            Self::H0Phone => "SVT 512px · Meshlet <=4px · 2 CSM · Baked IBL · Zero Master Mutation",
            Self::H1Mobile => "SVT 1024px · Meshlet <=4px · 2 CSM · IBL + GTAO · Zero Master Mutation",
            Self::H3Desktop => "SVT 4K · Meshlet <=1px · 4 CSM PCSS · DDGI + Hi-Z SSR · Zero Master Mutation",
            Self::H5Cinema => "SVT 16K EXR · Meshlet <=0.5px · 4 CSM + RT Ray-Query Surfel GI · Zero Master Mutation",
            Self::H6MultiDisplay => "SVT 16K EXR · Meshlet <=0.5px · Seam-Safe Multi-Frustum GI · Zero Hardcoded Display Cap",
        }
    }

    pub fn target_meshlet_error_px(self) -> f32 {
        match self {
            Self::H0Phone | Self::H1Mobile => 4.0,
            Self::H3Desktop => 1.0,
            Self::H5Cinema | Self::H6MultiDisplay => 0.5,
        }
    }

    pub fn shadow_cascade_count(self) -> u8 {
        match self {
            Self::H0Phone | Self::H1Mobile => 2,
            Self::H3Desktop | Self::H5Cinema | Self::H6MultiDisplay => 4,
        }
    }
}

/// Strictly topology-agnostic display rig preview (zero hardcoded display caps).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DisplayRigTopology {
    #[default]
    SingleMonitor,
    TripleMonitorDesk,
    Wall4x4,
    FullDome,
    CustomGrid {
        cols: u32,
        rows: u32,
        label: String,
    },
}

impl DisplayRigTopology {
    pub fn label(&self) -> String {
        match self {
            Self::SingleMonitor => "Single Monitor (1x1)".into(),
            Self::TripleMonitorDesk => "Triple Monitor Desk (3x1)".into(),
            Self::Wall4x4 => "Display Wall (4x4 · 16 Frustums)".into(),
            Self::FullDome => "Full Dome (Fisheye 180 deg Multi-Projector)".into(),
            Self::CustomGrid { cols, rows, label } => {
                format!("{label} ({cols}x{rows} · {} Frustums)", self.display_count())
            }
        }
    }

    /// Arbitrary positive display count with zero hardcoded upper limit.
    pub fn display_count(&self) -> u64 {
        match self {
            Self::SingleMonitor => 1,
            Self::TripleMonitorDesk => 3,
            Self::Wall4x4 => 16,
            Self::FullDome => 6,
            Self::CustomGrid { cols, rows, .. } => {
                u64::from((*cols).max(1)).saturating_mul(u64::from((*rows).max(1)))
            }
        }
    }

    pub fn requires_seam_safe_gi(&self) -> bool {
        self.display_count() > 1 || matches!(self, Self::FullDome)
    }
}
