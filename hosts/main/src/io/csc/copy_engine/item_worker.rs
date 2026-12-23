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

//! Per-entity copy worker handling checksums, hardlinks, AppleSingle/AppleDouble/ADS companions, and materialization.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[expect(
    clippy::too_many_arguments,
    reason = "Internal worker separating pipeline state from configuration"
)]
pub(super) fn copy_single_item(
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
}
