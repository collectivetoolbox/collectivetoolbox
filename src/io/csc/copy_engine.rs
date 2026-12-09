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

//! Core file copying engine with sparse support, atomic temp writes, and strict verification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::args::{CscArgs, SourceChangePolicy};
use crate::journal::capture::{
    CapturedPayload, CapturedSource, CommittedHardlinks, hash_primary,
    open_payload,
};
use crate::journal::{JournalErrorRecord, JournalErrorStage, StateJournal};
use crate::path_resolution::ResolvedCopyTask;
use ctb_io::file::entity::{FileEntity, FileEntityKind};
use ctb_io::file::link_path::LinkPath;
use ctb_io::file::materializer::{
    MaterializeOptions, apply_entity_metadata_ext, materialize_entity,
};
use ctb_io::file::path_policy::{PathTraversalPolicy, SymlinkValidationPolicy};
use ctb_io::file::payload::{Extent, PayloadSource};
use ctb_io::file::sandboxable_dir::SandboxableDir;
use ctb_io::file::streams::write_streams;
use ctb_io::file::verifier::{
    try_drop_system_caches, verify_captured_source_entity_ext,
    verify_materialized_entity_ext,
};
use ctb_io::file::{query_block_device_size, verify_directory_filenames_exact};
use std::io::{Read, Seek, SeekFrom};
#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::time::{SystemTime, UNIX_EPOCH};

/// Summary stats from a copy run.
#[derive(Debug, Clone, Default)]
pub struct CopyStats {
    pub files_copied: u64,
    pub files_failed: u64,
    pub files_skipped_identical: u64,
    pub bytes_copied: u64,
    pub dirs_created: u64,
    pub symlinks_created: u64,
    pub hardlinks_created: u64,
    pub special_files_created: u64,
    pub special_files_skipped: u64,
    pub files_verified: u64,
    pub(crate) copied_entities: Vec<(PathBuf, PathBuf, FileEntity)>,
}

/// Deferred symlink to materialize in Pass 2.
struct DeferredSymlink {
    src_path: PathBuf,
    dest_path: PathBuf,
    entity: FileEntity,
    sandbox: std::sync::Arc<SandboxableDir>,
    snapshot: ctb_io::file::payload::SourceSnapshot,
}

/// Deferred directory metadata fixup item for Pass 3.
struct DeferredDirFixup {
    src_path: PathBuf,
    dest_path: PathBuf,
    sandbox: std::sync::Arc<SandboxableDir>,
    dir_entity: FileEntity,
    expected_filenames: Vec<Vec<u8>>,
    snapshot: ctb_io::file::payload::SourceSnapshot,
}

/// Records an item failure and either swallows it under `--continue-on-error` or
/// marks the journal failed and aborts.
fn handle_item_error(
    src_path: &Path,
    stage: JournalErrorStage,
    err: anyhow::Error,
    args: &CscArgs,
    journal: &mut StateJournal,
    stats: &mut CopyStats,
) -> Result<Option<PathBuf>> {
    let err_record = JournalErrorRecord::from_error(src_path, stage, &err);
    let error_message = &err_record.error_message;
    journal.record_error(&err_record).with_context(|| {
        format!("Failed to journal copy failure: {error_message}")
    })?;
    if args.continue_on_error {
        warn_fmt!("Failed to copy {}: {}", src_path.display(), error_message);
        stats.files_failed = stats.files_failed.saturating_add(1);
        Ok(None)
    } else {
        journal.mark_failed(error_message).with_context(|| {
            format!("Failed to mark failed copy: {error_message}")
        })?;
        Err(err)
    }
}

fn record_entity_warnings(
    entity: &FileEntity,
    journal: &mut StateJournal,
) -> Result<()> {
    crate::journal::capture::visit_warnings(entity, &mut |entity, warning| {
        journal.record_warning("FileReadWarning", warning)?;
        warn_fmt!("{}: {}", entity.identity.display_path(), warning);
        Ok(())
    })
}

/// Runs the complete copy pipeline across all tasks using descriptor-safe, multi-pass copying.
fn validate_filesystem_known(
    path: &Path,
    fs_type: Option<&str>,
    args: &CscArgs,
) -> Result<()> {
    if !args.best_effort_metadata && !args.allow_unknown_fs {
        if let Some(fs) = fs_type {
            if fs == "unknown" {
                anyhow::bail!(
                    "Cannot detect filesystem type for '{}'. Pass --best-effort-metadata or --allow-unknown-fs to proceed.",
                    path.display()
                );
            }
        } else {
            anyhow::bail!(
                "Cannot detect filesystem type for '{}'. Pass --best-effort-metadata or --allow-unknown-fs to proceed.",
                path.display()
            );
        }
    }
    Ok(())
}

pub fn execute_copy_pipeline(
    tasks: &[ResolvedCopyTask],
    args: &CscArgs,
    journal: &mut StateJournal,
    progress: &Progress,
) -> Result<CopyStats> {
    crate::path_resolution::validate_task_overlap(tasks)?;
    let mut stats = CopyStats::default();
    let mut hardlink_map = CommittedHardlinks::default();
    let mut captured_tree = crate::journal::capture::CapturedTree::default();
    let mut deferred_dirs: Vec<DeferredDirFixup> = Vec::new();
    let mut deferred_symlinks: Vec<DeferredSymlink> = Vec::new();
    let mut files_to_verify: Vec<(PathBuf, PathBuf, FileEntity)> = Vec::new();

    if !args.copy_specials_as_specials
        && !args.copy_block_devices_as_regular_files
        && !args.copy_fifos_as_regular_files
    {
        progress.message(
            "Notice: Special files (FIFOs, device nodes, sockets) will be skipped by default. Pass --copy-specials-as-specials to preserve them.",
        );
        journal.record_warning(
            "SpecialFilesSkippedByDefault",
            "Special files (FIFOs, device nodes, sockets) are skipped by default. Pass --copy-specials-as-specials to preserve them.",
        )?;
    }
    if args.best_effort_metadata {
        journal.record_warning(
            "BestEffortMetadata",
            "Best-effort metadata enabled: non-fatal metadata write errors or timestamp precision differences may be tolerated.",
        )?;
    }

    let mut uncommitted_count: usize = 0;
    let copy_task = progress.start_files_task("Copying", None, None);

    let strict_lossless = args.strict || !args.best_effort_metadata;
    let (apple_write_mode, apple_single_write_extension) =
        args.resolve_apple_write_mode()?;
    let apple_read_options = args.resolve_apple_read_options();
    let options = MaterializeOptions {
        dry_run: args.dry_run,
        strict_lossless,
        check_atime: args.should_check_atime(),
        check_ctime: args.should_check_ctime(),
        check_birthtime: args.should_check_birthtime(),
        symlink_policy: SymlinkValidationPolicy::PreserveVerbatim,
        path_policy: PathTraversalPolicy::StrictSandboxed,
        copy_specials: args.copy_specials_as_specials,
        existing_entry_policy: if args.overwrite {
            ctb_io::file::ExistingEntryPolicy::Replace
        } else {
            ctb_io::file::ExistingEntryPolicy::Refuse
        },
        force_overwrite: args.overwrite,
        apple_write_mode,
        apple_single_write_extension,
    };

    if !args.dry_run && !args.overwrite {
        for task in tasks {
            if !std::fs::symlink_metadata(&task.source_root)?.is_dir() {
                continue;
            }
            let traversal_options = ctb_io::file::TraversalOptions::new()
                .yield_root(true)
                .one_file_system(args.one_file_system)
                .apple_read_options(apple_read_options);
            for entry in ctb_io::file::traverse_dir(
                &task.source_root,
                traversal_options,
            )? {
                let entry = entry?;
                ensure!(
                    entry.errors.is_empty(),
                    "Source traversal errors: {}",
                    entry.errors.join("; ")
                );
                if !entry.is_dir {
                    continue;
                }
                let destination = task.target_root.join(&entry.relative_path);
                match std::fs::symlink_metadata(&destination) {
                    Ok(_) => {
                        let is_resumed_and_authorized = if let Some(snap) =
                            journal.snapshot()
                        {
                            if let Ok(rel) = compute_journal_relative_path(
                                journal.destination(),
                                &destination,
                            ) {
                                if let Some(expected_id) =
                                    snap.applied_directories.get(&rel)
                                {
                                    ctb_io::file::identity::query_file_identity(
                                        &destination,
                                    )
                                    .is_ok_and(|actual_id| {
                                        actual_id == *expected_id
                                    })
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if !is_resumed_and_authorized {
                            anyhow::bail!(
                                "Restoring directory metadata requires --overwrite for existing destination {}; resume does not grant permission",
                                destination.display()
                            );
                        }
                    }
                    Err(error)
                        if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
    }

    // =========================================================================
    // PASS 1: Directory traversal & copying regular files, special nodes, hardlinks
    // =========================================================================
    for task in tasks {
        let src_root = &task.source_root;
        let tgt_root = &task.target_root;

        let src_meta = match std::fs::symlink_metadata(src_root) {
            Ok(m) => m,
            Err(e) => {
                anyhow::bail!(
                    "Source path does not exist: {}: {e}",
                    src_root.display()
                );
            }
        };

        let src_fs = ctb_io::file::query_filesystem_info(src_root, &src_meta);
        validate_filesystem_known(src_root, Some(&src_fs.fs_type), args)?;

        let tgt_existing = if tgt_root.exists() {
            tgt_root.clone()
        } else {
            match ctb_io::file::resolve_existing_ancestors(tgt_root) {
                Ok(ancestor) => ancestor,
                Err(_) => PathBuf::from("."),
            }
        };
        if let Ok(tgt_meta) = std::fs::symlink_metadata(&tgt_existing) {
            let tgt_fs =
                ctb_io::file::query_filesystem_info(&tgt_existing, &tgt_meta);
            validate_filesystem_known(tgt_root, Some(&tgt_fs.fs_type), args)?;
        }

        if src_meta.is_dir() {
            let dest_dir = std::sync::Arc::new(if args.dry_run {
                SandboxableDir::open(".")
                    .context("Failed to open current directory in dry run")?
            } else {
                SandboxableDir::create_or_open(journal.destination())?
            });

            if let Some(snap) = journal.snapshot() {
                let mut applied_dirs: Vec<_> =
                    snap.applied_directories.iter().collect();
                applied_dirs.sort_by(|a, b| a.0.cmp(b.0));
                for (rel_dir, expected_identity) in applied_dirs {
                    dest_dir.restore_applied_directory_ownership(
                        rel_dir,
                        expected_identity,
                    )?;
                }
            }
            if let Ok(root_id) =
                dest_dir.query_owned_directory_identity(Path::new(""))
            {
                journal.record_applied_directory(PathBuf::new(), root_id);
            }

            let traversal_opts = ctb_io::file::TraversalOptions::new()
                .order(ctb_io::file::TraversalOrder::PreOrderDepthFirst)
                .one_file_system(args.one_file_system)
                .error_policy(ctb_io::file::OnTraversalError::Capture)
                .apple_read_options(apple_read_options);
            let mut directories =
                ctb_io::file::traverse_dir(src_root, traversal_opts)?
                    .directories()?;

            while let Some(directory) = directories.next() {
                let directory = directory?;
                let curr_src = directory.path.clone();
                let curr_tgt = tgt_root.join(&directory.relative_path);
                if !directory.errors.is_empty() {
                    let error = anyhow::anyhow!(
                        "Source traversal errors: {}",
                        directory.errors.join("; ")
                    );
                    let _ = handle_item_error(
                        &curr_src,
                        JournalErrorStage::Traversal,
                        error,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
                let CapturedSource {
                    entity: mut dir_entity,
                    snapshot: dir_snapshot,
                } = match CapturedSource::capture(
                    &curr_src,
                    Some(src_root),
                    &apple_read_options,
                    args.on_source_change == SourceChangePolicy::BestEffort,
                ) {
                    Ok(source) => {
                        record_entity_warnings(&source.entity, journal)?;
                        source
                    }
                    Err(e) => {
                        let _ = handle_item_error(
                            &curr_src,
                            JournalErrorStage::MetadataRead,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                };
                if let Err(e) = validate_filesystem_known(
                    &curr_src,
                    dir_entity.metadata.filesystem_type.as_deref(),
                    args,
                ) {
                    let _ = handle_item_error(
                        &curr_src,
                        JournalErrorStage::MetadataRead,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }

                let orig_rel = compute_journal_relative_path(
                    journal.destination(),
                    &curr_tgt,
                )?;
                captured_tree.retain(&dir_snapshot);
                let (rel, dir_adapt_warnings) = if strict_lossless
                    || orig_rel.as_os_str().is_empty()
                    || orig_rel == Path::new(".")
                {
                    (orig_rel.clone(), Vec::new())
                } else {
                    ctb_io::file::adapt_relative_path_for_materialization(
                        &orig_rel,
                        cfg!(windows),
                    )
                };
                if rel != orig_rel {
                    dir_entity
                        .metadata
                        .set_materialized_relative_path(&orig_rel, &rel);
                }
                let curr_tgt = if rel == orig_rel {
                    curr_tgt
                } else {
                    dest_dir.root_path().join(&rel)
                };
                dir_entity.identity.relative_path = Some(rel.clone());
                record_materialization_warnings(
                    journal,
                    &mut dir_entity,
                    dir_adapt_warnings,
                )?;

                if !args.dry_run {
                    // Reason for fallback: absent relative path defaults to current directory "." as destination root
                    let rel_dir = if rel.as_os_str().is_empty() {
                        Path::new(".")
                    } else {
                        &rel
                    };
                    if let Err(e) = validate_copy_source(
                        &dir_snapshot,
                        &mut dir_entity,
                        journal,
                    )
                    .and_then(|()| {
                        dest_dir.ensure_dir_all(rel_dir, options.path_policy)
                    })
                    .and_then(|_| {
                        dest_dir.authorize_metadata(
                            rel_dir,
                            options.existing_entry_policy,
                        )
                    }) {
                        record_materialization_failure(
                            journal,
                            &dest_dir.root_path().join(rel_dir),
                            &dir_entity,
                            &e,
                        )?;
                        let _ = handle_item_error(
                            &curr_src,
                            JournalErrorStage::Materialize,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                    if let Ok(identity) =
                        dest_dir.query_owned_directory_identity(rel_dir)
                    {
                        journal.record_applied_directory(rel.clone(), identity);
                    }
                }
                stats.dirs_created = stats.dirs_created.saturating_add(1);

                journal.record_entity(&dir_entity);
                if !args.dry_run {
                    journal.commit_batch()?;
                }

                // Reason for fallback: absent relative path defaults to current directory "." as destination root
                let dir_rel = dir_entity
                    .identity
                    .relative_path
                    .as_deref()
                    .unwrap_or(Path::new("."));
                let mut traversal_errors = Vec::new();
                let entries_result =
                    directories.read_directory(&directory, |entries| {
                        let mut discovered = Vec::new();
                        for item in entries {
                            if item.errors.is_empty() {
                                discovered.push(item);
                            } else {
                                let error = anyhow::anyhow!(
                                    "Source traversal errors: {}",
                                    item.errors.join("; ")
                                );
                                traversal_errors.push((item.path, error));
                            }
                        }
                        ctb_io::file::validate_and_order_directory_entries(
                            discovered,
                            &curr_src,
                            &curr_tgt,
                            tgt_root,
                            dir_rel,
                            &apple_read_options,
                            apple_write_mode,
                            apple_single_write_extension,
                        )
                    });
                for (path, error) in traversal_errors {
                    let _ = handle_item_error(
                        &path,
                        JournalErrorStage::Traversal,
                        error,
                        args,
                        journal,
                        &mut stats,
                    )?;
                }
                let dir_entries = match entries_result {
                    Ok(entries) => entries,
                    Err(e) => {
                        let _ = handle_item_error(
                            &curr_src,
                            JournalErrorStage::Traversal,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                };

                let mut expected_filenames: Vec<Vec<u8>> = Vec::new();

                for item in dir_entries {
                    let entry_src = item.path;
                    let entry_name = item.file_name;
                    let entry_tgt = curr_tgt.join(&entry_name);

                    let entry_rel = match &dir_entity.identity.relative_path {
                        Some(p) if !p.as_os_str().is_empty() => {
                            p.join(&entry_name)
                        }
                        _ => PathBuf::from(&entry_name),
                    };

                    if item.is_dir {
                        let expected_name = if strict_lossless {
                            entry_name.clone()
                        } else {
                            ctb_io::file::adapt_component_for_materialization(
                                &entry_name,
                                cfg!(windows),
                            )
                            .0
                        };
                        expected_filenames
                            .push(expected_name.as_encoded_bytes().to_vec());
                    } else if item.is_symlink {
                        let CapturedSource {
                            entity: sym_entity,
                            snapshot,
                        } = match CapturedSource::capture(
                            &entry_src,
                            Some(src_root),
                            &apple_read_options,
                            args.on_source_change
                                == SourceChangePolicy::BestEffort,
                        ) {
                            Ok(source) => {
                                record_entity_warnings(
                                    &source.entity,
                                    journal,
                                )?;
                                source
                            }
                            Err(e) => {
                                let _ = handle_item_error(
                                    &entry_src,
                                    JournalErrorStage::MetadataRead,
                                    e,
                                    args,
                                    journal,
                                    &mut stats,
                                )?;
                                continue;
                            }
                        };
                        if let Err(e) = validate_filesystem_known(
                            &entry_src,
                            sym_entity.metadata.filesystem_type.as_deref(),
                            args,
                        ) {
                            let _ = handle_item_error(
                                &entry_src,
                                JournalErrorStage::MetadataRead,
                                e,
                                args,
                                journal,
                                &mut stats,
                            )?;
                            continue;
                        }
                        let expected_name = if strict_lossless {
                            entry_name.clone()
                        } else {
                            ctb_io::file::adapt_component_for_materialization(
                                &entry_name,
                                cfg!(windows),
                            )
                            .0
                        };
                        expected_filenames
                            .push(expected_name.as_encoded_bytes().to_vec());
                        let mut sym_entity = sym_entity;
                        sym_entity.identity.relative_path = Some(entry_rel);
                        deferred_symlinks.push(DeferredSymlink {
                            src_path: entry_src,
                            dest_path: entry_tgt,
                            entity: sym_entity,
                            sandbox: std::sync::Arc::clone(&dest_dir),
                            snapshot,
                        });
                    } else {
                        let created_path = copy_single_item(
                            &entry_src,
                            &entry_tgt,
                            &entry_rel,
                            &dest_dir,
                            &options,
                            args,
                            journal,
                            &mut hardlink_map,
                            &mut stats,
                            &mut files_to_verify,
                            progress,
                            copy_task,
                        )?;
                        if let Some(dest) = created_path {
                            if let Some(fname) = dest.file_name() {
                                expected_filenames
                                    .push(fname.as_encoded_bytes().to_vec());
                            }
                        }

                        uncommitted_count = uncommitted_count.saturating_add(1);
                        if uncommitted_count >= 500 && !args.dry_run {
                            journal.commit_batch()?;
                            uncommitted_count = 0;
                        }

                        if progress.is_enabled() {
                            progress.update_task_files_and_bytes(
                                copy_task,
                                stats.files_copied,
                                stats.bytes_copied,
                                None,
                            );
                        }
                    }
                }

                deferred_dirs.push(DeferredDirFixup {
                    src_path: curr_src,
                    dest_path: curr_tgt.clone(),
                    sandbox: std::sync::Arc::clone(&dest_dir),
                    dir_entity: dir_entity.clone(),
                    expected_filenames,
                    snapshot: dir_snapshot,
                });
            }
        } else {
            // Reason for fallback: A single-component relative destination (e.g. "output.bin") has no parent path or an empty parent path (""); falling back to current working directory "." correctly targets the local directory.
            let parent_dest = match tgt_root.parent() {
                Some(p) if !p.as_os_str().is_empty() => p,
                _ => Path::new("."),
            };
            let target_file_name = tgt_root
                .file_name()
                .context("Target path has no file name component")?;

            let dest_dir = std::sync::Arc::new(if args.dry_run {
                SandboxableDir::open(".")
                    .context("Failed to open current directory in dry run")?
            } else {
                SandboxableDir::create_or_open(parent_dest)?
            });

            let target_rel_path = Path::new(target_file_name);

            if src_meta.is_symlink() {
                let CapturedSource {
                    entity: mut sym_entity,
                    snapshot,
                } = match CapturedSource::capture(
                    src_root,
                    None,
                    &apple_read_options,
                    args.on_source_change == SourceChangePolicy::BestEffort,
                ) {
                    Ok(source) => {
                        record_entity_warnings(&source.entity, journal)?;
                        source
                    }
                    Err(e) => {
                        let _ = handle_item_error(
                            src_root,
                            JournalErrorStage::MetadataRead,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                };
                if let Err(e) = validate_filesystem_known(
                    src_root,
                    sym_entity.metadata.filesystem_type.as_deref(),
                    args,
                ) {
                    let _ = handle_item_error(
                        src_root,
                        JournalErrorStage::MetadataRead,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
                sym_entity.identity.relative_path =
                    Some(target_rel_path.to_path_buf());
                deferred_symlinks.push(DeferredSymlink {
                    src_path: src_root.clone(),
                    dest_path: tgt_root.clone(),
                    entity: sym_entity,
                    sandbox: std::sync::Arc::clone(&dest_dir),
                    snapshot,
                });
            } else {
                let skipped_before = stats.special_files_skipped;
                let created = copy_single_item(
                    src_root,
                    tgt_root,
                    target_rel_path,
                    &dest_dir,
                    &options,
                    args,
                    journal,
                    &mut hardlink_map,
                    &mut stats,
                    &mut files_to_verify,
                    progress,
                    copy_task,
                )?;
                if created.is_none()
                    && stats.special_files_skipped > skipped_before
                {
                    let err = anyhow::anyhow!(
                        "Refusing to copy special file '{}' without an explicit special-file policy (pass --copy-specials-as-specials or --copy-fifos-as-regular-files / --copy-block-devices-as-regular-files)",
                        src_root.display()
                    );
                    let _ = handle_item_error(
                        src_root,
                        JournalErrorStage::Materialize,
                        err,
                        args,
                        journal,
                        &mut stats,
                    )?;
                }
                if progress.is_enabled() {
                    progress.update_task_files_and_bytes(
                        copy_task,
                        stats.files_copied,
                        stats.bytes_copied,
                        None,
                    );
                }
            }
        }
    }

    // =========================================================================
    // PASS 2: Defer symlink creation until all regular files & dirs are on disk
    // =========================================================================
    for symlink_item in deferred_symlinks {
        let dest_path = &symlink_item.dest_path;
        let mut entity = symlink_item.entity;
        if let Err(error) =
            validate_copy_source(&symlink_item.snapshot, &mut entity, journal)
        {
            let _ = handle_item_error(
                &symlink_item.src_path,
                JournalErrorStage::PostCheck,
                error,
                args,
                journal,
                &mut stats,
            )?;
            continue;
        }
        let dest_dir = &symlink_item.sandbox;
        // Reason for fallback: entity at root of destination sandbox has no explicit relative path, defaulting to empty path
        let symlink_rel =
            entity.identity.relative_path.clone().unwrap_or_default();
        if is_verified_resumed_destination_entry(
            &symlink_rel,
            dest_path,
            &entity,
            dest_dir,
            &options,
            args,
            journal,
        ) {
            record_journal_entry(journal, dest_path, &entity)?;
            files_to_verify.push((
                symlink_item.src_path,
                dest_path.clone(),
                entity,
            ));
            continue;
        }
        if !args.dry_run
            && !(options.existing_entry_policy
                == ctb_io::file::ExistingEntryPolicy::Refuse
                && std::fs::symlink_metadata(dest_path).is_ok())
        {
            record_journal_entry(journal, dest_path, &entity)?;
            journal.commit_batch()?;
        }

        let receipt =
            match materialize_entity(&entity, None, dest_dir, &options) {
                Ok(receipt) => receipt,
                Err(e) => {
                    record_materialization_failure(
                        journal, dest_path, &entity, &e,
                    )?;
                    let _ = handle_item_error(
                        &symlink_item.src_path,
                        JournalErrorStage::Materialize,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
            };
        receipt.apply_stream_adaptations(&mut entity);
        record_materialization_warnings(
            journal,
            &mut entity,
            receipt.warnings,
        )?;
        let actual_dest_path = &receipt.destination_path;
        if actual_dest_path != dest_path {
            if let (Ok(orig_rel), Ok(actual_rel)) = (
                compute_journal_relative_path(journal.destination(), dest_path),
                compute_journal_relative_path(
                    journal.destination(),
                    actual_dest_path,
                ),
            ) {
                let source_rel = if orig_rel.as_os_str().is_empty() {
                    entity.identity.relative_path.clone().unwrap_or(orig_rel) // Reason for fallback: single-file copy uses filename relative to parent dir
                } else {
                    orig_rel
                };
                let mat_rel = if actual_rel.as_os_str().is_empty() {
                    // Reason for fallback: single-file copy uses destination filename when relative path is empty, falling back to empty path if no filename
                    actual_dest_path
                        .file_name()
                        .map_or(actual_rel.clone(), PathBuf::from)
                } else {
                    actual_rel.clone()
                };
                if source_rel != mat_rel {
                    entity
                        .metadata
                        .set_materialized_relative_path(&source_rel, &mat_rel);
                }
                if !actual_rel.as_os_str().is_empty() {
                    entity.identity.relative_path = Some(actual_rel);
                }
            }
        }

        if !args.dry_run {
            let dest_target = match std::fs::symlink_metadata(actual_dest_path)
                .map_err(anyhow::Error::new)
                .and_then(|observed| {
                    ctb_io::file::metadata::read_symlink_target(
                        actual_dest_path,
                        &observed,
                    )
                }) {
                Ok(t) => t,
                Err(e) => {
                    let error = e;
                    record_materialization_failure(
                        journal,
                        actual_dest_path,
                        &entity,
                        &error,
                    )?;
                    let _ = handle_item_error(
                        &symlink_item.src_path,
                        JournalErrorStage::Materialize,
                        error,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
            };
            if let FileEntityKind::Symlink { target } = &entity.kind {
                let expected_target =
                    target.to_path_buf_for_materialization(strict_lossless)?;
                let exact = dest_target.as_os_str().as_encoded_bytes()
                    == expected_target.as_os_str().as_encoded_bytes();
                let adapted = !strict_lossless
                    && dest_target.as_os_str().as_encoded_bytes()
                        == expected_target.to_string_lossy().as_bytes();
                if !exact && !adapted {
                    let err = anyhow::anyhow!(
                        "Target filesystem altered or normalized symlink target for {}",
                        actual_dest_path.display()
                    );
                    record_materialization_failure(
                        journal,
                        actual_dest_path,
                        &entity,
                        &err,
                    )?;
                    let _ = handle_item_error(
                        &symlink_item.src_path,
                        JournalErrorStage::Materialize,
                        err,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
            }
        }

        stats.symlinks_created = stats.symlinks_created.saturating_add(1);
        record_journal_entry(journal, actual_dest_path, &entity)?;
        files_to_verify.push((
            symlink_item.src_path,
            actual_dest_path.clone(),
            entity,
        ));
    }

    // =========================================================================
    // PASS 3: Apply directory metadata in reverse traversal order (leaf-first)
    // =========================================================================
    if !args.dry_run {
        while let Some(mut fixup) = deferred_dirs.pop() {
            if let Err(error) = validate_copy_source(
                &fixup.snapshot,
                &mut fixup.dir_entity,
                journal,
            ) {
                let _ = handle_item_error(
                    &fixup.src_path,
                    JournalErrorStage::PostCheck,
                    error,
                    args,
                    journal,
                    &mut stats,
                )?;
                continue;
            }
            if fixup.dest_path.exists() {
                let expected_refs: Vec<&[u8]> = fixup
                    .expected_filenames
                    .iter()
                    .map(Vec::as_slice)
                    .collect();
                if let Err(e) = verify_directory_filenames_exact(
                    &fixup.dest_path,
                    &expected_refs,
                ) {
                    record_materialization_failure(
                        journal,
                        &fixup.dest_path,
                        &fixup.dir_entity,
                        &e,
                    )?;
                    let _ = handle_item_error(
                        &fixup.src_path,
                        JournalErrorStage::Materialize,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }

                let relative = fixup
                    .dir_entity
                    .identity
                    .relative_path
                    .as_deref()
                    .context("Missing deferred directory relative path")?;
                let (stream_adaptations, stream_warnings) = match fixup
                    .sandbox
                    .authorize_metadata(relative, options.existing_entry_policy)
                    .and_then(|()| {
                        ctb_io::file::materialize_directory_streams_and_companions(
                            &fixup.dir_entity,
                            &fixup.dest_path,
                            &fixup.sandbox,
                            &options,
                            &ctb_io::file::streams::FilesystemStreamSource,
                        )
                    }) {
                    Ok(res) => res,
                    Err(e) => {
                        record_materialization_failure(journal, &fixup.dest_path, &fixup.dir_entity, &e)?;
                        let _ = handle_item_error(
                            &fixup.src_path,
                            JournalErrorStage::Materialize,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                };
                for adapt in &stream_adaptations {
                    if let Some(stream) =
                        fixup.dir_entity.streams.get_mut(adapt.stream_index)
                    {
                        if adapt.source_stream_name
                            != adapt.materialized_stream_name
                        {
                            stream
                                .entity
                                .metadata
                                .set_materialized_stream_name(
                                    &adapt.source_stream_name,
                                    &adapt.materialized_stream_name,
                                );
                        }
                        if let (Some(src_rel), Some(mat_rel)) = (
                            adapt.source_relative_path.as_deref(),
                            adapt.materialized_relative_path.as_deref(),
                        ) {
                            if src_rel != mat_rel {
                                stream
                                    .entity
                                    .metadata
                                    .set_materialized_relative_path(
                                        src_rel, mat_rel,
                                    );
                            }
                            stream.entity.identity.relative_path =
                                Some(mat_rel.to_path_buf());
                        }
                    }
                }
                record_materialization_warnings(
                    journal,
                    &mut fixup.dir_entity,
                    stream_warnings,
                )?;
                let warnings = match apply_entity_metadata_ext(
                    &fixup.dest_path,
                    None,
                    &fixup.dir_entity.metadata,
                    false,
                    true,
                    strict_lossless,
                    options.check_ctime,
                    options.check_birthtime,
                ) {
                    Ok(warnings) => warnings,
                    Err(e) => {
                        record_materialization_failure(
                            journal,
                            &fixup.dest_path,
                            &fixup.dir_entity,
                            &e,
                        )?;
                        let _ = handle_item_error(
                            &fixup.src_path,
                            JournalErrorStage::Materialize,
                            e,
                            args,
                            journal,
                            &mut stats,
                        )?;
                        continue;
                    }
                };
                record_materialization_warnings(
                    journal,
                    &mut fixup.dir_entity,
                    warnings,
                )?;
                record_journal_entry(
                    journal,
                    &fixup.dest_path,
                    &fixup.dir_entity,
                )?;
                if let Err(e) = verify_materialized_entity_ext(
                    &fixup.dest_path,
                    &fixup.dir_entity,
                    strict_lossless,
                    args.should_check_atime(),
                    args.should_check_ctime(),
                    options.check_birthtime,
                ) {
                    record_materialization_failure(
                        journal,
                        &fixup.dest_path,
                        &fixup.dir_entity,
                        &e,
                    )?;
                    let _ = handle_item_error(
                        &fixup.src_path,
                        JournalErrorStage::Materialize,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
                files_to_verify.push((
                    fixup.src_path,
                    fixup.dest_path,
                    fixup.dir_entity,
                ));
            } else {
                let err = anyhow::anyhow!(
                    "Destination directory disappeared: {}",
                    fixup.dest_path.display()
                );
                record_materialization_failure(
                    journal,
                    &fixup.dest_path,
                    &fixup.dir_entity,
                    &err,
                )?;
                let _ = handle_item_error(
                    &fixup.src_path,
                    JournalErrorStage::Materialize,
                    err,
                    args,
                    journal,
                    &mut stats,
                )?;
                continue;
            }
        }
        journal.commit_batch()?;
    }

    if progress.is_enabled() && stats.files_copied > 0 {
        let detail = format!(
            "{} files ({})",
            stats.files_copied,
            format_bytes_decimal(stats.bytes_copied)
        );
        progress.finish_task(copy_task, Some(&detail));
    }

    // =========================================================================
    // PASS 4: Post-flush independent verification pass
    // =========================================================================
    if args.should_verify_after() && !args.dry_run {
        progress
            .message("[Verifying] Flushing caches and verifying checksums...");
        try_drop_system_caches();

        let total_to_verify = u64::try_from(files_to_verify.len())?;
        let total_bytes_to_verify: u64 = files_to_verify
            .iter()
            .filter_map(|(_, _, e)| match &e.kind {
                FileEntityKind::Regular { size, .. } => Some(*size),
                _ => None,
            })
            .fold(0_u64, u64::saturating_add);
        let verify_task = progress.start_files_task(
            "Verifying",
            Some(total_to_verify),
            Some(total_bytes_to_verify),
        );
        let mut verified_bytes = 0_u64;

        for (src_path, dest_path, entity) in &files_to_verify {
            if progress.is_enabled() {
                // Reason for fallback: root or empty path without a filename defaults to empty detail string
                let detail =
                    src_path.file_name().map_or_else(String::new, |f| {
                        f.to_string_lossy().into_owned()
                    });
                progress.update_task_files_and_bytes(
                    verify_task,
                    stats.files_verified,
                    verified_bytes,
                    Some(&detail),
                );
            }
            let check_atime = args.should_check_atime()
                || (entity.is_regular()
                    && entity.metadata.used_noatime()
                    && !args.best_effort_metadata);
            #[cfg(unix)]
            // Reason for fallback: failed metadata read treats path as not being a special device file
            let is_special_as_regular = (args
                .copy_block_devices_as_regular_files
                || args.copy_fifos_as_regular_files)
                && std::fs::symlink_metadata(src_path).is_ok_and(|m| {
                    m.file_type().is_block_device() || m.file_type().is_fifo()
                });
            #[cfg(not(unix))]
            let is_special_as_regular = false;

            if !is_special_as_regular {
                if let Err(e) = verify_captured_source_entity_ext(
                    src_path,
                    entity,
                    captured_tree.snapshot_for_path(src_path),
                    strict_lossless,
                    check_atime,
                    args.should_check_ctime(),
                    options.check_birthtime,
                ) {
                    let _ = handle_item_error(
                        src_path,
                        JournalErrorStage::PostCheck,
                        e,
                        args,
                        journal,
                        &mut stats,
                    )?;
                    continue;
                }
            }
            if let Err(e) = verify_materialized_entity_ext(
                dest_path,
                entity,
                strict_lossless,
                check_atime,
                args.should_check_ctime(),
                options.check_birthtime,
            ) {
                let _ = handle_item_error(
                    dest_path,
                    JournalErrorStage::PostCheck,
                    e,
                    args,
                    journal,
                    &mut stats,
                )?;
                continue;
            }
            if let FileEntityKind::Regular { size, .. } = &entity.kind {
                stats.files_verified = stats.files_verified.saturating_add(1);
                verified_bytes = verified_bytes.saturating_add(*size);
            }

            if progress.is_enabled() {
                progress.update_task_files_and_bytes(
                    verify_task,
                    stats.files_verified,
                    verified_bytes,
                    None,
                );
            }
        }

        if progress.is_enabled() {
            progress.finish_task(verify_task, Some("Verification complete"));
        }
    }

    stats.copied_entities = files_to_verify;
    finalize_copy_pipeline(&captured_tree, args, journal, &mut stats)?;
    Ok(stats)
}

fn finalize_copy_pipeline(
    captured_tree: &crate::journal::capture::CapturedTree,
    args: &CscArgs,
    journal: &mut StateJournal,
    stats: &mut CopyStats,
) -> Result<()> {
    if let Err(error) = captured_tree.validate() {
        let path = journal.destination().to_path_buf();
        let _ = handle_item_error(
            &path,
            JournalErrorStage::PostCheck,
            error,
            args,
            journal,
            stats,
        )?;
    }
    captured_tree.visit_pending_warnings(&mut |code, warning| {
        if !journal
            .warnings()
            .iter()
            .any(|record| record.message == warning)
        {
            journal.record_warning(code, warning)?;
            warn_fmt!("{warning}");
        }
        Ok(())
    })?;
    if args.should_verify_after() && !args.dry_run {
        if journal.defer_completion() {
            journal.commit_batch()?;
        } else {
            journal.mark_completed()?;
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "Internal worker separating pipeline state from configuration"
)]
fn copy_single_item(
    src_path: &Path,
    dest_path: &Path,
    dest_rel_path: &Path,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    args: &CscArgs,
    journal: &mut StateJournal,
    hardlink_map: &mut CommittedHardlinks,
    stats: &mut CopyStats,
    files_to_verify: &mut Vec<(PathBuf, PathBuf, FileEntity)>,
    progress: &Progress,
    copy_task: TaskId,
) -> Result<Option<PathBuf>> {
    // 2. Discover metadata-only entity from filesystem (avoiding full payload hash when unnecessary)
    let apple_read_options = args.resolve_apple_read_options();
    let entity_res = CapturedSource::capture(
        src_path,
        None,
        &apple_read_options,
        args.on_source_change == SourceChangePolicy::BestEffort,
    );
    let CapturedSource {
        mut entity,
        snapshot,
    } = match entity_res {
        Ok(source) => {
            record_entity_warnings(&source.entity, journal)?;
            source
        }
        Err(err) => {
            return handle_item_error(
                src_path,
                JournalErrorStage::MetadataRead,
                err,
                args,
                journal,
                stats,
            );
        }
    };
    if let Err(err) = validate_filesystem_known(
        src_path,
        entity.metadata.filesystem_type.as_deref(),
        args,
    ) {
        return handle_item_error(
            src_path,
            JournalErrorStage::MetadataRead,
            err,
            args,
            journal,
            stats,
        );
    }

    // If an AppleSingle extension was stripped on read, update destination relative path
    let mut effective_dest_rel = dest_rel_path.to_path_buf();
    if let Some(name) = dest_rel_path.file_name() {
        for (enabled, extension) in [
            (
                apple_read_options.read_apple_single_as,
                ctb_io::file::apple_double::AppleSingleExtension::As,
            ),
            (
                apple_read_options.read_apple_single_asf,
                ctb_io::file::apple_double::AppleSingleExtension::Asf,
            ),
        ] {
            if enabled {
                if let Some(stem) = extension.strip_from_name(name) {
                    if entity.identity.filename_bytes()
                        == Some(stem.as_encoded_bytes())
                    {
                        effective_dest_rel = dest_rel_path.with_file_name(stem);
                        break;
                    }
                }
            }
        }
    }
    // Reason for fallback: parent path defaults to current directory
    let parent_path = dest_path.parent().unwrap_or(Path::new("."));
    // Reason for fallback: file name defaults to verbatim OsStr
    let file_name = effective_dest_rel
        .file_name()
        .unwrap_or(effective_dest_rel.as_os_str());
    let effective_dest_path = parent_path.join(file_name);

    if effective_dest_rel != dest_rel_path {
        entity
            .metadata
            .set_materialized_relative_path(dest_rel_path, &effective_dest_rel);
    }
    entity.identity.relative_path = Some(effective_dest_rel);

    if let FileEntityKind::Regular { size, sha256, .. } = &entity.kind {
        if *sha256 == [0_u8; 32] {
            if entity.identity.nlink > 1 {
                if let Err(error) = hardlink_map.validate_existing_before_read(
                    &entity,
                    dest_rel_path,
                    Some(&snapshot),
                ) {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PostCheck,
                        error,
                        args,
                        journal,
                        stats,
                    );
                }
            }
            let size = *size;
            let payload = match open_payload(src_path, &snapshot) {
                Ok(payload) => payload,
                Err(error) => {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PayloadOpen,
                        error.context("Failed to open source for checksumming"),
                        args,
                        journal,
                        stats,
                    );
                }
            };
            let mut p_stream = ProgressStream::new(
                payload,
                progress,
                copy_task,
                stats.files_copied,
                stats.bytes_copied,
                size,
                "Checksumming",
            );
            if let Err(error) =
                hash_primary(&mut entity, &mut p_stream, src_path)
            {
                return handle_item_error(
                    src_path,
                    JournalErrorStage::PayloadRead,
                    error.context("Failed to checksum source payload"),
                    args,
                    journal,
                    stats,
                );
            }
            match p_stream.finish() {
                Ok(warnings) => {
                    for warning in warnings {
                        eprintln!("WARNING: {warning}");
                        journal.record_warning("FileReadWarning", &warning)?;
                        entity.metadata.push_warning(warning);
                    }
                    if entity.identity.nlink > 1 {
                        hardlink_map.refresh_snapshot(&entity, &snapshot);
                    }
                }
                Err(error) => {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PayloadRead,
                        error.context("Failed to complete source checksumming"),
                        args,
                        journal,
                        stats,
                    );
                }
            }
        }
    }

    let record_pre_materialization = match &entity.kind {
        FileEntityKind::Fifo => {
            args.copy_specials_as_specials && !args.copy_fifos_as_regular_files
        }
        FileEntityKind::BlockDevice { .. } => {
            args.copy_specials_as_specials
                && !args.copy_block_devices_as_regular_files
        }
        FileEntityKind::CharDevice { .. } => args.copy_specials_as_specials,
        FileEntityKind::Socket | FileEntityKind::Door => false,
        _ => true,
    };

    if !args.dry_run
        && record_pre_materialization
        && !(options.existing_entry_policy
            == ctb_io::file::ExistingEntryPolicy::Refuse
            && std::fs::symlink_metadata(&effective_dest_path).is_ok())
    {
        record_journal_entry(journal, &effective_dest_path, &entity)?;
        journal.commit_batch()?;
    }

    // 3. Hardlink detection (nlink > 1)
    if entity.identity.nlink > 1 && entity.is_regular() {
        let first_target = match hardlink_map.lookup_with_snapshot(
            &entity,
            dest_rel_path,
            Some(&snapshot),
        ) {
            Ok(target) => target,
            Err(error) => {
                return handle_item_error(
                    src_path,
                    JournalErrorStage::PostCheck,
                    error,
                    args,
                    journal,
                    stats,
                );
            }
        };

        if let Some(first_target_rel) = first_target {
            let this_full_path = match &entity.identity.relative_path {
                Some(p) => dest_dir.root_path().join(p),
                None => dest_dir.root_path().to_path_buf(),
            };
            let first_full_path = dest_dir.root_path().join(first_target_rel);
            let is_self = effective_dest_path == first_full_path
                || this_full_path == first_full_path
                || std::fs::canonicalize(&effective_dest_path)
                    .ok()
                    .as_deref()
                    .is_some_and(|path| {
                        std::fs::canonicalize(&first_full_path)
                            .is_ok_and(|first| path == first)
                    });
            if !is_self {
                if let Err(error) =
                    validate_copy_source(&snapshot, &mut entity, journal)
                {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PostCheck,
                        error,
                        args,
                        journal,
                        stats,
                    );
                }
                let original_entity = entity.clone();
                entity.kind = FileEntityKind::Hardlink {
                    target_relative_path: LinkPath::from_relative_path(
                        first_target_rel,
                    )?,
                };
                if is_verified_resumed_destination_entry(
                    dest_rel_path,
                    &effective_dest_path,
                    &entity,
                    dest_dir,
                    options,
                    args,
                    journal,
                ) {
                    record_journal_entry(
                        journal,
                        &effective_dest_path,
                        &entity,
                    )?;
                    files_to_verify.push((
                        src_path.to_path_buf(),
                        effective_dest_path.clone(),
                        original_entity,
                    ));
                    return Ok(Some(effective_dest_path));
                }
                let receipt = match materialize_entity(
                    &entity, None, dest_dir, options,
                ) {
                    Ok(receipt) => receipt,
                    Err(err) => {
                        record_materialization_failure(
                            journal,
                            &effective_dest_path,
                            &original_entity,
                            &err,
                        )?;
                        return handle_item_error(
                            src_path,
                            JournalErrorStage::Materialize,
                            err,
                            args,
                            journal,
                            stats,
                        );
                    }
                };
                receipt.apply_stream_adaptations(&mut entity);
                record_materialization_warnings(
                    journal,
                    &mut entity,
                    receipt.warnings,
                )?;
                let final_dest = receipt.destination_path;
                if final_dest != dest_path {
                    if let Ok(actual_rel) = compute_journal_relative_path(
                        journal.destination(),
                        &final_dest,
                    ) {
                        if !actual_rel.as_os_str().is_empty()
                            && actual_rel != dest_rel_path
                        {
                            entity.metadata.set_materialized_relative_path(
                                dest_rel_path,
                                &actual_rel,
                            );
                            entity.identity.relative_path = Some(actual_rel);
                        }
                    }
                }
                stats.hardlinks_created =
                    stats.hardlinks_created.saturating_add(1);
                record_journal_entry(journal, &final_dest, &entity)?;
                files_to_verify.push((
                    src_path.to_path_buf(),
                    final_dest.clone(),
                    original_entity,
                ));
                return Ok(Some(final_dest));
            }
        }
    }

    if is_verified_resumed_destination_entry(
        dest_rel_path,
        &effective_dest_path,
        &entity,
        dest_dir,
        options,
        args,
        journal,
    ) {
        if let Err(error) =
            validate_copy_source(&snapshot, &mut entity, journal)
        {
            return handle_item_error(
                src_path,
                JournalErrorStage::PostCheck,
                error,
                args,
                journal,
                stats,
            );
        }
        if let Some(snap) = journal.snapshot() {
            if let Some(committed) = entity
                .identity
                .path_bytes()
                .and_then(|b| snap.committed_entities.get(b))
            {
                if committed.metadata.used_noatime() {
                    entity.metadata.set_used_noatime(true);
                    journal.record_noatime_used(true);
                }
            }
        }
        if entity.is_regular() {
            stats.files_skipped_identical =
                stats.files_skipped_identical.saturating_add(1);
        }
        if entity.identity.nlink > 1 && entity.is_regular() {
            if let Some(ref rel) = entity.identity.relative_path {
                hardlink_map.commit(&entity, rel, Some(&snapshot));
            }
        }
        record_journal_entry(journal, &effective_dest_path, &entity)?;
        files_to_verify.push((
            src_path.to_path_buf(),
            effective_dest_path.clone(),
            entity,
        ));
        return Ok(Some(effective_dest_path));
    }

    // 4. Special files (FIFOs, device nodes, sockets, doors)
    let mut fifo_payload_data: Option<Vec<u8>> = None;
    match &entity.kind {
        FileEntityKind::Fifo
        | FileEntityKind::CharDevice { .. }
        | FileEntityKind::BlockDevice { .. }
        | FileEntityKind::Socket
        | FileEntityKind::Door => {
            if args.copy_fifos_as_regular_files
                && matches!(entity.kind, FileEntityKind::Fifo)
            {
                #[cfg(unix)]
                {
                    if args.dry_run {
                        entity.kind = FileEntityKind::Regular {
                            size: 0,
                            sha256: [0_u8; 32],
                            is_sparse: false,
                            extents: Vec::new(),
                        };
                    } else {
                        let mut fifo_file = match std::fs::File::open(src_path)
                            .with_context(|| {
                                format!(
                                    "Failed to open FIFO: {}",
                                    src_path.display()
                                )
                            }) {
                            Ok(f) => f,
                            Err(err) => {
                                return handle_item_error(
                                    src_path,
                                    JournalErrorStage::PayloadOpen,
                                    err,
                                    args,
                                    journal,
                                    stats,
                                );
                            }
                        };
                        let mut data = Vec::new();
                        use std::io::Read;
                        if let Err(err) = fifo_file
                            .read_to_end(&mut data)
                            .with_context(|| {
                                format!(
                                    "Failed to read FIFO: {}",
                                    src_path.display()
                                )
                            })
                        {
                            return handle_item_error(
                                src_path,
                                JournalErrorStage::PayloadRead,
                                err,
                                args,
                                journal,
                                stats,
                            );
                        }
                        if let Err(err) =
                            snapshot.refresh_after_fifo_read(&fifo_file)
                        {
                            return handle_item_error(
                                src_path,
                                JournalErrorStage::PostCheck,
                                err,
                                args,
                                journal,
                                stats,
                            );
                        }
                        let Ok(size) = u64::try_from(data.len()) else {
                            let err = anyhow::anyhow!(
                                "FIFO data length exceeds u64::MAX: {}",
                                src_path.display()
                            );
                            return handle_item_error(
                                src_path,
                                JournalErrorStage::PayloadRead,
                                err,
                                args,
                                journal,
                                stats,
                            );
                        };
                        let extents = if size > 0 {
                            vec![ctb_io::file::payload::Extent::Data {
                                offset: 0,
                                length: size,
                            }]
                        } else {
                            Vec::new()
                        };
                        entity.kind = FileEntityKind::Regular {
                            size,
                            sha256: [0_u8; 32],
                            is_sparse: false,
                            extents,
                        };
                        fifo_payload_data = Some(data);
                    }
                }
                #[cfg(not(unix))]
                {
                    stats.special_files_skipped =
                        stats.special_files_skipped.saturating_add(1);
                    return Ok(None);
                }
            } else if args.copy_block_devices_as_regular_files
                && matches!(entity.kind, FileEntityKind::BlockDevice { .. })
            {
                let dev_file =
                    match std::fs::File::open(src_path).with_context(|| {
                        format!(
                            "Failed to open block device: {}",
                            src_path.display()
                        )
                    }) {
                        Ok(f) => f,
                        Err(err) => {
                            return handle_item_error(
                                src_path,
                                JournalErrorStage::PayloadOpen,
                                err,
                                args,
                                journal,
                                stats,
                            );
                        }
                    };
                let size = match query_block_device_size(&dev_file)
                    .with_context(|| {
                        format!(
                            "Failed to determine size of block device: {}",
                            src_path.display()
                        )
                    }) {
                    Ok(s) => s,
                    Err(err) => {
                        return handle_item_error(
                            src_path,
                            JournalErrorStage::MetadataRead,
                            err,
                            args,
                            journal,
                            stats,
                        );
                    }
                };
                entity.kind = FileEntityKind::Regular {
                    size,
                    sha256: [0_u8; 32],
                    is_sparse: false,
                    extents: vec![ctb_io::file::payload::Extent::Data {
                        offset: 0,
                        length: size,
                    }],
                };
            } else if args.copy_specials_as_specials
                && !matches!(
                    entity.kind,
                    FileEntityKind::Socket | FileEntityKind::Door
                )
            {
                if let Err(error) =
                    validate_copy_source(&snapshot, &mut entity, journal)
                {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PostCheck,
                        error,
                        args,
                        journal,
                        stats,
                    );
                }
                let receipt = match materialize_entity(
                    &entity, None, dest_dir, options,
                ) {
                    Ok(receipt) => receipt,
                    Err(err) => {
                        record_materialization_failure(
                            journal, dest_path, &entity, &err,
                        )?;
                        return handle_item_error(
                            src_path,
                            JournalErrorStage::Materialize,
                            err,
                            args,
                            journal,
                            stats,
                        );
                    }
                };
                receipt.apply_stream_adaptations(&mut entity);
                record_materialization_warnings(
                    journal,
                    &mut entity,
                    receipt.warnings,
                )?;
                let final_dest = receipt.destination_path;
                if final_dest != dest_path {
                    if let Ok(actual_rel) = compute_journal_relative_path(
                        journal.destination(),
                        &final_dest,
                    ) {
                        if !actual_rel.as_os_str().is_empty()
                            && actual_rel != dest_rel_path
                        {
                            entity.metadata.set_materialized_relative_path(
                                dest_rel_path,
                                &actual_rel,
                            );
                            entity.identity.relative_path = Some(actual_rel);
                        }
                    }
                }
                stats.special_files_created =
                    stats.special_files_created.saturating_add(1);
                record_journal_entry(journal, &final_dest, &entity)?;
                files_to_verify.push((
                    src_path.to_path_buf(),
                    final_dest.clone(),
                    entity,
                ));
                return Ok(Some(final_dest));
            } else if matches!(
                entity.kind,
                FileEntityKind::Socket | FileEntityKind::Door
            ) && args.copy_specials_as_specials
            {
                let err = anyhow::anyhow!(
                    "Unsupported special file cannot be copied as a special node: {}",
                    src_path.display()
                );
                return handle_item_error(
                    src_path,
                    JournalErrorStage::Materialize,
                    err,
                    args,
                    journal,
                    stats,
                );
            } else {
                stats.special_files_skipped =
                    stats.special_files_skipped.saturating_add(1);
                return Ok(None);
            }
        }
        _ => {}
    }

    // 5. Regular files: Sparse support, in-flight SHA-256, atomic rename
    let initial_size = match &entity.kind {
        FileEntityKind::Regular { size, .. } => *size,
        _ => 0,
    };

    // Materialize payload
    let apple_single_data = snapshot.interpreted_payload()?;

    let memory_payload_data = apple_single_data.or(fifo_payload_data);

    let mut entity = entity;
    let (receipt, file_used_noatime) = if args.dry_run {
        (materialize_entity(&entity, None, dest_dir, options), false)
    } else if let Some(mem_bytes) = memory_payload_data.as_ref() {
        let mut mem_payload =
            match ctb_io::file::MemoryPayloadSource::new(mem_bytes.clone())
                .and_then(|payload| CapturedPayload::new(payload, &snapshot))
            {
                Ok(p) => p,
                Err(err) => {
                    return handle_item_error(
                        src_path,
                        JournalErrorStage::PayloadOpen,
                        err,
                        args,
                        journal,
                        stats,
                    );
                }
            };
        (
            materialize_entity(
                &entity,
                Some(&mut mem_payload),
                dest_dir,
                options,
            ),
            false,
        )
    } else if matches!(entity.kind, FileEntityKind::Regular { .. }) {
        let payload = match open_payload(src_path, &snapshot) {
            Ok(p) => p,
            Err(err) => {
                return handle_item_error(
                    src_path,
                    JournalErrorStage::PayloadOpen,
                    err,
                    args,
                    journal,
                    stats,
                );
            }
        };
        let noatime = payload.opened_with_noatime();
        let mut progress_payload = ProgressStream::new(
            payload,
            progress,
            copy_task,
            stats.files_copied,
            stats.bytes_copied,
            initial_size,
            "Writing",
        );
        (
            materialize_entity(
                &entity,
                Some(&mut progress_payload),
                dest_dir,
                options,
            ),
            noatime,
        )
    } else {
        (materialize_entity(&entity, None, dest_dir, options), false)
    };
    let receipt = match receipt.with_context(|| {
        format!(
            "copying '{}' -> '{}'",
            src_path.display(),
            effective_dest_path.display()
        )
    }) {
        Ok(r) => r,
        Err(err) => {
            record_materialization_failure(
                journal,
                &effective_dest_path,
                &entity,
                &err,
            )?;
            return handle_item_error(
                src_path,
                JournalErrorStage::Materialize,
                err,
                args,
                journal,
                stats,
            );
        }
    };
    receipt.apply_stream_adaptations(&mut entity);
    record_materialization_warnings(journal, &mut entity, receipt.warnings)?;

    if file_used_noatime {
        entity.metadata.set_used_noatime(true);
        journal.record_noatime_used(true);
    }

    if let Err(error) = validate_copy_source(&snapshot, &mut entity, journal) {
        return handle_item_error(
            src_path,
            JournalErrorStage::PostCheck,
            error,
            args,
            journal,
            stats,
        );
    }

    if receipt.skipped_identical {
        stats.files_skipped_identical =
            stats.files_skipped_identical.saturating_add(1);
    } else {
        stats.files_copied = stats.files_copied.saturating_add(1);
    }
    stats.bytes_copied =
        stats.bytes_copied.saturating_add(receipt.bytes_written);

    if receipt.destination_path != dest_path {
        if let Ok(actual_rel) = compute_journal_relative_path(
            journal.destination(),
            &receipt.destination_path,
        ) {
            if !actual_rel.as_os_str().is_empty() {
                if actual_rel != dest_rel_path {
                    entity.metadata.set_materialized_relative_path(
                        dest_rel_path,
                        &actual_rel,
                    );
                }
                entity.identity.relative_path = Some(actual_rel);
            }
        }
    }

    if entity.identity.nlink > 1 && entity.is_regular() {
        if let Some(ref rel) = entity.identity.relative_path {
            journal.commit_batch()?;
            hardlink_map.commit(&entity, rel, Some(&snapshot));
        }
    }

    if let FileEntityKind::Regular { ref mut sha256, .. } = entity.kind {
        if *sha256 == [0_u8; 32] {
            if let Some(h) = receipt.sha256 {
                *sha256 = h;
            }
        }
    }

    record_journal_entry(journal, &receipt.destination_path, &entity)?;
    let final_dest = receipt.destination_path;
    files_to_verify.push((src_path.to_path_buf(), final_dest.clone(), entity));

    Ok(Some(final_dest))
}

fn is_verified_resumed_destination_entry(
    dest_rel_path: &Path,
    effective_dest_path: &Path,
    entity: &FileEntity,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    args: &CscArgs,
    journal: &StateJournal,
) -> bool {
    if args.dry_run
        || options.existing_entry_policy
            != ctb_io::file::ExistingEntryPolicy::Refuse
        || std::fs::symlink_metadata(effective_dest_path).is_err()
    {
        return false;
    }
    let Some(snap) = journal.snapshot() else {
        return false;
    };
    let rel_bytes = entity.identity.path_bytes();
    let Some(committed_entity) = rel_bytes
        .and_then(|bytes| snap.committed_entities.get(bytes))
        .or_else(|| {
            snap.materialized_path_for(dest_rel_path)
                .and_then(|mat_rel| {
                    snap.committed_entities
                        .get(mat_rel.as_os_str().as_encoded_bytes())
                })
        })
    else {
        return false;
    };
    if !committed_entity.metadata.errors.is_empty() || committed_entity.is_dir()
    {
        return false;
    }
    if !snap.applied_directories.is_empty() {
        // Reason for fallback: top-level relative paths without a parent directory reside in the destination root "."
        let parent_rel = entity
            .identity
            .relative_path
            .as_deref()
            .and_then(Path::parent)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if dest_dir
            .authorize_metadata(parent_rel, options.existing_entry_policy)
            .is_err()
        {
            return false;
        }
    }
    match (&entity.kind, &committed_entity.kind) {
        (
            FileEntityKind::Regular { size, sha256, .. },
            FileEntityKind::Regular {
                size: committed_size,
                sha256: committed_sha256,
                ..
            },
        ) => {
            if size != committed_size
                || *sha256 == [0_u8; 32]
                || (*committed_sha256 != [0_u8; 32]
                    && sha256 != committed_sha256)
            {
                return false;
            }
        }
        (
            FileEntityKind::Hardlink {
                target_relative_path,
            },
            FileEntityKind::Hardlink {
                target_relative_path: committed_target,
            },
        ) => {
            if target_relative_path != committed_target {
                return false;
            }
        }
        (FileEntityKind::Hardlink { .. }, FileEntityKind::Regular { .. }) => {}
        (
            FileEntityKind::Symlink { target },
            FileEntityKind::Symlink {
                target: committed_target,
            },
        ) => {
            if target != committed_target {
                return false;
            }
        }
        (a, b) if a != b => return false,
        _ => {}
    }
    let check_atime = args.should_check_atime()
        || (entity.is_regular()
            && committed_entity.metadata.used_noatime()
            && !args.best_effort_metadata);
    verify_materialized_entity_ext(
        effective_dest_path,
        entity,
        options.strict_lossless,
        check_atime,
        args.should_check_ctime(),
        options.check_birthtime,
    )
    .is_ok()
}

fn canonicalize_preserving_missing_or_leaf(
    path: &Path,
    preserve_leaf: bool,
) -> Result<PathBuf> {
    if !preserve_leaf {
        if let Ok(canonical) = std::fs::canonicalize(path) {
            return Ok(canonical);
        }
    }
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .context("Failed to read current working directory")?
            .join(path)
    };
    let mut suffix: Vec<std::ffi::OsString> = Vec::new();
    let mut cur = abs.as_path();
    loop {
        if (!preserve_leaf || !suffix.is_empty())
            && let Ok(mut canonical_base) = std::fs::canonicalize(cur)
        {
            for comp in suffix.into_iter().rev() {
                canonical_base.push(comp);
            }
            return Ok(canonical_base);
        }
        let Some(name) = cur.file_name() else {
            return std::fs::canonicalize(cur).with_context(|| {
                format!("Failed to canonicalize path {}", path.display())
            });
        };
        suffix.push(name.to_os_string());
        // Reason for fallback: relative or root-adjacent path with empty parent resolves to current directory "."
        cur = cur
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
    }
}

pub(crate) fn compute_journal_relative_path(
    journal_dest: &Path,
    dest_path: &Path,
) -> Result<PathBuf> {
    // Reason for fallback: path not prefixed with "./" retains original path unchanged
    let norm_dest = dest_path.strip_prefix("./").unwrap_or(dest_path);
    // Reason for fallback: path not prefixed with "./" retains original path unchanged
    let norm_journal = journal_dest.strip_prefix("./").unwrap_or(journal_dest);

    if norm_journal.as_os_str().is_empty() || norm_journal == Path::new(".") {
        return Ok(norm_dest.to_path_buf());
    }

    if let Ok(rel) = norm_dest.strip_prefix(norm_journal) {
        // Reason for fallback: path not prefixed with "./" retains original path unchanged
        return Ok(rel.strip_prefix("./").unwrap_or(rel).to_path_buf());
    }
    if let Ok(rel) = dest_path.strip_prefix(journal_dest) {
        return Ok(rel.to_path_buf());
    }
    if norm_journal.is_relative()
        && dest_path.is_absolute()
        && let Ok(cwd) = std::env::current_dir()
        && let Ok(rel) = dest_path.strip_prefix(cwd.join(norm_journal))
    {
        return Ok(rel.to_path_buf());
    }

    let canonical_root =
        canonicalize_preserving_missing_or_leaf(journal_dest, false)
            .with_context(|| {
                format!(
                    "Failed to resolve journal destination {}",
                    journal_dest.display()
                )
            })?;
    if let Ok(relative) = dest_path.strip_prefix(&canonical_root) {
        return Ok(relative.to_path_buf());
    }
    let canonical_dest =
        canonicalize_preserving_missing_or_leaf(dest_path, true).with_context(
            || format!("Failed to resolve journal entry {}", dest_path.display()),
        )?;
    let relative = canonical_dest
        .strip_prefix(&canonical_root)
        .with_context(|| {
            format!(
                "Journal entry {} is outside destination {}",
                dest_path.display(),
                canonical_root.display()
            )
        })?;
    Ok(relative.to_path_buf())
}

fn validate_copy_source(
    snapshot: &ctb_io::file::payload::SourceSnapshot,
    entity: &mut FileEntity,
    journal: &mut StateJournal,
) -> Result<()> {
    snapshot.retain_changes(snapshot.validate()?)?;
    crate::journal::capture::finalize_warnings(
        snapshot,
        entity,
        &mut |code, warning| journal.record_warning(code, warning),
    )
}

fn record_materialization_warnings(
    journal: &mut StateJournal,
    entity: &mut FileEntity,
    warnings: Vec<String>,
) -> Result<()> {
    for warning in warnings {
        entity.metadata.push_warning(warning.clone());
        journal.record_warning("FileMaterializationWarning", &warning)?;
        warn_fmt!("{}: {}", entity.identity.display_path(), warning);
    }
    Ok(())
}

fn record_materialization_failure(
    journal: &mut StateJournal,
    dest_path: &Path,
    entity: &FileEntity,
    error: &anyhow::Error,
) -> Result<()> {
    let mut failed_entity = entity.clone();
    failed_entity
        .metadata
        .push_error(format!("Materialization failed: {error:#}"));
    record_journal_entry(journal, dest_path, &failed_entity)?;
    journal.commit_batch()
}

fn record_journal_entry(
    journal: &mut StateJournal,
    dest_path: &Path,
    entity: &FileEntity,
) -> Result<()> {
    let mut journal_entity = entity.clone();
    let rel = compute_journal_relative_path(journal.destination(), dest_path)?;
    if !rel.as_os_str().is_empty() && rel != Path::new(".") {
        if let Some(orig_rel) = journal_entity
            .metadata
            .source_relative_path()
            .or_else(|| journal_entity.identity.relative_path.clone())
        {
            if !orig_rel.as_os_str().is_empty()
                && orig_rel != Path::new(".")
                && orig_rel != rel
            {
                journal_entity
                    .metadata
                    .set_materialized_relative_path(&orig_rel, &rel);
            }
        }
    }
    journal_entity.identity.relative_path = Some(rel);
    journal.record_entity(&journal_entity);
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
mod fidelity_tests {
    use super::*;
    use crate::args::default_test_args;
    use crate::journal::read_journal_snapshot;

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_final_tree_best_effort_late_warnings_persist_before_completion()
    -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        for fail_persistence in [false, true] {
            let temporary = tempfile::tempdir()?;
            let source = temporary.path().join("source");
            let destination = temporary.path().join("destination");
            std::fs::create_dir(&source)?;
            std::fs::create_dir(&destination)?;
            let journal_path = temporary.path().join("copy.cscjournal");
            let descriptor_path = temporary.path().join("copy.cscdesc");
            let mut journal = StateJournal::create_at_path(
                &journal_path,
                &descriptor_path,
                std::slice::from_ref(&source),
                &destination,
            )?;
            let mut args = default_test_args(
                vec![source.clone(), destination.clone()],
                temporary.path().to_path_buf(),
            );
            args.on_source_change = SourceChangePolicy::BestEffort;
            args.continue_on_error = true;
            let mut captured = CapturedSource::capture(
                &source,
                Some(&source),
                &Default::default(),
                args.on_source_change == SourceChangePolicy::BestEffort,
            )?;
            let mut tree = crate::journal::capture::CapturedTree::default();
            tree.retain(&captured.snapshot);
            let early_warning =
                format!("early cleanup warning: {}", source.display());
            captured
                .snapshot
                .retain_cleanup_warnings(vec![early_warning.clone()])?;
            validate_copy_source(
                &captured.snapshot,
                &mut captured.entity,
                &mut journal,
            )?;
            record_journal_entry(&mut journal, &destination, &captured.entity)?;
            journal.commit_batch()?;
            tree.validate()?;

            let mode = std::fs::metadata(&source)?.permissions().mode() ^ 0o100;
            std::fs::set_permissions(
                &source,
                std::fs::Permissions::from_mode(mode),
            )?;
            let late_cleanup =
                format!("late cleanup warning: {}", source.display());
            captured
                .snapshot
                .retain_cleanup_warnings(vec![late_cleanup.clone()])?;
            if fail_persistence {
                std::fs::remove_file(&descriptor_path)?;
                std::fs::create_dir(&descriptor_path)?;
            }
            let mut stats = CopyStats::default();
            let result =
                finalize_copy_pipeline(&tree, &args, &mut journal, &mut stats);
            assert_eq!(result.is_err(), fail_persistence, "{result:?}");
            let recorded = read_journal_snapshot(&journal_path)?;
            assert_eq!(recorded.is_completed, !fail_persistence);
            assert!(recorded.errors.is_empty());
            assert_eq!(
                recorded
                    .warnings
                    .iter()
                    .filter(|record| record.message == early_warning)
                    .count(),
                1
            );
            let changed = recorded
                .warnings
                .iter()
                .find(|record| record.code == "SourceModifiedDuringCopy")
                .context("Missing late source change warning")?;
            assert!(changed.message.contains(&source.display().to_string()));
            assert!(
                changed
                    .message
                    .contains("changed during copy; proceeding best-effort")
            );
            if fail_persistence {
                assert!(
                    format!("{:#}", result.unwrap_err())
                        .contains("operation is durable")
                );
                assert!(journal.pending_descriptor_status().is_some());
            } else {
                assert_eq!(
                    recorded
                        .warnings
                        .iter()
                        .filter(|record| record.message == late_cleanup)
                        .count(),
                    1
                );
                let descriptor = std::fs::read_to_string(&descriptor_path)?;
                assert!(
                    descriptor
                        .contains("Status: Completed with 3 warning(s)\n")
                );
                assert!(!descriptor.contains("Status: Completed\n"));
                tree.validate()?;
                let mut repeated = Vec::new();
                tree.visit_pending_warnings(&mut |code, warning| {
                    repeated.push((code.to_owned(), warning.to_owned()));
                    Ok(())
                })?;
                assert!(repeated.is_empty());
                assert_eq!(
                    read_journal_snapshot(&journal_path)?.warnings,
                    recorded.warnings
                );
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_final_tree_change_after_validated_fixup_is_journaled_before_completion()
    -> Result<()> {
        for continue_on_error in [false, true] {
            let temporary = tempfile::tempdir()?;
            let source = temporary.path().join("source");
            let destination = temporary.path().join("destination");
            std::fs::create_dir(&source)?;
            std::fs::create_dir(&destination)?;
            let journal_path = temporary.path().join("copy.cscjournal");
            let descriptor_path = temporary.path().join("copy.cscdesc");
            let mut journal = StateJournal::create_at_path(
                &journal_path,
                &descriptor_path,
                std::slice::from_ref(&source),
                &destination,
            )?;
            let mut captured = CapturedSource::capture(
                &source,
                Some(&source),
                &Default::default(),
                false,
            )?;
            let mut captured_tree =
                crate::journal::capture::CapturedTree::default();
            captured_tree.retain(&captured.snapshot);
            validate_copy_source(
                &captured.snapshot,
                &mut captured.entity,
                &mut journal,
            )?;
            record_journal_entry(&mut journal, &destination, &captured.entity)?;
            journal.commit_batch()?;
            captured_tree.validate()?;

            std::fs::rename(&source, temporary.path().join("original-source"))?;
            std::fs::create_dir(&source)?;
            let mut args = default_test_args(
                vec![source, destination],
                temporary.path().to_path_buf(),
            );
            args.continue_on_error = continue_on_error;
            let mut stats = CopyStats {
                dirs_created: 1,
                ..Default::default()
            };
            let result = finalize_copy_pipeline(
                &captured_tree,
                &args,
                &mut journal,
                &mut stats,
            );
            assert_eq!(result.is_ok(), continue_on_error, "{result:?}");
            let snapshot = read_journal_snapshot(&journal_path)?;
            assert_eq!(snapshot.errors.len(), 1);
            assert!(matches!(
                snapshot.errors[0].stage,
                JournalErrorStage::PostCheck
            ));
            assert_eq!(snapshot.errors[0].path, journal.destination());
            assert_eq!(snapshot.is_completed, continue_on_error);
            assert!(!snapshot.is_completed || !snapshot.errors.is_empty());
            assert_eq!(snapshot.committed_entities.len(), 1);
            assert_eq!(stats.files_failed, u64::from(continue_on_error));
            assert_eq!(stats.dirs_created, 1);
            let descriptor = std::fs::read_to_string(&descriptor_path)?;
            assert!(descriptor.contains("ErrorsCount: 1\n"));
            assert!(!descriptor.contains("Status: Completed\n"));
            if continue_on_error {
                assert!(
                    descriptor.contains("Status: Completed with 1 error(s)\n")
                );
            } else {
                let error = result.unwrap_err();
                assert!(
                    format!("{error:#}")
                        .contains(&snapshot.errors[0].error_message)
                );
                assert!(descriptor.contains("Status: Failed: "));
            }
            assert!(journal.pending_descriptor_status().is_none());
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn capture_copy_retains_snapshot_cleanup_warning_once() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let path = temporary.path().join("link");
        std::os::unix::fs::symlink("target", &path)?;
        let mut source =
            CapturedSource::capture(&path, None, &Default::default(), false)?;
        let destination = temporary.path().join("destination");
        let journal_path = temporary.path().join("copy.cscjournal");
        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &temporary.path().join("copy.cscdesc"),
            std::slice::from_ref(&path),
            &destination,
        )?;
        record_entity_warnings(&source.entity, &mut journal)?;
        let warning = "injected symlink cleanup warning".to_owned();
        source
            .snapshot
            .retain_cleanup_warnings(vec![warning.clone()])?;
        validate_copy_source(
            &source.snapshot,
            &mut source.entity,
            &mut journal,
        )?;
        validate_copy_source(
            &source.snapshot,
            &mut source.entity,
            &mut journal,
        )?;
        record_journal_entry(
            &mut journal,
            &destination.join("link"),
            &source.entity,
        )?;
        journal.commit_batch()?;
        let recorded = read_journal_snapshot(&journal_path)?;
        ensure!(
            recorded
                .warnings
                .iter()
                .filter(|record| record.message == warning)
                .count()
                == 1
        );
        ensure!(
            recorded
                .committed_entities
                .values()
                .any(|entity| entity.metadata.warnings.contains(&warning))
        );
        ensure!(source.snapshot.cleanup_warnings()?.contains(&warning));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_materialization_fidelity_warnings_are_journaled() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        std::fs::write(&source, b"payload").unwrap();
        let destination = temp.path().join("destination");
        let root = SandboxableDir::create_or_open(&destination).unwrap();
        let mut entity =
            FileEntity::from_filesystem(&source, Some(temp.path())).unwrap();
        entity.metadata.native.as_mut().unwrap().values.insert(
            "future.attribute".to_owned(),
            ctb_io::file::metadata::NativeMetadataValue::Bytes(vec![
                0, 255, 128,
            ]),
        );
        let journal_path = temp.path().join("copy.cscjournal");
        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &temp.path().join("copy.cscdesc"),
            std::slice::from_ref(&source),
            &destination,
        )
        .unwrap();
        let mut strict_payload =
            ctb_io::file::MemoryPayloadSource::new(b"payload".to_vec())
                .unwrap();
        assert!(
            materialize_entity(
                &entity,
                Some(&mut strict_payload),
                &root,
                &MaterializeOptions::default()
            )
            .is_err()
        );
        assert!(!destination.join("source").exists());
        let mut options = MaterializeOptions {
            strict_lossless: false,
            ..Default::default()
        };
        for expected_identical in [false, true] {
            if expected_identical {
                options.existing_entry_policy =
                    ctb_io::file::ExistingEntryPolicy::Replace;
            }
            let mut payload =
                ctb_io::file::MemoryPayloadSource::new(b"payload".to_vec())
                    .unwrap();
            let receipt = materialize_entity(
                &entity,
                Some(&mut payload),
                &root,
                &options,
            )
            .unwrap();
            assert_eq!(
                receipt.skipped_identical,
                expected_identical && cfg!(unix)
            );
            assert!(
                receipt
                    .warnings
                    .iter()
                    .any(|warning| warning.contains("future.attribute"))
            );
            record_materialization_warnings(
                &mut journal,
                &mut entity,
                receipt.warnings,
            )
            .unwrap();
            record_journal_entry(
                &mut journal,
                &receipt.destination_path,
                &entity,
            )
            .unwrap();
            journal.commit_batch().unwrap();
            let snapshot = read_journal_snapshot(&journal_path).unwrap();
            assert!(
                snapshot.warnings.iter().any(|warning| warning.code
                    == "FileMaterializationWarning"
                    && warning.message.contains("future.attribute"))
            );
            let recorded = snapshot.committed_entities.values().next().unwrap();
            assert_eq!(recorded.metadata.warnings, entity.metadata.warnings);
            assert_eq!(recorded.metadata.native, entity.metadata.native);
            ctb_formats_dcstring::assert_dc_roundtrip(&recorded.metadata)
                .unwrap();
            assert_eq!(
                std::fs::read(&receipt.destination_path).unwrap(),
                b"payload"
            );
        }
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn test_windows_journal_paths_preserve_native_prefixes() {
        use ctb_io::file::identity::resolve_relative_path_for_os;
        let temp = tempfile::tempdir().unwrap();
        let sources = vec![
            PathBuf::from(r"C:\source"),
            PathBuf::from(r"\\server\share\source"),
        ];
        let destination = PathBuf::from(r"\\?\D:\destination");
        let journal_path = temp.path().join("copy.cscjournal");
        let journal = StateJournal::create_at_path(
            &journal_path,
            &temp.path().join("copy.cscdesc"),
            &sources,
            &destination,
        )
        .unwrap();
        let snapshot = read_journal_snapshot(journal.journal_path()).unwrap();
        assert_eq!(snapshot.sources, sources);
        assert_eq!(snapshot.destination, destination);
        assert!(resolve_relative_path_for_os(br"C:\source", false).is_err());
        assert!(
            resolve_relative_path_for_os(br"C:\source:stream", true).is_err()
        );
    }

    #[crate::ctb_test]
    fn test_native_fidelity_errors_and_warnings_are_journaled() {
        for continue_on_error in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let source = temp.path().join("source");
            let destination = temp.path().join("destination");
            let journal_path = temp.path().join("copy.cscjournal");
            let desc_path = temp.path().join("copy.cscdesc");
            let mut journal = StateJournal::create_at_path(
                &journal_path,
                &desc_path,
                std::slice::from_ref(&source),
                &destination,
            )
            .unwrap();
            let mut entity =
                FileEntity::inaccessible(&source, None, "read failure");
            entity
                .metadata
                .push_warning("Native stream enumeration is unsupported");
            entity.metadata.push_warning("Failed to query file extents: sparse layout fidelity is unknown");
            entity.streams.push(
                ctb_io::file::AttachedStream::from_data(
                    Some(ctb_io::file::StreamName::from_windows_utf16(&[
                        58, 55296, 58, 36, 68, 65, 84, 65,
                    ])),
                    ctb_io::file::StreamKind::NtfsAlternateDataStream,
                    b"stream payload".to_vec(),
                )
                .unwrap(),
            );
            record_entity_warnings(&entity, &mut journal).unwrap();
            let native_error = std::io::Error::from_raw_os_error(2);
            let native_message = native_error.to_string();
            let error = anyhow::Error::new(native_error)
                .context("Failed to write Windows alternate data stream WindowsUtf16([58, 55296])")
                .context("copying source -> destination");
            record_materialization_failure(
                &mut journal,
                &destination,
                &entity,
                &error,
            )
            .unwrap();
            let mut args = default_test_args(
                vec![source.clone(), destination],
                temp.path().to_path_buf(),
            );
            args.continue_on_error = continue_on_error;
            let mut stats = CopyStats::default();
            let result = handle_item_error(
                &source,
                JournalErrorStage::Materialize,
                error,
                &args,
                &mut journal,
                &mut stats,
            );
            assert_eq!(result.is_ok(), continue_on_error);
            let snapshot = read_journal_snapshot(&journal_path).unwrap();
            assert_eq!(snapshot.errors.len(), 1);
            assert_eq!(snapshot.errors[0].os_error, Some(2));
            assert!(
                snapshot.errors[0]
                    .error_message
                    .contains("copying source -> destination")
            );
            assert!(
                snapshot.errors[0]
                    .error_message
                    .contains("WindowsUtf16([58, 55296])")
            );
            assert!(snapshot.errors[0].error_message.contains(&native_message));
            assert_eq!(snapshot.warnings.len(), entity.metadata.warnings.len());
            for (recorded, expected) in
                snapshot.warnings.iter().zip(&entity.metadata.warnings)
            {
                assert_eq!(recorded.code, "FileReadWarning");
                assert_eq!(&recorded.message, expected);
            }
            let recorded = snapshot.committed_entities.values().next().unwrap();
            assert_eq!(recorded.metadata.warnings, entity.metadata.warnings);
            assert!(
                recorded.metadata.errors.iter().any(
                    |message| message.contains("WindowsUtf16([58, 55296])")
                )
            );
            assert_eq!(recorded.streams[0].name, entity.streams[0].name);
            assert_eq!(recorded.streams[0].kind, entity.streams[0].kind);
            assert_eq!(recorded.streams[0].data, None);
            assert_eq!(
                recorded.streams[0].entity.kind,
                entity.streams[0].entity.kind
            );
        }
    }

    #[crate::ctb_test]
    fn test_continue_on_error_cannot_discard_journal_failure() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        let desc_path = temp.path().join("copy.cscdesc");
        let mut journal = StateJournal::create_at_path(
            &temp.path().join("copy.cscjournal"),
            &desc_path,
            std::slice::from_ref(&source),
            &destination,
        )
        .unwrap();
        std::fs::remove_file(&desc_path).unwrap();
        std::fs::create_dir(&desc_path).unwrap();
        let mut args = default_test_args(
            vec![source.clone(), destination],
            temp.path().to_path_buf(),
        );
        args.continue_on_error = true;
        let mut stats = CopyStats::default();
        let error = handle_item_error(
            &source,
            JournalErrorStage::Materialize,
            anyhow::anyhow!("Native stream could not be preserved"),
            &args,
            &mut journal,
            &mut stats,
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Native stream could not be preserved")
        );
        assert_eq!(stats.files_failed, 0);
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
    use crate::args::{
        AppleDoubleStyle, default_test_args, default_verify_args,
    };
    use crate::cli::run_csc;
    use crate::journal::find_cscjournal;
    use crate::verifier::run_csc_verify;
    use ctb_utilities::cli::ToolResult;
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[crate::ctb_test]
    fn test_copy_tree_with_verify() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_dir");
        let dest = temp.path().join("dest_dir");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(src.join("sub")).expect("create src sub");
        fs::create_dir_all(&state).expect("create state dir");

        fs::write(src.join("file1.txt"), b"Hello, World!")
            .expect("write file1");
        fs::write(src.join("sub").join("file2.bin"), vec![42_u8; 1000])
            .expect("write file2");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Files copied:             2"));
                assert!(out.contains("Files verified:           2"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        assert_eq!(
            fs::read(dest.join("file1.txt")).expect("read file1"),
            b"Hello, World!"
        );
        assert_eq!(
            fs::read(dest.join("sub").join("file2.bin")).expect("read file2"),
            vec![42_u8; 1000]
        );
    }

    #[crate::ctb_test]
    fn test_hardlinks_preserved() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_links");
        let dest = temp.path().join("dest_links");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let f1 = src.join("orig.txt");
        fs::write(&f1, b"Shared content across hardlinks").expect("write orig");

        let f2 = src.join("link.txt");
        fs::hard_link(&f1, &f2).expect("create hardlink");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc");

        let dest_f1 = dest.join("orig.txt");
        let dest_f2 = dest.join("link.txt");

        let m1 = fs::metadata(&dest_f1).expect("meta1");
        let m2 = fs::metadata(&dest_f2).expect("meta2");

        #[cfg(unix)]
        {
            assert_eq!(m1.ino(), m2.ino());
            assert_eq!(m1.dev(), m2.dev());
            assert_eq!(m1.nlink(), 2);
        }
        #[cfg(windows)]
        {
            let id1 = ctb_io::file::identity::query_file_identity(&dest_f1)
                .expect("id1");
            let id2 = ctb_io::file::identity::query_file_identity(&dest_f2)
                .expect("id2");
            assert_eq!(id1, id2);
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_symlinks_preserved() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_sym");
        let dest = temp.path().join("dest_sym");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let target_file = src.join("target.txt");
        fs::write(&target_file, b"Symlink target data").expect("write target");

        let sym = src.join("sym.txt");
        std::os::unix::fs::symlink("target.txt", &sym).expect("create symlink");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc");

        let dest_sym = dest.join("sym.txt");
        assert!(dest_sym.is_symlink());
        let read = fs::read_link(&dest_sym).expect("read symlink");
        assert_eq!(read, PathBuf::from("target.txt"));
    }

    #[crate::ctb_test]
    fn test_hardlinks_across_destination_roots() {
        let temp = tempdir().unwrap();
        let first = temp.path().join("first");
        let second = temp.path().join("second");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir(&first).unwrap();
        fs::create_dir(&second).unwrap();
        fs::create_dir(&state).unwrap();
        fs::write(first.join("shared"), b"shared data").unwrap();
        fs::write(second.join("shared"), b"unrelated data").unwrap();
        fs::hard_link(first.join("shared"), second.join("linked")).unwrap();
        run_csc(default_test_args(
            vec![first, second, dest.clone()],
            state.clone(),
        ))
        .unwrap();
        assert_eq!(
            fs::read(dest.join("second/linked")).unwrap(),
            b"shared data"
        );
        assert_eq!(
            fs::read(dest.join("second/shared")).unwrap(),
            b"unrelated data"
        );
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(dest.join("first/shared")).unwrap().ino(),
            fs::metadata(dest.join("second/linked")).unwrap().ino()
        );
        #[cfg(windows)]
        assert_eq!(
            ctb_io::file::identity::query_file_identity(
                &dest.join("first/shared")
            )
            .unwrap(),
            ctb_io::file::identity::query_file_identity(
                &dest.join("second/linked")
            )
            .unwrap()
        );
        let result = run_csc_verify(&default_verify_args(
            find_cscjournal(&state),
            Some(dest),
        ))
        .unwrap();
        match result {
            ToolResult::Immediate { exit_code, .. } => assert_eq!(exit_code, 0),
            _ => panic!("Expected immediate verification result"),
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_compute_journal_relative_path_handles_symlinked_ancestor_and_dangling_leaf()
    -> Result<()> {
        let temp = tempdir()?;
        let private_tmp = temp.path().join("private_tmp");
        let symlink_tmp = temp.path().join("tmp");
        fs::create_dir(&private_tmp)?;
        std::os::unix::fs::symlink(&private_tmp, &symlink_tmp)?;

        let real_dest = private_tmp.join("job/destination");
        fs::create_dir_all(&real_dest)?;
        let symlink_dest = symlink_tmp.join("job/destination");
        let dangling_leaf = symlink_dest.join("dangling_link");
        std::os::unix::fs::symlink("nonexistent_target", &dangling_leaf)?;

        assert_eq!(
            compute_journal_relative_path(&real_dest, &dangling_leaf)?,
            Path::new("dangling_link")
        );
        assert_eq!(
            compute_journal_relative_path(
                &symlink_dest,
                &real_dest.join("nested/uncreated.bin")
            )?,
            Path::new("nested/uncreated.bin")
        );
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_relative_destination_preserves_hardlinks_and_exact_symlink_bytes()
    -> Result<()> {
        use crate::journal::read_journal_snapshot;
        use std::os::unix::ffi::OsStrExt;

        let cwd = std::env::current_dir()?;
        let temp = tempfile::tempdir_in(&cwd)?;
        let source = temp.path().join("source");
        let destination = temp.path().strip_prefix(&cwd)?.join("destination");
        let state = temp.path().join("state");
        fs::create_dir(&source)?;
        fs::create_dir(&state)?;
        fs::write(source.join("first"), b"shared data")?;
        fs::hard_link(source.join("first"), source.join("second"))?;
        let target = std::ffi::OsStr::from_bytes(b"./first//../\xff/");
        std::os::unix::fs::symlink(target, source.join("link"))?;

        run_csc(default_test_args(
            vec![source.join(""), destination.clone()],
            state.clone(),
        ))?;
        assert_eq!(
            fs::metadata(destination.join("first"))?.ino(),
            fs::metadata(destination.join("second"))?.ino()
        );
        assert_eq!(
            fs::read_link(destination.join("link"))?
                .as_os_str()
                .as_encoded_bytes(),
            target.as_bytes()
        );
        let journal_path = find_cscjournal(&state);
        let snapshot = read_journal_snapshot(&journal_path)?;
        assert!(snapshot.committed_entities.values().any(|entity|
            matches!(&entity.kind, FileEntityKind::Hardlink { target_relative_path }
                if !target_relative_path.to_bytes().starts_with(b"/"))));
        let result = run_csc_verify(&default_verify_args(
            journal_path,
            Some(destination),
        ))?;
        match result {
            ToolResult::Immediate { exit_code, .. } => assert_eq!(exit_code, 0),
            _ => panic!("Expected immediate verification result"),
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_copy_preserves_raw_apple_single_stems() -> Result<()> {
        use ctb_io::file::apple_double::{
            AppleFormat, AppleSingleExtension,
            create_apple_archive_from_entity, write_apple_single_double,
        };
        use std::os::unix::ffi::OsStringExt;

        let temp = tempfile::tempdir()?;
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        let state = temp.path().join("state");
        std::fs::create_dir(&source)?;
        std::fs::create_dir(&state)?;
        let raw_names = [
            std::ffi::OsString::from_vec(b"name\xff".to_vec()),
            std::ffi::OsString::from_vec(b"name\xfe".to_vec()),
            std::ffi::OsString::from("cafe\u{301}"),
            std::ffi::OsString::from("caf\u{e9}"),
        ];
        let mut names = Vec::new();
        for name in &raw_names {
            let data = name.as_encoded_bytes().to_vec();
            let entity = FileEntity::from_vec(data.clone());
            let archive = create_apple_archive_from_entity(
                &entity,
                AppleFormat::AppleSingle,
                Some(data),
            )?;
            let mut encoded = name.clone();
            encoded.push(".As");
            let encoded_path = source.join(&encoded);
            if encoded_path.exists() {
                // Filesystem normalizes NFC/NFD canonically (e.g. HFS+); keep a distinct stem.
                continue;
            }
            match std::fs::write(
                &encoded_path,
                write_apple_single_double(&archive)?,
            ) {
                Ok(()) => names.push(name.clone()),
                Err(err)
                    if matches!(
                        err.raw_os_error(),
                        Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                    ) => {}
                Err(err) => return Err(err.into()),
            }
        }
        ensure!(!names.is_empty());
        let mut args = default_test_args(
            vec![source.join(""), destination.clone()],
            state.clone(),
        );
        args.read_apple_single_with_extension = vec![AppleSingleExtension::As];
        run_csc(args)?;
        let journal_path = find_cscjournal(&state);
        let snapshot = crate::journal::read_journal_snapshot(&journal_path)?;
        for name in &names {
            ensure!(
                std::fs::read(destination.join(name))?
                    == name.as_encoded_bytes()
            );
            ensure!(
                snapshot.committed_entities.values().any(|entity| entity
                    .identity
                    .relative_path
                    .as_deref()
                    == Some(Path::new(name)))
            );
        }
        ensure!(std::fs::read_dir(destination)?.count() == names.len());
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_identical_checksum_does_not_authorize_metadata() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_skip");
        let dest = temp.path().join("dest_skip");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&dest).expect("create dest");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("file.txt"), b"Same data").expect("write src");
        fs::write(dest.join("file.txt"), b"Same data").expect("write dest");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        let original_mode = fs::metadata(dest.join("file.txt"))
            .unwrap()
            .permissions()
            .mode();
        assert!(run_csc(args).is_err());
        assert_eq!(fs::read(dest.join("file.txt")).unwrap(), b"Same data");
        assert_eq!(
            fs::metadata(dest.join("file.txt"))
                .unwrap()
                .permissions()
                .mode(),
            original_mode
        );
    }

    #[crate::ctb_test]
    fn test_resume_mode() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_res");
        let dest = temp.path().join("dest_res");
        let state = temp.path().join("state_res");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("first.txt"), b"First payload")
            .expect("write first");

        let args1 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );

        run_csc(args1).expect("run initial csc");

        // Locate created journal
        let mut journal_file = None;
        for entry in fs::read_dir(&state).expect("read state dir") {
            let entry = entry.expect("entry");
            if entry.path().extension().and_then(|e| e.to_str())
                == Some("cscjournal")
            {
                journal_file = Some(entry.path());
                break;
            }
        }
        let journal_path = journal_file.expect("found journal");

        // Now resume without specifying source or dest!
        let mut resume_args = default_test_args(Vec::new(), state.clone());
        resume_args.resume = Some(journal_path);
        resume_args.overwrite = true;

        let res = run_csc(resume_args).expect("run resume csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { stdout, .. } => {
                let out = String::from_utf8_lossy(&stdout);
                assert!(
                    out.contains("already marked Completed")
                        || out.contains("Summary")
                );
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_xattrs_and_streams_preserved() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_xattrs");
        let dest = temp.path().join("dest_xattrs");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("data.bin");
        fs::write(&file, b"Main stream payload").expect("write file");

        let attr1_payload = b"Value of attr 1";
        let attr2_payload = b"Multi-line\nstream\x00with\x01binary\xFFdata";
        let rsrc_payload = b"Native HFS+ resource fork\x00\xFF";

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        let mut used_windows_ads_companions = false;
        let mut has_native_resource_fork = false;
        match xattr::set(&file, "user.test_attr", attr1_payload) {
            Ok(()) => {
                xattr::set(&file, "user.complex_stream", attr2_payload)
                    .expect("set xattr 2");
            }
            Err(err) if err.raw_os_error() == Some(nix::libc::ENOTSUP) => {
                used_windows_ads_companions = true;
                fs::write(src.join("data.bin:user.test_attr"), attr1_payload)
                    .expect("write companion stream 1");
                fs::write(
                    src.join("data.bin:user.complex_stream"),
                    attr2_payload,
                )
                .expect("write companion stream 2");
                match xattr::set(&file, "com.apple.ResourceFork", rsrc_payload)
                {
                    Ok(()) => has_native_resource_fork = true,
                    Err(rsrc_err)
                        if rsrc_err.raw_os_error()
                            == Some(nix::libc::ENOTSUP) => {}
                    Err(rsrc_err) => {
                        panic!("set com.apple.ResourceFork: {rsrc_err:?}")
                    }
                }
                args.read_windows_ads = true;
                args.maybe_write_windows_ads = true;
            }
            Err(err) => panic!("set xattr 1: {err:?}"),
        }

        run_csc(args).expect("run csc with xattrs");

        let dest_file = dest.join("data.bin");
        assert_eq!(
            fs::read(&dest_file).expect("read dest"),
            b"Main stream payload"
        );

        if used_windows_ads_companions {
            assert_eq!(
                fs::read(dest.join("data.bin:user.test_attr"))
                    .expect("read dest companion stream 1"),
                attr1_payload
            );
            assert_eq!(
                fs::read(dest.join("data.bin:user.complex_stream"))
                    .expect("read dest companion stream 2"),
                attr2_payload
            );
            if has_native_resource_fork {
                let rsrc_val =
                    xattr::get(&dest_file, "com.apple.ResourceFork")
                        .expect("get com.apple.ResourceFork")
                        .expect("com.apple.ResourceFork exists");
                assert_eq!(rsrc_val, rsrc_payload);
            }
        } else {
            let val1 = xattr::get(&dest_file, "user.test_attr")
                .expect("get xattr 1")
                .expect("attr 1 exists");
            assert_eq!(val1, attr1_payload);

            let val2 = xattr::get(&dest_file, "user.complex_stream")
                .expect("get xattr 2")
                .expect("attr 2 exists");
            assert_eq!(val2, attr2_payload);
        }
    }

    #[crate::ctb_test]
    fn test_resume_repairs_committed_destination_without_nesting() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        let state = temp.path().join("state");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&state).unwrap();
        fs::write(source.join("data"), b"original").unwrap();
        let mut args =
            default_test_args(vec![source, destination.clone()], state.clone());
        args.no_verify_after = true;
        args.verify_after = false;
        run_csc(args).unwrap();
        fs::write(destination.join("data"), b"damaged!").unwrap();
        let journal_path = find_cscjournal(&state);
        let mut resume = default_test_args(Vec::new(), state.clone());
        resume.resume = Some(journal_path.clone());
        assert!(run_csc(resume.clone()).is_err());
        assert_eq!(fs::read(destination.join("data")).unwrap(), b"damaged!");
        resume.overwrite = true;
        run_csc(resume).unwrap();
        assert_eq!(fs::read(destination.join("data")).unwrap(), b"original");
        assert!(!destination.join("source").exists());
        assert!(
            crate::journal::read_journal_snapshot(&journal_path)
                .unwrap()
                .is_completed
        );

        fs::write(destination.join("data"), b"damaged!").unwrap();
        {
            use std::io::Write;
            let mut journal = fs::OpenOptions::new()
                .append(true)
                .open(&journal_path)
                .unwrap();
            journal.write_all(b"damaged tail").unwrap();
        }
        let malformed_journal = fs::read(&journal_path).unwrap();
        let mut resume = default_test_args(Vec::new(), state.clone());
        resume.resume = Some(journal_path.clone());
        let error = run_csc(resume)
            .err()
            .expect("Malformed records must not authorize destructive resume");
        assert!(format!("{error:#}").contains("Unsupported journal record"));
        assert_eq!(fs::read(destination.join("data")).unwrap(), b"damaged!");
        assert_eq!(fs::read(&journal_path).unwrap(), malformed_journal);
        assert!(!destination.join("source").exists());
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_unusual_filenames_and_stream_names() {
        use std::os::unix::ffi::OsStringExt;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_unusual");
        let dest = temp.path().join("dest_unusual");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        // 1. Filename with newlines
        let nl_file = src.join("file\nwith\nnewlines.txt");
        fs::write(&nl_file, b"Newlines in filename content")
            .expect("write nl_file");

        // 2. Filename with unusual punctuation and spaces
        let punc_file = src.join("special !@#$%^&*()_+-=[]{}|;',.<>?~.txt");
        fs::write(&punc_file, b"Punctuation content").expect("write punc_file");

        // 3. Misencoded non-UTF-8 raw byte filename (falling back to unusual NFD Unicode on UTF-8-enforcing filesystems like HFS+)
        let raw_mis_name = std::ffi::OsString::from_vec(
            b"misencoded_\xFF\xFE_\x80_junk.dat".to_vec(),
        );
        let raw_mis_file = src.join(&raw_mis_name);
        let (misencoded_name, mis_file) =
            match fs::write(&raw_mis_file, b"Misencoded filename payload") {
                Ok(()) => (raw_mis_name, raw_mis_file),
                Err(err)
                    if matches!(
                        err.raw_os_error(),
                        Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                    ) =>
                {
                    let fallback = std::ffi::OsString::from(
                        "unicode_\u{2603}_cafe\u{301}_junk.dat",
                    );
                    let fallback_file = src.join(&fallback);
                    fs::write(&fallback_file, b"Misencoded filename payload")
                        .expect("write fallback mis_file");
                    (fallback, fallback_file)
                }
                Err(err) => panic!("write mis_file: {err:?}"),
            };

        // 4. Stream name with binary junk (falling back to valid UTF-8 unusual stream name if kernel enforces UTF-8 xattr names,
        // and to alongside Windows ADS companions on kernels without arbitrary user.* xattrs)
        let raw_stream = std::ffi::OsString::from_vec(
            b"user.stream_\xFF\xFE_\x80_junk".to_vec(),
        );
        let fallback_utf8_stream =
            std::ffi::OsString::from("user.stream_\u{2603}_junk");
        let write_ads_companion = |stream_name: &std::ffi::OsStr| {
            let mut comp = mis_file.as_os_str().to_os_string();
            comp.push(":");
            comp.push(stream_name);
            fs::write(PathBuf::from(comp), b"Stream with binary name")
        };
        let mut used_windows_ads_companion = false;
        let misencoded_stream = match xattr::set(
            &mis_file,
            &raw_stream,
            b"Stream with binary name",
        ) {
            Ok(()) => raw_stream,
            Err(err)
                if matches!(
                    err.raw_os_error(),
                    Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                ) =>
            {
                match xattr::set(
                    &mis_file,
                    &fallback_utf8_stream,
                    b"Stream with binary name",
                ) {
                    Ok(()) => fallback_utf8_stream,
                    Err(err2)
                        if err2.raw_os_error()
                            == Some(nix::libc::ENOTSUP) =>
                    {
                        used_windows_ads_companion = true;
                        write_ads_companion(&fallback_utf8_stream)
                            .expect("write fallback companion stream");
                        fallback_utf8_stream
                    }
                    Err(err2) => panic!("set fallback stream: {err2:?}"),
                }
            }
            Err(err) if err.raw_os_error() == Some(nix::libc::ENOTSUP) => {
                used_windows_ads_companion = true;
                match write_ads_companion(&raw_stream) {
                    Ok(()) => raw_stream,
                    Err(comp_err)
                        if matches!(
                            comp_err.raw_os_error(),
                            Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                        ) =>
                    {
                        write_ads_companion(&fallback_utf8_stream)
                            .expect("write fallback companion stream");
                        fallback_utf8_stream
                    }
                    Err(comp_err) => {
                        panic!("write binary companion stream: {comp_err:?}")
                    }
                }
            }
            Err(err) => panic!("set binary stream: {err:?}"),
        };

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        if used_windows_ads_companion {
            args.read_windows_ads = true;
            args.maybe_write_windows_ads = true;
        }

        run_csc(args).expect("run csc with unusual names");

        assert_eq!(
            fs::read(dest.join("file\nwith\nnewlines.txt")).expect("read nl"),
            b"Newlines in filename content"
        );
        assert_eq!(
            fs::read(dest.join("special !@#$%^&*()_+-=[]{}|;',.<>?~.txt"))
                .expect("read punc"),
            b"Punctuation content"
        );

        let dest_mis = dest.join(&misencoded_name);
        assert_eq!(
            fs::read(&dest_mis).expect("read mis"),
            b"Misencoded filename payload"
        );

        if used_windows_ads_companion {
            let mut dest_comp = dest_mis.as_os_str().to_os_string();
            dest_comp.push(":");
            dest_comp.push(&misencoded_stream);
            assert_eq!(
                fs::read(PathBuf::from(dest_comp))
                    .expect("read binary companion stream"),
                b"Stream with binary name"
            );
        } else {
            let stream_val = xattr::get(&dest_mis, &misencoded_stream)
                .expect("get binary stream")
                .expect("stream exists");
            assert_eq!(stream_val, b"Stream with binary name");
        }
    }

    #[crate::ctb_test]
    fn test_long_path_names_and_deep_nesting() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_long");
        let dest = temp.path().join("dest_long");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&state).expect("create state");

        // Long filename of 240 bytes (close to NAME_MAX = 255)
        let long_filename = "a".repeat(240);
        let long_file = src.join(&long_filename);
        fs::create_dir_all(&src).expect("create src");
        fs::write(&long_file, b"Payload in file with 240-byte name")
            .expect("write long file");

        // Deep directory nesting (15 levels deep)
        let mut deep_dir = src.clone();
        for i in 0..15 {
            deep_dir = deep_dir.join(format!("level_{i}"));
        }
        fs::create_dir_all(&deep_dir).expect("create deep dir");
        let nested_file = deep_dir.join("deep_nested.txt");
        fs::write(&nested_file, b"Nested file content")
            .expect("write nested file");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc with long paths");

        assert_eq!(
            fs::read(dest.join(&long_filename)).expect("read long file"),
            b"Payload in file with 240-byte name"
        );

        let mut dest_deep = dest.clone();
        for i in 0..15 {
            dest_deep = dest_deep.join(format!("level_{i}"));
        }
        assert_eq!(
            fs::read(dest_deep.join("deep_nested.txt"))
                .expect("read nested file"),
            b"Nested file content"
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_sparse_file_preservation() {
        use ctb_io::file::{Extent as FileExtent, get_file_extents};
        use std::io::Seek;
        use std::io::SeekFrom;
        use std::io::Write;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_sparse");
        let dest = temp.path().join("dest_sparse");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let sparse_src = src.join("sparse.img");
        let mut f = fs::File::create(&sparse_src).expect("create sparse file");
        // Write header
        f.write_all(b"HeaderData").expect("write header");
        // Seek forward 10MB
        f.seek(SeekFrom::Start(10 * 1024 * 1024))
            .expect("seek 10MB");
        // Write tail
        f.write_all(b"TailData").expect("write tail");
        f.sync_data().expect("sync sparse src");
        drop(f);

        let src_meta = fs::metadata(&sparse_src).expect("src meta");
        let expected_len = src_meta.len();

        let src_supports_holes = {
            let src_file =
                fs::File::open(&sparse_src).expect("open src sparse");
            match get_file_extents(&src_file, expected_len) {
                Ok(extents) => {
                    extents.iter().any(|e| matches!(e, FileExtent::Hole { .. }))
                }
                Err(err)
                    if ctb_io::file::is_unsupported_extent_query_error(
                        &err,
                    ) =>
                {
                    false
                }
                Err(err) => panic!("get src extents: {err:#}"),
            }
        };

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc with sparse file");

        let dest_sparse = dest.join("sparse.img");
        let dest_meta = fs::metadata(&dest_sparse).expect("dest meta");
        assert_eq!(dest_meta.len(), expected_len);

        // Verify extents on dest independently of src so cross-FS behavior is checked faithfully
        let dest_file = fs::File::open(&dest_sparse).expect("open dest sparse");
        let dest_fs_info = ctb_io::file::filesystem::query_filesystem_info(
            &dest_sparse,
            &dest_meta,
        );
        match get_file_extents(&dest_file, expected_len) {
            Ok(extents) => {
                let has_hole = extents
                    .iter()
                    .any(|e| matches!(e, FileExtent::Hole { .. }));
                if src_supports_holes
                    && dest_fs_info.supports_sparse() != Some(false)
                {
                    assert!(
                        has_hole,
                        "Expected destination file to preserve sparse hole"
                    );
                } else if !src_supports_holes {
                    assert!(
                        !has_hole,
                        "Dense source file must remain dense on destination"
                    );
                }
            }
            Err(err)
                if ctb_io::file::is_unsupported_extent_query_error(&err) =>
            {
                assert!(
                    !src_supports_holes,
                    "Strict copy from sparse source to non-sparse destination should have failed before post-check"
                );
            }
            Err(err) => panic!("get dest extents: {err:#}"),
        }

        // Verify content integrity
        let mut dest_f = dest_file;
        let mut header = [0_u8; 10];
        dest_f.seek(SeekFrom::Start(0)).expect("seek to 0");
        std::io::Read::read_exact(&mut dest_f, &mut header)
            .expect("read header");
        assert_eq!(&header, b"HeaderData");

        dest_f
            .seek(SeekFrom::Start(10 * 1024 * 1024))
            .expect("seek to tail");
        let mut tail = [0_u8; 8];
        std::io::Read::read_exact(&mut dest_f, &mut tail).expect("read tail");
        assert_eq!(&tail, b"TailData");
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_timestamps_and_metadata_preserved() {
        use filetime::{FileTime, set_file_times};
        use std::os::unix::fs::PermissionsExt;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_meta");
        let dest = temp.path().join("dest_meta");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("custom_meta.txt");
        fs::write(&file, b"Testing metadata and timestamps")
            .expect("write file");

        // Set permissions 0o640 (rw-r-----)
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640))
            .expect("set permissions");

        // Set directory permissions 0o750 (rwxr-x---)
        fs::set_permissions(&src, fs::Permissions::from_mode(0o750))
            .expect("set dir perms");

        // Set specific mtime timestamp
        let custom_time = FileTime::from_unix_time(1_400_000_000, 500_000_000);
        set_file_times(&file, custom_time, custom_time)
            .expect("set file times");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc");

        let dest_file = dest.join("custom_meta.txt");
        let dm = fs::metadata(&dest_file).expect("dest meta");
        assert_eq!(dm.permissions().mode() & 0o777, 0o640);
        assert_eq!(dm.mtime(), 1_400_000_000);

        let d_dir = fs::metadata(&dest).expect("dest dir meta");
        assert_eq!(d_dir.permissions().mode() & 0o777, 0o750);
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_fifo_special_file_preserved() {
        use nix::sys::stat::Mode;
        use nix::unistd::mkfifo;
        use std::os::unix::fs::FileTypeExt;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_fifo");
        let dest = temp.path().join("dest_fifo");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let fifo_path = src.join("test.fifo");
        mkfifo(&fifo_path, Mode::from_bits_truncate(0o660)).expect("mkfifo");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );

        let res = run_csc(args).expect("run csc with fifo default skip");
        if let ToolResult::Immediate { stdout, .. } = res {
            let out_str = String::from_utf8_lossy(&stdout);
            assert!(out_str.contains("Special files skipped:    1"));
        }
        let dest_fifo = dest.join("test.fifo");
        assert!(!dest_fifo.exists(), "Default should skip FIFO");
        let skip_journal = crate::journal::find_cscjournal(&state);
        let skip_snap = crate::journal::read_journal_snapshot(&skip_journal)
            .expect("read skip journal");
        assert!(
            !skip_snap.is_committed(b"test.fifo"),
            "Skipped FIFO must not be falsely committed to the state journal"
        );

        // Direct single-file FIFO copy without explicit policy must fail without draining/corrupting source FIFO
        let direct_state = temp.path().join("state_direct");
        fs::create_dir_all(&direct_state).expect("create direct state");
        let direct_args = default_test_args(
            vec![fifo_path.clone(), temp.path().join("direct_out.fifo")],
            direct_state,
        );
        assert!(
            run_csc(direct_args).is_err(),
            "Direct FIFO copy without explicit special-file policy must fail"
        );

        // Now test with copy_specials_as_specials = true while bytes are queued in the source FIFO
        let fifo_rw = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&fifo_path)
            .expect("open fifo rw");
        {
            use std::io::Write;
            (&fifo_rw)
                .write_all(b"preserved queued fifo bytes")
                .expect("queue bytes in source fifo");
        }
        let dest_copy = temp.path().join("dest_fifo_copy");
        let state_copy = temp.path().join("state_dir_copy");
        fs::create_dir_all(&state_copy).expect("create state copy");
        let mut args_copy = default_test_args(
            vec![
                PathBuf::from(format!("{}/", src.display())),
                dest_copy.clone(),
            ],
            state_copy,
        );
        args_copy.copy_specials_as_specials = true;
        args_copy.best_effort_metadata = true;
        run_csc(args_copy).expect("run csc with copy_specials_as_specials");

        let dest_fifo_node = dest_copy.join("test.fifo");
        let meta =
            fs::symlink_metadata(&dest_fifo_node).expect("fifo metadata");
        assert!(
            meta.file_type().is_fifo(),
            "Expected created node to be a FIFO"
        );

        // Verify the queued bytes in the source FIFO were not drained or corrupted
        let mut buf = [0_u8; 27];
        {
            use std::io::Read;
            (&fifo_rw)
                .read_exact(&mut buf)
                .expect("read queued bytes from source fifo");
        }
        assert_eq!(&buf, b"preserved queued fifo bytes");

        // Unsupported special file (Unix domain socket) under --copy-specials-as-specials must fail cleanly
        let sock_path = src.join("unsupported.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&sock_path)
            .expect("bind unix socket");
        let dest_sock = temp.path().join("dest_sock_copy");
        let state_sock = temp.path().join("state_sock_copy");
        fs::create_dir_all(&state_sock).expect("create state sock");
        let mut args_sock = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest_sock],
            state_sock,
        );
        args_sock.copy_specials_as_specials = true;
        args_sock.best_effort_metadata = true;
        let sock_err = run_csc(args_sock).err().expect(
            "Unsupported socket must fail under --copy-specials-as-specials",
        );
        assert!(
            format!("{sock_err:#}").contains("Unsupported special file"),
            "Unexpected error: {sock_err:#}"
        );
        assert!(
            fs::symlink_metadata(&sock_path)
                .unwrap()
                .file_type()
                .is_socket()
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_fifo_copied_as_regular_file() {
        use nix::sys::stat::Mode;
        use nix::unistd::mkfifo;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_fifo_reg");
        let dest = temp.path().join("dest_fifo_reg");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let fifo_path = src.join("test.fifo");
        mkfifo(&fifo_path, Mode::from_bits_truncate(0o660)).expect("mkfifo");

        let writer_path = fifo_path.clone();
        let writer_handle = std::thread::spawn(move || {
            use std::io::Write;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .open(&writer_path)
                .expect("open fifo for write");
            file.write_all(b"Payload from named pipe")
                .expect("write to fifo");
        });

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.copy_fifos_as_regular_files = true;

        let res =
            run_csc(args).expect("run csc with copy_fifos_as_regular_files");
        writer_handle.join().expect("writer thread join");

        if let ToolResult::Immediate { stdout, .. } = res {
            let out_str = String::from_utf8_lossy(&stdout);
            assert!(out_str.contains("Files copied:             1"));
            assert!(out_str.contains("Bytes transferred:        23"));
        }

        let dest_file = dest.join("test.fifo");
        let meta =
            fs::symlink_metadata(&dest_file).expect("dest file metadata");
        assert!(meta.is_file(), "Expected created item to be a regular file");
        let contents = fs::read(&dest_file).expect("read dest file");
        assert_eq!(contents, b"Payload from named pipe");
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_empty_fifo_copied_as_regular_file() {
        use nix::sys::stat::Mode;
        use nix::unistd::mkfifo;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_empty_fifo");
        let dest = temp.path().join("dest_empty_fifo");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let fifo_path = src.join("empty.fifo");
        mkfifo(&fifo_path, Mode::from_bits_truncate(0o660)).expect("mkfifo");

        let writer_path = fifo_path.clone();
        let writer_handle = std::thread::spawn(move || {
            let _file = fs::OpenOptions::new()
                .write(true)
                .open(&writer_path)
                .expect("open fifo for write");
        });

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.copy_fifos_as_regular_files = true;

        run_csc(args)
            .expect("run csc with copy_fifos_as_regular_files for empty fifo");
        writer_handle.join().expect("writer thread join");

        let dest_file = dest.join("empty.fifo");
        let meta =
            fs::symlink_metadata(&dest_file).expect("dest file metadata");
        assert!(meta.is_file(), "Expected created item to be a regular file");
        let contents = fs::read(&dest_file).expect("read dest file");
        assert_eq!(contents, b"");
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_symlink_dangling_and_relative_target_preserved() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_dangling");
        let dest = temp.path().join("dest_dangling");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let sym = src.join("dangling.sym");
        std::os::unix::fs::symlink("../non_existent_folder/absent.txt", &sym)
            .expect("create dangling symlink");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );

        run_csc(args).expect("run csc");

        let dest_sym = dest.join("dangling.sym");
        assert!(dest_sym.is_symlink());
        let read = fs::read_link(&dest_sym).expect("read dangling symlink");
        assert_eq!(read, PathBuf::from("../non_existent_folder/absent.txt"));
    }

    #[crate::ctb_test]
    fn test_hardlinks_preserved_across_resume() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_hl_res");
        let dest = temp.path().join("dest_hl_res");
        let state = temp.path().join("state_hl_res");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let f1 = src.join("orig.txt");
        fs::write(&f1, b"Shared payload across resumed hardlinks")
            .expect("write orig");
        let anchor = temp.path().join("anchor.tmp");
        fs::hard_link(&f1, &anchor).expect("create anchor link");

        let args1 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(args1).expect("initial run");

        let journal_path = find_cscjournal(&state);

        // Simulate an interrupted run by stripping the 1-byte TAG_JOB_COMPLETED marker
        let f = fs::OpenOptions::new()
            .write(true)
            .open(&journal_path)
            .expect("open journal");
        let len = f.metadata().expect("meta").len();
        f.set_len(len.saturating_sub(1))
            .expect("truncate completion tag");
        drop(f);
        let desc_path = journal_path.with_extension("cscdesc");
        let _ = fs::remove_file(&desc_path);

        let f2 = src.join("link.txt");
        fs::hard_link(&f1, &f2).expect("create link");
        let _ = fs::remove_file(&anchor);

        let mut resume_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        resume_args.resume = Some(journal_path);
        resume_args.overwrite = true;
        run_csc(resume_args).expect("resume run");

        let dest_f1 = dest.join("orig.txt");
        let dest_f2 = dest.join("link.txt");

        let m1 = fs::metadata(&dest_f1).expect("meta1");
        let m2 = fs::metadata(&dest_f2).expect("meta2");

        #[cfg(unix)]
        {
            assert_eq!(m1.ino(), m2.ino(), "Inodes must match across resume");
            assert_eq!(m1.nlink(), 2, "Link count must be 2");
        }
        #[cfg(windows)]
        {
            let id1 = ctb_io::file::identity::query_file_identity(&dest_f1)
                .expect("id1");
            let id2 = ctb_io::file::identity::query_file_identity(&dest_f2)
                .expect("id2");
            assert_eq!(id1, id2, "File identities must match across resume");
        }
    }

    #[crate::ctb_test]
    fn test_best_effort_metadata_timestamp_tolerance() {
        use filetime::{FileTime, set_file_times};

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_be");
        let dest = temp.path().join("dest_be");
        let state = temp.path().join("state_be");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("file.txt");
        fs::write(&file, b"Timestamp drift test").expect("write file");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(args).expect("run csc");

        let journal_path = find_cscjournal(&state);

        let dest_file = dest.join("file.txt");
        let dest_meta = fs::metadata(&dest_file).expect("dest meta");
        let atime = FileTime::from_last_access_time(&dest_meta);
        let mtime = FileTime::from_last_modification_time(&dest_meta);
        set_file_times(
            &dest_file,
            atime,
            FileTime::from_unix_time(
                mtime.unix_seconds().saturating_add(1),
                mtime.nanoseconds(),
            ),
        )
        .expect("set drifted mtime");

        let mut strict_vargs =
            default_verify_args(journal_path.clone(), Some(dest.clone()));
        strict_vargs.best_effort = false;
        let res_strict = run_csc_verify(&strict_vargs).expect("verify strict");
        if let ToolResult::Immediate { stdout, .. } = res_strict {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("discrepancies detected")
                    || out.contains("mismatch"),
                "Strict mode must report timestamp mismatch: {out}"
            );
        }

        let mut be_vargs = default_verify_args(journal_path, Some(dest));
        be_vargs.best_effort = true;
        let res_be = run_csc_verify(&be_vargs).expect("verify best_effort");
        if let ToolResult::Immediate { stdout, .. } = res_be {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("OK") || out.contains("0 discrepancies"),
                "Best effort mode must tolerate 1s timestamp difference: {out}"
            );
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_csc_identical_file_metadata_requires_overwrite() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_skip");
        let dest = temp.path().join("dest_skip");
        let state1 = temp.path().join("state_dir1");
        let state2 = temp.path().join("state_dir2");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state1).expect("create state1");
        fs::create_dir_all(&state2).expect("create state2");

        let file_path = src.join("doc.txt");
        let payload = b"Lossless smart skipping integration test payload";
        fs::write(&file_path, payload).expect("write initial file");
        fs::set_permissions(&file_path, fs::Permissions::from_mode(0o600))
            .expect("chmod initial");

        // First copy: fresh write of 1 file
        let args1 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state1,
        );
        let res1 = run_csc(args1).expect("first copy");
        match res1 {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Files copied:             1"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        let dest_file = dest.join("doc.txt");
        assert_eq!(fs::read(&dest_file).expect("read dest"), payload);
        let meta1 = fs::metadata(&dest_file).expect("dest meta");
        assert_eq!(meta1.permissions().mode() & 0o7777, 0o600);

        // Update metadata on source file (change mode to 0o644)
        fs::set_permissions(&file_path, fs::Permissions::from_mode(0o644))
            .expect("chmod updated");

        // Second copy must explicitly authorize restoring metadata on existing entries.
        let mut args2 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state2,
        );
        assert!(run_csc(args2.clone()).is_err());
        assert_eq!(
            fs::metadata(&dest_file).unwrap().permissions().mode() & 0o7777,
            0o600
        );
        assert_eq!(fs::read(&dest_file).unwrap(), payload);
        args2.overwrite = true;
        let res2 = run_csc(args2).expect("second copy with explicit overwrite");
        match res2 {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Files copied:             1"));
                assert!(out.contains("Files verified:           1"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        // Verify that explicitly authorized replacement restores metadata to 0o644.
        let meta2 = fs::metadata(&dest_file).expect("dest meta after update");
        assert_eq!(meta2.permissions().mode() & 0o7777, 0o644);
        assert_eq!(
            fs::read(&dest_file).expect("read dest after update"),
            payload
        );
    }

    #[crate::ctb_test]
    fn test_csc_overwrite_rewrites_identical_file() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_always");
        let dest = temp.path().join("dest_always");
        let state1 = temp.path().join("state_dir1");
        let state2 = temp.path().join("state_dir2");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state1).expect("create state1");
        fs::create_dir_all(&state2).expect("create state2");

        let file_path = src.join("data.bin");
        let payload = b"Always overwrite payload verification";
        fs::write(&file_path, payload).expect("write data");

        // First copy
        let args1 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state1,
        );
        run_csc(args1).expect("first copy");

        // Second copy with overwrite = true
        let mut args2 = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state2,
        );
        args2.overwrite = true;

        let res2 = run_csc(args2).expect("always overwrite copy");
        match res2 {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Files copied:             1"));
                let payload_len = payload.len();
                assert!(out.contains(&format!(
                    "Bytes transferred:        {payload_len}"
                )));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    #[cfg(unix)]
    fn test_csc_file_overwrite_preserves_unrelated_hardlink() -> Result<()> {
        let temporary = tempdir()?;
        let source = temporary.path().join("source");
        let destination = temporary.path().join("destination");
        let alias = temporary.path().join("alias");
        let state = temporary.path().join("state");
        fs::create_dir(&state)?;
        fs::write(&source, b"new payload")?;
        fs::write(&destination, b"original payload")?;
        fs::set_permissions(&source, fs::Permissions::from_mode(0o644))?;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o600))?;
        fs::hard_link(&destination, &alias)?;
        let mut args =
            default_test_args(vec![source, destination.clone()], state);
        assert!(run_csc(args.clone()).is_err());
        assert_eq!(fs::read(&destination)?, b"original payload");
        assert_eq!(
            fs::metadata(&destination)?.permissions().mode() & 0o777,
            0o600
        );
        args.overwrite = true;
        run_csc(args)?;
        assert_eq!(fs::read(destination)?, b"new payload");
        assert_eq!(fs::read(&alias)?, b"original payload");
        assert_eq!(fs::metadata(alias)?.permissions().mode() & 0o777, 0o600);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_unknown_filesystem_error_and_allow_flags() {
        use ctb_io::file::{
            FilesystemInfo, clear_filesystem_cache, extract_device_id,
            set_cached_filesystem_info,
        };

        let _fs_lock = ctb_io::file::FS_CACHE_TEST_MUTEX.lock().unwrap();
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");
        fs::write(src.join("file.txt"), b"data").expect("write file");

        let meta = fs::metadata(&src).expect("read src metadata");
        let dev_id = ctb_io::file::extract_device_id_for_path(&src, &meta)
            .expect("Filesystem identity is required to exercise unknown-filesystem policy");

        // Simulate unknown filesystem
        set_cached_filesystem_info(
            dev_id,
            FilesystemInfo {
                fs_type: "unknown".to_string(),
                resolution_nsec: 1,
            },
        );

        // 1. Without best-effort-metadata and without allow-unknown-fs -> should error
        let mut args =
            default_test_args(vec![src.clone(), dest.clone()], state.clone());
        args.best_effort_metadata = false;
        args.allow_unknown_fs = false;
        match crate::cli::run_csc(args) {
            Err(err) => {
                assert!(
                    err.to_string().contains("Cannot detect filesystem type")
                );
            }
            Ok(_) => panic!("Expected error when filesystem is unknown"),
        }

        // 2. With allow-unknown-fs -> should succeed
        let dest2 = temp.path().join("dest2");
        let state2 = temp.path().join("state2");
        fs::create_dir_all(&state2).expect("create state2");
        let mut args2 = default_test_args(vec![src.clone(), dest2], state2);
        args2.best_effort_metadata = false;
        args2.allow_unknown_fs = true;
        match crate::cli::run_csc(args2) {
            Ok(_) => {}
            Err(e) => panic!("run_csc failed with allow_unknown_fs: {e:?}"),
        }

        // 3. With best-effort-metadata -> should succeed
        let dest3 = temp.path().join("dest3");
        let state3 = temp.path().join("state3");
        fs::create_dir_all(&state3).expect("create state3");
        let mut args3 = default_test_args(vec![src.clone(), dest3], state3);
        args3.best_effort_metadata = true;
        args3.allow_unknown_fs = false;
        match crate::cli::run_csc(args3) {
            Ok(_) => {}
            Err(e) => panic!("run_csc failed with best_effort_metadata: {e:?}"),
        }

        // Clean up cache
        clear_filesystem_cache();
    }

    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_csc_noatime_recorded_and_verified() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&dest).expect("create dest");
        fs::create_dir_all(&state).expect("create state");

        let f = src.join("test_file.txt");
        fs::write(&f, b"hello noatime test").expect("write file");

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        args.verify_after = true;
        args.overwrite = true;
        run_csc(args).expect("run csc");

        let journal_path = find_cscjournal(&state);
        let desc_path = journal_path.with_extension("cscdesc");
        assert!(desc_path.exists(), ".cscdesc must exist");
        let desc_content = fs::read_to_string(&desc_path).expect("read desc");
        assert!(
            desc_content.contains("NoatimeUsed: true"),
            "Descriptor should record NoatimeUsed: true when file owner copies file"
        );
    }

    #[crate::ctb_test]
    fn test_csc_copy_apple_double_alongside_roundtrip() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(src.join("hello.txt"), b"Hello Payload").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("hello.txt".to_string()),
            comment: Some("Test Comment".to_string()),
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: Some(ctb_io::file::FinderInfo {
                file_type: "TEXT".to_string(),
                file_creator: "ttxt".to_string(),
                label: ctb_io::file::FinderLabel::from_index(0),
                flags: ctb_io::file::FinderFlags::default(),
                location: (0, 0),
                folder_id: 0,
                extended: None,
                window_bounds: None,
            }),
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"Resource Fork Bytes".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(19),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let companion_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("._hello.txt"), companion_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_double_alongside = true;
        args.force_write_apple_double = Some(AppleDoubleStyle::Alongside);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert_eq!(fs::read(dest.join("hello.txt")).unwrap(), b"Hello Payload");
        assert!(
            dest.join("._hello.txt").exists(),
            "Companion ._hello.txt must exist on dest"
        );

        // Inspect entity with apple read options enabled
        let opts = ctb_io::file::AppleReadOptions {
            read_apple_double_alongside: true,
            ..ctb_io::file::AppleReadOptions::default()
        };
        let entity =
            ctb_io::file::FileEntity::from_filesystem_with_apple_options(
                &dest.join("hello.txt"),
                Some(&dest),
                &opts,
            )
            .unwrap();

        let rsrc_stream = entity
            .streams
            .iter()
            .find(|s| s.kind == ctb_io::file::StreamKind::MacOsResourceFork);
        assert!(rsrc_stream.is_some(), "Resource fork must be preserved");
        assert_eq!(
            rsrc_stream.unwrap().data.as_deref(),
            Some(&b"Resource Fork Bytes"[..])
        );
        assert_eq!(
            entity
                .metadata
                .apple
                .as_ref()
                .and_then(|a| a.finder_info.as_ref())
                .map(|f| f.file_type.as_str()),
            Some("TEXT")
        );
    }

    #[crate::ctb_test]
    fn test_csc_copy_apple_double_zip_roundtrip() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(src.join("zipdoc.txt"), b"Zip Payload").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("zipdoc.txt".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: Some(ctb_io::file::FinderInfo {
                file_type: "DOCU".to_string(),
                file_creator: "docu".to_string(),
                label: ctb_io::file::FinderLabel::from_index(0),
                flags: ctb_io::file::FinderFlags::default(),
                location: (0, 0),
                folder_id: 0,
                extended: None,
                window_bounds: None,
            }),
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"Zip Resource Fork".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(17),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let companion_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("._zipdoc.txt"), companion_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_double_alongside = true;
        args.force_write_apple_double = Some(AppleDoubleStyle::Zip);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert_eq!(fs::read(dest.join("zipdoc.txt")).unwrap(), b"Zip Payload");
        let macosx_companion = dest.join("__MACOSX").join("._zipdoc.txt");
        assert!(
            macosx_companion.exists(),
            "__MACOSX/._zipdoc.txt must exist on dest"
        );

        let opts = ctb_io::file::AppleReadOptions {
            read_apple_double_zip: true,
            ..ctb_io::file::AppleReadOptions::default()
        };
        let entity =
            ctb_io::file::FileEntity::from_filesystem_with_apple_options(
                &dest.join("zipdoc.txt"),
                Some(&dest),
                &opts,
            )
            .unwrap();

        let rsrc_stream = entity
            .streams
            .iter()
            .find(|s| s.kind == ctb_io::file::StreamKind::MacOsResourceFork);
        assert!(
            rsrc_stream.is_some(),
            "Resource fork must be preserved in zip style"
        );
        assert_eq!(
            rsrc_stream.unwrap().data.as_deref(),
            Some(&b"Zip Resource Fork"[..])
        );
    }

    #[crate::ctb_test]
    fn test_csc_copy_apple_double_netatalk_roundtrip() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(src.join("netadoc.bin"), b"Netatalk Payload").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("netadoc.bin".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: Some(ctb_io::file::FinderInfo {
                file_type: "BINA".to_string(),
                file_creator: "bina".to_string(),
                label: ctb_io::file::FinderLabel::from_index(0),
                flags: ctb_io::file::FinderFlags::default(),
                location: (0, 0),
                folder_id: 0,
                extended: None,
                window_bounds: None,
            }),
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"Netatalk Resource Data".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(22),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let companion_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("._netadoc.bin"), companion_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_double_alongside = true;
        args.force_write_apple_double = Some(AppleDoubleStyle::Netatalk);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert_eq!(
            fs::read(dest.join("netadoc.bin")).unwrap(),
            b"Netatalk Payload"
        );
        let netatalk_companion = dest.join(".AppleDouble").join("netadoc.bin");
        assert!(
            netatalk_companion.exists(),
            ".AppleDouble/netadoc.bin must exist on dest"
        );

        let opts = ctb_io::file::AppleReadOptions {
            read_apple_double_netatalk: true,
            ..ctb_io::file::AppleReadOptions::default()
        };
        let entity =
            ctb_io::file::FileEntity::from_filesystem_with_apple_options(
                &dest.join("netadoc.bin"),
                Some(&dest),
                &opts,
            )
            .unwrap();

        let rsrc_stream = entity
            .streams
            .iter()
            .find(|s| s.kind == ctb_io::file::StreamKind::MacOsResourceFork);
        assert!(
            rsrc_stream.is_some(),
            "Resource fork must be preserved in netatalk style"
        );
        assert_eq!(
            rsrc_stream.unwrap().data.as_deref(),
            Some(&b"Netatalk Resource Data"[..])
        );
    }

    #[crate::ctb_test]
    fn test_csc_copy_apple_single_roundtrip_and_no_as_extension() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();
        fs::write(src.join("my_file.txt"), b"AppleSingle Plain Data").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("my_file.txt".to_string()),
            comment: Some("Single Test Comment".to_string()),
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: Some(ctb_io::file::FinderInfo {
                file_type: "APPL".to_string(),
                file_creator: "macs".to_string(),
                label: ctb_io::file::FinderLabel::from_index(0),
                flags: ctb_io::file::FinderFlags::default(),
                location: (0, 0),
                folder_id: 0,
                extended: None,
                window_bounds: None,
            }),
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"Single Resource Fork Data".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(25),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let companion_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("._my_file.txt"), companion_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_double_alongside = true;
        args.force_write_apple_single = true;

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // AppleSingle file MUST NOT get a .as extension appended!
        assert!(
            dest.join("my_file.txt").exists(),
            "Destination file must be my_file.txt"
        );
        assert!(
            !dest.join("my_file.txt.as").exists(),
            "Destination file must NOT have .as appended"
        );

        // Verify magic bytes on disk are AppleSingle
        let disk_bytes = fs::read(dest.join("my_file.txt")).unwrap();
        let magic = u32::from_be_bytes(disk_bytes[..4].try_into().unwrap());
        assert_eq!(magic, ctb_io::file::APPLESINGLE_MAGIC_BE);

        // Read and decode with read_apple_single
        let opts = ctb_io::file::AppleReadOptions {
            read_apple_single: true,
            ..ctb_io::file::AppleReadOptions::default()
        };
        let entity =
            ctb_io::file::FileEntity::from_filesystem_with_apple_options(
                &dest.join("my_file.txt"),
                Some(&dest),
                &opts,
            )
            .unwrap();

        assert!(entity.is_regular());
        if let ctb_io::file::FileEntityKind::Regular { size, .. } = entity.kind
        {
            assert_eq!(size, 22); // length of b"AppleSingle Plain Data"
        } else {
            panic!("Expected regular entity");
        }

        let rsrc_stream = entity
            .streams
            .iter()
            .find(|s| s.kind == ctb_io::file::StreamKind::MacOsResourceFork);
        assert!(
            rsrc_stream.is_some(),
            "Resource fork must be preserved in AppleSingle"
        );
        assert_eq!(
            rsrc_stream.unwrap().data.as_deref(),
            Some(&b"Single Resource Fork Data"[..])
        );
        assert_eq!(
            entity
                .metadata
                .apple
                .as_ref()
                .and_then(|a| a.finder_info.as_ref())
                .map(|f| f.file_type.as_str()),
            Some("APPL")
        );
    }

    #[crate::ctb_test]
    fn test_csc_orphan_apple_double_preserved_during_traversal() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join("valid.txt"), b"Valid base file").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("valid.txt".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"valid rsrc".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(10),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let valid_companion_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("._valid.txt"), valid_companion_bytes).unwrap();

        // Orphaned AppleDouble companion (no sibling "orphan.txt")
        let orphan_archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("orphan.txt".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"orphan rsrc".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(11),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let orphan_bytes =
            ctb_io::file::write_apple_single_double(&orphan_archive).unwrap();
        fs::write(src.join("._orphan.txt"), orphan_bytes).unwrap();

        // Plain text file starting with "._" that is NOT an AppleDouble file
        fs::write(src.join("._fake.txt"), b"plain text not appledouble")
            .unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_double_alongside = true;
        args.maybe_write_apple_double = Some(AppleDoubleStyle::Alongside);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // 1. valid.txt must exist on dest
        assert!(dest.join("valid.txt").exists());

        // 2. Orphaned ._orphan.txt MUST NOT be omitted; it must be copied as an ordinary file
        assert!(
            dest.join("._orphan.txt").exists(),
            "Orphaned ._orphan.txt must be preserved on dest"
        );

        // 3. Fake ._fake.txt MUST NOT be omitted; it must be copied as an ordinary file
        assert!(
            dest.join("._fake.txt").exists(),
            "Fake ._fake.txt must be preserved on dest"
        );
        assert_eq!(
            fs::read(dest.join("._fake.txt")).unwrap(),
            b"plain text not appledouble"
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_csc_windows_ads_fixture_roundtrip_and_orphan_preservation() {
        let fixture_dir = ctb_utilities::manifest_fixture_path(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../file"),
            "windows_ads",
        );
        let expected_pan =
            fs::read(fixture_dir.join("example2 with lemurs.pan")).unwrap();
        let expected_pan_zone = fs::read(
            fixture_dir.join("example2 with lemurs.pan:Zone.Identifier"),
        )
        .unwrap();
        let expected_bin =
            fs::read(fixture_dir.join("example2 with lemurs-edited.bin"))
                .unwrap();
        let expected_bin_zone = fs::read(
            fixture_dir.join("example2 with lemurs-edited.bin:Zone.Identifier"),
        )
        .unwrap();

        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest_ads = temp.path().join("dest_ads");
        let dest_apple = temp.path().join("dest_apple");
        let state1 = temp.path().join("state1");
        let state2 = temp.path().join("state2");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state1).unwrap();
        fs::create_dir_all(&state2).unwrap();

        fs::write(src.join("example2 with lemurs.pan"), &expected_pan).unwrap();
        fs::write(
            src.join("example2 with lemurs.pan:Zone.Identifier"),
            &expected_pan_zone,
        )
        .unwrap();
        fs::write(src.join("example2 with lemurs-edited.bin"), &expected_bin)
            .unwrap();
        fs::write(
            src.join("example2 with lemurs-edited.bin:Zone.Identifier"),
            &expected_bin_zone,
        )
        .unwrap();
        // Orphaned Windows ADS file with no base sibling must be preserved as a normal file
        fs::write(
            src.join("orphan.bin:Zone.Identifier"),
            b"[ZoneTransfer]\r\nZoneId=3\r\n",
        )
        .unwrap();

        // 1. Copy with --read-windows-ads and --force-write-windows-ads: joins companions on read and recreates them on dest
        let mut args1 = default_test_args(
            vec![
                PathBuf::from(format!("{}/", src.display())),
                dest_ads.clone(),
            ],
            state1,
        );
        args1.read_windows_ads = true;
        args1.force_write_windows_ads = true;

        let res1 = run_csc(args1).expect("run csc windows ads");
        match res1 {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert_eq!(
            fs::read(dest_ads.join("example2 with lemurs.pan")).unwrap(),
            expected_pan
        );
        assert_eq!(
            fs::read(dest_ads.join("example2 with lemurs.pan:Zone.Identifier"))
                .unwrap(),
            expected_pan_zone
        );
        assert_eq!(
            fs::read(dest_ads.join("example2 with lemurs-edited.bin")).unwrap(),
            expected_bin
        );
        assert_eq!(
            fs::read(
                dest_ads
                    .join("example2 with lemurs-edited.bin:Zone.Identifier")
            )
            .unwrap(),
            expected_bin_zone
        );
        assert_eq!(
            fs::read(dest_ads.join("orphan.bin:Zone.Identifier")).unwrap(),
            b"[ZoneTransfer]\r\nZoneId=3\r\n"
        );

        // Diff src and dest_ads: must match cleanly with 0 untracked entries
        let mut diff_args =
            crate::args::default_diff_args(src.clone(), dest_ads.clone());
        diff_args.read_windows_ads = true;
        diff_args.criteria.ignore_ctime = true;
        let diff_report = crate::diff_engine::diff_paths(&diff_args).unwrap();
        assert!(
            diff_report.is_clean(),
            "Diff report not clean: {}",
            diff_report.format_human_report()
        );

        // 2. Copy from Windows ADS sidecars to AppleDouble alongside companions (cross-convention conversion!)
        let mut args2 = default_test_args(
            vec![
                PathBuf::from(format!("{}/", dest_ads.display())),
                dest_apple.clone(),
            ],
            state2,
        );
        args2.read_windows_ads = true;
        args2.force_write_apple_double = Some(AppleDoubleStyle::Alongside);

        let res2 = run_csc(args2).expect("run csc windows ads to appledouble");
        match res2 {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert!(dest_apple.join("._example2 with lemurs.pan").exists());
        assert!(
            !dest_apple
                .join("example2 with lemurs.pan:Zone.Identifier")
                .exists()
        );
        let ad_read_opts = ctb_io::file::AppleReadOptions {
            read_apple_double_alongside: true,
            ..Default::default()
        };
        let entity_from_apple =
            ctb_io::file::FileEntity::from_filesystem_with_apple_options(
                &dest_apple.join("example2 with lemurs.pan"),
                Some(&dest_apple),
                &ad_read_opts,
            )
            .unwrap();
        let zone_from_apple = entity_from_apple
            .streams
            .iter()
            .find(|s| {
                s.name.as_ref().is_some_and(|n| {
                    n.as_bytes().as_ref() == b"Zone.Identifier"
                })
            })
            .expect("Zone.Identifier preserved inside AppleDouble companion");
        assert_eq!(
            zone_from_apple.data.as_deref(),
            Some(expected_pan_zone.as_slice())
        );
    }

    #[crate::ctb_test]
    fn test_csc_directory_windows_ads_and_best_effort_stream_adaptation_journal_verify()
     {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // 1. Subdirectory with an alongside Windows ADS companion (`subdir:Zone.Identifier`)
        let subdir = src.join("subdir");
        fs::create_dir_all(&subdir).unwrap();
        let dir_zone =
            b"[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://example.com/\r\n";
        fs::write(src.join("subdir:Zone.Identifier"), dir_zone).unwrap();
        fs::write(subdir.join("inside.txt"), b"inside subdir").unwrap();

        // 2. Copy with --read-windows-ads and --force-write-windows-ads and verify with `verify_directory_against_manifest`
        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        args.read_windows_ads = true;
        args.force_write_windows_ads = true;

        let res = run_csc(args).expect("run csc directory windows ads");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert!(dest.join("subdir").is_dir());
        assert_eq!(
            fs::read(dest.join("subdir:Zone.Identifier")).unwrap(),
            dir_zone
        );
        assert_eq!(
            fs::read(dest.join("subdir").join("inside.txt")).unwrap(),
            b"inside subdir"
        );

        let verify_args = crate::args::default_verify_args(state, Some(dest));
        let verify_report =
            crate::verifier::verify_directory_against_manifest(&verify_args)
                .unwrap();
        assert!(
            verify_report.is_clean(),
            "csc verify must pass for directory Windows ADS companion: {}",
            verify_report.format_human_report()
        );

        // 3. Test AppleDouble with slashes/collisions converted to Windows ADS in best-effort mode:
        //    - Default mode must fail when stream name contains `/`
        //    - `--best-effort-metadata` must clean stream names, disambiguate collisions,
        //      record `materialized.stream_name` in the journal, and pass `verify_directory_against_manifest`!
        let src2 = temp.path().join("src2");
        let dest2_strict = temp.path().join("dest2_strict");
        let dest2_best = temp.path().join("dest2_best");
        let state2_strict = temp.path().join("state2_strict");
        let state2_best = temp.path().join("state2_best");
        fs::create_dir_all(&src2).unwrap();
        fs::create_dir_all(&state2_strict).unwrap();
        fs::create_dir_all(&state2_best).unwrap();

        fs::write(src2.join("doc.txt"), b"Document payload").unwrap();
        let mut doc_entity = ctb_io::file::FileEntity::from_filesystem(
            &src2.join("doc.txt"),
            Some(&src2),
        )
        .unwrap();
        doc_entity.streams = vec![
            ctb_io::file::AttachedStream::from_data(
                Some(ctb_io::file::StreamName::from_bytes(
                    b"stream/with/slash",
                )),
                ctb_io::file::StreamKind::ExtendedAttribute,
                b"slash-payload-1".to_vec(),
            )
            .unwrap(),
            ctb_io::file::AttachedStream::from_data(
                Some(ctb_io::file::StreamName::from_bytes(
                    b"stream\\with\\slash",
                )),
                ctb_io::file::StreamKind::ExtendedAttribute,
                b"slash-payload-2".to_vec(),
            )
            .unwrap(),
            ctb_io::file::AttachedStream::from_data(
                Some(ctb_io::file::StreamName::from_bytes(
                    b"stream:with:colon",
                )),
                ctb_io::file::StreamKind::ExtendedAttribute,
                b"colon-payload".to_vec(),
            )
            .unwrap(),
        ];
        let ad_bytes =
            ctb_io::file::serialize_apple_double_for_entity(&doc_entity)
                .unwrap();
        fs::write(src2.join("._doc.txt"), ad_bytes).unwrap();

        // Strict/default copy must fail because `stream/with/slash` is invalid as a sidecar filename
        let mut strict_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src2.display())), dest2_strict],
            state2_strict,
        );
        strict_args.read_apple_double_alongside = true;
        strict_args.force_write_windows_ads = true;
        assert!(
            run_csc(strict_args).is_err(),
            "Default/strict mode must fail on stream names containing path separators or colons"
        );

        // Best-effort copy must clean, disambiguate, record in journal, and verify!
        let mut best_args = default_test_args(
            vec![
                PathBuf::from(format!("{}/", src2.display())),
                dest2_best.clone(),
            ],
            state2_best.clone(),
        );
        best_args.read_apple_double_alongside = true;
        best_args.force_write_windows_ads = true;
        best_args.best_effort_metadata = true;
        let best_res =
            run_csc(best_args).expect("best-effort copy must succeed");
        match best_res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert!(dest2_best.join("doc.txt:stream⌿with⌿slash").exists());
        assert!(dest2_best.join("doc.txt:stream_with_colon").exists());

        // Verify journal recorded `materialized.stream_name` even when verify runs with best_effort = false!
        let mut verify_best_args =
            crate::args::default_verify_args(state2_best, Some(dest2_best));
        verify_best_args.criteria.best_effort = false;
        let verify_best_report =
            crate::verifier::verify_directory_against_manifest(
                &verify_best_args,
            )
            .unwrap();
        assert!(
            verify_best_report.is_clean(),
            "csc verify must pass for adapted & disambiguated streams using journal metadata: {}",
            verify_best_report.format_human_report()
        );
    }

    #[crate::ctb_test]
    fn test_csc_read_apple_single_with_extension_strips() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleSingle,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("doc".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: Some(b"Unpacked doc payload".to_vec()),
            resource_fork: None,
            data_fork_size: Some(20),
            resource_fork_size: None,
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let single_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("doc.as"), single_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_single_with_extension =
            vec![ctb_io::file::AppleSingleExtension::As];
        args.force_write_apple_double = Some(AppleDoubleStyle::Alongside);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // Extension .as must be stripped automatically upon valid AppleSingle decode
        assert!(
            dest.join("doc").exists(),
            "Stripped destination 'doc' must exist"
        );
        assert_eq!(
            fs::read(dest.join("doc")).unwrap(),
            b"Unpacked doc payload"
        );
        assert!(
            !dest.join("doc.as").exists(),
            "doc.as must not exist on dest"
        );
    }

    #[crate::ctb_test]
    fn test_csc_read_apple_single_non_applesingle_preserves_extension() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // Ordinary ActionScript source file (not AppleSingle)
        fs::write(src.join("script.as"), b"package { class Main {} }").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.read_apple_single_with_extension =
            vec![ctb_io::file::AppleSingleExtension::As];

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // Non-AppleSingle file must preserve its .as extension intact
        assert!(
            dest.join("script.as").exists(),
            "script.as must remain intact"
        );
        assert_eq!(
            fs::read(dest.join("script.as")).unwrap(),
            b"package { class Main {} }"
        );
        assert!(!dest.join("script").exists(), "script must not exist");
    }

    #[crate::ctb_test]
    fn test_csc_apple_single_dependency_ordering() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // Foo.as and Foo.as.as
        fs::write(src.join("Foo.as"), b"content of Foo.as").unwrap();
        fs::write(src.join("Foo.as.as"), b"content of Foo.as.as").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.force_write_apple_single = true;
        args.write_apple_single_with_extension =
            Some(ctb_io::file::AppleSingleExtension::As);

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // Foo.as -> Foo.as.as and Foo.as.as -> Foo.as.as.as
        assert!(dest.join("Foo.as.as").exists(), "Foo.as.as must exist");
        assert!(
            dest.join("Foo.as.as.as").exists(),
            "Foo.as.as.as must exist"
        );

        let d1 = fs::read(dest.join("Foo.as.as")).unwrap();
        let a1 = ctb_io::file::read_apple_single_double(&d1).unwrap();
        assert_eq!(a1.data_fork.as_deref(), Some(&b"content of Foo.as"[..]));

        let d2 = fs::read(dest.join("Foo.as.as.as")).unwrap();
        let a2 = ctb_io::file::read_apple_single_double(&d2).unwrap();
        assert_eq!(a2.data_fork.as_deref(), Some(&b"content of Foo.as.as"[..]));
    }

    #[crate::ctb_test]
    fn test_csc_apple_single_name_collision_preservation() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // Three files with potential collision: Foo, Foo.as, Foo.as.as
        fs::write(src.join("Foo"), b"content of Foo").unwrap();
        fs::write(src.join("Foo.as"), b"content of Foo.as").unwrap();
        fs::write(src.join("Foo.as.as"), b"content of Foo.as.as").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state,
        );
        args.force_write_apple_single = true;

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        // All three files must exist independently and not clobber each other
        assert!(dest.join("Foo").exists());
        assert!(dest.join("Foo.as").exists());
        assert!(dest.join("Foo.as.as").exists());

        let opts = ctb_io::file::AppleReadOptions {
            read_apple_single: true,
            ..ctb_io::file::AppleReadOptions::default()
        };

        let e1 = ctb_io::file::FileEntity::from_filesystem_with_apple_options(
            &dest.join("Foo"),
            Some(&dest),
            &opts,
        )
        .unwrap();
        let e2 = ctb_io::file::FileEntity::from_filesystem_with_apple_options(
            &dest.join("Foo.as"),
            Some(&dest),
            &opts,
        )
        .unwrap();
        let e3 = ctb_io::file::FileEntity::from_filesystem_with_apple_options(
            &dest.join("Foo.as.as"),
            Some(&dest),
            &opts,
        )
        .unwrap();

        if let ctb_io::file::FileEntityKind::Regular { size, .. } = e1.kind {
            assert_eq!(size, 14); // "content of Foo"
        }
        if let ctb_io::file::FileEntityKind::Regular { size, .. } = e2.kind {
            assert_eq!(size, 17); // "content of Foo.as"
        }
        if let ctb_io::file::FileEntityKind::Regular { size, .. } = e3.kind {
            assert_eq!(size, 20); // "content of Foo.as.as"
        }
    }

    #[crate::ctb_test]
    fn test_csc_read_apple_single_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // Sibling files: foo and foo.as
        fs::write(src.join("foo"), b"regular file foo").unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleSingle,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("foo".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: Some(b"applesingle foo".to_vec()),
            resource_fork: None,
            data_fork_size: Some(15),
            resource_fork_size: None,
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let single_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("foo.as"), single_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.read_apple_single_with_extension =
            vec![ctb_io::file::AppleSingleExtension::As];

        // Must bail out because both unpack/target 'foo'
        match run_csc(args) {
            Err(err) => {
                let err_msg = err.to_string();
                assert!(
                    err_msg.contains("collision")
                        || err_msg.contains("Target collision"),
                    "Error message must report collision: {err_msg}"
                );
            }
            Ok(_) => {
                panic!("Must error on target collision between foo and foo.as")
            }
        }
    }

    #[crate::ctb_test]
    fn test_csc_apple_double_companion_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join("file.txt"), b"base file").unwrap();
        // Independent file that happens to match the companion path
        fs::write(src.join("._file.txt"), b"independent not appledouble")
            .unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.force_write_apple_double = Some(AppleDoubleStyle::Alongside);

        match run_csc(args) {
            Err(err) => {
                let err_msg = err.to_string();
                assert!(
                    err_msg.contains("collision")
                        || err_msg.contains("Companion collision"),
                    "Error message must report collision: {err_msg}"
                );
            }
            Ok(_) => panic!(
                "Must error on companion collision with independent ._file.txt"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_netatalk_companion_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(src.join(".AppleDouble")).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join("file.txt"), b"base file").unwrap();
        // Preexisting independent file in .AppleDouble
        fs::write(
            src.join(".AppleDouble").join("file.txt"),
            b"independent netatalk",
        )
        .unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.force_write_apple_double = Some(AppleDoubleStyle::Netatalk);

        let res = run_csc(args);
        assert!(
            res.is_err(),
            "Must error on companion collision with independent .AppleDouble/file.txt"
        );
    }

    #[crate::ctb_test]
    fn test_csc_zip_apple_double_macosx_file_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join("__MACOSX"), b"regular file not dir").unwrap();
        fs::write(src.join("foo.txt"), b"some content").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.force_write_apple_double = Some(AppleDoubleStyle::Zip);

        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision") || msg.contains("__MACOSX"),
                    "Error must report __MACOSX collision: {msg}"
                );
            }
            Ok(_) => panic!(
                "Must bail on regular file __MACOSX collision with AppleDouble zip"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_netatalk_dot_appledouble_file_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join(".AppleDouble"), b"regular file not dir").unwrap();
        fs::write(src.join("foo.txt"), b"some content").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.force_write_apple_double = Some(AppleDoubleStyle::Netatalk);

        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision") || msg.contains(".AppleDouble"),
                    "Error must report .AppleDouble collision: {msg}"
                );
            }
            Ok(_) => panic!(
                "Must bail on regular file .AppleDouble collision with Netatalk"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_netatalk_parent_file_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join(".Parent"), b"regular file named .Parent").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.force_write_apple_double = Some(AppleDoubleStyle::Netatalk);

        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision") || msg.contains(".Parent"),
                    "Error must report .Parent collision: {msg}"
                );
            }
            Ok(_) => panic!(
                "Must bail on regular file .Parent collision with Netatalk metadata"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_foo_as_and_foo_as_as_target_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // foo.as is a regular file (not AppleSingle)
        fs::write(src.join("foo.as"), b"regular actionscript").unwrap();

        // foo.as.as is AppleSingle
        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleSingle,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("foo.as".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: Some(b"nested applesingle".to_vec()),
            resource_fork: None,
            data_fork_size: Some(18),
            resource_fork_size: None,
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let single_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("foo.as.as"), single_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.read_apple_single_with_extension =
            vec![ctb_io::file::AppleSingleExtension::As];

        // foo.as targets dest/foo.as; foo.as.as unpacks to dest/foo.as -> Collision!
        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision")
                        || msg.contains("Target collision"),
                    "Error must report collision: {msg}"
                );
            }
            Ok(_) => panic!(
                "Must bail on target collision between foo.as and foo.as.as"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_as_and_asf_target_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        let archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleSingle,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: Some("doc".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: Some(b"doc content".to_vec()),
            resource_fork: None,
            data_fork_size: Some(11),
            resource_fork_size: None,
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let single_bytes =
            ctb_io::file::write_apple_single_double(&archive).unwrap();
        fs::write(src.join("doc.as"), &single_bytes).unwrap();
        fs::write(src.join("doc.asf"), &single_bytes).unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        args.read_apple_single_with_extension = vec![
            ctb_io::file::AppleSingleExtension::As,
            ctb_io::file::AppleSingleExtension::Asf,
        ];

        // Both doc.as and doc.asf strip to dest/doc -> Collision!
        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision")
                        || msg.contains("Target collision"),
                    "Error must report collision: {msg}"
                );
            }
            Ok(_) => panic!(
                "Must bail on target collision between doc.as and doc.asf"
            ),
        }
    }

    #[crate::ctb_test]
    fn test_csc_double_dot_underscore_companion_collision_bailout() {
        let temp = tempdir().expect("tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&state).unwrap();

        // Independent ._foo and ._._foo files
        fs::write(src.join("._foo"), b"independent file 1").unwrap();
        fs::write(src.join("._._foo"), b"independent file 2").unwrap();

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest],
            state,
        );
        // Turn off reading apple double alongside so both are treated as independent files
        args.no_read_apple_double_alongside = true;
        args.force_write_apple_double = Some(AppleDoubleStyle::Alongside);

        // Writing alongside for ._foo produces companion ._._foo, which collides with destination for ._._foo
        match run_csc(args) {
            Err(err) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("collision")
                        || msg.contains("Companion collision"),
                    "Error must report collision: {msg}"
                );
            }
            Ok(_) => {
                panic!("Must bail on companion collision for ._foo and ._._foo")
            }
        }
    }

    #[cfg(unix)]
    fn run_permission_test_unprivileged(test_name: &str) -> bool {
        crate::run_permission_test_unprivileged(&format!(
            "copy_engine::tests::{test_name}"
        ))
        .unwrap()
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_csc_continue_on_error_copies_remaining_and_records_errors_and_warnings()
     {
        if run_permission_test_unprivileged(
            "test_csc_continue_on_error_copies_remaining_and_records_errors_and_warnings",
        ) {
            return;
        }
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let readable_file = src.join("readable.txt");
        let unreadable_file = src.join("unreadable.txt");
        fs::write(&readable_file, b"readable content").expect("write readable");
        fs::write(&unreadable_file, b"unreadable content")
            .expect("write unreadable");

        fs::set_permissions(
            &unreadable_file,
            fs::Permissions::from_mode(0o000),
        )
        .expect("chmod 000");

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        args.continue_on_error = true;

        let res = run_csc(args);
        let _ = fs::set_permissions(
            &unreadable_file,
            fs::Permissions::from_mode(0o644),
        );

        let res = res.expect("run_csc with continue_on_error must succeed");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_ne!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Errors recorded:"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        assert_eq!(
            fs::read(dest.join("readable.txt")).expect("read copied file"),
            b"readable content"
        );
        assert!(
            !dest.join("unreadable.txt").exists(),
            "unreadable file must not be copied"
        );

        let journal_path = crate::journal::find_cscjournal(&state);
        let snapshot = crate::journal::read_journal_snapshot(&journal_path)
            .expect("read journal snapshot");
        assert_eq!(snapshot.errors.len(), 1);
        let err = &snapshot.errors[0];
        assert_eq!(err.stage, crate::journal::JournalErrorStage::MetadataRead);
        assert!(err.path.to_string_lossy().contains("unreadable.txt"));

        assert!(
            !snapshot.warnings.is_empty(),
            "Warnings must be recorded in journal"
        );

        let desc_path = journal_path.with_extension("cscdesc");
        let desc_content = fs::read_to_string(&desc_path).expect("read desc");
        assert!(
            desc_content.contains("ErrorsCount: 1"),
            "desc must report ErrorsCount: 1: {desc_content}"
        );
        assert!(
            desc_content.contains("unreadable.txt"),
            "desc must contain error path"
        );
        assert!(
            desc_content.contains("WarningsCount:"),
            "desc must report WarningsCount"
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_csc_aborts_and_records_error_without_continue_on_error() {
        if run_permission_test_unprivileged(
            "test_csc_aborts_and_records_error_without_continue_on_error",
        ) {
            return;
        }
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let unreadable_file = src.join("bad.txt");
        fs::write(&unreadable_file, b"cannot read").expect("write bad");
        fs::set_permissions(
            &unreadable_file,
            fs::Permissions::from_mode(0o000),
        )
        .expect("chmod 000");

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        args.continue_on_error = false;

        let res = run_csc(args);
        let _ = fs::set_permissions(
            &unreadable_file,
            fs::Permissions::from_mode(0o644),
        );

        assert!(
            res.is_err(),
            "Must abort on unreadable file when continue_on_error is false"
        );

        let journal_path = crate::journal::find_cscjournal(&state);
        let snapshot = crate::journal::read_journal_snapshot(&journal_path)
            .expect("read journal snapshot");
        assert_eq!(snapshot.errors.len(), 1);
        assert_eq!(
            snapshot.errors[0].stage,
            crate::journal::JournalErrorStage::MetadataRead
        );

        let desc_path = journal_path.with_extension("cscdesc");
        let desc_content = fs::read_to_string(&desc_path).expect("read desc");
        assert!(
            desc_content.contains("Status: Failed:"),
            "desc must record Failed status: {desc_content}"
        );
        assert!(
            desc_content.contains("ErrorsCount: 1"),
            "desc must record ErrorsCount: 1"
        );
    }

    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_checksum_read_failure_is_journaled_before_commit() {
        for continue_on_error in [false, true] {
            let temp = tempdir().unwrap();
            let source = PathBuf::from("/proc/self/mem");
            let destination = temp.path().join("destination");
            let state = temp.path().join("state");
            fs::create_dir(&state).unwrap();
            let mut args = default_test_args(
                vec![source.clone(), destination.clone()],
                state.clone(),
            );
            args.continue_on_error = continue_on_error;
            args.allow_unknown_fs = true;
            let result = run_csc(args);
            assert_eq!(
                result.is_ok(),
                continue_on_error,
                "Unexpected copy error: {:?}",
                result.as_ref().err()
            );
            let snapshot = crate::journal::read_journal_snapshot(
                &crate::journal::find_cscjournal(&state),
            )
            .unwrap();
            assert_eq!(snapshot.errors.len(), 1);
            assert_eq!(
                snapshot.errors[0].stage,
                JournalErrorStage::PayloadRead
            );
            assert_eq!(snapshot.errors[0].path, source);
            assert!(
                snapshot.errors[0]
                    .error_message
                    .contains("Failed to checksum source payload")
            );
            assert!(
                snapshot
                    .committed_entities
                    .values()
                    .all(|entity| !entity.is_regular())
            );
            assert!(!destination.exists());
        }
    }

    #[crate::ctb_test]
    fn test_csc_progress_reporting_during_copy_pipeline() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_prog");
        let dest = temp.path().join("dest_prog");
        let state = temp.path().join("state_prog");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        // Write a 256KB sample file
        fs::write(src.join("sample.bin"), vec![0x42; 256 * 1024])
            .expect("write file");

        let mut args = default_test_args(
            vec![src.join("sample.bin"), dest.join("sample.bin")],
            state,
        );
        args.progress = true;

        let res = run_csc(args).expect("run csc");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                exit_code,
                stdout,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Files copied:             1"));
                assert!(dest.join("sample.bin").exists());
            }
            _ => panic!("Expected immediate result"),
        }
    }

    #[crate::ctb_test]
    fn test_resume_without_overwrite_using_durable_destination_receipts()
    -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src_durable");
        let dest = temp.path().join("dest_durable");
        let state = temp.path().join("state_durable");
        let deep_rel = Path::new("a").join("b").join("c");
        fs::create_dir_all(src.join(&deep_rel))?;
        fs::create_dir_all(&state)?;

        // Preexisting regular files in the deep source subtree before the interrupted run starts:
        let committed_rel = deep_rel.join("committed.txt");
        let uncommitted1_rel = deep_rel.join("uncommitted1.txt");
        let uncommitted2_rel = deep_rel.join("uncommitted2.txt");
        fs::write(src.join(&committed_rel), b"already committed before crash")?;
        fs::write(
            src.join(&uncommitted1_rel),
            b"preexisting uncommitted file 1",
        )?;
        fs::write(
            src.join(&uncommitted2_rel),
            b"preexisting uncommitted file 2",
        )?;

        // Simulate an interrupted Run 1 crash window:
        // Directories "", "a", "a/b", "a/b/c" were created on dest with AppliedDirectoryReceipts,
        // and "a/b/c/committed.txt" was materialized and committed to the journal, while
        // "a/b/c/uncommitted1.txt" and "a/b/c/uncommitted2.txt" were not yet committed or
        // materialized when the crash occurred (journal is NOT marked completed).
        let journal_path = state.join("interrupted_deep.cscjournal");
        let desc_path = state.join("interrupted_deep.cscdesc");
        let src_with_slash = PathBuf::from(format!("{}/", src.display()));
        {
            let mut journal = StateJournal::create_at_path(
                &journal_path,
                &desc_path,
                std::slice::from_ref(&src_with_slash),
                &dest,
            )?;
            let dest_dir = SandboxableDir::create_or_open(&dest)?;
            let root_id =
                dest_dir.query_owned_directory_identity(Path::new(""))?;
            journal.record_applied_directory(PathBuf::new(), root_id);

            let apple_opts = ctb_io::file::AppleReadOptions::default();
            for rel_dir in [
                PathBuf::new(),
                PathBuf::from("a"),
                Path::new("a").join("b"),
                deep_rel.clone(),
            ] {
                let dir_src = if rel_dir.as_os_str().is_empty() {
                    src.clone()
                } else {
                    src.join(&rel_dir)
                };
                let mut dir_entity = CapturedSource::capture(
                    &dir_src,
                    Some(&src),
                    &apple_opts,
                    false,
                )?
                .entity;
                dir_entity.identity.relative_path = Some(rel_dir.clone());
                let rel_target = if rel_dir.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    rel_dir.as_path()
                };
                dest_dir.ensure_dir_all(
                    rel_target,
                    PathTraversalPolicy::StrictSandboxed,
                )?;
                let id = dest_dir.query_owned_directory_identity(rel_target)?;
                journal.record_applied_directory(rel_dir, id);
                journal.record_entity(&dir_entity);
            }

            let CapturedSource {
                entity: mut committed_entity,
                snapshot: committed_snap,
            } = CapturedSource::capture(
                &src.join(&committed_rel),
                Some(&src),
                &apple_opts,
                false,
            )?;
            committed_entity.identity.relative_path =
                Some(committed_rel.clone());
            let mut payload =
                open_payload(&src.join(&committed_rel), &committed_snap)?;
            hash_primary(
                &mut committed_entity,
                &mut payload,
                &src.join(&committed_rel),
            )?;
            let mat_opts = MaterializeOptions {
                existing_entry_policy:
                    ctb_io::file::ExistingEntryPolicy::Refuse,
                force_overwrite: false,
                ..MaterializeOptions::default()
            };
            let mut write_payload =
                open_payload(&src.join(&committed_rel), &committed_snap)?;
            materialize_entity(
                &committed_entity,
                Some(&mut write_payload),
                &dest_dir,
                &mat_opts,
            )?;
            record_journal_entry(
                &mut journal,
                &dest.join(&committed_rel),
                &committed_entity,
            )?;
            journal.commit_batch()?;
        }

        let snap_before = crate::journal::read_journal_snapshot(&journal_path)?;
        assert!(
            !snap_before.is_completed,
            "Crash-window fixture must be an incomplete journal"
        );
        assert!(
            snap_before
                .is_committed(committed_rel.as_os_str().as_encoded_bytes())
        );
        assert!(
            !snap_before
                .is_committed(uncommitted1_rel.as_os_str().as_encoded_bytes())
        );
        assert!(
            !snap_before
                .is_committed(uncommitted2_rel.as_os_str().as_encoded_bytes())
        );
        let committed_id_before = ctb_io::file::identity::query_file_identity(
            &dest.join(&committed_rel),
        )?;

        let clean_journal_bytes = fs::read(&journal_path)?;
        let clean_desc_bytes = fs::read(&desc_path)?;

        // Sub-test 1: If a preexisting uncommitted regular file exists on the destination inside
        // the deep subtree (even with a valid AppliedDirectoryReceipt on dest/a/b/c), resume under
        // ExistingEntryPolicy::Refuse (overwrite = false) MUST refuse to overwrite or adopt it.
        fs::write(
            dest.join(&uncommitted1_rel),
            b"preexisting on-destination uncommitted payload",
        )?;
        let mut refuse_args = default_test_args(
            vec![src_with_slash.clone(), dest.clone()],
            state.clone(),
        );
        refuse_args.resume = Some(journal_path.clone());
        refuse_args.overwrite = false;
        assert!(
            run_csc(refuse_args).is_err(),
            "Resume without --overwrite must refuse preexisting uncommitted regular file in deep destination subtree"
        );
        assert_eq!(
            fs::read(dest.join(&uncommitted1_rel))?,
            b"preexisting on-destination uncommitted payload"
        );
        let snap_after_refuse =
            crate::journal::read_journal_snapshot(&journal_path)?;
        assert!(
            snap_after_refuse
                .committed_entities
                .get(uncommitted1_rel.as_os_str().as_encoded_bytes())
                .is_none_or(|e| !e.metadata.errors.is_empty()),
            "Refused preexisting uncommitted destination file must not have an error-free committed record"
        );

        // Restore the crash-window journal/descriptor and remove the conflicting destination file
        // so the uncommitted source files can be materialized on resume without overwrite.
        fs::remove_file(dest.join(&uncommitted1_rel))?;
        fs::write(&journal_path, &clean_journal_bytes)?;
        fs::write(&desc_path, &clean_desc_bytes)?;

        // Sub-test 2: Resume WITHOUT --overwrite (ExistingEntryPolicy::Refuse) across the incomplete
        // deep subtree: must verify and keep committed.txt (same inode), materialize uncommitted1.txt
        // and uncommitted2.txt, apply directory metadata bottom-up, and mark the journal completed.
        let mut resume_args = default_test_args(
            vec![src_with_slash.clone(), dest.clone()],
            state.clone(),
        );
        resume_args.resume = Some(journal_path.clone());
        resume_args.overwrite = false;

        let res = run_csc(resume_args)?;
        match res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected immediate result"),
        }

        assert_eq!(
            fs::read(dest.join(&committed_rel))?,
            b"already committed before crash"
        );
        assert_eq!(
            ctb_io::file::identity::query_file_identity(
                &dest.join(&committed_rel)
            )?,
            committed_id_before,
            "Already-committed regular file must be verified in-place without replacing its inode"
        );
        assert_eq!(
            fs::read(dest.join(&uncommitted1_rel))?,
            b"preexisting uncommitted file 1"
        );
        assert_eq!(
            fs::read(dest.join(&uncommitted2_rel))?,
            b"preexisting uncommitted file 2"
        );
        let snap_completed =
            crate::journal::read_journal_snapshot(&journal_path)?;
        assert!(snap_completed.is_completed);

        // Sub-test 3: Tampering test on a deep directory (dest/a/b/c replaced with a different inode)
        let tampered_dest = temp.path().join("dest_tampered");
        let tampered_state = temp.path().join("state_tampered");
        fs::create_dir_all(&tampered_state)?;
        let tamper_args = default_test_args(
            vec![src_with_slash.clone(), tampered_dest.clone()],
            tampered_state.clone(),
        );
        run_csc(tamper_args)?;
        let tampered_journal = find_cscjournal(&tampered_state);

        let sub_dir = tampered_dest.join(&deep_rel);
        fs::remove_dir_all(&sub_dir)?;
        fs::create_dir(&sub_dir)?;
        let new_id = ctb_io::file::identity::query_file_identity(&sub_dir)?;

        let mut tamper_resume = default_test_args(
            vec![src_with_slash, tampered_dest],
            tampered_state,
        );
        tamper_resume.resume = Some(tampered_journal);
        tamper_resume.overwrite = false;

        let snap = crate::journal::read_journal_snapshot(
            &tamper_resume.resume.clone().unwrap(),
        )?;
        if let Some(expected_id) = snap.applied_directories.get(&deep_rel) {
            if *expected_id != new_id {
                let err = run_csc(tamper_resume);
                assert!(
                    err.is_err(),
                    "Resume must refuse when deep directory identity receipt does not match"
                );
            }
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_tracks_materialized_path_for_renamed_entities() -> Result<()>
    {
        let temp = tempdir()?;
        let dest = temp.path().join("dest_renamed");
        let state = temp.path().join("state_renamed");
        fs::create_dir_all(&dest)?;
        fs::create_dir_all(&state)?;

        let journal_path = state.join("rename.cscjournal");
        let desc_path = state.join("rename.cscdesc");
        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            &[],
            &dest,
        )?;

        let orig_rel =
            Path::new("dir").join(format!("{}.txt", "x".repeat(260)));
        let (adapted_rel, warnings) =
            ctb_io::file::adapt_relative_path_for_materialization(
                &orig_rel, true,
            );
        assert_ne!(orig_rel, adapted_rel);
        assert!(!warnings.is_empty());

        let mut entity = FileEntity::from_vec(b"renamed content".to_vec());
        entity.identity.relative_path = Some(orig_rel.clone());
        record_materialization_warnings(&mut journal, &mut entity, warnings)?;

        // Simulate pre-materialization record at original path followed by post-materialization record at adapted path.
        record_journal_entry(&mut journal, &dest.join(&orig_rel), &entity)?;
        journal.commit_batch()?;
        record_journal_entry(&mut journal, &dest.join(&adapted_rel), &entity)?;
        journal.mark_completed()?;

        let snapshot = crate::journal::read_journal_snapshot(&journal_path)?;
        // Must answer "where was file foo materialized to" even if materialization logic changes later.
        assert_eq!(
            snapshot.materialized_path_for(&orig_rel),
            Some(adapted_rel.clone())
        );
        assert_eq!(
            snapshot.materialized_path_for(&adapted_rel),
            Some(adapted_rel.clone())
        );
        assert!(snapshot.is_committed(orig_rel.as_os_str().as_encoded_bytes()));
        assert!(
            snapshot.is_committed(adapted_rel.as_os_str().as_encoded_bytes())
        );
        assert_eq!(
            snapshot.committed_entities.len(),
            1,
            "Pre-materialization unadapted entry must be superseded by post-materialization entry"
        );
        assert!(
            snapshot
                .warnings
                .iter()
                .any(|w| w.code == "FileMaterializationWarning"
                    && w.message.contains("Adapted destination path")),
            "Expected FileMaterializationWarning in journal warnings, got: {:?}",
            snapshot.warnings
        );

        Ok(())
    }
}
