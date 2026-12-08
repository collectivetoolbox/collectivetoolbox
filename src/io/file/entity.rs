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

    /// Inspects an existing filesystem entry at `path` and builds a full `FileEntity`.
    ///
    /// If `base_dir` is provided, `identity.relative_path` is calculated relative
    /// to `base_dir`. Otherwise, it uses the entry's filename.
    pub fn from_filesystem(
        path: &Path,
        base_dir: Option<&Path>,
    ) -> Result<Self> {
        Self::from_filesystem_with_apple_options(
            path,
            base_dir,
            &crate::apple_double::AppleReadOptions::default(),
        )
    }

    /// Inspects an existing filesystem entry at `path` and builds a full `FileEntity`,
    /// applying custom [`AppleReadOptions`].
    pub fn from_filesystem_with_apple_options(
        path: &Path,
        base_dir: Option<&Path>,
        apple_options: &crate::apple_double::AppleReadOptions,
    ) -> Result<Self> {
        let mut entity =
            Self::from_filesystem_internal(path, base_dir, true, None)?;
        crate::apple_double::join_apple_double_or_single(
            &mut entity,
            path,
            base_dir,
            apple_options,
        )?;
        Ok(entity)
    }

    /// Inspects an existing filesystem entry at `path` and builds a `FileEntity`
    /// without reading or hashing the main file payload. Attached metadata and
    /// streams are still read and hashed in full.
    pub fn from_filesystem_metadata_only(
        path: &Path,
        base_dir: Option<&Path>,
    ) -> Result<Self> {
        Self::from_filesystem_metadata_only_with_apple_options(
            path,
            base_dir,
            &crate::apple_double::AppleReadOptions::default(),
        )
    }

    /// Inspects an existing filesystem entry at `path` and builds a `FileEntity`
    /// without reading or hashing payload bytes, applying custom [`AppleReadOptions`].
    pub fn from_filesystem_metadata_only_with_apple_options(
        path: &Path,
        base_dir: Option<&Path>,
        apple_options: &crate::apple_double::AppleReadOptions,
    ) -> Result<Self> {
        Self::from_filesystem_metadata_only_captured(
            path,
            base_dir,
            apple_options,
            None,
        )
    }

    /// Captures metadata with an optional physical source lifecycle binding.
    pub fn from_filesystem_metadata_only_captured(
        path: &Path,
        base_dir: Option<&Path>,
        apple_options: &crate::apple_double::AppleReadOptions,
        snapshot: Option<&crate::payload::SourceSnapshot>,
    ) -> Result<Self> {
        let mut entity =
            Self::from_filesystem_internal(path, base_dir, false, snapshot)?;
        crate::apple_double::join_apple_double_or_single_captured(
            &mut entity,
            path,
            base_dir,
            apple_options,
            snapshot,
        )?;
        Ok(entity)
    }

    #[cfg(not(any(unix, windows)))]
    fn from_filesystem_internal(
        path: &Path,
        _base_dir: Option<&Path>,
        _compute_hash: bool,
        _snapshot: Option<&crate::payload::SourceSnapshot>,
    ) -> Result<Self> {
        anyhow::bail!(
            "Lossless filesystem capture (native identity, security metadata, and streams) is not implemented on this platform: {}",
            path.display()
        )
    }

    #[cfg(windows)]
    fn from_filesystem_internal(
        path: &Path,
        base_dir: Option<&Path>,
        compute_hash: bool,
        _snapshot: Option<&crate::payload::SourceSnapshot>,
    ) -> Result<Self> {
        use std::os::windows::fs::MetadataExt;
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SPARSE_FILE,
        };

        let sym_meta = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(err) => {
                let entity = Self::inaccessible(
                    path,
                    base_dir,
                    format!("Failed to read metadata: {err}"),
                );
                return Err(anyhow::Error::new(FileReadError {
                    entity: Box::new(entity),
                    source: anyhow::Error::new(err).context(format!(
                        "Failed to read metadata for {}",
                        path.display()
                    )),
                }));
            }
        };

        let file_type = sym_meta.file_type();
        let file_attrs = sym_meta.file_attributes();
        let is_reparse = (file_attrs & FILE_ATTRIBUTE_REPARSE_POINT) != 0;
        let is_symlink = file_type.is_symlink() || is_reparse;

        let native_metadata =
            crate::metadata::capture_native_metadata(path, &sym_meta)?;
        let mut warnings = Vec::new();

        let (dev, ino) = match crate::identity::query_file_identity(path) {
            Ok(key) => (key.device_id, key.inode),
            Err(err) => {
                warnings.push(format!(
                    "Failed to query Windows file identity: {err}"
                ));
                (0, Natural::from(0_u32))
            }
        };

        let nlink = if let Some(
            crate::metadata::NativeMetadataValue::Unsigned(links),
        ) = native_metadata.values.get("link_count")
        {
            *links
        } else {
            1
        };

        let (atime_sec, atime_nsec) = system_time_to_unix(sym_meta.accessed());
        let (mtime_sec, mtime_nsec) = system_time_to_unix(sym_meta.modified());
        let (btime_sec, btime_nsec) = system_time_to_unix(sym_meta.created());
        let Some(crate::metadata::NativeMetadataValue::Signed(change_time)) =
            native_metadata.values.get("change_time")
        else {
            anyhow::bail!(
                "Windows capture omitted native change time for {}",
                path.display()
            );
        };
        let change_time =
            crate::metadata::windows::filetime_from_windows_ticks(
                *change_time,
            )?;

        let fs_info = crate::filesystem::query_filesystem_info(path, &sym_meta);

        let timestamps = FileTimestamps {
            atime_sec,
            atime_nsec,
            mtime_sec,
            mtime_nsec,
            ctime_sec: change_time.unix_seconds(),
            ctime_nsec: change_time.nanoseconds(),
            birthtime_sec: Some(btime_sec),
            birthtime_nsec: Some(btime_nsec),
            resolution_nsec: Some(fs_info.resolution_nsec),
        };

        let (flags, platform_raw) = query_file_flags(path, is_symlink)?;

        // Reason for fallback: Root or empty paths have no trailing filename component, represented by empty raw filename bytes.

        // Reason for fallback: When path cannot be stripped of base_dir prefix or is root, fall back to file name or empty PathBuf.
        let relative_path = if let Some(base) = base_dir {
            match path.strip_prefix(base) {
                Ok(rel) if !rel.as_os_str().is_empty() => rel.to_path_buf(),
                Ok(_) if sym_meta.is_dir() => PathBuf::new(),
                // Reason for fallback: File name or empty PathBuf when strip prefix fails.
                _ => path.file_name().map_or_else(PathBuf::new, PathBuf::from),
            }
        } else {
            // Reason for fallback: When no base_dir is specified, fall back to file name or empty PathBuf.
            path.file_name().map_or_else(PathBuf::new, PathBuf::from)
        };

        let read_time = Some(SystemTime::now());
        let canonical = canonicalize_entity_path(path, is_symlink);

        let enclosing_path = match base_dir {
            Some(base) => Some(base.to_path_buf()),
            None => path.parent().map(Path::to_path_buf),
        };

        let identity = FileIdentity {
            origin: FileOrigin::Filesystem {
                key: InodeKey {
                    device_id: dev,
                    inode: ino.clone(),
                },
                canonical_path: canonical,
            },
            relative_path: Some(relative_path),
            enclosing_path,
            nlink,
            hardlink_group: if nlink > 1 { Some(ino) } else { None },
        };

        let mut metadata = FileMetadata {
            native: Some(native_metadata),
            mode: None,
            uid: None,
            gid: None,
            timestamps: Some(timestamps),
            flags: Some(flags),
            platform_raw_flags: platform_raw,
            read_time,
            filesystem_type: Some(fs_info.fs_type),
            environment: Some(ctb_io_environment::capture_quick_arc()),
            apple: None,
            warnings,
            errors: Vec::new(),
        };

        let kind = if is_symlink {
            let target_bytes = if let Ok(target) = std::fs::read_link(path) {
                target.as_os_str().as_encoded_bytes().to_vec()
            } else if let Some(crate::metadata::NativeMetadataValue::Bytes(
                print_name,
            )) = metadata
                .native
                .as_ref()
                .and_then(|n| n.values.get("reparse.print_name"))
            {
                print_name.clone()
            } else if let Some(crate::metadata::NativeMetadataValue::Bytes(
                sub_name,
            )) = metadata
                .native
                .as_ref()
                .and_then(|n| n.values.get("reparse.substitute_name"))
            {
                sub_name.clone()
            } else {
                Vec::new()
            };
            FileEntityKind::Symlink {
                target: LinkPath::from_bytes(&target_bytes, cfg!(windows)),
            }
        } else if file_type.is_dir() {
            FileEntityKind::Directory
        } else {
            let size = sym_meta.len();
            let native_sparse = file_attrs & FILE_ATTRIBUTE_SPARSE_FILE != 0;
            let (extents, is_sparse, sha256) = match std::fs::File::open(path) {
                Ok(mut file) => {
                    let extents = capture_file_extents(
                        get_file_extents(&file, size),
                        size,
                        &mut metadata,
                    );
                    let is_sparse =
                        native_sparse || extents.iter().any(Extent::is_hole);
                    if native_sparse {
                        let has_sub_64k = extents.iter().any(|e| match e {
                            Extent::Hole { length, .. } => *length < 65_536,
                            Extent::Data { .. } => false,
                        });
                        if has_sub_64k {
                            metadata.push_warning(
                                "Windows NTFS sparse files allocate at 64KB granularity; sub-64KB holes cannot be physically deallocated on restoration".to_string(),
                            );
                        }
                    }
                    let sha256 = if compute_hash {
                        match crate::payload::hash_payload_stream(
                            &mut file, &extents, is_sparse, path,
                        ) {
                            Ok(hash) => hash,
                            Err(e) => {
                                metadata.push_error(format!(
                                    "Failed to read/hash payload: {e}"
                                ));
                                [0_u8; 32]
                            }
                        }
                    } else {
                        [0_u8; 32]
                    };
                    (extents, is_sparse, sha256)
                }
                Err(err) => {
                    metadata.push_error(format!(
                        "Failed to open file for hashing: {err}"
                    ));
                    (
                        vec![Extent::Data {
                            offset: 0,
                            length: size,
                        }],
                        native_sparse,
                        [0_u8; 32],
                    )
                }
            };

            FileEntityKind::Regular {
                size,
                sha256,
                is_sparse,
                extents,
            }
        };

        let streams = match read_and_hash_streams(path) {
            Ok(s) => s,
            Err(e) => {
                metadata.push_warning(format!(
                    "Failed to read attached streams: {e:#}"
                ));
                Vec::new()
            }
        };

        let entity = Self {
            identity,
            metadata,
            kind,
            streams,
        };

        if entity.is_error() {
            // Reason for fallback: generic error description when entity is inaccessible without recorded message strings
            let first_err =
                entity.metadata.errors.first().cloned().unwrap_or_else(|| {
                    "File entity is inaccessible".to_string()
                });
            return Err(anyhow::Error::new(FileReadError {
                entity: Box::new(entity),
                source: anyhow::anyhow!("{first_err}"),
            }));
        }

        Ok(entity)
    }

    #[cfg(unix)]
    fn from_filesystem_internal(
        path: &Path,
        base_dir: Option<&Path>,
        compute_hash: bool,
        snapshot: Option<&crate::payload::SourceSnapshot>,
    ) -> Result<Self> {
        let sym_meta = match std::fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(err) => {
                let entity = Self::inaccessible(
                    path,
                    base_dir,
                    format!("Failed to read metadata: {err}"),
                );
                return Err(anyhow::Error::new(FileReadError {
                    entity: Box::new(entity),
                    source: anyhow::Error::new(err).context(format!(
                        "Failed to read metadata for {}",
                        path.display()
                    )),
                }));
            }
        };

        let native_metadata =
            crate::metadata::capture_native_metadata(path, &sym_meta)?;

        let mut warnings = Vec::new();
        let is_symlink = sym_meta.file_type().is_symlink();
        let symlink_target = if is_symlink {
            let target_result = std::fs::read_link(path).with_context(|| {
                format!("Failed to read symlink target for {}", path.display())
            });
            if let Some(snapshot) = snapshot {
                snapshot.restore_symlink_access_time(&sym_meta)?;
            } else if let Err(error) =
                crate::metadata::restore_symlink_access_time(path, &sym_meta)
            {
                warnings.push(format!("Failed to restore source symlink timestamps after reading {}: {error:#}; inspection may have changed source metadata", path.display()));
            }
            let target = target_result?;
            Some(LinkPath::from_path(&target))
        } else {
            None
        };

        let file_type = sym_meta.file_type();
        let fs_info = crate::filesystem::query_filesystem_info(path, &sym_meta);

        #[cfg(unix)]
        let (dev, ino, nlink, mode, uid, gid, mut timestamps) = {
            let dev = sym_meta.dev();
            let ino = sym_meta.ino();
            let nlink = sym_meta.nlink();
            let mode = sym_meta.mode();
            let uid = sym_meta.uid();
            let gid = sym_meta.gid();
            let atime_sec = sym_meta.atime();
            let atime_nsec = u32::try_from(sym_meta.atime_nsec())
                .context("Failed to convert atime nanoseconds to u32")?;
            let mtime_sec = sym_meta.mtime();
            let mtime_nsec = u32::try_from(sym_meta.mtime_nsec())
                .context("Failed to convert mtime nanoseconds to u32")?;
            let ctime_sec = sym_meta.ctime();
            let ctime_nsec = u32::try_from(sym_meta.ctime_nsec())
                .context("Failed to convert ctime nanoseconds to u32")?;

            (
                dev,
                ino,
                nlink,
                mode,
                uid,
                gid,
                FileTimestamps {
                    atime_sec,
                    atime_nsec,
                    mtime_sec,
                    mtime_nsec,
                    ctime_sec,
                    ctime_nsec,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: Some(fs_info.resolution_nsec),
                },
            )
        };

        if let Some(birthtime) = crate::metadata::capture_birthtime(&sym_meta)?
        {
            timestamps.birthtime_sec = Some(birthtime.unix_seconds());
            timestamps.birthtime_nsec = Some(birthtime.nanoseconds());
        }
        #[cfg(target_os = "linux")]
        if is_symlink && timestamps.birthtime_sec.is_none() {
            use rustix::fs::{AtFlags, CWD, StatxFlags, statx};
            if let Ok(stat) =
                statx(CWD, path, AtFlags::SYMLINK_NOFOLLOW, StatxFlags::BTIME)
            {
                if (stat.stx_mask & StatxFlags::BTIME.bits()) != 0 {
                    timestamps.birthtime_sec = Some(stat.stx_btime.tv_sec);
                    timestamps.birthtime_nsec = Some(stat.stx_btime.tv_nsec);
                }
            }
        }

        let (flags, platform_raw) = query_file_flags(path, is_symlink)?;

        // Reason for fallback: Root or empty paths have no trailing filename component, represented by empty raw filename bytes.

        // Reason for fallback: When path cannot be stripped of base_dir prefix or is root, fall back to file name or empty PathBuf.
        let relative_path = if let Some(base) = base_dir {
            match path.strip_prefix(base) {
                Ok(rel) if !rel.as_os_str().is_empty() => rel.to_path_buf(),
                Ok(_) if sym_meta.is_dir() => PathBuf::new(),
                _ => path.file_name().map_or_else(PathBuf::new, PathBuf::from),
            }
        } else {
            path.file_name().map_or_else(PathBuf::new, PathBuf::from)
        };

        let read_time = Some(SystemTime::now());

        let canonical = canonicalize_entity_path(path, is_symlink);

        let enclosing_path = match base_dir {
            Some(base) => Some(base.to_path_buf()),
            None => path.parent().map(Path::to_path_buf),
        };

        let identity = FileIdentity {
            origin: FileOrigin::Filesystem {
                key: InodeKey {
                    device_id: dev,
                    inode: Natural::from(ino),
                },
                canonical_path: canonical,
            },
            relative_path: Some(relative_path),
            enclosing_path,
            nlink,
            hardlink_group: if nlink > 1 {
                Some(Natural::from(ino))
            } else {
                None
            },
        };

        let mut metadata = FileMetadata {
            native: Some(native_metadata),
            mode: Some(mode),
            uid: Some(uid),
            gid: Some(gid),
            timestamps: Some(timestamps),
            flags: Some(flags),
            platform_raw_flags: platform_raw,
            read_time,
            filesystem_type: Some(fs_info.fs_type),
            environment: Some(ctb_io_environment::capture_quick_arc()),
            apple: None,
            warnings,
            errors: Vec::new(),
        };

        #[cfg(unix)]
        let special_kind = if file_type.is_fifo() {
            Some(FileEntityKind::Fifo)
        } else if file_type.is_char_device() {
            Some(FileEntityKind::CharDevice {
                rdev: sym_meta.rdev(),
            })
        } else if file_type.is_block_device() {
            Some(FileEntityKind::BlockDevice {
                rdev: sym_meta.rdev(),
            })
        } else if file_type.is_socket() {
            Some(FileEntityKind::Socket)
        } else {
            None
        };
        #[cfg(not(unix))]
        let special_kind: Option<FileEntityKind> = None;

        // Determine entity kind
        let kind = if let Some(target) = symlink_target {
            FileEntityKind::Symlink { target }
        } else if file_type.is_dir() {
            if macos_bundle::is_package(path) {
                // Reason for fallback: package without an extension defaults to generic "bundle" type
                let bundle_type = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map_or_else(|| "bundle".to_string(), str::to_lowercase);
                FileEntityKind::Bundle { bundle_type }
            } else {
                FileEntityKind::Directory
            }
        } else if let Some(sk) = special_kind {
            sk
        } else if (mode & 0xF000) == 0xD000 {
            // S_IFDOOR
            FileEntityKind::Door
        } else {
            // Regular file: discover extents and compute SHA-256
            let size = sym_meta.len();
            #[cfg(target_os = "linux")]
            let open_res = {
                use std::os::unix::fs::OpenOptionsExt;
                let mut opts = std::fs::File::options();
                opts.read(true);
                opts.custom_flags(nix::libc::O_NOATIME);
                match opts.open(path) {
                    Ok(f) => Ok((f, true)),
                    Err(_) => std::fs::File::open(path).map(|f| (f, false)),
                }
            };
            #[cfg(not(target_os = "linux"))]
            let open_res = std::fs::File::open(path).map(|f| (f, false));

            let (extents, is_sparse, sha256) = match open_res {
                Ok((mut file, opened_with_noatime)) => {
                    let extents = capture_file_extents(
                        get_file_extents(&file, size),
                        size,
                        &mut metadata,
                    );
                    let is_sparse = extents.iter().any(Extent::is_hole);

                    let sha256 = if compute_hash {
                        match crate::payload::hash_payload_stream(
                            &mut file, &extents, is_sparse, path,
                        ) {
                            Ok(hash) => hash,
                            Err(e) => {
                                metadata.push_error(format!(
                                    "Failed to read/hash payload: {e}"
                                ));
                                [0_u8; 32]
                            }
                        }
                    } else {
                        [0_u8; 32]
                    };

                    metadata.set_used_noatime(opened_with_noatime);

                    #[cfg(unix)]
                    {
                        let orig_atime = FileTime::from_unix_time(
                            timestamps.atime_sec,
                            timestamps.atime_nsec,
                        );
                        let orig_mtime = FileTime::from_unix_time(
                            timestamps.mtime_sec,
                            timestamps.mtime_nsec,
                        );
                        match file.metadata() {
                            Ok(after_read) => {
                                if after_read.mtime() != orig_mtime.unix_seconds()
                                    || after_read.mtime_nsec() != i64::from(orig_mtime.nanoseconds())
                                    || after_read.len() != size
                                {
                                    metadata.push_error(format!("Source changed while reading {}; source timestamps were not overwritten", path.display()));
                                } else if !opened_with_noatime
                                    && (after_read.atime() != orig_atime.unix_seconds()
                                        || after_read.atime_nsec() != i64::from(orig_atime.nanoseconds()))
                                {
                                    if let Err(error) = crate::metadata::restore_open_file_access_time(&file, orig_atime, &sym_meta) {
                                        metadata.push_warning(format!("Failed to restore source timestamps after reading {}: {error}; inspection may have changed source metadata", path.display()));
                                    } else {
                                        match file.metadata() {
                                            Ok(restored) => {
                                                if restored.ctime() != after_read.ctime()
                                                    || restored.ctime_nsec() != after_read.ctime_nsec()
                                                {
                                                    metadata.push_warning(format!("Restoring source access time changed source change time on {}; Unix cannot restore change time", path.display()));
                                                }
                                            }
                                            Err(error) => metadata.push_warning(format!("Failed to verify source timestamp restoration on {}: {error}; source metadata preservation could not be verified", path.display())),
                                        }
                                    }
                                }
                            }
                            Err(error) => metadata.push_warning(format!("Failed to check source timestamps after reading {}: {error}; source metadata preservation could not be verified", path.display())),
                        }
                    }

                    (extents, is_sparse, sha256)
                }
                Err(err) => {
                    metadata.push_error(format!(
                        "Failed to open file for hashing: {err}"
                    ));
                    (
                        vec![Extent::Data {
                            offset: 0,
                            length: size,
                        }],
                        false,
                        [0_u8; 32],
                    )
                }
            };

            FileEntityKind::Regular {
                size,
                sha256,
                is_sparse,
                extents,
            }
        };

        let streams = match read_and_hash_streams(path) {
            Ok(s) => s,
            Err(e) => {
                metadata.push_warning(format!(
                    "Failed to read attached streams: {e}"
                ));
                Vec::new()
            }
        };

        #[cfg(unix)]
        if is_symlink {
            if let Some(snapshot) = snapshot {
                snapshot.restore_symlink_access_time(&sym_meta)?;
            } else if let Err(error) =
                crate::metadata::restore_symlink_access_time(path, &sym_meta)
            {
                metadata.push_warning(format!("Failed to restore source symlink timestamps after reading streams on {}: {error:#}; inspection may have changed source metadata", path.display()));
            }
        }

        let entity = Self {
            identity,
            metadata,
            kind,
            streams,
        };

        if entity.is_error() {
            // Reason for fallback: generic error description when entity is inaccessible without recorded message strings
            let first_err =
                entity.metadata.errors.first().cloned().unwrap_or_else(|| {
                    "File entity is inaccessible".to_string()
                });
            return Err(anyhow::Error::new(FileReadError {
                entity: Box::new(entity),
                source: anyhow::anyhow!("{first_err}"),
            }));
        }

        Ok(entity)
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

#[cfg(windows)]
fn system_time_to_unix(time: std::io::Result<SystemTime>) -> (i64, u32) {
    if let Ok(st) = time {
        if let Ok(duration) = st.duration_since(std::time::UNIX_EPOCH) {
            // Reason for fallback: SystemTime durations exceeding i64::MAX seconds clamp to i64::MAX to prevent overflow.
            let secs = i64::try_from(duration.as_secs()).unwrap_or(i64::MAX);
            let nsec = duration.subsec_nanos();
            (secs, nsec)
        } else if let Ok(duration) = std::time::UNIX_EPOCH.duration_since(st) {
            // Reason for fallback: Pre-epoch SystemTime durations exceeding i64::MAX seconds clamp to i64::MIN to prevent overflow.
            let secs = i64::try_from(duration.as_secs())
                .map_or(i64::MIN, |s| s.saturating_neg());
            let nsec = duration.subsec_nanos();
            (secs, nsec)
        } else {
            (0, 0)
        }
    } else {
        (0, 0)
    }
}

fn canonicalize_entity_path(path: &Path, is_symlink: bool) -> PathBuf {
    if is_symlink {
        // Reason for fallback: For symlinks (including dangling symlinks),
        // canonicalizing the symlink itself dereferences it (failing if
        // dangling) and mutates atime on Linux. Canonicalizing the parent
        // directory and appending the symlink's file name preserves the
        // symlink node itself without dereferencing. If the parent cannot
        // be canonicalized (e.g. permission limits on an ancestor), fall
        // back to the verbatim path.
        match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => {
                // Reason for fallback: retain verbatim path if parent canonicalization fails
                std::fs::canonicalize(p)
                    .map(|can_p| {
                        // Reason for fallback: retain canonicalized parent when path has no file_name
                        path.file_name().map_or_else(
                            || can_p.clone(),
                            |name| can_p.join(name),
                        )
                    })
                    .unwrap_or_else(|_| path.to_path_buf())
            }
            _ => {
                // Reason for fallback: retain verbatim path if current directory canonicalization fails
                std::fs::canonicalize(".")
                    .map(|can_p| {
                        // Reason for fallback: retain canonicalized parent when path has no file_name
                        path.file_name().map_or_else(
                            || can_p.clone(),
                            |name| can_p.join(name),
                        )
                    })
                    .unwrap_or_else(|_| path.to_path_buf())
            }
        }
    } else {
        // Reason for fallback: Existence is already guaranteed by
        // `symlink_metadata` at entry. If `canonicalize` fails (e.g. restricted
        // ancestor traversal permissions, sandboxed environments, or virtual
        // filesystems like `/proc`), retain the verbatim caller-supplied path
        // rather than failing ingestion of a valid file.
        // Reason for fallback: retain verbatim path if canonicalization fails
        std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    }
}

#[cfg(target_os = "macos")]
mod macos_bundle {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    #[repr(C)]
    struct __CFURL(std::ffi::c_void);
    #[repr(C)]
    struct __CFString(std::ffi::c_void);
    #[repr(C)]
    struct __CFError(std::ffi::c_void);

    type CFURLRef = *const __CFURL;
    type CFStringRef = *const __CFString;
    type CFErrorRef = *mut __CFError;
    type CFTypeRef = *const std::ffi::c_void;
    type Boolean = std::ffi::c_uchar;

    #[expect(
        unsafe_code,
        reason = "CoreFoundation FFI declarations require an unsafe extern block in Rust 2024"
    )]
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFURLIsPackageKey: CFStringRef;
        static kCFBooleanTrue: CFTypeRef;

        fn CFURLCreateFromFileSystemRepresentation(
            allocator: CFTypeRef,
            buffer: *const u8,
            buffer_len: isize,
            is_directory: Boolean,
        ) -> CFURLRef;

        fn CFURLCopyResourcePropertyForKey(
            url: CFURLRef,
            key: CFStringRef,
            property_value_type_ref_ptr: *mut CFTypeRef,
            error: *mut CFErrorRef,
        ) -> Boolean;

        fn CFRelease(cf: CFTypeRef);
    }

    /// Checks whether `path` is recognized by macOS LaunchServices / Finder as a
    /// package or bundle using `kCFURLIsPackageKey`.
    #[expect(
        unsafe_code,
        clippy::undocumented_unsafe_blocks,
        reason = "CoreFoundation FFI for package inspection"
    )]
    pub fn is_package(path: &Path) -> bool {
        let bytes = path.as_os_str().as_bytes();
        let Ok(len) = isize::try_from(bytes.len()) else {
            return false;
        };

        unsafe {
            let url = CFURLCreateFromFileSystemRepresentation(
                std::ptr::null(),
                bytes.as_ptr(),
                len,
                1, // is_directory = true
            );
            if url.is_null() {
                return false;
            }

            let mut value: CFTypeRef = std::ptr::null();
            let mut error: CFErrorRef = std::ptr::null_mut();
            let success = CFURLCopyResourcePropertyForKey(
                url,
                kCFURLIsPackageKey,
                &mut value,
                &mut error,
            );

            let is_pkg = success != 0 && value == kCFBooleanTrue;

            if !value.is_null() {
                CFRelease(value);
            }
            if !error.is_null() {
                CFRelease(error.cast());
            }
            CFRelease(url.cast());

            is_pkg
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod macos_bundle {
    use std::path::Path;

    #[inline]
    pub fn is_package(_path: &Path) -> bool {
        false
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
    fn test_from_filesystem_enclosing_path_and_read_time() {
        let temp_dir = tempfile::tempdir().unwrap();
        let base = temp_dir.path().join("enclosing_base");
        fs::create_dir_all(&base).unwrap();
        let sub = base.join("subdir");
        fs::create_dir_all(&sub).unwrap();
        let file_path = sub.join("sample.txt");
        fs::write(&file_path, b"Hello world").unwrap();

        let before = std::time::SystemTime::now();

        // 1. With base_dir
        let entity_with_base =
            FileEntity::from_filesystem(&file_path, Some(&base))
                .expect("read from filesystem with base_dir");
        assert_eq!(entity_with_base.enclosing_path(), Some(base.as_path()));
        assert_eq!(
            entity_with_base.identity.relative_path,
            Some(PathBuf::from("subdir/sample.txt"))
        );
        assert_eq!(
            entity_with_base.identity.full_original_path(),
            Some(file_path.clone())
        );
        let read_t1 = entity_with_base
            .is_current_as_of()
            .expect("read_time should be captured");
        assert!(read_t1 >= before);
        assert!(read_t1 <= std::time::SystemTime::now());

        // 2. Without base_dir (base_dir is None)
        let entity_no_base = FileEntity::from_filesystem(&file_path, None)
            .expect("read from filesystem without base_dir");
        assert_eq!(entity_no_base.enclosing_path(), Some(sub.as_path()));
        assert_eq!(
            entity_no_base.identity.relative_path,
            Some(PathBuf::from("sample.txt"))
        );
        assert_eq!(
            entity_no_base.identity.full_original_path(),
            Some(file_path)
        );
        assert!(entity_no_base.is_current_as_of().is_some());
    }

    #[crate::ctb_test]
    fn test_filesystem_type_and_resolution_captured_in_file_entity() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("test_file");
        fs::write(&path, b"test content").unwrap();

        let entity = FileEntity::from_filesystem(&path, None).unwrap();
        assert!(entity.metadata.filesystem_type.is_some());
        let fs_type = entity.metadata.filesystem_type.as_ref().unwrap();
        assert!(!fs_type.is_empty());

        assert!(
            entity
                .metadata
                .timestamps
                .as_ref()
                .and_then(|t| t.resolution_nsec)
                .is_some()
        );
        let res = entity
            .metadata
            .timestamps
            .as_ref()
            .unwrap()
            .resolution_nsec
            .unwrap();
        assert!(res > 0);
    }

    #[crate::ctb_test]
    fn test_symlink_timestamp_retention_on_read() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("target.txt");
        let link = temp.path().join("symlink.lnk");

        std::fs::write(&target, b"test payload").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).unwrap();

        #[cfg(unix)]
        {
            use filetime::{FileTime, set_symlink_file_times};
            let pre_meta = std::fs::symlink_metadata(&link).unwrap();
            let set_atime = FileTime::from_unix_time(1_700_000_000, 0);
            let set_mtime = FileTime::from_unix_time(1_700_000_100, 0);
            let (expected_atime_sec, expected_mtime_sec) =
                match set_symlink_file_times(&link, set_atime, set_mtime) {
                    Ok(()) => (1_700_000_000, 1_700_000_100),
                    Err(err)
                        if err.raw_os_error() == Some(nix::libc::ENOTSUP) =>
                    {
                        (
                            FileTime::from_last_access_time(&pre_meta)
                                .unix_seconds(),
                            FileTime::from_last_modification_time(&pre_meta)
                                .unix_seconds(),
                        )
                    }
                    Err(err) => panic!("set_symlink_file_times failed: {err}"),
                };

            // Read entity from filesystem; it inspects the link target
            let entity = FileEntity::from_filesystem(&link, None).unwrap();

            // Verify that timestamps on disk were restored
            let post_meta = std::fs::symlink_metadata(&link).unwrap();
            let post_atime = FileTime::from_last_access_time(&post_meta);
            assert_eq!(post_atime.unix_seconds(), expected_atime_sec);
            assert_eq!(
                entity.metadata.timestamps.as_ref().map(|t| t.mtime_sec),
                Some(expected_mtime_sec)
            );
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_metadata_only_captures_birthtime_and_streams() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("file");
        fs::write(&path, b"payload").unwrap();
        let expected_stream_bytes: Option<&[u8]> =
            match xattr::set(&path, "user.metadata", b"opaque bytes\xff") {
                Ok(()) => Some(b"opaque bytes\xff".as_slice()),
                Err(err)
                    if crate::streams::tests::is_pre_darwin8_without_named_xattrs()
                        && err.raw_os_error() == Some(nix::libc::ENOTSUP) =>
                {
                    match xattr::set(
                        &path,
                        "com.apple.ResourceFork",
                        b"opaque bytes\xff",
                    ) {
                        Ok(()) => Some(b"opaque bytes\xff".as_slice()),
                        Err(rerr)
                            if crate::streams::tests::is_rhapsody_without_hfs_forks()
                                && rerr.raw_os_error()
                                    == Some(nix::libc::ENOTSUP) =>
                        {
                            None
                        }
                        Err(rerr) => panic!("ResourceFork set failed: {rerr}"),
                    }
                }
                Err(err) => panic!("xattr::set failed: {err}"),
            };
        let before = fs::symlink_metadata(&path).unwrap();
        let entity =
            FileEntity::from_filesystem_metadata_only(&path, None).unwrap();
        let after = fs::symlink_metadata(&path).unwrap();
        assert_eq!(
            (after.ctime(), after.ctime_nsec()),
            (before.ctime(), before.ctime_nsec()),
            "Metadata-only capture must not rewrite unchanged source timestamps"
        );
        assert!(entity.metadata.native.is_some());
        let FileEntityKind::Regular {
            sha256, extents, ..
        } = &entity.kind
        else {
            panic!("Expected a regular file");
        };
        assert_eq!(*sha256, [0; 32]);
        assert!(!extents.is_empty());
        if let Some(expected_bytes) = expected_stream_bytes {
            assert_eq!(entity.streams[0].data.as_deref(), Some(expected_bytes));
        } else {
            assert!(entity.streams.is_empty());
        }
        if let Ok(created) = fs::symlink_metadata(&path).unwrap().created() {
            let time = filetime::FileTime::from_system_time(created);
            assert_eq!(
                entity
                    .metadata
                    .timestamps
                    .as_ref()
                    .and_then(|t| t.birthtime_sec),
                Some(time.unix_seconds())
            );
            assert_eq!(
                entity
                    .metadata
                    .timestamps
                    .as_ref()
                    .and_then(|t| t.birthtime_nsec),
                Some(time.nanoseconds())
            );
        }
        #[cfg(target_os = "linux")]
        assert!(
            entity
                .metadata
                .native
                .unwrap()
                .values
                .contains_key("statx.attributes_mask")
        );
    }

    #[crate::ctb_test]
    fn test_bundle_detection_and_environment_metadata() {
        let temp = tempfile::tempdir().unwrap();
        let app_dir = temp.path().join("Sample.app");
        std::fs::create_dir(&app_dir).unwrap();

        let entity = FileEntity::from_filesystem(&app_dir, None).unwrap();

        // On non-macOS platforms, .app directory must be classified as Directory, not Bundle
        #[cfg(not(target_os = "macos"))]
        assert_eq!(entity.kind, FileEntityKind::Directory);

        // Environment metadata must be recorded and accessible
        let env = entity.environment().expect("environment must be recorded");
        assert!(!env.os.is_empty());
        let _ = env.looks_like_gnustep();
    }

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

    #[crate::ctb_test]
    fn test_extent_capture_fallback_retains_semantic_warning() {
        let mut entity = FileEntity::from_vec(b"payload".to_vec());
        let error = std::io::Error::from(std::io::ErrorKind::Unsupported);
        let extents =
            capture_file_extents(Err(error.into()), 7, &mut entity.metadata);
        assert_eq!(
            extents,
            vec![Extent::Data {
                offset: 0,
                length: 7
            }]
        );
        assert_eq!(entity.metadata.warnings.len(), 1);
        assert!(
            entity.metadata.warnings[0]
                .contains("sparse layout fidelity is unknown")
        );
        assert!(entity.metadata.errors.is_empty());
        ctb_formats_dcstring::assert_dc_roundtrip(&entity).unwrap();
        let count = entity.metadata.warnings.len();
        assert_eq!(
            capture_file_extents(Ok(extents.clone()), 7, &mut entity.metadata),
            extents
        );
        assert_eq!(entity.metadata.warnings.len(), count);
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    #[expect(
        unsafe_code,
        reason = "DeviceIoControl uses a live file handle and live output count with no data buffers"
    )]
    fn test_windows_sparse_capture_records_extent_limit() {
        use std::os::windows::fs::MetadataExt;
        use std::os::windows::io::AsRawHandle;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sparse");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let mut returned = 0;
        // SAFETY: file is a live open handle, returned is a valid stack buffer, and FSCTL_SET_SPARSE requires no input or output data buffers.
        let success = unsafe {
            windows_sys::Win32::System::IO::DeviceIoControl(
                file.as_raw_handle(),
                windows_sys::Win32::System::Ioctl::FSCTL_SET_SPARSE,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        assert_ne!(success, 0, "{}", std::io::Error::last_os_error());
        file.set_len(4096).unwrap();
        drop(file);
        let entity = FileEntity::from_filesystem(&path, None).unwrap();
        let native_sparse = std::fs::metadata(&path).unwrap().file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SPARSE_FILE != 0;
        if native_sparse {
            assert!(matches!(
                entity.kind,
                FileEntityKind::Regular {
                    is_sparse: true,
                    ..
                }
            ));
            assert!(
                matches!(&entity.kind, FileEntityKind::Regular { extents, .. }
                if extents == &vec![Extent::Hole { offset: 0, length: 4096 }])
            );
            assert!(!entity.metadata.warnings.iter().any(|warning| {
                warning.contains("Failed to query file extents")
            }));
            assert!(
                entity
                    .metadata
                    .warnings
                    .iter()
                    .any(|warning| warning.contains("64KB granularity"))
            );
        } else {
            assert!(
                ctb_io_environment::is_wine(),
                "Native sparse control did not retain its attribute"
            );
            assert!(matches!(
                entity.kind,
                FileEntityKind::Regular {
                    is_sparse: false,
                    ..
                }
            ));
            let mut requested = FileEntity::from_vec(vec![0; 4096]);
            requested.identity.relative_path =
                Some(PathBuf::from("requested_sparse"));
            if let FileEntityKind::Regular {
                ref mut is_sparse, ..
            } = requested.kind
            {
                *is_sparse = true;
            }
            let mut payload =
                crate::MemoryPayloadSource::new(vec![0; 4096]).unwrap();
            let failure = requested
                .materialize_at_path(
                    Some(&mut payload),
                    directory.path(),
                    &crate::MaterializeOptions::default(),
                )
                .unwrap_err();
            assert!(format!("{failure:#}").contains("sparse"));
            assert!(!directory.path().join("requested_sparse").exists());
            ctb_formats_dcstring::assert_dc_roundtrip(&requested).unwrap();
        }
        let mut semantic_metadata = entity.metadata;
        semantic_metadata.environment = None;
        semantic_metadata.read_time = None;
        ctb_formats_dcstring::assert_dc_roundtrip(&semantic_metadata).unwrap();
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    #[expect(unsafe_code, reason = "DeviceIoControl uses live buffers")]
    fn test_windows_sparse_hole_allocation_semantics() {
        use std::io::{Seek, SeekFrom, Write};
        use std::os::windows::fs::MetadataExt;
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_SPARSE_FILE;
        use windows_sys::Win32::System::IO::DeviceIoControl;
        use windows_sys::Win32::System::Ioctl::{
            FILE_ZERO_DATA_INFORMATION, FSCTL_SET_SPARSE, FSCTL_SET_ZERO_DATA,
        };

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sparse_semantics");
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let mut returned = 0;
        // SAFETY: file is a live open handle, returned is a valid stack buffer, and FSCTL_SET_SPARSE requires no input or output data buffers.
        let success = unsafe {
            DeviceIoControl(
                file.as_raw_handle(),
                FSCTL_SET_SPARSE,
                std::ptr::null(),
                0,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        assert_ne!(success, 0);

        let total_size = 327_680_u64; // 5 * 64KB
        file.set_len(total_size).unwrap();

        file.seek(SeekFrom::Start(65_536)).unwrap();
        file.write_all(&[1_u8; 4096]).unwrap();
        file.seek(SeekFrom::Start(196_608)).unwrap();
        file.write_all(b"tail").unwrap();

        // Crucial NTFS invariant: flush buffered writes before punching holes,
        // otherwise deferred dirty cache page writeback on handle close will
        // reallocate the zeroed extent.
        file.sync_all().unwrap();

        for (start, end) in [
            (0_i64, 65_536_i64),
            (131_072_i64, 196_608_i64),
            (262_144_i64, 327_680_i64),
        ] {
            let zero_info = FILE_ZERO_DATA_INFORMATION {
                FileOffset: start,
                BeyondFinalZero: end,
            };
            let mut ret = 0;
            // SAFETY: file is a live open handle, zero_info points to a valid initialized FILE_ZERO_DATA_INFORMATION buffer of the specified size, and ret is a valid stack buffer.
            unsafe {
                DeviceIoControl(
                    file.as_raw_handle(),
                    FSCTL_SET_ZERO_DATA,
                    (&raw const zero_info).cast(),
                    u32::try_from(std::mem::size_of_val(&zero_info)).unwrap(),
                    std::ptr::null_mut(),
                    0,
                    &mut ret,
                    std::ptr::null_mut(),
                );
            }
        }
        drop(file);

        let file2 = std::fs::File::open(&path).unwrap();
        let extents = get_file_extents(&file2, total_size).unwrap();
        let native_sparse = std::fs::metadata(&path).unwrap().file_attributes()
            & FILE_ATTRIBUTE_SPARSE_FILE
            != 0;

        if native_sparse {
            // On native Windows NTFS, 64KB-aligned zeroed ranges persist as holes
            assert_eq!(
                extents,
                vec![
                    Extent::Hole {
                        offset: 0,
                        length: 65_536
                    },
                    Extent::Data {
                        offset: 65_536,
                        length: 65_536
                    },
                    Extent::Hole {
                        offset: 131_072,
                        length: 65_536
                    },
                    Extent::Data {
                        offset: 196_608,
                        length: 65_536
                    },
                    Extent::Hole {
                        offset: 262_144,
                        length: 65_536
                    },
                ]
            );
        } else {
            // On WINE, the sparse file attribute is not retained and files remain dense
            assert!(ctb_io_environment::is_wine());
            assert_eq!(
                extents,
                vec![Extent::Data {
                    offset: 0,
                    length: total_size
                }]
            );
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_partially_read_file_payload_failure() {
        use std::os::unix::fs::PermissionsExt;
        let temp_dir = tempfile::tempdir().expect("tempdir");
        let test_file = temp_dir.path().join("unreadable.bin");
        std::fs::write(&test_file, b"Confidential content")
            .expect("write test file");

        // Make file unreadable
        let perms = std::fs::Permissions::from_mode(0o000);
        std::fs::set_permissions(&test_file, perms).expect("chmod 000");

        let infallible =
            FileEntity::from_filesystem_infallible(&test_file, None);
        // Reset permissions so temp_dir cleanup succeeds
        let reset_perms = std::fs::Permissions::from_mode(0o644);
        let _ = std::fs::set_permissions(&test_file, reset_perms);

        // In root/container environments, open might succeed even with 000;
        // if unreadable, it captures payload failure while preserving Regular kind!
        if infallible.is_error() {
            assert!(matches!(
                infallible.kind,
                FileEntityKind::Regular { size: 20, .. }
            ));
            assert!(!infallible.metadata.errors.is_empty());
        }
    }
}
