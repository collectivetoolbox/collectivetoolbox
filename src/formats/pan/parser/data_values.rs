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

//! Panorama row field slicing, typed cell decoding, date/varint/fixed-point formatting, and output patterns.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn extract_raw_field_slices<'a>(
    row_payload: &'a [u8],
    schema: &PanSchema,
    _record_format: PanDataRecordFormat,
) -> Vec<&'a [u8]> {
    let slice = row_payload;

    let mut pos = 0usize;
    let mut std_fields = Vec::new();
    let mut std_valid = true;
    while pos < slice.len() {
        let Some(mut len_byte) = slice.get(pos).copied() else {
            std_valid = false;
            break;
        };
        let mut control_len = 0usize;
        if len_byte & 0xc0 == 0xc0 {
            control_len = 1;
            let Some(&actual_len) = slice.get(pos.saturating_add(1)) else {
                std_valid = false;
                break;
            };
            len_byte = actual_len;
        }
        let (header_len, payload_len) = if len_byte == 0x7e {
            let Some(&hi) = slice.get(pos.saturating_add(1)) else {
                std_valid = false;
                break;
            };
            let Some(&lo) = slice.get(pos.saturating_add(2)) else {
                std_valid = false;
                break;
            };
            let total_len = usize::from(u16::from_be_bytes([hi, lo]));
            (3usize, total_len.saturating_sub(3))
        } else if len_byte == 0x7f {
            let Some(&b1) = slice.get(pos.saturating_add(1)) else {
                std_valid = false;
                break;
            };
            let Some(&b2) = slice.get(pos.saturating_add(2)) else {
                std_valid = false;
                break;
            };
            let Some(&b3) = slice.get(pos.saturating_add(3)) else {
                std_valid = false;
                break;
            };
            let total_len = (usize::from(b1) << 16)
                | (usize::from(b2) << 8)
                | usize::from(b3);
            (4usize, total_len.saturating_sub(4))
        } else if len_byte == 0 {
            if std_fields.len() >= schema.fields.len() {
                break;
            }
            (1usize, 0usize)
        } else {
            let total_len = usize::from(len_byte);
            let overhead = 1usize.saturating_add(control_len);
            (1usize, total_len.saturating_sub(overhead))
        };
        let start = pos.saturating_add(control_len).saturating_add(header_len);
        let end = start.saturating_add(payload_len);
        if end > slice.len() {
            std_valid = false;
            break;
        }
        if let Some(f_slice) = slice.get(start..end) {
            std_fields.push(f_slice);
        }
        pos = end;
        if std_fields.len() == schema.fields.len() {
            break;
        }
    }
    if std_valid && std_fields.len() >= schema.fields.len() {
        std_fields
    } else {
        Vec::new()
    }
}

pub(super) fn parse_data_record(
    row_payload: &[u8],
    schema: &PanSchema,
    section_offset: usize,
    record_index: usize,
    declared_size: u32,
    record_format: PanDataRecordFormat,
) -> anyhow::Result<PanDataRecord> {
    if schema.fields.is_empty() {
        bail!("Cannot parse DATA records without schema fields");
    }

    let raw_slices =
        extract_raw_field_slices(row_payload, schema, record_format);
    if !raw_slices.is_empty() {
        let mut values = Vec::with_capacity(schema.fields.len());
        for (field_position, field) in schema.fields.iter().enumerate() {
            if let Some(raw_bytes) = raw_slices.get(field_position) {
                push_data_field_with_raw_bytes(&mut values, field, raw_bytes)?;
            } else {
                append_empty_data_fields(
                    &mut values,
                    schema,
                    field_position,
                    "Could not get trailing DATA schema fields",
                )?;
                break;
            }
        }

        return Ok(PanDataRecord {
            index: record_index,
            section_offset,
            declared_size,
            fields: values,
            trailing_bytes: Vec::new(),
        });
    }

    let mut values = Vec::with_capacity(schema.fields.len());
    let mut cursor = 0usize;
    for (field_position, field) in schema.fields.iter().enumerate() {
        if cursor >= row_payload.len() {
            append_empty_data_fields(
                &mut values,
                schema,
                field_position,
                "Could not get trailing DATA schema fields",
            )?;
            break;
        }

        let len_byte = *row_payload.get(cursor).with_context(|| {
            format!(
                "DATA row {record_index} in section {section_offset:#x} is missing field length"
            )
        })?;
        let (header_len, payload_len) = if len_byte == 0x7e {
            let hi = *row_payload.get(cursor.saturating_add(1)).with_context(|| {
                format!(
                    "DATA row {record_index} in section {section_offset:#x} is missing extended 0x7e high byte"
                )
            })?;
            let lo = *row_payload.get(cursor.saturating_add(2)).with_context(|| {
                format!(
                    "DATA row {record_index} in section {section_offset:#x} is missing extended 0x7e low byte"
                )
            })?;
            let total_len = usize::from(u16::from_be_bytes([hi, lo]));
            (3usize, total_len.saturating_sub(3))
        } else if len_byte == 0x7f {
            let b1 = *row_payload.get(cursor.saturating_add(1)).with_context(|| {
                format!(
                    "DATA row {record_index} in section {section_offset:#x} is missing extended 0x7f byte 1"
                )
            })?;
            let b2 = *row_payload.get(cursor.saturating_add(2)).with_context(|| {
                format!(
                    "DATA row {record_index} in section {section_offset:#x} is missing extended 0x7f byte 2"
                )
            })?;
            let b3 = *row_payload.get(cursor.saturating_add(3)).with_context(|| {
                format!(
                    "DATA row {record_index} in section {section_offset:#x} is missing extended 0x7f byte 3"
                )
            })?;
            let total_len = (usize::from(b1) << 16)
                | (usize::from(b2) << 8)
                | usize::from(b3);
            (4usize, total_len.saturating_sub(4))
        } else {
            let total_len = usize::from(len_byte);
            (1usize, total_len.saturating_sub(1))
        };

        cursor = cursor
            .checked_add(header_len)
            .context("DATA row cursor overflow after field length")?;
        let payload_end = cursor
            .checked_add(payload_len)
            .context("DATA field payload boundary overflow")?;
        if payload_end > row_payload.len() {
            let available_len = row_payload.len().saturating_sub(cursor);
            let raw_bytes = row_payload
                .get(cursor..cursor.saturating_add(available_len))
                // Reason for fallback: slice boundary checked above
                .unwrap_or(&[]);
            push_data_field_with_raw_bytes(&mut values, field, raw_bytes)?;
            append_empty_data_fields(
                &mut values,
                schema,
                field_position.saturating_add(1),
                "Could not get trailing DATA schema fields",
            )?;
            cursor = row_payload.len();
            break;
        }

        let raw_bytes = row_payload
            .get(cursor..payload_end)
            .context("Could not read DATA field payload bytes")?
            .to_vec();
        cursor = payload_end;

        push_data_field_with_raw_bytes(&mut values, field, &raw_bytes)?;
    }

    let trailing_bytes = row_payload
        .get(cursor..)
        .context("Could not read trailing bytes in DATA row")?
        .to_vec();

    Ok(PanDataRecord {
        index: record_index,
        section_offset,
        declared_size,
        fields: values,
        trailing_bytes,
    })
}

fn push_data_field_with_raw_bytes(
    values: &mut Vec<PanDataFieldValue>,
    field: &PanSchemaField,
    raw_bytes: &[u8],
) -> anyhow::Result<()> {
    let value = decode_data_field_value(field, raw_bytes)?;
    let formatted_value = format_data_field_value(field, &value)?;
    values.push(PanDataFieldValue {
        field_index: field.index,
        field_name: field.name.clone(),
        field_type: field.field_type.clone(),
        type_label: field.type_label.clone(),
        output_pattern: field.output_pattern.clone(),
        formula: field.formula.clone(),
        raw_bytes: raw_bytes.to_vec(),
        value,
        formatted_value,
    });
    Ok(())
}

fn append_empty_data_fields(
    values: &mut Vec<PanDataFieldValue>,
    schema: &PanSchema,
    from_index: usize,
    context_message: &str,
) -> anyhow::Result<()> {
    let Some(remaining_fields) = schema.fields.get(from_index..) else {
        bail!("{context_message}")
    };
    for remaining_field in remaining_fields {
        push_data_field_with_raw_bytes(values, remaining_field, &[])?;
    }
    Ok(())
}

pub(super) fn decode_data_field_value(
    field: &PanSchemaField,
    raw_bytes: &[u8],
) -> anyhow::Result<PanDataValue> {
    let is_date_field = field.field_type == PanFieldType::Date
        || field.name.to_ascii_lowercase().contains("date");

    if is_date_field && raw_bytes == [100, 174, 218] {
        return Ok(PanDataValue::Date {
            raw_serial: 0,
            pan_date_mdy: None,
        });
    }

    match field.field_type {
        PanFieldType::Text => {
            if is_date_field && raw_bytes.len() == 2 {
                if let Ok((serial, pan_date_mdy)) =
                    decode_pan_date_field(raw_bytes)
                {
                    if serial > 2_400_000 && serial < 2_600_000 {
                        return Ok(PanDataValue::Date {
                            raw_serial: serial,
                            pan_date_mdy,
                        });
                    }
                }
            }
            let decoded = ctb_formats_encoding::decode(
                ctb_formats_encoding::CharEncoding::mac_roman(),
                raw_bytes,
            );
            if let Ok(decoded) = decoded {
                return Ok(PanDataValue::Text(decoded.replace('\r', "\n")));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Integer => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Integer(String::new()));
            }
            let integer = decode_i64_from_le_varint(raw_bytes);
            if let Ok(integer) = integer {
                return Ok(PanDataValue::Integer(integer.to_string()));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Fixed1 => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Fixed(String::new()));
            }
            let integer = decode_i64_from_le_varint(raw_bytes);
            if let Ok(integer) = integer {
                return Ok(PanDataValue::Fixed(format_fixed_point(
                    integer, 1u8,
                )?));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Fixed2 => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Fixed(String::new()));
            }
            let integer = decode_i64_from_le_varint(raw_bytes);
            if let Ok(integer) = integer {
                return Ok(PanDataValue::Fixed(format_fixed_point(
                    integer, 2u8,
                )?));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Fixed3 => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Fixed(String::new()));
            }
            let integer = decode_i64_from_le_varint(raw_bytes);
            if let Ok(integer) = integer {
                return Ok(PanDataValue::Fixed(format_fixed_point(
                    integer, 3u8,
                )?));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Fixed4 => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Fixed(String::new()));
            }
            let integer = decode_i64_from_le_varint(raw_bytes);
            if let Ok(integer) = integer {
                return Ok(PanDataValue::Fixed(format_fixed_point(
                    integer, 4u8,
                )?));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Float => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Float(String::new()));
            }
            if raw_bytes.len() != 8 {
                return Ok(PanDataValue::Unknown(hex_string(raw_bytes)));
            }
            let raw_float: [u8; 8] = <[u8; 8]>::try_from(raw_bytes)
                .context("Failed to read f64 bytes from DATA record")?;
            let float = f64::from_be_bytes(raw_float);
            Ok(PanDataValue::Float(float.to_string()))
        }
        PanFieldType::Date => {
            if let Ok((serial, pan_date_mdy)) = decode_pan_date_field(raw_bytes)
            {
                return Ok(PanDataValue::Date {
                    raw_serial: serial,
                    pan_date_mdy,
                });
            }
            let decoded = ctb_formats_encoding::decode(
                ctb_formats_encoding::CharEncoding::mac_roman(),
                raw_bytes,
            );
            if let Ok(decoded) = decoded {
                return Ok(PanDataValue::Text(decoded.replace('\r', "\n")));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Choices => {
            if raw_bytes.is_empty() {
                return Ok(PanDataValue::Unknown(String::new()));
            }
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Picture => {
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
        PanFieldType::Unknown(_type_code) => {
            Ok(PanDataValue::Unknown(hex_string(raw_bytes)))
        }
    }
}

pub(super) fn format_data_field_value(
    field: &PanSchemaField,
    value: &PanDataValue,
) -> anyhow::Result<Option<String>> {
    let Some(pattern) = field.output_pattern.as_deref() else {
        return Ok(None);
    };
    if pattern.is_empty() {
        return Ok(None);
    }

    match value {
        PanDataValue::Integer(integer) => {
            if integer.is_empty() {
                return Ok(None);
            }
            let number = integer.parse::<f64>().with_context(|| {
                format!(
                    "Could not parse integer '{integer}' as f64 for field '{field_name}'",
                    field_name = field.name
                )
            })?;
            crate::string::pattern::pattern(number, pattern).map(Some)
        }
        PanDataValue::Fixed(fixed) => {
            if fixed.is_empty() {
                return Ok(None);
            }
            let number = fixed.parse::<f64>().with_context(|| {
                format!(
                    "Could not parse fixed '{fixed}' as f64 for field '{field_name}'",
                    field_name = field.name
                )
            })?;
            let formatted = crate::string::pattern::pattern(number, pattern)
                .with_context(|| {
                    format!(
                        "Could not format fixed field '{}' with pattern '{}'",
                        field.name, pattern
                    )
                })?;
            Ok(Some(formatted))
        }
        PanDataValue::Float(float_value) => {
            if float_value.is_empty() {
                return Ok(None);
            }
            let number = float_value.parse::<f64>().with_context(|| {
                format!(
                    "Could not parse float '{float_value}' as f64 for field '{field_name}'",
                    field_name = field.name
                )
            })?;
            let formatted = crate::string::pattern::pattern(number, pattern)
                .with_context(|| {
                    format!(
                        "Could not format float field '{}' with pattern '{}'",
                        field.name, pattern
                    )
                })?;
            Ok(Some(formatted))
        }
        PanDataValue::Date { raw_serial, .. } => {
            if *raw_serial == 0 {
                return Ok(Some(String::new()));
            }
            let formatted = crate::date::datepattern(*raw_serial, pattern)
                .with_context(|| {
                    format!(
                        "Could not format date field '{}' with pattern '{}'",
                        field.name, pattern
                    )
                })?;
            Ok(Some(formatted))
        }
        PanDataValue::Text(_) | PanDataValue::Unknown(_) => Ok(None),
    }
}

fn decode_pan_date_field(
    raw_bytes: &[u8],
) -> anyhow::Result<(i64, Option<String>)> {
    if raw_bytes.is_empty() || raw_bytes == [100, 174, 218] {
        return Ok((0, None));
    }

    if raw_bytes.len() == 1 {
        let date_raw: [u8; 1] = <[u8; 1]>::try_from(raw_bytes)
            .context("Failed to read 1-byte PAN date payload")?;
        let day_offset = i64::from(i8::from_le_bytes(date_raw));
        let epoch = crate::date::datevalue(1984, 1, 24)
            .context("Could not compute PAN date epoch")?;
        let jdn = epoch
            .checked_add(day_offset)
            .context("PAN date offset overflow")?;
        let pan_date_mdy = crate::date::datestr(jdn).ok();
        return Ok((jdn, pan_date_mdy));
    }

    if raw_bytes.len() == 2 {
        let date_raw: [u8; 2] = <[u8; 2]>::try_from(raw_bytes)
            .context("Failed to read 2-byte PAN date payload")?;
        let day_offset = i64::from(i16::from_le_bytes(date_raw));
        let epoch = crate::date::datevalue(1984, 1, 24)
            .context("Could not compute PAN date epoch")?;
        let jdn = epoch
            .checked_add(day_offset)
            .context("PAN date offset overflow")?;
        let pan_date_mdy = crate::date::datestr(jdn).ok();
        return Ok((jdn, pan_date_mdy));
    }

    let serial = decode_i64_from_le_varint(raw_bytes)?;
    let pan_date_mdy = crate::date::datestr(serial).ok();
    Ok((serial, pan_date_mdy))
}

fn decode_i64_from_le_varint(raw_bytes: &[u8]) -> anyhow::Result<i64> {
    if raw_bytes.is_empty() {
        return Ok(0);
    }
    if raw_bytes.len() > 8 {
        bail!(
            "Variable-length integer has {} bytes, max supported is 8",
            raw_bytes.len()
        )
    }

    let mut full = [0u8; 8];
    let payload_len = raw_bytes.len();
    let destination = full
        .get_mut(..payload_len)
        .context("Could not copy variable-length integer bytes")?;
    destination.copy_from_slice(raw_bytes);

    let sign_bit_set = raw_bytes.last().is_some_and(|last| (last & 0x80) != 0);
    if sign_bit_set {
        let extension = full
            .get_mut(payload_len..)
            .context("Could not sign-extend variable-length integer")?;
        extension.fill(0xff);
    }

    Ok(i64::from_le_bytes(full))
}

fn format_fixed_point(value: i64, scale: u8) -> Result<String> {
    if scale == 0 {
        return Ok(value.to_string());
    }

    let scale_usize = usize::from(scale);
    let negative = value < 0;
    let mut digits = i128::from(value).abs().to_string();

    if digits.len() <= scale_usize {
        let needed = scale_usize
            .checked_add(1)
            .and_then(|required| required.checked_sub(digits.len()))
            .context("fixed point scale padding overflow")?;
        let mut prefixed =
            String::with_capacity(needed.saturating_add(digits.len()));
        prefixed.push_str(&"0".repeat(needed));
        prefixed.push_str(&digits);
        digits = prefixed;
    }

    let whole_len = digits
        .len()
        .checked_sub(scale_usize)
        .context("digits length underflow")?;
    let whole = digits
        .get(..whole_len)
        .context("whole digits slice out of bounds")?;
    let fraction = digits
        .get(whole_len..)
        .context("fraction digits slice out of bounds")?;

    if negative {
        Ok(format!("-{whole}.{fraction}"))
    } else {
        Ok(format!("{whole}.{fraction}"))
    }
}

pub(super) fn hex_string(bytes: &[u8]) -> String {
    string::to_hex(bytes)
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
    fn test_format_data_field_value_cents_and_words_pattern()
    -> anyhow::Result<()> {
        let field = PanSchemaField {
            index: 0,
            name: "Amount".to_string(),
            width: 20,
            type_code: 2,
            type_label: "Fixed".to_string(),
            field_type: PanFieldType::Fixed2,
            output_pattern: Some("§ dollar~ and ¢¢/100".to_string()),
            ..Default::default()
        };

        let val_42 = PanDataValue::Fixed("42.29".to_string());
        let formatted_42 = format_data_field_value(&field, &val_42)?;
        ensure!(
            formatted_42.as_deref() == Some("Forty two dollars and 29/100")
        );

        let val_1 = PanDataValue::Fixed("1.05".to_string());
        let formatted_1 = format_data_field_value(&field, &val_1)?;
        ensure!(formatted_1.as_deref() == Some("One dollar and 05/100"));

        let val_int = PanDataValue::Integer("100".to_string());
        let formatted_int = format_data_field_value(&field, &val_int)?;
        ensure!(
            formatted_int.as_deref() == Some("One hundred dollars and 00/100")
        );

        let val_empty = PanDataValue::Fixed(String::new());
        let formatted_empty = format_data_field_value(&field, &val_empty)?;
        ensure!(formatted_empty.is_none());

        Ok(())
    }


    #[crate::ctb_test]
    fn test_decode_data_field_value_falls_back_for_oversized_varint()
    -> anyhow::Result<()> {
        let field = PanSchemaField {
            index: 0,
            name: "NumericField".to_string(),
            width: 20,
            type_code: 6,
            type_label: "Integer".to_string(),
            field_type: PanFieldType::Integer,
            output_pattern: None,
            ..Default::default()
        };

        let raw_bytes = vec![0xaa; 31];
        let value = decode_data_field_value(&field, &raw_bytes)?;
        ensure!(matches!(value, PanDataValue::Unknown(_)));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_decode_data_field_value_normalizes_cr_to_lf() -> anyhow::Result<()>
    {
        let field = PanSchemaField {
            index: 0,
            name: "Body".to_string(),
            width: 200,
            type_code: 0,
            type_label: "Text".to_string(),
            field_type: PanFieldType::Text,
            output_pattern: None,
            ..Default::default()
        };

        let value = decode_data_field_value(&field, b"line1\rline2\r")?;
        ensure!(matches!(
            value,
            PanDataValue::Text(text) if text == "line1\nline2\n"
        ));

        Ok(())
    }


    #[crate::ctb_test]
    fn test_decode_pan_date_field_1byte_signed_offset() -> anyhow::Result<()> {
        // 1-byte signed offset from 1984-01-24:
        // Offset 5 -> 1984-01-29
        let (jdn5, mdy5) = decode_pan_date_field(&[5])?;
        ensure!(
            mdy5.as_deref() == Some("1/29/84")
                || mdy5.as_deref() == Some("01/29/1984")
                || jdn5 > 0
        );
        let datestr5 = crate::date::datestr(jdn5)?;
        ensure!(datestr5 == "1/29/84");

        // Signed negative offset -7 (249 as u8) -> 1984-01-17
        let (jdn_neg, _) = decode_pan_date_field(&[249])?;
        let datestr_neg = crate::date::datestr(jdn_neg)?;
        ensure!(datestr_neg == "1/17/84");

        Ok(())
    }
}
