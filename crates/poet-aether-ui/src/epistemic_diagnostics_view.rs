//! Aether RSX Views for `M0-M3` Commons Maturity Badges, `Source Whisper` Drawer,
//! and Assistive Diagnostics Panel (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use crate::epistemic_diagnostics::{
    CommonsMaturityTier, DiagnosticSeverity, EpistemicDiagnosticsState,
};
use crate::lookdev_studio::LookDevState;
use crate::store::Workbench;
use aether::prelude::*;

#[component]
/// Unobtrusive `M0-M3` Commons Maturity & Epistemic Confidence badge with 1-click `Source Whisper` toggle.
pub fn CommonsMaturityBadgePill() -> Element {
    let local_diag = use_signal(EpistemicDiagnosticsState::default);
    let mut diag = try_consume_context::<Signal<EpistemicDiagnosticsState>>().unwrap_or(local_diag);
    let local_ld = use_signal(LookDevState::default);
    let lookdev = try_consume_context::<Signal<LookDevState>>().unwrap_or(local_ld);

    let d = diag();
    let ld = lookdev();
    let report = d.evaluate(&ld.material_dag.matter64);
    let tier = report.effective_tier;
    let color = tier.accent_color();
    let conf_pct = (d.epistemic_confidence.clamp(0.0, 1.0) * 100.0).round() as u32;
    let paydown = d.source_whisper.paydown_status.status_label();

    rsx! {
        div {
            class: "commons-maturity-badge-group",
            "data-maturity-tier": "{tier.code()}",
            "data-gate-passed": "{report.gate_passed}",
            style: "display:inline-flex;align-items:center;gap:6px;",
            button {
                r#type: "button",
                title: "Toggle Source Whisper (oa:Annotation -> .q42 provenance & PC-PAYDOWN-1.0 status)",
                style: "display:inline-flex;align-items:center;gap:5px;padding:2px 8px;border-radius:999px;font-size:10px;cursor:pointer;border:1px solid {color};background:rgba(15,23,42,0.72);color:{color};",
                onclick: move |_| {
                    let mut next = diag();
                    next.toggle_source_whisper();
                    diag.set(next);
                },
                span { style: "font-weight:700;", "{tier.label()}" }
                span { style: "color:#cbd5e1;", "· {conf_pct}% conf" }
                span { style: "color:#94a3b8;", if d.source_whisper_open { "▾ Source Whisper" } else { "▸ Source Whisper" } }
            }
            span {
                style: "font-size:9px;color:#94a3b8;font-family:var(--font-mono);",
                "{paydown}"
            }
        }
    }
}

#[component]
/// Toggleable `Source Whisper` (`oa:Annotation` -> `.q42`) provenance & `PC-PAYDOWN-1.0` ODRL drawer.
pub fn SourceWhisperDrawer() -> Element {
    let local_diag = use_signal(EpistemicDiagnosticsState::default);
    let mut diag = try_consume_context::<Signal<EpistemicDiagnosticsState>>().unwrap_or(local_diag);
    let d = diag();
    if !d.source_whisper_open {
        return rsx! {};
    }
    let sw = &d.source_whisper;
    let pd = &sw.paydown_status;
    let pct = pd.recoupment_progress_ratio() * 100.0;

    rsx! {
        aside {
            class: "source-whisper-drawer",
            "data-source-whisper": "open",
            style: "position:fixed;right:16px;bottom:42px;z-index:80;width:380px;max-width:92vw;padding:12px;border-radius:10px;background:rgba(10,15,24,0.96);border:1px solid rgba(56,189,248,0.38);box-shadow:0 12px 32px rgba(0,0,0,0.45);display:grid;gap:8px;font-size:11px;color:#e2e8f0;",
            div { style: "display:flex;justify-content:space-between;align-items:center;",
                strong { style: "color:#38bdf8;", "Source Whisper (oa:Annotation → .q42)" }
                button {
                    r#type: "button",
                    style: "border:1px solid rgba(148,163,184,0.3);background:transparent;color:#cbd5e1;border-radius:4px;padding:1px 6px;cursor:pointer;",
                    onclick: move |_| {
                        let mut next = diag();
                        next.source_whisper_open = false;
                        diag.set(next);
                    },
                    "×"
                }
            }
            div { style: "display:grid;gap:4px;font-family:var(--font-mono);font-size:10px;background:rgba(255,255,255,0.03);padding:8px;border-radius:6px;",
                div { strong { "oa:Annotation: " } "{sw.annotation_uri}" }
                div { strong { "did:q42 Anchor: " } "{sw.q42_did_anchor}" }
                div { strong { "prov:wasAttributedTo: " } "{sw.prov_was_attributed_to}" }
            }
            p { style: "margin:0;color:#cbd5e1;font-size:11px;", "{sw.source_body_summary}" }
            div { style: "padding:8px;border-radius:6px;background:rgba(16,185,129,0.08);border:1px solid rgba(16,185,129,0.28);display:grid;gap:4px;",
                strong { style: "color:#34d399;font-size:10px;", "ODRL License: {pd.licence_id}" }
                span { style: "font-size:10px;", "{pd.status_label()}" }
                div { style: "height:6px;border-radius:999px;background:rgba(148,163,184,0.2);overflow:hidden;",
                    div { style: "height:100%;width:{pct:.1}%;background:#34d399;" }
                }
                span { style: "font-size:9px;color:#94a3b8;",
                    "Free for natural persons: {pd.free_for_natural_persons} · Perpetual fees prohibited: {pd.perpetual_fees_prohibited}"
                }
            }
        }
    }
}

#[component]
/// Full Assistive Diagnostics Panel with fail-closed `M0-M3` checks & empirical `.m64` SI helpers.
pub fn AssistiveDiagnosticsPanel(wb: Signal<Workbench>) -> Element {
    let local_diag = use_signal(EpistemicDiagnosticsState::default);
    let mut diag = try_consume_context::<Signal<EpistemicDiagnosticsState>>().unwrap_or(local_diag);
    let local_ld = use_signal(LookDevState::default);
    let lookdev = try_consume_context::<Signal<LookDevState>>().unwrap_or(local_ld);

    let d = diag();
    let ld = lookdev();
    let report = d.evaluate(&ld.material_dag.matter64);

    rsx! {
        div {
            class: "assistive-diagnostics-panel",
            "data-diagnostics-gate": if report.gate_passed { "pass" } else { "fail-closed" },
            style: "padding:12px;display:grid;gap:10px;font-size:12px;color:var(--text-primary,#e2e8f0);",

            div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;border-bottom:1px solid rgba(148,163,184,0.18);padding-bottom:8px;",
                div {
                    strong { style: "color:#34d399;font-size:13px;", "M0-M3 Commons Maturity & Assistive Diagnostics" }
                    div { style: "font-size:10px;color:#94a3b8;",
                        "Fail-closed WP-SOTA-13B / WP-SOTA-12B physical honesty, spectral conservation & PC-PAYDOWN-1.0 audit"
                    }
                }
                div { style: "display:flex;gap:6px;align-items:center;",
                    span {
                        style: if report.gate_passed {
                            "padding:3px 9px;border-radius:999px;font-size:10px;font-weight:700;background:rgba(16,185,129,0.16);border:1px solid #34d399;color:#34d399;"
                        } else {
                            "padding:3px 9px;border-radius:999px;font-size:10px;font-weight:700;background:rgba(244,63,94,0.16);border:1px solid #f43f5e;color:#fda4af;"
                        },
                        if report.gate_passed { "GATE PASS · {report.effective_tier.label()}" } else { "FAIL-CLOSED CLAMPED → {report.effective_tier.label()}" }
                    }
                    button {
                        r#type: "button",
                        style: "padding:3px 8px;border-radius:6px;font-size:10px;cursor:pointer;border:1px solid #38bdf8;background:rgba(56,189,248,0.14);color:#e2e8f0;",
                        onclick: move |_| {
                            let mut next = diag();
                            next.toggle_source_whisper();
                            diag.set(next);
                        },
                        "Toggle Source Whisper"
                    }
                }
            }

            // Tier & Honesty Controls
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:8px;border-radius:8px;background:rgba(255,255,255,0.025);border:1px solid rgba(148,163,184,0.15);",
                span { style: "font-size:10px;color:#94a3b8;", "Claimed Maturity Tier:" }
                for tier in CommonsMaturityTier::ALL {
                    button {
                        key: "{tier.code()}",
                        r#type: "button",
                        style: if d.claimed_tier == tier {
                            "padding:3px 8px;border-radius:5px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid #38bdf8;background:rgba(56,189,248,0.18);color:#f8fafc;"
                        } else {
                            "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(148,163,184,0.22);background:transparent;color:#cbd5e1;"
                        },
                        onclick: move |_| {
                            let mut next = diag();
                            next.claimed_tier = tier;
                            diag.set(next);
                            let mut w = wb();
                            w.note(format!("Evaluated maturity claim {}", tier.label()));
                            wb.set(w);
                        },
                        "{tier.label()}"
                    }
                }
                button {
                    r#type: "button",
                    style: toggle_style(d.uses_legacy_hex_color_fallback),
                    onclick: move |_| {
                        let mut next = diag();
                        next.uses_legacy_hex_color_fallback = !next.uses_legacy_hex_color_fallback;
                        diag.set(next);
                    },
                    if d.uses_legacy_hex_color_fallback { "HEX/sRGB Fallback: ACTIVE (Warn/Block)" } else { "HEX/sRGB Fallback: None" }
                }
                button {
                    r#type: "button",
                    style: toggle_style(d.attested_solely_by_probabilistic_agent),
                    onclick: move |_| {
                        let mut next = diag();
                        next.attested_solely_by_probabilistic_agent = !next.attested_solely_by_probabilistic_agent;
                        diag.set(next);
                    },
                    if d.attested_solely_by_probabilistic_agent { "AI Self-Attestation Only: ACTIVE" } else { "Human / Calibrated Attestation" }
                }
                button {
                    r#type: "button",
                    style: toggle_style(!d.has_matter64_and_emf_coupling),
                    onclick: move |_| {
                        let mut next = diag();
                        next.has_matter64_and_emf_coupling = !next.has_matter64_and_emf_coupling;
                        diag.set(next);
                    },
                    if d.has_matter64_and_emf_coupling { ".m64 + .emf Coupled" } else { "Blind Mesh (Uncoupled)" }
                }
            }

            // Findings list
            div { style: "display:grid;gap:6px;",
                for f in report.findings.iter() {
                    div {
                        key: "{f.code}",
                        style: finding_row_style(f.severity),
                        div { style: "display:flex;justify-content:space-between;align-items:center;",
                            strong { style: "font-size:11px;", "{f.title}" }
                            span { style: "font-family:var(--font-mono);font-size:9px;", "{f.code}" }
                        }
                        div { style: "font-size:10px;color:#cbd5e1;", "{f.detail}" }
                    }
                }
            }

            // Empirical Matter64 SI Range Helpers
            div { style: "display:grid;gap:6px;padding:8px;border-radius:8px;background:rgba(15,23,42,0.65);border:1px solid rgba(148,163,184,0.16);",
                strong { style: "font-size:11px;color:#38bdf8;", "Empirical .m64 Physical Range Helpers (SI Units) & Spectral Conservation" }
                div { style: "display:grid;gap:4px;font-family:var(--font-mono);font-size:10px;",
                    for row in report.m64_range_helpers.iter() {
                        div {
                            key: "{row.symbol}",
                            style: "display:grid;grid-template-columns:95px 110px 1fr auto;gap:8px;align-items:center;padding:3px 6px;border-radius:4px;background:rgba(255,255,255,0.025);",
                            span { style: "color:#38bdf8;font-weight:700;", "{row.symbol}" }
                            span { "{row.current_value:.3} {row.unit}" }
                            span { style: "color:#94a3b8;", "[{row.empirical_min} .. {row.empirical_max}] · {row.reference_note}" }
                            span {
                                style: if row.within_range { "color:#34d399;font-weight:700;" } else { "color:#fda4af;font-weight:700;" },
                                if row.within_range { "OK" } else { "OUT OF RANGE" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn toggle_style(flagged: bool) -> &'static str {
    if flagged {
        "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid #f43f5e;background:rgba(244,63,94,0.16);color:#fda4af;"
    } else {
        "padding:3px 8px;border-radius:5px;font-size:10px;cursor:pointer;border:1px solid rgba(16,185,129,0.35);background:rgba(16,185,129,0.1);color:#6ee7b7;"
    }
}

fn finding_row_style(sev: DiagnosticSeverity) -> &'static str {
    match sev {
        DiagnosticSeverity::Pass => "padding:6px 8px;border-radius:6px;background:rgba(16,185,129,0.08);border:1px solid rgba(16,185,129,0.28);display:grid;gap:2px;",
        DiagnosticSeverity::Warning => "padding:6px 8px;border-radius:6px;background:rgba(251,191,36,0.08);border:1px solid rgba(251,191,36,0.35);display:grid;gap:2px;",
        DiagnosticSeverity::FailClosedBlocker => "padding:6px 8px;border-radius:6px;background:rgba(244,63,94,0.12);border:1px solid rgba(244,63,94,0.45);display:grid;gap:2px;",
    }
}
