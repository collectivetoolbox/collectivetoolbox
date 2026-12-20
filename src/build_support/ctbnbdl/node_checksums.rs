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

//! Git-tracked append-only per-node chained section SHA-256 checksum lists
//! (`assets/data/graph-checksums/**/*.sha256`), mirroring `.ctbnodes` 100-node
//! chunks and 1000-chunk shard subdirectories.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::path::{Path, PathBuf};

use super::{
    CHUNKS_PER_SUBFOLDER, MAX_NODES_PER_CHUNK, ROOT_CHUNKS_BEFORE_SUBFOLDER,
    SYSTEM_REGION_END, SYSTEM_REGION_START, chunk_rel_path_from_graph_dir,
    format_grouped_id, is_chunk_prefix_subdir_name, parallel_indexed_map,
    parse_grouped_stem_id, write_chunk_file_append_only,
};
use crate::shorthand::DcShorthand;

/// Formats a global node ID into a `.sha256` checksum chunk filename with `_` grouping
/// every 5 digits from the right (e.g., `8589934592` -> `"85899_34592.sha256"`).
#[must_use]
pub fn format_checksum_chunk_filename(first_id: u128) -> String {
    format!("{}.sha256", format_grouped_id(first_id))
}

/// Parses a `.sha256` checksum chunk filename (e.g., `"85899_34592.sha256"`) into its starting node ID.
#[must_use]
pub fn parse_checksum_chunk_filename_start_id(filename: &str) -> Option<u128> {
    let stem = filename.strip_suffix(".sha256")?;
    parse_grouped_stem_id(stem)
}

/// Formats a `.sha256` checksum chunk's relative path inside `checksums_dir`,
/// mirroring [`super::format_chunk_rel_path`] 1-to-1 (including 1000-file shard subfolders):
/// - First 999 chunks (`0..999`): `"85899_34592.sha256"` .. `"85900_34392.sha256"`
/// - Starting at chunk 999: `"85900/85900_34492.sha256"`, `"85901/85901_34492.sha256"`, ...
#[must_use]
pub fn format_checksum_chunk_rel_path(first_id: u128) -> String {
    let filename = format_checksum_chunk_filename(first_id);
    let offset = first_id.saturating_sub(SYSTEM_REGION_START);
    // Reason for fallback: MAX_NODES_PER_CHUNK is the compile-time constant 100.
    let per_chunk = u128::try_from(MAX_NODES_PER_CHUNK).unwrap_or(100);
    // Reason for fallback: per_chunk is non-zero (100).
    let chunk_idx = offset.checked_div(per_chunk).unwrap_or(0);
    // Reason for fallback: ROOT_CHUNKS_BEFORE_SUBFOLDER is the compile-time constant 999.
    let root_limit =
        u128::try_from(ROOT_CHUNKS_BEFORE_SUBFOLDER).unwrap_or(999);
    if chunk_idx < root_limit {
        return filename;
    }
    // Reason for fallback: CHUNKS_PER_SUBFOLDER is the compile-time constant 1000.
    let per_sub = u128::try_from(CHUNKS_PER_SUBFOLDER).unwrap_or(1000);
    // Reason for fallback: per_sub is non-zero (1000).
    let bucket_idx = chunk_idx
        .saturating_sub(root_limit)
        .checked_div(per_sub)
        .unwrap_or(0);
    let bucket_start_chunk =
        root_limit.saturating_add(bucket_idx.saturating_mul(per_sub));
    let bucket_first_id = SYSTEM_REGION_START
        .saturating_add(bucket_start_chunk.saturating_mul(per_chunk));
    let bucket_grouped = format_grouped_id(bucket_first_id);
    // Reason for fallback: System-region IDs are >= 10 digits so format_grouped_id always contains '_'.
    let prefix = bucket_grouped
        .rsplit_once('_')
        .map_or(bucket_grouped.as_str(), |(p, _)| p);
    format!("{prefix}/{filename}")
}

/// Resolves the `graph-checksums` directory associated with `graph_dir`:
/// - `<parent>/graph-checksums` when `graph_dir` ends with `"graph"` (e.g. `assets/data/graph` -> `assets/data/graph-checksums`),
/// - `<graph_dir>/graph-checksums` otherwise.
#[must_use]
pub fn checksums_dir_for_graph_dir(graph_dir: &Path) -> PathBuf {
    if graph_dir.file_name().and_then(|s| s.to_str()) == Some("graph") {
        graph_dir.with_file_name("graph-checksums")
    } else {
        graph_dir.join("graph-checksums")
    }
}

/// Resolves the `graph-checksums` directory associated with `bundles_dir`:
/// - `<parent>/graph-checksums` when `bundles_dir` ends with `"graph-bundles"`,
/// - `<bundles_dir>/graph-checksums` otherwise.
#[must_use]
pub fn checksums_dir_for_bundles_dir(bundles_dir: &Path) -> PathBuf {
    if bundles_dir.file_name().and_then(|s| s.to_str()) == Some("graph-bundles")
    {
        bundles_dir.with_file_name("graph-checksums")
    } else {
        bundles_dir.join("graph-checksums")
    }
}

/// Formats a slice of `(node_id, section_sha256)` entries into `.sha256` lines (`l<id>: <hex>\n`).
#[must_use]
pub fn format_node_checksum_lines(entries: &[(u128, [u8; 32])]) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(entries.len().saturating_mul(80));
    for &(id, ref digest) in entries {
        let _ = write!(out, "l{id}: ");
        for &b in digest {
            let _ = write!(out, "{b:02x}");
        }
        out.push('\n');
    }
    out
}

fn decode_hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte.saturating_sub(b'0')),
        b'a'..=b'f' => Some(byte.saturating_sub(b'a').saturating_add(10)),
        _ => None,
    }
}

/// Parses a single `l<id>: <64-char-lowercase-hex-sha256>` line.
pub fn parse_node_checksum_line(
    line: &str,
    file_label: &str,
    line_no: usize,
) -> Result<(u128, [u8; 32])> {
    let trimmed = line.trim();
    ensure!(
        !trimmed.is_empty(),
        "{file_label}:{line_no}: unexpected blank line in node checksum file"
    );
    let Some((lhs, rhs)) = trimmed.split_once(':') else {
        bail!(
            "{file_label}:{line_no}: missing ':' separator in node checksum line '{trimmed}'"
        );
    };
    let lhs_shorthand = DcShorthand::parse(lhs.trim()).with_context(|| {
        format!("{file_label}:{line_no}: invalid node ID shorthand '{lhs}'")
    })?;
    let DcShorthand::Long(id) = lhs_shorthand else {
        bail!(
            "{file_label}:{line_no}: System-block node ID must use 'l<digits>' syntax, found '{lhs}'"
        );
    };
    ensure!(
        (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&id),
        "{file_label}:{line_no}: node ID l{id} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
    );
    let hex_str = rhs.trim();
    ensure!(
        hex_str.len() == 64,
        "{file_label}:{line_no}: expected 64-char lowercase hex SHA-256 for l{id}, found {} chars",
        hex_str.len()
    );
    let hex_bytes = hex_str.as_bytes();
    let mut digest = [0u8; 32];
    for (idx, slot) in digest.iter_mut().enumerate() {
        let hi_idx = idx.saturating_mul(2);
        let lo_idx = hi_idx.saturating_add(1);
        let hi_b = *hex_bytes
            .get(hi_idx)
            .context("Hex high nibble index out of bounds")?;
        let lo_b = *hex_bytes
            .get(lo_idx)
            .context("Hex low nibble index out of bounds")?;
        let Some(hi) = decode_hex_nibble(hi_b) else {
            bail!(
                "{file_label}:{line_no}: invalid lowercase hex character in SHA-256 for l{id}"
            );
        };
        let Some(lo) = decode_hex_nibble(lo_b) else {
            bail!(
                "{file_label}:{line_no}: invalid lowercase hex character in SHA-256 for l{id}"
            );
        };
        *slot = (hi << 4) | lo;
    }
    Ok((id, digest))
}

/// Loads all `(node_id, sha256)` entries from a `.sha256` node checksum text string.
pub fn load_node_checksums_from_str(
    content: &str,
    file_label: &str,
) -> Result<Vec<(u128, [u8; 32])>> {
    let mut entries = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let line_no = idx.saturating_add(1);
        entries.push(parse_node_checksum_line(line, file_label, line_no)?);
    }
    Ok(entries)
}

/// Returns the sorted list of `.sha256` checksum chunk files in `checksums_dir`
/// (including 1000-file numeric-prefix shard subdirectories).
pub fn list_checksum_chunk_files(checksums_dir: &Path) -> Result<Vec<PathBuf>> {
    if !checksums_dir.exists() {
        return Ok(Vec::new());
    }
    let mut keyed_files: Vec<(u128, PathBuf)> = Vec::new();
    for entry in std::fs::read_dir(checksums_dir).with_context(|| {
        format!(
            "Failed to read graph checksums directory {}",
            checksums_dir.display()
        )
    })? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if file_type.is_file() {
            if let Some(start_id) = parse_checksum_chunk_filename_start_id(name)
                && (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&start_id)
            {
                keyed_files.push((start_id, path));
            }
        } else if file_type.is_dir() && is_chunk_prefix_subdir_name(name) {
            for sub_entry in std::fs::read_dir(&path).with_context(|| {
                format!(
                    "Failed to read graph checksums shard subdirectory {}",
                    path.display()
                )
            })? {
                let sub_entry = sub_entry?;
                if !sub_entry.file_type()?.is_file() {
                    continue;
                }
                let sub_path = sub_entry.path();
                let Some(sub_name) =
                    sub_path.file_name().and_then(|s| s.to_str())
                else {
                    continue;
                };
                if let Some(start_id) =
                    parse_checksum_chunk_filename_start_id(sub_name)
                    && (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&start_id)
                {
                    keyed_files.push((start_id, sub_path));
                }
            }
        }
    }
    keyed_files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Ok(keyed_files.into_iter().map(|(_, p)| p).collect())
}

/// Writes `node_digests` into 100-node `.sha256` chunk files in `checksums_dir`
/// (mirroring `.ctbnodes` root files and `85900/` shard subdirectories) using
/// strictly append-only file operations. Returns the number of files written.
pub fn write_node_checksums_to_dir(
    checksums_dir: &Path,
    node_digests: &[(u128, [u8; 32])],
) -> Result<usize> {
    std::fs::create_dir_all(checksums_dir).with_context(|| {
        format!(
            "Failed to create graph checksums directory {}",
            checksums_dir.display()
        )
    })?;
    let existing_files = list_checksum_chunk_files(checksums_dir)?;
    let expected_chunks = if node_digests.is_empty() {
        0
    } else {
        // Reason for fallback: MAX_NODES_PER_CHUNK is the compile-time constant 100 (non-zero).
        node_digests
            .len()
            .saturating_add(MAX_NODES_PER_CHUNK.saturating_sub(1))
            .checked_div(MAX_NODES_PER_CHUNK)
            .unwrap_or(0)
    };
    ensure!(
        expected_chunks >= existing_files.len(),
        "CRITICAL: Append-only invariant violated in {}: new checksum list has {} chunks, \
         fewer than the {} existing checksum chunk files on disk!",
        checksums_dir.display(),
        expected_chunks,
        existing_files.len()
    );

    let mut files_written = 0usize;
    for chunk in node_digests.chunks(MAX_NODES_PER_CHUNK) {
        let Some(&(first_id, _)) = chunk.first() else {
            continue;
        };
        let file_path =
            checksums_dir.join(format_checksum_chunk_rel_path(first_id));
        let content = format_node_checksum_lines(chunk);
        if write_chunk_file_append_only(&file_path, &content)? {
            files_written = files_written.saturating_add(1);
        }
    }
    Ok(files_written)
}

/// Loads and validates all `(node_id, sha256)` entries from 100-node `.sha256` chunk files
/// in `checksums_dir`.
pub fn load_node_checksums_from_dir(
    checksums_dir: &Path,
) -> Result<Vec<(u128, [u8; 32])>> {
    let files = list_checksum_chunk_files(checksums_dir)?;
    let num_files = files.len();
    let chunk_results: Vec<Result<(String, Vec<(u128, [u8; 32])>)>> =
        parallel_indexed_map(&files, |chunk_idx, path| {
            // Reason for fallback: chunk_idx * 100 easily fits in u128 on any 64-bit platform.
            let chunk_start_id = SYSTEM_REGION_START.saturating_add(
                u128::try_from(chunk_idx.saturating_mul(MAX_NODES_PER_CHUNK))
                    .unwrap_or(0),
            );
            let expected_rel = format_checksum_chunk_rel_path(chunk_start_id);
            // Reason for fallback: paths outside checksums_dir or non-UTF-8 fail equality against expected_rel below.
            let actual_rel = chunk_rel_path_from_graph_dir(checksums_dir, path)
                .unwrap_or_else(|| path.display().to_string());
            ensure!(
                actual_rel == expected_rel,
                "Expected sequential checksum chunk file '{expected_rel}', found '{actual_rel}'"
            );
            let content = std::fs::read_to_string(path).with_context(|| {
                format!(
                    "Failed to read node checksum file {}",
                    path.display()
                )
            })?;
            let entries = load_node_checksums_from_str(&content, &actual_rel)?;
            let chunk_count = entries.len();
            ensure!(
                chunk_count <= MAX_NODES_PER_CHUNK,
                "{actual_rel}: checksum chunk contains {chunk_count} entries, exceeding maximum {MAX_NODES_PER_CHUNK}"
            );
            if chunk_idx.saturating_add(1) < num_files {
                ensure!(
                    chunk_count == MAX_NODES_PER_CHUNK,
                    "{actual_rel}: non-final checksum chunk has {chunk_count} entries, expected {MAX_NODES_PER_CHUNK}. \
                     CRITICAL: NEVER delete, truncate, or revert graph-checksums files!"
                );
            }
            Ok((actual_rel, entries))
        });

    let mut out =
        Vec::with_capacity(num_files.saturating_mul(MAX_NODES_PER_CHUNK));
    for chunk_res in chunk_results {
        let (actual_rel, entries) = chunk_res?;
        for (line_idx, (id, digest)) in entries.into_iter().enumerate() {
            let line_no = line_idx.saturating_add(1);
            // Reason for fallback: out.len() fits in u128 on any platform.
            let expected_id = SYSTEM_REGION_START
                .saturating_add(u128::try_from(out.len()).unwrap_or(0));
            ensure!(
                id == expected_id,
                "{actual_rel}:{line_no}: expected sequential node ID l{expected_id}, found l{id}"
            );
            out.push((id, digest));
        }
    }
    Ok(out)
}
