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

//! Atomic file materialization, metadata sequencing, and fidelity verification.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::apple_double::{
    AppleFormat, AppleWriteMode, StreamAdaptationRecord,
    apple_double_companion_path,
    create_apple_archive_from_entity_with_stream_source,
    plan_windows_ads_companions,
    serialize_apple_double_for_entity_with_stream_source,
    write_apple_double_companion_bytes,
    write_apple_double_companion_with_stream_source, write_apple_single_double,
    write_windows_ads_companions_with_warnings,
};
use crate::entity::{FileEntity, FileEntityKind};
use crate::identity::resolve_relative_path_for_os;
use crate::metadata::{FileMetadata, OsFamily};
use crate::path_policy::{
    PathTraversalPolicy, SymlinkValidationPolicy, resolve_and_validate_path,
};
use crate::payload::{Extent, PayloadSource};
use crate::sandboxable_dir::{
    DirHandleRef, ExistingEntryPolicy, SandboxableDir,
};
use crate::streams::{read_and_hash_streams, remove_stream, write_streams};
use crate::sys_flags::{
    apply_file_flags, apply_file_flags_with_source, query_file_flags,
};
use crate::verifier::{EntityAuditOptions, audit_entity_detailed};
use ctb_formats_checksum::Sha256Stream;
use filetime::{FileTime, set_file_times, set_symlink_file_times};
#[cfg(unix)]
use nix::fcntl::{AT_FDCWD, AtFlags as NixAtFlags};
#[cfg(unix)]
use nix::unistd::{Gid, Uid, fchownat};
#[cfg(unix)]
use rustix::fd::AsFd;
#[cfg(unix)]
use rustix::fs::AtFlags;
use std::fs::Permissions;
use std::io::{Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

mod inplace_and_dir;
mod regular_apple_single;
mod regular_file;

pub use inplace_and_dir::{
    materialize_directory_streams_and_companions, materialize_entity_at_path,
    verify_directory_filenames_exact, write_file_durable,
};
use inplace_and_dir::*;
use regular_apple_single::*;
use regular_file::*;

/// Execution options for file materialization.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Configuration flags for materialization fidelity"
)]
pub struct MaterializeOptions {
    /// If true, calculate operations without modifying the filesystem.
    pub dry_run: bool,
    /// If true, enforce strict zero-data-loss for metadata and streams.
    pub strict_lossless: bool,
    /// Require access-time equality after materialization and verification.
    pub check_atime: bool,
    /// Require change-time equality even on platforms that cannot set it.
    pub check_ctime: bool,
    /// Require birth-time equality even on platforms that cannot set it.
    pub check_birthtime: bool,
    /// Policy for validating symlink targets.
    pub symlink_policy: SymlinkValidationPolicy,
    /// Policy for validating relative entry paths.
    pub path_policy: PathTraversalPolicy,
    /// Permit creating special nodes (FIFOs, character and block devices).
    pub copy_specials: bool,
    /// If true, always overwrite the destination by recreating the payload and metadata atomically,
    /// skipping any in-place reuse even if payload checksums match.
    pub force_overwrite: bool,
    /// Authorization to replace existing entries or modify their metadata.
    pub existing_entry_policy: ExistingEntryPolicy,
    /// Policy for writing AppleDouble, AppleSingle, or native streams.
    pub apple_write_mode: AppleWriteMode,
    /// Extension style when writing AppleSingle archives.
    pub apple_single_write_extension: crate::apple_double::AppleSingleExtension,
}

impl Default for MaterializeOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            strict_lossless: true,
            check_atime: false,
            check_ctime: cfg!(windows)
                && !ctb_utilities::environment::is_wine(),
            check_birthtime: cfg!(windows),
            symlink_policy: SymlinkValidationPolicy::PreserveVerbatim,
            path_policy: PathTraversalPolicy::StrictSandboxed,
            copy_specials: false,
            force_overwrite: false,
            existing_entry_policy: ExistingEntryPolicy::Refuse,
            apple_write_mode: AppleWriteMode::NativeOnly,
            apple_single_write_extension:
                crate::apple_double::AppleSingleExtension::WithoutExtension,
        }
    }
}

/// A receipt summarizing the outcome of materializing a file entity.
#[derive(Debug, Clone)]
pub struct MaterializeReceipt {
    /// Final materialized path on the target filesystem.
    pub destination_path: PathBuf,
    /// Number of bytes written to the data fork.
    pub bytes_written: u64,
    /// Computed cryptographic SHA-256 digest of the data fork.
    pub sha256: Option<[u8; 32]>,
    /// True if an existing identical destination was preserved and metadata updated in-place
    /// without re-writing payload data.
    pub skipped_identical: bool,
    /// Fidelity issues observed while materializing the entity.
    pub warnings: Vec<String>,
    /// Stream name and companion path adaptations applied in best-effort mode.
    pub stream_adaptations: Vec<StreamAdaptationRecord>,
}

impl MaterializeReceipt {
    /// Applies any stream adaptations recorded during materialization to `entity.streams`.
    pub fn apply_stream_adaptations(&self, entity: &mut FileEntity) {
        for adapt in &self.stream_adaptations {
            if let Some(stream) = entity.streams.get_mut(adapt.stream_index) {
                if adapt.source_stream_name != adapt.materialized_stream_name {
                    stream.entity.metadata.set_materialized_stream_name(
                        &adapt.source_stream_name,
                        &adapt.materialized_stream_name,
                    );
                }
                if let (Some(src_rel), Some(mat_rel)) = (
                    adapt.source_relative_path.as_deref(),
                    adapt.materialized_relative_path.as_deref(),
                ) {
                    if src_rel != mat_rel
                        || adapt.source_stream_name
                            != adapt.materialized_stream_name
                    {
                        stream
                            .entity
                            .metadata
                            .set_materialized_relative_path(src_rel, mat_rel);
                    }
                    stream.entity.identity.relative_path =
                        Some(mat_rel.to_path_buf());
                }
            }
        }
    }
}

/// Applies ownership, permissions, and timestamps from `meta` to `dest`.
///
/// Returns observed best-effort fidelity warnings for retention in semantic
/// metadata or the operation journal. Strict failures remain errors.
pub fn apply_entity_metadata(
    dest: &Path,
    target_display_path: Option<&Path>,
    meta: &FileMetadata,
    is_symlink: bool,
    apply_flags: bool,
    strict_lossless: bool,
    check_birthtime: bool,
) -> Result<Vec<String>> {
    apply_entity_metadata_ext(
        dest,
        target_display_path,
        meta,
        is_symlink,
        apply_flags,
        strict_lossless,
        cfg!(windows) && !ctb_utilities::environment::is_wine(),
        check_birthtime,
    )
}

/// Applies ownership, permissions, and timestamps from `meta` to `dest`,
/// with explicit control over change-time retention enforcement.
#[allow(
    clippy::too_many_arguments,
    reason = "Explicit metadata restoration flags avoid coupling callers to MaterializeOptions"
)]
pub fn apply_entity_metadata_ext(
    dest: &Path,
    target_display_path: Option<&Path>,
    meta: &FileMetadata,
    is_symlink: bool,
    apply_flags: bool,
    strict_lossless: bool,
    check_ctime: bool,
    check_birthtime: bool,
) -> Result<Vec<String>> {
    let _ = check_ctime;
    if let Some(timestamps) = &meta.timestamps {
        timestamps.validate()?;
    }
    let mut warnings = Vec::new();
    #[cfg(not(any(unix, windows)))]
    anyhow::ensure!(
        !strict_lossless,
        "Lossless ownership and permission preservation is not implemented on this platform"
    );
    // Reason for fallback: error reporting defaults to actual destination path if no alternate display path provided
    let display_target = target_display_path.unwrap_or(dest);

    let dest_meta = if is_symlink {
        std::fs::symlink_metadata(dest)
    } else {
        std::fs::metadata(dest)
    };

    // 1. Ownership: check if dest already has the desired UID/GID
    #[cfg(unix)]
    {
        if let (Some(uid), Some(gid)) = (meta.uid, meta.gid) {
            let needs_chown = match dest_meta {
                Ok(ref dm) => dm.uid() != uid || dm.gid() != gid,
                Err(_) => true,
            };

            if needs_chown {
                let uid_obj = Some(Uid::from_raw(uid));
                let gid_obj = Some(Gid::from_raw(gid));
                let chown_res = if is_symlink {
                    fchownat(
                        AT_FDCWD,
                        dest,
                        uid_obj,
                        gid_obj,
                        NixAtFlags::AT_SYMLINK_NOFOLLOW,
                    )
                } else {
                    nix::unistd::chown(dest, uid_obj, gid_obj)
                };
                if let Err(err) = chown_res {
                    if strict_lossless {
                        anyhow::bail!(
                            "Failed to preserve ownership (uid: {uid}, gid: {gid}) for {}: {err}",
                            display_target.display()
                        );
                    }
                    let warning = format!(
                        "Failed to preserve ownership (uid: {uid}, gid: {gid}) for {}: {err} (proceeding best-effort)",
                        display_target.display()
                    );
                    warn_fmt!("{warning}");
                    warnings.push(warning);
                }
            }
        }
    }

    // 2. Permissions (symlink permissions are fixed on Linux)
    #[cfg(unix)]
    if !is_symlink {
        if let Some(mode) = meta.mode {
            let perms = Permissions::from_mode(mode);
            if let Err(e) = std::fs::set_permissions(dest, perms) {
                if strict_lossless {
                    return Err(e).with_context(|| {
                        format!(
                            "Failed to set permissions on {}",
                            display_target.display()
                        )
                    });
                }
                let warning = format!(
                    "Failed to set permissions on {}: {e} (proceeding best-effort)",
                    display_target.display()
                );
                warn_fmt!("{warning}");
                warnings.push(warning);
            }
        }
    }
    #[cfg(windows)]
    if !is_symlink {
        if let Some(mode) = meta.mode {
            if (mode & 0o222) == 0 {
                let permission_result = (|| -> Result<()> {
                    let mut perms = std::fs::metadata(dest)?.permissions();
                    perms.set_readonly(true);
                    std::fs::set_permissions(dest, perms)?;
                    Ok(())
                })();
                if let Err(error) = permission_result {
                    let error = error.context(format!(
                        "Failed to set read-only permissions on {}",
                        display_target.display(),
                    ));
                    if strict_lossless {
                        return Err(error);
                    }
                    let warning = format!("{error:#} (proceeding best-effort)");
                    warn_fmt!("{warning}");
                    warnings.push(warning);
                }
            }
        }
    }

    // 3. Timestamps
    if let Some(ref ts) = meta.timestamps {
        // Reason for fallback: If destination metadata cannot be queried, assume not a special file to proceed with standard timestamp update.
        let is_special = dest_meta
            .as_ref()
            .is_ok_and(|m| !m.is_file() && !m.is_dir());
        let time_res = (|| -> Result<()> {
            let atime = crate::metadata::checked_file_time(
                ts.atime_sec,
                ts.atime_nsec,
            )?;
            let mtime = crate::metadata::checked_file_time(
                ts.mtime_sec,
                ts.mtime_nsec,
            )?;
            if is_symlink || is_special {
                set_symlink_file_times(dest, atime, mtime)?;
            } else {
                set_file_times(dest, atime, mtime)?;
            }
            Ok(())
        })();
        if let Err(e) = time_res {
            #[cfg(unix)]
            let symlink_times_unsupported = is_symlink
                && e.downcast_ref::<std::io::Error>().is_some_and(|io_err| {
                    io_err.raw_os_error() == Some(nix::libc::ENOTSUP)
                        || io_err.raw_os_error() == Some(nix::libc::EOPNOTSUPP)
                });
            #[cfg(not(unix))]
            let symlink_times_unsupported = false;
            if symlink_times_unsupported {
                let warning = format!(
                    "Symlink timestamps are not modifiable on this platform for {}: {e}",
                    display_target.display()
                );
                warn_fmt!("{warning}");
                warnings.push(warning);
            } else if strict_lossless {
                return Err(e).with_context(|| {
                    format!(
                        "Failed to set file timestamps on {}",
                        display_target.display()
                    )
                });
            } else {
                let warning = format!(
                    "Failed to set file timestamps on {}: {e} (proceeding best-effort)",
                    display_target.display()
                );
                warn_fmt!("{warning}");
                warnings.push(warning);
            }
        }
    }

    #[cfg(windows)]
    {
        if let Some(ref native) = meta.native {
            crate::metadata::windows::apply_windows_security_metadata(
                dest,
                native,
                strict_lossless,
            )?;
            if is_symlink {
                crate::metadata::windows::apply_windows_reparse_metadata(
                    dest,
                    native,
                    strict_lossless,
                )?;
            }
        }
        apply_windows_birthtime(dest, meta)?;
    }

    crate::metadata::acl::apply_bsd_acl_metadata(
        dest,
        meta.native.as_ref(),
        is_symlink,
        strict_lossless,
    )?;

    // 4. File flags
    let has_flags = meta.flags.is_some() || meta.platform_raw_flags.is_some();
    if apply_flags && has_flags {
        let flags_slice = meta.flags.as_deref().unwrap_or(&[]); // Reason for fallback: absent flags metadata defaults to empty slice
        let source_os = meta
            .environment
            .as_ref()
            .map_or(OsFamily::CURRENT, |env| env.os_family());
        apply_file_flags_with_source(
            dest,
            flags_slice,
            meta.platform_raw_flags.as_ref(),
            source_os,
            strict_lossless,
        )?;
    }

    if apply_flags {
        #[cfg(windows)]
        warnings.extend(apply_windows_change_time(
            dest,
            meta,
            strict_lossless,
            check_ctime,
        )?);
        warnings.extend(crate::metadata::check_metadata_replication(
            dest,
            meta,
            strict_lossless,
            false,
            check_birthtime,
        )?);
    }

    Ok(warnings)
}

#[cfg(windows)]
fn apply_windows_change_time(
    dest: &Path,
    meta: &FileMetadata,
    strict_lossless: bool,
    check_ctime: bool,
) -> Result<Vec<String>> {
    let Some(timestamps) = &meta.timestamps else {
        return Ok(Vec::new());
    };
    let result =
        (|| -> Result<crate::metadata::windows::ChangeTimeRestoreOutcome> {
            let time = crate::metadata::checked_file_time(
                timestamps.ctime_sec,
                timestamps.ctime_nsec,
            )?;
            crate::metadata::windows::set_file_change_time_outcome(dest, time)
        })();
    match result {
        Ok(crate::metadata::windows::ChangeTimeRestoreOutcome::Retained) => {
            Ok(Vec::new())
        }
        Ok(
            crate::metadata::windows::ChangeTimeRestoreOutcome::UnretainedByFilesystem,
        ) => {
            if check_ctime {
                let error = anyhow::anyhow!(
                    "Filesystem did not retain restored Windows change time for {}",
                    dest.display()
                )
                .context(format!(
                    "Failed to restore change time on {}",
                    dest.display()
                ));
                if strict_lossless {
                    return Err(error);
                }
                let warning = format!("{error:#} (proceeding best-effort)");
                warn_fmt!("{warning}");
                return Ok(vec![warning]);
            }
            Ok(Vec::new())
        }
        Err(error) => {
            let error = error.context(format!(
                "Failed to restore change time on {}",
                dest.display()
            ));
            if strict_lossless {
                return Err(error);
            }
            let warning = format!("{error:#} (proceeding best-effort)");
            warn_fmt!("{warning}");
            Ok(vec![warning])
        }
    }
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "Win32 CreateFileW and SetFileTime require FFI to set file creation timestamp"
)]
fn apply_windows_birthtime(dest: &Path, meta: &FileMetadata) -> Result<()> {
    if let Some(ref ts) = meta.timestamps {
        if let Some(sec) = ts.birthtime_sec {
            // Reason for fallback: Sub-second nanoseconds default to 0 when unrecorded in timestamp metadata.
            let nsec = ts.birthtime_nsec.unwrap_or(0);
            let total_secs = u64::try_from(sec.saturating_add(11_644_473_600))
                .context("Invalid epoch conversion")?;
            let intervals = total_secs
                .checked_mul(10_000_000)
                .context("Overflow in birth time calculation")?
                .checked_add(
                    u64::from(nsec)
                        .checked_div(100)
                        .context("Division error")?,
                )
                .context("Overflow adding nanoseconds")?;
            let low = u32::try_from(intervals & 0xFFFF_FFFF)?;
            let high = u32::try_from(intervals >> 32)?;
            let ft = windows_sys::Win32::Foundation::FILETIME {
                dwLowDateTime: low,
                dwHighDateTime: high,
            };
            let wide = crate::metadata::windows::path_to_wide(dest)?;
            // SAFETY: wide is a null-terminated path and handle is properly closed if valid.
            let handle = unsafe {
                windows_sys::Win32::Storage::FileSystem::CreateFileW(
                wide.as_ptr(),
                windows_sys::Win32::Storage::FileSystem::FILE_WRITE_ATTRIBUTES,
                windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ
                    | windows_sys::Win32::Storage::FileSystem::FILE_SHARE_WRITE
                    | windows_sys::Win32::Storage::FileSystem::FILE_SHARE_DELETE,
                core::ptr::null(),
                windows_sys::Win32::Storage::FileSystem::OPEN_EXISTING,
                windows_sys::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS
                    | windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
                core::ptr::null_mut(),
            )
            };
            if handle == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error()).with_context(
                    || {
                        format!(
                            "Failed to open {} to restore birth time",
                            dest.display()
                        )
                    },
                );
            }
            // SAFETY: handle is live, ft remains initialized, and the handle is closed only after SetFileTime returns.
            let result = unsafe {
                let result =
                    windows_sys::Win32::Storage::FileSystem::SetFileTime(
                        handle,
                        &raw const ft,
                        core::ptr::null(),
                        core::ptr::null(),
                    );
                let error = if result == 0 {
                    Some(std::io::Error::last_os_error())
                } else {
                    None
                };
                windows_sys::Win32::Foundation::CloseHandle(handle);
                error
            };
            if let Some(error) = result {
                return Err(error).with_context(|| {
                    format!(
                        "Failed to restore birth time on {}",
                        dest.display()
                    )
                });
            }
        }
    }
    Ok(())
}

/// Verifies that the destination filesystem did not alter, normalize, or
/// truncate the filename bytes.
pub fn verify_filename_exact_bytes(
    parent_dir: &Path,
    expected_filename_bytes: &[u8],
) -> Result<()> {
    if expected_filename_bytes.is_empty() {
        return Ok(());
    }

    verify_directory_filenames_exact(parent_dir, &[expected_filename_bytes])
}

/// Global sequence generator for atomic temporary files.
static ATOMIC_SEQ: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(1);

/// Materializes a complete `FileEntity` onto the filesystem within a [`SandboxableDir`].
pub fn materialize_entity(
    entity: &FileEntity,
    payload: Option<&mut dyn PayloadSource>,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
) -> Result<MaterializeReceipt> {
    materialize_entity_with_stream_source(
        entity,
        payload,
        dest_dir,
        options,
        &crate::streams::FilesystemStreamSource,
    )
}

/// Materializes primary and attached bodies before publishing a regular file.
pub fn materialize_entity_with_stream_source(
    entity: &FileEntity,
    payload: Option<&mut dyn PayloadSource>,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    stream_source: &dyn crate::streams::AttachedStreamSource,
) -> Result<MaterializeReceipt> {
    if let Some(timestamps) = &entity.metadata.timestamps {
        timestamps.validate()?;
    }
    #[cfg(not(any(unix, windows)))]
    anyhow::ensure!(
        !options.strict_lossless,
        "Lossless materialization is not implemented on this platform"
    );
    if entity.is_error() {
        let err_details = if entity.metadata.errors.is_empty() {
            "entity is marked inaccessible".to_string()
        } else {
            entity.metadata.errors.join("; ")
        };
        anyhow::bail!(
            "Refusing to materialize inaccessible entity or entity with recorded errors ({}): {}",
            entity.identity.display_path(),
            err_details
        );
    }
    let orig_relative_path = entity
        .identity
        .relative_path
        .as_deref()
        .context("Entity missing relative path for materialization")?;
    let _validated_orig = resolve_and_validate_path(
        dest_dir.root_path(),
        orig_relative_path,
        options.path_policy,
    )?;

    let max_leaf_bytes = if options.strict_lossless {
        crate::clean_name::MAX_FILENAME_BYTES
    } else if options.apple_write_mode.is_windows_ads()
        && !entity.streams.is_empty()
    {
        let max_stream_len: usize = entity
            .streams
            .iter()
            .map(|s| {
                // Reason for fallback: unnamed stream (e.g. Mac resource fork) reserves 7 bytes for companion suffix
                s.name
                    .as_ref()
                    .map_or(7, |n| n.as_bytes().len().clamp(8, 64))
            })
            .max()
            .unwrap_or(16); // Reason for fallback: non-empty streams slice always yields Some
        crate::clean_name::MAX_FILENAME_BYTES
            .saturating_sub(max_stream_len.saturating_add(1))
    } else if options.apple_write_mode.double_style().is_some()
        && (!entity.streams.is_empty()
            // Reason for fallback: absent AppleMetadata defaults to false
            || entity.metadata.apple.as_ref().is_some_and(|a| !a.is_empty()))
    {
        crate::clean_name::MAX_FILENAME_BYTES.saturating_sub(2)
    } else if (options.apple_write_mode == AppleWriteMode::ForceAppleSingle
        || options.apple_write_mode == AppleWriteMode::MaybeAppleSingle)
        && options.apple_single_write_extension
            != crate::apple_double::AppleSingleExtension::WithoutExtension
    {
        crate::clean_name::MAX_FILENAME_BYTES.saturating_sub(4)
    } else {
        crate::clean_name::MAX_FILENAME_BYTES
    };

    let (mut relative_path_buf, mut path_warnings) = if options.strict_lossless
    {
        (orig_relative_path.to_path_buf(), Vec::new())
    } else {
        let (mut adapted, mut warnings) =
            crate::clean_name::adapt_relative_path_for_materialization(
                orig_relative_path,
                cfg!(windows),
            );
        if max_leaf_bytes < crate::clean_name::MAX_FILENAME_BYTES {
            if let Some(leaf) =
                adapted.file_name().map(std::ffi::OsStr::to_os_string)
            {
                if leaf.as_encoded_bytes().len() > max_leaf_bytes {
                    let (short_leaf, reason) =
                        crate::clean_name::adapt_component_with_max_bytes(
                            &leaf,
                            cfg!(windows),
                            max_leaf_bytes,
                        );
                    let new_adapted = match adapted.parent() {
                        Some(p) if !p.as_os_str().is_empty() => {
                            p.join(&short_leaf)
                        }
                        _ => PathBuf::from(&short_leaf),
                    };
                    let msg = format!(
                        "Adapted destination path {:?} -> {:?} to leave room for companion filename (best-effort: {})",
                        adapted.display(),
                        new_adapted.display(),
                        reason.as_deref().unwrap_or("truncated base filename") // Reason for fallback: default description when base filename is shortened
                    );
                    warnings.push(msg);
                    adapted = new_adapted;
                }
            }
        }
        for w in &warnings {
            warn_fmt!("{w}");
        }
        (adapted, warnings)
    };
    let mut relative_path: &Path = &relative_path_buf;
    let mut dest_path = resolve_and_validate_path(
        dest_dir.root_path(),
        relative_path,
        options.path_policy,
    )?;

    if !options.strict_lossless
        && options.existing_entry_policy == ExistingEntryPolicy::Refuse
        && !entity.is_dir()
        && relative_path_buf != orig_relative_path
        && std::fs::symlink_metadata(&dest_path).is_ok()
    {
        if let Some(leaf_os) = relative_path_buf
            .file_name()
            .map(std::ffi::OsStr::to_os_string)
        {
            let leaf_str = leaf_os.to_string_lossy();
            // Reason for fallback: single-component relative path is already the file name
            let orig_leaf_bytes = orig_relative_path
                .file_name()
                .unwrap_or(orig_relative_path.as_os_str())
                .as_encoded_bytes();
            let mut collision_idx = 1_usize;
            loop {
                let disambiguated =
                    crate::clean_name::disambiguate_cleaned_name(
                        &leaf_str,
                        orig_leaf_bytes,
                        collision_idx,
                        max_leaf_bytes,
                    );
                let cand_rel = match relative_path_buf.parent() {
                    Some(p) if !p.as_os_str().is_empty() => {
                        p.join(&disambiguated)
                    }
                    _ => PathBuf::from(&disambiguated),
                };
                let cand_dest = resolve_and_validate_path(
                    dest_dir.root_path(),
                    &cand_rel,
                    options.path_policy,
                )?;
                if std::fs::symlink_metadata(&cand_dest).is_err() {
                    let w = format!(
                        "Disambiguated colliding adapted destination path {:?} -> {:?} (best-effort)",
                        relative_path_buf.display(),
                        cand_rel.display()
                    );
                    warn_fmt!("{w}");
                    path_warnings.push(w);
                    relative_path_buf = cand_rel;
                    relative_path = &relative_path_buf;
                    dest_path = cand_dest;
                    break;
                }
                collision_idx = collision_idx.saturating_add(1);
            }
        }
    }

    if options.dry_run {
        let size = match &entity.kind {
            FileEntityKind::Regular { size, .. } => *size,
            _ => 0,
        };
        return Ok(MaterializeReceipt {
            destination_path: dest_path,
            bytes_written: size,
            sha256: match &entity.kind {
                FileEntityKind::Regular { sha256, .. } => Some(*sha256),
                _ => None,
            },
            skipped_identical: false,
            warnings: path_warnings,
            stream_adaptations: Vec::new(),
        });
    }

    let (mut parent_dir_fd, mut file_name) = match dest_dir
        .ensure_parent_dir(relative_path, options.path_policy)
    {
        Ok(res) => res,
        Err(err)
            if !options.strict_lossless
                && is_filename_rejection_error(&err) =>
        {
            let (win_adapted, win_warnings) =
                crate::clean_name::adapt_relative_path_for_materialization(
                    orig_relative_path,
                    true,
                );
            if win_adapted == relative_path_buf {
                return Err(err);
            }
            for w in &win_warnings {
                warn_fmt!("{w}");
            }
            path_warnings.extend(win_warnings);
            relative_path_buf = win_adapted;
            relative_path = &relative_path_buf;
            dest_path = resolve_and_validate_path(
                dest_dir.root_path(),
                relative_path,
                options.path_policy,
            )?;
            dest_dir.ensure_parent_dir(relative_path, options.path_policy)?
        }
        Err(err) => return Err(err),
    };

    if options.existing_entry_policy == ExistingEntryPolicy::Refuse
        && !entity.is_dir()
    {
        match std::fs::symlink_metadata(&dest_path) {
            Ok(_) => bail!(
                "Destination already exists; explicit overwrite permission required: {}",
                dest_path.display()
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error)
                    .context("Cannot inspect materialization destination");
            }
        }
    }

    match &entity.kind {
        FileEntityKind::Symlink { target } => {
            if options.strict_lossless
                && options.check_birthtime
                && !cfg!(windows)
                && entity
                    .metadata
                    .timestamps
                    .as_ref()
                    .and_then(|t| t.birthtime_sec)
                    .is_some()
            {
                anyhow::bail!(
                    "Cannot reproduce symlink birth time on this platform"
                );
            }
            let (target_path, mut adaptation_warnings) = target
                .to_path_buf_for_materialization_with_warnings(
                    options.strict_lossless,
                )?;
            let create = |path: &Path,
                          p_fd: &crate::sandboxable_dir::DirHandle,
                          f_name: &Path,
                          d_path: &Path| {
                #[cfg(windows)]
                if let Some(native) = &entity.metadata.native {
                    if native.source_os == OsFamily::Windows
                        && native.values.contains_key("reparse.data")
                    {
                        return dest_dir.create_native_reparse_at(
                            d_path,
                            path,
                            native,
                            options.symlink_policy,
                            options.existing_entry_policy,
                        );
                    }
                }
                dest_dir.create_symlink_at(
                    &p_fd.as_fd(),
                    f_name,
                    d_path,
                    path.as_os_str().as_encoded_bytes(),
                    options.symlink_policy,
                    options.existing_entry_policy,
                )
            };
            if let Err(error) =
                create(&target_path, &parent_dir_fd, &file_name, &dest_path)
            {
                if options.strict_lossless {
                    return Err(error);
                }
                let mut handled = false;
                if crate::link_path::is_destination_encoding_error(&error) {
                    let adapted = PathBuf::from(
                        target_path.to_string_lossy().into_owned(),
                    );
                    if adapted != target_path {
                        let warning = format!(
                            "Destination rejected symlink encoding {:?} -> {:?} on {}; retrying with replacement characters (best-effort): {error:#}",
                            target_path.display(),
                            adapted.display(),
                            dest_path.display()
                        );
                        warn_fmt!("{warning}");
                        create(
                            &adapted,
                            &parent_dir_fd,
                            &file_name,
                            &dest_path,
                        )?;
                        adaptation_warnings.push(warning);
                        handled = true;
                    }
                }
                if !handled && is_filename_rejection_error(&error) {
                    let (win_adapted, win_warnings) =
                        crate::clean_name::adapt_relative_path_for_materialization(orig_relative_path, true);
                    if win_adapted != relative_path_buf {
                        for w in &win_warnings {
                            warn_fmt!("{w}");
                        }
                        path_warnings.extend(win_warnings);
                        relative_path_buf = win_adapted;
                        relative_path = &relative_path_buf;
                        dest_path = resolve_and_validate_path(
                            dest_dir.root_path(),
                            relative_path,
                            options.path_policy,
                        )?;
                        let (new_p_fd, new_f_name) = dest_dir
                            .ensure_parent_dir(
                                relative_path,
                                options.path_policy,
                            )?;
                        parent_dir_fd = new_p_fd;
                        file_name = new_f_name;
                        create(
                            &target_path,
                            &parent_dir_fd,
                            &file_name,
                            &dest_path,
                        )?;
                        handled = true;
                    }
                }
                if !handled {
                    return Err(error);
                }
            }
            let stream_warnings =
                crate::streams::write_streams_from_source_with_warnings(
                    &dest_path,
                    None,
                    &entity.streams,
                    options.strict_lossless,
                    stream_source,
                )?;
            let mut warnings = path_warnings;
            warnings.extend(adaptation_warnings);
            warnings.extend(stream_warnings);
            warnings.extend(apply_entity_metadata_ext(
                &dest_path,
                None,
                &entity.metadata,
                true,
                true,
                options.strict_lossless,
                options.check_ctime,
                options.check_birthtime,
            )?);

            Ok(MaterializeReceipt {
                destination_path: dest_path,
                bytes_written: 0,
                sha256: None,
                skipped_identical: false,
                warnings,
                stream_adaptations: Vec::new(),
            })
        }
        FileEntityKind::Hardlink {
            target_relative_path,
        } => {
            let (mut target_path, mut warnings) = target_relative_path
                .to_path_buf_for_materialization_with_warnings(
                    options.strict_lossless,
                )?;
            warnings.splice(0..0, path_warnings);
            if options.path_policy == PathTraversalPolicy::StrictSandboxed {
                for comp in target_path.components() {
                    match comp {
                        std::path::Component::Prefix(_)
                        | std::path::Component::RootDir
                        | std::path::Component::ParentDir => {
                            bail!(
                                "Hardlink target path rejected: target escapes destination root or contains root/parent components: {}",
                                target_path.display()
                            );
                        }
                        _ => {}
                    }
                }
            }
            if !options.strict_lossless {
                let (adapted_target, target_warnings) =
                    crate::clean_name::adapt_relative_path_for_materialization(
                        &target_path,
                        cfg!(windows),
                    );
                if adapted_target != target_path {
                    for w in &target_warnings {
                        warn_fmt!("{w}");
                    }
                    warnings.extend(target_warnings);
                    target_path = adapted_target;
                }
            }
            if let Err(err) = dest_dir.create_hardlink(
                &target_path,
                &parent_dir_fd.as_fd(),
                &file_name,
                options.existing_entry_policy,
            ) {
                if options.strict_lossless {
                    return Err(err);
                }
                let mut retried = false;
                let (win_target, win_target_warnings) =
                    crate::clean_name::adapt_relative_path_for_materialization(
                        &target_path,
                        true,
                    );
                if win_target != target_path {
                    for w in &win_target_warnings {
                        warn_fmt!("{w}");
                    }
                    warnings.extend(win_target_warnings);
                    target_path = win_target;
                    retried = true;
                }
                if is_filename_rejection_error(&err) {
                    let (win_adapted, win_warnings) =
                        crate::clean_name::adapt_relative_path_for_materialization(orig_relative_path, true);
                    if win_adapted != relative_path_buf {
                        for w in &win_warnings {
                            warn_fmt!("{w}");
                        }
                        warnings.extend(win_warnings);
                        relative_path_buf = win_adapted;
                        relative_path = &relative_path_buf;
                        dest_path = resolve_and_validate_path(
                            dest_dir.root_path(),
                            relative_path,
                            options.path_policy,
                        )?;
                        let (new_p_fd, new_f_name) = dest_dir
                            .ensure_parent_dir(
                                relative_path,
                                options.path_policy,
                            )?;
                        parent_dir_fd = new_p_fd;
                        file_name = new_f_name;
                        retried = true;
                    }
                }
                if retried {
                    dest_dir.create_hardlink(
                        &target_path,
                        &parent_dir_fd.as_fd(),
                        &file_name,
                        options.existing_entry_policy,
                    )?;
                } else {
                    return Err(err);
                }
            }
            #[cfg(windows)]
            warnings.extend(apply_windows_change_time(
                &dest_path,
                &entity.metadata,
                options.strict_lossless,
                options.check_ctime,
            )?);
            Ok(MaterializeReceipt {
                destination_path: dest_path,
                bytes_written: 0,
                sha256: None,
                skipped_identical: false,
                warnings,
                stream_adaptations: Vec::new(),
            })
        }
        FileEntityKind::Directory | FileEntityKind::Bundle { .. } => {
            if let Err(err) =
                dest_dir.ensure_dir_all(relative_path, options.path_policy)
            {
                if !options.strict_lossless && is_filename_rejection_error(&err)
                {
                    let (win_adapted, win_warnings) =
                        crate::clean_name::adapt_relative_path_for_materialization(orig_relative_path, true);
                    if win_adapted == relative_path_buf {
                        return Err(err);
                    } else {
                        for w in &win_warnings {
                            warn_fmt!("{w}");
                        }
                        path_warnings.extend(win_warnings);
                        relative_path_buf = win_adapted;
                        relative_path = &relative_path_buf;
                        dest_path = resolve_and_validate_path(
                            dest_dir.root_path(),
                            relative_path,
                            options.path_policy,
                        )?;
                        let _ = dest_dir.ensure_dir_all(
                            relative_path,
                            options.path_policy,
                        )?;
                    }
                } else {
                    return Err(err);
                }
            }
            dest_dir.authorize_metadata(
                relative_path,
                options.existing_entry_policy,
            )?;
            let (stream_adaptations, stream_warnings) =
                materialize_directory_streams_and_companions(
                    entity,
                    &dest_path,
                    dest_dir,
                    options,
                    stream_source,
                )?;
            let mut warnings = path_warnings;
            warnings.extend(stream_warnings);
            warnings.extend(apply_entity_metadata_ext(
                &dest_path,
                None,
                &entity.metadata,
                false,
                true,
                options.strict_lossless,
                options.check_ctime,
                options.check_birthtime,
            )?);
            Ok(MaterializeReceipt {
                destination_path: dest_path,
                bytes_written: 0,
                sha256: None,
                skipped_identical: false,
                warnings,
                stream_adaptations,
            })
        }
        FileEntityKind::Fifo
        | FileEntityKind::CharDevice { .. }
        | FileEntityKind::BlockDevice { .. } => {
            if options.strict_lossless
                && options.check_birthtime
                && !cfg!(windows)
                && entity
                    .metadata
                    .timestamps
                    .as_ref()
                    .and_then(|t| t.birthtime_sec)
                    .is_some()
            {
                anyhow::bail!(
                    "Cannot reproduce special-node birth time on this platform"
                );
            }
            anyhow::ensure!(
                options.copy_specials,
                "Special node creation rejected: {}. Enable copy_specials to permit.",
                dest_path.display()
            );
            // Reason for fallback: absent file mode for special node defaults to standard 0o666 permissions
            let mode = entity.metadata.mode.unwrap_or(0o666);
            if let Err(err) = dest_dir.create_special(
                &parent_dir_fd.as_fd(),
                &file_name,
                &entity.kind,
                mode,
                options.existing_entry_policy,
            ) {
                if !options.strict_lossless && is_filename_rejection_error(&err)
                {
                    let (win_adapted, win_warnings) =
                        crate::clean_name::adapt_relative_path_for_materialization(orig_relative_path, true);
                    if win_adapted == relative_path_buf {
                        return Err(err);
                    } else {
                        for w in &win_warnings {
                            warn_fmt!("{w}");
                        }
                        path_warnings.extend(win_warnings);
                        relative_path_buf = win_adapted;
                        relative_path = &relative_path_buf;
                        dest_path = resolve_and_validate_path(
                            dest_dir.root_path(),
                            relative_path,
                            options.path_policy,
                        )?;
                        let (new_p_fd, new_f_name) = dest_dir
                            .ensure_parent_dir(
                                relative_path,
                                options.path_policy,
                            )?;
                        parent_dir_fd = new_p_fd;
                        file_name = new_f_name;
                        dest_dir.create_special(
                            &parent_dir_fd.as_fd(),
                            &file_name,
                            &entity.kind,
                            mode,
                            options.existing_entry_policy,
                        )?;
                    }
                } else {
                    return Err(err);
                }
            }
            let stream_warnings =
                crate::streams::write_streams_from_source_with_warnings(
                    &dest_path,
                    None,
                    &entity.streams,
                    options.strict_lossless,
                    stream_source,
                )?;
            let mut warnings = path_warnings;
            warnings.extend(stream_warnings);
            warnings.extend(apply_entity_metadata_ext(
                &dest_path,
                None,
                &entity.metadata,
                false,
                true,
                options.strict_lossless,
                options.check_ctime,
                options.check_birthtime,
            )?);
            Ok(MaterializeReceipt {
                destination_path: dest_path,
                bytes_written: 0,
                sha256: None,
                skipped_identical: false,
                warnings,
                stream_adaptations: Vec::new(),
            })
        }
        FileEntityKind::Socket => {
            anyhow::bail!(
                "Cannot materialize UNIX domain socket {}. Sockets cannot be cloned across directories.",
                dest_path.display()
            );
        }
        FileEntityKind::Door => {
            anyhow::bail!(
                "Cannot materialize Door IPC descriptor {}. Doors cannot be cloned across filesystems.",
                dest_path.display()
            );
        }
        FileEntityKind::Regular {
            size,
            sha256: expected_sha256,
            is_sparse,
            extents,
        } => materialize_regular_entity(
            entity,
            *size,
            expected_sha256,
            *is_sparse,
            extents,
            payload,
            dest_dir,
            options,
            stream_source,
            &parent_dir_fd,
            &file_name,
            &dest_path,
            relative_path,
            orig_relative_path,
            max_leaf_bytes,
            path_warnings,
        ),
        FileEntityKind::Inaccessible => {
            anyhow::bail!(
                "Cannot materialize inaccessible entity: {}",
                dest_path.display()
            );
        }
    }
}

fn is_filename_rejection_error(error: &anyhow::Error) -> bool {
    if crate::link_path::is_destination_encoding_error(error) {
        return true;
    }
    #[cfg(unix)]
    if error.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<rustix::io::Errno>(),
            Some(
                &rustix::io::Errno::NAMETOOLONG
                    | &rustix::io::Errno::INVAL
                    | &rustix::io::Errno::ILSEQ
            )
        )
    }) {
        return true;
    }
    error.chain().any(|cause| {
        let Some(io_err) = cause.downcast_ref::<std::io::Error>() else {
            return false;
        };
        let Some(raw) = io_err.raw_os_error() else {
            return false;
        };
        #[cfg(unix)]
        {
            raw == nix::libc::ENAMETOOLONG
                || raw == nix::libc::EINVAL
                || raw == nix::libc::EILSEQ
        }
        #[cfg(windows)]
        {
            // ERROR_INVALID_NAME (123), ERROR_FILENAME_EXCED_RANGE (206), ERROR_NO_UNICODE_TRANSLATION (1113)
            raw == 123 || raw == 206 || raw == 1113
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = raw;
            false
        }
    })
}

#[cfg(unix)]
fn sync_parent_dir_best_effort(
    parent_fd: &impl rustix::fd::AsFd,
    parent_path: &Path,
) {
    if let Err(err) = rustix::fs::fsync(parent_fd) {
        let raw = err.raw_os_error();
        if raw == nix::libc::EINVAL
            || raw == nix::libc::ENOTSUP
            || raw == nix::libc::EOPNOTSUPP
            || raw == nix::libc::EBADF
        {
            warn_fmt!(
                "Caveat: Destination filesystem does not support directory fsync on {} ({err}); proceeding without barrier",
                parent_path.display()
            );
        } else {
            log_fmt!(
                "Directory fsync note on {}: {err}",
                parent_path.display()
            );
        }
    }
}

struct TempFileCleanupGuard<'a> {
    parent_fd: DirHandleRef<'a>,
    temp_name: String,
    active: bool,
}

impl Drop for TempFileCleanupGuard<'_> {
    fn drop(&mut self) {
        if self.active {
            #[cfg(unix)]
            let _ = rustix::fs::unlinkat(
                self.parent_fd,
                &self.temp_name,
                AtFlags::empty(),
            );
            #[cfg(not(unix))]
            let _ =
                std::fs::remove_file(self.parent_fd.path.join(&self.temp_name));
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
    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_default_fidelity_keeps_platform_limits_separate() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::write(&source, b"payload")?;
        let mut entity = FileEntity::from_filesystem(&source, None)?;
        entity.identity.relative_path = Some("default".into());
        let timestamps = entity
            .metadata
            .timestamps
            .as_mut()
            .context("Missing timestamps")?;
        timestamps.birthtime_sec = Some(-1);
        timestamps.birthtime_nsec = Some(123);
        let sandbox = SandboxableDir::open(temporary.path())?;
        let mut payload = MemoryPayloadSource::new(b"payload".to_vec())?;
        materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &MaterializeOptions::default(),
        )?;
        entity.identity.relative_path = Some("strict-birthtime".into());
        let mut payload = MemoryPayloadSource::new(b"payload".to_vec())?;
        materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &MaterializeOptions {
                check_birthtime: true,
                ..Default::default()
            },
        )
        .unwrap_err();
        entity.identity.relative_path = Some("unknown-native".into());
        entity
            .metadata
            .native
            .as_mut()
            .context("Missing native metadata")?
            .values
            .insert(
                "future.attribute".to_owned(),
                crate::metadata::NativeMetadataValue::Bytes(vec![1, 2, 3]),
            );
        let mut payload = MemoryPayloadSource::new(b"payload".to_vec())?;
        materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &MaterializeOptions::default(),
        )
        .unwrap_err();
        entity.identity.relative_path = Some("best-effort".into());
        let mut payload = MemoryPayloadSource::new(b"payload".to_vec())?;
        let receipt = materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &MaterializeOptions {
                strict_lossless: false,
                ..Default::default()
            },
        )?;
        assert!(
            receipt
                .warnings
                .iter()
                .any(|warning| warning.contains("future.attribute"))
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_malformed_timestamps_refuse_replacement_in_all_modes() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        std::fs::write(&source, b"replacement").unwrap();
        std::fs::write(&destination, b"original destination").unwrap();
        let mut entity =
            crate::FileEntity::from_filesystem(&source, None).unwrap();
        entity.identity.relative_path =
            Some(std::path::PathBuf::from("destination"));
        entity.metadata.timestamps.as_mut().unwrap().mtime_nsec = 1_000_000_000;
        let directory = crate::SandboxableDir::open(temp.path()).unwrap();
        for strict_lossless in [true, false] {
            let mut payload =
                crate::MemoryPayloadSource::new(b"replacement".to_vec())
                    .unwrap();
            let options = MaterializeOptions {
                strict_lossless,
                ..MaterializeOptions::default()
            };
            let error = materialize_entity(
                &entity,
                Some(&mut payload),
                &directory,
                &options,
            )
            .unwrap_err();
            assert!(
                format!("{error:#}")
                    .contains("Invalid file timestamp nanoseconds")
            );
            assert_eq!(
                std::fs::read(&destination).unwrap(),
                b"original destination"
            );
        }
    }

    use super::*;
    use crate::*;
    use ctb_formats_checksum::Sha256Stream;
    use std::fs;
    use std::path::PathBuf;

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_symlink_encoding_depends_on_destination_and_lossless_policy()
    -> Result<()> {
        use std::os::unix::ffi::OsStrExt;
        let temp = tempfile::tempdir()?;
        let directory = SandboxableDir::open(temp.path())?;
        for (bytes, is_windows, strict_lossless, succeeds) in [
            (&b"target\xed\xa0"[..], true, true, true),
            (&b"target\xed\xa0\x80\xed\xb0\x80"[..], true, true, true),
            (&b"target\0name"[..], false, true, false),
            (&b"target\0name"[..], false, false, true),
        ] {
            let mut entity = FileEntity::from_vec(Vec::new());
            let target =
                crate::link_path::LinkPath::from_bytes(bytes, is_windows);
            entity.kind = FileEntityKind::Symlink {
                target: target.clone(),
            };
            entity.identity.relative_path = Some(PathBuf::from("link"));
            let options = MaterializeOptions {
                strict_lossless,
                existing_entry_policy: ExistingEntryPolicy::Replace,
                ..Default::default()
            };
            let result =
                materialize_entity(&entity, None, &directory, &options);
            ensure!(
                result.is_ok() == succeeds,
                "Unexpected symlink result: {result:?}"
            );
            if succeeds {
                let expected =
                    target.to_path_buf_for_materialization(strict_lossless)?;
                ensure!(
                    fs::read_link(temp.path().join("link"))?
                        .as_os_str()
                        .as_bytes()
                        == expected.as_os_str().as_bytes(),
                    "Symlink target changed"
                );
                let audit_options = EntityAuditOptions {
                    best_effort: !strict_lossless,
                    ..Default::default()
                };
                ensure!(
                    !audit_entity(
                        &temp.path().join("link"),
                        &entity,
                        &audit_options
                    )?
                    .iter()
                    .any(|diff| matches!(
                        diff,
                        DiffKind::SymlinkTargetMismatch { .. }
                    )),
                    "Audit did not recognize materialized symlink target"
                );
            }
            ensure!(
                target.to_bytes() == bytes,
                "Source symlink target changed"
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_destination_encoding_retry_is_limited_to_encoding_errors()
    -> Result<()> {
        let encoding = anyhow::Error::from(std::io::Error::from_raw_os_error(
            libc::EILSEQ,
        ))
        .context("Filesystem rejected encoding");
        ensure!(crate::link_path::is_destination_encoding_error(&encoding));
        ensure!(crate::link_path::is_destination_encoding_error(
            &anyhow::Error::from(rustix::io::Errno::ILSEQ)
                .context("Failed to stage symlink"),
        ));
        for code in [libc::EACCES, libc::EINVAL, libc::ENOSPC, libc::EIO] {
            ensure!(
                !crate::link_path::is_destination_encoding_error(
                    &anyhow::Error::from(std::io::Error::from_raw_os_error(
                        code
                    )),
                ),
                "Non-encoding failure triggered replacement adaptation"
            );
        }
        Ok(())
    }


    #[crate::ctb_test]
    fn test_materialize_entity_refuses_error_or_inaccessible() {
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let options = MaterializeOptions::default();

        // 1. Inaccessible entity
        let inaccessible = FileEntity::inaccessible(
            Path::new("missing.txt"),
            None,
            "Cannot access file",
        );
        let res1 = materialize_entity(&inaccessible, None, &dest_dir, &options);
        assert!(res1.is_err());
        let err1_str = res1.unwrap_err().to_string();
        assert!(
            err1_str.contains("Refusing to materialize inaccessible entity")
        );

        // 2. Regular entity with error attached
        let mut regular_err = FileEntity::from_string("hello");
        regular_err.identity.relative_path = Some(PathBuf::from("hello.txt"));
        regular_err.metadata.push_error("I/O payload corrupt");
        let res2 = materialize_entity(&regular_err, None, &dest_dir, &options);
        assert!(res2.is_err());
        let err2_str = res2.unwrap_err().to_string();
        assert!(err2_str.contains("Refusing to materialize inaccessible entity or entity with recorded errors"));
    }


    #[crate::ctb_test]
    fn test_hardlink_rejects_escaping_target() -> Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let dest_dir = SandboxableDir::create_or_open(temp_dir.path())?;

        let mut metadata = FileMetadata::default();
        metadata.native = Some(crate::metadata::NativeMetadata {
            source_os: crate::metadata::OsFamily::Windows,
            values: std::collections::BTreeMap::new(),
        });

        // Windows-style escaping hardlink target
        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("link.txt")),
                enclosing_path: None,
                nlink: 2,
                hardlink_group: None,
            },
            kind: FileEntityKind::Hardlink {
                target_relative_path: crate::link_path::LinkPath::from_bytes(
                    b"..\\outside.txt",
                    true,
                ),
            },
            metadata,
            streams: Vec::new(),
        };

        let options = MaterializeOptions {
            path_policy: PathTraversalPolicy::StrictSandboxed,
            ..MaterializeOptions::default()
        };

        let res = materialize_entity(&entity, None, &dest_dir, &options);
        assert!(
            res.is_err(),
            "Escaping hardlink target must be rejected under StrictSandboxed"
        );
        let err_msg = res.unwrap_err().to_string();
        assert!(
            err_msg.contains("target escapes destination root or contains root/parent components"),
            "Error message should mention escaping target: {err_msg}"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_best_effort_materialization_adapts_overlong_names_and_logs_warnings()
    -> Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let dest_dir = SandboxableDir::create_or_open(temp_dir.path())?;

        let overlong_stem = "a".repeat(260);
        let overlong_name = format!("{overlong_stem}.txt");
        let payload_bytes = b"best-effort rename payload".to_vec();
        let sha256 = ctb_formats_checksum::sha256(&payload_bytes);

        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from(&overlong_name)),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Regular {
                size: u64::try_from(payload_bytes.len())?,
                sha256,
                is_sparse: false,
                extents: vec![Extent::Data {
                    offset: 0,
                    length: u64::try_from(payload_bytes.len())?,
                }],
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };

        // Strict mode must reject the >255-byte component.
        let mut strict_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone())?;
        let strict_opts = MaterializeOptions {
            strict_lossless: true,
            ..MaterializeOptions::default()
        };
        assert!(
            materialize_entity(
                &entity,
                Some(&mut strict_payload),
                &dest_dir,
                &strict_opts
            )
            .is_err(),
            "Strict mode must fail on >255-byte filename"
        );

        // Best-effort mode must truncate the component to <=255 bytes while preserving `.txt`
        // and record the exact rename warning in `receipt.warnings`.
        let mut be_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone())?;
        let be_opts = MaterializeOptions {
            strict_lossless: false,
            ..MaterializeOptions::default()
        };
        let receipt = materialize_entity(
            &entity,
            Some(&mut be_payload),
            &dest_dir,
            &be_opts,
        )?;
        let materialized_name = receipt
            .destination_path
            .file_name()
            .and_then(|n| n.to_str())
            .context("Expected UTF-8 materialized filename")?;
        assert!(materialized_name.len() <= 255);
        assert!(materialized_name.ends_with(".txt"));
        assert_eq!(std::fs::read(&receipt.destination_path)?, payload_bytes);
        assert!(
            receipt.warnings.iter().any(|w| {
                w.contains("Adapted destination path")
                    && w.contains(&overlong_name)
                    && w.contains(materialized_name)
            }),
            "Expected rename warning in receipt.warnings, got: {:?}",
            receipt.warnings
        );

        // Also verify Windows-specific filename adaptation rules (illegal chars, reserved names, trailing dots).
        let (win_adapted, win_warnings) =
            crate::clean_name::adapt_relative_path_for_materialization(
                Path::new("sub:dir/CON.txt/file?.log."),
                true,
            );
        assert_eq!(win_adapted, PathBuf::from("sub_dir/unnamed.txt/file_.log"));
        assert_eq!(win_warnings.len(), 1);
        assert!(win_warnings[0].contains("Adapted destination path"));

        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_best_effort_symlink_target_and_stream_name_adaptation_warnings()
    -> Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let dest_dir = SandboxableDir::create_or_open(temp_dir.path())?;

        // Symlink target containing NUL byte is adapted in best-effort mode and records warning.
        let sym_entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("nul_target_link")),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Symlink {
                target: crate::link_path::LinkPath::from_bytes(
                    b"target\0name",
                    false,
                ),
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };
        let be_opts = MaterializeOptions {
            strict_lossless: false,
            symlink_policy: SymlinkValidationPolicy::PreserveVerbatim,
            ..MaterializeOptions::default()
        };
        let sym_receipt =
            materialize_entity(&sym_entity, None, &dest_dir, &be_opts)?;
        assert_eq!(
            std::fs::read_link(&sym_receipt.destination_path)?,
            PathBuf::from("target\u{FFFD}name")
        );
        assert!(
            sym_receipt
                .warnings
                .iter()
                .any(|w| w.contains("Replaced NUL in link target")
                    && w.contains("target\\0name")
                    && w.contains("->")),
            "Expected link target adaptation warning, got: {:?}",
            sym_receipt.warnings
        );

        // Stream name containing NUL byte is adapted in best-effort mode and records warning.
        let stream_name =
            crate::streams::StreamName::from_bytes(b"user.bad\0attr");
        let (adapted_stream, stream_warnings) = stream_name
            .to_os_string_for_materialization_with_warnings(false)?;
        assert_eq!(
            adapted_stream,
            std::ffi::OsString::from("user.bad\u{FFFD}attr")
        );
        assert!(
            stream_warnings.iter().any(|w| w.contains("stream name")
                && w.contains("user.bad\\0attr")
                && w.contains("->")),
            "Expected stream name adaptation warning, got: {stream_warnings:?}"
        );

        Ok(())
    }
}
