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
    DC_IS_DETERMINISTIC, DC_IS_INSTANCE_OF, DC_IS_MEMBER_OF, DC_IS_STABLE,
    DC_MANUAL_ENTRY, DC_PATTERN_REPLACEMENT, DC_PREFERRED,
    DC_PROGRAMMATIC_IDENTIFIER, DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_REPLACEMENT,
    DC_RETRACTS, DC_ROUTINE_TEST_SUITE, DC_SEMANTIC_DECOMPOSITION,
    DC_STAGE_L_INTERNAL_ITEM, DC_SUPERSEDES, DC_SYNTAX_RULE, DC_THIS_ELEMENT,
    DC_TYPE_ANY, DC_TYPE_ATOM_DC, DC_TYPE_CONVERSION, DC_TYPE_ROUTINE,
    DC_UNICODE_SCRIPT, DcChar,
};
use crate::sha2::{Digest, Sha256};

use crate::graph_store::{
    ForEachTargetSpan, GraphNode, MAX_NODES_PER_CHUNK, SeedEntityKey,
    chunk_filename_for_node_id, decode_ctbnbdl_bundle,
    decode_ctbnbdl_bundle_resilient, decode_integer_value_tokens,
    decode_string_value_tokens, find_closed_delimited_span,
    format_chunk_bundle_filename, format_chunk_filename,
    parse_chunk_bundle_filename_start_id, parse_for_each_statement_spans,
    parse_statement_tokens, single_valued_property_set,
};
pub use crate::support::seed_graph_reconstruct::ReconstructedNamedType;

mod index_builder;
mod properties_and_wasm;
mod provenance;
mod stagel_queries;
mod substitute_snapshots;
pub use substitute_snapshots::*;
mod wasm_substitutes;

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
    /// Standalone unowned `.WASM` value node (`Dc 1927..Dc 1928`) directly in `GraphNode`.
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
    /// Defining graph value/statement node ID of this revision.
    pub defining_node_id: u128,
    /// How this target should be lowered to an uninstrumented `.wasm` module.
    pub kind: SystemWasmSubstituteTargetKind,
}

/// Vantage-point-agnostic runnable WebAssembly snapshot discovered across all
/// revisions present in an arbitrary [`GraphNode`] slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphWasmSubstituteSnapshot {
    /// Discovered runnable target.
    pub target: SystemWasmSubstituteTarget,
    /// Snapshot watermark node ID at which this exact revision closure is evaluated.
    pub pin_node_id: u128,
    /// Whether this exact revision closure is active at the final node of the input slice.
    pub is_head: bool,
    /// Deterministic SHA-256 hex digest of this target's semantic source + compiler closure.
    pub revision_sha256_hex: String,
    /// Inclusive `[min_pin_node_id, max_pin_node_id]` spans within the input graph slice
    /// during which this exact revision closure is active and untouched by subsequent code edits.
    pub active_pin_spans: Vec<(u128, u128)>,
}

/// Decoupled non-executable metadata attached to a StageL/StageR routine entity
/// (`Dc 2240..2241` decomposition) in a [`SeedGraphIndex`] snapshot.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StagelRoutineGraphMeta {
    /// Whether the routine is exported (`pub` or `pub dc/<shorthand>`) or a direct value node.
    pub is_pub: bool,
    /// Whether `(Dc 2737 "Is a member of", subj, Dc 2006)` marks this item as StageL-internal.
    pub stagel_internal: bool,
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
    /// All loaded `GraphNode`s in ascending ID order.
    pub(crate) nodes: Vec<GraphNode>,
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
    /// or synthetic `GraphNode` slice.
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

pub(crate) fn hash_dc_shorthand_slice_u64(tokens: &[DcShorthand]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    let mut h = FNV_OFFSET;
    for &tok in tokens {
        let (tag, payload): (u64, u128) = match tok {
            DcShorthand::Short(v) => (1, u128::from(v)),
            // Reason for fallback: usize always fits in u128 on all supported targets.
            DcShorthand::Format(v) => (2, u128::try_from(v).unwrap_or(0)),
            DcShorthand::Unicode(v) => (3, u128::from(v)),
            DcShorthand::Long(v) => (4, v),
            DcShorthand::Local(v) => (5, v),
        };
        h = (h ^ tag).wrapping_mul(FNV_PRIME);
        for byte in payload.to_le_bytes() {
            h = (h ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
        }
    }
    h
}

#[derive(Debug, Clone)]
pub(crate) struct RawNodePostingIndex {
    /// 64-bit FNV-1a token-slice hash -> `(representative_node_index, sorted_node_ids)`.
    pub(crate) by_token_hash: HashMap<u64, Box<[(u32, Box<[u128]>)]>>,
    /// Distinct token occurring anywhere in `node.tokens` -> sorted ascending indices into `nodes`.
    pub(crate) by_token: HashMap<DcShorthand, Box<[u32]>>,
}

impl RawNodePostingIndex {
    fn build(nodes: &[GraphNode]) -> Self {
        let mut raw_hash_buckets: HashMap<u64, Vec<(u32, Vec<u128>)>> =
            HashMap::with_capacity(nodes.len());
        let mut raw_by_token: HashMap<DcShorthand, Vec<u32>> = HashMap::new();
        for (idx, node) in nodes.iter().enumerate() {
            let Ok(idx_u32) = u32::try_from(idx) else {
                continue;
            };
            let h = hash_dc_shorthand_slice_u64(&node.tokens);
            let bucket = raw_hash_buckets.entry(h).or_default();
            if let Some((_, ids)) = bucket.iter_mut().find(|(rep_idx, _)| {
                usize::try_from(*rep_idx)
                    .ok()
                    .and_then(|i| nodes.get(i))
                    .is_some_and(|rep| rep.tokens == node.tokens)
            }) {
                ids.push(node.id);
            } else {
                bucket.push((idx_u32, vec![node.id]));
            }
            for &tok in &node.tokens {
                let list = raw_by_token.entry(tok).or_default();
                if list.last().copied() != Some(idx_u32) {
                    list.push(idx_u32);
                }
            }
        }
        let by_token_hash = raw_hash_buckets
            .into_iter()
            .map(|(h, bucket)| {
                let boxed_bucket: Box<[(u32, Box<[u128]>)]> = bucket
                    .into_iter()
                    .map(|(rep_idx, ids)| (rep_idx, ids.into_boxed_slice()))
                    .collect();
                (h, boxed_bucket)
            })
            .collect();
        let by_token = raw_by_token
            .into_iter()
            .map(|(tok, idxs)| (tok, idxs.into_boxed_slice()))
            .collect();
        Self {
            by_token_hash,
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
    nodes: &[GraphNode],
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
                2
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

        let filtered: Vec<GraphNode> = self
            .nodes
            .iter()
            .filter(|node| node.id <= pin_id)
            .cloned()
            .collect();
        let mut index = Self::from_nodes(filtered);
        index.system_block_most_recent_node_id = Some(pin_id);
        if !self.bundled_origin_node_ids.is_empty() {
            index.bundled_origin_node_ids = index
                .nodes
                .iter()
                .map(|node| node.id)
                .filter(|id| self.bundled_origin_node_ids.contains(id))
                .collect();
        }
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

        const MAX_HISTORICAL_ASSET_SG_CACHE_ENTRIES: usize =
            if cfg!(target_pointer_width = "32") {
                2
            } else {
                3
            };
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

        let mut index = if !recover_graph {
            let full_history = Self::shared_with_history()?;
            full_history.verify_complete_history_up_to(most_recent_node_id)?;
            let prefix_end = full_history
                .nodes
                .partition_point(|node| node.id <= most_recent_node_id);
            let prefix = full_history
                .nodes
                .get(..prefix_end)
                .map_or_else(Vec::new, <[GraphNode]>::to_vec);
            Self::from_bundled_nodes_at_most_recent(
                prefix,
                most_recent_node_id,
            )
        } else {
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
            Self::from_active_and_history_nodes_at_most_recent_with_recovery(
                active_most_recent,
                active_nodes,
                history_most_recent,
                history_nodes,
                most_recent_node_id,
                recover_graph,
            )?
        };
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
        active_nodes: Vec<GraphNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<GraphNode>,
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
        active_nodes: Vec<GraphNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<GraphNode>,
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
    ) -> Result<(Option<u128>, Vec<GraphNode>)> {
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
        active_nodes: Vec<GraphNode>,
        history_most_recent: Option<u128>,
        history_nodes: Vec<GraphNode>,
    ) -> Result<(Option<u128>, Vec<GraphNode>)> {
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
    ) -> Result<(Option<u128>, Vec<GraphNode>)> {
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

        let mut all_nodes: Vec<GraphNode> = Vec::new();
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

    /// Builds a `SeedGraphIndex` from an ordered list of `GraphNode`s using the default
    /// single-valued property set.
    #[must_use]
    pub fn from_nodes(nodes: Vec<GraphNode>) -> Self {
        let single_props = single_valued_property_set();
        Self::from_nodes_with_single_props(nodes, &single_props)
    }

    /// Builds a `SeedGraphIndex` from an ordered list of host-authenticated bundled `GraphNode`s
    /// (loaded from `ctoolbox.rsrc` / `system_graph_history.rsrc`), marking all supplied System-region
    /// nodes as having authenticated bundled origin.
    #[must_use]
    pub fn from_bundled_nodes(nodes: Vec<GraphNode>) -> Self {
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
    /// host-authenticated bundled `GraphNode`s without marking `from_asset_bundle`.
    #[must_use]
    pub fn from_bundled_nodes_at_most_recent(
        nodes: Vec<GraphNode>,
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
    ) -> Result<Vec<GraphNode>> {
        fn read_dir_bundles(
            dir: &Path,
            require_non_empty: bool,
            recover_graph: bool,
        ) -> Result<(Option<u128>, Vec<GraphNode>)> {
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
            let mut all_nodes: Vec<GraphNode> = Vec::new();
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
        bundled_nodes: Vec<GraphNode>,
        extra_nodes: Vec<GraphNode>,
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
        nodes: Vec<GraphNode>,
        most_recent_node_id: u128,
    ) -> Self {
        let filtered: Vec<GraphNode> = nodes
            .into_iter()
            .filter(|node| node.id <= most_recent_node_id)
            .collect();
        let mut index = Self::from_nodes(filtered);
        index.system_block_most_recent_node_id = Some(most_recent_node_id);
        index
    }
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
    use crate::graph_store::{
        encode_integer_value_tokens, encode_nodes_to_ctbnbdl_bytes,
        encode_statement_tokens, encode_string_value_tokens,
        update_graph_in_memory,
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
    fn test_seed_graph_reader_recovers_from_corrupted_ctbnbdl_and_value_revisions()
    -> Result<()> {
        let framing = crate::graph_store::default_ctbnbdl_framing_dcs();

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
            GraphNode {
                id: id_old_val,
                tokens: encode_string_value_tokens("old_value"),
                comment: String::new(),
                created_ns: Some(1_700_000_000_000_000_000),
            },
            GraphNode {
                id: id_corrupt,
                tokens: encode_string_value_tokens("corrupted_middle_section"),
                comment: String::new(),
                created_ns: Some(1_700_000_001_000_000_000),
            },
            GraphNode {
                id: id_new_val,
                tokens: encode_string_value_tokens("new_value"),
                comment: String::new(),
                created_ns: Some(1_700_000_002_000_000_000),
            },
            // Reader must NOT assume pure-value immutability: even if a graph contains `591` on a value node,
            // it warns and resolves `id_old_val -> id_new_val` cleanly without crashing.
            GraphNode {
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
            GraphNode {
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
            GraphNode {
                id: id_cyc_a,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    DcShorthand::Short(901),
                    DcShorthand::Short(902),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: id_cyc_b,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    DcShorthand::Short(901),
                    DcShorthand::Short(903),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: id_sup_ab,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(id_cyc_b),
                    DcShorthand::Long(id_cyc_a),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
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
            crate::graph_store::encode_nodes_to_ctbnbdl_bytes_with(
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
            crate::graph_store::encode_nodes_to_ctbnbdl_bytes_with(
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
