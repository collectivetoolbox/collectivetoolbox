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

//! Linter rule enforcing that non-generated source files stay under
//! `MAX_SOURCE_FILE_LINES` (2000 lines).
//!
//! Currently covers `.rs`, `.c`, `.sl3`, `.sr3`, `.em3`, `.js`/`.mjs`/`.cjs`/`.jsx`,
//! Python (`.py`), and Shell scripts (`.sh`, `.bash`, and extensionless `#!`
//! scripts). Scheme files are intentionally excluded for now.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rayon::prelude::*;

use super::headers;

/// Maximum exclusive line count for checked non-generated source files.
/// Files must have strictly fewer than `MAX_SOURCE_FILE_LINES` lines (`< 2000`).
pub const MAX_SOURCE_FILE_LINES: usize = 2000;

/// A violation representing a non-generated source file with `>= 2000` lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLengthViolation {
    pub file: PathBuf,
    pub line_count: usize,
}

/// Returns `true` if `path` has `.generated` in its filename, which is the
/// repository convention for generated files.
#[must_use]
pub fn is_generated_file(path: &Path) -> bool {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    file_name.contains(".generated")
}

/// Checks a slice of discovered source paths and returns `(checked_count, violations)`.
pub fn check_paths(paths: &[&PathBuf]) -> Result<(usize, Vec<FileLengthViolation>)> {
    let results: Vec<Result<Option<FileLengthViolation>>> = paths
        .par_iter()
        .map(|path| {
            if is_generated_file(path) {
                return Ok(None);
            }
            let content = fs::read_to_string(path).with_context(|| {
                format!("failed to read source file {}", path.display())
            })?;
            let line_count = content.lines().count();
            if line_count >= MAX_SOURCE_FILE_LINES {
                Ok(Some(FileLengthViolation {
                    file: (*path).clone(),
                    line_count,
                }))
            } else {
                Ok(None)
            }
        })
        .collect();

    let mut checked = 0usize;
    let mut violations = Vec::new();
    for res in results {
        checked = checked.saturating_add(1);
        if let Some(v) = res? {
            violations.push(v);
        }
    }
    violations.sort_by(|a, b| b.line_count.cmp(&a.line_count).then_with(|| a.file.cmp(&b.file)));
    Ok((checked, violations))
}

/// Checks already-discovered `.rs`, `.c`, `.sl3`/`.sr3`, `.em3`, `.js`, Python, and
/// Shell file slices without cloning them.
pub fn check_slices(
    rs_files: &[PathBuf],
    c_asm_files: &[PathBuf],
    stagel_files: &[PathBuf],
    em3_files: &[PathBuf],
    js_files: &[PathBuf],
    python_files: &[PathBuf],
    shell_files: &[PathBuf],
) -> Result<(usize, Vec<FileLengthViolation>)> {
    let c_files: Vec<&PathBuf> = c_asm_files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "c"))
        .collect();
    let mut paths: Vec<&PathBuf> = Vec::with_capacity(
        rs_files
            .len()
            .saturating_add(c_files.len())
            .saturating_add(stagel_files.len())
            .saturating_add(em3_files.len())
            .saturating_add(js_files.len())
            .saturating_add(python_files.len())
            .saturating_add(shell_files.len()),
    );
    paths.extend(rs_files);
    paths.extend(c_files);
    paths.extend(stagel_files);
    paths.extend(em3_files);
    paths.extend(js_files);
    paths.extend(python_files);
    paths.extend(shell_files);
    check_paths(&paths)
}

/// Checks all already-discovered `.rs`, `.c`, `.sl3`, `.sr3`, `.em3`, `.js`, Python,
/// and Shell files from `headers::DiscoveredFiles`.
pub fn check_discovered_files(
    discovered: &headers::DiscoveredFiles,
) -> Result<(usize, Vec<FileLengthViolation>)> {
    check_slices(
        &discovered.rs_files,
        &discovered.c_asm_files,
        &discovered.stagel_files,
        &discovered.em3_files,
        &discovered.js_files,
        &discovered.python_files,
        &discovered.shell_files,
    )
}

/// Discovers files in `workspace_root` and runs the file-length check.
pub fn check_workspace(
    workspace_root: &Path,
) -> Result<(usize, Vec<FileLengthViolation>)> {
    let discovered = headers::find_files(workspace_root)?;
    check_discovered_files(&discovered)
}

/// Runs the file-length linter from the CLI and prints results.
pub fn run(workspace_root: &Path) -> Result<()> {
    println!(
        "=== Checking source file line counts (< {MAX_SOURCE_FILE_LINES} lines) ==="
    );
    let (checked, violations) = check_workspace(workspace_root)?;
    if violations.is_empty() {
        println!(
            "file-length lint passed ({checked} .rs/.c/.sl3/.sr3/.em3/.js/Python/Shell files checked)."
        );
        Ok(())
    } else {
        eprintln!(
            "file-length lint failed: found {} non-generated file(s) with >= {MAX_SOURCE_FILE_LINES} lines:",
            violations.len()
        );
        for v in &violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!("  {}: {} lines", relative.display(), v.line_count);
        }
        bail!(
            "Split oversized non-generated source files into smaller modules (< {MAX_SOURCE_FILE_LINES} lines)."
        );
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
    use std::fmt::Write as _;

    #[test]
    fn test_is_generated_file_by_filename() {
        assert!(is_generated_file(Path::new("src/foo.generated.sl3")));
        assert!(is_generated_file(Path::new("src/foo.generated")));
        assert!(!is_generated_file(Path::new("src/generated/foo.py")));
        assert!(!is_generated_file(Path::new("src/foo.py")));
    }

    #[test]
    fn test_check_paths_flags_2000_lines_and_skips_generated() -> Result<()> {
        let dir = std::env::temp_dir()
            .join(format!("ctb_file_length_test_{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;
        let ok_file = dir.join("ok.py");
        let bad_file = dir.join("bad.py");
        let gen_file = dir.join("skip.generated.sl3");

        let mut ok_content = String::new();
        for i in 0..1999 {
            let _ = writeln!(ok_content, "# line {i}");
        }
        fs::write(&ok_file, ok_content)?;

        let mut bad_content = String::new();
        for i in 0..2000 {
            let _ = writeln!(bad_content, "# line {i}");
        }
        fs::write(&bad_file, bad_content)?;
        fs::write(&gen_file, "print(1)\n".repeat(2500))?;

        let paths = vec![&ok_file, &bad_file, &gen_file];
        let (checked, violations) = check_paths(&paths)?;
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(checked, 3);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].file, bad_file);
        assert_eq!(violations[0].line_count, 2000);
        Ok(())
    }
}
