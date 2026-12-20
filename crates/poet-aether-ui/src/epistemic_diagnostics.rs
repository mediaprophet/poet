//! `M0-M3` Commons Maturity Badges, `Source Whisper` (`oa:Annotation` -> `.q42`),
//! `PC-PAYDOWN-1.0` ODRL Status & Fail-Closed Assistive Diagnostics (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use etalon_render::spectral::{Matter64Record, SPECTRAL_CONSERVATION_TOLERANCE};
use serde::{Deserialize, Serialize};

/// Canonical v1.9 `qprod:CommonsMaturityTier` (`M0-M3`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CommonsMaturityTier {
    M0ProvisionalSketch = 0,
    #[default]
    M1CohortParameterized = 1,
    M2PhysicsCoupled = 2,
    M3SpecialistAttested = 3,
}

impl CommonsMaturityTier {
    pub const ALL: [Self; 4] = [
        Self::M0ProvisionalSketch,
        Self::M1CohortParameterized,
        Self::M2PhysicsCoupled,
        Self::M3SpecialistAttested,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::M0ProvisionalSketch => "M0",
            Self::M1CohortParameterized => "M1",
            Self::M2PhysicsCoupled => "M2",
            Self::M3SpecialistAttested => "M3",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::M0ProvisionalSketch => "M0 Provisional Sketch",
            Self::M1CohortParameterized => "M1 Cohort-Parameterized",
            Self::M2PhysicsCoupled => "M2 Physics-Coupled",
            Self::M3SpecialistAttested => "M3 Specialist-Attested",
        }
    }

    pub fn ontology_iri(self) -> &'static str {
        match self {
            Self::M0ProvisionalSketch => {
                "https://ns.civics.au/qualiadb/production#M0AgentSeededProvisionalSketch"
            }
            Self::M1CohortParameterized => {
                "https://ns.civics.au/qualiadb/production#M1StructurallyAndCohortParameterized"
            }
            Self::M2PhysicsCoupled => {
                "https://ns.civics.au/qualiadb/production#M2PhysicsAndPhenomenonCoupled"
            }
            Self::M3SpecialistAttested => {
                "https://ns.civics.au/qualiadb/production#M3SpecialistAndCommunityAttestedBenchmark"
            }
        }
    }

    pub fn accent_color(self) -> &'static str {
        match self {
            Self::M0ProvisionalSketch => "#94a3b8",
            Self::M1CohortParameterized => "#38bdf8",
            Self::M2PhysicsCoupled => "#34d399",
            Self::M3SpecialistAttested => "#fbbf24",
        }
    }
}

/// `PC-PAYDOWN-1.0` ODRL two-pathway commons licensing state (`mediaprophet/license`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PcPaydownStatus {
    pub licence_id: String,
    pub odrl_policy_uri: String,
    pub free_for_natural_persons: bool,
    pub perpetual_fees_prohibited: bool,
    pub production_cost_cents: u64,
    pub roi_cap_percent: u32,
    pub accumulated_pool_cents: u64,
}

impl Default for PcPaydownStatus {
    fn default() -> Self {
        Self {
            licence_id: "PC-PAYDOWN-1.0".into(),
            odrl_policy_uri: "https://ns.civics.au/license/pc-paydown-1.0#policy".into(),
            free_for_natural_persons: true,
            perpetual_fees_prohibited: true,
            production_cost_cents: 120_000,
            roi_cap_percent: 150,
            accumulated_pool_cents: 84_000,
        }
    }
}

impl PcPaydownStatus {
    /// Total finite recoupment cap `c_max` in cents (`production_cost * roi_cap_percent / 100`).
    pub fn recoupment_cap_cents(&self) -> u64 {
        let scaled = u128::from(self.production_cost_cents)
            .saturating_mul(u128::from(self.roi_cap_percent.max(100)));
        (scaled / 100) as u64
    }

    /// True once commercial recoupment obligations are fully discharged (`$0 PermissiveCommons`).
    pub fn is_discharged(&self) -> bool {
        self.accumulated_pool_cents >= self.recoupment_cap_cents()
    }

    /// Progress ratio in `[0.0, 1.0]`.
    pub fn recoupment_progress_ratio(&self) -> f64 {
        let cap = self.recoupment_cap_cents();
        if cap == 0 {
            1.0
        } else {
            (self.accumulated_pool_cents as f64 / cap as f64).clamp(0.0, 1.0)
        }
    }

    pub fn status_label(&self) -> String {
        if self.is_discharged() {
            "$0 PermissiveCommons (Discharged · Perpetual Fees Prohibited)".into()
        } else {
            format!(
                "Free for Natural Persons · Commercial Recoupment {:.1}% ({})",
                self.recoupment_progress_ratio() * 100.0,
                self.licence_id
            )
        }
    }
}

/// Toggleable `Source Whisper` (`oa:Annotation` -> `.q42` provenance record).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceWhisperRecord {
    pub annotation_uri: String,
    pub q42_did_anchor: String,
    pub prov_was_attributed_to: String,
    pub source_body_summary: String,
    pub paydown_status: PcPaydownStatus,
}

impl Default for SourceWhisperRecord {
    fn default() -> Self {
        Self {
            annotation_uri: "urn:oa:annotation:poet:cotter-bend-eucalyptus-01".into(),
            q42_did_anchor: "did:q42:zQmPoetCotterBendEucalyptusM2Anchor01".into(),
            prov_was_attributed_to: "did:q42:person:timothy-holborn".into(),
            source_body_summary:
                "Calibrated Eucalyptus bark Characterized Form (.m64 + .emf) anchored in .q42 volume."
                    .into(),
            paydown_status: PcPaydownStatus::default(),
        }
    }
}

/// Diagnostic severity level for fail-closed `WP-SOTA-13B` / `WP-SOTA-12B` checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Pass,
    Warning,
    FailClosedBlocker,
}

/// Individual finding produced by the Assistive Diagnostics evaluator.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticFinding {
    pub code: &'static str,
    pub severity: DiagnosticSeverity,
    pub title: &'static str,
    pub detail: String,
    pub blocks_m2_m3: bool,
}

/// Empirical SI physical range helper row for `.m64` / `.emf` parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct EmpiricalMatter64Range {
    pub symbol: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub current_value: f32,
    pub empirical_min: f32,
    pub empirical_max: f32,
    pub within_range: bool,
    pub reference_note: &'static str,
}

/// Spectral energy conservation triple (`rho + tau + alpha == 1.0`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpectralConservationSample {
    pub rho: f32,
    pub tau: f32,
    pub alpha: f32,
}

impl Default for SpectralConservationSample {
    fn default() -> Self {
        Self {
            rho: 0.28,
            tau: 0.0,
            alpha: 0.72,
        }
    }
}

impl SpectralConservationSample {
    pub fn sum(self) -> f32 {
        self.rho + self.tau + self.alpha
    }

    pub fn residual(self) -> f32 {
        (self.sum() - 1.0).abs()
    }

    pub fn is_valid(self) -> bool {
        let in_unit = [self.rho, self.tau, self.alpha]
            .into_iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(&v));
        in_unit && self.residual() <= SPECTRAL_CONSERVATION_TOLERANCE
    }
}

/// Reactive state backing the `M0-M3` badge, toggleable `Source Whisper`, and diagnostics panel.
#[derive(Clone, Debug, PartialEq)]
pub struct EpistemicDiagnosticsState {
    pub claimed_tier: CommonsMaturityTier,
    pub epistemic_confidence: f32,
    pub attested_solely_by_probabilistic_agent: bool,
    pub uses_legacy_hex_color_fallback: bool,
    pub has_matter64_and_emf_coupling: bool,
    pub source_whisper_open: bool,
    pub source_whisper: SourceWhisperRecord,
    pub spectral_sample: SpectralConservationSample,
    pub solar_band_absorptance: f32,
}

impl Default for EpistemicDiagnosticsState {
    fn default() -> Self {
        Self {
            claimed_tier: CommonsMaturityTier::M2PhysicsCoupled,
            epistemic_confidence: 0.92,
            attested_solely_by_probabilistic_agent: false,
            uses_legacy_hex_color_fallback: false,
            has_matter64_and_emf_coupling: true,
            source_whisper_open: false,
            source_whisper: SourceWhisperRecord::default(),
            spectral_sample: SpectralConservationSample::default(),
            solar_band_absorptance: 0.72,
        }
    }
}

/// Complete fail-closed evaluation report from `evaluate_assistive_diagnostics`.
#[derive(Clone, Debug, PartialEq)]
pub struct AssistiveDiagnosticsReport {
    pub claimed_tier: CommonsMaturityTier,
    pub effective_tier: CommonsMaturityTier,
    pub gate_passed: bool,
    pub findings: Vec<DiagnosticFinding>,
    pub m64_range_helpers: Vec<EmpiricalMatter64Range>,
    pub spectral_conservation_valid: bool,
    pub spectral_conservation_residual: f32,
}

impl EpistemicDiagnosticsState {
    pub fn toggle_source_whisper(&mut self) {
        self.source_whisper_open = !self.source_whisper_open;
    }

    /// Evaluates all fail-closed `WP-SOTA-13B` and `WP-SOTA-12B` checks against a live `Matter64Record`.
    pub fn evaluate(&self, matter64: &Matter64Record) -> AssistiveDiagnosticsReport {
        evaluate_assistive_diagnostics(self, matter64)
    }

    /// Evaluates diagnostics synced live with Look-Dev Studio's `MaterialDagParams`
    /// (`matter64` constitutive/LWIR fields and `solar_band_absorptance`).
    pub fn evaluate_with_material_dag(
        &self,
        material_dag: &crate::lookdev_studio::MaterialDagParams,
    ) -> AssistiveDiagnosticsReport {
        let mut synced = self.clone();
        synced.solar_band_absorptance = material_dag.solar_band_absorptance;
        evaluate_assistive_diagnostics(&synced, &material_dag.matter64)
    }
}

/// Runs deterministic fail-closed checks matching `WP-SOTA-13B` and `WP-SOTA-12B`.
pub fn evaluate_assistive_diagnostics(
    state: &EpistemicDiagnosticsState,
    matter64: &Matter64Record,
) -> AssistiveDiagnosticsReport {
    let requires_m2_gate = state.claimed_tier >= CommonsMaturityTier::M2PhysicsCoupled;
    let mut findings = Vec::new();
    let mut has_m2_blocker = false;

    // 1. Legacy HEX / sRGB fallback guard
    if state.uses_legacy_hex_color_fallback {
        let severity = if requires_m2_gate {
            has_m2_blocker = true;
            DiagnosticSeverity::FailClosedBlocker
        } else {
            DiagnosticSeverity::Warning
        };
        findings.push(DiagnosticFinding {
            code: "DIAG_HEX_SRGB_FALLBACK",
            severity,
            title: "Legacy HEX / sRGB Color Fallback Detected",
            detail: "M2/M3 Characterized Forms must derive reflectance from physical .emf wavebands rather than baked HEX/sRGB artist fallbacks.".into(),
            blocks_m2_m3: true,
        });
    } else {
        findings.push(DiagnosticFinding {
            code: "DIAG_HEX_SRGB_FALLBACK",
            severity: DiagnosticSeverity::Pass,
            title: "Spectral .emf Color Coupling Verified",
            detail: "No legacy HEX/sRGB fallback detected; optical reflectance derives from spectral bands.".into(),
            blocks_m2_m3: false,
        });
    }

    // 2. Probabilistic AI self-attestation guard
    if state.attested_solely_by_probabilistic_agent {
        let severity = if requires_m2_gate {
            has_m2_blocker = true;
            DiagnosticSeverity::FailClosedBlocker
        } else {
            DiagnosticSeverity::Warning
        };
        findings.push(DiagnosticFinding {
            code: "DIAG_PROBABILISTIC_SELF_ATTESTATION",
            severity,
            title: "Probabilistic AI Self-Attestation Blocked for M2/M3",
            detail: "M2 Physics-Coupled and M3 Specialist-Attested tiers fail closed unless attested by calibrated physical verification or a human specialist.".into(),
            blocks_m2_m3: true,
        });
    } else {
        findings.push(DiagnosticFinding {
            code: "DIAG_PROBABILISTIC_SELF_ATTESTATION",
            severity: DiagnosticSeverity::Pass,
            title: "Human / Calibrated Provenance Attestation Present",
            detail: format!("Attributed via {}", state.source_whisper.prov_was_attributed_to),
            blocks_m2_m3: false,
        });
    }

    // 3. Blind-mesh warning (missing .m64 / .emf coupling)
    if !state.has_matter64_and_emf_coupling {
        let severity = if requires_m2_gate {
            has_m2_blocker = true;
            DiagnosticSeverity::FailClosedBlocker
        } else {
            DiagnosticSeverity::Warning
        };
        findings.push(DiagnosticFinding {
            code: "DIAG_BLIND_MESH_UNCOUPLED",
            severity,
            title: "Blind Mesh Warning: Missing .m64 / .emf Physical Coupling",
            detail: "Geometry lacks coupled Matter64Record constitutive properties and EmfWaveState bands.".into(),
            blocks_m2_m3: true,
        });
    } else {
        findings.push(DiagnosticFinding {
            code: "DIAG_BLIND_MESH_UNCOUPLED",
            severity: DiagnosticSeverity::Pass,
            title: "Matter64 (.m64) & Wave-State (.emf) Coupled",
            detail: "Physical constitutive and spectral-thermal sidecar records are bound.".into(),
            blocks_m2_m3: false,
        });
    }

    // 4. Matter64Record fail-closed validation
    if let Err(err) = matter64.validate() {
        has_m2_blocker = has_m2_blocker || requires_m2_gate;
        findings.push(DiagnosticFinding {
            code: "DIAG_MATTER64_INVALID",
            severity: DiagnosticSeverity::FailClosedBlocker,
            title: "Invalid Matter64Record Physical Parameter",
            detail: format!("etalon-render Matter64Record::validate failed: {err:?}"),
            blocks_m2_m3: true,
        });
    }

    // 5. Spectral energy conservation rho + tau + alpha == 1
    let conservation_ok = state.spectral_sample.is_valid();
    let conservation_residual = state.spectral_sample.residual();
    if !conservation_ok {
        has_m2_blocker = has_m2_blocker || requires_m2_gate;
        findings.push(DiagnosticFinding {
            code: "DIAG_SPECTRAL_CONSERVATION",
            severity: DiagnosticSeverity::FailClosedBlocker,
            title: "Spectral Energy Conservation Violation (rho + tau + alpha != 1)",
            detail: format!(
                "rho={:.4} + tau={:.4} + alpha={:.4} = {:.6} (residual {:.2e} > tolerance {:.1e})",
                state.spectral_sample.rho,
                state.spectral_sample.tau,
                state.spectral_sample.alpha,
                state.spectral_sample.sum(),
                conservation_residual,
                SPECTRAL_CONSERVATION_TOLERANCE
            ),
            blocks_m2_m3: true,
        });
    } else {
        findings.push(DiagnosticFinding {
            code: "DIAG_SPECTRAL_CONSERVATION",
            severity: DiagnosticSeverity::Pass,
            title: "Spectral Conservation Satisfied (rho + tau + alpha == 1)",
            detail: format!(
                "rho={:.3} + tau={:.3} + alpha={:.3} = 1.000 (residual {:.2e})",
                state.spectral_sample.rho,
                state.spectral_sample.tau,
                state.spectral_sample.alpha,
                conservation_residual
            ),
            blocks_m2_m3: false,
        });
    }

    let m64_range_helpers =
        empirical_matter64_range_helpers(matter64, state.solar_band_absorptance);

    let effective_tier = if requires_m2_gate && has_m2_blocker {
        CommonsMaturityTier::M1CohortParameterized
    } else {
        state.claimed_tier
    };

    let gate_passed = !findings
        .iter()
        .any(|f| f.severity == DiagnosticSeverity::FailClosedBlocker);

    AssistiveDiagnosticsReport {
        claimed_tier: state.claimed_tier,
        effective_tier,
        gate_passed,
        findings,
        m64_range_helpers,
        spectral_conservation_valid: conservation_ok,
        spectral_conservation_residual: conservation_residual,
    }
}

/// Builds empirical SI physical range helper rows for `rho`, `E`, `c_p`, `k`, `alpha_solar`, `eps_lwir`.
pub fn empirical_matter64_range_helpers(
    m: &Matter64Record,
    alpha_solar: f32,
) -> Vec<EmpiricalMatter64Range> {
    let row = |symbol, label, unit, val: f32, min: f32, max: f32, note| EmpiricalMatter64Range {
        symbol,
        label,
        unit,
        current_value: val,
        empirical_min: min,
        empirical_max: max,
        within_range: val.is_finite() && (min..=max).contains(&val),
        reference_note: note,
    };
    vec![
        row("rho", "Mass Density", "kg/m^3", m.mass_density, 10.0, 22_600.0, "Wood 400-1100 · Water 998 · Granite 2690"),
        row("E", "Young's Modulus", "Pa", m.youngs_modulus, 0.0, 1.2e12, "Water 0 · Timber 8-15 GPa · Granite 55 GPa"),
        row("c_p", "Specific Heat Capacity", "J/(kg*K)", m.thermal_capacity, 100.0, 4_500.0, "Granite 790 · Bark 1760 · Water 4184"),
        row("k", "Thermal Conductivity", "W/(m*K)", m.thermal_conductivity, 0.02, 430.0, "Bark 0.16 · Water 0.60 · Granite 2.85"),
        row("alpha_solar", "Solar Absorptance (0.3-2.5 um)", "dimensionless", alpha_solar, 0.0, 1.0, "TiO2 White ~0.18 · Bark ~0.72 · Carbon-Black ~0.95"),
        row("eps_lwir", "Kirchhoff LWIR Emissivity (8-14 um)", "dimensionless", m.thermal_emissivity_lwir, 0.0, 1.0, "Polished metal ~0.05 · Organics/Mineral 0.90-0.96"),
    ]
}
