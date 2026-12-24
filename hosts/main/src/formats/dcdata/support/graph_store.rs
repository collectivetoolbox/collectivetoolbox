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

//! System-block graph compiler and append-only 100-node chunk store.
//!
//! Translates the Document Character and Format CSV database into immutable
//! 3-token statement triples, seed classification entities, and deduplicated
//! value nodes in the System block (`8589934592..=12884901887`), persisted as
//! 100-node chunk files in `assets/data/graph/85899_34592.ctbnodes`, etc.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use ctb_storage_minimal::shorthand::DcShorthand;
use ctb_utilities::format_id::{
    DC_APPLE_OS_TYPE, DC_COLLECTIVE_TOOLBOX, DC_FILE_EXTENSION, DC_INTEGER,
    DC_LINE_ENDING_CR, DC_LINE_ENDING_CR_LF, DC_LINE_ENDING_LF,
    DC_LINE_ENDING_LF_CR, DC_LINE_ENDING_NL, DC_LINE_ENDING_RS, DC_MEDIA_TYPE,
    DC_NS_SINCE_EPOCH, DC_SHA256, DC_UNICODE, DC_UNIFORM_TYPE_IDENTIFIER,
};

pub use crate::ctbnbdl::{
    BundleFormatVersion, CREATED_NS_COMMENT_PREFIX, CTBNBDL_BOOTSTRAP_MARKDOWN,
    CTBNBDL_MAGIC, CTBNBDL_MAGIC_V1, CTBNBDL_MAGIC_V2, CTBNBDL_MAGIC_V3,
    CTBNBDL_SYSTEM_GENESIS_V3_SHA256, CTBNBDL_V4_START_NODE_ID,
    CompiledGraphBundleSets, CtbnbdlFramingDcs,
    DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DCMM_HEADER, DCMM_HEADER_V1,
    DCMM_HEADER_V2, DecodedBundleNode, DurableTransactionOutcome, FaultInjectionPoint,
    ForEachTargetSpan, GRAPH_CHECKSUMS_REL_PATH, GRAPH_JOURNAL_REL_PATH,
    GraphNode, GraphReadGuard, MAX_BYTES_PER_BUNDLE, MAX_NODES_PER_BUNDLE,
    MAX_NODES_PER_CHUNK, PlannedGraphItem, PreEncodedNodeSection,
    TransactionManifest, checksums_dir_for_bundles_dir,
    checksums_dir_for_graph_dir, chunk_filename_for_node_id,
    compile_ctbnodes_dir_to_ctbnbdl,
    compile_ctbnodes_dir_to_ctbnbdl_with_limits,
    compile_ctbnodes_file_to_ctbnbdl_bytes,
    compile_inactive_ctbnodes_dir_to_ctbnbdl,
    compile_inactive_ctbnodes_dir_to_ctbnbdl_with_limits,
    compute_nodes_slice_graph_sha256, consume_atom_dc_with,
    current_unix_timestamp_ns, decode_ctbnbdl_bundle_resilient_with,
    decode_ctbnbdl_bundle_with, decode_ctbnbdl_bundle_with_digests,
    decode_nodes_from_ctbnbdl_bytes_with,
    encode_all_graph_bundle_sets_with_limits,
    encode_for_each_statement_spans_with,
    encode_for_each_statement_tokens_with,
    encode_node_definition_dcmm2_bytes_with,
    encode_node_definition_dcmm2_bytes_with_prev,
    encode_node_definition_tokens_with,
    encode_nodes_to_ctbnbdl_bundles_with_limits,
    encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent,
    encode_nodes_to_ctbnbdl_bytes_with, ensure_graph_journal_clean,
    execute_durable_graph_transaction_with_planner,
    format_checksum_chunk_filename, format_checksum_chunk_rel_path,
    format_chunk_bundle_filename, format_chunk_filename, format_ctbnodes_lines,
    format_node_checksum_lines, inspect_graph_journal,
    is_relationship_verb_with, list_checksum_chunk_files, list_chunk_files,
    load_graph_nodes_from_dir, load_graph_nodes_from_file,
    load_graph_nodes_from_str, load_node_checksums_from_dir,
    load_node_checksums_from_str, parse_checksum_chunk_filename_start_id,
    parse_chunk_bundle_filename_start_id, parse_chunk_filename_start_id,
    parse_for_each_statement_spans_with, parse_for_each_statement_tokens_with,
    parse_node_checksum_line, parse_statement_tokens_with,
    partition_active_and_inactive_nodes_with, pre_encode_chained_node_sections,
    push_atom_dc_with, resolve_ctbnbdl_framing_dcs_from_nodes,
    sanitize_comment, sha256_bytes_hex, sync_highwater_shadow_graphs,
    verify_nodes_append_only_against_baseline, verify_repo_graph_append_only,
    write_chunk_file_append_only, write_graph_nodes_to_dir,
    write_node_checksums_to_dir,
};

pub mod inbox;
pub use inbox::*;
pub(crate) mod write_state;
use write_state::{DuplicatePolicy, SystemGraphWriteState};

mod builder_interning;
mod builder_reconcile;
mod compile_desired;
pub use compile_desired::*;
mod repo_licenses;
mod repo_sync;
pub use repo_sync::*;

use crate::dc::{
    DC_ANNOTATION, DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_ASSOCIATIVITY_GROUP,
    DC_BEGIN_BLOCK_COMMENT, DC_BEGIN_BLOCK_COMMENT_NEW_LINE,
    DC_BEGIN_CHECKSUMMED_SECTION, DC_BEGIN_GRAPH_NODE_DEFINITION,
    DC_BEGIN_IDENTIFIER, DC_BEGIN_LIST, DC_BEGIN_LITERAL, DC_BEGIN_NUMBER,
    DC_BEGIN_PARAMETER, DC_BEGIN_ROUTINE, DC_BEGIN_SINGLE_LINE_COMMENT,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BEGIN_TIME_MOMENT,
    DC_BEGIN_TYPE_DEF, DC_BIDIRECTIONAL_CLASS, DC_BOOLEAN_TRUE,
    DC_CANONICAL_COMBINING_CLASS, DC_CANONICAL_DECOMPOSITION,
    DC_CANONICAL_NAME, DC_CASE_MAPPING_PARTNER, DC_CHARACTER_GENERAL_CATEGORY,
    DC_CHARACTER_SCRIPT, DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE,
    DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE,
    DC_COMPATIBILITY_DECOMPOSITION, DC_CROSS_REFERENCE, DC_DATA_BYTE_LENGTH,
    DC_DATA_FORMAT_DESCRIPTION, DC_DC_FORMAT_EXPORT_SUPPORT,
    DC_DC_FORMAT_IMPORT_SUPPORT, DC_DC_FORMAT_TEST_COVERAGE,
    DC_DC_FORMAT_VARIATION_NICKNAME, DC_DC_GENERAL_CATEGORY,
    DC_DEFAULT_FORMAT_VARIANT, DC_DESCRIPTION,
    DC_DISTRIBUTE_STATEMENT_OVER_EACH, DC_ENCLOSING_DOCUMENT,
    DC_END_ASSOCIATIVITY_GROUP, DC_END_BLOCK_COMMENT,
    DC_END_CHECKSUMMED_SECTION, DC_END_GRAPH_NODE_DEFINITION,
    DC_END_IDENTIFIER, DC_END_LIST, DC_END_LITERAL, DC_END_NUMBER,
    DC_END_ROUTINE, DC_END_SINGLE_LINE_COMMENT, DC_END_TIME_MOMENT,
    DC_ENTITY_TYPE, DC_EQUIVALENT_REPRESENTATIONS, DC_ESCAPE,
    DC_EVALUATE_VALUE_AS_ATOM, DC_EXCLUSIVE_RANGE_ENDPOINT, DC_FORMAL_ALIAS,
    DC_FORMAT_VARIATION_ASPECT,
    DC_GENERAL_FORMAT_EXPORT_SUPPORT, DC_GENERAL_FORMAT_IMPORT_SUPPORT,
    DC_GENERAL_FORMAT_TEST_COVERAGE, DC_HAS_A, DC_HAS_VALUE,
    DC_IMPLEMENTATION_SUPPORT_LEVEL, DC_IN_CONTEXT_OF, DC_INFORMAL_ALIAS,
    DC_IS_ASSOCIATED_WITH, DC_IS_BASED_ON, DC_IS_CLOSING_DELIMITER_FOR,
    DC_IS_DEPRECATED, DC_IS_DETERMINISTIC, DC_IS_INSTANCE_OF,
    DC_IS_LICENSE_TEXT_OF, DC_IS_LICENSED_UNDER, DC_IS_MEMBER_OF,
    DC_IS_STABLE, DC_IS_SUBTYPE_OF, DC_LANG_ASSIGN,
    DC_LIST_ELEMENT_SEPARATOR, DC_MAGIC_SIGNATURE, DC_MANUAL_ENTRY,
    DC_NEGATED_PATTERN, DC_NEGATIVE, DC_NICKNAME, DC_OPTIONAL_ABSENT,
    DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS, DC_PATTERN_ALTERNATION,
    DC_PATTERN_CAPTURE, DC_PATTERN_REPETITION,
    DC_PATTERN_REPLACEMENT, DC_PREFERRED, DC_PREVIOUS_SECTION_DIGEST,
    DC_PROGRAMMATIC_IDENTIFIER,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_RANGE, DC_REFERENCE_BOUND_VALUE,
    DC_REFERENCE_NAMED_OBJECT, DC_REPLACEMENT, DC_RETRACTS,
    DC_ROUTINE_INVOCATION, DC_ROUTINE_TEST_SUITE, DC_SECTION_DIGEST,
    DC_SECTION_TIMESTAMP_NODE_CREATION_TIME, DC_SELF_REFERENCE,
    DC_SEMANTIC_DECOMPOSITION, DC_START_ENCAPSULATION_BINARY,
    DC_START_ENCAPSULATION_UTF8, DC_SUBPATTERN_MATCH, DC_SUPERSEDES,
    DC_SUPPORT_COMPLETE, DC_SUPPORT_LOSSLESS_ROUNDTRIP,
    DC_SUPPORT_LOSSLESS_STRICT_VALIDATION, DC_SUPPORT_NOT_APPLICABLE,
    DC_SUPPORT_PARTIAL, DC_SUPPORT_WORK_IN_PROGRESS, DC_SYNTAX_RULE,
    DC_THIS_ELEMENT, DC_TYPE_ATOM_DC, DC_TYPE_NUMBER, DC_TYPE_ROUTINE,
    DC_TYPE_STRING, DC_TYPE_UNION, DC_UNICODE_SCRIPT, DC_VALUE_RANGE, DcChar,
};
use crate::dc_def::DcDefn;
use crate::dc_number_minimal::u128_to_dc_number_chars;
use crate::format_spec::{
    DcToken, FormatExpr, encode_dc_stream, parse_format_expr,
};
use crate::report::ValidationReport;
use crate::shared::SupportLevel;
pub use crate::syntax::ast::NumericBoundValue;
use crate::syntax::ast::{
    ActionArg, CharTarget, DcSyntaxRule, NumberSubtypeConstraint, Quantifier,
    SubtypeConstraint, SyntaxAction, SyntaxElement, SyntaxPattern, SyntaxTerm,
};
use crate::syntax::parse_dc_syntax;

/// Converts a canonical `DcChar` constant into its `DcShorthand` representation.
#[must_use]
fn sh(dc: DcChar) -> DcShorthand {
    DcShorthand::from_global_id(dc.to_u128())
}

/// Returns the canonical `.ctbnbdl` framing Document Characters from `ctb_formats_dcdata::dc`.
#[must_use]
pub fn default_ctbnbdl_framing_dcs() -> CtbnbdlFramingDcs {
    static DEFAULT_FRAMING: std::sync::LazyLock<CtbnbdlFramingDcs> =
        std::sync::LazyLock::new(|| CtbnbdlFramingDcs {
            begin_node: sh(DC_BEGIN_GRAPH_NODE_DEFINITION),
            end_node: sh(DC_END_GRAPH_NODE_DEFINITION),
            begin_checksummed_section: sh(DC_BEGIN_CHECKSUMMED_SECTION),
            end_checksummed_section: sh(DC_END_CHECKSUMMED_SECTION),
            section_digest: sh(DC_SECTION_DIGEST),
            previous_section_digest: Some(sh(DC_PREVIOUS_SECTION_DIGEST)),
            begin_time_moment: sh(DC_BEGIN_TIME_MOMENT),
            end_time_moment: sh(DC_END_TIME_MOMENT),
            section_node_creation_time: Some(sh(
                DC_SECTION_TIMESTAMP_NODE_CREATION_TIME,
            )),
            ns_since_epoch_format: sh(DC_NS_SINCE_EPOCH),
            sha256_format: sh(DC_SHA256),
            escape: sh(DC_ESCAPE),
            evaluate_as_atom: sh(DC_EVALUATE_VALUE_AS_ATOM),
            has_a: sh(DC_HAS_A),
            has_value: sh(DC_HAS_VALUE),
            preferred: sh(DC_PREFERRED),
            supersedes: sh(DC_SUPERSEDES),
            retracts: sh(DC_RETRACTS),
            enclosing_document: sh(DC_ENCLOSING_DOCUMENT),
            is_instance_of: sh(DC_IS_INSTANCE_OF),
            is_subtype_of: sh(DC_IS_SUBTYPE_OF),
            is_based_on: sh(DC_IS_BASED_ON),
            is_deprecated: sh(DC_IS_DEPRECATED),
            is_closing_delimiter_for: sh(DC_IS_CLOSING_DELIMITER_FOR),
            is_associated_with: sh(DC_IS_ASSOCIATED_WITH),
            is_deterministic: Some(sh(DC_IS_DETERMINISTIC)),
            is_member_of: Some(sh(DC_IS_MEMBER_OF)),
            is_license_text_of: Some(sh(DC_IS_LICENSE_TEXT_OF)),
            is_licensed_under: Some(sh(DC_IS_LICENSED_UNDER)),
        });
    *DEFAULT_FRAMING
}

/// Partitions `nodes` into `(active_nodes, inactive_nodes)` using [`default_ctbnbdl_framing_dcs`].
#[must_use]
pub fn partition_active_and_inactive_nodes(
    nodes: &[GraphNode],
) -> (Vec<GraphNode>, Vec<GraphNode>) {
    partition_active_and_inactive_nodes_with(
        nodes,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Statistics returned by a graph update operation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GraphUpdateStats {
    /// Total nodes in the graph after the update.
    pub total_nodes: usize,
    /// Number of new nodes appended during this run.
    pub nodes_appended: usize,
    /// Number of `591` (`Supersedes`) revision nodes appended during this run.
    pub nodes_superseded: usize,
    /// Number of `592` (`Retracts`) retraction nodes appended during this run.
    pub nodes_retracted: usize,
    /// Number of `.ctbnodes` chunk files written or updated on disk.
    pub files_written: usize,
}

/// Seed entity key identifying a classification entity in the System block.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SeedEntityKey {
    /// Unicode bidirectional class (`BN`, `L`, `R`, etc.).
    BidiClass(String),
    /// Unicode or Dc general category (`!Cx`, `Po`, `Ll`, etc.).
    GeneralCategory(String),
    /// Dc or Unicode script (`.Semantic`, `.Symbols`, `Latin`, etc.).
    Script(String),
    /// Named syntax construct (`number`, `string`, `value`, `atom_dc`, etc.).
    NamedConstruct(String),
    /// Unicode standard version instance (`Unicode-17.0.0`, etc., based on `f7` `Unicode`).
    UnicodeVersion(String),
}

impl SeedEntityKey {
    fn class_dc(&self) -> DcChar {
        match self {
            Self::BidiClass(_) => DC_BIDIRECTIONAL_CLASS,
            Self::GeneralCategory(code) => {
                if code == "!Cx" {
                    DC_DC_GENERAL_CATEGORY
                } else {
                    DC_CHARACTER_GENERAL_CATEGORY
                }
            }
            Self::Script(name) => {
                if name.starts_with('.') {
                    DC_CHARACTER_SCRIPT
                } else {
                    DC_UNICODE_SCRIPT
                }
            }
            Self::NamedConstruct(_) => DC_ENTITY_TYPE,
            Self::UnicodeVersion(_) => DC_UNICODE,
        }
    }

    fn label_prop_dc(&self) -> DcChar {
        match self {
            Self::BidiClass(_)
            | Self::GeneralCategory(_)
            | Self::UnicodeVersion(_) => DC_PROGRAMMATIC_IDENTIFIER,
            Self::Script(_) | Self::NamedConstruct(_) => DC_CANONICAL_NAME,
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::BidiClass(s)
            | Self::GeneralCategory(s)
            | Self::Script(s)
            | Self::NamedConstruct(s)
            | Self::UnicodeVersion(s) => s.as_str(),
        }
    }

    fn comment(&self) -> String {
        match self {
            Self::BidiClass(code) => format!("Bidi class {code}"),
            Self::GeneralCategory(code) => format!("General category {code}"),
            Self::Script(name) => format!("Script {name}"),
            Self::NamedConstruct(name) => {
                format!("Named syntax construct {name}")
            }
            Self::UnicodeVersion(ident) => {
                format!("Unicode standard version {ident}")
            }
        }
    }
}

/// Desired compilation state derived from the CSV dataset and staged `.sl3` modules.
#[derive(Debug, Default)]
pub(crate) struct DesiredDatasetState {
    /// Ordered seed entities to ensure exist in the graph.
    pub(crate) seed_entities: BTreeSet<SeedEntityKey>,
    /// Pre-allocated System-block entity nodes (`586 615 <class_tok>`), such as StageL
    /// top-level routines and constants (`entity_id -> (class_spec, label)`).
    pub(crate) allocated_entities: BTreeMap<u128, (ValueSpec, String)>,
    /// Named syntax construct rules keyed by construct name.
    pub(crate) named_construct_rules: BTreeMap<String, (SyntaxPattern, String)>,
    /// Named syntax construct descriptions (`Dc 573`) keyed by construct name.
    pub(crate) named_construct_descriptions: BTreeMap<String, String>,
    /// Single-valued properties: `(subject, prop_token) -> (value_spec, comment)`.
    pub(crate) single_properties:
        BTreeMap<(DcShorthand, DcShorthand), (ValueSpec, String)>,
    /// `Dc 646 "In context of"` qualifiers attached to a single-valued property's `584` (`Has a`) statement node:
    /// `((subject, prop_token), context_spec) -> comment`.
    pub(crate) single_property_contexts:
        BTreeMap<((DcShorthand, DcShorthand), ValueSpec), String>,
    /// Multi-valued properties: `(subject, prop_token, value_spec) -> comment`.
    pub(crate) multi_properties:
        BTreeMap<(DcShorthand, DcShorthand, ValueSpec), String>,
    /// Multi-valued property entries qualified with `Dc 570` (`Preferred`) as the primary choice:
    /// `(subject, prop_token, value_spec)`.
    pub(crate) preferred_multi_properties:
        BTreeSet<(DcShorthand, DcShorthand, ValueSpec)>,
    /// Single-valued property qualifiers attached to a multi-valued property's `584` (`Has a`) statement node:
    /// `((subject, prop_token, value_spec), qual_prop_token) -> (qual_value_spec, comment)`.
    pub(crate) multi_property_single_qualifiers: BTreeMap<
        ((DcShorthand, DcShorthand, ValueSpec), DcShorthand),
        (ValueSpec, String),
    >,
    /// `Dc 646 "In context of"` qualifiers attached to a multi-valued property's `584` (`Has a`) statement node:
    /// `((subject, prop_token, value_spec), context_spec) -> comment`.
    pub(crate) multi_property_contexts:
        BTreeMap<((DcShorthand, DcShorthand, ValueSpec), ValueSpec), String>,
    /// Preferred replacements (`<prefer>`): `(subject, value_spec) -> comment`.
    pub(crate) preferred_replacements:
        BTreeMap<(DcShorthand, ValueSpec), String>,
    /// Direct 3-token binary statements: `(verb, subject, object_spec) -> comment`.
    pub(crate) direct_statements:
        BTreeMap<(DcShorthand, DcShorthand, ValueSpec), String>,
    /// Direct 3-token binary statements whose subject is a resolved `ValueSpec`
    /// (such as a System-block `LicenseRef-*` license-text node):
    /// `(verb, subject_spec, object_spec) -> comment`.
    pub(crate) value_direct_statements:
        BTreeMap<(DcShorthand, ValueSpec, ValueSpec), String>,
    /// Direct `Dc 638 "Distribute statement over each element"` statements:
    /// `(inner_verb, inner_subj, inner_obj_spec, list_type, target_spans) -> (context_specs, comment)`.
    pub(crate) for_each_statements: BTreeMap<
        (
            DcShorthand,
            DcShorthand,
            ValueSpec,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        ),
        (Vec<ValueSpec>, String),
    >,
    /// Subjects whose `Dc 574 "Programmatic identifier"` is marked `@stable_ident()` in the context of `f649` (`Collective Toolbox`).
    pub(crate) stable_programmatic_identifiers: BTreeSet<DcShorthand>,
    /// Maps `@stable_ident()` programmatic identifier strings (e.g. `"Integer"`, `"Natural0"`, `"Natural1"`) to their `DcShorthand`.
    pub(crate) stable_ident_to_shorthand: HashMap<String, DcShorthand>,
    /// Maps `@vary_as` nicknames (e.g. `"radix"`, `"encoding"`) to their `.Formats:format_variant` Dc shorthand.
    pub(crate) vary_as_to_format_variant: HashMap<String, DcShorthand>,
}

/// Specification of a value or target referenced in a statement.
#[derive(Debug, Clone)]
pub(crate) enum ValueSpec {
    /// Direct reference to an existing Dc/Format/Unicode shorthand.
    Direct(DcShorthand),
    /// Reference to a seed classification entity node.
    SeedEntity(SeedEntityKey),
    /// Deduplicated value node with the given token sequence and comment.
    ValueNode {
        tokens: Vec<DcShorthand>,
        comment: String,
    },
    /// Deferred `.Semantic:Pattern` rule value node (resolved once seed entities are assigned).
    PatternNode {
        rule: Box<DcSyntaxRule>,
        comment: String,
    },
    /// Deferred `FormatExpr` value node (resolved once seed entities are assigned).
    FormatExprNode {
        expr: Box<FormatExpr>,
        raw_comment: String,
    },
}

impl ValueSpec {
    fn sort_key(&self) -> (u8, String, &[DcShorthand]) {
        match self {
            Self::Direct(shorthand) => (0, shorthand.to_string(), &[]),
            Self::SeedEntity(key) => (1, key.comment(), &[]),
            Self::ValueNode { tokens, comment } => (2, comment.clone(), tokens),
            Self::PatternNode { rule, comment } => {
                (3, format!("{}|{comment}", rule.raw), &[])
            }
            Self::FormatExprNode { raw_comment, .. } => {
                (4, raw_comment.clone(), &[])
            }
        }
    }
}

impl PartialEq for ValueSpec {
    fn eq(&self, other: &Self) -> bool {
        self.sort_key() == other.sort_key()
    }
}

impl Eq for ValueSpec {}

impl PartialOrd for ValueSpec {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ValueSpec {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
}

impl std::hash::Hash for ValueSpec {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.sort_key().hash(state);
    }
}

/// Encodes aUTF-8 string into the canonical string value node token sequence
/// (`<u<hex> tokens...>`).
#[must_use]
pub fn encode_string_value_tokens(text: &str) -> Vec<DcShorthand> {
    text.chars()
        .map(|ch| DcShorthand::Unicode(u32::from(ch)))
        .collect()
}

/// Finds the matching unescaped `close` index for a delimited Dc span
/// opened at `start`, honoring `escape` pairs (`Dc 255 <next>`).
#[must_use]
pub(crate) fn find_closed_delimited_span(
    tokens: &[DcShorthand],
    start: usize,
    close: DcShorthand,
    escape: DcShorthand,
) -> Option<usize> {
    let mut cur = start.saturating_add(1);
    while let Some(&tok) = tokens.get(cur) {
        if tok == escape {
            let next_after_escape = cur.saturating_add(2);
            if next_after_escape > tokens.len() {
                return None;
            }
            cur = next_after_escape;
            continue;
        }
        if tok == close {
            return Some(cur);
        }
        cur = cur.saturating_add(1);
    }
    None
}

/// Decodes a canonical string value node token sequence back into a `String`, if it matches.
#[must_use]
pub fn decode_string_value_tokens(tokens: &[DcShorthand]) -> Option<String> {
    let mut out = String::with_capacity(tokens.len());
    for tok in tokens {
        let DcShorthand::Unicode(cp) = *tok else {
            return None;
        };
        let ch = char::from_u32(cp)?;
        out.push(ch);
    }
    Some(out)
}

/// Encodes an unsigned integer into the canonical base64 integer value node token sequence:
/// `6 f199 <base64 digit Dcs 127..=190...> 7`.
#[must_use]
pub fn encode_integer_value_tokens(value: u128) -> Vec<DcShorthand> {
    u128_to_dc_number_chars(value).into_iter().map(sh).collect()
}

/// Decodes a canonical base64 integer value node token sequence (`6 f199 <base64 digits> 7`)
/// back into a `u128` (supporting both normalized `6 f199 .. 7` and legacy `6 f199 6 f199 .. 7 7`).
#[must_use]
pub fn decode_integer_value_tokens(tokens: &[DcShorthand]) -> Option<u128> {
    if tokens.len() < 4 {
        return None;
    }
    if tokens.first() != Some(&sh(DC_BEGIN_NUMBER))
        || tokens.get(1) != Some(&sh(DC_INTEGER))
        || tokens.last() != Some(&sh(DC_END_NUMBER))
    {
        return None;
    }
    let mut digit_slice = tokens.get(2..tokens.len().saturating_sub(1))?;
    if digit_slice.first() == Some(&sh(DC_BEGIN_NUMBER))
        && digit_slice.get(1) == Some(&sh(DC_INTEGER))
        && digit_slice.last() == Some(&sh(DC_END_NUMBER))
    {
        digit_slice =
            digit_slice.get(2..digit_slice.len().saturating_sub(1))?;
    }
    if digit_slice.is_empty() {
        return None;
    }
    let base64_start_short = crate::dc::DC_BASE64_START.to_short_dc()?;
    let mut val: u128 = 0;
    for &tok in digit_slice {
        let DcShorthand::Short(short_id) = tok else {
            return None;
        };
        let short_u32 = u32::try_from(short_id).ok()?;
        let offset = short_u32.checked_sub(base64_start_short)?;
        if offset >= 64 {
            return None;
        }
        val = val.checked_mul(64)?.checked_add(u128::from(offset))?;
    }
    Some(val)
}

impl NumericBoundValue {
    /// Encodes this bound into a canonical `Dc 6 "Begin number" f199 ... Dc 7 "End number"` token sequence.
    #[must_use]
    pub fn encode_tokens(self) -> Vec<DcShorthand> {
        match self {
            Self::Unsigned(val) => encode_integer_value_tokens(val),
            Self::Negative(abs_val) => {
                let mut toks = encode_integer_value_tokens(abs_val);
                toks.insert(2, sh(DC_NEGATIVE));
                toks
            }
            Self::TwoPow128 => {
                // 2^128 = 4 * 64^21 -> Base64 digit 4 (Short 131) followed by twenty-one 0 digits (Short 127).
                let mut toks = Vec::with_capacity(25);
                toks.push(sh(DC_BEGIN_NUMBER));
                toks.push(sh(DC_INTEGER));
                toks.push(DcShorthand::Short(131));
                for _ in 0..21 {
                    toks.push(DcShorthand::Short(127));
                }
                toks.push(sh(DC_END_NUMBER));
                toks
            }
        }
    }

    /// Decodes a canonical `Dc 6 "Begin number" f199 ... Dc 7 "End number"` token sequence into a `NumericBoundValue`.
    #[must_use]
    pub fn decode_tokens(tokens: &[DcShorthand]) -> Option<Self> {
        if let Some(val) = decode_integer_value_tokens(tokens) {
            return Some(Self::Unsigned(val));
        }
        if tokens.len() >= 5
            && tokens.first() == Some(&sh(DC_BEGIN_NUMBER))
            && tokens.get(1) == Some(&sh(DC_INTEGER))
            && tokens.get(2) == Some(&sh(DC_NEGATIVE))
            && tokens.last() == Some(&sh(DC_END_NUMBER))
        {
            let mut unsigned_tokens =
                Vec::with_capacity(tokens.len().saturating_sub(1));
            unsigned_tokens.push(sh(DC_BEGIN_NUMBER));
            unsigned_tokens.push(sh(DC_INTEGER));
            if let Some(rest) = tokens.get(3..) {
                unsigned_tokens.extend_from_slice(rest);
            }
            if let Some(abs_val) = decode_integer_value_tokens(&unsigned_tokens)
            {
                return Some(Self::Negative(abs_val));
            }
        }
        if tokens.len() == 25
            && tokens.first() == Some(&sh(DC_BEGIN_NUMBER))
            && tokens.get(1) == Some(&sh(DC_INTEGER))
            && tokens.get(2) == Some(&DcShorthand::Short(131))
            && tokens.last() == Some(&sh(DC_END_NUMBER))
            && tokens.get(3..24).is_some_and(|s| {
                s.iter().all(|&t| t == DcShorthand::Short(127))
            })
        {
            return Some(Self::TwoPow128);
        }
        None
    }
}

fn as_printable_ascii(tok: DcShorthand) -> Option<char> {
    if let DcShorthand::Unicode(cp) = tok {
        if (0x20..=0x7E).contains(&cp) {
            return char::from_u32(cp);
        }
    }
    None
}

fn format_string_summary(text: &str) -> String {
    format!("{text:?}")
}

pub(crate) fn make_string_value_spec(text: &str) -> ValueSpec {
    ValueSpec::ValueNode {
        tokens: encode_string_value_tokens(text),
        comment: format_string_summary(text),
    }
}

fn make_integer_value_spec(value: u128) -> ValueSpec {
    ValueSpec::ValueNode {
        tokens: encode_integer_value_tokens(value),
        comment: value.to_string(),
    }
}

fn build_initial_token_labels(
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
) -> HashMap<DcShorthand, String> {
    let mut map = HashMap::with_capacity(
        dc_defns.len().saturating_add(format_defns.len()),
    );
    for defn in dc_defns.iter().chain(format_defns.iter()) {
        if !defn.name.is_empty() {
            map.insert(
                DcShorthand::from_global_id(defn.dc_id),
                defn.name.clone(),
            );
        }
    }
    // Ensure semantic relationship/pattern Dcs have labels even in small unit test fixtures
    let builtins: &[(DcChar, &str)] = &[
        (DC_RANGE, "!Range (deprecated)"),
        (DC_BEGIN_NUMBER, "Begin number"),
        (DC_END_NUMBER, "End number"),
        (DC_NEGATIVE, "Negative"),
        (DC_INTEGER, "Integer number"),
        (DC_REFERENCE_NAMED_OBJECT, "Reference named object"),
        (DC_TYPE_NUMBER, "Built-in type identifier: Number"),
        (DC_ROUTINE_INVOCATION, "Routine invocation"),
        (DC_TYPE_ROUTINE, "Built-in type identifier: Routine"),
        (DC_BEGIN_ASSOCIATIVITY_GROUP, "Begin associativity group"),
        (DC_END_ASSOCIATIVITY_GROUP, "End associativity group"),
        (DC_TYPE_UNION, "Type union"),
        (DC_OPTIONAL_ABSENT, "Optional value absent"),
        (DC_BOOLEAN_TRUE, "Boolean true"),
        (DC_REFERENCE_BOUND_VALUE, "Reference bound value"),
        (DC_ENTITY_TYPE, "Type"),
        (DC_REPLACEMENT, "Replacement"),
        (DC_PREFERRED, "Preferred"),
        (DC_CANONICAL_NAME, "Canonical name"),
        (DC_DESCRIPTION, "Description"),
        (DC_PROGRAMMATIC_IDENTIFIER, "Programmatic identifier"),
        (DC_NICKNAME, "Nickname"),
        (DC_INFORMAL_ALIAS, "Informal alias"),
        (DC_FORMAL_ALIAS, "Formal alias"),
        (DC_ANNOTATION, "Annotation"),
        (DC_MAGIC_SIGNATURE, "Magic signature"),
        (
            DC_CANONICAL_COMBINING_CLASS,
            "Unicode canonical combining class",
        ),
        (DC_BIDIRECTIONAL_CLASS, "Unicode bidirectional class"),
        (DC_CASE_MAPPING_PARTNER, "Case mapping partner"),
        (DC_CHARACTER_GENERAL_CATEGORY, "Unicode general category"),
        (DC_HAS_A, "Has a"),
        (DC_IS_INSTANCE_OF, "Is an instance of"),
        (DC_IS_SUBTYPE_OF, "Is a subtype of"),
        (DC_IS_BASED_ON, "Is based on"),
        (DC_IS_DEPRECATED, "Is deprecated"),
        (
            DC_IS_CLOSING_DELIMITER_FOR,
            "Is a closing delimiter of syntactic block for",
        ),
        (DC_SUPERSEDES, "Supersedes"),
        (DC_RETRACTS, "Retracts"),
        (DC_CROSS_REFERENCE, "Cross-reference"),
        (DC_SYNTAX_RULE, "Syntax rule"),
        (
            DC_DATA_FORMAT_DESCRIPTION,
            "Data format or type description",
        ),
        (DC_CHARACTER_SCRIPT, "Dc Script"),
        (DC_IS_ASSOCIATED_WITH, "Is associated with"),
        (DC_IS_MEMBER_OF, "Is a member of"),
        (DC_IS_LICENSE_TEXT_OF, "License text corresponds to license"),
        (DC_IS_LICENSED_UNDER, "Is licensed under"),
        (DC_SELF_REFERENCE, "Self reference"),
        (DC_ROUTINE_TEST_SUITE, "Routine test suite"),
        (DC_BEGIN_ROUTINE, "Begin routine"),
        (DC_END_ROUTINE, "End routine"),
        (DC_PATTERN_ALTERNATION, "Pattern alternation"),
        (DC_PATTERN_REPETITION, "Pattern repetition"),
        (DC_NEGATED_PATTERN, "Negated pattern"),
        (DC_SUBPATTERN_MATCH, "Subpattern match"),
        (DC_PATTERN_CAPTURE, "Pattern capture"),
        (DC_PATTERN_REPLACEMENT, "Pattern replacement"),
        (DC_DC_GENERAL_CATEGORY, "Dc general category"),
        (DC_UNICODE_SCRIPT, "Unicode script"),
        (DC_HAS_VALUE, "Has value"),
        (DC_CANONICAL_DECOMPOSITION, "Canonical decomposition"),
        (
            DC_COMPATIBILITY_DECOMPOSITION,
            "Compatibility decomposition",
        ),
        (DC_APPROXIMATE_DECOMPOSITION, "Approximate decomposition"),
        (DC_SEMANTIC_DECOMPOSITION, "Semantic decomposition"),
        (DC_ENCLOSING_DOCUMENT, "Enclosing document"),
        (DC_EVALUATE_VALUE_AS_ATOM, "Evaluate value as atom"),
        (DC_QUOTE_FOLLOWING_DC_AS_ATOM, "Quote following Dc as atom"),
        (
            DC_BEGIN_GRAPH_NODE_DEFINITION,
            "Begin graph node definition",
        ),
        (DC_END_GRAPH_NODE_DEFINITION, "End graph node definition"),
        (DC_ESCAPE, "Ignore following Dc"),
        (
            DC_START_ENCAPSULATION_BINARY,
            "Begin encapsulated binary data",
        ),
        (
            DC_GENERAL_FORMAT_IMPORT_SUPPORT,
            "General import support for a format",
        ),
        (
            DC_DC_FORMAT_IMPORT_SUPPORT,
            "Import support to Dc documents for a format",
        ),
        (
            DC_GENERAL_FORMAT_EXPORT_SUPPORT,
            "General export support for a format",
        ),
        (
            DC_DC_FORMAT_EXPORT_SUPPORT,
            "Export support from Dc documents for a format",
        ),
        (
            DC_GENERAL_FORMAT_TEST_COVERAGE,
            "General test coverage for a format",
        ),
        (
            DC_DC_FORMAT_TEST_COVERAGE,
            "Test coverage of Dc document conversion for a format",
        ),
        (
            DC_IMPLEMENTATION_SUPPORT_LEVEL,
            "Implementation support level",
        ),
        (DC_SUPPORT_NOT_APPLICABLE, "Support not applicable"),
        (DC_SUPPORT_WORK_IN_PROGRESS, "Work-in-progress support"),
        (DC_SUPPORT_PARTIAL, "Partial or basic dialect support"),
        (DC_SUPPORT_COMPLETE, "Complete implementation"),
        (
            DC_SUPPORT_LOSSLESS_ROUNDTRIP,
            "Can be losslessly roundtripped",
        ),
        (
            DC_SUPPORT_LOSSLESS_STRICT_VALIDATION,
            "Lossless roundtripping with strict validation",
        ),
        (DC_FORMAT_VARIATION_ASPECT, "Format variation aspect"),
        (DC_DEFAULT_FORMAT_VARIANT, "Default format variant"),
        (
            DC_DC_FORMAT_VARIATION_NICKNAME,
            "Dc format variation nickname",
        ),
        (
            DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE,
            "Collective Toolbox seed graph data source",
        ),
        (
            DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE,
            "Collective Toolbox Dc CSV seed database",
        ),
        (DC_MANUAL_ENTRY, "Manual entry"),
        (
            DC_DISTRIBUTE_STATEMENT_OVER_EACH,
            "Distribute statement over each element",
        ),
        (DC_THIS_ELEMENT, "This element"),
        (
            DC_TYPE_ATOM_DC,
            "Built-in type identifier: Atom Dc (unevaluated Document Character reference)",
        ),
        (DC_DATA_BYTE_LENGTH, "Data byte length"),
        (DC_VALUE_RANGE, "Range"),
        (DC_EXCLUSIVE_RANGE_ENDPOINT, "Exclusive range endpoint"),
        (DC_IS_STABLE, "Is stable"),
        (DC_IN_CONTEXT_OF, "In context of"),
        (DC_BEGIN_LIST, "Begin list"),
        (DC_END_LIST, "End list"),
        (DC_LIST_ELEMENT_SEPARATOR, "List element separator"),
        (DC_FILE_EXTENSION, "File extension"),
        (DC_MEDIA_TYPE, "IANA Media Type"),
        (DC_UNIFORM_TYPE_IDENTIFIER, "Uniform Type Identifier"),
        (DC_APPLE_OS_TYPE, "Apple OSType"),
        (DC_COLLECTIVE_TOOLBOX, "Collective Toolbox"),
        (DC_LINE_ENDING_LF, "Lines terminated by LF"),
        (DC_LINE_ENDING_CR, "Lines terminated by CR"),
        (DC_LINE_ENDING_CR_LF, "Lines terminated by CRLF"),
        (DC_LINE_ENDING_LF_CR, "Lines terminated by LFCR"),
        (DC_LINE_ENDING_RS, "Lines terminated by RS"),
        (DC_LINE_ENDING_NL, "Lines terminated by NL (NEL)"),
    ];
    for &(dc, label) in builtins {
        map.entry(sh(dc)).or_insert_with(|| label.to_string());
    }
    map
}

/// Encodes a single `GraphNode` (`id` + `tokens`) into its `Dc 617 .. Dc 618` token sequence:
/// `617 [atom_dc: l<id>] <escaped body tokens...> 618`.
#[must_use]
pub fn encode_node_definition_tokens(node: &GraphNode) -> Vec<DcShorthand> {
    encode_node_definition_tokens_with(node, default_ctbnbdl_framing_dcs())
}

/// Compiles a slice of `GraphNode` entries into a `.ctbnbdl` (`CtbNodeBundle`) binary buffer:
/// 8-byte `CTBNBDL\x01` magic + 21-byte `DcMM` header + `UTF-8e-128` encoded `617 .. 618` frames.
pub fn encode_nodes_to_ctbnbdl_bytes(nodes: &[GraphNode]) -> Result<Vec<u8>> {
    encode_nodes_to_ctbnbdl_bytes_with(nodes, default_ctbnbdl_framing_dcs())
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer into its optional leading `Dc 641`
/// system block most recent node ID and its list of `GraphNode` entries.
pub fn decode_ctbnbdl_bundle(
    bytes: &[u8],
) -> Result<(Option<u128>, Vec<GraphNode>)> {
    decode_ctbnbdl_bundle_with(bytes, default_ctbnbdl_framing_dcs())
}

/// Resiliently decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer, quarantining any
/// corrupted or checksum-mismatched node section while recovering all remaining valid
/// nodes and returning diagnostic warning strings.
pub fn decode_ctbnbdl_bundle_resilient(
    bytes: &[u8],
) -> Result<(Option<u128>, Vec<GraphNode>, Vec<String>)> {
    decode_ctbnbdl_bundle_resilient_with(bytes, default_ctbnbdl_framing_dcs())
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer back into a list of `GraphNode` entries
/// (with empty comments, as `.ctbnbdl` stores only the semantic Dc stream).
pub fn decode_nodes_from_ctbnbdl_bytes(
    bytes: &[u8],
) -> Result<Vec<GraphNode>> {
    decode_nodes_from_ctbnbdl_bytes_with(bytes, default_ctbnbdl_framing_dcs())
}

fn describe_token_with(
    token_labels: &HashMap<DcShorthand, String>,
    tok: DcShorthand,
) -> String {
    if let Some(label) = token_labels.get(&tok) {
        return label.clone();
    }
    match tok {
        DcShorthand::Unicode(cp) => {
            if let Some(name) = ctb_formats_unicode::get_unicode_name(cp) {
                name
            } else {
                format!("U+{cp:04X}")
            }
        }
        _ => tok.to_string(),
    }
}

fn describe_atom_dc_tokens_with(
    token_labels: &HashMap<DcShorthand, String>,
    tok: DcShorthand,
) -> String {
    if tok == sh(DC_START_ENCAPSULATION_BINARY)
        || tok == sh(DC_ESCAPE)
        || tok == sh(DC_EVALUATE_VALUE_AS_ATOM)
        || tok == sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM)
    {
        format!(
            "{}, {}",
            describe_token_with(token_labels, sh(DC_ESCAPE)),
            describe_token_with(token_labels, tok)
        )
    } else {
        describe_token_with(token_labels, tok)
    }
}

fn format_tokens_comment_with(
    token_labels: &HashMap<DcShorthand, String>,
    tokens: &[DcShorthand],
) -> String {
    if let Some((inner_verb, inner_subj, inner_obj, list_type, spans)) =
        parse_for_each_statement_spans(tokens)
    {
        let total_elems: u128 = spans
            .iter()
            .fold(0u128, |acc, s| acc.saturating_add(s.len_u128()));
        let list_summary = if total_elems > 4 {
            // Reason for fallback: total_elems > 4 guarantees spans is non-empty.
            let first = spans.first().map_or(DcShorthand::Short(0), |s| match s {
                ForEachTargetSpan::Single(t) => *t,
                ForEachTargetSpan::InclusiveRange { start, .. } => *start,
            });
            // Reason for fallback: total_elems > 4 guarantees spans is non-empty.
            let last = spans.last().map_or(DcShorthand::Short(0), |s| match s {
                ForEachTargetSpan::Single(t) => *t,
                ForEachTargetSpan::InclusiveRange { end, .. } => *end,
            });
            format!(
                "{}: {}..{} ({} elements)",
                describe_token_with(token_labels, list_type),
                first,
                last,
                total_elems
            )
        } else {
            let mut expanded = Vec::new();
            for span in &spans {
                let _ = span.expand_bounded_into(&mut expanded, 16);
            }
            let elems_str: Vec<String> = expanded
                .iter()
                .map(|&e| describe_atom_dc_tokens_with(token_labels, e))
                .collect();
            format!(
                "{}: {}",
                describe_token_with(token_labels, list_type),
                elems_str.join(", ")
            )
        };
        return format!(
            "{} ({} ({}, {}), [{}])",
            describe_token_with(
                token_labels,
                sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH)
            ),
            describe_token_with(token_labels, inner_verb),
            describe_atom_dc_tokens_with(token_labels, inner_subj),
            describe_atom_dc_tokens_with(token_labels, inner_obj),
            list_summary
        );
    }
    if let Some((verb, subj, obj)) = parse_statement_tokens(tokens) {
        return format!(
            "{} ({}, {})",
            describe_token_with(token_labels, verb),
            describe_atom_dc_tokens_with(token_labels, subj),
            describe_atom_dc_tokens_with(token_labels, obj)
        );
    }
    if let Some(decoded) = decode_string_value_tokens(tokens) {
        return format_string_summary(&decoded);
    }
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < tokens.len() {
        let Some(&tok) = tokens.get(i) else {
            break;
        };
        if tok == sh(DC_RANGE) {
            parts.push(describe_token_with(token_labels, tok));
            i = i.saturating_add(1);
            for _ in 0..2 {
                if let Some(&bound) = tokens.get(i) {
                    if matches!(bound, DcShorthand::Unicode(_)) {
                        parts.push(describe_token_with(token_labels, bound));
                        i = i.saturating_add(1);
                    } else {
                        break;
                    }
                }
            }
            continue;
        }
        if tok == sh(DC_VALUE_RANGE)
            && tokens.get(i.saturating_add(1)) == Some(&sh(DC_TYPE_ATOM_DC))
        {
            parts.push(describe_token_with(token_labels, tok));
            parts.push(describe_token_with(token_labels, sh(DC_TYPE_ATOM_DC)));
            i = i.saturating_add(2);
            for _ in 0..2 {
                if let Some(&bound) = tokens.get(i) {
                    if matches!(bound, DcShorthand::Unicode(_)) {
                        parts.push(describe_token_with(token_labels, bound));
                        i = i.saturating_add(1);
                    } else {
                        break;
                    }
                }
            }
            continue;
        }
        if let Some(ch) = as_printable_ascii(tok) {
            let mut text = String::new();
            text.push(ch);
            i = i.saturating_add(1);
            while let Some(&next_tok) = tokens.get(i) {
                if let Some(next_ch) = as_printable_ascii(next_tok) {
                    text.push(next_ch);
                    i = i.saturating_add(1);
                } else {
                    break;
                }
            }
            parts.push(format_string_summary(&text));
            continue;
        }
        parts.push(describe_token_with(token_labels, tok));
        i = i.saturating_add(1);
    }
    parts.join(", ")
}

/// Active index of a loaded graph, tracking value nodes, seed entities, and active statements.
struct GraphBuilder {
    write_state: SystemGraphWriteState,
    appended_count: usize,
    superseded_count: usize,
    retracted_count: usize,
    /// Canonical human-readable names for Dc, Format, and allocated Long node tokens.
    token_labels: HashMap<DcShorthand, String>,
    /// Decoded UTF-8 strings for string value nodes, keyed by `u128` node ID.
    string_by_node_id: HashMap<u128, String>,
    /// Maps a value node's canonical token sequence to its allocated `u128` node ID.
    value_node_by_tokens: HashMap<Vec<DcShorthand>, u128>,
    /// Maps a `SeedEntityKey` to its allocated `u128` node ID.
    seed_entity_ids: HashMap<SeedEntityKey, u128>,
    /// Maps an allocated non-seed entity node ID (`586 615 <class_tok>`) to `<class_tok>`.
    entity_class_by_id: HashMap<u128, DcShorthand>,
    /// Active single-valued properties: `(subject, prop_token) -> (has_a_id, has_val_id, current_val_token)`.
    active_single_props:
        BTreeMap<(DcShorthand, DcShorthand), (u128, u128, DcShorthand)>,
    /// All active single-valued property assignments per `(subject, prop_token)` in ascending `has_a_id` order.
    single_props_by_subj_prop:
        BTreeMap<(DcShorthand, DcShorthand), Vec<(u128, u128, DcShorthand)>>,
    /// Active multi-valued properties: `(subject, prop_token, val_token) -> (has_a_id, has_val_id)`.
    active_multi_props:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), (u128, u128)>,
    /// All active multi-valued property assignments per `(subject, prop_token, val_token)` in ascending `has_a_id` order.
    multi_props_all_by_key: BTreeMap<
        (DcShorthand, DcShorthand, DcShorthand),
        Vec<crate::seed_graph::ActivePropertyValue>,
    >,
    /// Active `584 l<has_a_id> 570` (`Preferred`) qualifiers on multi-valued properties:
    /// `(subject, prop_token, val_token) -> pref_qual_id`.
    active_multi_preferred:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128>,
    /// Active `<prefer>` replacements: `(subject, val_token) -> (has_a_id, has_val_id, pref_qual_id)`.
    active_preferred: BTreeMap<(DcShorthand, DcShorthand), (u128, u128, u128)>,
    /// All active `<prefer>` replacement triples per `(subject, val_token)` in ascending `has_a_id` order.
    preferred_all_by_subj_val:
        BTreeMap<(DcShorthand, DcShorthand), Vec<(u128, u128, u128)>>,
    /// Active direct binary statements: `(verb, subject, object) -> stmt_id`.
    active_direct_stmts:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128>,
    /// All active direct binary statement node IDs per `(verb, subject, object)` in ascending `stmt_id` order.
    direct_stmts_all:
        BTreeMap<(DcShorthand, DcShorthand, DcShorthand), Vec<u128>>,
    /// Active direct `Dc 638` ForEach statements (excluding `Has a` / provenance):
    /// `(inner_verb, inner_subj, inner_obj, list_type, spans) -> stmt_id`.
    active_for_each_stmts: BTreeMap<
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
    for_each_stmts_all: BTreeMap<
        (
            DcShorthand,
            DcShorthand,
            DcShorthand,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        ),
        Vec<u128>,
    >,
    /// Active statement node IDs that are structurally orphaned in the loaded graph.
    orphaned_stmt_ids: Vec<u128>,
    /// Maps `@stable_ident()` programmatic identifier strings to their `DcShorthand`.
    stable_ident_to_shorthand: HashMap<String, DcShorthand>,
    /// Maps `@vary_as` nicknames to their `.Formats:format_variant` Dc shorthand.
    vary_as_to_format_variant: HashMap<String, DcShorthand>,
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
    fn test_atom_dc_escaping_for_dc203_dc255_and_dc616() -> Result<()> {
        let defn_203 = sample_dc_defn(
            203,
            "Begin encapsulated binary data",
            "StartEncapsulationBinary",
        );
        let defn_255 = sample_dc_defn(255, "Ignore following Dc", "Escape");
        let defn_616 =
            sample_dc_defn(616, "Evaluate value as atom", "Evaluate");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, stats1) = update_graph_in_memory(
            Vec::new(),
            &[defn_203.clone(), defn_255.clone(), defn_616.clone()],
            &[],
            &scripts,
            None,
        )?;
        assert!(stats1.total_nodes > 0);

        // Verify that statements about Dc 203, Dc 255, and Dc 616 escape their subject with Dc 255
        // and omit documentational comments in raw `.ctbnodes`, while `explain_ctbnodes_str` renders them.
        let escaped_203 = nodes1.iter().any(|n| {
            n.tokens
                == vec![
                    sh(DC_HAS_A),
                    sh(DC_ESCAPE),
                    sh(DC_START_ENCAPSULATION_BINARY),
                    sh(DC_CANONICAL_NAME),
                ]
                && n.comment.is_empty()
        });
        assert!(escaped_203, "Expected `584 255 203 572` statement node");

        let escaped_255 = nodes1.iter().any(|n| {
            n.tokens
                == vec![
                    sh(DC_HAS_A),
                    sh(DC_ESCAPE),
                    sh(DC_ESCAPE),
                    sh(DC_CANONICAL_NAME),
                ]
                && n.comment.is_empty()
        });
        assert!(escaped_255, "Expected `584 255 255 572` statement node");

        let escaped_616 = nodes1.iter().any(|n| {
            n.tokens
                == vec![
                    sh(DC_HAS_A),
                    sh(DC_ESCAPE),
                    sh(DC_EVALUATE_VALUE_AS_ATOM),
                    sh(DC_CANONICAL_NAME),
                ]
                && n.comment.is_empty()
        });
        assert!(escaped_616, "Expected `584 255 616 572` statement node");

        let raw_lines = format_ctbnodes_lines(&nodes1);
        let explained =
            explain_ctbnodes_str(&raw_lines, "escaped.ctbnodes", None)?;
        assert!(explained.contains(
            "Has a (Ignore following Dc, Begin encapsulated binary data, Canonical name)"
        ));
        assert!(explained.contains(
            "Has a (Ignore following Dc, Ignore following Dc, Canonical name)"
        ));
        assert!(explained.contains(
            "Has a (Ignore following Dc, Evaluate value as atom, Canonical name)"
        ));

        // Second run must be idempotent
        let (nodes2, stats2) = update_graph_in_memory(
            nodes1.clone(),
            &[defn_203, defn_255, defn_616],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(nodes1, nodes2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_chunk_file_rollover_at_100_nodes() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let graph_dir = temp.path().join("docs");
        let mut nodes = Vec::new();
        for i in 0..205usize {
            let i_u128 = u128::try_from(i).unwrap();
            let gid = SYSTEM_REGION_START + i_u128;
            nodes.push(GraphNode {
                id: gid,
                tokens: encode_integer_value_tokens(i_u128),
                comment: format!("int {i}"),
                created_ns: None,
            });
        }
        let written = write_graph_nodes_to_dir(&graph_dir, &nodes)?;
        assert_eq!(written, 3);

        let files = list_chunk_files(&graph_dir)?;
        assert_eq!(files.len(), 3);
        assert!(files[0].ends_with("85899_34592.ctbnodes"));
        assert!(files[1].ends_with("85899_34692.ctbnodes"));
        assert!(files[2].ends_with("85899_34792.ctbnodes"));

        let reloaded = load_graph_nodes_from_dir(&graph_dir)?;
        assert_eq!(reloaded, nodes);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_empty_node_document_and_unwrapped_string_roundtrip() -> Result<()> {
        let empty_node = GraphNode {
            id: SYSTEM_REGION_START,
            tokens: Vec::new(),
            comment: String::new(),
            created_ns: None,
        };
        assert_eq!(
            empty_node.format_line(),
            format!("l{SYSTEM_REGION_START}: #")
        );
        let parsed_empty = GraphNode::parse_line(
            &empty_node.format_line(),
            "test.ctbnodes",
            1,
        )?;
        assert_eq!(parsed_empty, empty_node);

        let str_tokens = encode_string_value_tokens("Range");
        assert_eq!(
            str_tokens,
            vec![
                DcShorthand::Unicode(0x52),
                DcShorthand::Unicode(0x61),
                DcShorthand::Unicode(0x6e),
                DcShorthand::Unicode(0x67),
                DcShorthand::Unicode(0x65),
            ]
        );
        assert_eq!(
            decode_string_value_tokens(&str_tokens).as_deref(),
            Some("Range")
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ctbnbdl_bundle_encode_decode_roundtrip() -> Result<()> {
        let nodes = vec![
            GraphNode {
                id: SYSTEM_REGION_START,
                tokens: vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_BIDIRECTIONAL_CLASS),
                ],
                comment: "Seed entity".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: SYSTEM_REGION_START + 1,
                tokens: encode_string_value_tokens("Range"),
                comment: "\"Range\"".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: SYSTEM_REGION_START + 2,
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: SYSTEM_REGION_START + 3,
                tokens: vec![
                    sh(DC_HAS_A),
                    sh(DC_ESCAPE),
                    sh(DC_END_GRAPH_NODE_DEFINITION),
                    sh(DC_CANONICAL_NAME),
                ],
                comment: "Node containing Dc 255 and Dc 618 in body"
                    .to_string(),
                created_ns: None,
            },
        ];

        let bundle_bytes = encode_nodes_to_ctbnbdl_bytes(&nodes)?;
        assert!(bundle_bytes.starts_with(&CTBNBDL_MAGIC));
        assert_eq!(
            &bundle_bytes
                [CTBNBDL_MAGIC.len()..CTBNBDL_MAGIC.len() + DCMM_HEADER.len()],
            &DCMM_HEADER
        );

        let (most_recent, decoded) = decode_ctbnbdl_bundle(&bundle_bytes)?;
        assert_eq!(most_recent, Some(SYSTEM_REGION_START + 3));
        assert_eq!(decoded.len(), nodes.len());
        for (orig, dec) in nodes.iter().zip(decoded.iter()) {
            assert_eq!(orig.id, dec.id);
            assert_eq!(orig.tokens, dec.tokens);
        }
        let index = crate::seed_graph::SeedGraphIndex::from_ctbnbdl_bytes(
            &bundle_bytes,
        )?;
        assert_eq!(
            index.system_block_most_recent_node_id(),
            Some(SYSTEM_REGION_START + 3)
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_compile_ctbnodes_dir_to_ctbnbdl_and_framing_resolution()
    -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let repo_root = crate::updater::find_repository_root()?;
        let graph_dir = repo_root.join("assets/data/graph");
        let resolved_framing =
            ctb_build_support::dc_codegen::resolve_ctbnbdl_framing_dcs(
                &graph_dir,
            )?;
        let def_framing = default_ctbnbdl_framing_dcs();
        assert_eq!(
            resolved_framing.begin_node.to_global_id()?,
            def_framing.begin_node.to_global_id()?
        );
        assert_eq!(
            resolved_framing.end_node.to_global_id()?,
            def_framing.end_node.to_global_id()?
        );
        assert_eq!(
            resolved_framing.escape.to_global_id()?,
            def_framing.escape.to_global_id()?
        );
        assert_eq!(
            resolved_framing.evaluate_as_atom.to_global_id()?,
            def_framing.evaluate_as_atom.to_global_id()?
        );
        assert_eq!(
            resolved_framing.has_a.to_global_id()?,
            def_framing.has_a.to_global_id()?
        );
        assert_eq!(
            resolved_framing.has_value.to_global_id()?,
            def_framing.has_value.to_global_id()?
        );
        assert_eq!(
            resolved_framing.preferred.to_global_id()?,
            def_framing.preferred.to_global_id()?
        );
        assert_eq!(
            resolved_framing.supersedes.to_global_id()?,
            def_framing.supersedes.to_global_id()?
        );
        assert_eq!(
            resolved_framing.retracts.to_global_id()?,
            def_framing.retracts.to_global_id()?
        );
        assert_eq!(
            resolved_framing.enclosing_document.to_global_id()?,
            def_framing.enclosing_document.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_instance_of.to_global_id()?,
            def_framing.is_instance_of.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_subtype_of.to_global_id()?,
            def_framing.is_subtype_of.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_based_on.to_global_id()?,
            def_framing.is_based_on.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_deprecated.to_global_id()?,
            def_framing.is_deprecated.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_closing_delimiter_for.to_global_id()?,
            def_framing.is_closing_delimiter_for.to_global_id()?
        );
        assert_eq!(
            resolved_framing.is_associated_with.to_global_id()?,
            def_framing.is_associated_with.to_global_id()?
        );
        assert_eq!(
            resolved_framing.begin_checksummed_section.to_global_id()?,
            def_framing.begin_checksummed_section.to_global_id()?
        );
        assert_eq!(
            resolved_framing.end_checksummed_section.to_global_id()?,
            def_framing.end_checksummed_section.to_global_id()?
        );
        assert_eq!(
            resolved_framing.section_digest.to_global_id()?,
            def_framing.section_digest.to_global_id()?
        );
        assert_eq!(
            resolved_framing
                .section_node_creation_time
                .map(|s| s.to_global_id().unwrap()),
            def_framing
                .section_node_creation_time
                .map(|s| s.to_global_id().unwrap())
        );

        let tmp = tempfile::tempdir()?;
        let src_dir = tmp.path().join("docs");
        let dst_dir = tmp.path().join("built_docs");
        std::fs::create_dir_all(&src_dir)?;
        std::fs::create_dir_all(&dst_dir)?;

        let id0 = SYSTEM_REGION_START;
        let id1 = SYSTEM_REGION_START + 1;
        let id2 = SYSTEM_REGION_START + 2;
        let id3 = SYSTEM_REGION_START + 3;
        let id4 = SYSTEM_REGION_START + 4;
        let id5 = SYSTEM_REGION_START + 5;
        let id6 = SYSTEM_REGION_START + 6;
        let nodes = vec![
            GraphNode {
                id: id0,
                tokens: vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_BIDIRECTIONAL_CLASS),
                ],
                comment: "Seed entity".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id1,
                tokens: encode_string_value_tokens("OldL"),
                comment: "\"OldL\"".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id2,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    DcShorthand::Long(id0),
                    sh(DC_PROGRAMMATIC_IDENTIFIER),
                ),
                comment: "Has a".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id3,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(id2),
                    DcShorthand::Long(id1),
                ),
                comment: "Old Has value".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id4,
                tokens: encode_string_value_tokens("L"),
                comment: "\"L\"".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id5,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(id2),
                    DcShorthand::Long(id4),
                ),
                comment: "New Has value".to_string(),
                created_ns: None,
            },
            GraphNode {
                id: id6,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(id5),
                    DcShorthand::Long(id3),
                ),
                comment: "Supersedes".to_string(),
                created_ns: None,
            },
        ];
        write_graph_nodes_to_dir(&src_dir, &nodes)?;

        let (expected_active, expected_inactive) =
            partition_active_and_inactive_nodes(&nodes);
        assert_eq!(
            expected_active.iter().map(|n| n.id).collect::<Vec<_>>(),
            vec![id0, id2, id4, id5]
        );
        assert_eq!(
            expected_inactive.iter().map(|n| n.id).collect::<Vec<_>>(),
            vec![id1, id3, id6]
        );

        // Seed a stale `.ctbnodes` file in `dst_dir` to ensure it is removed during compilation.
        let stale_ctbnodes =
            dst_dir.join(format_chunk_filename(SYSTEM_REGION_START));
        std::fs::write(&stale_ctbnodes, "stale")?;

        let compiled_count = compile_ctbnodes_dir_to_ctbnbdl(
            &src_dir,
            &dst_dir,
            default_ctbnbdl_framing_dcs(),
        )?;
        assert_eq!(compiled_count, 1);
        assert!(
            !stale_ctbnodes.exists(),
            "Expected stale .ctbnodes in destination to be removed"
        );

        let bundle_path =
            dst_dir.join(format_chunk_bundle_filename(SYSTEM_REGION_START));
        assert!(bundle_path.is_file());
        let bundle_bytes = std::fs::read(&bundle_path)?;
        let decoded = decode_nodes_from_ctbnbdl_bytes(&bundle_bytes)?;
        assert_eq!(decoded.len(), expected_active.len());
        for (orig, dec) in expected_active.iter().zip(decoded.iter()) {
            assert_eq!(orig.id, dec.id);
            assert_eq!(orig.tokens, dec.tokens);
        }

        // Calling a second time when up-to-date should compile 0 files.
        let compiled_again = compile_ctbnodes_dir_to_ctbnbdl(
            &src_dir,
            &dst_dir,
            default_ctbnbdl_framing_dcs(),
        )?;
        assert_eq!(compiled_again, 0);

        // Compiling in-place (src_dir == dst_dir) should produce the unsplit .ctbnbdl file
        // in `src_dir/graph-bundles/`, the active .ctbnbdl file in `src_dir/graph-bundles/split/live/`,
        // and the inactive .ctbnbdl file in `src_dir/graph-bundles/split/history/` without deleting
        // the source .ctbnodes files.
        let src_chunk_file =
            src_dir.join(format_chunk_filename(SYSTEM_REGION_START));
        assert!(src_chunk_file.is_file());
        let in_place_compiled = compile_ctbnodes_dir_to_ctbnbdl(
            &src_dir,
            &src_dir,
            default_ctbnbdl_framing_dcs(),
        )?;
        assert_eq!(in_place_compiled, 1);
        assert!(
            src_chunk_file.is_file(),
            "Source .ctbnodes file must be preserved when compiling in-place"
        );
        let bundles_dir = crate::ctbnbdl::bundles_dir_for_graph_dir(&src_dir);
        let unsplit_bundle =
            bundles_dir.join(format_chunk_bundle_filename(SYSTEM_REGION_START));
        assert!(unsplit_bundle.is_file());
        let decoded_unsplit =
            decode_nodes_from_ctbnbdl_bytes(&std::fs::read(&unsplit_bundle)?)?;
        assert_eq!(decoded_unsplit.len(), nodes.len());

        let live_bundle = bundles_dir
            .join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR)
            .join(format_chunk_bundle_filename(SYSTEM_REGION_START));
        assert!(live_bundle.is_file());
        assert_eq!(std::fs::read(&live_bundle)?, bundle_bytes);

        let history_bundle = bundles_dir
            .join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR)
            .join(format_chunk_bundle_filename(id1));
        assert!(
            history_bundle.is_file(),
            "Expected inactive history bundle at {}",
            history_bundle.display()
        );
        let decoded_history =
            decode_nodes_from_ctbnbdl_bytes(&std::fs::read(&history_bundle)?)?;
        assert_eq!(decoded_history.len(), expected_inactive.len());
        for (orig, dec) in expected_inactive.iter().zip(decoded_history.iter())
        {
            assert_eq!(orig.id, dec.id);
            assert_eq!(orig.tokens, dec.tokens);
        }

        // In-place second call should compile 0 files.
        let in_place_again = compile_ctbnodes_dir_to_ctbnbdl(
            &src_dir,
            &src_dir,
            default_ctbnbdl_framing_dcs(),
        )?;
        assert_eq!(in_place_again, 0);
        assert!(src_chunk_file.is_file());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ctbnbdl_bundle_grouping_and_size_split_alignment() -> Result<()> {
        let framing = default_ctbnbdl_framing_dcs();
        // Create 250 nodes (spanning 3 100-node `.ctbnodes` files).
        let nodes: Vec<GraphNode> = (0..250u128)
            .map(|offset| GraphNode {
                id: SYSTEM_REGION_START + offset,
                tokens: encode_string_value_tokens("node_payload_text"),
                comment: String::new(),
                created_ns: None,
            })
            .collect();

        // 1. With default limits (1,000,000 nodes / 50 MB), all 250 nodes group into a single bundle.
        let default_bundles = encode_nodes_to_ctbnbdl_bundles_with_limits(
            &nodes,
            framing,
            MAX_NODES_PER_BUNDLE,
            MAX_BYTES_PER_BUNDLE,
        )?;
        assert_eq!(default_bundles.len(), 1);
        assert_eq!(default_bundles[0].0, SYSTEM_REGION_START);
        assert_eq!(
            decode_nodes_from_ctbnbdl_bytes(&default_bundles[0].1)?.len(),
            250
        );

        // 2. With `max_nodes_per_bundle = 100`, if the first bucket (0..100) has to split on size
        // after 60 nodes, the second bundle must contain only the remaining 40 nodes (60..100)
        // so that the third bundle lines back up at node 100 (`SYSTEM_REGION_START + 100`).
        let single_node_bundle = encode_nodes_to_ctbnbdl_bytes(&nodes[..1])?;
        let two_node_bundle = encode_nodes_to_ctbnbdl_bytes(&nodes[..2])?;
        let three_node_bundle = encode_nodes_to_ctbnbdl_bytes(&nodes[..3])?;
        let chained_node_bytes = three_node_bundle.len() - two_node_bundle.len();
        let header_len = crate::ctbnbdl::encode_ctbnbdl_header_bytes(
            Some(nodes[0].id),
            framing,
        )?
        .len();
        let max_bytes_for_60_nodes = header_len + chained_node_bytes * 60;
        let _ = single_node_bundle;

        let split_bundles = encode_nodes_to_ctbnbdl_bundles_with_limits(
            &nodes,
            framing,
            100,
            max_bytes_for_60_nodes,
        )?;
        let start_ids: Vec<u128> =
            split_bundles.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            start_ids,
            vec![
                SYSTEM_REGION_START, // bucket 0, part 1 (60 nodes: 0..60)
                SYSTEM_REGION_START + 60, // bucket 0, part 2 (shortened to 40 nodes: 60..100)
                SYSTEM_REGION_START + 100, // bucket 1, part 1 (realigned at 100: 100..160)
                SYSTEM_REGION_START + 160, // bucket 1, part 2 (shortened to 40 nodes: 160..200)
                SYSTEM_REGION_START + 200, // bucket 2 (realigned at 200: 200..250)
            ]
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_format_tokens_comment_unicode_display() -> Result<()> {
        let single_props = single_valued_property_set();
        let mut labels = HashMap::new();
        labels.insert(sh(DC_WILDCARD_PATTERN), "Wildcard pattern".to_string());
        labels.insert(
            sh(DC_BEGIN_ASSOCIATIVITY_GROUP),
            "Begin associativity group".to_string(),
        );
        labels.insert(
            sh(DC_PATTERN_REPETITION),
            "Pattern repetition".to_string(),
        );
        labels.insert(sh(DC_RANGE), "Range".to_string());
        labels.insert(
            sh(DC_END_ASSOCIATIVITY_GROUP),
            "End associativity group".to_string(),
        );
        labels.insert(sh(DC_HAS_VALUE), "Has value".to_string());
        labels.insert(DcShorthand::Long(8589934942), "0".to_string());

        let builder = GraphBuilder::from_existing(
            Vec::new(),
            &single_props,
            labels.clone(),
        );

        // 1. Literal string in a pattern rule
        let pattern_tokens = vec![
            sh(DC_WILDCARD_PATTERN),
            sh(DC_BEGIN_ASSOCIATIVITY_GROUP),
            sh(DC_PATTERN_REPETITION),
            sh(DC_RANGE),
            DcShorthand::Long(8589934942),
            sh(DC_END_ASSOCIATIVITY_GROUP),
            DcShorthand::Unicode(0x5f), // _
            DcShorthand::Unicode(0x61), // a
            DcShorthand::Unicode(0x72), // r
            DcShorthand::Unicode(0x63), // c
            DcShorthand::Unicode(0x68), // h
            DcShorthand::Unicode(0x69), // i
            DcShorthand::Unicode(0x76), // v
            DcShorthand::Unicode(0x65), // e
            DcShorthand::Unicode(0x2e), // .
            DcShorthand::Unicode(0x74), // t
            DcShorthand::Unicode(0x6f), // o
            DcShorthand::Unicode(0x72), // r
            DcShorthand::Unicode(0x72), // r
            DcShorthand::Unicode(0x65), // e
            DcShorthand::Unicode(0x6e), // n
            DcShorthand::Unicode(0x74), // t
        ];
        let comment = builder.format_tokens_comment(&pattern_tokens);
        assert_eq!(
            comment,
            "Wildcard pattern, Begin associativity group, Pattern repetition, Range, 0, End associativity group, \"_archive.torrent\""
        );

        // 2. Range endpoints with printable ASCII characters must remain individual character names
        let range_tokens = vec![
            sh(DC_RANGE),
            DcShorthand::Unicode(0x41), // A
            DcShorthand::Unicode(0x5a), // Z
        ];
        let range_comment = builder.format_tokens_comment(&range_tokens);
        assert_eq!(
            range_comment,
            "Range, LATIN CAPITAL LETTER A, LATIN CAPITAL LETTER Z"
        );

        // 3. Isolated statement object with Unicode character name
        let stmt_tokens = encode_statement_tokens(
            sh(DC_HAS_VALUE),
            DcShorthand::Long(8589945042),
            DcShorthand::Unicode(0x25), // %
        );
        let stmt_comment = builder.format_tokens_comment(&stmt_tokens);
        assert_eq!(stmt_comment, "Has value (l8589945042, PERCENT SIGN)");

        // 4. Nested statement reference in statement subject
        labels.insert(
            DcShorthand::Long(8589937467),
            "Has a (At, Canonical name)".to_string(),
        );
        let nested_builder =
            GraphBuilder::from_existing(Vec::new(), &single_props, labels);
        let nested_tokens = encode_statement_tokens(
            sh(DC_HAS_VALUE),
            DcShorthand::Long(8589937467),
            DcShorthand::Unicode(0x25),
        );
        let nested_comment =
            nested_builder.format_tokens_comment(&nested_tokens);
        assert_eq!(
            nested_comment,
            "Has value (Has a (At, Canonical name), PERCENT SIGN)"
        );

        Ok(())
    }
}
