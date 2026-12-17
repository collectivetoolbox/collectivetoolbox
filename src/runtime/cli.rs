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

//! CLI argument parsing and execution dispatch for `ctoolbox run`.
//!
//! Loads any supported document or source format via [`crate::load_document`],
//! executes it through the `Dc 1936` execution kernel
//! (`[Dc 1938 <pin> [Dc 2608 <quoted_doc>]]`), constructs a drawable display
//! frame in the runtime (`std/runtime/runtime`), and renders that frame via
//! `ctb-renderer`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::path::{Path, PathBuf};

use ctb_formats_conversion::convert_bytes::format_supported_input_formats_table;
use ctb_formats_dcstring::{
    DcChar, DcMstr, DcMstring, SyntaxRuleResolver,
};
use ctb_formats_utilities::{
    CliAutoDocumentInputArgs, CliInputSourceArgs, CliOutputDestArgs,
};
use ctb_renderer::{
    RenderMode, RenderSettings, RenderTarget, render_dc_document_with_resolver,
};

use crate::{
    ExecutionContext, SystemSupervisorAdmission, load_document,
    prepare_display_frame_with_resolver,
};

/// Global static lazy help footer for `ctoolbox run`.
pub static RUN_AFTER_HELP: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| {
        let in_formats = format_supported_input_formats_table(
            "Supported document input formats (--from):",
        );
        format!(
            "{in_formats}\n\nExamples:\n  $ ctoolbox run -f hello-world.emd\n  $ ctoolbox run -f idiomatic-hello-world.ems\n  $ ctoolbox run --from dcsh \"256 258 260 262 264 263 57 86 93 93 96 261 259\"\n  $ ctoolbox run -f prog.sr3 --program-input \"world\""
        )
    });

/// CLI rendering target selector for `ctoolbox run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum RunTarget {
    /// Character-based plain-text UTF-8 output (`RenderTarget::Teletype`).
    #[default]
    #[value(name = "teletype")]
    Teletype,
    /// Video terminal with cursor control and escape sequences (not yet implemented).
    #[value(name = "videoterminal")]
    Videoterminal,
    /// Web-based HTML/CSS/JS output (not yet implemented).
    #[value(name = "web")]
    Web,
    /// Raster bitmap graphics output (not yet implemented).
    #[value(name = "raster")]
    Raster,
    /// Vector graphics output (not yet implemented).
    #[value(name = "vector")]
    Vector,
    /// Print-ready output (not yet implemented).
    #[value(name = "print")]
    Print,
}

impl From<RunTarget> for RenderTarget {
    fn from(value: RunTarget) -> Self {
        match value {
            RunTarget::Teletype => Self::Teletype,
            RunTarget::Videoterminal => Self::Videoterminal,
            RunTarget::Web => Self::Web,
            RunTarget::Raster => Self::Raster,
            RunTarget::Vector => Self::Vector,
            RunTarget::Print => Self::Print,
        }
    }
}

/// CLI arguments for `ctoolbox run`.
#[derive(clap::Args, Debug, Clone, PartialEq, Eq, Default)]
pub struct RunArgs {
    /// Standard document input arguments (positional/file input, `--from`, `--permissive`).
    #[command(flatten)]
    pub document_in: CliAutoDocumentInputArgs,

    /// Parse input document in strict mode.
    #[arg(long = "strict", conflicts_with = "permissive")]
    pub strict: bool,

    /// Standard output destination arguments (`-o`/`--output`, `-F`/`--force`).
    #[command(flatten)]
    pub output_dest: CliOutputDestArgs,

    /// Optional UTF-8 payload passed to the executed program's input mailbox.
    #[arg(long = "program-input")]
    pub program_input: Option<String>,

    /// Optional file path containing raw input bytes for the executed program's input mailbox.
    #[arg(long = "program-input-file", conflicts_with = "program_input")]
    pub program_input_file: Option<PathBuf>,

    /// Rendering target (`teletype` plain-text UTF-8 output by default).
    #[arg(long = "target", value_enum, default_value_t = RunTarget::Teletype)]
    pub target: RunTarget,
}

impl RunArgs {
    /// Returns a reference to the underlying [`CliInputSourceArgs`].
    #[must_use]
    pub fn input_source(&self) -> &CliInputSourceArgs {
        &self.document_in.source
    }

    /// Returns a reference to the underlying [`CliOutputDestArgs`].
    #[must_use]
    pub fn output_dest(&self) -> &CliOutputDestArgs {
        &self.output_dest
    }
}

fn emit_format_log(log: &ctb_formats_utilities::FormatLog) {
    log.auto_log();
    if log.has_errors() {
        eprintln!("{}", log.format_errors().trim_end());
    }
    if log.has_warnings() {
        eprintln!("{}", log.format_warnings().trim_end());
    }
}

/// Executes an already-loaded [`DcMstr`] document through the `Dc 1936` execution
/// kernel, constructs its drawable display frame in the runtime, and renders it
/// with `settings`.
///
/// # Errors
/// Returns an error if compilation, execution, resource limits, display-frame
/// construction, or rendering fail.
pub fn run_dc_document_to_rendered_bytes(
    ordinary_doc: &DcMstr,
    program_input: &DcMstr,
    settings: &RenderSettings,
) -> Result<Vec<u8>> {
    ctb_wasm_substitutes::ensure_registered();
    let default_resolver =
        ctb_formats_dcstring::syntax::default_syntax_resolver();
    let adm = SystemSupervisorAdmission::admit_cli_execution_kernel()?;
    let mut ctx =
        ExecutionContext::new(false).with_system_supervisor_admission(adm);
    let trace = ctx.execute_dc_document_default_with_trace(
        ordinary_doc,
        program_input,
        default_resolver.as_ref(),
    )?;
    ensure!(
        !trace.result.broke_out_early,
        "Dc document execution terminated early due to resource or permission denial: {:?}",
        trace.events
    );

    let mut combined_output = DcMstring::new();
    for frame in &trace.result.frames {
        for chunk in frame.chunks() {
            combined_output.push_chunk(&chunk)?;
        }
    }
    for chunk in trace.result.output.chunks() {
        combined_output.push_chunk(&chunk)?;
    }

    let opt_pin = SystemSupervisorAdmission::scan_first_pin_description(
        ordinary_doc,
        default_resolver.as_ref(),
    )?;
    let pinned_holder = if let Some((_, pin_id)) = opt_pin {
        Some(
            ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                pin_id,
            )?,
        )
    } else {
        None
    };
    let render_resolver: &dyn SyntaxRuleResolver =
        if let Some(ref pinned) = pinned_holder {
            pinned.as_ref()
        } else {
            default_resolver.as_ref()
        };

    let display_frame =
        prepare_display_frame_with_resolver(&combined_output, render_resolver)?;
    render_dc_document_with_resolver(&display_frame, settings, render_resolver)
}

/// Executes the `ctoolbox run` CLI subcommand.
///
/// Returns `Ok(Some(bytes))` when output should be written to stdout, or
/// `Ok(None)` when output was written directly to `-o`/`--output`.
///
/// # Errors
/// Returns an error if reading inputs, loading the document, executing via
/// `Dc 1936`, constructing the display frame, rendering, or writing output
/// fails.
pub fn execute_cli_run<FRead>(
    args: RunArgs,
    read_data: FRead,
) -> Result<Option<Vec<u8>>>
where
    FRead: Fn(&Path) -> Result<Vec<u8>>,
{
    let input_bytes = args.document_in.read_bytes(&read_data)?;
    let filename_hint =
        args.document_in.source.file.as_deref().and_then(|p| {
            if p == Path::new("-") {
                None
            } else {
                p.file_name().and_then(|n| n.to_str())
            }
        });
    let permissive = args.document_in.permissive && !args.strict;
    let loaded = load_document(
        &input_bytes,
        filename_hint,
        args.document_in.from,
        permissive,
    )?;
    emit_format_log(&loaded.log);

    let mut program_input_doc = DcMstring::new();
    if let Some(ref prog_in_str) = args.program_input {
        for ch in prog_in_str.chars() {
            program_input_doc.push_char(DcChar::from(ch));
        }
    } else if let Some(ref prog_in_path) = args.program_input_file {
        let raw_in = read_data(prog_in_path)?;
        let (parsed_in, in_log) =
            ctb_formats_dcstring::utf8::utf8_to_dcmstring_with_options(
                &raw_in,
                !args.strict,
            )?;
        emit_format_log(&in_log);
        program_input_doc = parsed_in;
    }

    let render_settings = RenderSettings {
        mode: RenderMode::Immediate,
        target: RenderTarget::from(args.target),
    };
    let rendered = run_dc_document_to_rendered_bytes(
        &loaded.document,
        &program_input_doc,
        &render_settings,
    )?;
    args.output_dest.write_or_stdout(rendered)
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
    use ctb_formats_conversion::convert_api::SupportedDcInputFormat;

    fn workspace_fixture_path(rel: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel)
    }

    fn run_args_from_str(
        src: &str,
        from: SupportedDcInputFormat,
    ) -> RunArgs {
        RunArgs {
            document_in: CliAutoDocumentInputArgs {
                source: CliInputSourceArgs {
                    input: Some(src.to_string()),
                    file: None,
                },
                from: Some(from),
                permissive: false,
            },
            ..Default::default()
        }
    }

    fn run_args_from_file(path: PathBuf) -> RunArgs {
        RunArgs {
            document_in: CliAutoDocumentInputArgs {
                source: CliInputSourceArgs {
                    input: None,
                    file: Some(path),
                },
                from: None,
                permissive: false,
            },
            ..Default::default()
        }
    }

    #[crate::ctb_test]
    fn runs_hello_world_emd_and_ems_fixtures_to_teletype_utf8() -> Result<()> {
        let emd_path = workspace_fixture_path(
            "src/formats/dct_el/fixtures/examples/example-documents/hello-world/hello-world.emd",
        );
        let out_emd =
            execute_cli_run(run_args_from_file(emd_path), |p| {
                Ok(std::fs::read(p)?)
            })?
            .unwrap();
        assert_eq!(String::from_utf8(out_emd)?, "Hello, World!\n");

        let idiom_emd_path = workspace_fixture_path(
            "src/formats/dct_el/fixtures/examples/example-documents/hello-world/idiomatic-hello-world.emd",
        );
        let out_idiom_emd =
            execute_cli_run(run_args_from_file(idiom_emd_path), |p| {
                Ok(std::fs::read(p)?)
            })?
            .unwrap();
        assert_eq!(String::from_utf8(out_idiom_emd)?, "Hello, World!\n\n");

        let idiom_ems_path = workspace_fixture_path(
            "src/formats/dct_el/fixtures/examples/example-documents/hello-world/idiomatic-hello-world.ems",
        );
        let out_idiom_ems =
            execute_cli_run(run_args_from_file(idiom_ems_path), |p| {
                Ok(std::fs::read(p)?)
            })?
            .unwrap();
        assert_eq!(String::from_utf8(out_idiom_ems)?, "Hello, World!\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn runs_lexical_scope_assignment_and_equiv_rep_dc_document() -> Result<()> {
        let dcsh = concat!(
            "235 ",
            "270 u67 u72 u65 u65 u74 271 269 260 262 264 263 u4f u75 u74 u65 u72 261 ",
            "541 ",
            "270 u67 u72 u65 u65 u74 271 269 397 310 275 260 262 264 263 u49 u6e u6e u65 u72 261 312 6 f199 128 7 311 ",
            "256 258 540 270 u67 u72 u65 u65 u74 271 259 ",
            "542 ",
            "256 258 540 270 u67 u72 u65 u65 u74 271 259 ",
            "2239 u4f u4b u0a ",
            "236"
        );
        let out = execute_cli_run(
            run_args_from_str(dcsh, SupportedDcInputFormat::Dcsh),
            |_| Ok(Vec::new()),
        )?
        .unwrap();
        assert_eq!(String::from_utf8(out)?, "Inner\nOuter\nOK\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn runs_historical_dc_641_pinned_lang_say_document() -> Result<()> {
        let dcsh = concat!(
            "641 l8589958834 ",
            "235 ",
            "256 258 260 262 264 263 57 90 19 261 259 ",
            "255 u4f u4b u0a ",
            "236"
        );
        let out = execute_cli_run(
            run_args_from_str(dcsh, SupportedDcInputFormat::Dcsh),
            |_| Ok(Vec::new()),
        )?
        .unwrap();
        assert_eq!(String::from_utf8(out)?, "Hi!\nOK\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn runs_stager3_stagel3_and_wat_programs() -> Result<()> {
        let sr3_src = concat!(
            "ns app/cli_hello.\n",
            "pub v/l/u8/step l/u8/input\n",
            "    concat concat b\"Hello, \" /input } b\"!/n\".\n",
        );
        let mut sr3_args =
            run_args_from_str(sr3_src, SupportedDcInputFormat::StageR3);
        sr3_args.program_input = Some("CLI".to_string());
        let out_sr3 = execute_cli_run(sr3_args, |_| Ok(Vec::new()))?.unwrap();
        assert_eq!(String::from_utf8(out_sr3)?, "Hello, CLI!\n");

        let sl3_src =
            "v/l/u8/step l/u8/input :: concat b\"sl3:\" concat /input b\"/n\".\n";
        let mut sl3_args =
            run_args_from_str(sl3_src, SupportedDcInputFormat::StageL3);
        sl3_args.program_input = Some("ok".to_string());
        let out_sl3 = execute_cli_run(sl3_args, |_| Ok(Vec::new()))?.unwrap();
        assert_eq!(String::from_utf8(out_sl3)?, "sl3:ok\n");

        // DcTF-encoded `.em3` with `@shorthand@` in module path and identifier
        let em3_src = concat!(
            "ns app/@256@hello.\n",
            "fn helper@u20@msg(u8[] $in@256@bytes): u8[] {\n",
            "    return concat(b\"em3:\", concat($in@256@bytes, b\"\\n\"));\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    return helper@u20@msg($input);\n",
            "}\n",
        );
        let mut em3_args =
            run_args_from_str(em3_src, SupportedDcInputFormat::Em3);
        em3_args.program_input = Some("dctf".to_string());
        let out_em3 = execute_cli_run(em3_args, |_| Ok(Vec::new()))?.unwrap();
        assert_eq!(String::from_utf8(out_em3)?, "em3:dctf\n");

        let wat_src =
            r#"(module (func (export "main") (result i32) (i32.const 0)))"#;
        let loaded_wat =
            load_document(wat_src.as_bytes(), Some("prog.wat"), None, false)?;
        assert_eq!(
            loaded_wat.detected_format,
            ctb_utilities::FormatId::WebAssemblyText
        );

        let loaded_win1252 = load_document(
            b"\x80100 caf\xe9",
            Some("price.win1252"),
            None,
            false,
        )?;
        assert_eq!(
            loaded_win1252.detected_format,
            ctb_utilities::FormatId::Win1252
        );
        assert_eq!(loaded_win1252.document.to_string(), "\u{20ac}100 caf\u{00e9}");

        let loaded_safe_ascii = load_document(
            b"A\r\nB\n",
            None,
            Some(SupportedDcInputFormat::AsciiSafeSubset),
            false,
        )?;
        assert_eq!(
            loaded_safe_ascii.detected_format,
            ctb_utilities::FormatId::AsciiSafeSubset
        );
        assert_eq!(loaded_safe_ascii.document.to_string(), "A\nB\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn runtime_display_frame_lowers_semantic_dcs_tabs_newlines_and_mixed_metadata()
    -> Result<()> {
        let default_res =
            ctb_formats_dcstring::syntax::default_syntax_resolver();
        let teletype = RenderSettings {
            mode: RenderMode::Immediate,
            target: RenderTarget::Teletype,
        };

        // 1. Semantic short Dcs + tab (`\t` -> 4 spaces) + newline (`Dc 120` -> `U+0085` -> `\n`)
        let mut sem_doc = DcMstring::new();
        for id in [57u32, 90, 117, 19, 120] {
            sem_doc.push_char(DcChar::from_short(id));
        }
        let frame = prepare_display_frame_with_resolver(
            &sem_doc,
            default_res.as_ref(),
        )?;
        let rendered = render_dc_document_with_resolver(
            &frame,
            &teletype,
            default_res.as_ref(),
        )?;
        assert_eq!(String::from_utf8(rendered)?, "Hi    !\n");

        // 2. Styling stripped, error record formatted, unmappable Dc -> U+FFFD, binary -> placeholder
        let mut styled = DcMstring::new();
        styled.push_char(DcChar::from_short(286));
        styled.push_char(DcChar::from_short(304));
        styled.push_char(DcChar::from_short(288));
        styled.push_str("Hi");
        styled.push_char(DcChar::from_short(305));
        styled.push_char(DcChar::from_short(287));
        styled.push_char(DcChar::from('\n'));
        styled.push_char(DcChar::from_short(552));
        styled.push_str("bad");
        styled.push_char(DcChar::from_short(553));
        styled.push_char(DcChar::from_short(255));
        styled.push_char(DcChar::from_short(256));
        styled.push_binary(&[0xAB, 0xCD]);
        let styled_frame = prepare_display_frame_with_resolver(
            &styled,
            default_res.as_ref(),
        )?;
        let styled_bytes = render_dc_document_with_resolver(
            &styled_frame,
            &teletype,
            default_res.as_ref(),
        )?;
        assert_eq!(
            String::from_utf8(styled_bytes)?,
            "Hi\n[error: bad]\n\u{FFFD}[binary data: 2 bytes]"
        );

        // 3. Mixed semantic statements (`Dc 617..Dc 618` + `Dc 586` triple) omitted alongside content
        let mut mixed = DcMstring::new();
        mixed.push_char(DcChar::from_short(617));
        mixed.push_char(DcChar::from_u128(8_589_934_593));
        mixed.push_str("hidden");
        mixed.push_char(DcChar::from_short(618));
        mixed.push_char(DcChar::from_short(586));
        mixed.push_char(DcChar::from_short(615));
        mixed.push_char(DcChar::from_short(280));
        mixed.push_str("Visible");
        let mixed_frame = prepare_display_frame_with_resolver(
            &mixed,
            default_res.as_ref(),
        )?;
        let mixed_bytes = render_dc_document_with_resolver(
            &mixed_frame,
            &teletype,
            default_res.as_ref(),
        )?;
        assert_eq!(String::from_utf8(mixed_bytes)?, "Visible");

        // 4. Historical `Dc 641` pinned document (`l8589958834`) lowers cleanly in runtime
        let pin = 8_589_958_834u128;
        let hist_res =
            ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(pin)?;
        let hist_doc = load_document(
            b"641 l8589958834 57 86 120",
            None,
            Some(SupportedDcInputFormat::Dcsh),
            false,
        )?
        .document;
        let hist_frame = prepare_display_frame_with_resolver(
            &hist_doc,
            hist_res.as_ref(),
        )?;
        let hist_bytes = render_dc_document_with_resolver(
            &hist_frame,
            &teletype,
            hist_res.as_ref(),
        )?;
        assert_eq!(String::from_utf8(hist_bytes)?, "He\n");
        Ok(())
    }

    #[crate::ctb_test]
    fn rejects_unimplemented_videoterminal_target() {
        let mut args =
            run_args_from_str("Hello", SupportedDcInputFormat::Utf8);
        args.target = RunTarget::Videoterminal;
        let err = execute_cli_run(args, |_| Ok(Vec::new())).unwrap_err();
        assert!(err.to_string().contains("Videoterminal"));
    }
}
