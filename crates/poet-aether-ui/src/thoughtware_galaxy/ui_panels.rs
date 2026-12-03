//! Sub-panels for `ThoughtwareGalaxyStudioBay`: Unrecorded-Term UTF/BiDi Studio,
//! 40-Modality Laboratory, and Collaborative Review + `si:InstrumentPackage` + `QECP` Export.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::modality_lab::{
    check_qudt_dimension_match, check_sheaf_cohomology, convert_qudt_integer,
    evaluate_ltl_slice, evaluate_three_stage_shex_n3_shacl, export_galaxy_qecp_pdf_brief,
    inspect_top_level_triad, manufacture_instrument_package, solve_dung_grounded,
    trace_pearl_do_intervention, AgentTriadKind, BelnapTruth, DepthMode,
    GuardianshipRegimeKind, JuralPosition, LtlOp, ModalityFamily, QudtDimension, ALL_MODALITIES,
};
use super::unrecorded_utf_lexicon::{analyze_utf_and_bidi, CustodianshipKind, SemanticModality};
use super::ThoughtwareGalaxyState;
use crate::verifiable_pdf_printer::{verify_pdf_dossier_signatures, RecipientReportProfile};
use aether::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct StudioPalette {
    pub panel_bg: &'static str,
    pub border: &'static str,
    pub text_fg: &'static str,
    pub muted_fg: &'static str,
    pub accent: &'static str,
    pub warn_fg: &'static str,
    pub ok_fg: &'static str,
}

#[component]
pub fn UnrecordedUtfLexiconPanel(
    mut state: Signal<ThoughtwareGalaxyState>,
    mut status_banner: Signal<String>,
    pal: StudioPalette,
) -> Element {
    let mut term_surface = use_signal(|| String::from("garma-sanctuary"));
    let mut term_bcp47 = use_signal(|| String::from("yol-AU"));
    let mut term_ipa = use_signal(|| String::from("/ˈɡaɾma/"));
    let mut term_noneq = use_signal(|| String::from("Distinct from Western 'meeting'; relational Country-custodianship space."));
    let mut term_custody = use_signal(|| CustodianshipKind::TkAttribution);
    let mut gazetteer_input = use_signal(|| String::from("Community garma & ملاذ آمن prevent sensory-overload threshold breach in thoughtware."));

    let st = state();
    let live_utf = analyze_utf_and_bidi(&term_surface());
    let gaz = st.lexicon.recognise_text_and_cml(&gazetteer_input());

    rsx! {
        div { style: format!("background:{};border:1px solid {};border-radius:8px;padding:10px;display:grid;gap:8px;", pal.panel_bg, pal.border),
            strong { "Unrecorded-Term Studio & Q42LEX v4 Multilingual UTF/BiDi Engine" }
            div { style: "display:flex;gap:6px;flex-wrap:wrap;align-items:center;",
                input { r#type: "text", dir: "auto", style: "flex:1;min-width:150px;padding:4px;", value: "{term_surface}", oninput: move |e| term_surface.set(e.value()) }
                input { r#type: "text", style: "width:70px;padding:4px;", value: "{term_bcp47}", oninput: move |e| term_bcp47.set(e.value()) }
                input { r#type: "text", style: "width:110px;padding:4px;", value: "{term_ipa}", oninput: move |e| term_ipa.set(e.value()) }
                button {
                    r#type: "button", style: format!("background:{};color:{};border:1px solid {};border-radius:4px;padding:4px 8px;font-size:.69rem;cursor:pointer;", pal.panel_bg, pal.warn_fg, pal.border),
                    onclick: move |_| {
                        let next = match term_custody() {
                            CustodianshipKind::TkAttribution => CustodianshipKind::TkCommunityVoice,
                            CustodianshipKind::TkCommunityVoice => CustodianshipKind::TkSacredOrRestricted,
                            CustodianshipKind::TkSacredOrRestricted => CustodianshipKind::BcBioculturalProvenance,
                            CustodianshipKind::BcBioculturalProvenance => CustodianshipKind::LivedExperienceCustody,
                            CustodianshipKind::LivedExperienceCustody => CustodianshipKind::OpenPermissiveCommons,
                            CustodianshipKind::OpenPermissiveCommons => CustodianshipKind::TkAttribution,
                        };
                        term_custody.set(next);
                    },
                    "Guard: {term_custody():?}"
                }
                button {
                    r#type: "button", style: format!("background:{};color:#fff;border:none;border-radius:4px;padding:4px 10px;cursor:pointer;", pal.accent),
                    onclick: move |_| {
                        let mut s = state();
                        let next_id = format!("TERM-MINT-{:02}", s.lexicon.terms.len() + 1);
                        let surf = term_surface();
                        let iri = format!("https://ns.webcivics.net/lex/custom/{}", next_id.to_lowercase());
                        let guard_code = match term_custody() {
                            CustodianshipKind::TkAttribution => "TK A",
                            CustodianshipKind::TkCommunityVoice => "TK CV",
                            CustodianshipKind::TkSacredOrRestricted => "TK S",
                            CustodianshipKind::BcBioculturalProvenance => "BC P",
                            CustodianshipKind::LivedExperienceCustody => "LE-SAFE",
                            CustodianshipKind::OpenPermissiveCommons => "PC-OPEN",
                        };
                        match s.lexicon.mint_unrecorded_term(
                            &next_id, &surf, &term_bcp47(), &iri, &term_ipa(),
                            "Community-defined unrecorded concept", &term_noneq(),
                            "https://ns.webcivics.net/values/Sanctuary", "Sanctuary",
                            "M12 32 Q32 10 52 32 Q32 54 12 32 Z",
                            term_custody(), guard_code, "did:qi:sanctuary:author", true
                        ) {
                            Ok((tok, out, dig)) => status_banner.set(format!("Minted Q42LEX v4 60-bit 0x{tok:015x} ({out:?}) digest {}…", &dig[..12])),
                            Err(e) => status_banner.set(format!("Mint held: {e}")),
                        }
                        state.set(s);
                    },
                    "Mint into Q42LEX v4"
                }
            }
            input { r#type: "text", style: "width:100%;padding:4px;", placeholder: "Explicit non-equivalence note (anti-English flattening)", value: "{term_noneq}", oninput: move |e| term_noneq.set(e.value()) }
            div { style: format!("font-size:.69rem;color:{};font-family:monospace;", pal.muted_fg),
                "UTF-8: {live_utf.utf8_byte_len}B · UTF-16: {live_utf.utf16_unit_len}u · HarfBuzz: {live_utf.harfbuzz_shaping_tag} · Lossless Roundtrip: {live_utf.utf16_roundtrip_verified}"
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:6px;max-height:170px;overflow:auto;",
                for t in st.lexicon.terms.iter() {
                    {
                        let grapheme_opt = t.modalities.iter().find_map(|m| match m {
                            SemanticModality::CeremonialVisual { grapheme, .. } => Some(grapheme.clone()),
                            _ => None,
                        });
                        rsx! {
                            div { key: "{t.term_id}", style: format!("border:1px solid {};border-radius:6px;padding:6px;display:flex;gap:8px;align-items:flex-start;", pal.border),
                                if let Some(gr) = grapheme_opt {
                                    svg {
                                        view_box: "{gr.view_box}", width: "36", height: "36",
                                        style: format!("flex-shrink:0;border-radius:6px;background:{};border:1px solid {};", gr.fill_color, pal.border),
                                        path { d: "{gr.svg_path_d}", fill: "none", stroke: "{gr.stroke_color}", stroke_width: "2.8", stroke_linecap: "round" }
                                    }
                                }
                                div { style: "display:grid;gap:2px;min-width:0;",
                                    div { style: "display:flex;justify-content:space-between;align-items:center;gap:4px;",
                                        strong { dir: "{t.utf_report.detected_bidi.as_css_dir()}", "{t.canonical_label}" }
                                        span { style: format!("font-family:monospace;font-size:.64rem;color:{};", pal.warn_fg), "{t.custodianship.tk_bc_label_code}" }
                                    }
                                    div { style: format!("font-size:.66rem;color:{};", pal.muted_fg), "0x{t.token_60bit:015x} · {t.utf_report.harfbuzz_shaping_tag}" }
                                    div { style: "font-size:.66rem;", "{t.non_equivalence_note}" }
                                }
                            }
                        }
                    }
                }
            }
            div { style: format!("border-top:1px solid {};padding-top:6px;display:grid;gap:4px;", pal.border),
                strong { "Live Gazetteer & CML Recognition Test" }
                input { r#type: "text", dir: "auto", style: "width:100%;padding:4px;", value: "{gazetteer_input}", oninput: move |e| gazetteer_input.set(e.value()) }
                div { style: format!("font-size:.68rem;color:{};font-family:monospace;", pal.ok_fg),
                    "Hits: {gaz.unrecorded_hits.len()} Unrecorded + {gaz.wordnet_synset_hits} WordNet · CML: {gaz.cml_annotated_markup}"
                }
            }
        }
    }
}

#[component]
pub fn ModalityLabPanel(mut state: Signal<ThoughtwareGalaxyState>, pal: StudioPalette) -> Element {
    let mut shacl_input = use_signal(|| String::from(
        "@prefix self: <https://ns.webcivics.net/self/> .\n\
         @prefix values: <https://ns.webcivics.net/values/> .\n\
         self:HumanBeing rdfs:subClassOf owl:Thing .\n\
         <urn:doc:policy-01> values:personReading values:Incorporative .\n\
         { ?x a values:NaturalPerson } => { ?x values:inherentDignity true } ."
    ));
    let st = state();
    let shacl = evaluate_three_stage_shex_n3_shacl(&shacl_input());
    let triad = inspect_top_level_triad(AgentTriadKind::ArtificialAgentSoftware, GuardianshipRegimeKind::InstrumentalApparatusGuardianship, &["did:qi:natural-person:01"], &["ClinicalOrWelfareEntity", "jur:AU-VIC"], false, true);
    let (dung_acc, _dung_def, _) = solve_dung_grounded(&["SpecialistAttestation", "PortalClaim", "DutyOfInquiry"], &[("SpecialistAttestation", "PortalClaim"), ("DutyOfInquiry", "PortalClaim")]);
    let (_, pearl_reaches) = trace_pearl_do_intervention(&[("LegacyIntake", "Refusal"), ("AsyncWrittenIntake", "FairAssessment")], "AsyncWrittenIntake", "FairAssessment");
    let ltl = evaluate_ltl_slice(LtlOp::Globally, &[true, true, true], &[true, true, true]);
    let (sheaf_res, sheaf_obs) = check_sheaf_cohomology(&[10, 12], &[(0, 1, 1, 1)]);
    let qudt_ok = check_qudt_dimension_match(QudtDimension { m: 0, l: 2, t: 0, i: 0, theta: 0 }, QudtDimension { m: 0, l: 2, t: 0, i: 0, theta: 0 }).is_ok();
    let qudt_ft2 = convert_qudt_integer(2800, 107_639, 10_000).unwrap_or(0);
    let solver_summary = format!(
        "Triad Valid={} | Hohfeld Claim<->{:?} | Belnap(T,T)={:?} | Dung Accepted={:?} | Pearl do()={} | LTL G={} | Sheaf obs={} (res={}) | QUDT={} ({})",
        triad.valid, JuralPosition::Claim.correlative(), BelnapTruth::from_evidence(true, true), dung_acc, pearl_reaches, ltl.0, sheaf_obs, sheaf_res, qudt_ok, qudt_ft2
    );

    rsx! {
        div { style: format!("background:{};border:1px solid {};border-radius:8px;padding:10px;display:grid;gap:8px;", pal.panel_bg, pal.border),
            div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:6px;",
                strong { "40-Modality & 6-Family SHACL Solver Laboratory" }
                button {
                    r#type: "button", style: format!("background:{};color:#fff;border:none;border-radius:4px;padding:4px 8px;font-size:.69rem;cursor:pointer;", pal.accent),
                    onclick: move |_| {
                        let mut s = state();
                        s.depth_mode = match s.depth_mode { DepthMode::EverydayCommunity => DepthMode::FormalWorkbench, DepthMode::FormalWorkbench => DepthMode::EverydayCommunity };
                        state.set(s);
                    },
                    if st.depth_mode == DepthMode::EverydayCommunity { "Mode: Everyday Community (Switch to Formal)" } else { "Mode: Full Formal Workbench (Switch to Everyday)" }
                }
            }
            div { style: "display:flex;gap:4px;flex-wrap:wrap;",
                button {
                    r#type: "button", style: format!("background:{};color:{};border:1px solid {};border-radius:4px;padding:3px 7px;font-size:.66rem;cursor:pointer;", if st.selected_family.is_none() { pal.accent } else { pal.panel_bg }, pal.text_fg, pal.border),
                    onclick: move |_| { let mut s = state(); s.selected_family = None; state.set(s); },
                    "All 40"
                }
                for fam in ModalityFamily::ALL {
                    button {
                        key: "{fam.label()}", r#type: "button",
                        style: format!("background:{};color:{};border:1px solid {};border-radius:4px;padding:3px 7px;font-size:.66rem;cursor:pointer;", if st.selected_family == Some(fam) { pal.accent } else { pal.panel_bg }, pal.text_fg, pal.border),
                        onclick: move |_| { let mut s = state(); s.selected_family = Some(fam); state.set(s); },
                        "{fam.label()}"
                    }
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:5px;max-height:130px;overflow:auto;",
                for m in ALL_MODALITIES.iter().filter(|m| st.selected_family.is_none() || st.selected_family == Some(m.family)) {
                    div { key: "{m.index}", style: format!("border:1px solid {};border-radius:4px;padding:4px 6px;font-size:.67rem;", pal.border),
                        strong { "#{m.index} {m.title} [{m.code}]" }
                        div { style: format!("color:{};", pal.muted_fg),
                            if st.depth_mode == DepthMode::EverydayCommunity { "{m.everyday_blurb}" } else { "{m.formal_spec}" }
                        }
                    }
                }
            }
            textarea { rows: "3", style: "width:100%;font-family:monospace;font-size:.69rem;padding:4px;", value: "{shacl_input}", oninput: move |e| shacl_input.set(e.value()) }
            div { style: format!("font-size:.68rem;color:{};", pal.warn_fg), "ShEx Shapes: {shacl.shex_shape_count} (Cycle Safe) · N3 Rules: {shacl.n3_rule_count} · owl:Thing Violations: {shacl.owl_thing_living_violations.len()} · Incorporative Flag: {shacl.incorporative_capture_warning}" }
            div { style: format!("font-size:.68rem;color:{};font-family:monospace;", pal.ok_fg), "{solver_summary}" }
        }
    }
}

#[component]
pub fn ReviewAndExportPanel(
    mut state: Signal<ThoughtwareGalaxyState>,
    mut status_banner: Signal<String>,
    pal: StudioPalette,
) -> Element {
    let st = state();
    rsx! {
        div { style: format!("background:{};border:1px solid {};border-radius:8px;padding:10px;display:grid;gap:8px;", pal.panel_bg, pal.border),
            strong { "Collaborative Review (Proposed -> Reviewed -> Attested), Semantic Instrument & QECP PDF" }
            for (idx, item) in st.review_items.iter().enumerate() {
                {
                    let score_pct = format!("{}.{:02}%", item.close_match_score_bps / 100, item.close_match_score_bps % 100);
                    rsx! {
                        div { key: "{item.assertion_id}", style: format!("border:1px solid {};border-radius:5px;padding:6px;display:flex;justify-content:space-between;align-items:center;gap:6px;flex-wrap:wrap;", pal.border),
                            div { style: "font-size:.70rem;",
                                strong { "[{item.status:?}] {item.subject_label} — {item.predicate} -> {item.object_label}" }
                                div { style: format!("color:{};", pal.muted_fg), "skos:closeMatch score: {score_pct}" }
                            }
                            button {
                                r#type: "button", style: format!("background:{};color:#fff;border:none;border-radius:4px;padding:3px 8px;font-size:.68rem;cursor:pointer;", pal.accent),
                                onclick: move |_| {
                                    let mut s = state();
                                    s.advance_review_status(idx);
                                    state.set(s);
                                },
                                "Advance Review"
                            }
                        }
                    }
                }
            }
            div { style: "display:flex;gap:8px;flex-wrap:wrap;",
                button {
                    r#type: "button", style: format!("background:{};color:#fff;border:none;border-radius:5px;padding:6px 10px;font-size:.72rem;font-weight:700;cursor:pointer;", pal.ok_fg),
                    onclick: move |_| {
                        let mut s = state();
                        if let Ok((pkg, q42)) = manufacture_instrument_package("Thoughtware Homelessness & Sensory Inquiry", "{ :Inquiry a si:InstrumentPackage } .") {
                            s.last_package = Some(pkg.clone());
                            s.compiled_ontologies.push(q42);
                            status_banner.set(format!("Manufactured {} (collect != activate, badge {})", pkg.package_id, pkg.holo_badge_10d_uri));
                        }
                        state.set(s);
                    },
                    "📦 1-Click Manufacture si:InstrumentPackage (.10d Badge)"
                }
                button {
                    r#type: "button", style: format!("background:{};color:#fff;border:none;border-radius:5px;padding:6px 10px;font-size:.72rem;font-weight:700;cursor:pointer;", pal.accent),
                    onclick: move |_| {
                        let mut s = state();
                        let pdf = export_galaxy_qecp_pdf_brief(&s.compiled_ontologies, RecipientReportProfile::HumanRightsAndLegalAdvocacy, "did:qi:person:timothy-holborn", "Timothy Charles Holborn");
                        let ver = verify_pdf_dossier_signatures(&pdf.pdf_bytes);
                        s.last_pdf_summary = Some(format!("{} · {} bytes · Verified={}", pdf.suggested_filename, pdf.pdf_bytes.len(), ver.master_signature_valid));
                        status_banner.set(format!("Exported verifiable %PDF-1.7 QECP Brief ({} bytes)", pdf.pdf_bytes.len()));
                        state.set(s);
                    },
                    "🖨️ Export QECP %PDF-1.7 Enquiry Brief"
                }
            }
            if let Some(ref pkg) = st.last_package {
                div { style: format!("font-size:.69rem;color:{};font-family:monospace;", pal.ok_fg), "Package: {pkg.package_id} · Badge: {pkg.holo_badge_10d_uri} · Q42: {pkg.q42_digest_hex}" }
            }
            if let Some(ref psum) = st.last_pdf_summary {
                div { style: format!("font-size:.69rem;color:{};font-family:monospace;", pal.accent), "PDF Dossier: {psum}" }
            }
        }
    }
}
