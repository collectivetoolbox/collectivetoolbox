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

//! Atomic tempfile creation/commit, cross-platform no-replace rename, symlink/hardlink, and special-node publication on [`SandboxableDir`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl SandboxableDir {
    /// Creates an exclusive atomic temporary file directly inside `parent_dir_fd`.
    #[cfg(unix)]
    pub fn create_temp_file(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        mode: u32,
    ) -> Result<std::fs::File> {
        let temp_os = temp_name.as_ref();
        let raw_mode = rustix::fs::RawMode::try_from(mode & 0o177_777)
            .context("Failed to convert file mode to target RawMode")?;
        let fd = openat(
            parent_dir_fd,
            temp_os,
            OFlags::CREATE | OFlags::EXCL | OFlags::RDWR | OFlags::CLOEXEC,
            Mode::from_bits_truncate(raw_mode),
        )
        .with_context(|| {
            format!(
                "Failed to create atomic temporary file: {}",
                temp_os.to_string_lossy()
            )
        })?;

        Ok(std::fs::File::from(fd))
    }

    /// Creates an exclusive atomic temporary file directly inside `parent_dir_fd`.
    #[cfg(not(unix))]
    pub fn create_temp_file(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        _mode: u32,
    ) -> Result<std::fs::File> {
        let file_path = parent_dir_fd.path.join(temp_name.as_ref());
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&file_path)
            .with_context(|| {
                format!(
                    "Failed to create atomic temporary file: {}",
                    file_path.display()
                )
            })?;
        Ok(file)
    }

    /// Publishes `temp_name` within `parent_dir_fd` under explicit authorization.
    ///
    /// `Refuse` atomically rejects any existing entry, including dangling links.
    /// No immutable flags are cleared. On failure, the temporary file remains.
    #[cfg(unix)]
    pub fn commit_atomic_file(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        final_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        self.rename_from_parent(
            parent_dir_fd,
            temp_name,
            parent_dir_fd,
            final_name,
            existing,
        )
    }

    /// Renames an entry between open parents under explicit authorization.
    ///
    /// Publication is atomic and does not sync either parent. Errors retain
    /// their native I/O cause, including cross-device errors. `Refuse`
    /// atomically rejects existing destination entries.
    #[cfg(unix)]
    pub fn rename_from_parent(
        &self,
        source_parent: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        destination_parent: &DirHandleRef<'_>,
        final_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let temp_os = temp_name.as_ref();
        let final_os = final_name.as_ref();
        let result: std::io::Result<()> = match existing {
            ExistingEntryPolicy::Replace => {
                renameat(source_parent, temp_os, destination_parent, final_os)
                    .map_err(std::io::Error::from)
            }
            #[cfg(any(
                target_os = "linux",
                target_os = "android",
                target_os = "redox"
            ))]
            ExistingEntryPolicy::Refuse => match rustix::fs::renameat_with(
                source_parent,
                temp_os,
                destination_parent,
                final_os,
                rustix::fs::RenameFlags::NOREPLACE,
            ) {
                Ok(()) => Ok(()),
                Err(
                    rustix::io::Errno::NOSYS
                    | rustix::io::Errno::INVAL
                    | rustix::io::Errno::NOTSUP,
                ) => renameat_noreplace_fallback(
                    source_parent,
                    temp_os,
                    destination_parent,
                    final_os,
                ),
                Err(err) => Err(std::io::Error::from(err)),
            },
            #[cfg(target_vendor = "apple")]
            ExistingEntryPolicy::Refuse => renameat_noreplace_apple(
                source_parent,
                temp_os,
                destination_parent,
                final_os,
            ),
            #[cfg(target_os = "freebsd")]
            ExistingEntryPolicy::Refuse => renameat_noreplace_freebsd(
                source_parent,
                temp_os,
                destination_parent,
                final_os,
            ),
            #[cfg(not(any(
                target_os = "linux",
                target_os = "android",
                target_vendor = "apple",
                target_os = "redox",
                target_os = "freebsd"
            )))]
            ExistingEntryPolicy::Refuse => renameat_noreplace_fallback(
                source_parent,
                temp_os,
                destination_parent,
                final_os,
            ),
        };
        result.with_context(|| {
            format!(
                "Failed to publish {} as {} in sandboxed parent ({existing:?})",
                temp_os.to_string_lossy(),
                final_os.to_string_lossy()
            )
        })
    }

    /// Publishes a staged file without unlinking the destination first.
    ///
    /// `Refuse` is supported on Windows; other non-Unix platforms reject it.
    #[cfg(not(unix))]
    pub fn commit_atomic_file(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        final_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        self.rename_from_parent(
            parent_dir_fd,
            temp_name,
            parent_dir_fd,
            final_name,
            existing,
        )
    }

    /// Renames between parents using native publication without a sync barrier.
    ///
    /// Native I/O errors are preserved. Windows uses path-based publication;
    /// other non-Unix platforms support only `Replace`.
    #[cfg(not(unix))]
    pub fn rename_from_parent(
        &self,
        source_parent: &DirHandleRef<'_>,
        temp_name: impl AsRef<std::ffi::OsStr>,
        destination_parent: &DirHandleRef<'_>,
        final_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let temp_path = source_parent.path.join(temp_name.as_ref());
        let final_path = destination_parent.path.join(final_name.as_ref());
        #[cfg(windows)]
        {
            publish_windows(&temp_path, &final_path, existing)
        }
        #[cfg(not(windows))]
        {
            anyhow::ensure!(
                existing == ExistingEntryPolicy::Replace,
                "Atomic no-replace file publication is unsupported on this platform"
            );
            std::fs::rename(&temp_path, &final_path)
                .context("Failed to publish staged file")
        }
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`, using the provided
    /// full destination `symlink_path` for policy validation and platform placement.
    #[cfg(unix)]
    pub fn create_symlink_at(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        link_name: impl AsRef<std::ffi::OsStr>,
        symlink_path: &Path,
        target_bytes: &[u8],
        policy: SymlinkValidationPolicy,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let link_os = link_name.as_ref();
        validate_symlink_target(
            &self.root_path,
            symlink_path,
            target_bytes,
            policy,
        )?;

        let target_os = std::ffi::OsStr::from_bytes(target_bytes);
        replace_node_atomically(
            *parent_dir_fd,
            link_os,
            existing,
            |temporary| {
                symlinkat(target_os, parent_dir_fd, temporary)
                    .context("Failed to stage symlink")
            },
        )
        .with_context(|| {
            format!(
                "Failed to create symlink {} in sandboxed parent",
                link_os.to_string_lossy()
            )
        })?;
        Ok(())
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`.
    #[cfg(unix)]
    pub fn create_symlink(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        link_name: impl AsRef<std::ffi::OsStr>,
        target_bytes: &[u8],
        policy: SymlinkValidationPolicy,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let symlink_path = self.root_path.join(link_name.as_ref());
        self.create_symlink_at(
            parent_dir_fd,
            link_name,
            &symlink_path,
            target_bytes,
            policy,
            existing,
        )
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`, using the provided
    /// full destination `symlink_path` for policy validation and platform placement.
    #[cfg(windows)]
    pub fn create_symlink_at(
        &self,
        _parent_dir_fd: &DirHandleRef<'_>,
        _link_name: impl AsRef<std::ffi::OsStr>,
        symlink_path: &Path,
        target_bytes: &[u8],
        policy: SymlinkValidationPolicy,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        use std::os::windows::fs::symlink_file;
        validate_symlink_target(
            &self.root_path,
            symlink_path,
            target_bytes,
            policy,
        )?;

        let target_str = std::str::from_utf8(target_bytes)
            .context("Target bytes are not valid UTF-8 on Windows")?;
        let target_path = PathBuf::from(target_str.replace('/', "\\"));

        let is_dir = target_path.is_dir();
        replace_node_windows(symlink_path, existing, |path| {
            if is_dir {
                std::os::windows::fs::symlink_dir(&target_path, path)
                    .context("Failed to create directory symlink")?;
            } else {
                symlink_file(&target_path, path)
                    .context("Failed to create file symlink")?;
            }
            std::fs::symlink_metadata(path)
                .map(|_| ())
                .map_err(|err| {
                    std::io::Error::new(
                        std::io::ErrorKind::Unsupported,
                        format!(
                            "Operating system reported symlink creation success, but symlink was not created at {}: {err}",
                            path.display()
                        ),
                    )
                })
                .context("Symlink creation is unsupported on this runtime")
        })
    }

    #[cfg(windows)]
    pub fn create_native_reparse_at(
        &self,
        destination: &Path,
        target: &Path,
        native: &crate::metadata::NativeMetadata,
        policy: SymlinkValidationPolicy,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        use crate::metadata::{NativeMetadataValue, reparse, windows};
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;

        validate_symlink_target(
            &self.root_path,
            destination,
            target.as_os_str().as_encoded_bytes(),
            policy,
        )?;
        let Some(NativeMetadataValue::Unsigned(tag)) =
            native.values.get("reparse.tag")
        else {
            anyhow::bail!("Native link is missing its reparse tag");
        };
        let Some(NativeMetadataValue::Unsigned(attributes)) =
            native.values.get("attributes")
        else {
            anyhow::bail!("Native link is missing its file attributes");
        };
        let is_directory =
            attributes & u64::from(FILE_ATTRIBUTE_DIRECTORY) != 0;
        anyhow::ensure!(
            *tag == u64::from(reparse::IO_REPARSE_TAG_SYMLINK)
                || (*tag == u64::from(reparse::IO_REPARSE_TAG_MOUNT_POINT)
                    && is_directory),
            "Unsupported native link reparse tag {tag:#x}"
        );
        replace_node_windows(destination, existing, |path| {
            if *tag == u64::from(reparse::IO_REPARSE_TAG_MOUNT_POINT) {
                std::fs::create_dir(path)?;
            } else if is_directory {
                std::os::windows::fs::symlink_dir(target, path)?;
            } else {
                std::os::windows::fs::symlink_file(target, path)?;
            }
            let result =
                windows::apply_windows_reparse_metadata(path, native, true)
                    .and_then(|()| {
                        let actual_target = std::fs::read_link(path)?;
                        validate_symlink_target(
                            &self.root_path,
                            destination,
                            actual_target.as_os_str().as_encoded_bytes(),
                            policy,
                        )
                    });
            if let Err(error) = result {
                let cleanup = if is_directory {
                    std::fs::remove_dir(path)
                } else {
                    std::fs::remove_file(path)
                };
                cleanup.with_context(|| {
                    format!("Failed to clean up native link after {error:#}")
                })?;
                return Err(error);
            }
            Ok(())
        })
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`.
    #[cfg(windows)]
    pub fn create_symlink(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        link_name: impl AsRef<std::ffi::OsStr>,
        target_bytes: &[u8],
        policy: SymlinkValidationPolicy,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let symlink_path = parent_dir_fd.path.join(link_name.as_ref());
        self.create_symlink_at(
            parent_dir_fd,
            link_name,
            &symlink_path,
            target_bytes,
            policy,
            existing,
        )
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`.
    #[cfg(not(any(unix, windows)))]
    pub fn create_symlink_at(
        &self,
        _parent_dir_fd: &DirHandleRef<'_>,
        _link_name: impl AsRef<std::ffi::OsStr>,
        _symlink_path: &Path,
        _target_bytes: &[u8],
        _policy: SymlinkValidationPolicy,
        _existing: ExistingEntryPolicy,
    ) -> Result<()> {
        anyhow::bail!(
            "Lossless symlink creation requires native link type metadata on this platform"
        )
    }

    /// Creates a symbolic link directly inside `parent_dir_fd`.
    #[cfg(not(any(unix, windows)))]
    pub fn create_symlink(
        &self,
        _parent_dir_fd: &DirHandleRef<'_>,
        _link_name: impl AsRef<std::ffi::OsStr>,
        _target_bytes: &[u8],
        _policy: SymlinkValidationPolicy,
        _existing: ExistingEntryPolicy,
    ) -> Result<()> {
        anyhow::bail!(
            "Lossless symlink creation requires native link type metadata on this platform"
        )
    }

    /// Creates a hard link to `target_rel` inside `parent_dir_fd`.
    #[cfg(unix)]
    pub fn create_hardlink(
        &self,
        target_rel: &Path,
        parent_dir_fd: &DirHandleRef<'_>,
        link_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let link_os = link_name.as_ref();
        let (target_fd, target_path) = if target_rel.is_absolute() {
            (rustix::fs::CWD, target_rel)
        } else {
            (self.root_fd.as_fd(), target_rel)
        };
        if existing == ExistingEntryPolicy::Replace {
            if let Ok(dest_stat) =
                statat(*parent_dir_fd, link_os, AtFlags::SYMLINK_NOFOLLOW)
            {
                if let Ok(target_stat) =
                    statat(target_fd, target_path, AtFlags::SYMLINK_NOFOLLOW)
                {
                    if dest_stat.st_dev == target_stat.st_dev
                        && dest_stat.st_ino == target_stat.st_ino
                    {
                        return Ok(());
                    }
                }
            }
        }
        replace_node_atomically(
            *parent_dir_fd,
            link_os,
            existing,
            |temporary| {
                linkat(
                    target_fd,
                    target_path,
                    parent_dir_fd,
                    temporary,
                    AtFlags::empty(),
                )
                .context("Failed to stage hardlink")
            },
        )
        .with_context(|| {
            format!(
                "Failed to create hardlink to {} as {} in sandboxed parent",
                target_rel.display(),
                link_os.to_string_lossy()
            )
        })?;
        Ok(())
    }

    /// Creates a hard link to `target_rel` inside `parent_dir_fd`.
    #[cfg(not(unix))]
    pub fn create_hardlink(
        &self,
        target_rel: &Path,
        parent_dir_fd: &DirHandleRef<'_>,
        link_name: impl AsRef<std::ffi::OsStr>,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let link_path = parent_dir_fd.path.join(link_name.as_ref());
        let target_path = if target_rel.is_absolute() {
            target_rel.to_path_buf()
        } else {
            self.root_path.join(target_rel)
        };
        #[cfg(windows)]
        {
            replace_node_windows(&link_path, existing, |path| {
                std::fs::hard_link(&target_path, path)
                    .context("Failed to create hardlink")
            })
        }
        #[cfg(not(windows))]
        {
            anyhow::ensure!(
                existing == ExistingEntryPolicy::Refuse,
                "Atomic hardlink replacement is unsupported on this platform"
            );
            std::fs::hard_link(&target_path, &link_path).with_context(|| {
                format!(
                    "Failed to create hardlink to {} as {} in sandboxed parent",
                    target_path.display(),
                    link_path.display()
                )
            })?;
            Ok(())
        }
    }

    /// Creates a special file (FIFO, Character Device, Block Device) inside `parent_dir_fd`.
    #[cfg(unix)]
    pub fn create_special(
        &self,
        parent_dir_fd: &DirHandleRef<'_>,
        name: impl AsRef<std::ffi::OsStr>,
        kind: &FileEntityKind,
        mode: u32,
        existing: ExistingEntryPolicy,
    ) -> Result<()> {
        let name_os = name.as_ref();
        let mode_t_val = nix::sys::stat::mode_t::try_from(mode & 0o177_777)
            .context("Failed to convert file mode to target mode_t")?;
        replace_node_atomically(
            *parent_dir_fd,
            name_os,
            existing,
            |temporary| {
                create_special_node_at(
                    parent_dir_fd,
                    temporary,
                    name_os,
                    kind,
                    mode_t_val,
                )
            },
        )
    }

    /// Creates a special file (FIFO, Character Device, Block Device) inside `parent_dir_fd`.
    #[cfg(not(unix))]
    pub fn create_special(
        &self,
        _parent_dir_fd: &DirHandleRef<'_>,
        name: impl AsRef<std::ffi::OsStr>,
        _kind: &FileEntityKind,
        _mode: u32,
        _existing: ExistingEntryPolicy,
    ) -> Result<()> {
        anyhow::bail!(
            "Special files (FIFOs, devices) are not supported on non-Unix platforms: {}",
            name.as_ref().to_string_lossy()
        );
    }
}

#[cfg(windows)]
fn windows_directory_identity(
    handle: &std::fs::File,
) -> Result<crate::identity::InodeKey> {
    crate::identity::query_open_file_identity(handle)
}

#[cfg(target_vendor = "apple")]
pub(super) fn stat_dev_to_u64(dev: i32) -> u64 {
    i64::from(dev).cast_unsigned()
}

#[cfg(all(unix, not(target_vendor = "apple")))]
pub(super) fn stat_dev_to_u64(dev: u64) -> u64 {
    dev
}

#[cfg(all(unix, not(target_vendor = "apple")))]
fn create_special_node_at(
    parent_dir_fd: &DirHandleRef<'_>,
    temporary: &std::ffi::OsStr,
    name_os: &std::ffi::OsStr,
    kind: &FileEntityKind,
    mode_t_val: nix::sys::stat::mode_t,
) -> Result<()> {
    let nix_mode = nix::sys::stat::Mode::from_bits_truncate(mode_t_val);
    match kind {
        FileEntityKind::Fifo => {
            nix::sys::stat::mknodat(
                parent_dir_fd,
                temporary,
                nix::sys::stat::SFlag::S_IFIFO,
                nix_mode,
                0,
            )
            .with_context(|| {
                format!(
                    "Failed to create FIFO {} in sandboxed parent",
                    name_os.to_string_lossy()
                )
            })?;
        }
        FileEntityKind::CharDevice { rdev } => {
            nix::sys::stat::mknodat(
                parent_dir_fd,
                temporary,
                nix::sys::stat::SFlag::S_IFCHR,
                nix_mode,
                *rdev,
            )
            .with_context(|| {
                format!(
                    "Failed to create char device {} in sandboxed parent",
                    name_os.to_string_lossy()
                )
            })?;
        }
        FileEntityKind::BlockDevice { rdev } => {
            nix::sys::stat::mknodat(
                parent_dir_fd,
                temporary,
                nix::sys::stat::SFlag::S_IFBLK,
                nix_mode,
                *rdev,
            )
            .with_context(|| {
                format!(
                    "Failed to create block device {} in sandboxed parent",
                    name_os.to_string_lossy()
                )
            })?;
        }
        _ => {
            anyhow::bail!(
                "create_special called on non-special entity kind: {kind:?}"
            );
        }
    }
    Ok(())
}

#[cfg(target_vendor = "apple")]
fn darwin_rdev_from_u64(rdev: u64) -> Result<libc::dev_t> {
    if let Ok(raw_u32) = u32::try_from(rdev) {
        return Ok(raw_u32.cast_signed());
    }
    if let Ok(raw_i32) = i32::try_from(rdev.cast_signed()) {
        return Ok(raw_i32);
    }
    anyhow::bail!("Device number {rdev:#x} exceeds 32-bit Darwin dev_t")
}

#[cfg(target_vendor = "apple")]
#[expect(
    unsafe_code,
    reason = "Darwin libc mkfifoat and mknodat FFI calls with valid fd and CString"
)]
fn create_special_node_at(
    parent_dir_fd: &DirHandleRef<'_>,
    temporary: &std::ffi::OsStr,
    name_os: &std::ffi::OsStr,
    kind: &FileEntityKind,
    mode_t_val: nix::sys::stat::mode_t,
) -> Result<()> {
    use rustix::fd::AsRawFd;

    let temp_c = std::ffi::CString::new(temporary.as_bytes())
        .context("Special node name contains interior NUL byte")?;
    let perm_bits = mode_t_val & 0o7777;

    match kind {
        FileEntityKind::Fifo => {
            // SAFETY: parent_dir_fd is an open directory fd and temp_c is a valid null-terminated C string.
            let rc = unsafe {
                libc::mkfifoat(
                    parent_dir_fd.as_raw_fd(),
                    temp_c.as_ptr(),
                    perm_bits,
                )
            };
            if rc != 0 {
                return Err(std::io::Error::last_os_error()).with_context(
                    || {
                        format!(
                            "Failed to create FIFO {} in sandboxed parent",
                            name_os.to_string_lossy()
                        )
                    },
                );
            }
        }
        FileEntityKind::CharDevice { rdev } => {
            let dev = darwin_rdev_from_u64(*rdev)?;
            // SAFETY: parent_dir_fd is an open directory fd and temp_c is a valid null-terminated C string.
            let rc = unsafe {
                libc::mknodat(
                    parent_dir_fd.as_raw_fd(),
                    temp_c.as_ptr(),
                    perm_bits | libc::S_IFCHR,
                    dev,
                )
            };
            if rc != 0 {
                return Err(std::io::Error::last_os_error()).with_context(|| {
                    format!(
                        "Failed to create char device {} in sandboxed parent",
                        name_os.to_string_lossy()
                    )
                });
            }
        }
        FileEntityKind::BlockDevice { rdev } => {
            let dev = darwin_rdev_from_u64(*rdev)?;
            // SAFETY: parent_dir_fd is an open directory fd and temp_c is a valid null-terminated C string.
            let rc = unsafe {
                libc::mknodat(
                    parent_dir_fd.as_raw_fd(),
                    temp_c.as_ptr(),
                    perm_bits | libc::S_IFBLK,
                    dev,
                )
            };
            if rc != 0 {
                return Err(std::io::Error::last_os_error()).with_context(|| {
                    format!(
                        "Failed to create block device {} in sandboxed parent",
                        name_os.to_string_lossy()
                    )
                });
            }
        }
        _ => {
            anyhow::bail!(
                "create_special called on non-special entity kind: {kind:?}"
            );
        }
    }
    Ok(())
}

#[cfg(target_vendor = "apple")]
#[expect(
    unsafe_code,
    reason = "Darwin libc renameatx_np FFI call with live CStrings"
)]
fn renameat_noreplace_apple(
    source_parent: &DirHandleRef<'_>,
    temp_name: &std::ffi::OsStr,
    destination_parent: &DirHandleRef<'_>,
    final_name: &std::ffi::OsStr,
) -> std::io::Result<()> {
    use rustix::fd::AsRawFd;

    let from_c = std::ffi::CString::new(temp_name.as_bytes()).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    })?;
    let to_c = std::ffi::CString::new(final_name.as_bytes()).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    })?;

    // SAFETY: source_parent and destination_parent are valid directory fds and from_c/to_c live across the call.
    let ret = unsafe {
        libc::renameatx_np(
            source_parent.as_raw_fd(),
            from_c.as_ptr(),
            destination_parent.as_raw_fd(),
            to_c.as_ptr(),
            libc::RENAME_EXCL,
        )
    };

    if ret == 0 {
        return Ok(());
    }

    let err = std::io::Error::last_os_error();
    if matches!(
        err.raw_os_error(),
        Some(libc::ENOSYS | libc::ENOTSUP | libc::EINVAL)
    ) {
        return renameat_noreplace_fallback(
            source_parent,
            temp_name,
            destination_parent,
            final_name,
        );
    }

    Err(err)
}

#[cfg(target_os = "freebsd")]
#[expect(
    unsafe_code,
    reason = "FreeBSD libc renameat2 FFI call with live CStrings"
)]
fn renameat_noreplace_freebsd(
    source_parent: &DirHandleRef<'_>,
    temp_name: &std::ffi::OsStr,
    destination_parent: &DirHandleRef<'_>,
    final_name: &std::ffi::OsStr,
) -> std::io::Result<()> {
    use rustix::fd::AsRawFd;

    let from_c = std::ffi::CString::new(temp_name.as_bytes()).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    })?;
    let to_c = std::ffi::CString::new(final_name.as_bytes()).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, e)
    })?;

    unsafe extern "C" {
        fn renameat2(
            fromfd: nix::libc::c_int,
            from: *const nix::libc::c_char,
            tofd: nix::libc::c_int,
            to: *const nix::libc::c_char,
            flags: nix::libc::c_uint,
        ) -> nix::libc::c_int;
    }

    const AT_RENAME_NOREPLACE: nix::libc::c_uint = 0x0001;

    // Safety: from_c and to_c are valid null-terminated C strings living for the duration of the call.
    let ret = unsafe {
        renameat2(
            source_parent.as_raw_fd(),
            from_c.as_ptr(),
            destination_parent.as_raw_fd(),
            to_c.as_ptr(),
            AT_RENAME_NOREPLACE,
        )
    };

    if ret == 0 {
        return Ok(());
    }

    let err = std::io::Error::last_os_error();
    if matches!(
        err.raw_os_error(),
        Some(nix::libc::ENOSYS | nix::libc::EOPNOTSUPP | nix::libc::EINVAL)
    ) {
        return renameat_noreplace_fallback(
            source_parent,
            temp_name,
            destination_parent,
            final_name,
        );
    }

    Err(err)
}

#[cfg(unix)]
fn renameat_noreplace_fallback(
    source_parent: &DirHandleRef<'_>,
    temp_name: &std::ffi::OsStr,
    destination_parent: &DirHandleRef<'_>,
    final_name: &std::ffi::OsStr,
) -> std::io::Result<()> {
    match linkat(
        source_parent,
        temp_name,
        destination_parent,
        final_name,
        AtFlags::empty(),
    ) {
        Ok(()) => {
            if let Err(e) = unlinkat(source_parent, temp_name, AtFlags::empty())
            {
                let _ =
                    unlinkat(destination_parent, final_name, AtFlags::empty());
                return Err(std::io::Error::from(e));
            }
            Ok(())
        }
        Err(rustix::io::Errno::EXIST) => {
            Err(std::io::Error::from_raw_os_error(nix::libc::EEXIST))
        }
        Err(
            rustix::io::Errno::PERM
            | rustix::io::Errno::XDEV
            | rustix::io::Errno::NOTSUP,
        ) => {
            match statat(
                destination_parent,
                final_name,
                AtFlags::SYMLINK_NOFOLLOW,
            ) {
                Ok(_) => {
                    Err(std::io::Error::from_raw_os_error(nix::libc::EEXIST))
                }
                Err(rustix::io::Errno::NOENT) => renameat(
                    source_parent,
                    temp_name,
                    destination_parent,
                    final_name,
                )
                .map_err(std::io::Error::from),
                Err(err) => Err(std::io::Error::from(err)),
            }
        }
        Err(err) => Err(std::io::Error::from(err)),
    }
}

#[cfg(unix)]
fn replace_node_atomically(
    parent: BorrowedFd<'_>,
    name: &std::ffi::OsStr,
    existing: ExistingEntryPolicy,
    create: impl FnOnce(&std::ffi::OsStr) -> Result<()>,
) -> Result<()> {
    if existing == ExistingEntryPolicy::Refuse {
        create(name)?;
        return sync_node_parent(parent, name);
    }
    let temporary = staged_node_name();
    create(std::ffi::OsStr::new(&temporary))?;
    if let Err(error) = renameat(parent, &temporary, parent, name) {
        if let Err(cleanup) = unlinkat(parent, &temporary, AtFlags::empty()) {
            return Err(error).with_context(|| format!(
                "Failed to commit staged node; also failed to clean up {temporary}: {cleanup}"
            ));
        }
        return Err(error).context("Failed to commit staged node");
    }
    sync_node_parent(parent, name)
}

#[cfg(any(unix, windows))]
fn staged_node_name() -> String {
    static SEQUENCE: std::sync::atomic::AtomicU64 =
        std::sync::atomic::AtomicU64::new(0);
    let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!(".csc-node.{}.{}", std::process::id(), sequence)
}

#[cfg(windows)]
#[expect(
    unsafe_code,
    reason = "MoveFileExW receives validated NUL-terminated path buffers kept alive until it returns"
)]
fn publish_windows(
    temp: &Path,
    destination: &Path,
    existing: ExistingEntryPolicy,
) -> Result<()> {
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MoveFileExW,
    };

    let source = crate::metadata::windows::path_to_wide(temp)?;
    let target = crate::metadata::windows::path_to_wide(destination)?;
    let flags = match existing {
        ExistingEntryPolicy::Refuse => 0,
        ExistingEntryPolicy::Replace => MOVEFILE_REPLACE_EXISTING,
    };
    // SAFETY: source and target are valid, non-null, NUL-terminated wide string buffers that outlive MoveFileExW.
    if unsafe { MoveFileExW(source.as_ptr(), target.as_ptr(), flags) } == 0 {
        return Err(std::io::Error::last_os_error()).with_context(|| {
            format!(
                "Failed to publish {} as {} ({existing:?})",
                temp.display(),
                destination.display()
            )
        });
    }
    Ok(())
}

#[cfg(windows)]
fn replace_node_windows(
    destination: &Path,
    existing: ExistingEntryPolicy,
    create: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    use std::os::windows::fs::FileTypeExt;

    if existing == ExistingEntryPolicy::Refuse {
        return create(destination);
    }
    let temporary = destination.with_file_name(staged_node_name());
    create(&temporary)?;
    if let Err(error) = publish_windows(&temporary, destination, existing) {
        let cleanup =
            std::fs::symlink_metadata(&temporary).and_then(|metadata| {
                if metadata.file_type().is_symlink_dir() {
                    std::fs::remove_dir(&temporary)
                } else {
                    std::fs::remove_file(&temporary)
                }
            });
        if let Err(cleanup) = cleanup {
            return Err(error).with_context(|| {
                format!(
                    "Also failed to clean up {}: {cleanup}",
                    temporary.display()
                )
            });
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(unix)]
fn sync_node_parent(
    parent: BorrowedFd<'_>,
    name: &std::ffi::OsStr,
) -> Result<()> {
    if let Err(error) = rustix::fs::fsync(parent) {
        let raw = error.raw_os_error();
        if raw == nix::libc::EINVAL
            || raw == nix::libc::ENOTSUP
            || raw == nix::libc::EOPNOTSUPP
            || raw == nix::libc::EBADF
        {
            warn_fmt!(
                "Caveat: Parent directory fsync unsupported for node {:?} ({error}); proceeding without barrier",
                name
            );
        } else {
            return Err(error).context("Failed to sync node parent directory");
        }
    }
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
    use crate::*;
    use ctb_formats_checksum::Sha256Stream;
    use std::fs;
    use std::path::PathBuf;


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_rename_from_sibling_parent_policies() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("source")).unwrap();
        fs::create_dir(temp.path().join("destination")).unwrap();
        let source = SandboxableDir::open(temp.path().join("source")).unwrap();
        let destination =
            SandboxableDir::open(temp.path().join("destination")).unwrap();
        let original = destination.root_path().join("entry");
        let alias = destination.root_path().join("alias");
        let staged = source.root_path().join("entry");
        fs::write(&original, b"original").unwrap();
        fs::hard_link(&original, &alias).unwrap();
        fs::write(&staged, b"replacement").unwrap();
        let error = destination
            .rename_from_parent(
                &source.root_fd(),
                "entry",
                &destination.root_fd(),
                "entry",
                ExistingEntryPolicy::Refuse,
            )
            .unwrap_err();
        assert_eq!(
            error
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .raw_os_error(),
            Some(nix::libc::EEXIST)
        );
        assert_eq!(fs::read(&staged).unwrap(), b"replacement");
        assert_eq!(fs::read(&original).unwrap(), b"original");
        destination
            .rename_from_parent(
                &source.root_fd(),
                "entry",
                &destination.root_fd(),
                "fresh",
                ExistingEntryPolicy::Refuse,
            )
            .unwrap();
        assert!(!staged.exists());
        assert_eq!(
            fs::read(destination.root_path().join("fresh")).unwrap(),
            b"replacement"
        );
        fs::write(&staged, b"second replacement").unwrap();
        destination
            .rename_from_parent(
                &source.root_fd(),
                "entry",
                &destination.root_fd(),
                "entry",
                ExistingEntryPolicy::Replace,
            )
            .unwrap();
        assert_eq!(fs::read(&original).unwrap(), b"second replacement");
        assert_eq!(fs::read(&alias).unwrap(), b"original");
        assert!(!staged.exists());
        assert_eq!(
            fs::read(destination.root_path().join("fresh")).unwrap(),
            b"replacement"
        );
    }


    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_refuse_atomic_file_existing_or_appearing_destination() {
        use std::io::Write;
        use std::os::unix::fs::MetadataExt;

        for already_exists in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let root = SandboxableDir::open(temp.path()).unwrap();
            let destination = temp.path().join("destination");
            if already_exists {
                fs::write(&destination, b"original").unwrap();
            }
            let mut staged = root
                .create_temp_file(&root.root_fd(), "staged", 0o600)
                .unwrap();
            staged.write_all(b"replacement").unwrap();
            if !already_exists {
                fs::write(&destination, b"original").unwrap();
            }
            let before = fs::symlink_metadata(&destination).unwrap();
            assert!(
                root.commit_atomic_file(
                    &root.root_fd(),
                    "staged",
                    "destination",
                    ExistingEntryPolicy::Refuse,
                )
                .is_err()
            );
            assert_eq!(fs::read(&destination).unwrap(), b"original");
            assert_eq!(
                fs::symlink_metadata(&destination).unwrap().ino(),
                before.ino()
            );
            assert_eq!(
                fs::read(temp.path().join("staged")).unwrap(),
                b"replacement"
            );

            root.commit_atomic_file(
                &root.root_fd(),
                "staged",
                "destination",
                ExistingEntryPolicy::Replace,
            )
            .unwrap();
            assert_eq!(fs::read(&destination).unwrap(), b"replacement");
            assert!(!temp.path().join("staged").exists());
        }

        let temp = tempfile::tempdir().unwrap();
        let root = SandboxableDir::open(temp.path()).unwrap();
        fs::write(temp.path().join("staged"), b"new").unwrap();
        root.commit_atomic_file(
            &root.root_fd(),
            "staged",
            "destination",
            ExistingEntryPolicy::Refuse,
        )
        .unwrap();
        assert_eq!(fs::read(temp.path().join("destination")).unwrap(), b"new");
        assert!(!temp.path().join("staged").exists());
    }

    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_refuse_atomic_file_dangling_symlink() {
        let temp = tempfile::tempdir().unwrap();
        let root = SandboxableDir::open(temp.path()).unwrap();
        let destination = temp.path().join("destination");
        std::os::unix::fs::symlink("missing", &destination).unwrap();
        fs::write(temp.path().join("staged"), b"new").unwrap();

        assert!(
            root.commit_atomic_file(
                &root.root_fd(),
                "staged",
                "destination",
                ExistingEntryPolicy::Refuse,
            )
            .is_err()
        );
        assert_eq!(fs::read_link(&destination).unwrap(), Path::new("missing"));
        assert_eq!(fs::read(temp.path().join("staged")).unwrap(), b"new");
        root.commit_atomic_file(
            &root.root_fd(),
            "staged",
            "destination",
            ExistingEntryPolicy::Replace,
        )
        .unwrap();
        assert_eq!(fs::read(&destination).unwrap(), b"new");
        assert!(!temp.path().join("missing").exists());
        assert!(!temp.path().join("staged").exists());
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_refuse_existing_hardlink_alias() {
        use std::os::unix::fs::MetadataExt;

        let temp = tempfile::tempdir().unwrap();
        let root = SandboxableDir::open(temp.path()).unwrap();
        let source = temp.path().join("source");
        let alias = temp.path().join("alias");
        fs::write(&source, b"original").unwrap();
        fs::hard_link(&source, &alias).unwrap();
        let before = fs::metadata(&source).unwrap();
        assert!(
            root.create_hardlink(
                Path::new("source"),
                &root.root_fd(),
                "alias",
                ExistingEntryPolicy::Refuse,
            )
            .is_err()
        );
        assert_eq!(fs::metadata(&alias).unwrap().ino(), before.ino());
        assert_eq!(fs::metadata(&source).unwrap().nlink(), before.nlink());
        assert_eq!(fs::read(&source).unwrap(), b"original");
        root.create_hardlink(
            Path::new("source"),
            &root.root_fd(),
            "alias",
            ExistingEntryPolicy::Replace,
        )
        .unwrap();
        assert_eq!(fs::metadata(&alias).unwrap().ino(), before.ino());
        assert_eq!(fs::metadata(&source).unwrap().nlink(), before.nlink());

        #[cfg(target_os = "linux")]
        {
            fs::write(temp.path().join("staged"), b"replacement").unwrap();
            assert!(
                root.commit_atomic_file(
                    &root.root_fd(),
                    "staged",
                    "alias",
                    ExistingEntryPolicy::Refuse,
                )
                .is_err()
            );
            assert_eq!(fs::metadata(&alias).unwrap().ino(), before.ino());
            assert_eq!(fs::metadata(&source).unwrap().nlink(), before.nlink());
            root.commit_atomic_file(
                &root.root_fd(),
                "staged",
                "alias",
                ExistingEntryPolicy::Replace,
            )
            .unwrap();
            assert_eq!(fs::read(&alias).unwrap(), b"replacement");
            assert_eq!(fs::read(&source).unwrap(), b"original");
            assert!(!temp.path().join("staged").exists());
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_node_creation_refuses_collisions_and_replace_publishes() {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};

        for operation in ["symlink", "hardlink", "fifo"] {
            for collision in
                ["regular", "symlink", "directory", "fifo", "hardlink"]
            {
                let temp = tempfile::tempdir().unwrap();
                let root = SandboxableDir::open(temp.path()).unwrap();
                let destination = temp.path().join("destination");
                let source = temp.path().join("source");
                fs::write(&source, b"source").unwrap();
                match collision {
                    "regular" => fs::write(&destination, b"original").unwrap(),
                    "symlink" => {
                        std::os::unix::fs::symlink("missing", &destination)
                            .unwrap();
                    }
                    "directory" => fs::create_dir(&destination).unwrap(),
                    "fifo" => nix::unistd::mkfifo(
                        &destination,
                        nix::sys::stat::Mode::S_IRUSR,
                    )
                    .unwrap(),
                    "hardlink" => fs::hard_link(&source, &destination).unwrap(),
                    _ => unreachable!(),
                }
                let before = fs::symlink_metadata(&destination).unwrap();
                let source_before = fs::metadata(&source).unwrap();
                let create = |existing| match operation {
                    "symlink" => root.create_symlink_at(
                        &root.root_fd(),
                        "destination",
                        &destination,
                        b"source",
                        SymlinkValidationPolicy::PreserveVerbatim,
                        existing,
                    ),
                    "hardlink" => root.create_hardlink(
                        Path::new("source"),
                        &root.root_fd(),
                        "destination",
                        existing,
                    ),
                    "fifo" => root.create_special(
                        &root.root_fd(),
                        "destination",
                        &FileEntityKind::Fifo,
                        0o600,
                        existing,
                    ),
                    _ => unreachable!(),
                };
                assert!(create(ExistingEntryPolicy::Refuse).is_err());
                let after = fs::symlink_metadata(&destination).unwrap();
                assert_eq!(after.ino(), before.ino());
                assert_eq!(after.mode(), before.mode());
                assert_eq!(after.nlink(), before.nlink());
                assert_eq!(
                    fs::metadata(&source).unwrap().nlink(),
                    source_before.nlink()
                );
                assert_eq!(fs::read(&source).unwrap(), b"source");
                if collision == "regular" {
                    assert_eq!(fs::read(&destination).unwrap(), b"original");
                }
                if collision == "symlink" {
                    assert_eq!(
                        fs::read_link(&destination).unwrap(),
                        Path::new("missing")
                    );
                }
                if collision == "directory" {
                    assert!(create(ExistingEntryPolicy::Replace).is_err());
                    assert_eq!(
                        fs::symlink_metadata(&destination).unwrap().ino(),
                        before.ino()
                    );
                } else {
                    create(ExistingEntryPolicy::Replace).unwrap();
                    let published = fs::symlink_metadata(&destination).unwrap();
                    match operation {
                        "symlink" => assert_eq!(
                            fs::read_link(&destination).unwrap(),
                            Path::new("source")
                        ),
                        "hardlink" => {
                            assert_eq!(published.ino(), source_before.ino());
                        }
                        "fifo" => assert!(published.file_type().is_fifo()),
                        _ => unreachable!(),
                    }
                }
                assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
            }
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_node_creation_refuse_publishes_absent_destination() {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};

        let temp = tempfile::tempdir().unwrap();
        let root = SandboxableDir::open(temp.path()).unwrap();
        fs::write(temp.path().join("source"), b"source").unwrap();
        root.create_symlink(
            &root.root_fd(),
            "symlink",
            b"source",
            SymlinkValidationPolicy::PreserveVerbatim,
            ExistingEntryPolicy::Refuse,
        )
        .unwrap();
        root.create_hardlink(
            Path::new("source"),
            &root.root_fd(),
            "hardlink",
            ExistingEntryPolicy::Refuse,
        )
        .unwrap();
        root.create_special(
            &root.root_fd(),
            "fifo",
            &FileEntityKind::Fifo,
            0o600,
            ExistingEntryPolicy::Refuse,
        )
        .unwrap();
        assert_eq!(
            fs::read_link(temp.path().join("symlink")).unwrap(),
            Path::new("source")
        );
        assert_eq!(
            fs::metadata(temp.path().join("hardlink")).unwrap().ino(),
            fs::metadata(temp.path().join("source")).unwrap().ino(),
        );
        assert!(
            fs::symlink_metadata(temp.path().join("fifo"))
                .unwrap()
                .file_type()
                .is_fifo()
        );
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 4);
    }
}
