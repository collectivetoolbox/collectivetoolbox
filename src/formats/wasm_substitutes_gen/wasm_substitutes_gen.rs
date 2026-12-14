// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Offline generator for Guix-style native safe-Rust WebAssembly substitutes of
//! arbitrary [`LedgerNode`] sets across all historical revisions and current
//! graph snapshots, supporting incremental append-only shard generation so
//! already-converted nodes are only regenerated when the substitute-generator
//! sources change.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use ctb_formats_dcdata::graph_ledger::LedgerNode;
use ctb_formats_dcdata::seed_graph::{
    GraphWasmSubstituteSnapshot, SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION,
    SeedGraphIndex, SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
    discover_graph_wasm_substitute_snapshots,
    discover_graph_wasm_substitute_snapshots_filtered_since,
    first_code_event_node_id_after,
};
use ctb_formats_dcstring::converters::wasm_to_rust::{
    IncrementalBundleState, PersistedBundledPinSpanEntry,
    PersistedDescShardEntry, PersistedDescriptorEntry,
    PersistedGraphAliasEntry, PersistedNormFnEntry, PersistedShardEntry,
    RegistryManifestOptions, SubstituteBundleInput, emit_chunk_cargo_toml,
    emit_dispatch_cargo_toml, emit_dispatch_generated_source,
    emit_registry_generated_source, emit_umbrella_cargo_toml,
    transpile_wasm_bundle_incremental, transpile_wasm_bundle_to_safe_rust,
    transpiler_fingerprint_sha256, validate_wasm_for_substitute,
};
use sha2::{Digest, Sha256};

const MANIFEST_BEGIN_MARKER: &str = "// @manifest-v2-begin";
const MANIFEST_END_MARKER: &str = "// @manifest-v2-end";

/// Staged self-hosted bootstrap pass for [`run_generator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BootstrapStage {
    /// Stage 0: assemble pure Stage 0 `.WASM` targets (`Dc 1936`, `f1680`,
    /// `f1683`, and standalone `.WASM` nodes) without interpreting any WASM
    /// or requiring `ctb-wasm-substitutes`.
    SeedRung0,
    /// Stage 1: lower Rung 1 pure-StageL bootstrap compilers/bundlers
    /// (`f1681`, `f1684`) using Stage 0 native `.WASM` substitutes.
    SeedRung1,
    /// Stage 2: lower Rung 2 StageR 3 bootstrap infrastructure (`Dc 1939` and
    /// the `std/formats/dcstring/bundler_entry` `(dcs -> dcs)` exports) using
    /// Stage 0 + Stage 1 native substitutes.
    SeedRung2,
    /// Stage 3 (default): lower all remaining System-graph snapshots, enforce
    /// regression checks, prune orphans, and stamp the head watermark.
    #[default]
    All,
}

impl BootstrapStage {
    const fn staged_input_marker(self) -> &'static str {
        match self {
            Self::SeedRung0 => "staged:seed-rung0",
            Self::SeedRung1 => "staged:seed-rung1",
            Self::SeedRung2 => "staged:seed-rung2",
            Self::All => "",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::SeedRung0 => "seed-rung0",
            Self::SeedRung1 => "seed-rung1",
            Self::SeedRung2 => "seed-rung2",
            Self::All => "all",
        }
    }
}

/// Configuration parsed from CLI flags for [`run_generator`].
#[derive(Debug, Clone, Default)]
pub struct GenerateOptions {
    /// Regenerate all targets even when generator fingerprint and shards match on disk.
    pub force: bool,
    /// Fail instead of writing if any generated file is missing, orphaned, or stale.
    pub check: bool,
    /// Staged bootstrap pass to execute (`All` by default).
    pub stage: BootstrapStage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecordedRevStatus {
    Compiled([u8; 32]),
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersistedGeneratorManifest {
    input_sha256_hex: String,
    codegen_sha256_hex: String,
    watermark_node_id: u128,
    bundle: IncrementalBundleState,
    revisions: BTreeMap<(u128, String), RecordedRevStatus>,
    staged_baseline_revisions: Option<BTreeMap<(u128, String), RecordedRevStatus>>,
}

fn encode_hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn decode_sha256_hex(hex: &str) -> Result<[u8; 32]> {
    ensure!(
        hex.len() == 64,
        "Expected 64-char SHA-256 hex digest, found {} chars",
        hex.len()
    );
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let start = i.saturating_mul(2);
        let end = start.saturating_add(2);
        let pair = hex.get(start..end).context("Hex slice out of bounds")?;
        *slot = u8::from_str_radix(pair, 16)
            .with_context(|| format!("Invalid hex byte '{pair}' in SHA-256"))?;
    }
    Ok(out)
}

fn format_manifest_block(
    bundle: &IncrementalBundleState,
    revisions: &BTreeMap<(u128, String), RecordedRevStatus>,
    staged_baseline: Option<&BTreeMap<(u128, String), RecordedRevStatus>>,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{MANIFEST_BEGIN_MARKER}");
    for shard in &bundle.shards {
        let deps_str = if shard.dep_file_stems.is_empty() {
            "-".to_owned()
        } else {
            shard
                .dep_file_stems
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(",")
        };
        let _ = writeln!(
            out,
            "// @shard {} {} {} {} {} {}",
            shard.chunk_prefix,
            shard.sub_idx,
            shard.file_stem,
            shard.rust_mod_ident,
            encode_hex_lower(&shard.content_sha256),
            deps_str,
        );
    }
    for dshard in &bundle.desc_shards {
        let _ = writeln!(
            out,
            "// @dshard {} {} {} {} {}",
            dshard.chunk_prefix,
            dshard.sub_idx,
            dshard.file_stem,
            dshard.rust_mod_ident,
            encode_hex_lower(&dshard.content_sha256),
        );
    }
    for sig_slug in &bundle.sig_slugs {
        let _ = writeln!(out, "// @sig {sig_slug}");
    }
    for nf in &bundle.norm_fns {
        let _ = writeln!(
            out,
            "// @fn {} {} {} {}",
            encode_hex_lower(&nf.hash),
            nf.rust_mod_ident,
            nf.symbol_name,
            u8::from(nf.has_step),
        );
    }
    for desc in &bundle.descriptors {
        let _ = writeln!(
            out,
            "// @desc {} {} {}",
            encode_hex_lower(&desc.wasm_sha256),
            desc.rust_mod_ident,
            desc.local_desc_idx,
        );
    }
    for alias in &bundle.aliases {
        let _ = writeln!(
            out,
            "// @alias {} {} {} {}",
            alias.rust_mod_ident,
            alias.local_desc_idx,
            alias.target_global_id,
            encode_hex_lower(&alias.revision_sha256),
        );
    }
    for span in &bundle.pin_spans {
        let _ = writeln!(
            out,
            "// @pinspan {} {} {} {} {} {}",
            span.rust_mod_ident,
            span.local_desc_idx,
            span.target_global_id,
            span.abi_kind_tag,
            span.min_pin_node_id,
            span.max_pin_node_id,
        );
    }
    for ((target_gid, rev_hex), status) in revisions {
        match status {
            RecordedRevStatus::Compiled(wasm_sha256) => {
                let _ = writeln!(
                    out,
                    "// @rev {target_gid} {rev_hex} ok:{}",
                    encode_hex_lower(wasm_sha256),
                );
            }
            RecordedRevStatus::Skipped => {
                let _ = writeln!(out, "// @rev {target_gid} {rev_hex} skip");
            }
        }
    }
    if let Some(base_revs) = staged_baseline {
        for ((target_gid, rev_hex), status) in base_revs {
            match status {
                RecordedRevStatus::Compiled(wasm_sha256) => {
                    let _ = writeln!(
                        out,
                        "// @baseline-rev {target_gid} {rev_hex} ok:{}",
                        encode_hex_lower(wasm_sha256),
                    );
                }
                RecordedRevStatus::Skipped => {
                    let _ = writeln!(
                        out,
                        "// @baseline-rev {target_gid} {rev_hex} skip"
                    );
                }
            }
        }
    }
    let _ = writeln!(out, "{MANIFEST_END_MARKER}");
    out
}

fn parse_manifest_from_registry_str(
    content: &str,
) -> Result<Option<PersistedGeneratorManifest>> {
    let mut input_sha256_hex: Option<String> = None;
    let mut codegen_sha256_hex: Option<String> = None;
    let mut watermark_node_id: Option<u128> = None;

    for line in content.lines().take(40) {
        if let Some(rest) = line.strip_prefix("// input-sha256: ") {
            input_sha256_hex = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("// codegen-sha256: ") {
            codegen_sha256_hex = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("// watermark-node-id: ")
            && let Ok(wm) = rest.trim().parse::<u128>()
        {
            watermark_node_id = Some(wm);
        }
    }

    let (Some(input_hex), Some(codegen_hex), Some(wm_id)) =
        (input_sha256_hex, codegen_sha256_hex, watermark_node_id)
    else {
        return Ok(None);
    };

    let mut in_manifest = false;
    let mut found_end = false;
    let mut bundle = IncrementalBundleState::default();
    let mut revisions: BTreeMap<(u128, String), RecordedRevStatus> =
        BTreeMap::new();
    let mut baseline_revs: BTreeMap<(u128, String), RecordedRevStatus> =
        BTreeMap::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == MANIFEST_BEGIN_MARKER {
            in_manifest = true;
            continue;
        }
        if trimmed == MANIFEST_END_MARKER {
            if in_manifest {
                found_end = true;
            }
            break;
        }
        if !in_manifest {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("// @shard ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [
                chunk_prefix,
                sub_idx_s,
                file_stem,
                rust_mod_ident,
                sha_hex,
                deps_s,
            ] = parts.as_slice()
            else {
                return Ok(None);
            };
            let dep_file_stems: BTreeSet<String> = if *deps_s == "-" {
                BTreeSet::new()
            } else {
                deps_s.split(',').map(ToOwned::to_owned).collect()
            };
            bundle.shards.push(PersistedShardEntry {
                chunk_prefix: (*chunk_prefix).to_owned(),
                sub_idx: sub_idx_s.parse::<usize>()?,
                file_stem: (*file_stem).to_owned(),
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                content_sha256: decode_sha256_hex(sha_hex)?,
                dep_file_stems,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @dshard ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [
                chunk_prefix,
                sub_idx_s,
                file_stem,
                rust_mod_ident,
                sha_hex,
            ] = parts.as_slice()
            else {
                return Ok(None);
            };
            bundle.desc_shards.push(PersistedDescShardEntry {
                chunk_prefix: (*chunk_prefix).to_owned(),
                sub_idx: sub_idx_s.parse::<usize>()?,
                file_stem: (*file_stem).to_owned(),
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                content_sha256: decode_sha256_hex(sha_hex)?,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @sig ") {
            let slug = rest.trim();
            ensure!(
                !slug.is_empty(),
                "Empty @sig line in registry.generated.rs"
            );
            bundle.sig_slugs.insert(slug.to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("// @fn ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [hash_hex, rust_mod_ident, symbol_name, has_step_s] =
                parts.as_slice()
            else {
                bail!("Malformed @fn line in registry.generated.rs");
            };
            let has_step = match *has_step_s {
                "0" => false,
                "1" => true,
                other => bail!(
                    "Invalid @fn step flag '{other}' in registry.generated.rs"
                ),
            };
            bundle.norm_fns.push(PersistedNormFnEntry {
                hash: decode_sha256_hex(hash_hex)?,
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                symbol_name: (*symbol_name).to_owned(),
                has_step,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @desc ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [wasm_hex, rust_mod_ident, desc_idx_s] = parts.as_slice()
            else {
                bail!("Malformed @desc line in registry.generated.rs");
            };
            bundle.descriptors.push(PersistedDescriptorEntry {
                wasm_sha256: decode_sha256_hex(wasm_hex)?,
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                local_desc_idx: desc_idx_s.parse::<usize>()?,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @alias ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [rust_mod_ident, desc_idx_s, tid_s, rev_hex] = parts.as_slice()
            else {
                bail!("Malformed @alias line in registry.generated.rs");
            };
            bundle.aliases.push(PersistedGraphAliasEntry {
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                local_desc_idx: desc_idx_s.parse::<usize>()?,
                target_global_id: tid_s.parse::<u128>()?,
                revision_sha256: decode_sha256_hex(rev_hex)?,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @pinspan ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [
                rust_mod_ident,
                desc_idx_s,
                tid_s,
                kind_tag_s,
                min_pin_s,
                max_pin_s,
            ] = parts.as_slice()
            else {
                bail!("Malformed @pinspan line in registry.generated.rs");
            };
            bundle.pin_spans.push(PersistedBundledPinSpanEntry {
                rust_mod_ident: (*rust_mod_ident).to_owned(),
                local_desc_idx: desc_idx_s.parse::<usize>()?,
                target_global_id: tid_s.parse::<u128>()?,
                abi_kind_tag: kind_tag_s.parse::<u8>()?,
                min_pin_node_id: min_pin_s.parse::<u128>()?,
                max_pin_node_id: max_pin_s.parse::<u128>()?,
            });
        } else if let Some(rest) = trimmed.strip_prefix("// @rev ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [tid_s, rev_hex, status_s] = parts.as_slice() else {
                bail!("Malformed @rev line in registry.generated.rs");
            };
            let _ = decode_sha256_hex(rev_hex)?;
            let status = if *status_s == "skip" {
                RecordedRevStatus::Skipped
            } else if let Some(wasm_hex) = status_s.strip_prefix("ok:") {
                RecordedRevStatus::Compiled(decode_sha256_hex(wasm_hex)?)
            } else {
                bail!(
                    "Unknown @rev status '{status_s}' in registry.generated.rs"
                );
            };
            revisions.insert(
                (tid_s.parse::<u128>()?, (*rev_hex).to_owned()),
                status,
            );
        } else if let Some(rest) = trimmed.strip_prefix("// @baseline-rev ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [tid_s, rev_hex, status_s] = parts.as_slice() else {
                bail!("Malformed @baseline-rev line in registry.generated.rs");
            };
            let _ = decode_sha256_hex(rev_hex)?;
            let status = if *status_s == "skip" {
                RecordedRevStatus::Skipped
            } else if let Some(wasm_hex) = status_s.strip_prefix("ok:") {
                RecordedRevStatus::Compiled(decode_sha256_hex(wasm_hex)?)
            } else {
                bail!(
                    "Unknown @baseline-rev status '{status_s}' in registry.generated.rs"
                );
            };
            baseline_revs.insert(
                (tid_s.parse::<u128>()?, (*rev_hex).to_owned()),
                status,
            );
        }
    }

    if !found_end
        || (!input_hex.starts_with("staged:")
            && bundle.shards.is_empty()
            && bundle.desc_shards.is_empty())
    {
        return Ok(None);
    }

    Ok(Some(PersistedGeneratorManifest {
        input_sha256_hex: input_hex,
        codegen_sha256_hex: codegen_hex,
        watermark_node_id: wm_id,
        bundle,
        revisions,
        staged_baseline_revisions: (!baseline_revs.is_empty())
            .then_some(baseline_revs),
    }))
}

fn parse_revisions_from_any_manifest_str(
    content: &str,
) -> Option<BTreeMap<(u128, String), RecordedRevStatus>> {
    let mut revisions: BTreeMap<(u128, String), RecordedRevStatus> =
        BTreeMap::new();
    for line in content.lines() {
        let Some(rest) = line.trim().strip_prefix("// @rev ") else {
            continue;
        };
        let parts: Vec<&str> = rest.split_whitespace().collect();
        let [tid_s, rev_hex, status_s] = parts.as_slice() else {
            continue;
        };
        let Ok(tid) = tid_s.parse::<u128>() else {
            continue;
        };
        if decode_sha256_hex(rev_hex).is_err() {
            continue;
        }
        let status = if *status_s == "skip" {
            RecordedRevStatus::Skipped
        } else if let Some(wasm_hex) = status_s.strip_prefix("ok:")
            && let Ok(sha) = decode_sha256_hex(wasm_hex)
        {
            RecordedRevStatus::Compiled(sha)
        } else {
            continue;
        };
        revisions.insert((tid, (*rev_hex).to_owned()), status);
    }
    if revisions.is_empty() {
        None
    } else {
        Some(revisions)
    }
}

fn expected_files_for_bundle(bundle: &IncrementalBundleState) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    files.insert("Cargo.toml".to_owned());
    files.insert("registry.generated.rs".to_owned());
    files.insert("dispatch/Cargo.toml".to_owned());
    files.insert("dispatch/dispatch.generated.rs".to_owned());
    for shard in &bundle.shards {
        files.insert(format!("chunks/{}/Cargo.toml", shard.file_stem));
        files.insert(format!("chunks/{}/chunk.generated.rs", shard.file_stem));
    }
    for dshard in &bundle.desc_shards {
        files.insert(format!("descriptors/{}.generated.rs", dshard.file_stem));
    }
    files
}

fn verify_disk_shards_intact(
    out_dir: &Path,
    bundle: &IncrementalBundleState,
) -> Result<()> {
    for shard in &bundle.shards {
        let rs_rel = format!("chunks/{}/chunk.generated.rs", shard.file_stem);
        let rs_path = out_dir.join(&rs_rel);
        let bytes = fs::read(&rs_path).with_context(|| {
            format!("Missing generated substitute shard {}", rs_path.display())
        })?;
        let actual_sha: [u8; 32] = Sha256::digest(&bytes).into();
        ensure!(
            actual_sha == shard.content_sha256,
            "Generated substitute shard {} content hash mismatch on disk",
            rs_path.display()
        );
        let toml_rel = format!("chunks/{}/Cargo.toml", shard.file_stem);
        let toml_path = out_dir.join(&toml_rel);
        let actual_toml = fs::read_to_string(&toml_path).with_context(|| {
            format!("Missing generated shard manifest {}", toml_path.display())
        })?;
        let expected_toml =
            emit_chunk_cargo_toml(&shard.file_stem, &shard.dep_file_stems);
        ensure!(
            actual_toml == expected_toml,
            "Generated shard manifest {} is out of date",
            toml_path.display()
        );
    }
    for dshard in &bundle.desc_shards {
        let desc_rel = format!("descriptors/{}.generated.rs", dshard.file_stem);
        let desc_path = out_dir.join(&desc_rel);
        let bytes = fs::read(&desc_path).with_context(|| {
            format!(
                "Missing generated substitute descriptor file {}",
                desc_path.display()
            )
        })?;
        let actual_sha: [u8; 32] = Sha256::digest(&bytes).into();
        ensure!(
            actual_sha == dshard.content_sha256,
            "Generated substitute descriptor file {} content hash mismatch on disk",
            desc_path.display()
        );
    }
    Ok(())
}

fn render_registry_with_manifest(
    bundle: &IncrementalBundleState,
    revisions: &BTreeMap<(u128, String), RecordedRevStatus>,
    staged_baseline: Option<&BTreeMap<(u128, String), RecordedRevStatus>>,
    bundle_hex: &str,
    codegen_hex: &str,
    watermark_node_id: u128,
) -> Result<String> {
    let manifest_block =
        format_manifest_block(bundle, revisions, staged_baseline);
    emit_registry_generated_source(
        bundle,
        &RegistryManifestOptions {
            input_sha256_hex: Some(bundle_hex),
            codegen_sha256_hex: Some(codegen_hex),
            watermark_node_id: Some(watermark_node_id),
            trailing_manifest_block: Some(&manifest_block),
        },
    )
}

fn merge_bundled_pin_spans_into_bundle(
    state: &mut IncrementalBundleState,
    ordered_nodes: &[LedgerNode],
    since_wm: Option<u128>,
    head_watermark_id: u128,
    discovered_snaps: &[GraphWasmSubstituteSnapshot],
    revisions: &BTreeMap<(u128, String), RecordedRevStatus>,
) {
    let mut desc_by_wasm: BTreeMap<[u8; 32], (String, usize)> = BTreeMap::new();
    for desc in &state.descriptors {
        desc_by_wasm.insert(
            desc.wasm_sha256,
            (desc.rust_mod_ident.clone(), desc.local_desc_idx),
        );
    }

    let mut raw_spans: Vec<PersistedBundledPinSpanEntry> =
        state.pin_spans.clone();
    if let Some(prev_wm) = since_wm {
        let tail_cap = first_code_event_node_id_after(ordered_nodes, prev_wm)
            .map_or(head_watermark_id, |ev| ev.saturating_sub(1))
            .max(prev_wm)
            .min(head_watermark_id);
        for span in &mut raw_spans {
            if span.max_pin_node_id == prev_wm {
                span.max_pin_node_id = tail_cap;
            }
        }
    }

    for snap in discovered_snaps {
        let key = (snap.target.global_id, snap.revision_sha256_hex.clone());
        let Some(RecordedRevStatus::Compiled(wasm_sha256)) =
            revisions.get(&key)
        else {
            continue;
        };
        let Some((rust_mod_ident, local_desc_idx)) =
            desc_by_wasm.get(wasm_sha256)
        else {
            continue;
        };
        let abi_kind_tag = snap.target.kind.abi_kind_tag();
        for &(min_pin_node_id, max_pin_node_id) in &snap.active_pin_spans {
            raw_spans.push(PersistedBundledPinSpanEntry {
                rust_mod_ident: rust_mod_ident.clone(),
                local_desc_idx: *local_desc_idx,
                target_global_id: snap.target.global_id,
                abi_kind_tag,
                min_pin_node_id,
                max_pin_node_id,
            });
        }
    }

    raw_spans.sort_by(|a, b| {
        a.target_global_id
            .cmp(&b.target_global_id)
            .then_with(|| a.abi_kind_tag.cmp(&b.abi_kind_tag))
            .then_with(|| a.min_pin_node_id.cmp(&b.min_pin_node_id))
            .then_with(|| a.max_pin_node_id.cmp(&b.max_pin_node_id))
            .then_with(|| a.rust_mod_ident.cmp(&b.rust_mod_ident))
            .then_with(|| a.local_desc_idx.cmp(&b.local_desc_idx))
    });

    let mut coalesced: Vec<PersistedBundledPinSpanEntry> =
        Vec::with_capacity(raw_spans.len());
    for entry in raw_spans {
        if let Some(last) = coalesced.last_mut()
            && last.target_global_id == entry.target_global_id
            && last.abi_kind_tag == entry.abi_kind_tag
            && last.rust_mod_ident == entry.rust_mod_ident
            && last.local_desc_idx == entry.local_desc_idx
            && entry.min_pin_node_id <= last.max_pin_node_id.saturating_add(1)
        {
            last.max_pin_node_id =
                last.max_pin_node_id.max(entry.max_pin_node_id);
        } else {
            coalesced.push(entry);
        }
    }
    state.pin_spans = coalesced;
}

fn is_rung0_bootstrap_target(target: &SystemWasmSubstituteTarget) -> bool {
    matches!(
        target.kind,
        SystemWasmSubstituteTargetKind::SupervisorKernel
            | SystemWasmSubstituteTargetKind::StandaloneWasm
            | SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { .. }
            | SystemWasmSubstituteTargetKind::WasmConverter { .. }
    )
}

fn is_rung1_only_bootstrap_target(target: &SystemWasmSubstituteTarget) -> bool {
    use ctb_utilities::format_id::FormatId;

    FormatId::StageR3ToStageL3.dc_id() == Some(target.global_id)
        || FormatId::BundleStageRBootstrap.dc_id() == Some(target.global_id)
}

fn is_rung1_bootstrap_target(target: &SystemWasmSubstituteTarget) -> bool {
    is_rung0_bootstrap_target(target) || is_rung1_only_bootstrap_target(target)
}

fn collect_primary_bundler_gids_from_sg(
    sg: &SeedGraphIndex,
    gids: &mut BTreeSet<u128>,
) -> bool {
    let Ok(exports) = sg.resolve_stagel_namespace_exports(&[
        String::from("std"),
        String::from("formats"),
        String::from("dcstring"),
        String::from("bundler_entry"),
    ]) else {
        return false;
    };
    let mut found_all = true;
    for sym in [
        "bundleModuleForWasmConverterDcs",
        "bundleModuleDepsDcs",
        "bundleRoutineEntryForWasmDcs",
    ] {
        if let Some(sh) = exports.get(sym).and_then(|v| v.first())
            && let Ok(gid) = sh.to_global_id()
        {
            gids.insert(gid);
        } else {
            found_all = false;
        }
    }
    found_all
}

fn resolve_rung2_bootstrap_target_gids(
    ordered_nodes: &[LedgerNode],
) -> BTreeSet<u128> {
    let mut gids = BTreeSet::new();
    gids.insert(
        ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128(),
    );
    if let Ok(shared_sg) = SeedGraphIndex::shared()
        && collect_primary_bundler_gids_from_sg(shared_sg, &mut gids)
        && ordered_nodes
            .last()
            .is_some_and(|n| Some(n.id) == shared_sg.system_block_most_recent_node_id())
    {
        return gids;
    }
    if let Some(last) = ordered_nodes.last() {
        let sg = SeedGraphIndex::from_bundled_nodes_at_most_recent(
            ordered_nodes.to_vec(),
            last.id,
        );
        let _ = collect_primary_bundler_gids_from_sg(&sg, &mut gids);
    }
    gids
}

fn stage_includes_target(
    stage: BootstrapStage,
    prior_input_marker: Option<&str>,
    target: &SystemWasmSubstituteTarget,
    rung2_gids: &BTreeSet<u128>,
) -> bool {
    match stage {
        BootstrapStage::SeedRung0 => is_rung0_bootstrap_target(target),
        BootstrapStage::SeedRung1 => {
            if prior_input_marker == Some("staged:seed-rung0") {
                is_rung1_only_bootstrap_target(target)
            } else {
                is_rung1_bootstrap_target(target)
            }
        }
        BootstrapStage::SeedRung2 => {
            if prior_input_marker == Some("staged:seed-rung1") {
                rung2_gids.contains(&target.global_id)
            } else if prior_input_marker == Some("staged:seed-rung0") {
                is_rung1_only_bootstrap_target(target)
                    || rung2_gids.contains(&target.global_id)
            } else {
                is_rung1_bootstrap_target(target)
                    || rung2_gids.contains(&target.global_id)
            }
        }
        BootstrapStage::All => {
            if prior_input_marker == Some("staged:seed-rung2") {
                !is_rung1_bootstrap_target(target)
                    && !rung2_gids.contains(&target.global_id)
            } else if prior_input_marker == Some("staged:seed-rung1") {
                !is_rung1_bootstrap_target(target)
            } else if prior_input_marker == Some("staged:seed-rung0") {
                !is_rung0_bootstrap_target(target)
            } else {
                true
            }
        }
    }
}

fn substitutes_output_dir(repo_root: &Path) -> PathBuf {
    repo_root
        .join("src")
        .join("formats")
        .join("wasm_substitutes")
}

fn collect_generated_files_recursive(
    base_dir: &Path,
    dir: &Path,
    files: &mut BTreeSet<String>,
) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    let entries = fs::read_dir(dir).with_context(|| {
        format!(
            "Failed to read substitute output directory {}",
            dir.display()
        )
    })?;
    for entry_res in entries {
        let entry = entry_res?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            let name_os = entry.file_name();
            if name_os == "target" {
                continue;
            }
            collect_generated_files_recursive(base_dir, &path, files)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let Ok(rel) = path.strip_prefix(base_dir) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if rel_str.ends_with(".generated.rs")
            || rel_str == "Cargo.toml"
            || rel_str.ends_with("/Cargo.toml")
        {
            files.insert(rel_str);
        }
    }
    Ok(())
}

fn list_disk_generated_rs_files(out_dir: &Path) -> Result<BTreeSet<String>> {
    let mut files = BTreeSet::new();
    collect_generated_files_recursive(out_dir, out_dir, &mut files)?;
    Ok(files)
}

fn prune_empty_chunk_dirs(out_dir: &Path) -> Result<()> {
    let chunks_dir = out_dir.join("chunks");
    if !chunks_dir.is_dir() {
        return Ok(());
    }
    for entry_res in fs::read_dir(&chunks_dir)? {
        let entry = entry_res?;
        let path = entry.path();
        if path.is_dir() && fs::read_dir(&path)?.next().is_none() {
            fs::remove_dir(&path).with_context(|| {
                format!(
                    "Failed to remove empty orphaned shard directory {}",
                    path.display()
                )
            })?;
        }
    }
    Ok(())
}

fn write_atomic(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create directory {}", parent.display())
        })?;
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .with_context(|| format!("Invalid target path {}", path.display()))?;
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp"));
    fs::write(&tmp_path, content.as_bytes()).with_context(|| {
        format!("Failed to write temporary file {}", tmp_path.display())
    })?;
    fs::rename(&tmp_path, path).with_context(|| {
        format!(
            "Failed to move {} into {}",
            tmp_path.display(),
            path.display()
        )
    })?;
    Ok(())
}

/// Resolves the repository root from the crate's compile-time manifest directory.
#[must_use]
pub fn default_repo_root() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Reason for fallback: manifest dir is always `src/formats/wasm_substitutes_gen`.
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .unwrap_or(manifest_dir)
        .to_path_buf()
}

fn wasm_compiler_fingerprint_sha256() -> [u8; 32] {
    // Kept independent of `SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION` so widening
    // target-discovery rules (`codegen_fingerprint_sha256`) reuses already-compiled
    // `(target_gid, revision_sha256)` `.wasmcache` entries on disk.
    const COMPILER_CACHE_EPOCH: u32 = 4;
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-wasm-substitute-compiler-v4");
    hasher.update(COMPILER_CACHE_EPOCH.to_le_bytes());
    hasher.finalize().into()
}

fn codegen_fingerprint_sha256(transpiler_digest: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-wasm-substitute-codegen-v10");
    hasher.update(SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION.to_le_bytes());
    hasher.update(include_bytes!("wasm_substitutes_gen.rs"));
    hasher.update(transpiler_digest);
    hasher.finalize().into()
}

/// Reads the highest allocated System-graph node ID from the highest `.ctbnodes`
/// chunk file in `assets/data/graph/` (checking the highest numeric prefix
/// subdirectory first if present, otherwise top-level `assets/data/graph/`).
///
/// Because the System graph is unconditionally append-only (prefix-immutable),
/// the highest allocated node ID uniquely identifies the complete graph state.
fn read_graph_head_watermark_node_id(repo_root: &Path) -> Result<u128> {
    let graph_dir = repo_root.join("assets").join("data").join("graph");
    let entries = fs::read_dir(&graph_dir).with_context(|| {
        format!("Failed to read graph directory {}", graph_dir.display())
    })?;
    let mut max_root_chunk: Option<(u128, PathBuf)> = None;
    let mut max_subdir: Option<(u128, PathBuf)> = None;
    for entry_res in entries {
        let entry = entry_res?;
        let file_type = entry.file_type()?;
        let name_os = entry.file_name();
        let Some(name) = name_os.to_str() else {
            continue;
        };
        if file_type.is_file() {
            if let Some(start_id) =
                ctb_formats_dcdata::ctbnbdl::parse_chunk_filename_start_id(name)
                && max_root_chunk
                    .as_ref()
                    .is_none_or(|(cur, _)| start_id > *cur)
            {
                max_root_chunk = Some((start_id, entry.path()));
            }
        } else if file_type.is_dir()
            && ctb_formats_dcdata::ctbnbdl::is_chunk_prefix_subdir_name(name)
        {
            let digits: String = name.chars().filter(|&c| c != '_').collect();
            if let Ok(prefix_num) = digits.parse::<u128>()
                && max_subdir.as_ref().is_none_or(|(cur, _)| prefix_num > *cur)
            {
                max_subdir = Some((prefix_num, entry.path()));
            }
        }
    }

    let mut max_sub_chunk: Option<(u128, PathBuf)> = None;
    if let Some((_, sub_path)) = max_subdir {
        for sub_res in fs::read_dir(&sub_path).with_context(|| {
            format!(
                "Failed to read graph shard subdirectory {}",
                sub_path.display()
            )
        })? {
            let sub = sub_res?;
            if !sub.file_type()?.is_file() {
                continue;
            }
            let sub_name_os = sub.file_name();
            let Some(sub_name) = sub_name_os.to_str() else {
                continue;
            };
            if let Some(start_id) =
                ctb_formats_dcdata::ctbnbdl::parse_chunk_filename_start_id(
                    sub_name,
                )
                && max_sub_chunk
                    .as_ref()
                    .is_none_or(|(cur, _)| start_id > *cur)
            {
                max_sub_chunk = Some((start_id, sub.path()));
            }
        }
    }

    let best = match (max_sub_chunk, max_root_chunk) {
        (Some(sub), Some(root)) => {
            if sub.0 >= root.0 {
                Some(sub.1)
            } else {
                Some(root.1)
            }
        }
        (Some(sub), None) => Some(sub.1),
        (None, Some(root)) => Some(root.1),
        (None, None) => None,
    };
    let chunk_path = best.with_context(|| {
        format!("No .ctbnodes files found in {}", graph_dir.display())
    })?;
    let text = fs::read_to_string(&chunk_path).with_context(|| {
        format!("Failed to read tail chunk {}", chunk_path.display())
    })?;
    for line in text.lines().rev() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('l')
            && let Some((id_str, _)) = rest.split_once(':')
            && let Ok(id) = id_str.parse::<u128>()
        {
            return Ok(id);
        }
    }
    bail!(
        "No allocated l<id>: node line found in tail chunk {}",
        chunk_path.display()
    )
}

fn compute_bundle_state_hash(
    codegen_digest: &[u8; 32],
    head_watermark_id: u128,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-wasm-substitute-state-v10");
    hasher.update(codegen_digest);
    hasher.update(head_watermark_id.to_le_bytes());
    hasher.finalize().into()
}

fn hash_snapshot_wasm_cache_key(
    compiler_digest: &[u8; 32],
    snap: &GraphWasmSubstituteSnapshot,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-wasm-snap-cache-v2");
    hasher.update(compiler_digest);
    hasher.update(snap.pin_node_id.to_le_bytes());
    hasher.update(snap.target.global_id.to_le_bytes());
    hasher.update(snap.target.subject.to_string().as_bytes());
    hasher.update([0u8]);
    hasher.update(snap.revision_sha256_hex.as_bytes());
    hasher.update([0u8]);
    match &snap.target.kind {
        SystemWasmSubstituteTargetKind::SupervisorKernel => {
            hasher.update([0u8]);
        }
        SystemWasmSubstituteTargetKind::StandaloneWasm => {
            hasher.update([1u8]);
        }
        SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { node_id } => {
            hasher.update([2u8]);
            hasher.update(node_id.to_le_bytes());
        }
        SystemWasmSubstituteTargetKind::WasmConverter { src, dst } => {
            hasher.update([3u8]);
            hasher.update(src.to_string().as_bytes());
            hasher.update([0u8]);
            hasher.update(dst.to_string().as_bytes());
        }
        SystemWasmSubstituteTargetKind::StageLConverter { src, dst } => {
            hasher.update([4u8]);
            hasher.update(src.to_string().as_bytes());
            hasher.update([0u8]);
            hasher.update(dst.to_string().as_bytes());
        }
        SystemWasmSubstituteTargetKind::StageRConverter { src, dst } => {
            hasher.update([5u8]);
            hasher.update(src.to_string().as_bytes());
            hasher.update([0u8]);
            hasher.update(dst.to_string().as_bytes());
        }
        SystemWasmSubstituteTargetKind::StageLRoutineBytes => {
            hasher.update([6u8]);
        }
        SystemWasmSubstituteTargetKind::StageLRoutineDcs => {
            hasher.update([7u8]);
        }
        SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
            hasher.update([8u8]);
        }
        SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
            hasher.update([9u8]);
        }
    }
    let digest: [u8; 32] = hasher.finalize().into();
    encode_hex_lower(&digest)
}

fn compile_or_load_cached_snapshot_wasm(
    ordered_nodes: &[LedgerNode],
    snap: &GraphWasmSubstituteSnapshot,
    compiler_digest: &[u8; 32],
    read_cache_dir: Option<&Path>,
    write_cache_dir: Option<&Path>,
    resolver_cache: &mut BTreeMap<
        u128,
        Option<std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    >,
) -> Result<Option<Vec<u8>>> {
    let key_hex = hash_snapshot_wasm_cache_key(compiler_digest, snap);
    if let Some(dir) = read_cache_dir {
        let path = dir.join(format!("{key_hex}.wasmcache"));
        if let Ok(raw) = fs::read(&path)
            && let Some((&tag, rest)) = raw.split_first()
        {
            match tag {
                0 => return Ok(None),
                1 => return Ok(Some(rest.to_vec())),
                _ => {}
            }
        }
    }

    let compiled =
        ctb_formats_dcstring::converters::wasm::compile_graph_substitute_snapshot_wasm_bytes_with_cache(
            ordered_nodes,
            snap,
            resolver_cache,
        )?;

    if let Some(dir) = write_cache_dir {
        let path = dir.join(format!("{key_hex}.wasmcache"));
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        // Reason for fallback: `None` cache entries validly encode as a single `0x00` tag byte with zero payload bytes.
        let mut encoded = Vec::with_capacity(
            compiled.as_ref().map_or(1, |b| b.len().saturating_add(1)),
        );
        match &compiled {
            None => encoded.push(0u8),
            Some(bytes) => {
                encoded.push(1u8);
                encoded.extend_from_slice(bytes);
            }
        }
        let tmp_path = path
            .with_extension(format!("wasmcache.{}.tmp", std::process::id()));
        if fs::write(&tmp_path, &encoded).is_ok() {
            let _ = fs::rename(&tmp_path, &path);
        }
    }

    Ok(compiled)
}

struct LoweredSnapshotBatch {
    compiled: Vec<(String, String, Vec<u8>, (u128, [u8; 32]))>,
    rev_updates: BTreeMap<(u128, String), RecordedRevStatus>,
}

fn lower_snapshots_parallel(
    ordered_nodes: &[LedgerNode],
    snapshots: &[GraphWasmSubstituteSnapshot],
    compiler_digest: &[u8; 32],
    read_cache_dir: Option<&Path>,
    write_cache_dir: Option<&Path>,
) -> Result<LoweredSnapshotBatch> {
    if snapshots.is_empty() {
        return Ok(LoweredSnapshotBatch {
            compiled: Vec::new(),
            rev_updates: BTreeMap::new(),
        });
    }

    // Reason for fallback: Default to 4 worker threads when host parallelism cannot be queried.
    let worker_count = std::thread::available_parallelism()
        .map(NonZeroUsize::get)
        .unwrap_or(4)
        .min(8)
        .min(snapshots.len())
        .max(1);
    let chunk_size = snapshots
        .len()
        .saturating_add(worker_count.saturating_sub(1))
        .checked_div(worker_count)
        // Reason for fallback: worker_count >= 1 above so checked_div never divides by zero.
        .unwrap_or(snapshots.len())
        .max(1);

    let lowered_batches: Vec<Result<Vec<(usize, Option<Vec<u8>>)>>> =
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for (batch_idx, batch) in snapshots.chunks(chunk_size).enumerate() {
                let base_idx = batch_idx.saturating_mul(chunk_size);
                handles.push(scope.spawn(move || {
                    let mut out = Vec::with_capacity(batch.len());
                    let mut resolver_cache = BTreeMap::new();
                    for (offset, snap) in batch.iter().enumerate() {
                        let wasm_opt = compile_or_load_cached_snapshot_wasm(
                            ordered_nodes,
                            snap,
                            compiler_digest,
                            read_cache_dir,
                            write_cache_dir,
                            &mut resolver_cache,
                        )?;
                        out.push((base_idx.saturating_add(offset), wasm_opt));
                    }
                    Ok(out)
                }));
            }
            let mut results = Vec::with_capacity(handles.len());
            for handle in handles {
                let batch_res = handle.join().map_err(|_| {
                    anyhow::anyhow!(
                        "Worker thread panicked during WASM snapshot lowering"
                    )
                })?;
                results.push(batch_res);
            }
            Ok::<_, anyhow::Error>(results)
        })?;

    let mut compiled = Vec::with_capacity(snapshots.len());
    let mut rev_updates: BTreeMap<(u128, String), RecordedRevStatus> =
        BTreeMap::new();

    for batch_res in lowered_batches {
        for (snap_idx, wasm_opt) in batch_res? {
            let snap = snapshots
                .get(snap_idx)
                .context("Snapshot index out of bounds")?;
            let rev_key =
                (snap.target.global_id, snap.revision_sha256_hex.clone());
            let Some(wasm_bytes) = wasm_opt else {
                rev_updates.insert(rev_key, RecordedRevStatus::Skipped);
                continue;
            };
            let label = format!(
                "{}/{}@l{}",
                snap.target.chunk_prefix, snap.target.subject, snap.pin_node_id
            );
            if !snap.is_head
                && let Err(err) =
                    validate_wasm_for_substitute(&label, &wasm_bytes)
            {
                warn_fmt!(
                    "Skipping non-entry or unsupported historical WASM snapshot {label}: {err:#}"
                );
                rev_updates.insert(rev_key, RecordedRevStatus::Skipped);
                continue;
            }
            let wasm_sha256: [u8; 32] = Sha256::digest(&wasm_bytes).into();
            rev_updates
                .insert(rev_key, RecordedRevStatus::Compiled(wasm_sha256));
            let rev_bytes = decode_sha256_hex(&snap.revision_sha256_hex)?;
            compiled.push((
                snap.target.chunk_prefix.clone(),
                label,
                wasm_bytes,
                (snap.target.global_id, rev_bytes),
            ));
        }
    }

    Ok(LoweredSnapshotBatch {
        compiled,
        rev_updates,
    })
}

/// Discovers, lowers, and transpiles all runnable WebAssembly snapshots present
/// across an arbitrary [`LedgerNode`] slice into uniform `.ctbnodes`-prefixed
/// safe-Rust files plus `registry.generated.rs`.
///
/// # Errors
/// Returns an error if snapshot discovery fails, if any active snapshot fails
/// lowering, or if WASM-to-safe-Rust transpilation fails.
pub fn generate_substitutes_for_nodes(
    nodes: &[LedgerNode],
    input_sha256_hex: Option<&str>,
) -> Result<(BTreeMap<String, String>, usize)> {
    let mut ordered_nodes: Vec<LedgerNode> = nodes.to_vec();
    ordered_nodes.sort_by_key(|n| n.id);
    let snapshots = discover_graph_wasm_substitute_snapshots(&ordered_nodes)?;
    ensure!(
        !snapshots.is_empty(),
        "No runnable WASM substitute snapshots discovered in supplied LedgerNode slice"
    );
    let compiler_digest = wasm_compiler_fingerprint_sha256();
    let lowered = lower_snapshots_parallel(
        &ordered_nodes,
        &snapshots,
        &compiler_digest,
        None,
        None,
    )?;
    ensure!(
        !lowered.compiled.is_empty(),
        "Zero snapshots compiled to WASM across discovered substitute snapshots"
    );
    let bundle_inputs: Vec<SubstituteBundleInput<'_>> = lowered
        .compiled
        .iter()
        .map(|(chunk_prefix, label, wasm_bytes, graph_target)| {
            SubstituteBundleInput {
                chunk_prefix: chunk_prefix.as_str(),
                label: label.as_str(),
                wasm_bytes: wasm_bytes.as_slice(),
                graph_target: Some(*graph_target),
            }
        })
        .collect();
    let compiled_count = bundle_inputs.len();
    let files =
        transpile_wasm_bundle_to_safe_rust(&bundle_inputs, input_sha256_hex)?;
    Ok((files, compiled_count))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncMode {
    VerifiedClean,
    UpToDate,
    Incremental,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SyncOutcome {
    mode: SyncMode,
    newly_compiled_snapshots: usize,
    updated_files: usize,
}

/// Content SHA-256 of the single pre-StageR Stage 0 `.WASM` literal-unescaper
/// snapshot (`l8589979096` at `l8589979098`), which exported `_start` rather
/// than `"step"` or `"main"` and is executed via TinyWASM rather than the
/// `"step"`/`"main"` native substitute ABI.
const PRE_STAGER_DC_2608_STAGE0_START_REV_HEX: &str =
    "7ef270f3480cdd7a5b741377c2f52113af5b4f1b9f607b15aa1383e798114730";
/// Content SHA-256 of the genuinely broken WIP `Dc 2608` snapshot at
/// `l8589995915` (commits `0c62a50a4`..`8853f856e` on `2026-11-21`, superseded
/// in the next commit `fe9d129bf` at `l8589997484`), where `dc:260` interned
/// its trailing `[Dc 260, Dc 261]` into `l8589994151` and could not decode.
const BROKEN_WIP_8853F856E_DC_2608_REV_HEX: &str =
    "d609d8d964d84be3f3bcb6fb3f8ee505e4931c888880704c9c3df358b7220ffa";
const LEGACY_BROKEN_WIP_8853F856E_DC_2608_REV_HEX: &str =
    "c8bf5eff930c15ba19169a8e2b8491ed914c47838d64e6f0bd395ad25d89850a";
const RETIRED_REPAIRED_8853F856E_DC_2608_REV_HEX: &str =
    "9e9ca95fa341718b313425ece1046395cc5e75ad53b1e6bcf7398e237892ecbd";
const FIRST_STAGER_DC_2608_PIN_NODE_ID: u128 = 8_589_993_123;

fn is_known_non_runnable_dc_2608_rev(rev_hex: &str) -> bool {
    rev_hex == PRE_STAGER_DC_2608_STAGE0_START_REV_HEX
        || rev_hex == BROKEN_WIP_8853F856E_DC_2608_REV_HEX
        || rev_hex == LEGACY_BROKEN_WIP_8853F856E_DC_2608_REV_HEX
}

fn enforce_no_substitute_regressions(
    baseline: Option<&BTreeMap<(u128, String), RecordedRevStatus>>,
    updated: &BTreeMap<(u128, String), RecordedRevStatus>,
    evaluated_snapshots: &[GraphWasmSubstituteSnapshot],
    is_full_regen: bool,
) -> Result<()> {
    let dc_2608_gid = ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM.0;
    for snap in evaluated_snapshots {
        if snap.target.global_id == dc_2608_gid
            && snap.pin_node_id >= FIRST_STAGER_DC_2608_PIN_NODE_ID
            && !is_known_non_runnable_dc_2608_rev(&snap.revision_sha256_hex)
        {
            let key =
                (snap.target.global_id, snap.revision_sha256_hex.clone());
            if !matches!(updated.get(&key), Some(RecordedRevStatus::Compiled(_)))
            {
                bail!(
                    "Substitute regression: StageR Dc 2608 (Convert Dc string to WASM, l{dc_2608_gid}) snapshot at pin l{} (rev {}) failed to compile (`skip`)",
                    snap.pin_node_id,
                    snap.revision_sha256_hex,
                );
            }
        }
    }
    for ((target_gid, rev_hex), status) in updated {
        if *target_gid == dc_2608_gid
            && !is_known_non_runnable_dc_2608_rev(rev_hex)
            && !matches!(status, RecordedRevStatus::Compiled(_))
        {
            bail!(
                "Substitute regression: Dc 2608 (Convert Dc string to WASM, l{target_gid}) revision {rev_hex} failed to compile (`skip`)"
            );
        }
    }
    if let Some(prev_map) = baseline {
        let mut prev_compiled_by_target: BTreeMap<u128, usize> = BTreeMap::new();
        let mut new_compiled_by_target: BTreeMap<u128, usize> = BTreeMap::new();
        for ((target_gid, _), status) in updated {
            if matches!(status, RecordedRevStatus::Compiled(_)) {
                let slot = new_compiled_by_target.entry(*target_gid).or_insert(0);
                *slot = slot.saturating_add(1);
            }
        }
        for ((target_gid, rev_hex), prev_status) in prev_map {
            if *target_gid == dc_2608_gid
                && (rev_hex == BROKEN_WIP_8853F856E_DC_2608_REV_HEX
                    || rev_hex == LEGACY_BROKEN_WIP_8853F856E_DC_2608_REV_HEX
                    || rev_hex == RETIRED_REPAIRED_8853F856E_DC_2608_REV_HEX)
            {
                continue;
            }
            if let RecordedRevStatus::Compiled(prev_sha) = prev_status {
                let slot = prev_compiled_by_target.entry(*target_gid).or_insert(0);
                *slot = slot.saturating_add(1);
                match updated.get(&(*target_gid, rev_hex.clone())) {
                    Some(RecordedRevStatus::Compiled(_)) => {}
                    Some(RecordedRevStatus::Skipped) => {
                        bail!(
                            "Substitute regression: previously compiled target l{target_gid} @ {rev_hex} (ok:{}) regressed to `skip`",
                            encode_hex_lower(prev_sha),
                        );
                    }
                    None if !is_full_regen => {
                        bail!(
                            "Substitute regression: previously compiled target l{target_gid} @ {rev_hex} (ok:{}) disappeared from discovered revisions",
                            encode_hex_lower(prev_sha),
                        );
                    }
                    None => {}
                }
            }
        }
        for (target_gid, prev_count) in prev_compiled_by_target {
            // Reason for fallback: targets with zero compiled revisions in `updated` map to `0`.
            let new_count =
                new_compiled_by_target.get(&target_gid).copied().unwrap_or(0);
            if new_count < prev_count {
                bail!(
                    "Substitute regression: target l{target_gid} dropped from {prev_count} compiled revisions to {new_count}"
                );
            }
        }
    }
    Ok(())
}

fn sync_substitutes_dir_with_nodes(
    out_dir: &Path,
    cache_root_dir: Option<&Path>,
    head_watermark_id: u128,
    codegen_digest: &[u8; 32],
    compiler_digest: &[u8; 32],
    opts: &GenerateOptions,
    load_nodes: impl FnOnce() -> Result<Vec<LedgerNode>>,
) -> Result<SyncOutcome> {
    let registry_path = out_dir.join("registry.generated.rs");
    let dispatch_rs_path = out_dir.join("dispatch/dispatch.generated.rs");
    let dispatch_toml_path = out_dir.join("dispatch/Cargo.toml");
    let umbrella_toml_path = out_dir.join("Cargo.toml");
    let codegen_hex = encode_hex_lower(codegen_digest);
    let bundle_hash =
        compute_bundle_state_hash(codegen_digest, head_watermark_id);
    let bundle_hex = encode_hex_lower(&bundle_hash);
    // Reason for fallback: SHA-256 hex digest is always 64 ASCII chars.
    let short_hex = bundle_hex.get(..12).unwrap_or(&bundle_hex);
    let disk_files = list_disk_generated_rs_files(out_dir)?;
    let existing_reg_str = fs::read_to_string(&registry_path).ok();
    let parsed_existing_manifest = existing_reg_str
        .as_deref()
        .and_then(|s| parse_manifest_from_registry_str(s).ok().flatten());
    let baseline_revisions = parsed_existing_manifest
        .as_ref()
        .and_then(|m| {
            if m.input_sha256_hex.starts_with("staged:") {
                m.staged_baseline_revisions.clone()
            } else {
                Some(m.revisions.clone())
            }
        })
        .or_else(|| {
            existing_reg_str
                .as_deref()
                .and_then(parse_revisions_from_any_manifest_str)
        });

    if opts.check {
        let reg_content =
            fs::read_to_string(&registry_path).with_context(|| {
                format!(
                    "Substitute registry missing during --check: {}; run ./scripts/generate-wasm-substitutes",
                    registry_path.display()
                )
            })?;
        let manifest = parse_manifest_from_registry_str(&reg_content)?
            .with_context(|| {
                format!(
                    "Substitute registry {} lacks @manifest-v2 metadata; run ./scripts/generate-wasm-substitutes",
                    registry_path.display()
                )
            })?;
        ensure!(
            manifest.codegen_sha256_hex == codegen_hex,
            "Generated substitute codegen-sha256 mismatch (generator source changed); run ./scripts/generate-wasm-substitutes"
        );
        ensure!(
            manifest.watermark_node_id == head_watermark_id
                && manifest.input_sha256_hex == bundle_hex,
            "Generated substitutes are at watermark l{}, expected l{head_watermark_id}; run ./scripts/generate-wasm-substitutes",
            manifest.watermark_node_id
        );
        let expected_files = expected_files_for_bundle(&manifest.bundle);
        let missing: Vec<&str> = expected_files
            .difference(&disk_files)
            .map(String::as_str)
            .collect();
        let orphaned: Vec<&str> = disk_files
            .difference(&expected_files)
            .map(String::as_str)
            .collect();
        ensure!(
            missing.is_empty() && orphaned.is_empty(),
            "Generated substitute file set mismatch in {}: missing={missing:?}, orphaned={orphaned:?}; run ./scripts/generate-wasm-substitutes",
            out_dir.display()
        );
        verify_disk_shards_intact(out_dir, &manifest.bundle)?;
        let expected_dispatch_rs =
            emit_dispatch_generated_source(&manifest.bundle)?;
        ensure!(
            fs::read_to_string(&dispatch_rs_path).ok().as_deref()
                == Some(expected_dispatch_rs.as_str()),
            "Generated substitute dispatch '{}' is out of date; run ./scripts/generate-wasm-substitutes",
            dispatch_rs_path.display()
        );
        let expected_dispatch_toml = emit_dispatch_cargo_toml();
        ensure!(
            fs::read_to_string(&dispatch_toml_path).ok().as_deref()
                == Some(expected_dispatch_toml.as_str()),
            "Generated substitute dispatch manifest '{}' is out of date; run ./scripts/generate-wasm-substitutes",
            dispatch_toml_path.display()
        );
        let expected_umbrella_toml = emit_umbrella_cargo_toml(&manifest.bundle);
        ensure!(
            fs::read_to_string(&umbrella_toml_path).ok().as_deref()
                == Some(expected_umbrella_toml.as_str()),
            "Generated substitute umbrella manifest '{}' is out of date; run ./scripts/generate-wasm-substitutes",
            umbrella_toml_path.display()
        );
        let expected_reg = render_registry_with_manifest(
            &manifest.bundle,
            &manifest.revisions,
            None,
            &bundle_hex,
            &codegen_hex,
            head_watermark_id,
        )?;
        ensure!(
            reg_content == expected_reg,
            "Generated substitute registry '{}' is out of date; run ./scripts/generate-wasm-substitutes",
            registry_path.display()
        );
        enforce_no_substitute_regressions(
            None,
            &manifest.revisions,
            &[],
            false,
        )?;
        let compiled_revs = manifest
            .revisions
            .values()
            .filter(|s| matches!(s, RecordedRevStatus::Compiled(_)))
            .count();
        println!(
            "[generate-wasm-substitutes] bundle verified clean ({short_hex} @ l{head_watermark_id}, {} files, {compiled_revs} snapshots)",
            expected_files.len(),
        );
        return Ok(SyncOutcome {
            mode: SyncMode::VerifiedClean,
            newly_compiled_snapshots: 0,
            updated_files: 0,
        });
    }

    let compiler_hex = encode_hex_lower(compiler_digest);
    // Reason for fallback: SHA-256 hex digest is always 64 ASCII chars.
    let compiler_short = compiler_hex.get(..16).unwrap_or(&compiler_hex);
    let cache_dir_buf = cache_root_dir.map(|r| r.join(compiler_short));
    if opts.force
        && let Some(ref cdir) = cache_dir_buf
        && cdir.exists()
    {
        let _ = fs::remove_dir_all(cdir);
    }
    let read_cache_dir = if opts.force {
        None
    } else {
        cache_dir_buf.as_deref()
    };
    let write_cache_dir = cache_dir_buf.as_deref();

    if !opts.force
        && let Some(mut manifest) = parsed_existing_manifest
        && manifest.codegen_sha256_hex == codegen_hex
        && verify_disk_shards_intact(out_dir, &manifest.bundle).is_ok()
    {
        let prior_expected = expected_files_for_bundle(&manifest.bundle);
        if manifest.watermark_node_id == head_watermark_id
            && manifest.input_sha256_hex == bundle_hex
            && disk_files == prior_expected
        {
            println!(
                "[generate-wasm-substitutes] bundle up-to-date ({short_hex} @ l{head_watermark_id}, {} files)",
                prior_expected.len(),
            );
            return Ok(SyncOutcome {
                mode: SyncMode::UpToDate,
                newly_compiled_snapshots: 0,
                updated_files: 0,
            });
        }

        if manifest.watermark_node_id <= head_watermark_id {
            let mut ordered_nodes = load_nodes()?;
            ordered_nodes.sort_by_key(|n| n.id);
            let is_full_regen_from_zero = manifest.watermark_node_id == 0;
            let since_wm = (!is_full_regen_from_zero)
                .then_some(manifest.watermark_node_id);
            let rung2_gids = if opts.stage == BootstrapStage::SeedRung2
                || manifest.input_sha256_hex == "staged:seed-rung2"
            {
                resolve_rung2_bootstrap_target_gids(&ordered_nodes)
            } else {
                BTreeSet::new()
            };
            let prior_marker = manifest.input_sha256_hex.as_str();
            let candidate_snaps =
                discover_graph_wasm_substitute_snapshots_filtered_since(
                    &ordered_nodes,
                    since_wm,
                    &|target| {
                        stage_includes_target(
                            opts.stage,
                            Some(prior_marker),
                            target,
                            &rung2_gids,
                        )
                    },
                )?;
            let pending_snaps: Vec<GraphWasmSubstituteSnapshot> =
                candidate_snaps
                    .iter()
                    .filter(|snap| {
                        let key = (
                            snap.target.global_id,
                            snap.revision_sha256_hex.clone(),
                        );
                        match manifest.revisions.get(&key) {
                            Some(RecordedRevStatus::Compiled(_)) => false,
                            Some(RecordedRevStatus::Skipped)
                                if !snap.is_head =>
                            {
                                false
                            }
                            _ => true,
                        }
                    })
                    .cloned()
                    .collect();

            if opts.stage != BootstrapStage::All && pending_snaps.is_empty() {
                println!(
                    "[generate-wasm-substitutes] stage {}: 0 uncompiled bootstrap snapshots pending",
                    opts.stage.label(),
                );
                return Ok(SyncOutcome {
                    mode: SyncMode::UpToDate,
                    newly_compiled_snapshots: 0,
                    updated_files: 0,
                });
            }

            let lowered = lower_snapshots_parallel(
                &ordered_nodes,
                &pending_snaps,
                compiler_digest,
                read_cache_dir,
                write_cache_dir,
            )?;
            for (k, v) in lowered.rev_updates {
                manifest.revisions.insert(k, v);
            }
            if opts.stage == BootstrapStage::All {
                enforce_no_substitute_regressions(
                    baseline_revisions.as_ref(),
                    &manifest.revisions,
                    &pending_snaps,
                    is_full_regen_from_zero,
                )?;
            }

            let new_inputs: Vec<SubstituteBundleInput<'_>> = lowered
                .compiled
                .iter()
                .map(|(chunk_prefix, label, wasm_bytes, graph_target)| {
                    SubstituteBundleInput {
                        chunk_prefix: chunk_prefix.as_str(),
                        label: label.as_str(),
                        wasm_bytes: wasm_bytes.as_slice(),
                        graph_target: Some(*graph_target),
                    }
                })
                .collect();
            let new_compiled_count = new_inputs.len();
            let reused_shards_count = manifest.bundle.shards.len();
            let mut inc_out = transpile_wasm_bundle_incremental(
                &manifest.bundle,
                &new_inputs,
            )?;
            merge_bundled_pin_spans_into_bundle(
                &mut inc_out.state,
                &ordered_nodes,
                since_wm,
                head_watermark_id,
                &candidate_snaps,
                &manifest.revisions,
            );
            let new_dispatch_rs =
                emit_dispatch_generated_source(&inc_out.state)?;
            let new_dispatch_toml = emit_dispatch_cargo_toml();
            let new_umbrella_toml = emit_umbrella_cargo_toml(&inc_out.state);
            let (out_bundle_hex, out_wm, out_staged_base) =
                if opts.stage == BootstrapStage::All {
                    (bundle_hex.as_str(), head_watermark_id, None)
                } else {
                    (
                        opts.stage.staged_input_marker(),
                        manifest.watermark_node_id,
                        baseline_revisions.as_ref(),
                    )
                };
            let new_reg = render_registry_with_manifest(
                &inc_out.state,
                &manifest.revisions,
                out_staged_base,
                out_bundle_hex,
                &codegen_hex,
                out_wm,
            )?;

            let mut updated_count = 0usize;
            for (rel_name, content) in &inc_out.new_shard_files {
                let shard_path = out_dir.join(rel_name);
                if fs::read_to_string(&shard_path).ok().as_deref()
                    != Some(content.as_str())
                {
                    write_atomic(&shard_path, content)?;
                    updated_count = updated_count.saturating_add(1);
                }
            }
            for (target_path, content) in [
                (&dispatch_rs_path, &new_dispatch_rs),
                (&dispatch_toml_path, &new_dispatch_toml),
                (&umbrella_toml_path, &new_umbrella_toml),
                (&registry_path, &new_reg),
            ] {
                if fs::read_to_string(target_path).ok().as_deref()
                    != Some(content.as_str())
                {
                    write_atomic(target_path, content)?;
                    updated_count = updated_count.saturating_add(1);
                }
            }
            let final_expected = expected_files_for_bundle(&inc_out.state);
            if opts.stage == BootstrapStage::All {
                for old_name in &disk_files {
                    if !final_expected.contains(old_name) {
                        let orphan_path = out_dir.join(old_name);
                        fs::remove_file(&orphan_path).with_context(|| {
                            format!(
                                "Failed to remove orphaned generated substitute file {}",
                                orphan_path.display()
                            )
                        })?;
                    }
                }
                prune_empty_chunk_dirs(out_dir)?;
            }
            println!(
                "[generate-wasm-substitutes] stage {} incrementally synchronized {} files ({updated_count} updated, {reused_shards_count} existing shards reused, {new_compiled_count} new snapshots converted; {short_hex} @ l{out_wm})",
                opts.stage.label(),
                final_expected.len(),
            );
            return Ok(SyncOutcome {
                mode: SyncMode::Incremental,
                newly_compiled_snapshots: new_compiled_count,
                updated_files: updated_count,
            });
        }
    }

    let mut ordered_nodes = load_nodes()?;
    ordered_nodes.sort_by_key(|n| n.id);
    let rung2_gids = if opts.stage == BootstrapStage::SeedRung2 {
        resolve_rung2_bootstrap_target_gids(&ordered_nodes)
    } else {
        BTreeSet::new()
    };
    let all_snapshots: Vec<GraphWasmSubstituteSnapshot> =
        discover_graph_wasm_substitute_snapshots_filtered_since(
            &ordered_nodes,
            None,
            &|target| stage_includes_target(opts.stage, None, target, &rung2_gids),
        )?;
    if opts.stage == BootstrapStage::All {
        ensure!(
            !all_snapshots.is_empty(),
            "No runnable WASM substitute snapshots discovered in System graph"
        );
    }
    let lowered = lower_snapshots_parallel(
        &ordered_nodes,
        &all_snapshots,
        compiler_digest,
        read_cache_dir,
        write_cache_dir,
    )?;
    if opts.stage == BootstrapStage::All {
        ensure!(
            !lowered.compiled.is_empty(),
            "Zero snapshots compiled to WASM across discovered substitute snapshots"
        );
        enforce_no_substitute_regressions(
            baseline_revisions.as_ref(),
            &lowered.rev_updates,
            &all_snapshots,
            true,
        )?;
    }

    let all_inputs: Vec<SubstituteBundleInput<'_>> = lowered
        .compiled
        .iter()
        .map(|(chunk_prefix, label, wasm_bytes, graph_target)| {
            SubstituteBundleInput {
                chunk_prefix: chunk_prefix.as_str(),
                label: label.as_str(),
                wasm_bytes: wasm_bytes.as_slice(),
                graph_target: Some(*graph_target),
            }
        })
        .collect();
    let compiled_count = all_inputs.len();
    let mut full_out = transpile_wasm_bundle_incremental(
        &IncrementalBundleState::default(),
        &all_inputs,
    )?;
    merge_bundled_pin_spans_into_bundle(
        &mut full_out.state,
        &ordered_nodes,
        None,
        head_watermark_id,
        &all_snapshots,
        &lowered.rev_updates,
    );
    let dispatch_src = emit_dispatch_generated_source(&full_out.state)?;
    let (out_bundle_hex, out_wm, out_staged_base) =
        if opts.stage == BootstrapStage::All {
            (bundle_hex.as_str(), head_watermark_id, None)
        } else {
            (
                opts.stage.staged_input_marker(),
                0u128,
                baseline_revisions.as_ref(),
            )
        };
    let reg_src = render_registry_with_manifest(
        &full_out.state,
        &lowered.rev_updates,
        out_staged_base,
        out_bundle_hex,
        &codegen_hex,
        out_wm,
    )?;

    let mut generated_files = full_out.new_shard_files;
    generated_files
        .insert("dispatch/dispatch.generated.rs".to_owned(), dispatch_src);
    generated_files
        .insert("dispatch/Cargo.toml".to_owned(), emit_dispatch_cargo_toml());
    generated_files.insert(
        "Cargo.toml".to_owned(),
        emit_umbrella_cargo_toml(&full_out.state),
    );
    generated_files.insert("registry.generated.rs".to_owned(), reg_src);
    let expected_files: BTreeSet<String> =
        generated_files.keys().cloned().collect();

    let mut total_bytes = 0usize;
    let mut updated_count = 0usize;
    let mut unchanged_count = 0usize;
    for (rel_name, content) in &generated_files {
        let out_path = out_dir.join(rel_name);
        total_bytes = total_bytes.saturating_add(content.len());
        if fs::read_to_string(&out_path).ok().as_deref()
            == Some(content.as_str())
        {
            unchanged_count = unchanged_count.saturating_add(1);
        } else {
            write_atomic(&out_path, content)?;
            updated_count = updated_count.saturating_add(1);
        }
    }
    if opts.stage == BootstrapStage::All {
        for old_name in &disk_files {
            if !expected_files.contains(old_name) {
                let orphan_path = out_dir.join(old_name);
                fs::remove_file(&orphan_path).with_context(|| {
                    format!(
                        "Failed to remove orphaned generated substitute file {}",
                        orphan_path.display()
                    )
                })?;
            }
        }
        prune_empty_chunk_dirs(out_dir)?;
    }
    println!(
        "[generate-wasm-substitutes] stage {} synchronized {} files ({updated_count} updated, {unchanged_count} unchanged; {total_bytes} bytes across {compiled_count} snapshots; {short_hex} @ l{out_wm})",
        opts.stage.label(),
        generated_files.len(),
    );
    Ok(SyncOutcome {
        mode: SyncMode::Full,
        newly_compiled_snapshots: compiled_count,
        updated_files: updated_count,
    })
}

/// Runs the substitute generator over `repo_root` with the given [`GenerateOptions`].
///
/// # Errors
/// Returns an error if `--check` finds missing, orphaned, or stale generated
/// files, or if snapshot discovery, WASM lowering, bundle transpilation, or file
/// synchronization fails.
pub fn run_generator(repo_root: &Path, opts: &GenerateOptions) -> Result<()> {
    #[cfg(feature = "use-substitutes")]
    if !opts.check {
        ctb_wasm_substitutes::ensure_registered();
    }

    let out_dir = substitutes_output_dir(repo_root);
    let cache_root_dir = repo_root.join("built").join("wasm-substitutes-cache");
    let compiler_digest = wasm_compiler_fingerprint_sha256();
    let transpiler_digest = transpiler_fingerprint_sha256();
    let codegen_digest = codegen_fingerprint_sha256(&transpiler_digest);
    let head_watermark_id = read_graph_head_watermark_node_id(repo_root)?;
    let graph_bundles_dir =
        repo_root.join(ctb_formats_dcdata::ctbnbdl::GRAPH_BUNDLES_REL_PATH);

    let _ = sync_substitutes_dir_with_nodes(
        &out_dir,
        Some(&cache_root_dir),
        head_watermark_id,
        &codegen_digest,
        &compiler_digest,
        opts,
        || SeedGraphIndex::load_merged_nodes_from_disk_graph_dir(&graph_bundles_dir),
    )?;
    Ok(())
}

/// Parses command-line arguments and runs [`run_generator`].
///
/// # Errors
/// Returns an error on invalid CLI arguments or generator failure.
pub fn run_cli() -> Result<()> {
    let mut opts = GenerateOptions::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--force" => opts.force = true,
            "--check" => opts.check = true,
            "--offline" => {}
            "--stage=seed-rung0" => opts.stage = BootstrapStage::SeedRung0,
            "--stage=seed-rung1" => opts.stage = BootstrapStage::SeedRung1,
            "--stage=seed-rung2" => opts.stage = BootstrapStage::SeedRung2,
            "--stage=all" => opts.stage = BootstrapStage::All,
            other => bail!(
                "Unknown flag '{other}'; supported: --force, --check, --offline, --stage=seed-rung0|seed-rung1|seed-rung2|all"
            ),
        }
    }
    let repo_root = default_repo_root();
    run_generator(&repo_root, &opts)
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;
    use ctb_formats_dcdata::DcShorthand;
    use ctb_formats_dcdata::wat::wat_to_dc_shorthands;
    use std::cell::Cell;

    fn make_raw_wasm_tokens(ret_const: u32) -> Vec<DcShorthand> {
        let wat = format!(
            "(module (memory (export \"memory\") 1) (func (export \"main\") (result i32) (i32.const {ret_const})))"
        );
        wat_to_dc_shorthands(&wat).expect("Valid test WAT")
    }

    #[crate::ctb_test]
    fn test_incremental_sync_skips_already_converted_nodes_until_source_changes()
    -> Result<()> {
        let test_dir = ctb_utilities::testing::try_get_test_storage_dir()
            .context("Missing per-test storage dir")?;
        let out_dir = test_dir.join("wasm_substitutes");
        let cache_dir = test_dir.join("cache");

        let base = 8_589_934_592u128;
        let node_a = LedgerNode {
            id: base + 5,
            tokens: make_raw_wasm_tokens(0),
            comment: String::new(),
            created_ns: None,
        };
        let node_b = LedgerNode {
            id: base + 105,
            tokens: make_raw_wasm_tokens(1),
            comment: String::new(),
            created_ns: None,
        };

        let codegen_v1 = [0xAAu8; 32];
        let compiler_v1 = [0xBBu8; 32];

        // 1. Initial full generation at watermark `base + 5`
        let loads_step1 = Cell::new(0usize);
        let out1 = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_a.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions::default(),
            || {
                loads_step1.set(loads_step1.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(loads_step1.get(), 1);
        assert_eq!(out1.mode, SyncMode::Full);
        assert_eq!(out1.newly_compiled_snapshots, 1);
        let chunk_a_path = out_dir.join("chunks/85899_34592/chunk.generated.rs");
        let desc_a_path = out_dir.join("descriptors/85899_34592.generated.rs");
        assert!(chunk_a_path.is_file());
        assert!(desc_a_path.is_file());
        assert!(out_dir.join("chunks/85899_34592/Cargo.toml").is_file());
        assert!(out_dir.join("dispatch/dispatch.generated.rs").is_file());
        assert!(out_dir.join("dispatch/Cargo.toml").is_file());
        assert!(out_dir.join("Cargo.toml").is_file());
        let chunk_a_src_initial = fs::read_to_string(&chunk_a_path)?;
        let desc_a_src_initial = fs::read_to_string(&desc_a_path)?;

        // 2. Up-to-date normal run AND `--check` do not even invoke `load_nodes`!
        let loads_noop = Cell::new(0usize);
        let out_noop = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_a.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions::default(),
            || {
                loads_noop.set(loads_noop.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(out_noop.mode, SyncMode::UpToDate);
        assert_eq!(out_noop.newly_compiled_snapshots, 0);
        let out_chk = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_a.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions {
                force: false,
                check: true,
                stage: BootstrapStage::All,
            },
            || {
                loads_noop.set(loads_noop.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(out_chk.mode, SyncMode::VerifiedClean);
        assert_eq!(loads_noop.get(), 0);

        // 3. Delete `cache_dir` completely (simulating a fresh checkout) and append `node_b`
        // in chunk `85899_34692`. `--check` must fail before sync, and incremental sync must
        // convert ONLY `node_b` (1 snapshot, not 2!) without rewriting `chunks/85899_34592/chunk.generated.rs`!
        if cache_dir.exists() {
            fs::remove_dir_all(&cache_dir)?;
        }
        assert!(
            sync_substitutes_dir_with_nodes(
                &out_dir,
                Some(&cache_dir),
                node_b.id,
                &codegen_v1,
                &compiler_v1,
                &GenerateOptions {
                    force: false,
                    check: true,
                    stage: BootstrapStage::All,
                },
                || Ok(vec![node_a.clone(), node_b.clone()]),
            )
            .is_err()
        );

        let out_inc = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_b.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions::default(),
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(out_inc.mode, SyncMode::Incremental);
        assert_eq!(out_inc.newly_compiled_snapshots, 1);
        assert_eq!(out_inc.updated_files, 5);
        let chunk_b_path = out_dir.join("chunks/85899_34692/chunk.generated.rs");
        let desc_b_path = out_dir.join("descriptors/85899_34692.generated.rs");
        assert!(chunk_b_path.is_file());
        assert!(desc_b_path.is_file());
        assert_eq!(fs::read_to_string(&chunk_a_path)?, chunk_a_src_initial);
        assert_eq!(fs::read_to_string(&desc_a_path)?, desc_a_src_initial);

        // Appending a non-code node converts 0 snapshots and updates only `registry.generated.rs`!
        let node_c = LedgerNode {
            id: base + 205,
            tokens: vec![DcShorthand::Unicode(0x41)],
            comment: String::new(),
            created_ns: None,
        };
        let out_meta = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_c.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions::default(),
            || Ok(vec![node_a.clone(), node_b.clone(), node_c.clone()]),
        )?;
        assert_eq!(out_meta.mode, SyncMode::Incremental);
        assert_eq!(out_meta.newly_compiled_snapshots, 0);
        assert_eq!(out_meta.updated_files, 1);

        // `--check` passes at `node_c.id`!
        sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_c.id,
            &codegen_v1,
            &compiler_v1,
            &GenerateOptions {
                force: false,
                check: true,
                stage: BootstrapStage::All,
            },
            || Ok(Vec::new()),
        )?;

        // 4. Changing `codegen_digest` (simulating a generator source edit) fails `--check`
        // and triggers full regeneration of both `node_a` and `node_b`!
        let codegen_v2 = [0xCCu8; 32];
        assert!(
            sync_substitutes_dir_with_nodes(
                &out_dir,
                None,
                node_c.id,
                &codegen_v2,
                &compiler_v1,
                &GenerateOptions {
                    force: false,
                    check: true,
                    stage: BootstrapStage::All,
                },
                || Ok(vec![node_a.clone(), node_b.clone(), node_c.clone()]),
            )
            .is_err()
        );
        let out_regen = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_c.id,
            &codegen_v2,
            &compiler_v1,
            &GenerateOptions::default(),
            || Ok(vec![node_a.clone(), node_b.clone(), node_c.clone()]),
        )?;
        assert_eq!(out_regen.mode, SyncMode::Full);
        assert_eq!(out_regen.newly_compiled_snapshots, 2);
        sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_c.id,
            &codegen_v2,
            &compiler_v1,
            &GenerateOptions {
                force: false,
                check: true,
                stage: BootstrapStage::All,
            },
            || Ok(Vec::new()),
        )?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_enforce_no_substitute_regressions_rejects_downgrade_and_dc_2608_skip() {
        let rev_hex = "a".repeat(64);
        let mut baseline = BTreeMap::new();
        baseline.insert((12345u128, rev_hex.clone()), RecordedRevStatus::Compiled([0x11; 32]));

        let mut regressed = BTreeMap::new();
        regressed.insert((12345u128, rev_hex.clone()), RecordedRevStatus::Skipped);
        assert!(
            enforce_no_substitute_regressions(
                Some(&baseline),
                &regressed,
                &[],
                false,
            )
            .is_err(),
            "Compiled -> Skipped downgrade must fail hard"
        );

        let missing = BTreeMap::new();
        assert!(
            enforce_no_substitute_regressions(
                Some(&baseline),
                &missing,
                &[],
                false,
            )
            .is_err(),
            "Missing previously compiled target must fail hard"
        );

        let mut dc_2608_skip = baseline.clone();
        dc_2608_skip.insert(
            (
                ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM.0,
                "b".repeat(64),
            ),
            RecordedRevStatus::Skipped,
        );
        assert!(
            enforce_no_substitute_regressions(
                Some(&baseline),
                &dc_2608_skip,
                &[],
                false,
            )
            .is_err(),
            "Any skipped Dc 2608 snapshot must fail hard"
        );
    }

    #[crate::ctb_test]
    fn test_staged_bootstrap_generation_converges_to_verified_clean()
    -> Result<()> {
        let test_dir = ctb_utilities::testing::try_get_test_storage_dir()
            .context("Missing per-test storage dir")?;
        let out_dir = test_dir.join("staged_substitutes");
        let cache_dir = test_dir.join("staged_cache");

        let base = 8_589_934_592u128;
        let node_a = LedgerNode {
            id: base + 5,
            tokens: make_raw_wasm_tokens(7),
            comment: String::new(),
            created_ns: None,
        };
        let node_b = LedgerNode {
            id: base + 105,
            tokens: make_raw_wasm_tokens(9),
            comment: String::new(),
            created_ns: None,
        };
        let codegen = [0x55u8; 32];
        let compiler = [0x66u8; 32];

        let s0 = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_b.id,
            &codegen,
            &compiler,
            &GenerateOptions {
                force: true,
                check: false,
                stage: BootstrapStage::SeedRung0,
            },
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(s0.mode, SyncMode::Full);
        assert_eq!(s0.newly_compiled_snapshots, 2);

        let s1 = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_b.id,
            &codegen,
            &compiler,
            &GenerateOptions {
                force: false,
                check: false,
                stage: BootstrapStage::SeedRung1,
            },
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(s1.mode, SyncMode::UpToDate);
        assert_eq!(s1.updated_files, 0);

        // `--check` must reject an unfinished staged manifest (`watermark_node_id == 0`).
        assert!(
            sync_substitutes_dir_with_nodes(
                &out_dir,
                Some(&cache_dir),
                node_b.id,
                &codegen,
                &compiler,
                &GenerateOptions {
                    force: false,
                    check: true,
                    stage: BootstrapStage::All,
                },
                || Ok(Vec::new()),
            )
            .is_err()
        );

        // Stage 2 finds 0 pending Rung 2 snapshots and leaves disk untouched.
        let s2 = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_b.id,
            &codegen,
            &compiler,
            &GenerateOptions {
                force: false,
                check: false,
                stage: BootstrapStage::SeedRung2,
            },
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(s2.mode, SyncMode::UpToDate);
        assert_eq!(s2.updated_files, 0);

        // Stage 3 finalizes the watermark and manifest without recompiling Stage 1 snapshots.
        let s3 = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_b.id,
            &codegen,
            &compiler,
            &GenerateOptions {
                force: false,
                check: false,
                stage: BootstrapStage::All,
            },
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(s3.mode, SyncMode::Incremental);
        assert_eq!(s3.newly_compiled_snapshots, 0);

        let chk = sync_substitutes_dir_with_nodes(
            &out_dir,
            Some(&cache_dir),
            node_b.id,
            &codegen,
            &compiler,
            &GenerateOptions {
                force: false,
                check: true,
                stage: BootstrapStage::All,
            },
            || Ok(Vec::new()),
        )?;
        assert_eq!(chk.mode, SyncMode::VerifiedClean);
        Ok(())
    }
}
