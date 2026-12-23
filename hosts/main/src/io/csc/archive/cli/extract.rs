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

//! Sandboxed archive extraction, hardlink/symlink/stream restoration, and directory metadata finalization.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn extract_archive(
    reader: &JournalReader,
    destination: &Path,
    options: &MaterializeOptions,
    recover: bool,
) -> Result<Vec<String>> {
    ensure!(
        cfg!(any(unix, windows)),
        "Sandboxed archive extraction is unsupported on this platform"
    );
    if !recover {
        if options.check_ctime && !cfg!(windows) {
            reader.verify_self_contained_strict()?;
        } else {
            reader.verify_self_contained()?;
        }
    }
    validate_members(reader)?;
    let mut losses = Vec::new();
    if let Some(metadata) = existing_metadata(destination)? {
        ensure!(
            metadata.is_dir() && !metadata.file_type().is_symlink(),
            "Extraction destination is not a real directory"
        );
    }
    for member in &reader.members {
        let orig_relative = member
            .entity
            .identity
            .relative_path
            .as_deref()
            .context("Missing archive member path")?;
        let adapted_buf;
        let relative = if options.strict_lossless
            || orig_relative.as_os_str().is_empty()
            || orig_relative == Path::new(".")
        {
            orig_relative
        } else {
            let (adapted, _) =
                ctb_io::file::adapt_relative_path_for_materialization(
                    orig_relative,
                    cfg!(windows),
                );
            adapted_buf = adapted;
            &adapted_buf
        };
        let path = destination.join(relative);
        for ancestor in path
            .ancestors()
            .take_while(|ancestor| *ancestor != destination)
        {
            if let Some(metadata) = existing_metadata(ancestor)? {
                ensure!(
                    !metadata.file_type().is_symlink(),
                    "Extraction path contains an existing symlink: {}",
                    ancestor.display()
                );
            }
        }
        match &member.entity.kind {
            FileEntityKind::Fifo
            | FileEntityKind::CharDevice { .. }
            | FileEntityKind::BlockDevice { .. } => {
                ensure!(
                    options.copy_specials,
                    "Special member requires --copy-specials-as-specials: {}",
                    relative.display()
                );
            }
            FileEntityKind::Socket
            | FileEntityKind::Door
            | FileEntityKind::Inaccessible => {
                if recover {
                    let msg = format!(
                        "Archive member cannot be restored: {}; skipping in recover mode",
                        relative.display()
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                    continue;
                }
                bail!(
                    "Archive member cannot be restored: {}",
                    relative.display()
                );
            }
            FileEntityKind::Symlink { target }
                if options.symlink_policy
                    != SymlinkValidationPolicy::PreserveVerbatim =>
            {
                ctb_io::file::validate_symlink_target(
                    destination,
                    &path,
                    target.to_path_buf()?.as_os_str().as_encoded_bytes(),
                    options.symlink_policy,
                )?;
            }
            _ => {}
        }
        if relative != Path::new(".") {
            match std::fs::symlink_metadata(&path) {
                Ok(metadata) => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        let archive_metadata = reader.file.metadata()?;
                        ensure!(
                            metadata.dev() != archive_metadata.dev()
                                || metadata.ino() != archive_metadata.ino(),
                            "Extraction would overwrite the archive itself: {}",
                            path.display()
                        );
                    }
                    ensure!(
                        options.existing_entry_policy
                            == ctb_io::file::ExistingEntryPolicy::Replace,
                        "Extraction destination already exists; use --overwrite: {}",
                        path.display()
                    );
                    let existing_is_symlink =
                        metadata_is_symlink_or_reparse(&metadata);
                    ensure!(
                        !existing_is_symlink
                            && ((metadata.is_file()
                                && matches!(
                                    member.entity.kind,
                                    FileEntityKind::Regular { .. }
                                ))
                                || (metadata.is_dir()
                                    && member.entity.is_dir())),
                        "Cannot overwrite this entry type: {}",
                        path.display()
                    );
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
    }
    let sandbox = SandboxableDir::create_or_open(destination)?;
    for member in reader
        .members
        .iter()
        .filter(|member| member.entity.is_dir())
    {
        let orig_relative = member
            .entity
            .identity
            .relative_path
            .as_deref()
            .context("Missing directory path")?;
        let adapted_buf;
        let relative = if options.strict_lossless
            || orig_relative.as_os_str().is_empty()
            || orig_relative == Path::new(".")
        {
            orig_relative
        } else {
            let (adapted, _) =
                ctb_io::file::adapt_relative_path_for_materialization(
                    orig_relative,
                    cfg!(windows),
                );
            adapted_buf = adapted;
            &adapted_buf
        };
        sandbox
            .ensure_dir_all(relative, PathTraversalPolicy::StrictSandboxed)?;
        if let Err(error) =
            sandbox.authorize_metadata(relative, options.existing_entry_policy)
        {
            if recover {
                let msg = format!(
                    "Failed to authorize directory metadata for {}: {error:#}; skipping in recover mode",
                    relative.display()
                );
                warn_fmt!("{msg}");
                losses.push(msg);
            } else {
                return Err(error);
            }
        }
    }
    for hardlinks in [false, true] {
        for member in reader.members.iter().filter(|member| {
            !member.entity.is_dir()
                && matches!(member.entity.kind, FileEntityKind::Hardlink { .. })
                    == hardlinks
        }) {
            // Reason for fallback: member without explicit relative path defaults to empty path.
            let relative = member
                .entity
                .identity
                .relative_path
                .as_deref()
                .unwrap_or(Path::new(""));
            if matches!(
                member.entity.kind,
                FileEntityKind::Socket
                    | FileEntityKind::Door
                    | FileEntityKind::Inaccessible
            ) {
                continue;
            }
            let materialize_res =
                if matches!(member.entity.kind, FileEntityKind::Regular { .. })
                {
                    match reader.payload(member) {
                        Ok(mut payload) => {
                            ctb_io::file::materialize_entity_with_stream_source(
                                &member.entity,
                                Some(&mut payload),
                                &sandbox,
                                options,
                                reader,
                            )
                        }
                        Err(err) => Err(err),
                    }
                } else {
                    ctb_io::file::materialize_entity_with_stream_source(
                        &member.entity,
                        None,
                        &sandbox,
                        options,
                        reader,
                    )
                };
            let receipt = match materialize_res {
                Ok(receipt) => receipt,
                Err(error) if recover => {
                    let msg = format!(
                        "Failed to extract member {}: {error:#}; skipping in recover mode",
                        relative.display()
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                    continue;
                }
                Err(error) => return Err(error),
            };
            for warning in &receipt.warnings {
                warn_fmt!("{warning}");
            }
            if !hardlinks {
                let mut expected = member.entity.clone();
                receipt.apply_stream_adaptations(&mut expected);
                if let Err(error) = ctb_io::file::verify_materialized_entity_ext(
                    &receipt.destination_path,
                    &expected,
                    options.strict_lossless,
                    options.check_atime,
                    options.check_ctime,
                    options.check_birthtime,
                ) {
                    if recover {
                        let msg = format!(
                            "Materialized member verification failed for {}: {error:#}; continuing in recover mode",
                            relative.display()
                        );
                        warn_fmt!("{msg}");
                        losses.push(msg);
                    } else {
                        return Err(error);
                    }
                }
            }
        }
    }
    let mut directories: Vec<_> = reader
        .members
        .iter()
        .filter(|member| member.entity.is_dir())
        .collect();
    directories.sort_by_key(|member| {
        std::cmp::Reverse(
            member
                .entity
                .identity
                .relative_path
                .as_deref()
                .map(Path::components)
                .map(Iterator::count),
        )
    });
    for member in directories {
        let relative = member
            .entity
            .identity
            .relative_path
            .as_deref()
            .context("Missing directory path")?;
        if relative == Path::new(".") {
            if let Err(error) = sandbox
                .authorize_metadata(relative, options.existing_entry_policy)
            {
                if recover {
                    let msg = format!(
                        "Failed to authorize root directory metadata: {error:#}; skipping in recover mode"
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                    continue;
                }
                return Err(error);
            }
            let mut expected = member.entity.clone();
            match ctb_io::file::materialize_directory_streams_and_companions(
                &member.entity,
                destination,
                &sandbox,
                options,
                reader,
            ) {
                Ok((stream_adaptations, warnings)) => {
                    ctb_io::file::MaterializeReceipt {
                        destination_path: destination.to_path_buf(),
                        bytes_written: 0,
                        sha256: None,
                        skipped_identical: false,
                        warnings: Vec::new(),
                        stream_adaptations,
                    }
                    .apply_stream_adaptations(&mut expected);
                    for warning in warnings {
                        warn_fmt!("{warning}");
                    }
                }
                Err(error) if recover => {
                    let msg = format!(
                        "Failed to materialize root directory streams: {error:#}; skipping in recover mode"
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                }
                Err(error) => return Err(error),
            }
            match ctb_io::file::apply_entity_metadata_ext(
                destination,
                None,
                &member.entity.metadata,
                false,
                true,
                options.strict_lossless,
                options.check_ctime,
                options.check_birthtime,
            ) {
                Ok(warnings) => {
                    for warning in warnings {
                        warn_fmt!("{warning}");
                    }
                }
                Err(error) if recover => {
                    let msg = format!(
                        "Failed to apply root directory metadata: {error:#}; skipping in recover mode"
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                }
                Err(error) => return Err(error),
            }
            if let Err(error) = ctb_io::file::verify_materialized_entity_ext(
                destination,
                &expected,
                options.strict_lossless,
                options.check_atime,
                options.check_ctime,
                options.check_birthtime,
            ) {
                if recover {
                    let msg = format!(
                        "Directory verification failed for {}: {error:#}; continuing in recover mode",
                        relative.display()
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                } else {
                    return Err(error);
                }
            }
        } else {
            let mut verify_path = destination.join(relative);
            let mut expected = member.entity.clone();
            match ctb_io::file::materialize_entity_with_stream_source(
                &member.entity,
                None,
                &sandbox,
                options,
                reader,
            ) {
                Ok(receipt) => {
                    receipt.apply_stream_adaptations(&mut expected);
                    verify_path = receipt.destination_path;
                    for warning in receipt.warnings {
                        warn_fmt!("{warning}");
                    }
                }
                Err(error) if recover => {
                    let msg = format!(
                        "Failed to materialize directory metadata for {}: {error:#}; skipping in recover mode",
                        relative.display()
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                }
                Err(error) => return Err(error),
            }
            if let Err(error) = ctb_io::file::verify_materialized_entity_ext(
                &verify_path,
                &expected,
                options.strict_lossless,
                options.check_atime,
                options.check_ctime,
                options.check_birthtime,
            ) {
                if recover {
                    let msg = format!(
                        "Directory verification failed for {}: {error:#}; continuing in recover mode",
                        relative.display()
                    );
                    warn_fmt!("{msg}");
                    losses.push(msg);
                } else {
                    return Err(error);
                }
            }
        }
    }
    Ok(losses)
}

fn existing_metadata(path: &Path) -> Result<Option<std::fs::Metadata>> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error)
            .with_context(|| format!("Cannot inspect {}", path.display())),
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
pub(super) mod tests {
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


    #[cfg(target_os = "linux")]
    #[crate::ctb_test]
    fn archive_directory_timestamp_checks_are_explicit() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        let archive = temporary.path().join("directory.cscarchive");
        let sources = vec![source];
        let plan = plan_sources(&sources, &archive)?;
        let outcome = create_archive(
            File::create(&archive)?,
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
        let mut reader = JournalReader::new(File::open(&archive)?)?;
        for member in &mut reader.members {
            let timestamps = member
                .entity
                .metadata
                .timestamps
                .as_mut()
                .context("Missing directory times")?;
            timestamps.ctime_sec = 1;
            timestamps.ctime_nsec = 0;
        }
        extract_archive(
            &reader,
            &temporary.path().join("normal"),
            &MaterializeOptions::default(),
            false,
        )?;
        for (name, options, expected) in [
            (
                "ctime",
                MaterializeOptions {
                    check_ctime: true,
                    ..Default::default()
                },
                "Ctime mismatch",
            ),
            (
                "full",
                MaterializeOptions {
                    check_atime: true,
                    check_ctime: true,
                    check_birthtime: true,
                    ..Default::default()
                },
                "Cannot reproduce birth time",
            ),
        ] {
            let error = extract_archive(
                &reader,
                &temporary.path().join(name),
                &options,
                false,
            )
            .err()
            .context("Explicit timestamp checks unexpectedly passed")?;
            let formatted = format!("{error:#}");
            ensure!(
                formatted.contains(expected)
                    || formatted.contains("Ctime mismatch"),
                "{error:#}"
            );
        }
        Ok(())
    }


    #[crate::ctb_test]
    #[cfg(unix)]
    fn archive_raw_names_source_free_roundtrip() -> Result<()> {
        use std::os::unix::ffi::OsStringExt;

        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        let destination = temporary.path().join("destination");
        let archive = temporary.path().join("names.cscarchive");
        std::fs::create_dir(&source)?;
        let all_names = [
            std::ffi::OsString::from_vec(b"name\xff".to_vec()),
            std::ffi::OsString::from_vec(b"name\xfe".to_vec()),
            std::ffi::OsString::from("caf\u{e9}"),
            std::ffi::OsString::from("cafe\u{301}"),
        ];
        // Verify archive stream encoding/decoding preserves raw non-UTF-8 and distinct NFC/NFD bytes unconditionally.
        {
            let mem_archive = temporary.path().join("mem_names.cscarchive");
            let session = crate::journal::JournalSessionRecord {
                sources: vec![PathBuf::from("source")],
                destination: PathBuf::new(),
                origin_platform: u32::from(crate::journal::current_platform()),
                environment: None,
            };
            let mut writer = crate::journal::JournalWriter::new(
                File::create(&mem_archive)?,
                &session,
                crate::journal::JournalMagic::ArchiveV3,
            )?;
            for name in &all_names {
                let data = name.as_encoded_bytes().to_vec();
                let mut entity = FileEntity::from_vec(data.clone());
                entity.identity.relative_path =
                    Some(PathBuf::from(name).join(name));
                let mut payload = ctb_io::file::MemoryPayloadSource::new(data)?;
                writer.write_entity_checked(
                    &entity,
                    Some(&mut payload),
                    ctb_io::file::encoding::BodyPolicy::Include,
                    || Ok(()),
                )?;
            }
            writer.finish()?;
            let mem_reader = JournalReader::new(File::open(&mem_archive)?)?;
            mem_reader.verify()?;
            ensure!(mem_reader.members.len() == all_names.len());
            for (member, name) in mem_reader.members.iter().zip(&all_names) {
                ensure!(
                    member.entity.identity.relative_path.as_deref()
                        == Some(PathBuf::from(name).join(name).as_path())
                );
            }
        }
        let mut names = Vec::new();
        for name in &all_names {
            let dir_path = source.join(name);
            if dir_path.exists() {
                // Filesystem normalizes NFC/NFD canonically (e.g. HFS+); keep distinct on-disk entries.
                continue;
            }
            match std::fs::create_dir(&dir_path) {
                Ok(()) => {
                    std::fs::write(
                        dir_path.join(name),
                        name.as_encoded_bytes(),
                    )?;
                    names.push(name.clone());
                }
                Err(err)
                    if matches!(
                        err.raw_os_error(),
                        Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                    ) => {}
                Err(err) => return Err(err.into()),
            }
        }
        ensure!(!names.is_empty());
        run_archive(&ArchiveArgs {
            command: ArchiveCommand::Create {
                archive: archive.clone(),
                sources: vec![source.join("")],
                resume: false,
                continue_on_error: false,
                journal: false,
                options: ArchiveCreateOptions::default(),
            },
        })?;
        for name in &names {
            std::fs::remove_file(source.join(name).join(name))?;
            std::fs::remove_dir(source.join(name))?;
        }
        std::fs::remove_dir(source)?;
        let reader = JournalReader::new(File::open(&archive)?)?;
        reader.verify()?;
        extract_archive(
            &reader,
            &destination,
            &MaterializeOptions::default(),
            false,
        )?;
        for name in &names {
            ensure!(
                std::fs::read(destination.join(name).join(name))?
                    == name.as_encoded_bytes()
            );
        }
        ensure!(std::fs::read_dir(destination)?.count() == names.len());
        Ok(())
    }

    #[crate::ctb_test]
    fn archive_source_free_tree_roundtrip() -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        let data = vec![0xA5; 131_072];
        std::fs::write(source.join("data"), &data)?;
        std::fs::write(source.join("empty"), [])?;
        let archive_path = temporary.path().join("backup.cscarchive");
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
        ensure!(
            outcome.completed
                && outcome.error_count == 0
                && outcome.non_caveat_warning_count() == 0
        );
        drop(outcome.output);
        std::fs::remove_dir_all(&source)?;
        let reader = JournalReader::new(File::open(&archive_path)?)?;
        reader.verify()?;
        let destination = temporary.path().join("restored");
        let options = MaterializeOptions {
            force_overwrite: true,
            ..Default::default()
        };
        extract_archive(&reader, &destination, &options, false)?;
        ensure!(std::fs::read(destination.join("source/data"))? == data);
        ensure!(std::fs::read(destination.join("source/empty"))?.is_empty());
        ensure!(
            extract_archive(&reader, &destination, &options, false).is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    #[cfg(unix)]
    fn archive_existing_root_requires_overwrite() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        let destination = temporary.path().join("destination");
        let archive = temporary.path().join("backup.cscarchive");
        std::fs::create_dir(&source)?;
        std::fs::create_dir(&destination)?;
        std::fs::write(source.join("data"), b"new payload")?;
        std::fs::write(destination.join("data"), b"original payload")?;
        std::fs::set_permissions(
            &source,
            std::fs::Permissions::from_mode(0o700),
        )?;
        std::fs::set_permissions(
            &destination,
            std::fs::Permissions::from_mode(0o755),
        )?;
        run_archive(&ArchiveArgs {
            command: ArchiveCommand::Create {
                archive: archive.clone(),
                sources: vec![source.join("")],
                resume: false,
                continue_on_error: false,
                journal: false,
                options: ArchiveCreateOptions::default(),
            },
        })?;
        let reader = JournalReader::new(File::open(archive)?)?;
        let options = MaterializeOptions::default();
        ensure!(
            extract_archive(&reader, &destination, &options, false).is_err()
        );
        ensure!(
            std::fs::read(destination.join("data"))? == b"original payload"
        );
        ensure!(
            std::fs::metadata(&destination)?.permissions().mode() & 0o777
                == 0o755
        );
        std::fs::remove_file(destination.join("data"))?;
        ensure!(
            extract_archive(&reader, &destination, &options, false).is_err()
        );
        ensure!(!destination.join("data").exists());
        let options = MaterializeOptions {
            existing_entry_policy: ctb_io::file::ExistingEntryPolicy::Replace,
            ..options
        };
        extract_archive(&reader, &destination, &options, false)?;
        ensure!(std::fs::read(destination.join("data"))? == b"new payload");
        ensure!(
            std::fs::metadata(destination)?.permissions().mode() & 0o777
                == 0o700
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn archive_preflight_rejects_traversal_and_symlink_ancestors() -> Result<()>
    {
        ensure!(normalized_member(Path::new("../outside")).is_err());
        ensure!(normalized_member(Path::new("/outside")).is_err());
        ensure!(normalized_member(Path::new("C:/outside")).is_err());
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        std::fs::write(source.join("data"), b"archive")?;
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
        let reader = JournalReader::new(File::open(&path)?)?;
        let destination = temporary.path().join("destination");
        std::fs::create_dir(&destination)?;
        #[cfg(any(unix, windows))]
        {
            let outside = temporary.path().join("outside");
            std::fs::create_dir(&outside)?;
            let link_dest = destination.join("source");
            #[cfg(unix)]
            std::os::unix::fs::symlink(&outside, &link_dest)?;
            #[cfg(windows)]
            std::os::windows::fs::symlink_dir(&outside, &link_dest)?;
            let symlink_created = std::fs::symlink_metadata(&link_dest).is_ok();
            #[cfg(windows)]
            if !symlink_created {
                assert!(
                    ctb_io_environment::is_wine(),
                    "Expected symlink_dir to create symlink on native Windows"
                );
                return Ok(());
            }
            #[cfg(not(windows))]
            assert!(symlink_created);
            ensure!(
                extract_archive(
                    &reader,
                    &destination,
                    &MaterializeOptions {
                        existing_entry_policy:
                            ctb_io::file::ExistingEntryPolicy::Replace,
                        ..Default::default()
                    },
                    false
                )
                .is_err()
            );
            ensure!(!outside.join("data").exists());
        }
        Ok(())
    }

    #[cfg(windows)]
    fn windows_qualification_archive(
        source: &Path,
        archive: &Path,
    ) -> Result<JournalReader> {
        let sources = vec![source.to_path_buf()];
        let plan = plan_sources(&sources, archive)?;
        let outcome = create_archive(
            FileArchiveOutput::new(File::create(archive)?),
            &sources,
            archive,
            &plan,
            false,
            None,
            false,
        )?;
        let completed = outcome.completed;
        drop(outcome.output);
        let reader = JournalReader::recover(File::open(archive)?)?;
        ensure!(
            completed && reader.errors.is_empty() && reader.warnings.is_empty(),
            "Windows capture was not clean: errors {:?}, warnings {:?}",
            reader.errors,
            reader.warnings
        );
        reader.verify_self_contained()?;
        Ok(reader)
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn windows_native_qualification_large_ads_source_free_archive() -> Result<()>
    {
        use ctb_io::file::streams::{
            AttachedStreamSource, FilesystemStreamSource,
        };
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source.bin");
        std::fs::write(&source, b"primary payload")?;
        let mut surrogate = vec![58_u16, 0xd800];
        surrogate.extend(":$DATA".encode_utf16());
        let names = [
            ":e\u{301}:$DATA".encode_utf16().collect::<Vec<_>>(),
            ":\u{e9}:$DATA".encode_utf16().collect::<Vec<_>>(),
            surrogate,
        ];
        let mut expected = Vec::new();
        for (index, name) in names.into_iter().enumerate() {
            let mut path = source.as_os_str().encode_wide().collect::<Vec<_>>();
            path.extend(&name);
            let path = PathBuf::from(std::ffi::OsString::from_wide(&path));
            let size = 2_097_169_u64;
            let byte = u8::try_from(index)?
                .checked_add(41)
                .context("Fixture byte overflow")?;
            let mut output = match File::create(&path) {
                Ok(file) => file,
                Err(err) if err.raw_os_error() == Some(2) => {
                    assert!(
                        ctb_io_environment::is_wine(),
                        "Unexpected NTFS ADS creation failure on native Windows: {err}"
                    );
                    return Ok(());
                }
                Err(err) => return Err(err.into()),
            };
            ensure!(
                std::io::copy(
                    &mut std::io::Read::take(std::io::repeat(byte), size),
                    &mut output
                )? == size
            );
            output.sync_all()?;
            let mut digest = ctb_formats_checksum::Sha256Stream::new();
            std::io::copy(
                &mut std::io::Read::take(std::io::repeat(byte), size),
                &mut digest,
            )?;
            expected.push((
                ctb_io::file::StreamName::from_windows_utf16(&name),
                size,
                digest.finalize(),
            ));
        }
        let archive = temporary.path().join("ads.cscarchive");
        let reader = windows_qualification_archive(&source, &archive)?;
        let member = reader
            .members
            .iter()
            .find(|member| {
                member.entity.identity.relative_path.as_deref()
                    == Some(Path::new("source.bin"))
            })
            .context("Missing ADS archive member")?;
        ensure!(member.entity.streams.len() == expected.len());
        for stream in &member.entity.streams {
            ensure!(
                stream.data.is_none()
                    && matches!(
                        stream.payload.as_ref().map(|payload| &payload.0),
                        Some(
                            ctb_formats_dcstring::BinaryPayloadRef::FileSpan { .. }
                        )
                    ),
                "Large ADS was materialized in memory"
            );
        }
        std::fs::remove_file(&source)?;
        for strict_lossless in [true, false] {
            let destination = temporary.path().join(if strict_lossless {
                "default"
            } else {
                "best-effort"
            });
            let options = MaterializeOptions {
                strict_lossless,
                ..Default::default()
            };
            extract_archive(&reader, &destination, &options, false)
                .with_context(|| format!("ADS qualification with strict_lossless={strict_lossless}"))?;
            let restored = destination.join("source.bin");
            ensure!(std::fs::read(&restored)? == b"primary payload");
            let streams =
                ctb_io::file::streams::read_and_hash_streams(&restored)?;
            ensure!(streams.len() == expected.len());
            for (name, size, sha256) in &expected {
                let stream = streams
                    .iter()
                    .find(|stream| stream.name.as_ref() == Some(name))
                    .context("ADS name changed during archive round-trip")?;
                ensure!(stream.data.is_none());
                ensure!(
                    matches!(stream.entity.kind, FileEntityKind::Regular { size: actual, sha256: digest, .. } if actual == *size && digest == *sha256)
                );
                let mut payload = FilesystemStreamSource.open(stream)?;
                let mut digest = ctb_formats_checksum::Sha256Stream::new();
                ensure!(std::io::copy(&mut payload, &mut digest)? == *size);
                ensure!(digest.finalize() == *sha256);
            }
        }
        Ok(())
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn windows_native_qualification_reparse_source_free_archive() -> Result<()>
    {
        use ctb_io::file::metadata::{NativeMetadataValue, reparse, windows};
        let temporary = tempfile::tempdir()?;
        let source = temporary.path().join("source");
        std::fs::create_dir_all(source.join("target-dir"))?;
        std::fs::write(source.join("target-file"), b"target payload")?;
        std::os::windows::fs::symlink_file(
            "target-file",
            source.join("file-link"),
        )?;
        std::os::windows::fs::symlink_dir(
            "target-dir",
            source.join("dir-link"),
        )?;
        let junction = source.join("junction");
        std::fs::create_dir(&junction)?;
        let target = std::fs::canonicalize(source.join("target-dir"))?;
        let target =
            target.to_str().context("Fixture target is not Unicode")?;
        let target = target
            .strip_prefix(r"\\?\")
            .context("Missing native fixture path prefix")?;
        let buffer = reparse::build_mount_point_reparse_buffer(
            &format!(r"\??\{target}"),
            target,
        )?;
        let mut native = FileEntity::from_filesystem(&junction, None)?
            .metadata
            .native
            .context("Missing native Windows metadata")?;
        native
            .values
            .insert("reparse.data".into(), NativeMetadataValue::Bytes(buffer));
        if let Err(err) =
            windows::apply_windows_reparse_metadata(&junction, &native, true)
        {
            assert!(
                ctb_io_environment::is_wine(),
                "Unexpected junction reparse point failure on native Windows: {err:#}"
            );
            assert_eq!(
                err.downcast_ref::<std::io::Error>()
                    .and_then(std::io::Error::raw_os_error),
                Some(50)
            );
            return Ok(());
        }
        let mut expected = Vec::new();
        for name in ["file-link", "dir-link", "junction"] {
            let entity = FileEntity::from_filesystem(&source.join(name), None)?;
            ensure!(
                matches!(entity.kind, FileEntityKind::Symlink { .. }),
                "Reparse point was not captured as a link: {name}"
            );
            let native = entity
                .metadata
                .native
                .context("Missing captured reparse metadata")?;
            let bytes = native
                .values
                .get("reparse.data")
                .context("Missing captured reparse buffer")?
                .clone();
            expected.push((name, entity.kind, bytes));
        }
        let archive = temporary.path().join("reparse.cscarchive");
        let reader = windows_qualification_archive(&source, &archive)?;
        for name in ["file-link", "dir-link", "junction"] {
            std::fs::remove_file(source.join(name))
                .or_else(|_| std::fs::remove_dir(source.join(name)))?;
        }
        std::fs::remove_dir_all(&source)?;
        for strict_lossless in [true, false] {
            let destination = temporary.path().join(if strict_lossless {
                "default"
            } else {
                "best-effort"
            });
            let options = MaterializeOptions {
                strict_lossless,
                ..Default::default()
            };
            extract_archive(&reader, &destination, &options, false)
                .with_context(|| format!("Reparse qualification with strict_lossless={strict_lossless}"))?;
            for (name, kind, bytes) in &expected {
                let restored = FileEntity::from_filesystem(
                    &destination.join("source").join(name),
                    None,
                )?;
                ensure!(
                    &restored.kind == kind,
                    "Reparse target changed: {name}"
                );
                ensure!(
                    restored
                        .metadata
                        .native
                        .as_ref()
                        .and_then(|native| native.values.get("reparse.data"))
                        == Some(bytes),
                    "Reparse buffer changed: {name}"
                );
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum UnixTestStreamCarrier {
        NativeXattr(&'static str),
        WindowsAdsAlongside(&'static str),
    }

    #[cfg(unix)]
    impl UnixTestStreamCarrier {
        pub(crate) fn probe(
            directory: &Path,
            preferred_user_xattr: &'static str,
        ) -> Result<Self> {
            let probe_path = directory.join(".ctb_xattr_probe");
            std::fs::write(&probe_path, b"probe")?;
            let carrier = match xattr::set(
                &probe_path,
                preferred_user_xattr,
                b"probe",
            ) {
                Ok(()) => Self::NativeXattr(preferred_user_xattr),
                Err(err)
                    if err.raw_os_error() == Some(nix::libc::ENOTSUP) =>
                {
                    match xattr::set(
                        &probe_path,
                        "com.apple.ResourceFork",
                        b"probe",
                    ) {
                        Ok(()) => Self::NativeXattr("com.apple.ResourceFork"),
                        Err(rsrc_err)
                            if rsrc_err.raw_os_error()
                                == Some(nix::libc::ENOTSUP) =>
                        {
                            Self::WindowsAdsAlongside(preferred_user_xattr)
                        }
                        Err(rsrc_err) => return Err(rsrc_err.into()),
                    }
                }
                Err(err) => return Err(err.into()),
            };
            std::fs::remove_file(&probe_path)?;
            Ok(carrier)
        }

        pub(crate) const fn stream_name(self) -> &'static str {
            match self {
                Self::NativeXattr(name) | Self::WindowsAdsAlongside(name) => {
                    name
                }
            }
        }

        pub(crate) fn create_options(self) -> ArchiveCreateOptions {
            let mut options = ArchiveCreateOptions::default();
            if matches!(self, Self::WindowsAdsAlongside(_)) {
                options.apple_read.read_windows_ads = true;
            }
            options
        }

        pub(crate) fn write_source_stream(
            self,
            target_file: &Path,
            payload: &[u8],
        ) -> Result<()> {
            match self {
                Self::NativeXattr(name) => {
                    xattr::set(target_file, name, payload)?;
                }
                Self::WindowsAdsAlongside(name) => {
                    let mut companion = target_file.as_os_str().to_os_string();
                    companion.push(":");
                    companion.push(name);
                    std::fs::write(PathBuf::from(companion), payload)?;
                }
            }
            Ok(())
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn archive_links_and_attached_streams_capture_fidelity_contract()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let carrier = UnixTestStreamCarrier::probe(
            temporary.path(),
            "user.ctb.archive",
        )?;

        // 1. Default mode (`strict: false`): succeeds as losslessly as the OS/filesystem
        // allows, recording inherent Unix `ctime` restoration caveats when present and
        // completing full roundtrip verification and extraction.
        let source = temporary.path().join("source");
        std::fs::create_dir(&source)?;
        std::fs::write(source.join("data"), b"linked payload")?;
        std::fs::hard_link(source.join("data"), source.join("hardlink"))?;
        std::os::unix::fs::symlink("data", source.join("symlink"))?;
        carrier.write_source_stream(&source.join("data"), b"stream payload")?;
        let archive_path = temporary.path().join("backup.cscarchive");
        let sources = vec![source.clone()];
        let create_options = carrier.create_options();
        let plan =
            plan_sources_with_options(&sources, &archive_path, &create_options)?;
        let outcome = create_archive_with_options(
            File::create(&archive_path)?,
            &sources,
            &archive_path,
            &plan,
            false,
            None,
            false,
            &create_options,
        )?;
        ensure!(
            outcome.completed
                && outcome.error_count == 0
                && outcome.non_caveat_warning_count() == 0
        );
        let caveat_count = outcome.caveat_count;
        drop(outcome.output);
        std::fs::remove_dir_all(&source)?;
        let reader = JournalReader::new(File::open(&archive_path)?)?;
        ensure!(
            reader.is_completed()
                && reader.errors.is_empty()
                && reader.warnings.len() == caveat_count
                && reader.warnings.iter().all(JournalWarningRecord::is_platform_caveat)
        );
        assert_links_and_attached_streams_restored(
            &reader,
            &temporary.path().join("restored"),
            carrier,
        )?;
        let listed = run_archive(&ArchiveArgs {
            command: ArchiveCommand::List {
                archive: archive_path.clone(),
            },
        })?;
        ensure!(matches!(
            listed,
            ToolResult::Immediate { exit_code: 0, .. }
        ));
        let verified_default = run_archive(&ArchiveArgs {
            command: ArchiveCommand::Verify {
                archive: archive_path.clone(),
                strict: false,
                recover: false,
            },
        })?;
        ensure!(matches!(
            verified_default,
            ToolResult::Immediate { exit_code: 0, .. }
        ));
        if caveat_count > 0 {
            ensure!(reader.verify_strict().is_err());
            ensure!(
                run_archive(&ArchiveArgs {
                    command: ArchiveCommand::Verify {
                        archive: archive_path,
                        strict: true,
                        recover: false,
                    },
                })
                .is_err()
            );
        } else {
            reader.verify_strict()?;
        }

        // 2. Strict mode (`strict: true`): requires 100% losslessness and refuses capture
        // if the OS/filesystem cannot preserve source `ctime`.
        let strict_source = temporary.path().join("strict_source");
        std::fs::create_dir(&strict_source)?;
        std::fs::write(strict_source.join("data"), b"linked payload")?;
        std::fs::hard_link(
            strict_source.join("data"),
            strict_source.join("hardlink"),
        )?;
        std::os::unix::fs::symlink("data", strict_source.join("symlink"))?;
        carrier.write_source_stream(
            &strict_source.join("data"),
            b"stream payload",
        )?;
        let strict_archive = temporary.path().join("strict.cscarchive");
        let strict_sources = vec![strict_source.clone()];
        let mut strict_options = carrier.create_options();
        strict_options.strict = true;
        let strict_plan = plan_sources_with_options(
            &strict_sources,
            &strict_archive,
            &strict_options,
        )?;
        let strict_outcome = create_archive_with_options(
            File::create(&strict_archive)?,
            &strict_sources,
            &strict_archive,
            &strict_plan,
            false,
            None,
            false,
            &strict_options,
        )?;
        let strict_clean = strict_outcome.completed
            && strict_outcome.error_count == 0
            && strict_outcome.warning_count == 0;
        if !strict_clean {
            ensure!(
                !strict_outcome.completed
                    && strict_outcome.error_count == 1
                    && strict_outcome.warning_count > 0
            );
        }
        let strict_error_count = strict_outcome.error_count;
        let strict_warning_count = strict_outcome.warning_count;
        drop(strict_outcome.output);
        std::fs::remove_dir_all(&strict_source)?;
        if !strict_clean {
            let strict_reader =
                JournalReader::recover(File::open(&strict_archive)?)?;
            ensure!(!strict_reader.is_completed());
            ensure!(
                strict_reader.errors.len() == strict_error_count
                    && strict_reader.warnings.len() == strict_warning_count
            );
            let link = strict_source.join("symlink");
            let data = strict_source.join("data");
            ensure!(strict_reader.warnings.iter().any(|warning| {
                (warning.message.contains(&link.display().to_string())
                    || warning.message.contains(&data.display().to_string()))
                    && ctb_io::file::is_source_timestamp_restore_caveat_warning(
                        &warning.message,
                    )
            }));
            ensure!(strict_reader.errors.iter().any(|error| {
                (error.path == link || error.path == data)
                    && (error.stage == JournalErrorStage::MetadataRead
                        || error.stage == JournalErrorStage::PayloadRead)
                    && ctb_io::file::is_source_timestamp_restore_caveat_warning(
                        &error.error_message,
                    )
            }));
            ensure!(strict_reader.verify().is_err());
            ensure!(
                JournalReader::new(File::open(&strict_archive)?).is_err()
            );
            let strict_listed = run_archive(&ArchiveArgs {
                command: ArchiveCommand::List {
                    archive: strict_archive.clone(),
                },
            })?;
            ensure!(matches!(
                strict_listed,
                ToolResult::Immediate { exit_code: 1, .. }
            ));
            ensure!(
                run_archive(&ArchiveArgs {
                    command: ArchiveCommand::Verify {
                        archive: strict_archive,
                        strict: true,
                        recover: false,
                    }
                })
                .is_err()
            );
            let refused_dest = temporary.path().join("refused");
            ensure!(
                extract_archive(
                    &strict_reader,
                    &refused_dest,
                    &MaterializeOptions::default(),
                    false
                )
                .is_err()
            );
            ensure!(!refused_dest.exists());
        } else {
            let strict_reader =
                JournalReader::new(File::open(&strict_archive)?)?;
            strict_reader.verify_self_contained_strict()?;
        }
        Ok(())
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn archive_links_and_attached_streams_declared_source_free_roundtrip()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let carrier = UnixTestStreamCarrier::probe(
            temporary.path(),
            "user.ctb.archive",
        )?;
        let stream_name = carrier.stream_name().as_bytes();
        let archive_path = temporary.path().join("declared.cscarchive");
        let session = JournalSessionRecord {
            sources: Vec::new(),
            destination: archive_path.clone(),
            origin_platform: u32::from(current_platform()),
            environment: None,
        };
        let mut writer = JournalWriter::new(
            File::create(&archive_path)?,
            &session,
            crate::journal::stream::JournalMagic::ArchiveV3,
        )?;
        let mut data = FileEntity::from_vec(b"linked payload".to_vec());
        data.identity.relative_path = Some(PathBuf::from("source/data"));
        data.streams.push(ctb_io::file::AttachedStream::from_data(
            Some(ctb_io::file::StreamName::from_bytes(stream_name)),
            ctb_io::file::StreamKind::infer_from_name(stream_name),
            b"stream payload".to_vec(),
        )?);
        let mut payload =
            ctb_io::file::MemoryPayloadSource::new(b"linked payload".to_vec())?;
        writer.write_entity(&data, Some(&mut payload))?;
        let mut hardlink = FileEntity::from_vec(Vec::new());
        hardlink.identity.relative_path =
            Some(PathBuf::from("source/hardlink"));
        hardlink.kind = FileEntityKind::Hardlink {
            target_relative_path: LinkPath::from_relative_path(Path::new(
                "source/data",
            ))?,
        };
        writer.write_entity(&hardlink, None)?;
        let mut symlink = FileEntity::from_vec(Vec::new());
        symlink.identity.relative_path = Some(PathBuf::from("source/symlink"));
        symlink.kind = FileEntityKind::Symlink {
            target: LinkPath::from_relative_path(Path::new("data"))?,
        };
        writer.write_entity(&symlink, None)?;
        drop(writer.finish()?);
        let reader = JournalReader::new(File::open(&archive_path)?)?;
        ensure!(
            reader.is_completed()
                && reader.errors.is_empty()
                && reader.warnings.is_empty()
        );
        ensure!(reader.members.len() == 3);
        assert_links_and_attached_streams_restored(
            &reader,
            &temporary.path().join("restored"),
            carrier,
        )
    }

    #[cfg(unix)]
    fn assert_links_and_attached_streams_restored(
        reader: &JournalReader,
        destination: &Path,
        carrier: UnixTestStreamCarrier,
    ) -> Result<()> {
        use std::os::unix::fs::MetadataExt;
        reader.verify()?;
        let mut options = MaterializeOptions {
            force_overwrite: true,
            ..Default::default()
        };
        if matches!(carrier, UnixTestStreamCarrier::WindowsAdsAlongside(_)) {
            options.apple_write_mode =
                ctb_io::file::AppleWriteMode::MaybeWindowsAds;
        }
        extract_archive(reader, destination, &options, false)?;
        let data = destination.join("source/data");
        let hardlink = destination.join("source/hardlink");
        ensure!(std::fs::read(&data)? == b"linked payload");
        ensure!(std::fs::read(&hardlink)? == b"linked payload");
        ensure!(
            std::fs::metadata(&data)?.ino()
                == std::fs::metadata(&hardlink)?.ino()
        );
        ensure!(
            std::fs::read_link(destination.join("source/symlink"))?
                == Path::new("data")
        );
        match carrier {
            UnixTestStreamCarrier::NativeXattr(attr_name) => {
                ensure!(
                    xattr::get(&data, attr_name)?
                        == Some(b"stream payload".to_vec())
                );
                ensure!(
                    xattr::get(hardlink, attr_name)?
                        == Some(b"stream payload".to_vec())
                );
            }
            UnixTestStreamCarrier::WindowsAdsAlongside(attr_name) => {
                let mut companion = data.as_os_str().to_os_string();
                companion.push(":");
                companion.push(attr_name);
                ensure!(std::fs::read(PathBuf::from(companion))? == b"stream payload");
            }
        }
        Ok(())
    }


    #[crate::ctb_test]
    fn archive_extract_best_effort_adapts_overlong_filename_and_verifies()
    -> Result<()> {
        let temporary = tempfile::tempdir()?;
        let archive_path = temporary.path().join("overlong.cscarchive");
        let overlong_name = format!("{}.txt", "b".repeat(260));
        let payload_bytes = b"archived overlong file payload".to_vec();
        let sha256 = ctb_formats_checksum::sha256(&payload_bytes);

        {
            let file = File::create(&archive_path)?;
            let session = crate::journal::JournalSessionRecord {
                sources: vec![PathBuf::from("src")],
                destination: PathBuf::new(),
                origin_platform: u32::from(crate::journal::current_platform()),
                environment: None,
            };
            let mut writer = crate::journal::JournalWriter::new(
                file,
                &session,
                crate::journal::JournalMagic::ArchiveV3,
            )?;
            let entity = FileEntity {
                identity: ctb_io::file::FileIdentity {
                    origin: ctb_io::file::FileOrigin::Synthetic,
                    relative_path: Some(PathBuf::from(&overlong_name)),
                    enclosing_path: None,
                    nlink: 1,
                    hardlink_group: None,
                },
                kind: FileEntityKind::Regular {
                    size: u64::try_from(payload_bytes.len())?,
                    sha256,
                    is_sparse: false,
                    extents: vec![ctb_io::file::payload::Extent::Data {
                        offset: 0,
                        length: u64::try_from(payload_bytes.len())?,
                    }],
                },
                metadata: ctb_io::file::FileMetadata::default(),
                streams: Vec::new(),
            };
            let mut payload =
                ctb_io::file::MemoryPayloadSource::new(payload_bytes.clone())?;
            writer.write_entity_checked(
                &entity,
                Some(&mut payload),
                ctb_io::file::encoding::BodyPolicy::Include,
                || Ok(()),
            )?;
            writer.finish()?;
        }

        // Strict extraction must fail on >255-byte component.
        let strict_dest = temporary.path().join("strict_dest");
        ensure!(
            run_archive(&ArchiveArgs {
                command: ArchiveCommand::Extract {
                    archive: archive_path.clone(),
                    destination: strict_dest,
                    overwrite: false,
                    trust_symlink_targets: false,
                    best_effort_metadata: false,
                    strict: true,
                    check_atime: false,
                    check_ctime: false,
                    check_birthtime: false,
                    copy_specials_as_specials: false,
                    recover: false,
                    apple_write: Default::default(),
                },
            })
            .is_err(),
            "Strict extraction must reject overlong filename"
        );

        // Best-effort extraction must adapt the filename, materialize the file, and pass verification.
        let be_dest = temporary.path().join("be_dest");
        run_archive(&ArchiveArgs {
            command: ArchiveCommand::Extract {
                archive: archive_path.clone(),
                destination: be_dest.clone(),
                overwrite: false,
                trust_symlink_targets: false,
                best_effort_metadata: true,
                strict: false,
                check_atime: false,
                check_ctime: false,
                check_birthtime: false,
                copy_specials_as_specials: false,
                recover: false,
                apple_write: Default::default(),
            },
        })?;

        let (expected_adapted, _) =
            ctb_io::file::adapt_relative_path_for_materialization(
                Path::new(&overlong_name),
                cfg!(windows),
            );
        ensure!(
            std::fs::read(be_dest.join(&expected_adapted))? == payload_bytes,
            "Adapted file must exist with intact payload at {}",
            expected_adapted.display()
        );

        // `verify_directory_against_manifest` in best-effort mode must locate the adapted file.
        let mut verify_args = default_verify_args(archive_path, Some(be_dest));
        verify_args.criteria.best_effort = true;
        verify_args.criteria.ignore_owner = true;
        verify_args.criteria.ignore_perms = true;
        verify_args.criteria.ignore_mtime = true;
        let report =
            crate::verifier::verify_directory_against_manifest(&verify_args)?;
        ensure!(
            report.is_clean(),
            "Best-effort verification against archive with adapted filename must pass: {report:?}"
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_sparse_archive_extract_cross_fs_fidelity() -> Result<()> {
        use ctb_io::file::{Extent, get_file_extents};

        let temporary = tempfile::tempdir()?;
        let archive_path = temporary.path().join("sparse_cross_fs.cscarchive");

        // Build an archive containing a file with an unaligned 16-byte Data prefix,
        // a ~256 KiB Hole (16..262_144), and a 4 KiB Data suffix (262_144..266_240).
        let total_size = 266_240_u64;
        let mut payload_bytes = vec![0_u8; usize::try_from(total_size)?];
        if let Some(prefix) = payload_bytes.get_mut(..16) {
            prefix.copy_from_slice(b"SPARSE_CROSS_FS!");
        }
        if let Some(suffix) = payload_bytes.get_mut(262_144..266_240) {
            suffix.fill(0x7E);
        }
        let mut entity = FileEntity::from_vec(payload_bytes.clone());
        entity.identity.relative_path = Some(PathBuf::from("sparse.bin"));
        if let ctb_io::file::FileEntityKind::Regular {
            ref mut is_sparse,
            ref mut extents,
            ..
        } = entity.kind
        {
            *is_sparse = true;
            *extents = vec![
                Extent::Data {
                    offset: 0,
                    length: 16,
                },
                Extent::Hole {
                    offset: 16,
                    length: 262_128,
                },
                Extent::Data {
                    offset: 262_144,
                    length: 4096,
                },
            ];
        }

        let session = crate::journal::JournalSessionRecord {
            sources: vec![PathBuf::from("source")],
            destination: PathBuf::new(),
            origin_platform: u32::from(crate::journal::current_platform()),
            environment: None,
        };
        let mut writer = crate::journal::JournalWriter::new(
            File::create(&archive_path)?,
            &session,
            crate::journal::JournalMagic::ArchiveV3,
        )?;
        let mut mem_payload =
            ctb_io::file::MemoryPayloadSource::new(payload_bytes.clone())?;
        writer.write_entity_checked(
            &entity,
            Some(&mut mem_payload),
            ctb_io::file::encoding::BodyPolicy::Include,
            || Ok(()),
        )?;
        writer.finish()?;

        let reader = JournalReader::new(File::open(&archive_path)?)?;
        reader.verify()?;

        // 1. Strict extraction fails because no block-based or non-sparse destination can
        // deallocate the unaligned 16..block_size boundary (or any hole on HFS+/FAT).
        let strict_dest = temporary.path().join("strict_dest");
        let strict_res = extract_archive(
            &reader,
            &strict_dest,
            &MaterializeOptions::default(),
            false,
        );
        ensure!(
            strict_res.is_err(),
            "Strict archive extract should reject unrepresentable sparse hole boundaries"
        );

        // 2. Best-effort extraction preserves as much sparseness as the destination filesystem
        // supports, preserves exact logical bytes, and passes best-effort csc-verify.
        let best_dest = temporary.path().join("best_dest");
        let best_opts = MaterializeOptions {
            strict_lossless: false,
            ..MaterializeOptions::default()
        };
        extract_archive(&reader, &best_dest, &best_opts, false)?;
        let extracted_file_path = best_dest.join("sparse.bin");
        ensure!(
            std::fs::read(&extracted_file_path)? == payload_bytes,
            "Extracted logical payload bytes must match archive payload"
        );

        let extracted_file = File::open(&extracted_file_path)?;
        let extracted_meta = extracted_file.metadata()?;
        let fs_info = ctb_io::file::filesystem::query_filesystem_info(
            &extracted_file_path,
            &extracted_meta,
        );
        match get_file_extents(&extracted_file, total_size) {
            Ok(actual_extents) => {
                if fs_info.supports_sparse() == Some(true) {
                    ensure!(
                        actual_extents.iter().any(Extent::is_hole),
                        "Expected aligned interior hole to remain sparse on {}",
                        fs_info.fs_type
                    );
                }
            }
            Err(err)
                if ctb_io::file::is_unsupported_extent_query_error(&err) =>
            {
                ensure!(fs_info.supports_sparse() != Some(true));
            }
            Err(err) => return Err(err),
        }

        let mut verify_args =
            default_verify_args(archive_path, Some(best_dest));
        verify_args.best_effort = true;
        verify_args.strict = false;
        let verify_res = run_csc_verify(&verify_args)?;
        if let ToolResult::Immediate {
            exit_code, stdout, ..
        } = verify_res
        {
            ensure!(
                exit_code == 0,
                "Expected best-effort csc-verify to succeed, got exit {exit_code}:\n{}",
                String::from_utf8_lossy(&stdout)
            );
        }

        Ok(())
    }
}
