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

//! Runtime Seed Graph Loader & Index (Phase 2).
//!
//! Loads compiled `.ctbnbdl` (`CtbNodeBundle2` / `CtbNodeBundle1`) system graph
//! bundles from the runtime resource bundle (`data/graph/85899_34592.ctbnbdl`, etc.)
//! and indexes active statements, supersessions (`Dc 591`), retractions (`Dc 592`),
//! seed classification entities, value nodes, and `.Semantic:Pattern` rules at runtime.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use ctb_storage_minimal::global_graph_layout::{
    SYSTEM_REGION_END, SYSTEM_REGION_START,
};
use ctb_storage_minimal::shorthand::DcShorthand;
use ctb_utilities::format_id::{DC_COLLECTIVE_TOOLBOX, DC_UNICODE};

use crate::dc::{
    DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_ASSOCIATIVITY_GROUP,
    DC_BEGIN_BLOCK_COMMENT, DC_BEGIN_BLOCK_COMMENT_NEW_LINE,
    DC_BEGIN_ENUM_DECL, DC_BEGIN_IDENTIFIER, DC_BEGIN_LIST, DC_BEGIN_LITERAL,
    DC_BEGIN_MODULE, DC_BEGIN_NAMED_STRUCT_DECL,
    DC_BEGIN_POSITIONAL_STRUCT_DECL, DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_DECL,
    DC_BEGIN_SINGLE_LINE_COMMENT, DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE,
    DC_BEGIN_STAGER_MODULE, DC_BEGIN_TEST_BLOCK, DC_BEGIN_TYPE_DEF,
    DC_BEGIN_WASM_PROGRAM, DC_BIDIRECTIONAL_CLASS, DC_BOOLEAN_TRUE,
    DC_CANONICAL_DECOMPOSITION, DC_CANONICAL_NAME,
    DC_CHARACTER_GENERAL_CATEGORY, DC_CHARACTER_SCRIPT,
    DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE,
    DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE, DC_DATA_FORMAT_DESCRIPTION,
    DC_DC_DOCUMENT_EXECUTION_KERNEL, DC_DC_GENERAL_CATEGORY,
    DC_DECLARE_BRAND_TYPE, DC_DECLARE_CONST, DC_DECLARE_PUB, DC_DECOMPOSITION,
    DC_DESCRIPTION, DC_ENCLOSING_DOCUMENT, DC_END_ASSOCIATIVITY_GROUP,
    DC_END_BLOCK_COMMENT, DC_END_IDENTIFIER, DC_END_LIST, DC_END_LITERAL,
    DC_END_SINGLE_LINE_COMMENT, DC_END_TYPE_DEF, DC_END_WASM_PROGRAM,
    DC_ENTITY_TYPE, DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_HAS_A, DC_HAS_VALUE,
    DC_IN_CONTEXT_OF, DC_IS_ASSOCIATED_WITH, DC_IS_BASED_ON,
    DC_IS_DETERMINISTIC, DC_IS_INSTANCE_OF, DC_IS_STABLE, DC_MANUAL_ENTRY, DC_PATTERN_REPLACEMENT, DC_PREFERRED,
    DC_PROGRAMMATIC_IDENTIFIER, DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_REPLACEMENT,
    DC_RETRACTS, DC_ROUTINE_TEST_SUITE, DC_SEMANTIC_DECOMPOSITION,
    DC_SUPERSEDES, DC_SYNTAX_RULE, DC_THIS_ELEMENT, DC_TYPE_ANY,
    DC_TYPE_ATOM_DC, DC_TYPE_CONVERSION, DC_TYPE_ROUTINE, DC_UNICODE_SCRIPT,
    DcChar,
};
use crate::sha2::{Digest, Sha256};

use crate::graph_ledger::{
    ForEachTargetSpan, LedgerNode, MAX_NODES_PER_CHUNK, SeedEntityKey,
    chunk_filename_for_node_id, decode_ctbnbdl_bundle,
    decode_ctbnbdl_bundle_resilient, decode_integer_value_tokens,
    decode_string_value_tokens, find_closed_delimited_span,
    format_chunk_bundle_filename, format_chunk_filename,
    parse_chunk_bundle_filename_start_id, parse_for_each_statement_spans,
    parse_statement_tokens, single_valued_property_set,
};
pub use crate::support::seed_graph_reconstruct::ReconstructedNamedType;

/// Default glob pattern matching bundled active system graph `.ctbnbdl` files inside `ctoolbox.rsrc`.
pub const SEED_GRAPH_ASSET_GLOB: &str = "data/graph/*.ctbnbdl";

/// Default glob pattern matching optional historical/inactive system graph `.ctbnbdl` files
/// inside `system_graph_history.rsrc` (`assets/data/graph/system/*.ctbnbdl`).
pub const SYSTEM_GRAPH_HISTORY_ASSET_GLOB: &str = "data/graph/system/*.ctbnbdl";

/// Primary seed graph bundle asset key inside `ctoolbox.rsrc`.
pub const PRIMARY_SEED_GRAPH_ASSET_KEY: &str = "data/graph/85899_34592.ctbnbdl";

static SHARED_SEED_GRAPH: OnceLock<Result<Arc<SeedGraphIndex>, String>> =
    OnceLock::new();

#[must_use]
fn sh(dc: DcChar) -> DcShorthand {
    DcShorthand::from_global_id(dc.to_u128())
}

/// Active reified `Has a` (`Dc 584`) + `Has value` (`Dc 610`) property assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivePropertyValue {
    /// Node ID of the `584 <subject> <property>` (`Has a`) statement.
    pub has_a_id: u128,
    /// Node ID of the active `610 l<has_a_id> <value>` (`Has value`) statement.
    pub has_val_id: u128,
    /// Value token assigned by `has_val_id`.
    pub value: DcShorthand,
    /// Optional node ID of an active `584 l<has_a_id> 570` (`Preferred`) statement qualifying `has_a_id`.
    pub preferred_id: Option<u128>,
}

/// Executable implementation body attached to an active converter routine or
/// `.Formats:transformation` Format Dc in a [`SeedGraphIndex`] snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveConverterBody<'a> {
    /// Stage 0 `.WASM` decomposition (`Dc 1927`..`Dc 1928` or `wasm_routine`).
    Wasm(&'a [DcShorthand]),
    /// Stage 1 / Stage 2 lossless StageL/StageR Token-Dc decomposition.
    StageL(Vec<DcChar>),
}

/// Single active conversion edge (`[Dc 302 "Type conversion", src, dst]`) resolved from
/// [`SeedGraphIndex`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveConverterStep<'a> {
    /// Subject owning the converter (`DcShorthand::Format(_)` transformation or
    /// `DcShorthand::Long(_)` standalone `Routine` entity).
    pub subject: DcShorthand,
    /// Input format or starter Dc shorthand (`src` in `Dc 302 src dst`).
    pub src: DcShorthand,
    /// Output format or starter Dc shorthand (`dst` in `Dc 302 src dst`).
    pub dst: DcShorthand,
    /// Whether this converter or its decomposition carries `Dc 570 "Preferred"`.
    pub is_preferred: bool,
    /// Executable `.WASM` or StageL Token-Dc body.
    pub body: ActiveConverterBody<'a>,
}

/// Version tag mixed into offline native substitute bundle fingerprints whenever
/// [`discover_graph_wasm_substitute_snapshots`] or
/// [`SeedGraphIndex::discover_system_wasm_substitute_targets`] selection rules change.
pub const SYSTEM_WASM_SUBSTITUTE_DISCOVERY_VERSION: u32 = 6;

/// Classification of an auto-discovered runnable graph node or Dc eligible for
/// Guix-style native safe-Rust substitute compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemWasmSubstituteTargetKind {
    /// Trusted System execution kernel (`Dc 1936`), compiled via
    /// [`SeedGraphIndex::resolve_trusted_system_supervisor_bootstrap_tokens`].
    SupervisorKernel,
    /// Standalone uncontextualized `.WASM` module decomposition on a subject Dc.
    StandaloneWasm,
    /// Standalone unowned `.WASM` value node (`Dc 1927..Dc 1928`) directly in `LedgerNode`.
    StandaloneWasmValueNode {
        /// Global node ID of the `.WASM` value node.
        node_id: u128,
    },
    /// Active `[Dc 302 src dst]` converter implemented directly as `.WASM`.
    WasmConverter {
        /// Converter source format or starter Dc shorthand.
        src: DcShorthand,
        /// Converter destination format or starter Dc shorthand.
        dst: DcShorthand,
    },
    /// Active `[Dc 302 src dst]` converter implemented in StageL 3 (`l/u8 -> l/u8`).
    StageLConverter {
        /// Converter source format or starter Dc shorthand.
        src: DcShorthand,
        /// Converter destination format or starter Dc shorthand.
        dst: DcShorthand,
    },
    /// Active `[Dc 302 src dst]` converter implemented in StageR 3 (`l/u8 -> l/u8`).
    StageRConverter {
        /// Converter source format or starter Dc shorthand.
        src: DcShorthand,
        /// Converter destination format or starter Dc shorthand.
        dst: DcShorthand,
    },
    /// Standalone StageL 3 routine (`l/u8 -> l/u8`).
    StageLRoutineBytes,
    /// Standalone StageL 3 routine (`dcs -> dcs`).
    StageLRoutineDcs,
    /// Standalone StageR 3 routine (`l/u8 -> l/u8`).
    StageRRoutineBytes,
    /// Standalone StageR 3 routine (`dcs -> dcs`).
    StageRRoutineDcs,
    /// Standalone computable Dc document / template character owning an active
    /// decomposition containing at least one `"!C"` non-Unicode document control
    /// character (lowered via `f1682 "Dc string to StageR 3 Dcs"`).
    ComputableDcDocument,
}

impl SystemWasmSubstituteTargetKind {
    /// Compact 1-byte ABI classification tag (`1..=8`) distinguishing substitute
    /// invocation signatures (`SupervisorKernel`, `StandaloneWasm`, `StandaloneWasmValueNode`,
    /// `WasmConverter`, `StageL` bytes, `StageL`/`StageR` `dcs`, `StageR` bytes,
    /// `ComputableDcDocument`).
    #[must_use]
    pub const fn abi_kind_tag(&self) -> u8 {
        match self {
            Self::SupervisorKernel => 1,
            Self::StandaloneWasm => 2,
            Self::StandaloneWasmValueNode { .. } => 3,
            Self::WasmConverter { .. } => 4,
            Self::StageLConverter { .. } | Self::StageLRoutineBytes => 5,
            Self::StageLRoutineDcs | Self::StageRRoutineDcs => 6,
            Self::StageRConverter { .. } | Self::StageRRoutineBytes => 7,
            Self::ComputableDcDocument => 8,
        }
    }
}

/// Single auto-discovered graph target eligible for native safe-Rust
/// WebAssembly substitute compilation at a given snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemWasmSubstituteTarget {
    /// Canonical subject shorthand identifying this routine, converter, or value node.
    pub subject: DcShorthand,
    /// Resolved 128-bit global Document Character ID.
    pub global_id: u128,
    /// Defining graph value/statement node ID attributing this revision to a `.ctbnodes` chunk.
    pub defining_node_id: u128,
    /// Uniform `.ctbnodes` chunk stem (e.g. `"85899_75792"` -> `"85899_75792.generated.rs"`).
    pub chunk_prefix: String,
    /// How this target should be lowered to an uninstrumented `.wasm` module.
    pub kind: SystemWasmSubstituteTargetKind,
}

/// Vantage-point-agnostic runnable WebAssembly snapshot discovered across all
/// revisions present in an arbitrary [`LedgerNode`] slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphWasmSubstituteSnapshot {
    /// Discovered runnable target and its `.ctbnodes` chunk attribution.
    pub target: SystemWasmSubstituteTarget,
    /// Snapshot watermark node ID at which this exact revision closure is evaluated.
    pub pin_node_id: u128,
    /// Whether this exact revision closure is active at the final node of the input slice.
    pub is_head: bool,
    /// Deterministic SHA-256 hex digest of this target's semantic source + compiler closure.
    pub revision_sha256_hex: String,
    /// Inclusive `[min_pin_node_id, max_pin_node_id]` spans within the input ledger slice
    /// during which this exact revision closure is active and untouched by subsequent code edits.
    pub active_pin_spans: Vec<(u128, u128)>,
}

/// Returns the uniform `.ctbnodes` chunk stem (e.g. `"85899_75792"`) owning `node_id`.
///
/// System-block node IDs align to `SYSTEM_REGION_START` via [`chunk_filename_for_node_id`];
/// node IDs in any other graph block align to `MAX_NODES_PER_CHUNK` boundaries via
/// [`format_chunk_filename`].
#[must_use]
pub fn substitute_chunk_prefix_for_node_id(node_id: u128) -> String {
    let filename =
        if (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&node_id) {
            chunk_filename_for_node_id(node_id)
        } else {
            // Reason for fallback: MAX_NODES_PER_CHUNK is a small usize constant (100) that always fits in u128.
            let max_u128 = u128::try_from(MAX_NODES_PER_CHUNK).unwrap_or(100);
            // Reason for fallback: max_u128 >= 1 so checked_div never divides by zero.
            let chunk_start = node_id
                .checked_div(max_u128)
                .unwrap_or(0)
                .saturating_mul(max_u128);
            format_chunk_filename(chunk_start)
        };
    // Reason for fallback: format_chunk_filename always ends with ".ctbnodes".
    let stem = filename.strip_suffix(".ctbnodes").unwrap_or(&filename);
    // Reason for fallback: unsharded root-level chunk filenames contain no '/' directory separator and are already the bare chunk stem.
    stem.rsplit_once('/')
        .map_or(stem, |(_, base)| base)
        .to_owned()
}

/// Decoupled non-executable metadata attached to a StageL/StageR routine entity
/// (`Dc 2240..2241` decomposition) in a [`SeedGraphIndex`] snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StagelRoutineGraphMeta {
    /// Whether the routine is exported (`pub` or `pub dc/<shorthand>`) or a direct value node.
    pub is_pub: bool,
    /// Optional `Dc 574` `"Programmatic identifier"` string on the subject.
    pub name: Option<String>,
    /// Optional PSR-4 namespace segments (`Dc 646` context on `574` for `pub`, or `Dc 598` for private).
    pub home_namespace: Option<Vec<String>>,
    /// Optional `Dc 573` `"Description"` doc-comment text on `Long` routine entities.
    pub description: Option<String>,
    /// Optional expanded `Dc 2206..2207` inline test suite tokens (`Dc 1942` `"Routine test suite"`).
    pub test_suite_tokens: Option<Vec<DcChar>>,
}

/// Runtime index over the System-block seed graph (`8589934592..=12884901887`).
#[derive(Debug, Clone)]
pub struct SeedGraphIndex {
    /// Monotonic process-unique identifier for fast per-snapshot memoization keys.
    pub(crate) instance_id: u64,
    /// All loaded `LedgerNode`s in ascending ID order.
    pub(crate) nodes: Vec<LedgerNode>,
    /// Maps node ID (`u128`) to its index in `nodes`.
    pub(crate) node_index_by_id: HashMap<u128, usize>,
    /// Maps a superseded node ID (`old_id`) to the statement node ID (`new_id`)
    /// that superseded it via an active `591 <new_id> l<old_id>` (`Supersedes`) statement.
    pub(crate) superseded_by: HashMap<u128, u128>,
    /// Maps a retracted node ID (`old_id`) to the statement node ID (`retract_id`)
    /// that retracted it via an active `592 615 l<old_id>` (`Retracts`) statement.
    pub(crate) retracted_by: HashMap<u128, u128>,
    /// Set of all inactive node IDs (superseded or retracted).
    pub(crate) inactive_ids: HashSet<u128>,
    /// Decoded UTF-8 strings for string value nodes, keyed by `u128` node ID.
    pub(crate) string_by_node_id: HashMap<u128, String>,
    /// Decoded unsigned integers for `6 f199 .. 7` value nodes, keyed by `u128` node ID.
    pub(crate) integer_by_node_id: HashMap<u128, u128>,
    /// Maps a `SeedEntityKey` (`BidiClass`, `GeneralCategory`, `Script`, `NamedConstruct`)
    /// to its allocated `u128` node ID.
    pub(crate) seed_entity_ids: HashMap<SeedEntityKey, u128>,
    /// Reverse lookup from allocated `u128` node ID to its `SeedEntityKey`.
    pub(crate) seed_entity_by_id: HashMap<u128, SeedEntityKey>,
    /// Active single-valued properties: `(subject, prop_token) -> (has_a_id, has_val_id, current_val_token)`.
    pub(crate) active_single_props:
        BTreeMap<(DcShorthand, DcShorthand), (u128, u128, DcShorthand)>,
    /// All active single-valued property assignments per `(subject, prop_token)` in ascending `has_a_id` order.
    pub(crate) single_props_by_subj_prop:
        BTreeMap<(DcShorthand, DcShorthand), Vec<(u128, u128, DcShorthand)>>,
    /// Active multi-valued properties: `(subject, prop_token, val_token) -> (has_a_id, has_val_id)`.
    pub(crate) active_multi_props:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), (u128, u128)>,
    /// Active `584 l<has_a_id> 570` (`Preferred`) qualifiers on multi-valued properties:
    /// `(subject, prop_token, val_token) -> pref_qual_id`.
    pub(crate) active_multi_preferred:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128>,
    /// Active multi-valued properties grouped by `(subject, prop_token)` in ascending `has_a_id` order
    /// (with `Preferred`-qualified entries placed first).
    pub(crate) multi_props_by_subj_prop:
        HashMap<(DcShorthand, DcShorthand), Vec<ActivePropertyValue>>,
    /// Active `<prefer>` replacements: `(subject, val_token) -> (has_a_id, has_val_id, pref_qual_id)`.
    pub(crate) active_preferred:
        BTreeMap<(DcShorthand, DcShorthand), (u128, u128, u128)>,
    /// All active `<prefer>` replacement triples per `(subject, val_token)` in ascending `has_a_id` order.
    pub(crate) preferred_all_by_subj_val:
        BTreeMap<(DcShorthand, DcShorthand), Vec<(u128, u128, u128)>>,
    /// Active `<prefer>` replacement values grouped by `subject` in ascending `has_a_id` order.
    pub(crate) preferred_by_subject: HashMap<DcShorthand, Vec<DcShorthand>>,
    /// Active direct binary statements: `(verb, subject, object) -> stmt_id`.
    pub(crate) active_direct_stmts:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128>,
    /// All active direct binary statement node IDs per `(verb, subject, object)` in ascending `stmt_id` order.
    pub(crate) direct_stmts_all:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), Vec<u128>>,
    /// Active direct `Dc 638` ForEach statements (excluding `Has a` / provenance):
    /// `(inner_verb, inner_subj, inner_obj, list_type, spans) -> stmt_id`.
    pub(crate) active_for_each_stmts: BTreeMap<
        (
            DcShorthand,
            DcShorthand,
            DcShorthand,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        ),
        u128,
    >,
    /// All active direct `Dc 638` ForEach statement node IDs per key in ascending `stmt_id` order.
    pub(crate) for_each_stmts_all: BTreeMap<
        (
            DcShorthand,
            DcShorthand,
            DcShorthand,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        ),
        Vec<u128>,
    >,
    /// Compact span summary `(stmt_id, inner_subj, spans)` for all non-revision `Dc 638` statements,
    /// avoiding eager expansion of large range distributions into `subject_all_stmt_ids`.
    pub(crate) all_for_each_stmt_spans:
        Vec<(u128, DcShorthand, Vec<ForEachTargetSpan>)>,
    /// Active direct binary statement objects grouped by `(verb, subject)` in ascending `stmt_id` order.
    pub(crate) direct_objects_by_verb_subj:
        HashMap<(DcShorthand, DcShorthand), Vec<DcShorthand>>,
    /// Active direct binary statement subjects grouped by `(verb, object)` in ascending `stmt_id` order.
    pub(crate) direct_subjects_by_verb_obj:
        HashMap<(DcShorthand, DcShorthand), Vec<DcShorthand>>,
    /// Active statement node IDs that are structurally orphaned (e.g. an active `584` property
    /// statement with no active `610` value). Multiple active statements for the same property or
    /// on the same `584` node are NOT shadowed here; all remain active in the index.
    pub(crate) orphaned_stmt_ids: Vec<u128>,
    /// In-graph provenance (`Dc 635` `"Collective Toolbox seed graph data source"`) mapped from
    /// target node ID (`u128`) to its declared data source token (e.g. `Dc 636` or `Dc 637`).
    pub(crate) node_data_source: HashMap<u128, DcShorthand>,
    /// Active statement node IDs (`Dc 638` `"For each"`, `Dc 584` `"Has a"`, and `Dc 610` `"Has value"`)
    /// that assert `Dc 635` `"Collective Toolbox seed graph data source"`.
    pub(crate) provenance_stmt_ids: HashSet<u128>,
    /// Set of node IDs loaded from the host-authenticated bundled asset (`ctoolbox.rsrc` /
    /// `system_graph_history.rsrc`), distinguishing bundled System authority from extra or
    /// unbundled resources (such as Wikidata).
    pub(crate) bundled_origin_node_ids: HashSet<u128>,
    /// `true` when loaded from the runtime asset bundle (`ctoolbox.rsrc` /
    /// `system_graph_history.rsrc`), rather than constructed from an in-memory
    /// or synthetic `LedgerNode` slice.
    pub(crate) from_asset_bundle: bool,
    /// Maps a superseded node ID (`old_id`) to the statement node ID (`supersede_stmt_id`)
    /// of the `Dc 591` `"Supersedes"` statement itself.
    pub(crate) superseding_stmt_by_old_id: HashMap<u128, u128>,
    /// All active `Dc 635` `"Collective Toolbox seed graph data source"` assertions targeting
    /// a node ID (`target_node_id -> Vec<(has_a_stmt_id, has_val_stmt_id, data_source_tok)>`).
    pub(crate) node_provenance_assertions:
        HashMap<u128, Vec<(u128, u128, DcShorthand)>>,
    /// All statement node IDs (active or inactive) whose subject is `subj`.
    pub(crate) subject_all_stmt_ids: HashMap<DcShorthand, Vec<u128>>,
    /// All `Dc 610` `"Has value"` statement nodes (`(has_val_id, val_tok)`, active or inactive)
    /// targeting a `Dc 584` / `Dc 638` statement node ID (`has_a_id`).
    pub(crate) has_val_stmt_ids_by_has_a:
        HashMap<u128, Vec<(u128, DcShorthand)>>,
    /// Highest allocated node ID in the System block at the time the graph bundle was created
    /// (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`).
    pub(crate) system_block_most_recent_node_id: Option<u128>,
    /// Active non-seed entity nodes (`Dc 586` `"Is an instance of"` `Dc 615` `"Enclosing document"` `<class_tok>`),
    /// mapped from entity `u128` node ID to `<class_tok>`.
    pub(crate) entity_class_by_id: HashMap<u128, DcShorthand>,
    /// Semantics-free raw node token posting index (populated lazily on first raw query).
    pub(crate) raw_posting_index: std::sync::OnceLock<RawNodePostingIndex>,
    /// Cached result of [`Self::is_pure_bundled_system_snapshot`].
    pub(crate) pure_bundled_snapshot: std::sync::OnceLock<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct RawNodePostingIndex {
    /// Exact verbatim token slice -> all node IDs in ascending `node.id` order (active or inactive).
    pub(crate) by_exact_tokens: HashMap<Vec<DcShorthand>, Vec<u128>>,
    /// Distinct token occurring anywhere in `node.tokens` -> sorted ascending indices into `nodes`.
    pub(crate) by_token: HashMap<DcShorthand, Vec<u32>>,
}

impl RawNodePostingIndex {
    fn build(nodes: &[LedgerNode]) -> Self {
        let mut by_exact_tokens: HashMap<Vec<DcShorthand>, Vec<u128>> =
            HashMap::with_capacity(nodes.len());
        let mut by_token: HashMap<DcShorthand, Vec<u32>> = HashMap::new();
        for (idx, node) in nodes.iter().enumerate() {
            by_exact_tokens
                .entry(node.tokens.clone())
                .or_default()
                .push(node.id);
            let Ok(idx_u32) = u32::try_from(idx) else {
                continue;
            };
            for &tok in &node.tokens {
                let list = by_token.entry(tok).or_default();
                if list.last().copied() != Some(idx_u32) {
                    list.push(idx_u32);
                }
            }
        }
        for ids in by_exact_tokens.values_mut() {
            ids.shrink_to_fit();
        }
        for idxs in by_token.values_mut() {
            idxs.shrink_to_fit();
        }
        Self {
            by_exact_tokens,
            by_token,
        }
    }
}

/// Verified resolution of an unpinned 1-Short-Dc System supervisor entry document
/// against the application-bundled System-block seed graph (`ctoolbox.rsrc`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedSystemSupervisorResolution {
    /// Unpinned Short Dc entry character that was resolved.
    pub entry_dc: DcChar,
    /// Active System-block statement node ID (`Dc 584` `"Has a"` or `Dc 594` `"Syntax rule"`)
    /// binding `entry_dc` to its active definition.
    pub statement_node_id: u128,
    /// Active `Dc 610` `"Has value"` statement node ID assigning the definition node to `statement_node_id`.
    pub value_statement_node_id: u128,
    /// Active System-block definition node ID (`Dc 1927` `"Begin WASM program"` or routine node)
    /// representing the resolved supervisor revision.
    pub supervisor_revision_node_id: u128,
    /// Highest allocated System-block node ID (`HEAD` watermark) of the trusted graph.
    pub system_head_node_id: u128,
    /// Deterministically sorted list of all transitive System-block dependency node IDs
    /// reachable from the supervisor definition (including `supervisor_revision_node_id`).
    pub dependency_snapshot_node_ids: Vec<u128>,
    /// Raw `.WASM` / supervisor definition tokens from `supervisor_revision_node_id`.
    pub definition_tokens: Vec<DcShorthand>,
}

/// Parses a `Dc 348 "Ambiguous values"` list node (`348 310 275 l<cand_1> 312 l<cand_2> ... 311`)
/// into its ordered candidate node IDs.
#[must_use]
pub fn parse_ambiguous_values_tokens(
    tokens: &[DcShorthand],
) -> Option<Vec<u128>> {
    let sh_ambiguous = DcShorthand::Short(348);
    let sh_begin_list = sh(DC_BEGIN_LIST);
    let sh_end_list = sh(DC_END_LIST);
    let sh_graph_node = DcShorthand::Short(275);
    let sh_list_sep = DcShorthand::Short(312);
    if tokens.len() < 4
        || tokens.first() != Some(&sh_ambiguous)
        || tokens.get(1) != Some(&sh_begin_list)
        || tokens.last() != Some(&sh_end_list)
    {
        return None;
    }
    let middle = tokens.get(2..tokens.len().saturating_sub(1))?;
    let mut candidates = Vec::new();
    for &tok in middle {
        match tok {
            DcShorthand::Long(id) => candidates.push(id),
            t if t == sh_graph_node || t == sh_list_sep => {}
            _ => return None,
        }
    }
    if candidates.len() >= 2 {
        Some(candidates)
    } else {
        None
    }
}

/// Computes the set of effectively inactive node IDs, along with `superseded_by` (`old_id -> new_id`)
/// and `retracted_by` (`old_id -> retract_stmt_id`), across `nodes` in reverse chronological order.
#[must_use]
pub fn compute_effective_inactive_ids(
    nodes: &[LedgerNode],
) -> (HashSet<u128>, HashMap<u128, u128>, HashMap<u128, u128>) {
    let sh_supersedes = sh(DC_SUPERSEDES);
    let sh_retracts = sh(DC_RETRACTS);

    let mut inactive_ids = HashSet::new();
    let mut superseded_by = HashMap::new();
    let mut retracted_by = HashMap::new();

    for node in nodes.iter().rev() {
        if inactive_ids.contains(&node.id) {
            continue;
        }
        if let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens) {
            if verb == sh_supersedes {
                if let DcShorthand::Long(old_id) = obj {
                    let new_id = match subj {
                        DcShorthand::Long(n_id) => n_id,
                        _ => node.id,
                    };
                    inactive_ids.insert(old_id);
                    superseded_by.insert(old_id, new_id);
                }
            } else if verb == sh_retracts {
                if let DcShorthand::Long(old_id) = obj {
                    inactive_ids.insert(old_id);
                    retracted_by.insert(old_id, node.id);
                }
            }
        }
    }

    (inactive_ids, superseded_by, retracted_by)
}

/// Returns the highest allocated node ID in the System block from the shared runtime seed graph.
pub fn current_system_block_most_recent_node_id() -> Result<u128> {
    let index = SeedGraphIndex::shared()?;
    index
        .system_block_most_recent_node_id()
        .context("System block seed graph has no allocated node IDs")
}

impl SeedGraphIndex {
    /// Returns the process-unique identifier assigned to this `SeedGraphIndex` instance.
    #[must_use]
    pub const fn instance_id(&self) -> u64 {
        self.instance_id
    }

    /// Returns the lazily loaded process-wide `SeedGraphIndex` from the runtime asset bundle.
    pub fn shared() -> Result<&'static Arc<Self>> {
        let res = SHARED_SEED_GRAPH.get_or_init(|| {
            Self::load_from_asset_bundle()
                .map(|sg| {
                    let arc = Arc::new(sg);
                    Self::register_arc(&arc);
                    arc
                })
                .map_err(|err| format!("{err:#}"))
        });
        match res {
            Ok(arc) => Ok(arc),
            Err(msg) => bail!("{msg}"),
        }
    }

    /// Registers `arc` in a weak lookup table so `&SeedGraphIndex` callers can
    /// upgrade to `Arc<SeedGraphIndex>` without cloning.
    pub fn register_arc(arc: &Arc<Self>) {
        Self::with_arc_registry(|guard| {
            let id = arc.instance_id();
            if guard
                .get(&id)
                .is_some_and(|existing| existing.strong_count() > 0)
            {
                return;
            }
            if guard.len() >= 64 {
                guard.retain(|_, w| w.strong_count() > 0);
            }
            guard.insert(id, Arc::downgrade(arc));
        });
    }

    /// Returns a shared custom (non-asset-bundle) [`SeedGraphIndex`] snapshot pinned to `pin_id`,
    /// reusing `self`'s registered `Arc` when `self` is already at `pin_id` and pruning any cached
    /// snapshots whose parent `SeedGraphIndex` has been dropped.
    #[must_use]
    pub fn pinned_custom_snapshot(&self, pin_id: u128) -> Arc<Self> {
        use std::collections::VecDeque;

        struct CachedCustomPinnedSg {
            parent_id: u64,
            pin_id: u128,
            parent_weak: Option<std::sync::Weak<SeedGraphIndex>>,
            snapshot: Arc<SeedGraphIndex>,
        }

        const MAX_CUSTOM_PINNED_SG_CACHE_ENTRIES: usize =
            if cfg!(target_pointer_width = "32") {
                1
            } else {
                4
            };
        static CUSTOM_PINNED_SG_CACHE: OnceLock<
            std::sync::Mutex<VecDeque<CachedCustomPinnedSg>>,
        > = OnceLock::new();

        if self.system_block_most_recent_node_id == Some(pin_id)
            && self.nodes.last().is_none_or(|n| n.id <= pin_id)
            && let Some(upgraded) = self.try_upgrade_arc()
        {
            return upgraded;
        }

        let parent_id = self.instance_id();
        let cache = CUSTOM_PINNED_SG_CACHE
            .get_or_init(|| std::sync::Mutex::new(VecDeque::new()));
        if let Ok(mut guard) = cache.lock() {
            guard.retain(|entry| {
                entry
                    .parent_weak
                    .as_ref()
                    .is_none_or(|w| w.strong_count() > 0)
            });
            if let Some(pos) = guard.iter().position(|entry| {
                entry.parent_id == parent_id && entry.pin_id == pin_id
            }) && let Some(entry) = guard.remove(pos)
            {
                let hit = Arc::clone(&entry.snapshot);
                guard.push_back(entry);
                return hit;
            }
        }

        let filtered: Vec<LedgerNode> = self
            .nodes
            .iter()
            .filter(|node| node.id <= pin_id)
            .cloned()
            .collect();
        let mut index = Self::from_nodes(filtered);
        index.system_block_most_recent_node_id = Some(pin_id);
        let built = Arc::new(index);
        Self::register_arc(&built);
        let parent_weak = self.try_upgrade_arc().map(|a| Arc::downgrade(&a));
        if let Ok(mut guard) = cache.lock() {
            guard.retain(|entry| {
                entry
                    .parent_weak
                    .as_ref()
                    .is_none_or(|w| w.strong_count() > 0)
            });
            if let Some(pos) = guard.iter().position(|entry| {
                entry.parent_id == parent_id && entry.pin_id == pin_id
            }) {
                let _ = guard.remove(pos);
            }
            while guard.len() >= MAX_CUSTOM_PINNED_SG_CACHE_ENTRIES {
                let _ = guard.pop_front();
            }
            guard.push_back(CachedCustomPinnedSg {
                parent_id,
                pin_id,
                parent_weak,
                snapshot: Arc::clone(&built),
            });
        }
        built
    }

    /// Upgrades `self` to an `Arc<SeedGraphIndex>` if registered via [`Self::register_arc`].
    #[must_use]
    pub fn try_upgrade_arc(&self) -> Option<Arc<Self>> {
        if let Some(Ok(shared)) = SHARED_SEED_GRAPH.get()
            && shared.instance_id() == self.instance_id
        {
            return Some(Arc::clone(shared));
        }
        Self::with_arc_registry(|map| {
            map.get(&self.instance_id).and_then(std::sync::Weak::upgrade)
        })
    }

    fn with_arc_registry<R>(
        f: impl FnOnce(
            &mut HashMap<u64, std::sync::Weak<SeedGraphIndex>>,
        ) -> R,
    ) -> R {
        static REGISTRY: OnceLock<
            std::sync::Mutex<HashMap<u64, std::sync::Weak<SeedGraphIndex>>>,
        > = OnceLock::new();
        let mtx = REGISTRY.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
        // Reason for fallback: weak-pointer cache remains valid if a previous caller panicked.
        let mut guard = mtx
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut guard)
    }

    /// Loads all active `data/graph/*.ctbnbdl` bundle files (beginning with
    /// `data/graph/85899_34592.ctbnbdl`) from the runtime asset bundle (`ctoolbox.rsrc`)
    /// and indexes all active statements, seed entities, and value nodes.
    ///
    /// Errors strictly by default on any checksum, framing, ordering, or value-immutability
    /// violation unless `--recover-graph` is enabled on the current invocation.
    pub fn load_from_asset_bundle() -> Result<Self> {
        let recover_graph =
            ctb_utilities::invocation_settings::get_settings().recover_graph;
        Self::load_from_asset_bundle_with_recovery(recover_graph)
    }

    /// Loads active `data/graph/*.ctbnbdl` bundles from the runtime asset bundle,
    /// enforcing strict errors when `recover_graph` is `false` or quarantining and
    /// warning on damaged sections/invariants when `recover_graph` is `true` (`--recover-graph`).
    pub fn load_from_asset_bundle_with_recovery(
        recover_graph: bool,
    ) -> Result<Self> {
        let (active_most_recent, active_nodes) =
            Self::load_nodes_from_asset_dir(
                SEED_GRAPH_ASSET_GLOB,
                "data/graph",
                Some(PRIMARY_SEED_GRAPH_ASSET_KEY),
                true,
                recover_graph,
            )?;
        if let Some(first) = active_nodes.first()
            && first.id != SYSTEM_REGION_START
        {
            if recover_graph {
                warn_fmt!(
                    "Expected first active system graph node to start at l{SYSTEM_REGION_START} ('{}'), first recovered valid node is l{}",
                    format_chunk_bundle_filename(SYSTEM_REGION_START),
                    first.id
                );
            } else {
                bail!(
                    "Expected first active system graph node to start at l{SYSTEM_REGION_START} ('{}'), found l{}",
                    format_chunk_bundle_filename(SYSTEM_REGION_START),
                    first.id
                );
            }
        }
        let mut index = Self::from_bundled_nodes(active_nodes);
        index.from_asset_bundle = true;
        if let Some(wm) = active_most_recent {
            // Reason for fallback: when no prior watermark has been recorded, wm is the initial watermark.
            index.system_block_most_recent_node_id = Some(
                index
                    .system_block_most_recent_node_id
                    .map_or(wm, |cur| cur.max(wm)),
            );
        }
        index.validate_or_warn_graph_invariants(recover_graph)?;
        Ok(index)
    }

    /// Returns a process-shared `Arc<SeedGraphIndex>` merging both active (`data/graph/*.ctbnbdl`)
    /// and historical/inactive (`data/graph/system/*.ctbnbdl`) System-block bundles in ascending
    /// node-ID order, enabling $O(\log N)$ raw historical-pin queries without per-pin cloning.
    pub fn shared_with_history() -> Result<&'static Arc<Self>> {
        static SHARED_WITH_HISTORY: OnceLock<Result<Arc<SeedGraphIndex>, String>> =
            OnceLock::new();
        let res = SHARED_WITH_HISTORY.get_or_init(|| {
            Self::load_with_history_from_asset_bundle()
                .map(|sg| {
                    let arc = Arc::new(sg);
                    Self::register_arc(&arc);
                    arc
                })
                .map_err(|e| format!("{e:#}"))
        });
        match res {
            Ok(arc) => Ok(arc),
            Err(msg) => bail!("{msg}"),
        }
    }

    /// Verifies that `self.nodes` contains every consecutive System-block node ID in
    /// `SYSTEM_REGION_START..=pin_id` when `pin_id` precedes `HEAD`.
    pub fn verify_complete_history_up_to(&self, pin_id: u128) -> Result<()> {
        let Some(head_id) = self.system_block_most_recent_node_id else {
            bail!("Cannot resolve Dc 641 pin against an empty System graph");
        };
        if pin_id > head_id {
            bail!(
                "Document pin Dc 641 requires a newer System graph snapshot than the local graph (l{pin_id} > l{head_id})"
            );
        }
        if pin_id == head_id {
            return Ok(());
        }
        if let Some(offset) = pin_id.checked_sub(SYSTEM_REGION_START)
            && let Ok(expected_idx) = usize::try_from(offset)
            && self.nodes.get(expected_idx).map(|n| n.id) == Some(pin_id)
        {
            return Ok(());
        }
        let mut expected_id = SYSTEM_REGION_START;
        for node in &self.nodes {
            if node.id > pin_id {
                break;
            }
            if node.id != expected_id {
                bail!(
                    "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is incomplete: missing node l{expected_id} required for historical pin l{pin_id}"
                );
            }
            expected_id = expected_id.saturating_add(1);
        }
        if expected_id <= pin_id {
            bail!(
                "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is incomplete: missing node l{expected_id}..=l{pin_id} for historical pin l{pin_id}"
            );
        }
        Ok(())
    }

    /// Loads both active `data/graph/*.ctbnbdl` bundles (from `ctoolbox.rsrc`) and optional
    /// historical/inactive `data/graph/system/*.ctbnbdl` bundles (from `system_graph_history.rsrc`
    /// if installed, or `assets/data/graph/system/` in dev mode), merging them in ascending
    /// node ID order and resolving all `Dc 591` (`Supersedes`) and `Dc 592` (`Retracts`) history.
    pub fn load_with_history_from_asset_bundle() -> Result<Self> {
        let recover_graph =
            ctb_utilities::invocation_settings::get_settings().recover_graph;
        let (bundle_most_recent, merged) =
            Self::load_merged_nodes_with_history_and_recovery(recover_graph)?;
        let mut index = Self::from_bundled_nodes(merged);
        index.from_asset_bundle = true;
        if let Some(wm) = bundle_most_recent {
            // Reason for fallback: when no prior watermark has been recorded, wm is the initial watermark.
            index.system_block_most_recent_node_id = Some(
                index
                    .system_block_most_recent_node_id
                    .map_or(wm, |cur| cur.max(wm)),
            );
        }
        index.validate_or_warn_graph_invariants(recover_graph)?;
        Ok(index)
    }

    /// Loads a `SeedGraphIndex` pinned to the System-block state as of `most_recent_node_id`
    /// (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`).
    ///
    /// If `most_recent_node_id` matches the shared `HEAD` seed graph's
    /// `system_block_most_recent_node_id()`, returns the shared `HEAD` index in $O(1)$.
    /// If `most_recent_node_id` exceeds `HEAD`, returns an error rather than silently
    /// substituting `HEAD`. Otherwise, loads active and historical `.ctbnbdl` bundles,
    /// verifies that historical coverage is complete up to `most_recent_node_id`, and
    /// reconstructs the graph state as of `most_recent_node_id`.
    pub fn load_at_most_recent_from_asset_bundle(
        most_recent_node_id: u128,
    ) -> Result<Arc<Self>> {
        if let Some(block_desc) = ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(most_recent_node_id) {
            bail!(
                "Document pin Dc 641 targets unsupported graph block ({block_desc}): l{most_recent_node_id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
            );
        }
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                .contains(&most_recent_node_id),
            "Most recent System block node ID l{most_recent_node_id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
        );
        let shared = Self::shared()?;
        if let Some(head_id) = shared.system_block_most_recent_node_id() {
            if most_recent_node_id == head_id {
                return Ok(Arc::clone(shared));
            }
            if most_recent_node_id > head_id {
                bail!(
                    "Document pin Dc 641 requires a newer System graph snapshot than the local graph (l{most_recent_node_id} > l{head_id})"
                );
            }
        }
        let recover_graph =
            ctb_utilities::invocation_settings::get_settings().recover_graph;

        const MAX_HISTORICAL_ASSET_SG_CACHE_ENTRIES: usize = 2;
        static HISTORICAL_ASSET_SG_CACHE: OnceLock<
            std::sync::Mutex<
                std::collections::VecDeque<(u128, Arc<SeedGraphIndex>)>,
            >,
        > = OnceLock::new();

        if !recover_graph {
            let cache = HISTORICAL_ASSET_SG_CACHE.get_or_init(|| {
                std::sync::Mutex::new(std::collections::VecDeque::new())
            });
            if let Ok(mut guard) = cache.lock()
                && let Some(pos) = guard
                    .iter()
                    .position(|(pin, _)| *pin == most_recent_node_id)
                && let Some(entry) = guard.remove(pos)
            {
                let hit = Arc::clone(&entry.1);
                guard.push_back(entry);
                return Ok(hit);
            }
        }

        let (active_most_recent, active_nodes) =
            Self::load_nodes_from_asset_dir(
                SEED_GRAPH_ASSET_GLOB,
                "data/graph",
                Some(PRIMARY_SEED_GRAPH_ASSET_KEY),
                true,
                recover_graph,
            )?;
        let (history_most_recent, history_nodes) =
            Self::load_nodes_from_asset_dir(
                SYSTEM_GRAPH_HISTORY_ASSET_GLOB,
                "data/graph/system",
                None,
                false,
                recover_graph,
            )?;
        let mut index =
            Self::from_active_and_history_nodes_at_most_recent_with_recovery(
                active_most_recent,
                active_nodes,
                history_most_recent,
                history_nodes,
                most_recent_node_id,
                recover_graph,
            )?;
        index.from_asset_bundle = true;
        index.validate_or_warn_graph_invariants(recover_graph)?;
        let arc = Arc::new(index);
        Self::register_arc(&arc);
        if !recover_graph {
            let cache = HISTORICAL_ASSET_SG_CACHE.get_or_init(|| {
                std::sync::Mutex::new(std::collections::VecDeque::new())
            });
            if let Ok(mut guard) = cache.lock() {
                if let Some(pos) = guard
                    .iter()
                    .position(|(pin, _)| *pin == most_recent_node_id)
                {
                    let _ = guard.remove(pos);
                }
                while guard.len() >= MAX_HISTORICAL_ASSET_SG_CACHE_ENTRIES {
                    let _ = guard.pop_front();
                }
                guard.push_back((most_recent_node_id, Arc::clone(&arc)));
            }
        }
        Ok(arc)
    }

    /// Reconstructs a `SeedGraphIndex` pinned to `most_recent_node_id` from separate
    /// active (`data/graph/*.ctbnbdl`) and historical (`data/graph/system/*.ctbnbdl`)
    /// node lists, enforcing snapshot bounds and historical bundle completeness.
    pub fn from_active_and_history_nodes_at_most_recent(
        active_most_recent: Option<u128>,
        active_nodes: Vec<LedgerNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<LedgerNode>,
        most_recent_node_id: u128,
    ) -> Result<Self> {
        Self::from_active_and_history_nodes_at_most_recent_with_recovery(
            active_most_recent,
            active_nodes,
            history_most_recent,
            history_nodes,
            most_recent_node_id,
            false,
        )
    }

    fn from_active_and_history_nodes_at_most_recent_with_recovery(
        active_most_recent: Option<u128>,
        active_nodes: Vec<LedgerNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<LedgerNode>,
        most_recent_node_id: u128,
        recover_graph: bool,
    ) -> Result<Self> {
        if let Some(block_desc) = ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(most_recent_node_id) {
            bail!(
                "Document pin Dc 641 targets unsupported graph block ({block_desc}): l{most_recent_node_id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
            );
        }
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                .contains(&most_recent_node_id),
            "Most recent System block node ID l{most_recent_node_id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
        );
        let head_id = active_most_recent
            .max(history_most_recent)
            .max(
                active_nodes
                    .iter()
                    .chain(&history_nodes)
                    .map(|node| node.id)
                    .max(),
            )
            .context(
                "Cannot resolve Dc 641 pin against an empty System graph",
            )?;
        if most_recent_node_id > head_id {
            bail!(
                "Document pin Dc 641 requires a newer System graph snapshot than the local graph (l{most_recent_node_id} > l{head_id})"
            );
        }
        let (_, merged) = Self::merge_active_and_history_nodes(
            active_most_recent,
            active_nodes,
            history_most_recent,
            history_nodes,
        )?;
        if most_recent_node_id < head_id {
            let mut expected_id = SYSTEM_REGION_START;
            for node in &merged {
                if node.id > most_recent_node_id {
                    break;
                }
                if node.id != expected_id {
                    if recover_graph {
                        warn_fmt!(
                            "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is missing node(s) l{expected_id}..l{} while recovering historical pin l{most_recent_node_id}",
                            node.id
                        );
                        expected_id = node.id.saturating_add(1);
                        continue;
                    }
                    bail!(
                        "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is incomplete: missing node l{expected_id} required for historical pin l{most_recent_node_id}"
                    );
                }
                expected_id = expected_id.saturating_add(1);
            }
            if expected_id <= most_recent_node_id {
                if recover_graph {
                    warn_fmt!(
                        "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is missing trailing node(s) l{expected_id}..=l{most_recent_node_id} while recovering historical pin l{most_recent_node_id}"
                    );
                } else {
                    bail!(
                        "Historical graph bundle system_graph_history.rsrc (data/graph/system/*.ctbnbdl) is incomplete: missing node l{expected_id}..=l{most_recent_node_id} for historical pin l{most_recent_node_id}"
                    );
                }
            }
        }
        let mut index =
            Self::from_nodes_at_most_recent(merged, most_recent_node_id);
        index.bundled_origin_node_ids =
            index.nodes.iter().map(|node| node.id).collect();
        Ok(index)
    }

    fn load_merged_nodes_with_history_and_recovery(
        recover_graph: bool,
    ) -> Result<(Option<u128>, Vec<LedgerNode>)> {
        let (active_most_recent, active_nodes) =
            Self::load_nodes_from_asset_dir(
                SEED_GRAPH_ASSET_GLOB,
                "data/graph",
                Some(PRIMARY_SEED_GRAPH_ASSET_KEY),
                true,
                recover_graph,
            )?;
        let (history_most_recent, history_nodes) =
            Self::load_nodes_from_asset_dir(
                SYSTEM_GRAPH_HISTORY_ASSET_GLOB,
                "data/graph/system",
                None,
                false,
                recover_graph,
            )?;
        Self::merge_active_and_history_nodes(
            active_most_recent,
            active_nodes,
            history_most_recent,
            history_nodes,
        )
    }

    fn merge_active_and_history_nodes(
        active_most_recent: Option<u128>,
        active_nodes: Vec<LedgerNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<LedgerNode>,
    ) -> Result<(Option<u128>, Vec<LedgerNode>)> {
        let bundle_most_recent = active_most_recent.max(history_most_recent);
        if history_nodes.is_empty() {
            return Ok((bundle_most_recent, active_nodes));
        }

        let mut merged = Vec::with_capacity(
            active_nodes.len().saturating_add(history_nodes.len()),
        );
        let mut a_iter = active_nodes.into_iter().peekable();
        let mut h_iter = history_nodes.into_iter().peekable();
        while let (Some(a), Some(h)) = (a_iter.peek(), h_iter.peek()) {
            ensure!(
                a.id != h.id,
                "Duplicate node ID l{} present in both active data/graph/ and historical data/graph/system/ bundles",
                a.id
            );
            if a.id < h.id {
                if let Some(node) = a_iter.next() {
                    merged.push(node);
                }
            } else if let Some(node) = h_iter.next() {
                merged.push(node);
            }
        }
        merged.extend(a_iter);
        merged.extend(h_iter);
        Ok((bundle_most_recent, merged))
    }

    fn load_nodes_from_asset_dir(
        glob_pattern: &str,
        expected_parent_dir: &str,
        fallback_key: Option<&str>,
        require_non_empty: bool,
        recover_graph: bool,
    ) -> Result<(Option<u128>, Vec<LedgerNode>)> {
        let raw_paths = ctb_storage_asset_bundle::find_assets(glob_pattern)
            .with_context(|| {
                format!(
                    "Failed to query runtime asset bundle for '{glob_pattern}'"
                )
            })?;
        let expected_parent = Path::new(expected_parent_dir);
        let mut asset_paths: Vec<String> = raw_paths
            .into_iter()
            .filter(|p| Path::new(p).parent() == Some(expected_parent))
            .collect();

        if asset_paths.is_empty() {
            if let Some(fallback) = fallback_key {
                if ctb_storage_asset_bundle::get_asset(fallback).is_some() {
                    asset_paths.push(fallback.to_string());
                }
            }
        }
        if asset_paths.is_empty() {
            if require_non_empty {
                bail!(
                    "No system graph .ctbnbdl bundles found in runtime asset bundle matching '{glob_pattern}'"
                );
            }
            return Ok((None, Vec::new()));
        }

        let mut keyed_paths: Vec<(u128, String)> =
            Vec::with_capacity(asset_paths.len());
        for asset_path in asset_paths {
            let filename = Path::new(&asset_path)
                .file_name()
                .and_then(|s| s.to_str())
                .with_context(|| {
                    format!("Asset path '{asset_path}' has no valid filename")
                })?;
            let start_id = parse_chunk_bundle_filename_start_id(filename)
                .with_context(|| {
                    format!(
                        "Invalid .ctbnbdl bundle filename '{filename}' in asset '{asset_path}'"
                    )
                })?;
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&start_id),
                "Bundle '{asset_path}' start ID l{start_id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
            );
            keyed_paths.push((start_id, asset_path));
        }
        keyed_paths.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let mut all_nodes: Vec<LedgerNode> = Vec::new();
        let mut max_most_recent: Option<u128> = None;
        for (expected_first_id, asset_path) in keyed_paths {
            let bytes = ctb_storage_asset_bundle::get_asset(&asset_path)
                .with_context(|| {
                    format!(
                        "Failed to read asset '{asset_path}' from runtime asset bundle"
                    )
                })?;
            let (bundle_most_recent, bundle_nodes, bundle_warnings) =
                if recover_graph {
                    decode_ctbnbdl_bundle_resilient(&bytes).with_context(|| {
                        format!("Failed to decode .ctbnbdl bundle '{asset_path}'")
                    })?
                } else {
                    let (wm, nodes) = decode_ctbnbdl_bundle(&bytes)
                        .with_context(|| {
                            format!(
                                "Failed to decode .ctbnbdl bundle '{asset_path}'"
                            )
                        })?;
                    (wm, nodes, Vec::new())
                };
            for warning in &bundle_warnings {
                warn_fmt!(
                    "Recovered from corrupted section in '{asset_path}': {warning}"
                );
            }
            if let Some(wm) = bundle_most_recent {
                // Reason for fallback: when no prior bundle watermark has been recorded, wm is the initial watermark.
                max_most_recent =
                    Some(max_most_recent.map_or(wm, |cur| cur.max(wm)));
            }
            let Some(first_node) = bundle_nodes.first() else {
                if recover_graph {
                    warn_fmt!(
                        "Decoded .ctbnbdl bundle '{asset_path}' yielded 0 valid nodes after quarantining corrupted sections"
                    );
                    continue;
                }
                bail!(
                    "Decoded .ctbnbdl bundle '{asset_path}' contains 0 nodes"
                );
            };
            if first_node.id != expected_first_id {
                if recover_graph {
                    warn_fmt!(
                        "Bundle '{asset_path}' declares start ID l{expected_first_id}, first recovered valid node is l{}",
                        first_node.id
                    );
                } else {
                    bail!(
                        "Bundle '{asset_path}' filename declares start ID l{expected_first_id}, but first decoded node is l{}",
                        first_node.id
                    );
                }
            }
            for (idx, node) in bundle_nodes.into_iter().enumerate() {
                if !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&node.id)
                {
                    if recover_graph {
                        warn_fmt!(
                            "{asset_path} (node index {idx}): skipping out-of-range node ID l{}",
                            node.id
                        );
                        continue;
                    }
                    bail!(
                        "{asset_path} (node index {idx}): node ID l{} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})",
                        node.id
                    );
                }
                if let Some(prev) = all_nodes.last()
                    && node.id <= prev.id
                {
                    if recover_graph {
                        warn_fmt!(
                            "{asset_path} (node index {idx}): skipping non-monotonic node ID l{} (previous l{})",
                            node.id,
                            prev.id
                        );
                        continue;
                    }
                    bail!(
                        "{asset_path} (node index {idx}): expected strictly increasing node ID > l{}, found l{}",
                        prev.id,
                        node.id
                    );
                }
                all_nodes.push(node);
            }
        }
        if require_non_empty && all_nodes.is_empty() {
            bail!(
                "All system graph .ctbnbdl bundles matching '{glob_pattern}' yielded 0 recoverable nodes"
            );
        }

        Ok((max_most_recent, all_nodes))
    }

    /// Decodes a single `.ctbnbdl` byte slice strictly and builds a `SeedGraphIndex`.
    ///
    /// Fails immediately on any checksum mismatch, malformed section, supersession cycle,
    /// or pure-value `Dc 591` / `Dc 592` revision.
    pub fn from_ctbnbdl_bytes(bytes: &[u8]) -> Result<Self> {
        let (most_recent, nodes) = decode_ctbnbdl_bundle(bytes)?;
        let mut index = Self::from_nodes(nodes);
        if let Some(wm) = most_recent {
            // Reason for fallback: when no prior watermark has been recorded, wm is the initial watermark.
            index.system_block_most_recent_node_id = Some(
                index
                    .system_block_most_recent_node_id
                    .map_or(wm, |cur| cur.max(wm)),
            );
        }
        index.validate_or_warn_graph_invariants(false)?;
        Ok(index)
    }

    /// Resiliently decodes a `.ctbnbdl` byte slice (for `--recover-graph`), logging and
    /// returning any section-quarantine or graph-invariant warnings while building a
    /// `SeedGraphIndex` from all recovered valid nodes.
    pub fn from_ctbnbdl_bytes_resilient(
        bytes: &[u8],
    ) -> Result<(Self, Vec<String>)> {
        let (most_recent, nodes, mut warnings) =
            decode_ctbnbdl_bundle_resilient(bytes)?;
        for warning in &warnings {
            warn_fmt!("Recovered from corrupted .ctbnbdl section: {warning}");
        }
        let mut index = Self::from_nodes(nodes);
        if let Some(wm) = most_recent {
            // Reason for fallback: when no prior watermark has been recorded, wm is the initial watermark.
            index.system_block_most_recent_node_id = Some(
                index
                    .system_block_most_recent_node_id
                    .map_or(wm, |cur| cur.max(wm)),
            );
        }
        let anomaly_warnings = index.collect_graph_invariant_anomalies();
        for warning in &anomaly_warnings {
            warn_fmt!("{warning}");
        }
        warnings.extend(anomaly_warnings);
        Ok((index, warnings))
    }

    /// Builds a `SeedGraphIndex` from an ordered list of `LedgerNode`s using the default
    /// single-valued property set.
    #[must_use]
    pub fn from_nodes(nodes: Vec<LedgerNode>) -> Self {
        let single_props = single_valued_property_set();
        Self::from_nodes_with_single_props(nodes, &single_props)
    }

    /// Builds a `SeedGraphIndex` from an ordered list of host-authenticated bundled `LedgerNode`s
    /// (loaded from `ctoolbox.rsrc` / `system_graph_history.rsrc`), marking all supplied System-region
    /// nodes as having authenticated bundled origin.
    #[must_use]
    pub fn from_bundled_nodes(nodes: Vec<LedgerNode>) -> Self {
        let bundled_ids: HashSet<u128> = nodes
            .iter()
            .filter(|n| {
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&n.id)
            })
            .map(|n| n.id)
            .collect();
        let mut index = Self::from_nodes(nodes);
        index.bundled_origin_node_ids = bundled_ids;
        index
    }

    /// Builds a `SeedGraphIndex` pinned to `most_recent_node_id` from an ordered list of
    /// host-authenticated bundled `LedgerNode`s without marking `from_asset_bundle`.
    #[must_use]
    pub fn from_bundled_nodes_at_most_recent(
        nodes: Vec<LedgerNode>,
        most_recent_node_id: u128,
    ) -> Self {
        let mut index =
            Self::from_nodes_at_most_recent(nodes, most_recent_node_id);
        index.bundled_origin_node_ids = index
            .nodes
            .iter()
            .filter(|n| {
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&n.id)
            })
            .map(|n| n.id)
            .collect();
        index
    }

    /// Loads and merges all active (`<graph_dir>/*.ctbnbdl`) and historical
    /// (`<graph_dir>/system/*.ctbnbdl`) System-graph bundles directly from disk in
    /// strictly ascending node ID order.
    ///
    /// # Errors
    /// Returns an error if `<graph_dir>` contains no `.ctbnbdl` files, if any bundle
    /// fails decoding or ordering checks, or if duplicate node IDs exist across active
    /// and historical bundles.
    pub fn load_merged_nodes_from_disk_graph_dir(
        graph_dir: &Path,
    ) -> Result<Vec<LedgerNode>> {
        fn read_dir_bundles(
            dir: &Path,
            require_non_empty: bool,
            recover_graph: bool,
        ) -> Result<(Option<u128>, Vec<LedgerNode>)> {
            if !dir.exists() {
                if require_non_empty {
                    bail!(
                        "System graph bundle directory {} does not exist",
                        dir.display()
                    );
                }
                return Ok((None, Vec::new()));
            }
            let mut keyed: Vec<(u128, std::path::PathBuf)> = Vec::new();
            for entry_res in std::fs::read_dir(dir).with_context(|| {
                format!(
                    "Failed to read System graph bundle directory {}",
                    dir.display()
                )
            })? {
                let entry = entry_res?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let path = entry.path();
                let Some(name) = path.file_name().and_then(|s| s.to_str())
                else {
                    continue;
                };
                if !name.ends_with(".ctbnbdl") {
                    continue;
                }
                let start_id = parse_chunk_bundle_filename_start_id(name)
                    .with_context(|| {
                        format!(
                            "Invalid .ctbnbdl bundle filename '{name}' in {}",
                            dir.display()
                        )
                    })?;
                keyed.push((start_id, path));
            }
            if keyed.is_empty() {
                if require_non_empty {
                    bail!("No .ctbnbdl bundles found in {}", dir.display());
                }
                return Ok((None, Vec::new()));
            }
            keyed.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            let mut all_nodes: Vec<LedgerNode> = Vec::new();
            let mut max_wm: Option<u128> = None;
            for (expected_first_id, path) in keyed {
                let bytes = std::fs::read(&path).with_context(|| {
                    format!("Failed to read bundle {}", path.display())
                })?;
                let (wm, bundle_nodes, warnings) = if recover_graph {
                    decode_ctbnbdl_bundle_resilient(&bytes).with_context(
                        || {
                            format!(
                                "Failed to decode bundle {}",
                                path.display()
                            )
                        },
                    )?
                } else {
                    let (w, ns) =
                        decode_ctbnbdl_bundle(&bytes).with_context(|| {
                            format!(
                                "Failed to decode bundle {}",
                                path.display()
                            )
                        })?;
                    (w, ns, Vec::new())
                };
                for warning in &warnings {
                    warn_fmt!(
                        "Recovered from corrupted section in {}: {warning}",
                        path.display()
                    );
                }
                if let Some(w) = wm {
                    // Reason for fallback: w initializes max_wm on the first bundle with a watermark.
                    max_wm = Some(max_wm.map_or(w, |cur| cur.max(w)));
                }
                let Some(first_node) = bundle_nodes.first() else {
                    if recover_graph {
                        warn_fmt!(
                            "Decoded .ctbnbdl bundle {} yielded 0 valid nodes after quarantining corrupted sections",
                            path.display()
                        );
                        continue;
                    }
                    bail!(
                        "Decoded .ctbnbdl bundle {} contains 0 nodes",
                        path.display()
                    );
                };
                if first_node.id != expected_first_id {
                    if recover_graph {
                        warn_fmt!(
                            "Bundle {} declares start ID l{expected_first_id}, first recovered valid node is l{}",
                            path.display(),
                            first_node.id
                        );
                    } else {
                        bail!(
                            "Bundle {} filename declares start ID l{expected_first_id}, found l{}",
                            path.display(),
                            first_node.id
                        );
                    }
                }
                for node in bundle_nodes {
                    if let Some(prev) = all_nodes.last()
                        && node.id <= prev.id
                    {
                        if recover_graph {
                            warn_fmt!(
                                "Bundle {}: skipping non-monotonic node ID l{} (previous l{})",
                                path.display(),
                                node.id,
                                prev.id
                            );
                            continue;
                        }
                        bail!(
                            "Bundle {}: expected strictly increasing node ID > l{}, found l{}",
                            path.display(),
                            prev.id,
                            node.id
                        );
                    }
                    all_nodes.push(node);
                }
            }
            if require_non_empty && all_nodes.is_empty() {
                bail!(
                    "All .ctbnbdl bundles in {} yielded 0 recoverable nodes",
                    dir.display()
                );
            }
            Ok((max_wm, all_nodes))
        }

        let recover_graph =
            ctb_utilities::invocation_settings::get_settings().recover_graph;
        let (active_wm, active_nodes) =
            read_dir_bundles(graph_dir, true, recover_graph)?;
        let (hist_wm, hist_nodes) =
            read_dir_bundles(&graph_dir.join("system"), false, recover_graph)?;
        let (_, merged) = Self::merge_active_and_history_nodes(
            active_wm,
            active_nodes,
            hist_wm,
            hist_nodes,
        )?;
        Ok(merged)
    }

    /// Builds a `SeedGraphIndex` combining host-authenticated bundled System nodes (`bundled_nodes`)
    /// with extra/unbundled nodes (`extra_nodes`, such as Wikidata or external resource bundles).
    ///
    /// Only nodes originating from `bundled_nodes` are recorded in `bundled_origin_node_ids`;
    /// `extra_nodes` cannot supply bootstrap authority even if their numeric node IDs or
    /// self-asserted `Dc 635` provenance claims mimic bundled System nodes.
    pub fn from_bundled_and_extra_nodes(
        bundled_nodes: Vec<LedgerNode>,
        extra_nodes: Vec<LedgerNode>,
    ) -> Result<Self> {
        let mut bundled_ids = HashSet::with_capacity(bundled_nodes.len());
        let bundled_most_recent = bundled_nodes.iter().map(|n| n.id).max();
        for node in &bundled_nodes {
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&node.id),
                "Bundled System node l{} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})",
                node.id
            );
            bundled_ids.insert(node.id);
        }
        for extra in &extra_nodes {
            ensure!(
                !bundled_ids.contains(&extra.id),
                "Extra unbundled node ID l{} collides with an existing bundled System node ID",
                extra.id
            );
        }
        let mut combined = Vec::with_capacity(
            bundled_nodes.len().saturating_add(extra_nodes.len()),
        );
        combined.extend(bundled_nodes);
        combined.extend(extra_nodes);
        combined.sort_by_key(|n| n.id);
        let mut index = Self::from_nodes(combined);
        index.bundled_origin_node_ids = bundled_ids;
        index.system_block_most_recent_node_id = bundled_most_recent;
        Ok(index)
    }

    /// Builds a `SeedGraphIndex` reflecting the System-block graph state as of `most_recent_node_id`
    /// (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`),
    /// ignoring any statements, supersessions (`Dc 591`), or retractions (`Dc 592`) allocated
    /// with `node.id > most_recent_node_id`.
    #[must_use]
    pub fn from_nodes_at_most_recent(
        nodes: Vec<LedgerNode>,
        most_recent_node_id: u128,
    ) -> Self {
        let filtered: Vec<LedgerNode> = nodes
            .into_iter()
            .filter(|node| node.id <= most_recent_node_id)
            .collect();
        let mut index = Self::from_nodes(filtered);
        index.system_block_most_recent_node_id = Some(most_recent_node_id);
        index
    }

    /// Builds a `SeedGraphIndex` from `nodes` and a custom set of single-valued property Dcs.
    #[must_use]
    pub fn from_nodes_with_single_props(
        nodes: Vec<LedgerNode>,
        single_valued_props: &HashSet<DcShorthand>,
    ) -> Self {
        let sh_supersedes = sh(DC_SUPERSEDES);
        let sh_retracts = sh(DC_RETRACTS);
        let sh_has_value = sh(DC_HAS_VALUE);
        let sh_has_a = sh(DC_HAS_A);
        let sh_preferred = sh(DC_PREFERRED);
        let sh_replacement = sh(DC_REPLACEMENT);
        let sh_is_instance_of = sh(DC_IS_INSTANCE_OF);
        let sh_enclosing_doc = sh(DC_ENCLOSING_DOCUMENT);
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_canon_name = sh(DC_CANONICAL_NAME);
        let sh_bidi_class = sh(DC_BIDIRECTIONAL_CLASS);
        let sh_char_gen_cat = sh(DC_CHARACTER_GENERAL_CATEGORY);
        let sh_dc_gen_cat = sh(DC_DC_GENERAL_CATEGORY);
        let sh_char_script = sh(DC_CHARACTER_SCRIPT);
        let sh_uni_script = sh(DC_UNICODE_SCRIPT);
        let sh_entity_type = sh(DC_ENTITY_TYPE);
        let sh_unicode = sh(DC_UNICODE);
        let sh_data_source = sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE);
        let sh_this_element = sh(DC_THIS_ELEMENT);

        enum ParsedNodeForm {
            Statement(DcShorthand, DcShorthand, DcShorthand),
            ForEach(
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            Value,
        }

        let mut node_index_by_id = HashMap::with_capacity(nodes.len());
        let mut parsed_forms = Vec::with_capacity(nodes.len());
        for (idx, node) in nodes.iter().enumerate() {
            node_index_by_id.insert(node.id, idx);
            let form = if let Some((verb, subj, obj)) =
                parse_statement_tokens(&node.tokens)
            {
                ParsedNodeForm::Statement(verb, subj, obj)
            } else if let Some((
                inner_verb,
                inner_subj,
                inner_obj,
                list_type,
                spans,
            )) = parse_for_each_statement_spans(&node.tokens)
            {
                ParsedNodeForm::ForEach(
                    inner_verb, inner_subj, inner_obj, list_type, spans,
                )
            } else {
                ParsedNodeForm::Value
            };
            parsed_forms.push(form);
        }

        let mut inactive_ids = HashSet::new();
        let mut superseded_by = HashMap::new();
        let mut retracted_by = HashMap::new();
        for (node, form) in nodes.iter().zip(&parsed_forms).rev() {
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let &ParsedNodeForm::Statement(verb, subj, obj) = form {
                if verb == sh_supersedes {
                    if let DcShorthand::Long(old_id) = obj {
                        let new_id = match subj {
                            DcShorthand::Long(n_id) => n_id,
                            _ => node.id,
                        };
                        inactive_ids.insert(old_id);
                        superseded_by.insert(old_id, new_id);
                    }
                } else if verb == sh_retracts
                    && let DcShorthand::Long(old_id) = obj
                {
                    inactive_ids.insert(old_id);
                    retracted_by.insert(old_id, node.id);
                }
            }
        }

        let mut superseding_stmt_by_old_id: HashMap<u128, u128> =
            HashMap::new();
        let mut subject_all_stmt_ids: HashMap<DcShorthand, Vec<u128>> =
            HashMap::new();
        let mut has_val_stmt_ids_by_has_a: HashMap<
            u128,
            Vec<(u128, DcShorthand)>,
        > = HashMap::new();
        let mut node_provenance_assertions: HashMap<
            u128,
            Vec<(u128, u128, DcShorthand)>,
        > = HashMap::new();

        let mut all_for_each_stmt_spans: Vec<(
            u128,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        )> = Vec::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            match form {
                &ParsedNodeForm::Statement(verb, subj, obj) => {
                    if verb == sh_supersedes {
                        if let DcShorthand::Long(old_id) = obj
                            && !inactive_ids.contains(&node.id)
                        {
                            superseding_stmt_by_old_id.insert(old_id, node.id);
                        }
                    } else if verb == sh_has_value {
                        if let DcShorthand::Long(has_a_id) = subj {
                            has_val_stmt_ids_by_has_a
                                .entry(has_a_id)
                                .or_default()
                                .push((node.id, obj));
                        }
                    } else if verb != sh_retracts {
                        let eff_subj = if subj == sh_enclosing_doc {
                            DcShorthand::Long(node.id)
                        } else {
                            subj
                        };
                        subject_all_stmt_ids
                            .entry(eff_subj)
                            .or_default()
                            .push(node.id);
                    }
                }
                ParsedNodeForm::ForEach(
                    inner_verb,
                    inner_subj,
                    _inner_obj,
                    _list_type,
                    spans,
                ) if *inner_verb != sh_has_value
                    && *inner_verb != sh_supersedes
                    && *inner_verb != sh_retracts =>
                {
                    all_for_each_stmt_spans.push((
                        node.id,
                        *inner_subj,
                        spans.clone(),
                    ));
                }
                ParsedNodeForm::ForEach(..) | ParsedNodeForm::Value => {}
            }
        }

        // First pass: decode literal value nodes and find active `610` (`Has value`) and `584 <s1> 570` (`Preferred`) nodes.
        let mut string_by_node_id: HashMap<u128, String> = HashMap::new();
        let mut integer_by_node_id: HashMap<u128, u128> = HashMap::new();
        let mut active_has_val_by_stmt: HashMap<
            u128,
            Vec<(u128, DcShorthand)>,
        > = HashMap::new();
        let mut active_pref_qual_by_stmt: HashMap<u128, Vec<u128>> =
            HashMap::new();
        let mut orphaned_stmt_ids: Vec<u128> = Vec::new();
        let mut node_data_source: HashMap<u128, DcShorthand> = HashMap::new();
        let mut provenance_stmt_ids: HashSet<u128> = HashSet::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            if matches!(form, ParsedNodeForm::Value) {
                if let Some(decoded_str) =
                    decode_string_value_tokens(&node.tokens)
                {
                    string_by_node_id.insert(node.id, decoded_str);
                } else if let Some(decoded_int) =
                    decode_integer_value_tokens(&node.tokens)
                {
                    integer_by_node_id.insert(node.id, decoded_int);
                }
            }
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let &ParsedNodeForm::Statement(verb, subj, obj) = form {
                if verb == sh_has_value {
                    if let DcShorthand::Long(has_a_id) = subj {
                        if inactive_ids.contains(&has_a_id) {
                            inactive_ids.insert(node.id);
                        } else {
                            let is_prop_has_a = node_index_by_id
                                .get(&has_a_id)
                                .and_then(|&idx| parsed_forms.get(idx))
                                .is_some_and(|f| match f {
                                    ParsedNodeForm::Statement(v, _, _)
                                    | ParsedNodeForm::ForEach(v, ..) => {
                                        *v == sh_has_a
                                    }
                                    ParsedNodeForm::Value => false,
                                });
                            if is_prop_has_a {
                                active_has_val_by_stmt
                                    .entry(has_a_id)
                                    .or_default()
                                    .push((node.id, obj));
                            } else {
                                orphaned_stmt_ids.push(node.id);
                            }
                        }
                    } else {
                        orphaned_stmt_ids.push(node.id);
                    }
                } else if verb == sh_has_a && obj == sh_preferred {
                    if let DcShorthand::Long(has_a_id) = subj {
                        let targets_has_a = node_index_by_id
                            .get(&has_a_id)
                            .and_then(|&idx| parsed_forms.get(idx))
                            .is_some_and(|f| match f {
                                ParsedNodeForm::Statement(v, _, _)
                                | ParsedNodeForm::ForEach(v, ..) => {
                                    *v == sh_has_a
                                }
                                ParsedNodeForm::Value => false,
                            });
                        if targets_has_a {
                            if inactive_ids.contains(&has_a_id) {
                                inactive_ids.insert(node.id);
                            } else {
                                active_pref_qual_by_stmt
                                    .entry(has_a_id)
                                    .or_default()
                                    .push(node.id);
                            }
                        }
                    }
                }
            }
        }

        // Second pass: reconstruct seed entities and active statements.
        let mut seed_candidate_class: HashMap<u128, DcShorthand> =
            HashMap::new();
        let mut entity_class_by_id: HashMap<u128, DcShorthand> = HashMap::new();
        let mut seed_entity_ids = HashMap::new();
        let mut seed_entity_by_id = HashMap::new();
        let mut active_single_props = BTreeMap::new();
        let mut single_props_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(u128, u128, DcShorthand)>,
        > = BTreeMap::new();
        let mut active_multi_props = BTreeMap::new();
        let mut active_multi_preferred = BTreeMap::new();
        let mut multi_props_by_subj_prop: HashMap<
            (DcShorthand, DcShorthand),
            Vec<ActivePropertyValue>,
        > = HashMap::new();
        let mut active_preferred = BTreeMap::new();
        let mut preferred_all_by_subj_val: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(u128, u128, u128)>,
        > = BTreeMap::new();
        let mut preferred_by_subject: HashMap<DcShorthand, Vec<DcShorthand>> =
            HashMap::new();
        let mut active_direct_stmts = BTreeMap::new();
        let mut direct_stmts_all: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            Vec<u128>,
        > = BTreeMap::new();
        let mut active_for_each_stmts: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            u128,
        > = BTreeMap::new();
        let mut for_each_stmts_all: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            Vec<u128>,
        > = BTreeMap::new();
        let mut direct_objects_by_verb_subj: HashMap<
            (DcShorthand, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();
        let mut direct_subjects_by_verb_obj: HashMap<
            (DcShorthand, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();
        let mut consumed_pref_qual_has_a_ids: HashSet<u128> = HashSet::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let ParsedNodeForm::ForEach(
                inner_verb,
                inner_subj,
                inner_obj,
                list_type,
                spans,
            ) = form
            {
                let inner_verb = *inner_verb;
                let inner_subj = *inner_subj;
                let inner_obj = *inner_obj;
                let list_type = *list_type;
                let resolve_iter_tok =
                    |pat: DcShorthand, elem: DcShorthand| -> DcShorthand {
                        if pat == sh_this_element {
                            elem
                        } else if pat == sh_enclosing_doc {
                            DcShorthand::Long(node.id)
                        } else {
                            pat
                        }
                    };
                if inner_verb == sh_has_a {
                    if let Some(has_vals) = active_has_val_by_stmt.get(&node.id)
                        && !has_vals.is_empty()
                    {
                        let mut targets = Vec::new();
                        // Reason for fallback: usize fits in u128 on all 32- and 64-bit targets.
                        let max_prop_targets =
                            u128::try_from(nodes.len().max(4096))
                                .unwrap_or(u128::MAX);
                        for span in spans {
                            let _ = span.expand_bounded_into(
                                &mut targets,
                                max_prop_targets,
                            );
                        }
                        if inner_obj == sh_data_source {
                            provenance_stmt_ids.insert(node.id);
                            for &(has_val_id, val_tok) in has_vals {
                                provenance_stmt_ids.insert(has_val_id);
                                for &elem in &targets {
                                    let subj =
                                        resolve_iter_tok(inner_subj, elem);
                                    if let DcShorthand::Long(target_node_id) =
                                        subj
                                    {
                                        node_provenance_assertions
                                            .entry(target_node_id)
                                            .or_default()
                                            .push((
                                                node.id, has_val_id, val_tok,
                                            ));
                                        node_data_source
                                            .insert(target_node_id, val_tok);
                                    }
                                }
                            }
                        } else {
                            let pref_ids =
                                active_pref_qual_by_stmt.get(&node.id);
                            let preferred_id =
                                pref_ids.and_then(|ids| ids.last().copied());
                            if preferred_id.is_some() {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                            }
                            for &(has_val_id, val_tok) in has_vals {
                                for &elem in &targets {
                                    let subj =
                                        resolve_iter_tok(inner_subj, elem);
                                    let obj = resolve_iter_tok(inner_obj, elem);
                                    if single_valued_props.contains(&obj) {
                                        single_props_by_subj_prop
                                            .entry((subj, obj))
                                            .or_default()
                                            .push((
                                                node.id, has_val_id, val_tok,
                                            ));
                                        active_single_props.insert(
                                            (subj, obj),
                                            (node.id, has_val_id, val_tok),
                                        );
                                    } else {
                                        if let Some(pref_id) = preferred_id {
                                            active_multi_preferred.insert(
                                                (subj, obj, val_tok),
                                                pref_id,
                                            );
                                        }
                                        active_multi_props.insert(
                                            (subj, obj, val_tok),
                                            (node.id, has_val_id),
                                        );
                                        multi_props_by_subj_prop
                                            .entry((subj, obj))
                                            .or_default()
                                            .push(ActivePropertyValue {
                                                has_a_id: node.id,
                                                has_val_id,
                                                value: val_tok,
                                                preferred_id,
                                            });
                                    }
                                }
                            }
                        }
                    } else {
                        orphaned_stmt_ids.push(node.id);
                    }
                } else if inner_verb != sh_has_value
                    && inner_verb != sh_supersedes
                    && inner_verb != sh_retracts
                {
                    let fe_key = (
                        inner_verb,
                        inner_subj,
                        inner_obj,
                        list_type,
                        spans.clone(),
                    );
                    for_each_stmts_all
                        .entry(fe_key.clone())
                        .or_default()
                        .push(node.id);
                    active_for_each_stmts.insert(fe_key, node.id);
                }
                continue;
            }

            let &ParsedNodeForm::Statement(verb, subj, obj) = form else {
                continue;
            };

            // Self-referential entity declaration: `586 615 <class_tok>`.
            // Note: `Dc 615` ("Enclosing document") itself also has CSV classification
            // statements `586 615 l<gen_cat_or_script_id>` whose `obj` is an already-defined
            // BidiClass/GeneralCategory/Script seed entity; those are direct statements
            // about `Dc 615`, whereas all other `586 615 <class_tok>` nodes declare entities.
            let is_dc_615_classification_stmt = matches!(obj, DcShorthand::Long(obj_id) if matches!(
                seed_entity_by_id.get(&obj_id),
                Some(
                    SeedEntityKey::BidiClass(_)
                        | SeedEntityKey::GeneralCategory(_)
                        | SeedEntityKey::Script(_)
                )
            ));
            if verb == sh_is_instance_of
                && subj == sh_enclosing_doc
                && !is_dc_615_classification_stmt
            {
                if obj == sh_bidi_class
                    || obj == sh_char_gen_cat
                    || obj == sh_dc_gen_cat
                    || obj == sh_char_script
                    || obj == sh_uni_script
                    || obj == sh_entity_type
                    || obj == sh_unicode
                {
                    seed_candidate_class.insert(node.id, obj);
                } else {
                    entity_class_by_id.insert(node.id, obj);
                }
                continue;
            }

            if verb == sh_has_value
                || verb == sh_supersedes
                || verb == sh_retracts
            {
                continue;
            }
            if verb == sh_has_a && obj == sh_preferred {
                if let DcShorthand::Long(target_id) = subj {
                    if node_index_by_id
                        .get(&target_id)
                        .and_then(|&idx| parsed_forms.get(idx))
                        .is_some_and(|f| {
                            matches!(
                                f,
                                ParsedNodeForm::Statement(v, _, _)
                                    if *v == sh_has_a
                            )
                        })
                    {
                        continue;
                    }
                }
            }

            if verb == sh_has_a {
                if let Some(has_vals) = active_has_val_by_stmt.get(&node.id)
                    && !has_vals.is_empty()
                {
                    if obj == sh_data_source {
                        if let DcShorthand::Long(target_node_id) = subj {
                            provenance_stmt_ids.insert(node.id);
                            for &(has_val_id, val_tok) in has_vals {
                                provenance_stmt_ids.insert(has_val_id);
                                node_provenance_assertions
                                    .entry(target_node_id)
                                    .or_default()
                                    .push((node.id, has_val_id, val_tok));
                                node_data_source
                                    .insert(target_node_id, val_tok);
                            }
                            continue;
                        }
                    }
                    let pref_ids = active_pref_qual_by_stmt.get(&node.id);
                    let first_pref_id =
                        pref_ids.and_then(|ids| ids.last().copied());
                    if let Some(ids) = pref_ids {
                        for &extra_pref_id in ids
                            .get(..ids.len().saturating_sub(1))
                            .into_iter()
                            .flatten()
                        {
                            orphaned_stmt_ids.push(extra_pref_id);
                        }
                    }
                    for &(has_val_id, val_tok) in has_vals {
                        // Check if this names a seed entity (`584 l<seed_id> 572/574` -> `610 ... l<str_id>`).
                        if let (
                            DcShorthand::Long(seed_id),
                            DcShorthand::Long(str_id),
                        ) = (subj, val_tok)
                        {
                            if let (Some(&class_sh), Some(label)) = (
                                seed_candidate_class.get(&seed_id),
                                string_by_node_id.get(&str_id),
                            ) {
                                let key_opt = if class_sh == sh_bidi_class
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::BidiClass(
                                        label.clone(),
                                    ))
                                } else if (class_sh == sh_char_gen_cat
                                    || class_sh == sh_dc_gen_cat)
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::GeneralCategory(
                                        label.clone(),
                                    ))
                                } else if (class_sh == sh_char_script
                                    || class_sh == sh_uni_script)
                                    && obj == sh_canon_name
                                {
                                    Some(SeedEntityKey::Script(label.clone()))
                                } else if class_sh == sh_entity_type
                                    && obj == sh_canon_name
                                {
                                    Some(SeedEntityKey::NamedConstruct(
                                        label.clone(),
                                    ))
                                } else if class_sh == sh_unicode
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::UnicodeVersion(
                                        label.clone(),
                                    ))
                                } else {
                                    None
                                };
                                if let Some(seed_key) = key_opt {
                                    if let Some(&existing_seed_id) =
                                        seed_entity_ids.get(&seed_key)
                                    {
                                        if existing_seed_id != seed_id {
                                            orphaned_stmt_ids.push(has_val_id);
                                            orphaned_stmt_ids.push(node.id);
                                            orphaned_stmt_ids.push(seed_id);
                                            continue;
                                        }
                                    } else {
                                        seed_entity_by_id
                                            .insert(seed_id, seed_key.clone());
                                        seed_entity_ids
                                            .insert(seed_key, seed_id);
                                    }
                                }
                            }
                        }

                        if obj == sh_replacement {
                            if let Some(pref_id) = first_pref_id {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                                preferred_all_by_subj_val
                                    .entry((subj, val_tok))
                                    .or_default()
                                    .push((node.id, has_val_id, pref_id));
                                if let std::collections::btree_map::Entry::Vacant(e) = active_preferred.entry((subj, val_tok)) {
                                    e.insert((node.id, has_val_id, pref_id));
                                    preferred_by_subject
                                        .entry(subj)
                                        .or_default()
                                        .push(val_tok);
                                }
                                continue;
                            }
                        }

                        if single_valued_props.contains(&obj) {
                            single_props_by_subj_prop
                                .entry((subj, obj))
                                .or_default()
                                .push((node.id, has_val_id, val_tok));
                            active_single_props.insert(
                                (subj, obj),
                                (node.id, has_val_id, val_tok),
                            );
                        } else {
                            let preferred_id = first_pref_id;
                            if let Some(pref_id) = preferred_id {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                                active_multi_preferred
                                    .insert((subj, obj, val_tok), pref_id);
                            }
                            active_multi_props.insert(
                                (subj, obj, val_tok),
                                (node.id, has_val_id),
                            );
                            multi_props_by_subj_prop
                                .entry((subj, obj))
                                .or_default()
                                .push(ActivePropertyValue {
                                    has_a_id: node.id,
                                    has_val_id,
                                    value: val_tok,
                                    preferred_id,
                                });
                        }
                    }
                } else {
                    orphaned_stmt_ids.push(node.id);
                }
            } else {
                direct_stmts_all
                    .entry((verb, subj, obj))
                    .or_default()
                    .push(node.id);
                if active_direct_stmts
                    .insert((verb, subj, obj), node.id)
                    .is_none()
                {
                    direct_objects_by_verb_subj
                        .entry((verb, subj))
                        .or_default()
                        .push(obj);
                    direct_subjects_by_verb_obj
                        .entry((verb, obj))
                        .or_default()
                        .push(subj);
                }
            }
        }

        for (&has_a_id, pref_ids) in &active_pref_qual_by_stmt {
            if !consumed_pref_qual_has_a_ids.contains(&has_a_id) {
                orphaned_stmt_ids.extend(pref_ids.iter().copied());
            }
        }
        for &seed_id in seed_candidate_class.keys() {
            if !seed_entity_by_id.contains_key(&seed_id) {
                orphaned_stmt_ids.push(seed_id);
            }
        }
        orphaned_stmt_ids.sort_unstable();
        orphaned_stmt_ids.dedup();
        orphaned_stmt_ids.shrink_to_fit();

        for list in multi_props_by_subj_prop.values_mut() {
            if list.iter().any(|e| e.preferred_id.is_some()) {
                list.sort_by_key(|e| e.preferred_id.is_none());
            }
            list.shrink_to_fit();
        }

        all_for_each_stmt_spans.shrink_to_fit();
        let mut nodes = nodes;
        nodes.shrink_to_fit();

        let system_block_most_recent_node_id = nodes.iter().map(|n| n.id).max();
        static NEXT_SEED_GRAPH_INSTANCE_ID: std::sync::atomic::AtomicU64 =
            std::sync::atomic::AtomicU64::new(1);
        let instance_id = NEXT_SEED_GRAPH_INSTANCE_ID
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        Self {
            instance_id,
            nodes,
            node_index_by_id,
            superseded_by,
            retracted_by,
            inactive_ids,
            string_by_node_id,
            integer_by_node_id,
            seed_entity_ids,
            seed_entity_by_id,
            active_single_props,
            single_props_by_subj_prop,
            active_multi_props,
            active_multi_preferred,
            multi_props_by_subj_prop,
            active_preferred,
            preferred_all_by_subj_val,
            preferred_by_subject,
            active_direct_stmts,
            direct_stmts_all,
            active_for_each_stmts,
            for_each_stmts_all,
            all_for_each_stmt_spans,
            direct_objects_by_verb_subj,
            direct_subjects_by_verb_obj,
            orphaned_stmt_ids,
            node_data_source,
            provenance_stmt_ids,
            bundled_origin_node_ids: HashSet::new(),
            from_asset_bundle: false,
            superseding_stmt_by_old_id,
            node_provenance_assertions,
            subject_all_stmt_ids,
            has_val_stmt_ids_by_has_a,
            system_block_most_recent_node_id,
            entity_class_by_id,
            raw_posting_index: std::sync::OnceLock::new(),
            pure_bundled_snapshot: std::sync::OnceLock::new(),
        }
    }

    /// Builds a canonical value-node token sequence -> first allocated `u128` node ID map
    /// across active pure value nodes in this snapshot.
    #[must_use]
    pub(crate) fn build_value_node_by_tokens(
        &self,
    ) -> HashMap<Vec<DcShorthand>, u128> {
        let mut map = HashMap::new();
        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id) {
                continue;
            }
            if parse_statement_tokens(&node.tokens).is_none()
                && parse_for_each_statement_spans(&node.tokens).is_none()
                && parse_ambiguous_values_tokens(&node.tokens).is_none()
            {
                map.entry(node.tokens.clone()).or_insert(node.id);
            }
        }
        map
    }

    /// Collects semantic graph invariant anomalies (supersession cycles, or active
    /// `Dc 591` / `Dc 592` statements revising pure value nodes other than `Dc 348`
    /// disambiguation lists).
    #[must_use]
    pub fn collect_graph_invariant_anomalies(&self) -> Vec<String> {
        let sh_supersedes = sh(DC_SUPERSEDES);
        let sh_retracts = sh(DC_RETRACTS);
        let mut anomalies = Vec::new();

        for (&start_id, &first_next) in &self.superseded_by {
            let mut cur = first_next;
            let mut visited = HashSet::new();
            visited.insert(start_id);
            while let Some(&next) = self.superseded_by.get(&cur) {
                if !visited.insert(cur) {
                    if cur == start_id {
                        anomalies.push(format!(
                            "Graph supersession cycle detected starting at node l{start_id}"
                        ));
                    }
                    break;
                }
                cur = next;
            }
        }

        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id) {
                continue;
            }
            let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens)
            else {
                continue;
            };
            if verb == sh_supersedes {
                let DcShorthand::Long(old_id) = obj else {
                    continue;
                };
                let is_ambiguous_disambiguation =
                    if let DcShorthand::Long(new_id) = subj
                        && let Some(new_node) = self.get_node(new_id)
                    {
                        parse_ambiguous_values_tokens(&new_node.tokens)
                            .is_some()
                    } else {
                        false
                    };
                if !is_ambiguous_disambiguation
                    && let Some(old_node) = self.get_node(old_id)
                    && parse_statement_tokens(&old_node.tokens).is_none()
                    && parse_for_each_statement_spans(&old_node.tokens)
                        .is_none()
                    && parse_ambiguous_values_tokens(&old_node.tokens).is_none()
                {
                    anomalies.push(format!(
                        "Dc 591 (Supersedes) statement l{} targets pure value node l{old_id}",
                        node.id
                    ));
                }
            } else if verb == sh_retracts
                && let DcShorthand::Long(old_id) = obj
                && let Some(old_node) = self.get_node(old_id)
                && parse_statement_tokens(&old_node.tokens).is_none()
                && parse_for_each_statement_spans(&old_node.tokens).is_none()
                && parse_ambiguous_values_tokens(&old_node.tokens).is_none()
            {
                anomalies.push(format!(
                    "Dc 592 (Retracts) statement l{} targets pure value node l{old_id}",
                    node.id
                ));
            }
        }

        anomalies
    }

    /// Validates semantic graph invariants: errors strictly when `recover_graph` is `false`
    /// (the default), or logs warnings and continues when `recover_graph` is `true` (`--recover-graph`).
    pub fn validate_or_warn_graph_invariants(
        &self,
        recover_graph: bool,
    ) -> Result<()> {
        let anomalies = self.collect_graph_invariant_anomalies();
        if anomalies.is_empty() {
            return Ok(());
        }
        if recover_graph {
            for anomaly in &anomalies {
                warn_fmt!(
                    "Graph recovery (--recover-graph) continuing past invariant violation: {anomaly}"
                );
            }
            return Ok(());
        }
        if let Some(first) = anomalies.first() {
            bail!(
                "Graph invariant violation ({} total; pass --recover-graph to warn and recover): {first}",
                anomalies.len()
            );
        }
        Ok(())
    }

    /// Returns the highest allocated node ID in the System block at the time the graph bundle
    /// was created (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`).
    #[must_use]
    pub fn system_block_most_recent_node_id(&self) -> Option<u128> {
        self.system_block_most_recent_node_id
    }

    /// Returns `true` if this `SeedGraphIndex` was loaded from the runtime
    /// asset bundle (`ctoolbox.rsrc` / `system_graph_history.rsrc`), meaning
    /// historical `Dc 641` pins must be reconstructed via the asset bundle
    /// (merging `data/graph/` and `data/graph/system/`) rather than slicing
    /// active-only nodes in memory.
    #[must_use]
    pub const fn is_from_asset_bundle(&self) -> bool {
        self.from_asset_bundle
    }

    /// Returns the declared `Dc 635` (`"Collective Toolbox seed graph data source"`) token
    /// for `node_id` in the seed graph, if present.
    #[must_use]
    pub fn node_data_source(&self, node_id: u128) -> Option<DcShorthand> {
        self.node_data_source.get(&node_id).copied()
    }

    /// Returns `true` if the seed graph contains any `Dc 635` (`"Collective Toolbox seed graph data source"`)
    /// provenance declarations.
    #[must_use]
    pub fn has_in_graph_provenance(&self) -> bool {
        !self.node_data_source.is_empty()
    }

    /// Returns the total number of nodes in the loaded seed graph.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns a slice of all loaded `LedgerNode`s.
    #[must_use]
    pub fn nodes(&self) -> &[LedgerNode] {
        &self.nodes
    }

    /// Looks up a `LedgerNode` by its global node ID (`u128`).
    #[must_use]
    pub fn get_node(&self, id: u128) -> Option<&LedgerNode> {
        let &idx = self.node_index_by_id.get(&id)?;
        self.nodes.get(idx)
    }

    /// Returns `true` if `id` exists in the seed graph and has not been superseded or retracted.
    #[must_use]
    pub fn is_node_active(&self, id: u128) -> bool {
        self.node_index_by_id.contains_key(&id)
            && !self.inactive_ids.contains(&id)
    }

    /// Returns the total number of inactive (superseded or retracted) nodes in the seed graph.
    #[must_use]
    pub fn inactive_count(&self) -> usize {
        self.inactive_ids.len()
    }

    /// Returns the number of superseded nodes (`Dc 591`) in the seed graph.
    #[must_use]
    pub fn superseded_count(&self) -> usize {
        self.superseded_by.len()
    }

    /// Returns the number of retracted nodes (`Dc 592`) in the seed graph.
    #[must_use]
    pub fn retracted_count(&self) -> usize {
        self.retracted_by.len()
    }

    /// Follows any `Dc 591 "Supersedes"` chain from `id` to its terminal replacement node,
    /// and if that node (or `id` itself) is a `Dc 348 "Ambiguous values"` list (`348 310 ... 311`),
    /// returns the ordered candidate node IDs.
    #[must_use]
    pub fn get_ambiguous_candidates(&self, id: u128) -> Option<Vec<u128>> {
        let mut cur = id;
        let mut visited = HashSet::new();
        while let Some(&next) = self.superseded_by.get(&cur) {
            if !visited.insert(cur) {
                break;
            }
            cur = next;
        }
        let target_node = self.get_node(cur)?;
        parse_ambiguous_values_tokens(&target_node.tokens)
    }

    /// Returns the node ID that directly superseded `id` via `Dc 591` (`Supersedes`), if any.
    #[must_use]
    pub fn superseded_by(&self, id: u128) -> Option<u128> {
        self.superseded_by.get(&id).copied()
    }

    /// Returns the statement node ID that retracted `id` via `Dc 592` (`Retracts`), if any.
    #[must_use]
    pub fn retracted_by(&self, id: u128) -> Option<u128> {
        self.retracted_by.get(&id).copied()
    }

    /// Follows any `Dc 591` (`Supersedes`) chain starting from `id` to its latest active node ID,
    /// returning `None` if `id` is unknown, if the terminal revision was retracted (`Dc 592`),
    /// or if a supersession cycle is encountered.
    #[must_use]
    pub fn resolve_latest_node_id(&self, id: u128) -> Option<u128> {
        if !self.node_index_by_id.contains_key(&id) {
            return None;
        }
        let mut current = id;
        let mut steps = 0usize;
        while let Some(&next) = self.superseded_by.get(&current) {
            current = next;
            steps = steps.saturating_add(1);
            if steps > self.nodes.len() {
                return None;
            }
        }
        if self.inactive_ids.contains(&current) {
            None
        } else {
            Some(current)
        }
    }

    /// Resolves `id` through any active `Dc 591` (`Supersedes`) chain within this snapshot
    /// and returns the active terminal `LedgerNode`, or `None` if `id` is unknown, retracted
    /// (`Dc 592`), or outside the snapshot.
    #[must_use]
    pub fn get_active_node(&self, id: u128) -> Option<&LedgerNode> {
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.get_node(resolved_id)
    }

    fn raw_posting_index(&self) -> &RawNodePostingIndex {
        self.raw_posting_index
            .get_or_init(|| RawNodePostingIndex::build(&self.nodes))
    }

    fn effective_raw_max_pin(&self, max_pin: Option<u128>) -> Option<u128> {
        match (self.system_block_most_recent_node_id, max_pin) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    /// Returns the raw snapshot watermark bounded by optional `max_pin`.
    #[must_use]
    pub fn raw_watermark_at(&self, max_pin: Option<u128>) -> Option<u128> {
        self.effective_raw_max_pin(max_pin)
    }

    /// Returns the exact verbatim Dc token slice stored in raw node `id`
    /// (bounded by `self.system_block_most_recent_node_id` and `max_pin`),
    /// without interpreting `Dc 591` (`Supersedes`) or `Dc 592` (`Retracts`).
    #[must_use]
    pub fn query_raw_node_verbatim_at(
        &self,
        id: u128,
        max_pin: Option<u128>,
    ) -> Option<&[DcShorthand]> {
        if let Some(pin_id) = self.effective_raw_max_pin(max_pin)
            && id > pin_id
        {
            return None;
        }
        self.get_node(id).map(|n| n.tokens.as_slice())
    }

    /// Returns the exact verbatim Dc token slice stored in raw node `id`.
    #[must_use]
    pub fn query_raw_node_verbatim(&self, id: u128) -> Option<&[DcShorthand]> {
        self.query_raw_node_verbatim_at(id, None)
    }

    /// Returns all raw node IDs (sorted ascending, `<= max_pin`) whose verbatim
    /// token slice equals `tokens` exactly, without active/inactive filtering.
    #[must_use]
    pub fn query_raw_nodes_by_exact_tokens_at(
        &self,
        tokens: &[DcShorthand],
        max_pin: Option<u128>,
    ) -> &[u128] {
        let Some(ids) = self.raw_posting_index().by_exact_tokens.get(tokens)
        else {
            return &[];
        };
        if let Some(pin_id) = self.effective_raw_max_pin(max_pin) {
            let cutoff = ids.partition_point(|&id| id <= pin_id);
            // Reason for fallback: partition_point always returns an index in 0..=ids.len().
            return ids.get(..cutoff).unwrap_or(ids.as_slice());
        }
        ids.as_slice()
    }

    /// Returns all raw node IDs (sorted ascending) whose verbatim token slice equals `tokens`.
    #[must_use]
    pub fn query_raw_nodes_by_exact_tokens(
        &self,
        tokens: &[DcShorthand],
    ) -> &[u128] {
        self.query_raw_nodes_by_exact_tokens_at(tokens, None)
    }

    /// Returns up to `limit` raw nodes `(node_id, verbatim_tokens)` in strictly
    /// ascending `node_id` order (`node_id > after_id`, `node_id <= max_pin`)
    /// whose verbatim token slice contains all tokens in `required` (when
    /// `required` is empty, scans raw nodes sequentially).
    #[must_use]
    pub fn query_raw_nodes_containing_all_tokens_at(
        &self,
        required: &[DcShorthand],
        after_id: Option<u128>,
        limit: usize,
        max_pin: Option<u128>,
    ) -> Vec<(u128, &[DcShorthand])> {
        if limit == 0 {
            return Vec::new();
        }
        let start_idx = match after_id {
            Some(aid) => self.nodes.partition_point(|n| n.id <= aid),
            None => 0,
        };
        let end_idx = match self.effective_raw_max_pin(max_pin) {
            Some(pin_id) => self.nodes.partition_point(|n| n.id <= pin_id),
            None => self.nodes.len(),
        };
        if start_idx >= end_idx {
            return Vec::new();
        }
        if required.is_empty() {
            // Reason for fallback: start_idx < end_idx <= self.nodes.len() is checked above.
            return self
                .nodes
                .get(start_idx..end_idx)
                .unwrap_or(&[])
                .iter()
                .take(limit)
                .map(|n| (n.id, n.tokens.as_slice()))
                .collect();
        }

        let raw_idx = self.raw_posting_index();
        let mut unique_req: Vec<DcShorthand> =
            Vec::with_capacity(required.len());
        for &tok in required {
            if !unique_req.contains(&tok) {
                unique_req.push(tok);
            }
        }
        let mut posting_lists: Vec<&[u32]> =
            Vec::with_capacity(unique_req.len());
        for tok in unique_req {
            let Some(list) = raw_idx.by_token.get(&tok) else {
                return Vec::new();
            };
            posting_lists.push(list.as_slice());
        }
        posting_lists.sort_by_key(|list| list.len());
        let Some((&shortest, others)) = posting_lists.split_first() else {
            return Vec::new();
        };
        let lo = shortest.partition_point(|&pos| {
            // Reason for fallback: u32 always fits in usize on 32-bit and 64-bit targets.
            usize::try_from(pos).unwrap_or(usize::MAX) < start_idx
        });
        let hi = shortest.partition_point(|&pos| {
            // Reason for fallback: u32 always fits in usize on 32-bit and 64-bit targets.
            usize::try_from(pos).unwrap_or(usize::MAX) < end_idx
        });
        // Reason for fallback: lo <= hi <= shortest.len() because start_idx < end_idx.
        let candidates = shortest.get(lo..hi).unwrap_or(&[]);
        let mut out = Vec::with_capacity(candidates.len().min(limit));
        for &cand_u32 in candidates {
            if others
                .iter()
                .all(|other| other.binary_search(&cand_u32).is_ok())
                && let Ok(cand_idx) = usize::try_from(cand_u32)
                && let Some(node) = self.nodes.get(cand_idx)
            {
                out.push((node.id, node.tokens.as_slice()));
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }

    /// Returns up to `limit` raw nodes `(node_id, verbatim_tokens)` containing all tokens in `required`.
    #[must_use]
    pub fn query_raw_nodes_containing_all_tokens(
        &self,
        required: &[DcShorthand],
        after_id: Option<u128>,
        limit: usize,
    ) -> Vec<(u128, &[DcShorthand])> {
        self.query_raw_nodes_containing_all_tokens_at(
            required, after_id, limit, None,
        )
    }

    /// Resolves `tok` as a string value node (`DcShorthand::Long(id)`), returning its decoded UTF-8 string.
    #[must_use]
    pub fn get_string(&self, tok: DcShorthand) -> Option<&str> {
        let DcShorthand::Long(id) = tok else {
            return None;
        };
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.string_by_node_id.get(&resolved_id).map(String::as_str)
    }

    /// Resolves `tok` as an integer value node (`DcShorthand::Long(id)`), returning its decoded `u128`.
    #[must_use]
    pub fn get_integer(&self, tok: DcShorthand) -> Option<u128> {
        let DcShorthand::Long(id) = tok else {
            return None;
        };
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.integer_by_node_id.get(&resolved_id).copied()
    }

    /// Looks up the allocated `u128` node ID for a `SeedEntityKey`.
    #[must_use]
    pub fn get_seed_entity_id(&self, key: &SeedEntityKey) -> Option<u128> {
        self.seed_entity_ids.get(key).copied()
    }

    /// Looks up the `SeedEntityKey` for a seed entity node ID (`u128`),
    /// resolving through any active `Dc 591` (`Supersedes`) chain in the snapshot.
    #[must_use]
    pub fn get_seed_entity(&self, id: u128) -> Option<&SeedEntityKey> {
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.seed_entity_by_id.get(&resolved_id)
    }

    /// Returns the active value token for a single-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<DcShorthand> {
        self.active_single_props
            .get(&(subj, prop))
            .map(|&(_, _, val)| val)
    }

    /// Returns the full `ActivePropertyValue` (`has_a_id`, `has_val_id`, `value`) for a
    /// single-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_entry(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<ActivePropertyValue> {
        self.active_single_props.get(&(subj, prop)).map(
            |&(has_a_id, has_val_id, value)| ActivePropertyValue {
                has_a_id,
                has_val_id,
                value,
                preferred_id: None,
            },
        )
    }

    /// Returns the decoded UTF-8 string of a single-valued string property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_string(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<&str> {
        let val_tok = self.get_single_property(subj, prop)?;
        self.get_string(val_tok)
    }

    /// Returns the decoded `u128` integer of a single-valued integer property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_integer(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<u128> {
        let val_tok = self.get_single_property(subj, prop)?;
        self.get_integer(val_tok)
    }

    /// Returns all active `ActivePropertyValue` entries for a multi-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_multi_properties(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> &[ActivePropertyValue] {
        // Reason for fallback: subjects without any active multi-valued property values return an empty slice.
        self.multi_props_by_subj_prop
            .get(&(subj, prop))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all active preferred replacement target tokens (`<prefer>`) for `subj`.
    #[must_use]
    pub fn get_preferred_replacements(
        &self,
        subj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: subjects without preferred replacements return an empty slice.
        self.preferred_by_subject
            .get(&subj)
            .map_or(&[], Vec::as_slice)
    }

    /// Returns `true` if the direct binary statement `(verb, subj, obj)` is currently active.
    #[must_use]
    pub fn has_direct_statement(
        &self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> bool {
        self.active_direct_stmts.contains_key(&(verb, subj, obj))
    }

    /// Returns `true` if this graph snapshot contains at least one active `Dc 2736` (`Is deterministic`)
    /// statement (distinguishing post-`Dc 2736` snapshots from historical pins predating `Dc 2736`).
    #[must_use]
    pub fn has_any_is_deterministic_statements(&self) -> bool {
        self.direct_subjects_by_verb_obj
            .get(&(sh(DC_IS_DETERMINISTIC), sh(DC_BOOLEAN_TRUE)))
            .is_some_and(|subjs| !subjs.is_empty())
    }

    /// Returns `true` if `subj` has an active `Dc 2736` (`Is deterministic`) == `Dc 517` (`Boolean true`)
    /// statement and is either a Format Dc or a `.WASM*` Short Dc.
    #[must_use]
    pub fn is_deterministic_wasm_subject(&self, subj: DcShorthand) -> bool {
        if !self.has_direct_statement(
            sh(DC_IS_DETERMINISTIC),
            subj,
            sh(DC_BOOLEAN_TRUE),
        ) {
            return false;
        }
        match subj {
            DcShorthand::Format(_) => true,
            DcShorthand::Short(_) => {
                let sh_inst = sh(DC_IS_INSTANCE_OF);
                self.direct_objects_by_verb_subj
                    .get(&(sh_inst, subj))
                    .is_some_and(|objs| {
                        objs.iter().any(|&obj| {
                            if let DcShorthand::Long(seed_id) = obj
                                && let Some(SeedEntityKey::Script(s)) =
                                    self.get_seed_entity(seed_id)
                            {
                                s == ".WASM" || s.starts_with(".WASM ")
                            } else {
                                false
                            }
                        })
                    })
            }
            _ => false,
        }
    }

    /// Returns `true` if `subj`'s active `Dc 574 "Programmatic identifier"` (`Has a` statement node)
    /// has an active `Dc 645 "Is stable"` statement (`645 l<ident_has_a_id> 517`) that is
    /// `Dc 646 "In context of"` `f649` (`Collective Toolbox`).
    #[must_use]
    pub fn has_stable_programmatic_identifier(
        &self,
        subj: DcShorthand,
    ) -> bool {
        let Some(&(ident_has_a_id, _, _)) = self
            .active_single_props
            .get(&(subj, sh(DC_PROGRAMMATIC_IDENTIFIER)))
        else {
            return false;
        };
        let Some(&stable_stmt_id) = self.active_direct_stmts.get(&(
            sh(DC_IS_STABLE),
            DcShorthand::Long(ident_has_a_id),
            sh(DC_BOOLEAN_TRUE),
        )) else {
            return false;
        };
        self.active_direct_stmts.contains_key(&(
            sh(DC_IN_CONTEXT_OF),
            DcShorthand::Long(stable_stmt_id),
            sh(DC_COLLECTIVE_TOOLBOX),
        ))
    }

    pub(crate) fn format_stable_or_shorthand_token(
        &self,
        tok: DcShorthand,
    ) -> String {
        if self.has_stable_programmatic_identifier(tok) {
            if let Some(ident) = self
                .get_single_property_string(tok, sh(DC_PROGRAMMATIC_IDENTIFIER))
            {
                return ident.to_string();
            }
        }
        // Fallback for historical graph snapshots prior to Dc 645 (Is stable) or synthetic unit tests
        if !self
            .active_direct_stmts
            .keys()
            .any(|&(v, _, _)| v == sh(DC_IS_STABLE))
        {
            match tok {
                DcShorthand::Format(199) => return "Integer".to_string(),
                DcShorthand::Format(200) => return "Natural0".to_string(),
                DcShorthand::Format(351) => return "Natural1".to_string(),
                _ => {}
            }
        }
        tok.to_string()
    }

    /// Returns all active object tokens `obj` for direct binary statements `(verb, subj, obj)`.
    #[must_use]
    pub fn get_direct_objects(
        &self,
        verb: DcShorthand,
        subj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: (verb, subj) pairs without active statements return an empty slice.
        self.direct_objects_by_verb_subj
            .get(&(verb, subj))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all active subject tokens `subj` for direct binary statements `(verb, subj, obj)`.
    #[must_use]
    pub fn get_direct_subjects(
        &self,
        verb: DcShorthand,
        obj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: (verb, obj) pairs without active statements return an empty slice.
        self.direct_subjects_by_verb_obj
            .get(&(verb, obj))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns a map of all indexed `SeedEntityKey` entries to their allocated `u128` node IDs.
    #[must_use]
    pub fn seed_entities(&self) -> &HashMap<SeedEntityKey, u128> {
        &self.seed_entity_ids
    }

    /// Returns the map of all active single-valued properties `(subject, prop_token) -> (has_a_id, has_val_id, val_token)`.
    #[must_use]
    pub fn active_single_props(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand), (u128, u128, DcShorthand)> {
        &self.active_single_props
    }

    /// Returns the map of all active multi-valued properties `(subject, prop_token, val_token) -> (has_a_id, has_val_id)`.
    #[must_use]
    pub fn active_multi_props(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand, DcShorthand), (u128, u128)> {
        &self.active_multi_props
    }

    /// Returns the map of all active preferred replacements `(subject, val_token) -> (has_a_id, has_val_id, pref_qual_id)`.
    #[must_use]
    pub fn active_preferred(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand), (u128, u128, u128)> {
        &self.active_preferred
    }

    /// Returns the map of all active direct binary statements `(verb, subject, object) -> stmt_id`.
    #[must_use]
    pub fn active_direct_stmts(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128> {
        &self.active_direct_stmts
    }

    /// Returns the raw `.Semantic:Pattern` token slice for the active `Dc 594` (`Syntax rule`)
    /// property on `subj`, without allocating or decoding a Rust `SyntaxPattern` AST.
    #[must_use]
    pub fn get_syntax_rule_tokens(
        &self,
        subj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        let DcShorthand::Long(node_id) =
            self.get_single_property(subj, sh(DC_SYNTAX_RULE))?
        else {
            return None;
        };
        self.get_active_node(node_id).map(|n| n.tokens.as_slice())
    }

    /// Returns the raw `.Semantic:Pattern` token slice for a named syntax construct
    /// (e.g. `"number"`, `"string"`, `"value"`), without allocating a Rust `SyntaxPattern` AST.
    #[must_use]
    pub fn get_named_construct_tokens(
        &self,
        name: &str,
    ) -> Option<&[DcShorthand]> {
        let key = SeedEntityKey::NamedConstruct(name.to_string());
        let seed_id = self.get_seed_entity_id(&key)?;
        self.get_syntax_rule_tokens(DcShorthand::Long(seed_id))
    }

    /// Returns `true` if `tokens` begins with a Dc-WASM program (`Dc 1927 "Begin WASM program"`)
    /// or a `wasm_routine` literal (`Dc 260 "Begin literal value"`, `Dc 262 "Begin type definition"`,
    /// `Dc 280 "Built-in type identifier: Routine"`).
    #[must_use]
    pub fn tokens_start_wasm_definition(tokens: &[DcShorthand]) -> bool {
        let Some(&first) = tokens.first() else {
            return false;
        };
        if first == sh(DC_BEGIN_WASM_PROGRAM) {
            return true;
        }
        first == sh(DC_BEGIN_LITERAL)
            && tokens.get(1) == Some(&sh(DC_BEGIN_TYPE_DEF))
            && tokens.get(2) == Some(&sh(DC_TYPE_ROUTINE))
    }

    /// Returns `true` if `tokens` represents a Dc-WASM program, `wasm_routine` literal,
    /// WASM instruction/member helper fragment, or transitive reference to one in this snapshot.
    #[must_use]
    pub fn tokens_are_wasm_helper_or_definition(
        &self,
        tokens: &[DcShorthand],
    ) -> bool {
        let mut visited_nodes = HashSet::new();
        let mut visited_shorthands = HashSet::new();
        self.tokens_are_wasm_helper_or_definition_inner(
            tokens,
            &mut visited_nodes,
            &mut visited_shorthands,
        )
    }

    const fn is_document_syntax_or_framing_short_dc(short_id: u32) -> bool {
        matches!(
            short_id,
            256 | 260
                | 268
                | 276
                | 279
                | 307
                | 540
                | 541
                | 584
                | 585
                | 610
                | 616
                | 638
                | 1936
                | 1937
        )
    }

    fn tokens_are_wasm_helper_or_definition_inner(
        &self,
        tokens: &[DcShorthand],
        visited_nodes: &mut HashSet<u128>,
        visited_shorthands: &mut HashSet<DcShorthand>,
    ) -> bool {
        if Self::tokens_start_wasm_definition(tokens) {
            return true;
        }
        if tokens.first() == Some(&sh(DC_BEGIN_LITERAL)) {
            return false;
        }
        if self.tokens_are_stagel_item_or_module(tokens) {
            return false;
        }
        if tokens
            .iter()
            .any(|&tok| matches!(tok, DcShorthand::Short(647..=1928)))
        {
            return true;
        }
        for &tok in tokens {
            match tok {
                DcShorthand::Long(node_id) => {
                    if !visited_nodes.insert(node_id) {
                        continue;
                    }
                    if self.entity_class_by_id.contains_key(&node_id) {
                        for prop_dc in [
                            DC_CANONICAL_DECOMPOSITION,
                            DC_DECOMPOSITION,
                            DC_SEMANTIC_DECOMPOSITION,
                        ] {
                            for entry in
                                self.get_multi_properties(tok, sh(prop_dc))
                            {
                                if let DcShorthand::Long(val_id) = entry.value {
                                    if !visited_nodes.insert(val_id) {
                                        continue;
                                    }
                                    if let Some(val_node) = self
                                        .get_active_node(val_id)
                                        .or_else(|| self.get_node(val_id))
                                        && self
                                            .tokens_are_wasm_helper_or_definition_inner(
                                                &val_node.tokens,
                                                visited_nodes,
                                                visited_shorthands,
                                            )
                                    {
                                        return true;
                                    }
                                }
                            }
                        }
                        continue;
                    }
                    let node_opt = self
                        .get_active_node(node_id)
                        .or_else(|| self.get_node(node_id));
                    if let Some(node) = node_opt
                        && self.tokens_are_wasm_helper_or_definition_inner(
                            &node.tokens,
                            visited_nodes,
                            visited_shorthands,
                        )
                    {
                        return true;
                    }
                }
                DcShorthand::Short(short_id) => {
                    if Self::is_document_syntax_or_framing_short_dc(short_id) {
                        continue;
                    }
                    if !visited_shorthands.insert(tok) {
                        continue;
                    }
                    for prop_dc in [
                        DC_CANONICAL_DECOMPOSITION,
                        DC_DECOMPOSITION,
                        DC_SEMANTIC_DECOMPOSITION,
                    ] {
                        for entry in self.get_multi_properties(tok, sh(prop_dc))
                        {
                            if let DcShorthand::Long(node_id) = entry.value {
                                if !visited_nodes.insert(node_id) {
                                    continue;
                                }
                                let node_opt = self
                                    .get_active_node(node_id)
                                    .or_else(|| self.get_node(node_id));
                                if let Some(node) = node_opt
                                    && self
                                        .tokens_are_wasm_helper_or_definition_inner(
                                            &node.tokens,
                                            visited_nodes,
                                            visited_shorthands,
                                        )
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Resolves any active `.WASM` program (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`),
    /// `wasm_routine` definition, or transitive WASM helper attached to `subj` via
    /// `Dc 611 "Canonical decomposition"`, `Dc 571 "Decomposition"`,
    /// `Dc 614 "Semantic decomposition"`, or a trailing `Dc 607 "Pattern replacement"`
    /// action inside `subj`'s `Dc 594 "Syntax rule"`.
    #[must_use]
    pub fn get_wasm_definition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        let mut visited = HashSet::new();
        self.get_wasm_definition_tokens_inner(subj, &mut visited)
    }

    /// Resolves any active context-scoped `.WASM` program (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`)
    /// or `wasm_routine` definition attached to `subj` whose `Dc 646 "In context of"` qualifier
    /// matches `context_tokens` (preferring an exact match over a trailing `Dc 275 "*"` wildcard prefix).
    #[must_use]
    pub fn get_wasm_definition_tokens_in_context(
        &self,
        subj: DcShorthand,
        context_tokens: &[DcShorthand],
    ) -> Option<&[DcShorthand]> {
        if context_tokens.is_empty() {
            return self.get_wasm_definition_tokens(subj);
        }
        let props = [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ];
        // Pass 1: exact context match.
        for prop_dc in props {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                let exact_match = ctx_objs.iter().any(|&ctx_obj| {
                    self.context_object_exact_match(ctx_obj, context_tokens)
                });
                if exact_match
                    && let Some(node) = self.get_active_node(node_id)
                    && self.tokens_are_wasm_helper_or_definition(&node.tokens)
                {
                    return Some(node.tokens.as_slice());
                }
            }
        }
        // Pass 2: longest trailing `Dc 275 "*"` wildcard prefix match (e.g. `2576 275` or `2576 2576 275`).
        let mut best: Option<(usize, &[DcShorthand])> = None;
        for prop_dc in props {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                for &ctx_obj in ctx_objs {
                    if let Some(prefix_len) = self
                        .context_object_wildcard_prefix_len(
                            ctx_obj,
                            context_tokens,
                        )
                        && best
                            .is_none_or(|(best_len, _)| prefix_len > best_len)
                        && let Some(node) = self.get_active_node(node_id)
                        && self
                            .tokens_are_wasm_helper_or_definition(&node.tokens)
                    {
                        best = Some((prefix_len, node.tokens.as_slice()));
                    }
                }
            }
        }
        best.map(|(_, tokens)| tokens)
    }

    /// Lists all active context-scoped `.WASM` (`Dc 1927`..`Dc 1928`) definitions attached to
    /// `subj` in this snapshot (`(context_tokens, expanded_wasm_tokens)`), expanding interned
    /// Unicode runs and wrapping standalone `Dc 260`..`Dc 261` routines in `Dc 1927`..`Dc 1928`.
    #[must_use]
    pub fn list_active_contextual_wasm_definitions(
        &self,
        subj: DcShorthand,
    ) -> Vec<(Vec<DcShorthand>, Vec<DcShorthand>)> {
        let mut out: Vec<(Vec<DcShorthand>, Vec<DcShorthand>)> = Vec::new();
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node_id > pin_id
                {
                    continue;
                }
                let Some(node) = self.get_active_node(node_id) else {
                    continue;
                };
                if !self.tokens_are_wasm_helper_or_definition(&node.tokens) {
                    continue;
                }
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                if ctx_objs.is_empty() {
                    continue;
                }
                let mut expanded =
                    self.expand_interned_string_nodes(&node.tokens);
                if expanded.first() != Some(&sh(DC_BEGIN_WASM_PROGRAM)) {
                    let mut wrapped =
                        Vec::with_capacity(expanded.len().saturating_add(2));
                    wrapped.push(sh(DC_BEGIN_WASM_PROGRAM));
                    wrapped.extend(expanded);
                    wrapped.push(sh(DC_END_WASM_PROGRAM));
                    expanded = wrapped;
                }
                for &ctx_obj in ctx_objs {
                    let ctx_vec = if let Some(slice) =
                        self.context_object_tokens(ctx_obj)
                    {
                        slice.to_vec()
                    } else {
                        vec![ctx_obj]
                    };
                    if !out.iter().any(|(existing, _)| existing == &ctx_vec) {
                        out.push((ctx_vec, expanded.clone()));
                    }
                }
            }
        }
        out
    }

    fn context_object_tokens(
        &self,
        ctx_obj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        match ctx_obj {
            DcShorthand::Long(ctx_id) => {
                self.get_active_node(ctx_id).map(|n| n.tokens.as_slice())
            }
            _ => None,
        }
    }

    fn context_object_exact_match(
        &self,
        ctx_obj: DcShorthand,
        query: &[DcShorthand],
    ) -> bool {
        if let Some(slice) = self.context_object_tokens(ctx_obj) {
            slice == query
        } else {
            query.len() == 1 && query.first() == Some(&ctx_obj)
        }
    }

    fn context_object_wildcard_prefix_len(
        &self,
        ctx_obj: DcShorthand,
        query: &[DcShorthand],
    ) -> Option<usize> {
        let slice = self.context_object_tokens(ctx_obj)?;
        if slice.last() != Some(&sh(DC_TYPE_ANY)) {
            return None;
        }
        let prefix = slice.get(..slice.len().saturating_sub(1))?;
        if !prefix.is_empty()
            && query.len() > prefix.len()
            && query.starts_with(prefix)
        {
            Some(prefix.len())
        } else {
            None
        }
    }

    fn has_any_context_qualifier(&self, stmt_id: u128) -> bool {
        if !self
            .get_direct_objects(
                sh(DC_IN_CONTEXT_OF),
                DcShorthand::Long(stmt_id),
            )
            .is_empty()
        {
            return true;
        }
        self.subject_all_stmt_ids
            .get(&DcShorthand::Long(stmt_id))
            .is_some_and(|ids| {
                ids.iter().any(|&qid| {
                    self.get_node(qid)
                        .and_then(|n| parse_statement_tokens(&n.tokens))
                        .is_some_and(|(v, _, _)| v == sh(DC_IN_CONTEXT_OF))
                })
            })
    }

    fn get_wasm_definition_tokens_inner(
        &self,
        subj: DcShorthand,
        visited: &mut HashSet<DcShorthand>,
    ) -> Option<&[DcShorthand]> {
        if !visited.insert(subj) {
            return None;
        }
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                match entry.value {
                    DcShorthand::Long(node_id) => {
                        if let Some(node) = self.get_active_node(node_id)
                            && self.tokens_are_wasm_helper_or_definition(
                                &node.tokens,
                            )
                        {
                            return Some(node.tokens.as_slice());
                        }
                    }
                    DcShorthand::Short(_) | DcShorthand::Format(_) => {
                        if let Some(tokens) = self
                            .get_wasm_definition_tokens_inner(
                                entry.value,
                                visited,
                            )
                        {
                            return Some(tokens);
                        }
                    }
                    DcShorthand::Unicode(_) | DcShorthand::Local(_) => {}
                }
            }
        }

        if let Some(rule_tokens) = self.get_syntax_rule_tokens(subj) {
            let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
            let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
            let sh_repl = sh(DC_PATTERN_REPLACEMENT);
            if rule_tokens.last() == Some(&sh_close) {
                let mut depth = 0usize;
                let mut open_idx = None;
                for (idx, &tok) in rule_tokens.iter().enumerate().rev() {
                    if tok == sh_close {
                        depth = depth.saturating_add(1);
                    } else if tok == sh_open {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            open_idx = Some(idx);
                            break;
                        }
                    }
                }
                if let Some(start) = open_idx
                    && let Some(group_slice) = rule_tokens.get(start..)
                    && group_slice.get(1) == Some(&sh_repl)
                    && let Some(inner) =
                        group_slice.get(2..group_slice.len().saturating_sub(1))
                    && self.tokens_are_wasm_helper_or_definition(inner)
                {
                    if inner.len() == 1
                        && let Some(&DcShorthand::Long(node_id)) = inner.first()
                        && let Some(node) = self.get_active_node(node_id)
                    {
                        return Some(node.tokens.as_slice());
                    }
                    return Some(inner);
                }
            }
        }

        for &base_tok in self.get_direct_objects(sh(DC_IS_BASED_ON), subj) {
            if matches!(
                base_tok,
                DcShorthand::Short(_) | DcShorthand::Format(_)
            ) && let Some(tokens) =
                self.get_wasm_definition_tokens_inner(base_tok, visited)
            {
                return Some(tokens);
            }
        }
        None
    }

    /// Resolves `subj` (`DcShorthand::Short` or `DcShorthand::Format`) as a WASM helper or
    /// definition in this snapshot via `Dc 611 "Canonical decomposition"`,
    /// `Dc 571 "Decomposition"`, `Dc 614 "Semantic decomposition"`, or a trailing
    /// `Dc 607 "Pattern replacement"` action inside `subj`'s `Dc 594 "Syntax rule"`.
    ///
    /// # Errors
    /// Returns an error if `subj`'s WASM decomposition or target node was retracted in this
    /// snapshot, targets an unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn resolve_wasm_helper_shorthand(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(Option<u128>, &[DcShorthand])>> {
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                if let DcShorthand::Long(node_id) = entry.value {
                    if let Some(block_desc) =
                        ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                            node_id,
                        )
                    {
                        bail!(
                            "Graph WASM helper {subj} target l{node_id} references unsupported graph block ({block_desc})"
                        );
                    }
                    if let Some(pin_id) = self.system_block_most_recent_node_id
                        && node_id > pin_id
                    {
                        bail!(
                            "Graph WASM helper {subj} target l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                        );
                    }
                    if let Some(node) = self.get_active_node(node_id) {
                        if let Some(pin_id) =
                            self.system_block_most_recent_node_id
                            && node.id > pin_id
                        {
                            bail!(
                                "Graph WASM helper {subj} target l{} exceeds pinned System graph snapshot l{pin_id}",
                                node.id
                            );
                        }
                        if self
                            .tokens_are_wasm_helper_or_definition(&node.tokens)
                        {
                            return Ok(Some((
                                Some(node.id),
                                node.tokens.as_slice(),
                            )));
                        }
                    } else if self.retracted_by(node_id).is_some() {
                        bail!(
                            "Graph WASM helper {subj} target node l{node_id} was retracted in the active System graph snapshot"
                        );
                    }
                }
            }
        }

        if let Some(tokens) = self.get_wasm_definition_tokens(subj) {
            return Ok(Some((None, tokens)));
        }

        if let Some(stmt_ids) = self.subject_all_stmt_ids.get(&subj) {
            for &stmt_id in stmt_ids {
                let Some(stmt_node) = self.get_node(stmt_id) else {
                    continue;
                };
                let Some((verb, _, obj)) =
                    parse_statement_tokens(&stmt_node.tokens)
                else {
                    continue;
                };
                if verb == sh(DC_HAS_A)
                    && (obj == sh(DC_CANONICAL_DECOMPOSITION)
                        || obj == sh(DC_DECOMPOSITION)
                        || obj == sh(DC_SEMANTIC_DECOMPOSITION))
                    && !self.has_any_context_qualifier(stmt_id)
                    && let Some(has_vals) =
                        self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, val_tok) in has_vals {
                        if let DcShorthand::Long(target_id) = val_tok {
                            let is_wasm_target =
                                self.get_node(target_id).is_some_and(|n| {
                                    self.tokens_are_wasm_helper_or_definition(
                                        &n.tokens,
                                    )
                                });
                            if is_wasm_target
                                && (self.retracted_by(stmt_id).is_some()
                                    || self.retracted_by(has_val_id).is_some()
                                    || self.retracted_by(target_id).is_some()
                                    || self.inactive_ids.contains(&stmt_id)
                                    || self.inactive_ids.contains(&has_val_id)
                                    || self.inactive_ids.contains(&target_id))
                            {
                                bail!(
                                    "Graph WASM helper {subj} (or target node l{target_id}) was retracted in the active System graph snapshot"
                                );
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Returns the `<class_tok>` of an active non-seed entity node (`586 615 <class_tok>`),
    /// if `entity_id` is an active entity in this snapshot.
    #[must_use]
    pub fn get_entity_class(&self, entity_id: u128) -> Option<DcShorthand> {
        self.entity_class_by_id.get(&entity_id).copied()
    }

    /// Returns `true` if `subj` is a `DcShorthand::Format(_)` whose active script in this
    /// snapshot is `.Formats:transformation`.
    #[must_use]
    pub fn is_transformation_format_subject(&self, subj: DcShorthand) -> bool {
        if !matches!(subj, DcShorthand::Format(_)) {
            return false;
        }
        for &obj in self.get_direct_objects(sh(DC_IS_INSTANCE_OF), subj) {
            if let DcShorthand::Long(seed_id) = obj
                && let Some(SeedEntityKey::Script(script_name)) =
                    self.get_seed_entity(seed_id)
                && crate::syntax::is_transformation_format_category(script_name)
            {
                return true;
            }
        }
        false
    }

    /// Lists all active single-step converters (`[Dc 302 "Type conversion", src, dst]`) in this
    /// snapshot across standalone `Routine` entities (`Dc 280`) and `.Formats:transformation`
    /// Format Dcs (`DcShorthand::Format(_)`), ordered with `Dc 570 "Preferred"` entries first and
    /// ties broken by ascending global Dc ID.
    ///
    /// # Errors
    /// Returns an error if an active converter's decomposition target node was retracted,
    /// references an unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn list_all_active_converter_steps(
        &self,
    ) -> Result<Vec<ActiveConverterStep<'_>>> {
        let mut candidate_subjects: Vec<DcShorthand> = Vec::new();
        for (&entity_id, &class_tok) in &self.entity_class_by_id {
            if class_tok != sh(DC_TYPE_ROUTINE) {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && entity_id > pin_id
            {
                continue;
            }
            candidate_subjects.push(DcShorthand::Long(entity_id));
        }
        for &(subj, prop) in self.active_single_props.keys() {
            if prop == sh(DC_DATA_FORMAT_DESCRIPTION)
                && self.is_transformation_format_subject(subj)
            {
                candidate_subjects.push(subj);
            }
        }

        let mut steps: Vec<(bool, u128, ActiveConverterStep<'_>)> = Vec::new();
        for subj in candidate_subjects {
            let Some(&(has_a_id, has_val_id, DcShorthand::Long(fmt_node_id))) =
                self.active_single_props
                    .get(&(subj, sh(DC_DATA_FORMAT_DESCRIPTION)))
            else {
                continue;
            };
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id
                    || has_val_id > pin_id
                    || fmt_node_id > pin_id)
            {
                continue;
            }
            let Some(fmt_node) = self.get_active_node(fmt_node_id) else {
                continue;
            };
            let [conv_op, src, dst] = fmt_node.tokens.as_slice() else {
                continue;
            };
            if *conv_op != sh(DC_TYPE_CONVERSION) {
                continue;
            }

            let body = if let Some((_, wasm_tokens)) =
                self.resolve_wasm_helper_shorthand(subj)?
            {
                ActiveConverterBody::Wasm(wasm_tokens)
            } else if let Some((_, stagel_chars)) =
                self.resolve_stagel_decomposition_tokens(subj)?
            {
                ActiveConverterBody::StageL(stagel_chars)
            } else {
                continue;
            };

            let entity_pref =
                self.has_direct_statement(sh(DC_HAS_A), subj, sh(DC_PREFERRED));
            let decomp_pref = [
                DC_CANONICAL_DECOMPOSITION,
                DC_DECOMPOSITION,
                DC_SEMANTIC_DECOMPOSITION,
            ]
            .into_iter()
            .any(|prop_dc| {
                self.get_multi_properties(subj, sh(prop_dc))
                    .iter()
                    .any(|e| e.preferred_id.is_some())
            });
            let is_preferred = entity_pref || decomp_pref;
            let gid = subj.to_global_id()?;
            steps.push((
                !is_preferred,
                gid,
                ActiveConverterStep {
                    subject: subj,
                    src: *src,
                    dst: *dst,
                    is_preferred,
                    body,
                },
            ));
        }

        steps.sort_by_key(|&(not_pref, gid, _)| (not_pref, gid));
        Ok(steps.into_iter().map(|(_, _, step)| step).collect())
    }

    /// Resolves the shortest active conversion path (`[Dc 302 src_0 dst_0]`, ...,
    /// `[Dc 302 src_k dst]`) from `src` to `dst` in this snapshot, preferring `Dc 570 "Preferred"`
    /// converters at each hop and breaking ties deterministically by ascending global Dc ID.
    ///
    /// # Errors
    /// Returns an error if any candidate converter's target node is invalid in this snapshot.
    pub fn resolve_active_converter_chain(
        &self,
        src: DcShorthand,
        dst: DcShorthand,
    ) -> Result<Option<Vec<ActiveConverterStep<'_>>>> {
        let all_steps = self.list_all_active_converter_steps()?;
        if all_steps.is_empty() {
            return Ok(None);
        }

        let mut queue: std::collections::VecDeque<DcShorthand> =
            std::collections::VecDeque::new();
        let mut prev_step_idx: HashMap<DcShorthand, usize> = HashMap::new();
        let mut visited: HashSet<DcShorthand> = HashSet::new();
        visited.insert(src);
        queue.push_back(src);

        while let Some(curr) = queue.pop_front() {
            for (idx, step) in all_steps.iter().enumerate() {
                if step.src != curr {
                    continue;
                }
                if step.dst == dst {
                    let mut rev_indices = vec![idx];
                    let mut back = curr;
                    while back != src {
                        let Some(&p_idx) = prev_step_idx.get(&back) else {
                            break;
                        };
                        rev_indices.push(p_idx);
                        let Some(p_step) = all_steps.get(p_idx) else {
                            break;
                        };
                        back = p_step.src;
                    }
                    rev_indices.reverse();
                    let mut chain = Vec::with_capacity(rev_indices.len());
                    for s_idx in rev_indices {
                        if let Some(s) = all_steps.get(s_idx) {
                            chain.push(s.clone());
                        }
                    }
                    return Ok(Some(chain));
                }
                if visited.insert(step.dst) {
                    prev_step_idx.insert(step.dst, idx);
                    queue.push_back(step.dst);
                }
            }
        }
        Ok(None)
    }

    /// Resolves the highest-precedence direct `.WASM` converter (`[Dc 302 "Type conversion", src, dst]`)
    /// in this snapshot (either a `.Formats:transformation` Format Dc or a standalone `Routine`
    /// entity), returning `(subject_global_dc_id, wasm_tokens)`.
    ///
    /// # Errors
    /// Returns an error if a matching active converter's target node was retracted, references an
    /// unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn resolve_active_converter_routine(
        &self,
        src: DcShorthand,
        dst: DcShorthand,
    ) -> Result<Option<(u128, &[DcShorthand])>> {
        for step in self.list_all_active_converter_steps()? {
            if step.src == src
                && step.dst == dst
                && let ActiveConverterBody::Wasm(wasm_tokens) = step.body
            {
                return Ok(Some((step.subject.to_global_id()?, wasm_tokens)));
            }
        }
        Ok(None)
    }

    pub(crate) fn is_closed_string_literal_node(
        tokens: &[DcShorthand],
    ) -> bool {
        tokens.first() == Some(&sh(DC_BEGIN_LITERAL))
            && find_closed_delimited_span(
                tokens,
                0,
                sh(DC_END_LITERAL),
                sh(DC_ESCAPE),
            ) == Some(tokens.len().saturating_sub(1))
    }

    /// Returns `true` when `tokens` is a single self-contained single-line or
    /// block comment frame (`246`/`247`..`248` or `249`/`250`..`251`).
    #[must_use]
    pub(crate) fn is_closed_comment_node(tokens: &[DcShorthand]) -> bool {
        if tokens.len() < 2 {
            return false;
        }
        let sh_escape = sh(DC_ESCAPE);
        let Some(&first) = tokens.first() else {
            return false;
        };
        let close = if first == sh(DC_BEGIN_SINGLE_LINE_COMMENT)
            || first == sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE)
        {
            sh(DC_END_SINGLE_LINE_COMMENT)
        } else if first == sh(DC_BEGIN_BLOCK_COMMENT)
            || first == sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE)
        {
            sh(DC_END_BLOCK_COMMENT)
        } else {
            return false;
        };
        find_closed_delimited_span(tokens, 0, close, sh_escape)
            == Some(tokens.len().saturating_sub(1))
    }

    /// Returns `true` when `tokens` is a single self-contained identifier frame
    /// (`Dc 270 .. Dc 271`, length >= 3) without unescaped nested `270` openers.
    #[must_use]
    pub(crate) fn is_closed_identifier_node(tokens: &[DcShorthand]) -> bool {
        if tokens.len() < 3 {
            return false;
        }
        let sh_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_close = sh(DC_END_IDENTIFIER);
        let sh_escape = sh(DC_ESCAPE);
        if tokens.first() != Some(&sh_open) {
            return false;
        }
        let end_pos = tokens.len().saturating_sub(1);
        if find_closed_delimited_span(tokens, 0, sh_close, sh_escape)
            != Some(end_pos)
        {
            return false;
        }
        let mut idx = 1usize;
        while idx < end_pos {
            let Some(&tok) = tokens.get(idx) else {
                break;
            };
            if tok == sh_escape {
                idx = idx.saturating_add(2);
                continue;
            }
            if tok == sh_open {
                return false;
            }
            idx = idx.saturating_add(1);
        }
        true
    }

    pub(crate) fn is_legacy_unicode_run_node(tokens: &[DcShorthand]) -> bool {
        !tokens.is_empty()
            && tokens.iter().all(|t| matches!(t, DcShorthand::Unicode(_)))
    }

    /// Returns `true` when `tokens` at `type_open_idx` starts with `Dc 262 "Begin type definition"`
    /// and finds its matching `Dc 263 "End type definition"` strictly before `limit_idx`.
    #[must_use]
    pub(crate) fn find_matching_type_def_end(
        tokens: &[DcShorthand],
        type_open_idx: usize,
        limit_idx: usize,
    ) -> Option<usize> {
        let sh_open = sh(DC_BEGIN_TYPE_DEF);
        let sh_close = sh(DC_END_TYPE_DEF);
        let sh_escape = sh(DC_ESCAPE);
        if tokens.get(type_open_idx) != Some(&sh_open) {
            return None;
        }
        let mut depth = 1usize;
        let mut cur = type_open_idx.saturating_add(1);
        while cur < limit_idx {
            let tok = *tokens.get(cur)?;
            if tok == sh_escape {
                cur = cur.saturating_add(2);
                continue;
            }
            if tok == sh_open {
                depth = depth.saturating_add(1);
            } else if tok == sh_close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(cur);
                }
            }
            cur = cur.saturating_add(1);
        }
        None
    }

    /// Returns `true` when the `Dc 260 "Begin literal value"` frame at `lit_open_idx`
    /// declares `Dc 640 "Built-in type identifier: Atom Dc (unevaluated Document Character reference)"`
    /// (or `[list:atom_dc]`), suppressing normalization across its payload.
    #[must_use]
    pub(crate) fn is_atom_dc_literal_header(
        tokens: &[DcShorthand],
        lit_open_idx: usize,
    ) -> bool {
        let sh_type_atom_dc = sh(DC_TYPE_ATOM_DC);
        let sh_type_open = sh(DC_BEGIN_TYPE_DEF);
        let sh_list_open = sh(DC_BEGIN_LIST);
        let nx1 = tokens.get(lit_open_idx.saturating_add(1));
        if nx1 == Some(&sh_type_atom_dc) {
            return true;
        }
        if nx1 == Some(&sh_type_open) {
            let nx2 = tokens.get(lit_open_idx.saturating_add(2));
            if nx2 == Some(&sh_type_atom_dc) {
                return true;
            }
            if nx2 == Some(&sh_list_open)
                && tokens.get(lit_open_idx.saturating_add(3))
                    == Some(&sh_type_atom_dc)
            {
                return true;
            }
        }
        false
    }

    /// Returns `true` when `tokens` is a bare sequence value node (without outer
    /// string/comment/identifier framing, statements, or module/WASM headers)
    /// eligible to splice inline inside `[string]`, comment, and `[identifier]` frames.
    #[must_use]
    pub(crate) fn is_bare_payload_value_node(tokens: &[DcShorthand]) -> bool {
        let Some(&first) = tokens.first() else {
            return false;
        };
        if parse_statement_tokens(tokens).is_some()
            || parse_for_each_statement_spans(tokens).is_some()
            || parse_ambiguous_values_tokens(tokens).is_some()
            || Self::tokens_start_wasm_definition(tokens)
            || Self::is_closed_string_literal_node(tokens)
            || Self::is_closed_comment_node(tokens)
            || Self::is_closed_identifier_node(tokens)
        {
            return false;
        }
        !matches!(
            first,
            t if t == sh(DC_BEGIN_MODULE)
                || t == sh(DC_BEGIN_STAGER_MODULE)
                || t == sh(DC_BEGIN_ROUTINE_DECL)
                || t == sh(DC_BEGIN_ROUTINE)
                || t == sh(DC_BEGIN_TEST_BLOCK)
                || t == sh(DC_DECLARE_CONST)
                || t == sh(DC_DECLARE_PUB)
                || t == sh(DC_BEGIN_POSITIONAL_STRUCT_DECL)
                || t == sh(DC_DECLARE_BRAND_TYPE)
                || t == sh(DC_BEGIN_NAMED_STRUCT_DECL)
                || t == sh(DC_BEGIN_ENUM_DECL)
        )
    }

    fn expand_bare_payload_with_lookup_inner<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
        visiting: &mut HashSet<u128>,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let mut out = Vec::with_capacity(tokens.len());
        let mut i = 0usize;
        while let Some(&tok) = tokens.get(i) {
            if tok == sh_escape || tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    i = i.saturating_add(2);
                } else {
                    i = i.saturating_add(1);
                }
                continue;
            }
            if let DcShorthand::Long(child_id) = tok
                && !visiting.contains(&child_id)
                && let Some(child_tokens) = lookup(child_id)
                && Self::is_bare_payload_value_node(child_tokens)
            {
                visiting.insert(child_id);
                let expanded = Self::expand_bare_payload_with_lookup_inner(
                    child_tokens,
                    lookup,
                    visiting,
                );
                visiting.remove(&child_id);
                out.extend(expanded);
            } else {
                out.push(tok);
            }
            i = i.saturating_add(1);
        }
        out
    }

    fn push_re_escaped_for_frame(
        out: &mut Vec<DcShorthand>,
        expanded_payload: &[DcShorthand],
        frame_closer: DcShorthand,
        escape_leading_type_or_format: bool,
    ) {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_type_open = sh(DC_BEGIN_TYPE_DEF);
        let mut idx = 0usize;
        while let Some(&tok) = expanded_payload.get(idx) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) =
                    expanded_payload.get(idx.saturating_add(1))
                {
                    if next_tok == sh_escape
                        && let Some(&esc_tok) =
                            expanded_payload.get(idx.saturating_add(2))
                    {
                        out.push(sh_escape);
                        out.push(esc_tok);
                        idx = idx.saturating_add(3);
                        continue;
                    }
                    if next_tok == frame_closer {
                        out.push(sh_escape);
                    }
                    out.push(next_tok);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            if tok == sh_escape {
                out.push(tok);
                if let Some(&next_tok) =
                    expanded_payload.get(idx.saturating_add(1))
                {
                    out.push(next_tok);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            let needs_escape = tok == frame_closer
                || (escape_leading_type_or_format
                    && idx == 0
                    && (matches!(tok, DcShorthand::Format(_))
                        || tok == sh_type_open));
            if needs_escape {
                out.push(sh_escape);
            }
            out.push(tok);
            idx = idx.saturating_add(1);
        }
    }

    /// Expands interned bare sequence payloads inside `[string]`, comment, and
    /// `[identifier]` frames, as well as historical closed `[string]` (`260..261`),
    /// comment (`246/247..248`, `249/250..251`), identifier (`270..271`), and
    /// pure-Unicode run node references, honoring `Dc 2239` (`Quote following Dc as atom`)
    /// with cycle protection.
    #[must_use]
    pub(crate) fn expand_interned_nodes_with_lookup<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let mut visiting = HashSet::new();
        Self::expand_interned_nodes_with_lookup_inner(
            tokens,
            lookup,
            &mut visiting,
        )
    }

    fn expand_interned_nodes_with_lookup_inner<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
        visiting: &mut HashSet<u128>,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let sh_escape = sh(DC_ESCAPE);
        let sh_atom = sh(DC_EVALUATE_VALUE_AS_ATOM);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_type_atom_dc = sh(DC_TYPE_ATOM_DC);
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_lit_close = sh(DC_END_LITERAL);
        let sh_ident_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_ident_close = sh(DC_END_IDENTIFIER);
        let sh_cmt_inline = sh(DC_BEGIN_SINGLE_LINE_COMMENT);
        let sh_cmt_nl = sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE);
        let sh_cmt_close = sh(DC_END_SINGLE_LINE_COMMENT);
        let sh_blk_inline = sh(DC_BEGIN_BLOCK_COMMENT);
        let sh_blk_nl = sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE);
        let sh_blk_close = sh(DC_END_BLOCK_COMMENT);

        let mut out = Vec::with_capacity(tokens.len());
        let mut in_lit = false;
        let mut lit_is_atom_dc = false;
        let mut in_ident = false;
        let mut ident_has_type = false;
        let mut ident_has_payload = false;
        let mut comment_close: Option<DcShorthand> = None;
        let mut i = 0usize;
        while let Some(&tok) = tokens.get(i) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    if next_tok == sh_escape
                        && let Some(&esc_tok) = tokens.get(i.saturating_add(2))
                    {
                        out.push(esc_tok);
                        i = i.saturating_add(3);
                    } else {
                        i = i.saturating_add(2);
                    }
                } else {
                    i = i.saturating_add(1);
                }
                if in_ident {
                    ident_has_payload = true;
                }
                continue;
            }
            if tok == sh_escape {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    i = i.saturating_add(2);
                } else {
                    i = i.saturating_add(1);
                }
                if in_ident {
                    ident_has_payload = true;
                }
                continue;
            }
            if let Some(close_tok) = comment_close {
                if tok == close_tok {
                    comment_close = None;
                    out.push(tok);
                } else if let DcShorthand::Long(child_id) = tok
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        close_tok,
                        false,
                    );
                } else {
                    out.push(tok);
                }
                i = i.saturating_add(1);
                continue;
            }
            if in_ident {
                if tok == sh_ident_close {
                    in_ident = false;
                    ident_has_type = false;
                    ident_has_payload = false;
                    out.push(tok);
                } else if let DcShorthand::Long(child_id) = tok
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        sh_ident_close,
                        !ident_has_type && !ident_has_payload,
                    );
                    ident_has_payload = true;
                } else {
                    out.push(tok);
                    ident_has_payload = true;
                }
                i = i.saturating_add(1);
                continue;
            }
            if in_lit {
                if tok == sh_lit_close {
                    in_lit = false;
                    lit_is_atom_dc = false;
                    out.push(tok);
                } else if !lit_is_atom_dc
                    && let DcShorthand::Long(child_id) = tok
                    && !matches!(
                        out.last().copied(),
                        Some(t) if t == sh_atom || t == sh_type_atom_dc
                    )
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        sh_lit_close,
                        false,
                    );
                } else {
                    // Note on historical commit range `0c62a50a4`..`8853f856e`
                    // (2026-11-21, nodes `l8589994095`..`l8589995915`, repaired
                    // in the next commit `fe9d129bf` at `l8589997484`):
                    // `0c62a50a4` interned the trailing `[Dc 260, Dc 261]` of
                    // `dc:260` (`260 262 640 263 260 261`) into `l8589994151`,
                    // leaving `260 262 640 263 l8589994151` unclosed. Because
                    // `0c62a50a4` failed its asset-bundle journal check and
                    // `8853f856e` genuinely failed `Dc 2608` compilation at
                    // `l8589995915`, we intentionally do NOT synthesize a
                    // missing `Dc 261` closer here so historical pin replay at
                    // `l8589995915` authentically preserves its contemporary
                    // failure rather than performing an ahistoric repair.
                    out.push(tok);
                }
                i = i.saturating_add(1);
                continue;
            }

            if tok == sh_cmt_inline || tok == sh_cmt_nl {
                comment_close = Some(sh_cmt_close);
                out.push(tok);
            } else if tok == sh_blk_inline || tok == sh_blk_nl {
                comment_close = Some(sh_blk_close);
                out.push(tok);
            } else if tok == sh_ident_open {
                out.push(tok);
                in_ident = true;
                ident_has_type = false;
                ident_has_payload = false;
                if let Some(end_idx) = find_closed_delimited_span(
                    tokens,
                    i,
                    sh_ident_close,
                    sh_escape,
                ) {
                    if let Some(&fmt_tok) = tokens.get(i.saturating_add(1))
                        && matches!(fmt_tok, DcShorthand::Format(_))
                        && i.saturating_add(2) < end_idx
                    {
                        out.push(fmt_tok);
                        ident_has_type = true;
                        i = i.saturating_add(2);
                        continue;
                    } else if tokens.get(i.saturating_add(1))
                        == Some(&sh(DC_BEGIN_TYPE_DEF))
                        && let Some(type_end) = Self::find_matching_type_def_end(
                            tokens,
                            i.saturating_add(1),
                            end_idx,
                        )
                        && type_end.saturating_add(1) < end_idx
                        && let Some(type_slice) =
                            tokens.get(i.saturating_add(1)..=type_end)
                    {
                        out.extend_from_slice(type_slice);
                        ident_has_type = true;
                        i = type_end.saturating_add(1);
                        continue;
                    }
                }
            } else if tok == sh_lit_open {
                let is_routine_lit = tokens.get(i.saturating_add(1))
                    == Some(&sh(DC_BEGIN_TYPE_DEF))
                    && tokens.get(i.saturating_add(2))
                        == Some(&sh(DC_TYPE_ROUTINE));
                out.push(tok);
                if !is_routine_lit {
                    in_lit = true;
                    lit_is_atom_dc = Self::is_atom_dc_literal_header(tokens, i);
                    if !lit_is_atom_dc
                        && tokens.get(i.saturating_add(1))
                            == Some(&sh(DC_BEGIN_TYPE_DEF))
                        && let Some(end_idx) = find_closed_delimited_span(
                            tokens,
                            i,
                            sh_lit_close,
                            sh_escape,
                        )
                        && let Some(type_end) = Self::find_matching_type_def_end(
                            tokens,
                            i.saturating_add(1),
                            end_idx,
                        )
                        && let Some(type_slice) =
                            tokens.get(i.saturating_add(1)..=type_end)
                    {
                        out.extend_from_slice(type_slice);
                        i = type_end.saturating_add(1);
                        continue;
                    }
                }
            } else if let DcShorthand::Long(child_id) = tok
                && out.last().copied() != Some(sh_atom)
                && !visiting.contains(&child_id)
                && let Some(child_tokens) = lookup(child_id)
                && (Self::is_closed_string_literal_node(child_tokens)
                    || Self::is_closed_comment_node(child_tokens)
                    || Self::is_closed_identifier_node(child_tokens)
                    || Self::is_legacy_unicode_run_node(child_tokens))
            {
                visiting.insert(child_id);
                let expanded_child =
                    Self::expand_interned_nodes_with_lookup_inner(
                        child_tokens,
                        lookup,
                        visiting,
                    );
                visiting.remove(&child_id);
                out.extend(expanded_child);
            } else {
                out.push(tok);
            }
            i = i.saturating_add(1);
        }
        out
    }

    /// Expands interned `[string]` (`Dc 260 .. Dc 261`), comment
    /// (`Dc 246/247..248`, `Dc 249/250..251`), identifier (`Dc 270..271`), and
    /// legacy pre-cleanup pure-Unicode run nodes back into inline Dc tokens.
    #[must_use]
    pub fn expand_interned_string_nodes(
        &self,
        tokens: &[DcShorthand],
    ) -> Vec<DcShorthand> {
        Self::expand_interned_nodes_with_lookup(tokens, &|child_id| {
            self.get_active_node(child_id).map(|n| n.tokens.as_slice())
        })
    }

    /// Returns `true` if `raw_tokens` (after expanding interned `[string]`
    /// nodes and skipping leading single-line comment frames) begins with a
    /// StageL 3 module or top-level declaration Token Dc.
    #[must_use]
    pub fn tokens_are_stagel_item_or_module(
        &self,
        raw_tokens: &[DcShorthand],
    ) -> bool {
        let expanded = self.expand_interned_string_nodes(raw_tokens);
        let mut chars = Vec::with_capacity(expanded.len());
        for tok in expanded {
            let Ok(gid) = tok.to_global_id() else {
                return false;
            };
            chars.push(DcChar::from_u128(gid));
        }
        let stripped = crate::stagel3::dc_tokens::strip_comment_frames(&chars);
        let Some(first) = stripped.first().copied() else {
            return false;
        };
        let u = first.to_u128();
        self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginModule,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginStagerModule,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginRoutineDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginRoutine,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginPositionalStructDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclareBrandType,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginNamedStructDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginEnumDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclarePub,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclareConst,
        )
    }

    pub(crate) fn token_fills_canonical_or_equiv_role(
        &self,
        token: u128,
        role: crate::syntax::DcRole,
    ) -> bool {
        if role.matches_canonical(token) {
            return true;
        }
        let eq_verb = sh(crate::dc::DC_IS_EQUAL_TO);
        let start = DcShorthand::from_global_id(token);
        let mut visited = HashSet::new();
        visited.insert(start);
        let mut stack = vec![start];
        while let Some(cur) = stack.pop() {
            if let Some(objs) =
                self.direct_objects_by_verb_subj.get(&(eq_verb, cur))
            {
                for &partner in objs {
                    if visited.insert(partner) {
                        if partner
                            .to_global_id()
                            .is_ok_and(|gid| role.matches_canonical(gid))
                        {
                            return true;
                        }
                        stack.push(partner);
                    }
                }
            }
            if let Some(subjs) =
                self.direct_subjects_by_verb_obj.get(&(eq_verb, cur))
            {
                for &partner in subjs {
                    if visited.insert(partner) {
                        if partner
                            .to_global_id()
                            .is_ok_and(|gid| role.matches_canonical(gid))
                        {
                            return true;
                        }
                        stack.push(partner);
                    }
                }
            }
        }
        false
    }

    /// Resolves `subj` (`DcShorthand::Long`, `Short`, or `Format`) to its active StageL 3
    /// Token-Dc decomposition (`(value_node_id, expanded_dc_chars)`) in this snapshot via
    /// `Dc 611 "Canonical decomposition"`, `Dc 571 "Decomposition"`, or
    /// `Dc 614 "Semantic decomposition"`.
    ///
    /// # Errors
    /// Returns an error if `subj` or its StageL decomposition target node was retracted in this
    /// snapshot (`Dc 592 "Retracts"`), references an unsupported graph block, or exceeds the
    /// pinned System graph snapshot (`Dc 641`).
    pub fn resolve_stagel_decomposition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(u128, Vec<DcChar>)>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(block_desc) =
                ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                    subj_id,
                )
            {
                bail!(
                    "Graph StageL entity {subj} references unsupported graph block ({block_desc})"
                );
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                bail!(
                    "Graph StageL entity {subj} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
            if self.retracted_by(subj_id).is_some() {
                bail!(
                    "Graph StageL entity {subj} was retracted in the active System graph snapshot"
                );
            }
        }

        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                if let DcShorthand::Long(node_id) = entry.value {
                    if let Some(block_desc) =
                        ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                            node_id,
                        )
                    {
                        bail!(
                            "Graph StageL item {subj} target l{node_id} references unsupported graph block ({block_desc})"
                        );
                    }
                    if let Some(pin_id) = self.system_block_most_recent_node_id
                        && node_id > pin_id
                    {
                        bail!(
                            "Graph StageL item {subj} target l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                        );
                    }
                    if let Some(node) = self.get_active_node(node_id) {
                        if let Some(pin_id) =
                            self.system_block_most_recent_node_id
                            && node.id > pin_id
                        {
                            bail!(
                                "Graph StageL item {subj} target l{} exceeds pinned System graph snapshot l{pin_id}",
                                node.id
                            );
                        }
                        if self.tokens_are_stagel_item_or_module(&node.tokens) {
                            let expanded =
                                self.expand_interned_string_nodes(&node.tokens);
                            let mut dc_chars =
                                Vec::with_capacity(expanded.len());
                            for tok in expanded {
                                let gid = tok.to_global_id().with_context(
                                    || {
                                        format!(
                                            "Invalid DcShorthand token {tok} inside StageL decomposition l{}",
                                            node.id
                                        )
                                    },
                                )?;
                                dc_chars.push(DcChar::from_u128(gid));
                            }
                            return Ok(Some((node.id, dc_chars)));
                        }
                    } else if self.retracted_by(node_id).is_some() {
                        bail!(
                            "Graph StageL item {subj} target node l{node_id} was retracted in the active System graph snapshot"
                        );
                    }
                }
            }
        }

        if let DcShorthand::Long(subj_id) = subj
            && let Some(node) = self.get_active_node(subj_id)
            && self.tokens_are_stagel_item_or_module(&node.tokens)
        {
            let expanded = self.expand_interned_string_nodes(&node.tokens);
            let mut dc_chars = Vec::with_capacity(expanded.len());
            for tok in expanded {
                let gid = tok.to_global_id().with_context(|| {
                    format!(
                        "Invalid DcShorthand token {tok} inside StageL value node l{}",
                        node.id
                    )
                })?;
                dc_chars.push(DcChar::from_u128(gid));
            }
            return Ok(Some((node.id, dc_chars)));
        }

        if let Some(stmt_ids) = self.subject_all_stmt_ids.get(&subj) {
            for &stmt_id in stmt_ids {
                let Some(stmt_node) = self.get_node(stmt_id) else {
                    continue;
                };
                let Some((verb, _, obj)) =
                    parse_statement_tokens(&stmt_node.tokens)
                else {
                    continue;
                };
                if verb == sh(DC_HAS_A)
                    && (obj == sh(DC_CANONICAL_DECOMPOSITION)
                        || obj == sh(DC_DECOMPOSITION)
                        || obj == sh(DC_SEMANTIC_DECOMPOSITION))
                    && !self.has_any_context_qualifier(stmt_id)
                    && let Some(has_vals) =
                        self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, val_tok) in has_vals {
                        if let DcShorthand::Long(target_id) = val_tok {
                            let is_stagel_target =
                                self.get_node(target_id).is_some_and(|n| {
                                    self.tokens_are_stagel_item_or_module(
                                        &n.tokens,
                                    )
                                });
                            if is_stagel_target
                                && (self.retracted_by(stmt_id).is_some()
                                    || self.retracted_by(has_val_id).is_some()
                                    || self.retracted_by(target_id).is_some()
                                    || self.inactive_ids.contains(&stmt_id)
                                    || self.inactive_ids.contains(&has_val_id)
                                    || self.inactive_ids.contains(&target_id))
                            {
                                bail!(
                                    "Graph StageL item {subj} (or target node l{target_id}) was retracted in the active System graph snapshot"
                                );
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Returns `true` when `tok`'s character class (`GeneralCategory` in the graph)
    /// is a non-Unicode Collective Toolbox document control character (`"!C*"`, such
    /// as `"!Cx"`), distinguishing computable document/routine/WASM controls from
    /// static Unicode characters and ASCII/Unicode `Cc`/`Cn` controls.
    #[must_use]
    pub fn token_has_non_unicode_control_class(&self, tok: DcShorthand) -> bool {
        match tok {
            DcShorthand::Unicode(cp) => {
                ctb_formats_unicode::general_category_code(cp).starts_with("!C")
            }
            DcShorthand::Local(_) => false,
            DcShorthand::Short(_)
            | DcShorthand::Format(_)
            | DcShorthand::Long(_) => {
                let objs = self.get_direct_objects(sh(DC_IS_INSTANCE_OF), tok);
                for &obj in objs {
                    if let DcShorthand::Long(seed_id) = obj
                        && let Some(SeedEntityKey::GeneralCategory(code)) =
                            self.get_seed_entity(seed_id)
                    {
                        return code.starts_with("!C");
                    }
                }
                matches!(tok, DcShorthand::Format(_) | DcShorthand::Long(_))
            }
        }
    }

    /// Resolves `subj` to its active uncontextualized decomposition tokens
    /// `(value_node_id, expanded_dc_chars)` iff `subj` is a standalone computable
    /// Dc document / template character:
    /// 1. `subj` is live and has no `Dc 594 "Syntax rule"` operand pattern,
    /// 2. `subj` owns an active uncontextualized `Long` decomposition value node
    ///    (`Dc 611`, `Dc 571`, or `Dc 614`) with non-empty data content,
    /// 3. 1-layer-deep expansion contains at least one `"!C"` document control character, and
    /// 4. the decomposition is neither a `.WASM` definition/helper nor a StageL/StageR item/module.
    ///
    /// # Errors
    /// Returns an error if `subj` or any decomposition token fails global-ID validation.
    pub fn resolve_computable_dc_document_decomposition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(u128, Vec<DcChar>)>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                return Ok(None);
            }
            if !self.is_node_active(subj_id) {
                return Ok(None);
            }
        }
        if self.get_syntax_rule_tokens(subj).is_some() {
            return Ok(None);
        }
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node_id > pin_id
                {
                    continue;
                }
                let Some(node) = self.get_active_node(node_id) else {
                    continue;
                };
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node.id > pin_id
                {
                    continue;
                }
                if node.tokens.is_empty()
                    || self.tokens_are_wasm_helper_or_definition(&node.tokens)
                    || self.tokens_are_stagel_item_or_module(&node.tokens)
                {
                    continue;
                }
                let expanded = self.expand_interned_string_nodes(&node.tokens);
                if !expanded
                    .iter()
                    .any(|&t| self.token_has_non_unicode_control_class(t))
                {
                    continue;
                }
                let mut dc_chars = Vec::with_capacity(expanded.len());
                for tok in expanded {
                    let gid = tok.to_global_id().with_context(|| {
                        format!(
                            "Invalid DcShorthand token {tok} inside computable Dc document l{}",
                            node.id
                        )
                    })?;
                    dc_chars.push(DcChar::from_u128(gid));
                }
                return Ok(Some((node.id, dc_chars)));
            }
        }
        Ok(None)
    }

    /// Discovers all live StageL 3 and StageR 3 items/modules in this snapshot using
    /// the universal 2-pass character-class + 1-layer decomposition scan
    /// (`(subject, subject_gid, value_node_id, expanded_dc_chars)`), sorted by
    /// ascending `subject_gid`.
    ///
    /// # Errors
    /// Returns an error if any live StageL/StageR item fails shorthand resolution.
    pub fn discover_all_computable_stagel_items(
        &self,
    ) -> Result<Vec<(DcShorthand, u128, u128, Vec<DcChar>)>> {
        let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        for (&(subj, prop, val_tok), &(has_a_id, has_val_id)) in
            &self.active_multi_props
        {
            if prop != sh(DC_CANONICAL_DECOMPOSITION)
                && prop != sh(DC_DECOMPOSITION)
                && prop != sh(DC_SEMANTIC_DECOMPOSITION)
            {
                continue;
            }
            if !matches!(val_tok, DcShorthand::Long(_)) {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id || has_val_id > pin_id)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj {
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && nid > pin_id
                {
                    continue;
                }
                if !self.is_node_active(nid) {
                    continue;
                }
            }
            decomp_subjects.insert(subj);
        }

        let mut items = Vec::new();
        for subj in decomp_subjects {
            let Some((val_node_id, dc_chars)) =
                self.resolve_stagel_decomposition_tokens(subj)?
            else {
                continue;
            };
            let has_doc_control = dc_chars.iter().any(|&ch| {
                self.token_has_non_unicode_control_class(
                    DcShorthand::from_global_id(ch.to_u128()),
                )
            });
            if !has_doc_control {
                continue;
            }
            items.push((subj, subj.to_global_id()?, val_node_id, dc_chars));
        }
        items.sort_by_key(|&(_, gid, _, _)| gid);
        Ok(items)
    }

    /// Resolves all active `pub` StageL symbols exported in `ns_segments` (`f229` `"File path"`
    /// context on `Dc 574 "Programmatic identifier"`), returning a deterministic map of
    /// `export_name -> Vec<subject_dc_shorthand>` (supporting fixed-arity parameter-type
    /// routine overloads and typed constant overloads within the same namespace).
    pub fn resolve_stagel_namespace_exports(
        &self,
        ns_segments: &[String],
    ) -> Result<BTreeMap<String, Vec<DcShorthand>>> {
        let expected_fp_chars =
            crate::stagel3::dc_tokens::encode_filepath_dc_tokens(ns_segments)?;
        let expected_fp_shorthands: Vec<DcShorthand> = expected_fp_chars
            .iter()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let mut exports: BTreeMap<String, Vec<DcShorthand>> = BTreeMap::new();

        for (&(subj, prop), &(has_a_id, _, val_tok)) in
            &self.active_single_props
        {
            if prop != sh_prog_ident {
                continue;
            }
            let ctx_objs =
                self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id));
            let matches_ns = ctx_objs.iter().any(|&ctx_obj| {
                let DcShorthand::Long(ctx_id) = ctx_obj else {
                    return false;
                };
                self.get_active_node(ctx_id).is_some_and(|ctx_node| {
                    let expanded =
                        self.expand_interned_string_nodes(&ctx_node.tokens);
                    if expanded == expected_fp_shorthands {
                        return true;
                    }
                    if expanded.first().copied()
                        == Some(sh(crate::dc::DC_BEGIN_FORMAT_REPRESENTATION))
                    {
                        let mut dc_chars = Vec::with_capacity(expanded.len());
                        for tok in expanded {
                            let Ok(gid) = tok.to_global_id() else {
                                return false;
                            };
                            dc_chars.push(DcChar::from_u128(gid));
                        }
                        return crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                            &dc_chars,
                        )
                        .is_ok_and(|segs| segs == ns_segments);
                    }
                    false
                })
            });
            if !matches_ns {
                continue;
            }
            if let DcShorthand::Long(subj_id) = subj {
                if let Some(block_desc) =
                    ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                        subj_id,
                    )
                {
                    bail!(
                        "StageL export subject {subj} in namespace '{}' references unsupported graph block ({block_desc})",
                        ns_segments.join("/")
                    );
                }
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && subj_id > pin_id
                {
                    bail!(
                        "StageL export subject {subj} in namespace '{}' exceeds pinned System graph snapshot l{pin_id}",
                        ns_segments.join("/")
                    );
                }
            }
            let DcShorthand::Long(str_id) = val_tok else {
                continue;
            };
            let Some(ident_name) = self.string_by_node_id.get(&str_id) else {
                continue;
            };
            let list = exports.entry(ident_name.clone()).or_default();
            if !list.contains(&subj) {
                list.push(subj);
            }
        }

        for list in exports.values_mut() {
            list.sort();
        }

        Ok(exports)
    }

    /// Resolves the declared PSR-4 StageL/StageR namespace segments (`f229` `"File path"`
    /// context on `Dc 574 "Programmatic identifier"`) for an exported StageL/StageR entity
    /// `subj`, returning `Ok(None)` when `subj` has no `FilePath`-contextualized programmatic
    /// identifier in the active snapshot.
    pub fn resolve_stagel_entity_namespace(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<Vec<String>>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(block_desc) =
                ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                    subj_id,
                )
            {
                bail!(
                    "Graph StageL entity {subj} references unsupported graph block ({block_desc})"
                );
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                bail!(
                    "Graph StageL entity {subj} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
        }
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let Some(&(has_a_id, _, _)) =
            self.active_single_props.get(&(subj, sh_prog_ident))
        else {
            return Ok(None);
        };
        let ctx_objs =
            self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id));
        for &ctx_obj in ctx_objs {
            let DcShorthand::Long(ctx_id) = ctx_obj else {
                continue;
            };
            let Some(ctx_node) = self.get_active_node(ctx_id) else {
                continue;
            };
            let expanded = self.expand_interned_string_nodes(&ctx_node.tokens);
            let mut dc_chars = Vec::with_capacity(expanded.len());
            let mut all_valid = true;
            for tok in expanded {
                if let Ok(gid) = tok.to_global_id() {
                    dc_chars.push(DcChar::from_u128(gid));
                } else {
                    all_valid = false;
                    break;
                }
            }
            if all_valid
                && let Ok(segs) =
                    crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                        &dc_chars,
                    )
            {
                return Ok(Some(segs));
            }
        }
        Ok(None)
    }

    /// Resolves decoupled non-executable metadata (`is_pub`, `Dc 574` name, home namespace
    /// via `Dc 646` or `Dc 598`, `Dc 573` description, and `Dc 1942` test suite tokens)
    /// attached to a StageL/StageR routine entity or direct `Dc 2240..2241` value node `subj`.
    pub fn resolve_stagel_routine_metadata(
        &self,
        subj: DcShorthand,
    ) -> Result<StagelRoutineGraphMeta> {
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_desc = sh(DC_DESCRIPTION);
        let sh_assoc = sh(DC_IS_ASSOCIATED_WITH);
        let sh_suite = sh(DC_ROUTINE_TEST_SUITE);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);

        let exported_ns = self.resolve_stagel_entity_namespace(subj)?;
        let is_direct_value_node = match subj {
            DcShorthand::Long(id) => !self.entity_class_by_id.contains_key(&id),
            _ => false,
        };
        let is_pub =
            matches!(subj, DcShorthand::Short(_) | DcShorthand::Format(_))
                || exported_ns.is_some()
                || is_direct_value_node;

        let name = self
            .active_single_props
            .get(&(subj, sh_prog_ident))
            .and_then(|&(_, _, val_tok)| match val_tok {
                DcShorthand::Long(str_id) => {
                    self.string_by_node_id.get(&str_id).cloned()
                }
                _ => None,
            });

        let home_namespace = if let Some(ns) = exported_ns {
            Some(ns)
        } else {
            let mut found_ns = None;
            for &assoc_obj in self.get_direct_objects(sh_assoc, subj) {
                let DcShorthand::Long(ctx_id) = assoc_obj else {
                    continue;
                };
                let Some(ctx_node) = self.get_active_node(ctx_id) else {
                    continue;
                };
                let expanded =
                    self.expand_interned_string_nodes(&ctx_node.tokens);
                let mut dc_chars = Vec::with_capacity(expanded.len());
                let mut all_valid = true;
                for tok in expanded {
                    if let Ok(gid) = tok.to_global_id() {
                        dc_chars.push(DcChar::from_u128(gid));
                    } else {
                        all_valid = false;
                        break;
                    }
                }
                if all_valid
                    && let Ok(segs) =
                        crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                            &dc_chars,
                        )
                {
                    found_ns = Some(segs);
                    break;
                }
            }
            found_ns
        };

        let description = if matches!(subj, DcShorthand::Long(_)) {
            self.active_single_props.get(&(subj, sh_desc)).and_then(
                |&(_, _, val_tok)| match val_tok {
                    DcShorthand::Long(str_id) => {
                        self.string_by_node_id.get(&str_id).cloned()
                    }
                    _ => None,
                },
            )
        } else {
            None
        };

        let mut test_suite_tokens = None;
        for entry in self.get_multi_properties(subj, sh_suite) {
            if !self
                .get_direct_objects(
                    sh_in_ctx,
                    DcShorthand::Long(entry.has_a_id),
                )
                .is_empty()
            {
                continue;
            }
            if let DcShorthand::Long(node_id) = entry.value {
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node_id > pin_id
                {
                    continue;
                }
                if let Some(node) = self.get_active_node(node_id) {
                    let expanded =
                        self.expand_interned_string_nodes(&node.tokens);
                    let mut dc_chars = Vec::with_capacity(expanded.len());
                    for tok in expanded {
                        let gid = tok.to_global_id().with_context(|| {
                            format!(
                                "Invalid DcShorthand token {tok} inside routine test suite l{}",
                                node.id
                            )
                        })?;
                        dc_chars.push(DcChar::from_u128(gid));
                    }
                    test_suite_tokens = Some(dc_chars);
                    break;
                }
            }
        }

        Ok(StagelRoutineGraphMeta {
            is_pub,
            name,
            home_namespace,
            description,
            test_suite_tokens,
        })
    }

    /// Returns `true` if `source` is a trusted Collective Toolbox seed graph provenance source:
    /// `Dc 636 "Collective Toolbox Dc CSV seed database"` or `Dc 637 "Manual entry"`.
    #[must_use]
    pub fn is_trusted_seed_graph_data_source(source: DcShorthand) -> bool {
        source == sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE)
            || source == sh(DC_MANUAL_ENTRY)
    }

    /// Returns `true` if `node_id` originated from the host-authenticated bundled asset
    /// (`ctoolbox.rsrc` / `system_graph_history.rsrc`).
    #[must_use]
    pub fn is_bundled_origin_node(&self, node_id: u128) -> bool {
        self.bundled_origin_node_ids.contains(&node_id)
    }

    /// Returns `true` when this index is an unmodified prefix or `HEAD` snapshot of the
    /// bundled System graph (either loaded via `load_from_asset_bundle` or reconstructed
    /// via `from_bundled_nodes_at_most_recent` from the bundled ledger).
    #[must_use]
    pub fn is_pure_bundled_system_snapshot(&self) -> bool {
        if self.from_asset_bundle {
            return true;
        }
        *self.pure_bundled_snapshot.get_or_init(|| {
            if self.nodes.is_empty()
                || self.bundled_origin_node_ids.len() != self.nodes.len()
            {
                return false;
            }
            let Some(last) = self.nodes.last() else {
                return false;
            };
            let matches_hist = Self::shared_with_history().is_ok_and(|hist| {
                hist.get_node(last.id)
                    .is_some_and(|hn| hn.tokens == last.tokens)
            });
            if !matches_hist {
                return false;
            }
            Self::shared().is_ok_and(|shared| {
                shared
                    .system_block_most_recent_node_id()
                    .is_some_and(|head_wm| last.id <= head_wm)
            })
        })
    }

    /// Verifies that `node_id` resides in the System block (`8_589_934_592..=17_179_869_183`),
    /// originated from the host-authenticated bundled asset (`ctoolbox.rsrc` /
    /// `system_graph_history.rsrc`), and carries verified `Dc 635`
    /// (`"Collective Toolbox seed graph data source"`) provenance (`Dc 636` or `Dc 637`)
    /// asserted by bundled System-block provenance statements.
    ///
    /// # Errors
    /// Returns an error if `node_id` is outside the System block, missing from the index,
    /// from an extra/unbundled resource, missing `Dc 635` provenance, or associated with an
    /// untrusted or unbundled `Dc 635` provenance statement.
    pub fn verify_authenticated_bundled_system_provenance(
        &self,
        node_id: u128,
    ) -> Result<()> {
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&node_id),
            "Node l{node_id} is outside the System block ({SYSTEM_REGION_START}..={SYSTEM_REGION_END}) and cannot supply bootstrap or supervisor authority"
        );
        ensure!(
            self.node_index_by_id.contains_key(&node_id),
            "System node l{node_id} is not present in the loaded seed graph"
        );
        ensure!(
            self.bundled_origin_node_ids.contains(&node_id),
            "Node l{node_id} did not originate from the authenticated bundled System asset (ctoolbox.rsrc); extra or unbundled resources cannot supply bootstrap authority"
        );

        if self.provenance_stmt_ids.contains(&node_id) {
            if let Some(assertions) =
                self.node_provenance_assertions.get(&node_id)
            {
                for &(has_a_id, has_val_id, source_tok) in assertions {
                    ensure!(
                        (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                            .contains(&has_a_id)
                            && (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                                .contains(&has_val_id),
                        "Provenance statement for l{node_id} (l{has_a_id} / l{has_val_id}) is outside the System block"
                    );
                    ensure!(
                        self.bundled_origin_node_ids.contains(&has_a_id)
                            && self
                                .bundled_origin_node_ids
                                .contains(&has_val_id),
                        "Provenance statement for l{node_id} (l{has_a_id} / l{has_val_id}) did not originate from the authenticated bundled asset"
                    );
                    ensure!(
                        Self::is_trusted_seed_graph_data_source(source_tok),
                        "Provenance statement for l{node_id} declares untrusted data source {source_tok} (expected Dc 636 or Dc 637)"
                    );
                }
            }
            return Ok(());
        }

        let Some(assertions) = self.node_provenance_assertions.get(&node_id)
        else {
            bail!(
                "System node l{node_id} has no active Dc 635 (Collective Toolbox seed graph data source) provenance assertion"
            );
        };
        ensure!(
            !assertions.is_empty(),
            "System node l{node_id} has no active Dc 635 (Collective Toolbox seed graph data source) provenance assertion"
        );
        for &(has_a_id, has_val_id, source_tok) in assertions {
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&has_a_id)
                    && (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&has_val_id),
                "Provenance statement for System node l{node_id} (l{has_a_id} / l{has_val_id}) is outside the System block"
            );
            ensure!(
                self.bundled_origin_node_ids.contains(&has_a_id)
                    && self.bundled_origin_node_ids.contains(&has_val_id),
                "Provenance statement for System node l{node_id} (l{has_a_id} / l{has_val_id}) did not originate from the authenticated bundled asset"
            );
            ensure!(
                Self::is_trusted_seed_graph_data_source(source_tok),
                "System node l{node_id} has untrusted Dc 635 data source {source_tok} (expected Dc 636 or Dc 637)"
            );
        }
        Ok(())
    }

    /// Verifies that `node_id` and every `Dc 591 "Supersedes"` / `Dc 592 "Retracts"` statement
    /// along its revision chain satisfy [`Self::verify_authenticated_bundled_system_provenance`].
    pub fn verify_node_supersession_and_retraction_chain(
        &self,
        node_id: u128,
    ) -> Result<()> {
        let mut current = node_id;
        let mut visited = HashSet::new();
        loop {
            if !visited.insert(current) {
                bail!(
                    "Detected supersession cycle while verifying provenance chain starting at l{node_id}"
                );
            }
            self.verify_authenticated_bundled_system_provenance(current)?;
            if let Some(&retract_stmt_id) = self.retracted_by.get(&current) {
                self.verify_authenticated_bundled_system_provenance(
                    retract_stmt_id,
                )
                .with_context(|| {
                    format!(
                        "Untrusted or unbundled Dc 592 retraction statement l{retract_stmt_id} targeting l{current}"
                    )
                })?;
            }
            if let Some(&sup_stmt_id) =
                self.superseding_stmt_by_old_id.get(&current)
            {
                self.verify_authenticated_bundled_system_provenance(
                    sup_stmt_id,
                )
                .with_context(|| {
                    format!(
                        "Untrusted or unbundled Dc 591 supersession statement l{sup_stmt_id} targeting l{current}"
                    )
                })?;
            }
            if let Some(&next_id) = self.superseded_by.get(&current) {
                current = next_id;
            } else {
                break;
            }
        }
        Ok(())
    }

    /// Verifies that every statement (active or historical) touching `subj`, together with all
    /// `Dc 610 "Has value"` value statements and `Dc 591 "Supersedes"` / `Dc 592 "Retracts"`
    /// statements on those chains, satisfies [`Self::verify_authenticated_bundled_system_provenance`].
    pub fn verify_subject_provenance_and_history(
        &self,
        subj: DcShorthand,
    ) -> Result<()> {
        if let Some(stmt_ids) = self.subject_all_stmt_ids.get(&subj) {
            for &stmt_id in stmt_ids {
                self.verify_node_supersession_and_retraction_chain(stmt_id)
                    .with_context(|| {
                        format!(
                            "Statement l{stmt_id} on subject {subj} failed bundled System provenance verification"
                        )
                    })?;
                if let Some(has_vals) =
                    self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, _) in has_vals {
                        self.verify_node_supersession_and_retraction_chain(
                            has_val_id,
                        )
                        .with_context(|| {
                            format!(
                                "Value statement l{has_val_id} on statement l{stmt_id} (subject {subj}) failed bundled System provenance verification"
                            )
                        })?;
                    }
                }
            }
        }
        let sh_this_element = sh(DC_THIS_ELEMENT);
        let sh_enclosing_doc = sh(DC_ENCLOSING_DOCUMENT);
        for &(stmt_id, inner_subj, ref spans) in &self.all_for_each_stmt_spans {
            let touches_subj = if inner_subj == sh_this_element {
                spans.iter().any(|sp| sp.contains(subj))
            } else if inner_subj == sh_enclosing_doc {
                subj == DcShorthand::Long(stmt_id)
            } else {
                inner_subj == subj
            };
            if touches_subj {
                self.verify_node_supersession_and_retraction_chain(stmt_id)
                    .with_context(|| {
                        format!(
                            "ForEach statement l{stmt_id} on subject {subj} failed bundled System provenance verification"
                        )
                    })?;
                if let Some(has_vals) =
                    self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, _) in has_vals {
                        self.verify_node_supersession_and_retraction_chain(
                            has_val_id,
                        )
                        .with_context(|| {
                            format!(
                                "Value statement l{has_val_id} on ForEach statement l{stmt_id} (subject {subj}) failed bundled System provenance verification"
                            )
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    fn resolve_active_wasm_definition_entry(
        &self,
        subj: DcShorthand,
    ) -> Option<(u128, u128, u128, Vec<DcShorthand>)> {
        let mut visited = HashSet::new();
        self.resolve_active_wasm_definition_entry_inner(subj, &mut visited)
    }

    fn resolve_active_wasm_definition_entry_inner(
        &self,
        subj: DcShorthand,
        visited: &mut HashSet<DcShorthand>,
    ) -> Option<(u128, u128, u128, Vec<DcShorthand>)> {
        if !visited.insert(subj) {
            return None;
        }
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
            DC_APPROXIMATE_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if let DcShorthand::Long(def_id) = entry.value
                    && let Some(resolved_def_id) =
                        self.resolve_latest_node_id(def_id)
                    && let Some(node) = self.get_node(resolved_def_id)
                    && self.tokens_are_wasm_helper_or_definition(&node.tokens)
                {
                    return Some((
                        entry.has_a_id,
                        entry.has_val_id,
                        resolved_def_id,
                        node.tokens.clone(),
                    ));
                }
            }
        }

        if let Some(rule_entry) =
            self.get_single_property_entry(subj, sh(DC_SYNTAX_RULE))
            && let DcShorthand::Long(rule_node_id) = rule_entry.value
            && let Some(resolved_rule_node_id) =
                self.resolve_latest_node_id(rule_node_id)
            && let Some(rule_node) = self.get_node(resolved_rule_node_id)
        {
            let rule_tokens = rule_node.tokens.as_slice();
            let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
            let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
            let sh_repl = sh(DC_PATTERN_REPLACEMENT);
            if rule_tokens.last() == Some(&sh_close) {
                let mut depth = 0usize;
                let mut open_idx = None;
                for (idx, &tok) in rule_tokens.iter().enumerate().rev() {
                    if tok == sh_close {
                        depth = depth.saturating_add(1);
                    } else if tok == sh_open {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            open_idx = Some(idx);
                            break;
                        }
                    }
                }
                if let Some(start) = open_idx
                    && let Some(group_slice) = rule_tokens.get(start..)
                    && group_slice.get(1) == Some(&sh_repl)
                    && let Some(inner) =
                        group_slice.get(2..group_slice.len().saturating_sub(1))
                    && self.tokens_are_wasm_helper_or_definition(inner)
                {
                    if inner.len() == 1
                        && let Some(&DcShorthand::Long(target_id)) =
                            inner.first()
                        && let Some(resolved_target_id) =
                            self.resolve_latest_node_id(target_id)
                        && let Some(node) = self.get_node(resolved_target_id)
                    {
                        return Some((
                            rule_entry.has_a_id,
                            rule_entry.has_val_id,
                            resolved_target_id,
                            node.tokens.clone(),
                        ));
                    }
                    return Some((
                        rule_entry.has_a_id,
                        rule_entry.has_val_id,
                        resolved_rule_node_id,
                        inner.to_vec(),
                    ));
                }
            }
        }

        for &base_tok in self.get_direct_objects(sh(DC_IS_BASED_ON), subj) {
            if matches!(
                base_tok,
                DcShorthand::Short(_) | DcShorthand::Format(_)
            ) && let Some(entry) = self
                .resolve_active_wasm_definition_entry_inner(base_tok, visited)
            {
                return Some(entry);
            }
        }
        None
    }

    /// Resolves an unpinned 1-Short-Dc bootstrap entry document (`bootstrap_tokens`) to its
    /// latest trusted System-block definition from the application-bundled trusted base (`ctoolbox.rsrc`).
    ///
    /// # Errors
    /// Returns an error if `bootstrap_tokens` is empty, begins with a `Dc 641` pin, contains
    /// multiple tokens or a non-Short Dc, or if any statement, supersession/retraction chain,
    /// or transitive dependency fails authenticated bundled System provenance verification.
    pub fn resolve_trusted_system_supervisor_bootstrap_tokens(
        &self,
        bootstrap_tokens: &[DcShorthand],
    ) -> Result<TrustedSystemSupervisorResolution> {
        let Some(&first) = bootstrap_tokens.first() else {
            bail!(
                "System supervisor bootstrap entry document cannot be empty (expected 1 unpinned Short Dc)"
            );
        };
        if first == sh(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID) {
            bail!(
                "System supervisor bootstrap entry document must be unpinned; Dc 641 (Global graph system block most recent node ID at time of document creation) pin is not permitted"
            );
        }
        ensure!(
            bootstrap_tokens.len() == 1,
            "System supervisor bootstrap entry document must consist of exactly 1 unpinned Short Dc, found {} tokens",
            bootstrap_tokens.len()
        );
        let DcShorthand::Short(short_id) = first else {
            bail!(
                "System supervisor bootstrap entry document must be a Short Dc, found {first}"
            );
        };
        self.resolve_trusted_system_supervisor_dc(DcChar::from_short(short_id))
    }

    /// Resolves the unpinned Short Dc `entry_dc` to its latest active System-block supervisor
    /// definition, verifying authenticated bundled-origin statement provenance (`ctoolbox.rsrc` +
    /// trusted `Dc 635` = `Dc 636` or `Dc 637`) across the entry character's statements,
    /// supersession (`Dc 591`) and retraction (`Dc 592`) chains, and all transitive dependencies.
    pub fn resolve_trusted_system_supervisor_dc(
        &self,
        entry_dc: DcChar,
    ) -> Result<TrustedSystemSupervisorResolution> {
        ensure!(
            matches!(sh(entry_dc), DcShorthand::Short(_)),
            "System supervisor entry Dc must be a Short Dc, found {entry_dc}"
        );
        ensure!(
            entry_dc != DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            "Dc 641 (Global graph system block most recent node ID at time of document creation) cannot be used as the System supervisor entry Dc"
        );
        let system_head_node_id =
            self.system_block_most_recent_node_id().context(
                "System seed graph has no allocated System-block HEAD node ID",
            )?;
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                .contains(&system_head_node_id),
            "System seed graph HEAD l{system_head_node_id} is outside the System block"
        );

        let subj = sh(entry_dc);
        let mut base_cur = subj;
        let mut base_visited = HashSet::new();
        while base_visited.insert(base_cur) {
            self.verify_subject_provenance_and_history(base_cur)?;
            if let Some(&next_base) = self
                .get_direct_objects(sh(DC_IS_BASED_ON), base_cur)
                .first()
            {
                base_cur = next_base;
            } else {
                break;
            }
        }

        let (
            statement_node_id,
            value_statement_node_id,
            supervisor_revision_node_id,
            definition_tokens,
        ) = self
            .resolve_active_wasm_definition_entry(subj)
            .with_context(|| {
                format!(
                    "No active System-block WASM supervisor definition found for {entry_dc}"
                )
            })?;

        self.verify_node_supersession_and_retraction_chain(statement_node_id)?;
        self.verify_node_supersession_and_retraction_chain(
            value_statement_node_id,
        )?;
        self.verify_node_supersession_and_retraction_chain(
            supervisor_revision_node_id,
        )?;

        // Traverse and verify all transitive dependencies reachable from the supervisor definition.
        let mut dependency_set = std::collections::BTreeSet::new();
        let mut queue = std::collections::VecDeque::new();
        let mut visited_subjects = HashSet::new();
        visited_subjects.insert(subj);
        queue.push_back(supervisor_revision_node_id);

        while let Some(node_id) = queue.pop_front() {
            if !dependency_set.insert(node_id) {
                continue;
            }
            self.verify_node_supersession_and_retraction_chain(node_id)
                .with_context(|| {
                    format!(
                        "Transitive supervisor dependency node l{node_id} failed bundled System provenance verification"
                    )
                })?;
            let resolved_id = self
                .resolve_latest_node_id(node_id)
                .with_context(|| {
                    format!(
                        "Transitive supervisor dependency node l{node_id} is retracted or unresolvable"
                    )
                })?;
            if resolved_id != node_id && dependency_set.insert(resolved_id) {
                self.verify_node_supersession_and_retraction_chain(
                    resolved_id,
                )?;
            }
            let node = self.get_node(resolved_id).with_context(|| {
                format!(
                    "Transitive supervisor dependency node l{resolved_id} is missing from seed graph"
                )
            })?;
            for &tok in &node.tokens {
                if let DcShorthand::Long(dep_id) = tok {
                    ensure!(
                        (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                            .contains(&dep_id),
                        "Supervisor definition node l{resolved_id} references non-System node l{dep_id}"
                    );
                    if !dependency_set.contains(&dep_id) {
                        queue.push_back(dep_id);
                    }
                }
                if visited_subjects.insert(tok)
                    && let Some((dep_stmt_id, dep_val_id, dep_def_id, _)) =
                        self.resolve_active_wasm_definition_entry(tok)
                {
                    self.verify_subject_provenance_and_history(tok)?;
                    self.verify_node_supersession_and_retraction_chain(
                        dep_stmt_id,
                    )?;
                    self.verify_node_supersession_and_retraction_chain(
                        dep_val_id,
                    )?;
                    if !dependency_set.contains(&dep_def_id) {
                        queue.push_back(dep_def_id);
                    }
                }
            }
        }

        Ok(TrustedSystemSupervisorResolution {
            entry_dc,
            statement_node_id,
            value_statement_node_id,
            supervisor_revision_node_id,
            system_head_node_id,
            dependency_snapshot_node_ids: dependency_set.into_iter().collect(),
            definition_tokens,
        })
    }

    fn resolve_active_decomposition_defining_node_id(
        &self,
        subj: DcShorthand,
    ) -> u128 {
        let mut max_id = 0u128;
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
            DC_APPROXIMATE_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if let DcShorthand::Long(val_id) = entry.value {
                    max_id = max_id.max(val_id);
                } else {
                    max_id = max_id.max(entry.has_val_id);
                }
            }
        }
        if max_id == 0
            && let Some((has_a_id, has_val_id, val_tok)) = self
                .active_single_props
                .get(&(subj, sh(DC_SYNTAX_RULE)))
                .copied()
        {
            if let DcShorthand::Long(val_id) = val_tok {
                max_id = val_id.max(has_val_id).max(has_a_id);
            } else {
                max_id = has_val_id.max(has_a_id);
            }
        }
        if max_id == 0
            && let DcShorthand::Long(nid) = subj
        {
            max_id = nid;
        }
        if max_id == 0 {
            // Reason for fallback: Synthetic in-memory graphs with inline non-Long decompositions attribute to earliest graph node.
            max_id = self.nodes.first().map_or(SYSTEM_REGION_START, |n| n.id);
        }
        max_id
    }

    /// Auto-discovers all runnable graph Dcs and standalone `.WASM` value nodes active at
    /// this snapshot (`Dc 1936`, active `.WASM`/StageL/StageR `[Dc 302 src dst]` converters,
    /// standalone uncontextualized `.WASM` modules, standalone `pub dc/<shorthand>`
    /// StageL/StageR routines with `(l/u8 -> l/u8)` or `(dcs -> dcs)` signatures, and
    /// unowned standalone `Dc 1927..Dc 1928` value nodes), sorted deterministically by
    /// ascending `(global_id, defining_node_id)`.
    ///
    /// # Errors
    /// Returns an error if `strict` is `true` and any discovered target fails shorthand
    /// global-ID resolution or decomposition inspection.
    pub fn discover_system_wasm_substitute_targets(
        &self,
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        self.discover_wasm_substitute_targets_inner_filtered(true, &|_| true)
    }

    /// Discovers only Stage 0 `.WASM` substitute targets (`SupervisorKernel`,
    /// `StandaloneWasm`, `StandaloneWasmValueNode`, and `WasmConverter`) active at
    /// this snapshot without inspecting StageL/StageR routines or computable Dc documents.
    ///
    /// # Errors
    /// Returns an error if `strict` is `true` and any Stage 0 `.WASM` target fails
    /// shorthand global-ID resolution or decomposition inspection.
    pub fn discover_stage0_wasm_substitute_targets(
        &self,
        strict: bool,
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        Ok(self
            .discover_wasm_substitute_targets_inner_filtered(strict, &|_| false)?
            .into_iter()
            .filter(|t| {
                matches!(
                    t.kind,
                    SystemWasmSubstituteTargetKind::SupervisorKernel
                        | SystemWasmSubstituteTargetKind::StandaloneWasm
                        | SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { .. }
                        | SystemWasmSubstituteTargetKind::WasmConverter { .. }
                )
            })
            .collect())
    }

    /// Resolves the [`SystemWasmSubstituteTarget`] descriptor for a single `subject`
    /// without inspecting unrelated StageL/StageR graph routines.
    ///
    /// # Errors
    /// Returns an error if `subject` fails shorthand global-ID resolution or
    /// decomposition inspection.
    pub fn discover_system_wasm_substitute_target_for_subject(
        &self,
        subject: DcShorthand,
    ) -> Result<Option<SystemWasmSubstituteTarget>> {
        let target_gid = subject.to_global_id()?;
        let targets = self.discover_wasm_substitute_targets_inner_filtered(
            true,
            &|gid| gid == target_gid,
        )?;
        Ok(targets.into_iter().find(|t| t.subject == subject))
    }

    fn discover_wasm_substitute_targets_inner_filtered(
        &self,
        strict: bool,
        include_stagel_subject_gid: &(dyn Fn(u128) -> bool + Sync),
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        use crate::stagel3::stager_runner::{
            StandaloneGraphRoutineKind, inspect_standalone_graph_routine,
        };

        let mut targets: Vec<SystemWasmSubstituteTarget> = Vec::new();
        let mut seen_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        let mut owned_value_node_ids: HashSet<u128> = HashSet::new();
        for vals in self.has_val_stmt_ids_by_has_a.values() {
            for &(_, val_tok) in vals {
                if let DcShorthand::Long(vid) = val_tok {
                    owned_value_node_ids.insert(vid);
                }
            }
        }
        for (&(_, _, val_tok), _) in &self.active_multi_props {
            if let DcShorthand::Long(vid) = val_tok {
                owned_value_node_ids.insert(vid);
            }
        }
        for &(_, _, val_tok) in self.active_single_props.values() {
            if let DcShorthand::Long(vid) = val_tok {
                owned_value_node_ids.insert(vid);
            }
        }

        // 1. Active single-step converters (`list_all_active_converter_steps`).
        let converter_steps = match self.list_all_active_converter_steps() {
            Ok(steps) => steps,
            Err(err) if !strict => {
                warn_fmt!(
                    "Skipping converter discovery at historical snapshot {:?}: {err:#}",
                    self.system_block_most_recent_node_id
                );
                Vec::new()
            }
            Err(err) => return Err(err),
        };
        for step in converter_steps {
            if !seen_subjects.insert(step.subject) {
                continue;
            }
            let kind = match step.body {
                ActiveConverterBody::Wasm(_) => {
                    SystemWasmSubstituteTargetKind::WasmConverter {
                        src: step.src,
                        dst: step.dst,
                    }
                }
                ActiveConverterBody::StageL(tokens) => {
                    let stripped =
                        crate::stagel3::dc_tokens::strip_comment_frames(
                            &tokens,
                        );
                    let is_stager =
                        stripped.first().copied().is_some_and(|t| {
                            self.token_fills_canonical_or_equiv_role(
                                t.to_u128(),
                                crate::syntax::DcRole::BeginStagerModule,
                            )
                        });
                    if is_stager {
                        SystemWasmSubstituteTargetKind::StageRConverter {
                            src: step.src,
                            dst: step.dst,
                        }
                    } else {
                        SystemWasmSubstituteTargetKind::StageLConverter {
                            src: step.src,
                            dst: step.dst,
                        }
                    }
                }
            };
            let defining_node_id = self
                .resolve_active_decomposition_defining_node_id(step.subject);
            targets.push(SystemWasmSubstituteTarget {
                subject: step.subject,
                global_id: step.subject.to_global_id()?,
                defining_node_id,
                chunk_prefix: substitute_chunk_prefix_for_node_id(
                    defining_node_id,
                ),
                kind,
            });
        }

        // Collect all active subjects owning a canonical/decomposition/semantic decomposition.
        let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        for (&(subj, prop, _), &(has_a_id, has_val_id)) in
            &self.active_multi_props
        {
            if prop != sh(DC_CANONICAL_DECOMPOSITION)
                && prop != sh(DC_DECOMPOSITION)
                && prop != sh(DC_SEMANTIC_DECOMPOSITION)
            {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id || has_val_id > pin_id)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && let Some(pin_id) = self.system_block_most_recent_node_id
                && nid > pin_id
            {
                continue;
            }
            decomp_subjects.insert(subj);
        }

        let decomp_props = [
            sh(DC_CANONICAL_DECOMPOSITION),
            sh(DC_DECOMPOSITION),
            sh(DC_SEMANTIC_DECOMPOSITION),
        ];

        // 2. Standalone uncontextualized `.WASM` modules on subjects.
        let kernel_sh = sh(DC_DC_DOCUMENT_EXECUTION_KERNEL);
        for &subj in &decomp_subjects {
            if seen_subjects.contains(&subj) {
                continue;
            }
            let has_active_wasm_decomp = decomp_props.iter().any(|&p_sh| {
                self.get_multi_properties(subj, p_sh).into_iter().any(|entry| {
                    self.get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                        && matches!(entry.value, DcShorthand::Long(nid) if self.get_active_node(nid).is_some_and(|n| Self::tokens_start_wasm_definition(&n.tokens)))
                })
            });
            if !has_active_wasm_decomp {
                continue;
            }
            let resolved_helper = match self.resolve_wasm_helper_shorthand(subj)
            {
                Ok(v) => v,
                Err(err) if !strict => {
                    warn_fmt!(
                        "Skipping historical WASM subject {subj} at {:?}: {err:#}",
                        self.system_block_most_recent_node_id
                    );
                    continue;
                }
                Err(err) => return Err(err),
            };
            let Some((direct_node_id, tokens)) = resolved_helper else {
                continue;
            };
            if direct_node_id.is_none()
                || !Self::tokens_start_wasm_definition(tokens)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && let Some(pin_id) = self.system_block_most_recent_node_id
                && nid > pin_id
            {
                continue;
            }
            seen_subjects.insert(subj);
            let use_supervisor_kernel = subj == kernel_sh
                && self
                    .resolve_trusted_system_supervisor_bootstrap_tokens(&[subj])
                    .is_ok();
            let kind = if use_supervisor_kernel {
                SystemWasmSubstituteTargetKind::SupervisorKernel
            } else {
                SystemWasmSubstituteTargetKind::StandaloneWasm
            };
            // Reason for fallback: direct_node_id is checked Some above, with decomposition lookup as secondary fallback.
            let defining_node_id = direct_node_id.unwrap_or_else(|| {
                self.resolve_active_decomposition_defining_node_id(subj)
            });
            targets.push(SystemWasmSubstituteTarget {
                subject: subj,
                global_id: subj.to_global_id()?,
                defining_node_id,
                chunk_prefix: substitute_chunk_prefix_for_node_id(
                    defining_node_id,
                ),
                kind,
            });
        }

        // 3. Universal 2-pass character-class + 1-layer decomposition discovery across
        // all live StageL/StageR runnable `(l/u8 -> l/u8)` and `(dcs -> dcs)` routines
        // (`Short`, `Format`, and `Long` subjects uniformly — no hardcoded symbol lists!)
        // plus standalone computable Dc document characters/entities (`ComputableDcDocument`).
        for &subj in &decomp_subjects {
            if seen_subjects.contains(&subj) {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && !self.is_node_active(nid)
            {
                continue;
            }
            let subj_gid = subj.to_global_id()?;
            if !include_stagel_subject_gid(subj_gid) {
                continue;
            }
            let has_active_control_decomp = decomp_props.iter().any(|&p_sh| {
                self.get_multi_properties(subj, p_sh).into_iter().any(|entry| {
                    self.get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                        && matches!(entry.value, DcShorthand::Long(nid) if self.get_active_node(nid).is_some_and(|n| {
                            !n.tokens.is_empty()
                                && self.expand_interned_string_nodes(&n.tokens).iter().any(|&t| self.token_has_non_unicode_control_class(t))
                        }))
                })
            });
            if !has_active_control_decomp {
                continue;
            }
            let mut stagel_decomp_tokens: Option<&[DcShorthand]> = None;
            'find_sl_decomp: for &p_sh in &decomp_props {
                for entry in self.get_multi_properties(subj, p_sh) {
                    if self
                        .get_direct_objects(
                            sh(DC_IN_CONTEXT_OF),
                            DcShorthand::Long(entry.has_a_id),
                        )
                        .is_empty()
                        && let DcShorthand::Long(nid) = entry.value
                        && let Some(n) = self.get_active_node(nid)
                        && self.tokens_are_stagel_item_or_module(&n.tokens)
                    {
                        stagel_decomp_tokens = Some(&n.tokens);
                        break 'find_sl_decomp;
                    }
                }
            }
            if let Some(raw_sl_tokens) = stagel_decomp_tokens {
                // Fast O(1) structural pre-filter matching `bundler_entry.sr3`'s
                // `inspectStandaloneGraphRoutine` (`l/u8 -> l/u8` or `dcs -> dcs`)
                // so structs, enums, brands, constants, private helpers, and non-ABI
                // routines skip the `Dc 1939` host-bridge round-trip.
                let stripped_nc: Vec<DcShorthand> = {
                    let mut out = Vec::with_capacity(8);
                    let mut idx = 0usize;
                    while idx < raw_sl_tokens.len() && out.len() < 7 {
                        let Some(&t) = raw_sl_tokens.get(idx) else {
                            break;
                        };
                        if matches!(t, DcShorthand::Short(245 | 247)) {
                            idx = idx.saturating_add(1);
                            while let Some(&ct) = raw_sl_tokens.get(idx) {
                                idx = idx.saturating_add(1);
                                if ct == DcShorthand::Short(248) {
                                    break;
                                }
                            }
                            continue;
                        }
                        if matches!(t, DcShorthand::Short(246 | 249)) {
                            let mut depth = 1usize;
                            idx = idx.saturating_add(1);
                            while let Some(&ct) = raw_sl_tokens.get(idx) {
                                idx = idx.saturating_add(1);
                                if matches!(ct, DcShorthand::Short(246 | 249)) {
                                    depth = depth.saturating_add(1);
                                } else if ct == DcShorthand::Short(250) {
                                    depth = depth.saturating_sub(1);
                                    if depth == 0 {
                                        break;
                                    }
                                }
                            }
                            continue;
                        }
                        out.push(t);
                        idx = idx.saturating_add(1);
                    }
                    out
                };
                if matches!(
                    stripped_nc.first(),
                    Some(DcShorthand::Short(2199 | 2200 | 2217 | 2230 | 2231))
                ) {
                    continue;
                }
                if stripped_nc.first() == Some(&DcShorthand::Short(2203)) {
                    if stripped_nc.get(1) != Some(&DcShorthand::Short(517)) {
                        continue;
                    }
                    let ret_idx = if stripped_nc.get(2)
                        == Some(&DcShorthand::Short(2202))
                    {
                        4usize
                    } else {
                        3usize
                    };
                    let is_dcs_ret =
                        stripped_nc.get(ret_idx) == Some(&DcShorthand::Short(264));
                    let is_bytes_ret = stripped_nc
                        .get(ret_idx..ret_idx.saturating_add(2))
                        == Some(&[
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                        ]);
                    if !is_dcs_ret && !is_bytes_ret {
                        continue;
                    }
                }
                if stripped_nc.first() == Some(&DcShorthand::Short(2240)) {
                    let is_bytes_sig = stripped_nc.get(1..6)
                        == Some(&[
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                            DcShorthand::Short(2205),
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                        ]);
                    let is_dcs_sig = stripped_nc.get(1..4)
                        == Some(&[
                            DcShorthand::Short(264),
                            DcShorthand::Short(2205),
                            DcShorthand::Short(264),
                        ]);
                    if !is_bytes_sig && !is_dcs_sig {
                        continue;
                    }
                }
                let inspected =
                    match inspect_standalone_graph_routine(self, subj) {
                        Ok(v) => v,
                        Err(err) if !strict => {
                            warn_fmt!(
                                "Skipping historical StageL/StageR routine {subj} at {:?}: {err:#}",
                                self.system_block_most_recent_node_id
                            );
                            continue;
                        }
                        Err(err) => return Err(err),
                    };
                let Some(routine_kind) = inspected else {
                    continue;
                };
                let kind = match routine_kind {
                    StandaloneGraphRoutineKind::StageLBytes => {
                        SystemWasmSubstituteTargetKind::StageLRoutineBytes
                    }
                    StandaloneGraphRoutineKind::StageRBytes => {
                        SystemWasmSubstituteTargetKind::StageRRoutineBytes
                    }
                    StandaloneGraphRoutineKind::StageLDcs => {
                        SystemWasmSubstituteTargetKind::StageLRoutineDcs
                    }
                    StandaloneGraphRoutineKind::StageRDcs => {
                        SystemWasmSubstituteTargetKind::StageRRoutineDcs
                    }
                };
                seen_subjects.insert(subj);
                let defining_node_id =
                    self.resolve_active_decomposition_defining_node_id(subj);
                targets.push(SystemWasmSubstituteTarget {
                    subject: subj,
                    global_id: subj_gid,
                    defining_node_id,
                    chunk_prefix: substitute_chunk_prefix_for_node_id(
                        defining_node_id,
                    ),
                    kind,
                });
                continue;
            }

            if let Some((defining_node_id, _)) =
                self.resolve_computable_dc_document_decomposition_tokens(subj)?
            {
                seen_subjects.insert(subj);
                targets.push(SystemWasmSubstituteTarget {
                    subject: subj,
                    global_id: subj_gid,
                    defining_node_id,
                    chunk_prefix: substitute_chunk_prefix_for_node_id(
                        defining_node_id,
                    ),
                    kind: SystemWasmSubstituteTargetKind::ComputableDcDocument,
                });
            }
        }

        // 4. Unowned standalone active `Dc 1927..Dc 1928` `.WASM` value nodes (for arbitrary node slices).
        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id)
                || owned_value_node_ids.contains(&node.id)
            {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && node.id > pin_id
            {
                continue;
            }
            if node.tokens.first().copied() == Some(sh(DC_BEGIN_WASM_PROGRAM))
                && node.tokens.last().copied() == Some(sh(DC_END_WASM_PROGRAM))
            {
                let subj = DcShorthand::Long(node.id);
                if seen_subjects.insert(subj) {
                    targets.push(SystemWasmSubstituteTarget {
                        subject: subj,
                        global_id: subj.to_global_id()?,
                        defining_node_id: node.id,
                        chunk_prefix: substitute_chunk_prefix_for_node_id(
                            node.id,
                        ),
                        kind:
                            SystemWasmSubstituteTargetKind::StandaloneWasmValueNode {
                                node_id: node.id,
                            },
                    });
                }
            }
        }

        targets.sort_by(|a, b| {
            a.global_id
                .cmp(&b.global_id)
                .then_with(|| a.defining_node_id.cmp(&b.defining_node_id))
        });
        Ok(targets)
    }

    /// Computes the deterministic SHA-256 closure digest (`[u8; 32]`) of a
    /// [`SystemWasmSubstituteTarget`] across its active source and compiler dependencies
    /// in this [`SeedGraphIndex`] snapshot.
    ///
    /// # Errors
    /// Returns an error if `target`'s active decomposition or converter chain is missing.
    pub fn compute_substitute_target_revision_sha256(
        &self,
        target: &SystemWasmSubstituteTarget,
    ) -> Result<[u8; 32]> {
        self.compute_substitute_target_revision_sha256_inner(target, None)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Handles all WASM, StageL, and StageR substitute target kinds uniformly with optional dependency-footprint recording"
    )]
    fn compute_substitute_target_revision_sha256_inner(
        &self,
        target: &SystemWasmSubstituteTarget,
        mut watch_out: Option<(
            &mut HashSet<DcShorthand>,
            &mut HashSet<Vec<u32>>,
        )>,
    ) -> Result<[u8; 32]> {
        fn push_sh_bytes(buf: &mut Vec<u8>, tok: DcShorthand) -> Result<()> {
            buf.extend_from_slice(&tok.to_global_id()?.to_le_bytes());
            Ok(())
        }
        fn record_bundled_footprint(
            chars: &[DcChar],
            watch_dcs: &mut HashSet<DcShorthand>,
            watch_fp_sigs: &mut HashSet<Vec<u32>>,
        ) {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_BEGIN_USE_IMPORT, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            watch_dcs.insert(DcShorthand::Short(2580));
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                let sh_tok = DcShorthand::from_global_id(ch.to_u128());
                watch_dcs.insert(sh_tok);
                if sh_tok == DcShorthand::Short(2535) {
                    watch_dcs.insert(DcShorthand::Short(2536));
                } else if sh_tok == DcShorthand::Short(2536) {
                    watch_dcs.insert(DcShorthand::Short(2535));
                }
                if (ch == DC_NAMESPACE_DECL || ch == DC_BEGIN_USE_IMPORT)
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
        }
        fn push_dc_chars(
            buf: &mut Vec<u8>,
            chars: &[DcChar],
            watch: &mut Option<(
                &mut HashSet<DcShorthand>,
                &mut HashSet<Vec<u32>>,
            )>,
        ) {
            if let Some((wd, wfp)) = watch.as_mut() {
                record_bundled_footprint(chars, wd, wfp);
            }
            let stripped =
                crate::stagel3::dc_tokens::strip_comment_frames(chars);
            // Reason for fallback: slice length in memory never exceeds u64::MAX on 32/64-bit targets.
            let len_u64 = u64::try_from(stripped.len()).unwrap_or(u64::MAX);
            buf.extend_from_slice(&len_u64.to_le_bytes());
            for ch in stripped {
                buf.extend_from_slice(&ch.to_u128().to_le_bytes());
            }
        }
        fn push_expanded_wasm_tokens(
            sg: &SeedGraphIndex,
            buf: &mut Vec<u8>,
            tokens: &[DcShorthand],
            visited: &mut HashSet<DcShorthand>,
            watch: &mut Option<(
                &mut HashSet<DcShorthand>,
                &mut HashSet<Vec<u32>>,
            )>,
        ) -> Result<()> {
            if let Some((wd, _)) = watch.as_mut() {
                for &raw_tok in tokens {
                    wd.insert(raw_tok);
                }
            }
            let expanded = sg.expand_interned_string_nodes(tokens);
            // Reason for fallback: slice length in memory never exceeds u64::MAX on 32/64-bit targets.
            let len_u64 = u64::try_from(expanded.len()).unwrap_or(u64::MAX);
            buf.extend_from_slice(&len_u64.to_le_bytes());
            for tok in expanded {
                if let Some((wd, _)) = watch.as_mut() {
                    wd.insert(tok);
                }
                push_sh_bytes(buf, tok)?;
                if visited.insert(tok)
                    && let Some((_, _, _, helper_toks)) =
                        sg.resolve_active_wasm_definition_entry(tok)
                {
                    buf.push(0xE1);
                    push_expanded_wasm_tokens(
                        sg,
                        buf,
                        &helper_toks,
                        visited,
                        watch,
                    )?;
                }
            }
            Ok(())
        }

        if let Some((wd, _)) = watch_out.as_mut() {
            wd.insert(target.subject);
        }

        let mut buf: Vec<u8> = Vec::with_capacity(512);
        buf.extend_from_slice(&target.global_id.to_le_bytes());
        let target_dc = DcChar::from_u128(target.global_id);
        match &target.kind {
            SystemWasmSubstituteTargetKind::SupervisorKernel => {
                buf.push(1);
                let resolved = self
                    .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                        target.subject,
                    ])?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    &resolved.definition_tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StandaloneWasm => {
                buf.push(2);
                let (_, tokens) = self
                    .resolve_wasm_helper_shorthand(target.subject)?
                    .with_context(|| {
                        format!(
                            "Target {} missing active standalone WASM decomposition",
                            target.subject
                        )
                    })?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StandaloneWasmValueNode {
                node_id,
            } => {
                buf.push(3);
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(*node_id));
                }
                let node = self.get_active_node(*node_id).with_context(|| {
                    format!(
                        "Standalone WASM value node l{node_id} missing from snapshot"
                    )
                })?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    &node.tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::WasmConverter { src, dst } => {
                buf.push(4);
                push_sh_bytes(&mut buf, *src)?;
                push_sh_bytes(&mut buf, *dst)?;
                let step = self
                    .list_all_active_converter_steps()?
                    .into_iter()
                    .find(|s| s.subject == target.subject)
                    .with_context(|| {
                        format!(
                            "WASM converter {} missing from snapshot",
                            target.subject
                        )
                    })?;
                let ActiveConverterBody::Wasm(tokens) = step.body else {
                    bail!("Converter {} is not .WASM", target.subject);
                };
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
            | SystemWasmSubstituteTargetKind::StageLRoutineBytes => {
                buf.push(5);
                if !self.try_push_fast_stagel_closure_digest(
                    target.subject,
                    &[],
                    &mut buf,
                    &mut watch_out,
                )? {
                    let entry_tokens =
                        crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?;
                    let bundled =
                        crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                            &entry_tokens,
                            self,
                        )?;
                    push_dc_chars(&mut buf, &bundled, &mut watch_out);
                }
                let (conv_def_id, conv_toks) = self
                    .resolve_active_converter_routine(
                        sh(DC_BEGIN_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageL -> WASM converter routine in snapshot",
                    )?;
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(conv_def_id));
                }
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    conv_toks,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StageRConverter { .. }
            | SystemWasmSubstituteTargetKind::StageRRoutineBytes
            | SystemWasmSubstituteTargetKind::StageLRoutineDcs
            | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                const STAGER_STDLIB_NS: &[&str] = &[
                    "std/i128",
                    "std/u128",
                    "std/dc_val",
                    "std/bigint",
                    "std/rat",
                    "std/dcmst",
                    "std/dcs",
                ];
                let is_dcs_abi = matches!(
                    target.kind,
                    SystemWasmSubstituteTargetKind::StageLRoutineDcs
                        | SystemWasmSubstituteTargetKind::StageRRoutineDcs
                );
                buf.push(if is_dcs_abi { 6 } else { 7 });
                if !self.try_push_fast_stagel_closure_digest(
                    target.subject,
                    STAGER_STDLIB_NS,
                    &mut buf,
                    &mut watch_out,
                )? {
                    let entry_tokens = if is_dcs_abi {
                        crate::stagel3::seed_linker::build_stager_dcs_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?
                    } else {
                        crate::stagel3::seed_linker::build_stager_bytes_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?
                    };
                    let bundled =
                        crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                            &entry_tokens,
                            self,
                        )?;
                    push_dc_chars(&mut buf, &bundled, &mut watch_out);
                }
                let chain = self
                    .resolve_active_converter_chain(
                        sh(DC_BEGIN_STAGER_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageR -> WASM converter chain in snapshot",
                    )?;
                for step in &chain {
                    if let Some((wd, _)) = watch_out.as_mut() {
                        wd.insert(step.subject);
                    }
                    push_sh_bytes(&mut buf, step.subject)?;
                    match &step.body {
                        ActiveConverterBody::Wasm(toks) => {
                            let mut visited = HashSet::new();
                            push_expanded_wasm_tokens(
                                self,
                                &mut buf,
                                toks,
                                &mut visited,
                                &mut watch_out,
                            )?;
                        }
                        ActiveConverterBody::StageL(_) => {
                            if !self.try_push_fast_stagel_closure_digest(
                                step.subject,
                                &[],
                                &mut buf,
                                &mut watch_out,
                            )? {
                                let step_dc = DcChar::from_u128(
                                    step.subject.to_global_id()?,
                                );
                                let step_entry = crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                                    step_dc,
                                    self,
                                )?;
                                let full = crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                                    &step_entry,
                                    self,
                                )?;
                                push_dc_chars(
                                    &mut buf,
                                    &full,
                                    &mut watch_out,
                                );
                            }
                        }
                    }
                }
            }
            SystemWasmSubstituteTargetKind::ComputableDcDocument => {
                const STAGER_STDLIB_NS: &[&str] = &[
                    "std/i128",
                    "std/u128",
                    "std/dc_val",
                    "std/bigint",
                    "std/rat",
                    "std/dcmst",
                    "std/dcs",
                ];
                buf.push(8);
                let (def_node_id, doc_chars) = self
                    .resolve_computable_dc_document_decomposition_tokens(
                        target.subject,
                    )?
                    .with_context(|| {
                        format!(
                            "Computable Dc document {} missing active decomposition",
                            target.subject
                        )
                    })?;
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(def_node_id));
                }
                push_dc_chars(&mut buf, &doc_chars, &mut watch_out);
                let f1682_sh = DcShorthand::Format(1682);
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(f1682_sh);
                }
                push_sh_bytes(&mut buf, f1682_sh)?;
                let _ = self.try_push_fast_stagel_closure_digest(
                    f1682_sh,
                    STAGER_STDLIB_NS,
                    &mut buf,
                    &mut watch_out,
                )?;
                let chain = self
                    .resolve_active_converter_chain(
                        sh(DC_BEGIN_STAGER_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageR -> WASM converter chain in snapshot",
                    )?;
                for step in &chain {
                    if let Some((wd, _)) = watch_out.as_mut() {
                        wd.insert(step.subject);
                    }
                    push_sh_bytes(&mut buf, step.subject)?;
                }
            }
        }
        Ok(Sha256::digest(&buf).into())
    }

    fn compute_substitute_target_revision_hex(
        &self,
        target: &SystemWasmSubstituteTarget,
    ) -> Result<String> {
        let digest = self.compute_substitute_target_revision_sha256(target)?;
        let mut hex = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write as _;
            let _ = write!(hex, "{b:02x}");
        }
        Ok(hex)
    }

    fn try_push_fast_stagel_closure_digest(
        &self,
        root_subj: DcShorthand,
        extra_namespaces: &[&str],
        buf: &mut Vec<u8>,
        watch_out: &mut Option<(
            &mut HashSet<DcShorthand>,
            &mut HashSet<Vec<u32>>,
        )>,
    ) -> Result<bool> {
        struct StageLItemClosureEntry {
            global_id: u128,
            own_sha256: [u8; 32],
            raw_dcs: Vec<DcShorthand>,
            raw_fp_sigs: Vec<Vec<u32>>,
        }
        struct StageLSnapshotClosureCache {
            items: HashMap<DcShorthand, StageLItemClosureEntry>,
            ns_members: HashMap<Vec<u32>, Vec<DcShorthand>>,
        }

        fn extract_own_ns_sigs(chars: &[DcChar]) -> Vec<Vec<u32>> {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            let mut out = Vec::new();
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                if ch == DC_NAMESPACE_DECL
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            out.push(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            out.push(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
            out
        }

        fn record_item_footprint(
            chars: &[DcChar],
        ) -> (Vec<DcShorthand>, Vec<Vec<u32>>) {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_BEGIN_USE_IMPORT, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            let mut watch_dcs: HashSet<DcShorthand> = HashSet::new();
            let mut watch_fp_sigs: HashSet<Vec<u32>> = HashSet::new();
            watch_dcs.insert(DcShorthand::Short(2580));
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                let sh_tok = DcShorthand::from_global_id(ch.to_u128());
                watch_dcs.insert(sh_tok);
                if sh_tok == DcShorthand::Short(2535) {
                    watch_dcs.insert(DcShorthand::Short(2536));
                } else if sh_tok == DcShorthand::Short(2536) {
                    watch_dcs.insert(DcShorthand::Short(2535));
                }
                if (ch == DC_NAMESPACE_DECL || ch == DC_BEGIN_USE_IMPORT)
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
            (
                watch_dcs.into_iter().collect(),
                watch_fp_sigs.into_iter().collect(),
            )
        }

        static SNAPSHOT_CLOSURE_CACHE: std::sync::OnceLock<
            std::sync::Mutex<HashMap<u64, Arc<StageLSnapshotClosureCache>>>,
        > = std::sync::OnceLock::new();

        let cache = SNAPSHOT_CLOSURE_CACHE
            .get_or_init(|| std::sync::Mutex::new(HashMap::new()));
        let inst_id = self.instance_id();
        let existing =
            cache.lock().ok().and_then(|g| g.get(&inst_id).cloned());
        let snap_idx = if let Some(hit) = existing {
            hit
        } else {
            let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
            for (&(subj, prop, _), &(has_a_id, has_val_id)) in
                &self.active_multi_props
            {
                if prop != sh(DC_CANONICAL_DECOMPOSITION)
                    && prop != sh(DC_DECOMPOSITION)
                    && prop != sh(DC_SEMANTIC_DECOMPOSITION)
                {
                    continue;
                }
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && (has_a_id > pin_id || has_val_id > pin_id)
                {
                    continue;
                }
                if let DcShorthand::Long(nid) = subj
                    && (!self.is_node_active(nid)
                        || self
                            .system_block_most_recent_node_id
                            .is_some_and(|p| nid > p))
                {
                    continue;
                }
                decomp_subjects.insert(subj);
            }
            let decomp_props = [
                sh(DC_CANONICAL_DECOMPOSITION),
                sh(DC_DECOMPOSITION),
                sh(DC_SEMANTIC_DECOMPOSITION),
            ];
            let mut items: HashMap<DcShorthand, StageLItemClosureEntry> =
                HashMap::new();
            let mut ns_members: HashMap<Vec<u32>, Vec<DcShorthand>> =
                HashMap::new();
            for subj in decomp_subjects {
                let mut found_node_tokens: Option<&[DcShorthand]> = None;
                'prop_scan: for &p_sh in &decomp_props {
                    for entry in self.get_multi_properties(subj, p_sh) {
                        if self
                            .get_direct_objects(
                                sh(DC_IN_CONTEXT_OF),
                                DcShorthand::Long(entry.has_a_id),
                            )
                            .is_empty()
                            && let DcShorthand::Long(nid) = entry.value
                            && let Some(node) = self.get_active_node(nid)
                            && self.tokens_are_stagel_item_or_module(
                                &node.tokens,
                            )
                        {
                            found_node_tokens = Some(&node.tokens);
                            break 'prop_scan;
                        }
                    }
                }
                let Some(raw_toks) = found_node_tokens else {
                    continue;
                };
                let Ok(gid) = subj.to_global_id() else {
                    continue;
                };
                let expanded_sh = self.expand_interned_string_nodes(raw_toks);
                let mut chars = Vec::with_capacity(expanded_sh.len());
                let mut ok_chars = true;
                for t in expanded_sh {
                    match t.to_global_id() {
                        Ok(g) => chars.push(DcChar::from_u128(g)),
                        Err(_) => {
                            ok_chars = false;
                            break;
                        }
                    }
                }
                if !ok_chars {
                    continue;
                }
                let Ok(meta) = self.resolve_stagel_routine_metadata(subj)
                else {
                    continue;
                };
                let stripped =
                    crate::stagel3::dc_tokens::strip_comment_frames(&chars);
                let mut h = Sha256::new();
                h.update(b"ctb-stagel-item-v3");
                h.update(gid.to_le_bytes());
                h.update([u8::from(meta.is_pub)]);
                if let Some(ref nm) = meta.name {
                    h.update([1]);
                    // Reason for fallback: identifier string length in memory never exceeds u64::MAX.
                    let nm_len = u64::try_from(nm.len()).unwrap_or(u64::MAX);
                    h.update(nm_len.to_le_bytes());
                    h.update(nm.as_bytes());
                } else {
                    h.update([0]);
                }
                if let Some(ref hns) = meta.home_namespace {
                    let hns_joined = hns.join("/");
                    h.update([1]);
                    // Reason for fallback: namespace string length in memory never exceeds u64::MAX.
                    let hns_len =
                        u64::try_from(hns_joined.len()).unwrap_or(u64::MAX);
                    h.update(hns_len.to_le_bytes());
                    h.update(hns_joined.as_bytes());
                    let sig: Vec<u32> =
                        hns_joined.chars().map(u32::from).collect();
                    ns_members.entry(sig).or_default().push(subj);
                } else {
                    h.update([0]);
                }
                for ns_sig in extract_own_ns_sigs(&stripped) {
                    ns_members.entry(ns_sig).or_default().push(subj);
                }
                // Reason for fallback: token slice length in memory never exceeds u64::MAX.
                let stripped_len =
                    u64::try_from(stripped.len()).unwrap_or(u64::MAX);
                h.update(stripped_len.to_le_bytes());
                for ch in &stripped {
                    h.update(ch.to_u128().to_le_bytes());
                }
                let (raw_dcs, raw_fp_sigs) = record_item_footprint(&stripped);
                items.insert(
                    subj,
                    StageLItemClosureEntry {
                        global_id: gid,
                        own_sha256: h.finalize().into(),
                        raw_dcs,
                        raw_fp_sigs,
                    },
                );
            }
            let built = Arc::new(StageLSnapshotClosureCache {
                items,
                ns_members,
            });
            if let Ok(mut guard) = cache.lock() {
                if guard.len() >= 32 {
                    guard.clear();
                }
                guard.insert(inst_id, Arc::clone(&built));
            }
            built
        };

        if !snap_idx.items.contains_key(&root_subj) {
            return Ok(false);
        }

        let mut visited_subjs: HashSet<DcShorthand> = HashSet::new();
        let mut visited_ns: HashSet<Vec<u32>> = HashSet::new();
        let mut queue: Vec<DcShorthand> = vec![root_subj];
        for ns in extra_namespaces {
            let sig: Vec<u32> = ns.chars().map(u32::from).collect();
            if visited_ns.insert(sig.clone()) {
                if let Some((_, wfp)) = watch_out.as_mut() {
                    wfp.insert(sig.clone());
                }
                if let Some(members) = snap_idx.ns_members.get(&sig) {
                    queue.extend(members.iter().copied());
                }
            }
        }

        let mut digests: Vec<(u128, [u8; 32])> = Vec::new();
        while let Some(cur) = queue.pop() {
            if !visited_subjs.insert(cur) {
                continue;
            }
            let Some(entry) = snap_idx.items.get(&cur) else {
                continue;
            };
            digests.push((entry.global_id, entry.own_sha256));
            if let Some((wd, wfp)) = watch_out.as_mut() {
                wd.insert(cur);
                for &d in &entry.raw_dcs {
                    wd.insert(d);
                }
                for sig in &entry.raw_fp_sigs {
                    wfp.insert(sig.clone());
                }
            }
            for &dep_tok in &entry.raw_dcs {
                if !visited_subjs.contains(&dep_tok)
                    && snap_idx.items.contains_key(&dep_tok)
                {
                    queue.push(dep_tok);
                }
            }
            for sig in &entry.raw_fp_sigs {
                if visited_ns.insert(sig.clone())
                    && let Some(members) = snap_idx.ns_members.get(sig)
                {
                    for &m in members {
                        if !visited_subjs.contains(&m) {
                            queue.push(m);
                        }
                    }
                }
            }
        }

        digests.sort_unstable_by_key(|(gid, _)| *gid);
        buf.extend_from_slice(b"ctb-fast-stagel-closure-v3");
        // Reason for fallback: digests length in memory never exceeds u64::MAX on 32/64-bit targets.
        let count_u64 = u64::try_from(digests.len()).unwrap_or(u64::MAX);
        buf.extend_from_slice(&count_u64.to_le_bytes());
        for (gid, sha) in digests {
            buf.extend_from_slice(&gid.to_le_bytes());
            buf.extend_from_slice(&sha);
        }
        Ok(true)
    }
}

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
/// unowned `Dc 1927..Dc 1928` `.WASM` value nodes) is discovered once and attributed
/// via [`substitute_chunk_prefix_for_node_id`] to the `.ctbnodes` chunk of its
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
                chunk_prefix: String::new(),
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
            chunk_prefix: String::new(),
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
                    chunk_prefix: String::new(),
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
    use crate::dc::{
        DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_GRAPH_NODE_DEFINITION,
        DC_CANONICAL_COMBINING_CLASS, DC_CANONICAL_DECOMPOSITION,
        DC_CASE_MAPPING_PARTNER, DC_COMPATIBILITY_DECOMPOSITION,
        DC_DESCRIPTION, DC_END_GRAPH_NODE_DEFINITION, DC_INFORMAL_ALIAS,
        DC_IS_CLOSING_DELIMITER_FOR, DC_IS_DEPRECATED, DC_IS_SUBTYPE_OF,
        DC_RANGE, DC_SEMANTIC_DECOMPOSITION,
    };
    use crate::dc_def::{BidiClass, DcDefn, GeneralCategory};
    use crate::graph_ledger::{
        encode_integer_value_tokens, encode_nodes_to_ctbnbdl_bytes,
        encode_statement_tokens, encode_string_value_tokens,
        update_ledger_in_memory,
    };
    use crate::syntax::parse_dc_syntax;
    use ctb_utilities::format_id::DC_FILE_EXTENSION;
    use std::collections::BTreeSet;

    fn make_test_defn(short_id: usize, name: &str, desc: &str) -> DcDefn {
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
            aliases: vec!["alias-one".to_string()],
            formal_aliases: Vec::new(),
            cross_references: Vec::new(),
            annotations: Vec::new(),
            implies: vec!["571".to_string()],
            based_on: Vec::new(),
            os_associations: Vec::new(),
            magic_names: Vec::new(),
            syntax: Some(parse_dc_syntax(":~ [value]").unwrap()),
            closes: None,
            description: desc.to_string(),
            format: None,
            source_file: "test.csv".to_string(),
            line_number: 2,
        }
    }

    #[crate::ctb_test]
    fn test_load_seed_graph_from_asset_bundle() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let index = SeedGraphIndex::shared()?;
        assert!(
            index.node_count() >= 14_310,
            "Expected at least 14,310 nodes in bundled seed graph, found {}",
            index.node_count()
        );
        assert_eq!(
            index.superseded_count(),
            0,
            "Active-only bundled seed graph should have 0 superseded nodes, found {}",
            index.superseded_count()
        );
        let history_index =
            SeedGraphIndex::load_with_history_from_asset_bundle()?;
        assert!(
            history_index.superseded_count() >= 13,
            "Expected live supersessions in seed graph with history, found {}",
            history_index.superseded_count()
        );

        // Verify Dc 617 (`Begin graph node definition`) has its superseded description and syntax rule
        let dc_617 = sh(DC_BEGIN_GRAPH_NODE_DEFINITION);
        assert_eq!(
            index.get_single_property_string(dc_617, sh(DC_CANONICAL_NAME)),
            Some("Begin graph node definition")
        );
        assert_eq!(
            index.get_single_property_string(
                dc_617,
                sh(DC_PROGRAMMATIC_IDENTIFIER)
            ),
            Some("BeginGraphNodeDefinition")
        );
        let rule_617 = index
            .decode_syntax_rule_for_subject(dc_617)?
            .expect("Expected syntax rule for Dc 617");
        let expected_617 = parse_dc_syntax(":~ [atom_dc] [^618]* 618")?;
        assert_eq!(rule_617.pattern, expected_617.pattern);

        // Verify Dc 618 closes Dc 617 (`590 618 617`)
        let dc_618 = sh(DC_END_GRAPH_NODE_DEFINITION);
        assert!(index.has_direct_statement(
            sh(DC_IS_CLOSING_DELIMITER_FOR),
            dc_618,
            dc_617
        ));
        assert_eq!(
            index.get_direct_objects(sh(DC_IS_CLOSING_DELIMITER_FOR), dc_618),
            &[dc_617]
        );

        // Verify f192 (`IaMetaXml`) has its superseded `~_meta\.xml$~` pattern extension
        // and f316 (`AppleDouble`) has both literal (`.ADF`, `.rsrc`) and regex pattern extensions
        let f192 = DcShorthand::Format(192);
        let exts_192 = index.get_multi_properties(f192, sh(DC_FILE_EXTENSION));
        assert_eq!(exts_192.len(), 1);
        let DcShorthand::Long(pat_node_id) = exts_192[0].value else {
            panic!("Expected Long node ID for f192 pattern extension");
        };
        let decoded_ext_rule = index.decode_pattern_node(pat_node_id)?;
        let expected_ext_rule =
            crate::syntax::parse_extension_regex("~_meta\\.xml$~")?;
        assert_eq!(decoded_ext_rule.pattern, expected_ext_rule.pattern);

        let f316 = DcShorthand::Format(316);
        let exts_316 = index.get_multi_properties(f316, sh(DC_FILE_EXTENSION));
        assert_eq!(exts_316.len(), 7);
        assert!(
            exts_316
                .iter()
                .any(|e| index.get_string(e.value) == Some(".ADF"))
        );
        assert!(
            exts_316
                .iter()
                .any(|e| index.get_string(e.value) == Some(".rsrc"))
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_supersession_chains_and_retractions_in_seed_graph_index()
    -> Result<()> {
        let mut defn = make_test_defn(900, "Name v1", "Desc v1");
        defn.combining_class = 230;
        defn.casing_partner = Some(901);
        defn.is_deprecated = true;
        defn.decompositions = vec![
            "<prefer> 310".to_string(),
            "<equiv> 311".to_string(),
            "<approx> 312".to_string(),
            "<semantic> 313".to_string(),
            "<compat> 314".to_string(),
        ];
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        // Revision 1
        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let idx1 = SeedGraphIndex::from_nodes(nodes1.clone());
        let subj = DcShorthand::Short(900);
        let v1_name_entry = idx1
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();
        assert_eq!(
            idx1.get_single_property_string(subj, sh(DC_CANONICAL_NAME)),
            Some("Name v1")
        );
        assert_eq!(
            idx1.get_single_property_integer(
                subj,
                sh(DC_CANONICAL_COMBINING_CLASS)
            ),
            Some(230)
        );
        assert_eq!(
            idx1.get_single_property(subj, sh(DC_CASE_MAPPING_PARTNER)),
            Some(DcShorthand::Short(901))
        );
        assert!(idx1.has_direct_statement(
            sh(DC_IS_DEPRECATED),
            subj,
            sh(crate::dc::DC_BOOLEAN_TRUE)
        ));
        assert_eq!(
            idx1.get_preferred_replacements(subj),
            &[DcShorthand::Short(310)]
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_CANONICAL_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_APPROXIMATE_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_SEMANTIC_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_COMPATIBILITY_DECOMPOSITION))
                .len(),
            1
        );

        // Revision 2: update name to v2 (supersedes v1)
        defn.name = "Name v2".to_string();
        let (nodes2, _) = update_ledger_in_memory(
            nodes1,
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let idx2 = SeedGraphIndex::from_nodes(nodes2.clone());
        let v2_name_entry = idx2
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();
        assert_eq!(v2_name_entry.has_a_id, v1_name_entry.has_a_id);
        assert_ne!(v2_name_entry.has_val_id, v1_name_entry.has_val_id);

        // Revision 3: update name to v3 (chained supersession: v3 -> v2 -> v1) and retract alias, implies, deprecation, and <prefer>
        defn.name = "Name v3".to_string();
        defn.aliases.clear();
        defn.implies.clear();
        defn.is_deprecated = false;
        defn.decompositions.clear();
        let (nodes3, _) =
            update_ledger_in_memory(nodes2, &[defn], &[], &scripts, None)?;

        // Roundtrip through `.ctbnbdl` binary encoding and load via `from_ctbnbdl_bytes`
        let bundle_bytes = encode_nodes_to_ctbnbdl_bytes(&nodes3)?;
        let idx3 = SeedGraphIndex::from_ctbnbdl_bytes(&bundle_bytes)?;
        let v3_name_entry = idx3
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();

        assert_eq!(
            idx3.get_single_property_string(subj, sh(DC_CANONICAL_NAME)),
            Some("Name v3")
        );
        assert!(!idx3.is_node_active(v1_name_entry.has_val_id));
        assert!(!idx3.is_node_active(v2_name_entry.has_val_id));
        assert!(idx3.is_node_active(v3_name_entry.has_val_id));
        assert_eq!(
            idx3.superseded_by(v1_name_entry.has_val_id),
            Some(v2_name_entry.has_val_id)
        );
        assert_eq!(
            idx3.superseded_by(v2_name_entry.has_val_id),
            Some(v3_name_entry.has_val_id)
        );
        assert_eq!(
            idx3.resolve_latest_node_id(v1_name_entry.has_val_id),
            Some(v3_name_entry.has_val_id)
        );

        // Verify retractions removed the alias, subtype statement, deprecation, and preferred replacement
        assert!(
            idx3.get_multi_properties(subj, sh(DC_INFORMAL_ALIAS))
                .is_empty()
        );
        assert!(
            idx3.get_direct_objects(sh(DC_IS_SUBTYPE_OF), subj)
                .is_empty()
        );
        assert!(!idx3.has_direct_statement(
            sh(DC_IS_DEPRECATED),
            subj,
            sh(crate::dc::DC_BOOLEAN_TRUE)
        ));
        assert!(idx3.get_preferred_replacements(subj).is_empty());
        assert!(idx3.retracted_count() > 0);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_retracted_retraction_restores_statement() {
        // Node 0: string "test"
        let id0 = SYSTEM_REGION_START;
        // Node 1: `587 900 571` (`Is a subtype of (900, 571)`)
        let id1 = SYSTEM_REGION_START + 1;
        // Node 2: `592 615 l<id1>` (retracts Node 1)
        let id2 = SYSTEM_REGION_START + 2;
        // Node 3: `592 615 l<id2>` (retracts the retraction in Node 2!)
        let id3 = SYSTEM_REGION_START + 3;

        let nodes = vec![
            LedgerNode {
                id: id0,
                tokens: encode_string_value_tokens("test"),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id1,
                tokens: encode_statement_tokens(
                    sh(DC_IS_SUBTYPE_OF),
                    DcShorthand::Short(900),
                    DcShorthand::Short(571),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id2,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(id1),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id3,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(id2),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        let index = SeedGraphIndex::from_nodes(nodes);
        assert!(!index.is_node_active(id2));
        assert!(index.is_node_active(id1));
        assert!(index.has_direct_statement(
            sh(DC_IS_SUBTYPE_OF),
            DcShorthand::Short(900),
            DcShorthand::Short(571)
        ));
    }

    #[crate::ctb_test]
    fn test_all_live_syntax_rules_and_named_constructs_roundtrip_from_seed_graph()
    -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let index = SeedGraphIndex::shared()?;

        // 1. Verify every named syntax construct in README-named-types.csv decodes identically
        let named_types_bytes =
            crate::get_dc_data_file("README-named-types.csv")
                .context("Missing embedded README-named-types.csv")?;
        let table = csv_tools::parse_csv_reader(
            &named_types_bytes,
            csv_tools::CsvParseOptions {
                has_header: true,
                flexible: true,
                ..Default::default()
            },
        )?;
        let reconstructed_named: HashMap<String, ReconstructedNamedType> =
            index
                .reconstruct_named_types()?
                .into_iter()
                .map(|r| (r.name.clone(), r))
                .collect();
        for row_idx in 0..table.row_count() {
            let Some(row) = table.row(row_idx) else {
                continue;
            };
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            let name = row[0].trim();
            let raw_syntax = row[1].trim();
            let expected_notes = row.get(2).map_or("", |s| s.trim());
            let expected = parse_dc_syntax(raw_syntax)?;
            let decoded_pat = index
                .decode_named_construct_pattern(name)?
                .with_context(|| {
                    format!(
                        "Named construct '{name}' missing from SeedGraphIndex"
                    )
                })?;
            assert_eq!(
                decoded_pat, expected.pattern,
                "Named construct '{name}' pattern mismatch after decoding from seed graph"
            );
            let rec = reconstructed_named.get(name).with_context(|| {
                format!(
                    "Named construct '{name}' missing from reconstruct_named_types()"
                )
            })?;
            assert_eq!(rec.syntax.pattern, expected.pattern);
            assert_eq!(
                rec.description, expected_notes,
                "Named construct '{name}' description (Dc 573) mismatch after decoding from seed graph"
            );
        }

        // 2. Verify every Dc syntax rule and @stable_ident() declaration in the dataset decodes identically from the seed graph
        for defn in crate::lookup::get_all_dc_defns() {
            let subj = DcShorthand::from_global_id(defn.dc_id);
            assert_eq!(
                index.has_stable_programmatic_identifier(subj),
                defn.stable_ident,
                "@stable_ident() mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
            let Some(expected_rule) = &defn.syntax else {
                continue;
            };
            let decoded_rule = index
                .decode_syntax_rule_for_subject(subj)?
                .with_context(|| {
                    format!(
                        "Missing syntax rule in SeedGraphIndex for {subj} ({})",
                        defn.name
                    )
                })?;
            assert_eq!(
                decoded_rule.pattern, expected_rule.pattern,
                "Syntax pattern mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
            assert_eq!(
                decoded_rule.action, expected_rule.action,
                "Syntax action mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
        }

        // Verify f199 (`Integer`), f200 (`Natural0`), and f351 (`Natural1`) reconstruct `stable_ident: true` in a vacuum
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(199))
        );
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(200))
        );
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(351))
        );
        assert!(
            !index.has_stable_programmatic_identifier(DcShorthand::Format(207))
        );
        assert!(
            !index.has_stable_programmatic_identifier(DcShorthand::Format(84))
        );
        let reconstructed_formats = index.reconstruct_format_defns()?;
        for (fid, expected_ident) in
            [(199usize, "Integer"), (200, "Natural0"), (351, "Natural1")]
        {
            let rec_fmt = reconstructed_formats
                .iter()
                .find(|d| d.short_id == Some(fid))
                .expect("Expected format in reconstruct_format_defns()");
            assert!(
                rec_fmt.stable_ident,
                "Expected f{fid} ({expected_ident}) to reconstruct stable_ident == true from seed graph"
            );
            assert_eq!(rec_fmt.ident.as_deref(), Some(expected_ident));
        }

        // 3. Verify integer value node decoding roundtrip
        for &val in &[0u128, 1, 2, 63, 64, 230, 1024, 1_000_000] {
            let tokens = encode_integer_value_tokens(val);
            assert_eq!(decode_integer_value_tokens(&tokens), Some(val));
        }

        // 4. Verify that the active bundle (`SeedGraphIndex::shared()`) has all inactive/historical
        // nodes filtered out at build time, while `load_with_history_from_asset_bundle()` loads
        // both `data/graph/*.ctbnbdl` and `data/graph/system/*.ctbnbdl` (100% of `.ctbnodes`),
        // and both resolve identical active properties and statements.
        assert_eq!(
            index.inactive_count(),
            0,
            "Active-only SeedGraphIndex::shared() should contain 0 inactive nodes"
        );
        let full_index = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let repo_root = crate::updater::find_repository_root()?;
        let raw_ledger_nodes = crate::graph_ledger::load_ledger_nodes_from_dir(
            &repo_root.join("assets/data/graph"),
        )?;
        assert_eq!(
            full_index.node_count(),
            raw_ledger_nodes.len(),
            "Active + history .ctbnbdl bundles must account for 100% of nodes in assets/data/graph/*.ctbnodes"
        );
        assert!(
            full_index.inactive_count() > 0,
            "Full index with history should include superseded nodes from data/graph/system/*.ctbnbdl"
        );
        assert_eq!(index.active_single_props, full_index.active_single_props);
        assert_eq!(index.active_multi_props, full_index.active_multi_props);
        assert_eq!(index.active_preferred, full_index.active_preferred);
        assert_eq!(index.active_direct_stmts, full_index.active_direct_stmts);
        assert_eq!(index.seed_entity_ids, full_index.seed_entity_ids);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_ambiguity_candidates_require_explicit_revisions() -> Result<()> {
        let original_id = 8_589_934_592_u128;
        let candidate_one = original_id.saturating_add(1);
        let candidate_two = original_id.saturating_add(2);
        let ambiguity_id = original_id.saturating_add(3);
        let supersession_id = original_id.saturating_add(4);
        let reference_id = original_id.saturating_add(5);
        let retraction_id = original_id.saturating_add(6);
        for (first, second) in [
            (candidate_one, candidate_two),
            (candidate_two, candidate_one),
        ] {
            let mut nodes = crate::graph_ledger::load_ledger_nodes_from_str(
                &format!(
                    "l{original_id}: u78\nl{candidate_one}: 587 900 901\nl{candidate_two}: 587 900 902\nl{ambiguity_id}: 348 310 275 l{first} 312 l{second} 311\nl{supersession_id}: 591 l{ambiguity_id} l{original_id}\nl{reference_id}: 588 900 l{candidate_one}\n"
                ),
                "ambiguity-test",
            )?;
            let index = SeedGraphIndex::from_nodes(nodes.clone());
            assert_eq!(
                index.get_ambiguous_candidates(original_id),
                Some(vec![first, second])
            );
            assert!(index.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(901)
            ));
            assert!(index.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(902)
            ));
            assert!(index.has_direct_statement(
                DcShorthand::Short(588),
                DcShorthand::Short(900),
                DcShorthand::Long(candidate_one)
            ));

            nodes.extend(crate::graph_ledger::load_ledger_nodes_from_str(
                &format!("l{retraction_id}: 592 615 l{candidate_one}\n"),
                "ambiguity-test",
            )?);
            let revised = SeedGraphIndex::from_nodes(nodes);
            assert!(!revised.is_node_active(candidate_one));
            assert!(revised.is_node_active(candidate_two));
            assert!(!revised.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(901)
            ));
            assert!(revised.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(902)
            ));
            assert_eq!(
                revised.get_ambiguous_candidates(original_id),
                Some(vec![first, second])
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ambiguity_recovery_prefix_invariants() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let full_index = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let full_index = SeedGraphIndex::from_nodes(
            full_index
                .nodes
                .into_iter()
                .filter(|node| node.id <= 8_589_958_343)
                .collect(),
        );
        let (active_nodes, _) =
            crate::ctbnbdl::partition_active_and_inactive_nodes_with(
                &full_index.nodes,
                crate::graph_ledger::default_ctbnbdl_framing_dcs(),
            );
        let active_index = SeedGraphIndex::from_nodes(active_nodes);

        // 1. Exact node counts after Step 2a (2,465), Step 2b (2,838), and Step 3 (616 retractions):
        // Only the immutable recovery prefix is checked; later allocations and revisions are excluded.
        assert_eq!(active_index.node_count(), 17_147);
        assert_eq!(active_index.inactive_count(), 0);
        assert_eq!(full_index.node_count(), 23_752);
        assert_eq!(full_index.inactive_count(), 2_931);

        // 2. Verify all 24 unambiguous overwritten IDs have no Dc 348 "Ambiguous values" candidates
        let unambiguous_ids: Vec<u128> = (8_589_951_799..=8_589_951_801)
            .chain(8_589_951_803..=8_589_951_812)
            .chain(8_589_951_814..=8_589_951_824)
            .collect();
        assert_eq!(unambiguous_ids.len(), 24);
        for &id in &unambiguous_ids {
            assert_eq!(
                full_index.get_ambiguous_candidates(id),
                None,
                "Unambiguous ID l{id} must not resolve to a Dc 348 'Ambiguous values' list"
            );
        }

        // 3. Verify all 602 dependency-ambiguous overwritten IDs resolve to `[r1_eff(N), r2_eff(N)]`,
        // where `r2_eff(N)` is active for all 602 IDs and `r1_eff(N)` is retracted for all 559 statements
        // (and active for the 43 value nodes).
        let ambiguous_ids: Vec<u128> = std::iter::once(8_589_951_802)
            .chain(std::iter::once(8_589_951_813))
            .chain(8_589_951_825..=8_589_952_424)
            .collect();
        assert_eq!(ambiguous_ids.len(), 602);
        let mut r1_retracted_stmts = 0usize;
        let mut r1_active_values = 0usize;
        for &orig_id in &ambiguous_ids {
            assert!(
                !full_index.is_node_active(orig_id),
                "Overwritten ID l{orig_id} must be superseded"
            );
            let cands = full_index
                .get_ambiguous_candidates(orig_id)
                .with_context(|| {
                    format!(
                        "Ambiguous ID l{orig_id} is missing Dc 348 'Ambiguous values' candidates"
                    )
                })?;
            assert_eq!(
                cands.len(),
                2,
                "Expected 2 Dc 348 candidates for l{orig_id}"
            );
            let r1_eff = cands[0];
            let r2_eff = cands[1];
            assert!(
                full_index.is_node_active(r2_eff),
                "Run 2 candidate l{r2_eff} (for l{orig_id}) must be active"
            );
            assert!(
                active_index.get_node(r2_eff).is_some(),
                "Run 2 candidate l{r2_eff} must be present in active recovery prefix"
            );
            if full_index.is_node_active(r1_eff) {
                r1_active_values += 1;
            } else {
                r1_retracted_stmts += 1;
                assert!(
                    active_index.get_node(r1_eff).is_none(),
                    "Retracted Run 1 statement candidate l{r1_eff} must be excluded from active recovery prefix"
                );
            }
        }
        assert_eq!(r1_retracted_stmts, 559);
        assert_eq!(r1_active_values, 43);

        // 4. Verify all 57 restored Run 1 tail nodes (`l8589952425`..`l8589952481`) are inactive in the
        // live index (54 superseded by `l8589957620`..`l8589957727` and retracted in Step 3, plus 3 directly retracted in Step 3).
        for tail_id in 8_589_952_425..=8_589_952_481 {
            assert!(
                full_index.get_node(tail_id).is_some(),
                "Restored Run 1 tail node l{tail_id} must exist in historical index"
            );
            assert!(
                !full_index.is_node_active(tail_id),
                "Restored Run 1 tail node l{tail_id} must be inactive after Step 3"
            );
            assert!(
                active_index.get_node(tail_id).is_none(),
                "Restored Run 1 tail node l{tail_id} must not be in active recovery prefix"
            );
        }

        // 5. Verify committed journal provenance and allocated .ctbnode-incoming files across the repository.
        let repo_root = crate::updater::find_repository_root()?;
        let prov_map =
            crate::graph_ledger::inbox::verify_repo_committed_node_provenance(
                &repo_root,
            )?;
        for node_id in 8_589_952_425..=8_589_958_343 {
            assert_eq!(
                prov_map.owner(node_id),
                crate::graph_ledger::inbox::NodeProvenance::Csv,
                "Expected recovered/reconciled node l{node_id} to have Csv provenance"
            );
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_seed_graph_and_syntax_resolver_at_most_recent() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        use crate::syntax::{CharTarget, SyntaxRuleResolver};

        let scripts = BTreeSet::from([".Semantic".to_string()]);
        let subj = DcShorthand::Short(915);

        // Revision 1: Dc 915 has syntax rule `:~ [atom_dc]`
        let mut defn = make_test_defn(915, "Test Op", "Test syntax rule op");
        defn.syntax = Some(parse_dc_syntax(":~ [atom_dc]")?);
        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let t1 = nodes1.last().expect("Expected Revision 1 nodes").id;

        // Revision 2: Dc 915 syntax rule superseded by `:~ [atom_dc] [atom_dc]`
        defn.syntax = Some(parse_dc_syntax(":~ [atom_dc] [atom_dc]")?);
        let (nodes2, _) = update_ledger_in_memory(
            nodes1,
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let t2 = nodes2.last().expect("Expected Revision 2 nodes").id;
        assert!(t2 > t1);

        // Revision 3: Dc 915 syntax rule retracted
        defn.syntax = None;
        let (nodes3, _) =
            update_ledger_in_memory(nodes2, &[defn], &[], &scripts, None)?;
        let t3 = nodes3.last().expect("Expected Revision 3 nodes").id;
        assert!(t3 > t2);

        // Verify SeedGraphIndex::from_nodes_at_most_recent & DatasetRuleResolver::from_seed_graph at t1, t2, t3
        let idx_t1 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes3.clone(), t1);
        assert_eq!(idx_t1.system_block_most_recent_node_id(), Some(t1));
        let resolver_t1 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t1)?;
        let rule_t1 = resolver_t1
            .resolve_rule(&CharTarget::Dc(915))
            .expect("Expected syntax rule at t1");
        assert_eq!(rule_t1.pattern, parse_dc_syntax(":~ [atom_dc]")?.pattern);

        let idx_t2 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes3.clone(), t2);
        assert_eq!(idx_t2.system_block_most_recent_node_id(), Some(t2));
        let resolver_t2 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t2)?;
        let rule_t2 = resolver_t2
            .resolve_rule(&CharTarget::Dc(915))
            .expect("Expected syntax rule at t2");
        assert_eq!(
            rule_t2.pattern,
            parse_dc_syntax(":~ [atom_dc] [atom_dc]")?.pattern
        );

        let idx_t3 = SeedGraphIndex::from_nodes_at_most_recent(nodes3, t3);
        assert_eq!(idx_t3.system_block_most_recent_node_id(), Some(t3));
        assert!(idx_t3.decode_syntax_rule_for_subject(subj)?.is_none());
        let resolver_t3 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t3)?;
        assert!(resolver_t3.resolve_rule(&CharTarget::Dc(915)).is_none());

        // Verify historical asset bundle reconstruction on a real historical System-block node ID:
        // At `l8589958834` (before the `AddSystemGraphMostRecent` rename supersession at `l8589958838`..`l8589958845`),
        // `f655` had programmatic identifier `"AddSystemGraphWatermark"`, whereas at HEAD it is `"AddSystemGraphMostRecent"`.
        let f655 = DcShorthand::Format(655);
        let hist_idx = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
            8_589_958_834,
        )?;
        assert_eq!(
            hist_idx.system_block_most_recent_node_id(),
            Some(8_589_958_834)
        );
        assert_eq!(
            hist_idx.get_single_property_string(
                f655,
                sh(DC_PROGRAMMATIC_IDENTIFIER)
            ),
            Some("AddSystemGraphWatermark")
        );

        let head_idx = SeedGraphIndex::shared()?;
        let head_id = head_idx
            .system_block_most_recent_node_id()
            .expect("Expected HEAD system_block_most_recent_node_id");
        let head_pinned =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(head_id)?;
        assert!(Arc::ptr_eq(head_idx, &head_pinned));
        assert_eq!(
            head_pinned.get_single_property_string(
                f655,
                sh(DC_PROGRAMMATIC_IDENTIFIER)
            ),
            Some("AddSystemGraphMostRecent")
        );

        // Gate 1: Reject pins newer than the local graph (`most_recent_node_id > head_id`)
        // rather than silently substituting `HEAD`.
        let future_id = head_id.saturating_add(1);
        let future_err =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(future_id)
                .expect_err("Pin newer than HEAD must fail");
        assert!(
            future_err
                .to_string()
                .contains(&format!("l{future_id} > l{head_id}")),
            "Unexpected error for future pin: {future_err}"
        );
        let future_res_err = crate::syntax::syntax_resolver_at_most_recent(
            future_id,
        )
        .expect_err(
            "syntax_resolver_at_most_recent must reject pin newer than HEAD",
        );
        assert!(
            future_res_err
                .to_string()
                .contains(&format!("l{future_id} > l{head_id}")),
            "Unexpected resolver error for future pin: {future_res_err}"
        );

        // Gate 1: Reject unsupported graph blocks (Data block and blocks above System).
        for unsupported_id in [
            ctb_storage_minimal::global_graph_layout::DATA_REGION_START,
            ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END
                .saturating_add(1),
        ] {
            let err = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                unsupported_id,
            )
            .expect_err("Unsupported graph block pin must fail");
            assert!(
                err.to_string().contains("unsupported graph block"),
                "Expected unsupported graph block error for l{unsupported_id}, got: {err}"
            );
        }

        // Gate 1: Require complete historical graph bundles when resolving historical pins.
        let prefix_id = SYSTEM_REGION_START;
        let prefix_nodes = vec![
            LedgerNode {
                id: prefix_id,
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prefix_id.saturating_add(2),
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let prefix_index =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(prefix_id.saturating_add(2)),
                prefix_nodes,
                None,
                Vec::new(),
                prefix_id,
            )?;
        assert_eq!(
            prefix_index.system_block_most_recent_node_id(),
            Some(prefix_id),
        );

        let full_hist = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let (part_active, part_history) =
            crate::ctbnbdl::partition_active_and_inactive_nodes_with(
                &full_hist.nodes,
                crate::graph_ledger::default_ctbnbdl_framing_dcs(),
            );
        let missing_hist_err =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(head_id),
                part_active.clone(),
                None,
                Vec::new(),
                8_589_958_834,
            )
            .expect_err("Historical pin without history bundle must fail");
        assert!(
            missing_hist_err
                .to_string()
                .contains("system_graph_history.rsrc"),
            "Expected system_graph_history.rsrc error when history is absent, got: {missing_hist_err}"
        );

        let mut gapped_history = part_history;
        let removed_hist_node = gapped_history.remove(0);
        let incomplete_hist_err =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(head_id),
                part_active,
                Some(head_id),
                gapped_history,
                8_589_958_834,
            )
            .expect_err("Historical pin with gap in history bundle must fail");
        assert!(
            incomplete_hist_err
                .to_string()
                .contains(&format!("missing node l{}", removed_hist_node.id)),
            "Expected missing node error for incomplete history, got: {incomplete_hist_err}"
        );

        // Verify that no active Dc 594 "Syntax rule" pattern node at HEAD uses deprecated Dc 4 "!Range (deprecated)"
        // or legacy Dc 584 "Has a" string subtype qualifiers, while pinning to `l8589958931` (before structured
        // range/subtype encoding) still decodes historical Dc 4 and Dc 584 pattern nodes cleanly.
        let sh_syntax_rule = sh(DC_SYNTAX_RULE);
        let sh_legacy_range = sh(DC_RANGE);
        let sh_has_a = sh(DC_HAS_A);
        for (&(subj, prop), &(_, _, val_tok)) in &head_idx.active_single_props {
            if prop == sh_syntax_rule
                && let DcShorthand::Long(pat_node_id) = val_tok
            {
                let pat_node = head_idx
                    .get_node(pat_node_id)
                    .expect("Active syntax rule node must exist");
                assert!(
                    !pat_node.tokens.contains(&sh_legacy_range),
                    "Active syntax rule node l{pat_node_id} on {subj} must not contain deprecated Dc 4 '!Range (deprecated)'"
                );
                assert!(
                    !pat_node.tokens.contains(&sh_has_a),
                    "Active syntax rule node l{pat_node_id} on {subj} must not contain legacy Dc 584 string subtype qualifier"
                );
            }
        }

        let pre_range_idx =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                8_589_958_931,
            )?;
        let pre_range_resolver =
            crate::syntax::DatasetRuleResolver::from_seed_graph(
                &pre_range_idx,
            )?;
        assert!(
            pre_range_resolver
                .resolve_rule(&CharTarget::Dc(405))
                .is_some(),
            "Historical Dc 405 rule with legacy subtype encoding should decode at l8589958931"
        );
        assert!(
            pre_range_resolver
                .resolve_named_type("asciiprintable")
                .is_some(),
            "Historical asciiprintable construct with legacy Dc 4 range should decode at l8589958931"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_trusted_system_supervisor_resolution_and_bundled_provenance()
    -> Result<()> {
        let base_id = SYSTEM_REGION_START;
        let entry_dc = DcChar::from_short(527);
        let helper_dc = DcChar::from_short(528);
        let sh_entry = sh(entry_dc);
        let sh_helper = sh(helper_dc);

        // Helper WASM routine node `l(base_id)`
        let helper_def_id = base_id;
        let helper_tokens = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            DcShorthand::Short(712),
            sh(crate::dc::DC_BEGIN_NUMBER),
            DcShorthand::Format(199),
            sh(crate::dc::DC_END_NUMBER),
            DcShorthand::Short(1928),
        ];
        // Helper statements `584 528 611` (`l(base_id + 1)`) and `610 l(base_id + 1) l(base_id)` (`l(base_id + 2)`)
        let helper_has_a_id = base_id + 1;
        let helper_has_val_id = base_id + 2;

        // Supervisor revision 1 (`l(base_id + 3)`), superseded by revision 2 (`l(base_id + 6)`)
        let sup_v1_def_id = base_id + 3;
        let sup_v1_has_a_id = base_id + 4;
        let sup_v1_has_val_id = base_id + 5;

        // Supervisor revision 2 (`l(base_id + 6)`) referencing `helper_dc` (`528`) and `l(helper_def_id)`
        let sup_v2_def_id = base_id + 6;
        let sup_v2_tokens = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh_helper,
            DcShorthand::Long(helper_def_id),
            DcShorthand::Short(1928),
        ];
        let sup_v2_has_a_id = base_id + 7;
        let sup_v2_has_val_id = base_id + 8;
        let sup_stmt_id = base_id + 9; // `591 l(sup_v2_has_a_id) l(sup_v1_has_a_id)`

        // Bundled `Dc 635` provenance (`Dc 636`) covering all bundled nodes `base_id..=sup_stmt_id`
        let prov_has_a_id = base_id + 10;
        let prov_has_val_id = base_id + 11;
        let mut prov_for_each_tokens = vec![
            sh(crate::dc::DC_DISTRIBUTE_STATEMENT_OVER_EACH),
            sh(DC_HAS_A),
            sh(DC_THIS_ELEMENT),
            sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
            sh(DC_BEGIN_LIST),
            sh(crate::dc::DC_TYPE_ATOM_DC),
        ];
        for id in base_id..=sup_stmt_id {
            if id > base_id {
                prov_for_each_tokens.push(DcShorthand::Short(312));
            }
            prov_for_each_tokens.push(DcShorthand::Long(id));
        }
        prov_for_each_tokens.push(sh(DC_END_LIST));

        let bundled_nodes = vec![
            LedgerNode {
                id: helper_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: helper_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_helper,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: helper_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(helper_has_a_id),
                    DcShorthand::Long(helper_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(sup_v1_has_a_id),
                    DcShorthand::Long(sup_v1_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_def_id,
                tokens: sup_v2_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(sup_v2_has_a_id),
                    DcShorthand::Long(sup_v2_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_stmt_id,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(sup_v2_has_a_id),
                    DcShorthand::Long(sup_v1_has_a_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_a_id,
                tokens: prov_for_each_tokens,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(prov_has_a_id),
                    sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        let trusted_idx =
            SeedGraphIndex::from_bundled_nodes(bundled_nodes.clone());
        let resolved = trusted_idx
            .resolve_trusted_system_supervisor_bootstrap_tokens(&[sh_entry])?;
        assert_eq!(resolved.entry_dc, entry_dc);
        assert_eq!(resolved.statement_node_id, sup_v2_has_a_id);
        assert_eq!(resolved.value_statement_node_id, sup_v2_has_val_id);
        assert_eq!(resolved.supervisor_revision_node_id, sup_v2_def_id);
        assert_eq!(resolved.system_head_node_id, prov_has_val_id);
        assert_eq!(
            resolved.dependency_snapshot_node_ids,
            vec![helper_def_id, sup_v2_def_id]
        );
        assert_eq!(resolved.definition_tokens, sup_v2_tokens);

        // 1. Reject `Dc 641` pinned or multi-token bootstrap documents.
        let pinned_err = trusted_idx
            .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                sh(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID),
                DcShorthand::Long(prov_has_val_id),
                sh_entry,
            ])
            .expect_err("Pinned bootstrap document must be rejected");
        assert!(pinned_err.to_string().contains("unpinned"));
        assert!(
            trusted_idx
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    sh_entry, sh_helper
                ])
                .is_err()
        );
        assert!(
            trusted_idx
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    DcShorthand::Long(sup_v2_def_id)
                ])
                .is_err()
        );

        // 2. Reject unbundled nodes even if they have System-block IDs and forged `Dc 635 = Dc 636` claims.
        let unbundled_idx = SeedGraphIndex::from_nodes(bundled_nodes.clone());
        let unbundled_err = unbundled_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err("Unbundled nodes must not supply bootstrap authority");
        assert!(
            format!("{unbundled_err:#}")
                .contains("authenticated bundled System asset"),
            "Unexpected error: {unbundled_err:#}"
        );

        // 3. Reject extra/unbundled nodes attempting to supersede (`Dc 591`) the bundled supervisor definition.
        let extra_def_id = base_id + 20;
        let extra_has_a_id = base_id + 21;
        let extra_has_val_id = base_id + 22;
        let extra_sup_id = base_id + 23;
        let extra_prov_a = base_id + 24;
        let extra_prov_v = base_id + 25;
        let extra_nodes = vec![
            LedgerNode {
                id: extra_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(extra_has_a_id),
                    DcShorthand::Long(extra_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_sup_id,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(extra_has_a_id),
                    DcShorthand::Long(sup_v2_has_a_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_prov_a,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    DcShorthand::Long(extra_sup_id),
                    sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_prov_v,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(extra_prov_a),
                    sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let mixed_idx = SeedGraphIndex::from_bundled_and_extra_nodes(
            bundled_nodes.clone(),
            extra_nodes,
        )?;
        let poison_err = mixed_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err(
                "Extra unbundled supersession must fail provenance check",
            );
        assert!(
            format!("{poison_err:#}")
                .contains("authenticated bundled System asset"),
            "Unexpected error: {poison_err:#}"
        );

        // 4. Reject bundled nodes whose `Dc 635` provenance is an untrusted source (e.g. Wikidata / Format(999)).
        let mut untrusted_source_nodes = bundled_nodes;
        untrusted_source_nodes.last_mut().unwrap().tokens =
            encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(prov_has_a_id),
                DcShorthand::Format(999),
            );
        let untrusted_idx =
            SeedGraphIndex::from_bundled_nodes(untrusted_source_nodes);
        let untrusted_err = untrusted_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err("Untrusted Dc 635 data source must be rejected");
        assert!(
            format!("{untrusted_err:#}")
                .contains("untrusted Dc 635 data source"),
            "Unexpected error: {untrusted_err:#}"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_query_api_verbatim_reverse_triples_and_pins() -> Result<()> {
        let base = 8_589_990_000u128;
        let val_a = base;
        let has_a = base + 1;
        let has_val_old = base + 2;
        let val_b = base + 3;
        let has_val_new = base + 4;
        let sup_stmt = base + 5;
        let extra_stmt = base + 6;
        let ret_stmt = base + 7;
        let for_each_stmt = base + 8;

        let tok_a = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x41),
            DcShorthand::Short(261),
        ];
        let tok_b = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x42),
            DcShorthand::Short(261),
        ];
        let subj = DcShorthand::Short(901);
        let subj2 = DcShorthand::Short(902);

        let nodes = vec![
            LedgerNode {
                id: val_a,
                tokens: tok_a.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: has_a,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    subj,
                    sh(DC_CANONICAL_NAME),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: has_val_old,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a),
                    DcShorthand::Long(val_a),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: val_b,
                tokens: tok_b.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: has_val_new,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a),
                    DcShorthand::Long(val_b),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(has_val_new),
                    DcShorthand::Long(has_val_old),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    subj,
                    subj2,
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: ret_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(extra_stmt),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: for_each_stmt,
                tokens: crate::graph_ledger::encode_for_each_statement_tokens(
                    sh(DC_IS_STABLE),
                    sh(DC_THIS_ELEMENT),
                    sh(DC_BOOLEAN_TRUE),
                    sh(DC_TYPE_ATOM_DC),
                    &[subj, subj2],
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        // 1. Raw queries bounded at `has_val_old` return only nodes `<= has_val_old`.
        let pin_early = SeedGraphIndex::from_nodes_at_most_recent(
            nodes.clone(),
            has_val_old,
        );
        assert_eq!(
            pin_early.query_raw_node_verbatim(val_a),
            Some(tok_a.as_slice())
        );
        assert_eq!(pin_early.query_raw_node_verbatim(val_b), None);
        assert_eq!(
            pin_early.query_raw_nodes_by_exact_tokens(&tok_a),
            &[val_a]
        );
        assert_eq!(
            pin_early
                .query_raw_nodes_containing_all_tokens(
                    &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                    None,
                    16,
                )
                .into_iter()
                .map(|(id, _)| id)
                .collect::<Vec<_>>(),
            vec![has_val_old]
        );

        // 2. Full raw snapshot retains superseded `has_val_old`, retracted `extra_stmt`,
        //    and their `Dc 591` / `Dc 592` statements without folding, while supporting
        //    `after_id` cursor pagination and `max_pin` bounds.
        let full = SeedGraphIndex::from_nodes(nodes);
        assert!(full.query_raw_node_verbatim(has_val_old).is_some());
        assert!(full.query_raw_node_verbatim(extra_stmt).is_some());
        assert!(full.query_raw_node_verbatim(val_b).is_some());
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens_at(
                &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                None,
                16,
                Some(has_val_old),
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![has_val_old]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                Some(has_val_old),
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![has_val_new]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_SUPERSEDES), DcShorthand::Long(has_val_old)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![sup_stmt]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_RETRACTS), DcShorthand::Long(extra_stmt)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![ret_stmt]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[DcShorthand::Short(638), sh(DC_IS_STABLE)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![for_each_stmt]
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_discover_system_wasm_substitute_targets_on_default_seed_graph()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let targets = sg.discover_system_wasm_substitute_targets()?;
        let short_and_format_subjects: Vec<DcShorthand> = targets
            .iter()
            .map(|t| t.subject)
            .filter(|s| !matches!(s, DcShorthand::Long(_)))
            .collect();
        let long_targets: Vec<&SystemWasmSubstituteTarget> = targets
            .iter()
            .filter(|t| matches!(t.subject, DcShorthand::Long(_)))
            .collect();
        assert_eq!(
            short_and_format_subjects,
            vec![
                DcShorthand::Short(1936),
                DcShorthand::Short(1939),
                DcShorthand::Short(2608),
                DcShorthand::Format(19),
                DcShorthand::Format(1680),
                DcShorthand::Format(1681),
                DcShorthand::Format(1682),
                DcShorthand::Format(1683),
                DcShorthand::Format(1684),
            ]
        );
        assert!(
            long_targets.len() >= 9,
            "Expected universal discovery of runnable Long routines plus computable Dc documents, found {}",
            long_targets.len()
        );
        assert!(
            long_targets.iter().any(|t| {
                t.subject == DcShorthand::Long(8_590_053_886)
                    && t.kind
                        == SystemWasmSubstituteTargetKind::ComputableDcDocument
            }),
            "Expected standalone computable Dc document idiomatic-hello-world (l8590053886) to be auto-discovered from graph"
        );
        for target in &targets {
            assert_eq!(
                target.chunk_prefix,
                substitute_chunk_prefix_for_node_id(target.defining_node_id),
                "Expected chunk_prefix to match defining_node_id {}",
                target.defining_node_id
            );
            assert!(
                target.chunk_prefix.contains('_')
                    && target.chunk_prefix.len() == 11,
                "Expected NNNNN_NNNNN .ctbnodes chunk prefix, got {}",
                target.chunk_prefix
            );
            assert!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                    .contains(&target.defining_node_id)
            );
        }
        assert_eq!(
            targets[0].kind,
            SystemWasmSubstituteTargetKind::SupervisorKernel
        );
        assert_eq!(
            targets[1].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert_eq!(
            targets[2].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert_eq!(
            targets[3].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert!(matches!(
            targets[4].kind,
            SystemWasmSubstituteTargetKind::WasmConverter { .. }
        ));
        assert!(matches!(
            targets[5].kind,
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
        ));

        // Verify arbitrary-node-slice discovery captures both superseded historical revisions and raw .WASM value nodes.
        let base = SYSTEM_REGION_START;
        let wasm_v1 = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x41),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let wasm_v2 = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x42),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let raw_wasm = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x43),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let subj = DcShorthand::Short(1999);
        let slice = vec![
            LedgerNode {
                id: base,
                tokens: wasm_v1,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 1,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    subj,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 2,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 100,
                tokens: wasm_v2,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 101,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base + 100),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 102,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(base + 101),
                    DcShorthand::Long(base + 2),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: base + 205,
                tokens: raw_wasm,
                comment: String::new(),
                created_ns: None,
            },
        ];
        let snaps = discover_graph_wasm_substitute_snapshots(&slice)?;
        assert_eq!(snaps.len(), 3);
        assert_eq!(snaps[0].target.subject, subj);
        assert_eq!(snaps[0].target.chunk_prefix, "85899_34592");
        assert!(!snaps[0].is_head);
        assert_eq!(snaps[1].target.subject, subj);
        assert_eq!(snaps[1].target.chunk_prefix, "85899_34692");
        assert!(snaps[1].is_head);
        assert_eq!(snaps[2].target.subject, DcShorthand::Long(base + 205));
        assert_eq!(snaps[2].target.chunk_prefix, "85899_34792");
        assert!(snaps[2].is_head);

        let inc_snaps = discover_graph_wasm_substitute_snapshots_since(
            &slice,
            Some(snaps[0].pin_node_id),
        )?;
        assert_eq!(inc_snaps.len(), 2);
        assert!(
            inc_snaps
                .iter()
                .all(|s| s.pin_node_id > snaps[0].pin_node_id)
        );
        assert!(
            discover_graph_wasm_substitute_snapshots_since(
                &slice,
                Some(base + 205),
            )?
            .is_empty()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_expand_interned_nodes_expands_comments_identifiers_and_blocks_literals_atoms_cycles()
    -> Result<()> {
        let str_id = SYSTEM_REGION_START;
        let sl_cmt_id = SYSTEM_REGION_START + 1;
        let blk_cmt_id = SYSTEM_REGION_START + 2;
        let ident_id = SYSTEM_REGION_START + 3;
        let cyc_id = SYSTEM_REGION_START + 4;

        let nodes = vec![
            LedgerNode {
                id: str_id,
                tokens: vec![
                    sh(DC_BEGIN_LITERAL),
                    DcShorthand::Unicode(0x61),
                    sh(DC_END_LITERAL),
                ],
                comment: "\"a\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: sl_cmt_id,
                tokens: vec![
                    sh(DC_BEGIN_SINGLE_LINE_COMMENT),
                    DcShorthand::Unicode(0x63),
                    sh(DC_END_SINGLE_LINE_COMMENT),
                ],
                comment: "// c".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: blk_cmt_id,
                tokens: vec![
                    sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE),
                    DcShorthand::Unicode(0x62),
                    sh(DC_END_BLOCK_COMMENT),
                ],
                comment: "/* b */".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: ident_id,
                tokens: vec![
                    sh(DC_BEGIN_IDENTIFIER),
                    DcShorthand::Unicode(0x78),
                    sh(DC_END_IDENTIFIER),
                ],
                comment: "x".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: cyc_id,
                tokens: vec![
                    sh(DC_BEGIN_IDENTIFIER),
                    DcShorthand::Long(cyc_id),
                    sh(DC_END_IDENTIFIER),
                ],
                comment: "cycle".to_string(),
                created_ns: None,
            },
        ];

        let idx = SeedGraphIndex::from_nodes(nodes);
        let input = vec![
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(blk_cmt_id),
            DcShorthand::Long(ident_id),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_EVALUATE_VALUE_AS_ATOM),
            DcShorthand::Long(sl_cmt_id),
            sh(DC_ESCAPE),
            DcShorthand::Long(str_id),
            sh(DC_BEGIN_LITERAL),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_LITERAL),
            DcShorthand::Long(ident_id),
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(str_id),
            sh(DC_END_LITERAL),
            DcShorthand::Long(cyc_id),
        ];

        let expected = vec![
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Unicode(0x63),
            sh(DC_END_SINGLE_LINE_COMMENT),
            sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE),
            DcShorthand::Unicode(0x62),
            sh(DC_END_BLOCK_COMMENT),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x78),
            sh(DC_END_IDENTIFIER),
            sh(DC_TYPE_ATOM_DC),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x78),
            sh(DC_END_IDENTIFIER),
            sh(DC_EVALUATE_VALUE_AS_ATOM),
            DcShorthand::Long(sl_cmt_id),
            sh(DC_ESCAPE),
            DcShorthand::Long(str_id),
            sh(DC_BEGIN_LITERAL),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_LITERAL),
            DcShorthand::Long(ident_id),
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(str_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Long(cyc_id),
            sh(DC_END_IDENTIFIER),
        ];

        assert_eq!(idx.expand_interned_string_nodes(&input), expected);

        // Bare payload nodes shared across `[string]`, comments, and `[identifier]`,
        // plus `Dc 2239 "Quote following Dc as atom"` suppression & idempotence.
        let bare_hello_id = SYSTEM_REGION_START + 10;
        let bare_delim_id = SYSTEM_REGION_START + 11;
        let nodes_bare = vec![
            LedgerNode {
                id: bare_hello_id,
                tokens: vec![
                    DcShorthand::Unicode(0x48),
                    DcShorthand::Unicode(0x69),
                ],
                comment: "\"Hi\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: bare_delim_id,
                tokens: vec![
                    DcShorthand::Unicode(0x61),
                    sh(DC_END_LITERAL),
                    sh(DC_END_IDENTIFIER),
                    DcShorthand::Unicode(0x62),
                ],
                comment: "delim".to_string(),
                created_ns: None,
            },
        ];
        let idx_bare = SeedGraphIndex::from_nodes(nodes_bare);
        let bare_input = vec![
            sh(DC_BEGIN_LITERAL),
            sh(DC_BEGIN_TYPE_DEF),
            DcShorthand::Short(264),
            sh(DC_END_TYPE_DEF),
            DcShorthand::Long(bare_hello_id),
            sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM),
            DcShorthand::Long(bare_hello_id),
            DcShorthand::Long(bare_delim_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Long(bare_delim_id),
            sh(DC_END_IDENTIFIER),
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Long(bare_hello_id),
            sh(DC_END_SINGLE_LINE_COMMENT),
        ];
        let bare_expected = vec![
            sh(DC_BEGIN_LITERAL),
            sh(DC_BEGIN_TYPE_DEF),
            DcShorthand::Short(264),
            sh(DC_END_TYPE_DEF),
            DcShorthand::Unicode(0x48),
            DcShorthand::Unicode(0x69),
            sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM),
            DcShorthand::Long(bare_hello_id),
            DcShorthand::Unicode(0x61),
            sh(DC_ESCAPE),
            sh(DC_END_LITERAL),
            sh(DC_END_IDENTIFIER),
            DcShorthand::Unicode(0x62),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x61),
            sh(DC_END_LITERAL),
            sh(DC_ESCAPE),
            sh(DC_END_IDENTIFIER),
            DcShorthand::Unicode(0x62),
            sh(DC_END_IDENTIFIER),
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Unicode(0x48),
            DcShorthand::Unicode(0x69),
            sh(DC_END_SINGLE_LINE_COMMENT),
        ];
        let once = idx_bare.expand_interned_string_nodes(&bare_input);
        assert_eq!(once, bare_expected);
        assert_eq!(idx_bare.expand_interned_string_nodes(&once), bare_expected);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_seed_graph_reader_recovers_from_corrupted_ctbnbdl_and_value_revisions()
    -> Result<()> {
        let framing = crate::graph_ledger::default_ctbnbdl_framing_dcs();

        let id_old_val = SYSTEM_REGION_START;
        let id_corrupt = SYSTEM_REGION_START + 1;
        let id_new_val = SYSTEM_REGION_START + 2;
        let id_sup_val = SYSTEM_REGION_START + 3;
        let id_junk = SYSTEM_REGION_START + 4;
        let id_cyc_a = SYSTEM_REGION_START + 5;
        let id_cyc_b = SYSTEM_REGION_START + 6;
        let id_sup_ab = SYSTEM_REGION_START + 7;
        let id_sup_ba = SYSTEM_REGION_START + 8;

        let nodes = vec![
            LedgerNode {
                id: id_old_val,
                tokens: encode_string_value_tokens("old_value"),
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_000),
            },
            LedgerNode {
                id: id_corrupt,
                tokens: encode_string_value_tokens("corrupted_middle_section"),
                comment: String::new(),
                created_ns: Some(1_700_000_001_000_000_000),
            },
            LedgerNode {
                id: id_new_val,
                tokens: encode_string_value_tokens("new_value"),
                comment: String::new(),
                created_ns: Some(1_700_000_002_000_000_000),
            },
            // Reader must NOT assume pure-value immutability: even if a graph contains `591` on a value node,
            // it warns and resolves `id_old_val -> id_new_val` cleanly without crashing.
            LedgerNode {
                id: id_sup_val,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(id_new_val),
                    DcShorthand::Long(id_old_val),
                ),
                comment: String::new(),
                created_ns: Some(1_700_000_003_000_000_000),
            },
            // Nonsense / mojibake / dangling references must not crash reader indexing.
            LedgerNode {
                id: id_junk,
                tokens: vec![
                    DcShorthand::Short(4095),
                    DcShorthand::Long(SYSTEM_REGION_END),
                    DcShorthand::Unicode(0xFFFD),
                ],
                comment: String::new(),
                created_ns: None,
            },
            // Even a 2-node supersession cycle must terminate cleanly (`None`) rather than looping.
            LedgerNode {
                id: id_cyc_a,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    DcShorthand::Short(901),
                    DcShorthand::Short(902),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id_cyc_b,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    DcShorthand::Short(901),
                    DcShorthand::Short(903),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id_sup_ab,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(id_cyc_b),
                    DcShorthand::Long(id_cyc_a),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: id_sup_ba,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(id_cyc_a),
                    DcShorthand::Long(id_cyc_b),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        // 1. Even with intact SHA-256 checksums, strict default (`from_ctbnbdl_bytes`, without
        //    `--recover-graph`) MUST error on pure-value supersession or supersession cycles so
        //    inconsistencies cannot go unnoticed.
        let uncorrupted_bundle =
            crate::graph_ledger::encode_nodes_to_ctbnbdl_bytes_with(
                &nodes, framing,
            )?;
        let strict_semantic_err =
            SeedGraphIndex::from_ctbnbdl_bytes(&uncorrupted_bundle)
                .unwrap_err();
        assert!(
            format!("{strict_semantic_err:#}").contains("--recover-graph"),
            "unexpected error: {strict_semantic_err:#}"
        );

        // 2. Flipping bytes inside `id_corrupt`'s section body MUST fail strict default decoding,
        //    and MUST quarantine `id_corrupt` while recovering all valid nodes under `--recover-graph`.
        let mut bundle = uncorrupted_bundle;
        let header_and_n0 =
            crate::graph_ledger::encode_nodes_to_ctbnbdl_bytes_with(
                std::slice::from_ref(&nodes[0]),
                framing,
            )?;
        let corrupt_pos = header_and_n0.len().saturating_add(14);
        bundle[corrupt_pos] ^= 0xAA;

        assert!(SeedGraphIndex::from_ctbnbdl_bytes(&bundle).is_err());

        let (recovered_idx, warnings) =
            SeedGraphIndex::from_ctbnbdl_bytes_resilient(&bundle)?;
        assert!(warnings.len() >= 2);
        assert!(recovered_idx.get_node(id_corrupt).is_none());
        assert_eq!(
            recovered_idx.resolve_latest_node_id(id_old_val),
            Some(id_new_val)
        );
        assert_eq!(recovered_idx.resolve_latest_node_id(id_cyc_a), None);
        assert!(recovered_idx.get_node(id_junk).is_some());
        Ok(())
    }
}
