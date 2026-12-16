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

//! `ctb convert` CLI argument structure and format-conversion command execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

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
