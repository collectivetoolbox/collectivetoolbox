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

//! Unified StageL 3 (`Dc 2192..Dc 2193`) and StageR 3 (`Dc 2221..Dc 2222`)
//! abstract syntax tree, canonical type representation, and overlaid `std/`
//! Cargo crate bucketing for per-node Graph-to-Rust transpilation.

use std::fmt::Write as _;

/// Target static workspace crate owning a generated Rust module or item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CrateBucket {
    /// `ctb-sub-std-core`: Stage 0 `.WASM` + `std/<single>`,
    /// `std/bootstrap_bundler/**`, and `std/utilities/**`.
    StdCore,
    /// `ctb-sub-std-formats`: `std/formats/**`.
    StdFormats,
    /// `ctb-sub-std-renderer`: `std/renderer/**`.
    StdRenderer,
    /// `ctb-sub-std-runtime`: `std/runtime/**`.
    StdRuntime,
    /// `ctb-wasm-substitutes`: non-namespaced computable graph documents,
    /// new top-level domains, historical allowlisted pin deltas, and the
    /// unified substitute descriptor registry.
    Umbrella,
}

impl CrateBucket {
    /// All static overlaid substitute crates in dependency order.
    pub const ALL: [Self; 5] = [
        Self::StdCore,
        Self::StdFormats,
        Self::StdRenderer,
        Self::StdRuntime,
        Self::Umbrella,
    ];

    /// Rust crate identifier for cross-crate paths.
    #[must_use]
    pub const fn crate_ident(self) -> &'static str {
        match self {
            Self::StdCore => "ctb_sub_std_core",
            Self::StdFormats => "ctb_sub_std_formats",
            Self::StdRenderer => "ctb_sub_std_renderer",
            Self::StdRuntime => "ctb_sub_std_runtime",
            Self::Umbrella => "ctb_wasm_substitutes",
        }
    }

    /// Output subdirectory name under `built/graph-substitutes/`.
    #[must_use]
    pub const fn output_subdir(self) -> &'static str {
        match self {
            Self::StdCore => "std_core",
            Self::StdFormats => "std_formats",
            Self::StdRenderer => "std_renderer",
            Self::StdRuntime => "std_runtime",
            Self::Umbrella => "umbrella",
        }
    }

    /// Maps an in-graph semantic module namespace path (`Dc 1963` / `f229`)
    /// at `HEAD` to its owning static overlaid crate while preserving the full
    /// module path hierarchy inside every crate (including `Umbrella`).
    #[must_use]
    pub fn for_head_namespace(ns: Option<&[String]>) -> Self {
        let Some(segs) = ns else {
            return Self::Umbrella;
        };
        if segs.first().map(String::as_str) != Some("std") {
            return Self::Umbrella;
        }
        match segs.get(1).map(String::as_str) {
            Some("formats") => Self::StdFormats,
            Some("renderer") => Self::StdRenderer,
            Some("runtime") => Self::StdRuntime,
            _ => Self::StdCore,
        }
    }
}

/// Returns `true` iff `gid` is one of the three fixed 128-bit scalar carrier
/// struct Dcs (`dcVal` `l8589980641`, `i128Val` `l8589980642`,
/// `u128Val` `l8589980643`).
#[must_use]
pub const fn is_zero_cost_scalar_carrier_struct_gid(gid: u128) -> bool {
    matches!(gid, 8_589_980_641..=8_589_980_643)
}

/// Returns `true` iff `gid` is one of the fixed `0`-cost 128-bit scalar carrier
/// routine Dcs (`std/i128` and `std/u128`) guarded by `ctb-lint stagel` and
/// un-metered in `f1680`.
#[must_use]
pub const fn is_zero_cost_scalar_carrier_routine_gid(gid: u128) -> bool {
    matches!(
        gid,
        8_589_980_689..=8_589_980_735
            | 8_589_980_748..=8_589_980_793
            | 8_589_984_709..=8_589_984_719
            | 8_589_984_969..=8_589_984_977
            | 8_589_994_027
    )
}

/// Formats a canonical Dc global ID (`u128`) as a deterministic identifier
/// suffix (`s256`, `f1681`, `l8590012345`, `u65`).
#[must_use]
pub fn dc_gid_slug(gid: u128) -> String {
    use ctb_storage_minimal::shorthand::DcShorthand;

    match DcShorthand::from_global_id(gid) {
        DcShorthand::Short(id) => format!("s{id}"),
        DcShorthand::Format(fid) => format!("f{fid}"),
        DcShorthand::Long(id) => format!("l{id}"),
        DcShorthand::Unicode(cp) => format!("u{cp:x}"),
        DcShorthand::Local(id) => format!("loc{id}"),
    }
}

/// Sanitizes an arbitrary StageL/StageR programmatic or local identifier into
/// a valid non-keyword ASCII Rust identifier component.
#[must_use]
pub fn sanitize_rust_ident_part(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().saturating_add(4));
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            let _ = write!(out, "_x{:x}_", u32::from(ch));
        }
    }
    if out.is_empty()
        || out
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_digit())
    {
        out.insert(0, '_');
    }
    if is_rust_reserved_word(&out) {
        out.push_str("_kw");
    }
    out
}

fn is_rust_reserved_word(s: &str) -> bool {
    matches!(
        s,
        "as" | "async"
            | "await"
            | "become"
            | "box"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "do"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "final"
            | "fn"
            | "for"
            | "gen"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "macro"
            | "macro_rules"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "override"
            | "priv"
            | "pub"
            | "raw"
            | "ref"
            | "return"
            | "Self"
            | "self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "try"
            | "type"
            | "typeof"
            | "union"
            | "unsafe"
            | "unsized"
            | "use"
            | "virtual"
            | "where"
            | "while"
            | "yield"
            | "_"
    )
}

/// Identifier or direct Document Character atom reference in Token-Dc ASTs.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SymRef {
    /// Direct Document Character global ID (`l<id>`, `f<id>`, or `<short_id>`).
    Dc(u128),
    /// Programmatic or lexical identifier (`Dc 2239..Dc 2243` / `Dc 266..Dc 267`).
    Ident(String),
}

/// Syntactic type expression decoded from StageL 3 or StageR 3 Token Dcs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RawType {
    /// `void` (`f1425`)
    Void,
    /// `never` (`f1426`)
    Never,
    /// `b` (`f1424`)
    B,
    /// `u8` (`f203`)
    U8,
    /// `i32` (`f208`)
    I32,
    /// `u32` (`f207`)
    U32,
    /// `i64` (`f210`)
    I64,
    /// `u64` (`f209`)
    U64,
    /// `i128` (`f212`)
    I128,
    /// `u128` (`f211`)
    U128,
    /// `int` (`f199`)
    Int,
    /// `rat` (`f345`)
    Rat,
    /// `dc` (`Dc 640`)
    Dc,
    /// `dcs` (`Dc 264`)
    Dcs,
    /// `s` (`f484`)
    S,
    /// `error` (`Dc 2676`)
    Error,
    /// `l/T` (`Dc 2576`)
    List(Box<RawType>),
    /// `buf/T` (`Dc 2577`)
    Buf(Box<RawType>),
    /// `tup: T1 .. Tn }` (`Dc 2672`)
    Tuple(Vec<RawType>),
    /// `option/T` (`Dc 2674`)
    Option(Box<RawType>),
    /// `result/T` (`Dc 2675`)
    Result(Box<RawType>),
    /// Positional or named `struct` reference (`Dc 2673`).
    Struct(SymRef),
    /// Nominal brand or enum reference (`Dc 2679`).
    Nominal(SymRef),
}

/// Canonicalized static type across all overlaid StageL 3 and StageR 3 modules
/// in a snapshot.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RType {
    /// `void` -> `()`
    Void,
    /// `never` -> diverging control transfer (`!`)
    Never,
    /// `b` -> `bool`
    B,
    /// `u8` -> `u8`
    U8,
    /// `i32` -> `i32`
    I32,
    /// `u32` -> `u32`
    U32,
    /// `i64` -> `i64`
    I64,
    /// `u64` -> `u64`
    U64,
    /// `i128` and `std/i128::i128Val` -> `i128`
    I128,
    /// `u128` and `std/u128::u128Val` -> `u128`
    U128,
    /// `dc` and `std/dc_val::dcVal` -> `u128`
    Dc,
    /// `dcs` (`Dc 264`) -> `CtbList<u128>`
    Dcs,
    /// `s` (`f484`) -> `CtbList<u128>`
    S,
    /// `error` (`Dc 2676`) -> `u8`
    Error,
    /// `l/T` -> `CtbList<T>`
    List(Box<RType>),
    /// `buf/T` -> `Vec<T>`
    Buf(Box<RType>),
    /// `tup: T1 .. Tn }` -> Rust tuple (or generated struct when arity > 12)
    Tuple(Vec<RType>),
    /// `option/T` -> `Option<T>`
    Option(Box<RType>),
    /// `result/T` -> `std::result::Result<T, u8>` (`Result<(), u8>` when `T == Void`)
    Result(Box<RType>),
    /// Stage 1 positional `struct` (keyed by canonical type `u128` ID, including
    /// `std/bigint::bigInt` == `int` and `std/rat::ratVal` == `rat`).
    PosStruct(u128),
    /// StageR 3 named `struct` (keyed by canonical type `u128` ID).
    NamedStruct(u128),
    /// StageR 3 nominal `type`/`brand` (keyed by canonical type `u128` ID).
    Brand(u128),
    /// StageR 3 algebraic `enum` (keyed by canonical type `u128` ID).
    Enum(u128),
}

impl RType {
    /// Returns `true` for fixed-width integer types (`u8`, `i32`, `u32`, `i64`, `u64`).
    #[must_use]
    pub const fn is_fixed_int(&self) -> bool {
        matches!(
            self,
            Self::U8 | Self::I32 | Self::U32 | Self::I64 | Self::U64
        )
    }

    /// Returns `true` for signed fixed-width or 128-bit integers (`i32`, `i64`, `i128`).
    #[must_use]
    pub const fn is_signed_scalar_int(&self) -> bool {
        matches!(self, Self::I32 | Self::I64 | Self::I128)
    }

    /// Bit width of fixed-width / 128-bit integer scalars.
    #[must_use]
    pub const fn int_bit_width(&self) -> Option<u32> {
        match self {
            Self::U8 => Some(8),
            Self::I32 | Self::U32 => Some(32),
            Self::I64 | Self::U64 => Some(64),
            Self::I128 | Self::U128 => Some(128),
            _ => None,
        }
    }
}

/// Imported symbol item inside `use ns/path: target [as alias] }.`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseItem {
    /// Imported module namespace segments.
    pub ns_segs: Vec<String>,
    /// Target symbol in `ns_segs`.
    pub target: SymRef,
    /// Optional local rename alias (`as alias`).
    pub alias: Option<String>,
}

/// Formal routine parameter (`TYPE/name`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamDecl {
    /// Parameter syntactic type.
    pub ty: RawType,
    /// Parameter binding name.
    pub name: String,
}

/// Positional or named struct field declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDecl {
    /// Field name (empty on Stage 1 positional structs or stripped graph structs).
    pub name: String,
    /// Optional assigned field entity Dc ID (`None` on positional or local structs).
    pub dc_id: Option<u128>,
    /// Field syntactic type.
    pub ty: RawType,
}

/// Algebraic enum variant declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantDecl {
    /// Variant name (empty on stripped graph enum declarations).
    pub name: String,
    /// Optional assigned variant entity Dc ID.
    pub dc_id: Option<u128>,
    /// Optional payload syntactic type (`None` for unit `:tag` variants).
    pub payload: Option<RawType>,
}

/// Positional or named struct declaration (`Dc 2217..2218` or `Dc 2231..2232`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawStructDecl {
    /// `true` for StageR named struct, `false` for Stage 1 positional struct.
    pub is_named: bool,
    /// Export visibility.
    pub is_pub: bool,
    /// Assigned graph identity if present in the header or owning entity.
    pub dc_id: Option<u128>,
    /// Struct programmatic identifier.
    pub name: String,
    /// Ordered field declarations.
    pub fields: Vec<FieldDecl>,
}

/// Nominal brand / module-opaque type declaration (`Dc 2230`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawBrandDecl {
    /// Export visibility.
    pub is_pub: bool,
    /// Whether wrapping/unwrapping is opaque outside the home namespace.
    pub is_opaque: bool,
    /// Assigned graph identity if present in the header or owning entity.
    pub dc_id: Option<u128>,
    /// Brand programmatic identifier.
    pub name: String,
    /// Underlying wrapped type.
    pub inner_ty: RawType,
}

/// Algebraic enum declaration (`Dc 2236..2237`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawEnumDecl {
    /// Export visibility.
    pub is_pub: bool,
    /// Assigned graph identity if present in the header or owning entity.
    pub dc_id: Option<u128>,
    /// Enum programmatic identifier.
    pub name: String,
    /// Ordered variant declarations.
    pub variants: Vec<VariantDecl>,
}

/// Top-level `const` or `pub` value declaration (`Dc 2199` / `Dc 2200`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawConstDecl {
    /// Export visibility.
    pub is_pub: bool,
    /// Assigned graph identity if present in the header or owning entity.
    pub dc_id: Option<u128>,
    /// Declared value type.
    pub ty: RawType,
    /// Constant programmatic identifier.
    pub name: String,
    /// Constant initializer expression.
    pub value: ExprNode,
}

/// Routine declaration (`Dc 2203..2204` or `Dc 2240..2241` + graph metadata).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRoutineDecl {
    /// Export visibility.
    pub is_pub: bool,
    /// Assigned graph identity if present in the header or owning entity.
    pub dc_id: Option<u128>,
    /// Declared return type.
    pub ret_ty: RawType,
    /// Routine programmatic identifier.
    pub name: String,
    /// Formal parameters (when `is_slurpy` is `true`, the final parameter has
    /// `l/T` list type collecting trailing variadic call arguments).
    pub params: Vec<ParamDecl>,
    /// Whether the final parameter is slurpy (`Dc 2223`).
    pub is_slurpy: bool,
    /// Routine body expression.
    pub body: ExprNode,
}

/// Named struct field initializer (`field: expr` or `dc/<shorthand>: expr`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldInit {
    /// Field identifier or entity Dc selector.
    pub target: SymRef,
    /// Value expression.
    pub value: ExprNode,
}

/// Pattern-matching arm inside `match` (`Dc 2456..2457`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchArm {
    /// Variant tag (`none`, `some`, `ok`, `err`, error tag, or enum variant
    /// identifier / entity Dc).
    pub variant: SymRef,
    /// Optional payload binding `(ty, name)`.
    pub bind: Option<(RawType, String)>,
    /// Arm body expression.
    pub body: ExprNode,
}

/// Decoded literal integer value across all StageL/StageR numeric formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntLitValue {
    /// `u8:<v>`
    U8(u8),
    /// `i32:<v>`
    I32(i32),
    /// `u32:<v>`
    U32(u32),
    /// `i64:<v>`
    I64(i64),
    /// `u64:<v>`
    U64(u64),
    /// `i128:<v>`
    I128(i128),
    /// `u128:<v>`
    U128(u128),
    /// `int:<v>` represented in canonical `bigInt` `(is_neg, little_endian_u32_limbs)` form.
    BigInt {
        /// `true` strictly when `< 0` (`0` has `is_neg == false` and `limbs.is_empty()`).
        is_neg: bool,
        /// Little-endian base-`2^32` limbs with no trailing zero limb.
        limbs: Vec<u32>,
    },
}

/// Unified StageL 3 and StageR 3 expression AST node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprNode {
    /// `true` / `false` (`Dc 317` / `Dc 318`).
    Bool(bool),
    /// Typed numeric literal (`Dc 6 .. Dc 7`).
    Int(IntLitValue),
    /// Binary byte-list literal (`b"..."`, `Dc 13 .. Dc 14`).
    Bytes(Vec<u8>),
    /// StageR `s` string literal (`"..."`, `Dc 268 Dc 264 .. Dc 269`).
    StringLit(Vec<u128>),
    /// StageR `dc` character literal (`dc:...`, `Dc 268 Dc 640 <dc> Dc 269`).
    DcLit(u128),
    /// StageR `error:<tag>` literal (`Dc 2238 <ident>` -> `0..=10`).
    ErrorTag(u8),
    /// Typed immutable list constructor (`l/T: e1 .. }`, `Dc 2578..2579`).
    List {
        /// Element syntactic type.
        elem_ty: RawType,
        /// Element expressions.
        elems: Vec<ExprNode>,
    },
    /// Tuple constructor (`tupNew: e1 .. }`, `Dc 2215..2216`).
    TupleNew(Vec<ExprNode>),
    /// Stage 1 positional struct constructor (`structNew S: e1 .. }`, `Dc 2219..2220`).
    PosStructNew {
        /// Target struct symbol.
        target: SymRef,
        /// Positional field expressions.
        fields: Vec<ExprNode>,
    },
    /// StageR named struct constructor (`structNew S: f1: e1 .. }`, `Dc 2233..2234`).
    NamedStructNew {
        /// Target struct symbol.
        target: SymRef,
        /// Named field initializers.
        fields: Vec<FieldInit>,
    },
    /// Positional slot projection (`field base u32:idx`, `Dc 2547`).
    PosField {
        /// Struct or tuple expression.
        base: Box<ExprNode>,
        /// Zero-based slot index.
        index: u32,
    },
    /// Named field projection (`field base name:`, `Dc 2549` / `dcGetNamedFieldOp`).
    NamedField {
        /// Named struct expression.
        base: Box<ExprNode>,
        /// Field identifier or entity Dc selector.
        field: SymRef,
    },
    /// Positional functional slot update (`with base u32:idx val`, `Dc 2548`).
    PosWith {
        /// Base struct or tuple expression.
        base: Box<ExprNode>,
        /// Zero-based slot index.
        index: u32,
        /// Replacement expression.
        value: Box<ExprNode>,
    },
    /// Named functional field update (`with base name: val`, `Dc 2550` / `dcWithNamedFieldOp`).
    NamedWith {
        /// Base named struct expression.
        base: Box<ExprNode>,
        /// Field identifier or entity Dc selector.
        field: SymRef,
        /// Replacement expression.
        value: Box<ExprNode>,
    },
    /// Mutable lexical buffer allocation (`bufNew T: cap`, `Dc 2580`).
    BufNew {
        /// Element syntactic type.
        elem_ty: RawType,
        /// Capacity `u64` expression.
        cap: Box<ExprNode>,
    },
    /// Lexical variable or top-level constant reference (`Dc 2202`).
    ValueRef {
        /// Optional explicit type annotation.
        ty: Option<RawType>,
        /// Referenced symbol.
        target: SymRef,
    },
    /// Mutable local declaration (`let T/name [init]`, `Dc 2198`).
    Let {
        /// Declared local type.
        ty: RawType,
        /// Local binding name.
        name: String,
        /// Optional initializer (`None` defaults to StageL zero value).
        init: Option<Box<ExprNode>>,
    },
    /// Runtime-immutable local binding (`immu T/name val`, `Dc 2199`).
    Const {
        /// Declared local type.
        ty: RawType,
        /// Local binding name.
        name: String,
        /// Initializer expression.
        value: Box<ExprNode>,
    },
    /// Local variable assignment (`set [T]/name val`, `Dc 2201`).
    Set {
        /// Optional type annotation.
        ty: Option<RawType>,
        /// Target local binding name.
        name: String,
        /// Assigned value expression.
        value: Box<ExprNode>,
    },
    /// Nested local routine declaration (`const v/...`, `Dc 2203..2204`).
    NestedRoutine(Box<RawRoutineDecl>),
    /// Direct routine invocation (`Dc 2211 .. Dc 2212`).
    Call {
        /// Callee symbol (or `Dc 2242` / `Dc 599` for enclosing self-call).
        target: SymRef,
        /// Positional argument expressions.
        args: Vec<ExprNode>,
    },
    /// Inline anonymous routine call (`Dc 2211 Dc 2240 .. Dc 2241 args Dc 2212`).
    InlineCall {
        /// Anonymous routine declaration (`name` synthesized deterministically).
        routine: Box<RawRoutineDecl>,
        /// Positional argument expressions.
        args: Vec<ExprNode>,
    },
    /// Sequential lexical block (`Dc 2213..2214`).
    Block(Vec<ExprNode>),
    /// Conditional expression (`if cond then else`, `Dc 2448`).
    If {
        /// Boolean condition.
        cond: Box<ExprNode>,
        /// Then branch.
        then_br: Box<ExprNode>,
        /// Else branch.
        else_br: Box<ExprNode>,
    },
    /// Pre-test loop (`while cond body`, `Dc 2449`).
    While {
        /// Boolean condition.
        cond: Box<ExprNode>,
        /// `void` loop body.
        body: Box<ExprNode>,
    },
    /// Sequence element iteration (`foreach T/name: list body`, `Dc 2450`).
    ForEach {
        /// Element syntactic type.
        elem_ty: RawType,
        /// Element binding name.
        elem_name: String,
        /// List expression (`l/T`).
        list: Box<ExprNode>,
        /// `void` loop body.
        body: Box<ExprNode>,
    },
    /// Break nearest enclosing loop (`Dc 2451`).
    Break,
    /// Continue nearest enclosing loop (`Dc 2452`).
    Continue,
    /// Early return from current routine (`Dc 2453`).
    Return(Option<Box<ExprNode>>),
    /// Deterministic StageL trap (`fault`, `Dc 2454`).
    Fault,
    /// Unit no-op (`nop`, `Dc 2455`).
    Nop,
    /// Unary built-in operator (`op_sid` = Short Dc ID).
    Unary {
        /// Operator Short Dc ID.
        op_sid: u32,
        /// Operand expression.
        arg: Box<ExprNode>,
    },
    /// Binary built-in operator (`op_sid` = Short Dc ID).
    Binary {
        /// Operator Short Dc ID.
        op_sid: u32,
        /// Left operand.
        left: Box<ExprNode>,
        /// Right operand.
        right: Box<ExprNode>,
    },
    /// Ternary built-in operator (`op_sid` = Short Dc ID).
    Ternary {
        /// Operator Short Dc ID.
        op_sid: u32,
        /// First operand.
        a: Box<ExprNode>,
        /// Second operand.
        b: Box<ExprNode>,
        /// Third operand.
        c: Box<ExprNode>,
    },
    /// StageL faulting numeric conversion (`conv T: x`, `Dc 2541`).
    CheckedConv {
        /// Target scalar type.
        dst_ty: RawType,
        /// Source expression.
        expr: Box<ExprNode>,
    },
    /// StageL same-width bit reinterpretation (`bitcast T: x`, `Dc 2542`).
    Bitcast {
        /// Target scalar type.
        dst_ty: RawType,
        /// Source expression.
        expr: Box<ExprNode>,
    },
    /// StageR total numeric conversion (`conv T: x`, `Dc 2603`).
    TotalConv {
        /// Target numeric type.
        dst_ty: RawType,
        /// Source expression.
        expr: Box<ExprNode>,
    },
    /// StageR algebraic enum variant constructor (`Enum:variant [payload]`).
    EnumVariant {
        /// Target enum symbol.
        target: SymRef,
        /// Variant identifier or entity Dc selector.
        variant: SymRef,
        /// Optional payload expression.
        payload: Option<Box<ExprNode>>,
    },
    /// StageR `option/T:none`.
    OptionNone(RawType),
    /// StageR `option/T:some val`.
    OptionSome {
        /// Inner type `T`.
        inner_ty: RawType,
        /// Wrapped value expression.
        value: Box<ExprNode>,
    },
    /// StageR `result/T:ok val`.
    ResultOk {
        /// Success type `T`.
        ok_ty: RawType,
        /// Success value expression (`Nop` when `ok_ty == Void`).
        value: Box<ExprNode>,
    },
    /// StageR `result/T:err err_val`.
    ResultErr {
        /// Success type `T`.
        ok_ty: RawType,
        /// Error tag expression (`u8`).
        err: Box<ExprNode>,
    },
    /// StageR brand constructor (`wrap Brand: expr`, `Dc 2607`).
    WrapNominal {
        /// Target brand type.
        target_ty: RawType,
        /// Underlying value expression.
        inner: Box<ExprNode>,
    },
    /// StageR brand projection (`unwrap expr`, `Dc 2608`? Wait: exact Short Dc decoded by `decode.rs`).
    UnwrapNominal(Box<ExprNode>),
    /// StageR exhaustive / fallback `match` (`Dc 2456..2457`).
    Match {
        /// Scrutinee expression.
        scrutinee: Box<ExprNode>,
        /// Case arms.
        arms: Vec<MatchArm>,
        /// Optional `else` fallback expression.
        fallback: Option<Box<ExprNode>>,
    },
    /// StageR early-return `?` propagation (`Dc 2458`).
    Propagate(Box<ExprNode>),
}

/// Decoded top-level declaration or standalone module parsed from a graph node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodedGraphItem {
    /// Positional or named struct declaration.
    Struct(RawStructDecl),
    /// Nominal brand / opaque type declaration.
    Brand(RawBrandDecl),
    /// Algebraic enum declaration.
    Enum(RawEnumDecl),
    /// Top-level `const` or `pub` value declaration.
    Const(RawConstDecl),
    /// Top-level routine declaration (from `Dc 2203..2204` or `Dc 2240..2241`).
    Routine(RawRoutineDecl),
    /// Complete StageL 3 (`Dc 2192..2193`) or StageR 3 (`Dc 2221..2222`) module.
    Module(DecodedGraphModule),
}

/// Complete decoded StageL 3 or StageR 3 module (`Dc 2192..2193` or `Dc 2221..2222`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedGraphModule {
    /// `true` for StageR 3 (`Dc 2221..2222`), `false` for StageL 3 (`Dc 2192..2193`).
    pub is_stager: bool,
    /// Optional declared module namespace segments (`ns path/to/mod.`).
    pub namespace: Option<Vec<String>>,
    /// Imported symbols (`use path/to/mod: ... }.`).
    pub uses: Vec<UseItem>,
    /// Struct declarations (Stage 1 positional or StageR named).
    pub structs: Vec<RawStructDecl>,
    /// Brand / opaque type declarations.
    pub brands: Vec<RawBrandDecl>,
    /// Algebraic enum declarations.
    pub enums: Vec<RawEnumDecl>,
    /// Top-level `const` / `pub` value declarations.
    pub consts: Vec<RawConstDecl>,
    /// Top-level routine declarations.
    pub routines: Vec<RawRoutineDecl>,
}
