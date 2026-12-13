//! Dual-Pane Bidirectional `Fountain` <-> `.vibe` Screenplay & Stage-Blocking Editor (`Poet Story Studio`).
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudioSceneBlock {
    pub scene_id: String,
    pub heading: String,
    pub dialogue_count: usize,
    pub vibe_blocking: String,
    pub camera_xz: [f64; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DualScriptEditorState {
    pub fountain_text: String,
    pub vibe_text: String,
    pub scenes: Vec<StudioSceneBlock>,
    pub line_of_action_180_valid: bool,
    pub violating_scene_id: Option<String>,
}

impl DualScriptEditorState {
    pub fn from_fountain_and_vibe(fountain_text: &str, existing_vibe_text: &str) -> Self {
        let preserved = extract_vibe_blocking_blocks(existing_vibe_text);
        let mut scenes = Vec::new();
        let mut active_speaker = false;

        for raw in fountain_text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                active_speaker = false;
                continue;
            }
            let up = line.to_ascii_uppercase();
            if up.starts_with("INT.") || up.starts_with("EXT.") || up.starts_with("INT/EXT.") {
                let idx = scenes.len() + 1;
                let sid = format!("scene_{idx:02}");
                let block = preserved.get(&sid).cloned().unwrap_or_else(|| {
                    format!(
                        "camera.rig({{ scene: \"{sid}\", focal_mm: 35.0, pos_xz: [0.5, -2.2] }});"
                    )
                });
                scenes.push(StudioSceneBlock {
                    scene_id: sid,
                    heading: line.to_string(),
                    dialogue_count: 0,
                    vibe_blocking: block,
                    camera_xz: [0.5, -2.2],
                });
                active_speaker = false;
            } else if let Some(rest) = line.strip_prefix("/* synth:camera_xz=") {
                if let Some(inner) = rest.strip_suffix("*/") {
                    let parts: Vec<&str> = inner.trim().split(',').collect();
                    if parts.len() == 2 {
                        if let (Ok(x), Ok(z)) = (
                            parts[0].trim().parse::<f64>(),
                            parts[1].trim().parse::<f64>(),
                        ) {
                            if let Some(sc) = scenes.last_mut() {
                                sc.camera_xz = [x, z];
                            }
                        }
                    }
                }
            } else if line.chars().all(|c| !c.is_ascii_lowercase())
                && line.chars().any(|c| c.is_ascii_uppercase())
                && line.len() <= 40
            {
                active_speaker = true;
            } else if active_speaker {
                if let Some(sc) = scenes.last_mut() {
                    sc.dialogue_count += 1;
                }
                active_speaker = false;
            }
        }

        let mut axis_ok = true;
        let mut bad_scene = None;
        let mut prev_cam: Option<[f64; 2]> = None;
        for sc in &scenes {
            if let Some(prev) = prev_cam {
                // Actor line-of-action along +X from (0,0) to (2,0): cross sign equals camera Z sign
                if (prev[1] * sc.camera_xz[1]) < 0.0 {
                    axis_ok = false;
                    bad_scene = Some(sc.scene_id.clone());
                    break;
                }
            }
            prev_cam = Some(sc.camera_xz);
        }

        let mut synced_vibe = String::from("// Poet Story Studio — Synchronized .vibe Blocking\n");
        for sc in &scenes {
            synced_vibe.push_str(&format!("// @synth-blocking-begin:{}\n", sc.scene_id));
            synced_vibe.push_str(&sc.vibe_blocking);
            synced_vibe.push('\n');
            synced_vibe.push_str("// @synth-blocking-end\n");
        }

        Self {
            fountain_text: fountain_text.to_string(),
            vibe_text: synced_vibe,
            scenes,
            line_of_action_180_valid: axis_ok,
            violating_scene_id: bad_scene,
        }
    }

    /// Reverse `.vibe` -> `Fountain` AST synchronization: propagates updated `.vibe` camera
    /// stage-blocking (`pos_xz`) back into Fountain `/* synth:camera_xz=... */` notes without
    /// clobbering existing screenplay dialogue or scene headings.
    pub fn from_vibe_to_fountain(vibe_text: &str, existing_fountain_text: &str) -> Self {
        let blocks = extract_vibe_blocking_blocks(vibe_text);
        let mut rebuilt_fountain = String::new();
        let mut scene_idx = 0usize;

        if existing_fountain_text.trim().is_empty() {
            for (sid, body) in &blocks {
                scene_idx += 1;
                let xz = parse_pos_xz_from_vibe(body).unwrap_or([0.5, -2.2]);
                rebuilt_fountain.push_str(&format!(
                    "EXT. SCENE {scene_idx:02} ({sid}) - DAY\n/* synth:camera_xz={:.2},{:.2} */\n\n",
                    xz[0], xz[1]
                ));
            }
        } else {
            let mut pending_cam_note: Option<[f64; 2]> = None;
            for raw in existing_fountain_text.lines() {
                let t = raw.trim();
                let up = t.to_ascii_uppercase();
                if up.starts_with("INT.") || up.starts_with("EXT.") || up.starts_with("INT/EXT.") {
                    scene_idx += 1;
                    let sid = format!("scene_{scene_idx:02}");
                    pending_cam_note = blocks.get(&sid).and_then(|b| parse_pos_xz_from_vibe(b));
                    rebuilt_fountain.push_str(raw);
                    rebuilt_fountain.push('\n');
                    if let Some(xz) = pending_cam_note {
                        rebuilt_fountain.push_str(&format!(
                            "/* synth:camera_xz={:.2},{:.2} */\n",
                            xz[0], xz[1]
                        ));
                    }
                } else if t.starts_with("/* synth:camera_xz=") && pending_cam_note.take().is_some()
                {
                    // Replaced by updated camera_xz note emitted right after heading.
                    continue;
                } else {
                    rebuilt_fountain.push_str(raw);
                    rebuilt_fountain.push('\n');
                }
            }
        }
        Self::from_fountain_and_vibe(&rebuilt_fountain, vibe_text)
    }
}

fn parse_pos_xz_from_vibe(block: &str) -> Option<[f64; 2]> {
    let marker = "pos_xz:";
    let idx = block.find(marker)?;
    let after = &block[idx + marker.len()..];
    let open = after.find('[')?;
    let close = after[open + 1..].find(']')?;
    let inner = &after[open + 1..open + 1 + close];
    let mut parts = inner.split(',');
    let x = parts.next()?.trim().parse::<f64>().ok()?;
    let z = parts.next()?.trim().parse::<f64>().ok()?;
    Some([x, z])
}

fn extract_vibe_blocking_blocks(vibe_src: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut active: Option<String> = None;
    let mut acc = String::new();
    for line in vibe_src.lines() {
        let t = line.trim();
        if let Some(id) = t.strip_prefix("// @synth-blocking-begin:") {
            active = Some(id.trim().to_string());
            acc.clear();
        } else if t.starts_with("// @synth-blocking-end") {
            if let Some(id) = active.take() {
                map.insert(id, acc.trim().to_string());
            }
            acc.clear();
        } else if active.is_some() {
            acc.push_str(line);
            acc.push('\n');
        }
    }
    map
}

#[component]
pub fn DualScriptEditorPanel(state: DualScriptEditorState) -> Element {
    let badge_text = if state.line_of_action_180_valid {
        "STU-09 180-DEG AXIS OK"
    } else {
        "STU-09 AXIS JUMP BLOCKED"
    };
    let badge_color = if state.line_of_action_180_valid {
        "#00E676"
    } else {
        "#FF5252"
    };

    rsx! {
        section {
            class: "poet-story-dual-script-editor",
            header {
                style: "display:flex;justify-content:space-between;align-items:center;padding:8px 12px;",
                h3 { "Dual Screenplay Editor (Fountain <-> .vibe AST)" }
                span {
                    style: "font-weight:700;color:{badge_color};",
                    "{badge_text} ({state.scenes.len()} scenes)"
                }
            }
            div {
                style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;padding:8px 12px;",
                pre { class: "fountain-pane", "{state.fountain_text}" }
                pre { class: "vibe-pane", "{state.vibe_text}" }
            }
        }
    }
}
