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

//! Static type checker, overload resolver, self-tail / mutual-tail-SCC
//! analyzer, and reverse-liveness last-use move pass for [`GraphEnv`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet};

use ctb_formats_dcdata::dc::{
    DC_ADD_OP, DC_BIT_AND_OP, DC_BIT_NOT_OP, DC_BIT_OR_OP, DC_BIT_XOR_OP,
    DC_BYTE_LEN_OP, DC_CLZ_OP, DC_CTZ_OP, DC_DC_FROM_U128_OP, DC_DCS_FROM_S_OP,
    DC_DIV_OP, DC_EQ_OP, DC_GE_OP, DC_GT_OP, DC_LE_OP, DC_LOGICAL_AND_OP,
    DC_LOGICAL_NOT_OP, DC_LOGICAL_OR_OP, DC_LT_OP, DC_MAKE_RAT_OP, DC_MUL_OP,
    DC_NE_OP, DC_NEG_OP, DC_OPTION_IS_NONE_OP, DC_OPTION_IS_SOME_OP,
    DC_OPTION_OK_OR_OP, DC_POPCNT_OP, DC_REM_OP, DC_REQUEST_HOST_CAPABILITY_OP,
    DC_RESULT_IS_ERR_OP, DC_RESULT_IS_OK_OP, DC_ROTL_OP, DC_ROTR_OP,
    DC_S_FROM_DCS_OP, DC_SEQ_CONCAT_OP, DC_SEQ_EXPLODE_OP, DC_SEQ_GET_OP,
    DC_SEQ_IMPLODE_OP, DC_SEQ_LEN_OP, DC_SEQ_SLICE_OP, DC_SHL_OP, DC_SHR_OP,
    DC_STAGEL_BUF_EXTEND, DC_STAGEL_BUF_FILL, DC_STAGEL_BUF_FREEZE,
    DC_STAGEL_BUF_PUSH, DC_STAGEL_BUF_SET, DC_SUB_OP, DC_TOTAL_ADD_OP,
    DC_TOTAL_BUF_SET_OP, DC_TOTAL_DIV_OP, DC_TOTAL_MOD_OP, DC_TOTAL_MUL_OP,
    DC_TOTAL_NEG_OP, DC_TOTAL_SEQ_GET_OP, DC_TOTAL_SEQ_SLICE_OP,
    DC_TOTAL_SHL_OP, DC_TOTAL_SHR_OP, DC_TOTAL_SUB_OP, DC_TOTAL_TRUNC_REM_OP,
    DC_U128_FROM_DC_OP, DC_UNWRAP_OR_OP, DC_WRAP_ADD_OP, DC_WRAP_MUL_OP,
    DC_WRAP_SUB_OP, SHORT_DC_REGION_END, SHORT_DC_REGION_START,
};

use super::ast::{
    CrateBucket, ExprNode, IntLitValue, RType, RawRoutineDecl, SymRef,
    dc_gid_slug, sanitize_rust_ident_part,
};
use super::types::GraphEnv;

const fn sid(c: ctb_formats_dcdata::DcChar) -> u32 {
    let u = c.to_u128();
    assert!(
        u >= SHORT_DC_REGION_START && u <= SHORT_DC_REGION_END,
        "sid() requires a compile-time Short Dc constant"
    );
    let diff = u.saturating_sub(SHORT_DC_REGION_START);
    let [b0, b1, b2, b3, ..] = diff.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

// Permanent System-graph entity IDs used by `stager3_to_stagel3.sl3` for
// StageR 3 built-in operators outside zero-cost 128-bit scalar carriers.
const GID_BIGINT_FROM_U64: u128 = 8_589_982_093;
const GID_BIGINT_FROM_U32: u128 = 8_589_982_094;
const GID_BIGINT_FROM_U8: u128 = 8_589_982_095;
const GID_BIGINT_FROM_U128: u128 = 8_589_982_096;
const GID_BIGINT_FROM_I128: u128 = 8_589_982_097;
const GID_BIGINT_FROM_I64: u128 = 8_589_982_098;
const GID_BIGINT_FROM_I32: u128 = 8_589_982_099;
const GID_BIGINT_TO_U128: u128 = 8_589_982_101;
const GID_BIGINT_TO_I128: u128 = 8_589_982_102;
const GID_BIGINT_TO_U64: u128 = 8_589_982_103;
const GID_BIGINT_TO_U32: u128 = 8_589_982_104;
const GID_BIGINT_TO_U8: u128 = 8_589_982_105;
const GID_BIGINT_TO_I64: u128 = 8_589_982_106;
const GID_BIGINT_TO_I32: u128 = 8_589_982_107;
const GID_BIGINT_LT: u128 = 8_589_982_113;
const GID_BIGINT_NEG: u128 = 8_589_982_117;
const GID_BIGINT_ADD: u128 = 8_589_982_122;
const GID_BIGINT_DIV: u128 = 8_589_982_127;
const GID_BIGINT_REM: u128 = 8_589_982_128;
const GID_BIGINT_MOD: u128 = 8_589_982_129;

const GID_DCMST_BYTE_LEN: u128 = 8_589_982_134;
const GID_DCMST_TRY_DCS_FROM_S: u128 = 8_589_982_135;
const GID_DCMST_S_FROM_DCS: u128 = 8_589_982_136;
const GID_DCMST_EXPLODE: u128 = 8_589_982_139;
const GID_DCMST_IMPLODE: u128 = 8_589_982_140;
const GID_DCMST_DCS_FROM_S: u128 = 8_589_984_707;
const GID_DCMST_REQ_CAP: u128 = 8_589_992_731;

const GID_DCS_U128_FROM_DC: u128 = 8_589_982_142;
const GID_DCS_GET: u128 = 8_589_982_143;
const GID_DCS_SLICE: u128 = 8_589_982_144;
const GID_DCS_EXPLODE: u128 = 8_589_982_145;
const GID_DCS_IMPLODE: u128 = 8_589_982_146;
const GID_DCS_DC_FROM_U128: u128 = 8_589_984_708;

const GID_RAT_MAKE: u128 = 8_589_982_151;
const GID_RAT_FROM_INT: u128 = 8_589_982_153;
const GID_RAT_FROM_U8: u128 = 8_589_982_154;
const GID_RAT_FROM_I32: u128 = 8_589_982_155;
const GID_RAT_FROM_U32: u128 = 8_589_982_156;
const GID_RAT_FROM_I64: u128 = 8_589_982_157;
const GID_RAT_FROM_U64: u128 = 8_589_982_158;
const GID_RAT_FROM_I128: u128 = 8_589_982_159;
const GID_RAT_FROM_U128: u128 = 8_589_982_160;
const GID_RAT_TO_INT: u128 = 8_589_982_161;
const GID_RAT_TO_U128: u128 = 8_589_982_162;
const GID_RAT_TO_I128: u128 = 8_589_982_163;
const GID_RAT_TO_U64: u128 = 8_589_982_164;
const GID_RAT_TO_I64: u128 = 8_589_982_165;
const GID_RAT_TO_U32: u128 = 8_589_982_166;
const GID_RAT_TO_I32: u128 = 8_589_982_167;
const GID_RAT_TO_U8: u128 = 8_589_982_168;
const GID_RAT_NEG: u128 = 8_589_982_169;
const GID_RAT_ADD: u128 = 8_589_982_170;
const GID_RAT_DIV: u128 = 8_589_982_173;
const GID_RAT_LT: u128 = 8_589_982_177;

/// Unique routine-local variable identifier (`0..local_decls.len()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalId(pub usize);

/// Metadata for a routine-local variable or formal parameter.
#[derive(Debug, Clone)]
pub struct LocalInfo {
    /// Unique local slot index.
    pub id: LocalId,
    /// Emitted Rust local variable identifier (`v0_x`).
    pub rust_ident: String,
    /// Canonical static type.
    pub ty: RType,
    /// Whether this local is mutable (`let` or self-tail-updated parameter).
    pub is_mut: bool,
    /// Loop nesting depth at the point this local was declared (`0` = routine top).
    pub decl_loop_depth: usize,
    /// Whether this local is captured by any nested local routine.
    pub captured_by_nested: bool,
    /// `true` when escape analysis proves this `buf/T` local never escapes and can
    /// live on the stack as `LocalBuf<T>` without `Arc<Mutex<...>>`.
    pub stack_local_buf: bool,
    /// `true` when this local is bound as a shared Rust reference `&Ty` (an immutable
    /// non-`Copy` formal parameter or borrowed `match` arm payload).
    pub is_ref_binding: bool,
}

/// Unique nested-routine identifier inside an outer routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NestedRoutineId(pub usize);

/// Typechecked nested routine lifted to a local helper function.
#[derive(Debug, Clone)]
pub struct TNestedRoutine {
    /// Unique nested routine index.
    pub id: NestedRoutineId,
    /// Emitted Rust helper function identifier (`nr0_helper`).
    pub rust_ident: String,
    /// Canonical return type.
    pub ret_ty: RType,
    /// Formal parameter `LocalId`s inside `locals`.
    pub params: Vec<LocalId>,
    /// Whether the final parameter is slurpy.
    pub is_slurpy: bool,
    /// Enclosing outer `LocalId`s captured by reference (`&(outer_ty)`).
    pub captured_outer: Vec<(LocalId, String, RType)>,
    /// Local declarations belonging to this nested routine.
    pub locals: Vec<LocalInfo>,
    /// Whether this nested routine uses self-tail loop lowering.
    pub has_self_tail: bool,
    /// Typechecked body expression.
    pub body: TExpr,
}

/// Pattern-matching domain for StageR `match`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TMatchDomain {
    /// `option/T` (`none`, `some`)
    Option(RType),
    /// `result/T` (`ok`, `err`)
    Result(RType),
    /// `error` (`u8` tags `0..=10`)
    Error,
    /// Algebraic enum (`Enum(gid)`)
    Enum(u128),
}

/// Typechecked arm of a StageR `match`.
#[derive(Debug, Clone)]
pub struct TMatchArm {
    /// 0-based variant index within the match domain.
    pub variant_idx: usize,
    /// Optional bound payload `LocalId`.
    pub bind_local: Option<LocalId>,
    /// Typechecked arm body.
    pub body: TExpr,
}

/// Typechecked expression node with resolved static [`RType`].
#[derive(Debug, Clone)]
pub struct TExpr {
    /// Resolved static type of this expression.
    pub ty: RType,
    /// Expression payload.
    pub kind: TExprKind,
}

/// Resolved typed expression variants ready for direct safe-Rust emission.
#[derive(Debug, Clone)]
pub enum TExprKind {
    /// `true` / `false`
    Bool(bool),
    /// Integer literal
    Int(IntLitValue),
    /// `b"..."` (`CtbList<u8>`)
    Bytes(Vec<u8>),
    /// `"..."` (`CtbList<u128>`)
    StringLit(Vec<u128>),
    /// `dc:...` (`u128`)
    DcLit(u128),
    /// `error:...` (`u8`)
    ErrorTag(u8),
    /// `l/T: e1 .. }`
    List {
        elem_ty: RType,
        elems: Vec<TExpr>,
    },
    /// `tupNew: e1 .. }`
    TupleNew(Vec<TExpr>),
    /// Struct constructor (already permuted into declaration field order for
    /// named structs, keeping evaluation order via synthetic `Const` bindings
    /// when out-of-order impure expressions occur).
    StructNew {
        struct_gid: u128,
        fields: Vec<TExpr>,
    },
    /// Zero-cost 128-bit carrier constructor (`dcVal` / `u128Val` / `i128Val`: `(lo, hi)`).
    Carrier128New {
        lo: Box<TExpr>,
        hi: Box<TExpr>,
        signed: bool,
    },
    /// Positional or named struct field projection (`0`-based `field_idx`).
    StructField {
        struct_gid: u128,
        base: Box<TExpr>,
        field_idx: usize,
    },
    /// Tuple positional slot projection (`0`-based `index`, with `arity` of tuple).
    TupleField {
        arity: usize,
        base: Box<TExpr>,
        index: usize,
    },
    /// Zero-cost 128-bit carrier limb projection (`index` in `0..=1`).
    Carrier128Field {
        base: Box<TExpr>,
        index: u32,
    },
    /// Functional struct slot update (`0`-based `field_idx`).
    StructWith {
        struct_gid: u128,
        base: Box<TExpr>,
        field_idx: usize,
        value: Box<TExpr>,
    },
    /// Functional tuple slot update.
    TupleWith {
        elem_tys: Vec<RType>,
        base: Box<TExpr>,
        index: usize,
        value: Box<TExpr>,
    },
    /// Zero-cost 128-bit carrier limb update (`index` in `0..=1`).
    Carrier128With {
        base: Box<TExpr>,
        index: u32,
        value: Box<TExpr>,
        signed: bool,
    },
    /// `bufNew T: cap`
    BufNew {
        elem_ty: RType,
        cap: Box<TExpr>,
    },
    /// Local variable or captured outer variable read.
    LocalRef {
        id: LocalId,
        is_captured_outer: bool,
        /// `true` when reverse-liveness proves this is the final dynamic read of
        /// a non-`Copy`, non-captured local declared at the current loop depth,
        /// allowing a zero-clone move!
        move_last_use: bool,
    },
    /// Top-level `const` / `pub` value read (`c_<name>_<slug>(ctx)?`).
    TopConstRef(u128),
    /// Mutable local declaration (`let`).
    Let {
        id: LocalId,
        init: Option<Box<TExpr>>,
    },
    /// Immutable local declaration (`const`).
    Const {
        id: LocalId,
        value: Box<TExpr>,
    },
    /// Local variable assignment (`set`).
    Set {
        id: LocalId,
        value: Box<TExpr>,
    },
    /// Declaration marker for a lifted nested routine (`()` at runtime).
    NestedRoutineDef(NestedRoutineId),
    /// Direct top-level routine call (non-self-tail; `is_scc_tail` marks mutual
    /// tail-call SCC edges within the same crate).
    TopCall {
        callee_gid: u128,
        args: Vec<TExpr>,
        in_tail_pos: bool,
    },
    /// Self-tail-recursive call (`(p0, ..) = (a0, ..); continue 'ctb_tail;`).
    SelfTailCall(Vec<TExpr>),
    /// Call to a lifted nested routine.
    NestedCall {
        nested_id: NestedRoutineId,
        args: Vec<TExpr>,
    },
    /// Sequential block.
    Block(Vec<TExpr>),
    /// Conditional `if`.
    If {
        cond: Box<TExpr>,
        then_br: Box<TExpr>,
        else_br: Box<TExpr>,
    },
    /// Pre-test `while` loop.
    While {
        cond: Box<TExpr>,
        body: Box<TExpr>,
    },
    /// Sequence `foreach` loop.
    ForEach {
        elem_local: LocalId,
        list: Box<TExpr>,
        body: Box<TExpr>,
    },
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `return [expr]`
    Return(Option<Box<TExpr>>),
    /// StageL `fault` (`return Err(WasmTrap::Unreachable)`)
    Fault,
    /// `nop` (`()`)
    Nop,
    /// Unary scalar/list/sum operator (already lowered to `TopCall` when the
    /// StageR spec delegates to `std/{bigint,rat,dcmst,dcs}`!).
    Unary {
        op_sid: u32,
        arg_ty: RType,
        arg: Box<TExpr>,
    },
    /// Binary scalar/list/buffer/sum operator (already lowered to `TopCall`
    /// when the StageR spec delegates to `std/{bigint,rat,dcmst,dcs}`!).
    Binary {
        op_sid: u32,
        left_ty: RType,
        right_ty: RType,
        left: Box<TExpr>,
        right: Box<TExpr>,
    },
    /// Ternary sequence/buffer operator (`slice`, `bufSet`, `totalSlice`, `totalBufSet`).
    Ternary {
        op_sid: u32,
        a_ty: RType,
        a: Box<TExpr>,
        b: Box<TExpr>,
        c: Box<TExpr>,
    },
    /// StageL checked scalar conversion (`Dc 2541`).
    CheckedConv {
        src_ty: RType,
        dst_ty: RType,
        expr: Box<TExpr>,
    },
    /// StageL scalar bitcast (`Dc 2542`).
    Bitcast {
        src_ty: RType,
        dst_ty: RType,
        expr: Box<TExpr>,
    },
    /// StageR total scalar/128-bit conversion (`Dc 2603`; `int`/`rat` conversions
    /// are lowered directly to `TopCall` on `std/bigint` / `std/rat`!).
    TotalConv {
        src_ty: RType,
        dst_ty: RType,
        widening: bool,
        expr: Box<TExpr>,
    },
    /// Algebraic enum variant constructor.
    EnumVariant {
        enum_gid: u128,
        variant_idx: usize,
        boxed_arc: bool,
        payload: Option<Box<TExpr>>,
    },
    /// `Option::<T>::None`
    OptionNone,
    /// `Option::<T>::Some(val)`
    OptionSome(Box<TExpr>),
    /// `Result::<T, u8>::Ok(val)`
    ResultOk(Box<TExpr>),
    /// `Result::<T, u8>::Err(err)`
    ResultErr(Box<TExpr>),
    /// `Brand(inner)`
    WrapBrand {
        brand_gid: u128,
        inner: Box<TExpr>,
    },
    /// `expr.0`
    UnwrapBrand(Box<TExpr>),
    /// StageR `match`
    Match {
        domain: TMatchDomain,
        scrutinee: Box<TExpr>,
        arms: Vec<TMatchArm>,
        fallback: Option<Box<TExpr>>,
        /// `true` when matching on `&ScrutineeTy` instead of moving/cloning `scrutinee`.
        borrow_scrutinee: bool,
    },
    /// StageR `?` propagation (`src_is_option`, `fn_ret_is_option`).
    Propagate {
        src_is_option: bool,
        fn_ret_is_option: bool,
        inner: Box<TExpr>,
    },
    /// Bridges a Stage 1 `(bool, T)` 2-tuple return from `std/dcs` into native StageR `Option<T>`.
    BridgeS1Option(Box<TExpr>),
    /// Bridges a Stage 1 `(bool, T, u8)` 3-tuple return from `std/{bigint,rat,dcmst}` into native StageR `Result<T, u8>`.
    BridgeS1Result(Box<TExpr>),
}

/// Complete typechecked routine ready for code generation.
#[derive(Debug, Clone)]
pub struct TypedRoutine {
    /// Graph entity/Dc global ID.
    pub gid: u128,
    /// Formal parameter `LocalId`s inside `locals`.
    pub params: Vec<LocalId>,
    /// All local declarations (`0..locals.len()`).
    pub locals: Vec<LocalInfo>,
    /// All lifted nested local routines.
    pub nested_routines: Vec<TNestedRoutine>,
    /// `true` when the routine contains at least one self-tail-recursive call.
    pub has_self_tail: bool,
    /// Typechecked body expression (with last-use move flags annotated).
    pub body: TExpr,
}

/// Complete typechecked top-level constant initializer.
#[derive(Debug, Clone)]
pub struct TypedConst {
    /// Graph entity/Dc global ID.
    pub gid: u128,
    /// Local declarations inside the initializer (if any block locals exist).
    pub locals: Vec<LocalInfo>,
    /// Lifted nested routines inside the initializer (always empty in valid consts).
    pub nested_routines: Vec<TNestedRoutine>,
    /// Typechecked initializer expression.
    pub value: TExpr,
}

/// Mutual tail-call SCC group (`|members| >= 2`) within a single `CrateBucket`.
#[derive(Debug, Clone)]
pub struct TailSccGroup {
    /// Deterministic group index within the crate.
    pub group_idx: usize,
    /// Sorted member routine `gid`s (`len >= 2`), all sharing compatible crate visibility.
    pub members: Vec<u128>,
    /// Shared canonical return type across all routines in this trampoline group
    /// (Wait: in Rust `SlStep<T, Cont>` requires a uniform `T` or per-entry driver
    /// enum `RetEnum`! Using a per-SCC `RetEnum` supports mutual tail calls even
    /// across routines with *different* return types — wait: a tail call `return f(x)`
    /// ALWAYS requires `callee.ret_ty == caller.ret_ty`!).
    pub ret_ty: RType,
}

fn rtype_compat(actual: &RType, expected: &RType) -> bool {
    *actual == RType::Never || actual == expected
}

fn is_widening_scalar_conv(src: &RType, dst: &RType) -> bool {
    if src == dst {
        return true;
    }
    matches!(
        (src, dst),
        (
            RType::U8,
            RType::I32
                | RType::U32
                | RType::I64
                | RType::U64
                | RType::I128
                | RType::U128
        ) | (RType::I32, RType::I64 | RType::I128)
            | (RType::U32, RType::I64 | RType::U64 | RType::I128 | RType::U128)
            | (RType::I64, RType::I128)
            | (RType::U64, RType::I128 | RType::U128)
    )
}

/// Typechecks a single top-level routine `gid` in `env`.
///
/// # Errors
/// Returns an error on any unresolved symbol, arity mismatch, or static type mismatch.
pub fn typecheck_routine(env: &GraphEnv, gid: u128) -> Result<TypedRoutine> {
    let rdef = env
        .routines
        .get(&gid)
        .with_context(|| format!("Missing routine {} in GraphEnv", dc_gid_slug(gid)))?;
    let mut checker = FnChecker {
        env,
        scope_id: rdef.module_scope_id,
        self_routine_gid: Some(gid),
        self_nested_id: None,
        ret_ty: rdef.ret_ty.clone(),
        locals: Vec::new(),
        lexical_vars: Vec::new(),
        captured_outer_vars: BTreeMap::new(),
        lexical_nested: Vec::new(),
        nested_defs: Vec::new(),
        loop_depth: 0,
        has_self_tail: false,
    };

    let mut param_ids = Vec::with_capacity(rdef.params.len());
    for (pname, pty) in &rdef.params {
        let lid = checker.alloc_local(pname, pty.clone(), false);
        checker.lexical_vars.push((pname.clone(), lid));
        param_ids.push(lid);
    }

    let mut body = checker.check_expr(&rdef.body, Some(&rdef.ret_ty), true)?;
    if !rtype_compat(&body.ty, &rdef.ret_ty) && rdef.ret_ty != RType::Void {
        bail!(
            "Routine '{}' ({}) body type {:?} does not match return type {:?}",
            rdef.name,
            dc_gid_slug(gid),
            body.ty,
            rdef.ret_ty
        );
    }
    if checker.has_self_tail {
        for &pid in &param_ids {
            if let Some(info) = checker.locals.get_mut(pid.0) {
                info.is_mut = true;
            }
        }
    }

    finalize_routine_local_optimizations(
        env,
        &param_ids,
        &mut checker.locals,
        &mut body,
    );

    Ok(TypedRoutine {
        gid,
        params: param_ids,
        locals: checker.locals,
        nested_routines: checker.nested_defs,
        has_self_tail: checker.has_self_tail,
        body,
    })
}

/// Typechecks a single top-level constant `gid` in `env`.
pub fn typecheck_const(env: &GraphEnv, gid: u128) -> Result<TypedConst> {
    let cdef = env
        .consts
        .get(&gid)
        .with_context(|| format!("Missing const {} in GraphEnv", dc_gid_slug(gid)))?;
    let mut checker = FnChecker {
        env,
        scope_id: cdef.module_scope_id,
        self_routine_gid: None,
        self_nested_id: None,
        ret_ty: cdef.ty.clone(),
        locals: Vec::new(),
        lexical_vars: Vec::new(),
        captured_outer_vars: BTreeMap::new(),
        lexical_nested: Vec::new(),
        nested_defs: Vec::new(),
        loop_depth: 0,
        has_self_tail: false,
    };
    let mut value = checker.check_expr(&cdef.value, Some(&cdef.ty), false)?;
    ensure!(
        rtype_compat(&value.ty, &cdef.ty),
        "Const '{}' ({}) initializer type {:?} does not match declared type {:?}",
        cdef.name,
        dc_gid_slug(gid),
        value.ty,
        cdef.ty
    );
    finalize_routine_local_optimizations(
        env,
        &[],
        &mut checker.locals,
        &mut value,
    );
    Ok(TypedConst {
        gid,
        locals: checker.locals,
        nested_routines: checker.nested_defs,
        value,
    })
}

/// Computes multi-routine (`|SCC| >= 2`) mutually tail-recursive SCC groups
/// within `crate_bucket` using Tarjan's strongly connected components algorithm.
#[must_use]
pub fn compute_crate_tail_sccs(
    env: &GraphEnv,
    crate_bucket: CrateBucket,
    typed_routines: &BTreeMap<u128, TypedRoutine>,
) -> (Vec<TailSccGroup>, BTreeMap<u128, usize>) {
    fn collect_tail_callees(expr: &TExpr, out: &mut BTreeSet<u128>) {
        match &expr.kind {
            TExprKind::TopCall {
                callee_gid,
                args,
                in_tail_pos,
            } => {
                if *in_tail_pos {
                    out.insert(*callee_gid);
                }
                for a in args {
                    collect_tail_callees(a, out);
                }
            }
            TExprKind::Block(stmts)
            | TExprKind::TupleNew(stmts)
            | TExprKind::SelfTailCall(stmts) => {
                for s in stmts {
                    collect_tail_callees(s, out);
                }
            }
            TExprKind::List { elems, .. } => {
                for e in elems {
                    collect_tail_callees(e, out);
                }
            }
            TExprKind::StructNew { fields, .. } => {
                for f in fields {
                    collect_tail_callees(f, out);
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
                collect_tail_callees(cond, out);
                collect_tail_callees(then_br, out);
                collect_tail_callees(else_br, out);
            }
            TExprKind::Match {
                scrutinee,
                arms,
                fallback,
                ..
            } => {
                collect_tail_callees(scrutinee, out);
                for arm in arms {
                    collect_tail_callees(&arm.body, out);
                }
                if let Some(fb) = fallback {
                    collect_tail_callees(fb, out);
                }
            }
            TExprKind::Return(Some(e))
            | TExprKind::Let { init: Some(e), .. }
            | TExprKind::Const { value: e, .. }
            | TExprKind::Set { value: e, .. }
            | TExprKind::StructField { base: e, .. }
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
                collect_tail_callees(e, out);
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
                collect_tail_callees(a, out);
                collect_tail_callees(b, out);
            }
            TExprKind::NestedCall { args, .. } => {
                for a in args {
                    collect_tail_callees(a, out);
                }
            }
            _ => {}
        }
    }

    let crate_nodes: Vec<u128> = typed_routines
        .keys()
        .copied()
        .filter(|gid| {
            env.routines
                .get(gid)
                .is_some_and(|r| r.loc.crate_bucket == crate_bucket)
        })
        .collect();
    let crate_set: BTreeSet<u128> = crate_nodes.iter().copied().collect();

    let mut adj: BTreeMap<u128, Vec<u128>> = BTreeMap::new();
    for &gid in &crate_nodes {
        let mut callees = BTreeSet::new();
        if let Some(tr) = typed_routines.get(&gid) {
            collect_tail_callees(&tr.body, &mut callees);
        }
        let caller_ret = env.routines.get(&gid).map(|r| &r.ret_ty);
        let filtered: Vec<u128> = callees
            .into_iter()
            .filter(|cg| {
                *cg != gid
                    && crate_set.contains(cg)
                    && env.routines.get(cg).map(|r| &r.ret_ty) == caller_ret
            })
            .collect();
        adj.insert(gid, filtered);
    }

    struct Tarjan<'a> {
        adj: &'a BTreeMap<u128, Vec<u128>>,
        index: usize,
        indices: BTreeMap<u128, usize>,
        lowlink: BTreeMap<u128, usize>,
        stack: Vec<u128>,
        on_stack: BTreeSet<u128>,
        sccs: Vec<Vec<u128>>,
    }

    impl Tarjan<'_> {
        fn strongconnect(&mut self, v: u128) {
            let v_idx = self.index;
            self.index = self.index.saturating_add(1);
            self.indices.insert(v, v_idx);
            self.lowlink.insert(v, v_idx);
            self.stack.push(v);
            self.on_stack.insert(v);

            if let Some(neighbors) = self.adj.get(&v) {
                for &w in neighbors {
                    if !self.indices.contains_key(&w) {
                        self.strongconnect(w);
                        // Reason for fallback: `self.strongconnect(w)` inserts `w` into `lowlink`, and `v` was inserted on entry.
                        let w_low = self.lowlink.get(&w).copied().unwrap_or(v_idx);
                        // Reason for fallback: `v` was inserted into `lowlink` on entry above.
                        let cur_low = self.lowlink.get(&v).copied().unwrap_or(v_idx);
                        self.lowlink.insert(v, cur_low.min(w_low));
                    } else if self.on_stack.contains(&w) {
                        // Reason for fallback: `on_stack` contains only visited nodes already in `indices`.
                        let w_idx = self.indices.get(&w).copied().unwrap_or(v_idx);
                        // Reason for fallback: `v` was inserted into `lowlink` on entry above.
                        let cur_low = self.lowlink.get(&v).copied().unwrap_or(v_idx);
                        self.lowlink.insert(v, cur_low.min(w_idx));
                    }
                }
            }

            if self.lowlink.get(&v) == self.indices.get(&v) {
                let mut comp = Vec::new();
                while let Some(w) = self.stack.pop() {
                    self.on_stack.remove(&w);
                    comp.push(w);
                    if w == v {
                        break;
                    }
                }
                if comp.len() >= 2 {
                    comp.sort_unstable();
                    self.sccs.push(comp);
                }
            }
        }
    }

    let mut tarjan = Tarjan {
        adj: &adj,
        index: 0,
        indices: BTreeMap::new(),
        lowlink: BTreeMap::new(),
        stack: Vec::new(),
        on_stack: BTreeSet::new(),
        sccs: Vec::new(),
    };
    for &gid in &crate_nodes {
        if !tarjan.indices.contains_key(&gid) {
            tarjan.strongconnect(gid);
        }
    }
    tarjan.sccs.sort();

    let mut groups = Vec::with_capacity(tarjan.sccs.len());
    let mut member_to_group = BTreeMap::new();
    for (gidx, members) in tarjan.sccs.into_iter().enumerate() {
        let Some(&first_gid) = members.first() else {
            continue;
        };
        let Some(rdef) = env.routines.get(&first_gid) else {
            continue;
        };
        for &m in &members {
            member_to_group.insert(m, gidx);
        }
        groups.push(TailSccGroup {
            group_idx: gidx,
            members,
            ret_ty: rdef.ret_ty.clone(),
        });
    }
    (groups, member_to_group)
}

#[derive(Debug, Clone)]
struct NestedSig {
    id: NestedRoutineId,
    name: String,
    ret_ty: RType,
    param_tys: Vec<RType>,
    is_slurpy: bool,
}

struct FnChecker<'a> {
    env: &'a GraphEnv,
    scope_id: Option<usize>,
    self_routine_gid: Option<u128>,
    self_nested_id: Option<(NestedRoutineId, String)>,
    ret_ty: RType,
    locals: Vec<LocalInfo>,
    lexical_vars: Vec<(String, LocalId)>,
    /// Inside a nested routine, enclosing outer locals visible for read-only capture:
    /// `name -> (outer_local_id, outer_rust_ident, ty)`.
    captured_outer_vars: BTreeMap<String, (LocalId, String, RType)>,
    lexical_nested: Vec<NestedSig>,
    nested_defs: Vec<TNestedRoutine>,
    loop_depth: usize,
    has_self_tail: bool,
}

impl<'a> FnChecker<'a> {
    fn alloc_local(&mut self, name: &str, ty: RType, is_mut: bool) -> LocalId {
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

    fn lookup_nested_candidates(&self, name: &str) -> Vec<&NestedSig> {
        self.lexical_nested
            .iter()
            .rev()
            .filter(|ns| ns.name == name)
            .collect()
    }

    fn match_call_params(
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

    fn pack_slurpy_args(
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

    fn make_std_call(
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
    fn check_expr(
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
                let mut source_checked = Vec::with_capacity(fields.len());
                for (si, fi) in fields.iter().enumerate() {
                    let decl_idx = sdef
                        .fields
                        .iter()
                        .position(|df| df.orig_name == fi.name)
                        .with_context(|| {
                            format!(
                                "Unknown field '{}' on named struct '{}'",
                                fi.name, sdef.name
                            )
                        })?;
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
                        "Named struct '{}' field '{}' type mismatch: {:?} vs {:?}",
                        sdef.name,
                        fi.name,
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
                    bail!("Named field '{field}' requires named struct, found {:?}", tb.ty);
                };
                let sdef = self
                    .env
                    .structs
                    .get(&sgid)
                    .context("Unknown named struct")?;
                let fidx = sdef
                    .fields
                    .iter()
                    .position(|f| f.orig_name == *field)
                    .with_context(|| {
                        format!(
                            "Unknown field '{field}' on named struct '{}'",
                            sdef.name
                        )
                    })?;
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
                    bail!("Named with '{field}' requires named struct, found {:?}", tb.ty);
                };
                let sdef = self
                    .env
                    .structs
                    .get(&sgid)
                    .context("Unknown named struct")?;
                let fidx = sdef
                    .fields
                    .iter()
                    .position(|f| f.orig_name == *field)
                    .with_context(|| {
                        format!("Unknown field '{field}' on '{}'", sdef.name)
                    })?;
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
                let vidx = edef
                    .variants
                    .iter()
                    .position(|v| v.orig_name == *variant)
                    .with_context(|| {
                        format!(
                            "Unknown variant '{variant}' on enum '{}'",
                            edef.name
                        )
                    })?;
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
                            "Enum variant '{variant}' payload {:?} != {pty:?}",
                            tp.ty
                        );
                        Some(Box::new(tp))
                    }
                    (None, None) => None,
                    _ => bail!(
                        "Enum '{}::{}' payload presence mismatch",
                        edef.name,
                        variant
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
                let (domain, variants): (TMatchDomain, Vec<(String, Option<RType>)>) =
                    match &t_scr.ty {
                        RType::Option(inner) => (
                            TMatchDomain::Option((**inner).clone()),
                            vec![
                                ("none".to_owned(), None),
                                ("some".to_owned(), Some((**inner).clone())),
                            ],
                        ),
                        RType::Result(ok_ty) => (
                            TMatchDomain::Result((**ok_ty).clone()),
                            vec![
                                (
                                    "ok".to_owned(),
                                    if **ok_ty == RType::Void {
                                        None
                                    } else {
                                        Some((**ok_ty).clone())
                                    },
                                ),
                                ("err".to_owned(), Some(RType::Error)),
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
                            .map(|s| (s.to_owned(), None))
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
                                .map(|v| (v.orig_name.clone(), v.payload.clone()))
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
                for arm in arms {
                    let vidx = variants
                        .iter()
                        .position(|(vn, _)| vn == &arm.variant)
                        .with_context(|| {
                            format!("Unknown match arm variant '{}'", arm.variant)
                        })?;
                    let (_, expected_pay) =
                        variants.get(vidx).context("Variant index out of bounds")?;
                    let saved_vars_len = self.lexical_vars.len();
                    let bind_local = match (&arm.bind, expected_pay) {
                        (Some((braw, bname)), Some(pty)) => {
                            let bty =
                                self.env.canonicalize_type(braw, self.scope_id)?;
                            ensure!(
                                &bty == pty,
                                "Match arm '{}' bind type {bty:?} != {pty:?}",
                                arm.variant
                            );
                            let lid = self.alloc_local(bname, bty, false);
                            self.lexical_vars.push((bname.clone(), lid));
                            Some(lid)
                        }
                        (None, None) => None,
                        _ => bail!(
                            "Match arm '{}' payload binding mismatch",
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

    fn check_nested_routine_decl(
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

    fn populate_pre_registered_nested_routine(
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

    fn check_call(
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

    fn check_unary_op(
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
    fn check_binary_op(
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

    fn check_ternary_op(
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

    fn check_total_conv(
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

fn collect_captured_outer_refs(expr: &TExpr, out: &mut BTreeSet<LocalId>) {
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
fn finalize_routine_local_optimizations(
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
    let mut eligible: Vec<bool> = locals
        .iter()
        .map(|info| {
            matches!(info.ty, RType::Buf(_))
                && !info.captured_by_nested
                && !param_ids.contains(&info.id)
        })
        .collect();
    if !eligible.iter().any(|&b| b) {
        return;
    }
    check_buf_escape_expr(root, &mut eligible);
    for (info, ok) in locals.iter_mut().zip(eligible) {
        if ok {
            info.stack_local_buf = true;
            info.is_mut = true;
        }
    }
}

fn check_buf_escape_init_subexprs(rhs: &TExpr, eligible: &mut [bool]) {
    match &rhs.kind {
        TExprKind::BufNew { cap, .. } => {
            check_buf_escape_expr(cap, eligible);
        }
        TExprKind::Binary {
            op_sid,
            left,
            right,
            ..
        } if *op_sid == sid(DC_STAGEL_BUF_FILL) => {
            check_buf_escape_expr(left, eligible);
            check_buf_escape_expr(right, eligible);
        }
        _ => check_buf_escape_expr(rhs, eligible),
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Exhaustive buffer escape analysis across all TExprKind forms"
)]
fn check_buf_escape_expr(expr: &TExpr, eligible: &mut [bool]) {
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
                check_buf_escape_init_subexprs(rhs, eligible);
            }
        }
        TExprKind::Const { id, value } | TExprKind::Set { id, value } => {
            if !is_fresh_buf_ctor_expr(value)
                && let Some(slot) = eligible.get_mut(id.0)
            {
                *slot = false;
            }
            check_buf_escape_init_subexprs(value, eligible);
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
            check_buf_escape_expr(right, eligible);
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
            check_buf_escape_expr(b, eligible);
            check_buf_escape_expr(c, eligible);
        }
        TExprKind::Block(xs)
        | TExprKind::TupleNew(xs)
        | TExprKind::SelfTailCall(xs) => {
            for x in xs {
                check_buf_escape_expr(x, eligible);
            }
        }
        TExprKind::List { elems, .. } => {
            for e in elems {
                check_buf_escape_expr(e, eligible);
            }
        }
        TExprKind::StructNew { fields, .. } => {
            for f in fields {
                check_buf_escape_expr(f, eligible);
            }
        }
        TExprKind::TopCall { args, .. } | TExprKind::NestedCall { args, .. } => {
            for a in args {
                check_buf_escape_expr(a, eligible);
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
            check_buf_escape_expr(cond, eligible);
            check_buf_escape_expr(then_br, eligible);
            check_buf_escape_expr(else_br, eligible);
        }
        TExprKind::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            check_buf_escape_expr(scrutinee, eligible);
            for arm in arms {
                check_buf_escape_expr(&arm.body, eligible);
            }
            if let Some(fb) = fallback {
                check_buf_escape_expr(fb, eligible);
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
            check_buf_escape_expr(e, eligible);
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
            check_buf_escape_expr(a, eligible);
            check_buf_escape_expr(b, eligible);
        }
        _ => {}
    }
}

/// Returns `true` if `expr` assigns to `target` (`Set`, `SelfTailCall` parameter update, or mutable `LocalBuf` op).
pub(super) fn expr_mutates_local(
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
            .any(|a| expr_mutates_local(param_ids, locals, a, target)),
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
