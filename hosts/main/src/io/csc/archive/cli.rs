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

//! Command-line interface definitions and dispatch for archive operations.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::journal::capture::{
    CapturedSource, CapturedTree, CommittedHardlinks, attach_environment,
};
use crate::journal::{
    JournalErrorRecord, JournalErrorStage, JournalSessionRecord,
    JournalWarningRecord, current_platform,
};
use crate::journal::{JournalReader, JournalWriter};
use clap::{Parser, Subcommand};
use ctb_io::file::apple_double::AppleReadOptions;
use ctb_io::file::{
    DiskPayloadSource, FileEntity, FileEntityKind, FileOrigin, LinkPath,
    MaterializeOptions, PathTraversalPolicy, PayloadSource, SandboxableDir,
    SymlinkValidationPolicy, TraversalOptions, path_has_trailing_slash,
    resolve_existing_ancestors,
};
use ctb_utilities::cli::ToolResult;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};

mod capture;
mod extract;
mod resume_and_validate;

use capture::*;
use extract::*;
use resume_and_validate::*;

#[derive(Debug, Clone, Parser)]
pub struct ArchiveArgs {
    #[command(subcommand)]
    pub command: ArchiveCommand,
}

#[derive(clap::Args, Debug, Clone, PartialEq, Eq, Default)]
pub struct ArchiveCreateOptions {
    /// Record full provenance environment information using slow environment detection
    /// (e.g. network discovery for public IP addresses and server time synchronization).
    #[arg(long)]
    pub full_provenance: bool,
    /// Require lossless source preservation, failing if the OS or filesystem cannot preserve source timestamps.
    #[arg(long)]
    pub strict: bool,
    /// Behavior when a source file is modified during capture.
    #[arg(long, value_enum, default_value_t = crate::args::SourceChangePolicy::Error)]
    pub on_source_change: crate::args::SourceChangePolicy,
    /// Stay on the current filesystem and do not cross mount boundaries.
    #[arg(short = 'x', long = "one-file-system")]
    pub one_file_system: bool,
    /// Optional AppleDouble, AppleSingle, and Windows ADS companion reading flags.
    #[command(flatten)]
    pub apple_read: crate::args::AppleReadCliArgs,
}

impl ArchiveCreateOptions {
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(
            !(self.strict
                && self.on_source_change
                    == crate::args::SourceChangePolicy::BestEffort),
            "Cannot combine --strict with --on-source-change best-effort"
        );
        Ok(())
    }
}

#[derive(Debug, Clone, Subcommand)]
pub enum ArchiveCommand {
    /// Create a self-contained uncompressed CSC archive.
    ///
    /// When writing to `-` (stdout) with shell redirection (for example,
    /// `> archive.cscarchive`), the shell truncates an existing target file
    /// before `ctb` starts; that truncation cannot be undone by the program.
    Create {
        /// Archive output path, or - for binary stdout.
        archive: PathBuf,
        #[arg(required_unless_present = "resume", conflicts_with = "resume", num_args = 1..)]
        sources: Vec<PathBuf>,
        /// Resume an interrupted file-output archive using its recorded sources.
        #[arg(long)]
        resume: bool,
        /// Retain source failures, continue capture, and report nonzero status.
        #[arg(long, conflicts_with = "resume")]
        continue_on_error: bool,
        /// Write as journal format (different magic bytes, omits stream or file bodies).
        #[arg(long)]
        journal: bool,
        #[command(flatten)]
        options: ArchiveCreateOptions,
    },
    /// List committed members and capture diagnostics.
    List { archive: PathBuf },
    /// Verify archive structure, checksums, and file contents without sources.
    Verify {
        archive: PathBuf,
        /// Reject archives that recorded inherent platform timestamp caveats during capture.
        #[arg(long, conflicts_with = "recover")]
        strict: bool,
        /// Allow verification of incomplete archives or archives containing capture errors.
        #[arg(
            long,
            alias = "salvage",
            alias = "allow-archive-errors",
            alias = "allow-journal-errors"
        )]
        recover: bool,
    },
    /// Extract a verified archive beneath a destination directory.
    Extract {
        archive: PathBuf,
        destination: PathBuf,
        /// Replace existing regular files atomically; merge existing directories.
        #[arg(long)]
        overwrite: bool,
        /// Preserve link targets verbatim, including targets outside destination.
        #[arg(long)]
        trust_symlink_targets: bool,
        /// Report filesystem metadata losses instead of requiring exact restoration.
        #[arg(long)]
        best_effort_metadata: bool,
        /// Require every timestamp check, including hard platform limits.
        #[arg(long)]
        strict: bool,
        /// Verify restored access times.
        #[arg(long)]
        check_atime: bool,
        /// Verify change times even where the platform cannot restore them.
        #[arg(long)]
        check_ctime: bool,
        /// Verify birth times even where the platform cannot restore them.
        #[arg(long)]
        check_birthtime: bool,
        /// Permit restoration of FIFOs and device nodes as special files.
        #[arg(long)]
        copy_specials_as_specials: bool,
        /// Extract committed members from incomplete archives or archives containing capture errors.
        #[arg(
            long,
            alias = "salvage",
            alias = "allow-archive-errors",
            alias = "allow-journal-errors"
        )]
        recover: bool,
        /// Optional AppleDouble, AppleSingle, and Windows ADS stream restoration flags.
        #[command(flatten)]
        apple_write: crate::args::AppleWriteCliArgs,
    },
}

pub fn run_archive(args: &ArchiveArgs) -> Result<ToolResult> {
    run_archive_with_stdout(args, None)
}

pub(crate) fn run_archive_with_stdout(
    args: &ArchiveArgs,
    stdout_override: Option<File>,
) -> Result<ToolResult> {
    match &args.command {
        ArchiveCommand::Create {
            archive,
            sources,
            resume,
            continue_on_error,
            journal,
            options: create_options,
        } => {
            create_options.validate()?;
            let _scope = if create_options.full_provenance {
                ctb_io_environment::GlobalEnvironmentScope::enter_full()
            } else {
                ctb_io_environment::GlobalEnvironmentScope::enter_fresh()
            };
            if *resume {
                ensure!(
                    !continue_on_error,
                    "Cannot combine --resume with --continue-on-error; capture diagnostics cannot be resolved by resume"
                );
                ensure!(
                    archive != Path::new("-"),
                    "Cannot resume archive output on stdout"
                );
                resume_archive_with_options(archive, *journal, create_options)?;
                return Ok(ToolResult::Immediate {
                    stdout: Vec::new(),
                    stderr: b"Archive resumed and completed.\n".to_vec(),
                    exit_code: 0,
                });
            }
            let stdout_handle = if archive == Path::new("-") {
                if let Some(ref file) = stdout_override {
                    Some(file.try_clone()?)
                } else {
                    clone_stdout_file()?
                }
            } else {
                None
            };
            if let Some(ref output) = stdout_handle {
                validate_output_identity(output, sources, &[])?;
            }
            let plan =
                plan_sources_with_options(sources, archive, create_options)?;
            let (error_count, warning_count, caveat_count, completed) =
                if archive == Path::new("-") {
                    if let Some(ref output) = stdout_handle {
                        validate_output_identity(
                            output,
                            sources,
                            &plan.members,
                        )?;
                    }
                    if let Some(file) = stdout_override {
                        let outcome = create_archive_with_options(
                            ForwardFileOutput(file),
                            sources,
                            archive,
                            &plan,
                            *continue_on_error,
                            None,
                            *journal,
                            create_options,
                        )?;
                        (
                            outcome.error_count,
                            outcome.warning_count,
                            outcome.caveat_count,
                            outcome.completed,
                        )
                    } else {
                        let outcome = create_archive_with_options(
                            std::io::stdout().lock(),
                            sources,
                            archive,
                            &plan,
                            *continue_on_error,
                            None,
                            *journal,
                            create_options,
                        )?;
                        (
                            outcome.error_count,
                            outcome.warning_count,
                            outcome.caveat_count,
                            outcome.completed,
                        )
                    }
                } else {
                    let mut options = OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::OpenOptionsExt;
                        options.mode(0o600);
                    }
                    let file = options.open(archive).with_context(|| {
                        format!("Cannot create {}", archive.display())
                    })?;
                    if let Err(error) =
                        validate_output_identity(&file, sources, &plan.members)
                    {
                        drop(file);
                        let _ = std::fs::remove_file(archive);
                        return Err(error);
                    }
                    let outcome = create_archive_with_options(
                        FileArchiveOutput::new(file),
                        sources,
                        archive,
                        &plan,
                        *continue_on_error,
                        None,
                        *journal,
                        create_options,
                    )?;
                    (
                        outcome.error_count,
                        outcome.warning_count,
                        outcome.caveat_count,
                        outcome.completed,
                    )
                };
            let non_caveat_warnings = warning_count.saturating_sub(caveat_count);
            let clean = completed
                && error_count == 0
                && if create_options.strict {
                    warning_count == 0
                } else if create_options.on_source_change
                    == crate::args::SourceChangePolicy::BestEffort
                {
                    true
                } else {
                    non_caveat_warnings == 0
                };
            Ok(ToolResult::Immediate {
                stdout: Vec::new(),
                stderr: if clean {
                    if warning_count == 0 {
                        b"Archive created.\n".to_vec()
                    } else if non_caveat_warnings == 0 {
                        format!(
                            "Archive created.\nRecorded {caveat_count} platform caveat warning(s).\n"
                        )
                        .into_bytes()
                    } else {
                        format!(
                            "Archive created.\nRecorded {warning_count} warning(s).\n"
                        )
                        .into_bytes()
                    }
                } else {
                    format!(
                        "Archive capture {}: {error_count} errors; {warning_count} warnings.\n",
                        if completed {
                            "finished with diagnostics"
                        } else {
                            "stopped incomplete"
                        }
                    )
                    .into_bytes()
                },
                exit_code: i32::from(!clean),
            })
        }
        ArchiveCommand::List { archive } => {
            let reader = JournalReader::recover(File::open(archive)?)?;
            validate_members(&reader)?;
            let mut output = String::new();
            use std::fmt::Write;
            for member in &reader.members {
                let size = match &member.entity.kind {
                    FileEntityKind::Regular { size, .. } => *size,
                    _ => 0,
                };
                let path = member
                    .entity
                    .identity
                    .relative_path
                    .as_deref()
                    .context("Archive member has no path")?;
                writeln!(
                    output,
                    "{}\t{size}\t{}",
                    member.entity.kind.entity_type().as_str(),
                    path.display()
                )?;
            }
            let mut diagnostics = String::new();
            if !reader.is_completed() {
                diagnostics.push_str(
                    "Archive is incomplete; listing committed members only.\n",
                );
            }
            for member in &reader.members {
                if let Err(error) =
                    crate::journal::stream::ensure_clean_metadata(
                        &member.entity,
                    )
                {
                    writeln!(
                        diagnostics,
                        "Member diagnostics {}: {error:#}",
                        member.entity.identity.display_path()
                    )?;
                }
            }
            for error in &reader.errors {
                writeln!(
                    diagnostics,
                    "Capture error ({:?}) {}: {}",
                    error.stage,
                    error.path.display(),
                    error.error_message
                )?;
            }
            for warning in &reader.warnings {
                let label = if warning.is_platform_caveat() {
                    "Capture caveat"
                } else {
                    "Capture warning"
                };
                writeln!(
                    diagnostics,
                    "{label} ({}): {}",
                    warning.code, warning.message
                )?;
            }
            if reader.has_diagnostics() {
                writeln!(
                    diagnostics,
                    "Capture errors: {}; warnings: {}. Archive is not a clean capture.",
                    reader.errors.len(),
                    reader.warnings.len()
                )?;
            }
            Ok(ToolResult::Immediate {
                stdout: output.into_bytes(),
                stderr: diagnostics.into_bytes(),
                exit_code: i32::from(
                    !(reader.is_completed() && !reader.has_diagnostics()),
                ),
            })
        }
        ArchiveCommand::Verify {
            archive,
            strict,
            recover,
        } => {
            let reader = if *recover {
                JournalReader::read(
                    File::open(archive)?,
                    crate::journal::ReadMode::Recover,
                    &ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
                )?
            } else {
                JournalReader::new(File::open(archive)?)?
            };
            if *recover {
                reader.verify_recover()?;
            } else if *strict {
                reader.verify_self_contained_strict()?;
            } else {
                reader.verify_self_contained()?;
            }
            validate_members(&reader)?;
            let mut diagnostics = String::new();
            use std::fmt::Write;
            let member_diagnostics =
                append_reader_diagnostics(&reader, &mut diagnostics)?;
            if *recover
                && (!reader.is_completed()
                    || reader.has_diagnostics()
                    || member_diagnostics > 0)
            {
                writeln!(
                    diagnostics,
                    "Archive verified in recover mode (incomplete: {}; errors: {}; warnings: {}; member_diagnostics: {}). Archive is not a clean capture.",
                    !reader.is_completed(),
                    reader.errors.len(),
                    reader.warnings.len(),
                    member_diagnostics
                )?;
                Ok(ToolResult::Immediate {
                    stdout: b"Archive verified (with diagnostics).\n".to_vec(),
                    stderr: diagnostics.into_bytes(),
                    exit_code: 1,
                })
            } else {
                Ok(ToolResult::Immediate {
                    stdout: b"Archive verified.\n".to_vec(),
                    stderr: diagnostics.into_bytes(),
                    exit_code: 0,
                })
            }
        }
        ArchiveCommand::Extract {
            archive,
            destination,
            overwrite,
            trust_symlink_targets,
            best_effort_metadata,
            strict,
            check_atime,
            check_ctime,
            check_birthtime,
            copy_specials_as_specials,
            recover,
            apple_write,
        } => {
            let reader = if *recover {
                JournalReader::read(
                    File::open(archive)?,
                    crate::journal::ReadMode::Recover,
                    &ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
                )?
            } else if *best_effort_metadata && !*strict {
                JournalReader::read(
                    File::open(archive)?,
                    crate::journal::ReadMode::Complete,
                    &ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
                )?
            } else {
                JournalReader::new(File::open(archive)?)?
            };
            let (apple_write_mode, apple_single_write_extension) =
                apple_write.resolve(*best_effort_metadata && !*strict)?;
            let options = MaterializeOptions {
                strict_lossless: *strict || !best_effort_metadata,
                check_atime: *strict || *check_atime,
                check_ctime: *strict
                    || *check_ctime
                    || (cfg!(windows)
                        && !ctb_utilities::environment::is_wine()),
                check_birthtime: *strict || *check_birthtime || cfg!(windows),
                existing_entry_policy: if *overwrite {
                    ctb_io::file::ExistingEntryPolicy::Replace
                } else {
                    ctb_io::file::ExistingEntryPolicy::Refuse
                },
                force_overwrite: true,
                symlink_policy: if *trust_symlink_targets {
                    SymlinkValidationPolicy::PreserveVerbatim
                } else {
                    SymlinkValidationPolicy::RejectEscapingSymlinks
                },
                path_policy: PathTraversalPolicy::StrictSandboxed,
                copy_specials: *copy_specials_as_specials,
                apple_write_mode,
                apple_single_write_extension,
                ..Default::default()
            };
            if (*strict || *check_ctime) && !*recover {
                reader.verify_self_contained_strict()?;
            }
            let extraction_losses =
                extract_archive(&reader, destination, &options, *recover)?;
            let mut diagnostics = String::new();
            use std::fmt::Write;
            let member_diagnostics =
                append_reader_diagnostics(&reader, &mut diagnostics)?;
            for loss in &extraction_losses {
                writeln!(diagnostics, "Extraction loss: {loss}")?;
            }
            if *recover
                && (!reader.is_completed()
                    || reader.has_diagnostics()
                    || member_diagnostics > 0
                    || !extraction_losses.is_empty())
            {
                writeln!(
                    diagnostics,
                    "Archive extracted in recover mode (incomplete: {}; errors: {}; warnings: {}; member_diagnostics: {}; extraction_losses: {}). Archive is not a clean capture.",
                    !reader.is_completed(),
                    reader.errors.len(),
                    reader.warnings.len(),
                    member_diagnostics,
                    extraction_losses.len()
                )?;
                Ok(ToolResult::Immediate {
                    stdout: b"Archive extracted (with diagnostics).\n".to_vec(),
                    stderr: diagnostics.into_bytes(),
                    exit_code: 1,
                })
            } else {
                Ok(ToolResult::Immediate {
                    stdout: b"Archive extracted.\n".to_vec(),
                    stderr: diagnostics.into_bytes(),
                    exit_code: 0,
                })
            }
        }
    }
}

#[derive(Debug)]
struct SourceMember {
    source: PathBuf,
    relative: PathBuf,
}

#[derive(Default)]
struct SourcePlan {
    members: Vec<SourceMember>,
    diagnostics: Vec<JournalErrorRecord>,
    tree: CapturedTree,
}

fn archive_apple_read_options() -> AppleReadOptions {
    AppleReadOptions {
        read_apple_double_alongside: false,
        read_apple_double_zip: false,
        read_apple_double_netatalk: false,
        read_apple_single_without_extension: false,
        read_apple_single: false,
        read_apple_single_as: false,
        read_apple_single_asf: false,
        read_windows_ads_alongside: false,
    }
}

fn validate_output_path_overlap(
    output_path: &Path,
    sources: &[PathBuf],
) -> Result<()> {
    let output = resolve_existing_ancestors(output_path)?;
    let working_directory = std::env::current_dir()?;
    for source in sources {
        let absolute = working_directory.join(source);
        let resolved = resolve_existing_ancestors(&absolute)?;
        ensure!(
            output != resolved && !output.starts_with(&resolved),
            "Archive output overlaps a source: {}",
            source.display()
        );
    }
    Ok(())
}

fn plan_sources(sources: &[PathBuf], archive: &Path) -> Result<SourcePlan> {
    plan_sources_with_options(
        sources,
        archive,
        &ArchiveCreateOptions::default(),
    )
}

fn plan_sources_with_options(
    sources: &[PathBuf],
    archive: &Path,
    options: &ArchiveCreateOptions,
) -> Result<SourcePlan> {
    options.validate()?;
    ensure!(!sources.is_empty(), "At least one source is required");
    if archive != Path::new("-") {
        validate_output_path_overlap(archive, sources)?;
    }
    let working_directory = std::env::current_dir()?;
    let apple_read_options = options.apple_read.resolve();
    let best_effort_source_change =
        options.on_source_change == crate::args::SourceChangePolicy::BestEffort;
    let mut plan = SourcePlan::default();
    let mut names = HashSet::new();
    for source in sources {
        let absolute = working_directory.join(source);
        let metadata = match std::fs::symlink_metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(error) => {
                plan.diagnostics.push(JournalErrorRecord::from_error(
                    &absolute,
                    JournalErrorStage::MetadataRead,
                    &error.into(),
                ));
                continue;
            }
        };
        let prefix = if metadata.is_dir() && path_has_trailing_slash(source) {
            PathBuf::from(".")
        } else {
            PathBuf::from(source.file_name().context("Source has no basename; use a trailing slash for a directory root")?)
        };
        if metadata.is_dir() {
            let relative = normalized_member(&prefix)?;
            ensure!(
                names.insert(relative.clone()),
                "Duplicate archive member: {}",
                relative.display()
            );
            plan.members.push(SourceMember {
                source: absolute.clone(),
                relative,
            });
            let traversal_options = TraversalOptions::new()
                .error_policy(ctb_io::file::OnTraversalError::Capture)
                .one_file_system(options.one_file_system)
                .apple_read_options(apple_read_options);
            let mut directories =
                ctb_io::file::traverse_dir(&absolute, traversal_options)?
                    .directories()?;
            while let Some(directory) = directories.next() {
                let directory = directory?;
                if !directory.errors.is_empty() {
                    let error = anyhow::anyhow!(
                        "Source traversal errors: {}",
                        directory.errors.join("; ")
                    );
                    plan.diagnostics.push(JournalErrorRecord::from_error(
                        &directory.path,
                        JournalErrorStage::Traversal,
                        &error,
                    ));
                    plan.members
                        .retain(|member| member.source != directory.path);
                    continue;
                }
                let snapshot = ctb_io::file::payload::SourceSnapshot::capture(
                    &directory.path,
                    best_effort_source_change,
                )?;
                plan.tree.retain(&snapshot);
                let entries = match directories.read_directory(&directory, Ok) {
                    Ok(entries) => entries,
                    Err(error) => {
                        plan.diagnostics.push(JournalErrorRecord::from_error(
                            &directory.path,
                            JournalErrorStage::Traversal,
                            &error,
                        ));
                        plan.members
                            .retain(|member| member.source != directory.path);
                        continue;
                    }
                };
                for item in entries {
                    if !item.errors.is_empty() {
                        let error = anyhow::anyhow!(
                            "Source traversal errors: {}",
                            item.errors.join("; ")
                        );
                        plan.diagnostics.push(JournalErrorRecord::from_error(
                            &item.path,
                            JournalErrorStage::Traversal,
                            &error,
                        ));
                        plan.members
                            .retain(|member| member.source != item.path);
                        continue;
                    }
                    let relative = normalized_member(
                        &prefix.join(item.path.strip_prefix(&absolute)?),
                    )?;
                    ensure!(
                        names.insert(relative.clone()),
                        "Duplicate archive member: {}",
                        relative.display()
                    );
                    plan.members.push(SourceMember {
                        source: item.path,
                        relative,
                    });
                }
                snapshot.retain_changes(snapshot.validate()?)?;
            }
        } else {
            let relative = normalized_member(&prefix)?;
            ensure!(
                names.insert(relative.clone()),
                "Duplicate archive member: {}",
                relative.display()
            );
            plan.members.push(SourceMember {
                source: absolute,
                relative,
            });
        }
    }
    Ok(plan)
}

fn normalized_member(path: &Path) -> Result<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(value) => normalized.push(value),
            Component::CurDir => {}
            _ => bail!("Unsafe archive member path: {}", path.display()),
        }
    }
    let bytes = path.as_os_str().as_encoded_bytes();
    ensure!(
        !bytes.contains(&0)
            && !bytes.starts_with(b"\\")
            && bytes.get(1) != Some(&b':'),
        "Invalid archive member prefix: {}",
        path.display()
    );
    if normalized.as_os_str().is_empty() {
        normalized.push(".");
    }
    Ok(normalized)
}

fn clone_stdout_file() -> Result<Option<File>> {
    #[cfg(unix)]
    {
        use std::os::fd::AsFd;
        Ok(Some(File::from(
            std::io::stdout().as_fd().try_clone_to_owned()?,
        )))
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsHandle;
        Ok(Some(File::from(
            std::io::stdout().as_handle().try_clone_to_owned()?,
        )))
    }
    #[cfg(not(any(unix, windows)))]
    {
        Ok(None)
    }
}

fn metadata_is_symlink_or_reparse(metadata: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        metadata.file_type().is_symlink()
            || (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

fn try_query_followed_file_identity(
    path: &Path,
) -> Result<Option<ctb_io::file::InodeKey>> {
    #[cfg(unix)]
    {
        match std::fs::metadata(path) {
            Ok(meta) => {
                ctb_io::file::extract_file_identity(path, &meta).map(Some)
            }
            Err(_) => Ok(None),
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_READ_ATTRIBUTES: u32 = 0x0080;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        let Ok(file) = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
        else {
            return Ok(None);
        };
        ctb_io::file::try_query_open_file_identity(&file)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Ok(None)
    }
}

fn ensure_path_not_same_output(
    path: &Path,
    output_key: &ctb_io::file::InodeKey,
) -> Result<()> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(());
        }
        Err(error) => return Err(error.into()),
    };
    let source_key = ctb_io::file::extract_file_identity(path, &metadata)?;
    ensure!(
        &source_key != output_key,
        "Archive output is included in the source tree: {}",
        path.display()
    );
    if metadata_is_symlink_or_reparse(&metadata) {
        if let Some(followed_key) = try_query_followed_file_identity(path)? {
            ensure!(
                &followed_key != output_key,
                "Archive output is included in the source tree: {}",
                path.display()
            );
        }
        if let Ok(resolved_target) = std::fs::canonicalize(path) {
            if let Ok(target_key) =
                ctb_io::file::query_file_identity(&resolved_target)
            {
                ensure!(
                    &target_key != output_key,
                    "Archive output is included in the source tree: {}",
                    path.display()
                );
            }
        }
        let mut current = path.to_path_buf();
        for _ in 0_u8..64_u8 {
            let Ok(link_target) = std::fs::read_link(&current) else {
                break;
            };
            let next = if link_target.is_absolute() {
                link_target
            } else if let Some(parent) = current.parent() {
                parent.join(link_target)
            } else {
                link_target
            };
            let Ok(next_meta) = std::fs::symlink_metadata(&next) else {
                break;
            };
            let next_key =
                ctb_io::file::extract_file_identity(&next, &next_meta)?;
            ensure!(
                &next_key != output_key,
                "Archive output is included in the source tree: {}",
                path.display()
            );
            if !metadata_is_symlink_or_reparse(&next_meta) {
                break;
            }
            current = next;
        }
    }
    Ok(())
}

fn validate_output_identity(
    output: &File,
    sources: &[PathBuf],
    plan: &[SourceMember],
) -> Result<()> {
    if let Some(output_path) = ctb_io::file::try_query_open_file_path(output) {
        validate_output_path_overlap(&output_path, sources)?;
    }
    if let Some(output_key) =
        ctb_io::file::try_query_open_file_identity(output)?
    {
        let working_directory = std::env::current_dir()?;
        for source in sources {
            let absolute = working_directory.join(source);
            ensure_path_not_same_output(&absolute, &output_key)?;
        }
        for member in plan {
            ensure_path_not_same_output(&member.source, &output_key)?;
        }
    }
    Ok(())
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
    use crate::args::default_verify_args;
    use crate::verifier::run_csc_verify;
    use ctb_formats_dcstring::DcMstring;
    use std::io::Read;

    #[derive(Clone, Copy)]
    enum CaptureFault {
        None,
        Capture,
        Open,
        Read,
        Finish,
        Warning,
    }

    struct FaultCapture {
        path: PathBuf,
        fault: CaptureFault,
        opened: Vec<PathBuf>,
    }

    impl CaptureSource for FaultCapture {
        fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
            if path == self.path && matches!(self.fault, CaptureFault::Capture)
            {
                bail!("injected metadata capture failure");
            }
            let mut source = FilesystemCapture::default().capture(path)?;
            if path == self.path && matches!(self.fault, CaptureFault::Warning)
            {
                let mut stream = ctb_io::file::AttachedStream::from_data(
                    None,
                    ctb_io::file::StreamKind::infer_from_name(b"fixture"),
                    Vec::new(),
                )?;
                stream
                    .entity
                    .metadata
                    .warnings
                    .push("injected recursive warning".to_owned());
                source.entity.streams.push(stream);
            }
            Ok(source)
        }
        fn open(&mut self, path: &Path) -> Result<Box<dyn PayloadSource>> {
            self.opened.push(path.to_path_buf());
            if path == self.path {
                if matches!(self.fault, CaptureFault::Open) {
                    bail!("injected payload open failure");
                }
                if matches!(
                    self.fault,
                    CaptureFault::Read | CaptureFault::Finish
                ) {
                    return Ok(Box::new(FaultPayload {
                        source: DiskPayloadSource::open(path)?,
                        bytes: 0,
                        finish_failure: matches!(
                            self.fault,
                            CaptureFault::Finish
                        ),
                    }));
                }
            }
            Ok(Box::new(DiskPayloadSource::open(path)?))
        }
    }

    struct FaultPayload {
        source: DiskPayloadSource,
        bytes: usize,
        finish_failure: bool,
    }

    impl Read for FaultPayload {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            if !self.finish_failure && self.bytes >= 32_768 {
                return Err(std::io::Error::other(
                    "injected source read failure after buffer boundary",
                ));
            }
            let limit = if self.finish_failure {
                buffer.len()
            } else {
                buffer.len().min(32_768_usize.saturating_sub(self.bytes))
            };
            let count =
                self.source.read(buffer.get_mut(..limit).ok_or_else(
                    || std::io::Error::other("Invalid test read limit"),
                )?)?;
            self.bytes = self.bytes.saturating_add(count);
            Ok(count)
        }
    }

    impl Seek for FaultPayload {
        fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
            self.source.seek(position)
        }
    }

    impl PayloadSource for FaultPayload {
        fn bind_snapshot(
            &mut self,
            snapshot: &ctb_io::file::payload::SourceSnapshot,
        ) -> Result<()> {
            self.source.bind_snapshot(snapshot)
        }
        fn total_size(&self) -> u64 {
            self.source.total_size()
        }
        fn extents(&self) -> &[ctb_io::file::Extent] {
            self.source.extents()
        }
        fn finish(&mut self) -> Result<Vec<String>> {
            if self.finish_failure {
                bail!("injected source finish failure");
            }
            self.source.finish()
        }
    }

    #[derive(Clone, Default)]
    struct ForwardOutput(std::rc::Rc<std::cell::RefCell<Vec<u8>>>);

    impl Write for ForwardOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl ArchiveOutput for ForwardOutput {}

    #[derive(Clone, Copy, Debug)]
    enum OutputFault {
        Write,
        WriteZero,
        Flush,
        Sync,
        Rollback,
        Diagnostic,
    }

    struct FaultOutput {
        output: FileArchiveOutput,
        fault: OutputFault,
        started: bool,
        rolled_back: bool,
    }

    impl Write for FaultOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.started && matches!(self.fault, OutputFault::Write)
                || self.rolled_back
                    && matches!(self.fault, OutputFault::Diagnostic)
            {
                return Err(std::io::Error::other(
                    "injected sink write failure",
                ));
            }
            if self.started && matches!(self.fault, OutputFault::WriteZero) {
                return Ok(0);
            }
            self.output.write(bytes)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            if self.started && matches!(self.fault, OutputFault::Flush) {
                return Err(std::io::Error::other(
                    "injected sink flush failure",
                ));
            }
            self.output.flush()
        }
    }

    impl ArchiveOutput for FaultOutput {
        fn checkpoint(&mut self) -> Result<Option<u64>> {
            let position = self.output.checkpoint()?;
            self.started = true;
            Ok(position)
        }
        fn rollback(&mut self, position: u64) -> Result<()> {
            if matches!(self.fault, OutputFault::Rollback) {
                bail!("injected rollback failure");
            }
            self.output.rollback(position)?;
            self.rolled_back = true;
            Ok(())
        }
        fn sync(&mut self) -> Result<()> {
            if self.started && matches!(self.fault, OutputFault::Sync) {
                bail!("injected sink sync failure");
            }
            self.output.sync()
        }
    }

    static DEFAULT_CREATE_OPTIONS: ArchiveCreateOptions =
        ArchiveCreateOptions {
            full_provenance: false,
            strict: false,
            on_source_change: crate::args::SourceChangePolicy::Error,
            one_file_system: false,
            apple_read: crate::args::AppleReadCliArgs {
                read_apple_double: None,
                read_apple_double_alongside: false,
                no_read_apple_double_alongside: false,
                read_apple_double_zip: false,
                read_apple_double_netatalk: false,
                read_apple_single: false,
                read_apple_single_without_extension: false,
                no_read_apple_single: false,
                read_apple_single_with_extension: Vec::new(),
                read_windows_ads: false,
                no_read_windows_ads: false,
            },
        };

    fn capture_request<'a>(
        sources: &'a [PathBuf],
        archive: &'a Path,
        plan: &'a SourcePlan,
        continue_on_error: bool,
    ) -> CaptureRequest<'a> {
        CaptureRequest {
            sources,
            archive,
            plan,
            continue_on_error,
            recovered: None,
            journal: false,
            options: &DEFAULT_CREATE_OPTIONS,
        }
    }


    #[crate::ctb_test]
    fn archive_planning_diagnostics_continue_and_default_stop() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let missing = temporary.path().join("missing");
        let good = temporary.path().join("good");
        std::fs::write(&good, b"good contents")?;
        for continue_on_error in [false, true] {
            let path = temporary
                .path()
                .join(format!("{continue_on_error}.cscarchive"));
            let result = run_archive(&ArchiveArgs {
                command: ArchiveCommand::Create {
                    archive: path.clone(),
                    sources: vec![missing.clone(), good.clone()],
                    resume: false,
                    continue_on_error,
                    journal: false,
                    options: ArchiveCreateOptions::default(),
                },
            })?;
            ensure!(
                matches!(result, ToolResult::Immediate { exit_code: 1, stderr, stdout }
                if stdout.is_empty() && !String::from_utf8_lossy(&stderr).contains("Archive created."))
            );
            let reader = JournalReader::recover(File::open(&path)?)?;
            ensure!(
                reader.errors.len() == 1
                    && reader
                        .errors
                        .first()
                        .context("Missing diagnostic")?
                        .path
                        == missing
            );
            ensure!(
                reader.errors.first().context("Missing diagnostic")?.stage
                    == JournalErrorStage::MetadataRead
            );
            ensure!(reader.is_completed() == continue_on_error);
            ensure!(reader.members.len() == usize::from(continue_on_error));
            ensure!(reader.verify().is_err());
            if continue_on_error {
                reader.verify_integrity()?;
            }
            let before = std::fs::read(&path)?;
            ensure!(resume_archive(&path, false).is_err());
            ensure!(std::fs::read(&path)? == before);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_safety_failures_never_continue() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        let source_file = source.join("data.txt");
        std::fs::write(&source_file, b"important source payload")?;
        for sources in
            [vec![source.clone()], vec![source.clone(), source.clone()]]
        {
            let archive = if sources.len() == 1 {
                source.join("overlap.cscarchive")
            } else {
                temporary.path().join("duplicate.cscarchive")
            };
            ensure!(
                run_archive(&ArchiveArgs {
                    command: ArchiveCommand::Create {
                        archive: archive.clone(),
                        sources,
                        resume: false,
                        continue_on_error: true,
                        journal: false,
                        options: ArchiveCreateOptions::default(),
                    }
                })
                .is_err()
            );
            ensure!(!archive.exists());
        }

        // Redirected stdout (`-`) overlapping source file, file inside source directory,
        // hardlink to source file, or symlink source pointing to redirected output must fail
        // before emitting a single archive byte.
        let nested_dir = source.join("nested");
        std::fs::create_dir(&nested_dir)?;
        let nested_out = nested_dir.join("redirected.cscarchive");
        std::fs::write(&nested_out, b"")?;

        let hardlink_out = temporary.path().join("hardlink_out.cscarchive");
        std::fs::hard_link(&source_file, &hardlink_out)?;

        let symlink_target_out =
            temporary.path().join("symlink_target_out.cscarchive");
        std::fs::write(&symlink_target_out, b"untouched output")?;
        let symlink_source = temporary.path().join("symlink_source");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&symlink_target_out, &symlink_source)?;
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(
            &symlink_target_out,
            &symlink_source,
        )?;
        let symlink_created =
            std::fs::symlink_metadata(&symlink_source).is_ok();
        #[cfg(windows)]
        if !symlink_created {
            assert!(
                ctb_io_environment::is_wine(),
                "Expected symlink_file to create symlink on native Windows"
            );
        }
        #[cfg(not(windows))]
        assert!(symlink_created);

        for continue_on_error in [false, true] {
            // 1. Redirected stdout is the source file itself (opened without truncation here to
            //    verify zero bytes are written by ctb; note shell `>` truncates before exec).
            let out_handle =
                OpenOptions::new().write(true).open(&source_file)?;
            ensure!(
                run_archive_with_stdout(
                    &ArchiveArgs {
                        command: ArchiveCommand::Create {
                            archive: PathBuf::from("-"),
                            sources: vec![source_file.clone()],
                            resume: false,
                            continue_on_error,
                            journal: false,
                            options: ArchiveCreateOptions::default(),
                        },
                    },
                    Some(out_handle)
                )
                .is_err()
            );
            ensure!(
                std::fs::read(&source_file)? == b"important source payload"
            );

            // 2. Redirected stdout is inside a source directory.
            let out_handle =
                OpenOptions::new().write(true).open(&nested_out)?;
            ensure!(
                run_archive_with_stdout(
                    &ArchiveArgs {
                        command: ArchiveCommand::Create {
                            archive: PathBuf::from("-"),
                            sources: vec![source.clone()],
                            resume: false,
                            continue_on_error,
                            journal: false,
                            options: ArchiveCreateOptions::default(),
                        },
                    },
                    Some(out_handle)
                )
                .is_err()
            );
            ensure!(std::fs::read(&nested_out)?.is_empty());

            // 3. Redirected stdout is a hardlink to a source file.
            let out_handle =
                OpenOptions::new().write(true).open(&hardlink_out)?;
            ensure!(
                run_archive_with_stdout(
                    &ArchiveArgs {
                        command: ArchiveCommand::Create {
                            archive: PathBuf::from("-"),
                            sources: vec![source_file.clone()],
                            resume: false,
                            continue_on_error,
                            journal: false,
                            options: ArchiveCreateOptions::default(),
                        },
                    },
                    Some(out_handle)
                )
                .is_err()
            );
            ensure!(
                std::fs::read(&source_file)? == b"important source payload"
            );

            // 4. Source is a symlink pointing to the redirected stdout file.
            #[cfg(any(unix, windows))]
            if symlink_created {
                let out_handle =
                    OpenOptions::new().write(true).open(&symlink_target_out)?;
                ensure!(
                    run_archive_with_stdout(
                        &ArchiveArgs {
                            command: ArchiveCommand::Create {
                                archive: PathBuf::from("-"),
                                sources: vec![symlink_source.clone()],
                                resume: false,
                                continue_on_error,
                                journal: false,
                                options: ArchiveCreateOptions::default(),
                            },
                        },
                        Some(out_handle)
                    )
                    .is_err()
                );
                ensure!(
                    std::fs::read(&symlink_target_out)? == b"untouched output"
                );
            }
        }

        // Valid redirected stdout to an external file succeeds and produces a verifiable archive.
        let valid_stdout_archive =
            temporary.path().join("valid_stdout.cscarchive");
        let valid_handle = File::create(&valid_stdout_archive)?;
        let res = run_archive_with_stdout(
            &ArchiveArgs {
                command: ArchiveCommand::Create {
                    archive: PathBuf::from("-"),
                    sources: vec![source_file.clone()],
                    resume: false,
                    continue_on_error: false,
                    journal: false,
                    options: ArchiveCreateOptions::default(),
                },
            },
            Some(valid_handle),
        )?;
        ensure!(matches!(res, ToolResult::Immediate { exit_code: 0, .. }));
        let reader = JournalReader::new(File::open(&valid_stdout_archive)?)?;
        reader.verify_self_contained()?;
        ensure!(reader.members.len() == 1);

        Ok(())
    }


    #[crate::ctb_test]
    fn archive_stdout_argument_parsing() -> Result<()> {
        let args =
            ArchiveArgs::try_parse_from(["archive", "create", "-", "source/"])?;
        ensure!(
            matches!(args.command, ArchiveCommand::Create { archive, sources, resume: false, continue_on_error: false, journal: false, .. }
            if archive == Path::new("-") && sources == vec![PathBuf::from("source/")])
        );
        ensure!(
            ArchiveArgs::try_parse_from([
                "archive",
                "create",
                "output",
                "--resume",
                "--continue-on-error"
            ])
            .is_err()
        );
        let stdout_resume = ArchiveArgs::try_parse_from([
            "archive", "create", "-", "--resume",
        ])?;
        ensure!(run_archive(&stdout_resume).is_err());
        let extract_recover = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--recover",
        ])?;
        ensure!(matches!(
            extract_recover.command,
            ArchiveCommand::Extract {
                recover: true,
                best_effort_metadata: false,
                strict: false,
                ..
            }
        ));
        let targeted = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--check-birthtime",
        ])?;
        ensure!(matches!(
            targeted.command,
            ArchiveCommand::Extract {
                check_birthtime: true,
                check_atime: false,
                check_ctime: false,
                best_effort_metadata: false,
                strict: false,
                ..
            }
        ));
        let full = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--strict",
            "--best-effort-metadata",
        ])?;
        ensure!(matches!(
            full.command,
            ArchiveCommand::Extract {
                strict: true,
                best_effort_metadata: true,
                ..
            }
        ));
        let extract_salvage = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--salvage",
        ])?;
        ensure!(matches!(
            extract_salvage.command,
            ArchiveCommand::Extract { recover: true, .. }
        ));
        let extract_errors = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--allow-archive-errors",
        ])?;
        ensure!(matches!(
            extract_errors.command,
            ArchiveCommand::Extract { recover: true, .. }
        ));
        let extract_jerrors = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "test.cscarchive",
            "dest/",
            "--allow-journal-errors",
        ])?;
        ensure!(matches!(
            extract_jerrors.command,
            ArchiveCommand::Extract { recover: true, .. }
        ));
        let verify_recover = ArchiveArgs::try_parse_from([
            "archive",
            "verify",
            "test.cscarchive",
            "--recover",
        ])?;
        ensure!(matches!(
            verify_recover.command,
            ArchiveCommand::Verify { recover: true, .. }
        ));
        Ok(())
    }
}
