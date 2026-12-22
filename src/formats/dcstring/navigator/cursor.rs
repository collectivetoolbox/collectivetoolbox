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

//! Spliced token queue, seekable `.dcmm` file constructors, frame entry/exit, and span readers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> DcDocumentNavigator<'a> {
    /// Returns the current stream byte offset.
    #[must_use]
    pub fn cursor(&self) -> u64 {
        self.cursor
    }

    pub(super) const fn has_spliced_tokens(&self) -> bool {
        self.spliced_head < self.spliced_end
    }

    pub(super) const fn spliced_len(&self) -> usize {
        self.spliced_end.saturating_sub(self.spliced_head)
    }

    pub(super) fn peek_spliced_token(&self) -> Option<DcChar> {
        if self.spliced_head < self.spliced_end {
            self.spliced_buf.get(self.spliced_head).copied()
        } else {
            None
        }
    }

    pub(super) fn pop_spliced_token(&mut self) -> Option<DcChar> {
        if self.spliced_head < self.spliced_end {
            let tok = self.spliced_buf.get(self.spliced_head).copied();
            self.spliced_head = self.spliced_head.saturating_add(1);
            tok
        } else {
            None
        }
    }

    pub(super) fn clear_spliced_tokens(&mut self) {
        self.spliced_head = self.spliced_end;
    }

    fn next_token_or_splice(
        &mut self,
    ) -> Result<Option<(DcChar, Option<u64>)>> {
        if let Some(ch) = self.peek_spliced_token() {
            return Ok(Some((ch, None)));
        }
        if self.level_stack.is_empty()
            && self.cursor == self.active_span.start
            && let Some(policy) = self.configured_policy.clone()
        {
            self.ensure_root_pin_or_fallback(&policy, None)?;
        }
        if self.cursor >= self.active_span.end {
            return Ok(None);
        }
        let Some((ch, next_offset)) =
            self.read_token_or_binary_at(self.cursor)?
        else {
            return Ok(None);
        };
        // Reason for fallback: when no policy was configured on the navigator, token peeking/reading uses forgiving_quiet().
        let active_policy = self
            .configured_policy
            .clone()
            .unwrap_or_else(DcProjectionPolicy::forgiving_quiet);
        let resolver = self.effective_resolver();
        if resolver.is_splice_trigger_token(ch.to_u128()) {
            let evaluator = self.default_expression_evaluator();
            if self.splice_stream_invocation(
                &evaluator,
                &*resolver,
                &active_policy,
            )? {
                if let Some(spliced) = self.peek_spliced_token() {
                    return Ok(Some((spliced, None)));
                }
                return Ok(self
                    .read_token_or_binary_at(self.cursor)?
                    .map(|(next_ch, after_next)| (next_ch, Some(after_next))));
            }
        }
        Ok(Some((ch, Some(next_offset))))
    }

    /// Peeks the next token in the stream without advancing the cursor.
    ///
    /// # Errors
    /// Returns an error if reading from the stream fails.
    pub fn peek_token(&mut self) -> Result<Option<DcChar>> {
        Ok(self.next_token_or_splice()?.map(|(ch, _)| ch))
    }

    /// Consumes and returns the next token from the spliced buffer or backend stream.
    ///
    /// # Errors
    /// Returns an error if reading from the stream fails.
    pub fn read_next_token(&mut self) -> Result<Option<DcChar>> {
        let Some((ch, next_offset)) = self.next_token_or_splice()? else {
            return Ok(None);
        };
        if let Some(offset) = next_offset {
            self.cursor = offset;
        } else {
            let _ = self.pop_spliced_token();
        }
        Ok(Some(ch))
    }

    /// Splices tokens into the navigator's append-only stream buffer.
    pub fn push_spliced_tokens<I: IntoIterator<Item = DcChar>>(
        &mut self,
        tokens: I,
    ) {
        if self.spliced_head >= self.spliced_end {
            let start = self.spliced_buf.len();
            self.spliced_buf.extend(tokens);
            self.spliced_head = start;
            self.spliced_end = self.spliced_buf.len();
        } else if self.spliced_end == self.spliced_buf.len() {
            self.spliced_buf.extend(tokens);
            self.spliced_end = self.spliced_buf.len();
        } else {
            let start = self.spliced_buf.len();
            if let Some(existing) = self
                .spliced_buf
                .get(self.spliced_head..self.spliced_end)
                .map(<[DcChar]>::to_vec)
            {
                self.spliced_buf.extend(existing);
            }
            self.spliced_buf.extend(tokens);
            self.spliced_head = start;
            self.spliced_end = self.spliced_buf.len();
        }
    }

    /// Returns the active slice of spliced tokens remaining to be consumed.
    #[must_use]
    pub fn spliced_tokens(&self) -> &[DcChar] {
        // Reason for fallback: empty or out-of-bounds slice indices yield an empty slice.
        self.spliced_buf
            .get(self.spliced_head..self.spliced_end)
            .unwrap_or(&[])
    }

    /// Evaluates a stream-splicing invocation at the current cursor via `evaluator`,
    /// advances the cursor past the call, and pushes emitted tokens into `spliced_tokens`.
    pub fn splice_stream_invocation(
        &mut self,
        evaluator: &dyn DcExpressionEvaluator,
        resolver: &dyn SyntaxRuleResolver,
        _policy: &DcProjectionPolicy,
    ) -> Result<bool> {
        if self.has_spliced_tokens() {
            return Ok(false);
        }
        let start_offset = self.cursor;
        if let Some((end_offset, cached_tokens)) =
            self.scan_cache.spliced_spans.get(&start_offset).cloned()
        {
            if end_offset <= self.active_span.end {
                self.cursor = end_offset;
                self.push_spliced_tokens(cached_tokens);
                return Ok(true);
            }
        }
        let Some((ch, _)) = self.read_token_or_binary_at(start_offset)? else {
            return Ok(false);
        };
        if !resolver.is_splice_trigger_token(ch.to_u128()) {
            return Ok(false);
        }
        let Some(end_offset) = self.scan_splice_invocation_at(
            start_offset,
            &DcProjectionPolicy::forgiving_quiet(),
            resolver,
        )?
        else {
            return Ok(false);
        };
        let call_tokens = self
            .read_tokens_in_span(DcByteSpan::new(start_offset, end_offset))?;
        let call_dcs: Vec<DcChar> =
            call_tokens.into_iter().map(DcChar::from_u128).collect();
        if let Some(spliced) =
            evaluator.eval_stream_splice(&call_dcs, resolver)?
        {
            if self.scan_cache.spliced_spans.len() >= MAX_NAV_CACHE_ENTRIES {
                self.scan_cache.spliced_spans.clear();
            }
            self.scan_cache
                .spliced_spans
                .insert(start_offset, (end_offset, spliced.clone()));
            self.cursor = end_offset;
            self.push_spliced_tokens(spliced);
            return Ok(true);
        }
        Ok(false)
    }

    /// Saves the current cursor and spliced token slice state into a zero-copy checkpoint.
    #[must_use]
    pub const fn save_checkpoint(&self) -> NavigatorCheckpoint {
        NavigatorCheckpoint {
            cursor: self.cursor,
            active_span: self.active_span,
            spliced_head: self.spliced_head,
            spliced_end: self.spliced_end,
        }
    }

    /// Restores a previously saved checkpoint in O(1) without heap allocation.
    pub const fn restore_checkpoint(
        &mut self,
        checkpoint: NavigatorCheckpoint,
    ) {
        self.cursor = checkpoint.cursor;
        self.active_span = checkpoint.active_span;
        self.spliced_head = checkpoint.spliced_head;
        self.spliced_end = checkpoint.spliced_end;
    }

    /// Creates a streaming and seeking navigator over an on-disk `.dcmm` file
    /// starting at `base_offset` (e.g. `0` for a standalone `.dcmm` file, or `8`
    /// for a `.cscjournal` after its 8-byte journal magic).
    ///
    /// Validates the 21-byte `.dcmm` magic/UUID header once at `base_offset`
    /// without reading the rest of the file into memory.
    pub fn from_dcmm_file(file: File, base_offset: u64) -> Result<Self> {
        Self::from_dcmm_file_with_kernel_version(
            file,
            base_offset,
            BootstrapKernelVersion::CURRENT,
        )
    }

    /// Creates a streaming and seeking navigator over an on-disk `.dcmm` file
    /// starting at `base_offset`, installing `kernel_version` before any leading
    /// header/pin inspection (`Dc 641`) or token decoding occurs.
    pub fn from_dcmm_file_with_kernel_version(
        mut file: File,
        base_offset: u64,
        kernel_version: BootstrapKernelVersion,
    ) -> Result<Self> {
        let file_len =
            file.metadata().context("Failed to stat .dcmm file")?.len();
        let header_end = base_offset
            .checked_add(u64::try_from(DCMM_HEADER_LEN)?)
            .context("dcmm base_offset overflow")?;
        ensure!(
            file_len >= header_end,
            "File is too short ({file_len} bytes) to contain a valid 21-byte DcMixed header at offset {base_offset}"
        );
        file.seek(SeekFrom::Start(base_offset))
            .context("Failed to seek to DcMixed header")?;
        // Reason for fallback: files exceeding usize::MAX on 32-bit hosts clamp to the 64 KiB reader buffer cap.
        let buf_cap = usize::try_from(file_len.saturating_sub(base_offset))
            .unwrap_or(65_536)
            .clamp(512, 65_536);
        let mut reader = BufReader::with_capacity(buf_cap, file);
        let mut header = [0_u8; DCMM_HEADER_LEN];
        reader
            .read_exact(&mut header)
            .context("Failed to read DcMixed header")?;
        let dcmm_version = if header.get(..5) != Some(DCMM_MAGIC.as_slice()) {
            bail!("Invalid DcMixed (.dcmm) header magic");
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V3.as_slice()) {
            crate::DcmmVersion::V3
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V2.as_slice()) {
            crate::DcmmVersion::V2
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V1.as_slice()) {
            crate::DcmmVersion::V1
        } else {
            bail!("Invalid DcMixed (.dcmm) header UUID");
        };
        let mut nav = Self {
            backend: NavBackend::SeekableFile {
                reader,
                reader_pos: Some(header_end),
                base_offset,
                end_offset: file_len,
                dcmm_version,
            },
            cursor: header_end,
            active_span: DcByteSpan::new(header_end, file_len),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: None,
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.detect_leading_document_most_recent();
        Ok(nav)
    }

    /// Validates an explicit bootstrap kernel version number (`1` for `V1`) and creates
    /// a navigator over an on-disk `.dcmm` file starting at `base_offset` with that version
    /// active before any pin detection or token decoding runs.
    ///
    /// # Errors
    /// Returns an error immediately if `version` is not a supported bootstrap kernel version
    /// or if the `.dcmm` file header is invalid.
    pub fn try_from_dcmm_file_with_kernel_version_number(
        file: File,
        base_offset: u64,
        version: u32,
    ) -> Result<Self> {
        let selected = BootstrapKernelVersion::try_from_u32(version)?;
        Self::from_dcmm_file_with_kernel_version(file, base_offset, selected)
    }

    /// Creates a streaming and seeking navigator over an on-disk `.dcmm` file
    /// starting at `base_offset` using `policy.kernel_version` and
    /// `policy.unpinned_fallback_most_recent_node_id` before any leading header/pin
    /// inspection (`Dc 641`) or token decoding occurs.
    pub fn from_dcmm_file_with_policy(
        mut file: File,
        base_offset: u64,
        policy: &DcProjectionPolicy,
    ) -> Result<Self> {
        let file_len =
            file.metadata().context("Failed to stat .dcmm file")?.len();
        let header_end = base_offset
            .checked_add(u64::try_from(DCMM_HEADER_LEN)?)
            .context("dcmm base_offset overflow")?;
        ensure!(
            file_len >= header_end,
            "File is too short ({file_len} bytes) to contain a valid 21-byte DcMixed header at offset {base_offset}"
        );
        file.seek(SeekFrom::Start(base_offset))
            .context("Failed to seek to DcMixed header")?;
        // Reason for fallback: files exceeding usize::MAX on 32-bit hosts clamp to the 64 KiB reader buffer cap.
        let buf_cap = usize::try_from(file_len.saturating_sub(base_offset))
            .unwrap_or(65_536)
            .clamp(512, 65_536);
        let mut reader = BufReader::with_capacity(buf_cap, file);
        let mut header = [0_u8; DCMM_HEADER_LEN];
        reader
            .read_exact(&mut header)
            .context("Failed to read DcMixed header")?;
        let dcmm_version = if header.get(..5) != Some(DCMM_MAGIC.as_slice()) {
            bail!("Invalid DcMixed (.dcmm) header magic");
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V3.as_slice()) {
            crate::DcmmVersion::V3
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V2.as_slice()) {
            crate::DcmmVersion::V2
        } else if header.get(5..21) == Some(crate::DCMM_UUID_V1.as_slice()) {
            crate::DcmmVersion::V1
        } else {
            bail!("Invalid DcMixed (.dcmm) header UUID");
        };
        let mut nav = Self {
            backend: NavBackend::SeekableFile {
                reader,
                reader_pos: Some(header_end),
                base_offset,
                end_offset: file_len,
                dcmm_version,
            },
            cursor: header_end,
            active_span: DcByteSpan::new(header_end, file_len),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version: policy.kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: Some(policy.clone()),
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.init_root_pin_with_policy(policy);
        Ok(nav)
    }

    /// Returns the current byte offset of the navigator cursor.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.cursor
    }

    /// Returns the active level's byte span bounds.
    #[must_use]
    pub const fn active_span(&self) -> DcByteSpan {
        self.active_span
    }

    /// Returns the current nesting depth (0 at document root).
    #[must_use]
    pub fn depth(&self) -> usize {
        self.level_stack.len()
    }

    /// Seeks the cursor to an arbitrary byte offset within the active level span.
    pub fn seek_to_offset(&mut self, offset: u64) -> Result<()> {
        ensure!(
            offset >= self.active_span.start && offset <= self.active_span.end,
            "Seek offset {offset} is outside active level span {:?}",
            self.active_span
        );
        self.cursor = offset;
        if let NavBackend::SeekableFile {
            reader, reader_pos, ..
        } = &mut self.backend
        {
            seek_buffered_file(reader, reader_pos, offset)?;
        }
        Ok(())
    }

    /// Seeks the cursor to the start of a previously observed [`DcFrameStub`].
    pub fn seek_to_stub(&mut self, stub: &DcFrameStub) -> Result<()> {
        self.seek_to_offset(stub.outer_span.start)
    }

    /// Enters the interior of a container [`DcFrameStub`], restricting subsequent
    /// [`Self::next_sibling_stub`] calls to the container's children until
    /// [`Self::exit_frame`] is called.
    pub fn enter_frame(&mut self, stub: &DcFrameStub) -> Result<()> {
        let resolver = self.effective_resolver();
        let policy = if let Some(policy) = &self.configured_policy {
            policy.clone()
        } else {
            DcProjectionPolicy::forgiving_quiet()
        };
        self.enter_frame_with_policy(stub, &policy, resolver.as_ref())
    }

    pub(super) fn enter_frame_with_policy(
        &mut self,
        stub: &DcFrameStub,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        let inner = stub
            .inner_span
            .context("Cannot enter a non-container DcFrameStub")?;
        let is_env_header = stub.closer_dc.is_some()
            && Self::is_environment_description_opener(stub.head_dc, resolver)
            && self.is_header_position_for_pin(stub.outer_span.start, resolver);
        let is_full_root_doc = stub.closer_dc.is_some()
            && self.level_stack.is_empty()
            && stub.outer_span == self.active_span
            && Self::is_document_or_node_scope_opener(stub.head_dc, resolver);
        self.level_stack.push(NavLevelState {
            parent_span: self.active_span,
            saved_cursor: stub.outer_span.end,
            opener_dc: stub.head_dc,
            closer_dc: stub.closer_dc,
            saved_most_recent_node_id: self.document_most_recent_node_id,
            saved_pinned_resolver: self.pinned_resolver.clone(),
            saved_pin_provenance: self.pin_provenance,
            propagates_pin_to_parent: is_env_header || is_full_root_doc,
        });
        self.active_span = inner;
        self.cursor = inner.start;
        if stub.closer_dc.is_some() {
            if Self::is_document_or_node_scope_opener(stub.head_dc, resolver) {
                if (!is_full_root_doc
                    && self.document_most_recent_node_id.is_some())
                    || matches!(
                        self.pin_provenance,
                        DcPinProvenance::ExplicitPin
                            | DcPinProvenance::InheritedPin
                            | DcPinProvenance::CallerOverride
                    )
                {
                    self.pin_provenance = DcPinProvenance::InheritedPin;
                }
                if let Some(cand) = self.find_header_pin_in_span(
                    inner,
                    Some(stub.head_dc),
                    resolver,
                ) {
                    self.apply_header_pin_candidate(
                        cand,
                        policy,
                        Some(resolver),
                    )?;
                } else if self.pin_provenance
                    == DcPinProvenance::UnpinnedLegacyFallback
                {
                    self.apply_unpinned_fallback_policy(
                        stub.outer_span.start,
                        policy,
                    )?;
                }
            } else if Self::is_environment_description_opener(
                stub.head_dc,
                resolver,
            ) && let Some(cand) = self.find_header_pin_in_span(
                inner,
                Some(stub.head_dc),
                resolver,
            ) {
                self.apply_header_pin_candidate(cand, policy, Some(resolver))?;
            }
        }
        if let NavBackend::SeekableFile {
            reader, reader_pos, ..
        } = &mut self.backend
        {
            seek_buffered_file(reader, reader_pos, inner.start)?;
        }
        Ok(())
    }

    /// Exits the current container level and restores the enclosing level's bounds,
    /// positioning the cursor at the end of the exited container.
    pub fn exit_frame(&mut self) -> Result<()> {
        let state = self
            .level_stack
            .pop()
            .context("Already at root level of DcDocumentNavigator")?;
        if !state.propagates_pin_to_parent {
            self.document_most_recent_node_id = state.saved_most_recent_node_id;
            self.pinned_resolver = state.saved_pinned_resolver;
            self.pin_provenance = state.saved_pin_provenance;
        }
        self.active_span = state.parent_span;
        let next_pos = state.saved_cursor.min(state.parent_span.end);
        self.seek_to_offset(next_pos)
    }

    /// Reads a raw byte range from the underlying source into a `Vec<u8>`.
    pub fn read_span_bytes(
        &mut self,
        span: DcByteSpan,
    ) -> Result<Cow<'a, [u8]>> {
        if let Some(bytes) = self.backend.memory_bytes() {
            let range = span.to_usize_range()?;
            let slice =
                bytes.get(range).context("Span out of bounds in memory")?;
            return Ok(Cow::Borrowed(slice));
        }
        match &mut self.backend {
            NavBackend::SeekableFile {
                reader, reader_pos, ..
            } => {
                let len = usize::try_from(span.len())
                    .context("Span length exceeds usize")?;
                seek_buffered_file(reader, reader_pos, span.start)?;
                let mut buf = vec![0_u8; len];
                if let Err(err) = reader.read_exact(&mut buf) {
                    *reader_pos = None;
                    return Err(err)
                        .context("Failed to read span bytes from file");
                }
                *reader_pos = Some(span.end);
                seek_buffered_file(reader, reader_pos, self.cursor)?;
                Ok(Cow::Owned(buf))
            }
            NavBackend::MemoryMstr(_) | NavBackend::MemoryText(_) => {
                unreachable!()
            }
        }
    }

    /// Reads a raw byte range from the underlying source and wraps it in a
    /// validated [`DcMstring`].
    pub fn read_span_as_mstring(
        &mut self,
        span: DcByteSpan,
    ) -> Result<DcMstring> {
        let is_v1 = self.is_v1_encoding();
        let raw_bytes = self.read_span_bytes(span)?;
        let mut wrapped =
            Vec::with_capacity(DCMM_HEADER_LEN.saturating_add(raw_bytes.len()));
        wrapped.extend_from_slice(&DCMM_MAGIC);
        if is_v1 {
            wrapped.extend_from_slice(&crate::dc_mixed::DCMM_UUID_V1);
            wrapped.extend_from_slice(&raw_bytes);
            let (mst, log) = crate::dc_mixed::dcmm1_to_dcmstring(&wrapped)?;
            log.auto_log();
            Ok(mst)
        } else {
            wrapped.extend_from_slice(&DCMM_UUID);
            wrapped.extend_from_slice(&raw_bytes);
            Ok(DcMstring::from_bytes(wrapped)?)
        }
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
    use crate::DcMixedEncode;
    use ctb_formats_dcdata::syntax::{DatasetRuleResolver, parse_dc_syntax};

    fn dc_string_from_tokens(tokens: &[u128]) -> DcString {
        let mut s = DcString::with_capacity(tokens.len().saturating_mul(6));
        for &tok in tokens {
            s.push(DcChar::from_u128(tok));
        }
        s
    }

    fn eval_tokens_complete(
        tokens: &[u128],
        pattern: &SyntaxPattern,
        self_dc: Option<u128>,
    ) -> Result<(bool, SyntaxEvalContext<'static>)> {
        let resolver = default_syntax_resolver();
        let s = dc_string_from_tokens(tokens);
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx = SyntaxEvalContext::new(&**resolver, self_dc);
        let matched = nav.eval_pattern(pattern, &mut ctx)?;
        let complete = matched
            && !ctx.has_errors
            && nav.position() == nav.active_span().end;
        Ok((complete, ctx))
    }

    fn literal(text: &str) -> Vec<u128> {
        let mut tokens = vec![
            DcChar::from_short(260).to_u128(),
            DcChar::from_short(262).to_u128(),
            DcChar::from_short(264).to_u128(),
            DcChar::from_short(263).to_u128(),
        ];
        tokens.extend(text.chars().map(u128::from));
        tokens.push(DcChar::from_short(261).to_u128());
        tokens
    }


    #[crate::ctb_test]
    fn test_numeric_and_list_constraints_across_backends_and_evaluated_inputs()
    -> Result<()> {
        use std::io::Write as _;
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let fmt = |id: u32| {
            FormatId::from_shorthand(&format!("f{id}"))
                .and_then(|f| f.dc_id())
                .unwrap()
        };
        let resolver = default_syntax_resolver();
        let strict = DcProjectionPolicy::strict();

        let check_all_backends = |tokens: &[u128],
                                  expected_ok: bool|
         -> Result<()> {
            let dc_str = dc_string_from_tokens(tokens);
            let mut mstr = DcMstring::new();
            for &t in tokens {
                mstr.push_char(t);
            }
            let mut file = tempfile::tempfile()?;
            file.write_all(mstr.as_bytes())?;

            let mut nav_str = DcDocumentNavigator::from_dc_str(&dc_str);
            let mut nav_mstr = DcDocumentNavigator::from_mstr(&mstr);
            let mut nav_file = DcDocumentNavigator::from_dcmm_file(file, 0)?;

            let res_str = nav_str
                .validate_document_with_resolver(&strict, resolver.as_ref());
            let res_mstr = nav_mstr
                .validate_document_with_resolver(&strict, resolver.as_ref());
            let res_file = nav_file
                .validate_document_with_resolver(&strict, resolver.as_ref());

            assert_eq!(
                res_str.is_ok(),
                expected_ok,
                "text backend mismatch for {tokens:?}"
            );
            assert_eq!(
                res_mstr.is_ok(),
                expected_ok,
                "mixed backend mismatch for {tokens:?}"
            );
            assert_eq!(
                res_file.is_ok(),
                expected_ok,
                "file backend mismatch for {tokens:?}"
            );
            Ok(())
        };

        // 1. Dc 405 (Mac OS Finder label color: :~ ([number:Natural0&<8] | ...))
        // 0 (digit 127) and 7 (digit 134) succeed; 8 (digit 135) and -1 (191 128) fail.
        check_all_backends(
            &[sdc(405), sdc(6), fmt(199), sdc(127), sdc(7)],
            true,
        )?;
        check_all_backends(
            &[sdc(405), sdc(6), fmt(199), sdc(134), sdc(7)],
            true,
        )?;
        check_all_backends(
            &[sdc(405), sdc(6), fmt(199), sdc(135), sdc(7)],
            false,
        )?;
        check_all_backends(
            &[sdc(405), sdc(6), fmt(199), sdc(191), sdc(128), sdc(7)],
            false,
        )?;

        // 2. Dc 388 (File flags: :~ ([list:Semantic:fileflag] | [539:])? 389)
        // Valid fileflag 409 succeeds; non-fileflag 403 or number fails.
        check_all_backends(
            &[
                sdc(388),
                sdc(310),
                sdc(275),
                sdc(409),
                sdc(312),
                sdc(410),
                sdc(311),
                sdc(389),
            ],
            true,
        )?;
        check_all_backends(
            &[sdc(388), sdc(310), sdc(275), sdc(403), sdc(311), sdc(389)],
            false,
        )?;
        check_all_backends(
            &[
                sdc(388),
                sdc(310),
                sdc(275),
                sdc(6),
                fmt(199),
                sdc(127),
                sdc(7),
                sdc(311),
                sdc(389),
            ],
            false,
        )?;

        // 3. Format f504 (Point: :~ [number $dimensions] [list($dimensions):number])
        // 2D point with 2 numbers succeeds; 2D point with 1 number or non-number element fails.
        let num_2 = [sdc(6), fmt(199), sdc(129), sdc(7)];
        let num_10 = [sdc(6), fmt(199), sdc(137), sdc(7)];
        let num_20 = [sdc(6), fmt(199), sdc(147), sdc(7)];
        let mut valid_point = vec![sdc(511), fmt(504)];
        valid_point.extend_from_slice(&num_2);
        valid_point.extend([sdc(310), fmt(199)]);
        valid_point.extend_from_slice(&num_10);
        valid_point.push(sdc(312));
        valid_point.extend_from_slice(&num_20);
        valid_point.extend([sdc(311), sdc(512)]);
        check_all_backends(&valid_point, true)?;

        let mut wrong_len_point = vec![sdc(511), fmt(504)];
        wrong_len_point.extend_from_slice(&num_2);
        wrong_len_point.extend([sdc(310), fmt(199)]);
        wrong_len_point.extend_from_slice(&num_10);
        wrong_len_point.extend([sdc(311), sdc(512)]);
        check_all_backends(&wrong_len_point, false)?;

        let mut wrong_elem_point = vec![sdc(511), fmt(504)];
        wrong_elem_point.extend_from_slice(&num_2);
        wrong_elem_point.extend([sdc(310), sdc(275)]);
        wrong_elem_point.extend_from_slice(&num_10);
        wrong_elem_point.extend([sdc(312), sdc(517), sdc(311), sdc(512)]);
        check_all_backends(&wrong_elem_point, false)?;

        // 4. Unknown or invalid number bounds and non-number subtypes must reject rather than fall through.
        let val_3 = malachite::Integer::from(3);
        let nat0_lt8 = SubtypeConstraint::parse("number", "Natural0&<8")?;
        assert!(number_satisfies_subtype(
            &val_3,
            &nat0_lt8,
            resolver.as_ref()
        ));
        assert!(!number_satisfies_subtype(
            &malachite::Integer::from(8),
            &nat0_lt8,
            resolver.as_ref()
        ));
        assert!(!number_satisfies_subtype(
            &val_3,
            &SubtypeConstraint::parse("number", "UnknownBound")?,
            resolver.as_ref()
        ));
        assert!(SubtypeConstraint::parse("number", "<not_a_number").is_err());
        assert!(SubtypeConstraint::parse("number", "Natural0&").is_err());
        assert!(!number_satisfies_subtype(
            &val_3,
            &SubtypeConstraint::parse("number", "boolean")?,
            resolver.as_ref()
        ));
        assert!(!number_satisfies_subtype(
            &val_3,
            &SubtypeConstraint::parse("number", "f0")?,
            resolver.as_ref()
        ));

        // Emitted numbers participate in constraints across every backend.
        for (digit, expected_ok) in [(sdc(134), true), (sdc(135), false)] {
            let spliced_label = vec![
                sdc(405),
                sdc(256),
                sdc(258),
                sdc(260),
                sdc(262),
                sdc(264),
                sdc(263),
                sdc(6),
                fmt(199),
                digit,
                sdc(7),
                sdc(261),
                sdc(259),
            ];
            check_all_backends(&spliced_label, expected_ok)?;
        }

        let mut spliced_dim_ok = vec![
            sdc(511),
            fmt(504),
            sdc(256),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
        ];
        spliced_dim_ok.extend_from_slice(&num_2);
        spliced_dim_ok.extend([sdc(261), sdc(259), sdc(310), fmt(199)]);
        spliced_dim_ok.extend_from_slice(&num_10);
        spliced_dim_ok.push(sdc(312));
        spliced_dim_ok.extend_from_slice(&num_20);
        spliced_dim_ok.extend([sdc(311), sdc(512)]);
        check_all_backends(&spliced_dim_ok, false)?;

        let mut spliced_dim_bad = vec![
            sdc(511),
            fmt(504),
            sdc(256),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
        ];
        spliced_dim_bad.extend_from_slice(&num_2);
        spliced_dim_bad.extend([sdc(261), sdc(259), sdc(310), fmt(199)]);
        spliced_dim_bad.extend_from_slice(&num_10);
        spliced_dim_bad.extend([sdc(311), sdc(512)]);
        check_all_backends(&spliced_dim_bad, false)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_el_routines_types_identifiers_and_assign_equivalence() -> Result<()>
    {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let fmt = |id: u32| DcChar::from_format(id).to_u128();
        let strict = DcProjectionPolicy::strict();
        let forgiving = DcProjectionPolicy::forgiving();

        // 1. .EM Routines derived parameter syntax (256, 265, 268, 307):
        //    - 256: void lang.say([string] text) -> accepts 258 [string] 259, rejects 258 [number] 259 or extra 258..259
        let valid_say = vec![
            sdc(256),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            65,
            sdc(261),
            sdc(259),
        ];
        validate_dc_tokens_strict(&valid_say)?;

        let wrong_type_say = vec![
            sdc(256),
            sdc(258),
            sdc(6),
            fmt(199),
            sdc(127),
            sdc(7),
            sdc(259),
        ];
        assert!(validate_dc_tokens_strict(&wrong_type_say).is_err());
        let wrong_type_say_doc = dc_string_from_tokens(&wrong_type_say);
        let mut forgiving_nav =
            DcDocumentNavigator::from_dc_str(&wrong_type_say_doc);
        let mut forgiving_arena = DcSyntaxArena::new();
        forgiving_nav
            .parse_document_into_arena(&mut forgiving_arena, &forgiving)?;
        assert!(!forgiving_arena.diagnostics().is_empty());

        let extra_param_say = vec![
            sdc(256),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            65,
            sdc(261),
            sdc(259),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            66,
            sdc(261),
            sdc(259),
        ];
        assert!(validate_dc_tokens_strict(&extra_param_say).is_err());

        // 2. Identifiers (270..271) with optional leading [type]?:
        //    - Typed with 262 280 263 (Routine): satisfies [identifier:Routine] and [Routine name]
        let typed_routine_ident = vec![
            sdc(270),
            sdc(262),
            sdc(280),
            sdc(263),
            102,
            111,
            111,
            sdc(271),
        ];
        validate_dc_tokens_strict(&typed_routine_ident)?;
        let rule_routine_ident = parse_dc_syntax(":[identifier:Routine]")?;
        assert!(
            eval_tokens_complete(
                &typed_routine_ident,
                &rule_routine_ident.pattern,
                None
            )?
            .0
        );
        let rule_routine_name = parse_dc_syntax(":[Routine name]")?;
        assert!(
            eval_tokens_complete(
                &typed_routine_ident,
                &rule_routine_name.pattern,
                None
            )?
            .0
        );

        //    - Typed with 264 (String): satisfies [identifier], rejected by [identifier:Routine]
        let typed_str_ident = vec![sdc(270), sdc(264), 102, 111, 111, sdc(271)];
        validate_dc_tokens_strict(&typed_str_ident)?;
        assert!(
            !eval_tokens_complete(
                &typed_str_ident,
                &rule_routine_ident.pattern,
                None
            )?
            .0
        );

        //    - Escaped leading type token (255 264) is part of the identifier name, not a type header
        let mut raw_ident_with_leading_type = DcMstring::new();
        raw_ident_with_leading_type.push_char(DcChar::from_short(264));
        raw_ident_with_leading_type.push_char(DcChar::from_char('x'));
        let mut encoded_ident_doc = DcMstring::new();
        crate::encode_dc_identifier(
            &mut encoded_ident_doc,
            &raw_ident_with_leading_type,
        )?;
        let decoded_ident: DcMstring = encoded_ident_doc.decode(&strict)?;
        assert_eq!(decoded_ident, raw_ident_with_leading_type);

        // 3. Dc 307: void lang.invoke([Routine] routine | [Routine name] routineName)
        //    - Accepts inline [Routine] literal (260 262 280 263 266 261)
        let invoke_inline_routine = vec![
            sdc(307),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(280),
            sdc(263),
            sdc(266),
            sdc(261),
            sdc(259),
        ];
        validate_dc_tokens_strict(&invoke_inline_routine)?;

        //    - Accepts [Routine name] (typed identifier 270 262 280 263 ... 271)
        let mut invoke_routine_name = vec![sdc(307), sdc(258)];
        invoke_routine_name.extend_from_slice(&typed_routine_ident);
        invoke_routine_name.push(sdc(259));
        validate_dc_tokens_strict(&invoke_routine_name)?;

        //    - Rejects untyped string literal (260 262 264 263 ... 261) for Dc 307
        let invoke_bad_str = vec![
            sdc(307),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            65,
            sdc(261),
            sdc(259),
        ];
        assert!(validate_dc_tokens_strict(&invoke_bad_str).is_err());

        // 4. Dc 268 (lang.assign) and Dc 269 (Assign operator) equivalence:
        //    - 268 258 270 "x" 271 259 258 [number: 99] 259 normalizes to DcSyntaxKind::Tagged
        //      and resolves 540 bound value references identically to 269
        let mut doc_268 = DcMstring::new();
        doc_268.push_char(DcChar::from_short(268));
        doc_268.push_char(DcChar::from_short(258));
        doc_268.push_char(DC_BEGIN_IDENTIFIER);
        doc_268.push_str("assigned_via_268");
        doc_268.push_char(DC_END_IDENTIFIER);
        doc_268.push_char(DcChar::from_short(259));
        doc_268.push_char(DcChar::from_short(258));
        99u64.encode_dc_mixed(&mut doc_268)?;
        doc_268.push_char(DcChar::from_short(259));
        doc_268.push_char(ctb_formats_dcdata::dc::DC_REFERENCE_BOUND_VALUE);
        doc_268.push_char(DC_BEGIN_IDENTIFIER);
        doc_268.push_str("assigned_via_268");
        doc_268.push_char(DC_END_IDENTIFIER);

        validate_dc_mixed_strict(&doc_268)?;
        let mut nav_268 = DcDocumentNavigator::from_mstr(&doc_268);
        let mut arena_268 = DcSyntaxArena::new();
        nav_268.parse_document_into_arena(&mut arena_268, &strict)?;
        let assign_root = *arena_268
            .roots()
            .first()
            .context("Missing 268 assignment root")?;
        assert!(
            arena_268
                .decode_assignment_with_resolver(
                    assign_root,
                    default_syntax_resolver().as_ref(),
                )
                .is_some()
        );
        let ref_root = *arena_268
            .roots()
            .get(1)
            .context("Missing 540 reference root")?;
        let mut proj_ctx = crate::DcProjectionContext::new(&arena_268, &strict);
        let resolved: u64 =
            crate::DcMixedDecode::decode_dc_node(&mut proj_ctx, ref_root)?;
        assert_eq!(resolved, 99);

        //    - Binding a Routine literal via 269 allows untyped identifier to satisfy [Routine name] in 307
        let bound_routine_doc = vec![
            sdc(270),
            102,
            110,
            sdc(271),
            sdc(269),
            sdc(260),
            sdc(262),
            sdc(280),
            sdc(263),
            sdc(266),
            sdc(261),
            sdc(307),
            sdc(258),
            sdc(270),
            102,
            110,
            sdc(271),
            sdc(259),
        ];
        validate_dc_tokens_strict(&bound_routine_doc)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_bound_dsl_bounds() {
        use std::str::FromStr;

        assert_eq!(parse_bound("0"), Some(malachite::Integer::from(0)));
        assert_eq!(parse_bound("8"), Some(malachite::Integer::from(8)));
        assert_eq!(parse_bound("-128"), Some(malachite::Integer::from(-128)));
        assert_eq!(parse_bound("(-2^7)"), Some(malachite::Integer::from(-128)));
        assert_eq!(parse_bound("-2^7"), Some(malachite::Integer::from(-128)));
        assert_eq!(parse_bound("(2^8)"), Some(malachite::Integer::from(256)));
        assert_eq!(parse_bound("2^8"), Some(malachite::Integer::from(256)));
        assert_eq!(
            parse_bound("(-2^127)"),
            malachite::Integer::from_str(
                "-170141183460469231731687303715884105728"
            )
            .ok()
        );
        assert_eq!(
            parse_bound("(2^128)"),
            malachite::Integer::from_str(
                "340282366920938463463374607431768211456"
            )
            .ok()
        );
        assert_eq!(parse_bound("(2^8 - 1)"), None);
        assert_eq!(parse_bound("1e5"), None);
        assert_eq!(parse_bound("1.5e0"), None);
        assert_eq!(parse_bound("15e-1"), None);
    }

    #[crate::ctb_test]
    fn test_framing_shape_fast_path_and_splicing_parity() -> Result<()> {
        use ctb_formats_dcdata::syntax::FramingShape;

        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let resolver = default_syntax_resolver();
        assert_eq!(
            resolver.framing_shape(sdc(310)),
            FramingShape::Paired {
                closer: sdc(311),
                has_trailing_after_closer: false,
            }
        );
        assert_eq!(
            resolver.framing_shape(sdc(543)),
            FramingShape::Paired {
                closer: sdc(544),
                has_trailing_after_closer: true,
            }
        );
        assert_eq!(
            resolver.framing_shape(sdc(311)),
            FramingShape::Closer {
                opener: CharTarget::Dc(310),
            }
        );
        assert_eq!(
            resolver.framing_shape(sdc(584)),
            FramingShape::PrefixAtomArity(2)
        );
        assert_eq!(
            resolver.framing_shape(sdc(610)),
            FramingShape::PrefixAtomArity(2)
        );
        assert_eq!(
            resolver.framing_shape(sdc(616)),
            FramingShape::PrefixArity(1)
        );
        assert_eq!(
            resolver.framing_shape(sdc(276)),
            FramingShape::PrefixVariableArity
        );
        assert_eq!(resolver.framing_shape(sdc(269)), FramingShape::Infix);
        assert_eq!(resolver.framing_shape(sdc(517)), FramingShape::Atom);

        // Verify dedicated splice trigger check vs broader special wrapper set
        assert!(resolver.is_splice_trigger_token(sdc(256)));
        assert!(!resolver.is_splice_trigger_token(sdc(315)));
        assert!(!resolver.is_splice_trigger_token(sdc(316)));
        assert!(!resolver.is_splice_trigger_token(sdc(397)));
        assert!(!resolver.is_splice_trigger_token(sdc(561)));
        assert!(resolver.is_special_wrapper_token(sdc(315)));

        // Plain atom_dc triple (584 567 596) + escaped atom_dc triple (584 255 255 255 616)
        // + escaped 203 atom_dc triple (584 255 203 572) + inline-value atom_dc triple (610 568 616 <lit>)
        // + PrefixArity(1) (616 <lit>) + PrefixArity(1) (641 255 203) followed by u0
        let mut doc = DcMstring::new();
        for tok in [
            DcChar::from_short(584),
            DcChar::from_short(567),
            DcChar::from_short(596),
            DcChar::from_short(584),
            DcChar::from_short(255),
            DcChar::from_short(255),
            DcChar::from_short(255),
            DcChar::from_short(616),
            DcChar::from_short(584),
            DcChar::from_short(255),
            DcChar::from_short(203),
            DcChar::from_short(572),
            DcChar::from_short(610),
            DcChar::from_short(568),
            DcChar::from_short(616),
            DcChar::from_short(260),
            DcChar::from_short(262),
            DcChar::from_short(264),
            DcChar::from_short(263),
            DcChar::from_u128(65),
            DcChar::from_short(261),
            DcChar::from_short(616),
            DcChar::from_short(260),
            DcChar::from_short(262),
            DcChar::from_short(264),
            DcChar::from_short(263),
            DcChar::from_u128(66),
            DcChar::from_short(261),
            DcChar::from_short(641),
            DcChar::from_short(255),
            DcChar::from_short(203),
            DcChar::from_u128(0),
        ] {
            doc.push_char(tok);
        }
        let strict = DcProjectionPolicy::strict();
        validate_dc_mixed_strict(&doc)?;
        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &strict)?;
        assert_eq!(arena.roots().len(), 7);
        let mut val_nav = DcDocumentNavigator::from_mstr(&doc);
        val_nav.validate_document(&strict)?;

        // Unescaped 203 in an `[atom_dc]` slot (e.g. `641 203 u65`) must be rejected by syntax validation.
        let mut unescaped_203_doc = DcMstring::new();
        unescaped_203_doc.push_char(DcChar::from_short(641));
        unescaped_203_doc.push_char(DcChar::from_short(203));
        unescaped_203_doc.push_char(DcChar::from_u128(65));
        let mut bad_nav = DcDocumentNavigator::from_mstr(&unescaped_203_doc);
        assert!(bad_nav.validate_document(&strict).is_err());

        // Verify zero-copy Copy checkpoint behavior over spliced token slice cursor
        let mut s_nav = DcDocumentNavigator::from_dc_str(<&DcStr>::from(""));
        s_nav.push_spliced_tokens([
            DcChar::from_short(517),
            DcChar::from_short(518),
        ]);
        let cp1: NavigatorCheckpoint = s_nav.save_checkpoint();
        let cp1_copy = cp1;
        assert_eq!(s_nav.read_next_token()?, Some(DcChar::from_short(517)));
        s_nav.push_spliced_tokens([DcChar::from_short(316)]);
        assert_eq!(s_nav.spliced_tokens().len(), 2);
        s_nav.restore_checkpoint(cp1_copy);
        assert_eq!(
            s_nav.spliced_tokens(),
            &[DcChar::from_short(517), DcChar::from_short(518)]
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_wasm_block_and_immediate_syntax_framing() -> Result<()> {
        let strict = DcProjectionPolicy::strict();

        // Build a nested WASM program:
        // block (result i32 = f206):
        //   loop (void = 316):
        //     local.get 0
        //     i32.const 10
        //     i32.add
        //     br_if 0
        //   end
        //   i32.load memidx=0 align=2 offset=4
        // end
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(649)); // WASM block
        doc.push_char(
            FormatId::from_shorthand("f206")
                .and_then(|f| f.dc_id())
                .map(DcChar::from_u128)
                .context("Missing f206")?,
        );
        doc.push_char(DcChar::from_short(650)); // WASM loop
        doc.push_char(DcChar::from_short(316)); // Optional value absent (void block type)
        doc.push_char(DcChar::from_short(679)); // WASM local.get
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut doc)?;
        doc.push_char(DcChar::from_short(712)); // WASM i32.const
        crate::DcMixedEncode::encode_dc_mixed(&10i32, &mut doc)?;
        doc.push_char(DcChar::from_short(753)); // WASM i32.add (0-arg atom)
        doc.push_char(DcChar::from_short(660)); // WASM br_if
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut doc)?;
        doc.push_char(DcChar::from_short(658)); // WASM end (loop)
        doc.push_char(DcChar::from_short(687)); // WASM i32.load (3-number memarg)
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut doc)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut doc)?;
        crate::DcMixedEncode::encode_dc_mixed(&4u32, &mut doc)?;
        doc.push_char(DcChar::from_short(658)); // WASM end (block)

        let mut val_nav = DcDocumentNavigator::from_mstr(&doc);
        val_nav.validate_document(&strict)?;

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &strict)?;
        assert_eq!(arena.roots().len(), 1);
        let root =
            arena.node(arena.roots()[0]).context("Missing block root")?;
        let DcSyntaxKind::Container {
            opener,
            closer,
            children,
            unclosed,
            ..
        } = &root.kind
        else {
            anyhow::bail!("Expected outer WASM block to parse as Container");
        };
        assert_eq!(*opener, DcChar::from_short(649));
        assert_eq!(*closer, DcChar::from_short(658));
        assert!(!*unclosed);
        // Children of outer block: [result_type (f206), nested loop Container, Tagged(i32.load, 3 args)]
        assert_eq!(children.len(), 3);

        // Non-WASM token inside a WASM block (e.g. raw Unicode 'A') must be rejected by strict validation
        let mut bad_doc = DcMstring::new();
        bad_doc.push_char(DcChar::from_short(649));
        bad_doc.push_char(DcChar::from_short(316));
        bad_doc.push_char(DcChar::from_u128(65));
        bad_doc.push_char(DcChar::from_short(658));
        let mut bad_nav = DcDocumentNavigator::from_mstr(&bad_doc);
        assert!(bad_nav.validate_document(&strict).is_err());

        Ok(())
    }

    #[crate::ctb_test]
    fn test_wasm_program_and_routine_type_signatures() -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let i32_dc = FormatId::from_shorthand("f206")
            .and_then(|f| f.dc_id())
            .map(DcChar::from_u128)
            .context("Missing f206")?;

        // 1. Direct instruction sequence inside Dc 1927..1928 (Begin/End WASM program)
        let mut direct_prog = DcMstring::new();
        direct_prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        direct_prog.push_char(DcChar::from_short(679)); // WASM local.get 0
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut direct_prog)?;
        direct_prog.push_char(DcChar::from_short(679)); // WASM local.get 1
        crate::DcMixedEncode::encode_dc_mixed(&1u32, &mut direct_prog)?;
        direct_prog.push_char(DcChar::from_short(753)); // WASM i32.add
        direct_prog.push_char(DcChar::from_short(1928)); // End WASM program

        let mut nav1 = DcDocumentNavigator::from_mstr(&direct_prog);
        nav1.validate_document(&strict)?;

        // 2. Helper to build a typed routine identifier:
        //    270 262 280 f206 [list:identifier (i32/p1, i32/p2)] 263 "sum" 271
        let mut sum_ident = DcMstring::new();
        sum_ident.push_char(DcChar::from_short(270)); // Begin identifier
        sum_ident.push_char(DcChar::from_short(262)); // Begin type definition
        sum_ident.push_char(DcChar::from_short(280)); // Built-in type identifier: Routine
        sum_ident.push_char(i32_dc); // returnType = i32
        sum_ident.push_char(DcChar::from_short(310)); // Begin list (params)
        sum_ident.push_char(DcChar::from_short(275)); // element type *
        // param 0: i32/p1
        sum_ident.push_char(DcChar::from_short(270));
        sum_ident.push_char(i32_dc);
        sum_ident.push_str("p1");
        sum_ident.push_char(DcChar::from_short(271));
        sum_ident.push_char(DcChar::from_short(312)); // List element separator
        // param 1: i32/p2
        sum_ident.push_char(DcChar::from_short(270));
        sum_ident.push_char(i32_dc);
        sum_ident.push_str("p2");
        sum_ident.push_char(DcChar::from_short(271));
        sum_ident.push_char(DcChar::from_short(311)); // End list
        sum_ident.push_char(DcChar::from_short(263)); // End type definition
        sum_ident.push_str("sum");
        sum_ident.push_char(DcChar::from_short(271)); // End identifier

        // Helper to build a wasm_routine literal:
        //    260 262 280 263 [list:type (i32)] local.get 0 local.get 1 i32.add end 261
        let mut sum_body = DcMstring::new();
        sum_body.push_char(DcChar::from_short(260)); // Begin literal value
        sum_body.push_char(DcChar::from_short(262)); // Begin type definition
        sum_body.push_char(DcChar::from_short(280)); // Built-in type identifier: Routine
        sum_body.push_char(DcChar::from_short(263)); // End type definition
        sum_body.push_char(DcChar::from_short(310)); // Begin list (locals)
        sum_body.push_char(DcChar::from_short(275));
        sum_body.push_char(i32_dc);
        sum_body.push_char(DcChar::from_short(311)); // End list
        sum_body.push_char(DcChar::from_short(679)); // WASM local.get 0
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut sum_body)?;
        sum_body.push_char(DcChar::from_short(679)); // WASM local.get 1
        crate::DcMixedEncode::encode_dc_mixed(&1u32, &mut sum_body)?;
        sum_body.push_char(DcChar::from_short(753)); // WASM i32.add
        sum_body.push_char(DcChar::from_short(261)); // End literal value

        // Validate wasm_routine and wasm_member named types directly
        let resolver = default_syntax_resolver();
        let mut routine_nav = DcDocumentNavigator::from_mstr(&sum_body);
        let mut routine_ctx = SyntaxEvalContext::new(resolver.as_ref(), None);
        let wasm_routine_term = SyntaxTerm::NamedConstruct {
            name: "wasm_routine".to_owned(),
            subtype: None,
            capture_var: None,
        };
        assert!(
            routine_nav
                .eval_term_single(&wasm_routine_term, &mut routine_ctx)?
        );
        assert_eq!(routine_nav.position(), routine_nav.active_span().end);

        let mut member_nav = DcDocumentNavigator::from_mstr(&sum_body);
        let mut member_ctx = SyntaxEvalContext::new(resolver.as_ref(), None);
        let wasm_member_term = SyntaxTerm::NamedConstruct {
            name: "wasm_member".to_owned(),
            subtype: None,
            capture_var: None,
        };
        assert!(
            member_nav.eval_term_single(&wasm_member_term, &mut member_ctx)?
        );
        assert_eq!(member_nav.position(), member_nav.active_span().end);

        // 3. Key-value WASM program inside Dc 1927..1928 containing the routine and a global number
        let mut kv_prog = DcMstring::new();
        kv_prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        kv_prog.push_char(DcChar::from_short(559)); // Begin key-value array (ordered)
        kv_prog.push_char(DcChar::from_short(275)); // keyType = *
        kv_prog.push_char(DcChar::from_short(275)); // valType = *
        kv_prog.push_char(DcChar::from_short(514)); // Key-value pair
        for ch in sum_ident.to_dc_string()?.chars() {
            kv_prog.push_char(ch);
        }
        kv_prog.push_char(DcChar::from_short(312)); // List element separator
        for ch in sum_body.to_dc_string()?.chars() {
            kv_prog.push_char(ch);
        }
        kv_prog.push_char(DcChar::from_short(515)); // End key-value pair
        kv_prog.push_char(DcChar::from_short(560)); // End key-value array
        kv_prog.push_char(DcChar::from_short(1928)); // End WASM program

        let mut nav2 = DcDocumentNavigator::from_mstr(&kv_prog);
        nav2.validate_document(&strict)?;

        // 4. Assignment (`Dc 269`) of a Routine-typed identifier with signature to a Routine body,
        //    followed by `Dc 307` (`lang.invoke`) referencing `[Routine name]` (`[identifier:Routine]`)
        let mut assign_doc = DcMstring::new();
        for ch in sum_ident.to_dc_string()?.chars() {
            assign_doc.push_char(ch);
        }
        assign_doc.push_char(DcChar::from_short(269)); // Assignment operator
        for ch in sum_body.to_dc_string()?.chars() {
            assign_doc.push_char(ch);
        }
        assign_doc.push_char(DcChar::from_short(307)); // lang.invoke
        assign_doc.push_char(DcChar::from_short(258)); // Begin parameter
        for ch in sum_ident.to_dc_string()?.chars() {
            assign_doc.push_char(ch);
        }
        assign_doc.push_char(DcChar::from_short(259)); // End parameter

        let mut nav3 = DcDocumentNavigator::from_mstr(&assign_doc);
        nav3.validate_document(&strict)?;

        // 5. Invalid token inside Dc 1927..1928 must fail strict validation
        let mut bad_prog = DcMstring::new();
        bad_prog.push_char(DcChar::from_short(1927));
        bad_prog.push_char(DcChar::from_u128(65));
        bad_prog.push_char(DcChar::from_short(1928));
        let mut bad_prog_nav = DcDocumentNavigator::from_mstr(&bad_prog);
        assert!(bad_prog_nav.validate_document(&strict).is_err());

        Ok(())
    }


    #[crate::ctb_test]
    fn test_gate1_general_wasm_stream_splicing_and_shared_task_quota()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::LedgerNode;
        use ctb_formats_dcdata::graph_ledger::SeedEntityKey;
        use ctb_formats_dcdata::syntax::DatasetRuleResolver;
        use ctb_storage_minimal::shorthand::DcShorthand;

        let shared_sg = ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?;
        let base_id: u128 = shared_sg
            .system_block_most_recent_node_id()
            .context("Missing shared seed graph watermark")?
            .saturating_add(100);
        let snap_id: u128 = base_id.saturating_add(8);
        let atom_dc_seed_id = shared_sg
            .get_seed_entity_id(&SeedEntityKey::NamedConstruct(
                "atom_dc".to_string(),
            ))
            .context("Missing atom_dc seed entity in shared seed graph")?;
        let i32_dc = FormatId::from_shorthand("f206")
            .and_then(|f| f.dc_id())
            .map(DcChar::from_u128)
            .context("Missing f206")?;

        // Build a WASM definition for Short Dc 3924 that emits two tokens `u65` ('A') and `u66` ('B').
        let mut pair_wasm = DcMstring::new();
        pair_wasm.push_char(DcChar::from_short(1927));
        pair_wasm.push_char(DcChar::from_short(260));
        pair_wasm.push_char(DcChar::from_short(262));
        pair_wasm.push_char(DcChar::from_short(280));
        pair_wasm.push_char(i32_dc);
        pair_wasm.push_char(DcChar::from_short(263));
        // Store 0x4241 ("AB") at linear memory address 64:
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&64i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&0x4241i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(701)); // i32.store
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        // Store out_ptr = 64 at offset 8:
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&8i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&64i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(701));
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        // Store out_len = 2 at offset 12:
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&12i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&2i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(701));
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut pair_wasm)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut pair_wasm)?;
        // Return 0 (Complete)
        pair_wasm.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&0i32, &mut pair_wasm)?;
        pair_wasm.push_char(DcChar::from_short(261));
        pair_wasm.push_char(DcChar::from_short(1928));

        let pair_shorthands: Vec<DcShorthand> = pair_wasm
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let mut nodes = shared_sg.nodes().to_vec();
        nodes.push(LedgerNode {
            id: base_id,
            tokens: pair_shorthands,
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(1),
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3994),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(2),
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id.saturating_add(1)),
                DcShorthand::Long(base_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(3),
            tokens: vec![DcShorthand::Short(599)],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(4),
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3994),
                DcShorthand::Short(594),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(5),
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id.saturating_add(4)),
                DcShorthand::Long(base_id.saturating_add(3)),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(6),
            tokens: vec![
                DcShorthand::Short(599),
                DcShorthand::Short(298),
                DcShorthand::Short(605),
                DcShorthand::Long(atom_dc_seed_id),
                DcShorthand::Short(299),
                DcShorthand::Short(298),
                DcShorthand::Short(605),
                DcShorthand::Long(atom_dc_seed_id),
                DcShorthand::Short(299),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: base_id.saturating_add(7),
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3990),
                DcShorthand::Short(594),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: snap_id,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id.saturating_add(7)),
                DcShorthand::Long(base_id.saturating_add(6)),
            ],
            comment: String::new(),
            created_ns: None,
        });
        let sg = Arc::new(
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::from_nodes_at_most_recent(
                nodes,
                snap_id,
            ),
        );
        let res = DatasetRuleResolver::from_seed_graph_arc(sg)?;
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            snap_id,
            Arc::new(res),
        );

        let strict = DcProjectionPolicy::strict();

        // 1. `3994` splices two tokens (`u65 u66`) into the operand stream of binary `3990`,
        //    followed by a second `3990 3994` invocation, debiting the navigator's shared task quota.
        let mut doc = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(snap_id),
            DcChar::from_short(3990),
            DcChar::from_short(3994),
            DcChar::from_short(3990),
            DcChar::from_short(3994),
        ] {
            doc.push_char(tok);
        }

        let mut nav = DcDocumentNavigator::from_mstr(&doc);
        nav.validate_document(&strict)?;
        let snap_after_two = nav.shared_wasm_task_quota().snapshot()?;
        assert!(
            snap_after_two.total_instructions_executed >= 2,
            "Expected shared task quota to record checkpoints from both splice invocations, got {}",
            snap_after_two.total_instructions_executed
        );
        assert_eq!(snap_after_two.cumulative_output_bytes, 4);

        // 2. With a shared task quota of 1 checkpoint unit (enough for 1 invocation = 1 unit,
        //    not enough for 2 invocations = 2 units), the second splice invocation fails with
        //    `ComputeQuotaExhausted`!
        let tight_quota = crate::converters::wasm::SharedWasmTaskQuota::new(
            crate::DcWasmResourceLimits::default()
                .with_max_instructions_per_step(1),
        );
        let mut tight_nav = DcDocumentNavigator::from_mstr(&doc)
            .with_shared_wasm_task_quota(tight_quota);
        let err = tight_nav.validate_document(&strict).expect_err(
            "Second WASM splice invocation must exhaust shared task quota",
        );
        assert!(
            err.to_string().contains("compute quota exhausted")
                || err.to_string().contains("ComputeQuotaExhausted"),
            "Unexpected error: {err}"
        );

        Ok(())
    }
}
