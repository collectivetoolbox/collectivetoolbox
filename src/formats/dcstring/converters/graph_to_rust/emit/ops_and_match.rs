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

//! Unary, binary, ternary, bitcast, and pattern-matching emitters for [`ExprEmitter`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl ExprEmitter<'_> {
    /// When `expr` is a direct `LocalRef` or literal `Bytes`/`StringLit`, returns a
    /// zero-clone place expression of type `Ty` (`v_x` or `(*v0_x)` or `(*LIT)`)
    /// for read-only projections (`len`, `get`, `slice`, `StructField`, `TupleField`,
    /// `isSome`, `isOk`, `concat`, `v3_list_eq`)!
    pub(super) fn emit_expr_borrow_if_local(&self, expr: &TExpr) -> Result<String> {
        match &expr.kind {
            TExprKind::Bytes(bytes) if !bytes.is_empty() => {
                return Ok(format!("(*{})", format_bytes_static_ref_code(bytes)));
            }
            TExprKind::StringLit(chars) if !chars.is_empty() => {
                return Ok(format!("(*{})", format_string_static_ref_code(chars)));
            }
            TExprKind::LocalRef {
                id,
                is_captured_outer,
                ..
            } => {
                if *is_captured_outer
                    && let Some(oident) = self.lookup_captured_outer_ident(*id)
                {
                    return Ok(format!("(*{oident})"));
                }
                let info =
                    self.locals.get(id.0).context("LocalId out of bounds")?;
                return Ok(if info.is_ref_binding {
                    format!("(*{})", info.rust_ident)
                } else {
                    info.rust_ident.clone()
                });
            }
            _ => {}
        }
        self.emit_expr(expr)
    }

    pub(super) fn emit_unary(
        &self,
        op_sid: u32,
        _arg_ty: &RType,
        arg: &TExpr,
    ) -> Result<String> {
        if op_sid == sid(DC_STAGEL_BUF_FREEZE) {
            if let Some(bident) = self
                .is_stack_local_buf_expr(arg)
                .or_else(|| self.is_buf_ref_param_expr(arg))
            {
                return Ok(format!("{bident}.freeze()?"));
            }
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).freeze()?"));
        }
        if op_sid == sid(DC_SEQ_LEN_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).len_u64()"));
        }
        if op_sid == sid(DC_OPTION_IS_SOME_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).is_some()"));
        }
        if op_sid == sid(DC_OPTION_IS_NONE_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).is_none()"));
        }
        if op_sid == sid(DC_RESULT_IS_OK_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).is_ok()"));
        }
        if op_sid == sid(DC_RESULT_IS_ERR_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!("({ac}).is_err()"));
        }
        if op_sid == sid(DC_REQUEST_HOST_CAPABILITY_OP) {
            let ac = self.emit_expr_borrow_if_local(arg)?;
            return Ok(format!(
                "{{ let __cap_req = &({ac}); ctx.v3_request_capability(__cap_req)? }}"
            ));
        }

        let ac = self.emit_expr(arg)?;
        if op_sid == sid(DC_LOGICAL_NOT_OP) || op_sid == sid(DC_BIT_NOT_OP) {
            return Ok(format!("!({ac})"));
        }
        if op_sid == sid(DC_NEG_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_neg({ac})?"));
        }
        if op_sid == sid(DC_TOTAL_NEG_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_neg({ac})"));
        }
        if op_sid == sid(DC_CLZ_OP) {
            return Ok(format!("({ac}).leading_zeros()"));
        }
        if op_sid == sid(DC_CTZ_OP) {
            return Ok(format!("({ac}).trailing_zeros()"));
        }
        if op_sid == sid(DC_POPCNT_OP) {
            return Ok(format!("({ac}).count_ones()"));
        }
        bail!("Unhandled unary Short Dc {op_sid} in emitter")
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Complete checked/total binary operator emitter"
    )]
    pub(super) fn emit_binary(
        &self,
        op_sid: u32,
        left_ty: &RType,
        right_ty: &RType,
        left: &TExpr,
        right: &TExpr,
    ) -> Result<String> {
        if op_sid == sid(DC_LOGICAL_AND_OP) {
            let lc = self.emit_expr(left)?;
            let rc = self.emit_expr(right)?;
            return Ok(format!("(({lc}) && ({rc}))"));
        }
        if op_sid == sid(DC_LOGICAL_OR_OP) {
            let lc = self.emit_expr(left)?;
            let rc = self.emit_expr(right)?;
            return Ok(format!("(({lc}) || ({rc}))"));
        }
        if *right_ty == RType::Never {
            let lc = self.emit_expr(left)?;
            let rc = self.emit_expr(right)?;
            return Ok(format!("{{ let _ = {lc}; {rc} }}"));
        }

        if op_sid == sid(DC_STAGEL_BUF_PUSH) {
            if let Some(bident) = self.is_stack_local_buf_expr(left) {
                let rc = self.emit_expr(right)?;
                return Ok(format!(
                    "{{ let __item = {rc}; ctx.local_buf_push(&mut {bident}, __item)?; }}"
                ));
            }
            if let Some(bident) = self.is_buf_ref_param_expr(left) {
                let rc = self.emit_expr(right)?;
                return Ok(format!(
                    "{{ let __item = {rc}; ctx.buf_ref_push(&mut {bident}, __item)?; }}"
                ));
            }
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr(right)?;
            return Ok(format!(
                "{{ let __buf = &({lc}); let __item = {rc}; ctx.ctb_buf_push(__buf, __item)?; }}"
            ));
        }
        if op_sid == sid(DC_STAGEL_BUF_EXTEND) {
            if let TExprKind::LocalRef {
                id,
                is_captured_outer: false,
                ..
            } = &left.kind
                && let Some(info) = self.locals.get(id.0)
                && (info.stack_local_buf || info.buf_ref_param)
            {
                let bident = &info.rust_ident;
                let method = if info.stack_local_buf {
                    "v3_local_buf_extend"
                } else {
                    "v3_buf_ref_extend"
                };
                if !expr_mentions_local(right, *id)
                    && let Some(rref) = self.can_inline_ref_arg(right, &[])
                {
                    return Ok(format!(
                        "ctx.{method}(&mut {bident}, {rref})?"
                    ));
                }
                let rc = self.emit_expr(right)?;
                return Ok(format!(
                    "{{ let __ext = {rc}; ctx.{method}(&mut {bident}, &__ext)?; }}"
                ));
            }
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            return Ok(format!(
                "{{ let __buf = &({lc}); let __ext = &({rc}); ctx.v3_ctb_buf_extend(__buf, __ext)?; }}"
            ));
        }
        if op_sid == sid(DC_STAGEL_BUF_FILL) {
            let lc = self.emit_expr(left)?;
            let rc = self.emit_expr(right)?;
            return Ok(format!(
                "{{ let __fv = {lc}; let __fn = {rc}; ctx.v3_ctb_buf_fill(__fv, __fn)? }}"
            ));
        }
        if op_sid == sid(DC_SEQ_CONCAT_OP) {
            let can_cow_left = match &left.kind {
                TExprKind::Bytes(_) | TExprKind::StringLit(_) => false,
                TExprKind::LocalRef {
                    id,
                    is_captured_outer,
                    move_last_use,
                } => {
                    !*is_captured_outer
                        && *move_last_use
                        && right.ty != RType::Never
                        && !self
                            .locals
                            .get(id.0)
                            .is_some_and(|info| info.is_ref_binding)
                        && !expr_mentions_local(right, *id)
                }
                _ => right.ty != RType::Never,
            };
            if can_cow_left {
                let lc = self.emit_expr(left)?;
                let rc = self.emit_expr_borrow_if_local(right)?;
                return Ok(format!(
                    "{{ let __ca = {lc}; let __cb = &({rc}); ctx.v3_concat_cow(__ca, __cb)? }}"
                ));
            }
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            return Ok(format!(
                "{{ let __ca = &({lc}); let __cb = &({rc}); ctx.v3_concat(__ca, __cb)? }}"
            ));
        }
        if op_sid == sid(DC_SEQ_GET_OP) {
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr(right)?;
            if matches!(left_ty, RType::Buf(_)) {
                return Ok(format!("{{ let __gi = {rc}; ({lc}).get_checked(__gi)? }}"));
            }
            let elem_copy = self.env.is_copy_type(&match left_ty {
                RType::List(e) => (**e).clone(),
                _ => RType::Dc,
            });
            let clone_sfx = if elem_copy { "" } else { ".clone()" };
            return Ok(format!(
                "{{ let __gi = {rc}; (*({lc}).get_checked(__gi)?){clone_sfx} }}"
            ));
        }
        if op_sid == sid(DC_TOTAL_SEQ_GET_OP) {
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr(right)?;
            if matches!(left_ty, RType::Buf(_)) {
                return Ok(format!("{{ let __gi = {rc}; ({lc}).get_total(__gi) }}"));
            }
            let elem_copy = self.env.is_copy_type(&match left_ty {
                RType::List(e) => (**e).clone(),
                _ => RType::Dc,
            });
            let map_sfx = if elem_copy { ".copied()" } else { ".cloned()" };
            return Ok(format!(
                "{{ let __gi = {rc}; ({lc}).get_total(__gi){map_sfx} }}"
            ));
        }
        if op_sid == sid(DC_EQ_OP) || op_sid == sid(DC_NE_OP) {
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            let eq_code = if !self.env.contains_ctb_list(left_ty) {
                format!("(({lc}) == ({rc}))")
            } else {
                let cmp = format_v3_eq_expr(
                    self.env,
                    self.crate_bucket,
                    left_ty,
                    "__eq_a",
                    "__eq_b",
                );
                format!("{{ let __eq_a = &({lc}); let __eq_b = &({rc}); {cmp} }}")
            };
            return if op_sid == sid(DC_EQ_OP) {
                Ok(eq_code)
            } else {
                Ok(format!("!({eq_code})"))
            };
        }

        if op_sid == sid(DC_SEQ_EXPLODE_OP) {
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            let RType::List(elem_ty) = left_ty else {
                bail!("generic explode expects l/T separator");
            };
            if !self.env.contains_ctb_list(elem_ty) {
                return Ok(format!(
                    "{{ let __ex_a = &({lc}); let __ex_b = &({rc}); ctx.v3_explode_flat(__ex_a, __ex_b)? }}"
                ));
            }
            let slice_eq = format_v3_eq_expr(
                self.env,
                self.crate_bucket,
                left_ty,
                "__ex_sub",
                "__ex_sep",
            );
            return Ok(format!(
                "{{ let __ex_a = &({lc}); let __ex_b = &({rc}); ctx.v3_explode_deep(__ex_a, __ex_b, |ctx, __ex_sub, __ex_sep| std::result::Result::Ok({slice_eq}))? }}"
            ));
        }
        if op_sid == sid(DC_SEQ_IMPLODE_OP) {
            let lc = self.emit_expr_borrow_if_local(left)?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            return Ok(format!(
                "{{ let __im_a = &({lc}); let __im_b = &({rc}); ctx.v3_implode(__im_a, __im_b)? }}"
            ));
        }

        let lc = self.emit_expr(left)?;
        let rc = self.emit_expr(right)?;

        if op_sid == sid(DC_UNWRAP_OR_OP) {
            return Ok(format!(
                "{{ let __uo_a = {lc}; let __uo_b = {rc}; __uo_a.unwrap_or(__uo_b) }}"
            ));
        }
        if op_sid == sid(DC_OPTION_OK_OR_OP) {
            return Ok(format!(
                "{{ let __oo_a = {lc}; let __oo_e = {rc}; __oo_a.ok_or(__oo_e) }}"
            ));
        }

        // Scalar comparisons:
        if op_sid == sid(DC_LT_OP) {
            return Ok(format!("(({lc}) < ({rc}))"));
        }
        if op_sid == sid(DC_LE_OP) {
            return Ok(format!("(({lc}) <= ({rc}))"));
        }
        if op_sid == sid(DC_GT_OP) {
            return Ok(format!("(({lc}) > ({rc}))"));
        }
        if op_sid == sid(DC_GE_OP) {
            return Ok(format!("(({lc}) >= ({rc}))"));
        }

        // Wrapping & bitwise ops:
        if op_sid == sid(DC_WRAP_ADD_OP) {
            return Ok(format!("({lc}).wrapping_add({rc})"));
        }
        if op_sid == sid(DC_WRAP_SUB_OP) {
            return Ok(format!("({lc}).wrapping_sub({rc})"));
        }
        if op_sid == sid(DC_WRAP_MUL_OP) {
            return Ok(format!("({lc}).wrapping_mul({rc})"));
        }
        if op_sid == sid(DC_BIT_AND_OP) {
            return Ok(format!("(({lc}) & ({rc}))"));
        }
        if op_sid == sid(DC_BIT_OR_OP) {
            return Ok(format!("(({lc}) | ({rc}))"));
        }
        if op_sid == sid(DC_BIT_XOR_OP) {
            return Ok(format!("(({lc}) ^ ({rc}))"));
        }
        if op_sid == sid(DC_ROTL_OP) {
            return Ok(format!("({lc}).rotate_left({rc})"));
        }
        if op_sid == sid(DC_ROTR_OP) {
            return Ok(format!("({lc}).rotate_right({rc})"));
        }

        // StageL checked arithmetic & bitshifts:
        if op_sid == sid(DC_ADD_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_add({lc}, {rc})?"));
        }
        if op_sid == sid(DC_SUB_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_sub({lc}, {rc})?"));
        }
        if op_sid == sid(DC_MUL_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_mul({lc}, {rc})?"));
        }
        if op_sid == sid(DC_DIV_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_div({lc}, {rc})?"));
        }
        if op_sid == sid(DC_REM_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_rem({lc}, {rc})?"));
        }
        if op_sid == sid(DC_SHL_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_shl({lc}, {rc})?"));
        }
        if op_sid == sid(DC_SHR_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sl_shr({lc}, {rc})?"));
        }

        // StageR total arithmetic & bitshifts (`Result<T, u8>`):
        if op_sid == sid(DC_TOTAL_ADD_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_add({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_SUB_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_sub({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_MUL_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_mul({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_DIV_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_div({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_TRUNC_REM_OP) {
            return Ok(format!(
                "ctb_wasm_substitute_rt::sr_trunc_rem({lc}, {rc})"
            ));
        }
        if op_sid == sid(DC_TOTAL_MOD_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_mod({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_SHL_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_shl({lc}, {rc})"));
        }
        if op_sid == sid(DC_TOTAL_SHR_OP) {
            return Ok(format!("ctb_wasm_substitute_rt::sr_shr({lc}, {rc})"));
        }

        bail!("Unhandled binary Short Dc {op_sid} in emitter")
    }

    pub(super) fn emit_ternary(
        &self,
        op_sid: u32,
        _a_ty: &RType,
        a: &TExpr,
        b: &TExpr,
        c: &TExpr,
    ) -> Result<String> {
        if b.ty == RType::Never {
            let ac = self.emit_expr(a)?;
            let bc = self.emit_expr(b)?;
            return Ok(format!("{{ let _ = {ac}; {bc} }}"));
        }
        if c.ty == RType::Never {
            let ac = self.emit_expr(a)?;
            let bc = self.emit_expr(b)?;
            let cc = self.emit_expr(c)?;
            return Ok(format!("{{ let _ = {ac}; let _ = {bc}; {cc} }}"));
        }

        if op_sid == sid(DC_SEQ_SLICE_OP) {
            let ac = self.emit_expr_borrow_if_local(a)?;
            let bc = self.emit_expr(b)?;
            let cc = self.emit_expr(c)?;
            return Ok(format!(
                "{{ let __ss = {bc}; let __se = {cc}; ({ac}).slice_checked(__ss, __se)? }}"
            ));
        }
        if op_sid == sid(DC_TOTAL_SEQ_SLICE_OP) {
            // Returns `Option<CtbList<...>>`: `Some(sub)` when `start <= end <= seq.len()`, `None` otherwise!
            let ac = self.emit_expr_borrow_if_local(a)?;
            let bc = self.emit_expr(b)?;
            let cc = self.emit_expr(c)?;
            return Ok(format!(
                "{{ let __seq = &({ac}); let __ss = {bc}; let __se = {cc}; __seq.slice_checked(__ss, __se).ok() }}"
            ));
        }
        if op_sid == sid(DC_STAGEL_BUF_SET) {
            if let Some(bident) = self
                .is_stack_local_buf_expr(a)
                .or_else(|| self.is_buf_ref_param_expr(a))
            {
                let bc = self.emit_expr(b)?;
                let cc = self.emit_expr(c)?;
                return Ok(format!(
                    "{{ let __si = {bc}; let __sv = {cc}; {bident}.set_checked(__si, __sv)?; }}"
                ));
            }
            let ac = self.emit_expr_borrow_if_local(a)?;
            let bc = self.emit_expr(b)?;
            let cc = self.emit_expr(c)?;
            return Ok(format!(
                "{{ let __buf = &({ac}); let __si = {bc}; let __sv = {cc}; __buf.set_checked(__si, __sv)?; }}"
            ));
        }
        if op_sid == sid(DC_TOTAL_BUF_SET_OP) {
            if let Some(bident) = self
                .is_stack_local_buf_expr(a)
                .or_else(|| self.is_buf_ref_param_expr(a))
            {
                let bc = self.emit_expr(b)?;
                let cc = self.emit_expr(c)?;
                return Ok(format!(
                    "{{ let __si = {bc}; let __sv = {cc}; {bident}.set_total(__si, __sv, 3u8, 2u8) }}"
                ));
            }
            let ac = self.emit_expr_borrow_if_local(a)?;
            let bc = self.emit_expr(b)?;
            let cc = self.emit_expr(c)?;
            return Ok(format!(
                "{{ let __buf = &({ac}); let __si = {bc}; let __sv = {cc}; __buf.set_total(__si, __sv, 3u8, 2u8) }}"
            ));
        }
        bail!("Unhandled ternary Short Dc {op_sid} in emitter")
    }

    fn emit_borrowed_arm_payload_bind(
        &self,
        lid: LocalId,
        raw_ref_var: &str,
    ) -> Result<(String, String)> {
        let info = self
            .locals
            .get(lid.0)
            .context("Match arm bind LocalId out of bounds")?;
        if info.is_ref_binding {
            Ok((info.rust_ident.clone(), String::new()))
        } else {
            let mut_kw = if info.is_mut { "mut " } else { "" };
            let rhs = if self.env.is_copy_type(&info.ty) {
                format!("*{raw_ref_var}")
            } else {
                format!("(*{raw_ref_var}).clone()")
            };
            Ok((
                raw_ref_var.to_owned(),
                format!("let {mut_kw}{} = {rhs}; ", info.rust_ident),
            ))
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Handles owned and zero-clone borrowed pattern matching across Option, Result, Error, and Enum domains"
    )]
    pub(super) fn emit_match(
        &self,
        domain: &TMatchDomain,
        scrutinee: &TExpr,
        arms: &[TMatchArm],
        fallback: Option<&TExpr>,
        borrow_scrutinee: bool,
    ) -> Result<String> {
        let sc = if borrow_scrutinee {
            let place = self.emit_expr_borrow_if_local(scrutinee)?;
            format!("&({place})")
        } else {
            self.emit_expr(scrutinee)?
        };
        let mut out = format!("match {sc} {{\n");
        match domain {
            TMatchDomain::Option(_) => {
                for arm in arms {
                    let body_c = self.emit_expr(&arm.body)?;
                    if arm.variant_idx == 0 {
                        let _ = writeln!(
                            out,
                            "        std::option::Option::None => {{ {body_c} }},"
                        );
                    } else if let Some(lid) = arm.bind_local {
                        if borrow_scrutinee {
                            let (pat_var, pre) =
                                self.emit_borrowed_arm_payload_bind(lid, "__mb")?;
                            let _ = writeln!(
                                out,
                                "        std::option::Option::Some({pat_var}) => {{ {pre}{body_c} }},"
                            );
                        } else {
                            let info = self
                                .locals
                                .get(lid.0)
                                .context("Option bind LocalId out of bounds")?;
                            let mut_kw = if info.is_mut { "mut " } else { "" };
                            let _ = writeln!(
                                out,
                                "        std::option::Option::Some({mut_kw}{}) => {{ {body_c} }},",
                                info.rust_ident
                            );
                        }
                    } else {
                        let _ = writeln!(
                            out,
                            "        std::option::Option::Some(_) => {{ {body_c} }},"
                        );
                    }
                }
            }
            TMatchDomain::Result(ok_ty) => {
                for arm in arms {
                    let body_c = self.emit_expr(&arm.body)?;
                    if arm.variant_idx == 0 {
                        if *ok_ty == RType::Void {
                            let _ = writeln!(
                                out,
                                "        std::result::Result::Ok(()) => {{ {body_c} }},"
                            );
                        } else if let Some(lid) = arm.bind_local {
                            if borrow_scrutinee {
                                let (pat_var, pre) = self
                                    .emit_borrowed_arm_payload_bind(lid, "__mb")?;
                                let _ = writeln!(
                                    out,
                                    "        std::result::Result::Ok({pat_var}) => {{ {pre}{body_c} }},"
                                );
                            } else {
                                let info = self.locals.get(lid.0).context(
                                    "Result Ok bind LocalId out of bounds",
                                )?;
                                let mut_kw = if info.is_mut { "mut " } else { "" };
                                let _ = writeln!(
                                    out,
                                    "        std::result::Result::Ok({mut_kw}{}) => {{ {body_c} }},",
                                    info.rust_ident
                                );
                            }
                        } else {
                            let _ = writeln!(
                                out,
                                "        std::result::Result::Ok(_) => {{ {body_c} }},"
                            );
                        }
                    } else if let Some(lid) = arm.bind_local {
                        if borrow_scrutinee {
                            let (pat_var, pre) =
                                self.emit_borrowed_arm_payload_bind(lid, "__me")?;
                            let _ = writeln!(
                                out,
                                "        std::result::Result::Err({pat_var}) => {{ {pre}{body_c} }},"
                            );
                        } else {
                            let info = self
                                .locals
                                .get(lid.0)
                                .context("Result Err bind LocalId out of bounds")?;
                            let mut_kw = if info.is_mut { "mut " } else { "" };
                            let _ = writeln!(
                                out,
                                "        std::result::Result::Err({mut_kw}{}) => {{ {body_c} }},",
                                info.rust_ident
                            );
                        }
                    } else {
                        let _ = writeln!(
                            out,
                            "        std::result::Result::Err(_) => {{ {body_c} }},"
                        );
                    }
                }
            }
            TMatchDomain::Error => {
                for arm in arms {
                    let body_c = self.emit_expr(&arm.body)?;
                    let _ = writeln!(
                        out,
                        "        {}u8 => {{ {body_c} }},",
                        arm.variant_idx
                    );
                }
                if fallback.is_none() {
                    let _ = writeln!(
                        out,
                        "        _ => return std::result::Result::Err(ctb_wasm_substitute_rt::WasmTrap::Unreachable),"
                    );
                }
            }
            TMatchDomain::Enum(egid) => {
                let edef = self
                    .env
                    .enums
                    .get(egid)
                    .context("Missing enum in match")?;
                let epath = edef.loc.format_from(self.crate_bucket);
                for arm in arms {
                    let vdef = edef
                        .variants
                        .get(arm.variant_idx)
                        .context("Match variant out of bounds")?;
                    let body_c = self.emit_expr(&arm.body)?;
                    match (&vdef.payload, arm.bind_local) {
                        (None, _) => {
                            let _ = writeln!(
                                out,
                                "        {epath}::{} => {{ {body_c} }},",
                                vdef.rust_ident
                            );
                        }
                        (Some(_), Some(lid)) => {
                            let info = self
                                .locals
                                .get(lid.0)
                                .context("Enum bind LocalId out of bounds")?;
                            let mut_kw = if info.is_mut { "mut " } else { "" };
                            let bname = &info.rust_ident;
                            if borrow_scrutinee {
                                if vdef.boxed_arc {
                                    if info.is_ref_binding {
                                        let _ = writeln!(
                                            out,
                                            "        {epath}::{}(__arc_pay) => {{ let {bname} = &**__arc_pay; {body_c} }},",
                                            vdef.rust_ident
                                        );
                                    } else {
                                        let rhs = if self.env.is_copy_type(&info.ty)
                                        {
                                            "**__arc_pay"
                                        } else {
                                            "(**__arc_pay).clone()"
                                        };
                                        let _ = writeln!(
                                            out,
                                            "        {epath}::{}(__arc_pay) => {{ let {mut_kw}{bname} = {rhs}; {body_c} }},",
                                            vdef.rust_ident
                                        );
                                    }
                                } else {
                                    let (pat_var, pre) = self
                                        .emit_borrowed_arm_payload_bind(
                                            lid, "__mb",
                                        )?;
                                    let _ = writeln!(
                                        out,
                                        "        {epath}::{}({pat_var}) => {{ {pre}{body_c} }},",
                                        vdef.rust_ident
                                    );
                                }
                            } else if vdef.boxed_arc {
                                let _ = writeln!(
                                    out,
                                    "        {epath}::{}(__arc_pay) => {{ let {mut_kw}{bname} = std::sync::Arc::unwrap_or_clone(__arc_pay); {body_c} }},",
                                    vdef.rust_ident
                                );
                            } else {
                                let _ = writeln!(
                                    out,
                                    "        {epath}::{}({mut_kw}{bname}) => {{ {body_c} }},",
                                    vdef.rust_ident
                                );
                            }
                        }
                        (Some(_), None) => {
                            let _ = writeln!(
                                out,
                                "        {epath}::{}(_) => {{ {body_c} }},",
                                vdef.rust_ident
                            );
                        }
                    }
                }
            }
        }
        if let Some(fb) = fallback {
            let fbc = self.emit_expr(fb)?;
            let _ = writeln!(out, "        _ => {{ {fbc} }},");
        }
        out.push_str("    }");
        Ok(out)
    }
}

fn rust_prim_scalar_name(ty: &RType) -> Result<&'static str> {
    match ty {
        RType::U8 => Ok("u8"),
        RType::I32 => Ok("i32"),
        RType::U32 => Ok("u32"),
        RType::I64 => Ok("i64"),
        RType::U64 => Ok("u64"),
        RType::I128 => Ok("i128"),
        RType::U128 => Ok("u128"),
        other => bail!("Expected scalar integer type, found {other:?}"),
    }
}

pub(super) fn emit_checked_conv_code(
    src_ty: &RType,
    dst_ty: &RType,
    ic: &str,
) -> Result<String> {
    if src_ty == dst_ty {
        return Ok(ic.to_owned());
    }
    let dst_s = rust_prim_scalar_name(dst_ty)?;
    Ok(format!("ctb_wasm_substitute_rt::sl_conv::<{dst_s}, _>({ic})?"))
}

pub(super) fn emit_bitcast_code(src_ty: &RType, dst_ty: &RType, ic: &str) -> Result<String> {
    if src_ty == dst_ty {
        return Ok(ic.to_owned());
    }
    match (src_ty, dst_ty) {
        (RType::I32, RType::U32) => {
            Ok(format!("u32::from_le_bytes(({ic}).to_le_bytes())"))
        }
        (RType::U32, RType::I32) => {
            Ok(format!("i32::from_le_bytes(({ic}).to_le_bytes())"))
        }
        (RType::I64, RType::U64) => {
            Ok(format!("u64::from_le_bytes(({ic}).to_le_bytes())"))
        }
        (RType::U64, RType::I64) => {
            Ok(format!("i64::from_le_bytes(({ic}).to_le_bytes())"))
        }
        (RType::I128, RType::U128) => {
            Ok(format!("u128::from_le_bytes(({ic}).to_le_bytes())"))
        }
        (RType::U128, RType::I128) => {
            Ok(format!("i128::from_le_bytes(({ic}).to_le_bytes())"))
        }
        _ => bail!("Invalid bitcast pair {src_ty:?} -> {dst_ty:?}"),
    }
}

pub(super) fn emit_total_conv_code(
    src_ty: &RType,
    dst_ty: &RType,
    widening: bool,
    ic: &str,
) -> Result<String> {
    let dst_s = rust_prim_scalar_name(dst_ty)?;
    if widening {
        Ok(format!("{dst_s}::from({ic})"))
    } else {
        Ok(format!("ctb_wasm_substitute_rt::sr_conv::<{dst_s}, _>({ic})"))
    }
}
