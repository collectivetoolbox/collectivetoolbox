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

//! Panorama `NAME`/`WIDT`/`TYPE` schema reconstruction and obfuscated macro procedure extraction.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn extract_schemas_from_sections(
    sections: &[PanSection],
    is_be: bool,
) -> anyhow::Result<Vec<PanSchema>> {
    if sections.is_empty() {
        return Ok(Vec::new());
    }

    let mut schemas = Vec::new();
    let mut seen_schema_offsets = std::collections::BTreeSet::new();

    for preferred_kind in [Some(0x83u8), None] {
        for (index, section) in sections.iter().enumerate() {
            if let Some(kind) = preferred_kind {
                if section.kind != kind {
                    continue;
                }
            } else if section.kind == 0x83 {
                continue;
            }

            if section.name != "NAMES" {
                continue;
            }
            if seen_schema_offsets.contains(&section.offset) {
                continue;
            }

            let Some(schema) =
                build_schema_from_names_section(sections, index, is_be)?
            else {
                continue;
            };

            seen_schema_offsets.insert(schema.names_section_offset);
            schemas.push(schema);
        }
    }

    Ok(schemas)
}

fn build_schema_from_names_section(
    sections: &[PanSection],
    index: usize,
    is_be: bool,
) -> anyhow::Result<Option<PanSchema>> {
    let Some(section) = sections.get(index) else {
        return Ok(None);
    };
    if section.name != "NAMES" {
        return Ok(None);
    }

    let Some(next_index) = index.checked_add(1) else {
        return Ok(None);
    };
    let Some(remaining_sections) = sections.get(next_index..) else {
        return Ok(None);
    };

    let Some(widths_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "WIDTHS")
    else {
        return Ok(None);
    };

    let Some(types_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "TYPES")
    else {
        return Ok(None);
    };

    let widths = parse_widths_payload(&widths_section.payload, is_be)?;
    if widths.is_empty() {
        return Ok(None);
    }

    let type_codes = parse_types_payload(&types_section.payload, widths.len())?;
    let field_count = widths.len().min(type_codes.len());
    if field_count == 0 {
        return Ok(None);
    }

    let names = parse_names_payload(&section.payload, field_count)?;

    if names.len() != field_count {
        return Ok(None);
    }

    let output_patterns = if let Some(using_section) =
        remaining_sections.iter().find(|candidate| {
            candidate.name == "USING" || candidate.name == "PATTERNS"
        }) {
        parse_string_array_payload(&using_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let formulas = if let Some(eq_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "EQUATIONS")
    {
        parse_string_array_payload(&eq_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let default_values = if let Some(def_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "DEFAULTS")
    {
        parse_string_array_payload(&def_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let prompts = if let Some(prompt_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "PROMPTS")
    {
        parse_string_array_payload(&prompt_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let links = if let Some(link_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "LINKS")
    {
        parse_string_array_payload(&link_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let ranges = if let Some(range_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "RANGE")
    {
        parse_string_array_payload(&range_section.payload, field_count)?
    } else {
        vec![None; field_count]
    };

    let justifications = if let Some(just_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "JUSTIFICATION")
    {
        parse_bytes_payload(&just_section.payload, field_count)?
            .into_iter()
            .map(|b| match b {
                1 => PanJustification::Right,
                2 => PanJustification::Center,
                _ => PanJustification::Left,
            })
            .collect::<Vec<_>>()
    } else {
        vec![PanJustification::Left; field_count]
    };

    let digits_list = if let Some(digits_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "DIGITS")
    {
        parse_bytes_payload(&digits_section.payload, field_count)?
    } else {
        vec![0u8; field_count]
    };

    let clairvoyance_list = if let Some(clair_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "CLAIRVOYANCE")
    {
        parse_bytes_payload(&clair_section.payload, field_count)?
            .into_iter()
            .map(|b| b != 0)
            .collect::<Vec<_>>()
    } else {
        vec![false; field_count]
    };

    let capitalization_list = if let Some(case_section) = remaining_sections
        .iter()
        .find(|candidate| candidate.name == "UPPER CASE")
    {
        parse_bytes_payload(&case_section.payload, field_count)?
            .into_iter()
            .map(|b| match b {
                1 => PanCapitalization::AllUpper,
                2 => PanCapitalization::InitialCaps,
                _ => PanCapitalization::None,
            })
            .collect::<Vec<_>>()
    } else {
        vec![PanCapitalization::None; field_count]
    };

    let fields = names
        .into_iter()
        .zip(widths.into_iter().take(field_count))
        .zip(type_codes.into_iter().take(field_count))
        .enumerate()
        .map(|(field_index, ((name, width), type_code))| PanSchemaField {
            index: field_index,
            name,
            width,
            type_code,
            type_label: type_code_label(type_code).to_string(),
            field_type: map_type_code(type_code),
            output_pattern: output_patterns.get(field_index).cloned().flatten(),
            formula: formulas.get(field_index).cloned().flatten(),
            default_value: default_values.get(field_index).cloned().flatten(),
            prompt: prompts.get(field_index).cloned().flatten(),
            link: links.get(field_index).cloned().flatten(),
            range: ranges.get(field_index).cloned().flatten(),
            digits: match digits_list.get(field_index) {
                Some(d) => *d,
                None => 0,
            },
            justification: match justifications.get(field_index) {
                Some(j) => *j,
                None => PanJustification::Left,
            },
            clairvoyance: match clairvoyance_list.get(field_index) {
                Some(c) => *c,
                None => false,
            },
            capitalization: match capitalization_list.get(field_index) {
                Some(c) => *c,
                None => PanCapitalization::None,
            },
        })
        .collect::<Vec<_>>();

    Ok(Some(PanSchema {
        names_section_offset: section.offset,
        widths_section_offset: widths_section.offset,
        types_section_offset: types_section.offset,
        fields,
    }))
}

fn parse_names_payload(
    payload: &[u8],
    expected_count: usize,
) -> anyhow::Result<Vec<String>> {
    if expected_count == 0 {
        return Ok(Vec::new());
    }

    let names_bytes = if payload.len() >= 7
        && payload.get(0..2) == Some(&[0x00, 0xfe][..])
    {
        let len_hi = *payload
            .get(2)
            .context("NAMES BE16 length high byte missing")?;
        let len_lo = *payload
            .get(3)
            .context("NAMES BE16 length low byte missing")?;
        let declared_bytes = usize::from(u16::from_be_bytes([len_hi, len_lo]));
        if declared_bytes < 7 {
            bail!("NAMES BE16 framed byte count is smaller than header size")
        }
        let names_data_len = declared_bytes
            .checked_sub(7)
            .context("NAMES framed byte count underflow")?;
        let names_data_end = 7usize
            .checked_add(names_data_len)
            .context("NAMES framed byte count overflow")?;
        payload
            .get(7..names_data_end)
            .context("Invalid NAMES framed payload range")?
    } else if payload.len() >= 6 && payload.get(0..2) == Some(&[0x53, 0x00][..])
    {
        let declared_bytes = usize::try_from(read_u32_le(payload, 2)?)
            .context("NAMES byte count does not fit in usize")?;

        if declared_bytes < 6 {
            bail!("NAMES framed byte count is smaller than header size")
        }

        let names_data_len = declared_bytes
            .checked_sub(6)
            .context("NAMES framed byte count underflow")?;
        let names_data_end = 6usize
            .checked_add(names_data_len)
            .context("NAMES framed byte count overflow")?;

        payload
            .get(6..names_data_end)
            .context("Invalid NAMES framed payload range")?
    } else if payload.len() >= 5 && payload.first() == Some(&0) {
        let declared_bytes = usize::try_from(read_u32_le(payload, 1)?)
            .context("NAMES byte count does not fit in usize")?;

        if declared_bytes < 5 {
            bail!("NAMES framed byte count is smaller than header size")
        }

        let names_data_len = declared_bytes
            .checked_sub(5)
            .context("NAMES framed byte count underflow")?;
        let names_data_end = 5usize
            .checked_add(names_data_len)
            .context("NAMES framed byte count overflow")?;

        payload
            .get(5..names_data_end)
            .context("Invalid NAMES framed payload range")?
    } else {
        payload
    };

    let mut names = Vec::with_capacity(expected_count);
    let mut cursor = 0usize;
    for _ in 0..expected_count {
        let record_len = usize::from(
            *names_bytes
                .get(cursor)
                .context("NAMES entry length is missing")?,
        );
        if record_len <= 1 {
            bail!(
                "NAMES entry length is zero before expected field count is reached"
            )
        }

        cursor = cursor
            .checked_add(1)
            .context("NAMES cursor overflow after length")?;

        let name_len = record_len
            .checked_sub(1)
            .context("NAMES entry length underflow")?;
        let name_end = cursor
            .checked_add(name_len)
            .context("NAMES entry length overflow")?;
        let name_raw = names_bytes
            .get(cursor..name_end)
            .context("NAMES entry extends beyond payload")?;
        let name = ctb_formats_encoding::decode(
            ctb_formats_encoding::CharEncoding::mac_roman(),
            name_raw,
        )
        .context("Invalid MacRoman string in NAMES payload")?;
        names.push(name);
        cursor = name_end;
    }

    Ok(names)
}

fn parse_widths_payload(
    payload: &[u8],
    is_be: bool,
) -> anyhow::Result<Vec<u16>> {
    let width_bytes = if payload.get(0..2) == Some(b"HS".as_slice()) {
        payload.get(2..).context("Invalid WIDTHS payload range")?
    } else if (payload.len() & 1) == 1 && payload.first() == Some(&0) {
        payload.get(1..).context("Invalid WIDTHS payload range")?
    } else {
        payload
    };

    if (width_bytes.len() & 1) != 0 {
        bail!("WIDTHS payload length is not an even number of bytes")
    }

    let mut widths = Vec::with_capacity(width_bytes.len() >> 1);
    let mut cursor = 0usize;
    while cursor.saturating_add(2) <= width_bytes.len() {
        let b0 = *width_bytes.get(cursor).context("WIDTHS byte 0 missing")?;
        let b1 = *width_bytes
            .get(cursor.saturating_add(1))
            .context("WIDTHS byte 1 missing")?;
        let width = if is_be {
            u16::from_be_bytes([b0, b1])
        } else {
            u16::from_le_bytes([b0, b1])
        };
        widths.push(width);
        cursor = cursor.saturating_add(2);
    }

    Ok(widths)
}

fn parse_types_payload(
    payload: &[u8],
    expected_count: usize,
) -> anyhow::Result<Vec<u8>> {
    let payload = if payload.get(0..2) == Some(&[0x53, 0x00][..]) {
        payload.get(2..).context("Invalid TYPES payload range")?
    } else {
        payload
    };

    let payload =
        if payload.len() > expected_count && payload.first() == Some(&0) {
            payload.get(1..).context("Invalid TYPES payload range")?
        } else {
            payload
        };

    if payload.len() < expected_count {
        bail!("TYPES payload has fewer values than NAMES")
    }

    Ok(payload
        .get(..expected_count)
        .context("Invalid TYPES payload range")?
        .to_vec())
}

fn parse_string_array_payload(
    payload: &[u8],
    expected_count: usize,
) -> anyhow::Result<Vec<Option<String>>> {
    if expected_count == 0 || payload.is_empty() {
        return Ok(vec![None; expected_count]);
    }

    let array_bytes = if payload.len() >= 7
        && payload.get(0..2) == Some(&[0x00, 0xfe][..])
    {
        let len_hi = *payload
            .get(2)
            .context("String array BE16 length high byte missing")?;
        let len_lo = *payload
            .get(3)
            .context("String array BE16 length low byte missing")?;
        let declared_bytes = usize::from(u16::from_be_bytes([len_hi, len_lo]));
        let end = declared_bytes.min(payload.len());
        match payload.get(7..end) {
            Some(slice) => slice,
            None => &[],
        }
    } else if payload.len() >= 6 && payload.get(0..2) == Some(&[0x47, 0x00][..])
    {
        let declared_bytes = usize::try_from(read_u32_le(payload, 2)?)
            .context("String array byte count does not fit in usize")?;
        let end = declared_bytes.min(payload.len());
        match payload.get(6..end) {
            Some(slice) => slice,
            None => &[],
        }
    } else if payload.len() >= 5 && payload.first() == Some(&0) {
        let declared_bytes = usize::try_from(read_u32_le(payload, 1)?)
            .context("String array byte count does not fit in usize")?;
        let end = declared_bytes.min(payload.len());
        match payload.get(5..end) {
            Some(slice) => slice,
            None => &[],
        }
    } else if payload.len() >= 4
        && payload.get(1..4) == Some(&[0x00, 0x00, 0x00][..])
    {
        let first_byte = match payload.first() {
            Some(&b) => b,
            None => 0,
        };
        let declared_bytes = usize::from(first_byte);
        let end = declared_bytes.min(payload.len());
        match payload.get(4..end) {
            Some(slice) => slice,
            None => &[],
        }
    } else {
        payload
    };

    let mut items = Vec::with_capacity(expected_count);
    let mut cursor = 0usize;
    for _ in 0..expected_count {
        let Some(&len_b) = array_bytes.get(cursor) else {
            items.push(None);
            continue;
        };

        let (header_len, item_len) = if len_b == 0x7e {
            let hi = match array_bytes.get(cursor.saturating_add(1)) {
                Some(&b) => b,
                None => 0,
            };
            let lo = match array_bytes.get(cursor.saturating_add(2)) {
                Some(&b) => b,
                None => 0,
            };
            let total = usize::from(u16::from_be_bytes([hi, lo]));
            (3usize, total.saturating_sub(3))
        } else if len_b == 0x7f {
            let b1 = match array_bytes.get(cursor.saturating_add(1)) {
                Some(&b) => b,
                None => 0,
            };
            let b2 = match array_bytes.get(cursor.saturating_add(2)) {
                Some(&b) => b,
                None => 0,
            };
            let b3 = match array_bytes.get(cursor.saturating_add(3)) {
                Some(&b) => b,
                None => 0,
            };
            let total = (usize::from(b1) << 16)
                | (usize::from(b2) << 8)
                | usize::from(b3);
            (4usize, total.saturating_sub(4))
        } else {
            let total = usize::from(len_b);
            (1usize, total.saturating_sub(1))
        };

        cursor = cursor.saturating_add(header_len);
        let end = cursor.saturating_add(item_len).min(array_bytes.len());
        let raw = match array_bytes.get(cursor..end) {
            Some(slice) => slice,
            None => &[],
        };
        cursor = end;

        if raw.is_empty() {
            items.push(None);
        } else {
            let s = ctb_formats_encoding::decode(
                ctb_formats_encoding::CharEncoding::mac_roman(),
                raw,
            )
            .context("Invalid MacRoman string in string array payload")?;
            items.push(Some(s));
        }
    }

    Ok(items)
}

fn parse_using_payload(
    payload: &[u8],
    expected_count: usize,
) -> anyhow::Result<Vec<Option<String>>> {
    parse_string_array_payload(payload, expected_count)
}

fn parse_bytes_payload(
    payload: &[u8],
    expected_count: usize,
) -> anyhow::Result<Vec<u8>> {
    let payload =
        if payload.len() > expected_count && payload.first() == Some(&0) {
            payload.get(1..).context("Invalid bytes payload range")?
        } else {
            payload
        };

    let mut result = Vec::with_capacity(expected_count);
    for i in 0..expected_count {
        let byte = match payload.get(i) {
            Some(&b) => b,
            None => 0,
        };
        result.push(byte);
    }
    Ok(result)
}

pub(super) fn parse_launch_payload(payload: &[u8]) -> Option<String> {
    if payload.len() < 2 {
        return None;
    }
    let last_len = usize::from(*payload.last()?);
    if last_len > 0 && last_len < payload.len() {
        let start = payload.len().saturating_sub(last_len);
        let name_bytes = payload.get(start..)?;
        if name_bytes
            .iter()
            .all(|&b| b.is_ascii_graphic() || b == b' ')
        {
            return String::from_utf8(name_bytes.to_vec()).ok();
        }
    }
    if payload.len() >= 8 {
        for offset in (20..payload.len().saturating_sub(2)).rev() {
            let slen = usize::from(*payload.get(offset)?);
            if (3..=32).contains(&slen)
                && offset.saturating_add(1).saturating_add(slen)
                    <= payload.len()
            {
                let start = offset.saturating_add(1);
                let end = start.saturating_add(slen);
                let name_bytes = payload.get(start..end)?;
                if name_bytes
                    .iter()
                    .all(|&b| b.is_ascii_graphic() || b == b' ')
                {
                    return String::from_utf8(name_bytes.to_vec()).ok();
                }
            }
        }
    }
    None
}

pub(super) fn parse_rc_payload(payload: &[u8], is_be: bool) -> Option<usize> {
    if payload.len() < 4 {
        return None;
    }
    let b0 = *payload.first()?;
    let b1 = *payload.get(1)?;
    let b2 = *payload.get(2)?;
    let b3 = *payload.get(3)?;
    let raw_u32 = if is_be {
        u32::from_be_bytes([b0, b1, b2, b3])
    } else {
        u32::from_le_bytes([b0, b1, b2, b3])
    };
    let val = usize::try_from(raw_u32).ok()?;
    if val > 0 { Some(val) } else { None }
}

fn decode_macro_procedure_bytes(chunk: &[u8]) -> Option<String> {
    if chunk.is_empty() {
        return None;
    }
    let is_valid = chunk.iter().all(|&b| {
        (0x20..=0x7E).contains(&b)
            || b == b'\r'
            || b == b'\n'
            || b == b'\t'
            || b >= 0x80
    });
    if !is_valid {
        return None;
    }

    let decoded = ctb_formats_encoding::decode(
        ctb_formats_encoding::CharEncoding::mac_roman(),
        chunk,
    )
    .ok()?;

    let mut result = String::new();
    for line in decoded.split('\r') {
        let trimmed = line.trim_end();
        result.push_str(trimmed);
        result.push('\n');
    }
    Some(result)
}

pub fn extract_macro_code_bytes(
    macro_bytes: &[u8],
    name_len: usize,
) -> Option<&[u8]> {
    let body = macro_bytes.get(6usize.saturating_add(name_len)..)?;
    if body.len() < 3 {
        return None;
    }

    // 1. Structural parse: 2-byte BE or LE length prefix at pos - 2
    for pos in (2..body.len()).rev() {
        if let (Some(&b0), Some(&b1)) = (
            body.get(pos.saturating_sub(2)),
            body.get(pos.saturating_sub(1)),
        ) {
            let l_be = usize::from(u16::from_be_bytes([b0, b1]));
            let l_le = usize::from(u16::from_le_bytes([b0, b1]));

            for len in [l_be, l_le] {
                if len > 0
                    && pos.saturating_add(len) <= body.len()
                    && (pos.saturating_add(len) == body.len()
                        || pos.saturating_add(len)
                            == body.len().saturating_sub(1))
                {
                    if let Some(chunk) = body.get(pos..pos.saturating_add(len))
                    {
                        let is_valid = chunk.iter().all(|&b| {
                            (0x20..=0x7E).contains(&b)
                                || b == b'\r'
                                || b == b'\n'
                                || b == b'\t'
                                || b >= 0x80
                        });
                        if is_valid {
                            return Some(chunk);
                        }
                    }
                }
            }
        }
    }

    // 2. Fallback: 4-byte BE or LE length prefix at pos - 4
    for pos in (4..body.len()).rev() {
        if let (Some(&b0), Some(&b1), Some(&b2), Some(&b3)) = (
            body.get(pos.saturating_sub(4)),
            body.get(pos.saturating_sub(3)),
            body.get(pos.saturating_sub(2)),
            body.get(pos.saturating_sub(1)),
        ) {
            let l_be =
                match usize::try_from(u32::from_be_bytes([b0, b1, b2, b3])) {
                    Ok(l) => l,
                    Err(_) => 0,
                };
            let l_le =
                match usize::try_from(u32::from_le_bytes([b0, b1, b2, b3])) {
                    Ok(l) => l,
                    Err(_) => 0,
                };

            for len in [l_be, l_le] {
                if len > 0
                    && pos.saturating_add(len) <= body.len()
                    && (pos.saturating_add(len) == body.len()
                        || pos.saturating_add(len)
                            == body.len().saturating_sub(1))
                {
                    if let Some(chunk) = body.get(pos..pos.saturating_add(len))
                    {
                        let is_valid = chunk.iter().all(|&b| {
                            (0x20..=0x7E).contains(&b)
                                || b == b'\r'
                                || b == b'\n'
                                || b == b'\t'
                                || b >= 0x80
                        });
                        if is_valid {
                            return Some(chunk);
                        }
                    }
                }
            }
        }
    }

    None
}

fn extract_macro_code(macro_bytes: &[u8], name_len: usize) -> Option<String> {
    let chunk = extract_macro_code_bytes(macro_bytes, name_len)?;
    decode_macro_procedure_bytes(chunk)
}

/// Deobfuscate a Panorama macro from a read-only ("locked") database using a
/// position-dependent XOR stream cipher.
///
/// In locked Panorama databases, the macro body (from the compiled bytecode
/// header through the trailing source code) is obfuscated with a linear XOR
/// stream cipher. In big-endian files, the bytecode header
/// `[0xFF, 0xEC, 0x00, 0x00, 0x00, 0x00]` appears as
/// `[0xF9, 0xE5, 0x0C, 0x0F, 0x12, 0x15]`, and in little-endian files
/// `[0xEC, 0xFF, 0x00, 0x00, 0x00, 0x00]` appears as
/// `[0xEA, 0xF6, 0x0C, 0x0F, 0x12, 0x15]`.
/// The stream cipher parameters are derived directly from the header differences:
/// `k0 = w[0] ^ expected_0`, `k1 = w[1] ^ expected_1`, `step = k1 - k0`, and
/// `start = k0 / step`, giving key `((k + start) * step) & 0xFF`.
fn deobfuscate_macro_payload(macro_bytes: &[u8], name_len: usize) -> Vec<u8> {
    let header_len = 6usize.saturating_add(name_len);
    let Some(body) = macro_bytes.get(header_len..) else {
        return macro_bytes.to_vec();
    };

    const BE_LOCKED_MAGIC: [u8; 6] = [0xf9, 0xe5, 0x0c, 0x0f, 0x12, 0x15];
    const LE_LOCKED_MAGIC: [u8; 6] = [0xea, 0xf6, 0x0c, 0x0f, 0x12, 0x15];

    let magic_info = body.windows(6).enumerate().find_map(|(pos, w)| {
        if w == BE_LOCKED_MAGIC {
            Some((pos, true))
        } else if w == LE_LOCKED_MAGIC {
            Some((pos, false))
        } else {
            None
        }
    });

    let Some((pos, is_be)) = magic_info else {
        return macro_bytes.to_vec();
    };

    let body_split = header_len.saturating_add(pos);
    let Some(prefix) = macro_bytes.get(..body_split) else {
        return macro_bytes.to_vec();
    };
    let Some(ciphertext) = macro_bytes.get(body_split..) else {
        return macro_bytes.to_vec();
    };

    let expected_0 = if is_be { 0xff } else { 0xec };
    let expected_1 = if is_be { 0xec } else { 0xff };
    let Some(&b0) = ciphertext.first() else {
        return macro_bytes.to_vec();
    };
    let Some(&b1) = ciphertext.get(1) else {
        return macro_bytes.to_vec();
    };
    let k0 = b0 ^ expected_0;
    let k1 = b1 ^ expected_1;
    let step = k1.wrapping_sub(k0);
    // Reason for fallback: default starting key offset is 2 for standard macro magic
    let start = k0.checked_div(step).unwrap_or(2);

    let mut result = Vec::with_capacity(macro_bytes.len());
    result.extend_from_slice(prefix);

    for (idx, &b) in ciphertext.iter().enumerate() {
        // Reason for fallback: idx & 0xff is strictly <= 255 and fits in u8
        let idx_u8 = u8::try_from(idx & 0xff).unwrap_or(0);
        let key = idx_u8.wrapping_add(start).wrapping_mul(step);
        result.push(b ^ key);
    }

    result
}

impl PanMacroInfo {
    /// Returns the raw byte slice of the procedure source code from the macro payload.
    pub fn raw_code_bytes(&self) -> Option<&[u8]> {
        let name_len = usize::from(*self.payload.get(5)?);
        extract_macro_code_bytes(&self.payload, name_len)
    }
}

pub(super) fn parse_macros_payload(payload: &[u8]) -> Vec<PanMacroInfo> {
    let mut macros = Vec::new();
    let mut cursor = 0usize;
    while cursor.saturating_add(6) < payload.len() {
        let b0 = match payload.get(cursor) {
            Some(&b) => b,
            None => 0,
        };
        let b1 = match payload.get(cursor.saturating_add(1)) {
            Some(&b) => b,
            None => 0,
        };
        let b2 = match payload.get(cursor.saturating_add(2)) {
            Some(&b) => b,
            None => 0,
        };
        let b3 = match payload.get(cursor.saturating_add(3)) {
            Some(&b) => b,
            None => 0,
        };
        let s_be = match usize::try_from(u32::from_be_bytes([b0, b1, b2, b3])) {
            Ok(s) => s,
            Err(_) => 0,
        };
        let s_le = match usize::try_from(u32::from_le_bytes([b0, b1, b2, b3])) {
            Ok(s) => s,
            Err(_) => 0,
        };

        let b4 = match payload.get(cursor.saturating_add(4)) {
            Some(&b) => b,
            None => 0,
        };
        if cursor.saturating_add(5) < payload.len() && b4 == 0x84 {
            let nlen = match payload.get(cursor.saturating_add(5)) {
                Some(&b) => usize::from(b),
                None => 0,
            };
            if cursor.saturating_add(6).saturating_add(nlen) <= payload.len() {
                let name_start = cursor.saturating_add(6);
                let name_end = name_start.saturating_add(nlen);
                let raw_name = match payload.get(name_start..name_end) {
                    Some(slice) => slice,
                    None => &[],
                };
                let name = match ctb_formats_encoding::decode(
                    ctb_formats_encoding::CharEncoding::mac_roman(),
                    raw_name,
                ) {
                    Ok(decoded) => decoded,
                    Err(_) => String::from_utf8_lossy(raw_name).into_owned(),
                };

                let chosen_size = if cursor.saturating_add(s_le)
                    <= payload.len()
                    && s_le >= 6usize.saturating_add(nlen)
                {
                    s_le
                } else if cursor.saturating_add(s_be) <= payload.len()
                    && s_be >= 6usize.saturating_add(nlen)
                {
                    s_be
                } else {
                    0
                };

                if chosen_size > 0 {
                    let raw_macro = match payload
                        .get(cursor..cursor.saturating_add(chosen_size))
                    {
                        Some(slice) => slice,
                        None => &[],
                    };
                    let deobfuscated_macro =
                        deobfuscate_macro_payload(raw_macro, nlen);
                    let code = extract_macro_code(&deobfuscated_macro, nlen);
                    let ast = code.as_deref().and_then(|c| {
                        crate::procedure_parser::parse_procedure(c).ok()
                    });
                    let is_procedure = name.starts_with('.');

                    macros.push(PanMacroInfo {
                        name,
                        size: chosen_size,
                        is_procedure,
                        code,
                        ast,
                        payload: deobfuscated_macro,
                    });
                    cursor = cursor.saturating_add(chosen_size);
                    continue;
                }
            }
        }
        cursor = cursor.saturating_add(1);
    }
    macros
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
    fn test_select_schema_for_data_section_uses_nearest_offset()
    -> anyhow::Result<()> {
        let schema_a = PanSchema {
            names_section_offset: 0x100,
            widths_section_offset: 0x110,
            types_section_offset: 0x120,
            fields: vec![PanSchemaField {
                index: 0,
                name: "A".to_string(),
                width: 10,
                type_code: 0,
                type_label: "Text".to_string(),
                field_type: PanFieldType::Text,
                output_pattern: None,
                ..Default::default()
            }],
        };
        let schema_b = PanSchema {
            names_section_offset: 0x900,
            widths_section_offset: 0x910,
            types_section_offset: 0x920,
            fields: vec![PanSchemaField {
                index: 0,
                name: "B".to_string(),
                width: 10,
                type_code: 0,
                type_label: "Text".to_string(),
                field_type: PanFieldType::Text,
                output_pattern: None,
                ..Default::default()
            }],
        };
        let schemas = vec![schema_a, schema_b];
        let selected = select_schema_for_data_section(&schemas, 0x880)
            .context("Expected a selected schema")?;
        ensure!(selected.names_section_offset == 0x900);

        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_framed_schema_payload_headers() -> anyhow::Result<()> {
        // NAMES with 0x53 0x00 2-byte tag header
        let names_payload = vec![
            0x53, 0x00, // framed tag header
            0x14, 0x00, 0x00,
            0x00, // declared byte count = 20 (6 header + 14 data)
            0x07, b'F', b'i', b'e', b'l', b'd',
            b'A', // 7 bytes (1 len + 6 chars)
            0x07, b'F', b'i', b'e', b'l', b'd',
            b'B', // 7 bytes (1 len + 6 chars)
        ];
        let names = parse_names_payload(&names_payload, 2)?;
        ensure!(names == vec!["FieldA", "FieldB"]);

        // WIDTHS with "HS" 2-byte tag header
        let widths_payload = vec![
            0x48, 0x53, // "HS"
            0x00, 0x64, // 100 BE
            0x00, 0xc8, // 200 BE
        ];
        let widths = parse_widths_payload(&widths_payload, true)?;
        ensure!(widths == vec![100, 200]);

        // TYPES with 0x53 0x00 2-byte tag header
        let types_payload = vec![
            0x53, 0x00, // 0x53 0x00 tag
            0x00, // Type: Text
            0x06, // Type: Integer
        ];
        let types = parse_types_payload(&types_payload, 2)?;
        ensure!(types == vec![0x00, 0x06]);

        // USING with 0x47 0x00 2-byte tag header
        let using_payload = vec![
            0x47, 0x00, // framed tag header
            0x0c, 0x00, 0x00,
            0x00, // declared byte count = 12 (6 header + 6 data)
            0x06, b'$', b'#', b'.', b'#',
            b'#', // 6 bytes (1 len + 5 chars)
        ];
        let using = parse_using_payload(&using_payload, 1)?;
        ensure!(using.len() == 1);
        ensure!(using[0].as_deref() == Some("$#.##"));

        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_types_payload_strips_leading_zero_padding()
    -> anyhow::Result<()> {
        // Example: Phone Bill.pan with leading 0x00 pad followed by 9 field types
        let payload = vec![
            0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x06, 0x00, 0x08, 0x00, 0x49,
        ];
        let types = parse_types_payload(&payload, 9)?;
        ensure!(types.len() == 9);
        ensure!(types[0] == 0x04); // Date
        ensure!(types[1] == 0x00); // Text
        ensure!(types[5] == 0x06); // Integer
        ensure!(types[7] == 0x08); // Fixed(2)
        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_equations_and_design_attributes() -> anyhow::Result<()> {
        let pan_file =
            crate::get_pan_data("fixtures/Sample with patterns v2.pan")
                .context(
                    "Could not load fixtures/Sample with patterns v2.pan",
                )?;

        let parsed = parse_pan(&pan_file)?;
        let schema = parsed.schema.context("Expected schema to be parsed")?;
        ensure!(schema.fields.len() == 9);

        // Check field defaults and patterns
        let date_field = schema
            .fields
            .iter()
            .find(|f| f.name == "ExampleDateField")
            .context("ExampleDateField missing")?;
        ensure!(date_field.default_value.as_deref() == Some("today"));
        ensure!(date_field.output_pattern.as_deref() == Some("MM-DD-YYYY"));

        let fixed2_field = schema
            .fields
            .iter()
            .find(|f| f.name == "ExampleNumericFieldFixed2")
            .context("ExampleNumericFieldFixed2 missing")?;
        ensure!(fixed2_field.output_pattern.as_deref() == Some("#,.## oz"));
        ensure!(fixed2_field.digits == 3);
        ensure!(fixed2_field.justification == PanJustification::Right);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_macros_payload() -> anyhow::Result<()> {
        // Build sample MACROS payload with one macro
        let mut payload = Vec::new();
        // Macro 1: size=31, marker=0x84, name_len=11, name=".Initialize"
        payload.extend_from_slice(&31u32.to_le_bytes());
        payload.push(0x84);
        payload.push(11);
        payload.extend_from_slice(b".Initialize");
        payload.extend_from_slice(&12u16.to_le_bytes());
        payload.extend_from_slice(b"global x\rx=1"); // 12 bytes code

        let macros = parse_macros_payload(&payload);
        ensure!(macros.len() == 1);
        ensure!(macros[0].name == ".Initialize");
        ensure!(macros[0].size == 31);
        ensure!(!macros[0].payload.is_empty());
        ensure!(macros[0].code.as_deref() == Some("global x\nx=1\n"));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_picture_and_choices_field_types() -> anyhow::Result<()> {
        let types = parse_types_payload(&[0x00, 0x01, 0x02, 0x04, 0x06], 5)?;
        ensure!(map_type_code(types[0]) == PanFieldType::Text);
        ensure!(map_type_code(types[1]) == PanFieldType::Picture);
        ensure!(map_type_code(types[2]) == PanFieldType::Choices);
        ensure!(map_type_code(types[3]) == PanFieldType::Date);
        ensure!(map_type_code(types[4]) == PanFieldType::Integer);

        ensure!(type_code_label(1) == "Picture");
        ensure!(type_code_label(2) == "Choices");

        Ok(())
    }


    #[crate::ctb_test]
    fn test_deobfuscate_macro_payload() -> anyhow::Result<()> {
        let name = b".Test";
        let mut macro_bytes = Vec::new();
        macro_bytes.extend_from_slice(&24u32.to_be_bytes());
        macro_bytes.push(0x84);
        macro_bytes.push(u8::try_from(name.len())?);
        macro_bytes.extend_from_slice(name);
        // Prefix before bytecode
        macro_bytes.extend_from_slice(&[0x07, 0x63]);
        // Obfuscated header [0xf9, 0xe5, 0x0c, 0x0f, 0x12, 0x15]
        macro_bytes.extend_from_slice(&[0xf9, 0xe5, 0x0c, 0x0f, 0x12, 0x15]);

        let deobfuscated = deobfuscate_macro_payload(&macro_bytes, name.len());
        let header_len = 6usize.saturating_add(name.len()).saturating_add(2);
        ensure!(
            &deobfuscated[header_len..header_len.saturating_add(6)]
                == &[0xff, 0xec, 0x00, 0x00, 0x00, 0x00]
        );

        Ok(())
    }
}
