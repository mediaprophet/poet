//! Flick-Exact (`1 / 705,600,000 s`) `.otio` Storyboard & 6-Channel Previs Conditioning Guide Timeline.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

pub const STUDIO_FLICKS_PER_SECOND: u64 = 705_600_000;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OtioGreasePencilStroke {
    pub points_uv: Vec<[f32; 2]>,
    pub stroke_radius_px: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimelineShotClip {
    pub shot_id: String,
    pub start_flick: u64,
    pub duration_flicks: u64,
    pub dirty_cache_hit: bool,
    pub has_grease_pencil_drawover: bool,
    pub grease_pencil_strokes: Vec<OtioGreasePencilStroke>,
    pub sanctuary_tainted_local_only: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryboardOtioTimelineState {
    pub fps: u32,
    pub playhead_flick: u64,
    pub clips: Vec<TimelineShotClip>,
}

impl StoryboardOtioTimelineState {
    pub fn total_duration_flicks(&self) -> u64 {
        self.clips.iter().map(|c| c.duration_flicks).sum()
    }

    pub fn active_shot_at_playhead(&self) -> Option<&TimelineShotClip> {
        self.clips.iter().find(|c| {
            self.playhead_flick >= c.start_flick
                && self.playhead_flick < c.start_flick.saturating_add(c.duration_flicks)
        })
    }
}

#[component]
pub fn StoryboardOtioTimelinePanel(state: StoryboardOtioTimelineState) -> Element {
    let total_s = (state.total_duration_flicks() as f64) / (STUDIO_FLICKS_PER_SECOND as f64);
    rsx! {
        section {
            class: "poet-story-otio-timeline",
            header {
                h3 { "Storyboard & .otio Previs Timeline ({state.fps} fps | {total_s:.2} s | 6-Channel Sink 0 Rgba16Float AOVs)" }
            }
            div {
                class: "timeline-track",
                for clip in state.clips.iter() {
                    div {
                        key: "{clip.shot_id}",
                        "{clip.shot_id}: {clip.duration_flicks} flicks [CacheHit: {clip.dirty_cache_hit} | SanctuaryLocal: {clip.sanctuary_tainted_local_only}]"
                    }
                }
            }
        }
    }
}
