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

//! Command-line interface definitions and top-level CLI runner.

// Any nontrivial logic should go in the associated crate, rather than this file and crate.
// This module and crate should be as small as possible, with any logic related to parsing and dispatching of commands implemented in the respective crates relevant to the functionality.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use ctb_utilities::ipc::{ChildKind, format_child_kind};
use futures::StreamExt;
use std::env;

use crate::routing::{Command, run_lightweight_command};
use ctb_storage::get_help_for_tty;

pub mod routing;
pub mod subprocess;

// -----------------------------------------------------------------------------
// Invocation Enum – top-level discrimination between subprocess & user CLI
// -----------------------------------------------------------------------------

#[derive(Debug)]
pub enum Invocation {
    Subprocess(SubprocessArgs),
    User(Cli),
}

impl Default for Invocation {
    fn default() -> Self {
        Invocation::User(Cli {
            ctoolbox_ipc_port: None,
            no_update: false,
            use_bundled_tls_validator: false,
            use_system_tls_validator: false,
            insecure_skip_crlite_check: false,
            retry_on_host_error:
                invocation_settings::DEFAULT_RETRY_ON_HOST_ERROR,
            recover_graph: false,
            version_json: false,
            command: None,
        })
    }
}

impl Invocation {
    pub fn is_subprocess(&self) -> bool {
        matches!(self, Invocation::Subprocess(_))
    }

    pub fn subprocess(&self) -> Option<&SubprocessArgs> {
        if let Invocation::Subprocess(s) = self {
            Some(s)
        } else {
            None
        }
    }

    pub fn as_cli(&self) -> Option<&Cli> {
        if let Invocation::User(cli) = self {
            Some(cli)
        } else {
            None
        }
    }

    pub fn expect_cli(&self) -> Result<&Cli> {
        match self {
            Invocation::User(cli) => Ok(cli),
            Invocation::Subprocess(_) => {
                anyhow::bail!("Called expect_cli() on a subprocess invocation")
            }
        }
    }

    pub fn get_service_name(&self) -> String {
        if self.is_subprocess() {
            // Reason for fallback: format_child_kind returns a String for subprocesses; if self.subprocess() is None (non-subprocess invocation state), defaulting to empty string indicates no subprocess service name.
            self.subprocess()
                .map(|s| format_child_kind(&s.kind).to_string())
                .unwrap_or_default()
        } else {
            String::new()
        }
    }
}

// -----------------------------------------------------------------------------
// Subprocess Argument Structures
// -----------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct SubprocessArgs {
    pub kind: ChildKind,
    pub args: Vec<String>,
}

fn normalize_fsearch_flags(args: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::with_capacity(args.len());
    let mut in_fsearch = false;
    for arg in args {
        if arg == "fsearch" {
            in_fsearch = true;
            normalized.push(arg);
            continue;
        }
        if in_fsearch {
            match arg.as_str() {
                "-rp" => normalized.push("--regex-path".to_string()),
                "-rt" => normalized.push("--regex-text".to_string()),
                "-rn" => normalized.push("--regex-name".to_string()),
                "-gp" => normalized.push("--glob-path".to_string()),
                "-gt" => normalized.push("--glob-text".to_string()),
                "-gn" => normalized.push("--glob-name".to_string()),
                "-kp" => normalized.push("--keyword-path".to_string()),
                "-kt" => normalized.push("--keyword-text".to_string()),
                "-kn" => normalized.push("--keyword-name".to_string()),
                "-sp" => normalized.push("--substring-path".to_string()),
                "-st" => normalized.push("--substring-text".to_string()),
                "-sn" => normalized.push("--substring-name".to_string()),
                _ => normalized.push(arg),
            }
        } else {
            normalized.push(arg);
        }
    }
    normalized
}

// Public parsing entry point used by lib::entry().
pub fn parse_invocation(args: Option<Vec<String>>) -> Result<Invocation> {
    // Reason for fallback: when caller passes None for explicit args (normal entrypoint), harvest process arguments directly from std::env::args().
    let raw: Vec<String> = args.unwrap_or_else(|| env::args().collect());
    let (kind, _remaining_args) =
        subprocess::parse_subprocess_cli(raw.clone())?;
    if let Some(kind) = kind {
        environment::set_process_role(
            environment::ProcessRole::ServiceSubprocess,
        );
        return Ok(Invocation::Subprocess(SubprocessArgs { kind, args: raw }));
    }
    let normalized = normalize_fsearch_flags(raw);
    // Fallback: user CLI (fast path avoids evaluating dynamic format-table after_help LazyLocks)
    let cli = match Cli::try_parse_from(&normalized) {
        Ok(cli) => cli,
        Err(_fast_err) => {
            let mut full_cmd = Cli::command_with_help();
            let matches = match full_cmd.try_get_matches_from_mut(normalized) {
                Ok(m) => m,
                Err(err) => err.exit(),
            };
            match <Cli as clap::FromArgMatches>::from_arg_matches(&matches) {
                Ok(c) => c,
                Err(err) => err.exit(),
            }
        }
    };
    environment::set_webui_mode(cli.is_webui_invocation());
    if cli.is_workspace_invocation() {
        environment::set_process_role(environment::ProcessRole::WorkspaceMain);
    } else {
        environment::set_process_role(environment::ProcessRole::LightweightCli);
    }
    Ok(Invocation::User(cli))
}

// -----------------------------------------------------------------------------
// Regular (human CLI use or desktop app main process) CLI definition
// -----------------------------------------------------------------------------

#[derive(Parser, Debug)]
#[command(
    name = "ctoolbox",
    version = ctb_build_info::ctb_version_display(),
    about = branding::application_name(),
    disable_help_subcommand = true
)]
pub struct Cli {
    #[arg(long)]
    pub ctoolbox_ipc_port: Option<u16>,

    /// Skip automatic update checks on startup
    #[arg(long)]
    pub no_update: bool,

    #[arg(
        long,
        conflicts_with = "use_system_tls_validator",
        help = "Use bundled certificate roots for this run only"
    )]
    pub use_bundled_tls_validator: bool,

    #[arg(
        long,
        conflicts_with = "use_bundled_tls_validator",
        help = "Use the system certificate store for this run only"
    )]
    pub use_system_tls_validator: bool,

    #[arg(long, help = "Skip CRLite revocation checking for this run only")]
    pub insecure_skip_crlite_check: bool,

    #[arg(
        long,
        default_value_t = invocation_settings::DEFAULT_RETRY_ON_HOST_ERROR,
        help = "Number of retry attempts on DNS or host connection errors"
    )]
    pub retry_on_host_error: usize,

    #[arg(
        long,
        help = "Recover valid graph nodes and warn instead of failing on corrupted or inconsistent graph data"
    )]
    pub recover_graph: bool,

    /// Print version information in JSON format and exit
    #[arg(long, help = "Print version information in JSON format and exit")]
    pub version_json: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

impl Cli {
    /// Builds the full [`clap::Command`] including dynamically generated format-table `after_help`.
    #[must_use]
    pub fn command_with_help() -> clap::Command {
        routing::attach_dynamic_after_help(Self::command())
    }

    /// Returns `true` when this CLI invocation boots the full workspace
    /// supervisor (default workspace document or `ctoolbox webui`)
    /// rather than running a lightweight CLI tool or `--version-json`.
    #[must_use]
    pub fn is_workspace_invocation(&self) -> bool {
        !self.version_json
            && self
                .command
                .as_ref()
                .is_none_or(Command::needs_workspace)
    }

    /// Returns `true` when explicitly invoked with the `webui` subcommand.
    #[must_use]
    pub fn is_webui_invocation(&self) -> bool {
        matches!(self.command, Some(Command::Webui))
    }
}

// ---------------------------
// Lightweight Execution Gate
// ---------------------------

// Decides if we exit early.
// Returns Ok(Some(exit_code)) if a lightweight command was executed.
// Returns Ok(None) if we should proceed to heavy boot.
// Errors bubble up as Err(...).
pub async fn maybe_run_lightweight(cli: &Cli) -> Result<Option<i32>> {
    if cli.version_json {
        let info = ctb_build_info::build_info();
        let formatted = serde_json::to_string_pretty(&info)?;
        println!("{formatted}");
        return Ok(Some(0));
    }

    if cli.is_workspace_invocation() {
        return Ok(None); // workspace command => proceed to full app
    }

    let Some(cmd) = &cli.command else {
        return Ok(None); // no command => proceed to full app
    };

    let result = run_lightweight_command(cmd).await?;
    let exit_code = dispatch_tool_result(result).await?;
    Ok(Some(exit_code))
}

// ---------------------------
// Tool Result Abstractions
// ---------------------------

// Central dispatcher for writing a ToolResult to real stdio.
async fn dispatch_tool_result(result: ToolResult) -> Result<i32> {
    use std::io::{Write, stderr, stdout};

    match result {
        ToolResult::Immediate {
            stdout: out,
            stderr: err,
            exit_code,
        } => {
            let mut so = stdout().lock();
            let mut se = stderr().lock();
            if !out.is_empty() {
                so.write_all(&out)?;
            }
            if !err.is_empty() {
                se.write_all(&err)?;
            }
            Ok(exit_code)
        }
        ToolResult::Streaming {
            mut stream,
            exit_code,
        } => {
            let mut so = stdout().lock();
            let mut se = stderr().lock();
            while let Some(chunk) = stream.next().await {
                match chunk? {
                    OutputChunk::Stdout(d) => so.write_all(&d)?,
                    OutputChunk::Stderr(d) => se.write_all(&d)?,
                }
            }
            Ok(exit_code)
        }
    }
}

// ---------------------------
// Shared Arg Structures
// ---------------------------

#[derive(clap::Args, Debug, Clone, PartialEq, Eq)]
pub struct StringInput {
    /// Input number(s) or string (supports quoted strings or multiple tokens).
    #[arg(required = true, num_args = 1..)]
    pub input: Vec<String>,
}

impl StringInput {
    /// Joins input tokens into a single whitespace-delimited string.
    #[must_use]
    pub fn joined(&self) -> String {
        self.input.join(" ")
    }
}

// Utilities

fn generate_help_bytes() -> Vec<u8> {
    // Could introspect Clap auto-generated help if desired:
    // let mut cmd = Cli::command();
    // let mut buf = Vec::new();
    // cmd.write_help(&mut buf).unwrap();
    // buf
    // Reason for fallback: when TTY help generation produces no output or fails, returning empty byte slice indicates no help text was rendered.
    get_help_for_tty(get_width()).unwrap_or_default()
}

/// Return the width of the terminal
pub fn get_width() -> u16 {
    // Reason for fallback: when stdout is non-interactive (not a TTY) or terminal dimension query fails, 80 columns is standard default terminal width.
    termsize::get().map_or(80, |s| s.cols)
}

/// Generate comprehensive markdown documentation for the ctoolbox CLI and all its subcommands.
pub fn generate_cli_markdown_docs() -> String {
    use std::fmt::Write as _;

    let mut doc = String::new();
    let _ = writeln!(doc, "# $SiteName CLI Reference\n");
    let _ = writeln!(
        doc,
        "This document is automatically generated from the `ctoolbox` CLI command definitions.\n"
    );

    let mut root_cmd = Cli::command_with_help().about("$SiteName");
    root_cmd.build();

    let mut root_help = Vec::new();
    let _ = root_cmd.write_help(&mut root_help);
    let root_help_str = String::from_utf8_lossy(&root_help);

    let _ = writeln!(doc, "## Overview\n");
    let _ = writeln!(doc, "```text\n{}\n```\n", root_help_str.trim());

    let _ = writeln!(doc, "## Subcommands\n");

    fn render_subcommands(
        doc: &mut String,
        cmd: &clap::Command,
        parent_path: &str,
    ) {
        use std::fmt::Write as _;
        let mut subcommands: Vec<_> = cmd.get_subcommands().collect();
        subcommands.sort_by_key(|s| s.get_name());

        for sub in subcommands {
            let name = sub.get_name();
            if name == "help" || sub.is_hide_set() {
                continue;
            }
            let full_name = format!("{parent_path} {name}");
            let _ = writeln!(doc, "### `{full_name}`\n");

            if name == "warcat" {
                let mut warcat_cmd = ctb_formats_warc::warcat_command();
                warcat_cmd.build();
                let mut warcat_help_buf = Vec::new();
                let _ = warcat_cmd.write_help(&mut warcat_help_buf);
                let warcat_help_str = String::from_utf8_lossy(&warcat_help_buf);

                let _ =
                    writeln!(doc, "```text\n{}\n```\n", warcat_help_str.trim());

                render_subcommands(doc, &warcat_cmd, &full_name);
            } else {
                let mut sub_clone = sub.clone();
                sub_clone.build();
                let mut help_buf = Vec::new();
                let _ = sub_clone.write_help(&mut help_buf);
                let help_str = String::from_utf8_lossy(&help_buf);

                let _ = writeln!(doc, "```text\n{}\n```\n", help_str.trim());

                if sub.has_subcommands() {
                    render_subcommands(doc, sub, &full_name);
                }
            }
        }
    }

    render_subcommands(&mut doc, &root_cmd, "ctoolbox");
    doc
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
    fn test_get_help_bytes() {
        let help_bytes = generate_help_bytes();
        assert!(String::from_utf8_lossy(&help_bytes).contains("## Synopsis"));
    }

    #[crate::ctb_test]
    fn test_all_cli_commands_help_and_generate_docs() {
        //bypass-tempdir-lint
        // Assert that all clap options, subcommands, and flags are valid without panics
        let mut live_root_cmd = Cli::command_with_help();
        live_root_cmd.clone().debug_assert();
        let mut live_help = Vec::new();
        live_root_cmd
            .write_help(&mut live_help)
            .expect("write root help");
        let live_help_str = String::from_utf8_lossy(&live_help);
        assert!(
            live_help_str.starts_with(branding::application_name()),
            "CLI help must start with branded/unbranded application_name(), got: {live_help_str}"
        );
        assert!(live_help_str.contains("--recover-graph"));
        let adduser_sub = live_root_cmd
            .find_subcommand_mut("adduser")
            .expect("adduser subcommand");
        let mut adduser_help = Vec::new();
        adduser_sub
            .write_help(&mut adduser_help)
            .expect("write adduser help");
        assert!(
            !String::from_utf8_lossy(&adduser_help).contains("--recover-graph"),
            "--recover-graph should only appear on root CLI options, not every subcommand"
        );

        let docs = generate_cli_markdown_docs();
        assert!(docs.contains("ctoolbox adduser"));
        assert!(docs.contains("ctoolbox webui"));
        assert!(docs.contains("ctoolbox base2base"));
        assert!(docs.contains("ctoolbox range_gen"));
        assert!(docs.contains("ctoolbox ia"));
        assert!(docs.contains("ctoolbox warcat"));
        assert!(docs.contains("ctoolbox warcat export"));
        assert!(docs.contains("ctoolbox convert"));

        // If running in repository workspace, ensure docs/cli/commands.generated.md is written / up to date
        if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
            let path = std::path::Path::new(&manifest_dir)
                .join("../../docs/cli/commands.generated.md");
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let with_header = format!(
                "{}\n\n{docs}",
                ctb_build_support::license_consts::HTML_AGPL_HEADER
            );
            let _ = std::fs::write(&path, &with_header);
        }
    }

    #[crate::ctb_test("tokio")]
    async fn test_convert_command_lightweight() {
        let args = vec![
            "ctoolbox".to_string(),
            "convert".to_string(),
            "--from".to_string(),
            "dcal".to_string(),
            "--to".to_string(),
            "utf8".to_string(),
            "72 101 108 108 111 ".to_string(),
        ];
        let invocation =
            parse_invocation(Some(args)).expect("parse invocation");
        let cli = invocation.expect_cli().expect("expect cli");
        let exit_code = maybe_run_lightweight(cli)
            .await
            .expect("maybe_run_lightweight")
            .expect("should return exit code for subcommand");
        assert_eq!(exit_code, 0);
    }

    #[crate::ctb_test("tokio")]
    async fn test_hex2bin_and_bin2hex_commands() {}

    #[crate::ctb_test("tokio")]
    async fn test_maybe_run_lightweight_with_options() {
        let args = vec![
            "ctoolbox".to_string(),
            "--insecure-skip-crlite-check".to_string(),
            "--recover-graph".to_string(),
            "hex2dec".to_string(),
            "1A 2B".to_string(),
        ];
        let invocation =
            parse_invocation(Some(args)).expect("parse invocation");
        let cli = invocation.expect_cli().expect("expect cli");
        assert!(cli.insecure_skip_crlite_check);
        assert!(cli.recover_graph);
        assert!(cli.command.is_some());

        let exit_code = maybe_run_lightweight(cli)
            .await
            .expect("maybe_run_lightweight")
            .expect("should return exit code for subcommand");
        assert_eq!(exit_code, 0);
    }

    #[crate::ctb_test("tokio")]
    async fn test_version_json_flag() {
        let args = vec!["ctoolbox".to_string(), "--version-json".to_string()];
        let invocation =
            parse_invocation(Some(args)).expect("parse invocation");
        let cli = invocation.expect_cli().expect("expect cli");
        assert!(cli.version_json);

        let exit_code = maybe_run_lightweight(cli)
            .await
            .expect("maybe_run_lightweight")
            .expect("should return exit code for --version-json");
        assert_eq!(exit_code, 0);
    }

    #[crate::ctb_test("tokio")]
    async fn test_default_vs_webui_workspace_invocations() {
        let default_inv =
            parse_invocation(Some(vec!["ctoolbox".to_string()]))
                .expect("parse default invocation");
        let default_cli = default_inv.expect_cli().expect("expect cli");
        assert!(default_cli.is_workspace_invocation());
        assert!(!default_cli.is_webui_invocation());
        assert!(!environment::is_webui_mode());
        assert_eq!(
            maybe_run_lightweight(default_cli)
                .await
                .expect("maybe_run_lightweight default"),
            None
        );

        let webui_inv = parse_invocation(Some(vec![
            "ctoolbox".to_string(),
            "--no-update".to_string(),
            "webui".to_string(),
        ]))
        .expect("parse webui invocation");
        let webui_cli = webui_inv.expect_cli().expect("expect cli");
        assert!(webui_cli.no_update);
        assert!(webui_cli.is_workspace_invocation());
        assert!(webui_cli.is_webui_invocation());
        assert!(environment::is_webui_mode());
        assert_eq!(
            maybe_run_lightweight(webui_cli)
                .await
                .expect("maybe_run_lightweight webui"),
            None
        );
        environment::reset_webui_mode_for_testing();
    }

    // Don't add command-specific tests here! Any nontrivial logic should go in the associated crate, rather than this file and crate.
    // This module and crate should be as small as possible, with any logic related to parsing and dispatching of commands implemented in the respective crates relevant to the functionality.
}
