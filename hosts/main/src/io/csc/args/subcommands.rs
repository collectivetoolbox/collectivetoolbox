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

//! CLI argument structs and defaults for `fsindex`, `fsearch`, and `mv`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Command-line arguments for `fsindex`.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "fsindex",
    about = "Indexes directories into resumable .cscjournal state files and compiles them into Turso SQLite databases"
)]
pub struct FsindexArgs {
    /// Target directory or .cscjournal file(s) to index.
    #[arg(value_name = "PATH", num_args = 0..)]
    pub targets: Vec<PathBuf>,

    /// Target database path (*.cscindex.sqlite). If the database exists, new journals will be appended (appended).
    #[arg(short = 'd', long = "db", value_name = "DATABASE")]
    pub database: Option<PathBuf>,

    /// Explicit path for the state journal file (.cscjournal).
    #[arg(
        long = "journal-path",
        alias = "journal",
        value_name = "JOURNAL_PATH"
    )]
    pub journal_path: Option<PathBuf>,

    /// Flush deleted files that no longer exist on disk from the database index.
    #[arg(long = "flush-deleted")]
    pub flush_deleted: bool,

    /// Override the source name tag stored in the database (default: journal basename without extension).
    #[arg(short = 's', long = "source-name")]
    pub source_name: Option<String>,

    /// Resume an interrupted directory indexing session from an existing journal.
    #[arg(long)]
    pub resume: bool,

    /// Explicit path to a journal file when resuming.
    #[arg(long, value_name = "JOURNAL")]
    pub resume_journal: Option<PathBuf>,

    /// Compute cryptographic SHA-256 digests for file contents (slow on large filesystems; default is metadata-only).
    #[arg(long)]
    pub checksum: bool,

    /// Only generate the *.cscjournal file; do not compile into SQLite database.
    #[arg(long)]
    pub journal_only: bool,

    /// Number of entries to commit per transaction batch during traversal and ingestion.
    #[arg(long, default_value_t = 500)]
    pub batch_size: usize,

    /// Suppress progress output.
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Stay on the current filesystem and do not cross mount boundaries.
    #[arg(short = 'x', long = "one-file-system")]
    pub one_file_system: bool,

    /// Extract and index file contents for full-text search.
    #[arg(long = "fulltext")]
    pub fulltext: bool,

    /// Maximum file size to extract for full-text indexing (e.g. "20k", "64k", "1M"). Defaults to 20k.
    #[arg(long = "fulltext-max", default_value = "20k", value_name = "SIZE")]
    pub fulltext_max: String,

    /// Password-protect the SQLite index using Turso native page-level encryption (aegis256) and store metadata in *.cscidxmeta.
    #[arg(long = "encrypt", alias = "password-protect")]
    pub encrypt: bool,

    /// Read password from the specified file instead of prompting.
    #[arg(long = "password-file", value_name = "FILE")]
    pub password_file: Option<PathBuf>,

    /// Read password from standard input instead of prompting.
    #[arg(long = "password-stdin")]
    pub password_stdin: bool,

    /// Record full provenance environment information using slow environment detection
    /// (e.g. network discovery for public IP addresses and server time synchronization).
    #[arg(long)]
    pub full_provenance: bool,

    /// Allow forgiving projection when reading state journals containing syntax or schema errors.
    #[arg(long)]
    pub allow_journal_errors: bool,
}

impl FsindexArgs {
    /// Returns the projection policy to use when decoding state journals.
    #[must_use]
    pub const fn journal_projection_policy(
        &self,
    ) -> ctb_formats_dcstring::DcProjectionPolicy {
        if self.allow_journal_errors {
            ctb_formats_dcstring::DcProjectionPolicy::forgiving()
        } else {
            ctb_formats_dcstring::DcProjectionPolicy::strict()
        }
    }
}

/// Output format for search results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum SearchOutputFormat {
    /// Locate-style path list (one path per line).
    #[default]
    Path,
    /// Detailed long listing (permissions, size, mtime, source, path).
    Long,
    /// JSON output for scripting.
    Json,
}

/// Field to sort search results by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum SearchSortField {
    #[default]
    Path,
    Name,
    Mtime,
    Ctime,
    Size,
}

/// Command-line arguments for `fsearch`.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "fsearch",
    about = "Performs fast indexed searches against a .cscindex.sqlite database"
)]
pub struct FsearchArgs {
    /// Path to the *.cscindex.sqlite database file.
    #[arg(value_name = "DATABASE")]
    pub database: PathBuf,

    /// Search pattern or terms (matched as glob if contains '*', substring if single term, or keyword search if multiple terms).
    #[arg(value_name = "QUERY", num_args = 0..)]
    pub query: Vec<String>,

    /// Regular expression pattern to match against path and filename (shorthand: -rp, --rp). Does not require delimiters.
    #[arg(
        long = "regex-path",
        visible_alias = "rp",
        alias = "rp",
        conflicts_with = "query"
    )]
    pub regex_path: Option<String>,

    /// Regular expression pattern to match against path, filename, and full text content (shorthand: -rt, --rt). Does not require delimiters.
    #[arg(
        long = "regex-text",
        visible_alias = "rt",
        alias = "rt",
        conflicts_with = "query"
    )]
    pub regex_text: Option<String>,

    /// Regular expression pattern to match against filename only (shorthand: -rn, --rn). Does not require delimiters.
    #[arg(
        long = "regex-name",
        visible_alias = "rn",
        alias = "rn",
        conflicts_with = "query"
    )]
    pub regex_name: Option<String>,

    /// Glob pattern to match against relative path and filename (shorthand: -gp, --gp).
    #[arg(
        long = "glob-path",
        visible_alias = "gp",
        alias = "gp",
        conflicts_with = "query"
    )]
    pub glob_path: Option<String>,

    /// Glob pattern to match against relative path, filename, and full text content (shorthand: -gt, --gt).
    #[arg(
        long = "glob-text",
        visible_alias = "gt",
        alias = "gt",
        conflicts_with = "query"
    )]
    pub glob_text: Option<String>,

    /// Glob pattern to match against filename only (shorthand: -gn, --gn).
    #[arg(
        long = "glob-name",
        visible_alias = "gn",
        alias = "gn",
        conflicts_with = "query"
    )]
    pub glob_name: Option<String>,

    /// Keyword match across relative path and filename (shorthand: -kp, --kp).
    #[arg(
        long = "keyword-path",
        visible_alias = "kp",
        alias = "kp",
        conflicts_with = "query"
    )]
    pub keyword_path: Option<String>,

    /// Keyword match across relative path, filename, and full text content (shorthand: -kt, --kt).
    #[arg(
        long = "keyword-text",
        visible_alias = "kt",
        alias = "kt",
        conflicts_with = "query"
    )]
    pub keyword_text: Option<String>,

    /// Keyword match on filename only (shorthand: -kn, --kn).
    #[arg(
        long = "keyword-name",
        visible_alias = "kn",
        alias = "kn",
        conflicts_with = "query"
    )]
    pub keyword_name: Option<String>,

    /// Substring pattern to match against relative path and filename (shorthand: -sp, --sp).
    #[arg(
        long = "substring-path",
        visible_alias = "sp",
        alias = "sp",
        conflicts_with = "query"
    )]
    pub substring_path: Option<String>,

    /// Substring pattern to match against relative path, filename, and full text content (shorthand: -st, --st).
    #[arg(
        long = "substring-text",
        visible_alias = "st",
        alias = "st",
        conflicts_with = "query"
    )]
    pub substring_text: Option<String>,

    /// Substring pattern to match against filename only (shorthand: -sn, --sn).
    #[arg(
        long = "substring-name",
        visible_alias = "sn",
        alias = "sn",
        conflicts_with = "query"
    )]
    pub substring_name: Option<String>,

    /// Print n lines around first match of full text.
    #[arg(short = 'C', long = "context")]
    pub context: Option<usize>,

    /// Glob pattern to match against filename (e.g. "*.rs", "*test*"). Legacy alias for --glob-name.
    #[arg(short = 'n', long = "name", conflicts_with = "query")]
    pub name_glob: Option<String>,

    /// Glob pattern to match against relative path (e.g. "src/**/tests.rs"). Alias for --glob-path.
    #[arg(short = 'p', long = "path", conflicts_with = "query")]
    pub path_glob: Option<String>,

    /// One or more keyword terms to match in path or filename. Alias for --keyword-path.
    #[arg(
        short = 'k',
        long = "keyword",
        num_args = 1..,
        conflicts_with = "query"
    )]
    pub keyword: Vec<String>,

    /// Regular expression pattern to match against path (alias for --regex-path). Does not require delimiters.
    #[arg(short = 'r', long = "regex", conflicts_with = "query")]
    pub regex: Option<String>,

    /// Filter by source name tag.
    #[arg(short = 's', long = "source")]
    pub source: Option<String>,

    /// Filter entries modified on or after this Unix timestamp or relative duration (e.g. "1725600000", "7d", "24h").
    #[arg(long = "mtime-after")]
    pub mtime_after: Option<String>,

    /// Filter entries modified on or before this Unix timestamp or relative duration.
    #[arg(long = "mtime-before")]
    pub mtime_before: Option<String>,

    /// Filter entries changed on or after this Unix timestamp or relative duration.
    #[arg(long = "ctime-after")]
    pub ctime_after: Option<String>,

    /// Filter entries changed on or before this Unix timestamp or relative duration.
    #[arg(long = "ctime-before")]
    pub ctime_before: Option<String>,

    /// Minimum file size in bytes (or suffix like 10k, 5M, 1G).
    #[arg(long = "size-min")]
    pub size_min: Option<String>,

    /// Maximum file size in bytes (or suffix like 10k, 5M, 1G).
    #[arg(long = "size-max")]
    pub size_max: Option<String>,

    /// Filter by entity type ('f' or 'file', 'd' or 'dir', 'l' or 'symlink').
    #[arg(short = 't', long = "type")]
    pub entry_type: Option<String>,

    /// Field to sort results by.
    #[arg(long, value_enum, default_value_t = SearchSortField::Path)]
    pub sort: SearchSortField,

    /// Sort in descending order.
    #[arg(long = "desc")]
    pub sort_desc: bool,

    /// Maximum number of search results to return.
    #[arg(short = 'l', long = "limit")]
    pub limit: Option<usize>,

    /// Output formatting mode (`path`, `long`, or `json`).
    #[arg(long, value_enum, default_value_t = SearchOutputFormat::Path)]
    pub format: SearchOutputFormat,

    /// Read password from the specified file when querying an encrypted index.
    #[arg(long = "password-file", value_name = "FILE")]
    pub password_file: Option<PathBuf>,

    /// Read password from standard input when querying an encrypted index.
    #[arg(long = "password-stdin")]
    pub password_stdin: bool,
}

/// Command-line arguments for the `mv` command.
#[derive(Parser, Debug, Clone, Default)]
#[command(
    name = "mv",
    about = "Move files without copying when possible, or run verified cross-device copy",
    long_about = "Move files or directories. Attempts atomic O(1) rename on the same filesystem. If moving across filesystems (EXDEV), falls back to verified checksummed copying and only unlinks source files upon successful verification."
)]
pub struct MvArgs {
    /// Source path(s) followed by target destination path.
    #[arg(value_name = "PATHS", required_unless_present = "resume", num_args = 2..)]
    pub paths: Vec<PathBuf>,

    /// Path to a state file (.cscjournal or .cscdesc) from which to resume an
    /// interrupted move.
    #[arg(long, value_name = "STATE_FILE")]
    pub resume: Option<PathBuf>,

    /// Explicit path for the state journal file (.cscjournal).
    #[arg(
        long = "journal-path",
        alias = "journal",
        value_name = "JOURNAL_PATH"
    )]
    pub journal_path: Option<PathBuf>,

    /// Directory in which to store state files when cross-device copy occurs.
    #[arg(long, value_name = "DIR")]
    pub state_dir: Option<PathBuf>,

    /// Enable verbose diagnostic output.
    #[arg(short, long)]
    pub verbose: bool,

    /// Display real-time progress indicators (default: enabled when standard
    /// error is connected to an interactive terminal).
    #[arg(long, overrides_with = "no_progress")]
    pub progress: bool,

    /// Disable progress display unconditionally.
    #[arg(long, overrides_with = "progress")]
    pub no_progress: bool,

    /// Recalculate checksums after flushing OS caches when cross-device copy occurs (default: enabled).
    #[arg(long, default_value_t = true, overrides_with = "no_verify_after")]
    pub verify_after: bool,

    /// Skip the post-flush verification pass on cross-device moves.
    #[arg(long, overrides_with = "verify_after")]
    pub no_verify_after: bool,

    /// Relax strict metadata requirements when cross-device copy occurs.
    #[arg(long)]
    pub best_effort_metadata: bool,

    /// Allow operation even if the filesystem type cannot be detected.
    #[arg(long)]
    pub allow_unknown_fs: bool,

    /// Force overwrite destination without prompt (accepted for mv compatibility).
    #[arg(short = 'f', long = "force")]
    pub force: bool,

    /// Perform a dry run without moving or deleting files.
    #[arg(short = 'n', long)]
    pub dry_run: bool,

    /// Record full provenance environment information using slow environment detection
    /// when falling back to verified copy.
    #[arg(long)]
    pub full_provenance: bool,
}

impl MvArgs {
    /// Resolves whether progress display is active.
    ///
    /// Respects `--no-progress` (disabled) and `--progress` (forced enabled),
    /// falling back to whether standard error is connected to an interactive
    /// terminal.
    #[must_use]
    pub fn should_show_progress(&self) -> bool {
        should_show_progress(self.progress, self.no_progress)
    }

    /// Resolves whether post-flush verification is active.
    #[must_use]
    pub fn should_verify_after(&self) -> bool {
        if self.no_verify_after {
            false
        } else {
            self.verify_after
        }
    }
}

#[cfg(test)]
pub(crate) fn default_fsindex_args(
    targets: Vec<PathBuf>,
    database: Option<PathBuf>,
) -> crate::args::FsindexArgs {
    crate::args::FsindexArgs {
        targets,
        database,
        journal_path: None,
        flush_deleted: false,
        source_name: None,
        resume: false,
        resume_journal: None,
        checksum: false,
        journal_only: false,
        batch_size: 50,
        quiet: true,
        one_file_system: false,
        fulltext: false,
        fulltext_max: "20k".to_string(),
        encrypt: false,
        password_file: None,
        password_stdin: false,
        full_provenance: false,
        allow_journal_errors: false,
    }
}

#[cfg(test)]
pub(crate) fn default_fsearch_args(
    database: PathBuf,
) -> crate::args::FsearchArgs {
    crate::args::FsearchArgs {
        database,
        query: Vec::new(),
        regex_path: None,
        regex_text: None,
        regex_name: None,
        glob_path: None,
        glob_text: None,
        glob_name: None,
        keyword_path: None,
        keyword_text: None,
        keyword_name: None,
        substring_path: None,
        substring_text: None,
        substring_name: None,
        context: None,
        name_glob: None,
        path_glob: None,
        keyword: Vec::new(),
        regex: None,
        source: None,
        mtime_after: None,
        mtime_before: None,
        ctime_after: None,
        ctime_before: None,
        size_min: None,
        size_max: None,
        entry_type: None,
        sort: crate::args::SearchSortField::Path,
        sort_desc: false,
        limit: None,
        format: crate::args::SearchOutputFormat::Path,
        password_file: None,
        password_stdin: false,
    }
}
