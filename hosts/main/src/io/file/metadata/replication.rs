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

//! [`AppleMetadata`], [`FileMetadata`], [`NativeMetadata`], and post-materialization metadata replication checks.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Complete file metadata, combining POSIX attributes, timestamps, and flags.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 321, end = 322)]
pub struct FileMetadata {
    /// Native observations retained even when a target cannot reproduce them.
    #[serde(default)]
    #[dc(nested = [559, 313])]
    pub native: Option<NativeMetadata>,
    /// POSIX file mode bits (permissions and type bits).
    #[serde(default)]
    #[dc(short = 333)]
    pub mode: Option<u32>,
    /// Owner user ID.
    #[serde(default)]
    #[dc(short = 334)]
    pub uid: Option<u32>,
    /// Owner group ID.
    #[serde(default)]
    #[dc(short = 335)]
    pub gid: Option<u32>,
    /// Timestamps with nanosecond precision.
    #[serde(default)]
    #[dc(flatten, nested = [329, 330, 331, 332, 378])]
    pub timestamps: Option<FileTimestamps>,
    /// Semantic file flags.
    #[serde(default)]
    #[dc(begin = 388, end = 389, raw = (platform_raw_flags, 539))]
    pub flags: Option<Vec<FileFlag>>,
    /// Raw platform-specific flags if captured on a native filesystem.
    #[serde(default)]
    #[dc(short = 539)]
    pub platform_raw_flags: Option<PlatformRawFlags>,
    /// Timestamp when this file record was read/inspected from the filesystem,
    /// documenting when that file is current as of.
    #[dc(short = 387)]
    pub read_time: Option<SystemTime>,
    /// Originating filesystem type, if known (e.g. "ext4", "ntfs", "vfat", "apfs").
    #[serde(default)]
    #[dc(short = 386)]
    pub filesystem_type: Option<String>,
    /// Execution environment where this file was observed or captured.
    ///
    /// Wrapped in [`Arc`] to allow millions of file records to share a single
    /// environment description in memory with zero deduplication overhead.
    #[serde(default)]
    #[dc(nested = 340, shared = "environment")]
    pub environment: Option<Arc<EnvDescription>>,
    /// Preserved AppleSingle / AppleDouble / Mac metadata.
    #[serde(default)]
    #[dc(nested = 401)]
    pub apple: Option<AppleMetadata>,
    /// Operational warnings or fidelity issues observed when inspecting this entity.
    #[serde(default)]
    #[dc(short = 536, omit_default)]
    pub warnings: Vec<String>,
    /// Operational errors or inaccessibility reasons encountered when reading this entity.
    #[serde(default)]
    #[dc(short = 537, omit_default)]
    pub errors: Vec<String>,
}

pub use ctb_formats_apple_single_double::{
    AppleRawEntry, ExtendedFinderInfo, FinderFlags, FinderInfo, FinderLabel,
};

#[derive(Debug, Clone, PartialEq, Eq, ctb_formats_dcstring::DcMixed)]
#[dc(begin = 390, end = 391)]
enum UnixSecondsDc {
    #[dc(f486)]
    Seconds(i64),
}

impl From<&i64> for UnixSecondsDc {
    fn from(seconds: &i64) -> Self {
        Self::Seconds(*seconds)
    }
}

impl From<UnixSecondsDc> for i64 {
    fn from(value: UnixSecondsDc) -> Self {
        let UnixSecondsDc::Seconds(seconds) = value;
        seconds
    }
}

/// Specific Apple / Mac OS metadata preserved from AppleSingle, AppleDouble,
/// or macOS extended attributes.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    Default,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 401, end = 402)]
pub struct AppleMetadata {
    /// Decoded 32-byte Macintosh Finder information (type, creator, flags, coordinates, FXInfo).
    #[dc(flatten, nested = [388, 403, 404, 405, 406, 407, 408, 490, 510, 562])]
    pub finder_info: Option<FinderInfo>,
    /// Real file name on AppleTalk/Macintosh volumes (Entry ID 3).
    #[dc(short = 496, representation = f228, omit_default)]
    pub real_name: Option<String>,
    /// Standard file comment (Entry ID 4).
    #[dc(short = 400, omit_default)]
    pub comment: Option<String>,
    /// Backup timestamp in seconds since Unix epoch (Entry ID 8/Dates).
    #[dc(short = 399, via = UnixSecondsDc, omit_default)]
    pub backup_timestamp_sec: Option<i64>,
    /// Preserved unrecognized entries from AppleSingle or AppleDouble archive.
    #[serde(default)]
    #[dc(
        skip,
        reason = "Unrecognized AppleSingle/AppleDouble raw entries are not serialized in Dc 401..402"
    )]
    pub unrecognized_entries: Vec<AppleRawEntry>,
}

impl AppleMetadata {
    /// Returns true if all metadata fields are None or empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.finder_info.is_none()
            && self.real_name.is_none()
            && self.comment.is_none()
            && self.backup_timestamp_sec.is_none()
            && self.unrecognized_entries.is_empty()
    }
}

impl FileMetadata {
    /// Creates an empty `FileMetadata` with all fields set to `None`.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            native: None,
            mode: None,
            uid: None,
            gid: None,
            timestamps: None,
            flags: None,
            platform_raw_flags: None,
            read_time: None,
            filesystem_type: None,
            environment: None,
            apple: None,
            warnings: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Appends an operational warning for this file.
    pub fn add_warning(&mut self, warning: impl Into<String>) {
        self.warnings.push(warning.into());
    }

    /// Alias for [`add_warning`](Self::add_warning).
    pub fn push_warning(&mut self, warning: impl Into<String>) {
        self.add_warning(warning);
    }

    /// Appends an operational error for this file.
    pub fn add_error(&mut self, error: impl Into<String>) {
        self.errors.push(error.into());
    }

    /// Alias for [`add_error`](Self::add_error).
    pub fn push_error(&mut self, error: impl Into<String>) {
        self.add_error(error);
    }

    /// Returns `true` if this metadata has no recorded errors.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }

    /// Returns `true` if this metadata contains one or more recorded errors.
    #[must_use]
    pub fn is_error(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Returns a reference to the originating environment description, if attached.
    #[must_use]
    pub fn environment(&self) -> Option<&EnvDescription> {
        self.environment.as_deref()
    }

    /// Attaches a shared execution environment snapshot to this file metadata.
    pub fn set_environment(&mut self, env: Arc<EnvDescription>) {
        self.environment = Some(env);
    }

    /// Returns the timestamp documenting when this file record was
    /// read/inspected from the filesystem (current as of).
    #[must_use]
    pub const fn current_as_of(&self) -> Option<SystemTime> {
        self.read_time
    }

    /// Returns true if this file entity was captured or copied using `O_NOATIME`.
    #[must_use]
    pub fn used_noatime(&self) -> bool {
        if let Some(ref native) = self.native {
            matches!(
                native.values.get("io.noatime"),
                Some(NativeMetadataValue::Unsigned(1))
            )
        } else {
            false
        }
    }

    /// Records whether `O_NOATIME` was used for reading or copying this file.
    pub fn set_used_noatime(&mut self, used: bool) {
        if self.native.is_none() {
            self.native = Some(NativeMetadata {
                source_os: OsFamily::CURRENT,
                values: std::collections::BTreeMap::new(),
            });
        }
        if let Some(ref mut native) = self.native {
            if used {
                native.values.insert(
                    "io.noatime".to_string(),
                    NativeMetadataValue::Unsigned(1),
                );
            } else {
                native.values.remove("io.noatime");
            }
        }
    }

    /// Records the original source relative path and the actual materialized
    /// relative path when best-effort mode or format adaptation renames a file.
    pub fn set_materialized_relative_path(
        &mut self,
        source_rel: &std::path::Path,
        materialized_rel: &std::path::Path,
    ) {
        if self.native.is_none() {
            self.native = Some(NativeMetadata {
                source_os: OsFamily::CURRENT,
                values: std::collections::BTreeMap::new(),
            });
        }
        if let Some(ref mut native) = self.native {
            native.values.insert(
                "source.relative_path".to_string(),
                NativeMetadataValue::Bytes(
                    source_rel.as_os_str().as_encoded_bytes().to_vec(),
                ),
            );
            native.values.insert(
                "materialized.relative_path".to_string(),
                NativeMetadataValue::Bytes(
                    materialized_rel.as_os_str().as_encoded_bytes().to_vec(),
                ),
            );
        }
    }

    /// Returns the original source relative path if this entity was renamed
    /// during materialization.
    #[must_use]
    pub fn source_relative_path(&self) -> Option<std::path::PathBuf> {
        let native = self.native.as_ref()?;
        let NativeMetadataValue::Bytes(bytes) =
            native.values.get("source.relative_path")?
        else {
            return None;
        };
        crate::identity::resolve_relative_path_for_os(
            bytes,
            native.source_os == OsFamily::Windows,
        )
        .ok()
        .or_else(|| {
            Some(std::path::PathBuf::from(
                String::from_utf8_lossy(bytes).into_owned(),
            ))
        })
    }

    /// Returns the actual materialized relative path if recorded in metadata.
    #[must_use]
    pub fn materialized_relative_path(&self) -> Option<std::path::PathBuf> {
        let native = self.native.as_ref()?;
        let NativeMetadataValue::Bytes(bytes) =
            native.values.get("materialized.relative_path")?
        else {
            return None;
        };
        crate::identity::resolve_relative_path_for_os(
            bytes,
            native.source_os == OsFamily::Windows,
        )
        .ok()
        .or_else(|| {
            Some(std::path::PathBuf::from(
                String::from_utf8_lossy(bytes).into_owned(),
            ))
        })
    }

    /// Records the original source stream name and the actual materialized
    /// stream name when best-effort mode or companion format adaptation renames
    /// an alternate data stream or extended attribute.
    pub fn set_materialized_stream_name(
        &mut self,
        source_name: &[u8],
        materialized_name: &[u8],
    ) {
        if self.native.is_none() {
            self.native = Some(NativeMetadata {
                source_os: OsFamily::CURRENT,
                values: std::collections::BTreeMap::new(),
            });
        }
        if let Some(ref mut native) = self.native {
            native.values.insert(
                "source.stream_name".to_string(),
                NativeMetadataValue::Bytes(source_name.to_vec()),
            );
            native.values.insert(
                "materialized.stream_name".to_string(),
                NativeMetadataValue::Bytes(materialized_name.to_vec()),
            );
        }
    }

    /// Returns the original source stream name bytes if this stream was renamed
    /// during materialization.
    #[must_use]
    pub fn source_stream_name(&self) -> Option<&[u8]> {
        let native = self.native.as_ref()?;
        let NativeMetadataValue::Bytes(bytes) =
            native.values.get("source.stream_name")?
        else {
            return None;
        };
        Some(bytes.as_slice())
    }

    /// Returns the actual materialized stream name bytes if recorded in
    /// metadata.
    #[must_use]
    pub fn materialized_stream_name(&self) -> Option<&[u8]> {
        let native = self.native.as_ref()?;
        let NativeMetadataValue::Bytes(bytes) =
            native.values.get("materialized.stream_name")?
        else {
            return None;
        };
        Some(bytes.as_slice())
    }
}

impl Default for FileMetadata {
    fn default() -> Self {
        Self::empty()
    }
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(key_value)]
pub struct NativeMetadata {
    #[dc(key = "source_os")]
    pub source_os: OsFamily,
    #[dc(key = "values")]
    pub values: std::collections::BTreeMap<String, NativeMetadataValue>,
}

impl ctb_formats_dcstring::LosslessWithContext for NativeMetadata {
    fn is_lossless(
        &self,
        _context: &ctb_formats_dcstring::SharedValueContext,
    ) -> bool {
        true
    }
}

#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(names, begin = 310, end = 311)]
pub enum NativeMetadataValue {
    #[dc(name = "unsigned")]
    Unsigned(u64),
    #[dc(name = "signed")]
    Signed(i64),
    #[dc(name = "bytes", binary)]
    Bytes(Vec<u8>),
}

pub fn capture_birthtime(
    meta: &std::fs::Metadata,
) -> Result<Option<filetime::FileTime>> {
    match meta.created() {
        Ok(time) => Ok(Some(filetime::FileTime::from_system_time(time))),
        Err(error) if error.kind() == std::io::ErrorKind::Unsupported => {
            Ok(None)
        }
        Err(error) => Err(error).context("Failed to query creation time"),
    }
}

#[path = "acl.rs"]
pub mod acl;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod linux;
#[path = "reparse.rs"]
pub mod reparse;
#[cfg(windows)]
#[path = "windows.rs"]
pub mod windows;

pub fn capture_native_metadata(
    path: &std::path::Path,
    meta: &std::fs::Metadata,
) -> Result<NativeMetadata> {
    let mut values = std::collections::BTreeMap::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        for (name, value) in [
            ("device", meta.dev()),
            ("inode", meta.ino()),
            ("link_count", meta.nlink()),
            ("rdev", meta.rdev()),
            ("size", meta.size()),
            ("block_size", meta.blksize()),
            ("allocated_blocks", meta.blocks()),
        ] {
            values
                .insert(name.to_owned(), NativeMetadataValue::Unsigned(value));
        }
        #[cfg(any(
            target_vendor = "apple",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        ))]
        {
            #[cfg(target_vendor = "apple")]
            use std::os::darwin::fs::MetadataExt as BsdMetadataExt;
            #[cfg(target_os = "dragonfly")]
            use std::os::dragonfly::fs::MetadataExt as BsdMetadataExt;
            #[cfg(target_os = "freebsd")]
            use std::os::freebsd::fs::MetadataExt as BsdMetadataExt;
            #[cfg(target_os = "netbsd")]
            use std::os::netbsd::fs::MetadataExt as BsdMetadataExt;
            #[cfg(target_os = "openbsd")]
            use std::os::openbsd::fs::MetadataExt as BsdMetadataExt;

            let generation = BsdMetadataExt::st_gen(meta);
            if generation != 0 {
                values.insert(
                    "inode_generation".to_owned(),
                    NativeMetadataValue::Unsigned(u64::from(generation)),
                );
            }
        }
    }
    #[cfg(windows)]
    {
        windows::capture_windows_metadata(path, meta, &mut values)?;
    }
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::{AtFlags, CWD, StatxFlags, statx};
        let stat = statx(
            CWD,
            path,
            AtFlags::SYMLINK_NOFOLLOW,
            StatxFlags::ALL | StatxFlags::MNT_ID | StatxFlags::DIOALIGN,
        )
        .with_context(|| {
            format!(
                "Failed to capture native statx metadata for {}",
                path.display()
            )
        })?;
        for (name, value) in [
            ("mask", u64::from(stat.stx_mask)),
            ("block_size", u64::from(stat.stx_blksize)),
            ("attributes", stat.stx_attributes),
            ("attributes_mask", stat.stx_attributes_mask),
            ("link_count", u64::from(stat.stx_nlink)),
            ("uid", u64::from(stat.stx_uid)),
            ("gid", u64::from(stat.stx_gid)),
            ("mode", u64::from(stat.stx_mode)),
            ("inode", stat.stx_ino),
            ("size", stat.stx_size),
            ("blocks", stat.stx_blocks),
            ("rdev_major", u64::from(stat.stx_rdev_major)),
            ("rdev_minor", u64::from(stat.stx_rdev_minor)),
            ("dev_major", u64::from(stat.stx_dev_major)),
            ("dev_minor", u64::from(stat.stx_dev_minor)),
            ("mount_id", stat.stx_mnt_id),
            ("dio_mem_align", u64::from(stat.stx_dio_mem_align)),
            ("dio_offset_align", u64::from(stat.stx_dio_offset_align)),
        ] {
            values.insert(
                format!("statx.{name}"),
                NativeMetadataValue::Unsigned(value),
            );
        }
        for (name, time) in [
            ("atime", stat.stx_atime),
            ("btime", stat.stx_btime),
            ("ctime", stat.stx_ctime),
            ("mtime", stat.stx_mtime),
        ] {
            values.insert(
                format!("statx.{name}.sec"),
                NativeMetadataValue::Signed(time.tv_sec),
            );
            values.insert(
                format!("statx.{name}.nsec"),
                NativeMetadataValue::Unsigned(u64::from(time.tv_nsec)),
            );
        }
        linux::capture_filesystem_attributes(path, meta, &mut values)?;
    }
    acl::capture_bsd_acl_metadata(path, meta, &mut values)?;
    Ok(NativeMetadata {
        source_os: OsFamily::CURRENT,
        values,
    })
}

pub fn check_metadata_replication(
    destination: &std::path::Path,
    metadata: &FileMetadata,
    strict: bool,
    ignore_flags: bool,
    check_birthtime: bool,
) -> Result<Vec<String>> {
    let mut warnings = Vec::new();
    if let Some(ref ts) = metadata.timestamps {
        if let Some(seconds) = ts.birthtime_sec {
            let nanos =
                ts.birthtime_nsec.context("Birth time has no nanoseconds")?;
            anyhow::ensure!(
                nanos < 1_000_000_000,
                "Invalid birth time nanoseconds"
            );
            let actual =
                capture_birthtime(&std::fs::symlink_metadata(destination)?)?;
            let expected = checked_file_time(seconds, nanos)?;
            if check_birthtime && actual != Some(expected) {
                if strict {
                    anyhow::bail!(
                        "Cannot reproduce birth time {seconds}.{nanos:09} on {}; original metadata must be retained in the journal",
                        destination.display()
                    );
                }
                let warning = format!(
                    "Cannot reproduce birth time {seconds}.{nanos:09} on {}; original metadata must be retained in the journal",
                    destination.display()
                );
                warn_fmt!("{warning}");
                warnings.push(warning);
            }
        } else {
            anyhow::ensure!(
                ts.birthtime_nsec.is_none(),
                "Birth time has no seconds"
            );
        }
    }
    let differences = native_metadata_differences(
        destination,
        metadata,
        ignore_flags,
        strict,
    )?;
    if !differences.is_empty() {
        if strict {
            anyhow::bail!(
                "Cannot reproduce native metadata on {}: {differences:?}",
                destination.display()
            );
        }
        let warning = format!(
            "Native metadata cannot be fully reproduced on {}: {differences:?}; retain the journal",
            destination.display()
        );
        warn_fmt!("{warning}");
        warnings.push(warning);
    }
    Ok(warnings)
}

pub fn native_metadata_differences(
    destination: &std::path::Path,
    metadata: &FileMetadata,
    ignore_flags: bool,
    strict: bool,
) -> Result<Vec<String>> {
    let _ = strict;
    let mut differences = Vec::new();
    if let Some(native) = &metadata.native {
        let observational = [
            "device",
            "inode",
            "link_count",
            "rdev",
            "size",
            "block_size",
            "allocated_blocks",
            "inode_generation",
            "fsxattr.extent_count",
            "statx.mask",
            "statx.block_size",
            "statx.attributes_mask",
            "statx.link_count",
            "statx.uid",
            "statx.gid",
            "statx.mode",
            "statx.inode",
            "statx.size",
            "statx.blocks",
            "statx.rdev_major",
            "statx.rdev_minor",
            "statx.dev_major",
            "statx.dev_minor",
            "statx.mount_id",
            "statx.dio_mem_align",
            "statx.dio_offset_align",
            "statx.atime.sec",
            "statx.atime.nsec",
            "statx.btime.sec",
            "statx.btime.nsec",
            "statx.ctime.sec",
            "statx.ctime.nsec",
            "statx.mtime.sec",
            "statx.mtime.nsec",
            "volume_serial_number",
            "file_index",
            "creation_time",
            "last_access_time",
            "last_write_time",
            "change_time",
            "file_size",
            "io.noatime",
            "source.relative_path",
            "materialized.relative_path",
            "source.stream_name",
            "materialized.stream_name",
        ];
        let actual = capture_native_metadata(
            destination,
            &std::fs::symlink_metadata(destination)?,
        )?;
        if native.source_os != OsFamily::CURRENT {
            differences.push(format!(
                "Source platform {:?}, destination {:?}",
                native.source_os,
                OsFamily::CURRENT
            ));
        }
        for (name, value) in &native.values {
            if ignore_flags
                && matches!(
                    name.as_str(),
                    "statx.attributes" | "fsxattr.flags" | "attributes"
                )
            {
                continue;
            }
            if !observational.contains(&name.as_str())
                && actual.values.get(name) != Some(value)
            {
                #[cfg(windows)]
                if !strict && name.as_str() == "security.sddl" {
                    if let (
                        Some(NativeMetadataValue::Bytes(exp_b)),
                        Some(NativeMetadataValue::Bytes(act_b)),
                    ) = (Some(value), actual.values.get(name))
                    {
                        let exp_s = String::from_utf8_lossy(exp_b);
                        let act_s = String::from_utf8_lossy(act_b);
                        if act_s.starts_with(exp_s.as_ref())
                            && act_s.get(exp_s.len()..).is_some_and(|rem| {
                                rem.trim() == "S:NO_ACCESS_CONTROL"
                            })
                        {
                            warn_fmt!(
                                "Windows 11 default SACL inherited on {}: S:NO_ACCESS_CONTROL",
                                destination.display()
                            );
                            continue;
                        }
                    }
                }
                #[cfg(windows)]
                if !strict
                    && matches!(
                        name.as_str(),
                        "security.descriptor" | "security.info_flags"
                    )
                {
                    if let (
                        Some(NativeMetadataValue::Bytes(exp_sddl)),
                        Some(NativeMetadataValue::Bytes(act_sddl)),
                    ) = (
                        native.values.get("security.sddl"),
                        actual.values.get("security.sddl"),
                    ) {
                        let exp_s = String::from_utf8_lossy(exp_sddl);
                        let act_s = String::from_utf8_lossy(act_sddl);
                        if act_s.starts_with(exp_s.as_ref())
                            && act_s.get(exp_s.len()..).is_some_and(|rem| {
                                rem.trim() == "S:NO_ACCESS_CONTROL"
                            })
                        {
                            continue;
                        }
                    }
                }
                differences.push(format!(
                    "{name}: expected {value:?}, got {:?}",
                    actual.values.get(name)
                ));
            }
        }
    }
    Ok(differences)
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
    fn test_file_environment_serialization_context() -> Result<()> {
        use ctb_formats_dcstring::{
            DcProjectionPolicy, SharedJson, SharedValueContext,
        };
        let environment = Arc::new(EnvDescription {
            os: "original-observation".to_owned(),
            ..EnvDescription::default()
        });
        let mut entity = FileEntity::from_vec(b"environment".to_vec());
        entity.metadata.environment = Some(Arc::clone(&environment));
        ctb_formats_dcstring::assert_dc_roundtrip(&entity)?;
        let json = serde_json::to_value(&entity)?;
        assert_eq!(
            json.pointer("/metadata/environment/os")
                .and_then(serde_json::Value::as_str),
            Some("original-observation")
        );
        assert_eq!(serde_json::from_value::<FileEntity>(json)?, entity);
        let mut context = SharedValueContext::default();
        context.insert("source.environment", Arc::clone(&environment))?;
        let mut encoded = DcMstring::new();
        entity.encode_dc_mixed_with_context(&mut encoded, &context)?;
        let decoded = encoded.decode_with_context::<FileEntity>(
            &context,
            &DcProjectionPolicy::strict(),
        )?;
        assert!(
            decoded
                .metadata
                .environment
                .as_ref()
                .is_some_and(|value| Arc::ptr_eq(value, &environment))
        );
        encoded
            .decode::<FileEntity>(&DcProjectionPolicy::strict())
            .unwrap_err();
        let mut source = crate::payload::MemoryPayloadSource::new(Vec::new())?;
        let mut streamed = DcMstring::new();
        ensure!(
            entity
                .encode_with_payload_and_context(
                    &mut streamed,
                    &mut source,
                    &context
                )
                .is_err()
        );
        let mut streamed = DcMstring::new();
        entity.encode_record_to_writer_with_policy(
            &mut streamed.writer(),
            None,
            crate::encoding::BodyPolicy::Omit,
            &context,
        )?;
        assert_eq!(streamed, encoded);
        let mut written = DcMstring::new().into_bytes();
        entity.encode_record_to_writer_with_policy(
            &mut written,
            None,
            crate::encoding::BodyPolicy::Omit,
            &context,
        )?;
        assert_eq!(written, encoded.as_bytes());
        let mut source =
            crate::payload::MemoryPayloadSource::new(b"environment".to_vec())?;
        let mut streamed = DcMstring::new();
        entity.encode_with_payload_and_context(
            &mut streamed,
            &mut source,
            &context,
        )?;
        let mut written = Vec::new();
        entity.encode_to_writer_with_payload_and_context(
            &mut written,
            &mut source,
            &context,
        )?;
        assert_eq!(written, streamed.as_bytes());
        DcMstring::from_bytes(written)?;
        let json = entity.metadata.encode_json_with_context(&context)?;
        let decoded = FileMetadata::decode_json_with_context(json, &context)?;
        assert!(
            decoded
                .environment
                .as_ref()
                .is_some_and(|value| Arc::ptr_eq(value, &environment))
        );
        entity.metadata.environment = Some(Arc::new(EnvDescription {
            os: "different-observation".to_owned(),
            ..EnvDescription::default()
        }));
        let mut encoded = DcMstring::new();
        entity.encode_dc_mixed_with_context(&mut encoded, &context)?;
        assert_eq!(
            encoded.decode::<FileEntity>(&DcProjectionPolicy::strict())?,
            entity
        );
        let empty = FileMetadata::empty();
        assert_eq!(
            FileMetadata::decode_json_with_context(
                empty.encode_json_with_context(&context)?,
                &context
            )?,
            empty
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_metadata_source_preserving_environment_edit() -> Result<()> {
        use ctb_formats_dcstring::{
            DcMixedFields, DcProjectionPolicy, SharedValueContext,
        };
        let original_environment = Arc::new(EnvDescription {
            os: "original".to_owned(),
            ..EnvDescription::default()
        });
        let revised_environment = Arc::new(EnvDescription {
            os: "revised".to_owned(),
            ..EnvDescription::default()
        });
        let mut original = FileMetadata::empty();
        original.environment = Some(Arc::clone(&original_environment));
        let mut updated = original.clone();
        updated.environment = Some(Arc::clone(&revised_environment));
        let mut context = SharedValueContext::default();
        context.insert(
            "original.environment",
            Arc::clone(&original_environment),
        )?;
        let mut source = DcMstring::new();
        source.push_char(DcChar::from_short(321));
        original.encode_dc_field("environment", &mut source)?;
        let suffix_start = source.len();
        source.push_char(DcChar::from_short(600));
        source.push_binary_with_sha256(b"future metadata").unwrap();
        source.push_char(DcChar::from_short(322));
        let view = source.inspect::<FileMetadata>();
        assert!(view.diagnostic().is_some());
        let revised = view.replace_field("environment", &updated)?;
        let revised_view = revised.inspect::<FileMetadata>();
        let field = revised_view
            .fields()
            .iter()
            .find(|field| field.depth() == 1 && field.field() == "environment")
            .context("Missing environment annotation")?;
        assert_eq!(
            revised.as_bytes().get(field.range().end..),
            source.as_bytes().get(suffix_start..)
        );
        let mut source = DcMstring::new();
        original.encode_dc_mixed_with_context(&mut source, &context)?;
        let revised = source
            .inspect_with_context::<FileMetadata>(&context)
            .replace_field("environment", &updated)?;
        assert_eq!(
            revised.decode::<FileMetadata>(&DcProjectionPolicy::strict())?,
            updated
        );
        assert!(Arc::ptr_eq(
            &context.resolve::<EnvDescription>("original.environment")?,
            &original_environment
        ));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_native_metadata_and_raw_flags_dc_roundtrip() {
        ctb_formats_dcstring::assert_dc_roundtrip(&FileMetadata::empty())
            .unwrap();
        for source_os in [
            OsFamily::Darwin,
            OsFamily::FreeBSD,
            OsFamily::OpenBSD,
            OsFamily::NetBSD,
            OsFamily::DragonFly,
            OsFamily::Linux,
            OsFamily::Windows,
            OsFamily::Other,
        ] {
            let mut metadata = FileMetadata::empty();
            metadata.native = Some(NativeMetadata {
                source_os,
                values: std::collections::BTreeMap::from([
                    (
                        "unsigned.maximum".to_string(),
                        NativeMetadataValue::Unsigned(u64::MAX),
                    ),
                    (
                        "signed.minimum".to_string(),
                        NativeMetadataValue::Signed(i64::MIN),
                    ),
                    (
                        "signed.positive".to_string(),
                        NativeMetadataValue::Signed(1),
                    ),
                    (
                        "security.bytes".to_string(),
                        NativeMetadataValue::Bytes(vec![0, 255, 128, 1]),
                    ),
                    (
                        "empty.bytes".to_string(),
                        NativeMetadataValue::Bytes(Vec::new()),
                    ),
                ]),
            });
            metadata.platform_raw_flags =
                Some(PlatformRawFlags::from_raw(u64::MAX));
            metadata.push_warning("Native metadata could not be reproduced");
            ctb_formats_dcstring::assert_dc_roundtrip(&metadata).unwrap();
            let mut encoded = DcMstring::new();
            metadata.encode_dc_mixed(&mut encoded).unwrap();
            let tokens = encoded.to_dc_tokens().unwrap();
            assert_eq!(
                tokens.get(0..2),
                Some(
                    &[
                        DcChar::from_short(321).to_u128(),
                        DcChar::from_short(559).to_u128()
                    ][..]
                )
            );
            let decoded = encoded
                .decode::<FileMetadata>(
                    &ctb_formats_dcstring::DcProjectionPolicy::strict(),
                )
                .unwrap();
            assert_eq!(decoded.native.unwrap(), metadata.native.unwrap());
        }
    }

    #[crate::ctb_test]
    fn test_native_metadata_legacy_key_value_array() -> Result<()> {
        use ctb_formats_dcstring::DcProjectionPolicy;
        let mut source = DcMstring::new();
        source.push_char(DcChar::from_short(321));
        let encoding = ctb_formats_dcstring::DcKvMapEncoding::Legacy;
        encoding.encode_header(&mut source);
        "source_os".encode_dc_mixed(&mut source)?;
        source.push_char(DcChar::from_short(312));
        OsFamily::Other.encode_dc_mixed(&mut source)?;
        source.push_char(DcChar::from_short(312));
        "values".encode_dc_mixed(&mut source)?;
        source.push_char(DcChar::from_short(312));
        encoding.encode_header(&mut source);
        encoding.encode_end(&mut source);
        encoding.encode_end(&mut source);
        source.push_char(DcChar::from_short(322));
        let mut expected = FileMetadata::empty();
        expected.native = Some(NativeMetadata {
            source_os: OsFamily::Other,
            values: std::collections::BTreeMap::new(),
        });
        assert_eq!(
            source.decode::<FileMetadata>(&DcProjectionPolicy::strict())?,
            expected
        );
        let inspection = source.inspect::<FileMetadata>();
        assert!(
            !inspection.diagnostics().is_empty()
                && inspection
                    .diagnostics()
                    .iter()
                    .all(|d| d.error().to_string().starts_with("Deprecated")),
            "Expected only deprecation warnings, got: {:?}",
            inspection.diagnostics()
        );
        let updated = inspection.replace_field("native", &expected)?;
        assert_eq!(
            updated.decode::<FileMetadata>(&DcProjectionPolicy::strict())?,
            expected
        );
        assert_eq!(updated.as_bytes(), source.as_bytes());
        let tokens = updated.to_dc_tokens()?;
        assert_eq!(
            tokens.get(0..2),
            Some(
                &[
                    DcChar::from_short(321).to_u128(),
                    DcChar::from_short(313).to_u128()
                ][..]
            )
        );
        let mut changed = expected;
        changed
            .native
            .as_mut()
            .context("Missing native metadata")?
            .values
            .insert("added".to_owned(), NativeMetadataValue::Unsigned(42));
        let updated = inspection.replace_field("native", &changed)?;
        assert_eq!(
            updated.decode::<FileMetadata>(&DcProjectionPolicy::strict())?,
            changed
        );
        let tokens = updated.to_dc_tokens()?;
        assert_eq!(
            tokens.get(0..2),
            Some(
                &[
                    DcChar::from_short(321).to_u128(),
                    DcChar::from_short(313).to_u128()
                ][..]
            )
        );
        assert!(!tokens.contains(&DcChar::from_short(559).0));
        Ok(())
    }


    #[crate::ctb_test]
    fn test_birthtime_replication_policy() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"data").unwrap();
        let mut metadata = FileMetadata {
            native: None,
            mode: Some(0o600),
            uid: Some(0),
            gid: Some(0),
            timestamps: Some(FileTimestamps {
                atime_sec: 0,
                atime_nsec: 0,
                mtime_sec: 0,
                mtime_nsec: 0,
                ctime_sec: 0,
                ctime_nsec: 0,
                birthtime_sec: Some(-1),
                birthtime_nsec: Some(123),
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
        };
        metadata::check_metadata_replication(
            &path, &metadata, true, false, true,
        )
        .unwrap_err();
        metadata::check_metadata_replication(
            &path, &metadata, false, false, true,
        )
        .unwrap();
        if let Some(ref mut ts) = metadata.timestamps {
            ts.birthtime_sec = None;
        }
        metadata::check_metadata_replication(
            &path, &metadata, false, false, true,
        )
        .unwrap_err();
    }

    #[crate::ctb_test]
    fn test_apple_backup_timestamp_signed_seconds() -> Result<()> {
        use ctb_formats_dcstring::{
            DcChar, DcMixedEncode, DcMstring, DcProjectionPolicy,
        };

        for seconds in [
            None,
            Some(i64::MIN),
            Some(-1),
            Some(0),
            Some(1),
            Some(i64::MAX),
        ] {
            let apple = AppleMetadata {
                real_name: Some("backup".to_owned()),
                backup_timestamp_sec: seconds,
                ..Default::default()
            };
            ctb_formats_dcstring::assert_dc_document_roundtrip(&apple)?;
            let json = serde_json::to_string(&apple)?;
            assert_eq!(serde_json::from_str::<AppleMetadata>(&json)?, apple);
        }

        for framed in [false, true] {
            let mut source = DcMstring::new();
            source.push_char(DcChar::from_short(401));
            source.push_char(DcChar::from_short(399));
            if framed {
                source.push_char(DcChar::from_short(390));
                source.push_char(DcChar::from_u128(
                    FormatId::NsSinceEpoch
                        .dc_id()
                        .context("Missing date format")?,
                ));
            }
            (-1_i64).encode_dc_mixed(&mut source)?;
            if framed {
                source.push_char(DcChar::from_short(391));
            }
            source.push_char(DcChar::from_short(402));
            source
                .decode::<AppleMetadata>(&DcProjectionPolicy::strict())
                .unwrap_err();
        }
        Ok(())
    }


    #[cfg(not(any(unix, windows)))]
    #[crate::ctb_test]
    fn test_unsupported_fidelity_fails_explicitly() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("source");
        fs::write(&path, b"original").unwrap();
        assert!(FileEntity::from_filesystem(&path, None).is_err());
        assert!(read_and_hash_streams(&path).is_err());
        assert!(
            StreamName::from_bytes(b"invalid\xff")
                .to_os_string()
                .is_err()
        );
        let root = SandboxableDir::open(temp.path()).unwrap();
        assert!(
            root.commit_atomic_file(
                &root.root_fd(),
                "missing-temp",
                "source",
                crate::ExistingEntryPolicy::Replace
            )
            .is_err()
        );
        assert_eq!(fs::read(path).unwrap(), b"original");
    }

    #[crate::ctb_test]
    fn test_opaque_native_metadata_replication_policy() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"data").unwrap();
        let mut entity = FileEntity::from_filesystem(&path, None).unwrap();
        entity.metadata.native.as_mut().unwrap().values.insert(
            "future.attribute".to_owned(),
            metadata::NativeMetadataValue::Bytes(vec![0, 255, 128]),
        );
        metadata::check_metadata_replication(
            &path,
            &entity.metadata,
            true,
            false,
            true,
        )
        .unwrap_err();
        let warnings = metadata::check_metadata_replication(
            &path,
            &entity.metadata,
            false,
            false,
            true,
        )
        .unwrap();
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("future.attribute"))
        );
        entity.identity.relative_path = Some(std::path::PathBuf::from("file"));
        let destination = tempfile::tempdir().unwrap();
        let root = SandboxableDir::open(destination.path()).unwrap();
        let options = crate::materializer::MaterializeOptions {
            strict_lossless: false,
            existing_entry_policy:
                crate::sandboxable_dir::ExistingEntryPolicy::Replace,
            ..Default::default()
        };
        let mut payload =
            crate::MemoryPayloadSource::new(b"data".to_vec()).unwrap();
        let receipt = entity
            .materialize(Some(&mut payload), &root, &options)
            .unwrap();
        assert!(
            receipt
                .warnings
                .iter()
                .any(|warning| warning.contains("future.attribute"))
        );
        assert_eq!(fs::read(&receipt.destination_path).unwrap(), b"data");
        entity.metadata.warnings.extend(receipt.warnings);
        ctb_formats_dcstring::assert_dc_roundtrip(&entity.metadata).unwrap();
        let mut payload =
            crate::MemoryPayloadSource::new(b"data".to_vec()).unwrap();
        let receipt = entity
            .materialize(Some(&mut payload), &root, &options)
            .unwrap();
        assert_eq!(receipt.skipped_identical, cfg!(unix));
        assert!(
            receipt
                .warnings
                .iter()
                .any(|warning| warning.contains("future.attribute"))
        );
        let mut requested = entity.metadata.clone();
        requested.native = None;
        if let Some(timestamps) = requested.timestamps.as_mut() {
            timestamps.birthtime_sec = None;
            timestamps.birthtime_nsec = None;
        }
        let missing = destination.path().join("missing");
        let warnings = crate::materializer::apply_entity_metadata(
            &missing, None, &requested, false, false, false, true,
        )
        .unwrap();
        assert!(
            warnings.iter().any(
                |warning| warning.contains("Failed to set file timestamps")
            )
        );
        crate::materializer::apply_entity_metadata(
            &missing, None, &requested, false, false, true, true,
        )
        .unwrap_err();
        #[cfg(windows)]
        {
            requested.mode = Some(0o444);
            let warnings = crate::materializer::apply_entity_metadata(
                &missing, None, &requested, false, false, false, true,
            )
            .unwrap();
            assert!(
                warnings
                    .iter()
                    .any(|warning| warning.contains("read-only permissions"))
            );
            assert!(
                crate::materializer::apply_entity_metadata(
                    &missing, None, &requested, false, false, true, true,
                )
                .unwrap_err()
                .to_string()
                .contains("read-only permissions")
            );
        }
        metadata::check_metadata_replication(
            &temp.path().join("missing"),
            &entity.metadata,
            false,
            false,
            true,
        )
        .unwrap_err();
        let options = EntityAuditOptions {
            best_effort: false,
            ..Default::default()
        };
        assert!(audit_entity(&path, &entity, &options).unwrap().iter().any(
            |diff| matches!(diff, DiffKind::NativeMetadataMismatch { .. })
        ));
    }
}
