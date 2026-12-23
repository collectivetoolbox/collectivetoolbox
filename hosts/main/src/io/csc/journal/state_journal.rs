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

//! Durable [`StateJournal`] session writer, batch commit, resume loader, and `.cscdesc` status updater.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl StateJournal {
    /// Creates a new state journal at the specified path.
    /// Fails with an error if either file already exists.
    pub fn create_at_path(
        journal_path: &Path,
        desc_path: &Path,
        sources: &[PathBuf],
        destination: &Path,
    ) -> Result<Self> {
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.mode(0o600);
        let file = opts
            .open(journal_path)
            .with_context(|| {
                format!(
                    "Failed to create state journal (file already exists or inaccessible): {}",
                    journal_path.display()
                )
            })?;

        let env = ctb_io_environment::capture_quick_arc();
        let session = JournalSessionRecord {
            sources: sources.to_vec(),
            destination: destination.to_path_buf(),
            origin_platform: u32::from(current_platform()),
            environment: Some(Arc::clone(&env)),
        };
        let mut writer = stream::JournalWriter::new(
            BufWriter::new(file),
            &session,
            stream::JournalMagic::JournalV6,
        )?;
        Self::sync_output(writer.output_mut())?;

        let jw = Self {
            journal_path: journal_path.to_path_buf(),
            desc_path: desc_path.to_path_buf(),
            writer,
            sources: sources.to_vec(),
            destination: destination.to_path_buf(),
            current_batch_id: 0,
            uncommitted_entities: Vec::new(),
            committed_entities: HashMap::new(),
            total_committed_files: 0,
            total_committed_bytes: 0,
            noatime_used: false,
            environment: Some(env),
            snapshot: None,
            errors: Vec::new(),
            warnings: Vec::new(),
            pending_descriptor_status: None,
            applied_directories: HashMap::new(),
            move_sources: HashMap::new(),
            defer_completion: false,
        };

        jw.update_desc_file("InProgress")?;
        Ok(jw)
    }

    /// Creates a new timestamped state journal directly in the user's home directory.
    /// Fails with an error if either file already exists.
    pub fn create_new(
        home_dir: &Path,
        sources: &[PathBuf],
        destination: &Path,
    ) -> Result<Self> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("System clock before Unix epoch")?;
        let secs = now.as_secs();
        let nanos = now.subsec_nanos();
        let pid = std::process::id();
        let base_name = format!("csc_state_{secs}_{nanos}_{pid}");

        let journal_path = home_dir.join(format!("{base_name}.cscjournal"));
        let desc_path = home_dir.join(format!("{base_name}.cscdesc"));
        Self::create_at_path(&journal_path, &desc_path, sources, destination)
    }

    /// Reopens a journal, preserving all committed bytes and completion markers.
    /// Previously completed journals explicitly begin a new writable session.
    /// Legacy journals (prior to `CSCJRNL6` / `DcMixed3`) are rejected with an error.
    pub fn open_for_resume(
        journal_path: &Path,
        desc_path: &Path,
        snapshot: &JournalSnapshot,
    ) -> Result<Self> {
        let mut header = [0_u8; 8 + ctb_formats_dcstring::DCMM_HEADER_LEN];
        {
            let mut f = File::open(journal_path).with_context(|| {
                format!(
                    "Failed to open state journal: {}",
                    journal_path.display()
                )
            })?;
            f.read_exact(&mut header).with_context(|| {
                format!(
                    "State journal header is too short to resume: {}",
                    journal_path.display()
                )
            })?;
        }
        ensure!(
            header.get(..8) == Some(JOURNAL_MAGIC_V6.as_slice())
                && header.get(8..13)
                    == Some(ctb_formats_dcstring::DCMM_MAGIC.as_slice())
                && header.get(13..29)
                    == Some(ctb_formats_dcstring::DCMM_UUID.as_slice()),
            "Cannot resume a legacy CSC journal (expected CSCJRNL6 / DcMixed3): {}",
            journal_path.display()
        );

        let mut file = OpenOptions::new()
            .write(true)
            .open(journal_path)
            .with_context(|| {
                format!(
                    "Failed to reopen state journal: {}",
                    journal_path.display()
                )
            })?;
        let mut total_bytes = 0_u64;
        let mut total_files = 0_u64;
        for e in snapshot.committed_entities.values() {
            if let FileEntityKind::Regular { size, .. } = e.kind {
                total_bytes = total_bytes.saturating_add(size);
                total_files = total_files.saturating_add(1);
            }
        }

        file.set_len(snapshot.valid_length)
            .context("Failed to discard uncommitted journal tail")?;
        file.sync_all()?;
        std::io::Seek::seek(&mut file, std::io::SeekFrom::End(0))?;
        let session = JournalSessionRecord {
            sources: snapshot.sources.clone(),
            destination: snapshot.destination.clone(),
            origin_platform: u32::from(snapshot.origin_platform),
            environment: snapshot.environment.clone(),
        };
        let writer = stream::JournalWriter::resume_output(
            BufWriter::new(file),
            &session,
            snapshot.last_batch_id,
            false,
        )?;
        Ok(Self {
            journal_path: journal_path.to_path_buf(),
            desc_path: desc_path.to_path_buf(),
            writer,
            sources: snapshot.sources.clone(),
            destination: snapshot.destination.clone(),
            current_batch_id: snapshot.last_batch_id,
            uncommitted_entities: Vec::new(),
            committed_entities: snapshot.committed_entities.clone(),
            total_committed_files: total_files,
            total_committed_bytes: total_bytes,
            noatime_used: snapshot.noatime_used,
            environment: snapshot.environment.clone(),
            snapshot: Some(snapshot.clone()),
            errors: snapshot.errors.clone(),
            warnings: snapshot.warnings.clone(),
            pending_descriptor_status: None,
            applied_directories: snapshot.applied_directories.clone(),
            move_sources: snapshot.move_sources.clone(),
            defer_completion: false,
        })
    }

    /// Configures whether `execute_copy_pipeline` should defer marking the journal
    /// completed (e.g., until source deletion finishes in a move operation).
    pub fn set_defer_completion(&mut self, defer: bool) {
        self.defer_completion = defer;
    }

    /// Whether completion marking is deferred until post-copy move cleanup completes.
    #[must_use]
    pub const fn defer_completion(&self) -> bool {
        self.defer_completion
    }

    /// Read-only map of all committed entities in this journal session.
    #[must_use]
    pub fn committed_entities(&self) -> &HashMap<Vec<u8>, FileEntity> {
        &self.committed_entities
    }

    /// Read-only map of all durable move source inventory and disposition records.
    #[must_use]
    pub fn move_sources(&self) -> &HashMap<PathBuf, MoveSourceRecord> {
        &self.move_sources
    }

    /// Inserts or updates a move source inventory record in memory.
    pub fn record_move_source(&mut self, record: MoveSourceRecord) {
        self.move_sources.insert(record.source_path.clone(), record);
    }

    /// Inserts or updates move source inventory records and flushes `.cscdesc` durably.
    pub fn record_move_sources_durable(
        &mut self,
        records: impl IntoIterator<Item = MoveSourceRecord>,
    ) -> Result<()> {
        for record in records {
            self.move_sources.insert(record.source_path.clone(), record);
        }
        self.persist_descriptor("InProgress".to_owned())
    }

    /// Updates the durable disposition of a move source entry and flushes `.cscdesc` durably.
    pub fn update_move_source_disposition_durable(
        &mut self,
        source_path: &Path,
        disposition: MoveSourceDisposition,
    ) -> Result<()> {
        let record =
            self.move_sources.get_mut(source_path).with_context(|| {
                format!(
                    "Missing move source inventory record for {}",
                    source_path.display()
                )
            })?;
        record.disposition = disposition;
        self.persist_descriptor("InProgress".to_owned())
    }

    /// Looks up the committed [`FileEntity`] corresponding to a [`MoveSourceRecord`].
    #[must_use]
    pub fn committed_entity_for_move_source<'a>(
        &'a self,
        record: &MoveSourceRecord,
    ) -> Option<&'a FileEntity> {
        if let Some(ref rel) = record.committed_relative_path {
            let rel_bytes = rel.as_os_str().as_encoded_bytes();
            if let Some(entity) = self.committed_entities.get(rel_bytes) {
                return Some(entity);
            }
            if let Some(mat_rel) = self.materialized_path_for(rel) {
                if let Some(entity) = self
                    .committed_entities
                    .get(mat_rel.as_os_str().as_encoded_bytes())
                {
                    return Some(entity);
                }
            }
        }
        if let Some(ref expected_key) = record.source_identity {
            for entity in self.committed_entities.values() {
                if let FileOrigin::Filesystem { key, .. } =
                    &entity.identity.origin
                {
                    if key == expected_key && entity.is_dir() == record.is_dir {
                        return Some(entity);
                    }
                }
            }
        }
        None
    }

    /// Records an applied destination directory identity receipt for crash recovery.
    pub fn record_applied_directory(
        &mut self,
        relative: PathBuf,
        identity: InodeKey,
    ) {
        self.applied_directories.insert(relative, identity);
    }

    /// Read-only map of all applied destination directory identity receipts.
    #[must_use]
    pub fn applied_directories(&self) -> &HashMap<PathBuf, InodeKey> {
        &self.applied_directories
    }

    /// Records whether `O_NOATIME` was successfully used for payload operations.
    pub fn record_noatime_used(&mut self, used: bool) {
        if used {
            self.noatime_used = true;
        }
    }

    /// Whether `O_NOATIME` was used during this journal session.
    #[must_use]
    pub const fn noatime_used(&self) -> bool {
        self.noatime_used
    }

    pub(super) fn sync_output(writer: &mut BufWriter<File>) -> Result<()> {
        writer.flush()?;
        writer.get_ref().sync_data()?;
        Ok(())
    }

    /// Queues a `FileEntity` for transactional commit.
    /// In copy mode, stream payloads are stripped so that `.cscjournal` records
    /// only stream metadata and checksums rather than duplicating stream bodies.
    /// A poisoned or completed writer retains the item; the next commit fails.
    pub fn record_entity(&mut self, entity: &FileEntity) {
        let mut entity = entity.clone();
        entity.strip_stream_bodies();
        self.uncommitted_entities.push(entity);
    }

    /// Commits all pending items to disk with an explicit fsync, advancing the transaction.
    pub fn commit_batch(&mut self) -> Result<()> {
        self.ensure_ready()?;
        if self.uncommitted_entities.is_empty() {
            return Ok(());
        }

        self.writer
            .write_batch(&self.uncommitted_entities, Self::sync_output)?;
        self.current_batch_id = self.writer.sequence();
        for entity in &self.uncommitted_entities {
            if let FileEntityKind::Regular { size, .. } = entity.kind {
                self.total_committed_files =
                    self.total_committed_files.saturating_add(1);
                self.total_committed_bytes =
                    self.total_committed_bytes.saturating_add(size);
            }
            let path_key = match entity.identity.path_bytes() {
                Some(bytes) => bytes.to_vec(),
                None => Vec::new(),
            };
            if let Some(source_rel) = entity.metadata.source_relative_path() {
                let source_bytes = source_rel.as_os_str().as_encoded_bytes();
                if source_bytes != path_key.as_slice() {
                    self.committed_entities.remove(source_bytes);
                }
            }
            self.committed_entities.insert(path_key, entity.clone());
        }

        self.uncommitted_entities.clear();
        self.persist_descriptor("InProgress".to_owned())?;
        Ok(())
    }

    /// Marks the job as completely finished and updates the `.cscdesc` companion file.
    pub fn mark_completed(&mut self) -> Result<()> {
        self.commit_batch()?;
        self.writer.complete(Self::sync_output)?;
        if self.errors.is_empty() && !self.warnings.is_empty() {
            self.persist_descriptor(format!(
                "Completed with {} warning(s)",
                self.warnings.len()
            ))?;
        } else if self.errors.is_empty() {
            self.persist_descriptor("Completed".to_owned())?;
        } else {
            self.persist_descriptor(format!(
                "Completed with {} error(s)",
                self.errors.len()
            ))?;
        }
        Ok(())
    }

    /// Records an item or operational error directly into the state journal and descriptor.
    pub fn record_error(&mut self, error: &JournalErrorRecord) -> Result<()> {
        self.ensure_ready()?;
        self.writer.record_error_durable(error, Self::sync_output)?;
        self.errors.push(error.clone());
        self.persist_descriptor("InProgress".to_owned())?;
        Ok(())
    }

    /// Records a caveat or operational warning directly into the state journal and descriptor.
    pub fn record_warning(&mut self, code: &str, message: &str) -> Result<()> {
        self.ensure_ready()?;
        // Reason for fallback: pre-epoch system clock failure defaults warning timestamp to 0
        let now_sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_secs()).ok())
            .unwrap_or(0);
        let record = JournalWarningRecord {
            code: code.to_string(),
            message: message.to_string(),
            timestamp_sec: now_sec,
        };
        self.writer
            .record_warning_durable(&record, Self::sync_output)?;
        self.warnings.push(record);
        self.persist_descriptor("InProgress".to_owned())?;
        Ok(())
    }

    /// Marks the job as failed with a specified reason and updates `.cscdesc`.
    pub fn mark_failed(&mut self, reason: &str) -> Result<()> {
        self.commit_batch().with_context(|| format!("Failed to commit pending journal records while marking failure: {reason}"))?;
        self.writer.transaction(|_, _| Ok(()), Self::sync_output)?;
        let status = format!("Failed: {reason}");
        self.persist_descriptor(status)?;
        Ok(())
    }

    fn ensure_ready(&self) -> Result<()> {
        ensure!(
            self.pending_descriptor_status.is_none(),
            "Journal metadata repair pending; call retry_descriptor before writing"
        );
        self.writer.ensure_ready()
    }

    /// Returns the descriptor status awaiting metadata-only repair.
    #[must_use]
    pub fn pending_descriptor_status(&self) -> Option<&str> {
        self.pending_descriptor_status.as_deref()
    }

    fn persist_descriptor(&mut self, status: String) -> Result<()> {
        self.pending_descriptor_status = Some(status);
        self.retry_descriptor()
    }

    /// Retries only a pending descriptor update, without writing journal bytes.
    /// Failure retains the pending status and blocks further journal writes.
    /// Success does not reopen a completed writer or permit duplicate completion.
    pub fn retry_descriptor(&mut self) -> Result<()> {
        let status = self
            .pending_descriptor_status
            .as_deref()
            .context("No journal descriptor repair is pending")?;
        self.update_desc_file(status)
            .context("Journal operation is durable but descriptor update failed; retry_descriptor is required")?;
        self.pending_descriptor_status = None;
        Ok(())
    }

    /// Slice of all errors recorded during this journal session.
    #[must_use]
    pub fn errors(&self) -> &[JournalErrorRecord] {
        &self.errors
    }

    /// Slice of all warnings and caveats recorded during this journal session.
    #[must_use]
    pub fn warnings(&self) -> &[JournalWarningRecord] {
        &self.warnings
    }

    fn update_desc_file(&self, status: &str) -> Result<()> {
        use std::fmt::Write;
        let mut desc_text = String::new();
        writeln!(desc_text, "CSC State File")?;
        writeln!(desc_text, "Status: {status}")?;
        writeln!(desc_text, "FilesCommitted: {}", self.total_committed_files)?;
        writeln!(desc_text, "BytesCommitted: {}", self.total_committed_bytes)?;
        writeln!(desc_text, "ErrorsCount: {}", self.errors.len())?;
        if !self.errors.is_empty() {
            writeln!(desc_text, "Errors:")?;
            for err in &self.errors {
                writeln!(
                    desc_text,
                    "  - [{:?}] {}: {}",
                    err.stage,
                    ctb_formats_string::escape_path_human_readable(&err.path),
                    err.error_message
                )?;
            }
        }
        writeln!(desc_text, "WarningsCount: {}", self.warnings.len())?;
        if !self.warnings.is_empty() {
            writeln!(desc_text, "Warnings:")?;
            for warn in &self.warnings {
                writeln!(desc_text, "  - [{}]: {}", warn.code, warn.message)?;
            }
        }
        writeln!(desc_text, "Sources:")?;
        for s in &self.sources {
            writeln!(
                desc_text,
                "  - {}",
                ctb_formats_string::escape_path_human_readable(s)
            )?;
        }
        writeln!(
            desc_text,
            "Destination: {}",
            ctb_formats_string::escape_path_human_readable(&self.destination)
        )?;
        writeln!(desc_text, "NoatimeUsed: {}", self.noatime_used)?;
        if !self.applied_directories.is_empty() {
            writeln!(desc_text, "AppliedDirectories:")?;
            let mut sorted: Vec<_> = self.applied_directories.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(b.0));
            for (rel, id) in sorted {
                let receipt = AppliedDirectoryReceipt {
                    relative: rel.clone(),
                    identity: id.clone(),
                };
                let line = serde_json::to_string(&receipt)?;
                writeln!(desc_text, "  - {line}")?;
            }
        }
        if !self.move_sources.is_empty() {
            writeln!(desc_text, "MoveSources:")?;
            let mut sorted: Vec<_> = self.move_sources.iter().collect();
            sorted.sort_by(|a, b| a.0.cmp(b.0));
            for (_, record) in sorted {
                let line = serde_json::to_string(record)?;
                writeln!(desc_text, "  - {line}")?;
            }
        }

        ctb_io::file::write_file_durable(&self.desc_path, desc_text.as_bytes())
    }

    #[must_use]
    pub fn journal_path(&self) -> &Path {
        &self.journal_path
    }

    #[must_use]
    pub fn desc_path(&self) -> &Path {
        &self.desc_path
    }

    #[must_use]
    pub fn destination(&self) -> &Path {
        &self.destination
    }

    #[must_use]
    pub fn snapshot(&self) -> Option<&JournalSnapshot> {
        self.snapshot.as_ref()
    }

    /// Returns the actual relative path where `source_rel` was materialized on disk,
    /// checking uncommitted records first and then any loaded journal snapshot.
    #[must_use]
    pub fn materialized_path_for(&self, source_rel: &Path) -> Option<PathBuf> {
        for entity in self.uncommitted_entities.iter().rev() {
            if entity.metadata.source_relative_path().as_deref()
                == Some(source_rel)
            {
                return entity
                    .metadata
                    .materialized_relative_path()
                    .or_else(|| entity.identity.relative_path.clone());
            }
            if entity.identity.relative_path.as_deref() == Some(source_rel) {
                return entity
                    .metadata
                    .materialized_relative_path()
                    .or_else(|| entity.identity.relative_path.clone());
            }
        }
        self.snapshot
            .as_ref()
            .and_then(|snap| snap.materialized_path_for(source_rel))
    }
}

/// Resolves a manifest path or directory into a `.cscjournal` file path.
pub fn resolve_journal_path(path: &Path) -> Result<PathBuf> {
    if path.is_file() {
        if path.extension().and_then(|e| e.to_str()) == Some("cscdesc") {
            return Ok(path.with_extension("cscjournal"));
        }
        return Ok(path.to_path_buf());
    }

    if path.is_dir() {
        let mut candidates = Vec::new();
        for entry in ctb_io::file::read_dir_raw(path)? {
            let entry = entry?;
            let p = entry.path();
            let ext = p.extension().and_then(|e| e.to_str());
            if ext == Some("cscjournal") || ext == Some("cscarchive") {
                if let Ok(meta) = p.metadata() {
                    // Reason for fallback: filesystems lacking mtime support default to UNIX_EPOCH so missing timestamps sort oldest
                    let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                    candidates.push((mtime, p));
                }
            }
        }
        candidates.sort_by(|a, b| b.0.cmp(&a.0));
        if let Some((_, newest)) = candidates.into_iter().next() {
            return Ok(newest);
        }
    }

    anyhow::bail!(
        "Could not find valid .cscjournal or .cscarchive file from path: {}",
        path.display()
    )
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


    #[cfg(unix)]
    #[crate::ctb_test]
    fn journal_failed_commit_preserves_counters_queue_and_refuses_retry()
    -> Result<()> {
        for fault in ["encoding", "write", "flush", "sync"] {
            let temporary = tempdir()?;
            let journal = temporary.path().join("copy.cscjournal");
            let description = temporary.path().join("copy.cscdesc");
            let mut writer = StateJournal::create_at_path(
                &journal,
                &description,
                &[],
                temporary.path(),
            )?;
            let entity = FileEntity::from_vec(b"payload".to_vec());
            writer.record_entity(&entity);
            writer.commit_batch()?;
            writer.record_entity(&entity);
            let mut second = entity.clone();
            if fault == "encoding" {
                second.metadata.read_time = Some(
                    UNIX_EPOCH
                        .checked_sub(std::time::Duration::from_secs(1))
                        .context("Test time underflow")?,
                );
            }
            writer.record_entity(&second);
            let mut _sync_pipe_reader = None;
            match fault {
                "write" => {
                    let output = File::open(&journal)?;
                    writer.writer = writer
                        .writer
                        .map_output(|_| BufWriter::with_capacity(0, output));
                }
                "flush" => {
                    let output = File::open(&journal)?;
                    writer.writer =
                        writer.writer.map_output(|_| BufWriter::new(output));
                }
                "sync" => {
                    let (reader_pipe, writer_pipe) = std::io::pipe()?;
                    _sync_pipe_reader = Some(reader_pipe);
                    let output =
                        File::from(std::os::fd::OwnedFd::from(writer_pipe));
                    writer.writer =
                        writer.writer.map_output(|_| BufWriter::new(output));
                }
                _ => {}
            }
            let description_before = fs::read(&description)?;
            ensure!(writer.commit_batch().is_err(), "Accepted {fault} failure");
            ensure!(
                writer.current_batch_id == 1
                    && writer.total_committed_files == 1
                    && writer.total_committed_bytes == 7
            );
            ensure!(writer.uncommitted_entities == vec![entity, second]);
            ensure!(writer.writer.is_failed());
            let bytes_after_failure = fs::read(&journal)?;
            ensure!(writer.commit_batch().is_err());
            ensure!(writer.mark_completed().is_err());
            ensure!(writer.record_warning("late", "must fail").is_err());
            ensure!(writer.mark_failed("failed commit").is_err());
            ensure!(
                writer.current_batch_id == 1
                    && writer.total_committed_files == 1
                    && writer.total_committed_bytes == 7
            );
            ensure!(writer.uncommitted_entities.len() == 2);
            ensure!(
                fs::read(&journal)? == bytes_after_failure
                    && fs::read(&description)? == description_before
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_descriptor_failure_requires_metadata_only_repair() -> Result<()>
    {
        for operation in ["batch", "completion", "warning", "error", "failure"]
        {
            let temporary = tempdir()?;
            let journal = temporary.path().join("copy.cscjournal");
            let description = temporary.path().join("copy.cscdesc");
            let mut writer = StateJournal::create_at_path(
                &journal,
                &description,
                &[],
                Path::new(""),
            )?;
            let mut entity = FileEntity::from_vec(b"payload".to_vec());
            entity.identity.relative_path = Some("payload".into());
            writer.record_entity(&entity);
            writer.commit_batch()?;
            let error = JournalErrorRecord::from_error(
                temporary.path(),
                JournalErrorStage::PayloadRead,
                &anyhow::anyhow!("injected"),
            );
            if operation == "completion" {
                writer.record_error(&error)?;
            }
            fs::remove_file(&description)?;
            fs::create_dir(&description)?;
            let result = match operation {
                "batch" => {
                    entity.identity.relative_path = Some("second".into());
                    writer.record_entity(&entity);
                    writer.commit_batch()
                }
                "completion" => writer.mark_completed(),
                "warning" => writer.record_warning("injected", "warning"),
                "error" => writer.record_error(&error),
                _ => writer.mark_failed("injected"),
            };
            ensure!(
                format!(
                    "{:#}",
                    result.expect_err("Descriptor failure must propagate")
                )
                .contains("operation is durable")
            );
            let status = writer
                .pending_descriptor_status()
                .context("Missing pending descriptor")?
                .to_owned();
            ensure!(
                status
                    == match operation {
                        "completion" => "Completed with 1 error(s)",
                        "failure" => "Failed: injected",
                        _ => "InProgress",
                    }
            );
            let bytes = fs::read(&journal)?;
            let counters = (
                writer.current_batch_id,
                writer.total_committed_files,
                writer.total_committed_bytes,
            );
            ensure!(writer.uncommitted_entities.is_empty());
            ensure!(!writer.writer.is_failed());
            ensure!(writer.retry_descriptor().is_err());
            ensure!(writer.commit_batch().is_err());
            ensure!(writer.mark_completed().is_err());
            ensure!(writer.record_warning("blocked", "blocked").is_err());
            ensure!(writer.record_error(&error).is_err());
            ensure!(writer.mark_failed("blocked").is_err());
            ensure!(
                writer.pending_descriptor_status() == Some(status.as_str())
            );
            ensure!(fs::read(&journal)? == bytes);
            fs::remove_dir(&description)?;
            writer.retry_descriptor()?;
            ensure!(writer.pending_descriptor_status().is_none());
            ensure!(fs::read(&journal)? == bytes);
            ensure!(
                (
                    writer.current_batch_id,
                    writer.total_committed_files,
                    writer.total_committed_bytes
                ) == counters
            );
            let descriptor = fs::read_to_string(&description)?;
            ensure!(descriptor.contains(&format!("Status: {status}\n")));
            ensure!(descriptor.contains(&format!(
                "FilesCommitted: {}\nBytesCommitted: {}\n",
                counters.1, counters.2
            )));
            ensure!(descriptor.contains(&format!(
                "ErrorsCount: {}\n",
                writer.errors().len()
            )));
            ensure!(descriptor.contains(&format!(
                "WarningsCount: {}\n",
                writer.warnings().len()
            )));
            ensure!(writer.retry_descriptor().is_err());
            if operation == "completion" {
                ensure!(writer.mark_completed().is_err());
                ensure!(writer.record_warning("late", "late").is_err());
                ensure!(fs::read(&journal)? == bytes);
            } else {
                writer.mark_completed()?;
            }
            let snapshot = read_journal_snapshot(&journal)?;
            ensure!(
                snapshot.is_completed && snapshot.last_batch_id == counters.0
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_resume_preserves_completed_diagnostics_and_prefix() -> Result<()>
    {
        let temporary = tempdir()?;
        let journal = temporary.path().join("copy.cscjournal");
        let description = temporary.path().join("copy.cscdesc");
        let mut writer = StateJournal::create_at_path(
            &journal,
            &description,
            &[],
            Path::new(""),
        )?;
        let mut entity = FileEntity::from_vec(b"original".to_vec());
        entity.identity.relative_path = Some("original".into());
        writer.record_entity(&entity);
        writer.mark_completed()?;
        drop(writer);
        let warning = JournalWarningRecord {
            code: "historical".into(),
            message: "warning".into(),
            timestamp_sec: 1,
        };
        let error = JournalErrorRecord::from_error(
            temporary.path(),
            JournalErrorStage::PayloadRead,
            &anyhow::anyhow!("historical"),
        );
        let mut output = OpenOptions::new().append(true).open(&journal)?;
        let mut diagnostics = DcMstring::new();
        JournalWarningRecordPayload::from_record(&warning)
            .encode_dc_mixed(&mut diagnostics)?;
        JournalErrorRecordPayload::from_record(&error)?
            .encode_dc_mixed(&mut diagnostics)?;
        output.write_all(diagnostics.payload_bytes())?;
        output.sync_all()?;
        drop(output);
        let prefix = fs::read(&journal)?;
        let snapshot = read_journal_snapshot(&journal)?;
        ensure!(
            snapshot.is_completed
                && snapshot.valid_length == u64::try_from(prefix.len())?
        );
        let mut resumed =
            StateJournal::open_for_resume(&journal, &description, &snapshot)?;
        ensure!(fs::read(&journal)? == prefix);
        entity.identity.relative_path = Some("resumed".into());
        resumed.record_entity(&entity);
        resumed.commit_batch()?;
        let snapshot = read_journal_snapshot(&journal)?;
        ensure!(!snapshot.is_completed && snapshot.last_batch_id == 2);
        ensure!(
            snapshot.is_committed(b"original")
                && snapshot.is_committed(b"resumed")
        );
        ensure!(
            snapshot.warnings.len() == 1
                && snapshot.warnings.first() == Some(&warning)
        );
        ensure!(
            snapshot.errors.len() == 1
                && snapshot.errors.first() == Some(&error)
        );
        resumed.mark_completed()?;
        ensure!(fs::read(&journal)?.starts_with(&prefix));
        let snapshot = read_journal_snapshot(&journal)?;
        ensure!(
            snapshot.is_completed
                && snapshot.errors.len() == 1
                && snapshot.warnings.len() == 1
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn journal_completion_refuses_reuse_and_explicit_resume_reopens()
    -> Result<()> {
        let temporary = tempdir()?;
        let journal = temporary.path().join("copy.cscjournal");
        let description = temporary.path().join("copy.cscdesc");
        let mut writer = StateJournal::create_at_path(
            &journal,
            &description,
            &[],
            temporary.path(),
        )?;
        writer.mark_completed()?;
        let completed = fs::read(&journal)?;
        ensure!(writer.mark_completed().is_err());
        ensure!(writer.record_warning("late", "must fail").is_err());
        let error = JournalErrorRecord::from_error(
            temporary.path(),
            JournalErrorStage::PayloadRead,
            &anyhow::anyhow!("late"),
        );
        ensure!(writer.record_error(&error).is_err());
        let mut entity = FileEntity::from_vec(b"resumed".to_vec());
        entity.identity.relative_path = Some("resumed".into());
        writer.record_entity(&entity);
        ensure!(
            writer.commit_batch().is_err() && writer.mark_completed().is_err()
        );
        ensure!(
            writer.uncommitted_entities.len() == 1
                && writer.current_batch_id == 0
        );
        ensure!(fs::read(&journal)? == completed);
        drop(writer);
        let snapshot = read_journal_snapshot(&journal)?;
        ensure!(snapshot.is_completed);
        let mut resumed =
            StateJournal::open_for_resume(&journal, &description, &snapshot)?;
        ensure!(fs::read(&journal)? == completed);
        ensure!(read_journal_snapshot(&journal)?.is_completed);
        resumed.record_entity(&entity);
        resumed.commit_batch()?;
        ensure!(!read_journal_snapshot(&journal)?.is_completed);
        resumed.mark_completed()?;
        ensure!(fs::read(&journal)?.starts_with(&completed));
        let snapshot = read_journal_snapshot(&journal)?;
        ensure!(
            snapshot.is_completed
                && snapshot.last_batch_id == 1
                && snapshot.is_committed(b"resumed")
        );
        Ok(())
    }


    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_failed_copy_retains_captured_metadata_and_destination() {
        let _fs_lock = ctb_io::file::FS_CACHE_TEST_MUTEX.lock().unwrap();
        ctb_io::file::clear_filesystem_cache();
        let temp = tempdir().unwrap();
        let source = temp.path().join("link");
        let destination = temp.path().join("destination");
        let state = temp.path().join("state");
        fs::create_dir(&state).unwrap();
        std::os::unix::fs::symlink("missing-target", &source).unwrap();
        fs::write(&destination, b"old destination").unwrap();
        let _ = std::fs::read_link(&source);
        let original =
            ctb_io::file::FileEntity::from_filesystem(&source, None).unwrap();
        assert!(
            original
                .metadata
                .timestamps
                .as_ref()
                .and_then(|ts| ts.birthtime_sec)
                .is_some()
        );
        let mut args = default_test_args(
            vec![source.clone(), destination.clone()],
            state.clone(),
        );
        args.best_effort_metadata = false;
        assert!(run_csc(args).is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"old destination");
        assert!(fs::symlink_metadata(&source).is_ok());
        let journal = find_cscjournal(&state);
        let snapshot = crate::journal::read_journal_snapshot(&journal).unwrap();
        assert!(!snapshot.is_completed);
        let recorded = snapshot.committed_entities.values().next().unwrap();
        let mut expected_native = original.metadata.native.clone();
        let mut actual_native = recorded.metadata.native.clone();
        if let (Some(exp), Some(act)) =
            (&mut expected_native, &mut actual_native)
        {
            // Separate captures can cross a second boundary; readlink and
            // timestamp cleanup affect both components of atime/ctime.
            for name in [
                "statx.atime.sec",
                "statx.atime.nsec",
                "statx.ctime.sec",
                "statx.ctime.nsec",
            ] {
                exp.values.remove(name);
                act.values.remove(name);
            }
        }
        assert_eq!(actual_native, expected_native);
        let mut expected_ts = original.metadata.timestamps;
        let mut actual_ts = recorded.metadata.timestamps;
        if let Some(ref mut ts) = expected_ts {
            ts.atime_sec = 0;
            ts.atime_nsec = 0;
            ts.ctime_sec = 0;
            ts.ctime_nsec = 0;
        }
        if let Some(ref mut ts) = actual_ts {
            ts.atime_sec = 0;
            ts.atime_nsec = 0;
            ts.ctime_sec = 0;
            ts.ctime_nsec = 0;
        }
        assert_eq!(actual_ts, expected_ts);
        assert_eq!(
            recorded.metadata.platform_raw_flags,
            original.metadata.platform_raw_flags
        );
        assert_eq!(recorded.streams, original.streams);
        assert!(
            recorded
                .metadata
                .errors
                .iter()
                .any(|error| error.starts_with("Materialization failed:"))
        );
        assert!(snapshot.errors.iter().any(|error| matches!(
            error.stage,
            JournalErrorStage::Materialize
        )));
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_target_error_reporting_shows_target_file() {
        let temp = tempdir().expect("create tempdir");
        let scratch_file = temp.path().join("scratch.csc-tmp.12345");
        fs::write(&scratch_file, b"data").expect("write scratch");

        let intended_target = temp.path().join("my_real_file.bin");

        // Non-root user cannot chown to root (uid 0) unless running as root
        if nix::unistd::geteuid().as_raw() != 0 {
            let meta = ctb_io::file::FileMetadata {
                native: None,
                mode: Some(0o644),
                uid: Some(0),
                gid: Some(0),
                timestamps: Some(ctb_io::file::FileTimestamps {
                    atime_sec: 1_000_000,
                    atime_nsec: 0,
                    mtime_sec: 1_000_000,
                    mtime_nsec: 0,
                    ctime_sec: 1_000_000,
                    ctime_nsec: 0,
                    birthtime_sec: None,
                    birthtime_nsec: None,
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

            let err = ctb_io::file::apply_entity_metadata(
                &scratch_file,
                Some(&intended_target),
                &meta,
                false,
                false,
                true, // strict_lossless
                true,
            )
            .unwrap_err();

            let err_msg = format!("{err:#}");
            // The error MUST mention the intended destination path, and NOT the scratch temp file!
            assert!(
                err_msg.contains("my_real_file.bin"),
                "Error message should mention the intended target file: {err_msg}"
            );
            assert!(
                !err_msg.contains("scratch.csc-tmp.12345"),
                "Error message should NOT mention the scratch temp path: {err_msg}"
            );
        }
    }

    #[crate::ctb_test("tokio")]
    async fn test_journal_and_index_environment_metadata() {
        use crate::journal::{StateJournal, read_journal_snapshot};
        use ctb_io::file::entity::{FileEntity, FileEntityKind};
        use ctb_io::file::identity::{FileIdentity, FileOrigin};
        use ctb_io::file::metadata::{FileMetadata, FileTimestamps};
        use std::sync::Arc;
        use turso::{Builder, Value};

        let temp = tempdir().expect("tempdir");
        let journal_path = temp.path().join("test_env.cscjournal");
        let desc_path = temp.path().join("test_env.cscdesc");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&dest).expect("create dest");

        // 1. Create journal and verify environment is initialized
        let mut writer = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            &[src.clone()],
            &dest,
        )
        .expect("create_at_path");

        assert!(
            writer.environment.is_some(),
            "StateJournal should initialize environment"
        );

        let rel_path = PathBuf::from("file_a.txt");
        let entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(rel_path.clone()),
                enclosing_path: None,
                nlink: 1,
                hardlink_group: None,
            },
            metadata: FileMetadata {
                native: None,
                mode: Some(0o644),
                uid: Some(1000),
                gid: Some(1000),
                timestamps: Some(FileTimestamps {
                    atime_sec: 1_700_000_000,
                    atime_nsec: 0,
                    mtime_sec: 1_700_000_000,
                    mtime_nsec: 0,
                    ctime_sec: 1_700_000_000,
                    ctime_nsec: 0,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: None,
                }),
                flags: Some(Vec::new()),
                platform_raw_flags: None,
                read_time: None,
                filesystem_type: None,
                environment: writer.environment.clone(),
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size: 25,
                sha256: [0x11; 32],
                is_sparse: false,
                extents: Vec::new(),
            },
            streams: Vec::new(),
        };

        writer.record_entity(&entity);
        writer.commit_batch().expect("commit_batch");
        writer.mark_completed().expect("mark_completed");

        // 2. Read snapshot and verify the explicit environment reference is shared.
        let snapshot =
            read_journal_snapshot(&journal_path).expect("read snapshot");
        assert!(
            snapshot.environment.is_some(),
            "Snapshot should have decoded environment"
        );
        let snap_env = snapshot.environment.as_ref().unwrap();

        let committed = snapshot
            .committed_entities
            .get(b"file_a.txt".as_slice())
            .expect("committed entity");
        assert!(
            committed.metadata.environment.is_some(),
            "Entity should inherit deduplicated environment"
        );
        assert!(
            Arc::ptr_eq(
                snap_env,
                committed.metadata.environment.as_ref().unwrap()
            ),
            "Arc pointer should be shared (deduplicated)"
        );

        // 3. Backward compatibility: reading a synthetic journal without TAG_SESSION_ENV
        let legacy_journal_path = temp.path().join("legacy.cscjournal");
        let mut legacy_bytes = Vec::new();
        legacy_bytes.extend_from_slice(b"CTBCSCJ\x01");
        // TAG_SESSION_HEADER = 1, current_platform = 1, sources count = 0, destination = ""
        legacy_bytes.push(1); // TAG_SESSION_HEADER
        legacy_bytes.push(1); // platform
        legacy_bytes.extend_from_slice(&0_u32.to_le_bytes()); // src_count = 0
        legacy_bytes.extend_from_slice(&0_u32.to_le_bytes()); // dest_len = 0
        legacy_bytes.push(4); // TAG_JOB_COMPLETED
        fs::write(&legacy_journal_path, legacy_bytes)
            .expect("write legacy journal");

        let legacy_snapshot = read_journal_snapshot(&legacy_journal_path)
            .expect("read legacy snapshot");
        assert!(
            legacy_snapshot.environment.is_none(),
            "Legacy journal should yield None environment"
        );

        // 4. Test SQLite database schema initialization, migration, and sources environment column
        let db_path = temp.path().join("env_test.cscindex.sqlite");
        let db = Builder::new_local(db_path.to_str().expect("valid path"))
            .experimental_index_method(true)
            .build()
            .await
            .expect("open db");
        let conn = db.connect().expect("connect db");

        crate::index_engine::init_database_schema(&conn)
            .await
            .expect("init database schema");

        // Verify environment column exists in sources table
        let mut pragma_stmt = conn
            .prepare("PRAGMA table_info(sources)")
            .await
            .expect("prepare pragma");
        let mut pragma_rows =
            pragma_stmt.query(()).await.expect("query pragma");
        let mut has_env_col = false;
        while let Some(row) = pragma_rows.next().await.expect("row") {
            if let Ok(Value::Text(col)) = row.get_value(1) {
                if col == "environment" {
                    has_env_col = true;
                    break;
                }
            }
        }
        assert!(has_env_col, "sources table must have environment column");

        // Ingest snapshot into database
        let progress = ctb_utilities::Progress::new(false);
        let env_json =
            snapshot.environment.as_ref().and_then(|e| e.to_json().ok());
        let src_id = crate::index_engine::get_or_create_source(
            &conn,
            "test_source",
            &journal_path,
            env_json.as_deref(),
        )
        .await
        .expect("get_or_create_source");

        let ingested = crate::index_engine::ingest_journal_snapshot(
            &conn, src_id, &snapshot, 100, &progress, None,
        )
        .await
        .expect("ingest");
        assert_eq!(ingested, 1);

        // Verify the environment JSON in sources row
        let mut select_stmt = conn
            .prepare("SELECT environment FROM sources WHERE id = ?")
            .await
            .expect("prepare");
        let mut select_rows = select_stmt
            .query(vec![Value::Integer(src_id)])
            .await
            .expect("query");
        let row = select_rows
            .next()
            .await
            .expect("next")
            .expect("row present");
        let stored_env = row.get_value(0).expect("get value");
        if let Value::Text(json_str) = stored_env {
            assert!(
                json_str.contains("\"os\":"),
                "Stored JSON should contain os"
            );
            let decoded =
                ctb_io_environment::EnvDescription::from_json(&json_str)
                    .expect("valid environment JSON");
            assert_eq!(decoded.os, snap_env.os);
            assert_eq!(decoded.is_linux(), snap_env.is_linux());
            assert_eq!(decoded.is_windows(), snap_env.is_windows());
        } else {
            panic!("Expected Value::Text for sources.environment");
        }
    }

    #[crate::ctb_test]
    fn test_environment_metadata_auto_population_and_operation_isolation() {
        let temp = tempdir().unwrap();
        let file1 = temp.path().join("file1.txt");
        let file2 = temp.path().join("file2.txt");
        fs::write(&file1, b"hello file 1").unwrap();
        fs::write(&file2, b"hello file 2").unwrap();

        let scope = ctb_io_environment::EnvironmentScope::enter_fresh();

        // 1. FileEntity::from_filesystem automatically populates environment metadata
        let mut entity1 =
            ctb_io::file::FileEntity::from_filesystem(&file1, None).unwrap();
        assert!(entity1.metadata.environment.is_some());
        assert!(entity1.environment().is_some());

        // 2. Attached streams also automatically populate environment metadata
        let stream = ctb_io::file::AttachedStream::from_data(
            Some(ctb_io::file::StreamName::from_bytes(b"stream1")),
            ctb_io::file::StreamKind::NtfsAlternateDataStream,
            vec![1, 2, 3],
        )
        .unwrap();
        assert!(stream.entity.metadata.environment.is_some());
        entity1.streams.push(stream);

        // 3. Calls within the same operation scope share the exact same Arc (pointer equality)
        let entity2 =
            ctb_io::file::FileEntity::from_filesystem(&file2, None).unwrap();
        let env1 = entity1.metadata.environment.as_ref().unwrap();
        let env2 = entity2.metadata.environment.as_ref().unwrap();
        assert!(std::sync::Arc::ptr_eq(env1, env2));

        // 4. FileEntity::set_environment propagates to all attached streams
        let custom_env =
            std::sync::Arc::new(ctb_io_environment::capture_quick());
        entity1.set_environment(std::sync::Arc::clone(&custom_env));
        assert!(std::sync::Arc::ptr_eq(
            entity1.metadata.environment.as_ref().unwrap(),
            &custom_env
        ));
        assert!(std::sync::Arc::ptr_eq(
            entity1.streams[0]
                .entity
                .metadata
                .environment
                .as_ref()
                .unwrap(),
            &custom_env
        ));
        drop(scope);

        // 5. Simulate two separate operations within a single process (e.g. successive csc runs):
        // Each operation enters its own GlobalEnvironmentScope, getting a distinct Arc snapshot.
        let arc_op1 = {
            let _scope1 =
                ctb_io_environment::GlobalEnvironmentScope::enter_fresh();
            let e = ctb_io::file::FileEntity::from_filesystem(&file1, None)
                .unwrap();
            e.metadata.environment.unwrap()
        };

        let arc_op2 = {
            let _scope2 =
                ctb_io_environment::GlobalEnvironmentScope::enter_fresh();
            let e = ctb_io::file::FileEntity::from_filesystem(&file1, None)
                .unwrap();
            e.metadata.environment.unwrap()
        };

        // Independent operations get distinct Arc instances (not inadvertently cached together)
        assert!(!std::sync::Arc::ptr_eq(&arc_op1, &arc_op2));

        // Global network caches remain intact across operations
        if let Ok(ip) = ctb_io_environment::local_ipv4() {
            let cached = ctb_io_environment::cached_local_ipv4();
            assert_eq!(cached.ok(), Some(ip));
        }
    }

    #[crate::ctb_test("tokio")]
    async fn test_full_provenance_csc_and_related_commands() {
        use crate::args::{
            MvArgs, default_fsindex_args, default_test_args,
            default_verify_args,
        };
        use crate::cli::run_csc;
        use crate::index_engine::run_fsindex;
        use crate::journal::{find_cscjournal, read_journal_snapshot};
        use crate::move_engine::run_mv;
        use crate::verifier::run_csc_verify;
        use turso::Builder;

        let download_attempts =
            Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let attempted = Arc::clone(&download_attempts);
        let _offline =
            ctb_utilities::https::crlite::set_test_download_override(
                move |_| {
                    attempted
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    anyhow::bail!(
                        "Provenance test is deterministically offline"
                    )
                },
            )
            .unwrap();
        let temp = tempdir().unwrap();
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        let state = temp.path().join("state");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dest).unwrap();
        fs::create_dir_all(&state).unwrap();

        fs::write(src.join("test.txt"), b"full provenance test content")
            .unwrap();

        // 1. Run csc with full_provenance: true
        let mut csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        csc_args.full_provenance = true;
        csc_args.overwrite = true;
        run_csc(csc_args).expect("run csc with full provenance");

        let journal_path = find_cscjournal(&state);
        let snapshot = read_journal_snapshot(&journal_path)
            .expect("read journal snapshot");
        assert!(
            snapshot.environment.is_some(),
            "Journal snapshot must have environment"
        );
        let env = snapshot.environment.as_ref().unwrap();
        assert!(!env.ctb_version.is_empty());

        // Verify entities committed in snapshot have matching environment
        for entity in snapshot.committed_entities.values() {
            assert!(entity.metadata.environment.is_some());
        }

        // 2. Run csc-verify with full_provenance: true
        let mut verify_args = default_verify_args(journal_path.clone(), None);
        verify_args.full_provenance = true;
        let v_res = run_csc_verify(&verify_args)
            .expect("run csc-verify with full provenance");
        match v_res {
            ctb_utilities::cli::ToolResult::Immediate { exit_code, .. } => {
                assert_eq!(exit_code, 0);
            }
            _ => panic!("Expected Immediate ToolResult from csc-verify"),
        }

        // 3. Run fsindex with full_provenance: true
        let db_path = temp.path().join("provenance.cscindex.sqlite");
        let mut fsindex_args =
            default_fsindex_args(vec![dest.clone()], Some(db_path.clone()));
        fsindex_args.full_provenance = true;
        run_fsindex(fsindex_args)
            .await
            .expect("run fsindex with full provenance");

        let db = Builder::new_local(db_path.to_str().unwrap())
            .build()
            .await
            .expect("open db");
        let conn = db.connect().expect("connect db");
        let mut select_stmt = conn
            .prepare("SELECT environment FROM sources")
            .await
            .expect("prepare");
        let mut rows = select_stmt.query(()).await.expect("query");
        let row = rows.next().await.expect("next").expect("row exists");
        let env_val = row.get_value(0).expect("get_value");
        match env_val {
            turso::Value::Text(json_str) => {
                let parsed =
                    ctb_io_environment::EnvDescription::from_json(&json_str)
                        .expect("parse environment JSON");
                assert_eq!(parsed.ctb_version, env.ctb_version);
            }
            _ => panic!("Expected Value::Text for sources.environment"),
        }

        // 4. Run mv with full_provenance: true
        let mv_src = temp.path().join("mv_src");
        let mv_dest = temp.path().join("mv_dest");
        fs::create_dir_all(&mv_src).unwrap();
        fs::write(mv_src.join("mv_test.txt"), b"move with provenance").unwrap();
        let mv_args = MvArgs {
            paths: vec![mv_src.clone(), mv_dest.clone()],
            resume: None,
            journal_path: None,
            state_dir: None,
            verbose: false,
            progress: false,
            no_progress: true,
            verify_after: true,
            no_verify_after: false,
            best_effort_metadata: false,
            allow_unknown_fs: false,
            force: false,
            dry_run: false,
            full_provenance: true,
        };
        run_mv(mv_args).expect("run mv with full provenance");
        assert!(mv_dest.join("mv_test.txt").exists());
        assert!(
            download_attempts.load(std::sync::atomic::Ordering::Relaxed) > 0,
            "Full provenance must exercise network discovery through the offline transport"
        );
    }


    #[crate::ctb_test]
    fn test_journal_durable_applied_directory_receipts() -> Result<()> {
        let temp = tempdir()?;
        let journal_path = temp.path().join("applied.cscjournal");
        let desc_path = temp.path().join("applied.cscdesc");
        let source = temp.path().join("src");
        let destination = temp.path().join("dst");

        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            std::slice::from_ref(&source),
            &destination,
        )?;

        let rel1 = PathBuf::from("dir1");
        let id1 = InodeKey::new(12345, 67890_u64);
        let rel2 = PathBuf::from("dir1/nested");
        let id2 = InodeKey::new(12345, 67891_u64);

        journal.record_applied_directory(rel1.clone(), id1.clone());
        journal.record_applied_directory(rel2.clone(), id2.clone());

        let mut dummy = FileEntity::from_vec(b"dummy".to_vec());
        dummy.identity.relative_path = Some("dir1/file.txt".into());
        journal.record_entity(&dummy);
        journal.commit_batch()?;

        // Verify .cscdesc contains AppliedDirectories section
        let desc_content = fs::read_to_string(&desc_path)?;
        assert!(desc_content.contains("AppliedDirectories:"));

        // Snapshot reading restores applied_directories
        let snapshot = read_journal_snapshot(&journal_path)?;
        assert_eq!(snapshot.applied_directories.len(), 2);
        assert_eq!(snapshot.applied_directories.get(&rel1), Some(&id1));
        assert_eq!(snapshot.applied_directories.get(&rel2), Some(&id2));

        // Reopening journal for resume retains applied_directories
        let resumed = StateJournal::open_for_resume(
            &journal_path,
            &desc_path,
            &snapshot,
        )?;
        assert_eq!(resumed.applied_directories().len(), 2);
        assert_eq!(resumed.applied_directories().get(&rel1), Some(&id1));
        assert_eq!(resumed.applied_directories().get(&rel2), Some(&id2));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_128_bit_file_id_applied_directory_receipt() -> Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let journal_path = temp_dir.path().join("test_128.cscjournal");
        let desc_path = temp_dir.path().join("test_128.cscdesc");
        let source = temp_dir.path().join("source");
        let destination = temp_dir.path().join("destination");

        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            std::slice::from_ref(&source),
            &destination,
        )?;

        // 128-bit file ID (e.g. ReFS or 128-bit NTFS FILE_ID_128)
        let file_id_128: u128 = 0x0123_4567_89ab_cdef_fedc_ba98_7654_3210;
        let volume_64: u64 = 0xfeed_cafe_dead_beef;
        let id_128 = InodeKey::from_file_id_128(volume_64, file_id_128);
        assert_eq!(id_128.as_u128(), Some(file_id_128));

        let rel = PathBuf::from("refs_dir");
        journal.record_applied_directory(rel.clone(), id_128.clone());

        let mut dummy = FileEntity::from_vec(b"test".to_vec());
        dummy.identity.relative_path = Some("refs_dir/file.txt".into());
        journal.record_entity(&dummy);
        journal.commit_batch()?;

        // Verify .cscdesc contains 128-bit number
        let desc_content = fs::read_to_string(&desc_path)?;
        assert!(desc_content.contains("AppliedDirectories:"));

        // Snapshot reading restores exact 128-bit identity
        let snapshot = read_journal_snapshot(&journal_path)?;
        let restored_identity = snapshot
            .applied_directories
            .get(&rel)
            .context("Missing restored directory receipt")?;
        assert_eq!(restored_identity, &id_128);
        assert_eq!(restored_identity.as_u128(), Some(file_id_128));

        Ok(())
    }
}
