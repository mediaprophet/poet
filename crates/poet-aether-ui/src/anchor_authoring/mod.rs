//! Poet Physical, Print & Vintage Garment Anchor Authoring (`WP-ANCHOR-06`).
//!
//! Wires together:
//! - [`pdf_vt_export`]: ISO 16612-2 (`PDF/VT-1`) variable-data print builder caching
//!   `MasterGraphicXObject` with per-item 256-slot Profile B orthogonal basis delta tiles
//!   and `ArchivalGrade` `.m64` pigment pinning (`CarbonK`, `PhthalocyanineCyan`).
//! - [`micro_kerning`]: `±15–30 µm` dimensionless differential inter-word ratio encoder
//!   & decoder surviving 80% contrast fade and photocopy stretch.
//! - [`jacquard_tag`]: Woven damask / jacquard care-tag warp/weft float ratio encoder
//!   & decoder for 256-symbol Profile B frames.
//! - [`vintage_puf_workflow`]: Non-invasive vintage garment weave PUF enrollment &
//!   verification compatible with `verify_microstructure_puf_fuzzy`.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

pub mod jacquard_tag;
pub mod micro_kerning;
pub mod pdf_vt_export;
pub mod vintage_puf_workflow;

pub use jacquard_tag::{
    decode_jacquard_weave, encode_jacquard_weave, JacquardCareTagPattern, JacquardDecodedFrame,
    JacquardError, JacquardWeaveConfig, WeaveFloatMeasurement, JACQUARD_D4_SYNC_COSET,
    JACQUARD_FRAME_SYMBOLS,
};
pub use micro_kerning::{
    decode_micro_kerning_line, encode_micro_kerning_line,
    simulate_fade_and_photocopy_distortion, MicroKerningConfig, MicroKerningDecoded,
    MicroKerningError, MicroKerningLine, MAX_KERNING_DELTA_UM, MIN_KERNING_DELTA_UM,
};
pub use pdf_vt_export::{
    verify_pdf_vt_batch, ArchivalGradeM64Profile, ArchivalPigment, DeltaTile256,
    MasterGraphicXObject, PdfVtBatchBuilder, PdfVtBatchOutput, PdfVtError,
    PdfVtVerificationReport, DELTA_TILE_SLOTS,
};
pub use vintage_puf_workflow::{
    extract_weave_contrast_pairs, verify_vintage_garment_puf, LinearOpticalCapture,
    VintagePufEnrollment, VintagePufError, VintagePufVerificationResult, PUF_MAX_PAIRS,
    PUF_MIN_PAIRS,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn deterministic_profile_b_bits(seed: u64) -> [u8; 256] {
        let mut bits = [0u8; 256];
        let mut s = seed ^ 0xA5A5_5A5A_1234_5678;
        for b in &mut bits {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = ((s >> 63) & 1) as u8;
        }
        bits
    }

    #[test]
    fn pdf_vt_delta_tile_round_trip_and_archival_pinning() {
        let master = MasterGraphicXObject::default_archival_frame(595.0, 842.0)
            .expect("valid archival MasterGraphicXObject");
        let mut builder =
            PdfVtBatchBuilder::new("BATCH-2026-ARCHIVAL-01", master).expect("creates builder");

        let bits_0 = deterministic_profile_b_bits(101);
        let bits_1 = deterministic_profile_b_bits(202);
        let tile_0 = DeltaTile256::from_codeword_bits(
            0,
            "UNIT-0001",
            0x2A7,
            (48.0, 64.0),
            2.5,
            &bits_0,
            4,
            ArchivalPigment::CarbonK,
        )
        .expect("builds tile 0");
        let tile_1 = DeltaTile256::from_codeword_bits(
            1,
            "UNIT-0002",
            0x2A7,
            (48.0, 64.0),
            2.5,
            &bits_1,
            5,
            ArchivalPigment::PhthalocyanineCyan,
        )
        .expect("builds tile 1");

        builder.push_delta_tile(tile_0).expect("push tile 0");
        builder.push_delta_tile(tile_1).expect("push tile 1");

        let out_a = builder.build_pdf_vt().expect("builds PDF/VT");
        let out_b = builder.build_pdf_vt().expect("deterministic repeat build");
        assert_eq!(out_a.pdf_bytes, out_b.pdf_bytes, "PDF/VT output must be deterministic");

        let report = verify_pdf_vt_batch(&out_a.pdf_bytes).expect("verifies emitted PDF/VT");
        assert!(report.valid_pdf_vt_header);
        assert!(report.has_dpart_root);
        assert!(report.has_master_xobject);
        assert!(report.has_archival_m64_pinning);
        assert_eq!(report.verified_item_count, 2);
        assert_eq!(report.batch_merkle_root_hex, out_a.batch_merkle_root_hex);

        let rec_0 = report.recovered_tiles[0]
            .recover_codeword_bits()
            .expect("recovers tile 0 bits");
        let rec_1 = report.recovered_tiles[1]
            .recover_codeword_bits()
            .expect("recovers tile 1 bits");
        assert_eq!(rec_0, bits_0);
        assert_eq!(rec_1, bits_1);

        // Fail-closed if an archival profile omits PhthalocyanineCyan.
        let incomplete_profile = ArchivalGradeM64Profile {
            pinned_pigments: vec![ArchivalPigment::CarbonK],
            ..ArchivalGradeM64Profile::canonical_archival_grade()
        };
        assert!(incomplete_profile.validate().is_err());
    }

    #[test]
    fn micro_kerning_recovers_under_80pct_contrast_fade_and_5pct_photocopy_stretch() {
        let line_text = "Natural person authorship and human dignity remain inalienable across every signed archival document copy preserved in sanctuary custody";
        let payload_bits: Vec<u8> = vec![1, 0, 1, 1, 0, 0, 1, 0];
        let cfg = MicroKerningConfig {
            nominal_gap_um: 1200.0,
            delta_um: 24.0,
            font_size_pt: 10.0,
        };

        let encoded = encode_micro_kerning_line(line_text, &payload_bits, cfg)
            .expect("encodes micro-kerning line");
        assert_eq!(encoded.encoded_bits, payload_bits.len());
        assert!(encoded.pdf_tj_expression.ends_with("] TJ"));

        // Simulate 80% ink contrast fade + 5% photocopy stretch + 12 µm common-mode erosion.
        let distorted_gaps = simulate_fade_and_photocopy_distortion(
            &encoded.gap_widths_um,
            0.80,
            1.05,
            12.0,
            0xCAFE_BABE_0006,
        );
        let decoded = decode_micro_kerning_line(&distorted_gaps, payload_bits.len(), cfg)
            .expect("decodes distorted micro-kerning gaps");

        assert_eq!(decoded.bits, payload_bits);
        for (bit, llr) in payload_bits.iter().zip(&decoded.soft_llrs) {
            if *bit == 1 {
                assert!(*llr > 0.0, "expected positive LLR for bit 1, got {llr}");
            } else {
                assert!(*llr < 0.0, "expected negative LLR for bit 0, got {llr}");
            }
        }

        // Enforce ±15–30 µm modulation envelope fail-closed.
        let out_of_range = MicroKerningConfig {
            delta_um: 10.0,
            ..cfg
        };
        assert!(encode_micro_kerning_line(line_text, &payload_bits, out_of_range).is_err());
    }

    #[test]
    fn jacquard_weave_round_trip_and_wash_ratio_stability() {
        let frame = deterministic_profile_b_bits(777);
        let cfg = JacquardWeaveConfig::default();
        let pattern = encode_jacquard_weave(&frame, cfg).expect("encodes jacquard pattern");
        assert_eq!(pattern.d4_sync_coset, JACQUARD_D4_SYNC_COSET);
        assert_eq!(pattern.cell_floats.len(), 256);

        let mut measurements = pattern.extract_measurements();
        // Simulate mild anisotropic weft/warp shrinkage & lighting bias on float readings.
        for (i, m) in measurements.iter_mut().enumerate() {
            let warp_scale = if i % 2 == 0 { 0.94 } else { 1.03 };
            let weft_scale = if i % 3 == 0 { 1.04 } else { 0.96 };
            m.warp_float *= warp_scale;
            m.weft_float *= weft_scale;
        }

        let decoded = decode_jacquard_weave(&measurements, cfg).expect("decodes jacquard weave");
        assert_eq!(decoded.symbols.as_slice(), &frame[..]);
        assert!(decoded.mean_abs_ratio > 0.35);
    }

    fn make_synthetic_weave_capture(
        width: u32,
        height: u32,
        capture_noise_seed: u64,
        garment_seed: u64,
    ) -> LinearOpticalCapture {
        let mut pixels = Vec::with_capacity((width * height) as usize);
        let mut gs = garment_seed ^ 0x1357_9BDF_2468_ACE0;
        let mut ns = capture_noise_seed ^ 0x9E37_79B9_7F4A_7C15;
        for _y in 0..height {
            for _x in 0..width {
                // Intrinsic garment fiber/stitch microstructure fixed per garment_seed.
                gs = gs.wrapping_mul(6364136223846793005).wrapping_add(1);
                let fiber = (((gs >> 40) as u32) as f64) / ((1u32 << 24) as f64);
                // Small per-capture sensor illumination jitter.
                ns = ns.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let sensor_jitter =
                    ((((ns >> 40) as u32) as f64) / ((1u32 << 24) as f64) - 0.5) * 0.04;
                let base = (0.10 + fiber * 0.80 + sensor_jitter).clamp(0.01, 0.99);
                pixels.push([base, base * 0.97, base * 0.92]);
            }
        }
        LinearOpticalCapture::new(width, height, pixels).expect("valid synthetic capture")
    }

    #[test]
    fn vintage_puf_enrollment_verification_and_replay_rejection() {
        // Same garment_seed across enrollment & fresh probe, distinct capture_noise_seed per shot.
        let enroll_1 = make_synthetic_weave_capture(32, 32, 11, 4242);
        let enroll_2 = make_synthetic_weave_capture(32, 32, 22, 4242);
        let probe_fresh = make_synthetic_weave_capture(32, 32, 33, 4242);
        let counterfeit_garment = make_synthetic_weave_capture(32, 32, 44, 99999);

        let pairs = extract_weave_contrast_pairs(&enroll_1, 256, 0.15)
            .expect("extracts 256 disjoint weave contrast pairs");
        assert_eq!(pairs.len(), 256);

        let enrollment = VintagePufEnrollment::enroll(
            "1984-denim-jacket-collar-seam",
            &[enroll_1.clone(), enroll_2],
            &pairs,
            0.15,
            0.10,
        )
        .expect("enrolls vintage garment PUF");
        assert!(enrollment.stable_pairs >= 128);

        // Fresh capture of the same garment matches with near-zero Hamming distance.
        let verified = verify_vintage_garment_puf(
            &enrollment,
            &enrollment.enrollment_sha256,
            &probe_fresh,
        )
        .expect("verifies genuine vintage probe");
        assert!(verified.matches_reference);
        assert!(verified.fractional_hamming_distance <= 0.05);
        assert!(verified.worst_case_mismatch_fraction <= 0.10);

        // Exact duplicate capture replay MUST be rejected fail-closed.
        let replay_err = verify_vintage_garment_puf(
            &enrollment,
            &enrollment.enrollment_sha256,
            &enroll_1,
        )
        .expect_err("must reject exact enrollment replay");
        assert_eq!(replay_err, VintagePufError::DuplicateProbeReplayRejected);

        // Different garment microstructure must fail matching.
        let mismatch_res = verify_vintage_garment_puf(
            &enrollment,
            &enrollment.enrollment_sha256,
            &counterfeit_garment,
        )
        .expect("computes mismatch metrics");
        assert!(!mismatch_res.matches_reference);
        assert!(mismatch_res.worst_case_mismatch_fraction > 0.10);
    }
}
