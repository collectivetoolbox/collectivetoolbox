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

//! Atomic regular-file materialization, sparse hole allocation/deallocation, and companion stream publication.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Coordinates regular-file fast-path update, AppleSingle delegation, sparse extents, and atomic publication"
)]
pub(super) fn materialize_regular_entity(
    entity: &FileEntity,
    size: u64,
    expected_sha256: &[u8; 32],
    is_sparse: bool,
    extents: &[Extent],
    payload: Option<&mut dyn PayloadSource>,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    stream_source: &dyn crate::streams::AttachedStreamSource,
    parent_dir_fd: &crate::sandboxable_dir::DirHandle,
    file_name: &Path,
    dest_path: &Path,
    relative_path: &Path,
    orig_relative_path: &Path,
    max_leaf_bytes: usize,
    path_warnings: Vec<String>,
) -> Result<MaterializeReceipt> {
    let mut file_name = file_name.to_path_buf();
    let mut dest_path = dest_path.to_path_buf();
    let size = &size;
    let is_sparse = &is_sparse;
            if options.existing_entry_policy == ExistingEntryPolicy::Replace
                && !options.force_overwrite
            {
                if let Some(mut receipt) = try_update_existing_regular_entity(
                    &dest_path,
                    dest_dir,
                    entity,
                    *size,
                    expected_sha256,
                    *is_sparse,
                    options,
                    stream_source,
                )? {
                    receipt.warnings.splice(0..0, path_warnings);
                    return Ok(receipt);
                }
            }

            let is_apple_single = options.apple_write_mode
                == AppleWriteMode::ForceAppleSingle
                || (options.apple_write_mode
                    == AppleWriteMode::MaybeAppleSingle
                    && (!entity.streams.is_empty()
                        // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
                        || entity.metadata.apple.as_ref().is_some_and(|a| !a.is_empty())));

            if is_apple_single {
                return super::regular_apple_single::materialize_apple_single_regular_entity(
                    entity,
                    *size,
                    expected_sha256,
                    payload,
                    dest_dir,
                    options,
                    stream_source,
                    parent_dir_fd,
                    &file_name,
                    &dest_path,
                    path_warnings,
                );
            }
            let Some(source) = payload else {
                anyhow::bail!(
                    "PayloadSource required to materialize regular file: {}",
                    dest_path.display()
                );
            };
            let payload_noatime = source.opened_with_noatime();

            let pid = std::process::id();
            let nanos = match std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
            {
                Ok(dur) => dur.subsec_nanos(),
                Err(_) => 0,
            };
            let seq =
                ATOMIC_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let temp_name = format!(".csc-tmp.{pid}.{nanos}.{seq}");

            // Reason for fallback: absent file mode for regular temp file defaults to standard 0o644 permissions
            let mode = entity.metadata.mode.unwrap_or(0o644);
            let mut temp_file = dest_dir.create_temp_file(
                &parent_dir_fd.as_fd(),
                &temp_name,
                mode,
            )?;

            // RAII guard unlinking temp_file if an error occurs before commit_atomic_file
            let mut cleanup_guard = TempFileCleanupGuard {
                parent_fd: parent_dir_fd.as_fd(),
                temp_name: temp_name.clone(),
                active: true,
            };

            let mut hasher = Sha256Stream::new();
            let initial_size = *size;

            let mut can_use_sparse =
                *is_sparse || extents.iter().any(Extent::is_hole);
            let mut sparse_warnings = Vec::new();
            if can_use_sparse {
                let mut extent_end = 0_u64;
                for extent in extents {
                    let (offset, length) = match extent {
                        Extent::Data { offset, length }
                        | Extent::Hole { offset, length } => (*offset, *length),
                    };
                    if offset != extent_end || length == 0 {
                        can_use_sparse = false;
                        break;
                    }
                    if let Some(next_end) = offset.checked_add(length) {
                        extent_end = next_end;
                        if extent_end > initial_size {
                            can_use_sparse = false;
                            break;
                        }
                    } else {
                        can_use_sparse = false;
                        break;
                    }
                }
                if extent_end != initial_size {
                    can_use_sparse = false;
                }
                if !can_use_sparse {
                    if options.strict_lossless {
                        anyhow::bail!(
                            "Invalid sparse extents layout for {}: extents do not strictly cover initial size {} (extent end: {})",
                            dest_path.display(),
                            initial_size,
                            extent_end
                        );
                    }
                    let warning = format!(
                        "Sparse extents layout does not strictly cover payload for {}; falling back to linear stream copying without preserving sparse layout",
                        dest_path.display()
                    );
                    warn_fmt!("Caveat: {warning}");
                    sparse_warnings.push(warning);
                }
            }

            #[cfg(windows)]
            if can_use_sparse {
                use std::os::windows::fs::MetadataExt;
                use std::os::windows::io::AsRawHandle;
                use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SPARSE_FILE;
                use windows_sys::Win32::System::IO::DeviceIoControl;
                use windows_sys::Win32::System::Ioctl::FSCTL_SET_SPARSE;

                let mut returned = 0_u32;
                // SAFETY: temp_file is a valid live file handle
                #[expect(
                    unsafe_code,
                    reason = "DeviceIoControl requires Win32 FFI with a live file handle and synchronous output storage"
                )]
                let ret = unsafe {
                    DeviceIoControl(
                        temp_file.as_raw_handle(),
                        FSCTL_SET_SPARSE,
                        std::ptr::null(),
                        0,
                        std::ptr::null_mut(),
                        0,
                        &mut returned,
                        std::ptr::null_mut(),
                    )
                };
                let has_sparse_attr = temp_file
                    .metadata()
                    .context("Failed to query destination sparse attributes")?
                    .file_attributes()
                    & FILE_ATTRIBUTE_SPARSE_FILE
                    != 0;
                if ret == 0 || !has_sparse_attr {
                    if options.strict_lossless {
                        anyhow::bail!(
                            "Destination filesystem does not support sparse files for {}",
                            dest_path.display()
                        );
                    }
                    let msg = format!(
                        "Destination filesystem did not retain sparse support for {}",
                        dest_path.display()
                    );
                    warn_fmt!("Caveat: {msg}");
                    sparse_warnings.push(msg);
                    can_use_sparse = false;
                }
            }

            if can_use_sparse {
                for extent in extents {
                    match extent {
                        Extent::Data { offset, length } => {
                            source.seek(SeekFrom::Start(*offset))?;
                            temp_file.seek(SeekFrom::Start(*offset))?;

                            let mut remaining = *length;
                            let mut buf = vec![0_u8; 64 * 1024];
                            while remaining > 0 {
                                let to_read = usize::try_from(remaining.min(64 * 1024))
                                    .context("Failed to convert buffer slice length to usize")?;
                                let buf_slice = buf
                                    .get_mut(..to_read)
                                    .context("Buffer slice index out of bounds for read")?;
                                let n = source.read(buf_slice)?;
                                anyhow::ensure!(
                                    n != 0,
                                    "Unexpected EOF in sparse payload for {}",
                                    dest_path.display()
                                );
                                let write_slice = buf
                                    .get(..n)
                                    .context("Buffer slice index out of bounds for write")?;
                                temp_file.write_all(write_slice)?;
                                hasher.update(write_slice);
                                let n_u64 = u64::try_from(n).context(
                                    "Failed to convert read bytes count to u64",
                                )?;
                                remaining = remaining.saturating_sub(n_u64);
                            }
                        }
                        Extent::Hole { length, .. } => {
                            let zero_buf = [0_u8; 8 * 1024];
                            let mut remaining = *length;
                            while remaining > 0 {
                                let chunk = usize::try_from(remaining.min(8 * 1024))
                                    .context("Failed to convert hole chunk size to usize")?;
                                let zero_slice =
                                    zero_buf.get(..chunk).context(
                                        "Zero buffer slice index out of bounds",
                                    )?;
                                hasher.update(zero_slice);
                                let chunk_u64 = u64::try_from(chunk).context(
                                    "Failed to convert hole chunk size to u64",
                                )?;
                                remaining = remaining.saturating_sub(chunk_u64);
                            }
                        }
                    }
                }

                #[cfg(windows)]
                {
                    use std::os::windows::io::AsRawHandle;
                    use windows_sys::Win32::System::IO::DeviceIoControl;
                    use windows_sys::Win32::System::Ioctl::{
                        FILE_ZERO_DATA_INFORMATION, FSCTL_SET_ZERO_DATA,
                    };

                    // Crucial NTFS invariant: flush buffered writes before punching holes,
                    // otherwise deferred dirty cache page writeback on handle close or
                    // sync will reallocate the zeroed extent.
                    temp_file.sync_all()?;

                    for extent in extents {
                        if let Extent::Hole { offset, length } = extent {
                            let start = i64::try_from(*offset)
                                .context("Hole offset out of range for i64")?;
                            let end_u64 = offset
                                .checked_add(*length)
                                .context("Hole end offset overflow")?;
                            let end = i64::try_from(end_u64).context(
                                "Hole end offset out of range for i64",
                            )?;
                            let zero_info = FILE_ZERO_DATA_INFORMATION {
                                FileOffset: start,
                                BeyondFinalZero: end,
                            };
                            let mut returned = 0_u32;
                            // SAFETY: temp_file is a live handle; zero_info is a stack-allocated struct.
                            #[expect(
                                unsafe_code,
                                reason = "DeviceIoControl requires Win32 FFI with live synchronous input and output buffers"
                            )]
                            let ok = unsafe {
                                DeviceIoControl(
                                    temp_file.as_raw_handle(),
                                    FSCTL_SET_ZERO_DATA,
                                    (&raw const zero_info).cast(),
                                    u32::try_from(std::mem::size_of_val(
                                        &zero_info,
                                    ))?,
                                    std::ptr::null_mut(),
                                    0,
                                    &mut returned,
                                    std::ptr::null_mut(),
                                )
                            };
                            if ok == 0 {
                                let err = std::io::Error::last_os_error();
                                if options.strict_lossless {
                                    return Err(err).context("Failed to punch sparse hole on Windows");
                                }
                                let msg = format!(
                                    "Failed to punch sparse hole at offset {offset}: {err}"
                                );
                                warn_fmt!("Caveat: {msg}");
                                sparse_warnings.push(msg);
                            } else if *length < 65_536 {
                                let msg = format!(
                                    "Windows NTFS sparse files allocate at 64KB granularity; sub-64KB hole at offset {offset} (length {length}) cannot be physically deallocated on restoration"
                                );
                                warn_fmt!("Caveat: {msg}");
                                sparse_warnings.push(msg);
                            }
                        }
                    }
                }

                temp_file.set_len(initial_size)?;

                #[cfg(unix)]
                if extents.iter().any(Extent::is_hole) {
                    // Flush buffered writes so delayed-allocation filesystems materialize
                    // hole/data boundaries before querying SEEK_DATA/SEEK_HOLE.
                    temp_file.sync_data()?;
                    let temp_meta = temp_file.metadata()?;
                    let fs_info = crate::filesystem::query_filesystem_info(
                        dest_dir.root_path(),
                        &temp_meta,
                    );
                    let actual_extents = match crate::payload::get_file_extents(
                        &temp_file,
                        initial_size,
                    ) {
                        Ok(actual) => Some(actual),
                        Err(err)
                            if crate::payload::is_unsupported_extent_query_error(
                                &err,
                            ) =>
                        {
                            None
                        }
                        Err(err) => return Err(err),
                    };
                    if let Some(actual_extents) = actual_extents {
                        let missing_holes = crate::payload::missing_exact_holes(
                            extents,
                            &actual_extents,
                        );
                        if !missing_holes.is_empty() {
                            use std::os::unix::fs::MetadataExt;
                            let min_granularity = temp_meta.blksize().max(4096);
                            let unpreserved_alignable =
                                crate::payload::has_unpreserved_alignable_holes(
                                    extents,
                                    &actual_extents,
                                    min_granularity,
                                );
                            if options.strict_lossless {
                                anyhow::bail!(
                                    "Destination filesystem did not preserve exact sparse hole extents for {} (SparseHoleMismatch: missing {} hole range(s))",
                                    dest_path.display(),
                                    missing_holes.len()
                                );
                            }
                            let msg = if unpreserved_alignable
                                && fs_info.supports_sparse() != Some(true)
                            {
                                format!(
                                    "Destination filesystem did not retain sparse support for {}",
                                    dest_path.display()
                                )
                            } else {
                                format!(
                                    "Destination filesystem block granularity ({min_granularity} bytes) could not deallocate {} sub-block or unaligned sparse hole range(s) for {}",
                                    missing_holes.len(),
                                    dest_path.display()
                                )
                            };
                            warn_fmt!("Caveat: {msg}");
                            sparse_warnings.push(msg);
                            if !actual_extents.iter().any(Extent::is_hole) {
                                can_use_sparse = false;
                            }
                        }
                    } else if fs_info.supports_sparse() != Some(true) {
                        if options.strict_lossless {
                            anyhow::bail!(
                                "Destination filesystem does not support sparse files for {}",
                                dest_path.display()
                            );
                        }
                        let msg = format!(
                            "Destination filesystem did not retain sparse support for {}",
                            dest_path.display()
                        );
                        warn_fmt!("Caveat: {msg}");
                        sparse_warnings.push(msg);
                        can_use_sparse = false;
                    }
                }
            } else {
                source.seek(SeekFrom::Start(0))?;
                let mut buf = vec![0_u8; 64 * 1024];
                let mut written = 0_u64;
                loop {
                    let n = source.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    written = written
                        .checked_add(u64::try_from(n)?)
                        .context("Payload size overflow")?;
                    anyhow::ensure!(
                        written <= initial_size,
                        "Payload grew during copy of {}",
                        dest_path.display()
                    );
                    let slice = buf.get(..n).context(
                        "Buffer slice index out of bounds for write",
                    )?;
                    temp_file.write_all(slice)?;
                    hasher.update(slice);
                }
                anyhow::ensure!(
                    written == initial_size,
                    "Unexpected EOF in payload for {}",
                    dest_path.display()
                );
            }

            let source_warnings = source.finish()?;
            anyhow::ensure!(
                !options.strict_lossless
                    || source_warnings.iter().all(|w| {
                        !options.check_ctime
                        && crate::payload::is_unix_ctime_restore_limit_warning(
                            w,
                        )
                    }),
                "Payload source fidelity failed for {}: {:?}",
                dest_path.display(),
                source_warnings
            );
            let computed_sha256 = hasher.finalize();
            let is_sentinel = *expected_sha256 == [0_u8; 32];
            if !is_sentinel && computed_sha256 != *expected_sha256 {
                anyhow::bail!(
                    "Payload SHA-256 verification failed during write for {}: expected {:02x?}, got {:02x?}",
                    dest_path.display(),
                    expected_sha256,
                    computed_sha256
                );
            }

            let parent_dir = match dest_path.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
                _ => PathBuf::from("."),
            };
            let temp_path = parent_dir.join(&temp_name);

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
                    let streams_res =
                        crate::streams::write_streams_from_source_with_warnings(
                            &temp_path,
                            Some(&dest_path),
                            &entity.streams,
                            false,
                            stream_source,
                        );
                    match streams_res {
                        Ok(w) => {
                            stream_warnings.extend(w);
                            if has_apple_meta {
                                write_companion = true;
                            }
                        }
                        Err(err) => {
                            warn_fmt!(
                                "Native stream write failed on {}; falling back to AppleDouble companion: {err:#}",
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
                            "Cannot preserve Apple metadata for {} with Windows ADS companions",
                            dest_path.display()
                        );
                    }
                }
                AppleWriteMode::MaybeWindowsAds => {
                    let streams_res =
                        crate::streams::write_streams_from_source_with_warnings(
                            &temp_path,
                            Some(&dest_path),
                            &entity.streams,
                            true,
                            stream_source,
                        );
                    match streams_res {
                        Ok(w) => {
                            stream_warnings.extend(w);
                        }
                        Err(err) => {
                            warn_fmt!(
                                "Native stream write failed on {}; falling back to Windows ADS companions: {err:#}",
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
                            "Cannot preserve Apple metadata for {} with Windows ADS companions",
                            dest_path.display()
                        );
                    }
                }
                _ => {
                    stream_warnings.extend(crate::streams::write_streams_from_source_with_warnings(
                        &temp_path,
                        Some(&dest_path),
                        &entity.streams,
                        options.strict_lossless,
                        stream_source,
                    )?);
                    // Reason for fallback: absent AppleMetadata defaults to false (no metadata to preserve)
                    if options.strict_lossless
                        && entity
                            .metadata
                            .apple
                            .as_ref()
                            .is_some_and(|a| !a.is_empty())
                    {
                        anyhow::bail!(
                            "Cannot preserve Apple metadata for {} natively without AppleDouble or AppleSingle",
                            dest_path.display()
                        );
                    }
                }
            }

            let prebuilt_apple_double = if write_companion {
                if let Some(style) = options.apple_write_mode.double_style() {
                    if let Some(companion) = apple_double_companion_path(
                        entity, &dest_path, dest_dir, style,
                    )? {
                        if options.existing_entry_policy
                            == ExistingEntryPolicy::Refuse
                        {
                            match std::fs::symlink_metadata(&companion) {
                                Ok(_) => bail!("AppleDouble companion already exists; explicit overwrite permission required: {}", companion.display()),
                                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {},
                                Err(error) => return Err(error).context("Cannot inspect AppleDouble companion destination"),
                            }
                        }
                        Some((
                            style,
                            serialize_apple_double_for_entity_with_stream_source(
                                entity,
                                stream_source,
                            )?,
                        ))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };
            if write_windows_ads
                && options.existing_entry_policy == ExistingEntryPolicy::Refuse
            {
                for planned in plan_windows_ads_companions(
                    entity,
                    &dest_path,
                    dest_dir,
                    options.strict_lossless,
                )? {
                    if options.strict_lossless || planned.adaptation.is_none() {
                        match std::fs::symlink_metadata(&planned.companion_path) {
                            Ok(_) => bail!(
                                "Windows ADS companion already exists; explicit overwrite permission required: {}",
                                planned.companion_path.display()
                            ),
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                            Err(error) => return Err(error).context("Cannot inspect Windows ADS companion destination"),
                        }
                    }
                }
            }

            // Sync and close the writable handle before applying metadata; on
            // Windows and legacy Darwin 1.2 HFS+, flushing or closing a writable
            // handle after setting timestamps resets `mtime` to `now`.
            temp_file.sync_all()?;
            drop(temp_file);
            #[cfg(windows)]
            let temp_file = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&temp_path)?;
            let mut warnings = path_warnings;
            warnings.extend(stream_warnings);
            warnings.extend(apply_entity_metadata(
                &temp_path,
                Some(&dest_path),
                &entity.metadata,
                false,
                false,
                options.strict_lossless,
                options.check_birthtime,
            )?);
            warnings.extend(sparse_warnings);
            warnings.extend(source_warnings);

            let audited_entity = if options.strict_lossless {
                let mut expected = entity.clone();
                if let FileEntityKind::Regular {
                    sha256, is_sparse, ..
                } = &mut expected.kind
                {
                    *sha256 = computed_sha256;
                    if !can_use_sparse {
                        *is_sparse = false;
                    }
                }
                let audit_options = EntityAuditOptions {
                    ignore_flags: true,
                    ignore_atime: !payload_noatime,
                    check_birthtime: options.check_birthtime,
                    ignore_xattrs: write_companion || write_windows_ads,
                    ..EntityAuditOptions::default()
                };
                let (differences, _) = audit_entity_detailed(
                    &temp_path,
                    &expected,
                    &audit_options,
                )?;
                anyhow::ensure!(
                    differences.is_empty(),
                    "Staged file failed fidelity verification for {}: {:?}",
                    dest_path.display(),
                    differences
                );
                Some(expected)
            } else {
                None
            };

            // Sync temp file metadata and parent directory
            #[cfg(windows)]
            {
                temp_file.sync_all()?;
                drop(temp_file);
            }
            // Best-effort metadata flush: POSIX permits `fsync` on `O_RDONLY`
            // descriptors (or `0o000` mode files) to fail, while payload data
            // was already durably synced via `temp_file.sync_all()?` above.
            #[cfg(not(windows))]
            if let Ok(ro_file) = std::fs::File::open(&temp_path) {
                let _ = ro_file.sync_all();
            }

            #[cfg(unix)]
            sync_parent_dir_best_effort(&parent_dir_fd, &parent_dir);

            // Atomic rename inside parent directory
            if let Err(err) = dest_dir.commit_atomic_file(
                &parent_dir_fd.as_fd(),
                &temp_name,
                &file_name,
                options.existing_entry_policy,
            ) {
                if !options.strict_lossless && is_filename_rejection_error(&err)
                {
                    if let Some(orig_name) = file_name.file_name() {
                        let (mut adapted_name, reason) =
                            crate::clean_name::adapt_component_with_max_bytes(
                                orig_name,
                                true,
                                max_leaf_bytes,
                            );
                        if adapted_name == orig_name {
                            return Err(err);
                        } else {
                            if options.existing_entry_policy
                                == ExistingEntryPolicy::Refuse
                                && std::fs::symlink_metadata(
                                    parent_dir.join(&adapted_name),
                                )
                                .is_ok()
                            {
                                let base_str = adapted_name.to_string_lossy();
                                let mut collision_idx = 1_usize;
                                loop {
                                    let disambig = crate::clean_name::disambiguate_cleaned_name(
                                        &base_str,
                                        orig_name.as_encoded_bytes(),
                                        collision_idx,
                                        max_leaf_bytes,
                                    );
                                    let cand_os =
                                        std::ffi::OsString::from(&disambig);
                                    if std::fs::symlink_metadata(
                                        parent_dir.join(&cand_os),
                                    )
                                    .is_err()
                                    {
                                        adapted_name = cand_os;
                                        break;
                                    }
                                    collision_idx =
                                        collision_idx.saturating_add(1);
                                }
                            }
                            let new_rel = match relative_path.parent() {
                                Some(p) if !p.as_os_str().is_empty() => {
                                    p.join(&adapted_name)
                                }
                                _ => PathBuf::from(&adapted_name),
                            };
                            let msg = format!(
                                "Adapted destination path {:?} -> {:?} (best-effort: {})",
                                orig_relative_path.display(),
                                new_rel.display(),
                                reason.as_deref().unwrap_or(
                                    "rejected by destination filesystem"
                                ) // Reason for fallback: default description when filesystem rejects component
                            );
                            warn_fmt!("{msg}");
                            warnings.push(msg);
                            file_name = PathBuf::from(&adapted_name);
                            dest_path = parent_dir.join(&adapted_name);
                            dest_dir.commit_atomic_file(
                                &parent_dir_fd.as_fd(),
                                &temp_name,
                                &file_name,
                                options.existing_entry_policy,
                            )?;
                        }
                    } else {
                        return Err(err);
                    }
                } else {
                    return Err(err);
                }
            }
            cleanup_guard.active = false;

            #[cfg(windows)]
            apply_windows_birthtime(&dest_path, &entity.metadata)?;

            if let Some((style, ref apple_double_bytes)) = prebuilt_apple_double
            {
                write_apple_double_companion_bytes(
                    entity,
                    &dest_path,
                    dest_dir,
                    style,
                    options.existing_entry_policy,
                    apple_double_bytes,
                )?;
            }
            let mut stream_adaptations = Vec::new();
            if write_windows_ads {
                let (_paths, adapts, ads_warnings) =
                    write_windows_ads_companions_with_warnings(
                        entity,
                        &dest_path,
                        dest_dir,
                        options.existing_entry_policy,
                        options.strict_lossless,
                        stream_source,
                    )?;
                stream_adaptations = adapts;
                warnings.extend(ads_warnings);
            }

            #[cfg(unix)]
            sync_parent_dir_best_effort(&parent_dir_fd, &parent_dir);

            // Deferred immutability: apply flags after publication, before restoring Windows change time.
            let has_flags = entity.metadata.flags.is_some()
                || entity.metadata.platform_raw_flags.is_some();
            if has_flags {
                let flags_slice =
                    entity.metadata.flags.as_deref().unwrap_or(&[]); // Reason for fallback: absent flags metadata defaults to empty slice
                let source_os = entity
                    .metadata
                    .environment
                    .as_ref()
                    .map_or(OsFamily::CURRENT, |env| env.os_family());
                apply_file_flags_with_source(
                    &dest_path,
                    flags_slice,
                    entity.metadata.platform_raw_flags.as_ref(),
                    source_os,
                    options.strict_lossless,
                )?;
            }
            #[cfg(windows)]
            warnings.extend(apply_windows_change_time(
                &dest_path,
                &entity.metadata,
                options.strict_lossless,
                options.check_ctime,
            )?);
            warnings.extend(crate::metadata::check_metadata_replication(
                &dest_path,
                &entity.metadata,
                options.strict_lossless,
                false,
                options.check_birthtime,
            )?);
            if write_companion
                || write_windows_ads
                || options.check_atime
                || options.check_ctime
                || options.check_birthtime
            {
                if let Some(expected) = audited_entity.as_ref() {
                    crate::verifier::verify_materialized_entity_ext(
                        &dest_path,
                        expected,
                        true,
                        options.check_atime,
                        options.check_ctime,
                        options.check_birthtime,
                    )?;
                }
            }

            Ok(MaterializeReceipt {
                destination_path: dest_path,
                bytes_written: initial_size,
                sha256: Some(computed_sha256),
                skipped_identical: false,
                warnings,
                stream_adaptations,
            })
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
    use crate::materializer;
    use crate::metadata::FileTimestamps;
    use crate::payload::{DiskPayloadSource, MemoryPayloadSource};
    use crate::verifier::verify_materialized_entity;
    use std::fs;

    #[crate::ctb_test]
    fn test_file_backed_stream_is_written_before_publication() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("stream-source");
        let bytes = vec![0x5a_u8; 128];
        std::fs::write(&source, &bytes)?;
        let mut entity = FileEntity::from_vec(b"primary".to_vec());
        entity.identity.relative_path = Some("destination".into());
        entity
            .streams
            .push(crate::streams::AttachedStream::from_file(
                Some(crate::streams::StreamName::from_str("user.lazy")),
                crate::streams::StreamKind::ExtendedAttribute,
                &source,
            )?);
        let sandbox = SandboxableDir::open(temporary.path())?;
        let options = MaterializeOptions::default();
        let companion_options = MaterializeOptions {
            apple_write_mode: AppleWriteMode::ForceAppleDouble(
                crate::apple_double::AppleDoubleStyle::Alongside,
            ),
            ..options.clone()
        };
        let single_options = MaterializeOptions {
            apple_write_mode: AppleWriteMode::ForceAppleSingle,
            ..options.clone()
        };

        // 1. Native materialization of nonresident file-backed stream succeeds
        let mut payload = crate::MemoryPayloadSource::new(b"primary".to_vec())?;
        let native_published = match materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &options,
        ) {
            Ok(_) => {
                let restored = read_and_hash_streams(
                    &temporary.path().join("destination"),
                )?;
                assert_eq!(restored.len(), 1);
                assert_eq!(
                    restored
                        .first()
                        .context("Missing restored stream")?
                        .entity
                        .kind,
                    entity
                        .streams
                        .first()
                        .context("Missing expected stream")?
                        .entity
                        .kind
                );
                true
            }
            Err(err) => {
                #[cfg(windows)]
                {
                    assert!(
                        ctb_io_environment::is_wine(),
                        "Unexpected native stream materialization failure on Windows: {err:#}"
                    );
                    assert!(
                        format!("{err:#}")
                            .contains("Windows alternate data stream"),
                        "{err:#}"
                    );
                    assert!(
                        !temporary.path().join("destination").try_exists()?
                    );
                    false
                }
                #[cfg(not(windows))]
                {
                    if crate::streams::tests::is_pre_darwin8_without_named_xattrs()
                        && format!("{err:#}").contains("Operation not supported")
                    {
                        assert!(
                            !temporary.path().join("destination").try_exists()?
                        );
                        false
                    } else {
                        return Err(err);
                    }
                }
            }
        };

        // 2. AppleDouble materialization of nonresident file-backed stream succeeds
        entity.identity.relative_path = Some("destination-double".into());
        let mut payload = crate::MemoryPayloadSource::new(b"primary".to_vec())?;
        materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &companion_options,
        )?;
        assert!(temporary.path().join("destination-double").is_file());
        assert!(temporary.path().join("._destination-double").is_file());
        let parsed_double = crate::apple_double::read_apple_single_double(
            &std::fs::read(temporary.path().join("._destination-double"))?,
        )?;
        assert_eq!(parsed_double.extended_attributes.len(), 1);
        assert_eq!(parsed_double.extended_attributes[0].name, "user.lazy");
        assert_eq!(parsed_double.extended_attributes[0].data, bytes);

        // 3. AppleSingle materialization of nonresident file-backed stream succeeds
        entity.identity.relative_path = Some("destination-single".into());
        let mut payload = crate::MemoryPayloadSource::new(b"primary".to_vec())?;
        materialize_entity(
            &entity,
            Some(&mut payload),
            &sandbox,
            &single_options,
        )?;
        let parsed_single = crate::apple_double::read_apple_single_double(
            &std::fs::read(temporary.path().join("destination-single"))?,
        )?;
        assert_eq!(parsed_single.data_fork.as_deref(), Some(&b"primary"[..]));
        assert_eq!(parsed_single.extended_attributes.len(), 1);
        assert_eq!(parsed_single.extended_attributes[0].name, "user.lazy");
        assert_eq!(parsed_single.extended_attributes[0].data, bytes);

        // 4. Modification of file-backed stream after capture rejects publication in all modes
        std::fs::write(&source, b"changed after capture")?;
        for (rel_name, mode_opts) in [
            ("must-not-publish", &options),
            ("must-not-publish-double", &companion_options),
            ("must-not-publish-single", &single_options),
        ] {
            entity.identity.relative_path = Some(rel_name.into());
            let mut payload =
                crate::MemoryPayloadSource::new(b"primary".to_vec())?;
            materialize_entity(
                &entity,
                Some(&mut payload),
                &sandbox,
                mode_opts,
            )
            .unwrap_err();
            assert!(!temporary.path().join(rel_name).try_exists()?);
            assert!(
                !temporary
                    .path()
                    .join("._".to_string() + rel_name)
                    .try_exists()?
            );
        }
        assert_eq!(
            std::fs::read_dir(temporary.path())?.count(),
            if native_published { 5 } else { 4 }
        );
        Ok(())
    }


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_materialize_and_verify_regular_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dest_root = temp_dir.path().join("dest_root");
        fs::create_dir_all(&dest_root).unwrap();

        let payload_bytes =
            b"Testing robust file abstraction pipeline with SHA-256";
        let mut hasher = Sha256Stream::new();
        hasher.update(payload_bytes);
        let sha256 = hasher.finalize();
        let size = u64::try_from(payload_bytes.len()).unwrap();

        let rel_path = PathBuf::from("nested/test_file.bin");
        let baseline_file =
            tempfile::NamedTempFile::new_in(&dest_root).unwrap();
        fs::write(baseline_file.path(), payload_bytes).unwrap();
        let (flags, platform_raw_flags) =
            crate::sys_flags::query_file_flags(baseline_file.path(), false)
                .unwrap();
        baseline_file.close().unwrap();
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
                flags: Some(flags),
                platform_raw_flags,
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
        let options = MaterializeOptions::default();

        let dest_dir = SandboxableDir::open(&dest_root).unwrap();
        let receipt = materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_dir,
            &options,
        )
        .expect("materialize regular file");

        assert_eq!(receipt.bytes_written, size);
        assert_eq!(receipt.sha256, Some(sha256));

        // Independent verify pass
        let target_path = dest_root.join(&rel_path);
        verify_materialized_entity(&target_path, &entity, true)
            .expect("independent verification of materialized entity");

        for (is_sparse, extents, bytes) in [
            (false, Vec::new(), payload_bytes[..4].to_vec()),
            (false, Vec::new(), vec![1_u8; payload_bytes.len() + 1]),
            (
                true,
                vec![Extent::Data {
                    offset: 0,
                    length: size,
                }],
                payload_bytes[..4].to_vec(),
            ),
            (
                true,
                vec![Extent::Hole {
                    offset: 1,
                    length: size,
                }],
                payload_bytes.to_vec(),
            ),
            (true, Vec::new(), payload_bytes.to_vec()),
        ] {
            let mut invalid_entity = entity.clone();
            invalid_entity.kind = FileEntityKind::Regular {
                size,
                sha256: [0_u8; 32],
                is_sparse,
                extents,
            };
            let mut invalid_payload = MemoryPayloadSource::new(bytes).unwrap();
            materialize_entity(
                &invalid_entity,
                Some(&mut invalid_payload),
                &dest_dir,
                &options,
            )
            .unwrap_err();
            assert_eq!(fs::read(&target_path).unwrap(), payload_bytes);
            assert_eq!(
                fs::read_dir(target_path.parent().unwrap()).unwrap().count(),
                1
            );
        }
    }


    #[crate::ctb_test]
    fn test_materialize_entity_sparse_extent_fallback() {
        let temp = tempfile::tempdir().unwrap();
        let src_path = temp.path().join("sparse_src.bin");
        let dest_path = temp.path().join("sparse_dest.bin");

        // Create a 100-byte test file
        let mut data = vec![0_u8; 100];
        for (i, byte) in data.iter_mut().enumerate() {
            // Safe truncated u8 value for test pattern
            *byte = u8::try_from(i % 251).unwrap_or(0);
        }
        std::fs::write(&src_path, &data).unwrap();

        let mut entity = FileEntity::from_filesystem(&src_path, None).unwrap();
        // Artificially corrupt extent map so it fails validation (claims file is sparse, but extents total only 50 bytes)
        if let FileEntityKind::Regular {
            ref mut is_sparse,
            ref mut extents,
            ..
        } = entity.kind
        {
            *is_sparse = true;
            *extents = vec![
                Extent::Data {
                    offset: 0,
                    length: 30,
                },
                Extent::Hole {
                    offset: 30,
                    length: 20,
                },
            ];
        }
        entity.identity.relative_path = Some(PathBuf::from("sparse_dest.bin"));

        let mut payload = DiskPayloadSource::open(&src_path).unwrap();
        let options = MaterializeOptions {
            dry_run: false,
            strict_lossless: false,
            symlink_policy: SymlinkValidationPolicy::PreserveVerbatim,
            path_policy: PathTraversalPolicy::StrictSandboxed,
            copy_specials: false,
            force_overwrite: true,
            existing_entry_policy: ExistingEntryPolicy::Replace,
            apple_write_mode: crate::apple_double::AppleWriteMode::NativeOnly,
            apple_single_write_extension:
                crate::apple_double::AppleSingleExtension::WithoutExtension,
            ..Default::default()
        };

        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        // Materialization should fall back to linear copy and succeed completely without failing
        let mut strict_payload = DiskPayloadSource::open(&src_path).unwrap();
        materializer::materialize_entity(
            &entity,
            Some(&mut strict_payload),
            &dest_dir,
            &MaterializeOptions::default(),
        )
        .unwrap_err();
        assert!(!dest_path.exists());
        materializer::materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_dir,
            &options,
        )
        .unwrap();

        let read_back = std::fs::read(&dest_path).unwrap();
        assert_eq!(read_back, data);
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_failed_node_replacement_preserves_destination() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("destination");
        fs::write(&path, b"keep this data").unwrap();
        let root = SandboxableDir::open(temp.path()).unwrap();
        assert!(
            root.create_hardlink(
                PathBuf::from("missing").as_path(),
                &root.root_fd(),
                "destination",
                ExistingEntryPolicy::Replace
            )
            .is_err()
        );
        assert!(
            root.create_symlink(
                &root.root_fd(),
                "destination",
                b"invalid\0target",
                SymlinkValidationPolicy::PreserveVerbatim,
                ExistingEntryPolicy::Replace
            )
            .is_err()
        );
        assert!(
            root.create_special(
                &root.root_fd(),
                "destination",
                &FileEntityKind::Socket,
                0o600,
                ExistingEntryPolicy::Replace
            )
            .is_err()
        );
        assert_eq!(fs::read(path).unwrap(), b"keep this data");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }


    #[crate::ctb_test]
    fn test_payload_completion_before_commit() {
        struct CompletionPayload {
            inner: MemoryPayloadSource,
            fail: bool,
            completed: bool,
        }
        impl Read for CompletionPayload {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                self.inner.read(buffer)
            }
        }
        impl Seek for CompletionPayload {
            fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
                self.inner.seek(position)
            }
        }
        impl PayloadSource for CompletionPayload {
            fn total_size(&self) -> u64 {
                self.inner.total_size()
            }
            fn extents(&self) -> &[Extent] {
                self.inner.extents()
            }
            fn finish(&mut self) -> Result<Vec<String>> {
                self.completed = true;
                anyhow::ensure!(
                    !self.fail,
                    "Injected source completion failure"
                );
                Ok(vec![
                    "Injected source timestamp fidelity warning".to_owned(),
                ])
            }
        }
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let target = temp.path().join("payload");
        let mut entity = FileEntity::from_string("hello");
        entity.identity.relative_path = Some(PathBuf::from("payload"));
        for mode in [
            MaterializeOptions::default().apple_write_mode,
            AppleWriteMode::ForceAppleSingle,
        ] {
            for (fail, strict) in [(true, false), (false, true), (false, false)]
            {
                fs::write(&target, b"existing destination").unwrap();
                let mut payload = CompletionPayload {
                    inner: MemoryPayloadSource::new(b"hello".to_vec()).unwrap(),
                    fail,
                    completed: false,
                };
                let options = MaterializeOptions {
                    force_overwrite: true,
                    existing_entry_policy: ExistingEntryPolicy::Replace,
                    strict_lossless: strict,
                    apple_write_mode: mode,
                    ..MaterializeOptions::default()
                };
                let result = materialize_entity(
                    &entity,
                    Some(&mut payload),
                    &dest_dir,
                    &options,
                );
                assert!(payload.completed);
                if fail || strict {
                    assert!(result.is_err());
                    assert_eq!(
                        fs::read(&target).unwrap(),
                        b"existing destination"
                    );
                } else {
                    assert!(result.unwrap().warnings.iter().any(|warning| {
                        warning.contains("Injected source timestamp")
                    }));
                }
                assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
            }
        }
    }


    #[crate::ctb_test]
    fn test_sparse_materialization_and_auditing() {
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let file_name = "test_sparse.bin";
        let dest_path = temp.path().join(file_name);

        let total_size = 655_360_u64; // 5 * 128KB
        let extents = vec![
            Extent::Hole {
                offset: 0,
                length: 131_072,
            },
            Extent::Data {
                offset: 131_072,
                length: 131_072,
            },
            Extent::Hole {
                offset: 262_144,
                length: 131_072,
            },
            Extent::Data {
                offset: 393_216,
                length: 131_072,
            },
            Extent::Hole {
                offset: 524_288,
                length: 131_072,
            },
        ];

        let mut payload_bytes =
            vec![0_u8; usize::try_from(total_size).unwrap()];
        if let Some(slice1) = payload_bytes.get_mut(131_072..262_144) {
            slice1.fill(0xAA);
        }
        if let Some(slice2) = payload_bytes.get_mut(393_216..524_288) {
            slice2.fill(0xBB);
        }

        let mut hasher = ctb_formats_checksum::Sha256Stream::new();
        hasher.update(&payload_bytes);
        let sha256 = hasher.finalize();

        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from(file_name)),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Regular {
                size: total_size,
                sha256,
                is_sparse: true,
                extents: extents.clone(),
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };

        let mut payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let strict_result = materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_dir,
            &MaterializeOptions::default(),
        );
        if let Err(err) = strict_result {
            assert!(format!("{err:#}").contains("sparse"));
            assert!(!dest_path.exists());

            // Native control/readback, not platform identity, decides capability.
            let mut payload =
                crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
            let options = MaterializeOptions {
                strict_lossless: false,
                ..MaterializeOptions::default()
            };
            let receipt = materialize_entity(
                &entity,
                Some(&mut payload),
                &dest_dir,
                &options,
            )
            .unwrap();
            assert!(
                receipt
                    .warnings
                    .iter()
                    .any(|w| w.contains("did not retain sparse support"))
            );
            assert_eq!(std::fs::read(&dest_path).unwrap(), payload_bytes);

            // An advertised sparse-capable volume must not conceal missing holes.
            let audit_opts = EntityAuditOptions {
                best_effort: true,
                check_sparse: true,
                ..EntityAuditOptions::default()
            };
            let (diffs, ignored) =
                audit_entity_detailed(&dest_path, &entity, &audit_opts)
                    .unwrap();
            let fs_info = crate::filesystem::query_filesystem_info(
                &dest_path,
                &std::fs::metadata(&dest_path).unwrap(),
            );
            if fs_info.supports_sparse() == Some(true) {
                assert_eq!(
                    diffs,
                    vec![crate::verifier::DiffKind::SparseHoleMismatch {
                        expected_has_holes: true,
                        actual_has_holes: false,
                    }]
                );
                assert_eq!(ignored.sparseness, 0);
            } else {
                assert!(diffs.is_empty(), "Unexpected diffs: {diffs:?}");
                assert_eq!(ignored.sparseness, 1);
            }
        } else {
            let receipt = strict_result.unwrap();
            assert_eq!(receipt.bytes_written, total_size);

            let read_back = std::fs::read(&dest_path).unwrap();
            assert_eq!(read_back, payload_bytes);

            let audit_opts = EntityAuditOptions {
                check_sparse: true,
                best_effort: false,
                ..EntityAuditOptions::default()
            };
            let (diffs, _) =
                audit_entity_detailed(&dest_path, &entity, &audit_opts)
                    .unwrap();
            assert!(diffs.is_empty(), "Strict sparse audit failed: {diffs:?}");

            let file = std::fs::File::open(&dest_path).unwrap();
            let actual_extents =
                crate::payload::get_file_extents(&file, total_size).unwrap();
            assert_eq!(actual_extents, extents);
        }
    }

    #[crate::ctb_test]
    fn test_invalid_sparse_layout_retains_fidelity_warning() {
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let payload_bytes = vec![0xCC_u8; 32_768];
        let mut hasher = ctb_formats_checksum::Sha256Stream::new();
        hasher.update(&payload_bytes);
        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("invalid_sparse.bin")),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Regular {
                size: u64::try_from(payload_bytes.len()).unwrap(),
                sha256: hasher.finalize(),
                is_sparse: true,
                extents: vec![Extent::Data {
                    offset: 0,
                    length: 16_384,
                }],
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };
        let mut strict_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        materialize_entity(
            &entity,
            Some(&mut strict_payload),
            &dest_dir,
            &MaterializeOptions::default(),
        )
        .unwrap_err();
        assert!(!temp.path().join("invalid_sparse.bin").exists());
        let mut payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let options = MaterializeOptions {
            strict_lossless: false,
            ..MaterializeOptions::default()
        };
        let receipt = materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_dir,
            &options,
        )
        .unwrap();
        assert_eq!(
            std::fs::read(receipt.destination_path).unwrap(),
            payload_bytes
        );
        assert!(receipt.warnings.iter().any(|warning| {
            warning.contains("without preserving sparse layout")
        }));
    }

    #[crate::ctb_test]
    fn test_sub_64k_sparse_allocation_granularity() {
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let file_name = "test_sub_64k_sparse.bin";
        let dest_path = temp.path().join(file_name);

        let total_size = 32_768_u64; // 32KB
        let extents = vec![
            Extent::Hole {
                offset: 0,
                length: 16_384,
            },
            Extent::Data {
                offset: 16_384,
                length: 16_384,
            },
        ];

        let mut payload_bytes =
            vec![0_u8; usize::try_from(total_size).unwrap()];
        if let Some(slice) = payload_bytes.get_mut(16_384..32_768) {
            slice.fill(0xCC);
        }

        let mut hasher = ctb_formats_checksum::Sha256Stream::new();
        hasher.update(&payload_bytes);
        let sha256 = hasher.finalize();

        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from(file_name)),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Regular {
                size: total_size,
                sha256,
                is_sparse: true,
                extents: extents.clone(),
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };

        let normal_destination =
            SandboxableDir::create_or_open(temp.path().join("normal")).unwrap();
        let mut normal_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let normal = materialize_entity(
            &entity,
            Some(&mut normal_payload),
            &normal_destination,
            &MaterializeOptions::default(),
        );
        match normal {
            Ok(receipt) => {
                assert_eq!(
                    std::fs::read(receipt.destination_path).unwrap(),
                    payload_bytes
                );
            }
            Err(err) => {
                // If the underlying filesystem (e.g. NTFS on Windows, or ZFS on FreeBSD)
                // has an allocation granularity >= 64KB, strict lossless mode must reject
                // an unrepresentable sub-64KB sparse layout.
                assert!(
                    format!("{err:#}").contains("SparseHoleMismatch")
                        || format!("{err:#}").contains("sparse")
                );
            }
        }

        // Materialize in best-effort mode
        let mut payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let options = MaterializeOptions {
            strict_lossless: false,
            ..MaterializeOptions::default()
        };
        let receipt = materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_dir,
            &options,
        )
        .unwrap();
        let _ = &receipt;
        assert_eq!(std::fs::read(&dest_path).unwrap(), payload_bytes);

        #[cfg(windows)]
        {
            if !ctb_io_environment::is_wine() {
                // On native Windows NTFS, sub-64KB hole warning is recorded
                assert!(
                    receipt
                        .warnings
                        .iter()
                        .any(|w| w.contains("sub-64KB hole")
                            || w.contains("64KB granularity"))
                );
            }
        }

        // Auditing with best_effort: true tolerates sub-64KB holes / missing sparse support
        let audit_opts_be = EntityAuditOptions {
            best_effort: true,
            check_sparse: true,
            ..EntityAuditOptions::default()
        };
        let (diffs, ignored) =
            audit_entity_detailed(&dest_path, &entity, &audit_opts_be).unwrap();
        let _ = &ignored;
        assert!(diffs.is_empty(), "Best effort audit must pass: {diffs:?}");

        #[cfg(windows)]
        {
            // On Windows (both native NTFS and WINE), sub-64KB hole cannot be deallocated, so sparseness is ignored
            assert_eq!(ignored.sparseness, 1);

            if !ctb_io_environment::is_wine() {
                // In strict mode on native Windows NTFS, sub-64KB hole causes verification mismatch
                let audit_opts_strict = EntityAuditOptions {
                    best_effort: false,
                    check_sparse: true,
                    ..EntityAuditOptions::default()
                };
                let (strict_diffs, _) = audit_entity_detailed(
                    &dest_path,
                    &entity,
                    &audit_opts_strict,
                )
                .unwrap();
                assert!(
                    !strict_diffs.is_empty(),
                    "Strict audit must detect un-deallocated sub-64KB hole"
                );
            }
        }
    }

    #[crate::ctb_test]
    fn test_unaligned_hole_preserves_aligned_interior_best_effort() {
        let temp = tempfile::tempdir().unwrap();
        let file_name = "unaligned_sparse.bin";

        // 100-byte Data prefix -> ~256 KiB Hole (100..262_144) -> 4 KiB Data suffix (262_144..266_240).
        // Bytes 100..block_size share the first block with Data, whereas the block-aligned
        // interior [block_size..262_144) can and must remain sparse on sparse-capable filesystems.
        let total_size = 266_240_u64;
        let extents = vec![
            Extent::Data {
                offset: 0,
                length: 100,
            },
            Extent::Hole {
                offset: 100,
                length: 262_044,
            },
            Extent::Data {
                offset: 262_144,
                length: 4096,
            },
        ];

        let mut payload_bytes =
            vec![0_u8; usize::try_from(total_size).unwrap()];
        if let Some(prefix) = payload_bytes.get_mut(..100) {
            prefix.fill(0x5A);
        }
        if let Some(suffix) = payload_bytes.get_mut(262_144..266_240) {
            suffix.fill(0xA5);
        }
        let mut hasher = ctb_formats_checksum::Sha256Stream::new();
        hasher.update(&payload_bytes);
        let sha256 = hasher.finalize();

        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from(file_name)),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            kind: FileEntityKind::Regular {
                size: total_size,
                sha256,
                is_sparse: true,
                extents,
            },
            metadata: FileMetadata::default(),
            streams: Vec::new(),
        };

        // 1. Strict lossless mode must reject losing the unaligned 100..block_size hole boundary
        // (or missing sparse support on non-sparse filesystems like HFS+).
        let strict_dir =
            SandboxableDir::create_or_open(temp.path().join("strict")).unwrap();
        let mut strict_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let strict_err = materialize_entity(
            &entity,
            Some(&mut strict_payload),
            &strict_dir,
            &MaterializeOptions::default(),
        )
        .unwrap_err();
        assert!(
            format!("{strict_err:#}").contains("sparse")
                || format!("{strict_err:#}").contains("SparseHoleMismatch"),
            "Unexpected strict error: {strict_err:#}"
        );

        // 2. Best-effort mode ("as lossless as possible") succeeds, emits a caveat warning,
        // preserves exact payload bytes, preserves the aligned interior hole when the destination
        // filesystem supports sparse files, and passes best-effort verification.
        let best_dir_path = temp.path().join("best_effort");
        let best_dir = SandboxableDir::create_or_open(&best_dir_path).unwrap();
        let mut best_payload =
            crate::MemoryPayloadSource::new(payload_bytes.clone()).unwrap();
        let best_opts = MaterializeOptions {
            strict_lossless: false,
            ..MaterializeOptions::default()
        };
        let receipt = materialize_entity(
            &entity,
            Some(&mut best_payload),
            &best_dir,
            &best_opts,
        )
        .unwrap();
        let dest_path = best_dir_path.join(file_name);
        assert_eq!(std::fs::read(&dest_path).unwrap(), payload_bytes);
        assert!(
            receipt
                .warnings
                .iter()
                .any(|w| w.contains("sparse") || w.contains("hole")),
            "Expected sparse caveat warning in best-effort mode, got: {:?}",
            receipt.warnings
        );

        let dest_file = std::fs::File::open(&dest_path).unwrap();
        let dest_meta = dest_file.metadata().unwrap();
        let fs_info =
            crate::filesystem::query_filesystem_info(&dest_path, &dest_meta);
        match crate::payload::get_file_extents(&dest_file, total_size) {
            Ok(actual_extents) => {
                if fs_info.supports_sparse() == Some(true) {
                    assert!(
                        actual_extents.iter().any(Extent::is_hole),
                        "Expected aligned interior hole to be preserved on sparse filesystem ({}), got: {actual_extents:?}",
                        fs_info.fs_type
                    );
                }
            }
            Err(err)
                if crate::payload::is_unsupported_extent_query_error(&err) =>
            {
                assert_ne!(fs_info.supports_sparse(), Some(true));
            }
            Err(err) => panic!("Unexpected extent query error: {err:#}"),
        }

        let (be_diffs, be_ignored) = audit_entity_detailed(
            &dest_path,
            &entity,
            &EntityAuditOptions {
                best_effort: true,
                check_sparse: true,
                ..EntityAuditOptions::default()
            },
        )
        .unwrap();
        assert!(
            be_diffs.is_empty(),
            "Best-effort audit must tolerate boundary-block alignment limits: {be_diffs:?}"
        );
        assert_eq!(be_ignored.sparseness, 1);
    }
}
