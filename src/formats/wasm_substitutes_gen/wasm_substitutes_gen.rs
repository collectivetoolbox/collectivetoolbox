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

mod emit_and_sync;
pub use emit_and_sync::*;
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

fn first_stager_dc_2608_pin() -> Result<u128> {
    ctb_formats_dcstring::converters::wasm::kernel_pin_constant_u128(
        "firstStagerDc2608Pin",
    )
}

/// Loads historical fallback pins from `std/runtime/kernel_pin` in the System graph.
fn fixed_historical_fallback_pins() -> Result<Vec<u128>> {
    use ctb_formats_dcstring::converters::wasm::kernel_pin_constant_u128;

    Ok(vec![
        8_589_993_361,
        kernel_pin_constant_u128("firstGraphRuntimeDisplayPin")?,
        kernel_pin_constant_u128("preDc2608BootstrapPin")?,
        kernel_pin_constant_u128("firstStableBundlerPin")?,
    ])
}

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
    hasher.update(b"ctb-graph-substitutes-codegen-v3.1");
    hasher.update(SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION.to_le_bytes());
    hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
    hasher.update(include_bytes!("wasm_substitutes_gen.rs"));
    hasher.update(include_bytes!("emit_and_sync.rs"));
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
    // Reason for fallback: empty fallback set is used only if bundled kernel_pin cannot be read.
    let fallback_pins = fixed_historical_fallback_pins().unwrap_or_default();
    let mut pins: BTreeSet<u128> = fallback_pins
        .into_iter()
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
            target,
            variant,
            payload,
        } => {
            if let SymRef::Dc(g) = target {
                out.insert(*g);
            }
            if let SymRef::Dc(vg) = variant {
                out.insert(*vg);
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
                if let SymRef::Dc(vg) = &arm.variant {
                    out.insert(*vg);
                }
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
        // Reason for fallback: unnamespaced standalone items in `Umbrella` group under `other`.
        let target_mod_path = meta
            .home_namespace
            .clone()
            .unwrap_or_else(|| vec![String::from("other")]);

        match decoded {
            DecodedGraphItem::Struct(mut s) => {
                s.is_pub = meta.is_pub;
                if let Some(ref n) = meta.name {
                    s.name.clone_from(n);
                }
                s.dc_id = Some(gid);
                if s.is_named {
                    for f in &mut s.fields {
                        if f.name.is_empty()
                            && let Some(fgid) = f.dc_id
                            && let Ok(fmeta) = sg
                                .resolve_stagel_routine_metadata(
                                    DcShorthand::from_global_id(fgid),
                                )
                            && let Some(fnm) = fmeta.name
                        {
                            f.name = fnm;
                        }
                    }
                }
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
                for v in &mut e.variants {
                    if v.name.is_empty()
                        && let Some(vgid) = v.dc_id
                        && let Ok(vmeta) = sg.resolve_stagel_routine_metadata(
                            DcShorthand::from_global_id(vgid),
                        )
                        && let Some(vnm) = vmeta.name
                    {
                        v.name = vnm;
                    }
                }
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
                // Reason for fallback: unnamespaced standalone modules emit under `other/mod_<slug>`.
                let mod_path = m.namespace.clone().unwrap_or_else(|| {
                    vec![
                        String::from("other"),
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
