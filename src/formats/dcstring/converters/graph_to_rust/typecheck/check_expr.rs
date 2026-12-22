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

//! Core StageL 3 / StageR 3 expression typechecking for [`FnChecker`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;
use crate::converters::graph_to_rust::types::{CanonEnumDef, CanonStructDef};

fn resolve_named_field_idx(
    sdef: &CanonStructDef,
    target: &SymRef,
) -> Result<usize> {
    match target {
        SymRef::Dc(fgid) => sdef
            .fields
            .iter()
            .position(|df| df.dc_id == Some(*fgid))
            .with_context(|| {
                format!(
                    "Unknown field Dc l{fgid} on named struct '{}'",
                    sdef.name
                )
            }),
        SymRef::Ident(fname) => sdef
            .fields
            .iter()
            .position(|df| !df.orig_name.is_empty() && df.orig_name == *fname)
            .with_context(|| {
                format!(
                    "Unknown field '{fname}' on named struct '{}'",
                    sdef.name
                )
            }),
    }
}

fn resolve_enum_variant_idx(
    edef: &CanonEnumDef,
    target: &SymRef,
) -> Result<usize> {
    match target {
        SymRef::Dc(vgid) => edef
            .variants
            .iter()
            .position(|v| v.dc_id == Some(*vgid))
            .with_context(|| {
                format!(
                    "Unknown variant Dc l{vgid} on enum '{}'",
                    edef.name
                )
            }),
        SymRef::Ident(vname) => edef
            .variants
            .iter()
            .position(|v| !v.orig_name.is_empty() && v.orig_name == *vname)
            .with_context(|| {
                format!("Unknown variant '{vname}' on enum '{}'", edef.name)
            }),
    }
}

impl<'a> FnChecker<'a> {
    pub(super) fn alloc_local(&mut self, name: &str, ty: RType, is_mut: bool) -> LocalId {
        let id = LocalId(self.locals.len());
        let rust_ident =
            format!("v{}_{}", id.0, sanitize_rust_ident_part(name));
        self.locals.push(LocalInfo {
            id,
            rust_ident,
            ty,
            is_mut,
            decl_loop_depth: self.loop_depth,
            captured_by_nested: false,
            stack_local_buf: false,
            buf_ref_param: false,
            is_ref_binding: false,
        });
        id
    }

    fn lookup_local(&self, name: &str) -> Option<LocalId> {
        self.lexical_vars
            .iter()
            .rev()
            .find_map(|(n, id)| (n == name).then_some(*id))
    }

    pub(super) fn lookup_nested_candidates(&self, name: &str) -> Vec<&NestedSig> {
        self.lexical_nested
            .iter()
            .rev()
            .filter(|ns| ns.name == name)
            .collect()
    }

    pub(super) fn match_call_params(
        param_tys: &[RType],
        is_slurpy: bool,
        arg_tys: &[RType],
    ) -> bool {
        if !is_slurpy {
            if param_tys.len() != arg_tys.len() {
                return false;
            }
            return param_tys
                .iter()
                .zip(arg_tys.iter())
                .all(|(p, a)| rtype_compat(a, p));
        }
        let Some((last_p, fixed_ps)) = param_tys.split_last() else {
            return false;
        };
        if arg_tys.len() < fixed_ps.len() {
            return false;
        }
        let RType::List(elem_p) = last_p else {
            return false;
        };
        fixed_ps
            .iter()
            .zip(arg_tys.iter())
            .all(|(p, a)| rtype_compat(a, p))
            && arg_tys
                .iter()
                .skip(fixed_ps.len())
                .all(|a| rtype_compat(a, elem_p))
    }

    pub(super) fn pack_slurpy_args(
        param_tys: &[RType],
        is_slurpy: bool,
        mut typed_args: Vec<TExpr>,
    ) -> Result<Vec<TExpr>> {
        if !is_slurpy {
            return Ok(typed_args);
        }
        let fixed_len = param_tys
            .len()
            .checked_sub(1)
            .context("Slurpy routine has zero parameters")?;
        let RType::List(elem_ty) = param_tys
            .last()
            .context("Missing slurpy list parameter")?
            .clone()
        else {
            bail!("Slurpy parameter is not l/T");
        };
        let tail_elems = typed_args.split_off(fixed_len);
        typed_args.push(TExpr {
            ty: RType::List(elem_ty.clone()),
            kind: TExprKind::List {
                elem_ty: *elem_ty,
                elems: tail_elems,
            },
        });
        Ok(typed_args)
    }

    pub(super) fn make_std_call(
        &self,
        callee_gid: u128,
        args: Vec<TExpr>,
        expected_ret_ty: RType,
        in_tail_pos: bool,
    ) -> Result<TExpr> {
        let rdef = self.env.routines.get(&callee_gid).with_context(|| {
            format!(
                "Standard-library operator routine {} is missing from GraphEnv",
                dc_gid_slug(callee_gid)
            )
        })?;
        let any_never = args.iter().any(|a| a.ty == RType::Never);
        let same_rust_repr = rdef.ret_ty == expected_ret_ty
            || matches!(
                (&rdef.ret_ty, &expected_ret_ty),
                (RType::List(a), RType::Dcs | RType::S) if **a == RType::Dc
            )
            || matches!(
                (&rdef.ret_ty, &expected_ret_ty),
                (RType::List(a), RType::List(b))
                    if matches!(a.as_ref(), RType::List(i) if **i == RType::Dc)
                        && matches!(b.as_ref(), RType::Dcs | RType::S)
            );
        if same_rust_repr {
            return Ok(TExpr {
                ty: if any_never {
                    RType::Never
                } else {
                    expected_ret_ty.clone()
                },
                kind: TExprKind::TopCall {
                    callee_gid,
                    args,
                    in_tail_pos: in_tail_pos && expected_ret_ty == self.ret_ty,
                },
            });
        }
        if matches!(&expected_ret_ty, RType::Option(_))
            && matches!(&rdef.ret_ty, RType::Tuple(ts) if ts.len() == 2 && ts.first() == Some(&RType::B))
        {
            let call_expr = TExpr {
                ty: if any_never {
                    RType::Never
                } else {
                    rdef.ret_ty.clone()
                },
                kind: TExprKind::TopCall {
                    callee_gid,
                    args,
                    in_tail_pos: false,
                },
            };
            return Ok(TExpr {
                ty: if any_never {
                    RType::Never
                } else {
                    expected_ret_ty
                },
                kind: TExprKind::BridgeS1Option(Box::new(call_expr)),
            });
        }
        if matches!(&expected_ret_ty, RType::Result(_))
            && matches!(&rdef.ret_ty, RType::Tuple(ts) if ts.len() == 3 && ts.first() == Some(&RType::B) && ts.get(2) == Some(&RType::U8))
        {
            let call_expr = TExpr {
                ty: if any_never {
                    RType::Never
                } else {
                    rdef.ret_ty.clone()
                },
                kind: TExprKind::TopCall {
                    callee_gid,
                    args,
                    in_tail_pos: false,
                },
            };
            return Ok(TExpr {
                ty: if any_never {
                    RType::Never
                } else {
                    expected_ret_ty
                },
                kind: TExprKind::BridgeS1Result(Box::new(call_expr)),
            });
        }
        bail!(
            "Stage 1 stdlib operator routine {} return type {:?} cannot bridge to StageR {:?}",
            dc_gid_slug(callee_gid),
            rdef.ret_ty,
            expected_ret_ty
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Unified StageL 3 / StageR 3 expression typechecker and stdlib operator lowering"
    )]
    pub(super) fn check_expr(
        &mut self,
        expr: &ExprNode,
        expected: Option<&RType>,
        in_tail: bool,
    ) -> Result<TExpr> {
        match expr {
            ExprNode::Bool(v) => Ok(TExpr {
                ty: RType::B,
                kind: TExprKind::Bool(*v),
            }),
            ExprNode::Int(lit) => {
                let ty = match lit {
                    IntLitValue::U8(_) => RType::U8,
                    IntLitValue::I32(_) => RType::I32,
                    IntLitValue::U32(_) => RType::U32,
                    IntLitValue::I64(_) => RType::I64,
                    IntLitValue::U64(_) => RType::U64,
                    IntLitValue::I128(_) => RType::I128,
                    IntLitValue::U128(_) => RType::U128,
                    IntLitValue::BigInt { .. } => {
                        let gid = self
                            .env
                            .std_targets
                            .bigint_struct_gid
                            .context("BigInt literal requires std/bigint::bigInt")?;
                        RType::PosStruct(gid)
                    }
                };
                Ok(TExpr {
                    ty,
                    kind: TExprKind::Int(lit.clone()),
                })
            }
            ExprNode::Bytes(b) => Ok(TExpr {
                ty: RType::List(Box::new(RType::U8)),
                kind: TExprKind::Bytes(b.clone()),
            }),
            ExprNode::StringLit(chars) => Ok(TExpr {
                ty: RType::S,
                kind: TExprKind::StringLit(chars.clone()),
            }),
            ExprNode::DcLit(dc_val) => Ok(TExpr {
                ty: RType::Dc,
                kind: TExprKind::DcLit(*dc_val),
            }),
            ExprNode::ErrorTag(tag) => Ok(TExpr {
                ty: RType::Error,
                kind: TExprKind::ErrorTag(*tag),
            }),
            ExprNode::List { elem_ty, elems } => {
                let c_elem = self.env.canonicalize_type(elem_ty, self.scope_id)?;
                let mut t_elems = Vec::with_capacity(elems.len());
                for e in elems {
                    let te = self.check_expr(e, Some(&c_elem), false)?;
                    ensure!(
                        rtype_compat(&te.ty, &c_elem),
                        "List element type {:?} incompatible with {:?}",
                        te.ty,
                        c_elem
                    );
                    t_elems.push(te);
                }
                let any_never = t_elems.iter().any(|e| e.ty == RType::Never);
                Ok(TExpr {
                    ty: if any_never {
                        RType::Never
                    } else {
                        RType::List(Box::new(c_elem.clone()))
                    },
                    kind: TExprKind::List {
                        elem_ty: c_elem,
                        elems: t_elems,
                    },
                })
            }
            ExprNode::TupleNew(elems) => {
                let exp_slots = match expected {
                    Some(RType::Tuple(ts)) if ts.len() == elems.len() => {
                        Some(ts.as_slice())
                    }
                    _ => None,
                };
                let mut t_elems = Vec::with_capacity(elems.len());
                let mut tys = Vec::with_capacity(elems.len());
                for (i, e) in elems.iter().enumerate() {
                    let slot_exp = exp_slots.and_then(|s| s.get(i));
                    let te = self.check_expr(e, slot_exp, false)?;
                    tys.push(te.ty.clone());
                    t_elems.push(te);
                }
                let any_never = tys.contains(&RType::Never);
                Ok(TExpr {
                    ty: if any_never {
                        RType::Never
                    } else {
                        RType::Tuple(tys)
                    },
                    kind: TExprKind::TupleNew(t_elems),
                })
            }
            ExprNode::PosStructNew { target, fields } => {
                let gid = self.env.resolve_type_sym(target, self.scope_id)?;
                let cty = self.env.rtype_for_type_gid(gid)?;
                if matches!(cty, RType::Dc | RType::U128 | RType::I128) {
                    ensure!(
                        fields.len() == 2,
                        "128-bit carrier structNew expects 2 u64 limbs, found {}",
                        fields.len()
                    );
                    let f0 = fields.first().context("Missing limb 0")?;
                    let f1 = fields.get(1).context("Missing limb 1")?;
                    let lo = self.check_expr(f0, Some(&RType::U64), false)?;
                    let hi = self.check_expr(f1, Some(&RType::U64), false)?;
                    let out_ty =
                        if lo.ty == RType::Never || hi.ty == RType::Never {
                            RType::Never
                        } else {
                            cty.clone()
                        };
                    return Ok(TExpr {
                        ty: out_ty,
                        kind: TExprKind::Carrier128New {
                            lo: Box::new(lo),
                            hi: Box::new(hi),
                            signed: cty == RType::I128,
                        },
                    });
                }
                let sdef = self.env.structs.get(&gid).with_context(|| {
                    format!("Unknown struct {}", dc_gid_slug(gid))
                })?;
                ensure!(
                    fields.len() == sdef.fields.len(),
                    "Struct '{}' expects {} fields, found {}",
                    sdef.name,
                    sdef.fields.len(),
                    fields.len()
                );
                let mut t_fields = Vec::with_capacity(fields.len());
                for (e, fdef) in fields.iter().zip(sdef.fields.iter()) {
                    let te = self.check_expr(e, Some(&fdef.ty), false)?;
                    ensure!(
                        rtype_compat(&te.ty, &fdef.ty),
                        "Struct '{}' field type mismatch: {:?} vs {:?}",
                        sdef.name,
                        te.ty,
                        fdef.ty
                    );
                    t_fields.push(te);
                }
                let any_never = t_fields.iter().any(|f| f.ty == RType::Never);
                Ok(TExpr {
                    ty: if any_never { RType::Never } else { cty },
                    kind: TExprKind::StructNew {
                        struct_gid: gid,
                        fields: t_fields,
                    },
                })
            }
            ExprNode::NamedStructNew { target, fields } => {
                let gid = self.env.resolve_type_sym(target, self.scope_id)?;
                let sdef = self.env.structs.get(&gid).with_context(|| {
                    format!("Unknown named struct {}", dc_gid_slug(gid))
                })?;
                ensure!(
                    sdef.is_named && fields.len() == sdef.fields.len(),
                    "Named struct '{}' expects {} fields, found {}",
                    sdef.name,
                    sdef.fields.len(),
                    fields.len()
                );
                // Evaluate in source order into temporary locals if out-of-order,
                // then assemble in declaration order!
                let mut in_decl_order = true;
                let mut seen_decl_idxs = BTreeSet::new();
                let mut source_checked = Vec::with_capacity(fields.len());
                for (si, fi) in fields.iter().enumerate() {
                    let decl_idx = resolve_named_field_idx(sdef, &fi.target)?;
                    ensure!(
                        seen_decl_idxs.insert(decl_idx),
                        "Duplicate field initializer {:?} on named struct '{}'",
                        fi.target,
                        sdef.name
                    );
                    if decl_idx != si {
                        in_decl_order = false;
                    }
                    let fty = sdef
                        .fields
                        .get(decl_idx)
                        .context("Field index out of bounds")?
                        .ty
                        .clone();
                    let te = self.check_expr(&fi.value, Some(&fty), false)?;
                    ensure!(
                        rtype_compat(&te.ty, &fty),
                        "Named struct '{}' field {:?} type mismatch: {:?} vs {:?}",
                        sdef.name,
                        fi.target,
                        te.ty,
                        fty
                    );
                    source_checked.push((decl_idx, fty, te));
                }

                let any_never = source_checked
                    .iter()
                    .any(|(_, _, te)| te.ty == RType::Never);
                let cty = RType::NamedStruct(gid);
                let out_ty = if any_never { RType::Never } else { cty.clone() };
                if in_decl_order {
                    let ordered: Vec<TExpr> =
                        source_checked.into_iter().map(|(_, _, te)| te).collect();
                    return Ok(TExpr {
                        ty: out_ty,
                        kind: TExprKind::StructNew {
                            struct_gid: gid,
                            fields: ordered,
                        },
                    });
                }

                let mut stmts = Vec::with_capacity(fields.len().saturating_add(1));
                let mut by_decl: BTreeMap<usize, (LocalId, RType)> =
                    BTreeMap::new();
                for (decl_idx, fty, te) in source_checked {
                    let c_stmt_ty = if te.ty == RType::Never {
                        RType::Never
                    } else {
                        RType::Void
                    };
                    let tmp_id = self.alloc_local("__ns_fld", fty.clone(), false);
                    stmts.push(TExpr {
                        ty: c_stmt_ty,
                        kind: TExprKind::Const {
                            id: tmp_id,
                            value: Box::new(te),
                        },
                    });
                    by_decl.insert(decl_idx, (tmp_id, fty));
                }
                let mut ordered_refs = Vec::with_capacity(fields.len());
                for di in 0..fields.len() {
                    let (lid, fty) = by_decl
                        .remove(&di)
                        .context("Missing named struct field initializer")?;
                    ordered_refs.push(TExpr {
                        ty: fty,
                        kind: TExprKind::LocalRef {
                            id: lid,
                            is_captured_outer: false,
                            move_last_use: false,
                        },
                    });
                }
                stmts.push(TExpr {
                    ty: cty,
                    kind: TExprKind::StructNew {
                        struct_gid: gid,
                        fields: ordered_refs,
                    },
                });
                Ok(TExpr {
                    ty: out_ty,
                    kind: TExprKind::Block(stmts),
                })
            }
            ExprNode::PosField { base, index } => {
                let tb = self.check_expr(base, None, false)?;
                let idx_usize =
                    usize::try_from(*index).context("Field index exceeds usize")?;
                match &tb.ty {
                    RType::Dc | RType::U128 | RType::I128 => {
                        ensure!(
                            *index <= 1,
                            "128-bit carrier limb index {index} out of range 0..=1"
                        );
                        Ok(TExpr {
                            ty: RType::U64,
                            kind: TExprKind::Carrier128Field {
                                base: Box::new(tb),
                                index: *index,
                            },
                        })
                    }
                    RType::Tuple(elems) => {
                        let slot_ty = elems
                            .get(idx_usize)
                            .with_context(|| {
                                format!(
                                    "Tuple field index {index} out of bounds (arity {})",
                                    elems.len()
                                )
                            })?
                            .clone();
                        let arity = elems.len();
                        Ok(TExpr {
                            ty: slot_ty,
                            kind: TExprKind::TupleField {
                                arity,
                                base: Box::new(tb),
                                index: idx_usize,
                            },
                        })
                    }
                    RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                        let sgid = *gid;
                        let sdef = self
                            .env
                            .structs
                            .get(&sgid)
                            .context("Unknown struct in PosField")?;
                        let slot_ty = sdef
                            .fields
                            .get(idx_usize)
                            .with_context(|| {
                                format!(
                                    "Struct '{}' field index {index} out of bounds",
                                    sdef.name
                                )
                            })?
                            .ty
                            .clone();
                        Ok(TExpr {
                            ty: slot_ty,
                            kind: TExprKind::StructField {
                                struct_gid: sgid,
                                base: Box::new(tb),
                                field_idx: idx_usize,
                            },
                        })
                    }
                    RType::Never => Ok(tb),
                    other => bail!("Cannot project positional field {index} from {other:?}"),
                }
            }
            ExprNode::NamedField { base, field } => {
                let tb = self.check_expr(base, None, false)?;
                if tb.ty == RType::Never {
                    return Ok(tb);
                }
                let RType::NamedStruct(sgid) = tb.ty else {
                    bail!(
                        "Named field {field:?} requires named struct, found {:?}",
                        tb.ty
                    );
                };
                let sdef = self
                    .env
                    .structs
                    .get(&sgid)
                    .context("Unknown named struct")?;
                let fidx = resolve_named_field_idx(sdef, field)?;
                let fty = sdef
                    .fields
                    .get(fidx)
                    .context("Field index out of bounds")?
                    .ty
                    .clone();
                Ok(TExpr {
                    ty: fty,
                    kind: TExprKind::StructField {
                        struct_gid: sgid,
                        base: Box::new(tb),
                        field_idx: fidx,
                    },
                })
            }
            ExprNode::PosWith { base, index, value } => {
                let tb = self.check_expr(base, None, false)?;
                let idx_usize =
                    usize::try_from(*index).context("With index exceeds usize")?;
                match tb.ty.clone() {
                    RType::Dc | RType::U128 | RType::I128 => {
                        ensure!(
                            *index <= 1,
                            "128-bit carrier with index {index} out of range 0..=1"
                        );
                        let tv = self.check_expr(value, Some(&RType::U64), false)?;
                        let base_ty = tb.ty.clone();
                        let out_ty = if tv.ty == RType::Never {
                            RType::Never
                        } else {
                            base_ty.clone()
                        };
                        Ok(TExpr {
                            ty: out_ty,
                            kind: TExprKind::Carrier128With {
                                base: Box::new(tb),
                                index: *index,
                                value: Box::new(tv),
                                signed: base_ty == RType::I128,
                            },
                        })
                    }
                    RType::Tuple(elems) => {
                        let slot_ty = elems
                            .get(idx_usize)
                            .context("Tuple with index out of bounds")?
                            .clone();
                        let tv = self.check_expr(value, Some(&slot_ty), false)?;
                        let out_ty = if tv.ty == RType::Never {
                            RType::Never
                        } else {
                            RType::Tuple(elems.clone())
                        };
                        Ok(TExpr {
                            ty: out_ty,
                            kind: TExprKind::TupleWith {
                                elem_tys: elems,
                                base: Box::new(tb),
                                index: idx_usize,
                                value: Box::new(tv),
                            },
                        })
                    }
                    RType::PosStruct(sgid) | RType::NamedStruct(sgid) => {
                        let sdef = self
                            .env
                            .structs
                            .get(&sgid)
                            .context("Unknown struct in PosWith")?;
                        let slot_ty = sdef
                            .fields
                            .get(idx_usize)
                            .context("Struct with index out of bounds")?
                            .ty
                            .clone();
                        let tv = self.check_expr(value, Some(&slot_ty), false)?;
                        let out_ty = if tv.ty == RType::Never {
                            RType::Never
                        } else {
                            tb.ty.clone()
                        };
                        Ok(TExpr {
                            ty: out_ty,
                            kind: TExprKind::StructWith {
                                struct_gid: sgid,
                                base: Box::new(tb),
                                field_idx: idx_usize,
                                value: Box::new(tv),
                            },
                        })
                    }
                    RType::Never => Ok(tb),
                    other => bail!("Cannot functional-update slot {index} on {other:?}"),
                }
            }
            ExprNode::NamedWith { base, field, value } => {
                let tb = self.check_expr(base, None, false)?;
                if tb.ty == RType::Never {
                    return Ok(tb);
                }
                let RType::NamedStruct(sgid) = tb.ty else {
                    bail!(
                        "Named with {field:?} requires named struct, found {:?}",
                        tb.ty
                    );
                };
                let sdef = self
                    .env
                    .structs
                    .get(&sgid)
                    .context("Unknown named struct")?;
                let fidx = resolve_named_field_idx(sdef, field)?;
                let slot_ty = sdef
                    .fields
                    .get(fidx)
                    .context("Field index out of bounds")?
                    .ty
                    .clone();
                let tv = self.check_expr(value, Some(&slot_ty), false)?;
                let out_ty = if tv.ty == RType::Never {
                    RType::Never
                } else {
                    RType::NamedStruct(sgid)
                };
                Ok(TExpr {
                    ty: out_ty,
                    kind: TExprKind::StructWith {
                        struct_gid: sgid,
                        base: Box::new(tb),
                        field_idx: fidx,
                        value: Box::new(tv),
                    },
                })
            }
            ExprNode::BufNew { elem_ty, cap } => {
                let c_elem = self.env.canonicalize_type(elem_ty, self.scope_id)?;
                let t_cap = self.check_expr(cap, Some(&RType::U64), false)?;
                let out_ty = if t_cap.ty == RType::Never {
                    RType::Never
                } else {
                    RType::Buf(Box::new(c_elem.clone()))
                };
                Ok(TExpr {
                    ty: out_ty,
                    kind: TExprKind::BufNew {
                        elem_ty: c_elem,
                        cap: Box::new(t_cap),
                    },
                })
            }
            ExprNode::ValueRef { ty, target } => {
                let explicit_ty = match ty {
                    Some(rt) => Some(self.env.canonicalize_type(rt, self.scope_id)?),
                    None => None,
                };
                let wanted_ty = explicit_ty.as_ref().or(expected);
                if let SymRef::Ident(name) = target {
                    if let Some(lid) = self.lookup_local(name) {
                        let lty = self
                            .locals
                            .get(lid.0)
                            .context("LocalId out of bounds")?
                            .ty
                            .clone();
                        if let Some(ref et) = explicit_ty {
                            ensure!(
                                &lty == et,
                                "Local '{name}' type {lty:?} != annotation {et:?}"
                            );
                        }
                        return Ok(TExpr {
                            ty: lty,
                            kind: TExprKind::LocalRef {
                                id: lid,
                                is_captured_outer: false,
                                move_last_use: false,
                            },
                        });
                    }
                    if let Some((outer_id, _, oty)) =
                        self.captured_outer_vars.get(name).cloned()
                    {
                        if let Some(ref et) = explicit_ty {
                            ensure!(
                                &oty == et,
                                "Captured local '{name}' type {oty:?} != annotation {et:?}"
                            );
                        }
                        return Ok(TExpr {
                            ty: oty,
                            kind: TExprKind::LocalRef {
                                id: outer_id,
                                is_captured_outer: true,
                                move_last_use: false,
                            },
                        });
                    }
                }
                let cands = self.env.resolve_const_candidates(target, self.scope_id)?;
                let chosen = if cands.len() == 1 {
                    *cands.first().context("Empty const candidates")?
                } else if let Some(wt) = wanted_ty {
                    cands
                        .into_iter()
                        .find(|g| self.env.consts.get(g).is_some_and(|c| &c.ty == wt))
                        .context("No overloaded top-level const matches expected type")?
                } else {
                    bail!("Ambiguous overloaded top-level const reference {target:?}")
                };
                let cdef = self
                    .env
                    .consts
                    .get(&chosen)
                    .context("Missing const in GraphEnv")?;
                Ok(TExpr {
                    ty: cdef.ty.clone(),
                    kind: TExprKind::TopConstRef(chosen),
                })
            }
            ExprNode::Let { ty, name, init } => {
                let cty = self.env.canonicalize_type(ty, self.scope_id)?;
                let t_init = match init {
                    Some(e) => {
                        let te = self.check_expr(e, Some(&cty), false)?;
                        ensure!(
                            rtype_compat(&te.ty, &cty),
                            "let '{name}' init type {:?} != {cty:?}",
                            te.ty
                        );
                        Some(Box::new(te))
                    }
                    None => None,
                };
                let init_never =
                    t_init.as_ref().is_some_and(|e| e.ty == RType::Never);
                let lid = self.alloc_local(name, cty, true);
                self.lexical_vars.push((name.clone(), lid));
                Ok(TExpr {
                    ty: if init_never {
                        RType::Never
                    } else {
                        RType::Void
                    },
                    kind: TExprKind::Let {
                        id: lid,
                        init: t_init,
                    },
                })
            }
            ExprNode::Const { ty, name, value } => {
                let cty = self.env.canonicalize_type(ty, self.scope_id)?;
                let tv = self.check_expr(value, Some(&cty), false)?;
                ensure!(
                    rtype_compat(&tv.ty, &cty),
                    "const '{name}' value type {:?} != {cty:?}",
                    tv.ty
                );
                let val_never = tv.ty == RType::Never;
                let lid = self.alloc_local(name, cty, false);
                self.lexical_vars.push((name.clone(), lid));
                Ok(TExpr {
                    ty: if val_never {
                        RType::Never
                    } else {
                        RType::Void
                    },
                    kind: TExprKind::Const {
                        id: lid,
                        value: Box::new(tv),
                    },
                })
            }
            ExprNode::Set { ty, name, value } => {
                let lid = self.lookup_local(name).with_context(|| {
                    format!("Assignment to undeclared local variable '{name}'")
                })?;
                let lty = self
                    .locals
                    .get(lid.0)
                    .context("LocalId out of bounds")?
                    .ty
                    .clone();
                if let Some(info) = self.locals.get_mut(lid.0) {
                    info.is_mut = true;
                }
                if let Some(rt) = ty {
                    let ety = self.env.canonicalize_type(rt, self.scope_id)?;
                    ensure!(ety == lty, "set '{name}' annotation {ety:?} != {lty:?}");
                }
                let tv = self.check_expr(value, Some(&lty), false)?;
                ensure!(
                    rtype_compat(&tv.ty, &lty),
                    "set '{name}' value {:?} != {lty:?}",
                    tv.ty
                );
                let val_never = tv.ty == RType::Never;
                Ok(TExpr {
                    ty: if val_never {
                        RType::Never
                    } else {
                        RType::Void
                    },
                    kind: TExprKind::Set {
                        id: lid,
                        value: Box::new(tv),
                    },
                })
            }
            ExprNode::NestedRoutine(nr) => {
                let nid = self.check_nested_routine_decl(nr)?;
                Ok(TExpr {
                    ty: RType::Void,
                    kind: TExprKind::NestedRoutineDef(nid),
                })
            }
            ExprNode::InlineCall { routine, args } => {
                let nid = self.check_nested_routine_decl(routine)?;
                let sym = SymRef::Ident(routine.name.clone());
                self.check_call(&sym, args, in_tail, Some(nid))
            }
            ExprNode::Call { target, args } => {
                self.check_call(target, args, in_tail, None)
            }
            ExprNode::Block(stmts) => {
                if stmts.is_empty() {
                    return Ok(TExpr {
                        ty: RType::Void,
                        kind: TExprKind::Nop,
                    });
                }
                let saved_vars_len = self.lexical_vars.len();
                let saved_nested_len = self.lexical_nested.len();

                // Pre-register nested routine signatures in this block so mutual
                // or forward calls among sibling nested routines resolve cleanly
                // (`stager3_to_stagel3.sl3:9417-9459`).
                let mut pre_nested_ids: BTreeMap<usize, NestedRoutineId> =
                    BTreeMap::new();
                for (idx, st) in stmts.iter().enumerate() {
                    if let ExprNode::NestedRoutine(nr) = st {
                        let nid = NestedRoutineId(self.nested_defs.len());
                        let ret_ty =
                            self.env.canonicalize_type(&nr.ret_ty, self.scope_id)?;
                        let mut param_tys = Vec::with_capacity(nr.params.len());
                        for p in &nr.params {
                            param_tys.push(
                                self.env.canonicalize_type(&p.ty, self.scope_id)?,
                            );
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
                        pre_nested_ids.insert(idx, nid);
                    }
                }

                // First check non-NestedRoutine statements sequentially while
                // collecting all block-declared variables (`routVars` in `f1681`)
                // so nested routines in the block can capture any block binding.
                let mut pending_nested: Vec<(usize, NestedRoutineId, &RawRoutineDecl)> =
                    Vec::new();
                let mut t_stmts = Vec::with_capacity(stmts.len());
                let last_idx = stmts.len().saturating_sub(1);
                let mut block_ty = RType::Void;

                for (idx, st) in stmts.iter().enumerate() {
                    let is_last = idx == last_idx;
                    if let ExprNode::NestedRoutine(nr) = st {
                        let nid = *pre_nested_ids
                            .get(&idx)
                            .context("Missing pre-registered NestedRoutineId")?;
                        pending_nested.push((idx, nid, nr));
                        t_stmts.push(TExpr {
                            ty: RType::Void,
                            kind: TExprKind::NestedRoutineDef(nid),
                        });
                        if is_last {
                            block_ty = RType::Void;
                        }
                    } else {
                        let ts = self.check_expr(
                            st,
                            if is_last { expected } else { None },
                            is_last && in_tail,
                        )?;
                        if ts.ty == RType::Never {
                            block_ty = RType::Never;
                        } else if is_last && block_ty != RType::Never {
                            block_ty = ts.ty.clone();
                        }
                        t_stmts.push(ts);
                    }
                }

                for (_, nid, nr) in pending_nested {
                    self.populate_pre_registered_nested_routine(nid, nr)?;
                }

                self.lexical_vars.truncate(saved_vars_len);
                self.lexical_nested.truncate(saved_nested_len);
                Ok(TExpr {
                    ty: block_ty,
                    kind: TExprKind::Block(t_stmts),
                })
            }
            ExprNode::If {
                cond,
                then_br,
                else_br,
            } => {
                let tc = self.check_expr(cond, Some(&RType::B), false)?;
                let tt = self.check_expr(then_br, expected, in_tail)?;
                let te = self.check_expr(else_br, expected, in_tail)?;
                let ty = if tc.ty == RType::Never {
                    RType::Never
                } else if tt.ty == RType::Never {
                    te.ty.clone()
                } else if te.ty == RType::Never || tt.ty == te.ty {
                    tt.ty.clone()
                } else {
                    bail!("If branch type mismatch: {:?} vs {:?}", tt.ty, te.ty)
                };
                Ok(TExpr {
                    ty,
                    kind: TExprKind::If {
                        cond: Box::new(tc),
                        then_br: Box::new(tt),
                        else_br: Box::new(te),
                    },
                })
            }
            ExprNode::While { cond, body } => {
                self.loop_depth = self.loop_depth.saturating_add(1);
                let tc = self.check_expr(cond, Some(&RType::B), false)?;
                let tb = self.check_expr(body, Some(&RType::Void), false)?;
                self.loop_depth = self.loop_depth.saturating_sub(1);
                Ok(TExpr {
                    ty: RType::Void,
                    kind: TExprKind::While {
                        cond: Box::new(tc),
                        body: Box::new(tb),
                    },
                })
            }
            ExprNode::ForEach {
                elem_ty,
                elem_name,
                list,
                body,
            } => {
                let c_elem = self.env.canonicalize_type(elem_ty, self.scope_id)?;
                let tl = self.check_expr(
                    list,
                    Some(&RType::List(Box::new(c_elem.clone()))),
                    false,
                )?;
                let saved_vars_len = self.lexical_vars.len();
                self.loop_depth = self.loop_depth.saturating_add(1);
                let elem_lid = self.alloc_local(elem_name, c_elem, false);
                self.lexical_vars.push((elem_name.clone(), elem_lid));
                let tb = self.check_expr(body, Some(&RType::Void), false)?;
                self.loop_depth = self.loop_depth.saturating_sub(1);
                self.lexical_vars.truncate(saved_vars_len);
                Ok(TExpr {
                    ty: RType::Void,
                    kind: TExprKind::ForEach {
                        elem_local: elem_lid,
                        list: Box::new(tl),
                        body: Box::new(tb),
                    },
                })
            }
            ExprNode::Break => Ok(TExpr {
                ty: RType::Never,
                kind: TExprKind::Break,
            }),
            ExprNode::Continue => Ok(TExpr {
                ty: RType::Never,
                kind: TExprKind::Continue,
            }),
            ExprNode::Return(val) => {
                let tv = match val {
                    Some(e) => {
                        let rty = self.ret_ty.clone();
                        let te = self.check_expr(e, Some(&rty), true)?;
                        if matches!(te.kind, TExprKind::SelfTailCall(_)) {
                            return Ok(te);
                        }
                        Some(Box::new(te))
                    }
                    None => None,
                };
                Ok(TExpr {
                    ty: RType::Never,
                    kind: TExprKind::Return(tv),
                })
            }
            ExprNode::Fault => Ok(TExpr {
                ty: RType::Never,
                kind: TExprKind::Fault,
            }),
            ExprNode::Nop => Ok(TExpr {
                ty: RType::Void,
                kind: TExprKind::Nop,
            }),
            ExprNode::Unary { op_sid, arg } => {
                self.check_unary_op(*op_sid, arg, in_tail)
            }
            ExprNode::Binary {
                op_sid,
                left,
                right,
            } => self.check_binary_op(*op_sid, left, right, in_tail),
            ExprNode::Ternary { op_sid, a, b, c } => {
                self.check_ternary_op(*op_sid, a, b, c, in_tail)
            }
            ExprNode::CheckedConv { dst_ty, expr } => {
                let c_dst = self.env.canonicalize_type(dst_ty, self.scope_id)?;
                let te = self.check_expr(expr, None, false)?;
                let src_ty = te.ty.clone();
                if src_ty == RType::Never {
                    return Ok(te);
                }
                Ok(TExpr {
                    ty: c_dst.clone(),
                    kind: TExprKind::CheckedConv {
                        src_ty,
                        dst_ty: c_dst,
                        expr: Box::new(te),
                    },
                })
            }
            ExprNode::Bitcast { dst_ty, expr } => {
                let c_dst = self.env.canonicalize_type(dst_ty, self.scope_id)?;
                let te = self.check_expr(expr, None, false)?;
                let src_ty = te.ty.clone();
                if src_ty == RType::Never {
                    return Ok(te);
                }
                Ok(TExpr {
                    ty: c_dst.clone(),
                    kind: TExprKind::Bitcast {
                        src_ty,
                        dst_ty: c_dst,
                        expr: Box::new(te),
                    },
                })
            }
            ExprNode::TotalConv { dst_ty, expr } => {
                let c_dst = self.env.canonicalize_type(dst_ty, self.scope_id)?;
                let te = self.check_expr(expr, None, false)?;
                let src_ty = te.ty.clone();
                if src_ty == RType::Never {
                    return Ok(te);
                }
                self.check_total_conv(te, &src_ty, &c_dst, in_tail)
            }
            ExprNode::EnumVariant {
                target,
                variant,
                payload,
            } => {
                let egid = self.env.resolve_type_sym(target, self.scope_id)?;
                let edef = self.env.enums.get(&egid).with_context(|| {
                    format!("Unknown enum {}", dc_gid_slug(egid))
                })?;
                let vidx = resolve_enum_variant_idx(edef, variant)?;
                let vdef = edef
                    .variants
                    .get(vidx)
                    .context("Variant index out of bounds")?;
                let boxed_arc = vdef.boxed_arc;
                let expected_pay = vdef.payload.clone();
                let t_pay = match (payload, expected_pay) {
                    (Some(pe), Some(pty)) => {
                        let tp = self.check_expr(pe, Some(&pty), false)?;
                        if tp.ty == RType::Never {
                            return Ok(tp);
                        }
                        ensure!(
                            rtype_compat(&tp.ty, &pty),
                            "Enum variant {variant:?} payload {:?} != {pty:?}",
                            tp.ty
                        );
                        Some(Box::new(tp))
                    }
                    (None, None) => None,
                    _ => bail!(
                        "Enum '{}::{variant:?}' payload presence mismatch",
                        edef.name
                    ),
                };
                Ok(TExpr {
                    ty: RType::Enum(egid),
                    kind: TExprKind::EnumVariant {
                        enum_gid: egid,
                        variant_idx: vidx,
                        boxed_arc,
                        payload: t_pay,
                    },
                })
            }
            ExprNode::OptionNone(inner) => {
                let c_in = self.env.canonicalize_type(inner, self.scope_id)?;
                Ok(TExpr {
                    ty: RType::Option(Box::new(c_in)),
                    kind: TExprKind::OptionNone,
                })
            }
            ExprNode::OptionSome { inner_ty, value } => {
                let c_in = self.env.canonicalize_type(inner_ty, self.scope_id)?;
                let tv = self.check_expr(value, Some(&c_in), false)?;
                if tv.ty == RType::Never {
                    return Ok(tv);
                }
                Ok(TExpr {
                    ty: RType::Option(Box::new(c_in)),
                    kind: TExprKind::OptionSome(Box::new(tv)),
                })
            }
            ExprNode::ResultOk { ok_ty, value } => {
                let c_ok = self.env.canonicalize_type(ok_ty, self.scope_id)?;
                let tv = self.check_expr(value, Some(&c_ok), false)?;
                if tv.ty == RType::Never {
                    return Ok(tv);
                }
                Ok(TExpr {
                    ty: RType::Result(Box::new(c_ok)),
                    kind: TExprKind::ResultOk(Box::new(tv)),
                })
            }
            ExprNode::ResultErr { ok_ty, err } => {
                let c_ok = self.env.canonicalize_type(ok_ty, self.scope_id)?;
                let te = self.check_expr(err, Some(&RType::Error), false)?;
                if te.ty == RType::Never {
                    return Ok(te);
                }
                Ok(TExpr {
                    ty: RType::Result(Box::new(c_ok)),
                    kind: TExprKind::ResultErr(Box::new(te)),
                })
            }
            ExprNode::WrapNominal { target_ty, inner } => {
                let c_dst = self.env.canonicalize_type(target_ty, self.scope_id)?;
                let RType::Brand(bgid) = c_dst else {
                    bail!("wrap expects nominal brand type, found {c_dst:?}");
                };
                let bdef = self
                    .env
                    .brands
                    .get(&bgid)
                    .context("Unknown brand")?
                    .inner_ty
                    .clone();
                let ti = self.check_expr(inner, Some(&bdef), false)?;
                if ti.ty == RType::Never {
                    return Ok(ti);
                }
                Ok(TExpr {
                    ty: RType::Brand(bgid),
                    kind: TExprKind::WrapBrand {
                        brand_gid: bgid,
                        inner: Box::new(ti),
                    },
                })
            }
            ExprNode::UnwrapNominal(inner) => {
                let ti = self.check_expr(inner, None, false)?;
                if ti.ty == RType::Never {
                    return Ok(ti);
                }
                let RType::Brand(bgid) = ti.ty else {
                    bail!("unwrap expects nominal brand value, found {:?}", ti.ty);
                };
                let inner_ty = self
                    .env
                    .brands
                    .get(&bgid)
                    .context("Unknown brand")?
                    .inner_ty
                    .clone();
                Ok(TExpr {
                    ty: inner_ty,
                    kind: TExprKind::UnwrapBrand(Box::new(ti)),
                })
            }
            ExprNode::Match {
                scrutinee,
                arms,
                fallback,
            } => {
                let t_scr = self.check_expr(scrutinee, None, false)?;
                if t_scr.ty == RType::Never {
                    return Ok(t_scr);
                }
                let (domain, variants): (
                    TMatchDomain,
                    Vec<(String, Option<u128>, Option<RType>)>,
                ) = match &t_scr.ty {
                    RType::Option(inner) => (
                        TMatchDomain::Option((**inner).clone()),
                        vec![
                            ("none".to_owned(), None, None),
                            (
                                "some".to_owned(),
                                None,
                                Some((**inner).clone()),
                            ),
                        ],
                    ),
                    RType::Result(ok_ty) => (
                        TMatchDomain::Result((**ok_ty).clone()),
                        vec![
                            (
                                "ok".to_owned(),
                                None,
                                if **ok_ty == RType::Void {
                                    None
                                } else {
                                    Some((**ok_ty).clone())
                                },
                            ),
                            ("err".to_owned(), None, Some(RType::Error)),
                        ],
                    ),
                    RType::Error => (
                        TMatchDomain::Error,
                        [
                            "overflow",
                            "divisionByZero",
                            "outOfBounds",
                            "frozenBuffer",
                            "invalidEncoding",
                            "numberOutsideDcRange",
                            "parseFailure",
                            "unexpectedNone",
                            "numberOutsideShortDcRange",
                            "numberOutsideFormatRange",
                            "numberOutsideUnicodeRange",
                        ]
                        .into_iter()
                        .map(|s| (s.to_owned(), None, None))
                        .collect(),
                    ),
                    RType::Enum(egid) => {
                        let edef = self
                            .env
                            .enums
                            .get(egid)
                            .context("Unknown enum in match")?;
                        let vs = edef
                            .variants
                            .iter()
                            .map(|v| {
                                (
                                    v.orig_name.clone(),
                                    v.dc_id,
                                    v.payload.clone(),
                                )
                            })
                            .collect();
                        (TMatchDomain::Enum(*egid), vs)
                    }
                    other => bail!("Cannot match on type {other:?}"),
                };

                let mut out_ty: Option<RType> = None;
                let mut unify = |aty: &RType| -> Result<()> {
                    if *aty == RType::Never {
                        return Ok(());
                    }
                    if let Some(ref cur) = out_ty {
                        ensure!(
                            cur == aty,
                            "Match arm type mismatch: {cur:?} vs {aty:?}"
                        );
                    } else {
                        out_ty = Some(aty.clone());
                    }
                    Ok(())
                };

                let mut t_arms = Vec::with_capacity(arms.len());
                let mut seen_vidxs = BTreeSet::new();
                for arm in arms {
                    let vidx = match &arm.variant {
                        SymRef::Dc(vgid) => variants
                            .iter()
                            .position(|(_, vd, _)| *vd == Some(*vgid))
                            .with_context(|| {
                                format!("Unknown match arm variant Dc l{vgid}")
                            })?,
                        SymRef::Ident(vnm) => variants
                            .iter()
                            .position(|(vn, _, _)| {
                                !vn.is_empty() && vn == vnm
                            })
                            .with_context(|| {
                                format!("Unknown match arm variant '{vnm}'")
                            })?,
                    };
                    ensure!(
                        seen_vidxs.insert(vidx),
                        "Duplicate match arm variant {:?}",
                        arm.variant
                    );
                    let (_, _, expected_pay) =
                        variants.get(vidx).context("Variant index out of bounds")?;
                    let saved_vars_len = self.lexical_vars.len();
                    let bind_local = match (&arm.bind, expected_pay) {
                        (Some((braw, bname)), Some(pty)) => {
                            let bty =
                                self.env.canonicalize_type(braw, self.scope_id)?;
                            ensure!(
                                &bty == pty,
                                "Match arm {:?} bind type {bty:?} != {pty:?}",
                                arm.variant
                            );
                            let lid = self.alloc_local(bname, bty, false);
                            self.lexical_vars.push((bname.clone(), lid));
                            Some(lid)
                        }
                        (None, None) => None,
                        _ => bail!(
                            "Match arm {:?} payload binding mismatch",
                            arm.variant
                        ),
                    };
                    let tbody = self.check_expr(&arm.body, expected, in_tail)?;
                    self.lexical_vars.truncate(saved_vars_len);
                    unify(&tbody.ty)?;
                    t_arms.push(TMatchArm {
                        variant_idx: vidx,
                        bind_local,
                        body: tbody,
                    });
                }

                let t_fb = match fallback {
                    Some(fb) => {
                        let tf = self.check_expr(fb, expected, in_tail)?;
                        unify(&tf.ty)?;
                        Some(Box::new(tf))
                    }
                    None => None,
                };

                Ok(TExpr {
                    // Reason for fallback: a 0-arm uninhabited match evaluates to bottom type `RType::Never`.
                    ty: out_ty.unwrap_or(RType::Never),
                    kind: TExprKind::Match {
                        domain,
                        scrutinee: Box::new(t_scr),
                        arms: t_arms,
                        fallback: t_fb,
                        borrow_scrutinee: false,
                    },
                })
            }
            ExprNode::Propagate(inner) => {
                let ti = self.check_expr(inner, None, false)?;
                if ti.ty == RType::Never {
                    return Ok(ti);
                }
                match &ti.ty {
                    RType::Option(ok_ty) => {
                        let fn_ret_is_option = match self.ret_ty {
                            RType::Option(_) => true,
                            RType::Result(_) => false,
                            ref other => {
                                bail!("Cannot use Option '?' in routine returning {other:?}")
                            }
                        };
                        Ok(TExpr {
                            ty: (**ok_ty).clone(),
                            kind: TExprKind::Propagate {
                                src_is_option: true,
                                fn_ret_is_option,
                                inner: Box::new(ti),
                            },
                        })
                    }
                    RType::Result(ok_ty) => {
                        ensure!(
                            matches!(self.ret_ty, RType::Result(_)),
                            "Cannot use Result '?' in routine returning {:?}",
                            self.ret_ty
                        );
                        Ok(TExpr {
                            ty: (**ok_ty).clone(),
                            kind: TExprKind::Propagate {
                                src_is_option: false,
                                fn_ret_is_option: false,
                                inner: Box::new(ti),
                            },
                        })
                    }
                    other => bail!("Cannot apply '?' to {other:?}"),
                }
            }
        }
    }
}
