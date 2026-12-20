//! Bidirectional bridge between `poet-aether-ui` types and reusable `aether::hospitality_lens` /
//! `aether::hospitality_components` primitives (`WP-SOTA-18` Phase 1b).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.
//! Human-rights, fiduciary, guardianship, and human-agency vocabulary exclusively.

use crate::epistemic_diagnostics::{
    AssistiveDiagnosticsReport, CommonsMaturityTier, EpistemicDiagnosticsState, PcPaydownStatus,
    SourceWhisperRecord,
};
use crate::lens_hospitality::{
    ActivePresentationLens, AssistiveMicroLensState, HospitalityProfile, LensHospitalityState,
};
use crate::lookdev_studio::{FaunaSensoriumProfile, HardwareTierPreview, LookDevState};
use aether::hospitality_lens::{
    AssistiveMicroLensScale, CommonsMaturityBadgeSpec, CommonsMaturityLevel, FaunaSensoriumTag,
    HardwareTierPreviewTag, HospitalityLensError, LiveLookDevRevision, PcPaydownPolicyBadge,
    PresentationLensKind, SereneHospitalityTokens, SourceWhisperToken,
};

impl From<ActivePresentationLens> for PresentationLensKind {
    fn from(lens: ActivePresentationLens) -> Self {
        match lens {
            ActivePresentationLens::SpatialLens => Self::SpatialLens,
            ActivePresentationLens::PageLens => Self::PageLens,
            ActivePresentationLens::MapLens => Self::MapLens,
        }
    }
}

impl From<PresentationLensKind> for ActivePresentationLens {
    fn from(lens: PresentationLensKind) -> Self {
        match lens {
            PresentationLensKind::SpatialLens => Self::SpatialLens,
            PresentationLensKind::PageLens => Self::PageLens,
            PresentationLensKind::MapLens => Self::MapLens,
        }
    }
}

impl From<CommonsMaturityTier> for CommonsMaturityLevel {
    fn from(tier: CommonsMaturityTier) -> Self {
        match tier {
            CommonsMaturityTier::M0ProvisionalSketch => Self::M0,
            CommonsMaturityTier::M1CohortParameterized => Self::M1,
            CommonsMaturityTier::M2PhysicsCoupled => Self::M2,
            CommonsMaturityTier::M3SpecialistAttested => Self::M3,
        }
    }
}

impl From<CommonsMaturityLevel> for CommonsMaturityTier {
    fn from(level: CommonsMaturityLevel) -> Self {
        match level {
            CommonsMaturityLevel::M0 => Self::M0ProvisionalSketch,
            CommonsMaturityLevel::M1 => Self::M1CohortParameterized,
            CommonsMaturityLevel::M2 => Self::M2PhysicsCoupled,
            CommonsMaturityLevel::M3 => Self::M3SpecialistAttested,
        }
    }
}

impl From<HardwareTierPreview> for HardwareTierPreviewTag {
    fn from(tier: HardwareTierPreview) -> Self {
        match tier {
            HardwareTierPreview::H0Phone => Self::H0Phone,
            HardwareTierPreview::H1Mobile => Self::H1Mobile,
            HardwareTierPreview::H3Desktop => Self::H3Desktop,
            HardwareTierPreview::H5Cinema => Self::H5Cinema,
            HardwareTierPreview::H6MultiDisplay => Self::H6MultiDisplay,
        }
    }
}

impl From<HardwareTierPreviewTag> for HardwareTierPreview {
    fn from(tag: HardwareTierPreviewTag) -> Self {
        match tag {
            HardwareTierPreviewTag::H0Phone => Self::H0Phone,
            HardwareTierPreviewTag::H1Mobile => Self::H1Mobile,
            HardwareTierPreviewTag::H3Desktop => Self::H3Desktop,
            HardwareTierPreviewTag::H5Cinema => Self::H5Cinema,
            HardwareTierPreviewTag::H6MultiDisplay => Self::H6MultiDisplay,
        }
    }
}

impl From<FaunaSensoriumProfile> for FaunaSensoriumTag {
    fn from(profile: FaunaSensoriumProfile) -> Self {
        match profile {
            FaunaSensoriumProfile::HumanTrichromatic => Self::HumanTrichromatic,
            FaunaSensoriumProfile::PollinatorAvianUv300_400nm => Self::PollinatorAvianUv300_400nm,
            FaunaSensoriumProfile::ThermalLwir8_14um => Self::ThermalLwir8_14um,
            FaunaSensoriumProfile::StokesPolarization => Self::StokesPolarization,
            FaunaSensoriumProfile::GeomagneticInclination => Self::GeomagneticInclination,
        }
    }
}

impl From<FaunaSensoriumTag> for FaunaSensoriumProfile {
    fn from(tag: FaunaSensoriumTag) -> Self {
        match tag {
            FaunaSensoriumTag::HumanTrichromatic => Self::HumanTrichromatic,
            FaunaSensoriumTag::PollinatorAvianUv300_400nm => Self::PollinatorAvianUv300_400nm,
            FaunaSensoriumTag::ThermalLwir8_14um => Self::ThermalLwir8_14um,
            FaunaSensoriumTag::StokesPolarization => Self::StokesPolarization,
            FaunaSensoriumTag::GeomagneticInclination => Self::GeomagneticInclination,
        }
    }
}

impl From<&PcPaydownStatus> for PcPaydownPolicyBadge {
    fn from(status: &PcPaydownStatus) -> Self {
        Self {
            free_for_natural_persons: status.free_for_natural_persons,
            discharged_to_permissive_commons: status.is_discharged(),
            perpetual_fees_prohibited: status.perpetual_fees_prohibited,
        }
    }
}

impl ActivePresentationLens {
    /// Converts Poet's presentation lens into the shared Aether toolkit [`PresentationLensKind`].
    pub fn to_aether_lens(self) -> PresentationLensKind {
        self.into()
    }
}

impl AssistiveMicroLensState {
    /// Converts Poet's logarithmic micro-lens state into Aether's validated [`AssistiveMicroLensScale`].
    pub fn to_aether_micro_scale(self) -> Result<AssistiveMicroLensScale, HospitalityLensError> {
        AssistiveMicroLensScale::from_log10(self.scale_log10_m)
    }
}

impl HospitalityProfile {
    /// Projects Poet's hospitality profile onto Aether's [`SereneHospitalityTokens`].
    pub fn to_aether_tokens(self) -> SereneHospitalityTokens {
        let policy = self.policy();
        let mut tokens = SereneHospitalityTokens::serene_default();
        tokens.profile_id = policy.profile_id;
        tokens.harding_flash_hz_max = policy.harding_flash_hz_cap;
        tokens.dark_pattern_popups_allowed = policy.dark_pattern_popups_allowed;
        tokens.nagging_modals_allowed = policy.nagging_modals_allowed;
        tokens.auto_open_drawers_on_startup = policy.auto_open_drawers_on_startup;
        tokens
    }
}

impl SourceWhisperRecord {
    /// Builds a validated Aether [`SourceWhisperToken`] from Poet's provenance record.
    pub fn to_aether_token(&self, open: bool) -> Result<SourceWhisperToken, HospitalityLensError> {
        let mut token = SourceWhisperToken::new(
            self.annotation_uri.clone(),
            self.q42_did_anchor.clone(),
            self.prov_was_attributed_to.clone(),
            PcPaydownPolicyBadge::from(&self.paydown_status),
        )?;
        token.open = open;
        Ok(token)
    }
}

impl EpistemicDiagnosticsState {
    /// Builds Aether's [`CommonsMaturityBadgeSpec`] from an evaluated [`AssistiveDiagnosticsReport`].
    pub fn to_aether_maturity_badge(
        &self,
        report: &AssistiveDiagnosticsReport,
    ) -> CommonsMaturityBadgeSpec {
        CommonsMaturityBadgeSpec::from_level(report.effective_tier.into(), self.epistemic_confidence)
    }

    /// Builds Aether's [`SourceWhisperToken`] honoring the current opt-in drawer state.
    pub fn to_aether_source_whisper(&self) -> Result<SourceWhisperToken, HospitalityLensError> {
        self.source_whisper.to_aether_token(self.source_whisper_open)
    }
}

/// Projects Poet's live Look-Dev and Lens state onto Aether's [`LiveLookDevRevision`].
pub fn to_aether_lookdev_revision(
    lookdev: &LookDevState,
    lens: &LensHospitalityState,
) -> LiveLookDevRevision {
    LiveLookDevRevision {
        revision: lookdev.live_revision,
        requires_rebuild: lookdev.rebuild_required,
        hardware_tier: lookdev.hardware_tier.into(),
        fauna_sensorium: lookdev.fauna_sensorium.into(),
        assistive_cross_spectrum_overlay: lookdev.assistive_cross_spectrum_lens,
        active_lens: lens.active_lens.into(),
        micro_scale: lens
            .micro_lens
            .to_aether_micro_scale()
            .unwrap_or_default(),
    }
}
