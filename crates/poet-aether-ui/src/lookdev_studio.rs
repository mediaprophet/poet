//! Zero-Rebuild Live Look-Dev Studio Reactive State & Uniform Bridge (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

pub use crate::lookdev_presets::{
    DisplayRigTopology, FaunaSensoriumProfile, HardwareTierPreview, Matter64Preset,
};
use etalon_render::frame_quality::exposure_scale_from_ev;
use etalon_render::output_adaptation::OutputTonemapCurve;
use etalon_render::spectral::Matter64Record;
use serde::{Deserialize, Serialize};

/// Display-referred wide-gamut tonemapping curve selectable live in Poet Look-Dev Studio.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LookDevTonemapper {
    #[default]
    AgxPunchy,
    Aces,
    Neutral,
}

impl LookDevTonemapper {
    pub const ALL: [Self; 3] = [Self::AgxPunchy, Self::Aces, Self::Neutral];

    pub fn id(self) -> &'static str {
        match self {
            Self::AgxPunchy => "agx_punchy",
            Self::Aces => "aces",
            Self::Neutral => "neutral",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AgxPunchy => "AgX Punchy",
            Self::Aces => "ACES Filmic",
            Self::Neutral => "Neutral (Khronos PBR)",
        }
    }

    pub fn to_etalon_curve(self) -> OutputTonemapCurve {
        match self {
            Self::AgxPunchy => OutputTonemapCurve::Agx,
            Self::Aces => OutputTonemapCurve::AcesFilmic,
            Self::Neutral => OutputTonemapCurve::PbrNeutral,
        }
    }
}

/// Selectable 3D color-grading LUT preset for live non-destructive look development.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GradingLutPreset {
    #[default]
    Identity,
    FilmicRec2020,
    EucalyptusDaylight,
    ClinicalReferenceNeutral,
    NocturnalHighContrast,
    Custom(String),
}

impl GradingLutPreset {
    pub const BUILTINS: &'static [(&'static str, &'static str)] = &[
        ("identity", "Identity (Reference Linear)"),
        ("filmic_rec2020", "Filmic Rec.2020 Wide-Gamut"),
        ("eucalyptus_daylight", "Australian Eucalyptus Daylight"),
        ("clinical_reference", "Clinical Reference Neutral"),
        ("nocturnal_hc", "Nocturnal High-Contrast"),
    ];

    pub fn id(&self) -> &str {
        match self {
            Self::Identity => "identity",
            Self::FilmicRec2020 => "filmic_rec2020",
            Self::EucalyptusDaylight => "eucalyptus_daylight",
            Self::ClinicalReferenceNeutral => "clinical_reference",
            Self::NocturnalHighContrast => "nocturnal_hc",
            Self::Custom(uri) => uri.as_str(),
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "identity" => Self::Identity,
            "filmic_rec2020" => Self::FilmicRec2020,
            "eucalyptus_daylight" => Self::EucalyptusDaylight,
            "clinical_reference" => Self::ClinicalReferenceNeutral,
            "nocturnal_hc" => Self::NocturnalHighContrast,
            other => Self::Custom(other.to_string()),
        }
    }
}

/// Interactive Material DAG optical & constitutive parameters updated live without rebuilds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialDagParams {
    pub roughness: f32,
    pub clearcoat: f32,
    pub subsurface_scattering: f32,
    pub sheen: f32,
    pub micro_detail_scale: f32,
    pub solar_band_absorptance: f32,
    pub matter64_preset: Matter64Preset,
    pub matter64: Matter64Record,
}

impl Default for MaterialDagParams {
    fn default() -> Self {
        let preset = Matter64Preset::EucalyptusBark;
        Self {
            roughness: 0.62,
            clearcoat: 0.08,
            subsurface_scattering: 0.18,
            sheen: 0.14,
            micro_detail_scale: 1.0,
            solar_band_absorptance: preset.reference_solar_absorptance(),
            matter64_preset: preset,
            matter64: preset.record(),
        }
    }
}

/// Physical thin-lens camera parameters for live Look-Dev preview.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraLensParams {
    pub focal_length_mm: f32,
    pub aperture_f_stop: f32,
    pub focus_distance_m: f32,
}

impl Default for CameraLensParams {
    fn default() -> Self {
        Self {
            focal_length_mm: 35.0,
            aperture_f_stop: 4.0,
            focus_distance_m: 4.5,
        }
    }
}

impl CameraLensParams {
    /// Full-frame 35mm vertical FOV (24mm sensor height) in degrees.
    pub fn vertical_fov_deg(&self) -> f32 {
        let fl = self.focal_length_mm.clamp(12.0, 200.0);
        2.0 * (12.0_f32 / fl).atan().to_degrees()
    }

    /// Hyperfocal distance in metres assuming a standard 0.03 mm circle of confusion.
    pub fn hyperfocal_distance_m(&self) -> f32 {
        let fl = self.focal_length_mm.clamp(12.0, 200.0);
        let n = self.aperture_f_stop.clamp(1.2, 22.0);
        let coc_mm = 0.03_f32;
        ((fl * fl) / (n * coc_mm) + fl) / 1_000.0
    }
}

/// Zero-rebuild reactive Look-Dev Studio state shared live across Poet viewports.
#[derive(Clone, Debug, PartialEq)]
pub struct LookDevState {
    pub sun_azimuth_deg: f64,
    pub sun_elevation_deg: f64,
    pub sky_turbidity: f64,
    pub exposure_ev: f64,
    pub tonemapper: LookDevTonemapper,
    pub grading_lut: GradingLutPreset,
    pub material_dag: MaterialDagParams,
    pub biome_scatter_density: f32,
    pub camera_lens: CameraLensParams,
    pub fauna_sensorium: FaunaSensoriumProfile,
    pub assistive_cross_spectrum_lens: bool,
    pub hardware_tier: HardwareTierPreview,
    pub display_rig: DisplayRigTopology,
    pub live_revision: u64,
    pub rebuild_required: bool,
}

impl Default for LookDevState {
    fn default() -> Self {
        Self {
            sun_azimuth_deg: 135.0,
            sun_elevation_deg: 38.0,
            sky_turbidity: 2.2,
            exposure_ev: 0.0,
            tonemapper: LookDevTonemapper::AgxPunchy,
            grading_lut: GradingLutPreset::Identity,
            material_dag: MaterialDagParams::default(),
            biome_scatter_density: 1.0,
            camera_lens: CameraLensParams::default(),
            fauna_sensorium: FaunaSensoriumProfile::HumanTrichromatic,
            assistive_cross_spectrum_lens: false,
            hardware_tier: HardwareTierPreview::H3Desktop,
            display_rig: DisplayRigTopology::SingleMonitor,
            live_revision: 0,
            rebuild_required: false,
        }
    }
}

impl LookDevState {
    fn bump_live(&mut self) {
        self.live_revision = self.live_revision.saturating_add(1);
        self.rebuild_required = false;
    }

    pub fn set_sun_azimuth(&mut self, deg: f64) {
        self.sun_azimuth_deg = deg.rem_euclid(360.0);
        self.bump_live();
    }

    pub fn set_sun_elevation(&mut self, deg: f64) {
        self.sun_elevation_deg = deg.clamp(-10.0, 90.0);
        self.bump_live();
    }

    pub fn set_sky_turbidity(&mut self, turbidity: f64) {
        self.sky_turbidity = turbidity.clamp(1.0, 10.0);
        self.bump_live();
    }

    pub fn set_exposure_ev(&mut self, ev: f64) {
        self.exposure_ev = ev.clamp(-6.0, 6.0);
        self.bump_live();
    }

    pub fn linear_exposure_scale(&self) -> f32 {
        exposure_scale_from_ev(self.exposure_ev as f32).unwrap_or(1.0)
    }

    pub fn set_tonemapper(&mut self, tonemapper: LookDevTonemapper) {
        self.tonemapper = tonemapper;
        self.bump_live();
    }

    pub fn set_grading_lut(&mut self, lut: GradingLutPreset) {
        self.grading_lut = lut;
        self.bump_live();
    }

    pub fn set_material_dag_sliders(
        &mut self,
        roughness: f32,
        clearcoat: f32,
        sss: f32,
        sheen: f32,
        micro_detail_scale: f32,
    ) {
        self.material_dag.roughness = roughness.clamp(0.0, 1.0);
        self.material_dag.clearcoat = clearcoat.clamp(0.0, 1.0);
        self.material_dag.subsurface_scattering = sss.clamp(0.0, 1.0);
        self.material_dag.sheen = sheen.clamp(0.0, 1.0);
        self.material_dag.micro_detail_scale = micro_detail_scale.clamp(0.05, 16.0);
        self.bump_live();
    }

    pub fn apply_matter64_preset(&mut self, preset: Matter64Preset) {
        self.material_dag.matter64_preset = preset;
        self.material_dag.matter64 = preset.record();
        self.material_dag.solar_band_absorptance = preset.reference_solar_absorptance();
        self.bump_live();
    }

    pub fn set_biome_scatter_density(&mut self, density: f32) {
        self.biome_scatter_density = density.clamp(0.0, 4.0);
        self.bump_live();
    }

    pub fn set_camera_lens(&mut self, focal_mm: f32, aperture_f: f32, focus_m: f32) {
        self.camera_lens = CameraLensParams {
            focal_length_mm: focal_mm.clamp(12.0, 200.0),
            aperture_f_stop: aperture_f.clamp(1.2, 22.0),
            focus_distance_m: focus_m.clamp(0.05, 500.0),
        };
        self.bump_live();
    }

    pub fn set_fauna_sensorium(&mut self, profile: FaunaSensoriumProfile) {
        self.fauna_sensorium = profile;
        self.bump_live();
    }

    pub fn set_assistive_cross_spectrum(&mut self, enabled: bool) {
        self.assistive_cross_spectrum_lens = enabled;
        self.bump_live();
    }

    pub fn set_hardware_tier(&mut self, tier: HardwareTierPreview) {
        self.hardware_tier = tier;
        if tier == HardwareTierPreview::H6MultiDisplay
            && matches!(self.display_rig, DisplayRigTopology::SingleMonitor)
        {
            self.display_rig = DisplayRigTopology::TripleMonitorDesk;
        }
        self.bump_live();
    }

    pub fn set_display_rig(&mut self, rig: DisplayRigTopology) {
        self.display_rig = rig;
        self.bump_live();
    }

    pub fn matter64_valid(&self) -> bool {
        self.material_dag.matter64.validate().is_ok()
    }

    /// Deterministic JSON snapshot pushed to Etalon / VibeScript hot-reload channel with zero rebuilds.
    pub fn to_live_uniform_snapshot_json(&self) -> String {
        let m = self.material_dag.matter64;
        serde_json::json!({
            "live_revision": self.live_revision,
            "rebuild_required": self.rebuild_required,
            "sun_azimuth_deg": self.sun_azimuth_deg,
            "sun_elevation_deg": self.sun_elevation_deg,
            "sky_turbidity": self.sky_turbidity,
            "exposure_ev": self.exposure_ev,
            "exposure_scale": self.linear_exposure_scale(),
            "tonemapper": self.tonemapper.id(),
            "grading_lut": self.grading_lut.id(),
            "material_dag": {
                "roughness": self.material_dag.roughness,
                "clearcoat": self.material_dag.clearcoat,
                "subsurface_scattering": self.material_dag.subsurface_scattering,
                "sheen": self.material_dag.sheen,
                "micro_detail_scale": self.material_dag.micro_detail_scale,
                "matter64_preset": self.material_dag.matter64_preset.id(),
                "rho_kg_m3": m.mass_density,
                "youngs_modulus_pa": m.youngs_modulus,
                "thermal_capacity_j_kg_k": m.thermal_capacity,
                "thermal_conductivity_w_m_k": m.thermal_conductivity,
                "temperature_k": m.temperature_k,
                "thermal_emissivity_lwir": m.thermal_emissivity_lwir,
                "solar_band_absorptance": self.material_dag.solar_band_absorptance
            },
            "biome_scatter_density": self.biome_scatter_density,
            "camera_lens": self.camera_lens,
            "fauna_sensorium": self.fauna_sensorium.id(),
            "fauna_sensorium_iri": self.fauna_sensorium.ontology_iri(),
            "assistive_cross_spectrum_lens": self.assistive_cross_spectrum_lens,
            "hardware_tier": self.hardware_tier.id(),
            "display_rig": self.display_rig.label(),
            "display_count": self.display_rig.display_count(),
            "seam_safe_gi": self.display_rig.requires_seam_safe_gi(),
        })
        .to_string()
    }
}
