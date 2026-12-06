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

//! StageL 3 type canonicalization, `buf/T` placement verification, unguarded
//! value-size cycle detection, and structural equality support.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::StructDef;
use super::super::ast::{
    Span, StageLType, StructTypeRef, format_dc_shorthand,
};
use super::workspace::is_stagel_internal_name;
use crate::{DcChar, DcShorthand};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Policy controlling where `buf/T` is permitted when checking StageL 3 type
/// shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BufPolicy {
    /// Private local/routine/struct context: `buf/T` allowed directly, inside
    /// tuples, and inside private positional structs, while prohibited inside
    /// `l/...` and `buf/buf/...`.
    LocalAllowed,
    /// Public StageL 3 API or module `const` position: `buf/T` is disallowed
    /// anywhere.
    Disallowed,
}

/// Full symbol-resolution environment used to canonicalize syntactic StageL 3
/// types.
#[derive(Clone, Copy)]
pub(super) struct TypeEnv<'a> {
    pub(super) forbid_stagel_internal: bool,
    pub(super) local_structs: &'a HashMap<String, (Option<String>, String)>,
    pub(super) dc_structs: &'a HashMap<DcChar, (Option<String>, String)>,
    pub(super) struct_defs: &'a BTreeMap<(Option<String>, String), StructDef>,
    pub(super) top_dc_names: &'a HashMap<DcChar, String>,
}

fn canonicalize_struct_ident(
    name: &str,
    env: &TypeEnv<'_>,
    span: Span,
) -> Result<StageLType> {
    if env.forbid_stagel_internal && is_stagel_internal_name(name) {
        bail!(
            "StageL-internal type '{name}' cannot be referenced outside Stage 1 at {span}"
        );
    }
    if let Some((ns, orig)) = env.local_structs.get(name) {
        if env.forbid_stagel_internal && is_stagel_internal_name(orig) {
            bail!(
                "StageL-internal struct '{orig}' cannot be referenced outside Stage 1 at {span}"
            );
        }
        return Ok(StageLType::Struct(StructTypeRef::Canonical {
            namespace: ns.clone(),
            name: orig.clone(),
        }));
    }
    bail!("Unknown StageL struct type '{name}' at {span}")
}

fn canonicalize_struct_dc(
    dc: DcChar,
    env: &TypeEnv<'_>,
    span: Span,
) -> Result<StageLType> {
    let sh = format_dc_shorthand(dc);
    if env.forbid_stagel_internal
        && let Some(orig) = env.top_dc_names.get(&dc)
        && is_stagel_internal_name(orig)
    {
        bail!(
            "StageL-internal struct '{orig}' ('dc/{sh}') cannot be referenced outside Stage 1 at {span}"
        );
    }
    if let Some((ns, orig)) = env.dc_structs.get(&dc) {
        if env.forbid_stagel_internal && is_stagel_internal_name(orig) {
            bail!(
                "StageL-internal struct '{orig}' ('dc/{sh}') cannot be referenced outside Stage 1 at {span}"
            );
        }
        return Ok(StageLType::Struct(StructTypeRef::Canonical {
            namespace: ns.clone(),
            name: orig.clone(),
        }));
    }
    bail!("Unknown StageL struct Dc reference 'dc/{sh}' at {span}")
}

/// Canonicalizes syntactic struct references inside `ty`.
pub(super) fn canonicalize_type(
    ty: &StageLType,
    env: &TypeEnv<'_>,
    span: Span,
) -> Result<StageLType> {
    match ty {
        StageLType::B
        | StageLType::U8
        | StageLType::I32
        | StageLType::U32
        | StageLType::I64
        | StageLType::U64
        | StageLType::Void
        | StageLType::Never => Ok(ty.clone()),
        StageLType::List(inner) => Ok(StageLType::List(Box::new(
            canonicalize_type(inner, env, span)?,
        ))),
        StageLType::Buf(inner) => Ok(StageLType::Buf(Box::new(
            canonicalize_type(inner, env, span)?,
        ))),
        StageLType::Tuple(elems) => {
            let mut out = Vec::with_capacity(elems.len());
            for el in elems {
                out.push(canonicalize_type(el, env, span)?);
            }
            Ok(StageLType::Tuple(out))
        }
        StageLType::Struct(StructTypeRef::Ident(name)) => {
            canonicalize_struct_ident(name, env, span)
        }
        StageLType::Struct(StructTypeRef::Dc(dc)) => {
            canonicalize_struct_dc(*dc, env, span)
        }
        StageLType::Struct(StructTypeRef::Canonical { namespace, name }) => {
            let key = (namespace.clone(), name.clone());
            ensure!(
                env.struct_defs.contains_key(&key),
                "Unresolved canonical struct '{name}' at {span}"
            );
            Ok(ty.clone())
        }
    }
}

/// Returns `true` if canonical type `ty` is `buf/T` or transitively holds one
/// inside tuples, lists, or positional struct fields.
pub(super) fn type_contains_buf_with_defs(
    ty: &StageLType,
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
) -> bool {
    fn visit(
        ty: &StageLType,
        struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
        visited: &mut HashSet<(Option<String>, String)>,
    ) -> bool {
        match ty {
            StageLType::Buf(_) => true,
            StageLType::List(inner) => visit(inner, struct_defs, visited),
            StageLType::Tuple(elems) => {
                elems.iter().any(|e| visit(e, struct_defs, visited))
            }
            StageLType::Struct(StructTypeRef::Canonical {
                namespace,
                name,
            }) => {
                let key = (namespace.clone(), name.clone());
                if !visited.insert(key.clone()) {
                    return false;
                }
                let has_buf = struct_defs.get(&key).is_some_and(|sdef| {
                    sdef.fields.iter().any(|f| visit(f, struct_defs, visited))
                });
                visited.remove(&key);
                has_buf
            }
            _ => false,
        }
    }
    let mut visited = HashSet::new();
    visit(ty, struct_defs, &mut visited)
}

/// Returns `true` if `ty` may appear inside `l/T` or `buf/T` without violating
/// element-shape or buffer-transitivity rules.
pub(super) fn type_can_be_element_with_defs(
    ty: &StageLType,
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
) -> bool {
    ty.can_be_element() && !type_contains_buf_with_defs(ty, struct_defs)
}

/// Validates whether a canonicalized StageL 3 type `ty` is well-formed under
/// `buf_policy`.
pub(super) fn check_type_well_formed(
    ty: &StageLType,
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
    buf_policy: BufPolicy,
    span: Span,
) -> Result<()> {
    match ty {
        StageLType::B
        | StageLType::U8
        | StageLType::I32
        | StageLType::U32
        | StageLType::I64
        | StageLType::U64
        | StageLType::Void
        | StageLType::Never => Ok(()),
        StageLType::List(inner) => {
            ensure!(
                type_can_be_element_with_defs(inner, struct_defs),
                "Invalid list element type '{}' in 'l/{}' at {span}",
                inner.display_name(),
                inner.display_name()
            );
            let inner_policy = if buf_policy == BufPolicy::LocalAllowed {
                BufPolicy::LocalAllowed
            } else {
                BufPolicy::Disallowed
            };
            check_type_well_formed(inner, struct_defs, inner_policy, span)
        }
        StageLType::Buf(inner) => {
            ensure!(
                buf_policy == BufPolicy::LocalAllowed,
                "Local buffer type 'buf/{}' is disallowed in public constants/signatures at {span}",
                inner.display_name()
            );
            ensure!(
                type_can_be_element_with_defs(inner, struct_defs),
                "Invalid buffer element type '{}' in 'buf/{}' at {span}",
                inner.display_name(),
                inner.display_name()
            );
            check_type_well_formed(
                inner,
                struct_defs,
                BufPolicy::LocalAllowed,
                span,
            )
        }
        StageLType::Tuple(elems) => {
            let slot_policy = if buf_policy == BufPolicy::Disallowed {
                BufPolicy::Disallowed
            } else {
                BufPolicy::LocalAllowed
            };
            for el in elems {
                ensure!(
                    *el != StageLType::Void && *el != StageLType::Never,
                    "Invalid tuple slot type '{}' in '{}' at {span}",
                    el.display_name(),
                    ty.display_name()
                );
                check_type_well_formed(el, struct_defs, slot_policy, span)?;
            }
            Ok(())
        }
        StageLType::Struct(StructTypeRef::Canonical { namespace, name }) => {
            let key = (namespace.clone(), name.clone());
            ensure!(
                struct_defs.contains_key(&key),
                "Unknown struct type '{name}' at {span}"
            );
            if buf_policy == BufPolicy::Disallowed {
                ensure!(
                    !type_contains_buf_with_defs(ty, struct_defs),
                    "Struct '{name}' containing local buffer 'buf/T' is disallowed in this position at {span}"
                );
            }
            Ok(())
        }
        StageLType::Struct(_) => {
            bail!(
                "Uncanonicalized struct type '{}' at {span}",
                ty.display_name()
            )
        }
    }
}

/// Rejects unguarded (infinite-size) recursive value-type cycles across
/// positional `struct_defs`.
pub(super) fn check_unguarded_type_cycles(
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
) -> Result<()> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mark {
        Visiting,
        Visited,
    }

    fn collect_direct_edges(
        ty: &StageLType,
        out: &mut Vec<(Option<String>, String)>,
    ) {
        match ty {
            StageLType::Struct(StructTypeRef::Canonical {
                namespace,
                name,
            }) => {
                out.push((namespace.clone(), name.clone()));
            }
            StageLType::Tuple(elems) => {
                for el in elems {
                    collect_direct_edges(el, out);
                }
            }
            // `List(T)` and `Buf(T)` are heap-indirected sequence headers and break value-size cycles.
            _ => {}
        }
    }

    fn dfs(
        key: &(Option<String>, String),
        struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
        marks: &mut HashMap<(Option<String>, String), Mark>,
        stack: &mut Vec<String>,
    ) -> Result<()> {
        if let Some(&m) = marks.get(key) {
            match m {
                Mark::Visited => return Ok(()),
                Mark::Visiting => {
                    stack.push(key.1.clone());
                    let sp = struct_defs
                        .get(key)
                        .map(|d| d.span)
                        // Reason for fallback: Default 1:1 span only if definition table is missing.
                        .unwrap_or(Span { line: 1, col: 1 });
                    bail!(
                        "Infinite-size unguarded recursive type cycle '{}' at {sp} (wrap recursive references in 'l/...')",
                        stack.join(" -> ")
                    );
                }
            }
        }
        marks.insert(key.clone(), Mark::Visiting);
        stack.push(key.1.clone());
        let mut edges = Vec::new();
        if let Some(sdef) = struct_defs.get(key) {
            for f in &sdef.fields {
                collect_direct_edges(f, &mut edges);
            }
        }
        for target in edges {
            dfs(&target, struct_defs, marks, stack)?;
        }
        let _ = stack.pop();
        marks.insert(key.clone(), Mark::Visited);
        Ok(())
    }

    let mut marks = HashMap::new();
    let mut stack = Vec::new();
    for key in struct_defs.keys() {
        if !marks.contains_key(key) {
            dfs(key, struct_defs, &mut marks, &mut stack)?;
        }
    }
    Ok(())
}

/// Validates that `pub dc/<shorthand>` uses only Short or Format Dc IDs.
pub(super) fn check_pub_dc_shorthand(dc: DcChar, span: Span) -> Result<()> {
    let sh = DcShorthand::from_global_id(dc.to_u128());
    match sh {
        DcShorthand::Short(_) | DcShorthand::Format(_) => Ok(()),
        other => bail!(
            "'pub dc/{other}' at {span} must reference a Core Short Dc or Format Dc (use `: @dc {other}` comment for System-block IDs)"
        ),
    }
}

/// Returns `true` when `actual` satisfies `expected` (exact match or `never`).
pub(super) fn types_compatible(
    actual: &StageLType,
    expected: &StageLType,
) -> bool {
    actual == expected || *actual == StageLType::Never
}

/// Returns `true` if `ty` supports structural `eq` / `ne` in StageL 3.
pub(super) fn type_supports_eq(
    ty: &StageLType,
    struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
) -> bool {
    fn visit(
        ty: &StageLType,
        struct_defs: &BTreeMap<(Option<String>, String), StructDef>,
        visiting: &mut HashSet<(Option<String>, String)>,
    ) -> bool {
        match ty {
            StageLType::B
            | StageLType::U8
            | StageLType::I32
            | StageLType::U32
            | StageLType::I64
            | StageLType::U64 => true,
            StageLType::Void | StageLType::Never | StageLType::Buf(_) => false,
            StageLType::List(inner) => visit(inner, struct_defs, visiting),
            StageLType::Tuple(elems) => {
                elems.iter().all(|e| visit(e, struct_defs, visiting))
            }
            StageLType::Struct(StructTypeRef::Canonical {
                namespace,
                name,
            }) => {
                let key = (namespace.clone(), name.clone());
                if !visiting.insert(key.clone()) {
                    return true;
                }
                let ok = struct_defs.get(&key).is_some_and(|sdef| {
                    sdef.fields
                        .iter()
                        .all(|fty| visit(fty, struct_defs, visiting))
                });
                visiting.remove(&key);
                ok
            }
            StageLType::Struct(_) => false,
        }
    }
    let mut visiting = HashSet::new();
    visit(ty, struct_defs, &mut visiting)
}

/// Unifies two operand types satisfying `pred` with `never` bottom propagation.
pub(super) fn unify_matching_pair<F>(
    op_name: &str,
    lty: &StageLType,
    rty: &StageLType,
    pred: F,
    expected_desc: &str,
    span: Span,
) -> Result<StageLType>
where
    F: Fn(&StageLType) -> bool,
{
    match (lty == &StageLType::Never, rty == &StageLType::Never) {
        (true, true) => Ok(StageLType::Never),
        (true, false) => {
            ensure!(
                pred(rty),
                "'{op_name}' requires {expected_desc} operands, found '{rty}' at {span}"
            );
            Ok(rty.clone())
        }
        (false, true) => {
            ensure!(
                pred(lty),
                "'{op_name}' requires {expected_desc} operands, found '{lty}' at {span}"
            );
            Ok(lty.clone())
        }
        (false, false) => {
            ensure!(
                lty == rty && pred(lty),
                "'{op_name}' requires matching {expected_desc} types at {span}, found '{lty}' and '{rty}'"
            );
            Ok(lty.clone())
        }
    }
}
