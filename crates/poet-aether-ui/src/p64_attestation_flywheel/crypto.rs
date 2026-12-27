// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0 during active development, transitioning to finite-recoupment commercial licensing (https://github.com/mediaprophet/license — free for natural persons; preserving moral and material interests under UDHR Art. 27(2) and ICESCR Art. 15(1)(c)).

//! `BLAKE3`, `ML-DSA-65` key helpers, constant-time equality, wire envelope types,
//! and canonical serde adapters for `p64_attestation_flywheel`.

use core::fmt;
use ml_dsa::{EncodedVerifyingKey, MlDsa65, VerifyingKey};
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use std::hint::black_box;

use super::{
    AttestedRefinementRecord, MaturityLevel, TargetHostKind, BPS_DENOMINATOR, MAX_REUSE_COUNT,
    ML_DSA_65_PK_LEN, ML_DSA_65_SIG_LEN,
};

const Q42LEX_DOMAIN: &[u8] = b"qualia-vault/q42lex/v1\0";
const BATCH_DIGEST_DOMAIN: &[u8] = b"poet/p64-flywheel/batch/v1\0";
const JOB_DIGEST_DOMAIN: &[u8] = b"poet/p64-flywheel/job/v1\0";
const REUSE_DIGEST_DOMAIN: &[u8] = b"poet/p64-attestation-flywheel/reuse-digest/v1\0";

/// Serialized entry carrying both the refinement record and its contributor `ML-DSA-65` public key
/// so deserialization can verify structure and signature integrity before trust admission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireAttestedEntry {
    pub record: AttestedRefinementRecord,
    #[serde(with = "serde_mldsa65_pk")]
    pub issuer_pk_bytes: [u8; ML_DSA_65_PK_LEN],
}

/// Verified wire representation of `P64AttestationFlywheel`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct P64AttestationFlywheelWire {
    pub entries: Vec<WireAttestedEntry>,
    pub seen_reuse_proofs: Vec<[u8; 32]>,
}

/// Computes a constant-time 32-byte equality comparison.
#[inline]
pub fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    black_box(diff) == 0
}

#[inline]
pub fn is_issuer_pinned(digest: &[u8; 32], pinned_issuers: &[[u8; 32]]) -> bool {
    let zero = [0u8; 32];
    if ct_eq_32(digest, &zero) || pinned_issuers.is_empty() {
        return false;
    }
    let mut pinned = false;
    for pin in pinned_issuers {
        pinned |= !ct_eq_32(pin, &zero) && ct_eq_32(pin, digest);
    }
    pinned
}

#[inline]
pub fn blake3_hash_32(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

/// Computes a `qualia_vault::q_hash`-compatible 64-bit `Q42LEX` identifier using BLAKE3.
#[inline]
pub fn q_hash(term: &str) -> u64 {
    let mut h = blake3::Hasher::new();
    h.update(Q42LEX_DOMAIN);
    h.update(term.as_bytes());
    let d = h.finalize();
    let b = d.as_bytes();
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

pub fn encode_mldsa65_vk(vk: &VerifyingKey<MlDsa65>) -> [u8; ML_DSA_65_PK_LEN] {
    let enc = vk.encode();
    let mut out = [0u8; ML_DSA_65_PK_LEN];
    out.copy_from_slice(enc.as_slice());
    out
}

pub fn decode_mldsa65_vk(bytes: &[u8; ML_DSA_65_PK_LEN]) -> Result<VerifyingKey<MlDsa65>, FlywheelError> {
    let enc = EncodedVerifyingKey::<MlDsa65>::try_from(bytes.as_slice())
        .map_err(|_| FlywheelError::InvalidVerifyingKey)?;
    Ok(VerifyingKey::<MlDsa65>::decode(&enc))
}

#[inline]
pub fn issuer_pk_digest_of(vk: &VerifyingKey<MlDsa65>) -> [u8; 32] {
    blake3_hash_32(&encode_mldsa65_vk(vk))
}

pub(crate) fn blake3_u64_tagged(domain: &[u8], parts: &[&[u8]]) -> u64 {
    let mut h = blake3::Hasher::new();
    h.update(domain);
    for part in parts {
        h.update(&(part.len() as u64).to_le_bytes());
        h.update(part);
    }
    let d = h.finalize();
    let b = d.as_bytes();
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

pub(crate) fn compute_batch_digest(tuples: &[[u8; 48]]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(BATCH_DIGEST_DOMAIN);
    h.update(&(tuples.len() as u64).to_le_bytes());
    for tuple in tuples {
        h.update(tuple);
    }
    *h.finalize().as_bytes()
}

pub(crate) fn derive_job_digest(batch_digest: &[u8; 32], host: TargetHostKind, weight: u64) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(JOB_DIGEST_DOMAIN);
    h.update(batch_digest);
    h.update(&[host as u8]);
    h.update(&weight.to_le_bytes());
    *h.finalize().as_bytes()
}

/// Computes the domain-separated message digest signed for `ML-DSA-65` reuse attestations.
pub fn reuse_signing_digest(record_signing_digest: &[u8; 32], attestation_proof_digest: &[u8; 32]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(REUSE_DIGEST_DOMAIN);
    h.update(record_signing_digest);
    h.update(attestation_proof_digest);
    *h.finalize().as_bytes()
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn decode_hex_exact<const N: usize>(raw: &str) -> Result<[u8; N], String> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    let b = stripped.as_bytes();
    if b.len() != N * 2 {
        return Err(format!("expected {} hex chars ({N} bytes), got {}", N * 2, b.len()));
    }
    let nib = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    let mut out = [0u8; N];
    for (dst, pair) in out.iter_mut().zip(b.chunks_exact(2)) {
        let hi = nib(pair[0]).ok_or_else(|| "non-hex character in field".to_owned())?;
        let lo = nib(pair[1]).ok_or_else(|| "non-hex character in field".to_owned())?;
        *dst = (hi << 4) | lo;
    }
    Ok(out)
}

fn ser_fixed<const N: usize, S: Serializer>(v: &[u8; N], s: S) -> Result<S::Ok, S::Error> {
    if s.is_human_readable() {
        s.serialize_str(&encode_hex_lower(v))
    } else {
        s.serialize_bytes(v.as_slice())
    }
}

fn de_fixed<'de, const N: usize, D: Deserializer<'de>>(d: D, label: &'static str) -> Result<[u8; N], D::Error> {
    struct HexVisitor<const M: usize>(&'static str);
    impl<'de, const M: usize> de::Visitor<'de> for HexVisitor<M> {
        type Value = [u8; M];
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a {}-char hex string (optional 0x/0X prefix) for {}", M * 2, self.0)
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            decode_hex_exact::<M>(v).map_err(E::custom)
        }
    }
    struct BytesVisitor<const M: usize>(&'static str);
    impl<'de, const M: usize> de::Visitor<'de> for BytesVisitor<M> {
        type Value = [u8; M];
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{M} raw bytes for {}", self.0)
        }
        fn visit_bytes<E: de::Error>(self, v: &[u8]) -> Result<Self::Value, E> {
            <[u8; M]>::try_from(v).map_err(|_| E::custom(format!("expected {M}-byte {}", self.0)))
        }
        fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut out = [0u8; M];
            for slot in &mut out {
                *slot = seq.next_element()?.ok_or_else(|| de::Error::custom("byte sequence too short"))?;
            }
            if seq.next_element::<u8>()?.is_some() {
                return Err(de::Error::custom("byte sequence too long"));
            }
            Ok(out)
        }
    }
    if d.is_human_readable() {
        d.deserialize_str(HexVisitor::<N>(label))
    } else {
        d.deserialize_bytes(BytesVisitor::<N>(label))
    }
}

pub(crate) mod serde_mldsa65_sig {
    use super::*;
    pub fn serialize<S: Serializer>(v: &[u8; ML_DSA_65_SIG_LEN], s: S) -> Result<S::Ok, S::Error> {
        ser_fixed(v, s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; ML_DSA_65_SIG_LEN], D::Error> {
        de_fixed(d, "ML-DSA-65 signature")
    }
}

pub(crate) mod serde_mldsa65_pk {
    use super::*;
    pub fn serialize<S: Serializer>(v: &[u8; ML_DSA_65_PK_LEN], s: S) -> Result<S::Ok, S::Error> {
        ser_fixed(v, s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; ML_DSA_65_PK_LEN], D::Error> {
        de_fixed(d, "ML-DSA-65 verifying key")
    }
}

pub(crate) mod serde_nquin48_vec {
    use super::*;

    pub fn serialize<S: Serializer>(v: &Vec<[u8; 48]>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(|a| a.as_slice()))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<[u8; 48]>, D::Error> {
        let raw = Vec::<Vec<u8>>::deserialize(d)?;
        raw.into_iter()
            .map(|b| <[u8; 48]>::try_from(b.as_slice()).map_err(|_| de::Error::custom("expected 48-byte NQuin")))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlywheelError {
    NotHumanAttested(MaturityLevel),
    VerificationWeightOutOfRange(u32),
    NonZeroInitialReuseCount(u32),
    ReuseCountOverflow,
    ZeroReuseProofDigest,
    DuplicateReuseProof,
    ZeroPromptDigest,
    ZeroPreEditStateRoot,
    ZeroAttestedStateRoot,
    UnchangedStateRejected,
    ZeroEtalon4ViewHash,
    ZeroContributorCommitment,
    ZeroIssuerPkDigest,
    UntrustedIssuer,
    UnverifiedRecord,
    IssuerKeyMismatch,
    InvalidVerifyingKey,
    SigningFailed,
    InvalidSignature,
    InvalidTargetHost(u8),
    DuplicateRefinement,
    DuplicateStateDiff,
    RecordIndexOutOfBounds(usize),
    InternalStateMismatch,
    CborEncode(String),
    CborDecode(String),
}

impl fmt::Display for FlywheelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHumanAttested(lvl) => write!(f, "refinement not HumanAttested: {lvl:?}"),
            Self::VerificationWeightOutOfRange(bps) => write!(f, "verification_weight_bps {bps} exceeds {BPS_DENOMINATOR}"),
            Self::NonZeroInitialReuseCount(c) => write!(f, "reuse_count must be 0 on ingest (got {c})"),
            Self::ReuseCountOverflow => write!(f, "reuse_count exceeds u16::MAX ceiling ({MAX_REUSE_COUNT})"),
            Self::ZeroReuseProofDigest => write!(f, "reuse attestation proof digest must be non-zero"),
            Self::DuplicateReuseProof => write!(f, "reuse attestation proof digest already credited for record"),
            Self::ZeroPromptDigest => write!(f, "prompt_digest must be non-zero"),
            Self::ZeroPreEditStateRoot => write!(f, "pre_edit_state_root must be non-zero"),
            Self::ZeroAttestedStateRoot => write!(f, "attested_state_root must be non-zero"),
            Self::UnchangedStateRejected => write!(f, "pre_edit_state_root equals attested_state_root"),
            Self::ZeroEtalon4ViewHash => write!(f, "etalon_4view_hash must be non-zero"),
            Self::ZeroContributorCommitment => write!(f, "contributor_credential_commitment must be non-zero"),
            Self::ZeroIssuerPkDigest => write!(f, "issuer_pk_digest must be non-zero"),
            Self::UntrustedIssuer => write!(f, "issuer verifying key digest is not pinned"),
            Self::UnverifiedRecord => write!(f, "record has not passed pinned verification"),
            Self::IssuerKeyMismatch => write!(f, "issuer_pk_digest does not match supplied verifying key"),
            Self::InvalidVerifyingKey => write!(f, "invalid ML-DSA-65 verifying key bytes"),
            Self::SigningFailed => write!(f, "ML-DSA-65 signing failed"),
            Self::InvalidSignature => write!(f, "invalid ML-DSA-65 signature"),
            Self::InvalidTargetHost(d) => write!(f, "invalid TargetHostKind discriminant: {d}"),
            Self::DuplicateRefinement => write!(f, "duplicate (prompt_digest, attested_state_root)"),
            Self::DuplicateStateDiff => write!(f, "duplicate (pre_edit_state_root, attested_state_root, etalon_4view_hash)"),
            Self::RecordIndexOutOfBounds(idx) => write!(f, "record index {idx} out of bounds"),
            Self::InternalStateMismatch => write!(f, "flywheel internal record/key/verification length mismatch"),
            Self::CborEncode(msg) => write!(f, "cbor encode error: {msg}"),
            Self::CborDecode(msg) => write!(f, "cbor decode error: {msg}"),
        }
    }
}

impl std::error::Error for FlywheelError {}

pub(crate) fn validate_record_invariants(record: &AttestedRefinementRecord, allow_post_ingest_reuse: bool) -> Result<(), FlywheelError> {
    if record.maturity != MaturityLevel::HumanAttested { return Err(FlywheelError::NotHumanAttested(record.maturity)); }
    if (record.verification_weight_bps as u64) > BPS_DENOMINATOR {
        return Err(FlywheelError::VerificationWeightOutOfRange(record.verification_weight_bps));
    }
    if !allow_post_ingest_reuse && record.reuse_count != 0 {
        return Err(FlywheelError::NonZeroInitialReuseCount(record.reuse_count));
    }
    if record.reuse_count > MAX_REUSE_COUNT { return Err(FlywheelError::ReuseCountOverflow); }
    if record.prompt_digest == [0u8; 32] { return Err(FlywheelError::ZeroPromptDigest); }
    if record.pre_edit_state_root == [0u8; 32] { return Err(FlywheelError::ZeroPreEditStateRoot); }
    if record.attested_state_root == [0u8; 32] { return Err(FlywheelError::ZeroAttestedStateRoot); }
    if ct_eq_32(&record.pre_edit_state_root, &record.attested_state_root) { return Err(FlywheelError::UnchangedStateRejected); }
    if record.etalon_4view_hash == [0u8; 32] { return Err(FlywheelError::ZeroEtalon4ViewHash); }
    if record.contributor_credential_commitment == [0u8; 32] { return Err(FlywheelError::ZeroContributorCommitment); }
    if record.issuer_pk_digest == [0u8; 32] { return Err(FlywheelError::ZeroIssuerPkDigest); }
    Ok(())
}

pub(crate) fn validate_record_structure_with_reuse(
    existing: &[AttestedRefinementRecord],
    record: &AttestedRefinementRecord,
    allow_post_ingest_reuse: bool,
) -> Result<(), FlywheelError> {
    validate_record_invariants(record, allow_post_ingest_reuse)?;
    if existing.iter().any(|r| ct_eq_32(&r.prompt_digest, &record.prompt_digest) && ct_eq_32(&r.attested_state_root, &record.attested_state_root)) {
        return Err(FlywheelError::DuplicateRefinement);
    }
    if existing.iter().any(|r| {
        ct_eq_32(&r.pre_edit_state_root, &record.pre_edit_state_root)
            && ct_eq_32(&r.attested_state_root, &record.attested_state_root)
            && ct_eq_32(&r.etalon_4view_hash, &record.etalon_4view_hash)
    }) {
        return Err(FlywheelError::DuplicateStateDiff);
    }
    Ok(())
}

#[cfg(test)]
mod r6d_tests {
    use super::super::{
        AttestedRefinementRecord, MaturityLevel, P64AttestationFlywheel,
        ML_DSA_65_SIG_LEN, P64_FLYWHEEL_REUSE_MLDSA_CTX,
    };
    use super::{is_issuer_pinned, issuer_pk_digest_of, reuse_signing_digest, FlywheelError};
    use ml_dsa::{ExpandedSigningKey, MlDsa65};

    #[test]
    fn zero_issuer_pin_always_rejected() {
        let zero = [0u8; 32];
        let nonzero = [0x42u8; 32];
        assert!(!is_issuer_pinned(&zero, &[zero]));
        assert!(!is_issuer_pinned(&zero, &[nonzero, zero]));
        assert!(!is_issuer_pinned(&nonzero, &[]));
        assert!(!is_issuer_pinned(&nonzero, &[zero]));
        assert!(is_issuer_pinned(&nonzero, &[zero, nonzero]));
    }

    #[test]
    fn wire_roundtrip_preserves_replay_protection_and_signed_reuse() {
        let sk = ExpandedSigningKey::<MlDsa65>::from_seed(&[0x61u8; 32].into());
        let vk = sk.verifying_key();
        let pin = issuer_pk_digest_of(&vk);
        let rogue_sk = ExpandedSigningKey::<MlDsa65>::from_seed(&[0x73u8; 32].into());
        let rogue_vk = rogue_sk.verifying_key();
        let mut rec = AttestedRefinementRecord {
            prompt_digest: [0x11; 32],
            pre_edit_state_root: [0x22; 32],
            attested_state_root: [0x33; 32],
            etalon_4view_hash: [0x44; 32],
            contributor_credential_commitment: [0x55; 32],
            issuer_pk_digest: [0u8; 32],
            maturity: MaturityLevel::HumanAttested,
            reuse_count: 0,
            verification_weight_bps: 8_000,
            attested_epoch_secs: 1_766_740_000,
            mldsa_sig: [0u8; ML_DSA_65_SIG_LEN],
        };
        rec.sign_with_mldsa65(&sk).unwrap();
        let mut fw = P64AttestationFlywheel::new();
        let idx = fw.record_refinement(rec, &vk, &[pin]).unwrap();
        assert_eq!(fw.credit_reuse_with_proof(idx, &[0u8; 32]), Err(FlywheelError::ZeroReuseProofDigest));
        let proof = [0x9Au8; 32];
        assert_eq!(fw.credit_reuse_with_proof(idx, &proof), Ok(10_000));
        assert_eq!(fw.credit_reuse_with_proof(idx, &proof), Err(FlywheelError::DuplicateReuseProof));

        // Signed reuse attestation: rejects unpinned/tampered, accepts pinned valid ML-DSA-65 sig.
        let proof2 = [0x4Bu8; 32];
        let msg2 = reuse_signing_digest(&fw.records()[idx].signing_digest(), &proof2);
        let sig2: [u8; ML_DSA_65_SIG_LEN] = sk.sign_deterministic(&msg2, P64_FLYWHEEL_REUSE_MLDSA_CTX).unwrap().encode().as_slice().try_into().unwrap();
        let mut bad_sig2 = sig2; bad_sig2[0] ^= 0xFF;
        assert_eq!(fw.credit_reuse_signed(idx, &proof2, &rogue_vk, &[pin], &sig2), Err(FlywheelError::UntrustedIssuer));
        assert_eq!(fw.credit_reuse_signed(idx, &proof2, &vk, &[pin], &bad_sig2), Err(FlywheelError::InvalidSignature));
        assert_eq!(fw.credit_reuse_signed(idx, &proof2, &vk, &[pin], &sig2), Ok(12_000));
        assert_eq!(fw.credit_reuse_signed(idx, &proof2, &vk, &[pin], &sig2), Err(FlywheelError::DuplicateReuseProof));

        let wire = fw.to_wire().unwrap();
        assert_eq!(wire.seen_reuse_proofs, vec![proof2, proof]); // sorted & deduped
        let json = serde_json::to_string(&wire).unwrap();
        let mut unpinned: P64AttestationFlywheel = serde_json::from_str(&json).unwrap();
        assert_eq!(unpinned.records()[0].reuse_count, 2);
        assert!(!unpinned.is_record_verified(0));
        assert_eq!(unpinned.verify_trusted_pins(&[pin]), Ok(()));
        assert!(unpinned.is_record_verified(0));
        // Duplicate proof digests remain rejected across wire roundtrip.
        assert_eq!(unpinned.credit_reuse_with_proof(0, &proof), Err(FlywheelError::DuplicateReuseProof));
        assert_eq!(unpinned.credit_reuse_signed(0, &proof2, &vk, &[pin], &sig2), Err(FlywheelError::DuplicateReuseProof));

        let mut stripped = wire.clone(); stripped.seen_reuse_proofs.clear();
        assert_eq!(P64AttestationFlywheel::from_wire_verified(stripped, &[pin]).err(), Some(FlywheelError::InternalStateMismatch));
        let mut dup_proof = wire.clone(); dup_proof.seen_reuse_proofs.push(proof);
        assert_eq!(P64AttestationFlywheel::from_wire_verified(dup_proof, &[pin]).err(), Some(FlywheelError::DuplicateReuseProof));
        let mut zero_proof = wire.clone(); zero_proof.seen_reuse_proofs.push([0u8; 32]);
        assert_eq!(P64AttestationFlywheel::from_wire_verified(zero_proof, &[pin]).err(), Some(FlywheelError::ZeroReuseProofDigest));

        let mut verified = P64AttestationFlywheel::from_wire_verified(wire, &[pin]).unwrap();
        assert_eq!(verified.records()[0].reuse_count, 2);
        assert!(verified.is_record_verified(0));
        assert_eq!(verified.credit_reuse_with_proof(0, &proof), Err(FlywheelError::DuplicateReuseProof));
    }
}
