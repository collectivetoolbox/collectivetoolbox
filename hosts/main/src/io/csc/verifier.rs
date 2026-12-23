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

//! Manifest verification engine auditing filesystem directory trees against
//! manifests recorded by `csc`. Reports content changes, missing items, untracked
//! files, and metadata differences.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::args::{CscVerifyArgs, VerifyOutputFormat};
use crate::journal::PLATFORM_WINDOWS;
use crate::journal::{
    JournalErrorRecord, read_journal_snapshot, resolve_journal_path,
};
use ctb_io::file::entity::{FileEntity, FileEntityKind};
use ctb_io::file::identity::{
    extract_file_identity, resolve_relative_path_for_os,
};
use ctb_io::file::link_path::LinkPath;
pub use ctb_io::file::verifier::IgnoredDifferences;
use ctb_io::file::verifier::{
    DiffKind, audit_entity_detailed, try_drop_system_caches,
};

mod manifest_verify;
pub use manifest_verify::*;
use ctb_utilities::cli::ToolResult;
use serde::Serialize;
use std::collections::HashSet;
#[cfg(all(test, unix))]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Checks if global kernel cache dropping is available.
/// If not, prints an immediate warning.
pub fn check_cache_flush_privileges() {
    if !ctb_io::file::has_cache_flush_privileges() {
        eprintln!(
            "WARNING: Running without root / CAP_SYS_ADMIN privileges.\n         \
             Global kernel drop_caches (/proc/sys/vm/drop_caches) is unavailable.\n         \
             csc will use per-file POSIX_FADV_DONTNEED for cache eviction."
        );
    }
}

/// Classification of verification report source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum VerificationReportKind {
    ManifestVerification,
    PathDiff,
}

const fn default_report_kind() -> VerificationReportKind {
    VerificationReportKind::ManifestVerification
}

/// Collection of discrepancies detected for a specific relative file path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EntryDiff {
    pub relative_path: PathBuf,
    pub differences: Vec<DiffKind>,
}

/// Overall verification audit report for a directory tree or diff comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VerificationReport {
    #[serde(default = "default_report_kind")]
    pub report_kind: VerificationReportKind,
    pub target_directory: PathBuf,
    pub manifest_path: PathBuf,
    pub total_manifest_entries: usize,
    pub total_disk_entries_scanned: usize,
    pub matched_entries: usize,
    pub changed_entries: Vec<EntryDiff>,
    pub missing_entries: Vec<PathBuf>,
    pub untracked_entries: Vec<PathBuf>,
    pub ignored_differences: IgnoredDifferences,
    pub best_effort: bool,
    #[serde(default)]
    pub caveats: Vec<String>,
    #[serde(default)]
    pub recorded_errors: Vec<JournalErrorRecord>,
}

impl VerificationReport {
    /// Returns true if no discrepancies of any kind were detected.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.changed_entries.is_empty()
            && self.missing_entries.is_empty()
            && self.untracked_entries.is_empty()
            && self.recorded_errors.is_empty()
    }

    /// Formats the audit report into a human-readable text document.
    #[must_use]
    #[expect(
        clippy::let_underscore_must_use,
        reason = "Writing into in-memory String cannot fail"
    )]
    pub fn format_human_report(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let (
            header,
            source_lbl,
            target_lbl,
            target_subject,
            source_summary_lbl,
            missing_lbl,
            untracked_lbl,
            untracked_tag,
        ) = match self.report_kind {
            VerificationReportKind::ManifestVerification => (
                "--- CSC Manifest Verification Report ---",
                "Manifest:        ",
                "Target Directory:",
                "directory and manifest",
                "Manifest entries: ",
                "Missing Entries",
                "Untracked Entries",
                "[UNTRACKED]",
            ),
            VerificationReportKind::PathDiff => (
                "--- CSC Diff Report ---",
                "Path A:          ",
                "Path B:          ",
                "paths",
                "Path A entries:  ",
                "Missing in B",
                "Extra in B",
                "[EXTRA]",
            ),
        };
        let _ = writeln!(out, "{header}");
        let _ = writeln!(out, "{source_lbl} {}", self.manifest_path.display());
        let _ =
            writeln!(out, "{target_lbl} {}", self.target_directory.display());

        if self.is_clean() {
            let match_subject = match self.report_kind {
                VerificationReportKind::ManifestVerification => {
                    "Directory matches manifest"
                }
                VerificationReportKind::PathDiff => "Paths match",
            };
            if self.caveats.is_empty() {
                let _ = writeln!(
                    out,
                    "Status:           OK - {match_subject} perfectly."
                );
            } else if self.best_effort && !self.ignored_differences.is_empty() {
                let mut parts = Vec::new();
                if self.ignored_differences.ownership > 0 {
                    parts.push(format!(
                        "{} ownership difference{}",
                        self.ignored_differences.ownership,
                        if self.ignored_differences.ownership == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ));
                }
                if self.ignored_differences.timestamps > 0 {
                    parts.push(format!(
                        "{} timestamp difference{}",
                        self.ignored_differences.timestamps,
                        if self.ignored_differences.timestamps == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ));
                }
                if self.ignored_differences.permissions > 0 {
                    parts.push(format!(
                        "{} permission difference{}",
                        self.ignored_differences.permissions,
                        if self.ignored_differences.permissions == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ));
                }
                if self.ignored_differences.flags > 0 {
                    parts.push(format!(
                        "{} flag difference{}",
                        self.ignored_differences.flags,
                        if self.ignored_differences.flags == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ));
                }
                if self.ignored_differences.sparseness > 0 {
                    parts.push(format!(
                        "{} sparse file difference{}",
                        self.ignored_differences.sparseness,
                        if self.ignored_differences.sparseness == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ));
                }
                let details = parts.join(" and ");
                let _ = writeln!(
                    out,
                    "Status:           OK - {match_subject} in best-effort mode; ignored {details}."
                );
            } else {
                let _ =
                    writeln!(out, "Status:           OK - {match_subject}.");
            }
            let _ = writeln!(
                out,
                "Verified Entries: {} (0 discrepancies)",
                self.matched_entries
            );

            if !self.caveats.is_empty() {
                let _ = writeln!(out);
                let _ = writeln!(out, "Caveats:");
                for c in &self.caveats {
                    let _ = writeln!(out, "  - {c}");
                }
            }

            return out;
        }

        let _ = writeln!(
            out,
            "Status:           FAILED - Discrepancies detected between {target_subject}.\n"
        );

        if !self.recorded_errors.is_empty() {
            let _ = writeln!(
                out,
                "Recorded Copy Errors ({}):",
                self.recorded_errors.len()
            );
            for err in &self.recorded_errors {
                let _ = writeln!(
                    out,
                    "  - [{:?}] {}: {}",
                    err.stage,
                    err.path.display(),
                    err.error_message
                );
            }
            let _ = writeln!(out);
        }

        if !self.missing_entries.is_empty() {
            let _ = writeln!(
                out,
                "{missing_lbl} ({}):",
                self.missing_entries.len()
            );
            for m in &self.missing_entries {
                let _ = writeln!(out, "  [MISSING] {}", m.display());
            }
            let _ = writeln!(out);
        }

        if !self.untracked_entries.is_empty() {
            let _ = writeln!(
                out,
                "{untracked_lbl} ({}):",
                self.untracked_entries.len()
            );
            for u in &self.untracked_entries {
                let _ = writeln!(out, "  {untracked_tag} {}", u.display());
            }
            let _ = writeln!(out);
        }

        if !self.changed_entries.is_empty() {
            let _ = writeln!(
                out,
                "Changed Entries ({}):",
                self.changed_entries.len()
            );
            for entry in &self.changed_entries {
                let _ = writeln!(
                    out,
                    "  [CHANGED] {}",
                    entry.relative_path.display()
                );
                for diff in &entry.differences {
                    let _ = writeln!(out, "    - {diff}");
                }
            }
            let _ = writeln!(out);
        }

        let _ = writeln!(out, "Summary:");
        let _ = writeln!(
            out,
            "  {source_summary_lbl} {}",
            self.total_manifest_entries
        );
        let _ = writeln!(out, "  Clean matches:     {}", self.matched_entries);
        let _ = writeln!(
            out,
            "  Changed entries:   {}",
            self.changed_entries.len()
        );
        let _ =
            writeln!(out, "  {missing_lbl}:   {}", self.missing_entries.len());
        let _ = writeln!(
            out,
            "  {untracked_lbl}: {}",
            self.untracked_entries.len()
        );

        if !self.caveats.is_empty() {
            let _ = writeln!(out);
            let _ = writeln!(out, "Caveats:");
            for c in &self.caveats {
                let _ = writeln!(out, "  - {c}");
            }
        }

        out
    }

    /// Formats the audit report as JSON.
    pub fn format_json_report(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .context("Failed to serialize verification report to JSON")
    }
}

/// Performs verification of target directory against manifest according to options.
/// Result of an audit pass against a destination directory.
#[derive(Debug, Default)]
pub struct AuditPassResult {
    pub matched_entries: usize,
    pub changed_entries: Vec<EntryDiff>,
    pub missing_entries: Vec<PathBuf>,
    pub verified_paths: HashSet<PathBuf>,
    pub total_ignored: IgnoredDifferences,
}

/// Audits a sequence of expected entities against entries on disk in `target_dir`.
#[expect(
    clippy::too_many_lines,
    reason = "Comprehensive entity traversal and audit against target"
)]
pub fn audit_entries_against_target(
    target_dir: &Path,
    expected_entries: impl IntoIterator<Item = (PathBuf, FileEntity)>,
    audit_options: &ctb_io::file::verifier::EntityAuditOptions,
    strict_hardlink_paths: bool,
) -> Result<AuditPassResult> {
    let mut result = AuditPassResult::default();

    for (rel_path, entity) in expected_entries {
        if matches!(entity.kind, FileEntityKind::Directory)
            && (rel_path.as_os_str().is_empty() || rel_path == Path::new("."))
        {
            // For root directory itself, check directory attributes
            let (diffs, ignored) =
                audit_entity_detailed(target_dir, &entity, audit_options)?;
            result.total_ignored.ownership = result
                .total_ignored
                .ownership
                .saturating_add(ignored.ownership);
            result.total_ignored.timestamps = result
                .total_ignored
                .timestamps
                .saturating_add(ignored.timestamps);
            result.total_ignored.permissions = result
                .total_ignored
                .permissions
                .saturating_add(ignored.permissions);
            result.total_ignored.flags =
                result.total_ignored.flags.saturating_add(ignored.flags);
            result.total_ignored.sparseness = result
                .total_ignored
                .sparseness
                .saturating_add(ignored.sparseness);
            if !diffs.is_empty() && diffs != vec![DiffKind::MissingOnDisk] {
                result.changed_entries.push(EntryDiff {
                    relative_path: rel_path.clone(),
                    differences: diffs,
                });
            }
            continue;
        }

        let disk_rel_path = if let Some(mat_rel) =
            entity.metadata.materialized_relative_path()
        {
            mat_rel
        } else if audit_options.best_effort
            && std::fs::symlink_metadata(target_dir.join(&rel_path)).is_err()
        {
            let (adapted_host, _) =
                ctb_io::file::adapt_relative_path_for_materialization(
                    &rel_path,
                    cfg!(windows),
                );
            if adapted_host != rel_path
                && std::fs::symlink_metadata(target_dir.join(&adapted_host))
                    .is_ok()
            {
                adapted_host
            } else {
                let (adapted_win, _) =
                    ctb_io::file::adapt_relative_path_for_materialization(
                        &rel_path, true,
                    );
                if adapted_win != rel_path
                    && std::fs::symlink_metadata(target_dir.join(&adapted_win))
                        .is_ok()
                {
                    adapted_win
                } else {
                    rel_path.clone()
                }
            }
        } else {
            rel_path.clone()
        };

        result
            .verified_paths
            .insert(normalize_rel_path(&disk_rel_path));
        for stream in &entity.streams {
            if let Some(mat_stream_rel) =
                stream.entity.metadata.materialized_relative_path()
            {
                result
                    .verified_paths
                    .insert(normalize_rel_path(&mat_stream_rel));
            }
            let stream_name_opt = stream
                .entity
                .metadata
                .materialized_stream_name()
                .map(ctb_io::file::StreamName::from_bytes)
                .or_else(|| stream.name.clone())
                .or_else(|| {
                    if stream.kind
                        == ctb_io::file::StreamKind::MacOsResourceFork
                    {
                        Some(ctb_io::file::StreamName::from_str(
                            "com.apple.ResourceFork",
                        ))
                    } else {
                        None
                    }
                });
            if let Some(s_name) = stream_name_opt {
                let mut candidates = Vec::with_capacity(2);
                if let Ok(native_os) = s_name.to_os_string() {
                    candidates.push(native_os);
                }
                let lossy_os =
                    std::ffi::OsString::from(s_name.to_string_lossy().as_ref());
                if !candidates.contains(&lossy_os) {
                    candidates.push(lossy_os);
                }
                for stream_os in candidates {
                    let mut comp_os = disk_rel_path.as_os_str().to_os_string();
                    comp_os.push(":");
                    comp_os.push(stream_os);
                    let comp_rel = PathBuf::from(comp_os);
                    if target_dir.join(&comp_rel).symlink_metadata().is_ok() {
                        result
                            .verified_paths
                            .insert(normalize_rel_path(&comp_rel));
                    }
                }
            }
        }
        if !entity.streams.is_empty()
            || entity.metadata.apple.is_some()
            || entity
                .metadata
                .flags
                .as_ref()
                .is_some_and(|f| !f.is_empty())
        {
            if let Some(fname) = disk_rel_path.file_name() {
                let mut ad_name = std::ffi::OsString::from("._");
                ad_name.push(fname);
                let ad_rel = match disk_rel_path.parent() {
                    Some(p) if !p.as_os_str().is_empty() => p.join(&ad_name),
                    _ => PathBuf::from(&ad_name),
                };
                if ctb_io::file::is_apple_double_file(&target_dir.join(&ad_rel))
                {
                    result.verified_paths.insert(normalize_rel_path(&ad_rel));
                }
                let zip_rel = match disk_rel_path.parent() {
                    Some(p) if !p.as_os_str().is_empty() => {
                        Path::new("__MACOSX").join(p).join(&ad_name)
                    }
                    _ => Path::new("__MACOSX").join(&ad_name),
                };
                if ctb_io::file::is_apple_double_file(
                    &target_dir.join(&zip_rel),
                ) {
                    result.verified_paths.insert(normalize_rel_path(&zip_rel));
                    let mut anc = zip_rel.parent();
                    while let Some(p) = anc {
                        if p.as_os_str().is_empty() {
                            break;
                        }
                        result.verified_paths.insert(normalize_rel_path(p));
                        anc = p.parent();
                    }
                }
            }
            let neta_rel = if entity.is_dir() {
                disk_rel_path.join(".AppleDouble").join(".Parent")
            } else if let Some(fname) = disk_rel_path.file_name() {
                match disk_rel_path.parent() {
                    Some(p) if !p.as_os_str().is_empty() => {
                        p.join(".AppleDouble").join(fname)
                    }
                    _ => Path::new(".AppleDouble").join(fname),
                }
            } else {
                PathBuf::new()
            };
            if !neta_rel.as_os_str().is_empty()
                && ctb_io::file::is_apple_double_file(
                    &target_dir.join(&neta_rel),
                )
            {
                result.verified_paths.insert(normalize_rel_path(&neta_rel));
                if let Some(p) = neta_rel.parent() {
                    result.verified_paths.insert(normalize_rel_path(p));
                }
            }
        }
        let full_path = target_dir.join(&disk_rel_path);

        if let FileEntityKind::Hardlink {
            target_relative_path,
        } = &entity.kind
        {
            let mut tgt_rel = match target_relative_path
                .to_path_buf_for_materialization(strict_hardlink_paths)
            {
                Ok(p) => p,
                Err(e) => {
                    result.changed_entries.push(EntryDiff {
                        relative_path: rel_path.clone(),
                        differences: vec![DiffKind::IncompatiblePath {
                            reason: e.to_string(),
                        }],
                    });
                    continue;
                }
            };
            if audit_options.best_effort
                && std::fs::symlink_metadata(target_dir.join(&tgt_rel)).is_err()
            {
                let (adapted_tgt, _) =
                    ctb_io::file::adapt_relative_path_for_materialization(
                        &tgt_rel,
                        cfg!(windows),
                    );
                if adapted_tgt != tgt_rel
                    && std::fs::symlink_metadata(target_dir.join(&adapted_tgt))
                        .is_ok()
                {
                    tgt_rel = adapted_tgt;
                } else {
                    let (adapted_win, _) =
                        ctb_io::file::adapt_relative_path_for_materialization(
                            &tgt_rel, true,
                        );
                    if adapted_win != tgt_rel
                        && std::fs::symlink_metadata(
                            target_dir.join(&adapted_win),
                        )
                        .is_ok()
                    {
                        tgt_rel = adapted_win;
                    }
                }
            }
            let tgt_full = target_dir.join(&tgt_rel);

            match (
                std::fs::symlink_metadata(&full_path),
                std::fs::symlink_metadata(&tgt_full),
            ) {
                (Ok(m1), Ok(m2)) => {
                    let first_identity =
                        extract_file_identity(&full_path, &m1)?;
                    let target_identity =
                        extract_file_identity(&tgt_full, &m2)?;
                    if first_identity == target_identity {
                        result.matched_entries =
                            result.matched_entries.saturating_add(1);
                    } else {
                        result.changed_entries.push(EntryDiff {
                            relative_path: rel_path.clone(),
                            differences: vec![DiffKind::HardlinkMismatch {
                                expected_target: tgt_rel,
                                details: format!(
                                    "File identities differ: ({}:{}) vs ({}:{})",
                                    first_identity.device_id,
                                    first_identity.inode,
                                    target_identity.device_id,
                                    target_identity.inode
                                ),
                            }],
                        });
                    }
                }
                (Err(error), _)
                    if error.kind() != std::io::ErrorKind::NotFound =>
                {
                    return Err(error).with_context(|| {
                        format!(
                            "Failed to query hardlink metadata: {}",
                            full_path.display()
                        )
                    });
                }
                (_, Err(error))
                    if error.kind() != std::io::ErrorKind::NotFound =>
                {
                    return Err(error).with_context(|| {
                        format!(
                            "Failed to query hardlink target metadata: {}",
                            tgt_full.display()
                        )
                    });
                }
                (Err(_), _) => {
                    result.missing_entries.push(rel_path.clone());
                }
                (_, Err(_)) => {
                    result.changed_entries.push(EntryDiff {
                        relative_path: rel_path.clone(),
                        differences: vec![DiffKind::HardlinkMismatch {
                            expected_target: tgt_rel,
                            details: format!(
                                "Target hardlink file missing: {}",
                                tgt_full.display()
                            ),
                        }],
                    });
                }
            }
        } else {
            let (diffs, ignored) =
                audit_entity_detailed(&full_path, &entity, audit_options)?;
            result.total_ignored.ownership = result
                .total_ignored
                .ownership
                .saturating_add(ignored.ownership);
            result.total_ignored.timestamps = result
                .total_ignored
                .timestamps
                .saturating_add(ignored.timestamps);
            result.total_ignored.permissions = result
                .total_ignored
                .permissions
                .saturating_add(ignored.permissions);
            result.total_ignored.flags =
                result.total_ignored.flags.saturating_add(ignored.flags);
            result.total_ignored.sparseness = result
                .total_ignored
                .sparseness
                .saturating_add(ignored.sparseness);

            if diffs.is_empty() {
                result.matched_entries =
                    result.matched_entries.saturating_add(1);
            } else if diffs == vec![DiffKind::MissingOnDisk] {
                result.missing_entries.push(rel_path.clone());
            } else {
                result.changed_entries.push(EntryDiff {
                    relative_path: rel_path.clone(),
                    differences: diffs,
                });
            }
        }
    }

    Ok(result)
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
    fn test_verify_native_hardlink_identity() {
        let temp = tempdir().expect("create tempdir");
        let first = temp.path().join("first");
        let second = temp.path().join("second");
        let dest = temp.path().join("dest");
        let relocated = temp.path().join("relocated");
        let state = temp.path().join("state");
        fs::create_dir(&first).expect("create first root");
        fs::create_dir(&second).expect("create second root");
        fs::create_dir(&state).expect("create state");
        fs::write(first.join("shared"), b"shared payload")
            .expect("write shared file");
        fs::hard_link(first.join("shared"), second.join("linked"))
            .expect("create hardlink");
        run_csc(default_test_args(
            vec![first.clone(), second.clone(), dest.clone()],
            state.clone(),
        ))
        .expect("copy hardlinks across roots");
        let journal = find_cscjournal(&state);
        let journal_file = fs::OpenOptions::new()
            .write(true)
            .open(&journal)
            .expect("open journal");
        let journal_length =
            journal_file.metadata().expect("journal metadata").len();
        journal_file
            .set_len(journal_length.saturating_sub(1))
            .expect("remove completion marker");
        drop(journal_file);
        let description = journal.with_extension("cscdesc");
        if description.exists() {
            fs::remove_file(description).expect("remove completed description");
        }
        fs::hard_link(first.join("shared"), second.join("resumed"))
            .expect("create resumed link");
        let mut resume_args =
            default_test_args(vec![first, second, dest.clone()], state);
        resume_args.resume = Some(journal.clone());
        resume_args.overwrite = true;
        run_csc(resume_args).expect("resume hardlink copy");
        let shared_identity = ctb_io::file::identity::query_file_identity(
            &dest.join("first/shared"),
        )
        .expect("shared identity");
        assert_eq!(
            shared_identity,
            ctb_io::file::identity::query_file_identity(
                &dest.join("second/linked")
            )
            .expect("copied link identity")
        );
        assert_eq!(
            shared_identity,
            ctb_io::file::identity::query_file_identity(
                &dest.join("second/resumed")
            )
            .expect("resumed link identity")
        );
        fs::rename(&dest, &relocated).expect("relocate destination");
        let args =
            default_verify_args(journal.clone(), Some(relocated.clone()));
        let report =
            verify_directory_against_manifest(&args).expect("verify hardlinks");
        assert!(report.is_clean(), "{}", report.format_human_report());
        let snapshot = read_journal_snapshot(&journal).expect("read journal");
        let (raw_link, entity) = snapshot
            .committed_entities
            .iter()
            .find(|(_, entity)| {
                matches!(entity.kind, FileEntityKind::Hardlink { .. })
            })
            .expect("journal must record hardlink semantics");
        let link = resolve_relative_path_for_os(
            raw_link,
            snapshot.origin_platform == PLATFORM_WINDOWS,
        )
        .expect("resolve link path");
        let FileEntityKind::Hardlink {
            target_relative_path,
        } = &entity.kind
        else {
            panic!("expected hardlink");
        };
        let target = target_relative_path
            .to_path_buf()
            .expect("resolve target path");
        fs::remove_file(relocated.join(&link)).expect("remove hardlink");
        fs::write(relocated.join(&link), b"shared payload")
            .expect("write identical independent file");
        let report = verify_directory_against_manifest(&args)
            .expect("verify independent file");
        assert!(
            report
                .changed_entries
                .iter()
                .any(|entry| entry.relative_path == link
                    && entry.differences.iter().any(|diff| matches!(
                        diff,
                        DiffKind::HardlinkMismatch { .. }
                    )))
        );
        fs::remove_file(relocated.join(&link))
            .expect("remove independent file");
        let report = verify_directory_against_manifest(&args)
            .expect("verify missing link");
        assert!(report.missing_entries.contains(&link));
        fs::hard_link(relocated.join(&target), relocated.join(&link))
            .expect("restore hardlink");
        fs::remove_file(relocated.join(&target)).expect("remove target");
        let report = verify_directory_against_manifest(&args)
            .expect("verify missing target");
        assert!(
            report
                .changed_entries
                .iter()
                .any(|entry| entry.relative_path == link
                    && entry.differences.iter().any(|diff| matches!(
                        diff,
                        DiffKind::HardlinkMismatch { .. }
                    )))
        );
    }

    #[crate::ctb_test]
    fn test_verify_hardlink_metadata_errors_are_not_missing() {
        let temp = tempdir().unwrap();
        let destination = temp.path().join("destination");
        fs::create_dir(&destination).unwrap();
        fs::write(destination.join("existing"), b"payload").unwrap();
        let invalid_component = "x".repeat(300);
        let query_error =
            fs::symlink_metadata(destination.join(&invalid_component))
                .unwrap_err();
        let reported_missing =
            query_error.kind() == std::io::ErrorKind::NotFound;
        if reported_missing {
            assert!(
                ctb_io_environment::is_wine(),
                "Only WINE is expected to report an overlong component as missing"
            );
        }
        for (case, link, target, context) in [
            (
                "link",
                invalid_component.as_str(),
                "existing",
                "Failed to query hardlink metadata",
            ),
            (
                "target",
                "existing",
                invalid_component.as_str(),
                "Failed to query hardlink target metadata",
            ),
        ] {
            let journal = temp.path().join(format!("{case}.cscjournal"));
            let mut writer = crate::journal::StateJournal::create_at_path(
                &journal,
                &journal.with_extension("cscdesc"),
                &[],
                &destination,
            )
            .unwrap();
            let mut entity = ctb_io::file::FileEntity::from_vec(Vec::new());
            entity.identity.relative_path = Some(PathBuf::from(link));
            entity.kind = FileEntityKind::Hardlink {
                target_relative_path: LinkPath::from_bytes(
                    target.as_bytes(),
                    cfg!(windows),
                ),
            };
            writer.record_entity(&entity);
            writer.commit_batch().unwrap();
            writer.mark_completed().unwrap();
            drop(writer);
            let result = verify_directory_against_manifest(
                &default_verify_args(journal, None),
            );
            if reported_missing {
                let report = result.unwrap();
                assert!(!report.is_clean());
                if case == "link" {
                    assert!(
                        report.missing_entries.contains(&PathBuf::from(link))
                    );
                } else {
                    assert!(report.changed_entries.iter().any(|entry| {
                        entry.relative_path == PathBuf::from(link)
                            && entry.differences.iter().any(|difference| {
                                matches!(
                                    difference,
                                    DiffKind::HardlinkMismatch { .. }
                                )
                            })
                    }));
                }
                continue;
            }
            let error = result.unwrap_err();
            assert!(error.to_string().contains(context), "{error:#}");
            let io_error = error.downcast_ref::<std::io::Error>().unwrap();
            assert_eq!(io_error.kind(), query_error.kind());
        }
    }

    #[crate::ctb_test]
    fn test_verify_clean_directory() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_clean");
        let dest = temp.path().join("dest_clean");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(src.join("sub")).expect("create sub");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("hello.txt"), b"Hello verification!")
            .expect("write hello");
        fs::write(src.join("sub").join("data.bin"), b"binary payload")
            .expect("write data");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        let journal = find_cscjournal(&state);
        let verify_args = default_verify_args(journal, None);
        let res = run_csc_verify(&verify_args).expect("run verifier");

        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("OK - Directory matches manifest"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_verify_relocated_directory() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_reloc");
        let dest = temp.path().join("dest_reloc");
        let relocated = temp.path().join("dest_reloc_moved");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(src.join("nested")).expect("create nested");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("file.txt"), b"Relocated test data")
            .expect("write file");
        fs::write(src.join("nested").join("sub.txt"), b"nested data")
            .expect("write nested");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Move the destination folder to a relocated path
        fs::rename(&dest, &relocated).expect("rename dest");

        let journal = find_cscjournal(&state);
        // Verify with relocated folder specified
        let verify_args = default_verify_args(journal, Some(relocated));
        let res =
            run_csc_verify(&verify_args).expect("run verifier on relocated");

        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                let out = String::from_utf8_lossy(&stdout);
                assert_eq!(exit_code, 0, "{out}");
                assert!(out.contains("OK - Directory matches manifest"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_verify_detects_changed_content() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_changed");
        let dest = temp.path().join("dest_changed");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        fs::write(src.join("tampered.txt"), b"Original authentic content")
            .expect("write file");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Tamper with destination file content
        fs::write(dest.join("tampered.txt"), b"Modified corrupted content")
            .expect("tamper file");

        let journal = find_cscjournal(&state);
        let verify_args = default_verify_args(journal, None);
        let res = run_csc_verify(&verify_args).expect("run verifier");

        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(
                    exit_code, 1,
                    "Verification must fail on changed content"
                );
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("[CHANGED] tampered.txt"));
                assert!(out.contains("SHA-256 mismatch"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_verify_detects_metadata_mode_and_ignore_perms() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_meta");
        let dest = temp.path().join("dest_meta");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("script.sh");
        fs::write(&file, b"#!/bin/sh\necho test\n").expect("write file");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755))
            .expect("set mode");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Alter permissions on destination file
        fs::set_permissions(
            dest.join("script.sh"),
            fs::Permissions::from_mode(0o644),
        )
        .expect("alter mode");

        let journal = find_cscjournal(&state);

        // Strict verification: should detect permissions mismatch
        let verify_args = default_verify_args(journal.clone(), None);
        let res = run_csc_verify(&verify_args).expect("run strict verifier");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Permissions mismatch"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        // With --ignore-perms: should pass cleanly
        let mut ignored_args = default_verify_args(journal, None);
        ignored_args.ignore_perms = true;
        ignored_args.ignore_atime = true;
        let res2 = run_csc_verify(&ignored_args)
            .expect("run verifier with ignore_perms");
        match res2 {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains(
                    "OK - Directory matches manifest in best-effort mode"
                ));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }

    #[crate::ctb_test]
    fn test_verify_atime_and_ignore_atime() {
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_atime");
        let dest = temp.path().join("dest_atime");
        let state = temp.path().join("state_dir");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&state).expect("create state");

        let file = src.join("read_me.txt");
        fs::write(&file, b"Access time test payload").expect("write file");

        let initial_atime =
            filetime::FileTime::from_unix_time(1_600_000_000, 0);
        let initial_mtime =
            filetime::FileTime::from_unix_time(1_600_000_000, 0);
        filetime::set_file_times(&file, initial_atime, initial_mtime)
            .expect("set initial times");

        let csc_args = default_test_args(
            vec![PathBuf::from(format!("{}/", src.display())), dest.clone()],
            state.clone(),
        );
        run_csc(csc_args).expect("run csc");

        // Alter only atime on destination
        let modified_atime =
            filetime::FileTime::from_unix_time(1_700_000_000, 0);
        filetime::set_file_times(
            dest.join("read_me.txt"),
            modified_atime,
            initial_mtime,
        )
        .expect("alter atime");

        let journal = find_cscjournal(&state);

        // Default verification: should ignore atime by default and pass cleanly
        let verify_args = default_verify_args(journal.clone(), None);
        let res = run_csc_verify(&verify_args).expect("run default verifier");
        match res {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 0);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains(
                    "OK - Directory matches manifest in best-effort mode"
                ));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }

        // Opt-in with --check-atime: should detect atime mismatch
        let mut checked_args = default_verify_args(journal, None);
        checked_args.check_atime = true;
        let res2 = run_csc_verify(&checked_args)
            .expect("run verifier with check_atime");
        match res2 {
            ctb_utilities::cli::ToolResult::Immediate {
                stdout,
                exit_code,
                ..
            } => {
                assert_eq!(exit_code, 1);
                let out = String::from_utf8_lossy(&stdout);
                assert!(out.contains("Atime mismatch"));
            }
            _ => panic!("Expected Immediate ToolResult"),
        }
    }


    #[crate::ctb_test]
    fn test_verification_report_formatting_modes() {
        use crate::verifier::{VerificationReport, VerificationReportKind};
        use ctb_io::file::verifier::IgnoredDifferences;

        // 1. Clean report with no caveats (strictest settings)
        let strict_clean = VerificationReport {
            report_kind: VerificationReportKind::ManifestVerification,
            target_directory: PathBuf::from("/target"),
            manifest_path: PathBuf::from("/manifest.cscjournal"),
            total_manifest_entries: 5,
            total_disk_entries_scanned: 5,
            matched_entries: 5,
            changed_entries: Vec::new(),
            missing_entries: Vec::new(),
            untracked_entries: Vec::new(),
            ignored_differences: IgnoredDifferences::default(),
            best_effort: false,
            caveats: Vec::new(),
            recorded_errors: Vec::new(),
        };
        let out = strict_clean.format_human_report();
        assert!(out.contains(
            "Status:           OK - Directory matches manifest perfectly."
        ));
        assert!(!out.contains("Caveats:"));

        // 2. Clean report with caveats (non-strict settings)
        let non_strict_clean = VerificationReport {
            report_kind: VerificationReportKind::ManifestVerification,
            target_directory: PathBuf::from("/target"),
            manifest_path: PathBuf::from("/manifest.cscjournal"),
            total_manifest_entries: 5,
            total_disk_entries_scanned: 5,
            matched_entries: 5,
            changed_entries: Vec::new(),
            missing_entries: Vec::new(),
            untracked_entries: Vec::new(),
            ignored_differences: IgnoredDifferences::default(),
            best_effort: false,
            caveats: vec![
                "Access times (atime) not verified (use --check-atime or --strict to check)".to_string(),
                "Change times (ctime) not verified (use --check-ctime or --strict to check)".to_string(),
            ],
            recorded_errors: Vec::new(),
        };
        let out2 = non_strict_clean.format_human_report();
        assert!(
            out2.contains("Status:           OK - Directory matches manifest.")
        );
        assert!(!out2.contains("Directory matches manifest perfectly"));
        assert!(out2.contains("Caveats:"));
        assert!(out2.contains("Access times (atime) not verified"));
        assert!(out2.contains("Change times (ctime) not verified"));

        // 3. Clean report in best-effort mode with ignored differences
        let be_clean = VerificationReport {
            report_kind: VerificationReportKind::ManifestVerification,
            target_directory: PathBuf::from("/target"),
            manifest_path: PathBuf::from("/manifest.cscjournal"),
            total_manifest_entries: 5,
            total_disk_entries_scanned: 5,
            matched_entries: 5,
            changed_entries: Vec::new(),
            missing_entries: Vec::new(),
            untracked_entries: Vec::new(),
            ignored_differences: IgnoredDifferences {
                ownership: 0,
                timestamps: 2,
                permissions: 0,
                flags: 0,
                sparseness: 0,
            },
            best_effort: true,
            caveats: vec![
                "Access times (atime) not verified (use --check-atime or --strict to check)".to_string(),
                "Change times (ctime) not verified (use --check-ctime or --strict to check)".to_string(),
                "Best-effort mode: ignored 2 timestamp differences".to_string(),
            ],
            recorded_errors: Vec::new(),
        };
        let out3 = be_clean.format_human_report();
        assert!(out3.contains("Status:           OK - Directory matches manifest in best-effort mode; ignored 2 timestamp differences."));
        assert!(!out3.contains("Directory matches manifest perfectly"));
        assert!(out3.contains("Caveats:"));
        assert!(out3.contains("ignored 2 timestamp differences"));

        // 4. Path diff mode report
        let diff_clean = VerificationReport {
            report_kind: VerificationReportKind::PathDiff,
            target_directory: PathBuf::from("/path/b"),
            manifest_path: PathBuf::from("/path/a"),
            total_manifest_entries: 3,
            total_disk_entries_scanned: 3,
            matched_entries: 3,
            changed_entries: Vec::new(),
            missing_entries: Vec::new(),
            untracked_entries: Vec::new(),
            ignored_differences: IgnoredDifferences::default(),
            best_effort: false,
            caveats: Vec::new(),
            recorded_errors: Vec::new(),
        };
        let out4 = diff_clean.format_human_report();
        assert!(out4.contains("--- CSC Diff Report ---"));
        assert!(out4.contains("Path A:           /path/a"));
        assert!(out4.contains("Path B:           /path/b"));
        assert!(out4.contains("Status:           OK - Paths match perfectly."));
        assert!(out4.contains("Verified Entries: 3 (0 discrepancies)"));

        // 5. Path diff mode report with differences
        let diff_fail = VerificationReport {
            report_kind: VerificationReportKind::PathDiff,
            target_directory: PathBuf::from("/path/b"),
            manifest_path: PathBuf::from("/path/a"),
            total_manifest_entries: 3,
            total_disk_entries_scanned: 3,
            matched_entries: 2,
            changed_entries: Vec::new(),
            missing_entries: vec![PathBuf::from("missing.txt")],
            untracked_entries: vec![PathBuf::from("extra.txt")],
            ignored_differences: IgnoredDifferences::default(),
            best_effort: false,
            caveats: Vec::new(),
            recorded_errors: Vec::new(),
        };
        let out5 = diff_fail.format_human_report();
        assert!(out5.contains(
            "Status:           FAILED - Discrepancies detected between paths."
        ));
        assert!(out5.contains("Path A entries:   3"));
        assert!(out5.contains("Missing in B (1):"));
        assert!(out5.contains("Extra in B (1):"));
    }

    #[cfg(unix)]
    #[crate::ctb_test]
    fn test_sparse_verification_best_effort_filesystem_support() {
        use ctb_io::file::{
            FilesystemInfo, clear_filesystem_cache, extract_device_id,
            set_cached_filesystem_info,
        };

        let _fs_lock = ctb_io::file::FS_CACHE_TEST_MUTEX.lock().unwrap();
        let temp = tempdir().expect("create tempdir");
        let src = temp.path().join("src_sparse");
        let dest = temp.path().join("dest_sparse");
        let state = temp.path().join("state_sparse");
        fs::create_dir_all(&src).expect("create src");
        fs::create_dir_all(&dest).expect("create dest");
        fs::create_dir_all(&state).expect("create state");

        let dest_file_path = dest.join("sparse.bin");
        let size = 1_048_580_u64;
        fs::write(
            &dest_file_path,
            vec![0x7F_u8; usize::try_from(size).unwrap()],
        )
        .unwrap();
        fs::File::options()
            .write(true)
            .open(&dest_file_path)
            .unwrap()
            .sync_all()
            .unwrap();
        let mut expected = ctb_io::file::FileEntity::from_filesystem(
            &dest_file_path,
            Some(&dest),
        )
        .unwrap();
        // A deliberately incorrect expected layout keeps this policy fixture
        // independent of ZFS zero-block compression without changing the hash.
        let FileEntityKind::Regular {
            is_sparse, extents, ..
        } = &mut expected.kind
        else {
            panic!("Expected regular fixture");
        };
        *is_sparse = true;
        *extents = vec![
            ctb_io::file::Extent::Data {
                offset: 0,
                length: 6,
            },
            ctb_io::file::Extent::Hole {
                offset: 6,
                length: size.saturating_sub(10),
            },
            ctb_io::file::Extent::Data {
                offset: size.saturating_sub(4),
                length: 4,
            },
        ];
        let mut journal =
            crate::journal::StateJournal::create_new(&state, &[src], &dest)
                .unwrap();
        journal.record_entity(&expected);
        journal.commit_batch().unwrap();
        journal.mark_completed().unwrap();
        let journal_path = journal.journal_path().to_path_buf();
        drop(journal);

        let file = fs::File::open(&dest_file_path).expect("open dest");
        let still_sparse =
            match ctb_io::file::payload::get_file_extents(&file, size) {
                Ok(actual_extents) => actual_extents
                    .iter()
                    .any(|e| matches!(e, ctb_io::file::Extent::Hole { .. })),
                Err(err)
                    if ctb_io::file::is_unsupported_extent_query_error(
                        &err,
                    ) =>
                {
                    false
                }
                Err(err) => panic!("get extents: {err:#}"),
            };
        assert!(
            !still_sparse,
            "Nonzero fixture must provide allocated logical data ranges"
        );

        let meta = fs::metadata(&dest).expect("read dest metadata");
        let dev_id = extract_device_id(&meta)
            .expect("Sparse policy fixture requires filesystem identity");

        // 1. On known sparse filesystem (e.g. ext4):
        set_cached_filesystem_info(
            dev_id,
            FilesystemInfo {
                fs_type: "ext4".to_string(),
                resolution_nsec: 1,
            },
        );

        // Strict mode fails
        let mut strict_args =
            default_verify_args(journal_path.clone(), Some(dest.clone()));
        strict_args.best_effort = false;
        strict_args.strict = true;
        let res = run_csc_verify(&strict_args).expect("verify strict");
        if let ToolResult::Immediate { stdout, .. } = res {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("Sparse hole mismatch")
                    || out.contains("1 discrepancies detected")
            );
        }

        // Best-effort mode ALSO fails because ext4 supports sparse files
        let mut be_args =
            default_verify_args(journal_path.clone(), Some(dest.clone()));
        be_args.best_effort = true;
        be_args.strict = false;
        let res = run_csc_verify(&be_args).expect("verify best_effort on ext4");
        if let ToolResult::Immediate { stdout, .. } = res {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("Sparse hole mismatch")
                    || out.contains("1 discrepancies detected")
            );
        }

        // 2. On filesystem without sparse support (e.g. vfat):
        set_cached_filesystem_info(
            dev_id,
            FilesystemInfo {
                fs_type: "vfat".to_string(),
                resolution_nsec: 2_000_000_000,
            },
        );

        // Strict mode still fails
        let res_vfat_strict =
            run_csc_verify(&strict_args).expect("verify strict on vfat");
        if let ToolResult::Immediate { stdout, .. } = res_vfat_strict {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("Sparse hole mismatch")
                    || out.contains("1 discrepancies detected")
            );
        }

        // Best-effort mode succeeds, tolerates lost hole, and emits caveat!
        let res_vfat_be =
            run_csc_verify(&be_args).expect("verify best_effort on vfat");
        if let ToolResult::Immediate { stdout, .. } = res_vfat_be {
            let out = String::from_utf8_lossy(&stdout);
            assert!(
                out.contains("OK - Directory matches manifest in best-effort mode; ignored ")
                    && out.contains("1 sparse file difference"),
                "Unexpected report output: {out}"
            );
            assert!(
                out.contains("1 sparse file difference (materialized without holes due to filesystem limitations)"),
                "Expected caveat not found in report: {out}"
            );
        }

        clear_filesystem_cache();
    }
}
