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

//! Source linters for StageL 3 (`.sl3`), StageR 3 (`.sr3`), and EM3 (`.em3`),
//! delegating analysis to the transpiled in-graph `std/formats/stager/lint`
//! implementation (`super::stagel_linter::bridge_lint_source`):
//!
//! 1. **Strict `<= 70`-column & formatting lint (`.sl3` and `.sr3` only, not `.em3`)**:
//!    - Maximum 70 Unicode scalar columns per line.
//!    - Mandatory 4 spaces per indentation level (no tabs, no trailing spaces).
//!    - Mandatory blank line before any verb definition at module top level.
//! 2. **Function length limit (`<= 300` lines across `.sl3`, `.sr3`, and `.em3`)**:
//!    - Bounds per-edit append-only graph growth on `Dc 2240..2241` routine
//!      value nodes in the absence of delta compression.
//! 3. **`unwrapOr` domain fallback rationale linter (`.sl3`, `.sr3`, and `.em3`)**:
//!    - Requires an explicit `: Reason for fallback: <why>` comment on every
//!      non-test `unwrapOr` occurrence, mirroring `super::unwrap_or`.
//! 4. **Top-level declaration docblock & `//!` inner docblock rules (`.sl3`, `.sr3`, and `.em3`)**:
//!    - Every top-level declaration must have at least one preceding contiguous
//!      column-0 comment line (`:`, `//`, `/* ... */`, or `#` in `.em3`; `:` in
//!      `.sl3`/`.sr3`) that is non-empty and is not a `@dc` directive or `//!`.
//!    - `//!` inner file docblocks are permitted only in `.em3` immediately
//!      after `@EM3Syntax(...)` (allowing only normal comments and blank lines
//!      in between, with no statements before `//!`).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Maximum permitted line length (in characters) for `.sl3` and `.sr3` files.
pub const MAX_SL3_SR3_LINE_COLS: usize = 70;

/// Maximum permitted routine length (in lines) across `.sl3`, `.sr3`, and `.em3`.
pub const MAX_ROUTINE_LINES: usize = 300;

/// Dialect classification for discovered language source files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangFileKind {
    StageL3,
    StageR3,
    Em3,
}

impl LangFileKind {
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        match path.extension().and_then(|e| e.to_str()) {
            Some("sl3") => Some(Self::StageL3),
            Some("sr3") => Some(Self::StageR3),
            Some("em3") => Some(Self::Em3),
            _ => None,
        }
    }

    #[must_use]
    pub const fn enforces_79_cols_and_sl_style(self) -> bool {
        matches!(self, Self::StageL3 | Self::StageR3)
    }

    #[must_use]
    const fn bridge_code(self) -> u8 {
        match self {
            Self::StageL3 => 0,
            Self::StageR3 => 1,
            Self::Em3 => 2,
        }
    }
}

/// A single style or function-size violation in a `.sl3`, `.sr3`, or `.em3` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagelLintViolation {
    pub file: String,
    pub line: usize,
    pub message: String,
}

/// Aggregated report across all `.sl3`, `.sr3`, and `.em3` files in the workspace.
#[derive(Debug, Default)]
pub struct StagelLintReport {
    pub files_checked: usize,
    pub style_and_fn_violations: Vec<StagelLintViolation>,
    pub unwrap_or_total: usize,
    pub unwrap_or_verified: usize,
    pub unwrap_or_unverified: Vec<(String, usize, String)>,
    pub unwrap_or_warnings: Vec<(String, usize, String)>,
}

impl StagelLintReport {
    pub fn merge(&mut self, other: Self) {
        self.files_checked =
            self.files_checked.saturating_add(other.files_checked);
        self.style_and_fn_violations
            .extend(other.style_and_fn_violations);
        self.unwrap_or_total =
            self.unwrap_or_total.saturating_add(other.unwrap_or_total);
        self.unwrap_or_verified = self
            .unwrap_or_verified
            .saturating_add(other.unwrap_or_verified);
        self.unwrap_or_unverified.extend(other.unwrap_or_unverified);
        self.unwrap_or_warnings.extend(other.unwrap_or_warnings);
    }

    #[must_use]
    pub fn has_failures(&self) -> bool {
        !self.style_and_fn_violations.is_empty()
            || !self.unwrap_or_unverified.is_empty()
    }
}

/// Recursively discovers all `.sl3`, `.sr3`, and `.em3` files under `workspace_root`
/// (excluding build/vendor/VCS directories).
pub fn discover_lang_files(workspace_root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    collect_lang_files_recursive(workspace_root, workspace_root, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect_lang_files_recursive(
    root: &Path,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)
        .with_context(|| format!("failed to read directory {}", dir.display()))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);

    for entry in entries {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            if dir == root
                && matches!(
                    name,
                    "target" | "built" | "vendor" | "node_modules" | "ci-logs"
                )
            {
                continue;
            }
            collect_lang_files_recursive(root, &path, out)?;
            continue;
        }
        if LangFileKind::from_path(&path).is_some() {
            out.push(path);
        }
    }
    Ok(())
}

fn decode_raw_lint_items(
    items: &[super::stagel_linter::RawLintItem],
) -> Vec<(String, usize, String)> {
    items
        .iter()
        .map(|(f, ln, m)| {
            (
                String::from_utf8_lossy(f).into_owned(),
                // Reason for fallback: 1-based source line numbers saturate to usize::MAX on 32-bit targets if overflowing.
                usize::try_from(*ln).unwrap_or(usize::MAX),
                String::from_utf8_lossy(m).into_owned(),
            )
        })
        .collect()
}

/// Lints a single `.sl3`, `.sr3`, or `.em3` file's contents via the transpiled
/// in-graph `std/formats/stager/lint` implementation.
#[must_use]
#[allow(
    clippy::unreachable,
    reason = "Deterministic transpiled bridgeLintSource always returns 3 summary counters and 3 diagnostic lists"
)]
pub fn lint_lang_source(
    rel_path: &str,
    kind: LangFileKind,
    content: &str,
) -> StagelLintReport {
    let (counts, lists) = super::stagel_linter::bridge_lint_source(
        kind.bridge_code(),
        rel_path.as_bytes(),
        content.as_bytes(),
    );
    let &[fc, uo_tot, uo_ver] = counts.as_ref() else {
        unreachable!("bridgeLintSource always returns 3 summary counters");
    };
    let [viol_raw, unv_raw, warn_raw] = lists.as_ref() else {
        unreachable!("bridgeLintSource always returns 3 diagnostic lists");
    };
    let style_and_fn_violations = decode_raw_lint_items(viol_raw)
        .into_iter()
        .map(|(file, line, message)| StagelLintViolation {
            file,
            line,
            message,
        })
        .collect();
    StagelLintReport {
        // Reason for fallback: file and occurrence counts saturate to usize::MAX on 32-bit targets if overflowing.
        files_checked: usize::try_from(fc).unwrap_or(usize::MAX),
        style_and_fn_violations,
        // Reason for fallback: occurrence count saturates to usize::MAX on 32-bit targets if overflowing.
        unwrap_or_total: usize::try_from(uo_tot).unwrap_or(usize::MAX),
        // Reason for fallback: verified count saturates to usize::MAX on 32-bit targets if overflowing.
        unwrap_or_verified: usize::try_from(uo_ver).unwrap_or(usize::MAX),
        unwrap_or_unverified: decode_raw_lint_items(unv_raw),
        unwrap_or_warnings: decode_raw_lint_items(warn_raw),
    }
}

/// Lints all `.sl3`, `.sr3`, and `.em3` files in `workspace_root` and returns
/// the combined [`StagelLintReport`].
pub fn check_workspace(workspace_root: &Path) -> Result<StagelLintReport> {
    use rayon::prelude::*;

    let files = discover_lang_files(workspace_root)?;
    let per_file_reports: Vec<StagelLintReport> = files
        .par_iter()
        .filter_map(|file_path| {
            let kind = LangFileKind::from_path(file_path)?;
            // Reason for fallback: falls back to full path when file_path is outside workspace_root.
            let rel_path = file_path
                .strip_prefix(workspace_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .replace('\\', "/");
            Some(
                fs::read_to_string(file_path)
                    .with_context(|| {
                        format!("failed to read {}", file_path.display())
                    })
                    .map(|content| lint_lang_source(&rel_path, kind, &content)),
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let mut combined = StagelLintReport::default();
    for file_rep in per_file_reports {
        combined.merge(file_rep);
    }
    Ok(combined)
}

/// Standalone CLI entry point for `ctb-lint stagel`.
pub fn run(workspace_root: &Path) -> Result<()> {
    let report = check_workspace(workspace_root)?;
    println!("=== Checking StageL 3 / StageR 3 / EM3 source lints ===");
    println!(
        "Checked {} SL3/SR3/EM3 file(s); unwrapOr occurrences: {} ({} verified, {} unverified).",
        report.files_checked,
        report.unwrap_or_total,
        report.unwrap_or_verified,
        report.unwrap_or_unverified.len()
    );
    for (file, line, warn) in &report.unwrap_or_warnings {
        println!("  {file}:{line}: {warn}");
    }
    if !report.style_and_fn_violations.is_empty() {
        eprintln!(
            "SL3/SR3/EM3 style & function-length lint failed ({} violation(s)):",
            report.style_and_fn_violations.len()
        );
        for v in &report.style_and_fn_violations {
            eprintln!("  {}:{}: {}", v.file, v.line, v.message);
        }
    }
    if !report.unwrap_or_unverified.is_empty() {
        eprintln!(
            "SL3/SR3/EM3 unwrapOr rationale lint failed ({} unverified occurrence(s)):",
            report.unwrap_or_unverified.len()
        );
        for (file, line, code) in &report.unwrap_or_unverified {
            eprintln!("  {file}:{line}: {code}");
        }
    }
    if report.has_failures() {
        bail!("SL3/SR3/EM3 linters reported violations");
    }
    println!("SL3/SR3/EM3 lint passed.");
    Ok(())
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
    fn test_70_col_and_blank_line_enforced_on_sr3_not_em3() {
        let overlong_line = format!("const s/msg \"{}\".", "x".repeat(65));
        let src = format!(
            "ns demo/lint.\n\n: Doc.\n{overlong_line}\n: Doc.\npub v/u32/f u32/x\n    /x.\n"
        );
        let sr3_rep = lint_lang_source("demo.sr3", LangFileKind::StageR3, &src);
        assert_eq!(sr3_rep.style_and_fn_violations.len(), 2);
        assert!(
            sr3_rep.style_and_fn_violations[0]
                .message
                .contains("70-char limit")
        );
        assert!(
            sr3_rep.style_and_fn_violations[1]
                .message
                .contains("mandatory blank line")
        );

        // `.em3` does NOT enforce 70-col or SL3/SR3 blank-line rules.
        let em3_rep = lint_lang_source("demo.em3", LangFileKind::Em3, &src);
        assert!(em3_rep.style_and_fn_violations.is_empty());
    }

    #[test]
    fn test_300_line_function_limit_across_sl3_sr3_and_em3() {
        let mut body =
            String::from("ns demo/big.\n\n: Oversized routine.\npub v/u32/huge u32/x\n");
        for _ in 0..300 {
            body.push_str("    const u32/tmp /x.\n");
        }
        body.push_str("    /x.\n");
        for kind in [
            LangFileKind::StageL3,
            LangFileKind::StageR3,
            LangFileKind::Em3,
        ] {
            let rep = lint_lang_source("big.sr3", kind, &body);
            assert_eq!(rep.style_and_fn_violations.len(), 1);
            assert!(
                rep.style_and_fn_violations[0]
                    .message
                    .contains("exceeds 300-line limit")
            );
        }
    }

    #[test]
    fn test_top_level_decl_docblock_required_across_sl3_sr3_and_em3() {
        let src = concat!(
            "ns demo/docs.\n",
            "use std/math: add ::.\n\n",
            ": Valid docblock before @dc.\n",
            ": @dc l100\n",
            "pub v/u32/good u32/x :: /x.\n\n",
            ": @dc l101\n",
            "pub v/u32/onlyDc u32/x :: /x.\n\n",
            ": Detached comment separated by blank line.\n\n",
            "struct detached:\n",
            "    u32/val.\n\n",
            "const u32/bareConst u32:1.\n",
        );
        for kind in [
            LangFileKind::StageL3,
            LangFileKind::StageR3,
            LangFileKind::Em3,
        ] {
            let rep = lint_lang_source("docs.sr3", kind, src);
            assert_eq!(rep.style_and_fn_violations.len(), 3);
            assert!(
                rep.style_and_fn_violations
                    .iter()
                    .all(|v| v.message.contains("missing a preceding docblock"))
            );
        }

        // `:`, `//`, `#`, and `/* ... */` comments all satisfy the docblock rule in EM3,
        // and `//!` inner docblocks are allowed strictly after `@EM3Syntax(...)` before statements.
        let em3_src = concat!(
            "#!/usr/bin/env em3\n",
            "@EM3Syntax(Default 3.0)\n",
            "/* License header\n",
            " * line 2\n",
            " */\n\n",
            "//! File inner docblock.\n\n",
            "// Slash docblock.\n",
            "// @dc l200\n",
            "pub v/u32/okSlash u32/x :: /x.\n\n",
            "# Hash docblock.\n",
            "fn okHash(u32 $x): u32 { return $x; }\n\n",
            "/* Block docblock. */\n",
            "class OkBlock {}\n",
        );
        let em3_rep = lint_lang_source("ok.em3", LangFileKind::Em3, em3_src);
        assert!(
            em3_rep.style_and_fn_violations.is_empty(),
            "unexpected violations: {:?}",
            em3_rep.style_and_fn_violations
        );

        // `//!` before `@EM3Syntax(...)`, after statements, or in `.sr3` is rejected,
        // and `//!` does not satisfy a following declaration's docblock requirement.
        let bad_inner_before = "//! Too early\n@EM3Syntax(Default 3.0)\n";
        assert_eq!(
            lint_lang_source("b1.em3", LangFileKind::Em3, bad_inner_before)
                .style_and_fn_violations
                .len(),
            1
        );
        let bad_inner_after = "@EM3Syntax(Default 3.0)\nuse std/math: add.\n//! Too late\n";
        assert_eq!(
            lint_lang_source("b2.em3", LangFileKind::Em3, bad_inner_after)
                .style_and_fn_violations
                .len(),
            1
        );
        let bad_inner_as_decl_doc =
            "@EM3Syntax(Default 3.0)\n//! Inner doc\nfn missingOwnDoc(): void {}\n";
        assert_eq!(
            lint_lang_source(
                "b3.em3",
                LangFileKind::Em3,
                bad_inner_as_decl_doc
            )
            .style_and_fn_violations
            .len(),
            1
        );
        assert_eq!(
            lint_lang_source("b4.sr3", LangFileKind::StageR3, "//! Not allowed\n")
                .style_and_fn_violations
                .len(),
            1
        );
        let missing_grammar_doc = "@EM3Syntax(Default 3.0)\ngrammar G {}\n";
        assert_eq!(
            lint_lang_source("b5.em3", LangFileKind::Em3, missing_grammar_doc)
                .style_and_fn_violations
                .len(),
            1
        );
        let missing_report_doc =
            "@EM3Syntax(Default 3.0)\nreport Sales over Row {}\n";
        assert_eq!(
            lint_lang_source("b6.em3", LangFileKind::Em3, missing_report_doc)
                .style_and_fn_violations
                .len(),
            1
        );
        let missing_alias_and_opaque_doc =
            "@EM3Syntax(Default 3.0)\nalias A = u32;\nopaque B = u32;\n";
        assert_eq!(
            lint_lang_source(
                "b7.em3",
                LangFileKind::Em3,
                missing_alias_and_opaque_doc
            )
            .style_and_fn_violations
            .len(),
            2
        );
    }

    #[test]
    fn test_unwrap_or_linter_requires_reason_outside_tests() {
        let bad = concat!(
            "ns demo/unw.\n\n",
            "pub v/u32/f option/u32/x\n",
            "    test\n",
            "        in option/u32:none\n",
            "        out unwrapOr option/u32:none u32:0.\n",
            "    unwrapOr /x u32:0.\n",
        );
        let rep_bad = lint_lang_source("unw.sr3", LangFileKind::StageR3, bad);
        // The `unwrapOr` inside `test` is ignored; the body `unwrapOr` is flagged.
        assert_eq!(rep_bad.unwrap_or_total, 1);
        assert_eq!(rep_bad.unwrap_or_unverified.len(), 1);

        let good = concat!(
            "ns demo/unw.\n\n",
            "pub v/u32/f option/u32/x\n",
            "    : Reason for fallback: callers expect 0 when optional counter\n",
            "    : has not been initialized yet.\n",
            "    unwrapOr /x u32:0.\n",
        );
        let rep_good = lint_lang_source("unw.sr3", LangFileKind::StageR3, good);
        assert_eq!(rep_good.unwrap_or_total, 1);
        assert_eq!(rep_good.unwrap_or_verified, 1);
        assert!(rep_good.unwrap_or_unverified.is_empty());
    }

    #[test]
    fn test_transpiled_stagel_linter_workspace_and_edge_cases() {
        let ws_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let rep = check_workspace(ws_root).unwrap();
        assert!(
            rep.files_checked >= 80,
            "expected >= 80 SL3/SR3/EM3 files, found {}",
            rep.files_checked
        );
        assert!(
            !rep.has_failures(),
            "workspace SL3/SR3/EM3 lint reported failures: {:?} / {:?}",
            rep.style_and_fn_violations,
            rep.unwrap_or_unverified
        );

        let within_bounds = concat!(
            "ns demo/wb.\n\n: Doc.\npub v/u32/f option/u32/x\n",
            "    : Reason for fallback: index is always within bounds.\n",
            "    unwrapOr /x u32:0.\n",
        );
        let wb_rep = lint_lang_source("wb.sr3", LangFileKind::StageR3, within_bounds);
        assert_eq!(wb_rep.unwrap_or_warnings.len(), 1);
        assert!(wb_rep.unwrap_or_warnings[0].2.contains("within bounds"));

        let tabs_rep = lint_lang_source(
            "tabs.sl3",
            LangFileKind::StageL3,
            "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n\t/x. \n",
        );
        assert_eq!(tabs_rep.style_and_fn_violations.len(), 2);

        let ind_rep = lint_lang_source(
            "ind.sr3",
            LangFileKind::StageR3,
            "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n  /x.\n",
        );
        assert_eq!(ind_rep.style_and_fn_violations.len(), 1);
    }
}
