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

//! Lint tool to check license headers, module docblocks, and module file naming
//! in Rust, Scheme, Dockerfile, Python, shell script, WAT, StageL, C/assembly,
//! JavaScript, TypeScript, CSS, HTML, and Markdown files.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::license_consts::{
    AGPL_3_0_ONLY_COPYRIGHT_BLOCK, AGPL_COPYRIGHT_BLOCK,
    C_AGPL_COPYRIGHT_BLOCK, C_AGPL_HEADER, WASMRT_LICENSE_HEADER,
    C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT, DEFAULT_AGPL_HEADER,
    DESCRIPTION_DETECTION, DETECTION_LICENSES_OTHER, FILE_ADDITIONAL_LICENSES,
    HASH_AGPL_HEADER, HASH_BSD_DARWIN_HEADER, HTML_AGPL_HEADER,
    JS_LIBREJS_AGPL_START, JS_LIBREJS_END, LICENSES_ADDITIONAL_MAC_SYSROOT,
    MARKDOWN_AGPL_HEADER, PAN_MIT_HEADER, SCHEME_GPL_HEADER,
    SPDX_HEADERS_DETECTION, STAGEL_AGPL_HEADER, WAT_AGPL_HEADER,
};
use anyhow::{Context, Result, bail};

mod add_headers;
pub use add_headers::*;
mod discovery;
pub use discovery::*;
mod file_linters;
pub use file_linters::*;

/// Determine whether a file is located in `src/formats/pan/`.
fn is_pan_file(file_path: &Path) -> bool {
    file_path
        .components()
        .any(|c| c.as_os_str() == "pan" || c.as_os_str() == "pan.rs")
        && file_path
            .to_string_lossy()
            .replace('\\', "/")
            .contains("formats/pan")
}

/// Determine whether a file is in the formats detection module. `detection.rs` or in
/// `detection/` or should have the same license headers.
fn is_detection_file(file_path: &Path) -> bool {
    let normalized = file_path.to_string_lossy().replace('\\', "/");
    let trimmed = normalized.strip_prefix("./").unwrap_or(&normalized);
    let relative = if let Some(pos) = trimmed.rfind("src/formats/") {
        trimmed.get(pos..).unwrap_or(trimmed)
    } else {
        trimmed
    };
    (relative.starts_with("src/formats/detection/")
        && relative.ends_with(".rs"))
        || relative == "src/formats/detection.rs"
        || relative == "src/formats/utilities/extension_rule.rs"
}

/// Determine whether a file is permitted to use an `AGPL-3.0-only` header.
/// Only `seabios_builder` (`seabios_builder.rs` and `seabios_builder/*.rs`) and
/// `seabios_tool.rs` are permitted.
fn is_allowed_agpl_only_file(file_path: &Path) -> bool {
    let normalized = file_path.to_string_lossy().replace('\\', "/");
    normalized.ends_with("src/build_support/seabios_builder.rs")
        || (normalized.contains("src/build_support/seabios_builder/")
            && normalized.ends_with(".rs"))
        || normalized.ends_with("src/build_support/bin/seabios_tool.rs")
}

/// Check if a word boundary match for target exists in text (case-insensitive).
fn contains_keyword(text: &str, keyword: &str) -> bool {
    let lower_text = text.to_ascii_lowercase();
    let lower_kw = keyword.to_ascii_lowercase();

    let mut start = 0;
    while let Some(pos) =
        lower_text.get(start..).and_then(|s| s.find(&lower_kw))
    {
        let actual_pos = start.saturating_add(pos);
        let end_pos = actual_pos.saturating_add(lower_kw.len());

        let prev_char = if actual_pos == 0 {
            None
        } else {
            lower_text
                .get(actual_pos.saturating_sub(1)..actual_pos)
                .and_then(|s| s.chars().next())
        };

        let next_char = lower_text
            .get(end_pos..end_pos.saturating_add(1))
            .and_then(|s| s.chars().next());

        let is_left_boundary =
            prev_char.is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let is_right_boundary =
            next_char.is_none_or(|c| !c.is_alphanumeric() && c != '_');

        if is_left_boundary && is_right_boundary {
            return true;
        }

        start = end_pos;
    }
    false
}

const LICENSING_COMMENT_KEYWORDS: &[&str] = &[
    "MIT",
    "APACHE",
    "GPL",
    "LGPL",
    "MPL",
    "BSD",
    "CC0",
    "ISC",
    "UNLICENSE",
    "WTFPL",
    "OFL",
    "ARTISTIC",
    "ZLIB",
    "NCSA",
    "SPDX",
    "COPYRIGHT",
];

fn text_has_licensing_keywords(text: &str) -> bool {
    LICENSING_COMMENT_KEYWORDS
        .iter()
        .any(|kw| contains_keyword(text, kw))
}

/// Check if any non-doc comment in a C/Rust/JS/TS file contains licensing keywords.
fn comment_contains_licensing_keywords(
    content: &str,
    allow_line_comments: bool,
) -> bool {
    let mut chars = content.chars().peekable();
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut active_quote: Option<char> = None;
    let mut is_doc_comment = false;
    let mut current_comment = String::new();

    while let Some(ch) = chars.next() {
        if let Some(q) = active_quote {
            if ch == '\\' {
                let _ = chars.next(); // skip escaped char
            } else if ch == q {
                active_quote = None;
            }
            continue;
        }

        if in_line_comment {
            if ch == '\n' {
                in_line_comment = false;
                if !is_doc_comment
                    && text_has_licensing_keywords(&current_comment)
                {
                    return true;
                }
                current_comment.clear();
                is_doc_comment = false;
            } else {
                current_comment.push(ch);
            }
            continue;
        }

        if in_block_comment {
            if ch == '*' && chars.peek() == Some(&'/') {
                let _ = chars.next();
                in_block_comment = false;
                if !is_doc_comment
                    && text_has_licensing_keywords(&current_comment)
                {
                    return true;
                }
                current_comment.clear();
                is_doc_comment = false;
            } else {
                current_comment.push(ch);
            }
            continue;
        }

        if ch == '"' || ch == '\'' || (allow_line_comments && ch == '`') {
            active_quote = Some(ch);
        } else if allow_line_comments && ch == '/' && chars.peek() == Some(&'/')
        {
            let _ = chars.next();
            in_line_comment = true;
            if chars.peek() == Some(&'!') {
                is_doc_comment = true;
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            let _ = chars.next();
            in_block_comment = true;
            if chars.peek() == Some(&'!') {
                is_doc_comment = true;
            }
        }
    }

    if (in_line_comment || in_block_comment)
        && !is_doc_comment
        && text_has_licensing_keywords(&current_comment)
    {
        return true;
    }

    false
}

/// Check if any HTML `<!-- ... -->` comment contains licensing keywords.
fn html_comment_contains_licensing_keywords(content: &str) -> bool {
    let mut rest = content;
    while let Some(start) = rest.find("<!--") {
        let after_open = rest.get(start.saturating_add(4)..).unwrap_or("");
        if let Some(end) = after_open.find("-->") {
            let comment = after_open.get(..end).unwrap_or("");
            if text_has_licensing_keywords(comment) {
                return true;
            }
            rest = after_open.get(end.saturating_add(3)..).unwrap_or("");
        } else {
            return text_has_licensing_keywords(after_open);
        }
    }
    false
}

#[derive(Debug)]
enum HeaderKind {
    DefaultAgpl,
    PanMit,
    DerivedThirdParty,
    AllowNonAgpl,
    Detection,
}

#[derive(Debug)]
struct ParsedHeader {
    kind: HeaderKind,
    header_end_line: usize,
    has_darwin_header: bool,
}

/// Normalize line endings to LF.
fn normalize_newlines(s: &str) -> String {
    s.replace("\r\n", "\n")
}

/// Determine whether a file is `scripts/compile-macos-sysroot.py`.
fn is_compile_macos_sysroot_py(file_path: &Path) -> bool {
    let normalized = file_path.to_string_lossy().replace('\\', "/");
    let trimmed = normalized.strip_prefix("./").unwrap_or(&normalized);
    trimmed == "scripts/compile-macos-sysroot.py"
        || trimmed.ends_with("/scripts/compile-macos-sysroot.py")
}

/// Format a C block-comment license bundle (`/* ... */`) as `#`-prefixed
/// comment lines suitable for Python scripts.
fn format_hash_license_footer(c_block: &str) -> String {
    let trimmed = c_block.trim();
    let without_open = trimmed.strip_prefix("/*").unwrap_or(trimmed);
    let inner = without_open
        .strip_suffix("*/")
        .unwrap_or(without_open)
        .trim();
    let mut out = String::new();
    for line in inner.lines() {
        if line.trim_end().is_empty() {
            out.push('#');
        } else {
            out.push_str("# ");
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// Check whether `normalized_content` ends with `expected_block` (ignoring
/// trailing empty lines and trailing end-of-line whitespace).
fn has_trailing_block(normalized_content: &str, expected_block: &str) -> bool {
    let lines: Vec<&str> = normalized_content.lines().collect();
    let expected_lines: Vec<&str> = expected_block.trim().lines().collect();
    if expected_lines.is_empty() {
        return true;
    }

    let mut end_idx = lines.len();
    while end_idx > 0
        && lines
            .get(end_idx.saturating_sub(1))
            .is_some_and(|l| l.trim().is_empty())
    {
        end_idx = end_idx.saturating_sub(1);
    }

    let Some(start_idx) = end_idx.checked_sub(expected_lines.len()) else {
        return false;
    };

    let tail = lines.get(start_idx..end_idx).unwrap_or_default();
    matches_line_block(tail, &expected_lines)
}

/// Append `footer_block` cleanly to the end of `normalized_content`.
fn append_trailing_block(
    normalized_content: &str,
    footer_block: &str,
) -> String {
    let trimmed_body = normalized_content.trim_end();
    let trimmed_footer = footer_block.trim();
    if trimmed_body.is_empty() {
        format!("{trimmed_footer}\n")
    } else {
        format!("{trimmed_body}\n\n{trimmed_footer}\n")
    }
}

/// Recursively collect non-hidden regular files under `dir` in sorted order.
fn find_regular_files_sorted(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| {
        format!("failed to read directory {}", dir.display())
    })? {
        entries.push(entry?.path());
    }
    entries.sort();
    for path in entries {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            find_regular_files_sorted(&path, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn is_spdx_comment_line(line: &str, allow_line_comments: bool) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with("/* SPDX-License-Identifier")
        && trimmed.ends_with("*/")
    {
        return true;
    }
    allow_line_comments && trimmed.starts_with("// SPDX-License-Identifier")
}

fn is_allow_non_agpl_directive(line: &str, allow_line_comments: bool) -> bool {
    let trimmed = line.trim();
    if trimmed == "/* license-linter:allow-non-AGPL */" {
        return true;
    }
    allow_line_comments && trimmed == "// license-linter:allow-non-AGPL"
}

/// Try parsing a header that permits non-AGPL licensing via directive.
fn parse_allow_non_agpl_header(lines: &[&str]) -> Option<ParsedHeader> {
    parse_allow_non_agpl_header_with_mode(lines, true)
}

fn parse_allow_non_agpl_header_with_mode(
    lines: &[&str],
    allow_line_comments: bool,
) -> Option<ParsedHeader> {
    let first_line = lines.first()?;
    if !is_spdx_comment_line(first_line, allow_line_comments)
        || !first_line.contains("SPDX-License-Identifier:")
    {
        return None;
    }

    let mut idx = 1;
    while let Some(line) = lines.get(idx) {
        if is_spdx_comment_line(line, allow_line_comments) {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    let mut check_idx = idx;
    while let Some(line) = lines.get(check_idx) {
        if line.trim().is_empty() {
            check_idx = check_idx.saturating_add(1);
        } else {
            break;
        }
    }

    if let Some(line) = lines.get(check_idx) {
        if is_allow_non_agpl_directive(line, allow_line_comments) {
            return Some(ParsedHeader {
                kind: HeaderKind::AllowNonAgpl,
                header_end_line: check_idx.saturating_add(1),
                has_darwin_header: false,
            });
        }
    }

    None
}

fn parse_derived_spdx_top_line(
    line: &str,
    allow_line_comments: bool,
) -> Option<bool> {
    let trimmed = line.trim();
    if trimmed.ends_with("*/") {
        if trimmed
            .starts_with("/* SPDX-License-Identifier: AGPL-3.0-or-later AND ")
        {
            return Some(false);
        }
        if trimmed.starts_with("/* SPDX-License-Identifier: AGPL-3.0-only AND ")
        {
            return Some(true);
        }
    }
    if allow_line_comments {
        if line
            .starts_with("// SPDX-License-Identifier: AGPL-3.0-or-later AND ")
        {
            return Some(false);
        }
        if line.starts_with("// SPDX-License-Identifier: AGPL-3.0-only AND ") {
            return Some(true);
        }
    }
    None
}

fn is_derived_parts_spdx_line(line: &str, allow_line_comments: bool) -> bool {
    let trimmed = line.trim();
    if trimmed.starts_with("/* SPDX-License-Identifier for parts derived from ")
        && trimmed.ends_with("*/")
        && trimmed.contains(':')
    {
        return true;
    }
    allow_line_comments
        && line
            .starts_with("// SPDX-License-Identifier for parts derived from ")
        && line.contains(':')
}

/// Try parsing a derived third-party AGPL license header.
fn parse_derived_third_party_header(
    lines: &[&str],
    file_path: &Path,
) -> Result<Option<ParsedHeader>, String> {
    parse_derived_third_party_header_with_mode(lines, file_path, true)
}

fn parse_derived_third_party_header_with_mode(
    lines: &[&str],
    file_path: &Path,
    allow_line_comments: bool,
) -> Result<Option<ParsedHeader>, String> {
    let Some(first_line) = lines.first() else {
        return Ok(None);
    };

    let Some(is_agpl_only) =
        parse_derived_spdx_top_line(first_line, allow_line_comments)
    else {
        return Ok(None);
    };

    if is_agpl_only && !is_allowed_agpl_only_file(file_path) {
        return Err(
            "AGPL-3.0-only is not allowed in this file; use AGPL-3.0-or-later"
                .to_string(),
        );
    }

    let mut idx = 1;
    let mut found_derived_clause = false;

    // Lines 2+ should have one or more `SPDX-License-Identifier for parts derived from ...` lines
    while let Some(line) = lines.get(idx) {
        if is_derived_parts_spdx_line(line, allow_line_comments) {
            found_derived_clause = true;
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    if !found_derived_clause {
        return Err("Derived header missing `SPDX-License-Identifier for parts derived from ...` line(s)".to_string());
    }

    // Must be followed by the Collective Toolbox Developers AGPL copyright block
    let remaining_lines = lines.get(idx..).unwrap_or_default();
    let agpl_lines: Vec<&str> = AGPL_COPYRIGHT_BLOCK.lines().collect();
    let c_agpl_lines: Vec<&str> = C_AGPL_COPYRIGHT_BLOCK.lines().collect();
    let agpl_only_lines: Vec<&str> =
        AGPL_3_0_ONLY_COPYRIGHT_BLOCK.lines().collect();

    let (matched_block_lines, block_ok) = if is_agpl_only {
        if matches_line_block(remaining_lines, &agpl_only_lines) {
            (agpl_only_lines.len(), true)
        } else if matches_line_block(remaining_lines, &agpl_lines) {
            (agpl_lines.len(), true)
        } else if matches_line_block(remaining_lines, &c_agpl_lines) {
            (c_agpl_lines.len(), true)
        } else {
            (0, false)
        }
    } else if matches_line_block(remaining_lines, &agpl_lines) {
        (agpl_lines.len(), true)
    } else if matches_line_block(remaining_lines, &c_agpl_lines) {
        (c_agpl_lines.len(), true)
    } else {
        (0, false)
    };

    if !block_ok {
        return Err("Derived header missing standard Collective Toolbox AGPL copyright block after derived clauses".to_string());
    }

    idx = idx.saturating_add(matched_block_lines);

    Ok(Some(ParsedHeader {
        kind: HeaderKind::DerivedThirdParty,
        header_end_line: idx,
        has_darwin_header: false,
    }))
}

/// Parse a license header from `lines` for C/assembly, JS, TS, CSS, or HTML inner comments.
fn parse_c_or_line_header(
    lines: &[&str],
    file_path: &Path,
    allow_line_comments: bool,
) -> Result<ParsedHeader, (usize, String)> {
    if lines.is_empty() || lines.iter().all(|l| l.trim().is_empty()) {
        return Err((1, "File is empty".to_string()));
    }

    if is_pan_file(file_path) {
        let pan_lines: Vec<&str> = PAN_MIT_HEADER.lines().collect();
        if matches_line_block(lines, &pan_lines) {
            return Ok(ParsedHeader {
                kind: HeaderKind::PanMit,
                header_end_line: pan_lines.len(),
                has_darwin_header: false,
            });
        }
        return Err((
            1,
            "File in src/formats/pan/ does not have expected PAN MIT license header"
                .to_string(),
        ));
    }

    let c_agpl_lines: Vec<&str> = C_AGPL_HEADER.lines().collect();
    if matches_line_block(lines, &c_agpl_lines) {
        return Ok(ParsedHeader {
            kind: HeaderKind::DefaultAgpl,
            header_end_line: c_agpl_lines.len(),
            has_darwin_header: false,
        });
    }

    let default_agpl_lines: Vec<&str> = DEFAULT_AGPL_HEADER.lines().collect();
    if allow_line_comments && matches_line_block(lines, &default_agpl_lines) {
        return Ok(ParsedHeader {
            kind: HeaderKind::DefaultAgpl,
            header_end_line: default_agpl_lines.len(),
            has_darwin_header: false,
        });
    }

    let darwin_lines: Vec<&str> = HASH_BSD_DARWIN_HEADER
        .trim_end_matches('\n')
        .lines()
        .collect();
    let (darwin_prefix_lines, has_darwin_header) =
        if matches_line_block(lines, &darwin_lines) {
            let mut idx = darwin_lines.len();
            while let Some(line) = lines.get(idx) {
                if line.trim().is_empty() {
                    idx = idx.saturating_add(1);
                } else {
                    break;
                }
            }
            (idx, true)
        } else {
            (0, false)
        };

    let remaining_lines = lines.get(darwin_prefix_lines..).unwrap_or_default();

    if has_darwin_header {
        if matches_line_block(remaining_lines, &c_agpl_lines) {
            return Ok(ParsedHeader {
                kind: HeaderKind::DefaultAgpl,
                header_end_line: darwin_prefix_lines
                    .saturating_add(c_agpl_lines.len()),
                has_darwin_header,
            });
        }
        if allow_line_comments
            && matches_line_block(remaining_lines, &default_agpl_lines)
        {
            return Ok(ParsedHeader {
                kind: HeaderKind::DefaultAgpl,
                header_end_line: darwin_prefix_lines
                    .saturating_add(default_agpl_lines.len()),
                has_darwin_header,
            });
        }
    }

    if let Some(mut header) = parse_allow_non_agpl_header_with_mode(
        remaining_lines,
        allow_line_comments,
    ) {
        header.header_end_line =
            darwin_prefix_lines.saturating_add(header.header_end_line);
        header.has_darwin_header = has_darwin_header;
        return Ok(header);
    }

    if let Some(mut header) = parse_derived_third_party_header_with_mode(
        remaining_lines,
        file_path,
        allow_line_comments,
    )
    .map_err(|err| (1, err))?
    {
        header.header_end_line =
            darwin_prefix_lines.saturating_add(header.header_end_line);
        header.has_darwin_header = has_darwin_header;
        return Ok(header);
    }

    Err((
        1,
        "Missing or invalid license header at top of file".to_string(),
    ))
}

/// Check if the initial lines of `lines` match `expected` line by line,
/// ignoring trailing whitespace.
fn matches_line_block(lines: &[&str], expected: &[&str]) -> bool {
    if lines.len() < expected.len() {
        return false;
    }
    lines
        .iter()
        .take(expected.len())
        .zip(expected)
        .all(|(a, b)| a.trim_end() == b.trim_end())
}

/// Parse and validate the new header pattern for `utilities/detection.rs` and
/// `utilities/detection/*`:
/// 1. `HASH_BSD_DARWIN_HEADER`
/// 2. `SPDX_HEADERS_DETECTION`
/// Check the detection-specific header pattern:
/// 1. `HASH_BSD_DARWIN_HEADER`
/// 2. `SPDX_HEADERS_DETECTION`
/// 3. `AGPL_COPYRIGHT_BLOCK`
/// 4. `DESCRIPTION_DETECTION`
fn check_detection_header(lines: &[&str]) -> Result<(), (usize, String)> {
    let darwin_lines: Vec<&str> = HASH_BSD_DARWIN_HEADER
        .trim_end_matches('\n')
        .lines()
        .collect();
    if !matches_line_block(lines, &darwin_lines) {
        return Err((
            1,
            "Missing or invalid HASH_BSD_DARWIN_HEADER at top of detection file"
                .to_string(),
        ));
    }
    let mut idx = darwin_lines.len();

    // Skip empty lines between HASH_BSD_DARWIN_HEADER and SPDX_HEADERS_DETECTION
    while let Some(line) = lines.get(idx) {
        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    let remaining_from_spdx = lines.get(idx..).unwrap_or_default();
    let spdx_lines: Vec<&str> = SPDX_HEADERS_DETECTION
        .trim_end_matches('\n')
        .lines()
        .collect();
    if !matches_line_block(remaining_from_spdx, &spdx_lines) {
        return Err((
            idx.saturating_add(1),
            "Missing or invalid SPDX_HEADERS_DETECTION in detection header"
                .to_string(),
        ));
    }
    idx = idx.saturating_add(spdx_lines.len());

    // Skip empty lines between SPDX_HEADERS_DETECTION and AGPL_COPYRIGHT_BLOCK
    while let Some(line) = lines.get(idx) {
        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    let agpl_lines: Vec<&str> = AGPL_COPYRIGHT_BLOCK
        .trim_end_matches('\n')
        .lines()
        .collect();
    let remaining_from_agpl = lines.get(idx..).unwrap_or_default();
    if !matches_line_block(remaining_from_agpl, &agpl_lines) {
        return Err((
            idx.saturating_add(1),
            "Missing or invalid AGPL_COPYRIGHT_BLOCK in detection header"
                .to_string(),
        ));
    }
    idx = idx.saturating_add(agpl_lines.len());

    // Skip empty lines between AGPL_COPYRIGHT_BLOCK and DESCRIPTION_DETECTION
    while let Some(line) = lines.get(idx) {
        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    let desc_lines: Vec<&str> = DESCRIPTION_DETECTION
        .trim_end_matches('\n')
        .lines()
        .collect();
    let remaining_from_desc = lines.get(idx..).unwrap_or_default();
    if !matches_line_block(remaining_from_desc, &desc_lines) {
        return Err((
            idx.saturating_add(1),
            "Missing or invalid DESCRIPTION_DETECTION in detection header"
                .to_string(),
        ));
    }

    Ok(())
}

/// Check that utilities/detection files end with:
/// - `FILE_ADDITIONAL_LICENSES`
/// - `DETECTION_LICENSES_OTHER`
fn check_detection_footer(
    file_path: &Path,
    content: &str,
    violations: &mut Vec<Violation>,
) {
    let normalized = normalize_newlines(content);
    let lines: Vec<&str> = normalized.lines().collect();

    let other_lines: Vec<&str> = DETECTION_LICENSES_OTHER
        .trim_end_matches('\n')
        .lines()
        .collect();
    let addl_lines: Vec<&str> = FILE_ADDITIONAL_LICENSES
        .trim_end_matches('\n')
        .lines()
        .collect();

    // Find end without trailing empty lines
    let mut end_idx = lines.len();
    while end_idx > 0
        && lines
            .get(end_idx.saturating_sub(1))
            .is_some_and(|l| l.trim().is_empty())
    {
        end_idx = end_idx.saturating_sub(1);
    }

    let Some(other_start) = end_idx.checked_sub(other_lines.len()) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: lines.len().max(1),
            message:
                "utilities/detection file missing expected DETECTION_LICENSES_OTHER block at end of file"
                    .to_string(),
        });
        return;
    };

    let remaining_for_other =
        lines.get(other_start..end_idx).unwrap_or_default();
    if !matches_line_block(remaining_for_other, &other_lines) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: other_start.saturating_add(1),
            message:
                "utilities/detection file missing expected DETECTION_LICENSES_OTHER block at end of file"
                    .to_string(),
        });
        return;
    }

    let mut before_other_idx = other_start;
    while before_other_idx > 0
        && lines
            .get(before_other_idx.saturating_sub(1))
            .is_some_and(|l| l.trim().is_empty())
    {
        before_other_idx = before_other_idx.saturating_sub(1);
    }

    let Some(addl_start) = before_other_idx.checked_sub(addl_lines.len())
    else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: before_other_idx.max(1),
            message:
                "utilities/detection file missing expected FILE_ADDITIONAL_LICENSES block immediately preceding DETECTION_LICENSES_OTHER"
                    .to_string(),
        });
        return;
    };

    let remaining_for_addl =
        lines.get(addl_start..before_other_idx).unwrap_or_default();
    if !matches_line_block(remaining_for_addl, &addl_lines) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: addl_start.saturating_add(1),
            message:
                "utilities/detection file missing expected FILE_ADDITIONAL_LICENSES block immediately preceding DETECTION_LICENSES_OTHER"
                    .to_string(),
        });
    }
}

/// Try parsing a valid header at the top of the file.
fn parse_license_header(
    content: &str,
    file_path: &Path,
) -> Result<ParsedHeader, (usize, String)> {
    let normalized = normalize_newlines(content);
    let trimmed_start = normalized.trim_start();
    if trimmed_start.is_empty() {
        return Err((1, "File is empty".to_string()));
    }

    let is_pan = is_pan_file(file_path);

    // Case 1: PAN MIT Header
    if is_pan {
        if normalized.starts_with(PAN_MIT_HEADER) {
            let line_count = PAN_MIT_HEADER.lines().count();
            return Ok(ParsedHeader {
                kind: HeaderKind::PanMit,
                header_end_line: line_count,
                has_darwin_header: false,
            });
        }
        return Err((
            1,
            "File in src/formats/pan/ does not have expected PAN MIT license header"
                .to_string(),
        ));
    }

    let lines: Vec<&str> = normalized.lines().collect();

    // Case 2: Detection-specific Header Rules
    let is_detection = is_detection_file(file_path);
    if is_detection {
        check_detection_header(&lines)?;
    }

    // Case 3: Default AGPL Header
    if normalized.starts_with(DEFAULT_AGPL_HEADER) {
        let line_count = DEFAULT_AGPL_HEADER.lines().count();
        return Ok(ParsedHeader {
            kind: HeaderKind::DefaultAgpl,
            header_end_line: line_count,
            has_darwin_header: false,
        });
    }

    let (darwin_prefix_lines, has_darwin_header) =
        if normalized.starts_with(HASH_BSD_DARWIN_HEADER) {
            let count = HASH_BSD_DARWIN_HEADER.lines().count();
            let mut idx = count;
            while let Some(line) = lines.get(idx) {
                if line.trim().is_empty() {
                    idx = idx.saturating_add(1);
                } else {
                    break;
                }
            }
            (idx, true)
        } else {
            (0, false)
        };

    let remaining_lines = lines.get(darwin_prefix_lines..).unwrap_or_default();

    if has_darwin_header {
        let default_agpl_lines: Vec<&str> =
            DEFAULT_AGPL_HEADER.lines().collect();
        if remaining_lines.starts_with(&default_agpl_lines) {
            return Ok(ParsedHeader {
                kind: HeaderKind::DefaultAgpl,
                header_end_line: darwin_prefix_lines
                    .saturating_add(default_agpl_lines.len()),
                has_darwin_header,
            });
        }
    }

    // Case 4: Allow non-AGPL directive following SPDX lines
    if let Some(mut header) = parse_allow_non_agpl_header(remaining_lines) {
        header.header_end_line =
            darwin_prefix_lines.saturating_add(header.header_end_line);
        header.has_darwin_header = has_darwin_header;
        return Ok(header);
    }

    // Case 5: Derived Third-Party Header
    if let Some(mut header) =
        parse_derived_third_party_header(remaining_lines, file_path)
            .map_err(|err| (1, err))?
    {
        header.header_end_line =
            darwin_prefix_lines.saturating_add(header.header_end_line);
        header.has_darwin_header = has_darwin_header;
        return Ok(header);
    }

    Err((
        1,
        "Missing or invalid license header at top of file".to_string(),
    ))
}

/// Check that a module docblock (`//!` or `/*!`) exists following the header.
fn check_module_docblock(
    content: &str,
    header_info: &ParsedHeader,
) -> Result<(), (usize, String)> {
    if matches!(header_info.kind, HeaderKind::AllowNonAgpl) {
        return Ok(());
    }

    let normalized = normalize_newlines(content);
    let lines: Vec<&str> = normalized.lines().collect();

    let mut idx = header_info.header_end_line;

    // For third-party derived files, allow additional unstructured licensing comments
    // (e.g. `// Header comment from original ...` or `/* ... */`) before the module docblock.
    if matches!(header_info.kind, HeaderKind::DerivedThirdParty)
        || (header_info.has_darwin_header
            && !matches!(header_info.kind, HeaderKind::Detection))
    {
        let mut in_block_comment = false;
        while let Some(line) = lines.get(idx) {
            let trimmed = line.trim();
            if in_block_comment {
                if trimmed.contains("*/") {
                    in_block_comment = false;
                }
                idx = idx.saturating_add(1);
                continue;
            }

            if trimmed.is_empty() {
                idx = idx.saturating_add(1);
                continue;
            }

            if trimmed.starts_with("//!") || trimmed.starts_with("/*!") {
                break;
            }

            if trimmed.starts_with("/*") && !trimmed.starts_with("/*!") {
                if !trimmed.contains("*/") {
                    in_block_comment = true;
                }
                idx = idx.saturating_add(1);
                continue;
            }

            if trimmed.starts_with("//") {
                idx = idx.saturating_add(1);
                continue;
            }

            break;
        }
    } else {
        // For default or PAN, skip empty blank lines between header and docblock
        while let Some(line) = lines.get(idx) {
            if line.trim().is_empty() {
                idx = idx.saturating_add(1);
            } else {
                break;
            }
        }
    }

    // Now inspect the next non-empty line: it must be a module docblock `//!` or `/*!` (or @generated comment for generated fragments)
    let Some(first_code_line) = lines.get(idx) else {
        return Err((
            idx.saturating_add(1),
            "Missing module docblock (`//!` or `/*!`)".to_string(),
        ));
    };

    let trimmed = first_code_line.trim_start();
    if trimmed.starts_with("// @generated by ctb-build-support::ipc_codegen")
        || trimmed.starts_with("// IPC service for ")
        || trimmed
            .starts_with("//! @generated by ctb-build-support::ipc_codegen")
        || trimmed.starts_with("//! IPC service for ")
        || trimmed.starts_with(
            "// @generated by ctb-build-support::format_support_codegen",
        )
        || trimmed.starts_with(
            "//! @generated by ctb-build-support::format_support_codegen",
        )
        || trimmed.starts_with("// @generated by ctb-formats-kaitai::build")
        || trimmed.starts_with("//! @generated by ctb-formats-kaitai::build")
        || trimmed.starts_with("// @generated by ctb-formats-kaitai::codegen")
        || trimmed.starts_with("//! @generated by ctb-formats-kaitai::codegen")
        || trimmed.starts_with("// @generated by ctb-wasm-substitutes-gen")
        || trimmed.starts_with("//! @generated by ctb-wasm-substitutes-gen")
    {
        return Ok(());
    }

    if !trimmed.starts_with("//!") && !trimmed.starts_with("/*!") {
        return Err((
            idx.saturating_add(1),
            format!(
                "Expected module docblock (`//! ...` or `/*! ...`), found: `{}`",
                first_code_line.trim()
            ),
        ));
    }

    Ok(())
}

/// Parse all license identifiers from an SPDX expression string.
fn parse_spdx_licenses(expression: &str) -> BTreeSet<String> {
    let mut licenses = BTreeSet::new();
    for token in expression.split(|c: char| {
        !c.is_ascii_alphanumeric()
            && c != '-'
            && c != '.'
            && c != '+'
            && c != '_'
    }) {
        let trimmed = token.trim();
        if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("and")
            || trimmed.eq_ignore_ascii_case("or")
            || trimmed.eq_ignore_ascii_case("with")
        {
            continue;
        }
        licenses.insert(trimmed.to_string());
    }
    licenses
}

/// Load the allowed license identifiers from the workspace `Cargo.toml`.
pub fn load_allowed_licenses(
    workspace_root: &Path,
) -> Result<BTreeSet<String>> {
    let cargo_toml_path = workspace_root.join("Cargo.toml");
    let content = fs::read_to_string(&cargo_toml_path).with_context(|| {
        format!("failed to read {}", cargo_toml_path.display())
    })?;
    let manifest: toml::Table =
        toml::from_str(&content).with_context(|| {
            format!("failed to parse {}", cargo_toml_path.display())
        })?;
    let license_str = manifest
        .get("package")
        .and_then(|p| p.get("license"))
        .and_then(|l| l.as_str())
        .with_context(|| {
            format!(
                "missing [package].license string in {}",
                cargo_toml_path.display()
            )
        })?;

    Ok(parse_spdx_licenses(license_str))
}

/// Check that all `SPDX-License-Identifier` expressions within a slice of lines
/// are listed in the allowed licenses set.
fn check_spdx_in_lines(
    file_path: &Path,
    lines: &[&str],
    line_offset: usize,
    header_end_line: usize,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) {
    for (idx, line) in lines.iter().enumerate().take(header_end_line) {
        let line_num = line_offset.saturating_add(idx).saturating_add(1);
        let trimmed = line.trim();
        if trimmed.contains("SPDX-License-Identifier") {
            if let Some((_, expr)) = trimmed.split_once(':') {
                let cleaned_expr = expr
                    .trim()
                    .trim_end_matches("-->")
                    .trim()
                    .trim_end_matches("*/")
                    .trim()
                    .trim_end_matches('`')
                    .trim();
                for license in parse_spdx_licenses(cleaned_expr) {
                    if !allowed_licenses.contains(&license) {
                        violations.push(Violation {
                            file: file_path.to_path_buf(),
                            line: line_num,
                            message: format!(
                                "License `{license}` is not listed in Cargo.toml `license` field"
                            ),
                        });
                    }
                }
            }
        }
    }
}

/// Check that all license identifiers in the header are in the allowed licenses
/// set.
fn check_header_licenses(
    file_path: &Path,
    content: &str,
    header_info: &ParsedHeader,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) {
    let normalized = normalize_newlines(content);
    let lines: Vec<&str> = normalized.lines().collect();
    check_spdx_in_lines(
        file_path,
        &lines,
        0,
        header_info.header_end_line,
        allowed_licenses,
        violations,
    );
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
    fn test_is_detection_file() {
        assert!(is_detection_file(Path::new("src/formats/detection.rs")));
        assert!(is_detection_file(Path::new(
            "src/formats/detection/magic.rs"
        )));
        assert!(is_detection_file(Path::new(
            "src/formats/detection/mime_derivation.rs"
        )));
        assert!(!is_detection_file(Path::new(
            "src/formats/utilities/detection/mime_derivation.rs"
        )));
        assert!(is_detection_file(Path::new(
            "/workspaces/ctoolbox/src/formats/detection/resource_fork.rs"
        )));
        assert!(is_detection_file(Path::new(
            "src/formats/utilities/extension_rule.rs"
        )));
        assert!(!is_detection_file(Path::new(
            "src/formats/utilities/utilities.rs"
        )));
        assert!(!is_detection_file(Path::new(
            "src/io/environment/detection.rs"
        )));
        assert!(!is_detection_file(Path::new(
            "src/build_support/license_consts.rs"
        )));
    }

    #[test]
    fn test_parse_detection_header_valid() {
        let valid_header = format!(
            "{HASH_BSD_DARWIN_HEADER}\n\n{SPDX_HEADERS_DETECTION}\n{AGPL_COPYRIGHT_BLOCK}\n\n{DESCRIPTION_DETECTION}\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&valid_header);
        let lines: Vec<&str> = normalized.lines().collect();
        let result = check_detection_header(&lines);
        result.unwrap();

        let dummy_path = Path::new("src/formats/detection/dummy.rs");
        let parsed = parse_license_header(&valid_header, dummy_path).unwrap();
        assert!(matches!(parsed.kind, HeaderKind::DerivedThirdParty));
        assert!(parsed.has_darwin_header);

        let docblock_result = check_module_docblock(&valid_header, &parsed);
        docblock_result.unwrap();
    }

    #[test]
    fn test_parse_detection_header_missing_darwin() {
        let invalid_header = format!(
            "{SPDX_HEADERS_DETECTION}\n{AGPL_COPYRIGHT_BLOCK}\n\n{DESCRIPTION_DETECTION}\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&invalid_header);
        let lines: Vec<&str> = normalized.lines().collect();
        let result = check_detection_header(&lines);
        assert!(result.is_err());
        let (line, msg) = result.unwrap_err();
        assert_eq!(line, 1);
        assert!(msg.contains("HASH_BSD_DARWIN_HEADER"));
    }

    #[test]
    fn test_parse_detection_header_missing_spdx() {
        let invalid_header = format!(
            "{HASH_BSD_DARWIN_HEADER}\n\n{AGPL_COPYRIGHT_BLOCK}\n\n{DESCRIPTION_DETECTION}\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&invalid_header);
        let lines: Vec<&str> = normalized.lines().collect();
        let result = check_detection_header(&lines);
        assert!(result.is_err());
        let (_, msg) = result.unwrap_err();
        assert!(msg.contains("SPDX_HEADERS_DETECTION"));
    }

    #[test]
    fn test_parse_detection_header_missing_agpl() {
        let invalid_header = format!(
            "{HASH_BSD_DARWIN_HEADER}\n\n{SPDX_HEADERS_DETECTION}\n\n{DESCRIPTION_DETECTION}\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&invalid_header);
        let lines: Vec<&str> = normalized.lines().collect();
        let result = check_detection_header(&lines);
        assert!(result.is_err());
        let (_, msg) = result.unwrap_err();
        assert!(msg.contains("AGPL_COPYRIGHT_BLOCK"));
    }

    #[test]
    fn test_parse_detection_header_missing_desc() {
        let invalid_header = format!(
            "{HASH_BSD_DARWIN_HEADER}\n\n{SPDX_HEADERS_DETECTION}\n{AGPL_COPYRIGHT_BLOCK}\n\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&invalid_header);
        let lines: Vec<&str> = normalized.lines().collect();
        let result = check_detection_header(&lines);
        assert!(result.is_err());
        let (_, msg) = result.unwrap_err();
        assert!(msg.contains("DESCRIPTION_DETECTION"));
    }

    #[test]
    fn test_check_detection_footer_valid() {
        let content = format!(
            "fn dummy() {{}}\n\n{FILE_ADDITIONAL_LICENSES}\n\n{DETECTION_LICENSES_OTHER}\n"
        );
        let mut violations = Vec::new();
        check_detection_footer(
            Path::new("detection/dummy.rs"),
            &content,
            &mut violations,
        );
        assert!(violations.is_empty(), "Violations found: {violations:?}");
    }

    #[test]
    fn test_check_detection_footer_missing_other() {
        let content =
            format!("fn dummy() {{}}\n\n{FILE_ADDITIONAL_LICENSES}\n");
        let mut violations = Vec::new();
        check_detection_footer(
            Path::new("detection/dummy.rs"),
            &content,
            &mut violations,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("DETECTION_LICENSES_OTHER"));
    }

    #[test]
    fn test_check_detection_footer_missing_additional() {
        let content =
            format!("fn dummy() {{}}\n\n{DETECTION_LICENSES_OTHER}\n");
        let mut violations = Vec::new();
        check_detection_footer(
            Path::new("detection/dummy.rs"),
            &content,
            &mut violations,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("FILE_ADDITIONAL_LICENSES"));
    }

    #[test]
    fn test_detection_file_rejects_default_agpl() {
        let content = format!("{DEFAULT_AGPL_HEADER}\n\n//! Docblock\n");
        let result = parse_license_header(
            &content,
            Path::new("src/formats/detection.rs"),
        );
        assert!(result.is_err());
        let (_, msg) = result.unwrap_err();
        assert!(msg.contains("HASH_BSD_DARWIN_HEADER"));
    }

    #[test]
    fn test_detection_header_satisfies_normal_derived_agpl_rules() {
        let header_after_darwin = format!(
            "{SPDX_HEADERS_DETECTION}\n{AGPL_COPYRIGHT_BLOCK}\n\n{DESCRIPTION_DETECTION}\n//! Module docblock\n"
        );
        let normalized = normalize_newlines(&header_after_darwin);
        let lines: Vec<&str> = normalized.lines().collect();
        let parsed = parse_derived_third_party_header(
            &lines,
            Path::new("src/formats/detection.rs"),
        );
        assert!(parsed.is_ok());
        let parsed_header =
            parsed.unwrap().expect("Should match derived header");
        assert!(matches!(parsed_header.kind, HeaderKind::DerivedThirdParty));

        let mut allowed = BTreeSet::new();
        for lic in [
            "AGPL-3.0-or-later",
            "BSD-2-Clause-Darwin",
            "Apache-2.0",
            "MIT",
            "BSD-3-Clause",
        ] {
            allowed.insert(lic.to_string());
        }
        let mut violations = Vec::new();
        check_header_licenses(
            Path::new("src/formats/detection.rs"),
            &header_after_darwin,
            &parsed_header,
            &allowed,
            &mut violations,
        );
        assert!(violations.is_empty(), "Violations: {violations:?}");

        let doc_result =
            check_module_docblock(&header_after_darwin, &parsed_header);
        doc_result.unwrap();
    }
}
