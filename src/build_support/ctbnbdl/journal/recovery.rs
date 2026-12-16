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

//! Pending journal crash recovery and provenance-verified `.ctbnodes` tail synthesis.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Loads all complete `.ctbnodes` nodes from `dir`, allowing at most a torn trailing line at the end
/// of the final chunk file when recovering an interrupted `BATCH_PENDING` transaction.
pub(crate) fn load_nodes_from_dir_allowing_torn_tail(
    dir: &Path,
) -> Result<(Vec<LedgerNode>, Option<(PathBuf, Vec<u8>)>)> {
    let files = list_chunk_files(dir)?;
    let mut all_nodes = Vec::new();
    let mut torn_tail: Option<(PathBuf, Vec<u8>)> = None;
    let total_files = files.len();

    for (idx, path) in files.into_iter().enumerate() {
        let is_last_file = idx.saturating_add(1) == total_files;
        let raw = fs::read(&path).with_context(|| {
            format!("Failed to read .ctbnodes chunk {}", path.display())
        })?;
        let complete_len = if is_last_file
            && !raw.is_empty()
            && raw.last() != Some(&b'\n')
        {
            let complete_len = raw
                .iter()
                .rposition(|&byte| byte == b'\n')
                .map_or(0, |last_nl| last_nl.saturating_add(1));
            let tail = raw
                .get(complete_len..)
                .context("Invalid complete prefix length in .ctbnodes chunk")?;
            torn_tail = Some((path.clone(), tail.to_vec()));
            complete_len
        } else {
            ensure!(
                raw.is_empty() || raw.last() == Some(&b'\n'),
                "CRITICAL: Non-final .ctbnodes chunk {} has an unterminated line!",
                path.display()
            );
            raw.len()
        };
        let complete_bytes = raw
            .get(..complete_len)
            .context("Invalid complete prefix length in .ctbnodes chunk")?;
        let text_to_parse =
            std::str::from_utf8(complete_bytes).with_context(|| {
                format!(
                    "CRITICAL: Invalid UTF-8 in complete .ctbnodes lines in {}",
                    path.display()
                )
            })?;

        let chunk_nodes = load_ledger_nodes_from_str(
            text_to_parse,
            &path.display().to_string(),
        )?;
        all_nodes.extend(chunk_nodes);
    }

    Ok((all_nodes, torn_tail))
}

pub(crate) fn verify_and_extract_baseline_for_pending(
    dir: &Path,
    label: &str,
    pending: &JournalRecord,
) -> Result<(Vec<LedgerNode>, usize)> {
    let (disk_nodes, torn_tail) = load_nodes_from_dir_allowing_torn_tail(dir)?;
    let baseline_count = disk_nodes
        .iter()
        .take_while(|n| n.id <= pending.baseline_last_id)
        .count();
    let baseline_nodes: Vec<LedgerNode> = disk_nodes
        .get(..baseline_count)
        .unwrap_or_default()
        .to_vec();
    let appended_nodes: &[LedgerNode] =
        disk_nodes.get(baseline_count..).unwrap_or_default();

    let actual_baseline_sha =
        compute_nodes_slice_ledger_sha256(&baseline_nodes);
    ensure!(
        actual_baseline_sha == pending.baseline_ledger_sha256,
        "CRITICAL: {label} ({}) baseline prefix (<= l{}) SHA-256 {} does not match BATCH_PENDING.baseline_ledger_sha256 {}",
        dir.display(),
        pending.baseline_last_id,
        actual_baseline_sha,
        pending.baseline_ledger_sha256
    );

    ensure!(
        appended_nodes.len() <= pending.items.len(),
        "CRITICAL: {label} ({}) has {} nodes beyond baseline l{}, exceeding BATCH_PENDING.items ({} items)",
        dir.display(),
        appended_nodes.len(),
        pending.baseline_last_id,
        pending.items.len()
    );

    for (idx, node) in appended_nodes.iter().enumerate() {
        let Some(expected_item) = pending.items.get(idx) else {
            bail!("Unexpected appended node index {idx}");
        };
        let actual_line = node.format_line();
        ensure!(
            node.id == expected_item.node_id
                && actual_line == expected_item.raw_line,
            "CRITICAL: {label} ({}) appended node at offset {idx} (l{}: {:?}) does not match BATCH_PENDING item (l{}: {:?})",
            dir.display(),
            node.id,
            actual_line,
            expected_item.node_id,
            expected_item.raw_line
        );
    }

    if let Some((torn_path, frag)) = torn_tail {
        let next_idx = appended_nodes.len();
        let Some(next_item) = pending.items.get(next_idx) else {
            bail!(
                "CRITICAL: {label} ({}) has trailing fragment {:?} after all {} BATCH_PENDING items!",
                torn_path.display(),
                frag,
                pending.items.len()
            );
        };
        let expected_full_line = format!("{}\n", next_item.raw_line);
        ensure!(
            expected_full_line.as_bytes().starts_with(&frag),
            "CRITICAL: {label} ({}) trailing fragment {:?} is not a strict byte prefix of expected item line {:?}",
            torn_path.display(),
            frag,
            expected_full_line
        );
    }

    Ok((baseline_nodes, appended_nodes.len()))
}

pub(crate) fn parse_planned_items_to_nodes(
    items: &[PlannedLedgerItem],
) -> Result<Vec<LedgerNode>> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let parsed = load_ledger_nodes_from_str(
            &format!("{}\n", item.raw_line),
            &item.target_chunk,
        )?;
        let Some(node) = parsed.into_iter().next() else {
            bail!(
                "Planned item for l{} produced no LedgerNode from raw_line {:?}",
                item.node_id,
                item.raw_line
            );
        };
        ensure!(
            node.id == item.node_id,
            "Planned item node_id l{} does not match parsed raw_line node l{}",
            item.node_id,
            node.id
        );
        out.push(node);
    }
    Ok(out)
}

pub(crate) fn append_single_node_to_ledger_dir(
    dir: &Path,
    all_nodes_through_current: &[LedgerNode],
    torn_bytes_to_keep: Option<usize>,
) -> Result<PathBuf> {
    let Some(last_node) = all_nodes_through_current.last() else {
        bail!("append_single_node_to_ledger_dir called with empty node slice");
    };
    let chunk_rel = chunk_filename_for_node_id(last_node.id);
    let Some(chunk_start_id) = parse_chunk_rel_path_start_id(&chunk_rel) else {
        bail!("Invalid chunk relative path {chunk_rel}");
    };
    // Reason for fallback: MAX_NODES_PER_CHUNK is the compile-time constant 100.
    let chunk_end_id = chunk_start_id
        .saturating_add(u128::try_from(MAX_NODES_PER_CHUNK).unwrap_or(100));

    let chunk_start_pos = all_nodes_through_current
        .iter()
        .position(|node| node.id >= chunk_start_id && node.id < chunk_end_id)
        .unwrap_or(all_nodes_through_current.len());
    let chunk_end_pos = all_nodes_through_current
        .get(chunk_start_pos..)
        .map_or(0, |tail| {
            tail.iter()
                .take_while(|node| {
                    node.id >= chunk_start_id && node.id < chunk_end_id
                })
                .count()
        })
        .saturating_add(chunk_start_pos);
    // Reason for fallback: chunk_start_pos <= chunk_end_pos <= all_nodes_through_current.len() by construction.
    let chunk_nodes = all_nodes_through_current
        .get(chunk_start_pos..chunk_end_pos)
        .unwrap_or_default();

    let content = match (torn_bytes_to_keep, chunk_nodes.split_last()) {
        (Some(keep), Some((tail_node, prefix_nodes)))
            if tail_node.id == last_node.id =>
        {
            let mut partial = format_ctbnodes_lines(prefix_nodes);
            let line = tail_node.format_line();
            let clamped = keep.min(line.len());
            // Reason for fallback: format_line() produces pure ASCII shorthand/sanitized tokens or valid prefix for fault injection; empty fallback only occurs on non-UTF-8 byte boundary.
            partial.push_str(line.get(..clamped).unwrap_or_default());
            partial
        }
        _ => format_ctbnodes_lines(chunk_nodes),
    };
    let chunk_path = dir.join(&chunk_rel);
    write_chunk_file_append_only(&chunk_path, &content)?;
    Ok(chunk_path)
}

pub(crate) fn unprotect_shadow_tail_for_append(shadow_dir: &Path, target_chunk: &str) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let chunk_path = shadow_dir.join(target_chunk);
        if chunk_path.exists() {
            let _ = fs::set_permissions(
                &chunk_path,
                fs::Permissions::from_mode(0o644),
            );
        }
    }
}

pub(crate) fn reprotect_shadow_chunks(shadow_dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(files) = list_chunk_files(shadow_dir) {
            for file in files {
                let _ = fs::set_permissions(
                    &file,
                    fs::Permissions::from_mode(0o444),
                );
            }
        }
    }
}

/// When `ledger-journal.jsonl` has no open `BATCH_PENDING` record (for example, if
/// `ledger-journal.jsonl` was reverted while kernel append-only flags preserved
/// `assets/data/graph/*.ctbnodes` and `built/graph-ledger/highwater/*.ctbnodes`),
/// checks whether `.ctbnodes` has a strictly appended suffix beyond
/// `last_committed.final_last_id` and, if so, verifies all four recovery invariants
/// before synthesizing the missing `BATCH_PENDING` record:
/// 1. The `.ctbnodes` prefix `<= last_committed.final_last_id` matches both
///    `last_committed.final_last_id` and `last_committed.final_ledger_sha256`.
/// 2. The appended `.ctbnodes` suffix has no torn line and strictly contiguous IDs.
/// 3. At least one non-empty high-water shadow ledger (`built/graph-ledger/highwater`)
///    corroborates the exact full `.ctbnodes` sequence line-for-line.
/// 4. Every appended node ID is covered by an in-graph
///    `CollectiveToolboxDcCsvSeedDatabase` provenance pair within the appended suffix.
pub(crate) fn try_synthesize_pending_for_verified_csv_tail(
    repo_root: &Path,
    parsed: &ParsedJournal,
    required_manifest_present: bool,
) -> Result<Option<JournalRecord>> {
    if parsed.open_pending.is_some() || required_manifest_present {
        return Ok(None);
    }
    let Some(last_committed) = &parsed.last_committed else {
        return Ok(None);
    };

    let graph_dir = repo_root.join("assets/data/graph");
    if !graph_dir.is_dir() {
        return Ok(None);
    }

    let (disk_nodes, torn_tail) =
        load_nodes_from_dir_allowing_torn_tail(&graph_dir)?;
    let Some(last_disk_node) = disk_nodes.last() else {
        return Ok(None);
    };
    if last_disk_node.id <= last_committed.final_last_id {
        return Ok(None);
    }

    ensure!(
        torn_tail.is_none(),
        "CRITICAL: {} has nodes beyond latest BATCH_COMMITTED (l{}) AND an unterminated trailing line, with no open BATCH_PENDING record in ledger-journal.jsonl",
        graph_dir.display(),
        last_committed.final_last_id
    );

    let baseline_count = disk_nodes
        .iter()
        .take_while(|n| n.id <= last_committed.final_last_id)
        .count();
    let baseline_nodes = disk_nodes.get(..baseline_count).context(
        "Invalid baseline prefix slice during journal tail recovery",
    )?;
    let appended_nodes = disk_nodes.get(baseline_count..).context(
        "Invalid appended suffix slice during journal tail recovery",
    )?;

    let actual_baseline_last_id = match baseline_nodes.last() {
        Some(node) => node.id,
        None => 0,
    };
    let actual_baseline_sha = compute_nodes_slice_ledger_sha256(baseline_nodes);
    ensure!(
        actual_baseline_last_id == last_committed.final_last_id
            && actual_baseline_sha == last_committed.final_ledger_sha256,
        "CRITICAL: {} prefix (<= l{}, sha256={}) does not match latest BATCH_COMMITTED ({}, final_last_id=l{}, sha256={}); refusing automatic journal recovery",
        graph_dir.display(),
        actual_baseline_last_id,
        actual_baseline_sha,
        last_committed.batch_id,
        last_committed.final_last_id,
        last_committed.final_ledger_sha256
    );

    let mut expected_id = last_committed
        .final_last_id
        .checked_add(1)
        .context("Overflow computing expected appended node ID")?;
    for node in appended_nodes {
        ensure!(
            node.id == expected_id,
            "CRITICAL: Appended .ctbnodes tail in {} has non-contiguous node ID l{} (expected l{}); refusing automatic journal recovery",
            graph_dir.display(),
            node.id,
            expected_id
        );
        expected_id = expected_id
            .checked_add(1)
            .context("Overflow advancing expected appended node ID")?;
    }

    let mut corroborated_by_shadow = false;
    for (label, shadow_dir) in highwater_shadow_dirs(repo_root) {
        if shadow_dir.is_dir() && !list_chunk_files(&shadow_dir)?.is_empty() {
            let shadow_nodes = load_ledger_nodes_from_dir_raw(&shadow_dir)
                .with_context(|| {
                    format!(
                        "Failed to load {label} from {}",
                        shadow_dir.display()
                    )
                })?;
            verify_nodes_append_only_against_baseline(
                &label,
                &shadow_nodes,
                &disk_nodes,
            )?;
            if shadow_nodes.len() == disk_nodes.len() {
                corroborated_by_shadow = true;
            }
        }
    }
    ensure!(
        corroborated_by_shadow,
        "CRITICAL: {} has {} node(s) beyond latest BATCH_COMMITTED (l{}..=l{}), but high-water shadow ledger does not corroborate the appended tail; refusing automatic journal recovery",
        graph_dir.display(),
        appended_nodes.len(),
        last_committed.final_last_id.saturating_add(1),
        last_disk_node.id
    );

    let (active_ident_to_short, _, _, _, _) =
        resolve_active_short_idents_from_nodes(&disk_nodes)?;
    let get_req = |ident: &str| -> Result<DcShorthand> {
        active_ident_to_short.get(ident).copied().with_context(|| {
            format!(
                "Missing required @ident(\"{ident}\") in system graph for CSV provenance recovery"
            )
        })
    };
    let sh_dist = get_req("DistributeStatementOverEach")?;
    let sh_has_a = get_req("HasA")?;
    let sh_this_elem = get_req("ThisElement")?;
    let sh_data_source = get_req("CollectiveToolboxSeedGraphDataSource")?;
    let sh_begin_list = get_req("BeginList")?;
    let sh_type_atom = get_req("TypeAtomDc")?;
    let sh_sep = get_req("ListElementSeparator")?;
    let sh_end_list = get_req("EndList")?;
    let sh_has_value = get_req("HasValue")?;
    let sh_csv_db = get_req("CollectiveToolboxDcCsvSeedDatabase")?;
    let opt_value_range = active_ident_to_short.get("ValueRange").copied();

    let mut claim_targets_by_id: HashMap<u128, Vec<u128>> = HashMap::new();
    for node in appended_nodes {
        let toks = node.tokens.as_slice();
        if let &[ha, DcShorthand::Long(target_id), prop] = toks
            && ha == sh_has_a
            && prop == sh_data_source
        {
            claim_targets_by_id.insert(node.id, vec![target_id]);
            continue;
        }
        if let &[dist, ha, te, prop, DcShorthand::Long(target_id)] = toks
            && dist == sh_dist
            && ha == sh_has_a
            && te == sh_this_elem
            && prop == sh_data_source
        {
            claim_targets_by_id.insert(node.id, vec![target_id]);
            continue;
        }
        if let &[
            dist,
            ha,
            te,
            prop,
            vr,
            ta,
            DcShorthand::Long(start_id),
            DcShorthand::Long(end_id),
        ] = toks
            && dist == sh_dist
            && ha == sh_has_a
            && te == sh_this_elem
            && prop == sh_data_source
            && Some(vr) == opt_value_range
            && ta == sh_type_atom
            && start_id <= end_id
            && end_id.saturating_sub(start_id) <= 1_000_000
        {
            claim_targets_by_id
                .insert(node.id, (start_id..=end_id).collect());
            continue;
        }
        if toks.len() >= 8
            && toks.get(0) == Some(&sh_dist)
            && toks.get(1) == Some(&sh_has_a)
            && toks.get(2) == Some(&sh_this_elem)
            && toks.get(3) == Some(&sh_data_source)
            && toks.get(4) == Some(&sh_begin_list)
            && toks.get(5) == Some(&sh_type_atom)
            && toks.last() == Some(&sh_end_list)
        {
            let end_idx = toks.len().saturating_sub(1);
            let mut idx = 6usize;
            let mut targets: Vec<u128> = Vec::new();
            let mut valid = true;
            while idx < end_idx {
                if Some(toks.get(idx).copied()) == opt_value_range.map(Some)
                    && toks.get(idx.saturating_add(1)) == Some(&sh_type_atom)
                    && let (
                        Some(&DcShorthand::Long(start_id)),
                        Some(&DcShorthand::Long(end_id)),
                    ) = (
                        toks.get(idx.saturating_add(2)),
                        toks.get(idx.saturating_add(3)),
                    )
                    && start_id <= end_id
                    && end_id.saturating_sub(start_id) <= 1_000_000
                {
                    targets.extend(start_id..=end_id);
                    idx = idx.saturating_add(4);
                } else if let Some(&DcShorthand::Long(target_id)) =
                    toks.get(idx)
                {
                    targets.push(target_id);
                    idx = idx.saturating_add(1);
                } else {
                    valid = false;
                    break;
                }
                if idx < end_idx {
                    if toks.get(idx) != Some(&sh_sep) {
                        valid = false;
                        break;
                    }
                    idx = idx.saturating_add(1);
                    if idx >= end_idx {
                        valid = false;
                        break;
                    }
                }
            }
            if valid && !targets.is_empty() {
                claim_targets_by_id.insert(node.id, targets);
            }
        }
    }

    let mut csv_provenanced_ids: HashSet<u128> = HashSet::new();
    for node in appended_nodes {
        if let &[hv, DcShorthand::Long(claim_id), db] = node.tokens.as_slice()
            && hv == sh_has_value
            && db == sh_csv_db
            && let Some(targets) = claim_targets_by_id.get(&claim_id)
        {
            csv_provenanced_ids.insert(claim_id);
            csv_provenanced_ids.insert(node.id);
            for &target_id in targets {
                csv_provenanced_ids.insert(target_id);
            }
        }
    }

    for node in appended_nodes {
        ensure!(
            csv_provenanced_ids.contains(&node.id),
            "CRITICAL: Appended node l{} in {} lacks verified in-graph CollectiveToolboxDcCsvSeedDatabase provenance; refusing automatic journal recovery",
            node.id,
            graph_dir.display()
        );
    }

    let final_last_id = last_disk_node.id;
    let final_ledger_sha256 = compute_nodes_slice_ledger_sha256(&disk_nodes);
    let items: Vec<PlannedLedgerItem> = appended_nodes
        .iter()
        .map(PlannedLedgerItem::from_recovered_csv_node)
        .collect();

    Ok(Some(JournalRecord {
        state: "BATCH_PENDING".to_string(),
        batch_id: format!(
            "csv-reconcile-recovered-{}-{final_last_id}",
            last_committed.final_last_id
        ),
        kind: "csv_reconciliation".to_string(),
        baseline_last_id: last_committed.final_last_id,
        baseline_ledger_sha256: last_committed.final_ledger_sha256.clone(),
        final_last_id,
        final_ledger_sha256,
        manifest_sha256: None,
        items,
        unsplit_bundles_sha256: BTreeMap::new(),
        active_bundles_sha256: BTreeMap::new(),
        history_bundles_sha256: BTreeMap::new(),
        record_sha256: String::new(),
    }))
}

/// Synthesizes a zero-item `bundle_format_refresh` `BATCH_PENDING` record when `.ctbnodes`
/// matches `last_committed` (`final_last_id` and `final_ledger_sha256`), high-water shadow
/// ledgers corroborate `.ctbnodes`, and the canonical `.ctbnbdl` encoding or layout produced by
/// the current compiler differs from `last_committed`'s recorded bundle digests or on-disk
/// `assets/data/graph-bundles/` files.
pub(crate) fn try_synthesize_pending_for_bundle_format_refresh(
    repo_root: &Path,
    parsed: &ParsedJournal,
    required_manifest_present: bool,
) -> Result<Option<JournalRecord>> {
    if parsed.open_pending.is_some() || required_manifest_present {
        return Ok(None);
    }
    let Some(last_committed) = &parsed.last_committed else {
        return Ok(None);
    };
    let graph_dir = repo_root.join("assets/data/graph");
    if !graph_dir.is_dir() {
        return Ok(None);
    }
    let actual_ledger_sha = compute_ledger_dir_sha256(&graph_dir)?;
    if actual_ledger_sha != last_committed.final_ledger_sha256 {
        return Ok(None);
    }
    let disk_nodes = load_ledger_nodes_from_dir_raw(&graph_dir)?;
    // Reason for fallback: empty ledger has last_id == 0.
    let actual_last_id = disk_nodes.last().map_or(0, |n| n.id);
    if actual_last_id != last_committed.final_last_id {
        return Ok(None);
    }

    for (label, shadow_dir) in highwater_shadow_dirs(repo_root) {
        if shadow_dir.is_dir() && !list_chunk_files(&shadow_dir)?.is_empty() {
            let shadow_nodes = load_ledger_nodes_from_dir_raw(&shadow_dir)?;
            verify_nodes_append_only_against_baseline(
                &label,
                &shadow_nodes,
                &disk_nodes,
            )?;
        }
    }

    let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&disk_nodes)?;
    let unsplit_bundles =
        encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
            &disk_nodes,
            framing,
            MAX_NODES_PER_BUNDLE,
            MAX_BYTES_PER_BUNDLE,
            None,
        )?;
    let most_recent_node_id = disk_nodes.iter().map(|n| n.id).max();
    let (active_nodes, inactive_nodes) =
        partition_active_and_inactive_nodes_with(&disk_nodes, framing);
    let active_bundles =
        encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
            &active_nodes,
            framing,
            MAX_NODES_PER_BUNDLE,
            MAX_BYTES_PER_BUNDLE,
            most_recent_node_id,
        )?;
    let inactive_bundles =
        encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
            &inactive_nodes,
            framing,
            MAX_NODES_PER_BUNDLE,
            MAX_BYTES_PER_BUNDLE,
            most_recent_node_id,
        )?;

    let mut canonical_unsplit_sha = BTreeMap::new();
    for (first_id, bytes) in &unsplit_bundles {
        canonical_unsplit_sha.insert(
            format_chunk_bundle_filename(*first_id),
            sha256_bytes_hex(bytes),
        );
    }
    let mut canonical_active_sha = BTreeMap::new();
    for (first_id, bytes) in &active_bundles {
        canonical_active_sha.insert(
            format_chunk_bundle_filename(*first_id),
            sha256_bytes_hex(bytes),
        );
    }
    let mut canonical_history_sha = BTreeMap::new();
    for (first_id, bytes) in &inactive_bundles {
        canonical_history_sha.insert(
            format_chunk_bundle_filename(*first_id),
            sha256_bytes_hex(bytes),
        );
    }

    let bundles_dir = bundles_dir_for_graph_dir(&graph_dir);
    let disk_unsplit_sha = compute_bundle_dir_sha256s(&bundles_dir)?;

    if canonical_unsplit_sha == last_committed.unsplit_bundles_sha256
        && disk_unsplit_sha == canonical_unsplit_sha
        && canonical_active_sha == last_committed.active_bundles_sha256
        && canonical_history_sha == last_committed.history_bundles_sha256
    {
        return Ok(None);
    }

    Ok(Some(JournalRecord {
        state: "BATCH_PENDING".to_string(),
        batch_id: format!(
            "bundle-format-refresh-{}-{}",
            parsed.records.len(),
            last_committed.final_last_id
        ),
        kind: "bundle_format_refresh".to_string(),
        baseline_last_id: last_committed.final_last_id,
        baseline_ledger_sha256: last_committed.final_ledger_sha256.clone(),
        final_last_id: last_committed.final_last_id,
        final_ledger_sha256: last_committed.final_ledger_sha256.clone(),
        manifest_sha256: None,
        items: Vec::new(),
        unsplit_bundles_sha256: BTreeMap::new(),
        active_bundles_sha256: BTreeMap::new(),
        history_bundles_sha256: BTreeMap::new(),
        record_sha256: String::new(),
    }))
}

/// Executes standalone recovery of any open `BATCH_PENDING` record, torn journal line, or
/// verified CSV-provenanced `.ctbnodes` tail ahead of `ledger-journal.jsonl`.
///
/// This function lives in `ctb_build_support` so it can be built and invoked via
/// `ctb-lint recover-ledger-journal` even when `ctb-formats-dcdata/build.rs` is blocked by an
/// uncommitted `BATCH_PENDING` transaction.
pub fn recover_pending_ledger_journal(
    repo_root: &Path,
    required_manifest_path: Option<&Path>,
    dry_run: bool,
) -> Result<bool> {
    let write_guard = LedgerWriteGuard::acquire_internal(repo_root, dry_run)?;
    let loaded_manifest = if let Some(mpath) = required_manifest_path {
        let bytes = fs::read(mpath).with_context(|| {
            format!("Failed to read manifest {}", mpath.display())
        })?;
        let sha = sha256_bytes_hex(&bytes);
        let manifest: TransactionManifest = serde_json::from_slice(&bytes)
            .with_context(|| {
                format!("Failed to parse manifest {}", mpath.display())
            })?;
        Some((manifest, sha))
    } else {
        None
    };
    let manifest_ref = loaded_manifest.as_ref().map(|(m, s)| (m, s.as_str()));
    recover_pending_ledger_journal_with_guard(
        &write_guard,
        repo_root,
        manifest_ref,
        dry_run,
        None,
    )
}

/// Internal recovery implementation operating under an already-held [`LedgerWriteGuard`].
pub fn recover_pending_ledger_journal_with_guard(
    write_guard: &LedgerWriteGuard,
    repo_root: &Path,
    required_manifest: Option<(&TransactionManifest, &str)>,
    dry_run: bool,
    fault: Option<FaultInjectionPoint>,
) -> Result<bool> {
    let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
    if !journal_path.exists() {
        return Ok(false);
    }

    let mut parsed = inspect_ledger_journal(&journal_path)?;
    if parsed.torn_trailing_fragment.is_some() {
        if dry_run {
            return Ok(true);
        }
        repair_torn_journal_suffix(&journal_path, parsed.valid_prefix_len)?;
        parsed = inspect_ledger_journal(&journal_path)?;
    }

    if parsed.open_pending.is_none() {
        if let Some(synth_pending) =
            try_synthesize_pending_for_verified_csv_tail(
                repo_root,
                &parsed,
                required_manifest.is_some(),
            )?
        {
            if dry_run {
                return Ok(true);
            }
            append_journal_record(&journal_path, &synth_pending, fault)?;
            parsed = inspect_ledger_journal(&journal_path)?;
        } else if let Some(refresh_pending) =
            try_synthesize_pending_for_bundle_format_refresh(
                repo_root,
                &parsed,
                required_manifest.is_some(),
            )?
        {
            if dry_run {
                return Ok(true);
            }
            append_journal_record(&journal_path, &refresh_pending, fault)?;
            parsed = inspect_ledger_journal(&journal_path)?;
        }
    }

    let Some(pending) = parsed.open_pending else {
        return Ok(false);
    };

    if let Some((manifest, manifest_sha)) = required_manifest {
        ensure!(
            pending.manifest_sha256.as_deref() == Some(manifest_sha),
            "CRITICAL: Open BATCH_PENDING manifest_sha256 {:?} does not match required manifest SHA-256 {}",
            pending.manifest_sha256,
            manifest_sha
        );
        let pending_norm: Vec<PlannedLedgerItem> = pending
            .items
            .iter()
            .map(PlannedLedgerItem::normalized_for_journal)
            .collect();
        let manifest_norm: Vec<PlannedLedgerItem> = manifest
            .planned_items
            .iter()
            .map(PlannedLedgerItem::normalized_for_journal)
            .collect();
        ensure!(
            pending.kind == manifest.kind
                && pending.baseline_last_id == manifest.baseline_last_id
                && pending.baseline_ledger_sha256
                    == manifest.baseline_ledger_sha256
                && pending.final_last_id == manifest.final_last_id
                && pending.final_ledger_sha256 == manifest.final_ledger_sha256
                && pending_norm == manifest_norm,
            "CRITICAL: Open BATCH_PENDING contents do not match required manifest {}",
            manifest.manifest_id
        );
    }

    let graph_dir = repo_root.join("assets/data/graph");
    let inbox_dir = repo_root.join("src/formats/dcdata/data-src/nodes/inbox");
    let allocated_dir =
        repo_root.join("src/formats/dcdata/data-src/nodes/allocated");

    let (baseline_nodes, primary_appended_count) =
        verify_and_extract_baseline_for_pending(
            &graph_dir,
            "primary ledger",
            &pending,
        )?;

    let mut shadow_appended_counts: BTreeMap<PathBuf, usize> = BTreeMap::new();
    for (label, shadow_dir) in highwater_shadow_dirs(repo_root) {
        if shadow_dir.is_dir() && !list_chunk_files(&shadow_dir)?.is_empty() {
            let (_, count) = verify_and_extract_baseline_for_pending(
                &shadow_dir,
                &label,
                &pending,
            )?;
            shadow_appended_counts.insert(shadow_dir, count);
        }
    }

    // Validate all inbox/allocated source files for inbox_allocation items.
    for item in &pending.items {
        if let (Some(inbox_name), Some(alloc_name), Some(expected_sha)) = (
            item.inbox_name.as_deref(),
            item.allocated_name.as_deref(),
            item.inbox_sha256.as_deref(),
        ) {
            let inbox_path = inbox_dir.join(inbox_name);
            let alloc_path = allocated_dir.join(alloc_name);
            let in_inbox = inbox_path.is_file();
            let in_alloc = alloc_path.is_file();
            ensure!(
                in_inbox || in_alloc,
                "CRITICAL: Source .dcsh file for pending node l{} is missing from both {} and {}",
                item.node_id,
                inbox_path.display(),
                alloc_path.display()
            );
            if in_inbox {
                let actual_sha = sha256_file_hex(&inbox_path)?;
                ensure!(
                    actual_sha == expected_sha,
                    "CRITICAL: Inbox file {} SHA-256 {} does not match BATCH_PENDING inbox_sha256 {}",
                    inbox_path.display(),
                    actual_sha,
                    expected_sha
                );
            }
            if in_alloc {
                let actual_sha = sha256_file_hex(&alloc_path)?;
                ensure!(
                    actual_sha == expected_sha,
                    "CRITICAL: Allocated file {} SHA-256 {} does not match BATCH_PENDING inbox_sha256 {}",
                    alloc_path.display(),
                    actual_sha,
                    expected_sha
                );
            }
        }
    }

    if dry_run {
        return Ok(true);
    }

    let planned_nodes = parse_planned_items_to_nodes(&pending.items)?;
    let mut progressive_nodes = baseline_nodes;
    let shadow_dirs = highwater_shadow_dirs(repo_root);
    let mut touched_primary_chunks: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut touched_shadow_chunks: Vec<PathBuf> = Vec::new();
    let mut touched_allocated_files: Vec<PathBuf> = Vec::new();

    for (idx, (item, node)) in pending
        .items
        .iter()
        .zip(planned_nodes.into_iter())
        .enumerate()
    {
        progressive_nodes.push(node);

        let torn_keep = match fault {
            Some(FaultInjectionPoint::TornChunkLine {
                item_index,
                bytes_to_keep,
            }) if item_index == idx => Some(bytes_to_keep),
            _ => None,
        };

        let primary_chunk =
            if idx >= primary_appended_count || torn_keep.is_some() {
                append_single_node_to_ledger_dir(
                    &graph_dir,
                    &progressive_nodes,
                    torn_keep,
                )?
            } else {
                graph_dir.join(&item.target_chunk)
            };
        if torn_keep.is_some() {
            fsync_file(&primary_chunk)?;
            bail!(
                "Simulated fault injection: wrote torn .ctbnodes line for item {idx} (l{})",
                item.node_id
            );
        }
        touched_primary_chunks
            .insert(item.target_chunk.clone(), primary_chunk.clone());

        for (label, shadow_dir) in &shadow_dirs {
            let shadow_count =
                shadow_appended_counts.get(shadow_dir).copied().unwrap_or(0);
            let shadow_chunk = if idx >= shadow_count {
                fs::create_dir_all(shadow_dir).with_context(|| {
                    format!(
                        "Failed to create {label} at {}",
                        shadow_dir.display()
                    )
                })?;
                unprotect_shadow_tail_for_append(
                    shadow_dir,
                    &item.target_chunk,
                );
                append_single_node_to_ledger_dir(
                    shadow_dir,
                    &progressive_nodes,
                    None,
                )?
            } else {
                shadow_dir.join(&item.target_chunk)
            };
            touched_shadow_chunks.push(shadow_chunk);
        }

        if let (Some(inbox_name), Some(alloc_name)) =
            (item.inbox_name.as_deref(), item.allocated_name.as_deref())
        {
            fs::create_dir_all(&allocated_dir)?;
            let inbox_path = inbox_dir.join(inbox_name);
            let alloc_path = allocated_dir.join(alloc_name);
            if inbox_path.is_file() {
                fs::rename(&inbox_path, &alloc_path).with_context(|| {
                    format!(
                        "Failed to move {} to {}",
                        inbox_path.display(),
                        alloc_path.display()
                    )
                })?;
            }
            touched_allocated_files.push(alloc_path);
        }

        if fault != Some(FaultInjectionPoint::BeforeFsync) {
            fsync_file(&primary_chunk)?;
            for (_, shadow_dir) in &shadow_dirs {
                let sc = shadow_dir.join(&item.target_chunk);
                if sc.is_file() {
                    fsync_file(&sc)?;
                }
            }
            if let Some(alloc_name) = item.allocated_name.as_deref() {
                let ap = allocated_dir.join(alloc_name);
                if ap.is_file() {
                    fsync_file(&ap)?;
                }
            }
        }

        if fault
            == Some(FaultInjectionPoint::AfterItemAppendedAndMoved {
                item_index: idx,
            })
        {
            bail!(
                "Simulated fault injection: crash after item {idx} (l{}) appended and moved",
                item.node_id
            );
        }
    }

    if fault == Some(FaultInjectionPoint::BeforeFsync) {
        bail!(
            "Simulated fault injection: crash after all writes/renames before fsync"
        );
    }

    // Unconditionally fsync all touched primary chunks, shadow chunks, allocated files, and directories.
    for path in touched_primary_chunks.values() {
        fsync_file(path)?;
        if let Some(parent) = path.parent()
            && parent != graph_dir
        {
            fsync_dir(parent)?;
        }
    }
    fsync_dir(&graph_dir)?;

    for path in &touched_shadow_chunks {
        if path.is_file() {
            fsync_file(path)?;
            if let Some(parent) = path.parent() {
                fsync_dir(parent)?;
            }
        }
    }
    for (_, shadow_dir) in &shadow_dirs {
        reprotect_shadow_chunks(shadow_dir);
        fsync_dir(shadow_dir)?;
    }

    for path in &touched_allocated_files {
        if path.is_file() {
            fsync_file(path)?;
        }
    }
    fsync_dir(&inbox_dir)?;
    fsync_dir(&allocated_dir)?;

    let actual_final_sha = compute_ledger_dir_sha256(&graph_dir)?;
    ensure!(
        actual_final_sha == pending.final_ledger_sha256,
        "CRITICAL: Final ledger SHA-256 {} after completing batch {} does not match expected {}",
        actual_final_sha,
        pending.batch_id,
        pending.final_ledger_sha256
    );
    let actual_last_id = progressive_nodes.last().map_or(0, |n| n.id);
    ensure!(
        actual_last_id == pending.final_last_id,
        "CRITICAL: Final node ID l{} after completing batch {} does not match expected l{}",
        actual_last_id,
        pending.batch_id,
        pending.final_last_id
    );

    let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&progressive_nodes)?;
    let bundle_digests = compile_nodes_slice_to_ctbnbdl_with_write_guard(
        write_guard,
        &progressive_nodes,
        &graph_dir,
        framing,
    )?;

    let committed = JournalRecord {
        state: "BATCH_COMMITTED".to_string(),
        batch_id: pending.batch_id,
        kind: pending.kind,
        baseline_last_id: pending.baseline_last_id,
        baseline_ledger_sha256: pending.baseline_ledger_sha256,
        final_last_id: pending.final_last_id,
        final_ledger_sha256: pending.final_ledger_sha256,
        manifest_sha256: pending.manifest_sha256,
        items: Vec::new(),
        unsplit_bundles_sha256: bundle_digests.unsplit_bundles_sha256,
        active_bundles_sha256: bundle_digests.active_bundles_sha256,
        history_bundles_sha256: bundle_digests.history_bundles_sha256,
        record_sha256: String::new(),
    };
    append_journal_record(&journal_path, &committed, fault)?;
    stamp_journal_initialized_marker(repo_root)?;
    let _ = compact_closed_ledger_chunks_with_guard(write_guard, repo_root)?;
    Ok(true)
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
    use crate::ctbnbdl::encode_nodes_to_ctbnbdl_bundles_with_limits;
    use super::*;
    use crate::ctbnbdl::load_ledger_nodes_from_dir;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEST_DIR_ID: AtomicUsize = AtomicUsize::new(1);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            let id = NEXT_TEST_DIR_ID.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ctb_journal_recovery_test_{}_{}_{}",
                prefix,
                std::process::id(),
                id
            ));
            if dir.exists() {
                let _ = fs::remove_dir_all(&dir);
            }
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let shadow_dir = highwater_shadow_dirs(&self.0)
                    .into_iter()
                    .next()
                    .unwrap()
                    .1;
                if shadow_dir.is_dir() {
                    if let Ok(entries) = fs::read_dir(&shadow_dir) {
                        for entry in entries.flatten() {
                            let _ = fs::set_permissions(
                                entry.path(),
                                fs::Permissions::from_mode(0o644),
                            );
                        }
                    }
                }
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn setup_checkout_fixture() -> TempDir {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let real_root = crate::find_repository_root_from(manifest_dir).unwrap();
        let tmp = TempDir::new("checkout");
        let root = tmp.path();

        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".ctoolbox_workspace_root"), b"").unwrap();
        fs::write(root.join("Cargo.toml"), b"[workspace]\n").unwrap();
        fs::create_dir_all(
            root.join("src/formats/dcdata/data-src/nodes/inbox"),
        )
        .unwrap();
        fs::create_dir_all(
            root.join("src/formats/dcdata/data-src/nodes/allocated"),
        )
        .unwrap();

        let all_nodes = load_ledger_nodes_from_dir_raw(
            &real_root.join("assets/data/graph"),
        )
        .unwrap();
        let baseline_nodes: Vec<LedgerNode> =
            all_nodes.into_iter().take(17_833).collect();
        assert_eq!(baseline_nodes.len(), 17_833);
        assert_eq!(baseline_nodes.last().unwrap().id, 8_589_952_424);

        let graph_dst = root.join("assets/data/graph");
        fs::create_dir_all(&graph_dst).unwrap();
        for chunk in baseline_nodes.chunks(100) {
            let chunk_rel = format_chunk_rel_path(chunk[0].id);
            let buf = format_ctbnodes_lines(chunk);
            let chunk_path = graph_dst.join(chunk_rel);
            if let Some(parent) = chunk_path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(chunk_path, buf).unwrap();
        }
        {
            let write_guard = LedgerWriteGuard::acquire(root).unwrap();
            let framing =
                resolve_ctbnbdl_framing_dcs_from_nodes(&baseline_nodes)
                    .unwrap();
            compile_nodes_slice_to_ctbnbdl_with_write_guard(
                &write_guard,
                &baseline_nodes,
                &graph_dst,
                framing,
            )
            .unwrap();
        }
        tmp
    }

    fn write_initial_checkpoint_for_test(
        repo_root: &Path,
        commit_record: bool,
    ) -> Result<()> {
        let write_guard = LedgerWriteGuard::acquire(repo_root)?;
        let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
        let init_marker = repo_root.join(JOURNAL_INITIALIZED_REL_PATH);
        ensure!(
            !init_marker.exists(),
            "CRITICAL: Ledger journal {} is missing after initialization marker {} was already created!",
            journal_path.display(),
            init_marker.display()
        );
        let graph_dir = repo_root.join("assets/data/graph");
        let bundles_dir = bundles_dir_for_graph_dir(&graph_dir);
        let nodes = load_ledger_nodes_from_dir_with_write_guard(
            &write_guard,
            &graph_dir,
        )?;
        let last_id = nodes.last().map(|n| n.id).unwrap_or(0);
        let actual_ledger_sha256 = compute_ledger_dir_sha256(&graph_dir)?;
        let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&nodes)?;
        let digests = CompiledBundleDigests {
            unsplit_bundles_sha256: compute_bundle_dir_sha256s(&bundles_dir)?,
            active_bundles_sha256: compute_bundle_dir_sha256s(
                &bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR),
            )?,
            history_bundles_sha256: compute_bundle_dir_sha256s(
                &bundles_dir.join(GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR),
            )?,
        };
        verify_compiled_bundles_match_ledger(
            &graph_dir,
            &nodes,
            framing,
            Some(&digests),
            true,
        )?;

        let pending = JournalRecord {
            state: "BATCH_PENDING".to_string(),
            batch_id: "bootstrap-a90464028".to_string(),
            kind: "bootstrap_checkpoint".to_string(),
            baseline_last_id: last_id,
            baseline_ledger_sha256: actual_ledger_sha256.clone(),
            final_last_id: last_id,
            final_ledger_sha256: actual_ledger_sha256.clone(),
            manifest_sha256: None,
            items: Vec::new(),
            unsplit_bundles_sha256: BTreeMap::new(),
            active_bundles_sha256: BTreeMap::new(),
            history_bundles_sha256: BTreeMap::new(),
            record_sha256: String::new(),
        };
        append_journal_record(&journal_path, &pending, None)?;
        if !commit_record {
            bail!(
                "Simulated fault injection: crash after BATCH_PENDING before BATCH_COMMITTED"
            );
        }
        let committed = JournalRecord {
            state: "BATCH_COMMITTED".to_string(),
            batch_id: "bootstrap-a90464028".to_string(),
            kind: "bootstrap_checkpoint".to_string(),
            baseline_last_id: last_id,
            baseline_ledger_sha256: actual_ledger_sha256.clone(),
            final_last_id: last_id,
            final_ledger_sha256: actual_ledger_sha256,
            manifest_sha256: None,
            items: Vec::new(),
            unsplit_bundles_sha256: digests.unsplit_bundles_sha256,
            active_bundles_sha256: digests.active_bundles_sha256,
            history_bundles_sha256: digests.history_bundles_sha256,
            record_sha256: String::new(),
        };
        append_journal_record(&journal_path, &committed, None)?;
        stamp_journal_initialized_marker(repo_root)?;
        Ok(())
    }


    #[test]
    fn test_pending_journal_crash_recovery_via_standalone_build_support() {
        let tmp = setup_checkout_fixture();
        let root = tmp.path();
        let graph_dir = root.join("assets/data/graph");

        // 1. Crash after writing BATCH_PENDING before BATCH_COMMITTED.
        let crash_err =
            write_initial_checkpoint_for_test(root, false).unwrap_err();
        assert!(crash_err.to_string().contains("Simulated fault injection"));

        // Verify dc_codegen / gated readers are blocked while BATCH_PENDING is open.
        let blocked_err =
            crate::dc_codegen::generate_dc_code(&graph_dir).unwrap_err();
        assert!(
            blocked_err
                .to_string()
                .contains("uncommitted BATCH_PENDING transaction"),
            "Expected dc_codegen to be blocked while BATCH_PENDING is open, got: {blocked_err}"
        );

        // Recover using standalone ctb_build_support::recover_pending_ledger_journal (no validate_data_tables needed).
        let recovered =
            recover_pending_ledger_journal(root, None, false).unwrap();
        assert!(recovered);

        // Now dc_codegen succeeds!
        let dc_code = crate::dc_codegen::generate_dc_code(&graph_dir).unwrap();
        assert!(dc_code.contains("pub const DC_RANGE"));
    }


    #[test]
    fn test_recover_journal_from_verified_csv_tail_and_reject_unprovenanced_tail()
     {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let real_root = crate::find_repository_root_from(manifest_dir).unwrap();
        let tmp = TempDir::new("csv_tail_recovery");
        let root = tmp.path();

        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".ctoolbox_workspace_root"), b"").unwrap();
        fs::write(root.join("Cargo.toml"), b"[workspace]\n").unwrap();
        fs::create_dir_all(
            root.join("src/formats/dcdata/data-src/nodes/inbox"),
        )
        .unwrap();
        fs::create_dir_all(
            root.join("src/formats/dcdata/data-src/nodes/allocated"),
        )
        .unwrap();

        let all_nodes = load_ledger_nodes_from_dir_raw(
            &real_root.join("assets/data/graph"),
        )
        .unwrap();
        // Take first 42_100 nodes so all CSV provenance Dcs (including 638 DistributeStatementOverEach) are defined.
        let baseline_nodes: Vec<LedgerNode> =
            all_nodes.into_iter().take(42_100).collect();
        let last_base_id = baseline_nodes.last().unwrap().id;

        let graph_dst = root.join("assets/data/graph");
        let shadow_dst = root.join(crate::ctbnbdl::HIGHWATER_LEDGER_REL_PATH);
        fs::create_dir_all(&graph_dst).unwrap();
        fs::create_dir_all(&shadow_dst).unwrap();
        for chunk in baseline_nodes.chunks(100) {
            let chunk_rel = format_chunk_rel_path(chunk[0].id);
            let buf = format_ctbnodes_lines(chunk);
            fs::write(graph_dst.join(&chunk_rel), &buf).unwrap();
            fs::write(shadow_dst.join(&chunk_rel), &buf).unwrap();
        }
        {
            let write_guard = LedgerWriteGuard::acquire(root).unwrap();
            let framing =
                resolve_ctbnbdl_framing_dcs_from_nodes(&baseline_nodes)
                    .unwrap();
            compile_nodes_slice_to_ctbnbdl_with_write_guard(
                &write_guard,
                &baseline_nodes,
                &graph_dst,
                framing,
            )
            .unwrap();
        }
        write_initial_checkpoint_for_test(root, true).unwrap();

        // Snapshot journal + bundles before appending a verified CSV batch to .ctbnodes + highwater.
        let journal_path = root.join(LEDGER_JOURNAL_REL_PATH);
        let saved_journal = fs::read(&journal_path).unwrap();

        let (idents, _, _, _, sh_enclosing_doc) =
            resolve_active_short_idents_from_nodes(&baseline_nodes).unwrap();
        let n1 = last_base_id + 1;
        let n2 = last_base_id + 2;
        let n3 = last_base_id + 3;
        let mut extended_nodes = baseline_nodes.clone();
        extended_nodes.push(LedgerNode {
            id: n1,
            tokens: vec![
                idents["IsInstanceOf"],
                sh_enclosing_doc,
                idents["TypeRoutine"],
            ],
            comment: "test routine entity".to_string(),
            created_ns: None,
        });
        extended_nodes.push(LedgerNode {
            id: n2,
            tokens: vec![
                idents["DistributeStatementOverEach"],
                idents["HasA"],
                idents["ThisElement"],
                idents["CollectiveToolboxSeedGraphDataSource"],
                idents["BeginList"],
                idents["TypeAtomDc"],
                DcShorthand::Long(n1),
                idents["EndList"],
            ],
            comment: "for each provenance".to_string(),
            created_ns: None,
        });
        extended_nodes.push(LedgerNode {
            id: n3,
            tokens: vec![
                idents["HasValue"],
                DcShorthand::Long(n2),
                idents["CollectiveToolboxDcCsvSeedDatabase"],
            ],
            comment: "has value csv seed db".to_string(),
            created_ns: None,
        });

        for dir in [&graph_dst, &shadow_dst] {
            for chunk in extended_nodes.chunks(100) {
                if chunk.last().unwrap().id <= last_base_id {
                    continue;
                }
                let chunk_rel = format_chunk_rel_path(chunk[0].id);
                let buf = format_ctbnodes_lines(chunk);
                fs::write(dir.join(chunk_rel), buf).unwrap();
            }
        }
        // Keep stale journal at `last_base_id`: gated reader must block, dry_run must detect, and recovery must succeed.
        fs::write(&journal_path, &saved_journal).unwrap();
        {
            let rg = LedgerReadGuard::acquire(root).unwrap();
            assert!(ensure_ledger_journal_clean(root, &rg).is_err());
        }
        assert!(recover_pending_ledger_journal(root, None, true).unwrap());
        assert!(recover_pending_ledger_journal(root, None, false).unwrap());
        {
            let rg = LedgerReadGuard::acquire(root).unwrap();
            ensure_ledger_journal_clean(root, &rg).unwrap();
        }

        // Now append an unprovenanced node `n4` (even with matching highwater!) and verify recovery refuses!
        let saved_journal_after_n3 = fs::read(&journal_path).unwrap();
        let n4 = n3 + 1;
        extended_nodes.push(LedgerNode {
            id: n4,
            tokens: vec![DcShorthand::Unicode(65)],
            comment: "unprovenanced".to_string(),
            created_ns: None,
        });
        for dir in [&graph_dst, &shadow_dst] {
            let last_chunk = extended_nodes.chunks(100).last().unwrap();
            let chunk_rel = format_chunk_rel_path(last_chunk[0].id);
            let buf = format_ctbnodes_lines(last_chunk);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let p = dir.join(&chunk_rel);
                if p.exists() {
                    let _ = fs::set_permissions(
                        &p,
                        fs::Permissions::from_mode(0o644),
                    );
                }
            }
            fs::write(dir.join(chunk_rel), buf).unwrap();
        }
        fs::write(&journal_path, &saved_journal_after_n3).unwrap();
        let err_unprov =
            recover_pending_ledger_journal(root, None, false).unwrap_err();
        assert!(
            err_unprov
                .to_string()
                .contains("lacks verified in-graph CollectiveToolboxDcCsvSeedDatabase provenance"),
            "Unexpected error: {err_unprov}"
        );
    }
}
