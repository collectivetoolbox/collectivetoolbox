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

//! Unified durable append-only journal (`graph-journal.jsonl`), single-inode reader/writer
//! `flock` guards on the repository's permanent graph lock, standalone pending-transaction
//! recovery, and full `.ctbnbdl` bundle `(id, tokens)` verification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::{
    CtbnbdlFramingDcs, DecodedBundleNode, GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR,
    GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR, GraphNode, MAX_BYTES_PER_BUNDLE,
    MAX_NODES_PER_BUNDLE, MAX_NODES_PER_CHUNK, SYSTEM_REGION_START,
    bundles_dir_for_graph_dir, checksums_dir_for_graph_dir,
    chunk_rel_path_from_graph_dir, decode_ctbnbdl_bundle_with_digests,
    encode_all_graph_bundle_sets_with_limits,
    format_checksum_chunk_rel_path, format_chunk_bundle_filename,
    format_chunk_rel_path, format_ctbnodes_lines, highwater_shadow_dirs,
    list_chunk_files, load_graph_nodes_from_dir_raw,
    load_graph_nodes_from_str, load_node_checksums_from_dir,
    parse_chunk_rel_path_start_id, partition_active_and_inactive_nodes_with,
    verify_nodes_append_only_against_baseline, write_chunk_file_append_only,
    write_ctbnbdl_bundles_to_dir, write_node_checksums_to_dir,
};
use crate::fs2::FileExt;
use crate::sha2::{Digest, Sha256};
use crate::shorthand::DcShorthand;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[path = "journal/recovery.rs"]
mod recovery;
pub use recovery::*;
#[path = "journal/transactions.rs"]
mod transactions;
pub use transactions::*;

/// Decodes a UTF-8 string value node from its token slice if all tokens are Unicode codepoints.
#[must_use]
pub fn decode_unicode_string_tokens(tokens: &[DcShorthand]) -> Option<String> {
    if tokens.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(tokens.len());
    for &tok in tokens {
        let DcShorthand::Unicode(cp) = tok else {
            return None;
        };
        let ch = char::from_u32(cp)?;
        out.push(ch);
    }
    Some(out)
}

/// Resolves active `@ident(...)` short-Dc and format-Dc bindings from an in-memory slice of
/// `.ctbnodes` [`GraphNode`]s by bootstrapping from `"ProgrammaticIdentifier"`.
#[allow(
    clippy::type_complexity,
    reason = "Private bootstrap tuple returns separate Short and Format identifier maps plus core revision Dcs"
)]
fn resolve_active_short_idents_from_nodes(
    nodes: &[GraphNode],
) -> Result<(
    HashMap<String, DcShorthand>,
    HashMap<String, DcShorthand>,
    DcShorthand,
    DcShorthand,
    DcShorthand,
)> {
    let mut strings_by_id: HashMap<u128, String> = HashMap::new();
    let mut tokens_by_id: HashMap<u128, &[DcShorthand]> =
        HashMap::with_capacity(nodes.len());

    for node in nodes {
        tokens_by_id.insert(node.id, node.tokens.as_slice());
        if let Some(s) = decode_unicode_string_tokens(&node.tokens) {
            strings_by_id.insert(node.id, s);
        }
    }

    let prog_ident_str_ids: HashSet<u128> = strings_by_id
        .iter()
        .filter_map(|(&id, s)| {
            if s == "ProgrammaticIdentifier" {
                Some(id)
            } else {
                None
            }
        })
        .collect();
    ensure!(
        !prog_ident_str_ids.is_empty(),
        "System graph is missing the \"ProgrammaticIdentifier\" string value node"
    );

    let mut bootstrap_triple: Option<(DcShorthand, DcShorthand, DcShorthand)> =
        None;
    for node in nodes {
        if let &[
            has_value_dc,
            DcShorthand::Long(claim_id),
            DcShorthand::Long(val_id),
        ] = node.tokens.as_slice()
        {
            if prog_ident_str_ids.contains(&val_id) {
                if let Some(&&[has_a_dc, subj, prop]) =
                    tokens_by_id.get(&claim_id)
                {
                    if subj == prop && matches!(subj, DcShorthand::Short(_)) {
                        bootstrap_triple = Some((has_a_dc, has_value_dc, prop));
                        break;
                    }
                }
            }
        }
    }

    let (has_a_dc, has_value_dc, prog_ident_dc) = bootstrap_triple.context(
        "Failed to bootstrap HasA, HasValue, and ProgrammaticIdentifier from system graph",
    )?;

    let extract_prog_ident_subj =
        |claim_tokens: &[DcShorthand]| -> Option<DcShorthand> {
            match claim_tokens {
                &[ha, subj, prop] | &[ha, _, subj, prop]
                    if ha == has_a_dc
                        && prop == prog_ident_dc
                        && matches!(
                            subj,
                            DcShorthand::Short(_) | DcShorthand::Format(_)
                        ) =>
                {
                    Some(subj)
                }
                _ => None,
            }
        };

    let mut raw_ident_to_short: HashMap<&str, DcShorthand> = HashMap::new();
    for node in nodes {
        if let &[pred, DcShorthand::Long(claim_id), DcShorthand::Long(str_id)] =
            node.tokens.as_slice()
        {
            if pred == has_value_dc {
                if let Some(claim_tokens) = tokens_by_id.get(&claim_id) {
                    if let Some(subj) = extract_prog_ident_subj(claim_tokens)
                        && matches!(subj, DcShorthand::Short(_))
                    {
                        if let Some(ident_str) = strings_by_id.get(&str_id) {
                            raw_ident_to_short.insert(ident_str.as_str(), subj);
                        }
                    }
                }
            }
        }
    }

    let sh_supersedes = *raw_ident_to_short
        .get("Supersedes")
        .context("Missing @ident(\"Supersedes\") in system graph")?;
    let sh_retracts = *raw_ident_to_short
        .get("Retracts")
        .context("Missing @ident(\"Retracts\") in system graph")?;
    let sh_enclosing_doc = *raw_ident_to_short
        .get("EnclosingDocument")
        .context("Missing @ident(\"EnclosingDocument\") in system graph")?;

    let mut inactive_ids: HashSet<u128> = HashSet::new();
    for node in nodes.iter().rev() {
        if inactive_ids.contains(&node.id) {
            continue;
        }
        if let &[verb, _subj, DcShorthand::Long(old_id)] =
            node.tokens.as_slice()
        {
            if verb == sh_supersedes || verb == sh_retracts {
                inactive_ids.insert(old_id);
            }
        }
    }

    let mut active_ident_to_short: HashMap<String, DcShorthand> =
        HashMap::new();
    let mut active_ident_to_format: HashMap<String, DcShorthand> =
        HashMap::new();
    for node in nodes {
        if inactive_ids.contains(&node.id) {
            continue;
        }
        if let &[pred, DcShorthand::Long(claim_id), DcShorthand::Long(str_id)] =
            node.tokens.as_slice()
        {
            if pred == has_value_dc && !inactive_ids.contains(&claim_id) {
                if let Some(claim_tokens) = tokens_by_id.get(&claim_id) {
                    if let Some(subj) = extract_prog_ident_subj(claim_tokens) {
                        if let Some(ident_str) = strings_by_id.get(&str_id) {
                            match subj {
                                DcShorthand::Short(_) => {
                                    active_ident_to_short
                                        .insert(ident_str.clone(), subj);
                                }
                                DcShorthand::Format(_) => {
                                    active_ident_to_format
                                        .insert(ident_str.clone(), subj);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    Ok((
        active_ident_to_short,
        active_ident_to_format,
        sh_supersedes,
        sh_retracts,
        sh_enclosing_doc,
    ))
}

/// Resolves the `CtbnbdlFramingDcs` from an in-memory slice of `.ctbnodes` [`GraphNode`]s
/// by bootstrapping from the `"ProgrammaticIdentifier"` string value node.
///
/// # Errors
/// Returns an error if `"ProgrammaticIdentifier"` or any required framing Dc identifier
/// cannot be resolved from `nodes`.
pub fn resolve_ctbnbdl_framing_dcs_from_nodes(
    nodes: &[GraphNode],
) -> Result<CtbnbdlFramingDcs> {
    let (
        active_ident_to_short,
        active_ident_to_format,
        sh_supersedes,
        sh_retracts,
        sh_enclosing_doc,
    ) = resolve_active_short_idents_from_nodes(nodes)?;

    let get_req = |ident: &str| -> Result<DcShorthand> {
        active_ident_to_short.get(ident).copied().with_context(|| {
            format!(
                "Missing required @ident(\"{ident}\") in system graph for ctbnbdl framing"
            )
        })
    };
    let get_req_fmt = |ident: &str| -> Result<DcShorthand> {
        active_ident_to_format.get(ident).copied().with_context(|| {
            format!(
                "Missing required format @ident(\"{ident}\") in system graph for ctbnbdl framing"
            )
        })
    };

    Ok(CtbnbdlFramingDcs {
        begin_node: get_req("BeginGraphNodeDefinition")?,
        end_node: get_req("EndGraphNodeDefinition")?,
        begin_checksummed_section: get_req("BeginChecksummedSection")?,
        end_checksummed_section: get_req("EndChecksummedSection")?,
        section_digest: get_req("SectionDigest")?,
        previous_section_digest: active_ident_to_short
            .get("PreviousSectionDigest")
            .copied(),
        begin_time_moment: get_req("BeginTimeMoment")?,
        end_time_moment: get_req("EndTimeMoment")?,
        section_node_creation_time: active_ident_to_short
            .get("SectionTimestampNodeCreationTime")
            .copied(),
        ns_since_epoch_format: get_req_fmt("NsSinceEpoch")?,
        sha256_format: get_req_fmt("Sha256")?,
        escape: get_req("Escape")?,
        evaluate_as_atom: get_req("EvaluateValueAsAtom")?,
        has_a: get_req("HasA")?,
        has_value: get_req("HasValue")?,
        preferred: get_req("Preferred")?,
        supersedes: sh_supersedes,
        retracts: sh_retracts,
        enclosing_document: sh_enclosing_doc,
        is_instance_of: get_req("IsInstanceOf")?,
        is_subtype_of: get_req("IsSubtypeOf")?,
        is_based_on: get_req("IsBasedOn")?,
        is_deprecated: get_req("IsDeprecated")?,
        is_closing_delimiter_for: get_req("IsClosingDelimiterFor")?,
        is_associated_with: get_req("IsAssociatedWith")?,
        is_deterministic: active_ident_to_short.get("IsDeterministic").copied(),
        is_member_of: active_ident_to_short.get("IsMemberOf").copied(),
    })
}

/// Relative path from the repository root to the unified durable graph journal.
pub const GRAPH_JOURNAL_REL_PATH: &str =
    "src/formats/dcdata/data-src/nodes/allocated/graph-journal.jsonl";

/// Relative path from the repository root to the local post-initialization marker.
pub const JOURNAL_INITIALIZED_REL_PATH: &str =
    "src/formats/dcdata/data-src/nodes/allocated/journal-initialized";

/// Relative path from the repository root to the shared permanent lock canary file.
pub const LOCK_CANARY_REL_PATH: &str =
    "src/formats/dcdata/data-src/nodes/graph.lock";

/// Exclusive writer lock guard (`flock(LOCK_EX)`) on the permanent graph lock.
#[derive(Debug)]
pub struct GraphWriteGuard {
    repo_root: PathBuf,
    file: File,
    locked: bool,
}

/// Shared reader lock guard (`flock(LOCK_SH)`) on the permanent graph lock.
#[derive(Debug)]
pub struct GraphReadGuard {
    repo_root: PathBuf,
    file: File,
    locked: bool,
}

fn is_readonly_fs_without_flock(
    canary_path: &Path,
    lock_err: &std::io::Error,
) -> bool {
    // On Darwin, ENOTSUP (45) is distinct from EOPNOTSUPP (102) and maps to
    // Uncategorized rather than ErrorKind::Unsupported in std.
    let is_flock_unsupported = lock_err.kind()
        == std::io::ErrorKind::Unsupported
        || (cfg!(target_os = "macos") && lock_err.raw_os_error() == Some(45));
    if !is_flock_unsupported {
        return false;
    }
    matches!(
        OpenOptions::new().write(true).open(canary_path),
        Err(ref write_err) if write_err.kind() == std::io::ErrorKind::ReadOnlyFilesystem
    )
}

fn open_or_create_lock_canary(repo_root: &Path) -> Result<File> {
    let canary_path = repo_root.join(LOCK_CANARY_REL_PATH);
    if !canary_path.exists() {
        if let Some(parent) = canary_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create {}", parent.display())
            })?;
        }
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&canary_path)
            .with_context(|| {
                format!(
                    "Failed to create lock canary {}",
                    canary_path.display()
                )
            })?;
    }
    OpenOptions::new()
        .read(true)
        .open(&canary_path)
        .with_context(|| {
            format!(
                "Failed to open lock canary {} for flock",
                canary_path.display()
            )
        })
}

impl GraphWriteGuard {
    /// Acquires an exclusive lock on the repository's permanent graph lock.
    pub fn acquire(repo_root: &Path) -> Result<Self> {
        Self::acquire_internal(repo_root, false)
    }

    fn acquire_internal(
        repo_root: &Path,
        allow_readonly_media: bool,
    ) -> Result<Self> {
        let canary_path = repo_root.join(LOCK_CANARY_REL_PATH);
        let file = open_or_create_lock_canary(repo_root)?;
        let locked = match file.lock_exclusive() {
            Ok(()) => true,
            Err(err)
                if allow_readonly_media
                    && is_readonly_fs_without_flock(&canary_path, &err) =>
            {
                false
            }
            Err(err) => {
                return Err(err).with_context(|| {
                    format!(
                        "Failed to acquire exclusive flock(LOCK_EX) on {}",
                        canary_path.display()
                    )
                });
            }
        };
        Ok(Self {
            repo_root: repo_root.to_path_buf(),
            file,
            locked,
        })
    }

    /// Returns the repository root protected by this write guard.
    #[must_use]
    pub fn repo_root(&self) -> &Path {
        &self.repo_root
    }
}

impl Drop for GraphWriteGuard {
    fn drop(&mut self) {
        if self.locked {
            let _ = FileExt::unlock(&self.file);
        }
    }
}

impl GraphReadGuard {
    /// Acquires a shared lock on the repository's permanent graph lock.
    pub fn acquire(repo_root: &Path) -> Result<Self> {
        let canary_path = repo_root.join(LOCK_CANARY_REL_PATH);
        let file = open_or_create_lock_canary(repo_root)?;
        let locked = match file.lock_shared() {
            Ok(()) => true,
            Err(err) if is_readonly_fs_without_flock(&canary_path, &err) => {
                false
            }
            Err(err) => {
                return Err(err).with_context(|| {
                    format!(
                        "Failed to acquire shared flock(LOCK_SH) on {}",
                        canary_path.display()
                    )
                });
            }
        };
        Ok(Self {
            repo_root: repo_root.to_path_buf(),
            file,
            locked,
        })
    }

    /// Returns the repository root protected by this read guard.
    #[must_use]
    pub fn repo_root(&self) -> &Path {
        &self.repo_root
    }
}

impl Drop for GraphReadGuard {
    fn drop(&mut self) {
        if self.locked {
            let _ = FileExt::unlock(&self.file);
        }
    }
}

/// Fault-injection hook for deterministic crash and recovery unit tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultInjectionPoint {
    /// Write only `bytes_to_keep` bytes of the `BATCH_PENDING` line (without trailing `\n`) and abort.
    TornPendingRecord {
        /// Number of prefix bytes of the serialized JSON line to write before aborting.
        bytes_to_keep: usize,
    },
    /// Abort during Phase 1 after appending `bytes_to_keep` bytes of `item_index`'s `.ctbnodes` line (without `\n`).
    TornChunkLine {
        /// Zero-based index of the item in `items` whose `.ctbnodes` line should be torn.
        item_index: usize,
        /// Number of prefix bytes of `raw_line` to write before aborting.
        bytes_to_keep: usize,
    },
    /// Abort during Phase 1 after item `item_index` has been appended to `.ctbnodes` and moved to `nodes/allocated/`.
    AfterItemAppendedAndMoved {
        /// Zero-based index of the item after which to abort.
        item_index: usize,
    },
    /// Abort after all items are written and moved, before invoking `fsync` on files and directories.
    BeforeFsync,
    /// Write only `bytes_to_keep` bytes of the `BATCH_COMMITTED` line (without trailing `\n`) and abort.
    TornCommittedRecord {
        /// Number of prefix bytes of the serialized JSON line to write before aborting.
        bytes_to_keep: usize,
    },
}

/// A single planned node append item in a durable graph transaction and/or manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedGraphItem {
    /// Allocated global node ID (`l<node_id>`).
    pub node_id: u128,
    /// Complete formatted `.ctbnodes` line (without trailing `\n`).
    pub raw_line: String,
    /// Target `.ctbnodes` chunk filename (e.g. `"85899_52392.ctbnodes"`).
    pub target_chunk: String,
    /// Optional parsed token strings (present in precomputed manifests).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<String>,
    /// Optional comment string (present in precomputed manifests).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub comment: String,
    /// Provenance owner (`"csv"` or `"manual"`).
    #[serde(default)]
    pub provenance: String,
    /// Optional human-readable rationale from `# @rationale:`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    /// Authorized active duplicate node IDs from `# @allow-duplicate-of:`.
    #[serde(default)]
    pub allow_duplicate_of: Vec<u128>,
    /// Source filename in `src/formats/dcdata/data-src/nodes/inbox/` (for `inbox_allocation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inbox_name: Option<String>,
    /// Destination filename in `src/formats/dcdata/data-src/nodes/allocated/` (for `inbox_allocation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allocated_name: Option<String>,
    /// Expected SHA-256 hex digest of the `.dcsh` source file (for `inbox_allocation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inbox_sha256: Option<String>,
    /// Optional full `.dcsh` file contents (used in precomputed transaction manifests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcsh_content: Option<String>,
}

impl PlannedGraphItem {
    fn from_node_unchecked(
        node: &GraphNode,
        provenance: String,
        rationale: Option<String>,
        allow_duplicate_of: Vec<u128>,
        inbox_name: Option<String>,
        allocated_name: Option<String>,
        inbox_sha256: Option<String>,
    ) -> Self {
        Self {
            node_id: node.id,
            raw_line: node.format_line(),
            target_chunk: chunk_filename_for_node_id(node.id),
            tokens: Vec::new(),
            comment: String::new(),
            provenance,
            rationale,
            allow_duplicate_of,
            inbox_name,
            allocated_name,
            inbox_sha256,
            dcsh_content: None,
        }
    }

    /// Formats a newly allocated [`GraphNode`] into its canonical [`PlannedGraphItem`],
    /// rejecting any node missing a `@created_ns` creation timestamp.
    pub fn from_new_node(
        node: &GraphNode,
        provenance: impl Into<String>,
        rationale: Option<String>,
        allow_duplicate_of: Vec<u128>,
        inbox_name: Option<String>,
        allocated_name: Option<String>,
        inbox_sha256: Option<String>,
    ) -> Result<Self> {
        ensure!(
            node.created_ns.is_some(),
            "CRITICAL: Planned new graph node l{} is missing required @created_ns creation timestamp",
            node.id
        );
        Ok(Self::from_node_unchecked(
            node,
            provenance.into(),
            rationale,
            allow_duplicate_of,
            inbox_name,
            allocated_name,
            inbox_sha256,
        ))
    }

    pub(super) fn from_recovered_csv_node(node: &GraphNode) -> Self {
        Self::from_node_unchecked(
            node,
            "csv".to_string(),
            None,
            Vec::new(),
            None,
            None,
            None,
        )
    }

    /// Returns a normalized copy without manifest-only staging fields (`tokens`, `comment`, `dcsh_content`)
    /// so `BATCH_PENDING.items` and `manifest.planned_items` can be compared structurally.
    #[must_use]
    pub fn normalized_for_journal(&self) -> Self {
        Self {
            node_id: self.node_id,
            raw_line: self.raw_line.clone(),
            target_chunk: self.target_chunk.clone(),
            tokens: Vec::new(),
            comment: String::new(),
            provenance: self.provenance.clone(),
            rationale: self.rationale.clone(),
            allow_duplicate_of: self.allow_duplicate_of.clone(),
            inbox_name: self.inbox_name.clone(),
            allocated_name: self.allocated_name.clone(),
            inbox_sha256: self.inbox_sha256.clone(),
            dcsh_content: None,
        }
    }
}

/// Precomputed deterministic transaction manifest used with `--require-manifest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionManifest {
    /// Human-readable manifest identifier.
    pub manifest_id: String,
    /// Transaction kind (`"inbox_allocation"` or `"csv_reconciliation"`).
    pub kind: String,
    /// Highest node ID in the baseline graph prior to this transaction.
    pub baseline_last_id: u128,
    /// Total node count in the baseline graph prior to this transaction.
    pub baseline_node_count: usize,
    /// Expected SHA-256 digest of the baseline `.ctbnodes` directory.
    #[serde(alias = "baseline_ledger_sha256")]
    pub baseline_graph_sha256: String,
    /// Highest node ID in the graph after this transaction completes.
    pub final_last_id: u128,
    /// Total node count in the graph after this transaction completes.
    pub final_node_count: usize,
    /// Expected SHA-256 digest of the `.ctbnodes` directory after this transaction completes.
    #[serde(alias = "final_ledger_sha256")]
    pub final_graph_sha256: String,
    /// Pinned SHA-256 digests of all input files (`nodes/inbox/*.dcsh` or CSV tables).
    pub pinned_input_sha256s: BTreeMap<String, String>,
    /// Ordered list of planned node allocations.
    pub planned_items: Vec<PlannedGraphItem>,
}

/// A single JSONL record (`BATCH_PENDING` or `BATCH_COMMITTED`) in `graph-journal.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalRecord {
    /// Record state: `"BATCH_PENDING"` or `"BATCH_COMMITTED"`.
    pub state: String,
    /// Unique batch identifier matching `BATCH_PENDING` and `BATCH_COMMITTED`.
    pub batch_id: String,
    /// Transaction kind: `"bootstrap_checkpoint"`, `"inbox_allocation"`, or `"csv_reconciliation"`.
    pub kind: String,
    /// Highest node ID before this batch.
    pub baseline_last_id: u128,
    /// SHA-256 digest of `.ctbnodes` chunks before this batch.
    #[serde(alias = "baseline_ledger_sha256")]
    pub baseline_graph_sha256: String,
    /// Highest node ID after this batch.
    pub final_last_id: u128,
    /// SHA-256 digest of `.ctbnodes` chunks after this batch.
    #[serde(alias = "final_ledger_sha256")]
    pub final_graph_sha256: String,
    /// Optional SHA-256 digest of the required `TransactionManifest` bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_sha256: Option<String>,
    /// Planned node items (recorded in `BATCH_PENDING`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<PlannedGraphItem>,
    /// SHA-256 digests of tracked unsplit `.ctbnbdl` bundles in `assets/data/graph-bundles/` (recorded in `BATCH_COMMITTED`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub unsplit_bundles_sha256: BTreeMap<String, String>,
    /// SHA-256 digests of live `.ctbnbdl` bundles in `assets/data/graph-bundles/split/live/` (recorded in `BATCH_COMMITTED`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub active_bundles_sha256: BTreeMap<String, String>,
    /// SHA-256 digests of historical `.ctbnbdl` bundles in `assets/data/graph-bundles/split/history/` (recorded in `BATCH_COMMITTED`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub history_bundles_sha256: BTreeMap<String, String>,
    /// Lowercase hex SHA-256 checksum over the canonical JSON serialization of this record with `record_sha256: ""`.
    pub record_sha256: String,
}

/// Recorded SHA-256 inventories for unsplit and split `.ctbnbdl` bundle directories.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompiledBundleDigests {
    /// SHA-256 digests of tracked unsplit `.ctbnbdl` files in `assets/data/graph-bundles/`.
    pub unsplit_bundles_sha256: BTreeMap<String, String>,
    /// SHA-256 digests of gitignored live `.ctbnbdl` files in `assets/data/graph-bundles/split/live/`.
    pub active_bundles_sha256: BTreeMap<String, String>,
    /// SHA-256 digests of gitignored historical `.ctbnbdl` files in `assets/data/graph-bundles/split/history/`.
    pub history_bundles_sha256: BTreeMap<String, String>,
}

impl JournalRecord {
    /// Computes the expected `record_sha256` over this record with `record_sha256` cleared.
    pub fn compute_expected_sha256(&self) -> Result<String> {
        let mut clone = self.clone();
        clone.record_sha256.clear();
        let json = serde_json::to_string(&clone)
            .context("Failed to serialize JournalRecord for checksum")?;
        Ok(sha256_bytes_hex(json.as_bytes()))
    }

    /// Computes the expected `record_sha256` using legacy pre-rename JSON keys
    /// (`baseline_ledger_sha256` / `final_ledger_sha256`) for historical journal lines.
    fn compute_legacy_expected_sha256(&self) -> Result<String> {
        let mut clone = self.clone();
        clone.record_sha256.clear();
        let json = serde_json::to_string(&clone)
            .context("Failed to serialize JournalRecord for legacy checksum")?
            .replacen(
                "\"baseline_graph_sha256\":",
                "\"baseline_ledger_sha256\":",
                1,
            )
            .replacen(
                "\"final_graph_sha256\":",
                "\"final_ledger_sha256\":",
                1,
            );
        Ok(sha256_bytes_hex(json.as_bytes()))
    }

    /// Populates `self.record_sha256` with the computed digest and returns `self`.
    pub fn with_computed_sha256(mut self) -> Result<Self> {
        self.record_sha256 = self.compute_expected_sha256()?;
        Ok(self)
    }

    /// Verifies that `self.record_sha256` matches `compute_expected_sha256()`.
    pub fn verify_sha256(&self) -> Result<()> {
        self.verify_sha256_inner(false)
    }

    /// Verifies `self.record_sha256` against the exact key names present in `raw_line`
    /// so pre-rename lines (`baseline_ledger_sha256` / `final_ledger_sha256`) continue
    /// to verify strictly while new lines use `baseline_graph_sha256` / `final_graph_sha256`.
    pub fn verify_sha256_for_line(&self, raw_line: &str) -> Result<()> {
        let uses_legacy_keys = raw_line.contains("\"baseline_ledger_sha256\":")
            || raw_line.contains("\"final_ledger_sha256\":");
        self.verify_sha256_inner(uses_legacy_keys)
    }

    fn verify_sha256_inner(&self, uses_legacy_keys: bool) -> Result<()> {
        ensure!(
            !self.record_sha256.is_empty(),
            "JournalRecord (batch_id={}, state={}) has empty record_sha256",
            self.batch_id,
            self.state
        );
        let expected = if uses_legacy_keys {
            self.compute_legacy_expected_sha256()?
        } else {
            self.compute_expected_sha256()?
        };
        ensure!(
            self.record_sha256 == expected,
            "CRITICAL: JournalRecord checksum mismatch for batch_id={} state={}: expected {}, found {}",
            self.batch_id,
            self.state,
            expected,
            self.record_sha256
        );
        Ok(())
    }
}

/// Parsed state of `graph-journal.jsonl`.
#[derive(Debug, Clone)]
pub struct ParsedJournal {
    /// Byte length of the validated `\n`-terminated prefix of `graph-journal.jsonl`.
    pub valid_prefix_len: usize,
    /// Unterminated trailing line fragment (not ending in `\n`), if a crash interrupted the last write.
    pub torn_trailing_fragment: Option<Vec<u8>>,
    /// All complete `\n`-terminated records, each verified with `verify_sha256()`.
    pub records: Vec<JournalRecord>,
    /// All completed `(BATCH_PENDING, BATCH_COMMITTED)` pairs in chronological order.
    pub committed_pairs: Vec<(JournalRecord, JournalRecord)>,
    /// Currently open `BATCH_PENDING` record at the end of the journal, if any.
    pub open_pending: Option<JournalRecord>,
    /// Most recent `BATCH_COMMITTED` record, if any.
    pub last_committed: Option<JournalRecord>,
}

/// Computes the lowercase hex SHA-256 digest of `bytes`.
#[must_use]
pub fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Computes the lowercase hex SHA-256 digest of a file on disk.
pub fn sha256_file_hex(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| {
        format!("Failed to read {} for SHA-256", path.display())
    })?;
    Ok(sha256_bytes_hex(&bytes))
}

/// Invokes `sync_all()` on a file path.
pub fn fsync_file(path: &Path) -> Result<()> {
    #[cfg(windows)]
    let f = OpenOptions::new().write(true).open(path).with_context(|| {
        format!("Failed to open {} for fsync", path.display())
    })?;
    #[cfg(not(windows))]
    let f = File::open(path).with_context(|| {
        format!("Failed to open {} for fsync", path.display())
    })?;
    f.sync_all()
        .with_context(|| format!("Failed to fsync {}", path.display()))
}

/// Invokes `sync_all()` on a directory path on Unix platforms.
///
/// Windows `FlushFileBuffers` does not support directory handles
/// (`ERROR_ACCESS_DENIED`); file and MFT entry durability on Windows is
/// flushed via `fsync_file`.
pub fn fsync_dir(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        let f = File::open(dir).with_context(|| {
            format!("Failed to open directory {} for fsync", dir.display())
        })?;
        f.sync_all().with_context(|| {
            format!("Failed to fsync directory {}", dir.display())
        })?;
    }
    Ok(())
}

/// Returns the `.ctbnodes` chunk relative path (`"85899_34592.ctbnodes"`, ..., `"85900/85900_34492.ctbnodes"`)
/// that owns `node_id`.
#[must_use]
pub fn chunk_filename_for_node_id(node_id: u128) -> String {
    let offset = node_id.saturating_sub(SYSTEM_REGION_START);
    // Reason for fallback: MAX_NODES_PER_CHUNK is the compile-time constant 100.
    let max_u128 = u128::try_from(MAX_NODES_PER_CHUNK).unwrap_or(100);
    // Reason for fallback: max_u128 is non-zero (100).
    let chunk_start = SYSTEM_REGION_START.saturating_add(
        offset
            .checked_div(max_u128)
            .unwrap_or(0)
            .saturating_mul(max_u128),
    );
    format_chunk_rel_path(chunk_start)
}

/// Computes the canonical SHA-256 digest over all `.ctbnodes` chunk files in `graph_dir`,
/// sorted by ascending chunk start ID (`rel_path\0content\0`).
pub fn compute_graph_dir_sha256(graph_dir: &Path) -> Result<String> {
    let files = list_chunk_files(graph_dir)?;
    let loaded: Vec<Result<Option<(String, Vec<u8>)>>> =
        super::parallel_indexed_map(&files, |_, path| {
            let Some(rel_name) = chunk_rel_path_from_graph_dir(graph_dir, path)
            else {
                return Ok(None);
            };
            let bytes = fs::read(path).with_context(|| {
                format!("Failed to read chunk {}", path.display())
            })?;
            Ok(Some((rel_name, bytes)))
        });

    let mut hasher = Sha256::new();
    for item_res in loaded {
        if let Some((rel_name, bytes)) = item_res? {
            hasher.update(rel_name.as_bytes());
            hasher.update(b"\0");
            hasher.update(&bytes);
            hasher.update(b"\0");
        }
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    Ok(out)
}

/// Computes the canonical `.ctbnodes` directory SHA-256 digest from an in-memory slice of `GraphNode`s.
#[must_use]
pub fn compute_nodes_slice_graph_sha256(nodes: &[GraphNode]) -> String {
    let chunks: Vec<&[GraphNode]> =
        nodes.chunks(MAX_NODES_PER_CHUNK).collect();
    let rendered_chunks: Vec<Option<(String, String)>> =
        super::parallel_indexed_map(&chunks, |_, chunk| {
            let first = chunk.first()?;
            let rel_name = format_chunk_rel_path(first.id);
            let content = format_ctbnodes_lines(chunk);
            Some((rel_name, content))
        });

    let mut hasher = Sha256::new();
    for (rel_name, content) in rendered_chunks.into_iter().flatten() {
        hasher.update(rel_name.as_bytes());
        hasher.update(b"\0");
        hasher.update(content.as_bytes());
        hasher.update(b"\0");
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// Computes a sorted map of `<filename>.ctbnbdl -> sha256_hex` for all `.ctbnbdl` files directly in `dir`.
pub fn compute_bundle_dir_sha256s(
    dir: &Path,
) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    if !dir.is_dir() {
        return Ok(map);
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)
        .with_context(|| format!("Failed to read {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("ctbnbdl") {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        entries.push((name.to_string(), path));
    }
    let hashed: Vec<Result<(String, String)>> =
        super::parallel_indexed_map(&entries, |_, (name, path)| {
            Ok((name.clone(), sha256_file_hex(path)?))
        });
    for res in hashed {
        let (name, sha) = res?;
        map.insert(name, sha);
    }
    Ok(map)
}

fn decode_bundle_dir_nodes_with_digests(
    dir: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<Vec<DecodedBundleNode>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut keyed_files: Vec<(u128, PathBuf)> = Vec::new();
    for entry in fs::read_dir(dir)
        .with_context(|| format!("Failed to read {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("ctbnbdl") {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let stem = name.strip_suffix(".ctbnbdl").unwrap_or(name);
        let digits: String = stem.chars().filter(|&c| c != '_').collect();
        let start_id: u128 = digits.parse().with_context(|| {
            format!(
                "Invalid .ctbnbdl bundle filename {} in {}",
                name,
                dir.display()
            )
        })?;
        keyed_files.push((start_id, path));
    }
    keyed_files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let decoded_batches: Vec<Result<(PathBuf, Vec<DecodedBundleNode>)>> =
        super::parallel_indexed_map(&keyed_files, |_, (_, path)| {
            let bytes = fs::read(path).with_context(|| {
                format!("Failed to read bundle {}", path.display())
            })?;
            let (_, decoded, _) =
                decode_ctbnbdl_bundle_with_digests(&bytes, framing)
                    .with_context(|| {
                        format!("Failed to decode bundle {}", path.display())
                    })?;
            Ok((path.clone(), decoded))
        });

    let mut all_nodes = Vec::new();
    let mut prev_id: Option<u128> = None;
    for batch_res in decoded_batches {
        let (path, decoded) = batch_res?;
        for entry in decoded {
            if let Some(prev) = prev_id {
                ensure!(
                    entry.node.id > prev,
                    "Decoded .ctbnbdl node IDs in {} are not strictly ascending: l{} followed by l{}",
                    path.display(),
                    prev,
                    entry.node.id
                );
            }
            prev_id = Some(entry.node.id);
            all_nodes.push(entry);
        }
    }
    Ok(all_nodes)
}

/// Verifies that the tracked unsplit bundles (`graph-bundles/*.ctbnbdl`) and, when present or required,
/// the gitignored split live (`graph-bundles/split/live/*.ctbnbdl`) and historical
/// (`graph-bundles/split/history/*.ctbnbdl`) bundles match `committed_nodes` in:
/// 1. Exact bundle inventory and file SHA-256 digests (when `expected_digests` are provided),
/// 2. Exact `(node.id, node.created_ns, &node.tokens)` sequence equality for unsplit bundles, and
/// 3. Disjoint strictly ascending node IDs, union equality, and active/inactive partition equality
///    for split bundles when `require_split` is `true` or `split/` exists on disk.
pub fn verify_compiled_bundles_match_graph(
    graph_dir: &Path,
    committed_nodes: &[GraphNode],
    framing: CtbnbdlFramingDcs,
    expected_digests: Option<&CompiledBundleDigests>,
    require_split: bool,
) -> Result<()> {
    fn project_node_id_tokens(
        slice: &[GraphNode],
    ) -> Vec<(u128, Option<i128>, &[crate::shorthand::DcShorthand])> {
        slice
            .iter()
            .map(|n| (n.id, n.created_ns, n.tokens.as_slice()))
            .collect()
    }

    fn project_decoded_id_tokens(
        slice: &[DecodedBundleNode],
    ) -> Vec<(u128, Option<i128>, &[crate::shorthand::DcShorthand])> {
        slice
            .iter()
            .map(|d| (d.node.id, d.node.created_ns, d.node.tokens.as_slice()))
            .collect()
    }

    let bundles_dir = bundles_dir_for_graph_dir(graph_dir);
    let actual_unsplit_sha256 = compute_bundle_dir_sha256s(&bundles_dir)?;
    if let Some(expected) = expected_digests
        && !expected.unsplit_bundles_sha256.is_empty()
    {
        ensure!(
            actual_unsplit_sha256 == expected.unsplit_bundles_sha256,
            "Unsplit .ctbnbdl bundle SHA-256 inventory in {} does not match BATCH_COMMITTED: expected {:?}, found {:?}",
            bundles_dir.display(),
            expected.unsplit_bundles_sha256,
            actual_unsplit_sha256
        );
    }

    let decoded_unsplit =
        decode_bundle_dir_nodes_with_digests(&bundles_dir, framing)?;
    let decoded_unsplit_pairs = project_decoded_id_tokens(&decoded_unsplit);
    let committed_pairs = project_node_id_tokens(committed_nodes);
    ensure!(
        decoded_unsplit_pairs == committed_pairs,
        "Decoded unsplit .ctbnbdl nodes ({} nodes) in {} do not match committed .ctbnodes graph ({} nodes) by (id, created_ns, tokens)",
        decoded_unsplit_pairs.len(),
        bundles_dir.display(),
        committed_pairs.len()
    );

    // Verify unbroken cross-fragment Git-style PreviousSectionDigest chain across unsplit bundles
    // whenever the bundle was compiled with PreviousSectionDigest links, and verify `graph-checksums/`.
    let unsplit_has_prev_chain = framing.previous_section_digest.is_some()
        && decoded_unsplit
            .get(1)
            .is_some_and(|d| d.previous_section_digest.is_some());
    if unsplit_has_prev_chain {
        let mut expected_prev: Option<[u8; 32]> = None;
        for entry in &decoded_unsplit {
            ensure!(
                entry.previous_section_digest == expected_prev,
                "Broken cross-bundle PreviousSectionDigest chain at node l{} in {}",
                entry.node.id,
                bundles_dir.display()
            );
            expected_prev = entry.section_digest;
        }
    }

    let checksums_dir = checksums_dir_for_graph_dir(graph_dir);
    if framing.previous_section_digest.is_some()
        && (checksums_dir.exists()
            || (require_split && unsplit_has_prev_chain))
    {
        let on_disk_checksums = load_node_checksums_from_dir(&checksums_dir)?;
        let expected_checksums: Vec<(u128, [u8; 32])> = decoded_unsplit
            .iter()
            .filter_map(|d| d.section_digest.map(|sha| (d.node.id, sha)))
            .collect();
        ensure!(
            on_disk_checksums == expected_checksums,
            "Node checksum lists in {} ({} entries) do not match verified .ctbnbdl section digests ({} entries)",
            checksums_dir.display(),
            on_disk_checksums.len(),
            expected_checksums.len()
        );
    }

    let live_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
    let history_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR);
    let split_present =
        require_split || live_dir.exists() || history_dir.exists();
    if !split_present {
        return Ok(());
    }

    let actual_active_sha256 = compute_bundle_dir_sha256s(&live_dir)?;
    let actual_history_sha256 = compute_bundle_dir_sha256s(&history_dir)?;

    if let Some(expected) = expected_digests {
        ensure!(
            actual_active_sha256 == expected.active_bundles_sha256,
            "Active .ctbnbdl bundle SHA-256 inventory in {} does not match BATCH_COMMITTED: expected {:?}, found {:?}",
            live_dir.display(),
            expected.active_bundles_sha256,
            actual_active_sha256
        );
        ensure!(
            actual_history_sha256 == expected.history_bundles_sha256,
            "Historical .ctbnbdl bundle SHA-256 inventory in {} does not match BATCH_COMMITTED: expected {:?}, found {:?}",
            history_dir.display(),
            expected.history_bundles_sha256,
            actual_history_sha256
        );
    }

    let decoded_active =
        decode_bundle_dir_nodes_with_digests(&live_dir, framing)?;
    let decoded_history =
        decode_bundle_dir_nodes_with_digests(&history_dir, framing)?;

    let active_ids: HashSet<u128> =
        decoded_active.iter().map(|d| d.node.id).collect();
    let history_ids: HashSet<u128> =
        decoded_history.iter().map(|d| d.node.id).collect();
    ensure!(
        active_ids.is_disjoint(&history_ids),
        "Active and historical .ctbnbdl bundles in {} are not disjoint!",
        bundles_dir.display()
    );

    let (expected_active, expected_history) =
        partition_active_and_inactive_nodes_with(committed_nodes, framing);

    let decoded_active_pairs = project_decoded_id_tokens(&decoded_active);
    let expected_active_pairs = project_node_id_tokens(&expected_active);
    ensure!(
        decoded_active_pairs == expected_active_pairs,
        "Decoded active .ctbnbdl nodes ({} nodes) in {} do not match expected active partition ({} nodes) by (id, created_ns, tokens)",
        decoded_active_pairs.len(),
        live_dir.display(),
        expected_active_pairs.len()
    );

    let decoded_history_pairs = project_decoded_id_tokens(&decoded_history);
    let expected_history_pairs = project_node_id_tokens(&expected_history);
    ensure!(
        decoded_history_pairs == expected_history_pairs,
        "Decoded historical .ctbnbdl nodes ({} nodes) in {} do not match expected inactive partition ({} nodes) by (id, created_ns, tokens)",
        decoded_history_pairs.len(),
        history_dir.display(),
        expected_history_pairs.len()
    );

    if unsplit_has_prev_chain {
        let mut merged_digests: Vec<(
            u128,
            Option<[u8; 32]>,
            Option<[u8; 32]>,
        )> = Vec::with_capacity(
            decoded_active.len().saturating_add(decoded_history.len()),
        );
        merged_digests.extend(decoded_active.iter().map(|d| {
            (d.node.id, d.previous_section_digest, d.section_digest)
        }));
        merged_digests.extend(decoded_history.iter().map(|d| {
            (d.node.id, d.previous_section_digest, d.section_digest)
        }));
        merged_digests.sort_by_key(|(id, _, _)| *id);
        let unsplit_digests: Vec<(u128, Option<[u8; 32]>, Option<[u8; 32]>)> =
            decoded_unsplit
                .iter()
                .map(|d| {
                    (d.node.id, d.previous_section_digest, d.section_digest)
                })
                .collect();
        ensure!(
            merged_digests == unsplit_digests,
            "Split active + history .ctbnbdl chained section digests do not match canonical unsplit digests!"
        );
    }

    let mut merged_decoded: Vec<(
        u128,
        Option<i128>,
        &[crate::shorthand::DcShorthand],
    )> = Vec::with_capacity(
        decoded_active_pairs
            .len()
            .saturating_add(decoded_history_pairs.len()),
    );
    merged_decoded.extend(decoded_active_pairs);
    merged_decoded.extend(decoded_history_pairs);
    merged_decoded.sort_by_key(|(id, _, _)| *id);

    ensure!(
        merged_decoded == committed_pairs,
        "Decoded active + history .ctbnbdl union ({} nodes) does not equal committed .ctbnodes graph ({} nodes) by (id, created_ns, tokens)",
        merged_decoded.len(),
        committed_pairs.len()
    );

    Ok(())
}

/// Loads `.ctbnodes` directly under an already-held `GraphWriteGuard` without opening a second lock fd
/// or running external reader-gate checks while `BATCH_PENDING` is open.
pub fn load_graph_nodes_from_dir_with_write_guard(
    _write_guard: &GraphWriteGuard,
    graph_dir: &Path,
) -> Result<Vec<GraphNode>> {
    load_graph_nodes_from_dir_raw(graph_dir)
}

/// Compiles `nodes` into tracked unsplit (`assets/data/graph-bundles/*.ctbnbdl`) and gitignored split
/// (`assets/data/graph-bundles/split/{live,history}/*.ctbnbdl`) bundles under an already-held
/// `GraphWriteGuard` directly from the validated in-memory `nodes` slice, `fsync`s all bundle files
/// and directories, updates `built/` staging directories if present, verifies the compiled bundles via
/// `verify_compiled_bundles_match_graph`, and returns [`CompiledBundleDigests`].
pub fn compile_nodes_slice_to_ctbnbdl_with_write_guard(
    write_guard: &GraphWriteGuard,
    nodes: &[GraphNode],
    graph_dir: &Path,
    framing: CtbnbdlFramingDcs,
) -> Result<CompiledBundleDigests> {
    let bundles_dir = bundles_dir_for_graph_dir(graph_dir);
    let sets = encode_all_graph_bundle_sets_with_limits(
        nodes,
        framing,
        MAX_NODES_PER_BUNDLE,
        MAX_BYTES_PER_BUNDLE,
    )?;
    write_ctbnbdl_bundles_to_dir(&bundles_dir, &sets.unsplit_bundles, true)?;
    for (first_id, _) in &sets.unsplit_bundles {
        let filename = format_chunk_bundle_filename(*first_id);
        fsync_file(&bundles_dir.join(filename))?;
    }
    fsync_dir(&bundles_dir)?;

    let split_live_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
    write_ctbnbdl_bundles_to_dir(&split_live_dir, &sets.active_bundles, true)?;
    for (first_id, _) in &sets.active_bundles {
        let filename = format_chunk_bundle_filename(*first_id);
        fsync_file(&split_live_dir.join(filename))?;
    }
    fsync_dir(&split_live_dir)?;

    let split_history_dir =
        bundles_dir.join(GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR);
    write_ctbnbdl_bundles_to_dir(
        &split_history_dir,
        &sets.history_bundles,
        true,
    )?;
    for (first_id, _) in &sets.history_bundles {
        let filename = format_chunk_bundle_filename(*first_id);
        fsync_file(&split_history_dir.join(filename))?;
    }
    fsync_dir(&split_history_dir)?;
    if let Some(split_root) = split_live_dir.parent() {
        fsync_dir(split_root)?;
    }

    if framing.previous_section_digest.is_some() {
        let checksums_dir = checksums_dir_for_graph_dir(graph_dir);
        write_node_checksums_to_dir(&checksums_dir, &sets.node_digests)?;
        for chunk in sets.node_digests.chunks(MAX_NODES_PER_CHUNK) {
            if let Some(&(first_id, _)) = chunk.first() {
                let rel = format_checksum_chunk_rel_path(first_id);
                let p = checksums_dir.join(&rel);
                fsync_file(&p)?;
            }
        }
        fsync_dir(&checksums_dir)?;
    }

    let runtime_graph_dir =
        write_guard.repo_root().join("built/assets/data/graph");
    if runtime_graph_dir.is_dir() {
        write_ctbnbdl_bundles_to_dir(
            &runtime_graph_dir,
            &sets.active_bundles,
            true,
        )?;
    }
    let staged_history_dir = write_guard
        .repo_root()
        .join("built/system_graph_history_assets/data/graph/system");
    if staged_history_dir.is_dir() {
        write_ctbnbdl_bundles_to_dir(
            &staged_history_dir,
            &sets.history_bundles,
            true,
        )?;
    }

    let digests = CompiledBundleDigests {
        unsplit_bundles_sha256: compute_bundle_dir_sha256s(&bundles_dir)?,
        active_bundles_sha256: compute_bundle_dir_sha256s(&split_live_dir)?,
        history_bundles_sha256: compute_bundle_dir_sha256s(&split_history_dir)?,
    };
    verify_compiled_bundles_match_graph(
        graph_dir,
        nodes,
        framing,
        Some(&digests),
        true,
    )?;
    Ok(digests)
}

/// Parses and validates `graph-journal.jsonl`:
/// - Any complete (`\n`-terminated) line that fails JSON parsing or `verify_sha256()` is rejected as hard corruption.
/// - Only an unterminated final line (not ending in `\n`) is reported in `torn_trailing_fragment`.
pub fn inspect_graph_journal(journal_path: &Path) -> Result<ParsedJournal> {
    let raw = fs::read(journal_path).with_context(|| {
        format!("Failed to read graph journal {}", journal_path.display())
    })?;

    let mut valid_prefix_len = 0usize;
    let mut torn_trailing_fragment: Option<Vec<u8>> = None;
    let mut records: Vec<JournalRecord> = Vec::new();

    for line_bytes in raw.split_inclusive(|&byte| byte == b'\n') {
        let offset = valid_prefix_len;
        if line_bytes.last() == Some(&b'\n') {
            let line_str = std::str::from_utf8(line_bytes)
                .with_context(|| {
                    format!(
                        "CRITICAL: Invalid UTF-8 in complete journal line in {} at byte offset {offset}",
                        journal_path.display()
                    )
                })?
                .trim_end_matches(['\r', '\n']);
            if !line_str.trim().is_empty() {
                let rec: JournalRecord = serde_json::from_str(line_str)
                    .with_context(|| {
                        format!(
                            "CRITICAL: Corrupted complete journal line in {} at byte offset {offset}",
                            journal_path.display()
                        )
                    })?;
                rec.verify_sha256_for_line(line_str).with_context(|| {
                    format!(
                        "CRITICAL: Checksum failure in complete journal record in {} at byte offset {offset}",
                        journal_path.display()
                    )
                })?;
                records.push(rec);
            }
            valid_prefix_len =
                valid_prefix_len.saturating_add(line_bytes.len());
        } else if !line_bytes.iter().all(u8::is_ascii_whitespace) {
            torn_trailing_fragment = Some(line_bytes.to_vec());
        }
    }

    let mut committed_pairs: Vec<(JournalRecord, JournalRecord)> = Vec::new();
    let mut open_pending: Option<JournalRecord> = None;
    let mut last_committed: Option<JournalRecord> = None;

    for (idx, rec) in records.iter().enumerate() {
        match rec.state.as_str() {
            "BATCH_PENDING" => {
                ensure!(
                    open_pending.is_none(),
                    "CRITICAL: Journal {} has consecutive BATCH_PENDING records without an intervening BATCH_COMMITTED (record index {idx}, batch_id={})",
                    journal_path.display(),
                    rec.batch_id
                );
                open_pending = Some(rec.clone());
            }
            "BATCH_COMMITTED" => {
                let Some(pending) = open_pending.take() else {
                    bail!(
                        "CRITICAL: Journal {} has orphan BATCH_COMMITTED at record index {idx} (batch_id={}) without matching BATCH_PENDING",
                        journal_path.display(),
                        rec.batch_id
                    );
                };
                ensure!(
                    pending.batch_id == rec.batch_id
                        && pending.kind == rec.kind
                        && pending.baseline_last_id == rec.baseline_last_id
                        && pending.baseline_graph_sha256
                            == rec.baseline_graph_sha256
                        && pending.final_last_id == rec.final_last_id
                        && pending.final_graph_sha256
                            == rec.final_graph_sha256
                        && pending.manifest_sha256 == rec.manifest_sha256,
                    "CRITICAL: BATCH_COMMITTED (batch_id={}) does not match preceding BATCH_PENDING (batch_id={}) in {}",
                    rec.batch_id,
                    pending.batch_id,
                    journal_path.display()
                );
                last_committed = Some(rec.clone());
                committed_pairs.push((pending, rec.clone()));
            }
            other => {
                bail!(
                    "CRITICAL: Unknown journal record state {:?} at index {idx} in {}",
                    other,
                    journal_path.display()
                );
            }
        }
    }

    Ok(ParsedJournal {
        valid_prefix_len,
        torn_trailing_fragment,
        records,
        committed_pairs,
        open_pending,
        last_committed,
    })
}

/// Truncates an unterminated trailing line from `journal_path` at `valid_prefix_len` and `fsync`s both file and parent directory.
pub fn repair_torn_journal_suffix(
    journal_path: &Path,
    valid_prefix_len: usize,
) -> Result<()> {
    let raw = fs::read(journal_path).with_context(|| {
        format!(
            "Failed to read {} for torn-suffix repair",
            journal_path.display()
        )
    })?;
    let prefix = raw.get(..valid_prefix_len).context(
        "valid_prefix_len exceeds journal file length during torn-suffix repair",
    )?;
    let tmp_path = journal_path.with_extension("jsonl.repair.tmp");
    {
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp_path)
            .with_context(|| {
                format!("Failed to create {}", tmp_path.display())
            })?;
        f.write_all(prefix)?;
        f.sync_all()?;
    }
    fs::rename(&tmp_path, journal_path).with_context(|| {
        format!(
            "Failed to replace {} with repaired journal {}",
            journal_path.display(),
            tmp_path.display()
        )
    })?;
    fsync_file(journal_path)?;
    if let Some(parent) = journal_path.parent() {
        fsync_dir(parent)?;
    }
    Ok(())
}

fn append_journal_record(
    journal_path: &Path,
    record: &JournalRecord,
    fault: Option<FaultInjectionPoint>,
) -> Result<()> {
    let record = record.clone().with_computed_sha256()?;
    let mut line = serde_json::to_string(&record)
        .context("Failed to serialize JournalRecord")?;
    line.push('\n');

    if let Some(parent) = journal_path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create {}", parent.display())
        })?;
    }

    let torn_len = match (record.state.as_str(), fault) {
        (
            "BATCH_PENDING",
            Some(FaultInjectionPoint::TornPendingRecord { bytes_to_keep }),
        )
        | (
            "BATCH_COMMITTED",
            Some(FaultInjectionPoint::TornCommittedRecord { bytes_to_keep }),
        ) => Some(bytes_to_keep),
        _ => None,
    };

    if let Some(keep) = torn_len {
        let clamped = keep.min(line.len().saturating_sub(1));
        let slice = line.as_bytes().get(..clamped).unwrap_or_default();
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(journal_path)
            .with_context(|| {
                format!("Failed to open {} for append", journal_path.display())
            })?;
        f.write_all(slice)?;
        f.sync_all()?;
        bail!(
            "Simulated fault injection: wrote torn {} record ({} bytes without newline)",
            record.state,
            slice.len()
        );
    }

    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(journal_path)
        .with_context(|| {
            format!("Failed to open {} for append", journal_path.display())
        })?;
    f.write_all(line.as_bytes())?;
    f.sync_all()?;
    if let Some(parent) = journal_path.parent() {
        fsync_dir(parent)?;
    }
    Ok(())
}

fn stamp_journal_initialized_marker(repo_root: &Path) -> Result<()> {
    let marker_path = repo_root.join(JOURNAL_INITIALIZED_REL_PATH);
    if let Some(parent) = marker_path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create {}", parent.display())
        })?;
    }
    if !marker_path.is_file() {
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&marker_path)
            .with_context(|| {
                format!("Failed to write {}", marker_path.display())
            })?;
        f.write_all(b"initialized\n")?;
        f.sync_all()?;
        if let Some(parent) = marker_path.parent() {
            fsync_dir(parent)?;
        }
    }
    Ok(())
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
    use super::super::{
        encode_nodes_to_ctbnbdl_bundles_with_limits,
        encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent,
    };
    use super::*;
    use crate::ctbnbdl::load_graph_nodes_from_dir;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEST_DIR_ID: AtomicUsize = AtomicUsize::new(1);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(prefix: &str) -> Self {
            let id = NEXT_TEST_DIR_ID.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "ctb_journal_test_{}_{}_{}",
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

        let all_nodes = load_graph_nodes_from_dir_raw(
            &real_root.join("assets/data/graph"),
        )
        .unwrap();
        let baseline_nodes: Vec<GraphNode> =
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
            let write_guard = GraphWriteGuard::acquire(root).unwrap();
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
        let write_guard = GraphWriteGuard::acquire(repo_root)?;
        let journal_path = repo_root.join(GRAPH_JOURNAL_REL_PATH);
        let init_marker = repo_root.join(JOURNAL_INITIALIZED_REL_PATH);
        ensure!(
            !init_marker.exists(),
            "CRITICAL: Graph journal {} is missing after initialization marker {} was already created!",
            journal_path.display(),
            init_marker.display()
        );
        let graph_dir = repo_root.join("assets/data/graph");
        let bundles_dir = bundles_dir_for_graph_dir(&graph_dir);
        let nodes = load_graph_nodes_from_dir_with_write_guard(
            &write_guard,
            &graph_dir,
        )?;
        let last_id = nodes.last().map(|n| n.id).unwrap_or(0);
        let actual_graph_sha256 = compute_graph_dir_sha256(&graph_dir)?;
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
        verify_compiled_bundles_match_graph(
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
            baseline_graph_sha256: actual_graph_sha256.clone(),
            final_last_id: last_id,
            final_graph_sha256: actual_graph_sha256.clone(),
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
            baseline_graph_sha256: actual_graph_sha256.clone(),
            final_last_id: last_id,
            final_graph_sha256: actual_graph_sha256,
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
    fn test_journal_initialization_and_missing_journal_rejection() {
        let tmp = setup_checkout_fixture();
        let root = tmp.path();
        let graph_dir = root.join("assets/data/graph");
        let journal_path = root.join(GRAPH_JOURNAL_REL_PATH);
        let init_marker = root.join(JOURNAL_INITIALIZED_REL_PATH);

        // Before journal exists, gated readers must reject the uninitialized checkout (never trusting a missing journal).
        let err = load_graph_nodes_from_dir(&graph_dir).unwrap_err();
        assert!(
            err.to_string().contains("is missing"),
            "Expected missing journal error before initialization, got: {err}"
        );

        // Write initial journal checkpoint under LOCK_EX.
        write_initial_checkpoint_for_test(root, true).unwrap();
        assert!(journal_path.is_file());
        assert!(init_marker.is_file());

        // Verify journal has BATCH_PENDING + BATCH_COMMITTED with items: [] and 17,833 nodes untouched.
        let parsed = inspect_graph_journal(&journal_path).unwrap();
        assert!(parsed.torn_trailing_fragment.is_none());
        assert!(parsed.open_pending.is_none());
        assert_eq!(parsed.records.len(), 2);
        assert_eq!(parsed.committed_pairs.len(), 1);
        assert_eq!(
            parsed.last_committed.as_ref().unwrap().batch_id,
            "bootstrap-a90464028"
        );

        // Now gated readers and dc_codegen succeed!
        let nodes = load_graph_nodes_from_dir(&graph_dir).unwrap();
        assert_eq!(nodes.len(), 17_833);
        let dc_code = crate::dc_codegen::generate_dc_code(&graph_dir).unwrap();
        assert!(dc_code.contains("pub const DC_RANGE"));

        // Delete graph-journal.jsonl after initialization and verify gated readers reject!
        fs::remove_file(&journal_path).unwrap();
        let err_reader = load_graph_nodes_from_dir(&graph_dir).unwrap_err();
        assert!(
            err_reader.to_string().contains("initialized_marker=true"),
            "Expected post-initialization missing journal error, got: {err_reader}"
        );
    }


    #[test]
    fn test_reject_tampered_graph_against_journal() {
        let temp_dir = setup_checkout_fixture();
        let root = temp_dir.path();
        write_initial_checkpoint_for_test(root, true).unwrap();

        // Tamper with a .ctbnodes chunk after journal commit and verify gated reader rejects it.
        let tail_chunk = root.join("assets/data/graph/85899_52392.ctbnodes");
        let mut content = fs::read_to_string(&tail_chunk).unwrap();
        content.push_str("l8589952425: 65 # tampered\n");
        fs::write(&tail_chunk, content).unwrap();
        let read_guard = GraphReadGuard::acquire(root).unwrap();
        let err_tampered =
            ensure_graph_journal_clean(root, &read_guard).unwrap_err();
        assert!(
            err_tampered
                .to_string()
                .contains("does not match latest BATCH_COMMITTED")
        );
    }

    #[test]
    fn test_bundle_verification_catches_token_and_partition_corruption_at_same_max_id()
     {
        let tmp = setup_checkout_fixture();
        let root = tmp.path();
        let graph_dir = root.join("assets/data/graph");
        write_initial_checkpoint_for_test(root, true).unwrap();

        let nodes = load_graph_nodes_from_dir_raw(&graph_dir).unwrap();
        let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&nodes).unwrap();

        // Corrupt a single token on an interior node (keeping the highest node ID l8589952424 unchanged!)
        // and re-encode the split live bundle.
        let bundles_dir = bundles_dir_for_graph_dir(&graph_dir);
        let split_live_dir = bundles_dir.join(GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
        let (mut active_nodes, _inactive_nodes) =
            partition_active_and_inactive_nodes_with(&nodes, framing);
        active_nodes[10].tokens =
            vec![crate::shorthand::DcShorthand::Unicode(999)];
        let corrupted_bundles =
            encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
                &active_nodes,
                framing,
                MAX_NODES_PER_BUNDLE,
                MAX_BYTES_PER_BUNDLE,
                nodes.iter().map(|n| n.id).max(),
            )
            .unwrap();
        write_ctbnbdl_bundles_to_dir(&split_live_dir, &corrupted_bundles, true)
            .unwrap();

        // Verify that both verify_compiled_bundles_match_graph (even without expected SHA-256 map)
        // and ensure_graph_journal_clean reject the corrupted bundle!
        let err_verify = verify_compiled_bundles_match_graph(
            &graph_dir, &nodes, framing, None, true,
        )
        .unwrap_err();
        assert!(
            err_verify
                .to_string()
                .contains("do not match expected active partition")
        );

        let read_guard = GraphReadGuard::acquire(root).unwrap();
        let err_gate =
            ensure_graph_journal_clean(root, &read_guard).unwrap_err();
        assert!(
            err_gate.to_string().contains("bundle SHA-256 inventory")
                || err_gate
                    .to_string()
                    .contains("do not match expected active partition")
        );

        // Also verify that on a fresh clone where gitignored `split/` is absent,
        // `ensure_graph_journal_clean` still passes by verifying tracked unsplit `graph-bundles/*.ctbnbdl`
        // AND catches corruption of the unsplit bundle!
        fs::remove_dir_all(bundles_dir.join("split")).unwrap();
        ensure_graph_journal_clean(root, &read_guard).unwrap();

        let mut tampered_unsplit = nodes.clone();
        tampered_unsplit[5].tokens =
            vec![crate::shorthand::DcShorthand::Unicode(888)];
        let bad_unsplit =
            encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent(
                &tampered_unsplit,
                framing,
                MAX_NODES_PER_BUNDLE,
                MAX_BYTES_PER_BUNDLE,
                None,
            )
            .unwrap();
        write_ctbnbdl_bundles_to_dir(&bundles_dir, &bad_unsplit, true).unwrap();
        let err_unsplit =
            ensure_graph_journal_clean(root, &read_guard).unwrap_err();
        assert!(
            err_unsplit.to_string().contains("Unsplit .ctbnbdl bundle")
                || err_unsplit
                    .to_string()
                    .contains("Decoded unsplit .ctbnbdl nodes")
        );
    }
}
