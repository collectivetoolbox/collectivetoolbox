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

//! Checksummed-section tracking and lossless conversion between `DcMixed1` and `DcMstring` (`DcMixed2`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

struct SectionHashers {
    pairs: Vec<(
        SupportedHashFormat,
        ctb_formats_checksum::StreamingHasher,
        ctb_formats_checksum::StreamingHasher,
    )>,
}

impl SectionHashers {
    fn new() -> Self {
        let mut pairs =
            Vec::with_capacity(SupportedHashFormat::ALL_FORMAT_IDS.len());
        for &fmt_id in SupportedHashFormat::ALL_FORMAT_IDS {
            if let Some(algo) = SupportedHashFormat::from_format_id(fmt_id) {
                pairs.push((
                    algo,
                    ctb_formats_checksum::StreamingHasher::new(algo),
                    ctb_formats_checksum::StreamingHasher::new(algo),
                ));
            }
        }
        Self { pairs }
    }

    fn update(&mut self, src_bytes: &[u8], dst_bytes: &[u8]) {
        for (_algo, src_h, dst_h) in &mut self.pairs {
            src_h.update(src_bytes);
            dst_h.update(dst_bytes);
        }
    }

    fn finalize_algorithm(
        self,
        algorithm: SupportedHashFormat,
    ) -> Result<(Vec<u8>, Vec<u8>)> {
        for (algo, src_h, dst_h) in self.pairs {
            if algo == algorithm {
                return Ok((src_h.finalize(), dst_h.finalize()));
            }
        }
        bail!("Section checksum algorithm {algorithm:?} is not initialized")
    }
}

struct SectionContainerFrame {
    closer: DcChar,
    is_opaque_to_inner_openers: bool,
    section_hashers: Option<SectionHashers>,
}

pub(crate) struct ClosedChecksummedSection {
    hashers: SectionHashers,
    saw_digest_tag: bool,
}

impl ClosedChecksummedSection {
    pub(crate) fn recompute_typed_digest(
        self,
        meta_dcstring: &DcStr,
        payload: &[u8],
        src_offset: usize,
        resolver: &ctb_formats_dcdata::syntax::DatasetRuleResolver,
    ) -> Result<Vec<u8>> {
        let strict = crate::DcProjectionPolicy::strict();
        let parsed =
            crate::encapsulation::parse_metadata_with_policy_and_resolver(
                meta_dcstring,
                &strict,
                resolver,
            )?;
        ensure!(
            parsed.checksum.is_none(),
            "Nested checksum metadata on section digest is not supported"
        );
        let data_type = parsed
            .data_type
            .context("Section digest requires a hash type header")?;
        let Some(algorithm) =
            crate::encapsulation::ChecksumSpec::algorithm_for_digest_with_resolver(
                data_type,
                u64::try_from(payload.len())?,
                &strict,
                resolver,
            )?
        else {
            bail!("Section checksum algorithm is unsupported");
        };
        let (actual_src_digest, dst_digest) =
            self.hashers.finalize_algorithm(algorithm)?;
        ensure!(
            actual_src_digest.as_slice() == payload,
            "Section checksum mismatch at offset {src_offset}"
        );
        Ok(dst_digest)
    }

    pub(crate) fn recompute_untyped_sha256_digest(
        self,
        payload: &[u8],
        src_offset: usize,
    ) -> Result<[u8; 32]> {
        ensure!(
            payload.len() == 32,
            "Untyped section digest at offset {src_offset} must be 32-byte SHA-256"
        );
        let (actual_src, dst_digest) = self
            .hashers
            .finalize_algorithm(SupportedHashFormat::Sha256)?;
        ensure!(
            actual_src.as_slice() == payload,
            "Section checksum mismatch at offset {src_offset}"
        );
        let mut out = [0_u8; 32];
        out.copy_from_slice(&dst_digest);
        Ok(out)
    }
}

pub(crate) struct ChecksumSectionTracker {
    pub(crate) resolver:
        std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>,
    escaped: bool,
    stack: Vec<SectionContainerFrame>,
    awaiting_digest: Option<ClosedChecksummedSection>,
}

impl ChecksumSectionTracker {
    pub(crate) fn new() -> Self {
        Self {
            resolver: ctb_formats_dcdata::syntax::default_syntax_resolver()
                .clone(),
            escaped: false,
            stack: Vec::new(),
            awaiting_digest: None,
        }
    }

    pub(crate) fn has_active_section(&self) -> bool {
        self.stack.iter().any(|f| f.section_hashers.is_some())
    }

    pub(crate) fn update_active_sections(&mut self, src_bytes: &[u8], dst_bytes: &[u8]) {
        for frame in &mut self.stack {
            if let Some(hashers) = &mut frame.section_hashers {
                hashers.update(src_bytes, dst_bytes);
            }
        }
    }

    pub(crate) fn on_char(
        &mut self,
        ch: DcChar,
        src_char_bytes: &[u8],
        dst_char_bytes: &[u8],
        src_start: usize,
    ) -> Result<()> {
        use ctb_formats_dcdata::dc_char::DcCharExt;
        use ctb_formats_dcdata::syntax::{
            CharTarget, DcRole, SyntaxRuleResolver,
        };

        if let Some(closed) = &mut self.awaiting_digest {
            if !closed.saw_digest_tag {
                if !self.escaped
                    && ch.fills_role_with(
                        DcRole::SectionDigest,
                        self.resolver.as_ref(),
                    )
                {
                    closed.saw_digest_tag = true;
                    self.update_active_sections(src_char_bytes, dst_char_bytes);
                    return Ok(());
                }
                bail!(
                    "Expected Dc 545 (SectionDigest) after Dc 544 (EndChecksummedSection) at offset {src_start}"
                );
            }
            bail!(
                "Expected binary [checksum] after Dc 545 (SectionDigest) at offset {src_start}"
            );
        }

        if self.escaped {
            self.escaped = false;
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if ch.fills_role_with(DcRole::Escape, self.resolver.as_ref())
            || ch.fills_role_with(
                DcRole::QuoteFollowingDcAsAtom,
                self.resolver.as_ref(),
            )
        {
            self.escaped = true;
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if self
            .stack
            .last()
            .is_some_and(|f| f.is_opaque_to_inner_openers)
        {
            if self.stack.last().is_some_and(|top| {
                top.closer == ch
                    || self
                        .resolver
                        .is_equivalent_to(ch.to_u128(), top.closer.to_u128())
            }) {
                self.stack.pop();
            }
            self.update_active_sections(src_char_bytes, dst_char_bytes);
            return Ok(());
        }

        if self.stack.last().is_some_and(|top| {
            top.closer == ch
                || self
                    .resolver
                    .is_equivalent_to(ch.to_u128(), top.closer.to_u128())
        }) {
            if let Some(popped) = self.stack.pop() {
                self.update_active_sections(src_char_bytes, dst_char_bytes);
                if let Some(hashers) = popped.section_hashers {
                    self.awaiting_digest = Some(ClosedChecksummedSection {
                        hashers,
                        saw_digest_tag: false,
                    });
                }
            }
            return Ok(());
        }

        if self.stack.iter().any(|f| {
            f.closer == ch
                || self
                    .resolver
                    .is_equivalent_to(ch.to_u128(), f.closer.to_u128())
        }) {
            bail!(
                "Unclosed inner container before closer {ch:?} at offset {src_start}"
            );
        }

        self.update_active_sections(src_char_bytes, dst_char_bytes);

        if !ch.fills_role_with(
            DcRole::StartEncapsulationBinary,
            self.resolver.as_ref(),
        ) && let Some(target) = CharTarget::from_u128(ch.to_u128())
        {
            if let Some(inner_closer) = self.resolver.closer_for_opener(&target)
            {
                let is_opaque_to_inner_openers = ch.fills_role_with(
                    DcRole::BeginNumber,
                    self.resolver.as_ref(),
                ) || ch.fills_role_with(
                    DcRole::BeginGraphNodeDefinition,
                    self.resolver.as_ref(),
                );
                let section_hashers = if ch.fills_role_with(
                    DcRole::BeginChecksummedSection,
                    self.resolver.as_ref(),
                ) {
                    Some(SectionHashers::new())
                } else {
                    None
                };
                self.stack.push(SectionContainerFrame {
                    closer: DcChar::from_u128(inner_closer),
                    is_opaque_to_inner_openers,
                    section_hashers,
                });
            }
        }

        Ok(())
    }

    pub(crate) fn on_binary_chunk(
        &mut self,
        src_offset: usize,
    ) -> Result<Option<ClosedChecksummedSection>> {
        self.escaped = false;
        if let Some(closed) = self.awaiting_digest.take() {
            ensure!(
                closed.saw_digest_tag,
                "Expected Dc 545 (SectionDigest) after Dc 544 (EndChecksummedSection) at offset {src_offset}"
            );
            return Ok(Some(closed));
        }
        Ok(None)
    }

    pub(crate) fn finish(&self) -> Result<()> {
        if self.awaiting_digest.is_some() {
            bail!(
                "Missing Dc 545 (SectionDigest) or [checksum] after Dc 544 (EndChecksummedSection)"
            );
        }
        if self.has_active_section() {
            bail!(
                "Unclosed Dc 543 (BeginChecksummedSection) at end of document"
            );
        }
        Ok(())
    }
}

/// Decodes legacy `DcMixed1` (`.dcmm` v1, using `DcUtf`) bytes into a `DcMstring` (`DcMixed2`).
pub fn dcmm1_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    if bytes.len() < DCMM_HEADER_LEN {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    }
    let Some(magic_slice) = bytes.get(..5) else {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    };
    if magic_slice != DCMM_MAGIC {
        let mut found = [0u8; 5];
        found.copy_from_slice(magic_slice);
        return Err(DcMixedError::InvalidMagic { found }.into());
    }
    let Some(uuid_slice) = bytes.get(5..21) else {
        return Err(DcMixedError::TooShort { len: bytes.len() }.into());
    };
    if uuid_slice != DCMM_UUID_V1 {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(DcMixedError::InvalidUuid { found }.into());
    }

    let mut mst = DcMstring::with_capacity(bytes.len());
    let mut tracker = ChecksumSectionTracker::new();
    let mut offset = DCMM_HEADER_LEN;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        if !tracker.escaped
            && slice.starts_with(&DC_203_BYTES_V1)
            && !is_non_encapsulating_dc203_at(
                slice,
                true,
                tracker.resolver.as_ref(),
            )
        {
            let closed_section = tracker.on_binary_chunk(offset)?;
            let after_dc203 = offset.saturating_add(DC_203_BYTES_V1.len());
            let Some(&type_byte) = bytes.get(after_dc203) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES_V1.len().saturating_add(1),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            if matches!(
                type_byte,
                LEGACY_TYPE_LEGACY_TEXT | LEGACY_TYPE_LEGACY_SHA256
            ) {
                return Err(DcMixedError::UnsupportedLegacyType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            if !matches!(
                type_byte,
                LEGACY_TYPE_BINARY
                    | LEGACY_TYPE_BINARY_METADATA
                    | LEGACY_TYPE_BINARY_SHA256
            ) {
                return Err(DcMixedError::InvalidEncapsulationType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);
            let Some(size_bytes) = bytes.get(size_start..size_end) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES_V1.len().saturating_add(17),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                return Err(DcMixedError::SizeOverflow {
                    offset,
                    size: size_u128,
                }
                .into());
            };
            match type_byte {
                LEGACY_TYPE_BINARY => {
                    let payload_end = size_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(size_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        mst.push_chunk(&DcMixed::Binary {
                            data: &new_digest,
                            sha256: None,
                        })?;
                    } else {
                        mst.push_chunk(&DcMixed::Binary {
                            data: payload,
                            sha256: None,
                        })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                LEGACY_TYPE_BINARY_METADATA => {
                    let meta_len_end =
                        size_end.checked_add(16).ok_or_else(|| {
                            DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata length overflow".to_owned(),
                            }
                        })?;
                    let Some(meta_len_bytes) =
                        bytes.get(size_end..meta_len_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata length".to_owned(),
                        }
                        .into());
                    };
                    let mut meta_len_buf = [0u8; 16];
                    meta_len_buf.copy_from_slice(meta_len_bytes);
                    let meta_len =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                            .map_err(|_| DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            })?;
                    let meta_end = meta_len_end
                        .checked_add(meta_len)
                        .ok_or_else(|| DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Metadata length overflow".to_owned(),
                        })?;
                    let Some(meta_dcutf) = bytes.get(meta_len_end..meta_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata".to_owned(),
                        }
                        .into());
                    };
                    let meta_dcstring = DcString::from_dcutf(
                        meta_dcutf.to_vec(),
                    )
                    .map_err(|source| DcMixedError::InvalidUtf8e128 {
                        offset: meta_len_end
                            .saturating_add(source.valid_up_to()),
                        source,
                    })?;
                    let payload_end = meta_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(meta_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed.recompute_typed_digest(
                            &meta_dcstring,
                            payload,
                            offset,
                            tracker.resolver.as_ref(),
                        )?;
                        mst.push_binary_with_metadata(
                            &new_digest,
                            &meta_dcstring,
                        )
                        .map_err(|err| {
                            DcMixedError::InvalidMetadata {
                                offset,
                                message: format!("{err:#}"),
                            }
                        })?;
                    } else {
                        mst.push_binary_with_metadata(payload, &meta_dcstring)
                            .map_err(|err| DcMixedError::InvalidMetadata {
                                offset,
                                message: format!("{err:#}"),
                            })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                LEGACY_TYPE_BINARY_SHA256 => {
                    let sha_end = size_end.saturating_add(32);
                    let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: sha_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut expected_sha = [0u8; 32];
                    expected_sha.copy_from_slice(sha_slice);
                    let payload_end = sha_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(sha_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let actual = Sha256::digest(payload);
                    if actual.as_slice() != expected_sha.as_slice() {
                        let mut actual_arr = [0u8; 32];
                        actual_arr.copy_from_slice(actual.as_slice());
                        return Err(DcMixedError::ChecksumMismatch {
                            offset,
                            expected: expected_sha,
                            actual: actual_arr,
                        }
                        .into());
                    }
                    let dst_encap_start = mst.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        let new_sha_digest = Sha256::digest(new_digest);
                        let mut new_sha = [0_u8; 32];
                        new_sha.copy_from_slice(new_sha_digest.as_slice());
                        mst.push_chunk(&DcMixed::Binary {
                            data: &new_digest,
                            sha256: Some(new_sha),
                        })?;
                    } else {
                        mst.push_chunk(&DcMixed::Binary {
                            data: payload,
                            sha256: Some(expected_sha),
                        })?;
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            mst.as_bytes().get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                _ => {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: after_dc203,
                        type_byte,
                    }
                    .into());
                }
            }
        } else {
            let Some((val, char_len)) = decode_utf_8e_128_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_utf_8e_128_error_len(slice),
                    },
                }
                .into());
            };
            let dst_start = mst.len();
            let ch = DcChar(val);
            mst.push_char(ch);
            let dst_end = mst.len();
            let next_offset = offset.saturating_add(char_len);
            if let (Some(src_char), Some(dst_char)) = (
                bytes.get(offset..next_offset),
                mst.as_bytes().get(dst_start..dst_end),
            ) {
                tracker.on_char(ch, src_char, dst_char, offset)?;
            }
            offset = next_offset;
        }
    }
    tracker.finish()?;

    Ok((mst, ctb_formats_utilities::FormatLog::default()))
}

/// Encodes a `DcMstring` into legacy `DcMixed1` (`.dcmm` v1, using `DcUtf`) bytes.
pub fn dcmstring_to_dcmm1(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    doc.validate_for_legacy_write()?;
    let bytes = doc.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&DCMM_MAGIC);
    out.extend_from_slice(&DCMM_UUID_V1);

    let mut tracker = ChecksumSectionTracker::new();
    let mut out_tail = DcMixedTailState::Normal;
    let mut char_buf = [0u8; 24];
    let mut offset = DCMM_HEADER_LEN;
    while offset < bytes.len() {
        let Some(slice) = bytes.get(offset..) else {
            break;
        };
        if !tracker.escaped
            && slice.starts_with(&DC_203_BYTES)
            && !is_non_encapsulating_dc203_at(
                slice,
                false,
                tracker.resolver.as_ref(),
            )
        {
            out_tail.advance_binary_frame(out.len())?;
            let closed_section = tracker.on_binary_chunk(offset)?;
            let after_dc203 = offset.saturating_add(DC_203_BYTES.len());
            let Some(&type_byte) = bytes.get(after_dc203) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES.len().saturating_add(1),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            if matches!(type_byte, TYPE_LEGACY_TEXT | TYPE_LEGACY_SHA256) {
                return Err(DcMixedError::UnsupportedLegacyType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            if !matches!(
                type_byte,
                TYPE_BINARY | TYPE_BINARY_METADATA | TYPE_BINARY_SHA256
            ) {
                return Err(DcMixedError::InvalidEncapsulationType {
                    offset: after_dc203,
                    type_byte,
                }
                .into());
            }
            let size_start = after_dc203.saturating_add(1);
            let size_end = size_start.saturating_add(16);
            let Some(size_bytes) = bytes.get(size_start..size_end) else {
                return Err(DcMixedError::TruncatedEncapsulation {
                    offset,
                    expected: DC_203_BYTES.len().saturating_add(17),
                    available: bytes.len().saturating_sub(offset),
                }
                .into());
            };
            let mut size_buf = [0u8; 16];
            size_buf.copy_from_slice(size_bytes);
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(size_usize) = usize::try_from(size_u128) else {
                return Err(DcMixedError::SizeOverflow {
                    offset,
                    size: size_u128,
                }
                .into());
            };
            match type_byte {
                TYPE_BINARY => {
                    let payload_end = size_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(size_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_METADATA => {
                    let meta_len_end =
                        size_end.checked_add(16).ok_or_else(|| {
                            DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata length overflow".to_owned(),
                            }
                        })?;
                    let Some(meta_len_bytes) =
                        bytes.get(size_end..meta_len_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata length".to_owned(),
                        }
                        .into());
                    };
                    let mut meta_len_buf = [0u8; 16];
                    meta_len_buf.copy_from_slice(meta_len_bytes);
                    let meta_len =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                            .map_err(|_| DcMixedError::InvalidMetadata {
                                offset: size_end,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            })?;
                    let meta_end = meta_len_end
                        .checked_add(meta_len)
                        .ok_or_else(|| DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Metadata length overflow".to_owned(),
                        })?;
                    let Some(meta_dctf) = bytes.get(meta_len_end..meta_end)
                    else {
                        return Err(DcMixedError::InvalidMetadata {
                            offset: size_end,
                            message: "Truncated metadata".to_owned(),
                        }
                        .into());
                    };
                    let meta_dcstr =
                        DcStr::from_bytes(meta_dctf).map_err(|source| {
                            DcMixedError::InvalidUtf8e128 {
                                offset: meta_len_end
                                    .saturating_add(source.valid_up_to()),
                                source,
                            }
                        })?;
                    let payload_end = meta_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(meta_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut meta_dcutf = Vec::with_capacity(meta_dcstr.len());
                    for ch in meta_dcstr.chars() {
                        let n = encode_utf_8e_128_buf(&mut char_buf, ch.0);
                        if let Some(s) = char_buf.get(..n) {
                            meta_dcutf.extend_from_slice(s);
                        }
                    }
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed.recompute_typed_digest(
                            meta_dcstr,
                            payload,
                            offset,
                            tracker.resolver.as_ref(),
                        )?;
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY_METADATA);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(
                            &u128::try_from(meta_dcutf.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&meta_dcutf);
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY_METADATA);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(
                            &u128::try_from(meta_dcutf.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&meta_dcutf);
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                TYPE_BINARY_SHA256 => {
                    let sha_end = size_end.saturating_add(32);
                    let Some(sha_slice) = bytes.get(size_end..sha_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: sha_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let mut expected_sha = [0u8; 32];
                    expected_sha.copy_from_slice(sha_slice);
                    let payload_end = sha_end.checked_add(size_usize).ok_or(
                        DcMixedError::SizeOverflow {
                            offset,
                            size: size_u128,
                        },
                    )?;
                    let Some(payload) = bytes.get(sha_end..payload_end) else {
                        return Err(DcMixedError::TruncatedEncapsulation {
                            offset,
                            expected: payload_end.saturating_sub(offset),
                            available: bytes.len().saturating_sub(offset),
                        }
                        .into());
                    };
                    let dst_encap_start = out.len();
                    if let Some(closed) = closed_section {
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(payload, offset)?;
                        let new_sha = Sha256::digest(new_digest);
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY_SHA256);
                        out.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(new_sha.as_slice());
                        out.extend_from_slice(&new_digest);
                    } else {
                        out.extend_from_slice(&DC_203_BYTES_V1);
                        out.push(LEGACY_TYPE_BINARY_SHA256);
                        out.extend_from_slice(
                            &u128::try_from(payload.len())?.to_be_bytes(),
                        );
                        out.extend_from_slice(&expected_sha);
                        out.extend_from_slice(payload);
                    }
                    if tracker.has_active_section() {
                        if let (Some(src_encap), Some(dst_encap)) = (
                            bytes.get(offset..payload_end),
                            out.get(dst_encap_start..),
                        ) {
                            tracker
                                .update_active_sections(src_encap, dst_encap);
                        }
                    }
                    offset = payload_end;
                }
                _ => {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: after_dc203,
                        type_byte,
                    }
                    .into());
                }
            }
        } else {
            let Some((val, char_len)) = decode_dctf_buf(slice) else {
                return Err(DcMixedError::InvalidUtf8e128 {
                    offset,
                    source: DcUtfError {
                        valid_up_to: 0,
                        error_len: determine_dctf_error_len(slice),
                    },
                }
                .into());
            };
            let dst_start = out.len();
            let n = encode_utf_8e_128_buf(&mut char_buf, val);
            let first_byte = char_buf.first().copied().unwrap_or(0);
            out_tail.advance_char_with_mode(
                dst_start,
                DcChar(val),
                first_byte,
                tracker.resolver.as_ref(),
                true,
            )?;
            if let Some(s) = char_buf.get(..n) {
                out.extend_from_slice(s);
            }
            let dst_end = out.len();
            let next_offset = offset.saturating_add(char_len);
            if let (Some(src_char), Some(dst_char)) =
                (bytes.get(offset..next_offset), out.get(dst_start..dst_end))
            {
                tracker.on_char(DcChar(val), src_char, dst_char, offset)?;
            }
            offset = next_offset;
        }
    }
    tracker.finish()?;

    Ok((out, ctb_formats_utilities::FormatLog::default()))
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
    use super::super::stream_copy::tests::OneByteReader;
    use ctb_formats_dcdata::dc_char::DcCharExt;


    #[crate::ctb_test]
    fn test_legacy_codec_conversion_fixture() -> Result<()> {
        let mut legacy = vec![
            0x44, 0x63, 0x4d, 0x4d, 0x00, 0xd5, 0xab, 0x81, 0x9e, 0x9b, 0x8e,
            0x4d, 0x61, 0xad, 0xbc, 0x93, 0x3e, 0x88, 0x51, 0xe7, 0x9a, 0x41,
            0xff, 0x87, 0x81, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xff, 0x84,
            0x84, 0x90, 0x83, 0x8b, 0x00,
        ];
        legacy.extend_from_slice(&3u128.to_be_bytes());
        legacy.extend_from_slice(&[0xff, 0x80, 0x41, 0x42]);

        let mut expected = vec![
            0x44, 0x63, 0x4d, 0x4d, 0x00, 0xb0, 0x32, 0x7a, 0x84, 0xb7, 0x45,
            0x49, 0x2c, 0xb3, 0x9d, 0x77, 0xc2, 0x82, 0x7e, 0x3a, 0x6f, 0x41,
            0xff, 0x81, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xf4, 0x90, 0x83,
            0x8b, 0x02,
        ];
        expected.extend_from_slice(&3u128.to_be_bytes());
        expected.extend_from_slice(&0u128.to_be_bytes());
        expected.extend_from_slice(&[0xff, 0x80, 0x41, 0x42]);

        let (converted, _) = dcmm1_to_dcmstring(&legacy)?;
        assert_eq!(converted.as_bytes(), expected);

        let mut malformed = legacy[..21].to_vec();
        malformed.extend_from_slice(&[0xe1, 0x80, 0x41]);
        let error = dcmm1_to_dcmstring(&malformed).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<DcMixedError>(),
            Some(DcMixedError::InvalidUtf8e128 { offset: 21, .. })
        ));

        let options = DcmmStreamOptions { best_effort: true };
        let (recovered, log) =
            dcmm1_to_dcmstring_with_options(&malformed, &options)?;
        assert_eq!(recovered.payload_bytes(), &[0xef, 0xbf, 0xbd, 0x41]);
        assert!(log.has_warnings());

        malformed.pop();
        let (recovered, log) =
            dcmm1_to_dcmstring_with_options(&malformed, &options)?;
        assert_eq!(recovered.payload_bytes(), &[0xef, 0xbf, 0xbd]);
        assert!(log.has_warnings());
        Ok(())
    }


    #[crate::ctb_test]
    fn test_conversion_rejects_unrepresentable_dc_sequences() -> Result<()> {
        let mut text = DcString::new();
        for dc in [314, 999, 203, 127] {
            text.push(DcChar::from_short(dc));
        }
        DcMstring::from_dc_string(&text).unwrap_err();
        Ok(())
    }

    #[crate::ctb_test]
    fn test_conversion_preserves_checksum_metadata() -> Result<()> {
        let mut mixed = DcMstring::new();
        mixed.push_binary_with_sha256(b"payload").unwrap();
        validate_dcmst(mixed.as_bytes())?;
        let text = mixed.to_dc_string()?;
        let restored = DcMstring::from_dc_string(&text)?;
        validate_dcmst(restored.as_bytes())?;
        assert_eq!(restored.as_bytes(), mixed.as_bytes());
        assert!(restored.chunks().all(|chunk| chunk.verify_checksum()));
        assert_eq!(restored.to_dc_string()?.as_bytes(), text.as_bytes());
        let (bytes, _) = crate::converters::utf8::dcmstring_to_dcutf(&mixed)?;
        let (imported, _) =
            crate::converters::utf8::dcutf_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) =
            crate::converters::dctext::dcmstring_to_dctext(&mixed)?;
        let (imported, _) =
            crate::converters::dctext::dctext_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::dcts::dcmstring_to_dcts(&mixed)?;
        let (imported, _) = crate::converters::dcts::dcts_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::dcal::dcmstring_to_dcal(&mixed)?;
        let (imported, _) = crate::converters::dcal::dcal_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let (bytes, _) = crate::converters::eite::dcmstring_to_dcil(&mixed)?;
        let (imported, _) = crate::converters::eite::dcil_to_dcmstring(&bytes)?;
        assert_eq!(imported.as_bytes(), mixed.as_bytes());
        let mut binary = DcMstring::new();
        binary.push_binary(b"payload");
        let (exported, _) =
            crate::converters::utf8::dcmstring_to_dcutf(&binary)?;
        let (imported, _) =
            crate::converters::utf8::dcutf_to_dcmstring(&exported)?;
        assert_eq!(imported.as_bytes(), binary.as_bytes());
        Ok(())
    }


    #[crate::ctb_test]
    fn test_dcmm1_and_dcmstring_checksummed_section_conversion() -> Result<()> {
        use ctb_formats_dcdata::dc::{
            DC_BEGIN_CHECKSUMMED_SECTION, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
            DC_BOOLEAN_FALSE, DC_BOOLEAN_TRUE, DC_END_CHECKSUMMED_SECTION,
            DC_END_KV_MAP, DC_END_KV_PAIR, DC_LIST_ELEMENT_SEPARATOR,
            DC_SECTION_DIGEST,
        };
        const DC_TYPE_WILDCARD: DcChar = DcChar::from_short(275);

        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let body_start = doc.len();
        doc.push_char(DC_BEGIN_KV_MAP);
        doc.push_char(DC_TYPE_WILDCARD);
        doc.push_char(DC_TYPE_WILDCARD);
        doc.push_char(DC_BEGIN_KV_PAIR);
        doc.push_char(DC_BOOLEAN_TRUE);
        doc.push_char(DC_LIST_ELEMENT_SEPARATOR);
        doc.push_char(DC_BOOLEAN_FALSE);
        doc.push_char(DC_END_KV_PAIR);
        doc.push_char(DC_END_KV_MAP);
        let body_end = doc.len();
        doc.push_char(DC_END_CHECKSUMMED_SECTION);
        let digest =
            ctb_formats_checksum::sha256(&doc.as_bytes()[body_start..body_end]);
        doc.push_char(DC_SECTION_DIGEST);
        doc.push_checksum(ctb_utilities::format_id::DC_SHA256, &digest)?;

        crate::navigator::validate_dc_mixed_strict(&doc)?;

        let (dcmm1_bytes, _) = dcmstring_to_dcmm1(&doc)?;
        // DcMixed1 uses 6-byte DcUtf sequences for short Dcs instead of 4-byte DcTF sequences,
        // so the serialized section body is longer in DcMixed1 than in DcMixed2.
        assert!(dcmm1_bytes.len() > doc.len());

        let (restored, _) = dcmm1_to_dcmstring(&dcmm1_bytes)?;
        crate::navigator::validate_dc_mixed_strict(&restored)?;
        assert_eq!(restored.as_bytes(), doc.as_bytes());

        // Also verify bounded-memory streaming of DcMixed1 (with 1-byte fragmented reads)
        // produces the exact same DcMixed2 output and recomputed section checksum.
        let mut one_byte_reader = OneByteReader {
            slice: &dcmm1_bytes,
        };
        let mut streamed_out = Vec::new();
        let written = validate_and_copy_dcmm_stream(
            &mut one_byte_reader,
            &mut streamed_out,
        )?;
        assert_eq!(written, u64::try_from(doc.len())?);
        assert_eq!(streamed_out.as_slice(), doc.as_bytes());

        // Tamper with the last byte of the digest in DcMixed1 and verify
        // dcmm1_to_dcmstring rejects the corrupted section checksum.
        let mut corrupted_dcmm1 = dcmm1_bytes.clone();
        let last_dcmm1 = corrupted_dcmm1.len() - 1;
        corrupted_dcmm1[last_dcmm1] ^= 0xFF;
        let err = dcmm1_to_dcmstring(&corrupted_dcmm1).unwrap_err();
        assert!(
            format!("{err:#}").contains("Section checksum mismatch"),
            "unexpected error: {err:#}"
        );

        // Tamper with the last byte of the digest in DcMstring and verify
        // dcmstring_to_dcmm1 rejects the corrupted section checksum.
        let mut corrupted_doc_bytes = doc.as_bytes().to_vec();
        let last_v2 = corrupted_doc_bytes.len() - 1;
        corrupted_doc_bytes[last_v2] ^= 0xFF;
        let corrupted_doc = DcMstring::from_bytes(corrupted_doc_bytes)?;
        let err_v2 = dcmstring_to_dcmm1(&corrupted_doc).unwrap_err();
        assert!(
            format!("{err_v2:#}").contains("Section checksum mismatch"),
            "unexpected error: {err_v2:#}"
        );

        // Build a section with an unsupported digest algorithm (Md5, format Dc 217) and verify
        // dcmstring_to_dcmm1 rejects it explicitly.
        let mut unsupported_doc = DcMstring::new();
        unsupported_doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        unsupported_doc.push_char(DC_BOOLEAN_TRUE);
        unsupported_doc.push_char(DC_END_CHECKSUMMED_SECTION);
        unsupported_doc.push_char(DC_SECTION_DIGEST);
        unsupported_doc.push_checksum(DcChar::from_format(217), &[0u8; 16])?;
        dcmstring_to_dcmm1(&unsupported_doc).unwrap_err();

        // Quoted checksummed section inside a literal frame (260..261) must also have
        // its digest verified and recomputed across DcMixed2 <-> DcMixed1 conversion.
        let mut quoted_doc = DcMstring::new();
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_BEGIN_LITERAL);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_BEGIN_TYPE_DEF);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_TYPE_STRING);
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_END_TYPE_DEF);
        quoted_doc.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let quoted_body_start = quoted_doc.len();
        quoted_doc.push_char(DC_BOOLEAN_TRUE);
        let quoted_body_end = quoted_doc.len();
        let quoted_digest = ctb_formats_checksum::sha256(
            &quoted_doc.as_bytes()[quoted_body_start..quoted_body_end],
        );
        quoted_doc.push_char(DC_END_CHECKSUMMED_SECTION);
        quoted_doc.push_char(DC_SECTION_DIGEST);
        quoted_doc.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &quoted_digest,
        )?;
        quoted_doc.push_char(ctb_formats_dcdata::dc::DC_END_LITERAL);

        let (quoted_dcmm1, _) = dcmstring_to_dcmm1(&quoted_doc)?;
        assert_ne!(quoted_dcmm1.as_slice(), quoted_doc.as_bytes());
        let (quoted_roundtrip, _) = dcmm1_to_dcmstring(&quoted_dcmm1)?;
        assert_eq!(quoted_roundtrip.as_bytes(), quoted_doc.as_bytes());

        // Unclosed inner container inside a checksummed section must fail conversion
        // rather than truncating the container stack and hashing a partial span.
        let mut unclosed_inner = DcMstring::new();
        unclosed_inner.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        let unclosed_start = unclosed_inner.len();
        unclosed_inner.push_char(ctb_formats_dcdata::dc::DC_BEGIN_LIST);
        unclosed_inner.push_char(DC_BOOLEAN_TRUE);
        let unclosed_end = unclosed_inner.len();
        let unclosed_digest = ctb_formats_checksum::sha256(
            &unclosed_inner.as_bytes()[unclosed_start..unclosed_end],
        );
        unclosed_inner.push_char(DC_END_CHECKSUMMED_SECTION);
        unclosed_inner.push_char(DC_SECTION_DIGEST);
        unclosed_inner.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &unclosed_digest,
        )?;
        dcmstring_to_dcmm1(&unclosed_inner).unwrap_err();

        Ok(())
    }

    #[crate::ctb_test]
    fn test_navigator_dcmm1_file_read_span_as_mstring() -> Result<()> {
        use ctb_formats_dcdata::dc::{DC_BEGIN_IDENTIFIER, DC_END_IDENTIFIER};

        let mut doc = DcMstring::new();
        doc.push_char(DC_BEGIN_IDENTIFIER);
        doc.push_str("legacy_span");
        doc.push_char(DC_END_IDENTIFIER);

        let (dcmm1_bytes, _) = dcmstring_to_dcmm1(&doc)?;
        let temp_dir = tempfile::tempdir()?;
        let file_path = temp_dir.path().join("legacy.dcmm");
        std::fs::write(&file_path, &dcmm1_bytes)?;

        let file = std::fs::File::open(&file_path)?;
        let mut nav =
            crate::navigator::DcDocumentNavigator::from_dcmm_file(file, 0)?;
        assert!(nav.is_v1_encoding());
        let stub = nav
            .next_sibling_stub(&crate::DcProjectionPolicy::strict())?
            .expect("Expected identifier stub");
        let span_mstr = nav.read_span_as_mstring(stub.outer_span)?;
        assert_eq!(span_mstr.payload_bytes(), doc.payload_bytes());
        Ok(())
    }
}
