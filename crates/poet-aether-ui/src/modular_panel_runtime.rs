//! Modular `.pcon.json` Panel Runtime — 20 declarative domain authoring panels bound
//! directly to verified canonical Hypermedia morphisms.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use std::collections::BTreeMap;

use aether::prelude::*;
use serde::{Deserialize, Serialize};

use crate::morphism_studio::invoke_morphism_json;
use crate::store::Workbench;

/// Single parameter control widget inside a `.pcon.json` modular panel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularWidgetSpec {
    pub key: String,
    pub label: String,
    pub default_value: String,
}

/// Declarative morphism invocation button inside a `.pcon.json` modular panel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularActionSpec {
    pub label: String,
    pub morphism: String,
    pub args: String,
}

/// Parsed `.pcon.json` modular authoring panel specification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModularPanelSpec {
    pub id: String,
    pub title: String,
    pub category: String,
    pub widgets: Vec<ModularWidgetSpec>,
    pub actions: Vec<ModularActionSpec>,
}

impl ModularPanelSpec {
    /// Parses a `.pcon.json` panel descriptor from UTF-8 JSON.
    pub fn from_json(src: &str) -> Result<Self, String> {
        serde_json::from_str(src).map_err(|e| format!("Invalid .pcon.json spec: {e}"))
    }

    /// Collects default widget values keyed by `widget.key`.
    pub fn default_values(&self) -> BTreeMap<String, String> {
        self.widgets
            .iter()
            .map(|w| (w.key.clone(), w.default_value.clone()))
            .collect()
    }

    /// Substitutes `{{key}}` placeholders in `template` using current widget `values`.
    pub fn render_args(template: &str, values: &BTreeMap<String, String>) -> String {
        let mut out = template.to_string();
        for (k, v) in values {
            let needle = format!("{{{{{k}}}}}");
            out = out.replace(&needle, v);
        }
        out
    }
}

fn panel(
    id: &str,
    title: &str,
    category: &str,
    w_key: &str,
    w_label: &str,
    w_default: &str,
    act_label: &str,
    morphism: &str,
    args: &str,
) -> ModularPanelSpec {
    ModularPanelSpec {
        id: id.to_string(),
        title: title.to_string(),
        category: category.to_string(),
        widgets: vec![ModularWidgetSpec {
            key: w_key.to_string(),
            label: w_label.to_string(),
            default_value: w_default.to_string(),
        }],
        actions: vec![ModularActionSpec {
            label: act_label.to_string(),
            morphism: morphism.to_string(),
            args: args.to_string(),
        }],
    }
}

/// Returns all 20 built-in `.pcon.json` modular studio panels across Poet's authoring domains.
pub fn builtin_modular_panels() -> Vec<ModularPanelSpec> {
    vec![
        panel(
            "anim-representation-studio",
            "Animation Authoring & Rational Flick Lattice",
            "kinetics",
            "count",
            "Sampled Frames",
            "24",
            "Sample Exact Flick Frames",
            "hypermedia.kinetics.sample_frames",
            r#"{"numerator":24,"denominator":1,"count":{{count}}}"#,
        ),
        panel(
            "locus-sketch-constructor",
            "Parametric 2D Locus Constructor",
            "locus",
            "segments",
            "Circle Segments",
            "24",
            "Construct Parametric Circle",
            "hypermedia.locus.construct",
            r#"{"shape":"circle","radius":12.0,"segments":{{segments}}}"#,
        ),
        panel(
            "story-animatic-compiler",
            "Story Breakdown, 6-Channel Previs & OTIO Animatic",
            "chronicle",
            "panels",
            "Storyboard Panels",
            "96",
            "Compile Story Animatic",
            "hypermedia.chronicle.compile_script_breakdown_storyboard_and_animatic",
            r#"{"scene_count":12,"panel_count":{{panels}},"total_duration_s":180.0}"#,
        ),
        panel(
            "deep-exr-holdout-comp",
            "Deep EXR Volumetric & Holdout Compositor",
            "radiance",
            "spp",
            "Deep Samples / Pixel",
            "6",
            "Composite Deep EXR",
            "hypermedia.radiance.composite_deep_exr_holdouts_and_volumetrics",
            r#"{"alpha_front":0.6,"alpha_back":0.7,"deep_samples_per_px":{{spp}}}"#,
        ),
        panel(
            "broadcast-harding-qc",
            "EBU R128 Loudness & Harding <3 Hz Flash QC",
            "chronicle",
            "lufs",
            "Target Integrated LUFS",
            "-23.0",
            "Run Broadcast & Harding QC",
            "hypermedia.chronicle.verify_broadcast_qc_gamut_loudness_cadence",
            r#"{"integrated_lufs":{{lufs}},"true_peak_dbtp":-1.5,"black_frames":0,"gamut_violations":0}"#,
        ),
        panel(
            "nle-ripple-trim-bay",
            "Flick-Exact NLE Ripple & Roll Trim",
            "chronicle",
            "frames",
            "Clip Duration Frames",
            "240",
            "Trim Timeline in Exact Flicks",
            "hypermedia.chronicle.trim_ripple_roll_slip_slide_timeline",
            r#"{"clip_duration_frames":{{frames}},"trim_delta_frames":-12,"edit_mode":"ripple"}"#,
        ),
        panel(
            "cinema-raw-aces-bay",
            "Cinema RAW & ACES IDT Grade",
            "chronicle",
            "iso",
            "Exposure Index (ISO)",
            "800",
            "Develop Cinema RAW",
            "hypermedia.chronicle.develop_cinema_raw_and_aces_idt_log_pipeline",
            r#"{"iso":{{iso}},"exposure_ev":0.5,"camera_idt":"ARRI_LogC4_AWG4_to_ACES2065_1"}"#,
        ),
        panel(
            "multicam-fingerprint-sync",
            "Multicam GCC-PHAT Audio & Timecode Sync",
            "chronicle",
            "angles",
            "Camera Angles",
            "4",
            "Synchronize Multicam Angles",
            "hypermedia.chronicle.sync_multicam_audio_fingerprint_and_timecode",
            r#"{"camera_angles":{{angles}},"sample_rate_hz":48000,"offset_samples":1920}"#,
        ),
        panel(
            "scene-cut-boundary-detector",
            "Histogram Shot-Boundary Detector",
            "chronicle",
            "frames",
            "Scanned Frames",
            "1440",
            "Detect Shot Cuts",
            "hypermedia.chronicle.detect_scene_cuts_and_shot_boundaries",
            r#"{"frame_count":{{frames}},"histogram_diff_peak":0.62,"threshold":0.35}"#,
        ),
        panel(
            "optical-flow-speed-ramp",
            "Optical-Flow Speed Ramp Retimer",
            "chronicle",
            "src",
            "Source Frames",
            "120",
            "Synthesize Optical-Flow Retime",
            "hypermedia.chronicle.retime_speed_ramp_optical_flow",
            r#"{"source_frames":{{src}},"speed_multiplier":0.5}"#,
        ),
        panel(
            "editorial-transition-studio",
            "Smoothstep Editorial Transition Studio",
            "chronicle",
            "progress",
            "Transition Progress",
            "0.5",
            "Render Transition Blend",
            "hypermedia.chronicle.render_editorial_transition_library",
            r#"{"progress":{{progress}},"transition_kind":"cross_dissolve"}"#,
        ),
        panel(
            "secondary-hsl-power-window",
            "Secondary HSL Qualifier & Power Window",
            "chronicle",
            "hue",
            "Hue Center (deg)",
            "25.0",
            "Evaluate HSL Qualifier",
            "hypermedia.chronicle.grade_secondary_hsl_qualifier_and_power_windows",
            r#"{"hue_center_deg":{{hue}},"hue_width_deg":30.0,"softness":0.2}"#,
        ),
        panel(
            "relight-25d-normals-pass",
            "2.5D Relighting over Surface Normals",
            "radiance",
            "gain",
            "Light Intensity",
            "2.5",
            "Relight 2.5D Pass",
            "hypermedia.radiance.relight_25d_normals_position_pass",
            r#"{"n_dot_l":0.75,"light_intensity":{{gain}},"albedo":0.6}"#,
        ),
        panel(
            "zdepth-thin-lens-bokeh",
            "Thin-Lens Z-Depth Optical Bokeh",
            "radiance",
            "focal",
            "Focal Length (mm)",
            "50.0",
            "Compute Thin-Lens Bokeh",
            "hypermedia.radiance.defocus_zdepth_optical_bokeh",
            r#"{"focus_dist_m":4.0,"object_dist_m":10.0,"focal_mm":{{focal}},"fstop":2.0}"#,
        ),
        panel(
            "smart-vector-surface-paint",
            "Smart Vector Paint & Surface Tracker",
            "radiance",
            "frames",
            "Propagated Frames",
            "120",
            "Propagate Vector Paint",
            "hypermedia.radiance.vector_smart_paint_and_surface_tracker",
            r#"{"reference_frame":50,"propagated_frames":{{frames}},"mesh_quads":256}"#,
        ),
        panel(
            "aov-channel-shuffle-matte",
            "AOV Channel Shuffle & Matte Erode",
            "radiance",
            "aovs",
            "AOV Layer Count",
            "6",
            "Shuffle AOV Channels",
            "hypermedia.radiance.merge_channel_shuffle_and_matte_erode_filter",
            r#"{"aov_count":{{aovs}},"erode_px":1.0,"premultiplied":true}"#,
        ),
        panel(
            "equirect-360-cubemap-rig",
            "360 Equirectangular to Cubemap Rig",
            "radiance",
            "width",
            "Equirect Width (px)",
            "4096",
            "Project 360 Cubemap",
            "hypermedia.radiance.project_360_equirect_cubemap_fisheye",
            r#"{"equirect_w_px":{{width}},"target_proj":"cubemap"}"#,
        ),
        panel(
            "stereo-disparity-window",
            "Stereoscopic Disparity & Floating Window",
            "radiance",
            "ia",
            "Interaxial (mm)",
            "63.5",
            "Align Stereo Disparity",
            "hypermedia.radiance.align_stereoscopic_disparity_and_floating_window",
            r#"{"interaxial_mm":{{ia}},"convergence_m":3.0,"focal_mm":35.0}"#,
        ),
        panel(
            "anamorphic-lens-flare-rig",
            "Anamorphic Optical Ghost & Streak Rig",
            "radiance",
            "elements",
            "Optical Elements",
            "7",
            "Synthesize Anamorphic Flare",
            "hypermedia.radiance.synthesize_anamorphic_optical_lens_flare_rig",
            r#"{"squeeze_ratio":2.0,"optical_elements":{{elements}},"streak_gain":0.65}"#,
        ),
        panel(
            "chapter-accessibility-mux",
            "Chapter Menus & Multilingual Accessibility Mux",
            "chronicle",
            "chapters",
            "Chapter Count",
            "12",
            "Compile Chapter & TTML Tracks",
            "hypermedia.chronicle.author_chapter_menus_and_interactive_playlist",
            r#"{"chapter_count":{{chapters}},"subtitle_tracks":4,"audio_tracks":2}"#,
        ),
    ]
}

/// Looks up one of the 20 built-in `.pcon.json` panels by identifier.
pub fn find_builtin_panel(id: &str) -> Option<ModularPanelSpec> {
    builtin_modular_panels().into_iter().find(|p| p.id == id)
}

#[component]
/// Renders an interactive `.pcon.json` modular authoring panel.
pub fn ModularPanelView(spec: ModularPanelSpec, wb: Signal<Workbench>) -> Element {
    let init_vals = spec.default_values();
    let mut values = use_signal(move || init_vals);
    let mut receipt = use_signal(String::new);

    rsx! {
        div { style: "padding:10px;display:grid;gap:8px;font-size:12px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;",
                strong { style: "color:var(--accent-cyan);", "{spec.title}" }
                span { style: "font-family:monospace;font-size:11px;color:var(--text-secondary);", "[pcon:{spec.id}]" }
            }
            for w in spec.widgets.iter() {
                {
                    let k = w.key.clone();
                    let cur = values().get(&k).cloned().unwrap_or_default();
                    rsx! {
                        label { key: "{w.key}", style: "display:grid;gap:3px;",
                            span { style: "font-size:11px;color:var(--text-secondary);", "{w.label}" }
                            input {
                                value: "{cur}",
                                style: "padding:5px 8px;border-radius:5px;border:1px solid rgba(255,255,255,0.12);background:rgba(0,0,0,0.35);color:inherit;",
                                oninput: move |ev| {
                                    let mut map = values();
                                    map.insert(k.clone(), ev.value());
                                    values.set(map);
                                },
                            }
                        }
                    }
                }
            }
            for act in spec.actions.iter() {
                {
                    let morph = act.morphism.clone();
                    let tmpl = act.args.clone();
                    let lbl = act.label.clone();
                    rsx! {
                        button {
                            key: "{act.label}",
                            r#type: "button",
                            style: "padding:6px 10px;border-radius:6px;border:1px solid var(--accent-emerald);background:rgba(16,185,129,0.15);color:inherit;cursor:pointer;",
                            onclick: move |_| {
                                let args = ModularPanelSpec::render_args(&tmpl, &values());
                                let out = invoke_morphism_json(&morph, &args);
                                let mut w = wb();
                                if out.ok {
                                    w.note(format!("Executed {}", out.canonical_id));
                                    receipt.set(out.output_json);
                                } else {
                                    let err = out.diagnostic.unwrap_or_else(|| "Failed".into());
                                    w.note(err.clone());
                                    receipt.set(err);
                                }
                                wb.set(w);
                            },
                            "{lbl}"
                        }
                    }
                }
            }
            if !receipt().is_empty() {
                pre { style: "margin:0;padding:6px;border-radius:5px;background:rgba(0,0,0,0.4);font-size:11px;overflow-x:auto;",
                    "{receipt}"
                }
            }
        }
    }
}

#[component]
/// Gallery selector across all 20 built-in `.pcon.json` modular panels.
pub fn ModularPanelGallery(wb: Signal<Workbench>) -> Element {
    let panels = builtin_modular_panels();
    let mut selected = use_signal(|| "anim-representation-studio".to_string());
    let active_spec = panels
        .iter()
        .find(|p| p.id == selected())
        .cloned()
        .unwrap_or_else(|| panels[0].clone());

    rsx! {
        div { style: "padding:10px;display:grid;gap:8px;",
            select {
                value: "{selected}",
                style: "padding:6px 8px;border-radius:6px;background:rgba(0,0,0,0.45);color:inherit;border:1px solid rgba(255,255,255,0.14);",
                onchange: move |ev| selected.set(ev.value()),
                for p in panels.iter() {
                    option { key: "{p.id}", value: "{p.id}", "{p.title} ({p.category})" }
                }
            }
            ModularPanelView { spec: active_spec, wb }
        }
    }
}
