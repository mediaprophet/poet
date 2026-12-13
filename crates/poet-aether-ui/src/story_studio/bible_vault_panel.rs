//! Story Bible `.q42` Vault Panel (`CharacterSpec` QECP Consent + `.emf` `StyleBibleSpec`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudioCharacterCard {
    pub character_id: String,
    pub display_name: String,
    pub depicts_living_natural_person: bool,
    pub qecp_ed25519_verified: bool,
    pub qecp_ml_dsa_87_verified: bool,
    pub qecp_bundle_fingerprint_hex: Option<String>,
    pub consent_revoked: bool,
}

impl StudioCharacterCard {
    pub fn consent_admitted(&self) -> bool {
        if !self.depicts_living_natural_person {
            return true;
        }
        let fp_ok = match &self.qecp_bundle_fingerprint_hex {
            Some(fp) => fp.len() == 64 && fp.bytes().all(|b| b.is_ascii_hexdigit()),
            None => true,
        };
        self.qecp_ed25519_verified && self.qecp_ml_dsa_87_verified && fp_ok && !self.consent_revoked
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudioStyleEmfCard {
    pub style_id: String,
    pub emf_profile_uri: String,
    pub key_illuminant_kelvin: u32,
    pub schema134_biophysical_valid: bool,
    pub uses_legacy_hex_color_truth: bool,
}

impl StudioStyleEmfCard {
    pub const fn emf_admitted(&self) -> bool {
        !self.uses_legacy_hex_color_truth
            && self.schema134_biophysical_valid
            && self.key_illuminant_kelvin >= 1500
            && self.key_illuminant_kelvin <= 25_000
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BibleVaultPanelState {
    pub project_did: String,
    pub characters: Vec<StudioCharacterCard>,
    pub styles_emf: Vec<StudioStyleEmfCard>,
}

impl BibleVaultPanelState {
    pub fn all_records_admitted(&self) -> bool {
        self.characters
            .iter()
            .all(StudioCharacterCard::consent_admitted)
            && self.styles_emf.iter().all(StudioStyleEmfCard::emf_admitted)
    }
}

#[component]
pub fn BibleVaultPanel(state: BibleVaultPanelState) -> Element {
    let vault_ok = state.all_records_admitted();
    let status_label = if vault_ok {
        "SHACL + QECP + .EMF ADMITTED"
    } else {
        "FAIL-CLOSED CONSENT / .EMF BLOCK"
    };

    rsx! {
        section {
            class: "poet-story-bible-vault",
            header {
                h3 { "Story Bible .q42 Vault ({state.project_did})" }
                span { "{status_label}" }
            }
            ul {
                for ch in state.characters.iter() {
                    li {
                        key: "{ch.character_id}",
                        "{ch.display_name} — QECP Dual Consent: {ch.consent_admitted()}"
                    }
                }
            }
            ul {
                for st in state.styles_emf.iter() {
                    li {
                        key: "{st.style_id}",
                        "{st.style_id} ({st.key_illuminant_kelvin} K) — {st.emf_profile_uri} [Admitted: {st.emf_admitted()}]"
                    }
                }
            }
        }
    }
}
