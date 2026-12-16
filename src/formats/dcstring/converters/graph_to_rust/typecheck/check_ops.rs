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

//! Nested routines, calls, unary/binary/ternary operators, and total conversions for [`FnChecker`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> FnChecker<'a> {

    pub(super) fn check_nested_routine_decl(
        &mut self,
        nr: &RawRoutineDecl,
    ) -> Result<NestedRoutineId> {
        let nid = NestedRoutineId(self.nested_defs.len());
        let ret_ty = self.env.canonicalize_type(&nr.ret_ty, self.scope_id)?;
        let mut param_tys = Vec::with_capacity(nr.params.len());
        for p in &nr.params {
            param_tys.push(self.env.canonicalize_type(&p.ty, self.scope_id)?);
        }
        self.nested_defs.push(TNestedRoutine {
            id: nid,
            rust_ident: format!(
                "nr{}_{}",
                nid.0,
                sanitize_rust_ident_part(&nr.name)
            ),
            ret_ty: ret_ty.clone(),
            params: Vec::new(),
            is_slurpy: nr.is_slurpy,
            captured_outer: Vec::new(),
            locals: Vec::new(),
            has_self_tail: false,
            body: TExpr {
                ty: RType::Void,
                kind: TExprKind::Nop,
            },
        });
        self.lexical_nested.push(NestedSig {
            id: nid,
            name: nr.name.clone(),
            ret_ty,
            param_tys,
            is_slurpy: nr.is_slurpy,
        });
        self.populate_pre_registered_nested_routine(nid, nr)?;
        Ok(nid)
    }

    pub(super) fn populate_pre_registered_nested_routine(
        &mut self,
        nid: NestedRoutineId,
        nr: &RawRoutineDecl,
    ) -> Result<()> {
        let ret_ty = self.env.canonicalize_type(&nr.ret_ty, self.scope_id)?;
        let mut cap_map = self.captured_outer_vars.clone();
        for (vname, lid) in &self.lexical_vars {
            if let Some(info) = self.locals.get(lid.0) {
                cap_map.insert(
                    vname.clone(),
                    (*lid, info.rust_ident.clone(), info.ty.clone()),
                );
            }
        }

        let mut sub = FnChecker {
            env: self.env,
            scope_id: self.scope_id,
            self_routine_gid: None,
            self_nested_id: Some((nid, nr.name.clone())),
            ret_ty: ret_ty.clone(),
            locals: Vec::new(),
            lexical_vars: Vec::new(),
            captured_outer_vars: cap_map,
            lexical_nested: self.lexical_nested.clone(),
            nested_defs: Vec::new(),
            loop_depth: 0,
            has_self_tail: false,
        };
        let mut param_ids = Vec::with_capacity(nr.params.len());
        for p in &nr.params {
            let pty = self.env.canonicalize_type(&p.ty, self.scope_id)?;
            let lid = sub.alloc_local(&p.name, pty, false);
            sub.lexical_vars.push((p.name.clone(), lid));
            param_ids.push(lid);
        }
        let mut body = sub.check_expr(&nr.body, Some(&ret_ty), true)?;
        if sub.has_self_tail {
            for &pid in &param_ids {
                if let Some(info) = sub.locals.get_mut(pid.0) {
                    info.is_mut = true;
                }
            }
        }
        finalize_routine_local_optimizations(
            self.env,
            &param_ids,
            &mut sub.locals,
            &mut body,
        );

        // Collect outer `LocalId`s actually referenced inside `body` (or any
        // deeper nested routines inside `sub.nested_defs`).
        let mut used_outer_ids = BTreeSet::new();
        collect_captured_outer_refs(&body, &mut used_outer_ids);
        for deep in &sub.nested_defs {
            for (olid, _, _) in &deep.captured_outer {
                used_outer_ids.insert(*olid);
            }
        }
        let mut captured_outer = Vec::new();
        for (_, (olid, oident, oty)) in &sub.captured_outer_vars {
            if used_outer_ids.contains(olid)
                && !captured_outer.iter().any(|(id, _, _)| id == olid)
            {
                captured_outer.push((*olid, oident.clone(), oty.clone()));
                if let Some(outer_info) = self.locals.get_mut(olid.0) {
                    outer_info.captured_by_nested = true;
                }
            }
        }

        // Lift any inner nested routines into `self.nested_defs` with remapped IDs
        // (rare in StageL/StageR; append directly if present).
        for inner_nr in sub.nested_defs {
            self.nested_defs.push(inner_nr);
        }

        if let Some(slot) = self.nested_defs.get_mut(nid.0) {
            slot.params = param_ids;
            slot.captured_outer = captured_outer;
            slot.locals = sub.locals;
            slot.has_self_tail = sub.has_self_tail;
            slot.body = body;
        }
        Ok(())
    }

    pub(super) fn check_call(
        &mut self,
        target: &SymRef,
        args: &[ExprNode],
        in_tail: bool,
        forced_nested: Option<NestedRoutineId>,
    ) -> Result<TExpr> {
        // First infer argument types without expected hints (or pass single-candidate
        // param hints when target is unambiguous!).
        let single_top_hint: Option<Vec<RType>> = if forced_nested.is_none() {
            if let SymRef::Dc(gid) = target {
                self.env.routines.get(gid).and_then(|r| {
                    (!r.is_slurpy && r.params.len() == args.len()).then(|| {
                        r.params.iter().map(|(_, t)| t.clone()).collect()
                    })
                })
            } else {
                None
            }
        } else {
            None
        };

        let mut typed_args = Vec::with_capacity(args.len());
        let mut arg_tys = Vec::with_capacity(args.len());
        for (i, a) in args.iter().enumerate() {
            let hint = single_top_hint.as_ref().and_then(|v| v.get(i));
            let ta = self.check_expr(a, hint, false)?;
            arg_tys.push(ta.ty.clone());
            typed_args.push(ta);
        }

        let any_arg_never = arg_tys.contains(&RType::Never);

        if let Some(nid) = forced_nested {
            let nsig = self
                .lexical_nested
                .iter()
                .find(|s| s.id == nid)
                .context("Forced NestedRoutineId missing")?
                .clone();
            let packed =
                Self::pack_slurpy_args(&nsig.param_tys, nsig.is_slurpy, typed_args)?;
            return Ok(TExpr {
                ty: if any_arg_never {
                    RType::Never
                } else {
                    nsig.ret_ty
                },
                kind: TExprKind::NestedCall {
                    nested_id: nid,
                    args: packed,
                },
            });
        }

        if let SymRef::Ident(name) = target {
            if let Some((self_nid, ref self_nname)) = self.self_nested_id
                && self_nname == name
            {
                let nsig = self
                    .lexical_nested
                    .iter()
                    .find(|s| s.id == self_nid)
                    .context("Self nested signature missing")?
                    .clone();
                if Self::match_call_params(&nsig.param_tys, nsig.is_slurpy, &arg_tys) {
                    let packed = Self::pack_slurpy_args(
                        &nsig.param_tys,
                        nsig.is_slurpy,
                        typed_args,
                    )?;
                    if in_tail && nsig.ret_ty == self.ret_ty {
                        self.has_self_tail = true;
                        return Ok(TExpr {
                            ty: RType::Never,
                            kind: TExprKind::SelfTailCall(packed),
                        });
                    }
                    return Ok(TExpr {
                        ty: if any_arg_never {
                            RType::Never
                        } else {
                            nsig.ret_ty
                        },
                        kind: TExprKind::NestedCall {
                            nested_id: self_nid,
                            args: packed,
                        },
                    });
                }
            }
            let nested_cands: Vec<NestedSig> = self
                .lookup_nested_candidates(name)
                .into_iter()
                .cloned()
                .collect();
            if let Some(nsig) = nested_cands.into_iter().find(|s| {
                Self::match_call_params(&s.param_tys, s.is_slurpy, &arg_tys)
            }) {
                let packed = Self::pack_slurpy_args(
                    &nsig.param_tys,
                    nsig.is_slurpy,
                    typed_args,
                )?;
                return Ok(TExpr {
                    ty: if any_arg_never {
                        RType::Never
                    } else {
                        nsig.ret_ty
                    },
                    kind: TExprKind::NestedCall {
                        nested_id: nsig.id,
                        args: packed,
                    },
                });
            }
        }

        let cands = self
            .env
            .resolve_routine_candidates(target, self.scope_id)?;
        let mut matched: Option<u128> = None;
        for g in cands {
            let Some(rdef) = self.env.routines.get(&g) else {
                continue;
            };
            let ptys: Vec<RType> =
                rdef.params.iter().map(|(_, t)| t.clone()).collect();
            if Self::match_call_params(&ptys, rdef.is_slurpy, &arg_tys) {
                matched = Some(g);
                break;
            }
        }
        let callee_gid = matched.with_context(|| {
            format!(
                "No routine overload for {target:?} matches argument types {arg_tys:?}"
            )
        })?;
        let rdef = self
            .env
            .routines
            .get(&callee_gid)
            .context("Missing callee routine")?;
        let ptys: Vec<RType> =
            rdef.params.iter().map(|(_, t)| t.clone()).collect();
        let packed = Self::pack_slurpy_args(&ptys, rdef.is_slurpy, typed_args)?;

        if in_tail
            && Some(callee_gid) == self.self_routine_gid
            && rdef.ret_ty == self.ret_ty
        {
            self.has_self_tail = true;
            return Ok(TExpr {
                ty: RType::Never,
                kind: TExprKind::SelfTailCall(packed),
            });
        }

        Ok(TExpr {
            ty: if any_arg_never {
                RType::Never
            } else {
                rdef.ret_ty.clone()
            },
            kind: TExprKind::TopCall {
                callee_gid,
                args: packed,
                in_tail_pos: in_tail && rdef.ret_ty == self.ret_ty,
            },
        })
    }

    pub(super) fn check_unary_op(
        &mut self,
        op_sid: u32,
        arg: &ExprNode,
        in_tail: bool,
    ) -> Result<TExpr> {
        let ta = self.check_expr(arg, None, false)?;
        let aty = ta.ty.clone();
        if aty == RType::Never {
            return Ok(ta);
        }

        // StageR operators delegating to metered `std/{bigint,rat,dcmst,dcs}` routines:
        if op_sid == sid(DC_TOTAL_NEG_OP) {
            if Some(aty.clone())
                == self.env.std_targets.bigint_struct_gid.map(RType::PosStruct)
            {
                return self.make_std_call(GID_BIGINT_NEG, vec![ta], aty, in_tail);
            }
            if Some(aty.clone())
                == self.env.std_targets.ratval_struct_gid.map(RType::PosStruct)
            {
                return self.make_std_call(GID_RAT_NEG, vec![ta], aty, in_tail);
            }
            return Ok(TExpr {
                ty: RType::Result(Box::new(aty.clone())),
                kind: TExprKind::Unary {
                    op_sid,
                    arg_ty: aty,
                    arg: Box::new(ta),
                },
            });
        }
        if op_sid == sid(DC_BYTE_LEN_OP) {
            return self.make_std_call(
                GID_DCMST_BYTE_LEN,
                vec![ta],
                RType::U64,
                in_tail,
            );
        }
        if op_sid == sid(DC_DC_FROM_U128_OP) {
            return self.make_std_call(
                GID_DCS_DC_FROM_U128,
                vec![ta],
                RType::Dc,
                in_tail,
            );
        }
        if op_sid == sid(DC_U128_FROM_DC_OP) {
            return self.make_std_call(
                GID_DCS_U128_FROM_DC,
                vec![ta],
                RType::U128,
                in_tail,
            );
        }
        if op_sid == sid(DC_DCS_FROM_S_OP) {
            if self.env.std_targets.stager_dcs_from_s_returns_result {
                return self.make_std_call(
                    GID_DCMST_TRY_DCS_FROM_S,
                    vec![ta],
                    RType::Result(Box::new(RType::Dcs)),
                    in_tail,
                );
            }
            return self.make_std_call(
                GID_DCMST_DCS_FROM_S,
                vec![ta],
                RType::Dcs,
                in_tail,
            );
        }
        if op_sid == sid(DC_S_FROM_DCS_OP) {
            return self.make_std_call(
                GID_DCMST_S_FROM_DCS,
                vec![ta],
                RType::S,
                in_tail,
            );
        }
        if op_sid == sid(DC_REQUEST_HOST_CAPABILITY_OP)
            && matches!(aty, RType::Dcs | RType::S)
        {
            return self.make_std_call(
                GID_DCMST_REQ_CAP,
                vec![ta],
                RType::Result(Box::new(aty)),
                in_tail,
            );
        }

        let out_ty = if op_sid == sid(DC_NEG_OP) || op_sid == sid(DC_BIT_NOT_OP) {
            aty.clone()
        } else if op_sid == sid(DC_CLZ_OP)
            || op_sid == sid(DC_CTZ_OP)
            || op_sid == sid(DC_POPCNT_OP)
        {
            RType::U32
        } else if op_sid == sid(DC_LOGICAL_NOT_OP)
            || op_sid == sid(DC_OPTION_IS_SOME_OP)
            || op_sid == sid(DC_OPTION_IS_NONE_OP)
            || op_sid == sid(DC_RESULT_IS_OK_OP)
            || op_sid == sid(DC_RESULT_IS_ERR_OP)
        {
            RType::B
        } else if op_sid == sid(DC_SEQ_LEN_OP) {
            RType::U64
        } else if op_sid == sid(DC_STAGEL_BUF_FREEZE) {
            let RType::Buf(elem) = &aty else {
                bail!("bufFreeze expects buf/T, found {aty:?}");
            };
            RType::List(elem.clone())
        } else if op_sid == sid(DC_REQUEST_HOST_CAPABILITY_OP) {
            RType::List(Box::new(RType::U8))
        } else {
            bail!("Unhandled unary operator Short Dc {op_sid}");
        };

        Ok(TExpr {
            ty: out_ty,
            kind: TExprKind::Unary {
                op_sid,
                arg_ty: aty,
                arg: Box::new(ta),
            },
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Complete binary operator type and metered stdlib dispatch table"
    )]
    pub(super) fn check_binary_op(
        &mut self,
        op_sid: u32,
        left: &ExprNode,
        right: &ExprNode,
        in_tail: bool,
    ) -> Result<TExpr> {
        let tl = self.check_expr(left, None, false)?;
        let tr = self.check_expr(right, None, false)?;
        let lty = tl.ty.clone();
        let rty = tr.ty.clone();
        if lty == RType::Never {
            return Ok(tl);
        }

        let is_bigint =
            Some(lty.clone()) == self.env.std_targets.bigint_struct_gid.map(RType::PosStruct);
        let is_rat =
            Some(lty.clone()) == self.env.std_targets.ratval_struct_gid.map(RType::PosStruct);

        // StageR metered stdlib operator delegations (only applies when rty != Never!):
        if rty != RType::Never {
            if op_sid == sid(DC_MAKE_RAT_OP) {
                let rat_gid = self
                    .env
                    .std_targets
                    .ratval_struct_gid
                    .context("makeRat requires std/rat::ratVal")?;
                return self.make_std_call(
                    GID_RAT_MAKE,
                    vec![tl, tr],
                    RType::Result(Box::new(RType::PosStruct(rat_gid))),
                    in_tail,
                );
            }
            if is_bigint {
                if (sid(DC_LT_OP)..=sid(DC_GE_OP)).contains(&op_sid) {
                    let ofs = u128::from(op_sid.saturating_sub(sid(DC_LT_OP)));
                    return self.make_std_call(
                        GID_BIGINT_LT.saturating_add(ofs),
                        vec![tl, tr],
                        RType::B,
                        in_tail,
                    );
                }
                if (sid(DC_TOTAL_ADD_OP)..=sid(DC_TOTAL_MUL_OP)).contains(&op_sid)
                {
                    let ofs =
                        u128::from(op_sid.saturating_sub(sid(DC_TOTAL_ADD_OP)));
                    return self.make_std_call(
                        GID_BIGINT_ADD.saturating_add(ofs),
                        vec![tl, tr],
                        lty,
                        in_tail,
                    );
                }
                if op_sid == sid(DC_TOTAL_DIV_OP) {
                    return self.make_std_call(
                        GID_BIGINT_DIV,
                        vec![tl, tr],
                        RType::Result(Box::new(lty)),
                        in_tail,
                    );
                }
                if op_sid == sid(DC_TOTAL_MOD_OP) {
                    return self.make_std_call(
                        GID_BIGINT_MOD,
                        vec![tl, tr],
                        RType::Result(Box::new(lty)),
                        in_tail,
                    );
                }
                if op_sid == sid(DC_TOTAL_TRUNC_REM_OP) {
                    return self.make_std_call(
                        GID_BIGINT_REM,
                        vec![tl, tr],
                        RType::Result(Box::new(lty)),
                        in_tail,
                    );
                }
            }
            if is_rat {
                if (sid(DC_LT_OP)..=sid(DC_GE_OP)).contains(&op_sid) {
                    let ofs = u128::from(op_sid.saturating_sub(sid(DC_LT_OP)));
                    return self.make_std_call(
                        GID_RAT_LT.saturating_add(ofs),
                        vec![tl, tr],
                        RType::B,
                        in_tail,
                    );
                }
                if (sid(DC_TOTAL_ADD_OP)..=sid(DC_TOTAL_MUL_OP)).contains(&op_sid)
                {
                    let ofs =
                        u128::from(op_sid.saturating_sub(sid(DC_TOTAL_ADD_OP)));
                    return self.make_std_call(
                        GID_RAT_ADD.saturating_add(ofs),
                        vec![tl, tr],
                        lty,
                        in_tail,
                    );
                }
                if op_sid == sid(DC_TOTAL_DIV_OP) {
                    return self.make_std_call(
                        GID_RAT_DIV,
                        vec![tl, tr],
                        RType::Result(Box::new(lty)),
                        in_tail,
                    );
                }
            }
            if op_sid == sid(DC_TOTAL_SEQ_GET_OP) && lty == RType::Dcs {
                return self.make_std_call(
                    GID_DCS_GET,
                    vec![tl, tr],
                    RType::Option(Box::new(RType::Dc)),
                    in_tail,
                );
            }
            if op_sid == sid(DC_SEQ_EXPLODE_OP) {
                if lty == RType::S {
                    return self.make_std_call(
                        GID_DCMST_EXPLODE,
                        vec![tl, tr],
                        RType::List(Box::new(RType::S)),
                        in_tail,
                    );
                }
                if lty == RType::Dcs {
                    return self.make_std_call(
                        GID_DCS_EXPLODE,
                        vec![tl, tr],
                        RType::List(Box::new(RType::Dcs)),
                        in_tail,
                    );
                }
            }
            if op_sid == sid(DC_SEQ_IMPLODE_OP) {
                if lty == RType::S {
                    return self.make_std_call(
                        GID_DCMST_IMPLODE,
                        vec![tl, tr],
                        RType::S,
                        in_tail,
                    );
                }
                if lty == RType::Dcs {
                    return self.make_std_call(
                        GID_DCS_IMPLODE,
                        vec![tl, tr],
                        RType::Dcs,
                        in_tail,
                    );
                }
            }
        }

        let out_ty = if rty == RType::Never
            && op_sid != sid(DC_LOGICAL_AND_OP)
            && op_sid != sid(DC_LOGICAL_OR_OP)
        {
            RType::Never
        } else if (sid(DC_ADD_OP)..=sid(DC_REM_OP)).contains(&op_sid)
            || (sid(DC_WRAP_ADD_OP)..=sid(DC_BIT_XOR_OP)).contains(&op_sid)
            || (sid(DC_SHL_OP)..=sid(DC_ROTR_OP)).contains(&op_sid)
            || op_sid == sid(DC_SEQ_CONCAT_OP)
            || op_sid == sid(DC_SEQ_IMPLODE_OP)
        {
            lty.clone()
        } else if op_sid == sid(DC_LOGICAL_AND_OP)
            || op_sid == sid(DC_LOGICAL_OR_OP)
            || (sid(DC_EQ_OP)..=sid(DC_GE_OP)).contains(&op_sid)
        {
            RType::B
        } else if op_sid == sid(DC_SEQ_GET_OP) {
            match &lty {
                RType::List(e) | RType::Buf(e) => (**e).clone(),
                RType::Dcs | RType::S => RType::Dc,
                other => bail!("checked get expects sequence, found {other:?}"),
            }
        } else if op_sid == sid(DC_TOTAL_SEQ_GET_OP) {
            let elem = match &lty {
                RType::List(e) | RType::Buf(e) => (**e).clone(),
                RType::Dcs | RType::S => RType::Dc,
                other => bail!("total get expects sequence, found {other:?}"),
            };
            RType::Option(Box::new(elem))
        } else if op_sid == sid(DC_STAGEL_BUF_FILL) {
            RType::Buf(Box::new(lty.clone()))
        } else if op_sid == sid(DC_STAGEL_BUF_PUSH)
            || op_sid == sid(DC_STAGEL_BUF_EXTEND)
        {
            RType::Void
        } else if (sid(DC_TOTAL_ADD_OP)..=sid(DC_TOTAL_TRUNC_REM_OP))
            .contains(&op_sid)
            || op_sid == sid(DC_TOTAL_SHL_OP)
            || op_sid == sid(DC_TOTAL_SHR_OP)
        {
            RType::Result(Box::new(lty.clone()))
        } else if op_sid == sid(DC_UNWRAP_OR_OP) {
            match &lty {
                RType::Option(inner) | RType::Result(inner) => (**inner).clone(),
                other => bail!("unwrapOr expects option/result, found {other:?}"),
            }
        } else if op_sid == sid(DC_OPTION_OK_OR_OP) {
            let RType::Option(inner) = &lty else {
                bail!("okOr expects option/T, found {lty:?}");
            };
            RType::Result(inner.clone())
        } else if op_sid == sid(DC_SEQ_EXPLODE_OP) {
            RType::List(Box::new(lty.clone()))
        } else {
            bail!("Unhandled binary operator Short Dc {op_sid}");
        };

        Ok(TExpr {
            ty: out_ty,
            kind: TExprKind::Binary {
                op_sid,
                left_ty: lty,
                right_ty: rty,
                left: Box::new(tl),
                right: Box::new(tr),
            },
        })
    }

    pub(super) fn check_ternary_op(
        &mut self,
        op_sid: u32,
        a: &ExprNode,
        b: &ExprNode,
        c: &ExprNode,
        in_tail: bool,
    ) -> Result<TExpr> {
        let ta = self.check_expr(a, None, false)?;
        let tb = self.check_expr(b, Some(&RType::U64), false)?;
        let tc = self.check_expr(c, None, false)?;
        let aty = ta.ty.clone();
        if aty == RType::Never {
            return Ok(ta);
        }
        if tb.ty != RType::Never
            && tc.ty != RType::Never
            && op_sid == sid(DC_TOTAL_SEQ_SLICE_OP)
            && aty == RType::Dcs
        {
            return self.make_std_call(
                GID_DCS_SLICE,
                vec![ta, tb, tc],
                RType::Option(Box::new(RType::Dcs)),
                in_tail,
            );
        }
        let out_ty = if tb.ty == RType::Never || tc.ty == RType::Never {
            RType::Never
        } else if op_sid == sid(DC_SEQ_SLICE_OP) {
            aty.clone()
        } else if op_sid == sid(DC_STAGEL_BUF_SET) {
            RType::Void
        } else if op_sid == sid(DC_TOTAL_SEQ_SLICE_OP) {
            RType::Option(Box::new(aty.clone()))
        } else if op_sid == sid(DC_TOTAL_BUF_SET_OP) {
            RType::Result(Box::new(RType::Void))
        } else {
            bail!("Unhandled ternary operator Short Dc {op_sid}");
        };
        Ok(TExpr {
            ty: out_ty,
            kind: TExprKind::Ternary {
                op_sid,
                a_ty: aty,
                a: Box::new(ta),
                b: Box::new(tb),
                c: Box::new(tc),
            },
        })
    }

    pub(super) fn check_total_conv(
        &self,
        te: TExpr,
        src_ty: &RType,
        dst_ty: &RType,
        in_tail: bool,
    ) -> Result<TExpr> {
        // Identity or `dcs <-> l/dc` zero-cost widening conversions (`stager3_to_stagel3.sl3:6208-6235`).
        let is_dcs_ldc_pair = (*src_ty == RType::Dcs
            && *dst_ty == RType::List(Box::new(RType::Dc)))
            || (*src_ty == RType::List(Box::new(RType::Dc))
                && *dst_ty == RType::Dcs);
        if src_ty == dst_ty || is_dcs_ldc_pair {
            return Ok(TExpr {
                ty: dst_ty.clone(),
                kind: te.kind,
            });
        }

        let bigint_ty = self
            .env
            .std_targets
            .bigint_struct_gid
            .map(RType::PosStruct);
        let rat_ty = self
            .env
            .std_targets
            .ratval_struct_gid
            .map(RType::PosStruct);

        // Conversions to/from `int` (`bigInt`) or `rat` (`ratVal`) call metered stdlib routines:
        if Some(dst_ty.clone()) == bigint_ty {
            if Some(src_ty.clone()) == rat_ty {
                return self.make_std_call(
                    GID_RAT_TO_INT,
                    vec![te],
                    RType::Result(Box::new(dst_ty.clone())),
                    in_tail,
                );
            }
            let callee = match src_ty {
                RType::U8 => GID_BIGINT_FROM_U8,
                RType::I32 => GID_BIGINT_FROM_I32,
                RType::U32 => GID_BIGINT_FROM_U32,
                RType::I64 => GID_BIGINT_FROM_I64,
                RType::U64 => GID_BIGINT_FROM_U64,
                RType::I128 => GID_BIGINT_FROM_I128,
                RType::U128 => GID_BIGINT_FROM_U128,
                other => bail!("Unsupported conv to int from {other:?}"),
            };
            return self.make_std_call(callee, vec![te], dst_ty.clone(), in_tail);
        }
        if Some(dst_ty.clone()) == rat_ty {
            let callee = if Some(src_ty.clone()) == bigint_ty {
                GID_RAT_FROM_INT
            } else {
                match src_ty {
                    RType::U8 => GID_RAT_FROM_U8,
                    RType::I32 => GID_RAT_FROM_I32,
                    RType::U32 => GID_RAT_FROM_U32,
                    RType::I64 => GID_RAT_FROM_I64,
                    RType::U64 => GID_RAT_FROM_U64,
                    RType::I128 => GID_RAT_FROM_I128,
                    RType::U128 => GID_RAT_FROM_U128,
                    other => bail!("Unsupported conv to rat from {other:?}"),
                }
            };
            return self.make_std_call(callee, vec![te], dst_ty.clone(), in_tail);
        }
        if Some(src_ty.clone()) == bigint_ty {
            let callee = match dst_ty {
                RType::U128 => GID_BIGINT_TO_U128,
                RType::I128 => GID_BIGINT_TO_I128,
                RType::U64 => GID_BIGINT_TO_U64,
                RType::U32 => GID_BIGINT_TO_U32,
                RType::U8 => GID_BIGINT_TO_U8,
                RType::I64 => GID_BIGINT_TO_I64,
                RType::I32 => GID_BIGINT_TO_I32,
                other => bail!("Unsupported conv from int to {other:?}"),
            };
            return self.make_std_call(
                callee,
                vec![te],
                RType::Result(Box::new(dst_ty.clone())),
                in_tail,
            );
        }
        if Some(src_ty.clone()) == rat_ty {
            let callee = match dst_ty {
                RType::U128 => GID_RAT_TO_U128,
                RType::I128 => GID_RAT_TO_I128,
                RType::U64 => GID_RAT_TO_U64,
                RType::I64 => GID_RAT_TO_I64,
                RType::U32 => GID_RAT_TO_U32,
                RType::I32 => GID_RAT_TO_I32,
                RType::U8 => GID_RAT_TO_U8,
                other => bail!("Unsupported conv from rat to {other:?}"),
            };
            return self.make_std_call(
                callee,
                vec![te],
                RType::Result(Box::new(dst_ty.clone())),
                in_tail,
            );
        }

        let widening = is_widening_scalar_conv(src_ty, dst_ty);
        let out_ty = if widening {
            dst_ty.clone()
        } else {
            RType::Result(Box::new(dst_ty.clone()))
        };
        Ok(TExpr {
            ty: out_ty,
            kind: TExprKind::TotalConv {
                src_ty: src_ty.clone(),
                dst_ty: dst_ty.clone(),
                widening,
                expr: Box::new(te),
            },
        })
    }
}
