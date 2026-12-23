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

//! Serialization and deserialization infrastructure for `DcMixed` documents.
//!
//! Provides the [`DcMixedEncode`] and [`DcMixedDecode`] traits,
//! [`DcProjectionContext`], primitive codec implementations, and universal
//! roundtrip verification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use anyhow::anyhow;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use ctb_formats_utilities::FormatId;

use ctb_formats_dcdata::dc::{
    DC_BEGIN_DATE_DURATION, DC_BEGIN_DATE_MAGNITUDE,
    DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
    DC_BEGIN_LEGACY_KV_MAP, DC_BEGIN_LIST, DC_BEGIN_LITERAL,
    DC_BEGIN_TIME_MOMENT, DC_BEGIN_TUPLE, DC_BEGIN_TYPE_DEF, DC_BOOLEAN_FALSE,
    DC_BOOLEAN_TRUE, DC_END_DATE_DURATION, DC_END_DATE_MAGNITUDE,
    DC_END_FORMAT_REPRESENTATION, DC_END_KV_MAP, DC_END_KV_PAIR, DC_END_LIST,
    DC_END_LITERAL, DC_END_TIME_MOMENT, DC_END_TUPLE, DC_END_TYPE_DEF,
    DC_EQUIVALENT_REPRESENTATIONS, DC_FILE_PATH_DELIMITER,
    DC_LIST_ELEMENT_SEPARATOR, DC_NEGATIVE, DC_OPTIONAL_ABSENT,
    DC_OPTIONAL_PRESENT, DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS, DC_POSITIVE,
    DC_REFERENCE_BOUND_VALUE, DC_REFERENCE_NAMED_OBJECT,
    DC_START_ENCAPSULATION_BINARY, DC_TYPE_ANY, DC_TYPE_INTERSECTION,
    DC_TYPE_STRING, DC_TYPE_UNION,
};

use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver,
};

use crate::dc_mixed::{DcMixed, DcMixedChunks, DcMstr, DcMstring};
use crate::dc_source::DcFieldAnnotation;
use crate::navigator::{
    DcBinaryResolver, DcDocumentNavigator, DcExpressionEvaluator,
    DcForgivingDefault, DcProjectionPolicy, DcSyntaxArena, DcSyntaxKind,
    NodeId,
};
use crate::shared::SharedValueContext;
use crate::{DcChar, DcChars};

mod context;
mod formats_and_paths;
mod primitives;
mod temporal_and_arrays;

pub use context::*;
pub use formats_and_paths::*;
pub use primitives::*;
pub use temporal_and_arrays::*;

// STYLE NOTE TO LLM TOOLS: This file (tests excepted) MUST use Dc roles for parsing, not consts or numbers, so that aliases and expressions are resolved correctly. Consts may be used in encoders.

/// Serializes values to DcMM through a shared, fallible streaming encoder.
pub trait DcMixedEncode {
    fn encode_dc_mixed(&self, mst: &mut DcMstring) -> Result<()> {
        self.encode_dc_mixed_to(&mut mst.writer())
    }

    fn encode_dc_mixed_with_context(
        &self,
        mst: &mut DcMstring,
        context: &SharedValueContext,
    ) -> Result<()> {
        self.encode_dc_mixed_to_with_context(&mut mst.writer(), context)
    }

    fn encode_format_elements_with_context(
        &self,
        format: DcChar,
        mst: &mut DcMstring,
        context: &SharedValueContext,
    ) -> Result<()> {
        self.encode_format_elements_to_with_context(
            format,
            &mut mst.writer(),
            context,
        )
    }

    /// Writes a complete DcMM document, including its header.
    fn write_dc_mixed(&self, output: &mut dyn std::io::Write) -> Result<()> {
        output.write_all(DcMstring::new().as_bytes())?;
        self.encode_dc_mixed_to(&mut crate::DcWriter::new(output))
    }

    /// Encodes a new mixed-mode string, not a preserved source string.
    fn to_dc_mixed(&self) -> Result<DcMstring> {
        let mut source = DcMstring::new();
        self.encode_dc_mixed(&mut source)?;
        Ok(source)
    }

    /// Encodes a new DcUtf string, explicitly converting any encapsulations.
    fn to_dc_string(&self) -> Result<crate::DcString> {
        DcMstr::to_dc_string(&self.to_dc_mixed()?)
    }

    /// Serializes a record without a document header.
    ///
    /// # Errors
    /// Returns an error if serialization fails.
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()>;

    /// Encodes with explicit definitions already persisted by the caller.
    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        _context: &crate::SharedValueContext,
    ) -> Result<()> {
        self.encode_dc_mixed_to(mst)
    }

    /// Encodes this value inside a `Dc 511 [format] ... Dc 512` format representation container.
    fn encode_format_elements_to_with_context(
        &self,
        format: DcChar,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        let _ = format;
        self.encode_dc_mixed_to_with_context(mst, context)
    }
}

/// Trait for types that can be projected from a parsed [`NodeId`] in a [`DcSyntaxArena`].
pub trait DcMixedDecode: Sized {
    /// Projects a document and returns the number of roots consumed.
    ///
    /// Node projection must remain local; only this entrypoint may use a
    /// document's root sequence. The caller reports any remaining roots.
    ///
    /// # Errors
    /// Returns an error if the document is empty or projection fails.
    fn decode_dc_document(
        ctx: &mut DcProjectionContext<'_, '_>,
        roots: &[NodeId],
    ) -> Result<(Self, usize)> {
        let root = roots
            .first()
            .copied()
            .context("Empty document cannot be decoded into typed value")?;
        Ok((Self::decode_dc_node(ctx, root)?, 1))
    }

    /// Projects an instance from the given syntax `node_id` under `ctx`.
    ///
    /// # Errors
    /// Returns an error if unexpected characters, malformed data, or missing
    /// required fields are encountered and `ctx.policy` specifies an error action.
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self>;
}

/// Normalized field input shared by ordinary and flattened record projection.
#[derive(Debug, Clone, Copy)]
pub struct FieldProjectionSpec {
    /// Semantic field tag selected by the containing record.
    pub tag: u128,
    /// Parsed node containing the field's value.
    pub value_node: NodeId,
    /// Original field node retained for annotations and diagnostics.
    pub source_node: NodeId,
}

/// Trait for types whose fields can be serialized or deserialized in a flattened context.
pub trait DcMixedFlattened: Sized {
    type State: Default;
    fn encode_flattened_fields(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &SharedValueContext,
    ) -> Result<()>;
    fn encode_empty_flattened_marker(
        &self,
        _mst: &mut crate::DcWriter<'_>,
        _context: &SharedValueContext,
    ) -> Result<()> {
        Ok(())
    }
    fn decode_flattened_field(
        state: &mut Self::State,
        tag: u128,
        ctx: &mut DcProjectionContext<'_, '_>,
        val_id: NodeId,
        source_node: NodeId,
    ) -> Result<bool>;
    fn finish_flattened(
        state: Self::State,
        ctx: &mut DcProjectionContext<'_, '_>,
    ) -> Result<Self>;
}

/// Finalizes a flattened field using the containing record's recovery policy.
///
/// A recovered malformed field is absent, just like a failed ordinary field.
///
/// # Errors
/// Returns the finalization error when malformed fields are errors.
pub fn finish_flattened_field<T: DcMixedFlattened>(
    state: T::State,
    ctx: &mut DcProjectionContext<'_, '_>,
    field: &str,
) -> Result<Option<T>> {
    let diagnostic_start = ctx.diagnostics().len();
    match T::finish_flattened(state, ctx) {
        Ok(value) => Ok(Some(value)),
        Err(error) => {
            if ctx
                .diagnostics()
                .iter()
                .skip(diagnostic_start)
                .any(|diagnostic| diagnostic.is_error)
            {
                return Err(error);
            }
            ctx.handle_diagnostic(
                ctx.policy.malformed_field,
                format!("Malformed flattened field `{field}`: {error:#}"),
            )?;
            Ok(None)
        }
    }
}

/// Trait indicating whether an alternative representation is lossless given serialization context.
pub trait LosslessWithContext {
    /// Returns true if this representation is completely lossless in the current context.
    fn is_lossless(&self, _context: &crate::SharedValueContext) -> bool {
        true
    }
}

impl crate::DcMstr {
    /// Interprets the entire string as a typed value without changing source.
    ///
    /// # Errors
    /// Returns an error on unsupported syntax, missing fields, or trailing data.
    pub fn decode<T: DcMixedDecode>(
        &self,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<T> {
        let nav = crate::DcDocumentNavigator::from_mstr(self);
        let resolver = nav.effective_resolver();
        self.decode_with_resolver_and_context(resolver.as_ref(), None, policy)
    }

    /// Interprets the whole string with explicitly supplied outer bindings.
    ///
    /// # Errors
    /// Returns an error if interpretation fails or trailing content remains.
    pub fn decode_with_context<T: DcMixedDecode>(
        &self,
        context: &crate::SharedValueContext,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<T> {
        let nav = crate::DcDocumentNavigator::from_mstr(self);
        let resolver = nav.effective_resolver();
        self.decode_with_resolver_and_context(
            resolver.as_ref(),
            Some(context),
            policy,
        )
    }

    /// Interprets the string using a custom [`SyntaxRuleResolver`].
    ///
    /// # Errors
    /// Returns an error if interpretation fails or trailing content remains.
    pub fn decode_with_resolver<T: DcMixedDecode>(
        &self,
        resolver: &dyn SyntaxRuleResolver,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<T> {
        self.decode_with_resolver_and_context(resolver, None, policy)
    }

    /// Interprets the string using a custom [`SyntaxRuleResolver`] and optional
    /// outer shared context.
    ///
    /// # Errors
    /// Returns an error if interpretation fails or trailing content remains.
    pub fn decode_with_resolver_and_context<T: DcMixedDecode>(
        &self,
        resolver: &dyn SyntaxRuleResolver,
        context: Option<&crate::SharedValueContext>,
        policy: &crate::DcProjectionPolicy,
    ) -> Result<T> {
        let mut nav = crate::DcDocumentNavigator::from_mstr(self);
        let mut arena = crate::DcSyntaxArena::new();
        nav.parse_document_into_arena_with_resolver(
            &mut arena, policy, resolver,
        )?;
        let mut ctx = DcProjectionContext::with_all_resolvers(
            &arena,
            policy,
            context,
            Some(&mut nav),
            Some(resolver),
            None,
        );
        let roots = ctx.strip_leading_document_most_recent_root(arena.roots());
        let (res, consumed) = T::decode_dc_document(&mut ctx, roots)?;
        ctx.handle_remaining_nodes(
            roots
                .get(consumed..)
                .context("Invalid document root consumption")?,
        )?;
        Ok(res)
    }
}

/// Trait for types that can convert to and from a numeric Dc representation.
/// Used for fields with equivalent numeric representations (`equivalents = (..., number)`).
pub trait DcMixedNumber: Sized {
    /// Serializes this instance as a Dc number.
    ///
    /// # Errors
    /// Returns an error if serialization fails.
    fn encode_dc_number(&self, mst: &mut crate::DcWriter<'_>) -> Result<()>;

    /// Deserializes an instance from a numeric Dc representation.
    ///
    /// # Errors
    /// Returns an error if decoding fails or the number cannot be converted.
    fn decode_dc_number(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self>;
}

macro_rules! impl_dc_mixed_number_primitive {
    ($($t:ty),*) => {
        $(
            impl DcMixedNumber for $t {
                fn encode_dc_number(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
                    self.encode_dc_mixed_to(mst)
                }
                fn decode_dc_number(
                    ctx: &mut DcProjectionContext<'_, '_>,
                    node_id: NodeId,
                ) -> Result<Self> {
                    Self::decode_dc_node(ctx, node_id)
                }
            }
        )*
    };
}

impl_dc_mixed_number_primitive!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);

/// Wrapper for raw binary byte buffers serialized via `TYPE_BINARY_SHA256`
/// encapsulation (`Dc 203` .. `Dc 204`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct BinaryPayload(pub Vec<u8>);

impl BinaryPayload {
    /// Wraps a byte vector into a `BinaryPayload`.
    #[must_use]
    pub const fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// Unwraps the underlying byte vector.
    #[must_use]
    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }
}

impl AsRef<[u8]> for BinaryPayload {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl From<&[u8]> for BinaryPayload {
    fn from(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }
}

impl From<Vec<u8>> for BinaryPayload {
    fn from(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }
}

impl From<BinaryPayload> for Vec<u8> {
    fn from(payload: BinaryPayload) -> Self {
        payload.0
    }
}

impl DcMixedEncode for BinaryPayload {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_binary_with_sha256(&self.0)
    }
}

impl DcMixedDecode for BinaryPayload {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let payload = match &ctx.node(node_id)?.kind {
                DcSyntaxKind::Binary { payload, .. } => payload.clone(),
                other => bail!(
                    "Expected Binary node for BinaryPayload, found {other:?}"
                ),
            };
            let bytes = ctx.materialize_binary(&payload).context(
                "Failed to materialize binary payload in DcSyntaxNode",
            )?;
            Ok(Self(bytes.into_owned()))
        })
    }
}

/// Binary data retained as an owned buffer or an offset in a backing document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LazyBinaryPayload(pub crate::navigator::BinaryPayloadRef<'static>);

impl DcMixedEncode for LazyBinaryPayload {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_binary_ref(&self.0)
    }
}

impl DcMixedDecode for LazyBinaryPayload {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        use crate::navigator::BinaryPayloadRef;
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let payload = match &ctx.node(node_id)?.kind {
                DcSyntaxKind::Binary { payload, .. } => payload,
                other => bail!("Expected binary payload, found {other:?}"),
            };
            let owned = match payload {
                BinaryPayloadRef::Source { source_id, len } => {
                    BinaryPayloadRef::Source {
                        source_id: *source_id,
                        len: *len,
                    }
                }
                BinaryPayloadRef::Borrowed(bytes) => {
                    BinaryPayloadRef::Inline(bytes.to_vec())
                }
                BinaryPayloadRef::Inline(bytes) => {
                    BinaryPayloadRef::Inline(bytes.clone())
                }
                BinaryPayloadRef::FileSpan {
                    file_offset,
                    len,
                    checksum,
                    checksum_action,
                } => BinaryPayloadRef::FileSpan {
                    file_offset: *file_offset,
                    len: *len,
                    checksum: checksum.clone(),
                    checksum_action: *checksum_action,
                },
            };
            Ok(Self(owned))
        })
    }
}

/// A general, struct-agnostic mixed-mode raw value representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DcRawValue {
    String(String),
    Binary {
        format: Option<FormatId>,
        with_sha256: bool,
        bytes: Vec<u8>,
    },
    FilePathSegments(Vec<Vec<u8>>),
    U16List(Vec<u16>),
    PartiallyEquivalent(Vec<DcRawValue>),
}

impl DcForgivingDefault for DcRawValue {
    fn dc_forgiving_default() -> Self {
        Self::Binary {
            format: None,
            with_sha256: false,
            bytes: Vec::new(),
        }
    }
}

impl DcMixedEncode for DcRawValue {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.encode_dc_mixed_to_with_context(
            mst,
            &SharedValueContext::default(),
        )
    }

    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &SharedValueContext,
    ) -> Result<()> {
        match self {
            Self::String(s) => s.encode_dc_mixed_to_with_context(mst, context),
            Self::Binary {
                format: Some(fmt),
                bytes,
                ..
            } => {
                let mut metadata = crate::DcString::new();
                metadata.push(DcChar::from_u128(
                    fmt.dc_id().context("Missing format Dc ID")?,
                ));
                mst.push_binary_with_metadata(bytes, &metadata)
            }
            Self::Binary {
                format: None,
                with_sha256: true,
                bytes,
            } => mst.push_binary_with_sha256(bytes),
            Self::Binary {
                format: None,
                with_sha256: false,
                bytes,
            } => {
                mst.push_binary(bytes)?;
                Ok(())
            }
            Self::FilePathSegments(segments) => {
                encode_filepath_segments_to(segments, mst)
            }
            Self::U16List(units) => {
                units.encode_dc_mixed_to_with_context(mst, context)
            }
            Self::PartiallyEquivalent(items) => {
                mst.push_char(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS)?;
                mst.push_char(DC_BEGIN_LIST)?;
                mst.push_char(DC_TYPE_ANY)?;
                let mut iter = items.iter().peekable();
                while let Some(item) = iter.next() {
                    item.encode_dc_mixed_to_with_context(mst, context)?;
                    if iter.peek().is_some() {
                        mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
                    }
                }
                mst.push_char(DC_END_LIST)?;
                Ok(())
            }
        }
    }
}

impl DcMixedDecode for DcRawValue {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.with_projection_depth(node_id, |ctx| {
            let mut curr_id = node_id;
            while let Ok(node) = ctx.node(curr_id)
                && let Some((head, children)) = node.head_and_children()
                && ctx.token_fills_role(head, DcRole::OptionalPresent)
            {
                curr_id = *children
                    .first()
                    .context("Empty optional construct (Dc 315)")?;
            }

            let node = ctx.node(curr_id)?;
            let candidate_children: Option<Vec<NodeId>> =
                if let Some((head, children)) = node.head_and_children()
                    && ctx.token_fills_role(
                        head,
                        DcRole::PartiallyEquivalentRepresentations,
                    )
                {
                    if let [first_id] = children {
                        let first_child = ctx.node(*first_id)?;
                        if let DcSyntaxKind::Container {
                            opener: child_opener,
                            children: inner,
                            ..
                        } = &first_child.kind
                            && ctx.token_fills_role(
                                *child_opener,
                                DcRole::BeginList,
                            )
                        {
                            Some(inner.clone())
                        } else {
                            Some(children.to_vec())
                        }
                    } else {
                        Some(children.to_vec())
                    }
                } else {
                    None
                };

            if let Some(child_ids) = candidate_children {
                let mut items = Vec::new();
                for cid in child_ids {
                    let cnode = ctx.node(cid)?;
                    match &cnode.kind {
                        DcSyntaxKind::Atom(ch)
                            if ctx.token_fills_role(*ch, DcRole::TypeAny)
                                || ctx.token_fills_role(
                                    *ch,
                                    DcRole::ListElementSeparator,
                                ) =>
                        {
                            continue;
                        }
                        DcSyntaxKind::Tagged { tag, .. }
                            if ctx.token_fills_role(*tag, DcRole::TypeAny)
                                || ctx.token_fills_role(
                                    *tag,
                                    DcRole::ListElementSeparator,
                                ) =>
                        {
                            continue;
                        }
                        _ => {}
                    }
                    items.push(Self::decode_dc_node(ctx, cid)?);
                }
                return Ok(Self::PartiallyEquivalent(items));
            }

            let unwrap_id = ctx.unwrap_transparent(curr_id)?;
            if let Some((fmt, _)) =
                ctx.unwrap_format_representation(unwrap_id)?
            {
                let path_fmt = format_dc_char(FormatId::FilePath)?;
                if ctx.tokens_equivalent(fmt, path_fmt) {
                    let segments = decode_filepath_segments(ctx, unwrap_id)?;
                    return Ok(Self::FilePathSegments(segments));
                }
            }

            let unwrap_node = ctx.node(unwrap_id)?;
            match &unwrap_node.kind {
                DcSyntaxKind::Binary {
                    checksum_format,
                    payload,
                    ..
                } => {
                    let bytes = ctx.materialize_binary(payload)?.into_owned();
                    let format = checksum_format
                        .map(|dc| {
                            let canon = ctx.canonical_token(dc);
                            FormatId::from_dc_id(canon.to_u128())
                                .context("Unsupported binary format identifier")
                        })
                        .transpose()?;
                    Ok(Self::Binary {
                        format,
                        with_sha256: false,
                        bytes,
                    })
                }
                DcSyntaxKind::Container { opener, .. }
                    if ctx.token_fills_role(*opener, DcRole::BeginList) =>
                {
                    let units = Vec::<u16>::decode_dc_node(ctx, unwrap_id)?;
                    Ok(Self::U16List(units))
                }
                DcSyntaxKind::Container { .. }
                    if ctx.arena.is_literal_with_resolver(
                        unwrap_id,
                        ctx.resolver(),
                    ) || ctx.arena.is_identifier_with_resolver(
                        unwrap_id,
                        ctx.resolver(),
                    ) =>
                {
                    let s = String::decode_dc_node(ctx, unwrap_id)?;
                    Ok(Self::String(s))
                }
                other => bail!(
                    "Unsupported syntax node kind for DcRawValue: {other:?}"
                ),
            }
        })
    }
}

/// Preserves an arbitrary self-delimited syntax subtree (`source_node`) in native
/// `DcMM` (`DcMixed3`) form so unknown future clauses and compact binary payloads
/// round-trip bit-for-bit without `DcTF` Base64 expansion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DcOpaqueNode {
    /// Canonical leading tag or container opener Dc of the preserved clause.
    pub head_dc: DcChar,
    /// Exact `DcMixed3` representation of the preserved clause (retaining compact
    /// `0x80`/`0x82`/`0x83` binary sections verbatim).
    pub raw: DcMstring,
}

impl DcForgivingDefault for DcOpaqueNode {
    fn dc_forgiving_default() -> Self {
        Self {
            head_dc: DC_OPTIONAL_ABSENT,
            raw: DcMstring::new(),
        }
    }
}

impl DcMixedEncode for DcOpaqueNode {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        for chunk in self.raw.chunks() {
            match chunk {
                DcMixed::Text(txt) => {
                    mst.push_dc_str(txt)?;
                }
                DcMixed::Binary { data, sha256 } => {
                    let mut reader = data;
                    mst.push_binary_from_reader(
                        &mut reader,
                        u64::try_from(data.len())?,
                        sha256,
                    )?;
                }
                DcMixed::BinaryWithMetadata { data, metadata } => {
                    mst.push_binary_with_metadata(data, metadata)?;
                }
            }
        }
        Ok(())
    }
}

fn write_arena_node_fallback_to(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
    mst: &mut crate::DcWriter<'_>,
) -> Result<()> {
    let resolver = ctx.resolver();
    let node = ctx.node(node_id)?.clone();
    match &node.kind {
        DcSyntaxKind::Atom(ch) => {
            if node.is_escaped_atom() {
                mst.push_char(crate::dc::DC_ESCAPE)?;
            }
            mst.push_char(*ch)?;
        }
        DcSyntaxKind::Binary {
            data_type,
            checksum_format,
            payload,
        } => {
            let bytes = ctx.materialize_binary(payload)?.into_owned();
            if let Some(dt) = data_type {
                mst.push_binary_with_metadata(&bytes, dt)?;
            } else if *checksum_format
                == Some(ctb_utilities::format_id::DC_SHA256.into())
            {
                let sha = ctb_formats_checksum::sha256(&bytes);
                let mut rdr = bytes.as_slice();
                mst.push_binary_from_reader(
                    &mut rdr,
                    u64::try_from(bytes.len())?,
                    Some(sha),
                )?;
            } else {
                let mut rdr = bytes.as_slice();
                mst.push_binary_from_reader(
                    &mut rdr,
                    u64::try_from(bytes.len())?,
                    None,
                )?;
            }
        }
        DcSyntaxKind::Tagged { tag, args } => {
            let is_infix =
                resolver.resolve_infix_rule(tag.to_u128()).is_some()
                    && args.len() == 2;
            if is_infix
                && let [lhs, rhs] = args.as_slice()
            {
                write_arena_node_fallback_to(ctx, *lhs, mst)?;
                mst.push_char(*tag)?;
                write_arena_node_fallback_to(ctx, *rhs, mst)?;
            } else {
                mst.push_char(*tag)?;
                for &arg in args {
                    write_arena_node_fallback_to(ctx, arg, mst)?;
                }
            }
        }
        DcSyntaxKind::Container {
            opener,
            closer,
            header,
            children,
            trailing,
            unclosed,
        } => {
            use ctb_formats_dcdata::DcCharExt;
            if opener.fills_role_with(DcRole::BeginLiteral, resolver)
                && let Some((hdr_atoms, decoded)) =
                    ctx.arena.decode_literal_with_resolver(node_id, resolver)
            {
                mst.push_char(*opener)?;
                if !hdr_atoms.is_empty() {
                    mst.push_char(DC_BEGIN_TYPE_DEF)?;
                    for &hch in &hdr_atoms {
                        mst.push_char(hch)?;
                    }
                    mst.push_char(DC_END_TYPE_DEF)?;
                }
                for chunk in decoded.chunks() {
                    match chunk {
                        DcMixed::Text(txt) => {
                            for ch in txt.chars() {
                                if ch.fills_role_with(DcRole::Escape, resolver)
                                    || ch.fills_role_with(
                                        DcRole::EndLiteral,
                                        resolver,
                                    )
                                    || ch.fills_role_with(
                                        DcRole::QuoteFollowingDcAsAtom,
                                        resolver,
                                    )
                                    || ch.fills_role_with(
                                        DcRole::StartEncapsulationBinary,
                                        resolver,
                                    )
                                {
                                    mst.push_char(crate::dc::DC_ESCAPE)?;
                                }
                                mst.push_char(ch)?;
                            }
                        }
                        DcMixed::Binary { data, sha256 } => {
                            let mut rdr = data;
                            mst.push_binary_from_reader(
                                &mut rdr,
                                u64::try_from(data.len())?,
                                sha256,
                            )?;
                        }
                        DcMixed::BinaryWithMetadata { data, metadata } => {
                            mst.push_binary_with_metadata(data, metadata)?;
                        }
                    }
                }
                if !*unclosed {
                    mst.push_char(*closer)?;
                }
            } else if opener.fills_role_with(DcRole::BeginIdentifier, resolver)
                && let Some(name) =
                    ctx.arena.decode_identifier_with_resolver(node_id, resolver)
            {
                mst.push_char(*opener)?;
                for chunk in name.chunks() {
                    if let Some(txt) = chunk.as_text() {
                        for ch in txt.chars() {
                            if ch.fills_role_with(DcRole::Escape, resolver)
                                || ch.fills_role_with(
                                    DcRole::EndIdentifier,
                                    resolver,
                                )
                                || ch.fills_role_with(
                                    DcRole::QuoteFollowingDcAsAtom,
                                    resolver,
                                )
                            {
                                mst.push_char(crate::dc::DC_ESCAPE)?;
                            }
                            mst.push_char(ch)?;
                        }
                    }
                }
                if !*unclosed {
                    mst.push_char(*closer)?;
                }
            } else {
                mst.push_char(*opener)?;
                for &hid in header {
                    write_arena_node_fallback_to(ctx, hid, mst)?;
                }
                for &cid in children {
                    write_arena_node_fallback_to(ctx, cid, mst)?;
                }
                if !*unclosed {
                    mst.push_char(*closer)?;
                }
                for &tid in trailing {
                    write_arena_node_fallback_to(ctx, tid, mst)?;
                }
            }
        }
        DcSyntaxKind::Malformed { raw_tokens, .. } => {
            for &ch in raw_tokens {
                mst.push_char(ch)?;
            }
        }
    }
    Ok(())
}

impl DcMixedDecode for DcOpaqueNode {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.with_projection_depth(node_id, |ctx| {
            let node = ctx.node(node_id)?;
            let raw_head = match &node.kind {
                DcSyntaxKind::Tagged { tag, .. } => *tag,
                DcSyntaxKind::Container { opener, .. } => *opener,
                DcSyntaxKind::Binary { .. } => DC_START_ENCAPSULATION_BINARY,
                DcSyntaxKind::Atom(ch) => *ch,
                DcSyntaxKind::Malformed { raw_tokens, .. } => {
                    // Reason for fallback: empty malformed nodes carry no leading character and use Dc 316 sentinel.
                    raw_tokens.first().copied().unwrap_or(DC_OPTIONAL_ABSENT)
                }
            };
            let head_dc = ctx.canonical_token(raw_head);
            if !node.span.is_empty()
                && let Some(src) = ctx.arena.source_mstr()
                && let Ok(range) = node.span.to_usize_range()
                && let Some(slice) = src.as_bytes().get(range)
                && let Ok(raw) = DcMstring::from_payload_bytes(slice)
            {
                return Ok(Self { head_dc, raw });
            }
            let mut raw = DcMstring::new();
            write_arena_node_fallback_to(ctx, node_id, &mut raw.writer())?;
            Ok(Self { head_dc, raw })
        })
    }
}

/// Optional `u64` natural ceiling encoded directly as `[number:Natural0]` (`Dc 6`..`Dc 7`)
/// when `Some(n)` or `Dc 316 "Optional value absent"` when `None` (omitting the `Dc 315`
/// `"Optional value present"` wrapper used by general `Option<T>`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct DcOptionalNatural0(pub Option<u64>);

impl From<Option<u64>> for DcOptionalNatural0 {
    fn from(value: Option<u64>) -> Self {
        Self(value)
    }
}

impl From<DcOptionalNatural0> for Option<u64> {
    fn from(value: DcOptionalNatural0) -> Self {
        value.0
    }
}

impl DcForgivingDefault for DcOptionalNatural0 {
    fn dc_forgiving_default() -> Self {
        Self(None)
    }
}

impl DcMixedEncode for DcOptionalNatural0 {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        match self.0 {
            Some(val) => val.encode_dc_mixed_to(mst),
            None => mst.push_char(DC_OPTIONAL_ABSENT),
        }
    }
}

impl DcMixedDecode for DcOptionalNatural0 {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, unwrap_id| {
            let node = ctx.node(unwrap_id)?;
            if let DcSyntaxKind::Atom(ch) = &node.kind
                && ctx.token_fills_role(*ch, DcRole::OptionalAbsent)
            {
                return Ok(Self(None));
            }
            let val = u64::decode_dc_node(ctx, unwrap_id)?;
            Ok(Self(Some(val)))
        })
    }
}

fn decode_integer_node(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
) -> Result<malachite::Integer> {
    ctx.decode_transparent(node_id, |ctx, node_id| {
        if let Some((_format, digits)) = ctx
            .arena
            .decode_number_with_resolver(node_id, ctx.resolver())
        {
            crate::dc_number::parse_dc_number_digits_with_resolver(
                &digits,
                ctx.resolver(),
            )
        } else {
            let node = ctx.node(node_id)?;
            bail!("Expected Number node for integer, found {:?}", node.kind)
        }
    })
}

fn decode_natural_node(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
) -> Result<malachite::Natural> {
    ctx.decode_transparent(node_id, |ctx, node_id| {
        let int_val = decode_integer_node(ctx, node_id)?;
        ensure!(
            int_val >= 0,
            "Expected non-negative integer for Natural, found negative"
        );
        Ok(int_val.unsigned_abs_ref().clone())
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
    use super::*;
    use self::context::tests::{SampleFileRecord, sample_source_record};
    use crate::DcMixed;
    use crate::{DcMixedFields, DcProjectionPolicy, DcSource};

    #[crate::ctb_test]
    fn test_whole_string_decode_preserves_source() -> Result<()> {
        let strict = crate::DcProjectionPolicy::strict();
        let mut source = 42_u64.to_dc_mixed()?;
        let original = source.clone();
        assert_eq!(source.decode::<u64>(&strict)?, 42);
        assert_eq!(source, original);
        source.push_str("unknown suffix");
        let original = source.clone();
        source.decode::<u64>(&strict).unwrap_err();
        assert_eq!(source, original);
        source.push_binary(b"suffix");
        source.decode::<u64>(&strict).unwrap_err();
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, Default, DcMixed)]
    #[dc(begin = 317, end = 318)]
    struct SampleBinaryStruct {
        #[dc(392, binary)]
        digest: [u8; 32],
        #[dc(385, binary)]
        payload: Vec<u8>,
        #[dc(539, binary)]
        opt_digest: Option<[u8; 32]>,
        #[dc(338, binary)]
        wrapped: BinaryPayload,
    }

    #[derive(Debug, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SampleFinderCodes {
        #[dc(403, binary)]
        file_type: Vec<u8>,
        #[dc(404, binary)]
        creator: Vec<u8>,
    }

    #[crate::ctb_test]
    fn test_finder_binary_codes_require_four_payload_bytes() -> Result<()> {
        for length in [0, 3, 4, 5, 8] {
            let codes = SampleFinderCodes {
                file_type: vec![0xff; length],
                creator: vec![0; length],
            };
            let validation = crate::assert_dc_document_roundtrip(&codes);
            ensure!(
                validation.is_ok() == (length == 4),
                "Unexpected Finder code validation for byte length {length}: {validation:?}"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_binary_annotated_struct_roundtrip() -> Result<()> {
        let s = SampleBinaryStruct {
            digest: [7u8; 32],
            payload: vec![1, 2, 3, 4, 5],
            opt_digest: Some([9u8; 32]),
            wrapped: BinaryPayload::new(vec![0xAA, 0xBB]),
        };
        assert_dc_roundtrip(&s)?;

        let s_none = SampleBinaryStruct {
            digest: [0u8; 32],
            payload: Vec::new(),
            opt_digest: None,
            wrapped: BinaryPayload::default(),
        };
        assert_dc_roundtrip(&s_none)?;
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    enum SampleBinaryEnum {
        #[dc(412, binary)]
        Hash([u8; 32]),
        #[dc(413, binary)]
        Blob(Vec<u8>),
    }

    #[crate::ctb_test]
    fn test_binary_annotated_enum_roundtrip() -> Result<()> {
        let e1 = SampleBinaryEnum::Hash([0x55; 32]);
        assert_dc_roundtrip(&e1)?;

        let e2 = SampleBinaryEnum::Blob(vec![10, 20, 30]);
        assert_dc_roundtrip(&e2)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_binary_fields_do_not_require_a_typed_decoder() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        #[derive(Debug, PartialEq)]
        struct RawBytes(Vec<u8>);

        impl crate::DcForgivingDefault for RawBytes {
            fn dc_forgiving_default() -> Self {
                Self(Vec::new())
            }
        }

        impl AsRef<[u8]> for RawBytes {
            fn as_ref(&self) -> &[u8] {
                &self.0
            }
        }

        impl TryFrom<&[u8]> for RawBytes {
            type Error = anyhow::Error;

            fn try_from(bytes: &[u8]) -> Result<Self> {
                Ok(Self(bytes.to_vec()))
            }
        }

        #[derive(Debug, PartialEq, DcMixed)]
        #[dc(begin = 317, end = 318)]
        struct BinaryFields {
            #[dc(385, binary)]
            payload: RawBytes,
            #[dc(539, binary)]
            flags: Option<RawBytes>,
        }

        let value = BinaryFields {
            payload: RawBytes(vec![0, 128, 255]),
            flags: Some(RawBytes(u64::MAX.to_le_bytes().to_vec())),
        };
        assert_dc_roundtrip(&value)?;

        let mut invalid_list = DcMstring::new();
        invalid_list.push_char(DcChar::from_short(317));
        invalid_list.push_char(DcChar::from_short(385));
        value.payload.0.encode_dc_mixed(&mut invalid_list)?;
        invalid_list.push_char(DcChar::from_short(318));
        ensure!(
            invalid_list.decode::<BinaryFields>(&strict).is_err(),
            "Byte lists must not be accepted for binary fields under strict policy"
        );
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    struct ChecksumRecord {
        #[dc(short = 368, checksum)]
        sha256: [u8; 32],
    }

    #[crate::ctb_test]
    fn test_checksum_field_and_payload_roundtrip() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let digest = [7u8; 32];
        let record = ChecksumRecord { sha256: digest };
        let mst = record.to_dc_mixed()?;
        let decoded_mst = mst.decode::<ChecksumRecord>(&strict)?;
        assert_eq!(decoded_mst, record);

        let dc_str = record.to_dc_string()?;
        let decoded_str = dc_str.decode::<ChecksumRecord>(&strict)?;
        assert_eq!(decoded_str, record);

        // Test push_checksum and arena node inspection directly
        let mut manual_mst = DcMstring::new();
        manual_mst
            .push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;
        let mut arena = DcSyntaxArena::new();
        let root = DcDocumentNavigator::parse_arena(
            manual_mst.as_bytes(),
            &mut arena,
            &strict,
        )?;
        let node = arena.node(root).context("Root node missing")?;
        match &node.kind {
            DcSyntaxKind::Binary {
                checksum_format,
                payload,
                ..
            } => {
                assert_eq!(
                    *checksum_format,
                    Some(ctb_utilities::format_id::DC_SHA256)
                );
                assert_eq!(payload.materialize_bytes()?.as_ref(), &digest);
            }
            other => bail!("Expected Binary checksum node, got {other:?}"),
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_forgiving_struct_projection_policy() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let forgiving = DcProjectionPolicy::forgiving();

        // 1. Unknown field tag (Dc 600 + binary payload) inside SampleFileRecord
        let mut with_unknown = DcMstring::new();
        let original = sample_source_record(42);
        with_unknown.push_char(DcChar::from_short(317));
        original.encode_dc_field("inode", &mut with_unknown)?;
        with_unknown.push_char(DcChar::from_short(600));
        with_unknown.push_binary_with_sha256(b"future field")?;
        original.encode_dc_field("path", &mut with_unknown)?;
        original.encode_dc_field("is_directory", &mut with_unknown)?;
        original.encode_dc_field("optional_size", &mut with_unknown)?;
        with_unknown.push_char(DcChar::from_short(318));

        with_unknown
            .decode::<SampleFileRecord>(&strict)
            .unwrap_err();
        assert_eq!(
            with_unknown.decode::<SampleFileRecord>(&forgiving)?,
            original
        );

        // 2. Malformed field value for `inode` (string instead of number) + missing `is_directory`
        let mut malformed = DcMstring::new();
        malformed.push_char(DcChar::from_short(317));
        malformed.push_char(DcChar::from_short(327));
        "not_a_number".encode_dc_mixed(&mut malformed)?;
        original.encode_dc_field("path", &mut malformed)?;
        malformed.push_char(DcChar::from_short(318));

        malformed.decode::<SampleFileRecord>(&strict).unwrap_err();
        let recovered = malformed.decode::<SampleFileRecord>(&forgiving)?;
        assert_eq!(recovered.inode, 0);
        assert_eq!(recovered.path, std::path::Path::new("path"));
        assert!(!recovered.is_directory);
        assert_eq!(recovered.optional_size, None);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_seekable_file_large_binary_payload_decode() -> Result<()> {
        use std::io::Write as _;
        let strict = DcProjectionPolicy::strict();
        let large_bytes: Vec<u8> = (0..(crate::INLINE_BINARY_THRESHOLD + 1024))
            .map(|i| u8::try_from(i % 251).unwrap())
            .collect();
        let original = (
            "streamed_large_blob".to_owned(),
            BinaryPayload::new(large_bytes),
        );
        let mst = original.to_dc_mixed()?;
        let mut file = tempfile::tempfile()?;
        file.write_all(mst.as_bytes())?;
        let mut nav = DcDocumentNavigator::from_dcmm_file(file, 0)?;
        let mut arena = DcSyntaxArena::new();
        let stub = nav
            .next_sibling_stub(&strict)?
            .context("Expected root frame stub")?;
        let decoded: (String, BinaryPayload) =
            nav.decode_frame_with_arena(&stub, &mut arena, None, &strict)?;
        assert_eq!(decoded, original);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dcmstring_literal_preserves_native_dcmm_binary_sections() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let mut payload_bytes = vec![0x00, 0xFF, 0x80, 0x7F];
        // Embed the exact DcTF bytes of Dc 261 ("End literal value": f4 90 84 85)
        // inside the raw binary payload to ensure the literal scanner skips the
        // binary frame by its 16-byte length header rather than terminating early.
        payload_bytes.extend_from_slice(&[0xF4, 0x90, 0x84, 0x85]);
        payload_bytes.extend((0_u8..=255).collect::<Vec<u8>>());

        let mut inner = DcMstring::new();
        inner.push_char(DcChar::from_u128(0x41));
        inner.push_char(crate::dc::DC_ESCAPE);
        inner.push_char(DC_START_ENCAPSULATION_BINARY);
        inner.push_char(DcChar::from_short(6));
        {
            let mut rdr = payload_bytes.as_slice();
            inner.writer().push_binary_from_reader(
                &mut rdr,
                u64::try_from(payload_bytes.len())?,
                None,
            )?;
        }
        inner.push_char(DC_END_LITERAL);
        inner.push_char(DcChar::from_u128(0x5A));

        let encoded = inner.to_dc_mixed()?;
        // Verify compact 1.0x DcMM binary framing (well below 5.33x Base64 expansion).
        assert!(
            encoded.as_bytes().len() < payload_bytes.len() + 128,
            "Expected compact 1.0x DcMM binary section inside [string], got {} bytes",
            encoded.as_bytes().len()
        );
        let roundtripped: DcMstring = encoded.decode(&strict)?;
        assert_eq!(roundtripped, inner);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_optional_natural0_omits_optional_present_wrapper() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let present = DcOptionalNatural0(Some(64));
        let present_mst = present.to_dc_mixed()?;
        let present_str = present_mst.to_dc_string()?;
        let present_chars: Vec<DcChar> = present_str.chars().collect();
        assert_eq!(present_chars.first().copied(), Some(DcChar::from_short(6)));
        assert!(!present_chars.contains(&DC_OPTIONAL_PRESENT));
        assert_eq!(present_mst.decode::<DcOptionalNatural0>(&strict)?, present);

        let absent = DcOptionalNatural0(None);
        let absent_mst = absent.to_dc_mixed()?;
        assert_eq!(
            absent_mst.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DC_OPTIONAL_ABSENT]
        );
        assert_eq!(absent_mst.decode::<DcOptionalNatural0>(&strict)?, absent);
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 340, end = 341)]
    struct OpenEnvSample {
        #[dc(327, omit_default)]
        version: Option<u64>,
        #[dc(extra)]
        extra: Vec<DcOpaqueNode>,
    }

    #[crate::ctb_test]
    fn test_dc_extra_roundtrips_unknown_clauses_and_binary_strictly() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let mut raw_doc = DcMstring::new();
        raw_doc.push_char(DcChar::from_short(340));
        raw_doc.push_char(DcChar::from_short(327));
        4_u64.encode_dc_mixed(&mut raw_doc)?;
        // Unknown prefix-tagged number clause (Dc 546 Sequence identifier = 9)
        raw_doc.push_char(DcChar::from_short(546));
        9_u64.encode_dc_mixed(&mut raw_doc)?;
        // Unknown nested container clause (Dc 321..322 file metadata with compact binary)
        raw_doc.push_char(DcChar::from_short(321));
        {
            let mut rdr = b"raw-opaque-ext".as_slice();
            raw_doc.writer().push_binary_from_reader(&mut rdr, 14, None)?;
        }
        raw_doc.push_char(DcChar::from_short(322));
        raw_doc.push_char(DcChar::from_short(341));

        let decoded: OpenEnvSample = raw_doc.decode(&strict)?;
        assert_eq!(decoded.version, Some(4));
        assert_eq!(decoded.extra.len(), 2);
        assert_eq!(decoded.extra[0].head_dc, DcChar::from_short(546));
        assert_eq!(decoded.extra[1].head_dc, DcChar::from_short(321));

        let reencoded = decoded.to_dc_mixed()?;
        assert_eq!(reencoded.as_bytes(), raw_doc.as_bytes());
        Ok(())
    }
}
