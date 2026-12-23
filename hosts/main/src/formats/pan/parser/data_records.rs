/* SPDX-License-Identifier: MIT */
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the “Software”), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/

//! Panorama `DATA` section obfuscation detection and multi-format record header/cursor parsers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn parse_section_streams(
    pan_file: &[u8],
    first_section_offset: usize,
    prelude_entries: &[PanPreludeEntry],
) -> anyhow::Result<(Vec<PanSection>, usize)> {
    let mut stream_starts = vec![first_section_offset];
    for entry in prelude_entries {
        let Some(pointer_u32) = entry.value_u32_le else {
            continue;
        };
        let pointer = usize::try_from(pointer_u32)
            .context("Prelude pointer does not fit in usize")?;
        if pointer < first_section_offset {
            continue;
        }
        if pointer.saturating_add(6) > pan_file.len() {
            continue;
        }
        if !section_header_looks_valid(pan_file, pointer)? {
            continue;
        }
        if !stream_starts.contains(&pointer) {
            stream_starts.push(pointer);
        }
    }
    stream_starts.sort_unstable();

    let mut all_top_sections = Vec::new();
    let mut seen_offsets = std::collections::BTreeSet::new();
    let mut consumed_until = first_section_offset;

    for stream_start in stream_starts {
        let Ok((sections, stream_consumed_until)) =
            parse_top_level_sections(pan_file, stream_start)
        else {
            continue;
        };
        consumed_until = consumed_until.max(stream_consumed_until);
        for section in sections {
            if seen_offsets.insert(section.offset) {
                all_top_sections.push(section);
            }
        }
    }

    if all_top_sections.is_empty() {
        bail!("No top-level PAN sections found at expected offsets")
    }

    all_top_sections.sort_by_key(|section| section.offset);
    Ok((all_top_sections, consumed_until))
}

pub(super) fn extract_data_from_sections(
    sections: &[PanSection],
    schemas: &[PanSchema],
) -> anyhow::Result<Option<PanData>> {
    if schemas.is_empty() {
        return Ok(None);
    }

    let data_sections = sections
        .iter()
        .filter(|section| section.name.starts_with("DATA"))
        .collect::<Vec<_>>();
    if data_sections.is_empty() {
        return Ok(None);
    }

    let mut all_records = Vec::new();
    let mut metadata = Vec::new();
    let mut parse_warnings = Vec::new();
    for section in data_sections {
        let schema = select_schema_for_data_section(schemas, section.offset)
            .context(
                "Expected at least one PAN schema for DATA section parsing",
            )?;

        if section
            .payload
            .get(..6)
            .is_some_and(data_section_has_unsupported_marker)
        {
            continue;
        }

        let deobfuscated_storage;
        let payload_ref = if is_obfuscated_data_payload(&section.payload) {
            deobfuscated_storage =
                deobfuscate_pan_data_payload(&section.payload)?;
            &deobfuscated_storage
        } else {
            &section.payload
        };

        let parsed = parse_data_payload(payload_ref, section.offset, schema);
        let Ok((records, header_bytes, trailing_bytes)) = parsed else {
            let error =
                parsed.err().context("Missing DATA section parse error")?;
            parse_warnings.push(format!(
                "Could not parse DATA section at offset {offset:#x} ({name}): {error:#}",
                offset = section.offset,
                name = section.name,
            ));
            continue;
        };
        let section_name = data_section_name(&section.name, &header_bytes)?;
        let non_zero_count =
            trailing_bytes.iter().filter(|byte| **byte != 0).count();
        if non_zero_count > 0
            && !(trailing_bytes.len() <= 2 && non_zero_count <= 1)
        {
            parse_warnings.push(format!(
                "DATA section at offset {offset:#x} ({name}) has {non_zero_count} non-zero trailing bytes after parsed records",
                offset = section.offset,
                name = section_name,
            ));
        }
        metadata.push(PanDataSection {
            offset: section.offset,
            name: section_name,
            header_bytes,
            trailing_bytes,
            record_count: records.len(),
        });
        all_records.extend(records);
    }

    if metadata.is_empty() {
        return Ok(None);
    }

    Ok(Some(PanData {
        sections: metadata,
        records: all_records,
        parse_warnings,
    }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanDataObfuscation {
    Add { key_start: u8, step: u8 },
    Sub { key_start: u8, step: u8 },
}

/// Detect parameters `PanDataObfuscation` for position-dependent XOR obfuscated
/// DATA payload.
///
/// Panorama obfuscates DATA payloads using a linear key sequence.
/// In databases with standard headers, the first 6 bytes of the DATA payload
/// represent an empty prefix that decodes to `00 00 00 00 00 00` via
/// `key_start + step * i`.
/// In databases with large records , bytes 0, 4, and 5 decode to `0x00` via
/// `key_start - step * i`.
pub(super) fn detect_data_obfuscation_params(
    payload: &[u8],
) -> Option<PanDataObfuscation> {
    if payload.len() < 10 {
        return None;
    }
    let &b0 = payload.first()?;
    let &b1 = payload.get(1)?;

    // 1. Consecutive additive header check: bytes 0..6 all have constant delta
    let step_add = b1.wrapping_sub(b0);
    if step_add != 0 {
        let is_consecutive = (0..6u8).all(|i| {
            let offset = i.wrapping_mul(step_add);
            let expected = b0.wrapping_add(offset);
            payload.get(usize::from(i)).copied() == Some(expected)
        });
        if is_consecutive {
            return Some(PanDataObfuscation::Add {
                key_start: b0,
                step: step_add,
            });
        }
    }

    // 2. Large-record subtractive header check
    if b0 == 0 {
        return None;
    }
    let &b4 = payload.get(4)?;
    let &b5 = payload.get(5)?;
    let &b6 = payload.get(6)?;

    let key_start = b0;
    let diff = key_start.wrapping_sub(b4);
    let step = diff.checked_div(4)?;
    if diff.checked_rem(4) != Some(0) || step == 0 {
        return None;
    }

    let key5 = key_start.wrapping_sub(step.wrapping_mul(5));
    if (b5 ^ key5) != 0x00 {
        return None;
    }

    let key6 = key_start.wrapping_sub(step.wrapping_mul(6));
    let dec6 = b6 ^ key6;
    if dec6 == 0xff || dec6 < 0x80 {
        Some(PanDataObfuscation::Sub { key_start, step })
    } else {
        None
    }
}

/// Check whether a DATA section payload is read-only, which uses
/// position-dependent XOR obfuscation.
fn is_obfuscated_data_payload(payload: &[u8]) -> bool {
    detect_data_obfuscation_params(payload).is_some()
}

/// Deobfuscate DATA payload bytes using the Panorama position-dependent XOR key.
fn deobfuscate_pan_data_payload(payload: &[u8]) -> Result<Vec<u8>> {
    let mode = detect_data_obfuscation_params(payload)
        .context("Missing expected DATA obfuscation parameters")?;

    Ok(payload
        .iter()
        .enumerate()
        .map(|(idx, &b)| {
            // Reason for fallback: idx & 0xff is strictly <= 255 and fits in u8
            let idx_u8 = u8::try_from(idx & 0xff).unwrap_or(0);
            let key = match mode {
                PanDataObfuscation::Add { key_start, step } => {
                    key_start.wrapping_add(idx_u8.wrapping_mul(step))
                }
                PanDataObfuscation::Sub { key_start, step } => {
                    key_start.wrapping_sub(idx_u8.wrapping_mul(step))
                }
            };
            b ^ key
        })
        .collect())
}

pub(super) fn select_schema_for_data_section(
    schemas: &[PanSchema],
    section_offset: usize,
) -> Option<&PanSchema> {
    schemas.iter().min_by_key(|schema| {
        let distance = schema.names_section_offset.abs_diff(section_offset);
        (distance, schema.names_section_offset > section_offset)
    })
}

pub(super) fn parse_data_payload(
    payload: &[u8],
    section_offset: usize,
    schema: &PanSchema,
) -> anyhow::Result<(Vec<PanDataRecord>, Vec<u8>, Vec<u8>)> {
    if payload.len() < 2 {
        bail!(
            "DATA payload at offset {section_offset:#x} is smaller than 2-byte header"
        );
    }

    let candidate_starts: &[usize] = if payload.len() >= 6 {
        &[6, 4, 2, 0]
    } else if payload.len() >= 4 {
        &[4, 2, 0]
    } else if payload.len() >= 2 {
        &[2, 0]
    } else {
        &[0]
    };

    let mut selected = None;
    let mut last_error = None;
    for &start_candidate in candidate_starts {
        match select_data_record_format(
            payload,
            start_candidate,
            schema,
            section_offset,
        ) {
            Ok(fmt) => {
                selected = Some((start_candidate, fmt));
                break;
            }
            Err(err) => {
                last_error = Some(err);
            }
        }
    }

    let (start_cursor, record_format) = match selected {
        Some(pair) => pair,
        None => {
            return Err(
                // Reason for fallback: last_error holds candidate parse failure
                last_error.unwrap_or_else(|| {
                    anyhow::anyhow!("Could not determine DATA record format")
                }),
            );
        }
    };
    let header_bytes = payload
        .get(..start_cursor)
        // Reason for fallback: start_cursor is within payload bounds
        .unwrap_or_default()
        .to_vec();
    let mut cursor = start_cursor;
    let mut records = Vec::new();
    let mut record_format = record_format;
    while cursor < payload.len() {
        let remaining = payload
            .get(cursor..)
            .context("Invalid DATA payload cursor")?;
        if remaining.iter().all(|byte| *byte == 0) {
            break;
        }
        if cursor.saturating_add(4) > payload.len() {
            break;
        }

        let record_index = records.len();
        let parsed = parse_data_record_with_fallback(
            payload,
            cursor,
            schema,
            section_offset,
            record_index,
            record_format,
        )?;
        let (row, record_end, selected_format) = parsed;
        if row.declared_size == 0 {
            break;
        }
        record_format = selected_format;
        records.push(row);
        cursor = record_end;
    }

    let trailing_bytes = payload
        .get(cursor..)
        .context("Could not read DATA payload trailing bytes")?
        .to_vec();

    Ok((records, header_bytes, trailing_bytes))
}

fn parse_data_record_with_fallback(
    payload: &[u8],
    cursor: usize,
    schema: &PanSchema,
    section_offset: usize,
    record_index: usize,
    record_format: PanDataRecordFormat,
) -> anyhow::Result<(PanDataRecord, usize, PanDataRecordFormat)> {
    let primary_parse = parse_data_record_at_cursor(
        payload,
        cursor,
        schema,
        section_offset,
        record_index,
        record_format,
    );
    if let Ok((row, record_end)) = primary_parse {
        return Ok((row, record_end, record_format));
    }

    let mut parse_errors = vec![format!(
        "{}: {}",
        record_format_label(record_format),
        primary_parse.err().context("Missing primary parse error")?
    )];

    if let Ok(header_candidates) = parse_data_record_headers(payload, cursor) {
        for (_, _, candidate_format, _) in header_candidates {
            if candidate_format == record_format {
                continue;
            }

            let candidate_parse = parse_data_record_at_cursor(
                payload,
                cursor,
                schema,
                section_offset,
                record_index,
                candidate_format,
            );
            if let Ok((row, record_end)) = candidate_parse {
                return Ok((row, record_end, candidate_format));
            }

            parse_errors.push(format!(
                "{}: {}",
                record_format_label(candidate_format),
                candidate_parse
                    .err()
                    .context("Missing candidate parse error")?
            ));
        }
    }

    if record_index > 0 {
        let empty_trailing = PanDataRecord {
            index: record_index,
            section_offset,
            declared_size: 0,
            fields: Vec::new(),
            trailing_bytes: Vec::new(),
        };
        return Ok((empty_trailing, cursor, record_format));
    }

    let preview_end = cursor.saturating_add(16).min(payload.len());
    let preview = payload
        .get(cursor..preview_end)
        .map(hex_string)
        // Reason for fallback: cursor slice read error defaults raw byte preview string to empty
        .unwrap_or_default();
    bail!(
        "DATA record decode failed at cursor {cursor:#x}; bytes={preview}; candidates={}",
        parse_errors.join(" | ")
    )
}

fn select_data_record_format(
    payload: &[u8],
    cursor: usize,
    schema: &PanSchema,
    section_offset: usize,
) -> anyhow::Result<PanDataRecordFormat> {
    let candidates = parse_data_record_headers(payload, cursor)?;
    let mut formats = Vec::new();
    for (_, _, format, _) in candidates {
        if !formats.contains(&format) {
            formats.push(format);
        }
    }

    let mut best_format = None;
    let mut best_count = 0usize;
    let mut probe_errors = Vec::new();

    for format in formats {
        let mut probe_cursor = cursor;
        let mut count = 0usize;
        let mut first_error = None;

        while count < 8 && probe_cursor < payload.len() {
            let Some(remaining) = payload.get(probe_cursor..) else {
                break;
            };
            if remaining.iter().all(|byte| *byte == 0) {
                break;
            }

            let header = parse_data_record_header_for_format(
                payload,
                probe_cursor,
                format,
            );
            let Ok((declared_size_usize, record_header_size)) = header else {
                first_error = Some(
                    header
                        .err()
                        .context("Missing probe header error")?
                        .to_string(),
                );
                break;
            };
            let record_end = probe_cursor
                .checked_add(declared_size_usize)
                .context("Probe DATA record boundary overflow")?;
            if record_end > payload.len() {
                first_error =
                    Some("Probe DATA record extends past payload".to_string());
                break;
            }

            let Some(row_payload) = payload.get(
                probe_cursor.saturating_add(record_header_size)..record_end,
            ) else {
                first_error =
                    Some("Probe DATA row payload slice failed".to_string());
                break;
            };
            let declared_size_u32 = u32::try_from(declared_size_usize)
                .context("Probe DATA record size does not fit in u32")?;
            if let Err(error) = parse_data_record(
                row_payload,
                schema,
                section_offset,
                count,
                declared_size_u32,
                format,
            ) {
                first_error = Some(error.to_string());
                break;
            }

            count = count.saturating_add(1);
            probe_cursor = record_end;
        }

        if count > best_count {
            best_count = count;
            best_format = Some(format);
        }

        if let Some(error) = first_error {
            probe_errors.push(format!(
                "{}: {}",
                record_format_label(format),
                error
            ));
        }
    }

    if let Some(format) = best_format {
        if best_count > 0 {
            return Ok(format);
        }
    }

    let summary = if probe_errors.is_empty() {
        "no probe candidates succeeded".to_string()
    } else {
        probe_errors.join(" | ")
    };
    bail!("Could not select DATA record format: {summary}")
}

#[expect(clippy::similar_names, reason = "field names matching specification")]
fn parse_data_record_headers(
    payload: &[u8],
    cursor: usize,
) -> anyhow::Result<Vec<(usize, usize, PanDataRecordFormat, &'static str)>> {
    if cursor.saturating_add(4) > payload.len() {
        if cursor < payload.len() {
            let b0 = *payload
                .get(cursor)
                .context("DATA record length is truncated")?;
            if (2..0xfe).contains(&b0) {
                let mut candidates = Vec::new();
                let mut dedupe = Vec::new();
                add_data_record_header_candidate(
                    &mut candidates,
                    &mut dedupe,
                    payload.len(),
                    cursor,
                    usize::from(b0),
                    1,
                    PanDataRecordFormat::Byte8WithStatus,
                )?;
                if !candidates.is_empty() {
                    return Ok(candidates);
                }
            }
        }
        bail!("DATA record length is truncated")
    }

    let mut candidates = Vec::new();
    let mut dedupe = Vec::new();

    let b0 = *payload
        .get(cursor)
        .context("Could not read DATA record byte 0")?;

    let len16_high_byte = payload
        .get(cursor.saturating_add(1))
        .copied()
        .context("Could not read DATA record length high byte")?;
    let len16_low_byte = payload
        .get(cursor.saturating_add(2))
        .copied()
        .context("Could not read DATA record length low byte")?;
    let be16_record_size =
        usize::from(u16::from_be_bytes([len16_high_byte, len16_low_byte]));

    if b0 == 0xfe {
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            be16_record_size,
            6,
            PanDataRecordFormat::Be16WithStatus,
        )?;
    }

    if b0 == 0xff {
        let b1 = usize::from(
            *payload
                .get(cursor.saturating_add(1))
                .context("Could not read BE24 len 1")?,
        );
        let b2 = usize::from(
            *payload
                .get(cursor.saturating_add(2))
                .context("Could not read BE24 len 2")?,
        );
        let b3 = usize::from(
            *payload
                .get(cursor.saturating_add(3))
                .context("Could not read BE24 len 3")?,
        );
        let be24_record_size = (b1 << 16) | (b2 << 8) | b3;
        if be24_record_size >= 15 {
            add_data_record_header_candidate(
                &mut candidates,
                &mut dedupe,
                payload.len(),
                cursor,
                be24_record_size,
                7,
                PanDataRecordFormat::Be24LargeRecord,
            )?;
        }
    }

    if (2..0xfe).contains(&b0) {
        let b0_usize = usize::from(b0);
        if payload.get(cursor.saturating_add(b0_usize).saturating_sub(1))
            == Some(&b0)
        {
            add_data_record_header_candidate(
                &mut candidates,
                &mut dedupe,
                payload.len(),
                cursor,
                b0_usize,
                4,
                PanDataRecordFormat::Byte8WithStatus,
            )?;
        }
    }

    if b0 != 0xfe && b0 != 0xff {
        let declared_size_le = read_u32_le(payload, cursor)?;
        let declared_size_le = usize::try_from(declared_size_le)
            .context("DATA record size does not fit in usize")?;
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            declared_size_le,
            4,
            PanDataRecordFormat::Le32,
        )?;

        let declared_size_be = read_u32_be(payload, cursor)?;
        let declared_size_be = usize::try_from(declared_size_be)
            .context("DATA record BE size does not fit in usize")?;
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            declared_size_be,
            4,
            PanDataRecordFormat::Be32,
        )?;

        let len24_low_byte = payload
            .get(cursor)
            .copied()
            .context("Could not read DATA record length low byte")?;
        let len24_middle_byte = payload
            .get(cursor.saturating_add(1))
            .copied()
            .context("Could not read DATA record length middle byte")?;
        let len24_high_byte = payload
            .get(cursor.saturating_add(2))
            .copied()
            .context("Could not read DATA record length high byte")?;
        let le24_record_size = usize::try_from(u32::from_le_bytes([
            len24_low_byte,
            len24_middle_byte,
            len24_high_byte,
            0,
        ]))
        .context("LE24 record size does not fit in usize")?;
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            le24_record_size,
            4,
            PanDataRecordFormat::Le24WithStatus,
        )?;

        let le16_record_size =
            usize::from(u16::from_le_bytes([len16_high_byte, len16_low_byte]));
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            le16_record_size,
            5,
            PanDataRecordFormat::Le16WithStatus,
        )?;
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            le16_record_size,
            4,
            PanDataRecordFormat::Le16WithStatusNoMarker,
        )?;
    }

    if b0 == 0xfe {
        add_data_record_header_candidate(
            &mut candidates,
            &mut dedupe,
            payload.len(),
            cursor,
            be16_record_size,
            4,
            PanDataRecordFormat::Be16WithStatusNoMarker,
        )?;
    }

    if candidates.is_empty() {
        bail!("DATA record has unsupported length encoding")
    }

    Ok(candidates)
}

fn add_data_record_header_candidate(
    candidates: &mut Vec<(usize, usize, PanDataRecordFormat, &'static str)>,
    dedupe: &mut Vec<(usize, usize, PanDataRecordFormat)>,
    payload_len: usize,
    cursor: usize,
    declared_size: usize,
    header_size: usize,
    format: PanDataRecordFormat,
) -> anyhow::Result<()> {
    let minimum = header_size.saturating_add(1);
    if declared_size < minimum {
        return Ok(());
    }

    let record_end = cursor
        .checked_add(declared_size)
        .context("DATA record candidate boundary overflow")?;
    let key = (declared_size, header_size, format);
    if record_end <= payload_len && !dedupe.contains(&key) {
        dedupe.push(key);
        candidates.push((
            declared_size,
            header_size,
            format,
            record_format_label(format),
        ));
    }

    Ok(())
}

#[expect(clippy::too_many_lines, reason = "+/- more readable")]
fn parse_data_record_header_for_format(
    payload: &[u8],
    cursor: usize,
    format: PanDataRecordFormat,
) -> anyhow::Result<(usize, usize)> {
    if cursor.saturating_add(4) > payload.len() {
        bail!("DATA record length is truncated")
    }

    match format {
        PanDataRecordFormat::Le32 => {
            let declared_size_u32 = read_u32_le(payload, cursor)?;
            let declared_size = usize::try_from(declared_size_u32)
                .context("DATA record LE size does not fit in usize")?;
            if declared_size < 5 {
                bail!("DATA record LE32 size is too small")
            }
            Ok((declared_size, 4))
        }
        PanDataRecordFormat::Be32 => {
            let declared_size_u32 = read_u32_be(payload, cursor)?;
            let declared_size = usize::try_from(declared_size_u32)
                .context("DATA record BE size does not fit in usize")?;
            if declared_size < 5 {
                bail!("DATA record BE32 size is too small")
            }
            Ok((declared_size, 4))
        }
        PanDataRecordFormat::Byte8WithStatus => {
            let b0 = payload
                .get(cursor)
                .copied()
                .context("DATA Byte8 record byte is missing")?;
            if !(2..0xfe).contains(&b0) {
                bail!("DATA Byte8 record size is outside 2..=0xfd")
            }
            let b0_usize = usize::from(b0);
            if payload.get(cursor.saturating_add(b0_usize).saturating_sub(1))
                != Some(&b0)
            {
                bail!("DATA Byte8 record trailer mismatch")
            }
            Ok((b0_usize, 4))
        }
        PanDataRecordFormat::Le24WithStatus => {
            let len_lo = payload
                .get(cursor)
                .copied()
                .context("DATA LE24 length low byte is missing")?;
            if len_lo == 0xfe {
                bail!("DATA record starts with 0xfe marker, not LE24");
            }
            let len_mid = payload
                .get(cursor.saturating_add(1))
                .copied()
                .context("DATA LE24 length middle byte is missing")?;
            let len_hi = payload
                .get(cursor.saturating_add(2))
                .copied()
                .context("DATA LE24 length high byte is missing")?;
            let declared_size = usize::from(len_lo)
                | (usize::from(len_mid) << 8)
                | (usize::from(len_hi) << 16);
            if declared_size < 5 {
                bail!("DATA record LE24 size is too small")
            }
            Ok((declared_size, 4))
        }
        PanDataRecordFormat::Be16WithStatus => {
            let prefix = payload
                .get(cursor)
                .copied()
                .context("DATA BE16 prefix byte is missing")?;
            if prefix != 0xfe {
                bail!("DATA BE16 prefix byte is not 0xfe")
            }
            let len_hi = payload
                .get(cursor.saturating_add(1))
                .copied()
                .context("DATA BE16 length high byte is missing")?;
            let len_lo = payload
                .get(cursor.saturating_add(2))
                .copied()
                .context("DATA BE16 length low byte is missing")?;
            let declared_size =
                usize::from(u16::from_be_bytes([len_hi, len_lo]));
            if declared_size < 7 {
                bail!("DATA record BE16 size is too small")
            }
            Ok((declared_size, 6))
        }
        PanDataRecordFormat::Le16WithStatus => {
            let marker = payload
                .get(cursor.saturating_add(3))
                .copied()
                .context("DATA LE16 marker byte is missing")?;
            if marker != 0 {
                bail!("DATA LE16 marker byte is not zero")
            }
            let len_hi = payload
                .get(cursor.saturating_add(1))
                .copied()
                .context("DATA LE16 length high byte is missing")?;
            let len_lo = payload
                .get(cursor.saturating_add(2))
                .copied()
                .context("DATA LE16 length low byte is missing")?;
            let declared_size =
                usize::from(u16::from_le_bytes([len_hi, len_lo]));
            if declared_size < 6 {
                bail!("DATA record LE16 size is too small")
            }
            Ok((declared_size, 5))
        }
        PanDataRecordFormat::Be16WithStatusNoMarker => {
            let prefix = payload
                .get(cursor)
                .copied()
                .context("DATA BE16 no-marker prefix byte is missing")?;
            if prefix != 0xfe {
                bail!("DATA BE16 no-marker prefix byte is not 0xfe")
            }
            let len_hi = payload
                .get(cursor.saturating_add(1))
                .copied()
                .context("DATA BE16 no-marker length high byte is missing")?;
            let len_lo = payload
                .get(cursor.saturating_add(2))
                .copied()
                .context("DATA BE16 no-marker length low byte is missing")?;
            let declared_size =
                usize::from(u16::from_be_bytes([len_hi, len_lo]));
            if declared_size < 5 {
                bail!("DATA record BE16 no-marker size is too small")
            }
            Ok((declared_size, 4))
        }
        PanDataRecordFormat::Le16WithStatusNoMarker => {
            let len_hi = payload
                .get(cursor.saturating_add(1))
                .copied()
                .context("DATA LE16 no-marker length high byte is missing")?;
            let len_lo = payload
                .get(cursor.saturating_add(2))
                .copied()
                .context("DATA LE16 no-marker length low byte is missing")?;
            let declared_size =
                usize::from(u16::from_le_bytes([len_hi, len_lo]));
            if declared_size < 5 {
                bail!("DATA record LE16 no-marker size is too small")
            }
            Ok((declared_size, 4))
        }
        PanDataRecordFormat::Be24LargeRecord => {
            let prefix = payload
                .get(cursor)
                .copied()
                .context("DATA BE24 prefix byte is missing")?;
            if prefix != 0xff {
                bail!("DATA BE24 prefix byte is not 0xff");
            }
            let b1 = usize::from(
                payload
                    .get(cursor.saturating_add(1))
                    .copied()
                    .context("DATA BE24 len 1 missing")?,
            );
            let b2 = usize::from(
                payload
                    .get(cursor.saturating_add(2))
                    .copied()
                    .context("DATA BE24 len 2 missing")?,
            );
            let b3 = usize::from(
                payload
                    .get(cursor.saturating_add(3))
                    .copied()
                    .context("DATA BE24 len 3 missing")?,
            );
            let declared_size = (b1 << 16) | (b2 << 8) | b3;
            if declared_size < 15 {
                bail!("DATA record BE24 size is too small");
            }
            Ok((declared_size, 7))
        }
    }
}

fn parse_data_record_at_cursor(
    payload: &[u8],
    cursor: usize,
    schema: &PanSchema,
    section_offset: usize,
    record_index: usize,
    format: PanDataRecordFormat,
) -> anyhow::Result<(PanDataRecord, usize)> {
    let (declared_size_usize, record_header_size) =
        parse_data_record_header_for_format(payload, cursor, format)
            .with_context(|| {
                format!(
                    "DATA record header parse failed at cursor {cursor:#x} using {}",
                    record_format_label(format)
                )
            })?;
    let declared_size = u32::try_from(declared_size_usize)
        .context("DATA record size does not fit in u32")?;
    let record_end = cursor
        .checked_add(declared_size_usize)
        .context("DATA record boundary overflow")?;
    if record_end > payload.len() {
        bail!(
            "DATA record at section offset {section_offset:#x} extends past payload"
        );
    }

    let (trailer_len, expected_trailer) =
        if format == PanDataRecordFormat::Be24LargeRecord {
            let b1 = *payload
                .get(cursor.saturating_add(1))
                .context("DATA BE24 len 1 missing")?;
            let b2 = *payload
                .get(cursor.saturating_add(2))
                .context("DATA BE24 len 2 missing")?;
            let b3 = *payload
                .get(cursor.saturating_add(3))
                .context("DATA BE24 len 3 missing")?;
            (4usize, Some([b3, b2, b1, 0xff]))
        } else if format == PanDataRecordFormat::Byte8WithStatus
            && record_header_size == 3
            && payload.get(record_end.saturating_sub(1)) == payload.get(cursor)
        {
            (1usize, None)
        } else {
            (0usize, None)
        };

    if let Some(trailer) = expected_trailer {
        let trailer_start = record_end.saturating_sub(4);
        if trailer_start < cursor.saturating_add(record_header_size)
            || payload.get(trailer_start..record_end) != Some(&trailer[..])
        {
            bail!("DATA record BE24 reversed trailer mismatch");
        }
    }

    let row_payload = payload
        .get(
            cursor.saturating_add(record_header_size)
                ..record_end.saturating_sub(trailer_len),
        )
        .context("Could not read DATA row payload")?;
    let row = parse_data_record(
        row_payload,
        schema,
        section_offset,
        record_index,
        declared_size,
        format,
    )
    .with_context(|| {
        format!(
            "DATA record decode failed at cursor {cursor:#x} using {}",
            record_format_label(format)
        )
    })?;

    Ok((row, record_end))
}

pub(super) fn record_format_label(format: PanDataRecordFormat) -> &'static str {
    match format {
        PanDataRecordFormat::Le32 => "le32",
        PanDataRecordFormat::Be32 => "be32",
        PanDataRecordFormat::Byte8WithStatus => "status+byte8",
        PanDataRecordFormat::Le24WithStatus => "status+le24(no-marker)",
        PanDataRecordFormat::Be16WithStatus => "status+be16",
        PanDataRecordFormat::Le16WithStatus => "status+le16",
        PanDataRecordFormat::Be16WithStatusNoMarker => "status+be16(no-marker)",
        PanDataRecordFormat::Le16WithStatusNoMarker => "status+le16(no-marker)",
        PanDataRecordFormat::Be24LargeRecord => "status+be24(marker-ff)",
    }
}

fn data_section_name(
    base_name: &str,
    header_bytes: &[u8],
) -> anyhow::Result<String> {
    let Some(marker) = header_bytes.first() else {
        return Ok(base_name.to_string());
    };
    if *marker == 0 {
        return Ok(base_name.to_string());
    }
    let Some(header_tail) = header_bytes.get(1..) else {
        return Ok(base_name.to_string());
    };
    if header_tail.iter().any(|byte| *byte != 0) {
        return Ok(base_name.to_string());
    }

    let _marker_text = ctb_formats_encoding::decode(
        ctb_formats_encoding::CharEncoding::mac_roman(),
        &[*marker],
    )
    .context("Invalid MacRoman DATA section marker")?;
    Ok(base_name.to_string())
}

fn data_section_has_unsupported_marker(header_bytes: &[u8]) -> bool {
    let Some(marker) = header_bytes.first().copied() else {
        return false;
    };
    if marker == 0 {
        return false;
    }

    let Some(tail) = header_bytes.get(1..) else {
        return false;
    };
    if tail.iter().any(|byte| *byte != 0) {
        return false;
    }

    !marker.is_ascii()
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
    use ctb_utilities::anyhow::ensure;

    use super::*;


    #[crate::ctb_test]
    fn test_parse_data_payload_supports_fe_be16_record_lengths()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![PanSchemaField {
                index: 0,
                name: "Token".to_string(),
                width: 20,
                type_code: 0,
                type_label: "Text".to_string(),
                field_type: PanFieldType::Text,
                output_pattern: None,
                ..Default::default()
            }],
        };

        let payload = vec![
            0, 0, 0, 0, 0, 0, // DATA section header bytes
            0xfe, 0x00, 0x09, 0x00,
            0x00, // FE + BE16 record length + 2-byte marker
            0x01, // per-record status byte
            0x03, b'A', b'B', // single text field, length-prefixed
            0, 0, // trailing zeros
        ];

        let (records, header_bytes, trailing_bytes) =
            parse_data_payload(&payload, 0x1000, &schema)?;
        ensure!(header_bytes == vec![0, 0, 0, 0, 0, 0]);
        ensure!(records.len() == 1);
        ensure!(trailing_bytes == vec![0, 0]);

        let first = records.first().context("Expected one parsed DATA row")?;
        ensure!(first.fields.len() == 1);
        ensure!(matches!(
            first.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "AB"
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_supports_be32_prefixed_header()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![PanSchemaField {
                index: 0,
                name: "Token".to_string(),
                width: 20,
                type_code: 0,
                type_label: "Text".to_string(),
                field_type: PanFieldType::Text,
                output_pattern: None,
                ..Default::default()
            }],
        };

        let payload = vec![
            0x00, 0x00, 0x00, 0x01, 0x00,
            0x00, // BE32-prefixed DATA header
            0x07, 0x00, 0x00, 0x00, // LE32 record length
            0x03, b'A', b'B', // single text field, length-prefixed
            0, 0, // trailing zeros
        ];

        let (records, header_bytes, trailing_bytes) =
            parse_data_payload(&payload, 0x1100, &schema)?;
        ensure!(header_bytes == vec![0, 0, 0, 1, 0, 0]);
        ensure!(records.len() == 1);
        ensure!(trailing_bytes == vec![0, 0]);

        let first = records.first().context("Expected one parsed DATA row")?;
        ensure!(matches!(
            first.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "AB"
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_supports_le24_status_record_lengths()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![PanSchemaField {
                index: 0,
                name: "Token".to_string(),
                width: 20,
                type_code: 0,
                type_label: "Text".to_string(),
                field_type: PanFieldType::Text,
                output_pattern: None,
                ..Default::default()
            }],
        };

        let payload = vec![
            0, 0, 0, 0, 0, 0, // DATA section header bytes
            0x07, 0x00, 0x00, // LE24 record length
            0x01, // per-record status byte
            0x03, b'A', b'B', // single text field, length-prefixed
            0, 0, // trailing zeros
        ];

        let (records, header_bytes, trailing_bytes) =
            parse_data_payload(&payload, 0x3000, &schema)?;
        ensure!(header_bytes == vec![0, 0, 0, 0, 0, 0]);
        ensure!(records.len() == 1);
        ensure!(trailing_bytes == vec![0, 0]);

        let first = records.first().context("Expected one parsed DATA row")?;
        ensure!(first.fields.len() == 1);
        ensure!(matches!(
            first.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "AB"
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_supports_zero_length_field_entries()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Token".to_string(),
                    width: 20,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Body".to_string(),
                    width: 200,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        let payload = vec![
            0, 0, 0, 0, 0, 0, // DATA section header bytes
            0xfe, 0x00, 0x0b, 0x00,
            0x00, // FE + BE16 record length + 2-byte marker
            0x01, // per-record status byte
            0x00, // empty field using zero-length entry
            0x04, b'A', b'B', b'C', // non-empty text field
            0, 0, // trailing zeros
        ];

        let (records, _header_bytes, trailing_bytes) =
            parse_data_payload(&payload, 0x2000, &schema)?;
        ensure!(records.len() == 1);
        ensure!(trailing_bytes == vec![0, 0]);

        let first = records.first().context("Expected one parsed DATA row")?;
        ensure!(matches!(
            first.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value.is_empty()
        ));
        ensure!(matches!(
            first.fields.get(1).map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "ABC"
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_data_section_with_non_ascii_marker_is_skipped() -> anyhow::Result<()>
    {
        let pan_file = crate::get_pan_data("fixtures/Sample with patterns.pan")
            .context("Could not load fixtures/Sample with patterns.pan")?;

        let parsed = parse_pan(&pan_file)?;
        let data = parsed.data.context("Expected DATA records to be parsed")?;
        ensure!(data.records.len() == 3);

        let first_record =
            data.records.first().context("Expected first DATA record")?;
        ensure!(matches!(
            first_record.fields.get(3).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.11"
        ));

        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_data_payload_byte8_with_status_4byte_header()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Park".to_string(),
                    width: 100,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "State".to_string(),
                    width: 50,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // DATA section payload with 2-byte section header
        let mut payload = vec![0x00, 0x00];

        // Record 0: sz=16 (0x10), header=[0x10, 0x80, 0x00, 0x01]
        // Field 0: len=6 (1 + 5 bytes "Zion ") -> "Zion "
        // Field 1: len=3 (1 + 2 bytes "UT") -> "UT"
        // Total record bytes = 4 (header) + 6 (f0) + 3 (f1) + 2 (pad) + 1 (trailer 0x10) = 16
        payload.extend_from_slice(&[
            0x10, 0x80, 0x00,
            0x01, // 4-byte header: sz=16, flag=0x80, status=0x00, 0x01
            0x06, b'Z', b'i', b'o', b'n', b' ', // Field 0
            0x03, b'U', b'T', // Field 1
            0x00, 0x00, // padding within declared sz
            0x10, // 1-byte trailer matching sz
        ]);

        // Record 1: sz=17 (0x11), header=[0x11, 0x80, 0x00, 0x07]
        // Field 0: len=7 (1 + 6 bytes "Acadia") -> "Acadia"
        // Field 1: len=3 (1 + 2 bytes "ME") -> "ME"
        // Total record bytes = 4 (header) + 7 (f0) + 3 (f1) + 2 (pad) + 1 (trailer 0x11) = 17
        payload.extend_from_slice(&[
            0x11, 0x80, 0x00,
            0x07, // 4-byte header: sz=17, flag=0x80, status=0x00, 0x07
            0x07, b'A', b'c', b'a', b'd', b'i', b'a', // Field 0
            0x03, b'M', b'E', // Field 1
            0x00, 0x00, // padding within declared sz
            0x11, // 1-byte trailer matching sz
        ]);

        let (records, _, trailing) =
            parse_data_payload(&payload, 0x1000, &schema)?;
        ensure!(records.len() == 2);
        ensure!(trailing.is_empty());

        let r0_f0 = records.first().and_then(|r| r.fields.first());
        ensure!(
            matches!(r0_f0.map(|f| &f.value), Some(PanDataValue::Text(val)) if val == "Zion ")
        );

        let r1_f0 = records.get(1).and_then(|r| r.fields.first());
        ensure!(
            matches!(r1_f0.map(|f| &f.value), Some(PanDataValue::Text(val)) if val == "Acadia")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_fe_be16_5byte_header_field_alignment()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0,
            widths_section_offset: 0,
            types_section_offset: 0,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Token".to_string(),
                    width: 100,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Params".to_string(),
                    width: 100,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte DATA section header
        let mut payload = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        // Record 0: 5-byte header [0xfe, 0x00, 0x12, 0x00, 0x00], status=0x01
        // Field 0: len=3 -> "?("
        // Field 1: len=9 -> "PARAM1,P2"
        // Total = 5 (header) + 1 (status) + 3 (f0) + 9 (f1) = 18 (0x12)
        payload.extend_from_slice(&[
            0xfe, 0x00, 0x12, 0x00, 0x00, // 5-byte BE16 header
            0x01, // status byte
            0x03, b'?', b'(', // Field 0 ("Token")
            0x09, b'P', b'A', b'R', b'A', b'M', b'1', b',',
            b'P', // Field 1 ("Params")
        ]);

        let (records, _, _) = parse_data_payload(&payload, 0x2000, &schema)?;
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "?(")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "PARAM1,P")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_fe_be16_with_nonzero_flags() -> anyhow::Result<()>
    {
        let schema = PanSchema {
            names_section_offset: 0x1000,
            types_section_offset: 0x1050,
            widths_section_offset: 0x1080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Title".to_string(),
                    width: 10,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Name".to_string(),
                    width: 15,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte DATA section header
        let mut payload = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00];

        // Record with non-zero flags in bytes 3..4: [0xfe, 0x00, 0x12, 0x06, 0xf8]
        // status byte = 0xe0
        // Field 0: len=8 -> "Senator" (1 len byte + 7 chars)
        // Field 1: len=4 -> "Tim" (1 len byte + 3 chars)
        // Total = 5 (header) + 1 (status) + 8 (f0) + 4 (f1) = 18 (0x12)
        payload.extend_from_slice(&[
            0xfe, 0x00, 0x12, 0x06,
            0xf8, // 5-byte BE16 header with non-zero flags
            0xe0, // status byte
            0x08, b'S', b'e', b'n', b'a', b't', b'o',
            b'r', // Field 0 ("Title")
            0x04, b'T', b'i', b'm', // Field 1 ("Name")
        ]);

        let (records, _, _) = parse_data_payload(&payload, 0x1000, &schema)?;
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "Senator")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "Tim")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_le24_starting_at_offset_2() -> anyhow::Result<()>
    {
        let schema = PanSchema {
            names_section_offset: 0x1000,
            types_section_offset: 0x1050,
            widths_section_offset: 0x1080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Currency".to_string(),
                    width: 15,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Symbol".to_string(),
                    width: 5,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 2-byte DATA section header [0x00, 0x00] followed immediately by LE24 record
        // Record size: 4 (header+status) + 14 (Field 0) + 2 (Field 1) = 20 (0x14)
        let mut payload = vec![0x00, 0x00];
        payload.extend_from_slice(&[
            0x14, 0x00, 0x00, // 3-byte LE24 size
            0x01, // status byte
            0x0e, b'B', b'r', b'i', b't', b'i', b's', b'h', b' ', b'P', b'o',
            b'u', b'n', b'd', // Field 0
            0x02, b'$', // Field 1
        ]);

        let (records, _, _) = parse_data_payload(&payload, 0x1000, &schema)?;
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "British Pound")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "$")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_6byte_be_length_prefix() -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0x2000,
            types_section_offset: 0x2050,
            widths_section_offset: 0x2080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "CustomerID".to_string(),
                    width: 10,
                    type_code: 6,
                    type_label: "Integer".to_string(),
                    field_type: PanFieldType::Integer,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Class".to_string(),
                    width: 15,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte section header [0x00, 0x00, hi, lo, 0x00, 0x00] followed by LE24 record
        // Record size = 4 (header+status) + 3 (Field 0: int 1000 = [232, 3]) + 7 (Field 1: "Dealer") = 14 (0x0e)
        let mut payload = vec![0x00, 0x00, 0x00, 0x0e, 0x00, 0x00];
        payload.extend_from_slice(&[
            0x0e, 0x00, 0x00, // 3-byte LE24 size
            0x00, // status byte
            0x03, 0xe8, 0x03, // Field 0: Integer 1000
            0x07, b'D', b'e', b'a', b'l', b'e',
            b'r', // Field 1: Text "Dealer"
        ]);

        let (records, header_bytes, _) =
            parse_data_payload(&payload, 0x2000, &schema)?;
        ensure!(header_bytes.len() == 6);
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Integer(i) if i == "1000")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "Dealer")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_6byte_le_length_prefix_fe_be16()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0x3000,
            types_section_offset: 0x3050,
            widths_section_offset: 0x3080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "TrackingNumber".to_string(),
                    width: 20,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Status".to_string(),
                    width: 20,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte section header [lo, hi, 0x00, 0x00, 0x00, 0x00] followed by FE+BE16 record
        // Record size = 6 (header+flags+status) + 13 (Field 0) + 18 (Field 1) = 37 (0x0025)
        let mut payload = vec![0x25, 0x00, 0x00, 0x00, 0x00, 0x00];
        payload.extend_from_slice(&[
            0xfe, 0x00, 0x25, // FE prefix + BE16 size (37)
            0x00, 0x00, // flags
            0x00, // status byte
            0x0d, b'8', b'2', b'9', b'1', b'7', b'7', b'3', b'9', b'3', b'1',
            b'3', b'6', // Field 0
            0x12, b'D', b'e', b'l', b'i', b'v', b'e', b'r', b'y', b' ', b'C',
            b'o', b'm', b'p', b'l', b'e', b't', b'e', // Field 1
        ]);

        let (records, header_bytes, _) =
            parse_data_payload(&payload, 0x3000, &schema)?;
        ensure!(header_bytes.len() == 6);
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "829177393136")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "Delivery Complete")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_6byte_tag_prefix_sample_structure()
    -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0x4000,
            types_section_offset: 0x4050,
            widths_section_offset: 0x4080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Name".to_string(),
                    width: 20,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Score".to_string(),
                    width: 10,
                    type_code: 6,
                    type_label: "Integer".to_string(),
                    field_type: PanFieldType::Integer,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte section header [b'S', 0x00, 0x00, 0x00, 0x00, 0x00] followed by LE24 record
        // Record size = 4 (header+status) + 6 ("Alice") + 2 (score 42) = 12 (0x0c)
        let mut payload = vec![b'S', 0x00, 0x00, 0x00, 0x00, 0x00];
        payload.extend_from_slice(&[
            0x0c, 0x00, 0x00, // 3-byte LE24 size
            0x00, // status byte
            0x06, b'A', b'l', b'i', b'c', b'e', // Field 0
            0x02, 0x2a, // Field 1: Integer 42
        ]);

        let (records, header_bytes, _) =
            parse_data_payload(&payload, 0x4000, &schema)?;
        ensure!(header_bytes.len() == 6);
        ensure!(header_bytes[0] == b'S');
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "Alice")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Integer(i) if i == "42")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_6byte_arbitrary_prefix() -> anyhow::Result<()> {
        let schema = PanSchema {
            names_section_offset: 0x5000,
            types_section_offset: 0x5050,
            widths_section_offset: 0x5080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Function".to_string(),
                    width: 20,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "Body".to_string(),
                    width: 30,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte arbitrary section header [0x56, 0x11, 0x03, 0x00, 0x00, 0x00]
        // Byte8 record: total size = 26 (0x1a)
        // 4 header bytes: [0x1a, 0x00, 0x00, 0x01]
        // Field 0: 6 bytes [0x06, 'm', 'o', 'n', 'e', 'y']
        // Field 1: 15 bytes [0x0f, 'p', 'a', 't', 't', 'e', 'r', 'n', '(', 'n', 'u', 'm', 'b', 'e', 'r']
        // Trailer: 1 byte [0x1a] -> total = 4 + 6 + 15 + 1 = 26
        let mut payload = vec![0x56, 0x11, 0x03, 0x00, 0x00, 0x00];
        payload.extend_from_slice(&[
            0x1a, 0x00, 0x00, 0x01, 0x06, b'm', b'o', b'n', b'e', b'y', 0x0f,
            b'p', b'a', b't', b't', b'e', b'r', b'n', b'(', b'n', b'u', b'm',
            b'b', b'e', b'r', 0x1a,
        ]);

        let (records, header_bytes, _) =
            parse_data_payload(&payload, 0x5000, &schema)?;
        ensure!(header_bytes.len() == 6);
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "money")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "pattern(number")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_data_payload_c0_compressed_control_byte() -> anyhow::Result<()>
    {
        let schema = PanSchema {
            names_section_offset: 0x6000,
            types_section_offset: 0x6050,
            widths_section_offset: 0x6080,
            fields: vec![
                PanSchemaField {
                    index: 0,
                    name: "Year".to_string(),
                    width: 10,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
                PanSchemaField {
                    index: 1,
                    name: "State".to_string(),
                    width: 5,
                    type_code: 0,
                    type_label: "Text".to_string(),
                    field_type: PanFieldType::Text,
                    output_pattern: None,
                    ..Default::default()
                },
            ],
        };

        // 6-byte section header
        let mut payload = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        // Record size = 15 (0x0f)
        // 4 header bytes: [0x0f, 0x00, 0x00, 0x01]
        // Field 0: 5 bytes [0x05, '1', '9', '7', '6']
        // Field 1: control byte 0xc0 followed by [0x04, 'A', 'K'] -> 4 bytes
        // Trailer: [0x0f] -> total = 4 + 5 + 4 + 1 = 14 (+ 1 status/pad = 15)
        payload.extend_from_slice(&[
            0x0f, 0x00, 0x00, 0x01, 0x05, b'1', b'9', b'7', b'6', 0xc0, 0x04,
            b'A', b'K', 0x00, 0x0f,
        ]);

        let (records, _, _) = parse_data_payload(&payload, 0x6000, &schema)?;
        ensure!(records.len() == 1);
        ensure!(
            matches!(&records[0].fields[0].value, PanDataValue::Text(t) if t == "1976")
        );
        ensure!(
            matches!(&records[0].fields[1].value, PanDataValue::Text(t) if t == "AK")
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_detect_data_obfuscation_params() -> anyhow::Result<()> {
        let plain_payload = vec![0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06];
        ensure!(detect_data_obfuscation_params(&plain_payload).is_none());

        // Step 0x0e, subtractive
        ensure!(
            detect_data_obfuscation_params(&[
                0x50, 0x46, 0xa0, 0x2b, 0x18, 0x0a, 0x03, 0xef, 0x66, 0x7d
            ]) == Some(PanDataObfuscation::Sub {
                key_start: 0x50,
                step: 0x0e,
            })
        );

        // Step 0x64, additive
        ensure!(
            detect_data_obfuscation_params(&[
                0x42, 0xa6, 0x0a, 0x6e, 0xd2, 0x36, 0x8e, 0xfe, 0x62, 0xc7
            ]) == Some(PanDataObfuscation::Add {
                key_start: 0x42,
                step: 0x64,
            })
        );

        // Step 0x26, additive
        ensure!(
            detect_data_obfuscation_params(&[
                0x52, 0x78, 0x9e, 0xc4, 0xea, 0x10, 0x29, 0x5c, 0x82, 0xa8
            ]) == Some(PanDataObfuscation::Add {
                key_start: 0x52,
                step: 0x26,
            })
        );

        // Step 0x12, additive
        ensure!(
            detect_data_obfuscation_params(&[
                0x5e, 0x70, 0x82, 0x94, 0xa6, 0xb8, 0xc0, 0xdc, 0xee, 0x00
            ]) == Some(PanDataObfuscation::Add {
                key_start: 0x5e,
                step: 0x12,
            })
        );

        // Step 0x0e, additive
        ensure!(
            detect_data_obfuscation_params(&[
                0x40, 0x4e, 0x5c, 0x6a, 0x78, 0x86, 0x92, 0xa2, 0xb0, 0xbe
            ]) == Some(PanDataObfuscation::Add {
                key_start: 0x40,
                step: 0x0e,
            })
        );

        Ok(())
    }
}
