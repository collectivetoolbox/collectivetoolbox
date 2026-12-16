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

//! Safe-Rust substitute struct, trait implementation, and standalone module emitter.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn emit_generated_allows(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("    ");
    }
    out.push_str(
        "#[allow(\n\
         dead_code,\n\
         non_camel_case_types,\n\
         unused_mut,\n\
         unused_variables,\n\
         unused_assignments,\n\
         unreachable_code,\n\
         clippy::too_many_lines,\n\
         clippy::cognitive_complexity,\n\
         clippy::needless_continue,\n\
         clippy::redundant_else,\n\
         clippy::collapsible_if,\n\
         clippy::collapsible_else_if,\n\
         clippy::unnecessary_wraps,\n\
         clippy::match_same_arms,\n\
         clippy::single_match_else,\n\
         clippy::too_many_arguments,\n\
         clippy::let_and_return,\n\
         clippy::manual_let_else,\n\
         clippy::shadow_unrelated,\n\
         clippy::type_complexity,\n\
         clippy::almost_swapped,\n\
         clippy::needless_update,\n\
         reason = \"Generated WASM-to-Rust substitute function\"\n\
         )]\n",
    );
}

pub(super) fn validate_transpilable_module(
    wasm_bytes: &[u8],
    parsed: &TinyWasmModule,
    code_bodies: &[CodeBodyRaw<'_>],
) -> Result<(usize, usize)> {
    ensure!(
        parsed.imports.is_empty(),
        "WebAssembly modules with host imports are not supported in native substitutes"
    );
    ensure!(
        parsed.funcs.len() == code_bodies.len(),
        "WASM Section 10 body count ({}) does not match parsed function count ({})",
        code_bodies.len(),
        parsed.funcs.len()
    );
    ensure!(
        parsed.exports.iter().all(|exp| {
            !exp.name.starts_with("__ctb_")
                || exp.name.as_ref() == CTB_CAPABILITY_YIELD_EXPORT
        }),
        "WebAssembly module must not declare reserved '__ctb_*' exports"
    );
    let initial_memory_pages = parsed.memory_types.iter().try_fold(
        0usize,
        |acc, m| -> Result<usize> {
            ensure!(
                m.arch == MemoryArch::I32,
                "memory64 is not supported in native substitutes"
            );
            let init = usize::try_from(m.page_count_initial)?;
            Ok(acc.saturating_add(init))
        },
    )?;
    let initial_table_elements = parsed.table_types.iter().try_fold(
        0usize,
        |acc, t| -> Result<usize> {
            let init = usize::try_from(t.size_initial)?;
            Ok(acc.saturating_add(init))
        },
    )?;
    let _ = wasm_bytes;
    Ok((initial_memory_pages, initial_table_elements))
}

pub(super) fn resolve_entry_and_specials(
    parsed: &TinyWasmModule,
    fn_sigs: &[FnSigInfo],
) -> Result<(
    &'static str,
    usize,
    EntrySignatureKind,
    Option<usize>,
    Option<usize>,
    Option<usize>,
)> {
    let step_exp = parsed
        .exports
        .iter()
        .find(|e| e.kind == ExternalKind::Func && e.name.as_ref() == "step");
    let main_exp = parsed
        .exports
        .iter()
        .find(|e| e.kind == ExternalKind::Func && e.name.as_ref() == "main");
    let (entry_name, entry_idx) = match (step_exp, main_exp) {
        (Some(exp), _) => ("step", usize::try_from(exp.index)?),
        (None, Some(exp)) => ("main", usize::try_from(exp.index)?),
        (None, None) => {
            bail!(
                "WebAssembly module must export a 'step' or 'main' entry function"
            )
        }
    };
    let entry_sig = classify_entry_sig(
        fn_sigs
            .get(entry_idx)
            .context("Exported entry function index out of bounds")?,
    )?;

    let memory_export_idx = parsed
        .exports
        .iter()
        .find(|e| e.kind == ExternalKind::Memory && e.name.as_ref() == "memory")
        .map(|e| usize::try_from(e.index))
        .transpose()?;

    let mut cap_yield_func_idx = None;
    if let Some(exp) = parsed
        .exports
        .iter()
        .find(|e| e.name.as_ref() == CTB_CAPABILITY_YIELD_EXPORT)
    {
        ensure!(
            exp.kind == ExternalKind::Func,
            "Reserved export '{CTB_CAPABILITY_YIELD_EXPORT}' must be a function"
        );
        let idx = usize::try_from(exp.index)?;
        let sig = fn_sigs
            .get(idx)
            .context("Reserved capability yield index out of bounds")?;
        ensure!(
            sig.params.is_empty() && sig.results.is_empty(),
            "Reserved export '{CTB_CAPABILITY_YIELD_EXPORT}' must have signature () -> ()"
        );
        cap_yield_func_idx = Some(idx);
    }

    let heap_ptr_global_idx = parsed
        .exports
        .iter()
        .find(|e| {
            e.kind == ExternalKind::Global && e.name.as_ref() == "__heap_ptr"
        })
        .and_then(|e| {
            let idx = usize::try_from(e.index).ok()?;
            let g = parsed.globals.get(idx)?;
            (g.ty.mutable && g.ty.ty == ValType::I32).then_some(idx)
        });

    Ok((
        entry_name,
        entry_idx,
        entry_sig,
        memory_export_idx,
        cap_yield_func_idx,
        heap_ptr_global_idx,
    ))
}

fn emit_tail_call_types_and_dispatch(
    out: &mut String,
    tail_target_fns: &BTreeSet<usize>,
    fn_sigs: &[FnSigInfo],
    emit_item_allows: bool,
) {
    let mut grouped: BTreeMap<
        String,
        (&[RustValTy], Vec<(usize, &FnSigInfo)>),
    > = BTreeMap::new();
    for (idx, sig) in fn_sigs.iter().enumerate() {
        if tail_target_fns.contains(&idx) {
            let slug = ret_sig_slug(&sig.results);
            let entry = grouped
                .entry(slug)
                .or_insert_with(|| (&sig.results, Vec::new()));
            entry.1.push((idx, sig));
        }
    }

    for (slug, (ret_tys, members)) in &grouped {
        let ret_ty = ret_type_expr(ret_tys);
        if emit_item_allows {
            emit_generated_allows(out, 0);
        }
        let _ = writeln!(out, "enum TailTarget_{slug} {{");
        for &(fn_idx, sig) in members {
            let ptys: Vec<&str> =
                sig.params.iter().map(|t| t.rust_ty()).collect();
            let _ = writeln!(out, "    Func{fn_idx}({}),", ptys.join(", "));
        }
        out.push_str("}\n\n");

        if emit_item_allows {
            emit_generated_allows(out, 0);
        }
        let _ = writeln!(out, "enum TailStep_{slug} {{");
        let _ = writeln!(out, "    Done({ret_ty}),");
        let _ = writeln!(out, "    Tail(TailTarget_{slug}),");
        out.push_str("}\n\n");
    }

    if !grouped.is_empty() {
        if emit_item_allows {
            emit_generated_allows(out, 0);
        }
        out.push_str("impl SubstituteInstance {\n");
        for (slug, (ret_tys, members)) in &grouped {
            let ret_ty = ret_type_expr(ret_tys);
            out.push_str("    #[inline(never)]\n");
            let _ = writeln!(
                out,
                "    fn tail_dispatch_{slug}(vm: &mut SubstituteVm, mut step_val: TailStep_{slug}, host: &mut dyn WasmSubstituteHost) -> std::result::Result<{ret_ty}, WasmTrap> {{"
            );
            out.push_str("        loop {\n");
            out.push_str("            match step_val {\n");
            out.push_str("                TailStep_");
            out.push_str(slug);
            out.push_str("::Done(res) => return Ok(res),\n");
            out.push_str("                TailStep_");
            out.push_str(slug);
            out.push_str("::Tail(target) => match target {\n");
            for &(fn_idx, sig) in members {
                let pnames: Vec<String> =
                    (0..sig.params.len()).map(|i| format!("p{i}")).collect();
                let mut call_args =
                    Vec::with_capacity(pnames.len().saturating_add(2));
                call_args.push("vm".to_owned());
                call_args.extend(pnames.iter().cloned());
                call_args.push("host".to_owned());
                let _ = writeln!(
                    out,
                    "                    TailTarget_{slug}::Func{fn_idx}({}) => step_val = SubstituteInstance::fn_{fn_idx}_step({})?,",
                    pnames.join(", "),
                    call_args.join(", ")
                );
            }
            out.push_str("                },\n");
            out.push_str("            }\n");
            out.push_str("        }\n");
            out.push_str("    }\n\n");
        }
        out.push_str("}\n\n");
    }
}

fn emit_data_and_elem_consts(out: &mut String, parsed: &TinyWasmModule) {
    for (i, seg) in parsed.data.iter().enumerate() {
        emit_bytes_const(out, &format!("DATA_SEG_{i}"), &seg.data);
    }
    if !parsed.data.is_empty() {
        out.push('\n');
    }

    for (i, seg) in parsed.elements.iter().enumerate() {
        let mut items = Vec::with_capacity(seg.items.len());
        for item in &seg.items {
            match item {
                ElementItem::Func(idx)
                | ElementItem::Expr(ConstInstruction::RefFunc(idx)) => {
                    items.push(format!("Some({idx}u32)"));
                }
                ElementItem::Expr(ConstInstruction::RefNull(_)) => {
                    items.push("None".to_owned());
                }
                other => {
                    let _ = other;
                    items.push("None".to_owned());
                }
            }
        }
        let _ = writeln!(
            out,
            "const ELEM_SEG_{i}: &[Option<u32>] = &[{}];",
            items.join(", ")
        );
    }
    if !parsed.elements.is_empty() {
        out.push('\n');
    }
}

fn emit_struct_and_instantiate(
    out: &mut String,
    module: &AnalyzedModule<'_>,
    emit_item_allows: bool,
) -> Result<()> {
    if emit_item_allows {
        emit_generated_allows(out, 0);
    }
    out.push_str("struct SubstituteInstance {\n    vm: SubstituteVm,\n}\n\n");

    let hex_bytes: Vec<String> = module
        .wasm_sha256
        .iter()
        .map(|b| format!("0x{b:02x}"))
        .collect();
    let graph_targets_ref = "&[]";
    let _ = writeln!(
        out,
        "const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {{\n\
         \x20   name: {:?},\n\
         \x20   accounting_version: {WASM_RESOURCE_ACCOUNTING_VERSION}u32,\n\
         \x20   wasm_sha256: [{}],\n\
         \x20   entry_func_name: {:?},\n\
         \x20   has_start_func: {},\n\
         \x20   initial_memory_pages: {}usize,\n\
         \x20   initial_table_elements: {}usize,\n\
         \x20   static_data_end: {}usize,\n\
         \x20   num_memories: {}usize,\n\
         \x20   num_tables: {}usize,\n\
         \x20   graph_targets: {graph_targets_ref},\n\
         }};\n\n",
        module.name,
        hex_bytes.join(", "),
        module.entry_name,
        module.parsed.start_func.is_some(),
        module.initial_memory_pages,
        module.initial_table_elements,
        module.static_data_end,
        module.parsed.memory_types.len(),
        module.parsed.table_types.len(),
    );

    if emit_item_allows {
        emit_generated_allows(out, 0);
    }
    out.push_str(
        "fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {\n",
    );
    for (i, g) in module.parsed.globals.iter().enumerate() {
        let prefix_globals = module
            .parsed
            .globals
            .get(..i)
            .context("WASM global prefix index out of bounds")?;
        let expr = emit_const_instruction(&g.init, prefix_globals, "")?;
        let ty = RustValTy::from_val_type(g.ty.ty)?;
        let _ = writeln!(out, "    let g{i}: {} = {expr};", ty.rust_ty());
    }
    out.push_str("    let memories = vec![\n");
    for m in &module.parsed.memory_types {
        let init = u32::try_from(m.page_count_initial)?;
        let max_s = match m.page_count_max {
            Some(max_p) => format!("Some({}u32)", u32::try_from(max_p)?),
            None => "None".to_owned(),
        };
        let _ =
            writeln!(out, "        WasmLinearMemory::new({init}u32, {max_s}),");
    }
    out.push_str("    ];\n");
    out.push_str("    let tables = vec![\n");
    for t in &module.parsed.table_types {
        let max_s = match t.size_max {
            Some(m) => format!("Some({m}u32)"),
            None => "None".to_owned(),
        };
        let _ = writeln!(
            out,
            "        WasmTable::new({}u32, {max_s}),",
            t.size_initial
        );
    }
    out.push_str("    ];\n");
    out.push_str("    let passive_data: Vec<Option<&'static [u8]>> = vec![\n");
    for (i, seg) in module.parsed.data.iter().enumerate() {
        if matches!(seg.kind, DataKind::Passive) {
            let _ = writeln!(out, "        Some(DATA_SEG_{i}),");
        } else {
            out.push_str("        None,\n");
        }
    }
    out.push_str("    ];\n");
    out.push_str(
        "    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![\n",
    );
    for (i, seg) in module.parsed.elements.iter().enumerate() {
        if matches!(seg.kind, ElementKind::Passive) {
            let _ = writeln!(out, "        Some(ELEM_SEG_{i}),");
        } else {
            out.push_str("        None,\n");
        }
    }
    out.push_str("    ];\n");
    out.push_str(
        "    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);\n",
    );

    if let Some(hp_idx) = module.heap_ptr_global_idx {
        let _ = writeln!(out, "    vm.heap_ptr = g{hp_idx};");
        out.push_str("    vm.has_heap_ptr = true;\n");
    }

    let mut typed_inits: [Vec<String>; 5] = Default::default();
    for (i, slot) in module.global_slots.iter().enumerate() {
        if let GlobalSlot::Typed(ty, _) = slot
            && let Some(bucket) = typed_inits.get_mut(ty.array_idx())
        {
            bucket.push(format!("g{i}"));
        }
    }
    let field_names = [
        "globals_i32",
        "globals_i64",
        "globals_f32",
        "globals_f64",
        "globals_ref",
    ];
    for (field, bucket) in field_names.into_iter().zip(typed_inits.iter()) {
        if !bucket.is_empty() {
            let _ =
                writeln!(out, "    vm.{field} = vec![{}];", bucket.join(", "));
        }
    }

    for (i, seg) in module.parsed.data.iter().enumerate() {
        if let DataKind::Active { mem, offset } = &seg.kind {
            let off = eval_const_usize_expr(offset, &module.parsed.globals)?;
            let _ = writeln!(
                out,
                "    let _ = vm.init_active_data({mem}usize, {off}usize, DATA_SEG_{i});"
            );
        }
    }
    for (i, seg) in module.parsed.elements.iter().enumerate() {
        if let ElementKind::Active { table, offset } = &seg.kind {
            let off = eval_const_usize_expr(offset, &module.parsed.globals)?;
            let _ = writeln!(
                out,
                "    let _ = vm.init_active_elem({table}usize, {off}usize, ELEM_SEG_{i});"
            );
        }
    }

    out.push_str("    Box::new(SubstituteInstance { vm })\n}\n\n");
    Ok(())
}

fn emit_trait_impl(
    out: &mut String,
    module: &AnalyzedModule<'_>,
    emit_item_allows: bool,
) -> Result<()> {
    if emit_item_allows {
        emit_generated_allows(out, 0);
    }
    out.push_str("impl WasmSubstituteInstance for SubstituteInstance {\n");
    out.push_str(
        "    fn meta(&self) -> SubstituteModuleMeta {\n        MODULE_META\n    }\n\n",
    );
    out.push_str(
        "    fn vm(&self) -> &SubstituteVm {\n        &self.vm\n    }\n\n",
    );
    out.push_str(
        "    fn vm_mut(&mut self) -> &mut SubstituteVm {\n        &mut self.vm\n    }\n\n",
    );
    match module.memory_export_idx {
        Some(idx) => {
            let _ = writeln!(
                out,
                "    fn exported_memory_index(&self) -> Option<usize> {{\n        Some({idx}usize)\n    }}\n"
            );
        }
        None => {
            out.push_str(
                "    fn exported_memory_index(&self) -> Option<usize> {\n        None\n    }\n\n",
            );
        }
    }

    out.push_str("    fn exported_global_i32(&self, name: &str) -> Option<i32> {\n        match name {\n");
    for exp in &module.parsed.exports {
        if exp.kind == ExternalKind::Global {
            let idx = usize::try_from(exp.index)?;
            if let Some(slot) = module.global_slots.get(idx) {
                match slot {
                    GlobalSlot::HeapPtr => {
                        let _ = writeln!(
                            out,
                            "            {:?} => Some(self.vm.heap_ptr),",
                            exp.name.as_ref()
                        );
                    }
                    GlobalSlot::Typed(RustValTy::I32, per_type_slot) => {
                        let _ = writeln!(
                            out,
                            "            {:?} => self.vm.globals_i32.get({per_type_slot}usize).copied(),",
                            exp.name.as_ref()
                        );
                    }
                    GlobalSlot::Typed(_, _) => {}
                }
            }
        }
    }
    out.push_str("            _ => None,\n        }\n    }\n\n");

    out.push_str("    fn exported_global_i64(&self, name: &str) -> Option<i64> {\n        match name {\n");
    for exp in &module.parsed.exports {
        if exp.kind == ExternalKind::Global {
            let idx = usize::try_from(exp.index)?;
            if let Some(GlobalSlot::Typed(RustValTy::I64, per_type_slot)) =
                module.global_slots.get(idx)
            {
                let _ = writeln!(
                    out,
                    "            {:?} => self.vm.globals_i64.get({per_type_slot}usize).copied(),",
                    exp.name.as_ref()
                );
            }
        }
    }
    out.push_str("            _ => None,\n        }\n    }\n\n");

    if module.heap_ptr_global_idx.is_some() {
        out.push_str(
            "    fn set_heap_ptr(&mut self, val: i32) -> bool {\n        self.vm.heap_ptr = val;\n        true\n    }\n\n",
        );
    } else {
        out.push_str(
            "    fn set_heap_ptr(&mut self, _val: i32) -> bool {\n        false\n    }\n\n",
        );
    }

    match module.parsed.start_func {
        Some(start_u32) => {
            let start_idx = usize::try_from(start_u32)?;
            let start_call = format_call_invocation(start_idx, &[], module);
            let _ = writeln!(
                out,
                "    fn call_start(&mut self, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {{\n\
                 \x20       let vm = &mut self.vm;\n\
                 \x20       vm.enter_call()?;\n\
                 \x20       vm.begin_fast_epoch();\n\
                 \x20       let res = {start_call};\n\
                 \x20       vm.end_fast_epoch();\n\
                 \x20       vm.exit_call();\n\
                 \x20       res\n\
                 \x20   }}\n"
            );
        }
        None => {
            out.push_str(
                "    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {\n        Ok(())\n    }\n\n",
            );
        }
    }

    let raw_entry_args: Vec<String> = match module.entry_sig {
        EntrySignatureKind::UnitToI32 | EntrySignatureKind::UnitToUnit => {
            Vec::new()
        }
        EntrySignatureKind::I32PairToI32
        | EntrySignatureKind::I32PairToUnit => {
            vec!["in_ptr".to_owned(), "in_len".to_owned()]
        }
    };
    let entry_call =
        format_call_invocation(module.entry_idx, &raw_entry_args, module);
    let entry_body = match module.entry_sig {
        EntrySignatureKind::UnitToI32 | EntrySignatureKind::I32PairToI32 => {
            entry_call
        }
        EntrySignatureKind::UnitToUnit | EntrySignatureKind::I32PairToUnit => {
            format!("{entry_call}.map(|()| 0i32)")
        }
    };
    let _ = writeln!(
        out,
        "    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {{\n\
         \x20       let _ = (in_ptr, in_len);\n\
         \x20       let vm = &mut self.vm;\n\
         \x20       vm.enter_call()?;\n\
         \x20       vm.begin_fast_epoch();\n\
         \x20       let res = {entry_body};\n\
         \x20       vm.end_fast_epoch();\n\
         \x20       vm.exit_call();\n\
         \x20       res\n\
         \x20   }}\n\
         }}\n"
    );
    Ok(())
}

fn emit_local_functions_impl(
    out: &mut String,
    module: &AnalyzedModule<'_>,
    local_fn_indices: &[usize],
    emit_item_allows: bool,
) -> Result<()> {
    if local_fn_indices.is_empty() {
        return Ok(());
    }
    if emit_item_allows {
        emit_generated_allows(out, 0);
    }
    out.push_str("impl SubstituteInstance {\n");
    for &fn_idx in local_fn_indices {
        let body = module
            .code_bodies
            .get(fn_idx)
            .context("Code body out of bounds during emission")?;
        let sig = module
            .fn_sigs
            .get(fn_idx)
            .context("Function signature out of bounds during emission")?;
        let ret_slug = ret_sig_slug(&sig.results);
        let is_cross_tail_step = module.tail_target_fns.contains(&fn_idx);
        let use_self_tail = *module
            .has_self_tail
            .get(fn_idx)
            .context("Function index out of bounds in has_self_tail")?;

        let mut params_decl = vec!["vm: &mut SubstituteVm".to_owned()];
        let mut forward_args =
            Vec::with_capacity(sig.params.len().saturating_add(2));
        forward_args.push("vm".to_owned());
        for (i, pt) in sig.params.iter().enumerate() {
            params_decl.push(format!("p{i}: {}", pt.rust_ty()));
            forward_args.push(format!("p{i}"));
        }
        params_decl.push("host: &mut dyn WasmSubstituteHost".to_owned());
        forward_args.push("host".to_owned());

        let ret_ty = ret_type_expr(&sig.results);
        let mut lowerer =
            FuncLowerer::new(fn_idx, module, is_cross_tail_step, use_self_tail)?;
        let lowered_body = lowerer.lower_body(body.code_bytes)?;

        if is_cross_tail_step {
            let step_ret_ty = format!("TailStep_{ret_slug}");
            out.push_str("    #[inline(never)]\n");
            let _ = writeln!(
                out,
                "    fn fn_{fn_idx}_step({}) -> std::result::Result<{step_ret_ty}, WasmTrap> {{",
                params_decl.join(", ")
            );
            out.push_str(&lowered_body);
            out.push_str("    }\n\n");

            let _ = writeln!(
                out,
                "    fn fn_{fn_idx}({}) -> std::result::Result<{ret_ty}, WasmTrap> {{",
                params_decl.join(", ")
            );
            let _ = writeln!(
                out,
                "        let step = SubstituteInstance::fn_{fn_idx}_step({});",
                forward_args.join(", ")
            );
            let _ = writeln!(
                out,
                "        SubstituteInstance::tail_dispatch_{ret_slug}(vm, step?, host)"
            );
            out.push_str("    }\n\n");
        } else {
            if body.code_bytes.len() > INLINE_NEVER_BYTECODE_THRESHOLD {
                out.push_str("    #[inline(never)]\n");
            }
            let _ = writeln!(
                out,
                "    fn fn_{fn_idx}({}) -> std::result::Result<{ret_ty}, WasmTrap> {{",
                params_decl.join(", ")
            );
            out.push_str(&lowered_body);
            out.push_str("    }\n\n");
        }
    }
    out.push_str("}\n\n");
    Ok(())
}

fn emit_standalone_module_source(
    module: &AnalyzedModule<'_>,
    input_sha256_hex: Option<&str>,
) -> Result<String> {
    let mut out =
        String::with_capacity(module.code_bodies.len().saturating_mul(256));
    emit_agpl_header(&mut out, module.name, input_sha256_hex);
    emit_data_and_elem_consts(&mut out, &module.parsed);
    emit_struct_and_instantiate(&mut out, module, true)?;
    emit_tail_call_types_and_dispatch(
        &mut out,
        &module.tail_target_fns,
        &module.fn_sigs,
        true,
    );

    let all_fn_indices: Vec<usize> = (0..module.code_bodies.len()).collect();
    emit_local_functions_impl(&mut out, module, &all_fn_indices, true)?;
    emit_trait_impl(&mut out, module, true)?;

    let _ = writeln!(
        out,
        "/// Returns the native WebAssembly substitute descriptor for `{}`.\n\
         #[must_use]\n\
         pub fn descriptor() -> WasmSubstituteDescriptor {{\n\
         \x20   WasmSubstituteDescriptor {{\n\
         \x20       meta: MODULE_META,\n\
         \x20       instantiate: instantiate_substitute,\n\
         \x20   }}\n\
         }}",
        module.name
    );
    Ok(out)
}

/// Validates whether `wasm_bytes` can be analyzed into a safe-Rust substitute
/// module (supported imports, value types, opcodes, and `"step"`/`"main"` entry)
/// without formatting standalone Rust source text.
///
/// # Errors
/// Returns an error if `wasm_bytes` fails validation or uses unsupported features.
pub fn validate_wasm_for_substitute(
    name: &str,
    wasm_bytes: &[u8],
) -> Result<()> {
    let _ = analyze_module(name, wasm_bytes)?;
    Ok(())
}

/// Transpiles an uninstrumented canonical WebAssembly binary into a standalone
/// safe-Rust substitute module implementing exact V2 structural-checkpoint
/// metering.
///
/// # Errors
/// Returns an error if parsing or validating `wasm_bytes` fails, if the module
/// uses unsupported features (host imports, `memory64`, `v128` SIMD, missing
/// `"step"`/`"main"` entry, or unsupported opcodes), or if constant evaluation fails.
pub fn transpile_wasm_to_safe_rust(
    wasm_bytes: &[u8],
    opts: &TranspileWasmOptions<'_>,
) -> Result<String> {
    let analyzed = analyze_module(opts.name, wasm_bytes)?;
    emit_standalone_module_source(&analyzed, opts.input_sha256_hex)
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
    use crate::converters::wasm::{
        dcmstring_to_wasm_with_resolver,
        expand_graph_wasm_shorthands_to_dcmstring,
    };
    use crate::converters::wat::wat_to_wasm;
    use ctb_formats_dcdata::syntax::{
        SyntaxRuleResolver, default_syntax_resolver,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    fn assert_clean_rust_common(src: &str) {
        assert!(!src.contains("#![allow"), "Unexpected crate-level allow");
        let after_header = src
            .split_once("use ctb_wasm_substitute_rt::{")
            .expect("Generated file missing ctb_wasm_substitute_rt import")
            .1;
        let code_lines: String = after_header
            .lines()
            .filter(|l| {
                let t = l.trim_start();
                !t.starts_with("//")
                    && !t.starts_with("const DATA_SEG_")
                    && !l.ends_with('\\')
                    && !t.ends_with("\";")
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code_lines.contains(" as "),
            "Unexpected `as` cast in generated code"
        );
        assert!(
            !code_lines.contains(".unwrap("),
            "Unexpected `.unwrap(` in generated code"
        );
        assert!(
            !code_lines.contains(".expect("),
            "Unexpected `.expect(` in generated code"
        );
        assert!(
            !code_lines.contains(".unwrap_or("),
            "Unexpected `.unwrap_or(` in generated code"
        );
        assert!(
            !code_lines.contains("unsafe"),
            "Unexpected `unsafe` block in generated code"
        );
    }

    fn assert_clean_generated_rust(src: &str) {
        assert_clean_rust_common(src);
        assert!(
            src.contains("pub fn descriptor() -> WasmSubstituteDescriptor")
        );
    }

    #[crate::ctb_test]
    fn test_transpile_structured_control_flow_tail_calls_and_segments() {
        let wat = r#"(module
            (memory 1 4)
            (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 1024))
            (data (i32.const 64) "hello\00world")
            (func $__ctb_capability_yield (export "__ctb_capability_yield")
                nop
            )
            (func $dag_leaf (param $x i32) (result i32)
                (i32.add (local.get $x) (i32.const 7))
            )
            (func $dag_caller (param $x i32) (result i32)
                (return_call $dag_leaf (i32.add (local.get $x) (i32.const 1)))
            )
            (func $even (param $n i32) (result i32)
                (if (result i32) (i32.eqz (local.get $n))
                    (then (i32.const 1))
                    (else (return_call $odd (i32.sub (local.get $n) (i32.const 1))))
                )
            )
            (func $odd (param $n i32) (result i32)
                (if (result i32) (i32.eqz (local.get $n))
                    (then (i32.const 0))
                    (else (return_call $even (i32.sub (local.get $n) (i32.const 1))))
                )
            )
            (func $self_tail (param $n i32) (param $acc i32) (result i32)
                (if (result i32) (i32.eqz (local.get $n))
                    (then (local.get $acc))
                    (else
                        (return_call $self_tail
                            (i32.sub (local.get $n) (i32.const 1))
                            (i32.add (local.get $acc) (i32.const 2))
                        )
                    )
                )
            )
            (func (export "step") (result i32)
                (local $i i32)
                (call $__ctb_capability_yield)
                (drop (call $dag_caller (i32.const 3)))
                (drop (call $even (i32.const 5)))
                (drop (call $self_tail (i32.const 4) (i32.const 0)))
                (drop (memory.grow (i32.const 1)))
                (loop $l
                    (local.set $i (i32.add (local.get $i) (i32.const 1)))
                    (br_if $l (i32.lt_s (local.get $i) (i32.const 3)))
                )
                (block
                    (br_table 0 0 (i32.const 1))
                    (drop (i32.const 999))
                )
                (i32.const 0)
            )
        )"#;
        let wasm_bytes =
            wat_to_wasm(wat).expect("WAT compilation must succeed");
        let generated = transpile_wasm_to_safe_rust(
            &wasm_bytes,
            &TranspileWasmOptions {
                name: "unit_smoke",
                input_sha256_hex: Some("deadbeef"),
            },
        )
        .expect("Transpiling test WASM must succeed");

        assert_clean_generated_rust(&generated);
        assert!(generated.contains("TailTarget_i32"));
        // DAG `return_call $dag_leaf` (fn_1) calls directly without a TailTarget variant.
        assert!(!generated.contains("TailTarget_i32::Func1("));
        assert!(generated.contains("return SubstituteInstance::fn_1(vm, "));
        assert!(generated.contains("'self_tail: loop"));
        assert!(generated.contains("host.request_capability(vm)"));
        assert!(generated.contains("vm.memory_grow("));
        assert!(generated.contains("input-sha256: deadbeef"));
    }

    #[crate::ctb_test]
    fn test_transpile_raw_binary_indirect_calls_passive_data_and_start() {
        let mut raw_wasm = WASM_HEADER.to_vec();
        let push_sec = |id: u8, payload: &[u8], out: &mut Vec<u8>| {
            out.push(id);
            out.push(u8::try_from(payload.len()).unwrap());
            out.extend_from_slice(payload);
        };
        // Type section: 0=(i32,i32)->i32, 1=()->(), 2=()->i32
        push_sec(
            1,
            &[
                3, 0x60, 2, 0x7F, 0x7F, 1, 0x7F, 0x60, 0, 0, 0x60, 0, 1, 0x7F,
            ],
            &mut raw_wasm,
        );
        // Function section: 3 funcs [type 1, type 0, type 2]
        push_sec(3, &[3, 1, 0, 2], &mut raw_wasm);
        // Table section: 1 funcref table min=2
        push_sec(4, &[1, 0x70, 0, 2], &mut raw_wasm);
        // Memory section: 1 memory min=1
        push_sec(5, &[1, 0, 1], &mut raw_wasm);
        // Export section: "memory" (mem 0), "main" (fn 2)
        push_sec(
            7,
            &[
                2, 6, b'm', b'e', b'm', b'o', b'r', b'y', 2, 0, 4, b'm', b'a',
                b'i', b'n', 0, 2,
            ],
            &mut raw_wasm,
        );
        // Start section: fn 0
        push_sec(8, &[0], &mut raw_wasm);
        // Element section: 1 active segment at offset 0: [fn 1]
        push_sec(9, &[1, 0, 0x41, 0, 0x0B, 1, 1], &mut raw_wasm);
        // DataCount section: 1
        push_sec(12, &[1], &mut raw_wasm);
        // Code section: 3 bodies
        #[rustfmt::skip]
        let bodies: [&[u8]; 3] = [
            // fn 0 (start): nop; end
            &[0, 0x01, 0x0B],
            // fn 1 (p0, p1) -> i32: if (p0 == 0) { p1 } else { return_call_indirect type 0 (p0 - 1, p1 + 1, 0) }
            &[
                0,
                0x20, 0x00, 0x45,
                0x04, 0x7F,
                    0x20, 0x01,
                0x05,
                    0x20, 0x00, 0x41, 0x01, 0x6B,
                    0x20, 0x01, 0x41, 0x01, 0x6A,
                    0x41, 0x00,
                    0x13, 0x00, 0x00,
                0x0B,
                0x0B,
            ],
            // fn 2 () -> i32: memory.init 0 0; data.drop 0; call_indirect(2, 10, 0)
            &[
                0,
                0x41, 0x10, 0x41, 0x00, 0x41, 0x02, 0xFC, 0x08, 0x00, 0x00,
                0xFC, 0x09, 0x00,
                0x41, 0x02, 0x41, 0x0A, 0x41, 0x00, 0x11, 0x00, 0x00,
                0x0B,
            ],
        ];
        let mut code_payload = vec![u8::try_from(bodies.len()).unwrap()];
        for body in bodies {
            code_payload.push(u8::try_from(body.len()).unwrap());
            code_payload.extend_from_slice(body);
        }
        push_sec(10, &code_payload, &mut raw_wasm);
        // Data section: 1 passive segment b"ok"
        push_sec(11, &[1, 1, 2, b'o', b'k'], &mut raw_wasm);

        let generated = transpile_wasm_to_safe_rust(
            &raw_wasm,
            &TranspileWasmOptions {
                name: "raw_smoke",
                input_sha256_hex: None,
            },
        )
        .expect("Transpiling raw binary must succeed");
        assert_clean_generated_rust(&generated);
        assert!(generated.contains("call_indirect_target"));
        assert!(generated.contains("vm.memory_init("));
        assert!(generated.contains("vm.data_drop("));
        assert!(generated.contains("TailTarget_i32"));
        assert!(generated.contains("has_start_func: true"));
    }

    #[crate::ctb_test]
    fn test_transpile_real_dc_1936_and_f1680_from_seed_graph() -> Result<()> {
        let resolver = default_syntax_resolver();
        let sg = resolver
            .seed_graph()
            .context("Default resolver missing seed_graph")?;

        // Dc 1936 ("Dc document execution kernel")
        let kernel_sh = DcShorthand::from_global_id(
            ctb_formats_dcdata::dc::DC_DC_DOCUMENT_EXECUTION_KERNEL.to_u128(),
        );
        let (_, kernel_tokens) =
            sg.resolve_wasm_helper_shorthand(kernel_sh)?
                .context("Dc 1936 missing active WASM decomposition")?;
        let kernel_doc = expand_graph_wasm_shorthands_to_dcmstring(
            kernel_tokens,
            resolver.as_ref(),
        )?;
        let kernel_wasm =
            dcmstring_to_wasm_with_resolver(&kernel_doc, resolver.as_ref())?;
        let kernel_rs = transpile_wasm_to_safe_rust(
            &kernel_wasm,
            &TranspileWasmOptions {
                name: "dc_1936",
                input_sha256_hex: None,
            },
        )?;
        assert_clean_generated_rust(&kernel_rs);
        assert!(
            kernel_rs.contains("entry_func_name: \"main\"")
                || kernel_rs.contains("entry_func_name: \"step\"")
        );

        // Dc f1680 ("StageL 3 Dcs to WASM")
        let stagel_src = DcShorthand::from_global_id(
            ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
        );
        let wasm_dst = DcShorthand::from_global_id(
            ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
        );
        let (_, f1680_tokens) = sg
            .resolve_active_converter_routine(stagel_src, wasm_dst)?
            .context("Dc f1680 missing active WASM converter routine")?;
        let f1680_doc = expand_graph_wasm_shorthands_to_dcmstring(
            f1680_tokens,
            resolver.as_ref(),
        )?;
        let f1680_wasm =
            dcmstring_to_wasm_with_resolver(&f1680_doc, resolver.as_ref())?;
        let f1680_rs = transpile_wasm_to_safe_rust(
            &f1680_wasm,
            &TranspileWasmOptions {
                name: "f1680",
                input_sha256_hex: None,
            },
        )?;
        assert_clean_generated_rust(&f1680_rs);
        assert!(
            f1680_rs.contains("entry_func_name: \"step\"")
                || f1680_rs.contains("entry_func_name: \"main\"")
        );

        Ok(())
    }

}
