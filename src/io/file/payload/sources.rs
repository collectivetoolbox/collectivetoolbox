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

//! Disk, in-memory, streaming reader, and progress-wrapped [`PayloadSource`] implementations and SHA-256 stream hashing.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// A payload source reading from an on-disk file.
pub struct DiskPayloadSource {
    pub(super) path: PathBuf,
    pub(super) file: File,
    pub(super) size: u64,
    pub(super) extents: Vec<Extent>,
    pub(super) original_metadata: std::fs::Metadata,
    #[cfg(unix)]
    pub(super) orig_times: Option<(FileTime, FileTime)>,
    pub(super) opened_with_noatime: bool,
    pub(super) snapshot: Option<SourceSnapshot>,
    pub(super) warnings: Vec<String>,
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
}
