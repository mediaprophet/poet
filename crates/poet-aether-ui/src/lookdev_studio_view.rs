//! Aether RSX View for the Zero-Rebuild Live Look-Dev Studio & Hardware Tier Emulator (`WP-SOTA-18`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use crate::lookdev_studio::{
    DisplayRigTopology, FaunaSensoriumProfile, GradingLutPreset, HardwareTierPreview,
    LookDevState, LookDevTonemapper, Matter64Preset,
};
use crate::store::Workbench;
use aether::prelude::*;

#[component]
/// Live zero-rebuild Look-Dev Studio & Hardware Tier Emulator panel.
pub fn LookDevStudioPanel(wb: Signal<Workbench>) -> Element {
    let local_lookdev = use_signal(LookDevState::default);
    let mut lookdev = try_consume_context::<Signal<LookDevState>>().unwrap_or(local_lookdev);
    let mut custom_cols = use_signal(|| 6_u32);
    let mut custom_rows = use_signal(|| 3_u32);

    let st = lookdev();
    let m64 = st.material_dag.matter64;
    let fov_deg = st.camera_lens.vertical_fov_deg();
    let hyperfocal_m = st.camera_lens.hyperfocal_distance_m();
    let exp_scale = st.linear_exposure_scale();

    rsx! {
        div {
            class: "lookdev-studio-panel",
            "data-lookdev-rev": "{st.live_revision}",
            "data-rebuild-required": "{st.rebuild_required}",
            style: "padding:12px;display:grid;gap:10px;font-size:12px;color:var(--text-primary,#e2e8f0);",

            // Header bar with live zero-rebuild indicator
            div { style: "display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;border-bottom:1px solid rgba(148,163,184,0.18);padding-bottom:8px;",
                div {
                    strong { style: "color:var(--accent-cyan,#38bdf8);font-size:13px;", "Live Look-Dev Studio & Multi-Tier Emulator" }
                    div { style: "font-size:10px;color:var(--text-muted,#94a3b8);",
                        "Zero-rebuild Etalon uniform hot-reload · Characterized Place & Form physical inspection"
                    }
                }
                div { style: "display:flex;gap:8px;align-items:center;",
                    span {
                        style: "padding:2px 8px;border-radius:999px;font-size:10px;font-family:var(--font-mono);background:rgba(16,185,129,0.15);border:1px solid rgba(16,185,129,0.4);color:#34d399;",
                        "Live Rev #{st.live_revision} · 0 Rebuilds"
                    }
                    span {
                        style: "padding:2px 8px;border-radius:999px;font-size:10px;font-family:var(--font-mono);background:rgba(56,189,248,0.12);border:1px solid rgba(56,189,248,0.35);color:#38bdf8;",
                        "{st.hardware_tier.label()} · {st.display_rig.display_count()} Display(s)"
                    }
                }
            }

            // One-Click Hardware Tier Emulator & Display-Rig Topology
            div { style: "display:grid;gap:6px;padding:8px;border-radius:8px;background:rgba(255,255,255,0.025);border:1px solid rgba(148,163,184,0.16);",
                strong { style: "font-size:11px;color:#c084fc;", "One-Click Hardware Tier Emulator (Anvil Specializer Preview)" }
                div { style: "display:flex;flex-wrap:wrap;gap:6px;",
                    for tier in HardwareTierPreview::ALL {
                        button {
                            key: "{tier.id()}",
                            r#type: "button",
                            style: pill_btn_style(st.hardware_tier == tier, "#c084fc"),
                            onclick: move |_| {
                                let mut next = lookdev();
                                next.set_hardware_tier(tier);
                                lookdev.set(next);
                                let mut w = wb();
                                w.note(format!("Emulating {} ({})", tier.label(), tier.budget_summary()));
                                wb.set(w);
                            },
                            "{tier.label()}"
                        }
                    }
                }
                div { style: "font-size:10px;color:var(--text-secondary,#94a3b8);font-family:var(--font-mono);",
                    "{st.hardware_tier.budget_summary()}"
                }
                div { style: "display:flex;flex-wrap:wrap;gap:6px;align-items:center;margin-top:4px;",
                    span { style: "font-size:10px;color:var(--text-muted,#94a3b8);", "Display Rig Topology:" }
                    for (id, lbl, rig) in [
                        ("single", "Single Monitor", DisplayRigTopology::SingleMonitor),
                        ("triple", "Triple Monitor Desk", DisplayRigTopology::TripleMonitorDesk),
                        ("wall4x4", "Wall 4x4", DisplayRigTopology::Wall4x4),
                        ("dome", "Full Dome", DisplayRigTopology::FullDome),
                    ] {
                        button {
                            key: "{id}",
                            r#type: "button",
                            style: pill_btn_style(st.display_rig == rig, "#38bdf8"),
                            onclick: move |_| {
                                let mut next = lookdev();
                                next.set_display_rig(rig.clone());
                                lookdev.set(next);
                            },
                            "{lbl}"
                        }
                    }
                    button {
                        r#type: "button",
                        style: pill_btn_style(matches!(st.display_rig, DisplayRigTopology::CustomGrid { .. }), "#38bdf8"),
                        onclick: move |_| {
                            let mut next = lookdev();
                            next.set_display_rig(DisplayRigTopology::CustomGrid {
                                cols: custom_cols(),
                                rows: custom_rows(),
                                label: "Custom Array".into(),
                            });
                            lookdev.set(next);
                        },
                        "Custom {custom_cols()}x{custom_rows()}"
                    }
                    input {
                        r#type: "number",
                        min: "1",
                        value: "{custom_cols}",
                        title: "Custom display columns (unbounded)",
                        style: "width:48px;background:#0f172a;color:#e2e8f0;border:1px solid rgba(148,163,184,0.25);border-radius:4px;padding:2px 4px;font-size:10px;",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<u32>() {
                                custom_cols.set(v.max(1));
                            }
                        }
                    }
                    span { "×" }
                    input {
                        r#type: "number",
                        min: "1",
                        value: "{custom_rows}",
                        title: "Custom display rows (unbounded)",
                        style: "width:48px;background:#0f172a;color:#e2e8f0;border:1px solid rgba(148,163,184,0.25);border-radius:4px;padding:2px 4px;font-size:10px;",
                        oninput: move |e| {
                            if let Ok(v) = e.value().parse::<u32>() {
                                custom_rows.set(v.max(1));
                            }
                        }
                    }
                }
            }

            // 2-column control deck: Atmosphere & Tone | Material DAG & Matter64
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:10px;",
                // Column 1: Sun/Sky + Exposure/Tonemap/LUT + Camera Lens
                div { style: "display:grid;gap:8px;padding:8px;border-radius:8px;background:rgba(255,255,255,0.02);border:1px solid rgba(148,163,184,0.14);",
                    strong { style: "font-size:11px;color:#fbbf24;", "Atmosphere, Exposure & Grading" }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Sun Azimuth: {st.sun_azimuth_deg:.1}°" }
                        input {
                            r#type: "range", min: "0", max: "360", step: "1", value: "{st.sun_azimuth_deg}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    let mut next = lookdev();
                                    next.set_sun_azimuth(v);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Sun Elevation: {st.sun_elevation_deg:.1}°" }
                        input {
                            r#type: "range", min: "-10", max: "90", step: "0.5", value: "{st.sun_elevation_deg}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    let mut next = lookdev();
                                    next.set_sun_elevation(v);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Sky Turbidity: {st.sky_turbidity:.2}" }
                        input {
                            r#type: "range", min: "1.0", max: "10.0", step: "0.1", value: "{st.sky_turbidity}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    let mut next = lookdev();
                                    next.set_sky_turbidity(v);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Exposure: {st.exposure_ev:+.2} EV (×{exp_scale:.3})" }
                        input {
                            r#type: "range", min: "-6.0", max: "6.0", step: "0.1", value: "{st.exposure_ev}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f64>() {
                                    let mut next = lookdev();
                                    next.set_exposure_ev(v);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                    div { style: "display:flex;gap:6px;flex-wrap:wrap;",
                        for tm in LookDevTonemapper::ALL {
                            button {
                                key: "{tm.id()}",
                                r#type: "button",
                                style: pill_btn_style(st.tonemapper == tm, "#fbbf24"),
                                onclick: move |_| {
                                    let mut next = lookdev();
                                    next.set_tonemapper(tm);
                                    lookdev.set(next);
                                },
                                "{tm.label()}"
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "3D Grading LUT:" }
                        select {
                            style: "background:#0f172a;color:#e2e8f0;border:1px solid rgba(148,163,184,0.25);border-radius:4px;padding:4px 6px;font-size:11px;",
                            value: "{st.grading_lut.id()}",
                            onchange: move |e| {
                                let mut next = lookdev();
                                next.set_grading_lut(GradingLutPreset::from_id(&e.value()));
                                lookdev.set(next);
                            },
                            for (id, lbl) in GradingLutPreset::BUILTINS {
                                option { key: "{id}", value: "{id}", "{lbl}" }
                            }
                        }
                    }
                    strong { style: "font-size:11px;color:#38bdf8;margin-top:4px;", "Camera Lens & Biome Scatter" }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Focal Length: {st.camera_lens.focal_length_mm:.0} mm (VFOV {fov_deg:.1}°)" }
                        input {
                            r#type: "range", min: "12", max: "200", step: "1", value: "{st.camera_lens.focal_length_mm}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f32>() {
                                    let mut next = lookdev();
                                    let c = next.camera_lens;
                                    next.set_camera_lens(v, c.aperture_f_stop, c.focus_distance_m);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Aperture: f/{st.camera_lens.aperture_f_stop:.1} · Focus: {st.camera_lens.focus_distance_m:.2} m (Hyperfocal {hyperfocal_m:.1} m)" }
                        div { style: "display:grid;grid-template-columns:1fr 1fr;gap:6px;",
                            input {
                                r#type: "range", min: "1.2", max: "22.0", step: "0.2", value: "{st.camera_lens.aperture_f_stop}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let c = next.camera_lens;
                                        next.set_camera_lens(c.focal_length_mm, v, c.focus_distance_m);
                                        lookdev.set(next);
                                    }
                                }
                            }
                            input {
                                r#type: "range", min: "0.1", max: "120.0", step: "0.1", value: "{st.camera_lens.focus_distance_m}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let c = next.camera_lens;
                                        next.set_camera_lens(c.focal_length_mm, c.aperture_f_stop, v);
                                        lookdev.set(next);
                                    }
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Biome Scatter Density Multiplier: ×{st.biome_scatter_density:.2}" }
                        input {
                            r#type: "range", min: "0.0", max: "4.0", step: "0.05", value: "{st.biome_scatter_density}",
                            oninput: move |e| {
                                if let Ok(v) = e.value().parse::<f32>() {
                                    let mut next = lookdev();
                                    next.set_biome_scatter_density(v);
                                    lookdev.set(next);
                                }
                            }
                        }
                    }
                }

                // Column 2: Material DAG + Matter64 + Fauna Sensorium
                div { style: "display:grid;gap:8px;padding:8px;border-radius:8px;background:rgba(255,255,255,0.02);border:1px solid rgba(148,163,184,0.14);",
                    strong { style: "font-size:11px;color:#34d399;", "Material DAG & Matter64 (.m64) Inspector" }
                    select {
                        style: "background:#0f172a;color:#e2e8f0;border:1px solid rgba(148,163,184,0.25);border-radius:4px;padding:4px 6px;font-size:11px;",
                        value: "{st.material_dag.matter64_preset.id()}",
                        onchange: move |e| {
                            if let Some(p) = Matter64Preset::from_id(&e.value()) {
                                let mut next = lookdev();
                                next.apply_matter64_preset(p);
                                lookdev.set(next);
                            }
                        },
                        for p in Matter64Preset::ALL {
                            option { key: "{p.id()}", value: "{p.id()}", "{p.label()}" }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "Roughness: {st.material_dag.roughness:.2} · Clearcoat: {st.material_dag.clearcoat:.2}" }
                        div { style: "display:grid;grid-template-columns:1fr 1fr;gap:6px;",
                            input {
                                r#type: "range", min: "0.0", max: "1.0", step: "0.01", value: "{st.material_dag.roughness}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let d = next.material_dag;
                                        next.set_material_dag_sliders(v, d.clearcoat, d.subsurface_scattering, d.sheen, d.micro_detail_scale);
                                        lookdev.set(next);
                                    }
                                }
                            }
                            input {
                                r#type: "range", min: "0.0", max: "1.0", step: "0.01", value: "{st.material_dag.clearcoat}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let d = next.material_dag;
                                        next.set_material_dag_sliders(d.roughness, v, d.subsurface_scattering, d.sheen, d.micro_detail_scale);
                                        lookdev.set(next);
                                    }
                                }
                            }
                        }
                    }
                    label { style: "display:grid;gap:2px;font-size:11px;",
                        span { "SSS: {st.material_dag.subsurface_scattering:.2} · Sheen: {st.material_dag.sheen:.2} · Micro-Detail: ×{st.material_dag.micro_detail_scale:.2}" }
                        div { style: "display:grid;grid-template-columns:1fr 1fr 1fr;gap:6px;",
                            input {
                                r#type: "range", min: "0.0", max: "1.0", step: "0.01", value: "{st.material_dag.subsurface_scattering}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let d = next.material_dag;
                                        next.set_material_dag_sliders(d.roughness, d.clearcoat, v, d.sheen, d.micro_detail_scale);
                                        lookdev.set(next);
                                    }
                                }
                            }
                            input {
                                r#type: "range", min: "0.0", max: "1.0", step: "0.01", value: "{st.material_dag.sheen}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let d = next.material_dag;
                                        next.set_material_dag_sliders(d.roughness, d.clearcoat, d.subsurface_scattering, v, d.micro_detail_scale);
                                        lookdev.set(next);
                                    }
                                }
                            }
                            input {
                                r#type: "range", min: "0.05", max: "16.0", step: "0.05", value: "{st.material_dag.micro_detail_scale}",
                                oninput: move |e| {
                                    if let Ok(v) = e.value().parse::<f32>() {
                                        let mut next = lookdev();
                                        let d = next.material_dag;
                                        next.set_material_dag_sliders(d.roughness, d.clearcoat, d.subsurface_scattering, d.sheen, v);
                                        lookdev.set(next);
                                    }
                                }
                            }
                        }
                    }
                    // Matter64Record thermal & constitutive readout
                    div { style: "padding:6px 8px;border-radius:6px;background:rgba(15,23,42,0.75);border:1px solid rgba(52,211,153,0.25);font-family:var(--font-mono);font-size:10px;display:grid;grid-template-columns:1fr 1fr;gap:4px;",
                        span { "ρ: {m64.mass_density:.1} kg/m³" }
                        span { "E: {m64.youngs_modulus:.2e} Pa" }
                        span { "c_p: {m64.thermal_capacity:.0} J/(kg·K)" }
                        span { "k: {m64.thermal_conductivity:.2} W/(m·K)" }
                        span { "α_solar: {st.material_dag.solar_band_absorptance:.2}" }
                        span { "ε_LWIR: {m64.thermal_emissivity_lwir:.2} · T: {m64.temperature_k:.1} K" }
                    }

                    // FaunaSensoriumProfile & AssistiveCrossSpectrumLens
                    strong { style: "font-size:11px;color:#f472b6;margin-top:4px;", "Fauna Sensorium & Cross-Spectrum Observer Lens" }
                    div { style: "display:flex;flex-wrap:wrap;gap:5px;",
                        for profile in FaunaSensoriumProfile::ALL {
                            button {
                                key: "{profile.id()}",
                                r#type: "button",
                                style: pill_btn_style(st.fauna_sensorium == profile, "#f472b6"),
                                onclick: move |_| {
                                    let mut next = lookdev();
                                    next.set_fauna_sensorium(profile);
                                    lookdev.set(next);
                                },
                                "{profile.label()}"
                            }
                        }
                    }
                    div { style: "display:flex;justify-content:space-between;align-items:center;gap:8px;",
                        span { style: "font-size:10px;color:var(--text-secondary,#94a3b8);",
                            "{st.fauna_sensorium.waveband_summary()}"
                        }
                        button {
                            r#type: "button",
                            style: pill_btn_style(st.assistive_cross_spectrum_lens, "#38bdf8"),
                            onclick: move |_| {
                                let mut next = lookdev();
                                next.set_assistive_cross_spectrum(!next.assistive_cross_spectrum_lens);
                                lookdev.set(next);
                            },
                            if st.assistive_cross_spectrum_lens { "Assistive Cross-Spectrum Overlay: ON" } else { "Assistive Cross-Spectrum Overlay: OFF" }
                        }
                    }
                }
            }
        }
    }
}

fn pill_btn_style(active: bool, accent: &str) -> String {
    if active {
        format!(
            "padding:4px 8px;border-radius:6px;font-size:10px;font-weight:600;cursor:pointer;border:1px solid {accent};background:rgba(56,189,248,0.16);color:#f8fafc;"
        )
    } else {
        "padding:4px 8px;border-radius:6px;font-size:10px;cursor:pointer;border:1px solid rgba(148,163,184,0.22);background:rgba(15,23,42,0.5);color:#cbd5e1;".to_string()
    }
}
