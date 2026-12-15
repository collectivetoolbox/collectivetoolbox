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

use std::collections::BTreeMap;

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
    TailSccGroup, TypedConst, TypedRoutine, compute_crate_tail_sccs,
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
    hasher.update(b"ctb-graph-to-rust-v3.0");
    hasher.update(include_bytes!("graph_to_rust.rs"));
    hasher.update(include_bytes!("graph_to_rust/ast.rs"));
    hasher.update(include_bytes!("graph_to_rust/decode.rs"));
    hasher.update(include_bytes!("graph_to_rust/types.rs"));
    hasher.update(include_bytes!("graph_to_rust/typecheck.rs"));
    hasher.update(include_bytes!("graph_to_rust/emit.rs"));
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

    let mut out = BTreeMap::new();
    for bucket in CrateBucket::ALL {
        let (sccs, member_map) =
            compute_crate_tail_sccs(env, bucket, &typed_routines);
        let std_core_extras: &[(&str, &str)] =
            &[("stage0_wasm", "stage0_wasm.generated.rs")];
        let extras: &[(&str, &str)] = match bucket {
            CrateBucket::StdCore => std_core_extras,
            CrateBucket::Umbrella => umbrella_extra_top_mods,
            _ => &[],
        };
        let tree = emit_crate_tree(
            env,
            bucket,
            &typed_consts,
            &typed_routines,
            &sccs,
            &member_map,
            entry_shims,
            extras,
        )?;
        out.insert(bucket, tree);
    }
    Ok(out)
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
    emit::emit_crate_tree_with_options(
        env,
        crate_bucket,
        &typed_consts,
        &typed_routines,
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
