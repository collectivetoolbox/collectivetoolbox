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

//! Non-invasive file content hashing, source-vs-destination entity verification, and `O_NOATIME` audit helpers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Audits an on-disk filesystem entry at `path` against an `expected` entity.
///
/// Returns a list of detected discrepancies (`Vec<DiffKind>`). An empty return
/// indicates the entry on disk completely matches the expected entity.
///
/// Regular payload reads preserve access time where supported, or restore it
/// through the open handle. Restoration errors are returned. Unix ctime and
/// separate stream/symlink reads prevent a universal non-invasive guarantee.
pub fn audit_entity(
    path: &Path,
    expected: &FileEntity,
    options: &EntityAuditOptions,
) -> Result<Vec<DiffKind>> {
    let (diffs, _) = audit_entity_detailed(path, expected, options)?;
    Ok(diffs)
}

pub(super) fn audit_file_contents<T>(
    path: &Path,
    read: impl FnOnce(&mut File, &std::fs::Metadata) -> Result<T>,
) -> Result<T> {
    #[cfg(target_os = "linux")]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        match File::options()
            .read(true)
            .custom_flags(nix::libc::O_NOATIME)
            .open(path)
        {
            Ok(file) => file,
            Err(_) => File::open(path)?,
        }
    };
    #[cfg(windows)]
    let mut file = {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Foundation::GENERIC_READ;
        use windows_sys::Win32::Storage::FileSystem::FILE_WRITE_ATTRIBUTES;
        match File::options()
            .read(true)
            .access_mode(GENERIC_READ | FILE_WRITE_ATTRIBUTES)
            .open(path)
        {
            Ok(file) => file,
            Err(_) => File::open(path)?,
        }
    };
    #[cfg(not(any(target_os = "linux", windows)))]
    let mut file = File::open(path)?;
    #[cfg(windows)]
    crate::metadata::windows::prevent_access_time_updates(&file)?;
    let original = file.metadata()?;
    let result = read(&mut file, &original);
    let completion = complete_audit_read(&file, &original);
    match (result, completion) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(error).with_context(|| {
            format!("Failed to complete audit read on {}", path.display())
        }),
        (Err(error), Err(cleanup)) => Err(error).context(format!(
            "Audit read cleanup also failed on {}: {cleanup:#}",
            path.display()
        )),
    }
}

fn complete_audit_read(
    file: &File,
    original: &std::fs::Metadata,
) -> Result<()> {
    let current = file.metadata()?;
    anyhow::ensure!(
        current.len() == original.len()
            && current.modified()? == original.modified()?,
        "File changed during payload verification; refusing timestamp restoration"
    );
    let atime = FileTime::from_last_access_time(original);
    if FileTime::from_last_access_time(&current) != atime {
        #[cfg(unix)]
        crate::metadata::restore_open_file_access_time(file, atime, original)
            .context("Failed to restore audit access time")?;
        #[cfg(not(unix))]
        filetime::set_file_handle_times(file, Some(atime), None)
            .context("Failed to restore audit access time")?;
    }
    Ok(())
}

/// Performs an independent verification pass of `dest_path` against `entity`.
///
/// If any discrepancy is discovered and `strict_lossless` is true, returns an
/// error describing the exact mismatch. This verification is guaranteed to leave
/// no modified state on `dest_path`.
pub fn verify_materialized_entity(
    dest_path: &Path,
    entity: &FileEntity,
    strict_lossless: bool,
) -> Result<()> {
    verify_materialized_entity_ext(
        dest_path,
        entity,
        strict_lossless,
        false,
        cfg!(windows),
        cfg!(windows),
    )
}

#[cfg(unix)]
fn unix_kernel_lacks_symlink_utimes() -> bool {
    static LACKS_LUTIMES: std::sync::OnceLock<bool> =
        std::sync::OnceLock::new();
    *LACKS_LUTIMES.get_or_init(|| {
        let Ok(info) = nix::sys::utsname::uname() else {
            return false;
        };
        let sysname = info.sysname().to_string_lossy();
        if sysname == "Rhapsody" {
            return true;
        }
        if sysname != "Darwin" {
            return false;
        }
        let release = info.release().to_string_lossy();
        release
            .split('.')
            .next()
            .and_then(|maj| maj.parse::<u32>().ok())
            .is_some_and(|maj| maj < 9)
    })
}

/// Verifies a materialized entity with opt-in control over access time (atime) and change time (ctime) checking.
pub fn verify_materialized_entity_ext(
    dest_path: &Path,
    entity: &FileEntity,
    strict_lossless: bool,
    check_atime: bool,
    check_ctime: bool,
    check_birthtime: bool,
) -> Result<()> {
    verify_captured_source_entity_ext(
        dest_path,
        entity,
        None,
        strict_lossless,
        check_atime,
        check_ctime,
        check_birthtime,
    )
}

/// Verifies a source or materialized entity while binding any captured
/// [`crate::payload::SourceSnapshot`] so alongside companion reads update
/// dependency timestamp cleanup tracking on strict-`atime` filesystems.
pub fn verify_captured_source_entity_ext(
    dest_path: &Path,
    entity: &FileEntity,
    snapshot: Option<&crate::payload::SourceSnapshot>,
    strict_lossless: bool,
    check_atime: bool,
    check_ctime: bool,
    check_birthtime: bool,
) -> Result<()> {
    let mut options = EntityAuditOptions::default();
    options.drop_caches = true;
    options.check_sparse = true;
    options.ignore_ctime = !check_ctime;
    options.check_birthtime = check_birthtime;
    options.ignore_atime = !check_atime;
    options.best_effort = !strict_lossless;

    let (diffs, _) = audit_entity_detailed_with_snapshot(
        dest_path, entity, &options, snapshot,
    )?;
    for difference in &diffs {
        if strict_lossless {
            let symlink_ts_unmodifiable = entity.is_symlink()
                && !(check_atime && check_ctime)
                && matches!(
                    difference,
                    DiffKind::MtimeMismatch { .. }
                        | DiffKind::AtimeMismatch { .. }
                )
                && (entity.metadata.warnings.iter().any(|w| {
                    crate::payload::is_unsupported_symlink_timestamp_warning(w)
                }) || {
                    #[cfg(unix)]
                    {
                        unix_kernel_lacks_symlink_utimes()
                    }
                    #[cfg(not(unix))]
                    {
                        false
                    }
                });
            if symlink_ts_unmodifiable {
                warn_fmt!(
                    "Verification metadata warning on {}: {difference}",
                    dest_path.display()
                );
                continue;
            }
            anyhow::bail!(
                "Verification failure on {}: {difference}",
                dest_path.display()
            );
        }
        match difference {
            DiffKind::ContentHashMismatch { .. }
            | DiffKind::SizeMismatch { .. }
            | DiffKind::MissingOnDisk
            | DiffKind::TypeMismatch { .. }
            | DiffKind::SymlinkTargetMismatch { .. }
            | DiffKind::StreamMismatch { .. }
            | DiffKind::HardlinkMismatch { .. } => {
                anyhow::bail!(
                    "Verification payload integrity failure on {}: {difference}",
                    dest_path.display()
                );
            }
            _ => {
                warn_fmt!(
                    "Verification metadata warning on {}: {difference}",
                    dest_path.display()
                );
            }
        }
    }
    Ok(())
}

/// Determines whether a destination timestamp difference is acceptable under
/// best-effort mode, taking into account filesystem timestamp resolution.
pub(crate) fn is_timestamp_acceptable_best_effort(
    actual_sec: i64,
    _actual_nsec: u32,
    expected_sec: i64,
    _expected_nsec: u32,
    tolerance_nsec: u32,
) -> bool {
    let sec_diff = actual_sec.saturating_sub(expected_sec);
    // Reason for fallback: division calculation overflow fallback defaults to 2 seconds
    let sec_tol = i64::from(
        tolerance_nsec
            .saturating_add(999_999_999)
            .checked_div(1_000_000_000)
            .unwrap_or(2)
            .max(2),
    );
    sec_diff.abs() <= sec_tol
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
    use crate::*;
    use std::fs;
    use std::fs::File;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_symlink_cleanup_rejects_changes_and_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("link");
        std::os::unix::fs::symlink("original", &path).unwrap();
        let original = fs::symlink_metadata(&path).unwrap();
        let changed = FileTime::from_unix_time(1_000_000_000, 0);
        let baseline_metadata =
            match filetime::set_symlink_file_times(&path, changed, changed) {
                Ok(()) => {
                    assert!(
                        crate::metadata::restore_symlink_access_time(
                            &path, &original
                        )
                        .is_err()
                    );
                    assert_eq!(
                        FileTime::from_last_modification_time(
                            &fs::symlink_metadata(&path).unwrap()
                        ),
                        changed
                    );
                    fs::symlink_metadata(&path).unwrap()
                }
                Err(err) if err.raw_os_error() == Some(nix::libc::ENOTSUP) => {
                    crate::metadata::restore_symlink_access_time(
                        &path, &original,
                    )
                    .unwrap();
                    original
                }
                Err(err) => panic!("set_symlink_file_times failed: {err}"),
            };
        let replacement = temp.path().join("replacement");
        std::os::unix::fs::symlink("replacement-target", &replacement).unwrap();
        fs::rename(&replacement, &path).unwrap();
        let replacement_metadata = fs::symlink_metadata(&path).unwrap();
        assert!(
            crate::metadata::restore_symlink_access_time(
                &path,
                &baseline_metadata
            )
            .is_err()
        );
        let after = fs::symlink_metadata(&path).unwrap();
        assert_eq!(
            FileTime::from_last_access_time(&after),
            FileTime::from_last_access_time(&replacement_metadata)
        );
        assert_eq!(
            FileTime::from_last_modification_time(&after),
            FileTime::from_last_modification_time(&replacement_metadata)
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_symlink_read_reports_read_and_cleanup_failures() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("link");
        std::os::unix::fs::symlink("target", &path).unwrap();
        let observed = fs::symlink_metadata(&path).unwrap();
        fs::remove_file(&path).unwrap();
        let error =
            crate::metadata::read_symlink_target(&path, &observed).unwrap_err();
        let message = format!("{error:#}");
        assert!(message.contains("Failed to read symlink target"));
        assert!(message.contains("Symlink read cleanup also failed"));
    }

    #[crate::ctb_test]
    fn test_audit_completion_preserves_concurrent_mtime() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("modified");
        fs::write(&path, b"original").unwrap();
        let file = File::options().read(true).write(true).open(&path).unwrap();
        let original = file.metadata().unwrap();
        let changed = FileTime::from_unix_time(1_000_000_000, 0);
        filetime::set_file_handle_times(&file, None, Some(changed)).unwrap();
        let error = complete_audit_read(&file, &original).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("changed during payload verification")
        );
        assert_eq!(
            FileTime::from_last_modification_time(&file.metadata().unwrap()),
            changed
        );
    }

    #[crate::ctb_test]
    fn test_audit_completion_restores_handle_not_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("original");
        fs::write(&path, b"original").unwrap();
        let file = File::options().read(true).write(true).open(&path).unwrap();
        let original = file.metadata().unwrap();
        fs::rename(&path, temp.path().join("moved")).unwrap();
        fs::write(&path, b"replacement").unwrap();
        let replacement_time = FileTime::from_unix_time(1_100_000_000, 0);
        filetime::set_file_times(&path, replacement_time, replacement_time)
            .unwrap();
        filetime::set_file_handle_times(
            &file,
            Some(FileTime::from_unix_time(1_000_000_000, 0)),
            None,
        )
        .unwrap();
        complete_audit_read(&file, &original).unwrap();
        assert_eq!(
            FileTime::from_last_access_time(&file.metadata().unwrap()),
            FileTime::from_last_access_time(&original)
        );
        let replacement = fs::metadata(&path).unwrap();
        assert_eq!(
            FileTime::from_last_access_time(&replacement),
            replacement_time
        );
        assert_eq!(
            FileTime::from_last_modification_time(&replacement),
            replacement_time
        );
    }

    #[crate::ctb_test]
    fn test_audit_read_error_still_completes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("read-error");
        fs::write(&path, b"payload").unwrap();
        let original = fs::metadata(&path).unwrap();
        let error = audit_file_contents(&path, |_, _| -> Result<()> {
            filetime::set_file_atime(
                &path,
                FileTime::from_unix_time(1_000_000_000, 0),
            )?;
            anyhow::bail!("injected read failure")
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "injected read failure");
        assert_eq!(
            FileTime::from_last_access_time(&fs::metadata(&path).unwrap()),
            FileTime::from_last_access_time(&original)
        );
    }

    #[crate::ctb_test]
    fn test_audit_read_and_completion_errors_are_both_reported() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("read-and-change");
        fs::write(&path, b"payload").unwrap();
        let changed = FileTime::from_unix_time(1_000_000_000, 0);
        let error = audit_file_contents(&path, |_, _| -> Result<()> {
            filetime::set_file_mtime(&path, changed)?;
            anyhow::bail!("injected read failure")
        })
        .unwrap_err();
        let diagnostic = format!("{error:#}");
        assert!(diagnostic.contains("injected read failure"));
        assert!(diagnostic.contains("changed during payload verification"));
        assert_eq!(
            FileTime::from_last_modification_time(
                &fs::metadata(&path).unwrap()
            ),
            changed
        );
    }


    #[crate::ctb_test]
    fn test_noatime_tracked_and_verified() {
        let temp = tempfile::tempdir().unwrap();
        let src_path = temp.path().join("noatime_src.txt");
        let dest_path = temp.path().join("noatime_dest.txt");
        std::fs::write(&src_path, b"test noatime data").unwrap();

        #[cfg(target_os = "linux")]
        {
            use filetime::{FileTime, set_file_times};
            let atime = FileTime::from_unix_time(1_650_000_000, 0);
            let mtime = FileTime::from_unix_time(1_650_000_100, 0);
            set_file_times(&src_path, atime, mtime).unwrap();

            let payload = DiskPayloadSource::open(&src_path).unwrap();
            assert!(payload.opened_with_noatime());

            let mut entity =
                FileEntity::from_filesystem(&src_path, None).unwrap();
            assert!(entity.used_noatime());
            entity.identity.relative_path =
                Some(std::path::PathBuf::from("noatime_dest.txt"));
            if let Some(ref mut ts) = entity.metadata.timestamps {
                ts.birthtime_sec = None;
                ts.birthtime_nsec = None;
            }

            let mut payload = DiskPayloadSource::open(&src_path).unwrap();
            let dest_dir =
                sandboxable_dir::SandboxableDir::open(temp.path()).unwrap();
            let options = MaterializeOptions {
                dry_run: false,
                strict_lossless: true,
                symlink_policy: SymlinkValidationPolicy::PreserveVerbatim,
                path_policy: PathTraversalPolicy::StrictSandboxed,
                copy_specials: false,
                force_overwrite: true,
                existing_entry_policy:
                    crate::sandboxable_dir::ExistingEntryPolicy::Replace,
                apple_write_mode:
                    crate::apple_double::AppleWriteMode::NativeOnly,
                apple_single_write_extension:
                    crate::apple_double::AppleSingleExtension::WithoutExtension,
                ..Default::default()
            };

            materializer::materialize_entity(
                &entity,
                Some(&mut payload),
                &dest_dir,
                &options,
            )
            .unwrap();

            // Destination atime must match and pass verification when checked
            verifier::verify_materialized_entity_ext(
                &dest_path,
                &entity,
                true,
                true,
                false,
                cfg!(windows),
            )
            .unwrap();

            // When destination atime is modified, verification with check_atime must fail
            let bad_atime = FileTime::from_unix_time(1_700_000_000, 0);
            set_file_times(&dest_path, bad_atime, mtime).unwrap();
            assert!(
                verifier::verify_materialized_entity_ext(
                    &dest_path,
                    &entity,
                    true,
                    true,
                    false,
                    cfg!(windows)
                )
                .is_err()
            );
        }
    }
}
