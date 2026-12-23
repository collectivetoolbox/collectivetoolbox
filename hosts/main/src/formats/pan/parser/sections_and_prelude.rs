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

//! Panorama prelude header parser and top-level/nested section stream layout scanner.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn parse_prelude_entries(
    pan_file: &[u8],
    is_be: bool,
) -> anyhow::Result<(Vec<PanPreludeEntry>, usize)> {
    let mut entries = Vec::new();
    let mut cursor = 4usize;
    while cursor.saturating_add(2) <= pan_file.len() {
        let kind = *pan_file
            .get(cursor)
            .context("Prelude cursor extends beyond file end")?;
        if !matches!(kind, 0x00..=0x03) {
            break;
        }

        let name_len = usize::from(
            *pan_file
                .get(cursor.saturating_add(1))
                .context("Prelude name length byte is missing")?,
        );
        if name_len == 0 {
            bail!("Prelude entry at offset {cursor:#x} has empty name")
        }

        let name_start = cursor
            .checked_add(2)
            .context("Prelude name start overflow")?;
        let name_end = name_start
            .checked_add(name_len)
            .context("Prelude name length overflow")?;
        if name_end > pan_file.len() {
            bail!("Prelude name at offset {cursor:#x} extends beyond file end")
        }

        let name_raw = pan_file
            .get(name_start..name_end)
            .context("Prelude name range is invalid")?
            .to_vec();
        let name = ctb_formats_encoding::decode(
            ctb_formats_encoding::CharEncoding::mac_roman(),
            &name_raw,
        )
        .with_context(|| {
            format!("Invalid MacRoman prelude name at offset {cursor:#x}")
        })?;

        let mut value_cursor = name_end;
        let mut has_zero_delimiter_before_value = false;
        if (name_end % 2) != 0 {
            has_zero_delimiter_before_value = true;
            value_cursor = value_cursor.saturating_add(1);
        }

        let value_u32_le = match kind {
            0x00 | 0x01 => {
                let value = parse_prelude_kind_0_or_1_value(
                    pan_file,
                    cursor,
                    &mut value_cursor,
                    has_zero_delimiter_before_value,
                    is_be,
                )?;
                Some(value)
            }
            0x02 | 0x03 => parse_prelude_kind_2_or_3_value(
                pan_file,
                &mut value_cursor,
                is_be,
            )?,
            _ => bail!(
                "Unsupported prelude entry kind {kind:#x} at offset {cursor:#x}"
            ),
        };

        entries.push(PanPreludeEntry {
            offset: cursor,
            kind,
            name_raw,
            name,
            has_zero_delimiter_before_value,
            value_u32_le,
        });

        if value_cursor <= cursor {
            bail!("PAN prelude parser did not make progress")
        }
        cursor = value_cursor;

        if matches!(kind, 0x02 | 0x03) && value_u32_le.is_none() {
            break;
        }
    }

    if entries.is_empty() {
        bail!("PAN prelude has no symbolic entries")
    }

    Ok((entries, cursor))
}

fn parse_prelude_kind_0_or_1_value(
    pan_file: &[u8],
    entry_offset: usize,
    value_cursor: &mut usize,
    has_zero_delimiter_before_value: bool,
    is_be: bool,
) -> anyhow::Result<u32> {
    if (*value_cursor).saturating_add(4) > pan_file.len() {
        bail!(
            "Prelude value for entry at offset {entry_offset:#x} extends beyond file end"
        )
    }

    let mut selected_value_cursor = *value_cursor;
    let boundary_after_unshifted = (*value_cursor)
        .checked_add(4)
        .context("Prelude boundary cursor overflow")?;
    let unshifted_score =
        prelude_boundary_score(pan_file, boundary_after_unshifted)?;

    if !has_zero_delimiter_before_value && unshifted_score <= 1 && !is_be {
        let shifted_value_cursor = (*value_cursor)
            .checked_add(1)
            .context("Prelude value cursor overflow")?;
        let shifted_score =
            if shifted_value_cursor.saturating_add(4) <= pan_file.len() {
                let boundary_after_shifted = shifted_value_cursor
                    .checked_add(4)
                    .context("Prelude shifted boundary cursor overflow")?;
                prelude_boundary_score(pan_file, boundary_after_shifted)?
            } else {
                0
            };

        if shifted_score > unshifted_score {
            selected_value_cursor = shifted_value_cursor;
        }
    }

    let value = if is_be {
        read_u32_be(pan_file, selected_value_cursor)?
    } else {
        read_u32_le(pan_file, selected_value_cursor)?
    };
    *value_cursor = selected_value_cursor
        .checked_add(4)
        .context("Prelude cursor overflow after reading value")?;
    Ok(value)
}

fn parse_prelude_kind_2_or_3_value(
    _pan_file: &[u8],
    _value_cursor: &mut usize,
    _is_be: bool,
) -> anyhow::Result<Option<u32>> {
    Ok(None)
}

fn prelude_boundary_score(
    pan_file: &[u8],
    cursor: usize,
) -> anyhow::Result<u8> {
    if cursor >= pan_file.len() {
        return Ok(4);
    }

    let Some(kind) = pan_file.get(cursor) else {
        return Ok(0);
    };
    if matches!(*kind, 0x00..=0x03) {
        let score = match kind {
            0x01 => 3,
            0x02 | 0x03 => 2,
            0x00 => 1,
            _ => 0,
        };
        return Ok(score);
    }

    if section_header_looks_valid(pan_file, cursor)? {
        return Ok(2);
    }

    Ok(0)
}

pub(super) fn parse_top_level_sections(
    pan_file: &[u8],
    first_section_offset: usize,
) -> anyhow::Result<(Vec<PanSection>, usize)> {
    let mut sections = Vec::new();
    let mut cursor = first_section_offset;

    while cursor.saturating_add(6) <= pan_file.len() {
        if !section_header_looks_valid(pan_file, cursor)? {
            break;
        }
        let section = parse_section_at(pan_file, cursor)?;
        let declared_size = usize::try_from(section.declared_size)
            .context("Section size does not fit in usize")?;
        let next_cursor = cursor
            .checked_add(declared_size)
            .context("Section end overflow")?;
        sections.push(section);
        cursor = next_cursor;
    }

    if sections.is_empty() {
        bail!("No top-level PAN sections found at expected offset")
    }

    Ok((sections, cursor))
}

pub(super) fn collect_sections_recursively(
    pan_file: &[u8],
    root_sections: &[PanSection],
) -> anyhow::Result<Vec<PanSection>> {
    let mut all_sections = Vec::new();
    for section in root_sections {
        all_sections.push(section.clone());
        collect_nested_sections(pan_file, section, &mut all_sections)?;
    }
    Ok(all_sections)
}

pub(super) fn collect_nested_sections(
    pan_file: &[u8],
    parent: &PanSection,
    output: &mut Vec<PanSection>,
) -> anyhow::Result<()> {
    if !matches!(parent.name.as_str(), "SHEET" | "H") {
        return Ok(());
    }

    let payload_start = parent
        .offset
        .checked_add(6)
        .and_then(|value| value.checked_add(parent.name_raw.len()))
        .context("Nested section payload start overflow")?;
    let payload_len = usize::try_from(parent.declared_size)
        .context("Nested section size does not fit in usize")?
        .checked_sub(6)
        .and_then(|value| value.checked_sub(parent.name_raw.len()))
        .context("Nested section payload length underflow")?;
    let payload_end = payload_start
        .checked_add(payload_len)
        .context("Nested section payload end overflow")?;
    if payload_start.saturating_add(6) > payload_end {
        return Ok(());
    }

    let mut cursor = payload_start;
    while cursor.saturating_add(6) <= payload_end {
        if section_header_looks_valid_within_range(
            pan_file,
            cursor,
            payload_end,
        )? {
            let section =
                parse_section_at_within_range(pan_file, cursor, payload_end)?;
            let declared_size = usize::try_from(section.declared_size)
                .context("Nested section size does not fit in usize")?;
            let next_cursor = cursor
                .checked_add(declared_size)
                .context("Nested section end overflow")?;

            output.push(section.clone());
            collect_nested_sections(pan_file, &section, output)?;
            cursor = next_cursor;
            continue;
        }

        cursor = cursor
            .checked_add(1)
            .context("Nested section scan cursor overflow")?;
    }

    Ok(())
}

fn parse_section_at(
    pan_file: &[u8],
    offset: usize,
) -> anyhow::Result<PanSection> {
    parse_section_at_within_range(pan_file, offset, pan_file.len())
}

fn parse_section_at_within_range(
    pan_file: &[u8],
    offset: usize,
    end_offset: usize,
) -> anyhow::Result<PanSection> {
    if offset.saturating_add(6) > pan_file.len() {
        bail!("Section header is truncated at offset {offset:#x}")
    }

    let candidate_sizes = section_declared_size_candidates(pan_file, offset)?;
    let mut parse_error = None;
    for declared_size in candidate_sizes {
        let parsed = parse_section_at_with_size(
            pan_file,
            offset,
            end_offset,
            declared_size,
        );
        if let Ok(parsed) = parsed {
            return Ok(parsed);
        }

        if parse_error.is_none() {
            parse_error = parsed.err().map(|error| error.to_string());
        }
    }

    // Reason for fallback: section header parse failure falls back to default size encoding error description
    let reason = parse_error.unwrap_or_else(|| {
        "section header did not match a supported size encoding".to_string()
    });
    bail!("Section at offset {offset:#x} is invalid: {reason}")
}

pub(super) fn section_header_looks_valid(
    pan_file: &[u8],
    offset: usize,
) -> anyhow::Result<bool> {
    section_header_looks_valid_within_range(pan_file, offset, pan_file.len())
}

fn section_header_looks_valid_within_range(
    pan_file: &[u8],
    offset: usize,
    end_offset: usize,
) -> anyhow::Result<bool> {
    if offset.saturating_add(6) > pan_file.len() {
        return Ok(false);
    }

    let candidate_sizes = section_declared_size_candidates(pan_file, offset)?;
    for declared_size in candidate_sizes {
        if section_layout_looks_valid_for_size(
            pan_file,
            offset,
            end_offset,
            declared_size,
        ) {
            return Ok(true);
        }
    }

    Ok(false)
}

fn parse_section_at_with_size(
    pan_file: &[u8],
    offset: usize,
    end_offset: usize,
    declared_size: usize,
) -> anyhow::Result<PanSection> {
    if declared_size < 7 {
        bail!("Section at offset {offset:#x} is too small")
    }

    let section_start =
        offset.checked_add(4).context("Section start overflow")?;
    let section_end = offset
        .checked_add(declared_size)
        .context("Section end overflow")?;
    if section_end > pan_file.len() || section_end > end_offset {
        bail!("Section at offset {offset:#x} extends beyond file end")
    }

    let kind = *pan_file
        .get(section_start)
        .context("Section kind byte is missing")?;
    let name_len = usize::from(
        *pan_file
            .get(section_start.saturating_add(1))
            .context("Section name length byte is missing")?,
    );
    if name_len == 0 {
        bail!("Section name at offset {offset:#x} is empty")
    }
    let name_start = section_start
        .checked_add(2)
        .context("Section name start overflow")?;
    let name_end = name_start
        .checked_add(name_len)
        .context("Section name length overflow")?;
    if name_end > section_end {
        bail!(
            "Section name at offset {offset:#x} extends beyond section boundary"
        )
    }

    if !is_section_kind_valid(kind) {
        bail!("Section kind {kind:#x} at offset {offset:#x} is invalid")
    }

    let name_raw = pan_file
        .get(name_start..name_end)
        .context("Section name range is invalid")?
        .to_vec();
    let name = ctb_formats_encoding::decode(
        ctb_formats_encoding::CharEncoding::mac_roman(),
        &name_raw,
    )
    .with_context(|| {
        format!("Invalid MacRoman section name at offset {offset:#x}")
    })?;

    let payload = pan_file
        .get(name_end..section_end)
        .context("Section payload range is invalid")?
        .to_vec();

    Ok(PanSection {
        offset,
        declared_size: u32::try_from(declared_size)
            .context("Section size does not fit in u32")?,
        kind,
        name_raw,
        name,
        payload,
    })
}

#[expect(clippy::similar_names, reason = "field names matching specification")]
fn section_declared_size_candidates(
    pan_file: &[u8],
    offset: usize,
) -> anyhow::Result<Vec<usize>> {
    let mut candidates = Vec::new();
    let is_be = detect_is_big_endian(pan_file);

    let size_u32_little_endian = read_u32_le(pan_file, offset)?;
    let section_size_little_endian = usize::try_from(size_u32_little_endian)
        .context("Section LE size does not fit in usize")?;

    let size_u32_big_endian = read_u32_be(pan_file, offset)?;
    let section_size_big_endian = usize::try_from(size_u32_big_endian)
        .context("Section BE size does not fit in usize")?;

    if is_be {
        candidates.push(section_size_big_endian);
        if section_size_little_endian != section_size_big_endian {
            candidates.push(section_size_little_endian);
        }
    } else {
        candidates.push(section_size_little_endian);
        if section_size_big_endian != section_size_little_endian {
            candidates.push(section_size_big_endian);
        }
    }

    Ok(candidates)
}

fn section_layout_looks_valid_for_size(
    pan_file: &[u8],
    offset: usize,
    end_offset: usize,
    declared_size: usize,
) -> bool {
    if declared_size < 7 {
        return false;
    }

    let Some(section_start) = offset.checked_add(4) else {
        return false;
    };
    let Some(section_end) = offset.checked_add(declared_size) else {
        return false;
    };
    if section_end > pan_file.len() || section_end > end_offset {
        return false;
    }

    let Some(kind) = pan_file.get(section_start) else {
        return false;
    };
    if !is_section_kind_valid(*kind) {
        return false;
    }

    let Some(name_len_byte) = pan_file.get(section_start.saturating_add(1))
    else {
        return false;
    };
    let name_len = usize::from(*name_len_byte);
    if name_len == 0 {
        return false;
    }

    let Some(name_start) = section_start.checked_add(2) else {
        return false;
    };
    let Some(name_end) = name_start.checked_add(name_len) else {
        return false;
    };
    if name_end > section_end {
        return false;
    }

    let Some(name_bytes) = pan_file.get(name_start..name_end) else {
        return false;
    };
    if name_bytes.is_empty() || name_bytes.contains(&0) {
        return false;
    }
    if ctb_formats_encoding::decode(
        ctb_formats_encoding::CharEncoding::mac_roman(),
        name_bytes,
    )
    .is_err()
    {
        return false;
    }

    true
}

fn is_section_kind_valid(kind: u8) -> bool {
    matches!(kind, 0x01..=0x06 | 0x80..=0x8f)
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
    fn test_parse_prelude_entries_handles_single_byte_pre_value_marker()
    -> anyhow::Result<()> {
        let mut pan_file = Vec::new();
        pan_file.extend_from_slice(&0u32.to_le_bytes());

        pan_file.push(0x00);
        pan_file.push(3);
        pan_file.extend_from_slice(b"ABC");
        pan_file.push(b'e');
        pan_file.extend_from_slice(&12u32.to_le_bytes());

        pan_file.push(0x01);
        pan_file.push(1);
        pan_file.extend_from_slice(b"D");
        pan_file.push(0);
        pan_file.extend_from_slice(&24u32.to_le_bytes());

        pan_file.push(0x02);
        pan_file.push(1);
        pan_file.extend_from_slice(b"H");
        pan_file.push(0);

        let section_start = pan_file.len();
        pan_file.extend_from_slice(&18u32.to_le_bytes());
        pan_file.push(0x83);
        pan_file.push(7);
        pan_file.extend_from_slice(b"VERSION");
        pan_file.extend_from_slice(&[0, 0, 0, 0, 0]);

        let (entries, first_section_offset) =
            parse_prelude_entries(&pan_file, false)?;

        ensure!(entries.len() == 3);
        ensure!(entries.first().is_some_and(|entry| entry.name == "ABC"));
        ensure!(
            entries
                .first()
                .is_some_and(|entry| entry.value_u32_le == Some(12))
        );
        ensure!(entries.get(1).is_some_and(|entry| entry.name == "D"));
        ensure!(
            entries
                .get(1)
                .is_some_and(|entry| entry.value_u32_le == Some(24))
        );
        ensure!(entries.get(2).is_some_and(|entry| entry.name == "H"));
        ensure!(
            entries
                .get(2)
                .is_some_and(|entry| entry.value_u32_le.is_none())
        );
        ensure!(first_section_offset == section_start);
        ensure!(section_header_looks_valid(&pan_file, first_section_offset)?);

        Ok(())
    }

    #[crate::ctb_test]
    #[expect(
        clippy::manual_assert,
        clippy::panic_in_result_fn,
        reason = "Standard repository test boilerplate"
    )]
    fn test_parse_pan_parses_sample_fixture_structure() -> anyhow::Result<()> {
        let pan_file = crate::get_pan_data("fixtures/SAMPLE.pan")
            .context("Could not load fixtures/SAMPLE.pan")?;

        let parsed = parse_pan(&pan_file)?;

        ensure!(parsed.prelude.first_u32_le == 0x10e4);
        ensure!(
            parsed
                .prelude
                .entries
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>()
                == vec!["SAMPLE", "DESIGN", "SHEET", "H"]
        );

        ensure!(!parsed.sections.is_empty());
        let first_section = parsed
            .sections
            .first()
            .context("Expected at least one section")?;
        ensure!(first_section.offset == 0x2c);
        ensure!(first_section.name == "VERSION");
        ensure!(first_section.declared_size == 0x12);

        let section_names: Vec<&str> = parsed
            .sections
            .iter()
            .map(|section| section.name.as_str())
            .collect();
        if std::env::var_os("CTB_PAN_DEBUG_PANIC").is_some() {
            return Err(anyhow::anyhow!(
                "{:#?}",
                serde_json::to_string_pretty(&parsed)?
            )); // Note to Copilot: don't remove this line. It's useful; I'll move it around as I'm runinng the tests.
        }
        ensure!(section_names.contains(&"VERSION"));
        ensure!(section_names.contains(&"DATA"));
        ensure!(section_names.contains(&"FORMS"));

        let schema = parsed.schema.context("Expected schema to be parsed")?;
        ensure!(schema.fields.len() == 9);
        let first_field = schema
            .fields
            .first()
            .context("Expected first schema field")?;
        ensure!(first_field.name == "ExampleTextField");
        ensure!(first_field.field_type == PanFieldType::Text);
        ensure!(first_field.type_label == "Text");
        let second_field = schema
            .fields
            .get(1)
            .context("Expected second schema field")?;
        ensure!(second_field.field_type == PanFieldType::Integer);
        let seventh_field = schema
            .fields
            .get(6)
            .context("Expected seventh schema field")?;
        ensure!(seventh_field.field_type == PanFieldType::Date);
        let eighth_field = schema
            .fields
            .get(7)
            .context("Expected eighth schema field")?;
        ensure!(eighth_field.field_type == PanFieldType::Float);

        let data = parsed.data.context("Expected DATA records to be parsed")?;
        ensure!(data.sections.len() == 1);
        let first_data_section = data
            .sections
            .first()
            .context("Expected first DATA section")?;
        ensure!(first_data_section.name == "DATA");
        ensure!(data.records.len() == 3);

        let first_record =
            data.records.first().context("Expected first DATA record")?;
        ensure!(matches!(
            first_record.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "Text value"
        ));
        ensure!(matches!(
            first_record.fields.get(1).map(|field| &field.value),
            Some(PanDataValue::Integer(value)) if value == "1"
        ));
        ensure!(matches!(
            first_record.fields.get(2).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.1"
        ));
        ensure!(matches!(
            first_record.fields.get(3).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.11"
        ));
        ensure!(
            first_record
                .fields
                .get(3)
                .and_then(|field| field.formatted_value.as_deref())
                .is_none()
        );
        ensure!(matches!(
            first_record.fields.get(4).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.111"
        ));
        ensure!(matches!(
            first_record.fields.get(5).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.1111"
        ));
        ensure!(matches!(
            first_record.fields.get(6).map(|field| &field.value),
            Some(PanDataValue::Date { raw_serial, pan_date_mdy })
                if *raw_serial == crate::date::datevalue(1935, 5, 3)?
                    && pan_date_mdy.as_deref() == Some("5/3/35")
        ));
        ensure!(
            first_record
                .fields
                .get(6)
                .and_then(|field| field.formatted_value.as_deref())
                .is_none()
        );
        ensure!(matches!(
            first_record.fields.get(7).map(|field| &field.value),
            Some(PanDataValue::Float(value)) if value == "1.1111111"
        ));
        ensure!(matches!(
            first_record.fields.get(8).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.11"
        ));

        let third_record =
            data.records.get(2).context("Expected third DATA record")?;
        ensure!(matches!(
            third_record.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value.is_empty()
        ));
        ensure!(matches!(
            third_record.fields.get(1).map(|field| &field.value),
            Some(PanDataValue::Integer(value)) if value.is_empty()
        ));
        ensure!(matches!(
            third_record.fields.get(7).map(|field| &field.value),
            Some(PanDataValue::Float(value)) if value.is_empty()
        ));
        ensure!(matches!(
            third_record.fields.get(6).map(|field| &field.value),
            Some(PanDataValue::Date { pan_date_mdy, .. })
                if pan_date_mdy.as_deref() == Some("3/2/26")
        ));
        ensure!(matches!(
            third_record.fields.get(8).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value.is_empty()
        ));

        ensure!(parsed.trailing_bytes.is_empty());
        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_section_supports_be_declared_size() -> anyhow::Result<()> {
        let section_bytes = vec![
            0x00, 0x00, 0x00, 0x12, // BE size = 18 bytes
            0x83, 0x07, // kind + name length
            b'V', b'E', b'R', b'S', b'I', b'O', b'N', // name
            0x00, 0x03, 0x00, 0x00, 0x01, // payload
        ];

        ensure!(section_header_looks_valid(&section_bytes, 0)?);
        let section = parse_section_at(&section_bytes, 0)?;
        ensure!(section.name == "VERSION");
        ensure!(section.declared_size == 18);
        ensure!(section.payload == vec![0x00, 0x03, 0x00, 0x00, 0x01]);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_pan_supports_be_section_size_after_prelude()
    -> anyhow::Result<()> {
        let mut pan_file = Vec::new();
        pan_file.extend_from_slice(&0x6613_u32.to_le_bytes());

        pan_file.push(0x00);
        pan_file.push(4);
        pan_file.extend_from_slice(b"Menu");
        pan_file.push(0x00);
        pan_file.extend_from_slice(&[0x00, 0x00, 0x00, 0x0c]);

        pan_file.push(0x01);
        pan_file.push(6);
        pan_file.extend_from_slice(b"DESIGN");
        pan_file.push(0x00);
        pan_file.extend_from_slice(&[0x00, 0x00, 0x00, 0x20]);

        pan_file.push(0x02);
        pan_file.push(1);
        pan_file.extend_from_slice(b"H");
        pan_file.push(0x00);

        pan_file.extend_from_slice(&[
            0x00, 0x00, 0x00, 0x12, // BE size = 18
            0x83, 0x07, // kind + name length
            b'V', b'E', b'R', b'S', b'I', b'O', b'N', 0x00, 0x03, 0x00, 0x00,
            0x01,
        ]);

        let parsed = parse_pan(&pan_file)?;
        ensure!(!parsed.sections.is_empty());
        ensure!(parsed.sections.first().is_some_and(|s| s.name == "VERSION"));

        Ok(())
    }


    #[crate::ctb_test]
    fn test_parse_prelude_terminator_aligns_to_even_word_boundary()
    -> anyhow::Result<()> {
        let mut pan_file = Vec::new();
        pan_file.extend_from_slice(&0x6613_u32.to_le_bytes()); // magic 4 bytes (0x00..0x04)

        // Entry 1 at 0x04: kind=1, name="MENU", value=0x1234 (10 bytes: 0x04..0x0e)
        pan_file.push(0x01);
        pan_file.push(4);
        pan_file.extend_from_slice(b"MENU");
        pan_file.extend_from_slice(&[0x34, 0x12, 0x00, 0x00]);

        // Entry 2 at 0x0e: kind=2, name="H" (name_end = 0x11, odd -> value_cursor = 0x12)
        pan_file.push(0x02);
        pan_file.push(1);
        pan_file.extend_from_slice(b"H");
        pan_file.push(0x00); // pad byte at 0x11 aligning to 0x12

        // Section at 0x12
        pan_file.extend_from_slice(&[
            0x00, 0x00, 0x00, 0x12, // BE size = 18
            0x83, 0x07, // kind + name length
            b'V', b'E', b'R', b'S', b'I', b'O', b'N', // name
            0x00, 0x03, 0x00, 0x00, 0x01, // payload
        ]);

        let (entries, first_section) = parse_prelude_entries(&pan_file, true)?;
        ensure!(entries.len() == 2);
        ensure!(first_section == 0x12);

        Ok(())
    }
}
