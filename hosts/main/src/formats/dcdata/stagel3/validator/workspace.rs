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

//! Multi-module StageL 3 workspace loading, PSR-4 path enforcement, topological
//! DAG sorting, and `use`-arity pre-scanning.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::imports_and_decls::validate_module_with_registry_and_dc_imports_and_options;
use super::super::ast::{
    Module, TopDecl, format_dc_shorthand, parse_dc_shorthand,
};
use super::super::parser::{
    parse_module_with_imports, scan_module_header_paths,
};
use super::{
    ImportedSymbol, ModuleInput, NamespaceExports, ValidatedWorkspace,
};
use crate::DcChar;
use std::collections::HashMap;

fn is_sr3_source_path(source_path: Option<&str>) -> bool {
    source_path.is_some_and(|p| {
        let norm = p.replace('\\', "/");
        norm.ends_with(".sr3") || norm.ends_with(".sri3")
    })
}

fn ensure_not_em3_source_path(source_path: Option<&str>) -> Result<()> {
    if let Some(p) = source_path
        && p.replace('\\', "/").ends_with(".em3")
    {
        bail!(
            "Direct .em3 source validation/compilation ('{p}') is prohibited: .em3 files must first be tokenized into high-level EM3 Document Characters with lossless Dc -> .em3 round-trip verification"
        );
    }
    Ok(())
}

/// Validates a collection of StageL 3 (`.sl3`) source files (resolving PSR-4
/// `ns` paths and acyclic `use` DAG imports).
///
/// If any input path ends with `.sr3` or `.sri3`, delegates to the transpiled
/// `std/formats/stager` validator and lowers to a StageL 3
/// [`ValidatedWorkspace`].
pub fn parse_and_validate_workspace(
    inputs: &[ModuleInput<'_>],
) -> Result<ValidatedWorkspace> {
    for inp in inputs {
        ensure_not_em3_source_path(inp.source_path)?;
    }
    if inputs.iter().any(|inp| is_sr3_source_path(inp.source_path)) {
        return super::super::stager_runner::validate_and_lower_stager_or_mixed_workspace(
            inputs, false,
        );
    }

    let mut stage_ranks = Vec::with_capacity(inputs.len());
    let mut headers = Vec::with_capacity(inputs.len());
    let mut ns_strata: HashMap<String, Vec<usize>> = HashMap::new();

    for (idx, inp) in inputs.iter().enumerate() {
        let rank = stage_rank_for_source_path(inp.source_path);
        stage_ranks.push(rank);
        let (ns_opt, uses) = scan_module_header_paths(inp.source)?;
        let ns_key = ns_opt.as_ref().map(|segs| segs.join("/"));
        if let (Some(src_path), Some(key)) = (inp.source_path, &ns_key) {
            verify_psr4_path(src_path, key)?;
        }
        if let Some(ref key) = ns_key {
            let strata = ns_strata.entry(key.clone()).or_default();
            for &prev_idx in strata.iter() {
                let prev_rank = *stage_ranks
                    .get(prev_idx)
                    .context("Missing prior stage rank")?;
                ensure!(
                    matches!((prev_rank, rank), (Some(pr), Some(cr)) if pr != cr),
                    "Duplicate namespace declaration '{key}'"
                );
            }
            strata.push(idx);
        }
        headers.push((ns_key, uses));
    }

    for strata in ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            // Reason for fallback: unranked caller modules order after explicit stages.
            let r = stage_ranks.get(i).copied().flatten().unwrap_or(u8::MAX);
            (r, i)
        });
    }

    let order_stage = |idx: usize| -> u8 {
        // Reason for fallback: modules outside stage directories validate after explicit staged layers.
        stage_ranks.get(idx).copied().flatten().unwrap_or(u8::MAX)
    };

    let mut deps: Vec<Vec<usize>> = Vec::with_capacity(inputs.len());
    for (idx, (ns_key, uses)) in headers.iter().enumerate() {
        let caller_stage = order_stage(idx);
        // Reason for fallback: Anonymous modules format as '<anonymous>' in diagnostics.
        let caller_ns = ns_key.as_deref().unwrap_or("<anonymous>");
        let mut d = Vec::new();
        for u in uses {
            let target_key = u.join("/");
            let Some(cand_strata) = ns_strata.get(&target_key) else {
                bail!(
                    "Unresolved 'use {target_key}:' import in module {caller_ns}"
                );
            };
            let is_same_ns = ns_key.as_deref() == Some(target_key.as_str());
            let self_stratum_pos = if is_same_ns {
                cand_strata.iter().position(|&s| s == idx)
            } else {
                None
            };
            let mut visible_deps = Vec::new();
            for (pos, &dep_idx) in cand_strata.iter().enumerate() {
                if let Some(self_pos) = self_stratum_pos
                    && pos >= self_pos
                {
                    continue;
                }
                if order_stage(dep_idx) > caller_stage {
                    continue;
                }
                visible_deps.push(dep_idx);
            }
            if visible_deps.is_empty() {
                if is_same_ns {
                    bail!("Module '{target_key}' cannot import itself");
                }
                bail!(
                    "Module '{caller_ns}' cannot import higher-stage namespace '{target_key}'"
                );
            }
            for dep_idx in visible_deps {
                if dep_idx != idx && !d.contains(&dep_idx) {
                    d.push(dep_idx);
                }
            }
        }
        if let Some(key) = ns_key
            && let Some(strata) = ns_strata.get(key)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev_idx) = strata.get(pos.saturating_sub(1))
            && !d.contains(&prev_idx)
        {
            d.push(prev_idx);
        }
        deps.push(d);
    }

    let mut stage_buckets: Vec<u8> =
        (0..inputs.len()).map(order_stage).collect();
    stage_buckets.sort_unstable();
    stage_buckets.dedup();

    let mut ns_exports: HashMap<String, NamespaceExports> = HashMap::new();
    let mut validated_modules = Vec::with_capacity(inputs.len());

    for stage_val in stage_buckets {
        let bucket_indices: Vec<usize> = (0..inputs.len())
            .filter(|&i| order_stage(i) == stage_val)
            .collect();
        let mut global_to_local: HashMap<usize, usize> =
            HashMap::with_capacity(bucket_indices.len());
        let mut local_headers = Vec::with_capacity(bucket_indices.len());
        for (local_i, &global_i) in bucket_indices.iter().enumerate() {
            global_to_local.insert(global_i, local_i);
            local_headers.push(
                headers
                    .get(global_i)
                    .cloned()
                    .context("Missing local header")?,
            );
        }
        let mut local_deps = Vec::with_capacity(bucket_indices.len());
        for &global_i in &bucket_indices {
            let g_deps = deps.get(global_i).context("Missing global deps")?;
            let l_deps: Vec<usize> = g_deps
                .iter()
                .filter_map(|g_dep| global_to_local.get(g_dep).copied())
                .collect();
            local_deps.push(l_deps);
        }
        let local_order = topo_sort_modules(&local_headers, &local_deps)?;
        for local_i in local_order {
            let idx = *bucket_indices
                .get(local_i)
                .context("Invalid bucket topological index")?;
            let inp = inputs.get(idx).context("Invalid topological index")?;
            let verb_arities = scan_imported_verb_arities(
                inp.source,
                &ns_exports,
                &HashMap::new(),
            )?;
            let parsed = parse_module_with_imports(inp.source, &verb_arities)?;
            let forbid_stagel_internal =
                inp.source_path.is_some_and(is_stage2_or_sr3_path);
            let mut vm =
                validate_module_with_registry_and_dc_imports_and_options(
                    &parsed,
                    &ns_exports,
                    &HashMap::new(),
                    forbid_stagel_internal,
                )?;
            vm.input_index = idx;
            if let Some(ref key) = vm.namespace_key {
                if let Some(existing) = ns_exports.get_mut(key) {
                    existing.merge_overlay(vm.exports.clone(), key)?;
                } else {
                    ns_exports.insert(key.clone(), vm.exports.clone());
                }
            }
            validated_modules.push(vm);
        }
    }

    Ok(ValidatedWorkspace {
        modules: validated_modules,
    })
}

/// Validates a collection of StageR 3 (`.sr3`) source modules via the
/// transpiled `std/formats/stager` validator and lowers them to a pure StageL 3
/// [`ValidatedWorkspace`].
pub fn parse_and_validate_stager_workspace(
    inputs: &[ModuleInput<'_>],
) -> Result<ValidatedWorkspace> {
    super::super::stager_runner::validate_and_lower_stager_or_mixed_workspace(
        inputs, true,
    )
}

/// Returns the explicit bootstrap stage rank (`1` for `bootstrap/stage2/` or
/// legacy `stage_1_impls/`, `2` for `bootstrap/stage3/` or legacy
/// `stage_2_impls/`, `3` for `src/` or legacy `impls/`) when `source_path`
/// resides in a staged implementation directory.
#[must_use]
pub(crate) fn stage_rank_for_source_path(
    source_path: Option<&str>,
) -> Option<u8> {
    let norm = source_path?.replace('\\', "/");
    if norm.starts_with("bootstrap/stage2/")
        || norm.contains("/bootstrap/stage2/")
    {
        return Some(1);
    }
    if norm.starts_with("bootstrap/stage3/")
        || norm.contains("/bootstrap/stage3/")
    {
        return Some(2);
    }
    if norm.starts_with("bootstrap/stage4/")
        || norm.contains("/bootstrap/stage4/")
    {
        return Some(3);
    }
    if norm.starts_with("src/") {
        return Some(4);
    }
    for seg in norm.split('/') {
        match seg {
            "stage_1_impls" => return Some(1),
            "stage_2_impls" => return Some(2),
            "impls" => return Some(4),
            _ => {}
        }
    }
    None
}

/// Validates an already topologically ordered list of pure StageL 3
/// [`Module`]s (including multi-stage namespace overlays) without requiring
/// `SeedGraphIndex`.
pub fn validate_ordered_stagel3_modules(
    modules: &[Module],
) -> Result<ValidatedWorkspace> {
    let mut ns_exports: HashMap<String, NamespaceExports> = HashMap::new();
    let mut validated_by_dc: HashMap<DcChar, ImportedSymbol> = HashMap::new();
    let mut validated_modules = Vec::with_capacity(modules.len());
    for (idx, m) in modules.iter().enumerate() {
        let mut mod_dc_imports = validated_by_dc.clone();
        for item in &m.items {
            if let Some(dc) = match item {
                TopDecl::Struct(s) => s.dc_id,
                TopDecl::Value(v) => v.dc_id,
                TopDecl::Routine(r) => r.dc_id,
                TopDecl::Comment(_) => None,
            } {
                mod_dc_imports.remove(&dc);
            }
        }
        let mut vm = validate_module_with_registry_and_dc_imports_and_options(
            m,
            &ns_exports,
            &mod_dc_imports,
            false,
        )?;
        vm.input_index = idx;
        for (&dc, sym) in &vm.exports.by_dc {
            let keep_existing = validated_by_dc.contains_key(&dc)
                && vm
                    .namespace_key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("$graph_"));
            if !keep_existing {
                validated_by_dc.insert(dc, sym.clone());
            }
        }
        if let Some(ref key) = vm.namespace_key {
            if let Some(existing) = ns_exports.get_mut(key) {
                existing.merge_overlay(vm.exports.clone(), key)?;
            } else {
                ns_exports.insert(key.clone(), vm.exports.clone());
            }
        }
        validated_modules.push(vm);
    }
    Ok(ValidatedWorkspace {
        modules: validated_modules,
    })
}

/// Returns `true` when `source_path` designates a Stage 2 (`bootstrap/stage3/`
/// or legacy `stage_2_impls/`), general (`src/` or legacy `impls/`), or
/// StageR 3 (`.sr3`/`.sri3`) source file.
pub(crate) fn is_stage2_or_sr3_path(source_path: &str) -> bool {
    let norm = source_path.replace('\\', "/");
    norm.starts_with("bootstrap/stage3/")
        || norm.contains("/bootstrap/stage3/")
        || norm.starts_with("bootstrap/stage4/")
        || norm.contains("/bootstrap/stage4/")
        || norm.starts_with("src/")
        || norm
            .split('/')
            .any(|seg| seg == "stage_2_impls" || seg == "impls")
        || norm.ends_with(".sr3")
        || norm.ends_with(".sri3")
}

/// Verifies that `source_path` matches the PSR-4 `ns_key` suffix (or maps
/// `bootstrap/stage2/`, `bootstrap/stage3/`, or `src/` directly onto `std/`).
pub(crate) fn verify_psr4_path(source_path: &str, ns_key: &str) -> Result<()> {
    let norm = source_path.replace('\\', "/");
    let std_rel = ns_key.strip_prefix("std/");
    let mapped_rel = if let Some(rest) = norm.strip_prefix("src/") {
        Some(rest)
    } else if let Some(rest) = norm.strip_prefix("bootstrap/stage2/") {
        Some(rest)
    } else if let Some(rest) = norm.strip_prefix("bootstrap/stage3/") {
        Some(rest)
    } else if let Some(rest) = norm.strip_prefix("bootstrap/stage4/") {
        Some(rest)
    } else if let Some((_, rest)) = norm.split_once("/bootstrap/stage2/") {
        Some(rest)
    } else if let Some((_, rest)) = norm.split_once("/bootstrap/stage3/") {
        Some(rest)
    } else if let Some((_, rest)) = norm.split_once("/bootstrap/stage4/") {
        Some(rest)
    } else {
        None
    };
    let matched = [
        ".generated.sl3",
        ".generated.sli3",
        ".generated.sr3",
        ".generated.sri3",
        ".sl3",
        ".sli3",
        ".sr3",
        ".sri3",
    ]
    .iter()
    .any(|ext| {
        if let (Some(rel), Some(std_key)) = (mapped_rel, std_rel) {
            if rel == format!("{std_key}{ext}") {
                return true;
            }
        }
        if norm.starts_with("src/std/") {
            return false;
        }
        let expected_suffix = format!("{ns_key}{ext}");
        norm == expected_suffix
            || norm.ends_with(&format!("/{expected_suffix}"))
    });
    ensure!(
        matched,
        "PSR-4 path mismatch: source file '{source_path}' does not match declared 'ns {ns_key}'"
    );
    Ok(())
}

fn topo_sort_modules(
    headers: &[(Option<String>, Vec<Vec<String>>)],
    deps: &[Vec<usize>],
) -> Result<Vec<usize>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mark {
        Unvisited,
        Visiting,
        Visited,
    }

    fn dfs(
        node: usize,
        headers: &[(Option<String>, Vec<Vec<String>>)],
        deps: &[Vec<usize>],
        marks: &mut [Mark],
        stack: &mut Vec<usize>,
        order: &mut Vec<usize>,
    ) -> Result<()> {
        let mark = *marks.get(node).context("Invalid DFS node")?;
        match mark {
            Mark::Visited => return Ok(()),
            Mark::Visiting => {
                let cycle_names: Vec<String> = stack
                    .iter()
                    .chain(std::iter::once(&node))
                    .map(|&i| {
                        headers
                            .get(i)
                            .and_then(|(k, _)| k.clone())
                            // Reason for fallback: Anonymous modules render as '#module_{i}' in cycle traces.
                            .unwrap_or_else(|| format!("#module_{i}"))
                    })
                    .collect();
                bail!(
                    "Cyclic 'use' dependency detected: {}",
                    cycle_names.join(" -> ")
                );
            }
            Mark::Unvisited => {}
        }
        if let Some(m) = marks.get_mut(node) {
            *m = Mark::Visiting;
        }
        stack.push(node);
        let node_deps = deps.get(node).context("Missing node deps")?;
        for &dep in node_deps {
            dfs(dep, headers, deps, marks, stack, order)?;
        }
        let _ = stack.pop();
        if let Some(m) = marks.get_mut(node) {
            *m = Mark::Visited;
        }
        order.push(node);
        Ok(())
    }

    let mut marks = vec![Mark::Unvisited; deps.len()];
    let mut stack = Vec::new();
    let mut order = Vec::with_capacity(deps.len());
    for i in 0..deps.len() {
        if marks.get(i) == Some(&Mark::Unvisited) {
            dfs(i, headers, deps, &mut marks, &mut stack, &mut order)?;
        }
    }
    Ok(order)
}

fn record_imported_verb_arity(
    verb_arities: &mut HashMap<String, usize>,
    name: &str,
    arity: usize,
) -> Result<()> {
    if let Some(&prev_arity) = verb_arities.get(name) {
        ensure!(
            prev_arity == arity,
            "Conflicting parameter count for imported routine '{name}': expected {prev_arity}, found {arity}"
        );
    } else {
        verb_arities.insert(name.to_owned(), arity);
    }
    Ok(())
}

/// Scans `source` header `use` clauses plus `extra_dc_imports` to build the
/// StageL 3 imported verb arity map (`local_ident -> param_count`).
pub(crate) fn scan_imported_verb_arities(
    source: &str,
    ns_exports: &HashMap<String, NamespaceExports>,
    extra_dc_imports: &HashMap<DcChar, ImportedSymbol>,
) -> Result<HashMap<String, usize>> {
    let mut verb_arities = HashMap::new();
    for (&dc, sym) in extra_dc_imports {
        if let ImportedSymbol::Routine { sig, .. } = sym {
            verb_arities.insert(
                format!("dc/{}", format_dc_shorthand(dc)),
                sig.params.len(),
            );
        }
    }

    let mut rest = source;
    while !rest.is_empty() {
        let trimmed = rest.trim_start();
        if trimmed.is_empty() {
            break;
        }
        if trimmed.starts_with(':') && !trimmed.starts_with("::") {
            if let Some((_, after)) = trimmed.split_once('\n') {
                rest = after;
            } else {
                break;
            }
            continue;
        }
        if trimmed.starts_with("ns ") || trimmed.starts_with("ns\r") {
            let dot = trimmed
                .find(['.', ';'])
                .context("Unterminated 'ns' declaration")?;
            rest = trimmed
                .get(dot.saturating_add(1)..)
                .context("Invalid 'ns' termination slice")?;
            continue;
        }
        if trimmed.starts_with("use ") || trimmed.starts_with("use\r") {
            let after_use = trimmed
                .get(3..)
                .context("Truncated 'use' declaration")?
                .trim_start();
            let colon = after_use
                .find(':')
                .context("Expected ':' in 'use' import")?;
            let path = after_use
                .get(..colon)
                .context("Invalid 'use' namespace slice")?
                .trim();
            let exports = ns_exports.get(path).with_context(|| {
                format!("Unresolved namespace '{path}' in 'use' statement")
            })?;
            let items_start = after_use
                .get(colon.saturating_add(1)..)
                .context("Truncated 'use' item list")?;
            let end_idx = match (items_start.find("::"), items_start.find('}'))
            {
                (Some(a), Some(b)) => Some(a.min(b)),
                (Some(a), None) | (None, Some(a)) => Some(a),
                (None, None) => None,
            }
            .context("Unclosed 'use' import list")?;
            let items_raw = items_start
                .get(..end_idx)
                .context("Invalid 'use' import item slice")?;
            let words: Vec<&str> = items_raw.split_whitespace().collect();
            let mut wi = 0usize;
            while let Some(&item_w) = words.get(wi) {
                wi = wi.saturating_add(1);
                if let Some(sh) = item_w.strip_prefix("dc/") {
                    let dc = parse_dc_shorthand(sh)?;
                    let sym = exports.by_dc.get(&dc).with_context(|| {
                        format!("Namespace '{path}' does not export 'dc/{sh}'")
                    })?;
                    let has_alias = words.get(wi) == Some(&"as");
                    let local_name = if has_alias {
                        wi = wi.saturating_add(1);
                        let a = *words
                            .get(wi)
                            .context("Expected alias after 'as'")?;
                        wi = wi.saturating_add(1);
                        a
                    } else {
                        item_w
                    };
                    if let ImportedSymbol::Routine {
                        original_name, sig, ..
                    } = sym
                    {
                        let new_arity = sig.params.len();
                        record_imported_verb_arity(
                            &mut verb_arities,
                            local_name,
                            new_arity,
                        )?;
                        if !has_alias {
                            record_imported_verb_arity(
                                &mut verb_arities,
                                original_name,
                                new_arity,
                            )?;
                        }
                    }
                } else {
                    let local_name = if words.get(wi) == Some(&"as") {
                        wi = wi.saturating_add(1);
                        let a = *words
                            .get(wi)
                            .context("Expected alias after 'as'")?;
                        wi = wi.saturating_add(1);
                        a
                    } else {
                        item_w
                    };
                    if let Some(sigs) = exports.routines.get(item_w) {
                        ensure!(
                            !sigs.is_empty(),
                            "Empty routine export overload list"
                        );
                        for sig in sigs {
                            record_imported_verb_arity(
                                &mut verb_arities,
                                local_name,
                                sig.params.len(),
                            )?;
                        }
                    } else if !exports.values.contains_key(item_w)
                        && !exports.structs.contains_key(item_w)
                    {
                        bail!(
                            "Namespace '{path}' has no exported item '{item_w}'"
                        );
                    }
                }
            }
            let after_close = items_start
                .get(end_idx..)
                .context("Invalid 'use' closing slice")?;
            let dot = after_close
                .find(['.', ';'])
                .context("Expected '.' ending 'use' import")?;
            rest = after_close
                .get(dot.saturating_add(1)..)
                .context("Invalid 'use' trailing slice")?;
            continue;
        }
        break;
    }
    Ok(verb_arities)
}
