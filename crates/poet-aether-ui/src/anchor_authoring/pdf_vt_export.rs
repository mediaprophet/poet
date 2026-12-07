//! ISO 16612-2 (`PDF/VT-1`) Variable Data Print Builder (`PdfVtBatchBuilder`).
//!
//! Composites a cached `MasterGraphicXObject` (PDF Form XObject) with lightweight
//! per-item 256-slot Profile B orthogonal basis delta tiles (`DeltaTile256`),
//! enforcing `ArchivalGrade` `.m64` pigment pinning (`CarbonK` and
//! `PhthalocyanineCyan`) and emitting deterministic PDF/VT byte streams with
//! round-trip tile recovery verification.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.
//! License: CC BY-NC-ND 4.0.

use crate::qap_container_v1::{compute_entry_digest32, hex_encode};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

/// Number of Profile B codeword / orthogonal basis slots per delta tile (`16 x 16`).
pub const DELTA_TILE_SLOTS: usize = 256;
/// Orthogonal Hadamard block dimension (`16 x 16` blocks across 256 slots).
pub const HADAMARD_BLOCK_SIZE: usize = 16;
/// Number of orthogonal 16-slot blocks per `DeltaTile256`.
pub const HADAMARD_BLOCK_COUNT: usize = DELTA_TILE_SLOTS / HADAMARD_BLOCK_SIZE;
/// Minimum required lightfastness rating (years) for `ArchivalGrade` `.m64` pinning.
pub const ARCHIVAL_MIN_LIGHTFASTNESS_YEARS: u16 = 100;
/// Minimum required substrate pH for acid-free archival paper.
pub const ARCHIVAL_MIN_PH: f32 = 7.0;

/// Errors returned during ISO 16612-2 PDF/VT authoring or verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfVtError {
    InvalidArchivalProfile(String),
    InvalidBasisAmplitude(i8),
    InvalidShardId(u16),
    EmptyBatch,
    InvalidBitValue { index: usize, value: u8 },
    VerificationFailed(String),
}

impl std::fmt::Display for PdfVtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidArchivalProfile(msg) => write!(f, "invalid archival profile: {msg}"),
            Self::InvalidBasisAmplitude(amp) => {
                write!(f, "basis amplitude {amp} must be in 1..=7 to stay within i8 Hadamard range")
            }
            Self::InvalidShardId(id) => write!(f, "shard_id {id} exceeds 12-bit max (4095)"),
            Self::EmptyBatch => write!(f, "PDF/VT batch must contain at least one item"),
            Self::InvalidBitValue { index, value } => {
                write!(f, "bit at slot {index} has invalid value {value} (expected 0 or 1)")
            }
            Self::VerificationFailed(msg) => write!(f, "PDF/VT verification failed: {msg}"),
        }
    }
}

impl std::error::Error for PdfVtError {}

/// Archival `.m64` pigment separation pinned for 100+ year longevity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchivalPigment {
    /// Carbon black pigment (`PBk7`) pinned in `DeviceCMYK` `(0, 0, 0, 1)`.
    CarbonK,
    /// Phthalocyanine blue/cyan pigment (`PB15:3`) pinned in `DeviceCMYK` `(0.95, 0.05, 0, 0)`.
    PhthalocyanineCyan,
}

impl ArchivalPigment {
    /// Canonical `.m64` material URI for this pigment.
    pub const fn m64_material_uri(self) -> &'static str {
        match self {
            Self::CarbonK => "m64://archival/pigment/carbon-k-pbk7",
            Self::PhthalocyanineCyan => "m64://archival/pigment/phthalocyanine-cyan-pb15-3",
        }
    }

    /// Canonical identifier label used inside PDF/VT `/ArchivalM64` metadata.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::CarbonK => "CarbonK",
            Self::PhthalocyanineCyan => "PhthalocyanineCyan",
        }
    }

    /// Deterministic CMYK color values `[c, m, y, k]` for PDF `k` operator.
    pub const fn cmyk(self) -> [f32; 4] {
        match self {
            Self::CarbonK => [0.0, 0.0, 0.0, 1.0],
            Self::PhthalocyanineCyan => [0.95, 0.05, 0.0, 0.0],
        }
    }

    /// Parse pigment tag from PDF/VT metadata.
    pub fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "CarbonK" => Some(Self::CarbonK),
            "PhthalocyanineCyan" => Some(Self::PhthalocyanineCyan),
            _ => None,
        }
    }
}

/// `.m64` ArchivalGrade material & pigment pinning profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivalGradeM64Profile {
    pub profile_id: String,
    pub grade_label: String,
    pub pinned_pigments: Vec<ArchivalPigment>,
    pub substrate_acid_free_ph: f32,
    pub lightfastness_years: u16,
    pub uv_brightener_quenched: bool,
}

impl ArchivalGradeM64Profile {
    /// Canonical 100+ year archival profile pinning both `CarbonK` and `PhthalocyanineCyan`.
    pub fn canonical_archival_grade() -> Self {
        Self {
            profile_id: "m64://archival/grade/iso-11798-qualia-v1".to_string(),
            grade_label: "ArchivalGrade".to_string(),
            pinned_pigments: vec![
                ArchivalPigment::CarbonK,
                ArchivalPigment::PhthalocyanineCyan,
            ],
            substrate_acid_free_ph: 7.5,
            lightfastness_years: 120,
            uv_brightener_quenched: true,
        }
    }

    /// Fail-closed validation ensuring `ArchivalGrade` invariants and both required pigments.
    pub fn validate(&self) -> Result<(), PdfVtError> {
        if self.grade_label != "ArchivalGrade" {
            return Err(PdfVtError::InvalidArchivalProfile(format!(
                "grade_label must be 'ArchivalGrade', got '{}'",
                self.grade_label
            )));
        }
        if !self.pinned_pigments.contains(&ArchivalPigment::CarbonK) {
            return Err(PdfVtError::InvalidArchivalProfile(
                "missing required CarbonK pigment pin".to_string(),
            ));
        }
        if !self
            .pinned_pigments
            .contains(&ArchivalPigment::PhthalocyanineCyan)
        {
            return Err(PdfVtError::InvalidArchivalProfile(
                "missing required PhthalocyanineCyan pigment pin".to_string(),
            ));
        }
        if self.lightfastness_years < ARCHIVAL_MIN_LIGHTFASTNESS_YEARS {
            return Err(PdfVtError::InvalidArchivalProfile(format!(
                "lightfastness_years {} below minimum {}",
                self.lightfastness_years, ARCHIVAL_MIN_LIGHTFASTNESS_YEARS
            )));
        }
        if !self.substrate_acid_free_ph.is_finite() || self.substrate_acid_free_ph < ARCHIVAL_MIN_PH
        {
            return Err(PdfVtError::InvalidArchivalProfile(format!(
                "substrate pH {} must be acid-free (>= {ARCHIVAL_MIN_PH})",
                self.substrate_acid_free_ph
            )));
        }
        Ok(())
    }

    /// Deterministic 32-byte digest hex for `.m64` archival profile pinning.
    pub fn digest_hex(&self) -> String {
        let mut canonical = format!(
            "M64-ARCHIVAL|{}|{}|ph={:.2}|years={}|uvq={}",
            self.profile_id,
            self.grade_label,
            self.substrate_acid_free_ph,
            self.lightfastness_years,
            self.uv_brightener_quenched
        );
        for p in &self.pinned_pigments {
            canonical.push('|');
            canonical.push_str(p.m64_material_uri());
        }
        hex_encode(&compute_entry_digest32(canonical.as_bytes()))
    }
}

/// Cached Master Graphic PDF Form XObject reused across every ISO 16612-2 PDF/VT page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MasterGraphicXObject {
    pub xobject_id: String,
    pub width_pt: f32,
    pub height_pt: f32,
    pub content_stream: Vec<u8>,
    pub content_digest_hex: String,
    pub archival_profile: ArchivalGradeM64Profile,
}

impl MasterGraphicXObject {
    /// Construct and digest a cached Master Graphic Form XObject after validating `.m64` pinning.
    pub fn new(
        xobject_id: impl Into<String>,
        width_pt: f32,
        height_pt: f32,
        content_stream: Vec<u8>,
        archival_profile: ArchivalGradeM64Profile,
    ) -> Result<Self, PdfVtError> {
        archival_profile.validate()?;
        if !width_pt.is_finite() || !height_pt.is_finite() || width_pt <= 0.0 || height_pt <= 0.0 {
            return Err(PdfVtError::InvalidArchivalProfile(
                "MasterGraphicXObject dimensions must be positive finite points".to_string(),
            ));
        }
        let digest = compute_entry_digest32(&content_stream);
        Ok(Self {
            xobject_id: xobject_id.into(),
            width_pt,
            height_pt,
            content_stream,
            content_digest_hex: hex_encode(&digest),
            archival_profile,
        })
    }

    /// Minimal deterministic archival frame Form XObject stream.
    pub fn default_archival_frame(width_pt: f32, height_pt: f32) -> Result<Self, PdfVtError> {
        let stream = format!(
            "q\n0 0 0 1 K\n0.5 w\n18 18 {:.3} {:.3} re S\n0.95 0.05 0 0 K\n24 24 {:.3} {:.3} re S\nQ\n",
            (width_pt - 36.0).max(10.0),
            (height_pt - 36.0).max(10.0),
            (width_pt - 48.0).max(10.0),
            (height_pt - 48.0).max(10.0),
        );
        Self::new(
            "MasterGraphic_XObj_1",
            width_pt,
            height_pt,
            stream.into_bytes(),
            ArchivalGradeM64Profile::canonical_archival_grade(),
        )
    }
}

/// Sylvester-Hadamard `16 x 16` orthogonal basis coefficient `h_{r, c} in {-1, +1}`.
#[inline]
const fn hadamard16(r: usize, c: usize) -> i32 {
    if ((r & c).count_ones() & 1) == 0 {
        1
    } else {
        -1
    }
}

/// Lightweight per-item 256-slot Profile B orthogonal basis delta tile (`16 x 16` grid).
///
/// Uses 16 disjoint `16 x 16` Sylvester-Hadamard orthogonal blocks (`H_16 * H_16^T = 16 * I`)
/// so every 256-bit Profile B codeword maps deterministically into bounded `i8` delta slots
/// (`[-112, +112]`) and recovers losslessly even under bounded optical/press noise.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeltaTile256 {
    pub item_index: u32,
    pub item_id: String,
    pub shard_id: u16,
    pub tile_origin_pt: (f32, f32),
    pub cell_size_pt: f32,
    pub basis_amplitude: i8,
    pub pigment: ArchivalPigment,
    pub delta_slots: Vec<i8>,
}

impl DeltaTile256 {
    /// Encode 256 Profile B codeword bits (`{0, 1}`) into an orthogonal Hadamard delta tile.
    pub fn from_codeword_bits(
        item_index: u32,
        item_id: impl Into<String>,
        shard_id: u16,
        tile_origin_pt: (f32, f32),
        cell_size_pt: f32,
        bits: &[u8; DELTA_TILE_SLOTS],
        basis_amplitude: i8,
        pigment: ArchivalPigment,
    ) -> Result<Self, PdfVtError> {
        if !(1..=7).contains(&basis_amplitude) {
            return Err(PdfVtError::InvalidBasisAmplitude(basis_amplitude));
        }
        if shard_id > 0x0FFF {
            return Err(PdfVtError::InvalidShardId(shard_id));
        }
        for (idx, &b) in bits.iter().enumerate() {
            if b > 1 {
                return Err(PdfVtError::InvalidBitValue {
                    index: idx,
                    value: b,
                });
            }
        }

        let mut delta_slots = vec![0i8; DELTA_TILE_SLOTS];
        let amp = basis_amplitude as i32;
        for blk in 0..HADAMARD_BLOCK_COUNT {
            let base = blk * HADAMARD_BLOCK_SIZE;
            for r in 0..HADAMARD_BLOCK_SIZE {
                let mut acc = 0i32;
                for c in 0..HADAMARD_BLOCK_SIZE {
                    let sym = if bits[base + c] == 1 { 1 } else { -1 };
                    acc += hadamard16(r, c) * sym;
                }
                delta_slots[base + r] = (acc * amp) as i8;
            }
        }

        Ok(Self {
            item_index,
            item_id: item_id.into(),
            shard_id,
            tile_origin_pt,
            cell_size_pt,
            basis_amplitude,
            pigment,
            delta_slots,
        })
    }

    /// Project the orthogonal basis delta slots back to recover the 256 Profile B bits.
    pub fn recover_codeword_bits(&self) -> Result<[u8; DELTA_TILE_SLOTS], PdfVtError> {
        if self.delta_slots.len() != DELTA_TILE_SLOTS {
            return Err(PdfVtError::VerificationFailed(format!(
                "expected {DELTA_TILE_SLOTS} delta slots, got {}",
                self.delta_slots.len()
            )));
        }
        let mut observed = [0.0f32; DELTA_TILE_SLOTS];
        for (dst, &src) in observed.iter_mut().zip(&self.delta_slots) {
            *dst = src as f32;
        }
        Ok(Self::recover_from_observed_f32(&observed))
    }

    /// Soft-projection inverse Hadamard recovery from noisy/faded continuous observations.
    pub fn recover_from_observed_f32(observed: &[f32; DELTA_TILE_SLOTS]) -> [u8; DELTA_TILE_SLOTS] {
        let mut recovered = [0u8; DELTA_TILE_SLOTS];
        for blk in 0..HADAMARD_BLOCK_COUNT {
            let base = blk * HADAMARD_BLOCK_SIZE;
            for c in 0..HADAMARD_BLOCK_SIZE {
                let mut corr = 0.0f32;
                for r in 0..HADAMARD_BLOCK_SIZE {
                    corr += (hadamard16(r, c) as f32) * observed[base + r];
                }
                recovered[base + c] = u8::from(corr >= 0.0);
            }
        }
        recovered
    }

    /// Render lightweight PDF page overlay commands referencing `/MasterGraphic` and this delta tile.
    pub fn render_pdf_overlay_stream(&self) -> String {
        let mut s = String::with_capacity(2048);
        let [c, m, y, k] = self.pigment.cmyk();
        let _ = writeln!(s, "q");
        let _ = writeln!(s, "/MasterGraphic Do");
        let _ = writeln!(
            s,
            "% QUALIA-DELTA-TILE-256 item={} id={} shard={:03x} amp={} pigment={}",
            self.item_index,
            self.item_id,
            self.shard_id,
            self.basis_amplitude,
            self.pigment.tag()
        );
        let _ = write!(s, "% DELTA-SLOTS:");
        for (idx, val) in self.delta_slots.iter().enumerate() {
            if idx > 0 {
                s.push(',');
            }
            let _ = write!(s, "{val}");
        }
        s.push('\n');

        let cell = self.cell_size_pt.max(0.5);
        for row in 0..16usize {
            for col in 0..16usize {
                let delta = self.delta_slots[row * 16 + col];
                if delta == 0 {
                    continue;
                }
                let x = self.tile_origin_pt.0 + (col as f32) * cell;
                let y_pt = self.tile_origin_pt.1 + (row as f32) * cell;
                // Modulate micro-dot fill scale proportionally to |delta| around 0.50 nominal fill.
                let norm = 0.50 + (delta as f32) / 256.0;
                let fill = (cell * norm.clamp(0.15, 0.85)).max(0.25);
                let _ = writeln!(s, "{c:.3} {m:.3} {y:.3} {k:.3} k");
                let _ = writeln!(s, "{x:.2} {y_pt:.2} {fill:.2} {fill:.2} re f");
            }
        }
        let _ = writeln!(s, "Q");
        s
    }
}

/// Emitted ISO 16612-2 (`PDF/VT-1`) variable-data print artifact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfVtBatchOutput {
    pub batch_id: String,
    pub item_count: usize,
    pub master_digest_hex: String,
    pub archival_m64_digest_hex: String,
    pub batch_merkle_root_hex: String,
    pub pdf_bytes: Vec<u8>,
}

/// Verification report returned by [`verify_pdf_vt_batch`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PdfVtVerificationReport {
    pub valid_pdf_vt_header: bool,
    pub has_dpart_root: bool,
    pub has_master_xobject: bool,
    pub has_archival_m64_pinning: bool,
    pub verified_item_count: usize,
    pub recovered_tiles: Vec<DeltaTile256>,
    pub batch_merkle_root_hex: String,
}

/// ISO 16612-2 (`PDF/VT-1`) deterministic variable-data print builder.
#[derive(Clone, Debug)]
pub struct PdfVtBatchBuilder {
    pub batch_id: String,
    pub master: MasterGraphicXObject,
    pub tiles: Vec<DeltaTile256>,
}

impl PdfVtBatchBuilder {
    /// Create a new ISO 16612-2 PDF/VT batch builder bound to a cached [`MasterGraphicXObject`].
    pub fn new(batch_id: impl Into<String>, master: MasterGraphicXObject) -> Result<Self, PdfVtError> {
        master.archival_profile.validate()?;
        Ok(Self {
            batch_id: batch_id.into(),
            master,
            tiles: Vec::new(),
        })
    }

    /// Add a per-item 256-slot Profile B orthogonal basis delta tile to the variable-data batch.
    pub fn push_delta_tile(&mut self, tile: DeltaTile256) -> Result<(), PdfVtError> {
        if tile.delta_slots.len() != DELTA_TILE_SLOTS {
            return Err(PdfVtError::VerificationFailed(
                "delta_slots length must be 256".to_string(),
            ));
        }
        if !self
            .master
            .archival_profile
            .pinned_pigments
            .contains(&tile.pigment)
        {
            return Err(PdfVtError::InvalidArchivalProfile(format!(
                "tile pigment {:?} is not pinned in MasterGraphicXObject ArchivalGrade profile",
                tile.pigment
            )));
        }
        self.tiles.push(tile);
        Ok(())
    }

    /// Build deterministic ISO 16612-2 (`PDF/VT-1`) bytes caching the Master XObject once
    /// and emitting per-record `/DPart` pages with lightweight delta tile overlays.
    pub fn build_pdf_vt(&self) -> Result<PdfVtBatchOutput, PdfVtError> {
        if self.tiles.is_empty() {
            return Err(PdfVtError::EmptyBatch);
        }
        self.master.archival_profile.validate()?;

        let archival_digest = self.master.archival_profile.digest_hex();
        let mut leaf_hashes = Vec::with_capacity(self.tiles.len());
        for tile in &self.tiles {
            let mut leaf_buf = Vec::with_capacity(64 + DELTA_TILE_SLOTS);
            leaf_buf.extend_from_slice(&tile.item_index.to_le_bytes());
            leaf_buf.extend_from_slice(&tile.shard_id.to_le_bytes());
            leaf_buf.extend_from_slice(tile.item_id.as_bytes());
            leaf_buf.extend_from_slice(tile.pigment.tag().as_bytes());
            for &v in &tile.delta_slots {
                leaf_buf.push(v as u8);
            }
            leaf_hashes.push(compute_entry_digest32(&leaf_buf));
        }
        let batch_merkle_root_hex = compute_merkle_root_hex(
            &self.master.content_digest_hex,
            &archival_digest,
            &leaf_hashes,
        );

        // Object layout:
        // 1: Catalog (with /GTS_PDFVTVersion (PDF/VT-1) and /DPartRoot 3 0 R)
        // 2: Pages
        // 3: DPartRoot
        // 4: MasterGraphic Form XObject (cached once)
        // 5: ArchivalGrade .m64 OutputIntent / Metadata object
        // 6..6+2*N-1: Page + Content stream pairs for each item
        let first_page_obj = 6usize;
        let mut objects: Vec<(usize, Vec<u8>)> = Vec::with_capacity(5 + self.tiles.len() * 2);

        let mut kids_ref = String::new();
        let mut dpart_refs = String::new();
        for i in 0..self.tiles.len() {
            let page_obj = first_page_obj + i * 2;
            let _ = write!(kids_ref, "{page_obj} 0 R ");
            let _ = write!(
                dpart_refs,
                "<< /Type /DPart /DPM << /CIP4_Root << /CIP4_Recipient ({}) >> >> /RecordIndex {} >> ",
                sanitize_pdf_literal(&self.tiles[i].item_id),
                self.tiles[i].item_index
            );
        }

        let catalog = format!(
            "<< /Type /Catalog /Pages 2 0 R /DPartRoot 3 0 R /OutputIntents [5 0 R] /GTS_PDFVTVersion (PDF/VT-1) /GTS_PDFXVersion (PDF/X-4) >>"
        );
        objects.push((1, catalog.into_bytes()));

        let pages = format!(
            "<< /Type /Pages /Count {} /Kids [ {}] >>",
            self.tiles.len(),
            kids_ref
        );
        objects.push((2, pages.into_bytes()));

        let dpart_root = format!(
            "<< /Type /DPartRoot /RecordLevel 1 /DPartRootNode << /Type /DPart /DParts [ {}] >> >>",
            dpart_refs
        );
        objects.push((3, dpart_root.into_bytes()));

        let master_obj = format!(
            "<< /Type /XObject /Subtype /Form /FormType 1 /BBox [0 0 {:.2} {:.2}] /Resources << /ProcSet [/PDF] >> /QualiaMasterDigest ({}) /Length {} >>\nstream\n{}endstream",
            self.master.width_pt,
            self.master.height_pt,
            self.master.content_digest_hex,
            self.master.content_stream.len(),
            String::from_utf8_lossy(&self.master.content_stream),
        );
        objects.push((4, master_obj.into_bytes()));

        let pigment_list: Vec<&str> = self
            .master
            .archival_profile
            .pinned_pigments
            .iter()
            .map(|p| p.tag())
            .collect();
        let archival_meta = format!(
            "<< /Type /OutputIntent /S /GTS_PDFX /OutputConditionIdentifier ({}) /Info (ArchivalGrade m64 Pigments: {}; Lightfastness: {}y; pH: {:.2}; BatchMerkleRoot: {}) /QualiaM64Profile ({}) /QualiaM64Digest ({}) /QualiaBatchMerkleRoot ({}) >>",
            self.master.archival_profile.grade_label,
            pigment_list.join(","),
            self.master.archival_profile.lightfastness_years,
            self.master.archival_profile.substrate_acid_free_ph,
            batch_merkle_root_hex,
            sanitize_pdf_literal(&self.master.archival_profile.profile_id),
            archival_digest,
            batch_merkle_root_hex,
        );
        objects.push((5, archival_meta.into_bytes()));

        for (i, tile) in self.tiles.iter().enumerate() {
            let page_obj = first_page_obj + i * 2;
            let content_obj = page_obj + 1;
            let page_dict = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /XObject << /MasterGraphic 4 0 R >> >> /Contents {} 0 R >>",
                self.master.width_pt,
                self.master.height_pt,
                content_obj
            );
            objects.push((page_obj, page_dict.into_bytes()));

            let overlay = tile.render_pdf_overlay_stream();
            let content = format!(
                "<< /Length {} >>\nstream\n{}endstream",
                overlay.len(),
                overlay
            );
            objects.push((content_obj, content.into_bytes()));
        }

        let mut pdf = Vec::with_capacity(8192);
        pdf.extend_from_slice(b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n");
        let mut offsets = Vec::with_capacity(objects.len() + 1);
        offsets.push(0usize);
        for (obj_id, body) in &objects {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{obj_id} 0 obj\n").as_bytes());
            pdf.extend_from_slice(body);
            pdf.extend_from_slice(b"\nendobj\n");
        }

        let xref_offset = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for off in offsets.iter().skip(1) {
            pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
                offsets.len(),
                xref_offset
            )
            .as_bytes(),
        );

        Ok(PdfVtBatchOutput {
            batch_id: self.batch_id.clone(),
            item_count: self.tiles.len(),
            master_digest_hex: self.master.content_digest_hex.clone(),
            archival_m64_digest_hex: archival_digest,
            batch_merkle_root_hex,
            pdf_bytes: pdf,
        })
    }
}

/// Verify deterministic ISO 16612-2 PDF/VT bytes, confirm cached Master Graphic XObject
/// and `ArchivalGrade` `.m64` pigment pinning, and recover all `DeltaTile256` payloads.
pub fn verify_pdf_vt_batch(pdf_bytes: &[u8]) -> Result<PdfVtVerificationReport, PdfVtError> {
    let text = String::from_utf8_lossy(pdf_bytes);
    let valid_pdf_vt_header =
        (pdf_bytes.starts_with(b"%PDF-1.6") || pdf_bytes.starts_with(b"%PDF-1.7"))
            && text.contains("/GTS_PDFVTVersion (PDF/VT-1)");
    let has_dpart_root = text.contains("/Type /DPartRoot") && text.contains("/Type /DPart");
    let has_master_xobject = text.contains("/Type /XObject /Subtype /Form")
        && text.contains("/MasterGraphic 4 0 R")
        && text.contains("/MasterGraphic Do");
    let has_archival_m64_pinning = text.contains("ArchivalGrade")
        && text.contains("CarbonK")
        && text.contains("PhthalocyanineCyan");

    if !valid_pdf_vt_header {
        return Err(PdfVtError::VerificationFailed(
            "missing PDF/VT-1 header or GTS_PDFVTVersion".to_string(),
        ));
    }
    if !has_dpart_root {
        return Err(PdfVtError::VerificationFailed(
            "missing ISO 16612-2 DPartRoot hierarchy".to_string(),
        ));
    }
    if !has_master_xobject {
        return Err(PdfVtError::VerificationFailed(
            "missing cached MasterGraphic Form XObject".to_string(),
        ));
    }
    if !has_archival_m64_pinning {
        return Err(PdfVtError::VerificationFailed(
            "missing ArchivalGrade CarbonK + PhthalocyanineCyan .m64 pigment pinning".to_string(),
        ));
    }

    let master_digest_hex = extract_paren_field(&text, "/QualiaMasterDigest (")
        .ok_or_else(|| PdfVtError::VerificationFailed("missing /QualiaMasterDigest".into()))?;
    let archival_digest_hex = extract_paren_field(&text, "/QualiaM64Digest (")
        .ok_or_else(|| PdfVtError::VerificationFailed("missing /QualiaM64Digest".into()))?;
    let declared_merkle = extract_paren_field(&text, "/QualiaBatchMerkleRoot (")
        .ok_or_else(|| PdfVtError::VerificationFailed("missing /QualiaBatchMerkleRoot".into()))?;

    let mut recovered_tiles = Vec::new();
    let mut leaf_hashes = Vec::new();
    let marker = "% QUALIA-DELTA-TILE-256 ";
    let mut cursor = 0usize;

    while let Some(rel) = text[cursor..].find(marker) {
        let header_start = cursor + rel + marker.len();
        let line_end = text[header_start..]
            .find('\n')
            .map(|o| header_start + o)
            .unwrap_or(text.len());
        let header_line = text[header_start..line_end].trim();

        let item_index = parse_kv_str(header_line, "item=")
            .and_then(|s| s.parse::<u32>().ok())
            .ok_or_else(|| PdfVtError::VerificationFailed("malformed item index".into()))?;
        let item_id = parse_kv_str(header_line, "id=")
            .ok_or_else(|| PdfVtError::VerificationFailed("malformed item id".into()))?
            .to_string();
        let shard_id = parse_kv_str(header_line, "shard=")
            .and_then(|s| u16::from_str_radix(s, 16).ok())
            .ok_or_else(|| PdfVtError::VerificationFailed("malformed shard id".into()))?;
        let basis_amplitude = parse_kv_str(header_line, "amp=")
            .and_then(|s| s.parse::<i8>().ok())
            .ok_or_else(|| PdfVtError::VerificationFailed("malformed basis amplitude".into()))?;
        let pigment_tag = parse_kv_str(header_line, "pigment=")
            .ok_or_else(|| PdfVtError::VerificationFailed("malformed pigment tag".into()))?;
        let pigment = ArchivalPigment::from_tag(pigment_tag).ok_or_else(|| {
            PdfVtError::VerificationFailed(format!("unknown pigment '{pigment_tag}'"))
        })?;

        let slots_prefix = "% DELTA-SLOTS:";
        let after_header = &text[line_end..];
        let slots_rel = after_header
            .find(slots_prefix)
            .ok_or_else(|| PdfVtError::VerificationFailed("missing % DELTA-SLOTS line".into()))?;
        let slots_start = line_end + slots_rel + slots_prefix.len();
        let slots_end = text[slots_start..]
            .find('\n')
            .map(|o| slots_start + o)
            .unwrap_or(text.len());
        let slots_str = text[slots_start..slots_end].trim();

        let mut delta_slots = Vec::with_capacity(DELTA_TILE_SLOTS);
        for tok in slots_str.split(',') {
            let v = tok.trim().parse::<i8>().map_err(|_| {
                PdfVtError::VerificationFailed(format!("invalid delta slot '{tok}'"))
            })?;
            delta_slots.push(v);
        }
        if delta_slots.len() != DELTA_TILE_SLOTS {
            return Err(PdfVtError::VerificationFailed(format!(
                "expected {DELTA_TILE_SLOTS} delta slots, parsed {}",
                delta_slots.len()
            )));
        }

        let mut leaf_buf = Vec::with_capacity(64 + DELTA_TILE_SLOTS);
        leaf_buf.extend_from_slice(&item_index.to_le_bytes());
        leaf_buf.extend_from_slice(&shard_id.to_le_bytes());
        leaf_buf.extend_from_slice(item_id.as_bytes());
        leaf_buf.extend_from_slice(pigment.tag().as_bytes());
        for &v in &delta_slots {
            leaf_buf.push(v as u8);
        }
        leaf_hashes.push(compute_entry_digest32(&leaf_buf));

        recovered_tiles.push(DeltaTile256 {
            item_index,
            item_id,
            shard_id,
            tile_origin_pt: (0.0, 0.0),
            cell_size_pt: 1.0,
            basis_amplitude,
            pigment,
            delta_slots,
        });
        cursor = slots_end;
    }

    if recovered_tiles.is_empty() {
        return Err(PdfVtError::VerificationFailed(
            "no DeltaTile256 entries found in PDF/VT stream".to_string(),
        ));
    }

    let recomputed_merkle =
        compute_merkle_root_hex(master_digest_hex, archival_digest_hex, &leaf_hashes);
    if recomputed_merkle != declared_merkle {
        return Err(PdfVtError::VerificationFailed(
            "batch Merkle root mismatch between PDF/VT metadata and recovered tiles".to_string(),
        ));
    }

    Ok(PdfVtVerificationReport {
        valid_pdf_vt_header,
        has_dpart_root,
        has_master_xobject,
        has_archival_m64_pinning,
        verified_item_count: recovered_tiles.len(),
        recovered_tiles,
        batch_merkle_root_hex: recomputed_merkle,
    })
}

fn compute_merkle_root_hex(
    master_digest_hex: &str,
    archival_digest_hex: &str,
    leaves: &[[u8; 32]],
) -> String {
    let mut layer = leaves.to_vec();
    if layer.is_empty() {
        return hex_encode(&compute_entry_digest32(b"EMPTY-PDFVT-BATCH"));
    }
    while layer.len() > 1 {
        let mut next = Vec::with_capacity(layer.len().div_ceil(2));
        for pair in layer.chunks(2) {
            let mut buf = [0u8; 64];
            buf[..32].copy_from_slice(&pair[0]);
            if pair.len() == 2 {
                buf[32..].copy_from_slice(&pair[1]);
            } else {
                buf[32..].copy_from_slice(&pair[0]);
            }
            next.push(compute_entry_digest32(&buf));
        }
        layer = next;
    }
    let root_input = format!(
        "PDFVT-MERKLE-V1|master={}|m64={}|leaves={}",
        master_digest_hex,
        archival_digest_hex,
        hex_encode(&layer[0])
    );
    hex_encode(&compute_entry_digest32(root_input.as_bytes()))
}

fn sanitize_pdf_literal(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '(' | ')' | '\\' | '\n' | '\r' => '_',
            _ if c.is_ascii() && !c.is_ascii_control() => c,
            _ => '_',
        })
        .collect()
}

fn extract_paren_field<'a>(haystack: &'a str, prefix: &str) -> Option<&'a str> {
    let start = haystack.find(prefix)? + prefix.len();
    let end = haystack[start..].find(')')? + start;
    Some(&haystack[start..end])
}

fn parse_kv_str<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    for tok in line.split_whitespace() {
        if let Some(rest) = tok.strip_prefix(key) {
            return Some(rest);
        }
    }
    None
}
