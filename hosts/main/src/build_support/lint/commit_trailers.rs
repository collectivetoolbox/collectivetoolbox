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

//! Linter rule rejecting `Co-authored-by:` commit message trailers in Git history.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

const FORBIDDEN_TRAILER_KEY: &str = "co-authored-by";

/// Returns `(1-based line number, trimmed line)` for every `Co-authored-by:`
/// trailer line found in `message` (case-insensitive).
#[must_use]
pub fn find_forbidden_trailers_in_message(
    message: &str,
) -> Vec<(usize, String)> {
    let mut hits = Vec::new();
    for (idx, raw_line) in message.lines().enumerate() {
        let trimmed = raw_line.trim_start();
        if let Some(rest) = trimmed.get(FORBIDDEN_TRAILER_KEY.len()..)
            && let Some(prefix) = trimmed.get(..FORBIDDEN_TRAILER_KEY.len())
            && prefix.eq_ignore_ascii_case(FORBIDDEN_TRAILER_KEY)
            && rest.trim_start().starts_with(':')
        {
            hits.push((idx.saturating_add(1), trimmed.trim_end().to_string()));
        }
    }
    hits
}

/// Scans reachable commits on `HEAD` in `workspace_root` for `Co-authored-by:`
/// trailers. If `workspace_root` is not a Git repository (for example, an
/// exported source tarball), returns `(0, Vec::new())`.
pub fn check_workspace(workspace_root: &Path) -> Result<(usize, Vec<String>)> {
    let rev_check = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(workspace_root)
        .output();
    let Ok(rev_out) = rev_check else {
        return Ok((0, Vec::new()));
    };
    if !rev_out.status.success() {
        return Ok((0, Vec::new()));
    }

    let count_out = Command::new("git")
        .args(["rev-list", "--count", "HEAD"])
        .current_dir(workspace_root)
        .output()
        .context("failed to invoke `git rev-list --count HEAD`")?;
    if !count_out.status.success() {
        bail!(
            "`git rev-list --count HEAD` failed with status {}",
            count_out.status
        );
    }
    let commit_count: usize = String::from_utf8_lossy(&count_out.stdout)
        .trim()
        .parse()
        .context("failed to parse commit count from `git rev-list --count HEAD`")?;

    let log_out = Command::new("git")
        .args([
            "log",
            "--grep=co-authored-by",
            "-i",
            "--format=%H%x00%B%x1e",
            "HEAD",
        ])
        .current_dir(workspace_root)
        .output()
        .context("failed to invoke `git log` for commit-trailer check")?;
    if !log_out.status.success() {
        bail!(
            "`git log --grep=co-authored-by` failed with status {}",
            log_out.status
        );
    }

    let raw = String::from_utf8_lossy(&log_out.stdout);
    let mut violations = Vec::new();
    for record in raw.split('\x1e') {
        let rec = record.trim_matches(['\r', '\n']);
        if rec.is_empty() {
            continue;
        }
        let Some((sha, body)) = rec.split_once('\0') else {
            continue;
        };
        let short_sha = sha.get(..10).unwrap_or(sha); // Domain fallback: full SHA if shorter than 10 chars.
        let subject = body.lines().next().unwrap_or(""); // Domain fallback: empty subject on blank commit message.
        for (line_no, trailer_line) in find_forbidden_trailers_in_message(body)
        {
            violations.push(format!(
                "{short_sha} (\"{subject}\") line {line_no}: forbidden trailer `{trailer_line}`"
            ));
        }
    }

    Ok((commit_count, violations))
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
    fn test_find_forbidden_trailers_matches_case_insensitive_lines_only() {
        let clean = "feat(lint): reject Co-authored-by trailers in commit messages\n\nMentions Co-authored-by in prose without a trailer line.\n";
        assert!(find_forbidden_trailers_in_message(clean).is_empty());

        let bad = "docs: clarify bundle frame detection\n\nCo-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>\n  CO-AUTHORED-BY : Example <e@example.com>\n";
        let hits = find_forbidden_trailers_in_message(bad);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].0, 3);
        assert_eq!(hits[1].0, 4);
    }
}
