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

//! System-block graph compiler and append-only 100-node chunk ledger.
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
    CREATED_NS_COMMENT_PREFIX, CTBNBDL_MAGIC, CtbnbdlFramingDcs,
    DC_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DCMM_HEADER,
    DurableTransactionOutcome, FaultInjectionPoint, ForEachTargetSpan,
    LEDGER_JOURNAL_REL_PATH, LedgerNode, LedgerReadGuard, MAX_BYTES_PER_BUNDLE,
    MAX_NODES_PER_BUNDLE, MAX_NODES_PER_CHUNK, PlannedLedgerItem,
    TransactionManifest, chunk_filename_for_node_id,
    compile_ctbnodes_dir_to_ctbnbdl,
    compile_ctbnodes_dir_to_ctbnbdl_with_limits,
    compile_ctbnodes_file_to_ctbnbdl_bytes,
    compile_inactive_ctbnodes_dir_to_ctbnbdl,
    compile_inactive_ctbnodes_dir_to_ctbnbdl_with_limits,
    compute_nodes_slice_ledger_sha256, consume_atom_dc_with,
    current_unix_timestamp_ns, decode_ctbnbdl_bundle_resilient_with,
    decode_ctbnbdl_bundle_with, decode_nodes_from_ctbnbdl_bytes_with,
    encode_for_each_statement_spans_with,
    encode_for_each_statement_tokens_with,
    encode_node_definition_dcmm2_bytes_with,
    encode_node_definition_tokens_with,
    encode_nodes_to_ctbnbdl_bundles_with_limits,
    encode_nodes_to_ctbnbdl_bundles_with_limits_and_most_recent,
    encode_nodes_to_ctbnbdl_bytes_with, ensure_ledger_journal_clean,
    execute_durable_ledger_transaction_with_planner,
    format_chunk_bundle_filename, format_chunk_filename, format_ctbnodes_lines,
    inspect_ledger_journal, is_relationship_verb_with, list_chunk_files,
    load_ledger_nodes_from_dir, load_ledger_nodes_from_file,
    load_ledger_nodes_from_str, parse_chunk_bundle_filename_start_id,
    parse_chunk_filename_start_id, parse_for_each_statement_spans_with,
    parse_for_each_statement_tokens_with, parse_statement_tokens_with,
    partition_active_and_inactive_nodes_with, push_atom_dc_with,
    resolve_ctbnbdl_framing_dcs_from_nodes, sanitize_comment, sha256_bytes_hex,
    sync_highwater_shadow_ledgers, verify_nodes_append_only_against_baseline,
    verify_repo_graph_append_only, write_chunk_file_append_only,
    write_ledger_nodes_to_dir,
};

pub mod inbox;
pub use inbox::*;
pub(crate) mod write_state;
use write_state::{DuplicatePolicy, SystemGraphWriteState};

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
    DC_END_TYPE_DEF, DC_ENTITY_TYPE, DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM,
    DC_EXCLUSIVE_RANGE_ENDPOINT, DC_FORMAL_ALIAS, DC_FORMAT_VARIATION_ASPECT,
    DC_GENERAL_FORMAT_EXPORT_SUPPORT, DC_GENERAL_FORMAT_IMPORT_SUPPORT,
    DC_GENERAL_FORMAT_TEST_COVERAGE, DC_HAS_A, DC_HAS_VALUE,
    DC_IMPLEMENTATION_SUPPORT_LEVEL, DC_IN_CONTEXT_OF, DC_INFORMAL_ALIAS,
    DC_IS_ASSOCIATED_WITH, DC_IS_BASED_ON, DC_IS_CLOSING_DELIMITER_FOR,
    DC_IS_DEPRECATED, DC_IS_DETERMINISTIC, DC_IS_INSTANCE_OF, DC_IS_STABLE,
    DC_IS_SUBTYPE_OF,
    DC_LIST_ELEMENT_SEPARATOR, DC_MAGIC_SIGNATURE, DC_MANUAL_ENTRY,
    DC_NEGATED_PATTERN, DC_NEGATIVE, DC_NICKNAME, DC_OPTIONAL_ABSENT,
    DC_PATTERN_ALTERNATION, DC_PATTERN_CAPTURE, DC_PATTERN_REPETITION,
    DC_PATTERN_REPLACEMENT, DC_PREFERRED, DC_PROGRAMMATIC_IDENTIFIER,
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
        });
    *DEFAULT_FRAMING
}

/// Partitions `nodes` into `(active_nodes, inactive_nodes)` using [`default_ctbnbdl_framing_dcs`].
#[must_use]
pub fn partition_active_and_inactive_nodes(
    nodes: &[LedgerNode],
) -> (Vec<LedgerNode>, Vec<LedgerNode>) {
    partition_active_and_inactive_nodes_with(
        nodes,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Statistics returned by a ledger update operation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LedgerUpdateStats {
    /// Total nodes in the ledger after the update.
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
    /// Ordered seed entities to ensure exist in the ledger.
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

/// Encodes a single `LedgerNode` (`id` + `tokens`) into its `Dc 617 .. Dc 618` token sequence:
/// `617 [atom_dc: l<id>] <escaped body tokens...> 618`.
#[must_use]
pub fn encode_node_definition_tokens(node: &LedgerNode) -> Vec<DcShorthand> {
    encode_node_definition_tokens_with(node, default_ctbnbdl_framing_dcs())
}

/// Compiles a slice of `LedgerNode` entries into a `.ctbnbdl` (`CtbNodeBundle`) binary buffer:
/// 8-byte `CTBNBDL\x01` magic + 21-byte `DcMM` header + `UTF-8e-128` encoded `617 .. 618` frames.
pub fn encode_nodes_to_ctbnbdl_bytes(nodes: &[LedgerNode]) -> Result<Vec<u8>> {
    encode_nodes_to_ctbnbdl_bytes_with(nodes, default_ctbnbdl_framing_dcs())
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer into its optional leading `Dc 641`
/// system block most recent node ID and its list of `LedgerNode` entries.
pub fn decode_ctbnbdl_bundle(
    bytes: &[u8],
) -> Result<(Option<u128>, Vec<LedgerNode>)> {
    decode_ctbnbdl_bundle_with(bytes, default_ctbnbdl_framing_dcs())
}

/// Resiliently decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer, quarantining any
/// corrupted or checksum-mismatched node section while recovering all remaining valid
/// nodes and returning diagnostic warning strings.
pub fn decode_ctbnbdl_bundle_resilient(
    bytes: &[u8],
) -> Result<(Option<u128>, Vec<LedgerNode>, Vec<String>)> {
    decode_ctbnbdl_bundle_resilient_with(bytes, default_ctbnbdl_framing_dcs())
}

/// Decodes a `.ctbnbdl` (`CtbNodeBundle`) binary buffer back into a list of `LedgerNode` entries
/// (with empty comments, as `.ctbnbdl` stores only the semantic Dc stream).
pub fn decode_nodes_from_ctbnbdl_bytes(
    bytes: &[u8],
) -> Result<Vec<LedgerNode>> {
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

/// Active index of a loaded ledger, tracking value nodes, seed entities, and active statements.
struct LedgerBuilder {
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

impl LedgerBuilder {
    /// Initializes a `LedgerBuilder` from existing ledger nodes with default (`Csv`) provenance.
    #[cfg(test)]
    fn from_existing(
        existing: Vec<LedgerNode>,
        single_valued_props: &HashSet<DcShorthand>,
        initial_token_labels: HashMap<DcShorthand, String>,
    ) -> Self {
        Self::from_existing_with_provenance(
            existing,
            single_valued_props,
            initial_token_labels,
            NodeProvenanceMap::default(),
        )
    }

    /// Initializes a `LedgerBuilder` from existing ledger nodes and indexes all active statements
    /// via `SeedGraphIndex::from_nodes_with_single_props`.
    fn from_existing_with_provenance(
        existing: Vec<LedgerNode>,
        single_valued_props: &HashSet<DcShorthand>,
        initial_token_labels: HashMap<DcShorthand, String>,
        provenance_map: NodeProvenanceMap,
    ) -> Self {
        let mut token_labels = initial_token_labels;
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes_with_single_props(
                existing,
                single_valued_props,
            );
        let write_state = SystemGraphWriteState::from_seed_index_and_provenance(
            &index,
            provenance_map,
        );

        for (&node_id, decoded) in &index.string_by_node_id {
            token_labels.insert(
                DcShorthand::Long(node_id),
                format_string_summary(decoded),
            );
        }
        for (&node_id, val) in &index.integer_by_node_id {
            token_labels.insert(DcShorthand::Long(node_id), val.to_string());
        }
        for node in &index.nodes {
            if !index.integer_by_node_id.contains_key(&node.id)
                && let Some(bound) =
                    NumericBoundValue::decode_tokens(&node.tokens)
            {
                token_labels
                    .insert(DcShorthand::Long(node.id), bound.summary_label());
            }
        }
        for (seed_key, &seed_id) in &index.seed_entity_ids {
            token_labels.insert(DcShorthand::Long(seed_id), seed_key.comment());
        }
        for node in &index.nodes {
            token_labels
                .entry(DcShorthand::Long(node.id))
                .or_insert_with(|| node.comment.clone());
        }

        let mut vary_as_to_format_variant = default_vary_as_to_format_variant();
        let sh_var_nick = sh(DC_DC_FORMAT_VARIATION_NICKNAME);
        for (&(subj, prop), cands) in &index.single_props_by_subj_prop {
            if prop == sh_var_nick {
                for &(_, _, val_tok) in cands {
                    if let DcShorthand::Long(str_id) = val_tok {
                        if let Some(nick) = index.string_by_node_id.get(&str_id)
                        {
                            vary_as_to_format_variant
                                .insert(nick.clone(), subj);
                        }
                    }
                }
            }
        }

        let mut stable_ident_to_shorthand = HashMap::from([
            ("Integer".to_string(), DcShorthand::Format(199)),
            ("Natural0".to_string(), DcShorthand::Format(200)),
            ("Natural1".to_string(), DcShorthand::Format(351)),
        ]);
        for (&(subj, prop), &(ident_has_a_id, _, val_tok)) in
            &index.active_single_props
        {
            if prop == sh(DC_PROGRAMMATIC_IDENTIFIER) {
                if let DcShorthand::Long(str_id) = val_tok
                    && let Some(ident) = index.string_by_node_id.get(&str_id)
                    && let Some(&stable_stmt_id) =
                        index.active_direct_stmts.get(&(
                            sh(DC_IS_STABLE),
                            DcShorthand::Long(ident_has_a_id),
                            sh(DC_BOOLEAN_TRUE),
                        ))
                    && index.active_direct_stmts.contains_key(&(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(stable_stmt_id),
                        sh(DC_COLLECTIVE_TOOLBOX),
                    ))
                {
                    stable_ident_to_shorthand.insert(ident.clone(), subj);
                }
            }
        }

        let mut multi_props_all_by_key: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            Vec<crate::seed_graph::ActivePropertyValue>,
        > = BTreeMap::new();
        for (&(subj, prop), entries) in &index.multi_props_by_subj_prop {
            for &entry in entries {
                multi_props_all_by_key
                    .entry((subj, prop, entry.value))
                    .or_default()
                    .push(entry);
            }
        }
        for cands in multi_props_all_by_key.values_mut() {
            cands.sort_by_key(|c| c.has_val_id);
        }

        let value_node_by_tokens = index.build_value_node_by_tokens();

        Self {
            write_state,
            appended_count: 0,
            superseded_count: 0,
            retracted_count: 0,
            token_labels,
            string_by_node_id: index.string_by_node_id,
            value_node_by_tokens,
            seed_entity_ids: index.seed_entity_ids,
            entity_class_by_id: index.entity_class_by_id,
            active_single_props: index.active_single_props,
            single_props_by_subj_prop: index.single_props_by_subj_prop,
            active_multi_props: index.active_multi_props,
            multi_props_all_by_key,
            active_multi_preferred: index.active_multi_preferred,
            active_preferred: index.active_preferred,
            preferred_all_by_subj_val: index.preferred_all_by_subj_val,
            active_direct_stmts: index.active_direct_stmts,
            direct_stmts_all: index.direct_stmts_all,
            active_for_each_stmts: index.active_for_each_stmts,
            for_each_stmts_all: index.for_each_stmts_all,
            orphaned_stmt_ids: index.orphaned_stmt_ids,
            stable_ident_to_shorthand,
            vary_as_to_format_variant,
        }
    }

    fn get_node(&self, node_id: u128) -> Option<&LedgerNode> {
        self.write_state.get_node(node_id)
    }

    fn is_manual_node(&self, node_id: u128) -> bool {
        self.write_state.is_manual_node(node_id)
    }

    fn ensure_can_modify_csv_node(
        &self,
        target_id: u128,
        action: &str,
    ) -> Result<()> {
        self.write_state.ensure_can_modify_target(
            target_id,
            NodeProvenance::Csv,
            "CSV reconciliation",
            action,
        )
    }

    #[cfg(test)]
    fn format_tokens_comment(&self, tokens: &[DcShorthand]) -> String {
        format_tokens_comment_with(&self.token_labels, tokens)
    }

    fn append_raw_node_with_policy(
        &mut self,
        tokens: Vec<DcShorthand>,
        policy: DuplicatePolicy<'_>,
        label: &str,
    ) -> Result<u128> {
        let next_id = self.write_state.validate_and_append_node(
            tokens,
            NodeProvenance::Csv,
            None,
            None,
            policy,
            label,
        )?;
        self.appended_count = self.appended_count.saturating_add(1);
        Ok(next_id)
    }

    fn append_statement_node(
        &mut self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> Result<u128> {
        let policy = if (verb == sh(DC_HAS_A) && obj != sh(DC_PREFERRED))
            || (verb == sh(DC_IS_INSTANCE_OF)
                && subj == sh(DC_ENCLOSING_DOCUMENT))
        {
            DuplicatePolicy::AllowDistinctInstance
        } else {
            DuplicatePolicy::ForbidActiveDuplicate
        };
        self.append_raw_node_with_policy(
            encode_statement_tokens(verb, subj, obj),
            policy,
            "statement",
        )
    }

    fn try_unretract_statement_node(
        &mut self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> Result<Option<u128>> {
        let tokens = encode_statement_tokens(verb, subj, obj);
        let Some((reactivated_id, _)) = self
            .write_state
            .try_unretract_matching_node(&tokens, NodeProvenance::Csv)?
        else {
            return Ok(None);
        };
        self.appended_count = self.appended_count.saturating_add(1);
        self.retracted_count = self.retracted_count.saturating_add(1);
        Ok(Some(reactivated_id))
    }

    fn try_unretract_property_pair(
        &mut self,
        subj: DcShorthand,
        prop: DcShorthand,
        val_tok: DcShorthand,
    ) -> Result<Option<(u128, u128)>> {
        let Some(pair) = self.write_state.try_unretract_property_pair(
            subj,
            prop,
            val_tok,
            NodeProvenance::Csv,
        )?
        else {
            return Ok(None);
        };
        self.appended_count = self.appended_count.saturating_add(2);
        self.retracted_count = self.retracted_count.saturating_add(2);
        Ok(Some(pair))
    }

    fn get_or_insert_value_node(
        &mut self,
        tokens: Vec<DcShorthand>,
        summary_label: String,
    ) -> Result<u128> {
        if let Some(&existing_id) = self.value_node_by_tokens.get(&tokens) {
            if !summary_label.is_empty() {
                self.token_labels
                    .entry(DcShorthand::Long(existing_id))
                    .or_insert(summary_label);
            }
            return Ok(existing_id);
        }
        if let Some((reactivated_id, _)) = self
            .write_state
            .try_unretract_matching_node(&tokens, NodeProvenance::Csv)?
        {
            self.appended_count = self.appended_count.saturating_add(1);
            self.retracted_count = self.retracted_count.saturating_add(1);
            self.value_node_by_tokens
                .insert(tokens.clone(), reactivated_id);
            if !summary_label.is_empty() {
                self.token_labels
                    .insert(DcShorthand::Long(reactivated_id), summary_label);
            }
            if let Some(decoded_str) = decode_string_value_tokens(&tokens) {
                self.string_by_node_id.insert(reactivated_id, decoded_str);
            }
            return Ok(reactivated_id);
        }
        let id = self.append_raw_node_with_policy(
            tokens.clone(),
            DuplicatePolicy::ForbidActiveDuplicate,
            "value node",
        )?;
        self.value_node_by_tokens.insert(tokens.clone(), id);
        if !summary_label.is_empty() {
            self.token_labels
                .insert(DcShorthand::Long(id), summary_label);
        }
        if let Some(decoded_str) = decode_string_value_tokens(&tokens) {
            self.string_by_node_id.insert(id, decoded_str);
        }
        Ok(id)
    }

    fn ensure_seed_entity(&mut self, key: &SeedEntityKey) -> Result<u128> {
        if let Some(&id) = self.seed_entity_ids.get(key) {
            return Ok(id);
        }
        let class_dc = key.class_dc();
        let entity_id = self.append_statement_node(
            sh(DC_IS_INSTANCE_OF),
            sh(DC_ENCLOSING_DOCUMENT),
            sh(class_dc),
        )?;
        self.seed_entity_ids.insert(key.clone(), entity_id);
        self.token_labels
            .insert(DcShorthand::Long(entity_id), key.comment());
        Ok(entity_id)
    }

    fn is_standalone_internable_frame(tokens: &[DcShorthand]) -> bool {
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_lit_close = sh(DC_END_LITERAL);
        let sh_escape = sh(DC_ESCAPE);
        (tokens.first() == Some(&sh_lit_open)
            && find_closed_delimited_span(tokens, 0, sh_lit_close, sh_escape)
                == Some(tokens.len().saturating_sub(1)))
            || crate::seed_graph::SeedGraphIndex::is_closed_comment_node(tokens)
            || crate::seed_graph::SeedGraphIndex::is_closed_identifier_node(
                tokens,
            )
    }

    fn unescape_frame_payload_for_bare_node(
        raw_inner: &[DcShorthand],
    ) -> Vec<DcShorthand> {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let mut out = Vec::with_capacity(raw_inner.len());
        let mut cur = 0usize;
        while let Some(&tok) = raw_inner.get(cur) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = raw_inner.get(cur.saturating_add(1)) {
                    if next_tok == sh_escape
                        && let Some(&esc_tok) =
                            raw_inner.get(cur.saturating_add(2))
                    {
                        if esc_tok == sh_escape || esc_tok == sh_quote_atom {
                            out.push(sh_escape);
                        }
                        out.push(esc_tok);
                        cur = cur.saturating_add(3);
                        continue;
                    }
                    out.push(next_tok);
                    cur = cur.saturating_add(2);
                } else {
                    cur = cur.saturating_add(1);
                }
                continue;
            }
            if tok == sh_escape {
                if let Some(&escaped) = raw_inner.get(cur.saturating_add(1)) {
                    if escaped == sh_escape || escaped == sh_quote_atom {
                        out.push(sh_escape);
                    }
                    out.push(escaped);
                    cur = cur.saturating_add(2);
                } else {
                    out.push(tok);
                    cur = cur.saturating_add(1);
                }
                continue;
            }
            out.push(tok);
            cur = cur.saturating_add(1);
        }
        out
    }

    /// Returns `(end_idx, Option<header_end_for_bare_or_zero_for_whole_frame>)`:
    /// - `Some((end_idx, None))` -> copy `tokens[idx..=end_idx]` verbatim without interning.
    /// - `Some((end_idx, Some(0)))` -> intern whole `tokens[idx..=end_idx]` frame (e.g. `.WASM` `Routine` inside `1927..1928`).
    /// - `Some((end_idx, Some(header_end)))` (`header_end > idx`) -> keep `tokens[idx..header_end]` + `tokens[end_idx]` in parent and intern bare unescaped payload `tokens[header_end..end_idx]`.
    fn classify_internable_frame(
        tokens: &[DcShorthand],
        idx: usize,
        include_comments_and_idents: bool,
    ) -> Option<(usize, Option<usize>)> {
        use crate::seed_graph::SeedGraphIndex;

        let tok = *tokens.get(idx)?;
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
        let sh_escape = sh(DC_ESCAPE);

        if tok == sh_lit_open {
            let end_idx = find_closed_delimited_span(
                tokens,
                idx,
                sh_lit_close,
                sh_escape,
            )?;
            if tokens.get(idx.saturating_add(1)) == Some(&sh(DC_BEGIN_TYPE_DEF))
                && tokens.get(idx.saturating_add(2))
                    == Some(&sh(DC_TYPE_ROUTINE))
            {
                return Some((end_idx, Some(0)));
            }
            if SeedGraphIndex::is_atom_dc_literal_header(tokens, idx) {
                return Some((end_idx, None));
            }
            let header_end = if tokens.get(idx.saturating_add(1))
                == Some(&sh(DC_BEGIN_TYPE_DEF))
            {
                let Some(type_end) = SeedGraphIndex::find_matching_type_def_end(
                    tokens,
                    idx.saturating_add(1),
                    end_idx,
                ) else {
                    return Some((end_idx, None));
                };
                type_end.saturating_add(1)
            } else if let Some(&nx1) = tokens.get(idx.saturating_add(1))
                && (nx1 == sh(DC_TYPE_STRING)
                    || matches!(nx1, DcShorthand::Format(_)))
                && idx.saturating_add(2) <= end_idx
            {
                idx.saturating_add(2)
            } else {
                idx.saturating_add(1)
            };
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || raw_inner.first() == Some(&sh(DC_START_ENCAPSULATION_UTF8))
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        if tok == sh_cmt_inline
            || tok == sh_cmt_nl
            || tok == sh_blk_inline
            || tok == sh_blk_nl
        {
            if !include_comments_and_idents {
                return None;
            }
            let close_tok = if tok == sh_cmt_inline || tok == sh_cmt_nl {
                sh_cmt_close
            } else {
                sh_blk_close
            };
            let end_idx =
                find_closed_delimited_span(tokens, idx, close_tok, sh_escape)?;
            let header_end = idx.saturating_add(1);
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        if tok == sh_ident_open {
            if !include_comments_and_idents {
                return None;
            }
            let end_idx = find_closed_delimited_span(
                tokens,
                idx,
                sh_ident_close,
                sh_escape,
            )?;
            let slice = tokens.get(idx..=end_idx)?;
            if !SeedGraphIndex::is_closed_identifier_node(slice) {
                return Some((end_idx, None));
            }
            let header_end = if let Some(&fmt_tok) =
                tokens.get(idx.saturating_add(1))
                && matches!(fmt_tok, DcShorthand::Format(_))
                && idx.saturating_add(2) < end_idx
            {
                idx.saturating_add(2)
            } else if tokens.get(idx.saturating_add(1))
                == Some(&sh(DC_BEGIN_TYPE_DEF))
                && let Some(type_end) =
                    SeedGraphIndex::find_matching_type_def_end(
                        tokens,
                        idx.saturating_add(1),
                        end_idx,
                    )
                && type_end.saturating_add(1) < end_idx
            {
                type_end.saturating_add(1)
            } else {
                idx.saturating_add(1)
            };
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        None
    }

    fn intern_embedded_frames_in_value_node(
        &mut self,
        tokens: &[DcShorthand],
    ) -> Result<Vec<DcShorthand>> {
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_ident_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_cmt_inline = sh(DC_BEGIN_SINGLE_LINE_COMMENT);
        let sh_cmt_nl = sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE);
        let sh_blk_inline = sh(DC_BEGIN_BLOCK_COMMENT);
        let sh_blk_nl = sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE);
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_atom = sh(DC_EVALUATE_VALUE_AS_ATOM);

        // Standalone `[string]` (`Dc 260..261`), standalone comment
        // (`246/247..248`, `249/250..251`), or standalone identifier (`270..271`)
        // nodes must keep their frame verbatim rather than self-interning.
        if Self::is_standalone_internable_frame(tokens) {
            return Ok(tokens.to_vec());
        }
        if !tokens.iter().any(|&t| {
            t == sh_lit_open
                || t == sh_ident_open
                || t == sh_cmt_inline
                || t == sh_cmt_nl
                || t == sh_blk_inline
                || t == sh_blk_nl
        }) {
            return Ok(tokens.to_vec());
        }

        let mut out = Vec::with_capacity(tokens.len());
        let mut idx = 0usize;
        while let Some(&tok) = tokens.get(idx) {
            if tok == sh_escape || tok == sh_quote_atom {
                out.push(tok);
                if let Some(&escaped) = tokens.get(idx.saturating_add(1)) {
                    out.push(escaped);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            if out.last().copied() != Some(sh_atom)
                && let Some((end_idx, mode)) =
                    Self::classify_internable_frame(tokens, idx, true)
                && let Some(frame_slice) = tokens.get(idx..=end_idx)
            {
                match mode {
                    None => out.extend_from_slice(frame_slice),
                    Some(0) => {
                        let interned_id = self.get_or_insert_value_node(
                            frame_slice.to_vec(),
                            String::new(),
                        )?;
                        out.push(DcShorthand::Long(interned_id));
                    }
                    Some(header_end) => {
                        let header_slice = tokens
                            .get(idx..header_end)
                            .context("Invalid frame header slice")?;
                        let raw_inner = tokens
                            .get(header_end..end_idx)
                            .context("Invalid frame inner slice")?;
                        let closer_tok = *tokens
                            .get(end_idx)
                            .context("Invalid frame closer index")?;
                        let bare_tokens =
                            Self::unescape_frame_payload_for_bare_node(
                                raw_inner,
                            );
                        let interned_id = self.get_or_insert_value_node(
                            bare_tokens,
                            String::new(),
                        )?;
                        out.extend_from_slice(header_slice);
                        out.push(DcShorthand::Long(interned_id));
                        out.push(closer_tok);
                    }
                }
                idx = end_idx.saturating_add(1);
                continue;
            }
            out.push(tok);
            idx = idx.saturating_add(1);
        }
        Ok(out)
    }

    fn canonicalize_multi_prop_value_tok(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
        val_tok: DcShorthand,
    ) -> DcShorthand {
        if self
            .multi_props_all_by_key
            .contains_key(&(subj, prop, val_tok))
        {
            return val_tok;
        }
        for &(s, p, existing_val) in self.multi_props_all_by_key.keys() {
            if s == subj
                && p == prop
                && self
                    .write_state
                    .are_active_values_equivalent(existing_val, val_tok)
            {
                return existing_val;
            }
        }
        val_tok
    }

    fn canonicalize_preferred_value_tok(
        &self,
        subj: DcShorthand,
        val_tok: DcShorthand,
    ) -> DcShorthand {
        if self.active_preferred.contains_key(&(subj, val_tok)) {
            return val_tok;
        }
        for &(s, existing_val) in self.active_preferred.keys() {
            if s == subj
                && self
                    .write_state
                    .are_active_values_equivalent(existing_val, val_tok)
            {
                return existing_val;
            }
        }
        val_tok
    }

    fn resolve_value_spec(&mut self, spec: &ValueSpec) -> Result<DcShorthand> {
        match spec {
            ValueSpec::Direct(shorthand) => Ok(*shorthand),
            ValueSpec::SeedEntity(key) => {
                let id = self.ensure_seed_entity(key)?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::ValueNode { tokens, comment } => {
                // 1. Exact raw token match.
                if let Some(&existing_id) =
                    self.value_node_by_tokens.get(tokens)
                {
                    self.token_labels
                        .entry(DcShorthand::Long(existing_id))
                        .or_insert_with(|| comment.clone());
                    return Ok(DcShorthand::Long(existing_id));
                }

                // 2. Expanded-equivalence active match (prefers newest active ID
                // across whole-frame and bare-payload representations, guaranteeing
                // zero churn on untouched historical graph nodes).
                let expanded = self.write_state.expand_tokens_active(tokens);
                if let Some(existing_id) = self
                    .write_state
                    .find_active_value_by_expanded_tokens(&expanded)
                {
                    self.token_labels
                        .entry(DcShorthand::Long(existing_id))
                        .or_insert_with(|| comment.clone());
                    return Ok(DcShorthand::Long(existing_id));
                }

                // 3. Expanded-equivalence retracted match (cancel Dc 592).
                if let Some((reactivated_id, _)) = self
                    .write_state
                    .try_unretract_matching_expanded_value_node(
                        &expanded,
                        NodeProvenance::Csv,
                    )?
                {
                    self.appended_count = self.appended_count.saturating_add(1);
                    self.retracted_count =
                        self.retracted_count.saturating_add(1);
                    if let Some(reactivated_tokens) =
                        self.get_node(reactivated_id).map(|n| n.tokens.clone())
                    {
                        self.value_node_by_tokens
                            .insert(reactivated_tokens.clone(), reactivated_id);
                        if let Some(decoded_str) =
                            decode_string_value_tokens(&reactivated_tokens)
                        {
                            self.string_by_node_id
                                .insert(reactivated_id, decoded_str);
                        }
                    }
                    self.token_labels.insert(
                        DcShorthand::Long(reactivated_id),
                        comment.clone(),
                    );
                    return Ok(DcShorthand::Long(reactivated_id));
                }

                // 6. Genuinely new or edited value node: intern frames and append.
                let normalized_tokens =
                    self.intern_embedded_frames_in_value_node(tokens)?;
                let id = self.get_or_insert_value_node(
                    normalized_tokens,
                    comment.clone(),
                )?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::PatternNode { rule, comment } => {
                let tokens = self.encode_syntax_rule_tokens(rule)?;
                let id =
                    self.get_or_insert_value_node(tokens, comment.clone())?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::FormatExprNode { expr, raw_comment } => {
                let tokens = self.encode_format_expr_tokens(expr)?;
                if tokens.len() == 1 {
                    if let Some(&single) = tokens.first() {
                        return Ok(single);
                    }
                }
                let id =
                    self.get_or_insert_value_node(tokens, raw_comment.clone())?;
                Ok(DcShorthand::Long(id))
            }
        }
    }

    fn encode_syntax_rule_tokens(
        &mut self,
        rule: &DcSyntaxRule,
    ) -> Result<Vec<DcShorthand>> {
        let mut tokens = Vec::new();
        self.encode_syntax_pattern_tokens(&rule.pattern, &mut tokens)?;
        if let Some(action) = &rule.action {
            self.encode_syntax_action_tokens(action, &mut tokens)?;
        }
        if tokens.is_empty() {
            tokens.push(sh(DC_SELF_REFERENCE));
        }
        Ok(tokens)
    }

    fn encode_syntax_pattern_tokens(
        &mut self,
        pattern: &SyntaxPattern,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match pattern {
            SyntaxPattern::Sequence(elements) => {
                for elem in elements {
                    self.encode_syntax_element_tokens(elem, out)?;
                }
            }
            SyntaxPattern::Alternation(branches) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_ALTERNATION));
                for branch in branches {
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    self.encode_syntax_pattern_tokens(branch, out)?;
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }
        Ok(())
    }

    fn encode_syntax_element_tokens(
        &mut self,
        elem: &SyntaxElement,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match &elem.term {
            SyntaxTerm::SelfChar => {
                out.push(sh(DC_SELF_REFERENCE));
            }
            SyntaxTerm::CharRef(target) => {
                push_pattern_char_target(out, target);
            }
            SyntaxTerm::CharRange { start, end } => {
                out.push(sh(DC_VALUE_RANGE));
                out.push(sh(DC_TYPE_ATOM_DC));
                push_pattern_char_target(out, start);
                push_pattern_char_target(out, end);
            }
            SyntaxTerm::CharSet { negated, members } => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(if *negated {
                    DC_NEGATED_PATTERN
                } else {
                    DC_PATTERN_ALTERNATION
                }));
                for member in members {
                    push_pattern_char_target(out, member);
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            SyntaxTerm::RuleRef { target } => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_SUBPATTERN_MATCH));
                push_pattern_char_target(out, target);
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            SyntaxTerm::NamedConstruct {
                name,
                subtype,
                capture_var,
            } => {
                if name == "script" {
                    let Some(script_name) = subtype
                        .as_ref()
                        .and_then(SubtypeConstraint::as_target_str)
                    else {
                        bail!("Missing script name in [script:...] construct");
                    };
                    let normalized_script = if script_name.starts_with('.') {
                        script_name.to_string()
                    } else {
                        format!(".{script_name}")
                    };
                    let construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::Script(normalized_script),
                    )?;
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    out.push(sh(DC_SUBPATTERN_MATCH));
                    out.push(DcShorthand::Long(construct_id));
                    if let Some(var) = capture_var {
                        let var_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(var),
                            format!("${var}"),
                        )?;
                        out.push(sh(DC_PATTERN_CAPTURE));
                        out.push(DcShorthand::Long(var_id));
                    }
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                } else {
                    let construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::NamedConstruct(name.clone()),
                    )?;
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    out.push(sh(DC_SUBPATTERN_MATCH));
                    if let Some(sub) = subtype {
                        out.push(sh(DC_TYPE_UNION));
                        out.push(DcShorthand::Long(construct_id));
                        self.encode_named_construct_subtype_tokens(
                            name, sub, out,
                        )?;
                    } else {
                        out.push(DcShorthand::Long(construct_id));
                    }
                    if let Some(var) = capture_var {
                        let var_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(var),
                            format!("${var}"),
                        )?;
                        out.push(sh(DC_PATTERN_CAPTURE));
                        out.push(DcShorthand::Long(var_id));
                    }
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                }
            }
            SyntaxTerm::Group(inner) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                self.encode_syntax_pattern_tokens(inner, out)?;
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }

        match elem.quantifier {
            Quantifier::ExactOne => {}
            Quantifier::ZeroOrMore => {
                let zero_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(0),
                    "0".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(zero_id));
                out.push(sh(DC_OPTIONAL_ABSENT));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::OneOrMore => {
                let one_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(1),
                    "1".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(one_id));
                out.push(sh(DC_OPTIONAL_ABSENT));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::Optional => {
                let zero_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(0),
                    "0".to_string(),
                )?;
                let one_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(1),
                    "1".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(zero_id));
                out.push(DcShorthand::Long(one_id));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::Range { min, max } => {
                // Reason for fallback: usize quantifier bounds always fit in u128 on all targets.
                let min_u128 = u128::try_from(min).unwrap_or(0);
                let min_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(min_u128),
                    min.to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(min_id));
                if let Some(max_val) = max {
                    // Reason for fallback: usize quantifier bounds always fit in u128 on all targets.
                    let max_u128 = u128::try_from(max_val).unwrap_or(0);
                    let max_id = self.get_or_insert_value_node(
                        encode_integer_value_tokens(max_u128),
                        max_val.to_string(),
                    )?;
                    out.push(DcShorthand::Long(max_id));
                } else {
                    out.push(sh(DC_OPTIONAL_ABSENT));
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }
        Ok(())
    }

    fn encode_named_construct_subtype_tokens(
        &mut self,
        name: &str,
        sub: &SubtypeConstraint,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match sub {
            SubtypeConstraint::BoundVar(var_name) => {
                let var_id = self.get_or_insert_value_node(
                    encode_string_value_tokens(var_name),
                    format!("${var_name}"),
                )?;
                out.push(sh(DC_REFERENCE_BOUND_VALUE));
                out.push(DcShorthand::Long(var_id));
                Ok(())
            }
            SubtypeConstraint::Data { format, bytes, .. } => {
                match (format, bytes) {
                    (Some(fmt), Some(bytes)) => {
                        let fmt_sh = self
                            .resolve_stable_format_or_shorthand(fmt, "data")?;
                        // Reason for fallback: usize byte length fits in u128 on all targets.
                        let bytes_u128 = u128::try_from(*bytes).unwrap_or(0);
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(bytes_u128),
                            bytes.to_string(),
                        )?;
                        out.push(sh(DC_TYPE_UNION));
                        out.push(fmt_sh);
                        out.push(sh(DC_DATA_BYTE_LENGTH));
                        out.push(DcShorthand::Long(int_id));
                        Ok(())
                    }
                    (None, Some(bytes)) => {
                        // Reason for fallback: usize byte length fits in u128 on all targets.
                        let bytes_u128 = u128::try_from(*bytes).unwrap_or(0);
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(bytes_u128),
                            bytes.to_string(),
                        )?;
                        out.push(sh(DC_DATA_BYTE_LENGTH));
                        out.push(DcShorthand::Long(int_id));
                        Ok(())
                    }
                    (Some(fmt), None) => {
                        let fmt_sh = self
                            .resolve_stable_format_or_shorthand(fmt, "data")?;
                        out.push(fmt_sh);
                        Ok(())
                    }
                    (None, None) => {
                        bail!("Empty [data:] constraint");
                    }
                }
            }
            SubtypeConstraint::Number(num) => {
                self.encode_number_subtype_tokens(num, out)
            }
            SubtypeConstraint::LengthRange { min, max } => {
                let min_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(*min),
                    min.to_string(),
                )?;
                let max_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(*max),
                    max.to_string(),
                )?;
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(min_id));
                out.push(DcShorthand::Long(max_id));
                Ok(())
            }
            SubtypeConstraint::Pattern(nested_pat) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                self.encode_syntax_pattern_tokens(nested_pat, out)?;
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                Ok(())
            }
            SubtypeConstraint::Target(trimmed) => {
                if trimmed == "Routine" {
                    out.push(sh(DC_TYPE_ROUTINE));
                    return Ok(());
                }
                if let Ok(shorthand) = DcShorthand::parse(trimmed)
                    && matches!(
                        shorthand,
                        DcShorthand::Format(_) | DcShorthand::Short(_)
                    )
                {
                    out.push(shorthand);
                    return Ok(());
                }
                if name == "list" || name.starts_with("list(") {
                    if trimmed == "Semantic:fileflag" {
                        let script_id =
                            self.ensure_seed_entity(&SeedEntityKey::Script(
                                ".Semantic:fileflag".to_string(),
                            ))?;
                        out.push(DcShorthand::Long(script_id));
                        return Ok(());
                    }
                    let elem_construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::NamedConstruct(trimmed.to_string()),
                    )?;
                    out.push(DcShorthand::Long(elem_construct_id));
                    return Ok(());
                }
                if name == "format" || name == "type" || name == "typed_data" {
                    let script_name = if trimmed.starts_with('.') {
                        trimmed.to_string()
                    } else if trimmed.starts_with("Formats:") {
                        format!(".{trimmed}")
                    } else {
                        format!(".Formats:{trimmed}")
                    };
                    let script_id = self.ensure_seed_entity(
                        &SeedEntityKey::Script(script_name),
                    )?;
                    out.push(DcShorthand::Long(script_id));
                    return Ok(());
                }
                bail!(
                    "Unsupported structured subtype constraint '[{name}:{trimmed}]'"
                )
            }
        }
    }

    fn resolve_stable_format_or_shorthand(
        &self,
        raw: &str,
        context_construct: &str,
    ) -> Result<DcShorthand> {
        if let Some(&shorthand) = self.stable_ident_to_shorthand.get(raw) {
            return Ok(shorthand);
        }
        let parsed = DcShorthand::parse(raw).with_context(|| {
            format!(
                "Unsupported [{context_construct}:{raw}] format reference (must be a format shorthand f<N> or a @stable_ident() identifier)"
            )
        })?;
        ensure!(
            matches!(parsed, DcShorthand::Format(_)),
            "Expected Format shorthand in [{context_construct}:{raw}], found {parsed}"
        );
        Ok(parsed)
    }

    fn encode_number_subtype_tokens(
        &mut self,
        num: &NumberSubtypeConstraint,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        if let (Some(fmt), None, None) =
            (&num.format, num.lower_bound, num.upper_bound)
        {
            let fmt_sh =
                self.resolve_stable_format_or_shorthand(fmt, "number")?;
            out.push(fmt_sh);
            return Ok(());
        }

        let domain_tok = if let Some(part) = &num.format {
            self.resolve_stable_format_or_shorthand(part, "number")
                .with_context(|| {
                    format!(
                        "Unsupported clause '{part}' in [number:{}] subtype constraint",
                        num.format_dsl()
                    )
                })?
        } else {
            sh(DC_TYPE_NUMBER)
        };

        out.push(sh(DC_VALUE_RANGE));
        out.push(domain_tok);
        for bound_opt in [num.lower_bound, num.upper_bound] {
            match bound_opt {
                None => {
                    out.push(sh(DC_OPTIONAL_ABSENT));
                }
                Some((is_exclusive, bound_val)) => {
                    if is_exclusive {
                        out.push(sh(DC_EXCLUSIVE_RANGE_ENDPOINT));
                    }
                    let bound_id = self.get_or_insert_value_node(
                        bound_val.encode_tokens(),
                        bound_val.summary_label(),
                    )?;
                    out.push(DcShorthand::Long(bound_id));
                }
            }
        }
        Ok(())
    }

    fn encode_syntax_action_tokens(
        &mut self,
        action: &SyntaxAction,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        let method_id = self.get_or_insert_value_node(
            encode_string_value_tokens(&action.method),
            format!("{:?}", action.method),
        )?;
        out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
        out.push(sh(DC_PATTERN_REPLACEMENT));
        out.push(sh(DC_ROUTINE_INVOCATION));
        out.push(DcShorthand::Long(method_id));
        for arg in &action.args {
            match arg {
                ActionArg::Variable(var) => {
                    let var_id = self.get_or_insert_value_node(
                        encode_string_value_tokens(var),
                        format!("${var}"),
                    )?;
                    out.push(sh(DC_REFERENCE_NAMED_OBJECT));
                    out.push(DcShorthand::Long(var_id));
                }
                ActionArg::Literal(lit) => {
                    let lit_id = self.get_or_insert_value_node(
                        encode_string_value_tokens(lit),
                        format!("{lit:?}"),
                    )?;
                    out.push(DcShorthand::Long(lit_id));
                }
            }
        }
        out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
        Ok(())
    }

    fn encode_format_expr_tokens(
        &mut self,
        expr: &FormatExpr,
    ) -> Result<Vec<DcShorthand>> {
        let dc_tokens = encode_dc_stream(expr);
        let sh_begin_param = sh(DC_BEGIN_PARAMETER);
        let mut shorthands = Vec::with_capacity(dc_tokens.len());
        let mut prev_sh = None;
        for tok in dc_tokens {
            match tok {
                DcToken::Dc(shorthand) => {
                    shorthands.push(shorthand);
                    prev_sh = Some(shorthand);
                }
                DcToken::NamedType(name) => {
                    if prev_sh == Some(sh_begin_param) {
                        if let Some(&variant_sh) =
                            self.vary_as_to_format_variant.get(&name)
                        {
                            shorthands.push(variant_sh);
                            prev_sh = Some(variant_sh);
                            continue;
                        }
                    }
                    let seed_key = SeedEntityKey::NamedConstruct(name.clone());
                    let resolved = if let Some(&construct_id) =
                        self.seed_entity_ids.get(&seed_key)
                    {
                        DcShorthand::Long(construct_id)
                    } else if let Ok(int_val) = name.parse::<u128>() {
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(int_val),
                            int_val.to_string(),
                        )?;
                        DcShorthand::Long(int_id)
                    } else {
                        // Reason for fallback: unquoted literal names are used as-is; quoted strings unescape interior quotes.
                        let clean = name
                            .strip_prefix('"')
                            .and_then(|s| s.strip_suffix('"'))
                            .map_or_else(
                                || name.clone(),
                                |s| s.replace("\\\"", "\""),
                            );
                        let str_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(&clean),
                            format!("{clean:?}"),
                        )?;
                        DcShorthand::Long(str_id)
                    };
                    shorthands.push(resolved);
                    prev_sh = Some(resolved);
                }
            }
        }
        Ok(shorthands)
    }

    fn apply_desired_state(
        &mut self,
        mut desired: DesiredDatasetState,
    ) -> Result<()> {
        for (ident, subj) in &desired.stable_ident_to_shorthand {
            self.stable_ident_to_shorthand.insert(ident.clone(), *subj);
        }
        for (nick, variant_sh) in &desired.vary_as_to_format_variant {
            self.vary_as_to_format_variant
                .insert(nick.clone(), *variant_sh);
        }

        // 0. Collect any orphaned CSV-owned structural statement nodes for retraction.
        let mut retract_targets: BTreeSet<u128> = BTreeSet::new();
        for stmt_id in std::mem::take(&mut self.orphaned_stmt_ids) {
            if !self.is_manual_node(stmt_id) {
                retract_targets.insert(stmt_id);
            }
        }

        // 1. Ensure all seed classification entities exist and add their label/syntax properties.
        for seed_key in &desired.seed_entities {
            let entity_id = self.ensure_seed_entity(seed_key)?;
            let subj = DcShorthand::Long(entity_id);
            let label_prop = sh(seed_key.label_prop_dc());
            let label = seed_key.label();
            desired.single_properties.insert(
                (subj, label_prop),
                (
                    make_string_value_spec(label),
                    format!("{} = {label:?}", seed_key.comment()),
                ),
            );
            if let SeedEntityKey::Script(script_name) = seed_key {
                if let Some((parent_prefix, _)) = script_name.rsplit_once(':') {
                    if !parent_prefix.is_empty() {
                        let parent_key =
                            SeedEntityKey::Script(parent_prefix.to_string());
                        let parent_id = self.ensure_seed_entity(&parent_key)?;
                        desired.direct_statements.insert(
                            (
                                sh(DC_IS_SUBTYPE_OF),
                                subj,
                                ValueSpec::Direct(DcShorthand::Long(parent_id)),
                            ),
                            format!("{script_name} subtype of {parent_prefix}"),
                        );
                    }
                }
            } else if let SeedEntityKey::UnicodeVersion(ver_ident) = seed_key
                && let Some(ver_num) = ver_ident.strip_prefix("Unicode-")
            {
                let display_name = format!("Unicode {ver_num}");
                desired.single_properties.insert(
                    (subj, sh(DC_CANONICAL_NAME)),
                    (
                        make_string_value_spec(&display_name),
                        format!("{} canonical name = {display_name:?}", seed_key.comment()),
                    ),
                );
            }
        }

        // Add syntax rules and descriptions for named syntax constructs (`README-named-types.csv`).
        for (name, (pattern, raw_str)) in &desired.named_construct_rules {
            let seed_key = SeedEntityKey::NamedConstruct(name.clone());
            let entity_id = self.ensure_seed_entity(&seed_key)?;
            let subj = DcShorthand::Long(entity_id);
            let rule = DcSyntaxRule {
                pattern: pattern.clone(),
                action: None,
                raw: raw_str.clone(),
            };
            desired.single_properties.insert(
                (subj, sh(DC_SYNTAX_RULE)),
                (
                    ValueSpec::PatternNode {
                        rule: Box::new(rule),
                        comment: format!("[{name}] {raw_str}"),
                    },
                    format!("Syntax rule ([{name}], {raw_str})"),
                ),
            );
            if let Some(desc) = desired.named_construct_descriptions.get(name) {
                desired.single_properties.insert(
                    (subj, sh(DC_DESCRIPTION)),
                    (
                        make_string_value_spec(desc),
                        format!("Description ([{name}])"),
                    ),
                );
            }
        }

        let mut seed_entity_id_set: HashSet<u128> =
            self.seed_entity_ids.values().copied().collect();
        seed_entity_id_set.extend(self.entity_class_by_id.keys().copied());

        for (&entity_id, (class_spec, label)) in &desired.allocated_entities {
            let expected_class = self.resolve_value_spec(class_spec)?;
            let actual_class =
                self.entity_class_by_id.get(&entity_id).copied().with_context(
                    || {
                        format!(
                            "StageL entity l{entity_id} ({label}) is not an active entity node in the System graph; remove ': @dc l{entity_id}' and re-run validate-data-tables --write to allocate a valid ID"
                        )
                    },
                )?;
            ensure!(
                actual_class == expected_class,
                "StageL entity l{entity_id} ({label}) has ontological class {actual_class} in the System graph, which cannot be mutated in-place to {expected_class}; remove ': @dc l{entity_id}' to allocate a new entity and retract l{entity_id}"
            );
            self.token_labels
                .entry(DcShorthand::Long(entity_id))
                .or_insert_with(|| label.clone());
            seed_entity_id_set.insert(entity_id);
        }

        let existing_allocated_entities: Vec<u128> =
            self.entity_class_by_id.keys().copied().collect();
        for existing_id in existing_allocated_entities {
            if !desired.allocated_entities.contains_key(&existing_id)
                && !self.is_manual_node(existing_id)
            {
                self.entity_class_by_id.remove(&existing_id);
                retract_targets.insert(existing_id);
            }
        }

        let existing_seed_entities: Vec<(SeedEntityKey, u128)> = self
            .seed_entity_ids
            .iter()
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        for (seed_key, seed_id) in existing_seed_entities {
            if !desired.seed_entities.contains(&seed_key)
                && !self.is_manual_node(seed_id)
            {
                self.seed_entity_ids.remove(&seed_key);
                retract_targets.insert(seed_id);
            }
        }

        // 2. Resolve all desired single-valued properties and diff against active single-valued properties.
        let mut resolved_single: BTreeMap<
            (DcShorthand, DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for ((subj, prop), (val_spec, comment)) in &desired.single_properties {
            let val_tok = self.resolve_value_spec(val_spec)?;
            resolved_single.insert((*subj, *prop), (val_tok, comment.clone()));
        }

        // Retract removed single-valued properties on top-level/seed subjects (qualifiers on
        // multi-valued property statement nodes are reconciled in Step 3 / Step 3c).
        let existing_single_keys: Vec<(DcShorthand, DcShorthand)> =
            self.single_props_by_subj_prop.keys().copied().collect();
        for key in existing_single_keys {
            if matches!(key.0, DcShorthand::Long(id) if !seed_entity_id_set.contains(&id))
            {
                continue;
            }
            if !resolved_single.contains_key(&key) {
                self.active_single_props.remove(&key);
                if let Some(cands) = self.single_props_by_subj_prop.remove(&key)
                {
                    for (has_a_id, has_val_id, val_tok) in cands {
                        if self.is_manual_node(has_a_id)
                            || self.is_manual_node(has_val_id)
                        {
                            self.active_single_props
                                .insert(key, (has_a_id, has_val_id, val_tok));
                            continue;
                        }
                        retract_targets.insert(has_val_id);
                        retract_targets.insert(has_a_id);
                    }
                }
            }
        }

        // Insert or update (`591` `Supersedes`) single-valued properties, retracting any duplicate
        // active assignments for the same `(subj, prop)`.
        for ((subj, prop), (val_tok, _comment)) in resolved_single {
            if let Some(mut cands) =
                self.single_props_by_subj_prop.remove(&(subj, prop))
                && !cands.is_empty()
            {
                cands.sort_by_key(|&(_, has_val_id, _)| has_val_id);
                // Reason for fallback: if no candidate already has an active-equivalent value to `val_tok`, supersede the earliest candidate.
                let keep_idx = cands
                    .iter()
                    .position(|&(_, _, v)| {
                        self.write_state
                            .are_active_values_equivalent(v, val_tok)
                    })
                    .unwrap_or(0);
                let kept_has_a_id = cands.get(keep_idx).map(|&(id, _, _)| id);
                for (idx, &(other_has_a_id, other_has_val_id, _)) in
                    cands.iter().enumerate()
                {
                    if idx != keep_idx
                        && !self.is_manual_node(other_has_a_id)
                        && !self.is_manual_node(other_has_val_id)
                    {
                        retract_targets.insert(other_has_val_id);
                        if Some(other_has_a_id) != kept_has_a_id {
                            retract_targets.insert(other_has_a_id);
                        }
                    }
                }
                if let Some(&(has_a_id, old_has_val_id, old_val_tok)) =
                    cands.get(keep_idx)
                {
                    let expected_has_a =
                        encode_statement_tokens(sh(DC_HAS_A), subj, prop);
                    let has_a_matches = self
                        .get_node(has_a_id)
                        .is_some_and(|n| n.tokens == expected_has_a);
                    if !has_a_matches
                        && !self.is_manual_node(has_a_id)
                        && !self.is_manual_node(old_has_val_id)
                    {
                        let new_has_a_id = self.append_statement_node(
                            sh(DC_HAS_A),
                            subj,
                            prop,
                        )?;
                        self.supersede_node(new_has_a_id, has_a_id)?;
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(new_has_a_id),
                            val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (subj, prop),
                            (new_has_a_id, new_has_val_id, val_tok),
                        );
                    } else if self
                        .write_state
                        .are_active_values_equivalent(old_val_tok, val_tok)
                    {
                        self.active_single_props.insert(
                            (subj, prop),
                            (has_a_id, old_has_val_id, old_val_tok),
                        );
                    } else {
                        ensure!(
                            !self.is_manual_node(has_a_id)
                                && !self.is_manual_node(old_has_val_id),
                            "Cross-ownership conflict: CSV reconciliation for single-valued property ({subj}, {prop}) with value {val_tok} conflicts with active manual node l{has_a_id}/l{old_has_val_id} (value {old_val_tok})"
                        );
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(has_a_id),
                            val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (subj, prop),
                            (has_a_id, new_has_val_id, val_tok),
                        );
                    }
                }
            } else {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) =
                    self.try_unretract_property_pair(subj, prop, val_tok)?
                {
                    (ha_id, hv_id)
                } else {
                    let ha_id =
                        self.append_statement_node(sh(DC_HAS_A), subj, prop)?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_single_props
                    .insert((subj, prop), (has_a_id, has_val_id, val_tok));
            }
        }

        // 3. Resolve and diff multi-valued properties.
        let mut resolved_multi: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            (Option<String>, String),
        > = BTreeMap::new();
        for ((subj, prop, val_spec), comment) in &desired.multi_properties {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            let raw_source = match val_spec {
                ValueSpec::PatternNode { rule, .. } => Some(rule.raw.clone()),
                _ => None,
            };
            resolved_multi
                .insert((*subj, *prop, val_tok), (raw_source, comment.clone()));
        }

        let mut resolved_multi_pref: BTreeSet<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
        )> = BTreeSet::new();
        for (subj, prop, val_spec) in &desired.preferred_multi_properties {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            resolved_multi_pref.insert((*subj, *prop, val_tok));
        }

        let mut desired_multi_quals: BTreeMap<
            ((DcShorthand, DcShorthand, DcShorthand), DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for (((subj, prop, val_spec), qual_prop), (qual_val_spec, comment)) in
            &desired.multi_property_single_qualifiers
        {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            let qual_val_tok = self.resolve_value_spec(qual_val_spec)?;
            desired_multi_quals.insert(
                ((*subj, *prop, val_tok), *qual_prop),
                (qual_val_tok, comment.clone()),
            );
        }

        // Deduplicate any multiple active `(has_a_id, has_val_id)` pairs for the same `(subj, prop, val_tok)`.
        for (key, cands) in std::mem::take(&mut self.multi_props_all_by_key) {
            if cands.is_empty() {
                continue;
            }
            let keep_idx = if cands.len() > 1 {
                let mut best_idx = 0usize;
                let mut best_score = 0usize;
                for (idx, cand) in cands.iter().enumerate() {
                    let mut score = usize::from(
                        cand.preferred_id.is_some()
                            == resolved_multi_pref.contains(&key),
                    );
                    for ((q_key, qual_prop), (desired_q_val, _)) in
                        &desired_multi_quals
                    {
                        if q_key == &key
                            && self
                                .single_props_by_subj_prop
                                .get(&(
                                    DcShorthand::Long(cand.has_a_id),
                                    *qual_prop,
                                ))
                                .is_some_and(|q_cands| {
                                    q_cands.iter().any(|&(_, _, v)| {
                                        self.write_state
                                            .are_active_values_equivalent(
                                                v,
                                                *desired_q_val,
                                            )
                                    })
                                })
                        {
                            score = score.saturating_add(1);
                        }
                    }
                    if idx == 0 || score > best_score {
                        best_score = score;
                        best_idx = idx;
                    }
                }
                best_idx
            } else {
                0usize
            };

            let kept_has_a_id = cands.get(keep_idx).map(|c| c.has_a_id);
            for (idx, cand) in cands.iter().enumerate() {
                if idx != keep_idx
                    && !self.is_manual_node(cand.has_a_id)
                    && !self.is_manual_node(cand.has_val_id)
                {
                    retract_targets.insert(cand.has_val_id);
                    if Some(cand.has_a_id) != kept_has_a_id {
                        if let Some(pref_id) = cand.preferred_id
                            && !self.is_manual_node(pref_id)
                        {
                            retract_targets.insert(pref_id);
                        }
                        let dup_qual_keys: Vec<(DcShorthand, DcShorthand)> =
                            self.single_props_by_subj_prop
                                .keys()
                                .filter(|&&(s, _)| {
                                    s == DcShorthand::Long(cand.has_a_id)
                                })
                                .copied()
                                .collect();
                        for qk in dup_qual_keys {
                            self.active_single_props.remove(&qk);
                            if let Some(q_cands) =
                                self.single_props_by_subj_prop.remove(&qk)
                            {
                                for (q_has_a_id, q_has_val_id, _) in q_cands {
                                    if !self.is_manual_node(q_has_a_id)
                                        && !self.is_manual_node(q_has_val_id)
                                    {
                                        retract_targets.insert(q_has_val_id);
                                        retract_targets.insert(q_has_a_id);
                                    }
                                }
                            }
                        }
                        retract_targets.insert(cand.has_a_id);
                    }
                }
            }

            if let Some(kept) = cands.get(keep_idx) {
                self.active_multi_props
                    .insert(key, (kept.has_a_id, kept.has_val_id));
                if let Some(pref_id) = kept.preferred_id {
                    self.active_multi_preferred.insert(key, pref_id);
                } else {
                    self.active_multi_preferred.remove(&key);
                }
            }
        }

        let mut removed_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(DcShorthand, u128, u128)>,
        > = BTreeMap::new();
        let existing_multi_keys: Vec<(DcShorthand, DcShorthand, DcShorthand)> =
            self.active_multi_props.keys().copied().collect();
        for key in existing_multi_keys {
            if !resolved_multi.contains_key(&key) {
                if let Some(&(has_a_id, has_val_id)) =
                    self.active_multi_props.get(&key)
                {
                    if self.is_manual_node(has_a_id)
                        || self.is_manual_node(has_val_id)
                    {
                        continue;
                    }
                }
                if let Some((has_a_id, has_val_id)) =
                    self.active_multi_props.remove(&key)
                {
                    removed_by_subj_prop
                        .entry((key.0, key.1))
                        .or_default()
                        .push((key.2, has_a_id, has_val_id));
                }
            }
        }

        let mut added_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(DcShorthand, Option<String>)>,
        > = BTreeMap::new();
        for ((subj, prop, val_tok), (raw_source, _comment)) in resolved_multi {
            if !self.active_multi_props.contains_key(&(subj, prop, val_tok)) {
                added_by_subj_prop
                    .entry((subj, prop))
                    .or_default()
                    .push((val_tok, raw_source));
            }
        }

        let mut all_multi_subj_props: BTreeSet<(DcShorthand, DcShorthand)> =
            removed_by_subj_prop.keys().copied().collect();
        all_multi_subj_props.extend(added_by_subj_prop.keys().copied());

        for (subj, prop) in all_multi_subj_props {
            // Reason for fallback: (subj, prop) may exist only in added_by_subj_prop, defaulting removed list to empty.
            let mut removed = removed_by_subj_prop
                .remove(&(subj, prop))
                .unwrap_or_default();
            // Sort by `has_a_id` so superseding preserves original statement order
            removed.sort_by_key(|&(_, has_a_id, _)| has_a_id);
            // Reason for fallback: (subj, prop) may exist only in removed_by_subj_prop, defaulting added list to empty.
            let mut added =
                added_by_subj_prop.remove(&(subj, prop)).unwrap_or_default();

            let mut superseded_pairs: Vec<(
                (u128, u128),
                (DcShorthand, DcShorthand),
            )> = Vec::new();

            // First pass: pair removed string value nodes whose text matches a new pattern's raw source
            let mut rem_idx = 0usize;
            while rem_idx < removed.len() {
                let Some(&(old_val_tok, has_a_id, old_has_val_id)) =
                    removed.get(rem_idx)
                else {
                    break;
                };
                let matched_add_idx =
                    if let DcShorthand::Long(old_node_id) = old_val_tok {
                        if let Some(old_str) =
                            self.string_by_node_id.get(&old_node_id)
                        {
                            added.iter().position(|(_, raw_opt)| {
                                raw_opt.as_deref() == Some(old_str.as_str())
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                if let Some(add_idx) = matched_add_idx {
                    let (new_val_tok, _) = added.remove(add_idx);
                    removed.remove(rem_idx);
                    superseded_pairs.push((
                        (has_a_id, old_has_val_id),
                        (old_val_tok, new_val_tok),
                    ));
                } else {
                    rem_idx = rem_idx.saturating_add(1);
                }
            }

            // Second pass: pair any remaining removed and added values on the same `(subj, prop)`
            while !removed.is_empty() && !added.is_empty() {
                let (old_val_tok, has_a_id, old_has_val_id) = removed.remove(0);
                let (new_val_tok, _) = added.remove(0);
                superseded_pairs.push((
                    (has_a_id, old_has_val_id),
                    (old_val_tok, new_val_tok),
                ));
            }

            superseded_pairs.sort_by_key(|&((has_a_id, _), _)| has_a_id);
            for ((has_a_id, old_has_val_id), (old_val_tok, new_val_tok)) in
                superseded_pairs
            {
                let new_has_val_id = self.append_statement_node(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a_id),
                    new_val_tok,
                )?;
                self.supersede_node(new_has_val_id, old_has_val_id)?;
                if let Some(pref_id) = self.active_multi_preferred.remove(&(
                    subj,
                    prop,
                    old_val_tok,
                )) {
                    self.active_multi_preferred
                        .insert((subj, prop, new_val_tok), pref_id);
                }
                self.active_multi_props.insert(
                    (subj, prop, new_val_tok),
                    (has_a_id, new_has_val_id),
                );
            }

            // Retract any leftover unpaired removed values (and any qualifiers on their `has_a_id`)
            for (old_val_tok, has_a_id, old_has_val_id) in removed {
                let has_a_still_used = self
                    .active_multi_props
                    .values()
                    .any(|&(kept_has_a_id, _)| kept_has_a_id == has_a_id);
                retract_targets.insert(old_has_val_id);
                if !has_a_still_used {
                    if let Some(pref_id) = self
                        .active_multi_preferred
                        .remove(&(subj, prop, old_val_tok))
                    {
                        retract_targets.insert(pref_id);
                    }
                    let qual_keys: Vec<(DcShorthand, DcShorthand)> = self
                        .single_props_by_subj_prop
                        .keys()
                        .filter(|&&(s, _)| s == DcShorthand::Long(has_a_id))
                        .copied()
                        .collect();
                    for qk in qual_keys {
                        self.active_single_props.remove(&qk);
                        if let Some(q_cands) =
                            self.single_props_by_subj_prop.remove(&qk)
                        {
                            for (q_has_a_id, q_has_val_id, _) in q_cands {
                                if !self.is_manual_node(q_has_a_id)
                                    && !self.is_manual_node(q_has_val_id)
                                {
                                    retract_targets.insert(q_has_val_id);
                                    retract_targets.insert(q_has_a_id);
                                }
                            }
                        }
                    }
                    retract_targets.insert(has_a_id);
                }
            }

            // Append or un-retract any leftover unpaired added values
            for (new_val_tok, _) in added {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) =
                    self.try_unretract_property_pair(subj, prop, new_val_tok)?
                {
                    (ha_id, hv_id)
                } else {
                    let ha_id =
                        self.append_statement_node(sh(DC_HAS_A), subj, prop)?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        new_val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_multi_props
                    .insert((subj, prop, new_val_tok), (has_a_id, has_val_id));
            }
        }

        // 3b. Diff `Dc 570` (`Preferred`) qualifiers on multi-valued properties.
        let existing_multi_pref_keys: Vec<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
        )> = self.active_multi_preferred.keys().copied().collect();
        for key in existing_multi_pref_keys {
            if !resolved_multi_pref.contains(&key) {
                if let Some(&pref_id) = self.active_multi_preferred.get(&key) {
                    if self.is_manual_node(pref_id) {
                        continue;
                    }
                }
                if let Some(pref_id) = self.active_multi_preferred.remove(&key)
                {
                    retract_targets.insert(pref_id);
                }
            }
        }

        for (subj, prop, val_tok) in resolved_multi_pref {
            if !self
                .active_multi_preferred
                .contains_key(&(subj, prop, val_tok))
            {
                if let Some(&(has_a_id, _)) =
                    self.active_multi_props.get(&(subj, prop, val_tok))
                {
                    let pref_id = if let Some(id) = self
                        .try_unretract_statement_node(
                            sh(DC_HAS_A),
                            DcShorthand::Long(has_a_id),
                            sh(DC_PREFERRED),
                        )? {
                        id
                    } else {
                        self.append_statement_node(
                            sh(DC_HAS_A),
                            DcShorthand::Long(has_a_id),
                            sh(DC_PREFERRED),
                        )?
                    };
                    self.active_multi_preferred
                        .insert((subj, prop, val_tok), pref_id);
                }
            }
        }

        // 3c. Resolve and diff single-valued qualifiers attached to multi-valued property statements.
        let mut resolved_qual_single: BTreeMap<
            (DcShorthand, DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for ((multi_key, qual_prop), (qual_val_tok, comment)) in
            desired_multi_quals
        {
            if let Some(&(has_a_id, _)) =
                self.active_multi_props.get(&multi_key)
            {
                resolved_qual_single.insert(
                    (DcShorthand::Long(has_a_id), qual_prop),
                    (qual_val_tok, comment),
                );
            }
        }

        let existing_qual_single_keys: Vec<(DcShorthand, DcShorthand)> = self
            .single_props_by_subj_prop
            .keys()
            .filter(|&&(s, _)| {
                matches!(s, DcShorthand::Long(id) if !seed_entity_id_set.contains(&id))
            })
            .copied()
            .collect();
        for key in existing_qual_single_keys {
            if !resolved_qual_single.contains_key(&key) {
                self.active_single_props.remove(&key);
                if let Some(cands) = self.single_props_by_subj_prop.remove(&key)
                {
                    for (has_a_id, has_val_id, val_tok) in cands {
                        if self.is_manual_node(has_a_id)
                            || self.is_manual_node(has_val_id)
                        {
                            self.active_single_props
                                .insert(key, (has_a_id, has_val_id, val_tok));
                            continue;
                        }
                        retract_targets.insert(has_val_id);
                        retract_targets.insert(has_a_id);
                    }
                }
            }
        }

        for ((qual_subj, qual_prop), (qual_val_tok, _comment)) in
            resolved_qual_single
        {
            if let Some(mut cands) = self
                .single_props_by_subj_prop
                .remove(&(qual_subj, qual_prop))
                && !cands.is_empty()
            {
                cands.sort_by_key(|&(_, has_val_id, _)| has_val_id);
                // Reason for fallback: if no candidate already has an active-equivalent value to `qual_val_tok`, supersede the earliest candidate.
                let keep_idx = cands
                    .iter()
                    .position(|&(_, _, v)| {
                        self.write_state
                            .are_active_values_equivalent(v, qual_val_tok)
                    })
                    .unwrap_or(0);
                let kept_has_a_id = cands.get(keep_idx).map(|&(id, _, _)| id);
                for (idx, &(other_has_a_id, other_has_val_id, _)) in
                    cands.iter().enumerate()
                {
                    if idx != keep_idx
                        && !self.is_manual_node(other_has_a_id)
                        && !self.is_manual_node(other_has_val_id)
                    {
                        retract_targets.insert(other_has_val_id);
                        if Some(other_has_a_id) != kept_has_a_id {
                            retract_targets.insert(other_has_a_id);
                        }
                    }
                }
                if let Some(&(kept_has_a_id, old_has_val_id, old_val_tok)) =
                    cands.get(keep_idx)
                {
                    let has_a_id = kept_has_a_id;
                    if self
                        .write_state
                        .are_active_values_equivalent(old_val_tok, qual_val_tok)
                    {
                        self.active_single_props.insert(
                            (qual_subj, qual_prop),
                            (has_a_id, old_has_val_id, old_val_tok),
                        );
                    } else {
                        ensure!(
                            !self.is_manual_node(has_a_id)
                                && !self.is_manual_node(old_has_val_id),
                            "Cross-ownership conflict: CSV reconciliation for qualifier ({qual_subj}, {qual_prop}) with value {qual_val_tok} conflicts with active manual node l{has_a_id}/l{old_has_val_id} (value {old_val_tok})"
                        );
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(has_a_id),
                            qual_val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (qual_subj, qual_prop),
                            (has_a_id, new_has_val_id, qual_val_tok),
                        );
                    }
                }
            } else {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) = self
                    .try_unretract_property_pair(
                        qual_subj,
                        qual_prop,
                        qual_val_tok,
                    )? {
                    (ha_id, hv_id)
                } else {
                    let ha_id = self.append_statement_node(
                        sh(DC_HAS_A),
                        qual_subj,
                        qual_prop,
                    )?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        qual_val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_single_props.insert(
                    (qual_subj, qual_prop),
                    (has_a_id, has_val_id, qual_val_tok),
                );
            }
        }

        // 4. Resolve and diff `<prefer>` replacements (`569` + `570`).
        for (key, triples) in
            std::mem::take(&mut self.preferred_all_by_subj_val)
        {
            if let Some(&first) = triples.first() {
                self.active_preferred.insert(key, first);
            }
            for &(dup_has_a_id, dup_has_val_id, dup_pref_id) in
                triples.iter().skip(1)
            {
                if !self.is_manual_node(dup_has_a_id)
                    && !self.is_manual_node(dup_has_val_id)
                    && !self.is_manual_node(dup_pref_id)
                {
                    retract_targets.insert(dup_pref_id);
                    retract_targets.insert(dup_has_val_id);
                    retract_targets.insert(dup_has_a_id);
                }
            }
        }

        let mut resolved_preferred: BTreeMap<
            (DcShorthand, DcShorthand),
            String,
        > = BTreeMap::new();
        for ((subj, val_spec), comment) in &desired.preferred_replacements {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok =
                self.canonicalize_preferred_value_tok(*subj, raw_val_tok);
            resolved_preferred.insert((*subj, val_tok), comment.clone());
        }

        let existing_pref_keys: Vec<(DcShorthand, DcShorthand)> =
            self.active_preferred.keys().copied().collect();
        for key in existing_pref_keys {
            if !resolved_preferred.contains_key(&key) {
                if let Some(&(has_a_id, has_val_id, pref_id)) =
                    self.active_preferred.get(&key)
                {
                    if self.is_manual_node(has_a_id)
                        || self.is_manual_node(has_val_id)
                        || self.is_manual_node(pref_id)
                    {
                        continue;
                    }
                }
                if let Some((has_a_id, has_val_id, pref_id)) =
                    self.active_preferred.remove(&key)
                {
                    retract_targets.insert(pref_id);
                    retract_targets.insert(has_val_id);
                    retract_targets.insert(has_a_id);
                }
            }
        }

        for ((subj, val_tok), _comment) in resolved_preferred {
            if !self.active_preferred.contains_key(&(subj, val_tok)) {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) = self
                    .try_unretract_property_pair(
                        subj,
                        sh(DC_REPLACEMENT),
                        val_tok,
                    )? {
                    (ha_id, hv_id)
                } else {
                    let ha_id = self.append_statement_node(
                        sh(DC_HAS_A),
                        subj,
                        sh(DC_REPLACEMENT),
                    )?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                let pref_id = if let Some(id) = self
                    .try_unretract_statement_node(
                        sh(DC_HAS_A),
                        DcShorthand::Long(has_a_id),
                        sh(DC_PREFERRED),
                    )? {
                    id
                } else {
                    self.append_statement_node(
                        sh(DC_HAS_A),
                        DcShorthand::Long(has_a_id),
                        sh(DC_PREFERRED),
                    )?
                };
                self.active_preferred
                    .insert((subj, val_tok), (has_a_id, has_val_id, pref_id));
            }
        }

        // 4b. Resolve and diff direct `Dc 638 "Distribute statement over each element"` statements.
        for (key, stmt_ids) in std::mem::take(&mut self.for_each_stmts_all) {
            if let Some(&last_id) = stmt_ids.last() {
                self.active_for_each_stmts.insert(key, last_id);
            }
            for &dup_stmt_id in stmt_ids
                .get(..stmt_ids.len().saturating_sub(1))
                .into_iter()
                .flatten()
            {
                if !self.is_manual_node(dup_stmt_id) {
                    retract_targets.insert(dup_stmt_id);
                }
            }
        }

        let mut resolved_for_each: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            (Vec<DcShorthand>, String),
        > = BTreeMap::new();
        for (
            (inner_verb, inner_subj, inner_obj_spec, list_type, spans),
            (ctx_specs, comment),
        ) in &desired.for_each_statements
        {
            let inner_obj_tok = self.resolve_value_spec(inner_obj_spec)?;
            let mut ctx_toks = Vec::with_capacity(ctx_specs.len());
            for ctx_spec in ctx_specs {
                ctx_toks.push(self.resolve_value_spec(ctx_spec)?);
            }
            resolved_for_each.insert(
                (
                    *inner_verb,
                    *inner_subj,
                    inner_obj_tok,
                    *list_type,
                    spans.clone(),
                ),
                (ctx_toks, comment.clone()),
            );
        }

        let existing_for_each_keys: Vec<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        )> = self.active_for_each_stmts.keys().cloned().collect();
        for key in existing_for_each_keys {
            if !resolved_for_each.contains_key(&key) {
                if let Some(&stmt_id) = self.active_for_each_stmts.get(&key)
                    && self.is_manual_node(stmt_id)
                {
                    continue;
                }
                if let Some(stmt_id) = self.active_for_each_stmts.remove(&key) {
                    retract_targets.insert(stmt_id);
                }
            }
        }

        let mut for_each_context_statements: Vec<(
            (DcShorthand, DcShorthand, DcShorthand),
            String,
        )> = Vec::new();
        for (key, (ctx_toks, _comment)) in resolved_for_each {
            let expected_tokens = encode_for_each_statement_spans(
                key.0, key.1, key.2, key.3, &key.4,
            );
            let active_stmt_id = if let Some(&stmt_id) =
                self.active_for_each_stmts.get(&key)
            {
                let tokens_match = self
                    .get_node(stmt_id)
                    .is_some_and(|n| n.tokens == expected_tokens);
                if !tokens_match && !self.is_manual_node(stmt_id) {
                    let new_stmt_id = self.append_raw_node_with_policy(
                        expected_tokens,
                        DuplicatePolicy::ForbidActiveDuplicate,
                        "for_each statement",
                    )?;
                    self.supersede_node(new_stmt_id, stmt_id)?;
                    self.active_for_each_stmts.insert(key, new_stmt_id);
                    new_stmt_id
                } else {
                    stmt_id
                }
            } else if let Some((reactivated_id, _)) = self
                .write_state
                .try_unretract_matching_node(
                    &expected_tokens,
                    NodeProvenance::Csv,
                )?
            {
                self.appended_count = self.appended_count.saturating_add(1);
                self.retracted_count = self.retracted_count.saturating_add(1);
                self.active_for_each_stmts.insert(key, reactivated_id);
                reactivated_id
            } else {
                let new_stmt_id = self.append_raw_node_with_policy(
                    expected_tokens,
                    DuplicatePolicy::ForbidActiveDuplicate,
                    "for_each statement",
                )?;
                self.active_for_each_stmts.insert(key, new_stmt_id);
                new_stmt_id
            };
            for ctx_tok in ctx_toks {
                for_each_context_statements.push((
                    (
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(active_stmt_id),
                        ctx_tok,
                    ),
                    format!("In context of (l{active_stmt_id}, {ctx_tok})"),
                ));
            }
        }

        // 5. Resolve and diff direct 3-token statements (`586`, `587`, `588`, `589`, `590`, `598`).
        for (key, stmt_ids) in std::mem::take(&mut self.direct_stmts_all) {
            if let Some(&last_id) = stmt_ids.last() {
                self.active_direct_stmts.insert(key, last_id);
            }
            for &dup_stmt_id in stmt_ids
                .get(..stmt_ids.len().saturating_sub(1))
                .into_iter()
                .flatten()
            {
                if !self.is_manual_node(dup_stmt_id) {
                    retract_targets.insert(dup_stmt_id);
                }
            }
        }

        let mut resolved_direct: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            String,
        > = BTreeMap::new();
        for (ctx_key, ctx_comment) in for_each_context_statements {
            resolved_direct.insert(ctx_key, ctx_comment);
        }
        for ((verb, subj, obj_spec), comment) in &desired.direct_statements {
            let obj_tok = self.resolve_value_spec(obj_spec)?;
            resolved_direct.insert((*verb, *subj, obj_tok), comment.clone());
        }

        for &subj in &desired.stable_programmatic_identifiers {
            if let Some(&(ident_has_a_id, _, _)) = self
                .active_single_props
                .get(&(subj, sh(DC_PROGRAMMATIC_IDENTIFIER)))
            {
                let stable_key = (
                    sh(DC_IS_STABLE),
                    DcShorthand::Long(ident_has_a_id),
                    sh(DC_BOOLEAN_TRUE),
                );
                let stable_stmt_id = if let Some(&existing_id) =
                    self.active_direct_stmts.get(&stable_key)
                {
                    existing_id
                } else if let Some(reactivated_id) = self
                    .try_unretract_statement_node(
                        stable_key.0,
                        stable_key.1,
                        stable_key.2,
                    )?
                {
                    self.active_direct_stmts.insert(stable_key, reactivated_id);
                    reactivated_id
                } else {
                    let new_id = self.append_statement_node(
                        stable_key.0,
                        stable_key.1,
                        stable_key.2,
                    )?;
                    self.active_direct_stmts.insert(stable_key, new_id);
                    new_id
                };
                resolved_direct.insert(
                    stable_key,
                    format!("Is stable (l{ident_has_a_id}, true)"),
                );
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(stable_stmt_id),
                    sh(DC_COLLECTIVE_TOOLBOX),
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{stable_stmt_id}, f649)"),
                );
            }
        }

        for (((subj, prop), ctx_spec), _comment) in
            &desired.single_property_contexts
        {
            let ctx_tok = self.resolve_value_spec(ctx_spec)?;
            if let Some(&(has_a_id, _, _)) =
                self.active_single_props.get(&(*subj, *prop))
            {
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(has_a_id),
                    ctx_tok,
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{has_a_id}, {ctx_tok})"),
                );
            }
        }

        for (((subj, prop, val_spec), ctx_spec), _comment) in
            &desired.multi_property_contexts
        {
            let val_tok = self.resolve_value_spec(val_spec)?;
            let ctx_tok = self.resolve_value_spec(ctx_spec)?;
            if let Some(&(has_a_id, _)) =
                self.active_multi_props.get(&(*subj, *prop, val_tok))
            {
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(has_a_id),
                    ctx_tok,
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{has_a_id}, {ctx_tok})"),
                );
            }
        }

        let existing_direct_keys: Vec<(DcShorthand, DcShorthand, DcShorthand)> =
            self.active_direct_stmts.keys().copied().collect();
        for key in existing_direct_keys {
            if !resolved_direct.contains_key(&key) {
                if let Some(&stmt_id) = self.active_direct_stmts.get(&key) {
                    if self.is_manual_node(stmt_id) {
                        continue;
                    }
                }
                if let Some(stmt_id) = self.active_direct_stmts.remove(&key) {
                    retract_targets.insert(stmt_id);
                }
            }
        }

        for ((verb, subj, obj_tok), _comment) in resolved_direct {
            if let Some(&stmt_id) =
                self.active_direct_stmts.get(&(verb, subj, obj_tok))
            {
                let expected_tokens =
                    encode_statement_tokens(verb, subj, obj_tok);
                let tokens_match = self
                    .get_node(stmt_id)
                    .is_some_and(|n| n.tokens == expected_tokens);
                if !tokens_match && !self.is_manual_node(stmt_id) {
                    let new_stmt_id =
                        self.append_statement_node(verb, subj, obj_tok)?;
                    self.supersede_node(new_stmt_id, stmt_id)?;
                    self.active_direct_stmts
                        .insert((verb, subj, obj_tok), new_stmt_id);
                }
            } else {
                let stmt_id = if let Some(id) =
                    self.try_unretract_statement_node(verb, subj, obj_tok)?
                {
                    id
                } else {
                    self.append_statement_node(verb, subj, obj_tok)?
                };
                self.active_direct_stmts
                    .insert((verb, subj, obj_tok), stmt_id);
            }
        }

        for target_id in retract_targets {
            self.retract_node(target_id)?;
        }

        self.tag_untagged_csv_nodes()?;

        Ok(())
    }

    fn tag_untagged_csv_nodes(&mut self) -> Result<()> {
        let start_idx = if self.write_state.had_initial_in_graph_provenance {
            self.write_state.initial_node_count
        } else {
            0
        };
        // Reason for fallback: start_idx is either 0 or initial_node_count (which never exceeds write_state.nodes.len() because nodes are append-only).
        let untagged_csv_nodes: Vec<DcShorthand> = self
            .write_state
            .nodes
            .get(start_idx..)
            .unwrap_or_default()
            .iter()
            .filter(|n| {
                !self.write_state.provenance_stmt_ids.contains(&n.id)
                    && !self.is_manual_node(n.id)
                    && self.write_state.node_data_source.get(&n.id)
                        != Some(&sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE))
            })
            .map(|n| DcShorthand::Long(n.id))
            .collect();

        if !untagged_csv_nodes.is_empty() {
            let for_each_tokens = encode_for_each_statement_tokens(
                sh(DC_HAS_A),
                sh(DC_THIS_ELEMENT),
                sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
                sh(DC_TYPE_ATOM_DC),
                &untagged_csv_nodes,
            );
            let for_each_id = self.append_raw_node_with_policy(
                for_each_tokens,
                DuplicatePolicy::ForbidActiveDuplicate,
                "provenance for_each",
            )?;
            let has_val_id = self.append_statement_node(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(for_each_id),
                sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
            )?;
            self.write_state.mark_csv_provenance_stmt(for_each_id);
            self.write_state.mark_csv_provenance_stmt(has_val_id);
            for tok in untagged_csv_nodes {
                if let DcShorthand::Long(nid) = tok {
                    self.write_state.mark_in_graph_csv_source(nid);
                }
            }
        }
        Ok(())
    }

    fn allocate_entity_nodes(
        &mut self,
        specs: &[(ValueSpec, String)],
    ) -> Result<Vec<u128>> {
        let mut ids = Vec::with_capacity(specs.len());
        for (class_spec, label) in specs {
            let class_tok = self.resolve_value_spec(class_spec)?;
            let entity_id = self.append_statement_node(
                sh(DC_IS_INSTANCE_OF),
                sh(DC_ENCLOSING_DOCUMENT),
                class_tok,
            )?;
            self.entity_class_by_id.insert(entity_id, class_tok);
            self.token_labels
                .insert(DcShorthand::Long(entity_id), label.clone());
            ids.push(entity_id);
        }
        self.tag_untagged_csv_nodes()?;
        Ok(ids)
    }

    fn supersede_node(&mut self, new_id: u128, old_id: u128) -> Result<u128> {
        self.ensure_can_modify_csv_node(old_id, "supersede")?;
        let id = self.append_statement_node(
            sh(DC_SUPERSEDES),
            DcShorthand::Long(new_id),
            DcShorthand::Long(old_id),
        )?;
        self.superseded_count = self.superseded_count.saturating_add(1);
        Ok(id)
    }

    fn retract_node(&mut self, target_id: u128) -> Result<u128> {
        self.ensure_can_modify_csv_node(target_id, "retract")?;
        let id = self.append_statement_node(
            sh(DC_RETRACTS),
            sh(DC_ENCLOSING_DOCUMENT),
            DcShorthand::Long(target_id),
        )?;
        self.retracted_count = self.retracted_count.saturating_add(1);
        Ok(id)
    }
}

/// Returns the canonical set of single-valued property Document Characters.
#[must_use]
pub fn single_valued_property_set() -> HashSet<DcShorthand> {
    HashSet::from([
        sh(DC_CANONICAL_NAME),
        sh(DC_DESCRIPTION),
        sh(DC_PROGRAMMATIC_IDENTIFIER),
        sh(DC_CANONICAL_COMBINING_CLASS),
        sh(DC_BIDIRECTIONAL_CLASS),
        sh(DC_CASE_MAPPING_PARTNER),
        sh(DC_SYNTAX_RULE),
        sh(DC_DATA_FORMAT_DESCRIPTION),
        sh(DC_IMPLEMENTATION_SUPPORT_LEVEL),
        sh(DC_DEFAULT_FORMAT_VARIANT),
        sh(DC_DC_FORMAT_VARIATION_NICKNAME),
        sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
    ])
}

/// Returns the default mapping from `@vary_as` nicknames to `.Formats:format_variant` shorthands.
#[must_use]
pub fn default_vary_as_to_format_variant() -> HashMap<String, DcShorthand> {
    HashMap::from([
        ("radix".to_string(), DcShorthand::Format(354)),
        ("lineEndings".to_string(), DcShorthand::Format(609)),
        ("unicodePua".to_string(), DcShorthand::Format(610)),
        ("case".to_string(), DcShorthand::Format(611)),
        ("padding".to_string(), DcShorthand::Format(612)),
        ("alphabet".to_string(), DcShorthand::Format(613)),
        ("encoding".to_string(), DcShorthand::Format(650)),
    ])
}

fn push_atom_dc(out: &mut Vec<DcShorthand>, tok: DcShorthand) {
    push_atom_dc_with(out, tok, default_ctbnbdl_framing_dcs());
}

fn push_pattern_char_target(out: &mut Vec<DcShorthand>, target: &CharTarget) {
    let tok = DcShorthand::from_global_id(target.to_u128());
    if tok == sh(DC_START_ENCAPSULATION_BINARY) {
        out.push(sh(DC_ESCAPE));
    }
    out.push(tok);
}

/// Encodes a relationship statement `<verb> [atom_dc] [atom_dc]`, escaping
/// `Dc 255` (`Ignore following Dc`) and `Dc 616` (`Evaluate value as atom`) with `Dc 255`.
#[must_use]
pub fn encode_statement_tokens(
    verb: DcShorthand,
    subj: DcShorthand,
    obj: DcShorthand,
) -> Vec<DcShorthand> {
    let mut out = Vec::with_capacity(5);
    out.push(verb);
    push_atom_dc(&mut out, subj);
    push_atom_dc(&mut out, obj);
    out
}

/// Parses a relationship statement `<verb> [atom_dc] [atom_dc]` back into `(verb, subj, obj)`.
#[must_use]
pub fn parse_statement_tokens(
    tokens: &[DcShorthand],
) -> Option<(DcShorthand, DcShorthand, DcShorthand)> {
    parse_statement_tokens_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Encodes a `Dc 638` (`For each`) statement over a typed `[atom_dc]` list:
/// `638 <inner_verb> [atom_dc: inner_subj] [atom_dc: inner_obj] 310 <list_type> <elem_1> 312 <elem_2> ... 311`.
#[must_use]
pub fn encode_for_each_statement_tokens(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    elements: &[DcShorthand],
) -> Vec<DcShorthand> {
    encode_for_each_statement_tokens_with(
        inner_verb,
        inner_subj,
        inner_obj,
        list_type,
        elements,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Encodes a `Dc 638 "Distribute statement over each element"` statement from pre-coalesced
/// [`ForEachTargetSpan`] items using [`default_ctbnbdl_framing_dcs`].
#[must_use]
pub fn encode_for_each_statement_spans(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    spans: &[ForEachTargetSpan],
) -> Vec<DcShorthand> {
    encode_for_each_statement_spans_with(
        inner_verb,
        inner_subj,
        inner_obj,
        list_type,
        spans,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Parses a `Dc 638 "Distribute statement over each element"` statement into compact
/// [`ForEachTargetSpan`] items without eagerly materializing large ranges.
#[must_use]
pub fn parse_for_each_statement_spans(
    tokens: &[DcShorthand],
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<ForEachTargetSpan>,
)> {
    parse_for_each_statement_spans_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Parses a `Dc 638` (`For each`) statement over a typed `[atom_dc]` list back into
/// `(inner_verb, inner_subj, inner_obj, list_type, elements)`.
#[must_use]
pub fn parse_for_each_statement_tokens(
    tokens: &[DcShorthand],
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<DcShorthand>,
)> {
    parse_for_each_statement_tokens_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Compiles `dc_defns`, `format_defns`, `scripts`, and `named_types_bytes` into a
/// deterministic `DesiredDatasetState`.
fn compile_desired_dataset_state(
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<DesiredDatasetState> {
    let mut state = DesiredDatasetState::default();

    // 1. Seed scripts from `README.scripts.csv` (and parent scripts).
    for script in known_scripts {
        insert_script_and_parents(&mut state.seed_entities, script);
    }

    // 2. Seed named syntax constructs from `README-named-types.csv`.
    if let Some(bytes) = named_types_bytes {
        let vec_bytes = bytes.to_vec();
        let table = csv_tools::parse_csv_reader(
            &vec_bytes,
            csv_tools::CsvParseOptions {
                has_header: true,
                flexible: true,
                ..Default::default()
            },
        )
        .context("Failed to parse README-named-types.csv")?;
        for row_idx in 0..table.row_count() {
            let line_no = row_idx.saturating_add(2);
            let Some(row) = table.row(row_idx) else {
                continue;
            };
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            // Reason for fallback: missing first column defaults to empty string and triggers ensure! error below.
            let name = row.first().map_or("", |s| s.trim());
            // Reason for fallback: missing second column defaults to empty string and triggers ensure! error below.
            let raw_syntax = row.get(1).map_or("", |s| s.trim());
            // Reason for fallback: optional notes column in README-named-types.csv defaults to empty string when omitted.
            let notes = row.get(2).map_or("", |s| s.trim());
            ensure!(
                !name.is_empty(),
                "README-named-types.csv row {line_no} is missing named type"
            );
            ensure!(
                !raw_syntax.is_empty(),
                "README-named-types.csv row {line_no} ('{name}') has no syntax"
            );
            let parsed = parse_dc_syntax(raw_syntax).with_context(|| {
                format!(
                    "README-named-types.csv row {line_no} ('{name}') has invalid syntax '{raw_syntax}'"
                )
            })?;
            collect_named_constructs_from_pattern(
                &parsed.pattern,
                &mut state.seed_entities,
            );
            state
                .seed_entities
                .insert(SeedEntityKey::NamedConstruct(name.to_string()));
            state.named_construct_rules.insert(
                name.to_string(),
                (parsed.pattern, raw_syntax.to_string()),
            );
            if !notes.is_empty() {
                state
                    .named_construct_descriptions
                    .insert(name.to_string(), notes.to_string());
            }
        }
    }

    // 3. Compile all Dc and Format definitions in deterministic `dc_id` order.
    let mut all_defns: Vec<&DcDefn> =
        dc_defns.iter().chain(format_defns.iter()).collect();
    all_defns.sort_by_key(|d| d.dc_id);

    state.vary_as_to_format_variant = default_vary_as_to_format_variant();
    for defn in &all_defns {
        if defn.script == ".Formats:format_variant" {
            if let Some(fmt) = &defn.format {
                if let Some(vary_as) = &fmt.vary_as {
                    if !vary_as.is_empty() {
                        state.vary_as_to_format_variant.insert(
                            vary_as.clone(),
                            DcShorthand::from_global_id(defn.dc_id),
                        );
                    }
                }
            }
        }
    }

    for defn in all_defns {
        compile_defn_statements(&mut state, defn)?;
    }

    Ok(state)
}

fn insert_script_and_parents(
    seed_entities: &mut BTreeSet<SeedEntityKey>,
    script: &str,
) {
    if script.is_empty() {
        return;
    }
    seed_entities.insert(SeedEntityKey::Script(script.to_string()));
    if let Some((parent, _)) = script.rsplit_once(':') {
        if !parent.is_empty() {
            insert_script_and_parents(seed_entities, parent);
        }
    }
}

fn compile_defn_statements(
    state: &mut DesiredDatasetState,
    defn: &DcDefn,
) -> Result<()> {
    let subj = DcShorthand::from_global_id(defn.dc_id);

    // Canonical name (`572`)
    if !defn.name.is_empty() {
        state.single_properties.insert(
            (subj, sh(DC_CANONICAL_NAME)),
            (
                make_string_value_spec(&defn.name),
                format!("{subj} name {:?}", defn.name),
            ),
        );
    }

    // Description (`573`)
    if !defn.description.is_empty() {
        state.single_properties.insert(
            (subj, sh(DC_DESCRIPTION)),
            (
                make_string_value_spec(&defn.description),
                format!("{subj} description"),
            ),
        );
    }

    // Programmatic identifier (`574`) and `@stable_ident()` (`645` + `646`)
    if let Some(ident) = &defn.ident {
        if !ident.is_empty() {
            state.single_properties.insert(
                (subj, sh(DC_PROGRAMMATIC_IDENTIFIER)),
                (
                    make_string_value_spec(ident),
                    format!("{subj} ident {ident:?}"),
                ),
            );
            if defn.stable_ident {
                state.stable_programmatic_identifiers.insert(subj);
                state.stable_ident_to_shorthand.insert(ident.clone(), subj);
            }
        }
    }

    // Character-specific properties (combining class `580`, bidi class `581`, general category `583`/`608`)
    if !matches!(subj, DcShorthand::Format(_)) {
        if defn.combining_class != 0 {
            let cc_u128 = u128::from(defn.combining_class);
            state.single_properties.insert(
                (subj, sh(DC_CANONICAL_COMBINING_CLASS)),
                (
                    make_integer_value_spec(cc_u128),
                    format!("{subj} combining class {cc_u128}"),
                ),
            );
        }

        let bidi_code = defn.bidi_class.as_str().to_string();
        let bidi_key = SeedEntityKey::BidiClass(bidi_code.clone());
        state.seed_entities.insert(bidi_key.clone());
        state.single_properties.insert(
            (subj, sh(DC_BIDIRECTIONAL_CLASS)),
            (
                ValueSpec::SeedEntity(bidi_key),
                format!("{subj} bidi {bidi_code}"),
            ),
        );

        let gc_code = defn.general_category.as_str().to_string();
        let gc_key = SeedEntityKey::GeneralCategory(gc_code.clone());
        state.seed_entities.insert(gc_key.clone());
        state.direct_statements.insert(
            (sh(DC_IS_INSTANCE_OF), subj, ValueSpec::SeedEntity(gc_key)),
            format!("Is an instance of ({subj}, {gc_code})"),
        );
    }

    // Script (`596` / `609`)
    if !defn.script.is_empty() {
        insert_script_and_parents(&mut state.seed_entities, &defn.script);
        let script_key = SeedEntityKey::Script(defn.script.clone());
        state.direct_statements.insert(
            (
                sh(DC_IS_INSTANCE_OF),
                subj,
                ValueSpec::SeedEntity(script_key),
            ),
            format!("Is an instance of ({subj}, {})", defn.script),
        );
    }

    // Case mapping partner (`582`)
    if let Some(partner_short) = defn.casing_partner {
        let partner_sh = DcShorthand::Short(partner_short);
        state.single_properties.insert(
            (subj, sh(DC_CASE_MAPPING_PARTNER)),
            (
                ValueSpec::Direct(partner_sh),
                format!("{subj} case partner {partner_sh}"),
            ),
        );
    }

    // Deprecation (`589 <subj> 517`)
    if defn.is_deprecated {
        state.direct_statements.insert(
            (
                sh(DC_IS_DEPRECATED),
                subj,
                ValueSpec::Direct(sh(DC_BOOLEAN_TRUE)),
            ),
            format!("Is deprecated ({subj})"),
        );
    }

    // Determinism (`2736 <subj> 517`)
    if defn.is_deterministic {
        state.direct_statements.insert(
            (
                sh(DC_IS_DETERMINISTIC),
                subj,
                ValueSpec::Direct(sh(DC_BOOLEAN_TRUE)),
            ),
            format!("Is deterministic ({subj})"),
        );
    }

    // Closing delimiter (`590 <subj> <opener>`)
    if let Some(opener) = defn.closes {
        state.direct_statements.insert(
            (
                sh(DC_IS_CLOSING_DELIMITER_FOR),
                subj,
                ValueSpec::Direct(opener),
            ),
            format!("Closes delimiter ({subj}, {opener})"),
        );
    }

    // `@implies(...)` -> `587 <subj> <target>`
    for imp in &defn.implies {
        let trimmed = imp.trim();
        if trimmed.is_empty() {
            continue;
        }
        let obj_spec = parse_relation_target_spec(trimmed)?;
        if let ValueSpec::PatternNode { rule, .. } = &obj_spec {
            collect_named_constructs_from_pattern(
                &rule.pattern,
                &mut state.seed_entities,
            );
        }
        state.direct_statements.insert(
            (sh(DC_IS_SUBTYPE_OF), subj, obj_spec),
            format!("Is a subtype of ({subj}, {trimmed})"),
        );
    }

    // `@based_on(...)` -> `588 <subj> <target>`
    for base in &defn.based_on {
        let trimmed = base.trim();
        if trimmed.is_empty() {
            continue;
        }
        let obj_spec = parse_relation_target_spec(trimmed)?;
        if let ValueSpec::PatternNode { rule, .. } = &obj_spec {
            collect_named_constructs_from_pattern(
                &rule.pattern,
                &mut state.seed_entities,
            );
        }
        state.direct_statements.insert(
            (sh(DC_IS_BASED_ON), subj, obj_spec),
            format!("Is based on ({subj}, {trimmed})"),
        );
    }

    // `@os(...)` -> `598 <subj> <os_format>`
    for os_raw in &defn.os_associations {
        let trimmed = os_raw.trim();
        if let Ok(os_sh) = DcShorthand::parse(trimmed) {
            state.direct_statements.insert(
                (sh(DC_IS_ASSOCIATED_WITH), subj, ValueSpec::Direct(os_sh)),
                format!("Is associated with OS ({subj}, {os_sh})"),
            );
        }
    }

    // Informal aliases (`576`) for Document Characters, or Nicknames (`575`) for Formats
    let alias_prop = if defn.format.is_some() {
        sh(DC_NICKNAME)
    } else {
        sh(DC_INFORMAL_ALIAS)
    };
    let non_empty_aliases: Vec<&str> = defn
        .aliases
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    for (idx, &alias) in non_empty_aliases.iter().enumerate() {
        let spec = make_string_value_spec(alias);
        if defn.format.is_some() && non_empty_aliases.len() > 1 && idx == 0 {
            state.preferred_multi_properties.insert((
                subj,
                alias_prop,
                spec.clone(),
            ));
        }
        state.multi_properties.insert(
            (subj, alias_prop, spec),
            format!("{subj} alias {alias:?}"),
        );
    }

    // Formal aliases (`577`) + `@title(...)`
    if let Some(title) = &defn.title {
        if !title.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_FORMAL_ALIAS), make_string_value_spec(title)),
                format!("{subj} title {title:?}"),
            );
        }
    }
    for (_kind, alias) in &defn.formal_aliases {
        if !alias.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_FORMAL_ALIAS), make_string_value_spec(alias)),
                format!("{subj} formal alias {alias:?}"),
            );
        }
    }

    // Annotations (`578`)
    for ann in &defn.annotations {
        if !ann.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_ANNOTATION), make_string_value_spec(ann)),
                format!("{subj} annotation {ann:?}"),
            );
        }
    }

    // Magic signatures (`579`)
    for magic in &defn.magic_names {
        if !magic.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_MAGIC_SIGNATURE), make_string_value_spec(magic)),
                format!("{subj} magic {magic:?}"),
            );
        }
    }

    // Cross-references (`593`)
    for xref in &defn.cross_references {
        // Reason for fallback: cross-reference without leading '>' prefix is used directly.
        let clean = xref.strip_prefix('>').unwrap_or(xref).trim();
        if clean.is_empty() {
            continue;
        }
        let val_spec = if let Ok(target_sh) = DcShorthand::parse(clean) {
            ValueSpec::Direct(target_sh)
        } else {
            make_string_value_spec(clean)
        };
        state.multi_properties.insert(
            (subj, sh(DC_CROSS_REFERENCE), val_spec),
            format!("{subj} xref {clean}"),
        );
    }

    // Decompositions (`611`..=`614` and `<prefer>` `569`+`570`)
    for decomp in &defn.decompositions {
        let Some((tag_raw, payload_raw)) = decomp.split_once('>') else {
            continue;
        };
        let tag_inner = tag_raw.trim_start_matches('<').trim();
        let (tag, ctx_raw_opt) = match tag_inner.split_once('@') {
            Some((t, c)) => (t.trim(), Some(c.trim())),
            None => (tag_inner, None),
        };
        let payload = payload_raw.trim();
        if payload.is_empty() {
            continue;
        }
        let mut payload_tokens = Vec::new();
        let mut all_shorthands = true;
        for tok_str in payload.split_whitespace() {
            if let Ok(shorthand) = DcShorthand::parse(tok_str) {
                payload_tokens.push(shorthand);
            } else {
                all_shorthands = false;
                break;
            }
        }
        let val_spec = if all_shorthands && payload_tokens.len() == 1 {
            #[expect(
                clippy::expect_used,
                reason = "payload_tokens.len() == 1 checked immediately above"
            )]
            ValueSpec::Direct(*payload_tokens.first().expect("single token"))
        } else if all_shorthands && !payload_tokens.is_empty() {
            ValueSpec::ValueNode {
                tokens: payload_tokens,
                comment: format!("<{tag_inner}> {payload}"),
            }
        } else if let Ok(expr) = parse_format_expr(payload)
            && !matches!(expr, FormatExpr::Dc(_) | FormatExpr::NamedType(_))
        {
            ValueSpec::FormatExprNode {
                expr: Box::new(expr),
                raw_comment: format!("<{tag_inner}> {payload}"),
            }
        } else {
            make_string_value_spec(payload)
        };

        if tag == "prefer" {
            state.preferred_replacements.insert(
                (subj, val_spec),
                format!("{subj} preferred replacement {payload}"),
            );
        } else {
            let decomp_dc = match tag {
                "equiv" => DC_CANONICAL_DECOMPOSITION,
                "approx" => DC_APPROXIMATE_DECOMPOSITION,
                "semantic" => DC_SEMANTIC_DECOMPOSITION,
                _ => DC_COMPATIBILITY_DECOMPOSITION,
            };
            if let Some(ctx_raw) = ctx_raw_opt
                && !ctx_raw.is_empty()
            {
                let mut ctx_tokens = Vec::new();
                let mut first_ctx_err = None;
                for tok_str in ctx_raw.split_whitespace() {
                    match DcShorthand::parse(tok_str) {
                        Ok(parsed) => ctx_tokens.push(parsed),
                        Err(e) => {
                            first_ctx_err = Some((tok_str, e));
                            break;
                        }
                    }
                }
                let ctx_spec = if first_ctx_err.is_none()
                    && ctx_tokens.len() == 1
                {
                    #[expect(
                        clippy::expect_used,
                        reason = "ctx_tokens.len() == 1 checked immediately above"
                    )]
                    ValueSpec::Direct(
                        *ctx_tokens.first().expect("single ctx token"),
                    )
                } else if first_ctx_err.is_none() {
                    ValueSpec::ValueNode {
                        tokens: ctx_tokens,
                        comment: format!("context {ctx_raw}"),
                    }
                } else if let Ok(expr) = parse_format_expr(ctx_raw)
                    && !matches!(
                        expr,
                        FormatExpr::Dc(_) | FormatExpr::NamedType(_)
                    )
                {
                    ValueSpec::FormatExprNode {
                        expr: Box::new(expr),
                        raw_comment: format!("context {ctx_raw}"),
                    }
                } else if let Some((tok_str, e)) = first_ctx_err {
                    return Err(anyhow::anyhow!(
                        "Invalid @context shorthand '{tok_str}' on {subj} <{tag_inner}>: {e}"
                    ));
                } else {
                    unreachable!(
                        "first_ctx_err is Some whenever shorthand parsing failed"
                    );
                };
                state.multi_property_contexts.insert(
                    ((subj, sh(decomp_dc), val_spec.clone()), ctx_spec),
                    format!("{subj} <{tag_inner}> context"),
                );
            }
            state.multi_properties.insert(
                (subj, sh(decomp_dc), val_spec),
                format!("{subj} <{tag_inner}> {payload}"),
            );
        }
    }

    // Syntax rule (`594`)
    if let Some(rule) = &defn.syntax {
        collect_named_constructs_from_pattern(
            &rule.pattern,
            &mut state.seed_entities,
        );
        state.single_properties.insert(
            (subj, sh(DC_SYNTAX_RULE)),
            (
                ValueSpec::PatternNode {
                    rule: Box::new(rule.clone()),
                    comment: format!("{subj} {}", rule.raw),
                },
                format!("Syntax rule ({subj}, {})", rule.raw),
            ),
        );
    }

    // Format-specific metadata (`595`, `f264`, `f636`, `f637`, `f638`)
    if let Some(fmt) = &defn.format {
        if let Some(expr) = &fmt.format_spec {
            state.single_properties.insert(
                (subj, sh(DC_DATA_FORMAT_DESCRIPTION)),
                (
                    ValueSpec::FormatExprNode {
                        expr: Box::new(expr.clone()),
                        raw_comment: format!("{subj} format spec"),
                    },
                    format!("Format spec ({subj})"),
                ),
            );
        }
        if let Some(exts) = &fmt.extensions {
            let ext_list: Vec<&str> = exts
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, ext) in ext_list.iter().copied().enumerate() {
                let ext_spec = if crate::syntax::is_extension_regex(ext) {
                    let rule = crate::syntax::parse_extension_regex(ext)?;
                    ValueSpec::PatternNode {
                        rule: Box::new(rule),
                        comment: ext.to_string(),
                    }
                } else {
                    make_string_value_spec(ext)
                };
                if ext_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_FILE_EXTENSION),
                        ext_spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_FILE_EXTENSION), ext_spec),
                    format!("{subj} ext {ext:?}"),
                );
            }
        }
        if let Some(mimes) = &fmt.mime {
            let mime_list: Vec<&str> = mimes
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, mime) in mime_list.iter().copied().enumerate() {
                let spec = make_string_value_spec(mime);
                if mime_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_MEDIA_TYPE),
                        spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_MEDIA_TYPE), spec),
                    format!("{subj} mime {mime:?}"),
                );
            }
        }
        if let Some(utis) = &fmt.uti {
            let uti_list: Vec<&str> = utis
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, uti) in uti_list.iter().copied().enumerate() {
                let spec = make_string_value_spec(uti);
                if uti_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_UNIFORM_TYPE_IDENTIFIER),
                        spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_UNIFORM_TYPE_IDENTIFIER), spec),
                    format!("{subj} uti {uti:?}"),
                );
            }
        }
        if let Some(apple) = &fmt.apple_type {
            let trimmed = apple.trim();
            if !trimmed.is_empty() {
                state.multi_properties.insert(
                    (
                        subj,
                        sh(DC_APPLE_OS_TYPE),
                        make_string_value_spec(trimmed),
                    ),
                    format!("{subj} ostype {trimmed:?}"),
                );
            }
        }

        // Format support & test coverage on `f649` (`Collective Toolbox`)
        for (raw_opt, gen_cap_dc, dc_cap_dc) in [
            (
                fmt.import_support.as_deref(),
                DC_GENERAL_FORMAT_IMPORT_SUPPORT,
                DC_DC_FORMAT_IMPORT_SUPPORT,
            ),
            (
                fmt.export_support.as_deref(),
                DC_GENERAL_FORMAT_EXPORT_SUPPORT,
                DC_DC_FORMAT_EXPORT_SUPPORT,
            ),
            (
                fmt.tests.as_deref(),
                DC_GENERAL_FORMAT_TEST_COVERAGE,
                DC_DC_FORMAT_TEST_COVERAGE,
            ),
        ] {
            if let Some(raw) = raw_opt {
                let parsed = SupportLevel::parse(raw)?;
                for (cap_dc, lvl) in
                    [(gen_cap_dc, parsed.general), (dc_cap_dc, parsed.dc)]
                {
                    if let Some(lvl_dc) = support_level_to_dc(lvl) {
                        let ctb_subj = sh(DC_COLLECTIVE_TOOLBOX);
                        let cap_sh = sh(cap_dc);
                        let fmt_val = ValueSpec::Direct(subj);
                        state.multi_properties.insert(
                            (ctb_subj, cap_sh, fmt_val.clone()),
                            format!("{ctb_subj} {cap_sh} {subj}"),
                        );
                        state.multi_property_single_qualifiers.insert(
                                (
                                    (ctb_subj, cap_sh, fmt_val),
                                    sh(DC_IMPLEMENTATION_SUPPORT_LEVEL),
                                ),
                                (
                                    ValueSpec::Direct(sh(lvl_dc)),
                                    format!(
                                        "{ctb_subj} {cap_sh} {subj} support level {}",
                                        sh(lvl_dc)
                                    ),
                                ),
                            );
                    }
                }
            }
        }

        // Format variation nickname (`Dc 634`): `@vary_as`
        if let Some(vary_as) = &fmt.vary_as {
            if !vary_as.is_empty() {
                state.single_properties.insert(
                    (subj, sh(DC_DC_FORMAT_VARIATION_NICKNAME)),
                    (
                        make_string_value_spec(vary_as),
                        format!("{subj} vary_as {vary_as:?}"),
                    ),
                );
            }
        }

        // Format variation aspects (`Dc 632`): `@varies` and `Variant Types`
        for &target_sh in &fmt.varies {
            state.multi_properties.insert(
                (
                    subj,
                    sh(DC_FORMAT_VARIATION_ASPECT),
                    ValueSpec::Direct(target_sh),
                ),
                format!("{subj} varies {target_sh}"),
            );
        }
        if let Some(vtypes) = &fmt.variant_types {
            for vtype in
                vtypes.split(',').map(str::trim).filter(|s| !s.is_empty())
            {
                let &target_sh = state
                    .vary_as_to_format_variant
                    .get(vtype)
                    .with_context(|| {
                        format!(
                            "Unknown format variant type '{vtype}' on {subj}; no .Formats:format_variant defines @vary_as(\"{vtype}\")"
                        )
                    })?;
                state.multi_properties.insert(
                    (
                        subj,
                        sh(DC_FORMAT_VARIATION_ASPECT),
                        ValueSpec::Direct(target_sh),
                    ),
                    format!("{subj} variant_type {vtype} ({target_sh})"),
                );
            }
        }

        // Default format variant (`Dc 633`): `@default_line_ending`
        if let Some(dle) = &fmt.default_line_ending {
            let dle_sh = match dle.as_str() {
                "lf" => sh(DC_LINE_ENDING_LF),
                "cr" => sh(DC_LINE_ENDING_CR),
                "crlf" => sh(DC_LINE_ENDING_CR_LF),
                "lfcr" => sh(DC_LINE_ENDING_LF_CR),
                "rs" => sh(DC_LINE_ENDING_RS),
                "nl" => sh(DC_LINE_ENDING_NL),
                other => {
                    bail!("Unknown @default_line_ending({other:?}) on {subj}")
                }
            };
            state.single_properties.insert(
                (subj, sh(DC_DEFAULT_FORMAT_VARIANT)),
                (
                    ValueSpec::Direct(dle_sh),
                    format!("{subj} default variant {dle_sh}"),
                ),
            );
        }
    }

    Ok(())
}

fn support_level_to_dc(level: i32) -> Option<DcChar> {
    match level {
        -1 => Some(DC_SUPPORT_NOT_APPLICABLE),
        1 => Some(DC_SUPPORT_WORK_IN_PROGRESS),
        2 => Some(DC_SUPPORT_PARTIAL),
        3 => Some(DC_SUPPORT_COMPLETE),
        4 => Some(DC_SUPPORT_LOSSLESS_ROUNDTRIP),
        5 => Some(DC_SUPPORT_LOSSLESS_STRICT_VALIDATION),
        _ => None,
    }
}

fn collect_named_constructs_from_pattern(
    pattern: &SyntaxPattern,
    seed_entities: &mut BTreeSet<SeedEntityKey>,
) {
    match pattern {
        SyntaxPattern::Sequence(elements) => {
            for elem in elements {
                match &elem.term {
                    SyntaxTerm::NamedConstruct { name, subtype, .. } => {
                        if name == "script" {
                            if let Some(script_name) = subtype
                                .as_ref()
                                .and_then(SubtypeConstraint::as_target_str)
                            {
                                let normalized_script =
                                    if script_name.starts_with('.') {
                                        script_name.to_string()
                                    } else {
                                        format!(".{script_name}")
                                    };
                                insert_script_and_parents(
                                    seed_entities,
                                    &normalized_script,
                                );
                            }
                        } else {
                            seed_entities.insert(
                                SeedEntityKey::NamedConstruct(name.clone()),
                            );
                            match subtype {
                                Some(SubtypeConstraint::Pattern(
                                    nested_pat,
                                )) => {
                                    collect_named_constructs_from_pattern(
                                        nested_pat,
                                        seed_entities,
                                    );
                                }
                                Some(SubtypeConstraint::Target(trimmed)) => {
                                    if name == "list"
                                        || name.starts_with("list(")
                                    {
                                        if trimmed == "Semantic:fileflag" {
                                            insert_script_and_parents(
                                                seed_entities,
                                                ".Semantic:fileflag",
                                            );
                                        } else {
                                            seed_entities.insert(
                                                SeedEntityKey::NamedConstruct(
                                                    trimmed.clone(),
                                                ),
                                            );
                                        }
                                    } else if (name == "format"
                                        || name == "type"
                                        || name == "typed_data")
                                        && DcShorthand::parse(trimmed).is_err()
                                    {
                                        let script_name =
                                            if trimmed.starts_with('.') {
                                                trimmed.clone()
                                            } else if trimmed
                                                .starts_with("Formats:")
                                            {
                                                format!(".{trimmed}")
                                            } else {
                                                format!(".Formats:{trimmed}")
                                            };
                                        insert_script_and_parents(
                                            seed_entities,
                                            &script_name,
                                        );
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    SyntaxTerm::Group(inner) => {
                        collect_named_constructs_from_pattern(
                            inner,
                            seed_entities,
                        );
                    }
                    _ => {}
                }
            }
        }
        SyntaxPattern::Alternation(branches) => {
            for branch in branches {
                collect_named_constructs_from_pattern(branch, seed_entities);
            }
        }
    }
}

fn parse_relation_target_spec(raw: &str) -> Result<ValueSpec> {
    if let Ok(shorthand) = DcShorthand::parse(raw) {
        return Ok(ValueSpec::Direct(shorthand));
    }
    if raw.starts_with('[') && raw.ends_with(']') {
        let rule = parse_dc_syntax(&format!(":{raw}"))?;
        return Ok(ValueSpec::PatternNode {
            rule: Box::new(rule),
            comment: raw.to_string(),
        });
    }
    if let Ok(expr) = parse_format_expr(&format!("@({raw})")) {
        return Ok(ValueSpec::FormatExprNode {
            expr: Box::new(expr),
            raw_comment: raw.to_string(),
        });
    }
    Ok(make_string_value_spec(raw))
}

/// Updates an in-memory list of `LedgerNode`s against `dc_defns`, `format_defns`,
/// `known_scripts`, and `named_types_bytes`.
pub fn update_ledger_in_memory(
    existing_nodes: Vec<LedgerNode>,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<LedgerNode>, LedgerUpdateStats)> {
    update_ledger_in_memory_with_provenance(
        existing_nodes,
        NodeProvenanceMap::default(),
        dc_defns,
        format_defns,
        known_scripts,
        named_types_bytes,
    )
}

/// Updates an in-memory list of `LedgerNode`s against `dc_defns`, `format_defns`,
/// `known_scripts`, and `named_types_bytes`, enforcing `provenance_map` cross-ownership rules.
pub fn update_ledger_in_memory_with_provenance(
    existing_nodes: Vec<LedgerNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<LedgerNode>, LedgerUpdateStats)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(dc_defns, format_defns);
    let mut builder = LedgerBuilder::from_existing_with_provenance(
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
    let stats = LedgerUpdateStats {
        total_nodes: builder.write_state.nodes.len(),
        nodes_appended: builder.appended_count,
        nodes_superseded: builder.superseded_count,
        nodes_retracted: builder.retracted_count,
        files_written: 0,
    };
    Ok((builder.write_state.nodes, stats))
}

pub(crate) fn allocate_stagel_entities_in_memory(
    existing_nodes: Vec<LedgerNode>,
    specs: &[(ValueSpec, String)],
) -> Result<(Vec<LedgerNode>, Vec<u128>)> {
    let mut builder = allocate_stagel_entities_into_builder(existing_nodes, specs)?;
    let ids = std::mem::take(&mut builder.1);
    Ok((builder.0.write_state.nodes, ids))
}

fn allocate_stagel_entities_into_builder(
    existing_nodes: Vec<LedgerNode>,
    specs: &[(ValueSpec, String)],
) -> Result<(LedgerBuilder, Vec<u128>)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(&[], &[]);
    let mut builder = LedgerBuilder::from_existing_with_provenance(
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
    let outcome = execute_durable_ledger_transaction_with_planner(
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
        "Missing allocated StageL entity IDs after durable ledger transaction",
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
        let node = LedgerNode::parse_line(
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
    reason = "Internal ledger planner threads optional pinned manifest timestamps and staged dataset callback cohesively"
)]
fn build_updated_ledger_with_extra_state_and_pinned_timestamps(
    existing_nodes: Vec<LedgerNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
    pinned_created_ns_by_id: Option<HashMap<u128, i128>>,
    extra_fn: impl FnOnce(&mut DesiredDatasetState) -> Result<()>,
) -> Result<(LedgerBuilder, LedgerUpdateStats)> {
    let single_props = single_valued_property_set();
    let initial_labels = build_initial_token_labels(dc_defns, format_defns);
    let mut builder = LedgerBuilder::from_existing_with_provenance(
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
    let stats = LedgerUpdateStats {
        total_nodes: builder.write_state.nodes.len(),
        nodes_appended: builder.appended_count,
        nodes_superseded: builder.superseded_count,
        nodes_retracted: builder.retracted_count,
        files_written: 0,
    };
    Ok((builder, stats))
}

pub(crate) fn update_ledger_in_memory_with_extra_state(
    existing_nodes: Vec<LedgerNode>,
    provenance_map: NodeProvenanceMap,
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
    extra_fn: impl FnOnce(&mut DesiredDatasetState) -> Result<()>,
) -> Result<(Vec<LedgerNode>, LedgerUpdateStats)> {
    let (builder, stats) =
        build_updated_ledger_with_extra_state_and_pinned_timestamps(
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

fn plan_csv_reconciliation_items_for_repo(
    repo_root: &Path,
    existing_nodes: &[LedgerNode],
    _committed_pairs: &[(
        crate::ctbnbdl::JournalRecord,
        crate::ctbnbdl::JournalRecord,
    )],
    pinned_created_ns_by_id: Option<HashMap<u128, i128>>,
) -> Result<(
    Vec<PlannedLedgerItem>,
    BTreeMap<String, String>,
    Vec<LedgerNode>,
    LedgerUpdateStats,
)> {
    let prov_map = NodeProvenanceMap::default();

    let data_dir = repo_root.join("src/formats/dcdata/data-src");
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
        "src/formats/dcdata/data-src/README.scripts.csv".to_string(),
        sha256_bytes_hex(&scripts_bytes),
    );
    let known_scripts_set = crate::validation::validate_scripts_table(
        &scripts_bytes,
        "src/formats/dcdata/data-src/README.scripts.csv",
        &mut report,
    );
    let known_scripts: BTreeSet<String> =
        known_scripts_set.iter().cloned().collect();

    let named_types_bytes =
        std::fs::read(&named_types_path).with_context(|| {
            format!("Failed to read {}", named_types_path.display())
        })?;
    pinned_input_sha256s.insert(
        "src/formats/dcdata/data-src/README-named-types.csv".to_string(),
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
            format!("src/formats/dcdata/data-src/categories/formats/{name}"),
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
            format!("src/formats/dcdata/data-src/categories/{name}"),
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
        build_updated_ledger_with_extra_state_and_pinned_timestamps(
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

/// Plans a `csv_reconciliation` transaction manifest against `repo_root` under `LedgerReadGuard`
/// and writes the resulting [`TransactionManifest`] JSON to `out_path`.
pub fn plan_csv_reconciliation_manifest(
    repo_root: &Path,
    manifest_id: &str,
    out_path: &Path,
) -> Result<TransactionManifest> {
    let read_guard = LedgerReadGuard::acquire(repo_root)?;
    ensure_ledger_journal_clean(repo_root, &read_guard)?;
    let graph_dir = repo_root.join("assets/data/graph");
    let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
    let existing_nodes = load_ledger_nodes_from_dir(&graph_dir)?;
    let parsed_journal = inspect_ledger_journal(&journal_path)?;

    let (planned_items, pinned_input_sha256s, updated_nodes, _stats) =
        plan_csv_reconciliation_items_for_repo(
            repo_root,
            &existing_nodes,
            &parsed_journal.committed_pairs,
            None,
        )?;

    // Reason for fallback: empty ledger before first node has baseline_last_id == 0.
    let baseline_last_id = existing_nodes.last().map_or(0, |n| n.id);
    let baseline_node_count = existing_nodes.len();
    let baseline_ledger_sha256 =
        compute_nodes_slice_ledger_sha256(&existing_nodes);
    // Reason for fallback: empty ledger after reconciliation has final_last_id == baseline_last_id.
    let final_last_id = updated_nodes.last().map_or(baseline_last_id, |n| n.id);
    let final_node_count = updated_nodes.len();
    let final_ledger_sha256 = compute_nodes_slice_ledger_sha256(&updated_nodes);

    let manifest = TransactionManifest {
        manifest_id: manifest_id.to_string(),
        kind: "csv_reconciliation".to_string(),
        baseline_last_id,
        baseline_node_count,
        baseline_ledger_sha256,
        final_last_id,
        final_node_count,
        final_ledger_sha256,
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
/// using the append-only revision ledger algorithm inside a durable journaled transaction.
pub fn update_system_graph_ledger(
    repo_root: &Path,
) -> Result<LedgerUpdateStats> {
    update_system_graph_ledger_with_options(repo_root, None, false, None)
}

/// Same as [`update_system_graph_ledger`], with optional `required_manifest_path`,
/// `dry_run`, and [`FaultInjectionPoint`].
pub fn update_system_graph_ledger_with_options(
    repo_root: &Path,
    required_manifest_path: Option<&Path>,
    dry_run: bool,
    fault: Option<FaultInjectionPoint>,
) -> Result<LedgerUpdateStats> {
    let pinned_created_ns =
        extract_manifest_created_ns_map(required_manifest_path)?;
    let outcome = execute_durable_ledger_transaction_with_planner(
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
    let mut stats = outcome.planner_payload.unwrap_or(LedgerUpdateStats {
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
    index_nodes_by_id: &HashMap<u128, &LedgerNode>,
    local_nodes_by_id: &HashMap<u128, &LedgerNode>,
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
    let parsed_input_nodes = load_ledger_nodes_from_str(content, file_label)?;
    let max_input_id = parsed_input_nodes.iter().map(|n| n.id).max();

    let single_props = single_valued_property_set();
    let owned_dir_index = if let Some(dir) = graph_dir_override {
        let dir_nodes = load_ledger_nodes_from_dir(dir)?;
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
    let mut index_nodes_by_id: HashMap<u128, &LedgerNode> = HashMap::new();
    if let Some(idx) = active_index {
        populate_token_labels_from_seed_index(idx, &mut labels);
        index_nodes_by_id.reserve(idx.nodes.len());
        for n in &idx.nodes {
            index_nodes_by_id.insert(n.id, n);
        }
    }

    let mut local_nodes_by_id: HashMap<u128, &LedgerNode> =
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
        let mut node = LedgerNode::parse_line(raw_line, file_label, line_no)?;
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
        let parsed = load_ledger_nodes_from_str(&content, file_label)?;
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
    fn test_ledger_initial_generation_and_idempotence() -> Result<()> {
        let defn = sample_dc_defn(900, "Test character", "Initial description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, stats1) = update_ledger_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        assert!(stats1.total_nodes > 0);
        assert_eq!(stats1.nodes_appended, stats1.total_nodes);
        assert_eq!(stats1.nodes_superseded, 0);
        assert_eq!(stats1.nodes_retracted, 0);

        // Second run with identical inputs must be a no-op
        let (nodes2, stats2) = update_ledger_in_memory(
            nodes1.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(stats2.nodes_retracted, 0);
        assert_eq!(nodes1, nodes2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ledger_supersedes_on_single_value_property_change() -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Original name", "Original description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let initial_len = nodes1.len();

        // Modify the single-valued Canonical name (`572`)
        defn.name = "Updated name".to_string();
        let (nodes2, stats2) = update_ledger_in_memory(
            nodes1.clone(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;

        // Existing prefix of nodes must be byte-for-byte identical
        assert_eq!(&nodes2[..initial_len], &nodes1[..]);
        assert_eq!(stats2.nodes_superseded, 1);
        assert_eq!(stats2.nodes_retracted, 0);
        // Appended: 1 new string value node + 1 new `610` (`Has value`) node + 1 `591` (`Supersedes`) node + 2 provenance nodes (`638` + `610`) = 5
        assert_eq!(stats2.nodes_appended, 5);
        assert_eq!(
            nodes2[nodes2.len() - 3].tokens.first(),
            Some(&sh(DC_SUPERSEDES))
        );
        assert_eq!(
            nodes2[nodes2.len() - 2].tokens.first(),
            Some(&sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH))
        );
        assert_eq!(
            nodes2.last().unwrap().tokens.first(),
            Some(&sh(DC_HAS_VALUE))
        );
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        assert_eq!(
            index.get_single_property_string(
                DcShorthand::Short(900),
                sh(DC_CANONICAL_NAME),
            ),
            Some("Updated name"),
        );
        let (nodes3, stats3) = update_ledger_in_memory(
            nodes2.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats3.nodes_appended, 0);
        assert_eq!(stats3.nodes_superseded, 0);
        assert_eq!(stats3.nodes_retracted, 0);
        assert_eq!(nodes3, nodes2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ledger_retracts_on_statement_removal() -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let initial_len = nodes1.len();

        // Remove `@implies(571)` (`587`) and informal alias (`576`)
        defn.implies.clear();
        defn.aliases.clear();
        let (nodes2, stats2) = update_ledger_in_memory(
            nodes1.clone(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;

        assert_eq!(&nodes2[..initial_len], &nodes1[..]);
        // Retracted: 1 direct `587` statement + 2 nodes (`584` and `610`) for the multi-valued alias = 3
        // Appended: 3 retraction nodes + 2 provenance nodes (`638` + `610`) = 5
        assert_eq!(stats2.nodes_retracted, 3);
        assert_eq!(stats2.nodes_appended, 5);
        for node in &nodes2[initial_len..initial_len + 3] {
            assert_eq!(node.tokens.first(), Some(&sh(DC_RETRACTS)));
            assert_eq!(node.tokens.get(1), Some(&sh(DC_ENCLOSING_DOCUMENT)));
        }
        assert_eq!(
            nodes2[initial_len + 3].tokens.first(),
            Some(&sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH))
        );
        assert_eq!(
            nodes2[initial_len + 4].tokens.first(),
            Some(&sh(DC_HAS_VALUE))
        );
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        assert!(!index.has_direct_statement(
            DcShorthand::Short(587),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        ));
        assert!(
            index
                .get_multi_properties(
                    DcShorthand::Short(900),
                    DcShorthand::Short(576),
                )
                .is_empty()
        );
        let (nodes3, stats3) = update_ledger_in_memory(
            nodes2.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats3.nodes_appended, 0);
        assert_eq!(stats3.nodes_superseded, 0);
        assert_eq!(stats3.nodes_retracted, 0);
        assert_eq!(nodes3, nodes2);
        Ok(())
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

        let (nodes1, stats1) = update_ledger_in_memory(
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
        let (nodes2, stats2) = update_ledger_in_memory(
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
            nodes.push(LedgerNode {
                id: gid,
                tokens: encode_integer_value_tokens(i_u128),
                comment: format!("int {i}"),
                created_ns: None,
            });
        }
        let written = write_ledger_nodes_to_dir(&graph_dir, &nodes)?;
        assert_eq!(written, 3);

        let files = list_chunk_files(&graph_dir)?;
        assert_eq!(files.len(), 3);
        assert!(files[0].ends_with("85899_34592.ctbnodes"));
        assert!(files[1].ends_with("85899_34692.ctbnodes"));
        assert!(files[2].ends_with("85899_34792.ctbnodes"));

        let reloaded = load_ledger_nodes_from_dir(&graph_dir)?;
        assert_eq!(reloaded, nodes);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_empty_node_document_and_unwrapped_string_roundtrip() -> Result<()> {
        let empty_node = LedgerNode {
            id: SYSTEM_REGION_START,
            tokens: Vec::new(),
            comment: String::new(),
            created_ns: None,
        };
        assert_eq!(
            empty_node.format_line(),
            format!("l{SYSTEM_REGION_START}: #")
        );
        let parsed_empty = LedgerNode::parse_line(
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
            LedgerNode {
                id: SYSTEM_REGION_START,
                tokens: vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_BIDIRECTIONAL_CLASS),
                ],
                comment: "Seed entity".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: SYSTEM_REGION_START + 1,
                tokens: encode_string_value_tokens("Range"),
                comment: "\"Range\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: SYSTEM_REGION_START + 2,
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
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
            LedgerNode {
                id: id0,
                tokens: vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_BIDIRECTIONAL_CLASS),
                ],
                comment: "Seed entity".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: id1,
                tokens: encode_string_value_tokens("OldL"),
                comment: "\"OldL\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: id2,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    DcShorthand::Long(id0),
                    sh(DC_PROGRAMMATIC_IDENTIFIER),
                ),
                comment: "Has a".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: id3,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(id2),
                    DcShorthand::Long(id1),
                ),
                comment: "Old Has value".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: id4,
                tokens: encode_string_value_tokens("L"),
                comment: "\"L\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: id5,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(id2),
                    DcShorthand::Long(id4),
                ),
                comment: "New Has value".to_string(),
                created_ns: None,
            },
            LedgerNode {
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
        write_ledger_nodes_to_dir(&src_dir, &nodes)?;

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
        let nodes: Vec<LedgerNode> = (0..250u128)
            .map(|offset| LedgerNode {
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
        let bytes_per_node = two_node_bundle.len() - single_node_bundle.len();
        let header_len = single_node_bundle.len() - bytes_per_node;
        let max_bytes_for_60_nodes = header_len + bytes_per_node * 60;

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
    fn test_extension_regex_pattern_compilation_and_superseding() -> Result<()>
    {
        use crate::dc_def::FormatDetails;

        let mut fmt_defn =
            sample_dc_defn(192, "Internet Archive metadata XML", "IA XML");
        fmt_defn.dc_id = 2_228_416; // f192
        fmt_defn.script = ".Formats:database".to_string();
        fmt_defn.format = Some(FormatDetails {
            extensions: Some(".xml, ~_meta\\.xml$~".to_string()),
            ..FormatDetails::default()
        });
        let scripts = BTreeSet::from([".Formats:database".to_string()]);

        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            &[],
            &[fmt_defn.clone()],
            &scripts,
            None,
        )?;

        // Verify that `~_meta\.xml$~` compiled to a pattern node starting with `600` (`Wildcard pattern`)
        let has_wildcard_pattern = nodes1
            .iter()
            .any(|n| n.tokens.first() == Some(&sh(DC_WILDCARD_PATTERN)));
        assert!(
            has_wildcard_pattern,
            "Expected ~_meta\\.xml$~ to compile into a pattern node starting with Dc 600 (Wildcard pattern)"
        );

        // Now modify the regex extension on `f192` and verify that it supersedes via `591` (`Supersedes`)
        // without retracting the `584 f192 f264` (`Has a`) statement node.
        fmt_defn.format.as_mut().unwrap().extensions =
            Some(".xml, ~^_meta\\.xml$~".to_string());
        let (nodes2, stats2) =
            update_ledger_in_memory(nodes1, &[], &[fmt_defn], &scripts, None)?;
        assert_eq!(stats2.nodes_superseded, 1);
        assert_eq!(stats2.nodes_retracted, 0);
        assert_eq!(
            nodes2[nodes2.len() - 3].tokens.first(),
            Some(&sh(DC_SUPERSEDES))
        );
        assert_eq!(
            nodes2[nodes2.len() - 2].tokens.first(),
            Some(&sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH))
        );
        assert_eq!(
            nodes2.last().unwrap().tokens.first(),
            Some(&sh(DC_HAS_VALUE))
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

        let builder = LedgerBuilder::from_existing(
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
            LedgerBuilder::from_existing(Vec::new(), &single_props, labels);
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

    #[crate::ctb_test]
    fn test_live_system_graph_ledger_has_zero_drift() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let repo_root = crate::updater::find_repository_root()?;
        let stats = update_system_graph_ledger_with_options(
            &repo_root, None, true, None,
        )?;
        assert_eq!(
            stats.nodes_appended, 0,
            "System graph ledger had pending appends; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.nodes_superseded, 0,
            "System graph ledger had pending supersedes; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.nodes_retracted, 0,
            "System graph ledger had pending retractions; run ./scripts/validate-data-tables"
        );
        assert_eq!(
            stats.files_written, 0,
            "System graph ledger modified chunk files during test; run ./scripts/validate-data-tables"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_arbitrary_base_n_format_param_application_and_dc9() -> Result<()> {
        use crate::dc::DC_FORMAT_PARAM_APPLICATION;
        use crate::dc_def::FormatDetails;
        use crate::syntax::{DatasetRuleResolver, SyntaxRuleResolver};

        // 1. Test arbitrary Natural1 base (e.g. radix=123) in FormatExpr::Apply
        let mut fv_base =
            sample_dc_defn(354, "A radix in a number system", "Base");
        fv_base.dc_id = 2_228_578;
        fv_base.script = ".Formats:format_variant".to_string();
        fv_base.format = Some(FormatDetails {
            vary_as: Some("radix".to_string()),
            ..FormatDetails::default()
        });

        let mut base123 = sample_dc_defn(999, "Base 123 numeral", "Base123");
        base123.dc_id = 2_229_223;
        base123.script = ".Formats:number".to_string();
        base123.decompositions = vec!["<equiv>f350(radix=123)".to_string()];
        base123.format = Some(FormatDetails::default());

        let scripts = BTreeSet::from([
            ".Formats:format_variant".to_string(),
            ".Formats:number".to_string(),
        ]);
        let (nodes, _) = update_ledger_in_memory(
            Vec::new(),
            &[],
            &[fv_base, base123],
            &scripts,
            None,
        )?;
        let index = crate::seed_graph::SeedGraphIndex::from_nodes(nodes);

        // Verify integer value node 123 was created and referenced inside a `535 f350 258 f354 l<int_id> 259` node
        let expected_int_tokens = encode_integer_value_tokens(123);
        let int_node = index
            .nodes()
            .iter()
            .find(|n| n.tokens == expected_int_tokens)
            .expect("Expected integer value node for 123");
        assert_eq!(
            index.get_integer(DcShorthand::Long(int_node.id)),
            Some(123)
        );

        let apply_node = index
            .nodes()
            .iter()
            .find(|n| {
                n.tokens.first() == Some(&sh(DC_FORMAT_PARAM_APPLICATION))
            })
            .expect("Expected Dc 535 FormatParamApplication value node");
        assert_eq!(
            apply_node.tokens,
            vec![
                sh(DC_FORMAT_PARAM_APPLICATION),
                DcShorthand::Format(350),
                sh(DC_BEGIN_PARAMETER),
                DcShorthand::Format(354),
                DcShorthand::Long(int_node.id),
                sh(crate::dc::DC_END_PARAMETER),
            ]
        );

        let reconstructed = index.reconstruct_format_defns()?;
        let rec_base123 = reconstructed
            .iter()
            .find(|d| d.short_id == Some(999))
            .expect("Reconstructed Base123 format");
        assert_eq!(
            rec_base123.decompositions,
            vec!["<equiv>f350(radix=123)".to_string()]
        );

        // 2. Verify live SeedGraphIndex only uses `.Formats:format_variant` Dcs as targets of Dc 632,
        // and Dc 9 ("Gregorian calendar identifier") is recognized as a format in `.Formats:calendar`.
        let shared = crate::seed_graph::SeedGraphIndex::shared()?;
        for &(_, prop, val_tok) in shared.active_multi_props().keys() {
            if prop == sh(DC_FORMAT_VARIATION_ASPECT) {
                assert!(
                    matches!(val_tok, DcShorthand::Format(_)),
                    "Dc 632 (Format variation aspect) must only take a format_variant Dc, found {val_tok}"
                );
            }
        }

        let resolver = DatasetRuleResolver::load_from_seed_graph()?;
        let dc9_gid = crate::dc::short_to_long_dc(9);
        let calendar_sub = SubtypeConstraint::Target("calendar".to_string());
        assert!(resolver.token_satisfies_type(dc9_gid, "format", None));
        assert!(resolver.token_satisfies_type(
            dc9_gid,
            "format",
            Some(&calendar_sub)
        ));
        assert!(resolver.token_satisfies_type(dc9_gid, "type", None));
        assert!(resolver.token_satisfies_type(
            dc9_gid,
            "type",
            Some(&calendar_sub)
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_append_only_chunk_writer_and_baseline_guards() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let start_id = SYSTEM_REGION_START;
        let base_node_1 = LedgerNode {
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
        let base_node_2 = LedgerNode {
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
        let written_1 = write_ledger_nodes_to_dir(
            dir.path(),
            std::slice::from_ref(&base_node_1),
        )?;
        assert_eq!(written_1, 1);

        // Appending a second node writes only the delta suffix via O_APPEND.
        let both_nodes = vec![base_node_1.clone(), base_node_2.clone()];
        let written_2 = write_ledger_nodes_to_dir(dir.path(), &both_nodes)?;
        assert_eq!(written_2, 1);

        // Re-writing identical nodes is a no-op.
        let written_noop = write_ledger_nodes_to_dir(dir.path(), &both_nodes)?;
        assert_eq!(written_noop, 0);

        // Attempting to truncate back to 1 node must fail cleanly.
        let rollback_err = write_ledger_nodes_to_dir(
            dir.path(),
            std::slice::from_ref(&base_node_1),
        );
        assert!(
            rollback_err.is_err(),
            "Expected write_ledger_nodes_to_dir to reject rollback/truncation"
        );

        // Attempting to alter tokens or comments of an already-written node must fail.
        let mut mutated_node_1 = base_node_1.clone();
        mutated_node_1.tokens = vec![
            DcShorthand::Short(582),
            DcShorthand::Short(257),
            DcShorthand::Short(1),
        ];
        let mutate_err = write_ledger_nodes_to_dir(
            dir.path(),
            &[mutated_node_1.clone(), base_node_2.clone()],
        );
        assert!(
            mutate_err.is_err(),
            "Expected write_ledger_nodes_to_dir to reject mutation of existing node"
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
    fn test_idempotent_csv_reconciliation_retracts_duplicates_and_preserves_ambiguous_values()
    -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .context("Failed to resolve repo_root from CARGO_MANIFEST_DIR")?;
        let graph_dir = repo_root.join("assets/data/graph");
        let full_nodes = load_ledger_nodes_from_dir(&graph_dir)?;
        assert!(full_nodes.len() >= 23_752);

        // 1. Re-running CSV reconciliation on the current ledger must be an idempotent 0-append no-op,
        // and all 602 Dc 348 ("Ambiguous values") nodes in the committed ledger must remain active.
        let journal_path = repo_root.join(LEDGER_JOURNAL_REL_PATH);
        let parsed_journal = inspect_ledger_journal(&journal_path)?;
        let committed_pairs = parsed_journal.committed_pairs;
        let full_nodes_len = full_nodes.len();
        let (noop_items, _, noop_updated, noop_stats) =
            plan_csv_reconciliation_items_for_repo(
                repo_root,
                &full_nodes,
                &committed_pairs,
                None,
            )?;
        assert_eq!(noop_items.len(), 0);
        assert_eq!(noop_stats.nodes_appended, 0);
        assert_eq!(noop_stats.nodes_superseded, 0);
        assert_eq!(noop_stats.nodes_retracted, 0);
        assert_eq!(noop_updated.len(), full_nodes_len);
        drop(noop_items);
        drop(noop_updated);
        drop(committed_pairs);

        let live_index =
            crate::seed_graph::SeedGraphIndex::from_nodes(full_nodes);
        let active_ambiguous_count = live_index
            .nodes()
            .iter()
            .filter(|n| {
                !live_index.inactive_ids.contains(&n.id)
                    && crate::seed_graph::parse_ambiguous_values_tokens(
                        &n.tokens,
                    )
                    .is_some()
            })
            .count();
        assert_eq!(active_ambiguous_count, 602);
        drop(live_index);

        // 2. Self-contained synthetic test: when an existing ledger contains duplicate active
        // single-valued and multi-valued property statements alongside an active Dc 348
        // ("Ambiguous values") list node, general-purpose CSV reconciliation retracts the
        // duplicate statements via Dc 592 ("Retracts"), leaves the Dc 348 node untouched,
        // and is idempotent on subsequent runs.
        let defn = sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);
        let (mut seeded_nodes, _) = update_ledger_in_memory(
            Vec::new(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        // Drop the trailing 2 provenance nodes (`638` + `610`) so the synthetic duplicate
        // statements and Dc 348 list node are treated as pre-provenance CSV-owned seed nodes.
        seeded_nodes.truncate(seeded_nodes.len().saturating_sub(2));

        // Find the existing string value node for "Test character" (`Canonical name`, `Dc 572`)
        // and for "test-alias" (`Informal alias`, `Dc 576`).
        let name_tokens = encode_string_value_tokens("Test character");
        let name_val_id = seeded_nodes
            .iter()
            .find(|n| n.tokens == name_tokens)
            .context("Expected string value node for Canonical name")?
            .id;
        let alias_tokens = encode_string_value_tokens("test-alias");
        let alias_val_id = seeded_nodes
            .iter()
            .find(|n| n.tokens == alias_tokens)
            .context("Expected string value node for Informal alias")?
            .id;

        let next_id = seeded_nodes
            .last()
            .map_or(SYSTEM_REGION_START, |n| n.id.saturating_add(1));
        let dup_single_has_a_id = next_id;
        let dup_single_has_val_id = next_id.saturating_add(1);
        let dup_multi_has_a_id = next_id.saturating_add(2);
        let dup_multi_has_val_id = next_id.saturating_add(3);
        let ambiguous_node_id = next_id.saturating_add(4);

        seeded_nodes.push(LedgerNode {
            id: dup_single_has_a_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Short(900),
                sh(DC_CANONICAL_NAME),
            ),
            comment: "Duplicate single-valued Has a".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(LedgerNode {
            id: dup_single_has_val_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(dup_single_has_a_id),
                DcShorthand::Long(name_val_id),
            ),
            comment: "Duplicate single-valued Has value".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(LedgerNode {
            id: dup_multi_has_a_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Short(900),
                DcShorthand::Short(576),
            ),
            comment: "Duplicate multi-valued Has a".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(LedgerNode {
            id: dup_multi_has_val_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(dup_multi_has_a_id),
                DcShorthand::Long(alias_val_id),
            ),
            comment: "Duplicate multi-valued Has value".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(LedgerNode {
            id: ambiguous_node_id,
            tokens: vec![
                DcShorthand::Short(348),
                sh(DC_BEGIN_LIST),
                DcShorthand::Short(275),
                DcShorthand::Long(dup_single_has_val_id),
                DcShorthand::Short(312),
                DcShorthand::Long(dup_multi_has_val_id),
                sh(DC_END_LIST),
            ],
            comment: "Ambiguous values candidate list".to_string(),
            created_ns: None,
        });

        let pre_reconcile_len = seeded_nodes.len();
        let (reconciled_nodes, reconciled_stats) = update_ledger_in_memory(
            seeded_nodes,
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(reconciled_stats.nodes_superseded, 0);
        assert_eq!(reconciled_stats.nodes_retracted, 4);

        let actual_retracted_targets: BTreeSet<u128> = reconciled_nodes
            [pre_reconcile_len..]
            .iter()
            .filter_map(|n| {
                let (verb, subj, DcShorthand::Long(target_id)) =
                    parse_statement_tokens(&n.tokens)?
                else {
                    return None;
                };
                if verb == sh(DC_RETRACTS) && subj == sh(DC_ENCLOSING_DOCUMENT)
                {
                    Some(target_id)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            actual_retracted_targets,
            BTreeSet::from([
                dup_single_has_a_id,
                dup_single_has_val_id,
                dup_multi_has_a_id,
                dup_multi_has_val_id,
            ])
        );

        let index_after = crate::seed_graph::SeedGraphIndex::from_nodes(
            reconciled_nodes.clone(),
        );
        assert!(
            !index_after.inactive_ids.contains(&ambiguous_node_id),
            "Expected Dc 348 (Ambiguous values) node to remain active after duplicate retraction"
        );

        // 3. Re-running CSV reconciliation on `reconciled_nodes` must be a 0-append no-op.
        let (re_nodes, re_stats) = update_ledger_in_memory(
            reconciled_nodes.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(re_stats.nodes_appended, 0);
        assert_eq!(re_stats.nodes_superseded, 0);
        assert_eq!(re_stats.nodes_retracted, 0);
        assert_eq!(re_nodes, reconciled_nodes);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_context_scoped_wasm_decompositions_roundtrip_and_query()
    -> Result<()> {
        let mut op = sample_dc_defn(2544, "Sequence index read", "Get");
        op.script = ".EM Routines".to_string();
        op.decompositions = vec![
            "<semantic@2576 f203>1927 260 262 280 f208 263 712 6 f199 128 7 261 1928".to_string(),
            "<semantic@2576 275>1927 260 262 280 f208 263 712 6 f199 131 7 261 1928".to_string(),
            "<semantic@f208>1927 260 262 280 f208 263 712 6 f199 135 7 261 1928".to_string(),
        ];
        let scripts = BTreeSet::from([".EM Routines".to_string()]);
        let (nodes, stats) = update_ledger_in_memory(
            Vec::new(),
            std::slice::from_ref(&op),
            &[],
            &scripts,
            None,
        )?;
        assert!(stats.nodes_appended > 0);

        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes.clone());
        // Unscoped lookup ignores `Dc 646 "In context of"` entries.
        assert!(
            index
                .get_wasm_definition_tokens(DcShorthand::Short(2544))
                .is_none()
        );
        // Single-token context (`f208`).
        assert!(
            index
                .get_wasm_definition_tokens_in_context(
                    DcShorthand::Short(2544),
                    &[DcShorthand::Format(208)]
                )
                .is_some()
        );
        // Exact multi-token context (`2576 f203`) beats wildcard (`2576 275`).
        let u8_toks = index
            .get_wasm_definition_tokens_in_context(
                DcShorthand::Short(2544),
                &[DcShorthand::Short(2576), DcShorthand::Format(203)],
            )
            .expect("exact u8 list context");
        let wild_toks = index
            .get_wasm_definition_tokens_in_context(
                DcShorthand::Short(2544),
                &[
                    DcShorthand::Short(2576),
                    DcShorthand::Short(2576),
                    DcShorthand::Format(203),
                ],
            )
            .expect("wildcard nested list context");
        assert_ne!(u8_toks, wild_toks);

        // Lossless reconstruction of `<semantic@...>` entries and idempotent reconciliation.
        let rec = index.reconstruct_dc_defns()?;
        let rec_op = rec
            .iter()
            .find(|d| d.short_id == Some(2544))
            .expect("reconstructed 2544");
        let expected_set: BTreeSet<String> =
            op.decompositions.iter().cloned().collect();
        let actual_set: BTreeSet<String> =
            rec_op.decompositions.iter().cloned().collect();
        assert_eq!(actual_set, expected_set);

        let (_, re_stats) = update_ledger_in_memory(
            nodes,
            std::slice::from_ref(&op),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(re_stats.nodes_appended, 0);
        assert_eq!(re_stats.nodes_retracted, 0);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_intern_embedded_frames_interns_strings_comments_identifiers_and_dedups()
    -> Result<()> {
        let mut builder = LedgerBuilder::from_existing(
            Vec::new(),
            &HashSet::new(),
            HashMap::new(),
        );

        let standalone = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0xD800),
            DcShorthand::Short(255),
            DcShorthand::Short(261),
            DcShorthand::Short(261),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone)?,
            standalone
        );
        let standalone_cmt = vec![
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x63),
            DcShorthand::Short(248),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone_cmt)?,
            standalone_cmt
        );
        let standalone_ident = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x78),
            DcShorthand::Short(271),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone_ident)?,
            standalone_ident
        );

        // Compound node interns bare payloads inside identifier (`270..271`),
        // single-line/block comments (`246..248`, `249..251`), and `[string]` (`260..261`).
        let compound = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x41),
            DcShorthand::Unicode(0x42),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x63),
            DcShorthand::Short(248),
            DcShorthand::Short(249),
            DcShorthand::Unicode(0x62),
            DcShorthand::Short(251),
            DcShorthand::Short(260),
            DcShorthand::Short(2580),
            DcShorthand::Unicode(0xD800),
            DcShorthand::Short(255),
            DcShorthand::Short(261),
            DcShorthand::Short(261),
            DcShorthand::Short(2204),
        ];
        let interned_compound =
            builder.intern_embedded_frames_in_value_node(&compound)?;
        assert_eq!(interned_compound.len(), 13);
        let (
            Some(&DcShorthand::Long(ab_id)),
            Some(&DcShorthand::Long(c_id)),
            Some(&DcShorthand::Long(b_id)),
            Some(&DcShorthand::Long(str_payload_id)),
        ) = (
            interned_compound.get(1),
            interned_compound.get(4),
            interned_compound.get(7),
            interned_compound.get(10),
        )
        else {
            bail!("Expected bare Long payload IDs inside interned frames");
        };
        assert_eq!(
            builder.get_node(ab_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x41), DcShorthand::Unicode(0x42)]
        );
        assert_eq!(
            builder.get_node(c_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x63)]
        );
        assert_eq!(
            builder.get_node(b_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x62)]
        );
        assert_eq!(
            builder.get_node(str_payload_id).unwrap().tokens,
            vec![
                DcShorthand::Short(2580),
                DcShorthand::Unicode(0xD800),
                DcShorthand::Short(261),
            ]
        );
        assert_eq!(interned_compound.get(12), Some(&DcShorthand::Short(2204)));

        // Historical pure-Unicode interned run node (`4ffe190f3`-era ledger chunks)
        // must still expand inline, while `dc/l<id>` atom references stay intact.
        let legacy_unicode_id = builder.get_or_insert_value_node(
            vec![DcShorthand::Unicode(0x66), DcShorthand::Unicode(0x6f)],
            "\"fo\"".to_string(),
        )?;
        let atom_str_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(260),
                DcShorthand::Unicode(0x78),
                DcShorthand::Short(261),
            ],
            "\"x\"".to_string(),
        )?;
        let legacy_ident_with_atom = vec![
            DcShorthand::Short(270),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(atom_str_id),
            DcShorthand::Short(261),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(261),
        ];
        let expected_legacy = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(atom_str_id),
            DcShorthand::Short(261),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(261),
        ];

        let index = crate::seed_graph::SeedGraphIndex::from_nodes(
            builder.write_state.nodes.clone(),
        );
        let expanded = index.expand_interned_string_nodes(&interned_compound);
        assert_eq!(expanded, compound);
        assert_eq!(
            index.expand_interned_string_nodes(&legacy_ident_with_atom),
            expected_legacy
        );

        // Zero-churn expanded-equivalence check + shared interned frame reuse:
        // An existing active un-interned compound node must be returned as-is
        // (zero churn), while new/edited nodes intern & reuse comments/idents.
        let untouched_tokens = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x7a),
            DcShorthand::Short(248),
            DcShorthand::Short(2204),
        ];
        let untouched_id = builder.get_or_insert_value_node(
            untouched_tokens.clone(),
            "untouched".to_string(),
        )?;
        let count_before_reuse = builder.write_state.nodes.len();
        let resolved_untouched =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: untouched_tokens,
                comment: "untouched".to_string(),
            })?;
        assert_eq!(resolved_untouched, DcShorthand::Long(untouched_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_reuse);

        // Also when an existing active node had interned strings only, matching
        // its expanded tokens prevents re-interning or superseding it!
        let existing_str_interned_tokens = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Long(atom_str_id),
        ];
        let existing_str_interned_id = builder.get_or_insert_value_node(
            existing_str_interned_tokens,
            "str-interned-only".to_string(),
        )?;
        let expanded_equivalent = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x78),
            DcShorthand::Short(261),
        ];
        let count_before_equiv = builder.write_state.nodes.len();
        let resolved_equiv =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: expanded_equivalent,
                comment: "equiv".to_string(),
            })?;
        assert_eq!(resolved_equiv, DcShorthand::Long(existing_str_interned_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_equiv);

        // Property strings (`make_string_value_spec("foo")`), `[string]` literals,
        // identifiers, and comments all share one bare `"foo"` node!
        let DcShorthand::Long(foo_bare_id) =
            builder.resolve_value_spec(&make_string_value_spec("foo"))?
        else {
            bail!("Expected Long node ID for property string \"foo\"");
        };
        let count_after_foo = builder.write_state.nodes.len();
        let edited1 = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x7a),
            DcShorthand::Short(248),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(264),
            DcShorthand::Short(263),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(261),
            DcShorthand::Short(2205),
        ];
        let edited2 = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(248),
            DcShorthand::Short(2206),
        ];
        let DcShorthand::Long(e1_id) =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: edited1,
                comment: "edited1".to_string(),
            })?
        else {
            bail!("Expected Long node ID for edited1");
        };
        let after_e1 = builder.write_state.nodes.len();
        // Reused bare "foo" for both ident and string; allocated only bare "z" + e1 = 2 nodes!
        assert_eq!(after_e1 - count_after_foo, 2);
        let DcShorthand::Long(e2_id) =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: edited2,
                comment: "edited2".to_string(),
            })?
        else {
            bail!("Expected Long node ID for edited2");
        };
        // Reused bare "foo" for both ident and comment -> only +1 node!
        assert_eq!(builder.write_state.nodes.len() - after_e1, 1);
        let e1_toks = &builder.get_node(e1_id).unwrap().tokens;
        let e2_toks = &builder.get_node(e2_id).unwrap().tokens;
        assert_eq!(e1_toks.get(1), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e1_toks.get(10), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e2_toks.get(1), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e2_toks.get(4), Some(&DcShorthand::Long(foo_bare_id)));

        // StageL list of atom Dcs (`l/dc: dc:260 ::`) keeps `[260 262 640 263 260 261]`
        // unnormalized verbatim, while `.WASM` `Routine` literals (`260 262 280 .. 261`)
        // inside `1927..1928` still intern as complete routine nodes.
        let list_atom_tokens = vec![
            DcShorthand::Short(2578),
            DcShorthand::Short(640),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(640),
            DcShorthand::Short(263),
            DcShorthand::Short(260),
            DcShorthand::Short(261),
            DcShorthand::Short(2579),
        ];
        let interned_list_atom =
            builder.intern_embedded_frames_in_value_node(&list_atom_tokens)?;
        assert_eq!(interned_list_atom, list_atom_tokens);
        let wasm_prog_tokens = vec![
            DcShorthand::Short(1927),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(280),
            DcShorthand::Format(208),
            DcShorthand::Short(263),
            DcShorthand::Short(261),
            DcShorthand::Short(1928),
        ];
        let interned_wasm_prog =
            builder.intern_embedded_frames_in_value_node(&wasm_prog_tokens)?;
        assert_eq!(interned_wasm_prog.len(), 3);
        assert!(matches!(
            interned_wasm_prog.get(1),
            Some(DcShorthand::Long(_))
        ));
        let idx_after_atom = crate::seed_graph::SeedGraphIndex::from_nodes(
            builder.write_state.nodes.clone(),
        );
        assert_eq!(
            idx_after_atom.expand_interned_string_nodes(&interned_list_atom),
            list_atom_tokens
        );
        assert_eq!(
            idx_after_atom.expand_interned_string_nodes(&interned_wasm_prog),
            wasm_prog_tokens
        );

        // When two active nodes share identical expanded tokens (an older
        // legacy-unicode node `old_dup_id` and a newer string-interned node
        // `newer_dup_id`), `resolve_value_spec` must select `newer_dup_id`
        // (zero churn on string-interned nodes!).
        let y_legacy_id = builder.get_or_insert_value_node(
            vec![DcShorthand::Unicode(0x79)],
            "legacy y".to_string(),
        )?;
        let _old_dup_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(270),
                DcShorthand::Unicode(0x6e),
                DcShorthand::Short(271),
                DcShorthand::Short(260),
                DcShorthand::Long(y_legacy_id),
                DcShorthand::Short(261),
                DcShorthand::Short(2207),
            ],
            "old-legacy".to_string(),
        )?;
        let y_str_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(260),
                DcShorthand::Unicode(0x79),
                DcShorthand::Short(261),
            ],
            "\"y\"".to_string(),
        )?;
        let newer_dup_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(270),
                DcShorthand::Unicode(0x6e),
                DcShorthand::Short(271),
                DcShorthand::Long(y_str_id),
                DcShorthand::Short(2207),
            ],
            "newer-str-interned".to_string(),
        )?;
        let count_before_dup_check = builder.write_state.nodes.len();
        let resolved_dup =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: vec![
                    DcShorthand::Short(270),
                    DcShorthand::Unicode(0x6e),
                    DcShorthand::Short(271),
                    DcShorthand::Short(260),
                    DcShorthand::Unicode(0x79),
                    DcShorthand::Short(261),
                    DcShorthand::Short(2207),
                ],
                comment: "check-priority".to_string(),
            })?;
        assert_eq!(resolved_dup, DcShorthand::Long(newer_dup_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_dup_check);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_csv_reconciliation_cancels_retraction_and_guards_ownership_and_supersession()
    -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_ledger_in_memory(
            Vec::new(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;

        // 1. Retract `@implies(571)` (direct `587`) and informal alias (`576` `Has a` + `Has value`),
        // then remove and re-add them -> must cancel prior `Dc 592` retractions rather than duplicating!
        let orig_implies_id = nodes1
            .iter()
            .find(|n| {
                n.tokens
                    == encode_statement_tokens(
                        sh(DC_IS_SUBTYPE_OF),
                        DcShorthand::Short(900),
                        DcShorthand::Short(571),
                    )
            })
            .context("Expected original 587 statement")?
            .id;
        let orig_alias_has_a_id = nodes1
            .iter()
            .find(|n| {
                n.tokens
                    == encode_statement_tokens(
                        sh(DC_HAS_A),
                        DcShorthand::Short(900),
                        sh(DC_INFORMAL_ALIAS),
                    )
            })
            .context("Expected original alias Has a statement")?
            .id;
        let orig_alias_val_str_id = nodes1
            .iter()
            .find(|n| n.tokens == encode_string_value_tokens("test-alias"))
            .context("Expected alias string node")?
            .id;

        let mut defn_removed = defn.clone();
        defn_removed.implies.clear();
        defn_removed.aliases.clear();
        let (nodes2, stats2) = update_ledger_in_memory(
            nodes1,
            &[defn_removed],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats2.nodes_retracted, 3);

        let idx2 =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        let retract_implies_id = idx2
            .retracted_by(orig_implies_id)
            .context("Expected orig_implies to be retracted")?;
        let retract_alias_has_a_id = idx2
            .retracted_by(orig_alias_has_a_id)
            .context("Expected alias Has a to be retracted")?;

        // Re-assert both `@implies(571)` and `"test-alias"`:
        let (nodes3, stats3) = update_ledger_in_memory(
            nodes2.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        // Must append 3 cancellation `592 615 l<retract_id>` nodes + 2 provenance nodes = 5 (zero duplicate 587/584/610 nodes!)
        assert_eq!(stats3.nodes_appended, 5);
        assert!(nodes3[nodes2.len()..nodes2.len() + 3].iter().all(|n| {
            n.tokens.first() == Some(&sh(DC_RETRACTS))
                && n.tokens.get(1) == Some(&sh(DC_ENCLOSING_DOCUMENT))
        }));
        assert!(nodes3.iter().any(|n| {
            n.tokens
                == encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(retract_implies_id),
                )
        }));
        assert!(nodes3.iter().any(|n| {
            n.tokens
                == encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(retract_alias_has_a_id),
                )
        }));
        let idx3 =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes3.clone());
        assert!(idx3.has_direct_statement(
            sh(DC_IS_SUBTYPE_OF),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        ));
        assert!(idx3.is_node_active(orig_implies_id));
        assert!(idx3.is_node_active(orig_alias_has_a_id));
        assert_eq!(
            idx3.get_multi_properties(
                DcShorthand::Short(900),
                sh(DC_INFORMAL_ALIAS),
            )
            .len(),
            1
        );
        assert_eq!(
            idx3.get_multi_properties(
                DcShorthand::Short(900),
                sh(DC_INFORMAL_ALIAS),
            )[0]
            .value,
            DcShorthand::Long(orig_alias_val_str_id)
        );
        // Subsequent reconciliation must be an exact idempotent no-op!
        let (nodes4, stats4) = update_ledger_in_memory(
            nodes3.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats4.nodes_appended, 0);
        assert_eq!(nodes4, nodes3);

        // 2. Retracted value node (`592 615 l<val_id>`) via CSV is un-retracted when needed again;
        // retracted via Manual is NEVER auto-cancelled by CSV reconciliation; superseded (`591`) is NOT un-retracted!
        let (mut base_nodes, _) =
            update_ledger_in_memory(Vec::new(), &[], &[], &scripts, None)?;
        let manual_val_tokens =
            encode_string_value_tokens("manual-retractable-val");
        let manual_val_id =
            SYSTEM_REGION_START + u128::try_from(base_nodes.len())?;
        base_nodes.push(LedgerNode {
            id: manual_val_id,
            tokens: manual_val_tokens.clone(),
            comment: "\"manual-retractable-val\"".to_string(),
            created_ns: None,
        });
        let manual_ret_id = manual_val_id + 1;
        base_nodes.push(LedgerNode {
            id: manual_ret_id,
            tokens: encode_statement_tokens(
                sh(DC_RETRACTS),
                sh(DC_ENCLOSING_DOCUMENT),
                DcShorthand::Long(manual_val_id),
            ),
            comment: "Manual retract".to_string(),
            created_ns: None,
        });
        let mut prov_map = NodeProvenanceMap::default();
        prov_map.insert(NodeProvenanceEntry {
            node_id: manual_val_id,
            provenance: NodeProvenance::Manual,
            rationale: Some("Manual value".to_string()),
            allocated_file: None,
        });
        prov_map.insert(NodeProvenanceEntry {
            node_id: manual_ret_id,
            provenance: NodeProvenance::Manual,
            rationale: Some("Manual withdrawal".to_string()),
            allocated_file: None,
        });
        let mut ws = SystemGraphWriteState::from_nodes_and_provenance(
            &base_nodes,
            prov_map,
        );
        // CSV must NOT cancel the Manual retraction!
        assert!(
            ws.try_unretract_matching_node(
                &manual_val_tokens,
                NodeProvenance::Csv,
            )?
            .is_none()
        );
        // Manual actor CAN cancel a historical retraction (`592 615 l<retract_stmt_id>` targets a statement, not a value)!
        let res = ws.try_unretract_matching_node(
            &manual_val_tokens,
            NodeProvenance::Manual,
        )?;
        assert_eq!(res, Some((manual_val_id, manual_ret_id)));
        assert!(!ws.inactive_ids.contains(&manual_val_id));

        // Approach A: Writer layer MUST reject `Dc 592 "Retracts"` and `Dc 591 "Supersedes"` targeting pure value nodes!
        let csv_val_tokens = encode_string_value_tokens("csv-immutable-val");
        let csv_val_id = ws.validate_and_append_node(
            csv_val_tokens,
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let ret_val_err = ws
            .validate_and_append_node(
                encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(csv_val_id),
                ),
                NodeProvenance::Csv,
                None,
                None,
                DuplicatePolicy::AllowDistinctInstance,
                "test",
            )
            .unwrap_err();
        assert!(
            ret_val_err.to_string().contains("pure value node"),
            "Unexpected error: {ret_val_err}"
        );
        let sup_other_val_id = ws.validate_and_append_node(
            encode_string_value_tokens("replacement-val"),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let sup_val_err = ws
            .validate_and_append_node(
                encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(sup_other_val_id),
                    DcShorthand::Long(csv_val_id),
                ),
                NodeProvenance::Csv,
                None,
                None,
                DuplicatePolicy::AllowDistinctInstance,
                "test",
            )
            .unwrap_err();
        assert!(
            sup_val_err.to_string().contains("pure value node"),
            "Unexpected error: {sup_val_err}"
        );

        // Relationship statements CAN still be retracted, un-retracted, and superseded (and superseded statements are NOT un-retracted)!
        let csv_stmt_tokens = encode_statement_tokens(
            sh(DC_IS_BASED_ON),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        );
        let csv_stmt_id = ws.validate_and_append_node(
            csv_stmt_tokens.clone(),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let csv_ret_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_RETRACTS),
                sh(DC_ENCLOSING_DOCUMENT),
                DcShorthand::Long(csv_stmt_id),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;
        assert_eq!(
            ws.try_unretract_matching_node(
                &csv_stmt_tokens,
                NodeProvenance::Csv,
            )?,
            Some((csv_stmt_id, csv_ret_id))
        );
        assert!(!ws.inactive_ids.contains(&csv_stmt_id));

        let sup_new_stmt_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_IS_BASED_ON),
                DcShorthand::Short(900),
                DcShorthand::Short(572),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let _ = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_SUPERSEDES),
                DcShorthand::Long(sup_new_stmt_id),
                DcShorthand::Long(csv_stmt_id),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;
        assert!(
            ws.try_unretract_matching_node(
                &csv_stmt_tokens,
                NodeProvenance::Csv,
            )?
            .is_none()
        );
        let _ = &defn.name;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_new_ctbnodes_omit_comments_preserving_existing_and_explain_ctbnodes()
    -> Result<()> {
        let dir = tempfile::tempdir()?;
        let legacy_node = LedgerNode {
            id: SYSTEM_REGION_START,
            tokens: encode_string_value_tokens("legacy_ident"),
            comment: "\"legacy_ident\"".to_string(),
            created_ns: Some(1_700_000_000_000_000_000),
        };
        write_ledger_nodes_to_dir(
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

        write_ledger_nodes_to_dir(dir.path(), &ws.nodes)?;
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
            update_ledger_in_memory(Vec::new(), &[defn], &[], &scripts, None)?;
        assert!(csv_stats.nodes_appended > 0);
        for node in &csv_nodes {
            assert!(
                node.created_ns.is_some(),
                "update_ledger_in_memory node l{} missing created_ns",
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
        let reparsed = load_ledger_nodes_from_str(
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

        let missing_ts_node = LedgerNode {
            id: SYSTEM_REGION_START,
            tokens: vec![DcShorthand::Unicode(65)],
            comment: String::new(),
            created_ns: None,
        };
        let err = PlannedLedgerItem::from_new_node(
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
            .expect("repo root");
        let ucd_path = repo_root.join(UNICODE_17_DERIVED_GC_REL_PATH);
        let ucd_bytes = std::fs::read(&ucd_path)?;

        let defn = sample_dc_defn(900, "Test character", "Initial description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, stats1) = update_ledger_in_memory_with_extra_state(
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
        let (nodes2, stats2) = update_ledger_in_memory_with_extra_state(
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
