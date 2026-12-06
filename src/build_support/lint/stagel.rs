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

//! Source linters for StageL 3 (`.sl3`), StageR 3 (`.sr3`), and EM3 (`.em3`):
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

use super::unwrap_or::WITHIN_BOUNDS_WARNING;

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

/// Per-line comment classification across `.sl3`, `.sr3`, and `.em3`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum LineCommentKind {
    /// Not a comment-only line.
    Code,
    /// Line-1 `#!...` interpreter shebang in `.em3`.
    Shebang,
    /// `//!` inner file docblock line.
    InnerDoc(String),
    /// Normal comment line (`:`, `//`, `#`, or `/* ... */`), carrying trimmed body text.
    Normal { col0: bool, body: String },
}

/// Advances nested `/* ... */` block-comment depth across `text` (`*depth >= 1`
/// on entry), returning `(inside_before_outer_close, Some(after_outer_close))`
/// if the outermost `/*` closes on this line, or `(text, None)` otherwise.
fn advance_nested_block_comment<'a>(
    text: &'a str,
    depth: &mut usize,
) -> (&'a str, Option<&'a str>) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while let Some(&b) = bytes.get(i) {
        if b == b'/' && bytes.get(i.saturating_add(1)) == Some(&b'*') {
            *depth = depth.saturating_add(1);
            i = i.saturating_add(2);
            continue;
        }
        if b == b'*' && bytes.get(i.saturating_add(1)) == Some(&b'/') {
            *depth = depth.saturating_sub(1);
            if *depth == 0
                && let Some(before) = text.get(..i)
                && let Some(after) = text.get(i.saturating_add(2)..)
            {
                return (before, Some(after));
            }
            i = i.saturating_add(2);
            continue;
        }
        i = i.saturating_add(1);
    }
    (text, None)
}

/// Classifies every line in `lines` for comment and nested block-comment (`/* ... */`)
/// structure so multi-line `/* ... */` headers and docblocks are tracked accurately.
fn classify_source_lines(
    lines: &[&str],
    kind: LangFileKind,
) -> Vec<LineCommentKind> {
    let mut out = Vec::with_capacity(lines.len());
    let mut block_depth = 0usize;
    let mut block_started_at_col0 = false;

    for (idx, &line) in lines.iter().enumerate() {
        let col0 = !line.starts_with([' ', '\t']);
        let trimmed = line.trim();

        if block_depth > 0 {
            if let (before_close, Some(after_close)) =
                advance_nested_block_comment(trimmed, &mut block_depth)
            {
                let trailing = after_close.trim();
                if trailing.is_empty()
                    || trailing == "."
                    || trailing == ";"
                    || is_single_line_normal_comment(trailing, kind)
                {
                    out.push(LineCommentKind::Normal {
                        col0: block_started_at_col0,
                        body: before_close
                            .trim()
                            .trim_start_matches('*')
                            .trim()
                            .to_string(),
                    });
                } else {
                    out.push(LineCommentKind::Code);
                }
            } else {
                out.push(LineCommentKind::Normal {
                    col0: block_started_at_col0,
                    body: trimmed.trim_start_matches('*').trim().to_string(),
                });
            }
            continue;
        }

        if idx == 0 && kind == LangFileKind::Em3 && trimmed.starts_with("#!") {
            out.push(LineCommentKind::Shebang);
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("//!") {
            out.push(LineCommentKind::InnerDoc(rest.trim().to_string()));
            continue;
        }

        if trimmed == ":" {
            out.push(LineCommentKind::Normal {
                col0,
                body: String::new(),
            });
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix(": ") {
            out.push(LineCommentKind::Normal {
                col0,
                body: rest.trim().to_string(),
            });
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("//") {
            out.push(LineCommentKind::Normal {
                col0,
                body: rest.trim().to_string(),
            });
            continue;
        }

        if kind == LangFileKind::Em3 {
            if let Some(rest) = trimmed.strip_prefix('#') {
                out.push(LineCommentKind::Normal {
                    col0,
                    body: rest.trim().to_string(),
                });
                continue;
            }
            if let Some(after_open) = trimmed.strip_prefix("/*") {
                block_depth = 1;
                block_started_at_col0 = col0;
                if let (inside, Some(after_close)) =
                    advance_nested_block_comment(after_open, &mut block_depth)
                {
                    let trailing = after_close.trim();
                    if trailing.is_empty()
                        || trailing == "."
                        || trailing == ";"
                        || is_single_line_normal_comment(trailing, kind)
                    {
                        out.push(LineCommentKind::Normal {
                            col0,
                            body: inside
                                .trim()
                                .trim_matches('*')
                                .trim()
                                .to_string(),
                        });
                    } else {
                        out.push(LineCommentKind::Code);
                    }
                } else {
                    out.push(LineCommentKind::Normal {
                        col0,
                        body: after_open
                            .trim()
                            .trim_start_matches('*')
                            .trim()
                            .to_string(),
                    });
                }
                continue;
            }
        }

        out.push(LineCommentKind::Code);
    }

    out
}

fn is_single_line_normal_comment(trimmed: &str, kind: LangFileKind) -> bool {
    if trimmed == ":" || trimmed.starts_with(": ") {
        return true;
    }
    if trimmed.starts_with("//") && !trimmed.starts_with("//!") {
        return true;
    }
    kind == LangFileKind::Em3 && trimmed.starts_with('#')
}

fn is_any_comment_line(ck: &LineCommentKind) -> bool {
    !matches!(ck, LineCommentKind::Code)
}

/// Returns `true` if `lines[idx]` (at column 0) begins a top-level declaration
/// requiring a preceding docblock comment.
fn is_top_level_decl_line(
    lines: &[&str],
    classified: &[LineCommentKind],
    idx: usize,
    kind: LangFileKind,
    in_em3_file_sig: bool,
) -> bool {
    if in_em3_file_sig {
        return false;
    }
    let Some(&line) = lines.get(idx) else {
        return false;
    };
    if line.is_empty() || line.starts_with([' ', '\t']) {
        return false;
    }
    if classified.get(idx).is_some_and(is_any_comment_line) {
        return false;
    }
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.starts_with("ns ")
        || trimmed.starts_with("use ")
        || trimmed.starts_with("::")
        || trimmed.starts_with('}')
        || trimmed.starts_with(')')
    {
        return false;
    }
    if kind == LangFileKind::Em3 {
        let lower = trimmed.to_ascii_lowercase();
        return lower.starts_with("pub ")
            || lower.starts_with("fn ")
            || lower.starts_with("v/")
            || lower.starts_with("const ")
            || lower.starts_with("struct ")
            || lower.starts_with("alias ")
            || lower.starts_with("brand ")
            || lower.starts_with("opaque ")
            || lower.starts_with("type ")
            || lower.starts_with("enum ")
            || lower.starts_with("class ")
            || lower.starts_with("abstract class ")
            || lower.starts_with("interface ")
            || lower.starts_with("macro ")
            || lower.starts_with("grammar ")
            || lower.starts_with("token ")
            || lower.starts_with("rule ")
            || lower.starts_with("regex ")
            || lower.starts_with("report ");
    }
    true
}

/// Returns `true` if `lines[decl_idx]` has at least one contiguous preceding
/// column-0 normal comment line (`:`, `//`, `/* ... */`, or `#`, excluding `//!`
/// and `@dc`) that is non-empty.
fn has_preceding_docblock_comment(
    classified: &[LineCommentKind],
    decl_idx: usize,
) -> bool {
    let mut idx = decl_idx;
    while let Some(prev_idx) = idx.checked_sub(1) {
        let Some(LineCommentKind::Normal { col0: true, body }) =
            classified.get(prev_idx)
        else {
            break;
        };
        if !body.is_empty() && !body.starts_with("@dc") {
            return true;
        }
        idx = prev_idx;
    }
    false
}

fn is_top_level_verb_line(line: &str) -> Option<&str> {
    if line.starts_with("v/") {
        return Some(line);
    }
    if let Some(rest) = line.strip_prefix("pub ") {
        if rest.starts_with("v/") {
            return Some(rest);
        }
        if let Some(after_dc) = rest.strip_prefix("dc/")
            && let Some((_, tail)) = after_dc.split_once(' ')
            && tail.starts_with("v/")
        {
            return Some(tail);
        }
    }
    None
}

fn is_nested_verb_line(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix("const ")?;
    if rest.starts_with("v/") {
        Some(rest)
    } else {
        None
    }
}

fn extract_verb_display_name(v_sig: &str) -> String {
    let first_word = v_sig.split_whitespace().next().unwrap_or(v_sig);
    if first_word.ends_with(':')
        && let Some((_, after_dd)) =
            v_sig.split_once("}/").or_else(|| v_sig.split_once("::/"))
    {
        return after_dd
            .split_whitespace()
            .next()
            .unwrap_or(after_dd)
            .trim_end_matches(['.', ':'])
            .to_string();
    }
    if let Some((_, name)) = first_word.rsplit_once('/') {
        return name.trim_end_matches(['.', ':']).to_string();
    }
    first_word.to_string()
}

fn is_line_comment(classified: &[LineCommentKind], idx: usize) -> bool {
    classified.get(idx).is_some_and(is_any_comment_line)
}

/// Checks whether a routine starting at `sig_idx` (with leading indentation
/// `decl_indent`) uses an inline `:: expr.` single-statement body rather than an
/// indented block body.
fn inline_routine_end_idx(
    lines: &[&str],
    classified: &[LineCommentKind],
    sig_idx: usize,
    decl_indent: usize,
) -> Option<usize> {
    let param_cont_indent = decl_indent.saturating_add(8);
    let mut idx = sig_idx;
    while let Some(&line) = lines.get(idx) {
        if idx > sig_idx {
            let trimmed = line.trim();
            if trimmed.is_empty() || is_line_comment(classified, idx) {
                break;
            }
            let ind = line.bytes().take_while(|&b| b == b' ').count();
            if ind != param_cont_indent {
                break;
            }
        }
        let tokens = scan_code_words_on_line(line, classified.get(idx));
        if tokens.iter().any(|w| w == "::" || w == "}") {
            // Scan until the line that ends the inline routine statement with `.`.
            let mut end_i = idx;
            while let Some(&bline) = lines.get(end_i) {
                let btrimmed = bline.trim();
                if btrimmed.ends_with('.') || btrimmed.ends_with(';') {
                    return Some(end_i);
                }
                if end_i > idx
                    && !btrimmed.is_empty()
                    && !is_line_comment(classified, end_i)
                {
                    let bind = bline.bytes().take_while(|&b| b == b' ').count();
                    if bind <= decl_indent {
                        return Some(end_i.saturating_sub(1));
                    }
                }
                end_i = end_i.saturating_add(1);
            }
            return Some(lines.len().saturating_sub(1));
        }
        idx = idx.saturating_add(1);
    }
    None
}

/// Computes the inclusive 0-based ending line index of a top-level routine
/// declared at `sig_idx` (column 1), excluding trailing blank lines and
/// leading comments/`: @dc` belonging to the following top-level item.
fn compute_top_level_routine_end_idx(
    lines: &[&str],
    classified: &[LineCommentKind],
    sig_idx: usize,
) -> usize {
    if let Some(inline_end) =
        inline_routine_end_idx(lines, classified, sig_idx, 0)
    {
        return inline_end;
    }
    let mut next_top_idx = lines.len();
    let mut i = sig_idx.saturating_add(1);
    while let Some(&line) = lines.get(i) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !is_line_comment(classified, i) {
            let indent = line.bytes().take_while(|&b| b == b' ').count();
            if indent == 0 {
                next_top_idx = i;
                break;
            }
        }
        i = i.saturating_add(1);
    }

    // If `next_top_idx < lines.len()`, strip any contiguous col-0 comments
    // directly attached to `next_top_idx`, then strip trailing blank lines.
    let mut end_excl = next_top_idx;
    if next_top_idx < lines.len() {
        while let Some(prev_idx) = end_excl.checked_sub(1) {
            if prev_idx <= sig_idx {
                break;
            }
            if matches!(
                classified.get(prev_idx),
                Some(LineCommentKind::Normal { col0: true, .. })
            ) {
                end_excl = prev_idx;
            } else {
                break;
            }
        }
    }
    while let Some(prev_idx) = end_excl.checked_sub(1) {
        if prev_idx <= sig_idx {
            break;
        }
        let Some(&prev_line) = lines.get(prev_idx) else {
            break;
        };
        if prev_line.trim().is_empty() {
            end_excl = prev_idx;
        } else {
            break;
        }
    }
    end_excl.saturating_sub(1).max(sig_idx)
}

fn compute_nested_routine_end_idx(
    lines: &[&str],
    classified: &[LineCommentKind],
    sig_idx: usize,
    decl_indent: usize,
) -> usize {
    if let Some(inline_end) =
        inline_routine_end_idx(lines, classified, sig_idx, decl_indent)
    {
        return inline_end;
    }
    let mut end_excl = lines.len();
    let mut i = sig_idx.saturating_add(1);
    while let Some(&line) = lines.get(i) {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !is_line_comment(classified, i) {
            let indent = line.bytes().take_while(|&b| b == b' ').count();
            if indent <= decl_indent {
                end_excl = i;
                break;
            }
        }
        i = i.saturating_add(1);
    }
    while let Some(prev_idx) = end_excl.checked_sub(1) {
        if prev_idx <= sig_idx {
            break;
        }
        let Some(&prev_line) = lines.get(prev_idx) else {
            break;
        };
        let t = prev_line.trim();
        if t.is_empty() || is_line_comment(classified, prev_idx) {
            end_excl = prev_idx;
        } else {
            break;
        }
    }
    end_excl.saturating_sub(1).max(sig_idx)
}

/// Extracts non-literal, non-comment code tokens from a single source line.
fn scan_code_words_on_line(
    line: &str,
    ck: Option<&LineCommentKind>,
) -> Vec<String> {
    if ck.is_some_and(is_any_comment_line) {
        return Vec::new();
    }
    let trimmed_start = line.trim_start_matches([' ', '\t']);
    let bytes = trimmed_start.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while let Some(&b) = bytes.get(i) {
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            i = i.saturating_add(1);
            continue;
        }
        // Skip inline `//` or `#` comment if used in EM3 surface syntax.
        if (b == b'/' && bytes.get(i.saturating_add(1)) == Some(&b'/'))
            || b == b'#'
        {
            break;
        }
        if b == b'/' && bytes.get(i.saturating_add(1)) == Some(&b'*') {
            i = i.saturating_add(2);
            while let Some(&cb) = bytes.get(i) {
                if cb == b'*' && bytes.get(i.saturating_add(1)) == Some(&b'/') {
                    i = i.saturating_add(2);
                    break;
                }
                i = i.saturating_add(1);
            }
            continue;
        }
        // Skip `b"..."`, `"..."`, or `'...'` quoted literals.
        if (b == b'b' || b == b'B')
            && bytes.get(i.saturating_add(1)) == Some(&b'"')
        {
            i = i.saturating_add(2);
            skip_quoted_literal_on_line(bytes, &mut i, b'"');
            continue;
        }
        if b == b'"' || b == b'\'' {
            let quote = b;
            i = i.saturating_add(1);
            skip_quoted_literal_on_line(bytes, &mut i, quote);
            continue;
        }
        if b == b':' && bytes.get(i.saturating_add(1)) == Some(&b':') {
            out.push(String::from("::"));
            i = i.saturating_add(2);
            continue;
        }
        if matches!(b, b'.' | b';' | b'{' | b'}' | b'(' | b')' | b',') {
            i = i.saturating_add(1);
            continue;
        }
        let start = i;
        while let Some(&wb) = bytes.get(i) {
            if matches!(
                wb,
                b' ' | b'\t'
                    | b'\r'
                    | b'\n'
                    | b'.'
                    | b';'
                    | b'{'
                    | b'}'
                    | b'('
                    | b')'
                    | b','
                    | b'"'
                    | b'\''
            ) {
                break;
            }
            if wb == b':' && bytes.get(i.saturating_add(1)) == Some(&b':') {
                break;
            }
            i = i.saturating_add(1);
        }
        if let Some(slice) = bytes.get(start..i)
            && let Ok(word) = std::str::from_utf8(slice)
        {
            out.push(word.to_string());
        }
    }
    out
}

fn skip_quoted_literal_on_line(bytes: &[u8], i: &mut usize, quote: u8) {
    while let Some(&b) = bytes.get(*i) {
        *i = i.saturating_add(1);
        if b == quote {
            return;
        }
        if quote == b'"' && (b == b'/' || b == b'\\') {
            *i = i.saturating_add(1);
        }
    }
}

fn is_unwrap_or_token(word: &str) -> bool {
    let base = word.trim_end_matches(['?', '/']);
    matches!(
        base,
        "unwrapOr"
            | "unwrap_or"
            | "unwrapOrDefault"
            | "unwrap_or_default"
            | "unwrapOrElse"
            | "unwrap_or_else"
    )
}

fn has_non_empty_domain_reason(comment_block: &str) -> bool {
    if let Some((_, rest)) = comment_block.split_once("Reason for fallback:") {
        return !rest.trim().is_empty();
    }
    false
}

fn contains_within_bounds_phrase(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("within bounds")
        || lower.contains("within the bounds")
        || lower.contains("verified")
}

/// Collects a contiguous normal-comment block ending immediately above `anchor_idx`
/// (returning the joined comment text if any).
fn collect_comments_above<'a>(
    classified: &'a [LineCommentKind],
    anchor_idx: usize,
) -> String {
    let mut parts: Vec<&'a str> = Vec::new();
    let mut idx = anchor_idx;
    while let Some(prev_idx) = idx.checked_sub(1) {
        let Some(LineCommentKind::Normal { body, .. }) =
            classified.get(prev_idx)
        else {
            break;
        };
        parts.push(body.as_str());
        idx = prev_idx;
    }
    parts.reverse();
    parts.join(" ")
}

fn is_verified_unwrap_or_at_line(
    lines: &[&str],
    classified: &[LineCommentKind],
    line_idx: usize,
) -> bool {
    let Some(&cur_line) = lines.get(line_idx) else {
        return false;
    };
    if has_non_empty_domain_reason(cur_line) {
        return true;
    }

    // Walk up through continuation lines and enclosing local block/statement
    // headers (`const`, `let`, `set`, `if`, `elif`, `while`, `foreach`, `do`, `case`, `else`),
    // checking contiguous comment blocks immediately above each ancestor header
    // (mirroring `FallbackCall::parent_stmt_starts` in `super::unwrap_or`).
    let cur_indent = cur_line.bytes().take_while(|&b| b == b' ').count();
    let above_direct = collect_comments_above(classified, line_idx);
    if has_non_empty_domain_reason(&above_direct) {
        return true;
    }

    let mut min_indent_seen = cur_indent;
    let mut scan_idx = line_idx;
    while let Some(prev_idx) = scan_idx.checked_sub(1) {
        let Some(&pline) = lines.get(prev_idx) else {
            break;
        };
        let ptrimmed = pline.trim();
        if ptrimmed.is_empty() {
            break;
        }
        if is_line_comment(classified, prev_idx) {
            scan_idx = prev_idx;
            continue;
        }
        let pindent = pline.bytes().take_while(|&b| b == b' ').count();
        if pindent == 0 && is_top_level_verb_line(pline).is_some() {
            break;
        }
        if pindent <= min_indent_seen {
            min_indent_seen = pindent;
            let above_ancestor = collect_comments_above(classified, prev_idx);
            if has_non_empty_domain_reason(&above_ancestor) {
                return true;
            }
        }
        if pindent == 0 {
            break;
        }
        scan_idx = prev_idx;
    }

    false
}

fn check_stagel_fallback_warnings(
    rel_path: &str,
    classified: &[LineCommentKind],
    warnings: &mut Vec<(String, usize, String)>,
) {
    let mut i = 0usize;
    while let Some(ck) = classified.get(i) {
        if let LineCommentKind::Normal { body, .. } = ck
            && body.to_lowercase().contains("reason for fallback")
        {
            let line_num = i.saturating_add(1);
            let mut joined = body.clone();
            let mut j = i.saturating_add(1);
            while let Some(LineCommentKind::Normal { body: next_body, .. }) =
                classified.get(j)
            {
                joined.push(' ');
                joined.push_str(next_body);
                j = j.saturating_add(1);
            }
            if contains_within_bounds_phrase(&joined) {
                warnings.push((
                    rel_path.to_string(),
                    line_num,
                    WITHIN_BOUNDS_WARNING.to_string(),
                ));
            }
            i = j;
            continue;
        }
        i = i.saturating_add(1);
    }
}

/// Validates `//!` inner docblocks: disallowed in `.sl3`/`.sr3`, and in `.em3`
/// permitted strictly after `@EM3Syntax(...)` with only normal comments and
/// blank lines intervening (before any other statements/declarations).
fn check_inner_docblocks(
    rel_path: &str,
    lines: &[&str],
    classified: &[LineCommentKind],
    kind: LangFileKind,
    violations: &mut Vec<StagelLintViolation>,
) {
    let mut saw_em3_syntax = false;
    let mut saw_statement_after_syntax = false;
    let mut saw_statement_before_syntax = false;

    for (idx, ck) in classified.iter().enumerate() {
        let line_no = idx.saturating_add(1);
        match ck {
            LineCommentKind::Shebang | LineCommentKind::Normal { .. } => {}
            LineCommentKind::InnerDoc(_) => {
                if kind != LangFileKind::Em3 {
                    violations.push(StagelLintViolation {
                        file: rel_path.to_string(),
                        line: line_no,
                        message: String::from(
                            "inner docblock `//!` is only valid in `.em3` files right after `@EM3Syntax(...)`",
                        ),
                    });
                } else if !saw_em3_syntax
                    || saw_statement_before_syntax
                    || saw_statement_after_syntax
                {
                    violations.push(StagelLintViolation {
                        file: rel_path.to_string(),
                        line: line_no,
                        message: String::from(
                            "inner docblock `//!` is only permitted after `@EM3Syntax(...)` (with only normal comments and blank lines in between)",
                        ),
                    });
                }
            }
            LineCommentKind::Code => {
                let Some(&line) = lines.get(idx) else {
                    continue;
                };
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if kind == LangFileKind::Em3
                    && !saw_em3_syntax
                    && trimmed.to_ascii_lowercase().starts_with("@em3syntax(")
                {
                    saw_em3_syntax = true;
                } else if saw_em3_syntax {
                    saw_statement_after_syntax = true;
                } else {
                    saw_statement_before_syntax = true;
                }
            }
        }
    }
}

/// Lints a single `.sl3`, `.sr3`, or `.em3` file's contents.
pub fn lint_lang_source(
    rel_path: &str,
    kind: LangFileKind,
    content: &str,
) -> StagelLintReport {
    let mut report = StagelLintReport {
        files_checked: 1,
        ..Default::default()
    };
    let normalized = content.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    let classified = classify_source_lines(&lines, kind);

    check_inner_docblocks(
        rel_path,
        &lines,
        &classified,
        kind,
        &mut report.style_and_fn_violations,
    );

    // 1. Line length, 4-space indentation, and mandatory blank line before
    // top-level verbs (`.sl3` and `.sr3` ONLY — intentionally excluded for `.em3`).
    if kind.enforces_79_cols_and_sl_style() {
        for (idx, &line) in lines.iter().enumerate() {
            let line_no = idx.saturating_add(1);
            let cols = line.chars().count();
            if cols > MAX_SL3_SR3_LINE_COLS {
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: rel_path.to_string(),
                    line: line_no,
                    message: format!(
                        "line length is {cols} chars (exceeds {MAX_SL3_SR3_LINE_COLS}-char limit for SL3/SR3)"
                    ),
                });
            }
            if line.ends_with(' ') || line.ends_with('\t') {
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: rel_path.to_string(),
                    line: line_no,
                    message: String::from("trailing whitespace is disallowed"),
                });
            }
            if !line.is_empty() {
                if line.starts_with('\t')
                    || line
                        .bytes()
                        .take_while(|&b| b == b' ' || b == b'\t')
                        .any(|b| b == b'\t')
                {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: rel_path.to_string(),
                        line: line_no,
                        message: String::from(
                            "tab indentation is disallowed (mandatory 4 spaces per indentation level)",
                        ),
                    });
                } else {
                    let leading_spaces =
                        line.bytes().take_while(|&b| b == b' ').count();
                    if !leading_spaces.is_multiple_of(4) {
                        report.style_and_fn_violations.push(
                            StagelLintViolation {
                                file: rel_path.to_string(),
                                line: line_no,
                                message: format!(
                                    "indentation is {leading_spaces} spaces (mandatory 4 spaces per indentation level)"
                                ),
                            },
                        );
                    }
                }
            }
            if is_top_level_verb_line(line).is_some() {
                let mut block_start = idx;
                while let Some(prev_idx) = block_start.checked_sub(1) {
                    if matches!(
                        classified.get(prev_idx),
                        Some(LineCommentKind::Normal { col0: true, .. })
                    ) {
                        block_start = prev_idx;
                    } else {
                        break;
                    }
                }
                if let Some(prev_idx) = block_start.checked_sub(1)
                    && let Some(&prev_line) = lines.get(prev_idx)
                    && !prev_line.trim().is_empty()
                {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: rel_path.to_string(),
                        line: line_no,
                        message: String::from(
                            "missing mandatory blank line before top-level verb definition",
                        ),
                    });
                }
            }
        }
    }

    // 2. Top-level declaration docblock requirement across `.sl3`, `.sr3`, and `.em3`.
    let mut in_em3_file_sig = false;
    let mut seen_em3_code_after_header = false;
    for (idx, &line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if kind == LangFileKind::Em3
            && !is_line_comment(&classified, idx)
            && !trimmed.is_empty()
            && !trimmed.to_ascii_lowercase().starts_with("@em3syntax(")
        {
            if !seen_em3_code_after_header && trimmed.starts_with('(') {
                in_em3_file_sig = !trimmed.contains(')');
                seen_em3_code_after_header = true;
                continue;
            }
            if in_em3_file_sig {
                if trimmed.starts_with(')') || trimmed.contains("):") {
                    in_em3_file_sig = false;
                }
                continue;
            }
            seen_em3_code_after_header = true;
        }
        if is_top_level_decl_line(
            &lines,
            &classified,
            idx,
            kind,
            in_em3_file_sig,
        ) && !has_preceding_docblock_comment(&classified, idx)
        {
            report.style_and_fn_violations.push(StagelLintViolation {
                file: rel_path.to_string(),
                line: idx.saturating_add(1),
                message: String::from(
                    "top-level declaration is missing a preceding docblock comment (non-@dc comment line)",
                ),
            });
        }
    }

    // 3. Function length limit (`<= 300` lines across `.sl3`, `.sr3`, and `.em3`).
    for (idx, &line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || is_line_comment(&classified, idx) {
            continue;
        }
        let indent = line.bytes().take_while(|&b| b == b' ').count();
        if indent == 0
            && let Some(v_sig) = is_top_level_verb_line(line)
        {
            let end_idx =
                compute_top_level_routine_end_idx(&lines, &classified, idx);
            let fn_lines = end_idx.saturating_sub(idx).saturating_add(1);
            if fn_lines > MAX_ROUTINE_LINES {
                let fn_name = extract_verb_display_name(v_sig);
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: rel_path.to_string(),
                    line: idx.saturating_add(1),
                    message: format!(
                        "routine `{fn_name}` is {fn_lines} lines long (lines {}..={}; exceeds {MAX_ROUTINE_LINES}-line limit)",
                        idx.saturating_add(1),
                        end_idx.saturating_add(1)
                    ),
                });
            }
        } else if indent > 0
            && let Some(v_sig) = is_nested_verb_line(trimmed)
        {
            let end_idx = compute_nested_routine_end_idx(
                &lines,
                &classified,
                idx,
                indent,
            );
            let fn_lines = end_idx.saturating_sub(idx).saturating_add(1);
            if fn_lines > MAX_ROUTINE_LINES {
                let fn_name = extract_verb_display_name(v_sig);
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: rel_path.to_string(),
                    line: idx.saturating_add(1),
                    message: format!(
                        "nested routine `{fn_name}` is {fn_lines} lines long (lines {}..={}; exceeds {MAX_ROUTINE_LINES}-line limit)",
                        idx.saturating_add(1),
                        end_idx.saturating_add(1)
                    ),
                });
            }
        }
    }

    // 4. `unwrapOr` domain fallback rationale linter across `.sl3`, `.sr3`, and `.em3`
    // (skipping inline `test` blocks).
    check_stagel_fallback_warnings(
        rel_path,
        &classified,
        &mut report.unwrap_or_warnings,
    );

    let mut active_test_indent: Option<usize> = None;
    for (idx, &line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || is_line_comment(&classified, idx) {
            continue;
        }
        let indent = line.bytes().take_while(|&b| b == b' ').count();
        if let Some(t_indent) = active_test_indent {
            if indent > t_indent {
                continue;
            }
            active_test_indent = None;
        }
        if trimmed == "test" || trimmed.starts_with("test ") {
            active_test_indent = Some(indent);
            continue;
        }

        let words = scan_code_words_on_line(line, classified.get(idx));
        let unwrap_count = words.iter().filter(|w| is_unwrap_or_token(w)).count();
        if unwrap_count > 0 {
            let verified =
                is_verified_unwrap_or_at_line(&lines, &classified, idx);
            for _ in 0..unwrap_count {
                report.unwrap_or_total =
                    report.unwrap_or_total.saturating_add(1);
                if verified {
                    report.unwrap_or_verified =
                        report.unwrap_or_verified.saturating_add(1);
                } else {
                    report.unwrap_or_unverified.push((
                        rel_path.to_string(),
                        idx.saturating_add(1),
                        trimmed.to_string(),
                    ));
                }
            }
        }
    }

    report
}

/// Lints all `.sl3`, `.sr3`, and `.em3` files in `workspace_root` and returns
/// the combined [`StagelLintReport`].
pub fn check_workspace(workspace_root: &Path) -> Result<StagelLintReport> {
    let files = discover_lang_files(workspace_root)?;
    let mut combined = StagelLintReport::default();
    for file_path in &files {
        let Some(kind) = LangFileKind::from_path(file_path) else {
            continue;
        };
        let rel_path = file_path
            .strip_prefix(workspace_root)
            .unwrap_or(file_path)
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(file_path)
            .with_context(|| format!("failed to read {}", file_path.display()))?;
        let file_rep = lint_lang_source(&rel_path, kind, &content);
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

    fn run_bridge_lint(
        rel_path: &str,
        kind: LangFileKind,
        source: &str,
    ) -> StagelLintReport {
        let k = match kind {
            LangFileKind::StageL3 => 0u8,
            LangFileKind::StageR3 => 1u8,
            LangFileKind::Em3 => 2u8,
        };
        let (counts, lists) = crate::lint::stagel_linter::bridge_lint_source(
            k,
            rel_path.as_bytes(),
            source.as_bytes(),
        );
        let style_and_fn_violations = lists[0]
            .iter()
            .map(|(f, ln, m)| StagelLintViolation {
                file: String::from_utf8(f.to_vec()).unwrap(),
                line: usize::try_from(*ln).unwrap(),
                message: String::from_utf8(m.to_vec()).unwrap(),
            })
            .collect();
        let unwrap_or_unverified = lists[1]
            .iter()
            .map(|(f, ln, c)| {
                (
                    String::from_utf8(f.to_vec()).unwrap(),
                    usize::try_from(*ln).unwrap(),
                    String::from_utf8(c.to_vec()).unwrap(),
                )
            })
            .collect();
        let unwrap_or_warnings = lists[2]
            .iter()
            .map(|(f, ln, w)| {
                (
                    String::from_utf8(f.to_vec()).unwrap(),
                    usize::try_from(*ln).unwrap(),
                    String::from_utf8(w.to_vec()).unwrap(),
                )
            })
            .collect();
        StagelLintReport {
            files_checked: usize::try_from(counts[0]).unwrap(),
            style_and_fn_violations,
            unwrap_or_total: usize::try_from(counts[1]).unwrap(),
            unwrap_or_verified: usize::try_from(counts[2]).unwrap(),
            unwrap_or_unverified,
            unwrap_or_warnings,
        }
    }

    #[test]
    fn test_transpiled_stagel_linter_parity_across_workspace_and_edge_cases() {
        let ws_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let files = discover_lang_files(ws_root).unwrap();
        assert!(
            files.len() >= 80,
            "expected >= 80 SL3/SR3/EM3 files, found {}",
            files.len()
        );
        for file_path in &files {
            let kind = LangFileKind::from_path(file_path).unwrap();
            let rel = file_path
                .strip_prefix(ws_root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let src = fs::read_to_string(file_path).unwrap();
            let expected = lint_lang_source(&rel, kind, &src);
            let actual = run_bridge_lint(&rel, kind, &src);
            assert_eq!(actual.files_checked, expected.files_checked, "{rel}");
            assert_eq!(
                actual.style_and_fn_violations,
                expected.style_and_fn_violations,
                "violations mismatch on {rel}"
            );
            assert_eq!(
                actual.unwrap_or_total, expected.unwrap_or_total,
                "unwrap_or_total mismatch on {rel}"
            );
            assert_eq!(
                actual.unwrap_or_verified, expected.unwrap_or_verified,
                "unwrap_or_verified mismatch on {rel}"
            );
            assert_eq!(
                actual.unwrap_or_unverified, expected.unwrap_or_unverified,
                "unwrap_or_unverified mismatch on {rel}"
            );
            assert_eq!(
                actual.unwrap_or_warnings, expected.unwrap_or_warnings,
                "unwrap_or_warnings mismatch on {rel}"
            );
        }

        // Also check synthetic edge cases head-to-head across all 3 dialects:
        let mut huge =
            String::from("ns demo/big.\n\n: Doc.\npub v/u32/huge u32/x\n");
        for _ in 0..301 {
            huge.push_str("    const u32/tmp /x.\n");
        }
        huge.push_str("    /x.\n");
        let within_bounds = concat!(
            "ns demo/wb.\n\n: Doc.\npub v/u32/f option/u32/x\n",
            "    : Reason for fallback: index is always within bounds.\n",
            "    unwrapOr /x u32:0.\n",
        );
        let cases: &[(&str, LangFileKind, &str)] = &[
            ("huge.sl3", LangFileKind::StageL3, &huge),
            ("huge.sr3", LangFileKind::StageR3, &huge),
            ("huge.em3", LangFileKind::Em3, &huge),
            ("wb.sr3", LangFileKind::StageR3, within_bounds),
            (
                "tabs.sl3",
                LangFileKind::StageL3,
                "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n\t/x. \n",
            ),
            (
                "ind.sr3",
                LangFileKind::StageR3,
                "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n  /x.\n",
            ),
            (
                "inner.em3",
                LangFileKind::Em3,
                "//! Early\n@EM3Syntax(Default 3.0)\nfn f(): void {}\n",
            ),
        ];
        for &(name, kind, src) in cases {
            let expected = lint_lang_source(name, kind, src);
            let actual = run_bridge_lint(name, kind, src);
            assert_eq!(
                actual.style_and_fn_violations,
                expected.style_and_fn_violations,
                "synthetic violations mismatch on {name}"
            );
            assert_eq!(actual.unwrap_or_total, expected.unwrap_or_total, "{name}");
            assert_eq!(
                actual.unwrap_or_verified, expected.unwrap_or_verified,
                "{name}"
            );
            assert_eq!(
                actual.unwrap_or_unverified, expected.unwrap_or_unverified,
                "{name}"
            );
            assert_eq!(
                actual.unwrap_or_warnings, expected.unwrap_or_warnings,
                "{name}"
            );
        }
    }
}

