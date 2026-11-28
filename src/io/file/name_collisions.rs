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

//! Collision detection and dependency ordering for directory copy items.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::apple_single_double::{
    APPLESINGLE_MAGIC_BE, APPLESINGLE_MAGIC_LE, AppleDoubleStyle,
    AppleReadOptions, AppleSingleExtension, AppleWriteMode, get_companion_path,
    split_windows_ads_companion_bytes,
};
use crate::traversal::DirEntryItem;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Inspects a candidate source file to determine if it is a valid AppleSingle file
/// that should have its extension stripped on read.
fn is_valid_apple_single_with_ext(
    path: &Path,
    extension: AppleSingleExtension,
) -> bool {
    if path
        .file_name()
        .and_then(|name| extension.strip_from_name(name))
        .is_none()
    {
        return false;
    }

    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    use std::io::Read;
    let mut header = [0u8; 4];
    if file.read_exact(&mut header).is_err() {
        return false;
    }
    let Ok(magic_arr) = <[u8; 4]>::try_from(&header[..4]) else {
        return false;
    };
    let magic = u32::from_be_bytes(magic_arr);
    magic == APPLESINGLE_MAGIC_BE || magic == APPLESINGLE_MAGIC_LE
}

/// Planned destination and companion path information for a directory entry.
#[derive(Debug, Clone)]
pub struct PlannedItemAction {
    /// Original sequential index in the directory listing.
    pub original_index: usize,
    /// The directory entry item.
    pub entry: DirEntryItem,
    /// Effective base filename after read stripping or write extension formatting.
    pub effective_dest_name: OsString,
    /// Planned destination path.
    pub dest_path: PathBuf,
    /// Planned companion path if AppleDouble writing is enabled.
    pub companion_path: Option<PathBuf>,
}

/// Validates a list of directory entries for destination target and companion collisions,
/// and returns the entries topologically sorted by dependencies so that any file whose
/// destination path matches another file's source path is processed after that source file.
pub fn validate_and_order_directory_entries(
    entries: Vec<DirEntryItem>,
    curr_src: &Path,
    curr_tgt: &Path,
    tgt_root: &Path,
    dir_rel: &Path,
    read_options: &AppleReadOptions,
    write_mode: AppleWriteMode,
    write_ext: AppleSingleExtension,
) -> Result<Vec<DirEntryItem>> {
    if entries.is_empty() {
        return Ok(entries);
    }

    let mut planned_actions = Vec::with_capacity(entries.len());

    for (idx, item) in entries.into_iter().enumerate() {
        let entry_name = item.file_name.clone();
        let src_path = curr_src.join(&item.file_name);

        // 1. Determine read-stripped name if AppleSingle decode is enabled
        let mut base_name = entry_name.clone();
        if !item.is_dir && !item.is_symlink {
            if read_options.read_apple_single_as
                && is_valid_apple_single_with_ext(
                    &src_path,
                    AppleSingleExtension::As,
                )
            {
                if let Some(name) =
                    AppleSingleExtension::As.strip_from_name(&base_name)
                {
                    base_name = name.to_os_string();
                }
            } else if read_options.read_apple_single_asf
                && is_valid_apple_single_with_ext(
                    &src_path,
                    AppleSingleExtension::Asf,
                )
            {
                if let Some(name) =
                    AppleSingleExtension::Asf.strip_from_name(&base_name)
                {
                    base_name = name.to_os_string();
                }
            }
        }

        // 2. Determine target filename when writing
        let effective_dest_name = if !item.is_dir
            && !item.is_symlink
            && write_mode == AppleWriteMode::ForceAppleSingle
        {
            write_ext.apply_to_name(&base_name)
        } else {
            base_name.clone()
        };

        let dest_path = curr_tgt.join(&effective_dest_name);

        // 3. Determine planned companion path if writing AppleDouble
        let companion_path = if let Some(style) = write_mode.double_style() {
            let entry_rel = if dir_rel.as_os_str().is_empty() {
                PathBuf::from(&effective_dest_name)
            } else {
                dir_rel.join(&effective_dest_name)
            };
            Some(get_companion_path(
                curr_tgt,
                Path::new(&effective_dest_name),
                item.is_dir,
                style,
                Some(tgt_root),
                Some(&entry_rel),
            ))
        } else {
            None
        };

        planned_actions.push(PlannedItemAction {
            original_index: idx,
            entry: item,
            effective_dest_name,
            dest_path,
            companion_path,
        });
    }

    // Collision Detection:
    // 1. Multiple source items targeting the exact same destination path or file/dir conflicts
    let mut target_to_entry: HashMap<PathBuf, (OsString, bool)> =
        HashMap::new();
    for action in &planned_actions {
        let entry_name = &action.entry.file_name;

        // Check if destination path exists on disk with incompatible type
        if action.dest_path.exists() {
            if action.entry.is_dir && action.dest_path.is_file() {
                anyhow::bail!(
                    "Target collision: destination path '{}' already exists as a file, cannot copy directory '{}' into it",
                    action.dest_path.display(),
                    entry_name.to_string_lossy()
                );
            } else if !action.entry.is_dir && action.dest_path.is_dir() {
                anyhow::bail!(
                    "Target collision: destination path '{}' already exists as a directory, cannot overwrite with file '{}'",
                    action.dest_path.display(),
                    entry_name.to_string_lossy()
                );
            }
        }

        if let Some((prev_name, _)) = target_to_entry.get(&action.dest_path) {
            if prev_name != entry_name {
                anyhow::bail!(
                    "Target collision detected: both '{}' and '{}' map to destination '{}'",
                    prev_name.to_string_lossy(),
                    entry_name.to_string_lossy(),
                    action.dest_path.display()
                );
            }
        } else {
            target_to_entry.insert(
                action.dest_path.clone(),
                (entry_name.clone(), action.entry.is_dir),
            );
        }

        // Check if an entry is a regular file named '__MACOSX' when writing Zip AppleDouble,
        // or '.AppleDouble' when writing Netatalk AppleDouble.
        if !action.entry.is_dir {
            if write_mode
                == AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Zip)
                && entry_name == "__MACOSX"
            {
                anyhow::bail!(
                    "Target collision: regular file '__MACOSX' collides with AppleDouble zip directory '__MACOSX'"
                );
            }
            if write_mode
                == AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Netatalk)
                && entry_name == ".AppleDouble"
            {
                anyhow::bail!(
                    "Target collision: regular file '.AppleDouble' collides with Netatalk companion directory '.AppleDouble'"
                );
            }
            if write_mode
                == AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Netatalk)
                && entry_name == ".Parent"
            {
                anyhow::bail!(
                    "Companion collision: regular file '.Parent' companion collides with reserved Netatalk directory metadata '.AppleDouble/.Parent'"
                );
            }
        }

        // Check if write mode generates companion paths that collide with preexisting independent source files
        if !action.entry.is_dir {
            if write_mode
                == AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Netatalk)
            {
                let dot_appledouble = curr_src.join(".AppleDouble");
                if dot_appledouble.is_dir() {
                    let candidate =
                        dot_appledouble.join(&action.entry.file_name);
                    if candidate.exists() {
                        let companion_display =
                            if let Some(p) = &action.companion_path {
                                p.display().to_string()
                            } else {
                                String::new()
                            };
                        anyhow::bail!(
                            "Companion collision detected: AppleDouble companion for '{}' at '{}' collides with independent source file in '.AppleDouble'",
                            entry_name.to_string_lossy(),
                            companion_display
                        );
                    }
                }
            } else if write_mode
                == AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Zip)
            {
                // If top-level or relative __MACOSX exists in source
                let direct_macosx = get_companion_path(
                    curr_src,
                    Path::new(&action.effective_dest_name),
                    false,
                    AppleDoubleStyle::Zip,
                    Some(curr_src),
                    None,
                );
                let mut root_cand = curr_src;
                for _ in dir_rel.components() {
                    if let Some(parent) = root_cand.parent() {
                        root_cand = parent;
                    }
                }
                let relative = dir_rel.join(&action.effective_dest_name);
                let root_macosx = get_companion_path(
                    curr_src,
                    Path::new(&action.effective_dest_name),
                    false,
                    AppleDoubleStyle::Zip,
                    Some(root_cand),
                    Some(&relative),
                );
                if direct_macosx.exists() || root_macosx.exists() {
                    anyhow::bail!(
                        "Companion collision detected: AppleDouble zip companion for '{}' collides with independent source file in '__MACOSX'",
                        entry_name.to_string_lossy()
                    );
                }
            }
        }
    }

    // 2. Companion path collision with target path of an independent source item or on-disk conflicts
    for action in &planned_actions {
        if let Some(ref comp) = action.companion_path {
            let entry_name = &action.entry.file_name;

            // Direct collision with another item's target path
            if let Some((colliding_entry, _)) = target_to_entry.get(comp) {
                if colliding_entry != entry_name {
                    anyhow::bail!(
                        "Companion collision detected: AppleDouble companion for '{}' at '{}' \
                         collides with destination path for '{}'",
                        entry_name.to_string_lossy(),
                        comp.display(),
                        colliding_entry.to_string_lossy()
                    );
                }
            }

            // Ancestor collision: companion needs its parent directories to be directories
            for ancestor in comp.ancestors().skip(1) {
                if let Some((colliding_entry, is_dir)) =
                    target_to_entry.get(ancestor)
                {
                    if !is_dir {
                        anyhow::bail!(
                            "Target collision: entry '{}' maps to destination '{}' as a file, \
                             but companion for '{}' requires it to be a directory",
                            colliding_entry.to_string_lossy(),
                            ancestor.display(),
                            entry_name.to_string_lossy()
                        );
                    }
                }
                if ancestor.exists() && !ancestor.is_dir() {
                    anyhow::bail!(
                        "Cannot write companion path '{}': ancestor path '{}' exists on disk and is not a directory",
                        comp.display(),
                        ancestor.display()
                    );
                }
            }

            // Check if companion path itself already exists on disk as a directory
            if comp.exists() && comp.is_dir() {
                anyhow::bail!(
                    "Companion collision: companion path '{}' already exists on disk as a directory",
                    comp.display()
                );
            }
        }

        if write_mode == AppleWriteMode::ForceWindowsAds {
            let entry_name = &action.entry.file_name;
            if let Some((base_bytes, _)) = split_windows_ads_companion_bytes(
                action.effective_dest_name.as_encoded_bytes(),
            ) {
                let base_dest_path = {
                    #[cfg(unix)]
                    {
                        use std::os::unix::ffi::OsStrExt;
                        curr_tgt.join(std::ffi::OsStr::from_bytes(base_bytes))
                    }
                    #[cfg(not(unix))]
                    {
                        match std::str::from_utf8(base_bytes) {
                            Ok(s) => curr_tgt.join(s),
                            Err(_) => PathBuf::new(),
                        }
                    }
                };
                if let Some((base_entry, _)) =
                    target_to_entry.get(&base_dest_path)
                {
                    if base_entry != entry_name {
                        anyhow::bail!(
                            "Companion collision detected: Windows ADS companion for '{}' collides with destination path for '{}'",
                            base_entry.to_string_lossy(),
                            entry_name.to_string_lossy()
                        );
                    }
                }
            }
        }
    }

    // Dependency Graph for Topological Sorting:
    // If action A's dest_path matches action B's original filename in the destination directory,
    // B must be processed before A so A does not clobber B's unadapted destination slot.
    let n = planned_actions.len();
    let mut in_degree = vec![0_usize; n];
    let mut dependents: HashMap<usize, Vec<usize>> = HashMap::new();

    for (i, action_a) in planned_actions.iter().enumerate() {
        for (j, action_b) in planned_actions.iter().enumerate() {
            if i != j {
                let tgt_b = curr_tgt.join(&action_b.entry.file_name);
                if action_a.dest_path == tgt_b {
                    dependents.entry(j).or_default().push(i);
                    if let Some(deg) = in_degree.get_mut(i) {
                        *deg = deg.saturating_add(1);
                    }
                }
            }
        }
    }

    // Kahn's algorithm for deterministic topological sorting.
    // Unadapted entries are materialized before entries requiring best-effort name
    // adaptation so adapted siblings that collide with them disambiguate cleanly;
    // remaining ties are broken deterministically by original filename bytes.
    let priority_key = |i: usize| {
        let needs_adaptation = planned_actions.get(i).is_some_and(|a| {
            crate::clean_name::adapt_component_for_materialization(
                &a.effective_dest_name,
                true,
            )
            .1
            .is_some()
        });
        // Reason for fallback: valid index into planned_actions always yields Some
        let name_bytes = planned_actions
            .get(i)
            .map_or(&[][..], |a| a.entry.file_name.as_encoded_bytes())
            .to_vec();
        (needs_adaptation, name_bytes, i)
    };

    let mut queue = std::collections::BinaryHeap::new();
    for (i, &deg) in in_degree.iter().enumerate() {
        if deg == 0 {
            queue.push(std::cmp::Reverse((priority_key(i), i)));
        }
    }

    let mut ordered = Vec::with_capacity(n);
    while let Some(std::cmp::Reverse((_, u))) = queue.pop() {
        if let Some(action) = planned_actions.get(u) {
            ordered.push(action.entry.clone());
        }
        if let Some(deps) = dependents.get(&u) {
            for &v in deps {
                if let Some(deg) = in_degree.get_mut(v) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        queue.push(std::cmp::Reverse((priority_key(v), v)));
                    }
                }
            }
        }
    }

    if ordered.len() != n {
        anyhow::bail!(
            "Circular file dependency detected in directory '{}': files overwrite each other's source paths",
            curr_src.display()
        );
    }

    Ok(ordered)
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
    use crate::apple_double::{
        AppleArchive, AppleFormat, VERSION_2_0_BE, write_apple_single_double,
    };
    use crate::traversal::{TraversalOptions, read_dir_safe};
    use std::fs;
    use tempfile::tempdir;

    #[crate::ctb_test]
    #[cfg_attr(
        not(unix),
        ignore = "Unix arbitrary non-UTF-8 byte filenames are unavailable on Windows"
    )]
    fn test_name_collision_preserves_native_names() -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;

            let temp = tempdir()?;
            let source = temp.path().join("source");
            let destination = temp.path().join("destination");
            fs::create_dir(&source)?;
            fs::create_dir(&destination)?;
            let names = [
                std::ffi::OsString::from_vec(b"name\xff".to_vec()),
                std::ffi::OsString::from_vec(b"name\xfe".to_vec()),
                std::ffi::OsString::from("caf\u{e9}"),
                std::ffi::OsString::from("cafe\u{301}"),
            ];
            let entries =
                match fs::write(source.join(&names[0]), b"raw-probe") {
                    Ok(()) => {
                        for name in &names {
                            fs::write(
                                source.join(name),
                                name.as_encoded_bytes(),
                            )?;
                        }
                        read_dir_safe(&source, &TraversalOptions::new())?
                    }
                    Err(err)
                        if matches!(
                            err.raw_os_error(),
                            Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                        ) =>
                    {
                        let sample = source.join("sample");
                        fs::write(&sample, b"sample")?;
                        let sample_meta = fs::symlink_metadata(&sample)?;
                        fs::remove_file(&sample)?;
                        names
                            .iter()
                            .map(|name| crate::traversal::DirEntryItem {
                                path: source.join(name),
                                relative_path: PathBuf::from(name),
                                file_name: name.clone(),
                                symlink_metadata: Some(sample_meta.clone()),
                                is_dir: false,
                                is_symlink: false,
                                depth: 1,
                                errors: Vec::new(),
                            })
                            .collect()
                    }
                    Err(err) => return Err(err.into()),
                };
            fs::create_dir(destination.join("name\u{fffd}"))?;
            let ordered = validate_and_order_directory_entries(
                entries,
                &source,
                &destination,
                &destination,
                Path::new(""),
                &AppleReadOptions::default(),
                AppleWriteMode::NativeOnly,
                AppleSingleExtension::WithoutExtension,
            )?;
            ensure!(ordered.len() == names.len());
            for name in &names {
                ensure!(ordered.iter().any(|entry| &entry.file_name == name));
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    #[cfg_attr(
        not(unix),
        ignore = "Unix arbitrary non-UTF-8 byte filenames are unavailable on Windows"
    )]
    fn test_name_collision_companions_preserve_native_names() -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;

            let name = std::ffi::OsString::from_vec(b"name\xff".to_vec());
            let mut companion = std::ffi::OsString::from("._");
            companion.push(&name);
            for style in [
                AppleDoubleStyle::Alongside,
                AppleDoubleStyle::Zip,
                AppleDoubleStyle::Netatalk,
            ] {
                let path = get_companion_path(
                    Path::new("destination"),
                    Path::new(&name),
                    false,
                    style,
                    Some(Path::new("destination")),
                    Some(&PathBuf::from("nested").join(&name)),
                );
                let expected = match style {
                    AppleDoubleStyle::Alongside => {
                        PathBuf::from("destination").join(&companion)
                    }
                    AppleDoubleStyle::Zip => {
                        PathBuf::from("destination/__MACOSX/nested")
                            .join(&companion)
                    }
                    AppleDoubleStyle::Netatalk => {
                        PathBuf::from("destination/.AppleDouble").join(&name)
                    }
                };
                ensure!(
                    path == expected,
                    "Companion path changed native filename: {style:?}"
                );
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    #[cfg_attr(
        not(unix),
        ignore = "Unix arbitrary non-UTF-8 byte filenames are unavailable on Windows"
    )]
    fn test_name_collision_raw_apple_single_extension() -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;

            let temp = tempdir()?;
            let source = temp.path().join("source");
            let destination = temp.path().join("destination");
            fs::create_dir(&source)?;
            let raw_name = OsString::from_vec(b"name\xff".to_vec());
            let name = match fs::write(source.join(&raw_name), b"original") {
                Ok(()) => raw_name,
                Err(err)
                    if matches!(
                        err.raw_os_error(),
                        Some(nix::libc::EINVAL | nix::libc::EILSEQ)
                    ) =>
                {
                    let fallback = OsString::from("name-caf\u{301}e");
                    fs::write(source.join(&fallback), b"original")?;
                    fallback
                }
                Err(err) => return Err(err.into()),
            };
            let entity = crate::entity::FileEntity::from_vec(b"encoded".to_vec());
            let archive = crate::apple_double::create_apple_archive_from_entity(
                &entity,
                AppleFormat::AppleSingle,
                Some(b"encoded".to_vec()),
            )?;
            let mut encoded_name = name.clone();
            encoded_name.push(".As");
            fs::write(
                source.join(&encoded_name),
                write_apple_single_double(&archive)?,
            )?;
            let read_options = AppleReadOptions {
                read_apple_single_as: true,
                ..Default::default()
            };
            let entries = read_dir_safe(&source, &TraversalOptions::new())?;
            let result = validate_and_order_directory_entries(
                entries,
                &source,
                &destination,
                &destination,
                Path::new(""),
                &read_options,
                AppleWriteMode::NativeOnly,
                AppleSingleExtension::WithoutExtension,
            );
            ensure!(
                result.is_err(),
                "Raw AppleSingle stem collision was not detected"
            );

            fs::remove_file(source.join(&name))?;
            let decoded =
                crate::entity::FileEntity::from_filesystem_with_apple_options(
                    &source.join(&encoded_name),
                    Some(&source),
                    &read_options,
                )?;
            ensure!(decoded.identity.relative_path == Some(PathBuf::from(name)));
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_name_collision_dependency_ordering() -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src)?;
        fs::create_dir_all(&dest)?;

        // Foo, Foo.as, and Foo.as.as across separate source and destination directories
        fs::write(src.join("Foo"), b"content 0")?;
        fs::write(src.join("Foo.as"), b"content 1")?;
        fs::write(src.join("Foo.as.as"), b"content 2")?;

        let traversal_opts = TraversalOptions::new();
        let entries = read_dir_safe(&src, &traversal_opts)?;

        let read_opts = AppleReadOptions::default();
        for input_entries in
            [entries.clone(), entries.into_iter().rev().collect()]
        {
            let ordered = validate_and_order_directory_entries(
                input_entries,
                &src,
                &dest,
                &dest,
                Path::new(""),
                &read_opts,
                AppleWriteMode::ForceAppleSingle,
                AppleSingleExtension::As,
            )?;

            // Foo -> Foo.as, Foo.as -> Foo.as.as, Foo.as.as -> Foo.as.as.as.
            // Therefore Foo.as.as must be ordered BEFORE Foo.as, which must be ordered BEFORE Foo!
            ensure!(ordered.len() == 3);
            ensure!(
                ordered.first().map(|e| e.file_name.as_os_str())
                    == Some(std::ffi::OsStr::new("Foo.as.as"))
            );
            ensure!(
                ordered.get(1).map(|e| e.file_name.as_os_str())
                    == Some(std::ffi::OsStr::new("Foo.as"))
            );
            ensure!(
                ordered.get(2).map(|e| e.file_name.as_os_str())
                    == Some(std::ffi::OsStr::new("Foo"))
            );
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_name_collision_target_conflict() -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src)?;
        fs::create_dir_all(&dest)?;

        fs::write(src.join("foo"), b"regular file")?;

        let archive = AppleArchive {
            format: AppleFormat::AppleSingle,
            version: VERSION_2_0_BE,
            real_name: Some("foo".to_string()),
            comment: None,
            timestamps: None,
            backup_timestamp_sec: None,
            finder_info: None,
            extended_attributes: Vec::new(),
            data_fork: Some(b"applesingle".to_vec()),
            resource_fork: None,
            data_fork_size: Some(11),
            resource_fork_size: None,
            unrecognized_entries: Vec::new(),
            entries: Vec::new(),
        };
        let single_bytes = write_apple_single_double(&archive)?;
        fs::write(src.join("foo.as"), single_bytes)?;

        let traversal_opts = TraversalOptions::new();
        let entries = read_dir_safe(&src, &traversal_opts)?;

        let mut read_opts = AppleReadOptions::default();
        read_opts.read_apple_single_as = true;

        let res = validate_and_order_directory_entries(
            entries,
            &src,
            &dest,
            &dest,
            Path::new(""),
            &read_opts,
            AppleWriteMode::NativeOnly,
            AppleSingleExtension::WithoutExtension,
        );

        ensure!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        ensure!(
            err_msg.contains("Target collision")
                || err_msg.contains("collision")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_name_collision_companion_conflict() -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src)?;
        fs::create_dir_all(&dest)?;

        fs::write(src.join("file.txt"), b"base file")?;
        fs::write(src.join("._file.txt"), b"independent file")?;

        let traversal_opts = TraversalOptions::new();
        let entries = read_dir_safe(&src, &traversal_opts)?;

        let read_opts = AppleReadOptions {
            read_apple_double_alongside: false,
            ..Default::default()
        };

        let res = validate_and_order_directory_entries(
            entries,
            &src,
            &dest,
            &dest,
            Path::new(""),
            &read_opts,
            AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Alongside),
            AppleSingleExtension::WithoutExtension,
        );

        ensure!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        ensure!(
            err_msg.contains("Companion collision")
                || err_msg.contains("collision")
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_name_collision_special_apple_paths() -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src)?;
        fs::create_dir_all(&dest)?;

        fs::write(src.join("__MACOSX"), b"regular file not dir")?;
        fs::write(src.join("foo.txt"), b"some content")?;

        let traversal_opts = TraversalOptions::new();
        let entries = read_dir_safe(&src, &traversal_opts)?;

        let read_opts = AppleReadOptions::default();
        let res = validate_and_order_directory_entries(
            entries,
            &src,
            &dest,
            &dest,
            Path::new(""),
            &read_opts,
            AppleWriteMode::ForceAppleDouble(AppleDoubleStyle::Zip),
            AppleSingleExtension::WithoutExtension,
        );

        ensure!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        ensure!(err_msg.contains("__MACOSX") || err_msg.contains("collision"));

        Ok(())
    }

    #[crate::ctb_test]
    #[cfg_attr(
        windows,
        ignore = "NTFS treats ':' in filenames as an alternate data stream rather than a separate directory entry"
    )]
    fn test_name_collision_windows_ads_companion_conflict() -> Result<()> {
        let temp = tempdir()?;
        let src = temp.path().join("src");
        let dest = temp.path().join("dest");
        fs::create_dir_all(&src)?;
        fs::create_dir_all(&dest)?;

        fs::write(src.join("file.txt"), b"base file")?;
        fs::write(src.join("file.txt:Zone.Identifier"), b"independent file")?;

        let read_opts = AppleReadOptions {
            read_windows_ads_alongside: false,
            ..Default::default()
        };
        let traversal_opts =
            TraversalOptions::new().apple_read_options(read_opts);
        let entries = read_dir_safe(&src, &traversal_opts)?;

        let res = validate_and_order_directory_entries(
            entries,
            &src,
            &dest,
            &dest,
            Path::new(""),
            &read_opts,
            AppleWriteMode::ForceWindowsAds,
            AppleSingleExtension::WithoutExtension,
        );

        ensure!(res.is_err());
        let err_msg = res.unwrap_err().to_string();
        ensure!(
            err_msg.contains("Companion collision")
                || err_msg.contains("collision")
        );

        Ok(())
    }
}
