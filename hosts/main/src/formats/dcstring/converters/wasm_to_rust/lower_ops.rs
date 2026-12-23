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

//! Ordinary WebAssembly opcodes, linear memory loads/stores, and numeric operator lowering for [`FuncLowerer`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> FuncLowerer<'a> {
    #[allow(
        clippy::too_many_lines,
        reason = "Lowers core WebAssembly ordinary opcodes in a single linear match"
    )]
    pub(super) fn lower_ordinary_op(
        &mut self,
        opcode: u8,
        bytes: &[u8],
        pos: &mut usize,
    ) -> Result<()> {
        match opcode {
            0x00 => {
                self.emit_line("return Err(WasmTrap::Unreachable);");
                self.set_unreachable()?;
            }
            0x01 => {}
            0x0C => {
                let depth = read_uleb_u32(bytes, pos)?;
                let indent = self.current_indent();
                self.emit_branch_to_depth(depth, indent)?;
                self.set_unreachable()?;
            }
            0x0D => {
                let depth = read_uleb_u32(bytes, pos)?;
                let (cond, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                self.flush_all_pure();
                let indent = self.current_indent();
                self.emit_line(&format!("if {cond} != 0 {{"));
                self.emit_branch_to_depth(depth, indent.saturating_add(1))?;
                self.emit_line("}");
            }
            0x0E => {
                let count = read_uleb_u32(bytes, pos)?;
                let mut targets = Vec::with_capacity(usize::try_from(count)?);
                for _ in 0..count {
                    targets.push(read_uleb_u32(bytes, pos)?);
                }
                let default_depth = read_uleb_u32(bytes, pos)?;
                let (idx, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                self.flush_all_pure();
                let base_indent = self.current_indent();
                self.emit_line(&format!("match {idx} {{"));
                for (arm_idx, &depth) in targets.iter().enumerate() {
                    let arm_i32 = i32::try_from(arm_idx)
                        .context("br_table target index exceeds i32::MAX")?;
                    self.emit_line_at(
                        base_indent.saturating_add(1),
                        &format!("{arm_i32}i32 => {{"),
                    );
                    self.emit_branch_to_depth(
                        depth,
                        base_indent.saturating_add(2),
                    )?;
                    self.emit_line_at(base_indent.saturating_add(1), "}");
                }
                self.emit_line_at(base_indent.saturating_add(1), "_ => {");
                self.emit_branch_to_depth(
                    default_depth,
                    base_indent.saturating_add(2),
                )?;
                self.emit_line_at(base_indent.saturating_add(1), "}");
                self.emit_line("}");
                self.set_unreachable()?;
            }
            0x0F => {
                let ret_expr = self.return_expr_from_top()?;
                self.emit_line(&format!("return Ok({ret_expr});"));
                self.set_unreachable()?;
            }
            0x10 => {
                let fn_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let callee_sig = self
                    .module
                    .fn_sigs
                    .get(fn_idx)
                    .with_context(|| format!("call fn_{fn_idx} out of bounds"))?
                    .clone();
                let mut arg_exprs = Vec::with_capacity(callee_sig.params.len());
                for &pt in callee_sig.params.iter().rev() {
                    arg_exprs.push(self.pop_expr(Some(pt))?.0);
                }
                arg_exprs.reverse();
                let expr =
                    format_call_invocation(fn_idx, &arg_exprs, self.module);
                self.emit_call_and_push_results(
                    &expr,
                    &callee_sig.results,
                    false,
                );
            }
            0x11 => {
                let type_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let table_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let expected_sig = self
                    .module
                    .block_types
                    .get(type_idx)
                    .with_context(|| {
                        format!("call_indirect type {type_idx} out of bounds")
                    })?
                    .clone();
                let (elem_expr, _, _, _) =
                    self.pop_expr(Some(RustValTy::I32))?;
                let mut arg_exprs =
                    Vec::with_capacity(expected_sig.params.len());
                for &pt in expected_sig.params.iter().rev() {
                    arg_exprs.push(self.pop_expr(Some(pt))?.0);
                }
                arg_exprs.reverse();

                let temps: Vec<String> = arg_exprs
                    .iter()
                    .map(|expr| {
                        let t = self.alloc_temp();
                        self.emit_line(&format!("let {t} = {expr};"));
                        t
                    })
                    .collect();
                let target_var = self.alloc_temp();
                self.emit_line(&format!(
                    "let {target_var} = vm.call_indirect_target({table_idx}, {elem_expr})?;"
                ));

                self.emit_line("vm.enter_call()?;");
                let res_var = self.alloc_temp();
                let indent = self.current_indent();
                self.emit_line(&format!(
                    "let {res_var} = match {target_var} {{"
                ));
                for (cand_idx, cand_sig) in
                    self.module.fn_sigs.iter().enumerate()
                {
                    if cand_sig.params == expected_sig.params
                        && cand_sig.results == expected_sig.results
                    {
                        let cand_call = format_call_invocation(
                            cand_idx,
                            &temps,
                            self.module,
                        );
                        self.emit_line_at(
                            indent.saturating_add(1),
                            &format!("{cand_idx}u32 => {cand_call},"),
                        );
                    }
                }
                self.emit_line_at(
                    indent.saturating_add(1),
                    "_ => Err(WasmTrap::IndirectCallTypeMismatch),",
                );
                self.emit_line("};");
                self.emit_line("vm.exit_call();");
                match expected_sig.results.as_slice() {
                    [] => {
                        self.emit_line(&format!("{res_var}?;"));
                    }
                    [single] => {
                        self.push_impure(*single, &format!("{res_var}?"));
                    }
                    many => {
                        let out_ts: Vec<String> = (0..many.len())
                            .map(|_| self.alloc_temp())
                            .collect();
                        self.emit_line(&format!(
                            "let ({}) = {res_var}?;",
                            out_ts.join(", ")
                        ));
                        for (t, &ty) in out_ts.iter().zip(many.iter()) {
                            self.push_impure(ty, t);
                        }
                    }
                }
            }
            0x12 => {
                // `return_call $fn_idx`
                let target_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let callee_sig = self
                    .module
                    .fn_sigs
                    .get(target_idx)
                    .with_context(|| {
                        format!("return_call fn_{target_idx} out of bounds")
                    })?
                    .clone();
                let mut arg_exprs = Vec::with_capacity(callee_sig.params.len());
                for &pt in callee_sig.params.iter().rev() {
                    arg_exprs.push(self.pop_expr(Some(pt))?.0);
                }
                arg_exprs.reverse();
                let temps: Vec<String> = arg_exprs
                    .iter()
                    .map(|s| {
                        let t = self.alloc_temp();
                        self.emit_line(&format!("let {t} = {s};"));
                        t
                    })
                    .collect();
                if target_idx == self.fn_idx {
                    for (i, t) in temps.iter().enumerate() {
                        self.emit_line(&format!("l{i} = {t};"));
                    }
                    self.emit_line("continue 'self_tail;");
                } else if Some(target_idx) == self.module.cap_yield_func_idx {
                    self.emit_line("vm.sync_fast_budget();");
                    self.emit_line(
                        "let __cap_res = host.request_capability(vm);",
                    );
                    self.emit_line("vm.rearm_fast_budget();");
                    self.emit_line("__cap_res?;");
                    let done_expr = self.return_expr_from_slots(&[]);
                    self.emit_line(&format!("return Ok({done_expr});"));
                } else {
                    let caller_scc = self.module.scc_id.get(self.fn_idx);
                    let target_scc = self.module.scc_id.get(target_idx);
                    if caller_scc == target_scc {
                        let ret_slug = ret_sig_slug(&callee_sig.results);
                        let arg_str = temps.join(", ");
                        if self.is_cross_tail_step {
                            self.emit_line(&format!(
                                "return Ok(TailStep_{ret_slug}::Tail(TailTarget_{ret_slug}::Func{target_idx}({arg_str})));"
                            ));
                        } else {
                            self.emit_line(&format!(
                                "return SubstituteInstance::tail_dispatch_{ret_slug}(vm, TailStep_{ret_slug}::Tail(TailTarget_{ret_slug}::Func{target_idx}({arg_str})), host);"
                            ));
                        }
                    } else {
                        let call_expr = format_call_invocation(
                            target_idx,
                            &temps,
                            self.module,
                        );
                        if self.is_cross_tail_step {
                            let ret_slug = ret_sig_slug(&callee_sig.results);
                            self.emit_line(&format!(
                                "return {call_expr}.map(TailStep_{ret_slug}::Done);"
                            ));
                        } else {
                            self.emit_line(&format!("return {call_expr};"));
                        }
                    }
                }
                self.set_unreachable()?;
            }
            0x13 => {
                // `return_call_indirect $type_idx $table_idx`
                let type_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let table_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let expected_sig = self
                    .module
                    .block_types
                    .get(type_idx)
                    .with_context(|| {
                        format!(
                            "return_call_indirect type {type_idx} out of bounds"
                        )
                    })?
                    .clone();
                let (elem_expr, _, _, _) =
                    self.pop_expr(Some(RustValTy::I32))?;
                let mut arg_exprs =
                    Vec::with_capacity(expected_sig.params.len());
                for &pt in expected_sig.params.iter().rev() {
                    arg_exprs.push(self.pop_expr(Some(pt))?.0);
                }
                arg_exprs.reverse();
                let temps: Vec<String> = arg_exprs
                    .iter()
                    .map(|s| {
                        let t = self.alloc_temp();
                        self.emit_line(&format!("let {t} = {s};"));
                        t
                    })
                    .collect();
                let target_var = self.alloc_temp();
                self.emit_line(&format!(
                    "let {target_var} = vm.call_indirect_target({table_idx}, {elem_expr})?;"
                ));
                let ret_slug = ret_sig_slug(&expected_sig.results);
                let arg_str = temps.join(", ");
                let indent = self.current_indent();
                if self.is_cross_tail_step {
                    self.emit_line(&format!("return match {target_var} {{"));
                    for (cand_idx, cand_sig) in
                        self.module.fn_sigs.iter().enumerate()
                    {
                        if cand_sig.params == expected_sig.params
                            && cand_sig.results == expected_sig.results
                        {
                            self.emit_line_at(
                                indent.saturating_add(1),
                                &format!(
                                    "{cand_idx}u32 => Ok(TailStep_{ret_slug}::Tail(TailTarget_{ret_slug}::Func{cand_idx}({arg_str}))),"
                                ),
                            );
                        }
                    }
                    self.emit_line_at(
                        indent.saturating_add(1),
                        "_ => Err(WasmTrap::IndirectCallTypeMismatch),",
                    );
                    self.emit_line("};");
                } else {
                    let step_var = self.alloc_temp();
                    self.emit_line(&format!(
                        "let {step_var} = match {target_var} {{"
                    ));
                    for (cand_idx, cand_sig) in
                        self.module.fn_sigs.iter().enumerate()
                    {
                        if cand_sig.params == expected_sig.params
                            && cand_sig.results == expected_sig.results
                        {
                            self.emit_line_at(
                                indent.saturating_add(1),
                                &format!(
                                    "{cand_idx}u32 => TailStep_{ret_slug}::Tail(TailTarget_{ret_slug}::Func{cand_idx}({arg_str})),"
                                ),
                            );
                        }
                    }
                    self.emit_line_at(
                        indent.saturating_add(1),
                        "_ => return Err(WasmTrap::IndirectCallTypeMismatch),",
                    );
                    self.emit_line("};");
                    self.emit_line(&format!(
                        "return SubstituteInstance::tail_dispatch_{ret_slug}(vm, {step_var}, host);"
                    ));
                }
                self.set_unreachable()?;
            }
            0x1A => {
                let _ = self.pop_expr(None)?;
            }
            0x1B => {
                let (cond, _, mut lr, mut sr) =
                    self.pop_expr(Some(RustValTy::I32))?;
                let (v2, t2, lr2, sr2) = self.pop_expr(None)?;
                let (v1, t1, lr1, sr1) = self.pop_expr(Some(t2))?;
                lr.extend(lr2);
                lr.extend(lr1);
                sr.extend(sr2);
                sr.extend(sr1);
                self.push_pure(
                    t1,
                    format!("if {cond} != 0 {{ {v1} }} else {{ {v2} }}"),
                    lr,
                    sr,
                );
            }
            0x1C => {
                let cnt = read_uleb_u32(bytes, pos)?;
                ensure!(cnt == 1, "Typed select must specify exactly 1 type");
                let ty = RustValTy::from_wire_byte(read_byte(bytes, pos)?)?;
                let (cond, _, mut lr, mut sr) =
                    self.pop_expr(Some(RustValTy::I32))?;
                let (v2, _, lr2, sr2) = self.pop_expr(Some(ty))?;
                let (v1, _, lr1, sr1) = self.pop_expr(Some(ty))?;
                lr.extend(lr2);
                lr.extend(lr1);
                sr.extend(sr2);
                sr.extend(sr1);
                self.push_pure(
                    ty,
                    format!("if {cond} != 0 {{ {v1} }} else {{ {v2} }}"),
                    lr,
                    sr,
                );
            }
            0x20 => {
                let idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let ty = *self.locals.get(idx).with_context(|| {
                    format!("local.get {idx} out of bounds")
                })?;
                self.push_pure(
                    ty,
                    format!("l{idx}"),
                    BTreeSet::from([idx]),
                    BTreeSet::new(),
                );
            }
            0x21 => {
                let idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let ty = *self.locals.get(idx).with_context(|| {
                    format!("local.set {idx} out of bounds")
                })?;
                let (val, _, _, _) = self.pop_expr(Some(ty))?;
                self.spill_reading_local(idx);
                self.emit_line(&format!("l{idx} = {val};"));
            }
            0x22 => {
                let idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let ty = *self.locals.get(idx).with_context(|| {
                    format!("local.tee {idx} out of bounds")
                })?;
                let (val, _, _, _) = self.pop_expr(Some(ty))?;
                self.spill_reading_local(idx);
                self.emit_line(&format!("l{idx} = {val};"));
                self.push_pure(
                    ty,
                    format!("l{idx}"),
                    BTreeSet::from([idx]),
                    BTreeSet::new(),
                );
            }
            0x23 => {
                let idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let slot =
                    self.module.global_slots.get(idx).with_context(|| {
                        format!("global.get {idx} out of bounds")
                    })?;
                match slot {
                    GlobalSlot::HeapPtr => {
                        self.push_impure(RustValTy::I32, "vm.heap_ptr");
                    }
                    GlobalSlot::Typed(ty, per_type_slot) => {
                        let expr =
                            format!("vm.get_{}({per_type_slot}usize)?", ty.slug());
                        self.push_impure(*ty, &expr);
                    }
                }
            }
            0x24 => {
                let idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let slot =
                    self.module.global_slots.get(idx).with_context(|| {
                        format!("global.set {idx} out of bounds")
                    })?;
                match slot {
                    GlobalSlot::HeapPtr => {
                        let (val, _, _, _) =
                            self.pop_expr(Some(RustValTy::I32))?;
                        self.emit_line(&format!("vm.heap_ptr = {val};"));
                    }
                    GlobalSlot::Typed(ty, per_type_slot) => {
                        let (val, _, _, _) = self.pop_expr(Some(*ty))?;
                        self.emit_line(&format!(
                            "vm.set_{}({per_type_slot}usize, {val})?;",
                            ty.slug()
                        ));
                    }
                }
            }
            0x25 => {
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let (idx, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                self.push_impure(
                    RustValTy::Ref,
                    &format!("vm.table_get({tbl_idx}, {idx})?"),
                );
            }
            0x26 => {
                let tbl_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                let (val, _, _, _) = self.pop_expr(Some(RustValTy::Ref))?;
                let (idx, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
                self.emit_line(&format!(
                    "vm.table_set({tbl_idx}, {idx}, {val})?;"
                ));
            }
            0x28..=0x35 => self.lower_mem_load(opcode, bytes, pos)?,
            0x36..=0x3E => self.lower_mem_store(opcode, bytes, pos)?,
            0x3F => {
                let mem_idx = usize::try_from(read_uleb_u32(bytes, pos)?)?;
                self.push_impure(
                    RustValTy::I32,
                    &format!("vm.memory_size({mem_idx})?"),
                );
            }
            0x41 => {
                let v = read_sleb_i32(bytes, pos)?;
                self.push_const(RustValTy::I32, rust_i32_literal(v));
            }
            0x42 => {
                let v = read_sleb_i64(bytes, pos)?;
                self.push_const(RustValTy::I64, rust_i64_literal(v));
            }
            0x43 => {
                let end = pos
                    .checked_add(4)
                    .context("Unexpected EOF reading f32.const")?;
                let slice = bytes
                    .get(*pos..end)
                    .context("Unexpected EOF reading f32.const")?;
                *pos = end;
                let arr: [u8; 4] = slice.try_into()?;
                self.push_const(
                    RustValTy::F32,
                    rust_f32_literal(f32::from_le_bytes(arr)),
                );
            }
            0x44 => {
                let end = pos
                    .checked_add(8)
                    .context("Unexpected EOF reading f64.const")?;
                let slice = bytes
                    .get(*pos..end)
                    .context("Unexpected EOF reading f64.const")?;
                *pos = end;
                let arr: [u8; 8] = slice.try_into()?;
                self.push_const(
                    RustValTy::F64,
                    rust_f64_literal(f64::from_le_bytes(arr)),
                );
            }
            0xD0 => {
                let _heap_ty = read_sleb_i64(bytes, pos)?;
                self.push_const(RustValTy::Ref, "None".to_owned());
            }
            0xD1 => {
                let (r, _, lr, sr) = self.pop_expr(Some(RustValTy::Ref))?;
                self.push_pure(
                    RustValTy::I32,
                    format!("i32::from(Option::is_none(&{r}))"),
                    lr,
                    sr,
                );
            }
            0xD2 => {
                let fn_idx = read_uleb_u32(bytes, pos)?;
                self.push_const(RustValTy::Ref, format!("Some({fn_idx}u32)"));
            }
            0x45..=0xC4 => self.lower_numeric_op(opcode)?,
            other => {
                bail!(
                    "Unsupported WASM opcode {other:#04x} in native substitute transpiler"
                );
            }
        }
        Ok(())
    }

    fn lower_mem_load(
        &mut self,
        opcode: u8,
        bytes: &[u8],
        pos: &mut usize,
    ) -> Result<()> {
        let (mem_idx, offset) = read_memarg(bytes, pos)?;
        let (addr, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
        let (helper, dst_ty) = match opcode {
            0x28 => ("i32_load", RustValTy::I32),
            0x29 => ("i64_load", RustValTy::I64),
            0x2A => ("f32_load", RustValTy::F32),
            0x2B => ("f64_load", RustValTy::F64),
            0x2C => ("i32_load8_s", RustValTy::I32),
            0x2D => ("i32_load8_u", RustValTy::I32),
            0x2E => ("i32_load16_s", RustValTy::I32),
            0x2F => ("i32_load16_u", RustValTy::I32),
            0x30 => ("i64_load8_s", RustValTy::I64),
            0x31 => ("i64_load8_u", RustValTy::I64),
            0x32 => ("i64_load16_s", RustValTy::I64),
            0x33 => ("i64_load16_u", RustValTy::I64),
            0x34 => ("i64_load32_s", RustValTy::I64),
            0x35 => ("i64_load32_u", RustValTy::I64),
            other => bail!("Unexpected load opcode {other:#04x}"),
        };
        self.push_impure(
            dst_ty,
            &format!("ops::{helper}(vm, {mem_idx}, {addr}, {offset}u32)?"),
        );
        Ok(())
    }

    fn lower_mem_store(
        &mut self,
        opcode: u8,
        bytes: &[u8],
        pos: &mut usize,
    ) -> Result<()> {
        let (mem_idx, offset) = read_memarg(bytes, pos)?;
        let (helper, val_ty) = match opcode {
            0x36 => ("i32_store", RustValTy::I32),
            0x37 => ("i64_store", RustValTy::I64),
            0x38 => ("f32_store", RustValTy::F32),
            0x39 => ("f64_store", RustValTy::F64),
            0x3A => ("i32_store8", RustValTy::I32),
            0x3B => ("i32_store16", RustValTy::I32),
            0x3C => ("i64_store8", RustValTy::I64),
            0x3D => ("i64_store16", RustValTy::I64),
            0x3E => ("i64_store32", RustValTy::I64),
            other => bail!("Unexpected store opcode {other:#04x}"),
        };
        let (val, _, _, _) = self.pop_expr(Some(val_ty))?;
        let (addr, _, _, _) = self.pop_expr(Some(RustValTy::I32))?;
        self.emit_line(&format!(
            "ops::{helper}(vm, {mem_idx}, {addr}, {offset}u32, {val})?;"
        ));
        Ok(())
    }

    fn lower_numeric_op(&mut self, opcode: u8) -> Result<()> {
        match opcode {
            0x45 => {
                self.unary_op(RustValTy::I32, RustValTy::I32, "i32_eqz", false)
            }
            0x50 => {
                self.unary_op(RustValTy::I64, RustValTy::I32, "i64_eqz", false)
            }

            0x46 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_eq", false)
            }
            0x47 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_ne", false)
            }
            0x48 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_lt_s", false)
            }
            0x49 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_lt_u", false)
            }
            0x4A => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_gt_s", false)
            }
            0x4B => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_gt_u", false)
            }
            0x4C => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_le_s", false)
            }
            0x4D => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_le_u", false)
            }
            0x4E => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_ge_s", false)
            }
            0x4F => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_ge_u", false)
            }

            0x51 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_eq", false)
            }
            0x52 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_ne", false)
            }
            0x53 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_lt_s", false)
            }
            0x54 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_lt_u", false)
            }
            0x55 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_gt_s", false)
            }
            0x56 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_gt_u", false)
            }
            0x57 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_le_s", false)
            }
            0x58 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_le_u", false)
            }
            0x59 => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_ge_s", false)
            }
            0x5A => {
                self.bin_op(RustValTy::I64, RustValTy::I32, "i64_ge_u", false)
            }

            0x5B => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_eq", false)
            }
            0x5C => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_ne", false)
            }
            0x5D => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_lt", false)
            }
            0x5E => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_gt", false)
            }
            0x5F => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_le", false)
            }
            0x60 => {
                self.bin_op(RustValTy::F32, RustValTy::I32, "f32_ge", false)
            }

            0x61 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_eq", false)
            }
            0x62 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_ne", false)
            }
            0x63 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_lt", false)
            }
            0x64 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_gt", false)
            }
            0x65 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_le", false)
            }
            0x66 => {
                self.bin_op(RustValTy::F64, RustValTy::I32, "f64_ge", false)
            }

            0x67 => {
                self.unary_op(RustValTy::I32, RustValTy::I32, "i32_clz", false)
            }
            0x68 => {
                self.unary_op(RustValTy::I32, RustValTy::I32, "i32_ctz", false)
            }
            0x69 => self.unary_op(
                RustValTy::I32,
                RustValTy::I32,
                "i32_popcnt",
                false,
            ),
            0x6A => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_add", false)
            }
            0x6B => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_sub", false)
            }
            0x6C => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_mul", false)
            }
            0x6D => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_div_s", true)
            }
            0x6E => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_div_u", true)
            }
            0x6F => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_rem_s", true)
            }
            0x70 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_rem_u", true)
            }
            0x71 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_and", false)
            }
            0x72 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_or", false)
            }
            0x73 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_xor", false)
            }
            0x74 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_shl", false)
            }
            0x75 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_shr_s", false)
            }
            0x76 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_shr_u", false)
            }
            0x77 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_rotl", false)
            }
            0x78 => {
                self.bin_op(RustValTy::I32, RustValTy::I32, "i32_rotr", false)
            }

            0x79 => {
                self.unary_op(RustValTy::I64, RustValTy::I64, "i64_clz", false)
            }
            0x7A => {
                self.unary_op(RustValTy::I64, RustValTy::I64, "i64_ctz", false)
            }
            0x7B => self.unary_op(
                RustValTy::I64,
                RustValTy::I64,
                "i64_popcnt",
                false,
            ),
            0x7C => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_add", false)
            }
            0x7D => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_sub", false)
            }
            0x7E => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_mul", false)
            }
            0x7F => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_div_s", true)
            }
            0x80 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_div_u", true)
            }
            0x81 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_rem_s", true)
            }
            0x82 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_rem_u", true)
            }
            0x83 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_and", false)
            }
            0x84 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_or", false)
            }
            0x85 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_xor", false)
            }
            0x86 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_shl", false)
            }
            0x87 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_shr_s", false)
            }
            0x88 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_shr_u", false)
            }
            0x89 => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_rotl", false)
            }
            0x8A => {
                self.bin_op(RustValTy::I64, RustValTy::I64, "i64_rotr", false)
            }

            0x8B => {
                self.unary_op(RustValTy::F32, RustValTy::F32, "f32_abs", false)
            }
            0x8C => {
                self.unary_op(RustValTy::F32, RustValTy::F32, "f32_neg", false)
            }
            0x8D => {
                self.unary_op(RustValTy::F32, RustValTy::F32, "f32_ceil", false)
            }
            0x8E => self.unary_op(
                RustValTy::F32,
                RustValTy::F32,
                "f32_floor",
                false,
            ),
            0x8F => self.unary_op(
                RustValTy::F32,
                RustValTy::F32,
                "f32_trunc",
                false,
            ),
            0x90 => self.unary_op(
                RustValTy::F32,
                RustValTy::F32,
                "f32_nearest",
                false,
            ),
            0x91 => {
                self.unary_op(RustValTy::F32, RustValTy::F32, "f32_sqrt", false)
            }
            0x92 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_add", false)
            }
            0x93 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_sub", false)
            }
            0x94 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_mul", false)
            }
            0x95 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_div", false)
            }
            0x96 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_min", false)
            }
            0x97 => {
                self.bin_op(RustValTy::F32, RustValTy::F32, "f32_max", false)
            }
            0x98 => self.bin_op(
                RustValTy::F32,
                RustValTy::F32,
                "f32_copysign",
                false,
            ),

            0x99 => {
                self.unary_op(RustValTy::F64, RustValTy::F64, "f64_abs", false)
            }
            0x9A => {
                self.unary_op(RustValTy::F64, RustValTy::F64, "f64_neg", false)
            }
            0x9B => {
                self.unary_op(RustValTy::F64, RustValTy::F64, "f64_ceil", false)
            }
            0x9C => self.unary_op(
                RustValTy::F64,
                RustValTy::F64,
                "f64_floor",
                false,
            ),
            0x9D => self.unary_op(
                RustValTy::F64,
                RustValTy::F64,
                "f64_trunc",
                false,
            ),
            0x9E => self.unary_op(
                RustValTy::F64,
                RustValTy::F64,
                "f64_nearest",
                false,
            ),
            0x9F => {
                self.unary_op(RustValTy::F64, RustValTy::F64, "f64_sqrt", false)
            }
            0xA0 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_add", false)
            }
            0xA1 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_sub", false)
            }
            0xA2 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_mul", false)
            }
            0xA3 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_div", false)
            }
            0xA4 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_min", false)
            }
            0xA5 => {
                self.bin_op(RustValTy::F64, RustValTy::F64, "f64_max", false)
            }
            0xA6 => self.bin_op(
                RustValTy::F64,
                RustValTy::F64,
                "f64_copysign",
                false,
            ),

            0xA7 => self.unary_op(
                RustValTy::I64,
                RustValTy::I32,
                "i32_wrap_i64",
                false,
            ),
            0xA8 => self.unary_op(
                RustValTy::F32,
                RustValTy::I32,
                "i32_trunc_f32_s",
                true,
            ),
            0xA9 => self.unary_op(
                RustValTy::F32,
                RustValTy::I32,
                "i32_trunc_f32_u",
                true,
            ),
            0xAA => self.unary_op(
                RustValTy::F64,
                RustValTy::I32,
                "i32_trunc_f64_s",
                true,
            ),
            0xAB => self.unary_op(
                RustValTy::F64,
                RustValTy::I32,
                "i32_trunc_f64_u",
                true,
            ),
            0xAC => self.unary_op(
                RustValTy::I32,
                RustValTy::I64,
                "i64_extend_i32_s",
                false,
            ),
            0xAD => self.unary_op(
                RustValTy::I32,
                RustValTy::I64,
                "i64_extend_i32_u",
                false,
            ),
            0xAE => self.unary_op(
                RustValTy::F32,
                RustValTy::I64,
                "i64_trunc_f32_s",
                true,
            ),
            0xAF => self.unary_op(
                RustValTy::F32,
                RustValTy::I64,
                "i64_trunc_f32_u",
                true,
            ),
            0xB0 => self.unary_op(
                RustValTy::F64,
                RustValTy::I64,
                "i64_trunc_f64_s",
                true,
            ),
            0xB1 => self.unary_op(
                RustValTy::F64,
                RustValTy::I64,
                "i64_trunc_f64_u",
                true,
            ),
            0xB2 => self.unary_op(
                RustValTy::I32,
                RustValTy::F32,
                "f32_convert_i32_s",
                false,
            ),
            0xB3 => self.unary_op(
                RustValTy::I32,
                RustValTy::F32,
                "f32_convert_i32_u",
                false,
            ),
            0xB4 => self.unary_op(
                RustValTy::I64,
                RustValTy::F32,
                "f32_convert_i64_s",
                false,
            ),
            0xB5 => self.unary_op(
                RustValTy::I64,
                RustValTy::F32,
                "f32_convert_i64_u",
                false,
            ),
            0xB6 => self.unary_op(
                RustValTy::F64,
                RustValTy::F32,
                "f32_demote_f64",
                false,
            ),
            0xB7 => self.unary_op(
                RustValTy::I32,
                RustValTy::F64,
                "f64_convert_i32_s",
                false,
            ),
            0xB8 => self.unary_op(
                RustValTy::I32,
                RustValTy::F64,
                "f64_convert_i32_u",
                false,
            ),
            0xB9 => self.unary_op(
                RustValTy::I64,
                RustValTy::F64,
                "f64_convert_i64_s",
                false,
            ),
            0xBA => self.unary_op(
                RustValTy::I64,
                RustValTy::F64,
                "f64_convert_i64_u",
                false,
            ),
            0xBB => self.unary_op(
                RustValTy::F32,
                RustValTy::F64,
                "f64_promote_f32",
                false,
            ),
            0xBC => self.unary_op(
                RustValTy::F32,
                RustValTy::I32,
                "i32_reinterpret_f32",
                false,
            ),
            0xBD => self.unary_op(
                RustValTy::F64,
                RustValTy::I64,
                "i64_reinterpret_f64",
                false,
            ),
            0xBE => self.unary_op(
                RustValTy::I32,
                RustValTy::F32,
                "f32_reinterpret_i32",
                false,
            ),
            0xBF => self.unary_op(
                RustValTy::I64,
                RustValTy::F64,
                "f64_reinterpret_i64",
                false,
            ),

            0xC0 => self.unary_op(
                RustValTy::I32,
                RustValTy::I32,
                "i32_extend8_s",
                false,
            ),
            0xC1 => self.unary_op(
                RustValTy::I32,
                RustValTy::I32,
                "i32_extend16_s",
                false,
            ),
            0xC2 => self.unary_op(
                RustValTy::I64,
                RustValTy::I64,
                "i64_extend8_s",
                false,
            ),
            0xC3 => self.unary_op(
                RustValTy::I64,
                RustValTy::I64,
                "i64_extend16_s",
                false,
            ),
            0xC4 => self.unary_op(
                RustValTy::I64,
                RustValTy::I64,
                "i64_extend32_s",
                false,
            ),
            other => bail!("Unsupported numeric opcode {other:#04x}"),
        }
    }

    fn unary_op(
        &mut self,
        src: RustValTy,
        dst: RustValTy,
        helper: &str,
        fallible: bool,
    ) -> Result<()> {
        let (a, _, lr, sr) = self.pop_expr(Some(src))?;
        if fallible {
            self.push_impure(dst, &format!("ops::{helper}({a})?"));
        } else {
            self.push_pure(dst, format!("ops::{helper}({a})"), lr, sr);
        }
        Ok(())
    }

    fn bin_op(
        &mut self,
        op_ty: RustValTy,
        dst: RustValTy,
        helper: &str,
        fallible: bool,
    ) -> Result<()> {
        let (b, _, lrb, srb) = self.pop_expr(Some(op_ty))?;
        let (a, _, mut lra, mut sra) = self.pop_expr(Some(op_ty))?;
        if fallible {
            self.push_impure(dst, &format!("ops::{helper}({a}, {b})?"));
        } else {
            lra.extend(lrb);
            sra.extend(srb);
            self.push_pure(dst, format!("ops::{helper}({a}, {b})"), lra, sra);
        }
        Ok(())
    }

    pub(super) fn finalize_function_source(&self) -> String {
        let mut header = String::new();
        for idx in 0..self.num_params {
            if let Some(ty) = self.locals.get(idx) {
                let _ = writeln!(
                    header,
                    "    let mut l{idx}: {} = p{idx};",
                    ty.rust_ty()
                );
            }
        }
        if !self.use_self_tail_loop {
            for idx in self.num_params..self.locals.len() {
                if let Some(ty) = self.locals.get(idx) {
                    let _ = writeln!(
                        header,
                        "    let mut l{idx}: {} = {};",
                        ty.rust_ty(),
                        ty.zero_expr()
                    );
                }
            }
        }
        for &(depth, ty) in &self.used_slots {
            let ident = slot_ident(depth, ty);
            let _ = writeln!(
                header,
                "    let mut {ident}: {} = {};",
                ty.rust_ty(),
                ty.zero_expr()
            );
        }
        format!("{header}{}", self.body_out)
    }
}
