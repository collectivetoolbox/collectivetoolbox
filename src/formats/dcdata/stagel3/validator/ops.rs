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

//! Validation of StageL 3 literals, composite constructors and projections, and
//! unary, binary, ternary, `conv`, and `bitcast` operators.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::consts_and_flow::{AssignState, BodyCtx};
use super::imports_and_decls::ModuleValidator;
use super::super::ast::{
    BinaryOp, Expr, Span, StageLType, StructTypeRef, SymbolTarget, TernaryOp,
    UnaryOp,
};
use super::types::{
    BufPolicy, type_can_be_element_with_defs, types_compatible,
    unify_matching_pair,
};

impl<'a> ModuleValidator<'a> {
    /// Checks `expr` in the current tail/loop/flow context and records its
    /// static type in `self.expr_types`.
    pub(super) fn check_expr(
        &mut self,
        expr: &Expr,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let span = expr.span();
        let ty = self.check_expr_inner(expr, state, ctx)?;
        self.expr_types.insert((span.line, span.col), ty.clone());
        Ok(ty)
    }

    /// Checks a non-tail subexpression while preserving the caller's `in_tail`
    /// flag and accumulating captured reads/nested calls on `ctx`.
    pub(super) fn check_subexpr(
        &mut self,
        expr: &Expr,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let prev_tail = ctx.in_tail;
        ctx.in_tail = false;
        let res = self.check_expr(expr, state, ctx);
        ctx.in_tail = prev_tail;
        res
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Central AST expression type-checking dispatch across StageL 3 nodes"
    )]
    fn check_expr_inner(
        &mut self,
        expr: &Expr,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        match expr {
            Expr::Bool { .. } => Ok(StageLType::B),
            Expr::Bytes { .. } => {
                Ok(StageLType::List(Box::new(StageLType::U8)))
            }
            Expr::Int { value, .. } => Ok(value.stage_l_type()),
            Expr::List {
                elem_ty,
                elements,
                span,
            } => {
                let canon_elem = self.check_and_canonicalize_type(
                    elem_ty,
                    BufPolicy::Disallowed,
                    false,
                    false,
                    *span,
                )?;
                ensure!(
                    type_can_be_element_with_defs(
                        &canon_elem,
                        &self.struct_defs
                    ),
                    "Invalid list element type '{}' in 'l/{}' at {span}",
                    canon_elem.display_name(),
                    canon_elem.display_name()
                );
                for el in elements {
                    let el_ty = self.check_subexpr(el, state, ctx)?;
                    ensure!(
                        types_compatible(&el_ty, &canon_elem),
                        "List element at {} has type '{el_ty}', expected '{canon_elem}'",
                        el.span()
                    );
                }
                Ok(StageLType::List(Box::new(canon_elem)))
            }
            Expr::TupleNew { elements, span: _ } => {
                let mut slot_tys = Vec::with_capacity(elements.len());
                let mut any_never = false;
                for el in elements {
                    let el_ty = self.check_subexpr(el, state, ctx)?;
                    ensure!(
                        el_ty != StageLType::Void,
                        "Tuple element cannot have type 'void' at {}",
                        el.span()
                    );
                    if el_ty == StageLType::Never {
                        any_never = true;
                    }
                    slot_tys.push(el_ty);
                }
                if any_never {
                    Ok(StageLType::Never)
                } else {
                    Ok(StageLType::Tuple(slot_tys))
                }
            }
            Expr::StructNew {
                target,
                fields,
                span,
            } => {
                let key = match target {
                    SymbolTarget::Ident(name) => {
                        self.local_structs.get(name).cloned().with_context(
                            || format!("Unknown struct '{name}' at {span}"),
                        )?
                    }
                    SymbolTarget::Dc(dc) => {
                        self.dc_structs.get(dc).cloned().with_context(|| {
                            format!("Unresolved struct Dc reference at {span}")
                        })?
                    }
                };
                let sdef =
                    self.struct_defs.get(&key).cloned().with_context(|| {
                        format!(
                            "Unknown positional struct '{}' at {span}",
                            key.1
                        )
                    })?;
                ensure!(
                    fields.len() == sdef.fields.len(),
                    "Struct '{}' expects {} field(s), found {} at {span}",
                    sdef.original_name,
                    sdef.fields.len(),
                    fields.len()
                );
                for (idx, (arg, fty)) in
                    fields.iter().zip(&sdef.fields).enumerate()
                {
                    let arg_ty = self.check_subexpr(arg, state, ctx)?;
                    ensure!(
                        types_compatible(&arg_ty, fty),
                        "Struct '{}' slot {} at {} has type '{arg_ty}', expected '{fty}'",
                        sdef.original_name,
                        idx,
                        arg.span()
                    );
                }
                self.resolved_structs.insert((span.line, span.col), sdef);
                Ok(StageLType::Struct(StructTypeRef::Canonical {
                    namespace: key.0,
                    name: key.1,
                }))
            }
            Expr::Field { base, index, span } => {
                let base_ty = self.check_subexpr(base, state, ctx)?;
                if base_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let idx = usize::try_from(*index)
                    .context("Positional field index exceeds usize")?;
                match &base_ty {
                    StageLType::Tuple(slots) => {
                        let Some(slot_ty) = slots.get(idx) else {
                            bail!(
                                "Tuple field index {index} out of bounds for '{base_ty}' (has {} slot(s)) at {span}",
                                slots.len()
                            );
                        };
                        Ok(slot_ty.clone())
                    }
                    StageLType::Struct(StructTypeRef::Canonical {
                        namespace,
                        name,
                    }) => {
                        let key = (namespace.clone(), name.clone());
                        let sdef =
                            self.struct_defs.get(&key).with_context(|| {
                                format!("Unknown struct '{name}' at {span}")
                            })?;
                        let Some(fty) = sdef.fields.get(idx) else {
                            bail!(
                                "Struct '{name}' field index {index} out of bounds (has {} field(s)) at {span}",
                                sdef.fields.len()
                            );
                        };
                        Ok(fty.clone())
                    }
                    _ => bail!(
                        "Positional 'field' requires a tuple or positional struct at {span}, found '{base_ty}'"
                    ),
                }
            }
            Expr::With {
                base,
                index,
                value,
                span,
            } => {
                let base_ty = self.check_subexpr(base, state, ctx)?;
                let val_ty = self.check_subexpr(value, state, ctx)?;
                if base_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let idx = usize::try_from(*index)
                    .context("Positional 'with' index exceeds usize")?;
                match &base_ty {
                    StageLType::Tuple(slots) => {
                        let Some(expected) = slots.get(idx) else {
                            bail!(
                                "Tuple 'with' index {index} out of bounds for '{base_ty}' (has {} slot(s)) at {span}",
                                slots.len()
                            );
                        };
                        ensure!(
                            types_compatible(&val_ty, expected),
                            "Tuple 'with' replacement at index {index} has type '{val_ty}', expected '{expected}' at {span}"
                        );
                        if val_ty == StageLType::Never {
                            Ok(StageLType::Never)
                        } else {
                            Ok(base_ty)
                        }
                    }
                    StageLType::Struct(StructTypeRef::Canonical {
                        namespace,
                        name,
                    }) => {
                        let key = (namespace.clone(), name.clone());
                        let sdef =
                            self.struct_defs.get(&key).with_context(|| {
                                format!("Unknown struct '{name}' at {span}")
                            })?;
                        let Some(expected) = sdef.fields.get(idx) else {
                            bail!(
                                "Struct '{name}' 'with' index {index} out of bounds (has {} field(s)) at {span}",
                                sdef.fields.len()
                            );
                        };
                        ensure!(
                            types_compatible(&val_ty, expected),
                            "Struct '{name}' 'with' replacement at index {index} has type '{val_ty}', expected '{expected}' at {span}"
                        );
                        if val_ty == StageLType::Never {
                            Ok(StageLType::Never)
                        } else {
                            Ok(base_ty)
                        }
                    }
                    _ => bail!(
                        "Positional 'with' requires a tuple or positional struct at {span}, found '{base_ty}'"
                    ),
                }
            }
            Expr::BufNew {
                elem_ty,
                capacity,
                span,
            } => {
                let canon_elem = self.check_and_canonicalize_type(
                    elem_ty,
                    BufPolicy::LocalAllowed,
                    false,
                    false,
                    *span,
                )?;
                ensure!(
                    type_can_be_element_with_defs(
                        &canon_elem,
                        &self.struct_defs
                    ),
                    "Invalid buffer element type '{}' in 'bufNew' at {span}",
                    canon_elem.display_name()
                );
                let cap_ty = self.check_subexpr(capacity, state, ctx)?;
                ensure!(
                    cap_ty == StageLType::U64 || cap_ty == StageLType::Never,
                    "'bufNew' capacity must have type 'u64', found '{cap_ty}' at {span}"
                );
                Ok(StageLType::Buf(Box::new(canon_elem)))
            }
            Expr::ValueRef { ty, target, span } => {
                self.check_value_ref(ty, target, *span, state, ctx)
            }
            Expr::Let {
                ty,
                name,
                init,
                span,
            } => self.check_let(ty, name, init.as_deref(), *span, state, ctx),
            Expr::Const {
                ty,
                name,
                value,
                span,
                ..
            } => self.check_local_const(ty, name, value, *span, state, ctx),
            Expr::Set {
                ty,
                name,
                value,
                span,
            } => self.check_set(ty, name, value, *span, state, ctx),
            Expr::RoutineDecl(r) => bail!(
                "Nested routine declaration '{}' at {} must appear inside an indented block",
                r.name,
                r.span
            ),
            Expr::AnonRoutine(r) => bail!(
                "Anonymous routine at {} must be invoked directly in a call expression",
                r.span
            ),
            Expr::InlineCall { span, .. } => bail!(
                "Internal validator error: unlowered inline routine call at {span}"
            ),
            Expr::Call { target, args, span } => {
                self.check_call(target, args, *span, state, ctx)
            }
            Expr::Block { stmts, span } => {
                self.check_block(stmts, *span, state, ctx)
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                span,
            } => {
                self.check_if(cond, then_branch, else_branch, *span, state, ctx)
            }
            Expr::While { cond, body, span } => {
                self.check_while(cond, body, *span, state, ctx)
            }
            Expr::ForEach {
                elem_ty,
                elem_name,
                list,
                body,
                span,
            } => self.check_foreach(
                elem_ty, elem_name, list, body, *span, state, ctx,
            ),
            Expr::Break { span } => {
                ensure!(
                    ctx.loop_depth > 0,
                    "'break' used outside of an enclosing loop at {span}"
                );
                Ok(StageLType::Never)
            }
            Expr::Continue { span } => {
                ensure!(
                    ctx.loop_depth > 0,
                    "'continue' used outside of an enclosing loop at {span}"
                );
                Ok(StageLType::Never)
            }
            Expr::Return { value, span } => {
                self.check_return(value.as_deref(), *span, state, ctx)
            }
            Expr::Fault { .. } => Ok(StageLType::Never),
            Expr::Nop { .. } => Ok(StageLType::Void),
            Expr::Unary { op, operand, span } => {
                self.check_unary(*op, operand, *span, state, ctx)
            }
            Expr::Binary {
                op,
                left,
                right,
                span,
            } => self.check_binary(*op, left, right, *span, state, ctx),
            Expr::Ternary {
                op,
                first,
                second,
                third,
                span,
            } => {
                self.check_ternary(*op, first, second, third, *span, state, ctx)
            }
            Expr::Conv {
                expr,
                target_ty,
                span,
            } => self.check_conv(expr, target_ty, *span, state, ctx),
            Expr::Bitcast {
                expr,
                target_ty,
                span,
            } => {
                let src_ty = self.check_subexpr(expr, state, ctx)?;
                let dst_ty = self.check_and_canonicalize_type(
                    target_ty,
                    BufPolicy::Disallowed,
                    false,
                    false,
                    *span,
                )?;
                ensure!(
                    dst_ty.is_integer(),
                    "'bitcast' target type must be a StageL 3 integer type, found '{dst_ty}' at {span}"
                );
                if src_ty != StageLType::Never {
                    ensure!(
                        src_ty.is_integer()
                            && src_ty.bit_width() == dst_ty.bit_width(),
                        "'bitcast' requires matching bit widths at {span}: cannot bitcast '{src_ty}' to '{dst_ty}'"
                    );
                }
                Ok(dst_ty)
            }
        }
    }

    fn check_subexpr_pair(
        &mut self,
        left: &Expr,
        right: &Expr,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<(StageLType, StageLType)> {
        let lty = self.check_subexpr(left, state, ctx)?;
        let rty = self.check_subexpr(right, state, ctx)?;
        Ok((lty, rty))
    }

    fn try_stagel_op_overload(
        &mut self,
        op_name: &str,
        arg_tys: &[StageLType],
        was_in_tail: bool,
        span: Span,
        builtin_err: anyhow::Error,
    ) -> Result<StageLType> {
        if self.routine_candidates.contains_key(op_name) {
            self.resolve_ident_overload_call(
                op_name,
                arg_tys,
                was_in_tail,
                span,
            )
        } else {
            Err(builtin_err)
        }
    }

    fn check_unary(
        &mut self,
        op: UnaryOp,
        operand: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let was_in_tail = ctx.in_tail;
        match op {
            UnaryOp::Len => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never {
                    return Ok(StageLType::U64);
                }
                ensure!(
                    matches!(ty, StageLType::List(_) | StageLType::Buf(_)),
                    "'len' requires sequence or buffer operand at {span}, found '{ty}'"
                );
                Ok(StageLType::U64)
            }
            UnaryOp::BufFreeze => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let StageLType::Buf(inner) = ty else {
                    bail!(
                        "'bufFreeze' requires 'buf/T' operand at {span}, found '{ty}'"
                    );
                };
                Ok(StageLType::List(inner))
            }
            UnaryOp::Neg => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never || ty.is_signed_int() {
                    return Ok(ty);
                }
                if !ty.is_integer()
                    && self.routine_candidates.contains_key(op.keyword())
                {
                    return self.resolve_ident_overload_call(
                        op.keyword(),
                        &[ty],
                        was_in_tail,
                        span,
                    );
                }
                bail!(
                    "'neg' requires a signed integer operand, found '{ty}' at {span}"
                )
            }
            UnaryOp::BitNot => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never || ty.is_integer() {
                    return Ok(ty);
                }
                if self.routine_candidates.contains_key(op.keyword()) {
                    return self.resolve_ident_overload_call(
                        op.keyword(),
                        &[ty],
                        was_in_tail,
                        span,
                    );
                }
                bail!(
                    "'bitNot' requires a fixed-width integer operand, found '{ty}' at {span}"
                )
            }
            UnaryOp::Not => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                ensure!(
                    ty == StageLType::B || ty == StageLType::Never,
                    "'not' requires a 'b' boolean operand, found '{ty}' at {span}"
                );
                Ok(ty)
            }
            UnaryOp::Clz | UnaryOp::Ctz | UnaryOp::Popcnt => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never || ty.is_integer() {
                    return Ok(StageLType::U32);
                }
                if self.routine_candidates.contains_key(op.keyword()) {
                    return self.resolve_ident_overload_call(
                        op.keyword(),
                        &[ty],
                        was_in_tail,
                        span,
                    );
                }
                bail!(
                    "'{}' requires a fixed-width integer operand, found '{ty}' at {span}",
                    op.keyword()
                )
            }
            UnaryOp::RequestCapability => {
                let ty = self.check_subexpr(operand, state, ctx)?;
                if ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let expected = StageLType::List(Box::new(StageLType::U8));
                ensure!(
                    ty == expected,
                    "'requestCapability' requires '{expected}' operand, found '{ty}' at {span}"
                );
                Ok(expected)
            }
        }
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Shared StageL 3 built-in vs overloaded operator resolution helper"
    )]
    fn finish_stagel_binary_or_overload(
        &mut self,
        builtin_res: Result<StageLType>,
        allow_fallback: bool,
        op_name: &str,
        lty: StageLType,
        rty: StageLType,
        was_in_tail: bool,
        span: Span,
    ) -> Result<StageLType> {
        match builtin_res {
            Ok(ty) => Ok(ty),
            Err(err) if allow_fallback => self.try_stagel_op_overload(
                op_name,
                &[lty, rty],
                was_in_tail,
                span,
                err,
            ),
            Err(err) => Err(err),
        }
    }

    fn check_binary(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let was_in_tail = ctx.in_tail;
        match op {
            BinaryOp::And | BinaryOp::Or => self
                .check_short_circuit_logic(op, left, right, span, state, ctx),
            BinaryOp::BufPush => {
                let buf_ty = self.check_subexpr(left, state, ctx)?;
                let val_ty = self.check_subexpr(right, state, ctx)?;
                if buf_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let StageLType::Buf(inner) = buf_ty else {
                    bail!(
                        "'bufPush' requires 'buf/T' first argument at {span}, found '{buf_ty}'"
                    );
                };
                ensure!(
                    types_compatible(&val_ty, &inner),
                    "'bufPush' element at {span} has type '{val_ty}', expected '{inner}'"
                );
                Ok(StageLType::Void)
            }
            BinaryOp::BufExtend => {
                let buf_ty = self.check_subexpr(left, state, ctx)?;
                let list_ty = self.check_subexpr(right, state, ctx)?;
                if buf_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                let StageLType::Buf(inner) = buf_ty else {
                    bail!(
                        "'bufExtend' requires 'buf/T' first argument at {span}, found '{buf_ty}'"
                    );
                };
                let expected_list = StageLType::List(inner);
                ensure!(
                    types_compatible(&list_ty, &expected_list),
                    "'bufExtend' list at {span} has type '{list_ty}', expected '{expected_list}'"
                );
                Ok(StageLType::Void)
            }
            BinaryOp::Get => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                if !matches!(
                    lty,
                    StageLType::List(_) | StageLType::Buf(_) | StageLType::Never
                ) && self.routine_candidates.contains_key(op.keyword())
                {
                    return self.resolve_ident_overload_call(
                        op.keyword(),
                        &[lty, rty],
                        was_in_tail,
                        span,
                    );
                }
                ensure!(
                    types_compatible(&rty, &StageLType::U64),
                    "'get' index must be 'u64', found '{rty}' at {span}"
                );
                if lty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                match lty {
                    StageLType::List(el) | StageLType::Buf(el) => Ok(*el),
                    other => bail!(
                        "'get' requires 'l/T' or 'buf/T' operand, found '{other}' at {span}"
                    ),
                }
            }
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::WrapAdd
            | BinaryOp::WrapSub
            | BinaryOp::WrapMul
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                let res = unify_matching_pair(
                    op.keyword(),
                    &lty,
                    &rty,
                    StageLType::is_integer,
                    "integer",
                    span,
                );
                let allow_fallback = !(lty.is_integer() && rty.is_integer());
                self.finish_stagel_binary_or_overload(
                    res,
                    allow_fallback,
                    op.keyword(),
                    lty,
                    rty,
                    was_in_tail,
                    span,
                )
            }
            BinaryOp::Shl | BinaryOp::Shr => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                let res = (|| {
                    if lty != StageLType::Never {
                        ensure!(
                            lty.is_integer(),
                            "'{}' target must be integer, found '{lty}' at {span}",
                            op.keyword()
                        );
                    }
                    ensure!(
                        rty == StageLType::U32 || rty == StageLType::Never,
                        "'{}' shift count must be 'u32', found '{rty}' at {span}",
                        op.keyword()
                    );
                    Ok(lty.clone())
                })();
                let allow_fallback = !lty.is_integer();
                self.finish_stagel_binary_or_overload(
                    res,
                    allow_fallback,
                    op.keyword(),
                    lty,
                    rty,
                    was_in_tail,
                    span,
                )
            }
            BinaryOp::Rotl | BinaryOp::Rotr => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                let res = (|| {
                    if lty != StageLType::Never {
                        ensure!(
                            lty.is_unsigned_int(),
                            "'{}' requires an unsigned fixed-width integer operand, found '{lty}' at {span}",
                            op.keyword()
                        );
                    }
                    ensure!(
                        rty == StageLType::U32 || rty == StageLType::Never,
                        "'{}' rotation count must be 'u32', found '{rty}' at {span}",
                        op.keyword()
                    );
                    Ok(lty.clone())
                })();
                let allow_fallback = !lty.is_integer();
                self.finish_stagel_binary_or_overload(
                    res,
                    allow_fallback,
                    op.keyword(),
                    lty,
                    rty,
                    was_in_tail,
                    span,
                )
            }
            BinaryOp::Eq | BinaryOp::Ne => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                let res = self.check_eq_binary(op, &lty, &rty, span);
                self.finish_stagel_binary_or_overload(
                    res,
                    true,
                    op.keyword(),
                    lty,
                    rty,
                    was_in_tail,
                    span,
                )
            }
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                let res = unify_matching_pair(
                    op.keyword(),
                    &lty,
                    &rty,
                    StageLType::is_integer,
                    "integer",
                    span,
                )
                .map(|_| StageLType::B);
                let allow_fallback = !(lty.is_integer() && rty.is_integer());
                self.finish_stagel_binary_or_overload(
                    res,
                    allow_fallback,
                    op.keyword(),
                    lty,
                    rty,
                    was_in_tail,
                    span,
                )
            }
            BinaryOp::Concat => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                unify_matching_pair(
                    "concat",
                    &lty,
                    &rty,
                    |t| matches!(t, StageLType::List(_)),
                    "list",
                    span,
                )
            }
            BinaryOp::BufFill => {
                let (lty, rty) =
                    self.check_subexpr_pair(left, right, state, ctx)?;
                ensure!(
                    rty == StageLType::U64 || rty == StageLType::Never,
                    "'bufFill' count must be 'u64', found '{rty}' at {span}"
                );
                if lty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                ensure!(
                    type_can_be_element_with_defs(&lty, &self.struct_defs),
                    "'bufFill' element type '{lty}' cannot contain 'buf/T', 'void', or 'never' at {span}"
                );
                Ok(StageLType::Buf(Box::new(lty)))
            }
        }
    }

    fn check_short_circuit_logic(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let lty = self.check_subexpr(left, state, ctx)?;
        ensure!(
            lty == StageLType::B || lty == StageLType::Never,
            "'{}' left operand must be 'b', found '{lty}' at {span}",
            op.keyword()
        );
        let mut rhs_state = state.clone();
        let mut rhs_ctx = ctx.fork_child(false, ctx.loop_depth);
        let rty = self.check_expr(right, &mut rhs_state, &mut rhs_ctx)?;
        ctx.captured_reads.extend(rhs_ctx.captured_reads);
        ctx.called_nested.extend(rhs_ctx.called_nested);
        ensure!(
            rty == StageLType::B || rty == StageLType::Never,
            "'{}' right operand must be 'b', found '{rty}' at {span}",
            op.keyword()
        );
        state.intersect_with(&rhs_state);
        Ok(if lty == StageLType::Never {
            StageLType::Never
        } else {
            StageLType::B
        })
    }

    fn check_eq_binary(
        &self,
        op: BinaryOp,
        lty: &StageLType,
        rty: &StageLType,
        span: Span,
    ) -> Result<StageLType> {
        match (lty == &StageLType::Never, rty == &StageLType::Never) {
            (true, true) => Ok(StageLType::B),
            (true, false) => {
                ensure!(
                    self.type_supports_eq(rty),
                    "'{}' does not support type '{rty}' at {span}",
                    op.keyword()
                );
                Ok(StageLType::B)
            }
            (false, true) => {
                ensure!(
                    self.type_supports_eq(lty),
                    "'{}' does not support type '{lty}' at {span}",
                    op.keyword()
                );
                Ok(StageLType::B)
            }
            (false, false) => {
                ensure!(
                    lty == rty && self.type_supports_eq(lty),
                    "'{}' requires matching comparable types at {span}, found '{lty}' and '{rty}'",
                    op.keyword()
                );
                Ok(StageLType::B)
            }
        }
    }

    fn check_ternary(
        &mut self,
        op: TernaryOp,
        first: &Expr,
        second: &Expr,
        third: &Expr,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let was_in_tail = ctx.in_tail;
        match op {
            TernaryOp::Slice => {
                let seq_ty = self.check_subexpr(first, state, ctx)?;
                let start_ty = self.check_subexpr(second, state, ctx)?;
                let end_ty = self.check_subexpr(third, state, ctx)?;
                if !matches!(
                    seq_ty,
                    StageLType::List(_) | StageLType::Buf(_) | StageLType::Never
                ) && self.routine_candidates.contains_key(op.keyword())
                {
                    return self.resolve_ident_overload_call(
                        op.keyword(),
                        &[seq_ty, start_ty, end_ty],
                        was_in_tail,
                        span,
                    );
                }
                ensure!(
                    start_ty == StageLType::U64
                        || start_ty == StageLType::Never,
                    "'slice' start index must be 'u64', found '{start_ty}' at {span}"
                );
                ensure!(
                    end_ty == StageLType::U64 || end_ty == StageLType::Never,
                    "'slice' end index must be 'u64', found '{end_ty}' at {span}"
                );
                if seq_ty == StageLType::Never {
                    return Ok(StageLType::Never);
                }
                match seq_ty {
                    StageLType::List(inner) | StageLType::Buf(inner) => {
                        Ok(StageLType::List(inner))
                    }
                    _ => bail!(
                        "'slice' requires 'l/T' or 'buf/T' first operand, found '{seq_ty}' at {span}"
                    ),
                }
            }
            TernaryOp::BufSet => {
                let buf_ty = self.check_subexpr(first, state, ctx)?;
                let idx_ty = self.check_subexpr(second, state, ctx)?;
                let val_ty = self.check_subexpr(third, state, ctx)?;
                ensure!(
                    idx_ty == StageLType::U64 || idx_ty == StageLType::Never,
                    "'bufSet' index must be 'u64', found '{idx_ty}' at {span}"
                );
                if buf_ty == StageLType::Never {
                    return Ok(StageLType::Void);
                }
                let StageLType::Buf(inner) = buf_ty else {
                    bail!(
                        "'bufSet' requires 'buf/T' first operand, found '{buf_ty}' at {span}"
                    );
                };
                ensure!(
                    types_compatible(&val_ty, &inner),
                    "'bufSet' value at {span} has type '{val_ty}', expected '{inner}'"
                );
                Ok(StageLType::Void)
            }
        }
    }

    fn check_conv(
        &mut self,
        expr: &Expr,
        target_ty: &StageLType,
        span: Span,
        state: &mut AssignState,
        ctx: &mut BodyCtx,
    ) -> Result<StageLType> {
        let src_ty = self.check_subexpr(expr, state, ctx)?;
        let dst_ty = self.check_and_canonicalize_type(
            target_ty,
            BufPolicy::Disallowed,
            false,
            false,
            span,
        )?;
        ensure!(
            dst_ty.is_integer(),
            "'conv' target type must be a StageL 3 integer type, found '{dst_ty}' at {span}"
        );
        if src_ty == StageLType::Never {
            return Ok(dst_ty);
        }
        ensure!(
            src_ty.is_integer(),
            "'conv' source operand must be a StageL 3 integer type, found '{src_ty}' at {span}"
        );
        Ok(dst_ty)
    }
}
