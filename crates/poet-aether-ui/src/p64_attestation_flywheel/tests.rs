// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0 during active development, transitioning to finite-recoupment commercial licensing (https://github.com/mediaprophet/license — free for natural persons; preserving moral and material interests under UDHR Art. 27(2) and ICESCR Art. 15(1)(c)).

use super::*;

fn keypair(seed_byte: u8) -> (ExpandedSigningKey<MlDsa65>, VerifyingKey<MlDsa65>, [u8; 32]) {
    let seed = [seed_byte; 32];
    let sk = ExpandedSigningKey::<MlDsa65>::from_seed(&seed.into());
    let vk = sk.verifying_key();
    let pin = issuer_pk_digest_of(&vk);
    (sk, vk, pin)
}

fn signed_record(
    maturity: MaturityLevel,
    sk: &ExpandedSigningKey<MlDsa65>,
) -> AttestedRefinementRecord {
    let mut rec = AttestedRefinementRecord {
        prompt_digest: [0x11; 32],
        pre_edit_state_root: [0x22; 32],
        attested_state_root: [0x33; 32],
        etalon_4view_hash: [0x44; 32],
        contributor_credential_commitment: [0x55; 32],
        issuer_pk_digest: [0u8; 32],
        maturity,
        reuse_count: 0,
        verification_weight_bps: 8_000,
        attested_epoch_secs: 1_766_740_000,
        mldsa_sig: [0u8; ML_DSA_65_SIG_LEN],
    };
    rec.sign_with_mldsa65(sk).expect("sign refinement");
    rec
}

#[test]
fn valid_human_attested_nquin_48_layout_cbor_and_json_roundtrip() {
    let (sk, vk, pin) = keypair(0x64);
    let mut flywheel = P64AttestationFlywheel::new();
    let rec = signed_record(MaturityLevel::HumanAttested, &sk);
    let pk_bytes = encode_mldsa65_vk(&vk);
    assert_eq!(flywheel.record_refinement_with_pk_bytes(rec.clone(), &pk_bytes, &[pin]), Ok(0));

    // Unverified encode_nquin_struct MUST NOT set SHACL_VALID or MLDSA65_VERIFIED.
    let unverified = rec.encode_nquin_struct();
    assert_eq!(unverified.flags(), NQUIN_FLAG_HOST_AGNOSTIC_DIGEST);

    // Verified projection gates verification flags behind pinned ML-DSA-65 verification.
    let nquin = rec.to_verified_nquin48(&vk, &[pin]).expect("verified nquin");
    let nquin_bytes = rec.encode_nquin_48_verified(&vk, &[pin]).expect("verified bytes");
    assert_eq!(nquin_bytes, nquin.to_le_bytes());
    assert_eq!(nquin.predicate_id, q_hash(NQUIN_PREDICATE_ATTESTED_REFINEMENT_IRI));
    assert_eq!(&nquin_bytes[8..16], &nquin.predicate_id.to_le_bytes());
    assert_eq!(&nquin_bytes[32..40], &rec.attested_epoch_secs.to_le_bytes());
    assert_eq!(
        nquin.flags(),
        NQUIN_FLAG_SHACL_VALID | NQUIN_FLAG_MLDSA65_VERIFIED | NQUIN_FLAG_HOST_AGNOSTIC_DIGEST
    );
    assert_eq!(nquin.anvil_trust_tier(), 3);
    assert_eq!(nquin.weight_bps_tag(), 8_000);
    assert_eq!(nquin.reuse_count_tag(), 0);

    // Unpinned or forged record must fail to_verified_nquin48.
    assert_eq!(rec.to_verified_nquin48(&vk, &[]), Err(FlywheelError::UntrustedIssuer));
    let mut forged = rec.clone();
    forged.mldsa_sig[0] ^= 0xFF;
    assert_eq!(forged.to_verified_nquin48(&vk, &[pin]), Err(FlywheelError::InvalidSignature));
    assert_eq!(forged.encode_nquin_struct().flags(), NQUIN_FLAG_HOST_AGNOSTIC_DIGEST);

    let cbor = rec.encode_cbor().expect("cbor encode");
    assert_eq!(AttestedRefinementRecord::decode_cbor(&cbor).expect("cbor decode"), rec);

    // Verify JSON roundtrip including 0x and 0X hex prefixes on signature.
    let json = serde_json::to_string(&rec).expect("json encode");
    let decoded: AttestedRefinementRecord = serde_json::from_str(&json).expect("json decode");
    assert_eq!(decoded, rec);
    let mut val = serde_json::to_value(&rec).expect("to_value");
    let sig_hex = val["mldsa_sig"].as_str().unwrap().to_owned();
    val["mldsa_sig"] = serde_json::Value::String(format!("0x{sig_hex}"));
    assert_eq!(serde_json::from_value::<AttestedRefinementRecord>(val.clone()).unwrap(), rec);
    val["mldsa_sig"] = serde_json::Value::String(format!("0X{}", sig_hex.to_uppercase()));
    assert_eq!(serde_json::from_value::<AttestedRefinementRecord>(val).unwrap(), rec);
}

#[test]
fn rejects_invalid_sig_tampered_fields_and_unpinned_issuer() {
    let (sk, vk, pin) = keypair(0x21);
    let (rogue_sk, rogue_vk, rogue_pin) = keypair(0x99);
    let mut flywheel = P64AttestationFlywheel::new();

    let mut bad_sig = signed_record(MaturityLevel::HumanAttested, &sk);
    bad_sig.mldsa_sig[17] ^= 0x04;
    assert_eq!(flywheel.record_refinement(bad_sig, &vk, &[pin]), Err(FlywheelError::InvalidSignature));

    let mut tampered_prompt = signed_record(MaturityLevel::HumanAttested, &sk);
    tampered_prompt.prompt_digest[0] ^= 0x01;
    assert_eq!(flywheel.record_refinement(tampered_prompt, &vk, &[pin]), Err(FlywheelError::InvalidSignature));

    let mut tampered_weight = signed_record(MaturityLevel::HumanAttested, &sk);
    tampered_weight.verification_weight_bps = 9_000;
    assert_eq!(flywheel.record_refinement(tampered_weight, &vk, &[pin]), Err(FlywheelError::InvalidSignature));

    let unpinned_rec = signed_record(MaturityLevel::HumanAttested, &rogue_sk);
    assert_eq!(flywheel.record_refinement(unpinned_rec.clone(), &rogue_vk, &[pin]), Err(FlywheelError::UntrustedIssuer));
    assert_eq!(flywheel.record_refinement(unpinned_rec.clone(), &rogue_vk, &[]), Err(FlywheelError::UntrustedIssuer));
    assert_eq!(flywheel.record_refinement(unpinned_rec, &vk, &[pin, rogue_pin]), Err(FlywheelError::IssuerKeyMismatch));
    assert!(flywheel.records().is_empty());
}

#[test]
fn rejects_forged_deserialization_and_unpinned_flywheel_gate() {
    let (sk, vk, pin) = keypair(0x31);
    let (rogue_sk, rogue_vk, rogue_pin) = keypair(0x82);
    let rec = signed_record(MaturityLevel::HumanAttested, &sk);
    let pk_bytes = encode_mldsa65_vk(&vk);

    // Raw legacy `{ "records": [...] }` without public keys is rejected on Deserialize.
    let legacy = serde_json::json!({ "records": [rec.clone()] });
    assert!(serde_json::from_value::<P64AttestationFlywheel>(legacy).is_err());

    // Forged signature in wire envelope is rejected on Deserialize.
    let mut forged = rec.clone();
    forged.mldsa_sig[5] ^= 0x08;
    let forged_wire = P64AttestationFlywheelWire {
        entries: vec![WireAttestedEntry { record: forged, issuer_pk_bytes: pk_bytes }],
        seen_reuse_proofs: Vec::new(),
    };
    let forged_json = serde_json::to_string(&forged_wire).unwrap();
    assert!(serde_json::from_str::<P64AttestationFlywheel>(&forged_json).is_err());

    // Valid wire with duplicate entries is rejected on Deserialize.
    let dup_wire = P64AttestationFlywheelWire {
        entries: vec![
            WireAttestedEntry { record: rec.clone(), issuer_pk_bytes: pk_bytes },
            WireAttestedEntry { record: rec.clone(), issuer_pk_bytes: pk_bytes },
        ],
        seen_reuse_proofs: Vec::new(),
    };
    let dup_json = serde_json::to_string(&dup_wire).unwrap();
    assert!(serde_json::from_str::<P64AttestationFlywheel>(&dup_json).is_err());
    assert_eq!(P64AttestationFlywheel::from_wire_verified(dup_wire, &[pin]).err(), Some(FlywheelError::DuplicateRefinement));

    // DraftScaffold in wire envelope is rejected on Deserialize.
    let draft_wire = P64AttestationFlywheelWire {
        entries: vec![WireAttestedEntry { record: signed_record(MaturityLevel::DraftScaffold, &sk), issuer_pk_bytes: pk_bytes }],
        seen_reuse_proofs: Vec::new(),
    };
    assert!(serde_json::from_str::<P64AttestationFlywheel>(&serde_json::to_string(&draft_wire).unwrap()).is_err());

    // Rogue validly-signed wire deserializes unverified (`verified == false`) and fails closed on credit & queue.
    let rogue_wire = P64AttestationFlywheelWire {
        entries: vec![WireAttestedEntry {
            record: signed_record(MaturityLevel::HumanAttested, &rogue_sk),
            issuer_pk_bytes: encode_mldsa65_vk(&rogue_vk),
        }],
        seen_reuse_proofs: Vec::new(),
    };
    let rogue_json = serde_json::to_string(&rogue_wire).unwrap();
    let mut unpinned_fw: P64AttestationFlywheel = serde_json::from_str(&rogue_json).unwrap();
    assert!(!unpinned_fw.is_record_verified(0));
    assert_eq!(unpinned_fw.credit_reuse(0), Err(FlywheelError::UnverifiedRecord));
    assert_eq!(unpinned_fw.queue_overnight_reprojection(&[TargetHostKind::Qwen4HybridGdnMoe], &[pin]), Err(FlywheelError::UnverifiedRecord));
    assert_eq!(unpinned_fw.verify_trusted_pins(&[pin]), Err(FlywheelError::UntrustedIssuer));
    assert_eq!(unpinned_fw.verify_trusted_pins(&[rogue_pin]), Ok(()));
    assert!(unpinned_fw.is_record_verified(0));
    // Reprojection with mismatched pin still fails closed even after prior verify_trusted_pins.
    assert_eq!(unpinned_fw.queue_overnight_reprojection(&[TargetHostKind::Qwen4HybridGdnMoe], &[pin]), Err(FlywheelError::UntrustedIssuer));

    // from_wire_verified admits pinned entries cleanly.
    let good_wire = P64AttestationFlywheelWire {
        entries: vec![WireAttestedEntry { record: rec, issuer_pk_bytes: pk_bytes }],
        seen_reuse_proofs: Vec::new(),
    };
    let good_fw = P64AttestationFlywheel::from_wire_verified(good_wire, &[pin]).unwrap();
    assert!(good_fw.is_record_verified(0));
}

#[test]
fn rejects_unknown_json_and_cbor_fields() {
    let (sk, _, _) = keypair(0x33);
    let rec = signed_record(MaturityLevel::HumanAttested, &sk);
    let mut val = serde_json::to_value(&rec).expect("to_value");
    val.as_object_mut().unwrap().insert("raw_prompt".into(), serde_json::Value::String("leaked prompt".into()));
    assert!(serde_json::from_str::<AttestedRefinementRecord>(&serde_json::to_string(&val).unwrap()).is_err());

    let cbor = rec.encode_cbor().unwrap();
    let mut cval: ciborium::value::Value = ciborium::de::from_reader(&cbor[..]).unwrap();
    assert_eq!(cval.as_map().expect("CBOR map").len(), 11);
    cval.as_map_mut().unwrap().push((ciborium::value::Value::Text("unexpected".into()), ciborium::value::Value::Integer(1.into())));
    let mut bad_cbor = Vec::new();
    ciborium::ser::into_writer(&cval, &mut bad_cbor).unwrap();
    assert!(AttestedRefinementRecord::decode_cbor(&bad_cbor).is_err());
}

#[test]
fn rejects_draft_computed_unchanged_state_zero_digests_and_bounds() {
    let (sk, vk, pin) = keypair(0x44);
    let mut flywheel = P64AttestationFlywheel::new();

    for lvl in [MaturityLevel::DraftScaffold, MaturityLevel::ComputedVerified] {
        assert_eq!(flywheel.record_refinement(signed_record(lvl, &sk), &vk, &[pin]), Err(FlywheelError::NotHumanAttested(lvl)));
    }
    let mut unchanged = signed_record(MaturityLevel::HumanAttested, &sk);
    unchanged.attested_state_root = unchanged.pre_edit_state_root;
    unchanged.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(unchanged, &vk, &[pin]), Err(FlywheelError::UnchangedStateRejected));

    let mut zero_prompt = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_prompt.prompt_digest = [0u8; 32];
    zero_prompt.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(zero_prompt, &vk, &[pin]), Err(FlywheelError::ZeroPromptDigest));

    let mut zero_pre = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_pre.pre_edit_state_root = [0u8; 32];
    zero_pre.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(zero_pre, &vk, &[pin]), Err(FlywheelError::ZeroPreEditStateRoot));

    let mut zero_post = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_post.attested_state_root = [0u8; 32];
    zero_post.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(zero_post, &vk, &[pin]), Err(FlywheelError::ZeroAttestedStateRoot));

    let mut zero_etalon = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_etalon.etalon_4view_hash = [0u8; 32];
    zero_etalon.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(zero_etalon, &vk, &[pin]), Err(FlywheelError::ZeroEtalon4ViewHash));

    let mut zero_contrib = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_contrib.contributor_credential_commitment = [0u8; 32];
    zero_contrib.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(zero_contrib, &vk, &[pin]), Err(FlywheelError::ZeroContributorCommitment));

    let mut zero_issuer = signed_record(MaturityLevel::HumanAttested, &sk);
    zero_issuer.issuer_pk_digest = [0u8; 32];
    assert_eq!(flywheel.record_refinement(zero_issuer, &vk, &[pin]), Err(FlywheelError::ZeroIssuerPkDigest));

    let mut overweight = signed_record(MaturityLevel::HumanAttested, &sk);
    overweight.verification_weight_bps = 10_001;
    overweight.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(overweight, &vk, &[pin]), Err(FlywheelError::VerificationWeightOutOfRange(10_001)));

    let mut pre_reused = signed_record(MaturityLevel::HumanAttested, &sk);
    pre_reused.reuse_count = 1;
    assert_eq!(flywheel.record_refinement(pre_reused, &vk, &[pin]), Err(FlywheelError::NonZeroInitialReuseCount(1)));

    let mut exact_cap = signed_record(MaturityLevel::HumanAttested, &sk);
    exact_cap.verification_weight_bps = 10_000;
    exact_cap.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(exact_cap, &vk, &[pin]), Ok(0));
}

#[test]
fn target_host_discriminants_match_host_family_arch_and_deduplicate_batches() {
    assert_eq!(TargetHostKind::Qwen4HybridGdnMoe as u8, 1);
    assert_eq!(TargetHostKind::Gemma4UnifiedMoe as u8, 2);
    assert_eq!(TargetHostKind::Qwen35CompactVlm as u8, 3);
    assert_eq!(TargetHostKind::QualiaMicroP64 as u8, 4);
    assert_eq!(TargetHostKind::from_u8(1), Ok(TargetHostKind::Qwen4HybridGdnMoe));
    assert_eq!(TargetHostKind::from_u8(2), Ok(TargetHostKind::Gemma4UnifiedMoe));
    assert_eq!(TargetHostKind::from_u8(3), Ok(TargetHostKind::Qwen35CompactVlm));
    assert_eq!(TargetHostKind::from_u8(4), Ok(TargetHostKind::QualiaMicroP64));
    for bad in [0u8, 5u8, 8u8, 255u8] {
        assert_eq!(TargetHostKind::from_u8(bad), Err(FlywheelError::InvalidTargetHost(bad)));
    }
    assert!(serde_json::from_str::<TargetHostKind>("\"InvalidHost\"").is_err());

    let (sk, vk, pin) = keypair(0x55);
    let mut flywheel = P64AttestationFlywheel::new();
    let rec = signed_record(MaturityLevel::HumanAttested, &sk);
    assert_eq!(flywheel.record_refinement(rec.clone(), &vk, &[pin]), Ok(0));
    assert_eq!(flywheel.record_refinement(rec.clone(), &vk, &[pin]), Err(FlywheelError::DuplicateRefinement));

    let mut same_diff = rec.clone();
    same_diff.prompt_digest = [0x99; 32];
    same_diff.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(same_diff, &vk, &[pin]), Err(FlywheelError::DuplicateStateDiff));

    let mut distinct = rec.clone();
    distinct.prompt_digest = [0x99; 32];
    distinct.etalon_4view_hash = [0x88; 32];
    distinct.sign_with_mldsa65(&sk).unwrap();
    assert_eq!(flywheel.record_refinement(distinct, &vk, &[pin]), Ok(1));

    let jobs = flywheel
        .queue_overnight_reprojection(
            &[
                TargetHostKind::Qwen4HybridGdnMoe,
                TargetHostKind::Gemma4UnifiedMoe,
                TargetHostKind::QualiaMicroP64,
                TargetHostKind::Gemma4UnifiedMoe,
            ],
            &[pin],
        )
        .expect("queue jobs");
    assert_eq!(jobs.len(), 3);
    assert_eq!(jobs[0].nquin_48_tuples.len(), 2);
    assert_eq!(jobs[0].total_epistemic_weight_bps, 16_000);
    assert_eq!(jobs[0].canonical_batch_digest, jobs[1].canonical_batch_digest);
    assert_ne!(jobs[0].job_digest, jobs[1].job_digest);
    assert_ne!(jobs[1].job_digest, jobs[2].job_digest);
    for job in &jobs {
        assert!(job.incremental_only && job.preserves_canonical_tuples);
        for tuple in &job.nquin_48_tuples {
            let flags = u16::from_le_bytes([tuple[40], tuple[41]]);
            assert_eq!(flags, NQUIN_FLAG_SHACL_VALID | NQUIN_FLAG_MLDSA65_VERIFIED | NQUIN_FLAG_HOST_AGNOSTIC_DIGEST);
        }
    }
}

#[test]
fn reuse_credit_is_bounded_requires_verified_record_and_preserves_signature() {
    let (sk, vk, pin) = keypair(0x77);
    let mut flywheel = P64AttestationFlywheel::new();
    let rec = signed_record(MaturityLevel::HumanAttested, &sk);
    let contrib = rec.contributor_credential_commitment;
    let idx = flywheel.record_refinement(rec, &vk, &[pin]).unwrap();
    assert_eq!(flywheel.epistemic_labor_score(&contrib), 8_000);
    assert_eq!(flywheel.credit_reuse(idx), Ok(10_000));
    assert_eq!(flywheel.credit_reuse(idx), Ok(12_000));
    assert_eq!(flywheel.epistemic_labor_score(&contrib), 12_000);
    assert!(flywheel.records()[idx].verify_pinned(&vk, &[pin]).is_ok());
    assert_eq!(flywheel.records()[idx].encode_nquin_struct().reuse_count_tag(), 2);

    // Cap enforcement at u16::MAX (MAX_REUSE_COUNT).
    flywheel.records[idx].reuse_count = MAX_REUSE_COUNT;
    assert_eq!(flywheel.credit_reuse(idx), Err(FlywheelError::ReuseCountOverflow));
    assert_eq!(flywheel.records()[idx].reuse_count, MAX_REUSE_COUNT);

    // Unverified record cannot accumulate reuse credits.
    flywheel.verified[idx] = false;
    flywheel.records[idx].reuse_count = 0;
    assert_eq!(flywheel.credit_reuse(idx), Err(FlywheelError::UnverifiedRecord));
    assert_eq!(flywheel.epistemic_labor_score(&contrib), 0);
}
