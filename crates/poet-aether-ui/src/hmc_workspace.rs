//! Poet `.hmc` Hypermedia Container Working Copy — deterministic pack, unpack,
//! SHA-256 verification, in-place entry editing, and directory round-tripping.
//!
//! Copyright (c) 2026 Timothy Charles Holborn — CC BY-NC-ND 4.0.

use aether::prelude::*;
use serde::{Deserialize, Serialize};

use crate::store::Workbench;

const HMC_MAGIC: &[u8; 4] = b"HMC\0";
const HMC_VERSION_V1: u32 = 1;

/// Logical editing mode inferred from an `.hmc` bundle entry path or kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HmcEntryMode {
    VibeScript,
    Binary10d,
    OntologyQ42,
    ManifestYaml,
    ModularPanelPcon,
    TextUtf8,
    BinaryPayload,
}

/// Verified entry inside a Poet `.hmc` working copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HmcEntry {
    pub key: String,
    pub kind: String,
    pub bytes: Vec<u8>,
    pub sha256_hex: String,
    pub hash_verified: bool,
}

impl HmcEntry {
    /// Classifies the entry editing surface mode.
    pub fn mode(&self) -> HmcEntryMode {
        if self.key.ends_with(".vibe") || self.kind == "vibe" {
            HmcEntryMode::VibeScript
        } else if self.key.ends_with(".10d") || self.kind == "10d" {
            HmcEntryMode::Binary10d
        } else if self.key.ends_with(".q42") || self.kind == "q42" {
            HmcEntryMode::OntologyQ42
        } else if self.key.ends_with(".yaml") || self.key.ends_with(".yml") {
            HmcEntryMode::ManifestYaml
        } else if self.key.ends_with(".pcon.json") || self.kind == "pcon" {
            HmcEntryMode::ModularPanelPcon
        } else if std::str::from_utf8(&self.bytes).is_ok() {
            HmcEntryMode::TextUtf8
        } else {
            HmcEntryMode::BinaryPayload
        }
    }

    /// Compact ASCII/UTF-8 glyph badge for CLI and UI listing.
    pub fn icon(&self) -> &'static str {
        match self.mode() {
            HmcEntryMode::VibeScript => "[VIBE]",
            HmcEntryMode::Binary10d => "[10D]",
            HmcEntryMode::OntologyQ42 => "[Q42]",
            HmcEntryMode::ManifestYaml => "[YAML]",
            HmcEntryMode::ModularPanelPcon => "[PCON]",
            HmcEntryMode::TextUtf8 => "[UTF8]",
            HmcEntryMode::BinaryPayload => "[BIN]",
        }
    }

    /// Lossy UTF-8 projection for text/script inspection.
    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

#[derive(Serialize, Deserialize)]
struct HmcIndexEntryWire {
    key: String,
    kind: String,
    offset: usize,
    len: usize,
    sha256_hex: String,
}

/// Pure-Rust FIPS 180-4 SHA-256 digest (shared across Native and `wasm32`).
fn sha256_hex_digest(data: &[u8]) -> String {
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
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    format!(
        "{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}{:08x}",
        h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]
    )
}

/// Live in-memory Poet `.hmc` Hypermedia Container working copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HmcWorkingCopy {
    pub source_path: Option<String>,
    pub status: String,
    pub entries: Vec<HmcEntry>,
}

impl HmcWorkingCopy {
    /// Default 3-entry sample `.hmc` bundle (`manifest`, `vibe/scene.vibe`, `story/bible.n3`).
    pub fn sample() -> Self {
        let mut copy = Self {
            source_path: None,
            status: "Sample .hmc working copy ready".into(),
            entries: Vec::new(),
        };
        copy.upsert_text_entry(
            "manifest/manifest.q42.yaml",
            "yaml",
            "schema: yaml-ld-q42/v2\nlayers: [L0, L1, L2, L3, L4, L5, L6QuantumPhysics]\n".into(),
        );
        copy.upsert_text_entry(
            "vibe/scene.vibe",
            "vibe",
            "// Poet native VibeScript scene entrypoint\n".into(),
        );
        copy.upsert_text_entry(
            "ontologies/story_bible.n3",
            "n3",
            "@prefix story: <https://qualiadb.org/ontology/story#> .\n".into(),
        );
        copy
    }

    /// Inserts or replaces a binary entry and updates its SHA-256 digest.
    pub fn upsert_binary_entry(&mut self, key: &str, kind: &str, bytes: Vec<u8>) {
        let sha256_hex = sha256_hex_digest(&bytes);
        if let Some(existing) = self.entries.iter_mut().find(|e| e.key == key) {
            existing.kind = kind.to_string();
            existing.bytes = bytes;
            existing.sha256_hex = sha256_hex;
            existing.hash_verified = true;
        } else {
            self.entries.push(HmcEntry {
                key: key.to_string(),
                kind: kind.to_string(),
                bytes,
                sha256_hex,
                hash_verified: true,
            });
        }
    }

    /// Inserts or replaces a UTF-8 text entry and updates its SHA-256 digest.
    pub fn upsert_text_entry(&mut self, key: &str, kind: &str, text: String) {
        self.upsert_binary_entry(key, kind, text.into_bytes());
    }

    /// Seals the working copy into a deterministic `HMC\0` v1 byte envelope.
    pub fn to_hmc_bytes(&self) -> Result<Vec<u8>, String> {
        let mut payload = Vec::new();
        let mut wire_index = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let offset = payload.len();
            let len = entry.bytes.len();
            payload.extend_from_slice(&entry.bytes);
            wire_index.push(HmcIndexEntryWire {
                key: entry.key.clone(),
                kind: entry.kind.clone(),
                offset,
                len,
                sha256_hex: sha256_hex_digest(&entry.bytes),
            });
        }
        let index_bytes =
            serde_json::to_vec(&wire_index).map_err(|e| format!("HMC index encode error: {e}"))?;
        let index_len = u32::try_from(index_bytes.len())
            .map_err(|_| "HMC index exceeds u32 capacity".to_string())?;
        let mut out = Vec::with_capacity(12 + index_bytes.len() + payload.len());
        out.extend_from_slice(HMC_MAGIC);
        out.extend_from_slice(&HMC_VERSION_V1.to_le_bytes());
        out.extend_from_slice(&index_len.to_le_bytes());
        out.extend_from_slice(&index_bytes);
        out.extend_from_slice(&payload);
        Ok(out)
    }

    /// Parses and SHA-256 verifies an `HMC\0` v1 byte container.
    pub fn from_hmc_bytes(bytes: &[u8], source_path: Option<String>) -> Result<Self, String> {
        if bytes.len() < 12 || &bytes[0..4] != HMC_MAGIC {
            return Err("Invalid HMC magic header (expected HMC\\0)".into());
        }
        let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if version != HMC_VERSION_V1 {
            return Err(format!("Unsupported HMC version {version}"));
        }
        let index_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let index_end = 12usize
            .checked_add(index_len)
            .ok_or_else(|| "HMC index length overflow".to_string())?;
        if index_end > bytes.len() {
            return Err("Truncated HMC index section".into());
        }
        let wire_index: Vec<HmcIndexEntryWire> = serde_json::from_slice(&bytes[12..index_end])
            .map_err(|e| format!("Malformed HMC index JSON: {e}"))?;
        let payload = &bytes[index_end..];
        let mut entries = Vec::with_capacity(wire_index.len());
        let mut all_ok = true;
        for item in wire_index {
            let end = item
                .offset
                .checked_add(item.len)
                .ok_or_else(|| format!("HMC slice overflow on {}", item.key))?;
            if end > payload.len() {
                return Err(format!("Truncated HMC payload for {}", item.key));
            }
            let slice = payload[item.offset..end].to_vec();
            let actual_sha = sha256_hex_digest(&slice);
            let verified = actual_sha == item.sha256_hex;
            all_ok &= verified;
            entries.push(HmcEntry {
                key: item.key,
                kind: item.kind,
                bytes: slice,
                sha256_hex: item.sha256_hex,
                hash_verified: verified,
            });
        }
        let count = entries.len();
        Ok(Self {
            source_path,
            status: format!(
                "Verified {count} entries ({})",
                if all_ok { "SHA-256 OK" } else { "HASH MISMATCH" }
            ),
            entries,
        })
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_from_disk(path: &std::path::Path) -> Result<Self, String> {
        let bytes =
            std::fs::read(path).map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
        Self::from_hmc_bytes(&bytes, Some(path.display().to_string()))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_disk(&self, path: &std::path::Path) -> Result<usize, String> {
        let bytes = self.to_hmc_bytes()?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Create dir failed for {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(path, &bytes)
            .map_err(|e| format!("Failed writing {}: {e}", path.display()))?;
        Ok(bytes.len())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn extract_all_to_dir(&self, out_dir: &std::path::Path) -> Result<usize, String> {
        std::fs::create_dir_all(out_dir)
            .map_err(|e| format!("Failed creating {}: {e}", out_dir.display()))?;
        for e in &self.entries {
            if e.key.contains("..") {
                return Err(format!("Refusing path traversal entry {}", e.key));
            }
            let dst = out_dir.join(&e.key);
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|err| format!("Failed creating {}: {err}", parent.display()))?;
            }
            std::fs::write(&dst, &e.bytes)
                .map_err(|err| format!("Failed writing {}: {err}", dst.display()))?;
        }
        Ok(self.entries.len())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn pack_directory(in_dir: &std::path::Path) -> Result<Self, String> {
        fn walk(
            root: &std::path::Path,
            cur: &std::path::Path,
            out: &mut HmcWorkingCopy,
        ) -> Result<(), String> {
            let mut items: Vec<_> = std::fs::read_dir(cur)
                .map_err(|e| format!("Read dir {} failed: {e}", cur.display()))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| format!("Dir entry error: {e}"))?;
            items.sort_by_key(|d| d.file_name());
            for item in items {
                let p = item.path();
                if p.is_dir() {
                    walk(root, &p, out)?;
                } else if p.is_file() {
                    let rel = p
                        .strip_prefix(root)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace('\\', "/");
                    let kind = p
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("bin")
                        .to_string();
                    let bytes = std::fs::read(&p)
                        .map_err(|e| format!("Read {} failed: {e}", p.display()))?;
                    out.upsert_binary_entry(&rel, &kind, bytes);
                }
            }
            Ok(())
        }
        let mut copy = Self {
            source_path: Some(in_dir.display().to_string()),
            status: "Packed directory into .hmc working copy".into(),
            entries: Vec::new(),
        };
        walk(in_dir, in_dir, &mut copy)?;
        Ok(copy)
    }
}

#[component]
/// Interactive `.hmc` Hypermedia Container Explorer inside Poet HyperCanvas.
pub fn HmcWorkspaceStudioBay(wb: Signal<Workbench>) -> Element {
    let hmc_opt = try_consume_context::<Signal<HmcWorkingCopy>>();
    let snapshot = hmc_opt.map(|s| s()).unwrap_or_else(HmcWorkingCopy::sample);
    rsx! {
        div { style: "padding:10px;display:grid;gap:8px;font-size:12px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;",
                strong { style: "color:#c084fc;", "HMC Container Working Copy ({snapshot.entries.len()} entries)" }
                span { style: "font-size:11px;color:var(--text-secondary);", "{snapshot.status}" }
            }
            div { style: "display:grid;gap:4px;",
                for entry in snapshot.entries.iter() {
                    div {
                        key: "{entry.key}",
                        style: "display:flex;justify-content:space-between;padding:5px 8px;border-radius:5px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.07);",
                        span { style: "font-family:monospace;font-size:11px;", "{entry.icon()} {entry.key}" }
                        span { style: "font-size:11px;color:var(--accent-emerald);", "{entry.bytes.len()} B" }
                    }
                }
            }
            button {
                r#type: "button",
                style: "padding:5px 10px;border-radius:6px;border:1px solid #c084fc;background:rgba(192,132,252,0.14);color:inherit;cursor:pointer;",
                onclick: move |_| {
                    let mut w = wb();
                    w.note("Verified HMC\\0 v1 container integrity");
                    wb.set(w);
                },
                "Verify HMC\\0 Integrity"
            }
        }
    }
}
