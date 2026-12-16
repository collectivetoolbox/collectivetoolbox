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

//! Unified file entities and polymorphic entity kinds.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::identity::{FileIdentity, FileOrigin, InodeKey};
use crate::link_path::LinkPath;
use crate::materializer::{MaterializeOptions, MaterializeReceipt};
use crate::metadata::{FileMetadata, FileTimestamps};
use crate::payload::{Extent, PayloadSource, get_file_extents};
use crate::sandboxable_dir::SandboxableDir;
use crate::streams::{AttachedStream, read_and_hash_streams};
use crate::sys_flags::query_file_flags;
use ctb_formats_dcstring::DcMixedEncode;
use filetime::FileTime;
use malachite::Natural;
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

mod fs_capture;
use fs_capture::*;

fn capture_file_extents(
    result: Result<Vec<Extent>>,
    size: u64,
    metadata: &mut FileMetadata,
) -> Vec<Extent> {
    match result {
        Ok(extents) => extents,
        Err(error) => {
            if !crate::payload::is_unsupported_extent_query_error(&error) {
                metadata.push_warning(format!(
                    "Failed to query file extents: {error:#}; logical bytes are retained as dense data, but sparse layout fidelity is unknown"
                ));
            }
            crate::payload::dense_extents_for_size(size)
        }
    }
}

/// The concrete filesystem or archive kind of a file entity.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 325, end = 326)]
pub enum FileEntityKind {
    /// A regular file with size, extents, and payload digest.
    #[dc(short = 358)]
    Regular {
        /// Logical file size in bytes.
        #[dc(short = 336)]
        size: u64,
        /// SHA-256 cryptographic digest of payload.
        #[serde(with = "crate::serde_helpers::hex_sha256")]
        #[dc(short = 368, checksum)]
        sha256: [u8; 32],
        /// True if any sparse extents (holes) exist.
        #[dc(short = 369)]
        is_sparse: bool,
        /// Discovered data and hole extents.
        #[dc(begin = 372, end = 373)]
        extents: Vec<Extent>,
    },
    /// A directory node.
    #[dc(short = 359)]
    Directory,
    /// A symbolic link pointing to raw target bytes.
    #[dc(short = 360)]
    Symlink {
        /// Exact target link path.
        #[dc(short = 339)]
        target: LinkPath,
    },
    /// A hardlink to an existing path or inode in the session.
    #[dc(short = 361)]
    Hardlink {
        /// Relative path to the original linked file.
        #[dc(short = 339)]
        target_relative_path: LinkPath,
    },
    /// A named pipe (FIFO).
    #[dc(short = 362)]
    Fifo,
    /// A character device node.
    #[dc(short = 363)]
    CharDevice {
        /// Major and minor device numbers.
        #[dc(short = 370)]
        rdev: u64,
    },
    /// A block device node.
    #[dc(short = 364)]
    BlockDevice {
        /// Major and minor device numbers.
        #[dc(short = 370)]
        rdev: u64,
    },
    /// A UNIX domain socket node.
    #[dc(short = 365)]
    Socket,
    /// A POSIX or Solaris Door descriptor node.
    #[dc(short = 366)]
    Door,
    /// A composite application or document bundle directory (e.g. .app, .pages).
    #[dc(short = 367)]
    Bundle {
        /// The recognized bundle extension or type.
        #[dc(short = 371)]
        bundle_type: String,
    },
    /// A file or directory node that was inaccessible, unreadable, or nonexistent.
    #[dc(short = 538)]
    Inaccessible,
}

/// Canonical categorical type of a file entity without payload details.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
pub enum FileEntityType {
    /// Regular file.
    #[dc(short = 358)]
    Regular,
    /// Directory node.
    #[dc(short = 359)]
    Directory,
    /// Symbolic link.
    #[dc(short = 360)]
    Symlink,
    /// Hardlink to an existing path or inode.
    #[dc(short = 361)]
    Hardlink,
    /// Named pipe (FIFO).
    #[dc(short = 362)]
    Fifo,
    /// Character device node.
    #[dc(short = 363)]
    CharDevice,
    /// Block device node.
    #[dc(short = 364)]
    BlockDevice,
    /// UNIX domain socket node.
    #[dc(short = 365)]
    Socket,
    /// Door descriptor node.
    #[dc(short = 366)]
    Door,
    /// Composite bundle directory.
    #[dc(short = 367)]
    Bundle,
    /// Inaccessible, unreadable, or missing file entity.
    #[dc(short = 538)]
    Inaccessible,
}

impl FileEntityType {
    /// Returns the canonical string representation matching the SQLite `kind` column.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Directory => "dir",
            Self::Symlink => "symlink",
            Self::Hardlink => "hardlink",
            Self::Fifo => "fifo",
            Self::CharDevice => "chardev",
            Self::BlockDevice => "blockdev",
            Self::Socket => "socket",
            Self::Door => "door",
            Self::Bundle => "bundle",
            Self::Inaccessible => "inaccessible",
        }
    }

    /// Parses a string specifier or alias into a `FileEntityType`.
    ///
    /// Supports find-style shorthand ("f", "d", "l", "h", "p", "c", "b", "s")
    /// as well as full type names and canonical names.
    pub fn parse(s: &str) -> Result<Self> {
        let trimmed = s.trim().to_lowercase();
        match trimmed.as_str() {
            "f" | "file" | "regular" => Ok(Self::Regular),
            "d" | "dir" | "directory" => Ok(Self::Directory),
            "l" | "symlink" | "link" => Ok(Self::Symlink),
            "h" | "hardlink" => Ok(Self::Hardlink),
            "p" | "fifo" | "pipe" => Ok(Self::Fifo),
            "c" | "char" | "chardev" | "character" => Ok(Self::CharDevice),
            "b" | "block" | "blockdev" => Ok(Self::BlockDevice),
            "s" | "socket" => Ok(Self::Socket),
            "door" => Ok(Self::Door),
            "bundle" => Ok(Self::Bundle),
            "inaccessible" | "error" | "unreadable" => Ok(Self::Inaccessible),
            other => anyhow::bail!(
                "Unknown file entity type '{other}'. Expected one of: file/f, \
                 dir/d, symlink/l, hardlink/h, fifo/p, chardev/c, blockdev/b, \
                 socket/s, door, bundle, inaccessible"
            ),
        }
    }
}

impl std::fmt::Display for FileEntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for FileEntityType {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl FileEntityKind {
    /// Returns the categorical entity type of this kind.
    #[must_use]
    pub const fn entity_type(&self) -> FileEntityType {
        match self {
            Self::Regular { .. } => FileEntityType::Regular,
            Self::Directory => FileEntityType::Directory,
            Self::Symlink { .. } => FileEntityType::Symlink,
            Self::Hardlink { .. } => FileEntityType::Hardlink,
            Self::Fifo => FileEntityType::Fifo,
            Self::CharDevice { .. } => FileEntityType::CharDevice,
            Self::BlockDevice { .. } => FileEntityType::BlockDevice,
            Self::Socket => FileEntityType::Socket,
            Self::Door => FileEntityType::Door,
            Self::Bundle { .. } => FileEntityType::Bundle,
            Self::Inaccessible => FileEntityType::Inaccessible,
        }
    }

    /// Returns the canonical string representation for this kind.
    #[must_use]
    pub const fn kind_str(&self) -> &'static str {
        self.entity_type().as_str()
    }
}

/// Canonical type alias for `FileEntity`.
pub type File = FileEntity;

/// A complete, self-describing file entity holding identity, metadata, streams,
/// and payload descriptor.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 317, end = 318)]
pub struct FileEntity {
    /// Multifaceted identity and origin.
    #[dc(nested = 319)]
    pub identity: FileIdentity,
    /// Standard POSIX and platform metadata.
    #[dc(nested = 321)]
    pub metadata: FileMetadata,
    /// Concrete entity kind and payload details.
    #[dc(nested = 325)]
    pub kind: FileEntityKind,
    /// Alternate data streams, resource forks, and security labels.
    #[dc(nested = 323)]
    pub streams: Vec<AttachedStream>,
}

/// A file record with primary data retained lazily when read from disk.
#[derive(Debug, Clone, PartialEq, Eq, ctb_formats_dcstring::DcMixed)]
#[dc(begin = 317, end = 318)]
pub struct FileEntityWithPayload {
    #[dc(flatten, nested = [319, 321, 325, 323])]
    pub entity: FileEntity,
    #[dc(392, default, omit_default)]
    pub payload: Option<ctb_formats_dcstring::LazyBinaryPayload>,
}

/// An error encountered when reading a file from disk, retaining the partial
/// or inaccessible entity for lossless error archival and diagnostics.
#[derive(Debug)]
pub struct FileReadError {
    /// The partial or inaccessible entity constructed up to the point of failure.
    pub entity: Box<FileEntity>,
    /// Underlying error cause.
    pub source: anyhow::Error,
}

impl std::fmt::Display for FileReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}",
            self.entity.identity.display_path(),
            self.source
        )
    }
}

impl std::error::Error for FileReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

impl FileEntity {
    /// Creates a placeholder `FileEntity` representing an unreadable, inaccessible,
    /// or nonexistent file.
    #[must_use]
    pub fn inaccessible(
        path: &Path,
        base_dir: Option<&Path>,
        error: impl Into<String>,
    ) -> Self {
        let err_msg = error.into();
        let relative_path = if let Some(base) = base_dir {
            match path.strip_prefix(base) {
                Ok(rel) if !rel.as_os_str().is_empty() => {
                    Some(rel.to_path_buf())
                }
                _ => path.file_name().map(PathBuf::from),
            }
        } else {
            path.file_name().map(PathBuf::from)
        };
        let enclosing_path = match base_dir {
            Some(base) => Some(base.to_path_buf()),
            None => path.parent().map(Path::to_path_buf),
        };

        let mut metadata = FileMetadata::empty();
        metadata.push_error(err_msg);

        Self {
            identity: FileIdentity {
                origin: FileOrigin::Filesystem {
                    key: InodeKey {
                        device_id: 0,
                        inode: Natural::from(0_u32),
                    },
                    canonical_path: path.to_path_buf(),
                },
                relative_path,
                enclosing_path,
                nlink: 0,
                hardlink_group: None,
            },
            metadata,
            kind: FileEntityKind::Inaccessible,
            streams: Vec::new(),
        }
    }

    /// Infallible read: inspects path, returning a `FileEntity` even if the file is inaccessible
    /// or unreadable, capturing any error on `metadata.errors`.
    pub fn from_filesystem_infallible(
        path: &Path,
        base_dir: Option<&Path>,
    ) -> Self {
        Self::from_filesystem_infallible_with_apple_options(
            path,
            base_dir,
            &crate::apple_double::AppleReadOptions::default(),
        )
    }

    /// Infallible read applying custom [`AppleReadOptions`].
    pub fn from_filesystem_infallible_with_apple_options(
        path: &Path,
        base_dir: Option<&Path>,
        apple_options: &crate::apple_double::AppleReadOptions,
    ) -> Self {
        match Self::from_filesystem_with_apple_options(
            path,
            base_dir,
            apple_options,
        ) {
            Ok(entity) => entity,
            Err(err) => {
                if let Some(read_err) = err.downcast_ref::<FileReadError>() {
                    *read_err.entity.clone()
                } else {
                    Self::inaccessible(path, base_dir, err.to_string())
                }
            }
        }
    }

    /// Infallibly inspects filesystem entry metadata without reading the payload.
    pub fn from_filesystem_metadata_only_infallible(
        path: &Path,
        base_dir: Option<&Path>,
    ) -> Self {
        Self::from_filesystem_metadata_only_infallible_with_apple_options(
            path,
            base_dir,
            &crate::apple_double::AppleReadOptions::default(),
        )
    }

    /// Infallibly inspects filesystem entry metadata applying custom [`AppleReadOptions`].
    pub fn from_filesystem_metadata_only_infallible_with_apple_options(
        path: &Path,
        base_dir: Option<&Path>,
        apple_options: &crate::apple_double::AppleReadOptions,
    ) -> Self {
        match Self::from_filesystem_metadata_only_with_apple_options(
            path,
            base_dir,
            apple_options,
        ) {
            Ok(entity) => entity,
            Err(err) => {
                if let Some(read_err) = err.downcast_ref::<FileReadError>() {
                    *read_err.entity.clone()
                } else {
                    Self::inaccessible(path, base_dir, err.to_string())
                }
            }
        }
    }

    /// Returns `true` if this entity was read without errors and is accessible.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.metadata.errors.is_empty()
            && !matches!(self.kind, FileEntityKind::Inaccessible)
    }

    /// Returns `true` if this entity contains recorded errors or is inaccessible.
    #[must_use]
    pub fn is_error(&self) -> bool {
        !self.is_ok()
    }

    /// Whether this entity represents an inaccessible, unreadable, or nonexistent file.
    #[must_use]
    pub const fn is_inaccessible(&self) -> bool {
        matches!(self.kind, FileEntityKind::Inaccessible)
    }

    /// Verifies that the entity has no recorded errors, returning `Err` if any exist.
    pub fn check_ok(&self) -> Result<&Self> {
        if let Some(first_err) = self.metadata.errors.first() {
            anyhow::bail!("Entity has recorded error: {first_err}");
        }
        if matches!(self.kind, FileEntityKind::Inaccessible) {
            anyhow::bail!("Entity is marked inaccessible");
        }
        Ok(self)
    }
    /// Returns a reference to the execution environment description, if attached.
    #[must_use]
    pub fn environment(&self) -> Option<&ctb_io_environment::EnvDescription> {
        self.metadata.environment()
    }

    /// Attaches a shared execution environment snapshot to this file entity and
    /// its attached streams.
    pub fn set_environment(
        &mut self,
        env: std::sync::Arc<ctb_io_environment::EnvDescription>,
    ) {
        self.metadata.set_environment(std::sync::Arc::clone(&env));
        for stream in &mut self.streams {
            stream.entity.set_environment(std::sync::Arc::clone(&env));
        }
    }

    /// Creates a `FileEntity` representing a FIFO such as stdin or a named pipe.
    #[must_use]
    pub fn from_fifo(name: Option<&str>) -> Self {
        let relative_path = name.map(PathBuf::from);

        Self {
            identity: FileIdentity {
                origin: FileOrigin::Fifo,
                relative_path,
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata::empty(),
            kind: FileEntityKind::Fifo,
            streams: Vec::new(),
        }
    }

    /// Alias for [`from_fifo`](Self::from_fifo) to represent streaming inputs.
    #[must_use]
    pub fn from_stream(name: Option<&str>) -> Self {
        Self::from_fifo(name)
    }

    /// Creates a synthetic regular `FileEntity` from raw byte content.
    #[must_use]
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        // Reason for fallback: usize length conversion cannot fail on standard
        // architectures, default to 0 on conversion failure.
        let size = u64::try_from(bytes.len()).unwrap_or(0);
        let sha256 = ctb_formats_checksum::sha256(&bytes);
        let extents = if size > 0 {
            vec![Extent::Data {
                offset: 0,
                length: size,
            }]
        } else {
            Vec::new()
        };
        Self {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: None,
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata::empty(),
            kind: FileEntityKind::Regular {
                size,
                sha256,
                is_sparse: false,
                extents,
            },
            streams: Vec::new(),
        }
    }

    /// Recursively strips in-memory stream payload bytes from all attached streams,
    /// retaining stream names, classifications, and entity metadata/digests.
    pub fn strip_stream_bodies(&mut self) {
        for stream in &mut self.streams {
            stream.strip_body();
        }
    }

    /// Creates a synthetic regular `FileEntity` from a String or string slice.
    #[must_use]
    pub fn from_string(content: impl Into<String>) -> Self {
        Self::from_vec(content.into().into_bytes())
    }

    /// Creates a synthetic regular `FileEntity` from a `DcString` or `DcStr`.
    #[must_use]
    pub fn from_dcs(dcs: impl AsRef<ctb_formats_dcstring::DcStr>) -> Self {
        Self::from_vec(dcs.as_ref().as_bytes().to_vec())
    }

    /// Serializes this `FileEntity` along with its file payload data (`Dc 392`),
    /// streaming the payload from `source` into a `DcMstring` buffer without
    /// buffering the entire payload into an intermediate vector.
    pub fn encode_with_payload(
        &self,
        mst: &mut ctb_formats_dcstring::DcMstring,
        source: &mut dyn crate::payload::PayloadSource,
    ) -> Result<()> {
        self.encode_with_payload_and_context(
            mst,
            source,
            &ctb_formats_dcstring::SharedValueContext::default(),
        )
    }

    /// Streams a payload using definitions provided by an explicit context.
    pub fn encode_with_payload_and_context(
        &self,
        mst: &mut ctb_formats_dcstring::DcMstring,
        source: &mut dyn crate::payload::PayloadSource,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> Result<()> {
        self.encode_record_to_writer_with_payload_and_context(
            &mut mst.writer(),
            source,
            context,
        )
    }

    /// Serializes this `FileEntity` along with its file payload data (`Dc 392`)
    /// directly to a `std::io::Write` stream, streaming from `source` without
    /// buffering either the document or payload in memory.
    pub fn encode_to_writer_with_payload<W: std::io::Write>(
        &self,
        writer: &mut W,
        source: &mut dyn crate::payload::PayloadSource,
    ) -> Result<()> {
        self.encode_to_writer_with_payload_and_context(
            writer,
            source,
            &ctb_formats_dcstring::SharedValueContext::default(),
        )
    }

    /// Streams a document and payload with explicit shared definitions.
    pub fn encode_to_writer_with_payload_and_context<W: std::io::Write>(
        &self,
        writer: &mut W,
        source: &mut dyn crate::payload::PayloadSource,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> Result<()> {
        writer.write_all(ctb_formats_dcstring::DcMstring::new().as_bytes())?;
        self.encode_record_to_writer_with_payload_and_context(
            writer, source, context,
        )
    }

    /// Streams a file record without a document header into a containing document.
    pub fn encode_record_to_writer_with_payload_and_context<
        W: std::io::Write,
    >(
        &self,
        writer: &mut W,
        source: &mut dyn crate::payload::PayloadSource,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> Result<()> {
        self.encode_record_to_writer_with_policy(
            writer,
            Some(source),
            crate::encoding::BodyPolicy::Include,
            context,
        )
    }

    /// Streams metadata and attached bodies without a primary file body.
    pub fn encode_record_to_writer_with_context<W: std::io::Write>(
        &self,
        writer: &mut W,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> Result<()> {
        self.encode_record_to_writer_with_policy(
            writer,
            None,
            crate::encoding::BodyPolicy::Include,
            context,
        )
    }

    pub fn encode_record_to_writer_with_policy(
        &self,
        writer: &mut dyn std::io::Write,
        source: Option<&mut dyn crate::payload::PayloadSource>,
        bodies: crate::encoding::BodyPolicy,
        context: &ctb_formats_dcstring::SharedValueContext,
    ) -> Result<()> {
        crate::encoding::encode_entity(
            self,
            writer,
            source,
            &crate::streams::FilesystemStreamSource,
            bodies,
            context,
        )
    }

    /// Materializes this entity onto the filesystem within a [`SandboxableDir`].
    pub fn materialize(
        &self,
        payload: Option<&mut dyn PayloadSource>,
        dest_dir: &SandboxableDir,
        options: &MaterializeOptions,
    ) -> Result<MaterializeReceipt> {
        crate::materializer::materialize_entity(
            self, payload, dest_dir, options,
        )
    }

    /// Materializes this entity onto the filesystem given a destination root path.
    pub fn materialize_at_path(
        &self,
        payload: Option<&mut dyn PayloadSource>,
        dest_root: &Path,
        options: &MaterializeOptions,
    ) -> Result<MaterializeReceipt> {
        crate::materializer::materialize_entity_at_path(
            self, payload, dest_root, options,
        )
    }

    /// Whether this entity is a regular file.
    #[must_use]
    pub const fn is_regular(&self) -> bool {
        matches!(self.kind, FileEntityKind::Regular { .. })
    }

    /// Whether this entity is a directory or bundle directory.
    #[must_use]
    pub const fn is_dir(&self) -> bool {
        matches!(
            self.kind,
            FileEntityKind::Directory | FileEntityKind::Bundle { .. }
        )
    }

    /// Whether this entity is a symbolic link.
    #[must_use]
    pub const fn is_symlink(&self) -> bool {
        matches!(self.kind, FileEntityKind::Symlink { .. })
    }

    /// Returns true if this file entity was captured or copied using `O_NOATIME`.
    #[must_use]
    pub fn used_noatime(&self) -> bool {
        self.metadata.used_noatime()
    }

    /// Returns the original enclosing directory if available.
    #[must_use]
    pub fn enclosing_path(&self) -> Option<&Path> {
        self.identity.enclosing_path.as_deref()
    }

    /// Returns the timestamp documenting when this file record was
    /// read/inspected from the filesystem (current as of).
    #[must_use]
    pub const fn is_current_as_of(&self) -> Option<SystemTime> {
        self.metadata.read_time
    }

    /// Returns the time when this file entity was read from the filesystem, if
    /// captured.
    #[must_use]
    pub const fn read_time(&self) -> Option<SystemTime> {
        self.metadata.read_time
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
    use std::fs;
    use std::path::PathBuf;


    #[crate::ctb_test]
    fn test_file_entity_dc_mixed_roundtrip() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("regular_file.txt");
        std::fs::write(&file_path, b"Hello DcMixed payload").unwrap();

        let mut entity = FileEntity::from_filesystem(&file_path, None).unwrap();
        // Clear in-memory / platform-specific skipped fields for pure canonical comparison
        entity.metadata.environment = None;
        entity.metadata.native = None;
        entity.metadata.platform_raw_flags =
            Some(crate::PlatformRawFlags::from_raw(0x42));

        // Include AppleMetadata with FinderInfo and ExtendedFinderInfo to test Mac metadata roundtrip
        entity.metadata.apple = Some(crate::AppleMetadata {
            finder_info: Some(crate::FinderInfo {
                file_type: "TEXT".to_string(),
                file_creator: "ttxt".to_string(),
                label: ctb_formats_apple_single_double::FinderLabel::from_index(
                    6,
                ),
                flags:
                    ctb_formats_apple_single_double::FinderFlags::from_raw_u16(
                        0x450D,
                    ),
                location: (10, 20),
                folder_id: 0,
                extended: Some(crate::ExtendedFinderInfo {
                    icon_id: -16455,
                    script: 1,
                    xflags:
                        ctb_formats_apple_single_double::ExtendedFlags::default(
                        ),
                    comment: 10,
                    put_away: 999,
                    scroll_position: None,
                }),
                window_bounds: Some([50, 60, 400, 500]),
            }),
            real_name: Some("regular_file.txt".to_string()),
            comment: Some("Test comment".to_string()),
            backup_timestamp_sec: Some(1_700_000_000),
            unrecognized_entries: Vec::new(),
        });

        // Add a semantic flag and an attached stream to test full representation
        let mut stream_entity = entity.clone();
        stream_entity.metadata.apple = None;
        entity
            .metadata
            .flags
            .get_or_insert_with(Vec::new)
            .push(crate::FileFlag::Hidden);
        entity.streams.push(crate::AttachedStream {
            name: Some(crate::StreamName::from_bytes(b"user.comment")),
            kind: crate::StreamKind::ExtendedAttribute,
            data: Some(b"roundtrip test".to_vec()),
            entity: Box::new(stream_entity),
            payload: None,
        });

        ctb_formats_dcstring::assert_dc_roundtrip(&entity)
            .expect("FileEntity DcMixed roundtrip failed");
        ctb_formats_dcstring::assert_dc_document_roundtrip(
            &crate::AppleMetadata {
                real_name: Some("regular_file.txt".to_owned()),
                finder_info: Some(crate::FinderInfo {
                    window_bounds: Some([50, 60, 400, 500]),
                    ..crate::FinderInfo::default()
                }),
                ..crate::AppleMetadata::default()
            },
        )
        .expect("Apple filename and rectangle syntax validation failed");
    }

    #[crate::ctb_test]
    fn test_file_synthetic_constructors() {
        let f_str = FileEntity::from_string("hello world");
        assert_eq!(f_str.identity.origin, FileOrigin::Synthetic);
        assert_eq!(f_str.kind.entity_type(), FileEntityType::Regular);
        if let FileEntityKind::Regular { size, .. } = f_str.kind {
            assert_eq!(size, 11);
        } else {
            panic!("Expected regular file kind");
        }

        let f_vec = FileEntity::from_vec(vec![1, 2, 3, 4]);
        assert_eq!(f_vec.identity.origin, FileOrigin::Synthetic);
        if let FileEntityKind::Regular { size, .. } = f_vec.kind {
            assert_eq!(size, 4);
        } else {
            panic!("Expected regular file kind");
        }

        let dcs = ctb_formats_dcstring::DcString::from_dcutf(b"test".to_vec())
            .unwrap();
        let f_dcs = FileEntity::from_dcs(&dcs);
        assert_eq!(f_dcs.identity.origin, FileOrigin::Synthetic);
    }

    #[crate::ctb_test]
    fn test_inaccessible_file_entity_handling() {
        let non_existent =
            PathBuf::from("/nonexistent/path/to/missing_file.txt");
        let res = FileEntity::from_filesystem(&non_existent, None);
        assert!(res.is_err());
        let err = res.unwrap_err();
        let read_err = err
            .downcast_ref::<FileReadError>()
            .expect("Expected FileReadError");
        assert!(read_err.entity.is_inaccessible());
        assert!(read_err.entity.is_error());
        assert!(!read_err.entity.is_ok());
        assert!(!read_err.entity.metadata.errors.is_empty());

        let infallible =
            FileEntity::from_filesystem_infallible(&non_existent, None);
        assert!(infallible.is_inaccessible());
        assert!(infallible.is_error());
        assert!(!infallible.is_ok());
        infallible.check_ok().unwrap_err();
        assert_eq!(infallible.kind.entity_type(), FileEntityType::Inaccessible);
    }

    #[crate::ctb_test]
    fn test_file_entity_errors_and_warnings_dc_roundtrip() {
        let path = PathBuf::from("test/error_item.dat");
        let mut entity =
            FileEntity::inaccessible(&path, None, "File cannot be accessed");
        entity
            .metadata
            .push_warning("Fidelity warning: extended attributes missing");
        entity
            .metadata
            .push_error("I/O error: permission denied while opening payload");

        assert!(entity.is_inaccessible());
        assert!(entity.is_error());
        assert_eq!(entity.metadata.warnings.len(), 1);
        assert_eq!(entity.metadata.errors.len(), 2);

        ctb_formats_dcstring::assert_dc_roundtrip(&entity)
            .expect("FileEntity with errors/warnings DcMixed roundtrip failed");
    }
}
