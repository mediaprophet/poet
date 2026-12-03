//! `Q42LEX` v4 End-to-End UTF-8/UTF-16 + UAX #9 BiDi + HarfBuzz Script Metadata
//! & Unrecorded-Term Definitions (`SemanticModality`, `OntologicalGrapheme`, `TK`/`BC` Guards,
//! 60-Bit FNV-1a Token Minting) (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use serde::{Deserialize, Serialize};

pub use super::lexicon_engine::{
    GazetteerMatchHit, InternOutcome, LexiconInternerV4, LexiconRecognitionResult,
    UnrecordedLexiconEngine,
};

pub const LEX_MAGIC_V4: [u8; 8] = *b"Q42LEX\0\0";
pub const LEX_VERSION_V4: u64 = 4;
pub const LEX_TAG_STRING: u8 = 0x01;
pub const LEX_TAG_NAMESPACED: u8 = 0x04;
pub const TOKEN_60_MASK: u64 = 0x0FFF_FFFF_FFFF_FFFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BidiDirection {
    Ltr,
    Rtl,
    MixedBidi,
}

impl BidiDirection {
    pub fn as_css_dir(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
            Self::MixedBidi => "auto",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Ltr => "LTR",
            Self::Rtl => "RTL",
            Self::MixedBidi => "Mixed BiDi (UAX #9)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScriptFamily {
    Latin,
    Arabic,
    Hebrew,
    Cjk,
    Devanagari,
    Thai,
    Cyrillic,
    IndigenousOrthography,
    MultiScript,
}

impl ScriptFamily {
    pub fn harfbuzz_tag(self) -> &'static str {
        match self {
            Self::Latin => "latn",
            Self::Arabic => "arab",
            Self::Hebrew => "hebr",
            Self::Cjk => "hani",
            Self::Devanagari => "deva",
            Self::Thai => "thai",
            Self::Cyrillic => "cyrl",
            Self::IndigenousOrthography => "latn+diacritics/cans",
            Self::MultiScript => "DFLT+multi",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UtfAnalysisReport {
    pub utf8_byte_len: usize,
    pub utf16_unit_len: usize,
    pub scalar_count: usize,
    pub detected_bidi: BidiDirection,
    pub detected_script: ScriptFamily,
    pub harfbuzz_shaping_tag: String,
    pub bidi_runs: Vec<(String, BidiDirection)>,
    pub utf16_roundtrip_verified: bool,
}

fn is_rtl_scalar(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0590..=0x05FF | 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF
            | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF | 0x07C0..=0x07FF | 0x1E900..=0x1E95F
    )
}

fn classify_script_scalar(ch: char) -> Option<ScriptFamily> {
    let cp = ch as u32;
    if matches!(cp, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFEFF) {
        Some(ScriptFamily::Arabic)
    } else if (0x0590..=0x05FF).contains(&cp) {
        Some(ScriptFamily::Hebrew)
    } else if matches!(cp, 0x4E00..=0x9FFF | 0x3040..=0x30FF | 0xAC00..=0xD7AF) {
        Some(ScriptFamily::Cjk)
    } else if (0x0900..=0x097F).contains(&cp) {
        Some(ScriptFamily::Devanagari)
    } else if (0x0E00..=0x0E7F).contains(&cp) {
        Some(ScriptFamily::Thai)
    } else if (0x0400..=0x04FF).contains(&cp) {
        Some(ScriptFamily::Cyrillic)
    } else if matches!(cp, 0x1400..=0x167F | 0x014B | 0x1E3B | 0x1E6F | 0x1E0F | 0x1E49 | 0x014A | 0x0250..=0x02AF) {
        Some(ScriptFamily::IndigenousOrthography)
    } else if ch.is_alphabetic() {
        Some(ScriptFamily::Latin)
    } else {
        None
    }
}

/// Lossless UTF-8 / UTF-16 + UAX #9 BiDi + HarfBuzz script metadata analysis.
pub fn analyze_utf_and_bidi(text: &str) -> UtfAnalysisReport {
    let utf16_units: Vec<u16> = text.encode_utf16().collect();
    let utf16_roundtrip_verified = String::from_utf16(&utf16_units).ok().as_deref() == Some(text);
    let mut has_rtl = false;
    let mut has_ltr = false;
    let mut primary_script: Option<ScriptFamily> = None;
    let mut multi_script = false;
    let mut runs: Vec<(String, BidiDirection)> = Vec::new();
    let mut cur_run = String::new();
    let mut cur_dir = BidiDirection::Ltr;

    for ch in text.chars() {
        if let Some(sc) = classify_script_scalar(ch) {
            match primary_script {
                None => primary_script = Some(sc),
                Some(prev) if prev != sc => {
                    if (prev == ScriptFamily::Latin && sc == ScriptFamily::IndigenousOrthography)
                        || (prev == ScriptFamily::IndigenousOrthography && sc == ScriptFamily::Latin)
                    {
                        primary_script = Some(ScriptFamily::IndigenousOrthography);
                    } else {
                        multi_script = true;
                    }
                }
                _ => {}
            }
        }
        let ch_dir = if is_rtl_scalar(ch) {
            has_rtl = true;
            Some(BidiDirection::Rtl)
        } else if ch.is_alphanumeric() {
            has_ltr = true;
            Some(BidiDirection::Ltr)
        } else {
            None
        };
        if let Some(d) = ch_dir {
            if cur_run.is_empty() {
                cur_dir = d;
            } else if cur_dir != d {
                runs.push((core::mem::take(&mut cur_run), cur_dir));
                cur_dir = d;
            }
        }
        cur_run.push(ch);
    }
    if !cur_run.is_empty() {
        runs.push((cur_run, cur_dir));
    }

    let detected_bidi = match (has_ltr, has_rtl) {
        (true, true) => BidiDirection::MixedBidi,
        (false, true) => BidiDirection::Rtl,
        _ => BidiDirection::Ltr,
    };
    let detected_script = if multi_script {
        ScriptFamily::MultiScript
    } else {
        primary_script.unwrap_or(ScriptFamily::Latin)
    };
    UtfAnalysisReport {
        utf8_byte_len: text.len(),
        utf16_unit_len: utf16_units.len(),
        scalar_count: text.chars().count(),
        detected_bidi,
        detected_script,
        harfbuzz_shaping_tag: format!("hb:{} ({})", detected_script.harfbuzz_tag(), detected_bidi.label()),
        bidi_runs: runs,
        utf16_roundtrip_verified,
    }
}

/// Synth SVG vector glyph descriptor for visual/ceremonial/non-Unicode concepts (`OntologicalGrapheme`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OntologicalGrapheme {
    pub grapheme_id: String,
    pub title: String,
    pub svg_path_d: String,
    pub stroke_color: String,
    pub fill_color: String,
    pub view_box: String,
    pub symmetry_order: u8,
}

impl OntologicalGrapheme {
    pub fn to_svg_markup(&self) -> String {
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='{}' width='64' height='64' role='img' aria-label='{}'><rect width='64' height='64' rx='10' fill='{}'/><path d='{}' fill='none' stroke='{}' stroke-width='2.6' stroke-linecap='round' stroke-linejoin='round'/></svg>",
            self.view_box, self.title, self.fill_color, self.svg_path_d, self.stroke_color
        )
    }
}

/// Multi-modal signifier binding mirroring `qualiaDB`'s `query/lexicon.rs::SemanticModality`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SemanticModality {
    Text { surface_utf8: String, bcp47_locale: String, script: ScriptFamily, bidi: BidiDirection },
    PhoneticSchema { ipa_or_notation: String, prosody_notes: String },
    AudioHash { qac_container_uri: String, digest_hex: String, duration_ms: u32 },
    CeremonialVisual { description: String, grapheme: OntologicalGrapheme },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntensionalRelationKind {
    SkosBroader,
    SkosNarrower,
    SkosRelated,
    NonEquivalentContrast,
}

impl IntensionalRelationKind {
    pub fn predicate_iri(self) -> &'static str {
        match self {
            Self::SkosBroader => "skos:broader",
            Self::SkosNarrower => "skos:narrower",
            Self::SkosRelated => "skos:related",
            Self::NonEquivalentContrast => "lex:nonEquivalentToEnglish",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntensionalRelation {
    pub kind: IntensionalRelationKind,
    pub target_iri: String,
    pub target_label: String,
    pub note: String,
}

/// Compositional Semiotics 5-tuple context: `Meaning(e) = f(Element, Assembly, Jurisdiction, Epoch, Bearer)`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompositionalSemioticsContext {
    pub element: String,
    pub assembly: String,
    pub jurisdiction: String,
    pub epoch: String,
    pub bearer: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CustodianshipKind {
    OpenPermissiveCommons,
    TkAttribution,
    TkCommunityVoice,
    TkSacredOrRestricted,
    BcBioculturalProvenance,
    LivedExperienceCustody,
}

/// Traditional Knowledge (`TK`) / Biocultural (`BC`) / Lived-Experience custodianship guard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CulturalCustodianshipGuard {
    pub kind: CustodianshipKind,
    pub tk_bc_label_code: String,
    pub custodian_did: String,
    pub community_quorum_required: bool,
    pub allow_public_qcdn_mirror: bool,
    pub allow_external_llm_training: bool,
}

impl CulturalCustodianshipGuard {
    pub fn can_publish_to_public_commons(&self) -> bool {
        if matches!(self.kind, CustodianshipKind::TkSacredOrRestricted) {
            return false;
        }
        if self.community_quorum_required && !self.allow_public_qcdn_mirror {
            return false;
        }
        self.allow_public_qcdn_mirror
    }
}

/// Full definition of an unrecorded word, neologism, lived-experience term, or oral/Indigenous expression.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnrecordedTermDefinition {
    pub term_id: String,
    pub iri: String,
    pub canonical_label: String,
    pub modalities: Vec<SemanticModality>,
    pub relations: Vec<IntensionalRelation>,
    pub non_equivalence_note: String,
    pub compositional_context: CompositionalSemioticsContext,
    pub affect_grounding: String,
    pub virtual_property_condition: String,
    pub custodianship: CulturalCustodianshipGuard,
    pub token_60bit: u64,
    pub utf_report: UtfAnalysisReport,
}

/// Deterministic 60-bit FNV-1a token matching `qualia-core-db/src/query/lexicon.rs`.
#[inline]
pub fn generate_60bit_token(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash & TOKEN_60_MASK
}
