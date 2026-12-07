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

//! CLI execution helpers for unified character descriptions across all supported document formats.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

use crate::convert_api::{
    DcConversionOptions, DcExportOptions, DcNormalizationMode, FormatSpec,
    convert_bytes_to_dcmstring, convert_dcmstring_to_bytes,
};
use crate::convert_bytes::{
    format_supported_input_formats_table,
    format_supported_output_formats_table,
    format_supported_transformations_table,
};
use ctb_formats_dcstring::character_description::{
    ControlNameFormat, DescriptionMode, DescriptionOptions, UnicodeVersion,
    describe_graph_id, write_graph_id_description_line,
};
pub use ctb_formats_unicode::cli::{
    CliControlNameFormat, CliDescriptionMode, CliUnicodeVersion,
};
use ctb_formats_utilities::{
    CliAutoDocumentInputArgs, CliDocumentOutputArgs, CliInputSourceArgs,
    CliOutputDestArgs, parse_supported_dc_input_format,
    parse_supported_dc_output_format, parse_supported_dc_transformation,
};
pub use ctb_utilities::{
    SupportedDcInputFormat, SupportedDcOutputFormat, SupportedDcTransformation,
};

fn parse_codepoint_arg(token: &str) -> Result<u128> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        bail!("Empty codepoint argument");
    }
    ctb_formats_dcstring::cli_identifiers::parse_graph_or_short_id(trimmed)
}

/// Global static lazy string containing the formatted `character_description` help table and examples.
pub static CHARACTER_DESCRIPTION_AFTER_HELP: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| {
        let formats = format_supported_input_formats_table(
            "Supported input formats (--from):",
        );
        format!(
            "{formats}\n\nExamples:\n  $ ctoolbox character_description \"Hello\"\n  $ ctoolbox character_description --codepoint U+1F602\n  $ ctoolbox character_description --wuc-compat \"Hello\"\n  $ ctoolbox character_description --from dcal \"65 1114408 2228304\"\n  $ ctoolbox character_description --codepoint dc:296\n  $ ctoolbox character_description --from dcmm --permissive -f input.bin\n  $ ctoolbox character_description -f input.txt -o output.txt"
        )
    });

/// Global static lazy string containing the formatted `convert` help table and examples.
pub static CONVERT_AFTER_HELP: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| {
        let in_formats = format_supported_input_formats_table(
            "Supported input formats (--from):",
        );
        let out_formats = format_supported_output_formats_table(
            "Supported output formats (--to):",
        );
        let transformations = format_supported_transformations_table(
            "Supported transformations (--transform):",
        );
        format!(
            "{in_formats}\n\n{out_formats}\n\n{transformations}\n\nExamples:\n  $ ctoolbox convert --from dcal --to dctext \"65 1114408 2228304\"\n  $ ctoolbox convert -f input.dcal -o output.txt --to utf8\n  $ ctoolbox convert --to dcts \"hello world\"\n  $ ctoolbox convert --from ascii --to sems --transform unicode_to_short_dc \"hello\"\n  $ ctoolbox convert -f input.cscjournal -o output.dcal --to dcal\n  $ ctoolbox convert --from dcmm --permissive -f input.bin --to dctext"
        )
    });

/// Supported input serialization formats for character descriptions.
pub type CharacterDescriptionInputFormat = SupportedDcInputFormat;

/// Execution arguments for the `character_description` CLI tool.
#[derive(clap::Args, Debug, Clone, PartialEq, Eq, Default)]
pub struct CharacterDescriptionArgs {
    /// Input text containing characters/IDs to describe. If not provided, reads from stdin or file.
    pub input: Option<String>,

    /// Input format (autodetected if omitted; accepts nickname, `FormatId` name, or f<N> shorthand)
    #[arg(long = "from", value_parser = parse_supported_dc_input_format)]
    pub from: Option<SupportedDcInputFormat>,

    /// Parse and export document in permissive/forgiving mode (recovering from invalid headers, characters, or checksums with warnings)
    #[arg(long = "permissive")]
    pub permissive: bool,

    /// Parse and export document in strict mode (rejecting invalid headers, characters, or non-canonical sequences)
    #[arg(long = "strict", conflicts_with = "permissive")]
    pub strict: bool,

    /// Input file path (or - for stdin)
    #[arg(short = 'f', long = "file")]
    pub file: Option<PathBuf>,

    /// Output file path (or - for stdout)
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,

    /// Overwrite existing output file without prompt
    #[arg(short = 'F', long = "force")]
    pub force: bool,

    /// Specific character, Dc ID, or Global Graph ID (e.g. U+0041, dc:296, 1114408, fmt:80)
    #[arg(short = 'c', long = "codepoint")]
    pub codepoint: Option<String>,

    /// Description format mode (standard or wuc-compat)
    #[arg(long, value_enum, default_value_t = CliDescriptionMode::Standard)]
    pub mode: CliDescriptionMode,

    /// Shortcut flag for WUC compatibility mode
    #[arg(long = "wuc-compat")]
    pub wuc_compat: bool,

    /// Control character name formatting style
    #[arg(long = "control-names", value_enum, default_value_t = CliControlNameFormat::NameAliases)]
    pub control_name_format: CliControlNameFormat,

    /// Unicode version to use for character data (17.0, 16.0, 15.1, 15.0)
    #[arg(short = 'u', long = "unicode-version", value_enum, default_value_t = CliUnicodeVersion::V17_0)]
    pub unicode_version: CliUnicodeVersion,

    /// Disable Unihan readings/meanings in standard description output
    #[arg(long = "no-unihan-readings")]
    pub no_unihan_readings: bool,

    /// Document transformation(s) to apply before describing characters (accepts nickname, `FormatId` name, or f<N> shorthand)
    #[arg(
        long = "transform",
        value_parser = parse_supported_dc_transformation
    )]
    pub transform: Vec<SupportedDcTransformation>,
}

impl CharacterDescriptionArgs {
    /// Adapts the CLI input fields into [`CliInputSourceArgs`].
    #[must_use]
    pub fn input_source(&self) -> CliInputSourceArgs {
        CliInputSourceArgs {
            input: self.input.clone(),
            file: self.file.clone(),
        }
    }

    /// Adapts the CLI document input fields into [`CliAutoDocumentInputArgs`].
    #[must_use]
    pub fn document_input(&self) -> CliAutoDocumentInputArgs {
        CliAutoDocumentInputArgs {
            source: self.input_source(),
            from: self.from,
            permissive: self.permissive,
        }
    }

    /// Adapts the CLI output fields into [`CliOutputDestArgs`].
    #[must_use]
    pub fn output_dest(&self) -> CliOutputDestArgs {
        CliOutputDestArgs {
            output: self.output.clone(),
            force: self.force,
        }
    }
}

impl From<&CharacterDescriptionArgs> for DescriptionOptions {
    fn from(args: &CharacterDescriptionArgs) -> Self {
        let mode =
            if args.wuc_compat || args.mode == CliDescriptionMode::WucCompat {
                DescriptionMode::WucCompat
            } else {
                DescriptionMode::Standard
            };

        let control_name_format = if args.wuc_compat {
            ControlNameFormat::Wuc
        } else {
            match args.control_name_format {
                CliControlNameFormat::NameAliases => {
                    ControlNameFormat::NameAliases
                }
                CliControlNameFormat::NamesList => ControlNameFormat::NamesList,
                CliControlNameFormat::Wuc => ControlNameFormat::Wuc,
            }
        };

        let unicode_version = match args.unicode_version {
            CliUnicodeVersion::V17_0 => UnicodeVersion::V17_0,
            CliUnicodeVersion::V16_0 => UnicodeVersion::V16_0,
            CliUnicodeVersion::V15_1 => UnicodeVersion::V15_1,
            CliUnicodeVersion::V15_0 => UnicodeVersion::V15_0,
        };

        let include_unihan_readings = if args.wuc_compat {
            false
        } else {
            !args.no_unihan_readings
        };

        DescriptionOptions {
            mode,
            control_name_format,
            unicode_version,
            include_unihan_readings,
        }
    }
}

const STREAM_IO_CHUNK_BYTES: usize = 64 * 1024;
const CTBNBDL_MAGIC_V1: [u8; 8] = *b"CTBNBDL\x01";
const CTBNBDL_MAGIC_V2: [u8; 8] = *b"CTBNBDL\x02";
const CSC_ARCHIVE_MAGIC_V1: [u8; 8] = *b"CTBCSCA\x01";
const CSC_ARCHIVE_MAGIC_V2: [u8; 8] = *b"CTBCSCA\x02";

struct PreparedCharacterDescriptionInput<R> {
    resolved_format: SupportedDcInputFormat,
    peek_buf: Vec<u8>,
    eof_in_peek: bool,
    reader: R,
    filename_hint: Option<String>,
}

fn is_v4_or_newer_cscjournal_magic(magic: &[u8]) -> bool {
    magic == b"CTBCSCJ\x05"
        || magic == b"CTBCSCJ\x04"
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v >= 4))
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
            uuid_slice == DCMM_UUID || uuid_slice == DCMM_UUID_V1
        }
        DcmmVersionExpectation::V1Only => uuid_slice == DCMM_UUID_V1,
        DcmmVersionExpectation::V2Only => uuid_slice == DCMM_UUID,
    };
    if !valid_uuid {
        let mut found = [0u8; 16];
        found.copy_from_slice(uuid_slice);
        return Err(DcMixedError::InvalidUuid { found }.into());
    }
    Ok(())
}

fn prepare_character_description_input<R: std::io::Read>(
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
            SupportedDcInputFormat::CtbNodeBundle => {
                if let Some(rest) = peek_buf.strip_prefix(&CTBNBDL_MAGIC_V2) {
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
                        "Input bytes do not start with valid CTBNBDL\\x01 or CTBNBDL\\x02 magic header"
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
            SupportedDcInputFormat::CscArchive => {
                if let Some(rest) =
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
                        "Input bytes do not start with valid CTBCSCA\\x01 or CTBCSCA\\x02 magic header"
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

fn stream_utf8_chars<R: std::io::Read, F>(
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

fn stream_single_byte_encoding_chars<R: std::io::Read, F>(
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

#[expect(
    clippy::too_many_lines,
    reason = "Dispatches bounded-memory streaming decoders across DcMixed, CtbNodeBundle, CscArchive, CscJournal, DcTF/DcUtf, UTF-8, single-byte encodings, and fallback formats"
)]
fn write_character_description_from_prepared<
    R: std::io::Read,
    W: std::io::Write,
>(
    args: &CharacterDescriptionArgs,
    prepared: PreparedCharacterDescriptionInput<R>,
    writer: &mut W,
) -> Result<ctb_formats_utilities::FormatLog> {
    use ctb_formats_dcstring::{
        DcProjectionPolicy, DcmmStreamOptions, DcmmVersionExpectation,
        stream_dcmm_chars_with_options,
        stream_dctf_or_dcutf_chars_with_options,
    };
    use std::io::Read as _;

    let options = DescriptionOptions::from(args);
    let policy = if args.permissive {
        DcProjectionPolicy::forgiving()
    } else {
        DcProjectionPolicy::strict()
    };
    let dcmm_opts = DcmmStreamOptions {
        best_effort: args.permissive,
    };
    let mut line_scratch = String::with_capacity(256);
    let mut emit_char = |ch: ctb_formats_dcstring::DcChar| -> Result<()> {
        write_graph_id_description_line(
            writer,
            &mut line_scratch,
            ch.0,
            options,
        )
        .context("Failed writing character description output")
    };

    let PreparedCharacterDescriptionInput {
        resolved_format,
        peek_buf,
        eof_in_peek,
        reader,
        filename_hint,
    } = prepared;

    if args.transform.is_empty() {
        match resolved_format {
            SupportedDcInputFormat::Utf8 => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_utf8_chars(
                    &mut chained,
                    args.permissive,
                    &mut emit_char,
                );
            }
            SupportedDcInputFormat::DcTf => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_dctf_or_dcutf_chars_with_options(
                    &mut chained,
                    false,
                    args.permissive,
                    &mut emit_char,
                );
            }
            SupportedDcInputFormat::DcUtf => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_dctf_or_dcutf_chars_with_options(
                    &mut chained,
                    true,
                    args.permissive,
                    &mut emit_char,
                );
            }
            SupportedDcInputFormat::DcMixed => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::Any,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                );
            }
            SupportedDcInputFormat::DcMixed1 => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V1Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )
                .context(
                    "Input bytes do not conform to valid DcMixed1 (.dcmm) format",
                );
            }
            SupportedDcInputFormat::DcMixed2 => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V2Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )
                .context(
                    "Input bytes do not conform to valid DcMixed2 (.dcmm) format",
                );
            }
            SupportedDcInputFormat::CtbNodeBundle => {
                let (skip, ver, warn_missing) =
                    if peek_buf.starts_with(&CTBNBDL_MAGIC_V2) {
                        (8usize, DcmmVersionExpectation::V2Only, false)
                    } else if peek_buf.starts_with(&CTBNBDL_MAGIC_V1) {
                        (8usize, DcmmVersionExpectation::V1Only, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBNBDL\\x01 or CTBNBDL\\x02 magic header"
                        );
                    } else {
                        (0usize, DcmmVersionExpectation::Any, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    ver,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )
                .context("Input bytes do not conform to valid Collective Toolbox Node Bundle (.ctbnbdl) format")?;
                if warn_missing {
                    log.warn("Missing or invalid CTBNBDL magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CtbNodeBundle1 => {
                let (skip, warn_missing) =
                    if peek_buf.starts_with(&CTBNBDL_MAGIC_V1) {
                        (8usize, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBNBDL\\x01 magic header"
                        );
                    } else if peek_buf.starts_with(&CTBNBDL_MAGIC_V2) {
                        (8usize, true)
                    } else {
                        (0usize, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V1Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )
                .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v1 (.ctbnbdl) format")?;
                if warn_missing {
                    log.warn("Missing or mismatched CTBNBDL\\x01 magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CtbNodeBundle2 => {
                let (skip, warn_missing) =
                    if peek_buf.starts_with(&CTBNBDL_MAGIC_V2) {
                        (8usize, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBNBDL\\x02 magic header"
                        );
                    } else if peek_buf.starts_with(&CTBNBDL_MAGIC_V1) {
                        (8usize, true)
                    } else {
                        (0usize, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V2Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )
                .context("Input bytes do not conform to valid Collective Toolbox Node Bundle v2 (.ctbnbdl) format")?;
                if warn_missing {
                    log.warn("Missing or mismatched CTBNBDL\\x02 magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CscArchive => {
                let (skip, ver, warn_missing) =
                    if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V2) {
                        (8usize, DcmmVersionExpectation::V2Only, false)
                    } else if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V1) {
                        (8usize, DcmmVersionExpectation::V1Only, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBCSCA\\x01 or CTBCSCA\\x02 magic header"
                        );
                    } else {
                        (0usize, DcmmVersionExpectation::Any, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    ver,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )?;
                if warn_missing {
                    log.warn("Missing or invalid CTBCSCA magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CscArchive1 => {
                let (skip, warn_missing) =
                    if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V1) {
                        (8usize, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBCSCA\\x01 magic header"
                        );
                    } else if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V2) {
                        (8usize, true)
                    } else {
                        (0usize, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V1Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )?;
                if warn_missing {
                    log.warn("Missing or mismatched CTBCSCA\\x01 magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CscArchive2 => {
                let (skip, warn_missing) =
                    if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V2) {
                        (8usize, false)
                    } else if !args.permissive {
                        bail!(
                            "Input bytes do not start with valid CTBCSCA\\x02 magic header"
                        );
                    } else if peek_buf.starts_with(&CSC_ARCHIVE_MAGIC_V1) {
                        (8usize, true)
                    } else {
                        (0usize, true)
                    };
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(u64::try_from(skip)?);
                let mut chained = cursor.chain(reader);
                let mut log = stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::V2Only,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                )?;
                if warn_missing {
                    log.warn("Missing or mismatched CTBCSCA\\x02 magic header; decoded payload in permissive mode");
                }
                return Ok(log);
            }
            SupportedDcInputFormat::CscJournal
                if peek_buf
                    .get(..8)
                    .is_some_and(is_v4_or_newer_cscjournal_magic) =>
            {
                let mut cursor = std::io::Cursor::new(peek_buf);
                cursor.set_position(8);
                let mut chained = cursor.chain(reader);
                return stream_dcmm_chars_with_options(
                    &mut chained,
                    DcmmVersionExpectation::Any,
                    &dcmm_opts,
                    &policy,
                    &mut emit_char,
                );
            }
            SupportedDcInputFormat::Cp437
            | SupportedDcInputFormat::MacRoman
            | SupportedDcInputFormat::Win1252
            | SupportedDcInputFormat::Iso88591
            | SupportedDcInputFormat::AlphaSmartNeo
            | SupportedDcInputFormat::AlphaSmartNeoLowGrUs
            | SupportedDcInputFormat::AlphaSmartNeoLowGrUaMac
            | SupportedDcInputFormat::AlphaSmartNeoLowGrUaPc
            | SupportedDcInputFormat::AlphaSmartNeoLowCtlUs
            | SupportedDcInputFormat::AlphaSmartNeoLowCtlUaMac
            | SupportedDcInputFormat::AlphaSmartNeoLowCtlUaPc => {
                let mut chained = std::io::Cursor::new(peek_buf).chain(reader);
                return stream_single_byte_encoding_chars(
                    &mut chained,
                    resolved_format.to_format_id(),
                    &mut emit_char,
                );
            }
            _ => {}
        }
    }

    let mut input_bytes = peek_buf;
    if !eof_in_peek {
        let mut rest = reader;
        rest.read_to_end(&mut input_bytes)?;
    }
    let conversion = convert_bytes_to_dcmstring(
        &input_bytes,
        filename_hint.as_deref(),
        &DcConversionOptions {
            format: FormatSpec::Format(resolved_format),
            allow_binary_encapsulation: false,
            permissive: args.permissive,
        },
    )?;
    drop(input_bytes);
    let mut log = conversion.log;
    let doc = if args.transform.is_empty() {
        conversion.document
    } else {
        let (tr_doc, tr_log) = ctb_formats_dcstring::apply_dc_transformations(
            &conversion.document,
            &args.transform,
        )?;
        log.merge(&tr_log);
        tr_doc
    };
    doc.try_for_each_dc_char_with_policy(&policy, &mut emit_char)?;
    Ok(log)
}

/// Streams `character_description` output directly from `reader` into `writer`
/// in bounded `O(1)` memory for streamable formats without buffering the whole
/// output document in memory.
pub fn write_character_description_from_reader<
    R: std::io::Read,
    W: std::io::Write,
>(
    args: &CharacterDescriptionArgs,
    reader: R,
    writer: &mut W,
) -> Result<ctb_formats_utilities::FormatLog> {
    if let Some(ref cp_str) = args.codepoint {
        let options = DescriptionOptions::from(args);
        let id = parse_codepoint_arg(cp_str)?;
        let mut scratch = String::new();
        write_graph_id_description_line(writer, &mut scratch, id, options)
            .context("Failed writing character description output")?;
        return Ok(ctb_formats_utilities::FormatLog::default());
    }
    let prepared = prepare_character_description_input(args, reader)?;
    let mut buffered =
        std::io::BufWriter::with_capacity(STREAM_IO_CHUNK_BYTES, writer);
    let log =
        write_character_description_from_prepared(args, prepared, &mut buffered)?;
    std::io::Write::flush(&mut buffered)
        .context("Failed flushing character description output")?;
    Ok(log)
}

struct ChannelStdoutWriter {
    tx: std::sync::mpsc::SyncSender<Result<OutputChunk>>,
    buf: Vec<u8>,
}

impl ChannelStdoutWriter {
    fn new(tx: std::sync::mpsc::SyncSender<Result<OutputChunk>>) -> Self {
        Self {
            tx,
            buf: Vec::with_capacity(STREAM_IO_CHUNK_BYTES),
        }
    }

    fn flush_chunk(&mut self) -> std::io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let chunk = std::mem::replace(
            &mut self.buf,
            Vec::with_capacity(STREAM_IO_CHUNK_BYTES),
        );
        self.tx
            .send(Ok(OutputChunk::Stdout(chunk)))
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))
    }
}

impl std::io::Write for ChannelStdoutWriter {
    fn write(&mut self, mut data: &[u8]) -> std::io::Result<usize> {
        let total = data.len();
        while !data.is_empty() {
            let space = STREAM_IO_CHUNK_BYTES.saturating_sub(self.buf.len());
            if space == 0 {
                self.flush_chunk()?;
                continue;
            }
            let take = space.min(data.len());
            if let Some(head) = data.get(..take) {
                self.buf.extend_from_slice(head);
            }
            let Some(rest) = data.get(take..) else {
                break;
            };
            data = rest;
            if self.buf.len() >= STREAM_IO_CHUNK_BYTES {
                self.flush_chunk()?;
            }
        }
        Ok(total)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.flush_chunk()
    }
}

fn is_broken_pipe_error(err: &anyhow::Error) -> bool {
    err.chain().any(|cause| {
        cause
            .downcast_ref::<std::io::Error>()
            .is_some_and(|io_err| io_err.kind() == std::io::ErrorKind::BrokenPipe)
    })
}

/// Runs the `character_description` CLI command with true end-to-end streaming
/// (returning [`ToolResult::Streaming`] for stdout and streaming directly to a
/// buffered file writer when `-o` is specified).
pub fn run_cli_character_description<FOpen>(
    args: CharacterDescriptionArgs,
    open_reader: FOpen,
) -> Result<ToolResult>
where
    FOpen: Fn(&Path) -> Result<Box<dyn std::io::Read + Send>>,
{
    let out_dest = args.output_dest();
    if let Some(out_path) = out_dest.output_path()
        && out_path.exists()
        && !args.force
    {
        bail!(
            "Output file '{}' already exists. Use -F / --force to overwrite.",
            out_path.display()
        );
    }

    if let Some(ref cp_str) = args.codepoint {
        let options = DescriptionOptions::from(&args);
        let id = parse_codepoint_arg(cp_str)?;
        let mut out = describe_graph_id(id, options);
        out.push('\n');
        let maybe_stdout = out_dest.write_or_stdout(out.into_bytes())?;
        return Ok(ToolResult::immediate_ok(
            // Reason for fallback: write_or_stdout returns None when bytes were written to -o file.
            maybe_stdout.unwrap_or_default(),
        ));
    }

    let reader: Box<dyn std::io::Read + Send> =
        if let Some(ref path) = args.file {
            open_reader(path)?
        } else if let Some(ref val) = args.input {
            Box::new(std::io::Cursor::new(val.clone().into_bytes()))
        } else {
            open_reader(Path::new("-"))?
        };

    let prepared = prepare_character_description_input(&args, reader)?;

    if let Some(out_path) = out_dest.output_path() {
        let file = std::fs::File::create(out_path).with_context(|| {
            format!(
                "Failed to write output file: {path_display}",
                path_display = out_path.display()
            )
        })?;
        let mut writer =
            std::io::BufWriter::with_capacity(STREAM_IO_CHUNK_BYTES, file);
        let log = write_character_description_from_prepared(
            &args,
            prepared,
            &mut writer,
        )?;
        std::io::Write::flush(&mut writer).with_context(|| {
            format!(
                "Failed to flush output file: {path_display}",
                path_display = out_path.display()
            )
        })?;
        log.auto_log();
        let mut stderr = Vec::new();
        if log.has_errors() {
            stderr.extend_from_slice(log.format_errors().trim_end().as_bytes());
            stderr.push(b'\n');
        }
        if log.has_warnings() {
            stderr
                .extend_from_slice(log.format_warnings().trim_end().as_bytes());
            stderr.push(b'\n');
        }
        return Ok(ToolResult::Immediate {
            stdout: Vec::new(),
            stderr,
            exit_code: 0,
        });
    }

    // Bounded capacity (2 * 64 KiB) applies backpressure so large inputs never
    // buffer multi-megabyte stdout queues in memory.
    let (tx, rx) = std::sync::mpsc::sync_channel::<Result<OutputChunk>>(2);
    std::thread::Builder::new()
        .name("ctb-chardesc-stream".to_owned())
        .spawn(move || {
            let mut chan_writer = ChannelStdoutWriter::new(tx.clone());
            match write_character_description_from_prepared(
                &args,
                prepared,
                &mut chan_writer,
            ) {
                Ok(log) => {
                    if std::io::Write::flush(&mut chan_writer).is_err() {
                        return;
                    }
                    log.auto_log();
                    let mut stderr = Vec::new();
                    if log.has_errors() {
                        stderr.extend_from_slice(
                            log.format_errors().trim_end().as_bytes(),
                        );
                        stderr.push(b'\n');
                    }
                    if log.has_warnings() {
                        stderr.extend_from_slice(
                            log.format_warnings().trim_end().as_bytes(),
                        );
                        stderr.push(b'\n');
                    }
                    if !stderr.is_empty() {
                        let _ = tx.send(Ok(OutputChunk::Stderr(stderr)));
                    }
                }
                Err(err) => {
                    if !is_broken_pipe_error(&err) {
                        let _ = tx.send(Err(err));
                    }
                }
            }
        })
        .context("Failed to spawn character_description streaming worker")?;

    Ok(ToolResult::streaming_from_iter(rx.into_iter()))
}

/// Executes `character_description` CLI command logic into an owned byte buffer
/// (or `-o` destination file) on top of [`write_character_description_from_reader`].
///
/// Prefer [`run_cli_character_description`] or
/// [`write_character_description_from_reader`] for large inputs so output is
/// streamed in bounded memory rather than buffered in a single `Vec<u8>`.
///
/// Returns `Ok(Some(bytes))` if stdout output should be emitted, or
/// `Ok(None)` if output was written to a destination file.
pub fn execute_cli_character_description<FRead>(
    args: CharacterDescriptionArgs,
    read_data: FRead,
) -> Result<Option<Vec<u8>>>
where
    FRead: Fn(&Path) -> Result<Vec<u8>>,
{
    let out_dest = args.output_dest();
    if let Some(out_path) = out_dest.output_path() {
        if out_path.exists() && !args.force {
            bail!(
                "Output file '{}' already exists. Use -F / --force to overwrite.",
                out_path.display()
            );
        }
        let input_bytes = if args.codepoint.is_some() {
            Vec::new()
        } else {
            args.input_source().read_bytes(&read_data)?
        };
        let file = std::fs::File::create(out_path).with_context(|| {
            format!(
                "Failed to write output file: {path_display}",
                path_display = out_path.display()
            )
        })?;
        let mut writer =
            std::io::BufWriter::with_capacity(STREAM_IO_CHUNK_BYTES, file);
        let log = write_character_description_from_reader(
            &args,
            std::io::Cursor::new(input_bytes),
            &mut writer,
        )?;
        std::io::Write::flush(&mut writer)?;
        log.auto_log();
        if log.has_errors() {
            eprintln!("{}", log.format_errors().trim_end());
        }
        if log.has_warnings() {
            eprintln!("{}", log.format_warnings().trim_end());
        }
        return Ok(None);
    }

    let input_bytes = if args.codepoint.is_some() {
        Vec::new()
    } else {
        args.input_source().read_bytes(&read_data)?
    };
    let mut out = Vec::new();
    let log = write_character_description_from_reader(
        &args,
        std::io::Cursor::new(input_bytes),
        &mut out,
    )?;
    log.auto_log();
    if log.has_errors() {
        eprintln!("{}", log.format_errors().trim_end());
    }
    if log.has_warnings() {
        eprintln!("{}", log.format_warnings().trim_end());
    }
    Ok(Some(out))
}

/// Execution arguments for the `convert` CLI tool.
#[derive(clap::Args, Debug, Clone, PartialEq, Eq, Default)]
pub struct ConvertArgs {
    /// Input data string. If not provided, reads from stdin or --file.
    pub input: Option<String>,

    /// Input format (autodetected if omitted; accepts nickname, `FormatId` name, or f<N> shorthand)
    #[arg(long = "from", value_parser = parse_supported_dc_input_format)]
    pub from: Option<SupportedDcInputFormat>,

    /// Parse and export document in permissive/forgiving mode (recovering from invalid headers, characters, or checksums with warnings)
    #[arg(long = "permissive")]
    pub permissive: bool,

    /// Parse and export document in strict mode (rejecting invalid headers, characters, or non-canonical sequences)
    #[arg(long = "strict", conflicts_with = "permissive")]
    pub strict: bool,

    /// Character and Unicode normalization policy (none, as-needed, all)
    #[arg(long = "normalize", value_enum)]
    pub normalize: Option<DcNormalizationMode>,

    /// Output format (accepts nickname, `FormatId` name, or f<N> shorthand)
    #[arg(short = 't', long = "to", value_parser = parse_supported_dc_output_format, default_value = "utf8")]
    pub to: SupportedDcOutputFormat,

    /// Document transformation(s) to apply before exporting (accepts nickname, `FormatId` name, or f<N> shorthand)
    #[arg(
        long = "transform",
        value_parser = parse_supported_dc_transformation
    )]
    pub transform: Vec<SupportedDcTransformation>,

    /// Input file path (or - for stdin)
    #[arg(short = 'f', long = "file")]
    pub file: Option<PathBuf>,

    /// Output file path (or - for stdout)
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,

    /// Overwrite existing output file without prompt
    #[arg(short = 'F', long = "force")]
    pub force: bool,

    /// Allow encapsulating arbitrary binary bytes into `DcMixed` mode if input format cannot be decoded
    #[arg(long = "allow-binary-encapsulation")]
    pub allow_binary_encapsulation: bool,
}

impl ConvertArgs {
    /// Adapts the CLI input fields into [`CliInputSourceArgs`].
    #[must_use]
    pub fn input_source(&self) -> CliInputSourceArgs {
        CliInputSourceArgs {
            input: self.input.clone(),
            file: self.file.clone(),
        }
    }

    /// Adapts the CLI document input fields into [`CliAutoDocumentInputArgs`].
    #[must_use]
    pub fn document_input(&self) -> CliAutoDocumentInputArgs {
        CliAutoDocumentInputArgs {
            source: self.input_source(),
            from: self.from,
            permissive: self.permissive,
        }
    }

    /// Adapts the CLI output fields into [`CliOutputDestArgs`].
    #[must_use]
    pub fn output_dest(&self) -> CliOutputDestArgs {
        CliOutputDestArgs {
            output: self.output.clone(),
            force: self.force,
        }
    }

    /// Adapts the CLI document output fields into [`CliDocumentOutputArgs`].
    #[must_use]
    pub fn document_output(&self) -> CliDocumentOutputArgs {
        CliDocumentOutputArgs {
            dest: self.output_dest(),
            to: self.to,
            transform: self.transform.clone(),
        }
    }
}

/// Executes `convert` CLI command logic.
///
/// Converts documents between supported formats using [`convert_bytes_to_dcmstring`]
/// and [`convert_dcmstring_to_bytes`].
///
/// Returns `Ok(Some(bytes))` if stdout output should be emitted, or
/// `Ok(None)` if output was written to a destination file.
pub fn execute_cli_convert<FRead>(
    args: ConvertArgs,
    read_data: FRead,
) -> Result<Option<Vec<u8>>>
where
    FRead: Fn(&Path) -> Result<Vec<u8>>,
{
    let input_bytes = args.input_source().read_bytes(&read_data)?;
    let filename_hint = args.file.as_deref().and_then(|p| {
        if p == Path::new("-") {
            None
        } else {
            p.file_name().and_then(|n| n.to_str())
        }
    });

    let permissive = args.permissive && !args.strict;

    let conversion_options = DcConversionOptions {
        format: match args.from {
            Some(fmt) => FormatSpec::Format(fmt),
            None => FormatSpec::Auto,
        },
        allow_binary_encapsulation: args.allow_binary_encapsulation,
        permissive,
    };

    let conversion = convert_bytes_to_dcmstring(
        &input_bytes,
        filename_hint,
        &conversion_options,
    )?;

    let export_options = DcExportOptions {
        format: args.to,
        permissive,
        normalization: args.normalize,
        transformations: args.transform.clone(),
    };

    let export = convert_dcmstring_to_bytes(
        &conversion.document,
        args.to,
        &export_options,
    )?;

    let mut log = conversion.log;
    log.merge(&export.log);
    log.auto_log();
    if log.has_errors() {
        eprintln!("{}", log.format_errors().trim_end());
    }
    if log.has_warnings() {
        eprintln!("{}", log.format_warnings().trim_end());
    }

    args.output_dest().write_or_stdout(export.bytes)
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

    #[crate::ctb_test]
    fn test_execute_cli_utf8_default() {
        let args = CharacterDescriptionArgs {
            input: Some("A".to_string()),
            ..Default::default()
        };
        let out = execute_cli_character_description(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "U+0041 : LATIN CAPITAL LETTER A\n"
        );
    }

    #[crate::ctb_test]
    fn test_execute_cli_dcal_format() {
        let args = CharacterDescriptionArgs {
            input: Some("65 1114408 2228304".to_string()),
            from: Some(CharacterDescriptionInputFormat::Dcal),
            ..Default::default()
        };
        let out = execute_cli_character_description(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "U+0041 : LATIN CAPITAL LETTER A");
        assert!(lines[1].starts_with(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
        assert!(lines[2].starts_with("2228304 : String"));
    }

    #[crate::ctb_test]
    fn test_execute_cli_dcil_format() {
        let args = CharacterDescriptionArgs {
            input: Some("296 21".to_string()),
            from: Some(CharacterDescriptionInputFormat::Dcil),
            ..Default::default()
        };
        let out = execute_cli_character_description(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
        assert!(lines[1].starts_with("1114133 : <Dc> Number sign"));
    }

    #[crate::ctb_test]
    fn test_execute_cli_codepoint_dc() {
        let args = CharacterDescriptionArgs {
            codepoint: Some("dc:296".to_string()),
            ..Default::default()
        };
        let out = execute_cli_character_description(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
    }

    #[crate::ctb_test]
    fn test_execute_cli_utf8_invalid_error_hint() {
        let invalid_utf8_bytes = vec![0x68, 0x69, 0xff, 0x84];
        let args = CharacterDescriptionArgs {
            from: Some(CharacterDescriptionInputFormat::Utf8),
            ..Default::default()
        };
        let err = execute_cli_character_description(args, |_| {
            Ok(invalid_utf8_bytes.clone())
        })
        .unwrap_err();
        let err_msg = format!("{err:?}");
        assert!(err_msg.contains("NOTE: Parsing as UTF-8. If you want DcText, pass `--from dctext` on the command line."));
    }

    #[crate::ctb_test]
    fn test_execute_cli_dctext_binary_dcutf_input() {
        let text = "hi @64@ @L42@";
        let raw_bytes =
            ctb_formats_dcstring::converters::dctext::dctext_to_dcutf(
                text.as_bytes().to_vec(),
            )
            .expect("convert dctext to dcutf");
        let args = CharacterDescriptionArgs {
            from: Some(CharacterDescriptionInputFormat::DcText),
            ..Default::default()
        };
        let out =
            execute_cli_character_description(args, |_| Ok(raw_bytes.clone()))
                .unwrap()
                .unwrap();
        let desc = String::from_utf8(out).unwrap();
        assert!(desc.contains("U+0068 : LATIN SMALL LETTER H"));
        assert!(desc.contains(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
        assert!(desc.contains("1114118 : <Dc> Begin number"));
        assert!(desc.contains("2228423"));
        assert!(desc.contains("1114119 : <Dc> End number"));
    }

    #[crate::ctb_test]
    fn test_execute_cli_user_hex_input() {
        let raw_bytes: Vec<u8> = vec![
            0x68, 0x69, 0x20, 0x40, 0x20, 0x40, 0x20, 0x41, 0x20, 0xc2, 0x80,
            0x20, 0x74, 0x68, 0x65, 0x72, 0x65, 0x20, 0xf0, 0x9f, 0xa5, 0xb4,
            0x20, 0xff, 0x84, 0x84, 0x90, 0x84, 0xa8, 0xff, 0x84, 0x84, 0x90,
            0x80, 0x86, 0xff, 0x84, 0x88, 0xa0, 0x83, 0x87, 0xff, 0x84, 0x84,
            0x90, 0x82, 0xa9, 0xff, 0x84, 0x84, 0x90, 0x80, 0x87, 0x20, 0x6e,
            0x6f, 0x6e, 0x63, 0x68, 0x61, 0x72, 0x61, 0x63, 0x74, 0x65, 0x72,
            0x20, 0xf4, 0x8f, 0xbf, 0xbf, 0x20, 0x73, 0x75, 0x72, 0x72, 0x6f,
            0x67, 0x61, 0x74, 0x65, 0x20, 0xed, 0xad, 0xbf, 0x20, 0x75, 0x6e,
            0x69, 0x63, 0x6f, 0x64, 0x65, 0x20, 0x6e, 0x75, 0x6c, 0x6c, 0x20,
            0x00, 0x20, 0x64, 0x63, 0x20, 0x6e, 0x75, 0x6c, 0x6c, 0x20, 0xff,
            0x84, 0x84, 0x90, 0x80, 0x80, 0x20, 0xff, 0x86, 0x82, 0x80, 0x80,
            0x80, 0x80, 0x80, 0x20, 0x32, 0x5e, 0x31, 0x32, 0x38, 0x2d, 0x31,
            0x20, 0xff, 0x96, 0x83, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf,
            0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf, 0xbf,
            0xbf, 0xbf, 0xbf,
        ];
        let args = CharacterDescriptionArgs {
            from: Some(CharacterDescriptionInputFormat::DcText),
            ..Default::default()
        };
        let out =
            execute_cli_character_description(args, |_| Ok(raw_bytes.clone()))
                .unwrap()
                .unwrap();
        let desc = String::from_utf8(out).unwrap();
        assert!(desc.contains("U+0068 : LATIN SMALL LETTER H"));
    }

    #[crate::ctb_test]
    fn test_character_description_command() {
        let args = CharacterDescriptionArgs {
            input: Some("A".to_string()),
            ..Default::default()
        };
        let out =
            execute_cli_character_description(args, |p| Ok(std::fs::read(p)?))
                .expect("Run character_description")
                .unwrap_or_default();
        assert_eq!(
            String::from_utf8(out).expect("UTF-8 stdout"),
            "U+0041 : LATIN CAPITAL LETTER A\n"
        );
    }

    #[crate::ctb_test]
    fn test_character_description_dcal_command() {
        let args_dcal = CharacterDescriptionArgs {
            input: Some("65 1114408 2228304".to_string()),
            from: Some(CharacterDescriptionInputFormat::Dcal),
            ..Default::default()
        };
        let out_dcal = execute_cli_character_description(args_dcal, |p| {
            Ok(std::fs::read(p)?)
        })
        .expect("Run character_description --from dcal")
        .unwrap_or_default();
        let s = String::from_utf8(out_dcal).expect("UTF-8 stdout");
        let lines: Vec<&str> = s.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "U+0041 : LATIN CAPITAL LETTER A");
        assert!(lines[1].starts_with(
            "1114408 : <Dc> Next number is a Dc-equivalent reference"
        ));
        assert!(lines[2].starts_with("2228304 : String"));
    }

    #[crate::ctb_test]
    fn test_character_description_from_dcts() {
        let args = CharacterDescriptionArgs {
            input: Some("a @123@ @f80@".to_string()),
            from: Some(CharacterDescriptionInputFormat::Dcts),
            ..Default::default()
        };
        let out =
            execute_cli_character_description(args, |p| Ok(std::fs::read(p)?))
                .expect("Run character_description with dcts")
                .unwrap_or_default();
        let desc = String::from_utf8(out).expect("UTF-8 stdout");
        assert!(desc.contains("U+0061 : LATIN SMALL LETTER A"));
        assert!(desc.contains("1114235"));
        assert!(desc.contains("2228304"));
    }

    #[crate::ctb_test]
    fn test_character_description_from_cscjournal() {
        let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../io/csc/fixtures/journals");
        let fixtures = [
            "v1_ctbmeta1-20261011.cscjournal",
            "v2_ctbmeta2-20261011.cscjournal",
            "v3_ctbmeta3-20261011.cscjournal",
            "v4_dcmixed-20261011.cscjournal",
        ];

        for fixture_name in fixtures {
            let fixture_path = fixture_dir.join(fixture_name);
            let journal_bytes =
                std::fs::read(&fixture_path).expect("read journal fixture");

            let args = CharacterDescriptionArgs {
                from: Some(CharacterDescriptionInputFormat::CscJournal),
                file: Some(fixture_path.clone()),
                ..Default::default()
            };

            let out = execute_cli_character_description(args, |_| {
                Ok(journal_bytes.clone())
            })
            .expect("Run character_description with cscjournal")
            .unwrap_or_default();

            let desc =
                String::from_utf8(out).expect("UTF-8 output from description");
            assert!(
                !desc.is_empty(),
                "Output for {fixture_name} should not be empty"
            );
            // Verify that Document Characters are present in description output
            assert!(
                desc.contains("1114408") || desc.contains("<Dc>"),
                "Description for {fixture_name} should contain described Dcs"
            );
        }
    }

    #[crate::ctb_test]
    fn test_character_description_autodetect_dcmm() {
        let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../io/csc/fixtures/journals/v4_dcmixed_only-20261010.dcmm",
        );
        let bytes = std::fs::read(&fixture_path).expect("read dcmm fixture");
        let args = CharacterDescriptionArgs {
            file: Some(fixture_path),
            ..Default::default()
        };
        let out =
            execute_cli_character_description(args, |_| Ok(bytes.clone()))
                .expect("Run character_description with auto-detected dcmm")
                .unwrap_or_default();
        let desc =
            String::from_utf8(out).expect("UTF-8 output from description");
        assert!(
            desc.contains("1114659 : <Dc> Begin operation session description")
        );
        assert!(desc.contains("1114661 : <Dc> Source path"));
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_utf8_to_dcal() {
        let args = ConvertArgs {
            input: Some("Hello".to_string()),
            from: Some(SupportedDcInputFormat::Utf8),
            to: SupportedDcOutputFormat::Dcal,
            ..Default::default()
        };
        let out = execute_cli_convert(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "72 101 108 108 111 ");
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_dcal_to_utf8() {
        let args = ConvertArgs {
            input: Some("72 101 108 108 111 ".to_string()),
            from: Some(SupportedDcInputFormat::Dcal),
            to: SupportedDcOutputFormat::Utf8,
            ..Default::default()
        };
        let out = execute_cli_convert(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "Hello");
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_dcal_to_dctext() {
        let args = ConvertArgs {
            input: Some("65 1114408 2228304".to_string()),
            from: Some(SupportedDcInputFormat::Dcal),
            to: SupportedDcOutputFormat::DcText,
            ..Default::default()
        };
        let out = execute_cli_convert(args, |_| Ok(Vec::new()))
            .unwrap()
            .unwrap();
        let s = String::from_utf8(out).unwrap();
        assert!(s.contains('A'));
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_cscjournal_to_dcal() {
        let fixture_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../io/csc/fixtures/journals/v1_ctbmeta1-20261011.cscjournal",
        );
        let journal_bytes =
            std::fs::read(&fixture_path).expect("read journal fixture");

        let args = ConvertArgs {
            file: Some(fixture_path.clone()),
            from: Some(SupportedDcInputFormat::CscJournal),
            to: SupportedDcOutputFormat::Dcal,
            ..Default::default()
        };
        let out = execute_cli_convert(args, |_| Ok(journal_bytes.clone()))
            .expect("Run convert cscjournal to dcal")
            .unwrap_or_default();
        let s = String::from_utf8(out).expect("UTF-8 dcal output");
        assert!(!s.is_empty());
        assert!(
            s.split_ascii_whitespace()
                .all(|token| token.chars().all(|c| c.is_ascii_digit()))
        );
    }

    #[crate::ctb_test]
    fn test_cli_format_parsing_accepts_nicknames_and_rust_names_and_categorizes_errors()
     {
        use clap::{Args, Command, FromArgMatches};

        for arg_val in ["dcmm", "DcMixed", "dcmixed", "f484"] {
            let cmd = CharacterDescriptionArgs::augment_args(Command::new(
                "character_description",
            ));
            let matches = cmd
                .try_get_matches_from([
                    "character_description",
                    "--from",
                    arg_val,
                    "hello",
                ])
                .expect("parse valid --from format");
            let parsed =
                CharacterDescriptionArgs::from_arg_matches(&matches).unwrap();
            assert_eq!(parsed.from, Some(SupportedDcInputFormat::DcMixed));
        }

        let cmd = CharacterDescriptionArgs::augment_args(Command::new(
            "character_description",
        ));
        let err = cmd
            .try_get_matches_from([
                "character_description",
                "--from",
                "not_a_real_format",
                "hello",
            ])
            .unwrap_err();
        let err_str = err.to_string();
        assert!(err_str.contains("Document formats:"));
        assert!(err_str.contains("Text encodings:"));
        assert!(err_str.contains("Database & archive formats:"));
        assert!(err_str.contains("dcmm, dcmstr (DcMixed): Dc mixed mode"));
    }

    #[crate::ctb_test]
    fn test_cli_character_description_permissive_and_autodetect_error_table() {
        // 1. Autodetection failure shows categorized, sorted table with both nicknames and Rust names
        let unknown_bytes = b"CTBRSRC\x00\x04\x00\x00\x00\x00\x00\x00\x00";
        let err = execute_cli_character_description(
            CharacterDescriptionArgs {
                file: Some(PathBuf::from("system_graph_history.rsrc")),
                ..Default::default()
            },
            |_| Ok(unknown_bytes.to_vec()),
        )
        .unwrap_err();
        let err_msg = format!("{err:#}");
        assert!(err_msg.contains("Unable to autodetect document format for input. Specify --from with one of:"));
        assert!(err_msg.contains("Document formats:"));
        assert!(err_msg.contains("dcmm, dcmstr (DcMixed): Dc mixed mode"));

        // 2. Permissive mode with --from dcmm decodes DcMixed2 wrapped in an asset bundle
        let mut inner_doc = ctb_formats_dcstring::DcMstring::new();
        inner_doc.push_char(ctb_formats_dcstring::DcChar(1_114_729)); // Dc 617
        inner_doc.push_str("A");
        inner_doc.push_char(ctb_formats_dcstring::DcChar(1_114_730)); // Dc 618
        let mut wrapped = b"CTBRSRC\x00\x04\x00\x00\x00data/graph/system/85899_34942.ctbnbdlCTBNBDL\x02".to_vec();
        wrapped.extend_from_slice(inner_doc.as_bytes());

        let out = execute_cli_character_description(
            CharacterDescriptionArgs {
                file: Some(PathBuf::from("system_graph_history.rsrc")),
                from: Some(SupportedDcInputFormat::DcMixed),
                permissive: true,
                ..Default::default()
            },
            |_| Ok(wrapped.clone()),
        )
        .expect("permissive character_description")
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("1114729 : <Dc> Begin graph node definition"));
        assert!(text.contains("1114730 : <Dc> End graph node definition"));

        let damaged_dce =
            ctb_formats_dceutils::converter::encode_dce_preserving_controls(
                &[50, 191, 151, 158, 188, 161, 192, 51],
                "3_01a",
                &mut ctb_formats_utilities::FormatLog::default(),
            )
            .unwrap();
        for permissive in [false, true] {
            let mut arguments = vec![
                "character_description",
                "--from",
                "Dce_3_01a",
                "--file",
                "damaged.dce",
            ];
            if permissive {
                arguments.push("--permissive");
            }
            let command =
                <CharacterDescriptionArgs as clap::Args>::augment_args(
                    clap::Command::new("character_description"),
                );
            let matches = command.try_get_matches_from(arguments).unwrap();
            let args = <CharacterDescriptionArgs as clap::FromArgMatches>::from_arg_matches(
                &matches,
            ).unwrap();
            assert_eq!(args.permissive, permissive);
            let result = execute_cli_character_description(args, |_| {
                Ok(damaged_dce.to_vec())
            });
            if !permissive {
                assert!(result.is_err());
                continue;
            }
            let text = String::from_utf8(result.unwrap().unwrap()).unwrap();
            for description in [
                "U+0061 : LATIN SMALL LETTER A",
                "U+FFFD : REPLACEMENT CHARACTER",
                "U+0062 : LATIN SMALL LETTER B",
            ] {
                assert!(text.contains(description), "{text}");
            }
        }
    }

    #[crate::ctb_test]
    fn test_cli_character_description_ctbnbdl_and_dc203_tokens() {
        let ctbnbdl_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../assets/data/graph-bundles/85899_34592.ctbnbdl");
        let mut tool_res = run_cli_character_description(
            CharacterDescriptionArgs {
                file: Some(ctbnbdl_path.clone()),
                ..Default::default()
            },
            |path| {
                let file = std::fs::File::open(path)?;
                Ok(Box::new(file))
            },
        )
        .expect("character_description on full 85899_34592.ctbnbdl must succeed");

        match &tool_res {
            ToolResult::Streaming { exit_code, .. } => {
                assert_eq!(*exit_code, 0);
            }
            ToolResult::Immediate { .. } => {
                panic!(
                    "Expected run_cli_character_description on stdout to return ToolResult::Streaming"
                );
            }
        }

        let mut saw_dc203 = false;
        let mut saw_dc618 = false;
        let mut saw_dc1941 = false;
        let mut saw_dc545 = false;
        let mut total_lines = 0usize;
        let mut total_bytes = 0usize;
        let mut max_chunk_len = 0usize;
        let mut line_carry = Vec::new();
        let mut last_nonempty_line = String::new();

        while let Some(item) = tool_res.next_chunk_blocking() {
            let chunk =
                item.expect("streamed character_description chunk must succeed");
            match chunk {
                OutputChunk::Stdout(bytes) => {
                    max_chunk_len = max_chunk_len.max(bytes.len());
                    total_bytes = total_bytes.saturating_add(bytes.len());
                    line_carry.extend_from_slice(&bytes);
                    let mut start = 0usize;
                    while let Some(rel_nl) =
                        line_carry[start..].iter().position(|&b| b == b'\n')
                    {
                        let end = start + rel_nl;
                        let line = std::str::from_utf8(&line_carry[start..end])
                            .expect("valid UTF-8 description line");
                        total_lines += 1;
                        if !saw_dc203
                            && line.contains(
                                "1114315 : <Dc> Begin encapsulated binary data",
                            )
                        {
                            saw_dc203 = true;
                        }
                        if !saw_dc618
                            && line.contains(
                                "1114730 : <Dc> End graph node definition",
                            )
                        {
                            saw_dc618 = true;
                        }
                        if !saw_dc1941
                            && line.contains(
                                "1116053 : <Dc> Section timestamp: node creation time",
                            )
                        {
                            saw_dc1941 = true;
                        }
                        if !saw_dc545
                            && line.contains("1114657 : <Dc> Section digest")
                        {
                            saw_dc545 = true;
                        }
                        if !line.is_empty() {
                            last_nonempty_line.clear();
                            last_nonempty_line.push_str(line);
                        }
                        start = end + 1;
                    }
                    if start > 0 {
                        line_carry.drain(..start);
                    }
                }
                OutputChunk::Stderr(err_bytes) => {
                    panic!(
                        "Unexpected stderr during strict 85899_34592.ctbnbdl stream: {}",
                        String::from_utf8_lossy(&err_bytes)
                    );
                }
            }
        }
        assert!(
            line_carry.is_empty(),
            "Expected trailing newline at end of character_description stream"
        );
        assert!(
            max_chunk_len <= STREAM_IO_CHUNK_BYTES,
            "Expected bounded <= 64 KiB output chunks, got {max_chunk_len}"
        );
        assert!(
            total_lines > 1_000_000 && total_bytes > 100_000_000,
            "Expected full 85899_34592.ctbnbdl bundle to be described (got {total_lines} lines, {total_bytes} bytes)"
        );
        assert!(
            saw_dc203,
            "Expected Dc 203 character descriptions in 85899_34592.ctbnbdl output"
        );
        assert!(
            saw_dc618,
            "Expected End graph node definition (Dc 618) in 85899_34592.ctbnbdl output"
        );
        assert!(
            saw_dc1941,
            "Expected Section timestamp: node creation time (Dc 1941) in 85899_34592.ctbnbdl output"
        );
        assert!(
            saw_dc545,
            "Expected Section digest (Dc 545) in 85899_34592.ctbnbdl output"
        );
        assert!(
            last_nonempty_line
                .starts_with("1114316 : <Dc> End encapsulated binary data"),
            "Expected trailing End encapsulated binary data (Dc 204, closing trailing Dc 545 SHA-256 digest) at end of 85899_34592.ctbnbdl output, got: {last_nonempty_line}"
        );

        let dcsh_out = execute_cli_character_description(
            CharacterDescriptionArgs {
                input: Some("203".to_string()),
                from: Some(SupportedDcInputFormat::Dcsh),
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("character_description --from dcsh 203 must succeed")
        .unwrap();
        let dcsh_text = String::from_utf8(dcsh_out).unwrap();
        assert!(
            dcsh_text
                .starts_with("1114315 : <Dc> Begin encapsulated binary data"),
            "Unexpected output: {dcsh_text}"
        );

        // Verify mid-stream strict corruption past the 64 KiB peek window
        // propagates an Err chunk through ToolResult::Streaming rather than
        // silently succeeding.
        let mut mid_corrupt = Vec::from(CTBNBDL_MAGIC_V2);
        let mut valid_prefix = ctb_formats_dcstring::DcMstring::new();
        valid_prefix.push_str(&"A".repeat(STREAM_IO_CHUNK_BYTES * 2));
        mid_corrupt.extend_from_slice(valid_prefix.as_bytes());
        mid_corrupt.push(0xFF);

        let mut corrupt_res = run_cli_character_description(
            CharacterDescriptionArgs {
                file: Some(PathBuf::from("corrupt.ctbnbdl")),
                ..Default::default()
            },
            |_| Ok(Box::new(std::io::Cursor::new(mid_corrupt.clone()))),
        )
        .expect("initial header is valid so streaming starts");
        assert!(matches!(corrupt_res, ToolResult::Streaming { .. }));
        let mut saw_mid_stream_err = false;
        while let Some(item) = corrupt_res.next_chunk_blocking() {
            if item.is_err() {
                saw_mid_stream_err = true;
                break;
            }
        }
        assert!(
            saw_mid_stream_err,
            "Mid-stream strict corruption must propagate as an error chunk"
        );
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_strict_vs_permissive() {
        // Short Dc 65 (1114177 in dcal) maps to 'P' under canonicalization
        let input_dcal = "1114177".to_string();

        // Strict mode (default): should NOT canonicalize equivalent Dcs
        let strict_out = execute_cli_convert(
            ConvertArgs {
                input: Some(input_dcal.clone()),
                from: Some(SupportedDcInputFormat::Dcal),
                to: SupportedDcOutputFormat::Utf8,
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("convert in default strict mode must succeed")
        .unwrap();
        assert_eq!(String::from_utf8(strict_out).unwrap(), "\u{FFFD}");

        // Explicit --strict mode: should also NOT canonicalize
        let explicit_strict_out = execute_cli_convert(
            ConvertArgs {
                input: Some(input_dcal.clone()),
                from: Some(SupportedDcInputFormat::Dcal),
                to: SupportedDcOutputFormat::Utf8,
                strict: true,
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("convert in explicit strict mode must succeed")
        .unwrap();
        assert_eq!(String::from_utf8(explicit_strict_out).unwrap(), "\u{FFFD}");

        // Permissive mode (--permissive): canonicalizes equivalent Dcs to "P"
        let perm_out = execute_cli_convert(
            ConvertArgs {
                input: Some(input_dcal.clone()),
                from: Some(SupportedDcInputFormat::Dcal),
                to: SupportedDcOutputFormat::Utf8,
                permissive: true,
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("convert in permissive mode must succeed")
        .unwrap();
        assert_eq!(String::from_utf8(perm_out).unwrap(), "P");

        // Permissive mode with --normalize none: replaces unrepresentable Dcs with U+FFFD
        let perm_no_norm_out = execute_cli_convert(
            ConvertArgs {
                input: Some(input_dcal),
                from: Some(SupportedDcInputFormat::Dcal),
                to: SupportedDcOutputFormat::Utf8,
                permissive: true,
                normalize: Some(DcNormalizationMode::None),
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("convert in permissive mode with --normalize none must succeed")
        .unwrap();
        assert_eq!(String::from_utf8(perm_no_norm_out).unwrap(), "\u{FFFD}");

        // --normalize all on Dcal -> Dcal normalizes decomposed Unicode and deprecated Dcs
        let norm_all_out = execute_cli_convert(
            ConvertArgs {
                input: Some("99 97 102 101 769 1114169".to_string()),
                from: Some(SupportedDcInputFormat::Dcal),
                to: SupportedDcOutputFormat::Dcal,
                permissive: true,
                normalize: Some(DcNormalizationMode::All),
                ..Default::default()
            },
            |_| unreachable!(),
        )
        .expect("convert with --normalize all must succeed")
        .unwrap();
        assert_eq!(
            String::from_utf8(norm_all_out).unwrap(),
            "99 97 102 233 72 "
        );
    }

    #[crate::ctb_test]
    fn test_execute_cli_convert_with_unicode_to_short_dc_transform() {
        use clap::{Args, Command, FromArgMatches};

        for tr_arg in [
            "unicode_to_short_dc",
            "UnicodeToShortDc",
            "unicodetoshortdc",
            "f654",
        ] {
            let cmd = ConvertArgs::augment_args(Command::new("convert"));
            let matches = cmd
                .try_get_matches_from([
                    "convert",
                    "--from",
                    "ascii",
                    "--to",
                    "sems",
                    "--transform",
                    tr_arg,
                    "A",
                ])
                .expect("parse valid --transform");
            let parsed = ConvertArgs::from_arg_matches(&matches).unwrap();
            assert_eq!(
                parsed.transform,
                vec![SupportedDcTransformation::UnicodeToShortDc]
            );
            let out = execute_cli_convert(parsed, |_| unreachable!())
                .unwrap()
                .unwrap();
            assert_eq!(String::from_utf8(out).unwrap().trim(), "50");
        }
    }
}
