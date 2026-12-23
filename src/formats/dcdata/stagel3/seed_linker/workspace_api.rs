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

//! Seed-graph-linked StageL/StageR workspace parsing, validation, inline test evaluation, and routine entry bundling.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;
use crate::stagel3::{dc_tokens, eval, stager_host_bridge, stager_runner};

fn parse_sl3_source_with_seed_graph_context(
    source: &str,
    pre_ns_exports: &HashMap<String, NamespaceExports>,
    seed_graph: &SeedGraphIndex,
) -> Result<Module> {
    let mut dc_import_map: HashMap<DcChar, ImportedSymbol> = HashMap::new();
    for (_dc_word, dc) in scan_direct_dc_words(source)? {
        if dc_import_map.contains_key(&dc) {
            continue;
        }
        if let Some(sym) =
            pre_ns_exports.values().find_map(|exp| exp.by_dc.get(&dc))
        {
            dc_import_map.insert(dc, sym.clone());
            continue;
        }
        let sh = DcShorthand::from_global_id(dc.to_u128());
        if let Some(decoded) =
            decode_graph_stagel_entry_at_line_with_names(
                seed_graph, sh, 1, false,
            )?
        {
            let entry = match decoded {
                DecodedGraphEntry::StageROnly => {
                    bail!(
                        "StageR 3 symbol 'dc/{sh}' cannot be referenced inside a StageL 3 module"
                    );
                }
                DecodedGraphEntry::StageL(e) => e,
            };
            let decl_res = match entry {
                EitherDeclOrModule::Decl(d) => Ok(d),
                EitherDeclOrModule::Module(m) => {
                    extract_decl_from_module(m, dc, None, sh)
                }
            };
            if let Ok(raw_decl) = decl_res
                && let Ok((_, orig_name, kind)) =
                    prepare_graph_top_decl(raw_decl, None, dc)
            {
                let ns_key = match seed_graph
                    .resolve_stagel_entity_context_id(sh)?
                {
                    Some((ctx_id, _)) => format!("$graph_ctx_l{ctx_id}"),
                    None => format!("$graph_dc_{sh}"),
                };
                let owner = GraphDcOwner {
                    namespace_key: ns_key,
                    original_name: orig_name,
                    kind,
                };
                dc_import_map.insert(dc, owner.to_imported_symbol(dc));
            }
        }
    }
    let verb_arities =
        scan_imported_verb_arities(source, pre_ns_exports, &dc_import_map)?;
    parse_module_with_imports(source, &verb_arities)
}

fn record_caller_prelim_exports(
    parsed: &Module,
    pre_ns_exports: &mut HashMap<String, NamespaceExports>,
) {
    let Some(segs) = &parsed.namespace else {
        return;
    };
    let mut exp = NamespaceExports::default();
    let ns_key = segs.join("/");
    for item in &parsed.items {
        match item {
            TopDecl::Routine(r) if r.is_pub => {
                let sig = RoutineSig {
                    return_type: r.return_type.clone(),
                    params: r.params.iter().map(|p| p.ty.clone()).collect(),
                    is_pub: true,
                    stagel_internal: r.stagel_internal,
                    dc_id: r.dc_id,
                    may_fault: expr_syntactically_contains_fault(&r.body),
                };
                exp.routines
                    .entry(r.name.clone())
                    .or_default()
                    .push(sig.clone());
                if let Some(dc) = r.dc_id {
                    exp.by_dc.insert(
                        dc,
                        ImportedSymbol::Routine {
                            namespace: ns_key.clone(),
                            original_name: r.name.clone(),
                            sig,
                        },
                    );
                }
            }
            TopDecl::Value(v) if v.is_pub => {
                exp.values.insert(
                    v.name.clone(),
                    (v.ty.clone(), v.dc_id, v.stagel_internal),
                );
                if let Some(dc) = v.dc_id {
                    exp.by_dc.insert(
                        dc,
                        ImportedSymbol::Value {
                            namespace: ns_key.clone(),
                            original_name: v.name.clone(),
                            ty: v.ty.clone(),
                            dc_id: Some(dc),
                            stagel_internal: v.stagel_internal,
                        },
                    );
                }
            }
            TopDecl::Struct(s) if s.is_pub => {
                exp.structs.insert(
                    s.name.clone(),
                    StructDef {
                        namespace: Some(ns_key.clone()),
                        original_name: s.name.clone(),
                        fields: s.fields.clone(),
                        is_pub: true,
                        stagel_internal: s.stagel_internal,
                        dc_id: s.dc_id,
                        span: s.span,
                    },
                );
                if let Some(dc) = s.dc_id {
                    exp.by_dc.insert(
                        dc,
                        ImportedSymbol::Struct {
                            namespace: ns_key.clone(),
                            original_name: s.name.clone(),
                            fields: s.fields.clone(),
                            dc_id: Some(dc),
                            stagel_internal: s.stagel_internal,
                        },
                    );
                }
            }
            _ => {}
        }
    }
    if let Some(existing) = pre_ns_exports.get_mut(&ns_key) {
        let _ = existing.merge_overlay(exp, &ns_key);
    } else {
        pre_ns_exports.insert(ns_key, exp);
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Orchestrates pre-scan reconstruction, multi-stratum DAG resolution, parsing, and linking against SeedGraphIndex"
)]
fn parse_and_validate_stagel3_workspace_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let mut headers = Vec::with_capacity(inputs.len());
    let mut caller_ns_strata: HashMap<String, Vec<usize>> = HashMap::new();
    let mut stage_ranks = Vec::with_capacity(inputs.len());

    for (idx, inp) in inputs.iter().enumerate() {
        let rank = stage_rank_for_source_path(inp.source_path);
        let (ns_opt, uses) = scan_module_header_paths(inp.source)?;
        let ns_key = ns_opt.as_ref().map(|segs| segs.join("/"));
        if let (Some(src_path), Some(key)) = (inp.source_path, &ns_key) {
            verify_psr4_path(src_path, key)?;
        }
        if let Some(ref key) = ns_key {
            let strata = caller_ns_strata.entry(key.clone()).or_default();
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
        stage_ranks.push(rank);
        headers.push((ns_key, uses));
    }

    for strata in caller_ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            // Reason for fallback: unranked caller modules order after explicit staged layers.
            let r = stage_ranks.get(i).copied().flatten().unwrap_or(u8::MAX);
            (r, i)
        });
    }

    let mut pre_ns_exports: HashMap<String, NamespaceExports> = HashMap::new();
    let mut dummy_owners: HashMap<DcChar, GraphDcOwner> = HashMap::new();
    for (ns_key, uses) in &headers {
        // Reason for fallback: Anonymous caller modules format as '<anonymous>' in diagnostics.
        let caller_label = ns_key.as_deref().unwrap_or("<anonymous>");
        for u in uses {
            let target_key = u.join("/");
            if caller_ns_strata.contains_key(&target_key)
                || pre_ns_exports.contains_key(&target_key)
            {
                continue;
            }
            let (_, ext_exports) = reconstruct_external_namespace_modules(
                seed_graph,
                u,
                caller_label,
                &mut dummy_owners,
            )?;
            pre_ns_exports.insert(target_key, ext_exports);
        }
    }

    let mut caller_deps: Vec<Vec<usize>> = Vec::with_capacity(inputs.len());
    let mut caller_labels: Vec<String> = Vec::with_capacity(inputs.len());
    for (idx, (ns_key, uses)) in headers.iter().enumerate() {
        // Reason for fallback: anonymous caller modules without a `namespace` declaration are labeled by index for diagnostics.
        let label = ns_key
            .clone()
            .unwrap_or_else(|| format!("<anonymous#{idx}>"));
        caller_labels.push(label);
        let mut d = Vec::new();
        if let Some(key) = ns_key
            && let Some(strata) = caller_ns_strata.get(key)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev_idx) = strata.get(pos.saturating_sub(1))
            && !d.contains(&prev_idx)
        {
            d.push(prev_idx);
        }
        for u in uses {
            let target_key = u.join("/");
            if let Some(cand_strata) = caller_ns_strata.get(&target_key) {
                let is_same_ns = ns_key.as_deref() == Some(target_key.as_str());
                let self_pos = if is_same_ns {
                    cand_strata.iter().position(|&s| s == idx)
                } else {
                    None
                };
                let mut added = false;
                for (pos, &dep_idx) in cand_strata.iter().enumerate() {
                    if let Some(sp) = self_pos
                        && pos >= sp
                    {
                        continue;
                    }
                    if dep_idx != idx && !d.contains(&dep_idx) {
                        d.push(dep_idx);
                    }
                    added = true;
                }
                ensure!(added, "Module '{target_key}' cannot import itself");
            }
        }
        caller_deps.push(d);
    }
    let caller_order = topo_sort_all_modules(&caller_labels, &caller_deps)?;

    let mut parsed_caller_modules: Vec<Option<Module>> =
        vec![None; inputs.len()];
    for idx in caller_order {
        let inp = inputs.get(idx).context("Invalid caller module index")?;
        let parsed = parse_sl3_source_with_seed_graph_context(
            inp.source,
            &pre_ns_exports,
            seed_graph,
        )?;
        record_caller_prelim_exports(&parsed, &mut pre_ns_exports);
        if let Some(slot) = parsed_caller_modules.get_mut(idx) {
            *slot = Some(parsed);
        }
    }

    let mut ordered_callers = Vec::with_capacity(inputs.len());
    for (idx, opt) in parsed_caller_modules.into_iter().enumerate() {
        let parsed = opt.context("Missing parsed caller module")?;
        let forbid = inputs
            .get(idx)
            .and_then(|inp| inp.source_path)
            .is_some_and(is_stage2_or_sr3_path);
        let stage_rank = stage_ranks.get(idx).copied().flatten();
        ordered_callers.push(CallerSpec {
            module: parsed,
            forbid_stagel_internal: forbid,
            stage_rank,
            ordered_stream: false,
            input_index: idx,
        });
    }

    link_parsed_modules_with_seed_graph_and_flags(ordered_callers, seed_graph)
}

/// Parses and validates a multi-module `.sl3` workspace (and any `.sr3` /
/// `.sri3` files identified by extension), resolving any external `use`
/// namespaces and transitive `dc/<shorthand>` Token-Dc helpers from
/// `seed_graph`.
pub fn parse_and_validate_workspace_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    if inputs
        .iter()
        .any(|inp| stager_runner::is_stager_path(inp.source_path, false))
    {
        return stager_runner::validate_and_lower_stager_workspace_with_seed_graph(
            inputs, false, seed_graph,
        );
    }
    parse_and_validate_stagel3_workspace_with_seed_graph(inputs, seed_graph)
}

/// Parses and validates a multi-module StageR 3 `.sr3` / mixed `.sl3`+`.sr3`
/// workspace against `seed_graph`, returning the lowered pure StageL 3
/// [`ValidatedWorkspace`].
pub fn parse_and_validate_stager_workspace_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    stager_runner::validate_and_lower_stager_workspace_with_seed_graph(
        inputs, true, seed_graph,
    )
}

/// Parses a single `.sl3` source file using imported routine arities resolved
/// from `seed_graph` (both `use` namespaces and direct `dc/<shorthand>` calls).
pub fn parse_module_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<Module> {
    let (ns_opt, uses) = scan_module_header_paths(source)?;
    let ns_key = ns_opt.as_ref().map(|segs| segs.join("/"));
    // Reason for fallback: Anonymous caller modules format as '<anonymous>' in diagnostics.
    let caller_label = ns_key.as_deref().unwrap_or("<anonymous>");
    let mut pre_ns_exports: HashMap<String, NamespaceExports> = HashMap::new();
    let mut dummy_owners: HashMap<DcChar, GraphDcOwner> = HashMap::new();
    for u in &uses {
        let target_key = u.join("/");
        if pre_ns_exports.contains_key(&target_key) {
            continue;
        }
        let (_, ext_exports) = reconstruct_external_namespace_modules(
            seed_graph,
            u,
            caller_label,
            &mut dummy_owners,
        )?;
        pre_ns_exports.insert(target_key, ext_exports);
    }
    parse_sl3_source_with_seed_graph_context(source, &pre_ns_exports, seed_graph)
}

/// Converts StageL 3 `.sl3` source (validating, resolving `use` / `dc/<shorthand>`
/// targets, and desugaring StageL 3 overloaded std operators into direct calls)
/// into canonical StageL Token Dcs.
pub fn sl3_to_dc_tokens_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    let ws = parse_and_validate_module_with_seed_graph(source, seed_graph)?;
    let module = ws
        .modules
        .last()
        .context("Missing validated caller module during StageL 3 encoding")?;
    encode_module_to_dc_tokens(&module.module)
}

/// Converts StageR 3 `.sr3` source (validating against `seed_graph`) into
/// canonical StageR Token Dcs.
pub fn sr3_to_dc_tokens_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    let toks = dc_tokens::sr3_to_dc_tokens(source)?;
    let _ = bundle_dc_module_dependencies(&toks, seed_graph)?;
    Ok(toks)
}

/// Parses and validates a single `.sl3` source file against `seed_graph`.
pub fn parse_and_validate_module_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    parse_and_validate_workspace_with_seed_graph(
        &[ModuleInput {
            source_path: None,
            source,
        }],
        seed_graph,
    )
}

/// Parses and validates a single StageR 3 `.sr3` source file against
/// `seed_graph`.
pub fn parse_and_validate_sr3_module_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    parse_and_validate_stager_workspace_with_seed_graph(
        &[ModuleInput {
            source_path: None,
            source,
        }],
        seed_graph,
    )
}

/// Validates a pre-parsed StageL 3 `Module` against `seed_graph`.
pub fn validate_parsed_module_with_seed_graph(
    module: &Module,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    link_parsed_modules_with_seed_graph(vec![module.clone()], seed_graph)
}

/// Decodes one or more StageL/StageR Token-Dc modules (`Dc 2192`..`Dc 2193` or
/// `Dc 2221`..`Dc 2222`) and links/validates them against `seed_graph`.
pub fn validate_dc_tokens_with_seed_graph(
    tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let slices = stager_runner::split_token_dc_modules(tokens)?;
    let has_stager = slices.iter().any(|sl| {
        stager_runner::scan_token_dc_module(sl)
            .is_ok_and(|sc| sc.is_stager)
    });
    if has_stager {
        return stager_runner::validate_and_lower_token_dc_stream_with_seed_graph(
            tokens, seed_graph,
        );
    }
    let modules = decode_modules_from_dc_tokens(tokens)?;
    let tagged = modules
        .into_iter()
        .enumerate()
        .map(|(input_index, module)| CallerSpec {
            module,
            forbid_stagel_internal: false,
            stage_rank: None,
            ordered_stream: true,
            input_index,
        })
        .collect();
    link_parsed_modules_with_seed_graph_and_flags(tagged, seed_graph)
}

/// Parses, links against `seed_graph`, and executes inline `test` blocks on a
/// single `.sl3` source file using the deterministic reference evaluator.
pub fn eval_sl3_inline_tests_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<TestSuiteReport> {
    let ws = parse_and_validate_module_with_seed_graph(source, seed_graph)?;
    run_validated_workspace_inline_tests(&ws)
}

/// Parses, links against `seed_graph`, lowers to pure StageL 3, and executes
/// inline `test` blocks on a single StageR 3 `.sr3` source file.
pub fn eval_sr3_inline_tests_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
) -> Result<TestSuiteReport> {
    stager_runner::run_stager_or_mixed_workspace_inline_tests_with_seed_graph(
        &[ModuleInput {
            source_path: None,
            source,
        }],
        true,
        seed_graph,
        eval::EvalConfig::default(),
    )
}

/// Parses, links against `seed_graph`, and executes inline `test` blocks across
/// a multi-module `.sl3` workspace using the reference evaluator.
pub fn eval_workspace_inline_tests_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<TestSuiteReport> {
    let ws = parse_and_validate_workspace_with_seed_graph(inputs, seed_graph)?;
    run_validated_workspace_inline_tests(&ws)
}

/// Parses, links against `seed_graph`, lowers to pure StageL 3, and executes
/// inline `test` blocks across a multi-module StageR 3 `.sr3` / mixed
/// `.sl3`+`.sr3` workspace.
pub fn eval_stager_workspace_inline_tests_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    seed_graph: &SeedGraphIndex,
) -> Result<TestSuiteReport> {
    stager_runner::run_stager_or_mixed_workspace_inline_tests_with_seed_graph(
        inputs,
        true,
        seed_graph,
        eval::EvalConfig::default(),
    )
}

fn build_routine_entry_via_in_graph_bridge(
    routine_dc: DcChar,
    mode: u8,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    let routine_dctf = crate::dctf::encode_dctf(routine_dc.to_u128()).to_vec();
    let (ok, entry_dctf, err_dctf) =
        crate::minimal_query::with_seed_graph_capability_handler(
            seed_graph,
            move || {
                stager_host_bridge::build_routine_entry_module(
                    &routine_dctf,
                    mode,
                )
            },
        )?;
    if !ok {
        bail!(
            "Graph routine {}: {}",
            DcShorthand::from_global_id(routine_dc.to_u128()),
            crate::minimal_query::format_bridge_error_dctf(&err_dctf)
        );
    }
    stager_runner::decode_dctf_to_tokens(&entry_dctf)
}

/// Synthesizes a minimal StageL 3 Token-Dc entry module (`v/l/u8/step l/u8/input`)
/// that delegates directly to `routine_dc` (`pub dc/<shorthand> v/l/u8/... l/u8/input`)
/// in `seed_graph`, via in-graph `std/formats/dcstring/bundler_entry`.
///
/// # Errors
/// Returns an error if `routine_dc` cannot be resolved in `seed_graph` or does not have
/// a single-parameter `(l/u8 -> l/u8)` StageL 3 routine signature.
pub fn build_entry_module_for_graph_routine_dc(
    routine_dc: DcChar,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    build_routine_entry_via_in_graph_bridge(routine_dc, 0, seed_graph)
}

/// Synthesizes a minimal StageR 3 Token-Dc entry module (`v/l/u8/step l/u8/input`)
/// that delegates directly to `routine_dc` (`pub dc/<shorthand> v/l/u8/... l/u8/input`)
/// in `seed_graph`, via in-graph `std/formats/dcstring/bundler_entry`.
///
/// # Errors
/// Returns an error if `routine_dc` cannot be resolved in `seed_graph` or does not have
/// a single-parameter `(l/u8 -> l/u8)` routine signature.
pub fn build_stager_bytes_entry_module_for_graph_routine_dc(
    routine_dc: DcChar,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    build_routine_entry_via_in_graph_bridge(routine_dc, 1, seed_graph)
}

/// Synthesizes a minimal StageR 3 Token-Dc entry module (`v/l/u8/step
/// l/u8/input`) that decodes DcTF bytes into `dcs` and delegates to
/// `routine_dc` (`pub dc/<shorthand> v/dcs/... dcs/input`) in `seed_graph`,
/// via in-graph `std/formats/dcstring/bundler_entry`.
///
/// # Errors
/// Returns an error if `routine_dc` or `std/dcs` cannot be resolved in
/// `seed_graph` or does not declare a `(dcs -> dcs)` routine signature.
pub fn build_stager_dcs_entry_module_for_graph_routine_dc(
    routine_dc: DcChar,
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    build_routine_entry_via_in_graph_bridge(routine_dc, 2, seed_graph)
}

/// Prepends topologically sorted transitive `use` / `dc/<shorthand>` StageL or StageR
/// Token-Dc dependency modules from `seed_graph` ahead of `entry_tokens`, via the
/// single in-graph `std/formats/dcstring/bundler`.
///
/// # Errors
/// Returns an error if a transitive dependency in `seed_graph` fails to resolve or encode.
pub fn bundle_dc_module_dependencies(
    entry_tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    let entry_dctf = stager_runner::encode_tokens_to_dctf(entry_tokens);
    let (parse_ok, uses_stager) =
        stager_host_bridge::caller_stream_uses_stager(&entry_dctf);
    if !parse_ok {
        return Ok(entry_tokens.to_vec());
    }
    stager_runner::bundle_raw_token_dc_dependencies(
        entry_tokens,
        seed_graph,
        uses_stager,
    )
}

/// Bundles an entry StageL 3 Token-Dc module (`Dc 2192`..`Dc 2193`) with its
/// transitive StageL Token-Dc dependencies and Stage 0 `.WASM` built-in KV map
/// from `seed_graph`, via in-graph `std/formats/dcstring/bundler`.
pub fn bundle_dc_module_for_wasm_converter(
    entry_tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
    _resolver: &dyn crate::syntax::SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let entry_dctf = stager_runner::encode_tokens_to_dctf(entry_tokens);
    let (ok, out_dctf, err_dctf) =
        crate::minimal_query::with_seed_graph_capability_handler(
            seed_graph,
            move || {
                stager_host_bridge::bundle_for_wasm_converter(&entry_dctf)
            },
        )?;
    if !ok {
        bail!("{}", crate::minimal_query::format_bridge_error_dctf(&err_dctf));
    }
    stager_runner::decode_dctf_to_tokens(&out_dctf)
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
pub(crate) mod tests {
    use super::*;
    use crate::support::graph_store::single_valued_property_set;
    use crate::support::stagel_dc_alloc::{
        DiscoveredStagelFile, ImplStage, reconcile_stagel_and_csv_in_memory,
    };
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn make_mem_file(
        stage: ImplStage,
        psr4_rel: &str,
        src: &str,
    ) -> DiscoveredStagelFile {
        DiscoveredStagelFile {
            stage,
            disk_path: PathBuf::from(psr4_rel),
            repo_rel_path: format!(
                "src/formats/dcdata/data-src/{}/{psr4_rel}",
                stage.dir_name()
            ),
            psr4_rel_path: psr4_rel.to_owned(),
            raw_bytes: src.as_bytes().to_vec(),
            source: src.to_owned(),
        }
    }

    fn extract_assigned_dc_shorthand(
        source: &str,
        decl_prefix: &str,
    ) -> Result<String> {
        let lines: Vec<&str> = source.lines().collect();
        for pair in lines.windows(2) {
            if pair[1].trim_start().starts_with(decl_prefix) {
                let dc = pair[0]
                    .trim()
                    .strip_prefix(": @dc ")
                    .with_context(|| {
                        format!(
                            "Missing ': @dc ' comment above '{decl_prefix}' (saw '{}')",
                            pair[0]
                        )
                    })?;
                return Ok(dc.to_owned());
            }
        }
        bail!("Declaration '{decl_prefix}' not found in reconciled source")
    }


    pub(crate) struct Stager3VmCompiler {
        vm: super::eval::StageLWorkspaceVm,
        mod_idx: usize,
        pub(crate) eval_cfg: super::eval::EvalConfig,
    }

    impl Stager3VmCompiler {
        pub(crate) fn new(seed_graph: &SeedGraphIndex) -> Result<Self> {
            Self::new_with_quota(seed_graph, 250_000_000)
        }

        pub(crate) fn new_with_quota(
            seed_graph: &SeedGraphIndex,
            compute_quota: u64,
        ) -> Result<Self> {
            use super::eval::{EvalConfig, StageLWorkspaceVm};

            let data_src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("data-src");
            let stager3_files = [
                "stage_1_impls/std/stager3_to_stagel3/types.sl3",
                "stage_1_impls/std/stager3_to_stagel3/parse_expr.sl3",
                "stage_1_impls/std/stager3_to_stagel3/parse_mod.sl3",
                "stage_1_impls/std/stager3_to_stagel3/env.sl3",
                "stage_1_impls/std/stager3_to_stagel3/infer.sl3",
                "stage_1_impls/std/stager3_to_stagel3/lower_unary.sl3",
                "stage_1_impls/std/stager3_to_stagel3/lower_binary.sl3",
                "stage_1_impls/std/stager3_to_stagel3/lower_expr.sl3",
                "stage_1_impls/std/stager3_to_stagel3.sl3",
            ];
            let loaded: Vec<(&str, String)> = stager3_files
                .iter()
                .map(|&rel| {
                    std::fs::read_to_string(data_src_dir.join(rel))
                        .map(|s| (rel, s))
                })
                .collect::<std::io::Result<Vec<_>>>()?;
            let inputs: Vec<ModuleInput<'_>> = loaded
                .iter()
                .map(|(rel, src)| ModuleInput {
                    source_path: Some(rel),
                    source: src.as_str(),
                })
                .collect();
            let compiler_ws = parse_and_validate_workspace_with_seed_graph(
                &inputs,
                seed_graph,
            )?;
            let mod_idx = compiler_ws
                .modules
                .iter()
                .position(|m| {
                    m.exports.routines.contains_key("stager3ToStagel3")
                })
                .context("Expected stager3ToStagel3 module in workspace")?;
            let eval_cfg = EvalConfig {
                compute_quota,
                max_call_depth: 128,
                max_seq_elems: 4_194_304,
            };
            let vm = StageLWorkspaceVm::from_validated_workspace(
                &compiler_ws,
                eval_cfg,
            )?;
            Ok(Self {
                vm,
                mod_idx,
                eval_cfg,
            })
        }

        pub(crate) fn run_raw(
            &self,
            in_tokens: &[DcChar],
        ) -> Result<super::eval::RoutineOutcome> {
            use std::rc::Rc;

            use super::eval::Value;

            let mut in_bytes = Vec::with_capacity(in_tokens.len() * 4);
            for t in in_tokens {
                in_bytes.extend_from_slice(&ctb_formats_dctf::encode_dctf(t.0));
            }
            let arg = Value::List(Rc::new(
                in_bytes.into_iter().map(Value::U8).collect(),
            ));
            self.vm
                .call_routine(self.mod_idx, "stager3ToStagel3", vec![arg])
        }

        pub(crate) fn decode_tokens(bytes: &[u8]) -> Result<Vec<DcChar>> {
            let mut out = Vec::new();
            let mut pos = 0usize;
            while pos < bytes.len() {
                let (cp, used) =
                    ctb_formats_dctf::decode_dctf_buf(&bytes[pos..])
                        .with_context(|| {
                            format!("Invalid DcTF at byte {pos}")
                        })?;
                out.push(DcChar(cp));
                pos += used;
            }
            Ok(out)
        }

        pub(crate) fn compile_tokens(&self, in_tokens: &[DcChar]) -> Result<Vec<DcChar>> {
            use super::eval::{RoutineOutcome, Value};

            let out = self.run_raw(in_tokens)?;
            let out_val = match out {
                RoutineOutcome::Returned(v) => v,
                RoutineOutcome::Trapped(msg) => {
                    bail!("stager3ToStagel3 trapped: {msg}");
                }
            };
            let Value::List(out_list) = out_val else {
                bail!(
                    "Expected List(u8) from stager3ToStagel3, got {out_val:?}"
                );
            };
            let out_bytes: Vec<u8> = out_list
                .iter()
                .map(|v| match v {
                    Value::U8(b) => Ok(*b),
                    other => bail!("Expected U8 element, got {other:?}"),
                })
                .collect::<Result<_>>()?;
            Self::decode_tokens(&out_bytes)
        }
    }

    #[crate::ctb_test]
    fn test_stager3_to_stagel3_vm_parity_suite() -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("sr3_to_sl3_parity"))
            .stack_size(64 * 1024 * 1024)
            .spawn(|| -> Result<()> {
                use std::rc::Rc;

                use super::dc_tokens::sr3_to_dc_tokens;
                use super::eval::{
                    RoutineOutcome, StageLWorkspaceVm, Value,
                };

                let seed_graph = SeedGraphIndex::shared()?;
                let compiler = Stager3VmCompiler::new(&seed_graph)?;
                let eval_cfg = compiler.eval_cfg;
                let run_compiler =
                    |in_tokens: &[DcChar]| compiler.run_raw(in_tokens);

                let verify_workspace = |label: &str,
                                        inputs: &[ModuleInput<'_>],
                                        calls: &[(&str, Vec<Value>)]|
                 -> Result<()> {
                    let assembled = super::stager_runner::validate_and_assemble_stager_with_seed_graph(
                        inputs,
                        true,
                        &seed_graph,
                    )
                    .with_context(|| {
                        format!("[{label}] validating StageR workspace")
                    })?;
                    let ordered: Vec<(bool, Option<String>, Vec<DcChar>)> =
                        assembled
                            .ordered_modules
                            .iter()
                            .map(|(is_c, _, _, ns_opt, toks)| {
                                (*is_c, ns_opt.clone(), toks.clone())
                            })
                            .collect();
                    let bridge_ws =
                        super::stager_runner::lower_ordered_modules_to_stagel3(
                            &ordered,
                        )
                        .with_context(|| {
                            format!("[{label}] lowering StageR via transpiled bridge")
                        })?;
                    let bridge_vm = StageLWorkspaceVm::from_validated_workspace(
                        &bridge_ws, eval_cfg,
                    )
                    .with_context(|| format!("[{label}] building bridge VM"))?;
                    let bridge_rep = bridge_vm.run_all_tests(&bridge_ws)?;
                    bridge_rep.ensure_all_passed().with_context(|| {
                        format!("[{label}] StageR inline tests failed")
                    })?;

                    let mut raw_tokens = Vec::new();
                    for (_, _, _, _, toks) in &assembled.ordered_modules {
                        raw_tokens.extend_from_slice(toks);
                    }
                    let bundled_tokens =
                        bundle_dc_module_dependencies(&raw_tokens, &seed_graph)?;
                    let sl3_tokens = compiler
                        .compile_tokens(&bundled_tokens)
                        .with_context(|| {
                            format!("[{label}] running stager3ToStagel3")
                        })?;
                    let sl3_ws = validate_dc_tokens_with_seed_graph(
                        &sl3_tokens,
                        &seed_graph,
                    )
                    .with_context(|| {
                        format!(
                            "[{label}] validating lowered StageL 3 Token-Dc stream"
                        )
                    })?;
                    let sl3_vm = StageLWorkspaceVm::from_validated_workspace(
                        &sl3_ws, eval_cfg,
                    )
                    .with_context(|| {
                        format!("[{label}] building lowered StageL VM")
                    })?;
                    let sl3_rep = sl3_vm.run_all_tests(&sl3_ws)?;
                    sl3_rep.ensure_all_passed().with_context(|| {
                        format!(
                            "[{label}] Lowered StageL 3 inline tests failed"
                        )
                    })?;

                    let bridge_entry = bridge_ws.modules.len() - 1;
                    let sl3_entry = sl3_ws.modules.len() - 1;
                    for (fn_name, args) in calls {
                        let expected = bridge_vm.call_routine(
                            bridge_entry,
                            fn_name,
                            args.clone(),
                        )?;
                        let actual = sl3_vm.call_routine(
                            sl3_entry,
                            fn_name,
                            args.clone(),
                        )?;
                        assert_eq!(
                            actual, expected,
                            "[{label}] mismatch calling '{fn_name}' with {args:?}"
                        );
                    }
                    Ok(())
                };

                let sr3_transform_src = r#"ns app/stager_pipe.

brand u32/tag.

struct boxPair:
    tag/id.
    i32/delta.

enum op:
    :keep.
    i32/shift.

v/result/i32/applyOp boxPair/bp op/act
    immu u32/raw unwrap field /bp id:.
    immu i32/base conv? i32: /raw.
    immu i32/sum add? /base field /bp delta:.
    match /act
        case keep: result/i32:ok /sum.
        case shift i32/s: add /sum /s.

pub v/l/u8/step l/u8/input
    test
        in b"hi"
        out b"<hi>".
    immu boxPair/bp structNew boxPair:
        delta: i32:-5
        id: wrap tag: u32:40
    }.
    immu result/i32/res applyOp /bp op:shift i32:7.
    if isOk /res
        immu i32/v unwrapOr okOr get l/i32: i32:42 } u64:0 } error:unexpectedNone } i32:0.
        if and eq /res result/i32:ok i32:42 } } eq /v i32:42
            concat b"<" concat /input b">".
        else
            b"bad".
    else
        b"err".
"#;
                verify_workspace(
                    "sr3_transform",
                    &[ModuleInput {
                        source_path: Some("app/stager_pipe.sr3"),
                        source: sr3_transform_src,
                    }],
                    &[(
                        "step",
                        vec![Value::List(Rc::new(vec![
                            Value::U8(b'A'),
                            Value::U8(b'!'),
                        ]))],
                    )],
                )?;

                let anon_tail_src = r#"
enum counter:
    :done.
    u64/more.

v/u64/sumDown counter/c u64/acc
    match /c
        case done: /acc.
        case more u64/n:
            if eq /n u64:0
                sumDown counter:done } /acc.
            else
                sumDown counter:more wrapSub /n u64:1 } } wrapAdd /acc /n.

v/u64/runTail u64/n
    test
        in u64:200
        out u64:20100.
    sumDown counter:more /n } u64:0.
"#;
                verify_workspace(
                    "anon_tail_match",
                    &[ModuleInput {
                        source_path: None,
                        source: anon_tail_src,
                    }],
                    &[("runTail", vec![Value::U64(200)])],
                )?;

                let mod_defs = r#"ns demo/defs.
use std/math: u8Max ::.

pub brand u64/meter.
pub type u64/secretToken.

pub struct point:
    meter/x.
    meter/y.

pub enum action:
    :idle.
    i32/stepBy.
    i32/jumpBy.
    u64/resetTo.

pub meter/unitMeter wrap meter: u64:1.

pub v/result/secretToken/mintToken u64/raw
    if eq /raw u64:0
        result/secretToken:err error:outOfBounds.
    else
        result/secretToken:ok wrap secretToken: wrapAdd /raw conv u64: /u8Max.

pub v/u64/revealToken secretToken/tok
    unwrap /tok.

pub v/i64/describe i32/x
    conv i64: /x.

pub v/i64/describe u64/x
    unwrapOr conv i64: /x } i64:-1.
"#;
                let mod_user = r#"ns demo/user.
use demo/defs: meter secretToken point action unitMeter mintToken revealToken describe }.

v/i64/evalAction point/p action/a
    immu u64/sumM wrapAdd unwrap field /p x: } } unwrap field /p y:.
    match /a
        case idle: describe /sumM.
        case stepBy i32/dx: wrapAdd describe /sumM } describe /dx.
        case jumpBy i32/jx: wrapSub describe /sumM } describe /jx.
        else i64:999.

pub v/result/i64/runMulti u64/seed
    test
        in u64:10
        out result/i64:ok i64:1278.
        in u64:0
        out result/i64:err error:outOfBounds.
    immu secretToken/t mintToken? /seed.
    immu secretToken/t2 mintToken? /seed.
    if not eq /t /t2
        return result/i64:err error:unexpectedNone.
    immu point/pt structNew point: y: wrap meter: u64:7 } x: /unitMeter }.
    immu i64/a1 evalAction /pt action:stepBy i32:3.
    immu i64/a2 evalAction /pt action:jumpBy i32:5.
    immu i64/a3 evalAction /pt action:resetTo u64:99.
    immu i64/tokVal conv? i64: revealToken /t.
    result/i64:ok wrapAdd wrapAdd /a1 /a2 } wrapAdd /a3 /tokVal.
"#;
                verify_workspace(
                    "multi_module_nominal_overload",
                    &[
                        ModuleInput {
                            source_path: Some("demo/defs.sr3"),
                            source: mod_defs,
                        },
                        ModuleInput {
                            source_path: Some("demo/user.sr3"),
                            source: mod_user,
                        },
                    ],
                    &[],
                )?;

                let flow_and_buf_src = r#"ns demo/flow.

v/option/i32/doubleOpt option/i32/mx
    immu i32/x /mx?.
    option/i32:some unwrapOr mul /x i32:2 } i32:0.

v/result/l/i32/buildTwo u64/idx i32/val
    let buf/i32/b bufFill i32:0 u64:3.
    bufSet? /b /idx /val.
    bufSet? /b wrapAdd /idx u64:1 } wrapAdd /val i32:10.
    result/l/i32:ok bufFreeze /b.

v/result/void/checkWriteBounds u64/idx
    let buf/i32/b bufFill i32:0 u64:3.
    bufSet? /b /idx i32:9.
    result/void:ok nop.

v/i32/codeForErr error/e
    match /e
        case divisionByZero: i32:10.
        case overflow: i32:20.
        case outOfBounds: i32:30.
        else i32:40.

pub v/b/checkFlow
    test
        in.
        out true.
    immu option/i32/o1 doubleOpt option/i32:some i32:21.
    immu option/i32/o2 doubleOpt option/i32:none.
    immu i32/m1
        match /o1
            case some i32/v: /v.
            case none: i32:-1.
    immu i32/m2
        match /o2
            case some i32/v: /v.
            else i32:77.
    immu result/l/i32/wOk buildTwo u64:0 i32:5.
    immu result/void/wBad checkWriteBounds u64:3.
    immu l/i32/frozen unwrapOr /wOk l/i32: }.
    immu i32/wErrCode
        match /wBad
            case ok: i32:0.
            case err error/e: codeForErr /e.
    immu option/l/i32/slOk slice /frozen u64:0 u64:2.
    immu option/l/i32/slBad slice /frozen u64:2 u64:5.
    and eq /m1 i32:42 }
        and eq /m2 i32:77 }
            and isOk /wOk }
                and eq /wErrCode i32:30 }
                    and eq /slOk option/l/i32:some l/i32: i32:5 i32:15 } } }
                        isNone /slBad.
"#;
                verify_workspace(
                    "flow_match_and_buf",
                    &[ModuleInput {
                        source_path: Some("demo/flow.sr3"),
                        source: flow_and_buf_src,
                    }],
                    &[("checkFlow", vec![])],
                )?;

                let numeric_src = r#"ns demo/nums.

pub v/b/checkWideInts
    test
        in.
        out true.
    immu i128/a i128:-170141183460469231731687303715884105728.
    immu result/i128/negMin neg /a.
    immu result/i128/divMin div /a i128:-1.
    immu result/i128/modMin mod /a i128:-1.
    immu result/i128/remNeg truncRem i128:-7 i128:3.
    immu result/i128/modNeg mod i128:-7 i128:3.
    immu u128/uMax u128:340282366920938463463374607431768211455.
    immu result/u128/uOv add /uMax u128:1.
    immu result/u128/shBad shl u128:1 u32:128.
    immu result/u128/shOk shl u128:1 u32:100.
    immu u32/pc popcnt /uMax.
    and isErr /negMin }
        and isErr /divMin }
            and eq /modMin result/i128:ok i128:0 } }
                and eq /remNeg result/i128:ok i128:-1 } }
                    and eq /modNeg result/i128:ok i128:2 } }
                        and isErr /uOv }
                            and isErr /shBad }
                                and isOk /shOk }
                                    eq /pc u32:128.

pub v/result/b/checkBigIntAndRat
    test
        in.
        out result/b:ok true.
    immu int/big mul int:1000000000000000000000000000000000000000 int:-3.
    immu result/int/q div /big int:1000000000000000000000000000000000000000.
    immu result/int/em mod int:-7 int:-3.
    immu result/int/tr truncRem int:-7 int:-3.
    immu rat/r1 makeRat? int:-6 int:8.
    immu rat/r2 makeRat? int:1 int:4.
    immu rat/rSum add /r1 /r2.
    immu rat/rWhole mul /rSum makeRat? int:-4 int:1.
    immu result/int/cBad conv int: /rSum.
    immu result/int/cGood conv int: /rWhole.
    immu result/rat/rDiv0 div /r1 makeRat? int:0 int:1.
    immu rat/wide conv rat: int:-42.
    result/b:ok
        and eq /q result/int:ok int:-3 } }
            and eq /em result/int:ok int:2 } }
                and eq /tr result/int:ok int:-1 } }
                    and eq /rSum makeRat? int:-1 int:2 } }
                        and isErr /cBad }
                            and eq /cGood result/int:ok int:2 } }
                                and eq /wide makeRat? int:-42 int:1 } }
                                    isErr /rDiv0.
"#;
                verify_workspace(
                    "numeric_wide_bigint_rat",
                    &[ModuleInput {
                        source_path: Some("demo/nums.sr3"),
                        source: numeric_src,
                    }],
                    &[("checkWideInts", vec![])],
                )?;

                let dc_strings_src = r#"ns demo/dcstrings.

pub v/result/b/checkDcAndStrings
    test
        in.
        out result/b:ok true.
    immu dc/cu100 dcFromU128 u128:256.
    immu dc/c256 dcFromU128 u128:1114368.
    immu dc/csur dcFromU128 u128:55296.
    immu b/okDc and eq /cu100 dc:u100 } and eq /c256 dc:256 } and eq u128FromDc /c256 } u128:1114368 } eq u128FromDc /csur } u128:55296.
    immu b/okSurrLit and eq /csur dc:ud800 } eq len dcsFromS "@ud800@" } } u64:1.

    immu dcs/pure dcsFromS "hi @256@".
    immu b/okLen and eq len /pure } u64:4 } eq get /pure u64:3 } option/dc:some dc:256.
    immu b/okOob and eq get /pure u64:9 } option/dc:none } eq slice /pure u64:3 u64:1 } option/dcs:none.
    immu dcs/sl slice? /pure u64:1 u64:3.
    immu s/back sFromDcs /sl.
    immu b/okRound eq /back "i ".

    immu dcs/dsub dcsFromS "a:b:c".
    immu dcs/dcolon dcsFromS ":".
    immu dcs/ddash dcsFromS "-".
    immu l/dcs/dparts explode /dcolon /dsub.
    immu dcs/drejoined implode /ddash /dparts.
    immu b/okDcsSplit eq sFromDcs /drejoined } "a-b-c".

    immu s/withBin "pre:@203@@127@@127@@127@@127@@204@:post".
    immu dcs/binDcs dcsFromS /withBin.
    immu b/binRoundtrip eq sFromDcs /binDcs } /withBin.
    immu u64/blen byteLen /withBin.
    immu l/s/parts explode ":" /withBin.
    immu s/rejoined implode ":" /parts.
    immu l/s/chars explode "" "a@256@@203@@127@@127@@127@@127@@204@".
    immu b/okBinSplit and eq /rejoined /withBin } and eq len /parts } u64:3 } and eq len /chars } u64:3 } eq get /parts u64:1 } option/s:some "@203@@127@@127@@127@@127@@204@".

    immu l/l/i32/lparts explode l/i32: i32:0 } l/i32: i32:1 i32:0 i32:2 i32:3 }.
    immu l/i32/ljoined implode l/i32: i32:9 } /lparts.
    immu l/l/i32/charsSplit explode l/i32: } l/i32: i32:7 i32:8 }.
    immu b/okListSplit and eq /ljoined l/i32: i32:1 i32:9 i32:2 i32:3 } } eq len /charsSplit } u64:2.

    result/b:ok and /okDc and /okSurrLit and /okLen and /okOob and /okRound and /okDcsSplit and /binRoundtrip and gt /blen u64:24 } and /okBinSplit /okListSplit.
"#;
                verify_workspace(
                    "dc_and_strings",
                    &[ModuleInput {
                        source_path: Some("demo/dcstrings.sr3"),
                        source: dc_strings_src,
                    }],
                    &[],
                )?;

                let bad_anon_pub = sr3_to_dc_tokens_with_seed_graph(
                    "pub v/i32/bad\n    i32:1.\n",
                    &seed_graph,
                )?;
                assert!(
                    matches!(
                        run_compiler(&bad_anon_pub)?,
                        RoutineOutcome::Trapped(_)
                    ),
                    "Expected anonymous StageR 'pub' item to trap in stager3ToStagel3"
                );

                let bad_non_exhaustive = sr3_to_dc_tokens_with_seed_graph(
                    concat!(
                        "ns bad/m.\n",
                        "enum color:\n    :red.\n    :blue.\n\n",
                        "pub v/i32/f color/c\n",
                        "    match /c\n        case red: i32:1.\n",
                    ),
                    &seed_graph,
                )?;
                assert!(
                    matches!(
                        run_compiler(&bad_non_exhaustive)?,
                        RoutineOutcome::Trapped(_)
                    ),
                    "Expected non-exhaustive enum match to trap in stager3ToStagel3"
                );

                let mut bad_opq_tokens = sr3_to_dc_tokens(
                    "ns bad/opq.\npub type u64/tok.\npub v/tok/mk u64/x\n    wrap tok: /x.\n",
                )?;
                bad_opq_tokens.extend(sr3_to_dc_tokens(
                    "ns bad/caller.\nuse bad/opq: tok mk ::.\npub v/u64/steal\n    unwrap mk u64:5.\n",
                )?);
                assert!(
                    matches!(
                        run_compiler(&bad_opq_tokens)?,
                        RoutineOutcome::Trapped(_)
                    ),
                    "Expected cross-module unwrap on opaque 'type' to trap in stager3ToStagel3"
                );

                let bad_buf_tokens = sr3_to_dc_tokens(
                    "ns bad/bufp.\nv/void/bad buf/i32/b\n    nop.\n",
                )?;
                assert!(
                    matches!(
                        run_compiler(&bad_buf_tokens)?,
                        RoutineOutcome::Trapped(_)
                    ),
                    "Expected StageR routine 'buf/T' parameter to trap in stager3ToStagel3"
                );

                Ok(())
            })
            .context("Failed to spawn sr3_to_sl3_parity thread")?;
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("sr3_to_sl3_parity thread panicked"))?
    }

    #[crate::ctb_test]
    fn test_stager3_std_math_overloads_carrier_bridging_and_may_fault()
    -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("sr3_std_overloads"))
            .stack_size(64 * 1024 * 1024)
            .spawn(|| -> Result<()> {
                use super::eval::{RoutineOutcome, StageLWorkspaceVm};

                let seed_graph = SeedGraphIndex::shared()?;
                let compiler = Stager3VmCompiler::new(&seed_graph)?;
                let eval_cfg = compiler.eval_cfg;

                let sr3_src = r#"ns demo/std_math_sr.
use std/math: add sub mul neg canAdd canSub canMul canDiv canNeg wrapAdd wrapNeg bitAnd rotl clz eq lt i128Min u128Max ::.
use std/math: add as totalAdd ::.
use std/u128: from as u128From ::.
use std/i128: from as i128From ::.
use std/bigint: abs gcd ::.

pub v/result/b/checkStdMath
    test
        in.
        out result/b:ok true.
    immu i128/negMin /i128Min.
    immu u128/uMax /u128Max.
    immu b/okCan
        and canAdd int:5 int:7 }
            and not canAdd /negMin i128:-1 }
                and not canAdd /uMax u128:1 }
                    and not canNeg /negMin }
                        and canNeg int:-5 }
                            canDiv makeRat? int:1 int:2 } makeRat? int:3 int:4.
    immu b/okWrap and eq wrapNeg /negMin } /negMin } eq wrapAdd u8:250 u8:10 } u8:4.
    immu b/okBit
        and eq bitAnd i128:15 i128:7 } i128:7 }
            and eq rotl u128:1 u32:64 } u128:18446744073709551616 }
                eq clz u128:1 } u32:127.
    immu b/okTotal
        and eq totalAdd int:5 int:7 } int:12 }
            eq totalAdd makeRat? int:1 int:2 } makeRat? int:1 int:3 } } makeRat? int:5 int:6.
    immu b/okConv
        and eq u128From u64:42 } u128:42 }
            and eq i128From i32:-7 } i128:-7 }
                and eq gcd int:-12 int:18 } int:6 }
                    eq abs int:-9 } int:9.
    immu i128/biSum add? i128:5 i128:7.
    immu b/okRel and lt /negMin i128:0 } and eq /biSum i128:12 } eq eq i32:3 i32:3 } true.
    result/b:ok and /okCan and /okWrap and /okBit and /okTotal and /okConv /okRel.
"#;
                let sr3_ws = parse_and_validate_stager_workspace_with_seed_graph(
                    &[ModuleInput {
                        source_path: Some("demo/std_math_sr.sr3"),
                        source: sr3_src,
                    }],
                    &seed_graph,
                )?;
                let sr3_vm = StageLWorkspaceVm::from_validated_workspace(
                    &sr3_ws,
                    eval_cfg,
                )?;
                assert_eq!(sr3_vm.run_all_tests(&sr3_ws)?.ensure_all_passed()?, 1);

                let sr3_tokens =
                    sr3_to_dc_tokens_with_seed_graph(sr3_src, &seed_graph)?;
                let bundled_sr3 =
                    bundle_dc_module_dependencies(&sr3_tokens, &seed_graph)?;
                let sl3_tokens = compiler.compile_tokens(&bundled_sr3)?;
                let sl3_ws =
                    validate_dc_tokens_with_seed_graph(&sl3_tokens, &seed_graph)?;
                let sl3_vm = StageLWorkspaceVm::from_validated_workspace(
                    &sl3_ws,
                    eval_cfg,
                )?;
                assert_eq!(sl3_vm.run_all_tests(&sl3_ws)?.ensure_all_passed()?, 1);

                for (label, bad_src) in [
                    (
                        "StageL faulting add(i32, i32) via alias",
                        "ns bad/sl_add_i32.\nuse std/math: add as slAdd ::.\npub v/i32/boom\n    slAdd i32:1 i32:2.\n",
                    ),
                    (
                        "StageL faulting add(i128, i128) via alias",
                        "ns bad/sl_add_i128.\nuse std/math: add as slAdd ::.\npub v/i128/boom\n    slAdd i128:1 i128:2.\n",
                    ),
                    (
                        "StageL faulting div(i32, i32) via alias",
                        "ns bad/sl_div.\nuse std/math: div as slDiv ::.\npub v/i32/boom\n    slDiv i32:4 i32:2.\n",
                    ),
                ] {
                    assert!(
                        parse_and_validate_sr3_module_with_seed_graph(
                            bad_src,
                            &seed_graph,
                        )
                        .is_err(),
                        "[{label}] Host validator must reject StageL-faulting call in StageR 3"
                    );
                    let bad_tokens =
                        sr3_to_dc_tokens_with_seed_graph(bad_src, &seed_graph)?;
                    let bundled_bad =
                        bundle_dc_module_dependencies(&bad_tokens, &seed_graph)?;
                    assert!(
                        matches!(
                            compiler.run_raw(&bundled_bad)?,
                            RoutineOutcome::Trapped(_)
                        ),
                        "[{label}] Self-hosted stager3ToStagel3 must trap on StageL-faulting call"
                    );
                }

                assert!(
                    parse_and_validate_workspace_with_seed_graph(
                        &[ModuleInput {
                            source_path: Some("impls/app/bad_fault.sl3"),
                            source: concat!(
                                "use std/u128: u128Val u128One add ::.\n",
                                "pub v/u128Val/boom :: add /u128One /u128One.\n",
                            ),
                        }],
                        &seed_graph,
                    )
                    .is_err(),
                    "Stage 2 impls/ must reject faulting std/u128::add"
                );

                let sl3_src = r#"ns demo/std_math_sl3.
use std/u128: u128Val u128New from as u128From ::.
use std/i128: i128Val from as i128From ::.
use std/bigint: bigInt from as intFrom abs ::.
use std/rat: ratVal from as ratFrom makeRat ::.
use std/dc_val: dcVal ::.
use std/dcs: dcFromU128 u128FromDc explode as dcsExplode implode as dcsImplode ::.
use std/dcmst: byteLen dcsFromS sFromDcs explode as sExplode implode as sImplode ::.
use std/math: add sub mul div rem mod truncRem wrapAdd wrapNeg bitAnd rotl shl clz lt neg ::.

pub v/b/checkStageLOverloads
    test
        in.
        out true.
    immu u128Val/ua add u128From u64:10 } u128From u64:32.
    immu u128Val/ur rem div u128From u64:43 } u128From u64:5 } } u128From u64:3.
    immu u128Val/ub rotl shl u128From u64:1 } u32:2 } u32:62.
    immu i128Val/ia neg sub i128From i32:10 } i128From i32:17.
    immu i128Val/im mod truncRem /ia i128From i32:5 } } i128From i32:4.
    immu bigInt/bi mul intFrom i32:-6 } intFrom i32:7.
    immu bigInt/bq add div /bi intFrom i32:2 } } intFrom i32:100.
    immu ratVal/ra makeRat intFrom i32:6 } intFrom i32:4.
    immu ratVal/rb div sub mul /ra ratFrom i32:2 } } ratFrom i32:1 } } ratFrom i32:2.
    immu dcVal/ch dcFromU128 u128From u64:65.
    immu l/dcVal/colon l/dcVal: dcFromU128 u128From u64:58 } } }.
    immu l/dcVal/joined dcsImplode /colon dcsExplode /colon l/dcVal: /ch /ch }.
    immu l/dcVal/pure dcsFromS sFromDcs /joined.
    and eq /ua u128From u64:42 } }
        and eq /ur u128From u64:2 } }
            and eq /ub u128New u64:0 u64:1 } }
                and eq clz /ua } u32:122 }
                    and eq wrapNeg i128From i32:5 } } i128From i32:-5 } }
                        and lt /im i128From i32:4 } }
                            and eq abs /bi } intFrom i32:42 } }
                                and eq /bq intFrom i32:79 } }
                                    and eq /rb ratFrom i32:1 } }
                                        and eq u128FromDc /ch } u128From u64:65 } }
                                            and eq byteLen sImplode /colon sExplode /colon /pure } } } len /pure } }
                                                eq bitAnd u128From u64:15 } u128From u64:6 } } u128From u64:6.
"#;
                let sl3_rep =
                    eval_sl3_inline_tests_with_seed_graph(sl3_src, &seed_graph)?;
                assert_eq!(sl3_rep.ensure_all_passed()?, 1);
                Ok(())
            })
            .context("Failed to spawn sr3_std_overloads thread")?;
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("sr3_std_overloads thread panicked"))?
    }


    #[crate::ctb_test]
    fn test_stager3_to_stagel3_lowers_dc_2608_entry_module() -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("sr3_to_sl3_dc2608_entry"))
            .stack_size(64 * 1024 * 1024)
            .spawn(|| -> Result<()> {
                let seed_graph = SeedGraphIndex::shared()?;
                let compiler =
                    Stager3VmCompiler::new_with_quota(seed_graph, 500_000_000)?;
                let entry_tokens =
                    build_stager_dcs_entry_module_for_graph_routine_dc(
                        crate::dc::DC_CONVERT_DC_STRING_TO_WASM,
                        seed_graph,
                    )?;
                let bundled =
                    bundle_dc_module_dependencies(&entry_tokens, seed_graph)?;
                let lowered = compiler.compile_tokens(&bundled)?;
                let decoded_mods = decode_modules_from_dc_tokens(&lowered)?;
                let resolver = crate::syntax::default_syntax_resolver();
                let for_wasm = bundle_dc_module_for_wasm_converter(
                    &lowered,
                    seed_graph,
                    resolver.as_ref(),
                )?;
                assert_eq!(
                    for_wasm.first().copied(),
                    Some(crate::dc::DC_BEGIN_KV_MAP),
                    "Expected leading Stage 0 KV map in bundled WASM converter input"
                );
                assert!(
                    !decoded_mods.is_empty()
                        && !lowered.contains(&crate::dc::DC_BEGIN_STAGER_MODULE),
                    "Expected at least 1 lowered pure StageL 3 module for Dc 2608"
                );
                let last_mod = decoded_mods
                    .last()
                    .context("Missing final entry module in lowered Dc 2608 bundle")?;
                let has_step = last_mod.items.iter().any(|item| {
                    matches!(item, TopDecl::Routine(r) if r.name == "step")
                });
                assert!(
                    has_step,
                    "Expected final lowered Dc 2608 entry module to define 'step'"
                );
                Ok(())
            })
            .context("Failed to spawn dc2608 StageL VM lowering test thread")?;
        handle.join().map_err(|_| {
            anyhow::anyhow!("dc2608 StageL VM lowering thread panicked")
        })?
    }

    #[crate::ctb_test]
    fn test_stager3_to_stagel3_lowers_historical_pinned_dc_2608() -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("sr3_to_sl3_dc2608_pinned"))
            .stack_size(64 * 1024 * 1024)
            .spawn(|| -> Result<()> {
                use std::rc::Rc;

                use super::eval::{
                    EvalConfig, RoutineOutcome, StageLWorkspaceVm, Value,
                };

                for (pin_id, expect_authentic_trap) in [
                    (8_589_993_361_u128, false),
                    // Commits `0c62a50a4`..`8853f856e` (`2026-11-21`, superseded
                    // in `fe9d129bf` at `l8589997484`) left `dc:260` unclosed,
                    // genuinely failing `Dc 2608` compilation at `l8589995915`.
                    (8_589_995_915_u128, true),
                    (8_589_997_484_u128, false),
                ] {
                    let pinned_sg =
                        SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                            pin_id,
                        )?;
                    let f1681_dc = super::dc_tokens::format_dc_char_opt(
                        ctb_utilities::format_id::FormatId::BootstrapStageR3ToStageL3,
                    )?;
                    let f1681_entry = build_entry_module_for_graph_routine_dc(
                        f1681_dc,
                        &pinned_sg,
                    )?;
                    let f1681_ws = validate_dc_tokens_with_seed_graph(
                        &f1681_entry,
                        &pinned_sg,
                    )?;
                    let eval_cfg = EvalConfig {
                        compute_quota: 500_000_000,
                        max_call_depth: 256,
                        max_seq_elems: 4_194_304,
                    };
                    let f1681_vm = StageLWorkspaceVm::from_validated_workspace(
                        &f1681_ws, eval_cfg,
                    )?;
                    let f1681_mod_idx = f1681_ws.modules.len() - 1;

                    let entry_tokens =
                        build_stager_dcs_entry_module_for_graph_routine_dc(
                            crate::dc::DC_CONVERT_DC_STRING_TO_WASM,
                            &pinned_sg,
                        )?;
                    let bundled = bundle_dc_module_dependencies(
                        &entry_tokens,
                        &pinned_sg,
                    )?;
                    let mut in_bytes = Vec::with_capacity(bundled.len() * 4);
                    for t in &bundled {
                        in_bytes.extend_from_slice(
                            &ctb_formats_dctf::encode_dctf(t.0),
                        );
                    }
                    let arg = Value::List(Rc::new(
                        in_bytes.into_iter().map(Value::U8).collect(),
                    ));
                    let outcome = f1681_vm.call_routine(
                        f1681_mod_idx,
                        "step",
                        vec![arg],
                    )?;
                    if expect_authentic_trap {
                        assert!(
                            matches!(outcome, RoutineOutcome::Trapped(_)),
                            "Expected authentic historic f1681 trap at l{pin_id}, got {outcome:?}"
                        );
                        continue;
                    }
                    let out_bytes: Vec<u8> = match outcome {
                        RoutineOutcome::Returned(Value::List(items)) => items
                            .iter()
                            .map(|v| match v {
                                Value::U8(b) => Ok(*b),
                                other => {
                                    bail!("Expected u8 element, got {other:?}")
                                }
                            })
                            .collect::<Result<Vec<u8>>>()?,
                        RoutineOutcome::Returned(other) => {
                            bail!(
                                "Expected u8 list from pinned f1681 at l{pin_id}, got {other:?}"
                            )
                        }
                        RoutineOutcome::Trapped(trap) => {
                            bail!("Pinned f1681 at l{pin_id} trapped: {trap}")
                        }
                    };
                    let lowered = Stager3VmCompiler::decode_tokens(&out_bytes)?;
                    let decoded_mods = decode_modules_from_dc_tokens(&lowered)?;
                    assert!(
                        !decoded_mods.is_empty()
                            && !lowered
                                .contains(&crate::dc::DC_BEGIN_STAGER_MODULE),
                        "Expected lowered pure StageL 3 modules for historical pinned Dc 2608 at l{pin_id}"
                    );
                    let last_mod = decoded_mods.last().context(
                        "Missing final entry module in lowered historical Dc 2608",
                    )?;
                    assert!(
                        last_mod.items.iter().any(|item| {
                            matches!(item, TopDecl::Routine(r) if r.name == "step")
                        }),
                        "Expected final lowered historical Dc 2608 module to define 'step' at l{pin_id}"
                    );
                }
                Ok(())
            })
            .context("Failed to spawn historical pinned dc2608 test thread")?;
        handle.join().map_err(|_| {
            anyhow::anyhow!("historical pinned dc2608 test thread panicked")
        })?
    }
}
