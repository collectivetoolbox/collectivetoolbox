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

//! Extents, sparse hole discovery, and payload sources.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_checksum::Sha256Stream;
#[cfg(unix)]
use nix::unistd::{Whence, lseek};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
#[cfg(unix)]
use std::os::fd::AsFd;
use std::path::{Path, PathBuf};

/// A contiguous extent within a file, either holding data or representing a hole.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
pub enum Extent {
    /// A region containing written data.
    #[dc(short = 374)]
    Data {
        /// Starting byte offset in file.
        #[dc(short = 376)]
        offset: u64,
        /// Extent length in bytes.
        #[dc(short = 377)]
        length: u64,
    },
    /// A sparse hole containing all zeroes.
    #[dc(short = 375)]
    Hole {
        /// Starting byte offset in file.
        #[dc(short = 376)]
        offset: u64,
        /// Extent length in bytes.
        #[dc(short = 377)]
        length: u64,
    },
}

impl Extent {
    /// Returns the byte offset where this extent begins.
    #[must_use]
    pub const fn offset(&self) -> u64 {
        match *self {
            Self::Data { offset, .. } | Self::Hole { offset, .. } => offset,
        }
    }

    /// Returns the length in bytes of this extent.
    #[must_use]
    pub const fn length(&self) -> u64 {
        match *self {
            Self::Data { length, .. } | Self::Hole { length, .. } => length,
        }
    }

    /// Whether this extent is a sparse hole.
    #[must_use]
    pub const fn is_hole(&self) -> bool {
        matches!(self, Self::Hole { .. })
    }
}

#[cfg(unix)]
use filetime::FileTime;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Discovers the extent map (data and holes) of a file using `SEEK_DATA` / `SEEK_HOLE`.
/// Returns an error if discovery is unsupported, fails, or returns invalid offsets.
#[cfg(unix)]
pub fn get_file_extents<Fd: AsFd>(
    fd: &Fd,
    file_size: u64,
) -> Result<Vec<Extent>> {
    discover_unix_extents(file_size, |offset, whence| lseek(fd, offset, whence))
}

#[cfg(unix)]
fn discover_unix_extents(
    file_size: u64,
    mut seek: impl FnMut(i64, Whence) -> nix::Result<i64>,
) -> Result<Vec<Extent>> {
    if file_size == 0 {
        return Ok(Vec::new());
    }

    let mut extents = Vec::new();
    let mut current_offset: i64 = 0;
    let Ok(size_i64) = i64::try_from(file_size) else {
        anyhow::bail!("File size exceeds i64::MAX");
    };

    while current_offset < size_i64 {
        // Query next data offset
        let next_data = match seek(current_offset, Whence::SeekData) {
            Ok(off) => off,
            Err(nix::errno::Errno::ENXIO) => {
                // No more data in file; the rest is a hole
                let hole_len = size_i64.saturating_sub(current_offset);
                let u_hole_len = u64::try_from(hole_len)?;
                let u_curr = u64::try_from(current_offset)?;
                if u_hole_len > 0 {
                    extents.push(Extent::Hole {
                        offset: u_curr,
                        length: u_hole_len,
                    });
                }
                break;
            }
            Err(e) => {
                return Err(std::io::Error::from(e)).with_context(|| format!("SEEK_DATA failed at offset {current_offset}; sparse layout could not be determined"));
            }
        };

        anyhow::ensure!(
            next_data >= current_offset && next_data < size_i64,
            "SEEK_DATA returned invalid offset {next_data} from {current_offset} for size {size_i64}"
        );

        if next_data > current_offset {
            // Hole between current_offset and next_data
            let hole_len = next_data.saturating_sub(current_offset);
            let u_hole_len = u64::try_from(hole_len)?;
            let u_curr = u64::try_from(current_offset)?;
            extents.push(Extent::Hole {
                offset: u_curr,
                length: u_hole_len,
            });
        }

        // Query next hole offset
        let next_hole = match seek(next_data, Whence::SeekHole) {
            Ok(off) => off,
            Err(nix::errno::Errno::ENXIO) => size_i64,
            Err(e) => {
                return Err(std::io::Error::from(e)).with_context(|| format!("SEEK_HOLE failed at offset {next_data}; sparse layout could not be determined"));
            }
        };
        anyhow::ensure!(
            next_hole > next_data && next_hole <= size_i64,
            "SEEK_HOLE returned invalid offset {next_hole} from {next_data} for size {size_i64}"
        );
        let end_of_data = next_hole;

        let data_len = end_of_data.saturating_sub(next_data);
        let u_data_len = u64::try_from(data_len)?;
        let u_next_data = u64::try_from(next_data)?;
        if u_data_len > 0 {
            extents.push(Extent::Data {
                offset: u_next_data,
                length: u_data_len,
            });
        }

        current_offset = end_of_data;
    }

    Ok(extents)
}

/// Discovers native Windows allocated ranges without reading payload bytes.
#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "DeviceIoControl receives live file handles and aligned initialized range buffers"
)]
pub fn get_file_extents(fd: &File, file_size: u64) -> Result<Vec<Extent>> {
    use std::os::windows::fs::MetadataExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::ERROR_MORE_DATA;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SPARSE_FILE;
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        FILE_ALLOCATED_RANGE_BUFFER, FSCTL_QUERY_ALLOCATED_RANGES,
    };

    if file_size == 0 {
        return Ok(Vec::new());
    }
    if fd.metadata()?.file_attributes() & FILE_ATTRIBUTE_SPARSE_FILE == 0 {
        return Ok(vec![Extent::Data {
            offset: 0,
            length: file_size,
        }]);
    }
    let mut extents = Vec::new();
    let mut cursor = 0_u64;
    while cursor < file_size {
        let query = FILE_ALLOCATED_RANGE_BUFFER {
            FileOffset: i64::try_from(cursor)?,
            Length: i64::try_from(
                file_size
                    .checked_sub(cursor)
                    .context("Invalid range cursor")?,
            )?,
        };
        let mut ranges = [FILE_ALLOCATED_RANGE_BUFFER {
            FileOffset: 0,
            Length: 0,
        }; 128];
        let mut returned = 0_u32;
        // SAFETY: fd owns the live handle; query, ranges, and returned are
        // aligned live buffers of the supplied sizes until the call returns.
        let success = unsafe {
            DeviceIoControl(
                fd.as_raw_handle(),
                FSCTL_QUERY_ALLOCATED_RANGES,
                (&raw const query).cast(),
                u32::try_from(std::mem::size_of_val(&query))?,
                ranges.as_mut_ptr().cast(),
                u32::try_from(std::mem::size_of_val(&ranges))?,
                &raw mut returned,
                std::ptr::null_mut(),
            )
        };
        let more_data = if success == 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(i32::try_from(ERROR_MORE_DATA)?) {
                return Err(error)
                    .context("Windows allocated-range query failed");
            }
            true
        } else {
            false
        };
        let returned = usize::try_from(returned)?;
        let range_size = std::mem::size_of::<FILE_ALLOCATED_RANGE_BUFFER>();
        anyhow::ensure!(
            returned <= std::mem::size_of_val(&ranges)
                && returned.checked_rem(range_size) == Some(0),
            "Invalid allocated-range buffer length"
        );
        let count = returned
            .checked_div(range_size)
            .context("Invalid allocated-range size")?;
        let previous_cursor = cursor;
        for range in ranges.iter().take(count) {
            let start = u64::try_from(range.FileOffset)
                .context("Negative allocated-range offset")?;
            let length = u64::try_from(range.Length)
                .context("Negative allocated-range length")?;
            anyhow::ensure!(length > 0, "Empty allocated range");
            let end = start
                .checked_add(length)
                .context("Allocated-range overflow")?
                .min(file_size);
            anyhow::ensure!(
                end > cursor && start < file_size,
                "Allocated ranges do not advance"
            );
            if start > cursor {
                extents.push(Extent::Hole {
                    offset: cursor,
                    length: start
                        .checked_sub(cursor)
                        .context("Invalid hole")?,
                });
            }
            let start = start.max(cursor);
            extents.push(Extent::Data {
                offset: start,
                length: end.checked_sub(start).context("Invalid data range")?,
            });
            cursor = end;
        }
        if !more_data {
            if cursor < file_size {
                extents.push(Extent::Hole {
                    offset: cursor,
                    length: file_size
                        .checked_sub(cursor)
                        .context("Invalid trailing hole")?,
                });
            }
            break;
        }
        anyhow::ensure!(
            cursor > previous_cursor,
            "Allocated-range pagination did not advance"
        );
    }
    Ok(extents)
}

/// Fallback extent map where native sparse discovery is unavailable.
#[cfg(not(any(unix, windows)))]
pub fn get_file_extents<T>(_fd: &T, file_size: u64) -> Result<Vec<Extent>> {
    if file_size == 0 {
        return Ok(Vec::new());
    }
    Ok(vec![Extent::Data {
        offset: 0,
        length: file_size,
    }])
}

pub(crate) fn dense_extents_for_size(file_size: u64) -> Vec<Extent> {
    if file_size > 0 {
        vec![Extent::Data {
            offset: 0,
            length: file_size,
        }]
    } else {
        Vec::new()
    }
}

/// Returns `(offset, length)` pairs for every expected `Extent::Hole` that is
/// not completely covered by a single `Extent::Hole` in `actual`.
#[must_use]
pub fn missing_exact_holes(
    expected: &[Extent],
    actual: &[Extent],
) -> Vec<(u64, u64)> {
    let mut missing = Vec::new();
    for extent in expected {
        if let Extent::Hole { offset, length } = extent {
            let expected_end = offset.saturating_add(*length);
            let is_covered = actual.iter().any(|cand| match cand {
                Extent::Hole {
                    offset: a_off,
                    length: a_len,
                } => {
                    *a_off <= *offset
                        && a_off.saturating_add(*a_len) >= expected_end
                }
                Extent::Data { .. } => false,
            });
            if !is_covered {
                missing.push((*offset, *length));
            }
        }
    }
    missing
}

/// Checks whether any block-aligned interior sub-range of an expected
/// `Extent::Hole` (under destination block size `granularity`) failed to
/// materialize as a hole in `actual`.
///
/// When copying across filesystems with different allocation block sizes,
/// partial boundary blocks overlapping adjacent `Extent::Data` cannot be
/// physically deallocated, whereas full `granularity`-aligned interior blocks
/// must still be preserved as holes on sparse-capable destinations.
#[must_use]
pub fn has_unpreserved_alignable_holes(
    expected: &[Extent],
    actual: &[Extent],
    granularity: u64,
) -> bool {
    let gran = granularity.max(1);
    for extent in expected {
        if let Extent::Hole { offset, length } = extent {
            let end = offset.saturating_add(*length);
            let aligned_start = match offset.checked_rem(gran) {
                Some(0) | None => *offset,
                Some(rem) => {
                    let Some(next) =
                        offset.checked_add(gran.saturating_sub(rem))
                    else {
                        continue;
                    };
                    next
                }
            };
            let aligned_end = match end.checked_rem(gran) {
                Some(0) | None => end,
                Some(rem) => end.saturating_sub(rem),
            };
            if aligned_start < aligned_end {
                let is_covered = actual.iter().any(|cand| match cand {
                    Extent::Hole {
                        offset: a_off,
                        length: a_len,
                    } => {
                        *a_off <= aligned_start
                            && a_off.saturating_add(*a_len) >= aligned_end
                    }
                    Extent::Data { .. } => false,
                });
                if !is_covered {
                    return true;
                }
            }
        }
    }
    false
}

/// Returns true when an extent query error indicates the underlying filesystem
/// or OS does not support sparse extent queries.
pub fn is_unsupported_extent_query_error(error: &anyhow::Error) -> bool {
    let Some(io_err) = error.downcast_ref::<std::io::Error>() else {
        return false;
    };
    let Some(raw) = io_err.raw_os_error() else {
        return false;
    };
    #[cfg(unix)]
    {
        raw == nix::libc::EINVAL
            || raw == nix::libc::ENOTTY
            || raw == nix::libc::EOPNOTSUPP
            || raw == nix::libc::ENOTSUP
            || raw == nix::libc::ENOSYS
    }
    #[cfg(windows)]
    {
        // ERROR_INVALID_FUNCTION (1), ERROR_NOT_SUPPORTED (50), ERROR_INVALID_PARAMETER (87)
        matches!(raw, 1 | 50 | 87)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = raw;
        false
    }
}

/// Returns true when a source cleanup diagnostic reports the inherent Unix
/// inability to restore `ctime` after restoring `atime`.
pub fn is_unix_ctime_restore_limit_warning(warning: &str) -> bool {
    warning.contains("Unix cannot restore change time")
}

/// Returns true when a source cleanup diagnostic reports an inherent OS or
/// filesystem incapability to preserve source timestamps across non-mutating
/// reads (either Unix `ctime` advancing when restoring `atime`, or a kernel
/// lacking `lutimes`/`utimensat(AT_SYMLINK_NOFOLLOW)`). Privilege or mount
/// state errors (`EPERM`, `EROFS`) return `false` because user intervention can
/// resolve them.
pub fn is_source_timestamp_restore_caveat_warning(warning: &str) -> bool {
    is_unix_ctime_restore_limit_warning(warning)
        || warning.contains("platform cannot restore symlink access time")
}

/// Returns true when a source cleanup diagnostic reports any source timestamp
/// restoration issue after reading (either an inherent platform caveat or a
/// permission/read-only-mount restoration warning accepted under best-effort
/// source-change mode).
pub fn is_source_timestamp_cleanup_warning(warning: &str) -> bool {
    is_source_timestamp_restore_caveat_warning(warning)
        || warning
            .starts_with("Failed to restore payload source timestamps for ")
        || warning.starts_with(
            "Failed to restore source symlink timestamps after reading ",
        )
}

/// Returns true when a materialization diagnostic reports that the host OS
/// kernel does not support modifying symlink timestamps.
pub fn is_unsupported_symlink_timestamp_warning(warning: &str) -> bool {
    warning.contains("Symlink timestamps are not modifiable on this platform")
}

/// Abstract streaming provider for file payload data and extents.
pub trait PayloadSource: Read + Seek + Send {
    /// Binds this reader to the physical state observed before metadata capture.
    fn bind_snapshot(&mut self, snapshot: &SourceSnapshot) -> Result<()> {
        snapshot.validate().map(|_| ())
    }

    /// Total logical byte size of the payload.
    fn total_size(&self) -> u64;
    /// Discovered sparse extents.
    fn extents(&self) -> &[Extent];
    /// Whether any holes exist in the payload.
    fn is_sparse(&self) -> bool {
        self.extents().iter().any(Extent::is_hole)
    }

    /// Whether this payload source was opened without modifying access time
    /// (e.g. via `O_NOATIME` on Linux or in-memory cursor).
    fn opened_with_noatime(&self) -> bool {
        false
    }

    /// Completes reading before discarding the source. Returns fidelity warnings
    /// for retention in semantic metadata; source changes are errors.
    /// Callers must surface and retain warnings, or reject them in strict mode.
    fn finish(&mut self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
}

impl<P: PayloadSource + ?Sized> PayloadSource for Box<P> {
    fn bind_snapshot(&mut self, snapshot: &SourceSnapshot) -> Result<()> {
        (**self).bind_snapshot(snapshot)
    }

    fn total_size(&self) -> u64 {
        (**self).total_size()
    }

    fn extents(&self) -> &[Extent] {
        (**self).extents()
    }

    fn is_sparse(&self) -> bool {
        (**self).is_sparse()
    }

    fn opened_with_noatime(&self) -> bool {
        (**self).opened_with_noatime()
    }

    fn finish(&mut self) -> Result<Vec<String>> {
        (**self).finish()
    }
}

/// Physical source state retained across metadata capture and payload readers.
#[derive(Clone)]
pub struct SourceSnapshot {
    path: PathBuf,
    identity: crate::identity::InodeKey,
    state: std::sync::Arc<std::sync::Mutex<SourceState>>,
    best_effort: bool,
    change_warnings: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    cleanup_warnings: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    dependencies: std::sync::Arc<std::sync::Mutex<Vec<SourceSnapshot>>>,
    interpreted_payload: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>>,
}

struct SourceState {
    metadata: std::fs::Metadata,
    accepted_change_times: Vec<Option<(i64, u32)>>,
    change_time: Option<(i64, u32)>,
    children: Option<Vec<std::ffi::OsString>>,
}

fn directory_inventory(
    path: &Path,
    metadata: &std::fs::Metadata,
) -> Result<Option<Vec<std::ffi::OsString>>> {
    if !metadata.is_dir() {
        return Ok(None);
    }
    let mut names = crate::traversal::read_dir_raw(path)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    names.sort();
    Ok(Some(names))
}

fn physical_change_time(
    path: &Path,
    metadata: &std::fs::Metadata,
) -> Result<Option<(i64, u32)>> {
    #[cfg(unix)]
    {
        let _ = path;
        Ok(Some((
            metadata.ctime(),
            u32::try_from(metadata.ctime_nsec())?,
        )))
    }
    #[cfg(windows)]
    {
        let native = crate::metadata::capture_native_metadata(path, metadata)?;
        let Some(crate::metadata::NativeMetadataValue::Signed(ticks)) =
            native.values.get("change_time")
        else {
            anyhow::bail!(
                "Source capture omitted native change time: {}",
                path.display()
            );
        };
        let time =
            crate::metadata::windows::filetime_from_windows_ticks(*ticks)?;
        Ok(Some((time.unix_seconds(), time.nanoseconds())))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, metadata);
        Ok(None)
    }
}

/// Returns true when `symlink` permission bits and `mtime`/`ctime` match the
/// enclosing parent directory's synthesized attributes on legacy NeXTSTEP /
/// Rhapsody 5.3 and Darwin 1.x (`xnu-103`) UFS and HFS+ kernels:
/// - On UFS (`"ufs"`), `VLNK` synthesizes `st_mode`, `st_mtime`, and
///   `st_ctime` directly from the enclosing parent directory vnode.
/// - On Darwin 1.x HFS+ (`"hfsplus"` / `"hfs"`), `VLNK` synthesizes fixed
///   `0o755` permission bits (or parent mode) while synthesizing `st_mtime`
///   and `st_ctime` from the enclosing parent folder catalog record.
#[cfg(any(unix, test))]
#[must_use]
fn symlink_attrs_match_enclosing_parent(
    fstype: &str,
    symlink_mode: u32,
    symlink_mtime: (i64, i64),
    symlink_ctime: (i64, i64),
    parent_mode: u32,
    parent_mtime: (i64, i64),
    parent_ctime: (i64, i64),
) -> bool {
    let mode_matches = match fstype {
        "ufs" => (symlink_mode & 0o7777) == (parent_mode & 0o7777),
        "hfsplus" | "hfs" => {
            let perm = symlink_mode & 0o7777;
            perm == 0o755 || perm == (parent_mode & 0o7777)
        }
        _ => false,
    };
    mode_matches
        && symlink_mtime.0 == parent_mtime.0
        && symlink_mtime.1 == parent_mtime.1
        && symlink_ctime.0 == parent_ctime.0
        && symlink_ctime.1 == parent_ctime.1
}

#[cfg(any(unix, test))]
#[must_use]
const fn is_legacy_parent_symlink_kernel_name(
    sysname: &[u8],
    release: &[u8],
) -> bool {
    matches!(sysname, b"Rhapsody")
        || (matches!(sysname, b"Darwin")
            && matches!(release, [b'1', b'.', ..]))
}

/// NeXTSTEP / Rhapsody 5.3 (Mac OS X Server 1.0) and Darwin 1.x (`xnu-103`,
/// Mac OS X 10.0 Public Beta) UFS do not store independent permission bits or
/// timestamps on symlinks: `lstat` on any UFS `VLNK` synthesizes
/// `st_mode = S_IFLNK | (parent.st_mode & 07777)`, `st_atime`, `st_mtime`, and
/// `st_ctime` live from the enclosing parent directory vnode. Creating a
/// sibling file (such as a state journal or sibling copy target) in the same
/// parent directory therefore advances the symlink's kernel-reported
/// `mtime`/`ctime` even though the symlink entry itself (`st_dev`, `st_ino`,
/// `file_type`, and `st_size`) is untouched.
#[cfg(unix)]
fn legacy_apple_symlink_inherits_parent_attrs(
    path: &Path,
    current: &std::fs::Metadata,
) -> bool {
    use std::os::unix::fs::MetadataExt;

    if !current.file_type().is_symlink() {
        return false;
    }
    static IS_LEGACY_KERNEL: std::sync::OnceLock<bool> =
        std::sync::OnceLock::new();
    let is_legacy_kernel = *IS_LEGACY_KERNEL.get_or_init(|| {
        nix::sys::utsname::uname().is_ok_and(|info| {
            let sys = info.sysname().to_string_lossy();
            let rel = info.release().to_string_lossy();
            is_legacy_parent_symlink_kernel_name(sys.as_bytes(), rel.as_bytes())
        })
    });
    if !is_legacy_kernel {
        return false;
    }
    let fstype = crate::filesystem::query_filesystem_type(path, current);
    if !matches!(fstype.as_str(), "ufs" | "hfsplus" | "hfs") {
        return false;
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let Ok(parent_meta) = std::fs::metadata(parent) else {
        return false;
    };
    symlink_attrs_match_enclosing_parent(
        &fstype,
        current.mode(),
        (current.mtime(), current.mtime_nsec()),
        (current.ctime(), current.ctime_nsec()),
        parent_meta.mode(),
        (parent_meta.mtime(), parent_meta.mtime_nsec()),
        (parent_meta.ctime(), parent_meta.ctime_nsec()),
    )
}

impl SourceSnapshot {
    /// Captures physical state independently of any decoded payload size.
    /// Best effort permits metadata drift with retained warnings, never identity
    /// or type replacement. Payload length and checksum checks remain mandatory.
    pub fn capture(path: &Path, best_effort: bool) -> Result<Self> {
        let initial_metadata = std::fs::symlink_metadata(path)?;
        let children = directory_inventory(path, &initial_metadata)?;
        // On Darwin 1.x (`xnu-103`) HFS+, `SYS_link` updates catalog valence
        // lazily until `readdir` runs on the parent directory; re-stat after
        // `directory_inventory` so captured directory metadata reflects the
        // post-`readdir` kernel vnode attributes.
        let metadata = if children.is_some() {
            std::fs::symlink_metadata(path)?
        } else {
            initial_metadata
        };
        let identity = crate::identity::extract_file_identity(path, &metadata)?;
        let change_time = physical_change_time(path, &metadata)?;
        Ok(Self {
            path: path.to_path_buf(),
            identity,
            state: std::sync::Arc::new(std::sync::Mutex::new(SourceState {
                metadata,
                accepted_change_times: vec![change_time],
                change_time,
                children,
            })),
            best_effort,
            change_warnings: std::sync::Arc::default(),
            cleanup_warnings: std::sync::Arc::default(),
            dependencies: std::sync::Arc::default(),
            interpreted_payload: std::sync::Arc::default(),
        })
    }

    /// Returns the captured filesystem path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns true when metadata drift is permitted under best-effort policy.
    pub fn is_best_effort(&self) -> bool {
        self.best_effort
    }

    /// Validates the current namespace entry against the captured physical state.
    pub fn validate(&self) -> Result<Vec<String>> {
        let warnings =
            self.validate_metadata(&std::fs::symlink_metadata(&self.path)?)?;
        for dependency in self
            .dependencies
            .lock()
            .map_err(|_| anyhow::anyhow!("Source dependency lock poisoned"))?
            .iter()
        {
            dependency.retain_changes(dependency.validate()?)?;
        }
        Ok(warnings)
    }

    /// Registers physical input before reading a logically merged companion.
    pub fn capture_dependency(&self, path: &Path) -> Result<SourceSnapshot> {
        let mut deps = self
            .dependencies
            .lock()
            .map_err(|_| anyhow::anyhow!("Source dependency lock poisoned"))?;
        if let Some(existing) = deps.iter().find(|d| d.path == path) {
            return Ok(existing.clone());
        }
        let dependency = Self::capture(path, false)?;
        deps.push(dependency.clone());
        Ok(dependency)
    }

    /// Retains the decoded primary fork without changing physical source state.
    pub fn set_interpreted_payload(&self, bytes: Vec<u8>) -> Result<()> {
        *self
            .interpreted_payload
            .lock()
            .map_err(|_| anyhow::anyhow!("Source payload lock poisoned"))? =
            Some(bytes);
        Ok(())
    }

    /// Returns the primary fork selected during the original container read.
    pub fn interpreted_payload(&self) -> Result<Option<Vec<u8>>> {
        Ok(self
            .interpreted_payload
            .lock()
            .map_err(|_| anyhow::anyhow!("Source payload lock poisoned"))?
            .clone())
    }

    /// Retains policy-permitted changes separately from fidelity failures.
    pub fn retain_changes(&self, warnings: Vec<String>) -> Result<()> {
        let mut retained = self
            .change_warnings
            .lock()
            .map_err(|_| anyhow::anyhow!("Source warning lock poisoned"))?;
        for warning in warnings {
            if !retained.contains(&warning) {
                retained.push(warning);
            }
        }
        Ok(())
    }

    /// Returns policy-permitted source changes for the operation's journal.
    pub fn change_warnings(&self) -> Result<Vec<String>> {
        Ok(self
            .change_warnings
            .lock()
            .map_err(|_| anyhow::anyhow!("Source warning lock poisoned"))?
            .clone())
    }

    /// Retains diagnostics before a cleanup-adjusted baseline is reused.
    pub fn retain_cleanup_warnings(&self, warnings: Vec<String>) -> Result<()> {
        let mut retained = self.cleanup_warnings.lock().map_err(|_| {
            anyhow::anyhow!("Source cleanup warning lock poisoned")
        })?;
        for warning in warnings {
            if !retained.contains(&warning) {
                retained.push(warning);
            }
        }
        Ok(())
    }

    /// Returns retained diagnostics for this capture's timestamp cleanup.
    pub fn cleanup_warnings(&self) -> Result<Vec<String>> {
        let mut warnings = self
            .cleanup_warnings
            .lock()
            .map_err(|_| {
                anyhow::anyhow!("Source cleanup warning lock poisoned")
            })?
            .clone();
        for dependency in self
            .dependencies
            .lock()
            .map_err(|_| anyhow::anyhow!("Source dependency lock poisoned"))?
            .iter()
        {
            for warning in dependency.cleanup_warnings()? {
                if !warnings.contains(&warning) {
                    warnings.push(warning);
                }
            }
        }
        Ok(warnings)
    }

    /// Completes symlink inspection without accepting unrelated source changes.
    #[cfg(unix)]
    pub fn restore_symlink_access_time(
        &self,
        observed: &std::fs::Metadata,
    ) -> Result<()> {
        let before = std::fs::symlink_metadata(&self.path)?;
        self.retain_changes(self.validate_metadata(&before)?)?;
        if let Err(error) =
            crate::metadata::restore_symlink_access_time(&self.path, observed)
        {
            let is_unsupported_by_platform = error.chain().any(|cause| {
                cause.downcast_ref::<nix::errno::Errno>().is_some_and(|e| {
                    matches!(
                        *e,
                        nix::errno::Errno::ENOTSUP
                            | nix::errno::Errno::EOPNOTSUPP
                            | nix::errno::Errno::ENOSYS
                    )
                }) || cause.downcast_ref::<std::io::Error>().is_some_and(|e| {
                    matches!(
                        e.raw_os_error(),
                        Some(
                            nix::libc::ENOTSUP
                                | nix::libc::EOPNOTSUPP
                                | nix::libc::ENOSYS
                        )
                    )
                })
            });
            let is_unpermitted = error.chain().any(|cause| {
                cause.downcast_ref::<nix::errno::Errno>().is_some_and(|e| {
                    matches!(
                        *e,
                        nix::errno::Errno::EPERM | nix::errno::Errno::EROFS
                    )
                }) || cause.downcast_ref::<std::io::Error>().is_some_and(|e| {
                    matches!(
                        e.raw_os_error(),
                        Some(nix::libc::EPERM | nix::libc::EROFS)
                    )
                })
            });
            if !is_unsupported_by_platform && !is_unpermitted {
                return Err(error);
            }
            let suffix = if is_unsupported_by_platform {
                "platform cannot restore symlink access time"
            } else {
                "inspection may have changed source metadata"
            };
            self.retain_cleanup_warnings(vec![format!(
                "Failed to restore source symlink timestamps after reading {}: {error:#}; {suffix}",
                self.path.display()
            )])?;
        }
        let after = std::fs::symlink_metadata(&self.path)?;
        self.restored(&before, after)
    }

    /// Validates that an open FIFO handle and on-disk path still refer to the
    /// same named pipe and permissions, then updates captured timestamps to the
    /// post-read state (since POSIX pipe I/O updates `mtime`, `ctime`, and
    /// `atime`).
    #[cfg(unix)]
    pub fn refresh_after_fifo_read(&self, open_fifo: &File) -> Result<()> {
        let fd_meta = open_fifo.metadata()?;
        let after = std::fs::symlink_metadata(&self.path)?;
        let mut state = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Source snapshot lock poisoned"))?;
        let fd_identity =
            crate::identity::extract_file_identity(&self.path, &fd_meta)?;
        let after_identity =
            crate::identity::extract_file_identity(&self.path, &after)?;
        anyhow::ensure!(
            fd_identity == self.identity
                && after_identity == self.identity
                && state.metadata.file_type() == fd_meta.file_type()
                && state.metadata.file_type() == after.file_type(),
            "Source FIFO identity or type changed during read: {}",
            self.path.display()
        );
        if after.permissions() != state.metadata.permissions() {
            anyhow::ensure!(
                self.best_effort,
                "Source FIFO permissions changed since capture: {}",
                self.path.display()
            );
            drop(state);
            self.retain_changes(vec![format!(
                "Source file {} changed during copy; proceeding best-effort.",
                self.path.display()
            )])?;
            state = self.state.lock().map_err(|_| {
                anyhow::anyhow!("Source snapshot lock poisoned")
            })?;
        }
        let after_ctime = physical_change_time(&self.path, &after)?;
        if !state.accepted_change_times.contains(&after_ctime) {
            state.accepted_change_times.push(after_ctime);
        }
        state.change_time = after_ctime;
        state.metadata = after;
        Ok(())
    }

    /// Propagates a verified non-mutating `atime`-restoration `ctime` advance
    /// from `updated` to `self` when both snapshots refer to the exact same
    /// physical inode (`identity`) and `self`'s expected `change_time` belongs
    /// to `updated`'s unbroken chain of verified `accepted_change_times`.
    pub fn sync_shared_inode_restored_ctime(
        &self,
        updated: &Self,
    ) -> Result<()> {
        if self.identity != updated.identity
            || std::ptr::eq(
                std::sync::Arc::as_ptr(&self.state),
                std::sync::Arc::as_ptr(&updated.state),
            )
        {
            return Ok(());
        }
        let (accepted_chain, latest_ctime) = {
            let other = updated
                .state
                .lock()
                .map_err(|_| anyhow::anyhow!("Source snapshot lock poisoned"))?;
            if other.accepted_change_times.len() <= 1 {
                return Ok(());
            }
            (other.accepted_change_times.clone(), other.change_time)
        };
        let mut mine = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Source snapshot lock poisoned"))?;
        if mine.change_time != latest_ctime
            && accepted_chain.contains(&mine.change_time)
        {
            for step in &accepted_chain {
                if !mine.accepted_change_times.contains(step) {
                    mine.accepted_change_times.push(*step);
                }
            }
            mine.change_time = latest_ctime;
        }
        Ok(())
    }

    fn validate_metadata(
        &self,
        current: &std::fs::Metadata,
    ) -> Result<Vec<String>> {
        let original = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Source snapshot lock poisoned"))?;
        anyhow::ensure!(
            crate::identity::extract_file_identity(&self.path, current)?
                == self.identity
                && original.metadata.file_type() == current.file_type(),
            "Source identity or type changed: {}",
            self.path.display()
        );
        anyhow::ensure!(
            directory_inventory(&self.path, current)? == original.children,
            "Source directory inventory changed since capture: {}",
            self.path.display()
        );
        let orig_len = original.metadata.len();
        let cur_len = current.len();
        let orig_modified = original.metadata.modified()?;
        let cur_modified = current.modified()?;
        let orig_permissions = original.metadata.permissions();
        let cur_permissions = current.permissions();
        let cur_change_time = physical_change_time(&self.path, current)?;
        #[cfg(unix)]
        let parent_synthesized_symlink_attrs =
            legacy_apple_symlink_inherits_parent_attrs(&self.path, current);
        #[cfg(not(unix))]
        let parent_synthesized_symlink_attrs = false;
        let len_changed = !current.is_dir() && cur_len != orig_len;
        let changed = len_changed
            || (!parent_synthesized_symlink_attrs
                && (cur_modified != orig_modified
                    || cur_permissions != orig_permissions
                    || cur_change_time != original.change_time));
        if changed {
            anyhow::ensure!(
                self.best_effort,
                "Source metadata changed since capture: {} (len: {} -> {}, modified: {:?} -> {:?}, permissions: {:?} -> {:?}, change_time: {:?} -> {:?})",
                self.path.display(),
                orig_len,
                cur_len,
                orig_modified,
                cur_modified,
                orig_permissions,
                cur_permissions,
                original.change_time,
                cur_change_time,
            );
            return Ok(vec![format!(
                "Source file {} changed during copy; proceeding best-effort.",
                self.path.display()
            )]);
        }
        Ok(Vec::new())
    }

    fn restored(
        &self,
        before: &std::fs::Metadata,
        after: std::fs::Metadata,
    ) -> Result<()> {
        anyhow::ensure!(
            crate::identity::extract_file_identity(&self.path, before)?
                == crate::identity::extract_file_identity(&self.path, &after)?
                && before.file_type() == after.file_type()
                && before.len() == after.len()
                && before.modified()? == after.modified()?
                && before.permissions() == after.permissions(),
            "Source changed during timestamp cleanup: {}",
            self.path.display()
        );
        let mut original = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Source snapshot lock poisoned"))?;
        #[cfg(unix)]
        if original.change_time == physical_change_time(&self.path, before)? {
            let change_time = physical_change_time(&self.path, &after)?;
            if original.change_time != change_time {
                let warning = format!(
                    "Restoring source access time changed source change time on {}; Unix cannot restore change time",
                    self.path.display()
                );
                let mut retained =
                    self.cleanup_warnings.lock().map_err(|_| {
                        anyhow::anyhow!("Source cleanup warning lock poisoned")
                    })?;
                if !retained.contains(&warning) {
                    warn_fmt!("{warning}");
                    retained.push(warning);
                }
                if !original.accepted_change_times.contains(&change_time) {
                    original.accepted_change_times.push(change_time);
                }
                original.change_time = change_time;
            }
        }
        #[cfg(not(unix))]
        {
            let _ = (&mut original, before, after);
        }
        Ok(())
    }
}

/// A payload source reading from an on-disk file.
pub struct DiskPayloadSource {
    path: PathBuf,
    file: File,
    size: u64,
    extents: Vec<Extent>,
    original_metadata: std::fs::Metadata,
    #[cfg(unix)]
    orig_times: Option<(FileTime, FileTime)>,
    opened_with_noatime: bool,
    snapshot: Option<SourceSnapshot>,
    warnings: Vec<String>,
}

#[cfg(unix)]
impl Drop for DiskPayloadSource {
    fn drop(&mut self) {
        if self.orig_times.is_some() {
            match self.finish() {
                Ok(warnings) => {
                    for warning in warnings {
                        warn_fmt!("{warning}");
                    }
                }
                Err(error) => warn_fmt!(
                    "Payload cleanup failed for {}: {error:#}",
                    self.path.display()
                ),
            }
        }
    }
}

impl DiskPayloadSource {
    /// Opens an on-disk file and maps its sparse extents.
    /// Call `PayloadSource::finish` after reading to observe source changes and
    /// timestamp-restoration diagnostics. Materialization does this before commit.
    pub fn open(path: &Path) -> Result<Self> {
        #[cfg(target_os = "linux")]
        let (mut file, opened_with_noatime) = {
            use std::os::unix::fs::OpenOptionsExt;
            let mut opts = File::options();
            opts.read(true);
            opts.custom_flags(nix::libc::O_NOATIME | nix::libc::O_NOFOLLOW);
            if let Ok(f) = opts.open(path) {
                (f, true)
            } else {
                opts.custom_flags(nix::libc::O_NOFOLLOW);
                let f = opts.open(path).with_context(|| {
                    format!("Failed to open payload file: {}", path.display())
                })?;
                (f, false)
            }
        };
        #[cfg(all(unix, not(target_os = "linux")))]
        let mut file = {
            use std::os::unix::fs::OpenOptionsExt;
            File::options()
                .read(true)
                .custom_flags(nix::libc::O_NOFOLLOW)
                .open(path)?
        };
        #[cfg(not(unix))]
        let mut file = File::open(path).with_context(|| {
            format!("Failed to open payload file: {}", path.display())
        })?;
        let meta = file.metadata()?;
        #[cfg(unix)]
        let is_block_device = {
            use std::os::unix::fs::FileTypeExt;
            meta.file_type().is_block_device()
        };
        #[cfg(not(unix))]
        let is_block_device = false;

        let size = if is_block_device {
            query_block_device_size(&file)?
        } else {
            meta.len()
        };

        let extents = if is_block_device {
            if size > 0 {
                vec![Extent::Data {
                    offset: 0,
                    length: size,
                }]
            } else {
                Vec::new()
            }
        } else {
            match get_file_extents(&file, size) {
                Ok(extents) => extents,
                Err(err) if is_unsupported_extent_query_error(&err) => {
                    // Reason for fallback: Filesystems lacking sparse or SEEK_DATA/SEEK_HOLE
                    // support (such as HFS+, ISO-9660/cd9660, UDF, or FAT) fail with EINVAL,
                    // ENOTTY, EOPNOTSUPP, or ENOSYS. Fall back to a single dense extent.
                    dense_extents_for_size(size)
                }
                Err(err) => return Err(err),
            }
        };

        file.seek(SeekFrom::Start(0))?;

        #[cfg(target_os = "linux")]
        let orig_times = if opened_with_noatime {
            None
        } else {
            Some((
                FileTime::from_last_access_time(&meta),
                FileTime::from_last_modification_time(&meta),
            ))
        };
        #[cfg(all(unix, not(target_os = "linux")))]
        let orig_times = Some((
            FileTime::from_last_access_time(&meta),
            FileTime::from_last_modification_time(&meta),
        ));

        #[cfg(not(target_os = "linux"))]
        let opened_with_noatime = false;

        Ok(Self {
            path: path.to_path_buf(),
            file,
            size,
            extents,
            original_metadata: meta,
            #[cfg(unix)]
            orig_times,
            opened_with_noatime,
            snapshot: None,
            warnings: Vec::new(),
        })
    }

    /// Path to the source file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Whether this file payload was opened with `O_NOATIME`, preserving access
    /// time.
    #[must_use]
    pub const fn opened_with_noatime(&self) -> bool {
        self.opened_with_noatime
    }
}

impl Read for DiskPayloadSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(buf)
    }
}

impl Seek for DiskPayloadSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.file.seek(pos)
    }
}

impl PayloadSource for DiskPayloadSource {
    fn bind_snapshot(&mut self, snapshot: &SourceSnapshot) -> Result<()> {
        snapshot.retain_changes(
            snapshot.validate_metadata(&self.file.metadata()?)?,
        )?;
        snapshot.retain_changes(snapshot.validate()?)?;
        self.snapshot = Some(snapshot.clone());
        Ok(())
    }

    fn total_size(&self) -> u64 {
        self.size
    }

    fn extents(&self) -> &[Extent] {
        &self.extents
    }

    fn opened_with_noatime(&self) -> bool {
        self.opened_with_noatime
    }

    fn finish(&mut self) -> Result<Vec<String>> {
        let current = self.file.metadata()?;
        if let Some(snapshot) = &self.snapshot {
            snapshot.retain_changes(snapshot.validate_metadata(&current)?)?;
            snapshot.retain_changes(snapshot.validate()?)?;
        } else {
            anyhow::ensure!(
                current.len() == self.original_metadata.len()
                    && current.modified()?
                        == self.original_metadata.modified()?,
                "Payload source {} changed while reading; refusing timestamp restoration",
                self.path.display()
            );
        }
        #[cfg(unix)]
        if let Some((atime, _mtime)) = self.orig_times {
            if FileTime::from_last_access_time(&current) != atime {
                if let Err(error) =
                    crate::metadata::restore_open_file_access_time(
                        &self.file, atime, &current,
                    )
                {
                    self.warnings.push(format!("Failed to restore payload source timestamps for {}: {error}; reading may have changed source metadata", self.path.display()));
                } else {
                    let restored = self.file.metadata()?;
                    if restored.ctime() != current.ctime()
                        || restored.ctime_nsec() != current.ctime_nsec()
                    {
                        self.warnings.push(format!("Restoring source access time changed source change time on {}; Unix cannot restore change time", self.path.display()));
                    }
                    if let Some(snapshot) = &self.snapshot {
                        snapshot.restored(&current, restored.clone())?;
                    }
                    self.original_metadata = restored;
                }
            }
            self.orig_times = None;
        }
        if let Some(snapshot) = &self.snapshot {
            snapshot.retain_cleanup_warnings(self.warnings.clone())?;
            snapshot.retain_changes(snapshot.validate()?)?;
        }
        Ok(self.warnings.clone())
    }
}

/// An in-memory payload source for streams, forks, or small files.
pub struct MemoryPayloadSource {
    cursor: std::io::Cursor<Vec<u8>>,
    extents: Vec<Extent>,
}

impl MemoryPayloadSource {
    /// Creates a new memory payload source from raw bytes.
    pub fn new(data: Vec<u8>) -> Result<Self> {
        let size = u64::try_from(data.len())?;
        let extents = if size > 0 {
            vec![Extent::Data {
                offset: 0,
                length: size,
            }]
        } else {
            Vec::new()
        };

        Ok(Self {
            cursor: std::io::Cursor::new(data),
            extents,
        })
    }
}

impl Read for MemoryPayloadSource {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.cursor.read(buf)
    }
}

impl Seek for MemoryPayloadSource {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.cursor.seek(pos)
    }
}

impl PayloadSource for MemoryPayloadSource {
    #[expect(
        clippy::expect_used,
        reason = "Infallible conversion: usize buffer length fits in u64 on supported 32-bit and 64-bit architectures"
    )]
    fn total_size(&self) -> u64 {
        u64::try_from(self.cursor.get_ref().len())
            .expect("buffer len fits in u64")
    }

    fn extents(&self) -> &[Extent] {
        &self.extents
    }

    fn opened_with_noatime(&self) -> bool {
        true
    }
}

/// A streaming payload source wrapping an unseekable reader (e.g. stdin or pipe).
///
/// Buffers read bytes dynamically on demand to support non-destructive inspection
/// and probing by `DetectionSource::read_at` without slurping the entire stream
/// into memory.
pub struct ReaderPayloadSource<R: Read + Send> {
    reader: R,
    buffer: Vec<u8>,
    read_pos: usize,
    reached_eof: bool,
}

impl<R: Read + Send> ReaderPayloadSource<R> {
    /// Creates a new `ReaderPayloadSource` wrapping the given reader.
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buffer: Vec::new(),
            read_pos: 0,
            reached_eof: false,
        }
    }

    /// Ensures that at least `needed` bytes are buffered from the stream, or until EOF.
    fn ensure_buffered(&mut self, needed: usize) -> Result<()> {
        while self.buffer.len() < needed && !self.reached_eof {
            let to_read = needed.saturating_sub(self.buffer.len()).max(4096);
            let mut chunk = vec![0u8; to_read];
            let n = self.reader.read(&mut chunk)?;
            if n == 0 {
                self.reached_eof = true;
                break;
            }
            if let Some(valid_chunk) = chunk.get(..n) {
                self.buffer.extend_from_slice(valid_chunk);
            }
        }
        Ok(())
    }

    /// Reads up to `buf.len()` bytes at the specified offset without altering
    /// the sequential read position.
    pub fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let Ok(start) = usize::try_from(offset) else {
            return Ok(0);
        };
        let end = start.saturating_add(buf.len());
        self.ensure_buffered(end)?;
        if start >= self.buffer.len() {
            return Ok(0);
        }
        let Some(available) = self.buffer.get(start..) else {
            return Ok(0);
        };
        let n = buf.len().min(available.len());
        if let (Some(dst), Some(src)) = (buf.get_mut(..n), available.get(..n)) {
            dst.copy_from_slice(src);
            Ok(n)
        } else {
            Ok(0)
        }
    }

    /// Returns a slice of bytes currently buffered in memory.
    #[must_use]
    pub fn buffered_bytes(&self) -> &[u8] {
        &self.buffer
    }

    /// Returns whether the underlying stream has reached EOF.
    #[must_use]
    pub fn reached_eof(&self) -> bool {
        self.reached_eof
    }
}

impl<R: Read + Send> Read for ReaderPayloadSource<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.read_pos < self.buffer.len() {
            let Some(available) = self.buffer.get(self.read_pos..) else {
                return Ok(0);
            };
            let n = buf.len().min(available.len());
            if let (Some(dst), Some(src)) =
                (buf.get_mut(..n), available.get(..n))
            {
                dst.copy_from_slice(src);
                self.read_pos = self.read_pos.saturating_add(n);
                Ok(n)
            } else {
                Ok(0)
            }
        } else {
            self.reader.read(buf)
        }
    }
}

impl<R: Read + Send> Seek for ReaderPayloadSource<R> {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        match pos {
            SeekFrom::Start(offset) => {
                let usize_offset = usize::try_from(offset).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
                })?;
                if usize_offset <= self.buffer.len() {
                    self.read_pos = usize_offset;
                    Ok(offset)
                } else {
                    self.ensure_buffered(usize_offset)
                        .map_err(std::io::Error::other)?;
                    if usize_offset <= self.buffer.len() {
                        self.read_pos = usize_offset;
                        Ok(offset)
                    } else {
                        Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            "Cannot seek beyond stream EOF",
                        ))
                    }
                }
            }
            SeekFrom::Current(diff) => {
                let current = i64::try_from(self.read_pos).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
                })?;
                let target = current.checked_add(diff).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Seek overflow",
                    )
                })?;
                if target < 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "Cannot seek before start of stream",
                    ));
                }
                let u_target = u64::try_from(target).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
                })?;
                self.seek(SeekFrom::Start(u_target))
            }
            SeekFrom::End(_) => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "SeekFrom::End is not supported on streaming ReaderPayloadSource",
            )),
        }
    }
}

impl<R: Read + Send> PayloadSource for ReaderPayloadSource<R> {
    fn total_size(&self) -> u64 {
        // Reason for fallback: usize length conversion cannot fail on standard architectures, default to 0 on failure
        u64::try_from(self.buffer.len()).unwrap_or(0)
    }

    fn extents(&self) -> &[Extent] {
        &[]
    }

    fn is_sparse(&self) -> bool {
        false
    }
}

impl<P: PayloadSource> PayloadSource for ProgressStream<P> {
    fn total_size(&self) -> u64 {
        self.inner().total_size()
    }

    fn extents(&self) -> &[Extent] {
        self.inner().extents()
    }

    fn is_sparse(&self) -> bool {
        self.inner().is_sparse()
    }

    fn opened_with_noatime(&self) -> bool {
        self.inner().opened_with_noatime()
    }

    fn finish(&mut self) -> Result<Vec<String>> {
        self.inner_mut().finish()
    }
}

pub use crate::block_device_size::query_block_device_size;

/// Computes the cryptographic SHA-256 digest of a payload source, taking
/// sparse holes into account when `is_sparse` is true to avoid linear zero reads.
pub fn hash_payload_stream<R: Read + Seek>(
    reader: &mut R,
    extents: &[Extent],
    is_sparse: bool,
    path_display: &Path,
) -> Result<[u8; 32]> {
    let mut hasher = Sha256Stream::new();
    let _ = (extents, is_sparse, path_display);
    // disable for now, as it makes me a bit nervous, but keep around in case wanted in future:
    /*
    if is_sparse {
        for extent in extents {
            match extent {
                Extent::Data { offset, length } => {
                    reader.seek(SeekFrom::Start(*offset))?;
                    let mut remaining = *length;
                    let mut buf = vec![0_u8; 64 * 1024];
                    while remaining > 0 {
                        let to_read = usize::try_from(remaining.min(64 * 1024))
                            .context("Failed to convert buffer slice length to usize")?;
                        let buf_slice = buf
                            .get_mut(..to_read)
                            .context("Buffer slice index out of bounds for read")?;
                        let n = reader.read(buf_slice)?;
                        anyhow::ensure!(
                            n != 0,
                            "Unexpected EOF in sparse payload for {}",
                            path_display.display()
                        );
                        let write_slice = buf
                            .get(..n)
                            .context("Buffer slice index out of bounds")?;
                        hasher.update(write_slice);
                        let n_u64 = u64::try_from(n)
                            .context("Failed to convert read bytes count to u64")?;
                        remaining = remaining.saturating_sub(n_u64);
                    }
                }
                Extent::Hole { length, .. } => {
                    let zero_buf = [0_u8; 8 * 1024];
                    let mut remaining = *length;
                    while remaining > 0 {
                        let chunk = usize::try_from(remaining.min(8 * 1024))
                            .context("Failed to convert hole chunk size to usize")?;
                        let zero_slice = zero_buf
                            .get(..chunk)
                            .context("Zero buffer slice index out of bounds")?;
                        hasher.update(zero_slice);
                        let chunk_u64 = u64::try_from(chunk)
                            .context("Failed to convert hole chunk size to u64")?;
                        remaining = remaining.saturating_sub(chunk_u64);
                    }
                }
            }
        }
    }
    */
    reader.seek(SeekFrom::Start(0))?;
    let mut buf = vec![0_u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let slice = buf.get(..n).context("Buffer slice index out of bounds")?;
        hasher.update(slice);
    }
    Ok(hasher.finalize())
}

fn read_payload_at<P: PayloadSource + ?Sized>(
    payload: &mut P,
    offset: u64,
    buf: &mut [u8],
) -> Result<usize> {
    payload.seek(SeekFrom::Start(offset))?;
    let mut read_bytes = 0;
    while read_bytes < buf.len() {
        let Some(tail) = buf.get_mut(read_bytes..) else {
            break;
        };
        let n = payload.read(tail)?;
        if n == 0 {
            break;
        }
        read_bytes = read_bytes.saturating_add(n);
    }
    Ok(read_bytes)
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
    use std::io::Read;

    #[crate::ctb_test]
    fn test_disk_payload_completion_rejects_source_change() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("source");
        std::fs::write(&path, b"original").unwrap();
        let mut source = DiskPayloadSource::open(&path).unwrap();
        let changed =
            filetime::FileTime::from_unix_time(1_234_567, 123_456_700);
        filetime::set_file_mtime(&path, changed).unwrap();
        let stored_changed = filetime::FileTime::from_last_modification_time(
            &std::fs::metadata(&path).unwrap(),
        );
        assert_eq!(stored_changed.unix_seconds(), changed.unix_seconds());
        source.finish().unwrap_err();
        drop(source);
        assert_eq!(
            filetime::FileTime::from_last_modification_time(
                &std::fs::metadata(&path).unwrap()
            ),
            stored_changed
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn capture_snapshot_cleanup_is_idempotent_without_waiving_external_changes()
    -> Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("source");
        std::fs::write(&path, b"original")?;
        let snapshot = SourceSnapshot::capture(&path, false)?;
        let mut source = DiskPayloadSource::open(&path)?;
        source.bind_snapshot(&snapshot)?;
        let original_atime =
            FileTime::from_last_access_time(&source.original_metadata);
        source.orig_times =
            Some((FileTime::from_unix_time(1_234_567, 123), original_atime));
        let before = source.file.metadata()?;
        let warnings = source.finish()?;
        let after = source.file.metadata()?;
        assert_eq!(
            warnings.is_empty(),
            before.ctime() == after.ctime()
                && before.ctime_nsec() == after.ctime_nsec()
        );
        assert_eq!(source.finish()?, warnings);
        assert!(snapshot.validate()?.is_empty());
        filetime::set_file_mtime(
            &path,
            FileTime::from_unix_time(1_111_111, 456),
        )?;
        source.finish().unwrap_err();
        snapshot.validate().unwrap_err();
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn capture_symlink_cleanup_retains_warning_and_own_baseline() -> Result<()>
    {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("link");
        std::os::unix::fs::symlink("target", &path)?;
        let observed = std::fs::symlink_metadata(&path)?;
        let old = FileTime::from_unix_time(1_234_567, 123);
        let can_set_symlink_times = match filetime::set_symlink_file_times(
            &path,
            old,
            FileTime::from_last_modification_time(&observed),
        ) {
            Ok(()) => true,
            Err(err) if err.raw_os_error() == Some(nix::libc::ENOTSUP) => false,
            Err(err) => return Err(err.into()),
        };
        let snapshot = SourceSnapshot::capture(&path, false)?;
        let before = std::fs::symlink_metadata(&path)?;
        snapshot.restore_symlink_access_time(&observed)?;
        let after = std::fs::symlink_metadata(&path)?;
        assert_eq!(
            snapshot.cleanup_warnings()?.is_empty(),
            physical_change_time(&path, &before)?
                == physical_change_time(&path, &after)?
        );
        snapshot.retain_cleanup_warnings(vec![
            "injected symlink cleanup diagnostic".to_owned(),
        ])?;
        let warnings = snapshot.cleanup_warnings()?;
        assert!(!warnings.is_empty());
        assert!(snapshot.validate()?.is_empty());
        snapshot.restore_symlink_access_time(&observed)?;
        assert_eq!(snapshot.cleanup_warnings()?, warnings);
        assert!(snapshot.validate()?.is_empty());
        if can_set_symlink_times {
            filetime::set_symlink_file_times(
                &path,
                old,
                FileTime::from_unix_time(1_234_568, 456),
            )?;
        } else {
            let replacement = directory.path().join("link-replacement");
            std::os::unix::fs::symlink("target-changed", &replacement)?;
            std::fs::rename(&replacement, &path)?;
        }
        snapshot.validate().unwrap_err();
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn capture_snapshot_nanosecond_ctime_is_not_rounded() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("source");
        std::fs::write(&path, b"original")?;
        let snapshot = SourceSnapshot::capture(&path, false)?;
        let mut baseline = snapshot
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("Test lock poisoned"))?;
        let (seconds, nanos) =
            baseline.change_time.context("Missing Unix change time")?;
        let different_nanos = u32::from(nanos == 0);
        baseline.change_time = Some((seconds, different_nanos));
        drop(baseline);
        snapshot.validate().unwrap_err();
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_disk_payload_completion_restores_handle_not_replaced_path() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("source");
        let moved = directory.path().join("moved");
        std::fs::write(&path, b"original").unwrap();
        let mut source = DiskPayloadSource::open(&path).unwrap();
        let original_atime =
            FileTime::from_last_access_time(&source.original_metadata);
        let original_mtime =
            FileTime::from_last_modification_time(&source.original_metadata);
        source.orig_times = Some((original_atime, original_mtime));
        std::fs::rename(&path, &moved).unwrap();
        std::fs::write(&path, b"replacement").unwrap();
        let changed = FileTime::from_unix_time(1_234_567, 123_456_700);
        filetime::set_file_atime(&moved, changed).unwrap();
        filetime::set_file_mtime(&path, changed).unwrap();
        let stored_changed = FileTime::from_last_modification_time(
            &std::fs::metadata(&path).unwrap(),
        );
        assert_eq!(stored_changed.unix_seconds(), changed.unix_seconds());
        source.finish().unwrap();
        assert_eq!(
            FileTime::from_last_access_time(
                &std::fs::metadata(&moved).unwrap()
            ),
            original_atime
        );
        assert_eq!(
            FileTime::from_last_modification_time(
                &std::fs::metadata(&path).unwrap()
            ),
            stored_changed
        );
        source.finish().unwrap();
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_unix_extent_discovery_rejects_uncertain_maps() {
        use nix::errno::Errno;

        for responses in [
            vec![Err(Errno::EINVAL)],
            vec![Err(Errno::EOPNOTSUPP)],
            vec![Err(Errno::ENOSYS)],
            vec![Ok(0), Err(Errno::EIO)],
            vec![Ok(0), Ok(4), Err(Errno::EIO)],
            vec![Ok(-1)],
            vec![Ok(8)],
            vec![Ok(0), Ok(4), Ok(2)],
            vec![Ok(2), Ok(2)],
            vec![Ok(2), Ok(1)],
            vec![Ok(0), Ok(9)],
        ] {
            let mut responses = responses.into_iter();
            let result =
                discover_unix_extents(8, |_, _| responses.next().unwrap());
            assert!(
                result.is_err(),
                "Uncertain extent map accepted: {result:?}"
            );
        }
        let error =
            discover_unix_extents(8, |_, _| Err(Errno::EIO)).unwrap_err();
        assert_eq!(
            error
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error(),
            std::io::Error::from(Errno::EIO).raw_os_error()
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_unix_extent_discovery_preserves_complete_maps() {
        use nix::errno::Errno;

        assert!(
            discover_unix_extents(0, |_, _| panic!("Empty file must not seek"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            discover_unix_extents(8, |_, _| Err(Errno::ENXIO)).unwrap(),
            vec![Extent::Hole {
                offset: 0,
                length: 8
            }]
        );
        let mut responses = vec![Ok(2), Ok(4), Ok(6), Ok(8)].into_iter();
        assert_eq!(
            discover_unix_extents(8, |_, _| responses.next().unwrap()).unwrap(),
            vec![
                Extent::Hole {
                    offset: 0,
                    length: 2
                },
                Extent::Data {
                    offset: 2,
                    length: 2
                },
                Extent::Hole {
                    offset: 4,
                    length: 2
                },
                Extent::Data {
                    offset: 6,
                    length: 2
                },
            ]
        );
        let mut responses = vec![Ok(0), Ok(4), Err(Errno::ENXIO)].into_iter();
        assert_eq!(
            discover_unix_extents(8, |_, _| responses.next().unwrap()).unwrap(),
            vec![
                Extent::Data {
                    offset: 0,
                    length: 4
                },
                Extent::Hole {
                    offset: 4,
                    length: 4
                },
            ]
        );
    }

    #[crate::ctb_test]
    fn test_reader_payload_source_buffering_and_streaming() {
        let sample_data =
            b"Hello, world! This is a test streaming payload for detection.";
        let mut source = ReaderPayloadSource::new(&sample_data[..]);

        let mut probe = [0u8; 5];
        let n = source.read_at(0, &mut probe).unwrap();
        assert_eq!(n, 5);
        assert_eq!(&probe, b"Hello");

        let mut probe2 = [0u8; 6];
        let n2 = source.read_at(7, &mut probe2).unwrap();
        assert_eq!(n2, 6);
        assert_eq!(&probe2, b"world!");

        // Stream via Read trait: yields all bytes from the start
        let mut full_output = Vec::new();
        source.read_to_end(&mut full_output).unwrap();
        assert_eq!(&full_output[..], &sample_data[..]);
    }

    #[crate::ctb_test]
    fn test_reader_payload_source_seek_within_buffer() {
        let sample_data = b"0123456789ABCDEF";
        let mut source = ReaderPayloadSource::new(&sample_data[..]);

        let mut probe = [0u8; 8];
        source.read_at(0, &mut probe).unwrap();

        let pos = source.seek(SeekFrom::Start(4)).unwrap();
        assert_eq!(pos, 4);

        let mut out = [0u8; 4];
        source.read_exact(&mut out).unwrap();
        assert_eq!(&out, b"4567");
    }

    #[crate::ctb_test]
    fn test_missing_exact_and_alignable_holes_cross_granularity() {
        let expected = vec![
            Extent::Data {
                offset: 0,
                length: 100,
            },
            Extent::Hole {
                offset: 100,
                length: 130_972,
            },
            Extent::Data {
                offset: 131_072,
                length: 4096,
            },
            Extent::Hole {
                offset: 135_168,
                length: 4096,
            },
        ];

        // 64 KiB block destination preserves the aligned [65536, 131072) interior hole,
        // while allocating [0, 65536) (shared with Data 0..100) and [131072, 139264) (< 64 KiB tail).
        let actual_64k_preserved = vec![
            Extent::Data {
                offset: 0,
                length: 65_536,
            },
            Extent::Hole {
                offset: 65_536,
                length: 65_536,
            },
            Extent::Data {
                offset: 131_072,
                length: 8192,
            },
        ];
        assert_eq!(
            missing_exact_holes(&expected, &actual_64k_preserved),
            vec![(100, 130_972), (135_168, 4096)]
        );
        assert!(!has_unpreserved_alignable_holes(
            &expected,
            &actual_64k_preserved,
            65_536
        ));
        // On a 4 KiB block destination, [4096, 131072) and [135168, 139264) ARE alignable,
        // so losing them is flagged as unpreserved alignable holes!
        assert!(has_unpreserved_alignable_holes(
            &expected,
            &actual_64k_preserved,
            4096
        ));

        // Completely flattened dense file loses the 64 KiB aligned interior [65536, 131072) too.
        let actual_dense = vec![Extent::Data {
            offset: 0,
            length: 139_264,
        }];
        assert!(has_unpreserved_alignable_holes(
            &expected,
            &actual_dense,
            65_536
        ));
    }

    #[crate::ctb_test]
    fn test_rhapsody_ufs_parent_synthesized_symlink_attr_matching() {
        assert!(symlink_attrs_match_enclosing_parent(
            "ufs",
            0o120_750,
            (925_519_584, 0),
            (925_519_586, 0),
            0o040_750,
            (925_519_584, 0),
            (925_519_586, 0),
        ));
        assert!(symlink_attrs_match_enclosing_parent(
            "ufs",
            0o121_777,
            (925_519_584, 0),
            (925_519_584, 0),
            0o041_777,
            (925_519_584, 0),
            (925_519_584, 0),
        ));
        assert!(!symlink_attrs_match_enclosing_parent(
            "ufs",
            0o120_755,
            (925_519_584, 0),
            (925_519_586, 0),
            0o040_700,
            (925_519_584, 0),
            (925_519_586, 0),
        ));
        // Darwin 1.x (`xnu-103`) HFS+ (`map_bsd_fstype("hfs") == "hfsplus"`)
        // synthesizes fixed `0o755` symlink permissions even inside `0o700`
        // `tempdir` parents while inheriting parent `mtime`/`ctime`.
        assert!(symlink_attrs_match_enclosing_parent(
            "hfsplus",
            0o120_755,
            (969_413_411, 0),
            (969_413_411, 0),
            0o040_700,
            (969_413_411, 0),
            (969_413_411, 0),
        ));
        assert!(!symlink_attrs_match_enclosing_parent(
            "hfsplus",
            0o120_777,
            (969_413_411, 0),
            (969_413_411, 0),
            0o040_700,
            (969_413_411, 0),
            (969_413_411, 0),
        ));
        assert!(!symlink_attrs_match_enclosing_parent(
            "apfs",
            0o120_755,
            (969_413_411, 0),
            (969_413_411, 0),
            0o040_755,
            (969_413_411, 0),
            (969_413_411, 0),
        ));
        assert!(!symlink_attrs_match_enclosing_parent(
            "ufs",
            0o120_700,
            (925_519_580, 0),
            (925_519_586, 0),
            0o040_700,
            (925_519_584, 0),
            (925_519_586, 0),
        ));
        assert!(is_legacy_parent_symlink_kernel_name(b"Rhapsody", b"5.3"));
        assert!(is_legacy_parent_symlink_kernel_name(b"Darwin", b"1.2"));
        assert!(!is_legacy_parent_symlink_kernel_name(b"Darwin", b"7.9.0"));
        assert!(!is_legacy_parent_symlink_kernel_name(b"Linux", b"6.12.0"));
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_sync_shared_inode_restored_ctime_chain_and_external_rejection() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("first");
        let second = dir.path().join("second");
        std::fs::write(&first, b"hardlink payload").unwrap();
        std::fs::hard_link(&first, &second).unwrap();

        let snap_first = SourceSnapshot::capture(&first, false).unwrap();
        let snap_second = SourceSnapshot::capture(&second, false).unwrap();
        let orig_ctime =
            snap_first.state.lock().unwrap().change_time.unwrap();

        // Simulate a verified two-step non-mutating `atime`-restoration `ctime`
        // advance (`orig -> c1 -> c2`) recorded on `snap_second`.
        let c1 = Some((orig_ctime.0.saturating_add(1), orig_ctime.1));
        let c2 = Some((orig_ctime.0.saturating_add(2), orig_ctime.1));
        {
            let mut st2 = snap_second.state.lock().unwrap();
            st2.accepted_change_times.push(c1);
            st2.accepted_change_times.push(c2);
            st2.change_time = c2;
        }
        snap_first
            .sync_shared_inode_restored_ctime(&snap_second)
            .unwrap();
        assert_eq!(snap_first.state.lock().unwrap().change_time, c2);

        // An unrelated snapshot whose `accepted_change_times` does NOT bridge
        // `c2` (e.g., captured after an external modification at `c_ext`) must
        // NOT overwrite `snap_first.change_time`.
        let snap_external = SourceSnapshot::capture(&second, false).unwrap();
        let c_ext = Some((orig_ctime.0.saturating_add(99), orig_ctime.1));
        let c_ext_after =
            Some((orig_ctime.0.saturating_add(100), orig_ctime.1));
        {
            let mut st_ext = snap_external.state.lock().unwrap();
            st_ext.accepted_change_times = vec![c_ext, c_ext_after];
            st_ext.change_time = c_ext_after;
        }
        snap_first
            .sync_shared_inode_restored_ctime(&snap_external)
            .unwrap();
        assert_eq!(snap_first.state.lock().unwrap().change_time, c2);
    }
}
