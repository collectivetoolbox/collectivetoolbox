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

//! Incomplete archive tail resumption, journal-mode flag handling, and member integrity validation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[cfg(test)]
pub(super) fn resume_archive(path: &Path, journal: bool) -> Result<()> {
    resume_archive_with_options(path, journal, &ArchiveCreateOptions::default())
}

pub(super) fn resume_archive_with_options(
    path: &Path,
    journal: bool,
    options: &ArchiveCreateOptions,
) -> Result<()> {
    options.validate()?;
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    let mut magic = [0_u8; 8];
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut magic)?;
    let is_journal = &magic == crate::journal::JOURNAL_MAGIC
        || &magic == crate::journal::JOURNAL_MAGIC_V5
        || &magic == crate::journal::JOURNAL_MAGIC_V4
        || &magic == crate::journal::JOURNAL_MAGIC_V1
        || journal;
    let recovered = JournalReader::recover(file.try_clone()?)?;
    ensure!(
        !recovered.is_legacy,
        "Cannot resume a legacy CSC archive or journal"
    );
    ensure!(!recovered.completed, "Cannot resume a completed archive");
    if is_journal {
        if options.strict {
            recovered.verify_contents_strict()?;
        } else {
            recovered.verify_contents()?;
        }
    } else if options.strict {
        recovered.verify_self_contained_prefix_strict()?;
    } else {
        recovered.verify_self_contained_prefix()?;
    }
    validate_members(&recovered)?;
    let plan =
        plan_sources_with_options(&recovered.session.sources, path, options)?;
    ensure!(
        plan.diagnostics.is_empty(),
        "Cannot resume with source planning diagnostics"
    );
    let planned: HashMap<_, _> = plan
        .members
        .iter()
        .map(|member| (member.relative.as_path(), member.source.as_path()))
        .collect();
    for committed in &recovered.members {
        let relative = committed
            .entity
            .identity
            .relative_path
            .as_deref()
            .context("Committed member missing path")?;
        let source = planned
            .get(relative)
            .context("Committed source disappeared")?;
        let current = FileEntity::from_filesystem(source, None)?;
        ensure!(
            current.identity.origin == committed.entity.identity.origin,
            "Committed source identity changed: {}",
            source.display()
        );
        let mut expected = committed.entity.clone();
        if matches!(expected.kind, FileEntityKind::Hardlink { .. }) {
            expected.kind = current.kind.clone();
        }
        ctb_io::file::verify_materialized_entity_ext(
            source,
            &expected,
            true,
            false,
            false,
            cfg!(windows),
        )
        .with_context(|| {
            format!("Committed source changed: {}", source.display())
        })?;
    }
    file.set_len(recovered.valid_length)?;
    file.sync_all()?;
    file.seek(SeekFrom::End(0))?;
    let outcome = create_archive_with_options(
        FileArchiveOutput::new(file),
        &recovered.session.sources,
        path,
        &plan,
        false,
        Some(&recovered),
        is_journal,
        options,
    )?;
    let allowed_warnings = if options.strict {
        outcome.warning_count == 0
    } else if options.on_source_change
        == crate::args::SourceChangePolicy::BestEffort
    {
        true
    } else {
        outcome.non_caveat_warning_count() == 0
    };
    ensure!(
        outcome.completed && outcome.error_count == 0 && allowed_warnings,
        "Resumed archive has capture diagnostics"
    );
    Ok(())
}

pub(super) fn validate_members(reader: &JournalReader) -> Result<()> {
    let mut names = HashMap::new();
    for member in &reader.members {
        let path = member
            .entity
            .identity
            .relative_path
            .as_deref()
            .context("Archive member missing relative path")?;
        let normalized = normalized_member(path)?;
        ensure!(
            names.insert(normalized, &member.entity.kind).is_none(),
            "Duplicate archive member: {}",
            path.display()
        );
    }
    for (path, kind) in &names {
        if path == &PathBuf::from(".") {
            ensure!(
                matches!(
                    kind,
                    FileEntityKind::Directory | FileEntityKind::Bundle { .. }
                ),
                "Archive root is not a directory"
            );
        }
        for parent in path
            .ancestors()
            .skip(1)
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            if let Some(parent_kind) = names.get(parent) {
                ensure!(
                    matches!(
                        parent_kind,
                        FileEntityKind::Directory
                            | FileEntityKind::Bundle { .. }
                    ),
                    "Archive member descends through a non-directory: {}",
                    parent.display()
                );
            }
        }
        if let FileEntityKind::Hardlink {
            target_relative_path,
        } = kind
        {
            let target =
                normalized_member(&target_relative_path.to_path_buf()?)?;
            ensure!(
                matches!(
                    names.get(&target),
                    Some(FileEntityKind::Regular { .. })
                ),
                "Hardlink target must name a regular archive member: {}",
                target.display()
            );
        }
    }
    Ok(())
}

pub(super) fn append_reader_diagnostics(
    reader: &JournalReader,
    diagnostics: &mut String,
) -> Result<usize> {
    use std::fmt::Write;
    let mut member_diagnostics = 0_usize;
    for member in &reader.members {
        if let Err(error) =
            crate::journal::stream::ensure_clean_metadata(&member.entity)
        {
            writeln!(
                diagnostics,
                "Member diagnostics {}: {error:#}",
                member.entity.identity.display_path()
            )?;
            member_diagnostics = member_diagnostics.saturating_add(1);
        }
    }
    for error in &reader.errors {
        writeln!(
            diagnostics,
            "Capture error ({:?}) {}: {}",
            error.stage,
            error.path.display(),
            error.error_message
        )?;
    }
    for warning in &reader.warnings {
        let label = if warning.is_platform_caveat() {
            "Capture caveat"
        } else {
            "Capture warning"
        };
        writeln!(
            diagnostics,
            "{label} ({}): {}",
            warning.code, warning.message
        )?;
    }
    Ok(member_diagnostics)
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
    use crate::args::default_verify_args;
    use crate::verifier::run_csc_verify;
    use ctb_formats_dcstring::DcMstring;
    use std::io::Read;

    #[derive(Clone, Copy)]
    enum CaptureFault {
        None,
        Capture,
        Open,
        Read,
        Finish,
        Warning,
    }

    struct FaultCapture {
        path: PathBuf,
        fault: CaptureFault,
        opened: Vec<PathBuf>,
    }

    impl CaptureSource for FaultCapture {
        fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
            if path == self.path && matches!(self.fault, CaptureFault::Capture)
            {
                bail!("injected metadata capture failure");
            }
            let mut source = FilesystemCapture::default().capture(path)?;
            if path == self.path && matches!(self.fault, CaptureFault::Warning)
            {
                let mut stream = ctb_io::file::AttachedStream::from_data(
                    None,
                    ctb_io::file::StreamKind::infer_from_name(b"fixture"),
                    Vec::new(),
                )?;
                stream
                    .entity
                    .metadata
                    .warnings
                    .push("injected recursive warning".to_owned());
                source.entity.streams.push(stream);
            }
            Ok(source)
        }
        fn open(&mut self, path: &Path) -> Result<Box<dyn PayloadSource>> {
            self.opened.push(path.to_path_buf());
            if path == self.path {
                if matches!(self.fault, CaptureFault::Open) {
                    bail!("injected payload open failure");
                }
                if matches!(
                    self.fault,
                    CaptureFault::Read | CaptureFault::Finish
                ) {
                    return Ok(Box::new(FaultPayload {
                        source: DiskPayloadSource::open(path)?,
                        bytes: 0,
                        finish_failure: matches!(
                            self.fault,
                            CaptureFault::Finish
                        ),
                    }));
                }
            }
            Ok(Box::new(DiskPayloadSource::open(path)?))
        }
    }

    struct FaultPayload {
        source: DiskPayloadSource,
        bytes: usize,
        finish_failure: bool,
    }

    impl Read for FaultPayload {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            if !self.finish_failure && self.bytes >= 32_768 {
                return Err(std::io::Error::other(
                    "injected source read failure after buffer boundary",
                ));
            }
            let limit = if self.finish_failure {
                buffer.len()
            } else {
                buffer.len().min(32_768_usize.saturating_sub(self.bytes))
            };
            let count =
                self.source.read(buffer.get_mut(..limit).ok_or_else(
                    || std::io::Error::other("Invalid test read limit"),
                )?)?;
            self.bytes = self.bytes.saturating_add(count);
            Ok(count)
        }
    }

    impl Seek for FaultPayload {
        fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
            self.source.seek(position)
        }
    }

    impl PayloadSource for FaultPayload {
        fn bind_snapshot(
            &mut self,
            snapshot: &ctb_io::file::payload::SourceSnapshot,
        ) -> Result<()> {
            self.source.bind_snapshot(snapshot)
        }
        fn total_size(&self) -> u64 {
            self.source.total_size()
        }
        fn extents(&self) -> &[ctb_io::file::Extent] {
            self.source.extents()
        }
        fn finish(&mut self) -> Result<Vec<String>> {
            if self.finish_failure {
                bail!("injected source finish failure");
            }
            self.source.finish()
        }
    }

    #[derive(Clone, Default)]
    struct ForwardOutput(std::rc::Rc<std::cell::RefCell<Vec<u8>>>);

    impl Write for ForwardOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    impl ArchiveOutput for ForwardOutput {}

    #[derive(Clone, Copy, Debug)]
    enum OutputFault {
        Write,
        WriteZero,
        Flush,
        Sync,
        Rollback,
        Diagnostic,
    }

    struct FaultOutput {
        output: FileArchiveOutput,
        fault: OutputFault,
        started: bool,
        rolled_back: bool,
    }

    impl Write for FaultOutput {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.started && matches!(self.fault, OutputFault::Write)
                || self.rolled_back
                    && matches!(self.fault, OutputFault::Diagnostic)
            {
                return Err(std::io::Error::other(
                    "injected sink write failure",
                ));
            }
            if self.started && matches!(self.fault, OutputFault::WriteZero) {
                return Ok(0);
            }
            self.output.write(bytes)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            if self.started && matches!(self.fault, OutputFault::Flush) {
                return Err(std::io::Error::other(
                    "injected sink flush failure",
                ));
            }
            self.output.flush()
        }
    }

    impl ArchiveOutput for FaultOutput {
        fn checkpoint(&mut self) -> Result<Option<u64>> {
            let position = self.output.checkpoint()?;
            self.started = true;
            Ok(position)
        }
        fn rollback(&mut self, position: u64) -> Result<()> {
            if matches!(self.fault, OutputFault::Rollback) {
                bail!("injected rollback failure");
            }
            self.output.rollback(position)?;
            self.rolled_back = true;
            Ok(())
        }
        fn sync(&mut self) -> Result<()> {
            if self.started && matches!(self.fault, OutputFault::Sync) {
                bail!("injected sink sync failure");
            }
            self.output.sync()
        }
    }

    static DEFAULT_CREATE_OPTIONS: ArchiveCreateOptions =
        ArchiveCreateOptions {
            full_provenance: false,
            strict: false,
            on_source_change: crate::args::SourceChangePolicy::Error,
            one_file_system: false,
            apple_read: crate::args::AppleReadCliArgs {
                read_apple_double: None,
                read_apple_double_alongside: false,
                no_read_apple_double_alongside: false,
                read_apple_double_zip: false,
                read_apple_double_netatalk: false,
                read_apple_single: false,
                read_apple_single_without_extension: false,
                no_read_apple_single: false,
                read_apple_single_with_extension: Vec::new(),
                read_windows_ads: false,
                no_read_windows_ads: false,
            },
        };

    fn capture_request<'a>(
        sources: &'a [PathBuf],
        archive: &'a Path,
        plan: &'a SourcePlan,
        continue_on_error: bool,
    ) -> CaptureRequest<'a> {
        CaptureRequest {
            sources,
            archive,
            plan,
            continue_on_error,
            recovered: None,
            journal: false,
            options: &DEFAULT_CREATE_OPTIONS,
        }
    }


    #[crate::ctb_test]
    fn archive_recover_incomplete_archive() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        std::fs::write(source.join("first"), b"hello first")?;
        let archive_path = temporary.path().join("incomplete.cscarchive");
        let sources = vec![source.clone()];
        let plan = plan_sources(&sources, &archive_path)?;
        let file = File::create(&archive_path)?;
        let outcome = create_archive(
            FileArchiveOutput::new(file),
            &sources,
            &archive_path,
            &plan,
            false,
            None,
            false,
        )?;
        drop(outcome.output);

        let reader = JournalReader::recover(File::open(&archive_path)?)?;
        ensure!(reader.is_completed());

        // Truncate completion marker
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&archive_path)?;
        let marker_size = 1;
        let len = file.metadata()?.len();
        file.set_len(len.saturating_sub(marker_size))?;

        let destination = temporary.path().join("restored");
        ensure!(
            run_archive(&ArchiveArgs {
                command: ArchiveCommand::Extract {
                    archive: archive_path.clone(),
                    destination: destination.clone(),
                    overwrite: false,
                    trust_symlink_targets: false,
                    best_effort_metadata: false,
                    copy_specials_as_specials: false,
                    strict: false,
                    check_atime: false,
                    check_ctime: false,
                    check_birthtime: false,
                    recover: false,
                    apple_write: Default::default(),
                }
            })
            .is_err()
        );
        ensure!(!destination.exists());

        let verify_recover = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Verify {
                archive: archive_path.clone(),
                strict: false,
                recover: true,
            },
        })?;
        ensure!(matches!(
            verify_recover,
            ToolResult::Immediate { exit_code: 1, ref stderr, .. }
                if String::from_utf8_lossy(stderr).contains("incomplete: true")
        ));

        let extract_recover = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Extract {
                archive: archive_path.clone(),
                destination: destination.clone(),
                overwrite: false,
                trust_symlink_targets: false,
                best_effort_metadata: false,
                copy_specials_as_specials: false,
                strict: false,
                check_atime: false,
                check_ctime: false,
                check_birthtime: false,
                recover: true,
                apple_write: Default::default(),
            },
        })?;
        ensure!(matches!(
            extract_recover,
            ToolResult::Immediate { exit_code: 1, ref stderr, .. }
                if String::from_utf8_lossy(stderr).contains("incomplete: true")
        ));
        ensure!(
            std::fs::read(destination.join("source/first"))? == b"hello first"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn archive_resume_rejects_changed_source_before_truncation() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("data");
        std::fs::write(&source, b"unchanged")?;
        let path = temporary.path().join("backup.cscarchive");
        let sources = vec![source.clone()];
        let plan = plan_sources(&sources, &path)?;
        let outcome = create_archive(
            File::create(&path)?,
            &sources,
            &path,
            &plan,
            false,
            None,
            false,
        )?;
        ensure!(
            outcome.completed
                && outcome.error_count == 0
                && outcome.non_caveat_warning_count() == 0
        );
        drop(outcome.output);
        let completed = std::fs::read(&path)?;
        let mut marker = DcMstring::new();
        marker.push_char(ctb_formats_dcdata::dc::DC_OPERATION_COMPLETED);
        let recovered_length = u64::try_from(completed.len())?
            .checked_sub(u64::try_from(marker.payload_bytes().len())?)
            .context("Archive too short")?;
        OpenOptions::new()
            .write(true)
            .open(&path)?
            .set_len(recovered_length)?;
        let before = std::fs::read(&path)?;
        std::fs::write(&source, b"modified!")?;
        ensure!(resume_archive(&path, false).is_err());
        ensure!(
            std::fs::read(&path)? == before,
            "Failed source validation changed the archive"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_resume_unclosed_tail_and_complete() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("data");
        std::fs::write(&source, vec![0x5A; 16_384])?;
        let path = temporary.path().join("backup.cscarchive");
        let sources = vec![source];
        let plan = plan_sources(&sources, &path)?;
        let outcome = create_archive(
            File::create(&path)?,
            &sources,
            &path,
            &plan,
            false,
            None,
            false,
        )?;
        ensure!(
            outcome.completed
                && outcome.error_count == 0
                && outcome.non_caveat_warning_count() == 0
        );
        drop(outcome.output);
        let length = std::fs::metadata(&path)?.len();
        let mut marker = DcMstring::new();
        marker.push_char(ctb_formats_dcdata::dc::DC_OPERATION_COMPLETED);
        OpenOptions::new().write(true).open(&path)?.set_len(
            length
                .checked_sub(u64::try_from(marker.payload_bytes().len())?)
                .context("Missing completion marker")?,
        )?;
        let mut tail = DcMstring::new();
        tail.push_char(ctb_formats_dcdata::dc::DC_BEGIN_CHECKSUMMED_SECTION);
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(tail.payload_bytes())?;
        resume_archive(&path, false)?;
        let reader = JournalReader::new(File::open(&path)?)?;
        reader.verify()?;
        ensure!(reader.members.len() == 1);
        ensure!(
            resume_archive(&path, false).is_err(),
            "Completed archive accepted append/resume"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn archive_create_journal_flag_writes_journal_v5_and_omits_bodies()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        let file1 = source.join("hello.txt");
        std::fs::write(&file1, b"hello world")?;
        let sub = source.join("sub");
        std::fs::create_dir(&sub)?;
        let file2 = sub.join("nested.bin");
        std::fs::write(&file2, vec![0x42; 256])?;

        #[cfg(unix)]
        let create_options = {
            let carrier = super::extract::tests::UnixTestStreamCarrier::probe(
                temporary.path(),
                "user.ctb.test",
            )?;
            carrier.write_source_stream(&file1, b"stream body")?;
            carrier.create_options()
        };
        #[cfg(not(unix))]
        let create_options = ArchiveCreateOptions::default();

        let journal_path = temporary.path().join("manifest.cscjournal");
        let result = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Create {
                archive: journal_path.clone(),
                sources: vec![source.join("")],
                resume: false,
                continue_on_error: false,
                journal: true,
                options: create_options,
            },
        })?;
        ensure!(matches!(result, ToolResult::Immediate { exit_code: 0, .. }));

        // 1. Verify leading magic is JOURNAL_MAGIC (b"CTBCSCJ\x06")
        let mut f = File::open(&journal_path)?;
        let mut magic = [0_u8; 8];
        f.read_exact(&mut magic)?;
        ensure!(
            &magic == crate::journal::JOURNAL_MAGIC,
            "Expected JOURNAL_MAGIC magic header"
        );

        // 2. Read with JournalReader: regular file bodies and stream bodies must be omitted
        let reader = JournalReader::new(File::open(&journal_path)?)?;
        ensure!(reader.is_completed(), "Journal must be completed");
        ensure!(
            !reader.members.is_empty(),
            "Journal must have committed members"
        );
        let mut saw_committed_stream = false;
        for member in &reader.members {
            ensure!(
                member.payload.is_none(),
                "Journal format must omit file payloads"
            );
            for stream in &member.entity.streams {
                saw_committed_stream = true;
                ensure!(
                    stream.data.is_none() && stream.payload.is_none(),
                    "Journal format must omit stream bodies"
                );
            }
        }
        #[cfg(unix)]
        ensure!(
            saw_committed_stream,
            "Journal must record attached stream metadata for hello.txt"
        );

        // 3. Verify it can be used with csc-verify against the source directory
        let verify_args =
            default_verify_args(journal_path.clone(), Some(source.clone()));
        let verify_res = run_csc_verify(&verify_args)?;
        ensure!(matches!(
            verify_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn csc_verify_supports_default_archive_format_source_free() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        std::fs::write(source.join("alpha.txt"), b"alpha content")?;
        std::fs::write(source.join("beta.txt"), b"beta content")?;

        let archive_path = temporary.path().join("test.cscarchive");
        let result = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Create {
                archive: archive_path.clone(),
                sources: vec![source.join("")],
                resume: false,
                continue_on_error: false,
                journal: false,
                options: ArchiveCreateOptions::default(),
            },
        })?;
        ensure!(matches!(result, ToolResult::Immediate { exit_code: 0, .. }));

        // Verify magic is ARCHIVE_MAGIC
        let mut f = File::open(&archive_path)?;
        let mut magic = [0_u8; 8];
        f.read_exact(&mut magic)?;
        ensure!(
            &magic == crate::journal::ARCHIVE_MAGIC,
            "Expected ARCHIVE_MAGIC header"
        );

        // Extract to destination
        let dest = temporary.path().join("extracted");
        let extract_res = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Extract {
                archive: archive_path.clone(),
                destination: dest.clone(),
                overwrite: false,
                trust_symlink_targets: false,
                best_effort_metadata: false,
                strict: false,
                check_atime: false,
                check_ctime: false,
                check_birthtime: false,
                copy_specials_as_specials: false,
                recover: false,
                apple_write: Default::default(),
            },
        })?;
        ensure!(matches!(
            extract_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        // Remove source completely: verify must succeed without touching source filesystem!
        std::fs::remove_dir_all(&source)?;
        ensure!(!source.exists());

        // Verify using positional target directory
        let verify_args =
            default_verify_args(archive_path.clone(), Some(dest.clone()));
        let verify_res = run_csc_verify(&verify_args)?;
        ensure!(matches!(
            verify_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        // Verify using --dir flag
        let mut verify_flag_args =
            default_verify_args(archive_path.clone(), None);
        verify_flag_args.dir_flag = Some(dest.clone());
        let flag_res = run_csc_verify(&verify_flag_args)?;
        ensure!(matches!(
            flag_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        // Error guidance when verifying archive without specifying directory
        let no_dest_args = default_verify_args(archive_path.clone(), None);
        let err = match run_csc_verify(&no_dest_args) {
            Err(e) => e,
            Ok(_) => {
                bail!("Expected csc-verify without target directory to fail")
            }
        };
        ensure!(
            err.to_string()
                .contains("pass target directory as argument or --dir <path>")
        );

        // Introduce a content corruption in extracted directory
        std::fs::write(dest.join("alpha.txt"), b"corrupted content")?;
        let corrupt_res = run_csc_verify(&verify_args)?;
        ensure!(matches!(
            corrupt_res,
            ToolResult::Immediate { exit_code: 1, .. }
        ));

        Ok(())
    }

    #[crate::ctb_test]
    fn archive_legacy_v1_journal_cli_and_resume_refusal_without_truncation()
    -> Result<()> {
        use crate::journal::legacy::{
            JOURNAL_MAGIC_V1, TAG_BATCH_COMMIT, TAG_ENTITY, TAG_JOB_COMPLETED,
            TAG_SESSION_HEADER, write_bytes, write_entity_payload, write_u32,
            write_u64,
        };
        use ctb_formats_checksum::{Sha256Stream, xxhash};
        use ctb_formats_dcstring::SharedValueContext;

        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        let file_path = source.join("alpha.txt");
        std::fs::write(&file_path, b"alpha")?;

        let context = SharedValueContext::default();
        let mut entity = FileEntity::from_filesystem(&file_path, None)?;
        let expected_rel = Path::new("source").join("alpha.txt");
        entity.identity.relative_path = Some(expected_rel.clone());
        let mut encoded = Vec::new();
        write_entity_payload(&mut encoded, &entity, &context)?;

        let mut batch_hasher = Sha256Stream::new();
        batch_hasher.update(&encoded);
        let batch_hash = batch_hasher.finalize();

        let mut v1_bytes = JOURNAL_MAGIC_V1.to_vec();
        v1_bytes.extend_from_slice(&[
            TAG_SESSION_HEADER,
            crate::journal::current_platform(),
        ]);
        write_u32(&mut v1_bytes, 1)?;
        write_bytes(&mut v1_bytes, source.as_os_str().as_encoded_bytes())?;
        write_bytes(&mut v1_bytes, b"dest")?;
        v1_bytes.push(TAG_ENTITY);
        write_u32(&mut v1_bytes, u32::try_from(encoded.len())?)?;
        v1_bytes.extend_from_slice(&xxhash::xxhash3_64(&encoded));
        v1_bytes.extend_from_slice(&encoded);
        v1_bytes.push(TAG_BATCH_COMMIT);
        write_u64(&mut v1_bytes, 1)?;
        v1_bytes.extend_from_slice(&batch_hash);

        // Incomplete v1 journal with trailing uncommitted bytes to verify resume does not truncate
        let mut incomplete_with_tail = v1_bytes.clone();
        incomplete_with_tail.push(TAG_ENTITY);
        incomplete_with_tail.extend_from_slice(&[0x01, 0x02]);
        let incomplete_path = temporary.path().join("incomplete_v1.cscjournal");
        std::fs::write(&incomplete_path, &incomplete_with_tail)?;

        for journal_flag in [false, true] {
            let err = run_archive(&ArchiveArgs {
                command: ArchiveCommand::Create {
                    archive: incomplete_path.clone(),
                    sources: Vec::new(),
                    resume: true,
                    continue_on_error: false,
                    journal: journal_flag,
                    options: ArchiveCreateOptions::default(),
                },
            })
            .err()
            .context("Resuming legacy v1 journal must fail")?;
            ensure!(
                format!("{err:#}")
                    .contains("Cannot resume a legacy CSC archive or journal"),
                "Unexpected error: {err:#}"
            );
            ensure!(
                std::fs::read(&incomplete_path)? == incomplete_with_tail,
                "Refused legacy v1 journal resume must not truncate or modify file"
            );
        }

        // Completed v1 journal supports `archive list` and `archive verify --allow-journal-errors`
        v1_bytes.push(TAG_JOB_COMPLETED);
        let completed_path = temporary.path().join("completed_v1.cscjournal");
        std::fs::write(&completed_path, &v1_bytes)?;

        let list_res = run_archive(&ArchiveArgs {
            command: ArchiveCommand::List {
                archive: completed_path.clone(),
            },
        })?;
        let ToolResult::Immediate {
            stdout,
            exit_code: 0,
            ..
        } = list_res
        else {
            bail!("Expected archive list on completed v1 journal to succeed");
        };
        ensure!(
            String::from_utf8_lossy(&stdout)
                .contains(&expected_rel.display().to_string())
        );

        // Strict verify requires self-contained file payloads, so it errors on nonempty journal members
        ensure!(
            run_archive(&ArchiveArgs {
                command: ArchiveCommand::Verify {
                    archive: completed_path.clone(),
                    strict: false,
                    recover: false,
                },
            })
            .is_err()
        );

        // Recover / --allow-journal-errors verify succeeds on v1 journal
        let verify_recover = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Verify {
                archive: completed_path,
                strict: false,
                recover: true,
            },
        })?;
        ensure!(matches!(
            verify_recover,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        Ok(())
    }


    #[crate::ctb_test]
    fn archive_csc_option_exposure_apple_streams_and_source_change()
    -> Result<()> {
        let create_parsed = ArchiveArgs::try_parse_from([
            "archive",
            "create",
            "out.cscarchive",
            "src/",
            "--full-provenance",
            "--on-source-change",
            "best-effort",
            "-x",
            "--read-apple-double-alongside",
            "--read-apple-single-with-extension",
            "as",
            "--read-windows-ads",
        ])?;
        let ArchiveCommand::Create { options, .. } = create_parsed.command
        else {
            bail!("Expected ArchiveCommand::Create");
        };
        ensure!(options.full_provenance);
        ensure!(
            options.on_source_change
                == crate::args::SourceChangePolicy::BestEffort
        );
        ensure!(options.one_file_system);
        let resolved_read = options.apple_read.resolve();
        ensure!(resolved_read.read_apple_double_alongside);
        ensure!(resolved_read.read_apple_single_as);
        ensure!(resolved_read.read_windows_ads_alongside);

        let extract_parsed = ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            "out.cscarchive",
            "dest/",
            "--force-write-apple-double",
            "alongside",
        ])?;
        let ArchiveCommand::Extract { apple_write, .. } =
            extract_parsed.command
        else {
            bail!("Expected ArchiveCommand::Extract");
        };
        ensure!(
            apple_write.force_write_apple_double
                == Some(
                    ctb_io::file::apple_double::AppleDoubleStyle::Alongside
                )
        );

        // End-to-end AppleDouble + AppleSingle (.as) capture and AppleDouble alongside extraction
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        std::fs::write(source.join("doc.txt"), b"primary doc")?;
        let double_archive = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: None,
            comment: Some("doc comment".to_owned()),
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"doc rsrc".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(8),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        std::fs::write(
            source.join("._doc.txt"),
            ctb_io::file::write_apple_single_double(&double_archive)?,
        )?;

        let mut single_archive = double_archive.clone();
        single_archive.format = ctb_io::file::AppleFormat::AppleSingle;
        single_archive.comment = Some("single comment".to_owned());
        single_archive.data_fork = Some(b"single data fork".to_vec());
        std::fs::write(
            source.join("note.txt.as"),
            ctb_io::file::write_apple_single_double(&single_archive)?,
        )?;

        let archive_path = temporary.path().join("apple.cscarchive");
        let create_res = run_archive(&ArchiveArgs::try_parse_from([
            "archive",
            "create",
            archive_path.to_str().context("Non-UTF8 path")?,
            source.to_str().context("Non-UTF8 path")?,
            "--read-apple-double-alongside",
            "--read-apple-single-with-extension",
            "as",
        ])?)?;
        ensure!(matches!(
            create_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));

        let reader = JournalReader::new(File::open(&archive_path)?)?;
        reader.verify_self_contained()?;
        // `._doc.txt` companion is absorbed into `source/doc.txt` and `note.txt.as` is stripped to `source/note.txt`
        let rel_paths: HashSet<_> = reader
            .members
            .iter()
            .filter_map(|m| m.entity.identity.relative_path.clone())
            .collect();
        ensure!(rel_paths.contains(Path::new("source/doc.txt")));
        ensure!(rel_paths.contains(Path::new("source/note.txt")));
        ensure!(!rel_paths.contains(Path::new("source/._doc.txt")));
        ensure!(!rel_paths.contains(Path::new("source/note.txt.as")));

        let extracted = temporary.path().join("extracted");
        let extract_res = run_archive(&ArchiveArgs::try_parse_from([
            "archive",
            "extract",
            archive_path.to_str().context("Non-UTF8 path")?,
            extracted.to_str().context("Non-UTF8 path")?,
            "--force-write-apple-double",
            "alongside",
        ])?)?;
        ensure!(matches!(
            extract_res,
            ToolResult::Immediate { exit_code: 0, .. }
        ));
        ensure!(
            std::fs::read(extracted.join("source/doc.txt"))? == b"primary doc"
        );
        ensure!(extracted.join("source/._doc.txt").is_file());
        ensure!(
            std::fs::read(extracted.join("source/note.txt"))?
                == b"single data fork"
        );
        ensure!(extracted.join("source/._note.txt").is_file());

        // Verify `--on-source-change best-effort` records `SourceModifiedDuringCopy` warning while committing member
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            struct ChmodOnCapture {
                target: PathBuf,
                options: ArchiveCreateOptions,
            }
            impl CaptureSource for ChmodOnCapture {
                fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
                    let best_effort = self.options.on_source_change
                        == crate::args::SourceChangePolicy::BestEffort;
                    let mut source = CapturedSource::capture(
                        path,
                        None,
                        &self.options.apple_read.resolve(),
                        best_effort,
                    )?;
                    if path == self.target {
                        let mode =
                            std::fs::metadata(path)?.permissions().mode()
                                ^ 0o020;
                        std::fs::set_permissions(
                            path,
                            std::fs::Permissions::from_mode(mode),
                        )?;
                    }
                    source.hash(path)?;
                    Ok(source)
                }
            }

            let sc_dir = temporary.path().join("sc_source");
            std::fs::create_dir(&sc_dir)?;
            let sc_sources = vec![sc_dir.clone()];
            let sc_archive = temporary.path().join("sc_best_effort.cscarchive");
            let sc_options = ArchiveCreateOptions {
                on_source_change: crate::args::SourceChangePolicy::BestEffort,
                ..Default::default()
            };
            let sc_plan = plan_sources_with_options(
                &sc_sources,
                &sc_archive,
                &sc_options,
            )?;
            let outcome = capture_archive(
                FileArchiveOutput::new(File::create(&sc_archive)?),
                CaptureRequest {
                    sources: &sc_sources,
                    archive: &sc_archive,
                    plan: &sc_plan,
                    continue_on_error: false,
                    recovered: None,
                    journal: false,
                    options: &sc_options,
                },
                &mut ChmodOnCapture {
                    target: sc_dir,
                    options: sc_options.clone(),
                },
            )?;
            ensure!(
                outcome.completed
                    && outcome.error_count == 0
                    && outcome.warning_count == 1
            );
            drop(outcome.output);
            let sc_reader = JournalReader::recover(File::open(&sc_archive)?)?;
            ensure!(sc_reader.is_completed() && sc_reader.members.len() == 1);
            ensure!(
                sc_reader
                    .warnings
                    .iter()
                    .any(|w| w.code == "SourceModifiedDuringCopy")
            );

            struct CtimeCleanupWarningOnCapture {
                options: ArchiveCreateOptions,
            }
            impl CaptureSource for CtimeCleanupWarningOnCapture {
                fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
                    let mut source = CapturedSource::capture(
                        path,
                        None,
                        &self.options.apple_read.resolve(),
                        true,
                    )?;
                    source.hash(path)?;
                    let ctime_warn = format!(
                        "Restoring source access time changed source change time on {}; Unix cannot restore change time",
                        path.display()
                    );
                    source
                        .snapshot
                        .retain_cleanup_warnings(vec![ctime_warn.clone()])?;
                    source.entity.metadata.push_warning(ctime_warn);
                    Ok(source)
                }
            }

            let ctime_file = temporary.path().join("ctime_source.txt");
            std::fs::write(&ctime_file, b"payload")?;
            let ctime_sources = vec![ctime_file];
            let ctime_archive =
                temporary.path().join("ctime_best_effort.cscarchive");
            let ctime_plan = plan_sources_with_options(
                &ctime_sources,
                &ctime_archive,
                &sc_options,
            )?;
            let ctime_outcome = capture_archive(
                FileArchiveOutput::new(File::create(&ctime_archive)?),
                CaptureRequest {
                    sources: &ctime_sources,
                    archive: &ctime_archive,
                    plan: &ctime_plan,
                    continue_on_error: false,
                    recovered: None,
                    journal: false,
                    options: &sc_options,
                },
                &mut CtimeCleanupWarningOnCapture {
                    options: sc_options.clone(),
                },
            )?;
            ensure!(
                ctime_outcome.completed
                    && ctime_outcome.error_count == 0
                    && ctime_outcome.warning_count >= 1
            );
            drop(ctime_outcome.output);
            let ctime_reader = JournalReader::new(File::open(&ctime_archive)?)?;
            ensure!(
                ctime_reader.is_completed() && ctime_reader.members.len() == 1
            );
            ensure!(ctime_reader.warnings.iter().any(|w| {
                w.code == "FileReadWarning"
                    && w.message.contains("Unix cannot restore change time")
            }));
        }

        Ok(())
    }
}
