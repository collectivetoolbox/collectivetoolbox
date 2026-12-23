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

//! Unix extended-attribute / macOS resource-fork and Windows ADS filesystem readers, writers, and stream removers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[cfg(unix)]
fn is_hfs_default_symlink_finder_info(name_bytes: &[u8], val: &[u8]) -> bool {
    name_bytes == b"com.apple.FinderInfo"
        && val.len() == 32
        && val.get(..8) == Some(b"slnkrhap".as_slice())
        && val
            .get(8..)
            .is_some_and(|rest| rest.iter().all(|&b| b == 0))
}

/// Reads all extended attributes, resource forks, and security labels from `path`.
#[cfg(unix)]
pub fn read_and_hash_streams(path: &Path) -> Result<Vec<AttachedStream>> {
    let mut streams = Vec::new();

    let xattr_names = match xattr::list(path) {
        Ok(iter) => iter,
        Err(e) => {
            if e.raw_os_error() == Some(nix::libc::ENOTSUP)
                || e.raw_os_error() == Some(nix::libc::EOPNOTSUPP)
            {
                return Ok(streams);
            }
            if e.raw_os_error() == Some(nix::libc::EPERM)
                && let Ok(meta) = std::fs::symlink_metadata(path)
            {
                let ft = meta.file_type();
                if !ft.is_file() && !ft.is_dir() && !ft.is_symlink() {
                    return Ok(streams);
                }
            }
            return Err(e).with_context(|| {
                format!("Failed to list xattrs/streams for {}", path.display())
            });
        }
    };

    let mut is_symlink_cached: Option<bool> = None;

    for name_os in xattr_names {
        let name_bytes = name_os.as_bytes().to_vec();
        let val = match xattr::get(path, &name_os) {
            Ok(Some(v)) => v,
            Ok(None) => anyhow::bail!(
                "Stream {:?} disappeared while reading {}",
                name_os,
                path.display()
            ),
            Err(e) => {
                return Err(e).with_context(|| {
                    format!(
                        "Failed to read stream {:?} on {}",
                        String::from_utf8_lossy(&name_bytes),
                        path.display()
                    )
                });
            }
        };

        if is_hfs_default_symlink_finder_info(&name_bytes, &val) {
            let is_symlink = match is_symlink_cached {
                Some(v) => v,
                None => {
                    let v = std::fs::symlink_metadata(path)
                        .is_ok_and(|m| m.file_type().is_symlink());
                    is_symlink_cached = Some(v);
                    v
                }
            };
            if is_symlink {
                continue;
            }
        }

        let stream_name = StreamName::from_bytes(&name_bytes);
        let kind = StreamKind::infer_from_name(&name_bytes);
        streams.push(AttachedStream::from_data(Some(stream_name), kind, val)?);
    }

    // Sort deterministically by stream name and kind
    streams.sort_by(|a, b| match a.name.cmp(&b.name) {
        std::cmp::Ordering::Equal => a.kind.cmp(&b.kind),
        ord => ord,
    });
    Ok(streams)
}

#[cfg(unix)]
fn is_stream_name_encoding_rejection(err: &std::io::Error) -> bool {
    matches!(err.raw_os_error(), Some(libc::EILSEQ | libc::EINVAL))
}

/// Writes all attached streams (xattrs, resource forks) to `dest`, returning
/// any best-effort adaptation or fallback warnings that were logged.
#[cfg(unix)]
pub fn write_streams_with_warnings(
    dest: &Path,
    target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
) -> Result<Vec<String>> {
    // Reason for fallback: error reporting defaults to actual destination path if no alternate display path provided
    let display_target = target_display_path.unwrap_or(dest);
    let mut warnings = Vec::new();
    let mut names = std::collections::HashSet::new();
    let mut validated = Vec::new();
    for stream in streams {
        let name_os = match &stream.name {
            Some(name) => {
                let (os_name, name_warnings) = name
                    .to_os_string_for_materialization_with_warnings(
                        strict_lossless,
                    )?;
                warnings.extend(name_warnings);
                os_name
            }
            None => match stream.kind {
                // On macOS, com.apple.ResourceFork writes to the resource fork directly.
                // On other Unix platforms, com.apple.ResourceFork stores the resource fork in xattr.
                StreamKind::MacOsResourceFork => {
                    OsString::from(RESOURCE_FORK_XATTR_NAME)
                }
                _ => {
                    if strict_lossless {
                        anyhow::bail!(
                            "Cannot write unnamed non-resource-fork stream to xattr on {}",
                            display_target.display()
                        );
                    }
                    let msg = format!(
                        "Skipping unnamed stream on {} (proceeding best-effort)",
                        display_target.display()
                    );
                    warn_fmt!("Caveat: {msg}");
                    warnings.push(msg);
                    continue;
                }
            },
        };
        anyhow::ensure!(
            names.insert(name_os.clone()),
            "Stream names collide on the destination platform"
        );
        let Some(data) = &stream.data else {
            anyhow::bail!(
                "Stream {:?} on {} has no in-memory payload to write",
                stream.to_string_lossy(),
                display_target.display()
            );
        };

        let FileEntityKind::Regular { size, sha256, .. } = &stream.entity.kind
        else {
            anyhow::bail!("Attached stream is not a regular payload");
        };
        let mut hasher = Sha256Stream::new();
        hasher.update(data);
        anyhow::ensure!(
            u64::try_from(data.len())? == *size && hasher.finalize() == *sha256,
            "Attached stream payload does not match its descriptor: {:?}",
            stream.to_string_lossy()
        );
        validated.push((stream, name_os, data));
    }
    for (stream, name_os, data) in validated {
        if let Err(e) = xattr::set(dest, &name_os, data) {
            if !strict_lossless && is_stream_name_encoding_rejection(&e) {
                let adapted =
                    OsString::from(name_os.to_string_lossy().into_owned());
                if adapted != name_os {
                    anyhow::ensure!(
                        names.insert(adapted.clone()),
                        "Replacement stream names collide on the destination filesystem"
                    );
                    let msg = format!(
                        "Destination rejected stream name encoding {:?} -> {:?} on {}; retrying with replacement characters (best-effort): {e}",
                        name_os.to_string_lossy(),
                        adapted.to_string_lossy(),
                        display_target.display()
                    );
                    warn_fmt!("{msg}");
                    warnings.push(msg);
                    xattr::set(dest, &adapted, data).with_context(|| format!(
                        "Destination also rejected adapted stream name {adapted:?} on {}",
                        display_target.display(),
                    ))?;
                    continue;
                }
            }
            let stream_size = data.len();
            if strict_lossless {
                anyhow::bail!(
                    "Target filesystem failed to store stream {:?} ({} bytes) on {} (error: {}). It may be too large for the OS or filesystem. Data would be lost.",
                    stream.to_string_lossy(),
                    stream_size,
                    display_target.display(),
                    e
                );
            }
            let msg = format!(
                "Target filesystem cannot store extended attribute {:?} ({} bytes) on {}: {} (it may be too large for the OS or filesystem; proceeding best-effort)",
                stream.to_string_lossy(),
                stream_size,
                display_target.display(),
                e
            );
            warn_fmt!("Caveat: {msg}");
            warnings.push(msg);
        }
    }
    Ok(warnings)
}

/// Writes attached bodies from the caller's source before file publication.
pub fn write_streams_from_source(
    dest: &Path,
    target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
    source: &dyn AttachedStreamSource,
) -> Result<()> {
    let _warnings = write_streams_from_source_with_warnings(
        dest,
        target_display_path,
        streams,
        strict_lossless,
        source,
    )?;
    Ok(())
}

/// Writes attached bodies from the caller's source before file publication,
/// returning any best-effort adaptation or fallback warnings that were logged.
pub fn write_streams_from_source_with_warnings(
    dest: &Path,
    target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
    source: &dyn AttachedStreamSource,
) -> Result<Vec<String>> {
    if streams.iter().all(|stream| stream.data.is_some()) {
        return write_streams_with_warnings(
            dest,
            target_display_path,
            streams,
            strict_lossless,
        );
    }
    #[cfg(windows)]
    return windows::write_windows_streams_from_source_with_warnings(
        dest,
        streams,
        strict_lossless,
        source,
    );
    #[cfg(not(windows))]
    {
        let mut names = std::collections::HashSet::new();
        for stream in streams {
            let name = match &stream.name {
                Some(name) => {
                    name.to_os_string_for_materialization(strict_lossless)?
                }
                None if stream.kind == StreamKind::MacOsResourceFork => {
                    OsString::from(RESOURCE_FORK_XATTR_NAME)
                }
                None => {
                    ensure!(
                        !strict_lossless,
                        "Cannot write unnamed attached stream"
                    );
                    continue;
                }
            };
            ensure!(
                names.insert(name),
                "Stream names collide on the destination platform"
            );
        }
        let mut warnings = Vec::new();
        for stream in streams {
            let mut reader = source.open(stream)?;
            warnings.extend(write_stream_from_reader_with_warnings(
                dest,
                stream,
                &mut reader,
                strict_lossless,
            )?);
        }
        Ok(warnings)
    }
}

/// Writes a single attached stream from a reader to its native destination.
#[cfg(unix)]
pub fn write_stream_from_reader<R: std::io::Read>(
    dest: &Path,
    stream: &AttachedStream,
    reader: &mut R,
    strict_lossless: bool,
) -> Result<()> {
    let _warnings = write_stream_from_reader_with_warnings(
        dest,
        stream,
        reader,
        strict_lossless,
    )?;
    Ok(())
}

/// Writes a single attached stream from a reader to its native destination,
/// returning any best-effort adaptation or fallback warnings that were logged.
#[cfg(unix)]
pub fn write_stream_from_reader_with_warnings<R: std::io::Read>(
    dest: &Path,
    stream: &AttachedStream,
    reader: &mut R,
    strict_lossless: bool,
) -> Result<Vec<String>> {
    let FileEntityKind::Regular { size, sha256, .. } = &stream.entity.kind
    else {
        anyhow::bail!("Attached stream is not a regular payload");
    };
    let mut warnings = Vec::new();
    let mut hasher = Sha256Stream::new();
    let name_os = match &stream.name {
        Some(name) => {
            let (os_name, name_warnings) = name
                .to_os_string_for_materialization_with_warnings(
                    strict_lossless,
                )?;
            warnings.extend(name_warnings);
            os_name
        }
        None => {
            if stream.kind == StreamKind::MacOsResourceFork {
                OsString::from(RESOURCE_FORK_XATTR_NAME)
            } else {
                if strict_lossless {
                    anyhow::bail!(
                        "Cannot write unnamed non-resource-fork stream to {}",
                        dest.display()
                    );
                }
                let msg = format!(
                    "Skipping unnamed stream on {} (proceeding best-effort)",
                    dest.display()
                );
                warn_fmt!("Caveat: {msg}");
                warnings.push(msg);
                return Ok(warnings);
            }
        }
    };

    #[cfg(target_os = "macos")]
    if stream.kind == StreamKind::MacOsResourceFork {
        use std::io::Write;
        let rsrc_path = dest.join("..namedfork/rsrc");
        if let Ok(mut file) =
            std::fs::OpenOptions::new().write(true).open(&rsrc_path)
        {
            let mut buf = [0_u8; 64 * 1024];
            let mut total_written = 0_u64;
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                let chunk = buf.get(..n).context("Invalid slice range")?;
                hasher.update(chunk);
                total_written = total_written
                    .checked_add(u64::try_from(n)?)
                    .context("Stream size overflow")?;
                file.write_all(chunk)?;
            }
            anyhow::ensure!(
                total_written == *size && hasher.finalize() == *sha256,
                "Stream payload does not match descriptor: {:?}",
                stream.to_string_lossy()
            );
            return Ok(warnings);
        }
    }

    #[cfg(target_os = "linux")]
    ensure!(
        *size <= LINUX_XATTR_SIZE_MAX,
        "Attached stream exceeds the Linux xattr limit"
    );
    let mut data = Vec::new();
    data.try_reserve_exact(usize::try_from(*size)?)?;
    let mut buf = [0_u8; 64 * 1024];
    let mut total_read = 0_u64;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk = buf.get(..n).context("Invalid slice range")?;
        hasher.update(chunk);
        total_read = total_read
            .checked_add(u64::try_from(n)?)
            .context("Stream size overflow")?;
        ensure!(total_read <= *size, "Stream grew during restoration");
        data.extend_from_slice(chunk);
    }
    anyhow::ensure!(
        total_read == *size && hasher.finalize() == *sha256,
        "Stream payload does not match descriptor: {:?}",
        stream.to_string_lossy()
    );
    let stream_size = data.len();
    if let Err(e) = xattr::set(dest, &name_os, &data) {
        if !strict_lossless && is_stream_name_encoding_rejection(&e) {
            let adapted =
                OsString::from(name_os.to_string_lossy().into_owned());
            if adapted != name_os {
                let msg = format!(
                    "Destination rejected stream name encoding {:?} -> {:?} on {}; retrying with replacement characters (best-effort): {e}",
                    name_os.to_string_lossy(),
                    adapted.to_string_lossy(),
                    dest.display()
                );
                warn_fmt!("{msg}");
                warnings.push(msg);
                xattr::set(dest, &adapted, &data).with_context(|| format!(
                    "Destination also rejected adapted stream name {adapted:?} on {}",
                    dest.display(),
                ))?;
                return Ok(warnings);
            }
        }
        if strict_lossless {
            anyhow::bail!(
                "Target filesystem failed to store stream {:?} ({} bytes) on {}: {e} (it may be too large for the OS or filesystem). Data would be lost.",
                stream.to_string_lossy(),
                stream_size,
                dest.display()
            );
        }
        let msg = format!(
            "Target filesystem cannot store extended attribute {:?} ({} bytes) on {}: {e} (it may be too large for the OS or filesystem; best-effort)",
            stream.to_string_lossy(),
            stream_size,
            dest.display()
        );
        warn_fmt!("Caveat: {msg}");
        warnings.push(msg);
    }
    Ok(warnings)
}

/// Writes a single attached stream directly from a `Read` stream to disk without buffering
/// the entire payload in memory.
#[cfg(windows)]
pub fn write_stream_from_reader<R: std::io::Read>(
    dest: &Path,
    stream: &AttachedStream,
    reader: &mut R,
    strict_lossless: bool,
) -> Result<()> {
    let _warnings = write_stream_from_reader_with_warnings(
        dest,
        stream,
        reader,
        strict_lossless,
    )?;
    Ok(())
}

/// Writes a single attached stream directly from a `Read` stream to disk,
/// returning any best-effort adaptation or fallback warnings that were logged.
#[cfg(windows)]
pub fn write_stream_from_reader_with_warnings<R: std::io::Read>(
    dest: &Path,
    stream: &AttachedStream,
    reader: &mut R,
    strict_lossless: bool,
) -> Result<Vec<String>> {
    windows::write_windows_stream_from_reader_with_warnings(
        dest,
        stream,
        reader,
        strict_lossless,
    )
}

/// Writes a single attached stream directly from a `Read` stream to disk without buffering
/// the entire payload in memory.
#[cfg(not(any(unix, windows)))]
pub fn write_stream_from_reader<R: std::io::Read>(
    _dest: &Path,
    _stream: &AttachedStream,
    _reader: &mut R,
    _strict_lossless: bool,
) -> Result<()> {
    Ok(())
}

/// Writes a single attached stream directly from a `Read` stream to disk,
/// returning any best-effort adaptation or fallback warnings that were logged.
#[cfg(not(any(unix, windows)))]
pub fn write_stream_from_reader_with_warnings<R: std::io::Read>(
    _dest: &Path,
    _stream: &AttachedStream,
    _reader: &mut R,
    _strict_lossless: bool,
) -> Result<Vec<String>> {
    Ok(Vec::new())
}

/// Writes all attached streams (NTFS alternate data streams) to `dest`.
#[cfg(windows)]
pub fn write_streams(
    dest: &Path,
    _target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
) -> Result<()> {
    let _warnings =
        write_streams_with_warnings(dest, None, streams, strict_lossless)?;
    Ok(())
}

/// Writes all attached streams (NTFS alternate data streams) to `dest`,
/// returning any best-effort adaptation or fallback warnings that were logged.
#[cfg(windows)]
pub fn write_streams_with_warnings(
    dest: &Path,
    _target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
) -> Result<Vec<String>> {
    windows::write_windows_streams_with_warnings(dest, streams, strict_lossless)
}

/// Writes all attached streams (xattrs, resource forks) to `dest`.
#[cfg(not(any(unix, windows)))]
pub fn write_streams(
    dest: &Path,
    target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
) -> Result<()> {
    let _warnings = write_streams_with_warnings(
        dest,
        target_display_path,
        streams,
        strict_lossless,
    )?;
    Ok(())
}

/// Writes all attached streams (xattrs, resource forks) to `dest`,
/// returning any best-effort adaptation or fallback warnings that were logged.
#[cfg(not(any(unix, windows)))]
pub fn write_streams_with_warnings(
    _dest: &Path,
    _target_display_path: Option<&Path>,
    streams: &[AttachedStream],
    strict_lossless: bool,
) -> Result<Vec<String>> {
    let mut warnings = Vec::new();
    if !streams.is_empty() {
        if strict_lossless {
            anyhow::bail!("Target platform does not support xattrs/streams");
        }
        let msg = "Target platform does not support xattrs/streams (proceeding best-effort)".to_string();
        warn_fmt!("Caveat: {msg}");
        warnings.push(msg);
    }
    Ok(warnings)
}

/// Remove an attached stream/xattr from `path`.
pub fn remove_stream(path: &Path, name: &std::ffi::OsStr) -> Result<()> {
    #[cfg(unix)]
    {
        xattr::remove(path, name)?;
        Ok(())
    }
    #[cfg(windows)]
    {
        windows::remove_windows_stream(path, name)
    }
    #[cfg(not(any(unix, windows)))]
    {
        anyhow::bail!(
            "Removing stream {name:?} is unsupported on this platform: {}",
            path.display()
        )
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
    use crate::*;
    use crate::streams::tests::{is_pre_darwin8_without_named_xattrs, is_rhapsody_without_hfs_forks};
    use std::fs;


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_raw_encoded_stream_names_are_replicated_when_supported()
    -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("file");
        fs::write(&path, b"main")?;
        for name in [
            StreamName::from_encoded(
                FormatId::Wtf8,
                b"user.raw\xed\xa0".to_vec(),
            )?,
            StreamName::from_encoded(
                FormatId::DcIntegerList,
                b"user.oddx".to_vec(),
            )?,
            StreamName::from_windows_utf16(&[117, 115, 101, 114, 46, 0xd800]),
        ] {
            let stream = AttachedStream::from_data(
                Some(name.clone()),
                StreamKind::ExtendedAttribute,
                b"metadata".to_vec(),
            )?;
            let native = name.to_os_string()?;
            match write_streams(
                &path,
                None,
                std::slice::from_ref(&stream),
                true,
            ) {
                Ok(()) => {
                    ensure!(
                        xattr::get(&path, &native)?.as_deref()
                            == Some(&b"metadata"[..]),
                        "Destination changed raw stream payload"
                    );
                    let streams = read_and_hash_streams(&path)?;
                    ensure!(
                        streams.iter().any(|stream| stream
                            .name
                            .as_ref()
                            .is_some_and(|actual| actual.as_bytes().as_ref()
                                == native.as_encoded_bytes())),
                        "Destination changed raw stream name"
                    );
                    remove_stream(&path, &native)?;
                }
                Err(error) => {
                    if is_pre_darwin8_without_named_xattrs()
                        && format!("{error:#}").contains("Operation not supported")
                    {
                        let warnings = write_streams_with_warnings(
                            &path,
                            None,
                            std::slice::from_ref(&stream),
                            false,
                        )?;
                        ensure!(
                            warnings.iter().any(|w| w.contains("Operation not supported")),
                            "Expected best-effort xattr caveat warning on pre-Darwin-8"
                        );
                        continue;
                    }
                    ensure!(
                        native.to_str().is_none(),
                        "Valid UTF-8 stream name failed unexpectedly: {error:#}"
                    );
                    write_streams(
                        &path,
                        None,
                        std::slice::from_ref(&stream),
                        false,
                    )?;
                    let adapted =
                        OsString::from(native.to_string_lossy().into_owned());
                    ensure!(
                        xattr::get(&path, &adapted)?.as_deref()
                            == Some(&b"metadata"[..]),
                        "Best-effort stream name adaptation lost payload"
                    );
                    remove_stream(&path, &adapted)?;
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_unrepresentable_stream_names_adapt_only_in_best_effort()
    -> Result<()> {
        let name = StreamName::from_bytes(b"user.\0name");
        ensure!(
            name.to_os_string().is_err(),
            "NUL stream name was accepted losslessly"
        );
        ensure!(
            name.to_os_string_for_materialization(false)?
                == OsStr::new("user.\u{fffd}name"),
            "Best-effort stream name was not adapted"
        );
        ensure!(
            name.as_bytes().as_ref() == b"user.\0name",
            "Source stream name changed"
        );
        #[cfg(windows)]
        {
            let historical = StreamName::from_encoded(
                FormatId::DcIntegerList,
                vec![97, 0, 255],
            )?;
            ensure!(
                historical.to_os_string().is_err(),
                "Odd UTF-16 payload was accepted losslessly"
            );
            ensure!(
                historical.to_os_string_for_materialization(false)?
                    == OsStr::new("a\u{fffd}"),
                "Odd historical UTF-16 was not adapted"
            );
            let historical_surrogate = StreamName::from_encoded(
                FormatId::DcIntegerList,
                vec![0, 216, 255],
            )?;
            use std::os::windows::ffi::OsStrExt;
            ensure!(
                historical_surrogate
                    .to_os_string_for_materialization(false)?
                    .encode_wide()
                    .collect::<Vec<_>>()
                    == vec![0xd800, 0xfffd],
                "Best-effort adaptation discarded a representable UTF-16 surrogate"
            );
            let surrogate = StreamName::from_bytes(b"\xed\xa0\x80");
            ensure!(
                surrogate.to_os_string()?.encode_wide().collect::<Vec<_>>()
                    == vec![0xd800],
                "Windows-native surrogate was not preserved"
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_best_effort_stream_adaptation_is_audited_and_collision_checked()
    -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("file");
        fs::write(&path, b"main")?;
        let name = StreamName::from_bytes(b"user.\0name");
        let stream = AttachedStream::from_data(
            Some(name.clone()),
            StreamKind::ExtendedAttribute,
            b"metadata".to_vec(),
        )?;
        ensure!(
            write_streams(&path, None, std::slice::from_ref(&stream), true)
                .is_err()
        );
        write_streams(&path, None, std::slice::from_ref(&stream), false)?;
        if is_pre_darwin8_without_named_xattrs() {
            // Pre-Darwin-8 kernels lack arbitrary user.* xattrs; materialize
            // the adapted companion stream so audit_entity still exercises
            // best-effort NUL -> U+FFFD name matching end-to-end.
            let adapted = stream
                .name
                .as_ref()
                .unwrap()
                .canonicalize_native_for_materialization(false)?
                .to_native_os_string()?;
            let mut companion_os = path.file_name().unwrap().to_os_string();
            companion_os.push(":");
            companion_os.push(&adapted);
            fs::write(temp.path().join(companion_os), b"metadata")?;
        } else {
            ensure!(
                xattr::get(&path, "user.\u{fffd}name")?.as_deref()
                    == Some(&b"metadata"[..])
            );
        }
        let mut entity = FileEntity::from_filesystem(&path, None)?;
        entity.streams = vec![stream.clone()];
        let options = EntityAuditOptions {
            best_effort: true,
            ..Default::default()
        };
        ensure!(
            !audit_entity(&path, &entity, &options)?
                .iter()
                .any(|diff| matches!(diff, DiffKind::StreamMismatch { .. })),
            "Audit did not recognize best-effort adapted name"
        );
        let mut collision = stream.clone();
        collision.name = Some(StreamName::from_str("user.\u{fffd}name"));
        ensure!(
            write_streams(&path, None, &[stream, collision], false).is_err(),
            "Replacement stream-name collision was accepted"
        );
        ensure!(
            name.as_bytes().as_ref() == b"user.\0name",
            "Source name changed"
        );
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_best_effort_audit_accepts_filesystem_replacement_but_not_corruption()
    -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("file");
        fs::write(&path, b"main")?;
        let companion_fallback =
            if let Err(err) = xattr::set(&path, "user.\u{fffd}", b"metadata") {
                if is_pre_darwin8_without_named_xattrs()
                    && err.raw_os_error() == Some(nix::libc::ENOTSUP)
                {
                    let companion = temp.path().join("file:user.\u{fffd}");
                    fs::write(&companion, b"metadata")?;
                    Some(companion)
                } else {
                    return Err(err.into());
                }
            } else {
                None
            };
        let mut entity = FileEntity::from_filesystem(&path, None)?;
        entity.streams = vec![AttachedStream::from_data(
            Some(StreamName::from_bytes(b"user.\xff")),
            StreamKind::ExtendedAttribute,
            b"metadata".to_vec(),
        )?];
        let strict = EntityAuditOptions::default();
        ensure!(
            audit_entity(&path, &entity, &strict)?
                .iter()
                .any(|diff| matches!(diff, DiffKind::StreamMismatch { .. })),
            "Strict audit accepted a replacement-encoded name"
        );
        let best_effort = EntityAuditOptions {
            best_effort: true,
            ..Default::default()
        };
        ensure!(
            !audit_entity(&path, &entity, &best_effort)?
                .iter()
                .any(|diff| matches!(diff, DiffKind::StreamMismatch { .. })),
            "Best-effort audit rejected a replacement-encoded name"
        );
        if let Some(ref companion) = companion_fallback {
            fs::write(companion, b"corrupted")?;
        } else {
            xattr::set(&path, "user.\u{fffd}", b"corrupted")?;
        }
        ensure!(
            audit_entity(&path, &entity, &best_effort)?.iter().any(
                |diff| matches!(
                    diff,
                    DiffKind::StreamMismatch {
                        details: StreamDiffKind::DigestMismatch { .. },
                        ..
                    }
                )
            ),
            "Replacement-name adaptation hid payload corruption"
        );
        Ok(())
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn test_windows_stream_capture_retains_unpaired_surrogate() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"main payload").unwrap();
        let mut units = vec![0x003a, 0xd800];
        units.extend(":$DATA".encode_utf16());
        let stream = AttachedStream::from_data(
            Some(StreamName::from_windows_utf16(&units)),
            StreamKind::NtfsAlternateDataStream,
            b"stream payload".to_vec(),
        )
        .unwrap();
        let assert_stream_roundtrip = || {
            let mut encoded = ctb_formats_dcstring::DcMstring::new();
            stream.encode_dc_mixed(&mut encoded).unwrap();
            let restored = encoded
                .decode::<AttachedStream>(
                    &ctb_formats_dcstring::DcProjectionPolicy::strict(),
                )
                .unwrap();
            assert_eq!(restored.name, stream.name);
            assert_eq!(restored.kind, stream.kind);
            assert_eq!(restored.data, stream.data);
            assert_eq!(restored.entity.kind, stream.entity.kind);
            assert_eq!(
                restored.entity.metadata.warnings,
                stream.entity.metadata.warnings
            );
            assert_eq!(
                restored.entity.metadata.errors,
                stream.entity.metadata.errors
            );
            let mut reencoded = ctb_formats_dcstring::DcMstring::new();
            restored.encode_dc_mixed(&mut reencoded).unwrap();
            assert_eq!(encoded, reencoded);
        };
        assert_stream_roundtrip();
        for strict_lossless in [true, false] {
            match write_streams(
                &path,
                None,
                std::slice::from_ref(&stream),
                strict_lossless,
            ) {
                Ok(()) => {
                    let streams = read_and_hash_streams(&path).unwrap();
                    if !strict_lossless && environment::is_wine() {
                        assert!(streams.is_empty());
                    } else {
                        assert_eq!(streams.len(), 1);
                        assert_eq!(streams[0].name, stream.name);
                        assert!(streams[0].data.is_none());
                        assert_eq!(streams[0].entity.kind, stream.entity.kind);
                        let mut reader =
                            FilesystemStreamSource.open(&streams[0]).unwrap();
                        let mut digest = Sha256Stream::new();
                        std::io::copy(&mut reader, &mut digest).unwrap();
                        assert_eq!(
                            digest.finalize(),
                            ctb_formats_checksum::sha256(
                                stream.data.as_ref().unwrap()
                            )
                        );
                    }
                }
                Err(error) => {
                    assert!(
                        environment::is_wine(),
                        "Unexpected native stream failure: {error:#}"
                    );
                    let native_error =
                        error.downcast_ref::<std::io::Error>().unwrap();
                    assert_eq!(native_error.raw_os_error(), Some(2));
                    assert!(
                        error
                            .to_string()
                            .contains("Windows alternate data stream")
                    );
                    assert!(error.to_string().contains("55296"));
                    assert!(read_and_hash_streams(&path).unwrap().is_empty());
                }
            }
            assert_eq!(fs::read(&path).unwrap(), b"main payload");
            assert_stream_roundtrip();
        }
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn test_windows_stream_batches_validate_before_writing() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"main payload").unwrap();
        let valid = AttachedStream::from_data(
            Some(StreamName::from_str(":safe:$DATA")),
            StreamKind::NtfsAlternateDataStream,
            b"stream payload".to_vec(),
        )
        .unwrap();
        let mut tampered = valid.clone();
        tampered.name = Some(StreamName::from_str(":tampered:$DATA"));
        tampered.data = Some(b"tampered".to_vec());
        let mut missing = valid.clone();
        missing.name = Some(StreamName::from_str(":missing:$DATA"));
        missing.data = None;
        let mut unnamed = valid.clone();
        unnamed.name = Some(StreamName::from_str("::$DATA"));
        let mut traversal = valid.clone();
        traversal.name = Some(StreamName::from_str("..\\other"));
        let mut nul = valid.clone();
        nul.name = Some(StreamName::from_windows_utf16(&[58, 0, 65]));
        let mut alias = valid.clone();
        alias.name = Some(StreamName::from_str("SAFE"));
        for (invalid, expected, strict_only) in [
            (tampered, "payload does not match its descriptor", false),
            (missing, "has no payload source", false),
            (unnamed, "cannot overwrite the unnamed data fork", false),
            (
                traversal,
                "Invalid Windows alternate data stream name",
                true,
            ),
            (nul.clone(), "Stream name contains a NUL", true),
            (valid.clone(), "Stream names collide", false),
            (alias, "Stream names collide", false),
        ] {
            for strict_lossless in [false, true] {
                if strict_only && !strict_lossless {
                    continue;
                }
                let error = write_streams(
                    &path,
                    None,
                    &[valid.clone(), invalid.clone()],
                    strict_lossless,
                )
                .unwrap_err();
                assert!(error.to_string().contains(expected), "{error:#}");
                assert_eq!(fs::read(&path).unwrap(), b"main payload");
                assert!(read_and_hash_streams(&path).unwrap().is_empty());
            }
        }
        // In best-effort mode, NUL is adapted with replacement character U+FFFD
        assert!(
            write_streams(&path, None, &[valid.clone(), nul], false).is_ok()
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_portable_stream_name_recreation_and_collision() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"payload").unwrap();
        if let Err(err) = xattr::set(&path, "user.portable", b"metadata") {
            assert!(
                is_pre_darwin8_without_named_xattrs()
                    && err.raw_os_error() == Some(nix::libc::ENOTSUP),
                "Unexpected xattr::set failure: {err}"
            );
            let mut stream = AttachedStream::from_data(
                Some(StreamName::from_windows_utf16(
                    &"user.portable".encode_utf16().collect::<Vec<_>>(),
                )),
                StreamKind::ExtendedAttribute,
                b"metadata".to_vec(),
            )
            .unwrap();
            let mut duplicate = stream.clone();
            duplicate.name = Some(StreamName::from_str("user.portable"));
            assert!(
                crate::streams::write_streams(
                    &path,
                    None,
                    &[stream.clone(), duplicate],
                    false,
                )
                .is_err()
            );
            stream.name = Some(StreamName::from_windows_utf16(&[0xd800]));
            assert!(
                crate::streams::write_streams(&path, None, &[stream], true)
                    .is_err()
            );
            return;
        }
        let mut entity = FileEntity::from_filesystem(&path, None).unwrap();
        entity.streams[0].name = Some(StreamName::from_windows_utf16(
            &"user.portable".encode_utf16().collect::<Vec<_>>(),
        ));
        crate::streams::write_streams(&path, None, &entity.streams, true)
            .unwrap();
        let options = EntityAuditOptions {
            best_effort: true,
            ..Default::default()
        };
        let diffs = audit_entity(&path, &entity, &options).unwrap();
        assert!(
            !diffs
                .iter()
                .any(|diff| matches!(diff, DiffKind::StreamMismatch { .. }))
        );
        let mut duplicate = entity.streams[0].clone();
        duplicate.name = Some(StreamName::from_str("user.portable"));
        entity.streams.push(duplicate);
        assert!(
            crate::streams::write_streams(&path, None, &entity.streams, false)
                .is_err()
        );
        audit_entity(&path, &entity, &options).unwrap_err();
        entity.streams[0].name =
            Some(StreamName::from_windows_utf16(&[0xd800]));
        assert!(
            crate::streams::write_streams(&path, None, &entity.streams, true)
                .is_err()
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_nameless_stream_and_resource_fork() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"payload").unwrap();
        let mut entity = FileEntity::from_filesystem(&path, None).unwrap();
        let rsrc_stream = crate::streams::AttachedStream::from_data(
            None,
            crate::streams::StreamKind::MacOsResourceFork,
            b"resource fork contents".to_vec(),
        )
        .unwrap();
        assert_eq!(rsrc_stream.name, None);
        assert_eq!(
            rsrc_stream.kind,
            crate::streams::StreamKind::MacOsResourceFork
        );
        assert_eq!(rsrc_stream.to_string_lossy(), "(resource fork)");

        entity.streams.push(rsrc_stream);
        if let Err(err) =
            crate::streams::write_streams(&path, None, &entity.streams, true)
        {
            assert!(
                is_rhapsody_without_hfs_forks()
                    && format!("{err:#}").contains("Operation not supported"),
                "Unexpected resource fork write failure: {err:#}"
            );
            return;
        }

        let options = EntityAuditOptions {
            best_effort: false,
            ..Default::default()
        };
        let diffs = audit_entity(&path, &entity, &options).unwrap();
        assert!(
            !diffs
                .iter()
                .any(|diff| matches!(diff, DiffKind::StreamMismatch { .. }))
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_stream_corruption_and_special_type_mismatch() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let destination = temp.path().join("destination");
        fs::write(&source, b"payload").unwrap();
        fs::write(&destination, b"old data").unwrap();
        let mut entity = if let Err(err) =
            xattr::set(&source, "user.stream", b"original")
        {
            assert!(
                is_pre_darwin8_without_named_xattrs()
                    && err.raw_os_error() == Some(nix::libc::ENOTSUP),
                "Unexpected xattr::set failure: {err}"
            );
            let mut e = FileEntity::from_filesystem(&source, None).unwrap();
            e.streams.push(
                AttachedStream::from_data(
                    Some(StreamName::from_str("user.stream")),
                    StreamKind::ExtendedAttribute,
                    b"original".to_vec(),
                )
                .unwrap(),
            );
            e
        } else {
            FileEntity::from_filesystem(&source, None).unwrap()
        };
        let mut streams = entity.streams.clone();
        streams[0].data = Some(b"tampered".to_vec());
        assert!(write_streams(&destination, None, &streams, false).is_err());
        if let Err(err) = xattr::get(&destination, "user.stream") {
            assert!(
                is_pre_darwin8_without_named_xattrs()
                    && err.raw_os_error() == Some(nix::libc::ENOTSUP),
                "Unexpected xattr::get failure: {err}"
            );
        } else {
            assert!(xattr::get(&destination, "user.stream").unwrap().is_none());
        }
        entity.kind = FileEntityKind::Fifo;
        assert!(verify_materialized_entity(&source, &entity, false).is_err());
    }


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_hfs_default_symlink_finder_info_detection() {
        let mut default_finfo = [0_u8; 32];
        default_finfo[..8].copy_from_slice(b"slnkrhap");
        assert!(is_hfs_default_symlink_finder_info(
            b"com.apple.FinderInfo",
            &default_finfo,
        ));
        let mut custom_flags = default_finfo;
        custom_flags[9] = 0x04;
        assert!(!is_hfs_default_symlink_finder_info(
            b"com.apple.FinderInfo",
            &custom_flags,
        ));
        assert!(!is_hfs_default_symlink_finder_info(
            b"user.other",
            &default_finfo,
        ));
    }
}
