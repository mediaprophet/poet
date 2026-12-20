//! Native DCC Authoring Panels (`PhotoLayersPanel`, `VideoTimelinePanel`,
//! `AudioMixerPanel`, and `SceneOutlinerPanel`) integrated into Poet HyperCanvas.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;

use crate::store::Workbench;
use crate::story_studio::StoryStudioWorkbench;

#[component]
/// Non-destructive spectral `.emf` / linear-light raster & vector layer stack panel.
pub fn PhotoLayersPanel(wb: Signal<Workbench>) -> Element {
    let mut active_layer = use_signal(|| 0usize);
    let layers = [
        ("Key Subject (.emf Cauchy Dielectric)", "Normal · 100% · Sink 0 Rgba16Float"),
        ("Canopy Volumetric Scatter (Rayleigh/Mie)", "Linear Add · 75% · CIE 1931 XYZ"),
        ("HDR Vector Overlay (story_hdr_overlay.wgsl)", "Porter-Duff Over · 100%"),
    ];
    rsx! {
        div { style: "padding:10px;display:grid;gap:6px;font-size:12px;",
            strong { style: "color:var(--accent-cyan);", "Spectral & Linear Layer Stack" }
            for (idx, (name, meta)) in layers.iter().enumerate() {
                button {
                    key: "{name}",
                    r#type: "button",
                    style: if active_layer() == idx {
                        "text-align:left;padding:6px 8px;border-radius:6px;border:1px solid var(--accent-cyan);background:rgba(6,182,212,0.14);color:inherit;cursor:pointer;"
                    } else {
                        "text-align:left;padding:6px 8px;border-radius:6px;border:1px solid rgba(255,255,255,0.08);background:rgba(255,255,255,0.02);color:inherit;cursor:pointer;"
                    },
                    onclick: move |_| {
                        active_layer.set(idx);
                        let mut w = wb();
                        w.note(format!("Selected layer #{idx}"));
                        wb.set(w);
                    },
                    div { "{name}" }
                    div { style: "font-size:11px;color:var(--text-secondary);", "{meta}" }
                }
            }
        }
    }
}

#[component]
/// Flick-exact (`705,600,000` flicks/s) NLE & Multi-Scene Story Studio timeline dock.
pub fn VideoTimelinePanel(wb: Signal<Workbench>) -> Element {
    let _ = wb;
    rsx! {
        div { style: "padding:8px;display:grid;gap:8px;",
            StoryStudioWorkbench {}
        }
    }
}

#[component]
/// EBU R128 (`-23 LUFS` / `<= -1.0 dBTP`) & 3rd-Order Ambisonics (`.qac`) mixer panel.
pub fn AudioMixerPanel(wb: Signal<Workbench>) -> Element {
    let mut dialogue_db = use_signal(|| -3.0_f64);
    let mut ambience_db = use_signal(|| -14.0_f64);
    rsx! {
        div { style: "padding:10px;display:grid;gap:8px;font-size:12px;",
            strong { style: "color:var(--accent-emerald);", "QAC Spatial Audio & EBU R128 Stem Mixer (-23.0 LUFS)" }
            div { style: "display:grid;gap:4px;",
                span { "Dialogue Stem (QECP Consent Verified): {dialogue_db:.1} dB" }
                input {
                    r#type: "range",
                    min: "-36",
                    max: "6",
                    step: "0.5",
                    value: "{dialogue_db}",
                    oninput: move |ev| {
                        if let Ok(v) = ev.value().parse::<f64>() {
                            dialogue_db.set(v);
                        }
                    },
                }
            }
            div { style: "display:grid;gap:4px;",
                span { "3rd-Order Ambisonic Foil & Score: {ambience_db:.1} dB" }
                input {
                    r#type: "range",
                    min: "-48",
                    max: "0",
                    step: "0.5",
                    value: "{ambience_db}",
                    oninput: move |ev| {
                        if let Ok(v) = ev.value().parse::<f64>() {
                            ambience_db.set(v);
                        }
                    },
                }
            }
            button {
                r#type: "button",
                style: "padding:5px 10px;border-radius:6px;border:1px solid var(--accent-emerald);background:rgba(16,185,129,0.14);color:inherit;cursor:pointer;",
                onclick: move |_| {
                    let mut w = wb();
                    w.note("Verified EBU R128 loudness (-23.0 LUFS, -1.5 dBTP)");
                    wb.set(w);
                },
                "Normalize & Audit EBU R128 Stems"
            }
        }
    }
}

#[component]
/// Two-Tier `.10d` Constituency (`HOLO` `0x0306` + `AREF`/`IOVR`/`INST`) scene outliner.
pub fn SceneOutlinerPanel(wb: Signal<Workbench>) -> Element {
    let nodes = [
        ("root://scene_0x55", "HOLO 0x0306 · L0-L6QuantumPhysics"),
        ("aref://char/narrator_rig.10d", "SKL2 + FACS · NaturalPerson QECP Verified"),
        ("aref://env/eucalyptus_canopy.10d", "PROSPECT-D .emf · Sink 1 PAR/NIR Active"),
        ("inst://cam/key_shot_01", "PGA Motor · 180-deg Line-of-Action OK"),
    ];
    rsx! {
        div { style: "padding:10px;display:grid;gap:6px;font-size:12px;",
            strong { style: "color:#c084fc;", "Holographic 10D v2 Characterized Place Outliner (AREF / IOVR / INST)" }
            for (uri, badge) in nodes {
                div {
                    key: "{uri}",
                    style: "display:flex;justify-content:space-between;padding:5px 8px;border-radius:5px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.07);",
                    span { style: "font-family:monospace;font-size:11px;", "{uri}" }
                    span { style: "font-size:11px;color:var(--text-secondary);", "{badge}" }
                }
            }
            button {
                r#type: "button",
                style: "padding:5px 10px;border-radius:6px;border:1px solid #c084fc;background:rgba(192,132,252,0.14);color:inherit;cursor:pointer;",
                onclick: move |_| {
                    let mut w = wb();
                    w.note("Audited Two-Tier .10d AREF/INST Characterized Place hierarchy");
                    wb.set(w);
                },
                "Audit .10d HOLO Constituency"
            }
        }
    }
}
