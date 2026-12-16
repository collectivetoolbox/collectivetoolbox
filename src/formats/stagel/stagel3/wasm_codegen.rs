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

//! StageL 3 (`f656` `.sl3` and StageL Token Dcs) compiler to `.WASM`
//! (`Dc 1927`..`Dc 1928`) and WebAssembly binary modules, linking Stage 0
//! `.WASM` built-in primitives from the System seed graph (`Dc 646`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

mod capture_helpers;
pub mod linker;
pub mod runner;

mod emit_calls_and_ops;
mod emit_expr;
mod infer_types;

pub use runner::{
    WasmTestConfig, compile_and_run_pure_converter_sl3,
    run_dc_tokens_inline_tests_wasm,
    run_dc_tokens_inline_tests_wasm_with_seed_graph,
    run_module_inline_tests_wasm, run_sl3_inline_tests_wasm,
    run_sl3_inline_tests_wasm_with_seed_graph, run_workspace_inline_tests_wasm,
};

use super::ast::{
    BinaryOp, BlockItem, Expr, RoutineDecl, Span, StageLType, StructTypeRef,
    SymbolTarget, TernaryOp, TestExpected, TopDecl, TopValueDecl, TypedIntLit,
    UnaryOp,
};
use capture_helpers::{
    analyze_block_captures, sanitize_ident, stagel_params_slug,
    stagel_type_slug, topo_sort_top_values,
};
use super::seed_linker::{
    parse_and_validate_module_with_seed_graph,
    parse_and_validate_workspace_with_seed_graph,
    validate_dc_tokens_with_seed_graph,
};
use super::validator::{
    ImportedSymbol, ModuleInput, RoutineKey, RoutineSig, StructDef,
    ValidatedModule, ValidatedWorkspace, ValueKey,
};
use ctb_formats_dcdata::dc::{
    DC_ADD_OP, DC_BIT_AND_OP, DC_BIT_NOT_OP, DC_BIT_OR_OP, DC_BIT_XOR_OP,
    DC_BITCAST_OP, DC_CLZ_OP, DC_CONVERT_OP, DC_CTZ_OP, DC_DIV_OP, DC_EQ_OP,
    DC_GE_OP, DC_GT_OP, DC_LE_OP, DC_LOGICAL_NOT_OP, DC_LT_OP, DC_MUL_OP,
    DC_NE_OP, DC_NEG_OP, DC_POPCNT_OP, DC_REM_OP,
    DC_REQUEST_HOST_CAPABILITY_OP, DC_ROTL_OP, DC_ROTR_OP, DC_SEQ_CONCAT_OP,
    DC_SEQ_GET_OP, DC_SEQ_LEN_OP, DC_SEQ_SLICE_OP, DC_SHL_OP, DC_SHR_OP,
    DC_STAGEL_BUF_EXTEND, DC_STAGEL_BUF_FILL, DC_STAGEL_BUF_FREEZE,
    DC_STAGEL_BUF_NEW, DC_STAGEL_BUF_PUSH, DC_STAGEL_BUF_SET,
    DC_STAGEL_BUF_TYPE, DC_STAGEL_LIST_TYPE, DC_SUB_OP, DC_TYPE_ANY,
    DC_TYPE_CONVERSION, DC_TYPE_TRANSMUTATION, DC_WRAP_ADD_OP, DC_WRAP_MUL_OP,
    DC_WRAP_SUB_OP,
};
use ctb_formats_dcdata::{DcChar, SeedGraphIndex};
use ctb_formats_dcstring::DcMstring;
use ctb_formats_dcstring::converters::wasm::dcmstring_to_wasm;
use ctb_utilities::format_id::FormatId;
use linker::{WasmFuncBuilder, WasmModuleLinker, WasmValType};
use std::collections::{BTreeMap, HashMap, HashSet};

const SHADOW_STACK_BYTES: i32 = 65_536;
const SHADOW_CELL_BYTES: i32 = 16;

/// Compiles `.sl3` source into a `Dc 1927`..`Dc 1928` [`DcMstring`], linking
/// any external `use` namespaces and transitive `dc/<shorthand>` helpers from
/// [`SeedGraphIndex::shared`].
pub fn compile_sl3_to_dc_wasm(source: &str) -> Result<DcMstring> {
    compile_sl3_to_dc_wasm_with_seed_graph(source, SeedGraphIndex::shared()?)
}

/// Compiles `.sl3` source into a `Dc 1927`..`Dc 1928` [`DcMstring`], linking
/// any external `use` namespaces and transitive `dc/<shorthand>` helpers from
/// `seed_graph`.
pub fn compile_sl3_to_dc_wasm_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<DcMstring> {
    let ws = parse_and_validate_module_with_seed_graph(source, seed_graph)?;
    compile_workspace_to_dc_wasm(&ws)
}

/// Compiles `.sl3` source directly into `.wasm` binary bytes.
pub fn compile_sl3_to_wasm_bytes(source: &str) -> Result<Vec<u8>> {
    let dc_wasm = compile_sl3_to_dc_wasm(source)?;
    dcmstring_to_wasm(&dc_wasm)
}

/// Compiles a StageL 3 Token-Dc stream (`Dc 2192`..`Dc 2193`) into a
/// `Dc 1927`..`Dc 1928` [`DcMstring`], linking external `use` namespaces and
/// transitive `dc/<shorthand>` helpers from [`SeedGraphIndex::shared`].
pub fn compile_dc_tokens_to_dc_wasm(tokens: &[DcChar]) -> Result<DcMstring> {
    compile_dc_tokens_to_dc_wasm_with_seed_graph(
        tokens,
        SeedGraphIndex::shared()?,
    )
}

/// Compiles a StageL 3 Token-Dc stream (`Dc 2192`..`Dc 2193`) into a
/// `Dc 1927`..`Dc 1928` [`DcMstring`], linking external `use` namespaces and
/// transitive `dc/<shorthand>` helpers from `seed_graph`.
pub fn compile_dc_tokens_to_dc_wasm_with_seed_graph(
    tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<DcMstring> {
    let ws = validate_dc_tokens_with_seed_graph(tokens, seed_graph)?;
    compile_workspace_to_dc_wasm(&ws)
}

/// Compiles a validated single StageL 3 module into a `Dc 1927`..`Dc 1928`
/// [`DcMstring`].
pub fn compile_module_to_dc_wasm(
    module: &ValidatedModule,
) -> Result<DcMstring> {
    let ws = ValidatedWorkspace {
        modules: vec![module.clone()],
    };
    compile_workspace_to_dc_wasm(&ws)
}

/// Compiles multi-module `.sl3` sources into a linked `Dc 1927`..`Dc 1928`
/// [`DcMstring`], resolving any external `use` namespaces and `dc/<shorthand>`
/// helpers from [`SeedGraphIndex::shared`].
pub fn compile_workspace_sources_to_dc_wasm(
    inputs: &[ModuleInput<'_>],
) -> Result<DcMstring> {
    compile_workspace_sources_to_dc_wasm_with_seed_graph(
        inputs,
        SeedGraphIndex::shared()?,
    )
}

/// Compiles multi-module `.sl3` sources into a linked `Dc 1927`..`Dc 1928`
/// [`DcMstring`], resolving any external `use` namespaces and `dc/<shorthand>`
/// helpers from `seed_graph`.
pub fn compile_workspace_sources_to_dc_wasm_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<DcMstring> {
    let ws = parse_and_validate_workspace_with_seed_graph(inputs, seed_graph)?;
    compile_workspace_to_dc_wasm(&ws)
}

/// Compiles a [`ValidatedWorkspace`] into a linked `Dc 1927`..`Dc 1928`
/// [`DcMstring`].
pub fn compile_workspace_to_dc_wasm(
    workspace: &ValidatedWorkspace,
) -> Result<DcMstring> {
    let (dc_wasm, _) = compile_workspace_internal(workspace, false)?;
    Ok(dc_wasm)
}

/// Compiles a [`ValidatedWorkspace`] directly into `.wasm` binary bytes.
pub fn compile_workspace_to_wasm_bytes(
    workspace: &ValidatedWorkspace,
) -> Result<Vec<u8>> {
    let dc_wasm = compile_workspace_to_dc_wasm(workspace)?;
    dcmstring_to_wasm(&dc_wasm)
}

#[derive(Debug, Clone)]
pub(crate) struct CompiledTestMeta {
    pub case_id: u32,
    pub namespace: Option<String>,
    pub routine_name: String,
    pub block_label: Option<String>,
    pub case_index: usize,
    pub expects_fault: bool,
}

pub(crate) fn compile_workspace_internal(
    workspace: &ValidatedWorkspace,
    emit_test_dispatcher: bool,
) -> Result<(DcMstring, Vec<CompiledTestMeta>)> {
    let lowered_ws = workspace.lowered_for_execution();
    let mut compiler = WorkspaceWasmCompiler::new(&lowered_ws)?;
    compiler.compile_all(emit_test_dispatcher)
}

fn stagel_wasm_valtype(ty: &StageLType) -> Option<WasmValType> {
    match ty {
        StageLType::B
        | StageLType::U8
        | StageLType::I32
        | StageLType::U32
        | StageLType::List(_)
        | StageLType::Buf(_)
        | StageLType::Tuple(_)
        | StageLType::Struct(_) => Some(WasmValType::I32),
        StageLType::I64 | StageLType::U64 => Some(WasmValType::I64),
        StageLType::Void | StageLType::Never => None,
    }
}

fn elem_storage_info(ty: &StageLType) -> Result<(u32, u32)> {
    // Returns (byte_stride, align_exp)
    match ty {
        StageLType::B | StageLType::U8 => Ok((1, 0)),
        StageLType::I32
        | StageLType::U32
        | StageLType::List(_)
        | StageLType::Buf(_)
        | StageLType::Tuple(_)
        | StageLType::Struct(_) => Ok((4, 2)),
        StageLType::I64 | StageLType::U64 => Ok((8, 3)),
        other => bail!("Type '{other}' cannot be stored in linear memory"),
    }
}

fn scalar_format_gid(ty: &StageLType) -> Result<u128> {
    let fmt = match ty {
        StageLType::B => FormatId::Boolean,
        StageLType::U8 => FormatId::U8,
        StageLType::I32 => FormatId::I32,
        StageLType::U32 => FormatId::U32,
        StageLType::I64 => FormatId::I64,
        StageLType::U64 => FormatId::U64,
        other => bail!("Type '{other}' is not a scalar StageL format type"),
    };
    let dc = fmt
        .dc_char()
        .with_context(|| format!("Missing DcChar for {fmt:?}"))?;
    Ok(dc.to_u128())
}

fn type_slug(ty: &StageLType) -> String {
    stagel_type_slug(ty)
}

#[derive(Debug, Clone)]
struct TopRoutineEntry {
    func_idx: u32,
    sig: RoutineSig,
}

#[derive(Debug, Clone)]
struct TopConstEntry {
    global_idx: u32,
    ty: StageLType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CapturePassMode {
    CellPtr,
    ImmVal(WasmValType),
}

#[derive(Debug, Clone)]
struct NestedCaptureSpec {
    sl_name: String,
    ty: StageLType,
    mode: CapturePassMode,
}

#[derive(Debug, Clone)]
struct NestedRoutineEntry {
    func_idx: u32,
    declaring_routine_id: usize,
    sig: RoutineSig,
    captures: Vec<NestedCaptureSpec>,
}

#[derive(Debug, Clone)]
enum ResolvedCallee {
    Top(TopRoutineEntry),
    Nested(NestedRoutineEntry),
}

impl ResolvedCallee {
    fn sig(&self) -> &RoutineSig {
        match self {
            Self::Top(t) => &t.sig,
            Self::Nested(n) => &n.sig,
        }
    }
}

#[derive(Debug, Clone)]
enum VarBinding {
    Local { local_idx: u32, ty: StageLType },
    Cell { ptr_local_idx: u32, ty: StageLType },
}

impl VarBinding {
    fn ty(&self) -> &StageLType {
        match self {
            Self::Local { ty, .. } | Self::Cell { ty, .. } => ty,
        }
    }
}

struct ScopeLayer {
    vars: HashMap<String, VarBinding>,
    routines: HashMap<String, NestedRoutineEntry>,
}

#[derive(Debug, Clone, Copy)]
struct LoopLabels {
    break_depth_after_open: u32,
    cont_depth_after_open: u32,
}

struct ShadowRuntime {
    base_global: u32,
    limit_global: u32,
    sp_global: u32,
    push_func: u32,
}

struct WorkspaceWasmCompiler<'a> {
    workspace: &'a ValidatedWorkspace,
    linker: WasmModuleLinker,
    uses_shadow_stack: bool,
    shadow_rt: Option<ShadowRuntime>,
    init_flag_global: Option<u32>,
    init_func_idx: Option<u32>,
    ns_to_mods: HashMap<String, Vec<usize>>,
    top_routines_by_key: HashMap<(usize, RoutineKey), TopRoutineEntry>,
    top_routines_by_dc: HashMap<(usize, DcChar), TopRoutineEntry>,
    top_consts_by_key: HashMap<(usize, ValueKey), TopConstEntry>,
    top_consts_by_dc: HashMap<(usize, DcChar), TopConstEntry>,
    struct_defs: BTreeMap<(Option<String>, String), StructDef>,
    structural_eq_helpers: BTreeMap<StageLType, u32>,
    next_routine_uid: usize,
}

impl<'a> WorkspaceWasmCompiler<'a> {
    fn new(workspace: &'a ValidatedWorkspace) -> Result<Self> {
        let uses_shadow_stack = workspace_has_nested_routines(workspace);
        let mut linker = WasmModuleLinker::new();
        let shadow_rt = if uses_shadow_stack {
            let base_global =
                linker.ensure_global("__shadow_base", WasmValType::I32, 0)?;
            let limit_global =
                linker.ensure_global("__shadow_limit", WasmValType::I32, 0)?;
            let sp_global =
                linker.ensure_global("__shadow_sp", WasmValType::I32, 0)?;
            let push_func = linker.reserve_routine("__sl_shadow_push")?;
            Some(ShadowRuntime {
                base_global,
                limit_global,
                sp_global,
                push_func,
            })
        } else {
            None
        };

        let has_top_values = workspace.modules.iter().any(|m| {
            m.module
                .items
                .iter()
                .any(|it| matches!(it, TopDecl::Value(_)))
        });
        let (init_flag_global, init_func_idx) = if has_top_values {
            let flag =
                linker.ensure_global("__sl_inited", WasmValType::I32, 0)?;
            let f_idx = linker.reserve_routine("__sl_init")?;
            (Some(flag), Some(f_idx))
        } else {
            (None, None)
        };

        let mut ns_to_mods: HashMap<String, Vec<usize>> = HashMap::new();
        let mut top_routines_by_key = HashMap::new();
        let mut top_routines_by_dc = HashMap::new();
        let mut top_consts_by_key = HashMap::new();
        let mut top_consts_by_dc = HashMap::new();
        let mut struct_defs: BTreeMap<(Option<String>, String), StructDef> =
            BTreeMap::new();

        for vm in &workspace.modules {
            for (k, sdef) in &vm.struct_defs {
                struct_defs.entry(k.clone()).or_insert_with(|| sdef.clone());
            }
        }

        for (mod_idx, vm) in workspace.modules.iter().enumerate() {
            let mod_prefix = if let Some(ns) = &vm.namespace_key {
                ns_to_mods.entry(ns.clone()).or_default().push(mod_idx);
                format!("m{mod_idx}_{}", sanitize_ident(ns))
            } else {
                format!("m{mod_idx}")
            };

            let mut routine_name_counts: HashMap<&str, usize> = HashMap::new();
            for item in &vm.module.items {
                if let TopDecl::Routine(r) = item {
                    let e =
                        routine_name_counts.entry(r.name.as_str()).or_insert(0);
                    *e = e.saturating_add(1);
                }
            }

            for item in &vm.module.items {
                match item {
                    TopDecl::Value(v) => {
                        let canon_ty = vm.canonicalize_type(&v.ty);
                        let vt = stagel_wasm_valtype(&canon_ty).with_context(|| {
                            format!(
                                "Top-level constant '{}' has non-storable type '{}'",
                                v.name, canon_ty
                            )
                        })?;
                        let san = sanitize_ident(&v.name);
                        let g_name = format!("__sl_c_{mod_prefix}_{san}");
                        let global_idx =
                            linker.ensure_global(&g_name, vt, 0)?;
                        let entry = TopConstEntry {
                            global_idx,
                            ty: canon_ty,
                        };
                        top_consts_by_key
                            .insert((mod_idx, vm.value_key(v)), entry.clone());
                        if let Some(dc) = v.dc_id {
                            top_consts_by_dc.insert((mod_idx, dc), entry);
                        }
                    }
                    TopDecl::Routine(r) => {
                        let params: Vec<StageLType> = r
                            .params
                            .iter()
                            .map(|p| vm.canonicalize_type(&p.ty))
                            .collect();
                        let ret_ty = vm.canonicalize_type(&r.return_type);
                        let overloaded = routine_name_counts
                            .get(r.name.as_str())
                            .copied()
                            .is_some_and(|n| n > 1);
                        let san = sanitize_ident(&r.name);
                        let f_name = if overloaded {
                            format!(
                                "sl_fn_{mod_prefix}_{san}__{}",
                                stagel_params_slug(&params)
                            )
                        } else {
                            format!("sl_fn_{mod_prefix}_{san}")
                        };
                        let func_idx = linker.reserve_routine(&f_name)?;
                        let sig = RoutineSig {
                            return_type: ret_ty,
                            params,
                            is_pub: r.is_pub,
                            dc_id: r.dc_id,
                            may_fault: false,
                        };
                        let entry = TopRoutineEntry { func_idx, sig };
                        top_routines_by_key.insert(
                            (mod_idx, vm.routine_key(r)),
                            entry.clone(),
                        );
                        if let Some(dc) = r.dc_id {
                            top_routines_by_dc.insert((mod_idx, dc), entry);
                        }
                    }
                    TopDecl::Struct(_) | TopDecl::Comment(_) => {}
                }
            }
        }

        Ok(Self {
            workspace,
            linker,
            uses_shadow_stack,
            shadow_rt,
            init_flag_global,
            init_func_idx,
            ns_to_mods,
            top_routines_by_key,
            top_routines_by_dc,
            top_consts_by_key,
            top_consts_by_dc,
            struct_defs,
            structural_eq_helpers: BTreeMap::new(),
            next_routine_uid: 1,
        })
    }

    fn canon_type(
        &self,
        mod_idx: usize,
        ty: &StageLType,
    ) -> Result<StageLType> {
        let vm = self
            .workspace
            .modules
            .get(mod_idx)
            .context("Invalid module index")?;
        Ok(vm.canonicalize_type(ty))
    }

    fn composite_layout(
        &self,
        canon_ty: &StageLType,
    ) -> Result<(u32, Vec<(u32, u32, u32, StageLType)>)> {
        let slots: &[StageLType] = match canon_ty {
            StageLType::Tuple(elems) => elems.as_slice(),
            StageLType::Struct(StructTypeRef::Canonical {
                namespace,
                name,
            }) => {
                let sdef = self
                    .struct_defs
                    .get(&(namespace.clone(), name.clone()))
                    .with_context(|| {
                        format!(
                            "Unknown struct '{namespace:?}::{name}' in WASM layout"
                        )
                    })?;
                sdef.fields.as_slice()
            }
            other => {
                bail!(
                    "Type '{other}' is not a positional struct or n-ary tuple"
                )
            }
        };
        if slots.is_empty() {
            return Ok((0, Vec::new()));
        }
        let mut cur = 0u32;
        let mut layout = Vec::with_capacity(slots.len());
        for s in slots {
            let (stride, align_exp) = elem_storage_info(s)?;
            let mask = stride.saturating_sub(1);
            let aligned = cur
                .checked_add(mask)
                .context("Composite slot alignment overflow")?
                & !mask;
            layout.push((aligned, stride, align_exp, s.clone()));
            cur = aligned
                .checked_add(stride)
                .context("Composite total byte size overflow")?;
        }
        let total = cur
            .checked_add(3)
            .context("Composite trailing padding overflow")?
            & !3;
        Ok((total.max(4), layout))
    }

    fn alloc_routine_uid(&mut self) -> usize {
        let id = self.next_routine_uid;
        self.next_routine_uid = self.next_routine_uid.saturating_add(1);
        id
    }

    fn compile_all(
        &mut self,
        emit_test_dispatcher: bool,
    ) -> Result<(DcMstring, Vec<CompiledTestMeta>)> {
        if let Some(ref srt) = self.shadow_rt {
            let srt_copy = ShadowRuntime {
                base_global: srt.base_global,
                limit_global: srt.limit_global,
                sp_global: srt.sp_global,
                push_func: srt.push_func,
            };
            self.emit_shadow_push_helper(&srt_copy)?;
        }

        if let (Some(flag_g), Some(init_fn)) =
            (self.init_flag_global, self.init_func_idx)
        {
            self.emit_top_values_init_fn(flag_g, init_fn)?;
        }

        for mod_idx in 0..self.workspace.modules.len() {
            self.emit_module_routines(mod_idx)?;
        }

        let mut test_metas = Vec::new();
        if emit_test_dispatcher {
            self.emit_test_dispatcher_entry(&mut test_metas)?;
        } else {
            self.emit_default_or_converter_step_entry()?;
        }

        let linker = std::mem::take(&mut self.linker);
        let dcm = linker.finish_to_dcmstring()?;
        Ok((dcm, test_metas))
    }

    fn emit_shadow_push_helper(&mut self, srt: &ShadowRuntime) -> Result<()> {
        let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
        let mut fb = WasmFuncBuilder::new(
            vec![(String::from("bytes"), WasmValType::I32)],
            Some(WasmValType::I32),
        );
        let bytes_loc = 0u32;
        let old_sp = fb.alloc_local(WasmValType::I32)?;
        let new_sp = fb.alloc_local(WasmValType::I32)?;

        // Lazily initialize 64 KiB shadow stack if `__shadow_base == 0`
        fb.global_get(srt.base_global)?;
        fb.i32_eqz()?;
        fb.if_open(None)?;
        fb.i32_const(SHADOW_STACK_BYTES)?;
        fb.call(alloc_idx)?;
        fb.local_tee(old_sp)?;
        fb.global_set(srt.base_global)?;
        fb.local_get(old_sp)?;
        fb.global_set(srt.sp_global)?;
        fb.local_get(old_sp)?;
        fb.i32_const(SHADOW_STACK_BYTES)?;
        fb.i32_add()?;
        fb.global_set(srt.limit_global)?;
        fb.end_op()?;

        fb.global_get(srt.sp_global)?;
        fb.local_tee(old_sp)?;
        fb.local_get(bytes_loc)?;
        fb.i32_add()?;
        fb.local_tee(new_sp)?;
        fb.global_get(srt.limit_global)?;
        fb.i32_gt_u()?;
        fb.if_open(None)?;
        fb.unreachable()?;
        fb.end_op()?;

        fb.local_get(new_sp)?;
        fb.global_set(srt.sp_global)?;
        // Mark newly pushed 16-byte cell as uninitialized (`init_flag = 0`)
        fb.local_get(old_sp)?;
        fb.i32_const(0)?;
        fb.i32_store(2, 0)?;
        fb.local_get(old_sp)?;

        let toks = fb.into_routine_shorthands()?;
        self.linker.define_routine(srt.push_func, toks)
    }

    fn emit_top_values_init_fn(
        &mut self,
        flag_g: u32,
        init_fn: u32,
    ) -> Result<()> {
        let mut fb = WasmFuncBuilder::new(Vec::new(), None);
        fb.global_get(flag_g)?;
        fb.if_open(None)?;
        fb.return_op()?;
        fb.end_op()?;

        fb.i32_const(1)?;
        fb.global_set(flag_g)?;

        let entry_sp_local = if let Some(ref srt) = self.shadow_rt {
            let loc = fb.alloc_local(WasmValType::I32)?;
            fb.global_get(srt.sp_global)?;
            fb.local_set(loc)?;
            Some((loc, srt.sp_global))
        } else {
            None
        };

        for mod_idx in 0..self.workspace.modules.len() {
            let vm = self
                .workspace
                .modules
                .get(mod_idx)
                .context("Invalid module index")?;
            let sorted: Vec<TopValueDecl> =
                topo_sort_top_values(&vm.module.items)
                    .into_iter()
                    .cloned()
                    .collect();
            for val_decl in &sorted {
                let vkey = self
                    .workspace
                    .modules
                    .get(mod_idx)
                    .context("Invalid module index")?
                    .value_key(val_decl);
                let entry = self
                    .top_consts_by_key
                    .get(&(mod_idx, vkey))
                    .cloned()
                    .context("Missing top-level constant entry")?;
                let r_uid = self.alloc_routine_uid();
                let mut fctx = FuncEmitCtx {
                    mod_idx,
                    routine_uid: r_uid,
                    is_nested: false,
                    return_type: StageLType::Void,
                    entry_sp_local: entry_sp_local.map(|(l, _)| l),
                    caller_restore_sp_local: None,
                    fb: &mut fb,
                    scopes: Vec::new(),
                    loop_stack: Vec::new(),
                    control_depth: 0,
                    nested_counter: 0,
                };
                let expr_ty =
                    self.emit_expr(&mut fctx, &val_decl.value, false)?;
                if expr_ty != StageLType::Never {
                    fctx.fb.global_set(entry.global_idx)?;
                }
            }
        }

        if let Some((loc, sp_g)) = entry_sp_local {
            fb.local_get(loc)?;
            fb.global_set(sp_g)?;
        }

        let toks = fb.into_routine_shorthands()?;
        self.linker.define_routine(init_fn, toks)
    }

    fn emit_module_routines(&mut self, mod_idx: usize) -> Result<()> {
        let vm = self
            .workspace
            .modules
            .get(mod_idx)
            .context("Invalid module index")?;
        let routines: Vec<RoutineDecl> = vm
            .module
            .items
            .iter()
            .filter_map(|it| match it {
                TopDecl::Routine(r) => Some(r.clone()),
                _ => None,
            })
            .collect();

        for r in &routines {
            let rkey = self
                .workspace
                .modules
                .get(mod_idx)
                .context("Invalid module index")?
                .routine_key(r);
            let entry = self
                .top_routines_by_key
                .get(&(mod_idx, rkey))
                .cloned()
                .context("Missing reserved top-level routine")?;
            self.emit_routine_body(
                mod_idx,
                entry.func_idx,
                r,
                false,
                &[],
                &[],
            )?;
        }
        Ok(())
    }

    fn emit_routine_body(
        &mut self,
        mod_idx: usize,
        func_idx: u32,
        r: &RoutineDecl,
        is_nested: bool,
        captures: &[NestedCaptureSpec],
        inherited_scopes: &[ScopeLayer],
    ) -> Result<()> {
        let mut wasm_params = Vec::new();
        let caller_restore_sp_local = if is_nested && self.uses_shadow_stack {
            wasm_params.push((String::from("__restore_sp"), WasmValType::I32));
            Some(0u32)
        } else {
            None
        };

        let mut root_vars = HashMap::new();
        for cap in captures {
            let param_idx = u32::try_from(wasm_params.len())
                .context("WASM parameter index exceeds u32")?;
            let p_name = format!("__cap_{}", sanitize_ident(&cap.sl_name));
            match cap.mode {
                CapturePassMode::CellPtr => {
                    wasm_params.push((p_name, WasmValType::I32));
                    root_vars.insert(
                        cap.sl_name.clone(),
                        VarBinding::Cell {
                            ptr_local_idx: param_idx,
                            ty: cap.ty.clone(),
                        },
                    );
                }
                CapturePassMode::ImmVal(vt) => {
                    wasm_params.push((p_name, vt));
                    root_vars.insert(
                        cap.sl_name.clone(),
                        VarBinding::Local {
                            local_idx: param_idx,
                            ty: cap.ty.clone(),
                        },
                    );
                }
            }
        }

        // Check whether any formal parameter is captured & mutated? Formal
        // parameters in StageL 3 are immutable (`set` on a param is rejected by
        // validator), so formal parameters are ALWAYS `VarBinding::Local`!
        for p in &r.params {
            let param_idx = u32::try_from(wasm_params.len())
                .context("WASM parameter index exceeds u32")?;
            let canon_pty = self.canon_type(mod_idx, &p.ty)?;
            let vt = stagel_wasm_valtype(&canon_pty).with_context(|| {
                format!(
                    "Parameter '{}' of '{}' has non-value type '{}'",
                    p.name, r.name, canon_pty
                )
            })?;
            wasm_params.push((sanitize_ident(&p.name), vt));
            root_vars.insert(
                p.name.clone(),
                VarBinding::Local {
                    local_idx: param_idx,
                    ty: canon_pty,
                },
            );
        }

        let canon_ret = self.canon_type(mod_idx, &r.return_type)?;
        let ret_vt = stagel_wasm_valtype(&canon_ret);
        let mut fb = WasmFuncBuilder::new(wasm_params, ret_vt);

        // Top-level routines ensure module constants are initialized on entry
        if !is_nested && let Some(init_fn) = self.init_func_idx {
            fb.call(init_fn)?;
        }

        let entry_sp_local = if let Some(ref srt) = self.shadow_rt {
            let loc = fb.alloc_local(WasmValType::I32)?;
            fb.global_get(srt.sp_global)?;
            fb.local_set(loc)?;
            Some(loc)
        } else {
            None
        };

        let mut scopes = Vec::new();
        for layer in inherited_scopes {
            // Inherit visible enclosing nested routines (their captures are
            // forwarded transitively by `analyze_block_captures`).
            scopes.push(ScopeLayer {
                vars: HashMap::new(),
                routines: layer.routines.clone(),
            });
        }
        scopes.push(ScopeLayer {
            vars: root_vars,
            routines: HashMap::new(),
        });

        let routine_uid = self.alloc_routine_uid();
        let mut fctx = FuncEmitCtx {
            mod_idx,
            routine_uid,
            is_nested,
            return_type: canon_ret,
            entry_sp_local,
            caller_restore_sp_local,
            fb: &mut fb,
            scopes,
            loop_stack: Vec::new(),
            control_depth: 0,
            nested_counter: 0,
        };

        let body_ty = self.emit_expr(&mut fctx, &r.body, true)?;
        if body_ty != StageLType::Never {
            if let Some(vt) = ret_vt {
                let tmp = fctx.fb.alloc_local(vt)?;
                fctx.fb.local_set(tmp)?;
                self.emit_routine_shadow_pop(&mut fctx)?;
                fctx.fb.local_get(tmp)?;
            } else {
                self.emit_routine_shadow_pop(&mut fctx)?;
            }
        }

        let toks = fb.into_routine_shorthands()?;
        self.linker.define_routine(func_idx, toks)
    }

    fn emit_routine_shadow_pop(
        &self,
        fctx: &mut FuncEmitCtx<'_>,
    ) -> Result<()> {
        let Some(ref srt) = self.shadow_rt else {
            return Ok(());
        };
        if fctx.is_nested {
            if let Some(restore_loc) = fctx.caller_restore_sp_local {
                fctx.fb.local_get(restore_loc)?;
                fctx.fb.global_set(srt.sp_global)?;
            }
        } else if let Some(entry_loc) = fctx.entry_sp_local {
            fctx.fb.local_get(entry_loc)?;
            fctx.fb.global_set(srt.sp_global)?;
        }
        Ok(())
    }

    fn emit_default_or_converter_step_entry(&mut self) -> Result<()> {
        if self.linker.routine_index("step").is_some()
            || self.linker.routine_index("main").is_some()
        {
            return Ok(());
        }

        // Check if the final (entry) module defines `v/l/u8/step l/u8/input`
        let last_mod_idx = self.workspace.modules.len().saturating_sub(1);
        let bytes_ty = StageLType::List(Box::new(StageLType::U8));
        let converter_step = self
            .top_routines_by_key
            .get(&(
                last_mod_idx,
                RoutineKey {
                    name: String::from("step"),
                    params: vec![bytes_ty.clone()],
                },
            ))
            .filter(|e| e.sig.return_type == bytes_ty)
            .cloned();

        let step_idx = self.linker.reserve_routine("step")?;
        let mut fb = WasmFuncBuilder::new(Vec::new(), Some(WasmValType::I32));

        if let Some(init_fn) = self.init_func_idx {
            fb.call(init_fn)?;
        }

        if let Some(conv) = converter_step {
            let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
            let in_hdr = fb.alloc_local(WasmValType::I32)?;
            let out_hdr = fb.alloc_local(WasmValType::I32)?;
            let in_len = fb.alloc_local(WasmValType::I32)?;

            // Allocate 16-byte frozen `l/u8` header pointing at mailbox input `(0..8)`
            fb.i32_const(16)?;
            fb.call(alloc_idx)?;
            fb.local_set(in_hdr)?;

            fb.i32_const(4)?;
            fb.i32_load(2, 0)?;
            fb.local_set(in_len)?;

            fb.local_get(in_hdr)?;
            fb.i32_const(0)?;
            fb.i32_load(2, 0)?;
            fb.i32_store(2, 0)?;

            fb.local_get(in_hdr)?;
            fb.local_get(in_len)?;
            fb.i32_store(2, 4)?;

            fb.local_get(in_hdr)?;
            fb.local_get(in_len)?;
            fb.i32_store(2, 8)?;

            fb.local_get(in_hdr)?;
            fb.i32_const(1)?;
            fb.i32_store(2, 12)?;

            fb.local_get(in_hdr)?;
            fb.call(conv.func_idx)?;
            fb.local_set(out_hdr)?;

            // Write returned `l/u8` `(data_ptr, len)` to mailbox output `(8..16)`
            fb.i32_const(8)?;
            fb.local_get(out_hdr)?;
            fb.i32_load(2, 0)?;
            fb.i32_store(2, 0)?;

            fb.i32_const(12)?;
            fb.local_get(out_hdr)?;
            fb.i32_load(2, 4)?;
            fb.i32_store(2, 0)?;
        }

        fb.i32_const(0)?;
        let toks = fb.into_routine_shorthands()?;
        self.linker.define_routine(step_idx, toks)
    }

    fn emit_test_dispatcher_entry(
        &mut self,
        metas: &mut Vec<CompiledTestMeta>,
    ) -> Result<()> {
        let passed_global =
            self.linker
                .ensure_global("__test_passed", WasmValType::I32, 0)?;
        let mut case_funcs: Vec<u32> = Vec::new();

        for mod_idx in 0..self.workspace.modules.len() {
            let vm = self
                .workspace
                .modules
                .get(mod_idx)
                .context("Invalid module index")?;
            let ns_opt = vm.namespace_key.clone();
            let routines: Vec<RoutineDecl> = vm
                .module
                .items
                .iter()
                .filter_map(|it| match it {
                    TopDecl::Routine(r) => Some(r.clone()),
                    _ => None,
                })
                .collect();

            for r in &routines {
                let rkey = self
                    .workspace
                    .modules
                    .get(mod_idx)
                    .context("Invalid module index")?
                    .routine_key(r);
                let canon_ret = self.canon_type(mod_idx, &r.return_type)?;
                let target_entry = self
                    .top_routines_by_key
                    .get(&(mod_idx, rkey))
                    .cloned()
                    .context("Missing routine entry for test")?;
                for tb in &r.tests {
                    for (case_index, tc) in tb.cases.iter().enumerate() {
                        let case_id = u32::try_from(case_funcs.len())
                            .context("Test case count exceeds u32")?;
                        let case_fn_name = format!("__sl_test_case_{case_id}");
                        let case_fn_idx =
                            self.linker.reserve_routine(&case_fn_name)?;

                        let expects_fault =
                            matches!(tc.expected, TestExpected::Fault(_));
                        metas.push(CompiledTestMeta {
                            case_id,
                            namespace: ns_opt.clone(),
                            routine_name: r.name.clone(),
                            block_label: tb.label.clone(),
                            case_index,
                            expects_fault,
                        });

                        let mut cfb = WasmFuncBuilder::new(Vec::new(), None);
                        // Reset per-case state (`__test_passed = 0`, shadow SP, heap, init)
                        cfb.i32_const(0)?;
                        cfb.global_set(passed_global)?;
                        if let Some(ref srt) = self.shadow_rt {
                            cfb.i32_const(0)?;
                            cfb.global_set(srt.base_global)?;
                            cfb.i32_const(0)?;
                            cfb.global_set(srt.sp_global)?;
                            cfb.i32_const(0)?;
                            cfb.global_set(srt.limit_global)?;
                        }
                        if let Some(flag_g) = self.init_flag_global {
                            cfb.i32_const(0)?;
                            cfb.global_set(flag_g)?;
                        }
                        if let Some(init_fn) = self.init_func_idx {
                            cfb.call(init_fn)?;
                        }

                        let r_uid = self.alloc_routine_uid();
                        let mut fctx = FuncEmitCtx {
                            mod_idx,
                            routine_uid: r_uid,
                            is_nested: false,
                            return_type: StageLType::Void,
                            entry_sp_local: None,
                            caller_restore_sp_local: None,
                            fb: &mut cfb,
                            scopes: Vec::new(),
                            loop_stack: Vec::new(),
                            control_depth: 0,
                            nested_counter: 0,
                        };

                        let mut diverged = false;
                        for inp in &tc.inputs {
                            let ity = self.emit_expr(&mut fctx, inp, false)?;
                            if ity == StageLType::Never {
                                diverged = true;
                                break;
                            }
                        }

                        if !diverged {
                            fctx.fb.call(target_entry.func_idx)?;
                            if canon_ret == StageLType::Never {
                                fctx.fb.unreachable()?;
                            } else {
                                match &tc.expected {
                                    TestExpected::Expr(exp_expr) => {
                                        let ret_vt =
                                            stagel_wasm_valtype(&canon_ret)
                                                .context("Expected value return type in test")?;
                                        let actual_loc =
                                            fctx.fb.alloc_local(ret_vt)?;
                                        fctx.fb.local_set(actual_loc)?;
                                        let exp_ty = self.emit_expr(
                                            &mut fctx, exp_expr, false,
                                        )?;
                                        if exp_ty != StageLType::Never {
                                            let exp_loc =
                                                fctx.fb.alloc_local(ret_vt)?;
                                            fctx.fb.local_set(exp_loc)?;
                                            fctx.fb.local_get(actual_loc)?;
                                            fctx.fb.local_get(exp_loc)?;
                                            self.emit_eq_op(
                                                &mut fctx, &canon_ret, false,
                                            )?;
                                            fctx.fb
                                                .global_set(passed_global)?;
                                        }
                                    }
                                    TestExpected::Void(_) => {
                                        fctx.fb.i32_const(1)?;
                                        fctx.fb.global_set(passed_global)?;
                                    }
                                    TestExpected::Fault(_) => {
                                        if stagel_wasm_valtype(&canon_ret)
                                            .is_some()
                                        {
                                            fctx.fb.drop_op()?;
                                        }
                                        // Normal return when fault was expected: `__test_passed` stays 0
                                    }
                                }
                            }
                        }

                        let ctoks = cfb.into_routine_shorthands()?;
                        self.linker.define_routine(case_fn_idx, ctoks)?;
                        case_funcs.push(case_fn_idx);
                    }
                }
            }
        }

        // Synthesize exported `step() -> i32` parsing decimal ASCII `case_id`
        // from mailbox input `(ptr = mem[0], len = mem[4])`.
        let step_idx = self.linker.reserve_routine("step")?;
        let mut sfb = WasmFuncBuilder::new(Vec::new(), Some(WasmValType::I32));
        let in_ptr = sfb.alloc_local(WasmValType::I32)?;
        let in_len = sfb.alloc_local(WasmValType::I32)?;
        let idx_loc = sfb.alloc_local(WasmValType::I32)?;
        let case_id_loc = sfb.alloc_local(WasmValType::I32)?;

        // Reset bump heap pointer at start of each test invocation if present
        if let Some(&heap_g) = self.linker.global_by_name_opt("__heap_ptr") {
            sfb.i32_const(256)?;
            sfb.global_set(heap_g)?;
        }

        sfb.i32_const(0)?;
        sfb.i32_load(2, 0)?;
        sfb.local_set(in_ptr)?;
        sfb.i32_const(4)?;
        sfb.i32_load(2, 0)?;
        sfb.local_set(in_len)?;

        sfb.i32_const(0)?;
        sfb.local_set(idx_loc)?;
        sfb.i32_const(0)?;
        sfb.local_set(case_id_loc)?;

        sfb.block_open(None)?;
        sfb.loop_open(None)?;
        sfb.local_get(idx_loc)?;
        sfb.local_get(in_len)?;
        sfb.i32_ge_u()?;
        sfb.br_if(1)?;

        sfb.local_get(case_id_loc)?;
        sfb.i32_const(10)?;
        sfb.i32_mul()?;
        sfb.local_get(in_ptr)?;
        sfb.local_get(idx_loc)?;
        sfb.i32_add()?;
        sfb.i32_load8_u(0)?;
        sfb.i32_const(48)?;
        sfb.i32_sub()?;
        sfb.i32_add()?;
        sfb.local_set(case_id_loc)?;

        sfb.local_get(idx_loc)?;
        sfb.i32_const(1)?;
        sfb.i32_add()?;
        sfb.local_set(idx_loc)?;
        sfb.br(0)?;
        sfb.end_op()?;
        sfb.end_op()?;

        for (cid, &fn_idx) in case_funcs.iter().enumerate() {
            let cid_i32 = i32::try_from(cid).context("case_id exceeds i32")?;
            sfb.local_get(case_id_loc)?;
            sfb.i32_const(cid_i32)?;
            sfb.i32_eq()?;
            sfb.if_open(None)?;
            sfb.call(fn_idx)?;
            sfb.i32_const(0)?;
            sfb.return_op()?;
            sfb.end_op()?;
        }

        sfb.unreachable()?;
        let stoks = sfb.into_routine_shorthands()?;
        self.linker.define_routine(step_idx, stoks)
    }
}

struct FuncEmitCtx<'b> {
    mod_idx: usize,
    routine_uid: usize,
    is_nested: bool,
    return_type: StageLType,
    entry_sp_local: Option<u32>,
    caller_restore_sp_local: Option<u32>,
    fb: &'b mut WasmFuncBuilder,
    scopes: Vec<ScopeLayer>,
    loop_stack: Vec<LoopLabels>,
    control_depth: u32,
    nested_counter: usize,
}

impl FuncEmitCtx<'_> {
    fn lookup_var(&self, name: &str) -> Option<&VarBinding> {
        for layer in self.scopes.iter().rev() {
            if let Some(v) = layer.vars.get(name) {
                return Some(v);
            }
        }
        None
    }

    fn lookup_nested_routine(&self, name: &str) -> Option<&NestedRoutineEntry> {
        for layer in self.scopes.iter().rev() {
            if let Some(r) = layer.routines.get(name) {
                return Some(r);
            }
        }
        None
    }

    fn enclosing_routine_captures_map(&self) -> HashMap<String, Vec<String>> {
        let mut out = HashMap::new();
        for layer in &self.scopes {
            for (rname, entry) in &layer.routines {
                out.insert(
                    rname.clone(),
                    entry.captures.iter().map(|c| c.sl_name.clone()).collect(),
                );
            }
        }
        out
    }

    fn visible_capture_modes(
        &self,
    ) -> HashMap<String, (StageLType, CapturePassMode)> {
        let mut out = HashMap::new();
        for layer in &self.scopes {
            for (vname, binding) in &layer.vars {
                match binding {
                    VarBinding::Cell { ty, .. } => {
                        out.insert(
                            vname.clone(),
                            (ty.clone(), CapturePassMode::CellPtr),
                        );
                    }
                    VarBinding::Local { ty, .. } => {
                        if let Some(vt) = stagel_wasm_valtype(ty) {
                            out.insert(
                                vname.clone(),
                                (ty.clone(), CapturePassMode::ImmVal(vt)),
                            );
                        }
                    }
                }
            }
        }
        out
    }
}

fn workspace_has_nested_routines(workspace: &ValidatedWorkspace) -> bool {
    for vm in &workspace.modules {
        for item in &vm.module.items {
            match item {
                TopDecl::Routine(r) => {
                    if expr_contains_nested_routine(&r.body) {
                        return true;
                    }
                }
                TopDecl::Value(v) => {
                    if expr_contains_nested_routine(&v.value) {
                        return true;
                    }
                }
                TopDecl::Struct(_) | TopDecl::Comment(_) => {}
            }
        }
    }
    false
}

fn expr_contains_nested_routine(expr: &Expr) -> bool {
    match expr {
        Expr::RoutineDecl(_) => true,
        Expr::Block { stmts, .. } => stmts.iter().any(|it| match it {
            BlockItem::Expr(e) => expr_contains_nested_routine(e),
            BlockItem::Comment(_) => false,
        }),
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            expr_contains_nested_routine(cond)
                || expr_contains_nested_routine(then_branch)
                || expr_contains_nested_routine(else_branch)
        }
        Expr::While { cond, body, .. } => {
            expr_contains_nested_routine(cond)
                || expr_contains_nested_routine(body)
        }
        Expr::ForEach { list, body, .. } => {
            expr_contains_nested_routine(list)
                || expr_contains_nested_routine(body)
        }
        Expr::Let { init: Some(e), .. }
        | Expr::Const { value: e, .. }
        | Expr::Set { value: e, .. }
        | Expr::Return { value: Some(e), .. }
        | Expr::Unary { operand: e, .. }
        | Expr::Field { base: e, .. }
        | Expr::Conv { expr: e, .. }
        | Expr::Bitcast { expr: e, .. }
        | Expr::BufNew { capacity: e, .. } => expr_contains_nested_routine(e),
        Expr::Call { args, .. }
        | Expr::List { elements: args, .. }
        | Expr::TupleNew { elements: args, .. }
        | Expr::StructNew { fields: args, .. } => {
            args.iter().any(expr_contains_nested_routine)
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            expr_contains_nested_routine(left)
                || expr_contains_nested_routine(right)
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            expr_contains_nested_routine(first)
                || expr_contains_nested_routine(second)
                || expr_contains_nested_routine(third)
        }
        _ => false,
    }
}

fn collect_set_targets_deep(expr: &Expr, out: &mut HashSet<String>) {
    match expr {
        Expr::Set { name, value, .. } => {
            out.insert(name.clone());
            collect_set_targets_deep(value, out);
        }
        Expr::RoutineDecl(r) => {
            collect_set_targets_deep(&r.body, out);
        }
        Expr::Block { stmts, .. } => {
            for it in stmts {
                if let BlockItem::Expr(e) = it {
                    collect_set_targets_deep(e, out);
                }
            }
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_set_targets_deep(cond, out);
            collect_set_targets_deep(then_branch, out);
            collect_set_targets_deep(else_branch, out);
        }
        Expr::While { cond, body, .. } => {
            collect_set_targets_deep(cond, out);
            collect_set_targets_deep(body, out);
        }
        Expr::ForEach { list, body, .. } => {
            collect_set_targets_deep(list, out);
            collect_set_targets_deep(body, out);
        }
        Expr::Let { init: Some(e), .. }
        | Expr::Const { value: e, .. }
        | Expr::Return { value: Some(e), .. }
        | Expr::Unary { operand: e, .. }
        | Expr::Field { base: e, .. }
        | Expr::Conv { expr: e, .. }
        | Expr::Bitcast { expr: e, .. }
        | Expr::BufNew { capacity: e, .. } => collect_set_targets_deep(e, out),
        Expr::Call { args, .. }
        | Expr::List { elements: args, .. }
        | Expr::TupleNew { elements: args, .. }
        | Expr::StructNew { fields: args, .. } => {
            for arg in args {
                collect_set_targets_deep(arg, out);
            }
        }
        Expr::Binary { left, right, .. }
        | Expr::With {
            base: left,
            value: right,
            ..
        } => {
            collect_set_targets_deep(left, out);
            collect_set_targets_deep(right, out);
        }
        Expr::Ternary {
            first,
            second,
            third,
            ..
        } => {
            collect_set_targets_deep(first, out);
            collect_set_targets_deep(second, out);
            collect_set_targets_deep(third, out);
        }
        _ => {}
    }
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
    use super::*;
    use crate::stagel3::dc_tokens::encode_module_to_dc_tokens;
    use crate::stagel3::parser::parse_module;
    use crate::stagel3::seed_linker::{
        bundle_dc_module_for_wasm_converter, sl3_to_dc_tokens_with_seed_graph,
    };
    use crate::stagel3::wasm_codegen::compile_sl3_to_dc_wasm_with_seed_graph;
    use ctb_formats_dcdata::stagel_dc_alloc::{
        DiscoveredStagelFile, reconcile_stagel_and_csv_in_memory,
    };
    use ctb_formats_dcdata::syntax::default_syntax_resolver;
    use ctb_formats_dcdata::wat::{ImplStage, wat_to_dc_shorthands};
    use ctb_formats_dcdata::{DcChar, DcShorthand, SeedGraphIndex};
    use ctb_formats_dcstring::converters::wasm::{
        DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
        WasmStepOutcome, dcmstring_to_wasm,
        expand_graph_wasm_shorthands_to_dcmstring, run_dc_wasm_pure_conversion,
        run_dc_wasm_pure_conversion_with_resolver_and_quota,
        run_graph_wasm_tokens_on_dc_slice_with_quota,
    };
    use ctb_formats_dcstring::{DcMstr, DcMstring};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    fn ascii_dcmstring(s: &str) -> DcMstring {
        let mut out = DcMstring::new();
        for ch in s.chars() {
            out.push_char(DcChar::from_u128(u128::from(u32::from(ch))));
        }
        out
    }

    fn load_stagel3_to_wasm_shorthands() -> &'static [DcShorthand] {
        static CACHE: OnceLock<Vec<DcShorthand>> = OnceLock::new();
        CACHE.get_or_init(|| {
            let wat_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
                "../dcdata/data-src/stage_0_impls/f1680_stagel3_to_wasm.wat",
            );
            let wat_src = std::fs::read_to_string(&wat_path)
                .expect("Failed to read f1680_stagel3_to_wasm.wat");
            wat_to_dc_shorthands(&wat_src).expect(
                "wat_to_dc_shorthands failed on f1680_stagel3_to_wasm.wat",
            )
        })
    }

    fn load_stagel3_to_wasm_bytes() -> &'static [u8] {
        static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
        BYTES.get_or_init(|| {
            let shorthands = load_stagel3_to_wasm_shorthands();
            let resolver = default_syntax_resolver();
            let compiler_dc_wasm = expand_graph_wasm_shorthands_to_dcmstring(
                shorthands,
                resolver.as_ref(),
            )
            .expect("expand_graph_wasm_shorthands_to_dcmstring failed");
            dcmstring_to_wasm(&compiler_dc_wasm)
                .expect("dcmstring_to_wasm failed on stagel3_to_wasm.wat")
        })
    }

    fn compile_dc_tokens_via_wat_compiler(
        raw_tokens: &[DcChar],
        seed_graph: &SeedGraphIndex,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let bundled = bundle_dc_module_for_wasm_converter(
            raw_tokens,
            seed_graph,
            resolver.as_ref(),
        )?;
        let mut input_doc = DcMstring::new();
        for tok in bundled {
            input_doc.push_char(tok);
        }
        let limits = DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            max_step_output_bytes: 16 * 1024 * 1024,
            max_session_output_bytes: 16 * 1024 * 1024,
            ..DcWasmResourceLimits::default()
        };
        let mut session = DcWasmSession::from_wasm_bytes_with_limits(
            load_stagel3_to_wasm_bytes(),
            &input_doc,
            None,
            limits,
        )?;
        match session.step()? {
            WasmStepOutcome::Complete(doc) => Ok(doc),
            other => bail!("Unexpected converter step outcome: {other:?}"),
        }
    }

    fn run_target_with_high_quota(
        wasm_doc: &DcMstr,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let quota = SharedWasmTaskQuota::new(DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            ..DcWasmResourceLimits::default()
        });
        run_dc_wasm_pure_conversion_with_resolver_and_quota(
            wasm_doc,
            input,
            resolver.as_ref(),
            Some(quota),
        )
    }

    fn run_target_with_capabilities(
        wasm_doc: &DcMstr,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let resolver = default_syntax_resolver();
        let sg = SeedGraphIndex::shared()?;
        let limits = DcWasmResourceLimits {
            max_instructions_per_step: 200_000_000,
            max_memory_pages: 256,
            ..DcWasmResourceLimits::default()
        };
        let quota = SharedWasmTaskQuota::new(limits);
        let mut session = DcWasmSession::from_dc_wasm_with_limits(
            wasm_doc,
            input,
            sg.system_block_most_recent_node_id(),
            resolver.as_ref(),
            limits,
        )?;
        session.set_shared_task_quota(quota.clone())?;
        ctb_formats_dcstring::converters::run_wasm_session_pure_with_graph_capabilities(
            &mut session,
            resolver.as_ref(),
            Some(quota),
        )
    }

    fn assert_self_hosted_matches_rust_wasm(
        sl3_src: &str,
        seed_graph: &SeedGraphIndex,
        input: &DcMstr,
    ) -> Result<DcMstring> {
        let rust_dc_wasm =
            compile_sl3_to_dc_wasm_with_seed_graph(sl3_src, seed_graph)
                .context(
                    "during host Rust compile_sl3_to_dc_wasm_with_seed_graph",
                )?;
        let rust_out = run_target_with_high_quota(&rust_dc_wasm, input)
            .context("during host Rust target WASM execution")?;

        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, seed_graph)
            .context("during sl3_to_dc_tokens_with_seed_graph")?;
        let wat_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&dc_tokens, seed_graph)
                .context("during stagel3_to_wasm.wat compiler step")?;
        let _wasm_bytes = dcmstring_to_wasm(&wat_dc_wasm).context(
            "Self-hosted stagel3_to_wasm.wat output failed dcmstring_to_wasm",
        )?;
        let wat_out = run_target_with_high_quota(&wat_dc_wasm, input)
            .context("during self-hosted compiled target WASM execution")?;

        assert_eq!(
            wat_out, rust_out,
            "Self-hosted stagel3_to_wasm.wat output differed from host Rust wasm_codegen"
        );
        Ok(wat_out)
    }

    fn assert_self_hosted_runtime_traps(
        sl3_src: &str,
        seed_graph: &SeedGraphIndex,
        input: &DcMstr,
    ) -> Result<()> {
        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, seed_graph)?;
        let wat_dc_wasm =
            compile_dc_tokens_via_wat_compiler(&dc_tokens, seed_graph)?;
        let _wasm_bytes = dcmstring_to_wasm(&wat_dc_wasm)?;
        ensure!(
            run_target_with_high_quota(&wat_dc_wasm, input).is_err(),
            "Expected compiled WASM target to trap on input"
        );
        Ok(())
    }

    fn assert_self_hosted_compile_traps_sl3(
        raw_sl3_unvalidated: &str,
        seed_graph: &SeedGraphIndex,
    ) -> Result<()> {
        let ast = parse_module(raw_sl3_unvalidated)?;
        let raw_tokens = encode_module_to_dc_tokens(&ast)?;
        ensure!(
            compile_dc_tokens_via_wat_compiler(&raw_tokens, seed_graph)
                .is_err(),
            "Expected stagel3_to_wasm.wat to trap at compile time on invalid StageL 3 source:\n{raw_sl3_unvalidated}"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_self_hosted_wat_assembles_and_compiles_minimal_module() -> Result<()>
    {
        let shorthands = load_stagel3_to_wasm_shorthands();
        let resolver = default_syntax_resolver();
        let sg = SeedGraphIndex::shared()?;
        let minimal_src = r#"
v/l/u8/step l/u8/input
    concat b"<<" concat l/u8/input b">>".
"#;
        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(minimal_src, sg)?;
        let bundled = bundle_dc_module_for_wasm_converter(
            &dc_tokens,
            sg,
            resolver.as_ref(),
        )?;
        let quota = SharedWasmTaskQuota::new(DcWasmResourceLimits {
            max_instructions_per_step: 50_000_000,
            max_memory_pages: 256,
            ..DcWasmResourceLimits::default()
        });
        let wat_dc_wasm = run_graph_wasm_tokens_on_dc_slice_with_quota(
            shorthands,
            &bundled,
            resolver.as_ref(),
            Some(quota),
        )?;
        let out = run_dc_wasm_pure_conversion(
            &wat_dc_wasm,
            &ascii_dcmstring("StageL3"),
        )?;
        assert_eq!(out, ascii_dcmstring("<<StageL3>>"));
        Ok(())
    }


    #[crate::ctb_test]
    fn test_self_hosted_rejects_invalid_types_cycles_and_buf_prohibitions()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;

        // 1. Direct unguarded struct cycle
        assert_self_hosted_compile_traps_sl3(
            "struct bad: bad.\nv/i32/main :: i32:0.\n",
            sg,
        )?;
        // 2. Tuple-mediated unguarded struct cycle
        assert_self_hosted_compile_traps_sl3(
            "struct nodeA: tup: i32 nodeB }.\nstruct nodeB: nodeA.\nv/i32/main :: i32:0.\n",
            sg,
        )?;
        // 3. Nominal struct distinction (`p1` vs `p2` with identical slot types)
        assert_self_hosted_compile_traps_sl3(
            "struct p1: i32 i32.\nstruct p2: i32 i32.\nv/p2/bad :: structNew p1: i32:1 i32:2 ::.\n",
            sg,
        )?;
        // 4. `pub struct` containing `buf/u8`
        assert_self_hosted_compile_traps_sl3(
            "ns bad/mod.\npub struct leak: buf/u8 u32.\n",
            sg,
        )?;
        // 5. `l/buf/u8` (list over mutable buffer)
        assert_self_hosted_compile_traps_sl3(
            "v/u64/bad l/buf/u8/xs :: len /xs.\n",
            sg,
        )?;
        // 6. `eq` on `buf`-containing struct
        assert_self_hosted_compile_traps_sl3(
            "struct bbox: buf/u8.\nv/b/bad\n    let bbox/x structNew bbox: bufNew u8: u64:1 } }.\n    eq /x /x.\n",
            sg,
        )?;
        // 7. Capturing `buf/u8` in a nested routine
        assert_self_hosted_compile_traps_sl3(
            "v/u64/bad\n    let buf/u8/bufVar bufNew u8: u64:2.\n    const v/u64/inner } len /bufVar.\n    inner.\n",
            sg,
        )?;
        // 8. Top-level constant cycle
        assert_self_hosted_compile_traps_sl3(
            "const i32/valA /valB.\nconst i32/valB /valA.\nv/i32/main :: /valA.\n",
            sg,
        )?;
        // 9. Impure top-level constant (`bufNew` inside `const`)
        assert_self_hosted_compile_traps_sl3(
            "const l/u8/bad bufFreeze bufNew u8: u64:2.\nv/u64/main :: len /bad.\n",
            sg,
        )?;
        // 10. Truncated raw Token-Dc stream (`[Dc 2192]` without `Dc 2193`)
        let truncated = [ctb_formats_dcdata::dc::DC_BEGIN_MODULE];
        ensure!(
            compile_dc_tokens_via_wat_compiler(&truncated, sg).is_err(),
            "Truncated Token-Dc module must trap in stagel3_to_wasm.wat"
        );

        Ok(())
    }
}
