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

//! Historical code-event watermark scanning and multi-pin WASM substitute snapshot discovery.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Returns the sorted list of non-provenance code/statement node IDs in an
/// already-ID-sorted `ordered` [`LedgerNode`] slice that can affect any
/// runnable substitute target's active closure.
#[must_use]
pub fn collect_code_event_node_ids_sorted(ordered: &[LedgerNode]) -> Vec<u128> {
    let sh_wasm_begin = sh(DC_BEGIN_WASM_PROGRAM);
    let sh_stagel_begin = sh(DC_BEGIN_MODULE);
    let sh_stager_begin = sh(DC_BEGIN_STAGER_MODULE);
    let sh_routine_begin = sh(DC_BEGIN_ROUTINE_DECL);
    let sh_anon_routine_begin = sh(DC_BEGIN_ROUTINE);
    let sh_has_a = sh(DC_HAS_A);
    let sh_has_val = sh(DC_HAS_VALUE);
    let sh_sup = sh(DC_SUPERSEDES);
    let sh_ret = sh(DC_RETRACTS);
    let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
    let sh_c_decomp = sh(DC_CANONICAL_DECOMPOSITION);
    let sh_decomp = sh(DC_DECOMPOSITION);
    let sh_s_decomp = sh(DC_SEMANTIC_DECOMPOSITION);
    let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
    let sh_fmt_desc = sh(DC_DATA_FORMAT_DESCRIPTION);
    let sh_type_conv = sh(DC_TYPE_CONVERSION);
    let sh_equiv = sh(crate::dc::DC_EQUIVALENT_REPRESENTATIONS);
    let sh_pequiv = sh(crate::dc::DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
    let sh_data_source = sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE);

    let mut code_val_ids: HashSet<u128> = HashSet::new();
    for node in ordered {
        if node.tokens.iter().any(|&t| {
            t == sh_wasm_begin
                || t == sh_stagel_begin
                || t == sh_stager_begin
                || t == sh_routine_begin
                || t == sh_anon_routine_begin
        }) {
            code_val_ids.insert(node.id);
        }
    }

    let mut prov_has_a_ids: HashSet<u128> = HashSet::new();
    let mut code_has_a_ids: HashSet<u128> = HashSet::new();
    let mut events: Vec<u128> = Vec::new();
    for node in ordered {
        if code_val_ids.contains(&node.id) {
            events.push(node.id);
            continue;
        }
        if let Some((verb, _inner_subj, obj, _list_type, _spans)) =
            parse_for_each_statement_spans(&node.tokens)
        {
            if verb == sh_has_a && obj == sh_data_source {
                prov_has_a_ids.insert(node.id);
            } else {
                events.push(node.id);
            }
            continue;
        }
        let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens)
        else {
            continue;
        };
        if verb == sh_has_a && obj == sh_data_source {
            prov_has_a_ids.insert(node.id);
            continue;
        }
        if verb == sh_has_val
            && let DcShorthand::Long(ha_id) = subj
            && prov_has_a_ids.contains(&ha_id)
        {
            continue;
        }
        let is_code_has_a = verb == sh_has_a
            && (obj == sh_c_decomp
                || obj == sh_decomp
                || obj == sh_s_decomp
                || obj == sh_prog_ident
                || obj == sh_fmt_desc
                || obj == sh_type_conv
                || obj == sh_equiv
                || obj == sh_pequiv);
        if is_code_has_a {
            code_has_a_ids.insert(node.id);
            events.push(node.id);
        } else if verb == sh_has_val
            && let DcShorthand::Long(ha_id) = subj
            && (code_has_a_ids.contains(&ha_id)
                || matches!(obj, DcShorthand::Long(vid) if code_val_ids.contains(&vid)))
        {
            code_has_a_ids.insert(ha_id);
            events.push(node.id);
        } else if verb == sh_sup
            || verb == sh_ret
            || verb == sh_in_ctx
            || verb == sh_c_decomp
            || verb == sh_decomp
            || verb == sh_s_decomp
            || verb == sh_equiv
            || verb == sh_pequiv
        {
            if verb == sh_sup
                && let DcShorthand::Long(new_id) = subj
                && let DcShorthand::Long(old_id) = obj
                && code_has_a_ids.contains(&old_id)
            {
                code_has_a_ids.insert(new_id);
            }
            events.push(node.id);
        }
    }
    events
}

/// Returns the first code-affecting node ID strictly greater than `after_node_id`
/// in an already-ID-sorted `ordered` [`LedgerNode`] slice, or `None` if no
/// subsequent code/statement events exist.
#[must_use]
pub fn first_code_event_node_id_after(
    ordered: &[LedgerNode],
    after_node_id: u128,
) -> Option<u128> {
    let events = collect_code_event_node_ids_sorted(ordered);
    let idx = events.partition_point(|&ev| ev <= after_node_id);
    events.get(idx).copied()
}

/// Discovers all runnable WebAssembly snapshots across an arbitrary slice of
/// [`LedgerNode`]s without privileging `HEAD` over historical `Dc 641` revisions.
///
/// Every revision closure present across code-touching batch watermarks in `nodes`
/// (including superseded or retracted historical implementations as well as raw
/// unowned `Dc 1927..Dc 1928` `.WASM` value nodes) is discovered once with its
/// defining node ID.
///
/// # Errors
/// Returns an error if `nodes` contains duplicate node IDs or if any target active
/// at the final watermark of `nodes` fails inspection or closure hashing.
pub fn discover_graph_wasm_substitute_snapshots(
    nodes: &[LedgerNode],
) -> Result<Vec<GraphWasmSubstituteSnapshot>> {
    discover_graph_wasm_substitute_snapshots_since(nodes, None)
}

/// Discovers runnable WebAssembly snapshots across code-touching batch watermarks
/// strictly greater than `after_watermark_node_id` (or across all watermarks when
/// `None`), avoiding reconstructing `SeedGraphIndex` prefixes for already-converted
/// historical watermarks.
///
/// # Errors
/// Returns an error if `nodes` contains duplicate node IDs or if any target active
/// at the final watermark of `nodes` fails inspection or closure hashing.
pub fn discover_graph_wasm_substitute_snapshots_since(
    nodes: &[LedgerNode],
    after_watermark_node_id: Option<u128>,
) -> Result<Vec<GraphWasmSubstituteSnapshot>> {
    discover_graph_wasm_substitute_snapshots_filtered_since(
        nodes,
        after_watermark_node_id,
        &|_| true,
    )
}

/// Like [`discover_graph_wasm_substitute_snapshots_since`], evaluating only targets
/// accepted by `include_target` and parallelizing independent watermark prefixes.
///
/// # Errors
/// Returns an error if `nodes` contains duplicate node IDs or if any matching target
/// active at the final watermark of `nodes` fails inspection or closure hashing.
pub fn discover_graph_wasm_substitute_snapshots_filtered_since(
    nodes: &[LedgerNode],
    after_watermark_node_id: Option<u128>,
    include_target: &(dyn Fn(&SystemWasmSubstituteTarget) -> bool + Sync),
) -> Result<Vec<GraphWasmSubstituteSnapshot>> {
    if nodes.is_empty() {
        return Ok(Vec::new());
    }

    let mut ordered: Vec<LedgerNode> = nodes.to_vec();
    ordered.sort_by_key(|n| n.id);
    for pair in ordered.windows(2) {
        if let [a, b] = pair {
            ensure!(
                a.id < b.id,
                "Duplicate LedgerNode ID l{} in discover_graph_wasm_substitute_snapshots",
                a.id
            );
        }
    }
    let head_id = ordered
        .last()
        .map(|n| n.id)
        .context("Non-empty ordered slice missing last node")?;
    if after_watermark_node_id.is_some_and(|prev_wm| head_id <= prev_wm) {
        return Ok(Vec::new());
    }

    // Identify code-bearing value nodes and code-touching batch watermarks in O(N).
    let sh_wasm_begin = sh(DC_BEGIN_WASM_PROGRAM);
    let sh_stagel_begin = sh(DC_BEGIN_MODULE);
    let sh_stager_begin = sh(DC_BEGIN_STAGER_MODULE);
    let sh_routine_begin = sh(DC_BEGIN_ROUTINE_DECL);
    let sh_anon_routine_begin = sh(DC_BEGIN_ROUTINE);
    let sh_has_a = sh(DC_HAS_A);
    let sh_has_val = sh(DC_HAS_VALUE);
    let sh_sup = sh(DC_SUPERSEDES);
    let sh_ret = sh(DC_RETRACTS);
    let sh_data_source = sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE);

    let mut code_val_ids: HashSet<u128> = HashSet::new();
    let mut raw_wasm_val_ids: BTreeSet<u128> = BTreeSet::new();
    for node in &ordered {
        if node.tokens.iter().any(|&t| {
            t == sh_wasm_begin
                || t == sh_stagel_begin
                || t == sh_stager_begin
                || t == sh_routine_begin
                || t == sh_anon_routine_begin
        }) {
            code_val_ids.insert(node.id);
        }
        if node.tokens.first().copied() == Some(sh_wasm_begin)
            && node.tokens.last().copied() == Some(sh(DC_END_WASM_PROGRAM))
        {
            raw_wasm_val_ids.insert(node.id);
        }
    }

    let mut code_has_a_ids: HashSet<u128> = HashSet::new();
    let mut code_stmt_ids: BTreeSet<u128> = BTreeSet::new();
    let mut prov_has_a_targets: HashMap<u128, Vec<u128>> = HashMap::new();
    let mut covered_by_prov: HashSet<u128> = HashSet::new();
    let mut watermarks: BTreeSet<u128> = BTreeSet::new();

    for node in &ordered {
        if let Some((verb, _inner_subj, obj, _list_type, spans)) =
            parse_for_each_statement_spans(&node.tokens)
        {
            if verb == sh_has_a && obj == sh_data_source {
                let mut targets_raw = Vec::new();
                // Reason for fallback: usize fits in u128 on all 32- and 64-bit targets.
                let max_prov_targets =
                    u128::try_from(ordered.len().max(4096))
                        .unwrap_or(u128::MAX);
                for span in &spans {
                    let _ = span
                        .expand_bounded_into(&mut targets_raw, max_prov_targets);
                }
                let targets: Vec<u128> = targets_raw
                    .into_iter()
                    .filter_map(|t| match t {
                        DcShorthand::Long(id) => Some(id),
                        _ => None,
                    })
                    .collect();
                prov_has_a_targets.insert(node.id, targets);
            }
            continue;
        }
        let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens)
        else {
            continue;
        };
        if verb == sh_has_a
            && obj == sh_data_source
            && let DcShorthand::Long(tid) = subj
        {
            prov_has_a_targets.insert(node.id, vec![tid]);
            continue;
        }
        if verb == sh_has_val
            && let DcShorthand::Long(ha_id) = subj
            && let Some(targets) = prov_has_a_targets.get(&ha_id)
        {
            let mut touches_code = false;
            for &tid in targets {
                covered_by_prov.insert(tid);
                if code_val_ids.contains(&tid) || code_stmt_ids.contains(&tid) {
                    touches_code = true;
                }
            }
            if touches_code {
                watermarks.insert(node.id);
            }
            continue;
        }
        if verb == sh_has_val
            && let DcShorthand::Long(ha_id) = subj
            && let DcShorthand::Long(val_id) = obj
        {
            raw_wasm_val_ids.remove(&val_id);
            if code_val_ids.contains(&val_id) || code_has_a_ids.contains(&ha_id)
            {
                code_has_a_ids.insert(ha_id);
                code_stmt_ids.insert(ha_id);
                code_stmt_ids.insert(node.id);
            }
        } else if verb == sh_sup
            && let DcShorthand::Long(new_id) = subj
            && let DcShorthand::Long(old_id) = obj
            && (code_stmt_ids.contains(&old_id)
                || code_stmt_ids.contains(&new_id))
        {
            if code_has_a_ids.contains(&old_id) {
                code_has_a_ids.insert(new_id);
            }
            code_stmt_ids.insert(new_id);
            code_stmt_ids.insert(node.id);
        } else if verb == sh_ret
            && let DcShorthand::Long(old_id) = obj
            && (code_stmt_ids.contains(&old_id)
                || code_val_ids.contains(&old_id))
        {
            code_stmt_ids.insert(node.id);
        }
    }

    // Also capture un-provenanced code-touching statement runs (for arbitrary non-System or synthetic slices).
    for (idx, node) in ordered.iter().enumerate() {
        if code_stmt_ids.contains(&node.id)
            && !covered_by_prov.contains(&node.id)
        {
            let next_is_unprov_stmt =
                ordered.get(idx.saturating_add(1)).is_some_and(|next| {
                    parse_statement_tokens(&next.tokens).is_some()
                        && !covered_by_prov.contains(&next.id)
                });
            if !next_is_unprov_stmt {
                watermarks.insert(node.id);
            }
        }
    }
    for &raw_id in &raw_wasm_val_ids {
        watermarks.insert(raw_id);
    }
    watermarks.insert(head_id);

    let single_props = single_valued_property_set();
    let active_watermarks: Vec<u128> = watermarks
        .into_iter()
        .filter(|&wm_id| {
            !after_watermark_node_id.is_some_and(|prev_wm| wm_id <= prev_wm)
        })
        .collect();
    if active_watermarks.is_empty() {
        return Ok(Vec::new());
    }

    // Build `head_sg` once to index all historical statement IDs, value nodes,
    // and `f229` file-path context nodes so unchanged watermarks and unchanged
    // targets can be skipped via exact delta-footprint intersection.
    let head_sg = SeedGraphIndex::from_nodes_with_single_props(
        ordered.clone(),
        &single_props,
    );
    let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
    let sh_fp_delim = sh(crate::dc::DC_FILE_PATH_DELIMITER);
    let sh_list_sep = sh(crate::dc::DC_LIST_ELEMENT_SEPARATOR);
    let sh_em3_mod_path = sh(crate::dc::DC_EM3_MODULE_PATH);
    let mut head_ctx_ids_by_fp_sig: HashMap<Vec<u32>, Vec<u128>> =
        HashMap::new();
    for &(verb, obj) in head_sg.direct_subjects_by_verb_obj.keys() {
        if verb == sh_in_ctx
            && let DcShorthand::Long(ctx_id) = obj
            && let Some(ctx_node) = head_sg.get_node(ctx_id)
        {
            let expanded = head_sg.expand_interned_string_nodes(&ctx_node.tokens);
            let is_em3_mod_path =
                expanded.first().copied() == Some(sh_em3_mod_path);
            let mut sig = Vec::new();
            for &t in &expanded {
                if t == sh_fp_delim || (is_em3_mod_path && t == sh_list_sep) {
                    sig.push(u32::from(b'/'));
                } else if let DcShorthand::Unicode(cp) = t {
                    sig.push(cp);
                }
            }
            if !sig.is_empty() {
                head_ctx_ids_by_fp_sig
                    .entry(sig)
                    .or_default()
                    .push(ctx_id);
            }
        }
    }

    let expand_subject_in_head = |tok: DcShorthand,
                                  out: &mut HashSet<DcShorthand>| {
        out.insert(tok);
        if let Some(stmt_ids) = head_sg.subject_all_stmt_ids.get(&tok) {
            for &stmt_id in stmt_ids {
                out.insert(DcShorthand::Long(stmt_id));
                if let Some(hv_list) = head_sg.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(hv_id, val_tok) in hv_list {
                        out.insert(DcShorthand::Long(hv_id));
                        if let DcShorthand::Long(val_nid) = val_tok
                            && code_val_ids.contains(&val_nid)
                        {
                            out.insert(val_tok);
                            if let Some(vnode) = head_sg.get_node(val_nid) {
                                for &inner_tok in &vnode.tokens {
                                    if matches!(inner_tok, DcShorthand::Long(id) if code_val_ids.contains(&id))
                                    {
                                        out.insert(inner_tok);
                                        if let Some(istmts) = head_sg
                                            .subject_all_stmt_ids
                                            .get(&inner_tok)
                                        {
                                            for &isid in istmts {
                                                out.insert(DcShorthand::Long(
                                                    isid,
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    let long_entrypoint_names: HashSet<&str> = HashSet::from([
        "bundleModuleForWasmConverterDcs",
        "bundleModuleDepsDcs",
        "bundleRoutineEntryForWasmDcs",
        "compileSl3DocToDcTokens",
        "compileSr3DocToDcTokens",
        "compileEm3DocToStageR3Dcs",
        "prepareDisplayFrame",
        "renderFrameToTeletypeDcs",
    ]);
    let matching_name_str_ids: HashSet<u128> = head_sg
        .string_by_node_id
        .iter()
        .filter_map(|(&nid, s)| {
            long_entrypoint_names.contains(s.as_str()).then_some(nid)
        })
        .collect();
    let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
    let sh_fmt_desc = sh(DC_DATA_FORMAT_DESCRIPTION);
    let sh_c_decomp = sh(DC_CANONICAL_DECOMPOSITION);
    let sh_decomp = sh(DC_DECOMPOSITION);
    let sh_s_decomp = sh(DC_SEMANTIC_DECOMPOSITION);
    let sh_equiv = sh(crate::dc::DC_EQUIVALENT_REPRESENTATIONS);
    let sh_pequiv = sh(crate::dc::DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS);
    let mut definable_code_subjects: HashSet<DcShorthand> = HashSet::new();
    for &cid in &code_val_ids {
        definable_code_subjects.insert(DcShorthand::Long(cid));
    }
    for ctx_list in head_ctx_ids_by_fp_sig.values() {
        for &ctx_id in ctx_list {
            definable_code_subjects.insert(DcShorthand::Long(ctx_id));
        }
    }
    let mut candidate_long_subjs: HashSet<DcShorthand> = HashSet::new();
    for node in &ordered {
        if let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens) {
            if (verb == sh_has_a
                && (obj == sh_c_decomp
                    || obj == sh_decomp
                    || obj == sh_s_decomp
                    || obj == sh_prog_ident
                    || obj == sh_fmt_desc
                    || obj == sh_equiv
                    || obj == sh_pequiv))
                || verb == sh_c_decomp
                || verb == sh_decomp
                || verb == sh_s_decomp
                || verb == sh_equiv
                || verb == sh_pequiv
            {
                definable_code_subjects.insert(subj);
                if verb == sh_equiv || verb == sh_pequiv {
                    definable_code_subjects.insert(obj);
                }
            }
            if verb == sh_has_a && obj == sh_fmt_desc {
                candidate_long_subjs.insert(subj);
            } else if verb == sh_has_a
                && obj == sh_prog_ident
                && let Some(hv_list) =
                    head_sg.has_val_stmt_ids_by_has_a.get(&node.id)
                && hv_list.iter().any(|&(_, vt)| {
                    matches!(vt, DcShorthand::Long(sid) if matching_name_str_ids.contains(&sid))
                })
            {
                candidate_long_subjs.insert(subj);
            }
        }
    }

    let subject_could_match_stage = |subj: DcShorthand| -> bool {
        let Ok(gid) = subj.to_global_id() else {
            return false;
        };
        let is_top_candidate = matches!(
            subj,
            DcShorthand::Short(_) | DcShorthand::Format(_)
        ) || candidate_long_subjs.contains(&subj);
        if !is_top_candidate {
            return false;
        }
        let dummy_sh = DcShorthand::Short(0);
        for kind in [
            SystemWasmSubstituteTargetKind::SupervisorKernel,
            SystemWasmSubstituteTargetKind::StandaloneWasm,
            SystemWasmSubstituteTargetKind::WasmConverter {
                src: dummy_sh,
                dst: dummy_sh,
            },
            SystemWasmSubstituteTargetKind::StageLConverter {
                src: dummy_sh,
                dst: dummy_sh,
            },
            SystemWasmSubstituteTargetKind::StageLRoutineBytes,
            SystemWasmSubstituteTargetKind::StageLRoutineDcs,
            SystemWasmSubstituteTargetKind::StageRConverter {
                src: dummy_sh,
                dst: dummy_sh,
            },
            SystemWasmSubstituteTargetKind::StageRRoutineBytes,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs,
            SystemWasmSubstituteTargetKind::ComputableDcDocument,
        ] {
            let probe = SystemWasmSubstituteTarget {
                subject: subj,
                global_id: gid,
                defining_node_id: 0,
                kind,
            };
            if include_target(&probe) {
                return true;
            }
        }
        false
    };

    let mut stage_discovery_watch_tokens: HashSet<DcShorthand> = HashSet::new();
    for &subj in head_sg.subject_all_stmt_ids.keys() {
        if definable_code_subjects.contains(&subj)
            && subject_could_match_stage(subj)
        {
            expand_subject_in_head(subj, &mut stage_discovery_watch_tokens);
        }
    }
    for &raw_id in &raw_wasm_val_ids {
        let probe = SystemWasmSubstituteTarget {
            subject: DcShorthand::Long(raw_id),
            global_id: raw_id,
            defining_node_id: raw_id,
            kind: SystemWasmSubstituteTargetKind::StandaloneWasmValueNode {
                node_id: raw_id,
            },
        };
        if include_target(&probe) {
            expand_subject_in_head(
                DcShorthand::Long(raw_id),
                &mut stage_discovery_watch_tokens,
            );
        }
    }

    struct CachedTargetFootprint {
        target: SystemWasmSubstituteTarget,
        rev_hex: String,
        watched_tokens: HashSet<DcShorthand>,
    }

    let delta_touches_set =
        |delta: &[LedgerNode], watch: &HashSet<DcShorthand>| -> bool {
            for n in delta {
                if raw_wasm_val_ids.contains(&n.id)
                    && watch.contains(&DcShorthand::Long(n.id))
                {
                    return true;
                }
                if let Some((verb, subj, obj)) =
                    parse_statement_tokens(&n.tokens)
                {
                    if watch.contains(&subj) {
                        return true;
                    }
                    if (verb == sh_sup
                        || verb == sh_ret
                        || verb == sh_in_ctx
                        || verb == sh_equiv
                        || verb == sh_pequiv)
                        && watch.contains(&obj)
                    {
                        return true;
                    }
                } else if let Some((verb, _, obj, _, _)) =
                    parse_for_each_statement_spans(&n.tokens)
                    && (verb != sh_has_a || obj != sh_data_source)
                {
                    return true;
                }
            }
            false
        };

    let mut ordered_wm_results: BTreeMap<
        u128,
        (bool, Vec<(SystemWasmSubstituteTarget, String)>),
    > = BTreeMap::new();
    let mut prev_prefix_end: Option<usize> = None;
    let mut prev_had_skipped_error = false;
    let mut prev_targets: BTreeMap<u128, CachedTargetFootprint> =
        BTreeMap::new();

    for &wm_id in &active_watermarks {
        let is_head = wm_id == head_id;
        let prefix_end = ordered.partition_point(|n| n.id <= wm_id);
        if let Some(prev_end) = prev_prefix_end
            && !is_head
            && !prev_had_skipped_error
        {
            let delta = ordered
                .get(prev_end..prefix_end)
                .context("Watermark delta slice out of bounds")?;
            let touches_discovery =
                delta_touches_set(delta, &stage_discovery_watch_tokens);
            let touches_any_cached = prev_targets
                .values()
                .any(|entry| delta_touches_set(delta, &entry.watched_tokens));
            if !touches_discovery && !touches_any_cached {
                let reused: Vec<(SystemWasmSubstituteTarget, String)> =
                    prev_targets
                        .values()
                        .map(|e| (e.target.clone(), e.rev_hex.clone()))
                        .collect();
                ordered_wm_results.insert(wm_id, (false, reused));
                prev_prefix_end = Some(prefix_end);
                continue;
            }
        }

        let delta_opt = prev_prefix_end
            .and_then(|prev_end| ordered.get(prev_end..prefix_end));
        let prefix_nodes = ordered
            .get(..prefix_end)
            .context("Watermark partition_point out of bounds")?
            .to_vec();
        let bundled_ids: HashSet<u128> = prefix_nodes
            .iter()
            .filter(|n| (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&n.id))
            .map(|n| n.id)
            .collect();
        let mut sg = SeedGraphIndex::from_nodes_with_single_props(
            prefix_nodes,
            &single_props,
        );
        sg.bundled_origin_node_ids = bundled_ids;
        if (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&wm_id) {
            sg.system_block_most_recent_node_id = Some(wm_id);
        }
        let sg = Arc::new(sg);
        SeedGraphIndex::register_arc(&sg);

        let targets = sg.discover_wasm_substitute_targets_inner_filtered(
            is_head,
            &|subj_gid| {
                let probe = SystemWasmSubstituteTarget {
                    subject: DcShorthand::from_global_id(subj_gid),
                    global_id: subj_gid,
                    defining_node_id: 0,
                    kind: SystemWasmSubstituteTargetKind::StageRRoutineDcs,
                };
                include_target(&probe)
            },
        )?;

        let mut next_targets: BTreeMap<u128, CachedTargetFootprint> =
            BTreeMap::new();
        let mut computed = Vec::new();
        let mut skipped_err = false;

        for target in targets {
            if !include_target(&target) {
                continue;
            }
            if !is_head
                && let Some(delta) = delta_opt
                && let Some(prev_entry) = prev_targets.get(&target.global_id)
                && prev_entry.target == target
                && !delta_touches_set(delta, &prev_entry.watched_tokens)
            {
                computed
                    .push((target.clone(), prev_entry.rev_hex.clone()));
                next_targets.insert(
                    target.global_id,
                    CachedTargetFootprint {
                        target,
                        rev_hex: prev_entry.rev_hex.clone(),
                        watched_tokens: prev_entry.watched_tokens.clone(),
                    },
                );
                continue;
            }

            let mut raw_dcs: HashSet<DcShorthand> = HashSet::new();
            let mut raw_fp_sigs: HashSet<Vec<u32>> = HashSet::new();
            let digest = match sg
                .compute_substitute_target_revision_sha256_inner(
                    &target,
                    Some((&mut raw_dcs, &mut raw_fp_sigs)),
                ) {
                Ok(d) => d,
                Err(err) if !is_head => {
                    warn_fmt!(
                        "Skipping broken historical revision of {} at watermark l{wm_id}: {err:#}",
                        target.subject
                    );
                    skipped_err = true;
                    continue;
                }
                Err(err) => return Err(err),
            };
            let mut rev_hex = String::with_capacity(64);
            for b in digest {
                use std::fmt::Write as _;
                let _ = write!(rev_hex, "{b:02x}");
            }

            for sig in &raw_fp_sigs {
                if let Some(ctx_ids) = head_ctx_ids_by_fp_sig.get(sig) {
                    for &cid in ctx_ids {
                        raw_dcs.insert(DcShorthand::Long(cid));
                    }
                }
            }
            let mut watched_tokens =
                HashSet::with_capacity(raw_dcs.len().saturating_mul(2));
            for tok in raw_dcs {
                if definable_code_subjects.contains(&tok) {
                    expand_subject_in_head(tok, &mut watched_tokens);
                }
            }

            computed.push((target.clone(), rev_hex.clone()));
            next_targets.insert(
                target.global_id,
                CachedTargetFootprint {
                    target,
                    rev_hex,
                    watched_tokens,
                },
            );
        }

        ordered_wm_results.insert(wm_id, (is_head, computed));
        prev_targets = next_targets;
        prev_had_skipped_error = skipped_err;
        prev_prefix_end = Some(prefix_end);
    }

    let all_code_events = collect_code_event_node_ids_sorted(&ordered);
    let mut by_revision_key: BTreeMap<
        (u128, u8, String),
        GraphWasmSubstituteSnapshot,
    > = BTreeMap::new();
    for (wm_id, (is_head, computed)) in ordered_wm_results {
        let next_ev_idx = all_code_events.partition_point(|&ev| ev <= wm_id);
        // Reason for fallback: when no later code-modifying statement event exists after wm_id, the snapshot remains active through head_id.
        let span_max = all_code_events
            .get(next_ev_idx)
            .map_or(head_id, |&ev| ev.saturating_sub(1))
            .max(wm_id)
            .min(head_id);
        for (target, rev_hex) in computed {
            let key = (
                target.global_id,
                target.kind.abi_kind_tag(),
                rev_hex.clone(),
            );
            if let Some(existing) = by_revision_key.get_mut(&key) {
                if is_head {
                    existing.is_head = true;
                }
                if let Some(last_span) = existing.active_pin_spans.last_mut()
                    && wm_id <= last_span.1.saturating_add(1)
                {
                    last_span.1 = last_span.1.max(span_max);
                } else {
                    existing.active_pin_spans.push((wm_id, span_max));
                }
            } else {
                by_revision_key.insert(
                    key,
                    GraphWasmSubstituteSnapshot {
                        target,
                        pin_node_id: wm_id,
                        is_head,
                        revision_sha256_hex: rev_hex,
                        active_pin_spans: vec![(wm_id, span_max)],
                    },
                );
            }
        }
    }

    let mut out: Vec<GraphWasmSubstituteSnapshot> =
        by_revision_key.into_values().collect();
    out.sort_by(|a, b| {
        a.target
            .defining_node_id
            .cmp(&b.target.defining_node_id)
            .then_with(|| a.target.global_id.cmp(&b.target.global_id))
            .then_with(|| a.pin_node_id.cmp(&b.pin_node_id))
    });
    Ok(out)
}
