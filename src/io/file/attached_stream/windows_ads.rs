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

//! Windows alternate data stream (`filename:stream`) companion planning, capture joining, and publication.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Splits a raw filename byte slice into `(base_name, stream_suffix)` if it matches
/// the Windows-style alternate data stream companion convention `<base_name>:<stream_suffix>`,
/// where both `<base_name>` and `<stream_suffix>` are non-empty and `<stream_suffix>` is not
/// solely `:$DATA`.
#[must_use]
pub fn split_windows_ads_companion_bytes(
    name_bytes: &[u8],
) -> Option<(&[u8], &[u8])> {
    let colon_idx = name_bytes.iter().position(|&b| b == b':')?;
    let base = name_bytes.get(..colon_idx)?;
    let suffix = name_bytes.get(colon_idx.checked_add(1)?..)?;
    if base.is_empty() || suffix.is_empty() {
        return None;
    }
    let normalized_suffix = strip_ads_data_type_suffix(suffix);
    if normalized_suffix.is_empty() || normalized_suffix.starts_with(b":") {
        return None;
    }
    Some((base, normalized_suffix))
}

#[must_use]
fn strip_ads_data_type_suffix(suffix: &[u8]) -> &[u8] {
    const DATA_SUFFIX: &[u8] = b":$DATA";
    if suffix.len() >= DATA_SUFFIX.len() {
        let split_at = suffix.len().saturating_sub(DATA_SUFFIX.len());
        if let Some(tail) = suffix.get(split_at..) {
            if tail.eq_ignore_ascii_case(DATA_SUFFIX) {
                // Reason for fallback: empty slice when suffix equals DATA_SUFFIX
                return suffix.get(..split_at).unwrap_or(&[]);
            }
        }
    }
    suffix
}

pub(super) fn join_windows_ads_companions_captured(
    entity: &mut FileEntity,
    parent_dir: &Path,
    file_name: &std::ffi::OsStr,
    snapshot: Option<&crate::payload::SourceSnapshot>,
) -> Result<()> {
    let entries = match crate::traversal::read_dir_raw(parent_dir) {
        Ok(entries) => entries,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(());
        }
        Err(error) => {
            return Err(error).with_context(|| {
                format!(
                    "Failed to inspect directory for Windows ADS companions: {}",
                    parent_dir.display()
                )
            });
        }
    };

    let base_bytes = file_name.as_encoded_bytes();
    let mut matches: Vec<(Vec<u8>, PathBuf)> = Vec::new();

    for entry_res in entries {
        let entry = entry_res.with_context(|| {
            format!(
                "Failed to read directory entry while scanning for Windows ADS companions in {}",
                parent_dir.display()
            )
        })?;
        let candidate_name = entry.file_name();
        let candidate_bytes = candidate_name.as_encoded_bytes();
        let Some((cand_base, stream_suffix)) =
            split_windows_ads_companion_bytes(candidate_bytes)
        else {
            continue;
        };
        if cand_base != base_bytes {
            continue;
        }
        let companion_path = parent_dir.join(&candidate_name);
        let metadata = match std::fs::symlink_metadata(&companion_path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                continue;
            }
            Err(error) => {
                return Err(error).with_context(|| {
                    format!(
                        "Cannot inspect Windows ADS companion: {}",
                        companion_path.display()
                    )
                });
            }
        };
        if !metadata.is_file() {
            continue;
        }
        matches.push((stream_suffix.to_vec(), companion_path));
    }

    if matches.is_empty() {
        return Ok(());
    }

    matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    for (stream_suffix_bytes, companion_path) in matches {
        let dependency = snapshot
            .map(|snap| snap.capture_dependency(&companion_path))
            .transpose()?;
        let data = read_captured_apple_input(
            entity,
            &companion_path,
            dependency.as_ref(),
            false,
        )?
        .context("Windows ADS companion input omitted")?;
        let stream_name =
            crate::streams::StreamName::from_bytes(&stream_suffix_bytes);
        let stream = AttachedStream::from_data(
            Some(stream_name),
            StreamKind::NtfsAlternateDataStream,
            data,
        )?;
        if !entity.streams.iter().any(|s| s.name == stream.name) {
            entity.streams.push(stream);
        }
    }

    entity.streams.sort_by(|a, b| match a.name.cmp(&b.name) {
        std::cmp::Ordering::Equal => a.kind.cmp(&b.kind),
        ord => ord,
    });

    if let Some(snapshot) = snapshot {
        snapshot.retain_changes(snapshot.validate()?)?;
    }

    Ok(())
}

/// Record of a stream name and/or companion relative path adapted during
/// best-effort materialization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamAdaptationRecord {
    /// Index of the stream in `entity.streams`.
    pub stream_index: usize,
    /// Original stream name bytes before adaptation.
    pub source_stream_name: Vec<u8>,
    /// Materialized stream name bytes written on disk.
    pub materialized_stream_name: Vec<u8>,
    /// Original relative path of the companion before adaptation, if applicable.
    pub source_relative_path: Option<PathBuf>,
    /// Materialized relative path of the companion written on disk, if applicable.
    pub materialized_relative_path: Option<PathBuf>,
}

/// Planned Windows ADS `<filename>:<stream_name>` companion file for a stream.
#[derive(Debug, Clone)]
pub struct PlannedWindowsAdsCompanion {
    /// Index of the stream in `entity.streams`.
    pub stream_index: usize,
    /// Destination path of the companion file.
    pub companion_path: PathBuf,
    /// Attached stream descriptor.
    pub stream: AttachedStream,
    /// Adaptation metadata if the stream name or companion path was modified in best-effort mode.
    pub adaptation: Option<StreamAdaptationRecord>,
    /// Materialization warning emitted if the stream name was adapted.
    pub warning: Option<String>,
}

/// Computes the planned Windows ADS `<filename>:<stream_name>` companion files for `entity`
/// at `dest_path`, including any best-effort stream-name adaptations and warnings.
pub fn plan_windows_ads_companions(
    entity: &FileEntity,
    dest_path: &Path,
    dest_dir: &crate::sandboxable_dir::SandboxableDir,
    strict_lossless: bool,
) -> Result<Vec<PlannedWindowsAdsCompanion>> {
    if entity.streams.is_empty() {
        return Ok(Vec::new());
    }

    // Reason for fallback: destination path without a parent directory defaults to current working directory "."
    let parent_dir = dest_path.parent().unwrap_or(Path::new("."));
    // Reason for fallback: destination path without a file name component defaults to verbatim OsStr
    let file_name = dest_path.file_name().unwrap_or(dest_path.as_os_str());
    let base_len = file_name.as_encoded_bytes().len();

    let orig_base_rel = entity
        .metadata
        .source_relative_path()
        .or_else(|| entity.identity.relative_path.clone());

    let mut out = Vec::with_capacity(entity.streams.len());
    let mut seen_names = std::collections::HashSet::new();

    for (stream_index, stream) in entity.streams.iter().enumerate() {
        let raw_stream_bytes: std::borrow::Cow<'_, [u8]> = match &stream.name {
            Some(name) => {
                if strict_lossless {
                    let os = name.to_os_string_for_materialization(true)?;
                    std::borrow::Cow::Owned(os.as_encoded_bytes().to_vec())
                } else {
                    name.as_bytes()
                }
            }
            None => {
                if stream.kind == StreamKind::MacOsResourceFork {
                    std::borrow::Cow::Borrowed(
                        crate::streams::RESOURCE_FORK_XATTR_NAME.as_bytes(),
                    )
                } else {
                    if strict_lossless {
                        bail!(
                            "Cannot write unnamed stream as Windows ADS companion for {}",
                            dest_path.display()
                        );
                    }
                    std::borrow::Cow::Borrowed(b"")
                }
            }
        };
        let stream_bytes = raw_stream_bytes.as_ref();
        let trimmed_leading =
            stream_bytes.strip_prefix(b":").unwrap_or(stream_bytes); // Reason for fallback: stream name without leading ':' is already unprefixed
        let orig_suffix = strip_ads_data_type_suffix(trimmed_leading);

        let (final_suffix_bytes, adaptation_warning) = if strict_lossless {
            ensure!(
                !orig_suffix.is_empty(),
                "Windows ADS companion stream name cannot be empty for {}",
                dest_path.display()
            );
            ensure!(
                orig_suffix != b"." && orig_suffix != b"..",
                "Windows ADS companion stream name cannot be '.' or '..' for {}",
                dest_path.display()
            );
            ensure!(
                !orig_suffix.contains(&b'/')
                    && !orig_suffix.contains(&b'\\')
                    && !orig_suffix.contains(&b':')
                    && !orig_suffix.contains(&0),
                "Windows ADS companion stream name contains path separator, colon, or NUL for {}",
                dest_path.display()
            );
            ensure!(
                base_len.saturating_add(1).saturating_add(orig_suffix.len())
                    <= crate::clean_name::MAX_FILENAME_BYTES,
                "Windows ADS companion filename exceeds maximum filename length ({} bytes) for {}",
                crate::clean_name::MAX_FILENAME_BYTES,
                dest_path.display()
            );
            if cfg!(windows) {
                let s = std::str::from_utf8(orig_suffix).with_context(|| {
                    format!(
                        "Non-UTF-8 stream name cannot be materialized as companion filename on Windows for {}",
                        dest_path.display()
                    )
                })?;
                ensure!(
                    !s.chars().any(|c| matches!(
                        c,
                        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                    ) || c.is_control()),
                    "Windows ADS companion stream name contains illegal characters for {}",
                    dest_path.display()
                );
            }
            (orig_suffix.to_vec(), None)
        } else {
            let max_suffix_bytes = crate::clean_name::MAX_FILENAME_BYTES
                .saturating_sub(base_len.saturating_add(1));
            ensure!(
                max_suffix_bytes > 0,
                "Base filename {:?} leaves no room for Windows ADS companion suffix on {}",
                file_name,
                dest_path.display()
            );
            let (mut cleaned_str, mut reason) =
                crate::clean_name::clean_stream_name_for_companion(
                    orig_suffix,
                    max_suffix_bytes,
                );

            let mut candidate_companion =
                build_windows_ads_companion_os_string(
                    file_name,
                    cleaned_str.as_bytes(),
                )?;
            if seen_names.contains(&candidate_companion) {
                let base_cleaned = cleaned_str.clone();
                let mut collision_idx = 1_usize;
                loop {
                    let disambiguated =
                        crate::clean_name::disambiguate_cleaned_name(
                            &base_cleaned,
                            orig_suffix,
                            collision_idx,
                            max_suffix_bytes,
                        );
                    let cand_os = build_windows_ads_companion_os_string(
                        file_name,
                        disambiguated.as_bytes(),
                    )?;
                    if !seen_names.contains(&cand_os) {
                        cleaned_str = disambiguated;
                        candidate_companion = cand_os;
                        break;
                    }
                    collision_idx = collision_idx.saturating_add(1);
                }
                let disambig_msg = "disambiguated colliding stream name";
                reason = Some(match reason {
                    Some(prev) => format!("{prev}, {disambig_msg}"),
                    None => disambig_msg.to_string(),
                });
            }
            let _ = candidate_companion;
            let warning = if cleaned_str.as_bytes() == orig_suffix {
                None
            } else {
                let orig_lossy = String::from_utf8_lossy(orig_suffix);
                Some(format!(
                    "Adapted Windows ADS companion stream name {:?} -> {:?} on {} (best-effort: {})",
                    orig_lossy,
                    cleaned_str,
                    dest_path.display(),
                    reason.as_deref().unwrap_or("cleaned stream name") // Reason for fallback: default description when stream name was modified
                ))
            };
            (cleaned_str.into_bytes(), warning)
        };

        let companion_file_name = build_windows_ads_companion_os_string(
            file_name,
            &final_suffix_bytes,
        )?;
        ensure!(
            seen_names.insert(companion_file_name.clone()),
            "Windows ADS companion names collide on {}",
            dest_path.display()
        );
        let companion_path = parent_dir.join(&companion_file_name);
        let relative =
            companion_path.strip_prefix(dest_dir.root_path()).context(
                "Windows ADS companion is outside the destination sandbox",
            )?;
        ensure!(
            relative.components().all(|component| matches!(
                component,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )),
            "Windows ADS companion path is not contained in the destination sandbox"
        );

        let mat_rel = relative.to_path_buf();
        let src_rel = orig_base_rel.as_ref().map(|base_rel| {
            let base_file =
                base_rel.file_name().unwrap_or(base_rel.as_os_str()); // Reason for fallback: single-component relative path is already the file name
            let orig_comp_os =
                build_windows_ads_companion_os_string(base_file, orig_suffix)
                    .unwrap_or_else(|_| {
                        // Reason for fallback: non-UTF-8 suffix on non-Unix falls back to lossy string display for source relative path record
                        std::ffi::OsString::from(format!(
                            "{}:{}",
                            base_file.to_string_lossy(),
                            String::from_utf8_lossy(orig_suffix)
                        ))
                    });
            match base_rel.parent() {
                Some(p) if !p.as_os_str().is_empty() => p.join(orig_comp_os),
                _ => PathBuf::from(orig_comp_os),
            }
        });

        let path_changed = src_rel.as_ref().is_some_and(|s| *s != mat_rel);
        let adaptation = if final_suffix_bytes != orig_suffix || path_changed {
            Some(StreamAdaptationRecord {
                stream_index,
                source_stream_name: orig_suffix.to_vec(),
                materialized_stream_name: final_suffix_bytes,
                source_relative_path: src_rel,
                materialized_relative_path: Some(mat_rel),
            })
        } else {
            None
        };

        out.push(PlannedWindowsAdsCompanion {
            stream_index,
            companion_path,
            stream: stream.clone(),
            adaptation,
            warning: adaptation_warning,
        });
    }

    Ok(out)
}

/// Computes the destination paths of all Windows ADS `<filename>:<stream_name>` companion
/// files that would be written for `entity` at `dest_path`.
pub fn windows_ads_companion_paths(
    entity: &FileEntity,
    dest_path: &Path,
    dest_dir: &crate::sandboxable_dir::SandboxableDir,
    strict_lossless: bool,
) -> Result<Vec<(PathBuf, AttachedStream)>> {
    let planned = plan_windows_ads_companions(
        entity,
        dest_path,
        dest_dir,
        strict_lossless,
    )?;
    Ok(planned
        .into_iter()
        .map(|p| (p.companion_path, p.stream))
        .collect())
}

fn build_windows_ads_companion_os_string(
    base_name: &std::ffi::OsStr,
    stream_suffix: &[u8],
) -> Result<std::ffi::OsString> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let mut combined = Vec::with_capacity(
            base_name
                .as_bytes()
                .len()
                .saturating_add(1)
                .saturating_add(stream_suffix.len()),
        );
        combined.extend_from_slice(base_name.as_bytes());
        combined.push(b':');
        combined.extend_from_slice(stream_suffix);
        Ok(std::ffi::OsString::from_vec(combined))
    }
    #[cfg(not(unix))]
    {
        let suffix_str = std::str::from_utf8(stream_suffix)
            .context("Non-UTF-8 stream name cannot be materialized as companion filename on this platform")?;
        let mut combined = base_name.to_os_string();
        combined.push(":");
        combined.push(suffix_str);
        Ok(combined)
    }
}

/// Writes alongside `<filename>:<stream_name>` Windows ADS companion files for `entity`.
pub fn write_windows_ads_companions(
    entity: &FileEntity,
    dest_path: &Path,
    dest_dir: &crate::sandboxable_dir::SandboxableDir,
    existing: crate::sandboxable_dir::ExistingEntryPolicy,
    strict_lossless: bool,
    stream_source: &dyn crate::streams::AttachedStreamSource,
) -> Result<Vec<PathBuf>> {
    let (paths, _adaptations, _warnings) =
        write_windows_ads_companions_with_warnings(
            entity,
            dest_path,
            dest_dir,
            existing,
            strict_lossless,
            stream_source,
        )?;
    Ok(paths)
}

/// Writes alongside `<filename>:<stream_name>` Windows ADS companion files for `entity`,
/// returning `(written_paths, stream_adaptations, warnings)`.
pub fn write_windows_ads_companions_with_warnings(
    entity: &FileEntity,
    dest_path: &Path,
    dest_dir: &crate::sandboxable_dir::SandboxableDir,
    existing: crate::sandboxable_dir::ExistingEntryPolicy,
    strict_lossless: bool,
    stream_source: &dyn crate::streams::AttachedStreamSource,
) -> Result<(Vec<PathBuf>, Vec<StreamAdaptationRecord>, Vec<String>)> {
    let times = if let Some(timestamps) = &entity.metadata.timestamps {
        timestamps.validate()?;
        Some((
            crate::metadata::checked_file_time(
                timestamps.atime_sec,
                timestamps.atime_nsec,
            )
            .context("Invalid native Windows ADS companion access time")?,
            crate::metadata::checked_file_time(
                timestamps.mtime_sec,
                timestamps.mtime_nsec,
            )
            .context(
                "Invalid native Windows ADS companion modification time",
            )?,
        ))
    } else {
        None
    };

    let planned = plan_windows_ads_companions(
        entity,
        dest_path,
        dest_dir,
        strict_lossless,
    )?;
    if planned.is_empty() {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }

    let mut written_paths = Vec::with_capacity(planned.len());
    let mut adaptations = Vec::new();
    let mut warnings = Vec::new();
    // Reason for fallback: destination path without a parent directory defaults to current working directory "."
    let parent_dir = dest_path.parent().unwrap_or(Path::new("."));
    // Reason for fallback: destination path without a file name component defaults to verbatim OsStr
    let file_name = dest_path.file_name().unwrap_or(dest_path.as_os_str());
    let max_suffix_bytes = crate::clean_name::MAX_FILENAME_BYTES
        .saturating_sub(file_name.as_encoded_bytes().len().saturating_add(1))
        .max(1);
    for mut item in planned {
        if !strict_lossless
            && existing == crate::sandboxable_dir::ExistingEntryPolicy::Refuse
            && std::fs::symlink_metadata(&item.companion_path).is_ok()
        {
            // Reason for fallback: companion without an adaptation has no recorded original source stream name
            let orig_suffix = item
                .adaptation
                .as_ref()
                .map_or_else(Vec::new, |a| a.source_stream_name.clone());
            // Reason for fallback: companion without an adaptation uses lossy original suffix as disambiguation baseline
            let base_cleaned = item.adaptation.as_ref().map_or_else(
                || String::from_utf8_lossy(&orig_suffix).into_owned(),
                |a| {
                    String::from_utf8_lossy(&a.materialized_stream_name)
                        .into_owned()
                },
            );
            let mut collision_idx = 1_usize;
            loop {
                let disambig = crate::clean_name::disambiguate_cleaned_name(
                    &base_cleaned,
                    &orig_suffix,
                    collision_idx,
                    max_suffix_bytes,
                );
                let cand_os = build_windows_ads_companion_os_string(
                    file_name,
                    disambig.as_bytes(),
                )?;
                let cand_path = parent_dir.join(&cand_os);
                if std::fs::symlink_metadata(&cand_path).is_err() {
                    let rel = cand_path
                        .strip_prefix(dest_dir.root_path())
                        .context("Windows ADS companion is outside the destination sandbox")?
                        .to_path_buf();
                    let w = format!(
                        "Disambiguated colliding Windows ADS companion {:?} -> {:?} on {} (best-effort)",
                        item.companion_path.display(),
                        cand_path.display(),
                        dest_path.display()
                    );
                    item.companion_path = cand_path;
                    item.warning = Some(match item.warning {
                        Some(prev) => format!("{prev}; {w}"),
                        None => w,
                    });
                    item.adaptation = Some(StreamAdaptationRecord {
                        stream_index: item.stream_index,
                        source_stream_name: orig_suffix,
                        materialized_stream_name: disambig.into_bytes(),
                        source_relative_path: item
                            .adaptation
                            .and_then(|a| a.source_relative_path),
                        materialized_relative_path: Some(rel),
                    });
                    break;
                }
                collision_idx = collision_idx.saturating_add(1);
            }
        }
        let companion_path = item.companion_path;
        let stream = item.stream;
        if let Some(w) = item.warning {
            warn_fmt!("{w}");
            warnings.push(w);
        }
        if let Some(adapt) = item.adaptation {
            adaptations.push(adapt);
        }
        let FileEntityKind::Regular {
            size: expected_size,
            sha256: expected_sha256,
            ..
        } = &stream.entity.kind
        else {
            bail!("Attached stream is not a regular payload");
        };

        let relative =
            companion_path.strip_prefix(dest_dir.root_path()).context(
                "Windows ADS companion is outside the destination sandbox",
            )?;
        #[cfg(unix)]
        {
            let (parent, final_name) = dest_dir.ensure_parent_dir(
                relative,
                crate::path_policy::PathTraversalPolicy::StrictSandboxed,
            )?;
            let temp_name = format!(".ctb-windows-ads-{}", uuid());
            let staged_path = companion_path
                .parent()
                .context("Windows ADS companion has no parent")?
                .join(&temp_name);
            let mut staged = Some(dest_dir.create_temp_file(
                &parent.as_fd(),
                &temp_name,
                0o600,
            )?);
            let result = (|| -> Result<()> {
                let mut reader = stream_source.open(&stream)?;
                let mut hasher = ctb_formats_checksum::Sha256Stream::new();
                let mut total_written = 0_u64;
                let mut buf = [0_u8; 64 * 1024];
                loop {
                    let n = std::io::Read::read(&mut reader, &mut buf)
                        .context("Failed to read Windows ADS stream source")?;
                    if n == 0 {
                        break;
                    }
                    let chunk = buf.get(..n).context("Invalid slice range")?;
                    hasher.update(chunk);
                    total_written = total_written
                        .checked_add(u64::try_from(n)?)
                        .context("Stream size overflow")?;
                    if let Some(ref mut f) = staged {
                        std::io::Write::write_all(f, chunk).context(
                            "Failed to stage Windows ADS companion bytes",
                        )?;
                    }
                }
                ensure!(
                    total_written == *expected_size
                        && hasher.finalize() == *expected_sha256,
                    "Attached stream payload does not match its descriptor: {:?}",
                    stream.to_string_lossy()
                );
                if let Some(ref mut f) = staged {
                    f.sync_all().context(
                        "Failed to sync staged Windows ADS companion",
                    )?;
                }
                staged = None;
                if let Some((atime, mtime)) = times {
                    filetime::set_file_times(&staged_path, atime, mtime)
                        .context(
                            "Failed to stage Windows ADS companion timestamps",
                        )?;
                    // Best-effort metadata flush (`fsync` on `O_RDONLY` may
                    // return `EBADF`/`EINVAL` on non-Darwin POSIX kernels).
                    if let Ok(ro_file) = std::fs::File::open(&staged_path) {
                        let _ = ro_file.sync_all();
                    }
                }
                dest_dir.commit_atomic_file(
                    &parent.as_fd(),
                    &temp_name,
                    &final_name,
                    existing,
                )
            })();
            drop(staged);
            if let Err(error) = result {
                let cleanup = rustix::fs::unlinkat(
                    parent.as_fd(),
                    temp_name.as_str(),
                    rustix::fs::AtFlags::empty(),
                );
                if let Err(cleanup) = cleanup {
                    return Err(error).context(format!(
                        "Failed to remove staged Windows ADS companion: {cleanup}"
                    ));
                }
                return Err(error);
            }
        }
        #[cfg(not(unix))]
        {
            let _ = dest_dir.ensure_parent_dir(
                relative,
                crate::path_policy::PathTraversalPolicy::StrictSandboxed,
            )?;
            #[cfg(windows)]
            let open_path = {
                use std::os::windows::ffi::OsStringExt;
                let wide =
                    crate::metadata::windows::path_to_wide(&companion_path)?;
                let without_nul = wide
                    .get(..wide.len().saturating_sub(1))
                    .context("Invalid wide path slice")?;
                PathBuf::from(std::ffi::OsString::from_wide(without_nul))
            };
            #[cfg(not(windows))]
            let open_path = companion_path.clone();

            let mut open_opts = std::fs::OpenOptions::new();
            open_opts.write(true);
            match existing {
                crate::sandboxable_dir::ExistingEntryPolicy::Refuse => {
                    open_opts.create_new(true);
                }
                crate::sandboxable_dir::ExistingEntryPolicy::Replace => {
                    open_opts.create(true).truncate(true);
                }
            }
            let mut staged = open_opts.open(&open_path).with_context(|| {
                format!(
                    "Failed to open Windows ADS companion {} ({existing:?})",
                    companion_path.display()
                )
            })?;
            let result = (|| -> Result<()> {
                let mut reader = stream_source.open(&stream)?;
                let mut hasher = ctb_formats_checksum::Sha256Stream::new();
                let mut total_written = 0_u64;
                let mut buf = [0_u8; 64 * 1024];
                loop {
                    let n = std::io::Read::read(&mut reader, &mut buf)
                        .context("Failed to read Windows ADS stream source")?;
                    if n == 0 {
                        break;
                    }
                    let chunk = buf.get(..n).context("Invalid slice range")?;
                    hasher.update(chunk);
                    total_written = total_written
                        .checked_add(u64::try_from(n)?)
                        .context("Stream size overflow")?;
                    std::io::Write::write_all(&mut staged, chunk).context(
                        "Failed to write Windows ADS companion bytes",
                    )?;
                }
                ensure!(
                    total_written == *expected_size
                        && hasher.finalize() == *expected_sha256,
                    "Attached stream payload does not match its descriptor: {:?}",
                    stream.to_string_lossy()
                );
                staged
                    .sync_all()
                    .context("Failed to sync Windows ADS companion")?;
                Ok(())
            })();
            drop(staged);
            if let Err(error) = result {
                let _ = std::fs::remove_file(&open_path);
                return Err(error);
            }
        }
        written_paths.push(companion_path);
    }

    #[cfg(windows)]
    if !written_paths.is_empty() {
        if let Some((atime, mtime)) = times {
            if !entity.is_symlink() {
                filetime::set_file_times(dest_path, atime, mtime)
                    .context("Failed to restore host timestamps after writing Windows ADS streams")?;
            }
        }
    }

    Ok((written_paths, adaptations, warnings))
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
    use crate::metadata::FileFlag;
    use crate::sandboxable_dir::{ExistingEntryPolicy, SandboxableDir};


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_windows_ads_fixture_read_and_write_roundtrip() -> Result<()> {
        let fixture_dir = ctb_utilities::manifest_fixture_path(
            env!("CARGO_MANIFEST_DIR"),
            "windows_ads",
        );
        let pan_path = fixture_dir.join("example2 with lemurs.pan");
        let pan_zone_path =
            fixture_dir.join("example2 with lemurs.pan:Zone.Identifier");
        let bin_path = fixture_dir.join("example2 with lemurs-edited.bin");
        let bin_zone_path =
            fixture_dir.join("example2 with lemurs-edited.bin:Zone.Identifier");

        let expected_pan_zone = std::fs::read(&pan_zone_path)?;
        let expected_bin_zone = std::fs::read(&bin_zone_path)?;

        let ads_opts = AppleReadOptions {
            read_windows_ads_alongside: true,
            ..Default::default()
        };
        let entity_pan = FileEntity::from_filesystem_with_apple_options(
            &pan_path,
            Some(&fixture_dir),
            &ads_opts,
        )?;
        let zone_stream = entity_pan
            .streams
            .iter()
            .find(|s| {
                s.name.as_ref().is_some_and(|n| {
                    n.as_bytes().as_ref() == b"Zone.Identifier"
                })
            })
            .context(
                "Missing Zone.Identifier stream on example2 with lemurs.pan",
            )?;
        ensure!(zone_stream.kind == StreamKind::NtfsAlternateDataStream);
        ensure!(
            zone_stream.data.as_deref() == Some(expected_pan_zone.as_slice())
        );

        let entity_bin = FileEntity::from_filesystem_with_apple_options(
            &bin_path,
            Some(&fixture_dir),
            &ads_opts,
        )?;
        let bin_stream = entity_bin
            .streams
            .iter()
            .find(|s| {
                s.name
                    .as_ref()
                    .is_some_and(|n| n.as_bytes().as_ref() == b"Zone.Identifier")
            })
            .context("Missing Zone.Identifier stream on example2 with lemurs-edited.bin")?;
        ensure!(bin_stream.kind == StreamKind::NtfsAlternateDataStream);
        ensure!(
            bin_stream.data.as_deref() == Some(expected_bin_zone.as_slice())
        );

        // Verify default AppleReadOptions (read_windows_ads_alongside: false) does not join the companion
        let entity_no_ads =
            FileEntity::from_filesystem(&pan_path, Some(&fixture_dir))?;
        ensure!(
            !entity_no_ads.streams.iter().any(|s| {
                s.name.as_ref().is_some_and(|n| {
                    n.as_bytes().as_ref() == b"Zone.Identifier"
                })
            }),
            "Zone.Identifier should not be joined when read_windows_ads_alongside is false"
        );

        // Materialize with ForceWindowsAds into a fresh directory and verify companion creation
        let temp = tempfile::tempdir()?;
        let dest_pan = temp.path().join("example2 with lemurs.pan");
        std::fs::write(&dest_pan, std::fs::read(&pan_path)?)?;
        let sandbox = SandboxableDir::open(temp.path())?;
        let written = write_windows_ads_companions(
            &entity_pan,
            &dest_pan,
            &sandbox,
            ExistingEntryPolicy::Refuse,
            true,
            &crate::streams::FilesystemStreamSource,
        )?;
        let expected_companion =
            temp.path().join("example2 with lemurs.pan:Zone.Identifier");
        ensure!(written == vec![expected_companion.clone()]);
        ensure!(std::fs::read(&expected_companion)? == expected_pan_zone);
        ensure!(
            write_windows_ads_companions(
                &entity_pan,
                &dest_pan,
                &sandbox,
                ExistingEntryPolicy::Refuse,
                true,
                &crate::streams::FilesystemStreamSource,
            )
            .is_err(),
            "Refuse policy must reject overwriting existing Windows ADS companion"
        );
        write_windows_ads_companions(
            &entity_pan,
            &dest_pan,
            &sandbox,
            ExistingEntryPolicy::Replace,
            true,
            &crate::streams::FilesystemStreamSource,
        )?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_windows_ads_stream_name_cleaning_collisions_and_directory_companions()
    -> Result<()> {
        use crate::streams::AttachedStreamSource;
        let temp = tempfile::tempdir()?;
        let src_dir = temp.path().join("src");
        let dest_dir_path = temp.path().join("dest");
        std::fs::create_dir_all(&src_dir)?;
        std::fs::create_dir_all(&dest_dir_path)?;

        // 1. Directory with an alongside `<dirname>:Zone.Identifier` companion
        let sub_dir = src_dir.join("my_folder");
        std::fs::create_dir(&sub_dir)?;
        let dir_zone_bytes = b"[ZoneTransfer]\r\nZoneId=3\r\n";
        std::fs::write(
            src_dir.join("my_folder:Zone.Identifier"),
            dir_zone_bytes,
        )?;

        let ads_opts = AppleReadOptions {
            read_windows_ads_alongside: true,
            ..Default::default()
        };
        let dir_entity = FileEntity::from_filesystem_with_apple_options(
            &sub_dir,
            Some(&src_dir),
            &ads_opts,
        )?;
        ensure!(dir_entity.is_dir());
        let dir_stream = dir_entity
            .streams
            .iter()
            .find(|s| {
                s.name.as_ref().is_some_and(|n| {
                    n.to_string_lossy().contains("Zone.Identifier")
                })
            })
            .context("Directory must join my_folder:Zone.Identifier stream")?;
        let mut dir_stream_reader =
            crate::streams::FilesystemStreamSource.open(dir_stream)?;
        let mut actual_dir_zone = Vec::new();
        std::io::Read::read_to_end(
            &mut dir_stream_reader,
            &mut actual_dir_zone,
        )?;
        ensure!(actual_dir_zone.as_slice() == dir_zone_bytes);

        // Materialize directory with ForceWindowsAds
        let dest_sandbox = SandboxableDir::open(&dest_dir_path)?;
        let mat_opts = crate::materializer::MaterializeOptions {
            strict_lossless: false,
            apple_write_mode: AppleWriteMode::ForceWindowsAds,
            ..Default::default()
        };
        let dir_receipt = crate::materializer::materialize_entity(
            &dir_entity,
            None,
            &dest_sandbox,
            &mat_opts,
        )?;
        ensure!(
            dir_receipt.destination_path == dest_dir_path.join("my_folder")
        );
        ensure!(
            std::fs::read(dest_dir_path.join("my_folder:Zone.Identifier"))?
                == dir_zone_bytes
        );
        crate::verifier::verify_materialized_entity(
            &dir_receipt.destination_path,
            &dir_entity,
            false,
        )?;

        // 2. Unrepresentable and colliding stream names:
        //    - slash/backslash (`a/b`, `a\b` -> collide on `a⌿b`!)
        //    - NUL and colon (`bad\0:name`)
        //    - invalid UTF-8 binary bytes (`bin\xff\xfe`)
        //    - unnamed non-resource-fork stream (`None`)
        let src_file = src_dir.join("sample.txt");
        std::fs::write(&src_file, b"hello")?;
        let mut entity =
            FileEntity::from_filesystem(&src_file, Some(&src_dir))?;
        entity.streams = vec![
            AttachedStream::from_data(
                Some(crate::streams::StreamName::from_bytes(b"a/b")),
                StreamKind::NtfsAlternateDataStream,
                b"slash-stream".to_vec(),
            )?,
            AttachedStream::from_data(
                Some(crate::streams::StreamName::from_bytes(b"a\\b")),
                StreamKind::NtfsAlternateDataStream,
                b"backslash-stream".to_vec(),
            )?,
            AttachedStream::from_data(
                Some(crate::streams::StreamName::from_bytes(b"bad\0:name")),
                StreamKind::NtfsAlternateDataStream,
                b"nul-colon-stream".to_vec(),
            )?,
            AttachedStream::from_data(
                Some(crate::streams::StreamName::from_bytes(b"bin\xff\xfe")),
                StreamKind::NtfsAlternateDataStream,
                b"binary-name-stream".to_vec(),
            )?,
            AttachedStream::from_data(
                None,
                StreamKind::NtfsAlternateDataStream,
                b"unnamed-stream".to_vec(),
            )?,
        ];

        // In strict_lossless mode, materialization MUST fail on each unrepresentable stream
        let strict_opts = crate::materializer::MaterializeOptions {
            strict_lossless: true,
            apple_write_mode: AppleWriteMode::ForceWindowsAds,
            ..Default::default()
        };
        let mut payload =
            crate::payload::MemoryPayloadSource::new(b"hello".to_vec())?;
        ensure!(
            crate::materializer::materialize_entity(
                &entity,
                Some(&mut payload),
                &dest_sandbox,
                &strict_opts,
            )
            .is_err(),
            "Strict lossless mode must reject unrepresentable Windows ADS stream names"
        );

        // In best-effort mode (`strict_lossless: false`), materialization MUST clean & disambiguate
        // all 5 streams, record adaptations, and pass verification!
        let mut payload =
            crate::payload::MemoryPayloadSource::new(b"hello".to_vec())?;
        let receipt = crate::materializer::materialize_entity(
            &entity,
            Some(&mut payload),
            &dest_sandbox,
            &mat_opts,
        )?;
        ensure!(receipt.stream_adaptations.len() == 5);
        ensure!(!receipt.warnings.is_empty());

        let mut recorded_entity = entity.clone();
        receipt.apply_stream_adaptations(&mut recorded_entity);
        for stream in &recorded_entity.streams {
            ensure!(
                stream.entity.metadata.materialized_stream_name().is_some(),
                "Adapted stream must record materialized.stream_name in metadata"
            );
            ensure!(
                stream
                    .entity
                    .metadata
                    .materialized_relative_path()
                    .is_some(),
                "Adapted stream must record materialized.relative_path in metadata"
            );
        }

        // Verify both with recorded_entity (as stored in journal) and raw entity (best-effort)
        crate::verifier::verify_materialized_entity(
            &receipt.destination_path,
            &recorded_entity,
            false,
        )?;
        crate::verifier::verify_materialized_entity(
            &receipt.destination_path,
            &entity,
            false,
        )?;

        // 3. Overlong base filename (255 bytes) + stream in best-effort mode must truncate base
        //    filename so `<base>:<stream>` fits within 255 bytes.
        let mut long_entity = entity.clone();
        let long_name = "L".repeat(255);
        long_entity.identity.relative_path = Some(PathBuf::from(&long_name));
        long_entity.streams = vec![AttachedStream::from_data(
            Some(crate::streams::StreamName::from_bytes(b"Zone.Identifier")),
            StreamKind::NtfsAlternateDataStream,
            b"zone-for-long".to_vec(),
        )?];
        let mut payload =
            crate::payload::MemoryPayloadSource::new(b"hello".to_vec())?;
        ensure!(
            crate::materializer::materialize_entity(
                &long_entity,
                Some(&mut payload),
                &dest_sandbox,
                &strict_opts,
            )
            .is_err(),
            "Strict lossless mode must reject >255 byte combined companion filename"
        );
        let mut payload =
            crate::payload::MemoryPayloadSource::new(b"hello".to_vec())?;
        let long_receipt = crate::materializer::materialize_entity(
            &long_entity,
            Some(&mut payload),
            &dest_sandbox,
            &mat_opts,
        )?;
        let mat_base_len = long_receipt
            .destination_path
            .file_name()
            .unwrap()
            .as_encoded_bytes()
            .len();
        ensure!(
            mat_base_len + 1 + "Zone.Identifier".len()
                <= crate::clean_name::MAX_FILENAME_BYTES
        );
        crate::verifier::verify_materialized_entity(
            &long_receipt.destination_path,
            &long_entity,
            false,
        )?;

        Ok(())
    }
}
