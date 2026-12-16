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

//! Expression, composite literal/constructor, variable cell, and structured control-flow emitters for [`WorkspaceWasmCompiler`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> WorkspaceWasmCompiler<'a> {
    pub(super) fn emit_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        expr: &Expr,
        in_tail: bool,
    ) -> Result<StageLType> {
        match expr {
            Expr::Bool { value, .. } => {
                fctx.fb.i32_const(i32::from(*value))?;
                Ok(StageLType::B)
            }
            Expr::Int { value, .. } => {
                match value {
                    TypedIntLit::U8(v) => fctx.fb.i32_const(i32::from(*v))?,
                    TypedIntLit::I32(v) => fctx.fb.i32_const(*v)?,
                    TypedIntLit::U32(v) => {
                        fctx.fb
                            .i32_const(i32::from_le_bytes(v.to_le_bytes()))?;
                    }
                    TypedIntLit::I64(v) => fctx.fb.i64_const(*v)?,
                    TypedIntLit::U64(v) => {
                        fctx.fb
                            .i64_const(i64::from_le_bytes(v.to_le_bytes()))?;
                    }
                }
                Ok(value.stage_l_type())
            }
            Expr::Bytes { value, .. } => {
                self.emit_bytes_literal(fctx, value)?;
                Ok(StageLType::List(Box::new(StageLType::U8)))
            }
            Expr::List {
                elem_ty, elements, ..
            } => {
                let canon_elem = self.canon_type(fctx.mod_idx, elem_ty)?;
                self.emit_list_constructor(fctx, &canon_elem, elements)
            }
            Expr::TupleNew { elements, .. } => {
                self.emit_tuple_constructor(fctx, elements)
            }
            Expr::StructNew {
                target,
                fields,
                span,
            } => self.emit_struct_constructor(fctx, target, fields, *span),
            Expr::Field { base, index, .. } => {
                self.emit_field_expr(fctx, base, *index)
            }
            Expr::With {
                base, index, value, ..
            } => self.emit_with_expr(fctx, base, *index, value),
            Expr::BufNew {
                elem_ty, capacity, ..
            } => {
                let cap_ty = self.emit_expr(fctx, capacity, false)?;
                if cap_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let canon_elem = self.canon_type(fctx.mod_idx, elem_ty)?;
                let fn_idx = self.link_seq_or_buf_builtin(
                    DC_STAGEL_BUF_NEW,
                    DC_STAGEL_BUF_TYPE,
                    &canon_elem,
                )?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::Buf(Box::new(canon_elem)))
            }
            Expr::ValueRef { target, span, .. } => {
                self.emit_value_ref(fctx, target, *span)
            }
            Expr::Let { ty, name, init, .. } => {
                self.emit_let_stmt(fctx, ty, name, init.as_deref())
            }
            Expr::Const {
                ty, name, value, ..
            } => self.emit_const_stmt(fctx, ty, name, value),
            Expr::Set { name, value, .. } => {
                self.emit_set_stmt(fctx, name, value)
            }
            Expr::RoutineDecl(_) | Expr::Nop { .. } => Ok(StageLType::Void),
            Expr::AnonRoutine(r) => bail!(
                "Anonymous routine at {} cannot be emitted without call arguments",
                r.span
            ),
            Expr::InlineCall { span, .. } => bail!(
                "Internal WASM codegen error: unlowered inline routine call at {span}"
            ),
            Expr::Call { target, args, span } => {
                self.emit_call_expr(fctx, target, *span, args, in_tail)
            }
            Expr::Block { stmts, .. } => {
                self.emit_block_expr(fctx, stmts, in_tail)
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => {
                self.emit_if_expr(fctx, cond, then_branch, else_branch, in_tail)
            }
            Expr::While { cond, body, .. } => {
                self.emit_while_expr(fctx, cond, body)
            }
            Expr::ForEach {
                elem_ty,
                elem_name,
                list,
                body,
                ..
            } => self.emit_foreach_expr(fctx, elem_ty, elem_name, list, body),
            Expr::Break { .. } => {
                let lbl = fctx
                    .loop_stack
                    .last()
                    .copied()
                    .context("'break' outside enclosing loop")?;
                let rel = fctx
                    .control_depth
                    .checked_sub(lbl.break_depth_after_open)
                    .context("Invalid break label depth")?;
                fctx.fb.br(rel)?;
                Ok(StageLType::Never)
            }
            Expr::Continue { .. } => {
                let lbl = fctx
                    .loop_stack
                    .last()
                    .copied()
                    .context("'continue' outside enclosing loop")?;
                let rel = fctx
                    .control_depth
                    .checked_sub(lbl.cont_depth_after_open)
                    .context("Invalid continue label depth")?;
                fctx.fb.br(rel)?;
                Ok(StageLType::Never)
            }
            Expr::Return { value, .. } => {
                if let Some(val_expr) = value {
                    let vty = self.emit_expr(fctx, val_expr, true)?;
                    if vty == StageLType::Never {
                        return Ok(StageLType::Never);
                    }
                    if let Some(vt) = stagel_wasm_valtype(&fctx.return_type) {
                        let tmp = fctx.fb.alloc_local(vt)?;
                        fctx.fb.local_set(tmp)?;
                        self.emit_routine_shadow_pop(fctx)?;
                        fctx.fb.local_get(tmp)?;
                    } else {
                        self.emit_routine_shadow_pop(fctx)?;
                    }
                } else {
                    self.emit_routine_shadow_pop(fctx)?;
                }
                fctx.fb.return_op()?;
                Ok(StageLType::Never)
            }
            Expr::Fault { .. } => {
                fctx.fb.unreachable()?;
                Ok(StageLType::Never)
            }
            Expr::Unary { op, operand, .. } => {
                self.emit_unary_expr(fctx, *op, operand)
            }
            Expr::Binary {
                op, left, right, ..
            } => self.emit_binary_expr(fctx, *op, left, right),
            Expr::Ternary {
                op,
                first,
                second,
                third,
                ..
            } => self.emit_ternary_expr(fctx, *op, first, second, third),
            Expr::Conv {
                expr: inner,
                target_ty,
                ..
            } => self.emit_conv_expr(fctx, inner, target_ty),
            Expr::Bitcast {
                expr: inner,
                target_ty,
                ..
            } => self.emit_bitcast_expr(fctx, inner, target_ty),
        }
    }

    fn emit_bytes_literal(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        bytes: &[u8],
    ) -> Result<()> {
        let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
        let len_i32 = i32::try_from(bytes.len())
            .context("Byte string literal exceeds i32 length")?;
        let total_alloc = 16i32
            .checked_add(len_i32)
            .context("Byte string literal allocation overflow")?;

        let hdr_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        fctx.fb.i32_const(total_alloc)?;
        fctx.fb.call(alloc_idx)?;
        fctx.fb.local_set(hdr_loc)?;

        // +0 data_ptr = hdr + 16
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(16)?;
        fctx.fb.i32_add()?;
        fctx.fb.i32_store(2, 0)?;

        // +4 len, +8 cap, +12 flags = 1 (frozen)
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(len_i32)?;
        fctx.fb.i32_store(2, 4)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(len_i32)?;
        fctx.fb.i32_store(2, 8)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(1)?;
        fctx.fb.i32_store(2, 12)?;

        let mut pos = 0usize;
        while pos.saturating_add(8) <= bytes.len() {
            let chunk = bytes
                .get(pos..pos.saturating_add(8))
                .context("Invalid 8-byte literal slice")?;
            let mut arr = [0u8; 8];
            arr.copy_from_slice(chunk);
            let val64 = i64::from_le_bytes(arr);
            let mem_off = 16u64.saturating_add(u64::try_from(pos)?);
            fctx.fb.local_get(hdr_loc)?;
            fctx.fb.i64_const(val64)?;
            fctx.fb.i64_store(0, mem_off)?;
            pos = pos.saturating_add(8);
        }
        while let Some(&b) = bytes.get(pos) {
            let mem_off = 16u64.saturating_add(u64::try_from(pos)?);
            fctx.fb.local_get(hdr_loc)?;
            fctx.fb.i32_const(i32::from(b))?;
            fctx.fb.i32_store8(mem_off)?;
            pos = pos.saturating_add(1);
        }

        fctx.fb.local_get(hdr_loc)?;
        Ok(())
    }

    fn emit_list_constructor(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        elem_ty: &StageLType,
        elements: &[Expr],
    ) -> Result<StageLType> {
        let elem_vt = stagel_wasm_valtype(elem_ty).with_context(|| {
            format!("Invalid list element type '{elem_ty}'")
        })?;
        let (stride, align_exp) = elem_storage_info(elem_ty)?;

        let mut elem_locals = Vec::with_capacity(elements.len());
        for el_expr in elements {
            let ety = self.emit_expr(fctx, el_expr, false)?;
            if ety == StageLType::Never {
                return Ok(StageLType::Never);
            }
            let loc = fctx.fb.alloc_local(elem_vt)?;
            fctx.fb.local_set(loc)?;
            elem_locals.push(loc);
        }

        let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
        let count_u32 = u32::try_from(elements.len())
            .context("List constructor element count exceeds u32")?;
        let payload_u32 = count_u32
            .checked_mul(stride)
            .context("List constructor byte size overflow")?;
        let total_i32 = i32::try_from(
            16u32
                .checked_add(payload_u32)
                .context("List constructor allocation overflow")?,
        )
        .context("List constructor allocation exceeds i32")?;
        let count_i32 =
            i32::try_from(count_u32).context("List count exceeds i32")?;

        let hdr_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        fctx.fb.i32_const(total_i32)?;
        fctx.fb.call(alloc_idx)?;
        fctx.fb.local_set(hdr_loc)?;

        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(16)?;
        fctx.fb.i32_add()?;
        fctx.fb.i32_store(2, 0)?;

        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(count_i32)?;
        fctx.fb.i32_store(2, 4)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(count_i32)?;
        fctx.fb.i32_store(2, 8)?;
        fctx.fb.local_get(hdr_loc)?;
        fctx.fb.i32_const(1)?;
        fctx.fb.i32_store(2, 12)?;

        for (idx, &el_loc) in elem_locals.iter().enumerate() {
            let idx_u64 = u64::try_from(idx)?;
            let off =
                16u64.saturating_add(idx_u64.saturating_mul(u64::from(stride)));
            fctx.fb.local_get(hdr_loc)?;
            fctx.fb.local_get(el_loc)?;
            match stride {
                1 => fctx.fb.i32_store8(off)?,
                4 => fctx.fb.i32_store(align_exp, off)?,
                8 => fctx.fb.i64_store(align_exp, off)?,
                _ => bail!("Unsupported element stride {stride}"),
            }
        }

        fctx.fb.local_get(hdr_loc)?;
        Ok(StageLType::List(Box::new(elem_ty.clone())))
    }

    fn emit_tuple_constructor(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        elements: &[Expr],
    ) -> Result<StageLType> {
        let mut elem_locals = Vec::with_capacity(elements.len());
        let mut elem_tys = Vec::with_capacity(elements.len());
        for el_expr in elements {
            let ety = self.emit_expr(fctx, el_expr, false)?;
            if ety == StageLType::Never {
                return Ok(StageLType::Never);
            }
            let canon_ety = self.canon_type(fctx.mod_idx, &ety)?;
            let vt = stagel_wasm_valtype(&canon_ety).with_context(|| {
                format!("Invalid tuple slot type '{canon_ety}'")
            })?;
            let loc = fctx.fb.alloc_local(vt)?;
            fctx.fb.local_set(loc)?;
            elem_locals.push(loc);
            elem_tys.push(canon_ety);
        }
        let tup_ty = StageLType::Tuple(elem_tys);
        if elem_locals.is_empty() {
            fctx.fb.i32_const(0)?;
            return Ok(tup_ty);
        }
        self.emit_store_composite_slots(fctx, &tup_ty, &elem_locals)?;
        Ok(tup_ty)
    }

    fn emit_struct_constructor(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        target: &SymbolTarget,
        fields: &[Expr],
        span: Span,
    ) -> Result<StageLType> {
        let mut field_locals = Vec::with_capacity(fields.len());
        for f_expr in fields {
            let fty = self.emit_expr(fctx, f_expr, false)?;
            if fty == StageLType::Never {
                return Ok(StageLType::Never);
            }
            let vt = stagel_wasm_valtype(&fty).with_context(|| {
                format!("Invalid struct field type '{fty}'")
            })?;
            let loc = fctx.fb.alloc_local(vt)?;
            fctx.fb.local_set(loc)?;
            field_locals.push(loc);
        }
        let struct_ty = {
            let vm = self
                .workspace
                .modules
                .get(fctx.mod_idx)
                .context("Invalid module index")?;
            if let Some(ty) = vm.expr_types.get(&(span.line, span.col)) {
                vm.canonicalize_type(ty)
            } else {
                let raw = match target {
                    SymbolTarget::Ident(name) => {
                        StageLType::Struct(StructTypeRef::Ident(name.clone()))
                    }
                    SymbolTarget::Dc(dc) => {
                        StageLType::Struct(StructTypeRef::Dc(*dc))
                    }
                };
                vm.canonicalize_type(&raw)
            }
        };
        self.emit_store_composite_slots(fctx, &struct_ty, &field_locals)?;
        Ok(struct_ty)
    }

    fn emit_store_composite_slots(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        canon_ty: &StageLType,
        slot_locals: &[u32],
    ) -> Result<()> {
        let (total_bytes, layout) = self.composite_layout(canon_ty)?;
        let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
        let total_i32 =
            i32::try_from(total_bytes).context("Composite size exceeds i32")?;
        let ptr_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        fctx.fb.i32_const(total_i32)?;
        fctx.fb.call(alloc_idx)?;
        fctx.fb.local_set(ptr_loc)?;

        for ((offset, stride, align_exp, _), &val_loc) in
            layout.iter().zip(slot_locals.iter())
        {
            fctx.fb.local_get(ptr_loc)?;
            fctx.fb.local_get(val_loc)?;
            match *stride {
                1 => fctx.fb.i32_store8(u64::from(*offset))?,
                4 => fctx.fb.i32_store(*align_exp, u64::from(*offset))?,
                8 => fctx.fb.i64_store(*align_exp, u64::from(*offset))?,
                other => bail!("Unsupported composite slot stride {other}"),
            }
        }
        fctx.fb.local_get(ptr_loc)?;
        Ok(())
    }

    fn emit_field_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        base: &Expr,
        index: u32,
    ) -> Result<StageLType> {
        let base_ty = self.emit_expr(fctx, base, false)?;
        if base_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let canon_base = self.canon_type(fctx.mod_idx, &base_ty)?;
        let (_, layout) = self.composite_layout(&canon_base)?;
        let idx =
            usize::try_from(index).context("Field index exceeds usize")?;
        let (offset, stride, align_exp, slot_ty) = layout
            .get(idx)
            .cloned()
            .with_context(|| format!("Field index {index} out of bounds"))?;
        match stride {
            1 => fctx.fb.i32_load8_u(u64::from(offset))?,
            4 => fctx.fb.i32_load(align_exp, u64::from(offset))?,
            8 => fctx.fb.i64_load(align_exp, u64::from(offset))?,
            other => bail!("Unsupported composite slot stride {other}"),
        }
        Ok(slot_ty)
    }

    fn emit_with_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        base: &Expr,
        index: u32,
        value: &Expr,
    ) -> Result<StageLType> {
        let base_ty = self.emit_expr(fctx, base, false)?;
        if base_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let base_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        fctx.fb.local_set(base_loc)?;

        let val_ty = self.emit_expr(fctx, value, false)?;
        if val_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let val_vt = stagel_wasm_valtype(&val_ty).with_context(|| {
            format!("Invalid 'with' slot value type '{val_ty}'")
        })?;
        let val_loc = fctx.fb.alloc_local(val_vt)?;
        fctx.fb.local_set(val_loc)?;

        let canon_base = self.canon_type(fctx.mod_idx, &base_ty)?;
        let (total_bytes, layout) = self.composite_layout(&canon_base)?;
        let idx = usize::try_from(index).context("With index exceeds usize")?;
        let (offset, stride, align_exp, _) = layout
            .get(idx)
            .cloned()
            .with_context(|| format!("With index {index} out of bounds"))?;

        let (alloc_idx, _) = self.linker.ensure_alloc_helper()?;
        let total_i32 =
            i32::try_from(total_bytes).context("Composite size exceeds i32")?;
        let new_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        fctx.fb.i32_const(total_i32)?;
        fctx.fb.call(alloc_idx)?;
        fctx.fb.local_set(new_loc)?;

        fctx.fb.local_get(new_loc)?;
        fctx.fb.local_get(base_loc)?;
        fctx.fb.i32_const(total_i32)?;
        fctx.fb.memory_copy()?;

        fctx.fb.local_get(new_loc)?;
        fctx.fb.local_get(val_loc)?;
        match stride {
            1 => fctx.fb.i32_store8(u64::from(offset))?,
            4 => fctx.fb.i32_store(align_exp, u64::from(offset))?,
            8 => fctx.fb.i64_store(align_exp, u64::from(offset))?,
            other => bail!("Unsupported composite slot stride {other}"),
        }

        fctx.fb.local_get(new_loc)?;
        Ok(canon_base)
    }

    fn emit_value_ref(
        &self,
        fctx: &mut FuncEmitCtx<'_>,
        target: &SymbolTarget,
        span: Span,
    ) -> Result<StageLType> {
        match target {
            SymbolTarget::Ident(name) => {
                if let Some(binding) = fctx.lookup_var(name).cloned() {
                    return Self::emit_read_var_binding(fctx, &binding);
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(rv) = vm.resolved_values.get(&(span.line, span.col))
                {
                    let c = if let Some(namespace) = &rv.namespace {
                        let cand_indices =
                            self.ns_to_mods.get(namespace).with_context(
                                || format!("Unknown namespace '{namespace}'"),
                            )?;
                        let vkey = rv.value_key();
                        cand_indices
                            .iter()
                            .filter(|&&idx| idx < fctx.mod_idx)
                            .find_map(|&idx| {
                                self.top_consts_by_key.get(&(idx, vkey.clone()))
                            })
                            .with_context(|| {
                                format!(
                                    "Missing resolved constant '{}/{}' during WASM compilation",
                                    rv.ty, rv.original_name
                                )
                            })?
                    } else {
                        self.top_consts_by_key
                            .get(&(fctx.mod_idx, rv.value_key()))
                            .with_context(|| {
                                format!(
                                    "Missing resolved constant '{}/{}' during WASM compilation",
                                    rv.ty, rv.original_name
                                )
                            })?
                    };
                    fctx.fb.global_get(c.global_idx)?;
                    return Ok(c.ty.clone());
                }
                bail!(
                    "Unknown value reference '{name}' at {span} during WASM compilation"
                )
            }
            SymbolTarget::Dc(dc) => {
                if let Some(c) = self.top_consts_by_dc.get(&(fctx.mod_idx, *dc))
                {
                    fctx.fb.global_get(c.global_idx)?;
                    return Ok(c.ty.clone());
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(ImportedSymbol::Value {
                    namespace,
                    original_name,
                    ty,
                    ..
                }) = vm.dc_imports.get(dc)
                {
                    let cand_indices =
                        self.ns_to_mods.get(namespace).with_context(|| {
                            format!("Unknown namespace '{namespace}'")
                        })?;
                    let vkey = ValueKey {
                        name: original_name.clone(),
                        ty: ty.clone(),
                    };
                    let c = cand_indices
                        .iter()
                        .filter(|&&idx| idx < fctx.mod_idx)
                        .find_map(|&idx| {
                            self.top_consts_by_dc
                                .get(&(idx, *dc))
                                .or_else(|| {
                                    self.top_consts_by_key
                                        .get(&(idx, vkey.clone()))
                                })
                        })
                        .with_context(|| {
                            format!("Missing imported Dc value '{namespace}::{original_name}'")
                        })?;
                    fctx.fb.global_get(c.global_idx)?;
                    return Ok(c.ty.clone());
                }
                bail!(
                    "Unknown Dc value reference '{dc}' during WASM compilation"
                )
            }
        }
    }

    pub(super) fn emit_read_var_binding(
        fctx: &mut FuncEmitCtx<'_>,
        binding: &VarBinding,
    ) -> Result<StageLType> {
        match binding {
            VarBinding::Local { local_idx, ty } => {
                fctx.fb.local_get(*local_idx)?;
                Ok(ty.clone())
            }
            VarBinding::Cell { ptr_local_idx, ty } => {
                fctx.fb.local_get(*ptr_local_idx)?;
                fctx.fb.i32_load(2, 0)?;
                fctx.fb.i32_eqz()?;
                fctx.fb.if_open(None)?;
                fctx.fb.unreachable()?;
                fctx.fb.end_op()?;

                fctx.fb.local_get(*ptr_local_idx)?;
                let vt = stagel_wasm_valtype(ty).context(
                    "Captured variable must have storable value type",
                )?;
                match vt {
                    WasmValType::I32 => fctx.fb.i32_load(2, 8)?,
                    WasmValType::I64 => fctx.fb.i64_load(3, 8)?,
                }
                Ok(ty.clone())
            }
        }
    }

    fn emit_write_cell(
        fctx: &mut FuncEmitCtx<'_>,
        ptr_local_idx: u32,
        ty: &StageLType,
        val_local_idx: u32,
    ) -> Result<()> {
        let vt = stagel_wasm_valtype(ty)
            .context("Captured variable must have storable value type")?;
        fctx.fb.local_get(ptr_local_idx)?;
        fctx.fb.local_get(val_local_idx)?;
        match vt {
            WasmValType::I32 => fctx.fb.i32_store(2, 8)?,
            WasmValType::I64 => fctx.fb.i64_store(3, 8)?,
        }
        fctx.fb.local_get(ptr_local_idx)?;
        fctx.fb.i32_const(1)?;
        fctx.fb.i32_store(2, 0)?;
        Ok(())
    }

    fn emit_let_stmt(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        ty: &StageLType,
        name: &str,
        init: Option<&Expr>,
    ) -> Result<StageLType> {
        let canon_ty = self.canon_type(fctx.mod_idx, ty)?;
        let vt = stagel_wasm_valtype(&canon_ty).with_context(|| {
            format!("Invalid 'let' variable type '{canon_ty}'")
        })?;
        // Check if pre-allocated as a captured `Cell` in the current block scope
        let pre_cell = fctx
            .scopes
            .last()
            .and_then(|s| s.vars.get(name))
            .and_then(|b| match b {
                VarBinding::Cell { ptr_local_idx, .. } => Some(*ptr_local_idx),
                VarBinding::Local { .. } => None,
            });

        if let Some(cell_ptr_loc) = pre_cell {
            if let Some(init_expr) = init {
                let ity = self.emit_expr(fctx, init_expr, false)?;
                if ity == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let tmp = fctx.fb.alloc_local(vt)?;
                fctx.fb.local_set(tmp)?;
                Self::emit_write_cell(fctx, cell_ptr_loc, &canon_ty, tmp)?;
            }
            return Ok(StageLType::Void);
        }

        let loc = fctx.fb.alloc_local(vt)?;
        if let Some(init_expr) = init {
            let ity = self.emit_expr(fctx, init_expr, false)?;
            if ity == StageLType::Never {
                return Ok(StageLType::Never);
            }
            fctx.fb.local_set(loc)?;
        }
        if let Some(top_scope) = fctx.scopes.last_mut() {
            top_scope.vars.insert(
                name.to_owned(),
                VarBinding::Local {
                    local_idx: loc,
                    ty: canon_ty,
                },
            );
        }
        Ok(StageLType::Void)
    }

    fn emit_const_stmt(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        ty: &StageLType,
        name: &str,
        value: &Expr,
    ) -> Result<StageLType> {
        let canon_ty = self.canon_type(fctx.mod_idx, ty)?;
        let vt = stagel_wasm_valtype(&canon_ty)
            .with_context(|| format!("Invalid 'const' type '{canon_ty}'"))?;
        let vty = self.emit_expr(fctx, value, false)?;
        if vty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let loc = fctx.fb.alloc_local(vt)?;
        fctx.fb.local_set(loc)?;
        if let Some(top_scope) = fctx.scopes.last_mut() {
            top_scope.vars.insert(
                name.to_owned(),
                VarBinding::Local {
                    local_idx: loc,
                    ty: canon_ty,
                },
            );
        }
        Ok(StageLType::Void)
    }

    fn emit_set_stmt(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        name: &str,
        value: &Expr,
    ) -> Result<StageLType> {
        let binding = fctx
            .lookup_var(name)
            .cloned()
            .with_context(|| format!("Unknown variable '{name}' in 'set'"))?;
        let vty = self.emit_expr(fctx, value, false)?;
        if vty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        match binding {
            VarBinding::Local { local_idx, .. } => {
                fctx.fb.local_set(local_idx)?;
            }
            VarBinding::Cell { ptr_local_idx, ty } => {
                let vt = stagel_wasm_valtype(&ty).context(
                    "Captured variable must have storable value type",
                )?;
                let tmp = fctx.fb.alloc_local(vt)?;
                fctx.fb.local_set(tmp)?;
                Self::emit_write_cell(fctx, ptr_local_idx, &ty, tmp)?;
            }
        }
        Ok(StageLType::Void)
    }

    fn emit_block_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        stmts: &[BlockItem],
        in_tail: bool,
    ) -> Result<StageLType> {
        let exprs: Vec<&Expr> = stmts
            .iter()
            .filter_map(|it| match it {
                BlockItem::Expr(e) => Some(e),
                BlockItem::Comment(_) => None,
            })
            .collect();

        if exprs.is_empty() {
            return Ok(StageLType::Void);
        }

        let enclosing_caps = fctx.enclosing_routine_captures_map();
        let plan = analyze_block_captures(&exprs, &enclosing_caps);
        let mut set_targets_deep = HashSet::new();
        for stmt in &exprs {
            collect_set_targets_deep(stmt, &mut set_targets_deep);
        }

        let mut scope_layer = ScopeLayer {
            vars: HashMap::new(),
            routines: HashMap::new(),
        };

        // Pre-allocate shadow cells for local `let` bindings in this block that
        // are captured AND (mutated anywhere via `set` OR declared uninitialized).
        for stmt in &exprs {
            if let Expr::Let { name, ty, init, .. } = stmt
                && plan.local_captured_vars.contains_key(name)
                && (plan.mutated_locals.contains(name)
                    || set_targets_deep.contains(name)
                    || init.is_none())
            {
                let canon_ty = self.canon_type(fctx.mod_idx, ty)?;
                let srt = self.shadow_rt.as_ref().context(
                    "Shadow stack required for captured mutable variable",
                )?;
                let ptr_loc = fctx.fb.alloc_local(WasmValType::I32)?;
                fctx.fb.i32_const(SHADOW_CELL_BYTES)?;
                fctx.fb.call(srt.push_func)?;
                fctx.fb.local_set(ptr_loc)?;
                scope_layer.vars.insert(
                    name.clone(),
                    VarBinding::Cell {
                        ptr_local_idx: ptr_loc,
                        ty: canon_ty,
                    },
                );
            }
        }

        // Build visible binding types & modes (including locals declared in this block)
        let mut block_var_modes: HashMap<
            String,
            (StageLType, CapturePassMode),
        > = fctx.visible_capture_modes();
        for stmt in &exprs {
            match stmt {
                Expr::Let { name, ty, .. } | Expr::Const { name, ty, .. } => {
                    let canon_ty = self.canon_type(fctx.mod_idx, ty)?;
                    if let Some(VarBinding::Cell { .. }) =
                        scope_layer.vars.get(name)
                    {
                        block_var_modes.insert(
                            name.clone(),
                            (canon_ty, CapturePassMode::CellPtr),
                        );
                    } else if let Some(vt) = stagel_wasm_valtype(&canon_ty) {
                        block_var_modes.insert(
                            name.clone(),
                            (canon_ty, CapturePassMode::ImmVal(vt)),
                        );
                    }
                }
                _ => {}
            }
        }

        // Reserve function indices and capture specs for all nested routines in this block
        let mut pending_nested: Vec<(&RoutineDecl, NestedRoutineEntry)> =
            Vec::new();
        for nr in &plan.nested_routines {
            let nid = fctx.nested_counter;
            fctx.nested_counter = fctx.nested_counter.saturating_add(1);
            let fn_name = format!(
                "__sl_nested_m{}_r{}_{nid}_{}",
                fctx.mod_idx,
                fctx.routine_uid,
                sanitize_ident(&nr.name)
            );
            let fn_idx = self.linker.reserve_routine(&fn_name)?;

            let mut cap_names: Vec<String> = plan
                .routine_captures
                .get(&nr.name)
                .with_context(|| {
                    format!(
                        "Missing capture analysis entry for nested routine '{}'",
                        nr.name
                    )
                })?
                .iter()
                .cloned()
                .collect();
            cap_names.sort();

            let mut cap_specs = Vec::new();
            for cname in cap_names {
                if let Some((cty, cmode)) = block_var_modes.get(&cname) {
                    cap_specs.push(NestedCaptureSpec {
                        sl_name: cname,
                        ty: cty.clone(),
                        mode: *cmode,
                    });
                }
            }

            let mut canon_params = Vec::with_capacity(nr.params.len());
            for p in &nr.params {
                canon_params.push(self.canon_type(fctx.mod_idx, &p.ty)?);
            }
            let sig = RoutineSig {
                return_type: self.canon_type(fctx.mod_idx, &nr.return_type)?,
                params: canon_params,
                is_pub: false,
                dc_id: nr.dc_id,
                may_fault: false,
            };
            let entry = NestedRoutineEntry {
                func_idx: fn_idx,
                declaring_routine_id: fctx.routine_uid,
                sig,
                captures: cap_specs,
            };
            scope_layer.routines.insert(nr.name.clone(), entry.clone());
            pending_nested.push((*nr, entry));
        }

        fctx.scopes.push(scope_layer);

        // Compile lifted nested routine bodies with inherited scope visibility
        let inherited_snapshot: Vec<ScopeLayer> = fctx
            .scopes
            .iter()
            .map(|s| ScopeLayer {
                vars: HashMap::new(),
                routines: s.routines.clone(),
            })
            .collect();
        for (nr, entry) in pending_nested {
            self.emit_routine_body(
                fctx.mod_idx,
                entry.func_idx,
                nr,
                true,
                &entry.captures,
                &inherited_snapshot,
            )?;
        }

        let last_idx = exprs.len().saturating_sub(1);
        let mut result_ty = StageLType::Void;
        for (idx, stmt) in exprs.iter().enumerate() {
            let is_last = idx == last_idx;
            let sty = self.emit_expr(fctx, stmt, in_tail && is_last)?;
            if sty == StageLType::Never {
                let _ = fctx.scopes.pop();
                return Ok(StageLType::Never);
            }
            if !is_last {
                if stagel_wasm_valtype(&sty).is_some() {
                    fctx.fb.drop_op()?;
                }
            } else {
                result_ty = sty;
            }
        }

        let _ = fctx.scopes.pop();
        Ok(result_ty)
    }

    fn emit_if_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        cond: &Expr,
        then_branch: &Expr,
        else_branch: &Expr,
        in_tail: bool,
    ) -> Result<StageLType> {
        let cty = self.emit_expr(fctx, cond, false)?;
        if cty == StageLType::Never {
            return Ok(StageLType::Never);
        }

        let then_ty_static = self.infer_expr_type(fctx, then_branch)?;
        let else_ty_static = self.infer_expr_type(fctx, else_branch)?;
        let unified_ty = match (&then_ty_static, &else_ty_static) {
            (StageLType::Never, other) => other.clone(),
            (other, StageLType::Never) => other.clone(),
            (a, _) => a.clone(),
        };
        let bt = stagel_wasm_valtype(&unified_ty);

        fctx.fb.if_open(bt)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);

        let t_actual = self.emit_expr(fctx, then_branch, in_tail)?;
        fctx.fb.else_op()?;
        let e_actual = self.emit_expr(fctx, else_branch, in_tail)?;

        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;

        if t_actual == StageLType::Never && e_actual == StageLType::Never {
            fctx.fb.unreachable()?;
            return Ok(StageLType::Never);
        }
        Ok(unified_ty)
    }

    fn emit_while_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        cond: &Expr,
        body: &Expr,
    ) -> Result<StageLType> {
        fctx.fb.block_open(None)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);
        let break_depth = fctx.control_depth;

        fctx.fb.loop_open(None)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);
        let cont_depth = fctx.control_depth;

        let cty = self.emit_expr(fctx, cond, false)?;
        if cty != StageLType::Never {
            fctx.fb.i32_eqz()?;
            let exit_rel = fctx
                .control_depth
                .checked_sub(break_depth)
                .context("Invalid while exit depth")?;
            fctx.fb.br_if(exit_rel)?;

            fctx.loop_stack.push(LoopLabels {
                break_depth_after_open: break_depth,
                cont_depth_after_open: cont_depth,
            });
            let bty = self.emit_expr(fctx, body, false)?;
            let _ = fctx.loop_stack.pop();

            if bty != StageLType::Never {
                let loop_rel = fctx
                    .control_depth
                    .checked_sub(cont_depth)
                    .context("Invalid while repeat depth")?;
                fctx.fb.br(loop_rel)?;
            }
        }

        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;
        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;
        Ok(StageLType::Void)
    }

    fn emit_foreach_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        elem_ty: &StageLType,
        elem_name: &str,
        list: &Expr,
        body: &Expr,
    ) -> Result<StageLType> {
        let lty = self.emit_expr(fctx, list, false)?;
        if lty == StageLType::Never {
            return Ok(StageLType::Never);
        }

        let canon_elem = self.canon_type(fctx.mod_idx, elem_ty)?;
        let elem_vt = stagel_wasm_valtype(&canon_elem).with_context(|| {
            format!("Invalid foreach element type '{canon_elem}'")
        })?;
        let (stride, align_exp) = elem_storage_info(&canon_elem)?;
        let stride_i32 =
            i32::try_from(stride).context("Element stride exceeds i32")?;

        let list_hdr = fctx.fb.alloc_local(WasmValType::I32)?;
        let data_ptr = fctx.fb.alloc_local(WasmValType::I32)?;
        let len_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        let idx_loc = fctx.fb.alloc_local(WasmValType::I32)?;
        let elem_loc = fctx.fb.alloc_local(elem_vt)?;

        fctx.fb.local_set(list_hdr)?;
        fctx.fb.local_get(list_hdr)?;
        fctx.fb.i32_load(2, 0)?;
        fctx.fb.local_set(data_ptr)?;
        fctx.fb.local_get(list_hdr)?;
        fctx.fb.i32_load(2, 4)?;
        fctx.fb.local_set(len_loc)?;
        fctx.fb.i32_const(0)?;
        fctx.fb.local_set(idx_loc)?;

        fctx.fb.block_open(None)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);
        let break_depth = fctx.control_depth;

        fctx.fb.loop_open(None)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);
        let top_depth = fctx.control_depth;

        fctx.fb.local_get(idx_loc)?;
        fctx.fb.local_get(len_loc)?;
        fctx.fb.i32_ge_u()?;
        let exit_rel = fctx
            .control_depth
            .checked_sub(break_depth)
            .context("Invalid foreach exit depth")?;
        fctx.fb.br_if(exit_rel)?;

        // Load `elem` at `data_ptr + idx_loc * stride`
        fctx.fb.local_get(data_ptr)?;
        fctx.fb.local_get(idx_loc)?;
        fctx.fb.i32_const(stride_i32)?;
        fctx.fb.i32_mul()?;
        fctx.fb.i32_add()?;
        match stride {
            1 => fctx.fb.i32_load8_u(0)?,
            4 => fctx.fb.i32_load(align_exp, 0)?,
            8 => fctx.fb.i64_load(align_exp, 0)?,
            _ => bail!("Unsupported foreach element stride {stride}"),
        }
        fctx.fb.local_set(elem_loc)?;

        // Inner block targeted by `continue` so `$idx_loc += 1` always runs
        fctx.fb.block_open(None)?;
        fctx.control_depth = fctx.control_depth.saturating_add(1);
        let cont_depth = fctx.control_depth;

        let mut iter_scope = ScopeLayer {
            vars: HashMap::new(),
            routines: HashMap::new(),
        };
        iter_scope.vars.insert(
            elem_name.to_owned(),
            VarBinding::Local {
                local_idx: elem_loc,
                ty: canon_elem,
            },
        );
        fctx.scopes.push(iter_scope);
        fctx.loop_stack.push(LoopLabels {
            break_depth_after_open: break_depth,
            cont_depth_after_open: cont_depth,
        });
        let _ = self.emit_expr(fctx, body, false)?;
        let _ = fctx.loop_stack.pop();
        let _ = fctx.scopes.pop();

        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;

        fctx.fb.local_get(idx_loc)?;
        fctx.fb.i32_const(1)?;
        fctx.fb.i32_add()?;
        fctx.fb.local_set(idx_loc)?;
        let repeat_rel = fctx
            .control_depth
            .checked_sub(top_depth)
            .context("Invalid foreach repeat depth")?;
        fctx.fb.br(repeat_rel)?;

        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;
        fctx.control_depth = fctx.control_depth.saturating_sub(1);
        fctx.fb.end_op()?;

        Ok(StageLType::Void)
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
    fn test_self_hosted_tuples_structs_captures_and_tail_calls() -> Result<()> {
        let geo_src = r#"ns geo/shapes.

pub struct point: u8 i32 i64.
pub struct tree: point l/tree l/u8.

pub point/origin structNew point: u8:1 i32:0 i64:0 }.

pub v/point/shiftPoint point/p i32/dx i64/dz
    with
        with /p u32:1 add field /p u32:1 } /dx
        u32:2
        add field /p u32:2 } /dz.

pub v/i64/sumTree tree/node
    let i64/total add conv i64: field field /node u32:0 } u32:1 } } field field /node u32:0 } u32:2.
    foreach tree/child: field /node u32:1
        set /total add /total sumTree /child.
    /total.
"#;
        let mut files = vec![DiscoveredStagelFile {
            stage: ImplStage::Stage1,
            disk_path: PathBuf::from("geo/shapes.sl3"),
            repo_rel_path:
                "src/formats/dcdata/data-src/stage_1_impls/geo/shapes.sl3"
                    .to_owned(),
            psr4_rel_path: "geo/shapes.sl3".to_owned(),
            raw_bytes: geo_src.as_bytes().to_vec(),
            source: geo_src.to_owned(),
        }];
        let (geo_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &BTreeSet::new(),
            None,
        )?;
        let shared = SeedGraphIndex::shared()?;
        let mut combined_nodes = shared.nodes().to_vec();
        let sys_start =
            ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START;
        let next_id = combined_nodes
            .iter()
            .map(|n| n.id)
            .max()
            .unwrap_or(sys_start)
            + 1;
        let id_shift = next_id - sys_start;
        for mut n in geo_nodes {
            n.id += id_shift;
            for tok in &mut n.tokens {
                if let DcShorthand::Long(lid) = tok
                    && *lid >= sys_start
                {
                    *lid += id_shift;
                }
            }
            combined_nodes.push(n);
        }
        let idx = SeedGraphIndex::from_nodes(combined_nodes);

        // Subcase A: n-ary tuples (0, 1, 4, 13 slots)
        let tup_only_src = r#"
v/l/u8/step l/u8/input
    let tup: }/u0 tupNew: }.
    if ne /u0 tupNew: } } fault.
    let tup: i64 }/u1 tupNew: i64:99 }.
    if ne field /u1 u32:0 } i64:99 } fault.
    let tup: u8 i64 b l/u8 }/mix tupNew: u8:9 i64:-777 true b"tag" }.
    let tup: u8 i64 b l/u8 }/mix2 with /mix u32:1 i64:424242.
    if ne field /mix2 u32:1 } i64:424242 } fault.
    if eq /mix /mix2 } fault.
    /input.
"#;
        let _ = assert_self_hosted_matches_rust_wasm(
            tup_only_src,
            &idx,
            &ascii_dcmstring("A"),
        )
        .context("subcase A (tuples)")?;

        // Subcase B: captures & mutual tail recursion
        let cap_only_src = r#"
v/u64/mutualOuter u64/n u64/acc
    let u64/sharedStep u64:1.
    const v/u64/nestedStep u64/leftover
        if eq u64/leftover u64:0
            u64/acc.
        else
            set u64/sharedStep u64:1.
            mutualOuter sub u64/leftover u64/sharedStep } add u64/acc u64:1.
    nestedStep u64/n.
v/l/u8/step l/u8/input
    if ne mutualOuter u64:100 u64:0 } u64:100 } fault.
    /input.
"#;
        let _ = assert_self_hosted_matches_rust_wasm(
            cap_only_src,
            &idx,
            &ascii_dcmstring("B"),
        )
        .context("subcase B (captures & mutual tail recursion)")?;

        // Subcase C: local struct + buf/struct + local nested routine + rec / dc/2242 tail recursion
        let loc_struct_src = r#"
struct locPt: u8 i32 i64.
struct bufBox: buf/i32 u32.
v/u64/topSelfTail u64/rem u64/acc
    if eq /rem u64:0
        /acc.
    else
        rec sub /rem u64:1 } add /acc u64:1.
v/l/u8/step l/u8/input
    let bufBox/bb structNew bufBox: bufNew i32: u64:2 } u32:7 }.
    bufPush field /bb u32:0 } i32:-19.
    let buf/locPt/pb bufNew locPt: u64:2.
    bufPush /pb structNew locPt: u8:1 i32:2 i64:3 }.
    let l/locPt/pts bufFreeze /pb.
    if ne get /pts u64:0 } structNew locPt: u8:1 i32:2 i64:3 } } fault.
    let u64/capTicks u64:0.
    const v/u64/localTail u64/rem u64/acc
        if eq /rem u64:0
            /acc.
        else
            set /capTicks add /capTicks u64:1.
            dc/2242 sub /rem u64:1 } add /acc u64:2.
    const u64/inlineTail localTail u64:20000 u64:0.
    if ne /inlineTail u64:40000 } fault.
    if ne /capTicks u64:20000 } fault.
    if ne topSelfTail u64:10000 u64:5 } u64:10005 } fault.
    /input.
"#;
        let _ = assert_self_hosted_matches_rust_wasm(
            loc_struct_src,
            &idx,
            &ascii_dcmstring("C"),
        )
        .context("subcase C (local struct + buf/struct)")?;

        let app_src = r#"
use geo/shapes: point as pt tree origin shiftPoint sumTree }.

struct bufBox: buf/i32 u32.

v/pt/walkTail u32/steps pt/cur
    if eq /steps u32:0
        /cur.
    else
        walkTail sub /steps u32:1 } shiftPoint /cur i32:2 i64:3.

v/u64/mutualOuter u64/n u64/acc
    let u64/sharedStep u64:1.
    const v/u64/nestedStep u64/leftover
        if eq u64/leftover u64:0
            u64/acc.
        else
            set u64/sharedStep u64:1.
            mutualOuter sub u64/leftover u64/sharedStep } add u64/acc u64:1.
    nestedStep u64/n.

v/l/u8/step l/u8/input
    : 0-tuple, 1-tuple, mixed-alignment 4-tuple, and 13-slot wide n-ary tuple
    let tup: }/u0 tupNew: }.
    if ne /u0 tupNew: } } fault.
    let tup: i64 }/u1 tupNew: i64:99 }.
    if ne field /u1 u32:0 } i64:99 } fault.
    let tup: u8 i64 b l/u8 }/mix tupNew: u8:9 i64:-777 true b"tag" }.
    let tup: u8 i64 b l/u8 }/mix2 with /mix u32:1 i64:424242.
    if ne field /mix2 u32:1 } i64:424242 } fault.
    if eq /mix /mix2 } fault.

    let tup: u8 u8 u8 u8 u8 u8 u8 u8 u8 u8 u8 u8 i64 }/wide
        tupNew: u8:1 u8:2 u8:3 u8:4 u8:5 u8:6 u8:7 u8:8 u8:9 u8:10 u8:11 u8:12 i64:1300 }.
    if ne field /wide u32:12 } i64:1300 } fault.

    : Definite initialization across branches + nested mutable capture
    let u32/chosen.
    if eq len /input } u64:0
        set /chosen u32:11.
    else
        set /chosen u32:22.
    if ne /chosen u32:22 } fault.

    : Left-to-right evaluation of 'with' when value expression mutates base variable AND captured cell
    let pt/capPt /origin.
    const v/i32/resetCapAnd50
        set /capPt structNew pt: u8:99 i32:888 i64:999 }.
        i32:50.
    let pt/updated with /capPt u32:1 resetCapAnd50.
    if ne /updated structNew pt: u8:1 i32:50 i64:0 } } fault.
    if ne /capPt structNew pt: u8:99 i32:888 i64:999 } } fault.

    : Private struct with buf/i32 + buf/pt + 20,000-deep return_call tail recursion
    let bufBox/bb structNew bufBox: bufNew i32: u64:2 } u32:7 }.
    bufPush field /bb u32:0 } i32:-19.
    if ne get field /bb u32:0 } u64:0 } i32:-19 } fault.
    let buf/pt/pb bufNew pt: u64:2.
    bufPush /pb /origin.
    bufPush /pb walkTail u32:20000 /origin.
    let l/pt/pts bufFreeze /pb.
    if ne get /pts u64:1 } structNew pt: u8:1 i32:40000 i64:60000 } } fault.

    : 25,000-deep mutual outer/nested return_call tail recursion with captured shadow-stack cell
    if ne mutualOuter u64:25000 u64:0 } u64:25000 } fault.

    : Recursive tree struct + structural equality
    let tree/leafA structNew tree: structNew pt: u8:1 i32:2 i64:3 } l/tree: } b"a" }.
    let tree/leafB structNew tree: structNew pt: u8:1 i32:4 i64:5 } l/tree: } b"b" }.
    let tree/root structNew tree: structNew pt: u8:1 i32:6 i64:7 } l/tree: /leafA /leafB } b"root" }.
    if ne sumTree /root } i64:27 } fault.
    if ne /root with /root u32:2 b"root" } } fault.
    if eq /root with /root u32:2 b"diff" } } fault.

    concat /input b":ALL_OK".
"#;
        let out = assert_self_hosted_matches_rust_wasm(
            app_src,
            &idx,
            &ascii_dcmstring("TUP_STRUCT"),
        )?;
        assert_eq!(out, ascii_dcmstring("TUP_STRUCT:ALL_OK"));
        Ok(())
    }
}
