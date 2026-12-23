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

//! Codec implementations for IP addresses, `FormatId`, `BTreeMap`, smart pointers, filepaths, and flags.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl DcMixedEncode for Ipv4Addr {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_char(DC_BEGIN_FORMAT_REPRESENTATION)?;
        mst.push_char(format_dc_char(FormatId::IpV4)?)?;
        let octets = u32::from_be_bytes(self.octets());
        octets.encode_dc_mixed_to(mst)?;
        mst.push_char(DC_END_FORMAT_REPRESENTATION)?;
        Ok(())
    }
}

impl DcMixedDecode for Ipv4Addr {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let ipv4_fmt = format_dc_char(FormatId::IpV4)?;
        ctx.decode_transparent(node_id, |ctx, node_id| {
            if let Some((fmt, payload_id)) = ctx.unwrap_format_representation(node_id)? {
                if ctx.tokens_equivalent(fmt, ipv4_fmt) {
                    let val = u32::decode_dc_node(ctx, payload_id)?;
                    return Ok(Ipv4Addr::from(val));
                }
            }
            let node = ctx.node(node_id)?;
            bail!("Expected format representation (Dc 511 + f490) for IPv4 address, found {:?}", node.kind)
        })
    }
}

impl DcMixedEncode for Ipv6Addr {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_char(DC_BEGIN_FORMAT_REPRESENTATION)?;
        mst.push_char(format_dc_char(FormatId::IpV6)?)?;
        let octets = u128::from_be_bytes(self.octets());
        octets.encode_dc_mixed_to(mst)?;
        mst.push_char(DC_END_FORMAT_REPRESENTATION)?;
        Ok(())
    }
}

impl DcMixedDecode for Ipv6Addr {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let ipv6_fmt = format_dc_char(FormatId::IpV6)?;
        ctx.decode_transparent(node_id, |ctx, node_id| {
            if let Some((fmt, payload_id)) = ctx.unwrap_format_representation(node_id)? {
                if ctx.tokens_equivalent(fmt, ipv6_fmt) {
                    let val = u128::decode_dc_node(ctx, payload_id)?;
                    return Ok(Ipv6Addr::from(val));
                }
            }
            let node = ctx.node(node_id)?;
            bail!("Expected format representation (Dc 511 + f491) for IPv6 address, found {:?}", node.kind)
        })
    }
}

impl DcMixedEncode for std::net::IpAddr {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        match self {
            Self::V4(v4) => v4.encode_dc_mixed_to(mst),
            Self::V6(v6) => v6.encode_dc_mixed_to(mst),
        }
    }
}

impl DcMixedDecode for std::net::IpAddr {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let ipv4_fmt = format_dc_char(FormatId::IpV4)?;
        let ipv6_fmt = format_dc_char(FormatId::IpV6)?;
        ctx.decode_transparent(node_id, |ctx, node_id| {
            if let Some((fmt, payload_id)) = ctx.unwrap_format_representation(node_id)? {
                if ctx.tokens_equivalent(fmt, ipv4_fmt) {
                    let val = u32::decode_dc_node(ctx, payload_id)?;
                    return Ok(Self::V4(Ipv4Addr::from(val)));
                } else if ctx.tokens_equivalent(fmt, ipv6_fmt) {
                    let val = u128::decode_dc_node(ctx, payload_id)?;
                    return Ok(Self::V6(Ipv6Addr::from(val)));
                }
            }
            let node = ctx.node(node_id)?;
            bail!("Expected format representation (Dc 511 + f490/f491) for IP address, found {:?}", node.kind)
        })
    }
}

impl DcMixedEncode for ctb_formats_utilities::FormatId {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let dc_id = self.dc_id().context("FormatId missing dc_id")?;
        mst.push_char(DcChar::from_u128(dc_id))?;
        Ok(())
    }
}

impl DcMixedDecode for ctb_formats_utilities::FormatId {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let node = ctx.node(node_id)?;
            match &node.kind {
                DcSyntaxKind::Atom(ch) => {
                    let canon = ctx.canonical_token(*ch);
                    if let Some(fid) = Self::from_dc_id(canon.0) {
                        Ok(fid)
                    } else {
                        bail!("Unknown format DC character {ch:?}")
                    }
                }
                other => bail!("Expected Atom for FormatId, found {other:?}"),
            }
        })
    }
}

impl<K, V> DcMixedEncode for BTreeMap<K, V>
where
    K: DcMixedEncode,
    V: DcMixedEncode,
{
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.encode_dc_mixed_to_with_context(
            mst,
            &crate::SharedValueContext::default(),
        )
    }
    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        let encoding = crate::DcKvMapEncoding::Pairs;
        encoding.encode_header_to(mst)?;
        let mut first = true;
        for (k, v) in self {
            encoding.encode_entry_begin_to(mst, first)?;
            first = false;
            k.encode_dc_mixed_to_with_context(mst, context)?;
            mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
            v.encode_dc_mixed_to_with_context(mst, context)?;
            encoding.encode_entry_end_to(mst)?;
        }
        encoding.encode_end_to(mst)?;
        Ok(())
    }
}

impl<K, V> DcMixedDecode for BTreeMap<K, V>
where
    K: DcMixedDecode + Ord,
    V: DcMixedDecode,
{
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.with_projection_depth(node_id, |ctx| {
            ctx.decode_transparent(node_id, |ctx, node_id| {
                let (_opener, pairs) =
                    ctx.arena.extract_kv_map_node_pairs_with_resolver(
                        node_id,
                        ctx.resolver(),
                    )?;

                let mut map = BTreeMap::new();
                for (k_node_id, v_node_id) in pairs {
                    let key = K::decode_dc_node(ctx, k_node_id)?;
                    let value = V::decode_dc_node(ctx, v_node_id)?;
                    ensure!(
                        map.insert(key, value).is_none(),
                        "Duplicate Dc map key"
                    );
                }
                Ok(map)
            })
        })
    }
}

impl<T: DcMixedEncode + ?Sized> DcMixedEncode for Box<T> {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        (**self).encode_dc_mixed_to(mst)
    }
    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        (**self).encode_dc_mixed_to_with_context(mst, context)
    }
}

impl<T: DcMixedDecode> DcMixedDecode for Box<T> {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let val = T::decode_dc_node(ctx, node_id)?;
        Ok(Box::new(val))
    }
}

impl<T: DcMixedEncode + ?Sized> DcMixedEncode for Arc<T> {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        (**self).encode_dc_mixed_to(mst)
    }
    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        (**self).encode_dc_mixed_to_with_context(mst, context)
    }
}

impl<T: DcMixedDecode> DcMixedDecode for Arc<T> {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let val = T::decode_dc_node(ctx, node_id)?;
        Ok(Arc::new(val))
    }
}

impl DcMixedEncode for PathBuf {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let segments: Vec<Vec<u8>> = self
            .as_os_str()
            .as_encoded_bytes()
            .split(|byte| *byte == b'/' || (cfg!(windows) && *byte == b'\\'))
            .map(<[u8]>::to_vec)
            .collect();
        encode_filepath_segments_to(&segments, mst)
    }
}

/// Encodes raw filename segments as a typed filepath, retaining empty segments
/// for leading, repeated, and trailing delimiters.
///
/// # Errors
/// Returns an error if the segment list is empty, a segment contains `/`, or
/// serialization fails. An empty path is represented by one empty segment.
pub fn encode_filepath_segments(
    segments: &[Vec<u8>],
    mst: &mut DcMstring,
) -> Result<()> {
    encode_filepath_segments_to(segments, &mut mst.writer())
}

pub fn encode_filepath_segments_to(
    segments: &[Vec<u8>],
    mst: &mut crate::DcWriter<'_>,
) -> Result<()> {
    ensure!(
        !segments.is_empty(),
        "Filepath requires at least one segment"
    );
    ensure!(
        segments.iter().all(|segment| !segment.contains(&b'/')),
        "Filename segment contains a path delimiter"
    );
    let path_format = DcChar::from_u128(
        FormatId::FilePath
            .dc_id()
            .context("Missing FilePath format identifier")?,
    );
    let filename_format = DcChar::from_u128(
        FormatId::FileName
            .dc_id()
            .context("Missing FileName format identifier")?,
    );
    mst.push_char(DC_BEGIN_FORMAT_REPRESENTATION)?;
    mst.push_char(path_format)?;
    mst.push_char(DC_BEGIN_LIST)?;
    mst.push_char(DC_TYPE_INTERSECTION)?;
    mst.push_char(filename_format)?;
    mst.push_char(DC_FILE_PATH_DELIMITER)?;
    let mut segments = segments.iter().peekable();
    while let Some(segment) = segments.next() {
        if !segment.is_empty() {
            mst.push_char(DC_BEGIN_FORMAT_REPRESENTATION)?;
            mst.push_char(filename_format)?;
            if let Ok(text) = std::str::from_utf8(segment) {
                mst.push_char(DC_EQUIVALENT_REPRESENTATIONS)?;
                mst.push_char(DC_BEGIN_LIST)?;
                mst.push_char(DC_TYPE_ANY)?;
                text.encode_dc_mixed_to(mst)?;
                mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
                mst.push_binary_with_sha256(segment)?;
                mst.push_char(DC_END_LIST)?;
            } else {
                mst.push_binary_with_sha256(segment)?;
            }
            mst.push_char(DC_END_FORMAT_REPRESENTATION)?;
        }
        if segments.peek().is_some() {
            mst.push_char(DC_FILE_PATH_DELIMITER)?;
        }
    }
    mst.push_char(DC_END_LIST)?;
    mst.push_char(DC_END_FORMAT_REPRESENTATION)?;
    Ok(())
}

impl DcMixedEncode for std::path::Path {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.to_path_buf().encode_dc_mixed_to(mst)
    }
}

/// Encodes a value within the declared format representation boundaries.
pub fn encode_format_representation<T: DcMixedEncode + ?Sized>(
    value: &T,
    format: DcChar,
    mst: &mut DcMstring,
    context: &crate::SharedValueContext,
) -> Result<()> {
    encode_format_representation_to(value, format, &mut mst.writer(), context)
}

pub fn encode_format_representation_to<T: DcMixedEncode + ?Sized>(
    value: &T,
    format: DcChar,
    mst: &mut crate::DcWriter<'_>,
    context: &crate::SharedValueContext,
) -> Result<()> {
    mst.push_char(DC_BEGIN_FORMAT_REPRESENTATION)?;
    mst.push_char(format)?;
    value.encode_format_elements_to_with_context(format, mst, context)?;
    mst.push_char(DC_END_FORMAT_REPRESENTATION)?;
    Ok(())
}

/// Decodes a value within the declared format representation boundaries.
pub fn decode_format_representation<T: DcMixedDecode>(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
    format: DcChar,
) -> Result<T> {
    ctx.decode_transparent(node_id, |ctx, node_id| {
        if let Some((fmt, payload_id)) = ctx.unwrap_format_representation(node_id)? {
            if ctx.tokens_equivalent(fmt, format) {
                return T::decode_dc_node(ctx, payload_id);
            }
            bail!("Format representation mismatch: expected {format:?}, found {fmt:?}");
        }
        let node = ctx.node(node_id)?;
        if let DcSyntaxKind::Container { opener, closer: _, header: _, children, trailing: _, unclosed: _ } = &node.kind {
            if ctx.token_fills_role(*opener, DcRole::BeginFormatRepresentation)
                && let Some(&first_child) = children.first()
            {
                let fmt_node = ctx.node(first_child)?;
                let fmt_matches = match &fmt_node.kind {
                    DcSyntaxKind::Atom(ch) => ctx.tokens_equivalent(*ch, format),
                    _ => false,
                };
                if fmt_matches {
                    return T::decode_dc_node(ctx, node_id);
                }
            }
        }
        // Direct or inline representation when not wrapped in a Dc 511 container:
        if let Ok(val) = T::decode_dc_node(ctx, node_id) {
            return Ok(val);
        }
        bail!("Expected format representation container (Dc 511 + {format:?}) or valid inline representation, found {:?}", node.kind)
    })
}

/// Extracts flag items `(tag, item_id)` from a flags container node.
/// Handles:
/// - Empty container: returns `Ok(vec![])`
/// - List container (`310 275 ... 311`): extracts elements, ignoring separator tokens
/// - Bare atoms / tagged items in container
pub fn extract_flag_nodes(
    ctx: &DcProjectionContext<'_, '_>,
    node_id: NodeId,
) -> Result<Vec<(u128, NodeId)>> {
    let unwrap_id = ctx.unwrap_transparent(node_id)?;
    let unwrap_node = ctx.node(unwrap_id)?;
    let children = match &unwrap_node.kind {
        DcSyntaxKind::Container { children, .. } => children.as_slice(),
        _ => return Ok(vec![]),
    };
    if children.is_empty() {
        return Ok(vec![]);
    }
    // If the container has a single list container child (Dc 310)
    let candidate_children = if let [first_id] = children {
        let first_node = ctx.node(*first_id)?;
        if let DcSyntaxKind::Container {
            opener,
            children: lc,
            ..
        } = &first_node.kind
        {
            if ctx.token_fills_role(*opener, DcRole::BeginList) {
                lc.as_slice()
            } else {
                children
            }
        } else {
            children
        }
    } else {
        children
    };

    let mut result = Vec::new();
    let mut iter = candidate_children.iter().copied().peekable();
    // If there is a leading Dc 275 (element separator / wildcard), consume it:
    if let Some(&first_id) = iter.peek() {
        let first_node = ctx.node(first_id)?;
        if let DcSyntaxKind::Atom(ch) = first_node.kind {
            if ctx.token_fills_role(ch, DcRole::TypeAny) {
                iter.next();
            }
        }
    }

    for item_id in iter {
        let item_node = ctx.node(item_id)?;
        match &item_node.kind {
            DcSyntaxKind::Atom(ch) => {
                if ctx.token_fills_role(*ch, DcRole::ListElementSeparator)
                    || ctx.token_fills_role(*ch, DcRole::TypeAny)
                {
                    continue;
                }
                result.push((ctx.canonical_token(*ch).to_u128(), item_id));
            }
            DcSyntaxKind::Tagged { tag, .. } => {
                if ctx.token_fills_role(*tag, DcRole::ListElementSeparator)
                    || ctx.token_fills_role(*tag, DcRole::TypeAny)
                {
                    continue;
                }
                result.push((ctx.canonical_token(*tag).to_u128(), item_id));
            }
            DcSyntaxKind::Container { opener, .. } => {
                if ctx.token_fills_role(*opener, DcRole::BeginList) {
                    let inner = extract_flag_nodes(ctx, item_id)?;
                    result.extend(inner);
                } else {
                    result.push((
                        ctx.canonical_token(*opener).to_u128(),
                        item_id,
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(result)
}

/// Resolves native Unix bytes or canonical Windows WTF-8 without replacement.
///
/// # Errors
/// Returns an error if the bytes cannot be represented on the current OS.
pub fn path_from_native_bytes(bytes: &[u8]) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Ok(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let wide = ctb_formats_wtf8::decode_wtf8_to_ucs2(bytes).context(
            "Path bytes cannot be represented losslessly on Windows",
        )?;
        let name = std::ffi::OsString::from_wide(&wide);
        ensure!(
            name.as_encoded_bytes() == bytes,
            "Path bytes are not canonical Windows WTF-8"
        );
        Ok(PathBuf::from(name))
    }
    #[cfg(not(any(unix, windows)))]
    {
        Ok(PathBuf::from(std::str::from_utf8(bytes).context(
            "Path bytes cannot be represented losslessly on this platform",
        )?))
    }
}

fn decode_filename_bytes(
    ctx: &mut DcProjectionContext<'_, '_>,
    mut node_id: NodeId,
) -> Result<Vec<u8>> {
    while let Ok(node) = ctx.node(node_id) {
        match &node.kind {
            DcSyntaxKind::Container {
                opener, children, ..
            } if ctx.token_fills_role(*opener, DcRole::OptionalPresent) => {
                node_id = *children
                    .first()
                    .context("Empty optional container (Dc 315)")?;
            }
            DcSyntaxKind::Tagged { tag, args }
                if ctx.token_fills_role(*tag, DcRole::OptionalPresent) =>
            {
                node_id = *args
                    .first()
                    .context("Empty optional tagged construct (Dc 315)")?;
            }
            _ => break,
        }
    }

    let node = ctx.node(node_id)?;
    match &node.kind {
        DcSyntaxKind::Container {
            opener, children, ..
        } if ctx
            .token_fills_role(*opener, DcRole::EquivalentRepresentations)
            || ctx.token_fills_role(
                *opener,
                DcRole::PartiallyEquivalentRepresentations,
            )
            || ctx.token_fills_role(*opener, DcRole::BeginList) =>
        {
            if let [single] = children.as_slice() {
                if let DcSyntaxKind::Container {
                    opener: inner_opener,
                    children: inner_children,
                    ..
                } = &ctx.node(*single)?.kind
                {
                    if ctx.token_fills_role(*inner_opener, DcRole::BeginList) {
                        return decode_equivalent_filename_candidates(
                            ctx,
                            inner_children,
                        );
                    }
                }
            }
            return decode_equivalent_filename_candidates(ctx, children);
        }
        DcSyntaxKind::Tagged { tag, args }
            if ctx
                .token_fills_role(*tag, DcRole::EquivalentRepresentations)
                || ctx.token_fills_role(
                    *tag,
                    DcRole::PartiallyEquivalentRepresentations,
                ) =>
        {
            let first = *args
                .first()
                .context("Empty equivalent representation tagged construct")?;
            let arg_node = ctx.node(first)?;
            if arg_node.is_structural_container_with(ctx.resolver())
                && let DcSyntaxKind::Container { children, .. } = &arg_node.kind
            {
                return decode_equivalent_filename_candidates(ctx, children);
            }
            return decode_equivalent_filename_candidates(ctx, args);
        }
        _ => {}
    }

    let node_id = ctx.unwrap_transparent(node_id)?;
    let node = ctx.node(node_id)?;
    match &node.kind {
        DcSyntaxKind::Binary { payload, .. } => {
            let payload = payload.clone();
            Ok(ctx.materialize_binary(&payload)?.into_owned())
        }
        DcSyntaxKind::Container { .. }
            if ctx.arena.is_literal_with_resolver(node_id, ctx.resolver()) =>
        {
            Ok(String::decode_dc_node(ctx, node_id)?.into_bytes())
        }
        other => bail!(
            "Expected binary, string literal, or equivalent container for filename, found {other:?}"
        ),
    }
}

fn decode_equivalent_filename_candidates(
    ctx: &mut DcProjectionContext<'_, '_>,
    candidates: &[NodeId],
) -> Result<Vec<u8>> {
    let mut text: Option<String> = None;
    let mut bytes: Option<Vec<u8>> = None;
    for &child_id in candidates {
        let child = ctx.node(child_id)?;
        if let DcSyntaxKind::Atom(ch) = child.kind {
            if ctx.token_fills_role(ch, DcRole::TypeAny)
                || ctx.token_fills_role(ch, DcRole::ListElementSeparator)
            {
                continue;
            }
        }
        if let DcSyntaxKind::Binary { payload, .. } = &child.kind {
            let payload = payload.clone();
            bytes = Some(ctx.materialize_binary(&payload)?.into_owned());
        } else if let Ok(s) = String::decode_dc_node(ctx, child_id) {
            text = Some(s);
        }
    }
    if let (Some(t), Some(b)) = (&text, &bytes) {
        ensure!(
            t.as_bytes() == b.as_slice(),
            "Conflicting filename representations"
        );
        let Some(b) = bytes else { unreachable!() };
        Ok(b)
    } else if let Some(b) = bytes {
        Ok(b)
    } else if let Some(t) = text {
        Ok(t.into_bytes())
    } else {
        bail!("Empty equivalent representation container for filename")
    }
}

/// Decodes a typed filepath without interpreting its bytes on the host OS.
///
/// # Errors
/// Returns an error on malformed framing, conflicting filename representations,
/// or filenames containing `/`.
pub fn decode_filepath_segments(
    ctx: &mut DcProjectionContext<'_, '_>,
    node_id: NodeId,
) -> Result<Vec<Vec<u8>>> {
    let path_format = DcChar::from_u128(
        FormatId::FilePath
            .dc_id()
            .context("Missing FilePath format identifier")?,
    );
    let filename_format = DcChar::from_u128(
        FormatId::FileName
            .dc_id()
            .context("Missing FileName format identifier")?,
    );
    ctx.decode_transparent(node_id, |ctx, node_id| {
        let (fmt, inner_id) = ctx.unwrap_format_representation(node_id)?
            .context("Expected format representation container for FilePath")?;
        ensure!(ctx.tokens_equivalent(fmt, path_format), "Expected FilePath format identifier in Dc 511");

        let inner_node = ctx.node(inner_id)?;
        let children = match &inner_node.kind {
            DcSyntaxKind::Container { opener, children, .. } if ctx.token_fills_role(*opener, DcRole::BeginList) => children,
            other => bail!("Expected List container inside FilePath format representation, found {other:?}"),
        };

        let mut iter = children.iter().copied().peekable();
        if let Some(&first_id) = iter.peek() {
            let first_node = ctx.node(first_id)?;
            match &first_node.kind {
                DcSyntaxKind::Tagged { tag, .. }
                    if ctx.token_fills_role(*tag, DcRole::TypeUnion)
                        || ctx.token_fills_role(*tag, DcRole::TypeIntersection) =>
                {
                    let _ = iter.next();
                }
                DcSyntaxKind::Atom(ch)
                    if ctx.token_fills_role(*ch, DcRole::TypeUnion)
                        || ctx.token_fills_role(*ch, DcRole::TypeIntersection) =>
                {
                    let _ = iter.next();
                    if let Some(&next_id) = iter.peek() {
                        if let DcSyntaxKind::Atom(ch2) = ctx.node(next_id)?.kind {
                            if ctx.tokens_equivalent(ch2, filename_format) {
                                let _ = iter.next();
                                if let Some(&third_id) = iter.peek() {
                                    if let DcSyntaxKind::Atom(ch3) = ctx.node(third_id)?.kind {
                                        if ctx.token_fills_role(ch3, DcRole::FilePathDelimiter) {
                                            let _ = iter.next();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        let mut segments = vec![Vec::new()];
        let mut previous_was_filename = false;

        for child_id in iter {
            let child_node = ctx.node(child_id)?;
            if let DcSyntaxKind::Atom(ch) = child_node.kind {
                if ctx.token_fills_role(ch, DcRole::FilePathDelimiter) {
                    segments.push(Vec::new());
                    previous_was_filename = false;
                    continue;
                }
            }
            ensure!(!previous_was_filename, "Missing delimiter between filename segments");
            let (child_fmt, payload_id) = match ctx.unwrap_format_representation(child_id)? {
                Some(p) => p,
                None => bail!("Expected format representation for filename segment, found {:?}", ctx.node(child_id)?.kind),
            };
            ensure!(ctx.tokens_equivalent(child_fmt, filename_format), "Unexpected format for filename segment: {child_fmt:?}");
            let segment = decode_filename_bytes(ctx, payload_id)?;
            ensure!(!segment.is_empty(), "Empty filename segment");
            ensure!(!segment.contains(&b'/'), "Filename segment contains a path delimiter");
            *segments.last_mut().context("Missing filepath segment")? = segment;
            previous_was_filename = true;
        }

        Ok(segments)
    })
}

impl DcMixedDecode for PathBuf {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        let path_format = DcChar::from_u128(
            FormatId::FilePath
                .dc_id()
                .context("Missing FilePath format identifier")?,
        );
        ctx.decode_transparent(node_id, |ctx, node_id| {
            if let Some((fmt, _)) = ctx.unwrap_format_representation(node_id)? {
                if ctx.tokens_equivalent(fmt, path_format) {
                    let segments = decode_filepath_segments(ctx, node_id)?;
                    ensure!(segments.iter().all(|segment| !(cfg!(windows) && segment.contains(&b'\\'))),
                        "Filename segment contains a path delimiter");
                    return path_from_native_bytes(&segments.join(&if cfg!(windows) { b'\\' } else { b'/' }));
                }
            }
            let node = ctx.node(node_id)?;
            bail!("Expected format representation (Dc 511 + f494) for PathBuf, found {:?}", node.kind)
        })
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
    use crate::DcMixed;
    use crate::{DcMixedFields, DcProjectionPolicy, DcSource};

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(key_value)]
    struct SampleKeyedRecord {
        #[dc(key = "count")]
        count: u64,
        #[dc(key = "label")]
        label: Option<String>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(names, begin = 310, end = 311)]
    enum SampleNamedValue {
        #[dc(name = "unsigned")]
        Unsigned(u64),
        #[dc(name = "signed")]
        Signed(i64),
        #[dc(name = "bytes", binary)]
        Bytes(Vec<u8>),
        #[dc(name = "empty")]
        Empty,
    }

    #[crate::ctb_test]
    fn test_named_key_value_syntax() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let record = SampleKeyedRecord {
            count: u64::MAX,
            label: None,
        };
        assert_dc_roundtrip(&record)?;
        assert_dc_roundtrip(&SampleKeyedRecord {
            count: 0,
            label: Some("value".to_string()),
        })?;
        let mut encoded = DcMstring::new();
        record.encode_dc_mixed(&mut encoded)?;
        assert_eq!(encoded.decode::<SampleKeyedRecord>(&strict)?, record);

        let map = BTreeMap::from([
            ("count".to_string(), SampleNamedValue::Unsigned(u64::MAX)),
            ("minimum".to_string(), SampleNamedValue::Signed(i64::MIN)),
            (
                "binary".to_string(),
                SampleNamedValue::Bytes(vec![0, 255, 128]),
            ),
            ("empty".to_string(), SampleNamedValue::Empty),
        ]);
        assert_dc_roundtrip(&map)?;
        assert_dc_roundtrip(&BTreeMap::<String, SampleNamedValue>::new())?;
        let mut encoded = DcMstring::new();
        SampleNamedValue::Unsigned(42).encode_dc_mixed(&mut encoded)?;
        assert_eq!(
            encoded.decode::<SampleNamedValue>(&strict)?,
            SampleNamedValue::Unsigned(42)
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_named_key_value_rejects_malformed() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        for encoding in [
            crate::DcKvMapEncoding::Legacy,
            crate::DcKvMapEncoding::Pairs,
        ] {
            for keys in [
                vec!["count"],
                vec!["count", "count"],
                vec!["unknown"],
                vec!["label", "count"],
            ] {
                let mut encoded = DcMstring::new();
                encoding.encode_header(&mut encoded);
                for (index, key) in keys.iter().enumerate() {
                    encoding.encode_entry_begin(&mut encoded, index == 0);
                    key.encode_dc_mixed(&mut encoded)?;
                    encoded.push_char(DcChar::from_short(312));
                    1u64.encode_dc_mixed(&mut encoded)?;
                    encoding.encode_entry_end(&mut encoded);
                }
                encoding.encode_end(&mut encoded);
                encoded.decode::<SampleKeyedRecord>(&strict).unwrap_err();
            }
            let mut duplicate = DcMstring::new();
            encoding.encode_header(&mut duplicate);
            for value in [1u64, 2] {
                encoding.encode_entry_begin(&mut duplicate, value == 1);
                "count".encode_dc_mixed(&mut duplicate)?;
                duplicate.push_char(DcChar::from_short(312));
                value.encode_dc_mixed(&mut duplicate)?;
                encoding.encode_entry_end(&mut duplicate);
            }
            encoding.encode_end(&mut duplicate);
            duplicate
                .decode::<BTreeMap<String, u64>>(&strict)
                .unwrap_err();
        }
        for separators in [false, true] {
            let mut encoded = DcMstring::new();
            encoded.push_char(DC_BEGIN_KV_MAP);
            encoded.push_char(DcChar::from_short(275));
            encoded.push_char(DcChar::from_short(275));
            "count".encode_dc_mixed(&mut encoded)?;
            if separators {
                encoded.push_char(DcChar::from_short(312));
            }
            1u64.encode_dc_mixed(&mut encoded)?;
            encoded
                .decode::<BTreeMap<String, u64>>(&strict)
                .unwrap_err();
        }
        let mut legacy = DcMstring::new();
        legacy.push_char(DC_BEGIN_KV_MAP);
        "count".encode_dc_mixed(&mut legacy)?;
        1u64.encode_dc_mixed(&mut legacy)?;
        legacy.push_char(DC_END_KV_MAP);
        legacy.decode::<SampleKeyedRecord>(&strict).unwrap_err();
        legacy.decode::<BTreeMap<String, u64>>(&strict).unwrap_err();
        Ok(())
    }

    #[crate::ctb_test]
    fn test_named_key_value_legacy_reads_and_edits() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let original = SampleKeyedRecord {
            count: 42,
            label: Some("old".to_owned()),
        };
        let updated = SampleKeyedRecord {
            count: 999,
            label: None,
        };
        let encoding = crate::DcKvMapEncoding::Legacy;
        let mut source = DcMstring::new();
        encoding.encode_header(&mut source);
        original.encode_dc_map_field("count", &mut source, encoding)?;
        source.push_char(DcChar::from_short(312));
        original.encode_dc_map_field("label", &mut source, encoding)?;
        encoding.encode_end(&mut source);
        assert_eq!(source.decode::<SampleKeyedRecord>(&strict)?, original);
        let view = source.inspect::<SampleKeyedRecord>();
        let range = view.fields()[0].range();
        let revised = view.replace_field("count", &updated)?;
        assert_eq!(revised.decode::<SampleKeyedRecord>(&strict)?.count, 999);
        let revised_range =
            revised.inspect::<SampleKeyedRecord>().fields()[0].range();
        assert_eq!(
            source.as_bytes().get(..range.start),
            revised.as_bytes().get(..revised_range.start)
        );
        assert_eq!(
            source.as_bytes().get(range.end..),
            revised.as_bytes().get(revised_range.end..)
        );
        let text = source.to_dc_string()?;
        let revised = text
            .inspect::<SampleKeyedRecord>()
            .replace_field("label", &updated)?;
        assert_eq!(revised.decode::<SampleKeyedRecord>(&strict)?.label, None);

        for entries in [vec![], vec![("a", 1u64), ("b", 2)]] {
            let mut legacy = DcMstring::new();
            encoding.encode_header(&mut legacy);
            for (index, (key, value)) in entries.iter().enumerate() {
                encoding.encode_entry_begin(&mut legacy, index == 0);
                key.encode_dc_mixed(&mut legacy)?;
                legacy.push_char(DcChar::from_short(312));
                value.encode_dc_mixed(&mut legacy)?;
            }
            encoding.encode_end(&mut legacy);
            let decoded = legacy.decode::<BTreeMap<String, u64>>(&strict)?;
            assert_eq!(
                decoded,
                entries
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), *value))
                    .collect::<BTreeMap<_, _>>()
            );
            let canonical = decoded.to_dc_mixed()?;
            let mut nav = crate::DcDocumentNavigator::from_mstr(&canonical);
            assert_eq!(
                nav.next_sibling_stub(&strict)?.unwrap().head_dc,
                DC_BEGIN_KV_MAP
            );
            assert_dc_document_roundtrip(&decoded)?;
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_named_key_value_pair_boundaries() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let nested = BTreeMap::from([("inner".to_owned(), 42u64)]);
        let outer = BTreeMap::from([("outer".to_owned(), nested)]);
        assert_dc_document_roundtrip(&outer)?;
        let source = outer.to_dc_mixed()?;
        crate::validate_dc_mixed_strict(&source)?;
        let original = SampleKeyedRecord {
            count: 42,
            label: None,
        };
        let source = original.to_dc_mixed()?;
        let view = source.inspect::<SampleKeyedRecord>();
        let range = view.fields()[0].range();
        let payload = source
            .as_bytes()
            .get(range)
            .context("Missing pair field range")?;
        let mut pair_bytes = DcMstring::new().into_bytes();
        pair_bytes.extend_from_slice(payload);
        let pair = DcMstring::from_bytes(pair_bytes)?;
        let mut nav = crate::DcDocumentNavigator::from_mstr(&pair);
        let mut arena = crate::DcSyntaxArena::new();
        let node_id = nav.parse_node_into_arena(&mut arena, &strict)?;
        let pair_node = arena.node(node_id).context("Missing node in arena")?;
        assert!(
            matches!(pair_node.kind, crate::DcSyntaxKind::Container { opener, .. } if opener.to_short_dc() == Some(514))
        );
        crate::validate_dc_mixed_strict(&pair)?;

        for body in [
            vec![514, 517, 312, 518],
            vec![514, 517, 312, 518, 515, 312, 514, 517, 312, 518, 515],
            vec![517, 312, 518],
        ] {
            let mut invalid = DcMstring::new();
            crate::DcKvMapEncoding::Pairs.encode_header(&mut invalid);
            for dc in body {
                invalid.push_char(DcChar::from_short(dc));
            }
            crate::DcKvMapEncoding::Pairs.encode_end(&mut invalid);
            invalid.decode::<BTreeMap<bool, bool>>(&strict).unwrap_err();
            assert!(crate::validate_dc_mixed_strict(&invalid).is_err());
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_native_path_roundtrips() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        for path in ["", "/", "a//b/", "./../a", "a/b", "a/Unicode-\u{1f600}"] {
            assert_dc_roundtrip(&PathBuf::from(path))?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            for bytes in [b"a/\xff\x80".as_slice(), b"a\\b/\xfe".as_slice()] {
                let path = PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
                let encoded = path.to_dc_mixed()?;
                let decoded = encoded.decode::<PathBuf>(&strict)?;
                assert_eq!(decoded.as_os_str().as_encoded_bytes(), bytes);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            let path = PathBuf::from(std::ffi::OsString::from_wide(&[
                0x61, 0x5c, 0xd800, 0x62, 0xdc00,
            ]));
            let encoded = path.to_dc_mixed()?;
            let decoded = encoded.decode::<PathBuf>(&strict)?;
            assert_eq!(
                decoded.as_os_str().as_encoded_bytes(),
                path.as_os_str().as_encoded_bytes()
            );
            for path in [
                r"\\?\C:\parent\name",
                r"\\?\UNC\server\share\name",
                r"C:\parent\name",
            ] {
                assert_dc_roundtrip(&PathBuf::from(path))?;
            }
        }
        let encoded = PathBuf::from("name").to_dc_mixed()?;
        let mut nav = crate::DcDocumentNavigator::from_mstr(&encoded);
        let mut arena = crate::DcSyntaxArena::new();
        let node_id = nav.parse_node_into_arena(&mut arena, &strict)?;
        let mut ctx = crate::DcProjectionContext::new(&arena, &strict);
        assert_eq!(
            PathBuf::decode_dc_node(&mut ctx, node_id)?,
            PathBuf::from("name")
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_conflicting_filename_representations_rejected() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let mut encoded = DcMstring::new();
        encoded.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        encoded.push_char(DC_BEGIN_LIST);
        encoded.push_char(DcChar::from_short(275));
        "text".encode_dc_mixed(&mut encoded)?;
        encoded.push_char(DC_LIST_ELEMENT_SEPARATOR);
        encoded.push_binary_with_sha256(b"different").unwrap();
        encoded.push_char(DC_END_LIST);
        let mut nav = crate::DcDocumentNavigator::from_mstr(&encoded);
        let mut arena = crate::DcSyntaxArena::new();
        let node_id = nav.parse_node_into_arena(&mut arena, &strict)?;
        let mut ctx = crate::DcProjectionContext::new(&arena, &strict);
        decode_filename_bytes(&mut ctx, node_id).unwrap_err();
        Ok(())
    }


    #[crate::ctb_test]
    fn test_ip_addr_roundtrip() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let v4: std::net::Ipv4Addr = "192.168.1.1".parse().unwrap();
        assert_dc_roundtrip(&v4)?;

        let v6: std::net::Ipv6Addr = "2001:db8::ff00:42:8329".parse().unwrap();
        assert_dc_roundtrip(&v6)?;

        let ip_v4: std::net::IpAddr = std::net::IpAddr::V4(v4);
        assert_dc_roundtrip(&ip_v4)?;

        let ip_v6: std::net::IpAddr = std::net::IpAddr::V6(v6);
        assert_dc_roundtrip(&ip_v6)?;

        // Ensure IPv4 and IPv6 representations cannot be confused or cross-decoded:
        let mut v4_mst = DcMstring::new();
        v4.encode_dc_mixed(&mut v4_mst)?;
        v4_mst.decode::<std::net::Ipv6Addr>(&strict).unwrap_err();

        let mut v6_mst = DcMstring::new();
        v6.encode_dc_mixed(&mut v6_mst)?;
        v6_mst.decode::<std::net::Ipv4Addr>(&strict).unwrap_err();

        let decoded_v4_ip = v4_mst.decode::<std::net::IpAddr>(&strict)?;
        assert_eq!(decoded_v4_ip, ip_v4);

        let decoded_v6_ip = v6_mst.decode::<std::net::IpAddr>(&strict)?;
        assert_eq!(decoded_v6_ip, ip_v6);
        Ok(())
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, DcMixed)]
    #[dc(begin = 388, end = 389, flags)]
    struct SampleFlags {
        #[dc(499)]
        flag_a: bool,
        #[dc(500)]
        flag_b: bool,
        #[dc(501)]
        flag_c: bool,
    }

    impl SampleFlags {
        fn to_u8(&self) -> u8 {
            let mut v = 0u8;
            if self.flag_a {
                v |= 1;
            }
            if self.flag_b {
                v |= 2;
            }
            if self.flag_c {
                v |= 4;
            }
            v
        }
        fn from_u8(v: u8) -> Self {
            Self {
                flag_a: (v & 1) != 0,
                flag_b: (v & 2) != 0,
                flag_c: (v & 4) != 0,
            }
        }
    }

    impl DcMixedNumber for SampleFlags {
        fn encode_dc_number(
            &self,
            mst: &mut crate::DcWriter<'_>,
        ) -> Result<()> {
            self.to_u8().encode_dc_mixed_to(mst)
        }
        fn decode_dc_number(
            ctx: &mut DcProjectionContext<'_, '_>,
            node_id: NodeId,
        ) -> Result<Self> {
            let v = u8::decode_dc_node(ctx, node_id)?;
            Ok(Self::from_u8(v))
        }
    }

    #[crate::ctb_test]
    fn test_flag_lists_strict_roundtrip() -> Result<()> {
        for mask in 0..=7 {
            let flags = SampleFlags::from_u8(mask);
            assert_dc_document_roundtrip(&flags)?;
            let expected = if mask == 0 {
                vec![388, 389]
            } else {
                let mut exp = vec![388, 310, 275];
                for (enabled, tag) in [
                    (flags.flag_a, 499),
                    (flags.flag_b, 500),
                    (flags.flag_c, 501),
                ] {
                    if enabled {
                        if exp.len() > 3 {
                            exp.push(312);
                        }
                        exp.push(tag);
                    }
                }
                exp.extend([311, 389]);
                exp
            };
            let expected = expected
                .into_iter()
                .map(|id| DcChar::from_short(id).to_u128())
                .collect::<Vec<_>>();
            ensure!(flags.to_dc_mixed()?.to_dc_tokens()? == expected);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_flag_lists_reject_malformed_framing() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        for tokens in [
            vec![388, 499, 389],
            vec![388, 499, 500, 389],
            vec![388, 310, 499, 311, 389],
            vec![388, 310, 275, 499, 500, 311, 389],
            vec![388, 310, 275, 499, 312, 311, 389],
            vec![388, 310, 275, 403, 311, 389],
            vec![388, 310, 275, 499, 389],
            vec![388, 310, 275, 499, 311],
            vec![388, 310, 275, 499],
        ] {
            let mut mst = DcMstring::new();
            for token in tokens {
                mst.push_char(DcChar::from_short(token));
            }
            ensure!(mst.decode::<SampleFlags>(&strict).is_err());
        }

        // Verify empty flag list representations decode to default in strict mode
        for empty_tokens in [vec![388, 389], vec![388, 310, 275, 311, 389]] {
            let mut mst = DcMstring::new();
            for token in empty_tokens {
                mst.push_char(DcChar::from_short(token));
            }
            let decoded: SampleFlags = mst.decode(&strict)?;
            ensure!(!decoded.flag_a && !decoded.flag_b && !decoded.flag_c);
        }

        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, Default, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SampleEquivalentParent {
        #[dc(406, equivalents = (388, number), default, omit_default)]
        flags: SampleFlags,
        #[dc(400, default, omit_default)]
        name: String,
    }

    #[crate::ctb_test]
    fn test_equivalent_representations_roundtrip() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let parent = SampleEquivalentParent {
            flags: SampleFlags {
                flag_a: true,
                flag_b: false,
                flag_c: true,
            },
            name: "test_eq".to_string(),
        };
        assert_dc_roundtrip(&parent)?;
        let tokens = parent.to_dc_mixed()?.to_dc_tokens()?;
        let prefix = [401, 406, 397, 310, 275, 388]
            .map(|id| DcChar::from_short(id).to_u128());
        ensure!(tokens.get(..prefix.len()) == Some(prefix.as_slice()));

        // Also test decoding from semantic-only stream (no 397)
        let mut mst = DcMstring::new();
        mst.push_char(DcChar::from_short(401));
        mst.push_char(DcChar::from_short(406));
        mst.push_char(DcChar::from_short(388));
        mst.push_char(DC_BEGIN_LIST);
        mst.push_char(DcChar::from_short(275));
        mst.push_char(DcChar::from_short(499));
        mst.push_char(DC_END_LIST);
        mst.push_char(DcChar::from_short(389));
        mst.push_char(DcChar::from_short(402));

        let decoded = mst.decode::<SampleEquivalentParent>(&strict)?;
        ensure!(decoded.flags.flag_a);
        ensure!(!decoded.flags.flag_b);
        ensure!(!decoded.flags.flag_c);

        // Test simplified empty flags decoding: 406 388 389
        let mut mst_empty = DcMstring::new();
        mst_empty.push_char(DcChar::from_short(401));
        mst_empty.push_char(DcChar::from_short(406));
        mst_empty.push_char(DcChar::from_short(388));
        mst_empty.push_char(DcChar::from_short(389));
        mst_empty.push_char(DcChar::from_short(402));

        let decoded_empty =
            mst_empty.decode::<SampleEquivalentParent>(&strict)?;
        ensure!(!decoded_empty.flags.flag_a);
        ensure!(!decoded_empty.flags.flag_b);
        ensure!(!decoded_empty.flags.flag_c);

        Ok(())
    }

    #[derive(Debug, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SampleFormatFields {
        #[dc(496, representation = f228)]
        name: String,
        #[dc(510, representation = f524, default, omit_default)]
        bounds: Option<[i16; 4]>,
    }

    #[crate::ctb_test]
    fn test_format_field_representation_boundaries() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        for bounds in [None, Some([-10, 20, 30, 40])] {
            let value = SampleFormatFields {
                name: "name".to_owned(),
                bounds,
            };
            crate::assert_dc_document_roundtrip(&value)?;
            let encoded = value.to_dc_mixed()?;
            let decoded = encoded.decode::<SampleFormatFields>(&strict)?;
            ensure!(decoded == value);
            if let Some(expected_bounds) = bounds {
                let mut arena = DcSyntaxArena::new();
                let root = DcDocumentNavigator::parse_arena(
                    encoded.as_bytes(),
                    &mut arena,
                    &strict,
                )?;
                let mut ctx = DcProjectionContext::new(&arena, &strict);
                let container =
                    arena.node(root).context("Root node missing")?;
                let mut found_bounds = false;
                if let DcSyntaxKind::Container { children, .. } =
                    &container.kind
                {
                    for &child_id in children {
                        let child_node = arena
                            .node(child_id)
                            .context("Child node missing")?;
                        if let DcSyntaxKind::Tagged { tag, args } =
                            &child_node.kind
                        {
                            if ctx.canonical_token(*tag)
                                == ctx.canonical_token(DcChar::from_short(510))
                            {
                                if let Some(&arg_id) = args.first() {
                                    let dec_bounds = decode_format_representation::<[i16; 4]>(
                                        &mut ctx,
                                        arg_id,
                                        DcChar::from_u128(FormatId::QuickDrawRect.dc_id()
                                            .context("Missing rectangle format identifier")?),
                                    )?;
                                    ensure!(dec_bounds == expected_bounds);
                                    found_bounds = true;
                                }
                            }
                        }
                    }
                }
                ensure!(found_bounds);
            }
        }
        let format = DcChar::from_u128(
            FormatId::FileName
                .dc_id()
                .context("Missing filename format identifier")?,
        );
        for closing in [None, Some(DC_END_LIST)] {
            let mut malformed = DcMstring::new();
            malformed.push_char(DC_BEGIN_FORMAT_REPRESENTATION);
            malformed.push_char(format);
            "name".encode_dc_mixed(&mut malformed)?;
            if let Some(closing) = closing {
                malformed.push_char(closing);
            }
            let mut arena = DcSyntaxArena::new();
            let parsed = DcDocumentNavigator::parse_arena(
                malformed.as_bytes(),
                &mut arena,
                &strict,
            );
            let result = parsed.and_then(|root_id| {
                let mut ctx = DcProjectionContext::new(&arena, &strict);
                decode_format_representation::<String>(
                    &mut ctx, root_id, format,
                )
            });
            ensure!(result.is_err(), "Malformed format boundary was accepted");
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_pathbuf_syntax_validation() -> Result<()> {
        let p = std::path::PathBuf::from("/tmp/src");
        let mut mst = DcMstring::new();
        p.encode_dc_mixed(&mut mst)?;
        crate::validate_dc_mixed_strict(&mst)?;
        Ok(())
    }
}
