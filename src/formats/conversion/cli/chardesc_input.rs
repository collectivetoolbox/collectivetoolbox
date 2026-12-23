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

//! Input format detection, strict header prevalidation, and streaming UTF-8 /
//! single-byte character readers for the `character_description` CLI command.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use anyhow::{Context, Result, bail};
use std::path::Path;

use super::CharacterDescriptionArgs;
use crate::convert_bytes::format_supported_input_formats_table;
pub(super) use ctb_formats_dcdata::graph_store::{
    CTBNBDL_MAGIC as CTBNBDL_MAGIC_V4, CTBNBDL_MAGIC_V1, CTBNBDL_MAGIC_V2,
    CTBNBDL_MAGIC_V3,
};
use ctb_utilities::SupportedDcInputFormat;

pub(super) const STREAM_IO_CHUNK_BYTES: usize = 64 * 1024;
pub(super) const CSC_ARCHIVE_MAGIC_V1: [u8; 8] = *b"CTBCSCA\x01";
pub(super) const CSC_ARCHIVE_MAGIC_V2: [u8; 8] = *b"CTBCSCA\x02";
pub(super) const CSC_ARCHIVE_MAGIC_V3: [u8; 8] = *b"CTBCSCA\x03";

pub(super) struct PreparedCharacterDescriptionInput<R> {
    pub(super) resolved_format: SupportedDcInputFormat,
    pub(super) peek_buf: Vec<u8>,
    pub(super) eof_in_peek: bool,
    pub(super) reader: R,
    pub(super) filename_hint: Option<String>,
}

pub(super) fn is_v4_or_newer_cscjournal_magic(magic: &[u8]) -> bool {
    magic == b"CTBCSCJ\x06"
        || magic == b"CTBCSCJ\x05"
        || magic == b"CTBCSCJ\x04"
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v >= 4))
        || magic == CSC_ARCHIVE_MAGIC_V3
        || magic == CSC_ARCHIVE_MAGIC_V2
        || magic == CSC_ARCHIVE_MAGIC_V1
}

fn is_legacy_cscjournal_magic(magic: &[u8]) -> bool {
    magic == b"CTBMETA1"
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v < 4))
}

fn validate_strict_dcmm_header_prefix(
    bytes: &[u8],
    eof_reached: bool,
    version: ctb_formats_dcstring::DcmmVersionExpectation,
) -> Result<()> {
    use ctb_formats_dcstring::{
        DCMM_HEADER_LEN, DCMM_MAGIC, DCMM_UUID, DCMM_UUID_V1, DcMixedError,
        DcmmVersionExpectation,
    };

    if bytes.len() < DCMM_HEADER_LEN {
        if eof_reached {
            return Err(DcMixedError::TooShort { len: bytes.len() }.into());
        }
        return Ok(());
    }
    let Some(magic_slice) = bytes.get(..5) else {
        return Ok(());
    };
    if magic_slice != DCMM_MAGIC {
        let mut found = [0u8; 5];
        found.copy_from_slice(magic_slice);
        return Err(DcMixedError::InvalidMagic { found }.into());
    }
    let Some(uuid_slice) = bytes.get(5..21) else {
        return Ok(());
    };
    let valid_uuid = match version {
        DcmmVersionExpectation::Any => {
            uuid_slice == ctb_formats_dcstring::DCMM_UUID_V3
                || uuid_slice == ctb_formats_dcstring::DCMM_UUID_V2
                || uuid_slice == DCMM_UUID_V1
        }
        DcmmVersionExpectation::V1Only => uuid_slice == DCMM_UUID_V1,
        DcmmVersionExpectation::V2Only => {
            uuid_slice == ctb_formats_dcstring::DCMM_UUID_V2
        }
        DcmmVersionExpectation::V3Only => {
            uuid_slice == ctb_formats_dcstring::DCMM_UUID_V3
        }
    };
    if !valid_uuid {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(DcMixedError::InvalidUuid { found }.into());
    }
    Ok(())
}

pub(super) fn prepare_character_description_input<R: std::io::Read>(
    args: &CharacterDescriptionArgs,
    mut reader: R,
) -> Result<PreparedCharacterDescriptionInput<R>> {
    let filename_hint = args.file.as_deref().and_then(|p| {
        if p == Path::new("-") {
            None
        } else {
            p.file_name().and_then(|n| n.to_str()).map(str::to_owned)
        }
    });

    let mut peek_buf = Vec::with_capacity(STREAM_IO_CHUNK_BYTES);
    let mut tmp = [0u8; 16 * 1024];
    let mut eof_in_peek = false;
    while peek_buf.len() < STREAM_IO_CHUNK_BYTES {
        let max_take =
            STREAM_IO_CHUNK_BYTES.saturating_sub(peek_buf.len()).min(tmp.len());
        let Some(slot) = tmp.get_mut(..max_take) else {
            break;
        };
        let n = reader.read(slot)?;
        if n == 0 {
            eof_in_peek = true;
            break;
        }
        if let Some(read_slice) = slot.get(..n) {
            peek_buf.extend_from_slice(read_slice);
        }
    }

    let resolved_format = if let Some(fmt) = args.from {
        fmt
    } else {
        let fid = ctb_formats_detection::detect_format_id_in_categories(
            Some(&peek_buf),
            filename_hint.as_deref(),
            &[
                ctb_utilities::FormatCategory::Document,
                ctb_utilities::FormatCategory::Encoding,
                ctb_utilities::FormatCategory::Database,
                ctb_utilities::FormatCategory::Programming,
            ],
        );
        let detected = match fid {
            Some(FormatId::Text) => Some(SupportedDcInputFormat::Utf8),
            Some(id) => SupportedDcInputFormat::from_format_id(id),
            None => None,
        };
        if let Some(fmt) = detected {
            fmt
        } else if peek_buf.is_empty() {
            SupportedDcInputFormat::Utf8
        } else {
            bail!(
                "{}",
                format_supported_input_formats_table(
                    "Unable to autodetect document format for input. Specify --from with one of:"
                )
            );
        }
    };
    if !args.permissive && args.transform.is_empty() {
        use ctb_formats_dcstring::DcmmVersionExpectation;
        match resolved_format {
            SupportedDcInputFormat::DcMixed => {
                validate_strict_dcmm_header_prefix(
                    &peek_buf,
                    eof_in_peek,
                    DcmmVersionExpectation::Any,
                )?;
            }
            SupportedDcInputFormat::DcMixed1 => {
                validate_strict_dcmm_header_prefix(
                    &peek_buf,
                    eof_in_peek,
                    DcmmVersionExpectation::V1Only,
                )
                .context(
                    "Input bytes do not conform to valid DcMixed1 (.dcmm) format",
                )?;
            }
            SupportedDcInputFormat::DcMixed2 => {
                validate_strict_dcmm_header_prefix(
                    &peek_buf,
                    eof_in_peek,
                    DcmmVersionExpectation::V2Only,
                )
                .context(
                    "Input bytes do not conform to valid DcMixed2 (.dcmm) format",
                )?;
            }
            SupportedDcInputFormat::DcMixed3 => {
                validate_strict_dcmm_header_prefix(
                    &peek_buf,
                    eof_in_peek,
                    DcmmVersionExpectation::V3Only,
                )
                .context(
                    "Input bytes do not conform to valid DcMixed3 (.dcmm) format",
                )?;
            }
            SupportedDcInputFormat::CtbNodeBundle => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V4) {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V3Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v4 (.ctbnbdl) format")?;
                } else if let Some(rest) =
                    peek_buf.strip_prefix(&CTBNBDL_MAGIC_V3)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v3 (.ctbnbdl) format")?;
                } else if let Some(rest) =
                    peek_buf.strip_prefix(&CTBNBDL_MAGIC_V2)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v2 (.ctbnbdl) format")?;
                } else if let Some(rest) =
                    peek_buf.strip_prefix(&CTBNBDL_MAGIC_V1)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V1Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v1 (.ctbnbdl) format")?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBNBDL\\x01, CTBNBDL\\x02, CTBNBDL\\x03, or CTBNBDL\\x04 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CtbNodeBundle1 => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V1) {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V1Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v1 (.ctbnbdl) format")?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBNBDL\\x01 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CtbNodeBundle2 => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V2) {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v2 (.ctbnbdl) format")?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBNBDL\\x02 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CtbNodeBundle3 => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V3) {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v3 (.ctbnbdl) format")?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBNBDL\\x03 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CtbNodeBundle4 => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V4) {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V3Only,
                    )
                    .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v4 (.ctbnbdl) format")?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBNBDL\\x04 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CscArchive => {
                if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V3)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V3Only,
                    )?;
                } else if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V2)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )?;
                } else if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V1)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V1Only,
                    )?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBCSCA\\x01, CTBCSCA\\x02, or CTBCSCA\\x03 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CscArchive1 => {
                if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V1)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V1Only,
                    )?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBCSCA\\x01 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CscArchive2 => {
                if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V2)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V2Only,
                    )?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBCSCA\\x02 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CscArchive3 => {
                if let Some(rest) =
                    peek_buf.strip_prefix(&CSC_ARCHIVE_MAGIC_V3)
                {
                    validate_strict_dcmm_header_prefix(
                        rest,
                        eof_in_peek,
                        DcmmVersionExpectation::V3Only,
                    )?;
                } else if eof_in_peek || peek_buf.len() >= 8 {
                    bail!(
                        "Input bytes do not start with valid CTBCSCA\\x03 magic header"
                    );
                }
            }
            SupportedDcInputFormat::CscJournal => {
                if peek_buf.len() < 8 {
                    if eof_in_peek {
                        bail!("CscJournal data is too short (< 8 bytes)");
                    }
                } else if let Some(magic) = peek_buf.get(..8) {
                    if is_v4_or_newer_cscjournal_magic(magic) {
                        if let Some(rest) = peek_buf.get(8..) {
                            validate_strict_dcmm_header_prefix(
                                rest,
                                eof_in_peek,
                                DcmmVersionExpectation::Any,
                            )?;
                        }
                    } else if !is_legacy_cscjournal_magic(magic) {
                        bail!(
                            "Invalid or unrecognized cscjournal magic bytes: {magic:?}"
                        );
                    }
                }
            }
            _ => {}
        }
    }

    Ok(PreparedCharacterDescriptionInput {
        resolved_format,
        peek_buf,
        eof_in_peek,
        reader,
        filename_hint,
    })
}

pub(super) fn stream_utf8_chars<R: std::io::Read, F>(
    reader: &mut R,
    permissive: bool,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(ctb_formats_dcstring::DcChar) -> Result<()>,
{
    let mut log = ctb_formats_utilities::FormatLog::default();
    let mut chunk = vec![0u8; STREAM_IO_CHUNK_BYTES];
    let mut carry = Vec::with_capacity(STREAM_IO_CHUNK_BYTES.saturating_add(4));
    let mut stream_offset = 0usize;
    let mut eof = false;

    while !eof {
        let prev_len = carry.len();
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            eof = true;
        } else if let Some(read_slice) = chunk.get(..n) {
            carry.extend_from_slice(read_slice);
        }
        if carry.is_empty() {
            break;
        }

        let mut consumed = 0usize;
        while let Some(cursor) = carry.get(consumed..) {
            if cursor.is_empty() {
                break;
            }
            match std::str::from_utf8(cursor) {
                Ok(valid) => {
                    for ch in valid.chars() {
                        on_char(ctb_formats_dcstring::DcChar::from(ch))?;
                    }
                    stream_offset = stream_offset.saturating_add(valid.len());
                    consumed = consumed.saturating_add(valid.len());
                    break;
                }
                Err(err) => {
                    let valid_up_to = err.valid_up_to();
                    if valid_up_to > 0
                        && let Some(valid_bytes) = cursor.get(..valid_up_to)
                        && let Ok(valid_str) = std::str::from_utf8(valid_bytes)
                    {
                        for ch in valid_str.chars() {
                            on_char(ctb_formats_dcstring::DcChar::from(ch))?;
                        }
                        stream_offset =
                            stream_offset.saturating_add(valid_up_to);
                        consumed = consumed.saturating_add(valid_up_to);
                    }
                    if let Some(error_len) = err.error_len() {
                        if !permissive {
                            return Err(anyhow::anyhow!(
                                "Input is not valid UTF-8 text: {err}"
                            ))
                            .context(
                                "NOTE: Parsing as UTF-8. If you want DcText, pass `--from dctext` on the command line.",
                            );
                        }
                        log.import_warning(
                            u64::try_from(stream_offset)?,
                            &format!(
                                "Invalid UTF-8 sequence ({error_len} bytes) at offset {stream_offset}; substituting U+FFFD"
                            ),
                        );
                        on_char(ctb_formats_dcstring::DcChar::from(
                            '\u{FFFD}',
                        ))?;
                        stream_offset = stream_offset.saturating_add(error_len);
                        consumed = consumed.saturating_add(error_len);
                    } else if eof {
                        if !permissive {
                            return Err(anyhow::anyhow!(
                                "Input is not valid UTF-8 text: {err}"
                            ))
                            .context(
                                "NOTE: Parsing as UTF-8. If you want DcText, pass `--from dctext` on the command line.",
                            );
                        }
                        let rem_len = carry.len().saturating_sub(consumed);
                        log.import_warning(
                            u64::try_from(stream_offset)?,
                            &format!(
                                "Invalid UTF-8 sequence ({rem_len} bytes) at offset {stream_offset}; substituting U+FFFD"
                            ),
                        );
                        on_char(ctb_formats_dcstring::DcChar::from(
                            '\u{FFFD}',
                        ))?;
                        stream_offset = stream_offset.saturating_add(rem_len);
                        consumed = carry.len();
                        break;
                    } else {
                        break;
                    }
                }
            }
        }
        if consumed > 0 {
            carry.drain(..consumed);
        } else if !eof && carry.len() == prev_len && prev_len >= 4 {
            unreachable!("UTF-8 incomplete tail is at most 3 bytes");
        }
    }

    Ok(log)
}

pub(super) fn stream_single_byte_encoding_chars<R: std::io::Read, F>(
    reader: &mut R,
    format_id: FormatId,
    mut on_char: F,
) -> Result<ctb_formats_utilities::FormatLog>
where
    F: FnMut(ctb_formats_dcstring::DcChar) -> Result<()>,
{
    let enc = ctb_formats_encoding::CharEncoding::from_format_id(format_id)
        .ok_or_else(|| {
            anyhow::anyhow!("Unsupported single-byte encoding: {format_id:?}")
        })?;
    let mut chunk = vec![0u8; STREAM_IO_CHUNK_BYTES];
    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        if let Some(slice) = chunk.get(..n) {
            let text = ctb_formats_encoding::decode(enc, slice)?;
            for ch in text.chars() {
                on_char(ctb_formats_dcstring::DcChar::from(ch))?;
            }
        }
    }
    Ok(ctb_formats_utilities::FormatLog::default())
}
