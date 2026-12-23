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

//! Host offline WebAssembly-to-safe-Rust substitute transpiler with exact V2
//! structural-checkpoint metering (`V2CheckpointPlanner`) parity.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use anyhow::anyhow;
use ctb_formats_dcdata::tinywasm::types::{
    ConstInstruction, DataKind, ElementItem, ElementKind, ExternalKind,
    FuncType, Global, MemoryArch, TinyWasmModule, ValType,
};
use sha2::{Digest, Sha256};

use super::wasm::{
    CTB_CAPABILITY_YIELD_EXPORT, WASM_RESOURCE_ACCOUNTING_VERSION,
};

mod binary_readers;
mod emit_module;
mod lower_ctrl;
mod lower_ops;

use binary_readers::{
    SEC_CODE, V2CheckpointPlanner, WASM_HEADER, WasmBlockType,
    compute_static_data_end, eval_const_offset, read_blocktype, read_byte,
    read_memarg, read_sleb_i32, read_sleb_i64, read_uleb_u32,
};

pub use emit_module::*;

const MAX_FOLDED_EXPR_LEN: usize = 240;
const INLINE_NEVER_BYTECODE_THRESHOLD: usize = 512;

/// Options controlling generated Rust module metadata and source hashing.
#[derive(Debug, Clone, Copy, Default)]
pub struct TranspileWasmOptions<'a> {
    /// Human-readable substitute label (e.g. `"85899_75792"`).
    pub name: &'a str,
    /// Optional generator input fingerprint emitted as `// input-sha256: <hex>`.
    pub input_sha256_hex: Option<&'a str>,
}

/// Returns a deterministic SHA-256 fingerprint of the transpiler and V2 metering
/// planner sources so offline substitute regeneration invalidates whenever codegen changes.
#[must_use]
pub fn transpiler_fingerprint_sha256() -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-wasm-to-rust-v5.1");
    hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
    hasher.update(include_bytes!("wasm_to_rust.rs"));
    hasher.update(include_bytes!("wasm_to_rust/binary_readers.rs"));
    hasher.update(include_bytes!("wasm_to_rust/emit_module.rs"));
    hasher.update(include_bytes!("wasm_to_rust/lower_ctrl.rs"));
    hasher.update(include_bytes!("wasm_to_rust/lower_ops.rs"));
    hasher.update(include_bytes!("wasm/quota_state.rs"));
    hasher.finalize().into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum RustValTy {
    I32,
    I64,
    F32,
    F64,
    Ref,
}

impl RustValTy {
    fn from_val_type(vt: ValType) -> Result<Self> {
        match vt {
            ValType::I32 => Ok(Self::I32),
            ValType::I64 => Ok(Self::I64),
            ValType::F32 => Ok(Self::F32),
            ValType::F64 => Ok(Self::F64),
            ValType::RefFunc | ValType::RefExtern => Ok(Self::Ref),
            ValType::V128 => {
                bail!(
                    "WebAssembly SIMD v128 values are not supported in native substitutes"
                )
            }
        }
    }

    fn from_wire_byte(b: u8) -> Result<Self> {
        match b {
            0x7F => Ok(Self::I32),
            0x7E => Ok(Self::I64),
            0x7D => Ok(Self::F32),
            0x7C => Ok(Self::F64),
            0x70 | 0x6F => Ok(Self::Ref),
            0x7B => bail!(
                "WebAssembly SIMD v128 locals/blocks are not supported in native substitutes"
            ),
            other => {
                bail!("Unsupported WebAssembly value type byte {other:#04x}")
            }
        }
    }

    const fn rust_ty(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Ref => "Option<u32>",
        }
    }

    const fn zero_expr(self) -> &'static str {
        match self {
            Self::I32 => "0i32",
            Self::I64 => "0i64",
            Self::F32 => "0.0f32",
            Self::F64 => "0.0f64",
            Self::Ref => "None",
        }
    }

    const fn slug(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Ref => "ref",
        }
    }

    const fn array_idx(self) -> usize {
        match self {
            Self::I32 => 0,
            Self::I64 => 1,
            Self::F32 => 2,
            Self::F64 => 3,
            Self::Ref => 4,
        }
    }
}

fn slot_ident(depth: usize, ty: RustValTy) -> String {
    format!("s_{}_{depth}", ty.slug())
}

fn ret_type_expr(results: &[RustValTy]) -> String {
    match results {
        [] => "()".to_owned(),
        [single] => single.rust_ty().to_owned(),
        many => {
            let parts: Vec<&str> = many.iter().map(|t| t.rust_ty()).collect();
            format!("({})", parts.join(", "))
        }
    }
}

fn ret_sig_slug(results: &[RustValTy]) -> String {
    if results.is_empty() {
        "void".to_owned()
    } else {
        let parts: Vec<&str> = results.iter().map(|t| t.slug()).collect();
        parts.join("_")
    }
}

fn rust_i32_literal(v: i32) -> String {
    if v == i32::MIN {
        "i32::MIN".to_owned()
    } else {
        format!("{v}i32")
    }
}

fn rust_i64_literal(v: i64) -> String {
    if v == i64::MIN {
        "i64::MIN".to_owned()
    } else {
        format!("{v}i64")
    }
}

fn rust_f32_literal(v: f32) -> String {
    format!("f32::from_bits(0x{:08x}u32)", v.to_bits())
}

fn rust_f64_literal(v: f64) -> String {
    format!("f64::from_bits(0x{:016x}u64)", v.to_bits())
}

fn emit_agpl_banner(out: &mut String) {
    out.push_str(
        "// SPDX-License-Identifier: AGPL-3.0-or-later\n\
         /*\n\
         This file is part of Collective Toolbox, a database and document workspace and utilities.\n\
         Copyright (C) 2026 Collective Toolbox Developers\n\
         Contact: info@collectivetoolbox.com\n\
         \n\
         This program is free software: you can redistribute it and/or modify it under\n\
         the terms of the GNU Affero General Public License as published by the Free\n\
         Software Foundation, either version 3 of the License, or (at your option) any\n\
         later version.\n\
         \n\
         This program is distributed in the hope that it will be useful, but WITHOUT ANY\n\
         WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR\n\
         A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.\n\
         \n\
         You should have received a copy of the GNU Affero General Public License along\n\
         with this program.  If not, see <https://www.gnu.org/licenses/>.\n\
         */\n\
         \n",
    );
}

fn emit_agpl_header(
    out: &mut String,
    module_name: &str,
    input_sha256_hex: Option<&str>,
) {
    emit_agpl_banner(out);
    let _ = writeln!(
        out,
        "//! Generated native Rust WebAssembly substitute for `{module_name}`."
    );
    out.push_str(
        "//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.\n",
    );
    if let Some(hex) = input_sha256_hex {
        let _ = writeln!(out, "// input-sha256: {hex}");
    }
    out.push_str(
        "\n#[allow(\n    unused_imports,\n    clippy::wildcard_imports,\n    reason = \"Standard workspace module prelude\"\n)]\nuse crate::utilities::*;\n\n\
         #[allow(\n    unused_imports,\n    reason = \"Generated substitute runtime imports\"\n)]\n\
         use ctb_wasm_substitute_rt::{\n\
         \x20   InitFnPtr, SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,\n\
         \x20   WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,\n\
         \x20   WasmTable, WasmTrap, ops,\n\
         };\n\n",
    );
}

fn emit_bytes_const(out: &mut String, const_name: &str, bytes: &[u8]) {
    let _ = writeln!(out, "const {const_name}: &[u8] = b\"\\");
    let mut line = String::from("    ");
    for &b in bytes {
        let piece = if b == b'\\' {
            "\\\\".to_owned()
        } else if b == b'"' {
            "\\\"".to_owned()
        } else if b.is_ascii_graphic() {
            char::from(b).to_string()
        } else {
            format!("\\x{b:02x}")
        };
        if line.len().saturating_add(piece.len()) > 78 {
            line.push('\\');
            out.push_str(&line);
            out.push('\n');
            line.clear();
            line.push_str("    ");
        }
        line.push_str(&piece);
    }
    line.push_str("\";\n");
    out.push_str(&line);
}

struct CodeBodyRaw<'a> {
    non_param_locals: Vec<RustValTy>,
    code_bytes: &'a [u8],
}

fn extract_raw_code_bodies(wasm_bytes: &[u8]) -> Result<Vec<CodeBodyRaw<'_>>> {
    ensure!(
        wasm_bytes.len() >= WASM_HEADER.len()
            && wasm_bytes.get(..WASM_HEADER.len()) == Some(&WASM_HEADER),
        "Invalid WASM header when extracting Section 10 code bodies"
    );
    let mut pos = WASM_HEADER.len();
    let mut code_payload: Option<&[u8]> = None;
    while pos < wasm_bytes.len() {
        let sec_id = read_byte(wasm_bytes, &mut pos)?;
        let sec_len = usize::try_from(read_uleb_u32(wasm_bytes, &mut pos)?)?;
        let end = pos
            .checked_add(sec_len)
            .context("WASM section length overflow")?;
        let payload = wasm_bytes
            .get(pos..end)
            .context("WASM section extends past EOF")?;
        pos = end;
        if sec_id == SEC_CODE {
            code_payload = Some(payload);
            break;
        }
    }
    let Some(code_bytes) = code_payload else {
        return Ok(Vec::new());
    };
    let mut cpos = 0usize;
    let body_count = usize::try_from(read_uleb_u32(code_bytes, &mut cpos)?)?;
    let mut bodies = Vec::with_capacity(body_count);
    for _ in 0..body_count {
        let body_len = usize::try_from(read_uleb_u32(code_bytes, &mut cpos)?)?;
        let body_end = cpos
            .checked_add(body_len)
            .context("WASM function body length overflow")?;
        let raw = code_bytes
            .get(cpos..body_end)
            .context("WASM function body extends past Section 10")?;
        cpos = body_end;

        let mut bpos = 0usize;
        let group_count = read_uleb_u32(raw, &mut bpos)?;
        let mut non_param_locals = Vec::new();
        for _ in 0..group_count {
            let count = usize::try_from(read_uleb_u32(raw, &mut bpos)?)?;
            let vt = RustValTy::from_wire_byte(read_byte(raw, &mut bpos)?)?;
            non_param_locals
                .resize(non_param_locals.len().saturating_add(count), vt);
        }
        let instr_slice = raw.get(bpos..).context(
            "WASM function body truncated before instruction stream",
        )?;
        bodies.push(CodeBodyRaw {
            non_param_locals,
            code_bytes: instr_slice,
        });
    }
    Ok(bodies)
}

#[derive(Debug, Clone)]
struct FnSigInfo {
    params: Vec<RustValTy>,
    results: Vec<RustValTy>,
}

fn convert_func_type(ft: &FuncType) -> Result<FnSigInfo> {
    let mut params = Vec::with_capacity(ft.params.len());
    for &p in &ft.params {
        params.push(RustValTy::from_val_type(p)?);
    }
    let mut results = Vec::with_capacity(ft.results.len());
    for &r in &ft.results {
        results.push(RustValTy::from_val_type(r)?);
    }
    Ok(FnSigInfo { params, results })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntrySignatureKind {
    UnitToI32,
    I32PairToI32,
    UnitToUnit,
    I32PairToUnit,
}

fn classify_entry_sig(sig: &FnSigInfo) -> Result<EntrySignatureKind> {
    match (sig.params.as_slice(), sig.results.as_slice()) {
        ([], [RustValTy::I32]) => Ok(EntrySignatureKind::UnitToI32),
        ([RustValTy::I32, RustValTy::I32], [RustValTy::I32]) => {
            Ok(EntrySignatureKind::I32PairToI32)
        }
        ([], []) => Ok(EntrySignatureKind::UnitToUnit),
        ([RustValTy::I32, RustValTy::I32], []) => {
            Ok(EntrySignatureKind::I32PairToUnit)
        }
        _ => bail!(
            "Exported WASM entry function must have signature () -> i32, (i32, i32) -> i32, () -> (), or (i32, i32) -> ()"
        ),
    }
}

fn emit_const_instruction(
    instr: &ConstInstruction,
    globals: &[Global],
    global_prefix: &str,
) -> Result<String> {
    match instr {
        ConstInstruction::I32Const(v) => Ok(rust_i32_literal(*v)),
        ConstInstruction::I64Const(v) => Ok(rust_i64_literal(*v)),
        ConstInstruction::F32Const(v) => Ok(rust_f32_literal(*v)),
        ConstInstruction::F64Const(v) => Ok(rust_f64_literal(*v)),
        ConstInstruction::GlobalGet(idx) => {
            let idx_usize = usize::try_from(*idx)?;
            ensure!(
                idx_usize < globals.len(),
                "Constant expression global.get {idx_usize} out of bounds"
            );
            Ok(format!("{global_prefix}g{idx_usize}"))
        }
        ConstInstruction::RefNull(_) => Ok("None".to_owned()),
        ConstInstruction::RefFunc(idx) => Ok(format!("Some({idx}u32)")),
    }
}

fn eval_const_usize_expr(
    instr: &ConstInstruction,
    globals: &[Global],
) -> Result<usize> {
    if let Some(off) = eval_const_offset(instr, globals) {
        return Ok(off);
    }
    bail!("Unsupported active segment constant offset expression: {instr:?}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum GlobalSlot {
    HeapPtr,
    Typed(RustValTy, usize),
}

struct AnalyzedModule<'a> {
    name: &'a str,
    wasm_sha256: [u8; 32],
    parsed: TinyWasmModule,
    code_bodies: Vec<CodeBodyRaw<'a>>,
    initial_memory_pages: usize,
    initial_table_elements: usize,
    static_data_end: usize,
    block_types: Vec<FnSigInfo>,
    fn_sigs: Vec<FnSigInfo>,
    entry_name: &'static str,
    entry_idx: usize,
    entry_sig: EntrySignatureKind,
    memory_export_idx: Option<usize>,
    cap_yield_func_idx: Option<usize>,
    heap_ptr_global_idx: Option<usize>,
    global_slots: Vec<GlobalSlot>,
    scc_id: Vec<usize>,
    tail_target_fns: BTreeSet<usize>,
    has_self_tail: Vec<bool>,
}

struct CallGraphSummary {
    scc_id: Vec<usize>,
    tail_target_fns: BTreeSet<usize>,
    has_self_tail: Vec<bool>,
}

fn tarjan_scc_bottom_up(
    adj: &[Vec<usize>],
) -> Result<(Vec<usize>, Vec<usize>, Vec<Vec<usize>>)> {
    struct Frame {
        u: usize,
        edge_pos: usize,
    }

    let n = adj.len();
    let mut index: Vec<Option<usize>> = vec![None; n];
    let mut lowlink: Vec<usize> = vec![0; n];
    let mut on_stack: Vec<bool> = vec![false; n];
    let mut stack: Vec<usize> = Vec::new();
    let mut call_stack: Vec<Frame> = Vec::new();
    let mut next_index = 0usize;
    let mut sccs: Vec<Vec<usize>> = Vec::new();
    let mut scc_id: Vec<usize> = vec![0; n];

    for start in 0..n {
        if index.get(start).copied().flatten().is_some() {
            continue;
        }
        if let Some(slot) = index.get_mut(start) {
            *slot = Some(next_index);
        }
        if let Some(slot) = lowlink.get_mut(start) {
            *slot = next_index;
        }
        next_index = next_index.saturating_add(1);
        if let Some(slot) = on_stack.get_mut(start) {
            *slot = true;
        }
        stack.push(start);
        call_stack.push(Frame {
            u: start,
            edge_pos: 0,
        });

        while let Some(top) = call_stack.last_mut() {
            let u = top.u;
            let edge_idx = top.edge_pos;
            let next_neighbor =
                adj.get(u).and_then(|edges| edges.get(edge_idx)).copied();
            if let Some(v) = next_neighbor {
                top.edge_pos = edge_idx.saturating_add(1);
                if index.get(v).copied().flatten().is_none() {
                    if let Some(slot) = index.get_mut(v) {
                        *slot = Some(next_index);
                    }
                    if let Some(slot) = lowlink.get_mut(v) {
                        *slot = next_index;
                    }
                    next_index = next_index.saturating_add(1);
                    if let Some(slot) = on_stack.get_mut(v) {
                        *slot = true;
                    }
                    stack.push(v);
                    call_stack.push(Frame { u: v, edge_pos: 0 });
                } else if *on_stack
                    .get(v)
                    .context("Tarjan SCC neighbor out of bounds in on_stack")?
                {
                    if let Some(v_idx) = index.get(v).copied().flatten()
                        && let Some(u_low) = lowlink.get_mut(u)
                    {
                        *u_low = (*u_low).min(v_idx);
                    }
                }
                continue;
            }

            let finished = call_stack.pop();
            let Some(Frame { u, .. }) = finished else {
                break;
            };
            let u_low = *lowlink
                .get(u)
                .context("Tarjan SCC node out of bounds in lowlink")?;
            if let Some(parent) = call_stack.last()
                && let Some(p_low) = lowlink.get_mut(parent.u)
            {
                *p_low = (*p_low).min(u_low);
            }
            let u_idx = index
                .get(u)
                .copied()
                .flatten()
                .context("Tarjan SCC node missing DFS index")?;
            if u_low == u_idx {
                let id = sccs.len();
                let mut component = Vec::new();
                while let Some(w) = stack.pop() {
                    if let Some(slot) = on_stack.get_mut(w) {
                        *slot = false;
                    }
                    if let Some(slot) = scc_id.get_mut(w) {
                        *slot = id;
                    }
                    component.push(w);
                    if w == u {
                        break;
                    }
                }
                sccs.push(component);
            }
        }
    }

    let mut scc_size = vec![1usize; n];
    for component in &sccs {
        let len = component.len();
        for &node in component {
            if let Some(slot) = scc_size.get_mut(node) {
                *slot = len;
            }
        }
    }
    Ok((scc_id, scc_size, sccs))
}

fn compute_call_graph_and_sccs(
    bodies: &[CodeBodyRaw<'_>],
    fn_sigs: &[FnSigInfo],
    block_types: &[FnSigInfo],
    cap_yield_func_idx: Option<usize>,
) -> Result<CallGraphSummary> {
    let n = bodies.len();
    let mut adj_sets: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    let mut has_self_tail: Vec<bool> = vec![false; n];
    let mut indirect_tail_targets: BTreeSet<usize> = BTreeSet::new();
    let mut cross_return_edges: Vec<(usize, usize)> = Vec::new();

    for (fn_idx, body) in bodies.iter().enumerate() {
        let bytes = body.code_bytes;
        let mut pos = 0usize;
        while pos < bytes.len() {
            let opcode = read_byte(bytes, &mut pos)?;
            match opcode {
                0x10 => {
                    let target =
                        usize::try_from(read_uleb_u32(bytes, &mut pos)?)?;
                    if let Some(set) = adj_sets.get_mut(fn_idx) {
                        set.insert(target);
                    }
                }
                0x11 => {
                    let type_idx =
                        usize::try_from(read_uleb_u32(bytes, &mut pos)?)?;
                    let _table_idx = read_uleb_u32(bytes, &mut pos)?;
                    let expected_sig =
                        block_types.get(type_idx).with_context(|| {
                            format!(
                                "call_indirect type {type_idx} out of bounds"
                            )
                        })?;
                    for (cand_idx, cand_sig) in fn_sigs.iter().enumerate() {
                        if cand_sig.params == expected_sig.params
                            && cand_sig.results == expected_sig.results
                            && let Some(set) = adj_sets.get_mut(fn_idx)
                        {
                            set.insert(cand_idx);
                        }
                    }
                }
                0x12 => {
                    let target =
                        usize::try_from(read_uleb_u32(bytes, &mut pos)?)?;
                    if let Some(set) = adj_sets.get_mut(fn_idx) {
                        set.insert(target);
                    }
                    if target == fn_idx {
                        if let Some(slot) = has_self_tail.get_mut(fn_idx) {
                            *slot = true;
                        }
                    } else if Some(target) != cap_yield_func_idx {
                        cross_return_edges.push((fn_idx, target));
                    }
                }
                0x13 => {
                    let type_idx =
                        usize::try_from(read_uleb_u32(bytes, &mut pos)?)?;
                    let _table_idx = read_uleb_u32(bytes, &mut pos)?;
                    let expected_sig = block_types
                        .get(type_idx)
                        .with_context(|| {
                            format!(
                                "return_call_indirect type {type_idx} out of bounds"
                            )
                        })?;
                    for (cand_idx, cand_sig) in fn_sigs.iter().enumerate() {
                        if cand_sig.params == expected_sig.params
                            && cand_sig.results == expected_sig.results
                        {
                            indirect_tail_targets.insert(cand_idx);
                            if let Some(set) = adj_sets.get_mut(fn_idx) {
                                set.insert(cand_idx);
                            }
                        }
                    }
                }
                _ => {
                    skip_instruction_immediates(opcode, bytes, &mut pos)?;
                }
            }
        }
    }

    let adj: Vec<Vec<usize>> = adj_sets
        .into_iter()
        .map(|s| s.into_iter().collect())
        .collect();
    let (scc_id, _scc_size, _topo_sccs_bottom_up) = tarjan_scc_bottom_up(&adj)?;

    let mut tail_target_fns = indirect_tail_targets;
    for (caller, target) in cross_return_edges {
        if scc_id.get(caller) == scc_id.get(target) {
            tail_target_fns.insert(target);
        }
    }

    Ok(CallGraphSummary {
        scc_id,
        tail_target_fns,
        has_self_tail,
    })
}

fn build_global_slots(
    globals: &[Global],
    heap_ptr_global_idx: Option<usize>,
) -> Result<Vec<GlobalSlot>> {
    let mut counts = [0usize; 5];
    let mut slots = Vec::with_capacity(globals.len());
    for (idx, g) in globals.iter().enumerate() {
        if Some(idx) == heap_ptr_global_idx {
            slots.push(GlobalSlot::HeapPtr);
        } else {
            let ty = RustValTy::from_val_type(g.ty.ty)?;
            let arr_i = ty.array_idx();
            let slot_idx = *counts
                .get(arr_i)
                .context("Global type array index out of bounds")?;
            if let Some(c) = counts.get_mut(arr_i) {
                *c = slot_idx.saturating_add(1);
            }
            slots.push(GlobalSlot::Typed(ty, slot_idx));
        }
    }
    Ok(slots)
}

fn analyze_module<'a>(
    name: &'a str,
    wasm_bytes: &'a [u8],
) -> Result<AnalyzedModule<'a>> {
    let parsed = ctb_formats_dcdata::tinywasm::parser::Parser::new()
        .parse_module_bytes(wasm_bytes)
        .map_err(|error| {
            anyhow!("Failed to parse WASM binary in tinywasm: {error:?}")
        })?;
    let code_bodies = extract_raw_code_bodies(wasm_bytes)?;
    let (initial_memory_pages, initial_table_elements) =
        validate_transpilable_module(wasm_bytes, &parsed, &code_bodies)?;

    let block_types: Vec<FnSigInfo> = parsed
        .func_types
        .iter()
        .map(convert_func_type)
        .collect::<Result<_>>()?;
    let fn_sigs: Vec<FnSigInfo> = parsed
        .funcs
        .iter()
        .map(|f| convert_func_type(&f.ty))
        .collect::<Result<_>>()?;

    let (
        entry_name,
        entry_idx,
        entry_sig,
        memory_export_idx,
        cap_yield_func_idx,
        heap_ptr_global_idx,
    ) = resolve_entry_and_specials(&parsed, &fn_sigs)?;

    let global_slots =
        build_global_slots(&parsed.globals, heap_ptr_global_idx)?;
    let cg = compute_call_graph_and_sccs(
        &code_bodies,
        &fn_sigs,
        &block_types,
        cap_yield_func_idx,
    )?;

    let wasm_sha256: [u8; 32] = Sha256::digest(wasm_bytes).into();
    let static_data_end = compute_static_data_end(&parsed);

    Ok(AnalyzedModule {
        name,
        wasm_sha256,
        parsed,
        code_bodies,
        initial_memory_pages,
        initial_table_elements,
        static_data_end,
        block_types,
        fn_sigs,
        entry_name,
        entry_idx,
        entry_sig,
        memory_export_idx,
        cap_yield_func_idx,
        heap_ptr_global_idx,
        global_slots,
        scc_id: cg.scc_id,
        tail_target_fns: cg.tail_target_fns,
        has_self_tail: cg.has_self_tail,
    })
}

fn skip_instruction_immediates(
    opcode: u8,
    bytes: &[u8],
    pos: &mut usize,
) -> Result<()> {
    match opcode {
        0x02 | 0x03 | 0x04 => {
            let _ = read_blocktype(bytes, pos)?;
        }
        0x0C | 0x0D | 0x10 | 0x12 | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25
        | 0x26 | 0x3F | 0x40 | 0xD2 => {
            let _ = read_uleb_u32(bytes, pos)?;
        }
        0x0E => {
            let count = read_uleb_u32(bytes, pos)?;
            for _ in 0..count {
                let _ = read_uleb_u32(bytes, pos)?;
            }
            let _ = read_uleb_u32(bytes, pos)?;
        }
        0x11 | 0x13 => {
            let _ = read_uleb_u32(bytes, pos)?;
            let _ = read_uleb_u32(bytes, pos)?;
        }
        0x1C => {
            let count = read_uleb_u32(bytes, pos)?;
            for _ in 0..count {
                let _ = read_byte(bytes, pos)?;
            }
        }
        0x28..=0x3E => {
            let _ = read_memarg(bytes, pos)?;
        }
        0x41 => {
            let _ = read_sleb_i32(bytes, pos)?;
        }
        0x42 | 0xD0 => {
            let _ = read_sleb_i64(bytes, pos)?;
        }
        0x43 => {
            *pos = pos
                .checked_add(4)
                .context("Unexpected EOF reading f32.const")?;
        }
        0x44 => {
            *pos = pos
                .checked_add(8)
                .context("Unexpected EOF reading f64.const")?;
        }
        0xFC => {
            let subop = read_uleb_u32(bytes, pos)?;
            match subop {
                0..=7 => {}
                8 | 10 | 12 | 14 => {
                    let _ = read_uleb_u32(bytes, pos)?;
                    let _ = read_uleb_u32(bytes, pos)?;
                }
                9 | 11 | 13 | 15 | 16 | 17 => {
                    let _ = read_uleb_u32(bytes, pos)?;
                }
                other => {
                    bail!(
                        "Unsupported 0xFC sub-opcode {other} in native substitute transpiler"
                    );
                }
            }
        }
        0xFD => {
            bail!(
                "WebAssembly SIMD (0xFD) instructions are not supported in native substitutes"
            );
        }
        _ => {}
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CtrlKind {
    Function,
    Block,
    Loop,
    If { has_else: bool },
}

#[derive(Debug, Clone)]
struct CtrlFrame {
    kind: CtrlKind,
    label_id: usize,
    indent: usize,
    params: Vec<RustValTy>,
    results: Vec<RustValTy>,
    stack_base: usize,
    parent_unreachable: bool,
    unreachable: bool,
}

fn format_call_invocation(
    target_idx: usize,
    arg_exprs: &[String],
    module: &AnalyzedModule<'_>,
) -> String {
    if Some(target_idx) == module.cap_yield_func_idx {
        return "{ vm.sync_fast_budget(); let __cap_res = host.request_capability(vm); vm.rearm_fast_budget(); __cap_res }".to_owned();
    }

    let mut call_args = Vec::with_capacity(arg_exprs.len().saturating_add(2));
    call_args.push("vm".to_owned());
    call_args.extend(arg_exprs.iter().cloned());
    call_args.push("host".to_owned());
    format!(
        "SubstituteInstance::fn_{target_idx}({})",
        call_args.join(", ")
    )
}

#[derive(Debug, Clone)]
enum StackVal {
    Slot(RustValTy),
    Pure {
        ty: RustValTy,
        expr: String,
        locals_read: BTreeSet<usize>,
        slots_read: BTreeSet<(usize, RustValTy)>,
    },
}

struct FuncLowerer<'a> {
    fn_idx: usize,
    fn_results: Vec<RustValTy>,
    module: &'a AnalyzedModule<'a>,
    locals: Vec<RustValTy>,
    num_params: usize,
    val_stack: Vec<StackVal>,
    ctrl_stack: Vec<CtrlFrame>,
    used_slots: BTreeSet<(usize, RustValTy)>,
    planner: V2CheckpointPlanner,
    body_out: String,
    next_label: usize,
    next_temp: usize,
    is_cross_tail_step: bool,
    use_self_tail_loop: bool,
}
