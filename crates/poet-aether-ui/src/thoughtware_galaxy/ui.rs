//! Luminous Synth-Crafted Aether RSX Shell & 10D Thoughtware Galaxy Viewport (`WP-NP-10`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use super::galaxy_manifold::{
    resolve_anvil_execution_route, ProjectedStar2D, ThoughtwareGalaxyManifold,
    VirtualPropertyEvaluator,
};
use super::modality_lab::ALL_MODALITIES;
use super::ui_panels::{
    ModalityLabPanel, ReviewAndExportPanel, StudioPalette, UnrecordedUtfLexiconPanel,
};
use super::{GalaxyStudioSection, GalaxyTheme, ThoughtwareGalaxyState};
use aether::prelude::*;

#[component]
pub fn ThoughtwareGalaxyStudioBay(#[props(default)] initial_section: Option<GalaxyStudioSection>) -> Element {
    let mut state = use_signal(|| {
        let mut s = ThoughtwareGalaxyState::default();
        if let Some(sec) = initial_section {
            s.active_section = sec;
        }
        s
    });

    let mut ve_label = use_signal(|| String::from("Youth & Trauma-Affected Housing Cohort"));
    let mut ve_query = use_signal(|| String::from("housing inquiry 0x30"));
    let mut ve_pearl = use_signal(|| String::from("written_async_intake"));
    let mut vp_label = use_signal(|| String::from("Vibe Sanctuary Readiness"));
    let mut vp_expr = use_signal(|| String::from("math.min(100, 48 + 42)"));
    let mut status_banner = use_signal(|| String::from("Thoughtware Galaxy Active · Anvil Native-First & 40-Modality Kernel Ready"));

    let st = state();
    let is_day = st.theme == GalaxyTheme::DaylightBotanical;
    let (bg, panel_bg, border, text_fg, muted_fg, accent, warn_fg, ok_fg, wcag_label) = if is_day {
        ("#faf6ee", "#ffffff", "#cbd5c0", "#1c1917", "#44403c", "#15803d", "#b45309", "#047857", "WCAG AAA 13.6:1")
    } else {
        ("#070b18", "#0f172a", "#1e293b", "#f8fafc", "#94a3b8", "#38bdf8", "#fbbf24", "#34d399", "WCAG AAA 14.8:1")
    };
    let pal = StudioPalette { panel_bg, border, text_fg, muted_fg, accent, warn_fg, ok_fg };

    let anvil = resolve_anvil_execution_route(st.daemon_4242_online, "windows", true, cfg!(target_arch = "wasm32"));
    let selected_star = st.galaxy.selected_beacon_id.as_ref().and_then(|id| st.galaxy.stars.iter().find(|s| &s.id == id));
    let audio_hz = selected_star.map(|s| 220.0 + s.coords_10d.sigma * 440.0).unwrap_or(432.0);

    rsx! {
        div {
            style: format!("background:{bg};color:{text_fg};border:1px solid {border};border-radius:10px;padding:12px;display:grid;gap:10px;font-size:.76rem;"),
            div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;",
                div {
                    strong { style: format!("color:{accent};font-size:.92rem;"), "🌌 Thoughtware Galaxy — Living 10D Ontology Studio" }
                    div { style: format!("color:{muted_fg};font-size:.70rem;"),
                        "{anvil.selected_backend.label()} · {wcag_label} · qualia-audio: {audio_hz:.0} Hz (A432 Harmonic)"
                    }
                }
                div { style: "display:flex;gap:6px;flex-wrap:wrap;align-items:center;",
                    button {
                        r#type: "button",
                        style: format!("background:{panel_bg};color:{text_fg};border:1px solid {border};border-radius:6px;padding:4px 9px;font-size:.70rem;cursor:pointer;"),
                        onclick: move |_| {
                            let mut s = state();
                            s.theme = match s.theme {
                                GalaxyTheme::DaylightBotanical => GalaxyTheme::StarlightGalaxy,
                                GalaxyTheme::StarlightGalaxy => GalaxyTheme::DaylightBotanical,
                            };
                            state.set(s);
                        },
                        if is_day { "☀️ Daylight Botanical (Switch to Starlight)" } else { "✨ Starlight Galaxy (Switch to Botanical)" }
                    }
                    button {
                        r#type: "button",
                        style: format!("background:{panel_bg};color:{text_fg};border:1px solid {border};border-radius:6px;padding:4px 9px;font-size:.70rem;cursor:pointer;"),
                        onclick: move |_| {
                            let mut s = state();
                            s.daemon_4242_online = !s.daemon_4242_online;
                            state.set(s);
                        },
                        if st.daemon_4242_online { "⚡ :4242 Native Active" } else { "🌐 :4242 Offline (WASM Fallback)" }
                    }
                    button {
                        r#type: "button",
                        style: format!("background:{accent};color:#ffffff;border:none;border-radius:6px;padding:4px 10px;font-size:.70rem;font-weight:700;cursor:pointer;"),
                        onclick: move |_| {
                            let mut s = state();
                            s.galaxy = ThoughtwareGalaxyManifold::homelessness_civics_preset();
                            status_banner.set("Loaded Homelessness & Civics Service-Pattern Inquiry 10D Preset".into());
                            state.set(s);
                        },
                        "🏛️ Civics Homelessness Preset"
                    }
                }
            }

            div { style: "display:flex;gap:6px;flex-wrap:wrap;",
                for sec in GalaxyStudioSection::ALL {
                    button {
                        r#type: "button",
                        style: if st.active_section == sec {
                            format!("background:{accent};color:#ffffff;border:none;border-radius:6px;padding:5px 10px;font-size:.72rem;font-weight:700;cursor:pointer;")
                        } else {
                            format!("background:{panel_bg};color:{text_fg};border:1px solid {border};border-radius:6px;padding:5px 10px;font-size:.72rem;cursor:pointer;")
                        },
                        onclick: move |_| {
                            let mut s = state();
                            s.active_section = sec;
                            state.set(s);
                        },
                        "{sec.title()}"
                    }
                }
            }

            div { style: format!("background:{panel_bg};border:1px solid {border};border-radius:6px;padding:6px 10px;color:{ok_fg};font-size:.71rem;"),
                "● {status_banner} · Stars: {st.galaxy.stars.len()} · Virtuals: {st.galaxy.virtual_entities.len()}E/{st.galaxy.virtual_properties.len()}P · Unrecorded Terms: {st.lexicon.terms.len()} · Modalities: {ALL_MODALITIES.len()}"
            }

            match st.active_section {
                GalaxyStudioSection::GalaxyManifold => {
                    let mut proj_buf = [ProjectedStar2D::default(); 32];
                    let count = st.galaxy.project_beacons(640, 230, &mut proj_buf);
                    let projected = &proj_buf[..count];
                    rsx! {
                        div { style: "display:grid;gap:10px;",
                            div { style: format!("background:{panel_bg};border:1px solid {border};border-radius:8px;padding:8px;display:grid;gap:6px;"),
                                div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;",
                                    strong { "10D Thoughtware Galaxy ([q,v,w,x,y,z,t,α,μ,σ] · HOLO 0x0306 + Q42EMF64)" }
                                    div { style: "display:flex;gap:8px;align-items:center;",
                                        label { style: "font-size:.68rem;", "Yaw: {st.galaxy.orbit_ry_deg:.0}°" }
                                        input {
                                            r#type: "range", min: "-180", max: "180", value: "{st.galaxy.orbit_ry_deg as i32}",
                                            oninput: move |e| if let Ok(v) = e.value().parse::<f64>() {
                                                let mut s = state(); s.galaxy.orbit_ry_deg = v; state.set(s);
                                            }
                                        }
                                        label { style: "font-size:.68rem;", "Zoom: {st.galaxy.zoom:.1}x" }
                                        input {
                                            r#type: "range", min: "6", max: "20", value: "{(st.galaxy.zoom * 10.0) as i32}",
                                            oninput: move |e| if let Ok(v) = e.value().parse::<f64>() {
                                                let mut s = state(); s.galaxy.zoom = v / 10.0; state.set(s);
                                            }
                                        }
                                    }
                                }
                                svg {
                                    view_box: "0 0 640 230",
                                    style: format!("width:100%;height:230px;border-radius:6px;background:{};border:1px solid {border};", if is_day { "#f0ede4" } else { "#040814" }),
                                    for fil in st.galaxy.filaments.iter() {
                                        if let (Some(src_idx), Some(dst_idx)) = (
                                            st.galaxy.stars.iter().position(|x| x.id == fil.source_id),
                                            st.galaxy.stars.iter().position(|x| x.id == fil.target_id),
                                        ) {
                                            if let (Some(a), Some(b)) = (projected.get(src_idx), projected.get(dst_idx)) {
                                                line {
                                                    x1: "{a.screen_x:.1}", y1: "{a.screen_y:.1}",
                                                    x2: "{b.screen_x:.1}", y2: "{b.screen_y:.1}",
                                                    stroke: if fil.is_paraconsistent_tension() { "#ef4444" } else { accent },
                                                    stroke_width: if fil.is_paraconsistent_tension() { "2.6" } else { "1.6" },
                                                    stroke_dasharray: if fil.is_paraconsistent_tension() { "5 3" } else { "none" },
                                                }
                                            }
                                        }
                                    }
                                    for p in projected.iter() {
                                        if let Some(star) = st.galaxy.stars.get(p.source_index) {
                                            {
                                                let sid = star.id.clone();
                                                let is_sel = st.galaxy.selected_beacon_id.as_deref() == Some(sid.as_str());
                                                let ring_r = p.radius_px + if is_sel { 5.0 } else { 2.0 };
                                                let text_x = p.screen_x + p.radius_px + 5.0;
                                                let text_y = p.screen_y + 3.0;
                                                let fill_hex = format!("rgb({},{},{})", p.rgb.0, p.rgb.1, p.rgb.2);
                                                rsx! {
                                                    g {
                                                        key: "{sid}", style: "cursor:pointer;",
                                                        onclick: move |_| {
                                                            let mut s = state();
                                                            s.galaxy.selected_beacon_id = Some(sid.clone());
                                                            status_banner.set(format!("Selected HOLO 0x0306 beacon {sid}"));
                                                            state.set(s);
                                                        },
                                                        circle {
                                                            cx: "{p.screen_x:.1}", cy: "{p.screen_y:.1}", r: "{ring_r:.1}",
                                                            fill: "none", stroke: if is_sel { "#fbbf24" } else { &*fill_hex },
                                                            stroke_width: if is_sel { "2.4" } else { "1.0" }, stroke_opacity: "0.75",
                                                        }
                                                        circle { cx: "{p.screen_x:.1}", cy: "{p.screen_y:.1}", r: "{p.radius_px}", fill: "{fill_hex}" }
                                                        text { x: "{text_x:.1}", y: "{text_y:.1}", fill: "{text_fg}", font_size: "10", "{star.label}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:8px;",
                                div { style: format!("background:{panel_bg};border:1px solid {border};border-radius:8px;padding:8px;display:grid;gap:4px;"),
                                    strong { "Selected .10d HOLO Star & Bijective Physical Twin" }
                                    if let Some(star) = selected_star {
                                        div { style: "font-weight:700;", "{star.label} ({star.rdf_class})" }
                                        div { style: format!("color:{muted_fg};font-family:monospace;font-size:.68rem;"),
                                            "LOD k={star.harmonic_lod_k} · Raymarch <= {star.max_raymarch_steps} · δS={star.stationary_action_delta_s} · α={star.coords_10d.alpha:.2} σ={star.coords_10d.sigma:.2}"
                                        }
                                        if let Some(ref twin) = star.physical_twin {
                                            div { style: format!("color:{ok_fg};font-size:.70rem;border-top:1px solid {border};padding-top:4px;"),
                                                "🔗 Twin [{twin.domain.label()}]: {twin.asset_uri} ({twin.m64_record_ref}) — {twin.summary}"
                                            }
                                        }
                                    }
                                }
                                div { style: format!("background:{panel_bg};border:1px solid {border};border-radius:8px;padding:8px;display:grid;gap:5px;"),
                                    strong { "VirtualEntity & VirtualProperty Composer (Zero .q42 Bloat)" }
                                    div { style: "display:flex;gap:4px;flex-wrap:wrap;",
                                        input { r#type: "text", style: "flex:1;min-width:120px;padding:4px;", value: "{ve_label}", oninput: move |e| ve_label.set(e.value()) }
                                        input { r#type: "text", style: "width:120px;padding:4px;", value: "{ve_query}", oninput: move |e| ve_query.set(e.value()) }
                                        input { r#type: "text", style: "width:120px;padding:4px;", placeholder: "Pearl do(var)", value: "{ve_pearl}", oninput: move |e| ve_pearl.set(e.value()) }
                                        button {
                                            r#type: "button", style: format!("background:{accent};color:#fff;border:none;border-radius:4px;padding:4px 8px;cursor:pointer;"),
                                            onclick: move |_| { let mut s = state(); s.galaxy.add_virtual_entity(&ve_label(), &ve_query(), Some(&ve_pearl())); state.set(s); },
                                            "+ VirtualEntity"
                                        }
                                    }
                                    div { style: "display:flex;gap:4px;flex-wrap:wrap;",
                                        input { r#type: "text", style: "flex:1;min-width:120px;padding:4px;", value: "{vp_label}", oninput: move |e| vp_label.set(e.value()) }
                                        input { r#type: "text", style: "width:140px;padding:4px;", value: "{vp_expr}", oninput: move |e| vp_expr.set(e.value()) }
                                        button {
                                            r#type: "button", style: format!("background:{ok_fg};color:#fff;border:none;border-radius:4px;padding:4px 8px;cursor:pointer;"),
                                            onclick: move |_| { let mut s = state(); s.galaxy.add_virtual_property(&vp_label(), VirtualPropertyEvaluator::VibeReactiveCell, &vp_expr()); state.set(s); },
                                            "+ VirtualProperty (Vibe)"
                                        }
                                    }
                                    for ve in st.galaxy.virtual_entities.iter() {
                                        div { key: "{ve.id}", style: format!("font-size:.69rem;color:{warn_fg};"), "◆ {ve.label}: {ve.evaluated_count} projected members" }
                                    }
                                    for vp in st.galaxy.virtual_properties.iter() {
                                        div { key: "{vp.id}", style: format!("font-size:.69rem;color:{ok_fg};"), "↗ {vp.label}: {vp.evaluated_value_display}" }
                                    }
                                }
                            }
                        }
                    }
                },
                GalaxyStudioSection::UnrecordedUtfLexicon => rsx! { UnrecordedUtfLexiconPanel { state, status_banner, pal } },
                GalaxyStudioSection::ModalityLab => rsx! { ModalityLabPanel { state, pal } },
                GalaxyStudioSection::ReviewAndExport => rsx! { ReviewAndExportPanel { state, status_banner, pal } },
            }
        }
    }
}
