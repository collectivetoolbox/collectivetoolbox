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

//! `.cscjournal` and `.cscarchive` snapshot readers, v1..v5 legacy decoders, and `DcMstring` format converters.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Reads a state journal in strict mode, rolling back to the last valid batch or record.
pub fn read_journal_snapshot(path: &Path) -> Result<JournalSnapshot> {
    read_journal_snapshot_with_policy(
        path,
        &ctb_formats_dcstring::DcProjectionPolicy::strict(),
    )
}

/// Reads a state journal using the specified [`ctb_formats_dcstring::DcProjectionPolicy`],
/// rolling back to the last valid batch or record on crash truncation.
pub fn read_journal_snapshot_with_policy(
    path: &Path,
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<JournalSnapshot> {
    let journal_path = resolve_journal_path(path)?;
    let mut file = File::open(&journal_path).with_context(|| {
        format!("Failed to open journal file: {}", journal_path.display())
    })?;

    let mut magic = [0_u8; 8];
    file.read_exact(&mut magic)
        .context("Incomplete journal magic")?;

    let desc_path = journal_path.with_extension("cscdesc");
    let (noatime_used, applied_directories, move_sources) = if desc_path
        .exists()
    {
        if let Ok(desc_content) = std::fs::read_to_string(&desc_path) {
            let noatime = desc_content
                .lines()
                .any(|l| l.trim() == "NoatimeUsed: true");
            let mut dirs = HashMap::new();
            let mut move_srcs = HashMap::new();
            let mut in_applied = false;
            let mut in_move_sources = false;
            for line in desc_content.lines() {
                let trimmed = line.trim();
                if trimmed == "AppliedDirectories:" {
                    in_applied = true;
                    in_move_sources = false;
                    continue;
                }
                if trimmed == "MoveSources:" {
                    in_move_sources = true;
                    in_applied = false;
                    continue;
                }
                if in_applied {
                    if let Some(entry) = trimmed.strip_prefix("- ") {
                        if let Ok(receipt) = serde_json::from_str::<
                            AppliedDirectoryReceipt,
                        >(entry)
                        {
                            dirs.insert(receipt.relative, receipt.identity);
                        }
                    } else if !trimmed.is_empty() && !line.starts_with("  ") {
                        in_applied = false;
                    }
                } else if in_move_sources {
                    if let Some(entry) = trimmed.strip_prefix("- ") {
                        if let Ok(record) =
                            serde_json::from_str::<MoveSourceRecord>(entry)
                        {
                            move_srcs
                                .insert(record.source_path.clone(), record);
                        }
                    } else if !trimmed.is_empty() && !line.starts_with("  ") {
                        in_move_sources = false;
                    }
                }
            }
            (noatime, dirs, move_srcs)
        } else {
            (false, HashMap::new(), HashMap::new())
        }
    } else {
        (false, HashMap::new(), HashMap::new())
    };

    let mut snapshot = match &magic {
        m if m == JOURNAL_MAGIC_V6
            || m == JOURNAL_MAGIC_V5
            || m == JOURNAL_MAGIC_V4
            || m == JOURNAL_MAGIC_V1
            || m == ARCHIVE_MAGIC_V3
            || m == ARCHIVE_MAGIC_V2
            || m == ARCHIVE_MAGIC_V1 =>
        {
            read_v4_journal_snapshot(
                &mut file,
                &journal_path,
                noatime_used,
                policy,
            )?
        }
        _ => {
            anyhow::bail!(
                "Invalid or unrecognized journal magic in {}",
                journal_path.display()
            );
        }
    };
    snapshot.applied_directories = applied_directories;
    snapshot.move_sources = move_sources;
    Ok(snapshot)
}

fn warn_unexpected_stream_bodies(
    entity: &FileEntity,
    warnings: &mut Vec<JournalWarningRecord>,
) {
    let mut pending = vec![entity];
    while let Some(current) = pending.pop() {
        for stream in &current.streams {
            if stream.data.is_some() || stream.payload.is_some() {
                let msg = format!(
                    "Journal snapshot for {:?} contains unexpected embedded stream body: {:?}",
                    entity.identity.relative_path,
                    stream.to_string_lossy()
                );
                warn_fmt!("{msg}");
                warnings.push(JournalWarningRecord {
                    code: "unexpected-journal-stream-body".into(),
                    message: msg,
                    timestamp_sec: 0,
                });
            }
            pending.push(&stream.entity);
        }
    }
}

/// Converts any in-memory cscjournal bytes (legacy or v4+) to a `DcMstring` document.
///
/// Legacy journal versions (revisions 1..=3) are converted to the current Dc format,
/// and then the 8 leading magic bytes are removed from the beginning of the converted data,
/// yielding a native `DcMixed` document.
pub fn convert_cscjournal_to_dcmstring(
    bytes: &[u8],
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    convert_cscjournal_to_dcmstring_with_policy(
        bytes,
        &ctb_formats_dcstring::DcProjectionPolicy::strict(),
    )
}

/// Converts journal bytes, using `policy` when projecting legacy Dc identities.
pub fn convert_cscjournal_to_dcmstring_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    convert_cscjournal_to_dcmstring_with_options(
        bytes,
        policy,
        !policy.is_strict(),
    )
}

/// Converts journal bytes using `policy` for legacy Dc identity projection and
/// `best_effort` for permissive header/payload recovery.
pub fn convert_cscjournal_to_dcmstring_with_options(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
    best_effort: bool,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let opts = ctb_formats_dcstring::DcmmStreamOptions { best_effort };
    if bytes.len() < 8 {
        if !best_effort {
            anyhow::bail!("CscJournal data is too short (< 8 bytes)");
        }
        let (doc, mut log) =
            ctb_formats_dcstring::dc_mixed::dcmm_to_dcmstring_with_options(
                bytes, &opts,
            )?;
        log.warn("CscJournal data is too short (< 8 bytes); decoded in permissive mode");
        return Ok((doc, log));
    }
    let magic = bytes
        .get(..8)
        .context("Slice bounds invalid for journal magic")?;

    let is_v4_or_newer = magic == JOURNAL_MAGIC_V6
        || magic == JOURNAL_MAGIC_V5
        || magic == JOURNAL_MAGIC_V4
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v >= 4))
        || magic == ARCHIVE_MAGIC_V3
        || magic == ARCHIVE_MAGIC_V2
        || magic == ARCHIVE_MAGIC_V1;

    let dcmm_bytes = if is_v4_or_newer {
        bytes
            .get(8..)
            .context("Slice bounds invalid for journal payload")?
    } else {
        let is_legacy = magic == JOURNAL_MAGIC_V1
            || (magic.starts_with(b"CTBCSCJ")
                && magic.get(7).is_some_and(|&v| v < 4));
        if !is_legacy {
            if !best_effort {
                anyhow::bail!(
                    "Invalid or unrecognized cscjournal magic bytes: {magic:?}"
                );
            }
            let (doc, mut log) =
                ctb_formats_dcstring::dc_mixed::dcmm_to_dcmstring_with_options(
                    bytes, &opts,
                )?;
            log.warn(&format!(
                "Unrecognized cscjournal magic bytes {magic:?}; decoded in permissive mode"
            ));
            return Ok((doc, log));
        }
        let converted_bytes =
            legacy::convert_legacy_journal_bytes_with_policy(bytes, policy)?;
        return ctb_formats_dcstring::dc_mixed::dcmm_to_dcmstring_with_options(
            converted_bytes.get(8..).context(
                "Slice bounds invalid for converted journal payload",
            )?,
            &opts,
        );
    };

    ctb_formats_dcstring::dc_mixed::dcmm_to_dcmstring_with_options(
        dcmm_bytes, &opts,
    )
}

/// Converts in-memory cscarchive bytes (v1 or v2) to a `DcMstring` document.
pub fn convert_cscarchive_to_dcmstring_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let best_effort = !policy.is_strict();
    let opts = ctb_formats_dcstring::DcmmStreamOptions { best_effort };
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V3) {
        return ctb_formats_dcstring::dc_mixed::dcmm3_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V2) {
        return ctb_formats_dcstring::dc_mixed::dcmm2_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V1) {
        return ctb_formats_dcstring::dc_mixed::dcmm1_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if !best_effort {
        anyhow::bail!(
            "Input bytes do not start with valid CTBCSCA\\x01, CTBCSCA\\x02, or CTBCSCA\\x03 magic header"
        );
    }
    let (doc, mut log) =
        ctb_formats_dcstring::dc_mixed::dcmm_to_dcmstring_with_options(
            bytes, &opts,
        )?;
    log.warn("Missing or invalid CTBCSCA magic header; decoded payload in permissive mode");
    Ok((doc, log))
}

/// Converts in-memory cscarchive v1 (`CTBCSCA\x01` + `DcMixed1`) bytes to a `DcMstring` document.
pub fn convert_cscarchive1_to_dcmstring_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let best_effort = !policy.is_strict();
    let opts = ctb_formats_dcstring::DcmmStreamOptions { best_effort };
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V1) {
        return ctb_formats_dcstring::dc_mixed::dcmm1_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if !best_effort {
        anyhow::bail!(
            "Input bytes do not start with valid CTBCSCA\\x01 magic header"
        );
    }
    // Reason for fallback: in permissive mode, strip any alternate archive magic header; otherwise decode raw bytes.
    let payload = bytes
        .strip_prefix(ARCHIVE_MAGIC_V3)
        .or_else(|| bytes.strip_prefix(ARCHIVE_MAGIC_V2))
        .unwrap_or(bytes);
    let (doc, mut log) =
        ctb_formats_dcstring::dc_mixed::dcmm1_to_dcmstring_with_options(
            payload, &opts,
        )?;
    log.warn("Missing or mismatched CTBCSCA\\x01 magic header; decoded payload in permissive mode");
    Ok((doc, log))
}

/// Converts in-memory cscarchive v2 (`CTBCSCA\x02` + `DcMixed2`) bytes to a `DcMstring` document.
pub fn convert_cscarchive2_to_dcmstring_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let best_effort = !policy.is_strict();
    let opts = ctb_formats_dcstring::DcmmStreamOptions { best_effort };
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V2) {
        return ctb_formats_dcstring::dc_mixed::dcmm2_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if !best_effort {
        anyhow::bail!(
            "Input bytes do not start with valid CTBCSCA\\x02 magic header"
        );
    }
    // Reason for fallback: in permissive mode, strip any alternate archive magic header; otherwise decode raw bytes.
    let payload = bytes
        .strip_prefix(ARCHIVE_MAGIC_V3)
        .or_else(|| bytes.strip_prefix(ARCHIVE_MAGIC_V1))
        .unwrap_or(bytes);
    let (doc, mut log) =
        ctb_formats_dcstring::dc_mixed::dcmm2_to_dcmstring_with_options(
            payload, &opts,
        )?;
    log.warn("Missing or mismatched CTBCSCA\\x02 magic header; decoded payload in permissive mode");
    Ok((doc, log))
}

/// Converts in-memory cscarchive v3 (`CTBCSCA\x03` + `DcMixed3`) bytes to a `DcMstring` document.
pub fn convert_cscarchive3_to_dcmstring_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<(DcMstring, ctb_formats_utilities::FormatLog)> {
    let best_effort = !policy.is_strict();
    let opts = ctb_formats_dcstring::DcmmStreamOptions { best_effort };
    if let Some(payload) = bytes.strip_prefix(ARCHIVE_MAGIC_V3) {
        return ctb_formats_dcstring::dc_mixed::dcmm3_to_dcmstring_with_options(
            payload, &opts,
        );
    }
    if !best_effort {
        anyhow::bail!(
            "Input bytes do not start with valid CTBCSCA\\x03 magic header"
        );
    }
    // Reason for fallback: in permissive mode, strip any alternate archive magic header; otherwise decode raw bytes.
    let payload = bytes
        .strip_prefix(ARCHIVE_MAGIC_V2)
        .or_else(|| bytes.strip_prefix(ARCHIVE_MAGIC_V1))
        .unwrap_or(bytes);
    let (doc, mut log) =
        ctb_formats_dcstring::dc_mixed::dcmm3_to_dcmstring_with_options(
            payload, &opts,
        )?;
    log.warn("Missing or mismatched CTBCSCA\\x03 magic header; decoded payload in permissive mode");
    Ok((doc, log))
}

/// Encodes a `DcMstring` into `CscJournal6` (`CTBCSCJ\x06` + `DcMixed3`) bytes.
pub fn dcmstring_to_cscjournal(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let mut out =
        Vec::with_capacity(JOURNAL_MAGIC_V6.len().saturating_add(doc.len()));
    out.extend_from_slice(JOURNAL_MAGIC_V6);
    out.extend_from_slice(doc.as_bytes());
    Ok((out, ctb_formats_utilities::FormatLog::default()))
}

/// Encodes a `DcMstring` into legacy `CscJournal5` (`CTBCSCJ\x05` + `DcMixed2`) bytes,
/// returning an error if any sequence cannot be unambiguously represented in `DcMixed2`.
pub fn dcmstring_to_cscjournal5(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let (dcmm2, log) = ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2(doc)?;
    let mut out =
        Vec::with_capacity(JOURNAL_MAGIC_V5.len().saturating_add(dcmm2.len()));
    out.extend_from_slice(JOURNAL_MAGIC_V5);
    out.extend_from_slice(&dcmm2);
    Ok((out, log))
}

/// Encodes a `DcMstring` into `CscArchive3` (`CTBCSCA\x03` + `DcMixed3`) bytes.
pub fn dcmstring_to_cscarchive(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    dcmstring_to_cscarchive3(doc)
}

/// Encodes a `DcMstring` into legacy `CscArchive1` (`CTBCSCA\x01` + `DcMixed1`) bytes.
pub fn dcmstring_to_cscarchive1(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let (dcmm1, log) = ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm1(doc)?;
    let mut out =
        Vec::with_capacity(ARCHIVE_MAGIC_V1.len().saturating_add(dcmm1.len()));
    out.extend_from_slice(ARCHIVE_MAGIC_V1);
    out.extend_from_slice(&dcmm1);
    Ok((out, log))
}

/// Encodes a `DcMstring` into legacy `CscArchive2` (`CTBCSCA\x02` + `DcMixed2`) bytes,
/// returning an error if any sequence cannot be unambiguously represented in `DcMixed2`.
pub fn dcmstring_to_cscarchive2(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let (dcmm2, log) = ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2(doc)?;
    let mut out =
        Vec::with_capacity(ARCHIVE_MAGIC_V2.len().saturating_add(dcmm2.len()));
    out.extend_from_slice(ARCHIVE_MAGIC_V2);
    out.extend_from_slice(&dcmm2);
    Ok((out, log))
}

/// Encodes a `DcMstring` into `CscArchive3` (`CTBCSCA\x03` + `DcMixed3`) bytes.
pub fn dcmstring_to_cscarchive3(
    doc: &DcMstring,
) -> Result<(Vec<u8>, ctb_formats_utilities::FormatLog)> {
    let mut out =
        Vec::with_capacity(ARCHIVE_MAGIC_V3.len().saturating_add(doc.len()));
    out.extend_from_slice(ARCHIVE_MAGIC_V3);
    out.extend_from_slice(doc.as_bytes());
    Ok((out, ctb_formats_utilities::FormatLog::default()))
}

/// Converts in-memory cscjournal bytes to current `DcMixed` journal bytes (`CSCJRNL5`),
/// or returns version 4+ journal bytes unmodified.
pub fn convert_cscjournal_to_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    convert_cscjournal_to_bytes_with_policy(
        bytes,
        &ctb_formats_dcstring::DcProjectionPolicy::strict(),
    )
}

/// Converts journal bytes, using `policy` when projecting legacy Dc identities.
pub fn convert_cscjournal_to_bytes_with_policy(
    bytes: &[u8],
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<Vec<u8>> {
    anyhow::ensure!(
        bytes.len() >= 8,
        "CscJournal data is too short (< 8 bytes)"
    );
    let magic = bytes
        .get(..8)
        .context("Slice bounds invalid for journal magic")?;
    if magic == JOURNAL_MAGIC_V6
        || magic == JOURNAL_MAGIC_V5
        || magic == JOURNAL_MAGIC_V4
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v >= 4))
        || magic == ARCHIVE_MAGIC_V3
        || magic == ARCHIVE_MAGIC_V2
        || magic == ARCHIVE_MAGIC_V1
    {
        Ok(bytes.to_vec())
    } else if magic == JOURNAL_MAGIC_V1
        || (magic.starts_with(b"CTBCSCJ")
            && magic.get(7).is_some_and(|&v| v < 4))
    {
        legacy::convert_legacy_journal_bytes_with_policy(bytes, policy)
    } else {
        anyhow::bail!(
            "Invalid or unrecognized cscjournal magic bytes: {magic:?}"
        );
    }
}

/// Reads a v4 native `DcMixed` state journal using [`ctb_formats_dcstring::DcDocumentNavigator`]
/// without buffering file bodies. Member metadata is retained for projection.
pub fn read_v4_journal_snapshot(
    file: &mut File,
    journal_path: &Path,
    noatime_used: bool,
    policy: &ctb_formats_dcstring::DcProjectionPolicy,
) -> Result<JournalSnapshot> {
    let mut nav_file = file.try_clone().with_context(|| {
        format!("Failed to clone file handle for {}", journal_path.display())
    })?;
    nav_file.seek(SeekFrom::Start(0))?;
    let mut magic = [0_u8; 8];
    nav_file.read_exact(&mut magic)?;
    let is_archive = &magic == ARCHIVE_MAGIC_V3
        || &magic == ARCHIVE_MAGIC_V2
        || &magic == ARCHIVE_MAGIC_V1;

    let scanned =
        JournalReader::read(nav_file, scanner::ReadMode::Recover, policy)
            .with_context(|| {
                format!("Invalid DcMixed journal in {}", journal_path.display())
            })?;
    let origin_platform =
        if let Ok(platform) = u8::try_from(scanned.session.origin_platform) {
            platform
        } else {
            anyhow::ensure!(
                !policy.is_strict(),
                "Invalid origin platform code in session header"
            );
            current_platform()
        };
    let mut committed_entities = HashMap::new();
    let mut warnings = scanned.warnings;
    for member in scanned.members {
        if !is_archive && member.payload.is_some() {
            let msg = format!(
                "Journal snapshot for {:?} contains unexpected embedded file body",
                member.entity.identity.relative_path
            );
            warn_fmt!("{msg}");
            warnings.push(JournalWarningRecord {
                code: "unexpected-journal-file-body".into(),
                message: msg,
                timestamp_sec: 0,
            });
        }
        let mut entity = member.entity;
        if is_archive {
            entity.strip_stream_bodies();
        } else {
            warn_unexpected_stream_bodies(&entity, &mut warnings);
        }
        let path_key = match entity.identity.path_bytes() {
            Some(bytes) => bytes.to_vec(),
            None => Vec::new(),
        };
        if let Some(source_rel) = entity.metadata.source_relative_path() {
            let source_bytes = source_rel.as_os_str().as_encoded_bytes();
            if source_bytes != path_key.as_slice() {
                committed_entities.remove(source_bytes);
            }
        }
        committed_entities.insert(path_key, entity);
    }
    Ok(JournalSnapshot {
        sources: scanned.session.sources,
        destination: scanned.session.destination,
        origin_platform,
        committed_entities,
        is_completed: scanned.completed,
        last_batch_id: scanned.sequence,
        valid_length: scanned.valid_length,
        noatime_used,
        environment: scanned.session.environment,
        errors: scanned.errors,
        warnings,
        applied_directories: HashMap::new(),
        move_sources: HashMap::new(),
    })
}

fn attach_legacy_session_environment(
    entity: &mut FileEntity,
    env: &Arc<EnvDescription>,
) {
    if entity.metadata.environment.is_none()
        || entity
            .metadata
            .environment
            .as_ref()
            .is_some_and(|existing| existing == env)
    {
        entity.metadata.environment = Some(Arc::clone(env));
    }
    for stream in &mut entity.streams {
        attach_legacy_session_environment(&mut stream.entity, env);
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
    fn test_journal_entity_format_and_checksum_resilience() {
        use crate::journal::{StateJournal, read_journal_snapshot};
        use ctb_io::file::entity::{FileEntity, FileEntityKind};
        use ctb_io::file::identity::{FileIdentity, FileOrigin};
        use ctb_io::file::metadata::{FileMetadata, FileTimestamps};
        use std::io::Write;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&dest).expect("create dest");

        let mut writer =
            StateJournal::create_new(temp.path(), &[src.clone()], &dest)
                .expect("create journal");

        let read_time_expected = std::time::SystemTime::UNIX_EPOCH
            .checked_add(std::time::Duration::from_secs(1_700_000_000))
            .expect("valid timestamp");

        let mut file_entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("hello.txt")),
                enclosing_path: Some(src.clone()),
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
                    atime_nsec: 100,
                    mtime_sec: 1_700_000_001,
                    mtime_nsec: 200,
                    ctime_sec: 1_700_000_002,
                    ctime_nsec: 300,
                    birthtime_sec: None,
                    birthtime_nsec: None,
                    resolution_nsec: None,
                }),
                flags: Some(Vec::new()),
                platform_raw_flags: None,
                read_time: Some(read_time_expected),
                filesystem_type: None,
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size: 42,
                sha256: [0xAB; 32],
                is_sparse: false,
                extents: Vec::new(),
            },
            streams: Vec::new(),
        };

        let link_entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("link.txt")),
                enclosing_path: None,
                nlink: 2,
                hardlink_group: Some(Natural::from(12345_u64)),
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
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Hardlink {
                target_relative_path: LinkPath::from_bytes(
                    b"hello.txt",
                    cfg!(windows),
                ),
            },
            streams: Vec::new(),
        };

        if let Some(ref mut ts) = file_entity.metadata.timestamps {
            ts.birthtime_sec = Some(-123);
            ts.birthtime_nsec = Some(if cfg!(windows) {
                987_654_300
            } else {
                987_654_321
            });
        }
        file_entity.metadata.native =
            Some(ctb_io::file::metadata::NativeMetadata {
                source_os: ctb_io::file::OsFamily::Darwin,
                values: std::collections::BTreeMap::from([
                    (
                        "opaque".to_owned(),
                        ctb_io::file::metadata::NativeMetadataValue::Bytes(
                            vec![0, 255, 128],
                        ),
                    ),
                    (
                        "unsigned".to_owned(),
                        ctb_io::file::metadata::NativeMetadataValue::Unsigned(
                            u64::MAX,
                        ),
                    ),
                    (
                        "signed".to_owned(),
                        ctb_io::file::metadata::NativeMetadataValue::Signed(
                            i64::MIN,
                        ),
                    ),
                ]),
            });
        file_entity.metadata.platform_raw_flags =
            Some(ctb_io::file::PlatformRawFlags::from_raw(u64::MAX));
        if let FileEntityKind::Regular { extents, .. } = &mut file_entity.kind {
            extents.push(ctb_io::file::Extent::Data {
                offset: 0,
                length: 42,
            });
        }
        let mut stream_entity = file_entity.clone();
        stream_entity.streams.clear();
        file_entity.streams.push(ctb_io::file::AttachedStream {
            name: Some(ctb_io::file::StreamName::from_bytes(b"user.raw\xff")),
            kind: ctb_io::file::StreamKind::SecurityLabel,
            entity: Box::new(stream_entity),
            data: Some(vec![0, 255, 128]),
            payload: None,
        });
        let mut wide_stream = file_entity.streams[0].clone();
        wide_stream.name =
            Some(ctb_io::file::StreamName::from_windows_utf16(&[
                0x003a, 0xd800, 0x0061,
            ]));
        file_entity.streams.push(wide_stream);
        for name in [
            ctb_io::file::StreamName::from_bytes(b"user.binary\xff"),
            ctb_io::file::StreamName::from_windows_utf16(&[
                0x003a, 0xd800, 0x0061,
            ]),
        ] {
            file_entity.streams.push(
                ctb_io::file::AttachedStream::from_data(
                    Some(name),
                    ctb_io::file::StreamKind::NtfsAlternateDataStream,
                    vec![0, 255, 128],
                )
                .unwrap(),
            );
        }
        file_entity.streams.push(
            ctb_io::file::AttachedStream::from_data(
                None,
                ctb_io::file::StreamKind::MacOsResourceFork,
                vec![1, 2, 3, 4],
            )
            .unwrap(),
        );
        file_entity.metadata.environment = writer.environment.clone();
        for stream in &mut file_entity.streams {
            stream.entity.metadata.environment = writer.environment.clone();
        }
        writer.record_entity(&file_entity);
        writer.record_entity(&link_entity);
        writer.commit_batch().expect("commit batch");

        let snap = read_journal_snapshot(writer.journal_path())
            .expect("read snapshot");
        assert_eq!(snap.committed_entities.len(), 2);
        assert!(snap.is_committed(b"hello.txt"));
        assert!(snap.is_committed(b"link.txt"));

        let read_file = snap
            .committed_entities
            .get(b"hello.txt".as_slice())
            .expect("get hello.txt");
        let mut expected_file = file_entity.clone();
        expected_file.strip_stream_bodies();
        assert_eq!(read_file, &expected_file);
        for stream in &read_file.streams {
            assert_eq!(stream.data, None);
        }
        assert_eq!(read_file.identity.enclosing_path, Some(src.clone()));
        assert_eq!(read_file.metadata.read_time, Some(read_time_expected));
        if let FileEntityKind::Regular { size, sha256, .. } = &read_file.kind {
            assert_eq!(*size, 42);
            assert_eq!(*sha256, [0xAB; 32]);
        } else {
            panic!("Expected regular file kind");
        }

        let read_link = snap
            .committed_entities
            .get(b"link.txt".as_slice())
            .expect("get link.txt");
        if let FileEntityKind::Hardlink {
            target_relative_path,
        } = &read_link.kind
        {
            assert_eq!(target_relative_path, b"hello.txt");
        } else {
            panic!("Expected hardlink kind");
        }

        // Test corruption resilience: Append corrupted bytes (bad checksum)
        {
            let mut file = std::fs::OpenOptions::new()
                .append(true)
                .open(writer.journal_path())
                .expect("open for append");
            // TAG_ENTITY (2) + len (10) + checksum (0) + 10 junk bytes
            file.write_all(&[2, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
                .expect("write junk");
            file.write_all(b"badpayload").expect("write junk payload");
        }

        let malformed_journal =
            fs::read(writer.journal_path()).expect("read malformed journal");
        for policy in [
            ctb_formats_dcstring::DcProjectionPolicy::strict(),
            ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
        ] {
            let error = read_journal_snapshot_with_policy(
                writer.journal_path(),
                &policy,
            )
            .expect_err(
                "Malformed closed records must not be silently discarded",
            );
            assert!(
                format!("{error:#}").contains("Unsupported journal record")
            );
        }
        assert_eq!(
            fs::read(writer.journal_path()).expect("reread journal"),
            malformed_journal
        );
    }

    #[crate::ctb_test]
    fn test_journal_pre_epoch_read_time_rejected() {
        use crate::journal::StateJournal;
        use ctb_io::file::entity::{FileEntity, FileEntityKind};
        use ctb_io::file::identity::{FileIdentity, FileOrigin};
        use ctb_io::file::metadata::{FileMetadata, FileTimestamps};

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        std::fs::create_dir_all(&src).expect("create src");
        std::fs::create_dir_all(&dest).expect("create dest");

        let mut writer =
            StateJournal::create_new(temp.path(), &[src.clone()], &dest)
                .expect("create journal");

        let pre_epoch_time = std::time::SystemTime::UNIX_EPOCH
            .checked_sub(std::time::Duration::from_secs(10))
            .expect("valid pre-epoch time");

        let file_entity = FileEntity {
            identity: FileIdentity {
                origin: FileOrigin::Synthetic,
                relative_path: Some(PathBuf::from("pre_epoch.txt")),
                enclosing_path: Some(src),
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
                read_time: Some(pre_epoch_time),
                filesystem_type: None,
                environment: None,
                apple: None,
                warnings: Vec::new(),
                errors: Vec::new(),
            },
            kind: FileEntityKind::Regular {
                size: 0,
                sha256: [0; 32],
                is_sparse: false,
                extents: Vec::new(),
            },
            streams: Vec::new(),
        };

        writer.record_entity(&file_entity);
        assert!(writer.commit_batch().is_err());
    }


    /// Verifies authentic multi-revision journal test fixtures:
    /// - Revision 1 (CTBMETA1): Commit `d90071e25` (last buildable commit before CTBMETA2 in 8a1f3786d)
    /// - Revision 2 (CTBMETA2): Commit `02070a495` (last buildable commit before CTBMETA3 in 14737998c)
    /// - Revision 3 (CTBMETA3): Commit `14737998c` (last buildable commit before DcMixed in a48081c47)
    /// - Revision 4 (DcMixed): Commit `HEAD` / `main` (CTBCSCJ\x04 with DcMM)
    #[crate::ctb_test]
    fn test_all_journal_revision_fixtures() -> Result<()> {
        let fixtures_dir = ctb_utilities::manifest_fixture_path(
            env!("CARGO_MANIFEST_DIR"),
            "fixtures/journals",
        );

        let s1 = read_journal_snapshot(
            &fixtures_dir.join("v1_ctbmeta1-20261011.cscjournal"),
        )
        .context("Failed to read revision 1 fixture")?;
        let s2 = read_journal_snapshot(
            &fixtures_dir.join("v2_ctbmeta2-20261011.cscjournal"),
        )
        .context("Failed to read revision 2 fixture")?;
        let v3_fixture = fixtures_dir.join("v3_ctbmeta3-20261011.cscjournal");
        let strict_error = read_journal_snapshot(&v3_fixture).expect_err(
            "Historical untyped path literals must be rejected strictly",
        );
        assert!(
            format!("{strict_error:#}")
                .contains("missing Dc 262..263 type header")
        );
        let s3 = read_journal_snapshot_with_policy(
            &v3_fixture,
            &ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
        ).context("Failed to recover revision 3 fixture with explicit forgiving policy")?;
        let v4_fixture = fixtures_dir.join("v4_dcmixed-20261011.cscjournal");
        assert!(
            read_journal_snapshot(&v4_fixture).is_err(),
            "Development-era malformed closed records must be rejected in strict mode"
        );
        let s4 = read_journal_snapshot_with_policy(
            &v4_fixture,
            &ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
        )?;

        // Verify snapshots across all four format revisions
        for (rev_name, snap) in [
            ("v1_ctbmeta1", &s1),
            ("v2_ctbmeta2", &s2),
            ("v3_ctbmeta3", &s3),
            ("v4_dcmixed", &s4),
        ] {
            assert!(snap.is_completed, "{rev_name} must be completed");
            assert!(
                !snap.committed_entities.is_empty(),
                "{rev_name} must have entities"
            );
            assert!(
                snap.committed_entities
                    .contains_key(b"src/fixture_info.txt".as_slice())
                    || snap
                        .committed_entities
                        .contains_key(b"src\\fixture_info.txt".as_slice())
                    || snap
                        .committed_entities
                        .contains_key(b"src/main.rs".as_slice())
                    || snap
                        .committed_entities
                        .contains_key(b"src\\main.rs".as_slice()),
                "{rev_name} must contain payload files"
            );
        }

        assert!(
            s4.environment.is_some(),
            "v4_dcmixed must record environment"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_revision_rejects_retired_dcmm_types() -> Result<()> {
        use ctb_formats_dcstring::dc_mixed::{
            DC_203_BYTES, LEGACY_TYPE_LEGACY_SHA256, LEGACY_TYPE_LEGACY_TEXT,
            TYPE_LEGACY_SHA256, TYPE_LEGACY_TEXT, dcmstring_to_dcmm2,
        };

        let temp = tempdir()?;
        let path = temp.path().join("retired.cscjournal");
        let v3_header = DcMstring::new().into_bytes();
        let (v2_header, _) = dcmstring_to_dcmm2(&DcMstring::new())?;
        for (journal_magic, dcmm_header, retired_types, sha_type) in [
            (
                JOURNAL_MAGIC_V6,
                v3_header.as_slice(),
                [TYPE_LEGACY_TEXT, TYPE_LEGACY_SHA256],
                TYPE_LEGACY_SHA256,
            ),
            (
                JOURNAL_MAGIC_V5,
                v2_header.as_slice(),
                [LEGACY_TYPE_LEGACY_TEXT, LEGACY_TYPE_LEGACY_SHA256],
                LEGACY_TYPE_LEGACY_SHA256,
            ),
        ] {
            for type_byte in retired_types {
                let mut payload = dcmm_header.to_vec();
                payload.extend_from_slice(&DC_203_BYTES);
                payload.push(type_byte);
                let expected_offset = payload.len().saturating_sub(1);
                payload.extend_from_slice(&0u128.to_be_bytes());
                if type_byte == sha_type {
                    payload
                        .extend_from_slice(&ctb_formats_checksum::sha256(b""));
                }
                let mut bytes = journal_magic.to_vec();
                bytes.extend_from_slice(&payload);
                fs::write(&path, &bytes)?;
                for error in [
                    read_journal_snapshot(&path).err().context(
                        "Retired types must not be recovered as a truncated journal",
                    )?,
                    convert_cscjournal_to_dcmstring(&bytes)
                        .err()
                        .context("Retired types must not be converted")?,
                ] {
                    let cause = error
                        .downcast_ref::<ctb_formats_dcstring::DcMixedError>()
                        .context("Missing DcMixed error")?;
                    assert_eq!(
                        cause,
                        &ctb_formats_dcstring::DcMixedError::UnsupportedLegacyType {
                            offset: expected_offset,
                            type_byte,
                        },
                    );
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_journal_conversion_all_revisions_to_bytes_and_dcmstring()
    -> Result<()> {
        let fixtures_dir = ctb_utilities::manifest_fixture_path(
            env!("CARGO_MANIFEST_DIR"),
            "fixtures/journals",
        );

        let temp = tempfile::tempdir()?;

        // Test converting legacy revisions 1..=3 to current bytes and validating snapshot parity
        for (rev_name, filename, policy) in [
            (
                "v1_ctbmeta1",
                "v1_ctbmeta1-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::strict(),
            ),
            (
                "v2_ctbmeta2",
                "v2_ctbmeta2-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::strict(),
            ),
            (
                "v3_ctbmeta3",
                "v3_ctbmeta3-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
            ),
        ] {
            let legacy_path = fixtures_dir.join(filename);
            let legacy_bytes = fs::read(&legacy_path)?;
            let orig_snap = read_journal_snapshot_with_policy(
                &legacy_path,
                &policy,
            )
            .with_context(|| {
                format!("Failed to read {rev_name} fixture before conversion")
            })?;

            let converted_bytes = convert_cscjournal_to_bytes_with_policy(
                &legacy_bytes,
                &policy,
            )?;
            assert!(
                converted_bytes.starts_with(JOURNAL_MAGIC),
                "{rev_name} converted bytes must start with JOURNAL_MAGIC"
            );

            let converted_path =
                temp.path().join(format!("{rev_name}_converted.cscjournal"));
            fs::write(&converted_path, &converted_bytes)?;

            let converted_snap = read_journal_snapshot(&converted_path)?;
            assert_eq!(
                converted_snap.is_completed, orig_snap.is_completed,
                "{rev_name}: completed status must match"
            );
            assert_eq!(
                converted_snap.committed_entities.len(),
                orig_snap.committed_entities.len(),
                "{rev_name}: entity count must match"
            );
            assert_eq!(
                converted_snap.origin_platform, orig_snap.origin_platform,
                "{rev_name}: origin platform must match"
            );
            assert_eq!(
                converted_snap.destination, orig_snap.destination,
                "{rev_name}: destination must match"
            );
            for key in orig_snap.committed_entities.keys() {
                assert!(
                    converted_snap.committed_entities.contains_key(key),
                    "{rev_name}: converted journal must retain entity {key:?}"
                );
            }
        }

        // Test converting all 4 revisions directly to DcMstring
        for (filename, policy) in [
            (
                "v1_ctbmeta1-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::strict(),
            ),
            (
                "v2_ctbmeta2-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::strict(),
            ),
            (
                "v3_ctbmeta3-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
            ),
            (
                "v4_dcmixed-20261011.cscjournal",
                ctb_formats_dcstring::DcProjectionPolicy::forgiving(),
            ),
        ] {
            let bytes = fs::read(fixtures_dir.join(filename))?;
            let (doc, log) =
                convert_cscjournal_to_dcmstring_with_policy(&bytes, &policy)?;
            assert!(
                doc.len() > ctb_formats_dcstring::DCMM_HEADER_LEN,
                "{filename}: DcMstring document must have payload beyond 21-byte header"
            );
            assert!(
                !log.has_errors(),
                "{filename}: conversion should not log errors"
            );
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_copy_journal_strips_attached_stream_bodies() -> Result<()> {
        let temp = tempdir()?;
        let journal_path = temp.path().join("copy.cscjournal");
        let desc_path = temp.path().join("copy.cscdesc");
        let source = temp.path().join("source.bin");
        let destination = temp.path().join("dest.bin");

        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            std::slice::from_ref(&source),
            &destination,
        )?;

        let mut entity = FileEntity::from_vec(b"primary content".to_vec());
        entity.identity.relative_path = Some("source.bin".into());

        let stream_payload =
            b"large stream payload that should not be in journal".to_vec();
        let expected_size = u64::try_from(stream_payload.len())?;
        let expected_hash = ctb_formats_checksum::sha256(&stream_payload);

        let stream = AttachedStream::from_data(
            Some(StreamName::from_str("user.test_stream")),
            StreamKind::ExtendedAttribute,
            stream_payload.clone(),
        )?;
        entity.streams.push(stream);

        journal.record_entity(&entity);
        journal.commit_batch()?;

        // Verify on-disk .cscjournal does not contain the stream body bytes
        let journal_bytes = fs::read(&journal_path)?;
        assert!(
            !journal_bytes
                .windows(stream_payload.len())
                .any(|w| w == stream_payload.as_slice()),
            "Copy mode .cscjournal must not contain stream payload bodies"
        );

        // Verify reading snapshot restores metadata and digests but stream.data is None
        let snapshot = read_journal_snapshot(&journal_path)?;
        let recorded = snapshot
            .committed_entities
            .values()
            .next()
            .context("Missing committed entity")?;
        assert_eq!(recorded.streams.len(), 1);
        assert_eq!(
            recorded.streams[0].name,
            Some(StreamName::from_str("user.test_stream"))
        );
        assert_eq!(recorded.streams[0].kind, StreamKind::ExtendedAttribute);
        assert_eq!(
            recorded.streams[0].data, None,
            "Stream data must be stripped in journal snapshot"
        );

        // Metadata and checksums are preserved on stream.entity
        if let FileEntityKind::Regular { size, sha256, .. } =
            &recorded.streams[0].entity.kind
        {
            assert_eq!(*size, expected_size);
            assert_eq!(*sha256, expected_hash);
        } else {
            panic!("Expected regular stream entity kind");
        }

        Ok(())
    }


    #[crate::ctb_test]
    fn test_copy_journal_warns_on_unexpected_stream_body() -> Result<()> {
        let temp_dir = tempfile::tempdir()?;
        let journal_path = temp_dir.path().join("warn_test.cscjournal");
        let desc_path = temp_dir.path().join("warn_test.cscdesc");
        let source = temp_dir.path().join("source");
        let destination = temp_dir.path().join("destination");

        let mut journal = StateJournal::create_at_path(
            &journal_path,
            &desc_path,
            std::slice::from_ref(&source),
            &destination,
        )?;

        // Manually inject an entity that retains an in-memory stream body into the record queue
        let mut entity = FileEntity::from_vec(b"hello".to_vec());
        entity.identity.relative_path = Some("file_with_stream.txt".into());
        let mut stream = AttachedStream::from_data(
            Some(StreamName::from_str("user.stream")),
            StreamKind::ExtendedAttribute,
            b"embedded_stream_body".to_vec(),
        )?;
        stream.entity.streams.push(AttachedStream::from_data(
            Some(StreamName::from_str("user.nested")),
            StreamKind::ExtendedAttribute,
            b"nested_stream_body".to_vec(),
        )?);
        entity.streams.push(stream);

        // Bypass copy-mode stripping to exercise both primary and stream bodies.
        let mut payload =
            ctb_io::file::MemoryPayloadSource::new(b"hello".to_vec())?;
        journal.writer.write_entity(&entity, Some(&mut payload))?;
        StateJournal::sync_output(journal.writer.output_mut())?;

        // Reading snapshot must emit and record a warning for the unexpected stream body
        let snapshot = read_journal_snapshot(&journal_path)?;
        assert!(
            snapshot
                .warnings
                .iter()
                .any(|w| w.code == "unexpected-journal-stream-body"),
            "Expected unexpected-journal-stream-body warning in copy journal snapshot"
        );
        assert_eq!(
            snapshot
                .warnings
                .iter()
                .filter(
                    |warning| warning.code == "unexpected-journal-stream-body"
                )
                .count(),
            2
        );
        assert_eq!(snapshot.warnings.iter().filter(|warning| warning.code == "unexpected-journal-file-body").count(), 1);
        let direct = read_v4_journal_snapshot(
            &mut File::open(&journal_path)?,
            &journal_path,
            false,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
        )?;
        assert_eq!(direct.warnings, snapshot.warnings);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_csc_exporters_reject_ambiguous_literal_dc203_framing() -> Result<()>
    {
        for cp in ['\u{0000}', '\u{0001}', '\u{0002}', '\u{0003}', '\u{0004}'] {
            let mut mst = DcMstring::new();
            mst.push_char(ctb_formats_dcstring::DcChar::from_short(203));
            mst.push_char(cp);
            for _ in 0..32 {
                mst.push_char('\0');
            }
            // CscJournal6 / CscArchive3 (DcMixed3) round-trip losslessly.
            let (j6, _) = dcmstring_to_cscjournal(&mst)?;
            let (j6_back, _) = convert_cscjournal_to_dcmstring_with_options(
                &j6,
                &ctb_formats_dcstring::DcProjectionPolicy::strict(),
                false,
            )?;
            assert_eq!(j6_back.to_dc_string()?, mst.to_dc_string()?);

            let (a3, _) = dcmstring_to_cscarchive(&mst)?;
            let (a3_back, _) = convert_cscarchive3_to_dcmstring_with_policy(
                &a3,
                &ctb_formats_dcstring::DcProjectionPolicy::strict(),
            )?;
            assert_eq!(a3_back.to_dc_string()?, mst.to_dc_string()?);

            // Legacy CscJournal5 / CscArchive1 / CscArchive2 MUST reject.
            assert!(dcmstring_to_cscjournal5(&mst).is_err());
            assert!(dcmstring_to_cscarchive1(&mst).is_err());
            assert!(dcmstring_to_cscarchive2(&mst).is_err());
        }
        Ok(())
    }
}
