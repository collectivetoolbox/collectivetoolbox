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

//! Archive output sinks, filesystem capture sources, and rollback-aware archive writer.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) struct ForwardFileOutput(pub(super) File);

impl Write for ForwardFileOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

impl ArchiveOutput for ForwardFileOutput {}

pub(super) trait ArchiveOutput: Write {
    fn checkpoint(&mut self) -> Result<Option<u64>> {
        Ok(None)
    }
    fn rollback(&mut self, _position: u64) -> Result<()> {
        bail!("Archive output cannot roll back")
    }
    fn sync(&mut self) -> Result<()> {
        Ok(())
    }
}

impl ArchiveOutput for std::io::StdoutLock<'_> {}
impl ArchiveOutput for Vec<u8> {}
impl ArchiveOutput for std::io::Cursor<Vec<u8>> {}

impl ArchiveOutput for File {
    fn checkpoint(&mut self) -> Result<Option<u64>> {
        Ok(Some(self.stream_position()?))
    }
    fn rollback(&mut self, position: u64) -> Result<()> {
        self.set_len(position)?;
        self.seek(SeekFrom::Start(position))?;
        self.sync_data()?;
        Ok(())
    }
    fn sync(&mut self) -> Result<()> {
        Ok(self.sync_all()?)
    }
}

pub(super) struct FileArchiveOutput {
    buffer: Option<BufWriter<File>>,
}

impl FileArchiveOutput {
    pub(super) fn new(file: File) -> Self {
        Self {
            buffer: Some(BufWriter::new(file)),
        }
    }
}

impl Write for FileArchiveOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.buffer
            .as_mut()
            .ok_or_else(|| {
                std::io::Error::other("Archive file buffer unavailable")
            })?
            .write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.buffer
            .as_mut()
            .ok_or_else(|| {
                std::io::Error::other("Archive file buffer unavailable")
            })?
            .flush()
    }
}

impl ArchiveOutput for FileArchiveOutput {
    fn checkpoint(&mut self) -> Result<Option<u64>> {
        self.flush()?;
        Ok(Some(
            self.buffer
                .as_mut()
                .context("Archive file buffer unavailable")?
                .get_mut()
                .stream_position()?,
        ))
    }
    fn rollback(&mut self, position: u64) -> Result<()> {
        let (mut file, _) = self
            .buffer
            .take()
            .context("Archive file buffer unavailable")?
            .into_parts();
        ArchiveOutput::rollback(&mut file, position)?;
        self.buffer = Some(BufWriter::new(file));
        Ok(())
    }
    fn sync(&mut self) -> Result<()> {
        self.flush()?;
        self.buffer
            .as_ref()
            .context("Archive file buffer unavailable")?
            .get_ref()
            .sync_all()?;
        Ok(())
    }
}

impl Drop for FileArchiveOutput {
    fn drop(&mut self) {
        if let Some(buffer) = self.buffer.take() {
            drop(buffer.into_parts());
        }
    }
}

pub(super) struct CaptureOutcome<W> {
    pub(super) output: W,
    pub(super) error_count: usize,
    pub(super) warning_count: usize,
    pub(super) caveat_count: usize,
    pub(super) completed: bool,
}

impl<W> CaptureOutcome<W> {
    pub(super) const fn non_caveat_warning_count(&self) -> usize {
        self.warning_count.saturating_sub(self.caveat_count)
    }
}

pub(super) trait CaptureSource {
    fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
        let mut source = CapturedSource::capture(
            path,
            None,
            &archive_apple_read_options(),
            false,
        )?;
        source.hash(path)?;
        Ok(source)
    }
    fn open(&mut self, path: &Path) -> Result<Box<dyn PayloadSource>> {
        Ok(Box::new(DiskPayloadSource::open(path)?))
    }
}

#[derive(Default)]
pub(super) struct FilesystemCapture {
    apple_read_options: AppleReadOptions,
    best_effort_source_change: bool,
}

impl FilesystemCapture {
    fn from_options(options: &ArchiveCreateOptions) -> Self {
        Self {
            apple_read_options: options.apple_read.resolve(),
            best_effort_source_change: options.on_source_change
                == crate::args::SourceChangePolicy::BestEffort,
        }
    }
}

impl CaptureSource for FilesystemCapture {
    fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
        let mut source = CapturedSource::capture(
            path,
            None,
            &self.apple_read_options,
            self.best_effort_source_change,
        )?;
        source.hash(path)?;
        Ok(source)
    }
}

pub(super) struct CaptureRequest<'a> {
    pub(super) sources: &'a [PathBuf],
    pub(super) archive: &'a Path,
    pub(super) plan: &'a SourcePlan,
    pub(super) continue_on_error: bool,
    pub(super) recovered: Option<&'a JournalReader>,
    pub(super) journal: bool,
    pub(super) options: &'a ArchiveCreateOptions,
}

#[cfg(test)]
pub(super) fn create_archive<W: ArchiveOutput>(
    output: W,
    sources: &[PathBuf],
    archive: &Path,
    plan: &SourcePlan,
    continue_on_error: bool,
    recovered: Option<&JournalReader>,
    journal: bool,
) -> Result<CaptureOutcome<W>> {
    create_archive_with_options(
        output,
        sources,
        archive,
        plan,
        continue_on_error,
        recovered,
        journal,
        &ArchiveCreateOptions::default(),
    )
}

pub(super) fn create_archive_with_options<W: ArchiveOutput>(
    output: W,
    sources: &[PathBuf],
    archive: &Path,
    plan: &SourcePlan,
    continue_on_error: bool,
    recovered: Option<&JournalReader>,
    journal: bool,
    options: &ArchiveCreateOptions,
) -> Result<CaptureOutcome<W>> {
    let mut capture = FilesystemCapture::from_options(options);
    capture_archive(
        output,
        CaptureRequest {
            sources,
            archive,
            plan,
            continue_on_error,
            recovered,
            journal,
            options,
        },
        &mut capture,
    )
}

fn persist_source_error<W: ArchiveOutput>(
    writer: &mut JournalWriter<W>,
    record: &JournalErrorRecord,
) -> Result<()> {
    writer.record_error(record).with_context(|| {
        format!("Cannot persist source failure: {}", record.error_message)
    })?;
    writer.output_mut().flush().with_context(|| {
        format!("Cannot flush source failure: {}", record.error_message)
    })?;
    writer.output_mut().sync().with_context(|| {
        format!("Cannot sync source failure: {}", record.error_message)
    })
}

pub(super) fn persist_warning_record<W: ArchiveOutput>(
    writer: &mut JournalWriter<W>,
    code: &str,
    message: String,
    count: &mut usize,
    caveat_count: &mut usize,
) -> Result<()> {
    let warning = JournalWarningRecord {
        code: code.to_owned(),
        message,
        timestamp_sec: i64::try_from(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
        )?,
    };
    let is_caveat = warning.is_platform_caveat();
    writer.record_warning(&warning).with_context(|| {
        format!("Cannot persist metadata warning: {}", warning.message)
    })?;
    writer.output_mut().flush().with_context(|| {
        format!("Cannot flush metadata warning: {}", warning.message)
    })?;
    *count = count.saturating_add(1);
    if is_caveat {
        *caveat_count = caveat_count.saturating_add(1);
    }
    Ok(())
}

fn persist_metadata_warnings<W: ArchiveOutput>(
    writer: &mut JournalWriter<W>,
    entity: &FileEntity,
    path: &Path,
    count: &mut usize,
    caveat_count: &mut usize,
) -> Result<()> {
    crate::journal::capture::visit_warnings(entity, &mut |_entity, message| {
        persist_warning_record(
            writer,
            "FileReadWarning",
            format!("{}: {message}", path.display()),
            count,
            caveat_count,
        )
    })
}

pub(super) fn capture_archive<W: ArchiveOutput>(
    output: W,
    request: CaptureRequest<'_>,
    capture: &mut impl CaptureSource,
) -> Result<CaptureOutcome<W>> {
    let CaptureRequest {
        sources,
        archive,
        plan,
        continue_on_error,
        recovered,
        journal,
        options,
    } = request;
    options.validate()?;
    let best_effort_source_change =
        options.on_source_change == crate::args::SourceChangePolicy::BestEffort;
    let apple_read_options = options.apple_read.resolve();
    let session = if let Some(recovered) = recovered {
        recovered.session.clone()
    } else {
        let working_directory = std::env::current_dir()?;
        let environment = if options.full_provenance {
            std::sync::Arc::new(ctb_io_environment::capture())
        } else {
            ctb_io_environment::capture_quick_arc()
        };
        JournalSessionRecord {
            sources: sources
                .iter()
                .map(|source| working_directory.join(source))
                .collect(),
            destination: archive.to_path_buf(),
            origin_platform: u32::from(current_platform()),
            environment: Some(environment),
        }
    };
    let magic = if journal {
        crate::journal::stream::JournalMagic::JournalV5
    } else {
        crate::journal::stream::JournalMagic::ArchiveV2
    };
    let mut writer = if let Some(recovered) = recovered {
        recovered.resume_writer_with_policy(output, options.strict)?
    } else {
        JournalWriter::new(output, &session, magic)?
    };
    let mut error_count = 0_usize;
    let mut warning_count = 0_usize;
    let mut caveat_count = 0_usize;
    for diagnostic in &plan.diagnostics {
        persist_source_error(&mut writer, diagnostic)?;
        error_count = error_count.saturating_add(1);
    }
    if error_count != 0 && !continue_on_error {
        return Ok(CaptureOutcome {
            output: writer.into_output(),
            error_count,
            warning_count,
            caveat_count,
            completed: false,
        });
    }
    let mut hardlinks = CommittedHardlinks::default();
    let mut tree = plan.tree.clone();
    let mut committed_paths = HashSet::new();
    if let Some(recovered) = recovered {
        for member in &recovered.members {
            let relative = member
                .entity
                .identity
                .relative_path
                .as_ref()
                .context("Committed member missing path")?;
            committed_paths.insert(relative.clone());
            if matches!(member.entity.kind, FileEntityKind::Regular { .. }) {
                hardlinks.commit(&member.entity, relative, None);
            }
        }
    }
    for member in &plan.members {
        if committed_paths.contains(&member.relative) {
            continue;
        }
        let CapturedSource {
            mut entity,
            snapshot,
        } = match capture.capture(&member.source) {
            Ok(source) => source,
            Err(error) => {
                persist_source_error(
                    &mut writer,
                    &JournalErrorRecord::from_error(
                        &member.source,
                        JournalErrorStage::MetadataRead,
                        &error,
                    ),
                )?;
                error_count = error_count.saturating_add(1);
                if continue_on_error {
                    continue;
                }
                return Ok(CaptureOutcome {
                    output: writer.into_output(),
                    error_count,
                    warning_count,
                    caveat_count,
                    completed: false,
                });
            }
        };
        tree.retain(&snapshot);
        let mut effective_relative = member.relative.clone();
        if let Some(name) = member.relative.file_name() {
            for (enabled, extension) in [
                (
                    apple_read_options.read_apple_single_as,
                    ctb_io::file::apple_double::AppleSingleExtension::As,
                ),
                (
                    apple_read_options.read_apple_single_asf,
                    ctb_io::file::apple_double::AppleSingleExtension::Asf,
                ),
            ] {
                if enabled {
                    if let Some(stem) = extension.strip_from_name(name) {
                        if entity.identity.filename_bytes()
                            == Some(stem.as_encoded_bytes())
                        {
                            effective_relative =
                                member.relative.with_file_name(stem);
                            break;
                        }
                    }
                }
            }
        }
        crate::journal::capture::finalize_warnings(
            &snapshot,
            &mut entity,
            &mut |_, _| Ok(()),
        )?;
        let change_warnings = if best_effort_source_change {
            snapshot.change_warnings()?
        } else {
            Vec::new()
        };
        crate::journal::capture::strip_accepted_entity_warnings(
            &mut entity,
            &change_warnings,
            !options.strict,
            best_effort_source_change,
        );
        tree.visit_pending_warnings(&mut |code, message| {
            persist_warning_record(
                &mut writer,
                code,
                message.to_owned(),
                &mut warning_count,
                &mut caveat_count,
            )
        })?;
        entity.identity.relative_path = Some(effective_relative.clone());
        entity.identity.enclosing_path = None;
        if let Some(environment) = &session.environment {
            attach_environment(&mut entity, environment);
        }
        persist_metadata_warnings(
            &mut writer,
            &entity,
            &member.source,
            &mut warning_count,
            &mut caveat_count,
        )?;
        if let Err(error) =
            crate::journal::stream::ensure_clean_metadata(&entity)
        {
            persist_source_error(
                &mut writer,
                &JournalErrorRecord::from_error(
                    &member.source,
                    JournalErrorStage::MetadataRead,
                    &error,
                ),
            )?;
            error_count = error_count.saturating_add(1);
            if continue_on_error {
                continue;
            }
            return Ok(CaptureOutcome {
                output: writer.into_output(),
                error_count,
                warning_count,
                caveat_count,
                completed: false,
            });
        }
        if matches!(entity.kind, FileEntityKind::Regular { .. })
            && entity.identity.nlink > 1
        {
            match hardlinks.lookup_with_snapshot(
                &entity,
                &effective_relative,
                Some(&snapshot),
            ) {
                Ok(Some(target)) => {
                    entity.kind = FileEntityKind::Hardlink {
                        target_relative_path: LinkPath::from_relative_path(
                            target,
                        )?,
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    persist_source_error(
                        &mut writer,
                        &JournalErrorRecord::from_error(
                            &member.source,
                            JournalErrorStage::PostCheck,
                            &error,
                        ),
                    )?;
                    error_count = error_count.saturating_add(1);
                    if continue_on_error {
                        continue;
                    }
                    return Ok(CaptureOutcome {
                        output: writer.into_output(),
                        error_count,
                        warning_count,
                        caveat_count,
                        completed: false,
                    });
                }
            }
        }
        let mut payload = if matches!(
            entity.kind,
            FileEntityKind::Regular { .. }
        ) && !journal
        {
            let opened: Result<Box<dyn PayloadSource>> = match snapshot
                .interpreted_payload()
            {
                Ok(Some(interpreted)) => {
                    let mut mem =
                        ctb_io::file::MemoryPayloadSource::new(interpreted)?;
                    mem.bind_snapshot(&snapshot)?;
                    Ok(Box::new(mem))
                }
                Ok(None) => {
                    match capture.open(&member.source).and_then(|payload| {
                        crate::journal::capture::CapturedPayload::new_with_caveat_policy(
                            payload,
                            &snapshot,
                            !options.strict,
                        )
                    }) {
                        Ok(captured) => Ok(Box::new(captured)),
                        Err(err) => Err(err),
                    }
                }
                Err(err) => Err(err),
            };
            match opened {
                Ok(payload) => Some(payload),
                Err(error) => {
                    persist_source_error(
                        &mut writer,
                        &JournalErrorRecord::from_error(
                            &member.source,
                            JournalErrorStage::PayloadOpen,
                            &error,
                        ),
                    )?;
                    error_count = error_count.saturating_add(1);
                    if continue_on_error {
                        continue;
                    }
                    return Ok(CaptureOutcome {
                        output: writer.into_output(),
                        error_count,
                        warning_count,
                        caveat_count,
                        completed: false,
                    });
                }
            }
        } else {
            None
        };
        let checkpoint = writer.output_mut().checkpoint()?;
        let precommit = || {
            tree.validate()?;
            snapshot.retain_changes(snapshot.validate()?)?;
            Ok(())
        };
        let bodies = if journal {
            ctb_io::file::encoding::BodyPolicy::Omit
        } else {
            ctb_io::file::encoding::BodyPolicy::Include
        };
        let result = if let Some(payload) = &mut payload {
            writer.write_entity_checked(
                &entity,
                Some(payload.as_mut()),
                bodies,
                precommit,
            )
        } else {
            writer.write_entity_checked(&entity, None, bodies, precommit)
        };
        if let Err(error) = result {
            if writer.is_failed() {
                if !writer.can_rollback_source_failure() {
                    return Err(error).context(
                        "Archive output or unclassified member failure",
                    );
                }
                let position = checkpoint.with_context(|| format!("Cannot roll back forward-only archive after source failure: {error:#}"))?;
                writer.rollback_source_failure(|output| output.rollback(position))
                    .with_context(|| format!("Cannot roll back archive after source failure: {error:#}"))?;
            }
            persist_source_error(
                &mut writer,
                &JournalErrorRecord::from_error(
                    &member.source,
                    JournalErrorStage::PayloadRead,
                    &error,
                ),
            )?;
            error_count = error_count.saturating_add(1);
            if continue_on_error {
                continue;
            }
            return Ok(CaptureOutcome {
                output: writer.into_output(),
                error_count,
                warning_count,
                caveat_count,
                completed: false,
            });
        }
        writer.output_mut().flush()?;
        writer.output_mut().sync()?;
        if matches!(entity.kind, FileEntityKind::Regular { .. }) {
            hardlinks.commit(&entity, &effective_relative, Some(&snapshot));
        }
    }
    if let Err(error) = tree.validate() {
        persist_source_error(
            &mut writer,
            &JournalErrorRecord::from_error(
                archive,
                JournalErrorStage::PostCheck,
                &error,
            ),
        )?;
        error_count = error_count.saturating_add(1);
        if !continue_on_error {
            return Ok(CaptureOutcome {
                output: writer.into_output(),
                error_count,
                warning_count,
                caveat_count,
                completed: false,
            });
        }
    }
    tree.visit_pending_warnings(&mut |code, message| {
        persist_warning_record(
            &mut writer,
            code,
            message.to_owned(),
            &mut warning_count,
            &mut caveat_count,
        )
    })?;
    let mut output = writer.finish()?;
    output.sync()?;
    Ok(CaptureOutcome {
        output,
        error_count,
        warning_count,
        caveat_count,
        completed: true,
    })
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
    fn archive_raw_apple_source_free_roundtrip() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir_all(source.join("__MACOSX"))?;
        std::fs::create_dir(source.join(".AppleDouble"))?;
        let mut apple = ctb_io::file::AppleArchive {
            format: ctb_io::file::AppleFormat::AppleDouble,
            version: ctb_io::file::VERSION_2_0_BE,
            real_name: None,
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: None,
            resource_fork: Some(b"resource".to_vec()),
            data_fork_size: None,
            resource_fork_size: Some(8),
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let double = ctb_io::file::write_apple_single_double(&apple)?;
        apple.format = ctb_io::file::AppleFormat::AppleSingle;
        apple.data_fork = Some(b"single primary".to_vec());
        let single = ctb_io::file::write_apple_single_double(&apple)?;
        let originals = [
            ("valid", b"primary valid".to_vec()),
            ("._valid", double.clone()),
            ("malformed", b"primary malformed".to_vec()),
            ("._malformed", b"malformed".to_vec()),
            ("._orphan", b"ordinary dot underscore".to_vec()),
            ("__MACOSX/._valid", double.clone()),
            (".AppleDouble/valid", double),
            ("single", single.clone()),
            ("single.as", single.clone()),
            ("single.asf", single),
        ];
        for (relative, bytes) in &originals {
            std::fs::write(source.join(relative), bytes)?;
        }
        let sources = vec![source.clone()];
        let archive = temporary.path().join("backup.cscarchive");
        let plan = plan_sources(&sources, &archive)?;
        ensure!(plan.diagnostics.is_empty());
        let expected: HashSet<_> = originals
            .iter()
            .map(|(relative, _)| Path::new("source").join(relative))
            .chain([
                PathBuf::from("source"),
                PathBuf::from("source/__MACOSX"),
                PathBuf::from("source/.AppleDouble"),
            ])
            .collect();
        ensure!(
            plan.members
                .iter()
                .map(|member| member.relative.clone())
                .collect::<HashSet<_>>()
                == expected
        );
        let outcome = create_archive(
            FileArchiveOutput::new(File::create(&archive)?),
            &sources,
            &archive,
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
        std::fs::remove_dir_all(&source)?;
        let reader = JournalReader::new(File::open(&archive)?)?;
        reader.verify()?;
        ensure!(
            reader
                .members
                .iter()
                .filter_map(|member| member
                    .entity
                    .identity
                    .relative_path
                    .clone())
                .collect::<HashSet<_>>()
                == expected
        );
        for (relative, bytes) in &originals {
            let member = reader
                .members
                .iter()
                .find(|member| {
                    member.entity.identity.relative_path.as_deref()
                        == Some(Path::new("source").join(relative).as_path())
                })
                .context("Missing raw Apple member")?;
            ensure!(
                member.entity.streams.is_empty()
                    && member.entity.metadata.apple.is_none()
            );
            let mut payload = reader.payload(member)?;
            let mut archived = Vec::new();
            payload.read_to_end(&mut archived)?;
            payload.finish()?;
            ensure!(
                &archived == bytes,
                "Raw container bytes changed: {relative}"
            );
        }
        let destination = temporary.path().join("restored");
        extract_archive(
            &reader,
            &destination,
            &MaterializeOptions::default(),
            false,
        )?;
        for (relative, bytes) in &originals {
            ensure!(
                std::fs::read(destination.join("source").join(relative))?
                    == *bytes
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_raw_capture_has_no_companion_dependency() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let path = temporary.path().join("main");
        let companion = temporary.path().join("._main");
        std::fs::write(&path, b"primary")?;
        std::fs::write(&companion, b"malformed")?;
        let raw = FilesystemCapture::default().capture(&path)?;
        let read_alongside = AppleReadOptions {
            read_apple_double_alongside: true,
            ..Default::default()
        };
        ensure!(
            CapturedSource::capture(&path, None, &read_alongside, false)
                .is_err()
        );
        std::fs::write(&companion, b"changed companion")?;
        ensure!(raw.snapshot.validate()?.is_empty());
        let mut payload = raw.open(&path)?;
        let mut bytes = Vec::new();
        payload.read_to_end(&mut bytes)?;
        payload.finish()?;
        ensure!(bytes == b"primary");
        #[cfg(unix)]
        {
            std::fs::remove_file(&companion)?;
            std::os::unix::fs::symlink("missing", &companion)?;
            FilesystemCapture::default().capture(&path)?;
            ensure!(
                CapturedSource::capture(&path, None, &read_alongside, false)
                    .is_err()
            );
            ensure!(std::fs::read_link(&companion)? == Path::new("missing"));
            ensure!(std::fs::read(&path)? == b"primary");
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn capture_final_tree_failure_obeys_continue_policy() -> Result<()> {
        struct MutatingOutput {
            output: FileArchiveOutput,
            root: PathBuf,
            syncs: usize,
        }
        impl Write for MutatingOutput {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.output.write(bytes)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                self.output.flush()
            }
        }
        impl ArchiveOutput for MutatingOutput {
            fn checkpoint(&mut self) -> Result<Option<u64>> {
                self.output.checkpoint()
            }
            fn rollback(&mut self, position: u64) -> Result<()> {
                self.output.rollback(position)
            }
            fn sync(&mut self) -> Result<()> {
                self.output.sync()?;
                self.syncs = self.syncs.saturating_add(1);
                if self.syncs == 2 {
                    std::fs::write(self.root.join("late"), b"late")?;
                }
                Ok(())
            }
        }
        for continue_on_error in [false, true] {
            let temporary = tempfile::tempdir()?;
            let root = temporary.path().join("source");
            std::fs::create_dir(&root)?;
            std::fs::write(root.join("child"), b"primary")?;
            let sources = vec![root.clone()];
            let archive = temporary.path().join("output");
            let plan = plan_sources(&sources, &archive)?;
            let output = MutatingOutput {
                output: FileArchiveOutput::new(File::create(&archive)?),
                root,
                syncs: 0,
            };
            let outcome = create_archive(
                output,
                &sources,
                &archive,
                &plan,
                continue_on_error,
                None,
                false,
            )?;
            ensure!(
                outcome.error_count == 1
                    && outcome.completed == continue_on_error
            );
            drop(outcome.output);
            let reader = JournalReader::recover(File::open(&archive)?)?;
            ensure!(reader.members.len() == 2 && reader.errors.len() == 1);
            ensure!(
                reader.is_completed() == continue_on_error
                    && reader.verify().is_err()
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn capture_archive_retains_snapshot_cleanup_warning() -> Result<()> {
        struct CleanupCapture;
        impl CaptureSource for CleanupCapture {
            fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
                let source = FilesystemCapture::default().capture(path)?;
                source.snapshot.retain_cleanup_warnings(vec![
                    "injected symlink cleanup warning".to_owned(),
                ])?;
                Ok(source)
            }
        }
        let temporary = tempfile::tempdir()?;
        let path = temporary.path().join("link");
        std::os::unix::fs::symlink("target", &path)?;
        let sources = vec![path];
        let archive = temporary.path().join("output");
        let plan = plan_sources(&sources, &archive)?;
        let outcome = capture_archive(
            FileArchiveOutput::new(File::create(&archive)?),
            capture_request(&sources, &archive, &plan, false),
            &mut CleanupCapture,
        )?;
        ensure!(
            !outcome.completed
                && outcome.warning_count > 0
                && outcome.error_count == 1
        );
        drop(outcome.output);
        let reader = JournalReader::recover(File::open(&archive)?)?;
        ensure!(reader.warnings.iter().any(|warning| {
            warning.message.contains("injected symlink cleanup")
        }));
        ensure!(reader.members.is_empty());
        ensure!(reader.errors.iter().any(|error| {
            error.error_message.contains("injected symlink cleanup")
        }));
        ensure!(reader.verify().is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn capture_tree_rejects_planning_and_later_child_changes() -> Result<()> {
        struct AddChild {
            root: PathBuf,
        }
        impl CaptureSource for AddChild {
            fn capture(&mut self, path: &Path) -> Result<CapturedSource> {
                if path != self.root {
                    std::fs::write(self.root.join("added"), b"new")?;
                }
                FilesystemCapture::default().capture(path)
            }
        }
        for during_capture in [false, true] {
            for continue_on_error in [false, true] {
                let temporary = tempfile::tempdir()?;
                let root = temporary.path().join("source");
                std::fs::create_dir(&root)?;
                std::fs::write(root.join("child"), b"original")?;
                let sources = vec![root.clone()];
                let archive = temporary.path().join("output");
                let plan = plan_sources(&sources, &archive)?;
                if !during_capture {
                    std::fs::write(root.join("added"), b"new")?;
                }
                let outcome = capture_archive(
                    FileArchiveOutput::new(File::create(&archive)?),
                    capture_request(
                        &sources,
                        &archive,
                        &plan,
                        continue_on_error,
                    ),
                    &mut AddChild { root },
                )?;
                ensure!(outcome.error_count > 0);
                ensure!(outcome.completed == continue_on_error);
                drop(outcome.output);
                let reader = JournalReader::recover(File::open(&archive)?)?;
                ensure!(reader.has_diagnostics() && reader.verify().is_err());
                if during_capture {
                    ensure!(reader.members.len() == 1);
                }
            }
        }
        Ok(())
    }


    #[crate::ctb_test]
    fn archive_runtime_removed_capture_open_and_recursive_warning() -> Result<()>
    {
        let temporary = tempfile::tempdir()?;
        let failed = temporary.path().join("failed");
        let good = temporary.path().join("good");
        std::fs::write(&good, b"good")?;
        for fault in [
            CaptureFault::None,
            CaptureFault::Capture,
            CaptureFault::Open,
            CaptureFault::Warning,
        ] {
            for continue_on_error in [false, true] {
                std::fs::write(&failed, b"failed")?;
                let archive = temporary.path().join("runtime.cscarchive");
                let sources = vec![failed.clone(), good.clone()];
                let plan = plan_sources(&sources, &archive)?;
                if matches!(fault, CaptureFault::None) {
                    std::fs::remove_file(&failed)?;
                }
                let mut capture = FaultCapture {
                    path: failed.clone(),
                    fault,
                    opened: Vec::new(),
                };
                let outcome = capture_archive(
                    FileArchiveOutput::new(File::create(&archive)?),
                    capture_request(
                        &sources,
                        &archive,
                        &plan,
                        continue_on_error,
                    ),
                    &mut capture,
                )?;
                ensure!(
                    outcome.error_count == 1
                        && outcome.completed == continue_on_error
                );
                ensure!(
                    outcome.non_caveat_warning_count()
                        == usize::from(matches!(fault, CaptureFault::Warning))
                );
                drop(outcome.output);
                let reader = JournalReader::recover(File::open(&archive)?)?;
                ensure!(
                    reader.errors.len() == 1
                        && reader.members.len()
                            == usize::from(continue_on_error)
                );
                let expected_stage = if matches!(fault, CaptureFault::Open) {
                    JournalErrorStage::PayloadOpen
                } else {
                    JournalErrorStage::MetadataRead
                };
                ensure!(
                    reader
                        .errors
                        .first()
                        .context("Missing runtime diagnostic")?
                        .stage
                        == expected_stage
                );
                ensure!(
                    reader
                        .warnings
                        .iter()
                        .filter(|warning| !warning.is_platform_caveat())
                        .count()
                        == usize::from(matches!(fault, CaptureFault::Warning))
                );
                if matches!(fault, CaptureFault::Warning) {
                    ensure!(!capture.opened.contains(&failed));
                    ensure!(reader.warnings.iter().any(|warning| {
                        !warning.is_platform_caveat()
                            && warning
                                .message
                                .contains("injected recursive warning")
                    }));
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_buffered_source_rollback_exact_members_and_sequence()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let first = temporary.path().join("first");
        let failed = temporary.path().join("failed");
        let last = temporary.path().join("last");
        std::fs::write(&first, b"first committed contents")?;
        std::fs::write(&failed, vec![0xAC; 131_072])?;
        std::fs::write(&last, b"last committed contents")?;
        let archive = temporary.path().join("rollback.cscarchive");
        let sources = vec![first, failed.clone(), last];
        let plan = plan_sources(&sources, &archive)?;
        for fault in [CaptureFault::Read, CaptureFault::Finish] {
            for continue_on_error in [false, true] {
                let mut capture = FaultCapture {
                    path: failed.clone(),
                    fault,
                    opened: Vec::new(),
                };
                let outcome = capture_archive(
                    FileArchiveOutput::new(File::create(&archive)?),
                    capture_request(
                        &sources,
                        &archive,
                        &plan,
                        continue_on_error,
                    ),
                    &mut capture,
                )?;
                ensure!(
                    outcome.error_count == 1
                        && outcome.non_caveat_warning_count() == 0
                        && outcome.completed == continue_on_error
                );
                drop(outcome.output);
                let reader = JournalReader::recover(File::open(&archive)?)?;
                ensure!(
                    reader.errors.len() == 1
                        && reader.members.len()
                            == if continue_on_error { 2 } else { 1 }
                );
                ensure!(
                    reader.sequence == if continue_on_error { 2 } else { 1 }
                );
                let mut contents = Vec::new();
                reader
                    .payload(
                        reader
                            .members
                            .first()
                            .context("Missing first member")?,
                    )?
                    .read_to_end(&mut contents)?;
                ensure!(contents == b"first committed contents");
                if continue_on_error {
                    reader.verify_integrity()?;
                    contents.clear();
                    reader
                        .payload(
                            reader
                                .members
                                .last()
                                .context("Missing last member")?,
                        )?
                        .read_to_end(&mut contents)?;
                    ensure!(contents == b"last committed contents");
                }
                ensure!(reader.verify().is_err());
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_forward_only_source_fault_aborts_without_completion()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let failed = temporary.path().join("failed");
        let good = temporary.path().join("good");
        std::fs::write(&failed, vec![0xAC; 131_072])?;
        std::fs::write(&good, b"not attempted")?;
        let archive = temporary.path().join("stdout.cscarchive");
        let sources = vec![failed.clone(), good.clone()];
        let plan = plan_sources(&sources, &archive)?;
        for continue_on_error in [false, true] {
            let output = ForwardOutput::default();
            let bytes = output.0.clone();
            let mut capture = FaultCapture {
                path: failed.clone(),
                fault: CaptureFault::Read,
                opened: Vec::new(),
            };
            let error = capture_archive(
                output,
                capture_request(&sources, &archive, &plan, continue_on_error),
                &mut capture,
            )
            .err()
            .context("Forward output accepted a source fault")?;
            ensure!(
                format!("{error:#}").contains("injected source read failure")
            );
            ensure!(
                !capture.opened.contains(&good)
                    && bytes.borrow().len() > 32_768
            );
            std::fs::write(&archive, &*bytes.borrow())?;
            let reader = JournalReader::recover(File::open(&archive)?)?;
            ensure!(
                !reader.is_completed()
                    && reader.members.is_empty()
                    && reader.errors.is_empty()
            );
            ensure!(JournalReader::new(File::open(&archive)?).is_err());
        }
        let mut cursor = std::io::Cursor::new(Vec::new());
        ensure!(cursor.checkpoint()?.is_none() && cursor.rollback(0).is_err());
        let mut vector = Vec::new();
        ensure!(vector.checkpoint()?.is_none() && vector.rollback(0).is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_sink_diagnostic_and_rollback_failures_abort() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let failed = temporary.path().join("failed");
        let good = temporary.path().join("good");
        std::fs::write(&failed, vec![0xAC; 131_072])?;
        std::fs::write(&good, b"not attempted")?;
        let archive = temporary.path().join("sink.cscarchive");
        let sources = vec![failed.clone(), good.clone()];
        let plan = plan_sources(&sources, &archive)?;
        for fault in [
            OutputFault::Write,
            OutputFault::WriteZero,
            OutputFault::Flush,
            OutputFault::Sync,
            OutputFault::Rollback,
            OutputFault::Diagnostic,
        ] {
            let output = FaultOutput {
                output: FileArchiveOutput::new(File::create(&archive)?),
                fault,
                started: false,
                rolled_back: false,
            };
            let source_fault = if matches!(
                fault,
                OutputFault::Rollback | OutputFault::Diagnostic
            ) {
                CaptureFault::Read
            } else {
                CaptureFault::None
            };
            let mut capture = FaultCapture {
                path: failed.clone(),
                fault: source_fault,
                opened: Vec::new(),
            };
            let error = capture_archive(
                output,
                capture_request(&sources, &archive, &plan, true),
                &mut capture,
            )
            .err()
            .with_context(|| format!("Sink fault accepted: {fault:?}"))?;
            if matches!(fault, OutputFault::Rollback | OutputFault::Diagnostic)
            {
                ensure!(
                    format!("{error:#}")
                        .contains("injected source read failure")
                );
            }
            ensure!(!capture.opened.contains(&good));
            let reader = JournalReader::recover(File::open(&archive)?)?;
            ensure!(!reader.is_completed() && reader.errors.is_empty());
        }
        Ok(())
    }

    #[crate::ctb_test]
    #[cfg(unix)]
    fn archive_failed_hardlink_definition_is_never_referenced() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let failed = temporary.path().join("failed");
        let definition = temporary.path().join("definition");
        let reference = temporary.path().join("reference");
        std::fs::write(&failed, vec![0xCA; 131_072])?;
        std::fs::hard_link(&failed, &definition)?;
        std::fs::hard_link(&failed, &reference)?;
        let archive = temporary.path().join("hardlinks.cscarchive");
        let sources = vec![failed.clone(), definition.clone(), reference];
        let plan = plan_sources(&sources, &archive)?;
        let mut capture = FaultCapture {
            path: failed,
            fault: CaptureFault::Read,
            opened: Vec::new(),
        };
        let outcome = capture_archive(
            FileArchiveOutput::new(File::create(&archive)?),
            capture_request(&sources, &archive, &plan, true),
            &mut capture,
        )?;
        ensure!(outcome.error_count == 1 && outcome.completed);
        drop(outcome.output);
        let reader = JournalReader::new(File::open(&archive)?)?;
        reader.verify_integrity()?;
        validate_members(&reader)?;
        ensure!(reader.members.len() == 2);
        ensure!(matches!(
            reader
                .members
                .first()
                .context("Missing definition")?
                .entity
                .kind,
            FileEntityKind::Regular { .. }
        ));
        let FileEntityKind::Hardlink {
            target_relative_path,
        } = &reader
            .members
            .last()
            .context("Missing hardlink")?
            .entity
            .kind
        else {
            bail!("Expected a committed hardlink reference");
        };
        ensure!(target_relative_path.to_path_buf()? == Path::new("definition"));
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_diagnostic_status_rejects_extraction() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let archive = temporary.path().join("failed.cscarchive");
        let destination = temporary.path().join("destination");
        let source = temporary.path().join("unreadable");
        let session = JournalSessionRecord {
            sources: vec![source.clone()],
            destination: archive.clone(),
            origin_platform: u32::from(current_platform()),
            environment: None,
        };
        let mut writer = JournalWriter::new(
            File::create(&archive)?,
            &session,
            crate::journal::stream::JournalMagic::ArchiveV2,
        )?;
        let mut committed =
            FileEntity::from_vec(b"salvaged member payload".to_vec());
        committed.identity.relative_path = Some(PathBuf::from("salvaged.txt"));
        let mut payload = ctb_io::file::MemoryPayloadSource::new(
            b"salvaged member payload".to_vec(),
        )?;
        writer.write_entity(&committed, Some(&mut payload))?;
        let mut unrestorable = FileEntity::from_vec(Vec::new());
        unrestorable.identity.relative_path =
            Some(PathBuf::from("unrestorable.sock"));
        unrestorable.kind = FileEntityKind::Socket;
        writer.write_entity(&unrestorable, None)?;
        writer.record_error(&crate::journal::JournalErrorRecord {
            path: source.clone(),
            raw_path: source.as_os_str().as_encoded_bytes().to_vec(),
            stage: crate::journal::JournalErrorStage::MetadataRead,
            error_message: "Injected capture failure".to_owned(),
            os_error: Some(13),
            timestamp_sec: 0,
        })?;
        drop(writer.finish()?);
        let listed = run_archive(&ArchiveArgs {
            command: ArchiveCommand::List {
                archive: archive.clone(),
            },
        })?;
        ensure!(
            matches!(listed, ToolResult::Immediate { exit_code: 1, stderr, .. }
            if String::from_utf8_lossy(&stderr).contains("Injected capture failure"))
        );
        ensure!(
            run_archive(&ArchiveArgs {
                command: ArchiveCommand::Verify {
                    archive: archive.clone(),
                    strict: false,
                    recover: false
                }
            })
            .is_err()
        );
        ensure!(
            run_archive(&ArchiveArgs {
                command: ArchiveCommand::Extract {
                    archive: archive.clone(),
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
        ensure!(
            !destination.exists(),
            "Failed capture modified extraction destination"
        );
        let verify_recover = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Verify {
                archive: archive.clone(),
                strict: false,
                recover: true,
            },
        })?;
        let ToolResult::Immediate {
            exit_code: verify_code,
            stderr: verify_stderr,
            ..
        } = verify_recover
        else {
            bail!(
                "Expected Immediate ToolResult from archive verify --recover"
            );
        };
        let verify_diag = String::from_utf8_lossy(&verify_stderr);
        ensure!(
            verify_code == 1,
            "Recover verify on diagnostic archive must report non-success partial status"
        );
        ensure!(
            verify_diag.contains("Injected capture failure")
                && verify_diag.contains("Archive is not a clean capture.")
        );

        let extract_recover = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Extract {
                archive,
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
        let ToolResult::Immediate {
            exit_code: extract_code,
            stderr: extract_stderr,
            ..
        } = extract_recover
        else {
            bail!(
                "Expected Immediate ToolResult from archive extract --recover"
            );
        };
        let extract_diag = String::from_utf8_lossy(&extract_stderr);
        ensure!(
            extract_code == 1,
            "Recover extract on diagnostic archive must report non-success partial status"
        );
        ensure!(extract_diag.contains("Injected capture failure"));
        ensure!(extract_diag.contains("Extraction loss: Archive member cannot be restored: unrestorable.sock"));
        ensure!(extract_diag.contains("extraction_losses: 1"));
        ensure!(
            std::fs::read(destination.join("salvaged.txt"))?
                == b"salvaged member payload"
        );
        ensure!(!destination.join("unrestorable.sock").exists());
        Ok(())
    }
}
