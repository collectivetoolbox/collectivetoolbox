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

//! Streaming `DcMixed1`/`DcMixed2` and `DcTF`/`DcUtf` character decoder state machines.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Expected `DcMixed` header version when streaming a `.dcmm` / `.ctbnbdl`
/// input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DcmmVersionExpectation {
    /// Accept `DcMixed3` (`DCMM_UUID_V3`), legacy `DcMixed2` (`DCMM_UUID_V2`),
    /// or legacy `DcMixed1` (`DCMM_UUID_V1`).
    Any,
    /// Expect legacy `DcMixed1` (`DCMM_UUID_V1`).
    V1Only,
    /// Expect legacy `DcMixed2` (`DCMM_UUID_V2`).
    V2Only,
    /// Expect `DcMixed3` (`DCMM_UUID_V3`).
    V3Only,
}

const SMALL_STREAM_ENCAP_THRESHOLD: usize = 64 * 1024;
const STREAM_BASE64_TRIPLET_CHUNK: usize = 48 * 1024;

#[expect(
    clippy::too_many_arguments,
    reason = "Streaming large binary encapsulation carries stream state, hashers, and callback"
)]
fn stream_large_encapsulation_to_chars<R: std::io::Read, F>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
    eof_reached: &mut bool,
    payload_size: usize,
    total_hdr_len: usize,
    enc_start: usize,
    metadata: &DcStr,
    policy: &crate::DcProjectionPolicy,
    resolver: &dyn crate::SyntaxRuleResolver,
    mut hasher: Option<&mut ctb_formats_checksum::StreamingHasher>,
    mut section_tracker: Option<&mut ChecksumSectionTracker>,
    stream_offset: &mut usize,
    options: &DcmmStreamOptions,
    log: &mut ctb_formats_utilities::FormatLog,
    on_char: &mut F,
) -> Result<()>
where
    F: FnMut(DcChar) -> Result<()>,
{
    crate::encapsulation::emit_encapsulation_prefix_chars(
        payload_size,
        metadata,
        policy,
        resolver,
        on_char,
    )?;

    let mut remaining = payload_size;
    let mut triplet_rem = [0u8; 3];
    let mut triplet_rem_len = 0usize;
    let mut work = Vec::with_capacity(
        STREAM_BASE64_TRIPLET_CHUNK.saturating_add(3),
    );
    let mut io_chunk = vec![0u8; STREAM_BASE64_TRIPLET_CHUNK];

    while remaining > 0 {
        work.clear();
        if let Some(rem_slice) = triplet_rem.get(..triplet_rem_len) {
            work.extend_from_slice(rem_slice);
        }
        triplet_rem_len = 0;

        let read_bytes = if !buffer.is_empty() {
            let to_take = remaining.min(buffer.len());
            if let Some(slice) = buffer.get(..to_take) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut()
                    && t.has_active_section()
                {
                    t.update_active_sections(slice, slice);
                }
                work.extend_from_slice(slice);
            }
            buffer.drain(..to_take);
            to_take
        } else {
            let to_read = remaining.min(io_chunk.len());
            let Some(slot) = io_chunk.get_mut(..to_read) else {
                break;
            };
            let n = reader.read(slot)?;
            if n == 0 {
                *eof_reached = true;
                break;
            }
            if let Some(slice) = io_chunk.get(..n) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut()
                    && t.has_active_section()
                {
                    t.update_active_sections(slice, slice);
                }
                work.extend_from_slice(slice);
            }
            n
        };

        *stream_offset = stream_offset.saturating_add(read_bytes);
        remaining = remaining.saturating_sub(read_bytes);

        let rem_mod =
            work.len().checked_rem(3).context("Base64 triplet modulus")?;
        let full_triplets_end = work.len().saturating_sub(rem_mod);
        if let Some(full_slice) = work.get(..full_triplets_end) {
            crate::encapsulation::emit_encapsulation_body_chunk_chars(
                full_slice, on_char,
            )?;
        }
        if let (Some(tail), Some(dst)) = (
            work.get(full_triplets_end..),
            triplet_rem.get_mut(..rem_mod),
        ) {
            dst.copy_from_slice(tail);
            triplet_rem_len = rem_mod;
        }
    }

    if remaining > 0 {
        if !options.best_effort {
            return Err(DcMixedError::TruncatedEncapsulation {
                offset: enc_start,
                expected: total_hdr_len.saturating_add(payload_size),
                available: total_hdr_len
                    .saturating_add(payload_size.saturating_sub(remaining)),
            }
            .into());
        }
        log.warn(&format!(
            "Truncated binary encapsulation at offset {enc_start}: missing {remaining} bytes"
        ));
    }

    if triplet_rem_len > 0
        && let Some(final_slice) = triplet_rem.get(..triplet_rem_len)
    {
        crate::encapsulation::emit_encapsulation_body_chunk_chars(
            final_slice,
            on_char,
        )?;
    }

    on_char(DC_END_ENCAPSULATION_BINARY)
}

/// Streams a `DcMixed` (`DcMixed2` or legacy `DcMixed1`) document from `reader`
/// and yields every projected [`DcChar`] in bounded `O(1)` memory without
/// buffering the document in a `DcMstring` or `DcString`.
#[expect(
    clippy::too_many_lines,
    reason = "Streaming DcMixed1/DcMixed2 state machine handles header resync, v1 section digests, and 3 encapsulation types"
)]
pub fn stream_dcmm_chars_with_options<R: std::io::Read, F>(
    reader: &mut R,
    version: DcmmVersionExpectation,
    options: &DcmmStreamOptions,
    policy: &crate::DcProjectionPolicy,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(DcChar) -> Result<()>,
{
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut stream_offset: usize = 0;

    let mut header_buf = [0u8; DCMM_HEADER_LEN];
    let mut header_read = 0usize;
    while header_read < DCMM_HEADER_LEN {
        let Some(slot) = header_buf.get_mut(header_read..) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            break;
        }
        header_read = header_read.saturating_add(n);
    }

    let mut buffer: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut eof_reached = header_read < DCMM_HEADER_LEN;
    let mut stream_ver = match version {
        DcmmVersionExpectation::V1Only => DcmmVersion::V1,
        DcmmVersionExpectation::V2Only => DcmmVersion::V2,
        DcmmVersionExpectation::Any | DcmmVersionExpectation::V3Only => {
            DcmmVersion::V3
        }
    };
    let mut had_valid_initial_header = false;

    if header_read < DCMM_HEADER_LEN {
        if !options.best_effort {
            return Err(DcMixedError::TooShort { len: header_read }.into());
        }
        log.warn(
            "Missing or invalid DcMixed magic header at offset 0; reading in permissive mode",
        );
        if let Some(leftover) = header_buf.get(..header_read) {
            buffer.extend_from_slice(leftover);
        }
    } else {
        let magic_matches =
            header_buf.get(..5).is_some_and(|m| m == DCMM_MAGIC);
        let uuid_v3_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID_V3);
        let uuid_v2_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID_V2);
        let uuid_v1_matches =
            header_buf.get(5..21).is_some_and(|u| u == DCMM_UUID_V1);

        if !options.best_effort {
            if !magic_matches {
                let mut found = [0u8; 5];
                if let Some(m) = header_buf.get(..5) {
                    found.copy_from_slice(m);
                }
                return Err(DcMixedError::InvalidMagic { found }.into());
            }
            let valid_uuid = match version {
                DcmmVersionExpectation::Any => {
                    if uuid_v3_matches {
                        stream_ver = DcmmVersion::V3;
                        true
                    } else if uuid_v2_matches {
                        stream_ver = DcmmVersion::V2;
                        true
                    } else if uuid_v1_matches {
                        stream_ver = DcmmVersion::V1;
                        true
                    } else {
                        false
                    }
                }
                DcmmVersionExpectation::V1Only => {
                    stream_ver = DcmmVersion::V1;
                    uuid_v1_matches
                }
                DcmmVersionExpectation::V2Only => {
                    stream_ver = DcmmVersion::V2;
                    uuid_v2_matches
                }
                DcmmVersionExpectation::V3Only => {
                    stream_ver = DcmmVersion::V3;
                    uuid_v3_matches
                }
            };
            if !valid_uuid {
                let mut found = [0u8; 16];
                if let Some(u) = header_buf.get(5..21) {
                    found.copy_from_slice(u);
                }
                return Err(DcMixedError::InvalidUuid { found }.into());
            }
            had_valid_initial_header = true;
            stream_offset = DCMM_HEADER_LEN;
        } else if magic_matches {
            if uuid_v3_matches {
                if version != DcmmVersionExpectation::Any
                    && version != DcmmVersionExpectation::V3Only
                {
                    log.warn(
                        "Found DcMixed3 UUID at offset 5 differing from expectation; decoding as DcMixed3",
                    );
                }
                stream_ver = DcmmVersion::V3;
                had_valid_initial_header = true;
            } else if uuid_v2_matches {
                if version == DcmmVersionExpectation::V1Only
                    || version == DcmmVersionExpectation::V3Only
                {
                    log.warn(
                        "Found DcMixed2 UUID at offset 5 differing from expectation; decoding as DcMixed2",
                    );
                }
                stream_ver = DcmmVersion::V2;
                had_valid_initial_header = true;
            } else if uuid_v1_matches {
                if version == DcmmVersionExpectation::V2Only
                    || version == DcmmVersionExpectation::V3Only
                {
                    log.warn(
                        "Found DcMixed1 UUID at offset 5 differing from expectation; decoding as DcMixed1",
                    );
                }
                stream_ver = DcmmVersion::V1;
                had_valid_initial_header = true;
            } else {
                log.warn(
                    "Corrupted DcMixed header UUID at offset 5; synthesizing valid header",
                );
            }
            stream_offset = DCMM_HEADER_LEN;
        } else {
            log.warn(
                "Missing or invalid DcMixed magic header at offset 0; reading in permissive mode",
            );
            buffer.extend_from_slice(&header_buf);
        }
    }

    let mut tracker = ChecksumSectionTracker::new();
    let empty_meta = DcString::new();
    let mut escaped = false;

    loop {
        if buffer.len() < 32 && !eof_reached {
            refill_stream_buffer(
                reader,
                &mut buffer,
                64 * 1024,
                &mut eof_reached,
            )?;
        }
        if buffer.is_empty() && eof_reached {
            break;
        }

        if !had_valid_initial_header && options.best_effort {
            if !eof_reached
                && buffer.len() < DCMM_HEADER_LEN
                && (buffer.starts_with(&DCMM_MAGIC)
                    || DCMM_MAGIC.starts_with(&buffer))
            {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    DCMM_HEADER_LEN,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() >= DCMM_HEADER_LEN
                && buffer.get(..5) == Some(DCMM_MAGIC.as_slice())
            {
                if buffer.get(5..21) == Some(DCMM_UUID_V3.as_slice()) {
                    log.warn(&format!(
                        "Found embedded DcMixed3 header at offset {stream_offset}; aligning stream"
                    ));
                    stream_ver = DcmmVersion::V3;
                    escaped = false;
                    stream_offset =
                        stream_offset.saturating_add(DCMM_HEADER_LEN);
                    buffer.drain(..DCMM_HEADER_LEN);
                    continue;
                } else if buffer.get(5..21) == Some(DCMM_UUID_V2.as_slice()) {
                    log.warn(&format!(
                        "Found embedded DcMixed2 header at offset {stream_offset}; aligning stream"
                    ));
                    stream_ver = DcmmVersion::V2;
                    escaped = false;
                    stream_offset =
                        stream_offset.saturating_add(DCMM_HEADER_LEN);
                    buffer.drain(..DCMM_HEADER_LEN);
                    continue;
                } else if buffer.get(5..21) == Some(DCMM_UUID_V1.as_slice()) {
                    log.warn(&format!(
                        "Found embedded DcMixed1 header at offset {stream_offset}; aligning stream"
                    ));
                    stream_ver = DcmmVersion::V1;
                    escaped = false;
                    stream_offset =
                        stream_offset.saturating_add(DCMM_HEADER_LEN);
                    buffer.drain(..DCMM_HEADER_LEN);
                    continue;
                }
            }
        }

        let is_v1 = stream_ver == DcmmVersion::V1;
        let dc203_bytes: &[u8] = if is_v1 {
            &DC_203_BYTES_V1
        } else {
            &DC_203_BYTES
        };
        let dc203_len = dc203_bytes.len();
        let encap_type_idx = dc203_len;
        let encap_size_start = dc203_len.saturating_add(1);
        let encap_size_end = encap_size_start.saturating_add(16);
        let encap_sha256_end = encap_size_end.saturating_add(32);
        let encap_meta_len_end = encap_size_end.saturating_add(16);

        if !eof_reached
            && !escaped
            && (buffer.starts_with(dc203_bytes)
                || dc203_bytes.starts_with(&buffer))
        {
            refill_stream_buffer(
                reader,
                &mut buffer,
                dc203_len.saturating_add(24),
                &mut eof_reached,
            )?;
        }

        let is_encapsulation = !escaped
            && buffer.starts_with(dc203_bytes)
            && !is_non_encapsulating_dc203_at_version(
                &buffer,
                stream_ver,
                tracker.resolver.as_ref(),
            );

        if is_encapsulation {
            let enc_start = stream_offset;
            let closed_section = if is_v1 && !options.best_effort {
                tracker.on_binary_chunk(enc_start)?
            } else {
                None
            };

            if buffer.len() < encap_size_start && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_start,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_start {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_start,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
                break;
            }

            let Some(&type_byte) = buffer.get(encap_type_idx) else {
                unreachable!()
            };
            let (legacy1, legacy4, t_bin, t_meta, t_sha) =
                if stream_ver == DcmmVersion::V3 {
                    (
                        TYPE_LEGACY_TEXT,
                        TYPE_LEGACY_SHA256,
                        TYPE_BINARY,
                        TYPE_BINARY_METADATA,
                        TYPE_BINARY_SHA256,
                    )
                } else {
                    (
                        LEGACY_TYPE_LEGACY_TEXT,
                        LEGACY_TYPE_LEGACY_SHA256,
                        LEGACY_TYPE_BINARY,
                        LEGACY_TYPE_BINARY_METADATA,
                        LEGACY_TYPE_BINARY_SHA256,
                    )
                };
            let effective_type = if type_byte == legacy1 || type_byte == legacy4
            {
                if !options.best_effort {
                    return Err(DcMixedError::UnsupportedLegacyType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Unsupported legacy encapsulation type 0x{type_byte:02X} at offset {}; treating as binary",
                    enc_start.saturating_add(encap_type_idx)
                ));
                if type_byte == legacy4 {
                    TYPE_BINARY_SHA256
                } else {
                    TYPE_BINARY
                }
            } else if type_byte == t_bin {
                TYPE_BINARY
            } else if type_byte == t_meta {
                TYPE_BINARY_METADATA
            } else if type_byte == t_sha {
                TYPE_BINARY_SHA256
            } else {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Invalid encapsulation type byte {type_byte} at offset {}; substituting replacement character",
                    enc_start.saturating_add(encap_type_idx)
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(dc203_len);
                buffer.drain(..dc203_len);
                continue;
            };

            if buffer.len() < encap_size_end && !eof_reached {
                refill_stream_buffer(
                    reader,
                    &mut buffer,
                    encap_size_end,
                    &mut eof_reached,
                )?;
            }
            if buffer.len() < encap_size_end {
                if !options.best_effort {
                    return Err(DcMixedError::TruncatedEncapsulation {
                        offset: enc_start,
                        expected: encap_size_end,
                        available: buffer.len(),
                    }
                    .into());
                }
                log.warn(&format!(
                    "Truncated binary encapsulation header at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                let drain_len = dc203_len.min(buffer.len());
                stream_offset = stream_offset.saturating_add(drain_len);
                buffer.drain(..drain_len);
                continue;
            }

            let mut size_buf = [0u8; 16];
            if let Some(s) = buffer.get(encap_size_start..encap_size_end) {
                size_buf.copy_from_slice(s);
            }
            let size_u128 = u128::from_be_bytes(size_buf);
            let Ok(payload_size) = usize::try_from(size_u128) else {
                if !options.best_effort {
                    return Err(DcMixedError::SizeOverflow {
                        offset: enc_start,
                        size: size_u128,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Binary encapsulation size {size_u128} overflows memory at offset {enc_start}; substituting replacement character"
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(dc203_len);
                buffer.drain(..dc203_len);
                continue;
            };

            match effective_type {
                TYPE_BINARY => {
                    let total_hdr_len = encap_size_end;
                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated binary encapsulation at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };
                        if let Some(closed) = closed_section {
                            let new_digest = closed
                                .recompute_untyped_sha256_digest(
                                    payload, enc_start,
                                )?;
                            if is_v1 && tracker.has_active_section() {
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_SIZE_END
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                &empty_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            if is_v1 && !options.best_effort && tracker.has_active_section() {
                                let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                                if let Some(slot) = dst_hdr.get_mut(..4) {
                                    slot.copy_from_slice(&DC_203_BYTES);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                    *slot = TYPE_BINARY;
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                    slot.copy_from_slice(&size_buf);
                                }
                                if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                    tracker.update_active_sections(src_hdr, &dst_hdr);
                                }
                                tracker.update_active_sections(payload, payload);
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                &empty_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        if is_v1 && !options.best_effort && tracker.has_active_section() {
                            let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                *slot = TYPE_BINARY;
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker.update_active_sections(src_hdr, &dst_hdr);
                            }
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            &empty_meta,
                            policy,
                            resolver.as_ref(),
                            None,
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                    }
                }
                TYPE_BINARY_SHA256 => {
                    let total_hdr_len = encap_sha256_end;
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_hdr_len,
                                available: buffer.len(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated SHA-256 encapsulation header at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let mut expected_sha = [0u8; 32];
                    if let Some(sha_slice) =
                        buffer.get(encap_size_end..encap_sha256_end)
                    {
                        expected_sha.copy_from_slice(sha_slice);
                    }
                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated SHA-256 encapsulation payload at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };
                        let actual = Sha256::digest(payload);
                        let sha_matches =
                            actual.as_slice() == expected_sha.as_slice();
                        if !sha_matches && !options.best_effort {
                            let mut actual_arr = [0u8; 32];
                            actual_arr.copy_from_slice(actual.as_slice());
                            return Err(DcMixedError::ChecksumMismatch {
                                offset: enc_start,
                                expected: expected_sha,
                                actual: actual_arr,
                            }
                            .into());
                        }
                        if let Some(closed) = closed_section {
                            let new_digest = closed
                                .recompute_untyped_sha256_digest(
                                    payload, enc_start,
                                )?;
                            let new_sha = Sha256::digest(new_digest);
                            let mut new_sha_arr = [0_u8; 32];
                            new_sha_arr.copy_from_slice(new_sha.as_slice());
                            if is_v1 && tracker.has_active_section() {
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_SHA256_END
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY_SHA256);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(&new_sha_arr);
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            let meta = crate::encapsulation::checksum_text(
                                ctb_utilities::format_id::DC_SHA256,
                                &new_sha_arr,
                            )?;
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                &meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            if is_v1 && !options.best_effort && tracker.has_active_section() {
                                let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                                if let Some(slot) = dst_hdr.get_mut(..4) {
                                    slot.copy_from_slice(&DC_203_BYTES);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                    *slot = TYPE_BINARY_SHA256;
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                    slot.copy_from_slice(&size_buf);
                                }
                                if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END) {
                                    slot.copy_from_slice(&expected_sha);
                                }
                                if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                    tracker.update_active_sections(src_hdr, &dst_hdr);
                                }
                                tracker.update_active_sections(payload, payload);
                            }
                            let owned_meta;
                            let meta_ref: &DcStr = if sha_matches {
                                owned_meta =
                                    crate::encapsulation::checksum_text(
                                        ctb_utilities::format_id::DC_SHA256,
                                        &expected_sha,
                                    )?;
                                &owned_meta
                            } else {
                                log.warn(&format!(
                                    "SHA-256 checksum mismatch at offset {enc_start}; preserving payload"
                                ));
                                &empty_meta
                            };
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                meta_ref,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        if is_v1 && !options.best_effort && tracker.has_active_section() {
                            let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX) {
                                *slot = TYPE_BINARY_SHA256;
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END) {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END) {
                                slot.copy_from_slice(&expected_sha);
                            }
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker.update_active_sections(src_hdr, &dst_hdr);
                            }
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);
                        let meta = crate::encapsulation::checksum_text(
                            ctb_utilities::format_id::DC_SHA256,
                            &expected_sha,
                        )?;
                        let mut hasher =
                            ctb_formats_checksum::StreamingHasher::new(
                                SupportedHashFormat::Sha256,
                            );
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            &meta,
                            policy,
                            resolver.as_ref(),
                            Some(&mut hasher),
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                        let actual_digest = hasher.finalize();
                        if actual_digest.as_slice() != expected_sha.as_slice() {
                            if !options.best_effort {
                                let mut actual_arr = [0u8; 32];
                                actual_arr.copy_from_slice(&actual_digest);
                                return Err(DcMixedError::ChecksumMismatch {
                                    offset: enc_start,
                                    expected: expected_sha,
                                    actual: actual_arr,
                                }
                                .into());
                            }
                            log.warn(&format!(
                                "SHA-256 checksum mismatch at offset {enc_start}; preserving payload"
                            ));
                        }
                    }
                }
                TYPE_BINARY_METADATA => {
                    if buffer.len() < encap_meta_len_end && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            encap_meta_len_end,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < encap_meta_len_end {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Truncated metadata length".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated encapsulation metadata length at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let mut meta_len_buf = [0u8; 16];
                    if let Some(s) =
                        buffer.get(encap_size_end..encap_meta_len_end)
                    {
                        meta_len_buf.copy_from_slice(s);
                    }
                    let Ok(meta_len) =
                        usize::try_from(u128::from_be_bytes(meta_len_buf))
                    else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Encapsulation metadata length overflows memory at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        stream_offset = stream_offset.saturating_add(dc203_len);
                        buffer.drain(..dc203_len);
                        continue;
                    };
                    let Some(total_hdr_len) =
                        encap_meta_len_end.checked_add(meta_len)
                    else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Metadata length overflow".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Encapsulation metadata length overflows offset at {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        stream_offset = stream_offset.saturating_add(dc203_len);
                        buffer.drain(..dc203_len);
                        continue;
                    };
                    if buffer.len() < total_hdr_len && !eof_reached {
                        refill_stream_buffer(
                            reader,
                            &mut buffer,
                            total_hdr_len,
                            &mut eof_reached,
                        )?;
                    }
                    if buffer.len() < total_hdr_len {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start,
                                message: "Truncated metadata".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated encapsulation metadata at offset {enc_start}; substituting replacement character"
                        ));
                        on_char(DcChar::from('\u{FFFD}'))?;
                        let drain_len = dc203_len.min(buffer.len());
                        stream_offset = stream_offset.saturating_add(drain_len);
                        buffer.drain(..drain_len);
                        continue;
                    }
                    let Some(meta_bytes) =
                        buffer.get(encap_meta_len_end..total_hdr_len)
                    else {
                        unreachable!()
                    };
                    let meta_owned: Option<DcString> = if is_v1 {
                        match DcString::from_dcutf(meta_bytes.to_vec()) {
                            Ok(s) => Some(s),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Corrupted encapsulation metadata encoding at offset {enc_start} ({source}); preserving raw payload"
                                ));
                                None
                            }
                        }
                    } else {
                        match DcStr::from_bytes(meta_bytes) {
                            Ok(s) => Some(s.to_owned()),
                            Err(source) => {
                                if !options.best_effort {
                                    return Err(
                                        DcMixedError::InvalidUtf8e128 {
                                            offset: enc_start
                                                .saturating_add(
                                                    encap_meta_len_end,
                                                )
                                                .saturating_add(
                                                    source.valid_up_to(),
                                                ),
                                            source,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "Corrupted encapsulation metadata encoding at offset {enc_start} ({source}); preserving raw payload"
                                ));
                                None
                            }
                        }
                    };

                    if payload_size <= SMALL_STREAM_ENCAP_THRESHOLD
                        || closed_section.is_some()
                    {
                        let total_len = total_hdr_len
                            .checked_add(payload_size)
                            .ok_or(DcMixedError::SizeOverflow {
                                offset: enc_start,
                                size: size_u128,
                            })?;
                        if buffer.len() < total_len && !eof_reached {
                            refill_stream_buffer(
                                reader,
                                &mut buffer,
                                total_len,
                                &mut eof_reached,
                            )?;
                        }
                        let available =
                            buffer.len().saturating_sub(total_hdr_len);
                        let actual_size = if payload_size > available {
                            if !options.best_effort {
                                return Err(
                                    DcMixedError::TruncatedEncapsulation {
                                        offset: enc_start,
                                        expected: total_len,
                                        available: buffer.len(),
                                    }
                                    .into(),
                                );
                            }
                            log.warn(&format!(
                                "Truncated encapsulation payload at offset {enc_start}: expected {payload_size} bytes, found {available}"
                            ));
                            available
                        } else {
                            payload_size
                        };
                        let actual_end =
                            total_hdr_len.saturating_add(actual_size);
                        let Some(payload) =
                            buffer.get(total_hdr_len..actual_end)
                        else {
                            unreachable!()
                        };

                        if let Some(closed) = closed_section {
                            let meta_ref = meta_owned.as_deref().context(
                                "Section digest metadata must be valid DcTF",
                            )?;
                            let new_digest = closed.recompute_typed_digest(
                                meta_ref,
                                payload,
                                enc_start,
                                tracker.resolver.as_ref(),
                            )?;
                            if is_v1 && tracker.has_active_section() {
                                let meta_dctf = meta_ref.as_bytes();
                                let mut dst_encap = Vec::with_capacity(
                                    ENCAP_META_LEN_END
                                        .saturating_add(meta_dctf.len())
                                        .saturating_add(new_digest.len()),
                                );
                                dst_encap.extend_from_slice(&DC_203_BYTES);
                                dst_encap.push(TYPE_BINARY_METADATA);
                                dst_encap.extend_from_slice(
                                    &u128::try_from(new_digest.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(
                                    &u128::try_from(meta_dctf.len())?
                                        .to_be_bytes(),
                                );
                                dst_encap.extend_from_slice(meta_dctf);
                                dst_encap.extend_from_slice(&new_digest);
                                if let Some(src_encap) =
                                    buffer.get(..actual_end)
                                {
                                    tracker.update_active_sections(
                                        src_encap, &dst_encap,
                                    );
                                }
                            }
                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                &new_digest,
                                meta_ref,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        } else {
                            let effective_meta: &DcStr =
                                if let Some(meta) = meta_owned.as_deref() {
                                    match crate::encapsulation::validate_metadata_with_policy_and_resolver(
                                        meta,
                                        payload,
                                        policy,
                                        tracker.resolver.as_ref(),
                                    ) {
                                        Ok(()) => meta,
                                        Err(err) => {
                                            if !options.best_effort {
                                                return Err(
                                                    DcMixedError::InvalidMetadata {
                                                        offset: enc_start,
                                                        message: format!("{err:#}"),
                                                    }
                                                    .into(),
                                                );
                                            }
                                            log.warn(&format!(
                                                "Invalid encapsulation metadata or checksum at offset {enc_start} ({err:#}); preserving raw payload"
                                            ));
                                            &empty_meta
                                        }
                                    }
                                } else {
                                    &empty_meta
                                };

                            if is_v1
                                && !options.best_effort
                                && tracker.has_active_section()
                            {
                                let meta_dctf = effective_meta.as_bytes();
                                let mut dst_hdr = Vec::with_capacity(
                                    ENCAP_META_LEN_END
                                        .saturating_add(meta_dctf.len()),
                                );
                                dst_hdr.extend_from_slice(&DC_203_BYTES);
                                dst_hdr.push(TYPE_BINARY_METADATA);
                                dst_hdr.extend_from_slice(&size_buf);
                                dst_hdr.extend_from_slice(
                                    &u128::try_from(meta_dctf.len())?
                                        .to_be_bytes(),
                                );
                                dst_hdr.extend_from_slice(meta_dctf);
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                                tracker.update_active_sections(payload, payload);
                            }

                            crate::encapsulation::try_for_each_text_char_with_policy_and_resolver(
                                payload,
                                effective_meta,
                                policy,
                                tracker.resolver.as_ref(),
                                &mut on_char,
                            )?;
                        }
                        stream_offset = stream_offset.saturating_add(actual_end);
                        buffer.drain(..actual_end);
                    } else {
                        let (effective_meta, checksum_spec): (
                            &DcStr,
                            Option<crate::encapsulation::ChecksumSpec>,
                        ) = if let Some(meta) = meta_owned.as_deref() {
                            match crate::encapsulation::parse_metadata_with_policy_and_resolver(
                                meta,
                                policy,
                                tracker.resolver.as_ref(),
                            ) {
                                Ok(parsed) => (meta, parsed.checksum_spec),
                                Err(err) => {
                                    if !options.best_effort {
                                        return Err(
                                            DcMixedError::InvalidMetadata {
                                                offset: enc_start,
                                                message: format!("{err:#}"),
                                            }
                                            .into(),
                                        );
                                    }
                                    log.warn(&format!(
                                        "Invalid encapsulation metadata at offset {enc_start} ({err:#}); preserving raw payload"
                                    ));
                                    (&empty_meta, None)
                                }
                            }
                        } else {
                            (&empty_meta, None)
                        };

                        if is_v1
                            && !options.best_effort
                            && tracker.has_active_section()
                        {
                            let meta_dctf = effective_meta.as_bytes();
                            let mut dst_hdr = Vec::with_capacity(
                                ENCAP_META_LEN_END
                                    .saturating_add(meta_dctf.len()),
                            );
                            dst_hdr.extend_from_slice(&DC_203_BYTES);
                            dst_hdr.push(TYPE_BINARY_METADATA);
                            dst_hdr.extend_from_slice(&size_buf);
                            dst_hdr.extend_from_slice(
                                &u128::try_from(meta_dctf.len())?.to_be_bytes(),
                            );
                            dst_hdr.extend_from_slice(meta_dctf);
                            if let Some(src_hdr) = buffer.get(..total_hdr_len) {
                                tracker
                                    .update_active_sections(src_hdr, &dst_hdr);
                            }
                        }

                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher = checksum_spec.as_ref().map(|spec| {
                            ctb_formats_checksum::StreamingHasher::new(
                                spec.algorithm,
                            )
                        });
                        let resolver = tracker.resolver.clone();
                        stream_large_encapsulation_to_chars(
                            reader,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            effective_meta,
                            policy,
                            resolver.as_ref(),
                            hasher.as_mut(),
                            (is_v1 && !options.best_effort)
                                .then_some(&mut tracker),
                            &mut stream_offset,
                            options,
                            &mut log,
                            &mut on_char,
                        )?;
                        if let (Some(h), Some(spec)) = (hasher, checksum_spec) {
                            let actual_digest = h.finalize();
                            if actual_digest != spec.expected_digest {
                                if !options.best_effort {
                                    return Err(DcMixedError::InvalidMetadata {
                                        offset: enc_start,
                                        message: format!(
                                            "Encapsulation checksum mismatch ({:?})",
                                            spec.algorithm
                                        ),
                                    }
                                    .into());
                                }
                                log.warn(&format!(
                                    "Encapsulation checksum mismatch ({:?}) at offset {enc_start}",
                                    spec.algorithm
                                ));
                            }
                        }
                    }
                }
                _ => unreachable!(),
            }
        } else {
            let mut pos = 0usize;
            let mut dctf_buf = [0u8; 24];
            while pos < buffer.len() {
                let Some(slice) = buffer.get(pos..) else {
                    break;
                };
                if pos > 0 && !had_valid_initial_header && options.best_effort {
                    if !eof_reached
                        && slice.len() < DCMM_HEADER_LEN
                        && (slice.starts_with(&DCMM_MAGIC)
                            || DCMM_MAGIC.starts_with(slice))
                    {
                        break;
                    }
                    if slice.len() >= DCMM_HEADER_LEN
                        && slice.get(..5) == Some(DCMM_MAGIC.as_slice())
                        && (slice.get(5..21) == Some(DCMM_UUID.as_slice())
                            || slice.get(5..21)
                                == Some(DCMM_UUID_V1.as_slice()))
                    {
                        break;
                    }
                }
                if pos > 0
                    && !escaped
                    && (slice.starts_with(dc203_bytes)
                        || (!eof_reached && dc203_bytes.starts_with(slice)))
                {
                    break;
                }
                let decoded = if is_v1 {
                    decode_utf_8e_128_buf(slice)
                } else {
                    decode_dctf_buf(slice)
                };
                if let Some((val, char_len)) = decoded {
                    let ch = DcChar(val);
                    escaped = !escaped
                        && ch.fills_role_with(
                            DcRole::Escape,
                            tracker.resolver.as_ref(),
                        );
                    if stream_ver == DcmmVersion::V1 && !options.best_effort {
                        let dctf_len = encode_dctf_buf(&mut dctf_buf, val);
                        if let (Some(src_char), Some(dst_char)) =
                            (slice.get(..char_len), dctf_buf.get(..dctf_len))
                        {
                            tracker.on_char(
                                ch,
                                src_char,
                                dst_char,
                                stream_offset.saturating_add(pos),
                            )?;
                        }
                    }
                    on_char(ch)?;
                    pos = pos.saturating_add(char_len);
                } else {
                    if !eof_reached && slice.len() < 24 {
                        break;
                    }
                    escaped = false;
                    let err_len = if is_v1 {
                        determine_utf_8e_128_error_len(slice)
                    } else {
                        determine_dctf_error_len(slice)
                    };
                    if !options.best_effort {
                        return Err(DcMixedError::InvalidUtf8e128 {
                            offset: stream_offset.saturating_add(pos),
                            source: DcUtfError {
                                valid_up_to: 0,
                                error_len: err_len,
                            },
                        }
                        .into());
                    }
                    if pos > 0 {
                        stream_offset = stream_offset.saturating_add(pos);
                        buffer.drain(..pos);
                        pos = 0;
                    }
                    // Reason for fallback: when error_len is None (incomplete sequence at end of stream), consume remaining bytes in best-effort recovery.
                    let step = err_len
                        .unwrap_or(buffer.len())
                        .max(1)
                        .min(buffer.len());
                    log.warn(&format!(
                        "Invalid {} byte sequence at offset {stream_offset} ({step} bytes); substituting U+FFFD",
                        if is_v1 { "DcUtf" } else { "DcTF" }
                    ));
                    on_char(DcChar::from('\u{FFFD}'))?;
                    stream_offset = stream_offset.saturating_add(step);
                    buffer.drain(..step);
                    continue;
                }
            }

            if pos > 0 {
                stream_offset = stream_offset.saturating_add(pos);
                buffer.drain(..pos);
            } else if eof_reached && !buffer.is_empty() {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidUtf8e128 {
                        offset: stream_offset,
                        source: DcUtfError {
                            valid_up_to: 0,
                            error_len: if is_v1 {
                                determine_utf_8e_128_error_len(&buffer)
                            } else {
                                determine_dctf_error_len(&buffer)
                            },
                        },
                    }
                    .into());
                }
                log.warn(&format!(
                    "Incomplete {} sequence at end of stream (offset {stream_offset})",
                    if is_v1 { "DcUtf" } else { "DcTF" }
                ));
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
            }
        }
    }

    if stream_ver == DcmmVersion::V1 && !options.best_effort {
        tracker.finish()?;
    }

    Ok(log)
}

/// Streams `DcTf` bytes (`is_dcutf = false`) or legacy `DcUtf` bytes
/// (`is_dcutf = true`) from `reader` and yields each decoded [`DcChar`] in
/// bounded `O(1)` memory.
pub fn stream_dctf_or_dcutf_chars_with_options<R: std::io::Read, F>(
    reader: &mut R,
    is_dcutf: bool,
    permissive: bool,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(DcChar) -> Result<()>,
{
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut buffer: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut eof_reached = false;
    let mut stream_offset = 0usize;

    loop {
        if buffer.len() < 24 && !eof_reached {
            refill_stream_buffer(
                reader,
                &mut buffer,
                64 * 1024,
                &mut eof_reached,
            )?;
        }
        if buffer.is_empty() && eof_reached {
            break;
        }
        let mut pos = 0usize;
        while pos < buffer.len() {
            let Some(slice) = buffer.get(pos..) else {
                break;
            };
            let decoded = if is_dcutf {
                decode_utf_8e_128_buf(slice)
            } else {
                decode_dctf_buf(slice)
            };
            if let Some((val, char_len)) = decoded {
                on_char(DcChar(val))?;
                pos = pos.saturating_add(char_len);
            } else {
                if !eof_reached && slice.len() < 24 {
                    break;
                }
                let err_len = if is_dcutf {
                    determine_utf_8e_128_error_len(slice)
                } else {
                    determine_dctf_error_len(slice)
                };
                if !permissive {
                    let err = DcUtfError {
                        valid_up_to: stream_offset.saturating_add(pos),
                        error_len: err_len,
                    };
                    let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                    bail!(
                        "Input bytes do not conform to valid {label} format: {err}"
                    );
                }
                if pos > 0 {
                    stream_offset = stream_offset.saturating_add(pos);
                    buffer.drain(..pos);
                    pos = 0;
                }
                // Reason for fallback: when error_len is None (incomplete sequence at end of stream), consume remaining bytes in permissive recovery.
                let step = err_len
                    .unwrap_or(buffer.len())
                    .max(1)
                    .min(buffer.len());
                let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                log.import_warning(
                    u64::try_from(stream_offset)?,
                    &format!(
                        "Invalid {label} sequence ({step} bytes) at offset {stream_offset}; substituting U+FFFD"
                    ),
                );
                on_char(DcChar::from('\u{FFFD}'))?;
                stream_offset = stream_offset.saturating_add(step);
                buffer.drain(..step);
                continue;
            }
        }
        if pos > 0 {
            stream_offset = stream_offset.saturating_add(pos);
            buffer.drain(..pos);
        } else if eof_reached && !buffer.is_empty() {
            let err_len = if is_dcutf {
                determine_utf_8e_128_error_len(&buffer)
            } else {
                determine_dctf_error_len(&buffer)
            };
            if !permissive {
                let err = DcUtfError {
                    valid_up_to: stream_offset,
                    error_len: err_len,
                };
                let label = if is_dcutf { "DcUtf" } else { "DcTF" };
                bail!(
                    "Input bytes do not conform to valid {label} format: {err}"
                );
            }
            let step = buffer.len();
            let label = if is_dcutf { "DcUtf" } else { "DcTF" };
            log.import_warning(
                u64::try_from(stream_offset)?,
                &format!(
                    "Invalid {label} sequence ({step} bytes) at offset {stream_offset}; substituting U+FFFD"
                ),
            );
            on_char(DcChar::from('\u{FFFD}'))?;
            stream_offset = stream_offset.saturating_add(step);
            buffer.clear();
        }
    }

    Ok(log)
}
