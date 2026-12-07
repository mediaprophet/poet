//! Typographic `±15–30 µm` differential inter-word / micro-kerning ratio encoder & decoder.
//!
//! Encodes Profile B anchor bits into adjacent inter-word gap pairs `(g_{2k}, g_{2k+1})`
//! of plain-text archival documents using dimensionless contrast ratios:
//!
//! $$R_k = \frac{g_{2k} - g_{2k+1}}{g_{2k} + g_{2k+1}}$$
//!
//! Because $R_k$ is scale-free and cancels common-mode glyph edge erosion, encoded
//! lines survive uniform photocopy stretch/shrinkage and 80% ink contrast fade.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Minimum permitted micro-kerning displacement (`±15.0 µm`).
pub const MIN_KERNING_DELTA_UM: f64 = 15.0;
/// Maximum permitted micro-kerning displacement (`±30.0 µm`).
pub const MAX_KERNING_DELTA_UM: f64 = 30.0;
/// Minimum safe nominal inter-word space width (`µm`) to maintain clean visual typography.
pub const MIN_NOMINAL_GAP_UM: f64 = 400.0;

/// Errors returned during micro-kerning encoding or decoding.
#[derive(Clone, Debug, PartialEq)]
pub enum MicroKerningError {
    InvalidDeltaUm(f64),
    InvalidNominalGapUm(f64),
    InsufficientWordGaps { required_gaps: usize, actual_gaps: usize },
    InvalidBitValue { index: usize, value: u8 },
    InvalidGapMeasurement { index: usize, value: f64 },
}

impl std::fmt::Display for MicroKerningError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDeltaUm(d) => write!(
                f,
                "micro-kerning delta {d} µm outside permitted ±15–30 µm range"
            ),
            Self::InvalidNominalGapUm(g) => {
                write!(f, "nominal inter-word gap {g} µm below {MIN_NOMINAL_GAP_UM} µm")
            }
            Self::InsufficientWordGaps {
                required_gaps,
                actual_gaps,
            } => write!(
                f,
                "plain-text line has {actual_gaps} inter-word gaps, needs at least {required_gaps}"
            ),
            Self::InvalidBitValue { index, value } => {
                write!(f, "bit {index} has invalid value {value} (expected 0 or 1)")
            }
            Self::InvalidGapMeasurement { index, value } => {
                write!(f, "observed gap {index} has non-positive or non-finite value {value}")
            }
        }
    }
}

impl std::error::Error for MicroKerningError {}

/// Configuration for `±15–30 µm` typographic differential micro-kerning modulation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MicroKerningConfig {
    /// Nominal inter-word gap in micrometres (e.g., `1200.0 µm` ≈ `3.4 pt`).
    pub nominal_gap_um: f64,
    /// Differential kerning modulation amplitude in micrometres (`15.0..=30.0 µm`).
    pub delta_um: f64,
    /// Font size in PDF points (`pt`) for rendering `TJ` kerning adjustments (`1 pt = 352.778 µm`).
    pub font_size_pt: f64,
}

impl Default for MicroKerningConfig {
    fn default() -> Self {
        Self {
            nominal_gap_um: 1200.0,
            delta_um: 24.0,
            font_size_pt: 10.0,
        }
    }
}

impl MicroKerningConfig {
    /// Validate `±15–30 µm` displacement and nominal spacing invariants.
    pub fn validate(&self) -> Result<(), MicroKerningError> {
        if !self.delta_um.is_finite()
            || !(MIN_KERNING_DELTA_UM..=MAX_KERNING_DELTA_UM).contains(&self.delta_um)
        {
            return Err(MicroKerningError::InvalidDeltaUm(self.delta_um));
        }
        if !self.nominal_gap_um.is_finite() || self.nominal_gap_um < MIN_NOMINAL_GAP_UM {
            return Err(MicroKerningError::InvalidNominalGapUm(self.nominal_gap_um));
        }
        if !self.font_size_pt.is_finite() || self.font_size_pt <= 0.0 {
            return Err(MicroKerningError::InvalidNominalGapUm(self.font_size_pt));
        }
        Ok(())
    }

    /// Expected dimensionless ratio magnitude `delta_um / nominal_gap_um`.
    pub fn expected_ratio_magnitude(&self) -> f64 {
        self.delta_um / self.nominal_gap_um
    }
}

/// Encoded plain-text line carrying differential inter-word micro-kerning gaps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MicroKerningLine {
    pub words: Vec<String>,
    pub gap_widths_um: Vec<f64>,
    pub encoded_bits: usize,
    pub nominal_ratios: Vec<f64>,
    /// PDF `TJ` operator array expressing exact 1/1000-em kerning displacements.
    pub pdf_tj_expression: String,
}

/// Decoded micro-kerning result with dimensionless gap ratios and soft LLRs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MicroKerningDecoded {
    pub bits: Vec<u8>,
    pub ratios: Vec<f64>,
    /// Soft LLR per bit (`> 0` favors bit `1`, `< 0` favors bit `0`).
    pub soft_llrs: Vec<f32>,
    pub mean_abs_ratio: f64,
}

/// Encode `bits` (`{0, 1}`) into adjacent differential inter-word gaps of a plain-text line.
///
/// Requires `words.len() - 1 >= bits.len() * 2`. Each bit `k` modulates `(g_{2k}, g_{2k+1})`:
/// - `bit == 1`: `(G_nom + delta_um, G_nom - delta_um)` (`R_k > 0`)
/// - `bit == 0`: `(G_nom - delta_um, G_nom + delta_um)` (`R_k < 0`)
pub fn encode_micro_kerning_line(
    text: &str,
    bits: &[u8],
    config: MicroKerningConfig,
) -> Result<MicroKerningLine, MicroKerningError> {
    config.validate()?;
    let words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
    let gap_count = words.len().saturating_sub(1);
    let required_gaps = bits.len() * 2;
    if gap_count < required_gaps {
        return Err(MicroKerningError::InsufficientWordGaps {
            required_gaps,
            actual_gaps: gap_count,
        });
    }

    let mut gap_widths_um = vec![config.nominal_gap_um; gap_count];
    let mut nominal_ratios = Vec::with_capacity(bits.len());

    for (k, &bit) in bits.iter().enumerate() {
        if bit > 1 {
            return Err(MicroKerningError::InvalidBitValue {
                index: k,
                value: bit,
            });
        }
        let sign = if bit == 1 { 1.0 } else { -1.0 };
        let g_even = config.nominal_gap_um + sign * config.delta_um;
        let g_odd = config.nominal_gap_um - sign * config.delta_um;
        gap_widths_um[2 * k] = g_even;
        gap_widths_um[2 * k + 1] = g_odd;
        nominal_ratios.push((g_even - g_odd) / (g_even + g_odd));
    }

    // 1 PDF pt = 352.777778 µm; 1 text-space unit in TJ = 1/1000 em = font_size_pt / 1000 pt.
    let um_per_thousandth_em = (config.font_size_pt * 352.777_778) / 1000.0;
    let mut tj = String::from("[");
    for (idx, word) in words.iter().enumerate() {
        let escaped = escape_pdf_literal(word);
        let _ = write!(tj, "({escaped})");
        if idx < gap_widths_um.len() {
            // Negative TJ number advances cursor rightward in PDF text space.
            let tj_delta = -(gap_widths_um[idx] / um_per_thousandth_em);
            let _ = write!(tj, " {tj_delta:.1} ");
        }
    }
    tj.push_str("] TJ");

    Ok(MicroKerningLine {
        words,
        gap_widths_um,
        encoded_bits: bits.len(),
        nominal_ratios,
        pdf_tj_expression: tj,
    })
}

/// Decode bits and soft LLRs from observed inter-word gap measurements (in arbitrary units:
/// `µm`, `mm`, `pt`, or scanned `px`), using dimensionless adjacent gap ratios.
pub fn decode_micro_kerning_line(
    observed_gaps: &[f64],
    expected_bits: usize,
    config: MicroKerningConfig,
) -> Result<MicroKerningDecoded, MicroKerningError> {
    config.validate()?;
    let required_gaps = expected_bits * 2;
    if observed_gaps.len() < required_gaps {
        return Err(MicroKerningError::InsufficientWordGaps {
            required_gaps,
            actual_gaps: observed_gaps.len(),
        });
    }
    for (idx, &g) in observed_gaps.iter().enumerate() {
        if !g.is_finite() || g <= 0.0 {
            return Err(MicroKerningError::InvalidGapMeasurement {
                index: idx,
                value: g,
            });
        }
    }

    let expected_mag = config.expected_ratio_magnitude().max(1e-6);
    let mut bits = Vec::with_capacity(expected_bits);
    let mut ratios = Vec::with_capacity(expected_bits);
    let mut soft_llrs = Vec::with_capacity(expected_bits);
    let mut sum_abs_ratio = 0.0f64;

    for k in 0..expected_bits {
        let g_even = observed_gaps[2 * k];
        let g_odd = observed_gaps[2 * k + 1];
        let ratio = (g_even - g_odd) / (g_even + g_odd);
        let bit = u8::from(ratio >= 0.0);
        // Normalized soft LLR scaled relative to expected differential contrast ratio.
        let llr = ((ratio / expected_mag) * 4.0).clamp(-32.0, 32.0) as f32;
        bits.push(bit);
        ratios.push(ratio);
        soft_llrs.push(llr);
        sum_abs_ratio += ratio.abs();
    }

    let mean_abs_ratio = if expected_bits == 0 {
        0.0
    } else {
        sum_abs_ratio / (expected_bits as f64)
    };

    Ok(MicroKerningDecoded {
        bits,
        ratios,
        soft_llrs,
        mean_abs_ratio,
    })
}

/// Deterministic archival photocopy & ink-fade simulator for verifying physical margin resilience.
///
/// Models:
/// - `contrast_fade_fraction` (e.g., `0.80` for 80% contrast fade): elevates measurement jitter
///   inversely with remaining contrast (`1.0 - contrast_fade_fraction`).
/// - `stretch_factor` (e.g., `1.05` for 5% uniform photocopy stretch).
/// - `common_erosion_um`: common-mode glyph ink thinning widening every gap uniformly.
pub fn simulate_fade_and_photocopy_distortion(
    gaps_um: &[f64],
    contrast_fade_fraction: f64,
    stretch_factor: f64,
    common_erosion_um: f64,
    seed: u64,
) -> Vec<f64> {
    let remaining_contrast = (1.0 - contrast_fade_fraction).clamp(0.05, 1.0);
    // At 80% fade (0.20 remaining contrast), simulate ~±3.5 µm edge localization jitter.
    let jitter_bound_um = (0.7 / remaining_contrast).min(8.0);
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    gaps_um
        .iter()
        .map(|&g| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let unit = (((state >> 32) as u32) as f64) / (u32::MAX as f64) * 2.0 - 1.0;
            let distorted = (g + common_erosion_um + unit * jitter_bound_um) * stretch_factor;
            distorted.max(1.0)
        })
        .collect()
}

fn escape_pdf_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\\' => out.push_str("\\\\"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}
