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

mod check_expr;
mod check_ops;
mod liveness;

pub use liveness::compute_and_apply_buf_ref_optimizations;
pub(crate) use liveness::expr_mutates_local;
use liveness::{
    collect_captured_outer_refs, finalize_routine_local_optimizations,
};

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
    /// live on the stack as `LocalBuf<T>` without `Rc<RefCell<...>>`.
    pub stack_local_buf: bool,
    /// `true` when this formal `buf/T` parameter only performs non-escaping buffer
    /// operations or forwards to other `BufRef` parameters, allowing callers to pass
    /// stack `LocalBuf<T>` directly via [`ctb_wasm_substitute_rt::BufRef`].
    pub buf_ref_param: bool,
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
