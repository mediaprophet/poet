//! Non-invasive vintage garment Physical Unclonable Function (PUF) enrollment & verification.
//!
//! Compatible with `hypermedia-production`'s `verify_microstructure_puf_fuzzy`
//! (`optical.rs`) contract:
//! - `2..=8` distinct linear RGB optical captures of shared `[width, height]` geometry.
//! - `128..=4096` strictly disjoint `[x0, y0, x1, y1]` pairwise luminance contrast signs
//!   (`Y = 0.2126*R + 0.7152*G + 0.0722*B`, `|dY| >= minimum_contrast`).
//! - At least `128` consistently contrasted pairs covering `>= 75%` of the sample layout.
//! - Exact FIPS 180-4 SHA-256 `QUALIA-REGISTERED-OPTICAL-OBJECT-V1\0` commitment digest.
//! - Fail-closed rejection of exact duplicate capture replay (probe matching any enrollment
//!   capture digest), returning `fractional_hamming_distance` and `worst_case_mismatch_fraction`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use crate::qap_container_v1::hex_encode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Minimum required disjoint sample pairs (matches `optical.rs::MIN_PAIRS`).
pub const PUF_MIN_PAIRS: usize = 128;
/// Maximum allowed disjoint sample pairs (matches `optical.rs::MAX_PAIRS`).
pub const PUF_MAX_PAIRS: usize = 4096;
/// Aggregate pixel budget across enrollment + probe captures (16M pixels).
pub const PUF_MAX_CAPTURE_PIXELS: usize = 16 * 1024 * 1024;
/// Domain tag matching `hypermedia-production`'s `verify_microstructure_puf_fuzzy`.
pub const PUF_COMMITMENT_DOMAIN: &[u8] = b"QUALIA-REGISTERED-OPTICAL-OBJECT-V1\0";

/// Errors returned by the non-invasive vintage garment PUF workflow.
#[derive(Clone, Debug, PartialEq)]
pub enum VintagePufError {
    InvalidCaptureCount(usize),
    InvalidPairCount(usize),
    InvalidContrastBounds { min_contrast: f64, max_mismatch: f64 },
    GeometryMismatch { expected: [u32; 2], actual: [u32; 2] },
    PixelBufferMismatch { expected: usize, actual: usize },
    BudgetExceeded,
    DuplicateEnrollmentCapture,
    DuplicateProbeReplayRejected,
    NonDisjointSamplePair([u32; 2]),
    SampleOutOfBounds { point: [u32; 2], dimensions: [u32; 2] },
    InsufficientStablePairs { stable: usize, required: usize },
    TrustedDigestMismatch,
    NoDecodedProbePairs,
}

impl std::fmt::Display for VintagePufError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCaptureCount(n) => {
                write!(f, "enrollment requires 2..=8 captures, got {n}")
            }
            Self::InvalidPairCount(n) => {
                write!(f, "PUF requires {PUF_MIN_PAIRS}..={PUF_MAX_PAIRS} sample pairs, got {n}")
            }
            Self::InvalidContrastBounds {
                min_contrast,
                max_mismatch,
            } => write!(
                f,
                "minimum_contrast {min_contrast} must be in [0.0001, 1.0] and maximum_mismatch_fraction {max_mismatch} in [0.0, 0.3]"
            ),
            Self::GeometryMismatch { expected, actual } => {
                write!(f, "capture dimensions {actual:?} do not match {expected:?}")
            }
            Self::PixelBufferMismatch { expected, actual } => {
                write!(f, "expected {expected} RGB pixels, got {actual}")
            }
            Self::BudgetExceeded => write!(f, "aggregate capture pixel budget exceeded"),
            Self::DuplicateEnrollmentCapture => {
                write!(f, "enrollment captures must be distinct decoded optical samples")
            }
            Self::DuplicateProbeReplayRejected => {
                write!(f, "probe capture exactly duplicates an enrollment capture (replay rejected)")
            }
            Self::NonDisjointSamplePair(pt) => {
                write!(f, "sample pairs must use disjoint points (duplicate at {pt:?})")
            }
            Self::SampleOutOfBounds { point, dimensions } => {
                write!(f, "sample point {point:?} outside geometry {dimensions:?}")
            }
            Self::InsufficientStablePairs { stable, required } => write!(
                f,
                "enrollment yielded {stable} stable pairs, needs at least {required} (>= 128 and >= 75%)"
            ),
            Self::TrustedDigestMismatch => {
                write!(f, "trusted_enrollment_sha256 does not match enrollment commitment")
            }
            Self::NoDecodedProbePairs => {
                write!(f, "probe provides no distinguishable enrolled sample pairs")
            }
        }
    }
}

impl std::error::Error for VintagePufError {}

/// Linear-light optical capture of a vintage garment's intrinsic weave / seam-stitch region.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinearOpticalCapture {
    pub width: u32,
    pub height: u32,
    /// Row-major linear RGB `[r, g, b]` pixels (`0.0..=1.0`).
    pub pixels: Vec<[f64; 3]>,
}

impl LinearOpticalCapture {
    /// Construct a validated linear RGB optical capture.
    pub fn new(width: u32, height: u32, pixels: Vec<[f64; 3]>) -> Result<Self, VintagePufError> {
        let expected = (width as usize).saturating_mul(height as usize);
        if pixels.len() != expected || width == 0 || height == 0 {
            return Err(VintagePufError::PixelBufferMismatch {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Canonical SHA-256 digest matching `hypermedia-production`'s `capture_sha256` (`optical.rs`).
    pub fn canonical_sha256(&self) -> [u8; 32] {
        let mut h = Sha256::new();
        for &[r, g, b] in &self.pixels {
            for component in [r, g, b] {
                let value = if component == 0.0 { 0.0f32 } else { component as f32 };
                h.update(&value.to_le_bytes());
            }
        }
        h.finalize()
    }
}

/// Enrolled non-invasive vintage garment PUF commitment & stable pairwise contrast template.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VintagePufEnrollment {
    pub garment_label: String,
    pub dimensions: [u32; 2],
    pub sample_pairs: Vec<[u32; 4]>,
    pub minimum_contrast: f64,
    pub maximum_mismatch_fraction: f64,
    pub stable_signs: Vec<Option<bool>>,
    pub stable_pairs: usize,
    pub capture_digests: Vec<[u8; 32]>,
    pub enrollment_sha256: [u8; 32],
    pub enrollment_sha256_hex: String,
}

/// Verification result matching `verify_microstructure_puf_fuzzy` output semantics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VintagePufVerificationResult {
    pub matches_reference: bool,
    pub stable_pairs: usize,
    pub decoded_probe_pairs: usize,
    pub observed_mismatches: usize,
    pub unresolved_probe_pairs: usize,
    pub fractional_hamming_distance: f64,
    pub worst_case_mismatch_fraction: f64,
    pub enrollment_sha256_hex: String,
}

/// Automatically select `target_pairs` (`128..=4096`) strictly disjoint `[x0, y0, x1, y1]`
/// weave/seam-stitch contrast pairs from a reference linear capture.
pub fn extract_weave_contrast_pairs(
    reference: &LinearOpticalCapture,
    target_pairs: usize,
    minimum_contrast: f64,
) -> Result<Vec<[u32; 4]>, VintagePufError> {
    if !(PUF_MIN_PAIRS..=PUF_MAX_PAIRS).contains(&target_pairs) {
        return Err(VintagePufError::InvalidPairCount(target_pairs));
    }
    if !(0.0001..=1.0).contains(&minimum_contrast) {
        return Err(VintagePufError::InvalidContrastBounds {
            min_contrast: minimum_contrast,
            max_mismatch: 0.0,
        });
    }

    let w = reference.width as usize;
    let h = reference.height as usize;
    // Collect candidate adjacent horizontal & vertical pairs sorted by |contrast| descending.
    let mut candidates: Vec<(f64, u32, u32, u32, u32)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let l0 = luminance(reference.pixels[y * w + x]);
            if x + 1 < w {
                let c = (l0 - luminance(reference.pixels[y * w + x + 1])).abs();
                if c >= minimum_contrast {
                    candidates.push((c, x as u32, y as u32, (x + 1) as u32, y as u32));
                }
            }
            if y + 1 < h {
                let c = (l0 - luminance(reference.pixels[(y + 1) * w + x])).abs();
                if c >= minimum_contrast {
                    candidates.push((c, x as u32, y as u32, x as u32, (y + 1) as u32));
                }
            }
        }
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| (a.1, a.2).cmp(&(b.1, b.2))));

    let mut used = BTreeSet::new();
    let mut pairs = Vec::with_capacity(target_pairs);
    for &(_c, x0, y0, x1, y1) in &candidates {
        let i0 = (y0 as usize) * w + (x0 as usize);
        let i1 = (y1 as usize) * w + (x1 as usize);
        if used.contains(&i0) || used.contains(&i1) {
            continue;
        }
        used.insert(i0);
        used.insert(i1);
        pairs.push([x0, y0, x1, y1]);
        if pairs.len() == target_pairs {
            break;
        }
    }

    if pairs.len() < target_pairs {
        return Err(VintagePufError::InsufficientStablePairs {
            stable: pairs.len(),
            required: target_pairs,
        });
    }
    Ok(pairs)
}

impl VintagePufEnrollment {
    /// Enroll `2..=8` distinct optical captures of a vintage garment across `128..=4096`
    /// disjoint sample pairs, producing a `QUALIA-REGISTERED-OPTICAL-OBJECT-V1` commitment.
    pub fn enroll(
        garment_label: impl Into<String>,
        captures: &[LinearOpticalCapture],
        sample_pairs: &[[u32; 4]],
        minimum_contrast: f64,
        maximum_mismatch_fraction: f64,
    ) -> Result<Self, VintagePufError> {
        if !(2..=8).contains(&captures.len()) {
            return Err(VintagePufError::InvalidCaptureCount(captures.len()));
        }
        if !(PUF_MIN_PAIRS..=PUF_MAX_PAIRS).contains(&sample_pairs.len()) {
            return Err(VintagePufError::InvalidPairCount(sample_pairs.len()));
        }
        if !(0.0001..=1.0).contains(&minimum_contrast)
            || !(0.0..=0.3).contains(&maximum_mismatch_fraction)
        {
            return Err(VintagePufError::InvalidContrastBounds {
                min_contrast: minimum_contrast,
                max_mismatch: maximum_mismatch_fraction,
            });
        }

        let dimensions = [captures[0].width, captures[0].height];
        let pixel_count = (dimensions[0] as usize)
            .checked_mul(dimensions[1] as usize)
            .ok_or(VintagePufError::BudgetExceeded)?;
        if pixel_count.saturating_mul(captures.len()) > PUF_MAX_CAPTURE_PIXELS {
            return Err(VintagePufError::BudgetExceeded);
        }

        let indices = validate_disjoint_indices(sample_pairs, dimensions)?;

        let mut commitment = Sha256::new();
        commitment.update(PUF_COMMITMENT_DOMAIN);
        commitment.update(&dimensions[0].to_le_bytes());
        commitment.update(&dimensions[1].to_le_bytes());
        commitment.update(&[captures.len() as u8]);
        commitment.update(&(indices.len() as u32).to_le_bytes());
        commitment.update(&minimum_contrast.to_le_bytes());
        commitment.update(&maximum_mismatch_fraction.to_le_bytes());
        for &[a, b] in &indices {
            commitment.update(&(a as u64).to_le_bytes());
            commitment.update(&(b as u64).to_le_bytes());
        }

        let mut stable_signs = vec![None; indices.len()];
        let mut capture_digests = Vec::with_capacity(captures.len());
        let mut seen_digests = BTreeSet::new();

        for (cap_idx, cap) in captures.iter().enumerate() {
            if [cap.width, cap.height] != dimensions {
                return Err(VintagePufError::GeometryMismatch {
                    expected: dimensions,
                    actual: [cap.width, cap.height],
                });
            }
            let digest = cap.canonical_sha256();
            if !seen_digests.insert(digest) {
                return Err(VintagePufError::DuplicateEnrollmentCapture);
            }
            capture_digests.push(digest);
            commitment.update(&digest);

            for (slot, &[a, b]) in stable_signs.iter_mut().zip(&indices) {
                let sign = contrast_sign(&cap.pixels, a, b, minimum_contrast);
                if cap_idx == 0 {
                    *slot = sign;
                } else if *slot != sign {
                    *slot = None;
                }
            }
        }

        let stable_pairs = stable_signs.iter().filter(|s| s.is_some()).count();
        let required_75pct = (sample_pairs.len() * 3).div_ceil(4).max(PUF_MIN_PAIRS);
        if stable_pairs < PUF_MIN_PAIRS || stable_pairs * 4 < sample_pairs.len() * 3 {
            return Err(VintagePufError::InsufficientStablePairs {
                stable: stable_pairs,
                required: required_75pct,
            });
        }

        let enrollment_sha256 = commitment.finalize();
        Ok(Self {
            garment_label: garment_label.into(),
            dimensions,
            sample_pairs: sample_pairs.to_vec(),
            minimum_contrast,
            maximum_mismatch_fraction,
            stable_signs,
            stable_pairs,
            capture_digests,
            enrollment_sha256,
            enrollment_sha256_hex: hex_encode(&enrollment_sha256),
        })
    }
}

/// Verify a fresh probe optical capture against an enrolled vintage garment PUF template.
///
/// Mirrors `verify_microstructure_puf_fuzzy`:
/// - Fails closed if `trusted_enrollment_sha256` differs from `enrollment.enrollment_sha256`.
/// - Fails closed if `probe_capture` matches any enrolled capture digest (anti-replay).
/// - Computes `fractional_hamming_distance` and `worst_case_mismatch_fraction`.
pub fn verify_vintage_garment_puf(
    enrollment: &VintagePufEnrollment,
    trusted_enrollment_sha256: &[u8; 32],
    probe_capture: &LinearOpticalCapture,
) -> Result<VintagePufVerificationResult, VintagePufError> {
    if trusted_enrollment_sha256 != &enrollment.enrollment_sha256 {
        return Err(VintagePufError::TrustedDigestMismatch);
    }
    if [probe_capture.width, probe_capture.height] != enrollment.dimensions {
        return Err(VintagePufError::GeometryMismatch {
            expected: enrollment.dimensions,
            actual: [probe_capture.width, probe_capture.height],
        });
    }

    let probe_digest = probe_capture.canonical_sha256();
    if enrollment.capture_digests.contains(&probe_digest) {
        return Err(VintagePufError::DuplicateProbeReplayRejected);
    }

    let indices = validate_disjoint_indices(&enrollment.sample_pairs, enrollment.dimensions)?;
    let mut mismatches = 0usize;
    let mut unresolved = 0usize;
    for (sample, &[a, b]) in enrollment.stable_signs.iter().zip(&indices) {
        let Some(enrolled) = *sample else { continue };
        match contrast_sign(&probe_capture.pixels, a, b, enrollment.minimum_contrast) {
            Some(probed) => mismatches += usize::from(enrolled != probed),
            None => unresolved += 1,
        }
    }

    let decoded = enrollment.stable_pairs.saturating_sub(unresolved);
    if decoded == 0 {
        return Err(VintagePufError::NoDecodedProbePairs);
    }

    let fractional_hamming_distance = mismatches as f64 / decoded as f64;
    let worst_case_mismatch_fraction =
        (mismatches + unresolved) as f64 / enrollment.stable_pairs as f64;
    let matches_reference = worst_case_mismatch_fraction <= enrollment.maximum_mismatch_fraction;

    Ok(VintagePufVerificationResult {
        matches_reference,
        stable_pairs: enrollment.stable_pairs,
        decoded_probe_pairs: decoded,
        observed_mismatches: mismatches,
        unresolved_probe_pairs: unresolved,
        fractional_hamming_distance,
        worst_case_mismatch_fraction,
        enrollment_sha256_hex: enrollment.enrollment_sha256_hex.clone(),
    })
}

fn validate_disjoint_indices(
    pairs: &[[u32; 4]],
    [width, height]: [u32; 2],
) -> Result<Vec<[usize; 2]>, VintagePufError> {
    let mut used = BTreeSet::new();
    let mut out = Vec::with_capacity(pairs.len());
    for &[x0, y0, x1, y1] in pairs {
        let mut idx_pair = [0usize; 2];
        for (slot, [x, y]) in idx_pair.iter_mut().zip([[x0, y0], [x1, y1]]) {
            if x >= width || y >= height {
                return Err(VintagePufError::SampleOutOfBounds {
                    point: [x, y],
                    dimensions: [width, height],
                });
            }
            let linear = (y as usize) * (width as usize) + (x as usize);
            if !used.insert(linear) {
                return Err(VintagePufError::NonDisjointSamplePair([x, y]));
            }
            *slot = linear;
        }
        out.push(idx_pair);
    }
    Ok(out)
}

#[inline]
fn luminance([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[inline]
fn contrast_sign(pixels: &[[f64; 3]], a: usize, b: usize, min_gap: f64) -> Option<bool> {
    let contrast = luminance(pixels[a]) - luminance(pixels[b]);
    (contrast.abs() >= min_gap).then_some(contrast > 0.0)
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation (zero external crate dependencies).
struct Sha256 {
    state: [u32; 8],
    bit_len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                0x1f83d9ab, 0x5be0cd19,
            ],
            bit_len: 0,
            buf: [0u8; 64],
            buf_len: 0,
        }
    }

    fn update(&mut self, data: &[u8]) {
        self.bit_len = self.bit_len.wrapping_add((data.len() as u64) * 8);
        let mut idx = 0usize;
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            idx += take;
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while idx + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[idx..idx + 64]);
            self.compress(&block);
            idx += 64;
        }
        if idx < data.len() {
            let rem = data.len() - idx;
            self.buf[..rem].copy_from_slice(&data[idx..]);
            self.buf_len = rem;
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let total_bits = self.bit_len;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&total_bits.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(Self::K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }
}
