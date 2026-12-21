// Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0

//! Native Aether RSX view for Poet's Infosphere Studio (`WP-V19-05`),
//! aligned with Poet's serene-hospitality styling and `epistemic_diagnostics`.

use super::model::{
    ArtisticCraftForm, EpistemicModality, InfosphereStudioState, InfosphereStudioTab,
    LexicalFossilization, NarrativeGenre,
};
use crate::lens_hospitality::LensHospitalityState;
use aether::prelude::*;

const PANEL_STYLE: &str = "padding:12px;display:grid;gap:10px;font-size:12px;color:var(--text-primary,#e2e8f0);background:rgba(10,15,24,0.92);border-radius:8px;";
const CARD_STYLE: &str = "padding:10px;border-radius:8px;background:rgba(255,255,255,0.025);border:1px solid rgba(148,163,184,0.16);display:grid;gap:8px;";
const INPUT_STYLE: &str = "width:100%;box-sizing:border-box;padding:5px 8px;border-radius:5px;border:1px solid rgba(148,163,184,0.28);background:rgba(4,8,14,0.75);color:#f8fafc;font-size:11px;font-family:var(--font-mono);";
const LABEL_STYLE: &str = "display:grid;gap:3px;font-size:10px;color:#94a3b8;";
const BTN_IDLE: &str = "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(148,163,184,0.22);background:transparent;color:#cbd5e1;";

#[component]
/// Native Aether RSX `InfosphereStudioView` authoring surface.
pub fn InfosphereStudioView() -> Element {
    let mut state = use_signal(InfosphereStudioState::default);
    let local_lens = use_signal(LensHospitalityState::default);
    let lens = try_consume_context::<Signal<LensHospitalityState>>().unwrap_or(local_lens);

    let st = state();
    let report = st.validate();
    let hospitality_tokens = lens().hospitality.to_aether_tokens();

    rsx! {
        div {
            class: "infosphere-studio-panel",
            "data-infosphere-valid": "{report.valid}",
            "data-hospitality-profile": "{hospitality_tokens.profile_id}",
            style: "{PANEL_STYLE}",

            div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;border-bottom:1px solid rgba(148,163,184,0.18);padding-bottom:8px;",
                div {
                    strong { style: "color:#38bdf8;font-size:13px;", "Infosphere Studio (v1.9 · qctx / qjur / poiesis / qtool)" }
                    div { style: "font-size:10px;color:#94a3b8;",
                        "Serene-hospitality authoring surface for Characterized Forms, Holistic Praxis, Creative Works & Tool Disclosure"
                    }
                }
                div { style: "display:flex;gap:6px;align-items:center;flex-wrap:wrap;",
                    button {
                        r#type: "button",
                        style: "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(56,189,248,0.4);background:rgba(56,189,248,0.12);color:#e2e8f0;",
                        onclick: move |_| state.set(InfosphereStudioState::soap_tree_praxis_preset()),
                        "Preset: Soap Tree Praxis"
                    }
                    button {
                        r#type: "button",
                        style: "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(251,191,36,0.4);background:rgba(251,191,36,0.10);color:#fde68a;",
                        onclick: move |_| state.set(InfosphereStudioState::streets_gaytime_1959_preset()),
                        "Preset: 1959 Gaytime Fossilization"
                    }
                    span {
                        style: if report.valid {
                            "padding:3px 9px;border-radius:999px;font-size:10px;font-weight:700;background:rgba(16,185,129,0.16);border:1px solid #34d399;color:#34d399;"
                        } else {
                            "padding:3px 9px;border-radius:999px;font-size:10px;font-weight:700;background:rgba(244,63,94,0.16);border:1px solid #f43f5e;color:#fda4af;"
                        },
                        if report.valid { "v1.9 VALID · SEAL READY" } else { "FAIL-CLOSED · {report.issues.len()} ISSUE(S)" }
                    }
                }
            }

            div { style: "display:flex;flex-wrap:wrap;gap:6px;",
                for tab in InfosphereStudioTab::ALL {
                    button {
                        key: "{tab.label()}",
                        r#type: "button",
                        style: if st.active_section == tab {
                            "padding:4px 9px;border-radius:6px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid #38bdf8;background:rgba(56,189,248,0.18);color:#f8fafc;"
                        } else { BTN_IDLE },
                        onclick: move |_| {
                            let mut next = state();
                            next.active_section = tab;
                            state.set(next);
                        },
                        "{tab.label()}"
                    }
                }
            }

            if !report.valid {
                div { style: "padding:8px 10px;border-radius:6px;background:rgba(244,63,94,0.10);border:1px solid rgba(244,63,94,0.35);display:grid;gap:4px;",
                    strong { style: "font-size:11px;color:#fda4af;", "Fail-Closed Validation Diagnostics" }
                    for issue in &report.issues {
                        div { key: "{issue.code}", style: "font-size:10px;font-family:var(--font-mono);color:#fecdd3;", "[{issue.code}] {issue.message}" }
                    }
                }
            }

            match st.active_section {
                InfosphereStudioTab::UtteranceAndFossilization => render_utterance_tab(state, &st),
                InfosphereStudioTab::JurisdictionalLayer => render_jurisdiction_tab(&st),
                InfosphereStudioTab::HolisticPraxis => render_praxis_tab(state, &st),
                InfosphereStudioTab::CreativeWork => render_creative_work_tab(state, &st),
                InfosphereStudioTab::ToolDisclosure => render_tool_disclosure_tab(state, &st),
                InfosphereStudioTab::N3Preview => render_n3_preview_tab(&st),
            }
        }
    }
}

fn render_utterance_tab(mut state: Signal<InfosphereStudioState>, st: &InfosphereStudioState) -> Element {
    let uf = &st.utterance_frame;
    let has_foss = st.lexical_fossilization.is_some();
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#38bdf8;font-size:11px;", "qctx:UtteranceContextFrame" }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;",
                label { style: "{LABEL_STYLE}", "Orthographic Token"
                    input { style: "{INPUT_STYLE}", value: "{uf.orthographic_token}", oninput: move |ev| { let mut n = state(); n.utterance_frame.orthographic_token = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Language Tag (BCP-47)"
                    input { style: "{INPUT_STYLE}", value: "{uf.language_tag}", oninput: move |ev| { let mut n = state(); n.utterance_frame.language_tag = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Temporal Epoch / Interval"
                    input { style: "{INPUT_STYLE}", value: "{uf.temporal_epoch}", oninput: move |ev| { let mut n = state(); n.utterance_frame.temporal_epoch = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Geographic Locus"
                    input { style: "{INPUT_STYLE}", value: "{uf.geographic_locus}", oninput: move |ev| { let mut n = state(); n.utterance_frame.geographic_locus = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Medium Class"
                    input { style: "{INPUT_STYLE}", value: "{uf.medium_class}", oninput: move |ev| { let mut n = state(); n.utterance_frame.medium_class = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Genealogical Vernacular"
                    input { style: "{INPUT_STYLE}", value: "{uf.genealogical_vernacular}", oninput: move |ev| { let mut n = state(); n.utterance_frame.genealogical_vernacular = ev.value(); state.set(n); } }
                }
            }
            div { style: "display:flex;align-items:center;justify-content:space-between;padding-top:6px;border-top:1px solid rgba(148,163,184,0.14);",
                strong { style: "color:#fbbf24;font-size:11px;", "qctx:LexicalFossilization" }
                button {
                    r#type: "button",
                    style: "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(251,191,36,0.4);background:rgba(251,191,36,0.12);color:#fde68a;",
                    onclick: move |_| {
                        let mut next = state();
                        if next.lexical_fossilization.is_some() {
                            next.lexical_fossilization = None;
                        } else {
                            next.lexical_fossilization = Some(LexicalFossilization {
                                id: "poiesis:StreetsGaytimeFossilization".into(),
                                artifact_uri: "poiesis:Artifact_StreetsGaytime_1959".into(),
                                human_centric_name: "Gaytime (1959) / Golden Gaytime (1970)".into(),
                                crystallized_epoch: "1959".into(),
                                geographic_locus: "Australia".into(),
                                preserved_historical_sense: next.utterance_frame.contextual_sense_uri.clone(),
                            });
                        }
                        state.set(next);
                    },
                    if has_foss { "Remove Fossilization Record" } else { "Attach Lexical Fossilization" }
                }
            }
            if let Some(foss) = &st.lexical_fossilization {
                div { style: "font-family:var(--font-mono);font-size:10px;color:#cbd5e1;display:grid;gap:3px;",
                    div { "Artifact (EngineeredTwin): {foss.artifact_uri} — {foss.human_centric_name}" }
                    div { "Crystallized Epoch: {foss.crystallized_epoch} · Locus: {foss.geographic_locus} · Sense: {foss.preserved_historical_sense}" }
                }
            }
        }
    }
}

fn render_jurisdiction_tab(st: &InfosphereStudioState) -> Element {
    let jl = &st.jurisdictional_layer;
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#38bdf8;font-size:11px;", "qjur:JurisdictionalLayer — {jl.title}" }
            div { style: "font-family:var(--font-mono);font-size:10px;color:#94a3b8;", "governedByPlaceHistory: {jl.governed_by_place_history_uri}" }
            strong { style: "color:#34d399;font-size:10px;", "Legislative Enactments ({jl.enactments.len()})" }
            for e in &jl.enactments {
                div { key: "{e.id}", style: "padding:6px 8px;border-radius:5px;background:rgba(4,8,14,0.6);font-size:10px;font-family:var(--font-mono);",
                    div { "{e.id} · {e.citation}" }
                    div { style: "color:#94a3b8;", "Locus: {e.jurisdiction_locus} · Enacted: {e.enacted_epoch}" }
                }
            }
            strong { style: "color:#fbbf24;font-size:10px;", "Judicial Interpretations ({jl.interpretations.len()})" }
            for j in &jl.interpretations {
                div { key: "{j.id}", style: "padding:6px 8px;border-radius:5px;background:rgba(4,8,14,0.6);font-size:10px;font-family:var(--font-mono);",
                    div { "{j.id} · {j.case_citation} ({j.court_or_tribunal}, {j.decided_epoch})" }
                    div { style: "color:#38bdf8;", "qjur:construesStatute → {j.construes_statute_id}" }
                    div { style: "color:#cbd5e1;", "{j.holding_summary}" }
                }
            }
        }
    }
}

fn render_praxis_tab(mut state: Signal<InfosphereStudioState>, st: &InfosphereStudioState) -> Element {
    let hp = &st.holistic_praxis;
    let orgs_joined = hp.living_organism_uris.join(", ");
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#34d399;font-size:11px;", "poiesis:HolisticPraxisConcept" }
            label { style: "{LABEL_STYLE}", "Human-Centric Name"
                input { style: "{INPUT_STYLE}", value: "{hp.human_centric_name}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.human_centric_name = ev.value(); state.set(n); } }
            }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;",
                label { style: "{LABEL_STYLE}", "Living Organism CharacterizedForm URIs"
                    input { style: "{INPUT_STYLE}", value: "{orgs_joined}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.living_organism_uris = ev.value().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Anatomical Part"
                    input { style: "{INPUT_STYLE}", value: "{hp.anatomical_part}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.anatomical_part = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", ".m64 Biochemical Interaction"
                    input { style: "{INPUT_STYLE}", value: "{hp.active_compounds}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.active_compounds = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", ".q42 Custodial Provenance URI"
                    input { style: "{INPUT_STYLE}", value: "{hp.provenance_q42_uri}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.provenance_q42_uri = ev.value(); state.set(n); } }
                }
            }
            label { style: "{LABEL_STYLE}", "Embodied Action Weave (CTH)"
                input { style: "{INPUT_STYLE}", value: "{hp.embodied_action_weave_definition}", oninput: move |ev| { let mut n = state(); n.holistic_praxis.embodied_action_weave_definition = ev.value(); state.set(n); } }
            }
        }
    }
}

fn render_creative_work_tab(mut state: Signal<InfosphereStudioState>, st: &InfosphereStudioState) -> Element {
    let cw = &st.creative_work;
    let paydown_label = cw.paydown_status.status_label();
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#38bdf8;font-size:11px;", "poiesis:CreativeWork (Strict Separation: Epistemic Modality ≠ Craft Form ≠ Genre)" }
            label { style: "{LABEL_STYLE}", "dcterms:title"
                input { style: "{INPUT_STYLE}", value: "{cw.title}", oninput: move |ev| { let mut n = state(); n.creative_work.title = ev.value(); state.set(n); } }
            }
            div { style: "display:grid;gap:5px;",
                span { style: "font-size:10px;color:#94a3b8;", "1. qdb:epistemicModality (Required — fail-closed if unset):" }
                div { style: "display:flex;flex-wrap:wrap;gap:5px;",
                    for modality in EpistemicModality::ALL {
                        button {
                            key: "{modality.curie()}",
                            r#type: "button",
                            style: if cw.epistemic_modality == Some(modality) { "padding:3px 8px;border-radius:5px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid #34d399;background:rgba(16,185,129,0.18);color:#f8fafc;" } else { BTN_IDLE },
                            onclick: move |_| { let mut n = state(); n.creative_work.epistemic_modality = Some(modality); state.set(n); },
                            "{modality.label()}"
                        }
                    }
                }
            }
            div { style: "display:grid;gap:5px;",
                span { style: "font-size:10px;color:#94a3b8;", "2. poiesis:ArtisticCraftForm:" }
                div { style: "display:flex;flex-wrap:wrap;gap:5px;",
                    for craft in ArtisticCraftForm::ALL {
                        button {
                            key: "{craft.curie()}",
                            r#type: "button",
                            style: if cw.artistic_craft_form == craft { "padding:3px 8px;border-radius:5px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid #38bdf8;background:rgba(56,189,248,0.18);color:#f8fafc;" } else { BTN_IDLE },
                            onclick: move |_| { let mut n = state(); n.creative_work.artistic_craft_form = craft; state.set(n); },
                            "{craft.label()}"
                        }
                    }
                }
            }
            div { style: "display:grid;gap:5px;",
                span { style: "font-size:10px;color:#94a3b8;", "3. poiesis:NarrativeGenre (skos:ConceptScheme):" }
                div { style: "display:flex;flex-wrap:wrap;gap:5px;",
                    for genre in NarrativeGenre::ALL {
                        button {
                            key: "{genre.curie()}",
                            r#type: "button",
                            style: if cw.narrative_genre == genre { "padding:3px 8px;border-radius:5px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid #fbbf24;background:rgba(251,191,36,0.16);color:#fef3c7;" } else { BTN_IDLE },
                            onclick: move |_| { let mut n = state(); n.creative_work.narrative_genre = genre; state.set(n); },
                            "{genre.label()}"
                        }
                    }
                }
            }
            div { style: "padding:7px 9px;border-radius:6px;background:rgba(16,185,129,0.08);border:1px solid rgba(16,185,129,0.25);font-size:10px;",
                strong { style: "color:#34d399;", "Rights Footing (dcterms / prov / odrl PC-PAYDOWN-1.0): " }
                span { "{paydown_label} · prov:wasAttributedTo {cw.prov_was_attributed_to}" }
            }
        }
    }
}

fn render_tool_disclosure_tab(mut state: Signal<InfosphereStudioState>, st: &InfosphereStudioState) -> Element {
    let td = &st.tool_disclosure;
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#38bdf8;font-size:11px;", "qtool:PurposeLimitationCharter & Agent Involvement Disclosure" }
            div { style: "display:flex;flex-wrap:wrap;gap:8px;",
                button {
                    r#type: "button",
                    style: "padding:4px 9px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(56,189,248,0.4);background:rgba(56,189,248,0.12);color:#e2e8f0;",
                    onclick: move |_| {
                        let mut n = state();
                        n.tool_disclosure.agent_assisted_draft = !n.tool_disclosure.agent_assisted_draft;
                        if n.tool_disclosure.agent_assisted_draft { n.tool_disclosure.disclosed_agent_involvement = true; }
                        state.set(n);
                    },
                    "Agent-Assisted Draft: {td.agent_assisted_draft}"
                }
                button {
                    r#type: "button",
                    style: if td.disclosed_agent_involvement { "padding:4px 9px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid #34d399;background:rgba(16,185,129,0.14);color:#a7f3d0;" } else { "padding:4px 9px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid #f43f5e;background:rgba(244,63,94,0.16);color:#fecdd3;" },
                    onclick: move |_| { let mut n = state(); n.tool_disclosure.disclosed_agent_involvement = !n.tool_disclosure.disclosed_agent_involvement; state.set(n); },
                    "qtool:disclosedAgentInvolvement: {td.disclosed_agent_involvement}"
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px;",
                label { style: "{LABEL_STYLE}", "PurposeLimitationCharter IRI"
                    input { style: "{INPUT_STYLE}", value: "{td.charter_id}", oninput: move |ev| { let mut n = state(); n.tool_disclosure.charter_id = ev.value(); state.set(n); } }
                }
                label { style: "{LABEL_STYLE}", "Mandated Purpose Scope"
                    input { style: "{INPUT_STYLE}", value: "{td.mandated_purpose_scope}", oninput: move |ev| { let mut n = state(); n.tool_disclosure.mandated_purpose_scope = ev.value(); state.set(n); } }
                }
            }
            div { style: "font-size:10px;color:#94a3b8;font-family:var(--font-mono);",
                "Interaction Posture: {td.interaction_posture} · preservesHumanDiscretion: {td.preserves_human_discretion}"
            }
        }
    }
}

fn render_n3_preview_tab(st: &InfosphereStudioState) -> Element {
    let n3 = st.to_v19_n3_preview();
    rsx! {
        div { style: "{CARD_STYLE}",
            strong { style: "color:#34d399;font-size:11px;", "Deterministic v1.9 N3 / Turtle Output (Ready for QualiaDB SHACL Validation)" }
            pre {
                style: "margin:0;padding:10px;border-radius:6px;background:rgba(4,8,14,0.86);border:1px solid rgba(148,163,184,0.18);color:#e2e8f0;font-family:var(--font-mono);font-size:10px;line-height:1.45;overflow:auto;max-height:360px;white-space:pre-wrap;",
                "{n3}"
            }
        }
    }
}
