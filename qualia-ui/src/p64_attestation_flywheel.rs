// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0 during active development, transitioning to finite-recoupment commercial licensing (https://github.com/mediaprophet/license — free for natural persons; preserving moral and material interests under UDHR Art. 27(2) and ICESCR Art. 15(1)(c)).

//! P64-WP-8b: Closed-loop `env:HumanAttested` continual-learning flywheel.
//! Host-agnostic 32-byte digest provenance, deterministic 48-byte `NQuin`
//! projection, integer basis-point epistemic-labor accounting, and overnight
//! incremental `.p64` reprojection across specialist inference hosts.
//!
//! Note: Cryptographic `ML-DSA-65` signature verification is a host-boundary
//! obligation (`poet/qualia-ui` carries no `blake3`/`ml-dsa` dependencies);
//! callers must verify attestations before calling `record_refinement`.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;

pub const BPS_DENOMINATOR: u64 = 10_000;
pub const REUSE_BONUS_BPS: u64 = 2_500;
pub const NQUIN_PREDICATE_ATTESTED_REFINEMENT: u64 = 0x5036_345F_4841_5201;
pub const NQUIN_FLAG_HOST_AGNOSTIC_DIGEST: u8 = 0x80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MaturityLevel { DraftScaffold = 0, ComputedVerified = 1, HumanAttested = 2 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TargetHostKind {
    Qwen4HybridGdnMoe = 0,
    Gemma4UnifiedMoe = 1,
    Qwen35CompactVlm = 2,
    QualiaMicroP64 = 3,
}

impl TargetHostKind {
    pub const fn host_tag(self) -> &'static str {
        match self {
            Self::Qwen4HybridGdnMoe => "qwen4-hybrid-gdn-moe",
            Self::Gemma4UnifiedMoe => "gemma4-unified-moe",
            Self::Qwen35CompactVlm => "qwen35-compact-vlm",
            Self::QualiaMicroP64 => "qualia-micro-p64",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlywheelError {
    NotHumanAttested(MaturityLevel),
    VerificationWeightOutOfRange(u32),
    NonZeroInitialReuseCount(u32),
    ZeroPromptDigest,
    ZeroPreEditStateRoot,
    ZeroAttestedStateRoot,
    UnchangedStateRejected,
    ZeroEtalon4ViewHash,
    ZeroContributorCommitment,
    DuplicateRefinement,
    DuplicateStateDiff,
    RecordIndexOutOfBounds(usize),
    CborEncode(String),
    CborDecode(String),
}

impl fmt::Display for FlywheelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotHumanAttested(lvl) => write!(f, "refinement not HumanAttested: {lvl:?}"),
            Self::VerificationWeightOutOfRange(bps) => write!(f, "verification_weight_bps {bps} exceeds {BPS_DENOMINATOR}"),
            Self::NonZeroInitialReuseCount(count) => write!(f, "reuse_count must be 0 on ingest (got {count})"),
            Self::ZeroPromptDigest => write!(f, "prompt_digest must be non-zero"),
            Self::ZeroPreEditStateRoot => write!(f, "pre_edit_state_root must be non-zero"),
            Self::ZeroAttestedStateRoot => write!(f, "attested_state_root must be non-zero"),
            Self::UnchangedStateRejected => write!(f, "pre_edit_state_root equals attested_state_root"),
            Self::ZeroEtalon4ViewHash => write!(f, "etalon_4view_hash must be non-zero"),
            Self::ZeroContributorCommitment => write!(f, "contributor_credential_commitment must be non-zero"),
            Self::DuplicateRefinement => write!(f, "duplicate (prompt_digest, attested_state_root)"),
            Self::DuplicateStateDiff => write!(f, "duplicate (pre_edit_state_root, attested_state_root, etalon_4view_hash)"),
            Self::RecordIndexOutOfBounds(idx) => write!(f, "record index {idx} out of bounds"),
            Self::CborEncode(msg) => write!(f, "cbor encode error: {msg}"),
            Self::CborDecode(msg) => write!(f, "cbor decode error: {msg}"),
        }
    }
}

impl std::error::Error for FlywheelError {}

/// Host-agnostic digest record; raw user prompt strings are never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttestedRefinementRecord {
    pub prompt_digest: [u8; 32],
    pub pre_edit_state_root: [u8; 32],
    pub attested_state_root: [u8; 32],
    pub etalon_4view_hash: [u8; 32],
    pub contributor_credential_commitment: [u8; 32],
    pub maturity: MaturityLevel,
    pub reuse_count: u32,
    pub verification_weight_bps: u32,
    pub attested_epoch_secs: u64,
}

impl AttestedRefinementRecord {
    /// Deterministic 48-byte `NQuin` projection (`6 x u64` LE):
    /// subject / predicate / object / context / epoch / flags_and_weight.
    pub fn encode_nquin_48(&self) -> [u8; 48] {
        let subject = fold_digest_u64(&self.attested_state_root, 0x5355_424A_5F50_3634);
        let predicate = NQUIN_PREDICATE_ATTESTED_REFINEMENT;
        let object = fold_digest_u64(&self.prompt_digest, 0x4F42_4A5F_5036_3401);
        let context = fold_digest_u64(&self.etalon_4view_hash, 0x4354_585F_4554_4101)
            ^ fold_digest_u64(&self.contributor_credential_commitment, 0x4354_585F_434F_4E02)
            ^ fold_digest_u64(&self.pre_edit_state_root, 0x4354_585F_5052_4503);
        let epoch = self.attested_epoch_secs;
        let clamped_reuse = (self.reuse_count.min(0x00FF_FFFF) as u64) << 32;
        let flags_byte = (NQUIN_FLAG_HOST_AGNOSTIC_DIGEST | (self.maturity as u8)) as u64;
        let flags_and_weight = (self.verification_weight_bps as u64) | clamped_reuse | (flags_byte << 56);
        let lanes = [subject, predicate, object, context, epoch, flags_and_weight];
        let mut out = [0u8; 48];
        for (i, lane) in lanes.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&lane.to_le_bytes());
        }
        out
    }

    pub fn encode_cbor(&self) -> Result<Vec<u8>, FlywheelError> {
        let mut buf = Vec::new();
        ciborium::ser::into_writer(self, &mut buf).map_err(|e| FlywheelError::CborEncode(e.to_string()))?;
        Ok(buf)
    }

    pub fn decode_cbor(bytes: &[u8]) -> Result<Self, FlywheelError> {
        ciborium::de::from_reader(bytes).map_err(|e| FlywheelError::CborDecode(e.to_string()))
    }

    pub fn epistemic_credit_bps(&self) -> u64 {
        let bonus = (self.reuse_count as u64).saturating_mul(REUSE_BONUS_BPS);
        let factor = BPS_DENOMINATOR.saturating_add(bonus);
        (self.verification_weight_bps as u64).saturating_mul(factor) / BPS_DENOMINATOR
    }
}

mod serde_nquin48_vec {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &Vec<[u8; 48]>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(v.iter().map(|a| a.as_slice()))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<[u8; 48]>, D::Error> {
        let raw = Vec::<Vec<u8>>::deserialize(d)?;
        raw.into_iter()
            .map(|b| <[u8; 48]>::try_from(b.as_slice()).map_err(|_| D::Error::custom("expected 48-byte NQuin")))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReprojectionJob {
    pub job_digest: [u8; 32],
    pub target_host: TargetHostKind,
    pub host_tag: String,
    pub canonical_batch_digest: [u8; 32],
    #[serde(with = "serde_nquin48_vec")]
    pub nquin_48_tuples: Vec<[u8; 48]>,
    pub total_epistemic_weight_bps: u64,
    pub incremental_only: bool,
    pub preserves_canonical_tuples: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct P64AttestationFlywheel {
    records: Vec<AttestedRefinementRecord>,
}

impl P64AttestationFlywheel {
    pub fn new() -> Self {
        Self { records: Vec::new() }
    }

    pub fn records(&self) -> &[AttestedRefinementRecord] {
        &self.records
    }

    /// Records an attested refinement after structural and dedup validation.
    ///
    /// Cryptographic `ML-DSA-65` signature verification is a host-boundary
    /// obligation (`poet/qualia-ui` carries no `blake3`/`ml-dsa` deps).
    pub fn record_refinement(&mut self, record: AttestedRefinementRecord) -> Result<usize, FlywheelError> {
        if record.maturity != MaturityLevel::HumanAttested {
            return Err(FlywheelError::NotHumanAttested(record.maturity));
        }
        if (record.verification_weight_bps as u64) > BPS_DENOMINATOR {
            return Err(FlywheelError::VerificationWeightOutOfRange(record.verification_weight_bps));
        }
        if record.reuse_count != 0 {
            return Err(FlywheelError::NonZeroInitialReuseCount(record.reuse_count));
        }
        if record.prompt_digest == [0u8; 32] { return Err(FlywheelError::ZeroPromptDigest); }
        if record.pre_edit_state_root == [0u8; 32] { return Err(FlywheelError::ZeroPreEditStateRoot); }
        if record.attested_state_root == [0u8; 32] { return Err(FlywheelError::ZeroAttestedStateRoot); }
        if record.pre_edit_state_root == record.attested_state_root {
            return Err(FlywheelError::UnchangedStateRejected);
        }
        if record.etalon_4view_hash == [0u8; 32] { return Err(FlywheelError::ZeroEtalon4ViewHash); }
        if record.contributor_credential_commitment == [0u8; 32] { return Err(FlywheelError::ZeroContributorCommitment); }
        if self.records.iter().any(|r| r.prompt_digest == record.prompt_digest && r.attested_state_root == record.attested_state_root) {
            return Err(FlywheelError::DuplicateRefinement);
        }
        if self.records.iter().any(|r| {
            r.pre_edit_state_root == record.pre_edit_state_root
                && r.attested_state_root == record.attested_state_root
                && r.etalon_4view_hash == record.etalon_4view_hash
        }) {
            return Err(FlywheelError::DuplicateStateDiff);
        }
        let idx = self.records.len();
        self.records.push(record);
        Ok(idx)
    }

    pub fn credit_reuse(&mut self, idx: usize) -> Result<u64, FlywheelError> {
        let rec = self.records.get_mut(idx).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))?;
        rec.reuse_count = rec.reuse_count.saturating_add(1);
        Ok(rec.epistemic_credit_bps())
    }

    pub fn epistemic_labor_score(&self, contributor: &[u8; 32]) -> u64 {
        self.records
            .iter()
            .filter(|rec| &rec.contributor_credential_commitment == contributor)
            .fold(0u64, |acc, rec| acc.saturating_add(rec.epistemic_credit_bps()))
    }

    pub fn queue_overnight_reprojection(&self, target_hosts: &[TargetHostKind]) -> Vec<ReprojectionJob> {
        if self.records.is_empty() || target_hosts.is_empty() { return Vec::new(); }
        let tuples: Vec<[u8; 48]> = self.records.iter().map(|r| r.encode_nquin_48()).collect();
        let total_weight = self.records.iter().fold(0u64, |acc, r| acc.saturating_add(r.epistemic_credit_bps()));
        let canonical_batch_digest = compute_batch_digest(&tuples);
        let (mut seen_mask, mut jobs) = (0u8, Vec::new());
        for &host in target_hosts {
            let bit = 1u8 << (host as u8);
            if (seen_mask & bit) != 0 { continue; }
            seen_mask |= bit;
            jobs.push(ReprojectionJob {
                job_digest: derive_job_digest(&canonical_batch_digest, host, total_weight),
                target_host: host,
                host_tag: host.host_tag().to_owned(),
                canonical_batch_digest,
                nquin_48_tuples: tuples.clone(),
                total_epistemic_weight_bps: total_weight,
                incremental_only: true,
                preserves_canonical_tuples: true,
            });
        }
        jobs
    }
}

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn fold_digest_u64(digest: &[u8; 32], domain: u64) -> u64 {
    let mut acc = splitmix64(domain);
    for chunk in digest.chunks_exact(8) {
        let mut lane = [0u8; 8];
        lane.copy_from_slice(chunk);
        acc = splitmix64(acc ^ u64::from_le_bytes(lane));
    }
    acc
}

fn compute_batch_digest(tuples: &[[u8; 48]]) -> [u8; 32] {
    let mut s = [0x5036_3442_4154_4348u64, 0x4E51_5549_4E34_3801u64, tuples.len() as u64, 0x4341_4E4F_4E49_4302u64];
    for tuple in tuples {
        for (i, chunk) in tuple.chunks_exact(8).enumerate() {
            let mut lane = [0u8; 8];
            lane.copy_from_slice(chunk);
            s[i % 4] = splitmix64(s[i % 4] ^ u64::from_le_bytes(lane));
            s[(i + 1) % 4] = s[(i + 1) % 4].wrapping_add(s[i % 4].rotate_left(17));
        }
    }
    let mut out = [0u8; 32];
    for (i, w) in s.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&splitmix64(*w).to_le_bytes());
    }
    out
}

fn derive_job_digest(batch_digest: &[u8; 32], host: TargetHostKind, weight: u64) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, chunk) in batch_digest.chunks_exact(8).enumerate() {
        let mut lane = [0u8; 8];
        lane.copy_from_slice(chunk);
        let word = splitmix64(u64::from_le_bytes(lane) ^ (((host as u8) as u64) << 56) ^ weight ^ (i as u64));
        out[i * 8..(i + 1) * 8].copy_from_slice(&word.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_record(maturity: MaturityLevel) -> AttestedRefinementRecord {
        AttestedRefinementRecord {
            prompt_digest: [0x11; 32],
            pre_edit_state_root: [0x22; 32],
            attested_state_root: [0x33; 32],
            etalon_4view_hash: [0x44; 32],
            contributor_credential_commitment: [0x55; 32],
            maturity,
            reuse_count: 0,
            verification_weight_bps: 8_000,
            attested_epoch_secs: 1_766_740_000,
        }
    }

    #[test]
    fn valid_human_attested_nquin_48_and_cbor_roundtrip() {
        let mut flywheel = P64AttestationFlywheel::new();
        let rec = sample_record(MaturityLevel::HumanAttested);
        assert_eq!(flywheel.record_refinement(rec.clone()), Ok(0));
        let nquin_a = rec.encode_nquin_48();
        assert_eq!(nquin_a, flywheel.records()[0].encode_nquin_48());
        assert_eq!(&nquin_a[8..16], &NQUIN_PREDICATE_ATTESTED_REFINEMENT.to_le_bytes());
        assert_eq!(&nquin_a[32..40], &rec.attested_epoch_secs.to_le_bytes());
        let cbor = rec.encode_cbor().expect("cbor encode");
        assert_eq!(AttestedRefinementRecord::decode_cbor(&cbor).expect("cbor decode"), rec);
    }

    #[test]
    fn rejects_draft_scaffold_and_computed_verified() {
        let mut flywheel = P64AttestationFlywheel::new();
        assert_eq!(flywheel.record_refinement(sample_record(MaturityLevel::DraftScaffold)), Err(FlywheelError::NotHumanAttested(MaturityLevel::DraftScaffold)));
        assert_eq!(flywheel.record_refinement(sample_record(MaturityLevel::ComputedVerified)), Err(FlywheelError::NotHumanAttested(MaturityLevel::ComputedVerified)));
        assert!(flywheel.records().is_empty());
    }

    #[test]
    fn rejects_unchanged_state_and_zero_commitments() {
        let mut flywheel = P64AttestationFlywheel::new();
        let mut unchanged = sample_record(MaturityLevel::HumanAttested);
        unchanged.attested_state_root = unchanged.pre_edit_state_root;
        assert_eq!(flywheel.record_refinement(unchanged), Err(FlywheelError::UnchangedStateRejected));
        let mut zero_prompt = sample_record(MaturityLevel::HumanAttested);
        zero_prompt.prompt_digest = [0u8; 32];
        assert_eq!(flywheel.record_refinement(zero_prompt), Err(FlywheelError::ZeroPromptDigest));
        let mut zero_pre = sample_record(MaturityLevel::HumanAttested);
        zero_pre.pre_edit_state_root = [0u8; 32];
        assert_eq!(flywheel.record_refinement(zero_pre), Err(FlywheelError::ZeroPreEditStateRoot));
        let mut zero_post = sample_record(MaturityLevel::HumanAttested);
        zero_post.attested_state_root = [0u8; 32];
        assert_eq!(flywheel.record_refinement(zero_post), Err(FlywheelError::ZeroAttestedStateRoot));
        let mut zero_etalon = sample_record(MaturityLevel::HumanAttested);
        zero_etalon.etalon_4view_hash = [0u8; 32];
        assert_eq!(flywheel.record_refinement(zero_etalon), Err(FlywheelError::ZeroEtalon4ViewHash));
        let mut zero_contrib = sample_record(MaturityLevel::HumanAttested);
        zero_contrib.contributor_credential_commitment = [0u8; 32];
        assert_eq!(flywheel.record_refinement(zero_contrib), Err(FlywheelError::ZeroContributorCommitment));
    }

    #[test]
    fn rejects_weight_above_cap_and_nonzero_initial_reuse() {
        let mut flywheel = P64AttestationFlywheel::new();
        let mut overweight = sample_record(MaturityLevel::HumanAttested);
        overweight.verification_weight_bps = 10_001;
        assert_eq!(flywheel.record_refinement(overweight), Err(FlywheelError::VerificationWeightOutOfRange(10_001)));
        let mut pre_reused = sample_record(MaturityLevel::HumanAttested);
        pre_reused.reuse_count = 1;
        assert_eq!(flywheel.record_refinement(pre_reused), Err(FlywheelError::NonZeroInitialReuseCount(1)));
        let mut exact_cap = sample_record(MaturityLevel::HumanAttested);
        exact_cap.verification_weight_bps = 10_000;
        assert_eq!(flywheel.record_refinement(exact_cap), Ok(0));
    }

    #[test]
    fn rejects_duplicate_prompt_and_attested_state() {
        let mut flywheel = P64AttestationFlywheel::new();
        let rec = sample_record(MaturityLevel::HumanAttested);
        assert_eq!(flywheel.record_refinement(rec.clone()), Ok(0));
        assert_eq!(flywheel.record_refinement(rec.clone()), Err(FlywheelError::DuplicateRefinement));
        let mut same_diff = rec.clone();
        same_diff.prompt_digest = [0x99; 32];
        assert_eq!(flywheel.record_refinement(same_diff), Err(FlywheelError::DuplicateStateDiff));
        let mut distinct_diff = rec;
        distinct_diff.prompt_digest = [0x99; 32];
        distinct_diff.etalon_4view_hash = [0x88; 32];
        assert_eq!(flywheel.record_refinement(distinct_diff), Ok(1));
    }

    #[test]
    fn reuse_credit_scales_with_integer_bps() {
        let mut flywheel = P64AttestationFlywheel::new();
        let rec = sample_record(MaturityLevel::HumanAttested);
        let contrib = rec.contributor_credential_commitment;
        let idx = flywheel.record_refinement(rec).unwrap();
        assert_eq!(flywheel.epistemic_labor_score(&contrib), 8_000);
        assert_eq!(flywheel.credit_reuse(idx), Ok(10_000));
        assert_eq!(flywheel.credit_reuse(idx), Ok(12_000));
        assert_eq!(flywheel.epistemic_labor_score(&contrib), 12_000);
    }

    #[test]
    fn zero_raw_prompt_fields_in_cbor_schema() {
        let rec = sample_record(MaturityLevel::HumanAttested);
        let cbor = rec.encode_cbor().unwrap();
        let val: ciborium::value::Value = ciborium::de::from_reader(&cbor[..]).unwrap();
        let entries = val.as_map().expect("CBOR map");
        assert_eq!(entries.len(), 9);
        for (k, _) in entries {
            let key = k.as_text().expect("text key");
            assert!(!key.contains("raw_prompt") && !key.contains("prompt_text"));
        }
    }

    #[test]
    fn multi_host_overnight_reprojection_preserves_canonical_tuples() {
        let mut flywheel = P64AttestationFlywheel::new();
        let rec = sample_record(MaturityLevel::HumanAttested);
        let expected_tuple = rec.encode_nquin_48();
        flywheel.record_refinement(rec.clone()).unwrap();
        let hosts = [
            TargetHostKind::Qwen4HybridGdnMoe,
            TargetHostKind::Gemma4UnifiedMoe,
            TargetHostKind::QualiaMicroP64,
            TargetHostKind::Gemma4UnifiedMoe,
        ];
        let jobs = flywheel.queue_overnight_reprojection(&hosts);
        assert_eq!(jobs.len(), 3);
        assert_eq!(jobs[0].target_host, TargetHostKind::Qwen4HybridGdnMoe);
        assert_eq!(jobs[1].target_host, TargetHostKind::Gemma4UnifiedMoe);
        assert_eq!(jobs[2].target_host, TargetHostKind::QualiaMicroP64);
        for job in &jobs {
            assert!(job.incremental_only && job.preserves_canonical_tuples);
            assert_eq!(job.nquin_48_tuples, vec![expected_tuple]);
            assert_eq!(job.canonical_batch_digest, jobs[0].canonical_batch_digest);
        }
        assert_ne!(jobs[0].job_digest, jobs[1].job_digest);
        assert_ne!(jobs[1].job_digest, jobs[2].job_digest);
        assert_eq!(flywheel.records(), &[rec]);
    }
}
