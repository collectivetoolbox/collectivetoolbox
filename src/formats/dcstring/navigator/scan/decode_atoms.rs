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

//! Binary arena node parsing and cursor-based literal, identifier, and number decoders.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> DcDocumentNavigator<'a> {
    pub(crate) fn parse_binary_arena_node(
        &mut self,
        span: DcByteSpan,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<DcSyntaxKind<'a>> {
        match &mut self.backend {
            NavBackend::MemoryMstr(mstr) => {
                let range = span.to_usize_range()?;
                let slice = mstr
                    .as_bytes()
                    .get(range)
                    .context("Binary node span out of bounds")?;
                let mut chunks = crate::dc_mixed::DcMixedChunks { slice };
                let Some(chunk) = chunks.next() else {
                    return Self::parse_textual_binary_arena_node(
                        DcStr::from_bytes(slice)?,
                        policy,
                        resolver,
                    );
                };
                match chunk {
                    crate::DcMixedChunk::Binary { data, .. } => {
                        Ok(DcSyntaxKind::Binary {
                            data_type: None,
                            checksum_format: None,
                            payload: BinaryPayloadRef::Borrowed(data),
                        })
                    }
                    crate::DcMixedChunk::BinaryWithMetadata {
                        data,
                        metadata,
                    } => {
                        let parsed = crate::encapsulation::parse_metadata_with_policy_and_resolver(metadata, policy, resolver)?;
                        let dt = parsed.data_type.map(DcStr::to_owned);
                        let cf =
                            parsed.data_type.and_then(|d| d.chars().next());
                        Ok(DcSyntaxKind::Binary {
                            data_type: dt,
                            checksum_format: cf,
                            payload: BinaryPayloadRef::Borrowed(data),
                        })
                    }
                    crate::DcMixedChunk::Text(txt) => {
                        Self::parse_textual_binary_arena_node(
                            txt, policy, resolver,
                        )
                    }
                }
            }
            NavBackend::MemoryText(text) => {
                let range = span.to_usize_range()?;
                let sub = text
                    .get(range)
                    .context("Binary node span out of bounds in DcStr")?;
                Self::parse_textual_binary_arena_node(sub, policy, resolver)
            }
            NavBackend::SeekableFile { .. } => {
                let (_, info) =
                    self.scan_binary_at(span.start, policy, resolver)?;
                let DcFrameHeaderInfo::Binary {
                    data_type,
                    payload_span: Some(pspan),
                    payload_len,
                    checksum,
                } = info
                else {
                    bail!("Expected binary header info at span {span:?}");
                };
                let checksum_format =
                    data_type.as_ref().and_then(|d| d.chars().next());
                if let Some(checksum) = &checksum
                    && !self.verify_checksum_over_span(pspan, checksum)?
                {
                    self.syntax_issue(
                        policy,
                        span.start,
                        "Encapsulation checksum mismatch".to_owned(),
                    )?;
                }
                let payload = if payload_len <= INLINE_BINARY_THRESHOLD {
                    let bytes = self.read_span_bytes(pspan)?.into_owned();
                    BinaryPayloadRef::Inline(bytes)
                } else {
                    BinaryPayloadRef::FileSpan {
                        file_offset: pspan.start,
                        len: payload_len,
                        checksum,
                        checksum_action: policy.syntax_error,
                    }
                };
                Ok(DcSyntaxKind::Binary {
                    data_type,
                    checksum_format,
                    payload,
                })
            }
        }
    }

    pub(crate) fn decode_literal_from_cursor(
        &mut self,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<(Vec<DcChar>, DcMstring)> {
        let Some(first) = self.pop_next_token()? else {
            bail!("Empty literal span");
        };
        ensure!(
            first.fills_role_with(DcRole::BeginLiteral, resolver),
            "Expected literal opener (Dc 260), found {first}"
        );
        let mut type_header = Vec::new();
        if self.peek_next_token()?.is_some_and(|ch| {
            ch.fills_role_with(DcRole::BeginTypeDef, resolver)
        }) {
            let _ = self.pop_next_token()?;
            let mut depth = 1usize;
            while let Some(tch) = self.pop_next_token()? {
                if tch.fills_role_with(DcRole::BeginTypeDef, resolver) {
                    depth = depth.saturating_add(1);
                } else if tch.fills_role_with(DcRole::EndTypeDef, resolver) {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        break;
                    }
                }
                type_header.push(tch);
            }
        }
        let mut decoded = DcMstring::new();
        loop {
            let not_spliced = !self.has_spliced_tokens();
            let token_start = self.cursor;
            let Some(mut ch) = self.pop_next_token()? else {
                break;
            };
            if ch.fills_role_with(DcRole::EndLiteral, resolver) {
                break;
            }
            if ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver) {
                if let Some(quoted) = self.pop_next_token()? {
                    ch = quoted;
                    if ch.fills_role_with(DcRole::Escape, resolver) {
                        if let Some(escaped) = self.pop_next_token()? {
                            ch = escaped;
                        } else {
                            self.syntax_issue(
                                policy,
                                self.cursor,
                                format!(
                                    "Dangling escape Dc 255 after Dc 2239 in literal at offset {}",
                                    self.cursor
                                ),
                            )?;
                            break;
                        }
                    }
                    decoded.push_char(ch);
                    continue;
                }
                self.syntax_issue(
                    policy,
                    self.cursor,
                    format!(
                        "Dangling Dc 2239 in literal at offset {}",
                        self.cursor
                    ),
                )?;
                break;
            }
            if ch.fills_role_with(DcRole::Escape, resolver) {
                if let Some(escaped) = self.pop_next_token()? {
                    ch = escaped;
                } else {
                    self.syntax_issue(
                        policy,
                        self.cursor,
                        format!(
                            "Dangling escape Dc 255 in literal at offset {}",
                            self.cursor
                        ),
                    )?;
                    break;
                }
                decoded.push_char(ch);
                continue;
            }
            if not_spliced
                && ch.fills_role_with(DcRole::StartEncapsulationBinary, resolver)
                && let Some((
                    after_bin,
                    DcFrameHeaderInfo::Binary {
                        data_type,
                        payload_span: Some(pspan),
                        checksum,
                        ..
                    },
                )) = self.try_scan_raw_binary_at(token_start, policy, resolver)?
            {
                if let Some(ref csum) = checksum
                    && !self.verify_checksum_over_span(pspan, csum)?
                {
                    self.syntax_issue(
                        policy,
                        token_start,
                        "Encapsulation checksum mismatch".to_owned(),
                    )?;
                }
                let raw_bytes = self.read_span_bytes(pspan)?.into_owned();
                if let Some(ref dt) = data_type {
                    decoded.writer().push_binary_with_metadata(&raw_bytes, dt)?;
                } else if let Some(ref csum) = checksum
                    && csum.algorithm == SupportedHashFormat::Sha256
                    && let Ok(sha) =
                        <[u8; 32]>::try_from(csum.expected_digest.as_slice())
                {
                    let mut reader = raw_bytes.as_slice();
                    decoded.writer().push_binary_from_reader(
                        &mut reader,
                        u64::try_from(raw_bytes.len())?,
                        Some(sha),
                    )?;
                } else {
                    let mut reader = raw_bytes.as_slice();
                    decoded.writer().push_binary_from_reader(
                        &mut reader,
                        u64::try_from(raw_bytes.len())?,
                        None,
                    )?;
                }
                self.cursor = after_bin;
                continue;
            }
            decoded.push_char(ch);
        }
        Ok((type_header, decoded))
    }

    fn with_span_cursor<R>(
        &mut self,
        span: DcByteSpan,
        f: impl FnOnce(&mut Self) -> Result<R>,
    ) -> Result<R> {
        let saved = self.save_checkpoint();
        let saved_span = self.active_span;
        self.cursor = span.start;
        self.active_span = span;
        self.spliced_head = self.spliced_end;
        let res = f(self);
        self.active_span = saved_span;
        self.restore_checkpoint(saved);
        res
    }

    fn with_stub_cursor<R>(
        &mut self,
        stub: &crate::navigator::DcFrameStub,
        f: impl FnOnce(&mut Self) -> Result<R>,
    ) -> Result<R> {
        if let DcFrameHeaderInfo::SplicedTokens(tokens) = &stub.header_info {
            let saved = self.save_checkpoint();
            let saved_span = self.active_span;
            let start_idx = self.spliced_buf.len();
            self.spliced_buf.extend_from_slice(tokens);
            self.spliced_head = start_idx;
            self.spliced_end = self.spliced_buf.len();
            let res = f(self);
            self.spliced_buf.truncate(start_idx);
            self.active_span = saved_span;
            self.restore_checkpoint(saved);
            res
        } else {
            self.with_span_cursor(stub.outer_span, f)
        }
    }

    pub(crate) fn decode_literal_stub_with_resolver(
        &mut self,
        stub: &crate::navigator::DcFrameStub,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<(Vec<DcChar>, DcMstring)> {
        self.with_stub_cursor(stub, |nav| {
            nav.decode_literal_from_cursor(policy, resolver)
        })
    }

    pub(crate) fn decode_identifier_stub_with_resolver(
        &mut self,
        stub: &crate::navigator::DcFrameStub,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<DcMstring> {
        self.with_stub_cursor(stub, |nav| {
            nav.decode_identifier_from_cursor(policy, resolver)
        })
    }

    pub(super) fn decode_identifier_from_cursor(
        &mut self,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<DcMstring> {
        let Some(first) = self.pop_next_token()? else {
            bail!("Empty identifier span");
        };
        ensure!(
            first.fills_role_with(DcRole::BeginIdentifier, resolver),
            "Expected identifier opener (Dc 270), found {first}"
        );
        // Reason for fallback: opener defaults to CharTarget::Dc(270) and closer defaults to DC_END_IDENTIFIER.
        let closer = CharTarget::from_u128(first.to_u128())
            .and_then(|t| resolver.closer_for_opener(&t))
            .map_or(
                ctb_formats_dcdata::dc::DC_END_IDENTIFIER,
                DcChar::from_u128,
            );
        let mut type_ctx = SyntaxEvalContext::new(resolver, None);
        type_ctx.policy.clone_from(policy);
        let before_type = self.save_checkpoint();
        // Reason for fallback: speculative leading-type evaluation failure restores checkpoint.
        if self
            .try_consume_optional_leading_type(closer, &mut type_ctx)
            .unwrap_or(None)
            .is_none()
            || type_ctx.has_errors
            || self.peek_next_token()?.is_none_or(|ch| {
                ch.fills_role_with(DcRole::EndIdentifier, resolver)
            })
        {
            self.restore_checkpoint(before_type);
        }
        let mut name = DcMstring::new();
        while let Some(mut ch) = self.pop_next_token()? {
            if ch.fills_role_with(DcRole::EndIdentifier, resolver) {
                break;
            }
            if ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver) {
                if let Some(quoted) = self.pop_next_token()? {
                    ch = quoted;
                    if ch.fills_role_with(DcRole::Escape, resolver) {
                        if let Some(escaped) = self.pop_next_token()? {
                            ch = escaped;
                        } else {
                            self.syntax_issue(
                                policy,
                                self.cursor,
                                format!(
                                    "Dangling escape Dc 255 after Dc 2239 in identifier at offset {}",
                                    self.cursor
                                ),
                            )?;
                            break;
                        }
                    }
                    name.push_char(ch);
                    continue;
                }
                self.syntax_issue(
                    policy,
                    self.cursor,
                    format!(
                        "Dangling Dc 2239 in identifier at offset {}",
                        self.cursor
                    ),
                )?;
                break;
            }
            if ch.fills_role_with(DcRole::Escape, resolver) {
                if let Some(escaped) = self.pop_next_token()? {
                    ch = escaped;
                } else {
                    self.syntax_issue(
                        policy,
                        self.cursor,
                        format!(
                            "Dangling escape Dc 255 in identifier at offset {}",
                            self.cursor
                        ),
                    )?;
                    break;
                }
            }
            name.push_char(ch);
        }
        Ok(name)
    }

    pub(crate) fn decode_identifier_span_with_resolver(
        &mut self,
        span: DcByteSpan,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<DcMstring> {
        self.with_span_cursor(span, |nav| {
            nav.decode_identifier_from_cursor(policy, resolver)
        })
    }

    pub(super) fn decode_number_from_cursor(
        &mut self,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<(DcChar, Vec<DcChar>)> {
        let Some(first) = self.pop_next_token()? else {
            bail!("Empty number span");
        };
        ensure!(
            first.fills_role_with(DcRole::BeginNumber, resolver),
            "Expected number opener (Dc 6), found {first}"
        );
        let Some(format) = self.pop_next_token()? else {
            bail!("Truncated number format");
        };
        if format.fills_role_with(DcRole::EndNumber, resolver) {
            return Ok((DC_INTEGER, Vec::new()));
        }
        let mut digits = Vec::new();
        while let Some(ch) = self.pop_next_token()? {
            if ch.fills_role_with(DcRole::EndNumber, resolver) {
                break;
            }
            digits.push(ch);
        }
        Ok((format, digits))
    }

    pub(crate) fn decode_number_stub_with_resolver(
        &mut self,
        stub: &crate::navigator::DcFrameStub,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<(DcChar, Vec<DcChar>)> {
        self.with_stub_cursor(stub, |nav| {
            nav.decode_number_from_cursor(resolver)
        })
    }

    pub(super) fn decode_number_span_with_resolver(
        &mut self,
        span: DcByteSpan,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<(DcChar, Vec<DcChar>)> {
        self.with_span_cursor(span, |nav| {
            nav.decode_number_from_cursor(resolver)
        })
    }

    /// Reads all raw token global IDs within `span` (preserving escape tokens).
    ///
    /// # Errors
    /// Returns an error if `span` falls on an invalid DcTF or binary boundary.
    pub fn read_tokens_in_span(
        &mut self,
        span: DcByteSpan,
    ) -> Result<Vec<u128>> {
        let saved_span = self.active_span;
        self.active_span = span;
        let mut offset = span.start;
        let mut tokens = Vec::new();
        while offset < span.end {
            let Some((ch, next_off)) = self.read_token_or_binary_at(offset)?
            else {
                break;
            };
            tokens.push(ch.to_u128());
            offset = next_off;
        }
        self.active_span = saved_span;
        Ok(tokens)
    }

    /// Peeks the next token from the spliced slice cursor (if non-empty) or from the
    /// byte-backed stream at `self.cursor`.
    pub(crate) fn peek_next_token(&mut self) -> Result<Option<DcChar>> {
        if let Some(ch) = self.peek_spliced_token() {
            return Ok(Some(ch));
        }
        Ok(self.read_token_or_binary_at(self.cursor)?.map(|(ch, _)| ch))
    }

    /// Consumes and returns the next token from the spliced slice cursor (if non-empty)
    /// or from the byte-backed stream at `self.cursor`, advancing `self.cursor`.
    pub(crate) fn pop_next_token(&mut self) -> Result<Option<DcChar>> {
        if let Some(ch) = self.pop_spliced_token() {
            return Ok(Some(ch));
        }
        let Some((ch, next_off)) = self.read_token_or_binary_at(self.cursor)?
        else {
            return Ok(None);
        };
        self.cursor = next_off;
        Ok(Some(ch))
    }

    /// Returns up to `max_tokens` tokens consumed since `checkpoint`, without
    /// scanning into trailing raw binary sections of an opaque container.
    pub(crate) fn consumed_prefix_tokens_since(
        &mut self,
        checkpoint: &NavigatorCheckpoint,
        max_tokens: usize,
    ) -> Result<Vec<DcChar>> {
        let mut out = Vec::with_capacity(max_tokens);
        if max_tokens == 0 {
            return Ok(out);
        }
        let spliced_consumed =
            checkpoint.spliced_len().saturating_sub(self.spliced_len());
        if let Some(slice) = self
            .spliced_buf
            .get(checkpoint.spliced_head..checkpoint.spliced_end)
        {
            out.extend(
                slice
                    .iter()
                    .take(spliced_consumed.min(max_tokens))
                    .copied(),
            );
        }
        if out.len() < max_tokens && self.cursor > checkpoint.cursor {
            let saved_span = self.active_span;
            self.active_span =
                DcByteSpan::new(checkpoint.cursor, self.cursor);
            let mut offset = checkpoint.cursor;
            while out.len() < max_tokens && offset < self.cursor {
                let Some((ch, next_off)) =
                    self.read_token_or_binary_at(offset)?
                else {
                    break;
                };
                out.push(ch);
                offset = next_off;
            }
            self.active_span = saved_span;
        }
        Ok(out)
    }

    /// Returns all tokens consumed between `checkpoint` and the navigator's current state.
    pub(crate) fn consumed_tokens_since(
        &mut self,
        checkpoint: &NavigatorCheckpoint,
    ) -> Result<Vec<DcChar>> {
        let mut out = Vec::new();
        let spliced_consumed =
            checkpoint.spliced_len().saturating_sub(self.spliced_len());
        if let Some(slice) = self
            .spliced_buf
            .get(checkpoint.spliced_head..checkpoint.spliced_end)
        {
            out.extend(slice.iter().take(spliced_consumed).copied());
        }
        if self.cursor > checkpoint.cursor {
            let raw = self.read_tokens_in_span(DcByteSpan::new(
                checkpoint.cursor,
                self.cursor,
            ))?;
            out.extend(raw.into_iter().map(DcChar::from_u128));
        }
        Ok(out)
    }
}

#[expect(
    clippy::expect_used,
    reason = "encode_dctf_buf returns 1..=23, which is provably within u64::MAX"
)]
pub(crate) fn dc_char_dctf_len(ch: DcChar) -> u64 {
    let mut buf = [0_u8; 32];
    let len = encode_dctf_buf(&mut buf, ch.to_u128());
    u64::try_from(len).expect("DcTF encoded length fits in u64")
}

impl DcDocumentNavigator<'_> {
    /// Returns the `DcMixed` framing version of the underlying stream.
    #[must_use]
    pub const fn dcmm_version(&self) -> crate::DcmmVersion {
        match self.backend {
            NavBackend::SeekableFile { dcmm_version, .. } => dcmm_version,
            NavBackend::MemoryMstr(_) | NavBackend::MemoryText(_) => {
                crate::DcmmVersion::V3
            }
        }
    }

    /// Returns true if the navigator is backed by a `DcMixed1` (`DcUtf`) file.
    #[must_use]
    pub const fn is_v1_encoding(&self) -> bool {
        matches!(
            self.backend,
            NavBackend::SeekableFile {
                dcmm_version: crate::DcmmVersion::V1,
                ..
            }
        )
    }

    /// Returns the encoded byte length of `ch` in the underlying stream's Dc encoding
    /// (`DcUtf` for `DcMixed1`, `DcTF` for `DcMixed2` and in-memory buffers).
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "encoded DcChar length is 1..=24, which is provably within u64::MAX"
    )]
    pub fn char_encoded_len(&self, ch: DcChar) -> u64 {
        let mut buf = [0_u8; 32];
        let len = if self.is_v1_encoding() {
            ctb_formats_dctf::encode_utf_8e_128_buf(&mut buf, ch.to_u128())
        } else {
            encode_dctf_buf(&mut buf, ch.to_u128())
        };
        u64::try_from(len).expect("encoded DcChar length fits in u64")
    }
}
