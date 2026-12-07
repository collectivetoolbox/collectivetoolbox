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

//! Subcommand definitions and argument routing for the CLI.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

// Any nontrivial logic should go in the associated crate, rather than this file and crate.
// This module and crate should be as small as possible, with any logic related to parsing and dispatching of commands implemented in the respective crates relevant to the functionality.

use anyhow::{Result, anyhow};
use clap::Subcommand;
use ctb_formats_stagel::convert::run_stagel_bootstrap_convert;
use ctb_utilities::json::maybe_value::MaybeOption;
use std::path::PathBuf;

use crate::utilities::{
    get_this_executable, spawn_detached, upgrade_in_place,
    wait_for_ctoolbox_exit_and_clean_up,
};
use crate::{StringInput, generate_help_bytes};
pub use ctb_formats_internetarchive::cli::IACommand;
use ctb_formats_math::cli::{BaseArgs, run_base_convert, run_base2base};

/// Return true if this is a command that can be run without booting.
pub fn is_lightweight_command(command: &str) -> bool {
    matches!(
        command,
        "adduser"
            | "validate-docker-image"
            | "csc"
            | "archive"
            | "csc-archive"
            | "csc-verify"
            | "cscv"
            | "csc-diff"
            | "fsindex"
            | "fsearch"
            | "csum"
            | "compress"
            | "decompress"
            | "file"
            | "detect"
            | "file-detect"
            | "base2base"
            | "hex2dec"
            | "dec2hex"
            | "hexfmt"
            | "hex2bin"
            | "bin2hex"
            | "ctb-asset-bundle-extract"
            | "js-lint"
            | "js-test"
            | "gdb_instructions_generate"
            | "ia"
            | "pan2csv"
            | "pan2macro"
            | "pan2procedures"
            | "panmacro2ast"
            | "stagel-bootstrap-parse"
            | "stagel-bootstrap-convert"
            | "pan2parsejson"
            | "file2metadatajson"
            | "metadatajson2file"
            | "pdf2txt"
            | "pdf2json"
            | "pdf2md"
            | "warcat"
            | "help"
            | "ctb-dev-sign"
            | "ctb-dev-gz-sha256"
            | "ctb-dev-key-create"
            | "ctb-dev-release-check"
            | "ctb-dev-release-expire"
            | "install"
            | "make-offline-installer"
            | "ts-check"
            | "update"
            | "uninstall"
            | "ctb-upgrade-canary"
            | "jq"
            | "json-escape"
            | "dceutils_php_to_csv"
            | "x86-instruction-sets"
            | "range_gen"
            | "range-gen"
            | "hexdump"
            | "hd"
            | "xxd"
            | "short-dc"
            | "short_dc"
            | "shortdc"
            | "gid"
            | "graph-id"
            | "graph_id"
            | "explain-ctbnodes"
            | "character_description"
            | "character-description"
            | "chardesc"
            | "convert"
            | "run"
    )
}

macro_rules! note_continuous_hex {
    () => {
        "Continuous Hex vs. Byte Streams:\n  Continuous hex strings (e.g. \"deadbeef\") are parsed as a single large scalar\n  integer (3735928559). Pass `--bytes` to chunk them into individual byte values (0..=255)."
    };
}

macro_rules! note_stdin {
    () => {
        "Note on Stdin:\n  This command expects arguments and does not read standard input (stdin)."
    };
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Start the Web UI HTTP/HTTPS server
    #[command(name = "webui")]
    Webui,
    /// Register a new non-administrator local user
    #[command(name = "adduser")]
    AddUser {
        /// Username for the new non-administrator account
        username: String,
        /// Read password from stdin even if running interactively
        #[arg(long = "password-stdin")]
        password_stdin: bool,
    },
    /// Wait for the provided PID to shutdown, then clean up
    #[command(name = "waitshutdown")]
    WaitShutdown {
        /// Process ID to wait for
        #[arg(long)]
        pid: u32,
    },
    /// Wait for the provided PID to shutdown, then start ctoolbox with the
    /// given port
    #[command(name = "waitrestart")]
    WaitRestart {
        /// Process ID to wait for
        #[arg(long)]
        pid: u32,
        /// Port to pass to the new ctoolbox instance
        #[arg(long)]
        port: u16,
        /// Restart in Web UI server mode (`ctoolbox webui`)
        #[arg(long)]
        webui: bool,
    },
    /// Wait for the provided PID to shutdown, then upgrade the ctoolbox
    /// instance in place, then restart it. (Will need to copy the executable
    /// before upgrading it probably because Windows locks running executables.)
    #[command(name = "waitupgrade")]
    WaitUpgrade {
        /// Process ID to wait for
        #[arg(long)]
        pid: u32,
        /// Path to the temporary file holding the new ctoolbox executable
        #[arg(long)]
        temp_path: PathBuf,
        /// Path to the installed ctoolbox executable
        #[arg(long)]
        target_path: PathBuf,
        /// Port to pass to the new ctoolbox instance
        #[arg(long)]
        port: u16,
        /// Restart in Web UI server mode (`ctoolbox webui`)
        #[arg(long)]
        webui: bool,
    },
    /// Convert delimited numbers between positional radix numeral systems
    /// (bases 1..=36, or up to 64 with `--output-alphabet base64_standard`).
    ///
    /// NOTE: This performs mathematical place-value conversion on numbers,
    /// not raw binary data armoring. For file or byte stream encoding, see
    /// `bin2hex` and `hex2bin`. See also `hexdump`.
    ///
    /// NOTE: This command expects arguments and does not read standard input.
    #[command(
        name = "base2base",
        after_help = concat!(
            "Examples:\n  $ ctoolbox base2base 10 16 \"255 16 10\"\n  ff 10 a\n\n  $ ctoolbox base2base 10 16 255 16 10\n  ff 10 a\n\n  $ ctoolbox base2base 2 10 \"1101 1010\"\n  13 10\n\n  $ ctoolbox base2base 16 2 --prefix \"0b\" 1f 2a\n  0b11111 0b101010\n\n  $ ctoolbox base2base 10 16 --bytes 255 128\n  ff 80\n\n  $ ctoolbox base2base 10 64 \"0 1 63 64 255\" --output-alphabet base64_standard\n  A B / BA D/\n\nNote on Base 64 vs. Data Armor:\n  This command converts numbers in a mathematical base-64 radix (e.g. 255 -> D/).\n  To encode raw binary files or octet streams using RFC 4648 Base64 (where 0xFF -> /w==),\n  use a data armoring tool.\n\n",
            note_continuous_hex!(),
            "\n\n",
            note_stdin!()
        )
    )]
    Base2Base {
        /// All positional arguments for custom parsing
        #[arg(required = true)]
        args: Vec<String>,
        #[command(flatten)]
        base_args: BaseArgs,
    },
    /// Convert from hexadecimal to decimal.
    ///
    /// NOTE: Continuous hex strings (e.g. "deadbeef") are parsed as a single
    /// large scalar integer (3735928559). Pass `--bytes` to chunk into byte
    /// values (222 173 190 239).
    ///
    /// NOTE: This command expects arguments and does not read standard input.
    #[command(
        name = "hex2dec",
        after_help = concat!(
            "Examples:\n  $ ctoolbox hex2dec 1A 2B 3C\n  26 43 60\n\n  $ ctoolbox hex2dec \"0x1A 0x2B\"\n  26 43\n\n  $ ctoolbox hex2dec -s \", \" FF 80 00\n  255, 128, 0\n\n  $ ctoolbox hex2dec deadbeef\n  3735928559\n\n  $ ctoolbox hex2dec --bytes deadbeef\n  222 173 190 239\n\n",
            note_continuous_hex!(),
            "\n\n",
            note_stdin!()
        )
    )]
    Hex2Dec {
        #[command(flatten)]
        string_input: StringInput,
        #[command(flatten)]
        base_args: BaseArgs,
    },
    /// Convert from decimal to hexadecimal.
    ///
    /// NOTE: This command expects arguments and does not read standard input.
    #[command(
        name = "dec2hex",
        after_help = concat!(
            "Examples:\n  $ ctoolbox dec2hex 255 128 64\n  ff 80 40\n\n  $ ctoolbox dec2hex --prefix \"0x\" 10 20 30\n  0xa 0x14 0x1e\n\n  $ ctoolbox dec2hex --bytes 255 16\n  ff 10\n\n",
            note_continuous_hex!(),
            "\n\n",
            note_stdin!()
        )
    )]
    Dec2Hex {
        #[command(flatten)]
        string_input: StringInput,
        #[command(flatten)]
        base_args: BaseArgs,
    },
    /// Reformat hexadecimal number strings (delimiters, prefixes, case, padding).
    ///
    /// NOTE: This formats lists of hexadecimal numbers (not hexdump outputs with
    /// line offsets or ASCII sidebars). For generating or formatting actual
    /// hexdumps, see `hexdump` (or `hd` / `xxd`).
    ///
    /// NOTE: Continuous hex strings (e.g. "1a2b3c4d") are treated as a single
    /// number unless `--bytes` or `--limit` is passed.
    ///
    /// NOTE: This command expects arguments and does not read standard input.
    #[command(
        name = "hexfmt",
        after_help = concat!(
            "Examples:\n  $ ctoolbox hexfmt 1a 2b 3c 4d\n  1a 2b 3c 4d\n\n  $ ctoolbox hexfmt -s \", \" 1a 2b 3c 4d\n  1a, 2b, 3c, 4d\n\n  $ ctoolbox hexfmt --prefix \"0x\" 1a 2b\n  0x1a 0x2b\n\n  $ ctoolbox hexfmt --bytes \"deadbeef\"\n  de ad be ef\n\nNote on Hexdumps vs. Number Formatting:\n  This tool reformats hexadecimal numbers. To inspect or format raw binary\n  data or files as hexdumps, use `ctoolbox hexdump` (or `xxd`).\n\n",
            note_stdin!()
        )
    )]
    Hexfmt {
        #[command(flatten)]
        string_input: StringInput,
        #[command(flatten)]
        base_args: BaseArgs,
    },
    /// Convert a hexadecimal string to binary data
    #[command(
        name = "hex2bin",
        after_help = "Examples:\n  $ ctoolbox hex2bin \"48656c6c6f\"\n  Hello\n\n  $ echo \"48 65 6c 6c 6f\" | ctoolbox hex2bin\n  Hello\n\n  $ ctoolbox hex2bin -f file.hex -o file.bin\n  $ ctoolbox hex2bin \"48656c6c6f\" > output.bin"
    )]
    Hex2Bin(ctb_formats_hexdump::cli::Hex2BinArgs),
    /// Convert binary data to a hexadecimal string or hex dump
    #[command(
        name = "bin2hex",
        after_help = "Examples:\n  $ ctoolbox bin2hex \"Hello\"\n  48656c6c6f\n\n  $ echo -n \"Hello\" | ctoolbox bin2hex\n  48656c6c6f\n\n  $ cat file.exe | ctoolbox bin2hex\n  4d5a...\n\n  $ ctoolbox bin2hex -f file.bin -o file.hex\n  $ ctoolbox bin2hex --hd -f file.bin\n  $ ctoolbox bin2hex --hf \"Hello\"\n  $ ctoolbox bin2hex --xxd \"Hello\""
    )]
    Bin2Hex(ctb_formats_hexdump::cli::Bin2HexArgs),
    /// Format binary data as a hex dump (fancy by default, or --plain / --xxd)
    #[command(
        name = "hexdump",
        alias = "hd",
        after_help = "Examples:\n  $ ctoolbox hexdump \"Hello\"\n  $ ctoolbox hd -f file.bin\n  $ ctoolbox hexdump --plain \"Hello\"\n  $ ctoolbox hexdump --xxd \"Hello\""
    )]
    Hexdump(ctb_formats_hexdump::cli::HexDumpArgs),
    /// Format binary data as an xxd hex dump
    #[command(
        name = "xxd",
        after_help = "Examples:\n  $ ctoolbox xxd \"Hello\"\n  $ echo -n \"Hello\" | ctoolbox xxd\n  $ ctoolbox xxd -f file.bin -o file.hex\n  $ ctoolbox xxd --plain \"Hello\"\n  $ ctoolbox xxd --fancy \"Hello\""
    )]
    Xxd(ctb_formats_hexdump::cli::XxdArgs),
    /// Convert Document Character (Dc) shorthand to Global Graph ID or show metadata
    #[command(
        name = "short-dc",
        alias = "short_dc",
        alias = "shortdc",
        after_help = "Examples:\n  $ ctoolbox short-dc 296\n  1114408\n\n  $ ctoolbox short-dc f80\n  2228304\n\n  $ ctoolbox short-dc -i 296"
    )]
    ShortDc(ctb_formats_dcstring::cli_identifiers::ShortDcArgs),
    /// Convert Global Graph ID to short representation or show full metadata
    #[command(
        name = "gid",
        alias = "graph-id",
        alias = "graph_id",
        after_help = "Examples:\n  $ ctoolbox gid --s 1114408\n  dc:296\n\n  $ ctoolbox gid -i 1114408"
    )]
    Gid(ctb_formats_dcstring::cli_identifiers::GidArgs),
    /// Render a .ctbnodes ledger file with synthesized human-readable explanation comments
    #[command(name = "explain-ctbnodes")]
    ExplainCtbnodes(ctb_formats_dcstring::cli_identifiers::ExplainCtbnodesArgs),
    /// Generate a range of numbers in various bases
    #[command(
        name = "range_gen",
        alias = "range-gen",
        after_help = "Examples:\n  $ ctoolbox range_gen 1 10\n  1\n  2\n  3\n  4\n  5\n  6\n  7\n  8\n  9\n  10\n\n  $ ctoolbox range_gen -s 2 1 10\n  1\n  3\n  5\n  7\n  9\n\n  $ ctoolbox range_gen -b 16 -t -S, 18D0C 18D12\n  18D0C,18D0D,18D0E,18D0F,18D10,18D11,18D12,\n\n  $ ctoolbox range_gen -b hex 0x00 0x10\n  00\n  01\n  02\n  03\n  04\n  05\n  06\n  07\n  08\n  09\n  0A\n  0B\n  0C\n  0D\n  0E\n  0F\n  10"
    )]
    RangeGen(ctb_formats_math::range_generator::RangeGenArgs),
    /// Describe Unicode characters, Dcs, and Graph IDs with annotations, aliases, and meanings. This feature may be changed or simplified in future.
    #[command(
        name = "character_description",
        alias = "character-description",
        alias = "chardesc"
    )]
    CharacterDescription(ctb_formats_conversion::cli::CharacterDescriptionArgs),
    /// Convert documents or text between supported formats
    #[command(name = "convert")]
    Convert(ctb_formats_conversion::cli::ConvertArgs),
    /// Generate GDB instructions from symbols
    #[command(name = "gdb_instructions_generate")]
    GdbInstructionsGenerate {},
    /// Analyze an x86/x64 object or archive file and list CPU instruction set features
    #[command(name = "x86-instruction-sets")]
    X86InstructionSets {
        /// Path to the object or archive file
        path: PathBuf,
    },
    /// Internet Archive utilities.
    #[command(name = "ia")]
    IA {
        #[command(subcommand)]
        command: IACommand,
    },
    /// Convert a .pan file to CSV format (writes to stdout)
    #[command(name = "pan2csv")]
    Pan2Csv {
        /// Format data using Panorama output patterns (also strips subsequent lines of text fields by default)
        #[arg(long, short = 'p')]
        patterns: bool,
        /// When formatting with patterns, keep full multiline text strings instead of truncating at first newline
        #[arg(long = "keep-multiline")]
        keep_multiline: bool,
        /// Include CSV header row with field names (default: true)
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        header: bool,
        /// Do not include CSV header row (alias for --header=false)
        #[arg(long = "no-header")]
        no_header: bool,
        /// Export delimiter / format: commas (default), tabs, tabs-no-quotes, wordperfect
        #[arg(long, short = 'd', default_value = "commas")]
        delimiter: String,
        /// Output character encoding (utf8, mac, windows)
        #[arg(long, default_value = "utf8")]
        encoding: String,
        /// Line terminator: crlf (\r\n) or lf (\n)
        #[arg(long)]
        crlf: bool,
        /// Replicate export inconsistencies and legacy double-encoding behavior
        #[arg(long = "replicate-double-encoding")]
        replicate_double_encoding: bool,
        /// Run the startup procedure (.Initialize) before exporting CSV
        #[arg(long = "run-startup-procedure")]
        run_startup_procedure: bool,
        /// Input PAN file path
        pan_file: PathBuf,
    },
    /// Parse a StageL file to token output
    #[command(name = "stagel-bootstrap-parse")]
    StagelBootstrapParse {
        /// Input StageL file path
        input_file: PathBuf,
    },
    /// Translate a StageL file using the bootstrap compiler
    #[command(name = "stagel-bootstrap-convert")]
    StagelBootstrapConvert {
        /// Optional cache directory (if specified, enables caching)
        #[arg(long)]
        cache_dir: Option<PathBuf>,
        /// Disable debug build
        #[arg(long)]
        no_debug: bool,
        /// Disable runtime type checks
        #[arg(long)]
        no_runtime_type_checks: bool,
        /// Input StageL file path
        input_file: PathBuf,
        /// Target language (js or bash)
        target_lang: String,
    },
    /// Convert a .pan file to JSON of parse (writes to stdout)
    #[command(name = "pan2parsejson")]
    Pan2ParseJson {
        /// Input PAN file path
        pan_file: PathBuf,
    },
    /// Extract a macro/procedure from a .pan file (writes to stdout)
    #[command(name = "pan2macro")]
    Pan2Macro {
        /// Output character encoding (mac, windows, utf8)
        #[arg(long, default_value = "windows")]
        encoding: String,
        /// Input PAN file path
        pan_file: PathBuf,
        /// Name of the macro/procedure to extract
        macro_name: String,
    },
    /// Export procedures from a .pan file into a directory of individual procedure files
    #[command(name = "pan2procedures")]
    Pan2Procedures {
        /// Optional output directory (defaults to <`pan_stem`>_procedures)
        #[arg(long, short = 'o')]
        output_dir: Option<PathBuf>,
        /// Optional procedure file extension (e.g. "estes", defaults to no extension)
        #[arg(long, short = 'e')]
        extension: Option<String>,
        /// Output character encoding (utf8, mac, windows)
        #[arg(long, default_value = "utf8")]
        encoding: String,
        /// Input PAN file path
        pan_file: PathBuf,
    },
    /// Parse a macro/procedure into AST JSON from a macro code file (or whole .pan database if `macro_name` is provided) and write to stdout
    #[command(name = "panmacro2ast")]
    PanMacro2Ast {
        /// Input character encoding (utf-8, macroman, win-1252 / windows)
        #[arg(
            long = "input-encoding",
            short = 'i',
            default_value = "macroman"
        )]
        input_encoding: String,
        /// Output character encoding (utf-8, macroman, win-1252 / windows)
        #[arg(long = "output-encoding", short = 'o', default_value = "utf-8")]
        output_encoding: String,
        /// Input file path (macro code file, or PAN database file if `macro_name` is given, or - for stdin)
        input_file: PathBuf,
        /// Optional name of the macro/procedure (if provided, `input_file` is parsed as a whole .pan database)
        macro_name: Option<String>,
    },
    /// Convert a PDF file to text output. Not yet implemented.
    #[command(name = "pdf2txt")]
    Pdf2Txt {
        /// Input PDF file path (or - for stdin)
        pdf_file: PathBuf,
    },
    /// Convert a PDF file to JSON output. Not yet implemented.
    #[command(name = "pdf2json")]
    Pdf2Json {
        /// Input PDF file path (or - for stdin)
        pdf_file: PathBuf,
    },
    /// Convert a PDF file to Markdown output. Not yet implemented.
    #[command(name = "pdf2md")]
    Pdf2Md {
        /// Input PDF file path (or - for stdin)
        pdf_file: PathBuf,
    },
    /// Read a file and export comprehensive metadata from io/file to JSON
    #[command(name = "file2metadatajson")]
    File2MetadataJson {
        /// Include file body content (base64-encoded) in JSON
        #[arg(long)]
        body: bool,

        /// Omit extended attributes, resource forks, and alternate streams
        #[arg(long)]
        no_streams: bool,

        /// Input file path to inspect
        file: PathBuf,
    },
    /// Read file metadata JSON and rematerialize the file to the given path
    #[command(name = "metadatajson2file")]
    MetadataJson2File {
        /// Overwrite existing destination file or directory metadata
        #[arg(long)]
        overwrite: bool,

        /// Permit creating special files (FIFOs, character/block devices)
        #[arg(long = "copy-specials-as-specials")]
        copy_specials_as_specials: bool,

        /// Proceed best-effort if destination filesystem cannot reproduce all metadata
        #[arg(long = "best-effort-metadata")]
        best_effort_metadata: bool,

        /// Path to metadata JSON file (or - for stdin)
        metadata_file: PathBuf,

        /// Destination path to rematerialize the file to
        path: PathBuf,
    },
    /// WARC archiving tool
    #[command(
        name = "warcat",
        trailing_var_arg = true,
        allow_hyphen_values = true,
        disable_help_flag = true
    )]
    Warcat {
        /// Arguments passed to warcat
        args: Vec<String>,
    },
    /// Extract a ctoolbox asset bundle to a directory tree.
    #[command(name = "ctb-asset-bundle-extract")]
    CtbAssetBundleExtract {
        /// Path to the `.rsrc` asset bundle.
        bundle_path: PathBuf,
        /// Output directory for the extracted assets. Defaults to the current directory. The bundle name will be appended as a subdirectory, such as extracting to a folder `test` will place the extracted files within `test/bundle_v3-extracted/`.
        output_dir: Option<PathBuf>,
    },
    /// Lint JavaScript and TypeScript sources.
    #[command(name = "js-lint")]
    JsLint {
        #[command(flatten)]
        cli: ctb_formats_javascript::js_lint::JsLintCli,
    },
    /// Type-check TypeScript code.
    #[command(name = "ts-check")]
    TsCheck {
        #[command(flatten)]
        args: ctb_formats_javascript::ts_check::TsCheckArgs,
    },
    /// Run JavaScript tests.
    #[command(name = "js-test")]
    JsTest {
        #[command(flatten)]
        args: ctb_formats_javascript::js_test::JsTestArgs,
    },
    /// Run the embedded Python interpreter or execute Python scripts.
    #[command(
        name = "python",
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    Python(ctb_formats_python::cli::PythonArgs),
    /// Validate a docker save image tarball
    #[command(name = "validate-docker-image")]
    ValidateDockerImage {
        /// Tarball file path (or - for stdin)
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
        /// Fail if any unreferenced blobs are present in blobs/
        #[arg(long)]
        strict: bool,
    },
    /// Checksummed copy with rsync-compatible path resolution and an extra verification step
    #[command(name = "csc")]
    Csc(ctb_io_csc::args::CscArgs),
    /// Create, list, verify, or extract a self-contained CSC archive.
    #[command(name = "archive", alias = "csc-archive")]
    Archive(ctb_io_csc::archive::cli::ArchiveArgs),
    /// Copy files or directories with an extra verification step (alias for `csc --delete-manifest-after`)
    #[command(name = "cp")]
    Cp(ctb_io_csc::args::CscArgs),
    /// Move files or directories without copying when possible, or run verified cross-device copy
    #[command(name = "mv")]
    Mv(ctb_io_csc::args::MvArgs),
    /// Verify a directory against a manifest recorded by csc
    #[command(name = "csc-verify", alias = "cscv")]
    CscVerify(ctb_io_csc::args::CscVerifyArgs),
    /// Compare two filesystem paths with the same verification strictness and logic as csc
    #[command(name = "csc-diff")]
    CscDiff(ctb_io_csc::args::CscDiffArgs),
    /// Index a directory or csc manifest for quick searching
    #[command(name = "fsindex")]
    Fsindex(ctb_io_csc::args::FsindexArgs),
    /// Fast indexed search against a .cscindex.sqlite database
    #[command(name = "fsearch")]
    Fsearch(ctb_io_csc::args::FsearchArgs),
    /// Calculate checksum for a file or stdin
    #[command(name = "csum")]
    Csum {
        /// Hash algorithm type (`sha256`, `xxh32`, `xxh64`, `xxh3`, `xxh128`)
        algo: ctb_formats_checksum::HashAlgorithm,
        /// Input file path (or - for stdin)
        #[arg(default_value = "-")]
        file: PathBuf,
        /// Prefix the output hex string with 0x
        #[arg(long = "prefix-0x")]
        prefix_0x: bool,
    },
    /// Compress a file or stdin using single-stream compression format
    #[command(name = "compress")]
    Compress(ctb_formats_compression_cli::CliCompressArgs),
    /// Decompress a compressed file or stdin
    #[command(name = "decompress")]
    Decompress {
        /// Optional compression format (e.g. `br`, `gz`, `deflate`, `zlib`). If omitted, detected from file extension or magic bytes.
        format: Option<String>,
        /// Input file path (or - for stdin)
        #[arg(default_value = "-")]
        file: PathBuf,
        /// Output file path or - for stdout. Defaults to stdout when input is stdin, or strips the compression extension (or appends `.decompressed` if none recognized) when decompressing a file.
        #[arg(
            short = 'o',
            long = "output",
            alias = "file",
            value_name = "OUTPUT"
        )]
        output: Option<PathBuf>,
        /// Force overwrite of existing destination file without confirmation
        #[arg(long = "force")]
        force: bool,
    },
    /// Detect format, MIME type, and characteristics of files (like `file`)
    #[command(name = "file", alias = "detect", alias = "file-detect")]
    File(ctb_formats_detection::cli::FileDetectionArgs),
    /// Process a file using wfparser logic
    #[command(name = "wfparser")]
    Wfparser {
        /// Input file path (or - for stdin)
        #[arg(default_value = "-")]
        file: PathBuf,
    },
    /// Process a file using wfscan logic
    #[command(name = "wfscan")]
    Wfscan {
        /// Input file path (or - for stdin)
        #[arg(default_value = "-")]
        file: PathBuf,
    },
    /// Convert PHP data file arrays to CSV files
    #[command(name = "dceutils_php_to_csv")]
    DceutilsPhpToCsv {
        /// Path to the PHP data file
        php_file: PathBuf,
    },
    /// Show help
    Help,
    /// Unimplemented, just an example
    ShowNode {
        /// Example parameter
        #[arg(short, long)]
        id: i128,
    },
    /// Sign release artifacts for distribution (developer command)
    #[command(name = "ctb-dev-sign")]
    DevSign {
        /// Directory containing release artifacts to sign.
        /// Defaults to ~/ctb_release/input if not specified.
        #[expect(
            clippy::doc_markdown,
            reason = "doc comment references local path conventions"
        )]
        #[arg(long)]
        input_dir: Option<PathBuf>,
        /// Directory to write signed chunks and manifest.
        /// Defaults to ~/ctb_release/releases if not specified.
        #[expect(
            clippy::doc_markdown,
            reason = "doc comment references local path conventions"
        )]
        #[arg(long)]
        output_dir: Option<PathBuf>,
        /// Target for this release (e.g. linux-x64, linux-x86, windows-x64,
        /// freebsd-x64, mac-x64, mac-x86, mac-x86-dtk, mac-ppc, mac-arm64).
        /// Defaults to current platform if not specified.
        #[arg(long)]
        platform: Option<String>,
    },
    /// Compress a tar file with the server's gzip settings and print its SHA256 hex (developer command)
    #[command(name = "ctb-dev-gz-sha256")]
    DevGzSha256 {
        /// Path to the tar file
        path: PathBuf,
    },

    /// Generate a signing keypair for `ctb-dev-sign`.
    ///
    /// If `--write` is provided, writes the generated keys into local
    /// `pc_settings.json` as `dev_signing_private_key` and
    /// `dev_signing_public_key`.
    #[command(name = "ctb-dev-key-create")]
    DevKeyCreate {
        /// Write keys into local `pc_settings.json`.
        #[arg(long)]
        write: bool,
    },
    /// Verify an uploaded release: check signature and chunk hashes
    #[command(name = "ctb-dev-release-check")]
    DevReleaseCheck {
        /// Path to the manifest file to verify.
        /// Defaults to `{storage_dir}/releases/ctb-{platform}-latest.json` if
        /// not specified.
        #[arg(long)]
        manifest: Option<PathBuf>,
        /// Path to the chunks directory.
        /// Defaults to `{storage_dir}/releases/bh/` if not specified.
        #[arg(long)]
        chunks_dir: Option<PathBuf>,

        /// Target(s) to verify (e.g. `linux-x64,linux-x86,windows-x64,freebsd-x64,mac-x64,mac-arm64,mac-x86,mac-x86-dtk,mac-ppc`).
        /// May be specified multiple times or comma-separated; defaults to the
        /// current platform.
        #[arg(long, value_delimiter = ',')]
        platform: Vec<String>,
    },
    /// Delete old release chunks and manifests to reclaim disk space.
    ///
    /// Scans the releases directory for manifest files, builds a set of all
    /// chunk hashes referenced by manifests newer than the threshold, then
    /// deletes any chunks not in the keep set along with old manifest files.
    #[command(name = "ctb-dev-release-expire")]
    DevReleaseExpire {
        /// Only expire chunks from releases older than this many days.
        /// Defaults to 30 days if not specified.
        #[arg(long, default_value = "30")]
        older_than: u32,
        /// Path to the releases directory.
        /// Defaults to `{storage_dir}/releases/` if not specified.
        #[arg(long)]
        releases_dir: Option<PathBuf>,
    },
    /// Launch the installer GUI (or TUI if --no-gui).
    ///
    /// Installs from files in the current directory if present, otherwise
    /// downloads from the update server.
    Install {
        /// Use text-mode installer instead of GUI.
        #[arg(long)]
        no_gui: bool,
        /// Run in unattended mode with default options (implies --no-gui).
        #[arg(long)]
        unattended: bool,
    },
    /// Download and package the latest offline installer bundle.
    #[command(name = "make-offline-installer")]
    MakeOfflineInstaller {
        /// Output path for the generated bundle.
        output: PathBuf,
        /// Target platform to fetch. Defaults to the current platform.
        #[arg(long)]
        platform: Option<String>,
        /// Release version to fetch. Defaults to latest.
        #[arg(long)]
        version: Option<String>,
        /// URL of the update server.
        /// Defaults to the configured server URL.
        #[arg(long)]
        server_url: Option<String>,
    },
    /// Check for updates and optionally apply them.
    ///
    /// By default, prompts the user if an update is available. Use
    /// --unattended to automatically apply updates without prompting.
    Update {
        /// Automatically apply updates without prompting.
        #[arg(long)]
        unattended: bool,
        /// URL of the update server.
        /// Defaults to the configured server URL.
        #[arg(long)]
        server_url: Option<String>,
    },
    /// Uninstall ctoolbox from this system.
    ///
    /// Reads installation.json to determine installed files, removes them,
    /// removes the desktop entry, and removes PATH modifications.
    Uninstall {
        /// Use text-mode uninstaller instead of GUI.
        #[arg(long)]
        no_gui: bool,
        /// Run without prompting for confirmation.
        #[arg(long)]
        unattended: bool,
    },
    /// Internal: Post-upgrade canary validation.
    ///
    /// This command is run by the new binary after an upgrade. If the process
    /// survives 30 seconds, the backup is deleted and the process exits. If
    /// it crashes, the caller's watchdog logic restores the backup.
    #[command(name = "ctb-upgrade-canary")]
    UpgradeCanary {
        /// Path to the backup copy of the previous binary.
        #[arg(long)]
        backup_path: PathBuf,
        /// Path to the installed binary location.
        #[arg(long)]
        target_path: PathBuf,
        /// Optional port to restart ctoolbox with after successful validation.
        #[arg(long)]
        port: Option<u16>,
        /// Restart in Web UI server mode (`ctoolbox webui`) when `--port` is set.
        #[arg(long)]
        webui: bool,
    },
    /// Lightweight JQ implementation
    #[command(name = "jq")]
    Jq {
        /// Use raw output (no quotes around strings)
        #[arg(short = 'r', long = "raw-output")]
        raw_output: bool,
        /// The JQ query string
        query: String,
        /// Optional path to the JSON file, or - for stdin
        file: Option<PathBuf>,
    },
    /// Escape a string to be a valid JSON string value (enclosed in double
    /// quotes).
    #[command(name = "json-escape")]
    JsonEscape {
        /// The string to escape. If not provided, reads from stdin.
        value: Option<String>,
    },
    /// Compile, execute, and render a Document Character (Dc) document or StageL 3 / StageR 3 program.
    #[command(name = "run")]
    Run(ctb_runtime::cli::RunArgs),
}

impl Command {
    /// Returns `true` if this subcommand requires booting the full workspace
    /// supervisor rather than running through the lightweight CLI fast path.
    #[must_use]
    pub const fn needs_workspace(&self) -> bool {
        matches!(self, Self::Webui)
    }
}

/// Attaches dynamically generated format-table `after_help` strings on demand
/// when rendering `--help` output or CLI documentation.
#[must_use]
pub fn attach_dynamic_after_help(cmd: clap::Command) -> clap::Command {
    cmd.mut_subcommand("character_description", |sub| {
        sub.after_help(
            ctb_formats_conversion::cli::CHARACTER_DESCRIPTION_AFTER_HELP
                .as_str(),
        )
    })
    .mut_subcommand("convert", |sub| {
        sub.after_help(ctb_formats_conversion::cli::CONVERT_AFTER_HELP.as_str())
    })
    .mut_subcommand("csum", |sub| {
        sub.after_help(ctb_formats_checksum::CSUM_AFTER_HELP.as_str())
    })
    .mut_subcommand("compress", |sub| {
        sub.after_help(ctb_formats_compression::COMPRESSION_AFTER_HELP.as_str())
    })
    .mut_subcommand("decompress", |sub| {
        sub.after_help(ctb_formats_compression::COMPRESSION_AFTER_HELP.as_str())
    })
    .mut_subcommand("run", |sub| {
        sub.after_help(ctb_runtime::cli::RUN_AFTER_HELP.as_str())
    })
}

fn read_file_or_stdin(path: &std::path::Path) -> Result<Vec<u8>> {
    use std::io::Read;
    if path.to_str() == Some("-") {
        let mut buf = Vec::new();
        std::io::stdin()
            .lock()
            .read_to_end(&mut buf)
            .context("Failed to read from stdin")?;
        Ok(buf)
    } else {
        std::fs::read(path).with_context(|| {
            format!(
                "Could not read file: {path_display}",
                path_display = path.display()
            )
        })
    }
}

fn open_file_or_stdin_reader(
    path: &std::path::Path,
) -> Result<Box<dyn std::io::Read + Send>> {
    if path.to_str() == Some("-") {
        Ok(Box::new(std::io::stdin()))
    } else {
        let file = std::fs::File::open(path).with_context(|| {
            format!(
                "Could not read file: {path_display}",
                path_display = path.display()
            )
        })?;
        Ok(Box::new(file))
    }
}

fn check_overwrite_prompt(path: &std::path::Path, force: bool) -> Result<bool> {
    use std::io::IsTerminal;
    if force || path == std::path::Path::new("-") || !path.exists() {
        return Ok(true);
    }
    if std::io::stdin().is_terminal() {
        eprint!(
            "Output file '{path_display}' already exists. Overwrite? [y/N] ",
            path_display = path.display()
        );
        let mut response = String::new();
        std::io::stdin().read_line(&mut response)?;
        let trimmed = response.trim().to_ascii_lowercase();
        if trimmed != "y" && trimmed != "yes" {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---------------------------
// Command Execution
// ---------------------------

#[expect(
    clippy::too_many_lines,
    reason = "uniform tool command router is naturally long"
)]
pub async fn run_lightweight_command(cmd: &Command) -> Result<ToolResult> {
    match cmd {
        Command::Webui => Err(anyhow!(
            "Webui should not be run as lightweight command; it needs the full workspace"
        )),
        Command::AddUser {
            username,
            password_stdin,
        } => ctb_storage::cli::adduser(username, *password_stdin),
        Command::WaitShutdown { pid } => {
            wait_for_ctoolbox_exit_and_clean_up(*pid);
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::WaitRestart { pid, port, webui } => {
            wait_for_ctoolbox_exit_and_clean_up(*pid);
            let port_str = port.to_string();
            let mut args = vec!["--ctoolbox-ipc-port", port_str.as_str()];
            if *webui {
                args.push("webui");
            }
            spawn_detached(&get_this_executable()?, args)?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::WaitUpgrade {
            pid,
            temp_path,
            target_path,
            port,
            webui,
        } => {
            wait_for_ctoolbox_exit_and_clean_up(*pid);
            upgrade_in_place(temp_path, target_path)?;
            let port_str = port.to_string();
            let mut args = vec!["--ctoolbox-ipc-port", port_str.as_str()];
            if *webui {
                args.push("webui");
            }
            spawn_detached(target_path, args)?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Base2Base { args, base_args } => {
            run_base2base(args, base_args)
        }
        Command::Hex2Dec {
            string_input,
            base_args,
        } => run_base_convert(
            &Some(16),
            &Some(10),
            &string_input.joined(),
            base_args,
        ),
        Command::Dec2Hex {
            string_input,
            base_args,
        } => run_base_convert(
            &Some(10),
            &Some(16),
            &string_input.joined(),
            base_args,
        ),
        Command::Hexfmt {
            string_input,
            base_args,
        } => run_base_convert(
            &Some(16),
            &Some(16),
            &string_input.joined(),
            base_args,
        ),
        Command::Hex2Bin(args) => {
            let out = ctb_formats_hexdump::cli::execute_cli_hex2bin(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::Bin2Hex(args) => {
            let out = ctb_formats_hexdump::cli::execute_cli_bin2hex(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::Hexdump(args) => {
            let out = ctb_formats_hexdump::cli::execute_cli_hexdump(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::Xxd(args) => {
            let out = ctb_formats_hexdump::cli::execute_cli_xxd(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::ShortDc(args) => {
            let output =
                ctb_formats_dcstring::cli_identifiers::execute_cli_short_dc(
                    args,
                )?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::Gid(args) => {
            let output =
                ctb_formats_dcstring::cli_identifiers::execute_cli_gid(args)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::ExplainCtbnodes(args) => {
            let out =
                ctb_formats_dcstring::cli_identifiers::execute_cli_explain_ctbnodes(
                    args,
                    read_file_or_stdin,
                )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::RangeGen(args) => {
            let output =
                ctb_formats_math::range_generator::range_cli_handler(args)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::CharacterDescription(args) => {
            ctb_formats_conversion::cli::run_cli_character_description(
                args.clone(),
                open_file_or_stdin_reader,
            )
        }
        Command::Convert(args) => {
            let out = ctb_formats_conversion::cli::execute_cli_convert(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::Run(args) => {
            let out = ctb_runtime::cli::execute_cli_run(
                args.clone(),
                read_file_or_stdin,
            )?;
            let bytes = match out {
                Some(b) => b,
                None => Vec::new(),
            };
            Ok(ToolResult::immediate_ok(bytes))
        }
        Command::GdbInstructionsGenerate {} => {
            // FIXME: Use a streaming ToolResult here
            crate::utilities::debug_tools::generate_gdb_instructions_streaming(
            )?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::IA { command } => {
            ctb_formats_internetarchive::cli::run_internetarchive(command)
        }
        Command::Pan2Csv {
            patterns,
            keep_multiline,
            header,
            no_header,
            delimiter,
            encoding,
            crlf,
            replicate_double_encoding,
            run_startup_procedure,
            pan_file,
        } => ctb_formats_pan::cli::pan2csv(
            pan_file,
            header,
            no_header,
            encoding,
            delimiter,
            patterns,
            keep_multiline,
            crlf,
            replicate_double_encoding,
            run_startup_procedure,
            read_file_or_stdin,
        ),
        Command::StagelBootstrapParse { input_file } => {
            let data = std::fs::read(input_file).with_context(|| {
                format!("Failed to read input file: {input_file:?}")
            })?;
            let filename = input_file
                .file_stem()
                .ok_or_else(|| {
                    anyhow::anyhow!(
                        "Input file path {input_file:?} has no valid file stem"
                    )
                })?
                .to_string_lossy();
            let output = ctb_formats_stagel::parse::parse(&data, &filename)?;
            Ok(ToolResult::immediate_ok(output))
        }
        Command::StagelBootstrapConvert {
            cache_dir,
            no_debug,
            no_runtime_type_checks,
            input_file,
            target_lang,
        } => {
            let output = run_stagel_bootstrap_convert(
                !no_debug,
                !no_runtime_type_checks,
                cache_dir.as_deref(),
                input_file,
                target_lang,
            )?;
            Ok(ToolResult::immediate_ok(output))
        }
        Command::Pan2ParseJson { pan_file } => {
            let data = read_file_or_stdin(pan_file.as_path())?;
            let output =
                ctb_formats_pan::output::pan_to_parse_json(&data)?.into_bytes();
            Ok(ToolResult::immediate_ok(output))
        }
        Command::Pan2Macro {
            encoding,
            pan_file,
            macro_name,
        } => {
            let data = read_file_or_stdin(pan_file.as_path())?;
            let enc = match encoding.to_ascii_lowercase().as_str() {
                "mac" | "macroman" | "mac-roman" | "macintosh" => {
                    ctb_formats_pan::output::PanCsvEncoding::MacRoman
                }
                "win" | "windows" | "win1252" | "windows-1252"
                | "panwindows" => {
                    ctb_formats_pan::output::PanCsvEncoding::Windows
                }
                "utf8-windows" | "windows-utf8" | "utf8-win" | "win-utf8" => {
                    ctb_formats_pan::output::PanCsvEncoding::Utf8Windows
                }
                _ => ctb_formats_pan::output::PanCsvEncoding::Windows,
            };
            let output = ctb_formats_pan::output::pan_to_macro_with_encoding(
                &data, macro_name, enc,
            )?
            .into_bytes();
            Ok(ToolResult::immediate_ok(output))
        }
        Command::Pan2Procedures {
            output_dir,
            extension,
            encoding,
            pan_file,
        } => ctb_formats_pan::cli::pan2procedures(
            pan_file.as_path(),
            output_dir.as_deref(),
            extension.as_deref(),
            encoding,
            read_file_or_stdin,
        ),
        Command::PanMacro2Ast {
            input_encoding,
            output_encoding,
            input_file,
            macro_name,
        } => {
            let data = read_file_or_stdin(input_file.as_path())?;
            let in_enc = match input_encoding.to_ascii_lowercase().as_str() {
                "utf-8" | "utf8" => {
                    ctb_formats_pan::output::PanCsvEncoding::Utf8
                }
                "win" | "windows" | "win1252" | "win-1252" | "windows-1252" => {
                    ctb_formats_pan::output::PanCsvEncoding::Windows
                }
                _ => ctb_formats_pan::output::PanCsvEncoding::MacRoman,
            };
            let out_enc = match output_encoding.to_ascii_lowercase().as_str() {
                // FIXME: use short names from formats data library instead of this
                "mac" | "macroman" | "mac-roman" | "macintosh" => {
                    ctb_formats_pan::output::PanCsvEncoding::MacRoman
                }
                "win" | "windows" | "win1252" | "win-1252" | "windows-1252" => {
                    ctb_formats_pan::output::PanCsvEncoding::Windows
                }
                _ => ctb_formats_pan::output::PanCsvEncoding::Utf8,
            };

            let ast_json = ctb_formats_pan::output::panmacro_to_ast_json(
                &data,
                macro_name.as_deref(),
                in_enc,
            )?;
            let output = ctb_formats_pan::output::encode_ast_json_output(
                &ast_json, out_enc,
            )?;
            Ok(ToolResult::immediate_ok(output))
        }
        Command::Pdf2Txt { pdf_file } => {
            let data = read_file_or_stdin(pdf_file.as_path())?;
            let output = ctb_formats_pdf::pdf2txt(&data)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::Pdf2Json { pdf_file } => {
            let data = read_file_or_stdin(pdf_file.as_path())?;
            let output = ctb_formats_pdf::pdf2json(&data)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::Pdf2Md { pdf_file } => {
            let data = read_file_or_stdin(pdf_file.as_path())?;
            let output = ctb_formats_pdf::pdf2md(&data)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::File2MetadataJson {
            body,
            no_streams,
            file,
        } => {
            let json = ctb_io_file::export_file_metadata_json(
                file.as_path(),
                *body,
                !*no_streams,
            )?;
            Ok(ToolResult::immediate_ok(json.into_bytes()))
        }
        Command::MetadataJson2File {
            overwrite,
            copy_specials_as_specials,
            best_effort_metadata,
            metadata_file,
            path,
        } => {
            let data = read_file_or_stdin(metadata_file.as_path())?;
            let json_str = std::str::from_utf8(&data)
                .context("Metadata JSON input is not valid UTF-8")?;
            let options = ctb_io_file::MaterializeOptions {
                strict_lossless: !*best_effort_metadata,
                copy_specials: *copy_specials_as_specials,
                force_overwrite: *overwrite,
                existing_entry_policy: if *overwrite {
                    ctb_io_file::ExistingEntryPolicy::Replace
                } else {
                    ctb_io_file::ExistingEntryPolicy::Refuse
                },
                ..ctb_io_file::MaterializeOptions::default()
            };
            ctb_io_file::rematerialize_from_metadata_json(
                json_str,
                path.as_path(),
                &options,
            )?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Warcat { args } => {
            let mut warcat_args = vec!["warcat".to_string()];
            warcat_args.extend(args.clone());
            let exit_code = ctb_formats_warc::run_warcat(warcat_args);
            Ok(ToolResult::Immediate {
                stdout: Vec::new(),
                stderr: Vec::new(),
                exit_code,
            })
        }
        Command::CtbAssetBundleExtract {
            bundle_path,
            output_dir,
        } => {
            let cwd = std::env::current_dir()
                .context("Failed to get current directory")?;
            let cwd = cwd.as_path();
            // Reason for fallback: when optional output_dir CLI parameter is omitted, extraction defaults to current working directory (cwd).
            let output_dir =
                ctb_formats_ctb_asset_bundle::extract_asset_bundle(
                    bundle_path.as_path(),
                    output_dir.as_deref().unwrap_or(cwd),
                )?;
            Ok(ToolResult::immediate_ok(
                format!("Extracted asset bundle to {}\n", output_dir.display())
                    .into_bytes(),
            ))
        }
        Command::JsLint { cli } => Ok(ToolResult::Immediate {
            stdout: Vec::new(),
            stderr: Vec::new(),
            exit_code: ctb_formats_javascript::js_lint::run_cli(cli)?,
        }),
        Command::TsCheck { args } => Ok(ToolResult::Immediate {
            stdout: Vec::new(),
            stderr: Vec::new(),
            exit_code: ctb_formats_javascript::ts_check::run_typecheck_args(
                args,
            )?,
        }),
        Command::JsTest { args } => Ok(ToolResult::Immediate {
            stdout: Vec::new(),
            stderr: Vec::new(),
            exit_code: ctb_formats_javascript::js_test::run_test_args(args)?,
        }),
        Command::Python(args) => ctb_formats_python::cli::run_python_cli(args),
        Command::ValidateDockerImage { file, strict } => {
            ctb_formats_docker::cli::run_validate_docker_image(
                file.as_deref(),
                *strict,
            )
        }
        Command::Csc(args) => ctb_io_csc::cli::run_csc(args.clone()),
        Command::Archive(args) => ctb_io_csc::archive::cli::run_archive(args),
        Command::Cp(args) => {
            let mut cp_args = args.clone();
            cp_args.delete_manifest_after = true;
            ctb_io_csc::cli::run_csc(cp_args)
        }
        Command::Mv(args) => ctb_io_csc::move_engine::run_mv(args.clone()),
        Command::CscVerify(args) => ctb_io_csc::verifier::run_csc_verify(args),
        Command::CscDiff(args) => ctb_io_csc::diff_engine::run_csc_diff(args),
        Command::Fsindex(args) => {
            ctb_io_csc::index_engine::run_fsindex(args.clone()).await
        }
        Command::Fsearch(args) => {
            ctb_io_csc::search_engine::run_fsearch(args.clone()).await
        }
        Command::Csum {
            algo,
            file,
            prefix_0x,
        } => ctb_formats_checksum::cli::csum(
            *algo,
            file.as_path(),
            *prefix_0x,
            read_file_or_stdin,
        ),
        Command::Compress(args) => ctb_formats_compression_cli::run_compress(
            args.clone(),
            read_file_or_stdin,
            check_overwrite_prompt,
        ),
        Command::Decompress {
            format,
            file,
            output,
            force,
        } => ctb_formats_compression_cli::run_decompress(
            format.clone(),
            file.clone(),
            output.clone(),
            *force,
            read_file_or_stdin,
            check_overwrite_prompt,
        ),
        Command::File(args) => {
            ctb_formats_detection::cli::run_file_detection(args)
        }
        Command::Wfparser { file } => ctb_formats_wfscan::cli::wfparser(
            file.as_path(),
            read_file_or_stdin,
        ),
        Command::Wfscan { file } => {
            ctb_formats_wfscan::cli::wfscan(file.as_path(), read_file_or_stdin)
        }
        Command::DceutilsPhpToCsv { php_file } => {
            ctb_formats_dceutils::cli::php_to_csv(php_file)
        }
        Command::Help => Ok(ToolResult::immediate_ok(generate_help_bytes())),
        Command::ShowNode { .. } => Err(anyhow!(
            "ShowNode should not be run as lightweight command; it needs the full environment"
        )),
        Command::DevSign {
            input_dir,
            output_dir,
            platform,
        } => {
            let summary = ctb_installer::dev_sign::run_dev_sign(
                input_dir.as_deref(),
                output_dir.as_deref(),
                platform.as_deref(),
            )?;
            println!("{summary}");
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::DevGzSha256 { path } => {
            let sha = ctb_installer::dev_sign::compress_gz_sha256(path)?;
            println!("{sha}");
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::DevKeyCreate { write } => {
            use crate::utilities::pc_settings::PcSettings;
            use ctb_installer::signing::{
                KeyId, generate_keypair, private_key_to_base64,
                public_key_to_base64,
            };

            let (private_key, public_key) = generate_keypair()?;
            let private_b64 = private_key_to_base64(&private_key);
            let public_b64 = public_key_to_base64(&public_key);
            let key_id = KeyId::from_public_key(&public_key);

            if *write {
                PcSettings::apply_patch(PcSettings {
                    dev_signing_private_key: MaybeOption::Value(
                        private_b64.clone(),
                    ),
                    dev_signing_public_key: MaybeOption::Value(
                        public_b64.clone(),
                    ),
                    ..Default::default()
                })?;
            }

            println!("Signing keypair generated");
            println!("Key ID: {key_id}");
            println!();
            println!("dev_signing_private_key (base64): {private_b64}");
            println!("dev_signing_public_key (base64):  {public_b64}");
            println!();
            println!(
                "Server `release_public_key` should be set to the public key above."
            );

            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::DevReleaseCheck {
            manifest,
            chunks_dir,
            platform,
        } => {
            let summary = ctb_installer::release_check::run_dev_release_check(
                manifest.as_deref(),
                chunks_dir.as_deref(),
                platform,
            )?;
            println!("{summary}");
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::DevReleaseExpire {
            older_than,
            releases_dir,
        } => {
            let summary = ctb_installer::release_expire::run_release_expire(
                *older_than,
                releases_dir.as_deref(),
            )?;
            println!("{summary}");
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Install { no_gui, unattended } => {
            // Unattended implies no_gui
            let use_tui = *no_gui || *unattended;

            if use_tui {
                ctb_installer::tui::run_installer(*unattended)?;
            } else {
                ctb_installer::gui::run_installer()?;
            }
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::MakeOfflineInstaller {
            output,
            platform,
            version,
            server_url,
        } => {
            ctb_installer::tarball::download_offline_bundle_to_path(
                output,
                server_url.as_deref(),
                platform.as_deref(),
                version.as_deref(),
            )?;
            println!(
                "Offline installer bundle written to {}",
                output.display()
            );
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Update {
            unattended,
            server_url,
        } => {
            ctb_installer::install::run_update_check(
                server_url.as_deref(),
                *unattended,
            )?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Uninstall { no_gui, unattended } => {
            let use_tui = *no_gui || *unattended;

            if *unattended {
                // Run unattended uninstall (no prompts)
                ctb_installer::install::run_uninstall_unattended()?;
            } else if use_tui {
                ctb_installer::tui::run_uninstall()?;
            } else {
                ctb_installer::gui::run_uninstall()?;
            }
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::UpgradeCanary {
            backup_path,
            target_path,
            port,
            webui,
        } => {
            ctb_installer::upgrade::run_canary_validation(
                backup_path,
                target_path,
                *port,
                *webui,
            )?;
            Ok(ToolResult::immediate_ok(Vec::new()))
        }
        Command::Jq {
            raw_output,
            query,
            file,
        } => {
            use std::io::Read;

            let input_bytes = if let Some(path) = file {
                read_file_or_stdin(path)?
            } else {
                let mut buf = Vec::new();
                std::io::stdin().read_to_end(&mut buf)?;
                buf
            };
            let input_str = String::from_utf8(input_bytes)
                .context("Input is not valid UTF-8")?;

            let cli = ctb_utilities::json::Cli {
                raw_output: *raw_output,
                compact_output: true,
                ..Default::default()
            };
            let output =
                ctb_utilities::json::jq_implementation(query, &input_str, cli)?;
            Ok(ToolResult::immediate_ok(output.into_bytes()))
        }
        Command::JsonEscape { value } => {
            let input_str = if let Some(val) = value {
                val.clone()
            } else {
                use std::io::Read;
                let mut buf = Vec::new();
                std::io::stdin().read_to_end(&mut buf)?;
                String::from_utf8(buf).context("Input is not valid UTF-8")?
            };
            let escaped = ctb_utilities::json::json_escape(&input_str)?;
            Ok(ToolResult::immediate_ok(escaped.into_bytes()))
        }
        Command::X86InstructionSets { path } => {
            ctb_formats_x86::cli::instruction_sets(path)
        }
    }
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
    fn test_is_lightweight_command_general() {
        let lightweight_commands = [
            "adduser",
            "validate-docker-image",
            "compress",
            "decompress",
            "file",
            "detect",
            "base2base",
            "hex2dec",
            "dec2hex",
            "hexfmt",
            "pan2procedures",
            "x86-instruction-sets",
            "json-escape",
            "jq",
            "file2metadatajson",
            "metadatajson2file",
            "run",
        ];
        for cmd_name in lightweight_commands {
            assert!(
                is_lightweight_command(cmd_name),
                "Expected '{cmd_name}' to be recognized as a lightweight command"
            );
        }

        let non_lightweight_commands =
            ["nonexistent-subcommand-12345", "server", "start", "webui", ""];
        for cmd_name in non_lightweight_commands {
            assert!(
                !is_lightweight_command(cmd_name),
                "Expected '{cmd_name}' NOT to be recognized as a lightweight command"
            );
        }
    }

    #[crate::ctb_test("tokio")]
    async fn test_run_lightweight_command_dispatch() -> Result<()> {
        let cmd = Command::JsonEscape {
            value: Some("hello \"world\"".to_string()),
        };
        let res = run_lightweight_command(&cmd).await?;
        match res {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                assert_eq!(
                    String::from_utf8(stdout)?,
                    "\"hello \\\"world\\\"\""
                );
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
        Ok(())
    }

    // Don't add command-specific tests here! Any nontrivial logic should go in the associated crate, rather than this file and crate.
    // This module and crate should be as small as possible, with any logic related to parsing and dispatching of commands implemented in the respective crates relevant to the functionality.
}
