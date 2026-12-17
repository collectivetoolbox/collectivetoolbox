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

//! Outer-capture, stack-local buffer escape, match-borrow, and reverse-CFG liveness analyses.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

use self::liveness as _;

pub(super) fn collect_captured_outer_refs(expr: &TExpr, out: &mut BTreeSet<LocalId>) {
    match &expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: true,
            ..
        } => {
            out.insert(*id);
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                collect_captured_outer_refs(x, out);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                collect_captured_outer_refs(e, out);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                collect_captured_outer_refs(f, out);
            }
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            for a in args {
                collect_captured_outer_refs(a, out);
            }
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
            collect_captured_outer_refs(cond, out);
            collect_captured_outer_refs(then_br, out);
            collect_captured_outer_refs(else_br, out);
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            collect_captured_outer_refs(scrutinee, out);
            for arm in arms {
                collect_captured_outer_refs(&arm.body, out);
            }
            if let Some(fb) = fallback {
                collect_captured_outer_refs(fb, out);
            }
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Set { value: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            collect_captured_outer_refs(e, out);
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            collect_captured_outer_refs(a, out);
            collect_captured_outer_refs(b, out);
        }
        _ => {}
    }
}

/// Runs stack `LocalBuf<T>` escape analysis, immutable `&Ty` parameter marking,
/// reverse-liveness last-use move annotation, and borrowed `match` cascade
/// annotation on a typechecked routine or top-level constant body.
pub(super) fn finalize_routine_local_optimizations(
    env: &GraphEnv,
    param_ids: &[LocalId],
    locals: &mut [LocalInfo],
    root: &mut TExpr,
) {
    annotate_stack_local_bufs(param_ids, locals, root);
    for &pid in param_ids {
        if let Some(info) = locals.get_mut(pid.0)
            && !info.is_mut
            && env.is_ref_param_type(&info.ty)
        {
            info.is_ref_binding = true;
        }
    }
    annotate_last_use_moves(env, locals, root);
    annotate_match_borrows(env, param_ids, locals, root);
}

fn is_fresh_buf_ctor_expr(expr: &TExpr) -> bool {
    match &expr.kind {
        TExprKind::BufNew { .. } => true,
        TExprKind::Binary { op_sid, .. } => *op_sid == sid(DC_STAGEL_BUF_FILL),
        _ => false,
    }
}

fn annotate_stack_local_bufs(
    param_ids: &[LocalId],
    locals: &mut [LocalInfo],
    root: &TExpr,
) {
    let empty_top = BTreeMap::new();
    let empty_nested = BTreeMap::new();
    annotate_stack_local_bufs_with_callees(
        param_ids,
        locals,
        root,
        &empty_top,
        &empty_nested,
    );
}

fn annotate_stack_local_bufs_with_callees(
    param_ids: &[LocalId],
    locals: &mut [LocalInfo],
    root: &TExpr,
    top_buf_ref: &BTreeMap<u128, Vec<bool>>,
    nested_buf_ref: &BTreeMap<NestedRoutineId, Vec<bool>>,
) -> Vec<LocalId> {
    let mut eligible: Vec<bool> = locals
        .iter()
        .map(|info| {
            matches!(info.ty, RType::Buf(_))
                && !info.stack_local_buf
                && !info.captured_by_nested
                && !param_ids.contains(&info.id)
        })
        .collect();
    let mut newly_promoted = Vec::new();
    if !eligible.iter().any(|&b| b) {
        return newly_promoted;
    }
    check_buf_escape_expr(root, &mut eligible, top_buf_ref, nested_buf_ref);
    for (info, ok) in locals.iter_mut().zip(eligible) {
        if ok {
            info.stack_local_buf = true;
            info.is_mut = true;
            newly_promoted.push(info.id);
        }
    }
    newly_promoted
}

fn expr_mentions_local_in_liveness(expr: &TExpr, target: LocalId) -> bool {
    match &expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } => *id == target,
        TExprKind::Set { id, value } => {
            *id == target || expr_mentions_local_in_liveness(value, target)
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => xs
            .iter()
            .any(|x| expr_mentions_local_in_liveness(x, target)),
        TExprKind::List { elems, .. } => elems
            .iter()
            .any(|e| expr_mentions_local_in_liveness(e, target)),
        TExprKind::StructNew { fields, .. } => fields
            .iter()
            .any(|f| expr_mentions_local_in_liveness(f, target)),
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            args.iter()
                .any(|a| expr_mentions_local_in_liveness(a, target))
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
            expr_mentions_local_in_liveness(cond, target)
                || expr_mentions_local_in_liveness(then_br, target)
                || expr_mentions_local_in_liveness(else_br, target)
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            expr_mentions_local_in_liveness(scrutinee, target)
                || arms
                    .iter()
                    .any(|a| expr_mentions_local_in_liveness(&a.body, target))
                || fallback
                    .as_ref()
                    .is_some_and(|fb| expr_mentions_local_in_liveness(fb, target))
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
        | TExprKind::BridgeS1Result(e) => {
            expr_mentions_local_in_liveness(e, target)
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            expr_mentions_local_in_liveness(a, target)
                || expr_mentions_local_in_liveness(b, target)
        }
        _ => false,
    }
}

fn check_call_args_buf_escape(
    args: &[TExpr],
    callee_mask: Option<&[bool]>,
    eligible: &mut [bool],
    top_buf_ref: &BTreeMap<u128, Vec<bool>>,
    nested_buf_ref: &BTreeMap<NestedRoutineId, Vec<bool>>,
) {
    for (idx, a) in args.iter().enumerate() {
        let is_buf_ref_slot = callee_mask
            .and_then(|m| m.get(idx))
            .copied()
            .unwrap_or(false); // Reason for fallback: unknown or out-of-range callee slots conservatively escape as CtbBuf.
        if is_buf_ref_slot
            && let TExprKind::LocalRef {
                id,
                is_captured_outer: false,
                ..
            } = a.kind
            && !args.iter().enumerate().any(|(j, other)| {
                j != idx && expr_mentions_local_in_liveness(other, id)
            })
        {
            continue;
        }
        check_buf_escape_expr(a, eligible, top_buf_ref, nested_buf_ref);
    }
}

fn check_buf_escape_init_subexprs(
    rhs: &TExpr,
    eligible: &mut [bool],
    top_buf_ref: &BTreeMap<u128, Vec<bool>>,
    nested_buf_ref: &BTreeMap<NestedRoutineId, Vec<bool>>,
) {
    match &rhs.kind {
        TExprKind::BufNew { cap, .. } => {
            check_buf_escape_expr(cap, eligible, top_buf_ref, nested_buf_ref);
        }
        TExprKind::Binary {
            op_sid,
            left,
            right,
            ..
        } if *op_sid == sid(DC_STAGEL_BUF_FILL) => {
            check_buf_escape_expr(left, eligible, top_buf_ref, nested_buf_ref);
            check_buf_escape_expr(right, eligible, top_buf_ref, nested_buf_ref);
        }
        _ => check_buf_escape_expr(rhs, eligible, top_buf_ref, nested_buf_ref),
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Exhaustive buffer escape analysis across all TExprKind forms"
)]
fn check_buf_escape_expr(
    expr: &TExpr,
    eligible: &mut [bool],
    top_buf_ref: &BTreeMap<u128, Vec<bool>>,
    nested_buf_ref: &BTreeMap<NestedRoutineId, Vec<bool>>,
) {
    match &expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } => {
            if let Some(slot) = eligible.get_mut(id.0) {
                *slot = false;
            }
        }
        TExprKind::Let { id, init } => {
            if let Some(rhs) = init {
                if !is_fresh_buf_ctor_expr(rhs)
                    && let Some(slot) = eligible.get_mut(id.0)
                {
                    *slot = false;
                }
                check_buf_escape_init_subexprs(
                    rhs,
                    eligible,
                    top_buf_ref,
                    nested_buf_ref,
                );
            }
        }
        TExprKind::Const { id, value } | TExprKind::Set { id, value } => {
            if !is_fresh_buf_ctor_expr(value)
                && let Some(slot) = eligible.get_mut(id.0)
            {
                *slot = false;
            }
            check_buf_escape_init_subexprs(
                value,
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
        }
        TExprKind::Unary { op_sid, arg, .. }
            if (*op_sid == sid(DC_STAGEL_BUF_FREEZE)
                || *op_sid == sid(DC_SEQ_LEN_OP))
                && matches!(
                    arg.kind,
                    TExprKind::LocalRef {
                        is_captured_outer: false,
                        ..
                    }
                ) => {}
        TExprKind::Binary {
            op_sid,
            left,
            right,
            ..
        } if (*op_sid == sid(DC_STAGEL_BUF_PUSH)
            || *op_sid == sid(DC_STAGEL_BUF_EXTEND)
            || *op_sid == sid(DC_SEQ_GET_OP)
            || *op_sid == sid(DC_TOTAL_SEQ_GET_OP))
            && matches!(
                left.kind,
                TExprKind::LocalRef {
                    is_captured_outer: false,
                    ..
                }
            ) =>
        {
            check_buf_escape_expr(right, eligible, top_buf_ref, nested_buf_ref);
        }
        TExprKind::Ternary {
            op_sid, a, b, c, ..
        } if (*op_sid == sid(DC_STAGEL_BUF_SET)
            || *op_sid == sid(DC_TOTAL_BUF_SET_OP))
            && matches!(
                a.kind,
                TExprKind::LocalRef {
                    is_captured_outer: false,
                    ..
                }
            ) =>
        {
            check_buf_escape_expr(b, eligible, top_buf_ref, nested_buf_ref);
            check_buf_escape_expr(c, eligible, top_buf_ref, nested_buf_ref);
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                check_buf_escape_expr(x, eligible, top_buf_ref, nested_buf_ref);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                check_buf_escape_expr(e, eligible, top_buf_ref, nested_buf_ref);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                check_buf_escape_expr(f, eligible, top_buf_ref, nested_buf_ref);
            }
        }
        TExprKind::TopCall {
            callee_gid, args, ..
        } => {
            check_call_args_buf_escape(
                args,
                top_buf_ref.get(callee_gid).map(Vec::as_slice),
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
        }
        TExprKind::NestedCall { nested_id, args } => {
            check_call_args_buf_escape(
                args,
                nested_buf_ref.get(nested_id).map(Vec::as_slice),
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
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
            check_buf_escape_expr(cond, eligible, top_buf_ref, nested_buf_ref);
            check_buf_escape_expr(
                then_br,
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
            check_buf_escape_expr(
                else_br,
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            check_buf_escape_expr(
                scrutinee,
                eligible,
                top_buf_ref,
                nested_buf_ref,
            );
            for arm in arms {
                check_buf_escape_expr(
                    &arm.body,
                    eligible,
                    top_buf_ref,
                    nested_buf_ref,
                );
            }
            if let Some(fb) = fallback {
                check_buf_escape_expr(
                    fb,
                    eligible,
                    top_buf_ref,
                    nested_buf_ref,
                );
            }
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            check_buf_escape_expr(e, eligible, top_buf_ref, nested_buf_ref);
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            check_buf_escape_expr(a, eligible, top_buf_ref, nested_buf_ref);
            check_buf_escape_expr(b, eligible, top_buf_ref, nested_buf_ref);
        }
        _ => {}
    }
}

/// Computes inter-procedural [`ctb_wasm_substitute_rt::BufRef`] parameter eligibility
/// across `typed_routines` (and any referenced cross-crate `buf/T` callees in `env`)
/// and promotes caller `buf/T` locals whose only call uses target `BufRef` parameters
/// to zero-overhead stack [`ctb_wasm_substitute_rt::LocalBuf`] bindings.
#[allow(
    clippy::too_many_lines,
    reason = "Cohesive 2-phase inter-procedural BufRef fixed-point and stack LocalBuf promotion"
)]
pub fn compute_and_apply_buf_ref_optimizations(
    env: &GraphEnv,
    typed_routines: &mut BTreeMap<u128, TypedRoutine>,
    scc_members: &BTreeSet<u128>,
) -> Result<BTreeMap<u128, Vec<bool>>> {
    let mut ext_routines: BTreeMap<u128, TypedRoutine> = BTreeMap::new();
    for (&rgid, rdef) in &env.routines {
        if !typed_routines.contains_key(&rgid)
            && rdef.params.iter().any(|(_, t)| matches!(t, RType::Buf(_)))
        {
            ext_routines.insert(rgid, typecheck_routine(env, rgid)?);
        }
    }

    let mut top_map: BTreeMap<u128, Vec<bool>> = BTreeMap::new();
    let mut nested_maps: BTreeMap<u128, BTreeMap<NestedRoutineId, Vec<bool>>> =
        BTreeMap::new();

    for (&gid, tr) in typed_routines.iter().chain(ext_routines.iter()) {
        let in_scc = scc_members.contains(&gid);
        let mask: Vec<bool> = tr
            .params
            .iter()
            .map(|pid| {
                !in_scc
                    && tr.locals.get(pid.0).is_some_and(|info| {
                        matches!(info.ty, RType::Buf(_))
                            && !info.is_mut
                            && !info.captured_by_nested
                    })
            })
            .collect();
        if mask.iter().any(|&b| b) {
            top_map.insert(gid, mask);
        }
        let mut nmap = BTreeMap::new();
        for nr in &tr.nested_routines {
            let nmask: Vec<bool> = nr
                .params
                .iter()
                .map(|pid| {
                    !nr.has_self_tail
                        && nr.locals.get(pid.0).is_some_and(|info| {
                            matches!(info.ty, RType::Buf(_))
                                && !info.is_mut
                                && !info.captured_by_nested
                        })
                })
                .collect();
            if nmask.iter().any(|&b| b) {
                nmap.insert(nr.id, nmask);
            }
        }
        if !nmap.is_empty() {
            nested_maps.insert(gid, nmap);
        }
    }

    loop {
        let mut changed = false;
        let top_snap = top_map.clone();
        for (&gid, tr) in typed_routines.iter().chain(ext_routines.iter()) {
            let empty_nm = BTreeMap::new();
            let nm_snap =
                nested_maps.get(&gid).cloned().unwrap_or(empty_nm); // Reason for fallback: routines without nested buf/T helpers have an empty nested map.
            if let Some(cur_mask) = top_map.get_mut(&gid)
                && cur_mask.iter().any(|&b| b)
            {
                let mut local_elig = vec![false; tr.locals.len()];
                for (k, &pid) in tr.params.iter().enumerate() {
                    if cur_mask.get(k) == Some(&true)
                        && let Some(slot) = local_elig.get_mut(pid.0)
                    {
                        *slot = true;
                    }
                }
                check_buf_escape_expr(
                    &tr.body,
                    &mut local_elig,
                    &top_snap,
                    &nm_snap,
                );
                for nr in &tr.nested_routines {
                    check_buf_escape_expr(
                        &nr.body,
                        &mut local_elig,
                        &top_snap,
                        &nm_snap,
                    );
                }
                for (k, &pid) in tr.params.iter().enumerate() {
                    if let Some(slot) = cur_mask.get_mut(k)
                        && *slot
                        && local_elig.get(pid.0) != Some(&true)
                    {
                        *slot = false;
                        changed = true;
                    }
                }
            }
            if let Some(nmap) = nested_maps.get_mut(&gid) {
                for nr in &tr.nested_routines {
                    if let Some(nmask) = nmap.get_mut(&nr.id)
                        && nmask.iter().any(|&b| b)
                    {
                        let mut local_elig = vec![false; nr.locals.len()];
                        for (k, &pid) in nr.params.iter().enumerate() {
                            if nmask.get(k) == Some(&true)
                                && let Some(slot) = local_elig.get_mut(pid.0)
                            {
                                *slot = true;
                            }
                        }
                        check_buf_escape_expr(
                            &nr.body,
                            &mut local_elig,
                            &top_snap,
                            &nm_snap,
                        );
                        for (k, &pid) in nr.params.iter().enumerate() {
                            if let Some(slot) = nmask.get_mut(k)
                                && *slot
                                && local_elig.get(pid.0) != Some(&true)
                            {
                                *slot = false;
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    let empty_nm = BTreeMap::new();
    for (&gid, tr) in typed_routines.iter_mut() {
        if let Some(mask) = top_map.get(&gid) {
            for (k, &pid) in tr.params.iter().enumerate() {
                if mask.get(k) == Some(&true)
                    && let Some(info) = tr.locals.get_mut(pid.0)
                {
                    info.buf_ref_param = true;
                    info.is_ref_binding = false;
                    clear_move_last_use_for_local(&mut tr.body, pid);
                }
            }
        }
        // Reason for fallback: `nested_maps` is sparse and omits routines without nested
        // `buf/T`-parameter helpers (`!nmap.is_empty()` at insertion).
        let nmap = nested_maps.get(&gid).unwrap_or(&empty_nm);
        for nr in &mut tr.nested_routines {
            if let Some(nmask) = nmap.get(&nr.id) {
                for (k, &pid) in nr.params.iter().enumerate() {
                    if nmask.get(k) == Some(&true)
                        && let Some(info) = nr.locals.get_mut(pid.0)
                    {
                        info.buf_ref_param = true;
                        info.is_ref_binding = false;
                        clear_move_last_use_for_local(&mut nr.body, pid);
                    }
                }
            }
            let promoted_nr = annotate_stack_local_bufs_with_callees(
                &nr.params,
                &mut nr.locals,
                &nr.body,
                &top_map,
                nmap,
            );
            for lid in promoted_nr {
                clear_move_last_use_for_local(&mut nr.body, lid);
            }
        }
        let promoted = annotate_stack_local_bufs_with_callees(
            &tr.params,
            &mut tr.locals,
            &tr.body,
            &top_map,
            nmap,
        );
        for lid in promoted {
            clear_move_last_use_for_local(&mut tr.body, lid);
        }
    }

    Ok(top_map)
}

/// Returns `true` if `expr` assigns to `target` (`Set`, `SelfTailCall` parameter update, or mutable `LocalBuf` op).
pub(crate) fn expr_mutates_local(
    param_ids: &[LocalId],
    locals: &[LocalInfo],
    expr: &TExpr,
    target: LocalId,
) -> bool {
    match &expr.kind {
        TExprKind::SelfTailCall(xs) => {
            param_ids.contains(&target)
                || xs
                    .iter()
                    .any(|x| expr_mutates_local(param_ids, locals, x, target))
        }
        TExprKind::Set { id, value } => {
            *id == target || expr_mutates_local(param_ids, locals, value, target)
        }
        TExprKind::Unary { op_sid, arg, .. } => {
            if *op_sid == sid(DC_STAGEL_BUF_FREEZE)
                && let TExprKind::LocalRef {
                    id,
                    is_captured_outer: false,
                    ..
                } = arg.kind
                && id == target
                && locals.get(id.0).is_some_and(|i| i.stack_local_buf)
            {
                return true;
            }
            expr_mutates_local(param_ids, locals, arg, target)
        }
        TExprKind::Binary {
            op_sid,
            left,
            right,
            ..
        } => {
            if (*op_sid == sid(DC_STAGEL_BUF_PUSH)
                || *op_sid == sid(DC_STAGEL_BUF_EXTEND))
                && let TExprKind::LocalRef {
                    id,
                    is_captured_outer: false,
                    ..
                } = left.kind
                && id == target
                && locals.get(id.0).is_some_and(|i| i.stack_local_buf)
            {
                return true;
            }
            expr_mutates_local(param_ids, locals, left, target)
                || expr_mutates_local(param_ids, locals, right, target)
        }
        TExprKind::Ternary {
            op_sid, a, b, c, ..
        } => {
            if (*op_sid == sid(DC_STAGEL_BUF_SET)
                || *op_sid == sid(DC_TOTAL_BUF_SET_OP))
                && let TExprKind::LocalRef {
                    id,
                    is_captured_outer: false,
                    ..
                } = a.kind
                && id == target
                && locals.get(id.0).is_some_and(|i| i.stack_local_buf)
            {
                return true;
            }
            expr_mutates_local(param_ids, locals, a, target)
                || expr_mutates_local(param_ids, locals, b, target)
                || expr_mutates_local(param_ids, locals, c, target)
        }
        TExprKind::Block(xs) | TExprKind::TupleNew(xs) => xs
            .iter()
            .any(|x| expr_mutates_local(param_ids, locals, x, target)),
        TExprKind::List { elems, .. } => elems
            .iter()
            .any(|e| expr_mutates_local(param_ids, locals, e, target)),
        TExprKind::StructNew { fields, .. } => fields
            .iter()
            .any(|f| expr_mutates_local(param_ids, locals, f, target)),
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => args
            .iter()
            .any(|a| {
                if let TExprKind::LocalRef {
                    id,
                    is_captured_outer: false,
                    ..
                } = a.kind
                    && id == target
                    && locals
                        .get(id.0)
                        .is_some_and(|i| i.stack_local_buf || i.buf_ref_param)
                {
                    return true;
                }
                expr_mutates_local(param_ids, locals, a, target)
            }),
        TExprKind::If {
            cond,
            then_br,
            else_br,
        } => {
            expr_mutates_local(param_ids, locals, cond, target)
                || expr_mutates_local(param_ids, locals, then_br, target)
                || expr_mutates_local(param_ids, locals, else_br, target)
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            expr_mutates_local(param_ids, locals, scrutinee, target)
                || arms
                    .iter()
                    .any(|a| expr_mutates_local(param_ids, locals, &a.body, target))
                || fallback.as_ref().is_some_and(|fb| {
                    expr_mutates_local(param_ids, locals, fb, target)
                })
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            expr_mutates_local(param_ids, locals, e, target)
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        } => {
            expr_mutates_local(param_ids, locals, a, target)
                || expr_mutates_local(param_ids, locals, b, target)
        }
        _ => false,
    }
}

fn clear_move_last_use_for_local(expr: &mut TExpr, target: LocalId) {
    match &mut expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            move_last_use,
        } => {
            if *id == target {
                *move_last_use = false;
            }
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                clear_move_last_use_for_local(x, target);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                clear_move_last_use_for_local(e, target);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                clear_move_last_use_for_local(f, target);
            }
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            for a in args {
                clear_move_last_use_for_local(a, target);
            }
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
            clear_move_last_use_for_local(cond, target);
            clear_move_last_use_for_local(then_br, target);
            clear_move_last_use_for_local(else_br, target);
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            clear_move_last_use_for_local(scrutinee, target);
            for arm in arms {
                clear_move_last_use_for_local(&mut arm.body, target);
            }
            if let Some(fb) = fallback {
                clear_move_last_use_for_local(fb, target);
            }
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Set { value: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            clear_move_last_use_for_local(e, target);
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            clear_move_last_use_for_local(a, target);
            clear_move_last_use_for_local(b, target);
        }
        _ => {}
    }
}

fn annotate_match_borrows(
    env: &GraphEnv,
    param_ids: &[LocalId],
    locals: &mut [LocalInfo],
    expr: &mut TExpr,
) {
    match &mut expr.kind {
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            borrow_scrutinee,
            ..
        } => {
            let can_borrow = !env.is_copy_type(&scrutinee.ty)
                && match &scrutinee.kind {
                    TExprKind::LocalRef {
                        is_captured_outer: true,
                        ..
                    } => true,
                    TExprKind::LocalRef {
                        id,
                        is_captured_outer: false,
                        move_last_use: false,
                    } => {
                        let is_ref =
                            locals.get(id.0).is_some_and(|i| i.is_ref_binding);
                        is_ref
                            || (!arms.iter().any(|a| {
                                expr_mutates_local(
                                    param_ids, locals, &a.body, *id,
                                )
                            }) && !fallback.as_ref().is_some_and(|fb| {
                                expr_mutates_local(param_ids, locals, fb, *id)
                            }))
                    }
                    _ => false,
                };
            if can_borrow {
                *borrow_scrutinee = true;
                for arm in arms.iter_mut() {
                    if let Some(blid) = arm.bind_local {
                        let bind_eligible = locals.get(blid.0).is_some_and(|info| {
                            !info.is_mut
                                && !matches!(info.ty, RType::Buf(_))
                                && !env.is_copy_type(&info.ty)
                        });
                        if bind_eligible {
                            if let Some(info) = locals.get_mut(blid.0) {
                                info.is_ref_binding = true;
                            }
                            clear_move_last_use_for_local(&mut arm.body, blid);
                        }
                    }
                }
            }
            annotate_match_borrows(env, param_ids, locals, scrutinee);
            for arm in arms {
                annotate_match_borrows(env, param_ids, locals, &mut arm.body);
            }
            if let Some(fb) = fallback {
                annotate_match_borrows(env, param_ids, locals, fb);
            }
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                annotate_match_borrows(env, param_ids, locals, x);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                annotate_match_borrows(env, param_ids, locals, e);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                annotate_match_borrows(env, param_ids, locals, f);
            }
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            for a in args {
                annotate_match_borrows(env, param_ids, locals, a);
            }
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
            annotate_match_borrows(env, param_ids, locals, cond);
            annotate_match_borrows(env, param_ids, locals, then_br);
            annotate_match_borrows(env, param_ids, locals, else_br);
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Set { value: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            annotate_match_borrows(env, param_ids, locals, e);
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            annotate_match_borrows(env, param_ids, locals, a);
            annotate_match_borrows(env, param_ids, locals, b);
        }
        _ => {}
    }
}

/// Reverse-liveness analysis marking final reads of non-`Copy`, non-captured,
/// non-`Buf` locals declared at the current loop depth with `move_last_use = true`
/// so `.clone()` is omitted and `Arc::make_mut` / `into_vec_cow` mutate in place!
///
/// Note: `Buf(_)` (`Vec<T>`) locals are passed by `&` / `&mut` to `len`/`get`/
/// `bufPush`/`bufExtend`/`bufSet` and drained via `std::mem::take(&mut v_buf)`
/// on `bufFreeze`, so `Buf(_)` locals never move out early via `LocalRef`!
fn annotate_last_use_moves(
    env: &GraphEnv,
    locals: &[LocalInfo],
    root: &mut TExpr,
) {
    let mut live = vec![false; locals.len()];
    walk_rev_liveness(env, locals, root, &mut live, 0);
}

fn collect_reads_in_loop(expr: &TExpr, reads: &mut [bool]) {
    match &expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer: false,
            ..
        } => {
            if let Some(slot) = reads.get_mut(id.0) {
                *slot = true;
            }
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                collect_reads_in_loop(x, reads);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                collect_reads_in_loop(e, reads);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                collect_reads_in_loop(f, reads);
            }
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            for a in args {
                collect_reads_in_loop(a, reads);
            }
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
            collect_reads_in_loop(cond, reads);
            collect_reads_in_loop(then_br, reads);
            collect_reads_in_loop(else_br, reads);
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            collect_reads_in_loop(scrutinee, reads);
            for arm in arms {
                collect_reads_in_loop(&arm.body, reads);
            }
            if let Some(fb) = fallback {
                collect_reads_in_loop(fb, reads);
            }
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
        | TExprKind::Let { init: Some(e), .. }
        | TExprKind::Const { value: e, .. }
        | TExprKind::Set { value: e, .. }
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
        | TExprKind::BridgeS1Result(e) => {
            collect_reads_in_loop(e, reads);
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
        | TExprKind::While { cond: a, body: b }
        | TExprKind::ForEach {
            list: a, body: b, ..
        }
        | TExprKind::Binary {
            left: a, right: b, ..
        } => {
            collect_reads_in_loop(a, reads);
            collect_reads_in_loop(b, reads);
        }
        _ => {}
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Reverse CFG liveness traversal across all TExprKind forms"
)]
fn walk_rev_liveness(
    env: &GraphEnv,
    locals: &[LocalInfo],
    expr: &mut TExpr,
    live: &mut [bool],
    cur_loop_depth: usize,
) {
    match &mut expr.kind {
        TExprKind::LocalRef {
            id,
            is_captured_outer,
            move_last_use,
        } => {
            if *is_captured_outer {
                return;
            }
            let Some(info) = locals.get(id.0) else {
                return;
            };
            // Reason for fallback: conservatively treat out-of-range local indices as live (cloning rather than moving).
            let was_live = live.get(id.0).copied().unwrap_or(true);
            let eligible = !was_live
                && !info.captured_by_nested
                && !info.is_ref_binding
                && info.decl_loop_depth == cur_loop_depth
                && !matches!(info.ty, RType::Buf(_))
                && !env.is_copy_type(&info.ty);
            *move_last_use = eligible;
            if let Some(slot) = live.get_mut(id.0) {
                *slot = true;
            }
        }
        TExprKind::Let { id, init } => {
            if let Some(slot) = live.get_mut(id.0) {
                *slot = false;
            }
            if let Some(e) = init {
                walk_rev_liveness(env, locals, e, live, cur_loop_depth);
            }
        }
        TExprKind::Const { id, value } => {
            if let Some(slot) = live.get_mut(id.0) {
                *slot = false;
            }
            walk_rev_liveness(env, locals, value, live, cur_loop_depth);
        }
        TExprKind::Set { id, value } => {
            // In `set /x <rhs>`, `<rhs>` executes BEFORE `/x` is overwritten!
            if let Some(slot) = live.get_mut(id.0) {
                *slot = false;
            }
            walk_rev_liveness(env, locals, value, live, cur_loop_depth);
        }
        TExprKind::Return(val) => {
            live.fill(false);
            if let Some(e) = val {
                walk_rev_liveness(env, locals, e, live, cur_loop_depth);
            }
        }
        TExprKind::SelfTailCall(args) => {
            live.fill(false);
            for a in args.iter_mut().rev() {
                walk_rev_liveness(env, locals, a, live, cur_loop_depth);
            }
        }
        TExprKind::Fault => {
            live.fill(false);
        }
        TExprKind::Break | TExprKind::Continue => {
            // Conservative inside loops: outer variables read anywhere in the
            // enclosing loop are kept live by the `While`/`ForEach` handler!
        }
        TExprKind::Block(stmts) => {
            for s in stmts.iter_mut().rev() {
                walk_rev_liveness(env, locals, s, live, cur_loop_depth);
            }
        }
        TExprKind::TupleNew(xs)
        | TExprKind::TopCall { args: xs, .. }
        | TExprKind::NestedCall { args: xs, .. } => {
            for x in xs.iter_mut().rev() {
                walk_rev_liveness(env, locals, x, live, cur_loop_depth);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems.iter_mut().rev() {
                walk_rev_liveness(env, locals, e, live, cur_loop_depth);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields.iter_mut().rev() {
                walk_rev_liveness(env, locals, f, live, cur_loop_depth);
            }
        }
        TExprKind::If {
            cond,
            then_br,
            else_br,
        } => {
            let mut live_then = live.to_vec();
            let mut live_else = live.to_vec();
            walk_rev_liveness(env, locals, then_br, &mut live_then, cur_loop_depth);
            walk_rev_liveness(env, locals, else_br, &mut live_else, cur_loop_depth);
            for ((dst, lt), le) in
                live.iter_mut().zip(live_then.into_iter()).zip(live_else)
            {
                *dst = lt || le;
            }
            walk_rev_liveness(env, locals, cond, live, cur_loop_depth);
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            let post_live = live.to_vec();
            live.fill(false);
            for arm in arms {
                let mut arm_live = post_live.clone();
                walk_rev_liveness(
                    env,
                    locals,
                    &mut arm.body,
                    &mut arm_live,
                    cur_loop_depth,
                );
                if let Some(blid) = arm.bind_local
                    && let Some(slot) = arm_live.get_mut(blid.0)
                {
                    *slot = false;
                }
                for (dst, al) in live.iter_mut().zip(arm_live) {
                    *dst = *dst || al;
                }
            }
            if let Some(fb) = fallback {
                let mut fb_live = post_live;
                walk_rev_liveness(env, locals, fb, &mut fb_live, cur_loop_depth);
                for (dst, fl) in live.iter_mut().zip(fb_live) {
                    *dst = *dst || fl;
                }
            }
            walk_rev_liveness(env, locals, scrutinee, live, cur_loop_depth);
        }
        TExprKind::While { cond, body } => {
            // Any outer variable read anywhere inside `cond` or `body` is live
            // at the end of `body` (because the loop can iterate again!).
            let mut loop_reads = vec![false; locals.len()];
            collect_reads_in_loop(cond, &mut loop_reads);
            collect_reads_in_loop(body, &mut loop_reads);
            for (dst, lr) in live.iter_mut().zip(loop_reads.iter().copied()) {
                *dst = *dst || lr;
            }
            let next_depth = cur_loop_depth.saturating_add(1);
            walk_rev_liveness(env, locals, body, live, next_depth);
            for (dst, lr) in live.iter_mut().zip(loop_reads) {
                *dst = *dst || lr;
            }
            walk_rev_liveness(env, locals, cond, live, next_depth);
        }
        TExprKind::ForEach {
            elem_local,
            list,
            body,
        } => {
            let mut loop_reads = vec![false; locals.len()];
            collect_reads_in_loop(body, &mut loop_reads);
            for (dst, lr) in live.iter_mut().zip(loop_reads) {
                *dst = *dst || lr;
            }
            let next_depth = cur_loop_depth.saturating_add(1);
            walk_rev_liveness(env, locals, body, live, next_depth);
            if let Some(slot) = live.get_mut(elem_local.0) {
                *slot = false;
            }
            walk_rev_liveness(env, locals, list, live, cur_loop_depth);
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
        } => {
            walk_rev_liveness(env, locals, b, live, cur_loop_depth);
            walk_rev_liveness(env, locals, a, live, cur_loop_depth);
        }
        TExprKind::Ternary { a, b, c, .. } => {
            walk_rev_liveness(env, locals, c, live, cur_loop_depth);
            walk_rev_liveness(env, locals, b, live, cur_loop_depth);
            walk_rev_liveness(env, locals, a, live, cur_loop_depth);
        }
        TExprKind::StructField { base: e, .. }
        | TExprKind::TupleField { base: e, .. }
        | TExprKind::Carrier128Field { base: e, .. }
        | TExprKind::BufNew { cap: e, .. }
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
            walk_rev_liveness(env, locals, e, live, cur_loop_depth);
        }
        TExprKind::Bool(_)
        | TExprKind::Int(_)
        | TExprKind::Bytes(_)
        | TExprKind::StringLit(_)
        | TExprKind::DcLit(_)
        | TExprKind::ErrorTag(_)
        | TExprKind::TopConstRef(_)
        | TExprKind::NestedRoutineDef(_)
        | TExprKind::Nop
        | TExprKind::EnumVariant { payload: None, .. }
        | TExprKind::OptionNone => {}
    }
}
