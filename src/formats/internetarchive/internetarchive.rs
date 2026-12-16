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

//! Internet Archive file format, item metadata, and checksum parsing utilities.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

pub mod cli;

use anyhow::{Context, Result, anyhow, bail};
use md5::{Digest as _, Md5};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use xml::reader::{EventReader, XmlEvent};

mod manifest_and_hashing;
mod range_http;

pub(crate) use manifest_and_hashing::*;
pub(crate) use range_http::*;

const PART_FILE_SUFFIX: &str = ".part";
const FILES_XML_SUFFIX: &str = "_files.xml";
const META_XML_SUFFIX: &str = "_meta.xml";
const META_SQLITE_SUFFIX: &str = "_meta.sqlite";
const ARCHIVE_TORRENT_SUFFIX: &str = "_archive.torrent";
const KNOWN_IDENTIFIER_SUFFIXES: [&str; 4] = [
    FILES_XML_SUFFIX,
    META_XML_SUFFIX,
    META_SQLITE_SUFFIX,
    ARCHIVE_TORRENT_SUFFIX,
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct ArchiveTarget {
    identifier: String,
    archive_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ManifestEntry {
    name: String,
    source: Option<String>,
    md5: Option<String>,
    sha1: Option<String>,
    size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FilesManifest {
    identifier: String,
    entries: BTreeMap<String, ManifestEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MetadataResponse {
    #[serde(default)]
    files: Vec<MetadataFile>,

    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MetadataFile {
    name: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    md5: Option<String>,
    #[serde(default)]
    sha1: Option<String>,
    #[serde(default)]
    size: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct VerificationMismatch {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_sha1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    actual_sha1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_md5: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    actual_md5: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expected_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    actual_size: Option<u64>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct VerificationResult {
    valid: bool,
    identifier: String,
    checked_files: Vec<String>,
    missing_files: Vec<String>,
    mismatched_files: Vec<VerificationMismatch>,
    unexpected_files: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct DownloadResult {
    identifier: String,
    output_directory: String,
    downloaded_files: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct DownloadHereResult {
    identifier: String,
    output_path: String,
}

trait ArchiveClient {
    fn fetch_metadata(&self, identifier: &str) -> Result<MetadataResponse>;
    fn fetch_files_xml_bytes(&self, identifier: &str) -> Result<Vec<u8>>;
    fn fetch_meta_xml_bytes(&self, identifier: &str) -> Result<Vec<u8>>;
    fn fetch_download_bytes(
        &self,
        identifier: &str,
        file_name: &str,
    ) -> Result<Vec<u8>>;
    fn download_file(
        &self,
        identifier: &str,
        file_name: &str,
        destination: &Path,
        expected_size: Option<u64>,
        file_progress: Option<&FileItemProgress>,
    ) -> Result<u64> {
        let bytes = self.fetch_download_bytes(identifier, file_name)?;
        let len_u64 = u64::try_from(bytes.len()).map_err(|e| {
            anyhow!("Failed to convert byte length to u64: {e}")
        })?;
        if let Some(expected) = expected_size {
            anyhow::ensure!(
                len_u64 == expected,
                "Downloaded size {len_u64} did not match expected size {expected} for {file_name}"
            );
        }
        if let Some(fp) = file_progress {
            fp.set_total_bytes(len_u64);
            fp.set_bytes_done(len_u64);
        }
        // Reason for fallback: If destination has no parent path (bare filename), stage .part file in current directory.
        let parent = destination.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create parent directory {}", parent.display())
        })?;
        let part_path = part_path_for_destination(destination);
        let mut part_file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(&part_path)
            .with_context(|| {
                format!(
                    "Failed to open partial download file {}",
                    part_path.display()
                )
            })?;
        let existing_len = part_file
            .metadata()
            .with_context(|| {
                format!("Failed to read metadata for {}", part_path.display())
            })?
            .len();
        let existing_usize = usize::try_from(existing_len).ok();
        let can_append = existing_usize.is_some_and(|existing| {
            existing <= bytes.len()
                && bytes.get(..existing).is_some_and(|prefix| {
                    let mut current = vec![0_u8; existing];
                    part_file
                        .read_exact(&mut current)
                        .is_ok_and(|()| current.as_slice() == prefix)
                })
        });
        if let Some(existing) = existing_usize.filter(|_| can_append) {
            part_file.seek(SeekFrom::End(0)).with_context(|| {
                format!("Failed to seek to end of {}", part_path.display())
            })?;
            if let Some(tail) = bytes.get(existing..) {
                part_file.write_all(tail).with_context(|| {
                    format!("Failed to append to {}", part_path.display())
                })?;
            }
        } else {
            part_file.set_len(0).with_context(|| {
                format!("Failed to truncate {}", part_path.display())
            })?;
            part_file.seek(SeekFrom::Start(0)).with_context(|| {
                format!("Failed to seek to start of {}", part_path.display())
            })?;
            part_file.write_all(&bytes).with_context(|| {
                format!("Failed to write {}", part_path.display())
            })?;
        }
        part_file.sync_all().with_context(|| {
            format!("Failed to sync {}", part_path.display())
        })?;
        drop(part_file);
        commit_atomic_file(&part_path, destination)?;
        Ok(len_u64)
    }
}

struct LiveArchiveClient;

impl ArchiveClient for LiveArchiveClient {
    fn fetch_metadata(&self, identifier: &str) -> Result<MetadataResponse> {
        fetch_live_metadata(identifier)
    }

    fn fetch_files_xml_bytes(&self, identifier: &str) -> Result<Vec<u8>> {
        fetch_live_files_xml_bytes(identifier)
    }

    fn fetch_meta_xml_bytes(&self, identifier: &str) -> Result<Vec<u8>> {
        fetch_live_meta_xml_bytes(identifier)
    }

    fn fetch_download_bytes(
        &self,
        identifier: &str,
        file_name: &str,
    ) -> Result<Vec<u8>> {
        fetch_download_bytes(identifier, file_name)
    }

    fn download_file(
        &self,
        identifier: &str,
        file_name: &str,
        destination: &Path,
        expected_size: Option<u64>,
        file_progress: Option<&FileItemProgress>,
    ) -> Result<u64> {
        download_live_file_chunked_range(
            identifier,
            file_name,
            destination,
            expected_size,
            file_progress,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct VerificationOptions {
    files_xml_live_sha1: Option<String>,
}

pub fn guess_identifier_from_path(path: &Path) -> Option<String> {
    guess_identifer_from_path(path)
}

/// Look for `ident_files.xml`, `ident_meta.xml`, `ident_archive.torrent`,
/// and/or `ident_meta.sqlite`; fall back to a plausible identifier-shaped
/// directory name; otherwise return `None`.
pub fn guess_identifer_from_path(path: &Path) -> Option<String> {
    if let Some(file_name) = path.file_name().and_then(std::ffi::OsStr::to_str)
    {
        if let Some(identifier) = identifier_from_metadata_name(file_name) {
            return Some(identifier);
        }
    }

    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if let Some(identifier) =
                    name.to_str().and_then(identifier_from_metadata_name)
                {
                    return Some(identifier);
                }
            }
        }
    }

    if let Some(parent_name) = path
        .parent()
        .and_then(Path::file_name)
        .and_then(std::ffi::OsStr::to_str)
        .filter(|name| is_probable_identifier(name))
    {
        return Some(parent_name.to_string());
    }

    path.file_name()
        .and_then(std::ffi::OsStr::to_str)
        .filter(|name| is_probable_identifier(name))
        .map(std::string::ToString::to_string)
}

/// If `check_live` is true, fetch the live files XML and verify the local item
/// against that manifest instead of a local `*_files.xml`.
/// If `original` is true, only verify files with source="original".
pub fn verify(
    item_path: &Path,
    identifier: Option<&str>,
    check_live: bool,
    original: bool,
) -> Result<Vec<u8>> {
    let root = normalize_item_root(item_path);
    let identifier = resolve_identifier(item_path, identifier)?;
    let (manifest, files_xml_live_sha1) = if check_live {
        let live_files_xml_bytes = fetch_live_files_xml_bytes(&identifier)?;
        let manifest =
            parse_files_manifest(&identifier, &live_files_xml_bytes)?;
        let sha1 = Some(sha1_hex_for_bytes(&live_files_xml_bytes));
        (manifest, sha1)
    } else {
        let manifest = load_local_files_manifest(&root, &identifier)?;
        (manifest, None)
    };
    let selected_files = if original {
        Some(
            manifest
                .entries
                .values()
                .filter(|entry| entry.source.as_deref() == Some("original"))
                .map(|entry| entry.name.clone())
                .collect::<BTreeSet<_>>(),
        )
    } else {
        None
    };
    let verification = verify_against_manifest(
        &root,
        &identifier,
        &manifest,
        selected_files.as_ref(),
        true,
        &VerificationOptions {
            files_xml_live_sha1,
        },
        None,
    )?;
    pretty_json_bytes(&verification)
}

pub fn iasha1(
    target: &str,
    identifier: Option<&str>,
    check_live: bool,
) -> Result<Vec<u8>> {
    let resolved_target = resolve_hash_target(target, identifier)?;
    let manifest = if check_live {
        fetch_live_files_manifest(&resolved_target.identifier)?
    } else {
        load_manifest_for_hash_target(&resolved_target)?
    };
    let sha1 =
        sha1_for_manifest_entry(&resolved_target, &manifest, check_live)?;
    let mut output = sha1.into_bytes();
    output.push(b'\n');
    Ok(output)
}

pub fn iamd5(
    target: &str,
    identifier: Option<&str>,
    check_live: bool,
) -> Result<Vec<u8>> {
    let resolved_target = resolve_hash_target(target, identifier)?;
    let manifest = if check_live {
        fetch_live_files_manifest(&resolved_target.identifier)?
    } else {
        load_manifest_for_hash_target(&resolved_target)?
    };
    let md5 = md5_for_manifest_entry(&resolved_target, &manifest, check_live)?;
    let mut output = md5.into_bytes();
    output.push(b'\n');
    Ok(output)
}

pub fn contains(target: &str, desired_file: &str) -> Result<Vec<u8>> {
    contains_with_client(&LiveArchiveClient, target, desired_file)
}

pub fn listplain(target: &str) -> Result<Vec<u8>> {
    listplain_with_client(&LiveArchiveClient, target)
}

pub fn metadata(target: &str) -> Result<Vec<u8>> {
    metadata_with_client(&LiveArchiveClient, target)
}

pub fn filesxml(target: &str) -> Result<Vec<u8>> {
    filesxml_with_client(&LiveArchiveClient, target)
}

pub fn metaxml(target: &str) -> Result<Vec<u8>> {
    metaxml_with_client(&LiveArchiveClient, target)
}

pub fn download(
    target: &str,
    output_dir: Option<&Path>,
    original: bool,
    progress: Progress,
) -> Result<Vec<u8>> {
    download_with_client(
        &LiveArchiveClient,
        target,
        output_dir,
        original,
        progress,
    )
}

pub fn download_as_stream(target: &str) -> Result<Vec<u8>> {
    download_as_stream_with_client(&LiveArchiveClient, target)
}

pub fn download_here(
    target: &str,
    output_dir: Option<&Path>,
    progress: Progress,
) -> Result<Vec<u8>> {
    download_here_with_client(&LiveArchiveClient, target, output_dir, progress)
}

fn resolve_download_file_specs(
    client: &dyn ArchiveClient,
    archive_target: &ArchiveTarget,
    original: bool,
    manifest: Option<&FilesManifest>,
) -> Result<Vec<(String, Option<u64>)>> {
    if original {
        let metadata_files =
            client.fetch_metadata(&archive_target.identifier)?.files;
        let original_files: Vec<(String, Option<u64>)> = metadata_files
            .into_iter()
            .filter(|file| file.source.as_deref() == Some("original"))
            .map(|file| {
                let size =
                    file.size.as_deref().and_then(|s| s.parse().ok()).or_else(
                        || {
                            manifest
                                .and_then(|m| m.entries.get(&file.name))
                                .and_then(|e| e.size)
                        },
                    );
                (file.name, size)
            })
            .collect();
        if let Some(file_name) = &archive_target.archive_path {
            Ok(original_files
                .into_iter()
                .filter(|(name, _)| name == file_name)
                .collect())
        } else {
            Ok(original_files)
        }
    } else if let Some(file_name) = &archive_target.archive_path {
        let known_size = manifest
            .and_then(|m| m.entries.get(file_name))
            .and_then(|e| e.size);
        Ok(vec![(file_name.clone(), known_size)])
    } else {
        Ok(client
            .fetch_metadata(&archive_target.identifier)?
            .files
            .into_iter()
            .map(|file| {
                let size =
                    file.size.as_deref().and_then(|s| s.parse().ok()).or_else(
                        || {
                            manifest
                                .and_then(|m| m.entries.get(&file.name))
                                .and_then(|e| e.size)
                        },
                    );
                (file.name, size)
            })
            .collect())
    }
}

fn start_download_batch(
    progress: &Progress,
    identifier: &str,
    file_specs: &[(String, Option<u64>)],
) -> Result<FileBatchProgress> {
    let total_files_u64 = u64::try_from(file_specs.len())
        .map_err(|e| anyhow!("Failed to convert file count to u64: {e}"))?;
    let initial_known_bytes: u64 = file_specs
        .iter()
        .filter_map(|(_, sz)| *sz)
        .fold(0_u64, u64::saturating_add);
    let any_known_size = file_specs.iter().any(|(_, sz)| sz.is_some());
    Ok(progress.start_file_batch(
        &format!("Overall ({identifier})"),
        Some(total_files_u64),
        any_known_size.then_some(initial_known_bytes),
    ))
}

fn download_with_client(
    client: &dyn ArchiveClient,
    target: &str,
    output_dir: Option<&Path>,
    original: bool,
    progress: Progress,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let base_output_dir = resolve_output_dir(output_dir)?;
    let item_directory = base_output_dir.join(&archive_target.identifier);
    fs::create_dir_all(&item_directory).with_context(|| {
        format!("Failed to create {}", item_directory.display())
    })?;

    progress.message(&format!(
        "Downloading item '{}' to {}",
        archive_target.identifier,
        item_directory.display()
    ));

    let file_specs =
        resolve_download_file_specs(client, &archive_target, original, None)?;
    let batch = start_download_batch(
        &progress,
        &archive_target.identifier,
        &file_specs,
    )?;

    let mut downloaded_files = Vec::new();

    for (file_name, known_size) in &file_specs {
        let destination = item_directory.join(Path::new(file_name));
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "Failed to create parent directory {}",
                    parent.display()
                )
            })?;
        }
        let part_path = part_path_for_destination(&destination);
        if let Some(expected_sz) = *known_size
            && destination.is_file()
            && !part_path.exists()
            && fs::metadata(&destination).is_ok_and(|m| m.len() == expected_sz)
        {
            let fp =
                batch.start_transient_file("Existing", file_name, *known_size);
            fp.finish(expected_sz);
            downloaded_files.push(file_name.clone());
            continue;
        }
        let file_progress = batch.start_file(file_name, *known_size);
        let bytes_written = client.download_file(
            &archive_target.identifier,
            file_name,
            &destination,
            *known_size,
            Some(&file_progress),
        )?;
        file_progress.finish(bytes_written);
        downloaded_files.push(file_name.clone());
    }

    batch.finish();

    let result = DownloadResult {
        identifier: archive_target.identifier,
        output_directory: item_directory.display().to_string(),
        downloaded_files,
    };
    pretty_json_bytes(&result)
}

pub fn checkeddl(
    target: &str,
    output_dir: Option<&Path>,
    original: bool,
    progress: Progress,
) -> Result<Vec<u8>> {
    checkeddl_with_client(
        &LiveArchiveClient,
        target,
        output_dir,
        original,
        progress,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "Internal per-file resume and manifest verification helper"
)]
fn checkeddl_download_or_resume_file(
    client: &dyn ArchiveClient,
    item_directory: &Path,
    identifier: &str,
    file_name: &str,
    known_size: Option<u64>,
    manifest: &FilesManifest,
    verify_options: &VerificationOptions,
    batch: &FileBatchProgress,
    progress: &Progress,
    pre_verified_ok: &mut BTreeSet<String>,
) -> Result<()> {
    let destination = item_directory.join(Path::new(file_name));
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create parent directory {}", parent.display())
        })?;
    }
    let part_path = part_path_for_destination(&destination);
    let entry_opt = manifest.entries.get(file_name);

    if destination.is_file()
        && let Some(entry) = entry_opt
    {
        let check_fp =
            batch.start_transient_file("Check", file_name, known_size);
        let (mismatch_opt, hashed_len) = verify_local_file(
            item_directory,
            identifier,
            &destination,
            entry,
            verify_options,
            Some(&check_fp),
        )?;
        if mismatch_opt.is_none() {
            if part_path.is_file() {
                drop(fs::remove_file(&part_path));
            }
            check_fp.finish(hashed_len);
            pre_verified_ok.insert(file_name.to_string());
            return Ok(());
        }
        drop(check_fp);
        if !part_path.is_file() {
            drop(fs::remove_file(&destination));
        }
    }

    let had_existing_part = part_path.is_file();
    let file_progress = batch.start_file(file_name, known_size);
    let bytes_written = client.download_file(
        identifier,
        file_name,
        &destination,
        known_size,
        Some(&file_progress),
    )?;
    file_progress.finish(bytes_written);

    if had_existing_part && let Some(entry) = entry_opt {
        let (mismatch_opt, _) = verify_local_file(
            item_directory,
            identifier,
            &destination,
            entry,
            verify_options,
            None,
        )?;
        if mismatch_opt.is_none() {
            pre_verified_ok.insert(file_name.to_string());
        } else {
            progress.message(&format!(
                "Resumed partial download for '{file_name}' did not match manifest checksum; re-downloading cleanly..."
            ));
            drop(fs::remove_file(&destination));
            if part_path.is_file() {
                drop(fs::remove_file(&part_path));
            }
            let retry_fp =
                batch.start_transient_file("Retry", file_name, known_size);
            let retried_bytes = client.download_file(
                identifier,
                file_name,
                &destination,
                known_size,
                Some(&retry_fp),
            )?;
            retry_fp.finish(retried_bytes);
        }
    }
    Ok(())
}

fn checkeddl_with_client(
    client: &dyn ArchiveClient,
    target: &str,
    output_dir: Option<&Path>,
    original: bool,
    progress: Progress,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let base_output_dir = resolve_output_dir(output_dir)?;
    let item_directory = base_output_dir.join(&archive_target.identifier);
    fs::create_dir_all(&item_directory).with_context(|| {
        format!("Failed to create {}", item_directory.display())
    })?;

    progress.message(&format!(
        "Downloading item '{}' to {}",
        archive_target.identifier,
        item_directory.display()
    ));

    let live_files_xml_bytes =
        client.fetch_files_xml_bytes(&archive_target.identifier)?;
    let manifest = parse_files_manifest(
        &archive_target.identifier,
        &live_files_xml_bytes,
    )?;
    let verify_options = VerificationOptions {
        files_xml_live_sha1: Some(sha1_hex_for_bytes(&live_files_xml_bytes)),
    };
    let files_xml_name =
        format!("{}{FILES_XML_SUFFIX}", archive_target.identifier);
    let files_xml_path = item_directory.join(&files_xml_name);

    let file_specs = resolve_download_file_specs(
        client,
        &archive_target,
        original,
        Some(&manifest),
    )?;
    let batch = start_download_batch(
        &progress,
        &archive_target.identifier,
        &file_specs,
    )?;
    let mut pre_verified_ok = BTreeSet::new();

    for (file_name, known_size) in &file_specs {
        if file_name == &files_xml_name {
            write_atomic_bytes(&files_xml_path, &live_files_xml_bytes)?;
            let xml_len = u64::try_from(live_files_xml_bytes.len())
                .map_err(|e| anyhow!("Invalid files.xml length: {e}"))?;
            let fp = batch.start_file(file_name, Some(xml_len));
            fp.finish(xml_len);
            pre_verified_ok.insert(file_name.clone());
            continue;
        }
        checkeddl_download_or_resume_file(
            client,
            &item_directory,
            &archive_target.identifier,
            file_name,
            *known_size,
            &manifest,
            &verify_options,
            &batch,
            &progress,
            &mut pre_verified_ok,
        )?;
    }

    batch.finish();

    if !files_xml_path.exists() || archive_target.archive_path.is_none() {
        write_atomic_bytes(&files_xml_path, &live_files_xml_bytes)?;
    }

    progress.message("Verifying downloaded files...");
    let selected_files =
        if let Some(file_name) = archive_target.archive_path.clone() {
            let mut files = BTreeSet::new();
            if !original
                || manifest
                    .entries
                    .get(&file_name)
                    .and_then(|entry| entry.source.as_deref())
                    == Some("original")
            {
                files.insert(file_name);
            }
            Some(files)
        } else if original {
            Some(
                manifest
                    .entries
                    .values()
                    .filter(|entry| entry.source.as_deref() == Some("original"))
                    .map(|entry| entry.name.clone())
                    .collect(),
            )
        } else {
            None
        };
    let verification = verify_against_manifest_with_preverified(
        &item_directory,
        &archive_target.identifier,
        &manifest,
        selected_files.as_ref(),
        archive_target.archive_path.is_none(),
        &verify_options,
        &pre_verified_ok,
        Some(&progress),
    )?;
    progress.message("Verification complete.");
    pretty_json_bytes(&verification)
}

fn download_as_stream_with_client(
    client: &dyn ArchiveClient,
    target: &str,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let Some(file_name) = archive_target.archive_path else {
        bail!("downloadAsStream requires an item file path or download URL");
    };
    client.fetch_download_bytes(&archive_target.identifier, &file_name)
}

fn download_here_with_client(
    client: &dyn ArchiveClient,
    target: &str,
    output_dir: Option<&Path>,
    progress: Progress,
) -> Result<Vec<u8>> {
    let archive_target = parse_archive_target(target)?;
    let Some(file_name) = archive_target.archive_path.clone() else {
        bail!("downloadHere requires an item file path or download URL");
    };
    let base_output_dir = resolve_output_dir(output_dir)?;
    let leaf_name = Path::new(&file_name)
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .ok_or_else(|| {
            anyhow!("Could not determine local file name for {file_name}")
        })?;
    let output_path = base_output_dir.join(leaf_name);
    let batch = progress.start_file_batch(
        &format!("Overall ({})", archive_target.identifier),
        Some(1),
        None,
    );
    let file_progress = batch.start_file(&file_name, None);
    let bytes_written = client.download_file(
        &archive_target.identifier,
        &file_name,
        &output_path,
        None,
        Some(&file_progress),
    )?;
    file_progress.finish(bytes_written);
    batch.finish();
    let result = DownloadHereResult {
        identifier: archive_target.identifier,
        output_path: output_path.display().to_string(),
    };
    pretty_json_bytes(&result)
}

fn normalize_item_root(item_path: &Path) -> PathBuf {
    if item_path.is_file() {
        item_path
            .parent()
            // Reason for fallback: when item_path is a root file without a parent directory, falling back to item_path itself maintains a valid PathBuf root.
            .map_or_else(|| item_path.to_path_buf(), Path::to_path_buf)
    } else {
        item_path.to_path_buf()
    }
}

fn resolve_identifier(
    item_path: &Path,
    identifier: Option<&str>,
) -> Result<String> {
    if let Some(identifier) = identifier {
        let archive_target = parse_archive_target(identifier)?;
        return Ok(archive_target.identifier);
    }
    guess_identifer_from_path(item_path).ok_or_else(|| {
        anyhow!("Could not determine Internet Archive identifier")
    })
}

fn resolve_output_dir(output_dir: Option<&Path>) -> Result<PathBuf> {
    if let Some(output_dir) = output_dir {
        return Ok(output_dir.to_path_buf());
    }
    std::env::current_dir().context("Failed to determine current directory")
}

fn resolve_hash_target(
    target: &str,
    identifier: Option<&str>,
) -> Result<HashTarget> {
    let target_path = Path::new(target);
    if target_path.exists() {
        let root = normalize_item_root(target_path);
        let identifier = resolve_identifier(target_path, identifier)?;
        let file_name = if target_path.is_file() {
            relative_archive_name(&root, target_path)?
        } else {
            bail!("A file path is required when hashing a local target");
        };
        return Ok(HashTarget {
            identifier,
            file_name,
            local_root: Some(root),
            local_file_path: Some(target_path.to_path_buf()),
        });
    }

    let archive_target = parse_archive_target(target)?;
    let Some(file_name) = archive_target.archive_path else {
        bail!("A file path inside the item is required");
    };
    Ok(HashTarget {
        identifier: archive_target.identifier,
        file_name,
        local_root: None,
        local_file_path: None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HashTarget {
    identifier: String,
    file_name: String,
    local_root: Option<PathBuf>,
    local_file_path: Option<PathBuf>,
}

fn sha1_for_manifest_entry(
    target: &HashTarget,
    manifest: &FilesManifest,
    check_live: bool,
) -> Result<String> {
    if target.file_name == format!("{}{FILES_XML_SUFFIX}", target.identifier) {
        if check_live {
            let xml_bytes = fetch_live_files_xml_bytes(&target.identifier)?;
            return Ok(sha1_hex_for_bytes(&xml_bytes));
        }

        let local_file_path =
            if let Some(local_file_path) = &target.local_file_path {
                local_file_path.clone()
            } else if let Some(local_root) = &target.local_root {
                local_root.join(&target.file_name)
            } else {
                bail!(
                    "A local files XML copy is required to hash {0}",
                    target.file_name
                );
            };
        return sha1_hex_for_file(&local_file_path);
    }

    if let Some(entry) = manifest.entries.get(&target.file_name) {
        if let Some(sha1) = &entry.sha1 {
            return Ok(sha1.clone());
        }
    }

    if let Some(local_file_path) = &target.local_file_path {
        return sha1_hex_for_file(local_file_path);
    }

    bail!(
        "No sha1 value is available for {} in item {}",
        target.file_name,
        target.identifier
    )
}

fn md5_for_manifest_entry(
    target: &HashTarget,
    manifest: &FilesManifest,
    check_live: bool,
) -> Result<String> {
    if target.file_name == format!("{}{FILES_XML_SUFFIX}", target.identifier) {
        if check_live {
            let xml_bytes = fetch_live_files_xml_bytes(&target.identifier)?;
            return Ok(md5_hex_for_bytes(&xml_bytes));
        }

        let local_file_path =
            if let Some(local_file_path) = &target.local_file_path {
                local_file_path.clone()
            } else if let Some(local_root) = &target.local_root {
                local_root.join(&target.file_name)
            } else {
                bail!(
                    "A local files XML copy is required to hash {0}",
                    target.file_name
                );
            };
        return md5_hex_for_file(&local_file_path);
    }

    if let Some(entry) = manifest.entries.get(&target.file_name) {
        if let Some(md5) = &entry.md5 {
            return Ok(md5.clone());
        }
    }

    if let Some(local_file_path) = &target.local_file_path {
        return md5_hex_for_file(local_file_path);
    }

    bail!(
        "No md5 value is available for {} in item {}",
        target.file_name,
        target.identifier
    )
}

fn load_manifest_for_hash_target(target: &HashTarget) -> Result<FilesManifest> {
    if let Some(local_root) = &target.local_root {
        return load_local_files_manifest(local_root, &target.identifier);
    }
    fetch_live_files_manifest(&target.identifier)
}

fn verify_against_manifest(
    item_root: &Path,
    identifier: &str,
    manifest: &FilesManifest,
    selected_files: Option<&BTreeSet<String>>,
    include_unexpected: bool,
    options: &VerificationOptions,
    progress: Option<&Progress>,
) -> Result<VerificationResult> {
    let empty_preverified = BTreeSet::new();
    verify_against_manifest_with_preverified(
        item_root,
        identifier,
        manifest,
        selected_files,
        include_unexpected,
        options,
        &empty_preverified,
        progress,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "Internal manifest verifier accepting optional pre-verified set from resumed checkeddl"
)]
fn verify_against_manifest_with_preverified(
    item_root: &Path,
    identifier: &str,
    manifest: &FilesManifest,
    selected_files: Option<&BTreeSet<String>>,
    include_unexpected: bool,
    options: &VerificationOptions,
    pre_verified_ok: &BTreeSet<String>,
    progress: Option<&Progress>,
) -> Result<VerificationResult> {
    let selected_names: BTreeSet<String> =
        if let Some(selected_files) = selected_files {
            selected_files.clone()
        } else {
            manifest.entries.keys().cloned().collect()
        };

    let total_files = selected_names.len();
    let total_files_u64 = u64::try_from(total_files)
        .map_err(|e| anyhow!("Failed to convert verify count to u64: {e}"))?;
    let known_verify_bytes: u64 = selected_names
        .iter()
        .filter_map(|name| manifest.entries.get(name).and_then(|e| e.size))
        .fold(0_u64, u64::saturating_add);
    let any_known_size = selected_names
        .iter()
        .any(|name| manifest.entries.get(name).and_then(|e| e.size).is_some());

    let verify_batch = progress.map(|prog| {
        prog.start_file_batch(
            &format!("Verifying ({identifier})"),
            Some(total_files_u64),
            any_known_size.then_some(known_verify_bytes),
        )
    });

    let mut checked_files = Vec::new();
    let mut missing_files = Vec::new();
    let mut mismatched_files = Vec::new();

    for file_name in &selected_names {
        let Some(entry) = manifest.entries.get(file_name) else {
            missing_files.push(file_name.clone());
            if let Some(ref batch) = verify_batch {
                batch.record_skipped_file();
            }
            continue;
        };
        let local_path = item_root.join(Path::new(file_name));
        if !local_path.is_file() {
            missing_files.push(file_name.clone());
            if let Some(ref batch) = verify_batch {
                batch.record_skipped_file();
            }
            continue;
        };

        if pre_verified_ok.contains(file_name)
            && let Ok(meta) = fs::metadata(&local_path)
            && entry.size.is_none_or(|sz| sz == meta.len())
        {
            if let Some(ref batch) = verify_batch {
                let fp = batch.start_transient_file(
                    "Verify",
                    file_name,
                    Some(meta.len()),
                );
                fp.finish(meta.len());
            }
            checked_files.push(file_name.clone());
            continue;
        }

        let file_progress = verify_batch.as_ref().map(|batch| {
            batch.start_transient_file("Verify", file_name, entry.size)
        });

        let (mismatch_opt, file_size_hashed) = verify_local_file(
            item_root,
            identifier,
            &local_path,
            entry,
            options,
            file_progress.as_ref(),
        )?;

        if let Some(fp) = file_progress {
            fp.finish(file_size_hashed);
        }

        if let Some(mismatch) = mismatch_opt {
            mismatched_files.push(mismatch);
        } else {
            checked_files.push(file_name.clone());
        }
    }

    if let Some(batch) = verify_batch {
        batch.finish();
    }

    let unexpected_files = if include_unexpected {
        let local_files = collect_local_files(item_root)?;
        let expected_names: BTreeSet<String> =
            manifest.entries.keys().cloned().collect();
        local_files
            .into_iter()
            .filter(|local_name| !expected_names.contains(local_name))
            .collect()
    } else {
        Vec::new()
    };

    checked_files.sort();
    missing_files.sort();
    mismatched_files.sort_by(|left, right| left.name.cmp(&right.name));

    Ok(VerificationResult {
        valid: missing_files.is_empty()
            && mismatched_files.is_empty()
            && unexpected_files.is_empty(),
        identifier: identifier.to_string(),
        checked_files,
        missing_files,
        mismatched_files,
        unexpected_files,
    })
}

fn verify_local_file(
    item_root: &Path,
    identifier: &str,
    local_path: &Path,
    entry: &ManifestEntry,
    options: &VerificationOptions,
    file_progress: Option<&FileItemProgress>,
) -> Result<(Option<VerificationMismatch>, u64)> {
    let actual_size = fs::metadata(local_path)
        .with_context(|| {
            format!("Failed to read metadata for {}", local_path.display())
        })?
        .len();
    if let Some(fp) = file_progress {
        fp.set_total_bytes(actual_size);
    }
    let relative_name = relative_archive_name(item_root, local_path)?;
    let files_xml_name = format!("{identifier}{FILES_XML_SUFFIX}");
    let is_files_xml = relative_name == files_xml_name;
    if is_files_xml && options.files_xml_live_sha1.is_none() {
        return Ok((None, actual_size));
    }

    let mut mismatch = VerificationMismatch {
        name: entry.name.clone(),
        expected_sha1: if is_files_xml {
            options.files_xml_live_sha1.clone()
        } else {
            entry.sha1.clone()
        },
        actual_sha1: None,
        expected_md5: if is_files_xml {
            None
        } else {
            entry.md5.clone()
        },
        actual_md5: None,
        expected_size: entry.size,
        actual_size: Some(actual_size),
    };
    let mut has_mismatch = false;

    if let Some(expected_size) = entry.size
        && expected_size != actual_size
    {
        has_mismatch = true;
    }
    match (&mismatch.expected_sha1, &mismatch.expected_md5) {
        (Some(expected_sha1), Some(expected_md5)) => {
            let (actual_sha1, actual_md5) =
                sha1_and_md5_hex_for_file(local_path, file_progress)?;
            if &actual_sha1 != expected_sha1 {
                mismatch.actual_sha1 = Some(actual_sha1);
                has_mismatch = true;
            }
            if &actual_md5 != expected_md5 {
                mismatch.actual_md5 = Some(actual_md5);
                has_mismatch = true;
            }
        }
        (Some(expected_sha1), None) => {
            let actual_sha1 =
                sha1_hex_for_file_with_progress(local_path, file_progress)?;
            if &actual_sha1 != expected_sha1 {
                mismatch.actual_sha1 = Some(actual_sha1);
                has_mismatch = true;
            }
        }
        (None, Some(expected_md5)) => {
            let actual_md5 =
                md5_hex_for_file_with_progress(local_path, file_progress)?;
            if &actual_md5 != expected_md5 {
                mismatch.actual_md5 = Some(actual_md5);
                has_mismatch = true;
            }
        }
        (None, None) => {}
    }

    if has_mismatch {
        Ok((Some(mismatch), actual_size))
    } else {
        Ok((None, actual_size))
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


    const TEST_IDENTIFIER: &str = "1234-some-test-item-identifier";
    const AUDIO_FILE_NAME: &str = "01 Track 01.m4a";
    const IMAGE_FILE_NAME: &str = "01 Track 01.png";
    const META_XML: &str = "<metadata><title>Some Test Item</title></metadata>";

    #[derive(Default)]
    struct FixtureArchiveClient {
        metadata: Option<MetadataResponse>,
        files_xml_bytes: Option<Vec<u8>>,
        meta_xml_bytes: Option<Vec<u8>>,
        download_bytes: BTreeMap<String, Vec<u8>>,
    }

    impl ArchiveClient for FixtureArchiveClient {
        fn fetch_metadata(
            &self,
            _identifier: &str,
        ) -> Result<MetadataResponse> {
            self.metadata
                .clone()
                .ok_or_else(|| anyhow!("missing fixture metadata"))
        }

        fn fetch_files_xml_bytes(&self, _identifier: &str) -> Result<Vec<u8>> {
            self.files_xml_bytes
                .clone()
                .ok_or_else(|| anyhow!("missing fixture files xml"))
        }

        fn fetch_meta_xml_bytes(&self, _identifier: &str) -> Result<Vec<u8>> {
            self.meta_xml_bytes
                .clone()
                .ok_or_else(|| anyhow!("missing fixture meta xml"))
        }

        fn fetch_download_bytes(
            &self,
            _identifier: &str,
            file_name: &str,
        ) -> Result<Vec<u8>> {
            self.download_bytes.get(file_name).cloned().ok_or_else(|| {
                anyhow!("missing fixture download bytes for {file_name}")
            })
        }
    }

    fn fixture_metadata() -> MetadataResponse {
        MetadataResponse {
            files: vec![
                MetadataFile {
                    name: AUDIO_FILE_NAME.to_string(),
                    source: Some("original".to_string()),
                    md5: Some("5d41402abc4b2a76b9719d911017c592".to_string()),
                    sha1: Some(
                        "aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d".to_string(),
                    ),
                    size: Some("5".to_string()),
                },
                MetadataFile {
                    name: IMAGE_FILE_NAME.to_string(),
                    source: Some("derivative".to_string()),
                    md5: Some("7d793037a0760186574b0282f2f435e7".to_string()),
                    sha1: Some(
                        "7c211433f02071597741e6ff5a8ea34789abbf43".to_string(),
                    ),
                    size: Some("5".to_string()),
                },
            ],
            extra: BTreeMap::from([(
                "metadata".to_string(),
                serde_json::json!({"identifier": TEST_IDENTIFIER}),
            )]),
        }
    }

    fn fixture_client() -> FixtureArchiveClient {
        FixtureArchiveClient {
            metadata: Some(fixture_metadata()),
            files_xml_bytes: Some(fixture_xml().into_bytes()),
            meta_xml_bytes: Some(META_XML.as_bytes().to_vec()),
            download_bytes: BTreeMap::from([
                (AUDIO_FILE_NAME.to_string(), b"hello".to_vec()),
                (IMAGE_FILE_NAME.to_string(), b"world".to_vec()),
            ]),
        }
    }

    fn fixture_xml() -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<files>\
<file name=\"{AUDIO_FILE_NAME}\" source=\"original\">\
<size>5</size>\
<md5>5d41402abc4b2a76b9719d911017c592</md5>\
<sha1>aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d</sha1>\
</file>\
<file name=\"{IMAGE_FILE_NAME}\" source=\"derivative\">\
<size>5</size>\
<md5>7d793037a0760186574b0282f2f435e7</md5>\
<sha1>7c211433f02071597741e6ff5a8ea34789abbf43</sha1>\
</file>\
<file name=\"{TEST_IDENTIFIER}_files.xml\" source=\"original\">\
<md5>placeholder</md5>\
</file>\
</files>"
        )
    }

    fn write_basic_item(temp_dir: &tempfile::TempDir) -> PathBuf {
        let item_path = temp_dir.path().join(TEST_IDENTIFIER);
        fs::create_dir_all(&item_path).unwrap();
        fs::write(item_path.join(AUDIO_FILE_NAME), b"hello").unwrap();
        fs::write(item_path.join(IMAGE_FILE_NAME), b"world").unwrap();
        fs::write(
            item_path.join(format!("{TEST_IDENTIFIER}{FILES_XML_SUFFIX}")),
            fixture_xml(),
        )
        .unwrap();
        item_path
    }


    #[crate::ctb_test]
    fn test_verify() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);
        let result = verify(&item_path, None, false, false).unwrap();
        let result_str = String::from_utf8(result).unwrap();
        assert!(result_str.starts_with("{\n"));
        let result_json: serde_json::Value =
            serde_json::from_str(&result_str).unwrap();
        assert_eq!(result_json["valid"], true);
        assert_eq!(result_json["identifier"], TEST_IDENTIFIER);
        assert_eq!(result_json["missing_files"], serde_json::json!([]));
        assert_eq!(result_json["unexpected_files"], serde_json::json!([]));
    }

    #[crate::ctb_test]
    fn test_verify_original() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = temp_dir.path().join(TEST_IDENTIFIER);
        fs::create_dir_all(&item_path).unwrap();
        fs::write(item_path.join(AUDIO_FILE_NAME), b"hello").unwrap();
        fs::write(
            item_path.join(format!("{TEST_IDENTIFIER}{FILES_XML_SUFFIX}")),
            fixture_xml(),
        )
        .unwrap();

        let result = verify(&item_path, None, false, true).unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();
        assert_eq!(result_json["valid"], true);
        assert_eq!(result_json["missing_files"], serde_json::json!([]));
    }

    #[crate::ctb_test]
    fn test_verify_reports_mismatch() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);
        fs::write(item_path.join(AUDIO_FILE_NAME), b"HELLO").unwrap();

        let result = verify(&item_path, None, false, false).unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(result_json["valid"], false);
        assert_eq!(
            result_json["mismatched_files"].as_array().unwrap().len(),
            1
        );
        assert_eq!(
            result_json["mismatched_files"][0]["name"],
            serde_json::json!(AUDIO_FILE_NAME)
        );
    }

    #[crate::ctb_test]
    fn test_guess_identifier_from_metadata_path() {
        let path = Path::new("/tmp/1234-some-test-item-identifier_meta.sqlite");
        assert_eq!(
            guess_identifer_from_path(path),
            Some(TEST_IDENTIFIER.to_string())
        );
    }

    #[crate::ctb_test]
    fn test_guess_identifier_from_item_directory() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);

        assert_eq!(
            guess_identifier_from_path(&item_path),
            Some(TEST_IDENTIFIER.to_string())
        );
    }

    #[crate::ctb_test]
    fn test_iasha1_hashes_local_files_xml_when_manifest_has_no_sha1() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);
        let files_xml_path =
            item_path.join(format!("{TEST_IDENTIFIER}{FILES_XML_SUFFIX}"));

        let expected_sha1 = sha1_hex_for_file(&files_xml_path).unwrap();
        let actual_sha1 = String::from_utf8(
            iasha1(files_xml_path.to_string_lossy().as_ref(), None, false)
                .unwrap(),
        )
        .unwrap();

        assert_eq!(actual_sha1.trim(), expected_sha1);
    }

    #[crate::ctb_test]
    fn test_iamd5_hashes_local_files_xml_when_manifest_has_no_md5() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);
        let files_xml_path =
            item_path.join(format!("{TEST_IDENTIFIER}{FILES_XML_SUFFIX}"));

        let expected_md5 = md5_hex_for_file(&files_xml_path).unwrap();
        let actual_md5 = String::from_utf8(
            iamd5(files_xml_path.to_string_lossy().as_ref(), None, false)
                .unwrap(),
        )
        .unwrap();

        assert_eq!(actual_md5.trim(), expected_md5);
    }

    #[crate::ctb_test]
    fn test_verify_ignores_local_files_xml_checksum_mismatch() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);

        let result = verify(&item_path, None, false, false).unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(result_json["valid"], true);
        assert_eq!(result_json["mismatched_files"], serde_json::json!([]));
    }

    #[crate::ctb_test]
    fn test_verify_live_detects_files_xml_checksum_mismatch() {
        let temp_dir = tempfile::tempdir().unwrap();
        let item_path = write_basic_item(&temp_dir);
        let local_manifest =
            load_local_files_manifest(&item_path, TEST_IDENTIFIER).unwrap();
        let live_files_xml_bytes = b"<files></files>".to_vec();
        let verification = verify_against_manifest(
            &item_path,
            TEST_IDENTIFIER,
            &local_manifest,
            None,
            true,
            &VerificationOptions {
                files_xml_live_sha1: Some(sha1_hex_for_bytes(
                    &live_files_xml_bytes,
                )),
            },
            None,
        )
        .unwrap();

        assert!(!verification.valid);
        assert_eq!(verification.mismatched_files.len(), 1);
        assert_eq!(
            verification.mismatched_files[0].name,
            format!("{TEST_IDENTIFIER}{FILES_XML_SUFFIX}")
        );
    }

    #[crate::ctb_test]
    fn test_metadata_with_client_is_pretty_printed() {
        let result =
            metadata_with_client(&fixture_client(), TEST_IDENTIFIER).unwrap();
        let result_str = String::from_utf8(result).unwrap();

        assert!(result_str.starts_with("{\n"));
        assert!(result_str.contains("\n  \"files\":"));
    }

    #[crate::ctb_test]
    fn test_listplain_with_client() {
        let result = String::from_utf8(
            listplain_with_client(&fixture_client(), TEST_IDENTIFIER).unwrap(),
        )
        .unwrap();

        assert_eq!(result, format!("{AUDIO_FILE_NAME}\n{IMAGE_FILE_NAME}\n"));
    }

    #[crate::ctb_test]
    fn test_contains_with_client() {
        let result = String::from_utf8(
            contains_with_client(
                &fixture_client(),
                TEST_IDENTIFIER,
                IMAGE_FILE_NAME,
            )
            .unwrap(),
        )
        .unwrap();

        assert_eq!(result, "true\n");
    }

    #[crate::ctb_test]
    fn test_filesxml_with_client() {
        let result = String::from_utf8(
            filesxml_with_client(&fixture_client(), TEST_IDENTIFIER).unwrap(),
        )
        .unwrap();

        assert_eq!(result, fixture_xml());
    }

    #[crate::ctb_test]
    fn test_metaxml_with_client() {
        let result = String::from_utf8(
            metaxml_with_client(&fixture_client(), TEST_IDENTIFIER).unwrap(),
        )
        .unwrap();

        assert_eq!(result, META_XML);
    }

    #[crate::ctb_test]
    fn test_download_as_stream_with_client() {
        let result = String::from_utf8(
            download_as_stream_with_client(
                &fixture_client(),
                &format!("{TEST_IDENTIFIER}/{AUDIO_FILE_NAME}"),
            )
            .unwrap(),
        )
        .unwrap();

        assert_eq!(result, "hello");
    }

    #[crate::ctb_test]
    fn test_download_here_with_client() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = download_here_with_client(
            &fixture_client(),
            &format!("{TEST_IDENTIFIER}/{AUDIO_FILE_NAME}"),
            Some(temp_dir.path()),
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();
        let written =
            fs::read_to_string(temp_dir.path().join(AUDIO_FILE_NAME)).unwrap();

        assert_eq!(written, "hello");
        assert_eq!(result_json["identifier"], TEST_IDENTIFIER);
    }

    #[crate::ctb_test]
    fn test_download_with_client() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = download_with_client(
            &fixture_client(),
            TEST_IDENTIFIER,
            Some(temp_dir.path()),
            false,
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(
            fs::read_to_string(
                temp_dir.path().join(TEST_IDENTIFIER).join(AUDIO_FILE_NAME)
            )
            .unwrap(),
            "hello"
        );
        assert_eq!(
            result_json["downloaded_files"].as_array().unwrap().len(),
            2
        );
    }

    #[crate::ctb_test]
    fn test_download_with_client_original() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = download_with_client(
            &fixture_client(),
            TEST_IDENTIFIER,
            Some(temp_dir.path()),
            true,
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(
            fs::read_to_string(
                temp_dir.path().join(TEST_IDENTIFIER).join(AUDIO_FILE_NAME)
            )
            .unwrap(),
            "hello"
        );
        let downloaded = result_json["downloaded_files"].as_array().unwrap();
        assert_eq!(downloaded.len(), 1);
        assert_eq!(downloaded[0], AUDIO_FILE_NAME);
    }

    #[crate::ctb_test]
    fn test_checkeddl_with_client() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = checkeddl_with_client(
            &fixture_client(),
            &format!("{TEST_IDENTIFIER}/{AUDIO_FILE_NAME}"),
            Some(temp_dir.path()),
            false,
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(result_json["valid"], true);
        assert_eq!(
            result_json["checked_files"],
            serde_json::json!([AUDIO_FILE_NAME])
        );
    }

    #[crate::ctb_test]
    fn test_checkeddl_with_client_data_node_url() {
        let temp_dir = tempfile::tempdir().unwrap();
        let data_node_url = format!(
            "https://dn711000.ca.archive.org/0/items/{TEST_IDENTIFIER}/{AUDIO_FILE_NAME}"
        );
        let result = checkeddl_with_client(
            &fixture_client(),
            &data_node_url,
            Some(temp_dir.path()),
            false,
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(result_json["valid"], true);
        assert_eq!(
            result_json["checked_files"],
            serde_json::json!([AUDIO_FILE_NAME])
        );
    }

    #[crate::ctb_test]
    fn test_checkeddl_with_client_original() {
        let temp_dir = tempfile::tempdir().unwrap();
        let result = checkeddl_with_client(
            &fixture_client(),
            TEST_IDENTIFIER,
            Some(temp_dir.path()),
            true,
            Progress::new(false),
        )
        .unwrap();
        let result_json: serde_json::Value =
            serde_json::from_slice(&result).unwrap();

        assert_eq!(result_json["valid"], true);
        let checked = result_json["checked_files"].as_array().unwrap();
        assert_eq!(checked.len(), 2);
        assert!(checked.contains(&serde_json::json!(AUDIO_FILE_NAME)));
        assert!(checked.contains(&serde_json::json!(format!(
            "{TEST_IDENTIFIER}{FILES_XML_SUFFIX}"
        ))));
    }
}
