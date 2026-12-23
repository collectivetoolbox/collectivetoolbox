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

//! Streaming validation and bounded-memory copying of `.dcmm` streams.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Options controlling streaming validation and copying of `.dcmm` streams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DcmmStreamOptions {
    /// When `true`, streaming validation does not abort on malformed sequences
    /// or checksum mismatches; instead, best-effort recovery is applied and
    /// warnings are recorded in the returned `FormatLog`.
    /// When `false` (default / strict mode), any error aborts immediately.
    pub best_effort: bool,
}

/// Refills a sliding buffer from a reader up to `min_needed` bytes or EOF.
pub(super) fn refill_stream_buffer<R: std::io::Read>(
    reader: &mut R,
    buffer: &mut Vec<u8>,
    min_needed: usize,
    eof_reached: &mut bool,
) -> Result<()> {
    let mut chunk = [0u8; 16 * 1024];
    while buffer.len() < min_needed && !*eof_reached {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            *eof_reached = true;
            break;
        }
        if let Some(slice) = chunk.get(..n) {
            buffer.extend_from_slice(slice);
        }
    }
    Ok(())
}

/// Streams an encapsulation payload in chunks with bounded memory, updating an
/// optional hasher and verifying complete length.
#[expect(
    clippy::too_many_arguments,
    reason = "Streaming encapsulation helper requires stream offsets and diagnostic log"
)]
fn stream_encapsulation_payload<R: std::io::Read, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
    buffer: &mut Vec<u8>,
    eof_reached: &mut bool,
    payload_size: usize,
    total_hdr_len: usize,
    enc_start: usize,
    mut hasher: Option<&mut ctb_formats_checksum::StreamingHasher>,
    mut section_tracker: Option<&mut ChecksumSectionTracker>,
    bytes_written: &mut u64,
    stream_offset: &mut usize,
    options: &DcmmStreamOptions,
    log: &mut ctb_formats_utilities::FormatLog,
) -> Result<()> {
    let mut remaining = payload_size;
    while remaining > 0 {
        if !buffer.is_empty() {
            let to_take = remaining.min(buffer.len());
            if let Some(slice) = buffer.get(..to_take) {
                if let Some(h) = hasher.as_deref_mut() {
                    h.update(slice);
                }
                if let Some(t) = section_tracker.as_deref_mut() {
                    if t.has_active_section() {
                        t.update_active_sections(slice, slice);
                    }
                }
                writer.write_all(slice)?;
                let to_take_u64 = u64::try_from(to_take)?;
                *bytes_written = bytes_written.saturating_add(to_take_u64);
                *stream_offset = stream_offset.saturating_add(to_take);
                remaining = remaining.saturating_sub(to_take);
            }
            buffer.drain(..to_take);
            continue;
        }

        let mut chunk = [0u8; 64 * 1024];
        let to_read = remaining.min(chunk.len());
        let Some(slot) = chunk.get_mut(..to_read) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            *eof_reached = true;
            break;
        }
        if let Some(slice) = chunk.get(..n) {
            if let Some(h) = hasher.as_deref_mut() {
                h.update(slice);
            }
            if let Some(t) = section_tracker.as_deref_mut() {
                if t.has_active_section() {
                    t.update_active_sections(slice, slice);
                }
            }
            writer.write_all(slice)?;
            let n_u64 = u64::try_from(n)?;
            *bytes_written = bytes_written.saturating_add(n_u64);
            *stream_offset = stream_offset.saturating_add(n);
            remaining = remaining.saturating_sub(n);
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
    Ok(())
}

/// Validates the 21-byte DcMM header from reader, then streams the verified
/// `.dcmm` stream to writer with strict validation.
/// Returns the total bytes written.
pub fn validate_and_copy_dcmm_stream<R: std::io::Read, W: std::io::Write>(
    reader: &mut R,
    writer: &mut W,
) -> Result<u64> {
    let (bytes_written, log) = validate_and_copy_dcmm_stream_with_options(
        reader,
        writer,
        &DcmmStreamOptions::default(),
    )?;
    log.auto_log();
    Ok(bytes_written)
}

/// Validates and copies a `.dcmm` stream from reader to writer according to
/// the specified validation options.
///
/// Under strict mode (`options.best_effort == false`), encounters of truncated
/// or malformed headers, invalid UTF-8e-128 text sequences, invalid encapsulation
/// headers, or checksum mismatches abort immediately and return the corresponding
/// [`DcMixedError`].
///
/// Under best-effort mode (`options.best_effort == true`), the stream copies as
/// much data as possible, substitutes corrupted text with replacement characters
/// (`\u{FFFD}`), ignores checksum mismatches, and records diagnostic warnings in
/// the returned [`FormatLog`].
pub fn validate_and_copy_dcmm_stream_with_options<
    R: std::io::Read,
    W: std::io::Write,
>(
    reader: &mut R,
    writer: &mut W,
    options: &DcmmStreamOptions,
) -> Result<(u64, ctb_formats_utilities::FormatLog)> {
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut bytes_written: u64 = 0;
    let mut stream_offset: usize = 0;

    // 1. Validate Header (21 bytes)
    let mut header_buf = [0u8; DCMM_HEADER_LEN];
    let mut header_read = 0;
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
    let mut eof_reached = false;
    let mut stream_ver = DcmmVersion::V3;

    if header_read < DCMM_HEADER_LEN {
        if !options.best_effort {
            return Err(DcMixedError::TooShort { len: header_read }.into());
        }
        log.warn(&format!(
            "Truncated DcMixed header ({header_read} bytes, expected 21 bytes); synthesizing valid header"
        ));
        writer.write_all(&DCMM_MAGIC)?;
        writer.write_all(&DCMM_UUID)?;
        let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
        bytes_written = bytes_written.saturating_add(hdr_len_u64);
        stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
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

        if magic_matches && (uuid_v1_matches || uuid_v2_matches) {
            stream_ver = if uuid_v1_matches {
                DcmmVersion::V1
            } else {
                DcmmVersion::V2
            };
            writer.write_all(&DCMM_MAGIC)?;
            writer.write_all(&DCMM_UUID)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        } else if magic_matches && uuid_v3_matches {
            writer.write_all(&header_buf)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        } else if !options.best_effort {
            if !magic_matches {
                let mut found = [0u8; 5];
                if let Some(m) = header_buf.get(..5) {
                    found.copy_from_slice(m);
                }
                return Err(DcMixedError::InvalidMagic { found }.into());
            }
            let mut found = [0u8; 16];
            if let Some(u) = header_buf.get(5..21) {
                found.copy_from_slice(u);
            }
            return Err(DcMixedError::InvalidUuid { found }.into());
        } else {
            log.warn("Corrupted DcMixed header magic or UUID; synthesizing valid header");
            writer.write_all(&DCMM_MAGIC)?;
            writer.write_all(&DCMM_UUID)?;
            let hdr_len_u64 = u64::try_from(DCMM_HEADER_LEN)?;
            bytes_written = bytes_written.saturating_add(hdr_len_u64);
            stream_offset = stream_offset.saturating_add(DCMM_HEADER_LEN);
        }
    }

    let is_v1 = stream_ver == DcmmVersion::V1;
    let transcode_sections = stream_ver != DcmmVersion::V3;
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

    let mut tracker = ChecksumSectionTracker::new();
    let mut transcoded_text: Vec<u8> = if is_v1 {
        Vec::with_capacity(64 * 1024)
    } else {
        Vec::new()
    };
    let mut escaped = false;

    // 2. Stream & Validate Payload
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

        // Check if buffer starts with an encapsulation header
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
            let closed_section = if transcode_sections {
                match tracker.on_binary_chunk(enc_start) {
                    Ok(cs) => cs,
                    Err(err) => {
                        if !options.best_effort {
                            return Err(err);
                        }
                        log.warn(&format!("{err:#}"));
                        None
                    }
                }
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
                    "Truncated encapsulation header at offset {enc_start}"
                ));
                writer.write_all(&buffer)?;
                let len_u64 = u64::try_from(buffer.len())?;
                bytes_written = bytes_written.saturating_add(len_u64);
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
            let mut effective_type = type_byte;

            if type_byte == legacy1 || type_byte == legacy4 {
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
                effective_type = if type_byte == legacy4 {
                    TYPE_BINARY_SHA256
                } else {
                    TYPE_BINARY
                };
            } else if type_byte == t_bin {
                effective_type = TYPE_BINARY;
            } else if type_byte == t_meta {
                effective_type = TYPE_BINARY_METADATA;
            } else if type_byte == t_sha {
                effective_type = TYPE_BINARY_SHA256;
            } else {
                if !options.best_effort {
                    return Err(DcMixedError::InvalidEncapsulationType {
                        offset: enc_start.saturating_add(encap_type_idx),
                        type_byte,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Invalid encapsulation type {type_byte} at offset {}",
                    enc_start.saturating_add(encap_type_idx)
                ));
                writer.write_all("\u{FFFD}".as_bytes())?;
                let rep_len = u64::try_from("\u{FFFD}".len())?;
                bytes_written = bytes_written.saturating_add(rep_len);
                stream_offset = stream_offset.saturating_add(encap_size_start);
                buffer.drain(..encap_size_start);
                continue;
            }

            // Read payload size (16 bytes at encap_size_start..encap_size_end)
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
                    "Truncated encapsulation size header at offset {enc_start}"
                ));
                writer.write_all(&buffer)?;
                let len_u64 = u64::try_from(buffer.len())?;
                bytes_written = bytes_written.saturating_add(len_u64);
                buffer.clear();
                break;
            }

            let mut size_buf = [0u8; 16];
            if let Some(s) = buffer.get(encap_size_start..encap_size_end) {
                size_buf.copy_from_slice(s);
            }
            let size_u128 = u128::from_be_bytes(size_buf);
            let payload_size = if let Ok(s) = usize::try_from(size_u128) {
                s
            } else {
                if !options.best_effort {
                    return Err(DcMixedError::SizeOverflow {
                        offset: enc_start,
                        size: size_u128,
                    }
                    .into());
                }
                log.warn(&format!(
                    "Encapsulation size {size_u128} overflows addressable memory at offset {enc_start}"
                ));
                usize::MAX
            };

            match effective_type {
                TYPE_BINARY => {
                    let total_hdr_len = encap_size_end;
                    if let Some(closed) = closed_section {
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
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(
                                payload, enc_start,
                            )?;
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_SIZE_END.saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        if transcode_sections {
                            let mut dst_hdr = [0u8; ENCAP_SIZE_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX)
                            {
                                *slot = TYPE_BINARY;
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END)
                            {
                                slot.copy_from_slice(&size_buf);
                            }
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            None,
                            transcode_sections.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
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
                        log.warn(&format!("Truncated SHA-256 encapsulation header at offset {enc_start}"));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let mut expected_sha = [0u8; 32];
                    if let Some(sha_slice) =
                        buffer.get(encap_size_end..encap_sha256_end)
                    {
                        expected_sha.copy_from_slice(sha_slice);
                    }

                    if let Some(closed) = closed_section {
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
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let actual = Sha256::digest(payload);
                        if actual.as_slice() != expected_sha.as_slice() {
                            let mut actual_arr = [0u8; 32];
                            actual_arr.copy_from_slice(actual.as_slice());
                            return Err(DcMixedError::ChecksumMismatch {
                                offset: enc_start,
                                expected: expected_sha,
                                actual: actual_arr,
                            }
                            .into());
                        }
                        let new_digest = closed
                            .recompute_untyped_sha256_digest(
                                payload, enc_start,
                            )?;
                        let new_sha = Sha256::digest(new_digest);
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_SHA256_END.saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY_SHA256);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(new_sha.as_slice());
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        if transcode_sections {
                            let mut dst_hdr = [0u8; ENCAP_SHA256_END];
                            if let Some(slot) = dst_hdr.get_mut(..4) {
                                slot.copy_from_slice(&DC_203_BYTES);
                            }
                            if let Some(slot) = dst_hdr.get_mut(ENCAP_TYPE_IDX)
                            {
                                *slot = TYPE_BINARY_SHA256;
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_START..ENCAP_SIZE_END)
                            {
                                slot.copy_from_slice(&size_buf);
                            }
                            if let Some(slot) = dst_hdr
                                .get_mut(ENCAP_SIZE_END..ENCAP_SHA256_END)
                            {
                                slot.copy_from_slice(&expected_sha);
                            }
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher =
                            Some(ctb_formats_checksum::StreamingHasher::new(
                                SupportedHashFormat::Sha256,
                            ));

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            hasher.as_mut(),
                            transcode_sections.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
                        )?;

                        if let Some(h) = hasher {
                            let actual_digest = h.finalize();
                            if actual_digest.as_slice()
                                != expected_sha.as_slice()
                            {
                                if !options.best_effort {
                                    let mut actual_arr = [0u8; 32];
                                    actual_arr.copy_from_slice(&actual_digest);
                                    return Err(
                                        DcMixedError::ChecksumMismatch {
                                            offset: enc_start,
                                            expected: expected_sha,
                                            actual: actual_arr,
                                        }
                                        .into(),
                                    );
                                }
                                log.warn(&format!(
                                    "SHA-256 checksum mismatch at offset {enc_start}: expected {expected_sha:?}, actual {actual_digest:?}"
                                ));
                            }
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
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Truncated metadata length".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated metadata length at offset {enc_start}"
                        ));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let mut meta_len_buf = [0u8; 16];
                    if let Some(s) =
                        buffer.get(encap_size_end..encap_meta_len_end)
                    {
                        meta_len_buf.copy_from_slice(s);
                    }
                    let meta_len_u128 = u128::from_be_bytes(meta_len_buf);
                    let meta_len = if let Ok(l) = usize::try_from(meta_len_u128)
                    {
                        l
                    } else {
                        if !options.best_effort {
                            return Err(DcMixedError::InvalidMetadata {
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Metadata exceeds addressable memory"
                                    .to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!("Metadata exceeds addressable memory at offset {enc_start}"));
                        0
                    };

                    let total_hdr_len =
                        encap_meta_len_end.saturating_add(meta_len);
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
                                offset: enc_start
                                    .saturating_add(encap_size_end),
                                message: "Truncated metadata".to_owned(),
                            }
                            .into());
                        }
                        log.warn(&format!(
                            "Truncated metadata at offset {enc_start}"
                        ));
                        writer.write_all(&buffer)?;
                        let len_u64 = u64::try_from(buffer.len())?;
                        bytes_written = bytes_written.saturating_add(len_u64);
                        buffer.clear();
                        break;
                    }

                    let Some(meta_bytes) =
                        buffer.get(encap_meta_len_end..total_hdr_len)
                    else {
                        unreachable!(
                            "Buffer length was verified to be >= total_hdr_len"
                        );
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
                                    "Invalid DcUtf in encapsulation metadata at offset {}",
                                    enc_start.saturating_add(encap_meta_len_end)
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
                                    "Invalid DcTF in encapsulation metadata at offset {}",
                                    enc_start.saturating_add(encap_meta_len_end)
                                ));
                                None
                            }
                        }
                    };

                    if let Some(closed) = closed_section {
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
                        let Some(payload) =
                            buffer.get(total_hdr_len..total_len)
                        else {
                            return Err(DcMixedError::TruncatedEncapsulation {
                                offset: enc_start,
                                expected: total_len,
                                available: buffer.len(),
                            }
                            .into());
                        };
                        let meta_ref = meta_owned.as_deref().context(
                            "Section digest metadata must be valid DcTF",
                        )?;
                        let new_digest = closed.recompute_typed_digest(
                            meta_ref,
                            payload,
                            enc_start,
                            tracker.resolver.as_ref(),
                        )?;
                        let meta_dctf_bytes = meta_ref.as_bytes();
                        let mut dst_encap = Vec::with_capacity(
                            ENCAP_META_LEN_END
                                .saturating_add(meta_dctf_bytes.len())
                                .saturating_add(new_digest.len()),
                        );
                        dst_encap.extend_from_slice(&DC_203_BYTES);
                        dst_encap.push(TYPE_BINARY_METADATA);
                        dst_encap.extend_from_slice(
                            &u128::try_from(new_digest.len())?.to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(
                            &u128::try_from(meta_dctf_bytes.len())?
                                .to_be_bytes(),
                        );
                        dst_encap.extend_from_slice(meta_dctf_bytes);
                        dst_encap.extend_from_slice(&new_digest);
                        if tracker.has_active_section() {
                            if let Some(src_encap) = buffer.get(..total_len) {
                                tracker.update_active_sections(
                                    src_encap, &dst_encap,
                                );
                            }
                        }
                        writer.write_all(&dst_encap)?;
                        bytes_written = bytes_written
                            .saturating_add(u64::try_from(dst_encap.len())?);
                        stream_offset = stream_offset.saturating_add(total_len);
                        buffer.drain(..total_len);
                    } else {
                        let checksum_spec = if let Some(meta) =
                            meta_owned.as_deref()
                        {
                            match crate::encapsulation::parse_checksum_spec(
                                meta,
                            ) {
                                Ok(cs) => cs,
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
                                    log.warn(&format!("Invalid metadata syntax at offset {enc_start}: {err:#}"));
                                    None
                                }
                            }
                        } else {
                            None
                        };

                        if transcode_sections {
                            // Reason for fallback: when section metadata is absent (meta_owned is None), metadata payload defaults to an empty byte slice.
                            let meta_dctf_bytes = meta_owned
                                .as_deref()
                                .map_or(&[][..], DcStr::as_bytes);
                            let mut dst_hdr = Vec::with_capacity(
                                ENCAP_META_LEN_END
                                    .saturating_add(meta_dctf_bytes.len()),
                            );
                            dst_hdr.extend_from_slice(&DC_203_BYTES);
                            dst_hdr.push(TYPE_BINARY_METADATA);
                            dst_hdr.extend_from_slice(&size_buf);
                            dst_hdr.extend_from_slice(
                                &u128::try_from(meta_dctf_bytes.len())?
                                    .to_be_bytes(),
                            );
                            dst_hdr.extend_from_slice(meta_dctf_bytes);
                            if tracker.has_active_section() {
                                if let Some(src_hdr) =
                                    buffer.get(..total_hdr_len)
                                {
                                    tracker.update_active_sections(
                                        src_hdr, &dst_hdr,
                                    );
                                }
                            }
                            writer.write_all(&dst_hdr)?;
                            bytes_written = bytes_written
                                .saturating_add(u64::try_from(dst_hdr.len())?);
                        } else {
                            if let Some(hdr) = buffer.get(..total_hdr_len) {
                                writer.write_all(hdr)?;
                            }
                            let hdr_len_u64 = u64::try_from(total_hdr_len)?;
                            bytes_written =
                                bytes_written.saturating_add(hdr_len_u64);
                        }
                        stream_offset =
                            stream_offset.saturating_add(total_hdr_len);
                        buffer.drain(..total_hdr_len);

                        let mut hasher = checksum_spec.as_ref().map(|spec| {
                            ctb_formats_checksum::StreamingHasher::new(
                                spec.algorithm,
                            )
                        });

                        stream_encapsulation_payload(
                            reader,
                            writer,
                            &mut buffer,
                            &mut eof_reached,
                            payload_size,
                            total_hdr_len,
                            enc_start,
                            hasher.as_mut(),
                            transcode_sections.then_some(&mut tracker),
                            &mut bytes_written,
                            &mut stream_offset,
                            options,
                            &mut log,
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
                                    }.into());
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
            // Text Region
            let mut pos = 0;
            if is_v1 {
                transcoded_text.clear();
            }
            let mut dctf_buf = [0u8; 24];
            while pos < buffer.len() {
                let Some(slice) = buffer.get(pos..) else {
                    break;
                };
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
                    if transcode_sections {
                        if let Some(src_char) = slice.get(..char_len) {
                            let dst_char_slice = if is_v1 {
                                let dctf_len =
                                    encode_dctf_buf(&mut dctf_buf, val);
                                dctf_buf.get(..dctf_len).context(
                                    "Invalid DCTF encoded byte length",
                                )?
                            } else {
                                src_char
                            };
                            if let Err(err) = tracker.on_char(
                                ch,
                                src_char,
                                dst_char_slice,
                                stream_offset.saturating_add(pos),
                            ) {
                                if !options.best_effort {
                                    return Err(err);
                                }
                                log.warn(&format!("{err:#}"));
                            }
                            if is_v1 {
                                transcoded_text
                                    .extend_from_slice(dst_char_slice);
                            }
                        }
                    }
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
                        if is_v1 {
                            writer.write_all(&transcoded_text)?;
                            let len_u64 = u64::try_from(transcoded_text.len())?;
                            bytes_written =
                                bytes_written.saturating_add(len_u64);
                            transcoded_text.clear();
                        } else if let Some(valid_slice) = buffer.get(..pos) {
                            writer.write_all(valid_slice)?;
                            let len_u64 = u64::try_from(pos)?;
                            bytes_written =
                                bytes_written.saturating_add(len_u64);
                        }
                        stream_offset = stream_offset.saturating_add(pos);
                        buffer.drain(..pos);
                        pos = 0;
                    }
                    // Reason for fallback: when error length cannot be determined from truncated sequence, consume remaining buffer in best-effort recovery.
                    let step = err_len
                        .unwrap_or(buffer.len())
                        .max(1)
                        .min(buffer.len());
                    log.warn(&format!(
                        "Invalid DcTF sequence at offset {stream_offset}: substituting replacement character"
                    ));
                    writer.write_all("\u{FFFD}".as_bytes())?;
                    let rep_len = u64::try_from("\u{FFFD}".len())?;
                    bytes_written = bytes_written.saturating_add(rep_len);
                    stream_offset = stream_offset.saturating_add(step);
                    buffer.drain(..step);
                    continue;
                }
            }

            if pos > 0 {
                if is_v1 {
                    writer.write_all(&transcoded_text)?;
                    let len_u64 = u64::try_from(transcoded_text.len())?;
                    bytes_written = bytes_written.saturating_add(len_u64);
                    transcoded_text.clear();
                } else if let Some(valid_slice) = buffer.get(..pos) {
                    writer.write_all(valid_slice)?;
                    let len_u64 = u64::try_from(pos)?;
                    bytes_written = bytes_written.saturating_add(len_u64);
                }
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
                    "Incomplete DcTF sequence at end of stream (offset {stream_offset})"
                ));
                writer.write_all("\u{FFFD}".as_bytes())?;
                let rep_len = u64::try_from("\u{FFFD}".len())?;
                bytes_written = bytes_written.saturating_add(rep_len);
                stream_offset = stream_offset.saturating_add(buffer.len());
                buffer.clear();
            }
        }
    }

    if transcode_sections {
        if let Err(err) = tracker.finish() {
            if !options.best_effort {
                return Err(err);
            }
            log.warn(&format!("{err:#}"));
        }
    }

    Ok((bytes_written, log))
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
pub(crate) mod tests {
    use super::*;
    use ctb_formats_dcdata::dc_char::DcCharExt;


    pub(crate) struct OneByteReader<'a> {
        pub(crate) slice: &'a [u8],
    }

    impl std::io::Read for OneByteReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.slice.is_empty() || buf.is_empty() {
                return Ok(0);
            }
            if let Some(first) = self.slice.first().copied() {
                if let Some(target) = buf.first_mut() {
                    *target = first;
                }
                self.slice = self.slice.get(1..).unwrap_or(&[]);
                Ok(1)
            } else {
                Ok(0)
            }
        }
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_strict_success() -> Result<()> {
        // 1. Empty document
        let empty = DcMstring::new();
        let mut out = Vec::new();
        let written =
            validate_and_copy_dcmm_stream(&mut empty.as_bytes(), &mut out)?;
        assert_eq!(written, 21);
        assert_eq!(out, empty.as_bytes());

        // 2. Text only document
        let mut text_doc = DcMstring::new();
        text_doc.push_str("Hello, world! Unicode: 🚀 — DcText streaming test.");
        let mut out = Vec::new();
        let written =
            validate_and_copy_dcmm_stream(&mut text_doc.as_bytes(), &mut out)?;
        assert_eq!(written, u64::try_from(text_doc.len())?);
        assert_eq!(out, text_doc.as_bytes());

        // 3. Document with binary payloads: unchecksummed, metadata sha256, type 3 sha256
        let mut mixed = DcMstring::new();
        mixed.push_str("Text preamble\n");
        mixed.push_binary(b"Binary payload 1");
        mixed.push_str("\nMiddle text\n");
        mixed.push_binary_with_sha256(b"Sha256 payload 2")?;
        mixed.push_str("\nTrailing text\n");

        // Add a TYPE_BINARY_SHA256 chunk manually to verify type 3 streaming
        let raw_type3_payload = b"Direct SHA256 binary 3";
        let sha_digest = ctb_formats_checksum::sha256(raw_type3_payload);
        let mut mixed_bytes = mixed.into_bytes();
        mixed_bytes.extend_from_slice(&DC_203_BYTES);
        mixed_bytes.push(TYPE_BINARY_SHA256);
        mixed_bytes.extend_from_slice(
            &u128::try_from(raw_type3_payload.len())?.to_be_bytes(),
        );
        mixed_bytes.extend_from_slice(&sha_digest);
        mixed_bytes.extend_from_slice(raw_type3_payload);

        let mut out = Vec::new();
        let written = validate_and_copy_dcmm_stream(
            &mut mixed_bytes.as_slice(),
            &mut out,
        )?;
        assert_eq!(written, u64::try_from(mixed_bytes.len())?);
        assert_eq!(out, mixed_bytes);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_strict_failures() -> Result<()> {
        let mut out = Vec::new();

        // Header too short
        let err =
            validate_and_copy_dcmm_stream(&mut b"short".as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(*dc_err, DcMixedError::TooShort { len: 5 });

        // Invalid magic
        let mut bad_magic = [0u8; 21];
        bad_magic[..5].copy_from_slice(b"BADMM");
        bad_magic[5..].copy_from_slice(&DCMM_UUID);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_magic.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(*dc_err, DcMixedError::InvalidMagic { found: *b"BADMM" });

        // Invalid UUID
        let mut bad_uuid = [0u8; 21];
        bad_uuid[..5].copy_from_slice(&DCMM_MAGIC);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_uuid.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(*dc_err, DcMixedError::InvalidUuid { .. }));

        // Invalid UTF-8e-128 sequence in text
        let mut bad_text = DcMstring::new().into_bytes();
        bad_text.extend_from_slice(b"Valid text\x80Invalid byte");
        let err =
            validate_and_copy_dcmm_stream(&mut bad_text.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidUtf8e128 { offset: 31, .. }
        ));

        // Incomplete UTF-8e-128 sequence at EOF
        let mut incomplete_text = DcMstring::new().into_bytes();
        incomplete_text.extend_from_slice(b"Valid text\xC2"); // C2 needs continuation byte
        let err = validate_and_copy_dcmm_stream(
            &mut incomplete_text.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidUtf8e128 { offset: 31, .. }
        ));

        // Unsupported legacy encapsulation type TYPE_LEGACY_TEXT (0x81)
        let mut legacy_1 = DcMstring::new().into_bytes();
        legacy_1.extend_from_slice(&DC_203_BYTES);
        legacy_1.push(TYPE_LEGACY_TEXT);
        legacy_1.extend_from_slice(&10u128.to_be_bytes());
        legacy_1.extend_from_slice(b"0123456789");
        let err =
            validate_and_copy_dcmm_stream(&mut legacy_1.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::UnsupportedLegacyType {
                offset: 25,
                type_byte: TYPE_LEGACY_TEXT
            }
        );

        // Unsupported legacy encapsulation type TYPE_LEGACY_SHA256 (0x84)
        let mut legacy_4 = DcMstring::new().into_bytes();
        legacy_4.extend_from_slice(&DC_203_BYTES);
        legacy_4.push(TYPE_LEGACY_SHA256);
        legacy_4.extend_from_slice(&10u128.to_be_bytes());
        legacy_4.extend_from_slice(&[0u8; 32]);
        legacy_4.extend_from_slice(b"0123456789");
        let err =
            validate_and_copy_dcmm_stream(&mut legacy_4.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::UnsupportedLegacyType {
                offset: 25,
                type_byte: TYPE_LEGACY_SHA256
            }
        );

        // Unknown continuation encapsulation type byte (0x85)
        let mut unknown_type = DcMstring::new().into_bytes();
        unknown_type.extend_from_slice(&DC_203_BYTES);
        unknown_type.push(0x85);
        unknown_type.extend_from_slice(&5u128.to_be_bytes());
        unknown_type.extend_from_slice(b"12345");
        let err = validate_and_copy_dcmm_stream(
            &mut unknown_type.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert_eq!(
            *dc_err,
            DcMixedError::InvalidEncapsulationType {
                offset: 25,
                type_byte: 0x85
            }
        );

        // Truncated encapsulation payload
        let mut truncated_payload = DcMstring::new().into_bytes();
        truncated_payload.extend_from_slice(&DC_203_BYTES);
        truncated_payload.push(TYPE_BINARY);
        truncated_payload.extend_from_slice(&100u128.to_be_bytes());
        truncated_payload.extend_from_slice(b"only 10 bytes");
        let err = validate_and_copy_dcmm_stream(
            &mut truncated_payload.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::TruncatedEncapsulation {
                offset: 21,
                expected: 121,
                ..
            }
        ));

        // Checksum mismatch in type 3 (TYPE_BINARY_SHA256)
        let payload = b"Hello binary";
        let mut bad_sha3 = DcMstring::new().into_bytes();
        bad_sha3.extend_from_slice(&DC_203_BYTES);
        bad_sha3.push(TYPE_BINARY_SHA256);
        bad_sha3
            .extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        bad_sha3.extend_from_slice(&[0xEEu8; 32]); // wrong sha
        bad_sha3.extend_from_slice(payload);
        let err =
            validate_and_copy_dcmm_stream(&mut bad_sha3.as_slice(), &mut out)
                .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::ChecksumMismatch { offset: 21, .. }
        ));

        // Checksum mismatch in type 2 (TYPE_BINARY_METADATA)
        let mut doc = DcMstring::new();
        doc.push_binary_with_sha256(b"original payload")?;
        let mut corrupted_meta = doc.into_bytes();
        let last_idx = corrupted_meta.len().saturating_sub(1);
        if let Some(b) = corrupted_meta.get_mut(last_idx) {
            *b ^= 0xFF;
        }
        let err = validate_and_copy_dcmm_stream(
            &mut corrupted_meta.as_slice(),
            &mut out,
        )
        .unwrap_err();
        let dc_err = err.downcast_ref::<DcMixedError>().expect("DcMixedError");
        assert!(matches!(
            *dc_err,
            DcMixedError::InvalidMetadata { offset: 21, .. }
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_best_effort() -> Result<()> {
        let best_effort_opts = DcmmStreamOptions { best_effort: true };

        // 1. Corrupted header is synthesized
        let bad_header_data = b"NOT_A_VALID_HEADER___rest of stream".to_vec();
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_header_data.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert!(out.starts_with(&DCMM_MAGIC));
        assert!(written >= 21);

        // 2. Corrupted UTF-8e-128 sequence replaces invalid bytes with \u{FFFD}
        let mut bad_text = DcMstring::new().into_bytes();
        bad_text.extend_from_slice(b"Pre\x80Post");
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_text.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(out.len())?);
        let out_str = String::from_utf8_lossy(&out[21..]);
        assert!(out_str.contains("Pre\u{FFFD}Post"));

        // 3. Checksum mismatch in best-effort mode streams payload and logs warning
        let payload = b"Corrupted checksum payload";
        let mut bad_sha = DcMstring::new().into_bytes();
        bad_sha.extend_from_slice(&DC_203_BYTES);
        bad_sha.push(TYPE_BINARY_SHA256);
        bad_sha
            .extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        bad_sha.extend_from_slice(&[0x11u8; 32]); // wrong checksum
        bad_sha.extend_from_slice(payload);
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut bad_sha.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(bad_sha.len())?);
        assert_eq!(out, bad_sha);

        // 4. Truncated payload in best-effort mode copies available bytes and logs warning
        let mut truncated = DcMstring::new().into_bytes();
        truncated.extend_from_slice(&DC_203_BYTES);
        truncated.push(TYPE_BINARY);
        truncated.extend_from_slice(&1000u128.to_be_bytes()); // claims 1000 bytes
        truncated.extend_from_slice(b"actual payload only 23 bytes");
        let mut out = Vec::new();
        let (written, log) = validate_and_copy_dcmm_stream_with_options(
            &mut truncated.as_slice(),
            &mut out,
            &best_effort_opts,
        )?;
        assert!(log.has_warnings());
        assert_eq!(written, u64::try_from(truncated.len())?);
        assert_eq!(out, truncated);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_and_copy_dcmm_stream_fragmented_reads() -> Result<()> {
        let mut mixed = DcMstring::new();
        mixed.push_str("Fragmented text chunk 1\n");
        mixed.push_binary(b"Fragmented binary payload 1");
        mixed.push_str("\nFragmented text chunk 2 with Unicode 🦀 emoji\n");
        mixed.push_binary_with_sha256(
            b"Fragmented checksummed binary payload 2",
        )?;
        mixed.push_str("\nFinal footer\n");

        let input_bytes = mixed.into_bytes();
        let mut reader = OneByteReader {
            slice: &input_bytes,
        };
        let mut out = Vec::new();

        let written = validate_and_copy_dcmm_stream(&mut reader, &mut out)?;
        assert_eq!(written, u64::try_from(input_bytes.len())?);
        assert_eq!(out, input_bytes);
        Ok(())
    }
}
