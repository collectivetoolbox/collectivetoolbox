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

mod item_worker;
mod post_passes;
mod resume_and_journal;

pub(crate) use resume_and_journal::compute_journal_relative_path;
use item_worker::*;
use post_passes::*;
use resume_and_journal::*;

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
    run_deferred_symlinks_dirs_and_verify(
        args,
        journal,
        progress,
        copy_task,
        &options,
        &captured_tree,
        deferred_symlinks,
        deferred_dirs,
        files_to_verify,
        &mut stats,
    )?;
    Ok(stats)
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
}
