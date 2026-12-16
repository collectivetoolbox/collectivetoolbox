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

//! Durable atomic file writer, directory stream/companion materializer, and identical-payload in-place metadata updater.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Atomically replaces a file after syncing its contents and publication.
pub fn write_file_durable(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = match path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        Some(parent) => parent,
        None => Path::new("."),
    };
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    std::io::Write::write_all(&mut staged, contents)?;
    staged.as_file().sync_all()?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_NORMAL, MOVEFILE_REPLACE_EXISTING,
            MOVEFILE_WRITE_THROUGH, MoveFileExW, SetFileAttributesW,
        };
        let source = crate::metadata::windows::path_to_wide(staged.path())?;
        let destination = crate::metadata::windows::path_to_wide(path)?;
        #[expect(
            unsafe_code,
            reason = "Both native paths are live NUL-terminated UTF-16 buffers"
        )]
        // SAFETY: Both path buffers remain live and NUL-terminated for these calls.
        unsafe {
            if SetFileAttributesW(source.as_ptr(), FILE_ATTRIBUTE_NORMAL) == 0 {
                return Err(std::io::Error::last_os_error())
                    .context("Failed to prepare durable replacement");
            }
            if MoveFileExW(
                source.as_ptr(),
                destination.as_ptr(),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            ) == 0
            {
                return Err(std::io::Error::last_os_error())
                    .context("Failed to publish durable replacement");
            }
        }
    }
    #[cfg(unix)]
    {
        let directory = std::fs::File::open(parent)?;
        staged.persist(path)?;
        directory.sync_all()?;
    }
    #[cfg(not(any(unix, windows)))]
    anyhow::bail!("Durable file replacement is unsupported on this platform");
    Ok(())
}

/// Verifies a collection of filenames within a directory in a single pass.
pub fn verify_directory_filenames_exact(
    dir: &Path,
    expected_filenames: &[&[u8]],
) -> Result<()> {
    if expected_filenames.is_empty() {
        return Ok(());
    }

    let dir_path = match dir.as_os_str() {
        s if s.is_empty() => Path::new("."),
        _ => dir,
    };

    let mut found = std::collections::HashSet::new();
    for entry in
        crate::traversal::read_dir_raw(dir_path).with_context(|| {
            format!("Failed to read directory: {}", dir_path.display())
        })?
    {
        let entry = entry.with_context(|| {
            format!("Error reading entry in directory: {}", dir_path.display())
        })?;
        #[cfg(unix)]
        found.insert(entry.file_name().as_bytes().to_vec());
        #[cfg(not(unix))]
        found.insert(entry.file_name().as_encoded_bytes().to_vec());
    }

    for expected in expected_filenames {
        anyhow::ensure!(
            found.contains(*expected),
            "Target filesystem altered, normalized, or discarded filename bytes for {:?}",
            String::from_utf8_lossy(expected)
        );
    }
    Ok(())
}

/// Materializes streams and optional AppleDouble or Windows ADS companion files
/// for a directory entity at `dest_path`, returning `(stream_adaptations, warnings)`.
pub fn materialize_directory_streams_and_companions(
    entity: &FileEntity,
    dest_path: &Path,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    stream_source: &dyn crate::streams::AttachedStreamSource,
) -> Result<(Vec<StreamAdaptationRecord>, Vec<String>)> {
    let mut write_companion = false;
    let mut write_windows_ads = false;
    let mut stream_warnings = Vec::new();
    match options.apple_write_mode {
        AppleWriteMode::ForceAppleDouble(_) => {
            write_companion = true;
        }
        AppleWriteMode::MaybeAppleDouble(_) => {
            // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
            let has_apple_meta = entity
                .metadata
                .apple
                .as_ref()
                .is_some_and(|a| !a.is_empty());
            let res = crate::streams::write_streams_from_source_with_warnings(
                dest_path,
                None,
                &entity.streams,
                false,
                stream_source,
            );
            match res {
                Ok(w) => {
                    stream_warnings.extend(w);
                    if has_apple_meta {
                        write_companion = true;
                    }
                }
                Err(err) => {
                    warn_fmt!(
                        "Native stream write failed on directory {}; falling back to AppleDouble companion: {err:#}",
                        dest_path.display()
                    );
                    write_companion = true;
                }
            }
        }
        AppleWriteMode::ForceWindowsAds => {
            write_windows_ads = !entity.streams.is_empty();
            // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
            if options.strict_lossless
                && entity
                    .metadata
                    .apple
                    .as_ref()
                    .is_some_and(|a| !a.is_empty())
            {
                anyhow::bail!(
                    "Cannot preserve Apple metadata for directory {} with Windows ADS companions",
                    dest_path.display()
                );
            }
        }
        AppleWriteMode::MaybeWindowsAds => {
            let res = crate::streams::write_streams_from_source_with_warnings(
                dest_path,
                None,
                &entity.streams,
                true,
                stream_source,
            );
            match res {
                Ok(w) => {
                    stream_warnings.extend(w);
                }
                Err(err) => {
                    warn_fmt!(
                        "Native stream write failed on directory {}; falling back to Windows ADS companions: {err:#}",
                        dest_path.display()
                    );
                    write_windows_ads = !entity.streams.is_empty();
                }
            }
            // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
            if options.strict_lossless
                && entity
                    .metadata
                    .apple
                    .as_ref()
                    .is_some_and(|a| !a.is_empty())
            {
                anyhow::bail!(
                    "Cannot preserve Apple metadata for directory {} with Windows ADS companions",
                    dest_path.display()
                );
            }
        }
        _ => {
            stream_warnings.extend(
                crate::streams::write_streams_from_source_with_warnings(
                    dest_path,
                    None,
                    &entity.streams,
                    options.strict_lossless,
                    stream_source,
                )?,
            );
            // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
            if options.strict_lossless
                && entity
                    .metadata
                    .apple
                    .as_ref()
                    .is_some_and(|a| !a.is_empty())
            {
                anyhow::bail!(
                    "Cannot preserve Apple metadata for directory {} natively without AppleDouble or AppleSingle",
                    dest_path.display()
                );
            }
        }
    }

    let parent_sandbox = if (write_companion || write_windows_ads)
        && dest_path == dest_dir.root_path()
    {
        match dest_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(p) => Some(SandboxableDir::open(p)?),
            None => Some(SandboxableDir::open(".")?),
        }
    } else {
        None
    };
    let companion_sandbox = parent_sandbox.as_ref().unwrap_or(dest_dir); // Reason for fallback: non-root directory uses dest_dir directly

    if write_companion {
        if let Some(style) = options.apple_write_mode.double_style() {
            write_apple_double_companion_with_stream_source(
                entity,
                dest_path,
                companion_sandbox,
                style,
                options.existing_entry_policy,
                stream_source,
            )?;
        }
    }
    let mut stream_adaptations = Vec::new();
    if write_windows_ads {
        let (_paths, adapts, ads_warnings) =
            write_windows_ads_companions_with_warnings(
                entity,
                dest_path,
                companion_sandbox,
                options.existing_entry_policy,
                options.strict_lossless,
                stream_source,
            )?;
        stream_adaptations = adapts;
        stream_warnings.extend(ads_warnings);
    }
    Ok((stream_adaptations, stream_warnings))
}

/// Convenience wrapper to materialize an entity given a destination root path.
pub fn materialize_entity_at_path(
    entity: &FileEntity,
    payload: Option<&mut dyn PayloadSource>,
    dest_root: &Path,
    options: &MaterializeOptions,
) -> Result<MaterializeReceipt> {
    let dest_dir = SandboxableDir::create_or_open(dest_root)?;
    materialize_entity(entity, payload, &dest_dir, options)
}

/// Attempts to validate and losslessly update an existing regular file in-place
/// without re-writing payload bytes if the content hash and structure match.
#[expect(
    clippy::too_many_lines,
    reason = "Comprehensive in-place entity validation and lossless metadata reconciliation"
)]
pub(super) fn try_update_existing_regular_entity(
    dest_path: &Path,
    dest_dir: &SandboxableDir,
    entity: &FileEntity,
    size: u64,
    expected_sha256: &[u8; 32],
    is_sparse: bool,
    options: &MaterializeOptions,
    stream_source: &dyn crate::streams::AttachedStreamSource,
) -> Result<Option<MaterializeReceipt>> {
    let dest_meta = match std::fs::symlink_metadata(dest_path) {
        Ok(m) => m,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(err) => {
            return Err(err).with_context(|| {
                format!("Failed to query metadata for {}", dest_path.display())
            });
        }
    };

    // 1. Must be a regular file
    if !dest_meta.is_file() {
        return Ok(None);
    }

    // 2. Size must match
    if dest_meta.len() != size {
        return Ok(None);
    }

    // 3. Inode must not be hardlinked to other files
    #[cfg(not(unix))]
    return Ok(None);
    #[cfg(unix)]
    if dest_meta.nlink() > 1 {
        return Ok(None);
    }

    // 4. Sparseness check: verify allocated blocks vs hole structure
    #[cfg(unix)]
    {
        let dest_is_sparse = dest_meta.blocks().saturating_mul(512) < size;
        if is_sparse != dest_is_sparse {
            return Ok(None);
        }
    }

    // 5. If expected hash is sentinel [0; 32], we cannot safely skip without payload verification
    if *expected_sha256 == [0_u8; 32] {
        return Ok(None);
    }

    // 6. Compute SHA-256 digest of dest_path non-invasively
    #[cfg(target_os = "linux")]
    let mut file = {
        use std::os::unix::fs::OpenOptionsExt;
        let mut opts = std::fs::File::options();
        opts.read(true);
        opts.custom_flags(nix::libc::O_NOATIME);
        match opts.open(dest_path) {
            Ok(f) => f,
            Err(_) => match std::fs::File::open(dest_path) {
                Ok(f) => f,
                Err(_) => return Ok(None),
            },
        }
    };
    #[cfg(not(target_os = "linux"))]
    let mut file = match std::fs::File::open(dest_path) {
        Ok(f) => f,
        Err(_) => return Ok(None),
    };

    let mut hasher = Sha256Stream::new();
    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let n = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => return Ok(None),
        };
        let slice = buf
            .get(..n)
            .context("Buffer slice index out of bounds during hash check")?;
        hasher.update(slice);
    }
    drop(file);

    let computed_sha256 = hasher.finalize();
    if computed_sha256 != *expected_sha256 {
        return Ok(None);
    }

    // 7. Reconcile extended attributes (streams)
    let on_disk_streams = match read_and_hash_streams(dest_path) {
        Ok(s) => s,
        Err(e) => {
            if options.strict_lossless {
                return Err(e);
            }
            Vec::new()
        }
    };

    let source_names = entity
        .streams
        .iter()
        .map(|stream| {
            stream
                .name
                .as_ref()
                .map(|name| {
                    name.canonicalize_native_for_materialization(
                        options.strict_lossless,
                    )
                })
                .transpose()
        })
        .collect::<Result<Vec<_>>>()?;
    let disk_names = on_disk_streams
        .iter()
        .map(|stream| {
            stream
                .name
                .as_ref()
                .map(crate::streams::StreamName::canonicalize_native)
                .transpose()
        })
        .collect::<Result<Vec<_>>>()?;

    // Remove any extra streams that do not exist on the source entity
    for (disk_stream, disk_name) in on_disk_streams.iter().zip(&disk_names) {
        let exists_in_source =
            entity
                .streams
                .iter()
                .zip(&source_names)
                .any(|(s, source_name)| match (source_name, disk_name) {
                    (Some(s_name), Some(d_name)) => s_name == d_name,
                    (None, None) => s.kind == disk_stream.kind,
                    _ => false,
                });
        if !exists_in_source {
            let res = match &disk_stream.name {
                Some(name) => remove_stream(dest_path, &name.to_os_string()?),
                None => match disk_stream.kind {
                    crate::streams::StreamKind::MacOsResourceFork => {
                        remove_stream(
                            dest_path,
                            std::ffi::OsStr::new(
                                crate::streams::RESOURCE_FORK_XATTR_NAME,
                            ),
                        )
                    }
                    _ => Ok(()),
                },
            };
            if let Err(e) = res {
                if options.strict_lossless {
                    log_fmt!(
                        "Could not remove extra stream {:?} in-place from {}: {e}; falling through to atomic replacement",
                        disk_stream.to_string_lossy(),
                        dest_path.display()
                    );
                    return Ok(None);
                }
            }
        }
    }

    let mut stream_adaptations = Vec::new();
    let mut stream_warnings = Vec::new();
    if let Some(style) = options.apple_write_mode.double_style() {
        write_apple_double_companion_with_stream_source(
            entity,
            dest_path,
            dest_dir,
            style,
            options.existing_entry_policy,
            stream_source,
        )?;
    } else if options.apple_write_mode.is_windows_ads() {
        let (_paths, adapts, ads_warnings) =
            write_windows_ads_companions_with_warnings(
                entity,
                dest_path,
                dest_dir,
                options.existing_entry_policy,
                options.strict_lossless,
                stream_source,
            )?;
        stream_adaptations = adapts;
        stream_warnings.extend(ads_warnings);
    } else {
        // Write missing or mismatched streams
        for (stream, source_name) in entity.streams.iter().zip(&source_names) {
            let matches_on_disk = on_disk_streams.iter().zip(&disk_names).any(
                |(d, disk_name)| {
                    let names_match = match (disk_name, source_name) {
                        (Some(d_name), Some(s_name)) => d_name == s_name,
                        (None, None) => d.kind == stream.kind,
                        _ => false,
                    };
                    names_match
                        && match (&d.entity.kind, &stream.entity.kind) {
                            (
                                FileEntityKind::Regular {
                                    sha256: d_hash, ..
                                },
                                FileEntityKind::Regular {
                                    sha256: s_hash, ..
                                },
                            ) => d_hash == s_hash,
                            _ => false,
                        }
                },
            );

            if !matches_on_disk {
                stream_warnings.extend(
                    crate::streams::write_streams_from_source_with_warnings(
                        dest_path,
                        Some(dest_path),
                        std::slice::from_ref(stream),
                        options.strict_lossless,
                        stream_source,
                    )?,
                );
            }
        }
    }

    // 8. File Flags: clear any conflicting flags (e.g. immutable) before updating metadata
    // Reason for fallback: query_file_flags is best-effort when unsupported by the filesystem
    let (dest_flags, dest_raw) =
        query_file_flags(dest_path, false).unwrap_or_default();
    #[cfg(target_os = "linux")]
    if !dest_flags.is_empty() {
        use rustix::fs::{IFlags, ioctl_setflags};
        let f_res = std::fs::OpenOptions::new()
            .write(true)
            .open(dest_path)
            .or_else(|_| {
                std::fs::OpenOptions::new().read(true).open(dest_path)
            });
        if let Ok(f) = f_res {
            if let Err(err) = ioctl_setflags(&f, IFlags::empty()) {
                if options.strict_lossless {
                    log_fmt!(
                        "Warning: could not clear file flags for {}: {err}",
                        dest_path.display()
                    );
                }
            }
        }
    }

    // 9. Apply ownership, permissions, and timestamps (defer flags to next step)
    let mut warnings = stream_warnings;
    warnings.extend(apply_entity_metadata(
        dest_path,
        Some(dest_path),
        &entity.metadata,
        false,
        false,
        options.strict_lossless,
        options.check_birthtime,
    )?);

    // 10. Apply final file flags
    let has_flags = entity.metadata.flags.is_some()
        || entity.metadata.platform_raw_flags.is_some();
    if has_flags || !dest_flags.is_empty() || dest_raw.is_some() {
        let flags_slice = entity.metadata.flags.as_deref().unwrap_or(&[]); // Reason for fallback: absent flags metadata defaults to empty slice
        let source_os = entity
            .metadata
            .environment
            .as_ref()
            .map_or(OsFamily::CURRENT, |env| env.os_family());
        apply_file_flags_with_source(
            dest_path,
            flags_slice,
            entity.metadata.platform_raw_flags.as_ref(),
            source_os,
            options.strict_lossless,
        )?;
    }

    #[cfg(windows)]
    warnings.extend(apply_windows_change_time(
        dest_path,
        &entity.metadata,
        options.strict_lossless,
        options.check_ctime,
    )?);
    warnings.extend(crate::metadata::check_metadata_replication(
        dest_path,
        &entity.metadata,
        options.strict_lossless,
        false,
        options.check_birthtime,
    )?);

    // 11. Strict lossless audit
    if options.strict_lossless {
        let audit_opts = EntityAuditOptions {
            ignore_atime: !options.check_atime,
            ignore_mtime: false,
            ignore_ctime: !options.check_ctime,
            check_birthtime: options.check_birthtime,
            ignore_owner: false,
            ignore_perms: false,
            ignore_flags: false,
            ignore_xattrs: false,
            check_sparse: true,
            drop_caches: false,
            best_effort: false,
        };
        let (diffs, _) = audit_entity_detailed(dest_path, entity, &audit_opts)?;
        if !diffs.is_empty() {
            log_fmt!(
                "In-place metadata update on {} had discrepancies ({:?}); falling through to atomic replacement",
                dest_path.display(),
                diffs
            );
            return Ok(None);
        }
    }

    Ok(Some(MaterializeReceipt {
        destination_path: dest_path.to_path_buf(),
        bytes_written: 0,
        sha256: Some(computed_sha256),
        skipped_identical: true,
        warnings,
        stream_adaptations,
    }))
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
    use crate::identity::{FileIdentity, FileOrigin};
    use crate::metadata::FileTimestamps;
    use crate::payload::MemoryPayloadSource;
    use crate::verifier::verify_materialized_entity;
    use std::fs;

    #[crate::ctb_test]
    fn test_write_file_durable_replacement_and_failure_cleanup() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let destination = temporary.path().join("receipt");
        write_file_durable(&destination, b"first receipt")?;
        write_file_durable(&destination, b"updated receipt")?;
        assert_eq!(std::fs::read(&destination)?, b"updated receipt");
        assert_eq!(std::fs::read_dir(temporary.path())?.count(), 1);
        let blocked = temporary.path().join("blocked");
        std::fs::create_dir(&blocked)?;
        assert!(write_file_durable(&blocked, b"must not publish").is_err());
        assert!(blocked.is_dir());
        assert_eq!(std::fs::read_dir(temporary.path())?.count(), 2);
        assert_eq!(std::fs::read(&destination)?, b"updated receipt");
        Ok(())
    }


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_existing_materialization_requires_explicit_permission() -> Result<()>
    {
        let temporary = tempfile::tempdir()?;
        let destination = temporary.path().join("destination");
        fs::write(&destination, b"original")?;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o600))?;
        let before = fs::metadata(&destination)?;
        let sandbox = SandboxableDir::open(temporary.path())?;
        for bytes in [b"original".as_slice(), b"replacement".as_slice()] {
            let mut entity = FileEntity::from_vec(bytes.to_vec());
            entity.identity.relative_path = Some(PathBuf::from("destination"));
            entity.metadata.mode = Some(0o777);
            for force_overwrite in [false, true] {
                let mut source = MemoryPayloadSource::new(bytes.to_vec())?;
                let result = materialize_entity(
                    &entity,
                    Some(&mut source),
                    &sandbox,
                    &MaterializeOptions {
                        force_overwrite,
                        ..Default::default()
                    },
                );
                ensure!(result.is_err());
                let after = fs::metadata(&destination)?;
                ensure!(
                    before.ino() == after.ino()
                        && before.mode() == after.mode()
                );
                ensure!(
                    before.mtime() == after.mtime()
                        && before.mtime_nsec() == after.mtime_nsec()
                );
                ensure!(
                    before.ctime() == after.ctime()
                        && before.ctime_nsec() == after.ctime_nsec()
                );
                ensure!(fs::read(&destination)? == b"original");
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_authorized_replacement_preserves_unrelated_hardlink() -> Result<()>
    {
        let temporary = tempfile::tempdir()?;
        let destination = temporary.path().join("destination");
        let alias = temporary.path().join("alias");
        fs::write(&destination, b"payload")?;
        fs::hard_link(&destination, &alias)?;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o600))?;
        let original = fs::metadata(&alias)?;
        let mut entity = FileEntity::from_string("payload");
        entity.identity.relative_path = Some(PathBuf::from("destination"));
        entity.identity.nlink = 2;
        entity.metadata.mode = Some(0o644);
        let mut source = MemoryPayloadSource::new(b"payload".to_vec())?;
        let sandbox = SandboxableDir::open(temporary.path())?;
        let receipt = materialize_entity(
            &entity,
            Some(&mut source),
            &sandbox,
            &MaterializeOptions {
                existing_entry_policy: ExistingEntryPolicy::Replace,
                ..Default::default()
            },
        )?;
        ensure!(!receipt.skipped_identical);
        ensure!(fs::metadata(&alias)?.ino() == original.ino());
        ensure!(fs::metadata(&alias)?.mode() == original.mode());
        ensure!(fs::metadata(&destination)?.ino() != original.ino());
        ensure!(fs::read(&alias)? == b"payload");
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_materialize_entity_skips_identical_payload_and_updates_metadata() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dest_root = temp_dir.path().join("dest");
        fs::create_dir_all(&dest_root).unwrap();

        let payload_bytes = b"Antigravity smart materialization payload";
        let size = u64::try_from(payload_bytes.len()).unwrap();
        let mut hasher = Sha256Stream::new();
        hasher.update(payload_bytes);
        let sha256 = hasher.finalize();

        let rel_path = PathBuf::from("docs/report.txt");

        // 1. Initial materialization: writes payload to disk
        let mut entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(rel_path.clone()),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata {
                native: None,
                mode: Some(0o600),
                uid: Some(nix::unistd::getuid().as_raw()),
                gid: Some(nix::unistd::getgid().as_raw()),
                timestamps: Some(FileTimestamps {
                    atime_sec: 1_700_000_000,
                    atime_nsec: 0,
                    mtime_sec: 1_700_000_000,
                    mtime_nsec: 0,
                    ctime_sec: 1_700_000_000,
                    ctime_nsec: 0,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: None,
                }),
                flags: Some(Vec::new()),
                platform_raw_flags: None,
                read_time: None,
                filesystem_type: None,
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size,
                sha256,
                is_sparse: false,
                extents: vec![Extent::Data {
                    offset: 0,
                    length: size,
                }],
            },
            streams: Vec::new(),
        };

        let mut payload =
            MemoryPayloadSource::new(payload_bytes.to_vec()).unwrap();
        let dest_dir = SandboxableDir::open(&dest_root).unwrap();
        let options = MaterializeOptions {
            existing_entry_policy: ExistingEntryPolicy::Replace,
            ..Default::default()
        };

        let receipt1 = entity
            .materialize(Some(&mut payload), &dest_dir, &options)
            .expect("first materialization");
        assert_eq!(receipt1.bytes_written, size);
        assert!(!receipt1.skipped_identical);

        let target_path = dest_root.join(&rel_path);
        let meta1 = fs::metadata(&target_path).unwrap();
        assert_eq!(meta1.permissions().mode() & 0o7777, 0o600);

        // 2. Second materialization with updated permissions (0o644) and mtime
        entity.metadata.mode = Some(0o644);
        if let Some(ref mut ts) = entity.metadata.timestamps {
            ts.mtime_sec = 1_700_050_000;
        }
        let mut payload2 =
            MemoryPayloadSource::new(payload_bytes.to_vec()).unwrap();

        let receipt2 = entity
            .materialize(Some(&mut payload2), &dest_dir, &options)
            .expect("second smart materialization");
        assert_eq!(receipt2.bytes_written, 0);
        assert!(receipt2.skipped_identical);

        let meta2 = fs::metadata(&target_path).unwrap();
        assert_eq!(meta2.permissions().mode() & 0o7777, 0o644);
        assert_eq!(meta2.mtime(), 1_700_050_000);

        // Independent verification of the in-place updated entity
        verify_materialized_entity(&target_path, &entity, true)
            .expect("verification of smart-updated entity");
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_materialize_entity_force_overwrite() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dest_root = temp_dir.path().join("dest");
        fs::create_dir_all(&dest_root).unwrap();

        let payload_bytes = b"Payload for force overwrite test";
        let size = u64::try_from(payload_bytes.len()).unwrap();
        let mut hasher = Sha256Stream::new();
        hasher.update(payload_bytes);
        let sha256 = hasher.finalize();

        let rel_path = PathBuf::from("forced.bin");
        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(rel_path.clone()),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata {
                native: None,
                mode: Some(0o644),
                uid: Some(nix::unistd::getuid().as_raw()),
                gid: Some(nix::unistd::getgid().as_raw()),
                timestamps: Some(FileTimestamps {
                    atime_sec: 1_700_000_000,
                    atime_nsec: 0,
                    mtime_sec: 1_700_000_000,
                    mtime_nsec: 0,
                    ctime_sec: 1_700_000_000,
                    ctime_nsec: 0,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: None,
                }),
                flags: Some(Vec::new()),
                platform_raw_flags: None,
                read_time: None,
                filesystem_type: None,
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size,
                sha256,
                is_sparse: false,
                extents: vec![Extent::Data {
                    offset: 0,
                    length: size,
                }],
            },
            streams: Vec::new(),
        };

        let dest_dir = SandboxableDir::open(&dest_root).unwrap();
        let mut p1 = MemoryPayloadSource::new(payload_bytes.to_vec()).unwrap();
        let r1 = entity
            .materialize(
                Some(&mut p1),
                &dest_dir,
                &MaterializeOptions::default(),
            )
            .expect("initial write");
        assert_eq!(r1.bytes_written, size);
        assert!(!r1.skipped_identical);

        // Overwrite with force_overwrite = true
        let mut forced_options = MaterializeOptions::default();
        forced_options.force_overwrite = true;
        forced_options.existing_entry_policy = ExistingEntryPolicy::Replace;

        let mut p2 = MemoryPayloadSource::new(payload_bytes.to_vec()).unwrap();
        let r2 = entity
            .materialize(Some(&mut p2), &dest_dir, &forced_options)
            .expect("forced rewrite");
        assert_eq!(r2.bytes_written, size);
        assert!(!r2.skipped_identical);
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_materialize_entity_payload_mismatch_rewrites_atomic() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dest_root = temp_dir.path().join("dest");
        fs::create_dir_all(&dest_root).unwrap();

        let rel_path = PathBuf::from("mismatch.txt");
        let dest_file = dest_root.join(&rel_path);
        // Pre-create destination with different content of the same length
        fs::write(&dest_file, b"Old contentAAAA").unwrap();

        let new_bytes = b"New contentBBBB";
        let size = u64::try_from(new_bytes.len()).unwrap();
        let mut hasher = Sha256Stream::new();
        hasher.update(new_bytes);
        let sha256 = hasher.finalize();

        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(rel_path.clone()),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata {
                native: None,
                mode: Some(0o644),
                uid: Some(nix::unistd::getuid().as_raw()),
                gid: Some(nix::unistd::getgid().as_raw()),
                timestamps: Some(FileTimestamps {
                    atime_sec: 1_700_000_000,
                    atime_nsec: 0,
                    mtime_sec: 1_700_000_000,
                    mtime_nsec: 0,
                    ctime_sec: 1_700_000_000,
                    ctime_nsec: 0,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: None,
                }),
                flags: Some(Vec::new()),
                platform_raw_flags: None,
                read_time: None,
                filesystem_type: None,
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size,
                sha256,
                is_sparse: false,
                extents: vec![Extent::Data {
                    offset: 0,
                    length: size,
                }],
            },
            streams: Vec::new(),
        };

        let dest_dir = SandboxableDir::open(&dest_root).unwrap();
        let mut payload = MemoryPayloadSource::new(new_bytes.to_vec()).unwrap();
        let receipt = entity
            .materialize(
                Some(&mut payload),
                &dest_dir,
                &MaterializeOptions {
                    existing_entry_policy: ExistingEntryPolicy::Replace,
                    ..Default::default()
                },
            )
            .expect("materialize on mismatch");

        assert_eq!(receipt.bytes_written, size);
        assert!(!receipt.skipped_identical);
        assert_eq!(fs::read(&dest_file).unwrap(), new_bytes);
    }
}
