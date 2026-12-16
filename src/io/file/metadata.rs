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

//! Universal file metadata representations, timestamps, and semantic flags.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::SystemTime;

use ctb_formats_dcstring::{
    DcChar, DcForgivingDefault, DcMixedDecode, DcMixedEncode, DcMstring,
    DcProjectionContext, NodeId,
};

mod replication;
pub use replication::*;

use ctb_io_environment::EnvDescription;

/// Restores observed symlink atime without writing mtime or following the link.
/// Detected replacement or modification is an error. The identity check and
/// pathname-based syscall are not atomic; callers must exclude concurrent
/// pathname replacement when requiring a non-invasive read.
#[cfg(unix)]
pub fn restore_symlink_access_time(
    path: &std::path::Path,
    observed: &std::fs::Metadata,
) -> Result<()> {
    use nix::sys::stat::{UtimensatFlags, utimensat};
    use nix::sys::time::TimeSpec;
    use std::os::unix::fs::MetadataExt;

    let current = std::fs::symlink_metadata(path)?;
    anyhow::ensure!(
        observed.is_symlink()
            && current.is_symlink()
            && observed.dev() == current.dev()
            && observed.ino() == current.ino()
            && observed.mtime() == current.mtime()
            && observed.mtime_nsec() == current.mtime_nsec(),
        "Symlink changed during inspection: {}",
        path.display()
    );
    if current.atime() != observed.atime()
        || current.atime_nsec() != observed.atime_nsec()
    {
        utimensat(
            nix::fcntl::AT_FDCWD,
            path,
            &TimeSpec::new(
                observed.atime().try_into()?,
                observed.atime_nsec().try_into()?,
            ),
            &TimeSpec::UTIME_OMIT,
            UtimensatFlags::NoFollowSymlink,
        )
        .with_context(|| {
            format!(
                "Failed to restore symlink access time on {}",
                path.display()
            )
        })?;
    }
    Ok(())
}

/// Restores `atime` on an open file handle without altering `mtime`, and on
/// macOS preserves `ctime` atomically via `fsetattrlist` (`ATTR_CMN_CHGTIME |
/// ATTR_CMN_ACCTIME`) when supported by the underlying filesystem.
#[cfg(unix)]
pub(crate) fn restore_open_file_access_time(
    file: &std::fs::File,
    atime: filetime::FileTime,
    preserve_ctime: &std::fs::Metadata,
) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    if try_restore_macos_atime_and_ctime(file, atime, preserve_ctime).is_ok() {
        return Ok(());
    }
    #[cfg(not(target_os = "macos"))]
    let _ = preserve_ctime;
    filetime::set_file_handle_times(file, Some(atime), None)
}

#[cfg(target_os = "macos")]
#[expect(
    unsafe_code,
    reason = "macOS fsetattrlist FFI requires C-ABI attrlist and timespec buffers on a live file descriptor"
)]
fn try_restore_macos_atime_and_ctime(
    file: &std::fs::File,
    atime: filetime::FileTime,
    preserve_ctime: &std::fs::Metadata,
) -> std::io::Result<()> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::MetadataExt;

    #[repr(C)]
    struct MacAttrList {
        bitmapcount: u16,
        reserved: u16,
        commonattr: u32,
        volattr: u32,
        dirattr: u32,
        fileattr: u32,
        forkattr: u32,
    }

    #[repr(C)]
    struct ChgAccTimes {
        chg: nix::libc::timespec,
        acc: nix::libc::timespec,
    }

    unsafe extern "C" {
        fn fsetattrlist(
            fd: nix::libc::c_int,
            attr_list: *const nix::libc::c_void,
            attr_buf: *const nix::libc::c_void,
            attr_buf_size: nix::libc::size_t,
            options: nix::libc::c_ulong,
        ) -> nix::libc::c_int;
    }

    const ATTR_BIT_MAP_COUNT: u16 = 5;
    const ATTR_CMN_CHGTIME: u32 = 0x0000_0800;
    const ATTR_CMN_ACCTIME: u32 = 0x0000_1000;

    let chg_sec = nix::libc::time_t::try_from(preserve_ctime.ctime())
        .map_err(|_| std::io::Error::from_raw_os_error(nix::libc::EINVAL))?;
    let chg_nsec = nix::libc::c_long::try_from(preserve_ctime.ctime_nsec())
        .map_err(|_| std::io::Error::from_raw_os_error(nix::libc::EINVAL))?;
    let acc_sec = nix::libc::time_t::try_from(atime.unix_seconds())
        .map_err(|_| std::io::Error::from_raw_os_error(nix::libc::EINVAL))?;
    let acc_nsec = nix::libc::c_long::try_from(atime.nanoseconds())
        .map_err(|_| std::io::Error::from_raw_os_error(nix::libc::EINVAL))?;

    let attr_list = MacAttrList {
        bitmapcount: ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: ATTR_CMN_CHGTIME | ATTR_CMN_ACCTIME,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let times = ChgAccTimes {
        chg: nix::libc::timespec {
            tv_sec: chg_sec,
            tv_nsec: chg_nsec,
        },
        acc: nix::libc::timespec {
            tv_sec: acc_sec,
            tv_nsec: acc_nsec,
        },
    };

    // SAFETY: `file` is an open file descriptor, and `attr_list` / `times`
    // are initialized stack structs matching XNU `fsetattrlist` layout.
    let rc = unsafe {
        fsetattrlist(
            file.as_raw_fd(),
            (&raw const attr_list).cast(),
            (&raw const times).cast(),
            std::mem::size_of::<ChgAccTimes>(),
            0,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// Reads a symlink target and completes timestamp cleanup even on read errors.
/// Unix cleanup has the pathname-race limits of `restore_symlink_access_time`.
pub fn read_symlink_target(
    path: &std::path::Path,
    observed: &std::fs::Metadata,
) -> Result<std::path::PathBuf> {
    let result = std::fs::read_link(path).with_context(|| {
        format!("Failed to read symlink target on {}", path.display())
    });
    #[cfg(unix)]
    if let Err(cleanup) = restore_symlink_access_time(path, observed) {
        return match result {
            Ok(_) => Err(cleanup),
            Err(error) => Err(error).context(format!(
                "Symlink read cleanup also failed: {cleanup:#}"
            )),
        };
    }
    #[cfg(not(unix))]
    let _ = observed;
    result
}

pub use ctb_io_environment::OsFamily;

/// Operating system permission or privilege level required to alter a file
/// flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FlagSettability {
    /// Flag can be set and cleared by the unprivileged file owner.
    UserSettable,
    /// Flag requires superuser (root or `CAP_LINUX_IMMUTABLE`) privileges to
    /// alter.
    RootSettable,
    /// Protected by Apple System Integrity Protection (SIP) and requires
    /// special entitlements.
    AppleSipOnly,
    /// Kernel-managed, read-only, or synthetic flag; cannot be altered from
    /// userspace via flag syscalls.
    KernelOnly,
    /// Flag is not supported or defined on this operating system.
    Unsupported,
}

impl FlagSettability {
    /// Returns true if the flag can be set or cleared by an unprivileged file
    /// owner.
    #[must_use]
    pub const fn is_user_settable(&self) -> bool {
        matches!(self, Self::UserSettable)
    }

    /// Returns true if the flag requires root or superuser capability to set
    /// or clear.
    #[must_use]
    pub const fn is_root_settable(&self) -> bool {
        matches!(self, Self::RootSettable)
    }

    /// Returns true if the flag can be altered from userspace (either by owner
    /// or root).
    #[must_use]
    pub const fn is_settable(&self) -> bool {
        matches!(self, Self::UserSettable | Self::RootSettable)
    }

    /// Returns true if the flag is supported on the target operating system.
    #[must_use]
    pub const fn is_supported(&self) -> bool {
        !matches!(self, Self::Unsupported)
    }
}

/// Semantic file flag / attribute independent of platform bit encoding.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
pub enum FileFlag {
    /// Do not include file in backups (`UF_NODUMP` / `FS_NODUMP_FL`).
    #[dc(short = 409)]
    NoDump,
    /// User immutable (`UF_IMMUTABLE` / `FS_IMMUTABLE_FL` / `uchg`).
    #[dc(short = 410)]
    UserImmutable,
    /// User append-only (`UF_APPEND` / `FS_APPEND_FL` / `uappnd`).
    #[dc(short = 411)]
    UserAppend,
    /// Directory opaque to union mounts (`UF_OPAQUE`).
    #[dc(short = 412)]
    Opaque,
    /// Hidden in GUI / Finder (`UF_HIDDEN`). (not on OpenBSD)
    #[dc(short = 413)]
    Hidden,
    /// System archived flag (`SF_ARCHIVED`).
    #[dc(short = 414)]
    Archived,
    /// Superuser immutable (`SF_IMMUTABLE` / `schg`).
    #[dc(short = 415)]
    SystemImmutable,
    /// Superuser append-only (`SF_APPEND` / `sappnd`).
    #[dc(short = 416)]
    SystemAppend,
    /// Superuser cannot unlink or rename (`SF_NOUNLINK` / `sunlnk`). (not on OpenBSD)
    #[dc(short = 417)]
    SystemNoUnlink,

    // FreeBSD specific
    /// User cannot unlink or rename (`UF_NOUNLINK` / `uunlnk`).
    #[dc(short = 418)]
    UserNoUnlink,
    /// Windows/DOS system file attribute (`UF_SYSTEM`).
    #[dc(short = 419)]
    System,
    /// Windows/DOS sparse file attribute (`UF_SPARSE`).
    #[dc(short = 420)]
    Sparse,
    /// Windows/CIFS offline storage attribute (`UF_OFFLINE`).
    #[dc(short = 421)]
    Offline,
    /// Read-only attribute (`UF_READONLY`).
    #[dc(short = 422)]
    ReadOnly,
    /// Reparse point attribute (`UF_REPARSE`).
    #[dc(short = 423)]
    Reparse,
    /// Snapshot file attribute (`SF_SNAPSHOT`).
    #[dc(short = 424)]
    Snapshot,
    /// User archived flag (`UF_ARCHIVE` / `uarch`).
    #[dc(short = 425)]
    UserArchive,
    /// User do not cache file data (`UF_NOCACHE` / `unocache`).
    #[dc(short = 426)]
    UserNoCache,

    // DragonFly specific
    /// User do not retain history or snapshots (`UF_NOHISTORY` / `unohistory`).
    #[dc(short = 427)]
    UserNoHistory,
    /// User enable data swapcache (`UF_CACHE` / `ucache`).
    #[dc(short = 428)]
    UserCache,
    /// User cross-link hardlink boundary (`UF_XLINK` / `uxlink`).
    #[dc(short = 429)]
    UserXlink,
    /// Superuser do not retain history or snapshots (`SF_NOHISTORY` / `snohistory`).
    #[dc(short = 430)]
    SystemNoHistory,
    /// Superuser disable data swapcache (`SF_NOCACHE` / `snocache`).
    #[dc(short = 431)]
    SystemNoCache,
    /// Superuser cross-link hardlink boundary (`SF_XLINK` / `sxlink`).
    #[dc(short = 432)]
    SystemXlink,

    // Darwin specific
    /// HFS+/APFS compressed file (`UF_COMPRESSED`).
    #[dc(short = 433)]
    Compressed,
    /// Document tracking active (`UF_TRACKED`).
    #[dc(short = 434)]
    Tracked,
    /// System integrity data vault (`UF_DATAVAULT`).
    #[dc(short = 435)]
    DataVault,
    /// System integrity restricted (`SF_RESTRICTED`).
    #[dc(short = 436)]
    Restricted,
    /// APFS firmlink (`SF_FIRMLINK`).
    #[dc(short = 437)]
    Firmlink,
    /// APFS dataless file (`SF_DATALESS`).
    #[dc(short = 438)]
    Dataless,

    // NetBSD specific
    /// NetBSD WAPBL log file inode (`SF_LOG` / `slog`).
    #[dc(short = 439)]
    SystemLog,
    /// NetBSD invalid snapshot inode (`SF_SNAPINVAL` / `snapinval`).
    #[dc(short = 440)]
    SnapshotInvalid,

    // Linux specific
    /// Secure deletion (`FS_SECRM_FL` / `secrm`).
    #[dc(short = 441)]
    SecureRemoval,
    /// Undelete (`FS_UNRM_FL` / `unrm`).
    #[dc(short = 442)]
    Undelete,
    /// Synchronous file updates (`FS_SYNC_FL` / `sync`).
    #[dc(short = 443)]
    Sync,
    /// Do not update access time (`FS_NOATIME_FL` / `noatime`).
    #[dc(short = 444)]
    NoAtime,
    /// Dirty compressed file (`FS_DIRTY_FL` / `dirty`).
    #[dc(short = 445)]
    Dirty,
    /// Compressed cluster/blocks (`FS_COMPRBLK_FL` / `comprblk`).
    #[dc(short = 446)]
    CompressedBlocks,
    /// Do not compress (`FS_NOCOMP_FL` / `nocomp`).
    #[dc(short = 447)]
    NoCompress,
    /// Encrypted file (`FS_ENCRYPT_FL` / `encrypt`).
    #[dc(short = 448)]
    Encrypted,
    /// Hash-indexed directory (`FS_INDEX_FL` / `index`).
    #[dc(short = 449)]
    IndexedDirectory,
    /// Btree format directory (`FS_BTREE_FL` / `btree`).
    #[dc(short = 450)]
    Btree,
    /// AFS magic directory inode (`FS_IMAGIC_FL` / `imagic`).
    #[dc(short = 451)]
    Imagic,
    /// Journal file data (`FS_JOURNAL_DATA_FL` / `journal`).
    #[dc(short = 452)]
    JournalData,
    /// Do not merge tail (`FS_NOTAIL_FL` / `notail`).
    #[dc(short = 453)]
    NoTail,
    /// Synchronous directory updates (`FS_DIRSYNC_FL` / `dirsync`).
    #[dc(short = 454)]
    DirSync,
    /// Top of directory hierarchy (`FS_TOPDIR_FL` / `topdir`).
    #[dc(short = 455)]
    TopDir,
    /// Huge file format (`FS_HUGE_FILE_FL` / `hugefile`).
    #[dc(short = 456)]
    HugeFile,
    /// Extents format (`FS_EXTENT_FL` / `extent`).
    #[dc(short = 457)]
    Extent,
    /// fs-verity enabled (`FS_VERITY_FL` / `verity`).
    #[dc(short = 458)]
    Verity,
    /// Large extended attribute inode (`FS_EA_INODE_FL` / `eainode`).
    #[dc(short = 459)]
    EaInode,
    /// Blocks allocated beyond EOF (`FS_EOFBLOCKS_FL` / `eofblocks`).
    #[dc(short = 460)]
    EofBlocks,
    /// Do not copy-on-write (`FS_NOCOW_FL` / `nocow`).
    #[dc(short = 461)]
    NoCow,
    /// Direct access DAX mode (`FS_DAX_FL` / `dax`).
    #[dc(short = 462)]
    Dax,
    /// Inode contains inline data (`FS_INLINE_DATA_FL` / `inlinedata`).
    #[dc(short = 463)]
    InlineData,
    /// Project inheritance (`FS_PROJINHERIT_FL` / `projinherit`).
    #[dc(short = 464)]
    ProjectInherit,
    /// Directory casefolding (`FS_CASEFOLD_FL` / `casefold`).
    #[dc(short = 465)]
    Casefold,
    /// Reserved flag (`FS_RESERVED_FL` / `reservedforext2`).
    #[dc(short = 466)]
    ReservedForExt2,
    /// Mac OS object has custom badge (`kExtendedFlagHasCustomBadge`).
    #[dc(short = 497)]
    CustomBadge,
    /// Mac OS object has routing info (`kExtendedFlagHasRoutingInfo`).
    #[dc(short = 498)]
    RoutingInfo,
    /// Mac OS object resides on desktop (`kIsOnDesk`).
    #[dc(short = 499)]
    OnDesk,
    /// Mac OS application is multi-user shared (`kIsShared`).
    #[dc(short = 500)]
    SharedApp,
    /// Mac OS file contains no INIT resource (`kHasNoINITs`).
    #[dc(short = 501)]
    NoInits,
    /// Mac OS Finder has initialized bundle resources (`kHasBeenInited`).
    #[dc(short = 502)]
    Inited,
    /// Mac OS object has custom icon resource (`kHasCustomIcon`).
    #[dc(short = 503)]
    CustomIcon,
    /// Mac OS file is stationery or template (`kIsStationery`).
    #[dc(short = 504)]
    Stationery,
    /// Mac OS object name cannot be edited (`kNameLocked`).
    #[dc(short = 505)]
    NameLocked,
    /// Mac OS application has bundle resource (`kHasBundle`).
    #[dc(short = 506)]
    HasBundle,
    /// Mac OS Finder invisible flag (`kIsInvisible`).
    #[dc(short = 507)]
    Invisible,
    /// Mac OS object is an alias file (`kIsAlias`).
    #[dc(short = 508)]
    Alias,
    /// Mac OS extended Finder flags are invalid (`kExtendedFlagsAreInvalid`).
    #[dc(short = 509)]
    ExtendedFlagsInvalid,
}

impl FileFlag {
    /// Standard symbolic name (compatible with `ls -lo`, `chflags`, and PAX).
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::NoDump => "nodump",
            Self::UserImmutable => "uchg",
            Self::UserAppend => "uappnd",
            Self::Opaque => "opaque",
            Self::Hidden => "hidden",
            Self::Archived => "arch",
            Self::SystemImmutable => "schg",
            Self::SystemAppend => "sappnd",
            Self::SystemNoUnlink => "sunlnk",
            Self::UserNoUnlink => "uunlnk",
            Self::System => "system",
            Self::Sparse => "sparse",
            Self::Offline => "offline",
            Self::ReadOnly => "readonly",
            Self::Reparse => "reparse",
            Self::Snapshot => "snapshot",
            Self::UserArchive => "uarch",
            Self::UserNoCache => "unocache",
            Self::UserNoHistory => "unohistory",
            Self::UserCache => "ucache",
            Self::UserXlink => "uxlink",
            Self::SystemNoHistory => "snohistory",
            Self::SystemNoCache => "snocache",
            Self::SystemXlink => "sxlink",
            Self::Compressed => "compressed",
            Self::Tracked => "tracked",
            Self::DataVault => "datavault",
            Self::Restricted => "restricted",
            Self::Firmlink => "firmlink",
            Self::Dataless => "dataless",
            Self::SystemLog => "slog",
            Self::SnapshotInvalid => "snapinval",
            Self::SecureRemoval => "secrm",
            Self::Undelete => "unrm",
            Self::Sync => "sync",
            Self::NoAtime => "noatime",
            Self::Dirty => "dirty",
            Self::CompressedBlocks => "comprblk",
            Self::NoCompress => "nocomp",
            Self::Encrypted => "encrypt",
            Self::IndexedDirectory => "index",
            Self::Btree => "btree",
            Self::Imagic => "imagic",
            Self::JournalData => "journal",
            Self::NoTail => "notail",
            Self::DirSync => "dirsync",
            Self::TopDir => "topdir",
            Self::HugeFile => "hugefile",
            Self::Extent => "extent",
            Self::Verity => "verity",
            Self::EaInode => "eainode",
            Self::EofBlocks => "eofblocks",
            Self::NoCow => "nocow",
            Self::Dax => "dax",
            Self::InlineData => "inlinedata",
            Self::ProjectInherit => "projinherit",
            Self::Casefold => "casefold",
            Self::ReservedForExt2 => "reservedforext2",
            Self::CustomBadge => "custombadge",
            Self::RoutingInfo => "routinginfo",
            Self::OnDesk => "ondesk",
            Self::SharedApp => "sharedapp",
            Self::NoInits => "noinits",
            Self::Inited => "inited",
            Self::CustomIcon => "customicon",
            Self::Stationery => "stationery",
            Self::NameLocked => "namelocked",
            Self::HasBundle => "hasbundle",
            Self::Invisible => "invisible",
            Self::Alias => "alias",
            Self::ExtendedFlagsInvalid => "xflaginvalid",
        }
    }

    /// Returns the settability classification of this flag for the given
    /// operating system.
    #[must_use]
    pub const fn settability(&self, os: OsFamily) -> FlagSettability {
        crate::sys_flags::flag_settability(*self, os)
    }

    /// Returns the settability status of this flag on the specified operating
    /// system.
    #[must_use]
    pub const fn is_user_settable(&self, os: OsFamily) -> FlagSettability {
        self.settability(os)
    }

    /// Whether this flag requires superuser (root) privileges to alter on the
    /// specified operating system.
    #[must_use]
    pub const fn is_system_flag(&self, os: OsFamily) -> bool {
        matches!(self.settability(os), FlagSettability::RootSettable)
    }

    /// Parses a standard symbolic name into a `FileFlag`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "nodump" | "dump" => Some(Self::NoDump),
            "uchg" | "uchange" | "uimmutable" => Some(Self::UserImmutable),
            "uappnd" | "uappend" => Some(Self::UserAppend),
            "opaque" => Some(Self::Opaque),
            "hidden" => Some(Self::Hidden),
            "arch" | "archived" => Some(Self::Archived),
            "schg" | "simmutable" => Some(Self::SystemImmutable),
            "sappnd" | "sappend" => Some(Self::SystemAppend),
            "sunlnk" | "snounlink" => Some(Self::SystemNoUnlink),
            "uunlnk" | "unounlink" => Some(Self::UserNoUnlink),
            "system" => Some(Self::System),
            "sparse" => Some(Self::Sparse),
            "offline" => Some(Self::Offline),
            "readonly" | "rdonly" => Some(Self::ReadOnly),
            "reparse" => Some(Self::Reparse),
            "snapshot" => Some(Self::Snapshot),
            "uarch" | "uarchive" => Some(Self::UserArchive),
            "unocache" => Some(Self::UserNoCache),
            "unohistory" | "nohistory" => Some(Self::UserNoHistory),
            "ucache" | "cache" => Some(Self::UserCache),
            "uxlink" | "xlink" => Some(Self::UserXlink),
            "snohistory" => Some(Self::SystemNoHistory),
            "snocache" => Some(Self::SystemNoCache),
            "sxlink" => Some(Self::SystemXlink),
            "compressed" => Some(Self::Compressed),
            "tracked" => Some(Self::Tracked),
            "datavault" => Some(Self::DataVault),
            "restricted" => Some(Self::Restricted),
            "firmlink" => Some(Self::Firmlink),
            "dataless" => Some(Self::Dataless),
            "slog" | "log" => Some(Self::SystemLog),
            "snapinval" | "snapinvalid" => Some(Self::SnapshotInvalid),
            "secrm" | "secure_removal" => Some(Self::SecureRemoval),
            "unrm" | "undelete" => Some(Self::Undelete),
            "sync" => Some(Self::Sync),
            "noatime" => Some(Self::NoAtime),
            "dirty" => Some(Self::Dirty),
            "comprblk" => Some(Self::CompressedBlocks),
            "nocomp" => Some(Self::NoCompress),
            "encrypt" | "encrypted" => Some(Self::Encrypted),
            "index" | "indexed" => Some(Self::IndexedDirectory),
            "btree" => Some(Self::Btree),
            "imagic" => Some(Self::Imagic),
            "journal" | "journal_data" => Some(Self::JournalData),
            "notail" => Some(Self::NoTail),
            "dirsync" => Some(Self::DirSync),
            "topdir" => Some(Self::TopDir),
            "hugefile" => Some(Self::HugeFile),
            "extent" | "extents" => Some(Self::Extent),
            "verity" => Some(Self::Verity),
            "eainode" => Some(Self::EaInode),
            "eofblocks" => Some(Self::EofBlocks),
            "nocow" => Some(Self::NoCow),
            "dax" => Some(Self::Dax),
            "inlinedata" => Some(Self::InlineData),
            "projinherit" => Some(Self::ProjectInherit),
            "casefold" => Some(Self::Casefold),
            "reservedforext2" | "reserved" => Some(Self::ReservedForExt2),
            "custombadge" => Some(Self::CustomBadge),
            "routinginfo" => Some(Self::RoutingInfo),
            "ondesk" => Some(Self::OnDesk),
            "sharedapp" | "shared" => Some(Self::SharedApp),
            "noinits" => Some(Self::NoInits),
            "inited" => Some(Self::Inited),
            "customicon" => Some(Self::CustomIcon),
            "stationery" => Some(Self::Stationery),
            "namelocked" => Some(Self::NameLocked),
            "hasbundle" => Some(Self::HasBundle),
            "invisible" => Some(Self::Invisible),
            "alias" => Some(Self::Alias),
            "xflaginvalid" => Some(Self::ExtendedFlagsInvalid),
            _ => None,
        }
    }
}

/// Raw platform bitmask as reported by the OS kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ctb_formats_dcstring::DcMixed)]
#[dc(binary)]
pub struct PlatformRawFlags {
    /// Raw integer bitmask as reported by the OS kernel.
    pub raw_value: u64,
    bytes: [u8; 8],
}

impl Serialize for PlatformRawFlags {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.raw_value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PlatformRawFlags {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = u64::deserialize(deserializer)?;
        Ok(Self::from_raw(raw))
    }
}

impl PlatformRawFlags {
    /// Constructs a new raw platform flags instance from a `u64` bitmask.
    #[must_use]
    pub const fn from_raw(raw_value: u64) -> Self {
        Self {
            raw_value,
            bytes: raw_value.to_le_bytes(),
        }
    }

    /// Returns the raw integer bitmask.
    #[must_use]
    pub const fn raw_value(&self) -> u64 {
        self.raw_value
    }

    /// Parses the raw bitmask against the specified operating system definition.
    #[must_use]
    pub fn parse(&self, os: OsFamily) -> (Vec<FileFlag>, bool) {
        crate::sys_flags::parse_platform_flags(self.raw_value, os)
    }

    /// Returns true if the raw bitmask contains bits not recognized by the specified OS.
    #[must_use]
    pub fn has_unparsed_flags(&self, os: OsFamily) -> bool {
        self.parse(os).1
    }
}

impl AsRef<[u8]> for PlatformRawFlags {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

impl TryFrom<&[u8]> for PlatformRawFlags {
    type Error = anyhow::Error;

    fn try_from(bytes: &[u8]) -> Result<Self> {
        if bytes.len() == 8 {
            let arr: [u8; 8] = bytes
                .try_into()
                .map_err(|error| anyhow::anyhow!("{error}"))?;
            Ok(Self::from_raw(u64::from_le_bytes(arr)))
        } else if bytes.len() == 4 {
            let arr: [u8; 4] = bytes
                .try_into()
                .map_err(|error| anyhow::anyhow!("{error}"))?;
            Ok(Self::from_raw(u64::from(u32::from_le_bytes(arr))))
        } else {
            bail!(
                "Expected 4 or 8 bytes for raw file flags payload, got {}",
                bytes.len()
            );
        }
    }
}

impl ctb_formats_dcstring::LosslessWithContext for PlatformRawFlags {
    fn is_lossless(
        &self,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> bool {
        // Reason for fallback: absent environment context defaults to compile-target OS family
        let os = context
            .resolve::<EnvDescription>("environment")
            .map(|env| env.os_family())
            .or_else(|_| context.resolve::<OsFamily>("os").map(|arc| *arc))
            .unwrap_or(OsFamily::CURRENT);
        !self.has_unparsed_flags(os)
    }
}

/// Complete nanosecond timestamp records for a file.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(flatten, try_from = FileTimestampsDc, try_into = FileTimestampsDc)]
#[derive(Default)]
pub struct FileTimestamps {
    /// Access time in seconds since Unix epoch.
    pub atime_sec: i64,
    /// Access time nanosecond component.
    pub atime_nsec: u32,
    /// Modification time in seconds since Unix epoch.
    pub mtime_sec: i64,
    /// Modification time nanosecond component.
    pub mtime_nsec: u32,
    /// Status/metadata change time in seconds since Unix epoch.
    pub ctime_sec: i64,
    /// Status/metadata change time nanosecond component.
    pub ctime_nsec: u32,
    /// Creation/birth time in seconds since Unix epoch, if available.
    pub birthtime_sec: Option<i64>,
    /// Creation/birth time nanosecond component, if available.
    pub birthtime_nsec: Option<u32>,
    /// Timestamp resolution in nanoseconds, if known (e.g. 100 for Windows FILETIME).
    #[serde(default)]
    pub resolution_nsec: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, ctb_formats_dcstring::DcMixed)]
#[dc(flatten)]
pub struct FileTimestampsDc {
    #[dc(short = 330)]
    pub atime: ctb_formats_dcstring::DcEpochTimestamp,
    #[dc(short = 329)]
    pub mtime: ctb_formats_dcstring::DcEpochTimestamp,
    #[dc(short = 332)]
    pub ctime: ctb_formats_dcstring::DcEpochTimestamp,
    #[dc(short = 331, omit_default)]
    pub birthtime: Option<ctb_formats_dcstring::DcEpochTimestamp>,
    #[dc(short = 378, omit_default)]
    pub resolution: Option<std::time::Duration>,
}

impl Default for FileTimestampsDc {
    fn default() -> Self {
        Self {
            atime: ctb_formats_dcstring::DcEpochTimestamp::UNIX_EPOCH,
            mtime: ctb_formats_dcstring::DcEpochTimestamp::UNIX_EPOCH,
            ctime: ctb_formats_dcstring::DcEpochTimestamp::UNIX_EPOCH,
            birthtime: None,
            resolution: None,
        }
    }
}

impl TryFrom<&FileTimestamps> for FileTimestampsDc {
    type Error = anyhow::Error;

    fn try_from(value: &FileTimestamps) -> Result<Self> {
        value.validate()?;
        let atime = ctb_formats_dcstring::DcEpochTimestamp::new(
            value.atime_sec,
            value.atime_nsec,
        )?;
        let mtime = ctb_formats_dcstring::DcEpochTimestamp::new(
            value.mtime_sec,
            value.mtime_nsec,
        )?;
        let ctime = ctb_formats_dcstring::DcEpochTimestamp::new(
            value.ctime_sec,
            value.ctime_nsec,
        )?;
        let birthtime = match (value.birthtime_sec, value.birthtime_nsec) {
            (Some(sec), Some(nsec)) => {
                Some(ctb_formats_dcstring::DcEpochTimestamp::new(sec, nsec)?)
            }
            _ => None,
        };
        let resolution = value
            .resolution_nsec
            .map(|res| std::time::Duration::from_nanos(u64::from(res)));
        Ok(Self {
            atime,
            mtime,
            ctime,
            birthtime,
            resolution,
        })
    }
}

impl TryFrom<FileTimestamps> for FileTimestampsDc {
    type Error = anyhow::Error;

    fn try_from(value: FileTimestamps) -> Result<Self> {
        Self::try_from(&value)
    }
}

impl TryFrom<FileTimestampsDc> for FileTimestamps {
    type Error = anyhow::Error;

    fn try_from(dc: FileTimestampsDc) -> Result<Self> {
        let (birthtime_sec, birthtime_nsec) = match dc.birthtime {
            Some(bt) => (Some(bt.sec), Some(bt.nsec)),
            None => (None, None),
        };
        let resolution_nsec = match dc.resolution {
            Some(d) => Some(
                u32::try_from(d.as_nanos())
                    .context("Resolution nanos overflow u32")?,
            ),
            None => None,
        };
        let ts = Self {
            atime_sec: dc.atime.sec,
            atime_nsec: dc.atime.nsec,
            mtime_sec: dc.mtime.sec,
            mtime_nsec: dc.mtime.nsec,
            ctime_sec: dc.ctime.sec,
            ctime_nsec: dc.ctime.nsec,
            birthtime_sec,
            birthtime_nsec,
            resolution_nsec,
        };
        ts.validate()?;
        Ok(ts)
    }
}

impl FileTimestamps {
    /// Rejects malformed timestamp components without losing partial fields.
    pub fn validate(&self) -> Result<()> {
        anyhow::ensure!(
            self.atime_nsec < 1_000_000_000
                && self.mtime_nsec < 1_000_000_000
                && self.ctime_nsec < 1_000_000_000,
            "Invalid file timestamp nanoseconds"
        );
        anyhow::ensure!(
            self.birthtime_sec.is_some() == self.birthtime_nsec.is_some(),
            "Birth time requires both seconds and nanoseconds"
        );
        if let Some(nanos) = self.birthtime_nsec {
            anyhow::ensure!(
                nanos < 1_000_000_000,
                "Invalid birth time nanoseconds"
            );
        }
        if let Some(resolution) = self.resolution_nsec {
            anyhow::ensure!(
                resolution > 0,
                "Timestamp resolution must be nonzero"
            );
        }
        Ok(())
    }
}

pub(crate) fn checked_file_time(
    seconds: i64,
    nanos: u32,
) -> Result<filetime::FileTime> {
    use std::time::Duration;
    anyhow::ensure!(nanos < 1_000_000_000, "Invalid timestamp nanoseconds");
    anyhow::ensure!(
        seconds != i64::MIN,
        "Timestamp is outside native conversion range"
    );
    #[cfg(windows)]
    seconds
        .checked_add(11_644_473_600)
        .context("Timestamp overflows Windows epoch conversion")?;
    let duration = Duration::from_secs(seconds.unsigned_abs());
    let base = if seconds < 0 {
        SystemTime::UNIX_EPOCH.checked_sub(duration)
    } else {
        SystemTime::UNIX_EPOCH.checked_add(duration)
    }
    .context("Timestamp is outside native system time range")?;
    base.checked_add(Duration::from_nanos(u64::from(nanos)))
        .context("Timestamp nanoseconds exceed native system time range")?;
    Ok(filetime::FileTime::from_unix_time(seconds, nanos))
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


    #[crate::ctb_test]
    fn test_timestamp_validation_preserves_semantic_components() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"payload").unwrap();
        let timestamps = crate::FileEntity::from_filesystem(&path, None)
            .unwrap()
            .metadata
            .timestamps
            .unwrap();
        let mut invalid_nanos = timestamps;
        invalid_nanos.mtime_nsec = 1_000_000_000;
        let mut partial_birth = timestamps;
        partial_birth.birthtime_sec = Some(0);
        partial_birth.birthtime_nsec = None;
        let mut orphan_birth_nanos = timestamps;
        orphan_birth_nanos.birthtime_sec = None;
        orphan_birth_nanos.birthtime_nsec = Some(0);
        let mut zero_resolution = timestamps;
        zero_resolution.resolution_nsec = Some(0);
        for invalid in [
            invalid_nanos,
            partial_birth,
            orphan_birth_nanos,
            zero_resolution,
        ] {
            assert!(invalid.validate().is_err());
            let mut encoded = DcMstring::new();
            assert!(invalid.encode_dc_mixed(&mut encoded).is_err());
        }
        timestamps.validate().unwrap();
        checked_file_time(i64::MIN, 0).unwrap_err();
        checked_file_time(0, 1_000_000_000).unwrap_err();
        let pre_epoch = checked_file_time(-1, 999_999_999).unwrap();
        assert_eq!(pre_epoch.unix_seconds(), -1);
        assert_eq!(pre_epoch.nanoseconds(), 999_999_999);
    }

    #[crate::ctb_test]
    fn test_native_timestamp_range_failure_is_fallible_and_retained() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"payload").unwrap();
        let mut timestamps = crate::FileEntity::from_filesystem(&path, None)
            .unwrap()
            .metadata
            .timestamps
            .unwrap();
        timestamps.atime_sec = i64::MIN;
        let metadata = FileMetadata {
            timestamps: Some(timestamps),
            ..FileMetadata::default()
        };
        let warnings = crate::apply_entity_metadata(
            &path, None, &metadata, false, false, false, true,
        )
        .unwrap();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("native conversion range"))
        );
        crate::apply_entity_metadata(
            &path, None, &metadata, false, false, true, true,
        )
        .unwrap_err();
    }


    #[crate::ctb_test]
    fn test_file_flag_properties() {
        assert_eq!(FileFlag::UserImmutable.name(), "uchg");
        assert_eq!(FileFlag::NoDump.name(), "nodump");
        assert_eq!(FileFlag::Hidden.name(), "hidden");
        assert_eq!(
            FileFlag::UserImmutable.is_user_settable(OsFamily::Darwin),
            FlagSettability::UserSettable
        );
        assert_eq!(
            FileFlag::SystemImmutable.is_user_settable(OsFamily::Darwin),
            FlagSettability::RootSettable
        );
        assert!(FileFlag::SystemImmutable.is_system_flag(OsFamily::Darwin));
        assert_eq!(
            FileFlag::UserImmutable.is_user_settable(OsFamily::Linux),
            FlagSettability::RootSettable
        );
        assert_eq!(
            FileFlag::NoDump.is_user_settable(OsFamily::Linux),
            FlagSettability::UserSettable
        );
        assert_eq!(
            FileFlag::DataVault.is_user_settable(OsFamily::Darwin),
            FlagSettability::AppleSipOnly
        );
        assert_eq!(
            FileFlag::Snapshot.is_user_settable(OsFamily::FreeBSD),
            FlagSettability::KernelOnly
        );
        assert_eq!(
            FileFlag::UserNoUnlink.is_user_settable(OsFamily::Linux),
            FlagSettability::Unsupported
        );

        assert_eq!(FileFlag::from_name("uchg"), Some(FileFlag::UserImmutable));
        assert_eq!(FileFlag::from_name("nodump"), Some(FileFlag::NoDump));
        assert_eq!(FileFlag::SystemLog.name(), "slog");
        assert_eq!(FileFlag::SnapshotInvalid.name(), "snapinval");
        assert_eq!(FileFlag::SecureRemoval.name(), "secrm");
        assert_eq!(FileFlag::Sync.name(), "sync");
        assert_eq!(FileFlag::Btree.name(), "btree");
        assert_eq!(FileFlag::from_name("btree"), Some(FileFlag::Btree));
        assert_eq!(FileFlag::from_name("slog"), Some(FileFlag::SystemLog));
        assert_eq!(FileFlag::from_name("secrm"), Some(FileFlag::SecureRemoval));
        assert_eq!(FileFlag::from_name("nocow"), Some(FileFlag::NoCow));
    }

    #[crate::ctb_test]
    fn test_platform_raw_flags_safety() {
        let raw = PlatformRawFlags::from_raw(0x80); // UF_DATAVAULT on Darwin, but UF_SYSTEM on FreeBSD

        // If target is Linux or FreeBSD, applying Darwin raw flags with strict_lossless must fail!
        if OsFamily::CURRENT != OsFamily::Darwin {
            let temp_dir = tempfile::tempdir().unwrap();
            let test_file = temp_dir.path().join("test.txt");
            fs::write(&test_file, b"content").unwrap();

            let res = crate::sys_flags::apply_file_flags_with_source(
                &test_file,
                &[FileFlag::DataVault],
                Some(&raw),
                OsFamily::Darwin,
                true,
            );
            assert!(
                res.is_err(),
                "Applying foreign unparsed flags across OS boundaries must fail"
            );
        }
    }

    #[crate::ctb_test]
    fn test_optional_semantic_flags_roundtrip() -> Result<()> {
        for flags in [None, Some(Vec::new()), Some(vec![FileFlag::ReadOnly])] {
            for platform_raw_flags in
                [None, Some(PlatformRawFlags::from_raw(0))]
            {
                let metadata = FileMetadata {
                    flags: flags.clone(),
                    platform_raw_flags,
                    ..Default::default()
                };
                ctb_formats_dcstring::assert_dc_roundtrip(&metadata)?;
            }
        }
        Ok(())
    }


    #[crate::ctb_test]
    fn test_file_timestamps_resolution_nanos() {
        let ts = FileTimestamps {
            atime_sec: 1_700_000_000,
            atime_nsec: 500,
            mtime_sec: 1_700_000_001,
            mtime_nsec: 600,
            ctime_sec: 1_700_000_002,
            ctime_nsec: 700,
            birthtime_sec: Some(1_700_000_000),
            birthtime_nsec: Some(100),
            resolution_nsec: Some(100), // Windows FILETIME resolution
        };
        let encoded = serde_json::to_string(&ts).unwrap();
        let decoded: FileTimestamps = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.resolution_nsec, Some(100));
        assert_eq!(decoded, ts);
        ctb_formats_dcstring::assert_dc_roundtrip(&ts).unwrap();

        let pre_epoch = FileTimestamps {
            atime_sec: -1,
            mtime_sec: -2,
            ctime_sec: -3,
            birthtime_sec: Some(-4),
            ..ts
        };
        ctb_formats_dcstring::assert_dc_roundtrip(&pre_epoch).unwrap();

        let strict = ctb_formats_dcstring::DcProjectionPolicy::strict();
        let quiet = ctb_formats_dcstring::DcProjectionPolicy::forgiving_quiet();
        let mut missing_ctime = DcMstring::new();
        missing_ctime.push_char(DcChar::from_short(321));
        missing_ctime.push_char(DcChar::from_short(330));
        SystemTime::UNIX_EPOCH
            .checked_add(std::time::Duration::from_secs(10))
            .unwrap()
            .encode_dc_mixed(&mut missing_ctime)
            .unwrap();
        missing_ctime.push_char(DcChar::from_short(329));
        SystemTime::UNIX_EPOCH
            .checked_add(std::time::Duration::from_secs(20))
            .unwrap()
            .encode_dc_mixed(&mut missing_ctime)
            .unwrap();
        missing_ctime.push_char(DcChar::from_short(322));
        missing_ctime.decode::<FileMetadata>(&strict).unwrap_err();
        let view = missing_ctime.inspect_with_policy::<FileMetadata>(&quiet);
        assert!(view.diagnostic().is_some());
        let recovered_ts = view
            .value()
            .and_then(|m| m.timestamps.as_ref())
            .expect("Forgiving timestamps");
        assert_eq!(recovered_ts.atime_sec, 10);
        assert_eq!(recovered_ts.mtime_sec, 20);
        assert_eq!(recovered_ts.ctime_sec, 0);

        let mut env_unknown = DcMstring::new();
        env_unknown.push_char(DcChar::from_short(340));
        env_unknown.push_char(DcChar::from_short(342));
        "linux"
            .to_owned()
            .encode_dc_mixed(&mut env_unknown)
            .unwrap();
        env_unknown.push_char(DcChar::from_short(344));
        64_u8.encode_dc_mixed(&mut env_unknown).unwrap();
        env_unknown.push_char(DcChar::from_short(343));
        "0.1.0"
            .to_owned()
            .encode_dc_mixed(&mut env_unknown)
            .unwrap();
        env_unknown.push_char(DcChar::from_short(600));
        "future-env-field"
            .to_owned()
            .encode_dc_mixed(&mut env_unknown)
            .unwrap();
        env_unknown.push_char(DcChar::from_short(341));
        env_unknown.decode::<EnvDescription>(&strict).unwrap_err();
        let env_view =
            env_unknown.inspect_with_policy::<EnvDescription>(&quiet);
        assert!(env_view.diagnostic().is_some());
    }

    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn test_flag_application_clears_stale_flags_and_rejects_bad_width() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"data").unwrap();
        let (mut baseline_flags, _) =
            crate::sys_flags::query_file_flags(&path, false).unwrap();
        baseline_flags.retain(|flag| *flag != FileFlag::NoDump);
        let mut flags_with_nodump = baseline_flags.clone();
        flags_with_nodump.push(FileFlag::NoDump);
        crate::sys_flags::apply_file_flags(
            &path,
            &flags_with_nodump,
            None,
            true,
        )
        .unwrap();
        assert!(
            crate::sys_flags::query_file_flags(&path, false)
                .unwrap()
                .0
                .contains(&FileFlag::NoDump)
        );
        crate::sys_flags::apply_file_flags(&path, &baseline_flags, None, true)
            .unwrap();
        assert_eq!(
            crate::sys_flags::query_file_flags(&path, false).unwrap().0,
            baseline_flags
        );
        let raw = PlatformRawFlags::from_raw(u64::MAX);
        assert!(
            crate::sys_flags::apply_file_flags(&path, &[], Some(&raw), false)
                .is_err()
        );
    }
}
