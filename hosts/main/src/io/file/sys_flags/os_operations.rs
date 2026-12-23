// SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 AND BSD-3-Clause AND PSF-2.0 AND 0BSD
// SPDX-License-Identifier for parts derived from Swift System: Apache-2.0
// SPDX-License-Identifier for parts derived from DragonFly BSD, FreeBSD, NetBSD, and OpenBSD: BSD-3-Clause
// SPDX-License-Identifier for parts derived from CPython: PSF-2.0 AND 0BSD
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

//! Cross-platform file flag settability queries, raw bitmask conversion, and OS `chflags`/`FS_IOC_SETFLAGS`/Win32 adapters.

// See full license details at end of this file

// License information for parts derived from DragonFly BSD:

/*-
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 */
// See full license details at end of this file

// License information for parts derived from FreeBSD:

/*
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 */
// See full license details at end of this file

/* License information for parts derived from OpenBSD:
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 */
// See full license details at end of this file

/* License information for parts derived from NetBSD:
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 */
// See full license details at end of this file

/* License information for parts derived from the Swift System open source project:

// Copyright (c) 2025 - 2026 Apple Inc. and the Swift System project authors
// Licensed under Apache License v2.0 with Runtime Library Exception
//
// See https://swift.org/LICENSE.txt for license information
*/
// See full license details at end of this file

/* Swift provides this helpful table (from Sources/System/FileSystem/FileFlags.swift https://github.com/apple/swift-system/blob/1b452c2996c677d8e435bf0b766fc927176d8c77/Sources/System/FileSystem/FileFlags.swift):


// |------------------------|
// | Swift API to C Mapping |
// |------------------------------------------------------------------|
// | FileFlags        | Darwin        | FreeBSD       | OpenBSD       |
// |------------------|---------------|---------------|---------------|
// | noDump           | UF_NODUMP     | UF_NODUMP     | UF_NODUMP     |
// | userImmutable    | UF_IMMUTABLE  | UF_IMMUTABLE  | UF_IMMUTABLE  |
// | userAppend       | UF_APPEND     | UF_APPEND     | UF_APPEND     |
// | archived         | SF_ARCHIVED   | SF_ARCHIVED   | SF_ARCHIVED   |
// | systemImmutable  | SF_IMMUTABLE  | SF_IMMUTABLE  | SF_IMMUTABLE  |
// | systemAppend     | SF_APPEND     | SF_APPEND     | SF_APPEND     |
// | opaque           | UF_OPAQUE     | UF_OPAQUE     | N/A           |
// | hidden           | UF_HIDDEN     | UF_HIDDEN     | N/A           |
// | systemNoUnlink   | SF_NOUNLINK   | SF_NOUNLINK   | N/A           |
// | compressed       | UF_COMPRESSED | N/A           | N/A           |
// | tracked          | UF_TRACKED    | N/A           | N/A           |
// | dataVault        | UF_DATAVAULT  | N/A           | N/A           |
// | restricted       | SF_RESTRICTED | N/A           | N/A           |
// | firmlink         | SF_FIRMLINK   | N/A           | N/A           |
// | dataless         | SF_DATALESS   | N/A           | N/A           |
// | userNoUnlink     | N/A           | UF_NOUNLINK   | N/A           |
// | offline          | N/A           | UF_OFFLINE    | N/A           |
// | readOnly         | N/A           | UF_READONLY   | N/A           |
// | reparse          | N/A           | UF_REPARSE    | N/A           |
// | sparse           | N/A           | UF_SPARSE     | N/A           |
// | system           | N/A           | UF_SYSTEM     | N/A           |
// | snapshot         | N/A           | SF_SNAPSHOT   | N/A           |
// |------------------|---------------|---------------|---------------|

*/

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Returns the settability classification of a file flag on the given OS.
#[must_use]
pub const fn flag_settability(flag: FileFlag, os: OsFamily) -> FlagSettability {
    match os {
        OsFamily::Darwin => darwin_flag_settability(flag),
        OsFamily::FreeBSD => freebsd_flag_settability(flag),
        OsFamily::OpenBSD => openbsd_flag_settability(flag),
        OsFamily::DragonFly => dragonfly_flag_settability(flag),
        OsFamily::NetBSD => netbsd_flag_settability(flag),
        OsFamily::Linux => linux_flag_settability(flag),
        OsFamily::Windows => windows_flag_settability(flag),
        OsFamily::Other => FlagSettability::Unsupported,
    }
}

/// Parses a platform raw file flag bitmask according to the specified OS family.
///
/// Returns the list of parsed [`FileFlag`]s and a boolean indicating whether any
/// unparsed bits remain.
#[must_use]
pub fn parse_platform_flags(
    raw_val: u64,
    os: OsFamily,
) -> (Vec<FileFlag>, bool) {
    let Ok(raw_u32) = u32::try_from(raw_val) else {
        return (Vec::new(), true);
    };
    match os {
        OsFamily::Darwin => parse_darwin_flags(raw_u32),
        OsFamily::FreeBSD => parse_freebsd_flags(raw_u32),
        OsFamily::OpenBSD => parse_openbsd_flags(raw_u32),
        OsFamily::DragonFly => parse_dragonfly_flags(raw_u32),
        OsFamily::NetBSD => parse_netbsd_flags(raw_u32),
        OsFamily::Linux => parse_linux_flags(raw_u32),
        OsFamily::Windows => parse_windows_flags(raw_u32),
        OsFamily::Other => (Vec::new(), raw_val != 0),
    }
}

////////////////////////////////////////////////////////////////////////////////

/// Reads OS-specific flags from `path`.
#[cfg_attr(
    any(target_os = "openbsd", target_os = "dragonfly"),
    expect(
        unsafe_code,
        reason = "OpenBSD and DragonFly BSD st_flags inspection requires unsafe libc lstat FFI"
    )
)]
pub fn query_file_flags(
    path: &Path,
    is_symlink: bool,
) -> Result<(Vec<FileFlag>, Option<PlatformRawFlags>)> {
    if is_symlink && cfg!(target_os = "linux") {
        // Linux symlinks do not support FS_IOC_GETFLAGS.
        return Ok((Vec::new(), None));
    }

    #[cfg(target_os = "linux")]
    {
        use rustix::fs::ioctl_getflags;
        use std::os::unix::fs::OpenOptionsExt;

        let sym_meta = std::fs::symlink_metadata(path)?;
        if !sym_meta.is_file() && !sym_meta.is_dir() {
            return Ok((Vec::new(), None));
        }

        // ioctl FS_IOC_GETFLAGS only works on regular files/directories.
        // Open with O_NONBLOCK to prevent blocking on special files or FIFOs.
        let f = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)
            .with_context(|| {
                format!(
                    "Failed to open {} for file flag capture",
                    path.display()
                )
            })?;

        let iflags = match ioctl_getflags(&f) {
            Ok(flags) => flags,
            Err(error)
                if error == rustix::io::Errno::NOTTY
                    || error == rustix::io::Errno::OPNOTSUPP =>
            {
                return Ok((Vec::new(), None));
            }
            Err(error) => {
                return Err(error).context("Failed to read file flags");
            }
        };

        let (flags, _has_unparsed) = parse_linux_flags(iflags.bits());
        let raw_u64 = u64::from(iflags.bits());
        let platform_raw = PlatformRawFlags::from_raw(raw_u64);

        Ok((flags, Some(platform_raw)))
    }

    #[cfg(target_vendor = "apple")]
    {
        use std::os::darwin::fs::MetadataExt;
        let meta = std::fs::symlink_metadata(path)?;
        let raw_val = meta.st_flags();

        let (flags, _has_unparsed) = parse_darwin_flags(raw_val);
        let raw_u64 = u64::from(raw_val);
        let platform_raw = PlatformRawFlags::from_raw(raw_u64);

        Ok((flags, Some(platform_raw)))
    }

    #[cfg(target_os = "freebsd")]
    {
        use std::os::freebsd::fs::MetadataExt;
        let meta = std::fs::symlink_metadata(path)?;
        let raw_val = meta.st_flags();

        let (flags, _has_unparsed) = parse_freebsd_flags(raw_val);
        let raw_u64 = u64::from(raw_val);
        let platform_raw = PlatformRawFlags::from_raw(raw_u64);

        Ok((flags, Some(platform_raw)))
    }

    #[cfg(target_os = "openbsd")]
    {
        use std::ffi::CString;
        use std::mem::MaybeUninit;
        use std::os::unix::ffi::OsStrExt;

        let c_path = CString::new(path.as_os_str().as_bytes())?;
        let mut stat_buf = MaybeUninit::<libc::stat>::uninit();
        let res =
            unsafe { libc::lstat(c_path.as_ptr(), stat_buf.as_mut_ptr()) };
        if res != 0 {
            let err = std::io::Error::last_os_error();
            anyhow::bail!("lstat failed for {}: {err}", path.display());
        }
        let stat_buf = unsafe { stat_buf.assume_init() };
        let raw_val = stat_buf.st_flags;

        let (flags, _has_unparsed) = parse_openbsd_flags(raw_val);
        let raw_u64 = u64::from(raw_val);
        let platform_raw = PlatformRawFlags::from_raw(raw_u64);

        Ok((flags, Some(platform_raw)))
    }

    #[cfg(target_os = "dragonfly")]
    {
        use std::ffi::CString;
        use std::mem::MaybeUninit;
        use std::os::unix::ffi::OsStrExt;

        let c_path = CString::new(path.as_os_str().as_bytes())?;
        let mut stat_buf = MaybeUninit::<libc::stat>::uninit();
        let res =
            unsafe { libc::lstat(c_path.as_ptr(), stat_buf.as_mut_ptr()) };
        if res != 0 {
            let err = std::io::Error::last_os_error();
            anyhow::bail!("lstat failed for {}: {err}", path.display());
        }
        let stat_buf = unsafe { stat_buf.assume_init() };
        let raw_val = stat_buf.st_flags;

        let (flags, _has_unparsed) = parse_dragonfly_flags(raw_val);
        let raw_u64 = u64::from(raw_val);
        let platform_raw = PlatformRawFlags::from_raw(raw_u64);

        Ok((flags, Some(platform_raw)))
    }

    #[cfg(not(any(
        target_os = "linux",
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    )))]
    {
        let _ = path;
        Ok((Vec::new(), None))
    }
}

/// Compares raw flags for equality, allowing kernel-managed (non-settable)
/// flags to differ when comparing within the specified OS.
#[must_use]
pub fn raw_flags_match(
    expected: &PlatformRawFlags,
    actual: &PlatformRawFlags,
    os: OsFamily,
) -> bool {
    if expected == actual {
        return true;
    }
    let settable_mask: u64 = match os {
        OsFamily::Linux => u64::from(LINUX_SETTABLE_MASK),
        OsFamily::Darwin => u64::from(DARWIN_SETTABLE_MASK),
        OsFamily::FreeBSD => u64::from(FREEBSD_SETTABLE_MASK),
        OsFamily::OpenBSD => u64::from(OPENBSD_SETTABLE_MASK),
        OsFamily::DragonFly => u64::from(DRAGONFLY_SETTABLE_MASK),
        OsFamily::NetBSD => u64::from(NETBSD_SETTABLE_MASK),
        _ => return false,
    };
    (expected.raw_value & settable_mask) == (actual.raw_value & settable_mask)
        && expected.has_unparsed_flags(os) == actual.has_unparsed_flags(os)
}

/// Applies file flags to `path`.
///
/// If `strict_lossless` is true, fails with an error if flags cannot be
/// losslessly transferred.
#[cfg_attr(
    any(
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    ),
    expect(
        unsafe_code,
        reason = "Invoking BSD chflags system call requires unsafe C FFI"
    )
)]
pub fn apply_file_flags(
    path: &Path,
    flags: &[FileFlag],
    raw: Option<&PlatformRawFlags>,
    strict_lossless: bool,
) -> Result<()> {
    apply_file_flags_with_source(
        path,
        flags,
        raw,
        OsFamily::CURRENT,
        strict_lossless,
    )
}

/// Applies file flags to `path` with a known source operating system.
///
/// If `strict_lossless` is true, fails with an error if flags cannot be
/// losslessly transferred.
#[cfg_attr(
    any(
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    ),
    expect(
        unsafe_code,
        reason = "Invoking BSD chflags system call requires unsafe C FFI"
    )
)]
pub fn apply_file_flags_with_source(
    path: &Path,
    flags: &[FileFlag],
    raw: Option<&PlatformRawFlags>,
    source_os: OsFamily,
    strict_lossless: bool,
) -> Result<()> {
    apply_file_flags_native(path, flags, raw, source_os, strict_lossless)?;
    let is_symlink = std::fs::symlink_metadata(path)?.file_type().is_symlink();
    let (actual, actual_raw) = query_file_flags(path, is_symlink)?;
    let semantic_match = flags.iter().all(|flag| actual.contains(flag))
        && actual.iter().all(|flag| {
            flags.contains(flag)
                || !flag.settability(OsFamily::CURRENT).is_settable()
        });
    let raw_match = raw.is_none_or(|expected| {
        actual_raw.as_ref().is_some_and(|actual_val| {
            raw_flags_match(expected, actual_val, source_os)
        })
    });
    if !semantic_match || !raw_match {
        if strict_lossless {
            anyhow::bail!(
                "File flags could not be reproduced on {}: expected {flags:?}/{raw:?}, got {actual:?}/{actual_raw:?}",
                path.display()
            );
        }
        warn_fmt!(
            "File flags could not be reproduced on {}: expected {flags:?}/{raw:?}, got {actual:?}/{actual_raw:?}; retain the journal",
            path.display()
        );
    }
    Ok(())
}

#[cfg_attr(
    any(
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    ),
    expect(
        unsafe_code,
        reason = "Invoking BSD chflags system calls requires unsafe C FFI"
    )
)]
fn apply_file_flags_native(
    path: &Path,
    flags: &[FileFlag],
    raw: Option<&PlatformRawFlags>,
    source_os: OsFamily,
    strict_lossless: bool,
) -> Result<()> {
    if let Some(raw_info) = raw {
        if raw_info.has_unparsed_flags(source_os)
            && source_os != OsFamily::CURRENT
        {
            if strict_lossless {
                anyhow::bail!(
                    "Cannot losslessly restore unparsed file flags from {} on target {}: {}",
                    source_os.as_str(),
                    OsFamily::CURRENT.as_str(),
                    path.display()
                );
            }
            warn_fmt!(
                "Skipping unparsed file flags ({:#x}) from {} on target {} for {} (best-effort)",
                raw_info.raw_value,
                source_os.as_str(),
                OsFamily::CURRENT.as_str(),
                path.display()
            );
        }
    }

    #[cfg(target_os = "linux")]
    {
        use rustix::fs::{IFlags, ioctl_getflags, ioctl_setflags};
        use std::fs::OpenOptions;
        use std::os::unix::fs::OpenOptionsExt;

        let sym_meta = std::fs::symlink_metadata(path)?;
        if !sym_meta.is_file() && !sym_meta.is_dir() {
            return Ok(());
        }

        // Open with write permissions or fallback to read-only for ioctl
        let f = match OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
            .open(path)
        {
            Ok(file) => file,
            Err(_) => OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
                .open(path)?,
        };

        let mut target_mask: u32 = 0;
        let mut has_linux_raw = false;

        if let Some(raw_info) = raw {
            if source_os == OsFamily::Linux {
                let bits = u32::try_from(raw_info.raw_value)
                    .context("Invalid Linux file flag width")?;
                target_mask = bits & LINUX_SETTABLE_MASK;
                has_linux_raw = true;
            }
        }

        if !has_linux_raw {
            target_mask = linux_flags_to_mask(flags, strict_lossless, path)?
                & LINUX_SETTABLE_MASK;
        }

        let current = match ioctl_getflags(&f) {
            Ok(current) => current.bits(),
            Err(error)
                if error == rustix::io::Errno::NOTTY
                    || error == rustix::io::Errno::OPNOTSUPP =>
            {
                return Ok(());
            }
            Err(error) => {
                return Err(error).context("Failed to read destination flags");
            }
        };
        let target_bits = target_mask | (current & !LINUX_SETTABLE_MASK);
        if current != target_bits {
            let target_iflags = IFlags::from_bits_retain(target_bits);
            if let Err(e) = ioctl_setflags(&f, target_iflags) {
                if !strict_lossless {
                    let mut current_accum = current;

                    // 1. Grouped user-settable attempt
                    let user_bits = (target_mask & LINUX_USER_SETTABLE_MASK)
                        | (current & !LINUX_USER_SETTABLE_MASK);
                    if user_bits != current {
                        let user_target = IFlags::from_bits_retain(user_bits);
                        if ioctl_setflags(&f, user_target).is_ok() {
                            current_accum = user_bits;
                        }
                    }

                    // 2. Individual bit-by-bit retry for any remaining differing bits
                    if current_accum != target_bits {
                        // Crucial: test immutable and append last to prevent lockout
                        let is_lockout = |b: u32| {
                            b == LINUX_FS_IMMUTABLE_FL
                                || b == LINUX_FS_APPEND_FL
                        };

                        let mut diff_bits = Vec::new();
                        for i in 0u8..32 {
                            if let Some(bit) = 1u32.checked_shl(u32::from(i)) {
                                if (target_bits & bit) != (current_accum & bit)
                                {
                                    diff_bits.push(bit);
                                }
                            }
                        }
                        diff_bits.sort_by_key(|&b| is_lockout(b));

                        for bit in diff_bits {
                            let candidate =
                                (current_accum & !bit) | (target_bits & bit);
                            if candidate != current_accum {
                                let cand_target =
                                    IFlags::from_bits_retain(candidate);
                                if ioctl_setflags(&f, cand_target).is_ok() {
                                    current_accum = candidate;
                                }
                            }
                        }
                    }

                    if current_accum != current {
                        warn_fmt!(
                            "ioctl_setflags partially applied flags ({:#x} of {:#x}) for {} (best-effort)",
                            current_accum,
                            target_bits,
                            path.display()
                        );
                        return Ok(());
                    } else if (e == rustix::io::Errno::PERM
                        || e == rustix::io::Errno::ACCESS)
                        && (target_bits & !LINUX_USER_SETTABLE_MASK) != 0
                    {
                        warn_fmt!(
                            "Skipping privileged file flags ({:#x}) for {} (best-effort: {e})",
                            target_bits & !LINUX_USER_SETTABLE_MASK,
                            path.display()
                        );
                        return Ok(());
                    }
                }

                if strict_lossless {
                    anyhow::bail!(
                        "Failed to set file flags via ioctl for {}: {e}",
                        path.display()
                    );
                }
                warn_fmt!(
                    "Failed to set file flags via ioctl for {}: {e} (proceeding best-effort)",
                    path.display()
                );
            }
        }

        Ok(())
    }

    #[cfg(any(
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    ))]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;

        let mut target_mask: u32 = 0;
        let mut has_bsd_raw = false;

        if let Some(raw_info) = raw {
            if source_os == OsFamily::CURRENT {
                target_mask = u32::try_from(raw_info.raw_value)
                    .context("Invalid BSD file flag width")?;
                has_bsd_raw = true;
            }
        }

        if !has_bsd_raw {
            #[cfg(target_vendor = "apple")]
            {
                target_mask =
                    darwin_flags_to_mask(flags, strict_lossless, path)?;
            }
            #[cfg(target_os = "freebsd")]
            {
                target_mask =
                    freebsd_flags_to_mask(flags, strict_lossless, path)?;
            }
            #[cfg(target_os = "openbsd")]
            {
                target_mask =
                    openbsd_flags_to_mask(flags, strict_lossless, path)?;
            }
            #[cfg(target_os = "dragonfly")]
            {
                target_mask =
                    dragonfly_flags_to_mask(flags, strict_lossless, path)?;
            }
        }

        if std::fs::symlink_metadata(path)?.file_type().is_symlink() {
            return Ok(());
        }
        let (_, current) = query_file_flags(path, false)?;
        if current
            .as_ref()
            .is_none_or(|record| record.raw_value != u64::from(target_mask))
        {
            let c_path = CString::new(path.as_os_str().as_bytes())?;
            #[cfg(target_vendor = "apple")]
            // SAFETY: `c_path` is a live NUL-terminated CString and `target_mask` is a plain integer bitmask.
            let res = unsafe { libc::chflags(c_path.as_ptr(), target_mask) };
            #[cfg(target_os = "freebsd")]
            // SAFETY: `c_path` is a live NUL-terminated CString and `target_mask` is a plain integer bitmask.
            let res = unsafe {
                libc::chflags(c_path.as_ptr(), libc::c_ulong::from(target_mask))
            };
            #[cfg(target_os = "openbsd")]
            // SAFETY: `c_path` is a live NUL-terminated CString and `target_mask` is a plain integer bitmask.
            let res = unsafe { libc::chflags(c_path.as_ptr(), target_mask) };
            #[cfg(target_os = "dragonfly")]
            // SAFETY: `c_path` is a live NUL-terminated CString and `target_mask` is a plain integer bitmask.
            let res = unsafe {
                libc::chflags(c_path.as_ptr(), libc::c_ulong::from(target_mask))
            };

            if res != 0 {
                // In best-effort mode, if setting all flags failed (e.g. due to
                // read-only or kernel-managed flags like SF_DATALESS or
                // SF_SNAPSHOT), retry with only settable flags so
                // user-modifiable flags are written as well as possible.
                if !strict_lossless {
                    #[cfg(target_vendor = "apple")]
                    let settable_mask = target_mask & DARWIN_SETTABLE_MASK;
                    #[cfg(target_os = "freebsd")]
                    let settable_mask = target_mask & FREEBSD_SETTABLE_MASK;
                    #[cfg(target_os = "openbsd")]
                    let settable_mask = target_mask & OPENBSD_SETTABLE_MASK;
                    #[cfg(target_os = "dragonfly")]
                    let settable_mask = target_mask & DRAGONFLY_SETTABLE_MASK;

                    if settable_mask != target_mask && settable_mask != 0 {
                        #[cfg(target_vendor = "apple")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `settable_mask` is a plain integer bitmask.
                        let retry_res = unsafe {
                            libc::chflags(c_path.as_ptr(), settable_mask)
                        };
                        #[cfg(target_os = "freebsd")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `settable_mask` is a plain integer bitmask.
                        let retry_res = unsafe {
                            libc::chflags(
                                c_path.as_ptr(),
                                libc::c_ulong::from(settable_mask),
                            )
                        };
                        #[cfg(target_os = "openbsd")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `settable_mask` is a plain integer bitmask.
                        let retry_res = unsafe {
                            libc::chflags(c_path.as_ptr(), settable_mask)
                        };
                        #[cfg(target_os = "dragonfly")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `settable_mask` is a plain integer bitmask.
                        let retry_res = unsafe {
                            libc::chflags(
                                c_path.as_ptr(),
                                libc::c_ulong::from(settable_mask),
                            )
                        };

                        if retry_res == 0 {
                            warn_fmt!(
                                "chflags partially applied settable flags ({:#x} of {:#x}) for {} (best-effort)",
                                settable_mask,
                                target_mask,
                                path.display()
                            );
                            return Ok(());
                        }
                    }

                    // Fallback to user-only flags if superuser flags (SF_*) caused failure
                    #[cfg(target_vendor = "apple")]
                    let user_mask = target_mask & DARWIN_UF_SETTABLE;
                    #[cfg(target_os = "freebsd")]
                    let user_mask = target_mask & FREEBSD_UF_SETTABLE;
                    #[cfg(target_os = "openbsd")]
                    let user_mask = target_mask & OPENBSD_UF_SETTABLE;
                    #[cfg(target_os = "dragonfly")]
                    let user_mask = target_mask & DRAGONFLY_UF_SETTABLE;

                    if user_mask != settable_mask && user_mask != 0 {
                        #[cfg(target_vendor = "apple")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `user_mask` is a plain integer bitmask.
                        let user_retry = unsafe {
                            libc::chflags(c_path.as_ptr(), user_mask)
                        };
                        #[cfg(target_os = "freebsd")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `user_mask` is a plain integer bitmask.
                        let user_retry = unsafe {
                            libc::chflags(
                                c_path.as_ptr(),
                                libc::c_ulong::from(user_mask),
                            )
                        };
                        #[cfg(target_os = "openbsd")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `user_mask` is a plain integer bitmask.
                        let user_retry = unsafe {
                            libc::chflags(c_path.as_ptr(), user_mask)
                        };
                        #[cfg(target_os = "dragonfly")]
                        // SAFETY: `c_path` is a live NUL-terminated CString and `user_mask` is a plain integer bitmask.
                        let user_retry = unsafe {
                            libc::chflags(
                                c_path.as_ptr(),
                                libc::c_ulong::from(user_mask),
                            )
                        };

                        if user_retry == 0 {
                            warn_fmt!(
                                "chflags partially applied user-settable flags ({:#x} of {:#x}) for {} (best-effort)",
                                user_mask,
                                target_mask,
                                path.display()
                            );
                            return Ok(());
                        }
                    }

                    // 3. Individual bit-by-bit retry for any remaining differing bits
                    // Reason for fallback: initial flags query failure defaults starting bitmask to 0 for incremental retry
                    let init_mask = current
                        .as_ref()
                        .and_then(|r| u32::try_from(r.raw_value).ok())
                        .unwrap_or(0);
                    let mut current_mask = init_mask;

                    #[cfg(target_vendor = "apple")]
                    let is_lockout = |b: u32| {
                        b == DARWIN_UF_IMMUTABLE
                            || b == DARWIN_SF_IMMUTABLE
                            || b == DARWIN_UF_APPEND
                            || b == DARWIN_SF_APPEND
                    };
                    #[cfg(target_os = "freebsd")]
                    let is_lockout = |b: u32| {
                        b == FREEBSD_UF_IMMUTABLE
                            || b == FREEBSD_SF_IMMUTABLE
                            || b == FREEBSD_UF_APPEND
                            || b == FREEBSD_SF_APPEND
                    };
                    #[cfg(target_os = "openbsd")]
                    let is_lockout = |b: u32| {
                        b == OPENBSD_UF_IMMUTABLE
                            || b == OPENBSD_SF_IMMUTABLE
                            || b == OPENBSD_UF_APPEND
                            || b == OPENBSD_SF_APPEND
                    };
                    #[cfg(target_os = "dragonfly")]
                    let is_lockout = |b: u32| {
                        b == DRAGONFLY_UF_IMMUTABLE
                            || b == DRAGONFLY_SF_IMMUTABLE
                            || b == DRAGONFLY_UF_APPEND
                            || b == DRAGONFLY_SF_APPEND
                    };

                    let mut diff_bits = Vec::new();
                    for i in 0u8..32 {
                        if let Some(bit) = 1u32.checked_shl(u32::from(i)) {
                            if (target_mask & bit) != (current_mask & bit) {
                                diff_bits.push(bit);
                            }
                        }
                    }
                    diff_bits.sort_by_key(|&b| is_lockout(b));

                    for bit in diff_bits {
                        let candidate =
                            (current_mask & !bit) | (target_mask & bit);
                        if candidate != current_mask {
                            #[cfg(target_vendor = "apple")]
                            // SAFETY: `c_path` is a live NUL-terminated CString and `candidate` is a plain integer bitmask.
                            let b_res = unsafe {
                                libc::chflags(c_path.as_ptr(), candidate)
                            };
                            #[cfg(target_os = "freebsd")]
                            // SAFETY: `c_path` is a live NUL-terminated CString and `candidate` is a plain integer bitmask.
                            let b_res = unsafe {
                                libc::chflags(
                                    c_path.as_ptr(),
                                    libc::c_ulong::from(candidate),
                                )
                            };
                            #[cfg(target_os = "openbsd")]
                            // SAFETY: `c_path` is a live NUL-terminated CString and `candidate` is a plain integer bitmask.
                            let b_res = unsafe {
                                libc::chflags(c_path.as_ptr(), candidate)
                            };
                            #[cfg(target_os = "dragonfly")]
                            // SAFETY: `c_path` is a live NUL-terminated CString and `candidate` is a plain integer bitmask.
                            let b_res = unsafe {
                                libc::chflags(
                                    c_path.as_ptr(),
                                    libc::c_ulong::from(candidate),
                                )
                            };

                            if b_res == 0 {
                                current_mask = candidate;
                            }
                        }
                    }

                    if current_mask != init_mask {
                        warn_fmt!(
                            "chflags partially applied individual flags ({:#x} of {:#x}) for {} (best-effort)",
                            current_mask,
                            target_mask,
                            path.display()
                        );
                        return Ok(());
                    }
                }

                let err = std::io::Error::last_os_error();
                if strict_lossless {
                    anyhow::bail!(
                        "chflags failed to apply flags ({:#x}) to {}: {err}",
                        target_mask,
                        path.display()
                    );
                } else {
                    warn_fmt!(
                        "chflags failed to apply flags ({:#x}) to {}: {err} (proceeding best-effort)",
                        target_mask,
                        path.display()
                    );
                }
            }
        }

        Ok(())
    }

    #[cfg(not(any(
        target_os = "linux",
        target_vendor = "apple",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "dragonfly"
    )))]
    {
        if !flags.is_empty() || raw.is_some() {
            if strict_lossless {
                anyhow::bail!(
                    "Host OS does not support setting file flags for {}",
                    path.display()
                );
            }
            warn_fmt!(
                "Host OS does not support setting file flags for {} (proceeding best-effort)",
                path.display()
            );
        }
        Ok(())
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
    use std::path::Path;

    const ALL_FLAGS: [FileFlag; 58] = [
        FileFlag::NoDump,
        FileFlag::UserImmutable,
        FileFlag::UserAppend,
        FileFlag::Opaque,
        FileFlag::Hidden,
        FileFlag::Archived,
        FileFlag::SystemImmutable,
        FileFlag::SystemAppend,
        FileFlag::SystemNoUnlink,
        FileFlag::UserNoUnlink,
        FileFlag::System,
        FileFlag::Sparse,
        FileFlag::Offline,
        FileFlag::ReadOnly,
        FileFlag::Reparse,
        FileFlag::Snapshot,
        FileFlag::UserArchive,
        FileFlag::UserNoCache,
        FileFlag::UserNoHistory,
        FileFlag::UserCache,
        FileFlag::UserXlink,
        FileFlag::SystemNoHistory,
        FileFlag::SystemNoCache,
        FileFlag::SystemXlink,
        FileFlag::Compressed,
        FileFlag::Tracked,
        FileFlag::DataVault,
        FileFlag::Restricted,
        FileFlag::Firmlink,
        FileFlag::Dataless,
        FileFlag::SystemLog,
        FileFlag::SnapshotInvalid,
        FileFlag::SecureRemoval,
        FileFlag::Undelete,
        FileFlag::Sync,
        FileFlag::NoAtime,
        FileFlag::Dirty,
        FileFlag::CompressedBlocks,
        FileFlag::NoCompress,
        FileFlag::Encrypted,
        FileFlag::IndexedDirectory,
        FileFlag::Btree,
        FileFlag::Imagic,
        FileFlag::JournalData,
        FileFlag::NoTail,
        FileFlag::DirSync,
        FileFlag::TopDir,
        FileFlag::HugeFile,
        FileFlag::Extent,
        FileFlag::Verity,
        FileFlag::EaInode,
        FileFlag::EofBlocks,
        FileFlag::NoCow,
        FileFlag::Dax,
        FileFlag::InlineData,
        FileFlag::ProjectInherit,
        FileFlag::Casefold,
        FileFlag::ReservedForExt2,
    ];


    #[crate::ctb_test]
    fn test_flag_settability_invariants() {
        type PlatformSpec<'a> =
            (OsFamily, &'a [FlagMapping], Option<(u32, u32)>);
        let platforms: [PlatformSpec<'_>; 7] = [
            (
                OsFamily::Darwin,
                DARWIN_FLAG_MAP,
                Some((DARWIN_UF_SETTABLE, DARWIN_SF_SETTABLE)),
            ),
            (
                OsFamily::FreeBSD,
                FREEBSD_FLAG_MAP,
                Some((FREEBSD_UF_SETTABLE, FREEBSD_SF_SETTABLE)),
            ),
            (
                OsFamily::OpenBSD,
                OPENBSD_FLAG_MAP,
                Some((OPENBSD_UF_SETTABLE, OPENBSD_SF_SETTABLE)),
            ),
            (
                OsFamily::DragonFly,
                DRAGONFLY_FLAG_MAP,
                Some((DRAGONFLY_UF_SETTABLE, DRAGONFLY_SF_SETTABLE)),
            ),
            (
                OsFamily::NetBSD,
                NETBSD_FLAG_MAP,
                Some((NETBSD_UF_SETTABLE, NETBSD_SF_SETTABLE)),
            ),
            (OsFamily::Linux, LINUX_FLAG_MAP, None),
            (OsFamily::Windows, WINDOWS_FLAG_MAP, None),
        ];

        for (os, map, bsd_masks) in platforms {
            for entry in map {
                let s_direct = flag_settability(entry.flag, os);
                let s_flag = entry.flag.settability(os);
                assert_eq!(s_direct, entry.settability);
                assert_eq!(s_flag, entry.settability);

                if let Some((uf_settable, sf_settable)) = bsd_masks {
                    match entry.settability {
                        FlagSettability::UserSettable => {
                            assert_eq!(
                                entry.mask & uf_settable,
                                entry.mask,
                                "{:?} on {:?} should be in UF_SETTABLE",
                                entry.flag,
                                os
                            );
                        }
                        FlagSettability::RootSettable => {
                            assert_eq!(
                                entry.mask & sf_settable,
                                entry.mask,
                                "{:?} on {:?} should be in SF_SETTABLE",
                                entry.flag,
                                os
                            );
                        }
                        _ => {}
                    }
                }
            }

            for flag in ALL_FLAGS {
                let in_map = map.iter().any(|e| e.flag == flag);
                if !in_map {
                    assert_eq!(
                        flag.settability(os),
                        FlagSettability::Unsupported,
                        "{flag:?} should be Unsupported on {os:?}"
                    );
                }
            }
        }

        for entry in LINUX_FLAG_MAP {
            match entry.settability {
                FlagSettability::UserSettable => {
                    assert_eq!(
                        entry.mask & LINUX_USER_SETTABLE_MASK,
                        entry.mask,
                        "{:?} on Linux should be in LINUX_USER_SETTABLE_MASK",
                        entry.flag
                    );
                    assert_eq!(
                        entry.mask & LINUX_SETTABLE_MASK,
                        entry.mask,
                        "{:?} on Linux should be in LINUX_SETTABLE_MASK",
                        entry.flag
                    );
                }
                FlagSettability::RootSettable => {
                    assert_eq!(
                        entry.mask & LINUX_SETTABLE_MASK,
                        entry.mask,
                        "{:?} on Linux should be in LINUX_SETTABLE_MASK",
                        entry.flag
                    );
                }
                _ => {}
            }
        }

        // Check OsFamily::Other
        for flag in ALL_FLAGS {
            assert_eq!(
                flag.settability(OsFamily::Other),
                FlagSettability::Unsupported
            );
        }

        // Test FlagSettability helper methods
        assert!(FlagSettability::UserSettable.is_user_settable());
        assert!(!FlagSettability::UserSettable.is_root_settable());
        assert!(FlagSettability::UserSettable.is_settable());
        assert!(FlagSettability::UserSettable.is_supported());

        assert!(!FlagSettability::RootSettable.is_user_settable());
        assert!(FlagSettability::RootSettable.is_root_settable());
        assert!(FlagSettability::RootSettable.is_settable());
        assert!(FlagSettability::RootSettable.is_supported());

        assert!(!FlagSettability::AppleSipOnly.is_user_settable());
        assert!(!FlagSettability::AppleSipOnly.is_root_settable());
        assert!(!FlagSettability::AppleSipOnly.is_settable());
        assert!(FlagSettability::AppleSipOnly.is_supported());

        assert!(!FlagSettability::KernelOnly.is_user_settable());
        assert!(!FlagSettability::KernelOnly.is_root_settable());
        assert!(!FlagSettability::KernelOnly.is_settable());
        assert!(FlagSettability::KernelOnly.is_supported());

        assert!(!FlagSettability::Unsupported.is_user_settable());
        assert!(!FlagSettability::Unsupported.is_root_settable());
        assert!(!FlagSettability::Unsupported.is_settable());
        assert!(!FlagSettability::Unsupported.is_supported());
    }

    #[crate::ctb_test]
    fn test_raw_flags_match_kernel_managed_bits() {
        // Linux: LINUX_FS_EXTENT_FL (0x0008_0000 = 524288) is kernel-managed (KernelOnly)
        let raw_zero = PlatformRawFlags::from_raw(0);
        let raw_extent = PlatformRawFlags::from_raw(524288);
        assert!(raw_flags_match(&raw_zero, &raw_extent, OsFamily::Linux));
        assert!(raw_flags_match(&raw_extent, &raw_zero, OsFamily::Linux));

        // Settable bits like LINUX_FS_NODUMP_FL (0x0040) must NOT match if they differ
        let raw_nodump = PlatformRawFlags::from_raw(0x40);
        assert!(!raw_flags_match(&raw_zero, &raw_nodump, OsFamily::Linux));
        assert!(!raw_flags_match(&raw_extent, &raw_nodump, OsFamily::Linux));

        // Settable bits match even when kernel-managed extent bit differs
        let raw_nodump_extent = PlatformRawFlags::from_raw(0x40 | 524288);
        assert!(raw_flags_match(
            &raw_nodump,
            &raw_nodump_extent,
            OsFamily::Linux
        ));

        // Differing unparsed flags flag must not match
        let raw_unparsed = PlatformRawFlags::from_raw(0x0100_0000);
        assert!(raw_unparsed.has_unparsed_flags(OsFamily::Linux));
        assert!(!raw_zero.has_unparsed_flags(OsFamily::Linux));
        assert!(!raw_flags_match(&raw_zero, &raw_unparsed, OsFamily::Linux));
    }
}

/*

License for parts derived from Swift:

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

    TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

    2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

    3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

    4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

    5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

    6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

    7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

    8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

    9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

    END OF TERMS AND CONDITIONS

    APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

    Copyright [yyyy] [name of copyright owner]

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.



## Runtime Library Exception to the Apache 2.0 License: ##


    As an exception, if you use this Software to compile your source code and
    portions of this Software are embedded into the binary product as a result,
    you may redistribute such product without providing attribution as would
    otherwise be required by Sections 4(a), 4(b) and 4(d) of the License.

*/

/* License for parts derived from DragonFly BSD:
 *-
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 3. Neither the name of the University nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 *
 *	@(#)stat.h	8.12 (Berkeley) 6/16/95
 * $FreeBSD: src/sys/sys/stat.h,v 1.20 1999/12/29 04:24:47 peter Exp $
 */

/* License for parts derived from FreeBSD:
 *-
 * SPDX-License-Identifier: BSD-3-Clause
 *
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 3. Neither the name of the University nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 */

/* License for parts derived from OpenBSD:
 *-
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 3. Neither the name of the University nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 *
 *	@(#)stat.h	8.9 (Berkeley) 8/17/94
 */

/*License for parts derived from NetBSD:
 *-
 * Copyright (c) 1982, 1986, 1989, 1993
 *	The Regents of the University of California.  All rights reserved.
 * (c) UNIX System Laboratories, Inc.
 * All or some portions of this file are derived from material licensed
 * to the University of California by American Telephone and Telegraph
 * Co. or Unix System Laboratories, Inc. and are reproduced herein with
 * the permission of UNIX System Laboratories, Inc.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions
 * are met:
 * 1. Redistributions of source code must retain the above copyright
 *    notice, this list of conditions and the following disclaimer.
 * 2. Redistributions in binary form must reproduce the above copyright
 *    notice, this list of conditions and the following disclaimer in the
 *    documentation and/or other materials provided with the distribution.
 * 3. Neither the name of the University nor the names of its contributors
 *    may be used to endorse or promote products derived from this software
 *    without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
 * ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
 * OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
 * HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
 * LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
 * OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
 * SUCH DAMAGE.
 *
 *	@(#)stat.h	8.12 (Berkeley) 8/17/94
 */

/* Full license details for parts derived from Python:

 A. HISTORY OF THE SOFTWARE
==========================

Python was created in the early 1990s by Guido van Rossum at Stichting
Mathematisch Centrum (CWI, see https://www.cwi.nl) in the Netherlands
as a successor of a language called ABC.  Guido remains Python's
principal author, although it includes many contributions from others.

In 1995, Guido continued his work on Python at the Corporation for
National Research Initiatives (CNRI, see https://www.cnri.reston.va.us)
in Reston, Virginia where he released several versions of the
software.

In May 2000, Guido and the Python core development team moved to
BeOpen.com to form the BeOpen PythonLabs team.  In October of the same
year, the PythonLabs team moved to Digital Creations, which became
Zope Corporation.  In 2001, the Python Software Foundation (PSF, see
https://www.python.org/psf/) was formed, a non-profit organization
created specifically to own Python-related Intellectual Property.
Zope Corporation was a sponsoring member of the PSF.

All Python releases are Open Source (see https://opensource.org for
the Open Source Definition).  Historically, most, but not all, Python
releases have also been GPL-compatible; the table below summarizes
the various releases.

    Release         Derived     Year        Owner       GPL-
                    from                                compatible? (1)

    0.9.0 thru 1.2              1991-1995   CWI         yes
    1.3 thru 1.5.2  1.2         1995-1999   CNRI        yes
    1.6             1.5.2       2000        CNRI        no
    2.0             1.6         2000        BeOpen.com  no
    1.6.1           1.6         2001        CNRI        yes (2)
    2.1             2.0+1.6.1   2001        PSF         no
    2.0.1           2.0+1.6.1   2001        PSF         yes
    2.1.1           2.1+2.0.1   2001        PSF         yes
    2.1.2           2.1.1       2002        PSF         yes
    2.1.3           2.1.2       2002        PSF         yes
    2.2 and above   2.1.1       2001-now    PSF         yes

Footnotes:

(1) GPL-compatible doesn't mean that we're distributing Python under
    the GPL.  All Python licenses, unlike the GPL, let you distribute
    a modified version without making your changes open source.  The
    GPL-compatible licenses make it possible to combine Python with
    other software that is released under the GPL; the others don't.

(2) According to Richard Stallman, 1.6.1 is not GPL-compatible,
    because its license has a choice of law clause.  According to
    CNRI, however, Stallman's lawyer has told CNRI's lawyer that 1.6.1
    is "not incompatible" with the GPL.

Thanks to the many outside volunteers who have worked under Guido's
direction to make these releases possible.


B. TERMS AND CONDITIONS FOR ACCESSING OR OTHERWISE USING PYTHON
===============================================================

Python software and documentation are licensed under the
Python Software Foundation License Version 2.

Starting with Python 3.8.6, examples, recipes, and other code in
the documentation are dual licensed under the PSF License Version 2
and the Zero-Clause BSD license.

Some software incorporated into Python is under different licenses.
The licenses are listed with code falling under that license.


PYTHON SOFTWARE FOUNDATION LICENSE VERSION 2
--------------------------------------------

1. This LICENSE AGREEMENT is between the Python Software Foundation
("PSF"), and the Individual or Organization ("Licensee") accessing and
otherwise using this software ("Python") in source or binary form and
its associated documentation.

2. Subject to the terms and conditions of this License Agreement, PSF hereby
grants Licensee a nonexclusive, royalty-free, world-wide license to reproduce,
analyze, test, perform and/or display publicly, prepare derivative works,
distribute, and otherwise use Python alone or in any derivative version,
provided, however, that PSF's License Agreement and PSF's notice of copyright,
i.e., "Copyright (c) 2001 Python Software Foundation; All Rights Reserved"
are retained in Python alone or in any derivative version prepared by Licensee.

3. In the event Licensee prepares a derivative work that is based on
or incorporates Python or any part thereof, and wants to make
the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to Python.

4. PSF is making Python available to Licensee on an "AS IS"
basis.  PSF MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, PSF MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF PYTHON WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

5. PSF SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF PYTHON
FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS AS
A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING PYTHON,
OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. Nothing in this License Agreement shall be deemed to create any
relationship of agency, partnership, or joint venture between PSF and
Licensee.  This License Agreement does not grant permission to use PSF
trademarks or trade name in a trademark sense to endorse or promote
products or services of Licensee, or any third party.

8. By copying, installing or otherwise using Python, Licensee
agrees to be bound by the terms and conditions of this License
Agreement.


BEOPEN.COM LICENSE AGREEMENT FOR PYTHON 2.0
-------------------------------------------

BEOPEN PYTHON OPEN SOURCE LICENSE AGREEMENT VERSION 1

1. This LICENSE AGREEMENT is between BeOpen.com ("BeOpen"), having an
office at 160 Saratoga Avenue, Santa Clara, CA 95051, and the
Individual or Organization ("Licensee") accessing and otherwise using
this software in source or binary form and its associated
documentation ("the Software").

2. Subject to the terms and conditions of this BeOpen Python License
Agreement, BeOpen hereby grants Licensee a non-exclusive,
royalty-free, world-wide license to reproduce, analyze, test, perform
and/or display publicly, prepare derivative works, distribute, and
otherwise use the Software alone or in any derivative version,
provided, however, that the BeOpen Python License is retained in the
Software, alone or in any derivative version prepared by Licensee.

3. BeOpen is making the Software available to Licensee on an "AS IS"
basis.  BEOPEN MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, BEOPEN MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF THE SOFTWARE WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

4. BEOPEN SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF THE
SOFTWARE FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS
AS A RESULT OF USING, MODIFYING OR DISTRIBUTING THE SOFTWARE, OR ANY
DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

5. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

6. This License Agreement shall be governed by and interpreted in all
respects by the law of the State of California, excluding conflict of
law provisions.  Nothing in this License Agreement shall be deemed to
create any relationship of agency, partnership, or joint venture
between BeOpen and Licensee.  This License Agreement does not grant
permission to use BeOpen trademarks or trade names in a trademark
sense to endorse or promote products or services of Licensee, or any
third party.  As an exception, the "BeOpen Python" logos available at
http://www.pythonlabs.com/logos.html may be used according to the
permissions granted on that web page.

7. By copying, installing or otherwise using the software, Licensee
agrees to be bound by the terms and conditions of this License
Agreement.


CNRI LICENSE AGREEMENT FOR PYTHON 1.6.1
---------------------------------------

1. This LICENSE AGREEMENT is between the Corporation for National
Research Initiatives, having an office at 1895 Preston White Drive,
Reston, VA 20191 ("CNRI"), and the Individual or Organization
("Licensee") accessing and otherwise using Python 1.6.1 software in
source or binary form and its associated documentation.

2. Subject to the terms and conditions of this License Agreement, CNRI
hereby grants Licensee a nonexclusive, royalty-free, world-wide
license to reproduce, analyze, test, perform and/or display publicly,
prepare derivative works, distribute, and otherwise use Python 1.6.1
alone or in any derivative version, provided, however, that CNRI's
License Agreement and CNRI's notice of copyright, i.e., "Copyright (c)
1995-2001 Corporation for National Research Initiatives; All Rights
Reserved" are retained in Python 1.6.1 alone or in any derivative
version prepared by Licensee.  Alternately, in lieu of CNRI's License
Agreement, Licensee may substitute the following text (omitting the
quotes): "Python 1.6.1 is made available subject to the terms and
conditions in CNRI's License Agreement.  This Agreement together with
Python 1.6.1 may be located on the internet using the following
unique, persistent identifier (known as a handle): 1895.22/1013.  This
Agreement may also be obtained from a proxy server on the internet
using the following URL: http://hdl.handle.net/1895.22/1013".

3. In the event Licensee prepares a derivative work that is based on
or incorporates Python 1.6.1 or any part thereof, and wants to make
the derivative work available to others as provided herein, then
Licensee hereby agrees to include in any such work a brief summary of
the changes made to Python 1.6.1.

4. CNRI is making Python 1.6.1 available to Licensee on an "AS IS"
basis.  CNRI MAKES NO REPRESENTATIONS OR WARRANTIES, EXPRESS OR
IMPLIED.  BY WAY OF EXAMPLE, BUT NOT LIMITATION, CNRI MAKES NO AND
DISCLAIMS ANY REPRESENTATION OR WARRANTY OF MERCHANTABILITY OR FITNESS
FOR ANY PARTICULAR PURPOSE OR THAT THE USE OF PYTHON 1.6.1 WILL NOT
INFRINGE ANY THIRD PARTY RIGHTS.

5. CNRI SHALL NOT BE LIABLE TO LICENSEE OR ANY OTHER USERS OF PYTHON
1.6.1 FOR ANY INCIDENTAL, SPECIAL, OR CONSEQUENTIAL DAMAGES OR LOSS AS
A RESULT OF MODIFYING, DISTRIBUTING, OR OTHERWISE USING PYTHON 1.6.1,
OR ANY DERIVATIVE THEREOF, EVEN IF ADVISED OF THE POSSIBILITY THEREOF.

6. This License Agreement will automatically terminate upon a material
breach of its terms and conditions.

7. This License Agreement shall be governed by the federal
intellectual property law of the United States, including without
limitation the federal copyright law, and, to the extent such
U.S. federal law does not apply, by the law of the Commonwealth of
Virginia, excluding Virginia's conflict of law provisions.
Notwithstanding the foregoing, with regard to derivative works based
on Python 1.6.1 that incorporate non-separable material that was
previously distributed under the GNU General Public License (GPL), the
law of the Commonwealth of Virginia shall govern this License
Agreement only as to issues arising under or with respect to
Paragraphs 4, 5, and 7 of this License Agreement.  Nothing in this
License Agreement shall be deemed to create any relationship of
agency, partnership, or joint venture between CNRI and Licensee.  This
License Agreement does not grant permission to use CNRI trademarks or
trade name in a trademark sense to endorse or promote products or
services of Licensee, or any third party.

8. By clicking on the "ACCEPT" button where indicated, or by copying,
installing or otherwise using Python 1.6.1, Licensee agrees to be
bound by the terms and conditions of this License Agreement.

        ACCEPT


CWI LICENSE AGREEMENT FOR PYTHON 0.9.0 THROUGH 1.2
--------------------------------------------------

Copyright (c) 1991 - 1995, Stichting Mathematisch Centrum Amsterdam,
The Netherlands.  All rights reserved.

Permission to use, copy, modify, and distribute this software and its
documentation for any purpose and without fee is hereby granted,
provided that the above copyright notice appear in all copies and that
both that copyright notice and this permission notice appear in
supporting documentation, and that the name of Stichting Mathematisch
Centrum or CWI not be used in advertising or publicity pertaining to
distribution of the software without specific, written prior
permission.

STICHTING MATHEMATISCH CENTRUM DISCLAIMS ALL WARRANTIES WITH REGARD TO
THIS SOFTWARE, INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS, IN NO EVENT SHALL STICHTING MATHEMATISCH CENTRUM BE LIABLE
FOR ANY SPECIAL, INDIRECT OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

ZERO-CLAUSE BSD LICENSE FOR CODE IN THE PYTHON DOCUMENTATION
----------------------------------------------------------------------

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.

*/
