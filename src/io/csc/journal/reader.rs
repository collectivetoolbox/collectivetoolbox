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

//! Sequential decoding and deserialization for journal archives and records.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::journal::scanner::{self, ReadMode};
use crate::journal::{
    JournalErrorRecord, JournalSessionRecord, JournalWarningRecord,
};
#[cfg(test)]
use crate::journal::{JournalErrorRecordPayload, JournalWarningRecordPayload};
use ctb_formats_checksum::Sha256Stream;
use ctb_formats_dcdata::dc;
use ctb_formats_dcstring::BinaryPayloadRef;
#[cfg(test)]
use ctb_formats_dcstring::{DcMixedEncode, DcMstring};
use ctb_io::file::{
    Extent, FileEntity, FileEntityKind, FileEntityWithPayload, PayloadSource,
};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

use crate::journal::stream::{
    ARCHIVE_MAGIC, JournalMagic, JournalWriter, ensure_clean_metadata,
};

pub struct JournalReader {
    pub(crate) file: File,
    pub session: JournalSessionRecord,
    pub members: Vec<FileEntityWithPayload>,
    pub errors: Vec<JournalErrorRecord>,
    pub warnings: Vec<JournalWarningRecord>,
    pub(crate) completed: bool,
    pub(crate) sequence: u64,
    pub(crate) valid_length: u64,
    pub(crate) is_legacy: bool,
}

impl JournalReader {
    pub fn new(file: File) -> Result<Self> {
        Self::read(
            file,
            ReadMode::Complete,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )
    }

    pub(crate) fn recover(file: File) -> Result<Self> {
        Self::read(
            file,
            ReadMode::Recover,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )
    }

    /// Continues encoding after the caller verifies and positions the output.
    #[cfg(test)]
    pub(crate) fn resume_writer<W: Write>(
        &self,
        writer: W,
    ) -> Result<JournalWriter<W>> {
        self.resume_writer_with_policy(writer, false)
    }

    /// Continues encoding after the caller verifies and positions the output,
    /// enforcing strict zero-caveat requirements when `strict` is enabled.
    pub(crate) fn resume_writer_with_policy<W: Write>(
        &self,
        writer: W,
        strict: bool,
    ) -> Result<JournalWriter<W>> {
        ensure!(
            !self.is_legacy,
            "Cannot resume a legacy CSC archive or journal"
        );
        ensure!(!self.is_completed(), "Cannot resume a completed archive");
        let has_disallowed_diagnostics = if strict {
            self.has_strict_diagnostics()
        } else {
            self.has_diagnostics()
        };
        ensure!(
            !has_disallowed_diagnostics,
            "Cannot resume an archive containing capture diagnostics"
        );
        for member in &self.members {
            ensure_clean_metadata(&member.entity)?;
        }
        JournalWriter::resume_output(
            writer,
            &self.session,
            self.sequence,
            false,
        )
    }

    /// Reads either header using the same record grammar and caller policy.
    pub fn read(
        mut file: File,
        mode: ReadMode,
        policy: &ctb_formats_dcstring::DcProjectionPolicy,
    ) -> Result<Self> {
        file.seek(SeekFrom::Start(0))?;
        let mut magic = [0_u8; 8];
        file.read_exact(&mut magic)?;
        if &magic == crate::journal::JOURNAL_MAGIC_V1 {
            return crate::journal::legacy::read_legacy_journal_reader(
                file, mode, policy,
            );
        }
        let expected_dcmm_version = if &magic == crate::journal::ARCHIVE_MAGIC_V1
            || &magic == crate::journal::JOURNAL_MAGIC_V4
        {
            ctb_formats_dcstring::DcmmVersion::V1
        } else if &magic == crate::journal::ARCHIVE_MAGIC_V2
            || &magic == crate::journal::JOURNAL_MAGIC_V5
        {
            ctb_formats_dcstring::DcmmVersion::V2
        } else if &magic == ARCHIVE_MAGIC
            || &magic == crate::journal::JOURNAL_MAGIC
        {
            ctb_formats_dcstring::DcmmVersion::V3
        } else {
            bail!("Unsupported CSC journal magic or version");
        };
        let is_legacy_magic =
            expected_dcmm_version != ctb_formats_dcstring::DcmmVersion::V3;
        let scanned = scanner::scan(file.try_clone()?, mode, policy)?;
        ensure!(
            scanned.dcmm_version == expected_dcmm_version,
            "CSC outer magic version does not match inner DcMixed format version"
        );
        Ok(Self {
            file,
            session: scanned.session,
            members: scanned.members,
            errors: scanned.errors,
            warnings: scanned.warnings,
            completed: scanned.completed,
            sequence: scanned.sequence,
            valid_length: scanned.valid_length,
            is_legacy: is_legacy_magic,
        })
    }

    pub fn payload(
        &self,
        member: &FileEntityWithPayload,
    ) -> Result<JournalPayload> {
        let FileEntityKind::Regular { size, extents, .. } = &member.entity.kind
        else {
            bail!("Only regular files have primary archive payloads");
        };
        let (file, resident, start, length) = match member
            .payload
            .as_ref()
            .map(|value| &value.0)
        {
            Some(BinaryPayloadRef::FileSpan {
                file_offset, len, ..
            }) => {
                (Some(self.file.try_clone()?), Vec::new(), *file_offset, *len)
            }
            Some(payload) => (
                None,
                payload
                    .as_resident_bytes()
                    .context("Missing resident binary data")?
                    .to_vec(),
                0,
                payload.len(),
            ),
            None => {
                ensure!(*size == 0, "Nonempty member is missing file data");
                (None, Vec::new(), 0, 0)
            }
        };
        ensure!(length == *size, "Archive payload size mismatch");
        ensure!(
            start.checked_add(length).is_some(),
            "Archive payload offset overflow"
        );
        Ok(JournalPayload {
            file,
            resident,
            start,
            length,
            position: 0,
            extents: extents.clone(),
        })
    }

    pub fn stream_payload(
        &self,
        stream: &ctb_io::file::AttachedStream,
    ) -> Result<JournalPayload> {
        let FileEntityKind::Regular { size, .. } = &stream.entity.kind else {
            bail!("Only regular streams have payloads");
        };
        let (file, resident, start, length) = match stream
            .payload
            .as_ref()
            .map(|value| &value.0)
        {
            Some(BinaryPayloadRef::FileSpan {
                file_offset, len, ..
            }) => {
                (Some(self.file.try_clone()?), Vec::new(), *file_offset, *len)
            }
            Some(payload) => (
                None,
                payload
                    .as_resident_bytes()
                    .context("Missing resident stream binary data")?
                    .to_vec(),
                0,
                payload.len(),
            ),
            None => {
                if let Some(bytes) = &stream.data {
                    (None, bytes.clone(), 0, u64::try_from(bytes.len())?)
                } else {
                    ensure!(
                        *size == 0,
                        "Nonempty stream is missing stream data"
                    );
                    (None, Vec::new(), 0, 0)
                }
            }
        };
        ensure!(length == *size, "Archive stream payload size mismatch");
        ensure!(
            start.checked_add(length).is_some(),
            "Archive stream payload offset overflow"
        );
        Ok(JournalPayload {
            file,
            resident,
            start,
            length,
            position: 0,
            extents: vec![Extent::Data { offset: 0, length }],
        })
    }

    pub fn verify(&self) -> Result<()> {
        ensure!(self.completed, "Archive is incomplete");
        self.verify_contents()
    }

    /// Verifies completion, payload integrity, and zero warnings of any kind,
    /// including inherent OS/filesystem timestamp caveats.
    pub fn verify_strict(&self) -> Result<()> {
        ensure!(self.completed, "Archive is incomplete");
        self.verify_contents_strict()
    }

    /// Requires a clean completed capture with all regular-file bodies present.
    pub fn verify_self_contained(&self) -> Result<()> {
        self.verify()?;
        self.require_payloads()
    }

    /// Requires a strictly lossless completed capture (zero platform caveats)
    /// with all regular-file bodies present.
    pub fn verify_self_contained_strict(&self) -> Result<()> {
        self.verify_strict()?;
        self.require_payloads()
    }

    pub(crate) fn verify_self_contained_prefix(&self) -> Result<()> {
        self.verify_contents()?;
        self.require_payloads()
    }

    pub(crate) fn verify_self_contained_prefix_strict(&self) -> Result<()> {
        self.verify_contents_strict()?;
        self.require_payloads()
    }

    fn require_payloads(&self) -> Result<()> {
        for member in &self.members {
            if let FileEntityKind::Regular { size, .. } = member.entity.kind {
                ensure!(
                    size == 0 || member.payload.is_some(),
                    "Nonempty member is missing file data"
                );
            }
        }
        Ok(())
    }

    pub fn is_completed(&self) -> bool {
        self.completed
    }

    pub fn has_diagnostics(&self) -> bool {
        !self.errors.is_empty()
            || self
                .warnings
                .iter()
                .any(|warning| !warning.is_platform_caveat())
            || self
                .members
                .iter()
                .any(|member| ensure_clean_metadata(&member.entity).is_err())
    }

    pub fn has_strict_diagnostics(&self) -> bool {
        self.has_diagnostics() || !self.warnings.is_empty()
    }

    /// Checks completion and structural/payload integrity, not capture success
    /// or authenticity.
    pub fn verify_integrity(&self) -> Result<()> {
        ensure!(self.completed, "Archive is incomplete");
        self.verify_payloads()
    }

    /// Checks structural and payload integrity for all committed members
    /// without requiring a completion marker or zero capture diagnostics.
    pub fn verify_recover(&self) -> Result<()> {
        self.verify_payloads()
    }

    pub(crate) fn verify_contents(&self) -> Result<()> {
        for member in &self.members {
            ensure_clean_metadata(&member.entity)?;
        }
        let non_caveat_warnings = self
            .warnings
            .iter()
            .filter(|warning| !warning.is_platform_caveat())
            .count();
        ensure!(
            self.errors.is_empty() && non_caveat_warnings == 0,
            "Journal capture has {} errors and {} warnings",
            self.errors.len(),
            non_caveat_warnings
        );
        self.verify_payloads()
    }

    pub(crate) fn verify_contents_strict(&self) -> Result<()> {
        for member in &self.members {
            ensure_clean_metadata(&member.entity)?;
        }
        ensure!(
            self.errors.is_empty() && self.warnings.is_empty(),
            "Journal capture has {} errors and {} warnings",
            self.errors.len(),
            self.warnings.len()
        );
        self.verify_payloads()
    }

    fn verify_payloads(&self) -> Result<()> {
        for member in &self.members {
            if let FileEntityKind::Regular {
                size,
                sha256,
                is_sparse,
                extents,
            } = &member.entity.kind
            {
                let mut end = 0_u64;
                for extent in extents {
                    ensure!(
                        extent.offset() == end && extent.length() > 0,
                        "Invalid archive extent map"
                    );
                    end = end
                        .checked_add(extent.length())
                        .context("Archive extent overflow")?;
                }
                ensure!(
                    end == *size,
                    "Archive extents do not cover the logical file"
                );
                ensure!(
                    *is_sparse == extents.iter().any(Extent::is_hole),
                    "Archive sparse flag mismatch"
                );
                if member.payload.is_some() || *size == 0 {
                    let mut payload = self.payload(member)?;
                    if let Some(BinaryPayloadRef::FileSpan {
                        checksum: Some(checksum),
                        ..
                    }) = member.payload.as_ref().map(|value| &value.0)
                    {
                        ensure!(
                            checksum.matches_reader(&mut payload, *size)?,
                            "Archive binary encapsulation checksum mismatch"
                        );
                        payload.seek(SeekFrom::Start(0))?;
                    }
                    let mut digest = Sha256Stream::new();
                    ensure!(
                        std::io::copy(&mut payload, &mut digest)? == *size,
                        "Truncated archive payload"
                    );
                    ensure!(
                        digest.finalize() == *sha256,
                        "Archive file checksum mismatch"
                    );
                }
            } else {
                ensure!(
                    member.payload.is_none(),
                    "Non-regular member has primary file data"
                );
            }
            self.verify_streams(&member.entity)?;
        }
        Ok(())
    }

    fn verify_streams(&self, entity: &FileEntity) -> Result<()> {
        for stream in &entity.streams {
            if let FileEntityKind::Regular { size, sha256, .. } =
                &stream.entity.kind
            {
                if stream.payload.is_some()
                    || stream.data.is_some()
                    || *size == 0
                {
                    let mut payload = self.stream_payload(stream)?;
                    let mut digest = Sha256Stream::new();
                    ensure!(
                        std::io::copy(&mut payload, &mut digest)? == *size,
                        "Truncated archive stream payload"
                    );
                    ensure!(
                        digest.finalize() == *sha256,
                        "Archive stream checksum mismatch"
                    );
                } else {
                    bail!(
                        "Archive is missing attached stream data for {:?}",
                        stream.to_string_lossy()
                    );
                }
            }
            self.verify_streams(&stream.entity)?;
        }
        Ok(())
    }
}

pub struct JournalPayload {
    file: Option<File>,
    resident: Vec<u8>,
    start: u64,
    length: u64,
    position: u64,
    extents: Vec<Extent>,
}

impl ctb_io::file::streams::AttachedStreamSource for JournalReader {
    fn open<'source>(
        &'source self,
        stream: &'source ctb_io::file::AttachedStream,
    ) -> Result<Box<dyn Read + Send + 'source>> {
        Ok(Box::new(self.stream_payload(stream)?))
    }
}

impl Read for JournalPayload {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let remaining =
            self.length.checked_sub(self.position).ok_or_else(|| {
                std::io::Error::other("Archive reader position out of bounds")
            })?;
        let count =
            usize::try_from(remaining.min(
                u64::try_from(buffer.len()).map_err(std::io::Error::other)?,
            ))
            .map_err(std::io::Error::other)?;
        let target = buffer.get_mut(..count).ok_or_else(|| {
            std::io::Error::other("Invalid archive read buffer")
        })?;
        let read = if let Some(file) = &mut self.file {
            file.seek(SeekFrom::Start(
                self.start.checked_add(self.position).ok_or_else(|| {
                    std::io::Error::other("Archive offset overflow")
                })?,
            ))?;
            file.read(target)?
        } else {
            let position = usize::try_from(self.position)
                .map_err(std::io::Error::other)?;
            let mut source =
                self.resident.get(position..).ok_or_else(|| {
                    std::io::Error::other("Archive inline offset out of bounds")
                })?;
            source.read(target)?
        };
        self.position = self
            .position
            .checked_add(u64::try_from(read).map_err(std::io::Error::other)?)
            .ok_or_else(|| {
                std::io::Error::other("Archive position overflow")
            })?;
        Ok(read)
    }
}

impl Seek for JournalPayload {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        let next = match position {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::Current(offset) => {
                self.position.checked_add_signed(offset)
            }
            SeekFrom::End(offset) => self.length.checked_add_signed(offset),
        }
        .filter(|offset| *offset <= self.length)
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Seek outside archive member",
            )
        })?;
        self.position = next;
        Ok(next)
    }
}

impl PayloadSource for JournalPayload {
    fn total_size(&self) -> u64 {
        self.length
    }
    fn extents(&self) -> &[Extent] {
        &self.extents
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
    #[crate::ctb_test]
    fn common_reader_verifies_optional_bodies_under_either_magic() -> Result<()>
    {
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: "output".into(),
            origin_platform: 1,
            environment: None,
        };
        for magic in [JournalMagic::JournalV6, JournalMagic::ArchiveV3] {
            for include_body in [false, true] {
                let entity = FileEntity::from_vec(b"body".to_vec());
                let mut writer =
                    JournalWriter::new(Vec::new(), &session, magic)?;
                if include_body {
                    let mut source =
                        MemoryPayloadSource::new(b"body".to_vec())?;
                    writer.write_entity(&entity, Some(&mut source))?;
                } else {
                    writer.write_entity(&entity, None)?;
                }
                let reader =
                    JournalReader::new(archive_file(&writer.finish()?)?)?;
                reader.verify()?;
                ensure!(reader.verify_self_contained().is_ok() == include_body);
            }
            let mut entity = FileEntity::from_vec(b"metadata-only".to_vec());
            let mut stream = ctb_io::file::AttachedStream::from_data(
                None,
                ctb_io::file::StreamKind::infer_from_name(b"stream"),
                b"original".to_vec(),
            )?;
            stream.data = Some(b"modified".to_vec());
            entity.streams.push(stream);
            let mut writer = JournalWriter::new(Vec::new(), &session, magic)?;
            writer.write_batch(&[entity], |_| Ok(()))?;
            let reader = JournalReader::new(archive_file(&writer.finish()?)?)?;
            ensure!(
                reader.verify().is_err(),
                "Metadata-only verification skipped attached stream integrity"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_rejects_truncated_records_after_completion() -> Result<()> {
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: "archive.cscarchive".into(),
            origin_platform: u32::from(crate::journal::current_platform()),
            environment: None,
        };
        let bytes =
            JournalWriter::new(Vec::new(), &session, JournalMagic::ArchiveV3)?
                .finish()?;
        let mut marker = DcMstring::new();
        marker.push_char(dc::DC_BEGIN_CHECKSUMMED_SECTION);
        for length in 1..=marker.payload_bytes().len() {
            let mut file = tempfile::tempfile()?;
            file.write_all(&bytes)?;
            file.write_all(
                marker
                    .payload_bytes()
                    .get(..length)
                    .context("Invalid test marker prefix")?,
            )?;
            let recovered = JournalReader::recover(file.try_clone()?)?;
            ensure!(
                !recovered.is_completed(),
                "Recovery presented a partial trailing record as completed"
            );
            ensure!(
                JournalReader::new(file).is_err(),
                "Strict read accepted trailing marker bytes"
            );
        }
        Ok(())
    }

    use super::*;
    use crate::journal::stream::{ObservedSink, VerifiedSource};
    use ctb_io::file::MemoryPayloadSource;

    #[crate::ctb_test]
    fn large_attached_stream_is_lazy_and_source_independent() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("stream-source");
        let archive = temporary.path().join("archive");
        let bytes = vec![0x5a_u8; 2 * 1024 * 1024];
        std::fs::write(&source, &bytes)?;
        let mut entity = FileEntity::from_vec(Vec::new());
        entity.streams.push(ctb_io::file::AttachedStream::from_file(
            Some(ctb_io::file::StreamName::from_str("user.large")),
            ctb_io::file::StreamKind::ExtendedAttribute,
            &source,
        )?);
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: archive.clone(),
            origin_platform: 1,
            environment: None,
        };
        let mut writer = JournalWriter::new(
            File::create(&archive)?,
            &session,
            JournalMagic::ArchiveV3,
        )?;
        writer.write_entity(&entity, None)?;
        drop(writer.finish()?);
        std::fs::remove_file(&source)?;
        let reader = JournalReader::new(File::open(&archive)?)?;
        reader.verify_self_contained()?;
        let stream = reader
            .members
            .first()
            .context("Missing archive member")?
            .entity
            .streams
            .first()
            .context("Missing stream")?;
        ensure!(stream.data.is_none());
        ensure!(matches!(
            stream.payload.as_ref().map(|payload| &payload.0),
            Some(BinaryPayloadRef::FileSpan { .. })
        ));
        let mut payload = reader.stream_payload(stream)?;
        let mut digest = Sha256Stream::new();
        ensure!(
            std::io::copy(&mut payload, &mut digest)?
                == u64::try_from(bytes.len())?
        );
        ensure!(digest.finalize() == ctb_formats_checksum::sha256(&bytes));
        Ok(())
    }

    fn diagnostic_writer() -> Result<JournalWriter<Vec<u8>>> {
        JournalWriter::new(
            Vec::new(),
            &JournalSessionRecord {
                sources: Vec::new(),
                destination: "-".into(),
                origin_platform: u32::from(crate::journal::current_platform()),
                environment: None,
            },
            JournalMagic::ArchiveV3,
        )
    }

    fn archive_file(bytes: &[u8]) -> Result<File> {
        let mut file = tempfile::tempfile()?;
        file.write_all(bytes)?;
        Ok(file)
    }

    #[crate::ctb_test]
    fn archive_resume_writer_preserves_bytes_and_refuses_completion()
    -> Result<()> {
        let mut writer = diagnostic_writer()?;
        let entity = FileEntity::from_vec(b"payload".to_vec());
        let mut source = MemoryPayloadSource::new(b"payload".to_vec())?;
        writer.write_entity(&entity, Some(&mut source))?;
        let prefix = writer.output_mut().clone();
        let recovered = JournalReader::recover(archive_file(&prefix)?)?;
        let mut resumed = recovered.resume_writer(prefix)?;
        ensure!(resumed.sequence() == 1);
        for output in [&mut writer, &mut resumed] {
            let mut source = MemoryPayloadSource::new(b"payload".to_vec())?;
            output.write_entity(&entity, Some(&mut source))?;
        }
        let bytes = resumed.finish()?;
        ensure!(bytes == writer.finish()?);
        let archive = JournalReader::new(archive_file(&bytes)?)?;
        archive.verify()?;
        ensure!(archive.members.len() == 2 && archive.sequence == 2);
        ensure!(archive.resume_writer(Vec::new()).is_err());
        Ok(())
    }

    fn error_record() -> JournalErrorRecord {
        let path = std::path::Path::new("unread").join("source");
        JournalErrorRecord {
            raw_path: path.as_os_str().as_encoded_bytes().to_vec(),
            path,
            stage: crate::journal::JournalErrorStage::PayloadRead,
            error_message: "injected diagnostic failure".into(),
            os_error: Some(-5),
            timestamp_sec: -17,
        }
    }

    fn warning_record() -> JournalWarningRecord {
        JournalWarningRecord {
            code: "capture-caveat".into(),
            message: "injected warning: retained detail".into(),
            timestamp_sec: -23,
        }
    }

    #[crate::ctb_test]
    fn archive_diagnostics_roundtrip_integrity_and_resume_refusal() -> Result<()>
    {
        let mut error = error_record();
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            error.path =
                std::ffi::OsString::from_vec(b"unread/\xff".to_vec()).into();
            error.raw_path = error.path.as_os_str().as_encoded_bytes().to_vec();
        }
        let warning = warning_record();
        let mut writer = diagnostic_writer()?;
        writer.record_error(&error)?;
        writer.record_warning(&warning)?;
        let entity = FileEntity::from_vec(b"good".to_vec());
        let mut source = MemoryPayloadSource::new(b"good".to_vec())?;
        writer.write_entity(&entity, Some(&mut source))?;
        ensure!(writer.sequence() == 1 && !writer.is_failed());
        let prefix = writer.output_mut().clone();
        let recovered = JournalReader::recover(archive_file(&prefix)?)?;
        ensure!(!recovered.is_completed() && recovered.sequence == 1);
        ensure!(recovered.verify_contents().is_err());
        ensure!(recovered.resume_writer(Vec::new()).is_err());
        let bytes = writer.finish()?;
        let archive = JournalReader::new(archive_file(&bytes)?)?;
        ensure!(archive.is_completed() && archive.has_diagnostics());
        ensure!(
            archive.errors == vec![error] && archive.warnings == vec![warning]
        );
        ensure!(archive.members.len() == 1 && archive.sequence == 1);
        archive.verify_integrity()?;
        ensure!(archive.verify().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_warning_only_is_not_clean() -> Result<()> {
        let mut writer = diagnostic_writer()?;
        writer.record_warning(&warning_record())?;
        let archive = JournalReader::new(archive_file(&writer.finish()?)?)?;
        archive.verify_integrity()?;
        ensure!(archive.errors.is_empty() && archive.warnings.len() == 1);
        ensure!(archive.verify().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_platform_caveat_warning_passes_default_verify_and_fails_strict()
    -> Result<()> {
        let mut writer = diagnostic_writer()?;
        let caveat = JournalWarningRecord {
            code: "FileReadWarning".to_owned(),
            message: "Restoring source access time changed source change time on /tmp/data; Unix cannot restore change time".to_owned(),
            timestamp_sec: 1,
        };
        ensure!(caveat.is_platform_caveat());
        writer.record_warning(&caveat)?;
        let prefix = writer.output_mut().clone();
        let recovered = JournalReader::recover(archive_file(&prefix)?)?;
        recovered.verify_contents()?;
        ensure!(recovered.verify_contents_strict().is_err());
        ensure!(
            recovered
                .resume_writer_with_policy(Vec::new(), false)
                .is_ok()
        );
        ensure!(
            recovered
                .resume_writer_with_policy(Vec::new(), true)
                .is_err()
        );
        let archive = JournalReader::new(archive_file(&writer.finish()?)?)?;
        ensure!(!archive.has_diagnostics() && archive.has_strict_diagnostics());
        archive.verify()?;
        archive.verify_self_contained()?;
        ensure!(archive.verify_strict().is_err());
        ensure!(archive.verify_self_contained_strict().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_committed_invalid_diagnostic_decode_is_not_recoverable()
    -> Result<()> {
        let mut writer = diagnostic_writer()?;
        writer.transaction(
            |output, _| {
                let payload = JournalErrorRecordPayload::new(
                    "source".into(),
                    256_u64 << 32,
                    "bad stage".into(),
                    0,
                );
                let mut record = DcMstring::new();
                payload.encode_dc_mixed(&mut record)?;
                output.write_all(record.payload_bytes())?;
                Ok(())
            },
            |_| Ok(()),
        )?;
        let bytes = writer.finish()?;
        ensure!(JournalReader::new(archive_file(&bytes)?).is_err());
        ensure!(JournalReader::recover(archive_file(&bytes)?).is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_legacy_metadata_error_is_capture_failure_not_corruption()
    -> Result<()> {
        let mut entity = FileEntity::from_vec(Vec::new());
        entity.metadata.errors.push("unread metadata".into());
        let mut writer = diagnostic_writer()?;
        writer.write_record(|output, _| {
            let mut record = DcMstring::new();
            entity.encode_dc_mixed(&mut record)?;
            output.write_all(record.payload_bytes())?;
            Ok(())
        })?;
        let archive = JournalReader::new(archive_file(&writer.finish()?)?)?;
        archive.verify_integrity()?;
        ensure!(archive.verify().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_top_level_diagnostics_do_not_claim_authentication() -> Result<()>
    {
        let mut writer = diagnostic_writer()?;
        writer.record_error(&error_record())?;
        let mut bytes = writer.finish()?;
        let position = bytes
            .windows(b"injected".len())
            .position(|part| part == b"injected")
            .context("Missing diagnostic message")?;
        *bytes.get_mut(position).context("Missing corruption byte")? = b'X';
        let reader = JournalReader::new(archive_file(&bytes)?)?;
        ensure!(
            reader
                .errors
                .first()
                .context("Missing diagnostic")?
                .error_message
                .starts_with('X')
        );
        reader.verify_integrity()?;
        ensure!(reader.verify().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_non_file_records_inside_batches_are_rejected() -> Result<()> {
        for sequence in [0, 2] {
            let mut writer = diagnostic_writer()?;
            crate::section::write_section(
                writer.output_mut(),
                sequence,
                |output| {
                    let mut record = DcMstring::new();
                    JournalWarningRecordPayload::from_record(&warning_record())
                        .encode_dc_mixed(&mut record)?;
                    output.write_all(record.payload_bytes())?;
                    Ok(())
                },
            )?;
            let bytes = writer.finish()?;
            ensure!(JournalReader::new(archive_file(&bytes)?).is_err());
            ensure!(JournalReader::recover(archive_file(&bytes)?).is_err());
        }
        for extra in [false, true] {
            let mut writer = diagnostic_writer()?;
            let session = JournalSessionRecord {
                sources: Vec::new(),
                destination: "-".into(),
                origin_platform: 1,
                environment: None,
            };
            writer.write_record(|output, _| {
                let mut record = DcMstring::new();
                if extra {
                    JournalWarningRecordPayload::from_record(&warning_record())
                        .encode_dc_mixed(&mut record)?;
                }
                session.encode_dc_mixed(&mut record)?;
                output.write_all(record.payload_bytes())?;
                Ok(())
            })?;
            let bytes = writer.finish()?;
            ensure!(JournalReader::new(archive_file(&bytes)?).is_err());
            ensure!(JournalReader::recover(archive_file(&bytes)?).is_err());
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_preserves_metadata_diagnostics_without_claiming_clean_capture()
    -> Result<()> {
        for (nested, is_error) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let mut warned = FileEntity::from_vec(Vec::new());
            if is_error {
                warned.metadata.errors.push("unread metadata detail".into());
            } else {
                warned
                    .metadata
                    .warnings
                    .push("unread metadata detail".into());
            }
            let entity = if nested {
                let mut entity = FileEntity::from_vec(Vec::new());
                entity.streams.push(ctb_io::file::AttachedStream {
                    name: None,
                    kind: ctb_io::file::StreamKind::MacOsResourceFork,
                    entity: Box::new(warned),
                    data: Some(Vec::new()),
                    payload: None,
                });
                entity
            } else {
                warned
            };
            let mut writer = diagnostic_writer()?;
            writer.write_entity(&entity, None)?;
            ensure!(writer.sequence() == 1 && !writer.is_failed());
            ensure!(!writer.can_rollback_source_failure());
            let prefix = writer.output_mut().clone();
            let recovered = JournalReader::recover(archive_file(&prefix)?)?;
            ensure!(recovered.verify_contents().is_err());
            ensure!(recovered.resume_writer(Vec::new()).is_err());
            let archive = JournalReader::new(archive_file(&writer.finish()?)?)?;
            archive.verify_integrity()?;
            ensure!(archive.has_diagnostics());
            ensure!(archive.verify().is_err());
        }
        Ok(())
    }

    struct FailingSink {
        bytes: Vec<u8>,
        remaining: usize,
        zero: bool,
        interrupted: bool,
    }

    fn assert_rollback_refused<W: Write>(
        writer: &mut JournalWriter<W>,
    ) -> Result<()> {
        let mut called = false;
        ensure!(
            writer
                .rollback_source_failure(|_| {
                    called = true;
                    Ok(())
                })
                .is_err()
        );
        ensure!(!called, "Refused rollback invoked its callback");
        Ok(())
    }

    impl Write for FailingSink {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.interrupted {
                self.interrupted = false;
                return Err(std::io::Error::from(
                    std::io::ErrorKind::Interrupted,
                ));
            }
            if self.remaining == 0 {
                if self.zero {
                    return Ok(0);
                }
                return Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "injected sink failure",
                ));
            }
            let count = self.remaining.min(bytes.len());
            self.bytes.extend_from_slice(
                bytes.get(..count).expect("Bounded test write"),
            );
            self.remaining = self.remaining.saturating_sub(count);
            Ok(count)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[crate::ctb_test]
    fn archive_failed_diagnostics_poison_without_completion() -> Result<()> {
        for warning in [false, true] {
            let initial = diagnostic_writer()?;
            let mut writer = initial.map_output(|output| FailingSink {
                bytes: output,
                remaining: 9,
                zero: false,
                interrupted: false,
            });
            let result = if warning {
                writer.record_warning(&warning_record())
            } else {
                writer.record_error(&error_record())
            };
            ensure!(
                result.is_err() && writer.is_failed() && writer.sequence() == 0
            );
            ensure!(!writer.can_rollback_source_failure());
            let before = writer.output_mut().bytes.clone();
            ensure!(writer.record_error(&error_record()).is_err());
            ensure!(writer.record_warning(&warning_record()).is_err());
            ensure!(
                writer
                    .write_entity(&FileEntity::from_vec(Vec::new()), None)
                    .is_err()
            );
            ensure!(writer.output_mut().bytes == before);
            let recovered = JournalReader::recover(archive_file(&before)?)?;
            ensure!(!recovered.is_completed() && recovered.sequence == 0);
            ensure!(JournalReader::new(archive_file(&before)?).is_err());
            ensure!(writer.finish().is_err());
        }
        let mut writer = diagnostic_writer()?;
        let mut error = error_record();
        error.os_error = Some(0);
        ensure!(writer.record_error(&error).is_err());
        ensure!(writer.is_failed() && writer.sequence() == 0);
        ensure!(!writer.can_rollback_source_failure());
        ensure!(writer.record_warning(&warning_record()).is_err());
        ensure!(writer.finish().is_err());
        Ok(())
    }

    #[derive(Clone, Copy)]
    enum SourceFault {
        Read,
        Seek,
        Finish,
        Warning,
        Short,
        Hash,
    }

    struct FaultySource {
        source: MemoryPayloadSource,
        fault: SourceFault,
    }

    impl FaultySource {
        fn new(fault: SourceFault) -> Result<Self> {
            let data = if matches!(fault, SourceFault::Hash) {
                b"modified"
            } else {
                b"expected"
            };
            Ok(Self {
                source: MemoryPayloadSource::new(data.to_vec())?,
                fault,
            })
        }
    }

    impl Read for FaultySource {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            match self.fault {
                SourceFault::Read => {
                    Err(std::io::Error::other("injected source read failure"))
                }
                SourceFault::Short => Ok(0),
                _ => self.source.read(buffer),
            }
        }
    }

    impl Seek for FaultySource {
        fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
            if matches!(self.fault, SourceFault::Seek) {
                return Err(std::io::Error::other(
                    "injected source seek failure",
                ));
            }
            self.source.seek(position)
        }
    }

    impl PayloadSource for FaultySource {
        fn total_size(&self) -> u64 {
            self.source.total_size()
        }
        fn extents(&self) -> &[Extent] {
            self.source.extents()
        }
        fn finish(&mut self) -> Result<Vec<String>> {
            match self.fault {
                SourceFault::Finish => bail!("injected source finish failure"),
                SourceFault::Warning => {
                    Ok(vec!["injected source fidelity warning".into()])
                }
                _ => Ok(Vec::new()),
            }
        }
    }

    #[crate::ctb_test]
    fn archive_source_failures_allow_cursor_rollback_and_continuation()
    -> Result<()> {
        for fault in [
            SourceFault::Read,
            SourceFault::Seek,
            SourceFault::Finish,
            SourceFault::Warning,
            SourceFault::Short,
            SourceFault::Hash,
        ] {
            let initial = diagnostic_writer()?;
            let mut writer = initial.map_output(std::io::Cursor::new);
            writer.output_mut().seek(SeekFrom::End(0))?;
            writer.record_warning(&warning_record())?;
            let boundary = writer.output_mut().position();
            let entity = FileEntity::from_vec(b"expected".to_vec());
            let mut source = FaultySource::new(fault)?;
            let error = writer
                .write_entity(&entity, Some(&mut source))
                .expect_err("Source fault accepted");
            if matches!(fault, SourceFault::Short) {
                ensure!(
                    error
                        .downcast_ref::<std::io::Error>()
                        .is_some_and(|error| error.kind()
                            == std::io::ErrorKind::UnexpectedEof)
                );
            }
            ensure!(
                writer.is_failed()
                    && writer.can_rollback_source_failure()
                    && writer.sequence() == 0
            );
            let partial = writer.output_mut().get_ref().clone();
            let recovered = JournalReader::recover(archive_file(&partial)?)?;
            ensure!(
                recovered.sequence == 0
                    && recovered.members.is_empty()
                    && !recovered.is_completed()
            );
            ensure!(JournalReader::new(archive_file(&partial)?).is_err());
            ensure!(writer.record_error(&error_record()).is_err());
            ensure!(writer.can_rollback_source_failure());
            writer.rollback_source_failure(|output| {
                output.get_mut().truncate(usize::try_from(boundary)?);
                output.set_position(boundary);
                Ok(())
            })?;
            ensure!(
                !writer.is_failed()
                    && !writer.can_rollback_source_failure()
                    && writer.sequence() == 0
            );
            writer.record_error(&error_record())?;
            let mut source = MemoryPayloadSource::new(b"expected".to_vec())?;
            writer.write_entity(&entity, Some(&mut source))?;
            let bytes = writer.finish()?.into_inner();
            let archive = JournalReader::new(archive_file(&bytes)?)?;
            archive.verify_integrity()?;
            ensure!(
                archive.sequence == 1
                    && archive.members.len() == 1
                    && archive.errors.len() == 1
            );
            ensure!(archive.verify().is_err());
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_source_rollback_file_callback_and_failed_callback() -> Result<()>
    {
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: "-".into(),
            origin_platform: 1,
            environment: None,
        };
        for fail_rollback in [false, true] {
            let mut writer = JournalWriter::new(
                tempfile::tempfile()?,
                &session,
                JournalMagic::ArchiveV3,
            )?;
            let boundary = writer.output_mut().stream_position()?;
            let entity = FileEntity::from_vec(b"expected".to_vec());
            let mut source = FaultySource::new(SourceFault::Finish)?;
            ensure!(writer.write_entity(&entity, Some(&mut source)).is_err());
            ensure!(writer.can_rollback_source_failure());
            let result = writer.rollback_source_failure(|output| {
                output.set_len(boundary)?;
                if fail_rollback {
                    bail!("injected rollback failure");
                }
                output.seek(SeekFrom::Start(boundary))?;
                Ok(())
            });
            ensure!(writer.sequence() == 0);
            if fail_rollback {
                ensure!(
                    result.is_err()
                        && writer.is_failed()
                        && !writer.can_rollback_source_failure()
                );
                assert_rollback_refused(&mut writer)?;
                ensure!(writer.record_error(&error_record()).is_err());
                ensure!(writer.finish().is_err());
            } else {
                result?;
                writer.record_error(&error_record())?;
                let mut source =
                    MemoryPayloadSource::new(b"expected".to_vec())?;
                writer.write_entity(&entity, Some(&mut source))?;
                let archive = JournalReader::new(writer.finish()?)?;
                archive.verify_integrity()?;
                ensure!(
                    archive.sequence == 1
                        && archive.members.len() == 1
                        && archive.errors.len() == 1
                );
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_sink_failures_at_every_section_byte_forbid_rollback()
    -> Result<()> {
        let entity = FileEntity::from_vec(b"expected".to_vec());
        let mut complete = diagnostic_writer()?;
        let start = complete.output_mut().len();
        let mut source = MemoryPayloadSource::new(b"expected".to_vec())?;
        complete.write_entity(&entity, Some(&mut source))?;
        let length = complete
            .output_mut()
            .len()
            .checked_sub(start)
            .context("Invalid section length")?;
        for zero in [false, true] {
            for remaining in 0..length {
                let initial = diagnostic_writer()?;
                let mut writer = initial.map_output(|output| FailingSink {
                    bytes: output,
                    remaining,
                    zero,
                    interrupted: true,
                });
                let mut source =
                    MemoryPayloadSource::new(b"expected".to_vec())?;
                let error = writer
                    .write_entity(&entity, Some(&mut source))
                    .expect_err("Sink fault accepted");
                if zero {
                    ensure!(
                        error
                            .downcast_ref::<std::io::Error>()
                            .is_some_and(|error| error.kind()
                                == std::io::ErrorKind::WriteZero)
                    );
                }
                ensure!(
                    writer.is_failed()
                        && writer.sink_failed()
                        && !writer.can_rollback_source_failure()
                );
                ensure!(writer.sequence() == 0);
                assert_rollback_refused(&mut writer)?;
                ensure!(writer.finish().is_err());
            }
        }
        let initial = diagnostic_writer()?;
        let mut writer = initial.map_output(|output| FailingSink {
            bytes: output,
            remaining: usize::MAX,
            zero: false,
            interrupted: true,
        });
        let mut source = FaultySource::new(SourceFault::Hash)?;
        ensure!(writer.write_entity(&entity, Some(&mut source)).is_err());
        ensure!(writer.can_rollback_source_failure() && !writer.sink_failed());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_observed_source_and_sink_failures_sink_dominates() -> Result<()>
    {
        let mut source = FaultySource::new(SourceFault::Read)?;
        let mut source_failed = false;
        let mut source = VerifiedSource {
            source: &mut source,
            bytes: 0,
            size: 8,
            digest: Sha256Stream::new(),
            failed: &mut source_failed,
        };
        let initial = diagnostic_writer()?;
        let mut writer = initial.map_output(|output| FlushFailure(output));
        ensure!(
            writer
                .write_record(|output, _| {
                    ensure!(source.read(&mut [0_u8; 1]).is_err());
                    output.flush()?;
                    bail!("arbitrary encoder failure")
                })
                .is_err()
        );
        ensure!(
            source_failed
                && writer.sink_failed()
                && !writer.can_rollback_source_failure()
        );
        assert_rollback_refused(&mut writer)?;

        let initial = diagnostic_writer()?;
        let mut writer = initial.map_output(|output| FailingSink {
            bytes: output,
            remaining: usize::MAX,
            zero: false,
            interrupted: false,
        });
        let entity = FileEntity::from_vec(b"expected".to_vec());
        let mut source = FaultySource::new(SourceFault::Hash)?;
        ensure!(writer.write_entity(&entity, Some(&mut source)).is_err());
        ensure!(writer.can_rollback_source_failure());
        writer.output_mut().remaining = 0;
        ensure!(
            writer
                .rollback_source_failure(|output| {
                    output.write_all(b"rollback sink failure")?;
                    Ok(())
                })
                .is_err()
        );
        ensure!(
            writer.source_failed()
                && writer.sink_failed()
                && !writer.can_rollback_source_failure()
        );
        assert_rollback_refused(&mut writer)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_supplied_payload_prevalidation_leaves_writer_ready() -> Result<()>
    {
        let entity = FileEntity::from_vec(b"expected".to_vec());
        let mut writer = diagnostic_writer()?;
        let before = writer.output_mut().clone();
        let mut source = MemoryPayloadSource::new(Vec::new())?;
        ensure!(writer.write_entity(&entity, Some(&mut source)).is_err());
        ensure!(
            *writer.output_mut() == before
                && !writer.is_failed()
                && !writer.can_rollback_source_failure()
        );
        assert_rollback_refused(&mut writer)?;
        writer.record_error(&error_record())?;
        JournalReader::new(archive_file(&writer.finish()?)?)?
            .verify_integrity()?;
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_boundary_flush_failure_is_sticky() -> Result<()> {
        let mut output = FlushFailure(Vec::new());
        let mut failed = false;
        let mut observed = ObservedSink {
            writer: &mut output,
            failed: &mut failed,
        };
        ensure!(observed.flush().is_err());
        observed.write_all(b"later successful write")?;
        ensure!(failed);
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_streaming_roundtrip_and_incomplete_rejection() -> Result<()> {
        let session = JournalSessionRecord {
            sources: vec!["source".into()],
            destination: "archive.cscarchive".into(),
            origin_platform: u32::from(crate::journal::current_platform()),
            environment: None,
        };
        let data = vec![0xA5; 131_072];
        let entity = FileEntity::from_vec(data.clone());
        let mut source = MemoryPayloadSource::new(data.clone())?;
        let mut writer =
            JournalWriter::new(Vec::new(), &session, JournalMagic::ArchiveV3)?;
        writer.write_entity(&entity, Some(&mut source))?;
        let bytes = writer.finish()?;
        let mut file = tempfile::tempfile()?;
        file.write_all(&bytes)?;
        let archive = JournalReader::new(file.try_clone()?)?;
        archive.verify()?;
        let member = archive.members.first().context("Missing member")?;
        ensure!(member.entity == entity);
        ensure!(
            matches!(
                member.payload.as_ref().map(|payload| &payload.0),
                Some(BinaryPayloadRef::FileSpan { .. })
            ),
            "Large body was materialized during reading"
        );
        let mut payload = archive.payload(member)?;
        ensure!(payload.seek(SeekFrom::End(1)).is_err());
        let mut decoded = Vec::new();
        payload.read_to_end(&mut decoded)?;
        ensure!(decoded == data);
        file.set_len(
            u64::try_from(bytes.len())?
                .checked_sub(1)
                .context("Missing completion byte")?,
        )?;
        ensure!(JournalReader::new(file).is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_source_mismatch_cannot_complete() -> Result<()> {
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: "-".into(),
            origin_platform: u32::from(crate::journal::current_platform()),
            environment: None,
        };
        let mut writer =
            JournalWriter::new(Vec::new(), &session, JournalMagic::ArchiveV3)?;
        let entity = FileEntity::from_vec(b"expected".to_vec());
        let mut source = MemoryPayloadSource::new(b"modified".to_vec())?;
        ensure!(writer.write_entity(&entity, Some(&mut source)).is_err());
        ensure!(writer.finish().is_err());
        Ok(())
    }

    struct FlushFailure(Vec<u8>);

    impl Write for FlushFailure {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "injected output failure",
            ))
        }
    }

    #[crate::ctb_test]
    fn archive_forward_only_output_flush_failure_is_an_error() -> Result<()> {
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: "-".into(),
            origin_platform: u32::from(crate::journal::current_platform()),
            environment: None,
        };
        let writer = JournalWriter::new(
            FlushFailure(Vec::new()),
            &session,
            JournalMagic::ArchiveV3,
        )?;
        ensure!(writer.finish().is_err(), "Broken stdout reported success");
        Ok(())
    }

    #[crate::ctb_test]
    fn legacy_v1_journal_reader_roundtrip_and_diagnostics() -> Result<()> {
        use crate::journal::legacy::{
            JOURNAL_MAGIC_V1, TAG_BATCH_COMMIT, TAG_ENTITY, TAG_ERROR_RECORD,
            TAG_JOB_COMPLETED, TAG_SESSION_HEADER, TAG_WARNING_RECORD,
            write_bytes, write_entity_payload, write_u32, write_u64,
        };
        use ctb_formats_checksum::xxhash;
        use ctb_formats_dcstring::SharedValueContext;

        let context = SharedValueContext::default();
        let mut empty_entity = FileEntity::from_vec(Vec::new());
        empty_entity.identity.relative_path = Some("empty.txt".into());
        let mut nonempty_entity = FileEntity::from_vec(b"hello".to_vec());
        nonempty_entity.identity.relative_path = Some("nonempty.txt".into());

        let mut encoded_empty = Vec::new();
        write_entity_payload(&mut encoded_empty, &empty_entity, &context)?;
        let mut encoded_nonempty = Vec::new();
        write_entity_payload(
            &mut encoded_nonempty,
            &nonempty_entity,
            &context,
        )?;

        let mut batch_hasher = Sha256Stream::new();
        batch_hasher.update(&encoded_empty);
        batch_hasher.update(&encoded_nonempty);
        let batch_hash = batch_hasher.finalize();

        let mut journal = JOURNAL_MAGIC_V1.to_vec();
        journal.extend_from_slice(&[
            TAG_SESSION_HEADER,
            crate::journal::current_platform(),
        ]);
        write_u32(&mut journal, 1)?;
        write_bytes(&mut journal, b"src")?;
        write_bytes(&mut journal, b"dst")?;

        for encoded in [&encoded_empty, &encoded_nonempty] {
            journal.push(TAG_ENTITY);
            write_u32(&mut journal, u32::try_from(encoded.len())?)?;
            journal.extend_from_slice(&xxhash::xxhash3_64(encoded));
            journal.extend_from_slice(encoded);
        }
        journal.push(TAG_BATCH_COMMIT);
        write_u64(&mut journal, 1)?;
        journal.extend_from_slice(&batch_hash);

        let incomplete_bytes = journal.clone();
        journal.push(TAG_JOB_COMPLETED);

        // 1. Complete v1 journal succeeds under JournalReader::new
        let reader = JournalReader::new(archive_file(&journal)?)?;
        ensure!(
            reader.is_completed() && reader.is_legacy && reader.sequence == 1
        );
        ensure!(reader.members.len() == 2);
        reader.verify()?;
        ensure!(
            reader.verify_self_contained().is_err(),
            "Journal without file bodies must fail verify_self_contained"
        );
        ensure!(
            reader.resume_writer(Vec::new()).is_err(),
            "Resuming legacy v1 journal must be refused"
        );

        let empty_member = reader
            .members
            .iter()
            .find(|m| {
                m.entity.identity.relative_path.as_deref()
                    == Some(std::path::Path::new("empty.txt"))
            })
            .context("Missing empty member")?;
        let mut empty_payload = reader.payload(empty_member)?;
        let mut buf = Vec::new();
        empty_payload.read_to_end(&mut buf)?;
        ensure!(buf.is_empty());

        let nonempty_member = reader
            .members
            .iter()
            .find(|m| {
                m.entity.identity.relative_path.as_deref()
                    == Some(std::path::Path::new("nonempty.txt"))
            })
            .context("Missing nonempty member")?;
        ensure!(
            reader.payload(nonempty_member).is_err(),
            "Nonempty journal member without body must error in payload()"
        );

        // 2. Incomplete v1 journal is rejected by Complete mode, accepted by Recover mode
        ensure!(JournalReader::new(archive_file(&incomplete_bytes)?).is_err());
        let recovered =
            JournalReader::recover(archive_file(&incomplete_bytes)?)?;
        ensure!(
            !recovered.is_completed()
                && recovered.is_legacy
                && recovered.members.len() == 2
        );
        recovered.verify_recover()?;
        ensure!(recovered.resume_writer(Vec::new()).is_err());

        // 3. Malformed error/warning JSON in v1 journal must not advance valid_length or pass Complete mode
        for tag in [TAG_ERROR_RECORD, TAG_WARNING_RECORD] {
            let mut malformed = incomplete_bytes.clone();
            malformed.push(tag);
            write_bytes(&mut malformed, b"{not valid json")?;
            malformed.push(TAG_JOB_COMPLETED);
            ensure!(
                JournalReader::new(archive_file(&malformed)?).is_err(),
                "Complete mode accepted malformed diagnostic tag {tag}"
            );
            let salvaged = JournalReader::recover(archive_file(&malformed)?)?;
            ensure!(
                !salvaged.is_completed()
                    && salvaged.valid_length
                        == u64::try_from(incomplete_bytes.len())?
            );
        }

        // 4. Valid error/warning records in v1 journal roundtrip through JournalReader
        let mut with_diag = incomplete_bytes;
        let expected_err = error_record();
        let expected_warn = warning_record();
        with_diag.push(TAG_ERROR_RECORD);
        write_bytes(&mut with_diag, &serde_json::to_vec(&expected_err)?)?;
        with_diag.push(TAG_WARNING_RECORD);
        write_bytes(&mut with_diag, &serde_json::to_vec(&expected_warn)?)?;
        with_diag.push(TAG_JOB_COMPLETED);
        let diag_reader = JournalReader::new(archive_file(&with_diag)?)?;
        ensure!(diag_reader.is_completed() && diag_reader.has_diagnostics());
        ensure!(diag_reader.errors == vec![expected_err]);
        ensure!(diag_reader.warnings == vec![expected_warn]);
        diag_reader.verify_integrity()?;
        ensure!(diag_reader.verify().is_err());

        Ok(())
    }
}
