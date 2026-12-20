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

//! Closed-chunk ledger compaction, clean-ledger verification cache, and durable journaled ledger transactions.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Compacts `ledger-journal.jsonl` and removes closed-chunk `.ctbnode-incoming` (and legacy `.dcsh`)
/// files from `src/formats/dcdata/data-src/nodes/allocated/` for all `.ctbnodes` chunk files that
/// have reached `MAX_NODES_PER_CHUNK` (`100` nodes) and are therefore closed.
///
/// Any `Manual` provenance items (`provenance == "manual"`) in closed chunks are retained inside the
/// compacted `bootstrap_checkpoint` record's `items` list (with `inbox_name`, `allocated_name`, and
/// `inbox_sha256` cleared) so `Manual` node ownership is permanently preserved across compactions.
pub fn compact_closed_ledger_chunks(repo_root: &Path) -> Result<usize> {
    let write_guard = LedgerWriteGuard::acquire(repo_root)?;
    compact_closed_ledger_chunks_with_guard(&write_guard, repo_root)
}

/// Internal closed-chunk compaction operating under an already-held [`LedgerWriteGuard`].
pub fn compact_closed_ledger_chunks_with_guard(
    write_guard: &LedgerWriteGuard,
    repo_root: &Path,
) -> Result<usize> {
    let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
    if !journal_path.is_file() {
        return Ok(0);
    }
    let parsed = inspect_ledger_journal(&journal_path)?;
    if parsed.open_pending.is_some()
        || parsed.torn_trailing_fragment.is_some()
        || parsed.committed_pairs.is_empty()
    {
        return Ok(0);
    }

    let graph_dir = repo_root.join("assets/data/graph");
    let nodes =
        load_ledger_nodes_from_dir_with_write_guard(write_guard, &graph_dir)?;
    let closed_node_count = nodes
        .len()
        .checked_div(MAX_NODES_PER_CHUNK)
        .unwrap_or(0)
        .saturating_mul(MAX_NODES_PER_CHUNK);
    if closed_node_count == 0 {
        return Ok(0);
    }
    let Some(closed_nodes) = nodes.get(..closed_node_count) else {
        return Ok(0);
    };
    let Some(last_closed_node) = closed_nodes.last() else {
        return Ok(0);
    };
    let closed_cutoff_id = last_closed_node.id;

    let existing_bootstrap_last_id = parsed
        .committed_pairs
        .iter()
        .find(|(p, _)| p.kind == "bootstrap_checkpoint")
        .map_or(0, |(p, _)| p.final_last_id);

    let allocated_dir =
        repo_root.join("src/formats/dcdata/data-src/nodes/allocated");
    let mut removable_files: Vec<PathBuf> = Vec::new();
    if allocated_dir.is_dir() {
        for entry in fs::read_dir(&allocated_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str());
            if ext != Some("ctbnode-incoming") && ext != Some("dcsh") {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if let Some((prefix, _)) = name.split_once('_')
                && let Ok(file_node_id) = prefix.parse::<u128>()
                && file_node_id <= closed_cutoff_id
            {
                removable_files.push(path);
            }
        }
    }
    removable_files.sort();

    if closed_cutoff_id <= existing_bootstrap_last_id
        && removable_files.is_empty()
    {
        return Ok(0);
    }

    if closed_cutoff_id > existing_bootstrap_last_id {
        let mut node_by_id: HashMap<u128, &LedgerNode> =
            HashMap::with_capacity(nodes.len());
        for node in &nodes {
            node_by_id.insert(node.id, node);
        }

        let mut manual_items_by_id: BTreeMap<u128, PlannedLedgerItem> =
            BTreeMap::new();
        for (pending, committed) in &parsed.committed_pairs {
            for item in &pending.items {
                let Some(&ledger_node) = node_by_id.get(&item.node_id) else {
                    bail!(
                        "CRITICAL: Cannot compact journal {}: node l{} from {} is missing from .ctbnodes",
                        journal_path.display(),
                        item.node_id,
                        committed.batch_id
                    );
                };
                let actual_line = ledger_node.format_line();
                ensure!(
                    actual_line == item.raw_line,
                    "CRITICAL: Cannot compact journal {}: node l{} in .ctbnodes ({:?}) does not match {} ({:?})",
                    journal_path.display(),
                    item.node_id,
                    actual_line,
                    committed.batch_id,
                    item.raw_line
                );
                if item.node_id <= closed_cutoff_id
                    && item.provenance == "manual"
                {
                    let mut clean_item = item.normalized_for_journal();
                    clean_item.inbox_name = None;
                    clean_item.allocated_name = None;
                    clean_item.inbox_sha256 = None;
                    manual_items_by_id.insert(item.node_id, clean_item);
                }
            }
        }

        let closed_ledger_sha256 =
            compute_nodes_slice_ledger_sha256(closed_nodes);
        let mut remaining_pairs: Vec<(JournalRecord, JournalRecord)> =
            Vec::new();

        for (pending, committed) in &parsed.committed_pairs {
            if pending.kind == "bootstrap_checkpoint"
                || pending.final_last_id <= closed_cutoff_id
            {
                continue;
            }
            if pending.baseline_last_id < closed_cutoff_id {
                let mut trimmed_pending = pending.clone();
                trimmed_pending
                    .items
                    .retain(|item| item.node_id > closed_cutoff_id);
                trimmed_pending.baseline_last_id = closed_cutoff_id;
                trimmed_pending.baseline_ledger_sha256 =
                    closed_ledger_sha256.clone();
                trimmed_pending.manifest_sha256 = None;
                trimmed_pending = trimmed_pending.with_computed_sha256()?;

                let mut trimmed_committed = committed.clone();
                trimmed_committed.baseline_last_id = closed_cutoff_id;
                trimmed_committed.baseline_ledger_sha256 =
                    closed_ledger_sha256.clone();
                trimmed_committed.manifest_sha256 = None;
                trimmed_committed = trimmed_committed.with_computed_sha256()?;

                remaining_pairs.push((trimmed_pending, trimmed_committed));
            } else {
                remaining_pairs.push((pending.clone(), committed.clone()));
            }
        }

        let compacted_manual_items: Vec<PlannedLedgerItem> =
            manual_items_by_id.into_values().collect();
        let batch_id = format!("bootstrap-compacted-{closed_cutoff_id}");
        let (
            manifest_sha256,
            unsplit_bundles_sha256,
            active_bundles_sha256,
            history_bundles_sha256,
        ) = if remaining_pairs.is_empty()
            && let Some(last_comm) = &parsed.last_committed
        {
            (
                last_comm.manifest_sha256.clone(),
                last_comm.unsplit_bundles_sha256.clone(),
                last_comm.active_bundles_sha256.clone(),
                last_comm.history_bundles_sha256.clone(),
            )
        } else {
            (None, BTreeMap::new(), BTreeMap::new(), BTreeMap::new())
        };

        let ckpt_pending = JournalRecord {
            state: "BATCH_PENDING".to_string(),
            batch_id: batch_id.clone(),
            kind: "bootstrap_checkpoint".to_string(),
            baseline_last_id: closed_cutoff_id,
            baseline_ledger_sha256: closed_ledger_sha256.clone(),
            final_last_id: closed_cutoff_id,
            final_ledger_sha256: closed_ledger_sha256.clone(),
            manifest_sha256: manifest_sha256.clone(),
            items: compacted_manual_items,
            unsplit_bundles_sha256: BTreeMap::new(),
            active_bundles_sha256: BTreeMap::new(),
            history_bundles_sha256: BTreeMap::new(),
            record_sha256: String::new(),
        }
        .with_computed_sha256()?;

        let ckpt_committed = JournalRecord {
            state: "BATCH_COMMITTED".to_string(),
            batch_id,
            kind: "bootstrap_checkpoint".to_string(),
            baseline_last_id: closed_cutoff_id,
            baseline_ledger_sha256: closed_ledger_sha256.clone(),
            final_last_id: closed_cutoff_id,
            final_ledger_sha256: closed_ledger_sha256,
            manifest_sha256,
            items: Vec::new(),
            unsplit_bundles_sha256,
            active_bundles_sha256,
            history_bundles_sha256,
            record_sha256: String::new(),
        }
        .with_computed_sha256()?;

        let mut serialized = String::new();
        serialized.push_str(&serde_json::to_string(&ckpt_pending)?);
        serialized.push('\n');
        serialized.push_str(&serde_json::to_string(&ckpt_committed)?);
        serialized.push('\n');
        for (p, c) in &remaining_pairs {
            serialized.push_str(&serde_json::to_string(p)?);
            serialized.push('\n');
            serialized.push_str(&serde_json::to_string(c)?);
            serialized.push('\n');
        }

        let tmp_path = journal_path.with_extension("jsonl.compact.tmp");
        {
            let mut f = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&tmp_path)
                .with_context(|| {
                    format!("Failed to create {}", tmp_path.display())
                })?;
            f.write_all(serialized.as_bytes())?;
            f.sync_all()?;
        }
        fs::rename(&tmp_path, &journal_path).with_context(|| {
            format!(
                "Failed to replace {} with compacted journal {}",
                journal_path.display(),
                tmp_path.display()
            )
        })?;
        fsync_file(&journal_path)?;
        if let Some(parent) = journal_path.parent() {
            fsync_dir(parent)?;
        }
    }

    let removed_count = removable_files.len();
    for path in removable_files {
        fs::remove_file(&path).with_context(|| {
            format!(
                "Failed to remove closed-chunk allocated file {}",
                path.display()
            )
        })?;
    }
    if removed_count > 0 {
        fsync_dir(&allocated_dir)?;
    }

    Ok(removed_count)
}

/// External reader/packager gate: verifies under `LedgerReadGuard` (`LOCK_SH`) that:
/// 1. `ledger-journal.jsonl` exists on disk (never trusting a missing journal),
/// 2. `ledger-journal.jsonl` has no torn trailing line and no open `BATCH_PENDING` transaction,
/// 3. `ledger-journal.jsonl` ends with a verified `BATCH_COMMITTED` record whose `final_ledger_sha256`
///    and `final_last_id` match `assets/data/graph/*.ctbnodes`, and
/// 4. `assets/data/graph/*.ctbnbdl` and `assets/data/graph/system/*.ctbnbdl` match `BATCH_COMMITTED`'s
///    recorded bundle SHA-256 inventory and pass full `(node.id, &node.tokens)` union and partition verification.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct VerifiedCommittedLedgerCacheEntry {
    journal_sha256: String,
    ledger_sha256: String,
    unsplit_bundles_sha256: BTreeMap<String, String>,
    split_present: bool,
    active_bundles_sha256: BTreeMap<String, String>,
    history_bundles_sha256: BTreeMap<String, String>,
    nodes: std::sync::Arc<[LedgerNode]>,
}

static VERIFIED_COMMITTED_LEDGER_CACHE: std::sync::LazyLock<
    std::sync::Mutex<Option<VerifiedCommittedLedgerCacheEntry>>,
> = std::sync::LazyLock::new(|| std::sync::Mutex::new(None));

/// Verifies `ledger-journal.jsonl`, `assets/data/graph/*.ctbnodes`, and `.ctbnbdl` bundles under
/// `_read_guard`, returning `(final_ledger_sha256, committed_nodes)`.
///
/// Reuses the decoded node slice in-process only when the on-disk SHA-256 digests of
/// `ledger-journal.jsonl`, every `.ctbnodes` chunk file, and every `.ctbnbdl` bundle file match
/// a previously verified state byte-for-byte.
pub(crate) fn ensure_ledger_journal_clean_and_load_committed(
    repo_root: &Path,
    _read_guard: &LedgerReadGuard,
) -> Result<(String, std::sync::Arc<[LedgerNode]>)> {
    let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
    let init_marker = repo_root.join(JOURNAL_INITIALIZED_REL_PATH);
    ensure!(
        journal_path.is_file(),
        "CRITICAL: Ledger journal {} is missing (initialized_marker={})! Gated readers refuse to trust an uninitialized or deleted journal.",
        journal_path.display(),
        init_marker.exists()
    );

    let journal_sha256 = sha256_file_hex(&journal_path)?;
    let graph_dir = repo_root.join("assets/data/graph");
    let actual_ledger_sha = compute_ledger_dir_sha256(&graph_dir)?;

    let bundles_dir = bundles_dir_for_graph_dir(&graph_dir);
    let actual_unsplit_sha256 = compute_bundle_dir_sha256s(&bundles_dir)?;
    let live_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
    let history_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR);
    let split_present = live_dir.exists() || history_dir.exists();
    let (actual_active_sha256, actual_history_sha256) = if split_present {
        (
            compute_bundle_dir_sha256s(&live_dir)?,
            compute_bundle_dir_sha256s(&history_dir)?,
        )
    } else {
        (BTreeMap::new(), BTreeMap::new())
    };

    if let Ok(guard) = VERIFIED_COMMITTED_LEDGER_CACHE.lock()
        && let Some(ref cached) = *guard
        && cached.journal_sha256 == journal_sha256
        && cached.ledger_sha256 == actual_ledger_sha
        && cached.unsplit_bundles_sha256 == actual_unsplit_sha256
        && cached.split_present == split_present
        && cached.active_bundles_sha256 == actual_active_sha256
        && cached.history_bundles_sha256 == actual_history_sha256
    {
        return Ok((actual_ledger_sha, std::sync::Arc::clone(&cached.nodes)));
    }

    let parsed = inspect_ledger_journal(&journal_path)?;
    ensure!(
        parsed.torn_trailing_fragment.is_none(),
        "CRITICAL: Ledger journal {} has an unterminated trailing line; run `ctb-lint recover-ledger-journal` before reading or building.",
        journal_path.display()
    );
    ensure!(
        parsed.open_pending.is_none(),
        "CRITICAL: Ledger journal {} has an uncommitted BATCH_PENDING transaction ({:?}); run `ctb-lint recover-ledger-journal` before reading or building.",
        journal_path.display(),
        parsed.open_pending.as_ref().map(|p| p.batch_id.as_str())
    );
    let Some(last_committed) = parsed.last_committed else {
        bail!(
            "CRITICAL: Ledger journal {} contains no BATCH_COMMITTED records!",
            journal_path.display()
        );
    };

    ensure!(
        actual_ledger_sha == last_committed.final_ledger_sha256,
        "CRITICAL: On-disk .ctbnodes ledger SHA-256 {} in {} does not match latest BATCH_COMMITTED ({}) final_ledger_sha256 {}; if ledger-journal.jsonl fell behind an append-only CSV write, run `ctb-lint recover-ledger-journal`.",
        actual_ledger_sha,
        graph_dir.display(),
        last_committed.batch_id,
        last_committed.final_ledger_sha256
    );

    let committed_nodes = load_ledger_nodes_from_dir_raw(&graph_dir)?;
    let actual_last_id = committed_nodes.last().map_or(0, |n| n.id);
    ensure!(
        actual_last_id == last_committed.final_last_id,
        "CRITICAL: On-disk .ctbnodes highest node ID l{} does not match latest BATCH_COMMITTED ({}) final_last_id l{}",
        actual_last_id,
        last_committed.batch_id,
        last_committed.final_last_id
    );

    let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&committed_nodes)?;
    let expected_digests = CompiledBundleDigests {
        unsplit_bundles_sha256: last_committed.unsplit_bundles_sha256.clone(),
        active_bundles_sha256: last_committed.active_bundles_sha256.clone(),
        history_bundles_sha256: last_committed.history_bundles_sha256.clone(),
    };
    verify_compiled_bundles_match_ledger(
        &graph_dir,
        &committed_nodes,
        framing,
        Some(&expected_digests),
        false,
    )?;

    let nodes_arc: std::sync::Arc<[LedgerNode]> =
        std::sync::Arc::from(committed_nodes);
    if let Ok(mut guard) = VERIFIED_COMMITTED_LEDGER_CACHE.lock() {
        *guard = Some(VerifiedCommittedLedgerCacheEntry {
            journal_sha256,
            ledger_sha256: actual_ledger_sha.clone(),
            unsplit_bundles_sha256: actual_unsplit_sha256,
            split_present,
            active_bundles_sha256: actual_active_sha256,
            history_bundles_sha256: actual_history_sha256,
            nodes: std::sync::Arc::clone(&nodes_arc),
        });
    }

    Ok((actual_ledger_sha, nodes_arc))
}

pub fn ensure_ledger_journal_clean(
    repo_root: &Path,
    read_guard: &LedgerReadGuard,
) -> Result<()> {
    let _ =
        ensure_ledger_journal_clean_and_load_committed(repo_root, read_guard)?;
    Ok(())
}

/// Output returned by [`execute_durable_ledger_transaction_with_planner`].
#[derive(Debug, Clone)]
pub struct DurableTransactionOutcome<T> {
    /// Whether an existing open `BATCH_PENDING` or already-committed manifest was resumed/reused.
    pub resumed_or_already_committed: bool,
    /// Number of `.ctbnodes` chunk files touched.
    pub files_written: usize,
    /// Number of nodes appended in the transaction.
    pub appended_count: usize,
    /// Final total node count in the ledger.
    pub total_nodes: usize,
    /// Custom planner payload (when the Fresh-Start planner ran).
    pub planner_payload: Option<T>,
}

/// Shared durable transactional writer used by both `process_inbox_nodes` and `update_system_graph_ledger`.
///
/// Follows the strict recovery-first, manifest-enforced protocol under `LedgerWriteGuard` (`LOCK_EX`):
/// 1. Repairs any torn journal suffix and resumes any open `BATCH_PENDING` record **before** calling
///    committed-only provenance validation (`planner_fn`).
/// 2. If `--require-manifest` is supplied and the newly recovered (or already committed) `BATCH_COMMITTED`
///    record matches `manifest_sha256`, verifies the final ledger and `.ctbnbdl` state and returns idempotently.
/// 3. Otherwise (Fresh-Start path), verifies baseline ledger SHA-256 and pinned input SHA-256s, runs
///    `planner_fn` on the committed baseline nodes and `committed_pairs`, verifies byte-for-byte
///    agreement with `--require-manifest` (if supplied), writes `BATCH_PENDING` (when `!dry_run` and
///    either `!planned_items.is_empty()` or `required_manifest.is_some()`), and executes Phase 1 + Phase 2 +
///    `BATCH_COMMITTED` via `recover_pending_ledger_journal_with_guard`.
pub fn execute_durable_ledger_transaction_with_planner<T, F>(
    repo_root: &Path,
    kind: &str,
    batch_id_prefix: &str,
    required_manifest_path: Option<&Path>,
    dry_run: bool,
    fault: Option<FaultInjectionPoint>,
    planner_fn: F,
) -> Result<DurableTransactionOutcome<T>>
where
    F: FnOnce(
        &LedgerWriteGuard,
        &[LedgerNode],
        &[(JournalRecord, JournalRecord)],
    )
        -> Result<(Vec<PlannedLedgerItem>, BTreeMap<String, String>, T)>,
{
    let write_guard = LedgerWriteGuard::acquire_internal(
        repo_root,
        dry_run && fault.is_none(),
    )?;
    let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
    ensure!(
        journal_path.is_file(),
        "CRITICAL: Ledger journal {} is missing!",
        journal_path.display()
    );

    let loaded_manifest = if let Some(mpath) = required_manifest_path {
        let bytes = fs::read(mpath).with_context(|| {
            format!("Failed to read required manifest {}", mpath.display())
        })?;
        let sha = sha256_bytes_hex(&bytes);
        let manifest: TransactionManifest = serde_json::from_slice(&bytes)
            .with_context(|| {
                format!("Failed to parse required manifest {}", mpath.display())
            })?;
        ensure!(
            manifest.kind == kind,
            "Required manifest {} has kind {:?}, expected {:?}",
            mpath.display(),
            manifest.kind,
            kind
        );
        Some((manifest, sha))
    } else {
        None
    };
    let manifest_ref = loaded_manifest.as_ref().map(|(m, s)| (m, s.as_str()));

    // Step 1: Pending-first recovery BEFORE committed-only provenance validation!
    let recovered_pending = recover_pending_ledger_journal_with_guard(
        &write_guard,
        repo_root,
        manifest_ref,
        dry_run,
        fault,
    )?;

    if !dry_run && manifest_ref.is_none() {
        let _ =
            compact_closed_ledger_chunks_with_guard(&write_guard, repo_root)?;
    }

    let parsed = inspect_ledger_journal(&journal_path)?;
    if dry_run && recovered_pending {
        let ledger_clean_on_disk = parsed.open_pending.is_none()
            && parsed.torn_trailing_fragment.is_none()
            && parsed.last_committed.as_ref().is_some_and(|last_c| {
                compute_ledger_dir_sha256(&repo_root.join("assets/data/graph"))
                    .is_ok_and(|sha| sha == last_c.final_ledger_sha256)
            });
        if !ledger_clean_on_disk {
            let pending_items =
                parsed.open_pending.as_ref().map_or(0, |p| p.items.len());
            return Ok(DurableTransactionOutcome {
                resumed_or_already_committed: true,
                files_written: 0,
                appended_count: pending_items,
                total_nodes: 0,
                planner_payload: None,
            });
        }
    }

    // Step 2: If a required manifest was supplied and the latest BATCH_COMMITTED already matches
    // `manifest_sha256` (either because step 1 just finished resuming it or because it was already
    // committed in an earlier invocation), verify final state and return idempotently.
    let graph_dir = repo_root.join("assets/data/graph");
    if let Some((manifest, manifest_sha)) = manifest_ref {
        if let Some(last_committed) = &parsed.last_committed {
            if last_committed.manifest_sha256.as_deref() == Some(manifest_sha) {
                let current_nodes =
                    load_ledger_nodes_from_dir_with_write_guard(
                        &write_guard,
                        &graph_dir,
                    )?;
                let actual_sha = compute_ledger_dir_sha256(&graph_dir)?;
                ensure!(
                    actual_sha == manifest.final_ledger_sha256
                        && current_nodes.len() == manifest.final_node_count
                        && current_nodes.last().map(|n| n.id)
                            == Some(manifest.final_last_id),
                    "CRITICAL: Committed manifest {} state on disk does not match manifest final state",
                    manifest.manifest_id
                );
                let framing =
                    resolve_ctbnbdl_framing_dcs_from_nodes(&current_nodes)?;
                let expected_digests = CompiledBundleDigests {
                    unsplit_bundles_sha256: last_committed
                        .unsplit_bundles_sha256
                        .clone(),
                    active_bundles_sha256: last_committed
                        .active_bundles_sha256
                        .clone(),
                    history_bundles_sha256: last_committed
                        .history_bundles_sha256
                        .clone(),
                };
                verify_compiled_bundles_match_ledger(
                    &graph_dir,
                    &current_nodes,
                    framing,
                    Some(&expected_digests),
                    false,
                )?;
                let touched_chunks: HashSet<&str> = manifest
                    .planned_items
                    .iter()
                    .map(|i| i.target_chunk.as_str())
                    .collect();
                return Ok(DurableTransactionOutcome {
                    resumed_or_already_committed: true,
                    files_written: touched_chunks.len(),
                    appended_count: manifest.planned_items.len(),
                    total_nodes: current_nodes.len(),
                    planner_payload: None,
                });
            }
        }
    }

    // Step 3: Fresh-Start Path. Verify clean committed journal state.
    ensure!(
        parsed.open_pending.is_none()
            && parsed.torn_trailing_fragment.is_none(),
        "CRITICAL: Journal {} still has pending/torn state after recovery step",
        journal_path.display()
    );
    let Some(last_committed) = &parsed.last_committed else {
        bail!(
            "CRITICAL: Journal {} has no BATCH_COMMITTED baseline",
            journal_path.display()
        );
    };

    let baseline_nodes =
        load_ledger_nodes_from_dir_with_write_guard(&write_guard, &graph_dir)?;

    let baseline_last_id = baseline_nodes.last().map_or(0, |n| n.id);
    let baseline_ledger_sha256 = compute_ledger_dir_sha256(&graph_dir)?;
    ensure!(
        baseline_last_id == last_committed.final_last_id
            && baseline_ledger_sha256 == last_committed.final_ledger_sha256,
        "CRITICAL: Current ledger baseline (last_id=l{}, sha256={}) does not match latest BATCH_COMMITTED (last_id=l{}, sha256={})",
        baseline_last_id,
        baseline_ledger_sha256,
        last_committed.final_last_id,
        last_committed.final_ledger_sha256
    );

    if let Some((manifest, _)) = manifest_ref {
        ensure!(
            baseline_last_id == manifest.baseline_last_id
                && baseline_nodes.len() == manifest.baseline_node_count
                && baseline_ledger_sha256 == manifest.baseline_ledger_sha256,
            "CRITICAL: Required manifest {} baseline mismatch: expected (last_id=l{}, count={}, sha256={}), found (last_id=l{}, count={}, sha256={})",
            manifest.manifest_id,
            manifest.baseline_last_id,
            manifest.baseline_node_count,
            manifest.baseline_ledger_sha256,
            baseline_last_id,
            baseline_nodes.len(),
            baseline_ledger_sha256
        );
    }

    let (planned_items, actual_input_sha256s, payload) =
        planner_fn(&write_guard, &baseline_nodes, &parsed.committed_pairs)?;

    let planned_nodes = parse_planned_items_to_nodes(&planned_items)?;
    let mut updated_nodes = baseline_nodes.clone();
    updated_nodes.extend(planned_nodes.iter().cloned());
    let requires_created_ns =
        resolve_ctbnbdl_framing_dcs_from_nodes(&updated_nodes)
            .map_or(true, |f| f.section_node_creation_time.is_some());
    if requires_created_ns {
        for node in &planned_nodes {
            ensure!(
                node.created_ns.is_some(),
                "CRITICAL: Planned ledger node l{} is missing required @created_ns creation timestamp",
                node.id
            );
        }
    }
    verify_nodes_append_only_against_baseline(
        "existing working-tree ledger",
        &baseline_nodes,
        &updated_nodes,
    )?;

    let final_last_id = updated_nodes.last().map_or(0, |n| n.id);
    let final_ledger_sha256 = compute_nodes_slice_ledger_sha256(&updated_nodes);

    if let Some((manifest, _)) = manifest_ref {
        ensure!(
            actual_input_sha256s == manifest.pinned_input_sha256s,
            "CRITICAL: Pinned input SHA-256 mismatch for manifest {}: expected {:?}, found {:?}",
            manifest.manifest_id,
            manifest.pinned_input_sha256s,
            actual_input_sha256s
        );
        let planned_norm: Vec<PlannedLedgerItem> = planned_items
            .iter()
            .map(PlannedLedgerItem::normalized_for_journal)
            .collect();
        let manifest_norm: Vec<PlannedLedgerItem> = manifest
            .planned_items
            .iter()
            .map(PlannedLedgerItem::normalized_for_journal)
            .collect();
        ensure!(
            final_last_id == manifest.final_last_id
                && updated_nodes.len() == manifest.final_node_count
                && final_ledger_sha256 == manifest.final_ledger_sha256
                && planned_norm == manifest_norm,
            "CRITICAL: Planned transaction output (final_last_id=l{}, count={}, sha256={}, items={}) does not match required manifest {} (final_last_id=l{}, count={}, sha256={}, items={})",
            final_last_id,
            updated_nodes.len(),
            final_ledger_sha256,
            planned_norm.len(),
            manifest.manifest_id,
            manifest.final_last_id,
            manifest.final_node_count,
            manifest.final_ledger_sha256,
            manifest_norm.len()
        );
    }

    let touched_chunks: HashSet<&str> = planned_items
        .iter()
        .map(|i| i.target_chunk.as_str())
        .collect();
    let files_written = touched_chunks.len();
    let appended_count = planned_items.len();

    if dry_run || (planned_items.is_empty() && manifest_ref.is_none()) {
        return Ok(DurableTransactionOutcome {
            resumed_or_already_committed: false,
            files_written: 0,
            appended_count,
            total_nodes: updated_nodes.len(),
            planner_payload: Some(payload),
        });
    }

    let batch_id = if let Some((manifest, _)) = manifest_ref {
        format!("{batch_id_prefix}-{}-{final_last_id}", manifest.manifest_id)
    } else {
        format!("{batch_id_prefix}-{baseline_last_id}-{final_last_id}")
    };

    let journal_items: Vec<PlannedLedgerItem> = planned_items
        .iter()
        .map(PlannedLedgerItem::normalized_for_journal)
        .collect();

    let pending = JournalRecord {
        state: "BATCH_PENDING".to_string(),
        batch_id,
        kind: kind.to_string(),
        baseline_last_id,
        baseline_ledger_sha256,
        final_last_id,
        final_ledger_sha256,
        manifest_sha256: manifest_ref.map(|(_, s)| s.to_string()),
        items: journal_items,
        unsplit_bundles_sha256: BTreeMap::new(),
        active_bundles_sha256: BTreeMap::new(),
        history_bundles_sha256: BTreeMap::new(),
        record_sha256: String::new(),
    };
    append_journal_record(&journal_path, &pending, fault)?;

    recover_pending_ledger_journal_with_guard(
        &write_guard,
        repo_root,
        manifest_ref,
        false,
        fault,
    )?;

    Ok(DurableTransactionOutcome {
        resumed_or_already_committed: false,
        files_written,
        appended_count,
        total_nodes: updated_nodes.len(),
        planner_payload: Some(payload),
    })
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
                "ctb_journal_tx_test_{}_{}_{}",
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
    fn test_ctbnodes_subfolder_sharding_after_999_chunks_and_unsplit_bundle_append()
     {
        assert_eq!(
            format_chunk_rel_path(SYSTEM_REGION_START),
            "85899_34592.ctbnodes"
        );
        // 999th chunk (0-based 998): stays in root
        let id_999th = SYSTEM_REGION_START + 998 * 100;
        assert_eq!(format_chunk_rel_path(id_999th), "85900_34392.ctbnodes");
        // 1000th chunk (0-based 999): first chunk in subfolder `85900/`
        let id_1000th = SYSTEM_REGION_START + 999 * 100;
        assert_eq!(
            format_chunk_rel_path(id_1000th),
            "85900/85900_34492.ctbnodes"
        );
        // 1999th chunk (0-based 1998): last chunk in subfolder `85900/`
        let id_1999th = SYSTEM_REGION_START + 1998 * 100;
        assert_eq!(
            format_chunk_rel_path(id_1999th),
            "85900/85901_34392.ctbnodes"
        );
        // 2000th chunk (0-based 1999): first chunk in subfolder `85901/`
        let id_2000th = SYSTEM_REGION_START + 1999 * 100;
        assert_eq!(
            format_chunk_rel_path(id_2000th),
            "85901/85901_34492.ctbnodes"
        );

        let tmp = TempDir::new("subfolder_sharding_and_unsplit_append");
        let graph_dir = tmp.path().join("assets/data/graph");
        let total_nodes = 1000usize * 100 + 5; // 1001 chunks -> crosses 999 root chunks into `85900/`
        let nodes: Vec<LedgerNode> = (0..total_nodes)
            .map(|i| LedgerNode {
                id: SYSTEM_REGION_START + u128::try_from(i).unwrap(),
                tokens: vec![DcShorthand::Unicode(65)],
                comment: String::new(),
                created_ns: None,
            })
            .collect();
        let written =
            crate::ctbnbdl::write_ledger_nodes_to_dir(&graph_dir, &nodes)
                .unwrap();
        assert_eq!(written, 1001);
        assert!(graph_dir.join("85900_34392.ctbnodes").is_file());
        assert!(graph_dir.join("85900/85900_34492.ctbnodes").is_file());
        assert!(graph_dir.join("85900/85900_34592.ctbnodes").is_file());

        let loaded = load_ledger_nodes_from_dir_raw(&graph_dir).unwrap();
        assert_eq!(loaded.len(), nodes.len());
        assert_eq!(
            compute_ledger_dir_sha256(&graph_dir).unwrap(),
            compute_nodes_slice_ledger_sha256(&nodes)
        );

        // Verify unsplit bundle strictly appends bytes even when an earlier statement is retracted!
        let small_tmp = TempDir::new("unsplit_append_on_retract");
        let small_graph = small_tmp.path().join("assets/data/graph");
        let bundles_dir = bundles_dir_for_graph_dir(&small_graph);
        let real_nodes = load_ledger_nodes_from_dir_raw(
            &crate::find_repository_root_from(Path::new(env!(
                "CARGO_MANIFEST_DIR"
            )))
            .unwrap()
            .join("assets/data/graph"),
        )
        .unwrap();
        let framing =
            resolve_ctbnbdl_framing_dcs_from_nodes(&real_nodes).unwrap();
        let initial_small = vec![
            LedgerNode {
                id: SYSTEM_REGION_START,
                tokens: vec![
                    framing.is_instance_of,
                    framing.enclosing_document,
                    DcShorthand::Short(572),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_000),
            },
            LedgerNode {
                id: SYSTEM_REGION_START + 1,
                tokens: vec![
                    framing.has_a,
                    DcShorthand::Long(SYSTEM_REGION_START),
                    DcShorthand::Short(572),
                ],
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_001),
            },
        ];
        crate::ctbnbdl::write_ledger_nodes_to_dir(&small_graph, &initial_small)
            .unwrap();
        crate::ctbnbdl::compile_graph_bundles_from_ctbnodes_dir(
            &small_graph,
            &bundles_dir,
            framing,
        )
        .unwrap();
        let unsplit_path =
            bundles_dir.join(format_chunk_bundle_filename(SYSTEM_REGION_START));
        let before_bytes = fs::read(&unsplit_path).unwrap();

        // Now retract node `SYSTEM_REGION_START + 1`!
        let mut after_retract = initial_small.clone();
        after_retract.push(LedgerNode {
            id: SYSTEM_REGION_START + 2,
            tokens: vec![
                framing.retracts,
                framing.enclosing_document,
                DcShorthand::Long(SYSTEM_REGION_START + 1),
            ],
            comment: String::new(),
            created_ns: Some(1_700_000_000_000_000_002),
        });
        crate::ctbnbdl::write_ledger_nodes_to_dir(&small_graph, &after_retract)
            .unwrap();
        crate::ctbnbdl::compile_graph_bundles_from_ctbnodes_dir(
            &small_graph,
            &bundles_dir,
            framing,
        )
        .unwrap();
        let after_bytes = fs::read(&unsplit_path).unwrap();
        let (_, before_body_off) =
            crate::ctbnbdl::verify_ctbnbdl_preamble_body_sha256(&before_bytes)
                .unwrap()
                .expect("before_bytes must carry post-newline SHA-256 footer");
        let (_, after_body_off) =
            crate::ctbnbdl::verify_ctbnbdl_preamble_body_sha256(&after_bytes)
                .unwrap()
                .expect("after_bytes must carry post-newline SHA-256 footer");
        assert_eq!(before_body_off, after_body_off);
        assert!(
            after_bytes.len() > before_bytes.len()
                && after_bytes[after_body_off..]
                    .starts_with(&before_bytes[before_body_off..]),
            "Unsplit in-repo .ctbnbdl post-preamble node stream must remain a strict byte prefix even when an earlier statement is invalidated!"
        );
    }
}
