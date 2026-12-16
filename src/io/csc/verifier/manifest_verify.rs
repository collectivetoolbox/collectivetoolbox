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

//! Audit caveat synthesis, directory-vs-manifest verification driver, and untracked disk entry scanner.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Constructs human-readable caveats based on verification options and ignored discrepancies.
#[must_use]
pub fn build_audit_caveats(
    audit_options: &ctb_io::file::verifier::EntityAuditOptions,
    ignore_untracked: bool,
    dropped_caches: bool,
    is_best_effort: bool,
    total_ignored: &IgnoredDifferences,
) -> Vec<String> {
    let mut caveats = Vec::new();

    if audit_options.ignore_atime {
        caveats.push("Access times (atime) not verified (use --check-atime or --strict to check)".to_string());
    }
    if audit_options.ignore_ctime {
        caveats.push("Change times (ctime) not verified (use --check-ctime or --strict to check)".to_string());
    }
    if audit_options.ignore_mtime {
        caveats.push(
            "Modification times (mtime) not verified (--ignore-mtime)"
                .to_string(),
        );
    }
    if audit_options.ignore_owner {
        caveats.push(
            "File ownership (UID/GID) not verified (--ignore-owner)"
                .to_string(),
        );
    }
    if audit_options.ignore_perms {
        caveats
            .push("File permissions not verified (--ignore-perms)".to_string());
    }
    if audit_options.ignore_flags {
        caveats.push("File flags not verified (--ignore-flags)".to_string());
    }
    if audit_options.ignore_xattrs {
        caveats.push("Extended attributes and alternate data streams not verified (--ignore-xattrs)".to_string());
    }
    if ignore_untracked {
        caveats.push(
            "Untracked disk files not scanned (--ignore-untracked)".to_string(),
        );
    }
    if !dropped_caches {
        caveats
            .push("OS cache eviction skipped (--no-drop-caches)".to_string());
    }
    if is_best_effort {
        if total_ignored.is_empty() {
            caveats.push("Best-effort mode enabled (tolerated up to 2s timestamp drift, unprivileged ownership ignored)".to_string());
        } else {
            let mut parts = Vec::new();
            if total_ignored.ownership > 0 {
                parts.push(format!(
                    "{} ownership difference{}",
                    total_ignored.ownership,
                    if total_ignored.ownership == 1 {
                        ""
                    } else {
                        "s"
                    }
                ));
            }
            if total_ignored.timestamps > 0 {
                parts.push(format!(
                    "{} timestamp difference{}",
                    total_ignored.timestamps,
                    if total_ignored.timestamps == 1 {
                        ""
                    } else {
                        "s"
                    }
                ));
            }
            if total_ignored.permissions > 0 {
                parts.push(format!(
                    "{} permission difference{}",
                    total_ignored.permissions,
                    if total_ignored.permissions == 1 {
                        ""
                    } else {
                        "s"
                    }
                ));
            }
            if total_ignored.flags > 0 {
                parts.push(format!(
                    "{} flag difference{}",
                    total_ignored.flags,
                    if total_ignored.flags == 1 { "" } else { "s" }
                ));
            }
            if total_ignored.sparseness > 0 {
                parts.push(format!(
                    "{} sparse file difference{} (materialized without holes due to filesystem limitations)",
                    total_ignored.sparseness,
                    if total_ignored.sparseness == 1 { "" } else { "s" }
                ));
            }
            caveats.push(format!(
                "Best-effort mode: ignored {}",
                parts.join(" and ")
            ));
        }
    }
    caveats
}

/// Performs verification of target directory against manifest according to options.
pub fn verify_directory_against_manifest(
    args: &CscVerifyArgs,
) -> Result<VerificationReport> {
    let journal_path = resolve_journal_path(&args.manifest)?;
    let snapshot = crate::journal::read_journal_snapshot_with_policy(
        &journal_path,
        &args.journal_projection_policy(),
    )?;

    if !snapshot.is_completed && !args.allow_incomplete {
        anyhow::bail!(
            "Manifest at {} is incomplete or was not marked finished (transfer failed, truncated, or post-copy verification was not run). Pass --allow-incomplete to verify anyway.",
            journal_path.display()
        );
    }

    let target_dir = if let Some(custom_dir) = args.target_directory() {
        custom_dir.to_path_buf()
    } else {
        snapshot.destination.clone()
    };

    anyhow::ensure!(
        target_dir.exists(),
        "Target directory to verify does not exist: {}",
        target_dir.display()
    );
    anyhow::ensure!(
        target_dir.is_dir(),
        "Target path to verify is not a directory: {}. If verifying an archive or relocated directory, pass target directory as argument or --dir <path>.",
        target_dir.display()
    );

    // Drop OS page cache and attempt kernel drop_caches if enabled
    if args.should_drop_caches() {
        check_cache_flush_privileges();
        try_drop_system_caches();
    }

    let audit_options = args.to_audit_options();
    let is_windows = snapshot.origin_platform == PLATFORM_WINDOWS;

    let total_manifest_entries = snapshot
        .committed_entities
        .iter()
        .filter(|(raw_rel, entity)| {
            if matches!(entity.kind, FileEntityKind::Directory) {
                !raw_rel.is_empty() && *raw_rel != b"."
            } else {
                true
            }
        })
        .count();

    let mut changed_entries = Vec::new();
    let mut expected_entries =
        Vec::with_capacity(snapshot.committed_entities.len());

    for (raw_rel, entity) in &snapshot.committed_entities {
        let rel_path = if let Some(mat_rel) =
            entity.metadata.materialized_relative_path()
        {
            mat_rel
        } else {
            match resolve_relative_path_for_os(raw_rel, is_windows) {
                Ok(p) => p,
                Err(e) if audit_options.best_effort => {
                    match ctb_io::file::resolve_relative_path_for_materialization(raw_rel, is_windows, false) {
                        Ok((p, _)) => p,
                        Err(e2) => {
                            let p = PathBuf::from(String::from_utf8_lossy(raw_rel).as_ref());
                            changed_entries.push(EntryDiff {
                                relative_path: p,
                                differences: vec![DiffKind::IncompatiblePath {
                                    reason: e2.to_string(),
                                }],
                            });
                            continue;
                        }
                    }
                }
                Err(e) => {
                    let p = PathBuf::from(String::from_utf8_lossy(raw_rel).as_ref());
                    changed_entries.push(EntryDiff {
                        relative_path: p,
                        differences: vec![DiffKind::IncompatiblePath {
                            reason: e.to_string(),
                        }],
                    });
                    continue;
                }
            }
        };
        expected_entries.push((rel_path, entity.clone()));
    }

    let pass = audit_entries_against_target(
        &target_dir,
        expected_entries,
        &audit_options,
        !args.criteria.best_effort || args.criteria.strict,
    )?;

    changed_entries.extend(pass.changed_entries);
    let mut missing_entries = pass.missing_entries;
    let matched_entries = pass.matched_entries;
    let verified_paths = pass.verified_paths;
    let total_ignored = pass.total_ignored;

    // Discover untracked entries on disk unless ignored
    let mut untracked_entries = Vec::new();
    let mut total_disk_scanned = 0_usize;

    if !args.should_ignore_untracked() {
        let is_root_target =
            snapshot.committed_entities.iter().any(|(raw_rel, entity)| {
                (raw_rel.is_empty() || raw_rel == b".")
                    && matches!(entity.kind, FileEntityKind::Directory)
            });
        let top_level_roots: Option<HashSet<PathBuf>> = if is_root_target {
            None
        } else {
            let roots: HashSet<PathBuf> = verified_paths
                .iter()
                .filter_map(|p| {
                    p.components().next().map(|c| PathBuf::from(c.as_os_str()))
                })
                .collect();
            Some(roots)
        };

        let disk_entries =
            scan_disk_entries(&target_dir, top_level_roots.as_ref())?;
        total_disk_scanned = disk_entries.len();

        for disk_rel in disk_entries {
            let norm = normalize_rel_path(&disk_rel);
            if !verified_paths.contains(&norm) {
                untracked_entries.push(disk_rel);
            }
        }
    }

    // Sort entries for deterministic output
    changed_entries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    missing_entries.sort();
    untracked_entries.sort();

    let is_best_effort = args.criteria.best_effort && !args.criteria.strict;
    let mut caveats = build_audit_caveats(
        &audit_options,
        args.should_ignore_untracked(),
        args.should_drop_caches(),
        is_best_effort,
        &total_ignored,
    );

    if args.allow_incomplete && !snapshot.is_completed {
        caveats.push("Manifest is incomplete or was not marked finished (--allow-incomplete)".to_string());
    }

    for warn in &snapshot.warnings {
        caveats.push(format!("[{}] {}", warn.code, warn.message));
    }

    Ok(VerificationReport {
        report_kind: VerificationReportKind::ManifestVerification,
        target_directory: target_dir,
        manifest_path: journal_path,
        total_manifest_entries,
        total_disk_entries_scanned: total_disk_scanned,
        matched_entries,
        changed_entries,
        missing_entries,
        untracked_entries,
        ignored_differences: total_ignored,
        best_effort: is_best_effort,
        caveats,
        recorded_errors: snapshot.errors.clone(),
    })
}

pub(crate) fn normalize_rel_path(p: &Path) -> PathBuf {
    // Reason for fallback: If path does not start with "./", it is already a normalized relative path.
    p.strip_prefix("./").unwrap_or(p).to_path_buf()
}

pub(crate) fn scan_disk_entries(
    root: &Path,
    top_level_roots: Option<&HashSet<PathBuf>>,
) -> Result<HashSet<PathBuf>> {
    let mut result = HashSet::new();

    if let Some(roots) = top_level_roots {
        for r in roots {
            let full = root.join(r);
            let sym_meta = match std::fs::symlink_metadata(&full) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    continue;
                }
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!(
                            "Failed to inspect audit subtree {}",
                            full.display()
                        )
                    });
                }
            };
            result.insert(r.clone());
            if sym_meta.is_dir() {
                let opts = ctb_io::file::TraversalOptions::new()
                    .yield_root(false)
                    .error_policy(ctb_io::file::OnTraversalError::Bail);
                let traverser = ctb_io::file::traverse_dir(&full, opts)?;
                for item in traverser {
                    let item = item.with_context(|| {
                        format!(
                            "Failed to enumerate audit subtree {}",
                            full.display()
                        )
                    })?;
                    let rel = r.join(item.relative_path());
                    result.insert(rel);
                }
            }
        }
    } else {
        let opts = ctb_io::file::TraversalOptions::new()
            .yield_root(false)
            .error_policy(ctb_io::file::OnTraversalError::Bail);
        let traverser = ctb_io::file::traverse_dir(root, opts)?;
        for item in traverser {
            let item = item.with_context(|| {
                format!(
                    "Failed to enumerate audit directory {}",
                    root.display()
                )
            })?;
            result.insert(item.relative_path().to_path_buf());
        }
    }

    Ok(result)
}

/// Main orchestration entry point for the `csc-verify` CLI command.
pub fn run_csc_verify(args: &CscVerifyArgs) -> Result<ToolResult> {
    let _env_scope = if args.full_provenance {
        ctb_io_environment::GlobalEnvironmentScope::enter_full()
    } else {
        ctb_io_environment::GlobalEnvironmentScope::enter_fresh()
    };
    let report = verify_directory_against_manifest(args)?;

    let output_str = match args.format {
        VerifyOutputFormat::Text => report.format_human_report(),
        VerifyOutputFormat::Json => report.format_json_report()?,
    };

    let exit_code = i32::from(!report.is_clean());

    Ok(ToolResult::Immediate {
        stdout: output_str.into_bytes(),
        stderr: Vec::new(),
        exit_code,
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
    use crate::args::{
        VerifyOutputFormat, default_test_args, default_verify_args,
    };
    use crate::cli::run_csc;
    use crate::journal::find_cscjournal;
    use crate::verifier::run_csc_verify;
    use ctb_utilities::cli::ToolResult;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;


    #[crate::ctb_test]
    fn test_untracked_scan_propagates_open_and_metadata_errors() {
        let temp = tempdir().unwrap();
        assert!(scan_disk_entries(&temp.path().join("missing"), None).is_err());
        let roots = HashSet::from([PathBuf::from("invalid\0path")]);
        assert!(scan_disk_entries(temp.path(), Some(&roots)).is_err());
        let missing = HashSet::from([PathBuf::from("missing")]);
        assert!(
            scan_disk_entries(temp.path(), Some(&missing))
                .unwrap()
                .is_empty()
        );
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_untracked_scan_refuses_unreadable_subtrees() {
        use std::os::unix::fs::PermissionsExt;
        if crate::run_permission_test_unprivileged(
            "verifier::manifest_verify::tests::test_untracked_scan_refuses_unreadable_subtrees",
        )
        .unwrap()
        {
            return;
        }
        let temp = tempdir().unwrap();
        let unreadable = temp.path().join("unreadable");
        fs::create_dir(&unreadable).unwrap();
        fs::write(unreadable.join("hidden"), b"untracked data").unwrap();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000))
            .unwrap();
        let roots = HashSet::from([PathBuf::from("unreadable")]);
        let whole_tree = scan_disk_entries(temp.path(), None);
        let selected_tree = scan_disk_entries(temp.path(), Some(&roots));
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o700))
            .unwrap();
        assert!(whole_tree.is_err());
        assert!(selected_tree.is_err());
    }

    #[cfg(windows)]
    #[crate::ctb_test]
    fn test_windows_ctime_flags_and_journal_readback() {
        let temp = tempdir().unwrap();
        let destination = temp.path().join("destination");
        fs::create_dir(&destination).unwrap();
        let path = destination.join("file");
        fs::write(&path, b"journal ctime payload").unwrap();
        let mut entity = ctb_io::file::FileEntity::from_filesystem(
            &path,
            Some(&destination),
        )
        .unwrap();
        entity.metadata.timestamps.as_mut().unwrap().ctime_sec = entity
            .metadata
            .timestamps
            .as_ref()
            .unwrap()
            .ctime_sec
            .saturating_sub(100);
        let journal = temp.path().join("ctime.cscjournal");
        let mut writer = crate::journal::StateJournal::create_at_path(
            &journal,
            &temp.path().join("ctime.cscdesc"),
            &[],
            &destination,
        )
        .unwrap();
        for warning in &entity.metadata.warnings {
            writer.record_warning("FileReadWarning", warning).unwrap();
        }
        writer.record_entity(&entity);
        writer.commit_batch().unwrap();
        writer.mark_completed().unwrap();
        drop(writer);
        let snapshot = read_journal_snapshot(&journal).unwrap();
        let stored =
            snapshot.committed_entities.get(b"file".as_slice()).unwrap();
        assert_eq!(stored.metadata.timestamps, entity.metadata.timestamps);
        assert_eq!(stored.metadata.warnings, entity.metadata.warnings);
        assert!(!snapshot.warnings.iter().any(|warning| {
            warning.message.contains("change-time restoration")
        }));
        let mut args = default_verify_args(journal, None);
        args.best_effort = false;
        let report = verify_directory_against_manifest(&args).unwrap();
        assert!(report.is_clean(), "{}", report.format_human_report());
        assert!(report.caveats.iter().any(|caveat| {
            caveat.contains("Change times (ctime) not verified")
        }));
        assert!(
            !report
                .caveats
                .iter()
                .any(|caveat| caveat.contains("change-time restoration"))
        );
        args.check_ctime = true;
        let checked = verify_directory_against_manifest(&args).unwrap();
        assert!(checked.changed_entries.iter().any(|entry| {
            entry.differences.iter().any(|difference| {
                matches!(difference, DiffKind::CtimeMismatch { .. })
            })
        }));
        args.check_ctime = false;
        args.strict = true;
        let strict = verify_directory_against_manifest(&args).unwrap();
        assert!(strict.changed_entries.iter().any(|entry| {
            entry.differences.iter().any(|difference| {
                matches!(difference, DiffKind::CtimeMismatch { .. })
            })
        }));
    }


    #[crate::ctb_test]
    fn test_verify_detects_missing_and_untracked_files() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_missing");
        let dest = temp.path().join("dest_missing");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("to_delete.txt"), b"Will be deleted")
            .expect("write to_delete");
        fs::write(src.join("kept.txt"), b"Will remain").expect("write kept");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Delete one expected file and create one untracked extra file
        fs::remove_file(dest.join("to_delete.txt")).expect("remove file");
        fs::write(dest.join("untracked_extra.log"), b"stray log")
            .expect("write untracked");

        let journal = find_cscjournal(&state);

        // Default verification: should report both missing and untracked
        let verify_args = default_verify_args(journal.clone(), None);
        let res = run_csc_verify(&verify_args).expect("run verifier");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("[MISSING] to_delete.txt"));
                assert!(out.contains("[UNTRACKED] untracked_extra.log"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        // With --ignore-untracked: untracked file is not reported, but missing file is still caught
        let mut ignored_args = default_verify_args(journal, None);
        ignored_args.ignore_untracked = true;
        let res2 = run_csc_verify(&ignored_args)
            .expect("run verifier with ignore_untracked");
        match res2 {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("[MISSING] to_delete.txt"));
                assert!(!out.contains("UNTRACKED"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_verify_untracked_scoped_to_copied_subtrees() {
        let temp = tempdir().expect("create tempdir");
        let src_fonts = temp.path().join("my_fonts");
        let dest_dir = temp.path().join("dest_root");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src_fonts).expect("create src_fonts");
        fs::create_dir_all(&dest_dir).expect("create dest_dir");
        fs::create_dir_all(&state).expect("create state");

        // Populate source fonts
        fs::write(src_fonts.join("font1.ttf"), b"font content 1")
            .expect("write font1");

        // Destination root already contains unrelated files/directories outside the copied tree
        let dosbox = dest_dir.join(".dosbox");
        fs::create_dir_all(&dosbox).expect("create dosbox");
        fs::write(dosbox.join("dosbox.conf"), b"conf")
            .expect("write dosbox.conf");
        fs::write(dest_dir.join(".face"), b"image").expect("write .face");
        fs::write(dest_dir.join("e"), b"file e").expect("write e");

        // Copy "my_fonts" into "dest_root" without trailing slash (creates dest_root/my_fonts)
        let csc_args = default_test_args(
            vec![src_fonts.clone(), dest_dir.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Now add a real untracked file INSIDE the copied subtree
        fs::write(
            dest_dir.join("my_fonts").join("untracked_in_fonts.ttf"),
            b"extra font",
        )
        .expect("write untracked font");

        let journal = find_cscjournal(&state);
        let verify_args = default_verify_args(journal, None);
        let res = run_csc_verify(&verify_args).expect("run csc-verify");

        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                // Untracked entry inside my_fonts MUST be reported
                assert!(out.contains(&format!(
                        "[UNTRACKED] {}",
                        Path::new("my_fonts")
                            .join("untracked_in_fonts.ttf")
                            .display()
                    )));
                // Sibling entries outside my_fonts MUST NOT be reported
                assert!(!out.contains(".dosbox"));
                assert!(!out.contains(".face"));
                assert!(!out.contains("[UNTRACKED] e"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_verify_json_output() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_json");
        let dest = temp.path().join("dest_json");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("sample.txt"), b"JSON verification sample")
            .expect("write sample");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        let journal = find_cscjournal(&state);
        let mut verify_args = default_verify_args(journal, None);
        verify_args.format = VerifyOutputFormat::Json;

        let res = run_csc_verify(&verify_args).expect("run json verifier");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let json_str = String::from_utf8(stdout).expect("valid utf8");
                let parsed: serde_json::Value =
                    serde_json::from_str(&json_str).expect("parse json");
                assert_eq!(parsed["total_manifest_entries"], 1, "{json_str}");
                assert_eq!(parsed["matched_entries"], 1);
                assert!(
                    parsed["changed_entries"]
                        .as_array()
                        .expect("array")
                        .is_empty()
                );
                assert!(
                    parsed["missing_entries"]
                        .as_array()
                        .expect("array")
                        .is_empty()
                );
                assert!(
                    parsed["untracked_entries"]
                        .as_array()
                        .expect("array")
                        .is_empty()
                );
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_cscv_disallows_incomplete_manifest_by_default() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_incomplete");
        let dest = temp.path().join("dest_incomplete");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("data.txt"), b"Incomplete test")
            .expect("write file");

        let mut args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        args.no_verify_after = true;
        args.verify_after = false;

        let res = run_csc(args).expect("run csc");
        match res {
            ToolResult::Immediate { exit_code, .. } => assert_eq!(exit_code, 0),
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }

        let journal = find_cscjournal(&state);

        // Verification without --allow-incomplete must fail
        let verify_args = default_verify_args(journal.clone(), None);
        let err = run_csc_verify(&verify_args)
            .err()
            .expect("must fail on incomplete manifest");
        assert!(
            err.to_string()
                .contains("incomplete or was not marked finished")
        );

        // Verification with --allow-incomplete must succeed
        let mut allow_args = default_verify_args(journal, None);
        allow_args.allow_incomplete = true;
        let res2 = run_csc_verify(&allow_args)
            .expect("run verifier with allow_incomplete");
        match res2 {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("OK - Directory matches manifest"));
            }
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }
    }

    #[crate::ctb_test]
    fn test_cscv_best_effort_reporting() {
        use filetime::{FileTime, set_file_mtime};

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_be");
        let dest = temp.path().join("dest_be");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("item.txt");
        fs::write(&file, b"best effort test payload").expect("write file");

        let args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(args).expect("run csc");

        let journal = find_cscjournal(&state);

        // Modify mtime on destination by 1 second
        let dest_file = dest.join("item.txt");
        let meta = fs::metadata(&dest_file).expect("metadata");
        let mtime_sec =
            FileTime::from_last_modification_time(&meta).unix_seconds();
        set_file_mtime(
            &dest_file,
            FileTime::from_unix_time(mtime_sec.saturating_add(1), 0),
        )
        .expect("set mtime");

        // Strict verification: fails with MtimeMismatch
        let mut strict_args = default_verify_args(journal.clone(), None);
        strict_args.best_effort = false;
        let res = run_csc_verify(&strict_args).expect("run strict verifier");
        match res {
            ToolResult::Immediate {
                exit_code, stdout, ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Mtime mismatch"));
            }
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }

        // Best-effort verification: passes, reports ignored differences, and does NOT claim perfection
        let mut be_args = default_verify_args(journal, None);
        be_args.best_effort = true;
        let res2 = run_csc_verify(&be_args).expect("run best effort verifier");
        match res2 {
            ToolResult::Immediate {
                exit_code, stdout, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("OK - Directory matches manifest in best-effort mode; ignored"));
                assert!(out.contains("timestamp"));
                assert!(!out.contains("Directory matches manifest perfectly"));
            }
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_csc_verify_caveats_without_strict() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_caveats");
        let dest = temp.path().join("dest_caveats");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("sample.txt"), b"Caveat verification test")
            .expect("write sample");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        let journal = find_cscjournal(&state);

        // Standard verification without strict settings
        let mut verify_args = default_verify_args(journal.clone(), None);
        verify_args.best_effort = true;
        verify_args.strict = false;
        verify_args.ignore_atime = true;
        verify_args.ignore_ctime = true;

        let res =
            run_csc_verify(&verify_args).expect("run verifier without strict");
        match res {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("OK - Directory matches manifest"));
                assert!(!out.contains("Directory matches manifest perfectly"));
                assert!(out.contains("Caveats:"));
                assert!(out.contains("Access times (atime) not verified"));
                assert!(out.contains("Change times (ctime) not verified"));
            }
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }

        // Alter atime on destination
        let dest_file = dest.join("sample.txt");
        let orig_meta = fs::metadata(&dest_file).expect("metadata");
        let orig_atime = filetime::FileTime::from_unix_time(
            orig_meta.atime().saturating_add(100),
            0,
        );
        let orig_mtime =
            filetime::FileTime::from_unix_time(orig_meta.mtime(), 0);
        filetime::set_file_times(&dest_file, orig_atime, orig_mtime)
            .expect("alter atime");

        // Strict verification must catch differences and fail
        let mut strict_args = default_verify_args(journal, None);
        strict_args.strict = true;

        let res_strict =
            run_csc_verify(&strict_args).expect("run strict verifier");
        match res_strict {
            ToolResult::Immediate {
                stdout, exit_code, ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(
                    out.contains("mismatch")
                        || out.contains("Discrepancies detected")
                );
            }
            ToolResult::Streaming { .. } => {
                panic!("Expected Immediate ToolResult")
            }
        }
    }
}
