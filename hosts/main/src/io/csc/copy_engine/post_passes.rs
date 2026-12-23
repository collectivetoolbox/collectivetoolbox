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

//! Deferred symlink creation (Pass 2), reverse directory metadata application (Pass 3), and post-flush verification (Pass 4).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Coordinates Passes 2..4 over accumulated deferred items and verification queue"
)]
pub(super) fn run_deferred_symlinks_dirs_and_verify(
    args: &CscArgs,
    journal: &mut StateJournal,
    progress: &Progress,
    copy_task: TaskId,
    options: &MaterializeOptions,
    captured_tree: &crate::journal::capture::CapturedTree,
    deferred_symlinks: Vec<DeferredSymlink>,
    mut deferred_dirs: Vec<DeferredDirFixup>,
    mut files_to_verify: Vec<(PathBuf, PathBuf, FileEntity)>,
    stats: &mut CopyStats,
) -> Result<()> {
    let strict_lossless = options.strict_lossless;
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
                stats,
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
            options,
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
            match materialize_entity(&entity, None, dest_dir, options) {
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
                        stats,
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
                        stats,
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
                        stats,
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
                    stats,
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
                        stats,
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
                            options,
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
                            stats,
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
                            stats,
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
                        stats,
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
                    stats,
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
                        stats,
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
                    stats,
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
    finalize_copy_pipeline(captured_tree, args, journal, stats)?;
    Ok(())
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
}
