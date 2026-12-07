//! Woven damask / jacquard care-tag warp/weft thread-float ratio encoder & decoder.
//!
//! Encodes a 256-symbol Profile B frame (`[u8; 256]`) into a durable woven care-tag
//! interlacing pattern where each cell modulates the warp-on-face vs. weft-on-face
//! thread-float ratio:
//!
//! $$\rho_i = \frac{f_{\text{warp}} - f_{\text{weft}}}{f_{\text{warp}} + f_{\text{weft}}} \in [-1, +1]$$
//!
//! Includes a unified `0xF9AD ^ 0xE006 = 0x19AB` DC-balanced $D_4$ dihedral corner sync
//! descriptor and limits maximum float spans so labels survive 25+ wash cycles.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use serde::{Deserialize, Serialize};

/// Number of Profile B symbols encoded in one jacquard care-tag frame (`16 x 16`).
pub const JACQUARD_FRAME_SYMBOLS: usize = 256;
/// Grid width & height in weave cells (`16 x 16`).
pub const JACQUARD_GRID_DIM: usize = 16;
/// Unified 16-chip `0xF9AD` sync root XOR'd with `0xE006` DC-balanced $D_4$ coset (`0x19AB`).
pub const JACQUARD_D4_SYNC_COSET: u16 = 0x19AB;

/// Errors returned during jacquard weave encoding or decoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JacquardError {
    InvalidFloatSchedule { warp_picks: u8, weft_picks: u8 },
    InvalidSymbolValue { index: usize, value: u8 },
    InvalidMeasurementCount(usize),
    InvalidMeasurementValues { index: usize },
}

impl std::fmt::Display for JacquardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidFloatSchedule {
                warp_picks,
                weft_picks,
            } => write!(
                f,
                "invalid jacquard float schedule ({warp_picks}, {weft_picks}): requires non-zero distinct counts <= 7 picks"
            ),
            Self::InvalidSymbolValue { index, value } => {
                write!(f, "symbol {index} has invalid value {value} (expected 0 or 1)")
            }
            Self::InvalidMeasurementCount(n) => {
                write!(f, "expected {JACQUARD_FRAME_SYMBOLS} weave cells, got {n}")
            }
            Self::InvalidMeasurementValues { index } => {
                write!(f, "weave measurement at cell {index} has invalid float counts")
            }
        }
    }
}

impl std::error::Error for JacquardError {}

/// Jacquard damask loom drafting configuration for care-tag labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JacquardWeaveConfig {
    /// Picks per cell unit along both warp and weft (typically `8` for `6/2` vs `2/6` damask).
    pub cell_picks: u8,
    /// Warp-dominant float length for symbol `1` (e.g., `6` warp-face picks, `2` weft-face).
    pub warp_dominant_picks: u8,
    /// Weft-dominant float length for symbol `0` (e.g., `2` warp-face picks, `6` weft-face).
    pub weft_dominant_picks: u8,
}

impl Default for JacquardWeaveConfig {
    fn default() -> Self {
        Self {
            cell_picks: 8,
            warp_dominant_picks: 6,
            weft_dominant_picks: 2,
        }
    }
}

impl JacquardWeaveConfig {
    /// Validate snag-resistant damask float bounds (`<= 7` consecutive picks, non-zero contrast).
    pub fn validate(&self) -> Result<(), JacquardError> {
        if self.cell_picks < 4
            || self.warp_dominant_picks == 0
            || self.weft_dominant_picks == 0
            || self.warp_dominant_picks == self.weft_dominant_picks
            || self.warp_dominant_picks + self.weft_dominant_picks != self.cell_picks
            || self.warp_dominant_picks > 7
            || self.cell_picks.saturating_sub(self.weft_dominant_picks) > 7
        {
            return Err(JacquardError::InvalidFloatSchedule {
                warp_picks: self.warp_dominant_picks,
                weft_picks: self.weft_dominant_picks,
            });
        }
        Ok(())
    }
}

/// Measured or simulated warp/weft float occupancy for one weave cell.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaveFloatMeasurement {
    pub cell_row: u8,
    pub cell_col: u8,
    /// Observed warp-on-face float extent (in picks or normalized area units).
    pub warp_float: f32,
    /// Observed weft-on-face float extent (in picks or normalized area units).
    pub weft_float: f32,
}

impl WeaveFloatMeasurement {
    /// Dimensionless warp/weft float contrast ratio `(warp - weft) / (warp + weft)`.
    pub fn ratio(&self) -> Option<f32> {
        if !self.warp_float.is_finite()
            || !self.weft_float.is_finite()
            || self.warp_float < 0.0
            || self.weft_float < 0.0
        {
            return None;
        }
        let total = self.warp_float + self.weft_float;
        if total <= f32::EPSILON {
            return None;
        }
        Some((self.warp_float - self.weft_float) / total)
    }
}

/// Woven damask / jacquard care-tag pattern representing a 256-symbol Profile B frame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JacquardCareTagPattern {
    pub d4_sync_coset: u16,
    pub config: JacquardWeaveConfig,
    /// Cell-level `(warp_picks, weft_picks)` float pairs in row-major `16 x 16` order.
    pub cell_floats: Vec<(u8, u8)>,
    /// Full 2D binary loom interlacing matrix (`true` = warp up, `false` = weft up),
    /// dimensions `(16 * cell_picks) x (16 * cell_picks)`.
    pub loom_matrix_width: usize,
    pub loom_matrix_height: usize,
    pub loom_warp_up: Vec<bool>,
}

impl JacquardCareTagPattern {
    /// Measure warp/weft float counts directly from the generated 2D loom interlacing matrix.
    pub fn extract_measurements(&self) -> Vec<WeaveFloatMeasurement> {
        let p = self.config.cell_picks as usize;
        let mut out = Vec::with_capacity(JACQUARD_FRAME_SYMBOLS);
        for cell_r in 0..JACQUARD_GRID_DIM {
            for cell_c in 0..JACQUARD_GRID_DIM {
                let mut warp_count = 0usize;
                let mut weft_count = 0usize;
                let y0 = cell_r * p;
                let x0 = cell_c * p;
                for dy in 0..p {
                    let row_off = (y0 + dy) * self.loom_matrix_width + x0;
                    for dx in 0..p {
                        if self.loom_warp_up[row_off + dx] {
                            warp_count += 1;
                        } else {
                            weft_count += 1;
                        }
                    }
                }
                out.push(WeaveFloatMeasurement {
                    cell_row: cell_r as u8,
                    cell_col: cell_c as u8,
                    warp_float: warp_count as f32,
                    weft_float: weft_count as f32,
                });
            }
        }
        out
    }
}

/// Decoded 256-symbol Profile B frame from jacquard weave float ratios.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JacquardDecodedFrame {
    pub symbols: Vec<u8>,
    pub float_ratios: Vec<f32>,
    pub soft_llrs: Vec<f32>,
    pub mean_abs_ratio: f32,
}

/// Encode a 256-symbol Profile B frame (`{0, 1}`) into a woven damask / jacquard care-tag pattern.
pub fn encode_jacquard_weave(
    frame: &[u8; JACQUARD_FRAME_SYMBOLS],
    config: JacquardWeaveConfig,
) -> Result<JacquardCareTagPattern, JacquardError> {
    config.validate()?;
    for (idx, &sym) in frame.iter().enumerate() {
        if sym > 1 {
            return Err(JacquardError::InvalidSymbolValue {
                index: idx,
                value: sym,
            });
        }
    }

    let p = config.cell_picks as usize;
    let width = JACQUARD_GRID_DIM * p;
    let height = JACQUARD_GRID_DIM * p;
    let mut loom_warp_up = vec![false; width * height];
    let mut cell_floats = Vec::with_capacity(JACQUARD_FRAME_SYMBOLS);

    for cell_r in 0..JACQUARD_GRID_DIM {
        for cell_c in 0..JACQUARD_GRID_DIM {
            let sym = frame[cell_r * JACQUARD_GRID_DIM + cell_c];
            let (warp_picks, weft_picks) = if sym == 1 {
                (config.warp_dominant_picks, config.weft_dominant_picks)
            } else {
                (config.weft_dominant_picks, config.warp_dominant_picks)
            };
            cell_floats.push((warp_picks, weft_picks));

            let y0 = cell_r * p;
            let x0 = cell_c * p;
            // Shift twill/satin phase per weft row to avoid long weak diagonal seams.
            for dy in 0..p {
                let phase = (dy * 3) % p;
                for dx in 0..p {
                    let pos = (dx + phase) % p;
                    let is_warp_up = pos < (warp_picks as usize);
                    loom_warp_up[(y0 + dy) * width + (x0 + dx)] = is_warp_up;
                }
            }
        }
    }

    Ok(JacquardCareTagPattern {
        d4_sync_coset: JACQUARD_D4_SYNC_COSET,
        config,
        cell_floats,
        loom_matrix_width: width,
        loom_matrix_height: height,
        loom_warp_up,
    })
}

/// Decode a 256-symbol Profile B frame from observed jacquard warp/weft thread-float ratios.
pub fn decode_jacquard_weave(
    observations: &[WeaveFloatMeasurement],
    config: JacquardWeaveConfig,
) -> Result<JacquardDecodedFrame, JacquardError> {
    config.validate()?;
    if observations.len() != JACQUARD_FRAME_SYMBOLS {
        return Err(JacquardError::InvalidMeasurementCount(observations.len()));
    }

    let expected_mag = ((config.warp_dominant_picks as f32 - config.weft_dominant_picks as f32)
        / (config.cell_picks as f32))
        .abs()
        .max(1e-4);

    let mut symbols = Vec::with_capacity(JACQUARD_FRAME_SYMBOLS);
    let mut float_ratios = Vec::with_capacity(JACQUARD_FRAME_SYMBOLS);
    let mut soft_llrs = Vec::with_capacity(JACQUARD_FRAME_SYMBOLS);
    let mut sum_abs = 0.0f32;

    for (idx, obs) in observations.iter().enumerate() {
        let ratio = obs
            .ratio()
            .ok_or(JacquardError::InvalidMeasurementValues { index: idx })?;
        let sym = u8::from(ratio >= 0.0);
        let llr = ((ratio / expected_mag) * 4.0).clamp(-32.0, 32.0);
        symbols.push(sym);
        float_ratios.push(ratio);
        soft_llrs.push(llr);
        sum_abs += ratio.abs();
    }

    Ok(JacquardDecodedFrame {
        symbols,
        float_ratios,
        soft_llrs,
        mean_abs_ratio: sum_abs / (JACQUARD_FRAME_SYMBOLS as f32),
    })
}
