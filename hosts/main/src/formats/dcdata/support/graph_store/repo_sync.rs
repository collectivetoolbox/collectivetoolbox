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

//! In-memory and repository-backed System graph reconciliation, Unicode UCD compilation, and `.ctbnodes` explanation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Updates an in-memory list of `GraphNode`s against `dc_defns`, `format_defns`,
/// `known_scripts`, and `named_types_bytes`.
pub fn update_graph_in_memory(
    existing_nodes: Vec<GraphNode>,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<GraphNode>, GraphUpdateStats)> {
    update_graph_in_memory_with_provenance(
        existing_nodes,
        NodeProvenanceMap::default(),
        dc_defns,
        format_defns,
        known_scripts,
        named_types_bytes,
    )
}

/// Updates an in-memory list of `GraphNode`s against `dc_defns`, `format_defns`,
/// `known_scripts`, and `named_types_bytes`, enforcing `provenance_map` cross-ownership rules.
pub fn update_graph_in_memory_with_provenance(
    existing_nodes: Vec<GraphNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<GraphNode>, GraphUpdateStats)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(dc_defns, format_defns);
    let mut builder = GraphBuilder::from_existing_with_provenance(
        existing_nodes,
        &single_props,
        initial_labels,
        provenance_map,
    );
    let desired = compile_desired_dataset_state(
        dc_defns,
        format_defns,
        known_scripts,
        named_types_bytes,
    )?;
    builder.apply_desired_state(desired)?;
    let stats = GraphUpdateStats {
        total_nodes: builder.write_state.nodes.len(),
        nodes_appended: builder.appended_count,
        nodes_superseded: builder.superseded_count,
        nodes_retracted: builder.retracted_count,
        files_written: 0,
    };
    Ok((builder.write_state.nodes, stats))
}

pub(crate) fn allocate_stagel_entities_in_memory(
    existing_nodes: Vec<GraphNode>,
    specs: &[(ValueSpec, String)],
) -> Result<(Vec<GraphNode>, Vec<u128>)> {
    let mut builder = allocate_stagel_entities_into_builder(existing_nodes, specs)?;
    let ids = std::mem::take(&mut builder.1);
    Ok((builder.0.write_state.nodes, ids))
}

fn allocate_stagel_entities_into_builder(
    existing_nodes: Vec<GraphNode>,
    specs: &[(ValueSpec, String)],
) -> Result<(GraphBuilder, Vec<u128>)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(&[], &[]);
    let mut builder = GraphBuilder::from_existing_with_provenance(
        existing_nodes,
        &single_props,
        initial_labels,
        NodeProvenanceMap::default(),
    );
    if specs.is_empty() {
        return Ok((builder, Vec::new()));
    }
    let ids = builder.allocate_entity_nodes(specs)?;
    Ok((builder, ids))
}

pub(crate) fn allocate_stagel_entities_in_repo(
    repo_root: &Path,
    specs: &[(ValueSpec, String)],
) -> Result<Vec<u128>> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    let outcome = execute_durable_graph_transaction_with_planner(
        repo_root,
        "csv_reconciliation",
        "stagel-entity-alloc",
        None,
        false,
        None,
        |_write_guard, baseline_nodes, _committed_pairs| {
            let (builder, ids) = allocate_stagel_entities_into_builder(
                baseline_nodes.to_vec(),
                specs,
            )?;
            let planned_items =
                builder.write_state.plan_all_appended_items(baseline_nodes)?;
            Ok((planned_items, BTreeMap::new(), ids))
        },
    )?;
    outcome.planner_payload.context(
        "Missing allocated StageL entity IDs after durable graph transaction",
    )
}

pub(crate) fn extract_manifest_created_ns_map(
    required_manifest_path: Option<&Path>,
) -> Result<Option<HashMap<u128, i128>>> {
    let Some(mpath) = required_manifest_path else {
        return Ok(None);
    };
    let bytes = std::fs::read(mpath).with_context(|| {
        format!("Failed to read required manifest {}", mpath.display())
    })?;
    let manifest: TransactionManifest = serde_json::from_slice(&bytes)
        .with_context(|| {
            format!("Failed to parse required manifest {}", mpath.display())
        })?;
    let mut map = HashMap::with_capacity(manifest.planned_items.len());
    for (idx, item) in manifest.planned_items.iter().enumerate() {
        let node = GraphNode::parse_line(
            &item.raw_line,
            &item.target_chunk,
            idx.saturating_add(1),
        )?;
        let ts = node.created_ns.with_context(|| {
            format!(
                "Required manifest {} item l{} is missing required @created_ns timestamp",
                mpath.display(),
                node.id
            )
        })?;
        map.insert(node.id, ts);
    }
    Ok(Some(map))
}

#[allow(
    clippy::too_many_arguments,
    reason = "Internal graph planner threads optional pinned manifest timestamps and staged dataset callback cohesively"
)]
fn build_updated_graph_with_extra_state_and_pinned_timestamps(
    existing_nodes: Vec<GraphNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
    pinned_created_ns_by_id: Option<HashMap<u128, i128>>,
    extra_fn: impl FnOnce(&mut DesiredDatasetState) -> Result<()>,
) -> Result<(GraphBuilder, GraphUpdateStats)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(dc_defns, format_defns);
    let mut builder = GraphBuilder::from_existing_with_provenance(
        existing_nodes,
        &single_props,
        initial_labels,
        provenance_map,
    );
    builder.write_state = builder
        .write_state
        .with_pinned_creation_timestamps(pinned_created_ns_by_id);
    let mut desired = compile_desired_dataset_state(
        dc_defns,
        format_defns,
        known_scripts,
        named_types_bytes,
    )?;
    extra_fn(&mut desired)?;
    builder.apply_desired_state(desired)?;
    let stats = GraphUpdateStats {
        total_nodes: builder.write_state.nodes.len(),
        nodes_appended: builder.appended_count,
        nodes_superseded: builder.superseded_count,
        nodes_retracted: builder.retracted_count,
        files_written: 0,
    };
    Ok((builder, stats))
}

pub(crate) fn update_graph_in_memory_with_extra_state(
    existing_nodes: Vec<GraphNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
    extra_fn: impl FnOnce(&mut DesiredDatasetState) -> Result<()>,
) -> Result<(Vec<GraphNode>, GraphUpdateStats)> {
    let (builder, stats) =
        build_updated_graph_with_extra_state_and_pinned_timestamps(
            existing_nodes,
            provenance_map,
            dc_defns,
            format_defns,
            known_scripts,
            named_types_bytes,
            None,
            extra_fn,
        )?;
    Ok((builder.write_state.nodes, stats))
}

const UNICODE_17_DERIVED_GC_REL_PATH: &str =
    "assets/data/Unicode/Unicode-17.0.0/UCD/extracted/DerivedGeneralCategory.txt";

pub(crate) fn compile_derived_general_category_bytes_into_desired_state(
    version_ident: &str,
    ucd_bytes: &[u8],
    desired: &mut DesiredDatasetState,
) -> Result<()> {
    const TOTAL_UNICODE_CODE_POINTS: usize = 1_114_112;
    const MAX_UNICODE_CODE_POINT: u32 = 0x10_FFFF;

    let content = std::str::from_utf8(ucd_bytes).with_context(|| {
        format!("DerivedGeneralCategory ({version_ident}) is not valid UTF-8")
    })?;
    let mut seen = vec![false; TOTAL_UNICODE_CODE_POINTS];
    let mut covered_count: usize = 0;
    let mut by_category: BTreeMap<String, Vec<u32>> = BTreeMap::new();

    for (line_idx, raw_line) in content.lines().enumerate() {
        let line_no = line_idx.saturating_add(1);
        // Reason for fallback: lines without '#' have no trailing comment.
        let without_comment =
            raw_line.split_once('#').map_or(raw_line, |(head, _)| head);
        let trimmed = without_comment.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (range_part, cat_part) =
            trimmed.split_once(';').with_context(|| {
                format!(
                    "DerivedGeneralCategory ({version_ident}) line {line_no}: missing ';'"
                )
            })?;
        let cat_code = cat_part.trim();
        ensure!(
            !cat_code.is_empty(),
            "DerivedGeneralCategory ({version_ident}) line {line_no}: empty category code"
        );
        let range_trimmed = range_part.trim();
        let (lo, hi) = if let Some((lo_s, hi_s)) =
            range_trimmed.split_once("..")
        {
            let lo_cp =
                u32::from_str_radix(lo_s.trim(), 16).with_context(|| {
                    format!(
                        "DerivedGeneralCategory ({version_ident}) line {line_no}: invalid start hex '{lo_s}'"
                    )
                })?;
            let hi_cp =
                u32::from_str_radix(hi_s.trim(), 16).with_context(|| {
                    format!(
                        "DerivedGeneralCategory ({version_ident}) line {line_no}: invalid end hex '{hi_s}'"
                    )
                })?;
            (lo_cp, hi_cp)
        } else {
            let cp =
                u32::from_str_radix(range_trimmed, 16).with_context(|| {
                    format!(
                        "DerivedGeneralCategory ({version_ident}) line {line_no}: invalid hex '{range_trimmed}'"
                    )
                })?;
            (cp, cp)
        };
        ensure!(
            lo <= hi && hi <= MAX_UNICODE_CODE_POINT,
            "DerivedGeneralCategory ({version_ident}) line {line_no}: out-of-order or out-of-range span {lo:04X}..{hi:04X}"
        );
        let bucket = by_category.entry(cat_code.to_string()).or_default();
        for cp in lo..=hi {
            let cp_idx = usize::try_from(cp).with_context(|| {
                format!("Code point U+{cp:04X} exceeds usize")
            })?;
            let slot = seen.get_mut(cp_idx).with_context(|| {
                format!("Code point U+{cp:04X} out of bounds")
            })?;
            ensure!(
                !*slot,
                "DerivedGeneralCategory ({version_ident}) line {line_no}: duplicate assignment for U+{cp:04X}"
            );
            *slot = true;
            covered_count = covered_count.saturating_add(1);
            bucket.push(cp);
        }
    }

    ensure!(
        covered_count == TOTAL_UNICODE_CODE_POINTS,
        "DerivedGeneralCategory ({version_ident}) covered {covered_count} code points; expected {TOTAL_UNICODE_CODE_POINTS} (0..=0x10FFFF)"
    );

    let unicode_ver_key =
        SeedEntityKey::UnicodeVersion(version_ident.to_string());
    desired.seed_entities.insert(unicode_ver_key.clone());

    for (cat_code, mut code_points) in by_category {
        code_points.sort_unstable();
        let shorthands: Vec<DcShorthand> = code_points
            .into_iter()
            .map(DcShorthand::Unicode)
            .collect();
        let spans = ForEachTargetSpan::coalesce_shorthands(&shorthands);
        let gc_key = SeedEntityKey::GeneralCategory(cat_code.clone());
        desired.seed_entities.insert(gc_key.clone());
        desired.for_each_statements.insert(
            (
                sh(DC_IS_INSTANCE_OF),
                sh(DC_THIS_ELEMENT),
                ValueSpec::SeedEntity(gc_key),
                sh(DC_TYPE_ATOM_DC),
                spans,
            ),
            (
                vec![ValueSpec::SeedEntity(unicode_ver_key.clone())],
                format!(
                    "Unicode General Category {cat_code} membership ({version_ident})"
                ),
            ),
        );
    }

    Ok(())
}

fn compile_repo_unicode_general_categories_into_desired_state(
    repo_root: &Path,
    desired: &mut DesiredDatasetState,
    pinned_input_sha256s: &mut BTreeMap<String, String>,
) -> Result<()> {
    let ucd_path = repo_root.join(UNICODE_17_DERIVED_GC_REL_PATH);
    let ucd_bytes = std::fs::read(&ucd_path).with_context(|| {
        format!("Failed to read {}", ucd_path.display())
    })?;
    pinned_input_sha256s.insert(
        UNICODE_17_DERIVED_GC_REL_PATH.to_string(),
        sha256_bytes_hex(&ucd_bytes),
    );
    compile_derived_general_category_bytes_into_desired_state(
        "Unicode-17.0.0",
        &ucd_bytes,
        desired,
    )
}

pub(super) fn plan_csv_reconciliation_items_for_repo(
    repo_root: &Path,
    existing_nodes: &[GraphNode],
    _committed_pairs: &[(
        crate::ctbnbdl::JournalRecord,
        crate::ctbnbdl::JournalRecord,
    )],
    pinned_created_ns_by_id: Option<HashMap<u128, i128>>,
) -> Result<(
    Vec<PlannedGraphItem>,
    BTreeMap<String, String>,
    Vec<GraphNode>,
    GraphUpdateStats,
)> {
    let prov_map = NodeProvenanceMap::default();

    let data_dir = repo_root.join("assets/dcdata");
    let categories_dir = data_dir.join("categories");
    let formats_dir = categories_dir.join("formats");
    let scripts_path = data_dir.join("README.scripts.csv");
    let named_types_path = data_dir.join("README-named-types.csv");

    let mut pinned_input_sha256s: BTreeMap<String, String> = BTreeMap::new();
    let mut report = ValidationReport::new();
    let scripts_bytes = std::fs::read(&scripts_path).with_context(|| {
        format!("Failed to read {}", scripts_path.display())
    })?;
    pinned_input_sha256s.insert(
        "assets/dcdata/README.scripts.csv".to_string(),
        sha256_bytes_hex(&scripts_bytes),
    );
    let known_scripts_set = crate::validation::validate_scripts_table(
        &scripts_bytes,
        "assets/dcdata/README.scripts.csv",
        &mut report,
    );
    let known_scripts: BTreeSet<String> =
        known_scripts_set.iter().cloned().collect();

    let named_types_bytes =
        std::fs::read(&named_types_path).with_context(|| {
            format!("Failed to read {}", named_types_path.display())
        })?;
    pinned_input_sha256s.insert(
        "assets/dcdata/README-named-types.csv".to_string(),
        sha256_bytes_hex(&named_types_bytes),
    );
    let known_named_types =
        crate::validation::extract_named_type_names(&named_types_bytes);

    let format_files_data =
        crate::updater::load_format_category_csvs_with_assigned_ids(
            &formats_dir,
        )?;
    for (name, bytes) in &format_files_data {
        pinned_input_sha256s.insert(
            format!("assets/dcdata/categories/formats/{name}"),
            sha256_bytes_hex(bytes),
        );
    }
    let format_files_iter: Vec<(&str, &[u8])> = format_files_data
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let mut format_defns = crate::format::validate_format_files_data(
        format_files_iter,
        &formats_dir.display().to_string(),
        Some(&known_scripts_set),
        &mut report,
    );
    let format_ids: HashSet<usize> =
        format_defns.iter().filter_map(|d| d.short_id).collect();
    let format_syntax_ids: HashSet<usize> = format_defns
        .iter()
        .filter(|d| d.syntax.is_some())
        .filter_map(|d| d.short_id)
        .collect();
    let format_registry =
        crate::syntax::build_format_validation_registry(&format_defns);

    let dc_files_data =
        crate::updater::load_dc_category_csvs_with_assigned_ids(
            &categories_dir,
        )?;
    for (name, bytes) in &dc_files_data {
        pinned_input_sha256s.insert(
            format!("assets/dcdata/categories/{name}"),
            sha256_bytes_hex(bytes),
        );
    }
    let dc_files_iter: Vec<(&str, &[u8])> = dc_files_data
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    let mut dc_defns = crate::validation::validate_dc_files_data(
        dc_files_iter,
        &categories_dir.display().to_string(),
        &format_ids,
        None,
        Some(&known_named_types),
        Some(&known_scripts_set),
        Some(&format_syntax_ids),
        Some(&format_registry),
        &mut report,
    );
    let (staged_impls, staged_raw_files) =
        crate::wat::load_staged_dc_impls(&data_dir)?;
    for (rel_path, staged_bytes) in &staged_raw_files {
        pinned_input_sha256s
            .insert(rel_path.clone(), sha256_bytes_hex(staged_bytes));
    }
    crate::validation::attach_staged_dc_impls_to_defns(
        &staged_impls,
        &mut dc_defns,
        Some(&mut format_defns),
        None,
        &mut report,
    );
    report.ensure_valid().with_context(|| {
        format!("Invalid dataset under {}", data_dir.display())
    })?;

    let (builder, stats) =
        build_updated_graph_with_extra_state_and_pinned_timestamps(
            existing_nodes.to_vec(),
            prov_map,
            &dc_defns,
            &format_defns,
            &known_scripts,
            Some(&named_types_bytes),
            pinned_created_ns_by_id,
            |desired| {
                compile_repo_unicode_general_categories_into_desired_state(
                    repo_root,
                    desired,
                    &mut pinned_input_sha256s,
                )?;
                super::repo_licenses::compile_repo_licenses_into_desired_state(
                    repo_root,
                    &dc_defns,
                    &format_defns,
                    desired,
                    &mut pinned_input_sha256s,
                )?;
                crate::support::stagel_dc_alloc::compile_repo_stagel_into_desired_state(
                    &data_dir,
                    desired,
                    &mut pinned_input_sha256s,
                )
            },
        )?;
    let planned_items =
        builder.write_state.plan_all_appended_items(existing_nodes)?;

    Ok((
        planned_items,
        pinned_input_sha256s,
        builder.write_state.nodes,
        stats,
    ))
}

/// Plans a `csv_reconciliation` transaction manifest against `repo_root` under `GraphReadGuard`
/// and writes the resulting [`TransactionManifest`] JSON to `out_path`.
pub fn plan_csv_reconciliation_manifest(
    repo_root: &Path,
    manifest_id: &str,
    out_path: &Path,
) -> Result<TransactionManifest> {
    let read_guard = GraphReadGuard::acquire(repo_root)?;
    ensure_graph_journal_clean(repo_root, &read_guard)?;
    let graph_dir = repo_root.join("assets/data/graph");
    let journal_path = repo_root.join(GRAPH_JOURNAL_REL_PATH);
    let existing_nodes = load_graph_nodes_from_dir(&graph_dir)?;
    let parsed_journal = inspect_graph_journal(&journal_path)?;

    let (planned_items, pinned_input_sha256s, updated_nodes, _stats) =
        plan_csv_reconciliation_items_for_repo(
            repo_root,
            &existing_nodes,
            &parsed_journal.committed_pairs,
            None,
        )?;

    // Reason for fallback: empty graph before first node has baseline_last_id == 0.
    let baseline_last_id = existing_nodes.last().map_or(0, |n| n.id);
    let baseline_node_count = existing_nodes.len();
    let baseline_graph_sha256 =
        compute_nodes_slice_graph_sha256(&existing_nodes);
    // Reason for fallback: empty graph after reconciliation has final_last_id == baseline_last_id.
    let final_last_id = updated_nodes.last().map_or(baseline_last_id, |n| n.id);
    let final_node_count = updated_nodes.len();
    let final_graph_sha256 = compute_nodes_slice_graph_sha256(&updated_nodes);

    let manifest = TransactionManifest {
        manifest_id: manifest_id.to_string(),
        kind: "csv_reconciliation".to_string(),
        baseline_last_id,
        baseline_node_count,
        baseline_graph_sha256,
        final_last_id,
        final_node_count,
        final_graph_sha256,
        pinned_input_sha256s,
        planned_items,
    };

    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create directory {}", parent.display())
        })?;
    }
    let json = serde_json::to_string_pretty(&manifest)
        .context("Failed to serialize reconciliation manifest JSON")?;
    std::fs::write(out_path, format!("{json}\n")).with_context(|| {
        format!("Failed to write manifest to {}", out_path.display())
    })?;

    Ok(manifest)
}

/// Loads the CSV dataset from `repo_root` and updates `assets/data/graph/*.ctbnodes`
/// using the append-only revision graph algorithm inside a durable journaled transaction.
pub fn update_system_graph(
    repo_root: &Path,
) -> Result<GraphUpdateStats> {
    update_system_graph_with_options(repo_root, None, false, None)
}

/// Same as [`update_system_graph`], with optional `required_manifest_path`,
/// `dry_run`, and [`FaultInjectionPoint`].
pub fn update_system_graph_with_options(
    repo_root: &Path,
    required_manifest_path: Option<&Path>,
    dry_run: bool,
    fault: Option<FaultInjectionPoint>,
) -> Result<GraphUpdateStats> {
    let pinned_created_ns =
        extract_manifest_created_ns_map(required_manifest_path)?;
    let outcome = execute_durable_graph_transaction_with_planner(
        repo_root,
        "csv_reconciliation",
        "csv-reconcile",
        required_manifest_path,
        dry_run,
        fault,
        |_write_guard, baseline_nodes, committed_pairs| {
            let (planned_items, pinned_input_sha256s, _updated_nodes, stats) =
                plan_csv_reconciliation_items_for_repo(
                    repo_root,
                    baseline_nodes,
                    committed_pairs,
                    pinned_created_ns,
                )?;
            Ok((planned_items, pinned_input_sha256s, stats))
        },
    )?;

    if !dry_run {
        let _ = verify_repo_committed_node_provenance(repo_root)?;
    }

    // Reason for fallback: when resuming from a pre-existing BATCH_PENDING record, planner closure is skipped and stats are populated from outcome counts.
    let mut stats = outcome.planner_payload.unwrap_or(GraphUpdateStats {
        total_nodes: outcome.total_nodes,
        nodes_appended: outcome.appended_count,
        nodes_superseded: 0,
        nodes_retracted: 0,
        files_written: outcome.files_written,
    });
    stats.total_nodes = outcome.total_nodes;
    stats.nodes_appended = outcome.appended_count;
    stats.files_written = outcome.files_written;
    Ok(stats)
}

fn populate_token_labels_from_seed_index(
    index: &crate::seed_graph::SeedGraphIndex,
    labels: &mut HashMap<DcShorthand, String>,
) {
    for (&(subj, prop), &(_, _, val_tok)) in &index.active_single_props {
        if prop == sh(DC_CANONICAL_NAME)
            && let DcShorthand::Long(str_id) = val_tok
            && let Some(name) = index.string_by_node_id.get(&str_id)
            && !name.is_empty()
        {
            labels.insert(subj, name.clone());
        }
    }
    for (&(subj, prop), &(_, _, val_tok)) in &index.active_single_props {
        if prop == sh(DC_PROGRAMMATIC_IDENTIFIER)
            && let DcShorthand::Long(str_id) = val_tok
            && let Some(ident) = index.string_by_node_id.get(&str_id)
            && !ident.is_empty()
        {
            labels.entry(subj).or_insert_with(|| ident.clone());
        }
    }
    for (&node_id, decoded) in &index.string_by_node_id {
        labels
            .insert(DcShorthand::Long(node_id), format_string_summary(decoded));
    }
    for (&node_id, val) in &index.integer_by_node_id {
        labels.insert(DcShorthand::Long(node_id), val.to_string());
    }
    for (seed_key, &seed_id) in &index.seed_entity_ids {
        labels
            .entry(DcShorthand::Long(seed_id))
            .or_insert_with(|| seed_key.comment());
    }
}

fn ensure_lazy_long_labels(
    tokens: &[DcShorthand],
    labels: &mut HashMap<DcShorthand, String>,
    index_nodes_by_id: &HashMap<u128, &GraphNode>,
    local_nodes_by_id: &HashMap<u128, &GraphNode>,
    visiting: &mut HashSet<u128>,
) {
    for &tok in tokens {
        let DcShorthand::Long(ref_id) = tok else {
            continue;
        };
        if labels.contains_key(&tok) || !visiting.insert(ref_id) {
            continue;
        }
        if let Some(&ref_node) = local_nodes_by_id
            .get(&ref_id)
            .or_else(|| index_nodes_by_id.get(&ref_id))
        {
            let computed = if let Some(decoded) =
                decode_string_value_tokens(&ref_node.tokens)
            {
                format_string_summary(&decoded)
            } else if let Some(bound) =
                NumericBoundValue::decode_tokens(&ref_node.tokens)
            {
                bound.summary_label()
            } else {
                ensure_lazy_long_labels(
                    &ref_node.tokens,
                    labels,
                    index_nodes_by_id,
                    local_nodes_by_id,
                    visiting,
                );
                format_tokens_comment_with(labels, &ref_node.tokens)
            };
            if !computed.is_empty() {
                labels.insert(tok, computed);
            }
        }
        visiting.remove(&ref_id);
    }
}

fn infer_graph_dir_for_ctbnodes_path(
    path: &Path,
) -> Option<std::path::PathBuf> {
    let parent = path.parent()?;
    if parent.file_name().and_then(|s| s.to_str()) == Some("graph") {
        return Some(parent.to_path_buf());
    }
    let grandparent = parent.parent()?;
    if grandparent.file_name().and_then(|s| s.to_str()) == Some("graph") {
        return Some(grandparent.to_path_buf());
    }
    None
}

/// Renders a `.ctbnodes` text buffer with synthesized human-readable explanation comments
/// (`l<id>: <tokens> # [@created_ns:<ts>] <explanation>`).
pub fn explain_ctbnodes_str(
    content: &str,
    file_label: &str,
    graph_dir_override: Option<&Path>,
) -> Result<String> {
    let parsed_input_nodes = load_graph_nodes_from_str(content, file_label)?;
    let max_input_id = parsed_input_nodes.iter().map(|n| n.id).max();

    let single_props = single_valued_property_set();
    let owned_dir_index = if let Some(dir) = graph_dir_override {
        let dir_nodes = load_graph_nodes_from_dir(dir)?;
        Some(
            crate::seed_graph::SeedGraphIndex::from_nodes_with_single_props(
                dir_nodes,
                &single_props,
            ),
        )
    } else {
        None
    };

    let shared_index = if owned_dir_index.is_none() {
        crate::seed_graph::SeedGraphIndex::shared().ok()
    } else {
        None
    };

    // If `shared_index` is older than `max_input_id` and no override was given, leave `owned_dir_index` None
    // unless caller used `explain_ctbnodes_file` (which passes inferred `graph_dir`).
    let _ = max_input_id;

    let active_index = owned_dir_index.as_ref().or(shared_index.map(|v| &**v));
    let mut labels = build_initial_token_labels(&[], &[]);
    let mut index_nodes_by_id: HashMap<u128, &GraphNode> = HashMap::new();
    if let Some(idx) = active_index {
        populate_token_labels_from_seed_index(idx, &mut labels);
        index_nodes_by_id.reserve(idx.nodes.len());
        for n in &idx.nodes {
            index_nodes_by_id.insert(n.id, n);
        }
    }

    let mut local_nodes_by_id: HashMap<u128, &GraphNode> =
        HashMap::with_capacity(parsed_input_nodes.len());
    for n in &parsed_input_nodes {
        labels.remove(&DcShorthand::Long(n.id));
        local_nodes_by_id.insert(n.id, n);
    }

    let mut visiting: HashSet<u128> = HashSet::new();
    let mut out = String::with_capacity(content.len().saturating_mul(2));
    for (line_idx, raw_line) in content.lines().enumerate() {
        if raw_line.trim().is_empty() {
            out.push('\n');
            continue;
        }
        let line_no = line_idx.saturating_add(1);
        let mut node = GraphNode::parse_line(raw_line, file_label, line_no)?;
        ensure_lazy_long_labels(
            &node.tokens,
            &mut labels,
            &index_nodes_by_id,
            &local_nodes_by_id,
            &mut visiting,
        );
        let explanation = format_tokens_comment_with(&labels, &node.tokens);
        if !explanation.is_empty() {
            labels
                .entry(DcShorthand::Long(node.id))
                .or_insert_with(|| explanation.clone());
            node.comment = explanation;
        }
        node.write_formatted_line(&mut out);
        out.push('\n');
    }
    Ok(out)
}

/// Reads a `.ctbnodes` file from `path` and renders it with synthesized human-readable
/// explanation comments.
pub fn explain_ctbnodes_file(
    path: &Path,
    graph_dir_override: Option<&Path>,
) -> Result<String> {
    // Reason for fallback: paths without a terminal filename component use the generic ".ctbnodes" diagnostic label.
    let file_label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(".ctbnodes");
    let content = std::fs::read_to_string(path).with_context(|| {
        format!("Failed to read .ctbnodes file {}", path.display())
    })?;
    let inferred = if graph_dir_override.is_none() {
        let parsed = load_graph_nodes_from_str(&content, file_label)?;
        let max_id = parsed.iter().map(|n| n.id).max();
        let need_repo_dir =
            match (max_id, crate::seed_graph::SeedGraphIndex::shared().ok()) {
                (Some(mid), Some(shared)) => shared
                    .system_block_most_recent_node_id()
                    .is_none_or(|wm| mid > wm),
                (_, None) => true,
                (None, Some(_)) => false,
            };
        if need_repo_dir {
            infer_graph_dir_for_ctbnodes_path(path)
        } else {
            None
        }
    } else {
        None
    };
    explain_ctbnodes_str(
        &content,
        file_label,
        graph_dir_override.or(inferred.as_deref()),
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
mod tests {
    use super::*;
    use crate::dc::DC_WILDCARD_PATTERN;
    use crate::shared::{BidiClass, GeneralCategory};
    use ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START;

    fn sample_dc_defn(short_id: usize, name: &str, desc: &str) -> DcDefn {
        DcDefn {
            dc_id: 1_114_112 + u128::try_from(short_id).unwrap(),
            short_id: Some(short_id),
            ident: Some(format!("DC_TEST_{short_id}")),
            stable_ident: false,
            title: None,
            name: name.to_string(),
            category: "semantic".to_string(),
            combining_class: 0,
            bidi_class: BidiClass::BN,
            casing_partner: None,
            general_category: GeneralCategory::NonUnicodeControl,
            script: ".Semantic".to_string(),
            is_deprecated: false,
            is_deterministic: false,
            decompositions: Vec::new(),
            aliases: vec!["test-alias".to_string()],
            formal_aliases: Vec::new(),
            cross_references: Vec::new(),
            annotations: Vec::new(),
            implies: vec!["571".to_string()],
            based_on: Vec::new(),
            os_associations: Vec::new(),
            magic_names: Vec::new(),
            syntax: Some(parse_dc_syntax(":~").unwrap()),
            closes: None,
            description: desc.to_string(),
            format: None,
            source_file: "test.csv".to_string(),
            line_number: 2,
        }
    }


    #[crate::ctb_test]
    fn test_live_system_graph_has_zero_drift() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let repo_root = crate::updater::find_repository_root()?;
        let stats = update_system_graph_with_options(
            &repo_root, None, true, None,
        )?;
        assert_eq!(
            stats.nodes_appended, 0,
            "System graph had pending appends; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.nodes_superseded, 0,
            "System graph had pending supersedes; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.nodes_retracted, 0,
            "System graph had pending retractions; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.files_written, 0,
            "System graph modified chunk files during test; run ./scripts/validate-data-tables"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_append_only_chunk_writer_and_baseline_guards() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let start_id = SYSTEM_REGION_START;
        let base_node_1 = GraphNode {
            id: start_id,
            tokens: vec![
                DcShorthand::Short(582),
                DcShorthand::Short(257),
                DcShorthand::Short(590),
            ],
            comment: "Is instance of (Enclosing document, Graph statement)"
                .to_string(),
            created_ns: None,
        };
        let base_node_2 = GraphNode {
            id: start_id.saturating_add(1),
            tokens: vec![
                DcShorthand::Short(582),
                DcShorthand::Short(257),
                DcShorthand::Short(650),
            ],
            comment: "Is instance of (Enclosing document, Document format)"
                .to_string(),
            created_ns: None,
        };

        // Initial write creates the first chunk file via O_CREAT | O_EXCL.
        let written_1 = write_graph_nodes_to_dir(
            dir.path(),
            std::slice::from_ref(&base_node_1),
        )?;
        assert_eq!(written_1, 1);

        // Appending a second node writes only the delta suffix via O_APPEND.
        let both_nodes = vec![base_node_1.clone(), base_node_2.clone()];
        let written_2 = write_graph_nodes_to_dir(dir.path(), &both_nodes)?;
        assert_eq!(written_2, 1);

        // Re-writing identical nodes is a no-op.
        let written_noop = write_graph_nodes_to_dir(dir.path(), &both_nodes)?;
        assert_eq!(written_noop, 0);

        // Attempting to truncate back to 1 node must fail cleanly.
        let rollback_err = write_graph_nodes_to_dir(
            dir.path(),
            std::slice::from_ref(&base_node_1),
        );
        assert!(
            rollback_err.is_err(),
            "Expected write_graph_nodes_to_dir to reject rollback/truncation"
        );

        // Attempting to alter tokens or comments of an already-written node must fail.
        let mut mutated_node_1 = base_node_1.clone();
        mutated_node_1.tokens = vec![
            DcShorthand::Short(582),
            DcShorthand::Short(257),
            DcShorthand::Short(1),
        ];
        let mutate_err = write_graph_nodes_to_dir(
            dir.path(),
            &[mutated_node_1.clone(), base_node_2.clone()],
        );
        assert!(
            mutate_err.is_err(),
            "Expected write_graph_nodes_to_dir to reject mutation of existing node"
        );

        // Baseline verification passes when current is a superset of baseline, and fails on rollback or token change.
        crate::ctbnbdl::verify_nodes_append_only_against_baseline(
            "test-baseline",
            std::slice::from_ref(&base_node_1),
            &both_nodes,
        )?;
        assert!(
            crate::ctbnbdl::verify_nodes_append_only_against_baseline(
                "test-baseline",
                &both_nodes,
                std::slice::from_ref(&base_node_1),
            )
            .is_err()
        );
        assert!(
            crate::ctbnbdl::verify_nodes_append_only_against_baseline(
                "test-baseline",
                &both_nodes,
                &[mutated_node_1, base_node_2],
            )
            .is_err()
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_new_ctbnodes_omit_comments_preserving_existing_and_explain_ctbnodes()
    -> Result<()> {
        let dir = tempfile::tempdir()?;
        let legacy_node = GraphNode {
            id: SYSTEM_REGION_START,
            tokens: encode_string_value_tokens("legacy_ident"),
            comment: "\"legacy_ident\"".to_string(),
            created_ns: Some(1_700_000_000_000_000_000),
        };
        write_graph_nodes_to_dir(
            dir.path(),
            std::slice::from_ref(&legacy_node),
        )?;
        let chunk_path =
            dir.path().join(format_chunk_filename(SYSTEM_REGION_START));
        let initial_chunk_text = std::fs::read_to_string(&chunk_path)?;
        assert!(initial_chunk_text.contains("\"legacy_ident\""));

        let mut ws = SystemGraphWriteState::from_nodes_and_provenance(
            std::slice::from_ref(&legacy_node),
            NodeProvenanceMap::default(),
        )
        .with_fixed_creation_timestamp_ns(1_700_000_000_000_000_999);

        let ha_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Short(296),
                sh(DC_PROGRAMMATIC_IDENTIFIER),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;
        let hv_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(ha_id),
                DcShorthand::Long(SYSTEM_REGION_START),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;

        write_graph_nodes_to_dir(dir.path(), &ws.nodes)?;
        let updated_chunk_text = std::fs::read_to_string(&chunk_path)?;
        assert!(
            updated_chunk_text.starts_with(&initial_chunk_text),
            "Existing .ctbnodes lines must retain their comments byte-for-byte!"
        );
        let lines: Vec<&str> = updated_chunk_text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(
            lines[1].ends_with("# @created_ns:1700000000000000999"),
            "Newly appended line must retain @created_ns without explanation comment, got: {}",
            lines[1]
        );
        assert!(
            lines[2].ends_with("# @created_ns:1700000000000000999"),
            "Newly appended line must retain @created_ns without explanation comment, got: {}",
            lines[2]
        );

        let explained =
            explain_ctbnodes_str(&updated_chunk_text, "test.ctbnodes", None)?;
        let explained_lines: Vec<&str> = explained.lines().collect();
        assert_eq!(explained_lines.len(), 3);
        assert!(
            explained_lines[1].contains("Has a (")
                && explained_lines[1].contains("Programmatic identifier)"),
            "Expected synthesized Has a explanation, got: {}",
            explained_lines[1]
        );
        assert!(
            explained_lines[2].contains(&format!("l{hv_id}:"))
                && explained_lines[2]
                    .contains("Programmatic identifier), \"legacy_ident\")"),
            "Expected nested explanation resolving intra-file Has a and string nodes, got: {}",
            explained_lines[2]
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_all_in_memory_allocation_paths_stamp_created_ns_and_format_ctbnodes_lines()
    -> Result<()> {
        let defn = sample_dc_defn(900, "Timestamped Dc", "Checks @created_ns");
        let scripts = BTreeSet::from([".Semantic".to_string()]);
        let (csv_nodes, csv_stats) =
            update_graph_in_memory(Vec::new(), &[defn], &[], &scripts, None)?;
        assert!(csv_stats.nodes_appended > 0);
        for node in &csv_nodes {
            assert!(
                node.created_ns.is_some(),
                "update_graph_in_memory node l{} missing created_ns",
                node.id
            );
            assert!(
                node.format_line().contains("# @created_ns:"),
                "Formatted line for l{} missing @created_ns: {}",
                node.id,
                node.format_line()
            );
        }

        let specs = vec![
            (
                ValueSpec::Direct(sh(crate::dc::DC_TYPE_ROUTINE)),
                "std/test::foo".to_string(),
            ),
            (
                ValueSpec::ValueNode {
                    tokens: vec![
                        DcShorthand::Short(2673),
                        DcShorthand::Short(900),
                    ],
                    comment: "StageL type dc/900".to_string(),
                },
                "std/test::bar".to_string(),
            ),
        ];
        let base_len = csv_nodes.len();
        let (after_stagel_nodes, allocated_ids) =
            allocate_stagel_entities_in_memory(csv_nodes, &specs)?;
        assert_eq!(allocated_ids.len(), 2);
        assert!(after_stagel_nodes.len() > base_len);
        for node in &after_stagel_nodes[base_len..] {
            assert!(
                node.created_ns.is_some(),
                "allocate_stagel_entities_in_memory node l{} missing created_ns",
                node.id
            );
        }

        let formatted_block =
            format_ctbnodes_lines(&after_stagel_nodes[base_len..]);
        let reparsed = load_graph_nodes_from_str(
            &formatted_block,
            "stagel_alloc.ctbnodes",
        )?;
        assert_eq!(reparsed, after_stagel_nodes[base_len..]);
        for line in formatted_block.lines() {
            assert!(
                line.contains("# @created_ns:"),
                "StageL entity allocation line missing @created_ns: {line}"
            );
        }

        let missing_ts_node = GraphNode {
            id: SYSTEM_REGION_START,
            tokens: vec![DcShorthand::Unicode(65)],
            comment: String::new(),
            created_ns: None,
        };
        let err = PlannedGraphItem::from_new_node(
            &missing_ts_node,
            "csv",
            None,
            Vec::new(),
            None,
            None,
            None,
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("missing required @created_ns"),
            "Unexpected error: {err}"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_compile_derived_general_category_bytes_and_in_memory_idempotency()
    -> Result<()> {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .expect("repo root");
        let ucd_path = repo_root.join(UNICODE_17_DERIVED_GC_REL_PATH);
        let ucd_bytes = std::fs::read(&ucd_path)?;

        let defn = sample_dc_defn(900, "Test character", "Initial description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, stats1) = update_graph_in_memory_with_extra_state(
            Vec::new(),
            NodeProvenanceMap::default(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
            |desired| {
                compile_derived_general_category_bytes_into_desired_state(
                    "Unicode-17.0.0",
                    &ucd_bytes,
                    desired,
                )
            },
        )?;
        assert!(stats1.nodes_appended > 60);
        assert_eq!(stats1.nodes_superseded, 0);
        assert_eq!(stats1.nodes_retracted, 0);

        // Find the `Unicode-17.0.0` (`f7` `DC_UNICODE`) entity node ID.
        let unicode_entity_ids: Vec<u128> = nodes1
            .iter()
            .filter(|n| {
                n.tokens
                    == [
                        sh(DC_IS_INSTANCE_OF),
                        sh(DC_ENCLOSING_DOCUMENT),
                        sh(DC_UNICODE),
                    ]
            })
            .map(|n| n.id)
            .collect();
        assert_eq!(unicode_entity_ids.len(), 1);
        let u17_entity_sh = DcShorthand::Long(unicode_entity_ids[0]);

        // Verify all 30 General Category `Dc 638` nodes and their `Dc 646` context edges.
        let gc_entity_ids: BTreeSet<u128> = nodes1
            .iter()
            .filter(|n| {
                n.tokens
                    == [
                        sh(DC_IS_INSTANCE_OF),
                        sh(DC_ENCLOSING_DOCUMENT),
                        sh(DC_CHARACTER_GENERAL_CATEGORY),
                    ]
            })
            .map(|n| n.id)
            .collect();
        assert_eq!(gc_entity_ids.len(), 30);

        let mut gc_for_each_ids = Vec::new();
        let mut total_covered: u128 = 0;
        let mut saw_dc_643_range = false;
        let mut saw_csv_batch_range = false;
        for node in &nodes1 {
            if let Some((verb, subj, obj, elem_type, spans)) =
                parse_for_each_statement_spans(&node.tokens)
            {
                assert_eq!(elem_type, sh(DC_TYPE_ATOM_DC));
                if verb == sh(DC_IS_INSTANCE_OF) && subj == sh(DC_THIS_ELEMENT)
                {
                    let DcShorthand::Long(cat_id) = obj else {
                        panic!("Expected Long GeneralCategory entity, got {obj}");
                    };
                    assert!(gc_entity_ids.contains(&cat_id));
                    gc_for_each_ids.push(node.id);
                    if node.tokens.contains(&sh(crate::dc::DC_VALUE_RANGE)) {
                        saw_dc_643_range = true;
                    }
                    for span in &spans {
                        total_covered += span.len_u128();
                    }
                } else if verb == sh(DC_HAS_A)
                    && subj == sh(DC_THIS_ELEMENT)
                    && obj == sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE)
                    && node.tokens.contains(&sh(crate::dc::DC_VALUE_RANGE))
                {
                    saw_csv_batch_range = true;
                }
            }
        }
        assert_eq!(gc_for_each_ids.len(), 30);
        assert_eq!(total_covered, 1_114_112);
        assert!(
            saw_dc_643_range,
            "Expected Dc 643 range compression in General Category Dc 638 nodes"
        );
        assert!(
            saw_csv_batch_range,
            "Expected Dc 643 range compression in batch CSV provenance Dc 638 nodes"
        );

        for &fe_id in &gc_for_each_ids {
            let has_ctx = nodes1.iter().any(|n| {
                n.tokens
                    == [
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(fe_id),
                        u17_entity_sh,
                    ]
            });
            assert!(
                has_ctx,
                "General Category Dc 638 node l{fe_id} missing Dc 646 InContextOf Unicode-17.0.0"
            );
        }

        // Second pass must be a strict 0-append, 0-supersede, 0-retract no-op.
        let (nodes2, stats2) = update_graph_in_memory_with_extra_state(
            nodes1.clone(),
            NodeProvenanceMap::default(),
            &[defn],
            &[],
            &scripts,
            None,
            |desired| {
                compile_derived_general_category_bytes_into_desired_state(
                    "Unicode-17.0.0",
                    &ucd_bytes,
                    desired,
                )
            },
        )?;
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(stats2.nodes_retracted, 0);
        assert_eq!(nodes2.len(), nodes1.len());
        Ok(())
    }
}
