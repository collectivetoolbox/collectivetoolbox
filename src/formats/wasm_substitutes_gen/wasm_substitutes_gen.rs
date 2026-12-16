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

//! Offline generator for Guix-style native safe-Rust System-graph substitutes
//! organized into overlaid `std/<domain>` crates under `.gitignore`d
//! `built/graph-substitutes/{std_core,std_formats,std_renderer,std_runtime,umbrella}/`.
//!
//! Discovers computable graph nodes purely from `SeedGraphIndex` using the
//! universal 2-pass character-class (`"!C*"` non-Unicode document controls) +
//! 1-layer decomposition scan:
//! - Stage 0 `.WASM` programs/converters -> `wasm_to_rust::transpile_wasm_to_safe_rust`
//! - Live StageL 3 & StageR 3 graph items -> per-node `graph_to_rust` items
//! - Standalone computable Dc documents (e.g. `idiomatic-hello-world`) ->
//!   in-graph `f1682` (`DcToStageR3`) -> per-node `graph_to_rust` items
//! - Allowlisted historical test/fallback pins -> Merkle-deduplicated historical
//!   pin deltas reusing unchanged `HEAD` `std/*` items directly.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ctb_formats_dcdata::DcChar;
use ctb_formats_dcdata::DcShorthand;
use ctb_formats_dcdata::graph_ledger::LedgerNode;
use ctb_formats_dcdata::seed_graph::{
    SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION, SeedGraphIndex,
    SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
    collect_code_event_node_ids_sorted,
};
use ctb_formats_dcdata::syntax::{DatasetRuleResolver, SyntaxRuleResolver};
use ctb_formats_dcstring::converters::graph_to_rust::{
    CrateBucket, DecodedGraphItem, DecodedGraphModule, EmittedCrateTree,
    EntrypointAbiKind, EntrypointShimSpec, ExprNode, GENERATED_RUST_HEADER,
    GraphEnv, ModuleScope, RawGraphDeclInput, RawGraphDeclPayload, RawType,
    RustItemLoc, SymRef, compile_graph_env_crates,
    compile_graph_env_single_crate, dc_gid_slug, decode_graph_item_tokens,
    graph_to_rust_fingerprint_sha256, prune_unreachable_in_crate,
    sanitize_rust_ident_part,
};
use ctb_formats_dcstring::converters::wasm::{
    WASM_RESOURCE_ACCOUNTING_VERSION,
    compile_system_substitute_target_wasm_bytes,
    run_graph_stager_dcs_routine_with_quota,
};
use ctb_formats_dcstring::converters::wasm_to_rust::{
    TranspileWasmOptions, transpile_wasm_to_safe_rust,
    transpiler_fingerprint_sha256, validate_wasm_for_substitute,
};
use sha2::{Digest, Sha256};

const MANIFEST_BEGIN_MARKER: &str = "// @manifest-v3-begin";
const MANIFEST_END_MARKER: &str = "// @manifest-v3-end";

/// Intentionally broken historical WIP `Dc 2608` pin (`2026-11-21`, `8853f856e`,
/// unclosed `dc:260` literal interning repaired at `l8589997484`), which must
/// never have an ahistoric substitute registered.
const BROKEN_WIP_8853F856E_PIN_NODE_ID: u128 = 8_589_995_915;
const FIRST_STAGER_DC_2608_PIN_NODE_ID: u128 = 8_589_993_123;

/// Fixed historical fallback pins referenced by `ctb-runtime`, `ctb-renderer`,
/// and `ctb-formats-dcstring` bootstrap paths.
const FIXED_HISTORICAL_FALLBACK_PINS: &[u128] = &[
    8_589_993_361,
    8_590_015_381,
    8_590_029_659,
    8_590_046_225,
];

/// Synthetic global-ID base (`2^120`) for module-local private declarations inside
/// whole-module (`Dc 2192..2193` / `Dc 2221..2222`) decompositions.
const SYNTH_LOCAL_GID_BASE: u128 = 1u128 << 120;

/// CLI and programmatic options for [`run_generator`].
#[derive(Debug, Clone, Default)]
pub struct GenerateOptions {
    /// Regenerate all files even when manifest and file hashes match on disk.
    pub force: bool,
    /// Verify that all generated files exist and match current graph/codegen hashes without writing.
    pub check: bool,
    /// Bootstrap seed pass: emit Stage 0 `.WASM` and StageL/StageR modules without
    /// invoking `f1682` on standalone `ComputableDcDocument` nodes yet (used on
    /// cold builds before native `f1682` is linked into Pass 2).
    pub seed_without_computable_docs: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PersistedManifestV3 {
    codegen_sha256_hex: String,
    watermark_node_id: u128,
    seeded_only: bool,
    files_sha256: BTreeMap<String, [u8; 32]>,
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

/// Resolves the repository root from `CARGO_MANIFEST_DIR`.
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

/// Output directory (`built/graph-substitutes`) for all generated substitute crates.
#[must_use]
pub fn substitutes_output_dir(repo_root: &Path) -> PathBuf {
    repo_root.join("built").join("graph-substitutes")
}

fn codegen_fingerprint_sha256() -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-graph-substitutes-codegen-v3.0");
    hasher.update(SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION.to_le_bytes());
    hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
    hasher.update(include_bytes!("wasm_substitutes_gen.rs"));
    hasher.update(transpiler_fingerprint_sha256());
    hasher.update(graph_to_rust_fingerprint_sha256());
    hasher.finalize().into()
}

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

fn collect_allowlisted_test_pins(repo_root: Option<&Path>, head_id: u128) -> BTreeSet<u128> {
    let mut pins: BTreeSet<u128> = FIXED_HISTORICAL_FALLBACK_PINS
        .iter()
        .copied()
        .filter(|&p| p < head_id && p != BROKEN_WIP_8853F856E_PIN_NODE_ID)
        .collect();
    if let Some(root) = repo_root {
        let fixtures_dir = root
            .join("src")
            .join("formats")
            .join("dcstring")
            .join("tests")
            .join("fixtures")
            .join("historic_pin_replay");
        collect_snapshot_json_pins_recursive(&fixtures_dir, head_id, &mut pins);
    }
    pins
}

fn collect_snapshot_json_pins_recursive(
    dir: &Path,
    head_id: u128,
    pins: &mut BTreeSet<u128>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in entries.flatten() {
        let path = entry_res.path();
        if path.is_dir() {
            collect_snapshot_json_pins_recursive(&path, head_id, pins);
        } else if path.file_name().and_then(|s| s.to_str()) == Some("snapshot.json")
            && let Ok(text) = fs::read_to_string(&path)
        {
            for line in text.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed.strip_prefix("\"pin\":") {
                    let digits: String = rest
                        .chars()
                        .filter(char::is_ascii_digit)
                        .collect();
                    if let Ok(pin_id) = digits.parse::<u128>()
                        && pin_id < head_id
                        && pin_id != BROKEN_WIP_8853F856E_PIN_NODE_ID
                    {
                        pins.insert(pin_id);
                    }
                }
            }
        }
    }
}

fn is_stage0_wasm_target(target: &SystemWasmSubstituteTarget) -> bool {
    matches!(
        target.kind,
        SystemWasmSubstituteTargetKind::SupervisorKernel
            | SystemWasmSubstituteTargetKind::StandaloneWasm
            | SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { .. }
            | SystemWasmSubstituteTargetKind::WasmConverter { .. }
    )
}

#[derive(Debug, Clone)]
struct DescriptorRegistration {
    desc_expr: String,
    aliases: BTreeSet<(u128, [u8; 32])>,
    pin_spans: Vec<(u128, u8, u128, u128)>,
}

fn build_snapshot_resolver(
    ordered_nodes: &[LedgerNode],
    pin_id: u128,
    is_head: bool,
) -> Result<Option<(Arc<SeedGraphIndex>, Arc<DatasetRuleResolver>)>> {
    use ctb_formats_dcdata::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
    };

    let prefix_end = ordered_nodes.partition_point(|n| n.id <= pin_id);
    if prefix_end == 0 {
        return Ok(None);
    }
    let prefix = ordered_nodes
        .get(..prefix_end)
        .context("Snapshot pin partition_point out of bounds")?
        .to_vec();
    let sg = if (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id) {
        SeedGraphIndex::from_bundled_nodes_at_most_recent(prefix, pin_id)
    } else {
        SeedGraphIndex::from_nodes_at_most_recent(prefix, pin_id)
    };
    let sg_arc = Arc::new(sg);
    SeedGraphIndex::register_arc(&sg_arc);
    match DatasetRuleResolver::from_seed_graph_arc(Arc::clone(&sg_arc)) {
        Ok(res) => Ok(Some((sg_arc, Arc::new(res)))),
        Err(err) if !is_head => {
            warn_fmt!(
                "Skipping historical snapshot at l{pin_id}: resolver construction failed: {err:#}"
            );
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

fn ingest_module_into_decls(
    m: DecodedGraphModule,
    owner_gid_opt: Option<u128>,
    val_node_id: u128,
    target_crate: CrateBucket,
    target_mod_path: &[String],
    decls: &mut Vec<RawGraphDeclInput>,
    scopes: &mut Vec<ModuleScope>,
    synth_counter: &mut u128,
) -> Option<u128> {
    let scope_id = scopes.len();
    let mut scope = ModuleScope {
        namespace: m.namespace.clone(),
        uses: m.uses.clone(),
        ..ModuleScope::default()
    };
    let mut alloc_gid = |explicit_dc: Option<u128>| -> u128 {
        if let Some(id) = explicit_dc {
            id
        } else {
            let id = SYNTH_LOCAL_GID_BASE.saturating_add(*synth_counter);
            *synth_counter = synth_counter.saturating_add(1);
            id
        }
    };

    for s in m.structs {
        let gid = alloc_gid(s.dc_id);
        scope.local_types.insert(s.name.clone(), gid);
        decls.push(RawGraphDeclInput {
            gid,
            value_node_id: val_node_id,
            namespace: m.namespace.clone(),
            target_crate,
            target_mod_path: target_mod_path.to_vec(),
            module_scope_id: Some(scope_id),
            payload: RawGraphDeclPayload::Struct(s),
        });
    }
    for b in m.brands {
        let gid = alloc_gid(b.dc_id);
        scope.local_types.insert(b.name.clone(), gid);
        decls.push(RawGraphDeclInput {
            gid,
            value_node_id: val_node_id,
            namespace: m.namespace.clone(),
            target_crate,
            target_mod_path: target_mod_path.to_vec(),
            module_scope_id: Some(scope_id),
            payload: RawGraphDeclPayload::Brand(b),
        });
    }
    for e in m.enums {
        let gid = alloc_gid(e.dc_id);
        scope.local_types.insert(e.name.clone(), gid);
        decls.push(RawGraphDeclInput {
            gid,
            value_node_id: val_node_id,
            namespace: m.namespace.clone(),
            target_crate,
            target_mod_path: target_mod_path.to_vec(),
            module_scope_id: Some(scope_id),
            payload: RawGraphDeclPayload::Enum(e),
        });
    }
    for c in m.consts {
        let gid = alloc_gid(c.dc_id);
        scope
            .local_consts
            .entry(c.name.clone())
            .or_default()
            .push(gid);
        decls.push(RawGraphDeclInput {
            gid,
            value_node_id: val_node_id,
            namespace: m.namespace.clone(),
            target_crate,
            target_mod_path: target_mod_path.to_vec(),
            module_scope_id: Some(scope_id),
            payload: RawGraphDeclPayload::Const(c),
        });
    }

    let mut entry_step_gid = None;
    let total_routines = m.routines.len();
    for (r_idx, mut r) in m.routines.into_iter().enumerate() {
        let is_owner_entry = owner_gid_opt.is_some()
            && (r.name == "step"
                || r.dc_id == owner_gid_opt
                || (total_routines == 1 && r_idx == 0));
        let gid = if is_owner_entry && let Some(ogid) = owner_gid_opt {
            r.dc_id = Some(ogid);
            entry_step_gid = Some(ogid);
            ogid
        } else {
            let g = alloc_gid(r.dc_id);
            if r.name == "step" {
                entry_step_gid = Some(g);
            }
            g
        };
        scope
            .local_routines
            .entry(r.name.clone())
            .or_default()
            .push(gid);
        decls.push(RawGraphDeclInput {
            gid,
            value_node_id: val_node_id,
            namespace: m.namespace.clone(),
            target_crate,
            target_mod_path: target_mod_path.to_vec(),
            module_scope_id: Some(scope_id),
            payload: RawGraphDeclPayload::Routine(r),
        });
    }
    scopes.push(scope);
    entry_step_gid
}

fn collect_direct_dc_refs_in_raw_type(ty: &RawType, out: &mut BTreeSet<u128>) {
    match ty {
        RawType::List(i)
        | RawType::Buf(i)
        | RawType::Option(i)
        | RawType::Result(i) => collect_direct_dc_refs_in_raw_type(i, out),
        RawType::Tuple(elems) => {
            for e in elems {
                collect_direct_dc_refs_in_raw_type(e, out);
            }
        }
        RawType::Struct(SymRef::Dc(gid)) | RawType::Nominal(SymRef::Dc(gid)) => {
            out.insert(*gid);
        }
        _ => {}
    }
}

fn collect_direct_dc_refs_in_expr(expr: &ExprNode, out: &mut BTreeSet<u128>) {
    match expr {
        ExprNode::DcLit(_)
        | ExprNode::Bool(_)
        | ExprNode::Int(_)
        | ExprNode::Bytes(_)
        | ExprNode::StringLit(_)
        | ExprNode::ErrorTag(_)
        | ExprNode::Break
        | ExprNode::Continue
        | ExprNode::Fault
        | ExprNode::Nop => {}
        ExprNode::ValueRef { ty, target } => {
            if let Some(t) = ty {
                collect_direct_dc_refs_in_raw_type(t, out);
            }
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
        }
        ExprNode::List { elem_ty, elems } => {
            collect_direct_dc_refs_in_raw_type(elem_ty, out);
            for e in elems {
                collect_direct_dc_refs_in_expr(e, out);
            }
        }
        ExprNode::TupleNew(elems) | ExprNode::Block(elems) => {
            for e in elems {
                collect_direct_dc_refs_in_expr(e, out);
            }
        }
        ExprNode::PosStructNew { target, fields } => {
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
            for f in fields {
                collect_direct_dc_refs_in_expr(f, out);
            }
        }
        ExprNode::NamedStructNew { target, fields } => {
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
            for f in fields {
                collect_direct_dc_refs_in_expr(&f.value, out);
            }
        }
        ExprNode::PosField { base, .. }
        | ExprNode::NamedField { base, .. }
        | ExprNode::UnwrapNominal(base)
        | ExprNode::Propagate(base)
        | ExprNode::Unary { arg: base, .. } => {
            collect_direct_dc_refs_in_expr(base, out);
        }
        ExprNode::PosWith { base, value, .. }
        | ExprNode::NamedWith { base, value, .. }
        | ExprNode::While {
            cond: base,
            body: value,
        }
        | ExprNode::Binary {
            left: base,
            right: value,
            ..
        } => {
            collect_direct_dc_refs_in_expr(base, out);
            collect_direct_dc_refs_in_expr(value, out);
        }
        ExprNode::ForEach {
            elem_ty,
            list,
            body,
            ..
        } => {
            collect_direct_dc_refs_in_raw_type(elem_ty, out);
            collect_direct_dc_refs_in_expr(list, out);
            collect_direct_dc_refs_in_expr(body, out);
        }
        ExprNode::BufNew { elem_ty, cap } => {
            collect_direct_dc_refs_in_raw_type(elem_ty, out);
            collect_direct_dc_refs_in_expr(cap, out);
        }
        ExprNode::Let { ty, init, .. } => {
            collect_direct_dc_refs_in_raw_type(ty, out);
            if let Some(e) = init {
                collect_direct_dc_refs_in_expr(e, out);
            }
        }
        ExprNode::Const { ty, value, .. } => {
            collect_direct_dc_refs_in_raw_type(ty, out);
            collect_direct_dc_refs_in_expr(value, out);
        }
        ExprNode::Set { ty, value, .. } => {
            if let Some(t) = ty {
                collect_direct_dc_refs_in_raw_type(t, out);
            }
            collect_direct_dc_refs_in_expr(value, out);
        }
        ExprNode::NestedRoutine(r) => {
            collect_direct_dc_refs_in_raw_type(&r.ret_ty, out);
            for p in &r.params {
                collect_direct_dc_refs_in_raw_type(&p.ty, out);
            }
            collect_direct_dc_refs_in_expr(&r.body, out);
        }
        ExprNode::Call { target, args } => {
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
            for a in args {
                collect_direct_dc_refs_in_expr(a, out);
            }
        }
        ExprNode::InlineCall { routine, args } => {
            collect_direct_dc_refs_in_raw_type(&routine.ret_ty, out);
            for p in &routine.params {
                collect_direct_dc_refs_in_raw_type(&p.ty, out);
            }
            collect_direct_dc_refs_in_expr(&routine.body, out);
            for a in args {
                collect_direct_dc_refs_in_expr(a, out);
            }
        }
        ExprNode::If {
            cond,
            then_br,
            else_br,
        }
        | ExprNode::Ternary {
            a: cond,
            b: then_br,
            c: else_br,
            ..
        } => {
            collect_direct_dc_refs_in_expr(cond, out);
            collect_direct_dc_refs_in_expr(then_br, out);
            collect_direct_dc_refs_in_expr(else_br, out);
        }
        ExprNode::Return(opt) => {
            if let Some(e) = opt {
                collect_direct_dc_refs_in_expr(e, out);
            }
        }
        ExprNode::CheckedConv {
            dst_ty: target_ty,
            expr,
        }
        | ExprNode::Bitcast {
            dst_ty: target_ty,
            expr,
        }
        | ExprNode::TotalConv {
            dst_ty: target_ty,
            expr,
        }
        | ExprNode::OptionSome {
            inner_ty: target_ty,
            value: expr,
        }
        | ExprNode::ResultOk {
            ok_ty: target_ty,
            value: expr,
        }
        | ExprNode::ResultErr {
            ok_ty: target_ty,
            err: expr,
        }
        | ExprNode::WrapNominal {
            target_ty,
            inner: expr,
        } => {
            collect_direct_dc_refs_in_raw_type(target_ty, out);
            collect_direct_dc_refs_in_expr(expr, out);
        }
        ExprNode::OptionNone(t) => collect_direct_dc_refs_in_raw_type(t, out),
        ExprNode::EnumVariant {
            target, payload, ..
        } => {
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
            if let Some(p) = payload {
                collect_direct_dc_refs_in_expr(p, out);
            }
        }
        ExprNode::Match {
            scrutinee,
            arms,
            fallback,
        } => {
            collect_direct_dc_refs_in_expr(scrutinee, out);
            for arm in arms {
                if let Some((bt, _)) = &arm.bind {
                    collect_direct_dc_refs_in_raw_type(bt, out);
                }
                collect_direct_dc_refs_in_expr(&arm.body, out);
            }
            if let Some(fb) = fallback {
                collect_direct_dc_refs_in_expr(fb, out);
            }
        }
    }
}

fn compute_decl_merkle_hashes(
    decls: &[RawGraphDeclInput],
    scopes: &[ModuleScope],
) -> BTreeMap<u128, [u8; 32]> {
    let mut ns_to_idx: BTreeMap<Vec<String>, usize> = BTreeMap::new();
    let mut ns_members: Vec<Vec<usize>> = Vec::new();
    let mut gid_to_idx: std::collections::HashMap<u128, usize> =
        std::collections::HashMap::with_capacity(decls.len());

    let mut decl_ns_idx: Vec<Option<usize>> = Vec::with_capacity(decls.len());
    for (idx, d) in decls.iter().enumerate() {
        gid_to_idx.insert(d.gid, idx);
        if let Some(ref ns) = d.namespace {
            let nidx = if let Some(&existing) = ns_to_idx.get(ns) {
                existing
            } else {
                let next = ns_members.len();
                ns_to_idx.insert(ns.clone(), next);
                ns_members.push(Vec::new());
                next
            };
            if let Some(slot) = ns_members.get_mut(nidx) {
                slot.push(idx);
            }
            decl_ns_idx.push(Some(nidx));
        } else {
            decl_ns_idx.push(None);
        }
    }

    const IMPLICIT_STAGER_STD_GIDS: &[u128] = &[
        8_589_980_641,
        8_589_980_642,
        8_589_980_643,
        8_589_982_082,
        8_589_982_083,
        8_589_982_093,
        8_589_982_094,
        8_589_982_095,
        8_589_982_096,
        8_589_982_097,
        8_589_982_098,
        8_589_982_099,
        8_589_982_101,
        8_589_982_102,
        8_589_982_103,
        8_589_982_104,
        8_589_982_105,
        8_589_982_106,
        8_589_982_107,
        8_589_982_113,
        8_589_982_117,
        8_589_982_122,
        8_589_982_127,
        8_589_982_128,
        8_589_982_129,
        8_589_982_134,
        8_589_982_135,
        8_589_982_136,
        8_589_982_139,
        8_589_982_140,
        8_589_982_142,
        8_589_982_143,
        8_589_982_144,
        8_589_982_145,
        8_589_982_146,
        8_589_982_151,
        8_589_982_153,
        8_589_982_154,
        8_589_982_155,
        8_589_982_156,
        8_589_982_157,
        8_589_982_158,
        8_589_982_159,
        8_589_982_160,
        8_589_982_161,
        8_589_982_162,
        8_589_982_163,
        8_589_982_164,
        8_589_982_165,
        8_589_982_166,
        8_589_982_167,
        8_589_982_168,
        8_589_982_169,
        8_589_982_170,
        8_589_982_173,
        8_589_982_177,
        8_589_984_707,
        8_589_984_708,
        8_589_987_672,
        8_589_987_673,
        8_589_992_731,
    ];

    let mut decl_direct_deps: Vec<Vec<usize>> = Vec::with_capacity(decls.len());
    let mut decl_direct_ns_deps: Vec<Vec<usize>> =
        Vec::with_capacity(decls.len());
    for (idx, d) in decls.iter().enumerate() {
        let mut raw_gids = BTreeSet::new();
        raw_gids.extend(IMPLICIT_STAGER_STD_GIDS.iter().copied());
        let mut ns_deps = Vec::new();
        if d.module_scope_id.is_some()
            && let Some(nidx) = decl_ns_idx.get(idx).copied().flatten()
        {
            ns_deps.push(nidx);
        }
        if let Some(sid) = d.module_scope_id
            && let Some(sc) = scopes.get(sid)
        {
            raw_gids.extend(sc.local_types.values().copied());
            for v in sc.local_consts.values() {
                raw_gids.extend(v.iter().copied());
            }
            for v in sc.local_routines.values() {
                raw_gids.extend(v.iter().copied());
            }
            for u in &sc.uses {
                if let Some(&unidx) = ns_to_idx.get(&u.ns_segs) {
                    ns_deps.push(unidx);
                }
            }
        }
        match &d.payload {
            RawGraphDeclPayload::Struct(s) => {
                for f in &s.fields {
                    collect_direct_dc_refs_in_raw_type(&f.ty, &mut raw_gids);
                }
            }
            RawGraphDeclPayload::Brand(b) => {
                collect_direct_dc_refs_in_raw_type(&b.inner_ty, &mut raw_gids);
            }
            RawGraphDeclPayload::Enum(e) => {
                for v in &e.variants {
                    if let Some(pt) = &v.payload {
                        collect_direct_dc_refs_in_raw_type(pt, &mut raw_gids);
                    }
                }
            }
            RawGraphDeclPayload::Const(c) => {
                collect_direct_dc_refs_in_raw_type(&c.ty, &mut raw_gids);
                collect_direct_dc_refs_in_expr(&c.value, &mut raw_gids);
            }
            RawGraphDeclPayload::Routine(r) => {
                collect_direct_dc_refs_in_raw_type(&r.ret_ty, &mut raw_gids);
                for p in &r.params {
                    collect_direct_dc_refs_in_raw_type(&p.ty, &mut raw_gids);
                }
                collect_direct_dc_refs_in_expr(&r.body, &mut raw_gids);
            }
        }
        let dep_indices: Vec<usize> = raw_gids
            .into_iter()
            .filter_map(|g| gid_to_idx.get(&g).copied())
            .collect();
        ns_deps.sort_unstable();
        ns_deps.dedup();
        decl_direct_deps.push(dep_indices);
        decl_direct_ns_deps.push(ns_deps);
    }

    let compute_closure_sha =
        |seed_decls: &[usize], seed_ns: Option<usize>| -> [u8; 32] {
            let mut visited_decl = vec![false; decls.len()];
            let mut visited_ns = vec![false; ns_members.len()];
            let mut stack: Vec<usize> = Vec::new();
            if let Some(nidx) = seed_ns
                && let Some(slot) = visited_ns.get_mut(nidx)
            {
                *slot = true;
                if let Some(ms) = ns_members.get(nidx) {
                    for &m in ms {
                        if let Some(dslot) = visited_decl.get_mut(m)
                            && !*dslot
                        {
                            *dslot = true;
                            stack.push(m);
                        }
                    }
                }
            }
            for &sd in seed_decls {
                if let Some(dslot) = visited_decl.get_mut(sd)
                    && !*dslot
                {
                    *dslot = true;
                    stack.push(sd);
                }
            }
            while let Some(cur) = stack.pop() {
                if let Some(ndeps) = decl_direct_ns_deps.get(cur) {
                    for &nidx in ndeps {
                        if let Some(nslot) = visited_ns.get_mut(nidx)
                            && !*nslot
                        {
                            *nslot = true;
                            if let Some(ms) = ns_members.get(nidx) {
                                for &m in ms {
                                    if let Some(dslot) = visited_decl.get_mut(m)
                                        && !*dslot
                                    {
                                        *dslot = true;
                                        stack.push(m);
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(ddeps) = decl_direct_deps.get(cur) {
                    for &dep in ddeps {
                        if let Some(dslot) = visited_decl.get_mut(dep)
                            && !*dslot
                        {
                            *dslot = true;
                            stack.push(dep);
                        }
                    }
                }
            }

            let mut reachable_pairs: Vec<(u128, u128)> = Vec::new();
            for (i, &vis) in visited_decl.iter().enumerate() {
                if vis && let Some(d) = decls.get(i) {
                    reachable_pairs.push((d.gid, d.value_node_id));
                }
            }
            reachable_pairs.sort_unstable_by_key(|(g, _)| *g);
            let mut hasher = Sha256::new();
            hasher.update(b"ctb-decl-merkle-closure-v2");
            for (rgid, vnid) in reachable_pairs {
                hasher.update(rgid.to_le_bytes());
                hasher.update(vnid.to_le_bytes());
            }
            hasher.finalize().into()
        };

    let mut ns_closure_sha: Vec<[u8; 32]> =
        Vec::with_capacity(ns_members.len());
    for nidx in 0..ns_members.len() {
        ns_closure_sha.push(compute_closure_sha(&[], Some(nidx)));
    }

    let mut out = BTreeMap::new();
    for (idx, d) in decls.iter().enumerate() {
        let closure_sha = if d.module_scope_id.is_some()
            && let Some(nidx) = decl_ns_idx.get(idx).copied().flatten()
            && let Some(&csha) = ns_closure_sha.get(nidx)
        {
            csha
        } else {
            compute_closure_sha(&[idx], None)
        };
        let mut hasher = Sha256::new();
        hasher.update(b"ctb-decl-merkle-v2");
        hasher.update(d.gid.to_le_bytes());
        hasher.update(d.value_node_id.to_le_bytes());
        hasher.update(closure_sha);
        out.insert(d.gid, hasher.finalize().into());
    }
    out
}

fn collect_snapshot_raw_decls(
    sg: &SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    is_head: bool,
    synth_counter: &mut u128,
) -> Result<(Vec<RawGraphDeclInput>, Vec<ModuleScope>, BTreeMap<u128, u128>)> {
    let items = sg.discover_all_computable_stagel_items()?;
    let mut decls = Vec::with_capacity(items.len());
    let mut scopes = Vec::new();
    let mut module_entry_routine_by_subj: BTreeMap<u128, u128> = BTreeMap::new();

    for (subj, gid, val_node_id, dc_chars) in items {
        let meta = sg.resolve_stagel_routine_metadata(subj)?;
        // Reason for fallback: unnamed standalone routines/items synthesize a deterministic `item_<slug>` identifier.
        let fallback_name = meta
            .name
            .clone()
            .unwrap_or_else(|| format!("item_{}", dc_gid_slug(gid)));
        let decoded = match decode_graph_item_tokens(
            &dc_chars,
            resolver,
            Some((meta.is_pub, Some(gid), &fallback_name)),
        ) {
            Ok(d) => d,
            Err(err) if !is_head => {
                return Err(err);
            }
            Err(err) => {
                return Err(err).with_context(|| {
                    format!(
                        "Failed decoding HEAD StageL/StageR graph node {subj} (value node l{val_node_id})"
                    )
                });
            }
        };

        let target_crate = if is_head {
            CrateBucket::for_head_namespace(meta.home_namespace.as_deref())
        } else {
            CrateBucket::Umbrella
        };
        // Reason for fallback: unnamespaced standalone items in `Umbrella` group under `unnamespaced`.
        let target_mod_path = meta
            .home_namespace
            .clone()
            .unwrap_or_else(|| vec![String::from("unnamespaced")]);

        match decoded {
            DecodedGraphItem::Struct(mut s) => {
                s.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    s.name.clone_from(n);
                }
                s.dc_id = Some(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: val_node_id,
                    namespace: meta.home_namespace,
                    target_crate,
                    target_mod_path,
                    module_scope_id: None,
                    payload: RawGraphDeclPayload::Struct(s),
                });
            }
            DecodedGraphItem::Brand(mut b) => {
                b.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    b.name.clone_from(n);
                }
                b.dc_id = Some(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: val_node_id,
                    namespace: meta.home_namespace,
                    target_crate,
                    target_mod_path,
                    module_scope_id: None,
                    payload: RawGraphDeclPayload::Brand(b),
                });
            }
            DecodedGraphItem::Enum(mut e) => {
                e.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    e.name.clone_from(n);
                }
                e.dc_id = Some(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: val_node_id,
                    namespace: meta.home_namespace,
                    target_crate,
                    target_mod_path,
                    module_scope_id: None,
                    payload: RawGraphDeclPayload::Enum(e),
                });
            }
            DecodedGraphItem::Const(mut c) => {
                c.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    c.name.clone_from(n);
                }
                c.dc_id = Some(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: val_node_id,
                    namespace: meta.home_namespace,
                    target_crate,
                    target_mod_path,
                    module_scope_id: None,
                    payload: RawGraphDeclPayload::Const(c),
                });
            }
            DecodedGraphItem::Routine(mut r) => {
                r.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    r.name.clone_from(n);
                }
                r.dc_id = Some(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: val_node_id,
                    namespace: meta.home_namespace,
                    target_crate,
                    target_mod_path,
                    module_scope_id: None,
                    payload: RawGraphDeclPayload::Routine(r),
                });
            }
            DecodedGraphItem::Module(mut m) => {
                if m.namespace.is_none() {
                    m.namespace.clone_from(&meta.home_namespace);
                }
                let mod_crate = if is_head {
                    CrateBucket::for_head_namespace(m.namespace.as_deref())
                } else {
                    CrateBucket::Umbrella
                };
                // Reason for fallback: unnamespaced standalone modules emit under `unnamespaced/mod_<slug>`.
                let mod_path = m.namespace.clone().unwrap_or_else(|| {
                    vec![
                        String::from("unnamespaced"),
                        format!("mod_{}", dc_gid_slug(gid)),
                    ]
                });
                if let Some(entry_gid) = ingest_module_into_decls(
                    m,
                    Some(gid),
                    val_node_id,
                    mod_crate,
                    &mod_path,
                    &mut decls,
                    &mut scopes,
                    synth_counter,
                ) {
                    module_entry_routine_by_subj.insert(gid, entry_gid);
                }
            }
        }
    }

    propagate_private_item_home_namespaces(&mut decls, is_head);

    Ok((decls, scopes, module_entry_routine_by_subj))
}

/// Propagates `home_namespace` from namespaced routines/items to private
/// per-declaration types and constants (`d.namespace.is_none() && d.module_scope_id.is_none()`,
/// which do not carry standalone `Dc 646` / `Dc 598` namespace edges in the graph
/// and can only be referenced by items from their own defining module).
fn propagate_private_item_home_namespaces(
    decls: &mut [RawGraphDeclInput],
    is_head: bool,
) {
    let mut gid_to_idx: std::collections::HashMap<u128, usize> =
        std::collections::HashMap::with_capacity(decls.len());
    for (idx, d) in decls.iter().enumerate() {
        gid_to_idx.insert(d.gid, idx);
    }
    let mut direct_deps: Vec<Vec<usize>> = Vec::with_capacity(decls.len());
    for d in decls.iter() {
        let mut raw_gids = BTreeSet::new();
        match &d.payload {
            RawGraphDeclPayload::Struct(s) => {
                for f in &s.fields {
                    collect_direct_dc_refs_in_raw_type(&f.ty, &mut raw_gids);
                }
            }
            RawGraphDeclPayload::Brand(b) => {
                collect_direct_dc_refs_in_raw_type(&b.inner_ty, &mut raw_gids);
            }
            RawGraphDeclPayload::Enum(e) => {
                for v in &e.variants {
                    if let Some(pt) = &v.payload {
                        collect_direct_dc_refs_in_raw_type(pt, &mut raw_gids);
                    }
                }
            }
            RawGraphDeclPayload::Const(c) => {
                collect_direct_dc_refs_in_raw_type(&c.ty, &mut raw_gids);
                collect_direct_dc_refs_in_expr(&c.value, &mut raw_gids);
            }
            RawGraphDeclPayload::Routine(r) => {
                collect_direct_dc_refs_in_raw_type(&r.ret_ty, &mut raw_gids);
                for p in &r.params {
                    collect_direct_dc_refs_in_raw_type(&p.ty, &mut raw_gids);
                }
                collect_direct_dc_refs_in_expr(&r.body, &mut raw_gids);
            }
        }
        direct_deps.push(
            raw_gids
                .into_iter()
                .filter_map(|g| gid_to_idx.get(&g).copied())
                .collect(),
        );
    }

    loop {
        let mut changed = false;
        for caller_idx in 0..decls.len() {
            let Some(caller_ns) =
                decls.get(caller_idx).and_then(|d| d.namespace.clone())
            else {
                continue;
            };
            let Some(deps) = direct_deps.get(caller_idx) else {
                continue;
            };
            for &dep_idx in deps {
                if let Some(dep) = decls.get_mut(dep_idx)
                    && dep.namespace.is_none()
                    && dep.module_scope_id.is_none()
                {
                    dep.target_crate = if is_head {
                        CrateBucket::for_head_namespace(Some(&caller_ns))
                    } else {
                        CrateBucket::Umbrella
                    };
                    dep.target_mod_path.clone_from(&caller_ns);
                    dep.namespace = Some(caller_ns.clone());
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn synthetic_graph_descriptor_sha256(
    target_gid: u128,
    rev_sha256: &[u8; 32],
    abi_kind_tag: u8,
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-graph-substitute-desc-v3");
    hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
    hasher.update(target_gid.to_le_bytes());
    hasher.update([abi_kind_tag]);
    hasher.update(rev_sha256);
    hasher.finalize().into()
}

fn format_byte_array_32(bytes: &[u8; 32]) -> String {
    let parts: Vec<String> = bytes.iter().map(|b| format!("0x{b:02x}")).collect();
    format!("[{}]", parts.join(", "))
}

/// Generates all per-crate `.generated.rs` files (`<crate_subdir>/<rel_path> -> source`)
/// for an ordered [`LedgerNode`] slice.
///
/// # Errors
/// Returns an error if `HEAD` discovery, Stage 0 `.WASM` transpilation, or
/// StageL/StageR `graph_to_rust` transpilation fails.
#[allow(
    clippy::too_many_lines,
    reason = "Coordinates Stage 0 .WASM emission, HEAD StageL/StageR/ComputableDcDocument graph_to_rust compilation, historical test-pin delta generation, and unified registry emission in one deterministic pass"
)]
pub fn generate_crate_files_for_nodes(
    nodes: &[LedgerNode],
    repo_root: Option<&Path>,
    seed_without_computable_docs: bool,
    codegen_hex: &str,
) -> Result<(BTreeMap<String, String>, usize)> {
    ensure!(!nodes.is_empty(), "Supplied LedgerNode slice must not be empty");
    let mut ordered_nodes = nodes.to_vec();
    ordered_nodes.sort_by_key(|n| n.id);
    let head_id = ordered_nodes
        .last()
        .map(|n| n.id)
        .context("Empty ordered LedgerNode slice")?;

    let all_code_events = collect_code_event_node_ids_sorted(&ordered_nodes);
    // Reason for fallback: graphs with zero code-event statements span from the first node ID.
    let head_span_min = all_code_events
        .last()
        .copied()
        .unwrap_or_else(|| ordered_nodes.first().map_or(head_id, |n| n.id));

    let (head_sg, head_resolver) =
        build_snapshot_resolver(&ordered_nodes, head_id, true)?
            .context("Failed building HEAD SeedGraphIndex + DatasetRuleResolver")?;

    let allowlisted_pins = collect_allowlisted_test_pins(repo_root, head_id);

    // -------------------------------------------------------------------------
    // Pass A: Stage 0 `.WASM` targets (`HEAD` + allowlisted historical pins)
    // -------------------------------------------------------------------------
    let mut stage0_wasm_by_sha: BTreeMap<[u8; 32], (String, String)> =
        BTreeMap::new();
    let mut stage0_regs_by_sha: BTreeMap<[u8; 32], DescriptorRegistration> =
        BTreeMap::new();
    let mut compiled_target_count = 0usize;

    let mut eval_pins_for_wasm: Vec<(u128, bool)> = allowlisted_pins
        .iter()
        .copied()
        .map(|p| (p, false))
        .collect();
    eval_pins_for_wasm.push((head_id, true));

    for (pin_id, is_head) in eval_pins_for_wasm {
        let snap_pair = if is_head {
            Some((Arc::clone(&head_sg), Arc::clone(&head_resolver)))
        } else {
            build_snapshot_resolver(&ordered_nodes, pin_id, false)?
        };
        let Some((sg, res)) = snap_pair else {
            continue;
        };
        let targets = match sg.discover_stage0_wasm_substitute_targets(is_head) {
            Ok(t) => t,
            Err(err) if !is_head => {
                warn_fmt!(
                    "Skipping Stage 0 target discovery at historical pin l{pin_id}: {err:#}"
                );
                continue;
            }
            Err(err) => return Err(err),
        };
        for target in targets {
            let rev_sha256 =
                match sg.compute_substitute_target_revision_sha256(&target) {
                    Ok(d) => d,
                    Err(err) if !is_head => {
                        warn_fmt!(
                            "Skipping historical Stage 0 revision {} @ l{pin_id}: {err:#}",
                            target.subject
                        );
                        continue;
                    }
                    Err(err) => return Err(err),
                };
            let wasm_bytes = match compile_system_substitute_target_wasm_bytes(
                &target,
                res.as_ref(),
            ) {
                Ok(b) => b,
                Err(err) if !is_head => {
                    warn_fmt!(
                        "Skipping historical Stage 0 WASM {} @ l{pin_id}: {err:#}",
                        target.subject
                    );
                    continue;
                }
                Err(err) => return Err(err),
            };
            let label = format!("{}@l{pin_id}", target.subject);
            if let Err(err) = validate_wasm_for_substitute(&label, &wasm_bytes)
            {
                if !is_head {
                    continue;
                }
                return Err(err);
            }
            let wasm_sha256: [u8; 32] = Sha256::digest(&wasm_bytes).into();
            if !stage0_wasm_by_sha.contains_key(&wasm_sha256) {
                let sha_hex = encode_hex_lower(&wasm_sha256);
                // Reason for fallback: SHA-256 hex digest is always 64 chars.
                let short_sha = sha_hex.get(..16).unwrap_or(&sha_hex);
                let mod_ident = format!("w_{short_sha}");
                let rust_src = transpile_wasm_to_safe_rust(
                    &wasm_bytes,
                    &TranspileWasmOptions {
                        name: &label,
                        input_sha256_hex: None,
                    },
                )?
                .replace("\nuse crate::utilities::*;\n", "\n");
                stage0_wasm_by_sha.insert(wasm_sha256, (mod_ident, rust_src));
            }
            // Reason for fallback: `wasm_sha256` was just inserted into `stage0_wasm_by_sha` immediately above.
            let mod_ident = stage0_wasm_by_sha
                .get(&wasm_sha256)
                .map(|(m, _)| m.clone())
                .unwrap_or_default();
            let reg = stage0_regs_by_sha.entry(wasm_sha256).or_insert_with(|| {
                DescriptorRegistration {
                    desc_expr: format!(
                        "ctb_sub_std_core::stage0_wasm::{mod_ident}::descriptor()"
                    ),
                    aliases: BTreeSet::new(),
                    pin_spans: Vec::new(),
                }
            });
            reg.aliases.insert((target.global_id, rev_sha256));
            let span = if is_head {
                (head_span_min, head_id)
            } else {
                (pin_id, pin_id)
            };
            reg.pin_spans.push((
                target.global_id,
                target.kind.abi_kind_tag(),
                span.0,
                span.1,
            ));
            compiled_target_count = compiled_target_count.saturating_add(1);
        }
    }

    // -------------------------------------------------------------------------
    // Pass B: `HEAD` StageL 3 / StageR 3 items & standalone `ComputableDcDocument`s
    // -------------------------------------------------------------------------
    let mut synth_counter = 1u128;
    let (mut head_decls, mut head_scopes, mut head_mod_entry_by_subj) =
        collect_snapshot_raw_decls(
            &head_sg,
            head_resolver.as_ref(),
            true,
            &mut synth_counter,
        )?;
    let head_merkle_by_gid = compute_decl_merkle_hashes(&head_decls, &head_scopes);

    let head_targets = head_sg.discover_system_wasm_substitute_targets()?;
    if !seed_without_computable_docs {
        #[cfg(feature = "use-substitutes")]
        ctb_wasm_substitutes::ensure_registered();

        let f1682_dc =
            DcChar::from_u128(DcShorthand::Format(1682).to_global_id()?);

        for target in &head_targets {
            if target.kind != SystemWasmSubstituteTargetKind::ComputableDcDocument
            {
                continue;
            }
            let (def_node_id, doc_chars) = head_sg
                .resolve_computable_dc_document_decomposition_tokens(
                    target.subject,
                )?
                .with_context(|| {
                    format!(
                        "Computable Dc document {} missing active decomposition",
                        target.subject
                    )
                })?;
            let sr3_mstr = run_graph_stager_dcs_routine_with_quota(
                f1682_dc,
                &doc_chars,
                head_resolver.as_ref(),
                None,
            )
            .with_context(|| {
                format!(
                    "Failed lowering computable Dc document {} via f1682",
                    target.subject
                )
            })?
            .context(
                "Missing active f1682 (Dc string to StageR 3 Dcs) routine in System graph",
            )?;
            let sr3_chars: Vec<DcChar> =
                sr3_mstr.to_dc_string()?.chars().collect();
            let decoded = decode_graph_item_tokens(
                &sr3_chars,
                head_resolver.as_ref(),
                None,
            )
            .with_context(|| {
                format!(
                    "Failed decoding f1682 StageR 3 output for computable Dc document {}",
                    target.subject
                )
            })?;
            let DecodedGraphItem::Module(m) = decoded else {
                bail!(
                    "Expected f1682 output for computable Dc document {} to be a StageR 3 module",
                    target.subject
                );
            };
            let doc_mod_path = vec![
                String::from("unnamespaced"),
                format!("doc_{}", dc_gid_slug(target.global_id)),
            ];
            let step_gid = ingest_module_into_decls(
                m,
                None,
                def_node_id,
                CrateBucket::Umbrella,
                &doc_mod_path,
                &mut head_decls,
                &mut head_scopes,
                &mut synth_counter,
            )
            .with_context(|| {
                format!(
                    "f1682 StageR 3 module for computable Dc document {} lacked a `step` routine",
                    target.subject
                )
            })?;
            head_mod_entry_by_subj.insert(target.global_id, step_gid);
        }
    }

    let head_env = GraphEnv::build(head_decls, head_scopes)?;
    let mut head_entry_shims = Vec::new();
    let mut graph_desc_specs: Vec<(
        String,
        String,
        [u8; 32],
        u128,
        [u8; 32],
        u8,
        u128,
        u128,
    )> = Vec::new();

    for target in &head_targets {
        if is_stage0_wasm_target(target) {
            continue;
        }
        if seed_without_computable_docs
            && target.kind == SystemWasmSubstituteTargetKind::ComputableDcDocument
        {
            continue;
        }
        // Reason for fallback: per-declaration routine nodes use their own `target.global_id` directly.
        let routine_gid = head_mod_entry_by_subj
            .get(&target.global_id)
            .copied()
            .unwrap_or(target.global_id);
        let rdef = head_env.routines.get(&routine_gid).with_context(|| {
            format!(
                "Discovered runnable graph target {} (routine {}) missing from GraphEnv",
                target.subject,
                dc_gid_slug(routine_gid)
            )
        })?;
        let abi = match target.kind {
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
            | SystemWasmSubstituteTargetKind::StageLRoutineBytes
            | SystemWasmSubstituteTargetKind::StageRConverter { .. }
            | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
                EntrypointAbiKind::BytesRoutine { routine_gid }
            }
            SystemWasmSubstituteTargetKind::StageLRoutineDcs
            | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                EntrypointAbiKind::DcsRoutine { routine_gid }
            }
            SystemWasmSubstituteTargetKind::ComputableDcDocument => {
                EntrypointAbiKind::DirectStepRoutine {
                    step_routine_gid: routine_gid,
                }
            }
            _ => continue,
        };
        let kind_tag = target.kind.abi_kind_tag();
        let shim_ident = format!(
            "entry_step_{}_k{kind_tag}",
            dc_gid_slug(target.global_id)
        );
        let shim_loc = RustItemLoc {
            crate_bucket: rdef.loc.crate_bucket,
            mod_path: rdef.loc.mod_path.clone(),
            ident: shim_ident.clone(),
        };
        let step_fn_expr = shim_loc.format_from(CrateBucket::Umbrella);
        head_entry_shims.push(EntrypointShimSpec {
            shim_ident,
            loc: shim_loc,
            abi,
        });
        let rev_sha256 =
            head_sg.compute_substitute_target_revision_sha256(target)?;
        let synth_wasm_sha = synthetic_graph_descriptor_sha256(
            target.global_id,
            &rev_sha256,
            kind_tag,
        );
        graph_desc_specs.push((
            format!("{}@HEAD", target.subject),
            step_fn_expr,
            synth_wasm_sha,
            target.global_id,
            rev_sha256,
            kind_tag,
            head_span_min,
            head_id,
        ));
        compiled_target_count = compiled_target_count.saturating_add(1);
    }

    // -------------------------------------------------------------------------
    // Pass C: Allowlisted Historical StageR Test/Fallback Pins (`>= l8589993123`)
    // -------------------------------------------------------------------------
    let mut historical_pin_files: BTreeMap<String, String> = BTreeMap::new();
    let mut historical_pin_mods: Vec<String> = Vec::new();
    let mut fallback_hist_wasm_mods: Vec<(String, String)> = Vec::new();

    for &pin_id in &allowlisted_pins {
        {
            if pin_id < FIRST_STAGER_DC_2608_PIN_NODE_ID {
                continue;
            }
            let Some((pin_sg, pin_res)) =
                build_snapshot_resolver(&ordered_nodes, pin_id, false)?
            else {
                continue;
            };
            let Ok(pin_targets) = pin_sg.discover_system_wasm_substitute_targets()
            else {
                continue;
            };
            let non_wasm_targets: Vec<SystemWasmSubstituteTarget> = pin_targets
                .into_iter()
                .filter(|t| {
                    !is_stage0_wasm_target(t)
                        && t.kind
                            != SystemWasmSubstituteTargetKind::ComputableDcDocument
                })
                .collect();
            if non_wasm_targets.is_empty() {
                continue;
            }

            // First check which targets already have identical closure SHA-256 to HEAD!
            let mut changed_targets = Vec::new();
            for t in non_wasm_targets {
                let Ok(rev_sha) =
                    pin_sg.compute_substitute_target_revision_sha256(&t)
                else {
                    continue;
                };
                let kind_tag = t.kind.abi_kind_tag();
                if let Some((_, step_expr, wasm_sha, _, _, _, _, _)) =
                    graph_desc_specs.iter().find(|spec| {
                        spec.3 == t.global_id
                            && spec.4 == rev_sha
                            && spec.5 == kind_tag
                    })
                {
                    graph_desc_specs.push((
                        format!("{}@l{pin_id}", t.subject),
                        step_expr.clone(),
                        *wasm_sha,
                        t.global_id,
                        rev_sha,
                        kind_tag,
                        pin_id,
                        pin_id,
                    ));
                    compiled_target_count =
                        compiled_target_count.saturating_add(1);
                } else {
                    changed_targets.push((t, rev_sha));
                }
            }
            if changed_targets.is_empty() {
                continue;
            }

            let pin_mod_ident = format!("pin_l{pin_id}");
            let try_graph_delta = (|| -> Result<(
                EmittedCrateTree,
                Vec<(
                    String,
                    String,
                    [u8; 32],
                    u128,
                    [u8; 32],
                    u8,
                    u128,
                    u128,
                )>,
            )> {
                let (mut p_decls, p_scopes, p_mod_entry) =
                    collect_snapshot_raw_decls(
                        &pin_sg,
                        pin_res.as_ref(),
                        false,
                        &mut synth_counter,
                    )?;
                let p_merkle = compute_decl_merkle_hashes(&p_decls, &p_scopes);
                for d in &mut p_decls {
                    if let (Some(pm), Some(hm)) =
                        (p_merkle.get(&d.gid), head_merkle_by_gid.get(&d.gid))
                        && pm == hm
                    {
                        let head_loc_opt = head_env
                            .structs
                            .get(&d.gid)
                            .map(|x| &x.loc)
                            .or_else(|| {
                                head_env.brands.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.enums.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.consts.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.routines.get(&d.gid).map(|x| &x.loc)
                            });
                        if let Some(hloc) = head_loc_opt
                            && hloc.crate_bucket != CrateBucket::Umbrella
                        {
                            d.target_crate = hloc.crate_bucket;
                            d.target_mod_path.clone_from(&hloc.mod_path);
                            continue;
                        }
                    }
                    let mut sub_path = vec![
                        String::from("historical_pins"),
                        pin_mod_ident.clone(),
                    ];
                    sub_path.extend(d.target_mod_path.iter().cloned());
                    d.target_crate = CrateBucket::Umbrella;
                    d.target_mod_path = sub_path;
                }

                let mut p_env = GraphEnv::build(p_decls, p_scopes)?;
                let mut p_shims = Vec::new();
                let mut p_specs = Vec::new();
                for (t, rev_sha) in &changed_targets {
                    // Reason for fallback: per-declaration routine nodes use `t.global_id` directly.
                    let rgid = p_mod_entry
                        .get(&t.global_id)
                        .copied()
                        .unwrap_or(t.global_id);
                    let rdef = p_env
                        .routines
                        .get(&rgid)
                        .context("Missing historical routine in p_env")?;
                    let abi = match t.kind {
                        SystemWasmSubstituteTargetKind::StageLConverter {
                            ..
                        }
                        | SystemWasmSubstituteTargetKind::StageLRoutineBytes
                        | SystemWasmSubstituteTargetKind::StageRConverter {
                            ..
                        }
                        | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
                            EntrypointAbiKind::BytesRoutine {
                                routine_gid: rgid,
                            }
                        }
                        SystemWasmSubstituteTargetKind::StageLRoutineDcs
                        | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                            EntrypointAbiKind::DcsRoutine { routine_gid: rgid }
                        }
                        _ => continue,
                    };
                    let kind_tag = t.kind.abi_kind_tag();
                    let shim_ident = format!(
                        "entry_step_{}_k{kind_tag}",
                        dc_gid_slug(t.global_id)
                    );
                    let shim_loc = RustItemLoc {
                        crate_bucket: CrateBucket::Umbrella,
                        mod_path: if rdef.loc.crate_bucket
                            == CrateBucket::Umbrella
                        {
                            rdef.loc.mod_path.clone()
                        } else {
                            vec![
                                String::from("historical_pins"),
                                pin_mod_ident.clone(),
                                String::from("shims"),
                            ]
                        },
                        ident: shim_ident.clone(),
                    };
                    let step_expr = shim_loc.format_from(CrateBucket::Umbrella);
                    p_shims.push(EntrypointShimSpec {
                        shim_ident,
                        loc: shim_loc,
                        abi,
                    });
                    let synth_sha = synthetic_graph_descriptor_sha256(
                        t.global_id,
                        rev_sha,
                        kind_tag,
                    );
                    p_specs.push((
                        format!("{}@l{pin_id}", t.subject),
                        step_expr,
                        synth_sha,
                        t.global_id,
                        *rev_sha,
                        kind_tag,
                        pin_id,
                        pin_id,
                    ));
                }
                prune_unreachable_in_crate(
                    &mut p_env,
                    CrateBucket::Umbrella,
                    &p_shims,
                )?;
                let p_tree = compile_graph_env_single_crate(
                    &p_env,
                    CrateBucket::Umbrella,
                    &p_shims,
                    &[],
                    false,
                )?;
                Ok((p_tree, p_specs))
            })();

            match try_graph_delta {
                Ok((p_tree, p_specs)) => {
                    let mut had_tail_sccs = false;
                    for (rel_p, content) in p_tree.files {
                        if rel_p == "mod.generated.rs" {
                            continue;
                        }
                        let rewritten = content.replace(
                            "crate::__tail_sccs::",
                            &format!(
                                "crate::historical_pins::{pin_mod_ident}::__tail_sccs::"
                            ),
                        );
                        // `p_tree` files already start with `historical_pins/pin_l<pin_id>...`
                        // (plus optional `__tail_sccs.generated.rs` if `p_tree` had mutual tail SCCs).
                        if rel_p == "__tail_sccs.generated.rs" {
                            let scoped_rel = format!(
                                "historical_pins/{pin_mod_ident}/__tail_sccs.generated.rs"
                            );
                            historical_pin_files.insert(scoped_rel, rewritten);
                            had_tail_sccs = true;
                        } else if rel_p != "historical_pins.generated.rs" {
                            historical_pin_files.insert(rel_p, rewritten);
                        }
                    }
                    if had_tail_sccs {
                        let pin_root_key = format!(
                            "historical_pins/{pin_mod_ident}.generated.rs"
                        );
                        let entry = historical_pin_files
                            .entry(pin_root_key)
                            .or_insert_with(|| GENERATED_RUST_HEADER.to_owned());
                        let _ = writeln!(
                            entry,
                            "#[path = \"{pin_mod_ident}/__tail_sccs.generated.rs\"]\npub mod __tail_sccs;"
                        );
                    }
                    historical_pin_mods.push(pin_mod_ident);
                    compiled_target_count =
                        compiled_target_count.saturating_add(p_specs.len());
                    graph_desc_specs.extend(p_specs);
                }
                Err(err) => {
                    eprintln!(
                        "[generate-wasm-substitutes] historical pin l{pin_id} graph_to_rust delta fallback: {err:#}"
                    );
                    if seed_without_computable_docs {
                        continue;
                    }
                    // Pre-invariant early historical pin fallback (e.g. Nov 2026 StageR drafts):
                    // compile only the critical bootstrap/fallback entrypoints at `pin_id` via `wasm_to_rust`.
                    for (t, rev_sha) in &changed_targets {
                        let is_critical_hist = matches!(
                            t.subject,
                            DcShorthand::Short(2608 | 1939)
                                | DcShorthand::Format(1681 | 1684)
                        );
                        if !is_critical_hist {
                            continue;
                        }
                        let Ok(wasm_bytes) =
                            compile_system_substitute_target_wasm_bytes(
                                t,
                                pin_res.as_ref(),
                            )
                        else {
                            continue;
                        };
                        let label = format!("{}@l{pin_id}", t.subject);
                        if validate_wasm_for_substitute(&label, &wasm_bytes)
                            .is_err()
                        {
                            continue;
                        }
                        let wasm_sha: [u8; 32] =
                            Sha256::digest(&wasm_bytes).into();
                        let sha_hex = encode_hex_lower(&wasm_sha);
                        // Reason for fallback: SHA-256 hex digest is always 64 chars.
                        let short_sha = sha_hex.get(..16).unwrap_or(&sha_hex);
                        let fmod = format!("hw_{short_sha}");
                        if !fallback_hist_wasm_mods
                            .iter()
                            .any(|(m, _)| m == &fmod)
                        {
                            let rust_src = transpile_wasm_to_safe_rust(
                                &wasm_bytes,
                                &TranspileWasmOptions {
                                    name: &label,
                                    input_sha256_hex: None,
                                },
                            )?
                            .replace("\nuse crate::utilities::*;\n", "\n");
                            fallback_hist_wasm_mods.push((fmod.clone(), rust_src));
                        }
                        let reg = stage0_regs_by_sha
                            .entry(wasm_sha)
                            .or_insert_with(|| DescriptorRegistration {
                                desc_expr: format!(
                                    "crate::historical_wasm::{fmod}::descriptor()"
                                ),
                                aliases: BTreeSet::new(),
                                pin_spans: Vec::new(),
                            });
                        reg.aliases.insert((t.global_id, *rev_sha));
                        reg.pin_spans.push((
                            t.global_id,
                            t.kind.abi_kind_tag(),
                            pin_id,
                            pin_id,
                        ));
                        compiled_target_count =
                            compiled_target_count.saturating_add(1);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Pass D: Emit all 5 static overlaid crate trees + Stage 0 + Registry
    // -------------------------------------------------------------------------
    let mut umbrella_extras: Vec<(&str, &str)> =
        vec![("registry", "registry.generated.rs")];
    if !historical_pin_mods.is_empty() {
        umbrella_extras.push(("historical_pins", "historical_pins.generated.rs"));
    }
    if !fallback_hist_wasm_mods.is_empty() {
        umbrella_extras.push(("historical_wasm", "historical_wasm.generated.rs"));
    }

    let crate_trees = compile_graph_env_crates(
        &head_env,
        &head_entry_shims,
        &umbrella_extras,
    )?;

    let mut all_files: BTreeMap<String, String> = BTreeMap::new();
    for (bucket, tree) in crate_trees {
        let sub = bucket.output_subdir();
        for (rel, src) in tree.files {
            all_files.insert(format!("{sub}/{rel}"), src);
        }
    }

    // Emit `std_core/stage0_wasm.generated.rs` and `std_core/stage0_wasm/*.generated.rs`.
    let mut s0_root = GENERATED_RUST_HEADER.to_owned();
    for (mod_ident, src) in stage0_wasm_by_sha.values() {
        all_files.insert(
            format!("std_core/stage0_wasm/{mod_ident}.generated.rs"),
            src.clone(),
        );
        let _ = writeln!(
            s0_root,
            "#[path = \"stage0_wasm/{mod_ident}.generated.rs\"]\npub mod {mod_ident};"
        );
    }
    all_files.insert("std_core/stage0_wasm.generated.rs".to_owned(), s0_root);

    // Emit `umbrella/historical_pins.generated.rs` + children if present.
    if !historical_pin_mods.is_empty() {
        historical_pin_mods.sort();
        historical_pin_mods.dedup();
        let mut hp_root = GENERATED_RUST_HEADER.to_owned();
        for pmod in &historical_pin_mods {
            let _ = writeln!(
                hp_root,
                "#[path = \"historical_pins/{pmod}.generated.rs\"]\npub mod {pmod};"
            );
        }
        all_files.insert(
            "umbrella/historical_pins.generated.rs".to_owned(),
            hp_root,
        );
        for (rel, src) in historical_pin_files {
            all_files.insert(format!("umbrella/{rel}"), src);
        }
    }

    // Emit `umbrella/historical_wasm.generated.rs` + children if present.
    if !fallback_hist_wasm_mods.is_empty() {
        let mut hw_root = GENERATED_RUST_HEADER.to_owned();
        for (fmod, src) in &fallback_hist_wasm_mods {
            all_files.insert(
                format!("umbrella/historical_wasm/{fmod}.generated.rs"),
                src.clone(),
            );
            let _ = writeln!(
                hw_root,
                "#[path = \"historical_wasm/{fmod}.generated.rs\"]\npub mod {fmod};"
            );
        }
        all_files.insert(
            "umbrella/historical_wasm.generated.rs".to_owned(),
            hw_root,
        );
    }

    // Emit `umbrella/registry.generated.rs` (first without trailing manifest hashes,
    // then append deterministic `@file` SHA-256 lines for every sibling file!).
    let mut reg_body = GENERATED_RUST_HEADER.to_owned();
    let _ = writeln!(reg_body, "// codegen-sha256: {codegen_hex}");
    let _ = writeln!(reg_body, "// watermark-node-id: {head_id}");
    let _ = writeln!(
        reg_body,
        "// seeded-only: {}",
        u8::from(seed_without_computable_docs)
    );
    reg_body.push_str(
        "use ctb_wasm_substitute_rt::{\n\
         \x20   GraphSubstituteInstance, SubstituteModuleMeta, WasmSubstituteDescriptor,\n\
         \x20   WasmSubstituteInstance, register_substitute,\n\
         \x20   register_substitute_bundled_pin_span,\n\
         \x20   register_substitute_graph_target_alias,\n\
         };\n\n",
    );

    // Emit static `WasmSubstituteDescriptor` constructors for every unique
    // `(step_fn_expr, synth_wasm_sha)` graph target.
    let mut unique_graph_descs: BTreeMap<
        [u8; 32],
        (
            usize,
            String,
            String,
            BTreeSet<(u128, [u8; 32])>,
            Vec<(u128, u8, u128, u128)>,
        ),
    > = BTreeMap::new();
    for (
        label,
        step_expr,
        synth_sha,
        tgid,
        rev_sha,
        kind_tag,
        min_pin,
        max_pin,
    ) in graph_desc_specs
    {
        let next_idx = unique_graph_descs.len();
        let entry = unique_graph_descs.entry(synth_sha).or_insert_with(|| {
            (
                next_idx,
                label,
                step_expr,
                BTreeSet::new(),
                Vec::new(),
            )
        });
        entry.3.insert((tgid, rev_sha));
        entry.4.push((tgid, kind_tag, min_pin, max_pin));
    }

    for (synth_sha, (d_idx, label, step_expr, aliases, _)) in &unique_graph_descs
    {
        let mut gt_lines = Vec::with_capacity(aliases.len());
        for (tgid, rsha) in aliases {
            gt_lines.push(format!(
                "    ({tgid}u128, {}),",
                format_byte_array_32(rsha)
            ));
        }
        let _ = writeln!(
            reg_body,
            "const GRAPH_TARGETS_{d_idx}: &[(u128, [u8; 32])] = &[\n{}\n];\n\
             const META_{d_idx}: SubstituteModuleMeta = SubstituteModuleMeta {{\n\
             \x20   name: {label:?},\n\
             \x20   accounting_version: {WASM_RESOURCE_ACCOUNTING_VERSION}u32,\n\
             \x20   wasm_sha256: {},\n\
             \x20   entry_func_name: \"step\",\n\
             \x20   has_start_func: false,\n\
             \x20   initial_memory_pages: 1usize,\n\
             \x20   initial_table_elements: 0usize,\n\
             \x20   static_data_end: 64usize,\n\
             \x20   num_memories: 1usize,\n\
             \x20   num_tables: 0usize,\n\
             \x20   graph_targets: GRAPH_TARGETS_{d_idx},\n\
             }};\n\
             fn inst_{d_idx}() -> Box<dyn WasmSubstituteInstance> {{\n\
             \x20   GraphSubstituteInstance::new_boxed(META_{d_idx}, {step_expr})\n\
             }}\n\
             const DESC_{d_idx}: WasmSubstituteDescriptor = WasmSubstituteDescriptor {{\n\
             \x20   meta: META_{d_idx},\n\
             \x20   instantiate: inst_{d_idx},\n\
             }};\n",
            gt_lines.join("\n"),
            format_byte_array_32(synth_sha),
        );
    }

    reg_body.push_str("pub fn register_all() {\n");
    for reg in stage0_regs_by_sha.values() {
        let _ = writeln!(reg_body, "    let d = {};", reg.desc_expr);
        reg_body.push_str("    register_substitute(d);\n");
        for (tgid, rsha) in &reg.aliases {
            let _ = writeln!(
                reg_body,
                "    register_substitute_graph_target_alias(d, {tgid}u128, {});",
                format_byte_array_32(rsha)
            );
        }
        for &(tgid, ktag, min_p, max_p) in &reg.pin_spans {
            let _ = writeln!(
                reg_body,
                "    register_substitute_bundled_pin_span(d, {tgid}u128, {ktag}u8, {min_p}u128, {max_p}u128);"
            );
        }
    }
    for (d_idx, _, _, _, spans) in unique_graph_descs.values() {
        let _ = writeln!(reg_body, "    register_substitute(DESC_{d_idx});");
        for &(tgid, ktag, min_p, max_p) in spans {
            let _ = writeln!(
                reg_body,
                "    register_substitute_bundled_pin_span(DESC_{d_idx}, {tgid}u128, {ktag}u8, {min_p}u128, {max_p}u128);"
            );
        }
    }
    reg_body.push_str("}\n\n");

    // Emit `domain.stamp` for all 5 crate subdirectories.
    let stamp_content = format!(
        "{codegen_hex} {head_id} {}\n",
        u8::from(seed_without_computable_docs)
    );
    for bucket in CrateBucket::ALL {
        all_files.insert(
            format!("{}/domain.stamp", bucket.output_subdir()),
            stamp_content.clone(),
        );
    }

    // Append deterministic `@manifest-v3` file-hash table covering all sibling files.
    let _ = writeln!(reg_body, "{MANIFEST_BEGIN_MARKER}");
    for (rel_path, content) in &all_files {
        let sha: [u8; 32] = Sha256::digest(content.as_bytes()).into();
        let _ = writeln!(
            reg_body,
            "// @file {rel_path} {}",
            encode_hex_lower(&sha)
        );
    }
    let _ = writeln!(reg_body, "{MANIFEST_END_MARKER}");
    all_files.insert("umbrella/registry.generated.rs".to_owned(), reg_body);

    Ok((all_files, compiled_target_count))
}

/// Programmatic entrypoint generating all substitute files for an arbitrary
/// [`LedgerNode`] slice.
///
/// # Errors
/// Returns an error if discovery or transpilation fails.
pub fn generate_substitutes_for_nodes(
    nodes: &[LedgerNode],
    _input_sha256_hex: Option<&str>,
) -> Result<(BTreeMap<String, String>, usize)> {
    let codegen_hex = encode_hex_lower(&codegen_fingerprint_sha256());
    generate_crate_files_for_nodes(nodes, None, false, &codegen_hex)
}

fn parse_manifest_v3(content: &str) -> Result<Option<PersistedManifestV3>> {
    let mut codegen_hex: Option<String> = None;
    let mut wm_id: Option<u128> = None;
    let mut seeded_only: Option<bool> = None;
    for line in content.lines().take(32) {
        if let Some(rest) = line.strip_prefix("// codegen-sha256: ") {
            codegen_hex = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("// watermark-node-id: ")
            && let Ok(v) = rest.trim().parse::<u128>()
        {
            wm_id = Some(v);
        } else if let Some(rest) = line.strip_prefix("// seeded-only: ") {
            seeded_only = Some(rest.trim() != "0");
        }
    }
    let (Some(codegen_sha256_hex), Some(watermark_node_id), Some(seeded_only)) =
        (codegen_hex, wm_id, seeded_only)
    else {
        return Ok(None);
    };

    let mut in_manifest = false;
    let mut found_end = false;
    let mut files_sha256 = BTreeMap::new();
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
        if let Some(rest) = trimmed.strip_prefix("// @file ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [rel_path, sha_hex] = parts.as_slice() else {
                return Ok(None);
            };
            files_sha256
                .insert((*rel_path).to_owned(), decode_sha256_hex(sha_hex)?);
        }
    }
    if !found_end || files_sha256.is_empty() {
        return Ok(None);
    }
    Ok(Some(PersistedManifestV3 {
        codegen_sha256_hex,
        watermark_node_id,
        seeded_only,
        files_sha256,
    }))
}

fn collect_disk_files_recursive(
    base_dir: &Path,
    dir: &Path,
    out: &mut BTreeSet<String>,
) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry_res in fs::read_dir(dir).with_context(|| {
        format!("Failed to read substitute directory {}", dir.display())
    })? {
        let entry = entry_res?;
        let path = entry.path();
        let ft = entry.file_type()?;
        if ft.is_dir() {
            collect_disk_files_recursive(base_dir, &path, out)?;
        } else if ft.is_file() {
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if fname.starts_with('.') && fname.ends_with(".tmp") {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(base_dir) {
                out.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(())
}

fn remove_empty_dirs_recursive(base_dir: &Path, dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry_res in fs::read_dir(dir)? {
        let entry = entry_res?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            remove_empty_dirs_recursive(base_dir, &path)?;
        }
    }
    if dir != base_dir && fs::read_dir(dir)?.next().is_none() {
        fs::remove_dir(dir).with_context(|| {
            format!("Failed removing empty directory {}", dir.display())
        })?;
    }
    Ok(())
}

fn verify_disk_matches_manifest(
    out_dir: &Path,
    manifest: &PersistedManifestV3,
) -> Result<()> {
    let mut disk_files = BTreeSet::new();
    collect_disk_files_recursive(out_dir, out_dir, &mut disk_files)?;
    let mut expected_files: BTreeSet<String> =
        manifest.files_sha256.keys().cloned().collect();
    expected_files.insert("umbrella/registry.generated.rs".to_owned());

    if disk_files != expected_files {
        let missing: Vec<&str> = expected_files
            .difference(&disk_files)
            .map(String::as_str)
            .collect();
        let orphaned: Vec<&str> = disk_files
            .difference(&expected_files)
            .map(String::as_str)
            .collect();
        bail!(
            "Generated substitute file set mismatch in {}: missing={missing:?}, orphaned={orphaned:?}",
            out_dir.display()
        );
    }

    for (rel, expected_sha) in &manifest.files_sha256 {
        let path = out_dir.join(rel);
        let bytes = fs::read(&path).with_context(|| {
            format!("Missing generated substitute file {}", path.display())
        })?;
        let actual: [u8; 32] = Sha256::digest(&bytes).into();
        ensure!(
            &actual == expected_sha,
            "Generated substitute file {} content hash mismatch on disk",
            path.display()
        );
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncMode {
    VerifiedClean,
    UpToDate,
    Regenerated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SyncOutcome {
    mode: SyncMode,
    compiled_targets: usize,
    updated_files: usize,
}

fn sync_substitutes_dir_with_nodes(
    out_dir: &Path,
    repo_root: Option<&Path>,
    head_watermark_id: u128,
    codegen_digest: &[u8; 32],
    opts: &GenerateOptions,
    load_nodes: impl FnOnce() -> Result<Vec<LedgerNode>>,
) -> Result<SyncOutcome> {
    let codegen_hex = encode_hex_lower(codegen_digest);
    // Reason for fallback: SHA-256 hex digest is always 64 ASCII chars.
    let short_hex = codegen_hex.get(..12).unwrap_or(&codegen_hex);
    let registry_path = out_dir.join("umbrella/registry.generated.rs");

    if opts.check {
        let reg_str = fs::read_to_string(&registry_path).with_context(|| {
            format!(
                "Substitute registry missing during --check: {}; run ./scripts/generate-wasm-substitutes",
                registry_path.display()
            )
        })?;
        let manifest = parse_manifest_v3(&reg_str)?.with_context(|| {
            format!(
                "Substitute registry {} lacks @manifest-v3 metadata; run ./scripts/generate-wasm-substitutes",
                registry_path.display()
            )
        })?;
        ensure!(
            !manifest.seeded_only,
            "Substitute registry {} is an incomplete bootstrap seed pass; run ./scripts/generate-wasm-substitutes",
            registry_path.display()
        );
        ensure!(
            manifest.codegen_sha256_hex == codegen_hex,
            "Generated substitute codegen-sha256 mismatch; run ./scripts/generate-wasm-substitutes"
        );
        ensure!(
            manifest.watermark_node_id == head_watermark_id,
            "Generated substitutes are at watermark l{}, expected l{head_watermark_id}; run ./scripts/generate-wasm-substitutes",
            manifest.watermark_node_id
        );
        verify_disk_matches_manifest(out_dir, &manifest)?;
        println!(
            "[generate-wasm-substitutes] verified clean ({short_hex} @ l{head_watermark_id}, {} files)",
            manifest.files_sha256.len().saturating_add(1)
        );
        return Ok(SyncOutcome {
            mode: SyncMode::VerifiedClean,
            compiled_targets: 0,
            updated_files: 0,
        });
    }

    if !opts.force
        && let Ok(reg_str) = fs::read_to_string(&registry_path)
        && let Ok(Some(manifest)) = parse_manifest_v3(&reg_str)
        && manifest.codegen_sha256_hex == codegen_hex
        && manifest.watermark_node_id == head_watermark_id
        && manifest.seeded_only == opts.seed_without_computable_docs
        && verify_disk_matches_manifest(out_dir, &manifest).is_ok()
    {
        return Ok(SyncOutcome {
            mode: SyncMode::UpToDate,
            compiled_targets: 0,
            updated_files: 0,
        });
    }

    let nodes = load_nodes()?;
    let (generated_files, compiled_targets) = generate_crate_files_for_nodes(
        &nodes,
        repo_root,
        opts.seed_without_computable_docs,
        &codegen_hex,
    )?;

    let mut existing_disk = BTreeSet::new();
    collect_disk_files_recursive(out_dir, out_dir, &mut existing_disk)?;

    let mut updated_files = 0usize;
    let mut total_bytes = 0usize;
    for (rel, content) in &generated_files {
        total_bytes = total_bytes.saturating_add(content.len());
        let path = out_dir.join(rel);
        if fs::read_to_string(&path).ok().as_deref() != Some(content.as_str()) {
            write_atomic(&path, content)?;
            updated_files = updated_files.saturating_add(1);
        }
    }

    for old_rel in &existing_disk {
        if !generated_files.contains_key(old_rel) {
            let orphan = out_dir.join(old_rel);
            fs::remove_file(&orphan).with_context(|| {
                format!(
                    "Failed removing orphaned generated substitute file {}",
                    orphan.display()
                )
            })?;
        }
    }
    if out_dir.is_dir() {
        remove_empty_dirs_recursive(out_dir, out_dir)?;
    }

    println!(
        "[generate-wasm-substitutes] synchronized {} files ({updated_files} updated; {total_bytes} bytes across {compiled_targets} runnable targets; {short_hex} @ l{head_watermark_id}{})",
        generated_files.len(),
        if opts.seed_without_computable_docs {
            ", seed-pass"
        } else {
            ""
        }
    );

    Ok(SyncOutcome {
        mode: SyncMode::Regenerated,
        compiled_targets,
        updated_files,
    })
}

/// Runs the substitute generator over `repo_root` with `opts`.
///
/// # Errors
/// Returns an error if `--check` fails or if discovery/transpilation/file I/O fails.
pub fn run_generator(repo_root: &Path, opts: &GenerateOptions) -> Result<()> {
    #[cfg(feature = "use-substitutes")]
    if !opts.check && !opts.seed_without_computable_docs {
        ctb_wasm_substitutes::ensure_registered();
    }

    let out_dir = substitutes_output_dir(repo_root);
    let codegen_digest = codegen_fingerprint_sha256();
    let head_watermark_id = read_graph_head_watermark_node_id(repo_root)?;
    let graph_bundles_dir =
        repo_root.join(ctb_formats_dcdata::ctbnbdl::GRAPH_BUNDLES_REL_PATH);

    let _ = sync_substitutes_dir_with_nodes(
        &out_dir,
        Some(repo_root),
        head_watermark_id,
        &codegen_digest,
        opts,
        || {
            SeedGraphIndex::load_merged_nodes_from_disk_graph_dir(
                &graph_bundles_dir,
            )
        },
    )?;
    Ok(())
}

/// Parses CLI arguments and executes [`run_generator`].
///
/// # Errors
/// Returns an error on unknown CLI flags or generator failure.
pub fn run_cli() -> Result<()> {
    let mut opts = GenerateOptions::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--force" => opts.force = true,
            "--check" => opts.check = true,
            "--offline" => {}
            "--seed-without-computable-docs" => {
                opts.seed_without_computable_docs = true;
            }
            other => bail!(
                "Unknown flag '{other}'; supported: --force, --check, --offline, --seed-without-computable-docs"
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
    use ctb_formats_dcdata::wat::wat_to_dc_shorthands;
    use std::cell::Cell;

    fn make_raw_wasm_tokens(ret_const: u32) -> Vec<DcShorthand> {
        let wat = format!(
            "(module (memory (export \"memory\") 1) (func (export \"main\") (result i32) (i32.const {ret_const})))"
        );
        wat_to_dc_shorthands(&wat).expect("Valid test WAT")
    }

    #[crate::ctb_test]
    fn test_sync_substitutes_up_to_date_check_and_regeneration() -> Result<()> {
        let test_dir = ctb_utilities::testing::try_get_test_storage_dir()
            .context("Missing per-test storage dir")?;
        let out_dir = test_dir.join("graph-substitutes");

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

        // 1. Initial generation
        let loads = Cell::new(0usize);
        let out1 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || {
                loads.set(loads.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(loads.get(), 1);
        assert_eq!(out1.mode, SyncMode::Regenerated);
        assert_eq!(out1.compiled_targets, 1);
        assert!(out_dir.join("std_core/mod.generated.rs").is_file());
        assert!(out_dir.join("std_core/stage0_wasm.generated.rs").is_file());
        assert!(out_dir.join("umbrella/registry.generated.rs").is_file());
        assert!(out_dir.join("umbrella/domain.stamp").is_file());

        // 2. Up-to-date normal run AND `--check` do not invoke `load_nodes`!
        let noop_loads = Cell::new(0usize);
        let out_noop = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || {
                noop_loads.set(noop_loads.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(out_noop.mode, SyncMode::UpToDate);
        let out_chk = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions {
                check: true,
                ..GenerateOptions::default()
            },
            || {
                noop_loads.set(noop_loads.get() + 1);
                Ok(Vec::new())
            },
        )?;
        assert_eq!(out_chk.mode, SyncMode::VerifiedClean);
        assert_eq!(noop_loads.get(), 0);

        // 3. Advancing watermark fails `--check` before sync and passes after sync.
        assert!(
            sync_substitutes_dir_with_nodes(
                &out_dir,
                None,
                node_b.id,
                &codegen_v1,
                &GenerateOptions {
                    check: true,
                    ..GenerateOptions::default()
                },
                || Ok(Vec::new()),
            )
            .is_err()
        );
        let out2 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_b.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(out2.mode, SyncMode::Regenerated);
        assert_eq!(out2.compiled_targets, 2);

        let out_chk2 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_b.id,
            &codegen_v1,
            &GenerateOptions {
                check: true,
                ..GenerateOptions::default()
            },
            || Ok(Vec::new()),
        )?;
        assert_eq!(out_chk2.mode, SyncMode::VerifiedClean);
        Ok(())
    }
}
