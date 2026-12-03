//! `Q42LEX` v4 Collision-Guarded 60-Bit Interner & Live Gazetteer / CML Recognition
//! Engine (`UnrecordedLexiconEngine`) (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::unrecorded_utf_lexicon::{
    analyze_utf_and_bidi, generate_60bit_token, CompositionalSemioticsContext,
    CulturalCustodianshipGuard, CustodianshipKind, IntensionalRelation, IntensionalRelationKind,
    OntologicalGrapheme, SemanticModality, UnrecordedTermDefinition, UtfAnalysisReport,
    LEX_MAGIC_V4, LEX_TAG_NAMESPACED, LEX_VERSION_V4, TOKEN_60_MASK,
};
use crate::wordnet_q42_ontology::{deterministic_digest_hex, map_text_to_wordnet_and_ontology_triples};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InternOutcome {
    New,
    Seen,
    Collision,
}

/// Collision-guarded 60-bit interner preserving colliding values without silent overwrite.
#[derive(Clone, Debug, Default)]
pub struct LexiconInternerV4 {
    primary: HashMap<u64, String>,
    collision_buckets: HashMap<u64, Vec<String>>,
}

impl LexiconInternerV4 {
    pub fn intern(&mut self, handle: u64, value: &str) -> InternOutcome {
        let masked = handle & TOKEN_60_MASK;
        match self.primary.get(&masked) {
            None => {
                self.primary.insert(masked, value.to_string());
                InternOutcome::New
            }
            Some(existing) if existing == value => InternOutcome::Seen,
            Some(existing) => {
                let bucket = self
                    .collision_buckets
                    .entry(masked)
                    .or_insert_with(|| vec![existing.clone()]);
                if !bucket.iter().any(|v| v == value) {
                    bucket.push(value.to_string());
                }
                InternOutcome::Collision
            }
        }
    }

    pub fn lookup_all(&self, handle: u64) -> Vec<&str> {
        let masked = handle & TOKEN_60_MASK;
        if let Some(bucket) = self.collision_buckets.get(&masked) {
            bucket.iter().map(|s| s.as_str()).collect()
        } else if let Some(v) = self.primary.get(&masked) {
            vec![v.as_str()]
        } else {
            Vec::new()
        }
    }

    /// Serializes entries into canonical `Q42LEX\0\0` v4 namespaced layout.
    pub fn serialize_q42lex_v4(&self) -> Result<Vec<u8>, String> {
        let mut sorted: BTreeMap<u64, &str> = BTreeMap::new();
        for (h, v) in &self.primary {
            sorted.insert(*h, v.as_str());
        }
        let entry_count = sorted.len() as u64;
        let strings_offset = 32u64 + entry_count * 16;
        let mut index = Vec::with_capacity(sorted.len() * 16);
        let mut blob = Vec::new();
        for (h, text) in sorted {
            if text.len() > u16::MAX as usize {
                return Err("Q42LEX v4 entry exceeds 65535 bytes".into());
            }
            let off = blob.len() as u64;
            blob.push(LEX_TAG_NAMESPACED);
            blob.extend_from_slice(&0u16.to_le_bytes());
            blob.extend_from_slice(&(text.len() as u16).to_le_bytes());
            blob.extend_from_slice(text.as_bytes());
            index.extend_from_slice(&h.to_le_bytes());
            index.extend_from_slice(&off.to_le_bytes());
        }
        let mut out = Vec::with_capacity(32 + index.len() + blob.len());
        out.extend_from_slice(&LEX_MAGIC_V4);
        out.extend_from_slice(&entry_count.to_le_bytes());
        out.extend_from_slice(&strings_offset.to_le_bytes());
        out.extend_from_slice(&LEX_VERSION_V4.to_le_bytes());
        out.extend_from_slice(&index);
        out.extend_from_slice(&blob);
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GazetteerMatchHit {
    pub term_id: String,
    pub surface_matched: String,
    pub iri: String,
    pub token_60bit: u64,
    pub tk_bc_guard: String,
    pub bidi_label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LexiconRecognitionResult {
    pub utf_report: UtfAnalysisReport,
    pub unrecorded_hits: Vec<GazetteerMatchHit>,
    pub wordnet_synset_hits: usize,
    pub cml_annotated_markup: String,
    pub generated_n3: String,
}

/// Live Unrecorded-Term Studio, `Q42LEX` v4 Interner & Gazetteer/CML Recognition Engine.
#[derive(Clone, Debug)]
pub struct UnrecordedLexiconEngine {
    pub terms: Vec<UnrecordedTermDefinition>,
    pub interner: LexiconInternerV4,
}

impl Default for UnrecordedLexiconEngine {
    fn default() -> Self {
        let mut engine = Self {
            terms: Vec::new(),
            interner: LexiconInternerV4::default(),
        };
        let seeds = [
            (
                "thoughtware", "https://ns.webcivics.net/lex/thoughtware", "en-AU",
                "/ˈθɔːtwɛə/", "Living semantic, deontic, and holographic knowledge fabric operated by natural persons.",
                "Not proprietary software or passive ontology files; active human-centred reasoning space.",
                CustodianshipKind::OpenPermissiveCommons, "PC-OPEN", true,
                "M12 32 C20 12, 44 12, 52 32 C44 52, 20 52, 12 32 Z M32 16 L32 48 M20 32 L44 32",
            ),
            (
                "garma", "https://ns.webcivics.net/lex/yolngu/garma", "yol-AU",
                "/ˈɡaɾma/", "Open ceremonial meeting ground where distinct peoples meet safely to learn and agree together.",
                "Cannot be flattened into English 'conference' or 'workshop'; binds mutual respect and Country custodianship.",
                CustodianshipKind::TkAttribution, "TK A", false,
                "M16 44 Q32 14 48 44 M20 44 L44 44 M32 18 L32 28",
            ),
            (
                "ملاذ آمن", "https://ns.webcivics.net/lex/ar/maladh-amin", "ar",
                "/ma.laːð ˈʔaː.min/", "Trauma-informed sanctuary refuge safeguarding dignity, privacy, and safe shelter.",
                "Richer than bare 'shelter'; carries inviolable sanctuary hospitality and moral safety.",
                CustodianshipKind::LivedExperienceCustody, "LE-SAFE", true,
                "M14 46 L14 26 L32 14 L50 26 L50 46 Z M26 46 L26 33 L38 33 L38 46",
            ),
            (
                "sensory-overload threshold", "https://ns.webcivics.net/lex/lived/sensory-threshold", "en-AU",
                "/ˈsɛnsəɹi ˈəʊvələʊd ˈθɹɛʃhəʊld/", "Lived neurological limit beyond which coercive bright/loud intake breaches functional access.",
                "Not 'unwillingness' or 'non-compliance'; physiological accommodation trigger under UN CRPD.",
                CustodianshipKind::LivedExperienceCustody, "CRPD-ACCOM", true,
                "M10 32 Q21 16 32 32 T54 32 M10 42 L54 42",
            ),
        ];
        for (idx, (surf, iri, bcp, ipa, defn, non_eq, ck, code, pub_ok, svg_d)) in seeds.into_iter().enumerate() {
            let _ = engine.mint_unrecorded_term(
                &format!("TERM-SEED-{:02}", idx + 1), surf, bcp, iri, ipa, defn, non_eq,
                "https://ns.webcivics.net/values/Sanctuary", "Sanctuary & Human Dignity",
                svg_d, ck, code, "did:qi:sanctuary:steward", pub_ok,
            );
        }
        engine
    }
}

impl UnrecordedLexiconEngine {
    #[allow(clippy::too_many_arguments)]
    pub fn mint_unrecorded_term(
        &mut self,
        term_id: &str,
        surface_utf8: &str,
        bcp47_locale: &str,
        iri: &str,
        ipa: &str,
        definition_note: &str,
        non_equivalence_note: &str,
        broader_iri: &str,
        broader_label: &str,
        svg_path_d: &str,
        custodianship_kind: CustodianshipKind,
        tk_bc_code: &str,
        custodian_did: &str,
        allow_public_mirror: bool,
    ) -> Result<(u64, InternOutcome, String), String> {
        let surf = surface_utf8.trim();
        if surf.is_empty() {
            return Err("Surface UTF-8 expression cannot be empty".into());
        }
        if non_equivalence_note.trim().is_empty() {
            return Err("Explicit non-equivalence / intensional grounding note is required".into());
        }
        let utf_report = analyze_utf_and_bidi(surf);
        let token = generate_60bit_token(surf.as_bytes());
        let intern_outcome = self.interner.intern(token, surf);
        let qac_digest = deterministic_digest_hex(format!("audio:{surf}:{ipa}").as_bytes());
        let grapheme = OntologicalGrapheme {
            grapheme_id: format!("GR-{term_id}"),
            title: format!("Grapheme for {surf}"),
            svg_path_d: if svg_path_d.trim().is_empty() {
                "M16 32 A16 16 0 1 0 48 32 A16 16 0 1 0 16 32".into()
            } else {
                svg_path_d.trim().into()
            },
            stroke_color: "#0ea5e9".into(),
            fill_color: "#0f172a".into(),
            view_box: "0 0 64 64".into(),
            symmetry_order: 2,
        };
        let def = UnrecordedTermDefinition {
            term_id: term_id.trim().to_string(),
            iri: iri.trim().to_string(),
            canonical_label: surf.to_string(),
            modalities: vec![
                SemanticModality::Text {
                    surface_utf8: surf.to_string(), bcp47_locale: bcp47_locale.trim().to_string(),
                    script: utf_report.detected_script, bidi: utf_report.detected_bidi,
                },
                SemanticModality::PhoneticSchema {
                    ipa_or_notation: ipa.trim().to_string(), prosody_notes: definition_note.trim().to_string(),
                },
                SemanticModality::AudioHash {
                    qac_container_uri: format!("qac://lex/{term_id}.qac"), digest_hex: qac_digest, duration_ms: 1_240,
                },
                SemanticModality::CeremonialVisual { description: definition_note.trim().to_string(), grapheme },
            ],
            relations: vec![
                IntensionalRelation {
                    kind: IntensionalRelationKind::SkosBroader, target_iri: broader_iri.trim().into(),
                    target_label: broader_label.trim().into(), note: definition_note.trim().into(),
                },
                IntensionalRelation {
                    kind: IntensionalRelationKind::NonEquivalentContrast, target_iri: "lex:EnglishFlatGloss".into(),
                    target_label: "Lossy English Equivalence Guard".into(), note: non_equivalence_note.trim().into(),
                },
            ],
            non_equivalence_note: non_equivalence_note.trim().into(),
            compositional_context: CompositionalSemioticsContext {
                element: surf.into(), assembly: "ThoughtwareGalaxy".into(), jurisdiction: bcp47_locale.into(),
                epoch: "2026".into(), bearer: custodian_did.into(),
            },
            affect_grounding: format!("self:Affect — {definition_note}"),
            virtual_property_condition: format!("{{ ?x lex:utterance \"{surf}\" }} => {{ ?x lex:concept <{iri}> }} ."),
            custodianship: CulturalCustodianshipGuard {
                kind: custodianship_kind, tk_bc_label_code: tk_bc_code.into(), custodian_did: custodian_did.into(),
                community_quorum_required: matches!(
                    custodianship_kind,
                    CustodianshipKind::TkAttribution
                        | CustodianshipKind::TkCommunityVoice
                        | CustodianshipKind::TkSacredOrRestricted
                        | CustodianshipKind::BcBioculturalProvenance
                ),
                allow_public_qcdn_mirror: allow_public_mirror
                    && !matches!(custodianship_kind, CustodianshipKind::TkSacredOrRestricted),
                allow_external_llm_training: false,
            },
            token_60bit: token,
            utf_report,
        };
        self.terms.retain(|t| t.term_id != def.term_id);
        self.terms.push(def);
        let q42lex_bytes = self.interner.serialize_q42lex_v4()?;
        Ok((token, intern_outcome, deterministic_digest_hex(&q42lex_bytes)))
    }

    pub fn recognise_text_and_cml(&self, input_text: &str) -> LexiconRecognitionResult {
        let utf_report = analyze_utf_and_bidi(input_text);
        let wn = map_text_to_wordnet_and_ontology_triples(input_text);
        let mut hits = Vec::new();
        let mut cml = input_text.to_string();
        let mut n3 = String::from("@prefix lex: <https://ns.webcivics.net/lex/> .\n@prefix tk: <https://localcontexts.org/labels/> .\n\n");
        let lower_input = input_text.to_lowercase();

        for term in &self.terms {
            let needle = term.canonical_label.to_lowercase();
            if !needle.is_empty() && (input_text.contains(&term.canonical_label) || lower_input.contains(&needle)) {
                hits.push(GazetteerMatchHit {
                    term_id: term.term_id.clone(), surface_matched: term.canonical_label.clone(),
                    iri: term.iri.clone(), token_60bit: term.token_60bit,
                    tk_bc_guard: term.custodianship.tk_bc_label_code.clone(),
                    bidi_label: term.utf_report.detected_bidi.label().into(),
                });
                let tag = format!(
                    "<cml:ConceptRef iri='{}' token60='0x{:015x}' tk='{}'>{}</cml:ConceptRef>",
                    term.iri, term.token_60bit, term.custodianship.tk_bc_label_code, term.canonical_label
                );
                if cml.contains(&term.canonical_label) {
                    cml = cml.replacen(&term.canonical_label, &tag, 1);
                } else {
                    cml.push_str(&format!(" {tag}"));
                }
                n3.push_str(&format!(
                    "<{}> lex:token60 \"0x{:015x}\" ; tk:label \"{}\" .\n",
                    term.iri, term.token_60bit, term.custodianship.tk_bc_label_code
                ));
            }
        }
        LexiconRecognitionResult {
            utf_report,
            unrecorded_hits: hits,
            wordnet_synset_hits: wn.matched_synsets.len(),
            cml_annotated_markup: cml,
            generated_n3: n3,
        }
    }
}
