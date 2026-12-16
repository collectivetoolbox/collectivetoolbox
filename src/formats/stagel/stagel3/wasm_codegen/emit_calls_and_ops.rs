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

//! Callee resolution, operator/equality emission, and Stage 0 builtin linking for [`WorkspaceWasmCompiler`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> WorkspaceWasmCompiler<'a> {
    pub(super) fn resolve_callee(
        &self,
        fctx: &FuncEmitCtx<'_>,
        target: &SymbolTarget,
        span: Span,
    ) -> Result<ResolvedCallee> {
        match target {
            SymbolTarget::Ident(name) => {
                if let Some(nr) = fctx.lookup_nested_routine(name) {
                    return Ok(ResolvedCallee::Nested(nr.clone()));
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(rc) = vm.resolved_calls.get(&(span.line, span.col))
                {
                    let tr = if let Some(namespace) = &rc.namespace {
                        let cand_indices =
                            self.ns_to_mods.get(namespace).with_context(
                                || format!("Unknown namespace '{namespace}'"),
                            )?;
                        let rkey = rc.routine_key();
                        cand_indices
                            .iter()
                            .filter(|&&idx| idx < fctx.mod_idx)
                            .find_map(|&idx| {
                                self.top_routines_by_key
                                    .get(&(idx, rkey.clone()))
                            })
                            .with_context(|| {
                                format!(
                                    "Unknown resolved routine '{}' during WASM compilation",
                                    rc.routine_name
                                )
                            })?
                    } else {
                        self.top_routines_by_key
                            .get(&(fctx.mod_idx, rc.routine_key()))
                            .with_context(|| {
                                format!(
                                    "Unknown resolved routine '{}' during WASM compilation",
                                    rc.routine_name
                                )
                            })?
                    };
                    return Ok(ResolvedCallee::Top(tr.clone()));
                }
                bail!(
                    "Unknown routine '{name}' at {span} during WASM compilation"
                )
            }
            SymbolTarget::Dc(dc) => {
                if let Some(tr) =
                    self.top_routines_by_dc.get(&(fctx.mod_idx, *dc))
                {
                    return Ok(ResolvedCallee::Top(tr.clone()));
                }
                let vm = self
                    .workspace
                    .modules
                    .get(fctx.mod_idx)
                    .context("Invalid module index")?;
                if let Some(rc) = vm.resolved_calls.get(&(span.line, span.col))
                    && rc.namespace.is_none()
                    && let Some(tr) = self
                        .top_routines_by_key
                        .get(&(fctx.mod_idx, rc.routine_key()))
                {
                    return Ok(ResolvedCallee::Top(tr.clone()));
                }
                if let Some(ImportedSymbol::Routine {
                    namespace,
                    original_name,
                    sig,
                }) = vm.dc_imports.get(dc)
                {
                    let cand_indices =
                        self.ns_to_mods.get(namespace).with_context(|| {
                            format!("Unknown namespace '{namespace}'")
                        })?;
                    let rkey = RoutineKey {
                        name: original_name.clone(),
                        params: sig.params.clone(),
                    };
                    let tr = cand_indices
                        .iter()
                        .filter(|&&idx| idx < fctx.mod_idx)
                        .find_map(|&idx| {
                            self.top_routines_by_dc
                                .get(&(idx, *dc))
                                .or_else(|| {
                                    self.top_routines_by_key
                                        .get(&(idx, rkey.clone()))
                                })
                        })
                        .with_context(|| {
                            format!("Unknown imported Dc routine '{namespace}::{original_name}'")
                        })?;
                    return Ok(ResolvedCallee::Top(tr.clone()));
                }
                bail!("Unknown Dc routine '{dc}' during WASM compilation")
            }
        }
    }

    pub(super) fn emit_call_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        target: &SymbolTarget,
        span: Span,
        args: &[Expr],
        in_tail: bool,
    ) -> Result<StageLType> {
        let callee = self.resolve_callee(fctx, target, span)?;
        let callee_ret_ty = callee.sig().return_type.clone();
        let can_return_call = in_tail
            && stagel_wasm_valtype(&fctx.return_type)
                == stagel_wasm_valtype(&callee_ret_ty);

        // Evaluate positional StageL arguments strictly left-to-right into temp locals
        let mut arg_locals = Vec::with_capacity(args.len());
        for arg_expr in args {
            let aty = self.emit_expr(fctx, arg_expr, false)?;
            if aty == StageLType::Never {
                return Ok(StageLType::Never);
            }
            let vt = stagel_wasm_valtype(&aty)
                .context("Routine argument must have a WASM value type")?;
            let loc = fctx.fb.alloc_local(vt)?;
            fctx.fb.local_set(loc)?;
            arg_locals.push(loc);
        }

        match callee {
            ResolvedCallee::Top(top) => {
                if can_return_call {
                    self.emit_routine_shadow_pop(fctx)?;
                    for loc in arg_locals {
                        fctx.fb.local_get(loc)?;
                    }
                    fctx.fb.return_call(top.func_idx)?;
                    return Ok(StageLType::Never);
                }
                for loc in arg_locals {
                    fctx.fb.local_get(loc)?;
                }
                fctx.fb.call(top.func_idx)?;
                if callee_ret_ty == StageLType::Never {
                    fctx.fb.unreachable()?;
                }
                Ok(callee_ret_ty)
            }
            ResolvedCallee::Nested(nested) => {
                let mut cap_locals = Vec::with_capacity(nested.captures.len());
                for cap in &nested.captures {
                    let binding = fctx
                        .lookup_var(&cap.sl_name)
                        .cloned()
                        .with_context(|| {
                            format!(
                                "Missing captured binding '{}' at call to nested routine",
                                cap.sl_name
                            )
                        })?;
                    match (cap.mode, binding) {
                        (
                            CapturePassMode::CellPtr,
                            VarBinding::Cell { ptr_local_idx, .. },
                        ) => {
                            cap_locals.push(ptr_local_idx);
                        }
                        (CapturePassMode::ImmVal(vt), b) => {
                            let _ = Self::emit_read_var_binding(fctx, &b)?;
                            let tmp = fctx.fb.alloc_local(vt)?;
                            fctx.fb.local_set(tmp)?;
                            cap_locals.push(tmp);
                        }
                        _ => bail!(
                            "Capture storage mismatch for '{}'",
                            cap.sl_name
                        ),
                    }
                }

                if can_return_call {
                    let child_of_current =
                        nested.declaring_routine_id == fctx.routine_uid;
                    let mut restore_arg_loc: Option<u32> = None;
                    if let Some(ref srt) = self.shadow_rt {
                        if child_of_current {
                            // Keep current routine's shadow cells live for child;
                            // pass current routine's restore target!
                            let r_loc = if fctx.is_nested {
                                fctx.caller_restore_sp_local
                            } else {
                                fctx.entry_sp_local
                            }
                            .context("Missing restore SP local")?;
                            restore_arg_loc = Some(r_loc);
                        } else {
                            // Sibling/self/ancestor nested routine: pop only
                            // current routine's own cells (`entry_sp_local`),
                            // keeping enclosing frames live!
                            if let Some(entry_loc) = fctx.entry_sp_local {
                                fctx.fb.local_get(entry_loc)?;
                                fctx.fb.global_set(srt.sp_global)?;
                            }
                            let r_loc = fctx
                                .caller_restore_sp_local
                                .or(fctx.entry_sp_local)
                                .context("Missing restore SP local")?;
                            restore_arg_loc = Some(r_loc);
                        }
                    }

                    if let Some(r_loc) = restore_arg_loc {
                        fctx.fb.local_get(r_loc)?;
                    }
                    for c_loc in cap_locals {
                        fctx.fb.local_get(c_loc)?;
                    }
                    for a_loc in arg_locals {
                        fctx.fb.local_get(a_loc)?;
                    }
                    fctx.fb.return_call(nested.func_idx)?;
                    return Ok(StageLType::Never);
                }

                if let Some(ref srt) = self.shadow_rt {
                    fctx.fb.global_get(srt.sp_global)?;
                }
                for c_loc in cap_locals {
                    fctx.fb.local_get(c_loc)?;
                }
                for a_loc in arg_locals {
                    fctx.fb.local_get(a_loc)?;
                }
                fctx.fb.call(nested.func_idx)?;
                if callee_ret_ty == StageLType::Never {
                    fctx.fb.unreachable()?;
                }
                Ok(callee_ret_ty)
            }
        }
    }

    pub(super) fn emit_unary_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        op: UnaryOp,
        operand: &Expr,
    ) -> Result<StageLType> {
        let op_ty = self.emit_expr(fctx, operand, false)?;
        if op_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        match op {
            UnaryOp::Neg => {
                let fn_idx = self.link_scalar_builtin(DC_NEG_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(op_ty)
            }
            UnaryOp::BitNot => {
                let fn_idx = self.link_scalar_builtin(DC_BIT_NOT_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(op_ty)
            }
            UnaryOp::Not => {
                let fn_idx =
                    self.link_scalar_builtin(DC_LOGICAL_NOT_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::B)
            }
            UnaryOp::Clz => {
                let fn_idx = self.link_scalar_builtin(DC_CLZ_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::U32)
            }
            UnaryOp::Ctz => {
                let fn_idx = self.link_scalar_builtin(DC_CTZ_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::U32)
            }
            UnaryOp::Popcnt => {
                let fn_idx = self.link_scalar_builtin(DC_POPCNT_OP, &op_ty)?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::U32)
            }
            UnaryOp::Len => {
                let container_dc = match &op_ty {
                    StageLType::List(_) => DC_STAGEL_LIST_TYPE,
                    StageLType::Buf(_) => DC_STAGEL_BUF_TYPE,
                    other => bail!("Invalid operand type '{other}' for 'len'"),
                };
                let key = format!("__builtin_2543_{}", container_dc.to_u128());
                let fn_idx = self.linker.link_system_builtin(
                    DC_SEQ_LEN_OP.to_u128(),
                    &[container_dc.to_u128(), DC_TYPE_ANY.to_u128()],
                    &key,
                )?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::U64)
            }
            UnaryOp::BufFreeze => {
                let StageLType::Buf(inner) = op_ty else {
                    bail!("Invalid operand type '{op_ty}' for 'bufFreeze'");
                };
                let fn_idx = self.linker.link_system_builtin(
                    DC_STAGEL_BUF_FREEZE.to_u128(),
                    &[DC_STAGEL_BUF_TYPE.to_u128(), DC_TYPE_ANY.to_u128()],
                    "__builtin_2585_buf_freeze",
                )?;
                fctx.fb.call(fn_idx)?;
                Ok(StageLType::List(inner))
            }
            UnaryOp::RequestCapability => {
                let StageLType::List(inner) = &op_ty else {
                    bail!(
                        "Invalid operand type '{op_ty}' for 'requestCapability'"
                    );
                };
                ensure!(
                    **inner == StageLType::U8,
                    "Invalid element type '{inner}' for 'requestCapability'; expected 'l/u8'"
                );
                let u8_dc = FormatId::U8
                    .dc_id()
                    .context("Missing FormatId::U8 Dc ID")?;
                let fn_idx = self.linker.link_system_builtin(
                    DC_REQUEST_HOST_CAPABILITY_OP.to_u128(),
                    &[DC_STAGEL_LIST_TYPE.to_u128(), u8_dc],
                    "__builtin_2616_request_capability",
                )?;
                fctx.fb.call(fn_idx)?;
                Ok(op_ty)
            }
        }
    }

    pub(super) fn emit_binary_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
    ) -> Result<StageLType> {
        let l_ty = self.emit_expr(fctx, left, false)?;
        if l_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }

        // Short-circuiting `and` / `or`
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            fctx.fb.if_open(Some(WasmValType::I32))?;
            fctx.control_depth = fctx.control_depth.saturating_add(1);
            if op == BinaryOp::And {
                let r_ty = self.emit_expr(fctx, right, false)?;
                let _ = r_ty;
                fctx.fb.else_op()?;
                fctx.fb.i32_const(0)?;
            } else {
                fctx.fb.i32_const(1)?;
                fctx.fb.else_op()?;
                let r_ty = self.emit_expr(fctx, right, false)?;
                let _ = r_ty;
            }
            fctx.control_depth = fctx.control_depth.saturating_sub(1);
            fctx.fb.end_op()?;
            return Ok(StageLType::B);
        }

        let l_vt = stagel_wasm_valtype(&l_ty)
            .context("Binary left operand must have WASM value type")?;
        let l_loc = fctx.fb.alloc_local(l_vt)?;
        fctx.fb.local_set(l_loc)?;

        let r_ty = self.emit_expr(fctx, right, false)?;
        if r_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let r_vt = stagel_wasm_valtype(&r_ty)
            .context("Binary right operand must have WASM value type")?;
        let r_loc = fctx.fb.alloc_local(r_vt)?;
        fctx.fb.local_set(r_loc)?;

        fctx.fb.local_get(l_loc)?;
        fctx.fb.local_get(r_loc)?;

        match op {
            BinaryOp::Add => {
                let f = self.link_scalar_builtin(DC_ADD_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Sub => {
                let f = self.link_scalar_builtin(DC_SUB_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Mul => {
                let f = self.link_scalar_builtin(DC_MUL_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Div => {
                let f = self.link_scalar_builtin(DC_DIV_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Rem => {
                let f = self.link_scalar_builtin(DC_REM_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::WrapAdd => {
                let f = self.link_scalar_builtin(DC_WRAP_ADD_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::WrapSub => {
                let f = self.link_scalar_builtin(DC_WRAP_SUB_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::WrapMul => {
                let f = self.link_scalar_builtin(DC_WRAP_MUL_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::BitAnd => {
                let f = self.link_scalar_builtin(DC_BIT_AND_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::BitOr => {
                let f = self.link_scalar_builtin(DC_BIT_OR_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::BitXor => {
                let f = self.link_scalar_builtin(DC_BIT_XOR_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Shl => {
                let f = self.link_scalar_builtin(DC_SHL_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Shr => {
                let f = self.link_scalar_builtin(DC_SHR_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Rotl => {
                let f = self.link_scalar_builtin(DC_ROTL_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::Rotr => {
                let f = self.link_scalar_builtin(DC_ROTR_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::And | BinaryOp::Or => {
                bail!("Internal error: short-circuit ops handled above")
            }
            BinaryOp::Eq => {
                self.emit_eq_op(fctx, &l_ty, false)?;
                Ok(StageLType::B)
            }
            BinaryOp::Ne => {
                self.emit_eq_op(fctx, &l_ty, true)?;
                Ok(StageLType::B)
            }
            BinaryOp::Lt => {
                let f = self.link_scalar_builtin(DC_LT_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(StageLType::B)
            }
            BinaryOp::Le => {
                let f = self.link_scalar_builtin(DC_LE_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(StageLType::B)
            }
            BinaryOp::Gt => {
                let f = self.link_scalar_builtin(DC_GT_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(StageLType::B)
            }
            BinaryOp::Ge => {
                let f = self.link_scalar_builtin(DC_GE_OP, &l_ty)?;
                fctx.fb.call(f)?;
                Ok(StageLType::B)
            }
            BinaryOp::Get => match &l_ty {
                StageLType::List(inner) => {
                    let f = self.link_seq_or_buf_builtin(
                        DC_SEQ_GET_OP,
                        DC_STAGEL_LIST_TYPE,
                        inner,
                    )?;
                    fctx.fb.call(f)?;
                    Ok((**inner).clone())
                }
                StageLType::Buf(inner) => {
                    let f = self.link_seq_or_buf_builtin(
                        DC_SEQ_GET_OP,
                        DC_STAGEL_BUF_TYPE,
                        inner,
                    )?;
                    fctx.fb.call(f)?;
                    Ok((**inner).clone())
                }
                other => bail!("Invalid sequence type '{other}' for 'get'"),
            },
            BinaryOp::Concat => {
                let StageLType::List(ref inner) = l_ty else {
                    bail!("Invalid operand '{l_ty}' for 'concat'");
                };
                let f = self.link_seq_or_buf_builtin(
                    DC_SEQ_CONCAT_OP,
                    DC_STAGEL_LIST_TYPE,
                    inner,
                )?;
                fctx.fb.call(f)?;
                Ok(l_ty)
            }
            BinaryOp::BufFill => {
                let f = self.link_seq_or_buf_builtin(
                    DC_STAGEL_BUF_FILL,
                    DC_STAGEL_BUF_TYPE,
                    &l_ty,
                )?;
                fctx.fb.call(f)?;
                Ok(StageLType::Buf(Box::new(l_ty)))
            }
            BinaryOp::BufPush => {
                let StageLType::Buf(ref inner) = l_ty else {
                    bail!("Invalid operand '{l_ty}' for 'bufPush'");
                };
                let f = self.link_seq_or_buf_builtin(
                    DC_STAGEL_BUF_PUSH,
                    DC_STAGEL_BUF_TYPE,
                    inner,
                )?;
                fctx.fb.call(f)?;
                Ok(StageLType::Void)
            }
            BinaryOp::BufExtend => {
                let StageLType::Buf(ref inner) = l_ty else {
                    bail!("Invalid operand '{l_ty}' for 'bufExtend'");
                };
                let f = self.link_seq_or_buf_builtin(
                    DC_STAGEL_BUF_EXTEND,
                    DC_STAGEL_BUF_TYPE,
                    inner,
                )?;
                fctx.fb.call(f)?;
                Ok(StageLType::Void)
            }
        }
    }

    pub(super) fn emit_ternary_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        op: TernaryOp,
        first: &Expr,
        second: &Expr,
        third: &Expr,
    ) -> Result<StageLType> {
        let t1 = self.emit_expr(fctx, first, false)?;
        if t1 == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let vt1 = stagel_wasm_valtype(&t1)
            .context("Ternary arg 1 must have WASM value type")?;
        let l1 = fctx.fb.alloc_local(vt1)?;
        fctx.fb.local_set(l1)?;

        let t2 = self.emit_expr(fctx, second, false)?;
        if t2 == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let vt2 = stagel_wasm_valtype(&t2)
            .context("Ternary arg 2 must have WASM value type")?;
        let l2 = fctx.fb.alloc_local(vt2)?;
        fctx.fb.local_set(l2)?;

        let t3 = self.emit_expr(fctx, third, false)?;
        if t3 == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let vt3 = stagel_wasm_valtype(&t3)
            .context("Ternary arg 3 must have WASM value type")?;
        let l3 = fctx.fb.alloc_local(vt3)?;
        fctx.fb.local_set(l3)?;

        fctx.fb.local_get(l1)?;
        fctx.fb.local_get(l2)?;
        fctx.fb.local_get(l3)?;

        match op {
            TernaryOp::Slice => {
                let StageLType::List(ref inner) = t1 else {
                    bail!("Invalid sequence operand '{t1}' for 'slice'");
                };
                let f = self.link_seq_or_buf_builtin(
                    DC_SEQ_SLICE_OP,
                    DC_STAGEL_LIST_TYPE,
                    inner,
                )?;
                fctx.fb.call(f)?;
                Ok(t1)
            }
            TernaryOp::BufSet => {
                let StageLType::Buf(ref inner) = t1 else {
                    bail!("Invalid buffer operand '{t1}' for 'bufSet'");
                };
                let f = self.link_seq_or_buf_builtin(
                    DC_STAGEL_BUF_SET,
                    DC_STAGEL_BUF_TYPE,
                    inner,
                )?;
                fctx.fb.call(f)?;
                Ok(StageLType::Void)
            }
        }
    }

    pub(super) fn emit_conv_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        inner: &Expr,
        target_ty: &StageLType,
    ) -> Result<StageLType> {
        let src_ty = self.emit_expr(fctx, inner, false)?;
        if src_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let canon_target = self.canon_type(fctx.mod_idx, target_ty)?;
        let src_gid = scalar_format_gid(&src_ty)?;
        let dst_gid = scalar_format_gid(&canon_target)?;
        let key = format!(
            "__builtin_2541_{}_{}",
            type_slug(&src_ty),
            type_slug(&canon_target)
        );
        let fn_idx = self.linker.link_system_builtin(
            DC_CONVERT_OP.to_u128(),
            &[DC_TYPE_CONVERSION.to_u128(), src_gid, dst_gid],
            &key,
        )?;
        fctx.fb.call(fn_idx)?;
        Ok(canon_target)
    }

    pub(super) fn emit_bitcast_expr(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        inner: &Expr,
        target_ty: &StageLType,
    ) -> Result<StageLType> {
        let src_ty = self.emit_expr(fctx, inner, false)?;
        if src_ty == StageLType::Never {
            return Ok(StageLType::Never);
        }
        let canon_target = self.canon_type(fctx.mod_idx, target_ty)?;
        let src_gid = scalar_format_gid(&src_ty)?;
        let dst_gid = scalar_format_gid(&canon_target)?;
        let key = format!(
            "__builtin_2542_{}_{}",
            type_slug(&src_ty),
            type_slug(&canon_target)
        );
        let fn_idx = self.linker.link_system_builtin(
            DC_BITCAST_OP.to_u128(),
            &[DC_TYPE_TRANSMUTATION.to_u128(), src_gid, dst_gid],
            &key,
        )?;
        fctx.fb.call(fn_idx)?;
        Ok(canon_target)
    }

    pub(super) fn emit_eq_op(
        &mut self,
        fctx: &mut FuncEmitCtx<'_>,
        ty: &StageLType,
        negate: bool,
    ) -> Result<()> {
        let canon_ty = self.canon_type(fctx.mod_idx, ty)?;
        match &canon_ty {
            StageLType::B
            | StageLType::U8
            | StageLType::I32
            | StageLType::U32
            | StageLType::I64
            | StageLType::U64 => {
                let dc = if negate { DC_NE_OP } else { DC_EQ_OP };
                let f = self.link_scalar_builtin(dc, &canon_ty)?;
                fctx.fb.call(f)?;
                Ok(())
            }
            StageLType::List(inner)
                if matches!(
                    inner.as_ref(),
                    StageLType::B
                        | StageLType::U8
                        | StageLType::I32
                        | StageLType::U32
                        | StageLType::I64
                        | StageLType::U64
                ) =>
            {
                let dc = if negate { DC_NE_OP } else { DC_EQ_OP };
                let elem_gid = scalar_format_gid(inner)?;
                let key = format!(
                    "__builtin_{}_l_{}",
                    dc.to_u128(),
                    type_slug(inner)
                );
                let f = self.linker.link_system_builtin(
                    dc.to_u128(),
                    &[DC_STAGEL_LIST_TYPE.to_u128(), elem_gid],
                    &key,
                )?;
                fctx.fb.call(f)?;
                Ok(())
            }
            StageLType::Tuple(elems) if elems.is_empty() => {
                fctx.fb.drop_op()?;
                fctx.fb.drop_op()?;
                fctx.fb.i32_const(i32::from(!negate))?;
                Ok(())
            }
            StageLType::List(_)
            | StageLType::Tuple(_)
            | StageLType::Struct(_) => {
                let eq_fn = self.ensure_structural_eq_helper(&canon_ty)?;
                fctx.fb.call(eq_fn)?;
                if negate {
                    fctx.fb.i32_eqz()?;
                }
                Ok(())
            }
            other => bail!("Equality is not supported on '{other}'"),
        }
    }

    fn emit_inline_value_eq(
        &mut self,
        fb: &mut WasmFuncBuilder,
        canon_ty: &StageLType,
    ) -> Result<()> {
        match canon_ty {
            StageLType::B
            | StageLType::U8
            | StageLType::I32
            | StageLType::U32
            | StageLType::I64
            | StageLType::U64 => {
                let f = self.link_scalar_builtin(DC_EQ_OP, canon_ty)?;
                fb.call(f)?;
                Ok(())
            }
            StageLType::List(inner)
                if matches!(
                    inner.as_ref(),
                    StageLType::B
                        | StageLType::U8
                        | StageLType::I32
                        | StageLType::U32
                        | StageLType::I64
                        | StageLType::U64
                ) =>
            {
                let elem_gid = scalar_format_gid(inner)?;
                let key = format!(
                    "__builtin_{}_l_{}",
                    DC_EQ_OP.to_u128(),
                    type_slug(inner)
                );
                let f = self.linker.link_system_builtin(
                    DC_EQ_OP.to_u128(),
                    &[DC_STAGEL_LIST_TYPE.to_u128(), elem_gid],
                    &key,
                )?;
                fb.call(f)?;
                Ok(())
            }
            StageLType::Tuple(elems) if elems.is_empty() => {
                fb.drop_op()?;
                fb.drop_op()?;
                fb.i32_const(1)?;
                Ok(())
            }
            StageLType::List(_)
            | StageLType::Tuple(_)
            | StageLType::Struct(_) => {
                let f = self.ensure_structural_eq_helper(canon_ty)?;
                fb.call(f)?;
                Ok(())
            }
            other => bail!("Equality is not supported on '{other}'"),
        }
    }

    fn ensure_structural_eq_helper(
        &mut self,
        canon_ty: &StageLType,
    ) -> Result<u32> {
        if let Some(&existing) = self.structural_eq_helpers.get(canon_ty) {
            return Ok(existing);
        }

        let helper_name = format!("__sl_eq_{}", type_slug(canon_ty));
        let fn_idx = self.linker.reserve_routine(&helper_name)?;
        self.structural_eq_helpers.insert(canon_ty.clone(), fn_idx);

        let mut fb = WasmFuncBuilder::new(
            vec![
                (String::from("a"), WasmValType::I32),
                (String::from("b"), WasmValType::I32),
            ],
            Some(WasmValType::I32),
        );
        let a_loc = 0u32;
        let b_loc = 1u32;

        // Fast path: identical linear-memory pointer (`a == b`)
        fb.local_get(a_loc)?;
        fb.local_get(b_loc)?;
        fb.i32_eq()?;
        fb.if_open(None)?;
        fb.i32_const(1)?;
        fb.return_op()?;
        fb.end_op()?;

        match canon_ty {
            StageLType::List(inner_ty) => {
                let (stride, align_exp) = elem_storage_info(inner_ty)?;
                let stride_i32 = i32::try_from(stride)
                    .context("Element stride exceeds i32")?;
                let len_loc = fb.alloc_local(WasmValType::I32)?;
                let pa_loc = fb.alloc_local(WasmValType::I32)?;
                let pb_loc = fb.alloc_local(WasmValType::I32)?;
                let i_loc = fb.alloc_local(WasmValType::I32)?;

                fb.local_get(a_loc)?;
                fb.i32_load(2, 4)?;
                fb.local_tee(len_loc)?;
                fb.local_get(b_loc)?;
                fb.i32_load(2, 4)?;
                fb.i32_eq()?;
                fb.i32_eqz()?;
                fb.if_open(None)?;
                fb.i32_const(0)?;
                fb.return_op()?;
                fb.end_op()?;

                fb.local_get(a_loc)?;
                fb.i32_load(2, 0)?;
                fb.local_set(pa_loc)?;
                fb.local_get(b_loc)?;
                fb.i32_load(2, 0)?;
                fb.local_set(pb_loc)?;
                fb.i32_const(0)?;
                fb.local_set(i_loc)?;

                fb.block_open(None)?;
                fb.loop_open(None)?;
                fb.local_get(i_loc)?;
                fb.local_get(len_loc)?;
                fb.i32_ge_u()?;
                fb.br_if(1)?;

                fb.local_get(pa_loc)?;
                fb.local_get(i_loc)?;
                fb.i32_const(stride_i32)?;
                fb.i32_mul()?;
                fb.i32_add()?;
                match stride {
                    1 => fb.i32_load8_u(0)?,
                    4 => fb.i32_load(align_exp, 0)?,
                    8 => fb.i64_load(align_exp, 0)?,
                    other => bail!("Unsupported list eq stride {other}"),
                }

                fb.local_get(pb_loc)?;
                fb.local_get(i_loc)?;
                fb.i32_const(stride_i32)?;
                fb.i32_mul()?;
                fb.i32_add()?;
                match stride {
                    1 => fb.i32_load8_u(0)?,
                    4 => fb.i32_load(align_exp, 0)?,
                    8 => fb.i64_load(align_exp, 0)?,
                    other => bail!("Unsupported list eq stride {other}"),
                }

                self.emit_inline_value_eq(&mut fb, inner_ty)?;
                fb.i32_eqz()?;
                fb.if_open(None)?;
                fb.i32_const(0)?;
                fb.return_op()?;
                fb.end_op()?;

                fb.local_get(i_loc)?;
                fb.i32_const(1)?;
                fb.i32_add()?;
                fb.local_set(i_loc)?;
                fb.br(0)?;
                fb.end_op()?;
                fb.end_op()?;
            }
            StageLType::Tuple(_) | StageLType::Struct(_) => {
                let (_, layout) = self.composite_layout(canon_ty)?;
                for (offset, stride, align_exp, slot_ty) in layout {
                    fb.local_get(a_loc)?;
                    match stride {
                        1 => fb.i32_load8_u(u64::from(offset))?,
                        4 => fb.i32_load(align_exp, u64::from(offset))?,
                        8 => fb.i64_load(align_exp, u64::from(offset))?,
                        other => {
                            bail!("Unsupported composite eq stride {other}")
                        }
                    }
                    fb.local_get(b_loc)?;
                    match stride {
                        1 => fb.i32_load8_u(u64::from(offset))?,
                        4 => fb.i32_load(align_exp, u64::from(offset))?,
                        8 => fb.i64_load(align_exp, u64::from(offset))?,
                        other => {
                            bail!("Unsupported composite eq stride {other}")
                        }
                    }
                    self.emit_inline_value_eq(&mut fb, &slot_ty)?;
                    fb.i32_eqz()?;
                    fb.if_open(None)?;
                    fb.i32_const(0)?;
                    fb.return_op()?;
                    fb.end_op()?;
                }
            }
            other => bail!("Unsupported structural eq helper type '{other}'"),
        }

        fb.i32_const(1)?;
        let toks = fb.into_routine_shorthands()?;
        self.linker.define_routine(fn_idx, toks)?;
        Ok(fn_idx)
    }

    fn link_scalar_builtin(
        &mut self,
        op_dc: DcChar,
        ty: &StageLType,
    ) -> Result<u32> {
        let gid = scalar_format_gid(ty)?;
        let key = format!("__builtin_{}_{}", op_dc.to_u128(), type_slug(ty));
        self.linker
            .link_system_builtin(op_dc.to_u128(), &[gid], &key)
    }

    pub(super) fn link_seq_or_buf_builtin(
        &mut self,
        op_dc: DcChar,
        container_dc: DcChar,
        elem_ty: &StageLType,
    ) -> Result<u32> {
        let mut ctx = vec![container_dc.to_u128()];
        let elem_tag = match elem_ty {
            StageLType::B
            | StageLType::U8
            | StageLType::I32
            | StageLType::U32
            | StageLType::I64
            | StageLType::U64 => {
                ctx.push(scalar_format_gid(elem_ty)?);
                type_slug(elem_ty)
            }
            StageLType::List(_)
            | StageLType::Tuple(_)
            | StageLType::Struct(_)
            | StageLType::Buf(_) => {
                ctx.push(DC_STAGEL_LIST_TYPE.to_u128());
                ctx.push(DC_TYPE_ANY.to_u128());
                String::from("list_ptr")
            }
            other => bail!("Invalid sequence element type '{other}'"),
        };
        let key = format!(
            "__builtin_{}_{}_{elem_tag}",
            op_dc.to_u128(),
            container_dc.to_u128()
        );
        self.linker.link_system_builtin(op_dc.to_u128(), &ctx, &key)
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
    fn test_self_hosted_scalars_arithmetic_bits_conversions_and_runtime_traps()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let src = r#"
v/l/u8/step l/u8/mode
    if eq /mode b"TRAP_ADD_U8"
        let u8/x add u8:200 u8:56.
        return b"bad".
    if eq /mode b"TRAP_REM_MIN"
        let i32/x rem i32:-2147483648 i32:-1.
        return b"bad".
    if eq /mode b"TRAP_SHL_WIDE"
        let u8/x shl u8:1 u32:8.
        return b"bad".
    if eq /mode b"TRAP_CONV_NEG"
        let u8/x conv u8: i32:-1.
        return b"bad".
    if eq /mode b"TRAP_BUF_FROZEN"
        let buf/u8/bf bufFill u8:1 u64:2.
        let l/u8/fr bufFreeze /bf.
        bufPush /bf u8:9.
        return /fr.

    if ne add u8:200 u8:55 } u8:255 } fault.
    if ne sub u8:10 u8:3 } u8:7 } fault.
    if ne mul u8:15 u8:17 } u8:255 } fault.
    if ne add mul i32:7 i32:-3 } sub i32:7 i32:-3 } } i32:-11 } fault.
    if ne rem i32:-17 i32:5 } i32:-2 } fault.
    if ne neg i32:42 } i32:-42 } fault.
    if ne add rem i64:-19 i64:5 } neg i64:5 } } i64:-9 } fault.
    if ne div mul u64:9 u64:10 } u64:3 } u64:30 } fault.
    if ne bitXor wrapAdd u8:250 u8:10 } bitNot wrapMul u8:250 wrapSub u8:250 u8:10 } } } } u8:155 } fault.
    if ne bitXor shl u8:171 u32:2 } bitOr shr u8:171 u32:2 } bitXor rotl u8:171 u32:11 } rotr u8:171 u32:11 } } } } u8:134 } fault.
    if ne shr i32:-16 u32:2 } i32:-4 } fault.
    if ne add mul clz u8:24 } u32:100 } add mul ctz u8:24 } u32:10 } popcnt u8:24 } } } u32:332 } fault.
    if ne add clz u64:1 } add ctz u64:1 } popcnt u64:1 } } } u32:64 } fault.
    if ne conv i32: u64:2147483647 } i32:2147483647 } fault.
    if ne bitcast u32: i32:-1 } u32:4294967295 } fault.
    if ne bitcast i64: u64:18446744073709551615 } i64:-1 } fault.
    : Short-circuit boolean ops must not divide by zero
    let i32/zero i32:0.
    if not or eq /zero i32:0 } gt div i32:100 /zero } i32:1 } } } fault.
    if and ne /zero i32:0 } eq div i32:100 /zero } i32:1 } } fault.
    b"SCALARS_OK".
"#;
        let ok_out = assert_self_hosted_matches_rust_wasm(
            src,
            sg,
            &ascii_dcmstring("RUN"),
        )?;
        assert_eq!(ok_out, ascii_dcmstring("SCALARS_OK"));

        for trap_mode in [
            "TRAP_ADD_U8",
            "TRAP_REM_MIN",
            "TRAP_SHL_WIDE",
            "TRAP_CONV_NEG",
            "TRAP_BUF_FROZEN",
        ] {
            assert_self_hosted_runtime_traps(
                src,
                sg,
                &ascii_dcmstring(trap_mode),
            )?;
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_self_hosted_stdlib_linking_overloads_top_consts_and_dc_calls()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let src = r#"
use std/assert: assertStageLInternal }.
use std/bytes: explode implode }.
use std/u128: u128Val u128New }.
use std/math: u8Min u8Max i32Min i32Max u32Min u32Max i64Min i64Max u64Min u64Max u128Max modStageLInternal canAdd canSub canMul canDiv canNeg wrapNeg add rotl clz }.

: Out-of-order intra-module top-level constants
const i32/derivedConst add /baseConst i32:22.
const i32/baseConst i32:20.

v/l/u8/step l/u8/input
    assertStageLInternal eq /derivedConst i32:42.
    assertStageLInternal eq implode b"|" explode b"" b"abc" } } b"a|b|c".
    assertStageLInternal eq modStageLInternal i32:-7 i32:3 } i32:2.
    assertStageLInternal eq dc/l8589978243 /i32Min i32:-1 } i32:0.
    assertStageLInternal eq dc/l8589978243 i32:-1 /i32Min } /i32Max.
    assertStageLInternal and not canAdd /i32Max i32:1 } } not canSub /i32Min i32:1.
    assertStageLInternal and not canMul /i32Min i32:-1 } } not canDiv /i32Min i32:-1.
    assertStageLInternal and not canNeg /i32Min } } eq wrapNeg /i32Min } /i32Min.
    assertStageLInternal eq modStageLInternal /i64Min i64:-1 } i64:0.
    assertStageLInternal and eq /u8Min u8:0 } eq modStageLInternal /u8Max u8:10 } u8:5.
    assertStageLInternal and eq /u32Min u32:0 } eq modStageLInternal /u32Max u32:10 } u32:5.
    assertStageLInternal and eq /u64Min u64:0 } eq modStageLInternal /u64Max u64:10 } u64:5.
    assertStageLInternal not canAdd /u128Max u128New u64:1 u64:0.
    assertStageLInternal eq add u128New u64:10 u64:0 } u128New u64:32 u64:0 } } u128New u64:42 u64:0.
    assertStageLInternal eq rotl u128New u64:1 u64:0 } u32:64 } u128New u64:0 u64:1.
    assertStageLInternal eq clz u128New u64:1 u64:0 } } u32:127.

    let l/l/u8/pieces explode b"," /input.
    let buf/l/u8/mapped bufNew l/u8: len /pieces.
    foreach l/u8/part: /pieces
        if eq len /part } u64:0
            bufPush /mapped b"empty".
        else
            bufPush /mapped /part.
    implode b"|" bufFreeze /mapped.
"#;
        let out = assert_self_hosted_matches_rust_wasm(
            src,
            sg,
            &ascii_dcmstring("alpha,,beta,gamma"),
        )?;
        assert_eq!(out, ascii_dcmstring("alpha|empty|beta|gamma"));
        Ok(())
    }


    #[crate::ctb_test]
    fn test_dc_2616_request_capability_stagel_rust_and_self_hosted_option_b()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let wm = sg
            .system_block_most_recent_node_id()
            .context("Expected non-empty seed graph watermark")?;
        let sl3_src = concat!(
            "ns app/cap_sl3.\n",
            "pub v/l/u8/step l/u8/input :: requestCapability /input.\n",
        );
        let mut cap_in = DcMstring::new();
        cap_in.push_char(ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
        cap_in.push_char(
            ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        cap_in.push_char(ctb_formats_dcdata::dc::DC_WILDCARD_PATTERN);
        let mut expected_out = DcMstring::new();
        expected_out.push_char(
            ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        expected_out.push_char(DcChar::from_u128(wm));

        let rust_dc_wasm = compile_sl3_to_dc_wasm_with_seed_graph(sl3_src, sg)?;
        let rust_out = run_target_with_capabilities(&rust_dc_wasm, &cap_in)?;
        assert_eq!(rust_out, expected_out);

        let dc_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, sg)?;
        let self_hosted_wasm =
            compile_dc_tokens_via_wat_compiler(&dc_tokens, sg)?;
        let self_hosted_out =
            run_target_with_capabilities(&self_hosted_wasm, &cap_in)?;
        assert_eq!(self_hosted_out, expected_out);

        Ok(())
    }
}
