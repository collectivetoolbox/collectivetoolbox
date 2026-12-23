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

//! Transactional, crash-safe state journaling and manifest recording.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_checksum::{Sha256Stream, xxhash};
use ctb_formats_dcstring::{
    DcMixedDecode, DcMixedEncode, DcMstring, SharedJson, SharedValueContext,
};
use ctb_io::file::Natural;
use ctb_io::file::entity::{FileEntity, FileEntityKind};
use ctb_io::file::identity::{
    FileIdentity, FileOrigin, InodeKey, resolve_relative_path_for_os,
};
use ctb_io::file::link_path::LinkPath;
use ctb_io::file::metadata::{FileFlag, FileMetadata, FileTimestamps};
use ctb_io::file::streams::{AttachedStream, StreamKind, StreamName};
use ctb_io_environment::EnvDescription;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) mod capture;
pub mod legacy;
mod reader;
pub(crate) mod scanner;
pub(crate) mod stream;

pub use reader::{JournalPayload, JournalReader};
pub use scanner::ReadMode;
pub use stream::{
    ARCHIVE_MAGIC, ARCHIVE_MAGIC_V1, ARCHIVE_MAGIC_V2, ARCHIVE_MAGIC_V3,
    JournalMagic, JournalWriter,
};

mod format_convert;
mod state_journal;

pub use format_convert::*;
pub use state_journal::*;

pub use legacy::{
    convert_legacy_journal, convert_legacy_journal_bytes,
    convert_legacy_journal_bytes_with_policy,
    convert_legacy_journal_with_policy,
};

pub(crate) use legacy::{
    JOURNAL_MAGIC_V1, PreservationRecord, PreservedStream, TAG_BATCH_COMMIT,
    TAG_ENTITY, TAG_ERROR_RECORD, TAG_JOB_COMPLETED, TAG_SESSION_ENV,
    TAG_SESSION_HEADER, TAG_WARNING_RECORD, read_entity_payload,
    write_entity_payload,
};

pub const JOURNAL_MAGIC_V4: &[u8; 8] = b"CTBCSCJ\x04";
pub const JOURNAL_MAGIC_V5: &[u8; 8] = b"CTBCSCJ\x05";
pub const JOURNAL_MAGIC_V6: &[u8; 8] = b"CTBCSCJ\x06";
pub const JOURNAL_MAGIC: &[u8; 8] = JOURNAL_MAGIC_V6;
pub const SESSION_ENVIRONMENT_BINDING: &str = "csc.session.environment";

pub(crate) fn session_context(
    session: &JournalSessionRecord,
) -> Result<SharedValueContext> {
    let mut context = SharedValueContext::default();
    if let Some(environment) = &session.environment {
        context.insert(SESSION_ENVIRONMENT_BINDING, Arc::clone(environment))?;
        context.insert("environment", Arc::clone(environment))?;
    }
    Ok(context)
}

pub const PLATFORM_LINUX: u8 = 1;
pub const PLATFORM_MACOS: u8 = 2;
pub const PLATFORM_WINDOWS: u8 = 3;
pub const PLATFORM_OTHER: u8 = 4;

/// Stage in the copy pipeline where an operation or file access error occurred.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum JournalErrorStage {
    /// Directory listing or entry enumeration failed.
    Traversal,
    /// Inspection of file status, flags, xattrs, or streams failed.
    MetadataRead,
    /// Opening source file or device failed.
    PayloadOpen,
    /// Reading file payload or stream data failed.
    PayloadRead,
    /// Writing or flushing destination payload or metadata failed.
    Materialize,
    /// Post-copy verification or concurrent modification check failed.
    PostCheck,
}

impl JournalErrorStage {
    /// Encodes the stage as a compact numeric code.
    #[must_use]
    pub const fn to_code(self) -> u8 {
        match self {
            Self::Traversal => 0,
            Self::MetadataRead => 1,
            Self::PayloadOpen => 2,
            Self::PayloadRead => 3,
            Self::Materialize => 4,
            Self::PostCheck => 5,
        }
    }

    /// Decodes a numeric code into the corresponding stage.
    #[must_use]
    pub const fn from_code(code: u8) -> Self {
        match code {
            1 => Self::MetadataRead,
            2 => Self::PayloadOpen,
            3 => Self::PayloadRead,
            4 => Self::Materialize,
            5 => Self::PostCheck,
            _ => Self::Traversal,
        }
    }
}

/// A persistent record of an item or operation failure stored in the journal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JournalErrorRecord {
    pub path: PathBuf,
    pub raw_path: Vec<u8>,
    pub stage: JournalErrorStage,
    pub error_message: String,
    pub os_error: Option<i32>,
    pub timestamp_sec: i64,
}

impl JournalErrorRecord {
    /// Captures an operational failure without discarding its native cause.
    #[must_use]
    pub fn from_error(
        path: &Path,
        stage: JournalErrorStage,
        error: &anyhow::Error,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            raw_path: path.as_os_str().as_encoded_bytes().to_vec(),
            stage,
            error_message: format!("{error:#}"),
            os_error: error
                .downcast_ref::<std::io::Error>()
                .and_then(std::io::Error::raw_os_error),
            timestamp_sec: sec_from_system_time(SystemTime::now()),
        }
    }
}

/// A persistent record of an operational warning or caveat stored in the journal.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct JournalWarningRecord {
    pub code: String,
    pub message: String,
    pub timestamp_sec: i64,
}

impl JournalWarningRecord {
    /// Returns true when this warning records an inherent OS or filesystem
    /// limitation restoring source timestamps after non-mutating reads.
    #[must_use]
    pub fn is_platform_caveat(&self) -> bool {
        self.code == "FileReadWarning"
            && ctb_io::file::is_source_timestamp_restore_caveat_warning(
                &self.message,
            )
    }
}

/// Persistent operation session record bounded by Dc 547..548.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 547, end = 548)]
pub struct JournalSessionRecord {
    #[dc(549)]
    pub sources: Vec<PathBuf>,
    #[dc(550)]
    pub destination: PathBuf,
    #[dc(558)]
    pub origin_platform: u32,
    #[dc(nested = 340, shared = "environment")]
    pub environment: Option<Arc<EnvDescription>>,
}

fn system_time_from_sec(timestamp_sec: i64) -> std::time::SystemTime {
    let dur = std::time::Duration::from_secs(timestamp_sec.unsigned_abs());
    if timestamp_sec < 0 {
        match UNIX_EPOCH.checked_sub(dur) {
            Some(t) => t,
            // Reason for fallback: Pre-epoch timestamp underflowing SystemTime limits falls back to UNIX_EPOCH.
            None => UNIX_EPOCH,
        }
    } else {
        match UNIX_EPOCH.checked_add(dur) {
            Some(t) => t,
            // Reason for fallback: Post-epoch timestamp overflowing SystemTime limits falls back to UNIX_EPOCH.
            None => UNIX_EPOCH,
        }
    }
}

fn sec_from_system_time(time: std::time::SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        // Reason for fallback: Duration after epoch exceeding i64::MAX seconds clamps to i64::MAX.
        Ok(dur) => i64::try_from(dur.as_secs()).unwrap_or(i64::MAX),
        Err(err) => {
            let dur = err.duration();
            let secs = match i64::try_from(dur.as_secs()) {
                Ok(s) => s,
                // Reason for fallback: Duration before epoch exceeding i64::MAX seconds clamps to i64::MIN.
                Err(_) => return i64::MIN,
            };
            let neg_secs = secs.saturating_neg();
            if dur.subsec_nanos() == 0 {
                neg_secs
            } else {
                neg_secs.saturating_sub(1)
            }
        }
    }
}

/// Persistent error incident payload bounded by Dc 552..553.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 552, end = 553)]
pub struct JournalErrorRecordPayload {
    #[dc(549)]
    pub path: PathBuf,
    #[dc(558)]
    pub packed_status: u64,
    #[dc(556)]
    pub error_message: String,
    #[dc(nested = 390)]
    pub timestamp: std::time::SystemTime,
}

impl JournalErrorRecordPayload {
    /// Uses the record's typed path and whole-second timestamp for v4 encoding.
    /// The separate `raw_path` field is not serialized by this format.
    ///
    /// # Errors
    /// Rejects `Some(0)`, which is indistinguishable from no native OS error.
    pub fn from_record(record: &JournalErrorRecord) -> Result<Self> {
        let stage_code = u64::from(record.stage.to_code());
        let os_code = match record.os_error {
            Some(error_code) => {
                anyhow::ensure!(
                    error_code != 0,
                    "Zero OS error code cannot be distinguished from an absent error in this journal format"
                );
                u64::from(u32::from_le_bytes(error_code.to_le_bytes()))
            }
            None => 0_u64,
        };
        Ok(Self::new(
            record.path.clone(),
            (stage_code << 32) | os_code,
            record.error_message.clone(),
            record.timestamp_sec,
        ))
    }

    /// Reconstructs raw bytes from the decoded host path and floors the timestamp
    /// to whole seconds. Unknown byte-sized stages retain the traversal fallback.
    ///
    /// # Errors
    /// Rejects stages larger than one byte under the strict journal policy.
    pub fn to_record(
        &self,
        policy: &ctb_formats_dcstring::DcProjectionPolicy,
    ) -> Result<JournalErrorRecord> {
        let stage_code =
            if let Ok(code) = u8::try_from(self.packed_status >> 32) {
                code
            } else {
                anyhow::ensure!(
                    !policy.is_strict(),
                    "Invalid stage code in error record"
                );
                0
            };
        let os_code = u32::try_from(self.packed_status & 0xFFFF_FFFF)?;
        Ok(JournalErrorRecord {
            path: self.path.clone(),
            raw_path: self.path.as_os_str().as_encoded_bytes().to_vec(),
            stage: JournalErrorStage::from_code(stage_code),
            error_message: self.error_message.clone(),
            os_error: if os_code == 0 {
                None
            } else {
                Some(i32::from_le_bytes(os_code.to_le_bytes()))
            },
            timestamp_sec: self.timestamp_sec(),
        })
    }

    #[must_use]
    pub fn new(
        path: PathBuf,
        packed_status: u64,
        error_message: String,
        timestamp_sec: i64,
    ) -> Self {
        Self {
            path,
            packed_status,
            error_message,
            timestamp: system_time_from_sec(timestamp_sec),
        }
    }

    #[must_use]
    pub fn error_message(&self) -> &str {
        &self.error_message
    }

    #[must_use]
    pub fn timestamp_sec(&self) -> i64 {
        sec_from_system_time(self.timestamp)
    }
}

/// Persistent warning incident payload bounded by Dc 554..555.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 554, end = 555)]
pub struct JournalWarningRecordPayload {
    #[dc(556)]
    pub message: String,
    #[dc(nested = 390)]
    pub timestamp: std::time::SystemTime,
}

impl JournalWarningRecordPayload {
    /// Combines the warning code and message using the journal's `": "` delimiter.
    #[must_use]
    pub fn from_record(record: &JournalWarningRecord) -> Self {
        Self::new(&record.code, &record.message, record.timestamp_sec)
    }

    /// Splits at the first `": "`, retaining later delimiters in the message.
    /// Warnings without a delimiter have an empty code.
    #[must_use]
    pub fn to_record(&self) -> JournalWarningRecord {
        let (code, message) = match self.message.split_once(": ") {
            Some((code, message)) => (code.to_string(), message.to_string()),
            None => (String::new(), self.message.clone()),
        };
        JournalWarningRecord {
            code,
            message,
            timestamp_sec: self.timestamp_sec(),
        }
    }

    #[must_use]
    pub fn new(code: &str, message: &str, timestamp_sec: i64) -> Self {
        Self {
            message: format!("{code}: {message}"),
            timestamp: system_time_from_sec(timestamp_sec),
        }
    }

    #[must_use]
    pub fn combined_message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub fn timestamp_sec(&self) -> i64 {
        sec_from_system_time(self.timestamp)
    }
}

/// Persistent warning incident payload with string-only log bounded by Dc 554..555.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    ctb_formats_dcstring::DcMixed,
)]
#[dc(begin = 554, end = 555)]
pub struct JournalWarningRecordStringPayload {
    #[dc(556)]
    pub message: String,
}

#[must_use]
pub fn current_platform() -> u8 {
    if cfg!(target_os = "linux") {
        PLATFORM_LINUX
    } else if cfg!(target_os = "macos") {
        PLATFORM_MACOS
    } else if cfg!(target_os = "windows") {
        PLATFORM_WINDOWS
    } else {
        PLATFORM_OTHER
    }
}

/// Durable identity receipt proving exclusive creation and authorization of a
/// destination directory across crash and resume sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedDirectoryReceipt {
    pub relative: PathBuf,
    pub identity: InodeKey,
}

/// Durable per-source lifecycle state for multi-file and cross-device move operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveSourceDisposition {
    /// Intended source entry discovered before copy/move execution.
    Pending,
    /// Source entry was atomically renamed on the same filesystem.
    Renamed,
    /// Source entry was copied and verified on the destination, awaiting source deletion.
    CopiedVerified,
    /// Source entry was verified and deleted from the source filesystem.
    Deleted,
    /// Source root directory was intentionally retained (`copy_contents_only`).
    RetainedRoot,
}

/// Durable source inventory and deletion/recovery record persisted in `.cscdesc`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveSourceRecord {
    pub source_path: PathBuf,
    pub destination_path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub committed_relative_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_identity: Option<InodeKey>,
    pub is_dir: bool,
    #[serde(default)]
    pub is_task_root: bool,
    #[serde(default)]
    pub contents_only_root: bool,
    pub disposition: MoveSourceDisposition,
}

/// Summary of an active or completed journal recovered from disk.
#[derive(Debug, Clone)]
pub struct JournalSnapshot {
    pub sources: Vec<PathBuf>,
    pub destination: PathBuf,
    pub origin_platform: u8,
    pub committed_entities: HashMap<Vec<u8>, FileEntity>,
    pub is_completed: bool,
    pub last_batch_id: u64,
    pub valid_length: u64,
    pub noatime_used: bool,
    pub environment: Option<Arc<EnvDescription>>,
    pub errors: Vec<JournalErrorRecord>,
    pub warnings: Vec<JournalWarningRecord>,
    pub applied_directories: HashMap<PathBuf, InodeKey>,
    pub move_sources: HashMap<PathBuf, MoveSourceRecord>,
}

impl JournalSnapshot {
    /// Returns true if the relative path (in raw bytes) has been committed.
    #[must_use]
    pub fn is_committed(&self, rel_bytes: &[u8]) -> bool {
        self.committed_entities.contains_key(rel_bytes)
            || self.committed_entities.values().any(|entity| {
                entity
                    .metadata
                    .source_relative_path()
                    .is_some_and(|src| src.as_os_str().as_encoded_bytes() == rel_bytes)
                    || entity
                        .metadata
                        .native
                        .as_ref()
                        .and_then(|native| native.values.get("source.relative_path"))
                        .is_some_and(|val| {
                            matches!(
                                val,
                                ctb_io::file::metadata::NativeMetadataValue::Bytes(bytes)
                                    if bytes.as_slice() == rel_bytes
                            )
                        })
            })
    }

    /// Returns the actual relative path where `source_rel` was materialized on disk,
    /// even if best-effort mode or format conversion renamed or truncated it.
    #[must_use]
    pub fn materialized_path_for(&self, source_rel: &Path) -> Option<PathBuf> {
        let raw_bytes = source_rel.as_os_str().as_encoded_bytes();
        for entity in self.committed_entities.values() {
            if entity.metadata.source_relative_path().as_deref()
                == Some(source_rel)
            {
                return entity
                    .metadata
                    .materialized_relative_path()
                    .or_else(|| entity.identity.relative_path.clone());
            }
        }
        if let Some(entity) = self.committed_entities.get(raw_bytes) {
            return entity
                .metadata
                .materialized_relative_path()
                .or_else(|| entity.identity.relative_path.clone())
                .or_else(|| Some(source_rel.to_path_buf()));
        }
        None
    }
}

pub(crate) fn entity_requires_metadata_retention(entity: &FileEntity) -> bool {
    entity.metadata.native.is_some()
        || entity
            .metadata
            .timestamps
            .as_ref()
            .and_then(|ts| ts.birthtime_sec)
            .is_some()
        || entity.metadata.platform_raw_flags.is_some()
        || !entity.streams.is_empty()
        || !entity.metadata.warnings.is_empty()
        || !entity.metadata.errors.is_empty()
}

/// Writer managing the persistent state journal and its companion `.cscdesc` file.
pub struct StateJournal {
    journal_path: PathBuf,
    desc_path: PathBuf,
    writer: stream::JournalWriter<BufWriter<File>>,
    sources: Vec<PathBuf>,
    destination: PathBuf,
    current_batch_id: u64,
    uncommitted_entities: Vec<FileEntity>,
    committed_entities: HashMap<Vec<u8>, FileEntity>,
    total_committed_files: u64,
    total_committed_bytes: u64,
    noatime_used: bool,
    pub environment: Option<Arc<EnvDescription>>,
    snapshot: Option<JournalSnapshot>,
    errors: Vec<JournalErrorRecord>,
    warnings: Vec<JournalWarningRecord>,
    pending_descriptor_status: Option<String>,
    applied_directories: HashMap<PathBuf, InodeKey>,
    move_sources: HashMap<PathBuf, MoveSourceRecord>,
    defer_completion: bool,
}

#[cfg(test)]
pub(crate) fn find_cscjournal(state_dir: &Path) -> PathBuf {
    for entry in std::fs::read_dir(state_dir).expect("read state dir") {
        let entry = entry.expect("entry");
        if entry.path().extension().and_then(|e| e.to_str())
            == Some("cscjournal")
        {
            return entry.path();
        }
    }
    panic!("No .cscjournal found in {}", state_dir.display());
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
    use crate::args::default_test_args;
    use crate::cli::run_csc;
    use crate::journal::find_cscjournal;
    use crate::journal::legacy::{
        read_bytes, read_u32, write_bytes, write_u32,
    };
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;


    #[crate::ctb_test]
    fn diagnostic_mark_failed_propagates_pending_encoding_failure() -> Result<()>
    {
        let temporary = tempdir()?;
        let source = temporary.path().join("source");
        let journal = temporary.path().join("copy.cscjournal");
        let description = temporary.path().join("copy.cscdesc");
        fs::write(&source, b"payload")?;
        let mut entity = FileEntity::from_filesystem(&source, None)?;
        entity
            .metadata
            .timestamps
            .as_mut()
            .context("Missing captured timestamps")?
            .mtime_nsec = 1_000_000_000;
        let mut writer = StateJournal::create_at_path(
            &journal,
            &description,
            std::slice::from_ref(&source),
            temporary.path(),
        )?;
        let before = fs::read(&description)?;
        writer.record_entity(&entity);
        let error = writer
            .mark_failed("Injected operation failure")
            .expect_err("Invalid pending record must fail");
        ensure!(
            format!("{error:#}").contains("Invalid file timestamp nanoseconds")
        );
        ensure!(writer.uncommitted_entities.len() == 1);
        ensure!(
            fs::read(&description)? == before,
            "Failed commit rewrote the descriptor as persisted status"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn diagnostic_error_conversion() -> Result<()> {
        let policy = ctb_formats_dcstring::DcProjectionPolicy::strict();
        for stage in [
            JournalErrorStage::Traversal,
            JournalErrorStage::MetadataRead,
            JournalErrorStage::PayloadOpen,
            JournalErrorStage::PayloadRead,
            JournalErrorStage::Materialize,
            JournalErrorStage::PostCheck,
        ] {
            for os_error in
                [None, Some(13), Some(-1), Some(i32::MIN), Some(i32::MAX)]
            {
                for timestamp_sec in [-1, 0, 1] {
                    let record = JournalErrorRecord {
                        path: PathBuf::from("source"),
                        raw_path: b"source".to_vec(),
                        stage,
                        error_message: "OS error fidelity".to_owned(),
                        os_error,
                        timestamp_sec,
                    };
                    let payload =
                        JournalErrorRecordPayload::from_record(&record)?;
                    assert_eq!(payload.to_record(&policy)?, record);
                    let os_code = match os_error {
                        Some(code) => {
                            u64::from(u32::from_le_bytes(code.to_le_bytes()))
                        }
                        None => 0,
                    };
                    let expected = JournalErrorRecordPayload::new(
                        record.path.clone(),
                        (u64::from(stage.to_code()) << 32) | os_code,
                        record.error_message.clone(),
                        timestamp_sec,
                    );
                    let mut actual_bytes = DcMstring::new();
                    payload.encode_dc_mixed(&mut actual_bytes)?;
                    let mut expected_bytes = DcMstring::new();
                    expected.encode_dc_mixed(&mut expected_bytes)?;
                    assert_eq!(
                        actual_bytes.as_bytes(),
                        expected_bytes.as_bytes()
                    );
                }
            }
        }
        let zero = JournalErrorRecord {
            path: PathBuf::from("source"),
            raw_path: b"source".to_vec(),
            stage: JournalErrorStage::Traversal,
            error_message: String::new(),
            os_error: Some(0),
            timestamp_sec: 0,
        };
        assert!(JournalErrorRecordPayload::from_record(&zero).is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn diagnostic_status_validation() -> Result<()> {
        let strict = ctb_formats_dcstring::DcProjectionPolicy::strict();
        let forgiving = ctb_formats_dcstring::DcProjectionPolicy::forgiving();
        for stage_code in [6_u64, 255, 256, u64::from(u32::MAX)] {
            let payload = JournalErrorRecordPayload::new(
                PathBuf::from("source"),
                stage_code << 32,
                String::new(),
                0,
            );
            assert_eq!(payload.to_record(&strict).is_err(), stage_code > 255);
            assert_eq!(
                payload.to_record(&forgiving)?.stage,
                JournalErrorStage::Traversal
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn diagnostic_warning_conversion() {
        for timestamp_sec in [-1, 0, 1] {
            let record = JournalWarningRecord {
                code: "metadata".to_owned(),
                message: "first: second: third".to_owned(),
                timestamp_sec,
            };
            let payload = JournalWarningRecordPayload::from_record(&record);
            assert_eq!(payload.message, "metadata: first: second: third");
            assert_eq!(payload.to_record(), record);
        }
        let payload = JournalWarningRecordPayload {
            message: "unsplit warning".to_owned(),
            timestamp: UNIX_EPOCH,
        };
        assert_eq!(
            payload.to_record(),
            JournalWarningRecord {
                code: String::new(),
                message: payload.message.clone(),
                timestamp_sec: 0,
            }
        );
    }

    #[crate::ctb_test]
    fn diagnostic_timestamp_conversion() -> Result<()> {
        for (timestamp, timestamp_sec) in [
            (
                UNIX_EPOCH.checked_sub(std::time::Duration::from_millis(1)),
                -1,
            ),
            (
                UNIX_EPOCH.checked_add(std::time::Duration::from_millis(999)),
                0,
            ),
        ] {
            let timestamp = timestamp.context("Test timestamp out of range")?;
            let error = JournalErrorRecordPayload {
                path: PathBuf::from("source"),
                packed_status: 0,
                error_message: String::new(),
                timestamp,
            };
            assert_eq!(
                error
                    .to_record(
                        &ctb_formats_dcstring::DcProjectionPolicy::strict()
                    )?
                    .timestamp_sec,
                timestamp_sec
            );
            let warning = JournalWarningRecordPayload {
                message: "code: message".to_owned(),
                timestamp,
            };
            assert_eq!(warning.to_record().timestamp_sec, timestamp_sec);
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn diagnostic_non_utf8_path_conversion() -> Result<()> {
        use std::os::unix::ffi::OsStrExt;

        let raw_path = b"source/\xff".to_vec();
        let record = JournalErrorRecord {
            path: PathBuf::from(std::ffi::OsStr::from_bytes(&raw_path)),
            raw_path,
            stage: JournalErrorStage::PayloadOpen,
            error_message: "non-UTF-8 path".to_owned(),
            os_error: Some(-1),
            timestamp_sec: 0,
        };
        let payload = JournalErrorRecordPayload::from_record(&record)?;
        assert_eq!(
            payload.to_record(
                &ctb_formats_dcstring::DcProjectionPolicy::strict()
            )?,
            record
        );
        let temp = tempdir()?;
        let journal_path = temp.path().join("raw-path.cscjournal");
        let mut writer = StateJournal::create_at_path(
            &journal_path,
            &journal_path.with_extension("cscdesc"),
            &[temp.path().join("source")],
            &temp.path().join("destination"),
        )?;
        writer.record_error(&record)?;
        assert_eq!(read_journal_snapshot(&journal_path)?.errors, vec![record]);
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn diagnostic_cross_platform_path_conversion() -> Result<()> {
        use std::os::unix::ffi::OsStrExt;

        let raw_path = b"C:/source/\xed\xa0\x80".to_vec();
        let record = JournalErrorRecord {
            path: PathBuf::from(std::ffi::OsStr::from_bytes(&raw_path)),
            raw_path,
            stage: JournalErrorStage::PayloadRead,
            error_message: "Windows WTF-8 filename".to_owned(),
            os_error: Some(-1),
            timestamp_sec: -1,
        };
        let session = JournalSessionRecord {
            sources: vec![PathBuf::from("C:/source")],
            destination: PathBuf::from("D:/destination"),
            origin_platform: u32::from(PLATFORM_WINDOWS),
            environment: None,
        };
        let mut document = DcMstring::new();
        session.encode_dc_mixed(&mut document)?;
        JournalErrorRecordPayload::from_record(&record)?
            .encode_dc_mixed(&mut document)?;
        let (dcmm1_bytes, _) =
            ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm1(&document)?;
        let (dcmm2_bytes, _) =
            ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2(&document)?;
        for (magic, payload) in [
            (JOURNAL_MAGIC_V6, document.as_bytes()),
            (JOURNAL_MAGIC_V5, dcmm2_bytes.as_slice()),
            (JOURNAL_MAGIC_V4, dcmm1_bytes.as_slice()),
        ] {
            let mut bytes = magic.to_vec();
            bytes.extend_from_slice(payload);
            let temp = tempdir()?;
            let journal_path = temp.path().join("windows-path.cscjournal");
            fs::write(&journal_path, bytes)?;
            let snapshot = read_journal_snapshot(&journal_path)?;
            assert_eq!(snapshot.origin_platform, PLATFORM_WINDOWS);
            assert_eq!(snapshot.errors, vec![record.clone()]);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_signed_os_errors_roundtrip() -> Result<()> {
        let temp = tempdir()?;
        let journal_path = temp.path().join("signed-errors.cscjournal");
        let mut writer = StateJournal::create_at_path(
            &journal_path,
            &journal_path.with_extension("cscdesc"),
            &[temp.path().join("source")],
            &temp.path().join("destination"),
        )?;
        for os_error in
            [None, Some(13), Some(-1), Some(i32::MIN), Some(i32::MAX)]
        {
            let record = JournalErrorRecord {
                path: PathBuf::from("source"),
                raw_path: b"source".to_vec(),
                stage: JournalErrorStage::MetadataRead,
                error_message: "OS error fidelity".to_owned(),
                os_error,
                timestamp_sec: 0,
            };
            writer.record_error(&record)?;
            let snapshot = read_journal_snapshot(&journal_path)?;
            assert_eq!(snapshot.errors.last(), Some(&record));
        }
        let mut zero_record = writer
            .errors()
            .last()
            .context("Missing recorded errors")?
            .clone();
        zero_record.os_error = Some(0);
        assert!(writer.record_error(&zero_record).is_err());
        assert_eq!(read_journal_snapshot(&journal_path)?.errors.len(), 5);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_rejects_unknown_environment_json() -> Result<()> {
        let temp = tempdir()?;
        let journal_path = temp.path().join("unknown-environment.cscjournal");
        let mut bytes = JOURNAL_MAGIC_V1.to_vec();
        bytes.extend_from_slice(&[TAG_SESSION_HEADER, current_platform()]);
        write_u32(&mut bytes, 0)?;
        write_bytes(&mut bytes, b"")?;
        bytes.push(TAG_SESSION_ENV);
        write_bytes(&mut bytes, br#"{"os":"linux","future_flag":true}"#)?;
        fs::write(&journal_path, bytes)?;
        let error = read_journal_snapshot(&journal_path).expect_err(
            "unknown environment fields must not be silently discarded",
        );
        assert!(format!("{error:#}").contains("unknown field"));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_legacy_embedded_identity_obeys_policy() -> Result<()> {
        use ctb_formats_dcstring::DcProjectionPolicy;

        let context = SharedValueContext::default();
        let mut entity = FileEntity::from_vec(b"payload".to_vec());
        entity.identity.relative_path = Some(PathBuf::from("entry"));
        let mut encoded = Vec::new();
        write_entity_payload(&mut encoded, &entity, &context)?;
        let positive = read_entity_payload(
            &encoded,
            current_platform(),
            &context,
            &DcProjectionPolicy::strict(),
        )?;
        assert_eq!(positive.identity, entity.identity);

        let marker = encoded
            .windows(8)
            .position(|window| window == b"CTBMETA3")
            .context("Missing preservation record marker")?;
        let record_start = marker
            .checked_add(8)
            .context("Preservation record offset overflow")?;
        let mut cursor = encoded
            .get(record_start..)
            .context("Invalid preservation record offset")?;
        let mut record: PreservationRecord =
            serde_json::from_slice(&read_bytes(&mut cursor)?)?;
        let mut missing_nlink = DcMstring::new();
        missing_nlink.push_char(ctb_formats_dcstring::DcChar::from_short(319));
        entity.identity.origin.encode_dc_mixed(&mut missing_nlink)?;
        missing_nlink.push_char(ctb_formats_dcstring::DcChar::from_short(337));
        entity
            .identity
            .relative_path
            .as_ref()
            .context("Missing test path")?
            .encode_dc_mixed(&mut missing_nlink)?;
        missing_nlink.push_char(ctb_formats_dcstring::DcChar::from_short(320));
        record.identity_dc = Some(missing_nlink.as_bytes().to_vec());
        let mut malformed = encoded
            .get(..record_start)
            .context("Invalid preservation prefix")?
            .to_vec();
        write_bytes(&mut malformed, &serde_json::to_vec(&record)?)?;
        assert!(
            read_entity_payload(
                &malformed,
                current_platform(),
                &context,
                &DcProjectionPolicy::strict()
            )
            .is_err()
        );
        let salvaged = read_entity_payload(
            &malformed,
            current_platform(),
            &context,
            &DcProjectionPolicy::forgiving(),
        )?;
        assert_eq!(
            salvaged.identity.relative_path,
            entity.identity.relative_path
        );
        assert_eq!(salvaged.identity.nlink, 0);

        let mut journal = JOURNAL_MAGIC_V1.to_vec();
        journal.extend_from_slice(&[TAG_SESSION_HEADER, current_platform()]);
        write_u32(&mut journal, 0)?;
        write_bytes(&mut journal, b"destination")?;
        journal.push(TAG_ENTITY);
        write_u32(&mut journal, u32::try_from(malformed.len())?)?;
        journal.extend_from_slice(&xxhash::xxhash3_64(&malformed));
        journal.extend_from_slice(&malformed);
        journal.push(TAG_BATCH_COMMIT);
        legacy::write_u64(&mut journal, 1)?;
        journal.extend_from_slice(&ctb_formats_checksum::sha256(&malformed));
        journal.push(TAG_JOB_COMPLETED);
        assert!(convert_cscjournal_to_bytes(&journal).is_err());
        assert!(convert_cscjournal_to_dcmstring(&journal).is_err());
        assert!(
            convert_cscjournal_to_bytes_with_policy(
                &journal,
                &DcProjectionPolicy::strict()
            )
            .is_err()
        );
        assert!(
            convert_cscjournal_to_dcmstring_with_policy(
                &journal,
                &DcProjectionPolicy::strict()
            )
            .is_err()
        );
        let converted = convert_cscjournal_to_bytes_with_policy(
            &journal,
            &DcProjectionPolicy::forgiving(),
        )?;
        let temp = tempdir()?;
        let path = temp.path().join("salvaged.cscjournal");
        fs::write(&path, converted)?;
        let snapshot = read_journal_snapshot(&path)?;
        assert!(snapshot.is_completed);
        assert_eq!(snapshot.last_batch_id, 1);
        assert_eq!(
            snapshot
                .committed_entities
                .get(b"entry".as_slice())
                .context("Missing salvaged entity")?
                .identity,
            salvaged.identity
        );
        let (document, log) = convert_cscjournal_to_dcmstring_with_policy(
            &journal,
            &DcProjectionPolicy::forgiving(),
        )?;
        assert!(document.len() > ctb_formats_dcstring::DCMM_HEADER_LEN);
        assert!(!log.has_errors());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_legacy_identity_fidelity_warning() -> Result<()> {
        let context = SharedValueContext::default();
        let mut entity = FileEntity::from_vec(b"payload".to_vec());
        entity.identity.relative_path = Some(PathBuf::from("entry"));
        let mut encoded = Vec::new();
        write_entity_payload(&mut encoded, &entity, &context)?;
        let marker = encoded
            .windows(8)
            .position(|window| window == b"CTBMETA3")
            .context("Missing preservation record marker")?;
        let record_start = marker
            .checked_add(8)
            .context("Preservation record offset overflow")?;
        let mut cursor = encoded
            .get(record_start..)
            .context("Invalid preservation record offset")?;
        let mut record: PreservationRecord =
            serde_json::from_slice(&read_bytes(&mut cursor)?)?;
        record.identity_dc = None;
        let prefix = encoded
            .get(..marker)
            .context("Invalid preservation record prefix")?;
        let oldest = read_entity_payload(
            prefix,
            current_platform(),
            &context,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )?;
        assert!(oldest.metadata.warnings.iter().any(|warning| {
            warning.contains("Legacy journal lacks semantic identity")
        }));
        let mut legacy = prefix.to_vec();
        legacy.extend_from_slice(b"CTBMETA2");
        write_bytes(&mut legacy, &serde_json::to_vec(&record)?)?;
        let decoded = read_entity_payload(
            &legacy,
            current_platform(),
            &context,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )?;
        assert!(decoded.metadata.warnings.iter().any(|warning| {
            warning.contains("Legacy journal lacks semantic identity")
        }));
        let mut invalid = prefix.to_vec();
        invalid.extend_from_slice(b"CTBMETA3");
        write_bytes(&mut invalid, &serde_json::to_vec(&record)?)?;
        assert!(
            read_entity_payload(
                &invalid,
                current_platform(),
                &context,
                &ctb_formats_dcstring::DcProjectionPolicy::strict()
            )
            .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_legacy_raw_flags_normalized_only_at_journal_boundary() -> Result<()>
    {
        let context = SharedValueContext::default();
        let entity = FileEntity::from_vec(b"payload".to_vec());
        let mut encoded = Vec::new();
        write_entity_payload(&mut encoded, &entity, &context)?;
        let marker = encoded
            .windows(8)
            .position(|window| window == b"CTBMETA3")
            .context("Missing preservation record marker")?;
        let record_start = marker
            .checked_add(8)
            .context("Preservation record offset overflow")?;
        let mut cursor = encoded
            .get(record_start..)
            .context("Invalid preservation record offset")?;
        let mut record: PreservationRecord =
            serde_json::from_slice(&read_bytes(&mut cursor)?)?;
        let flags = serde_json::json!({
            "source_os": "linux", "raw_value": u64::MAX, "has_unparsed_flags": true
        });
        record.metadata["platform_raw_flags"] = flags.clone();
        assert!(
            serde_json::from_value::<ctb_io::file::PlatformRawFlags>(flags)
                .is_err()
        );
        for magic in [b"CTBMETA1", b"CTBMETA2", b"CTBMETA3"] {
            let mut legacy = encoded
                .get(..marker)
                .context("Invalid record prefix")?
                .to_vec();
            legacy.extend_from_slice(magic);
            write_bytes(&mut legacy, &serde_json::to_vec(&record)?)?;
            let decoded = read_entity_payload(
                &legacy,
                current_platform(),
                &context,
                &ctb_formats_dcstring::DcProjectionPolicy::strict(),
            )?;
            assert_eq!(
                decoded.metadata.platform_raw_flags,
                Some(ctb_io::file::PlatformRawFlags::from_raw(u64::MAX))
            );
        }
        record.metadata["platform_raw_flags"] =
            serde_json::json!({"raw_value": -1});
        let mut legacy = encoded
            .get(..marker)
            .context("Invalid record prefix")?
            .to_vec();
        legacy.extend_from_slice(b"CTBMETA3");
        write_bytes(&mut legacy, &serde_json::to_vec(&record)?)?;
        assert!(
            read_entity_payload(
                &legacy,
                current_platform(),
                &context,
                &ctb_formats_dcstring::DcProjectionPolicy::strict()
            )
            .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_semantic_identity_roundtrip() -> Result<()> {
        let context = SharedValueContext::default();
        for path in [None, Some(PathBuf::new()), Some(PathBuf::from("entry"))] {
            let mut entity = FileEntity::from_vec(b"payload".to_vec());
            entity.identity.relative_path = path;
            entity.identity.origin = FileOrigin::Archive {
                archive_path: PathBuf::from("source.tar"),
                entry_index: 3,
                archive_format: FormatId::Tar,
            };
            let mut encoded = Vec::new();
            write_entity_payload(&mut encoded, &entity, &context)?;
            let decoded = read_entity_payload(
                &encoded,
                current_platform(),
                &context,
                &ctb_formats_dcstring::DcProjectionPolicy::strict(),
            )?;
            assert_eq!(decoded.identity, entity.identity);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_conflicting_filename_rejected() -> Result<()> {
        let mut entity = FileEntity::from_vec(b"payload".to_vec());
        entity.identity.relative_path = Some(PathBuf::from("name"));
        let context = SharedValueContext::default();
        let mut encoded = Vec::new();
        write_entity_payload(&mut encoded, &entity, &context)?;
        let mut cursor = encoded.as_slice();
        assert_eq!(read_bytes(&mut cursor)?, b"name");
        let filename_length = usize::try_from(read_u32(&mut cursor)?)?;
        let filename_offset = encoded
            .len()
            .checked_sub(cursor.len())
            .context("Invalid journal filename offset")?;
        for byte in encoded
            .iter_mut()
            .skip(filename_offset)
            .take(filename_length)
        {
            *byte = b'x';
        }
        let error = read_entity_payload(
            &encoded,
            current_platform(),
            &context,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )
        .expect_err("Conflicting identity fields must not be discarded");
        assert!(format!("{error:#}").contains("filename disagrees"));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_shared_environment_provenance() -> Result<()> {
        let temp = tempdir()?;
        let journal_path = temp.path().join("sharing.cscjournal");
        let mut writer = StateJournal::create_at_path(
            &journal_path,
            &temp.path().join("sharing.cscdesc"),
            &[],
            temp.path(),
        )?;
        let environment = writer
            .environment
            .clone()
            .context("Missing writer environment")?;
        let distinct = Arc::new(EnvDescription {
            os: "original-foreign-environment".to_owned(),
            ..EnvDescription::default()
        });
        let mut entity = FileEntity::from_vec(b"parent".to_vec());
        entity.identity.relative_path = Some(PathBuf::from("parent"));
        entity.metadata.environment = Some(Arc::clone(&environment));
        let mut child = FileEntity::from_vec(b"child".to_vec());
        child.metadata.environment = Some(Arc::clone(&distinct));
        entity.streams.push(AttachedStream {
            name: None,
            kind: StreamKind::MacOsResourceFork,
            entity: Box::new(child),
            data: None,
            payload: None,
        });
        entity.streams.push(AttachedStream {
            name: None,
            kind: StreamKind::MacOsResourceFork,
            entity: Box::new(FileEntity::from_vec(b"unknown".to_vec())),
            data: None,
            payload: None,
        });
        writer.record_entity(&entity);
        let mut unknown = FileEntity::from_vec(b"unknown".to_vec());
        unknown.identity.relative_path = Some(PathBuf::from("unknown"));
        writer.record_entity(&unknown);
        let mut equal = FileEntity::from_vec(b"equal".to_vec());
        equal.identity.relative_path = Some(PathBuf::from("equal"));
        equal.metadata.environment = Some(Arc::new((*environment).clone()));
        writer.record_entity(&equal);
        writer.commit_batch()?;
        let snapshot = read_journal_snapshot(&journal_path)?;
        let stored = snapshot
            .environment
            .as_ref()
            .context("Missing persisted environment")?;
        let parent = snapshot
            .committed_entities
            .get(b"parent".as_slice())
            .context("Missing parent")?;
        assert!(
            parent
                .metadata
                .environment
                .as_ref()
                .is_some_and(|value| Arc::ptr_eq(value, stored))
        );
        assert_eq!(
            parent.streams[0].entity.metadata.environment.as_ref(),
            Some(&distinct)
        );
        assert!(parent.streams[1].entity.metadata.environment.is_none());
        assert!(
            snapshot
                .committed_entities
                .get(b"unknown".as_slice())
                .context("Missing unknown")?
                .metadata
                .environment
                .is_none()
        );
        assert!(
            snapshot
                .committed_entities
                .get(b"equal".as_slice())
                .context("Missing equal")?
                .metadata
                .environment
                .as_ref()
                .is_some_and(|value| Arc::ptr_eq(value, stored))
        );
        let mut payload = Vec::new();
        write_entity_payload(&mut payload, &entity, writer.writer.context())?;
        assert!(
            read_entity_payload(
                &payload,
                current_platform(),
                &SharedValueContext::default(),
                &ctb_formats_dcstring::DcProjectionPolicy::strict()
            )
            .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_legacy_resume_refused_and_v5_unknown_environment_preserved()
    -> Result<()> {
        let temp = tempdir()?;

        // 1. Legacy v1 journal must be refused by open_for_resume without modifying disk bytes
        let v1_path = temp.path().join("legacy_v1.cscjournal");
        let mut v1_bytes = JOURNAL_MAGIC_V1.to_vec();
        v1_bytes.extend_from_slice(&[TAG_SESSION_HEADER, current_platform()]);
        write_u32(&mut v1_bytes, 0)?;
        write_bytes(&mut v1_bytes, b"")?;
        v1_bytes.push(TAG_JOB_COMPLETED);
        fs::write(&v1_path, &v1_bytes)?;
        let v1_snapshot = read_journal_snapshot(&v1_path)?;
        assert!(
            StateJournal::open_for_resume(
                &v1_path,
                &temp.path().join("legacy_v1.cscdesc"),
                &v1_snapshot
            )
            .is_err(),
            "Resuming a legacy v1 journal must fail with an error"
        );
        assert_eq!(
            fs::read(&v1_path)?,
            v1_bytes,
            "Refused v1 journal must remain unmodified"
        );

        // 2. Legacy v4 (DcMixed1) journal must be refused by open_for_resume without modifying disk bytes
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: PathBuf::new(),
            origin_platform: u32::from(current_platform()),
            environment: None,
        };
        let v6_bytes = stream::JournalWriter::new(
            Vec::new(),
            &session,
            stream::JournalMagic::JournalV6,
        )?
        .finish()?;
        let v6_mstr = DcMstring::from_slice(
            v6_bytes.get(8..).context("Missing v6 payload")?,
        )?;
        let (dcmm1_payload, _) =
            ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm1(&v6_mstr)?;
        let mut v4_bytes = JOURNAL_MAGIC_V4.to_vec();
        v4_bytes.extend_from_slice(&dcmm1_payload);
        let v4_path = temp.path().join("legacy_v4.cscjournal");
        fs::write(&v4_path, &v4_bytes)?;
        let v4_snapshot = read_journal_snapshot(&v4_path)?;
        assert!(
            StateJournal::open_for_resume(
                &v4_path,
                &temp.path().join("legacy_v4.cscdesc"),
                &v4_snapshot
            )
            .is_err(),
            "Resuming a legacy v4 (DcMixed1) journal must fail with an error"
        );
        assert_eq!(
            fs::read(&v4_path)?,
            v4_bytes,
            "Refused v4 journal must remain unmodified"
        );
        assert!(
            read_journal_snapshot(&v4_path)?.is_completed,
            "Refused v4 journal must remain readable"
        );

        // Legacy v5 (DcMixed2) journal must also be refused by open_for_resume without modifying disk bytes
        let (dcmm2_payload, _) =
            ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2(&v6_mstr)?;
        let mut v5_bytes = JOURNAL_MAGIC_V5.to_vec();
        v5_bytes.extend_from_slice(&dcmm2_payload);
        let v5_path = temp.path().join("legacy_v5.cscjournal");
        fs::write(&v5_path, &v5_bytes)?;
        let v5_snapshot = read_journal_snapshot(&v5_path)?;
        assert!(
            StateJournal::open_for_resume(
                &v5_path,
                &temp.path().join("legacy_v5.cscdesc"),
                &v5_snapshot
            )
            .is_err(),
            "Resuming a legacy v5 (DcMixed2) journal must fail with an error"
        );
        assert_eq!(
            fs::read(&v5_path)?,
            v5_bytes,
            "Refused v5 journal must remain unmodified"
        );
        assert!(
            read_journal_snapshot(&v5_path)?.is_completed,
            "Refused v5 journal must remain readable"
        );

        // Mismatched outer magic and inner DcMixed UUID must be rejected
        let mut mismatched_v4 = JOURNAL_MAGIC_V4.to_vec();
        mismatched_v4.extend_from_slice(v6_mstr.as_bytes());
        let mismatched_v4_path = temp.path().join("mismatched_v4.cscjournal");
        fs::write(&mismatched_v4_path, &mismatched_v4)?;
        assert!(read_journal_snapshot(&mismatched_v4_path).is_err());

        // 3. Modern v6 (DcMixed3) journal with environment: None preserves unknown environment across resume
        let v6_path = temp.path().join("modern_v6.cscjournal");
        fs::write(&v6_path, v6_bytes)?;
        let snapshot = read_journal_snapshot(&v6_path)?;
        let mut writer = StateJournal::open_for_resume(
            &v6_path,
            &temp.path().join("modern_v6.cscdesc"),
            &snapshot,
        )?;
        assert!(writer.environment.is_none());
        let mut entity = FileEntity::from_vec(b"unknown".to_vec());
        entity.identity.relative_path = Some(PathBuf::from("unknown"));
        writer.record_entity(&entity);
        writer.commit_batch()?;
        let snapshot = read_journal_snapshot(&v6_path)?;
        assert!(snapshot.environment.is_none());
        assert!(
            snapshot
                .committed_entities
                .get(b"unknown".as_slice())
                .context("Missing resumed entity")?
                .metadata
                .environment
                .is_none()
        );
        Ok(())
    }
}
