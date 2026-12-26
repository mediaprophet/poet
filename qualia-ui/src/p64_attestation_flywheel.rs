// Copyright (c) 2026 Timothy Charles Holborn. Licensed under CC BY-NC-ND 4.0 during active development, transitioning to finite-recoupment commercial licensing (https://github.com/mediaprophet/license — free for natural persons; preserving moral and material interests under UDHR Art. 27(2) and ICESCR Art. 15(1)(c)).

//! P64-WP-8b: Closed-loop `env:HumanAttested` continual-learning flywheel with pinned FIPS 204
//! `ML-DSA-65` signature verification, `HostFamilyArch`-aligned discriminants (`1..=4`), `BLAKE3`
//! digests, 48-byte `NQuin` layout, basis-point accounting, and deduplicated reprojection queues.
#![forbid(unsafe_code)]

mod crypto;

use ml_dsa::{EncodedSignature, ExpandedSigningKey, MlDsa65, Signature, VerifyingKey};
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeSet;

pub use crypto::{
    blake3_hash_32, ct_eq_32, decode_mldsa65_vk, encode_mldsa65_vk, is_issuer_pinned,
    issuer_pk_digest_of, q_hash, reuse_signing_digest, FlywheelError, P64AttestationFlywheelWire,
    WireAttestedEntry,
};
use crypto::{
    blake3_u64_tagged, compute_batch_digest, derive_job_digest, serde_mldsa65_sig,
    serde_nquin48_vec, validate_record_invariants, validate_record_structure_with_reuse,
};

pub const BPS_DENOMINATOR: u64 = 10_000;
pub const REUSE_BONUS_BPS: u64 = 2_500;
pub const MAX_REUSE_COUNT: u32 = u16::MAX as u32;
pub const ML_DSA_65_PK_LEN: usize = 1_952;
pub const ML_DSA_65_SIG_LEN: usize = 3_309;
pub const MAX_TARGET_HOST_DISCRIMINANT_EXCLUSIVE: u8 = 5;

pub const P64_FLYWHEEL_MLDSA_CTX: &[u8] = b"poet/p64-attestation-flywheel/refinement/v1";
pub const P64_FLYWHEEL_REUSE_MLDSA_CTX: &[u8] = b"poet/p64-attestation-flywheel/reuse/v1";
pub const NQUIN_PREDICATE_ATTESTED_REFINEMENT_IRI: &str = "https://ns.webcivics.net/qualia/poet#attestedRefinement";

const REFINEMENT_DIGEST_DOMAIN: &[u8] = b"poet/p64-attestation-flywheel/record-digest/v1\0";
const NQUIN_SUBJECT_DOMAIN: &[u8] = b"poet/p64-nquin/subject/v1\0";
const NQUIN_OBJECT_DOMAIN: &[u8] = b"poet/p64-nquin/object/v1\0";
const NQUIN_CONTEXT_DOMAIN: &[u8] = b"poet/p64-nquin/context/v1\0";

/// `flags_and_tier` bits `[0..15]` matching `qualia_vault::NQuin`.
pub const NQUIN_FLAG_SHACL_VALID: u16 = 0x0001;
pub const NQUIN_FLAG_MLDSA65_VERIFIED: u16 = 0x0002;
pub const NQUIN_FLAG_HOST_AGNOSTIC_DIGEST: u16 = 0x0080;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MaturityLevel {
    DraftScaffold = 0,
    ComputedVerified = 1,
    HumanAttested = 2,
}

impl MaturityLevel {
    /// Returns the Anvil trust tier encoded in `NQuin.flags_and_tier` bits `[16..31]`.
    #[inline]
    pub const fn anvil_trust_tier(self) -> u16 { (self as u16) + 1 }
}

/// Target host family matching `qualia_p64_runtime::HostFamilyArch` wire discriminants (`1..=4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TargetHostKind {
    Qwen4HybridGdnMoe = 1,
    Gemma4UnifiedMoe = 2,
    Qwen35CompactVlm = 3,
    QualiaMicroP64 = 4,
}

impl TargetHostKind {
    pub const fn from_u8(v: u8) -> Result<Self, FlywheelError> {
        match v {
            1 => Ok(Self::Qwen4HybridGdnMoe),
            2 => Ok(Self::Gemma4UnifiedMoe),
            3 => Ok(Self::Qwen35CompactVlm),
            4 => Ok(Self::QualiaMicroP64),
            _ => Err(FlywheelError::InvalidTargetHost(v)),
        }
    }

    pub const fn as_u8(self) -> u8 { self as u8 }

    pub const fn host_tag(self) -> &'static str {
        match self {
            Self::Qwen4HybridGdnMoe => "qwen4-hybrid-gdn-moe",
            Self::Gemma4UnifiedMoe => "gemma4-unified-moe",
            Self::Qwen35CompactVlm => "qwen35-compact-vlm",
            Self::QualiaMicroP64 => "qualia-micro-p64",
        }
    }
}

/// 48-byte aligned record layout matching `qualia_vault::NQuin` byte-for-byte.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct FlywheelNQuin48 {
    pub subject_id: u64,
    pub predicate_id: u64,
    pub object_id: u64,
    pub graph_context_id: u64,
    pub temporal_epoch: u64,
    pub flags_and_tier: u64,
}

impl FlywheelNQuin48 {
    pub fn to_le_bytes(self) -> [u8; 48] {
        let mut out = [0u8; 48];
        out[0..8].copy_from_slice(&self.subject_id.to_le_bytes());
        out[8..16].copy_from_slice(&self.predicate_id.to_le_bytes());
        out[16..24].copy_from_slice(&self.object_id.to_le_bytes());
        out[24..32].copy_from_slice(&self.graph_context_id.to_le_bytes());
        out[32..40].copy_from_slice(&self.temporal_epoch.to_le_bytes());
        out[40..48].copy_from_slice(&self.flags_and_tier.to_le_bytes());
        out
    }

    #[inline] pub const fn flags(self) -> u16 { (self.flags_and_tier & 0xFFFF) as u16 }
    #[inline] pub const fn anvil_trust_tier(self) -> u16 { ((self.flags_and_tier >> 16) & 0xFFFF) as u16 }
    #[inline] pub const fn weight_bps_tag(self) -> u16 { ((self.flags_and_tier >> 32) & 0xFFFF) as u16 }
    #[inline] pub const fn reuse_count_tag(self) -> u16 { ((self.flags_and_tier >> 48) & 0xFFFF) as u16 }
}

const _: () = {
    assert!(core::mem::size_of::<FlywheelNQuin48>() == 48 && core::mem::align_of::<FlywheelNQuin48>() == 16);
    assert!(core::mem::offset_of!(FlywheelNQuin48, subject_id) == 0 && core::mem::offset_of!(FlywheelNQuin48, predicate_id) == 8);
    assert!(core::mem::offset_of!(FlywheelNQuin48, object_id) == 16 && core::mem::offset_of!(FlywheelNQuin48, graph_context_id) == 24);
    assert!(core::mem::offset_of!(FlywheelNQuin48, temporal_epoch) == 32 && core::mem::offset_of!(FlywheelNQuin48, flags_and_tier) == 40);
};

/// Host-agnostic digest record; raw user prompt strings are never stored.
/// `reuse_count` is post-ingest ledger state enforced to `0` at ingest and excluded from `signing_digest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttestedRefinementRecord {
    pub prompt_digest: [u8; 32],
    pub pre_edit_state_root: [u8; 32],
    pub attested_state_root: [u8; 32],
    pub etalon_4view_hash: [u8; 32],
    pub contributor_credential_commitment: [u8; 32],
    pub issuer_pk_digest: [u8; 32],
    pub maturity: MaturityLevel,
    pub reuse_count: u32,
    pub verification_weight_bps: u32,
    pub attested_epoch_secs: u64,
    #[serde(with = "serde_mldsa65_sig")]
    pub mldsa_sig: [u8; ML_DSA_65_SIG_LEN],
}

impl AttestedRefinementRecord {
    pub fn signing_digest(&self) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(REFINEMENT_DIGEST_DOMAIN);
        h.update(&self.prompt_digest);
        h.update(&self.pre_edit_state_root);
        h.update(&self.attested_state_root);
        h.update(&self.etalon_4view_hash);
        h.update(&self.contributor_credential_commitment);
        h.update(&self.issuer_pk_digest);
        h.update(&[self.maturity as u8]);
        h.update(&self.verification_weight_bps.to_le_bytes());
        h.update(&self.attested_epoch_secs.to_le_bytes());
        *h.finalize().as_bytes()
    }

    pub fn sign_with_mldsa65(&mut self, sk: &ExpandedSigningKey<MlDsa65>) -> Result<(), FlywheelError> {
        let vk = sk.verifying_key();
        self.issuer_pk_digest = issuer_pk_digest_of(&vk);
        let sig = sk
            .sign_deterministic(&self.signing_digest(), P64_FLYWHEEL_MLDSA_CTX)
            .map_err(|_| FlywheelError::SigningFailed)?;
        self.mldsa_sig.copy_from_slice(sig.encode().as_slice());
        Ok(())
    }

    /// Verifies `issuer_pk_digest` matches `issuer_vk` and verifies the FIPS 204 `ML-DSA-65` signature.
    pub fn verify_signature(&self, issuer_vk: &VerifyingKey<MlDsa65>) -> Result<(), FlywheelError> {
        if self.issuer_pk_digest == [0u8; 32] { return Err(FlywheelError::ZeroIssuerPkDigest); }
        if !ct_eq_32(&issuer_pk_digest_of(issuer_vk), &self.issuer_pk_digest) {
            return Err(FlywheelError::IssuerKeyMismatch);
        }
        let enc_sig = EncodedSignature::<MlDsa65>::try_from(self.mldsa_sig.as_slice())
            .map_err(|_| FlywheelError::InvalidSignature)?;
        let sig = Signature::<MlDsa65>::decode(&enc_sig).ok_or(FlywheelError::InvalidSignature)?;
        if !issuer_vk.verify_with_context(&self.signing_digest(), P64_FLYWHEEL_MLDSA_CTX, &sig) {
            return Err(FlywheelError::InvalidSignature);
        }
        Ok(())
    }

    /// Verifies pinned contributor key identity and FIPS 204 `ML-DSA-65` signature (fails closed).
    pub fn verify_pinned(
        &self,
        issuer_vk: &VerifyingKey<MlDsa65>,
        pinned_issuers: &[[u8; 32]],
    ) -> Result<(), FlywheelError> {
        self.verify_signature(issuer_vk)?;
        if !is_issuer_pinned(&self.issuer_pk_digest, pinned_issuers) {
            return Err(FlywheelError::UntrustedIssuer);
        }
        Ok(())
    }

    fn build_nquin_struct(&self, flags: u16) -> FlywheelNQuin48 {
        let subject_id = blake3_u64_tagged(NQUIN_SUBJECT_DOMAIN, &[&self.attested_state_root]);
        let predicate_id = q_hash(NQUIN_PREDICATE_ATTESTED_REFINEMENT_IRI);
        let object_id = blake3_u64_tagged(NQUIN_OBJECT_DOMAIN, &[&self.prompt_digest]);
        let graph_context_id = blake3_u64_tagged(
            NQUIN_CONTEXT_DOMAIN,
            &[
                &self.etalon_4view_hash,
                &self.contributor_credential_commitment,
                &self.pre_edit_state_root,
                &self.issuer_pk_digest,
            ],
        );
        let tier = (self.maturity.anvil_trust_tier() as u64) << 16;
        let weight_tag = (self.verification_weight_bps.min(BPS_DENOMINATOR as u32) as u64) << 32;
        let reuse_tag = (self.reuse_count.min(MAX_REUSE_COUNT) as u64) << 48;
        FlywheelNQuin48 {
            subject_id, predicate_id, object_id, graph_context_id,
            temporal_epoch: self.attested_epoch_secs,
            flags_and_tier: (flags as u64) | tier | weight_tag | reuse_tag,
        }
    }

    /// Unverified projection: sets `NQUIN_FLAG_HOST_AGNOSTIC_DIGEST` only (never verification flags).
    pub fn encode_nquin_struct(&self) -> FlywheelNQuin48 {
        self.build_nquin_struct(NQUIN_FLAG_HOST_AGNOSTIC_DIGEST)
    }

    /// Verified projection: validates invariants, pinned issuer digest, and `ML-DSA-65` signature
    /// before setting `NQUIN_FLAG_SHACL_VALID | NQUIN_FLAG_MLDSA65_VERIFIED`.
    pub fn to_verified_nquin48(
        &self,
        issuer_vk: &VerifyingKey<MlDsa65>,
        trusted_pins: &[[u8; 32]],
    ) -> Result<FlywheelNQuin48, FlywheelError> {
        validate_record_invariants(self, true)?;
        self.verify_pinned(issuer_vk, trusted_pins)?;
        Ok(self.build_nquin_struct(
            NQUIN_FLAG_SHACL_VALID | NQUIN_FLAG_MLDSA65_VERIFIED | NQUIN_FLAG_HOST_AGNOSTIC_DIGEST,
        ))
    }

    pub fn encode_nquin_48(&self) -> [u8; 48] { self.encode_nquin_struct().to_le_bytes() }
    pub fn encode_nquin_48_verified(&self, issuer_vk: &VerifyingKey<MlDsa65>, trusted_pins: &[[u8; 32]]) -> Result<[u8; 48], FlywheelError> {
        self.to_verified_nquin48(issuer_vk, trusted_pins).map(|n| n.to_le_bytes())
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

#[derive(Debug, Clone, Default)]
pub struct P64AttestationFlywheel {
    records: Vec<AttestedRefinementRecord>,
    issuer_pks: Vec<[u8; ML_DSA_65_PK_LEN]>,
    verified: Vec<bool>,
    seen_reuse_proofs: BTreeSet<[u8; 32]>,
}

impl Serialize for P64AttestationFlywheel {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let wire = self.to_wire().map_err(serde::ser::Error::custom)?;
        wire.serialize(s)
    }
}

impl<'de> Deserialize<'de> for P64AttestationFlywheel {
    /// Validates every entry's structure, deduplication, and `ML-DSA-65` signature over
    /// `issuer_pk_bytes`. Records remain unpinned (`verified = false`) until validated via
    /// [`P64AttestationFlywheel::from_wire_verified`] or [`P64AttestationFlywheel::verify_trusted_pins`].
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let wire = P64AttestationFlywheelWire::deserialize(d)?;
        Self::from_wire_sig_checked(wire).map_err(de::Error::custom)
    }
}

impl P64AttestationFlywheel {
    pub fn new() -> Self { Self::default() }
    pub fn records(&self) -> &[AttestedRefinementRecord] { &self.records }
    pub fn is_record_verified(&self, idx: usize) -> bool { self.verified.get(idx).copied().unwrap_or(false) }

    pub fn to_wire(&self) -> Result<P64AttestationFlywheelWire, FlywheelError> {
        if self.records.len() != self.issuer_pks.len() || self.records.len() != self.verified.len() {
            return Err(FlywheelError::InternalStateMismatch);
        }
        let entries = self.records.iter().zip(self.issuer_pks.iter()).map(|(r, pk)| WireAttestedEntry {
            record: r.clone(), issuer_pk_bytes: *pk,
        }).collect();
        // BTreeSet iteration guarantees sorted, deduplicated proof digests on the wire.
        Ok(P64AttestationFlywheelWire { entries, seen_reuse_proofs: self.seen_reuse_proofs.iter().copied().collect() })
    }

    fn load_wire(wire: P64AttestationFlywheelWire, trusted_pins: Option<&[[u8; 32]]>) -> Result<Self, FlywheelError> {
        let (mut fw, mut total_reuse) = (Self::new(), 0u64);
        for entry in wire.entries {
            let vk = decode_mldsa65_vk(&entry.issuer_pk_bytes)?;
            validate_record_structure_with_reuse(&fw.records, &entry.record, true)?;
            match trusted_pins {
                Some(pins) => entry.record.verify_pinned(&vk, pins)?,
                None => entry.record.verify_signature(&vk)?,
            }
            total_reuse = total_reuse.checked_add(entry.record.reuse_count as u64).ok_or(FlywheelError::ReuseCountOverflow)?;
            fw.records.push(entry.record);
            fw.issuer_pks.push(entry.issuer_pk_bytes);
            fw.verified.push(trusted_pins.is_some());
        }
        for proof in wire.seen_reuse_proofs {
            if ct_eq_32(&proof, &[0u8; 32]) { return Err(FlywheelError::ZeroReuseProofDigest); }
            if !fw.seen_reuse_proofs.insert(proof) { return Err(FlywheelError::DuplicateReuseProof); }
        }
        if total_reuse > fw.seen_reuse_proofs.len() as u64 { return Err(FlywheelError::InternalStateMismatch); }
        Ok(fw)
    }

    fn from_wire_sig_checked(wire: P64AttestationFlywheelWire) -> Result<Self, FlywheelError> { Self::load_wire(wire, None) }

    /// Validates structure (allowing post-ingest `reuse_count <= MAX_REUSE_COUNT`), deduplication,
    /// replay-proof ledger integrity, `ML-DSA-65` signature, and pinned issuer membership.
    pub fn from_wire_verified(wire: P64AttestationFlywheelWire, trusted_issuer_digests: &[[u8; 32]]) -> Result<Self, FlywheelError> {
        Self::load_wire(wire, Some(trusted_issuer_digests))
    }

    /// Pin-verifies all stored records atomically against `trusted_issuer_digests`.
    pub fn verify_trusted_pins(&mut self, trusted_issuer_digests: &[[u8; 32]]) -> Result<(), FlywheelError> {
        if self.records.len() != self.issuer_pks.len() || self.records.len() != self.verified.len() {
            return Err(FlywheelError::InternalStateMismatch);
        }
        for (rec, pk) in self.records.iter().zip(self.issuer_pks.iter()) {
            let vk = decode_mldsa65_vk(pk)?;
            validate_record_invariants(rec, true)?;
            rec.verify_pinned(&vk, trusted_issuer_digests)?;
        }
        self.verified.fill(true);
        Ok(())
    }

    pub fn record_refinement(
        &mut self,
        record: AttestedRefinementRecord,
        issuer_vk: &VerifyingKey<MlDsa65>,
        pinned_issuers: &[[u8; 32]],
    ) -> Result<usize, FlywheelError> {
        validate_record_structure_with_reuse(&self.records, &record, false)?;
        record.verify_pinned(issuer_vk, pinned_issuers)?;
        let idx = self.records.len();
        self.records.push(record);
        self.issuer_pks.push(encode_mldsa65_vk(issuer_vk));
        self.verified.push(true);
        Ok(idx)
    }

    pub fn record_refinement_with_pk_bytes(
        &mut self,
        record: AttestedRefinementRecord,
        issuer_pk_bytes: &[u8; ML_DSA_65_PK_LEN],
        pinned_issuers: &[[u8; 32]],
    ) -> Result<usize, FlywheelError> {
        let vk = decode_mldsa65_vk(issuer_pk_bytes)?;
        self.record_refinement(record, &vk, pinned_issuers)
    }

    /// Credits one verified reuse backed by a non-zero, non-replayed attestation proof digest.
    /// Production reuse credit should bind an issuer-signed `ML-DSA-65` attestation via [`Self::credit_reuse_signed`].
    pub fn credit_reuse_with_proof(&mut self, idx: usize, attestation_proof_digest: &[u8; 32]) -> Result<u64, FlywheelError> {
        if !*self.verified.get(idx).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))? { return Err(FlywheelError::UnverifiedRecord); }
        if ct_eq_32(attestation_proof_digest, &[0u8; 32]) { return Err(FlywheelError::ZeroReuseProofDigest); }
        let rec = self.records.get_mut(idx).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))?;
        let next = rec.reuse_count.checked_add(1).ok_or(FlywheelError::ReuseCountOverflow)?;
        if next > MAX_REUSE_COUNT { return Err(FlywheelError::ReuseCountOverflow); }
        if !self.seen_reuse_proofs.insert(*attestation_proof_digest) { return Err(FlywheelError::DuplicateReuseProof); }
        rec.reuse_count = next;
        Ok(rec.epistemic_credit_bps())
    }

    /// Credits one verified reuse backed by a unique proof digest and a pinned `ML-DSA-65`
    /// signature over [`reuse_signing_digest`] under [`P64_FLYWHEEL_REUSE_MLDSA_CTX`].
    pub fn credit_reuse_signed(
        &mut self, idx: usize, attestation_proof_digest: &[u8; 32],
        issuer_vk: &VerifyingKey<MlDsa65>, pinned_issuers: &[[u8; 32]], reuse_sig: &[u8; ML_DSA_65_SIG_LEN],
    ) -> Result<u64, FlywheelError> {
        if !*self.verified.get(idx).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))? { return Err(FlywheelError::UnverifiedRecord); }
        if ct_eq_32(attestation_proof_digest, &[0u8; 32]) { return Err(FlywheelError::ZeroReuseProofDigest); }
        if !is_issuer_pinned(&issuer_pk_digest_of(issuer_vk), pinned_issuers) { return Err(FlywheelError::UntrustedIssuer); }
        let rec_dig = self.records.get(idx).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))?.signing_digest();
        let msg = reuse_signing_digest(&rec_dig, attestation_proof_digest);
        let enc = EncodedSignature::<MlDsa65>::try_from(reuse_sig.as_slice()).map_err(|_| FlywheelError::InvalidSignature)?;
        let sig = Signature::<MlDsa65>::decode(&enc).ok_or(FlywheelError::InvalidSignature)?;
        if !issuer_vk.verify_with_context(&msg, P64_FLYWHEEL_REUSE_MLDSA_CTX, &sig) { return Err(FlywheelError::InvalidSignature); }
        self.credit_reuse_with_proof(idx, attestation_proof_digest)
    }

    #[cfg(test)]
    pub fn credit_reuse(&mut self, idx: usize) -> Result<u64, FlywheelError> {
        let (sig_dig, count) = self.records.get(idx).map(|r| (r.signing_digest(), r.reuse_count)).ok_or(FlywheelError::RecordIndexOutOfBounds(idx))?;
        let mut h = blake3::Hasher::new();
        h.update(b"poet/p64-flywheel/test-reuse-proof/v1\0"); h.update(&sig_dig); h.update(&count.to_le_bytes());
        self.credit_reuse_with_proof(idx, h.finalize().as_bytes())
    }

    pub fn epistemic_labor_score(&self, contributor: &[u8; 32]) -> u64 {
        self.records
            .iter()
            .zip(self.verified.iter())
            .filter(|(rec, ok)| **ok && ct_eq_32(&rec.contributor_credential_commitment, contributor))
            .fold(0u64, |acc, (rec, _)| acc.saturating_add(rec.epistemic_credit_bps()))
    }

    /// Builds deduplicated overnight incremental `.p64` jobs per valid target host (`disc in 1..=4`),
    /// enforcing pinned `ML-DSA-65` verification for every record before emission.
    pub fn queue_overnight_reprojection(
        &self,
        target_hosts: &[TargetHostKind],
        trusted_issuer_digests: &[[u8; 32]],
    ) -> Result<Vec<ReprojectionJob>, FlywheelError> {
        if self.records.len() != self.issuer_pks.len() || self.records.len() != self.verified.len() {
            return Err(FlywheelError::InternalStateMismatch);
        }
        if self.records.is_empty() || target_hosts.is_empty() { return Ok(Vec::new()); }
        let (mut seen_ref, mut seen_diff, mut seen_tuple) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
        let (mut tuples, mut total_weight) = (Vec::with_capacity(self.records.len()), 0u64);
        for ((rec, pk), &is_verified) in self.records.iter().zip(self.issuer_pks.iter()).zip(self.verified.iter()) {
            if !is_verified { return Err(FlywheelError::UnverifiedRecord); }
            let vk = decode_mldsa65_vk(pk)?;
            let tuple = rec.to_verified_nquin48(&vk, trusted_issuer_digests)?.to_le_bytes();
            let ref_key = (rec.prompt_digest, rec.attested_state_root);
            let diff_key = (rec.pre_edit_state_root, rec.attested_state_root, rec.etalon_4view_hash);
            if !seen_ref.insert(ref_key) || !seen_diff.insert(diff_key) || !seen_tuple.insert(tuple) {
                continue;
            }
            total_weight = total_weight.saturating_add(rec.epistemic_credit_bps());
            tuples.push(tuple);
        }
        if tuples.is_empty() { return Ok(Vec::new()); }
        let canonical_batch_digest = compute_batch_digest(&tuples);
        let (mut seen_mask, mut jobs) = (0u8, Vec::new());
        for &host in target_hosts {
            let disc = host.as_u8();
            if disc == 0 || disc >= MAX_TARGET_HOST_DISCRIMINANT_EXCLUSIVE {
                return Err(FlywheelError::InvalidTargetHost(disc));
            }
            let validated_host = TargetHostKind::from_u8(disc)?;
            let bit = 1u8 << disc;
            if (seen_mask & bit) != 0 { continue; }
            seen_mask |= bit;
            jobs.push(ReprojectionJob {
                job_digest: derive_job_digest(&canonical_batch_digest, validated_host, total_weight),
                target_host: validated_host,
                host_tag: validated_host.host_tag().to_owned(),
                canonical_batch_digest,
                nquin_48_tuples: tuples.clone(),
                total_epistemic_weight_bps: total_weight,
                incremental_only: true,
                preserves_canonical_tuples: true,
            });
        }
        Ok(jobs)
    }
}

#[cfg(test)]
mod tests;
