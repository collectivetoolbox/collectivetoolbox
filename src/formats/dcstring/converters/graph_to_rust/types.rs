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

//! Global StageL 3 / StageR 3 symbol environment (`GraphEnv`), canonical type
//! resolution, Stage 1 <-> StageR carrier bridging, Tarjan SCC recursive-enum
//! boxing, inline `Copy` vs `Arc<Inner>` CoW struct layout analysis, and
//! transitive `CtbList` V3 equality classification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet};

use super::ast::{
    CrateBucket, ExprNode, RType, RawBrandDecl, RawConstDecl, RawEnumDecl,
    RawRoutineDecl, RawStructDecl, RawType, SymRef, UseItem, dc_gid_slug,
    is_zero_cost_scalar_carrier_routine_gid,
    is_zero_cost_scalar_carrier_struct_gid, sanitize_rust_ident_part,
};

fn is_identity_value_ref(expr: &ExprNode) -> bool {
    match expr {
        ExprNode::ValueRef { .. } => true,
        ExprNode::Block(stmts) => {
            stmts.len() == 1 && stmts.first().is_some_and(is_identity_value_ref)
        }
        _ => false,
    }
}

/// Fully qualified Rust item location across the overlaid substitute crates.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RustItemLoc {
    /// Owning static Cargo crate.
    pub crate_bucket: CrateBucket,
    /// Rust module path segments inside `crate_bucket` (e.g. `["std", "dcs"]`).
    pub mod_path: Vec<String>,
    /// Sanitized Rust item identifier (e.g. `S_bigInt_l8589982082` or `r_add_l8589982122`).
    pub ident: String,
}

impl RustItemLoc {
    /// Renders a reference to this item from code emitted inside `from_crate`.
    #[must_use]
    pub fn format_from(&self, from_crate: CrateBucket) -> String {
        let root = if self.crate_bucket == from_crate {
            "crate"
        } else {
            self.crate_bucket.crate_ident()
        };
        if self.mod_path.is_empty() {
            format!("{root}::{}", self.ident)
        } else {
            let mods: Vec<String> = self
                .mod_path
                .iter()
                .map(|s| sanitize_rust_ident_part(s))
                .collect();
            format!("{root}::{}::{}", mods.join("::"), self.ident)
        }
    }
}

/// Canonicalized field of a positional or named struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonField {
    /// Sanitized Rust field identifier (`f0`, `f1`, ... for positional structs;
    /// `f_<sanitized>[_<dc_slug>]` for named structs).
    pub rust_ident: String,
    /// Original StageR field name (empty on Stage 1 positional structs or
    /// un-rehydrated stripped graph fields).
    pub orig_name: String,
    /// Optional assigned field entity Dc ID.
    pub dc_id: Option<u128>,
    /// Canonicalized field type.
    pub ty: RType,
}

/// Canonicalized struct definition (Stage 1 positional or StageR named).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonStructDef {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID (`0` if synthetic module-local).
    pub value_node_id: u128,
    /// `true` for StageR named struct, `false` for Stage 1 positional struct.
    pub is_named: bool,
    /// Export visibility.
    pub is_pub: bool,
    /// Original programmatic name.
    pub name: String,
    /// Home namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Rust item path.
    pub loc: RustItemLoc,
    /// Ordered canonical fields.
    pub fields: Vec<CanonField>,
    /// `true` when emitted as an inline `#[derive(Copy, Clone, ...)]` value struct
    /// (`<= 32` bytes of pure `Copy` scalars), `false` when wrapped in `Arc<Inner>`.
    pub is_inline_copy: bool,
    /// `true` when any field transitively contains a `CtbList` (requiring V3
    /// list-equality metering on `eq`/`ne`).
    pub has_ctb_list: bool,
}

/// Canonicalized StageR nominal brand / opaque type definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonBrandDef {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID.
    pub value_node_id: u128,
    /// Export visibility.
    pub is_pub: bool,
    /// Module-opaque flag.
    pub is_opaque: bool,
    /// Original programmatic name.
    pub name: String,
    /// Home namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Rust item path.
    pub loc: RustItemLoc,
    /// Canonical underlying type.
    pub inner_ty: RType,
    /// `true` when `inner_ty` is `Copy`.
    pub is_copy: bool,
    /// `true` when `inner_ty` transitively contains a `CtbList`.
    pub has_ctb_list: bool,
}

/// Canonicalized variant of a StageR algebraic enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonVariant {
    /// Sanitized Rust variant identifier (`V_<sanitized>[_<dc_slug>]`).
    pub rust_ident: String,
    /// Original StageR variant name (empty if un-rehydrated stripped graph variant).
    pub orig_name: String,
    /// Optional assigned variant entity Dc ID.
    pub dc_id: Option<u128>,
    /// Optional payload type.
    pub payload: Option<RType>,
    /// `true` when this variant's payload participates in a direct value-type
    /// recursion cycle back to the enclosing enum and is wrapped in `Arc<...>`.
    pub boxed_arc: bool,
}

/// Canonicalized StageR algebraic enum definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonEnumDef {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID.
    pub value_node_id: u128,
    /// Export visibility.
    pub is_pub: bool,
    /// Original programmatic name.
    pub name: String,
    /// Home namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Rust item path.
    pub loc: RustItemLoc,
    /// Ordered variants.
    pub variants: Vec<CanonVariant>,
    /// `true` when all variants are unboxed `Copy` scalars (`<= 32` bytes).
    pub is_copy: bool,
    /// `true` when any variant transitively contains a `CtbList`.
    pub has_ctb_list: bool,
}

/// Canonicalized top-level `const` / `pub` immutable value definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonConstDef {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID.
    pub value_node_id: u128,
    /// Export visibility.
    pub is_pub: bool,
    /// Original programmatic name.
    pub name: String,
    /// Home namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Optional module-local `use` scope index for standalone `f1682` modules.
    pub module_scope_id: Option<usize>,
    /// Rust accessor function path (`fn c_<name>_<slug>(ctx) -> Result<T, WasmTrap>`).
    pub loc: RustItemLoc,
    /// Canonical static type.
    pub ty: RType,
    /// Initializer expression AST.
    pub value: ExprNode,
}

/// Canonicalized top-level routine definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonRoutineDef {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID.
    pub value_node_id: u128,
    /// Export visibility.
    pub is_pub: bool,
    /// Original programmatic name.
    pub name: String,
    /// Home namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Optional module-local `use` scope index for standalone `f1682` modules.
    pub module_scope_id: Option<usize>,
    /// Rust function item path (`fn r_<name>_<slug>(ctx, ...) -> Result<Ret, WasmTrap>`).
    pub loc: RustItemLoc,
    /// Canonical return type.
    pub ret_ty: RType,
    /// Canonical formal parameter `(name, ty)` pairs.
    pub params: Vec<(String, RType)>,
    /// Whether the final parameter is slurpy (`l/T`).
    pub is_slurpy: bool,
    /// Whether this routine resides in a zero-cost scalar carrier namespace
    /// (`std/dc_val`, `std/i128`, `std/u128`) and charges `0` V3 entry/loop quota.
    pub zero_cost_carrier: bool,
    /// Routine body AST.
    pub body: ExprNode,
}

/// Module-local lexical scope used when compiling multi-declaration standalone
/// modules (`Dc 2192..2193` or `Dc 2221..2222`, e.g. `f1682` document output)
/// whose internal references may use local or `use`-imported identifiers.
#[derive(Debug, Clone, Default)]
pub struct ModuleScope {
    /// Module namespace segments, if any.
    pub namespace: Option<Vec<String>>,
    /// Imported `(ns_segs, target, alias)` items.
    pub uses: Vec<UseItem>,
    /// Local type names -> canonical `gid`.
    pub local_types: BTreeMap<String, u128>,
    /// Local constant names -> canonical `gid`s.
    pub local_consts: BTreeMap<String, Vec<u128>>,
    /// Local routine names -> canonical `gid`s.
    pub local_routines: BTreeMap<String, Vec<u128>>,
}

/// Resolved standard-library routine global IDs in a snapshot for StageR 3
/// built-in operator lowering (`bigint`, `rat`, `dcmst`, `dcs`).
#[derive(Debug, Clone, Default)]
pub struct StdOperatorTargets {
    /// `std/bigint::bigInt` struct `gid` (`int`).
    pub bigint_struct_gid: Option<u128>,
    /// `std/rat::ratVal` struct `gid` (`rat`).
    pub ratval_struct_gid: Option<u128>,
    /// `std/dc_val::dcVal` struct `gid` (`dc`).
    pub dcval_struct_gid: Option<u128>,
    /// `std/u128::u128Val` struct `gid` (`u128`).
    pub u128val_struct_gid: Option<u128>,
    /// `std/i128::i128Val` struct `gid` (`i128`).
    pub i128val_struct_gid: Option<u128>,
    /// `std/dcs::decodeDcsDctf` `(l/u8 -> result/dcs)` for `(dcs -> dcs)` `step` shims.
    pub dcs_decode_dctf: Option<u128>,
    /// `std/dcs::encodeDcsDctf` `(dcs -> l/u8)` for `(dcs -> dcs)` `step` shims.
    pub dcs_encode_dctf: Option<u128>,
    /// True in pre-`e68d11e078` graph snapshots where `std/dcmst::dcsFromS`
    /// (`l8589984707`) validated via `tryDcsFromS` (`l8589982135`) and StageR
    /// `dcsFromS` (`Dc 2612`) returned `result/dcs` instead of `dcs`.
    pub stager_dcs_from_s_returns_result: bool,
}

/// Input registration record for a single discovered graph declaration before
/// global type canonicalization.
#[derive(Debug, Clone)]
pub struct RawGraphDeclInput {
    /// Canonical graph entity/Dc global ID.
    pub gid: u128,
    /// Active decomposition value node ID.
    pub value_node_id: u128,
    /// Home namespace segments (`None` for standalone non-module items).
    pub namespace: Option<Vec<String>>,
    /// Target Cargo crate and module path where this item will be emitted
    /// (or referenced if reused from `HEAD`).
    pub target_crate: CrateBucket,
    /// Target Rust module path inside `target_crate`.
    pub target_mod_path: Vec<String>,
    /// Optional standalone module scope index.
    pub module_scope_id: Option<usize>,
    /// Decoded declaration payload.
    pub payload: RawGraphDeclPayload,
}

/// Raw declaration variant inside [`RawGraphDeclInput`].
#[derive(Debug, Clone)]
pub enum RawGraphDeclPayload {
    /// Positional or named struct.
    Struct(RawStructDecl),
    /// Nominal brand / opaque type.
    Brand(RawBrandDecl),
    /// Algebraic enum.
    Enum(RawEnumDecl),
    /// Top-level `const` / `pub` value.
    Const(RawConstDecl),
    /// Top-level routine.
    Routine(RawRoutineDecl),
}

/// Complete canonicalized type and symbol environment for a graph snapshot.
#[derive(Debug, Clone, Default)]
pub struct GraphEnv {
    /// Positional and named struct definitions keyed by `gid`.
    pub structs: BTreeMap<u128, CanonStructDef>,
    /// Nominal brand definitions keyed by `gid`.
    pub brands: BTreeMap<u128, CanonBrandDef>,
    /// Algebraic enum definitions keyed by `gid`.
    pub enums: BTreeMap<u128, CanonEnumDef>,
    /// Top-level constant definitions keyed by `gid`.
    pub consts: BTreeMap<u128, CanonConstDef>,
    /// Top-level routine definitions keyed by `gid`.
    pub routines: BTreeMap<u128, CanonRoutineDef>,
    /// Exported `pub` type symbols by `(namespace_key, name) -> gid`.
    pub exported_types: BTreeMap<(String, String), u128>,
    /// Exported `pub` constant symbols by `(namespace_key, name) -> Vec<gid>`.
    pub exported_consts: BTreeMap<(String, String), Vec<u128>>,
    /// Exported `pub` routine symbols by `(namespace_key, name) -> Vec<gid>`.
    pub exported_routines: BTreeMap<(String, String), Vec<u128>>,
    /// Standalone module lexical scopes.
    pub module_scopes: Vec<ModuleScope>,
    /// Resolved standard-library carrier and DcTF framing targets.
    pub std_targets: StdOperatorTargets,
}

impl GraphEnv {
    /// Builds and canonicalizes a [`GraphEnv`] from all discovered declarations
    /// and standalone module scopes in a snapshot.
    ///
    /// # Errors
    /// Returns an error if any type reference is unresolved or malformed.
    #[allow(
        clippy::too_many_lines,
        reason = "Two-pass registration, canonical type resolution, Tarjan SCC cycle boxing, and Copy/CtbList fixed-point classification form one cohesive pipeline"
    )]
    pub fn build(
        decls: Vec<RawGraphDeclInput>,
        module_scopes: Vec<ModuleScope>,
    ) -> Result<Self> {
        let mut env = Self {
            module_scopes,
            ..Self::default()
        };

        let mut raw_structs = Vec::new();
        let mut raw_brands = Vec::new();
        let mut raw_enums = Vec::new();
        let mut raw_consts = Vec::new();
        let mut raw_routines = Vec::new();
        let mut zero_cost_carrier_scopes = BTreeSet::new();

        // Pass 1: Register all type/value/routine stubs and namespace exports.
        for item in decls {
            let slug = dc_gid_slug(item.gid);
            let ns_key = item.namespace.as_ref().map(|s| s.join("/"));
            match item.payload {
                RawGraphDeclPayload::Struct(s) => {
                    if is_zero_cost_scalar_carrier_struct_gid(item.gid)
                        && let Some(sid) = item.module_scope_id
                    {
                        zero_cost_carrier_scopes.insert(sid);
                    }
                    match item.gid {
                        8_589_980_641 => {
                            env.std_targets.dcval_struct_gid = Some(item.gid);
                        }
                        8_589_980_643 => {
                            env.std_targets.u128val_struct_gid = Some(item.gid);
                        }
                        8_589_980_642 => {
                            env.std_targets.i128val_struct_gid = Some(item.gid);
                        }
                        8_589_982_082 => {
                            env.std_targets.bigint_struct_gid = Some(item.gid);
                        }
                        8_589_982_083 => {
                            env.std_targets.ratval_struct_gid = Some(item.gid);
                        }
                        _ => {}
                    }
                    if s.is_pub
                        && let Some(ref nk) = ns_key
                    {
                        env.exported_types
                            .insert((nk.clone(), s.name.clone()), item.gid);
                    }
                    let ident = format!(
                        "S_{}_{slug}",
                        sanitize_rust_ident_part(&s.name)
                    );
                    let loc = RustItemLoc {
                        crate_bucket: item.target_crate,
                        mod_path: item.target_mod_path.clone(),
                        ident,
                    };
                    env.structs.insert(
                        item.gid,
                        CanonStructDef {
                            gid: item.gid,
                            value_node_id: item.value_node_id,
                            is_named: s.is_named,
                            is_pub: s.is_pub,
                            name: s.name.clone(),
                            namespace: item.namespace.clone(),
                            loc,
                            fields: Vec::new(),
                            is_inline_copy: false,
                            has_ctb_list: false,
                        },
                    );
                    raw_structs.push((item.gid, item.module_scope_id, s));
                }
                RawGraphDeclPayload::Brand(b) => {
                    if b.is_pub
                        && let Some(ref nk) = ns_key
                    {
                        env.exported_types
                            .insert((nk.clone(), b.name.clone()), item.gid);
                    }
                    let ident = format!(
                        "B_{}_{slug}",
                        sanitize_rust_ident_part(&b.name)
                    );
                    let loc = RustItemLoc {
                        crate_bucket: item.target_crate,
                        mod_path: item.target_mod_path.clone(),
                        ident,
                    };
                    env.brands.insert(
                        item.gid,
                        CanonBrandDef {
                            gid: item.gid,
                            value_node_id: item.value_node_id,
                            is_pub: b.is_pub,
                            is_opaque: b.is_opaque,
                            name: b.name.clone(),
                            namespace: item.namespace.clone(),
                            loc,
                            inner_ty: RType::Void,
                            is_copy: false,
                            has_ctb_list: false,
                        },
                    );
                    raw_brands.push((item.gid, item.module_scope_id, b));
                }
                RawGraphDeclPayload::Enum(e) => {
                    if e.is_pub
                        && let Some(ref nk) = ns_key
                    {
                        env.exported_types
                            .insert((nk.clone(), e.name.clone()), item.gid);
                    }
                    let ident = format!(
                        "E_{}_{slug}",
                        sanitize_rust_ident_part(&e.name)
                    );
                    let loc = RustItemLoc {
                        crate_bucket: item.target_crate,
                        mod_path: item.target_mod_path.clone(),
                        ident,
                    };
                    env.enums.insert(
                        item.gid,
                        CanonEnumDef {
                            gid: item.gid,
                            value_node_id: item.value_node_id,
                            is_pub: e.is_pub,
                            name: e.name.clone(),
                            namespace: item.namespace.clone(),
                            loc,
                            variants: Vec::new(),
                            is_copy: false,
                            has_ctb_list: false,
                        },
                    );
                    raw_enums.push((item.gid, item.module_scope_id, e));
                }
                RawGraphDeclPayload::Const(c) => {
                    if c.is_pub
                        && let Some(ref nk) = ns_key
                    {
                        env.exported_consts
                            .entry((nk.clone(), c.name.clone()))
                            .or_default()
                            .push(item.gid);
                    }
                    raw_consts.push((
                        item.gid,
                        item.value_node_id,
                        item.namespace,
                        item.target_crate,
                        item.target_mod_path,
                        item.module_scope_id,
                        c,
                    ));
                }
                RawGraphDeclPayload::Routine(r) => {
                    if r.is_pub {
                        if let Some(ref nk) = ns_key {
                            env.exported_routines
                                .entry((nk.clone(), r.name.clone()))
                                .or_default()
                                .push(item.gid);
                        }
                        if item.gid == 8_589_987_673 {
                            env.std_targets.dcs_decode_dctf = Some(item.gid);
                        } else if item.gid == 8_589_987_672 {
                            env.std_targets.dcs_encode_dctf = Some(item.gid);
                        }
                    }
                    if item.gid == 8_589_984_707
                        && !is_identity_value_ref(&r.body)
                    {
                        env.std_targets.stager_dcs_from_s_returns_result = true;
                    }
                    raw_routines.push((
                        item.gid,
                        item.value_node_id,
                        item.namespace,
                        item.target_crate,
                        item.target_mod_path,
                        item.module_scope_id,
                        r,
                    ));
                }
            }
        }

        // Pass 2: Canonicalize all struct, brand, and enum member types.
        for (gid, scope_id, s) in raw_structs {
            let mut fields = Vec::with_capacity(s.fields.len());
            for (idx, f) in s.fields.iter().enumerate() {
                let ty = env.canonicalize_type(&f.ty, scope_id)?;
                let rust_ident = if s.is_named {
                    match (f.name.is_empty(), f.dc_id) {
                        (true, Some(fgid)) => {
                            format!("f_{}", dc_gid_slug(fgid))
                        }
                        (false, Some(fgid)) => format!(
                            "f_{}_{}",
                            sanitize_rust_ident_part(&f.name),
                            dc_gid_slug(fgid)
                        ),
                        (_, None) => {
                            format!("f_{}", sanitize_rust_ident_part(&f.name))
                        }
                    }
                } else {
                    format!("f{idx}")
                };
                fields.push(CanonField {
                    rust_ident,
                    orig_name: f.name.clone(),
                    dc_id: f.dc_id,
                    ty,
                });
            }
            if let Some(def) = env.structs.get_mut(&gid) {
                def.fields = fields;
            }
        }

        for (gid, scope_id, b) in raw_brands {
            let inner_ty = env.canonicalize_type(&b.inner_ty, scope_id)?;
            if let Some(def) = env.brands.get_mut(&gid) {
                def.inner_ty = inner_ty;
            }
        }

        for (gid, scope_id, e) in raw_enums {
            let mut variants = Vec::with_capacity(e.variants.len());
            for v in &e.variants {
                let payload = match &v.payload {
                    Some(pt) => Some(env.canonicalize_type(pt, scope_id)?),
                    None => None,
                };
                let rust_ident = match (v.name.is_empty(), v.dc_id) {
                    (true, Some(vgid)) => format!("V_{}", dc_gid_slug(vgid)),
                    (false, Some(vgid)) => format!(
                        "V_{}_{}",
                        sanitize_rust_ident_part(&v.name),
                        dc_gid_slug(vgid)
                    ),
                    (_, None) => {
                        format!("V_{}", sanitize_rust_ident_part(&v.name))
                    }
                };
                variants.push(CanonVariant {
                    rust_ident,
                    orig_name: v.name.clone(),
                    dc_id: v.dc_id,
                    payload,
                    boxed_arc: false,
                });
            }
            if let Some(def) = env.enums.get_mut(&gid) {
                def.variants = variants;
            }
        }

        // Pass 3: Canonicalize top-level constants and routines (applying
        // Stage 1 -> StageR carrier bridging on Stage 1 signatures automatically
        // because `dcVal`, `u128Val`, `i128Val`, `bigInt`, and `ratVal` share
        // canonical `RType`s!).
        for (gid, val_nid, ns, tcrate, tmod, scope_id, c) in raw_consts {
            let ty = env.canonicalize_type(&c.ty, scope_id)?;
            let slug = dc_gid_slug(gid);
            let ident =
                format!("c_{}_{slug}", sanitize_rust_ident_part(&c.name));
            env.consts.insert(
                gid,
                CanonConstDef {
                    gid,
                    value_node_id: val_nid,
                    is_pub: c.is_pub,
                    name: c.name,
                    namespace: ns,
                    module_scope_id: scope_id,
                    loc: RustItemLoc {
                        crate_bucket: tcrate,
                        mod_path: tmod,
                        ident,
                    },
                    ty,
                    value: c.value,
                },
            );
        }

        for (gid, val_nid, ns, tcrate, tmod, scope_id, r) in raw_routines {
            let ret_ty = env.canonicalize_type(&r.ret_ty, scope_id)?;
            let mut params = Vec::with_capacity(r.params.len());
            for p in &r.params {
                let pty = env.canonicalize_type(&p.ty, scope_id)?;
                params.push((p.name.clone(), pty));
            }
            let zero_cost_carrier = is_zero_cost_scalar_carrier_routine_gid(gid)
                || scope_id
                    .is_some_and(|sid| zero_cost_carrier_scopes.contains(&sid));
            let slug = dc_gid_slug(gid);
            let ident =
                format!("r_{}_{slug}", sanitize_rust_ident_part(&r.name));
            env.routines.insert(
                gid,
                CanonRoutineDef {
                    gid,
                    value_node_id: val_nid,
                    is_pub: r.is_pub,
                    name: r.name,
                    namespace: ns,
                    module_scope_id: scope_id,
                    loc: RustItemLoc {
                        crate_bucket: tcrate,
                        mod_path: tmod,
                        ident,
                    },
                    ret_ty,
                    params,
                    is_slurpy: r.is_slurpy,
                    zero_cost_carrier,
                    body: r.body,
                },
            );
        }

        // Pass 4: Mark recursive enum variant payloads (`Arc<Payload>`),
        // compute inline `Copy` layout eligibility, and compute transitive
        // `has_ctb_list` V3 equality flags.
        env.compute_recursive_enum_boxing();
        env.compute_layout_and_list_flags();

        Ok(env)
    }

    /// Resolves a syntactic [`RawType`] to its canonical [`RType`].
    ///
    /// # Errors
    /// Returns an error if a struct or nominal symbol cannot be resolved.
    pub fn canonicalize_type(
        &self,
        raw: &RawType,
        scope_id: Option<usize>,
    ) -> Result<RType> {
        match raw {
            RawType::Void => Ok(RType::Void),
            RawType::Never => Ok(RType::Never),
            RawType::B => Ok(RType::B),
            RawType::U8 => Ok(RType::U8),
            RawType::I32 => Ok(RType::I32),
            RawType::U32 => Ok(RType::U32),
            RawType::I64 => Ok(RType::I64),
            RawType::U64 => Ok(RType::U64),
            RawType::I128 => Ok(RType::I128),
            RawType::U128 => Ok(RType::U128),
            RawType::Dc => Ok(RType::Dc),
            RawType::Dcs => Ok(RType::Dcs),
            RawType::S => Ok(RType::S),
            RawType::Error => Ok(RType::Error),
            RawType::Int => {
                let gid = self.std_targets.bigint_struct_gid.context(
                    "StageR 'int' type used without std/bigint::bigInt in GraphEnv",
                )?;
                Ok(RType::PosStruct(gid))
            }
            RawType::Rat => {
                let gid = self.std_targets.ratval_struct_gid.context(
                    "StageR 'rat' type used without std/rat::ratVal in GraphEnv",
                )?;
                Ok(RType::PosStruct(gid))
            }
            RawType::List(inner) => {
                Ok(RType::List(Box::new(self.canonicalize_type(inner, scope_id)?)))
            }
            RawType::Buf(inner) => {
                Ok(RType::Buf(Box::new(self.canonicalize_type(inner, scope_id)?)))
            }
            RawType::Option(inner) => Ok(RType::Option(Box::new(
                self.canonicalize_type(inner, scope_id)?,
            ))),
            RawType::Result(inner) => Ok(RType::Result(Box::new(
                self.canonicalize_type(inner, scope_id)?,
            ))),
            RawType::Tuple(elems) => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    out.push(self.canonicalize_type(e, scope_id)?);
                }
                Ok(RType::Tuple(out))
            }
            RawType::Struct(sym) | RawType::Nominal(sym) => {
                let gid = self.resolve_type_sym(sym, scope_id)?;
                self.rtype_for_type_gid(gid)
            }
        }
    }

    /// Maps a resolved type `gid` to its canonical [`RType`] (collapsing the
    /// three 128-bit scalar carriers `dcVal`, `u128Val`, and `i128Val` directly
    /// onto `RType::Dc`, `RType::U128`, and `RType::I128`).
    pub fn rtype_for_type_gid(&self, gid: u128) -> Result<RType> {
        if self.std_targets.dcval_struct_gid == Some(gid) {
            return Ok(RType::Dc);
        }
        if self.std_targets.u128val_struct_gid == Some(gid) {
            return Ok(RType::U128);
        }
        if self.std_targets.i128val_struct_gid == Some(gid) {
            return Ok(RType::I128);
        }
        if let Some(s) = self.structs.get(&gid) {
            return Ok(if s.is_named {
                RType::NamedStruct(gid)
            } else {
                RType::PosStruct(gid)
            });
        }
        if self.brands.contains_key(&gid) {
            return Ok(RType::Brand(gid));
        }
        if self.enums.contains_key(&gid) {
            return Ok(RType::Enum(gid));
        }
        bail!("Unknown type entity Dc {} in GraphEnv", dc_gid_slug(gid))
    }

    /// Resolves a type [`SymRef`] (`Dc` or `Ident`) within an optional module scope.
    pub fn resolve_type_sym(
        &self,
        sym: &SymRef,
        scope_id: Option<usize>,
    ) -> Result<u128> {
        match sym {
            SymRef::Dc(gid) => Ok(*gid),
            SymRef::Ident(name) => {
                let sid = scope_id.with_context(|| {
                    format!(
                        "Unresolved identifier type '{name}' without enclosing module scope"
                    )
                })?;
                let scope = self
                    .module_scopes
                    .get(sid)
                    .context("Module scope ID out of bounds")?;
                if let Some(&gid) = scope.local_types.get(name) {
                    return Ok(gid);
                }
                if let Some(ref ns) = scope.namespace {
                    let nk = ns.join("/");
                    if let Some(&gid) =
                        self.exported_types.get(&(nk, name.clone()))
                    {
                        return Ok(gid);
                    }
                }
                for u in &scope.uses {
                    // Reason for fallback: unaliased `use` imports bind under their imported identifier name (or non-matching `""` for bare `dc/...` targets).
                    let local_alias = u.alias.as_deref().unwrap_or(match &u.target {
                        SymRef::Ident(tname) => tname.as_str(),
                        SymRef::Dc(_) => "",
                    });
                    if local_alias != name {
                        continue;
                    }
                    match &u.target {
                        SymRef::Dc(gid) => {
                            if self.structs.contains_key(gid)
                                || self.brands.contains_key(gid)
                                || self.enums.contains_key(gid)
                            {
                                return Ok(*gid);
                            }
                        }
                        SymRef::Ident(orig) => {
                            let dep_nk = u.ns_segs.join("/");
                            if let Some(&gid) =
                                self.exported_types.get(&(dep_nk, orig.clone()))
                            {
                                return Ok(gid);
                            }
                        }
                    }
                }
                bail!("Unresolved type identifier '{name}' in module scope")
            }
        }
    }

    /// Resolves all candidate top-level routine `gid`s matching `sym` in `scope_id`.
    pub fn resolve_routine_candidates(
        &self,
        sym: &SymRef,
        scope_id: Option<usize>,
    ) -> Result<Vec<u128>> {
        match sym {
            SymRef::Dc(gid) => {
                ensure!(
                    self.routines.contains_key(gid),
                    "Unknown routine Dc {} in GraphEnv",
                    dc_gid_slug(*gid)
                );
                Ok(vec![*gid])
            }
            SymRef::Ident(name) => {
                let sid = scope_id.with_context(|| {
                    format!(
                        "Unresolved routine identifier '{name}' without module scope"
                    )
                })?;
                let scope = self
                    .module_scopes
                    .get(sid)
                    .context("Module scope ID out of bounds")?;
                let mut out = Vec::new();
                if let Some(locals) = scope.local_routines.get(name) {
                    for &g in locals {
                        if !out.contains(&g) {
                            out.push(g);
                        }
                    }
                }
                if let Some(ref ns) = scope.namespace {
                    let nk = ns.join("/");
                    if let Some(exps) =
                        self.exported_routines.get(&(nk, name.clone()))
                    {
                        for &g in exps {
                            if !out.contains(&g) {
                                out.push(g);
                            }
                        }
                    }
                }
                for u in &scope.uses {
                    // Reason for fallback: unaliased `use` imports bind under their imported identifier name (or non-matching `""` for bare `dc/...` targets).
                    let local_alias = u.alias.as_deref().unwrap_or(match &u.target {
                        SymRef::Ident(tname) => tname.as_str(),
                        SymRef::Dc(_) => "",
                    });
                    if local_alias != name {
                        continue;
                    }
                    match &u.target {
                        SymRef::Dc(gid) => {
                            if self.routines.contains_key(gid)
                                && !out.contains(gid)
                            {
                                out.push(*gid);
                            }
                        }
                        SymRef::Ident(orig) => {
                            let dep_nk = u.ns_segs.join("/");
                            if let Some(exps) = self
                                .exported_routines
                                .get(&(dep_nk, orig.clone()))
                            {
                                for &g in exps {
                                    if !out.contains(&g) {
                                        out.push(g);
                                    }
                                }
                            }
                        }
                    }
                }
                ensure!(
                    !out.is_empty(),
                    "Unresolved routine identifier '{name}' in module scope"
                );
                Ok(out)
            }
        }
    }

    /// Resolves all candidate top-level constant `gid`s matching `sym` in `scope_id`.
    pub fn resolve_const_candidates(
        &self,
        sym: &SymRef,
        scope_id: Option<usize>,
    ) -> Result<Vec<u128>> {
        match sym {
            SymRef::Dc(gid) => {
                ensure!(
                    self.consts.contains_key(gid),
                    "Unknown top-level constant Dc {} in GraphEnv",
                    dc_gid_slug(*gid)
                );
                Ok(vec![*gid])
            }
            SymRef::Ident(name) => {
                let sid = scope_id.with_context(|| {
                    format!(
                        "Unresolved constant identifier '{name}' without module scope"
                    )
                })?;
                let scope = self
                    .module_scopes
                    .get(sid)
                    .context("Module scope ID out of bounds")?;
                let mut out = Vec::new();
                if let Some(locals) = scope.local_consts.get(name) {
                    for &g in locals {
                        if !out.contains(&g) {
                            out.push(g);
                        }
                    }
                }
                if let Some(ref ns) = scope.namespace {
                    let nk = ns.join("/");
                    if let Some(exps) =
                        self.exported_consts.get(&(nk, name.clone()))
                    {
                        for &g in exps {
                            if !out.contains(&g) {
                                out.push(g);
                            }
                        }
                    }
                }
                for u in &scope.uses {
                    // Reason for fallback: unaliased `use` imports bind under their imported identifier name (or non-matching `""` for bare `dc/...` targets).
                    let local_alias = u.alias.as_deref().unwrap_or(match &u.target {
                        SymRef::Ident(tname) => tname.as_str(),
                        SymRef::Dc(_) => "",
                    });
                    if local_alias != name {
                        continue;
                    }
                    match &u.target {
                        SymRef::Dc(gid) => {
                            if self.consts.contains_key(gid)
                                && !out.contains(gid)
                            {
                                out.push(*gid);
                            }
                        }
                        SymRef::Ident(orig) => {
                            let dep_nk = u.ns_segs.join("/");
                            if let Some(exps) = self
                                .exported_consts
                                .get(&(dep_nk, orig.clone()))
                            {
                                for &g in exps {
                                    if !out.contains(&g) {
                                        out.push(g);
                                    }
                                }
                            }
                        }
                    }
                }
                ensure!(
                    !out.is_empty(),
                    "Unresolved constant identifier '{name}' in module scope"
                );
                Ok(out)
            }
        }
    }

    /// Returns `true` when values of `ty` implement Rust `Copy`.
    #[must_use]
    pub fn is_copy_type(&self, ty: &RType) -> bool {
        match ty {
            RType::Void
            | RType::Never
            | RType::B
            | RType::U8
            | RType::I32
            | RType::U32
            | RType::I64
            | RType::U64
            | RType::I128
            | RType::U128
            | RType::Dc
            | RType::Error => true,
            RType::Dcs | RType::S | RType::List(_) | RType::Buf(_) => false,
            RType::Option(inner) | RType::Result(inner) => {
                self.is_copy_type(inner)
            }
            RType::Tuple(elems) => {
                elems.len() <= 12 && elems.iter().all(|e| self.is_copy_type(e))
            }
            RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                self.structs.get(gid).is_some_and(|s| s.is_inline_copy)
            }
            RType::Brand(gid) => {
                self.brands.get(gid).is_some_and(|b| b.is_copy)
            }
            RType::Enum(gid) => self.enums.get(gid).is_some_and(|e| e.is_copy),
        }
    }

    /// Returns `true` when formal parameters of `ty` are passed by shared reference (`&Ty`)
    /// across generated Graph-to-Rust routines to avoid `Arc` reference-count traffic.
    #[inline]
    #[must_use]
    pub fn is_ref_param_type(&self, ty: &RType) -> bool {
        !self.is_copy_type(ty)
    }

    /// Formats the Rust type of a local variable (using stack [`ctb_wasm_substitute_rt::LocalBuf`]
    /// when `stack_local_buf` escape analysis succeeded).
    pub fn format_local_rust_type(
        &self,
        ty: &RType,
        stack_local_buf: bool,
        from_crate: CrateBucket,
    ) -> Result<String> {
        if stack_local_buf && let RType::Buf(inner) = ty {
            return Ok(format!(
                "ctb_wasm_substitute_rt::LocalBuf<{}>",
                self.format_rust_type(inner, from_crate)?
            ));
        }
        self.format_rust_type(ty, from_crate)
    }

    /// Returns `true` when `ty` is or transitively contains a `CtbList`
    /// (`l/T`, `s`, `dcs`), requiring V3 list-equality quota accounting.
    #[must_use]
    pub fn contains_ctb_list(&self, ty: &RType) -> bool {
        match ty {
            RType::Dcs | RType::S | RType::List(_) => true,
            RType::Void
            | RType::Never
            | RType::B
            | RType::U8
            | RType::I32
            | RType::U32
            | RType::I64
            | RType::U64
            | RType::I128
            | RType::U128
            | RType::Dc
            | RType::Error
            | RType::Buf(_) => false,
            RType::Option(inner) | RType::Result(inner) => {
                self.contains_ctb_list(inner)
            }
            RType::Tuple(elems) => {
                elems.iter().any(|e| self.contains_ctb_list(e))
            }
            RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                self.structs.get(gid).is_some_and(|s| s.has_ctb_list)
            }
            RType::Brand(gid) => {
                self.brands.get(gid).is_some_and(|b| b.has_ctb_list)
            }
            RType::Enum(gid) => {
                self.enums.get(gid).is_some_and(|e| e.has_ctb_list)
            }
        }
    }

    /// Formats `ty` as a Rust static type valid inside `from_crate`.
    pub fn format_rust_type(
        &self,
        ty: &RType,
        from_crate: CrateBucket,
    ) -> Result<String> {
        match ty {
            RType::Void | RType::Never => Ok("()".to_owned()),
            RType::B => Ok("bool".to_owned()),
            RType::U8 | RType::Error => Ok("u8".to_owned()),
            RType::I32 => Ok("i32".to_owned()),
            RType::U32 => Ok("u32".to_owned()),
            RType::I64 => Ok("i64".to_owned()),
            RType::U64 => Ok("u64".to_owned()),
            RType::I128 => Ok("i128".to_owned()),
            RType::U128 | RType::Dc => Ok("u128".to_owned()),
            RType::Dcs | RType::S => {
                Ok("ctb_wasm_substitute_rt::CtbList<u128>".to_owned())
            }
            RType::List(inner) => Ok(format!(
                "ctb_wasm_substitute_rt::CtbList<{}>",
                self.format_rust_type(inner, from_crate)?
            )),
            RType::Buf(inner) => Ok(format!(
                "ctb_wasm_substitute_rt::CtbBuf<{}>",
                self.format_rust_type(inner, from_crate)?
            )),
            RType::Option(inner) => Ok(format!(
                "std::option::Option<{}>",
                self.format_rust_type(inner, from_crate)?
            )),
            RType::Result(inner) => Ok(format!(
                "std::result::Result<{}, u8>",
                self.format_rust_type(inner, from_crate)?
            )),
            RType::Tuple(elems) => {
                if elems.is_empty() {
                    Ok("()".to_owned())
                } else if let [only] = elems.as_slice() {
                    Ok(format!("({},)", self.format_rust_type(only, from_crate)?))
                } else if elems.len() <= 12 {
                    let parts: Vec<String> = elems
                        .iter()
                        .map(|t| self.format_rust_type(t, from_crate))
                        .collect::<Result<Vec<String>>>()?;
                    Ok(format!("({})", parts.join(", ")))
                } else {
                    // Arity > 12 nests `(first_12, (rest...))` deterministically.
                    let head: Vec<String> = elems
                        .iter()
                        .take(11)
                        .map(|t| self.format_rust_type(t, from_crate))
                        .collect::<Result<Vec<String>>>()?;
                    let tail =
                        RType::Tuple(elems.iter().skip(11).cloned().collect());
                    Ok(format!(
                        "({}, {})",
                        head.join(", "),
                        self.format_rust_type(&tail, from_crate)?
                    ))
                }
            }
            RType::PosStruct(gid) | RType::NamedStruct(gid) => self
                .structs
                .get(gid)
                .map(|s| s.loc.format_from(from_crate))
                .with_context(|| {
                    format!("Unknown struct {} in GraphEnv", dc_gid_slug(*gid))
                }),
            RType::Brand(gid) => self
                .brands
                .get(gid)
                .map(|b| b.loc.format_from(from_crate))
                .with_context(|| {
                    format!("Unknown brand {} in GraphEnv", dc_gid_slug(*gid))
                }),
            RType::Enum(gid) => self
                .enums
                .get(gid)
                .map(|e| e.loc.format_from(from_crate))
                .with_context(|| {
                    format!("Unknown enum {} in GraphEnv", dc_gid_slug(*gid))
                }),
        }
    }

    fn collect_direct_value_type_deps(ty: &RType, out: &mut BTreeSet<u128>) {
        match ty {
            RType::List(_) | RType::Buf(_) => {
                // `CtbList` and `Vec` already heap-allocate, breaking Rust `Sized` cycles.
            }
            RType::Option(inner) | RType::Result(inner) => {
                Self::collect_direct_value_type_deps(inner, out);
            }
            RType::Tuple(elems) => {
                for e in elems {
                    Self::collect_direct_value_type_deps(e, out);
                }
            }
            RType::PosStruct(gid)
            | RType::NamedStruct(gid)
            | RType::Brand(gid)
            | RType::Enum(gid) => {
                out.insert(*gid);
            }
            _ => {}
        }
    }

    fn compute_recursive_enum_boxing(&mut self) {
        // Build direct `Sized` value-containment adjacency map for all nominal types
        // ( noting non-inline structs wrap in `Arc<Inner>`, we only treat inline or
        // potentially inline value edges — wait: before `is_inline_copy` is decided,
        // non-Copy structs will wrap in `Arc<Inner>`, while enums that contain a
        // cycle through `Option`/`Tuple`/`Brand`/inline-struct/self MUST box the
        // recursive variant payload in `Arc` so Rust `Sized` always succeeds!).
        let mut adj: BTreeMap<u128, BTreeSet<u128>> = BTreeMap::new();
        for (&gid, s) in &self.structs {
            let mut deps = BTreeSet::new();
            for f in &s.fields {
                Self::collect_direct_value_type_deps(&f.ty, &mut deps);
            }
            adj.insert(gid, deps);
        }
        for (&gid, b) in &self.brands {
            let mut deps = BTreeSet::new();
            Self::collect_direct_value_type_deps(&b.inner_ty, &mut deps);
            adj.insert(gid, deps);
        }
        for (&gid, e) in &self.enums {
            let mut deps = BTreeSet::new();
            for v in &e.variants {
                if let Some(ref p) = v.payload {
                    Self::collect_direct_value_type_deps(p, &mut deps);
                }
            }
            adj.insert(gid, deps);
        }

        // For each enum `egid` and each variant payload, check via BFS on `adj`
        // whether any direct value dependency of that payload can reach `egid`.
        let enum_gids: Vec<u128> = self.enums.keys().copied().collect();
        for egid in enum_gids {
            let Some(edef) = self.enums.get(&egid) else {
                continue;
            };
            let mut box_flags = vec![false; edef.variants.len()];
            for (vidx, v) in edef.variants.iter().enumerate() {
                let Some(ref p) = v.payload else {
                    continue;
                };
                let mut seeds = BTreeSet::new();
                Self::collect_direct_value_type_deps(p, &mut seeds);
                let mut visited = BTreeSet::new();
                let mut stack: Vec<u128> = seeds.into_iter().collect();
                let mut reaches_self = false;
                while let Some(cur) = stack.pop() {
                    if cur == egid {
                        reaches_self = true;
                        break;
                    }
                    if !visited.insert(cur) {
                        continue;
                    }
                    if let Some(nexts) = adj.get(&cur) {
                        for &nx in nexts {
                            stack.push(nx);
                        }
                    }
                }
                if reaches_self
                    && let Some(slot) = box_flags.get_mut(vidx)
                {
                    *slot = true;
                }
            }
            if let Some(edef_mut) = self.enums.get_mut(&egid) {
                for (v, flag) in edef_mut.variants.iter_mut().zip(box_flags) {
                    v.boxed_arc = flag;
                }
            }
        }
    }

    fn estimate_inline_scalar_bytes(&self, ty: &RType, depth: usize) -> Option<usize> {
        if depth > 16 {
            return None;
        }
        match ty {
            RType::Void | RType::Never => Some(0),
            RType::B | RType::U8 | RType::Error => Some(1),
            RType::I32 | RType::U32 => Some(4),
            RType::I64 | RType::U64 => Some(8),
            RType::I128 | RType::U128 | RType::Dc => Some(16),
            RType::Dcs | RType::S | RType::List(_) | RType::Buf(_) => None,
            RType::Option(inner) | RType::Result(inner) => self
                .estimate_inline_scalar_bytes(inner, depth.saturating_add(1))?
                .checked_add(4),
            RType::Tuple(elems) => {
                if elems.len() > 12 {
                    return None;
                }
                let mut sum = 0usize;
                for e in elems {
                    sum = sum.checked_add(
                        self.estimate_inline_scalar_bytes(
                            e,
                            depth.saturating_add(1),
                        )?,
                    )?;
                }
                Some(sum)
            }
            RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                let s = self.structs.get(gid)?;
                if !s.is_inline_copy {
                    return None;
                }
                let mut sum = 0usize;
                for f in &s.fields {
                    sum = sum.checked_add(
                        self.estimate_inline_scalar_bytes(
                            &f.ty,
                            depth.saturating_add(1),
                        )?,
                    )?;
                }
                Some(sum)
            }
            RType::Brand(gid) => {
                let b = self.brands.get(gid)?;
                if !b.is_copy {
                    return None;
                }
                self.estimate_inline_scalar_bytes(
                    &b.inner_ty,
                    depth.saturating_add(1),
                )
            }
            RType::Enum(gid) => {
                let e = self.enums.get(gid)?;
                if !e.is_copy {
                    return None;
                }
                let mut max_pay = 0usize;
                for v in &e.variants {
                    if v.boxed_arc {
                        return None;
                    }
                    if let Some(ref p) = v.payload {
                        max_pay = max_pay.max(self.estimate_inline_scalar_bytes(
                            p,
                            depth.saturating_add(1),
                        )?);
                    }
                }
                max_pay.checked_add(4)
            }
        }
    }

    fn compute_layout_and_list_flags(&mut self) {
        // 1. Least fixed-point upward propagation for `is_inline_copy` / `is_copy`
        // (`<= 32` bytes, acyclic because cyclic structs never reach `true` from `false`!).
        let struct_ids: Vec<u128> = self.structs.keys().copied().collect();
        let brand_ids: Vec<u128> = self.brands.keys().copied().collect();
        let enum_ids: Vec<u128> = self.enums.keys().copied().collect();

        loop {
            let mut changed = false;
            for &gid in &struct_ids {
                let Some(s) = self.structs.get(&gid) else {
                    continue;
                };
                if s.is_inline_copy {
                    continue;
                }
                let mut total = Some(0usize);
                for f in &s.fields {
                    total = total.and_then(|acc| {
                        let fb = self.estimate_inline_scalar_bytes(&f.ty, 0)?;
                        acc.checked_add(fb)
                    });
                }
                if total.is_some_and(|bytes| bytes <= 32)
                    && let Some(sm) = self.structs.get_mut(&gid)
                {
                    sm.is_inline_copy = true;
                    changed = true;
                }
            }
            for &gid in &brand_ids {
                let Some(b) = self.brands.get(&gid) else {
                    continue;
                };
                if b.is_copy {
                    continue;
                }
                if self.is_copy_type(&b.inner_ty)
                    && let Some(bm) = self.brands.get_mut(&gid)
                {
                    bm.is_copy = true;
                    changed = true;
                }
            }
            for &gid in &enum_ids {
                let Some(e) = self.enums.get(&gid) else {
                    continue;
                };
                if e.is_copy {
                    continue;
                }
                let mut max_pay = Some(0usize);
                for v in &e.variants {
                    if v.boxed_arc {
                        max_pay = None;
                        break;
                    }
                    if let Some(ref p) = v.payload {
                        if let Some(pb) = self.estimate_inline_scalar_bytes(p, 0)
                        {
                            max_pay = max_pay.map(|cur| cur.max(pb));
                        } else {
                            max_pay = None;
                            break;
                        }
                    }
                }
                if max_pay.is_some_and(|bytes| bytes <= 28)
                    && let Some(em) = self.enums.get_mut(&gid)
                {
                    em.is_copy = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        // 2. Least fixed-point propagation for `has_ctb_list`.
        loop {
            let mut changed = false;
            for &gid in &struct_ids {
                let Some(s) = self.structs.get(&gid) else {
                    continue;
                };
                if s.has_ctb_list {
                    continue;
                }
                let has = s.fields.iter().any(|f| self.contains_ctb_list(&f.ty));
                if has && let Some(sm) = self.structs.get_mut(&gid) {
                    sm.has_ctb_list = true;
                    changed = true;
                }
            }
            for &gid in &brand_ids {
                let Some(b) = self.brands.get(&gid) else {
                    continue;
                };
                if b.has_ctb_list {
                    continue;
                }
                if self.contains_ctb_list(&b.inner_ty)
                    && let Some(bm) = self.brands.get_mut(&gid)
                {
                    bm.has_ctb_list = true;
                    changed = true;
                }
            }
            for &gid in &enum_ids {
                let Some(e) = self.enums.get(&gid) else {
                    continue;
                };
                if e.has_ctb_list {
                    continue;
                }
                let has = e.variants.iter().any(|v| {
                    v.payload
                        .as_ref()
                        .is_some_and(|p| self.contains_ctb_list(p))
                });
                if has && let Some(em) = self.enums.get_mut(&gid) {
                    em.has_ctb_list = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
}
