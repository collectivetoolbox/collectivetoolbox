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

//! StageL/StageR `DesiredDatasetState` compilation and System-graph WASM/StageL boundary validation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

pub(super) fn decode_dctf_to_shorthands(bytes: &[u8]) -> Result<Vec<DcShorthand>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tail = bytes.get(pos..).context("DcTF slice out of bounds")?;
        let (cp, used) = crate::dctf::decode_dctf_buf(tail)
            .with_context(|| format!("Invalid DcTF at byte {pos}"))?;
        out.push(DcShorthand::from_global_id(cp));
        pos = pos.checked_add(used).context("DcTF offset overflow")?;
    }
    Ok(out)
}

fn format_type_shorthands_at(
    toks: &[DcShorthand],
    pos: usize,
) -> Result<(String, usize)> {
    let cur = *toks.get(pos).context("Unexpected end of type Token Dcs")?;
    let next = pos.checked_add(1).context("Type index overflow")?;
    match cur {
        DcShorthand::Format(1424) => Ok((String::from("b"), next)),
        DcShorthand::Format(203) => Ok((String::from("u8"), next)),
        DcShorthand::Format(208) => Ok((String::from("i32"), next)),
        DcShorthand::Format(207) => Ok((String::from("u32"), next)),
        DcShorthand::Format(210) => Ok((String::from("i64"), next)),
        DcShorthand::Format(209) => Ok((String::from("u64"), next)),
        DcShorthand::Format(212) => Ok((String::from("i128"), next)),
        DcShorthand::Format(211) => Ok((String::from("u128"), next)),
        DcShorthand::Format(199) => Ok((String::from("int"), next)),
        DcShorthand::Format(345) => Ok((String::from("rat"), next)),
        DcShorthand::Format(484) => Ok((String::from("s"), next)),
        DcShorthand::Format(1425) => Ok((String::from("void"), next)),
        DcShorthand::Format(1426) => Ok((String::from("never"), next)),
        DcShorthand::Short(640) => Ok((String::from("dc"), next)),
        DcShorthand::Short(264) => Ok((String::from("dcs"), next)),
        DcShorthand::Short(2676) => Ok((String::from("error"), next)),
        DcShorthand::Short(2677) => Ok((String::from("view"), next)),
        DcShorthand::Short(2678) => Ok((String::from("cursor"), next)),
        DcShorthand::Short(2576) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("l/{inner}"), p2))
        }
        DcShorthand::Short(2577) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("buf/{inner}"), p2))
        }
        DcShorthand::Short(2674) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("option/{inner}"), p2))
        }
        DcShorthand::Short(2675) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("result/{inner}"), p2))
        }
        DcShorthand::Short(2673 | 2679) => {
            let target = *toks
                .get(next)
                .context("Missing target Dc after struct/nominal type tag")?;
            let p2 = next.checked_add(1).context("Type index overflow")?;
            Ok((format!("dc/{target}"), p2))
        }
        DcShorthand::Short(2672) => {
            // `2672 310 262 275 263 [t0 (312 ti)*] 311`
            let mut cur_p = pos.checked_add(5).context("Tuple header overflow")?;
            let mut elems = Vec::new();
            while let Some(&t) = toks.get(cur_p) {
                if t == DcShorthand::Short(311) {
                    let end_p = cur_p.checked_add(1).context("Tuple end overflow")?;
                    if elems.is_empty() {
                        return Ok((String::from("tup: }"), end_p));
                    }
                    return Ok((format!("tup: {} }}", elems.join(" ")), end_p));
                }
                if !elems.is_empty() && t == DcShorthand::Short(312) {
                    cur_p = cur_p.checked_add(1).context("Tuple sep overflow")?;
                }
                let (es, next_p) = format_type_shorthands_at(toks, cur_p)?;
                elems.push(es);
                cur_p = next_p;
            }
            bail!("Unclosed tuple type Token Dc sequence")
        }
        other => bail!("Unsupported type shorthand {other} in class_tokens"),
    }
}

pub(crate) fn class_value_spec_from_shorthands(
    shorthands: Vec<DcShorthand>,
) -> Result<ValueSpec> {
    if shorthands.len() == 1
        && let Some(&only) = shorthands.first()
    {
        Ok(ValueSpec::Direct(only))
    } else {
        let (disp, _) = format_type_shorthands_at(&shorthands, 0)?;
        Ok(ValueSpec::ValueNode {
            tokens: shorthands,
            comment: format!("StageL type {disp}"),
        })
    }
}

/// Compiles `files` into `desired` by delegating to the transpiled in-graph
/// `std/formats/stager/graph::compileValidatedWorkspaceArtifacts` implementation.
pub(crate) fn compile_stagel_files_into_desired_state(
    files: &[DiscoveredStagelFile],
    desired: &mut DesiredDatasetState,
) -> Result<()> {
    compile_stagel_files_into_desired_state_with_options(files, desired, true)
}

fn compile_stagel_files_into_desired_state_with_options(
    files: &[DiscoveredStagelFile],
    desired: &mut DesiredDatasetState,
    run_inline_tests: bool,
) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    if run_inline_tests {
        let _workspace = parse_validate_and_test_stagel_files(files)?;
    }
    let artifacts = compile_artifacts_via_bridge(files)?;

    for art in artifacts.iter() {
        ensure!(
            art.len() == 11,
            "Expected 11-slot artifact from bridgeCompileArtifacts, found {}",
            art.len()
        );
        let subj_shs = decode_dctf_to_shorthands(
            art.first().context("Missing slot 0")?.as_ref(),
        )?;
        let subj_sh = *subj_shs.first().context("Empty subject Dc slot")?;
        let ns_key = String::from_utf8(
            art.get(1).context("Missing slot 1")?.to_vec(),
        )?;
        let fp_shorthands = decode_dctf_to_shorthands(
            art.get(2).context("Missing slot 2")?.as_ref(),
        )?;
        let item_name = String::from_utf8(
            art.get(3).context("Missing slot 3")?.to_vec(),
        )?;
        let label = String::from_utf8(
            art.get(4).context("Missing slot 4")?.to_vec(),
        )?;
        let flags = *art
            .get(5)
            .and_then(|s| s.first())
            .context("Missing flags byte in slot 5")?;
        let is_pub = (flags & 1) != 0;
        let pub_dc_syntax = (flags & 2) != 0;
        let is_routine = (flags & 4) != 0;
        let has_doc = (flags & 8) != 0;
        let has_suite = (flags & 16) != 0;
        let is_stagel_internal = (flags & 32) != 0;
        let is_type_member = (flags & 64) != 0;

        let class_shorthands = decode_dctf_to_shorthands(
            art.get(6).context("Missing slot 6")?.as_ref(),
        )?;
        let doc_text = String::from_utf8(
            art.get(7).context("Missing slot 7")?.to_vec(),
        )?;
        let pred_shs = decode_dctf_to_shorthands(
            art.get(8).context("Missing slot 8")?.as_ref(),
        )?;
        let decomp_pred_sh = *pred_shs.first().context("Empty decomp pred slot")?;
        let decomp_shorthands = decode_dctf_to_shorthands(
            art.get(9).context("Missing slot 9")?.as_ref(),
        )?;
        let suite_bytes = art.get(10).context("Missing slot 10")?.as_ref();

        if is_type_member {
            let DcShorthand::Long(entity_id) = subj_sh else {
                bail!("Expected Long entity ID for {label}, found {subj_sh}");
            };
            let parent_type_sh = *fp_shorthands
                .first()
                .context("Empty parent type Dc slot for type member")?;
            let class_spec = class_value_spec_from_shorthands(class_shorthands)?;
            desired
                .allocated_entities
                .insert(entity_id, (class_spec, label.clone()));

            let prop_key = (subj_sh, sh(DC_PROGRAMMATIC_IDENTIFIER));
            desired.single_properties.insert(
                prop_key,
                (
                    make_string_value_spec(&item_name),
                    format!(
                        "{subj_sh} StageR member {item_name:?} of {parent_type_sh}"
                    ),
                ),
            );
            desired.single_property_contexts.insert(
                (prop_key, ValueSpec::Direct(parent_type_sh)),
                format!("In context of ({parent_type_sh})"),
            );

            if has_doc {
                desired.single_properties.insert(
                    (subj_sh, sh(DC_DESCRIPTION)),
                    (
                        make_string_value_spec(&doc_text),
                        format!("{subj_sh} description ({label})"),
                    ),
                );
            }
            continue;
        }

        let ns_ctx_spec = ValueSpec::ValueNode {
            tokens: fp_shorthands,
            comment: format!("EM3 Module Path {ns_key:?}"),
        };

        if !pub_dc_syntax {
            let DcShorthand::Long(entity_id) = subj_sh else {
                bail!("Expected Long entity ID for {label}, found {subj_sh}");
            };
            let class_spec = class_value_spec_from_shorthands(class_shorthands)?;
            desired
                .allocated_entities
                .insert(entity_id, (class_spec, label.clone()));

            if is_pub {
                let prop_key = (subj_sh, sh(DC_PROGRAMMATIC_IDENTIFIER));
                desired.single_properties.insert(
                    prop_key,
                    (
                        make_string_value_spec(&item_name),
                        format!(
                            "{subj_sh} StageL export {item_name:?} in {ns_key}"
                        ),
                    ),
                );
                desired.single_property_contexts.insert(
                    (prop_key, ns_ctx_spec.clone()),
                    format!("In context of ({ns_key})"),
                );
            } else {
                let kind_label = if is_routine { "routine" } else { "item" };
                let prop_key = (subj_sh, sh(DC_PROGRAMMATIC_IDENTIFIER));
                desired.single_properties.insert(
                    prop_key,
                    (
                        make_string_value_spec(&item_name),
                        format!(
                            "{subj_sh} StageL private {kind_label} {item_name:?}"
                        ),
                    ),
                );
                desired.direct_statements.insert(
                    (sh(DC_IS_ASSOCIATED_WITH), subj_sh, ns_ctx_spec),
                    format!("{subj_sh} associated with module ({ns_key})"),
                );
            }

            if has_doc {
                desired.single_properties.insert(
                    (subj_sh, sh(DC_DESCRIPTION)),
                    (
                        make_string_value_spec(&doc_text),
                        format!("{subj_sh} description ({label})"),
                    ),
                );
            }
        }

        if is_stagel_internal {
            desired.direct_statements.insert(
                (
                    sh(DC_IS_MEMBER_OF),
                    subj_sh,
                    ValueSpec::Direct(sh(DC_STAGE_L_INTERNAL_ITEM)),
                ),
                format!("{subj_sh} StageL internal item ({label})"),
            );
        }

        if is_routine && has_suite {
            let suite_shorthands = decode_dctf_to_shorthands(suite_bytes)?;
            let suite_spec = ValueSpec::ValueNode {
                tokens: suite_shorthands,
                comment: format!("StageL 3 test suite {label}"),
            };
            desired.multi_properties.insert(
                (subj_sh, sh(DC_ROUTINE_TEST_SUITE), suite_spec),
                format!("{subj_sh} routine test suite ({label})"),
            );
        }

        let body_comment = if is_routine {
            format!("StageL 3 routine {label}")
        } else {
            format!("StageL 3 Token-Dc {label}")
        };
        let body_spec = ValueSpec::ValueNode {
            tokens: decomp_shorthands,
            comment: body_comment,
        };
        desired.multi_properties.insert(
            (subj_sh, decomp_pred_sh, body_spec),
            format!("{subj_sh} StageL 3 decomposition ({label})"),
        );
    }

    Ok(())
}

/// Emits standalone `@converts(<src> <dst>)` routine entities (`Dc 280 "Built-in type identifier: Routine"`)
/// and their `Dc 595 "Data format or type description"` `[Dc 302 "Type conversion" <src> <dst>]`
/// and `.WASM` / Token-Dc decompositions into `desired`.
pub(crate) fn compile_standalone_staged_impls_into_desired_state(
    staged_impls: &[crate::wat::StagedDcImpl],
    desired: &mut DesiredDatasetState,
) -> Result<()> {
    for staged in staged_impls {
        let (DcShorthand::Long(entity_id), Some((src_sh, dst_sh))) =
            (staged.target, staged.converts)
        else {
            continue;
        };
        if let Some((existing_spec, prev_label)) =
            desired.allocated_entities.get(&entity_id)
            && *existing_spec != ValueSpec::Direct(sh(DC_TYPE_ROUTINE))
        {
            bail!(
                "Entity ID l{entity_id} in {} conflicts with '{prev_label}'",
                staged.rel_path
            );
        }
        let label =
            format!("{} (@converts {src_sh} -> {dst_sh})", staged.rel_path);
        desired.allocated_entities.insert(
            entity_id,
            (ValueSpec::Direct(sh(DC_TYPE_ROUTINE)), label.clone()),
        );

        let subj_sh = DcShorthand::Long(entity_id);
        let fmt_expr = FormatExpr::Convert(
            Box::new(FormatExpr::Dc(src_sh)),
            Box::new(FormatExpr::Dc(dst_sh)),
        );
        desired.single_properties.insert(
            (subj_sh, sh(DC_DATA_FORMAT_DESCRIPTION)),
            (
                ValueSpec::FormatExprNode {
                    expr: Box::new(fmt_expr),
                    raw_comment: format!(
                        "{subj_sh} format spec {src_sh} > {dst_sh}"
                    ),
                },
                format!("Format spec ({subj_sh}: {src_sh} > {dst_sh})"),
            ),
        );

        let decomp_dc = if staged.decomp_tag == "equiv" {
            DC_CANONICAL_DECOMPOSITION
        } else {
            DC_SEMANTIC_DECOMPOSITION
        };
        let val_spec = if staged.tokens.len() == 1
            && let Some(&only) = staged.tokens.first()
        {
            ValueSpec::Direct(only)
        } else {
            ValueSpec::ValueNode {
                tokens: staged.tokens.clone(),
                comment: format!(
                    "<{}> {} ({src_sh} > {dst_sh})",
                    staged.decomp_tag, staged.rel_path
                ),
            }
        };
        if !staged.context_tokens.is_empty() {
            let ctx_spec = if staged.context_tokens.len() == 1
                && let Some(&only_ctx) = staged.context_tokens.first()
            {
                ValueSpec::Direct(only_ctx)
            } else {
                let joined: Vec<String> = staged
                    .context_tokens
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                ValueSpec::ValueNode {
                    tokens: staged.context_tokens.clone(),
                    comment: format!("context {}", joined.join(" ")),
                }
            };
            desired.multi_property_contexts.insert(
                ((subj_sh, sh(decomp_dc), val_spec.clone()), ctx_spec),
                format!("{subj_sh} <{}> context", staged.decomp_tag),
            );
        }
        desired.multi_properties.insert(
            (subj_sh, sh(decomp_dc), val_spec),
            format!("{subj_sh} <{}> ({label})", staged.decomp_tag),
        );
    }
    Ok(())
}

/// Discovers `.sl3` namespace modules and standalone `@converts(...)` converter files under
/// `data_dir`, records their SHA-256 digests in `pinned_input_sha256s`, and compiles their
/// System-graph entities and decompositions into `desired`.
pub(crate) fn compile_repo_stagel_into_desired_state(
    data_dir: &Path,
    desired: &mut DesiredDatasetState,
    pinned_input_sha256s: &mut BTreeMap<String, String>,
) -> Result<()> {
    let (staged_impls, _) = crate::wat::load_staged_dc_impls(data_dir)?;
    compile_standalone_staged_impls_into_desired_state(&staged_impls, desired)?;
    let files = discover_stagel_namespace_files(data_dir)?;
    for f in &files {
        pinned_input_sha256s.insert(
            f.repo_rel_path.clone(),
            crate::graph_store::sha256_bytes_hex(&f.raw_bytes),
        );
    }
    compile_stagel_files_into_desired_state(&files, desired)
}

/// Convenience helper for in-memory tests: runs StageL `: @dc` allocation + full CSV/StageL
/// graph reconciliation in memory.
pub fn reconcile_stagel_and_csv_in_memory(
    existing_nodes: Vec<GraphNode>,
    files: &mut [DiscoveredStagelFile],
    dc_defns: &[crate::dc_def::DcDefn],
    format_defns: &[crate::dc_def::DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<GraphNode>, StagelAllocStats, GraphUpdateStats)> {
    let base_count = existing_nodes.len();
    let (after_alloc_nodes, alloc_stats) =
        assign_stagel_dc_ids_in_memory(existing_nodes, files)?;
    let alloc_appended = after_alloc_nodes.len().saturating_sub(base_count);
    let (final_nodes, mut graph_stats) =
        crate::graph_store::update_graph_in_memory_with_extra_state(
            after_alloc_nodes,
            crate::graph_store::NodeProvenanceMap::default(),
            dc_defns,
            format_defns,
            known_scripts,
            named_types_bytes,
            |desired| {
                compile_stagel_files_into_desired_state_with_options(
                    files, desired, false,
                )
            },
        )?;
    graph_stats.nodes_appended =
        graph_stats.nodes_appended.saturating_add(alloc_appended);
    Ok((final_nodes, alloc_stats, graph_stats))
}

/// Validates Gate 4 `.WASM` System-graph boundaries and lossless StageL Token-Dc roundtrips
/// across `index`, given the set of allowed Stage 0 `.wat` targets (`stage0_targets`).
pub fn validate_system_graph_wasm_and_stagel_boundaries(
    index: &SeedGraphIndex,
    stage0_targets: &HashSet<DcShorthand>,
    source_path_label: &str,
    report: &mut ValidationReport,
) {
    let sh_begin_wasm = sh(DC_BEGIN_WASM_PROGRAM);
    let sh_in_ctx = sh(DC_IN_CONTEXT_OF);

    let mut stagel_roundtrip_by_node: BTreeMap<
        u128,
        (Vec<DcShorthand>, &[DcShorthand]),
    > = BTreeMap::new();

    for prop_dc in [
        DC_CANONICAL_DECOMPOSITION,
        DC_DECOMPOSITION,
        DC_SEMANTIC_DECOMPOSITION,
    ] {
        let prop_sh = sh(prop_dc);
        let mut keys: Vec<(DcShorthand, DcShorthand)> = index
            .multi_props_by_subj_prop
            .keys()
            .filter(|&&(_, p)| p == prop_sh)
            .copied()
            .collect();
        keys.sort_unstable();

        for (subj, _) in keys {
            for entry in index.get_multi_properties(subj, prop_sh) {
                let DcShorthand::Long(val_node_id) = entry.value else {
                    continue;
                };
                let Some(val_node) = index.get_active_node(val_node_id) else {
                    continue;
                };

                // 1. Gate 4 `.WASM` boundary check: `.WASM` (`Dc 1927` / `wasm_routine`)
                // may ONLY appear on Stage 0 `.wat` targets (never on `Long(_)` Stage 1/2
                // entities or non-Stage-0 Dcs).
                let is_wasm = val_node.tokens.first() == Some(&sh_begin_wasm)
                    || index
                        .tokens_are_wasm_helper_or_definition(&val_node.tokens);
                let is_stagel =
                    index.tokens_are_stagel_item_or_module(&val_node.tokens);
                if (is_wasm || is_stagel)
                    && matches!(subj, DcShorthand::Format(_))
                    && !index.is_transformation_format_subject(subj)
                {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("Format implementation"),
                        format!(
                            "System-graph Format Dc {subj} owns an executable decomposition (l{val_node_id}), but direct implementations on formats are restricted to document transformations (.Formats:transformation)"
                        ),
                        Some(
                            "Implement non-transformation format converters as separate verbs or document transformations referencing the format",
                        ),
                    );
                }
                if is_wasm && !stage0_targets.contains(&subj) {
                    let ctxs = index.get_direct_objects(
                        sh_in_ctx,
                        DcShorthand::Long(entry.has_a_id),
                    );
                    report.add_error(
                        source_path_label,
                        None,
                        Some("WASM boundary"),
                        format!(
                            "System-graph subject {subj} (contexts: {ctxs:?}) owns a .WASM decomposition (l{val_node_id}), but .WASM in the System graph is restricted to Stage 0 bootstrap/stage1/*.wat targets"
                        ),
                        Some("Emit Stage 1 and Stage 2 implementations as lossless StageL/StageR Token Dcs rather than compiled .WASM"),
                    );
                }

                if is_stagel {
                    let entry_slot = stagel_roundtrip_by_node
                        .entry(val_node_id)
                        .or_insert_with(|| {
                            (Vec::new(), val_node.tokens.as_slice())
                        });
                    if !entry_slot.0.contains(&subj) {
                        entry_slot.0.push(subj);
                    }
                }
            }
        }
    }

    let stagel_roundtrip_items: Vec<(u128, Vec<DcShorthand>, &[DcShorthand])> =
        stagel_roundtrip_by_node
            .into_iter()
            .map(|(nid, (subjs, toks))| (nid, subjs, toks))
            .collect();

    // 2. StageL/StageR Token-Dc lossless roundtrip check via transpiled stager_host_bridge.
    match parallel_map_slice(
        &stagel_roundtrip_items,
        |(val_node_id, subjs, tokens)| -> Option<(Vec<DcShorthand>, u128, String)> {
            let expanded = index.expand_interned_string_nodes(tokens);
            let roundtrip_res: Result<()> = (|| {
                let mut chars = Vec::with_capacity(expanded.len());
                let mut dctf =
                    Vec::with_capacity(expanded.len().saturating_mul(4));
                for t in expanded {
                    let gid = t.to_global_id().with_context(|| {
                        format!("Invalid DcShorthand {t}")
                    })?;
                    chars.push(DcChar::from_u128(gid));
                    dctf.extend_from_slice(&crate::dctf::encode_dctf(gid));
                }
                let stripped =
                    crate::stagel3::dc_tokens::strip_comment_frames(&chars);
                if let Some(first) = stripped.first().copied() {
                    let u = first.to_u128();
                    let (ok, out) = if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginModule,
                    ) {
                        stager_host_bridge::format_module_dc_tokens(
                            &dctf, false, false,
                        )
                    } else if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginStagerModule,
                    ) {
                        stager_host_bridge::format_module_dc_tokens(
                            &dctf, true, false,
                        )
                    } else if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginRoutine,
                    ) {
                        stager_host_bridge::format_routine_decomp_dc_tokens(
                            &dctf, b"__anon", true, false, &[], false,
                        )
                    } else {
                        let is_sr =
                            stager_host_bridge::top_decl_uses_stager(&dctf)?;
                        stager_host_bridge::format_top_decl_dc_tokens(
                            &dctf, is_sr,
                        )
                    };
                    ensure!(ok, "{}", String::from_utf8_lossy(&out));
                    Ok(())
                } else {
                    bail!("Empty StageL/StageR Token-Dc decomposition node");
                }
            })();
            roundtrip_res
                .err()
                .map(|e| (subjs.clone(), *val_node_id, format!("{e:#}")))
        },
    ) {
        Ok(outcomes) => {
            for (subjs, val_node_id, err_msg) in outcomes.into_iter().flatten()
            {
                for subj in subjs {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("StageL Token-Dc"),
                        format!(
                            "StageL/StageR Token-Dc decomposition l{val_node_id} on {subj} failed lossless .sl3/.sr3 roundtrip: {err_msg}"
                        ),
                        Some("Re-run validate-data-tables --write to regenerate valid StageL/StageR Token Dcs"),
                    );
                }
            }
        }
        Err(err) => {
            report.add_error(
                source_path_label,
                None,
                Some("StageL Token-Dc"),
                format!("Parallel StageL Token-Dc roundtrip worker failed: {err:#}"),
                None,
            );
        }
    }

    let suite_prop_sh = sh(DC_ROUTINE_TEST_SUITE);
    let mut suite_keys: Vec<(DcShorthand, DcShorthand)> = index
        .multi_props_by_subj_prop
        .keys()
        .filter(|&&(_, p)| p == suite_prop_sh)
        .copied()
        .collect();
    suite_keys.sort_unstable();
    let mut suite_by_node: BTreeMap<u128, (Vec<DcShorthand>, &[DcShorthand])> =
        BTreeMap::new();
    for (subj, _) in suite_keys {
        for entry in index.get_multi_properties(subj, suite_prop_sh) {
            let DcShorthand::Long(val_node_id) = entry.value else {
                continue;
            };
            let Some(val_node) = index.get_active_node(val_node_id) else {
                continue;
            };
            let slot = suite_by_node
                .entry(val_node_id)
                .or_insert_with(|| (Vec::new(), val_node.tokens.as_slice()));
            if !slot.0.contains(&subj) {
                slot.0.push(subj);
            }
        }
    }
    let suite_items: Vec<(u128, Vec<DcShorthand>, &[DcShorthand])> =
        suite_by_node
            .into_iter()
            .map(|(nid, (subjs, toks))| (nid, subjs, toks))
            .collect();
    match parallel_map_slice(
        &suite_items,
        |(val_node_id, subjs, tokens)| -> Option<(Vec<DcShorthand>, u128, String)> {
            let expanded = index.expand_interned_string_nodes(tokens);
            let suite_res: Result<()> = (|| {
                let mut dctf =
                    Vec::with_capacity(expanded.len().saturating_mul(4));
                for t in expanded {
                    let gid = t
                        .to_global_id()
                        .with_context(|| format!("Invalid DcShorthand {t}"))?;
                    dctf.extend_from_slice(&crate::dctf::encode_dctf(gid));
                }
                let (ok, reenc) =
                    stager_host_bridge::roundtrip_test_suite_dc_tokens(&dctf);
                ensure!(ok, "{}", String::from_utf8_lossy(&reenc));
                Ok(())
            })();
            suite_res
                .err()
                .map(|e| (subjs.clone(), *val_node_id, format!("{e:#}")))
        },
    ) {
        Ok(outcomes) => {
            for (subjs, val_node_id, err_msg) in outcomes.into_iter().flatten()
            {
                for subj in subjs {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("StageL Test Suite"),
                        format!(
                            "Routine test suite l{val_node_id} on {subj} failed Token-Dc decode: {err_msg}"
                        ),
                        Some("Re-run validate-data-tables --write to regenerate valid Dc 1942 routine test suites"),
                    );
                }
            }
        }
        Err(err) => {
            report.add_error(
                source_path_label,
                None,
                Some("StageL Test Suite"),
                format!("Parallel StageL test-suite worker failed: {err:#}"),
                None,
            );
        }
    }
}

/// Validates all StageL 3 namespace files under `data_src_dir` and checks System-graph
/// Validates all `.sl3` files under `data_src_dir/{stage_1_impls,impls}` and verifies
/// Gate 4 `.WASM` / StageL Token-Dc invariants against `repo_root/assets/data/graph`.
pub fn validate_stagel_and_system_graph_in_repo(
    repo_root: &Path,
    data_src_dir: &Path,
    known_dc_ids: &HashSet<u32>,
    known_format_ids: &HashSet<usize>,
    format_registry: Option<&crate::syntax::FormatValidationRegistry>,
    report: &mut ValidationReport,
) {
    validate_stagel_and_system_graph_in_repo_with_options(
        repo_root,
        data_src_dir,
        known_dc_ids,
        known_format_ids,
        format_registry,
        true,
        report,
    );
}

/// Validates all `.sl3` files under `data_src_dir/{stage_1_impls,impls}`, optionally
/// verifying on-disk `repo_root/assets/data/graph/*.ctbnodes` synchronization (`check_graph_sync`).
pub fn validate_stagel_and_system_graph_in_repo_with_options(
    repo_root: &Path,
    data_src_dir: &Path,
    known_dc_ids: &HashSet<u32>,
    known_format_ids: &HashSet<usize>,
    format_registry: Option<&crate::syntax::FormatValidationRegistry>,
    check_graph_sync: bool,
    report: &mut ValidationReport,
) {
    let files = match discover_stagel_namespace_files(data_src_dir) {
        Ok(f) => f,
        Err(err) => {
            report.add_error(
                &data_src_dir.display().to_string(),
                None,
                Some("StageL"),
                format!("Failed to discover StageL namespace modules: {err:#}"),
                Some("Check file extensions and directory layout in stage_1_impls/ and impls/"),
            );
            return;
        }
    };

    if let Err(err) = parse_validate_and_test_stagel_files(&files) {
        report.add_error(
            &data_src_dir.display().to_string(),
            None,
            Some("StageL"),
            format!("StageL namespace validation or inline test failed: {err:#}"),
            Some("Fix syntax, type, PSR-4 path, or inline test errors in .sl3 files"),
        );
        return;
    }

    match scan_unassigned_via_bridge(&files, false) {
        Ok(unassigned) => {
            for site in unassigned {
                // Reason for fallback: site.file_idx was constructed from files indices.
                let path_label = files
                    .get(site.file_idx)
                    .map_or("stage_1_impls", |f| f.repo_rel_path.as_str());
                report.add_error(
                    path_label,
                    Some(site.one_based_line),
                    Some("@dc"),
                    format!(
                        "StageL top-level declaration '{}' is missing ': @dc l<id>'",
                        site.label
                    ),
                    Some("Run ./scripts/validate-data-tables to allocate a permanent System-block Dc"),
                );
            }
        }
        Err(err) => {
            report.add_error(
                &data_src_dir.display().to_string(),
                None,
                Some("@dc"),
                format!(
                    "Invalid StageL ': @dc' / 'pub dc/' assignment: {err:#}"
                ),
                Some(
                    "Ensure every ': @dc' ID is unique and in the System block",
                ),
            );
        }
    }

    // Verify `pub dc/<short_or_format>` targets exist in CSV definitions.
    for f in &files {
        for (idx, line) in f.source.lines().enumerate() {
            let Some(after_pub_dc) = line.strip_prefix("pub dc/") else {
                continue;
            };
            let Some(sh_word) = after_pub_dc.split_whitespace().next() else {
                continue;
            };
            let Ok(dc) = parse_dc_shorthand(sh_word) else {
                continue;
            };
            let one_based = idx.saturating_add(1);
            match DcShorthand::from_global_id(dc.to_u128()) {
                DcShorthand::Short(sid) if !known_dc_ids.contains(&sid) => {
                    report.add_error(
                        &f.repo_rel_path,
                        Some(one_based),
                        Some("pub dc"),
                        format!("'pub dc/{sid}' targets unknown Short Dc {sid}"),
                        Some("Define the target Short Dc in categories/*.csv"),
                    );
                }
                DcShorthand::Format(fid) => {
                    if !known_format_ids.contains(&fid) {
                        report.add_error(
                            &f.repo_rel_path,
                            Some(one_based),
                            Some("pub dc"),
                            format!(
                                "'pub dc/f{fid}' targets unknown Format Dc f{fid}"
                            ),
                            Some(
                                "Define the target Format Dc in categories/formats/*.csv",
                            ),
                        );
                    } else if let Some(reg) = format_registry
                        && !reg.is_transformation_format(fid)
                    {
                        report.add_error(
                            &f.repo_rel_path,
                            Some(one_based),
                            Some("pub dc"),
                            format!(
                                "'pub dc/f{fid}' cannot attach an implementation directly to non-transformation format f{fid}"
                            ),
                            Some(
                                "Only document transformations (.Formats:transformation) may own direct implementations; implement format converters as verbs/transformations referencing the format instead",
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    if !check_graph_sync {
        return;
    }

    let graph_dir = repo_root.join("assets/data/graph");
    if !graph_dir.is_dir() {
        return;
    }
    let Ok(nodes) = load_graph_nodes_from_dir(&graph_dir) else {
        return;
    };
    let single_props = single_valued_property_set();
    let index =
        SeedGraphIndex::from_nodes_with_single_props(nodes, &single_props);

    // Verify every assigned `: @dc l<id>` in `.sl3` / `.sr3` exists as an active entity in `assets/data/graph`.
    for f in &files {
        for (idx, line) in f.source.lines().enumerate() {
            let Some(raw_id) = line.trim().strip_prefix(": @dc l") else {
                continue;
            };
            let Ok(entity_id) = raw_id.parse::<u128>() else {
                continue;
            };
            if index.get_entity_class(entity_id).is_none() {
                report.add_error(
                    &f.repo_rel_path,
                    Some(idx.saturating_add(1)),
                    Some("@dc"),
                    format!(
                        "StageL entity ': @dc l{entity_id}' does not exist as an active entity node in assets/data/graph/*.ctbnodes"
                    ),
                    Some("Run ./scripts/validate-data-tables to reconcile the System graph"),
                );
            }
        }
    }

    let mut stage0_targets = HashSet::new();
    if let Ok((staged_impls, _)) =
        crate::wat::load_staged_dc_impls(data_src_dir)
    {
        for imp in staged_impls {
            if let DcShorthand::Long(entity_id) = imp.target
                && imp.converts.is_some()
                && index.get_entity_class(entity_id)
                    != Some(sh(DC_TYPE_ROUTINE))
            {
                report.add_error(
                    &imp.rel_path,
                    None,
                    Some("@dc"),
                    format!(
                        "Standalone converter '@dc l{entity_id}' does not exist as an active Routine (Dc 280) entity node in assets/data/graph/*.ctbnodes"
                    ),
                    Some("Run ./scripts/validate-data-tables to reconcile the System graph"),
                );
            }
            if imp.stage == ImplStage::Stage0 {
                stage0_targets.insert(imp.target);
            }
        }
    }
    validate_system_graph_wasm_and_stagel_boundaries(
        &index,
        &stage0_targets,
        "assets/data/graph",
        report,
    );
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
mod tests {
    use super::*;
    use crate::dc::{DC_SUPERSEDES, DC_WASM_START};
    use crate::global_graph_layout::SYSTEM_REGION_START;
    use crate::graph_store::encode_statement_tokens;
    use crate::stagel3::ast::{RoutineDecl, TopDecl};
    use crate::stagel3::dc_tokens::{
        decode_anon_routine_from_dc_tokens_at_line, format_top_decl_to_sl3,
    };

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


    #[crate::ctb_test]
    fn test_gate4_wasm_boundary_validator_rejects_stage1_wasm() {
        let single_props = single_valued_property_set();
        let entity_id = SYSTEM_REGION_START;
        let wasm_val_id = SYSTEM_REGION_START + 1;
        let has_a_id = SYSTEM_REGION_START + 2;
        let has_val_id = SYSTEM_REGION_START + 3;
        let nodes = vec![
            GraphNode {
                id: entity_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_IS_INSTANCE_OF),
                    sh(crate::dc::DC_ENCLOSING_DOCUMENT),
                    sh(DC_TYPE_ROUTINE),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: wasm_val_id,
                tokens: vec![
                    sh(DC_BEGIN_WASM_PROGRAM),
                    sh(DC_WASM_START),
                    sh(crate::dc::DC_END_WASM_PROGRAM),
                ],
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: has_a_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_HAS_A),
                    DcShorthand::Long(entity_id),
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: has_val_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_HAS_VALUE),
                    DcShorthand::Long(has_a_id),
                    DcShorthand::Long(wasm_val_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let index =
            SeedGraphIndex::from_nodes_with_single_props(nodes, &single_props);
        let mut report = ValidationReport::new();
        validate_system_graph_wasm_and_stagel_boundaries(
            &index,
            &HashSet::new(),
            "test-graph",
            &mut report,
        );
        assert!(report.has_errors());
        assert!(report.format_report().contains("WASM boundary"));
    }


    #[crate::ctb_test]
    fn test_format_implementation_linter_rejects_non_transformation_formats()
    -> Result<()> {
        // Verify `pub dc/f1681` on a `.Formats:transformation` entry passes, whereas
        // attaching an implementation to a non-transformation format (`f656`, `.Formats:programming`) fails.
        let sg = SeedGraphIndex::shared()?;
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1680)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1681)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1683)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1684)
        ));
        assert!(
            !sg.is_transformation_format_subject(crate::DcShorthand::Format(
                656
            ))
        );
        assert!(
            !sg.is_transformation_format_subject(crate::DcShorthand::Format(0))
        );

        // Reconciling a Stage 1 `pub dc/f1681` routine against the real format CSV rows
        // must pass `validate_system_graph_wasm_and_stagel_boundaries`, while `pub dc/f656` must fail!
        let repo_root = crate::find_repository_root()?;
        let mut fmt_report = ValidationReport::default();
        let format_rows = crate::format::validate_all_format_files_from_disk(
            &repo_root.join("assets/dcdata/categories/formats"),
            None,
            &mut fmt_report,
        );
        let scripts = BTreeSet::new();

        let mut ok_files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/ok_xform.sl3",
            "ns std/ok_xform.\npub dc/f1681 v/l/u8/xform l/u8/input :: l/u8/input.\n",
        )];
        let (ok_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut ok_files,
            &[],
            &format_rows,
            &scripts,
            None,
        )?;
        let single_props = single_valued_property_set();
        let ok_index = SeedGraphIndex::from_nodes_with_single_props(
            ok_nodes,
            &single_props,
        );
        let mut ok_report = ValidationReport::default();
        let (staged_impls, _) = crate::wat::load_staged_dc_impls(
            &repo_root.join("assets/dcdata"),
        )?;
        let stage0_targets: HashSet<_> = staged_impls
            .into_iter()
            .filter(|imp| imp.stage == ImplStage::Stage0)
            .map(|imp| imp.target)
            .collect();
        validate_system_graph_wasm_and_stagel_boundaries(
            &ok_index,
            &stage0_targets,
            "in-memory",
            &mut ok_report,
        );
        assert!(
            !ok_report.has_errors(),
            "Expected transformation format f1681 implementation to pass, got: {}",
            ok_report.format_report()
        );

        let mut bad_files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/bad_fmt.sl3",
            "ns std/bad_fmt.\npub dc/f656 v/l/u8/bad l/u8/input :: l/u8/input.\n",
        )];
        let (bad_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut bad_files,
            &[],
            &format_rows,
            &scripts,
            None,
        )?;
        let bad_index = SeedGraphIndex::from_nodes_with_single_props(
            bad_nodes,
            &single_props,
        );
        let mut bad_report = ValidationReport::default();
        validate_system_graph_wasm_and_stagel_boundaries(
            &bad_index,
            &HashSet::new(),
            "in-memory",
            &mut bad_report,
        );
        assert!(bad_report.has_errors());
        assert!(
            bad_report.format_report().contains(
                "System-graph Format Dc f656 owns an executable decomposition"
            ),
            "Got: {}",
            bad_report.format_report()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_stage2_multi_stratum_reconcile_and_cross_stratum_collisions()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut ok_files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/ovl.sl3",
                concat!(
                    "ns std/ovl.\n",
                    "pub v/u32/addOne u32/x :: add /x u32:1.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage2,
                "std/ovl.sr3",
                concat!(
                    "ns std/ovl.\n",
                    "use std/ovl: addOne ::.\n",
                    "pub type u32/opaqueTag.\n",
                    "pub enum mode: :fast :safe.\n",
                    "pub v/result/u32/safeAddOne u32/x\n",
                    "    test\n",
                    "        in u32:4\n",
                    "        out result/u32:ok u32:5.\n",
                    "    result/u32:ok addOne /x.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage2,
                "app/useovl.sr3",
                concat!(
                    "ns app/useovl.\n",
                    "use std/ovl: addOne safeAddOne opaqueTag mode ::.\n",
                    "pub v/b/checkOvl\n",
                    "    test\n",
                    "        in.\n",
                    "        out true.\n",
                    "    immu u32/a addOne u32:2.\n",
                    "    immu u32/b unwrapOr safeAddOne u32:2 } u32:0.\n",
                    "    eq /a /b.\n",
                ),
            ),
        ];

        let (nodes1, alloc1, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut ok_files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 7);
        assert_eq!(alloc1.files_updated, 3);

        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1.clone(),
            &mut ok_files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(nodes1, nodes2);

        // Negative: cross-stratum `pub` collision must be rejected by graph reconciliation.
        let mut col_files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/dup.sl3",
                "ns std/dup.\npub v/u32/f u32/x :: /x.\n",
            ),
            make_mem_file(
                ImplStage::Stage2,
                "std/dup.sr3",
                "ns std/dup.\npub v/u32/f u32/x :: /x.\n",
            ),
        ];
        assert!(
            reconcile_stagel_and_csv_in_memory(
                Vec::new(),
                &mut col_files,
                &[],
                &[],
                &scripts,
                None,
            )
            .is_err(),
            "Graph reconciliation must reject cross-stratum pub routine collisions"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_anon_routine_value_node_deduplication_metadata_and_call_equivalence()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/demo/dedup.sl3",
            concat!(
                "ns std/demo/dedup.\n\n",
                "pub i32/UNIT i32:1.\n\n",
                ": Public factorial doc line 1\n",
                ": Public factorial doc line 2\n",
                "pub v/i32/factPub i32/n\n",
                "    test\n",
                "        in i32:5\n",
                "        out i32:120\n",
                "    if le /n i32:1\n",
                "        i32:1.\n",
                "    else\n",
                "        wrapMul /n factPub wrapSub /n i32:1.\n\n",
                ": Private helper factorial\n",
                "v/i32/factPriv i32/n\n",
                "    if le /n i32:1\n",
                "        i32:1.\n",
                "    else\n",
                "        wrapMul /n factPriv wrapSub /n i32:1.\n",
            ),
        )];

        let (nodes1, alloc1, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 3);

        let single_props = single_valued_property_set();
        let idx1 = SeedGraphIndex::from_nodes_with_single_props(
            nodes1.clone(),
            &single_props,
        );

        let ns_segs =
            vec!["std".to_owned(), "demo".to_owned(), "dedup".to_owned()];
        let exports = idx1.resolve_stagel_namespace_exports(&ns_segs)?;
        assert_eq!(exports.len(), 2);
        assert!(exports.contains_key("factPub"));
        assert!(!exports.contains_key("factPriv"));

        let pub_sh = exports["factPub"][0];
        let priv_sh_str = files[0]
            .source
            .lines()
            .collect::<Vec<_>>()
            .windows(2)
            .find_map(|w| {
                w[1].trim_start()
                    .starts_with("v/i32/factPriv")
                    .then(|| w[0].trim().strip_prefix(": @dc "))
                    .flatten()
            })
            .context("missing @dc on factPriv")?;
        let priv_dc =
            crate::stagel3::ast::parse_dc_shorthand(priv_sh_str)?;
        let priv_sh = DcShorthand::from_global_id(priv_dc.to_u128());

        // 1. Both routines (despite different names, doc comments, test suites, and visibility)
        //    resolve to the EXACT SAME pure `Dc 2240..2241` value node ID!
        let (val_id_pub, pub_tokens) = idx1
            .resolve_stagel_decomposition_tokens(pub_sh)?
            .context("pub decomp")?;
        let (val_id_priv, priv_tokens) = idx1
            .resolve_stagel_decomposition_tokens(priv_sh)?
            .context("priv decomp")?;
        assert_eq!(val_id_pub, val_id_priv);
        assert_eq!(pub_tokens, priv_tokens);
        assert_eq!(
            pub_tokens.first().copied(),
            Some(crate::dc::DC_BEGIN_ROUTINE)
        );
        assert!(pub_tokens.contains(&crate::dc::DC_ENCLOSING_ROUTINE));

        // 2. Verify decoupled metadata on both `pub` and `private` routines.
        let pub_meta = idx1.resolve_stagel_routine_metadata(pub_sh)?;
        assert!(pub_meta.is_pub);
        assert_eq!(pub_meta.name.as_deref(), Some("factPub"));
        assert_eq!(pub_meta.home_namespace.as_ref(), Some(&ns_segs));
        assert_eq!(
            pub_meta.description.as_deref(),
            Some("Public factorial doc line 1\nPublic factorial doc line 2")
        );
        assert!(pub_meta.test_suite_tokens.is_some());

        let priv_meta = idx1.resolve_stagel_routine_metadata(priv_sh)?;
        assert!(!priv_meta.is_pub);
        assert_eq!(priv_meta.name.as_deref(), Some("factPriv"));
        assert_eq!(priv_meta.home_namespace.as_ref(), Some(&ns_segs));
        assert_eq!(
            priv_meta.description.as_deref(),
            Some("Private helper factorial")
        );
        assert!(priv_meta.test_suite_tokens.is_none());
        assert_eq!(idx1.resolve_stagel_entity_namespace(priv_sh)?, None);

        // 3. Verify `call(R_pub, args) == call(R_priv, args) == call(V, args) == call(inline(V), args)`!
        let caller = format!(
            concat!(
                "ns app/check_eq.\n",
                "use std/demo/dedup: factPub }}.\n\n",
                "pub v/b/verifyEquiv i32/x\n",
                "    test all four invocation forms evaluate identically\n",
                "        in i32:6\n",
                "        out true\n",
                "    immu i32/a factPub /x.\n",
                "    immu i32/bVal dc/{pub_sh} /x.\n",
                "    immu i32/c dc/{priv_sh} /x.\n",
                "    immu i32/d dc/l{val_id} /x.\n",
                "    immu i32/e v/i32 i32/n }} if le /n i32:1 }} i32:1 else wrapMul /n rec wrapSub /n i32:1. }} /x.\n",
                "    and eq /a i32:720 }} and eq /a /bVal }} and eq /a /c }} and eq /a /d }} eq /a /e.\n",
            ),
            pub_sh = pub_sh,
            priv_sh = priv_sh,
            val_id = val_id_pub,
        );
        let report =
            crate::stagel3::seed_linker::eval_sr3_inline_tests_with_seed_graph(
                &caller, &idx1,
            )?;
        assert_eq!(report.ensure_all_passed()?, 1);

        // 4. Editing doc comments, name, and test cases on `factPub` leaves `val_id_pub` untouched!
        files[0].source = files[0]
            .source
            .replace("Public factorial doc line 1", "Updated doc comment")
            .replace("pub v/i32/factPub", "pub v/i32/factorialRenamed")
            .replace("factPub wrapSub", "factorialRenamed wrapSub")
            .replace(
                "in i32:5\n        out i32:120",
                "in i32:4\n        out i32:24",
            );
        files[0].raw_bytes = files[0].source.as_bytes().to_vec();
        let (nodes2, alloc2, _) = reconcile_stagel_and_csv_in_memory(
            nodes1,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        let idx2 =
            SeedGraphIndex::from_nodes_with_single_props(nodes2, &single_props);
        let (val_id_after, _) = idx2
            .resolve_stagel_decomposition_tokens(pub_sh)?
            .context("pub decomp after meta edit")?;
        assert_eq!(
            val_id_after, val_id_pub,
            "Metadata-only edits (rename, doc comment, test suite) must reuse the exact same Dc 2240..2241 routine value node"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_full_repo_stagel_reconcile_and_gate4_in_memory() -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("full_repo_stagel_reconcile"))
            .stack_size(64 * 1024 * 1024)
            .spawn(run_full_repo_stagel_reconcile_and_gate4_in_memory)?;
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("full_repo_stagel_reconcile panicked"))?
    }

    fn run_full_repo_stagel_reconcile_and_gate4_in_memory() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .context("Failed to locate repository root")?;
        let data_src_dir = manifest_dir.join("../../../../../assets/dcdata");
        let categories_dir = data_src_dir.join("categories");
        let formats_dir = categories_dir.join("formats");
        let graph_dir = repo_root.join("assets/data/graph");
        let existing_nodes = load_graph_nodes_from_dir(&graph_dir)?;
        let mut files = discover_stagel_namespace_files(&data_src_dir)?;

        let mut csv_report = ValidationReport::new();
        let scripts_bytes =
            std::fs::read(data_src_dir.join("README.scripts.csv"))?;
        let known_scripts_set = crate::validation::validate_scripts_table(
            &scripts_bytes,
            "README.scripts.csv",
            &mut csv_report,
        );
        let scripts: BTreeSet<String> =
            known_scripts_set.iter().cloned().collect();
        let named_types_bytes =
            std::fs::read(data_src_dir.join("README-named-types.csv"))?;
        let known_named_types =
            crate::validation::extract_named_type_names(&named_types_bytes);

        let format_files_data =
            crate::updater::load_format_category_csvs_with_assigned_ids(
                &formats_dir,
            )?;
        let format_files_iter: Vec<(&str, &[u8])> = format_files_data
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let fmt_records = crate::format::validate_format_files_data(
            format_files_iter,
            "formats",
            Some(&known_scripts_set),
            &mut csv_report,
        );
        let format_ids: HashSet<usize> =
            fmt_records.iter().filter_map(|d| d.short_id).collect();
        let format_syntax_ids: HashSet<usize> = fmt_records
            .iter()
            .filter(|d| d.syntax.is_some())
            .filter_map(|d| d.short_id)
            .collect();
        let format_registry =
            crate::syntax::build_format_validation_registry(&fmt_records);
        let dc_files_data =
            crate::updater::load_dc_category_csvs_with_assigned_ids(
                &categories_dir,
            )?;
        let dc_files_iter: Vec<(&str, &[u8])> = dc_files_data
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let dc_records = crate::validation::validate_dc_files_data(
            dc_files_iter,
            "categories",
            &format_ids,
            None,
            Some(&known_named_types),
            Some(&known_scripts_set),
            Some(&format_syntax_ids),
            Some(&format_registry),
            &mut csv_report,
        );
        assert!(
            !csv_report.has_errors(),
            "CSV precheck failed:\n{}",
            csv_report.format_report()
        );

        let (reconciled_nodes, alloc_stats, graph_stats) =
            reconcile_stagel_and_csv_in_memory(
                existing_nodes,
                &mut files,
                &dc_records,
                &fmt_records,
                &scripts,
                Some(&named_types_bytes),
            )?;
        println!(
            "In-memory full-repo reconcile: allocated {} new StageL entities across {} file(s); graph total={} (appended={}, superseded={}, retracted={})",
            alloc_stats.entities_allocated,
            alloc_stats.files_updated,
            graph_stats.total_nodes,
            graph_stats.nodes_appended,
            graph_stats.nodes_superseded,
            graph_stats.nodes_retracted,
        );
        // Verify second pass on reconciled_nodes + updated files is a 100% no-op!
        let (_, alloc_stats2, graph_stats2) =
            reconcile_stagel_and_csv_in_memory(
                reconciled_nodes.clone(),
                &mut files,
                &dc_records,
                &fmt_records,
                &scripts,
                Some(&named_types_bytes),
            )?;
        assert_eq!(alloc_stats2.entities_allocated, 0);
        assert_eq!(alloc_stats2.files_updated, 0);
        assert_eq!(graph_stats2.nodes_appended, 0);
        assert_eq!(graph_stats2.nodes_superseded, 0);
        assert_eq!(graph_stats2.nodes_retracted, 0);

        let single_props = single_valued_property_set();
        let idx = SeedGraphIndex::from_nodes_with_single_props(
            reconciled_nodes,
            &single_props,
        );
        let mut stage0_targets = HashSet::new();
        if let Ok((staged_impls, _)) =
            crate::wat::load_staged_dc_impls(&data_src_dir)
        {
            for imp in staged_impls {
                stage0_targets.insert(imp.target);
            }
        }
        let mut report = ValidationReport::new();
        validate_system_graph_wasm_and_stagel_boundaries(
            &idx,
            &stage0_targets,
            "in-memory-reconcile",
            &mut report,
        );
        assert!(
            !report.has_errors(),
            "Gate 4 boundary validation failed on in-memory reconciled graph:\n{}",
            report.format_report()
        );

        let f1681_dc = DcChar::from_u128(
            ctb_utilities::format_id::FormatId::BootstrapStageR3ToStageL3
                .dc_id()
                .context("Missing BootstrapStageR3ToStageL3 dc_id")?,
        );
        let f1681_entry =
            crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                f1681_dc, &idx,
            )?;
        let f1681_bundled =
            crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                &f1681_entry,
                &idx,
            )?;
        assert!(
            !crate::stagel3::dc_tokens::decode_modules_from_dc_tokens(
                &f1681_bundled
            )?
            .is_empty()
        );

        let conv2608_entry =
            crate::stagel3::seed_linker::build_stager_dcs_entry_module_for_graph_routine_dc(
                crate::dc::DC_CONVERT_DC_STRING_TO_WASM,
                &idx,
            )?;
        let conv2608_bundled =
            crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                &conv2608_entry,
                &idx,
            )?;
        assert!(
            !crate::stagel3::stager_runner::split_token_dc_modules(
                &conv2608_bundled
            )?
            .is_empty()
        );
        Ok(())
    }
}
