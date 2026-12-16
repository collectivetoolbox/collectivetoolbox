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

//! AppleSingle container materialization and atomic publication for regular files.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Forwards resolved sandbox parent handle, destination path, and stream source for AppleSingle publication"
)]
pub(super) fn materialize_apple_single_regular_entity(
    entity: &FileEntity,
    size: u64,
    expected_sha256: &[u8; 32],
    payload: Option<&mut dyn PayloadSource>,
    dest_dir: &SandboxableDir,
    options: &MaterializeOptions,
    stream_source: &dyn crate::streams::AttachedStreamSource,
    parent_dir_fd: &crate::sandboxable_dir::DirHandle,
    file_name: &Path,
    dest_path: &Path,
    path_warnings: Vec<String>,
) -> Result<MaterializeReceipt> {
    let size = &size;
                let Some(source) = payload else {
                    anyhow::bail!(
                        "PayloadSource required to materialize AppleSingle file: {}",
                        dest_path.display()
                    );
                };
                let mut data_fork = Vec::new();
                let initial_size = *size;
                let mut buf = vec![0_u8; 65536];
                let mut read_bytes = 0_u64;
                source.seek(SeekFrom::Start(0))?;
                while read_bytes < initial_size {
                    let to_read = std::cmp::min(
                        u64::try_from(buf.len())?,
                        initial_size.saturating_sub(read_bytes),
                    );
                    let read_len = usize::try_from(to_read)?;
                    let Some(buf_slice) = buf.get_mut(..read_len) else {
                        anyhow::bail!("Buffer slice out of bounds");
                    };
                    let n = source.read(buf_slice)?;
                    if n == 0 {
                        break;
                    }
                    read_bytes = read_bytes.saturating_add(u64::try_from(n)?);
                    let Some(read_slice) = buf.get(..n) else {
                        anyhow::bail!("Read buffer slice out of bounds");
                    };
                    data_fork.extend_from_slice(read_slice);
                }
                anyhow::ensure!(
                    read_bytes == initial_size,
                    "Unexpected EOF in AppleSingle payload for {}",
                    dest_path.display()
                );
                let mut extra = [0_u8; 1];
                anyhow::ensure!(
                    source.read(&mut extra)? == 0,
                    "Payload grew during AppleSingle copy of {}",
                    dest_path.display()
                );
                let mut payload_hasher = Sha256Stream::new();
                payload_hasher.update(&data_fork);
                let payload_sha256 = payload_hasher.finalize();
                anyhow::ensure!(
                    *expected_sha256 == [0_u8; 32]
                        || payload_sha256 == *expected_sha256,
                    "Payload SHA-256 verification failed during AppleSingle write for {}",
                    dest_path.display()
                );
                let source_warnings = source.finish()?;
                anyhow::ensure!(
                    !options.strict_lossless
                        || source_warnings.iter().all(|w| {
                            !options.check_ctime
                                && crate::payload::is_unix_ctime_restore_limit_warning(w)
                        }),
                    "Payload source fidelity failed for {}: {:?}",
                    dest_path.display(),
                    source_warnings
                );
                let archive =
                    create_apple_archive_from_entity_with_stream_source(
                        entity,
                        AppleFormat::AppleSingle,
                        Some(data_fork),
                        stream_source,
                    )?;
                let single_bytes = write_apple_single_double(&archive)?;
                let mut hasher = Sha256Stream::new();
                hasher.update(&single_bytes);
                let single_sha256 = hasher.finalize();
                let single_size = u64::try_from(single_bytes.len())?;

                let pid = std::process::id();
                let nanos = match std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                {
                    Ok(dur) => dur.subsec_nanos(),
                    Err(_) => 0,
                };
                let seq = ATOMIC_SEQ
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let temp_name = format!(".csc-tmp.{pid}.{nanos}.{seq}");

                // Reason for fallback: absent file mode for AppleSingle temp file defaults to standard 0o644 permissions
                let mode = entity.metadata.mode.unwrap_or(0o644);
                let mut temp_file = dest_dir.create_temp_file(
                    &parent_dir_fd.as_fd(),
                    &temp_name,
                    mode,
                )?;
                let mut cleanup_guard = TempFileCleanupGuard {
                    parent_fd: parent_dir_fd.as_fd(),
                    temp_name: temp_name.clone(),
                    active: true,
                };
                temp_file.write_all(&single_bytes)?;
                temp_file.sync_all()?;
                drop(temp_file);

                let parent_dir = match dest_path.parent() {
                    Some(p) if !p.as_os_str().is_empty() => p,
                    _ => Path::new("."),
                };
                let temp_path = parent_dir.join(&temp_name);
                let mut warnings = path_warnings;
                warnings.extend(apply_entity_metadata(
                    &temp_path,
                    Some(&dest_path),
                    &entity.metadata,
                    false,
                    false,
                    options.strict_lossless,
                    options.check_birthtime,
                )?);
                warnings.extend(source_warnings);

                #[cfg(unix)]
                sync_parent_dir_best_effort(&parent_dir_fd, parent_dir);

                let actual_file_name = match options.apple_single_write_extension {
                    crate::apple_double::AppleSingleExtension::WithoutExtension => {
                        file_name.as_os_str().to_os_string()
                    }
                    crate::apple_double::AppleSingleExtension::As => {
                        let mut s = file_name.as_os_str().to_os_string();
                        s.push(".as");
                        s
                    }
                    crate::apple_double::AppleSingleExtension::Asf => {
                        let mut s = file_name.as_os_str().to_os_string();
                        s.push(".asf");
                        s
                    }
                };
                let actual_dest_path = if options.apple_single_write_extension
                    == crate::apple_double::AppleSingleExtension::WithoutExtension
                {
                    dest_path.to_path_buf()
                } else {
                    parent_dir.join(&actual_file_name)
                };
                if actual_dest_path != dest_path {
                    log_fmt!(
                        "Materializing AppleSingle file with extension {:?} -> {:?}",
                        dest_path.display(),
                        actual_dest_path.display()
                    );
                }

                dest_dir.commit_atomic_file(
                    &parent_dir_fd.as_fd(),
                    &temp_name,
                    &actual_file_name,
                    options.existing_entry_policy,
                )?;
                cleanup_guard.active = false;

                #[cfg(windows)]
                apply_windows_birthtime(&actual_dest_path, &entity.metadata)?;

                #[cfg(unix)]
                sync_parent_dir_best_effort(&parent_dir_fd, parent_dir);

                let has_flags = entity.metadata.flags.is_some()
                    || entity.metadata.platform_raw_flags.is_some();
                if has_flags {
                    // Reason for fallback: absent flags metadata defaults to empty slice
                    let flags_slice =
                        entity.metadata.flags.as_deref().unwrap_or(&[]);
                    // Reason for fallback: absent environment metadata defaults to compile-target OS family
                    let source_os = entity
                        .metadata
                        .environment
                        .as_ref()
                        .map_or(OsFamily::CURRENT, |env| env.os_family());
                    apply_file_flags_with_source(
                        &actual_dest_path,
                        flags_slice,
                        entity.metadata.platform_raw_flags.as_ref(),
                        source_os,
                        options.strict_lossless,
                    )?;
                }
                #[cfg(windows)]
                warnings.extend(apply_windows_change_time(
                    &actual_dest_path,
                    &entity.metadata,
                    options.strict_lossless,
                    options.check_ctime,
                )?);
                warnings.extend(crate::metadata::check_metadata_replication(
                    &actual_dest_path,
                    &entity.metadata,
                    options.strict_lossless,
                    false,
                    options.check_birthtime,
                )?);

                return Ok(MaterializeReceipt {
                    destination_path: actual_dest_path,
                    bytes_written: single_size,
                    sha256: Some(single_sha256),
                    skipped_identical: false,
                    warnings,
                    stream_adaptations: Vec::new(),
                });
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
    use crate::payload::MemoryPayloadSource;
    use std::fs;

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_apple_double_preflight_preserves_primary_and_companion()
    -> Result<()> {
        for mode in [
            AppleWriteMode::ForceAppleDouble(
                crate::apple_double::AppleDoubleStyle::Alongside,
            ),
            AppleWriteMode::MaybeAppleDouble(
                crate::apple_double::AppleDoubleStyle::Alongside,
            ),
        ] {
            for dangling in [false, true] {
                let temp = tempfile::tempdir()?;
                let source = temp.path().join("source");
                let destination = temp.path().join("destination");
                let companion = temp.path().join("._destination");
                std::fs::write(&source, b"replacement")?;
                if dangling {
                    std::os::unix::fs::symlink("missing", &companion)?;
                } else {
                    std::fs::write(&companion, b"original companion")?;
                }
                let mut entity = FileEntity::from_filesystem(&source, None)?;
                entity.identity.relative_path =
                    Some(PathBuf::from("destination"));
                entity.metadata.apple = Some(crate::metadata::AppleMetadata {
                    comment: Some("replacement".into()),
                    ..Default::default()
                });
                let sandbox = SandboxableDir::open(temp.path())?;
                let options = MaterializeOptions {
                    apple_write_mode: mode,
                    ..Default::default()
                };
                let mut payload =
                    crate::MemoryPayloadSource::new(b"replacement".to_vec())?;
                let error = materialize_entity(
                    &entity,
                    Some(&mut payload),
                    &sandbox,
                    &options,
                )
                .unwrap_err();
                assert!(
                    format!("{error:#}").contains("companion already exists")
                );
                assert!(!destination.try_exists()?);
                if dangling {
                    assert_eq!(
                        std::fs::read_link(&companion)?,
                        Path::new("missing")
                    );
                } else {
                    assert_eq!(
                        std::fs::read(&companion)?,
                        b"original companion"
                    );
                }
                assert_eq!(std::fs::read_dir(temp.path())?.count(), 2);
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_apple_double_directory_retains_sandbox_ownership() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("source");
        std::fs::create_dir(&source)?;
        let mut entity = FileEntity::from_filesystem(&source, None)?;
        entity.identity.relative_path = Some(PathBuf::from("destination"));
        entity.metadata.apple = Some(crate::metadata::AppleMetadata {
            comment: Some("directory".into()),
            ..Default::default()
        });
        let sandbox = SandboxableDir::open(temp.path())?;
        let options = MaterializeOptions {
            apple_write_mode: AppleWriteMode::ForceAppleDouble(
                crate::apple_double::AppleDoubleStyle::Netatalk,
            ),
            ..Default::default()
        };
        materialize_entity(&entity, None, &sandbox, &options)?;
        sandbox.authorize_metadata(
            Path::new("destination"),
            ExistingEntryPolicy::Refuse,
        )?;
        let reopened = SandboxableDir::open(temp.path())?;
        assert!(
            reopened
                .authorize_metadata(
                    Path::new("destination"),
                    ExistingEntryPolicy::Refuse
                )
                .is_err()
        );
        assert!(
            temp.path()
                .join("destination/.AppleDouble/.Parent")
                .is_file()
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_apple_single_rejects_invalid_payload_before_commit() {
        let temp = tempfile::tempdir().unwrap();
        let dest_dir = SandboxableDir::open(temp.path()).unwrap();
        let target = temp.path().join("payload");
        let mut entity = FileEntity::from_string("hello");
        entity.identity.relative_path = Some(PathBuf::from("payload"));
        let options = MaterializeOptions {
            force_overwrite: true,
            existing_entry_policy: ExistingEntryPolicy::Replace,
            apple_write_mode: AppleWriteMode::ForceAppleSingle,
            ..MaterializeOptions::default()
        };
        for bytes in [b"hell".to_vec(), b"hello!".to_vec(), b"wrong".to_vec()] {
            fs::write(&target, b"existing destination").unwrap();
            let mut payload = MemoryPayloadSource::new(bytes).unwrap();
            materialize_entity(
                &entity,
                Some(&mut payload),
                &dest_dir,
                &options,
            )
            .unwrap_err();
            assert_eq!(fs::read(&target).unwrap(), b"existing destination");
            assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
        }
    }
}
