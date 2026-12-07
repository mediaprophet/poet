//! Safe-Call Shield & Multi-Layer Call Trust HUD (`WP-ANCHOR-08`).
//!
//! Provides `SafeCallTrustHudState`, pure-Rust render models/badge builders,
//! and native `Aether` RSX Safe-Call Shield overlays for family, elder, and
//! advocacy videoconferencing—displaying layer-by-layer physical verification
//! status without ever surfacing Duress PIN state visually to an observer.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: Attribution-NonCommercial-NoDerivatives 4.0 International (CC BY-NC-ND 4.0).

use aether::prelude::*;
pub use etalon_render::live_presence;
use serde::{Deserialize, Serialize};

/// Overall Safe-Call Shield verification badge shown to family, elder, or advocacy callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CallTrustBadge {
    /// All four synchronized layers verified (mutual `did:qi` + `BioSeal`, `<30 ms` Photon Loop,
    /// hemodynamic rPPG/vocal kinematics, and 3-second rolling Profile B watermark).
    VerifiedLivePerson,
    /// One or more layers are pending, low-SNR, or unverified; no active spoof detected yet,
    /// but high-risk actions and sensitive disclosures must wait.
    DegradedUnverified,
    /// At least one anti-deepfake/anti-replay layer failed closed (e.g., `>= 50 ms` virtual-camera
    /// inference lag, flat 2D screen replay, missing physical sensor, blocked peer, or tampered watermark).
    DeepfakeOrReplayBlocked,
}

impl CallTrustBadge {
    pub const fn title(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "Safe-Call Verified: Live Natural Person",
            Self::DegradedUnverified => "Caution: Call Verification Incomplete",
            Self::DeepfakeOrReplayBlocked => "Blocked: Deepfake, Virtual Camera or Replay Detected",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "VERIFIED LIVE PERSON",
            Self::DegradedUnverified => "DEGRADED / UNVERIFIED",
            Self::DeepfakeOrReplayBlocked => "DEEPFAKE OR REPLAY BLOCKED",
        }
    }

    pub const fn accent_hex(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "#00E676",
            Self::DegradedUnverified => "#FFC107",
            Self::DeepfakeOrReplayBlocked => "#FF5252",
        }
    }

    pub const fn background_rgba(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "rgba(0, 230, 118, 0.12)",
            Self::DegradedUnverified => "rgba(255, 193, 7, 0.14)",
            Self::DeepfakeOrReplayBlocked => "rgba(255, 82, 82, 0.16)",
        }
    }

    pub const fn border_rgba(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "rgba(0, 230, 118, 0.48)",
            Self::DegradedUnverified => "rgba(255, 193, 7, 0.52)",
            Self::DeepfakeOrReplayBlocked => "rgba(255, 82, 82, 0.65)",
        }
    }

    pub const fn icon_id(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => "sanctuary",
            Self::DegradedUnverified => "state-syncing",
            Self::DeepfakeOrReplayBlocked => "state-error",
        }
    }

    pub const fn allows_sensitive_actions(self) -> bool {
        matches!(self, Self::VerifiedLivePerson)
    }

    pub const fn family_elder_guidance(self) -> &'static str {
        match self {
            Self::VerifiedLivePerson => {
                "Physical camera light-loop, pulse/voice liveness, and family trust key match. \
                 This caller is confirmed live on a physical camera."
            }
            Self::DegradedUnverified => {
                "Verification is still running or signal quality is low. Do not send money, \
                 share passcodes, or approve urgent requests until the green shield appears."
            }
            Self::DeepfakeOrReplayBlocked => {
                "WARNING: Live physical presence failed (possible AI face/voice clone, virtual camera, \
                 or video replay). Hang up now and call your relative back on a verified Sanctuary channel."
            }
        }
    }
}

/// Per-layer verification posture for the four synchronized anti-deepfake gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerVerificationStatus {
    Verified,
    Degraded,
    Failed,
    Pending,
}

impl LayerVerificationStatus {
    pub const fn badge_text(self) -> &'static str {
        match self {
            Self::Verified => "PASS",
            Self::Degraded => "DEGRADED",
            Self::Failed => "BLOCKED",
            Self::Pending => "PENDING",
        }
    }

    pub const fn tone_hex(self) -> &'static str {
        match self {
            Self::Verified => "#00E676",
            Self::Degraded => "#FFC107",
            Self::Failed => "#FF5252",
            Self::Pending => "#64B5F6",
        }
    }
}

/// Layer-by-layer status entry rendered in the Safe-Call Shield drawer/overlay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallLayerStatusRow {
    pub layer_index: u8,
    pub layer_name: String,
    pub status: LayerVerificationStatus,
    pub status_badge_text: String,
    pub detail: String,
}

/// Complete Safe-Call Trust HUD state projected from physical and cryptographic layers.
///
/// Intentionally carries NO Duress PIN or silent-alert fields so visual state remains
/// indistinguishable to a coercing observer when Duress Decoy mode is active.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SafeCallTrustHudState {
    pub session_id: String,
    pub call_profile_label: String,
    pub peer_display_name: String,
    pub peer_did_qi: String,
    pub badge: CallTrustBadge,
    pub layer_1_did_bioseal: LayerVerificationStatus,
    pub layer_2_photon_loop: LayerVerificationStatus,
    pub layer_3_hemodynamic_voice: LayerVerificationStatus,
    pub layer_4_stream_watermark: LayerVerificationStatus,
    pub photon_latency_ms: Option<f32>,
    pub photon_correlation: Option<f32>,
    pub rppg_liveness_pad_score: Option<f64>,
    pub doppler_18_20khz_verified: Option<bool>,
    pub watermark_window_seq: Option<u64>,
    pub layers: Vec<CallLayerStatusRow>,
    pub summary_headline: String,
    pub family_elder_guidance: String,
}

/// Input bundle used by `build_safe_call_trust_hud_state` to synthesize a consistent HUD state.
#[derive(Clone, Debug)]
pub struct SafeCallHudBuildInput<'a> {
    pub session_id: &'a str,
    pub call_profile_label: &'a str,
    pub peer_display_name: &'a str,
    pub peer_did_qi: &'a str,
    pub layer_1_status: LayerVerificationStatus,
    pub layer_1_detail: &'a str,
    pub layer_2_status: LayerVerificationStatus,
    pub layer_2_detail: &'a str,
    pub layer_3_status: LayerVerificationStatus,
    pub layer_3_detail: &'a str,
    pub layer_4_status: LayerVerificationStatus,
    pub layer_4_detail: &'a str,
    pub photon_verdict: Option<&'a live_presence::PhotonLoopVerdict>,
    pub rppg_liveness_pad_score: Option<f64>,
    pub doppler_18_20khz_verified: Option<bool>,
    pub watermark_window_seq: Option<u64>,
}

/// Pure-Rust render-model chip for one of the four anti-deepfake verification layers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallLayerChipRenderModel {
    pub layer_index: u8,
    pub short_title: String,
    pub status_label: String,
    pub tone_hex: String,
    pub detail: String,
}

/// Pure-Rust render-model for the Safe-Call Trust Shield badge and layer-by-layer breakdown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafeCallTrustBadgeRenderModel {
    pub badge: CallTrustBadge,
    pub badge_short_label: String,
    pub badge_title: String,
    pub headline: String,
    pub peer_label: String,
    pub call_profile_label: String,
    pub family_elder_guidance: String,
    pub accent_hex: String,
    pub background_rgba: String,
    pub border_rgba: String,
    pub icon_id: &'static str,
    pub warning_banner: Option<String>,
    pub layer_chips: Vec<CallLayerChipRenderModel>,
}

/// Classify the aggregate `CallTrustBadge` fail-closed from the four verification layers.
pub const fn classify_call_trust_badge(
    l1: LayerVerificationStatus,
    l2: LayerVerificationStatus,
    l3: LayerVerificationStatus,
    l4: LayerVerificationStatus,
) -> CallTrustBadge {
    if matches!(l1, LayerVerificationStatus::Failed)
        || matches!(l2, LayerVerificationStatus::Failed)
        || matches!(l3, LayerVerificationStatus::Failed)
        || matches!(l4, LayerVerificationStatus::Failed)
    {
        CallTrustBadge::DeepfakeOrReplayBlocked
    } else if matches!(l1, LayerVerificationStatus::Verified)
        && matches!(l2, LayerVerificationStatus::Verified)
        && matches!(l3, LayerVerificationStatus::Verified)
        && matches!(l4, LayerVerificationStatus::Verified)
    {
        CallTrustBadge::VerifiedLivePerson
    } else {
        CallTrustBadge::DegradedUnverified
    }
}

/// Construct a complete `SafeCallTrustHudState` from physical and cryptographic layer verdicts.
pub fn build_safe_call_trust_hud_state(input: SafeCallHudBuildInput<'_>) -> SafeCallTrustHudState {
    let badge = classify_call_trust_badge(
        input.layer_1_status,
        input.layer_2_status,
        input.layer_3_status,
        input.layer_4_status,
    );

    let layers = vec![
        CallLayerStatusRow {
            layer_index: 1,
            layer_name: "1. Peer did:qi & BioSeal Trust".to_string(),
            status: input.layer_1_status,
            status_badge_text: input.layer_1_status.badge_text().to_string(),
            detail: input.layer_1_detail.to_string(),
        },
        CallLayerStatusRow {
            layer_index: 2,
            layer_name: "2. Live Photon Loop (<30 ms .emf)".to_string(),
            status: input.layer_2_status,
            status_badge_text: input.layer_2_status.badge_text().to_string(),
            detail: input.layer_2_detail.to_string(),
        },
        CallLayerStatusRow {
            layer_index: 3,
            layer_name: "3. Hemodynamic rPPG & Voice/Doppler".to_string(),
            status: input.layer_3_status,
            status_badge_text: input.layer_3_status.badge_text().to_string(),
            detail: input.layer_3_detail.to_string(),
        },
        CallLayerStatusRow {
            layer_index: 4,
            layer_name: "4. 3s Rolling Profile B Watermark".to_string(),
            status: input.layer_4_status,
            status_badge_text: input.layer_4_status.badge_text().to_string(),
            detail: input.layer_4_detail.to_string(),
        },
    ];

    let summary_headline = match badge {
        CallTrustBadge::VerifiedLivePerson => {
            format!("{} — Live Physical Presence Verified (4/4)", input.peer_display_name)
        }
        CallTrustBadge::DegradedUnverified => {
            format!("{} — Verification Incomplete (Hold Sensitive Requests)", input.peer_display_name)
        }
        CallTrustBadge::DeepfakeOrReplayBlocked => {
            format!("{} — Safe-Call Shield Blocked Suspect Stream", input.peer_display_name)
        }
    };

    SafeCallTrustHudState {
        session_id: input.session_id.to_string(),
        call_profile_label: input.call_profile_label.to_string(),
        peer_display_name: input.peer_display_name.to_string(),
        peer_did_qi: input.peer_did_qi.to_string(),
        badge,
        layer_1_did_bioseal: input.layer_1_status,
        layer_2_photon_loop: input.layer_2_status,
        layer_3_hemodynamic_voice: input.layer_3_status,
        layer_4_stream_watermark: input.layer_4_status,
        photon_latency_ms: input.photon_verdict.map(|v| v.causal_latency_ms),
        photon_correlation: input.photon_verdict.map(|v| v.sequence_ncc),
        rppg_liveness_pad_score: input.rppg_liveness_pad_score,
        doppler_18_20khz_verified: input.doppler_18_20khz_verified,
        watermark_window_seq: input.watermark_window_seq,
        layers,
        summary_headline,
        family_elder_guidance: badge.family_elder_guidance().to_string(),
    }
}

/// Build the deterministic pure-Rust render model for `SafeCallTrustHudOverlay` and `SafeCallTrustBadgePill`.
pub fn build_call_trust_badge_render_model(
    state: &SafeCallTrustHudState,
) -> SafeCallTrustBadgeRenderModel {
    let warning_banner = match state.badge {
        CallTrustBadge::VerifiedLivePerson => None,
        CallTrustBadge::DegradedUnverified => Some(
            "Sensitive actions held: wait for all four Safe-Call checks before sending funds or sharing records."
                .to_string(),
        ),
        CallTrustBadge::DeepfakeOrReplayBlocked => Some(
            "CRITICAL SAFETY BLOCK: Synthetic lag, flat-screen replay, or spoofed sensor detected."
                .to_string(),
        ),
    };

    let layer_chips = state
        .layers
        .iter()
        .map(|row| CallLayerChipRenderModel {
            layer_index: row.layer_index,
            short_title: row.layer_name.clone(),
            status_label: row.status_badge_text.clone(),
            tone_hex: row.status.tone_hex().to_string(),
            detail: row.detail.clone(),
        })
        .collect();

    SafeCallTrustBadgeRenderModel {
        badge: state.badge,
        badge_short_label: state.badge.short_label().to_string(),
        badge_title: state.badge.title().to_string(),
        headline: state.summary_headline.clone(),
        peer_label: format!("{} ({})", state.peer_display_name, state.peer_did_qi),
        call_profile_label: state.call_profile_label.clone(),
        family_elder_guidance: state.family_elder_guidance.clone(),
        accent_hex: state.badge.accent_hex().to_string(),
        background_rgba: state.badge.background_rgba().to_string(),
        border_rgba: state.badge.border_rgba().to_string(),
        icon_id: state.badge.icon_id(),
        warning_banner,
        layer_chips,
    }
}

#[component]
/// Compact Safe-Call Shield badge pill for video-call tiles.
pub fn SafeCallTrustBadgePill(state: SafeCallTrustHudState) -> Element {
    let model = build_call_trust_badge_render_model(&state);
    rsx! {
        div {
            "data-call-trust-badge": "{model.badge_short_label}",
            style: "display:inline-flex;align-items:center;gap:6px;padding:4px 10px;border-radius:999px;background:{model.background_rgba};border:1px solid {model.border_rgba};color:#F8FAFC;font-size:11px;font-weight:700;letter-spacing:0.03em;",
            span {
                style: "width:8px;height:8px;border-radius:50%;background:{model.accent_hex};display:inline-block;",
            }
            span { "{model.badge_short_label}" }
        }
    }
}

#[component]
/// Native Aether Safe-Call Shield overlay showing all four physical/cryptographic verification layers
/// and plain-language family/elder safety guidance.
pub fn SafeCallTrustHudOverlay(state: SafeCallTrustHudState) -> Element {
    let model = build_call_trust_badge_render_model(&state);
    rsx! {
        section {
            "data-safe-call-hud": "{state.session_id}",
            style: "display:grid;gap:10px;padding:12px 14px;border-radius:10px;background:rgba(12,17,28,0.94);border:1px solid {model.border_rgba};color:#E2E8F0;max-width:460px;",
            div { style: "display:flex;align-items:center;justify-content:space-between;gap:8px;",
                div { style: "display:flex;align-items:center;gap:8px;",
                    span {
                        style: "width:10px;height:10px;border-radius:50%;background:{model.accent_hex};display:inline-block;",
                    }
                    span { style: "font-size:13px;font-weight:700;color:{model.accent_hex};", "{model.badge_title}" }
                }
                span {
                    style: "padding:2px 8px;border-radius:999px;background:{model.background_rgba};border:1px solid {model.border_rgba};font-size:10px;font-weight:700;color:{model.accent_hex};",
                    "{model.badge_short_label}"
                }
            }
            div { style: "font-size:12px;font-weight:600;color:#F8FAFC;", "{model.headline}" }
            div { style: "font-size:10px;color:#94A3B8;word-break:break-all;", "{model.peer_label} · {model.call_profile_label}" }
            if let Some(warn) = model.warning_banner.clone() {
                div {
                    style: "padding:7px 9px;border-radius:6px;background:{model.background_rgba};border:1px solid {model.border_rgba};font-size:11px;font-weight:600;color:{model.accent_hex};",
                    "{warn}"
                }
            }
            div { style: "font-size:11px;line-height:1.4;color:#CBD5E1;padding:6px 8px;border-radius:6px;background:rgba(255,255,255,0.03);",
                "{model.family_elder_guidance}"
            }
            div { style: "display:grid;gap:5px;",
                for chip in model.layer_chips {
                    div {
                        key: "{chip.layer_index}",
                        style: "display:grid;gap:2px;padding:6px 8px;border-radius:6px;background:rgba(0,0,0,0.28);border:1px solid rgba(255,255,255,0.08);",
                        div { style: "display:flex;align-items:center;justify-content:space-between;gap:8px;",
                            span { style: "font-size:11px;font-weight:600;color:#E2E8F0;", "{chip.short_title}" }
                            span { style: "font-size:10px;font-weight:700;color:{chip.tone_hex};", "{chip.status_label}" }
                        }
                        div { style: "font-size:10px;color:#94A3B8;", "{chip.detail}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use live_presence::{
        verify_photon_loop_challenge, PhotonChallengeNonce, PhotonLoopObservation,
    };

    #[test]
    fn badge_builder_transitions_verified_degraded_and_blocked_fail_closed() {
        let nonce = PhotonChallengeNonce::new([0x11; 16], 10_000_000);
        let live_obs = PhotonLoopObservation {
            captured_at_us: 10_016_000,
            corneal_stokes_glint: [0.85, 0.25, 0.14, 0.04],
            subsurface_hemoglobin_ratio: 0.43,
            observed_lb_sequence: nonce.border_opponent_lb_sequence,
            hardware_sensor_attested: true,
        };
        let live_verdict = verify_photon_loop_challenge(&nonce, &live_obs);
        assert!(live_verdict.is_live_verified());

        let verified_hud = build_safe_call_trust_hud_state(SafeCallHudBuildInput {
            session_id: "CALL-SAFE-01",
            call_profile_label: "Family Safe-Call Shield",
            peer_display_name: "Maya Mercer",
            peer_did_qi: "did:qi:z6MkhaXgBZDvotDkL5257faiztiGiC2QtKLGpbnnEGta2doK",
            layer_1_status: LayerVerificationStatus::Verified,
            layer_1_detail: "Mutual BioSeal + Noise_XX verified",
            layer_2_status: LayerVerificationStatus::Verified,
            layer_2_detail: "16.0 ms causal photon loop · NCC 1.00",
            layer_3_status: LayerVerificationStatus::Verified,
            layer_3_detail: "rPPG 68 BPM · PAD 0.96 · 19.2 kHz Doppler OK",
            layer_4_status: LayerVerificationStatus::Verified,
            layer_4_detail: "Window #42 Profile B watermark verified",
            photon_verdict: Some(&live_verdict),
            rppg_liveness_pad_score: Some(0.96),
            doppler_18_20khz_verified: Some(true),
            watermark_window_seq: Some(42),
        });
        assert_eq!(verified_hud.badge, CallTrustBadge::VerifiedLivePerson);
        assert!(verified_hud.badge.allows_sensitive_actions());
        let verified_model = build_call_trust_badge_render_model(&verified_hud);
        assert!(verified_model.warning_banner.is_none());
        assert_eq!(verified_model.layer_chips.len(), 4);
        assert_eq!(verified_model.accent_hex, "#00E676");

        // Degraded watermark/pending layer must hold sensitive actions.
        let degraded_hud = build_safe_call_trust_hud_state(SafeCallHudBuildInput {
            session_id: "CALL-SAFE-01",
            call_profile_label: "Family Safe-Call Shield",
            peer_display_name: "Maya Mercer",
            peer_did_qi: "did:qi:z6MkhaXgBZDvotDkL5257faiztiGiC2QtKLGpbnnEGta2doK",
            layer_1_status: LayerVerificationStatus::Verified,
            layer_1_detail: "Mutual BioSeal verified",
            layer_2_status: LayerVerificationStatus::Verified,
            layer_2_detail: "16.0 ms causal photon loop",
            layer_3_status: LayerVerificationStatus::Verified,
            layer_3_detail: "rPPG PAD 0.96",
            layer_4_status: LayerVerificationStatus::Pending,
            layer_4_detail: "Awaiting next 3s rolling watermark frame",
            photon_verdict: Some(&live_verdict),
            rppg_liveness_pad_score: Some(0.96),
            doppler_18_20khz_verified: None,
            watermark_window_seq: None,
        });
        assert_eq!(degraded_hud.badge, CallTrustBadge::DegradedUnverified);
        assert!(!degraded_hud.badge.allows_sensitive_actions());
        let degraded_model = build_call_trust_badge_render_model(&degraded_hud);
        assert!(degraded_model.warning_banner.is_some());

        // Deepfake inference lag (>= 50 ms) in Layer 2 forces DeepfakeOrReplayBlocked.
        let mut lag_obs = live_obs;
        lag_obs.captured_at_us = nonce.issued_at_us + 55_000;
        let lag_verdict = verify_photon_loop_challenge(&nonce, &lag_obs);
        assert!(!lag_verdict.is_live_verified());

        let blocked_hud = build_safe_call_trust_hud_state(SafeCallHudBuildInput {
            session_id: "CALL-SAFE-01",
            call_profile_label: "Family Safe-Call Shield",
            peer_display_name: "Unknown Caller",
            peer_did_qi: "did:qi:z6MkhaXgBZDvotDkL5257faiztiGiC2QtKLGpbnnEGta2doK",
            layer_1_status: LayerVerificationStatus::Verified,
            layer_1_detail: "Peer DID recognized",
            layer_2_status: LayerVerificationStatus::Failed,
            layer_2_detail: "55.0 ms deepfake inference lag rejected (<30 ms required)",
            layer_3_status: LayerVerificationStatus::Verified,
            layer_3_detail: "rPPG nominal",
            layer_4_status: LayerVerificationStatus::Verified,
            layer_4_detail: "Watermark present",
            photon_verdict: Some(&lag_verdict),
            rppg_liveness_pad_score: Some(0.96),
            doppler_18_20khz_verified: None,
            watermark_window_seq: Some(42),
        });
        assert_eq!(blocked_hud.badge, CallTrustBadge::DeepfakeOrReplayBlocked);
        assert!(!blocked_hud.badge.allows_sensitive_actions());
        let blocked_model = build_call_trust_badge_render_model(&blocked_hud);
        assert_eq!(blocked_model.accent_hex, "#FF5252");
        assert!(blocked_model
            .warning_banner
            .as_deref()
            .unwrap_or("")
            .contains("CRITICAL SAFETY BLOCK"));

        // Confirm zero duress leakage in serialized HUD state & render model.
        let hud_json = serde_json::to_string(&verified_hud).unwrap().to_lowercase();
        let model_json = serde_json::to_string(&verified_model).unwrap().to_lowercase();
        assert!(!hud_json.contains("duress"));
        assert!(!model_json.contains("duress"));
    }
}
