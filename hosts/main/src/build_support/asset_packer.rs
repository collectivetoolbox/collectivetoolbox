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

//! Asset packer library for ctoolbox build process.
//!
//! This crate prepares generated assets under `built/` and emits the runtime
//! resource bundle used by the main application.

mod xkb_rules;

use anyhow::{Context, Result, bail};
use ctb_formats_ctb_asset_bundle::{
    self as asset_bundle_format, AssetBundleDiskSourceEntry, AssetBundleHeader,
};
use fs2::FileExt;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
pub const DEBUG_LIBRARY_DOCS_STUB: &str = concat!(
    "<!doctype html>\n",
    "<html><head><meta charset=\"utf-8\">",
    "<title>ctoolbox - Rust</title></head>",
    "<body>library documentation build skipped in debug mode</body>",
    "</html>\n"
);
pub const DEBUG_SOURCE_ARCHIVE_STUB: &str = "src.tar.gz is no longer built; the corresponding file is built in the deploy script and will include the commit hash and such in the name.\n";

/// Options for asset preparation.
#[expect(
    clippy::struct_excessive_bools,
    reason = "PrepareOptions has several boolean configuration flags"
)]
#[derive(Debug, Clone, Default)]
pub struct PrepareOptions {
    /// Whether to build the runtime resource bundle.
    pub prepare_runtime_bundle: bool,
    /// Whether to prepare minimal embedded assets.
    pub prepare_minimal_assets: bool,
    /// Whether to copy generated Rust documentation.
    pub include_rust_docs: bool,
    /// Whether to archive source code using git.
    pub archive_source: bool,
    /// Whether to write lightweight debug-mode stubs.
    pub write_debug_stubs: bool,
}

/// Result metadata returned after asset preparation.
#[derive(Debug, Clone, Default)]
pub struct PreparedAssets {
    /// UUID for the generated or reused runtime resource bundle.
    pub asset_pack_uuid: Option<String>,
    /// SHA256 hex for the generated or reused runtime resource bundle.
    pub asset_pack_sha256: Option<String>,
    /// UUID for the generated v86 resource bundle.
    pub v86_asset_pack_uuid: Option<String>,
    /// SHA256 hex for the generated v86 resource bundle.
    pub v86_asset_pack_sha256: Option<String>,
    /// UUID for the generated system graph history resource bundle.
    pub system_graph_history_asset_pack_uuid: Option<String>,
    /// SHA256 hex for the generated system graph history resource bundle.
    pub system_graph_history_asset_pack_sha256: Option<String>,
}

/// If `path` is a symlink, checks that it resolves to a location inside `dir`.
/// Returns the canonical path if it is a symlink, or the original path otherwise.
/// Returns an error if the symlink target is outside `dir` or cannot be resolved.
fn symlink_in_dir(path: &Path, dir: &Path) -> Result<PathBuf> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            let canonical = fs::canonicalize(path).with_context(|| {
                format!("Failed to resolve symlink {}", path.display())
            })?;
            let canonical_dir =
                fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
            if !canonical.starts_with(&canonical_dir) {
                bail!(
                    "Symlink {} resolves outside directory {}: {}",
                    path.display(),
                    dir.display(),
                    canonical.display()
                );
            }
            return Ok(canonical);
        }
    }
    Ok(path.to_path_buf())
}

fn should_copy(src: &Path, dst: &Path) -> bool {
    let Ok(src_meta) = fs::metadata(src) else {
        return true;
    };
    let Ok(dst_meta) = fs::metadata(dst) else {
        return true;
    };
    if src_meta.len() != dst_meta.len() {
        return true;
    }
    match (src_meta.modified(), dst_meta.modified()) {
        (Ok(src_time), Ok(dst_time)) => src_time > dst_time,
        _ => true,
    }
}

fn copy_file_replacing(src: &Path, dst: &Path) -> Result<()> {
    match fs::copy(src, dst) {
        Ok(_) => Ok(()),
        Err(err)
            if (err.kind() == std::io::ErrorKind::PermissionDenied
                || err.raw_os_error() == Some(1))
                && dst.is_file() =>
        {
            fs::remove_file(dst).with_context(|| {
                format!("Failed to replace existing file {}", dst.display())
            })?;
            fs::copy(src, dst).with_context(|| {
                format!(
                    "Failed to copy {} to {} after removing existing destination",
                    src.display(),
                    dst.display()
                )
            })?;
            Ok(())
        }
        Err(err) => Err(err).with_context(|| {
            format!("Failed to copy {} to {}", src.display(), dst.display())
        }),
    }
}

/// Recursively copies a directory from `src` to `dst`.
fn copy_dir_recursive(
    src: &Path,
    dst: &Path,
    workspace_root_canon: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<()> {
    // Resolve symlinks safely: canonicalize the source and ensure it stays
    // inside the workspace. Track visited canonical paths to avoid cycles.
    let effective_src = symlink_in_dir(src, workspace_root_canon)?;

    let canonical_src = fs::canonicalize(&effective_src)
        .unwrap_or_else(|_| effective_src.clone());
    if !visited.insert(canonical_src.clone()) {
        return Ok(());
    }

    if canonical_src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(&canonical_src)? {
            let entry = entry?;
            let src_path = entry.path();
            let file_name = entry.file_name();
            if file_name == ".lock" {
                continue;
            }
            let dst_path = dst.join(&file_name);
            if fs::metadata(&src_path).map(|m| m.is_dir()).unwrap_or(false) {
                if src_path.ends_with("data/graph")
                    || src_path.ends_with("data/graph-bundles")
                    || src_path.ends_with("data/graph-checksums")
                    || src_path.ends_with("data/graph-inbox")
                    || src_path.ends_with("docs/reference-implementations")
                {
                    if (src_path.ends_with("data/graph-bundles")
                        || src_path.ends_with("data/graph-checksums")
                        || src_path.ends_with("data/graph-inbox")
                        || src_path.ends_with("docs/reference-implementations"))
                        && dst_path.is_dir()
                    {
                        fs::remove_dir_all(&dst_path)?;
                    }
                    continue;
                }
                copy_dir_recursive(
                    &src_path,
                    &dst_path,
                    workspace_root_canon,
                    visited,
                )?;
            } else {
                // For files (including symlink files), validate target before copying
                symlink_in_dir(&src_path, workspace_root_canon)?;
                if src_path.extension().and_then(|e| e.to_str())
                    == Some("ctbnodes")
                {
                    if dst_path.is_file() {
                        fs::remove_file(&dst_path)?;
                    }
                    continue;
                }
                if should_copy(&src_path, &dst_path) {
                    copy_file_replacing(&src_path, &dst_path)?;
                }
            }
        }
    } else {
        // single file
        symlink_in_dir(&canonical_src, workspace_root_canon)?;
        fs::create_dir_all(dst.parent().unwrap_or_else(|| Path::new(".")))?;
        if should_copy(&canonical_src, dst) {
            copy_file_replacing(&canonical_src, dst)?;
        }
    }
    Ok(())
}

fn sync_bundle_files_to_stage_dir(
    src_dir: &Path,
    dst_dir: &Path,
) -> Result<()> {
    fs::create_dir_all(dst_dir)
        .with_context(|| format!("Failed to create {}", dst_dir.display()))?;
    let mut expected_names = HashSet::new();
    if src_dir.is_dir() {
        for entry in fs::read_dir(src_dir)
            .with_context(|| format!("Failed to read {}", src_dir.display()))?
        {
            let entry = entry?;
            let src_path = entry.path();
            if !src_path.is_file() {
                continue;
            }
            if src_path.extension().and_then(|e| e.to_str()) != Some("ctbnbdl")
            {
                continue;
            }
            let Some(name) = src_path.file_name().and_then(|n| n.to_str())
            else {
                continue;
            };
            expected_names.insert(name.to_string());
            let dst_path = dst_dir.join(name);
            if !files_match(&src_path, &dst_path)? {
                fs::copy(&src_path, &dst_path).with_context(|| {
                    format!(
                        "Failed to copy {} to {}",
                        src_path.display(),
                        dst_path.display()
                    )
                })?;
            }
        }
    }
    for entry in fs::read_dir(dst_dir)
        .with_context(|| format!("Failed to read {}", dst_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            fs::remove_dir_all(&path)?;
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !expected_names.contains(name) {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

fn files_match(src: &Path, dst: &Path) -> Result<bool> {
    if !dst.is_file() {
        return Ok(false);
    }

    let src_metadata = fs::metadata(src)
        .with_context(|| format!("Failed to read {}", src.display()))?;
    let dst_metadata = fs::metadata(dst)
        .with_context(|| format!("Failed to read {}", dst.display()))?;
    if src_metadata.len() != dst_metadata.len() {
        return Ok(false);
    }

    let mut src_file = File::open(src)
        .with_context(|| format!("Failed to open {}", src.display()))?;
    let mut dst_file = File::open(dst)
        .with_context(|| format!("Failed to open {}", dst.display()))?;
    let mut src_buf = [0_u8; 8192];
    let mut dst_buf = [0_u8; 8192];

    loop {
        let src_read = src_file
            .read(&mut src_buf)
            .with_context(|| format!("Failed to read {}", src.display()))?;
        let dst_read = dst_file
            .read(&mut dst_buf)
            .with_context(|| format!("Failed to read {}", dst.display()))?;

        if src_read != dst_read {
            return Ok(false);
        }
        if src_read == 0 {
            return Ok(true);
        }
        if !src_buf
            .iter()
            .take(src_read)
            .eq(dst_buf.iter().take(dst_read))
        {
            return Ok(false);
        }
    }
}

fn reset_dir(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_dir_all(path)
            .with_context(|| format!("Failed to remove {}", path.display()))?;
    }
    fs::create_dir_all(path)
        .with_context(|| format!("Failed to create {}", path.display()))
}

fn ensure_parent_dir(path: &Path) -> Result<()> {
    let Some(parent) = path.parent() else {
        bail!("No parent directory for {}", path.display());
    };
    fs::create_dir_all(parent)
        .with_context(|| format!("Failed to create {}", parent.display()))
}

fn write_text_file(path: &Path, contents: &str) -> Result<()> {
    ensure_parent_dir(path)?;
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == contents {
            return Ok(());
        }
    }
    match fs::write(path, contents) {
        Ok(()) => Ok(()),
        Err(err)
            if (err.kind() == std::io::ErrorKind::PermissionDenied
                || err.raw_os_error() == Some(1))
                && path.is_file() =>
        {
            fs::remove_file(path).with_context(|| {
                format!("Failed to replace existing file {}", path.display())
            })?;
            fs::write(path, contents)
                .with_context(|| format!("Failed to write {}", path.display()))
        }
        Err(err) => Err(err)
            .with_context(|| format!("Failed to write {}", path.display())),
    }
}

fn normalize_relative_path(path: &Path) -> Result<String> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(part) => normalized.push(part),
            std::path::Component::CurDir => {}
            other => {
                bail!("Unsupported bundle path component: {other:?}");
            }
        }
    }
    Ok(normalized.to_string_lossy().replace('\\', "/"))
}

fn collect_bundle_entries(
    root: &Path,
    current: &Path,
    entries: &mut Vec<AssetBundleDiskSourceEntry>,
) -> Result<()> {
    for entry in fs::read_dir(current)
        .with_context(|| format!("Failed to read {}", current.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_bundle_entries(root, &path, entries)?;
            continue;
        }

        if path.file_name().and_then(|name| name.to_str()) == Some(".keep") {
            continue;
        }

        let relative = path.strip_prefix(root).with_context(|| {
            format!(
                "Failed to strip prefix {} from {}",
                root.display(),
                path.display()
            )
        })?;
        let path_string = normalize_relative_path(relative)?;
        let meta = entry.metadata()?;
        entries.push(AssetBundleDiskSourceEntry::new(
            path_string,
            &path,
            meta.len(),
        ));
    }

    Ok(())
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    let chars = b"0123456789abcdef";
    for byte in digest {
        let hi = usize::from(byte >> 4);
        let lo = usize::from(byte & 0x0f);
        if let (Some(&c1), Some(&c2)) = (chars.get(hi), chars.get(lo)) {
            out.push(char::from(c1));
            out.push(char::from(c2));
        }
    }
    out
}

fn get_or_compute_delta(
    base_path: &str,
    base_disk_path: &Path,
    target_disk_path: &Path,
    cache_dir: &Path,
) -> Result<(PathBuf, u64)> {
    let base_contents = fs::read(base_disk_path).with_context(|| {
        format!("Failed to read {}", base_disk_path.display())
    })?;
    let target_contents = fs::read(target_disk_path).with_context(|| {
        format!("Failed to read {}", target_disk_path.display())
    })?;

    let base_hash = compute_sha256_hex(&base_contents);
    let target_hash = compute_sha256_hex(&target_contents);
    let cache_file = cache_dir.join(format!("{base_hash}_{target_hash}.delta"));

    if cache_file.is_file() {
        if let Ok(meta) = fs::metadata(&cache_file) {
            return Ok((cache_file, meta.len()));
        }
    }

    let payload = asset_bundle_format::delta::encode_delta_payload(
        base_path,
        &base_contents,
        &target_contents,
    )?;
    let payload_len =
        u64::try_from(payload.len()).context("Delta payload too large")?;

    // Cache to disk
    let _ = fs::create_dir_all(cache_dir);
    let temp_file = cache_dir.join(format!(".{base_hash}_{target_hash}.tmp"));
    if fs::write(&temp_file, &payload).is_ok() {
        let _ = fs::rename(&temp_file, &cache_file);
    }

    Ok((cache_file, payload_len))
}

fn optimize_unicode_deltas(
    entries: &mut [AssetBundleDiskSourceEntry],
    cache_dir: &Path,
) -> Result<()> {
    let path_to_idx: HashMap<String, usize> = entries
        .iter()
        .enumerate()
        .map(|(idx, e)| (e.path.clone(), idx))
        .collect();

    let versions = [
        ("Unicode-15.0.0", "Unicode-15.1.0"),
        ("Unicode-15.1.0", "Unicode-16.0.0"),
        ("Unicode-16.0.0", "Unicode-17.0.0"),
    ];

    for (from_ver, to_ver) in versions {
        let from_prefix = format!("data/Unicode/{from_ver}/");
        let to_prefix = format!("data/Unicode/{to_ver}/");

        for i in 0..entries.len() {
            let (path, orig_len, target_disk_path) = match entries.get(i) {
                Some(e) => (e.path.clone(), e.size, e.disk_path.clone()),
                None => continue,
            };
            if !path.starts_with(&from_prefix) {
                continue;
            }

            let subpath = path.strip_prefix(&from_prefix).unwrap_or("");
            let direct_target = format!("{to_prefix}{subpath}");

            let base_path = if path_to_idx.contains_key(&direct_target) {
                Some(direct_target)
            } else if subpath.starts_with("Unihan/") {
                let unihan_nested = format!("{to_prefix}Unihan/{subpath}");
                if path_to_idx.contains_key(&unihan_nested) {
                    Some(unihan_nested)
                } else {
                    None
                }
            } else {
                None
            };

            let Some(base_path) = base_path else {
                continue;
            };

            let Some(&base_idx) = path_to_idx.get(&base_path) else {
                continue;
            };

            let base_disk_path = match entries.get(base_idx) {
                Some(e) => e.disk_path.clone(),
                None => continue,
            };

            let (delta_path, delta_len) = get_or_compute_delta(
                &base_path,
                &base_disk_path,
                &target_disk_path,
                cache_dir,
            )?;

            // Use delta if it achieves >= 5% savings (i.e. size < 95% of orig)
            if delta_len.saturating_mul(100) < orig_len.saturating_mul(95) {
                if let Some(target_entry) = entries.get_mut(i) {
                    target_entry.disk_path = delta_path;
                    target_entry.size = delta_len;
                    target_entry.flags = asset_bundle_format::ASSET_FLAG_DELTA;
                }
            }
        }
    }

    Ok(())
}

fn read_existing_asset_bundle_header(
    bundle_path: &Path,
) -> Result<Option<AssetBundleHeader>> {
    if !bundle_path.is_file() {
        return Ok(None);
    }

    let mut file = File::open(bundle_path)
        .with_context(|| format!("Failed to open {}", bundle_path.display()))?;
    let mut header_bytes =
        vec![0_u8; asset_bundle_format::RESOURCE_BUNDLE_HEADER_SIZE];
    match file.read_exact(&mut header_bytes) {
        Ok(()) => {}
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => {
            return Ok(None);
        }
        Err(err) => {
            return Err(err).with_context(|| {
                format!("Failed to read {}", bundle_path.display())
            });
        }
    }

    match asset_bundle_format::parse_asset_bundle_header(&header_bytes) {
        Ok(header) => Ok(Some(header)),
        Err(_) => Ok(None),
    }
}

fn write_resource_bundle(
    stage_dir: &Path,
    bundle_path: &Path,
) -> Result<(String, String)> {
    // Reason for fallback: non-UTF-8 or rootless bundle paths fall back to default bundle filename.
    let bundle_name = bundle_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("ctoolbox.rsrc");
    let verified_stamp_path =
        bundle_path.with_file_name(format!(".{bundle_name}.verified_stamp"));

    if bundle_path.is_file()
        && let Ok(meta) = fs::metadata(bundle_path)
        && let Ok(bundle_mtime) = meta.modified()
    {
        let stamp_mtime = fs::metadata(&verified_stamp_path)
            .and_then(|m| m.modified())
            .ok();
        let effective_mtime = match stamp_mtime {
            Some(sm) if sm > bundle_mtime => sm,
            _ => bundle_mtime,
        };
        // Reason for fallback: metadata traversal errors force a safe full bundle rebuild.
        if !is_any_file_newer(stage_dir, effective_mtime).unwrap_or(true)
            && let Some(existing_header) =
                read_existing_asset_bundle_header(bundle_path)?
        {
            let sha256_hex = asset_bundle_format::format_sha256_hex(
                &existing_header.content_sha256,
            );
            return Ok((existing_header.bundle_uuid.to_string(), sha256_hex));
        }
    }

    let mut entries = Vec::new();
    collect_bundle_entries(stage_dir, stage_dir, &mut entries)?;

    // Reason for fallback: relative stage paths without a `built` ancestor default to `built`.
    let cache_dir = stage_dir
        .ancestors()
        .find(|p| p.file_name() == Some(std::ffi::OsStr::new("built")))
        .unwrap_or_else(|| Path::new("built"))
        .join("cache/asset_deltas");

    optimize_unicode_deltas(&mut entries, &cache_dir)?;

    let existing_header = read_existing_asset_bundle_header(bundle_path)?;

    ensure_parent_dir(bundle_path)?;
    let temp_bundle_path =
        bundle_path.with_file_name(format!(".{bundle_name}.tmp_stream"));

    let custom_uuid = existing_header.as_ref().map(|h| h.bundle_uuid);
    let header =
        asset_bundle_format::write_asset_bundle_from_disk_entries_with_details(
            &entries,
            &temp_bundle_path,
            asset_bundle_format::RESOURCE_BUNDLE_VERSION,
            custom_uuid,
            None,
        )?;

    let sha256_hex =
        asset_bundle_format::format_sha256_hex(&header.content_sha256);

    if let Some(ref existing) = existing_header
        && existing.content_sha256 == header.content_sha256
    {
        let _ = fs::remove_file(&temp_bundle_path);
        fs::write(&verified_stamp_path, &sha256_hex).with_context(|| {
            format!(
                "Failed to update bundle verification stamp {}",
                verified_stamp_path.display()
            )
        })?;
        return Ok((existing.bundle_uuid.to_string(), sha256_hex));
    }

    fs::rename(&temp_bundle_path, bundle_path).with_context(|| {
        format!(
            "Failed to replace {} with {}",
            bundle_path.display(),
            temp_bundle_path.display()
        )
    })?;
    fs::write(&verified_stamp_path, &sha256_hex).with_context(|| {
        format!(
            "Failed to update bundle verification stamp {}",
            verified_stamp_path.display()
        )
    })?;

    Ok((header.bundle_uuid.to_string(), sha256_hex))
}

fn is_excluded_rust_doc_rel_path(rel_path: &Path) -> bool {
    let mut comps = rel_path.components();
    let Some(std::path::Component::Normal(first)) = comps.next() else {
        return false;
    };
    let first_str = first.to_string_lossy();
    if first == ".lock"
        || first == "search.index"
        || first == "ctb_formats_kaitai"
        || first_str.starts_with("ctb_wasm_sub")
        || first_str.starts_with("ctb_sub_std_")
    {
        return true;
    }
    if first == "src"
        && let Some(std::path::Component::Normal(second)) = comps.next()
        && (second == "ctb_formats_kaitai"
            || second.to_string_lossy().starts_with("ctb_wasm_sub")
            || second.to_string_lossy().starts_with("ctb_sub_std_"))
    {
        return true;
    }
    false
}

fn remove_path_any(path: &Path) -> Result<()> {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    if meta.file_type().is_dir() {
        fs::remove_dir_all(path)
            .with_context(|| format!("Failed to remove {}", path.display()))
    } else {
        fs::remove_file(path)
            .with_context(|| format!("Failed to remove {}", path.display()))
    }
}

fn prune_rust_docs_dir(
    src_root: &Path,
    dst_root: &Path,
    rel_dir: &Path,
    preserve_top_svg: bool,
) -> Result<()> {
    let dst_dir = dst_root.join(rel_dir);
    if !dst_dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&dst_dir)
        .with_context(|| format!("Failed to read {}", dst_dir.display()))?
    {
        let entry = entry?;
        let file_name = entry.file_name();
        let child_rel = rel_dir.join(&file_name);
        let child_dst = entry.path();
        if preserve_top_svg
            && rel_dir.as_os_str().is_empty()
            && file_name == "workspace-dependencies.generated.svg"
        {
            continue;
        }
        if is_excluded_rust_doc_rel_path(&child_rel) {
            remove_path_any(&child_dst)?;
            continue;
        }
        let child_src = src_root.join(&child_rel);
        let dst_is_dir = fs::symlink_metadata(&child_dst)
            .is_ok_and(|m| m.file_type().is_dir());
        if dst_is_dir {
            if child_src.is_dir() {
                prune_rust_docs_dir(
                    src_root,
                    dst_root,
                    &child_rel,
                    preserve_top_svg,
                )?;
            } else {
                remove_path_any(&child_dst)?;
            }
        } else if !child_src.is_file() {
            remove_path_any(&child_dst)?;
        }
    }
    Ok(())
}

fn copy_rust_docs_recursive(
    src_root: &Path,
    dst_root: &Path,
    rel_dir: &Path,
    workspace_root_canon: &Path,
    visited: &mut HashSet<PathBuf>,
) -> Result<()> {
    let current_src = src_root.join(rel_dir);
    let effective_src = symlink_in_dir(&current_src, workspace_root_canon)?;
    // Reason for fallback: paths whose filesystem canonicalization fails use their verified path directly.
    let canonical_src = fs::canonicalize(&effective_src)
        .unwrap_or_else(|_| effective_src.clone());
    if !visited.insert(canonical_src.clone()) {
        return Ok(());
    }
    if !canonical_src.is_dir() {
        return Ok(());
    }
    let current_dst = dst_root.join(rel_dir);
    fs::create_dir_all(&current_dst)?;
    for entry in fs::read_dir(&canonical_src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let child_rel = rel_dir.join(&file_name);
        let child_dst = dst_root.join(&child_rel);
        if is_excluded_rust_doc_rel_path(&child_rel) {
            remove_path_any(&child_dst)?;
            continue;
        }
        let child_src = entry.path();
        if fs::metadata(&child_src).is_ok_and(|m| m.is_dir()) {
            copy_rust_docs_recursive(
                src_root,
                dst_root,
                &child_rel,
                workspace_root_canon,
                visited,
            )?;
        } else {
            symlink_in_dir(&child_src, workspace_root_canon)?;
            if should_copy(&child_src, &child_dst) {
                copy_file_replacing(&child_src, &child_dst)?;
            }
        }
    }
    Ok(())
}

fn sync_rust_docs_dir(
    src_root: &Path,
    dst_root: &Path,
    workspace_root_canon: &Path,
    preserve_top_svg: bool,
) -> Result<()> {
    prune_rust_docs_dir(src_root, dst_root, Path::new(""), preserve_top_svg)?;
    let mut visited = HashSet::new();
    copy_rust_docs_recursive(
        src_root,
        dst_root,
        Path::new(""),
        workspace_root_canon,
        &mut visited,
    )
}

fn ensure_rust_docs_generated(
    project_root: &Path,
    workspace_root_canon: &Path,
) -> Result<PathBuf> {
    let target_doc_dir =
        project_root.join("target/x86_64-unknown-linux-musl/doc");
    let built_doc_dir = project_root.join("built/docs");

    let target_has_docs = target_doc_dir.join("index.html").is_file()
        || target_doc_dir.join("help.html").is_file();

    if target_has_docs {
        let _ = sync_rust_docs_dir(
            &target_doc_dir,
            &built_doc_dir,
            workspace_root_canon,
            true,
        );
        return Ok(built_doc_dir);
    }

    let built_has_docs = built_doc_dir.join("index.html").is_file()
        || built_doc_dir.join("help.html").is_file();

    if built_has_docs {
        return Ok(built_doc_dir);
    }

    bail!(
        "Rust documentation not found in {} or {}. Spawning cargo doc inside a build script is not allowed due to cargo target locks deadlocking. Please generate the documentation beforehand using: `./build --docs-only` or `cargo doc --workspace --exclude ctb-formats-kaitai --exclude ctb-wasm-substitutes --exclude ctb-sub-std-core --exclude ctb-sub-std-formats --exclude ctb-sub-std-renderer --exclude ctb-sub-std-runtime --no-deps --target=x86_64-unknown-linux-musl`",
        target_doc_dir.display(),
        built_doc_dir.display()
    );
}

fn copy_xkb_data(project_root: &Path, dst_root: &Path) -> Result<()> {
    let xkb_src_root = project_root
        .join("vendor")
        .join("x11")
        .join("c_src")
        .join("xkeyboard-config");
    if !xkb_src_root.is_dir() {
        println!(
            "cargo:warning=asset packer: missing {}; XKB data will not be bundled",
            xkb_src_root.display()
        );
        return Ok(());
    }

    let mut xkb_src_dir = None;
    for entry in fs::read_dir(&xkb_src_root)
        .with_context(|| format!("Failed to read {}", xkb_src_root.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if path.join("rules").is_dir() && path.join("symbols").is_dir() {
            xkb_src_dir = Some(path);
            break;
        }
    }

    let Some(xkb_src_dir) = xkb_src_dir else {
        println!(
            "cargo:warning=asset packer: xkeyboard-config source dir not found under {}; XKB data will not be bundled",
            xkb_src_root.display()
        );
        return Ok(());
    };

    let workspace_root_canon = fs::canonicalize(project_root)
        .unwrap_or_else(|_| project_root.to_path_buf());
    let mut visited = HashSet::new();

    for subdir in [
        "compat", "geometry", "keycodes", "rules", "symbols", "types",
    ] {
        let src = xkb_src_dir.join(subdir);
        if src.is_dir() {
            copy_dir_recursive(
                &src,
                &dst_root.join(subdir),
                &workspace_root_canon,
                &mut visited,
            )
            .with_context(|| format!("Failed to copy xkb dir {subdir}"))?;
        }
    }

    xkb_rules::generate_xkb_rules(dst_root)
        .context("Failed to generate XKB rules in staged asset tree")?;

    Ok(())
}

fn copy_nls_entry(src: &Path, dst: &Path) -> Result<()> {
    if src.is_dir() {
        let workspace_root_canon = fs::canonicalize(Path::new("."))
            .unwrap_or_else(|_| PathBuf::from("."));
        let mut visited = HashSet::new();

        fs::create_dir_all(dst)
            .with_context(|| format!("Failed to create {}", dst.display()))?;
        for entry in fs::read_dir(src)
            .with_context(|| format!("Failed to read {}", src.display()))?
        {
            let entry = entry?;
            let child_src = entry.path();
            let child_name = entry.file_name();
            let child_name = child_name.to_string_lossy();

            if child_name == "Makefile.am"
                || child_name == "Makefile.in"
                || child_name == "compose-check.pl"
                || child_name == "XI18N_OBJS"
            {
                continue;
            }

            let output_name = child_name
                .strip_suffix(".pre")
                .map_or_else(|| child_name.to_string(), ToOwned::to_owned);
            let child_dst = dst.join(output_name);
            if fs::symlink_metadata(&child_src)
                .map(|m| m.file_type().is_dir())
                .unwrap_or(false)
            {
                copy_dir_recursive(
                    &child_src,
                    &child_dst,
                    &workspace_root_canon,
                    &mut visited,
                )?;
            } else {
                symlink_in_dir(&child_src, &workspace_root_canon)?;
                fs::copy(&child_src, &child_dst)?;
            }
        }
        return Ok(());
    }

    ensure_parent_dir(dst)?;
    fs::copy(src, dst).with_context(|| {
        format!(
            "Failed to copy X11 locale asset {} to {}",
            src.display(),
            dst.display()
        )
    })?;
    Ok(())
}

fn copy_x11_nls_data(project_root: &Path, dst_root: &Path) -> Result<()> {
    let nls_src_root = project_root
        .join("vendor")
        .join("x11")
        .join("c_src")
        .join("libx11")
        .join("libX11-1.8.12")
        .join("nls");
    if !nls_src_root.is_dir() {
        println!(
            "cargo:warning=asset packer: missing {}; X11 locale data will not be bundled",
            nls_src_root.display()
        );
        return Ok(());
    }

    copy_nls_entry(&nls_src_root, dst_root)
}

fn copy_license_files(project_root: &Path, docs_dir: &Path) -> Result<()> {
    fs::create_dir_all(docs_dir)
        .with_context(|| format!("Failed to create {}", docs_dir.display()))?;
    for entry in fs::read_dir(project_root)? {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|value| value.to_str())
        else {
            continue;
        };
        if name.starts_with("LICENSE")
            || name.starts_with("TRADEMARKS")
            || name.starts_with("CHANGELOG")
        {
            let dest = docs_dir.join(name);
            if should_copy(&path, &dest) {
                copy_file_replacing(&path, &dest)?;
            }
        }
    }
    Ok(())
}

fn prune_stale_staged_docs(
    src_docs_dir: &Path,
    dst_docs_dir: &Path,
    is_top_level: bool,
) -> Result<()> {
    if !dst_docs_dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dst_docs_dir)
        .with_context(|| format!("Failed to read {}", dst_docs_dir.display()))?
    {
        let entry = entry?;
        let dst_path = entry.path();
        let file_name = entry.file_name();
        // Reason for fallback: non-UTF-8 entry names cannot match preserved ASCII top-level doc filenames
        let name_str = file_name.to_str().unwrap_or("");
        if is_top_level
            && (name_str == "lib"
                || name_str.starts_with("LICENSE")
                || name_str.starts_with("TRADEMARKS")
                || name_str.starts_with("CHANGELOG"))
        {
            continue;
        }
        if is_top_level && name_str == "reference-implementations" {
            if dst_path.is_dir() {
                fs::remove_dir_all(&dst_path)?;
            }
            continue;
        }
        let src_path = src_docs_dir.join(&file_name);
        if dst_path.is_dir() {
            if src_path.is_dir() {
                prune_stale_staged_docs(&src_path, &dst_path, false)?;
            } else {
                fs::remove_dir_all(&dst_path)?;
            }
        } else if !src_path.is_file() {
            fs::remove_file(&dst_path)?;
        }
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct RuntimeAssetsResult {
    asset_pack_uuid: String,
    asset_pack_sha256: String,
    v86_asset_pack_uuid: Option<String>,
    v86_asset_pack_sha256: Option<String>,
    system_graph_history_asset_pack_uuid: String,
    system_graph_history_asset_pack_sha256: String,
}

fn prepare_runtime_assets(
    project_root: &Path,
    options: &PrepareOptions,
) -> Result<RuntimeAssetsResult> {
    let runtime_assets = project_root.join("built/assets");
    fs::create_dir_all(&runtime_assets)?;

    let workspace_root_canon = fs::canonicalize(project_root)
        .unwrap_or_else(|_| project_root.to_path_buf());
    let mut visited = HashSet::new();

    copy_dir_recursive(
        &project_root.join("assets"),
        &runtime_assets,
        &workspace_root_canon,
        &mut visited,
    )
    .context("Failed to copy assets directory")?;

    let vendor_v86 = project_root.join("vendor/v86");
    if vendor_v86.is_dir() {
        let v86_dest = runtime_assets.join("web/vendor/v86");
        copy_dir_recursive(
            &vendor_v86,
            &v86_dest,
            &workspace_root_canon,
            &mut visited,
        )
        .context("Failed to copy vendor/v86 to runtime assets")?;
    }

    if let Ok(v86_out) =
        crate::v86_packer::ensure_v86_assets_built(project_root)
    {
        let v86_dest = runtime_assets.join("web/vendor/v86");
        let _ = copy_dir_recursive(
            &v86_out,
            &v86_dest,
            &workspace_root_canon,
            &mut visited,
        );
    }
    prune_stale_staged_docs(
        &project_root.join("docs"),
        &runtime_assets.join("docs"),
        true,
    )
    .context("Failed to prune stale staged docs")?;
    copy_dir_recursive(
        &project_root.join("docs"),
        &runtime_assets.join("docs"),
        &workspace_root_canon,
        &mut visited,
    )
    .context("Failed to copy docs directory")?;
    // Remove any stale reference-implementations directory from prior builds.
    let ref_impls_dir = runtime_assets.join("docs/reference-implementations");
    if ref_impls_dir.is_dir() {
        fs::remove_dir_all(&ref_impls_dir)?;
    }
    copy_license_files(project_root, &runtime_assets.join("docs"))?;
    let input_graph_dir = project_root.join("assets/data/graph");
    let graph_bundles_dir =
        project_root.join(crate::ctbnbdl::GRAPH_BUNDLES_REL_PATH);
    let live_split_dir =
        graph_bundles_dir.join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR);
    let history_split_dir = graph_bundles_dir
        .join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR);
    let journal_exists = project_root
        .join(crate::ctbnbdl::GRAPH_JOURNAL_REL_PATH)
        .is_file();
    if journal_exists
        && crate::ctbnbdl::recover_pending_graph_journal(
            project_root,
            None,
            true,
        )
        .context(
            "Failed to inspect .ctbnbdl bundle refresh status during asset preparation",
        )?
    {
        crate::ctbnbdl::recover_pending_graph_journal(
            project_root,
            None,
            false,
        )
        .context(
            "Failed to refresh .ctbnbdl bundles and graph journal during asset preparation",
        )?;
    }
    let bundles_already_verified = live_split_dir.is_dir()
        && history_split_dir.is_dir()
        && journal_exists
        && crate::ctbnbdl::load_graph_nodes_from_dir(&input_graph_dir).is_ok();
    if !bundles_already_verified {
        let framing_dcs =
            crate::dc_codegen::resolve_ctbnbdl_framing_dcs(&input_graph_dir)
                .context(
                    "Failed to resolve .ctbnbdl framing Dcs from system graph",
                )?;
        crate::ctbnbdl::compile_graph_bundles_from_ctbnodes_dir(
            &input_graph_dir,
            &graph_bundles_dir,
            framing_dcs,
        )
        .context("Failed to compile assets/data/graph/*.ctbnodes into assets/data/graph-bundles/ and split/")?;
    }
    let runtime_graph_dir = runtime_assets.join("data/graph");
    let runtime_graph_system_dir = runtime_graph_dir.join("system");
    if runtime_graph_system_dir.is_dir() {
        fs::remove_dir_all(&runtime_graph_system_dir)?;
    }
    sync_bundle_files_to_stage_dir(
        &graph_bundles_dir
            .join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_LIVE_SUBDIR),
        &runtime_graph_dir,
    )
    .context("Failed to stage live .ctbnbdl bundles into runtime assets")?;
    let history_stage_dir =
        project_root.join("built/system_graph_history_assets");
    sync_bundle_files_to_stage_dir(
        &graph_bundles_dir
            .join(crate::ctbnbdl::GRAPH_BUNDLES_SPLIT_HISTORY_SUBDIR),
        &history_stage_dir.join("data/graph/system"),
    )
    .context(
        "Failed to stage inactive system graph history .ctbnbdl bundles",
    )?;
    let (
        system_graph_history_asset_pack_uuid,
        system_graph_history_asset_pack_sha256,
    ) = write_resource_bundle(
        &history_stage_dir,
        &project_root.join("built/system_graph_history.rsrc"),
    )
    .context("Failed to package built/system_graph_history.rsrc")?;

    if options.include_rust_docs {
        let rust_doc_src =
            ensure_rust_docs_generated(project_root, &workspace_root_canon)?;
        sync_rust_docs_dir(
            &rust_doc_src,
            &runtime_assets.join("docs/lib"),
            &workspace_root_canon,
            false,
        )
        .context("Failed to copy library documentation")?;
    } else {
        let target_doc_dir =
            project_root.join("target/x86_64-unknown-linux-musl/doc");
        if target_doc_dir.join("index.html").is_file()
            || target_doc_dir.join("help.html").is_file()
        {
            let built_doc_dir = project_root.join("built/docs");
            let _ = sync_rust_docs_dir(
                &target_doc_dir,
                &built_doc_dir,
                &workspace_root_canon,
                true,
            );
        }

        if options.write_debug_stubs {
            let lib_docs = runtime_assets.join("docs/lib");
            let stub_index = lib_docs.join("ctoolbox/index.html");
            let stub_up_to_date = stub_index.is_file()
                && fs::read_to_string(&stub_index)
                    .is_ok_and(|s| s == DEBUG_LIBRARY_DOCS_STUB)
                && fs::read_dir(&lib_docs).is_ok_and(|rd| {
                    rd.filter_map(std::result::Result::ok)
                        .all(|e| e.file_name() == "ctoolbox")
                });
            if !stub_up_to_date {
                if lib_docs.is_dir() {
                    fs::remove_dir_all(&lib_docs)?;
                }
                write_text_file(&stub_index, DEBUG_LIBRARY_DOCS_STUB)?;
            }
        }
    }

    let ts_built_tar = project_root.join("vendor/TypeScript-built.tar");
    if ts_built_tar.is_file() {
        let ts_dest = runtime_assets.join("TypeScript-built.tar");
        if should_copy(&ts_built_tar, &ts_dest) {
            copy_file_replacing(&ts_built_tar, &ts_dest).context(
                "Failed to copy TypeScript-built.tar to asset staging",
            )?;
        }
    }

    let v86_images_vendor = project_root.join("vendor/v86_images");
    let guix_fs_json = v86_images_vendor.join("guix/guix-fs.json");
    let guix_initrd = project_root.join("built/guix_posix_initrd.cpio.gz");

    let skip_v86_rsrc = std::env::var_os("CTB_SKIP_V86_RSRC").is_some();
    let rebuild_requested = std::env::var("REBUILD_V86_IMAGES")
        .map(|v| v == "1" || v == "true")
        .unwrap_or(false);

    if !skip_v86_rsrc && (!guix_fs_json.is_file() || rebuild_requested) {
        let script = project_root.join("scripts/guix/build-v86-guix-image.sh");
        if script.is_file() {
            println!("cargo:warning=Building Guix v86 OS image...");
            let status = Command::new(&script)
                .current_dir(project_root)
                .status()
                .with_context(|| {
                    format!("Failed to execute {}", script.display())
                })?;
            if !status.success() {
                bail!("Guix v86 image build failed with status {status}");
            }
        }
    }

    let initrd_rs_src =
        project_root.join("hosts/main/src/v86_posix_init/v86_posix_init.rs");
    let v86_packer_src = project_root.join("hosts/main/src/build_support/v86_packer.rs");
    let initrd_out_of_date = !guix_initrd.is_file()
        || is_file_older(&guix_initrd, &guix_fs_json)
        || is_file_older(&guix_initrd, &initrd_rs_src)
        || is_file_older(&guix_initrd, &v86_packer_src);

    if guix_fs_json.is_file() && (initrd_out_of_date || rebuild_requested) {
        let rustc_has_i586 = Command::new("rustc")
            .args([
                "--target",
                "i586-unknown-linux-gnu",
                "--print",
                "target-libdir",
            ])
            .output()
            .is_ok_and(|out| out.status.success());
        ensure_parent_dir(&guix_initrd)?;
        if rustc_has_i586 {
            println!("cargo:warning=Building Guix POSIX initrd...");
            crate::v86_packer::build_custom_initrd(&guix_fs_json, &guix_initrd)
                .context("Failed to build Guix POSIX initrd")?;
        } else {
            let vendor_initrd =
                v86_images_vendor.join("guix/guix_posix_initrd.cpio.gz");
            if vendor_initrd.is_file() {
                println!(
                    "cargo:warning=rustc target i586-unknown-linux-gnu unavailable; copying prebuilt {}",
                    vendor_initrd.display()
                );
                fs::copy(&vendor_initrd, &guix_initrd).with_context(|| {
                    format!("Failed to copy {}", vendor_initrd.display())
                })?;
            }
        }
    }

    if guix_initrd.is_file() {
        let initrd_dest_in_app_bundle = runtime_assets
            .join("vendor/v86_images/guix/guix_posix_initrd.cpio.gz");
        ensure_parent_dir(&initrd_dest_in_app_bundle)?;
        if should_copy(&guix_initrd, &initrd_dest_in_app_bundle) {
            copy_file_replacing(&guix_initrd, &initrd_dest_in_app_bundle)
                .context(
                    "Failed to copy guix_posix_initrd.cpio.gz to runtime asset staging",
                )?;
        }
    }

    let dest_rsrc = project_root.join("built/v86_images.rsrc");
    let v86_rsrc_vendor = project_root.join("vendor/v86_images.rsrc");
    if v86_rsrc_vendor.is_file() {
        let _ = fs::remove_file(&v86_rsrc_vendor);
    }

    let dest_rsrc_mtime =
        fs::metadata(&dest_rsrc).and_then(|m| m.modified()).ok();

    let rsrc_out_of_date = !dest_rsrc.is_file()
        || is_file_older(&dest_rsrc, &guix_fs_json)
        || dest_rsrc_mtime.is_none_or(|t| {
            is_any_file_newer(&v86_images_vendor, t).unwrap_or(true)
        });

    if !skip_v86_rsrc
        && (rsrc_out_of_date || rebuild_requested)
        && v86_images_vendor.is_dir()
    {
        println!(
            "cargo:warning=Packaging v86 images into built/v86_images.rsrc..."
        );
        ensure_parent_dir(&dest_rsrc)?;
        crate::v86_packer::pack_v86_rsrc(&v86_images_vendor, &dest_rsrc)?;
    }

    let mut v86_asset_pack_uuid = None;
    let mut v86_asset_pack_sha256 = None;
    if let Some(hdr) = read_existing_asset_bundle_header(&dest_rsrc)? {
        v86_asset_pack_uuid = Some(hdr.bundle_uuid.to_string());
        v86_asset_pack_sha256 =
            Some(asset_bundle_format::format_sha256_hex(&hdr.content_sha256));
    }

    let (asset_pack_uuid, asset_pack_sha256) = write_resource_bundle(
        &runtime_assets,
        &project_root.join("built/ctoolbox.rsrc"),
    )?;

    Ok(RuntimeAssetsResult {
        asset_pack_uuid,
        asset_pack_sha256,
        v86_asset_pack_uuid,
        v86_asset_pack_sha256,
        system_graph_history_asset_pack_uuid,
        system_graph_history_asset_pack_sha256,
    })
}

fn prepare_minimal_assets(project_root: &Path) -> Result<()> {
    let built_dir = project_root.join("built");
    fs::create_dir_all(&built_dir)
        .with_context(|| format!("Failed to create {}", built_dir.display()))?;

    let lock_path = built_dir.join("minimal-assets.lock");
    let lock_file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(&lock_path)
        .context("Failed to open minimal-assets lock file")?;

    lock_file
        .lock_exclusive()
        .context("Failed to lock minimal-assets lock file")?;

    let x11_assets_root = project_root.join("built/minimal-assets/x11");
    let xkb_dir = x11_assets_root.join("xkb");
    let nls_dir = x11_assets_root.join("nls");

    if xkb_dir.join("rules/base").is_file()
        && xkb_dir.join("rules/evdev").is_file()
        && nls_dir.join("compose.dir").is_file()
    {
        if let Ok(out_meta) = fs::metadata(xkb_dir.join("rules/base")) {
            if let Ok(out_mtime) = out_meta.modified() {
                let xkb_src_root = project_root
                    .join("vendor")
                    .join("x11")
                    .join("c_src")
                    .join("xkeyboard-config");
                let nls_src_root = project_root
                    .join("vendor")
                    .join("x11")
                    .join("c_src")
                    .join("libx11")
                    .join("libX11-1.8.12")
                    .join("nls");

                let check_needed = || -> Result<bool> {
                    if is_any_file_newer(&xkb_src_root, out_mtime)? {
                        return Ok(true);
                    }
                    if is_any_file_newer(&nls_src_root, out_mtime)? {
                        return Ok(true);
                    }
                    Ok(false)
                };

                if let Ok(false) = check_needed() {
                    lock_file.unlock().ok();
                    return Ok(());
                }
            }
        }
    }

    reset_dir(&x11_assets_root)?;
    copy_xkb_data(project_root, &xkb_dir)?;
    copy_x11_nls_data(project_root, &nls_dir)?;

    lock_file.unlock().ok();
    Ok(())
}

fn is_any_file_newer(dir: &Path, time: std::time::SystemTime) -> Result<bool> {
    if !dir.is_dir() {
        return Ok(false);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if is_any_file_newer(&path, time)? {
                return Ok(true);
            }
        } else if path.is_file() {
            if let Ok(meta) = fs::metadata(&path) {
                if let Ok(mtime) = meta.modified() {
                    if mtime > time {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}

/// Public helper for build scripts that need minimal x11 assets available at
/// compile time. This exposes the internal functionality used by the main
/// build path so build.rs scripts can ensure the `built/minimal-assets/x11`
/// tree is present before rustc expands `include_dir!` macros.
pub fn ensure_minimal_assets_for_build_rs(project_root: &Path) -> Result<()> {
    prepare_minimal_assets(project_root)
}

/// Note: This is no longer used. Its responsibility have been taken over by the deploy script, which builds the source archive with the appropriate commit hash and such in the filename. We keep it around for now since it might come in handy if I can reduce the size of vendored dependencies again, but it may be removed in the future.
fn prepare_source_archive(
    project_root: &Path,
    options: &PrepareOptions,
) -> Result<()> {
    let src_dir = project_root.join("built/src");
    fs::create_dir_all(&src_dir)
        .with_context(|| format!("Failed to create {}", src_dir.display()))?;

    if options.archive_source {
        let status = Command::new("git")
            .current_dir(project_root.join("vendor"))
            .args(["archive", "--format=tar", "HEAD", "-o", "vendor.tar"])
            .status()
            .context("Failed to run git archive")?;

        if !status.success() {
            bail!("git vendor archive failed with status: {status}");
        }

        let status = Command::new("git")
            .current_dir(project_root)
            .args([
                "archive",
                "--format=tar",
                "--add-file=vendor/vendor.tar",
                "HEAD",
                "-o",
                "built/src/src.tar",
            ])
            .status()
            .context("Failed to run git archive")?;

        if !status.success() {
            bail!("git archive failed with status: {status}");
        }
    } else if options.write_debug_stubs {
        write_text_file(
            &src_dir.join("src.tar.gz"),
            DEBUG_SOURCE_ARCHIVE_STUB,
        )?;
    }

    Ok(())
}

/// Acquires an exclusive lock on the build directory and prepares assets.
pub fn prepare_assets(
    manifest_dir: &Path,
    options: &PrepareOptions,
) -> Result<PreparedAssets> {
    let project_root = manifest_dir;
    let lock_path = project_root.join(".build.lock");
    let lock_file = File::create(&lock_path).with_context(|| {
        format!("Failed to create lock file at {}", lock_path.display())
    })?;

    lock_file
        .lock_exclusive()
        .context("Failed to acquire exclusive lock on build directory")?;

    prepare_assets_inner(project_root, options)
}

fn prepare_assets_inner(
    project_root: &Path,
    options: &PrepareOptions,
) -> Result<PreparedAssets> {
    fs::create_dir_all(project_root.join("built")).with_context(|| {
        format!("Failed to create {}", project_root.join("built").display())
    })?;

    let mut prepared = PreparedAssets::default();

    if options.prepare_runtime_bundle {
        let result = prepare_runtime_assets(project_root, options)?;
        prepared.asset_pack_uuid = Some(result.asset_pack_uuid);
        prepared.asset_pack_sha256 = Some(result.asset_pack_sha256);
        prepared.v86_asset_pack_uuid = result.v86_asset_pack_uuid;
        prepared.v86_asset_pack_sha256 = result.v86_asset_pack_sha256;
        prepared.system_graph_history_asset_pack_uuid =
            Some(result.system_graph_history_asset_pack_uuid);
        prepared.system_graph_history_asset_pack_sha256 =
            Some(result.system_graph_history_asset_pack_sha256);
    }
    if options.prepare_minimal_assets {
        prepare_minimal_assets(project_root)?;
    }
    prepare_source_archive(project_root, options)?;

    Ok(prepared)
}

/// Prints `cargo:rerun-if-changed` directives for asset-related paths.
pub fn print_rerun_directives(manifest_dir: &Path) -> Result<()> {
    let project_root = manifest_dir;

    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("assets").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("docs").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("build.rs").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("build").display()
    );
    let built_docs_dir = project_root.join("built").join("docs");
    if built_docs_dir.is_dir() {
        println!("cargo:rerun-if-changed={}", built_docs_dir.display());
    }
    println!("cargo:rerun-if-env-changed=PROFILE");
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        // Debug builds never embed Rust docs (`include_rust_docs = is_release && !skip_docs`),
        // so toggling CTB_SKIP_DOCS during `./lint --quick` must not invalidate debug builds.
        println!("cargo:rerun-if-env-changed=CTB_SKIP_DOCS");
    }
    println!("cargo:rerun-if-env-changed=CTB_SKIP_V86_RSRC");
    println!("cargo:rerun-if-env-changed=REBUILD_V86_IMAGES");
    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("built").join("v86_out").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root.join("vendor").join("v86_images").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("src")
            .join("v86_posix_init")
            .join("v86_posix_init.rs")
            .display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("src")
            .join("build_support")
            .join("v86_packer.rs")
            .display()
    );

    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("vendor")
            .join("TypeScript-built.tar")
            .display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("vendor")
            .join("x11")
            .join("c_src")
            .join("xkeyboard-config")
            .display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("vendor")
            .join("x11")
            .join("c_src")
            .join("libx11")
            .join("libX11-1.8.12")
            .join("nls")
            .display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        project_root
            .join("vendor")
            .join("v86")
            .join("gen")
            .join("x86_table.js")
            .display()
    );
    Ok(())
}

fn is_file_older(target: &Path, reference: &Path) -> bool {
    let Ok(target_meta) = fs::metadata(target) else {
        return true;
    };
    let Ok(ref_meta) = fs::metadata(reference) else {
        return false;
    };
    match (target_meta.modified(), ref_meta.modified()) {
        (Ok(t_mtime), Ok(r_mtime)) => t_mtime < r_mtime,
        _ => false,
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

    #[test]
    fn test_write_resource_bundle_streaming() -> Result<()> {
        let temp_dir = std::env::temp_dir().join("ctb_test_asset_packer");
        if temp_dir.is_dir() {
            let _ = fs::remove_dir_all(&temp_dir);
        }
        let stage_dir = temp_dir.join("stage");
        fs::create_dir_all(stage_dir.join("subdir"))?;
        fs::write(stage_dir.join("hello.txt"), b"Hello World")?;
        fs::write(
            stage_dir.join("subdir/nested.bin"),
            b"Binary Content 12345",
        )?;

        let bundle_path = temp_dir.join("test.rsrc");
        let (uuid1, sha1) = write_resource_bundle(&stage_dir, &bundle_path)?;

        assert!(bundle_path.is_file());
        assert!(!uuid1.is_empty());
        assert_eq!(sha1.len(), 64);

        // Header should match
        let header = read_existing_asset_bundle_header(&bundle_path)?
            .expect("header should exist");
        assert_eq!(header.bundle_uuid.to_string(), uuid1);

        // Calling again without changes should return cached uuid and sha
        let (uuid2, sha2) = write_resource_bundle(&stage_dir, &bundle_path)?;
        assert_eq!(uuid1, uuid2);
        assert_eq!(sha1, sha2);

        let bundle_file = File::options().write(true).open(&bundle_path)?;
        // Reason for fallback: on filesystems that preallocate, have limited disk space (<5GB free),
        // or enforce a <5GB maximum file size (such as 4.4BSD UFS returning EFBIG on Rhapsody 5.3),
        // setting 5GB file length may fail with StorageFull, EFBIG, or Windows error 112.
        let set_res = bundle_file.set_len(5_000_000_000);
        let len_set = match set_res {
            Ok(()) => true,
            Err(e)
                if e.kind() == std::io::ErrorKind::StorageFull
                    || e.raw_os_error() == Some(112)
                    || e.raw_os_error() == Some(27) =>
            {
                bundle_file.set_len(100_000).is_ok()
            }
            Err(e) => return Err(e.into()),
        };
        if len_set {
            let large_header = read_existing_asset_bundle_header(&bundle_path)?
                .context("large bundle header should exist")?;
            assert_eq!(large_header.bundle_uuid, header.bundle_uuid);
            assert_eq!(large_header.content_sha256, header.content_sha256);
        }

        let invalid_bundle = temp_dir.join("invalid.rsrc");
        assert!(read_existing_asset_bundle_header(&invalid_bundle)?.is_none());
        fs::write(&invalid_bundle, b"short")?;
        assert!(read_existing_asset_bundle_header(&invalid_bundle)?.is_none());
        fs::write(
            &invalid_bundle,
            vec![0_u8; asset_bundle_format::RESOURCE_BUNDLE_HEADER_SIZE],
        )?;
        assert!(read_existing_asset_bundle_header(&invalid_bundle)?.is_none());

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_copy_dir_recursive_skips_reference_implementations() -> Result<()> {
        let temp_dir = std::env::temp_dir()
            .join(format!("ctb_test_copy_docs_{}", std::process::id()));
        if temp_dir.is_dir() {
            fs::remove_dir_all(&temp_dir)?;
        }
        let src_docs = temp_dir.join("docs");
        let dst_docs = temp_dir.join("built/assets/docs");
        fs::create_dir_all(src_docs.join("reference-implementations/demo"))?;
        fs::create_dir_all(src_docs.join("guides"))?;
        fs::write(src_docs.join("guides/intro.md"), b"# Intro\n")?;
        fs::write(
            src_docs.join("reference-implementations/demo/ref.txt"),
            b"do not stage",
        )?;

        // Seed stale destination copies to verify cleanup on incremental runs.
        fs::create_dir_all(dst_docs.join("reference-implementations"))?;
        fs::write(
            dst_docs.join("reference-implementations/stale.txt"),
            b"stale",
        )?;
        fs::create_dir_all(dst_docs.join("chats"))?;
        fs::write(dst_docs.join("chats/old.md"), b"moved to notes")?;
        fs::write(dst_docs.join("mvp-roadmap.md"), b"moved to notes")?;
        fs::create_dir_all(dst_docs.join("lib/ctoolbox"))?;
        fs::write(dst_docs.join("lib/ctoolbox/index.html"), b"<html/>")?;
        fs::write(dst_docs.join("CHANGELOG.md"), b"# Changelog\n")?;
        fs::write(src_docs.join(".lock"), b"")?;

        let canon_root = fs::canonicalize(&temp_dir)?;
        let mut visited = HashSet::new();
        prune_stale_staged_docs(&src_docs, &dst_docs, true)?;
        copy_dir_recursive(&src_docs, &dst_docs, &canon_root, &mut visited)?;

        assert!(dst_docs.join("guides/intro.md").is_file());
        assert!(!dst_docs.join("reference-implementations").exists());
        assert!(!dst_docs.join("chats").exists());
        assert!(!dst_docs.join("mvp-roadmap.md").exists());
        assert!(!dst_docs.join(".lock").exists());
        assert!(dst_docs.join("lib/ctoolbox/index.html").is_file());
        assert!(dst_docs.join("CHANGELOG.md").is_file());

        fs::remove_dir_all(&temp_dir)?;
        Ok(())
    }

    #[test]
    fn test_copy_dir_recursive_skips_graph_checksums() -> Result<()> {
        let temp_dir = std::env::temp_dir().join(format!(
            "ctb_test_copy_graph_checksums_{}",
            std::process::id()
        ));
        if temp_dir.is_dir() {
            fs::remove_dir_all(&temp_dir)?;
        }
        let src_assets = temp_dir.join("assets");
        let dst_assets = temp_dir.join("built/assets");
        fs::create_dir_all(src_assets.join("data/graph-checksums"))?;
        fs::write(
            src_assets.join("data/graph-checksums/85899_34592.sha256"),
            b"deadbeef\n",
        )?;
        fs::create_dir_all(src_assets.join("data/graph-inbox/allocated"))?;
        fs::write(
            src_assets.join("data/graph-inbox/graph.lock"),
            b"canary\n",
        )?;
        fs::write(
            src_assets.join("data/graph-inbox/allocated/graph-journal.jsonl"),
            b"{}\n",
        )?;
        fs::create_dir_all(src_assets.join("data/other"))?;
        fs::write(src_assets.join("data/other/keep.txt"), b"keep\n")?;

        // Seed stale destination copy to verify cleanup on incremental runs.
        fs::create_dir_all(dst_assets.join("data/graph-checksums"))?;
        fs::write(
            dst_assets.join("data/graph-checksums/stale.sha256"),
            b"stale\n",
        )?;
        fs::create_dir_all(dst_assets.join("data/graph-inbox/allocated"))?;
        fs::write(
            dst_assets.join("data/graph-inbox/allocated/graph-journal.jsonl"),
            b"stale\n",
        )?;

        let canon_root = fs::canonicalize(&temp_dir)?;
        let mut visited = HashSet::new();
        copy_dir_recursive(&src_assets, &dst_assets, &canon_root, &mut visited)?;

        assert!(dst_assets.join("data/other/keep.txt").is_file());
        assert!(!dst_assets.join("data/graph-checksums").exists());
        assert!(!dst_assets.join("data/graph-inbox").exists());

        fs::remove_dir_all(&temp_dir)?;
        Ok(())
    }

    #[test]
    fn test_sync_rust_docs_omits_search_index_kaitai_and_wasm_substitutes()
    -> Result<()> {
        let temp_dir = std::env::temp_dir()
            .join(format!("ctb_test_rust_docs_{}", std::process::id()));
        if temp_dir.is_dir() {
            fs::remove_dir_all(&temp_dir)?;
        }
        let target_doc = temp_dir.join("target/doc");
        let built_doc = temp_dir.join("built/docs");
        let lib_doc = temp_dir.join("built/assets/docs/lib");

        // Populate source doc output including excluded directories.
        fs::create_dir_all(target_doc.join("ctoolbox"))?;
        fs::write(target_doc.join("help.html"), b"<html/>")?;
        fs::write(target_doc.join("ctoolbox/index.html"), b"<html/>")?;
        fs::create_dir_all(target_doc.join("src/ctoolbox"))?;
        fs::write(target_doc.join("src/ctoolbox/lib.rs.html"), b"<html/>")?;
        fs::create_dir_all(target_doc.join("search.index/entry"))?;
        fs::write(target_doc.join("search.index/root.js"), b"index")?;
        fs::create_dir_all(target_doc.join("ctb_formats_kaitai"))?;
        fs::write(target_doc.join("ctb_formats_kaitai/index.html"), b"kaitai")?;
        fs::create_dir_all(target_doc.join("src/ctb_formats_kaitai"))?;
        fs::write(
            target_doc.join("src/ctb_formats_kaitai/kaitai.rs.html"),
            b"kaitai-src",
        )?;
        fs::create_dir_all(target_doc.join("ctb_wasm_substitutes"))?;
        fs::write(
            target_doc.join("ctb_wasm_substitutes/index.html"),
            b"wasm-sub",
        )?;
        fs::create_dir_all(target_doc.join("src/ctb_wasm_substitutes"))?;
        fs::write(
            target_doc
                .join("src/ctb_wasm_substitutes/wasm_substitutes.rs.html"),
            b"wasm-sub-src",
        )?;

        // Seed stale excluded directories and preserved SVG in destinations.
        fs::create_dir_all(built_doc.join("search.index"))?;
        fs::write(built_doc.join("search.index/stale.js"), b"stale")?;
        fs::create_dir_all(built_doc.join("ctb_formats_kaitai"))?;
        fs::write(
            built_doc.join("workspace-dependencies.generated.svg"),
            b"<svg/>",
        )?;
        fs::create_dir_all(lib_doc.join("search.index"))?;
        fs::write(lib_doc.join("search.index/stale.js"), b"stale")?;
        fs::create_dir_all(lib_doc.join("src/ctb_wasm_substitutes"))?;
        fs::write(
            lib_doc.join("src/ctb_wasm_substitutes/old.rs.html"),
            b"stale",
        )?;
        fs::create_dir_all(lib_doc.join("removed_crate"))?;
        fs::write(lib_doc.join("removed_crate/index.html"), b"stale")?;

        let canon_root = fs::canonicalize(&temp_dir)?;
        sync_rust_docs_dir(&target_doc, &built_doc, &canon_root, true)?;
        sync_rust_docs_dir(&built_doc, &lib_doc, &canon_root, false)?;

        for dir in [&built_doc, &lib_doc] {
            assert!(dir.join("help.html").is_file());
            assert!(dir.join("ctoolbox/index.html").is_file());
            assert!(dir.join("src/ctoolbox/lib.rs.html").is_file());
            assert!(dir.join("workspace-dependencies.generated.svg").is_file());
            assert!(!dir.join("search.index").exists());
            assert!(!dir.join("ctb_formats_kaitai").exists());
            assert!(!dir.join("src/ctb_formats_kaitai").exists());
            assert!(!dir.join("ctb_wasm_substitutes").exists());
            assert!(!dir.join("src/ctb_wasm_substitutes").exists());
        }
        assert!(!lib_doc.join("removed_crate").exists());

        fs::remove_dir_all(&temp_dir)?;
        Ok(())
    }
}
