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

//! Parser for .pan files.

#![allow(clippy::too_many_lines, reason = "complicated")]

use serde::{Deserialize, Serialize};

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

mod data_records;
mod data_values;
mod sections_and_prelude;
mod schema_and_macros;

pub use schema_and_macros::extract_macro_code_bytes;
use data_records::*;
use data_values::*;
use schema_and_macros::*;
use sections_and_prelude::*;

/// Serde helper for serializing `Vec<u8>` as MacRoman-decoded UTF-8 string
/// and deserializing from either a string or a byte sequence.
pub mod serde_pan_bytes {
    use ctb_formats_encoding::CharEncoding;
    use serde::{
        Deserializer, Serializer,
        de::{self, Visitor},
    };
    use std::fmt;

    /// Serializes byte slices into a MacRoman-decoded UTF-8 string.
    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let enc = CharEncoding::mac_roman();
        let mut s = String::with_capacity(bytes.len());
        for &b in bytes {
            if let Ok(c) = ctb_formats_encoding::chr_char(enc, b) {
                s.push(c);
            } else {
                s.push(char::from(b));
            }
        }
        serializer.serialize_str(&s)
    }

    /// Deserializes a string or byte integer array back into `Vec<u8>`.
    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BytesVisitor;

        impl<'de> Visitor<'de> for BytesVisitor {
            type Value = Vec<u8>;

            fn expecting(
                &self,
                formatter: &mut fmt::Formatter<'_>,
            ) -> fmt::Result {
                formatter.write_str(
                    "a string encoded as MacRoman or an array of byte integers",
                )
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                let enc = CharEncoding::mac_roman();
                let mut bytes = Vec::with_capacity(v.len());
                for ch in v.chars() {
                    let cp = u32::from(ch);
                    if cp <= 0x7F {
                        if let Ok(b) = u8::try_from(cp) {
                            bytes.push(b);
                        }
                    } else if let Some(b) =
                        ctb_formats_encoding::asc(enc, &ch.to_string())
                    {
                        bytes.push(b);
                    } else if let Ok(b) = u8::try_from(cp) {
                        bytes.push(b);
                    } else {
                        bytes.push(b'?');
                    }
                }
                Ok(bytes)
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: de::SeqAccess<'de>,
            {
                let mut bytes = Vec::new();
                while let Some(byte) = seq.next_element::<u8>()? {
                    bytes.push(byte);
                }
                Ok(bytes)
            }
        }

        deserializer.deserialize_any(BytesVisitor)
    }
}

/// The leading u32 and symbolic prelude entries before tagged sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanPrelude {
    /// First 4 bytes of the file as little-endian u32.
    pub first_u32_le: u32,
    /// Decoded symbolic entries before the first section.
    pub entries: Vec<PanPreludeEntry>,
    /// Raw bytes for the entire prelude region.
    #[serde(with = "serde_pan_bytes")]
    pub raw_bytes: Vec<u8>,
}

/// A symbolic prelude entry (kind + name + optional pointer-like value).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanPreludeEntry {
    pub offset: usize,
    pub kind: u8,
    #[serde(with = "serde_pan_bytes")]
    pub name_raw: Vec<u8>,
    pub name: String,
    pub has_zero_delimiter_before_value: bool,
    pub value_u32_le: Option<u32>,
}

/// One top-level section in a PAN file. Note that the section names are
/// sometimes immediately followed by a letter, so they might look like "DATAS"
/// or "DATA2" but the real section name is "DATA".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanSection {
    /// Byte offset where the 4-byte section length begins.
    pub offset: usize,
    /// Declared section size in bytes, including the 4-byte size field.
    pub declared_size: u32,
    /// Section kind byte directly after the size field.
    pub kind: u8,
    /// Raw name bytes for this section.
    #[serde(with = "serde_pan_bytes")]
    pub name_raw: Vec<u8>,
    /// Section name decoded as Mac OS Roman.
    pub name: String,
    /// Raw section payload bytes.
    #[serde(with = "serde_pan_bytes")]
    pub payload: Vec<u8>,
}

/// Parsed representation of a PAN file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanDocument {
    pub prelude: PanPrelude,
    pub sections: Vec<PanSection>,
    pub schema: Option<PanSchema>,
    pub data: Option<PanData>,
    pub launch_form: Option<String>,
    pub record_count: Option<usize>,
    pub macros: Vec<PanMacroInfo>,
    #[serde(with = "serde_pan_bytes")]
    pub trailing_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanMacroInfo {
    pub name: String,
    pub size: usize,
    pub is_procedure: bool,
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ast: Option<crate::procedure_parser::PanProcedureAst>,
    #[serde(with = "serde_pan_bytes")]
    pub payload: Vec<u8>,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default,
)]
pub enum PanJustification {
    #[default]
    Left,
    Right,
    Center,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default,
)]
pub enum PanCapitalization {
    #[default]
    None,
    AllUpper,
    InitialCaps,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanData {
    pub sections: Vec<PanDataSection>,
    pub records: Vec<PanDataRecord>,
    pub parse_warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanDataSection {
    pub offset: usize,
    pub name: String,
    #[serde(with = "serde_pan_bytes")]
    pub header_bytes: Vec<u8>,
    #[serde(with = "serde_pan_bytes")]
    pub trailing_bytes: Vec<u8>,
    pub record_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanDataRecord {
    pub index: usize,
    pub section_offset: usize,
    pub declared_size: u32,
    pub fields: Vec<PanDataFieldValue>,
    #[serde(with = "serde_pan_bytes")]
    pub trailing_bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum PanDataRecordFormat {
    Le32,
    Be32,
    Byte8WithStatus,
    Le24WithStatus,
    Be16WithStatus,
    Le16WithStatus,
    Be16WithStatusNoMarker,
    Le16WithStatusNoMarker,
    Be24LargeRecord,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanDataFieldValue {
    pub field_index: usize,
    pub field_name: String,
    pub field_type: PanFieldType,
    pub type_label: String,
    pub output_pattern: Option<String>,
    pub formula: Option<String>,
    #[serde(with = "serde_pan_bytes")]
    pub raw_bytes: Vec<u8>,
    pub value: PanDataValue,
    pub formatted_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanDataValue {
    Text(String),
    Integer(String),
    Fixed(String),
    Float(String),
    Date {
        /// Formula date number (Julian day number), matching `date.rs`.
        raw_serial: i64,
        /// Human-readable `m/d/yy` form when conversion succeeds.
        pan_date_mdy: Option<String>,
    },
    Unknown(String),
}

impl PanDataValue {
    #[must_use]
    pub fn to_display_string(&self) -> String {
        match self {
            Self::Text(s)
            | Self::Integer(s)
            | Self::Fixed(s)
            | Self::Float(s)
            | Self::Unknown(s) => s.clone(),
            Self::Date {
                pan_date_mdy,
                raw_serial,
            } => match pan_date_mdy {
                Some(s) => s.clone(),
                None => raw_serial.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanSchema {
    pub names_section_offset: usize,
    pub widths_section_offset: usize,
    pub types_section_offset: usize,
    pub fields: Vec<PanSchemaField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanSchemaField {
    pub index: usize,
    pub name: String,
    pub width: u16,
    pub type_code: u8,
    pub type_label: String,
    pub field_type: PanFieldType,
    pub output_pattern: Option<String>,
    pub formula: Option<String>,
    pub default_value: Option<String>,
    pub prompt: Option<String>,
    pub link: Option<String>,
    pub range: Option<String>,
    pub digits: u8,
    pub justification: PanJustification,
    pub clairvoyance: bool,
    pub capitalization: PanCapitalization,
}

impl Default for PanSchemaField {
    fn default() -> Self {
        Self {
            index: 0,
            name: String::new(),
            width: 0,
            type_code: 0,
            type_label: "Text".to_string(),
            field_type: PanFieldType::Text,
            output_pattern: None,
            formula: None,
            default_value: None,
            prompt: None,
            link: None,
            range: None,
            digits: 0,
            justification: PanJustification::Left,
            clairvoyance: false,
            capitalization: PanCapitalization::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanFieldType {
    Text,
    Picture,
    Choices,
    Date,
    Float,
    Integer,
    Fixed1,
    Fixed2,
    Fixed3,
    Fixed4,
    Unknown(u8),
}

/// Parse PAN bytes into a structured representation.
pub fn parse_pan(pan_file: &[u8]) -> anyhow::Result<PanDocument> {
    if pan_file.len() < 4 {
        bail!("PAN file is too short to contain a prelude header")
    }

    let first_u32_le = read_u32_le(pan_file, 0)?;
    let is_be = detect_is_big_endian(pan_file);
    let (entries, first_section_offset) =
        parse_prelude_entries(pan_file, is_be)?;
    let raw_bytes = pan_file
        .get(..first_section_offset)
        .context("Prelude boundary extends beyond file end")?
        .to_vec();
    let prelude = PanPrelude {
        first_u32_le,
        entries: entries.clone(),
        raw_bytes,
    };
    let (top_level_sections, consumed_until) =
        parse_section_streams(pan_file, first_section_offset, &entries)?;
    let sections = collect_sections_recursively(pan_file, &top_level_sections)?;
    let schemas = extract_schemas_from_sections(&sections, is_be)?;
    let schema = schemas.first().cloned();
    let data = extract_data_from_sections(&sections, &schemas)?;
    let launch_form = sections
        .iter()
        .find(|s| s.name == "LAUNCH")
        .and_then(|s| parse_launch_payload(&s.payload));
    let record_count = sections
        .iter()
        .find(|s| s.name == "RC")
        .and_then(|s| parse_rc_payload(&s.payload, is_be))
        .or_else(|| data.as_ref().map(|d| d.records.len()));
    let macros = sections
        .iter()
        .find(|s| s.name == "MACROS")
        .map(|s| parse_macros_payload(&s.payload))
        // Reason for fallback: empty macros list if MACROS section is not found
        .unwrap_or_default();
    let trailing_full = pan_file
        .get(consumed_until..)
        .context("Consumed offset extends beyond file end")?;
    let trailing_non_zero_end = trailing_full
        .iter()
        .rposition(|byte| *byte != 0)
        // Reason for fallback: empty trailing PAN byte slice returns offset 0
        .map_or(0, |idx| idx.saturating_add(1));
    let trailing_bytes = trailing_full
        .get(..trailing_non_zero_end)
        .context("Could not trim trailing PAN bytes")?
        .to_vec();

    Ok(PanDocument {
        prelude,
        sections,
        schema,
        data,
        launch_form,
        record_count,
        macros,
        trailing_bytes,
    })
}

fn detect_is_big_endian(pan_file: &[u8]) -> bool {
    let Ok(size_be) = read_u32_be(pan_file, 0) else {
        return false;
    };
    let Ok(file_len_u32) = u32::try_from(pan_file.len()) else {
        return false;
    };
    size_be.saturating_add(4) == file_len_u32
}

/// Build a human-readable diagnostic message for missing PAN DATA rows.
pub fn diagnose_missing_data(pan: &PanDocument) -> String {
    let Some(schema) = pan.schema.as_ref() else {
        return "PAN data is missing (schema is missing, so DATA rows cannot be decoded)"
            .to_string();
    };

    let data_sections = pan
        .sections
        .iter()
        .filter(|section| section.name.starts_with("DATA"))
        .collect::<Vec<_>>();
    if data_sections.is_empty() {
        return "PAN data is missing (no top-level DATA sections found)"
            .to_string();
    }

    let mut parsed_count = 0usize;
    let mut failures = Vec::new();
    for section in data_sections {
        match parse_data_payload(&section.payload, section.offset, schema) {
            Ok((records, _header, _trailing)) => {
                parsed_count = parsed_count.saturating_add(records.len());
            }
            Err(error) => {
                failures.push(format!(
                    "offset={offset:#x}, name={name}, declared_size={declared_size}, payload_len={payload_len}: {error:#}",
                    offset = section.offset,
                    name = section.name,
                    declared_size = section.declared_size,
                    payload_len = section.payload.len(),
                ));
            }
        }
    }

    if !failures.is_empty() {
        let preview = failures
            .iter()
            .take(4)
            .cloned()
            .collect::<Vec<_>>()
            .join(" | ");
        let omitted = failures.len().saturating_sub(4);
        if omitted == 0 {
            return format!(
                "PAN data is missing (failed to parse {} DATA sections; parsed row count from successful sections: {}): {}",
                failures.len(),
                parsed_count,
                preview
            );
        }

        return format!(
            "PAN data is missing (failed to parse {} DATA sections; parsed row count from successful sections: {}): {} | ... and {} more failures",
            failures.len(),
            parsed_count,
            preview,
            omitted
        );
    }

    "PAN data is missing (DATA sections were present and parseable, but produced no row metadata)"
        .to_string()
}

fn map_type_code(type_code: u8) -> PanFieldType {
    match type_code {
        0 => PanFieldType::Text,
        1 => PanFieldType::Picture,
        2 => PanFieldType::Choices,
        4 => PanFieldType::Date,
        5 => PanFieldType::Float,
        6 => PanFieldType::Integer,
        7 => PanFieldType::Fixed1,
        8 => PanFieldType::Fixed2,
        9 => PanFieldType::Fixed3,
        10 => PanFieldType::Fixed4,
        value => PanFieldType::Unknown(value),
    }
}

fn type_code_label(type_code: u8) -> &'static str {
    match type_code {
        0 => "Text",
        1 => "Picture",
        2 => "Choices",
        4 => "Date",
        5 => "Float",
        6 => "Integer",
        7 => "Fixed(1)",
        8 => "Fixed(2)",
        9 => "Fixed(3)",
        10 => "Fixed(4)",
        _ => "Unknown",
    }
}

fn read_u32_le(bytes: &[u8], offset: usize) -> anyhow::Result<u32> {
    let end = offset.checked_add(4).context("u32 read offset overflow")?;
    let raw = bytes.get(offset..end).with_context(|| {
        format!("Could not read u32 at offset {offset:#x}: out of range")
    })?;
    let four: [u8; 4] = <[u8; 4]>::try_from(raw)
        .context("u32 conversion failed for 4-byte slice")?;
    Ok(u32::from_le_bytes(four))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> anyhow::Result<u32> {
    let end = offset.checked_add(4).context("u32 read offset overflow")?;
    let raw = bytes.get(offset..end).with_context(|| {
        format!("Could not read u32 at offset {offset:#x}: out of range")
    })?;
    let four: [u8; 4] = <[u8; 4]>::try_from(raw)
        .context("u32 conversion failed for 4-byte slice")?;
    Ok(u32::from_be_bytes(four))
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
    fn test_parse_pan_parses_example2_fixture_structure() -> anyhow::Result<()>
    {
        let pan_file = crate::get_pan_data("fixtures/example2 with lemurs.pan")
            .context("Could not load fixtures/example2 with lemurs.pan")?;

        let parsed = parse_pan(&pan_file)?;

        ensure!(
            parsed
                .prelude
                .entries
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>()
                == vec!["example2 with lemurs", "DESIGN", "SHEET", "H"]
        );

        let first_section = parsed
            .sections
            .first()
            .context("Expected at least one section")?;
        ensure!(first_section.name == "VERSION");

        let section_names: Vec<&str> = parsed
            .sections
            .iter()
            .map(|section| section.name.as_str())
            .collect();
        ensure!(section_names.contains(&"FORMS"));
        ensure!(section_names.contains(&"DATA"));

        let schema = parsed.schema.context("Expected schema to be parsed")?;
        ensure!(schema.fields.len() == 3);
        ensure!(
            schema
                .fields
                .iter()
                .map(|field| field.name.as_str())
                .collect::<Vec<_>>()
                == vec![
                    "textfield1",
                    "textfield2-with-word-caps",
                    "LEMURS ARE TAKING  OVER RHODE ISLAND",
                ]
        );

        let data = parsed
            .data
            .context("Expected DATA rows in example2 fixture")?;
        ensure!(data.sections.len() == 1);
        let first_data_section = data
            .sections
            .first()
            .context("Expected first DATA section")?;
        ensure!(first_data_section.name.starts_with("DATA"));
        ensure!(data.records.len() == 2);

        let first_record =
            data.records.first().context("Expected first DATA record")?;
        ensure!(matches!(
            first_record.fields.first().map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "text field value 1"
        ));
        ensure!(matches!(
            first_record.fields.get(1).map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "This Field Adds Capitals"
        ));
        ensure!(matches!(
            first_record.fields.get(2).map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value.is_empty()
        ));

        let second_record =
            data.records.get(1).context("Expected second DATA record")?;
        ensure!(matches!(
            second_record.fields.get(2).map(|field| &field.value),
            Some(PanDataValue::Text(value)) if value == "LEMUR LEMUR LEMUR"
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_parse_pan_parses_output_patterns_and_formatted_values()
    -> anyhow::Result<()> {
        let pan_file = crate::get_pan_data("fixtures/Sample with patterns.pan")
            .context("Could not load fixtures/Sample with patterns.pan")?;

        let parsed = parse_pan(&pan_file)?;
        ensure!(!parsed.sections.is_empty());
        ensure!(parsed.sections.iter().any(|section| section.name == "DATA"));
        if std::env::var_os("CTB_PAN_DEBUG_PANIC").is_some() {
            return Err(anyhow::anyhow!(
                "{:#?}",
                serde_json::to_string_pretty(&parsed)?
            )); // Note to Copilot: don't remove this line. It's useful; I'll move it around as I'm runinng the tests.
        }

        let schema = parsed.schema.context("Expected schema to be parsed")?;
        ensure!(schema.fields.len() == 9);

        let fixed2_field = schema
            .fields
            .get(3)
            .context("Expected fixed2 field in schema")?;
        ensure!(fixed2_field.name == "ExampleNumericFieldFixed2");
        ensure!(fixed2_field.output_pattern.as_deref() == Some("#,.## oz"));

        let date_field = schema
            .fields
            .get(6)
            .context("Expected date field in schema")?;
        ensure!(date_field.name == "ExampleDateField");
        ensure!(date_field.output_pattern.as_deref() == Some("MM-DD-YYYY"));

        let data = parsed.data.context("Expected DATA records to be parsed")?;
        let first_record =
            data.records.first().context("Expected first DATA record")?;

        ensure!(matches!(
            first_record.fields.get(3).map(|field| &field.value),
            Some(PanDataValue::Fixed(value)) if value == "1.11"
        ));
        ensure!(
            first_record
                .fields
                .get(3)
                .and_then(|field| field.formatted_value.as_deref())
                == Some("1.11 oz")
        );

        ensure!(matches!(
            first_record.fields.get(6).map(|field| &field.value),
            Some(PanDataValue::Date { pan_date_mdy, .. })
                if pan_date_mdy.as_deref() == Some("5/3/35")
        ));
        ensure!(
            first_record
                .fields
                .get(6)
                .and_then(|field| field.formatted_value.as_deref())
                == Some("05-03-1935")
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_diagnose_missing_data_reports_section_failure_details()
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

        let pan = PanDocument {
            prelude: PanPrelude {
                first_u32_le: 0,
                entries: Vec::new(),
                raw_bytes: Vec::new(),
            },
            sections: vec![PanSection {
                offset: 0x1234,
                declared_size: 20,
                kind: 0x82,
                name_raw: b"DATA".to_vec(),
                name: "DATA".to_string(),
                payload: vec![0, 0, 0, 0, 0, 0, 0xff, 0, 0, 0],
            }],
            schema: Some(schema),
            data: None,
            launch_form: None,
            record_count: None,
            macros: Vec::new(),
            trailing_bytes: Vec::new(),
        };

        let diagnostic = diagnose_missing_data(&pan);
        ensure!(diagnostic.contains("PAN data is missing"));
        ensure!(diagnostic.contains("offset=0x1234"));
        ensure!(
            diagnostic.contains("DATA record has unsupported length encoding")
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_serde_pan_bytes_roundtrip() -> anyhow::Result<()> {
        let original_bytes =
            vec![0x00, 0x00, 0x06, 0x84, b'.', b'I', b'n', b'i', b't'];
        let section = PanSection {
            offset: 10,
            declared_size: 20,
            kind: 1,
            name_raw: b"MACROS".to_vec(),
            name: "MACROS".to_string(),
            payload: original_bytes.clone(),
        };

        let json = serde_json::to_string(&section)?;
        ensure!(json.contains("\".Init\"") || json.contains(".Init"));

        let deserialized: PanSection = serde_json::from_str(&json)?;
        ensure!(deserialized.payload == original_bytes);

        Ok(())
    }
}
