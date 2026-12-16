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

//! Resumed destination receipt verification, relative journal path resolution, and companion collision tests.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn is_verified_resumed_destination_entry(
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

pub(super) fn validate_copy_source(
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

pub(super) fn record_materialization_warnings(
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

pub(super) fn record_materialization_failure(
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

pub(super) fn record_journal_entry(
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
            "copy_engine::resume_and_journal::tests::{test_name}"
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
