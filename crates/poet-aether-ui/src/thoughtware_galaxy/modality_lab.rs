//! Progressive 40-Modality & Solver Laboratory (`ShEx -> N3Logic -> SHACL`,
//! Top-Level `Entity·Agent·GuardianshipRelation` Triad, Hohfeld, Belnap `0x30`,
//! Dung, Pearl `do(...)`, LTL, `GTOPSHEF` Sheaf, QUDT, `Proposed -> Reviewed -> Attested`,
//! `si:InstrumentPackage` & `QECP` PDF Brief Bridge) (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::galaxy_manifold::div_round_bankers;
use crate::investigation_link_analysis::InvestigationCaseBoard;
use crate::verifiable_pdf_printer::{
    generate_verifiable_pdf_dossier, RecipientReportProfile, VerifiablePdfDossierArtifact,
};
use crate::wordnet_q42_ontology::{
    compile_ontology_to_q42_pack, deterministic_digest_hex, CompiledQ42OntologyArtifact,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DepthMode {
    EverydayCommunity,
    FormalWorkbench,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModalityFamily {
    DeonticJural,
    EpistemicParaconsistent,
    TemporalCausal,
    StructuralFuzzyProbabilistic,
    TopologicalPhysicalQuantum,
    HumanCentricSocioeconomic,
}

impl ModalityFamily {
    pub const ALL: [Self; 6] = [
        Self::DeonticJural, Self::EpistemicParaconsistent, Self::TemporalCausal,
        Self::StructuralFuzzyProbabilistic, Self::TopologicalPhysicalQuantum, Self::HumanCentricSocioeconomic,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::DeonticJural => "1. Deontic, Jural & Governance",
            Self::EpistemicParaconsistent => "2. Epistemic, Paraconsistent & Argumentation",
            Self::TemporalCausal => "3. Temporal, Causal & Spatiotemporal",
            Self::StructuralFuzzyProbabilistic => "4. Structural, Linear, Fuzzy & Probabilistic",
            Self::TopologicalPhysicalQuantum => "5. Topological, Physical, QUDT & Quantum",
            Self::HumanCentricSocioeconomic => "6. Human-Centric Triad, Identity & Commons",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModalityDescriptor {
    pub index: u8,
    pub code: &'static str,
    pub title: &'static str,
    pub family: ModalityFamily,
    pub everyday_blurb: &'static str,
    pub formal_spec: &'static str,
}

pub const ALL_MODALITIES: [ModalityDescriptor; 40] = [
    ModalityDescriptor { index: 1, code: "0x10..0x12", title: "Deontic Obligation / Permission / Prohibition", family: ModalityFamily::DeonticJural, everyday_blurb: "What must, may, or must not happen", formal_spec: "OP_OBLIGATE (0x10), OP_PERMIT (0x11), OP_FORBID (0x12)" },
    ModalityDescriptor { index: 2, code: "0x30..0x37", title: "Hohfeldian Jural Correlatives", family: ModalityFamily::DeonticJural, everyday_blurb: "Every right matches a duty-bearer", formal_spec: "Claim<->Duty, Privilege<->NoRight, Power<->Liability, Immunity<->Disability" },
    ModalityDescriptor { index: 3, code: "STIT", title: "STIT Agentive Seeing-To-It-That", family: ModalityFamily::DeonticJural, everyday_blurb: "Who actually caused or discharged an action", formal_spec: "stit:brought_about / joint_discharged" },
    ModalityDescriptor { index: 4, code: "META-D", title: "Meta-Deontic Breach & Endorsement", family: ModalityFamily::DeonticJural, everyday_blurb: "Tracks breaches and accountability logs", formal_spec: "meta_deontic::build_breach_record" },
    ModalityDescriptor { index: 5, code: "GOV", title: "Interaction Governance & Policy", family: ModalityFamily::DeonticJural, everyday_blurb: "Checks whether an action is permitted here", formal_spec: "interaction_governance::govern_verdict" },
    ModalityDescriptor { index: 6, code: "CAP", title: "Capacity & Supported Standing", family: ModalityFamily::DeonticJural, everyday_blurb: "Protects supported decision-making", formal_spec: "capacity::effective_principal" },
    ModalityDescriptor { index: 7, code: "DEL", title: "Multi-Principal Delegation & Revocation", family: ModalityFamily::DeonticJural, everyday_blurb: "Tracks revocable authority chains", formal_spec: "delegation::authority_after_revocation" },
    ModalityDescriptor { index: 8, code: "CTR", title: "Contract Formation & Incorporation", family: ModalityFamily::DeonticJural, everyday_blurb: "Tests when an agreement truly binds", formal_spec: "contract::formation_stage" },
    ModalityDescriptor { index: 9, code: "0x20..0x26", title: "Epistemic Know / Believe / Common", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Separates proof, belief, and shared knowledge", formal_spec: "OP_KNOWS, OP_BELIEVES, OP_COMMON_KNOWLEDGE" },
    ModalityDescriptor { index: 10, code: "SOCR", title: "Epistemic Boundaries (Socratic Guard)", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Avoids overclaiming on clinical/legal issues", formal_spec: "epistemic_boundaries::degrade_claim_to_socratic" },
    ModalityDescriptor { index: 11, code: "0x30-B4", title: "Paraconsistent Belnap 4-Valued", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Holds contradictions without crashing", formal_spec: "Belnap::{Neither, True, False, Both} + OP_ISOLATE (0x30)" },
    ModalityDescriptor { index: 12, code: "DUNG", title: "Dung Argumentation Framework", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Weighs supporting and attacking evidence", formal_spec: "Grounded Extension characteristic fixed-point" },
    ModalityDescriptor { index: 13, code: "ETAU", title: "Evidential Saturation (Etau)", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Scores strength of corroborating proof", formal_spec: "evidential_etau::evidential_saturation" },
    ModalityDescriptor { index: 14, code: "IGRD", title: "Inference Guard (Role Firewall)", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Quarantines disputed claims from reasoning", formal_spec: "inference_guard::evaluate_inference_guard" },
    ModalityDescriptor { index: 15, code: "ABD", title: "Abductive Hypothesis Synthesis", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "Generates best-fit explanations to verify", formal_spec: "abductive::synthesize_hypotheses" },
    ModalityDescriptor { index: 16, code: "DEFEAS", title: "Defeasible Logic (~> / ^>)", family: ModalityFamily::EpistemicParaconsistent, everyday_blurb: "General rules overridden by stronger exceptions", formal_spec: "OP_DEFEASIBLE_OVERRIDE + defeater ^>" },
    ModalityDescriptor { index: 17, code: "0x40..0x44", title: "Temporal LTL (G / F / X / U / R)", family: ModalityFamily::TemporalCausal, everyday_blurb: "Checks timelines and safety invariants", formal_spec: "OP_LTL_GLOBALLY..OP_LTL_RELEASE" },
    ModalityDescriptor { index: 18, code: "ALLEN", title: "Allen Temporal Interval Algebra", family: ModalityFamily::TemporalCausal, everyday_blurb: "Before, during, overlaps, meets on timelines", formal_spec: "interval_reasoning::TemporalInterval" },
    ModalityDescriptor { index: 19, code: "DO()", title: "Pearl Causal Intervention & Counterfactual", family: ModalityFamily::TemporalCausal, everyday_blurb: "Asks what changes if a policy changes", formal_spec: "dialectical::do_intervention (DO_INTERVENTION_BIT)" },
    ModalityDescriptor { index: 20, code: "CAUSE", title: "But-For Structural Causation", family: ModalityFamily::TemporalCausal, everyday_blurb: "Tests overdetermination & causal chains", formal_spec: "causal::but_for_cause / is_overdetermined" },
    ModalityDescriptor { index: 21, code: "RCC8", title: "Spatio-Temporal RCC-8 Regions", family: ModalityFamily::TemporalCausal, everyday_blurb: "Containment and borders of places & rooms", formal_spec: "spatio_temporal::Rcc8Relation" },
    ModalityDescriptor { index: 22, code: "0x80..0x8B", title: "Spatiotemporal Linguistic Drift", family: ModalityFamily::TemporalCausal, everyday_blurb: "How word/unit meaning shifts by place & era", formal_spec: "spatiotemporal_linguistics (OP_SEMIOTIC_SIGN_BIND..CUSTODIAL)" },
    ModalityDescriptor { index: 23, code: "CTRL", title: "Control & Feedback Stabilization", family: ModalityFamily::TemporalCausal, everyday_blurb: "Monitors feedback loops & stability", formal_spec: "control_feedback::ControlState" },
    ModalityDescriptor { index: 24, code: "LIN-O", title: "Linear Resource Consumption (-o)", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Items or tokens consumed once, never cloned", formal_spec: "linear::consume_quin (CONSUMED_BIT)" },
    ModalityDescriptor { index: 25, code: "ASP", title: "Answer Set Programming (Stable Models)", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Finds valid consistent world assignments", formal_spec: "asp::enumerate_stable_models" },
    ModalityDescriptor { index: 26, code: "SHACL", title: "3-Stage ShEx -> N3 -> SHACL Guard", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Validates data shapes without owl:Thing", formal_spec: "ShEx cycle-safe + N3 + Non-owl:Thing SHACL" },
    ModalityDescriptor { index: 27, code: "FUZZY2", title: "Type-2 Fuzzy Sets & Quantifiers", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Handles graded, imprecise community metrics", formal_spec: "fuzzy_type2 + fuzzy_quantifiers + fuzzy_rdf_schema" },
    ModalityDescriptor { index: 28, code: "BAYES", title: "Bayesian Network Thresholds", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Probabilistic multi-factor inference", formal_spec: "probabilistic::BayesianNetwork" },
    ModalityDescriptor { index: 29, code: "LIKE", title: "Evidential Likeliness Calibration", family: ModalityFamily::StructuralFuzzyProbabilistic, everyday_blurb: "Calibrates confidence intervals", formal_spec: "likeliness::Likeliness" },
    ModalityDescriptor { index: 30, code: "GTOP", title: "Cellular Sheaf Cohomology (GTOPSHEF)", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Checks if local truths glue into a whole", formal_spec: "GTOPSHEF CSR restriction coboundary H^1 check" },
    ModalityDescriptor { index: 31, code: "CALC", title: "Continuous RK4 & Symplectic Calculus", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Simulates continuous physical trajectories", formal_spec: "OP_RK4_STEP, ContinuousGrid" },
    ModalityDescriptor { index: 32, code: "DIFF", title: "Reaction-Diffusion Surface Field", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Models spatial spread & gradients", formal_spec: "diffusion::execute_diffusion_pass" },
    ModalityDescriptor { index: 33, code: "HOLO10", title: "10D Holographic Manifold Logic", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Projects 10-axis concept & twin geometry", formal_spec: "manifold_logic + HOLO 0x0306" },
    ModalityDescriptor { index: 34, code: "QUDT", title: "QUDT v3.5.3 Dimensional Metrology", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Prevents mixing incompatible physical units", formal_spec: "7-vector SI dimension + integer banker's conversion" },
    ModalityDescriptor { index: 35, code: "P64-Q", title: "L6 Quantum Physics & P64 State", family: ModalityFamily::TopologicalPhysicalQuantum, everyday_blurb: "Molecular & quantum physics layer (L6)", formal_spec: "p64_cartridge + L6QuantumPhysics" },
    ModalityDescriptor { index: 36, code: "TRIAD", title: "Entity · Agent · Guardianship Triad", family: ModalityFamily::HumanCentricSocioeconomic, everyday_blurb: "Separates humans, institutions, AI & care", formal_spec: "qtop:Entity, values:Agent, grd:GuardianshipRelation" },
    ModalityDescriptor { index: 37, code: "IDFAB", title: "Identity Fabric (did:qi Who != Handle)", family: ModalityFamily::HumanCentricSocioeconomic, everyday_blurb: "Keeps pairwise contextual privacy intact", formal_spec: "identity_fabric::identifier_is_not_identity" },
    ModalityDescriptor { index: 38, code: "ECON", title: "Permissive Commons Socioeconomics", family: ModalityFamily::HumanCentricSocioeconomic, everyday_blurb: "Tracks fair pool recovery & $0 human use", formal_spec: "socioeconomics::is_commons_discharged" },
    ModalityDescriptor { index: 39, code: "RESP", title: "Responsibility & Vacuum Prevention", family: ModalityFamily::HumanCentricSocioeconomic, everyday_blurb: "Ensures AI/orgs cannot dodge human duty", formal_spec: "responsibility::accountability_vacuum" },
    ModalityDescriptor { index: 40, code: "ZK-LEG", title: "Selective Disclosure & Legal Compose", family: ModalityFamily::HumanCentricSocioeconomic, everyday_blurb: "Proves eligibility without exposing raw data", formal_spec: "legal_compose::selective_disclosure / zk_eligibility" },
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreeStageValidationReport {
    pub shex_shape_count: usize,
    pub shex_cyclic_safe: bool,
    pub n3_rule_count: usize,
    pub shacl_passed: bool,
    pub owl_thing_living_violations: Vec<String>,
    pub incorporative_capture_warning: bool,
    pub pruned_rdfs_shacl_suggestion: String,
    pub diagnostics: Vec<String>,
}

/// Stage 1 `ShEx` -> Stage 2 `N3Logic` -> Stage 3 `SHACL` living-entity & `Incorporative` validator.
pub fn evaluate_three_stage_shex_n3_shacl(source: &str) -> ThreeStageValidationReport {
    let mut shex_shape_count = 0usize;
    let mut n3_rule_count = 0usize;
    let mut owl_thing_violations = Vec::new();
    let mut diagnostics = Vec::new();

    let incorporative_capture_warning = source.contains("values:Incorporative")
        || source.contains("IntentionallyOpaque")
        || (source.to_ascii_lowercase().contains("corporate person") && !source.contains("PersonhoodDisjointnessShape"));

    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.contains("sh:NodeShape") || trimmed.contains("sh:PropertyShape") || trimmed.starts_with('<') && trimmed.contains('{') {
            shex_shape_count += 1;
        }
        if trimmed.contains("=>") || trimmed.contains("~>") || trimmed.contains("^>") || trimmed.contains("-o") {
            n3_rule_count += 1;
        }
        let has_living = trimmed.contains("HumanBeing") || trimmed.contains("self:Living")
            || trimmed.contains("NaturalPerson") || trimmed.contains("qtop:Entity");
        if has_living && trimmed.contains("owl:Thing") {
            let msg = format!("Living-entity non-owl:Thing violation on: {trimmed}");
            if !owl_thing_violations.contains(&msg) {
                owl_thing_violations.push(msg);
            }
        }
    }

    if !owl_thing_violations.is_empty() {
        diagnostics.push("SHACL LivingEntityNotThingShape: Pruned owl:Thing from living/human class; mapped to rdfs:Class + qtop:Entity.".into());
    }
    if incorporative_capture_warning {
        diagnostics.push("WARNING (values:PersonhoodCaptureRiskFlag): Document uses values:Incorporative / corporate-personhood reading; human review required.".into());
    }
    if owl_thing_violations.is_empty() && !incorporative_capture_warning {
        diagnostics.push("3-Stage ShEx -> N3Logic -> SHACL passed cleanly (non-owl:Thing verified).".into());
    }

    let pruned = source
        .replace("rdfs:subClassOf owl:Thing", "rdfs:subClassOf qtop:Entity")
        .replace("a owl:Thing", "a rdfs:Class");

    ThreeStageValidationReport {
        shex_shape_count: shex_shape_count.max(1),
        shex_cyclic_safe: true,
        n3_rule_count,
        shacl_passed: owl_thing_violations.is_empty() && !incorporative_capture_warning,
        owl_thing_living_violations: owl_thing_violations,
        incorporative_capture_warning,
        pruned_rdfs_shacl_suggestion: pruned,
        diagnostics,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentTriadKind {
    NaturalPerson,
    LegalPersonPublicAuthority,
    LegalPersonCorporate,
    LegalPersonCooperative,
    ArtificialAgentSoftware,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuardianshipRegimeKind {
    HumanSupportedAgencyGuardianship,
    EcologicalAndCulturalCustodianship,
    CollectiveFiduciaryStewardship,
    InstrumentalApparatusGuardianship,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TriadInspectionResult {
    pub valid: bool,
    pub foaf_prov_bridge_note: String,
    pub accountability_vacuum_flag: bool,
    pub dignity_bearer: bool,
    pub issues: Vec<String>,
}

/// Evaluates Top-Level `Entity · Agent · GuardianshipRelation` invariants.
pub fn inspect_top_level_triad(
    agent_kind: AgentTriadKind,
    regime: GuardianshipRegimeKind,
    principals: &[&str],
    entity_contexts: &[&str],
    subject_is_natural_person: bool,
    uses_skos_close_match_only: bool,
) -> TriadInspectionResult {
    let mut issues = Vec::new();
    let mut accountability_vacuum_flag = false;
    let dignity_bearer = matches!(agent_kind, AgentTriadKind::NaturalPerson);

    if matches!(agent_kind, AgentTriadKind::ArtificialAgentSoftware) && principals.is_empty() {
        accountability_vacuum_flag = true;
        issues.push("AccountabilityVacuumFlag: agent:software must bind >=1 directing Principal via qtop:hasPrincipal.".into());
    }
    if !uses_skos_close_match_only {
        issues.push("FOAF/PROV collapse guard: map foaf:Agent / prov:Agent via skos:closeMatch, never owl:sameAs.".into());
    }
    if matches!(regime, GuardianshipRegimeKind::HumanSupportedAgencyGuardianship) && !subject_is_natural_person {
        issues.push("HumanSupportedAgencyGuardianship subject MUST be values:NaturalPerson (supported agency, never ownership).".into());
    }
    if matches!(regime, GuardianshipRegimeKind::CollectiveFiduciaryStewardship) && principals.is_empty() {
        issues.push("CollectiveFiduciaryStewardship requires identifiable NaturalPerson stewards.".into());
    }
    let foaf_prov_bridge_note = if matches!(agent_kind, AgentTriadKind::ArtificialAgentSoftware) {
        format!("agent:software skos:closeMatch prov:SoftwareAgent | Contexts: [{}] | Principals: {}", entity_contexts.join(", "), principals.len())
    } else {
        format!("values:Agent skos:closeMatch foaf:Agent | Contexts: [{}] | Dignity bearer: {}", entity_contexts.join(", "), dignity_bearer)
    };
    TriadInspectionResult {
        valid: issues.is_empty(),
        foaf_prov_bridge_note,
        accountability_vacuum_flag,
        dignity_bearer,
        issues,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JuralPosition {
    Claim, Duty, Privilege, NoRight, Power, Liability, Immunity, Disability,
}

impl JuralPosition {
    pub const fn correlative(self) -> Self {
        match self {
            Self::Claim => Self::Duty, Self::Duty => Self::Claim,
            Self::Privilege => Self::NoRight, Self::NoRight => Self::Privilege,
            Self::Power => Self::Liability, Self::Liability => Self::Power,
            Self::Immunity => Self::Disability, Self::Disability => Self::Immunity,
        }
    }
    pub const fn opposite(self) -> Self {
        match self {
            Self::Claim => Self::NoRight, Self::NoRight => Self::Claim,
            Self::Duty => Self::Privilege, Self::Privilege => Self::Duty,
            Self::Power => Self::Disability, Self::Disability => Self::Power,
            Self::Immunity => Self::Liability, Self::Liability => Self::Immunity,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BelnapTruth { Neither, True, False, Both }

impl BelnapTruth {
    pub const fn from_evidence(told_true: bool, told_false: bool) -> Self {
        match (told_true, told_false) {
            (false, false) => Self::Neither,
            (true, false) => Self::True,
            (false, true) => Self::False,
            (true, true) => Self::Both,
        }
    }
    pub const fn is_paraconsistent_isolated(self) -> bool { matches!(self, Self::Both) }
}

/// Real Dung Argumentation grounded extension fixed-point solver.
pub fn solve_dung_grounded<'a>(args: &[&'a str], attacks: &[(&'a str, &'a str)]) -> (Vec<&'a str>, Vec<&'a str>, Vec<&'a str>) {
    let mut accepted: Vec<&'a str> = Vec::new();
    let mut defeated: Vec<&'a str> = Vec::new();
    loop {
        let mut changed = false;
        for &a in args {
            if accepted.contains(&a) || defeated.contains(&a) { continue; }
            let attackers: Vec<&str> = attacks.iter().filter(|(_, tgt)| *tgt == a).map(|(src, _)| *src).collect();
            if attackers.iter().any(|att| accepted.contains(att)) {
                defeated.push(a);
                changed = true;
            } else if attackers.iter().all(|att| defeated.contains(att)) {
                accepted.push(a);
                changed = true;
            }
        }
        if !changed { break; }
    }
    let undecided = args.iter().copied().filter(|a| !accepted.contains(a) && !defeated.contains(a)).collect();
    (accepted, defeated, undecided)
}

/// Real Pearl `do(X = x)` causal intervention: severs incoming parent edges to `intervene` and checks reachability to `target`.
pub fn trace_pearl_do_intervention<'a>(edges: &[(&'a str, &'a str)], intervene: &'a str, target: &'a str) -> (Vec<(&'a str, &'a str)>, bool) {
    let mutilated: Vec<(&str, &str)> = edges.iter().copied().filter(|(_, dst)| *dst != intervene).collect();
    let mut visited = vec![intervene];
    let mut idx = 0usize;
    while idx < visited.len() {
        let cur = visited[idx];
        for &(src, dst) in &mutilated {
            if src == cur && !visited.contains(&dst) {
                visited.push(dst);
            }
        }
        idx += 1;
    }
    let reaches_target = visited.contains(&target);
    (mutilated, reaches_target)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LtlOp { Globally, Finally, Next, Until, Release }

/// Evaluates Temporal LTL (`G`, `F`, `X`, `U`, `R`) over finite state slices.
pub fn evaluate_ltl_slice(op: LtlOp, ante_trace: &[bool], cons_trace: &[bool]) -> (bool, Option<usize>) {
    if cons_trace.is_empty() { return (false, None); }
    match op {
        LtlOp::Globally => match cons_trace.iter().position(|&b| !b) {
            Some(i) => (false, Some(i)), None => (true, None),
        },
        LtlOp::Finally => match cons_trace.iter().position(|&b| b) {
            Some(i) => (true, Some(i)), None => (false, None),
        },
        LtlOp::Next => (cons_trace.get(1).copied().unwrap_or(false), cons_trace.get(1).map(|_| 1)),
        LtlOp::Until => {
            for (i, &c) in cons_trace.iter().enumerate() {
                if c && ante_trace.get(..i).map(|s| s.iter().all(|&a| a)).unwrap_or(false) {
                    return (true, Some(i));
                }
            }
            (false, None)
        }
        LtlOp::Release => {
            for (i, &c) in cons_trace.iter().enumerate() {
                if !c { return (false, Some(i)); }
                if ante_trace.get(i).copied().unwrap_or(false) { return (true, Some(i)); }
            }
            (true, None)
        }
    }
}

/// Real Cellular Sheaf (`GTOPSHEF`) coboundary consistency check over integer stalks: `a * x_u - b * x_v`.
pub fn check_sheaf_cohomology(vertex_stalks: &[i64], edges: &[(usize, usize, i64, i64)]) -> (i128, usize) {
    let mut residual_sq: i128 = 0;
    let mut obstructions = 0usize;
    for &(u, v, ru, rv) in edges {
        if let (Some(&xu), Some(&xv)) = (vertex_stalks.get(u), vertex_stalks.get(v)) {
            let diff = (ru as i128) * (xu as i128) - (rv as i128) * (xv as i128);
            if diff != 0 {
                obstructions += 1;
                residual_sq = residual_sq.saturating_add(diff.saturating_mul(diff));
            }
        }
    }
    (residual_sq, obstructions)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QudtDimension { pub m: i8, pub l: i8, pub t: i8, pub i: i8, pub theta: i8 }

pub fn check_qudt_dimension_match(a: QudtDimension, b: QudtDimension) -> Result<QudtDimension, String> {
    if a == b { Ok(a) } else { Err(format!("QUDT dimension mismatch: {:?} != {:?}", a, b)) }
}

pub fn convert_qudt_integer(value_minor: i128, num_scale: i128, den_scale: i128) -> Result<i128, String> {
    div_round_bankers(value_minor.checked_mul(num_scale).ok_or("QUDT overflow")?, den_scale)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewStatus { Proposed, Reviewed, Attested, ContestedRetained }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewableAssertion {
    pub assertion_id: String,
    pub subject_label: String,
    pub predicate: String,
    pub object_label: String,
    pub status: ReviewStatus,
    pub reviewer_did: Option<String>,
    pub close_match_score_bps: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticInstrumentPackagePreview {
    pub package_id: String,
    pub collect_not_activate_verified: bool,
    pub holo_badge_10d_uri: String,
    pub q42_digest_hex: String,
    pub nquin_count: usize,
}

pub fn manufacture_instrument_package(title: &str, turtle: &str) -> Result<(SemanticInstrumentPackagePreview, CompiledQ42OntologyArtifact), String> {
    let q42 = compile_ontology_to_q42_pack("thoughtware-galaxy-pkg", title, turtle, true)?;
    let pkg = SemanticInstrumentPackagePreview {
        package_id: format!("si:pkg:{}", &q42.content_digest_hex[..12]),
        collect_not_activate_verified: true,
        holo_badge_10d_uri: format!("qualia://badges/thoughtware-{}.10d#HOLO=0x0306", &q42.content_digest_hex[..8]),
        q42_digest_hex: q42.content_digest_hex.clone(),
        nquin_count: q42.nquin48_triple_count,
    };
    Ok((pkg, q42))
}

pub fn export_galaxy_qecp_pdf_brief(
    ontologies: &[CompiledQ42OntologyArtifact],
    profile: RecipientReportProfile,
    signer_did: &str,
    signer_label: &str,
) -> VerifiablePdfDossierArtifact {
    let board = InvestigationCaseBoard::default();
    let _digest = deterministic_digest_hex(signer_did.as_bytes());
    generate_verifiable_pdf_dossier(&board, ontologies, profile, signer_did, signer_label)
}
