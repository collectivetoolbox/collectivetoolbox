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

//! `DcMixedEncode` and `DcMixedDecode` implementations for strings, numbers, tuples, `Option`, and `Vec`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

// ----------------------------------------------------------------------------
// Primitive Implementations
// ----------------------------------------------------------------------------

impl DcMixedEncode for String {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.as_str().encode_dc_mixed_to(mst)
    }
}

impl<T: DcMixedEncode + ?Sized> DcMixedEncode for &T {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        (**self).encode_dc_mixed_to(mst)
    }

    fn encode_dc_mixed_to_with_context(
        &self,
        mst: &mut crate::DcWriter<'_>,
        context: &SharedValueContext,
    ) -> Result<()> {
        (**self).encode_dc_mixed_to_with_context(mst, context)
    }

    fn encode_format_elements_to_with_context(
        &self,
        format: DcChar,
        mst: &mut crate::DcWriter<'_>,
        context: &SharedValueContext,
    ) -> Result<()> {
        (**self).encode_format_elements_to_with_context(format, mst, context)
    }
}

impl DcMixedDecode for crate::DcMstring {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let resolver = ctx.resolver();
            if let Some((_header, decoded)) =
                ctx.arena.decode_literal_with_resolver(node_id, resolver)
            {
                Ok(decoded)
            } else if let Some(name) =
                ctx.arena.decode_identifier_with_resolver(node_id, resolver)
            {
                Ok(name)
            } else {
                let node = ctx.node(node_id)?;
                bail!(
                    "Expected Literal or Identifier node for DcMstring, found {:?}",
                    node.kind
                )
            }
        })
    }
}

impl DcMixedEncode for crate::DcMstr {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        use ctb_formats_dcdata::DcCharExt;
        mst.push_char(DC_BEGIN_LITERAL)?;
        mst.push_char(DC_BEGIN_TYPE_DEF)?;
        mst.push_char(DC_TYPE_STRING)?;
        mst.push_char(DC_END_TYPE_DEF)?;
        for chunk in self.chunks() {
            match chunk {
                crate::DcMixed::Text(txt) => {
                    for ch in txt.chars() {
                        if ch.fills_role(DcRole::Escape)
                            || ch.fills_role(DcRole::EndLiteral)
                            || ch.fills_role(DcRole::QuoteFollowingDcAsAtom)
                            || ch.fills_role(DcRole::StartEncapsulationBinary)
                        {
                            mst.push_char(crate::dc::DC_ESCAPE)?;
                        }
                        mst.push_char(ch)?;
                    }
                }
                crate::DcMixed::Binary { data, sha256 } => {
                    let mut reader = data;
                    mst.push_binary_from_reader(
                        &mut reader,
                        u64::try_from(data.len())?,
                        sha256,
                    )?;
                }
                crate::DcMixed::BinaryWithMetadata { data, metadata } => {
                    mst.push_binary_with_metadata(data, metadata)?;
                }
            }
        }
        mst.push_char(DC_END_LITERAL)?;
        Ok(())
    }
}

impl DcMixedEncode for crate::DcMstring {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        self.validate_for_legacy_write()?;
        let mstr: &crate::DcMstr = self.as_ref();
        mstr.encode_dc_mixed_to(mst)
    }
}

impl DcMixedDecode for crate::DcString {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let mstr = crate::DcMstring::decode_dc_node(ctx, node_id)?;
            mstr.to_dc_string().map_err(|e| {
                anyhow::anyhow!("Failed to convert decoded literal/identifier to DcString: {e}")
            })
        })
    }
}

impl DcMixedEncode for crate::DcStr {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        use ctb_formats_dcdata::DcCharExt;
        mst.push_char(DC_BEGIN_LITERAL)?;
        mst.push_char(DC_BEGIN_TYPE_DEF)?;
        mst.push_char(DC_TYPE_STRING)?;
        mst.push_char(DC_END_TYPE_DEF)?;
        for ch in self.chars() {
            if ch.fills_role(DcRole::Escape)
                || ch.fills_role(DcRole::EndLiteral)
            {
                mst.push_char(crate::dc::DC_ESCAPE)?;
            }
            mst.push_char(ch)?;
        }
        mst.push_char(DC_END_LITERAL)?;
        Ok(())
    }
}

impl DcMixedEncode for crate::DcString {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let dc_str: &crate::DcStr = self.as_ref();
        dc_str.encode_dc_mixed_to(mst)
    }
}

impl DcMixedDecode for String {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let mstr = crate::DcMstring::decode_dc_node(ctx, node_id)?;
            let dc_str = mstr.to_dc_string()?;
            let mut out = String::with_capacity(dc_str.len());
            for ch in dc_str.chars() {
                let c = ch.as_char().context(
                    "Cannot project non-Unicode DcMstr into a Rust String",
                )?;
                out.push(c);
            }
            Ok(out)
        })
    }
}

impl DcMixedEncode for str {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        mst.push_char(DC_BEGIN_LITERAL)?;
        mst.push_char(DC_BEGIN_TYPE_DEF)?;
        mst.push_char(DC_TYPE_STRING)?;
        mst.push_char(DC_END_TYPE_DEF)?;
        mst.push_str(self)?;
        mst.push_char(DC_END_LITERAL)?;
        Ok(())
    }
}

impl DcMixedEncode for bool {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        if *self {
            mst.push_char(DC_BOOLEAN_TRUE)?;
        } else {
            mst.push_char(DC_BOOLEAN_FALSE)?;
        }
        Ok(())
    }
}

impl DcMixedDecode for bool {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let node = ctx.node(node_id)?;
            match &node.kind {
                DcSyntaxKind::Atom(ch) => {
                    if ctx.token_fills_role(*ch, DcRole::BooleanTrue)
                        || ctx.token_fills_role(*ch, DcRole::Positive)
                    {
                        Ok(true)
                    } else if ctx.token_fills_role(*ch, DcRole::BooleanFalse)
                        || ctx.token_fills_role(*ch, DcRole::Negative)
                    {
                        Ok(false)
                    } else {
                        bail!("Expected boolean indicator (Dc 517, 518, 10, or 11), found {ch:?}")
                    }
                }
                other => bail!("Expected Atom node for bool, found {other:?}"),
            }
        })
    }
}

impl DcMixedEncode for DcChar {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        use ctb_formats_dcdata::DcCharExt;
        if self.fills_role(DcRole::StartEncapsulationBinary)
            || self.fills_role(DcRole::Escape)
            || self.fills_role(DcRole::EvaluateValueAsAtom)
            || self.fills_role(DcRole::QuoteFollowingDcAsAtom)
        {
            mst.push_char(crate::dc::DC_ESCAPE)?;
            mst.push_char(*self)?;
        } else if self.to_short().is_ok() {
            mst.push_char(crate::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM)?;
            mst.push_char(*self)?;
        } else {
            mst.push_char(*self)?;
        }
        Ok(())
    }
}

impl DcMixedDecode for DcChar {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, node_id| {
            let node = ctx.node(node_id)?;
            match &node.kind {
                DcSyntaxKind::Atom(ch) => Ok(*ch),
                DcSyntaxKind::Tagged { tag, args }
                    if (ctx.token_fills_role(
                        *tag,
                        DcRole::QuoteFollowingDcAsAtom,
                    ) || ctx.token_fills_role(*tag, DcRole::Escape))
                        && args.len() == 1 =>
                {
                    let inner = *args
                        .first()
                        .context("Missing quoted atom_dc operand")?;
                    Self::decode_dc_node(ctx, inner)
                }
                other => {
                    bail!("Expected Atom node for DcChar ([atom_dc]), found {other:?}")
                }
            }
        })
    }
}

macro_rules! impl_dc_mixed_integer_signed {
    ($($t:ty),*) => {
        $(
            impl DcMixedEncode for $t {
                fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
                    let val_i128 = i128::try_from(*self)
                        .map_err(|e| anyhow!("Failed to convert integer to i128: {e}"))?;
                    let chars = crate::dc_number::i128_to_dc_number_chars(val_i128)?;
                    for ch in chars {
                        mst.push_char(ch)?;
                    }
                    Ok(())
                }
            }

            impl DcMixedDecode for $t {
                fn decode_dc_node(
                    ctx: &mut DcProjectionContext<'_, '_>,
                    node_id: NodeId,
                ) -> Result<Self> {
                    ctx.decode_transparent(node_id, |ctx, node_id| {
                        let val = decode_integer_node(ctx, node_id)?;
                        <$t>::try_from(&val).map_err(|e| anyhow!("Value out of range for {}: {e:?}", stringify!($t)))
                    })
                }
            }
        )*
    };
}

macro_rules! impl_dc_mixed_integer_unsigned {
    ($($t:ty),*) => {
        $(
            impl DcMixedEncode for $t {
                fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
                    let val_u128 = u128::try_from(*self)
                        .map_err(|e| anyhow!("Failed to convert integer to u128: {e}"))?;
                    let chars = crate::dc_number::u128_to_dc_number_chars(val_u128)?;
                    for ch in chars {
                        mst.push_char(ch)?;
                    }
                    Ok(())
                }
            }

            impl DcMixedDecode for $t {
                fn decode_dc_node(
                    ctx: &mut DcProjectionContext<'_, '_>,
                    node_id: NodeId,
                ) -> Result<Self> {
                    ctx.decode_transparent(node_id, |ctx, node_id| {
                        let val = decode_natural_node(ctx, node_id)?;
                        <$t>::try_from(&val).map_err(|e| anyhow!("Value out of range for {}: {e:?}", stringify!($t)))
                    })
                }
            }
        )*
    };
}

impl_dc_mixed_integer_unsigned!(u8, u16, u32, u64, u128, usize);
impl_dc_mixed_integer_signed!(i8, i16, i32, i64, i128, isize);

impl DcMixedEncode for malachite::Natural {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let chars = crate::dc_number::natural_to_dc_number_chars(self, false)?;
        for ch in chars {
            mst.push_char(ch)?;
        }
        Ok(())
    }
}

impl DcMixedDecode for malachite::Natural {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        decode_natural_node(ctx, node_id)
    }
}

impl DcMixedEncode for malachite::Integer {
    fn encode_dc_mixed_to(&self, mst: &mut crate::DcWriter<'_>) -> Result<()> {
        let chars = crate::dc_number::integer_to_dc_number_chars(self)?;
        for ch in chars {
            mst.push_char(ch)?;
        }
        Ok(())
    }
}

impl DcMixedDecode for malachite::Integer {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        decode_integer_node(ctx, node_id)
    }
}

fn extract_tuple_element_nodes(
    ctx: &mut DcProjectionContext<'_, '_>,
    children: &[NodeId],
    expected_len: usize,
) -> Result<Vec<NodeId>> {
    let len_id = children
        .first()
        .copied()
        .context("Tuple container (Dc 2215) missing length number")?;
    let declared_len = usize::decode_dc_node(ctx, len_id)?;
    ensure!(
        declared_len == expected_len,
        "Tuple container (Dc 2215) length mismatch: expected {expected_len}, found {declared_len}"
    );
    let rest = children
        .get(1..)
        .context("Tuple container (Dc 2215) missing children slice")?;
    if expected_len == 0 {
        ctx.handle_remaining_nodes(rest)?;
        return Ok(Vec::new());
    }
    let mut groups: Vec<Vec<NodeId>> = vec![Vec::new()];
    for &child_id in rest {
        let child_node = ctx.node(child_id)?;
        if !child_node.is_escaped_atom()
            && let DcSyntaxKind::Atom(ch) = child_node.kind
            && ctx.token_fills_role(ch, DcRole::ListElementSeparator)
        {
            groups.push(Vec::new());
            continue;
        }
        if let Some(last_group) = groups.last_mut() {
            last_group.push(child_id);
        }
    }
    ensure!(
        groups.len() == expected_len,
        "Tuple container (Dc 2215) declared length {declared_len} but has {} element group(s)",
        groups.len()
    );
    let mut elem_ids = Vec::with_capacity(expected_len);
    for (group_idx, group) in groups.iter().enumerate() {
        if group_idx == 0 {
            let header_count = group.len().checked_sub(1).context(
                "Tuple container (Dc 2215) missing first element value",
            )?;
            ensure!(
                header_count == 0 || header_count == expected_len,
                "Tuple container (Dc 2215) expected 0 or {expected_len} slot type headers before element 0, found {header_count}"
            );
            let &first_elem =
                group.last().context("Missing first tuple element")?;
            elem_ids.push(first_elem);
        } else {
            let &[elem_id] = group.as_slice() else {
                bail!(
                    "Tuple container (Dc 2215) element {group_idx} expected 1 value node, found {}",
                    group.len()
                );
            };
            elem_ids.push(elem_id);
        }
    }
    Ok(elem_ids)
}

impl DcMixedEncode for () {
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
        mst.push_char(DC_BEGIN_TUPLE)?;
        0_u64.encode_dc_mixed_to_with_context(mst, context)?;
        mst.push_char(DC_END_TUPLE)?;
        Ok(())
    }
}

impl DcMixedDecode for () {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, mut node_id| {
            if let Ok(Some((_fmt, payload_id))) =
                ctx.unwrap_format_representation(node_id)
            {
                let candidate = ctx.unwrap_transparent(payload_id)?;
                let cand_node = ctx.node(candidate)?;
                if cand_node.is_structural_container_with(ctx.resolver()) {
                    node_id = candidate;
                }
            }
            let node = ctx.node(node_id)?;
            if let DcSyntaxKind::Container {
                opener, children, ..
            } = &node.kind
                && ctx.token_fills_role(*opener, DcRole::BeginTuple)
            {
                let children = children.clone();
                let _ = extract_tuple_element_nodes(ctx, &children, 0)?;
                return Ok(());
            }
            bail!(
                "Expected empty Tuple container (Dc 2215) for (), found {:?}",
                node.kind
            )
        })
    }
}

impl<A: DcMixedEncode, B: DcMixedEncode> DcMixedEncode for (A, B) {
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
        mst.push_char(DC_BEGIN_KV_PAIR)?;
        self.0.encode_dc_mixed_to_with_context(mst, context)?;
        mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
        self.1.encode_dc_mixed_to_with_context(mst, context)?;
        mst.push_char(DC_END_KV_PAIR)?;
        Ok(())
    }
    fn encode_format_elements_to_with_context(
        &self,
        format: DcChar,
        mst: &mut crate::DcWriter<'_>,
        context: &crate::SharedValueContext,
    ) -> Result<()> {
        let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let canon = resolver.canonical_token(format.to_u128());
        let is_seq_len_2 = FormatId::from_dc_id(canon)
            .and_then(|fid| resolver.format_rule_payload_arity(fid))
            == Some(2);
        if is_seq_len_2 {
            self.0.encode_dc_mixed_to_with_context(mst, context)?;
            self.1.encode_dc_mixed_to_with_context(mst, context)?;
            Ok(())
        } else {
            self.encode_dc_mixed_to_with_context(mst, context)
        }
    }
}

impl<A: DcMixedDecode, B: DcMixedDecode> DcMixedDecode for (A, B) {
    fn decode_dc_document(
        ctx: &mut DcProjectionContext<'_, '_>,
        roots: &[NodeId],
    ) -> Result<(Self, usize)> {
        let root = roots
            .first()
            .copied()
            .context("Empty document cannot be decoded into pair")?;
        if let [first, second, ..] = roots {
            if let Ok(pair) = Self::decode_dc_node(ctx, *first) {
                return Ok((pair, 1));
            }
            let pair = (
                A::decode_dc_node(ctx, *first)?,
                B::decode_dc_node(ctx, *second)?,
            );
            return Ok((pair, 2));
        }
        Ok((Self::decode_dc_node(ctx, root)?, 1))
    }

    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.decode_transparent(node_id, |ctx, mut node_id| {
            if let Ok(Some((_fmt, payload_id))) = ctx.unwrap_format_representation(node_id) {
                let candidate = ctx.unwrap_transparent(payload_id)?;
                let cand_node = ctx.node(candidate)?;
                if cand_node.is_structural_container_with(ctx.resolver())
                    || matches!(cand_node.kind, DcSyntaxKind::Tagged { .. })
                {
                    node_id = candidate;
                }
            }
            let node = ctx.node(node_id)?;
            match &node.kind {
                DcSyntaxKind::Container { opener, children, .. }
                    if ctx.token_fills_role(*opener, DcRole::BeginTuple) =>
                {
                    let children = children.clone();
                    let elem_ids = extract_tuple_element_nodes(ctx, &children, 2)?;
                    let &[first, second] = elem_ids.as_slice() else {
                        bail!("Internal error: 2-tuple length mismatch");
                    };
                    let a = A::decode_dc_node(ctx, first)?;
                    let b = B::decode_dc_node(ctx, second)?;
                    return Ok((a, b));
                }
                DcSyntaxKind::Container { opener, children, .. }
                    if !node.is_leaf_value_container_with(ctx.resolver()) =>
                {
                    let child_slice = if ctx.token_fills_role(*opener, DcRole::BeginFormatRepresentation) && children.len() >= 3 {
                        children.get(1..).context("Format representation container missing payload children")?
                    } else {
                        children.as_slice()
                    };
                    let is_list = ctx.token_fills_role(*opener, DcRole::BeginList);
                    let filtered: Vec<NodeId> = child_slice
                        .iter()
                        .copied()
                        .filter(|&id| {
                            if let Ok(n) = ctx.node(id) {
                                !matches!(
                                    n.kind,
                                    DcSyntaxKind::Atom(ch)
                                        if ctx.token_fills_role(ch, DcRole::ListElementSeparator)
                                            || (is_list && ctx.token_fills_role(ch, DcRole::TypeToken))
                                )
                            } else {
                                true
                            }
                        })
                        .collect();
                    if let [single] = filtered.as_slice() {
                        return Self::decode_dc_node(ctx, *single);
                    }
                    if let (Some(&first), Some(&second)) = (filtered.first(), filtered.get(1)) {
                        let a = A::decode_dc_node(ctx, first)?;
                        let b = B::decode_dc_node(ctx, second)?;
                        ctx.handle_remaining_nodes(filtered.get(2..).context("Missing pair children")?)?;
                        return Ok((a, b));
                    }
                }
                DcSyntaxKind::Tagged { args, .. } => {
                    if let (Some(&first), Some(&second)) = (args.first(), args.get(1)) {
                        let a = A::decode_dc_node(ctx, first)?;
                        let b = B::decode_dc_node(ctx, second)?;
                        ctx.handle_remaining_nodes(args.get(2..).context("Missing pair arguments")?)?;
                        return Ok((a, b));
                    }
                }
                _ => {}
            }
            bail!("Expected Container or Tagged node with 2 elements for pair (A, B), found {:?}", node.kind)
        })
    }
}

macro_rules! impl_dc_mixed_n_ary_tuple {
    ($len:literal : $( $idx:tt => $ty:ident ),+ $(,)?) => {
        impl<$( $ty: DcMixedEncode ),+> DcMixedEncode for ( $( $ty, )+ ) {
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
                mst.push_char(DC_BEGIN_TUPLE)?;
                let len_u64: u64 = $len;
                len_u64.encode_dc_mixed_to_with_context(mst, context)?;
                $(
                    let _ = stringify!($ty);
                    mst.push_char(DC_BEGIN_TYPE_DEF)?;
                    mst.push_char(DC_TYPE_ANY)?;
                    mst.push_char(DC_END_TYPE_DEF)?;
                )+
                let mut first = true;
                $(
                    if !first {
                        mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
                    }
                    first = false;
                    self.$idx.encode_dc_mixed_to_with_context(mst, context)?;
                )+
                let _ = first;
                mst.push_char(DC_END_TUPLE)?;
                Ok(())
            }

            fn encode_format_elements_to_with_context(
                &self,
                format: DcChar,
                mst: &mut crate::DcWriter<'_>,
                context: &crate::SharedValueContext,
            ) -> Result<()> {
                let resolver = ctb_formats_dcdata::syntax::default_syntax_resolver();
                let canon = resolver.canonical_token(format.to_u128());
                let is_matching_arity = FormatId::from_dc_id(canon)
                    .and_then(|fid| resolver.format_rule_payload_arity(fid))
                    == Some($len);
                if is_matching_arity {
                    $(
                        self.$idx.encode_dc_mixed_to_with_context(mst, context)?;
                    )+
                    Ok(())
                } else {
                    self.encode_dc_mixed_to_with_context(mst, context)
                }
            }
        }

        impl<$( $ty: DcMixedDecode ),+> DcMixedDecode for ( $( $ty, )+ ) {
            fn decode_dc_node(
                ctx: &mut DcProjectionContext<'_, '_>,
                node_id: NodeId,
            ) -> Result<Self> {
                ctx.with_projection_depth(node_id, |ctx| {
                    ctx.decode_transparent(node_id, |ctx, mut node_id| {
                        if let Ok(Some((_fmt, payload_id))) =
                            ctx.unwrap_format_representation(node_id)
                        {
                            let candidate = ctx.unwrap_transparent(payload_id)?;
                            let cand_node = ctx.node(candidate)?;
                            if cand_node.is_structural_container_with(ctx.resolver()) {
                                node_id = candidate;
                            }
                        }
                        let node = ctx.node(node_id)?;
                        if let DcSyntaxKind::Container {
                            opener, children, ..
                        } = &node.kind
                            && ctx.token_fills_role(*opener, DcRole::BeginTuple)
                        {
                            let children = children.clone();
                            let elem_ids = extract_tuple_element_nodes(ctx, &children, $len)?;
                            let mut iter = elem_ids.into_iter();
                            return Ok((
                                $(
                                    <$ty>::decode_dc_node(
                                        ctx,
                                        iter.next().context("Missing tuple element node")?,
                                    )?,
                                )+
                            ));
                        }
                        bail!(
                            "Expected Tuple container (Dc 2215) of length {} for tuple, found {:?}",
                            $len,
                            node.kind
                        )
                    })
                })
            }
        }
    };
}

impl_dc_mixed_n_ary_tuple!(1 : 0 => T0);
impl_dc_mixed_n_ary_tuple!(3 : 0 => T0, 1 => T1, 2 => T2);
impl_dc_mixed_n_ary_tuple!(4 : 0 => T0, 1 => T1, 2 => T2, 3 => T3);
impl_dc_mixed_n_ary_tuple!(5 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4);
impl_dc_mixed_n_ary_tuple!(6 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5);
impl_dc_mixed_n_ary_tuple!(7 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6);
impl_dc_mixed_n_ary_tuple!(8 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6, 7 => T7);
impl_dc_mixed_n_ary_tuple!(9 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6, 7 => T7, 8 => T8);
impl_dc_mixed_n_ary_tuple!(10 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6, 7 => T7, 8 => T8, 9 => T9);
impl_dc_mixed_n_ary_tuple!(11 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6, 7 => T7, 8 => T8, 9 => T9, 10 => T10);
impl_dc_mixed_n_ary_tuple!(12 : 0 => T0, 1 => T1, 2 => T2, 3 => T3, 4 => T4, 5 => T5, 6 => T6, 7 => T7, 8 => T8, 9 => T9, 10 => T10, 11 => T11);

impl<T: DcMixedEncode> DcMixedEncode for Option<T> {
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
        if let Some(val) = self {
            mst.push_char(DC_OPTIONAL_PRESENT)?;
            val.encode_dc_mixed_to_with_context(mst, context)
        } else {
            mst.push_char(DC_OPTIONAL_ABSENT)?;
            Ok(())
        }
    }
}

impl<T: DcMixedDecode> DcMixedDecode for Option<T> {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.with_projection_depth(node_id, |ctx| {
            ctx.decode_equivalent(node_id, |ctx, cand_id| {
                let node_id = ctx.unwrap_equivalent_or_self(cand_id)?;
                let node = ctx.node(node_id)?;
                if let Some((head, children)) = node.head_and_children()
                    && ctx.token_fills_role(head, DcRole::OptionalPresent)
                {
                    let inner = children
                        .first()
                        .copied()
                        .context("Missing value in Dc 315 construct")?;
                    return T::decode_dc_node(ctx, inner).map(Some);
                }
                match &node.kind {
                    DcSyntaxKind::Atom(ch)
                        if ctx
                            .token_fills_role(*ch, DcRole::OptionalAbsent) =>
                    {
                        Ok(None)
                    }
                    _ => bail!(
                        "Expected Option marker (Dc 315 or 316), found {:?}",
                        node.kind
                    ),
                }
            })
        })
    }
}

impl<T: DcMixedEncode> DcMixedEncode for Vec<T> {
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
        mst.push_char(DC_BEGIN_LIST)?;
        mst.push_char(DC_TYPE_ANY)?;
        for (idx, item) in self.iter().enumerate() {
            if idx > 0 {
                mst.push_char(DC_LIST_ELEMENT_SEPARATOR)?;
            }
            item.encode_dc_mixed_to_with_context(mst, context)?;
        }
        mst.push_char(DC_END_LIST)?;
        Ok(())
    }
}

impl<T: DcMixedDecode> DcMixedDecode for Vec<T> {
    fn decode_dc_node(
        ctx: &mut DcProjectionContext<'_, '_>,
        node_id: NodeId,
    ) -> Result<Self> {
        ctx.with_projection_depth(node_id, |ctx| {
            ctx.decode_transparent(node_id, |ctx, mut node_id| {
                if let Ok(Some((_fmt, payload_id))) = ctx.unwrap_format_representation(node_id) {
                    node_id = ctx.unwrap_transparent(payload_id)?;
                }
                let node = ctx.node(node_id)?;
                let children = match &node.kind {
                    DcSyntaxKind::Container { opener, children, .. } if ctx.token_fills_role(*opener, DcRole::BeginList) => children,
                    other => bail!("Expected List container (Dc 310) for Vec, found {other:?}"),
                };

                let mut iter = children.iter().copied().peekable();

                if let Some(&first_id) = iter.peek() {
                    if ctx.arena.is_number_with_resolver(first_id, ctx.resolver()) {
                        let second_id = children.get(1).copied();
                        let is_followed_by_type = if let Some(sec_id) = second_id {
                            let sec_node = ctx.node(sec_id)?;
                            matches!(sec_node.kind, DcSyntaxKind::Atom(ch) if ctx.token_fills_role(ch, DcRole::TypeToken))
                        } else {
                            false
                        };
                        if is_followed_by_type {
                            let _ = iter.next();
                        }
                    }
                }

                if let Some(&id) = iter.peek() {
                    let n = ctx.node(id)?;
                    if let DcSyntaxKind::Atom(ch) = &n.kind {
                        if ctx.token_fills_role(*ch, DcRole::TypeToken) {
                            let _ = iter.next();
                        }
                    }
                }

                let mut list = Vec::new();
                for child_id in iter {
                    let child_node = ctx.node(child_id)?;
                    if let DcSyntaxKind::Atom(ch) = &child_node.kind {
                        if ctx.token_fills_role(*ch, DcRole::ListElementSeparator) {
                            continue;
                        }
                    }
                    list.push(T::decode_dc_node(ctx, child_id)?);
                }

                Ok(list)
            })
        })
    }
}

pub(super) fn format_dc_char(fid: FormatId) -> Result<DcChar> {
    let dc_id = fid.dc_id().context("FormatId missing dc_id")?;
    Ok(DcChar::from_u128(dc_id))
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
    use super::super::context::tests::{
        SampleFileRecord, SampleKind, sample_source_record,
    };
    use crate::DcMixed;
    use crate::{DcMixedFields, DcProjectionPolicy, DcSource};

    #[crate::ctb_test]
    fn test_primitive_roundtrips() -> Result<()> {
        assert_dc_roundtrip(&"Hello, world!".to_string())?;
        assert_dc_roundtrip(&42u64)?;
        assert_dc_roundtrip(&(-123456i64))?;
        assert_dc_roundtrip(&true)?;
        assert_dc_roundtrip(&false)?;
        assert_dc_roundtrip(&Some(999u32))?;
        assert_dc_roundtrip(&Option::<u32>::None)?;
        assert_dc_roundtrip(&vec![1u8, 2, 3, 4, 5])?;
        assert_dc_roundtrip(&BinaryPayload::new(vec![0xDE, 0xAD, 0xBE, 0xEF]))?;
        assert_dc_roundtrip(&Box::new(12345u32))?;
        assert_dc_roundtrip(&Arc::new("shared_string".to_string()))?;
        assert_dc_roundtrip(&PathBuf::from("foo/bar/baz.txt"))?;
        assert_dc_roundtrip(&[7u8; 32])?;
        let now = SystemTime::UNIX_EPOCH
            .checked_add(std::time::Duration::new(1_700_000_000, 500_000))
            .unwrap();
        assert_dc_roundtrip(&now)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_derive_struct_roundtrip() -> Result<()> {
        let record = SampleFileRecord {
            inode: 1234567,
            path: "docs/readme.txt".into(),
            is_directory: false,
            optional_size: Some(1024),
        };
        assert_dc_roundtrip(&record)?;

        let empty_size_record = SampleFileRecord {
            inode: 7654321,
            path: "empty_dir".into(),
            is_directory: true,
            optional_size: None,
        };
        assert_dc_roundtrip(&empty_size_record)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_tagged_optional_field_markers() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        for optional_size in [None, Some(1024)] {
            let mut record = sample_source_record(42);
            record.optional_size = optional_size;
            let mut expected = DcMstring::new();
            expected.push_char(DcChar::from_short(336));
            optional_size.encode_dc_mixed(&mut expected)?;

            let mut field = DcMstring::new();
            record.encode_dc_field("optional_size", &mut field)?;
            assert_eq!(field, expected);
            assert_dc_roundtrip(&record)?;

            let source = sample_source_record(42).to_dc_mixed()?;
            let revised = source
                .inspect::<SampleFileRecord>()
                .replace_field("optional_size", &record)?;
            assert_eq!(revised.decode::<SampleFileRecord>(&strict)?, record);
        }

        #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
        #[dc(begin = 317, end = 318)]
        struct NestedOptionalRecord {
            #[dc(short = 336)]
            value: Option<Option<u64>>,
        }

        for value in [None, Some(None), Some(Some(42))] {
            let record = NestedOptionalRecord { value };
            let mut expected = DcMstring::new();
            expected.push_char(DcChar::from_short(317));
            expected.push_char(DcChar::from_short(336));
            value.encode_dc_mixed(&mut expected)?;
            expected.push_char(DcChar::from_short(318));
            assert_eq!(record.to_dc_mixed()?, expected);
            assert_eq!(
                expected.decode::<NestedOptionalRecord>(&strict)?,
                record
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_derive_enum_roundtrip() -> Result<()> {
        assert_dc_roundtrip(&SampleKind::Regular)?;
        assert_dc_roundtrip(&SampleKind::Directory)?;
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 401, end = 402)]
    struct SampleShorthandStruct {
        #[dc(336)]
        short_num: u32,
        #[dc(f315)]
        format_str: String,
        #[dc(u01a3)]
        unicode_val: i32,
        #[dc(l1000)]
        long_val: u64,
        #[dc(348)]
        nested_vals: Option<Vec<String>>,
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    enum SampleShorthandEnum {
        #[dc(f315)]
        AppleSingle,
        #[dc(f316)]
        AppleDouble,
        #[dc(405)]
        FinderLabel(u8),
    }

    #[crate::ctb_test]
    fn test_shorthand_syntax_roundtrip() -> Result<()> {
        let sample = SampleShorthandStruct {
            short_num: 42,
            format_str: "format_f315".to_string(),
            unicode_val: -99,
            long_val: 123456789,
            nested_vals: Some(vec!["alpha".to_string(), "beta".to_string()]),
        };
        assert_dc_roundtrip(&sample)?;

        assert_dc_roundtrip(&SampleShorthandEnum::AppleSingle)?;
        assert_dc_roundtrip(&SampleShorthandEnum::AppleDouble)?;
        assert_dc_roundtrip(&SampleShorthandEnum::FinderLabel(7))?;
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    struct SampleRepeatedVecStruct {
        #[dc(346)]
        ips: Vec<std::net::IpAddr>,
        #[dc(519)]
        offsets: Vec<i64>,
    }

    #[crate::ctb_test]
    fn test_repeated_tagged_vec_roundtrip() -> Result<()> {
        let v4: std::net::Ipv4Addr = "192.168.1.1".parse()?;
        let v6: std::net::Ipv6Addr = "fe80::1".parse()?;
        let s = SampleRepeatedVecStruct {
            ips: vec![std::net::IpAddr::V4(v4), std::net::IpAddr::V6(v6)],
            offsets: vec![-100, 200],
        };
        assert_dc_roundtrip(&s)?;

        let empty = SampleRepeatedVecStruct {
            ips: Vec::new(),
            offsets: Vec::new(),
        };
        ensure!(empty.to_dc_mixed()?.decode::<SampleRepeatedVecStruct>(&DcProjectionPolicy::strict()).is_err());
        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
    #[dc(begin = 317, end = 318)]
    struct SampleFlattenedFormatsStruct {
        #[dc(342)]
        name: String,
        #[dc(flatten)]
        formats: Vec<ctb_formats_utilities::FormatId>,
    }

    #[crate::ctb_test]
    fn test_flattened_formats_roundtrip() -> Result<()> {
        let s = SampleFlattenedFormatsStruct {
            name: "test_env".to_string(),
            formats: vec![
                ctb_formats_utilities::FormatId::PwaMobile,
                ctb_formats_utilities::FormatId::Linux,
                ctb_formats_utilities::FormatId::GnuLinux,
            ],
        };
        assert_dc_roundtrip(&s)?;

        let empty = SampleFlattenedFormatsStruct {
            name: "empty_formats".to_string(),
            formats: Vec::new(),
        };
        assert_dc_roundtrip(&empty)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_malachite_natural_and_integer_dc_roundtrip() -> Result<()> {
        use malachite::{Integer, Natural};

        let small_nat = Natural::from(42_u64);
        assert_dc_roundtrip(&small_nat)?;

        let u64_max_nat = Natural::from(u64::MAX);
        assert_dc_roundtrip(&u64_max_nat)?;

        let u128_nat = Natural::from(u128::MAX);
        assert_dc_roundtrip(&u128_nat)?;

        let large_nat = Natural::from(u128::MAX) * Natural::from(u128::MAX);
        assert_dc_roundtrip(&large_nat)?;

        let pos_int = Integer::from(123_456_789_i64);
        assert_dc_roundtrip(&pos_int)?;

        let neg_int = Integer::from(-987_654_321_i64);
        assert_dc_roundtrip(&neg_int)?;

        let large_neg_int = -Integer::from(u128::MAX);
        assert_dc_roundtrip(&large_neg_int)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_vec_dc_mixed_roundtrip_with_separator() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let items = vec![10u32, 20u32, 30u32];
        let mut mst = DcMstring::new();
        items.encode_dc_mixed(&mut mst)?;

        // Verify tokens: DC_BEGIN_LIST, 275, 10, DC_LIST_ELEMENT_SEPARATOR, 20, DC_LIST_ELEMENT_SEPARATOR, 30, DC_END_LIST
        crate::validate_dc_mixed_strict(&mst)?;

        let decoded = mst.decode::<Vec<u32>>(&strict)?;
        assert_eq!(decoded, items);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_vec_optional_length_header() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let forgiving = DcProjectionPolicy::forgiving();
        let mut mst = DcMstring::new();
        mst.push_char(DC_BEGIN_LIST);
        2usize.encode_dc_mixed(&mut mst)?;
        mst.push_char(DcChar::from_short(275));
        10u32.encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_LIST_ELEMENT_SEPARATOR);
        20u32.encode_dc_mixed(&mut mst)?;
        mst.push_char(DC_END_LIST);

        assert_eq!(mst.decode::<Vec<u32>>(&strict)?, vec![10, 20]);

        // Mismatched length header errors in strict mode, succeeds in forgiving mode
        let mut mismatch = DcMstring::new();
        mismatch.push_char(DC_BEGIN_LIST);
        5usize.encode_dc_mixed(&mut mismatch)?;
        mismatch.push_char(DcChar::from_short(275));
        10u32.encode_dc_mixed(&mut mismatch)?;
        mismatch.push_char(DC_END_LIST);
        mismatch.decode::<Vec<u32>>(&strict).unwrap_err();
        assert_eq!(mismatch.decode::<Vec<u32>>(&forgiving)?, vec![10]);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_literal_string_escape_255_roundtrip() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let mut mst = DcMstring::new();
        mst.push_char(DcChar::from_short(260));
        mst.push_char(DcChar::from_short(262));
        mst.push_char(DcChar::from_short(264));
        mst.push_char(DcChar::from_short(263));
        mst.push_char(DcChar::from_char('A'));
        mst.push_char(DcChar::from_short(255));
        mst.push_char(DcChar::from_char('B'));
        mst.push_char(DcChar::from_short(261));
        assert_eq!(mst.decode::<String>(&strict)?, "AB");
        Ok(())
    }

    #[crate::ctb_test]
    fn test_tuple_and_vec_transparent_and_format_unwrapping() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let pair = (-12_i16, 42_i16);
        assert_dc_roundtrip(&pair)?;
        assert_dc_document_roundtrip(&pair)?;

        // Wrap pair in DC_EQUIVALENT_REPRESENTATIONS (397) and DC_BEGIN_FORMAT_REPRESENTATION (511)
        let fmt = format_dc_char(FormatId::QuickDrawPoint)?;
        let mut wrapped_pair = DcMstring::new();
        wrapped_pair.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        wrapped_pair.push_char(DC_BEGIN_LIST);
        wrapped_pair.push_char(DC_TYPE_ANY);
        encode_format_representation(
            &[-12_i16, 42_i16],
            fmt,
            &mut wrapped_pair,
            &SharedValueContext::default(),
        )?;
        wrapped_pair.push_char(DC_END_LIST);
        assert_eq!(wrapped_pair.decode::<(i16, i16)>(&strict)?, pair);

        // Wrap a typed list in equivalent and optional representations.
        let list = vec![10_i16, 20];
        let mut wrapped_vec = DcMstring::new();
        wrapped_vec.push_char(DC_EQUIVALENT_REPRESENTATIONS);
        wrapped_vec.push_char(DC_BEGIN_LIST);
        wrapped_vec.push_char(DC_TYPE_ANY);
        wrapped_vec.push_char(DC_OPTIONAL_PRESENT);
        list.encode_dc_mixed(&mut wrapped_vec)?;
        wrapped_vec.push_char(DC_END_LIST);
        assert_eq!(wrapped_vec.decode::<Vec<i16>>(&strict)?, list);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_n_ary_tuple_strict_roundtrips_and_pair_compat() -> Result<()> {
        use super::{
            DC_BEGIN_KV_PAIR, DC_BEGIN_TUPLE, DC_BEGIN_TYPE_DEF,
            DC_END_KV_PAIR, DC_END_TUPLE, DC_END_TYPE_DEF,
            DC_LIST_ELEMENT_SEPARATOR, DC_TYPE_ANY, DcMixedEncode,
            assert_dc_document_roundtrip,
        };
        use crate::DcMstring;

        assert_dc_document_roundtrip(&())?;
        assert_dc_document_roundtrip(&(42_u32,))?;
        assert_dc_document_roundtrip(&("alpha".to_owned(), -7_i64, true))?;
        assert_dc_document_roundtrip(&(
            1_u8,
            (20_u16, "nested".to_owned(), false),
            vec![3_u64, 4_u64],
            (),
        ))?;

        // 2-tuples continue encoding via `Dc 514`..`Dc 515`, while decoding also accepts `Dc 2215`..`Dc 2216`.
        let mut pair_mstr = DcMstring::new();
        (10_u32, "ten".to_owned()).encode_dc_mixed(&mut pair_mstr)?;
        let pair_dc = pair_mstr.to_dc_string()?;
        assert_eq!(pair_dc.chars().next(), Some(DC_BEGIN_KV_PAIR));
        assert_eq!(pair_dc.chars().last(), Some(DC_END_KV_PAIR));
        assert_dc_document_roundtrip(&(10_u32, "ten".to_owned()))?;

        let mut tuple2_doc = DcMstring::new();
        tuple2_doc.push_char(DC_BEGIN_TUPLE);
        2_u64.encode_dc_mixed(&mut tuple2_doc)?;
        for _ in 0..2 {
            tuple2_doc.push_char(DC_BEGIN_TYPE_DEF);
            tuple2_doc.push_char(DC_TYPE_ANY);
            tuple2_doc.push_char(DC_END_TYPE_DEF);
        }
        99_u32.encode_dc_mixed(&mut tuple2_doc)?;
        tuple2_doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        "ninety-nine".encode_dc_mixed(&mut tuple2_doc)?;
        tuple2_doc.push_char(DC_END_TUPLE);
        crate::validate_dc_mixed_strict(&tuple2_doc)?;
        let strict = crate::DcProjectionPolicy::strict();
        let decoded_pair = tuple2_doc.decode::<(u32, String)>(&strict)?;
        assert_eq!(decoded_pair, (99_u32, "ninety-nine".to_owned()));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_atom_dc_char_strict_roundtrips_for_system_short_and_meta_dcs()
    -> Result<()> {
        use super::assert_dc_document_roundtrip;
        use crate::dc::{
            DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM, DC_HOST_FILESYSTEM_OPERATION,
            DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_START_ENCAPSULATION_BINARY,
        };
        use crate::{DcChar, global_graph_layout};

        let samples = [
            DcChar::from_char('Z'),
            DcChar::from_u128(
                global_graph_layout::SYSTEM_REGION_START + 105_000,
            ),
            DcChar::from_u128(crate::FormatId::U64.dc_id().unwrap()),
            DcChar::from_short(641),
            DC_HOST_FILESYSTEM_OPERATION,
            DC_START_ENCAPSULATION_BINARY,
            DC_ESCAPE,
            DC_EVALUATE_VALUE_AS_ATOM,
            DC_QUOTE_FOLLOWING_DC_AS_ATOM,
        ];
        for sample in samples {
            assert_dc_document_roundtrip(&sample)?;
        }
        assert_dc_document_roundtrip(&samples.to_vec())?;
        Ok(())
    }
}
