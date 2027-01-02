// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

//! Fail-closed v1.9 validation and deterministic N3/Turtle emission for
//! `InfosphereStudioState` (`WP-V19-05`).

use super::model::{
    InfosphereStudioState, InfosphereValidationIssue, InfosphereValidationReport,
};
use std::fmt::Write as _;

impl InfosphereStudioState {
    /// Fail-closed v1.9 validation against `v19-shacl-shapes.n3` and human-rights guardrails.
    pub fn validate(&self) -> InfosphereValidationReport {
        let mut issues = Vec::new();

        // 1. UtteranceContextFrame completeness
        if self.utterance_frame.language_tag.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "UTTERANCE_MISSING_LANGUAGE_TAG",
                field: "utterance_frame.language_tag",
                message: "qctx:UtteranceContextFrame requires a non-empty BCP-47 language tag.".into(),
            });
        }
        if self.utterance_frame.temporal_epoch.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "UTTERANCE_MISSING_TEMPORAL_EPOCH",
                field: "utterance_frame.temporal_epoch",
                message: "qctx:UtteranceContextFrame requires a temporal epoch or interval.".into(),
            });
        }
        if self.utterance_frame.geographic_locus.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "UTTERANCE_MISSING_GEOGRAPHIC_LOCUS",
                field: "utterance_frame.geographic_locus",
                message: "qctx:UtteranceContextFrame requires a geographic locus.".into(),
            });
        }

        // 2. JurisdictionalLayer statute link integrity
        for interp in &self.jurisdictional_layer.interpretations {
            if !self.jurisdictional_layer.enactments.is_empty()
                && !self
                    .jurisdictional_layer
                    .enactments
                    .iter()
                    .any(|e| e.id == interp.construes_statute_id)
            {
                issues.push(InfosphereValidationIssue {
                    code: "JURISDICTION_DANGLING_STATUTE_LINK",
                    field: "jurisdictional_layer.interpretations",
                    message: format!(
                        "JudicialInterpretation '{}' references unknown statute '{}'.",
                        interp.id, interp.construes_statute_id
                    ),
                });
            }
        }

        // 3. HolisticPraxisShape (poiesis:HolisticPraxisConcept)
        if self.holistic_praxis.living_organism_uris.is_empty()
            || self
                .holistic_praxis
                .living_organism_uris
                .iter()
                .all(|u| u.trim().is_empty())
        {
            issues.push(InfosphereValidationIssue {
                code: "PRAXIS_MISSING_ORGANISM",
                field: "holistic_praxis.living_organism_uris",
                message: "poiesis:HolisticPraxisConcept requires >= 1 living organism URI.".into(),
            });
        }
        if self.holistic_praxis.anatomical_part.trim().is_empty()
            || self.holistic_praxis.matter_interaction_id.trim().is_empty()
            || self.holistic_praxis.embodied_action_weave_id.trim().is_empty()
            || self.holistic_praxis.provenance_q42_uri.trim().is_empty()
        {
            issues.push(InfosphereValidationIssue {
                code: "PRAXIS_INCOMPLETE_FIVE_PART_CONTRACT",
                field: "holistic_praxis",
                message: "poiesis:HolisticPraxisConcept requires anatomical part, .m64 interaction, embodied CTH action Weave, and .q42 provenance.".into(),
            });
        }

        // 4. CreativeWorkFootingShape (strictly requires qdb:epistemicModality)
        if self.creative_work.epistemic_modality.is_none() {
            issues.push(InfosphereValidationIssue {
                code: "CREATIVE_WORK_MISSING_EPISTEMIC_MODALITY",
                field: "creative_work.epistemic_modality",
                message: "poiesis:CreativeWork fails closed without an explicit qdb:epistemicModality separate from craft form and genre.".into(),
            });
        }
        if self.creative_work.title.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "CREATIVE_WORK_MISSING_TITLE",
                field: "creative_work.title",
                message: "poiesis:CreativeWork requires dcterms:title.".into(),
            });
        }
        if self.creative_work.prov_was_attributed_to.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "CREATIVE_WORK_MISSING_ATTRIBUTION",
                field: "creative_work.prov_was_attributed_to",
                message: "poiesis:CreativeWork requires prov:wasAttributedTo.".into(),
            });
        }
        if self.creative_work.license_uri.trim().is_empty() {
            issues.push(InfosphereValidationIssue {
                code: "CREATIVE_WORK_MISSING_LICENSE",
                field: "creative_work.license_uri",
                message: "poiesis:CreativeWork requires dcterms:license (PC-PAYDOWN-1.0 / ODRL footing).".into(),
            });
        }

        // 5. qtool ServiceCorrespondenceIntegrityShape & SupportiveToolSuitabilityShape
        if self.tool_disclosure.agent_assisted_draft {
            if !self.tool_disclosure.disclosed_agent_involvement {
                issues.push(InfosphereValidationIssue {
                    code: "TOOL_DISCLOSURE_STRIPPED",
                    field: "tool_disclosure.disclosed_agent_involvement",
                    message: "Fail-closed: agent-assisted drafts MUST keep qtool:disclosedAgentInvolvement = true.".into(),
                });
            }
            if self.tool_disclosure.associated_agent_uri.trim().is_empty() {
                issues.push(InfosphereValidationIssue {
                    code: "TOOL_MISSING_ASSOCIATED_AGENT",
                    field: "tool_disclosure.associated_agent_uri",
                    message: "Agent-assisted drafts require prov:wasAssociatedWith.".into(),
                });
            }
            if self.tool_disclosure.charter_id.trim().is_empty()
                || self.tool_disclosure.mandated_purpose_scope.trim().is_empty()
            {
                issues.push(InfosphereValidationIssue {
                    code: "TOOL_MISSING_PURPOSE_CHARTER",
                    field: "tool_disclosure.charter_id",
                    message: "Agent-assisted drafts require a qtool:PurposeLimitationCharter and mandatedPurposeScope.".into(),
                });
            }
        }
        if !self.tool_disclosure.preserves_human_discretion {
            issues.push(InfosphereValidationIssue {
                code: "TOOL_HUMAN_DISCRETION_VIOLATED",
                field: "tool_disclosure.preserves_human_discretion",
                message: "qtool:preservesHumanDiscretion MUST remain true.".into(),
            });
        }
        if self.tool_disclosure.adversarial_provocation_detected {
            issues.push(InfosphereValidationIssue {
                code: "TOOL_ADVERSARIAL_PROVOCATION",
                field: "tool_disclosure.adversarial_provocation_detected",
                message: "qtool:employsAdversarialProvocationElicitation is strictly prohibited (emits qdb:ForensicHarmRecord).".into(),
            });
        }
        if self.tool_disclosure.extracts_behavioral_qualia_score {
            issues.push(InfosphereValidationIssue {
                code: "QUALIA_BEHAVIORAL_EXTRACTION",
                field: "tool_disclosure.extracts_behavioral_qualia_score",
                message: "qqualia:extractsBehavioralScoreFromQualia is strictly prohibited.".into(),
            });
        }

        // 6. Anti-owl:Thing / anti-owl:sameAs / human-rights vocabulary guard across authored text
        let authored_text = format!(
            "{} {} {} {} {}",
            self.utterance_frame.sense_definition,
            self.holistic_praxis.human_centric_name,
            self.holistic_praxis.embodied_action_weave_definition,
            self.creative_work.title,
            self.tool_disclosure.mandated_purpose_scope
        );
        let lower = authored_text.to_ascii_lowercase();
        if lower.contains("owl:thing") || lower.contains("owl:sameas") {
            issues.push(InfosphereValidationIssue {
                code: "FORBIDDEN_OWL_REDUCTION",
                field: "authored_text",
                message: "v1.9 prohibits owl:Thing and owl:sameAs; use RDFS, SHACL, and directional qrel:* predicates.".into(),
            });
        }
        if lower.contains(concat!("sovere", "ign")) {
            issues.push(InfosphereValidationIssue {
                code: "FORBIDDEN_VOCABULARY",
                field: "authored_text",
                message: "Use human-rights agreement vocabulary (human dignity, human agency, fiduciary, guardianship).".into(),
            });
        }

        InfosphereValidationReport {
            valid: issues.is_empty(),
            issues,
        }
    }

    /// Emits deterministic v1.9 N3/Turtle only when fail-closed `validate()` succeeds.
    pub fn to_v19_n3(&self) -> Result<String, Vec<InfosphereValidationIssue>> {
        let report = self.validate();
        if !report.valid {
            return Err(report.issues);
        }
        Ok(self.render_v19_n3_body())
    }

    /// Live inspector preview; prefixes a fail-closed warning banner if validation fails.
    pub fn to_v19_n3_preview(&self) -> String {
        let report = self.validate();
        if report.valid {
            self.render_v19_n3_body()
        } else {
            let mut out =
                String::from("# FAIL-CLOSED: Resolve validation issues before sealing to .q42\n");
            for issue in &report.issues {
                let _ = writeln!(out, "#   [{}] {}: {}", issue.code, issue.field, issue.message);
            }
            out.push('\n');
            out.push_str(&self.render_v19_n3_body());
            out
        }
    }

    fn render_v19_n3_body(&self) -> String {
        let mut s = String::with_capacity(2048);
        s.push_str("@prefix rdf:     <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .\n");
        s.push_str("@prefix rdfs:    <http://www.w3.org/2000/01/rdf-schema#> .\n");
        s.push_str("@prefix xsd:     <http://www.w3.org/2001/XMLSchema#> .\n");
        s.push_str("@prefix skos:    <http://www.w3.org/2004/02/skos/core#> .\n");
        s.push_str("@prefix dcterms: <http://purl.org/dc/terms/> .\n");
        s.push_str("@prefix prov:    <http://www.w3.org/ns/prov#> .\n");
        s.push_str("@prefix odrl:    <http://www.w3.org/ns/odrl/2/> .\n");
        s.push_str("@prefix qrel:    <https://ns.civics.au/qualiadb/relations#> .\n");
        s.push_str("@prefix qctx:    <https://ns.civics.au/qualiadb/infosphere-layers#> .\n");
        s.push_str("@prefix qjur:    <https://ns.civics.au/qualiadb/jurisprudence#> .\n");
        s.push_str("@prefix qlex:    <https://ns.civics.au/qualiadb/lexicon#> .\n");
        s.push_str("@prefix qqualia: <https://ns.civics.au/qualiadb/relational-qualia#> .\n");
        s.push_str("@prefix qtool:   <https://ns.civics.au/qualiadb/tool-modality#> .\n");
        s.push_str("@prefix qdb:     <https://ns.civics.au/qualiadb/core#> .\n");
        s.push_str("@prefix poiesis: <https://ns.civics.au/qualia-poiesis/biosphere-techne#> .\n");
        s.push_str("@prefix qfmt:    <https://ns.civics.au/qualiadb/formats#> .\n\n");

        // 1. UtteranceContextFrame + ContextualLexicalSense + optional LexicalFossilization
        let uf = &self.utterance_frame;
        let _ = writeln!(s, "{} a qctx:UtteranceContextFrame ;", fmt_ref(&uf.id));
        let _ = writeln!(s, "    qctx:orthographicToken \"{}\" ;", esc(&uf.orthographic_token));
        let _ = writeln!(s, "    qctx:languageTag \"{}\" ;", esc(&uf.language_tag));
        let _ = writeln!(s, "    qctx:temporalValidityInterval \"{}\" ;", esc(&uf.temporal_epoch));
        let _ = writeln!(s, "    qctx:geographicLocus \"{}\" ;", esc(&uf.geographic_locus));
        let _ = writeln!(s, "    qctx:mediumClass \"{}\" ;", esc(&uf.medium_class));
        let _ = writeln!(s, "    qctx:genealogicalVernacular \"{}\" ;", esc(&uf.genealogical_vernacular));
        let _ = writeln!(s, "    qrel:contextualSenseInLayer {} .\n", fmt_ref(&uf.contextual_sense_uri));

        let _ = writeln!(s, "{} a qctx:ContextualLexicalSense ;", fmt_ref(&uf.contextual_sense_uri));
        let _ = writeln!(s, "    qctx:orthographicToken \"{}\" ;", esc(&uf.orthographic_token));
        let _ = writeln!(s, "    qctx:languageTag \"{}\" ;", esc(&uf.language_tag));
        let _ = writeln!(s, "    skos:definition \"{}\"@en ", esc(&uf.sense_definition));
        if !uf.conflation_hazard_with.is_empty() {
            let hazards: Vec<String> = uf.conflation_hazard_with.iter().map(|h| fmt_ref(h)).collect();
            let _ = writeln!(s, "    ; qrel:conflationHazardWith {} .\n", hazards.join(" , "));
        } else {
            s.push_str(".\n\n");
        }

        if let Some(foss) = &self.lexical_fossilization {
            let _ = writeln!(s, "{} a qctx:LexicalFossilization ;", fmt_ref(&foss.id));
            let _ = writeln!(s, "    qctx:crystallizedEpoch \"{}\" ;", esc(&foss.crystallized_epoch));
            let _ = writeln!(s, "    qctx:geographicLocus \"{}\" ;", esc(&foss.geographic_locus));
            let _ = writeln!(s, "    qctx:preservedHistoricalSense {} .\n", fmt_ref(&foss.preserved_historical_sense));

            let _ = writeln!(s, "{} a poiesis:EngineeredTwin ;", fmt_ref(&foss.artifact_uri));
            let _ = writeln!(s, "    qlex:humanCentricName \"{}\"@en ;", esc(&foss.human_centric_name));
            let _ = writeln!(s, "    qctx:exhibitsLexicalFossilization {} .\n", fmt_ref(&foss.id));
        }

        // 2. JurisdictionalLayer
        let jl = &self.jurisdictional_layer;
        let _ = writeln!(s, "{} a qjur:JurisdictionalLayer ;", fmt_ref(&jl.id));
        let _ = writeln!(s, "    dcterms:title \"{}\"@en ;", esc(&jl.title));
        let _ = writeln!(s, "    qjur:governedByPlaceHistory {} .\n", fmt_ref(&jl.governed_by_place_history_uri));
        for e in &jl.enactments {
            let _ = writeln!(s, "{} a qjur:LegislativeEnactment ;", fmt_ref(&e.id));
            let _ = writeln!(s, "    dcterms:title \"{}\"@en ;", esc(&e.citation));
            let _ = writeln!(s, "    qctx:geographicLocus \"{}\" ;", esc(&e.jurisdiction_locus));
            let _ = writeln!(s, "    qctx:temporalValidityInterval \"{}\" ;", esc(&e.enacted_epoch));
            let _ = writeln!(s, "    qjur:governedByPlaceHistory {} .\n", fmt_ref(&e.governed_place_uri));
        }
        for j in &jl.interpretations {
            let _ = writeln!(s, "{} a qjur:JudicialInterpretation ;", fmt_ref(&j.id));
            let _ = writeln!(s, "    dcterms:title \"{}\"@en ;", esc(&j.case_citation));
            let _ = writeln!(s, "    dcterms:creator \"{}\" ;", esc(&j.court_or_tribunal));
            let _ = writeln!(s, "    qctx:temporalValidityInterval \"{}\" ;", esc(&j.decided_epoch));
            let _ = writeln!(s, "    qjur:construesStatute {} ;", fmt_ref(&j.construes_statute_id));
            let _ = writeln!(s, "    skos:definition \"{}\"@en .\n", esc(&j.holding_summary));
        }

        // 3. HolisticPraxisConcept
        let hp = &self.holistic_praxis;
        let _ = writeln!(s, "{} a qfmt:M64_MatterRecord ;", fmt_ref(&hp.matter_interaction_id));
        let _ = writeln!(s, "    qdb:activeCompounds \"{}\" ;", esc(&hp.active_compounds));
        let _ = writeln!(s, "    qdb:reagentMedium \"{}\" ;", esc(&hp.reagent_medium));
        let _ = writeln!(s, "    qdb:emergentPhysicalState \"{}\" .\n", esc(&hp.emergent_physical_state));

        let _ = writeln!(s, "{} a qdb:CausalTemporalWeave ;", fmt_ref(&hp.embodied_action_weave_id));
        let _ = writeln!(s, "    skos:definition \"{}\"@en .\n", esc(&hp.embodied_action_weave_definition));

        let _ = writeln!(s, "{} a poiesis:HolisticPraxisConcept ;", fmt_ref(&hp.id));
        let _ = writeln!(s, "    qlex:humanCentricName \"{}\"@en ;", esc(&hp.human_centric_name));
        if !hp.recorded_custodial_lexemes.is_empty() {
            let lex: Vec<String> = hp.recorded_custodial_lexemes.iter().map(|l| format!("\"{}\"", esc(l))).collect();
            let _ = writeln!(s, "    poiesis:recordedCustodialLexemes {} ;", lex.join(" , "));
        }
        let orgs: Vec<String> = hp.living_organism_uris.iter().map(|u| fmt_ref(u)).collect();
        let _ = writeln!(s, "    poiesis:involvesLivingOrganism {} ;", orgs.join(" , "));
        let _ = writeln!(s, "    poiesis:utilizesAnatomicalPart \"{}\" ;", esc(&hp.anatomical_part));
        let _ = writeln!(s, "    poiesis:biochemicalMatterInteraction {} ;", fmt_ref(&hp.matter_interaction_id));
        let _ = writeln!(s, "    poiesis:embodiedActionWeave {} ;", fmt_ref(&hp.embodied_action_weave_id));
        let _ = writeln!(s, "    qdb:hasProvenanceNquin {} .\n", fmt_ref(&hp.provenance_q42_uri));

        // 4. CreativeWorkMeta
        let cw = &self.creative_work;
        let _ = writeln!(s, "{} a poiesis:CreativeWork ;", fmt_ref(&cw.work_id));
        let _ = writeln!(s, "    dcterms:title \"{}\"@en ;", esc(&cw.title));
        let _ = writeln!(s, "    prov:wasAttributedTo {} ;", fmt_ref(&cw.prov_was_attributed_to));
        if let Some(modality) = cw.epistemic_modality {
            let _ = writeln!(s, "    qdb:epistemicModality {} ;", modality.curie());
        }
        let _ = writeln!(s, "    poiesis:hasArtisticCraftForm {} ;", cw.artistic_craft_form.curie());
        let _ = writeln!(s, "    poiesis:hasNarrativeGenre {} ;", cw.narrative_genre.curie());
        let _ = writeln!(s, "    dcterms:license {} ;", fmt_ref(&cw.license_uri));
        let _ = writeln!(s, "    odrl:hasPolicy {} ", fmt_ref(&cw.paydown_status.odrl_policy_uri));
        if cw.protect_correspondence_policy {
            s.push_str(", poiesis:CorrespondenceAuthorialProtectionPolicy .\n\n");
        } else {
            s.push_str(".\n\n");
        }
        let _ = writeln!(
            s,
            "{} a poiesis:NarrativeGenre ; skos:inScheme poiesis:NarrativeGenreScheme .\n",
            cw.narrative_genre.curie()
        );

        // 5. ToolDisclosureState
        let td = &self.tool_disclosure;
        let _ = writeln!(s, "{} a qtool:PurposeLimitationCharter ;", fmt_ref(&td.charter_id));
        let _ = writeln!(s, "    qtool:mandatedPurposeScope {} ;", fmt_ref(&td.mandated_purpose_scope));
        let _ = writeln!(s, "    qtool:interactionPosture \"{}\" ;", esc(&td.interaction_posture));
        let _ = writeln!(s, "    qtool:preservesHumanDiscretion {} .\n", td.preserves_human_discretion);

        if td.agent_assisted_draft {
            let _ = writeln!(s, "{} a qtool:PurposeBoundedServiceActivity ;", fmt_ref(&td.activity_id));
            let _ = writeln!(s, "    qtool:disclosedAgentInvolvement {} ;", td.disclosed_agent_involvement);
            let _ = writeln!(s, "    prov:wasAssociatedWith {} ;", fmt_ref(&td.associated_agent_uri));
            let _ = writeln!(s, "    odrl:hasPolicy {} .\n", fmt_ref(&td.charter_id));
        }

        s
    }
}

fn esc(raw: &str) -> String {
    raw.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn fmt_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('<') && trimmed.ends_with('>') {
        trimmed.to_string()
    } else if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("urn:")
        || trimmed.starts_with("did:")
    {
        format!("<{trimmed}>")
    } else {
        trimmed.to_string()
    }
}
