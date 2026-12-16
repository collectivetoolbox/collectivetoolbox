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

//! Direct per-node StageL 3 / StageR 3 Token-Dc -> idiomatic safe-Rust
//! substitute transpiler (`WASM_RESOURCE_ACCOUNTING_VERSION = 3`).
//!
//! Compiles System-graph routine, struct, brand, enum, top-level constant, and
//! `f1682`-lowered computable Dc document nodes directly into static overlaid
//! `std/<domain>` Cargo crates (`ctb-sub-std-{core,formats,renderer,runtime}`
//! and `ctb-wasm-substitutes`), linking per-node items across crates without
//! duplicating imported dependencies or lowering through 32-bit WASM linear
//! memory.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

pub mod ast;
pub mod decode;
pub mod emit;
pub mod typecheck;
pub mod types;

use std::collections::{BTreeMap, BTreeSet};

use sha2::{Digest, Sha256};

pub use ast::{
    CrateBucket, DecodedGraphItem, DecodedGraphModule, ExprNode, RType,
    RawType, SymRef, dc_gid_slug, is_zero_cost_scalar_carrier_namespace,
    sanitize_rust_ident_part,
};
pub use decode::{decode_graph_item_tokens, decode_graph_module_stream};
pub use emit::{
    EmittedCrateTree, EntrypointAbiKind, EntrypointShimSpec,
    GENERATED_RUST_HEADER, emit_crate_tree,
};
pub use typecheck::{
    TailSccGroup, TypedConst, TypedRoutine,
    compute_and_apply_buf_ref_optimizations, compute_crate_tail_sccs,
    typecheck_const, typecheck_routine,
};
pub use types::{
    GraphEnv, ModuleScope, RawGraphDeclInput, RawGraphDeclPayload, RustItemLoc,
};

/// Returns the deterministic SHA-256 fingerprint of the `graph_to_rust`
/// transpiler implementation sources so generated substitutes invalidate
/// automatically whenever the transpiler changes.
#[must_use]
pub fn graph_to_rust_fingerprint_sha256() -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-graph-to-rust-v3.2");
    hasher.update(include_bytes!("graph_to_rust.rs"));
    hasher.update(include_bytes!("graph_to_rust/ast.rs"));
    hasher.update(include_bytes!("graph_to_rust/decode.rs"));
    hasher.update(include_bytes!("graph_to_rust/types.rs"));
    hasher.update(include_bytes!("graph_to_rust/typecheck.rs"));
    hasher.update(include_bytes!("graph_to_rust/typecheck/check_expr.rs"));
    hasher.update(include_bytes!("graph_to_rust/typecheck/check_ops.rs"));
    hasher.update(include_bytes!("graph_to_rust/typecheck/liveness.rs"));
    hasher.update(include_bytes!("graph_to_rust/emit.rs"));
    hasher.update(include_bytes!("graph_to_rust/emit/expr.rs"));
    hasher.update(include_bytes!("graph_to_rust/emit/ops_and_match.rs"));
    hasher.update(include_bytes!(
        "../../wasm_substitute_rt/graph_rt.rs"
    ));
    hasher.finalize().into()
}

/// Typechecks every routine and top-level constant in `env` whose target crate
/// is in `active_crates` and emits per-crate `.generated.rs` trees.
///
/// # Errors
/// Returns an error if any item fails static typechecking or Rust emission.
pub fn compile_graph_env_crates(
    env: &GraphEnv,
    entry_shims: &[EntrypointShimSpec],
    umbrella_extra_top_mods: &[(&str, &str)],
) -> Result<BTreeMap<CrateBucket, EmittedCrateTree>> {
    let mut typed_consts = BTreeMap::new();
    for (&cgid, cdef) in &env.consts {
        let tc = typecheck_const(env, cgid).with_context(|| {
            format!(
                "Failed typechecking const '{}' (mod {:?}, {})",
                cdef.name,
                cdef.loc.mod_path,
                dc_gid_slug(cgid)
            )
        })?;
        typed_consts.insert(cgid, tc);
    }

    let mut typed_routines = BTreeMap::new();
    for (&rgid, rdef) in &env.routines {
        let tr = typecheck_routine(env, rgid).with_context(|| {
            format!(
                "Failed typechecking routine '{}' (mod {:?}, {})",
                rdef.name,
                rdef.loc.mod_path,
                dc_gid_slug(rgid)
            )
        })?;
        typed_routines.insert(rgid, tr);
    }

    let mut per_crate_sccs = BTreeMap::new();
    let mut all_scc_members = BTreeSet::new();
    for bucket in CrateBucket::ALL {
        let (sccs, member_map) =
            compute_crate_tail_sccs(env, bucket, &typed_routines);
        for &m in member_map.keys() {
            all_scc_members.insert(m);
        }
        per_crate_sccs.insert(bucket, (sccs, member_map));
    }
    let buf_ref_param_map = compute_and_apply_buf_ref_optimizations(
        env,
        &mut typed_routines,
        &all_scc_members,
    )?;

    let mut out = BTreeMap::new();
    for bucket in CrateBucket::ALL {
        let (sccs, member_map) = per_crate_sccs
            .remove(&bucket)
            .context("Missing precomputed SCCs for CrateBucket")?;
        let std_core_extras: &[(&str, &str)] =
            &[("stage0_wasm", "stage0_wasm.generated.rs")];
        let extras: &[(&str, &str)] = match bucket {
            CrateBucket::StdCore => std_core_extras,
            CrateBucket::Umbrella => umbrella_extra_top_mods,
            _ => &[],
        };
        let tree = emit::emit_crate_tree_with_buf_refs(
            env,
            bucket,
            &typed_consts,
            &typed_routines,
            &buf_ref_param_map,
            &sccs,
            &member_map,
            entry_shims,
            extras,
            bucket == CrateBucket::Umbrella,
        )?;
        out.insert(bucket, tree);
    }
    Ok(out)
}

/// Prunes declarations assigned to `crate_bucket` in `env` down to the exact
/// transitive type, constant, and routine closure reachable from `entry_shims`.
///
/// Used when compiling historical pin delta subtrees (`CrateBucket::Umbrella`)
/// so changed declarations in unrelated modules are never emitted into the binary.
///
/// # Errors
/// Returns an error if any reachable routine or constant fails static typechecking.
#[allow(
    clippy::too_many_lines,
    reason = "Cohesive transitive reachability worklist over RType, TypedConst, and TypedRoutine"
)]
pub fn prune_unreachable_in_crate(
    env: &mut GraphEnv,
    crate_bucket: CrateBucket,
    entry_shims: &[EntrypointShimSpec],
) -> Result<()> {
    struct ReachVisitor<'a> {
        env: &'a GraphEnv,
        crate_bucket: CrateBucket,
        vis_structs: BTreeSet<u128>,
        vis_brands: BTreeSet<u128>,
        vis_enums: BTreeSet<u128>,
        vis_consts: BTreeSet<u128>,
        vis_routines: BTreeSet<u128>,
        const_queue: Vec<u128>,
        routine_queue: Vec<u128>,
    }

    impl ReachVisitor<'_> {
        fn mark_routine(&mut self, gid: u128) {
            if self.vis_routines.insert(gid) {
                self.routine_queue.push(gid);
            }
        }

        fn mark_const(&mut self, gid: u128) {
            if self.vis_consts.insert(gid) {
                self.const_queue.push(gid);
            }
        }

        fn mark_struct(&mut self, gid: u128) {
            if self.vis_structs.insert(gid)
                && let Some(sdef) = self.env.structs.get(&gid)
            {
                for f in &sdef.fields {
                    self.visit_rtype(&f.ty);
                }
            }
        }

        fn mark_brand(&mut self, gid: u128) {
            if self.vis_brands.insert(gid)
                && let Some(bdef) = self.env.brands.get(&gid)
            {
                self.visit_rtype(&bdef.inner_ty);
            }
        }

        fn mark_enum(&mut self, gid: u128) {
            if self.vis_enums.insert(gid)
                && let Some(edef) = self.env.enums.get(&gid)
            {
                for v in &edef.variants {
                    if let Some(pty) = &v.payload {
                        self.visit_rtype(pty);
                    }
                }
            }
        }

        fn visit_rtype(&mut self, ty: &RType) {
            match ty {
                RType::List(inner)
                | RType::Buf(inner)
                | RType::Option(inner)
                | RType::Result(inner) => self.visit_rtype(inner),
                RType::Tuple(elems) => {
                    for e in elems {
                        self.visit_rtype(e);
                    }
                }
                RType::PosStruct(gid) | RType::NamedStruct(gid) => {
                    self.mark_struct(*gid);
                }
                RType::Brand(gid) => self.mark_brand(*gid),
                RType::Enum(gid) => self.mark_enum(*gid),
                _ => {}
            }
        }

        fn visit_texpr(&mut self, expr: &typecheck::TExpr) {
            use typecheck::{TExprKind, TMatchDomain};
            self.visit_rtype(&expr.ty);
            match &expr.kind {
                TExprKind::Int(ast::IntLitValue::BigInt { .. }) => {
                    if let Some(bgid) = self.env.std_targets.bigint_struct_gid {
                        self.mark_struct(bgid);
                    }
                }
                TExprKind::List { elem_ty, elems } => {
                    self.visit_rtype(elem_ty);
                    for e in elems {
                        self.visit_texpr(e);
                    }
                }
                TExprKind::TupleNew(xs)
                | TExprKind::Block(xs)
                | TExprKind::SelfTailCall(xs) => {
                    for x in xs {
                        self.visit_texpr(x);
                    }
                }
                TExprKind::StructNew { struct_gid, fields } => {
                    self.mark_struct(*struct_gid);
                    for f in fields {
                        self.visit_texpr(f);
                    }
                }
                TExprKind::StructField {
                    struct_gid, base, ..
                } => {
                    self.mark_struct(*struct_gid);
                    self.visit_texpr(base);
                }
                TExprKind::StructWith {
                    struct_gid,
                    base,
                    value,
                    ..
                } => {
                    self.mark_struct(*struct_gid);
                    self.visit_texpr(base);
                    self.visit_texpr(value);
                }
                TExprKind::TupleWith {
                    elem_tys,
                    base,
                    value,
                    ..
                } => {
                    for t in elem_tys {
                        self.visit_rtype(t);
                    }
                    self.visit_texpr(base);
                    self.visit_texpr(value);
                }
                TExprKind::BufNew { elem_ty, cap } => {
                    self.visit_rtype(elem_ty);
                    self.visit_texpr(cap);
                }
                TExprKind::TopConstRef(cgid) => self.mark_const(*cgid),
                TExprKind::TopCall {
                    callee_gid, args, ..
                } => {
                    self.mark_routine(*callee_gid);
                    for a in args {
                        self.visit_texpr(a);
                    }
                }
                TExprKind::NestedCall { args, .. } => {
                    for a in args {
                        self.visit_texpr(a);
                    }
                }
                TExprKind::EnumVariant {
                    enum_gid, payload, ..
                } => {
                    self.mark_enum(*enum_gid);
                    if let Some(p) = payload {
                        self.visit_texpr(p);
                    }
                }
                TExprKind::WrapBrand { brand_gid, inner } => {
                    self.mark_brand(*brand_gid);
                    self.visit_texpr(inner);
                }
                TExprKind::Match {
                    domain,
                    scrutinee,
                    arms,
                    fallback,
                    ..
                } => {
                    match domain {
                        TMatchDomain::Option(t) | TMatchDomain::Result(t) => {
                            self.visit_rtype(t);
                        }
                        TMatchDomain::Enum(egid) => self.mark_enum(*egid),
                        TMatchDomain::Error => {}
                    }
                    self.visit_texpr(scrutinee);
                    for arm in arms {
                        self.visit_texpr(&arm.body);
                    }
                    if let Some(fb) = fallback {
                        self.visit_texpr(fb);
                    }
                }
                TExprKind::If {
                    cond: a,
                    then_br: b,
                    else_br: c,
                } => {
                    self.visit_texpr(a);
                    self.visit_texpr(b);
                    self.visit_texpr(c);
                }
                TExprKind::Ternary {
                    a_ty, a, b, c, ..
                } => {
                    self.visit_rtype(a_ty);
                    self.visit_texpr(a);
                    self.visit_texpr(b);
                    self.visit_texpr(c);
                }
                TExprKind::Binary {
                    left_ty,
                    right_ty,
                    left,
                    right,
                    ..
                } => {
                    self.visit_rtype(left_ty);
                    self.visit_rtype(right_ty);
                    self.visit_texpr(left);
                    self.visit_texpr(right);
                }
                TExprKind::Unary { arg_ty, arg, .. } => {
                    self.visit_rtype(arg_ty);
                    self.visit_texpr(arg);
                }
                TExprKind::CheckedConv {
                    src_ty,
                    dst_ty,
                    expr: e,
                }
                | TExprKind::Bitcast {
                    src_ty,
                    dst_ty,
                    expr: e,
                }
                | TExprKind::TotalConv {
                    src_ty,
                    dst_ty,
                    expr: e,
                    ..
                } => {
                    self.visit_rtype(src_ty);
                    self.visit_rtype(dst_ty);
                    self.visit_texpr(e);
                }
                TExprKind::Carrier128New { lo: a, hi: b, .. }
                | TExprKind::Carrier128With {
                    base: a, value: b, ..
                }
                | TExprKind::While { cond: a, body: b }
                | TExprKind::ForEach {
                    list: a, body: b, ..
                } => {
                    self.visit_texpr(a);
                    self.visit_texpr(b);
                }
                TExprKind::TupleField { base: e, .. }
                | TExprKind::Carrier128Field { base: e, .. }
                | TExprKind::Let { init: Some(e), .. }
                | TExprKind::Const { value: e, .. }
                | TExprKind::Set { value: e, .. }
                | TExprKind::Return(Some(e))
                | TExprKind::OptionSome(e)
                | TExprKind::ResultOk(e)
                | TExprKind::ResultErr(e)
                | TExprKind::UnwrapBrand(e)
                | TExprKind::Propagate { inner: e, .. }
                | TExprKind::BridgeS1Option(e)
                | TExprKind::BridgeS1Result(e) => self.visit_texpr(e),
                _ => {}
            }
        }
    }

    let mut vis = ReachVisitor {
        env,
        crate_bucket,
        vis_structs: BTreeSet::new(),
        vis_brands: BTreeSet::new(),
        vis_enums: BTreeSet::new(),
        vis_consts: BTreeSet::new(),
        vis_routines: BTreeSet::new(),
        const_queue: Vec::new(),
        routine_queue: Vec::new(),
    };

    for shim in entry_shims {
        if shim.loc.crate_bucket != crate_bucket {
            continue;
        }
        match shim.abi {
            EntrypointAbiKind::DirectStepRoutine { step_routine_gid } => {
                vis.mark_routine(step_routine_gid);
            }
            EntrypointAbiKind::BytesRoutine { routine_gid } => {
                vis.mark_routine(routine_gid);
            }
            EntrypointAbiKind::DcsRoutine { routine_gid } => {
                vis.mark_routine(routine_gid);
                if let Some(dec) = env.std_targets.dcs_decode_dctf {
                    vis.mark_routine(dec);
                }
                if let Some(enc) = env.std_targets.dcs_encode_dctf {
                    vis.mark_routine(enc);
                }
            }
        }
    }

    while !vis.routine_queue.is_empty() || !vis.const_queue.is_empty() {
        while let Some(rgid) = vis.routine_queue.pop() {
            let Some(rdef) = vis.env.routines.get(&rgid) else {
                continue;
            };
            vis.visit_rtype(&rdef.ret_ty);
            for (_, pty) in &rdef.params {
                vis.visit_rtype(pty);
            }
            if rdef.loc.crate_bucket != vis.crate_bucket {
                continue;
            }
            let tr = typecheck_routine(vis.env, rgid)?;
            for loc in &tr.locals {
                vis.visit_rtype(&loc.ty);
            }
            for nr in &tr.nested_routines {
                vis.visit_rtype(&nr.ret_ty);
                for loc in &nr.locals {
                    vis.visit_rtype(&loc.ty);
                }
                vis.visit_texpr(&nr.body);
            }
            vis.visit_texpr(&tr.body);
        }
        while let Some(cgid) = vis.const_queue.pop() {
            let Some(cdef) = vis.env.consts.get(&cgid) else {
                continue;
            };
            vis.visit_rtype(&cdef.ty);
            if cdef.loc.crate_bucket != vis.crate_bucket {
                continue;
            }
            let tc = typecheck_const(vis.env, cgid)?;
            for loc in &tc.locals {
                vis.visit_rtype(&loc.ty);
            }
            vis.visit_texpr(&tc.value);
        }
    }

    let keep_structs = vis.vis_structs;
    let keep_brands = vis.vis_brands;
    let keep_enums = vis.vis_enums;
    let keep_consts = vis.vis_consts;
    let keep_routines = vis.vis_routines;

    env.structs
        .retain(|g, s| s.loc.crate_bucket != crate_bucket || keep_structs.contains(g));
    env.brands
        .retain(|g, b| b.loc.crate_bucket != crate_bucket || keep_brands.contains(g));
    env.enums
        .retain(|g, e| e.loc.crate_bucket != crate_bucket || keep_enums.contains(g));
    env.consts
        .retain(|g, c| c.loc.crate_bucket != crate_bucket || keep_consts.contains(g));
    env.routines
        .retain(|g, r| r.loc.crate_bucket != crate_bucket || keep_routines.contains(g));
    Ok(())
}

/// Typechecks and emits only the items in `env` belonging to `crate_bucket`
/// (skipping items assigned to other crates, e.g. `HEAD`-reused stdlib items
/// when compiling a historical pin delta module into `CrateBucket::Umbrella`).
///
/// # Errors
/// Returns an error if any item in `crate_bucket` fails static typechecking or emission.
pub fn compile_graph_env_single_crate(
    env: &GraphEnv,
    crate_bucket: CrateBucket,
    entry_shims: &[EntrypointShimSpec],
    extra_top_mods: &[(&str, &str)],
    reexport_subcrate_std: bool,
) -> Result<EmittedCrateTree> {
    let mut typed_consts = BTreeMap::new();
    for (&cgid, cdef) in &env.consts {
        if cdef.loc.crate_bucket == crate_bucket {
            let tc = typecheck_const(env, cgid).with_context(|| {
                format!(
                    "Failed typechecking const '{}' (mod {:?}, {})",
                    cdef.name,
                    cdef.loc.mod_path,
                    dc_gid_slug(cgid)
                )
            })?;
            typed_consts.insert(cgid, tc);
        }
    }

    let mut typed_routines = BTreeMap::new();
    for (&rgid, rdef) in &env.routines {
        if rdef.loc.crate_bucket == crate_bucket {
            let tr = typecheck_routine(env, rgid).with_context(|| {
                format!(
                    "Failed typechecking routine '{}' (mod {:?}, {})",
                    rdef.name,
                    rdef.loc.mod_path,
                    dc_gid_slug(rgid)
                )
            })?;
            typed_routines.insert(rgid, tr);
        }
    }

    let (sccs, member_map) =
        compute_crate_tail_sccs(env, crate_bucket, &typed_routines);
    let scc_members: BTreeSet<u128> = member_map.keys().copied().collect();
    let buf_ref_param_map = compute_and_apply_buf_ref_optimizations(
        env,
        &mut typed_routines,
        &scc_members,
    )?;
    emit::emit_crate_tree_with_buf_refs(
        env,
        crate_bucket,
        &typed_consts,
        &typed_routines,
        &buf_ref_param_map,
        &sccs,
        &member_map,
        entry_shims,
        extra_top_mods,
        reexport_subcrate_std,
    )
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    reason = "Standard repository unit test allowances"
)]
mod tests {
    use super::*;
    use ctb_formats_dcdata::stagel3::dc_tokens::{
        sl3_to_dc_tokens, sr3_to_dc_tokens,
    };
    use ctb_formats_dcdata::syntax::default_syntax_resolver;

    #[crate::ctb_test]
    fn test_decode_and_compile_stagel_and_stager_modules_to_idiomatic_rust() {
        let resolver = default_syntax_resolver();
        let sl_toks = sl3_to_dc_tokens(
            "\
ns std/demo_s1.
pub struct pair: u32 u32.
pub v/u32/sumTo u32/n
    if eq /n u32:0 } return u32:0.
    let u32/acc u32:0.
    let u32/i u32:1.
    while le /i /n
        set /acc wrapAdd /acc /i.
        set /i wrapAdd /i u32:1.
    /acc.
",
        )
        .expect("sl3_to_dc_tokens");
        let sr_toks = sr3_to_dc_tokens(
            "\
ns std/formats/demo_sr.
use std/demo_s1: pair sumTo }.
pub enum outcome: u32/val :empty.
pub v/outcome/run u32/x
    if eq /x u32:0 } return outcome:empty.
    outcome:val sumTo /x.
",
        )
        .expect("sr3_to_dc_tokens");

        let DecodedGraphItem::Module(m1) =
            decode_graph_item_tokens(&sl_toks, resolver.as_ref(), None)
                .expect("decode sl3")
        else {
            panic!("expected module");
        };
        let DecodedGraphItem::Module(m2) =
            decode_graph_item_tokens(&sr_toks, resolver.as_ref(), None)
                .expect("decode sr3")
        else {
            panic!("expected module");
        };

        let mut decls = Vec::new();
        let mut scopes = Vec::new();
        let mut next_gid = 9_000_000_001u128;
        for m in [m1, m2] {
            let sid = scopes.len();
            let mut scope = ModuleScope {
                namespace: m.namespace.clone(),
                uses: m.uses.clone(),
                ..ModuleScope::default()
            };
            let tcrate = CrateBucket::for_head_namespace(m.namespace.as_deref());
            let tmod = m.namespace.clone().unwrap_or_default();
            for s in m.structs {
                let gid = next_gid;
                next_gid += 1;
                scope.local_types.insert(s.name.clone(), gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: gid,
                    namespace: m.namespace.clone(),
                    target_crate: tcrate,
                    target_mod_path: tmod.clone(),
                    module_scope_id: Some(sid),
                    payload: RawGraphDeclPayload::Struct(s),
                });
            }
            for e in m.enums {
                let gid = next_gid;
                next_gid += 1;
                scope.local_types.insert(e.name.clone(), gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: gid,
                    namespace: m.namespace.clone(),
                    target_crate: tcrate,
                    target_mod_path: tmod.clone(),
                    module_scope_id: Some(sid),
                    payload: RawGraphDeclPayload::Enum(e),
                });
            }
            for r in m.routines {
                let gid = next_gid;
                next_gid += 1;
                scope
                    .local_routines
                    .entry(r.name.clone())
                    .or_default()
                    .push(gid);
                decls.push(RawGraphDeclInput {
                    gid,
                    value_node_id: gid,
                    namespace: m.namespace.clone(),
                    target_crate: tcrate,
                    target_mod_path: tmod.clone(),
                    module_scope_id: Some(sid),
                    payload: RawGraphDeclPayload::Routine(r),
                });
            }
            scopes.push(scope);
        }

        let env = GraphEnv::build(decls, scopes).expect("GraphEnv::build");
        let trees =
            compile_graph_env_crates(&env, &[], &[]).expect("compile crates");
        let core_file = trees
            .get(&CrateBucket::StdCore)
            .and_then(|t| t.files.get("std/demo_s1.generated.rs"))
            .expect("std/demo_s1.generated.rs");
        assert!(core_file.contains("pub struct S_pair_"));
        assert!(core_file.contains("ctx.deduct_1()?;"));
        let fmt_file = trees
            .get(&CrateBucket::StdFormats)
            .and_then(|t| t.files.get("std/formats/demo_sr.generated.rs"))
            .expect("std/formats/demo_sr.generated.rs");
        assert!(fmt_file.contains("pub enum E_outcome_"));
        assert!(fmt_file.contains("ctb_sub_std_core::std::demo_s1::r_sumTo_"));
    }
}
