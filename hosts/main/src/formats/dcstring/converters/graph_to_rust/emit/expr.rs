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

//! Safe-Rust core expression codegen for [`ExprEmitter`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReturnMode {
    Direct,
    SccStep,
}

pub(super) struct ExprEmitter<'a> {
    pub(super) env: &'a GraphEnv,
    pub(super) crate_bucket: CrateBucket,
    pub(super) locals: &'a [LocalInfo],
    pub(super) nested_routines: &'a [TNestedRoutine],
    pub(super) param_ids: &'a [LocalId],
    pub(super) buf_ref_param_map: &'a BTreeMap<u128, Vec<bool>>,
    pub(super) scc_group: Option<&'a TailSccGroup>,
    pub(super) return_mode: ReturnMode,
    pub(super) needs_exit_call: bool,
}

pub(super) fn format_bytes_static_ref_code(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "{ static EMPTY: ctb_wasm_substitute_rt::CtbList<u8> = ctb_wasm_substitute_rt::CtbList::empty(); &EMPTY }".to_owned();
    }
    let mut lit =
        String::with_capacity(bytes.len().saturating_mul(4).saturating_add(16));
    lit.push_str("b\"");
    for &b in bytes {
        if b == b'\\' {
            lit.push_str("\\\\");
        } else if b == b'"' {
            lit.push_str("\\\"");
        } else if (0x20..=0x7E).contains(&b) {
            lit.push(char::from(b));
        } else {
            let _ = write!(lit, "\\x{b:02x}");
        }
    }
    lit.push('"');
    format!(
        "{{ static LIT: std::sync::OnceLock<ctb_wasm_substitute_rt::CtbList<u8>> = std::sync::OnceLock::new(); LIT.get_or_init(|| ctb_wasm_substitute_rt::CtbList::from_slice({lit})) }}"
    )
}

pub(super) fn format_string_static_ref_code(chars: &[u128]) -> String {
    if chars.is_empty() {
        return "{ static EMPTY: ctb_wasm_substitute_rt::CtbList<u128> = ctb_wasm_substitute_rt::CtbList::empty(); &EMPTY }".to_owned();
    }
    let parts: Vec<String> = chars.iter().map(|c| format!("{c}u128")).collect();
    format!(
        "{{ static LIT: std::sync::OnceLock<ctb_wasm_substitute_rt::CtbList<u128>> = std::sync::OnceLock::new(); LIT.get_or_init(|| ctb_wasm_substitute_rt::CtbList::from_slice(&[{}])) }}",
        parts.join(", ")
    )
}

pub(super) fn expr_mentions_local(expr: &TExpr, target: LocalId) -> bool {
    match &expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } => *id == target,
        TExprKind::Set { id, value } => {
            *id == target || expr_mentions_local(value, target)
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            xs.iter().any(|x| expr_mentions_local(x, target))
        }
        TExprKind::List { elems, .. } => {
            elems.iter().any(|e| expr_mentions_local(e, target))
        }
        TExprKind::StructNew { fields, .. } => {
            fields.iter().any(|f| expr_mentions_local(f, target))
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            args.iter().any(|a| expr_mentions_local(a, target))
        }
        TExprKind::If {
            cond,
            then_br,
            else_br,
        }
        | TExprKind::Ternary {
            a: cond,
            b: then_br,
            c: else_br,
            ..
        } => {
            expr_mentions_local(cond, target)
                || expr_mentions_local(then_br, target)
                || expr_mentions_local(else_br, target)
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            expr_mentions_local(scrutinee, target)
                || arms.iter().any(|a| expr_mentions_local(&a.body, target))
                || fallback
                    .as_ref()
                    .is_some_and(|fb| expr_mentions_local(fb, target))
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Return(Some(e))
        | TExprKind::Unary { arg: e, .. }
        | TExprKind::CheckedConv { expr: e, .. }
        | TExprKind::Bitcast { expr: e, .. }
        | TExprKind::TotalConv { expr: e, .. }
        | TExprKind::EnumVariant {
            payload: Some(e), ..
        }
        | TExprKind::OptionSome(e)
        | TExprKind::ResultOk(e)
        | TExprKind::ResultErr(e)
        | TExprKind::WrapBrand { inner: e, .. }
        | TExprKind::UnwrapBrand(e)
        | TExprKind::Propagate { inner: e, .. }
        | TExprKind::BridgeS1Option(e)
        | TExprKind::BridgeS1Result(e) => expr_mentions_local(e, target),
        TExprKind::Carrier128New { lo: a, hi: b, .. }
        | TExprKind::StructWith {
            base: a, value: b, ..
        }
        | TExprKind::TupleWith {
            base: a, value: b, ..
        }
        | TExprKind::Carrier128With {
            base: a, value: b, ..
        }
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => expr_mentions_local(a, target) || expr_mentions_local(b, target),
        _ => false,
    }
}

pub(super) fn expr_uses_ctx(env: &GraphEnv, expr: &TExpr) -> bool {
    match &expr.kind {
        TExprKind::TopCall { .. }
        | TExprKind::NestedCall { .. }
        | TExprKind::SelfTailCall(_)
        | TExprKind::TopConstRef(_)
        | TExprKind::While { .. }
        | TExprKind::ForEach { .. } => true,
        TExprKind::Unary { op_sid, arg, .. } => {
            *op_sid == sid(DC_REQUEST_HOST_CAPABILITY_OP)
                || expr_uses_ctx(env, arg)
        }
        TExprKind::Binary {
            op_sid,
            left_ty,
            left,
            right,
            ..
        } => {
            if *op_sid == sid(DC_STAGEL_BUF_PUSH)
                || *op_sid == sid(DC_STAGEL_BUF_FILL)
                || *op_sid == sid(DC_STAGEL_BUF_EXTEND)
                || *op_sid == sid(DC_SEQ_CONCAT_OP)
                || *op_sid == sid(DC_SEQ_EXPLODE_OP)
                || *op_sid == sid(DC_SEQ_IMPLODE_OP)
            {
                return true;
            }
            if (*op_sid == sid(DC_EQ_OP) || *op_sid == sid(DC_NE_OP))
                && env.contains_ctb_list(left_ty)
            {
                return true;
            }
            expr_uses_ctx(env, left) || expr_uses_ctx(env, right)
        }
        TExprKind::Ternary { a, b, c, .. }
        | TExprKind::If {
            cond: a,
            then_br: b,
            else_br: c,
        } => {
            expr_uses_ctx(env, a)
                || expr_uses_ctx(env, b)
                || expr_uses_ctx(env, c)
        }
        TExprKind::Block(xs) | TExprKind::TupleNew(xs) => {
            xs.iter().any(|x| expr_uses_ctx(env, x))
        }
        TExprKind::List { elems, .. } => {
            elems.iter().any(|e| expr_uses_ctx(env, e))
        }
        TExprKind::StructNew { fields, .. } => {
            fields.iter().any(|f| expr_uses_ctx(env, f))
        }
        TExprKind::Carrier128New { lo: a, hi: b, .. }
        | TExprKind::StructWith {
            base: a, value: b, ..
        }
        | TExprKind::TupleWith {
            base: a, value: b, ..
        }
        | TExprKind::Carrier128With {
            base: a, value: b, ..
        } => expr_uses_ctx(env, a) || expr_uses_ctx(env, b),
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Set { value: e, .. }
        | TExprKind::Return(Some(e))
        | TExprKind::CheckedConv { expr: e, .. }
        | TExprKind::Bitcast { expr: e, .. }
        | TExprKind::TotalConv { expr: e, .. }
        | TExprKind::EnumVariant {
            payload: Some(e), ..
        }
        | TExprKind::OptionSome(e)
        | TExprKind::ResultOk(e)
        | TExprKind::ResultErr(e)
        | TExprKind::WrapBrand { inner: e, .. }
        | TExprKind::UnwrapBrand(e)
        | TExprKind::Propagate { inner: e, .. }
        | TExprKind::BridgeS1Option(e)
        | TExprKind::BridgeS1Result(e) => expr_uses_ctx(env, e),
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            expr_uses_ctx(env, scrutinee)
                || arms.iter().any(|a| expr_uses_ctx(env, &a.body))
                || fallback
                    .as_ref()
                    .is_some_and(|fb| expr_uses_ctx(env, fb))
        }
        _ => false,
    }
}

pub(super) fn expr_has_any_local_write(expr: &TExpr) -> bool {
    match &expr.kind {
        TExprKind::Set { .. }
        | TExprKind::SelfTailCall(_)
        | TExprKind::Return(_)
        | TExprKind::Break
        | TExprKind::Continue
        | TExprKind::Fault
        | TExprKind::Propagate { .. } => true,
        TExprKind::Unary { op_sid, arg, .. } => {
            *op_sid == sid(DC_STAGEL_BUF_FREEZE) || expr_has_any_local_write(arg)
        }
        TExprKind::Binary {
            op_sid,
            left,
            right,
            ..
        } => {
            *op_sid == sid(DC_STAGEL_BUF_PUSH)
                || *op_sid == sid(DC_STAGEL_BUF_EXTEND)
                || expr_has_any_local_write(left)
                || expr_has_any_local_write(right)
        }
        TExprKind::Ternary {
            op_sid, a, b, c, ..
        } => {
            *op_sid == sid(DC_STAGEL_BUF_SET)
                || *op_sid == sid(DC_TOTAL_BUF_SET_OP)
                || expr_has_any_local_write(a)
                || expr_has_any_local_write(b)
                || expr_has_any_local_write(c)
        }
        TExprKind::Block(xs) | TExprKind::TupleNew(xs) => {
            xs.iter().any(expr_has_any_local_write)
        }
        TExprKind::List { elems, .. } => {
            elems.iter().any(expr_has_any_local_write)
        }
        TExprKind::StructNew { fields, .. } => {
            fields.iter().any(expr_has_any_local_write)
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            args.iter().any(expr_has_any_local_write)
        }
        TExprKind::If {
            cond,
            then_br,
            else_br,
        } => {
            expr_has_any_local_write(cond)
                || expr_has_any_local_write(then_br)
                || expr_has_any_local_write(else_br)
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            expr_has_any_local_write(scrutinee)
                || arms.iter().any(|a| expr_has_any_local_write(&a.body))
                || fallback
                    .as_ref()
                    .is_some_and(|fb| expr_has_any_local_write(fb))
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::CheckedConv { expr: e, .. }
        | TExprKind::Bitcast { expr: e, .. }
        | TExprKind::TotalConv { expr: e, .. }
        | TExprKind::EnumVariant {
            payload: Some(e), ..
        }
        | TExprKind::OptionSome(e)
        | TExprKind::ResultOk(e)
        | TExprKind::ResultErr(e)
        | TExprKind::WrapBrand { inner: e, .. }
        | TExprKind::UnwrapBrand(e)
        | TExprKind::BridgeS1Option(e)
        | TExprKind::BridgeS1Result(e) => expr_has_any_local_write(e),
        TExprKind::Carrier128New { lo: a, hi: b, .. }
        | TExprKind::StructWith {
            base: a, value: b, ..
        }
        | TExprKind::TupleWith {
            base: a, value: b, ..
        }
        | TExprKind::Carrier128With {
            base: a, value: b, ..
        }
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        } => expr_has_any_local_write(a) || expr_has_any_local_write(b),
        _ => false,
    }
}

impl ExprEmitter<'_> {
    fn local_ident(&self, id: LocalId) -> Result<&str> {
        Ok(self
            .locals
            .get(id.0)
            .context("LocalId out of bounds in emitter")?
            .rust_ident
            .as_str())
    }

    pub(super) fn is_stack_local_buf_expr(&self, expr: &TExpr) -> Option<&str> {
        if let TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } = &expr.kind
            && let Some(info) = self.locals.get(id.0)
            && info.stack_local_buf
        {
            return Some(info.rust_ident.as_str());
        }
        None
    }

    pub(super) fn is_buf_ref_param_expr(&self, expr: &TExpr) -> Option<&str> {
        if let TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } = &expr.kind
            && let Some(info) = self.locals.get(id.0)
            && info.buf_ref_param
        {
            return Some(info.rust_ident.as_str());
        }
        None
    }

    fn emit_stack_local_buf_init(&self, rhs: &TExpr) -> Result<String> {
        match &rhs.kind {
            TExprKind::BufNew { elem_ty, cap } => {
                let et = self.env.format_rust_type(elem_ty, self.crate_bucket)?;
                let cc = self.emit_expr(cap)?;
                Ok(format!(
                    "ctb_wasm_substitute_rt::LocalBuf::<{et}>::with_capacity({cc})"
                ))
            }
            TExprKind::Binary {
                op_sid,
                left,
                right,
                ..
            } if *op_sid == sid(DC_STAGEL_BUF_FILL) => {
                let lc = self.emit_expr(left)?;
                let rc = self.emit_expr(right)?;
                Ok(format!(
                    "{{ let __fv = {lc}; let __fn = {rc}; ctx.v3_local_buf_fill(__fv, __fn)? }}"
                ))
            }
            _ => bail!("Unexpected initializer for stack LocalBuf"),
        }
    }

    pub(super) fn lookup_captured_outer_ident(&self, id: LocalId) -> Option<&str> {
        for nr in self.nested_routines {
            for (olid, oident, _) in &nr.captured_outer {
                if *olid == id {
                    return Some(oident.as_str());
                }
            }
        }
        None
    }

    /// Returns a direct conflict-free `&Ty` argument expression when `arg` can be
    /// borrowed across `later_args` without cloning or allocating a temporary.
    pub(super) fn can_inline_ref_arg(
        &self,
        arg: &TExpr,
        later_args: &[TExpr],
    ) -> Option<String> {
        match &arg.kind {
            TExprKind::Bytes(bytes) => Some(format_bytes_static_ref_code(bytes)),
            TExprKind::StringLit(chars) => {
                Some(format_string_static_ref_code(chars))
            }
            TExprKind::LocalRef {
                id,
                is_captured_outer: true,
                ..
            } => self.lookup_captured_outer_ident(*id).map(str::to_owned),
            TExprKind::LocalRef {
                id,
                is_captured_outer: false,
                ..
            } => {
                let info = self.locals.get(id.0)?;
                if info.is_ref_binding {
                    Some(info.rust_ident.clone())
                } else if !later_args
                    .iter()
                    .any(|la| expr_mentions_local(la, *id))
                {
                    Some(format!("&{}", info.rust_ident))
                } else {
                    None
                }
            }
            TExprKind::StructField {
                struct_gid,
                base,
                field_idx,
            } => {
                let sdef = self.env.structs.get(struct_gid)?;
                let fdef = sdef.fields.get(*field_idx)?;
                let base_place = match &base.kind {
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: true,
                        ..
                    } => {
                        let oident = self.lookup_captured_outer_ident(*id)?;
                        format!("(*{oident})")
                    }
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: false,
                        ..
                    } => {
                        let info = self.locals.get(id.0)?;
                        if info.is_ref_binding {
                            format!("(*{})", info.rust_ident)
                        } else if !later_args
                            .iter()
                            .any(|la| expr_mentions_local(la, *id))
                        {
                            info.rust_ident.clone()
                        } else {
                            return None;
                        }
                    }
                    _ => return None,
                };
                if sdef.is_inline_copy {
                    Some(format!("&({base_place}).{}", fdef.rust_ident))
                } else {
                    Some(format!("&({base_place}).0.{}", fdef.rust_ident))
                }
            }
            _ => None,
        }
    }

    fn emit_in_place_set_with_chain(
        &self,
        target_id: LocalId,
        value: &TExpr,
    ) -> Result<Option<String>> {
        enum WithStep<'e> {
            Struct {
                struct_gid: u128,
                field_idx: usize,
                val: &'e TExpr,
            },
            Tuple {
                arity: usize,
                index: usize,
                val: &'e TExpr,
            },
        }
        let mut steps = Vec::new();
        let mut cur = value;
        loop {
            match &cur.kind {
                TExprKind::StructWith {
                    struct_gid,
                    base,
                    field_idx,
                    value: v,
                } => {
                    if v.ty == RType::Never {
                        return Ok(None);
                    }
                    steps.push(WithStep::Struct {
                        struct_gid: *struct_gid,
                        field_idx: *field_idx,
                        val: v.as_ref(),
                    });
                    cur = base.as_ref();
                }
                TExprKind::TupleWith {
                    elem_tys,
                    base,
                    index,
                    value: v,
                } => {
                    if v.ty == RType::Never {
                        return Ok(None);
                    }
                    steps.push(WithStep::Tuple {
                        arity: elem_tys.len(),
                        index: *index,
                        val: v.as_ref(),
                    });
                    cur = base.as_ref();
                }
                _ => break,
            }
        }
        if steps.is_empty() {
            return Ok(None);
        }
        let TExprKind::LocalRef {
            id: base_id,
            is_captured_outer: false,
            ..
        } = &cur.kind
        else {
            return Ok(None);
        };
        if *base_id != target_id {
            return Ok(None);
        }
        steps.reverse();
        let name = self.local_ident(target_id)?;
        if steps.len() == 1
            && !self
                .locals
                .get(target_id.0)
                .is_some_and(|info| info.is_ref_binding)
            && let Some(WithStep::Struct {
                struct_gid,
                field_idx,
                val,
            }) = steps.first()
            && let TExprKind::Binary {
                op_sid,
                left,
                right,
                ..
            } = &val.kind
            && *op_sid == sid(DC_SEQ_CONCAT_OP)
            && right.ty != RType::Never
            && !expr_mentions_local(right, target_id)
            && let TExprKind::StructField {
                struct_gid: lgid,
                base: fbase,
                field_idx: lfidx,
            } = &left.kind
            && lgid == struct_gid
            && lfidx == field_idx
            && matches!(
                &fbase.kind,
                TExprKind::LocalRef {
                    id: fid,
                    is_captured_outer: false,
                    ..
                } if *fid == target_id
            )
        {
            let sdef = self
                .env
                .structs
                .get(struct_gid)
                .context("Missing struct in with-concat chain")?;
            let fdef = sdef
                .fields
                .get(*field_idx)
                .context("Missing struct field in with-concat chain")?;
            let rc = self.emit_expr_borrow_if_local(right)?;
            return if sdef.is_inline_copy {
                Ok(Some(format!(
                    "{{ let __cb = &({rc}); ctx.v3_concat_in_place(&mut {name}.{}, __cb)?; }}",
                    fdef.rust_ident
                )))
            } else {
                Ok(Some(format!(
                    "{{ let __cb = &({rc}); let __wm = std::sync::Arc::make_mut(&mut {name}.0); ctx.v3_concat_in_place(&mut __wm.{}, __cb)?; }}",
                    fdef.rust_ident
                )))
            };
        }
        let mut out = String::from("{ ");
        for (i, step) in steps.iter().enumerate() {
            let val_expr = match step {
                WithStep::Struct { val, .. } | WithStep::Tuple { val, .. } => *val,
            };
            let vc = self.emit_expr(val_expr)?;
            let _ = write!(out, "let __w{i} = {vc}; ");
        }
        // Group consecutive non-inline struct updates through a single `Arc::make_mut`!
        let first_non_inline_struct = match steps.first() {
            Some(WithStep::Struct { struct_gid, .. }) => self
                .env
                .structs
                .get(struct_gid)
                .is_some_and(|s| !s.is_inline_copy),
            _ => false,
        };
        if first_non_inline_struct {
            let _ = write!(
                out,
                "let __wm = std::sync::Arc::make_mut(&mut {name}.0); "
            );
            for (i, step) in steps.iter().enumerate() {
                let WithStep::Struct {
                    struct_gid,
                    field_idx,
                    ..
                } = step
                else {
                    bail!("Mixed struct/tuple with chain on same local");
                };
                let fdef = self
                    .env
                    .structs
                    .get(struct_gid)
                    .and_then(|s| s.fields.get(*field_idx))
                    .context("Missing struct field in with chain")?;
                let _ = write!(out, "__wm.{} = __w{i}; ", fdef.rust_ident);
            }
        } else {
            for (i, step) in steps.iter().enumerate() {
                match step {
                    WithStep::Struct {
                        struct_gid,
                        field_idx,
                        ..
                    } => {
                        let fdef = self
                            .env
                            .structs
                            .get(struct_gid)
                            .and_then(|s| s.fields.get(*field_idx))
                            .context("Missing inline struct field in with chain")?;
                        let _ = write!(out, "{name}.{} = __w{i}; ", fdef.rust_ident);
                    }
                    WithStep::Tuple { arity, index, .. } => {
                        let slot =
                            format_tuple_index_expr(name, *arity, *index, false);
                        let _ = write!(out, "{slot} = __w{i}; ");
                    }
                }
            }
        }
        out.push('}');
        Ok(Some(out))
    }

    fn try_inline_buf_ref_arg(
        &self,
        arg: &TExpr,
        other_args_mention_check: &[TExpr],
    ) -> Option<String> {
        match &arg.kind {
            TExprKind::LocalRef {
                id,
                is_captured_outer: true,
                ..
            } => {
                let oident = self.lookup_captured_outer_ident(*id)?;
                Some(format!("ctb_wasm_substitute_rt::BufRef::Shared({oident})"))
            }
            TExprKind::LocalRef {
                id,
                is_captured_outer: false,
                ..
            } => {
                if other_args_mention_check
                    .iter()
                    .any(|oa| expr_mentions_local(oa, *id))
                {
                    return None;
                }
                let info = self.locals.get(id.0)?;
                if info.stack_local_buf {
                    Some(format!(
                        "ctb_wasm_substitute_rt::BufRef::Stack(&mut {})",
                        info.rust_ident
                    ))
                } else if info.buf_ref_param {
                    Some(format!("{}.reborrow()", info.rust_ident))
                } else if info.is_ref_binding {
                    Some(format!(
                        "ctb_wasm_substitute_rt::BufRef::Shared({})",
                        info.rust_ident
                    ))
                } else {
                    Some(format!(
                        "ctb_wasm_substitute_rt::BufRef::Shared(&{})",
                        info.rust_ident
                    ))
                }
            }
            _ => None,
        }
    }

    fn emit_call_invocation(
        &self,
        callee_path: &str,
        prefix_args: Vec<String>,
        param_tys: &[RType],
        buf_ref_flags: &[bool],
        args: &[TExpr],
        force_hoist: bool,
    ) -> Result<String> {
        let any_ctx = force_hoist
            || args.iter().any(|a| expr_uses_ctx(self.env, a))
            || args.iter().any(expr_has_any_local_write);
        if !any_ctx {
            let mut inline_args = prefix_args.clone();
            let mut all_inline = true;
            for (i, (arg, pty)) in args.iter().zip(param_tys.iter()).enumerate() {
                // Reason for fallback: `i + 1 >= args.len()` yields an empty slice of later arguments.
                let later = args.get(i.saturating_add(1)..).unwrap_or(&[]);
                if buf_ref_flags.get(i) == Some(&true) {
                    if let Some(bc) = self.try_inline_buf_ref_arg(arg, later) {
                        inline_args.push(bc);
                    } else {
                        all_inline = false;
                        break;
                    }
                } else if self.env.is_ref_param_type(pty) {
                    if let Some(rc) = self.can_inline_ref_arg(arg, later) {
                        inline_args.push(rc);
                    } else {
                        all_inline = false;
                        break;
                    }
                } else {
                    inline_args.push(self.emit_expr(arg)?);
                }
            }
            if all_inline {
                return Ok(format!("{callee_path}({})?", inline_args.join(", ")));
            }
        }

        let mut stmts = String::from("{ ");
        let mut call_list = prefix_args;
        for (i, (arg, pty)) in args.iter().zip(param_tys.iter()).enumerate() {
            // Reason for fallback: `i + 1 >= args.len()` yields an empty slice of later arguments.
            let later = args.get(i.saturating_add(1)..).unwrap_or(&[]);
            if buf_ref_flags.get(i) == Some(&true) {
                if let Some(bc) = self.try_inline_buf_ref_arg(arg, later) {
                    call_list.push(bc);
                } else {
                    let ac = self.emit_expr(arg)?;
                    let _ = write!(stmts, "let __ca{i} = {ac}; ");
                    call_list.push(format!(
                        "ctb_wasm_substitute_rt::BufRef::Shared(&__ca{i})"
                    ));
                }
            } else if self.env.is_ref_param_type(pty) {
                if let Some(rc) = self.can_inline_ref_arg(arg, later) {
                    call_list.push(rc);
                } else {
                    let ac = self.emit_expr(arg)?;
                    let _ = write!(stmts, "let __ca{i} = {ac}; ");
                    call_list.push(format!("&__ca{i}"));
                }
            } else {
                let is_pure_trivial = match &arg.kind {
                    TExprKind::Bool(_)
                    | TExprKind::Int(_)
                    | TExprKind::DcLit(_)
                    | TExprKind::ErrorTag(_)
                    | TExprKind::OptionNone => true,
                    TExprKind::LocalRef {
                        is_captured_outer: true,
                        ..
                    } => true,
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: false,
                        ..
                    } => !later.iter().any(|la| expr_mentions_local(la, *id)),
                    _ => false,
                };
                if is_pure_trivial {
                    call_list.push(self.emit_expr(arg)?);
                } else {
                    let ac = self.emit_expr(arg)?;
                    let _ = write!(stmts, "let __ca{i} = {ac}; ");
                    call_list.push(format!("__ca{i}"));
                }
            }
        }
        let _ = write!(stmts, "{callee_path}({})? }}", call_list.join(", "));
        Ok(stmts)
    }

    fn format_default_value(&self, ty: &RType) -> Result<String> {
        match ty {
            RType::Void | RType::Never => Ok("()".to_owned()),
            RType::B => Ok("false".to_owned()),
            RType::U8 | RType::Error => Ok("0u8".to_owned()),
            RType::I32 => Ok("0i32".to_owned()),
            RType::U32 => Ok("0u32".to_owned()),
            RType::I64 => Ok("0i64".to_owned()),
            RType::U64 => Ok("0u64".to_owned()),
            RType::I128 => Ok("0i128".to_owned()),
            RType::U128 | RType::Dc => Ok("0u128".to_owned()),
            RType::Dcs | RType::S | RType::List(_) => {
                Ok("ctb_wasm_substitute_rt::CtbList::empty()".to_owned())
            }
            RType::Buf(_) => {
                Ok("ctb_wasm_substitute_rt::CtbBuf::default()".to_owned())
            }
            RType::Option(_) => Ok("std::option::Option::None".to_owned()),
            RType::Result(_) => Ok("std::result::Result::Err(0u8)".to_owned()),
            RType::Tuple(elems) => {
                let mut parts = Vec::with_capacity(elems.len());
                for e in elems {
                    parts.push(self.format_default_value(e)?);
                }
                Ok(format_tuple_ctor_expr(&parts))
            }
            RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                let sdef = self
                    .env
                    .structs
                    .get(gid)
                    .context("Unknown struct in default value")?;
                let spath = sdef.loc.format_from(self.crate_bucket);
                let mut fparts = Vec::with_capacity(sdef.fields.len());
                for f in &sdef.fields {
                    let dv = self.format_default_value(&f.ty)?;
                    fparts.push(format!("{}: {dv}", f.rust_ident));
                }
                if sdef.is_inline_copy {
                    Ok(format!("{spath} {{ {} }}", fparts.join(", ")))
                } else {
                    Ok(format!(
                        "{spath}(std::sync::Arc::new({spath}_Inner {{ {} }}))",
                        fparts.join(", ")
                    ))
                }
            }
            RType::Brand(gid) => {
                let bdef = self
                    .env
                    .brands
                    .get(gid)
                    .context("Unknown brand in default value")?;
                let bpath = bdef.loc.format_from(self.crate_bucket);
                let inner = self.format_default_value(&bdef.inner_ty)?;
                Ok(format!("{bpath}({inner})"))
            }
            RType::Enum(gid) => {
                let edef = self
                    .env
                    .enums
                    .get(gid)
                    .context("Unknown enum in default value")?;
                let epath = edef.loc.format_from(self.crate_bucket);
                let v0 = edef
                    .variants
                    .first()
                    .context("Empty enum in default value")?;
                match &v0.payload {
                    None => Ok(format!("{epath}::{}", v0.rust_ident)),
                    Some(pty) => {
                        let pv = self.format_default_value(pty)?;
                        if v0.boxed_arc {
                            Ok(format!(
                                "{epath}::{}(std::sync::Arc::new({pv}))",
                                v0.rust_ident
                            ))
                        } else {
                            Ok(format!("{epath}::{}({pv})", v0.rust_ident))
                        }
                    }
                }
            }
        }
    }

    fn emit_short_circuit_never_seq(
        &self,
        subs: &[&TExpr],
    ) -> Result<Option<String>> {
        let Some(first_idx) = subs.iter().position(|e| e.ty == RType::Never)
        else {
            return Ok(None);
        };
        let first_never = *subs
            .get(first_idx)
            .context("Never subexpression index out of bounds")?;
        if first_idx == 0 {
            return Ok(Some(self.emit_expr(first_never)?));
        }
        let mut out = String::from("{ ");
        for e in subs.iter().take(first_idx) {
            let ec = self.emit_expr(e)?;
            let _ = write!(out, "let _ = {ec}; ");
        }
        let nc = self.emit_expr(first_never)?;
        let _ = write!(out, "{nc} }}");
        Ok(Some(out))
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Complete safe-Rust expression codegen across all StageL/StageR TExprKind variants"
    )]
    pub(super) fn emit_expr(&self, expr: &TExpr) -> Result<String> {
        if expr.ty == RType::Never {
            let short_opt = match &expr.kind {
                TExprKind::List { elems, .. } | TExprKind::TupleNew(elems) => {
                    let refs: Vec<&TExpr> = elems.iter().collect();
                    self.emit_short_circuit_never_seq(&refs)?
                }
                TExprKind::StructNew { fields, .. } => {
                    let refs: Vec<&TExpr> = fields.iter().collect();
                    self.emit_short_circuit_never_seq(&refs)?
                }
                TExprKind::Carrier128New { lo: a, hi: b, .. }
                | TExprKind::StructWith {
                    base: a, value: b, ..
                }
                | TExprKind::TupleWith {
                    base: a, value: b, ..
                }
                | TExprKind::Carrier128With {
                    base: a, value: b, ..
                }
                | TExprKind::Binary {
                    left: a, right: b, ..
                } => self.emit_short_circuit_never_seq(&[a.as_ref(), b.as_ref()])?,
                TExprKind::Ternary { a, b, c, .. } => self
                    .emit_short_circuit_never_seq(&[
                        a.as_ref(),
                        b.as_ref(),
                        c.as_ref(),
                    ])?,
                TExprKind::StructField { base: e, .. }
                | TExprKind::TupleField { base: e, .. }
                | TExprKind::Carrier128Field { base: e, .. }
                | TExprKind::BufNew { cap: e, .. }
                | TExprKind::Let { init: Some(e), .. }
                | TExprKind::Const { value: e, .. }
                | TExprKind::Set { value: e, .. }
                | TExprKind::Unary { arg: e, .. }
                | TExprKind::CheckedConv { expr: e, .. }
                | TExprKind::Bitcast { expr: e, .. }
                | TExprKind::TotalConv { expr: e, .. }
                | TExprKind::EnumVariant {
                    payload: Some(e), ..
                }
                | TExprKind::OptionSome(e)
                | TExprKind::ResultOk(e)
                | TExprKind::ResultErr(e)
                | TExprKind::WrapBrand { inner: e, .. }
                | TExprKind::UnwrapBrand(e)
                | TExprKind::Propagate { inner: e, .. }
                | TExprKind::BridgeS1Option(e)
                | TExprKind::BridgeS1Result(e) => {
                    self.emit_short_circuit_never_seq(&[e.as_ref()])?
                }
                TExprKind::SelfTailCall(args)
                | TExprKind::TopCall { args, .. }
                | TExprKind::NestedCall { args, .. } => {
                    let refs: Vec<&TExpr> = args.iter().collect();
                    self.emit_short_circuit_never_seq(&refs)?
                }
                _ => None,
            };
            if let Some(code) = short_opt {
                return Ok(code);
            }
        }

        match &expr.kind {
            TExprKind::Bool(v) => Ok(if *v { "true" } else { "false" }.to_owned()),
            TExprKind::Int(lit) => match lit {
                IntLitValue::U8(v) => Ok(format!("{v}u8")),
                IntLitValue::I32(v) => Ok(format!("{v}i32")),
                IntLitValue::U32(v) => Ok(format!("{v}u32")),
                IntLitValue::I64(v) => Ok(format!("{v}i64")),
                IntLitValue::U64(v) => Ok(format!("{v}u64")),
                IntLitValue::I128(v) => Ok(format!("{v}i128")),
                IntLitValue::U128(v) => Ok(format!("{v}u128")),
                IntLitValue::BigInt { is_neg, limbs } => {
                    let bgid = self
                        .env
                        .std_targets
                        .bigint_struct_gid
                        .context("Missing bigInt struct gid")?;
                    let bdef = self
                        .env
                        .structs
                        .get(&bgid)
                        .context("Missing bigInt struct def")?;
                    let spath = bdef.loc.format_from(self.crate_bucket);
                    let list_code = if limbs.is_empty() {
                        "ctb_wasm_substitute_rt::CtbList::empty()".to_owned()
                    } else {
                        let ls: Vec<String> =
                            limbs.iter().map(|l| format!("{l}u32")).collect();
                        format!(
                            "ctb_wasm_substitute_rt::CtbList::from_vec(std::vec![{}])",
                            ls.join(", ")
                        )
                    };
                    if bdef.is_inline_copy {
                        Ok(format!(
                            "{spath} {{ f0: {is_neg}, f1: {list_code} }}"
                        ))
                    } else {
                        Ok(format!(
                            "{spath}(std::sync::Arc::new({spath}_Inner {{ f0: {is_neg}, f1: {list_code} }}))"
                        ))
                    }
                }
            },
            TExprKind::Bytes(bytes) => {
                if bytes.is_empty() {
                    Ok("ctb_wasm_substitute_rt::CtbList::empty()".to_owned())
                } else {
                    Ok(format!("{}.clone()", format_bytes_static_ref_code(bytes)))
                }
            }
            TExprKind::StringLit(chars) => {
                if chars.is_empty() {
                    Ok("ctb_wasm_substitute_rt::CtbList::empty()".to_owned())
                } else {
                    Ok(format!(
                        "{}.clone()",
                        format_string_static_ref_code(chars)
                    ))
                }
            }
            TExprKind::DcLit(dc_val) => Ok(format!("{dc_val}u128")),
            TExprKind::ErrorTag(tag) => Ok(format!("{tag}u8")),
            TExprKind::List { elem_ty, elems } => {
                if elems.is_empty() {
                    let et = self.env.format_rust_type(elem_ty, self.crate_bucket)?;
                    Ok(format!(
                        "ctb_wasm_substitute_rt::CtbList::<{et}>::empty()"
                    ))
                } else {
                    let mut parts = Vec::with_capacity(elems.len());
                    for e in elems {
                        parts.push(self.emit_expr(e)?);
                    }
                    Ok(format!(
                        "ctb_wasm_substitute_rt::CtbList::from_vec(std::vec![{}])",
                        parts.join(", ")
                    ))
                }
            }
            TExprKind::TupleNew(elems) => {
                let mut parts = Vec::with_capacity(elems.len());
                for e in elems {
                    parts.push(self.emit_expr(e)?);
                }
                Ok(format_tuple_ctor_expr(&parts))
            }
            TExprKind::StructNew { struct_gid, fields } => {
                let sdef = self
                    .env
                    .structs
                    .get(struct_gid)
                    .context("Missing struct in StructNew")?;
                let spath = sdef.loc.format_from(self.crate_bucket);
                let mut fparts = Vec::with_capacity(fields.len());
                for (fexpr, fdef) in fields.iter().zip(sdef.fields.iter()) {
                    let code = self.emit_expr(fexpr)?;
                    fparts.push(format!("{}: {code}", fdef.rust_ident));
                }
                if sdef.is_inline_copy {
                    Ok(format!("{spath} {{ {} }}", fparts.join(", ")))
                } else {
                    Ok(format!(
                        "{spath}(std::sync::Arc::new({spath}_Inner {{ {} }}))",
                        fparts.join(", ")
                    ))
                }
            }
            TExprKind::Carrier128New { lo, hi, signed } => {
                let lo_c = self.emit_expr(lo)?;
                let hi_c = self.emit_expr(hi)?;
                if *signed {
                    Ok(format!(
                        "ctb_wasm_substitute_rt::i128_from_limbs({lo_c}, {hi_c})"
                    ))
                } else {
                    Ok(format!(
                        "ctb_wasm_substitute_rt::u128_from_limbs({lo_c}, {hi_c})"
                    ))
                }
            }
            TExprKind::StructField {
                struct_gid,
                base,
                field_idx,
            } => {
                let sdef = self
                    .env
                    .structs
                    .get(struct_gid)
                    .context("Missing struct in StructField")?;
                let fdef = sdef
                    .fields
                    .get(*field_idx)
                    .context("Field index out of bounds")?;
                let bc = self.emit_expr_borrow_if_local(base)?;
                let field_copy = self.env.is_copy_type(&fdef.ty);
                if sdef.is_inline_copy {
                    Ok(format!("({bc}).{}", fdef.rust_ident))
                } else if field_copy {
                    Ok(format!("({bc}).0.{}", fdef.rust_ident))
                } else {
                    Ok(format!("({bc}).0.{}.clone()", fdef.rust_ident))
                }
            }
            TExprKind::TupleField { arity, base, index } => {
                let bc = self.emit_expr_borrow_if_local(base)?;
                let field_copy = self.env.is_copy_type(&expr.ty);
                let raw = format_tuple_index_expr(&bc, *arity, *index, false);
                if field_copy {
                    Ok(raw)
                } else {
                    Ok(format!("{raw}.clone()"))
                }
            }
            TExprKind::Carrier128Field { base, index } => {
                let bc = self.emit_expr(base)?;
                let is_signed = base.ty == RType::I128;
                let fn_name = match (is_signed, *index == 0) {
                    (false, true) => "u128_lo",
                    (false, false) => "u128_hi",
                    (true, true) => "i128_lo",
                    (true, false) => "i128_hi",
                };
                Ok(format!("ctb_wasm_substitute_rt::{fn_name}({bc})"))
            }
            TExprKind::StructWith {
                struct_gid,
                base,
                field_idx,
                value,
            } => {
                let sdef = self
                    .env
                    .structs
                    .get(struct_gid)
                    .context("Missing struct in StructWith")?;
                let fdef = sdef
                    .fields
                    .get(*field_idx)
                    .context("Field index out of bounds")?;
                if let TExprKind::LocalRef {
                    id: base_id,
                    is_captured_outer: false,
                    ..
                } = &base.kind
                    && let Some(binfo) = self.locals.get(base_id.0)
                    && !binfo.is_ref_binding
                    && let TExprKind::Binary {
                        op_sid,
                        left,
                        right,
                        ..
                    } = &value.kind
                    && *op_sid == sid(DC_SEQ_CONCAT_OP)
                    && right.ty != RType::Never
                    && !expr_mentions_local(right, *base_id)
                    && let TExprKind::StructField {
                        struct_gid: lgid,
                        base: fbase,
                        field_idx: lfidx,
                    } = &left.kind
                    && lgid == struct_gid
                    && lfidx == field_idx
                    && matches!(
                        &fbase.kind,
                        TExprKind::LocalRef {
                            id: fid,
                            is_captured_outer: false,
                            move_last_use: true,
                        } if *fid == *base_id
                    )
                {
                    let rc = self.emit_expr_borrow_if_local(right)?;
                    let ident = &binfo.rust_ident;
                    return if sdef.is_inline_copy {
                        Ok(format!(
                            "{{ let __cb = &({rc}); let mut __s = {ident}; ctx.v3_concat_in_place(&mut __s.{}, __cb)?; __s }}",
                            fdef.rust_ident
                        ))
                    } else {
                        Ok(format!(
                            "{{ let __cb = &({rc}); let mut __s = {ident}; ctx.v3_concat_in_place(&mut std::sync::Arc::make_mut(&mut __s.0).{}, __cb)?; __s }}",
                            fdef.rust_ident
                        ))
                    };
                }
                let bc = self.emit_expr(base)?;
                let vc = self.emit_expr(value)?;
                if sdef.is_inline_copy {
                    Ok(format!(
                        "{{ let mut __s = {bc}; let __v = {vc}; __s.{} = __v; __s }}",
                        fdef.rust_ident
                    ))
                } else {
                    Ok(format!(
                        "{{ let mut __s = {bc}; let __v = {vc}; std::sync::Arc::make_mut(&mut __s.0).{} = __v; __s }}",
                        fdef.rust_ident
                    ))
                }
            }
            TExprKind::TupleWith {
                elem_tys,
                base,
                index,
                value,
            } => {
                let bc = self.emit_expr(base)?;
                let vc = self.emit_expr(value)?;
                let slot = format_tuple_index_expr("__t", elem_tys.len(), *index, false);
                Ok(format!(
                    "{{ let mut __t = {bc}; let __v = {vc}; {slot} = __v; __t }}"
                ))
            }
            TExprKind::Carrier128With {
                base,
                index,
                value,
                signed,
            } => {
                let bc = self.emit_expr(base)?;
                let vc = self.emit_expr(value)?;
                let fn_name = match (*signed, *index == 0) {
                    (false, true) => "u128_with_lo",
                    (false, false) => "u128_with_hi",
                    (true, true) => "i128_with_lo",
                    (true, false) => "i128_with_hi",
                };
                Ok(format!("ctb_wasm_substitute_rt::{fn_name}({bc}, {vc})"))
            }
            TExprKind::BufNew { elem_ty, cap } => {
                let et = self.env.format_rust_type(elem_ty, self.crate_bucket)?;
                let cc = self.emit_expr(cap)?;
                Ok(format!(
                    "ctb_wasm_substitute_rt::CtbBuf::<{et}>::with_capacity({cc})"
                ))
            }
            TExprKind::LocalRef {
                id,
                is_captured_outer,
                move_last_use,
            } => {
                if *is_captured_outer {
                    for nr in self.nested_routines {
                        for (olid, oident, oty) in &nr.captured_outer {
                            if olid == id {
                                return Ok(if self.env.is_copy_type(oty) {
                                    format!("(*{oident})")
                                } else {
                                    format!("(*{oident}).clone()")
                                });
                            }
                        }
                    }
                }
                let info = self
                    .locals
                    .get(id.0)
                    .context("LocalId out of bounds")?;
                if info.is_ref_binding {
                    Ok(format!("(*{}).clone()", info.rust_ident))
                } else if self.env.is_copy_type(&info.ty) || *move_last_use {
                    Ok(info.rust_ident.clone())
                } else {
                    Ok(format!("{}.clone()", info.rust_ident))
                }
            }
            TExprKind::TopConstRef(cgid) => {
                let cdef = self
                    .env
                    .consts
                    .get(cgid)
                    .context("Missing TopConstRef")?;
                Ok(format!("{}(ctx)?", cdef.loc.format_from(self.crate_bucket)))
            }
            TExprKind::Let { id, init } => {
                let info =
                    self.locals.get(id.0).context("Let LocalId out of bounds")?;
                let ty_str = self.env.format_local_rust_type(
                    &info.ty,
                    info.stack_local_buf,
                    self.crate_bucket,
                )?;
                let rhs = if info.stack_local_buf {
                    match init {
                        Some(e) => self.emit_stack_local_buf_init(e)?,
                        None => {
                            "ctb_wasm_substitute_rt::LocalBuf::default()".to_owned()
                        }
                    }
                } else {
                    match init {
                        Some(e) => self.emit_expr(e)?,
                        None => self.format_default_value(&info.ty)?,
                    }
                };
                Ok(format!("let mut {}: {ty_str} = {rhs}", info.rust_ident))
            }
            TExprKind::Const { id, value } => {
                let info = self
                    .locals
                    .get(id.0)
                    .context("Const LocalId out of bounds")?;
                let mut_kw = if info.is_mut { "mut " } else { "" };
                let ty_str = self.env.format_local_rust_type(
                    &info.ty,
                    info.stack_local_buf,
                    self.crate_bucket,
                )?;
                let rhs = if info.stack_local_buf {
                    self.emit_stack_local_buf_init(value)?
                } else {
                    self.emit_expr(value)?
                };
                Ok(format!("let {mut_kw}{}: {ty_str} = {rhs}", info.rust_ident))
            }
            TExprKind::Set { id, value } => {
                let info =
                    self.locals.get(id.0).context("Set LocalId out of bounds")?;
                if info.stack_local_buf {
                    let rhs = self.emit_stack_local_buf_init(value)?;
                    return Ok(format!("{} = {rhs}", info.rust_ident));
                }
                if !info.is_ref_binding
                    && let TExprKind::Binary {
                        op_sid,
                        left,
                        right,
                        ..
                    } = &value.kind
                    && *op_sid == sid(DC_SEQ_CONCAT_OP)
                    && right.ty != RType::Never
                    && !expr_mentions_local(right, *id)
                    && matches!(
                        &left.kind,
                        TExprKind::LocalRef {
                            id: lid,
                            is_captured_outer: false,
                            ..
                        } if *lid == *id
                    )
                {
                    let rc = self.emit_expr_borrow_if_local(right)?;
                    return Ok(format!(
                        "{{ let __cb = &({rc}); ctx.v3_concat_in_place(&mut {}, __cb)?; }}",
                        info.rust_ident
                    ));
                }
                if let Some(in_place) =
                    self.emit_in_place_set_with_chain(*id, value)?
                {
                    return Ok(in_place);
                }
                let rhs = self.emit_expr(value)?;
                Ok(format!("{} = {rhs}", info.rust_ident))
            }
            TExprKind::NestedRoutineDef(_) => Ok("()".to_owned()),
            TExprKind::SelfTailCall(args) => {
                let mut binds = Vec::with_capacity(args.len());
                let mut assigns = Vec::with_capacity(args.len());
                for (i, (a, &pid)) in
                    args.iter().zip(self.param_ids.iter()).enumerate()
                {
                    let ac = self.emit_expr(a)?;
                    let pname = self.local_ident(pid)?;
                    binds.push(format!("let __tail_a{i} = {ac};"));
                    assigns.push(format!("{pname} = __tail_a{i};"));
                }
                Ok(format!(
                    "{{ {} {} continue 'ctb_tail; }}",
                    binds.join(" "),
                    assigns.join(" ")
                ))
            }
            TExprKind::TopCall {
                callee_gid,
                args,
                in_tail_pos,
            } => {
                let rdef = self
                    .env
                    .routines
                    .get(callee_gid)
                    .context("Missing callee in TopCall")?;

                // If we are inside an `_scc_step` and this is a tail call to a
                // routine in the SAME mutual tail-call SCC, return `SlStep::Tail`!
                if *in_tail_pos
                    && self.return_mode == ReturnMode::SccStep
                    && let Some(grp) = self.scc_group
                    && grp.members.contains(callee_gid)
                {
                    let gidx = grp.group_idx;
                    let slug = dc_gid_slug(*callee_gid);
                    let mut vals = Vec::with_capacity(args.len());
                    for a in args {
                        vals.push(self.emit_expr(a)?);
                    }
                    return Ok(format!(
                        "return std::result::Result::Ok(ctb_wasm_substitute_rt::SlStep::Tail(crate::__tail_sccs::SccCont_{gidx}::M_{slug}({})))",
                        vals.join(", ")
                    ));
                }

                let param_tys: Vec<RType> =
                    rdef.params.iter().map(|(_, t)| t.clone()).collect();
                // Reason for fallback: `buf_ref_param_map` is sparse and only records routines
                // with at least one `&mut Vec<T>` promoted `buf/T` parameter; omitted routines
                // pass all parameters by standard ABI (`&[]`).
                let buf_flags: &[bool] = self
                    .buf_ref_param_map
                    .get(callee_gid)
                    .map_or(&[], Vec::as_slice);
                let path = rdef.loc.format_from(self.crate_bucket);
                self.emit_call_invocation(
                    &path,
                    vec!["ctx".to_owned()],
                    &param_tys,
                    buf_flags,
                    args,
                    false,
                )
            }
            TExprKind::NestedCall { nested_id, args } => {
                let nr = self
                    .nested_routines
                    .iter()
                    .find(|n| n.id == *nested_id)
                    .context("Missing NestedRoutineId in emitter")?;
                let mut prefix = vec!["ctx".to_owned()];
                let mut force_hoist = false;
                for (olid, cap_ident, _) in &nr.captured_outer {
                    let already_ref = if let Some(local_info) =
                        self.locals.get(olid.0)
                        && local_info.rust_ident == *cap_ident
                    {
                        if args.iter().any(|a| {
                            expr_mutates_local(
                                self.param_ids,
                                self.locals,
                                a,
                                *olid,
                            )
                        }) {
                            force_hoist = true;
                        }
                        local_info.is_ref_binding
                    } else {
                        true
                    };
                    if already_ref {
                        prefix.push(cap_ident.clone());
                    } else {
                        prefix.push(format!("&{cap_ident}"));
                    }
                }
                let mut param_tys = Vec::with_capacity(nr.params.len());
                let mut buf_flags = Vec::with_capacity(nr.params.len());
                for &pid in &nr.params {
                    let pinfo = nr
                        .locals
                        .get(pid.0)
                        .context("Nested param LocalId out of bounds")?;
                    param_tys.push(pinfo.ty.clone());
                    buf_flags.push(pinfo.buf_ref_param);
                }
                self.emit_call_invocation(
                    &nr.rust_ident,
                    prefix,
                    &param_tys,
                    &buf_flags,
                    args,
                    force_hoist,
                )
            }
            TExprKind::Block(stmts) => {
                if stmts.is_empty() {
                    return Ok("()".to_owned());
                }
                // Reason for fallback: blocks without an early diverging Never statement emit all stmts.len() statements.
                let eff_len = stmts
                    .iter()
                    .position(|s| s.ty == RType::Never)
                    .map_or(stmts.len(), |idx| idx.saturating_add(1));
                let mut out = String::from("{\n");
                let last = eff_len.saturating_sub(1);
                for (i, s) in stmts.iter().take(eff_len).enumerate() {
                    let sc = self.emit_expr(s)?;
                    if i < last {
                        let _ = writeln!(out, "        {sc};");
                    } else if s.ty != RType::Never
                        && matches!(
                            s.kind,
                            TExprKind::Let { .. }
                                | TExprKind::Const { .. }
                                | TExprKind::Set { .. }
                        )
                    {
                        let _ = writeln!(out, "        {sc};\n        ()");
                    } else {
                        let _ = writeln!(out, "        {sc}");
                    }
                }
                out.push_str("    }");
                Ok(out)
            }
            TExprKind::If {
                cond,
                then_br,
                else_br,
            } => {
                if cond.ty == RType::Never {
                    return self.emit_expr(cond);
                }
                let cc = self.emit_expr(cond)?;
                let tc = self.emit_expr(then_br)?;
                let ec = self.emit_expr(else_br)?;
                Ok(format!("if {cc} {{\n        {tc}\n    }} else {{\n        {ec}\n    }}"))
            }
            TExprKind::While { cond, body } => {
                // Exact V3 loop-header checkpoint BEFORE condition evaluation!
                let cc = self.emit_expr(cond)?;
                let bc = self.emit_expr(body)?;
                if bc.len() > 120 {
                    Ok(format!(
                        "loop {{\n        ctx.deduct_1()?;\n        if !({cc}) {{ break; }}\n        {{ {bc}; }}\n    }}"
                    ))
                } else {
                    Ok(format!(
                        "loop {{ ctx.deduct_1()?; if !({cc}) {{ break; }} {{ {bc}; }} }}"
                    ))
                }
            }
            TExprKind::ForEach {
                elem_local,
                list,
                body,
            } => {
                // Exact V3 loop-header checkpoint BEFORE `idx >= len` exit check!
                let lc = match &list.kind {
                    TExprKind::Bytes(bytes) => format_bytes_static_ref_code(bytes),
                    TExprKind::StringLit(chars) => {
                        format_string_static_ref_code(chars)
                    }
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: true,
                        ..
                    } => self
                        .lookup_captured_outer_ident(*id)
                        .map(str::to_owned)
                        .unwrap_or_else(|| "()".to_owned()), // Reason for fallback: captured outer IDs are always registered in nested_routines.
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: false,
                        move_last_use: false,
                    } => {
                        let info = self
                            .locals
                            .get(id.0)
                            .context("ForEach list LocalId out of bounds")?;
                        if info.is_ref_binding {
                            info.rust_ident.clone()
                        } else if !expr_mutates_local(
                            self.param_ids,
                            self.locals,
                            body,
                            *id,
                        ) {
                            format!("&{}", info.rust_ident)
                        } else {
                            self.emit_expr(list)?
                        }
                    }
                    _ => self.emit_expr(list)?,
                };
                let elem_info = self
                    .locals
                    .get(elem_local.0)
                    .context("ForEach elem LocalId out of bounds")?;
                let elem_copy = self.env.is_copy_type(&elem_info.ty);
                let bc = self.emit_expr(body)?;
                let bind_elem = if elem_copy {
                    format!("let {} = *__fe_ref;", elem_info.rust_ident)
                } else {
                    format!("let {} = __fe_ref.clone();", elem_info.rust_ident)
                };
                if bc.len() > 120 {
                    Ok(format!(
                        "{{ let __fe_list = {lc}; let mut __fe_idx: usize = 0;\n    loop {{\n        ctx.deduct_1()?;\n        let std::option::Option::Some(__fe_ref) = __fe_list.as_slice().get(__fe_idx) else {{ break; }};\n        {bind_elem} __fe_idx = __fe_idx.wrapping_add(1);\n        {{ {bc}; }}\n    }} }}"
                    ))
                } else {
                    Ok(format!(
                        "{{ let __fe_list = {lc}; let mut __fe_idx: usize = 0; loop {{ ctx.deduct_1()?; let std::option::Option::Some(__fe_ref) = __fe_list.as_slice().get(__fe_idx) else {{ break; }}; {bind_elem} __fe_idx = __fe_idx.wrapping_add(1); {{ {bc}; }} }} }}"
                    ))
                }
            }
            TExprKind::Break => Ok("break".to_owned()),
            TExprKind::Continue => Ok("continue".to_owned()),
            TExprKind::Return(val) => {
                let ret_val = match val {
                    Some(e) => self.emit_expr(e)?,
                    None => "()".to_owned(),
                };
                match self.return_mode {
                    ReturnMode::Direct => {
                        if self.needs_exit_call {
                            Ok(format!("return ctb_wasm_substitute_rt::v3_ret({ret_val}, ctx)"))
                        } else {
                            Ok(format!("return std::result::Result::Ok({ret_val})"))
                        }
                    }
                    ReturnMode::SccStep => Ok(format!(
                        "return std::result::Result::Ok(ctb_wasm_substitute_rt::SlStep::Done({ret_val}))"
                    )),
                }
            }
            TExprKind::Fault => {
                Ok("return std::result::Result::Err(ctb_wasm_substitute_rt::WasmTrap::Unreachable)".to_owned())
            }
            TExprKind::Nop => Ok("()".to_owned()),
            TExprKind::Unary {
                op_sid,
                arg_ty,
                arg,
            } => self.emit_unary(*op_sid, arg_ty, arg),
            TExprKind::Binary {
                op_sid,
                left_ty,
                right_ty,
                left,
                right,
            } => self.emit_binary(*op_sid, left_ty, right_ty, left, right),
            TExprKind::Ternary {
                op_sid,
                a_ty,
                a,
                b,
                c,
            } => self.emit_ternary(*op_sid, a_ty, a, b, c),
            TExprKind::CheckedConv {
                src_ty,
                dst_ty,
                expr: inner,
            } => {
                let ic = self.emit_expr(inner)?;
                emit_checked_conv_code(src_ty, dst_ty, &ic)
            }
            TExprKind::Bitcast {
                src_ty,
                dst_ty,
                expr: inner,
            } => {
                let ic = self.emit_expr(inner)?;
                emit_bitcast_code(src_ty, dst_ty, &ic)
            }
            TExprKind::TotalConv {
                src_ty,
                dst_ty,
                widening,
                expr: inner,
            } => {
                let ic = self.emit_expr(inner)?;
                emit_total_conv_code(src_ty, dst_ty, *widening, &ic)
            }
            TExprKind::EnumVariant {
                enum_gid,
                variant_idx,
                boxed_arc,
                payload,
            } => {
                let edef = self
                    .env
                    .enums
                    .get(enum_gid)
                    .context("Missing enum in EnumVariant")?;
                let vdef = edef
                    .variants
                    .get(*variant_idx)
                    .context("Variant index out of bounds")?;
                let epath = edef.loc.format_from(self.crate_bucket);
                match payload {
                    None => Ok(format!("{epath}::{}", vdef.rust_ident)),
                    Some(p) => {
                        let pc = self.emit_expr(p)?;
                        if *boxed_arc {
                            Ok(format!(
                                "{epath}::{}(std::sync::Arc::new({pc}))",
                                vdef.rust_ident
                            ))
                        } else {
                            Ok(format!("{epath}::{}({pc})", vdef.rust_ident))
                        }
                    }
                }
            }
            TExprKind::OptionNone => Ok("std::option::Option::None".to_owned()),
            TExprKind::OptionSome(v) => {
                let vc = self.emit_expr(v)?;
                Ok(format!("std::option::Option::Some({vc})"))
            }
            TExprKind::ResultOk(v) => {
                let vc = self.emit_expr(v)?;
                Ok(format!("std::result::Result::Ok({vc})"))
            }
            TExprKind::ResultErr(e) => {
                let ec = self.emit_expr(e)?;
                Ok(format!("std::result::Result::Err({ec})"))
            }
            TExprKind::WrapBrand { brand_gid, inner } => {
                let bdef = self
                    .env
                    .brands
                    .get(brand_gid)
                    .context("Missing brand in WrapBrand")?;
                let bpath = bdef.loc.format_from(self.crate_bucket);
                let ic = self.emit_expr(inner)?;
                Ok(format!("{bpath}({ic})"))
            }
            TExprKind::UnwrapBrand(inner) => {
                let ic = self.emit_expr(inner)?;
                Ok(format!("({ic}).0"))
            }
            TExprKind::Match {
                domain,
                scrutinee,
                arms,
                fallback,
                borrow_scrutinee,
            } => self.emit_match(
                domain,
                scrutinee,
                arms,
                fallback.as_deref(),
                *borrow_scrutinee,
            ),
            TExprKind::Propagate {
                src_is_option,
                fn_ret_is_option,
                inner,
            } => {
                let ic = self.emit_expr(inner)?;
                let wrap_early = |rv: &str| -> String {
                    match self.return_mode {
                        ReturnMode::Direct => {
                            if self.needs_exit_call {
                                format!("return ctb_wasm_substitute_rt::v3_ret({rv}, ctx)")
                            } else {
                                format!("return std::result::Result::Ok({rv})")
                            }
                        }
                        ReturnMode::SccStep => format!(
                            "return std::result::Result::Ok(ctb_wasm_substitute_rt::SlStep::Done({rv}))"
                        ),
                    }
                };
                if *src_is_option {
                    let early = if *fn_ret_is_option {
                        wrap_early("std::option::Option::None")
                    } else {
                        wrap_early("std::result::Result::Err(7u8)")
                    };
                    Ok(format!(
                        "match {ic} {{ std::option::Option::Some(__pv) => __pv, std::option::Option::None => {early} }}"
                    ))
                } else {
                    let early = wrap_early("std::result::Result::Err(__pe)");
                    Ok(format!(
                        "match {ic} {{ std::result::Result::Ok(__pv) => __pv, std::result::Result::Err(__pe) => {early} }}"
                    ))
                }
            }
            TExprKind::BridgeS1Option(inner) => {
                let ic = self.emit_expr(inner)?;
                Ok(format!(
                    "{{ let __s1 = {ic}; if __s1.0 {{ std::option::Option::Some(__s1.1) }} else {{ std::option::Option::None }} }}"
                ))
            }
            TExprKind::BridgeS1Result(inner) => {
                let ic = self.emit_expr(inner)?;
                Ok(format!(
                    "{{ let __s1 = {ic}; if __s1.0 {{ std::result::Result::Ok(__s1.1) }} else {{ std::result::Result::Err(__s1.2) }} }}"
                ))
            }
        }
    }
}
