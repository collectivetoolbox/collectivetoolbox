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
//! JavaScript, TypeScript, CSS, and HTML files.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::license_consts::{
    AGPL_3_0_ONLY_COPYRIGHT_BLOCK, AGPL_COPYRIGHT_BLOCK,
    C_AGPL_COPYRIGHT_BLOCK, C_AGPL_HEADER,
    C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT, DEFAULT_AGPL_HEADER,
    DESCRIPTION_DETECTION, DETECTION_LICENSES_OTHER, FILE_ADDITIONAL_LICENSES,
    HASH_AGPL_HEADER, HASH_BSD_DARWIN_HEADER, HTML_AGPL_HEADER,
    JS_LIBREJS_AGPL_START, JS_LIBREJS_END, LICENSES_ADDITIONAL_MAC_SYSROOT,
    PAN_MIT_HEADER, SCHEME_GPL_HEADER, SPDX_HEADERS_DETECTION,
    STAGEL_AGPL_HEADER, WAT_AGPL_HEADER,
};
use anyhow::{Context, Result, bail};

#[derive(Debug, Clone)]
pub struct Violation {
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
}

/// Source files partitioned by language category for license and header linting.
#[derive(Debug, Default)]
pub struct DiscoveredFiles {
    pub rs_files: Vec<PathBuf>,
    pub scm_files: Vec<PathBuf>,
    pub docker_files: Vec<PathBuf>,
    pub shell_files: Vec<PathBuf>,
    pub python_files: Vec<PathBuf>,
    pub wat_files: Vec<PathBuf>,
    pub stagel_files: Vec<PathBuf>,
    pub em3_files: Vec<PathBuf>,
    pub c_asm_files: Vec<PathBuf>,
    pub js_files: Vec<PathBuf>,
    pub ts_files: Vec<PathBuf>,
    pub css_files: Vec<PathBuf>,
    pub html_files: Vec<PathBuf>,
    pub violations: Vec<Violation>,
}

fn should_skip_dir(dir: &Path, path: &Path, rel_str: &str) -> bool {
    let name = path.file_name().and_then(|n| n.to_str());

    // "data" directories:
    // Excluding "data" directories in folders with a Cargo.toml wherever
    // they are is fine, except for compression data fixtures and boa_host/data
    // which contain first-party scripts that must have license headers.
    if name == Some("data") {
        let is_included_code_data = rel_str == "src/formats/compression/data"
            || rel_str == "compression/data"
            || path.ends_with("formats/compression/data")
            || path.ends_with("compression/data")
            || rel_str == "src/formats/javascript/boa_host/data"
            || rel_str == "javascript/boa_host/data"
            || path.ends_with("formats/javascript/boa_host/data")
            || path.ends_with("boa_host/data");
        if is_included_code_data {
            return false;
        }
        let has_cargo_toml = path.join("Cargo.toml").is_file();
        let parent_has_cargo_toml = dir.join("Cargo.toml").is_file();
        if !has_cargo_toml || parent_has_cargo_toml {
            return true;
        }
    }

    // "fixtures" directories:
    // Exclude test fixtures, except for compression fixtures which contains
    // first-party test scripts that must have license headers.
    if name == Some("fixtures") {
        let is_compression_fixtures = rel_str
            == "src/formats/compression/fixtures"
            || rel_str == "compression/fixtures"
            || path.ends_with("formats/compression/fixtures")
            || path.ends_with("compression/fixtures");
        if !is_compression_fixtures {
            return true;
        }
    }

    // Root-level directories: only skip if at the root of the search.
    if rel_str == "target"
        || rel_str == "vendor"
        || rel_str == ".git"
        || rel_str == "old"
        || rel_str == "built"
        || rel_str == "node_modules"
        || rel_str == "ci-logs"
        || rel_str == "notes"
        || (!rel_str.contains('/') && rel_str.starts_with("librejs-"))
    {
        return true;
    }

    // Specific known external or generated paths:
    if rel_str == "docs/reference-implementations"
        || rel_str == "notes/reference-implementations"
        || rel_str == "packaging/guix/generated"
        || rel_str == "assets/web/vendor"
        || rel_str == "assets/data/detection/magic/upstream"
        || rel_str == "src/formats/detection/fixtures/magic"
        || rel_str == "src/formats/detection/fixtures/droid/skeletons"
    {
        return true;
    }

    false
}

/// Recursively find all source files excluding target, vendor, old,
/// built, notes, generated, .git, data directories without code/Cargo.toml,
/// and third-party reference implementations.
pub fn find_files(dir: &Path) -> Result<DiscoveredFiles> {
    let mut out = DiscoveredFiles::default();
    find_files_internal(dir, dir, &mut out)?;
    Ok(out)
}

fn find_files_internal(
    root: &Path,
    dir: &Path,
    out: &mut DiscoveredFiles,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str());
        if path.is_dir() {
            let rel_path = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel_path.to_string_lossy().replace('\\', "/");
            if should_skip_dir(dir, &path, &rel_str) {
                continue;
            }
            find_files_internal(root, &path, out)?;
        } else {
            let file_name = name.unwrap_or_default();
            if file_name.ends_with(".dockerignore") {
                continue;
            }

            let ext = path.extension().and_then(|s| s.to_str());
            let ext_lower = ext.map(str::to_ascii_lowercase);
            if ext == Some("rs") {
                out.rs_files.push(path);
            } else if ext == Some("scm") {
                out.scm_files.push(path);
            } else if ext == Some("py") {
                out.python_files.push(path);
            } else if ext == Some("sh") || ext == Some("bash") {
                out.shell_files.push(path);
            } else if ext == Some("wat") {
                out.wat_files.push(path);
            } else if ext == Some("sl3") || ext == Some("sr3") {
                out.stagel_files.push(path);
            } else if ext == Some("em3") {
                out.em3_files.push(path);
            } else if ext == Some("c") || ext == Some("S") {
                out.c_asm_files.push(path);
            } else if matches!(
                ext_lower.as_deref(),
                Some("js" | "mjs" | "cjs" | "jsx")
            ) {
                out.js_files.push(path);
            } else if matches!(
                ext_lower.as_deref(),
                Some("ts" | "mts" | "cts" | "tsx")
            ) {
                out.ts_files.push(path);
            } else if ext_lower.as_deref() == Some("css") {
                out.css_files.push(path);
            } else if matches!(ext_lower.as_deref(), Some("html" | "htm")) {
                out.html_files.push(path);
            } else if ext == Some("dockerfile")
                || file_name == "Dockerfile"
                || file_name.starts_with("Dockerfile.")
                || file_name.starts_with("Dockerfile-")
                || file_name == "Containerfile"
                || file_name.starts_with("Containerfile.")
                || file_name.starts_with("Containerfile-")
            {
                out.docker_files.push(path);
            } else if ext.is_none() {
                // Check if it is an extensionless script by reading the first line
                if let Ok(content) = fs::read_to_string(&path) {
                    let first_line =
                        content.lines().next().unwrap_or("").trim_end();
                    if first_line.starts_with("#!")
                        && !first_line.starts_with("#![")
                    {
                        if first_line == "#!/usr/bin/env bash" {
                            out.shell_files.push(path);
                        } else {
                            out.violations.push(Violation {
                                file: path.clone(),
                                line: 1,
                                message: format!(
                                    "Extensionless script shebang must be `#!/usr/bin/env bash`, found `{first_line}`"
                                ),
                            });
                            out.shell_files.push(path);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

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
/// Only `seabios_builder.rs` and `seabios_tool.rs` are permitted.
fn is_allowed_agpl_only_file(file_path: &Path) -> bool {
    let lossy = file_path.to_string_lossy();
    lossy.ends_with("src/build_support/seabios_builder.rs")
        || lossy.ends_with("src/build_support/bin/seabios_tool.rs")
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

/// Lint a single file and record violations.
pub fn lint_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    lint_file_with_content(file_path, &content, allowed_licenses, violations);
    Ok(())
}

/// Lint pre-loaded Rust file content without re-reading from disk.
pub fn lint_file_with_content(
    file_path: &Path,
    content: &str,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) {
    match file_path.file_name().and_then(|n| n.to_str()) {
        Some("mod.rs") => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 1,
                message: "mod.rs is not allowed; modules must use the module name and be located in the enclosing directory (e.g. `foo.rs` alongside `foo/` directory)"
                    .to_string(),
            });
        }
        Some("tests.rs") => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 1,
                message: "tests.rs is not allowed; tests should be entered into the relevant associated files rather than all in a lump separate from the code under test"
                    .to_string(),
            });
        }
        _ => {}
    }

    let is_detection = is_detection_file(file_path);
    let is_build_support = file_path
        .to_string_lossy()
        .replace('\\', "/")
        .contains("src/build_support");
    if !is_detection && !is_build_support {
        if content.contains(DESCRIPTION_DETECTION.trim())
            || content.contains(DETECTION_LICENSES_OTHER.trim())
            || content.contains(FILE_ADDITIONAL_LICENSES.trim())
        {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 1,
                message:
                    "Detection license blocks are only permitted in formats/detection and formats/utilities/extension_rule.rs"
                        .to_string(),
            });
        }
    }

    let header_result = parse_license_header(content, file_path);
    let parsed_header = match header_result {
        Ok(h) => h,
        Err((line, err)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line,
                message: err,
            });
            if is_detection {
                check_detection_footer(file_path, content, violations);
            }
            return;
        }
    };

    check_header_licenses(
        file_path,
        content,
        &parsed_header,
        allowed_licenses,
        violations,
    );

    if let Err((line, msg)) = check_module_docblock(content, &parsed_header) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line,
            message: msg,
        });
    }

    if is_detection {
        check_detection_footer(file_path, content, violations);
    }
}

/// Lint a single Scheme file and record violations.
pub fn lint_scm_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;

    let normalized = normalize_newlines(&content);
    let trimmed_start = normalized.trim_start();
    if trimmed_start.is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    if !normalized.starts_with(SCHEME_GPL_HEADER) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message:
                "Missing or invalid Scheme GPL license header at top of file"
                    .to_string(),
        });
        return Ok(());
    }

    if !allowed_licenses.contains("GPL-3.0-or-later") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message:
                "License `GPL-3.0-or-later` is not listed in Cargo.toml `license` field"
                    .to_string(),
        });
    }

    let header_lines = SCHEME_GPL_HEADER.lines().count();
    let lines: Vec<&str> = normalized.lines().collect();
    let mut idx = header_lines;

    // Skip empty lines following the license header
    while let Some(line) = lines.get(idx) {
        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    // Next non-empty line must be a comment explaining the file's purpose (starts with `;`)
    let Some(first_comment_line) = lines.get(idx) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: "Missing comment explaining the file's purpose after license header"
                .to_string(),
        });
        return Ok(());
    };

    let trimmed = first_comment_line.trim_start();
    if !trimmed.starts_with(';') {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!(
                "Expected file purpose comment (`;;; ...`), found: `{}`",
                first_comment_line.trim()
            ),
        });
    }

    Ok(())
}

/// Lint a single Dockerfile and record violations.
pub fn lint_docker_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    let trimmed_start = normalized.trim_start();
    if trimmed_start.is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let mut content_to_check = normalized.as_str();
    let mut header_start_line = 1;

    for (idx, line) in normalized.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("# syntax=") || trimmed.starts_with("# escape=")
        {
            header_start_line = idx.saturating_add(2);
            if let Some(pos) = content_to_check.find('\n') {
                content_to_check =
                    content_to_check.get(pos.saturating_add(1)..).unwrap_or("");
            }
        } else {
            break;
        }
    }

    let trimmed = content_to_check.trim_start_matches('\n');
    if !trimmed.starts_with(HASH_AGPL_HEADER) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: header_start_line,
            message: "Missing or invalid AGPL license header in Dockerfile"
                .to_string(),
        });
        return Ok(());
    }

    if !allowed_licenses.contains("AGPL-3.0-or-later") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: header_start_line,
            message:
                "License `AGPL-3.0-or-later` is not listed in Cargo.toml `license` field"
                    .to_string(),
        });
    }

    Ok(())
}

/// Lint a single Python file and record violations.
pub fn lint_python_file(
    file_path: &Path,
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    let trimmed_start = normalized.trim_start();
    if trimmed_start.is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let first_line = normalized.lines().next().unwrap_or("");
    let mut content_to_check = normalized.as_str();
    let mut header_start_line = 1;

    if first_line.starts_with("#!") {
        if first_line != "#!/usr/bin/env python3" {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 1,
                message: format!(
                    "Python script shebang must be `#!/usr/bin/env python3`, found `{first_line}`"
                ),
            });
        }
        if let Some(pos) = normalized.find('\n') {
            content_to_check =
                normalized.get(pos.saturating_add(1)..).unwrap_or("");
            header_start_line = 2;
        }
    }

    let trimmed = content_to_check.trim_start_matches('\n');
    if !trimmed.starts_with(HASH_AGPL_HEADER) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: header_start_line,
            message: "Missing or invalid AGPL license header in Python script"
                .to_string(),
        });
        return Ok(());
    }

    if !allowed_licenses.contains("AGPL-3.0-or-later") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: header_start_line,
            message:
                "License `AGPL-3.0-or-later` is not listed in Cargo.toml `license` field"
                    .to_string(),
        });
    }

    let rel_path = file_path.strip_prefix(workspace_root).unwrap_or(file_path);
    let in_scripts = rel_path.starts_with("scripts")
        || file_path.components().any(|c| c.as_os_str() == "scripts");

    if in_scripts {
        let has_consistent_dir = normalized.contains("os.chdir(")
            || normalized.contains("find_repo_root")
            || (normalized.contains("__file__")
                && (normalized.contains("REPO_ROOT")
                    || normalized.contains("workspace_root")
                    || normalized.contains("repo_root")));

        if !has_consistent_dir {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 1,
                message: "Python script in scripts/ must ensure a consistent working directory (e.g. `os.chdir(...)` or `find_repo_root()`)".to_string(),
            });
        }
    }

    if is_compile_macos_sysroot_py(file_path) {
        let expected_py_footer =
            format_hash_license_footer(LICENSES_ADDITIONAL_MAC_SYSROOT);
        if !has_trailing_block(&normalized, &expected_py_footer) {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: normalized.lines().count().max(1),
                message: "scripts/compile-macos-sysroot.py missing expected #-commented LICENSES_ADDITIONAL_MAC_SYSROOT block at end of file".to_string(),
            });
        }
    }

    Ok(())
}

/// Lint a single shell script and record violations.
pub fn lint_shell_file(
    file_path: &Path,
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    let trimmed_start = normalized.trim_start();
    if trimmed_start.is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();

    // Line 1 must be shebang #!/usr/bin/env bash
    let first_line = lines.first().copied().unwrap_or("");
    if first_line != "#!/usr/bin/env bash" {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: format!(
                "Shell script shebang must be `#!/usr/bin/env bash`, found `{first_line}`"
            ),
        });
    }

    let after_shebang = if let Some(pos) = normalized.find('\n') {
        normalized.get(pos.saturating_add(1)..).unwrap_or("")
    } else {
        ""
    };

    let trimmed_header = after_shebang.trim_start_matches('\n');
    if !trimmed_header.starts_with(HASH_AGPL_HEADER) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 2,
            message: "Missing or invalid AGPL license header in shell script"
                .to_string(),
        });
        return Ok(());
    }

    if !allowed_licenses.contains("AGPL-3.0-or-later") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 2,
            message:
                "License `AGPL-3.0-or-later` is not listed in Cargo.toml `license` field"
                    .to_string(),
        });
    }

    // Now scan lines after the license header
    let header_line_count = HASH_AGPL_HEADER.lines().count();
    let mut idx = 1;
    while let Some(line) = lines.get(idx) {
        if line.trim().is_empty() {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }
    idx = idx.saturating_add(header_line_count);

    // Skip optional comments or blank lines
    while let Some(line) = lines.get(idx) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    // Next non-empty, non-comment line must be set -euo pipefail or set -euxo pipefail
    let set_line = lines.get(idx).copied().unwrap_or("");
    if set_line != "set -euo pipefail" && set_line != "set -euxo pipefail" {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!(
                "Expected `set -euo pipefail` or `set -euxo pipefail` after license header, found `{set_line}`"
            ),
        });
        return Ok(());
    }
    idx = idx.saturating_add(1);

    // Skip optional comments or blank lines
    while let Some(line) = lines.get(idx) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx = idx.saturating_add(1);
        } else {
            break;
        }
    }

    // Next non-empty, non-comment line must be cd command targeting workspace root
    let rel_path = file_path.strip_prefix(workspace_root).unwrap_or(file_path);
    let comp_count = rel_path.components().count();
    let depth = comp_count.saturating_sub(1);
    let expected_suffix = if depth == 0 {
        String::new()
    } else {
        let mut s = String::new();
        for _ in 0..depth {
            s.push_str("/..");
        }
        s
    };
    let expected_cd = format!(
        "cd \"$(dirname \"$(readlink -f \"${{BASH_SOURCE[0]}}\")\"){expected_suffix}\" || exit 1"
    );

    let cd_line = lines.get(idx).copied().unwrap_or("");
    let is_valid_cd = cd_line == expected_cd
        || cd_line
            == format!(
                "cd \"$(dirname \"$(readlink -f \"${{BASH_SOURCE[0]}}\")\"){expected_suffix}/\" || exit 1"
            );

    if !is_valid_cd {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!("Expected `{expected_cd}`, found `{cd_line}`"),
        });
    }

    Ok(())
}

/// Shared validator for files that start directly with a line-commented
/// AGPL-3.0-or-later license header (such as WAT and StageL 3 / StageR 3).
fn lint_prefixed_agpl_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
    expected_header: &str,
    kind_label: &str,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    if !normalized.starts_with(expected_header) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: format!(
                "Missing or invalid AGPL license header in {kind_label} file"
            ),
        });
        return Ok(());
    }

    if !allowed_licenses.contains("AGPL-3.0-or-later") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "License `AGPL-3.0-or-later` is not listed in Cargo.toml `license` field"
                .to_string(),
        });
    }

    Ok(())
}

/// Lint a single WAT file for the required `WAT_AGPL_HEADER`.
pub fn lint_wat_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    lint_prefixed_agpl_file(
        file_path,
        allowed_licenses,
        violations,
        WAT_AGPL_HEADER,
        "WAT",
    )
}

/// Lint a single StageL 3 / StageR 3 file for the required `STAGEL_AGPL_HEADER`.
pub fn lint_stagel_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    lint_prefixed_agpl_file(
        file_path,
        allowed_licenses,
        violations,
        STAGEL_AGPL_HEADER,
        "StageL 3 / StageR 3",
    )
}

/// Lint a single C (`.c`) or assembly (`.S`) file for a valid license header.
pub fn lint_c_or_asm_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();
    if let Ok(parsed_header) = parse_c_or_line_header(&lines, file_path, true) {
        check_spdx_in_lines(
            file_path,
            &lines,
            0,
            parsed_header.header_end_line,
            allowed_licenses,
            violations,
        );
        return Ok(());
    }

    violations.push(Violation {
        file: file_path.to_path_buf(),
        line: 1,
        message: "Missing or invalid AGPL license header in C/assembly file"
            .to_string(),
    });
    Ok(())
}

/// Lint a single JavaScript file for the required LibreJS `@license` / `@license-end`
/// comments and a valid AGPL (or derived / `allow-non-AGPL`) license header.
pub fn lint_js_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    /* Note on comment placement: LibreJS's `removeJsComments` (`common/pattern_utils.js`) uses `/\/\*.*?(\*\/)/g` without the `s` flag, so any multi-line `/* ... */` comment *before* `@license` causes external scripts to be rejected as nontrivial outside the license block. Placing `// @license ...` on line 1 (after stripping any optional UTF-8 BOM) and `// @license-end` at EOF avoids that parser quirk completely, and none of the 1,252 `.js`/`.mjs` assets contain internal `@license-end` strings that would prematurely close the block. */
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();
    let mut idx = if lines.first().is_some_and(|l| l.starts_with("#!")) {
        1usize
    } else {
        0usize
    };

    let after_shebang = lines.get(idx..).unwrap_or_default();
    if let Some(non_agpl) =
        parse_allow_non_agpl_header_with_mode(after_shebang, true)
    {
        check_spdx_in_lines(
            file_path,
            after_shebang,
            idx,
            non_agpl.header_end_line,
            allowed_licenses,
            violations,
        );
        return Ok(());
    }

    if lines
        .get(idx)
        .is_some_and(|l| l.trim_start().starts_with("// @license magnet:"))
    {
        let mut after_magnet_idx = idx.saturating_add(1);
        while lines
            .get(after_magnet_idx)
            .is_some_and(|l| l.trim().is_empty())
        {
            after_magnet_idx = after_magnet_idx.saturating_add(1);
        }
        let after_magnet = lines.get(after_magnet_idx..).unwrap_or_default();
        if let Some(non_agpl) =
            parse_allow_non_agpl_header_with_mode(after_magnet, true)
        {
            check_spdx_in_lines(
                file_path,
                after_magnet,
                after_magnet_idx,
                non_agpl.header_end_line,
                allowed_licenses,
                violations,
            );
            if !has_trailing_block(&normalized, JS_LIBREJS_END) {
                violations.push(Violation {
                    file: file_path.to_path_buf(),
                    line: lines.len().max(1),
                    message: format!(
                        "JavaScript file missing `{JS_LIBREJS_END}` at end of file"
                    ),
                });
            }
            return Ok(());
        }
    }

    let first_line = lines.get(idx).copied().unwrap_or("");
    if first_line.trim_end() != JS_LIBREJS_AGPL_START {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!(
                "Missing or invalid LibreJS license header `{JS_LIBREJS_AGPL_START}` at top of JavaScript file"
            ),
        });
        if first_line.trim_start().starts_with("// @license") {
            idx = idx.saturating_add(1);
        }
    } else {
        idx = idx.saturating_add(1);
    }

    while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
        idx = idx.saturating_add(1);
    }

    let header_slice = lines.get(idx..).unwrap_or_default();
    match parse_c_or_line_header(header_slice, file_path, true) {
        Ok(parsed_header) => {
            check_spdx_in_lines(
                file_path,
                header_slice,
                idx,
                parsed_header.header_end_line,
                allowed_licenses,
                violations,
            );
        }
        Err((rel_line, msg)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: idx.saturating_add(rel_line),
                message: format!(
                    "Missing or invalid AGPL license header in JavaScript file: {msg}"
                ),
            });
        }
    }

    if !has_trailing_block(&normalized, JS_LIBREJS_END) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: lines.len().max(1),
            message: format!(
                "JavaScript file missing `{JS_LIBREJS_END}` at end of file"
            ),
        });
    }

    Ok(())
}

/// Lint a single TypeScript file for a valid license header.
pub fn lint_ts_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();
    let mut idx = if lines.first().is_some_and(|l| l.starts_with("#!")) {
        1usize
    } else {
        0usize
    };
    while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
        idx = idx.saturating_add(1);
    }

    let header_slice = lines.get(idx..).unwrap_or_default();
    match parse_c_or_line_header(header_slice, file_path, true) {
        Ok(parsed_header) => {
            check_spdx_in_lines(
                file_path,
                header_slice,
                idx,
                parsed_header.header_end_line,
                allowed_licenses,
                violations,
            );
        }
        Err((rel_line, msg)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: idx.saturating_add(rel_line),
                message: format!(
                    "Missing or invalid AGPL license header in TypeScript file: {msg}"
                ),
            });
        }
    }

    Ok(())
}

/// Check if a CSS line is an `@charset` declaration.
fn is_css_charset_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.to_ascii_lowercase().starts_with("@charset ")
        && trimmed.ends_with(';')
}

/// Lint a single CSS file for a valid block-comment license header.
pub fn lint_css_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();
    let mut idx = if lines.first().is_some_and(|l| is_css_charset_line(l)) {
        1usize
    } else {
        0usize
    };
    while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
        idx = idx.saturating_add(1);
    }

    let header_slice = lines.get(idx..).unwrap_or_default();
    match parse_c_or_line_header(header_slice, file_path, false) {
        Ok(parsed_header) => {
            check_spdx_in_lines(
                file_path,
                header_slice,
                idx,
                parsed_header.header_end_line,
                allowed_licenses,
                violations,
            );
        }
        Err((rel_line, msg)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: idx.saturating_add(rel_line),
                message: format!(
                    "Missing or invalid AGPL license header in CSS file: {msg}"
                ),
            });
        }
    }

    Ok(())
}

/// Check if an HTML line is a leading `<!DOCTYPE ...>` or `<?xml ...?>` preamble.
fn is_html_preamble_line(line: &str) -> bool {
    let trimmed = line.trim();
    let lower = trimmed.to_ascii_lowercase();
    (lower.starts_with("<!doctype") && lower.ends_with('>'))
        || (lower.starts_with("<?xml") && lower.ends_with("?>"))
}

/// Lint a single HTML file for a valid `<!-- ... -->`-wrapped license header.
pub fn lint_html_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = normalized.lines().collect();
    let mut idx = 0usize;
    while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
        idx = idx.saturating_add(1);
    }
    if lines.get(idx).is_some_and(|l| is_html_preamble_line(l)) {
        idx = idx.saturating_add(1);
        while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
            idx = idx.saturating_add(1);
        }
    }

    let Some(first_comment_line) = lines.get(idx) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message:
                "Missing `<!-- ... -->` AGPL license header at top of HTML file"
                    .to_string(),
        });
        return Ok(());
    };

    let Some(after_open) = first_comment_line.trim_start().strip_prefix("<!--")
    else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message:
                "Missing `<!-- ... -->` AGPL license header at top of HTML file"
                    .to_string(),
        });
        return Ok(());
    };

    let mut inner_lines: Vec<(&str, usize)> = Vec::new();
    let mut closed = false;

    if let Some(close_pos) = after_open.find("-->") {
        let before_close = after_open.get(..close_pos).unwrap_or("");
        inner_lines.push((before_close, idx));
        closed = true;
    } else {
        inner_lines.push((after_open, idx));
        let mut scan_idx = idx.saturating_add(1);
        while let Some(line) = lines.get(scan_idx) {
            if let Some(close_pos) = line.find("-->") {
                let before_close = line.get(..close_pos).unwrap_or("");
                inner_lines.push((before_close, scan_idx));
                closed = true;
                break;
            }
            inner_lines.push((line, scan_idx));
            scan_idx = scan_idx.saturating_add(1);
        }
    }

    if !closed {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: "Unclosed HTML license comment (`<!--` without `-->`)"
                .to_string(),
        });
        return Ok(());
    }

    for (text, line_idx) in &inner_lines {
        if text.contains("--") {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: line_idx.saturating_add(1),
                message: "Invalid `--` inside HTML license comment".to_string(),
            });
            return Ok(());
        }
    }

    while inner_lines
        .first()
        .is_some_and(|(t, _)| t.trim().is_empty())
    {
        inner_lines.remove(0);
    }
    while inner_lines.last().is_some_and(|(t, _)| t.trim().is_empty()) {
        let _ = inner_lines.pop();
    }

    let inner_line_offset = inner_lines.first().map_or(idx, |(_, l)| *l);
    let inner_strs: Vec<&str> = inner_lines.iter().map(|(t, _)| *t).collect();

    match parse_c_or_line_header(&inner_strs, file_path, false) {
        Ok(parsed_header) => {
            check_spdx_in_lines(
                file_path,
                &inner_strs,
                inner_line_offset,
                parsed_header.header_end_line,
                allowed_licenses,
                violations,
            );
        }
        Err((rel_line, msg)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: inner_line_offset.saturating_add(rel_line),
                message: format!(
                    "Missing or invalid AGPL license header in HTML file: {msg}"
                ),
            });
        }
    }

    Ok(())
}

/// Lint a file in `vendor/macos-minimal-sdk-additions/` for the required
/// `C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT` header and trailing
/// `LICENSES_ADDITIONAL_MAC_SYSROOT` block.
pub fn lint_mac_sysroot_addition_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    if !normalized.starts_with(C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "Missing or invalid C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT license header at top of macos-minimal-sdk-additions file".to_string(),
        });
    } else if let Some(first_line) =
        C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT.lines().next()
    {
        if let Some((_, expr)) = first_line.split_once(':') {
            let cleaned_expr = expr.trim().trim_end_matches("*/").trim();
            for license in parse_spdx_licenses(cleaned_expr) {
                if !allowed_licenses.contains(&license) {
                    violations.push(Violation {
                        file: file_path.to_path_buf(),
                        line: 1,
                        message: format!(
                            "License `{license}` is not listed in Cargo.toml `license` field"
                        ),
                    });
                }
            }
        }
    }

    if !has_trailing_block(&normalized, LICENSES_ADDITIONAL_MAC_SYSROOT) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: normalized.lines().count().max(1),
            message: "macos-minimal-sdk-additions file missing expected LICENSES_ADDITIONAL_MAC_SYSROOT block at end of file".to_string(),
        });
    }

    Ok(())
}

/// Lint a file in `vendor/macos-minimal-sdk-patches/` for the required trailing
/// `LICENSES_ADDITIONAL_MAC_SYSROOT` block.
pub fn lint_mac_sysroot_patch_file(
    file_path: &Path,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    if normalized.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    if !has_trailing_block(&normalized, LICENSES_ADDITIONAL_MAC_SYSROOT) {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: normalized.lines().count().max(1),
            message: "macos-minimal-sdk-patches file missing expected LICENSES_ADDITIONAL_MAC_SYSROOT block at end of file".to_string(),
        });
    }

    Ok(())
}

/// Add or upgrade `C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT` and trailing
/// `LICENSES_ADDITIONAL_MAC_SYSROOT` on files in
/// `vendor/macos-minimal-sdk-additions/`.
fn add_mac_sysroot_additions_headers(
    files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);
        let has_header =
            normalized.starts_with(C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT);
        let has_footer =
            has_trailing_block(&normalized, LICENSES_ADDITIONAL_MAC_SYSROOT);
        if has_header && has_footer {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let mut updated = if has_header {
            normalized
        } else {
            let rest = if let Some(after_c_agpl) =
                normalized.strip_prefix(C_AGPL_HEADER)
            {
                after_c_agpl.trim_start_matches('\n')
            } else if normalized.starts_with("/* SPDX-License-Identifier:") {
                if let Some(pos) = normalized.find('\n') {
                    normalized
                        .get(pos.saturating_add(1)..)
                        .unwrap_or("")
                        .trim_start_matches('\n')
                } else {
                    ""
                }
            } else {
                normalized.trim_start_matches('\n')
            };

            let mut buf = String::from(C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT);
            buf.push('\n');
            if !rest.is_empty() {
                buf.push('\n');
                buf.push_str(rest);
            }
            buf
        };

        if !has_trailing_block(&updated, LICENSES_ADDITIONAL_MAC_SYSROOT) {
            updated = append_trailing_block(
                &updated,
                LICENSES_ADDITIONAL_MAC_SYSROOT,
            );
        }

        fs::write(file_path, updated).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!(
            "Updated macOS sysroot addition header/footer on {}",
            relative.display()
        );
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Append `LICENSES_ADDITIONAL_MAC_SYSROOT` to files in
/// `vendor/macos-minimal-sdk-patches/` when missing.
fn add_mac_sysroot_patches_footers(
    files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);
        if has_trailing_block(&normalized, LICENSES_ADDITIONAL_MAC_SYSROOT) {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let updated =
            append_trailing_block(&normalized, LICENSES_ADDITIONAL_MAC_SYSROOT);
        fs::write(file_path, updated).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!(
            "Added LICENSES_ADDITIONAL_MAC_SYSROOT footer to {}",
            relative.display()
        );
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Add AGPL headers to files using a shared prefixed header constant.
fn add_prefixed_agpl_headers(
    files: &[PathBuf],
    workspace_root: &Path,
    header: &str,
    spdx_line: &str,
    kind_label: &str,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);
        if normalized.starts_with(header) {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let rest = normalized
            .strip_prefix(spdx_line)
            .map_or(normalized.as_str(), |after_spdx| {
                after_spdx.trim_start_matches('\n')
            });

        let mut new_content = String::from(header);
        new_content.push('\n');
        if !rest.is_empty() {
            new_content.push('\n');
            new_content.push_str(rest);
        }

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added {kind_label} header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Add Scheme headers to files that are missing them.
fn add_scheme_headers(
    scm_files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in scm_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        let normalized = normalize_newlines(&content);
        if normalized.starts_with(SCHEME_GPL_HEADER) {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let mut new_content = String::new();
        new_content.push_str(SCHEME_GPL_HEADER);
        new_content.push('\n');
        if !content.starts_with('\n') && !content.is_empty() {
            new_content.push('\n');
        }
        new_content.push_str(&content);

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added Scheme header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Add default headers to files that are missing headers and do not contain licensing keywords in comments.
fn add_headers(rs_files: &[PathBuf], workspace_root: &Path) -> Result<()> {
    let mut modified_count: usize = 0;
    let mut skipped_keyword_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in rs_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        // If already has valid header, leave untouched
        if parse_license_header(&content, file_path).is_ok() {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        // If contains MIT, APACHE, GPL, or SPDX in any comment, skip automated edits
        if comment_contains_licensing_keywords(&content, true) {
            let relative =
                file_path.strip_prefix(workspace_root).unwrap_or(file_path);
            println!(
                "Skipping automated edits for {}: contains licensing keywords in comments",
                relative.display()
            );
            skipped_keyword_count = skipped_keyword_count.saturating_add(1);
            continue;
        }

        let is_pan = is_pan_file(file_path);
        let header = if is_pan {
            PAN_MIT_HEADER
        } else {
            DEFAULT_AGPL_HEADER
        };

        let mut new_content = String::new();
        new_content.push_str(header);
        new_content.push('\n');
        if !content.starts_with('\n') && !content.is_empty() {
            new_content.push('\n');
        }
        new_content.push_str(&content);

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    println!("\nHeader addition summary:");
    println!("  Modified: {modified_count}");
    println!("  Skipped (licensing keywords): {skipped_keyword_count}");
    println!("  Already valid: {already_valid_count}");

    Ok(())
}

/// Add AGPL headers to Dockerfiles that are missing them.
fn add_docker_headers(
    docker_files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in docker_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        let normalized = normalize_newlines(&content);
        let mut directive_prefix = String::new();
        let mut rest = normalized.as_str();

        for line in normalized.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("# syntax=")
                || trimmed.starts_with("# escape=")
            {
                directive_prefix.push_str(line);
                directive_prefix.push('\n');
                if let Some(pos) = rest.find('\n') {
                    rest = rest.get(pos.saturating_add(1)..).unwrap_or("");
                }
            } else {
                break;
            }
        }

        if rest.trim_start_matches('\n').starts_with(HASH_AGPL_HEADER) {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let mut new_content = directive_prefix;
        if !new_content.is_empty() && !new_content.ends_with('\n') {
            new_content.push('\n');
        }
        new_content.push_str(HASH_AGPL_HEADER);
        new_content.push('\n');
        if !rest.starts_with('\n') && !rest.is_empty() {
            new_content.push('\n');
        }
        new_content.push_str(rest.trim_start_matches('\n'));

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added Dockerfile header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Add AGPL headers to Python files that are missing them.
fn add_python_headers(
    python_files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;
    let mac_sysroot_py_footer =
        format_hash_license_footer(LICENSES_ADDITIONAL_MAC_SYSROOT);

    for file_path in python_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        let normalized = normalize_newlines(&content);
        let first_line = normalized.lines().next().unwrap_or("");
        let (shebang_prefix, rest) = if first_line.starts_with("#!") {
            let pos = normalized.find('\n').unwrap_or(normalized.len());
            let line = normalized.get(..pos).unwrap_or("");
            let remaining =
                normalized.get(pos.saturating_add(1)..).unwrap_or("");
            (format!("{line}\n"), remaining)
        } else {
            (String::new(), normalized.as_str())
        };

        let has_header =
            rest.trim_start_matches('\n').starts_with(HASH_AGPL_HEADER);
        let needs_mac_footer = is_compile_macos_sysroot_py(file_path)
            && !has_trailing_block(&normalized, &mac_sysroot_py_footer);

        if has_header && !needs_mac_footer {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let mut new_content = if has_header {
            normalized
        } else {
            let mut buf = shebang_prefix;
            buf.push_str(HASH_AGPL_HEADER);
            buf.push('\n');
            if !rest.starts_with('\n') && !rest.is_empty() {
                buf.push('\n');
            }
            buf.push_str(rest.trim_start_matches('\n'));
            buf
        };

        if needs_mac_footer {
            new_content =
                append_trailing_block(&new_content, &mac_sysroot_py_footer);
        }

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added Python header/footer to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

/// Add AGPL headers to shell scripts that are missing them.
fn add_shell_headers(
    shell_files: &[PathBuf],
    workspace_root: &Path,
) -> Result<(usize, usize)> {
    let mut modified_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in shell_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        let normalized = normalize_newlines(&content);
        let first_line = normalized.lines().next().unwrap_or("");
        let rest = if first_line.starts_with("#!") {
            let pos = normalized.find('\n').unwrap_or(normalized.len());
            normalized.get(pos.saturating_add(1)..).unwrap_or("")
        } else {
            normalized.as_str()
        };

        if rest.trim_start_matches('\n').starts_with(HASH_AGPL_HEADER) {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let mut new_content = String::from("#!/usr/bin/env bash\n");
        new_content.push_str(HASH_AGPL_HEADER);
        new_content.push('\n');
        if !rest.starts_with('\n') && !rest.is_empty() {
            new_content.push('\n');
        }
        new_content.push_str(rest.trim_start_matches('\n'));

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added shell header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, already_valid_count))
}

#[derive(Debug, Clone, Copy)]
enum BlockHeaderTarget {
    COrAsm,
    TypeScript,
    Css,
}

impl BlockHeaderTarget {
    fn allow_line_comments(self) -> bool {
        match self {
            Self::COrAsm | Self::TypeScript => true,
            Self::Css => false,
        }
    }

    fn allow_shebang(self) -> bool {
        matches!(self, Self::TypeScript)
    }

    fn allow_css_charset(self) -> bool {
        matches!(self, Self::Css)
    }

    fn label(self) -> &'static str {
        match self {
            Self::COrAsm => "C/assembly",
            Self::TypeScript => "TypeScript",
            Self::Css => "CSS",
        }
    }
}

/// Add AGPL headers to C/assembly, TypeScript, or CSS files while preserving
/// valid existing headers, optional leading directives, and skipping files with
/// third-party licensing keywords in comments.
fn add_block_comment_headers(
    files: &[PathBuf],
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
    target: BlockHeaderTarget,
) -> Result<(usize, usize, usize)> {
    let mut modified_count: usize = 0;
    let mut skipped_keyword_count: usize = 0;
    let mut already_valid_count: usize = 0;
    let allow_line_comments = target.allow_line_comments();
    let allow_shebang = target.allow_shebang();
    let allow_css_charset = target.allow_css_charset();
    let kind_label = target.label();

    for file_path in files {
        let mut current_violations = Vec::new();
        match target {
            BlockHeaderTarget::Css => {
                lint_css_file(
                    file_path,
                    allowed_licenses,
                    &mut current_violations,
                )?;
            }
            BlockHeaderTarget::TypeScript => {
                lint_ts_file(
                    file_path,
                    allowed_licenses,
                    &mut current_violations,
                )?;
            }
            BlockHeaderTarget::COrAsm => {
                lint_c_or_asm_file(
                    file_path,
                    allowed_licenses,
                    &mut current_violations,
                )?;
            }
        }
        if current_violations.is_empty() {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);

        if comment_contains_licensing_keywords(&normalized, allow_line_comments)
        {
            let first_trimmed = normalized.trim_start_matches('\n');
            if !first_trimmed
                .starts_with("/* SPDX-License-Identifier: AGPL-3.0-or-later */")
                && !(allow_line_comments
                    && first_trimmed.starts_with(
                        "// SPDX-License-Identifier: AGPL-3.0-or-later\n",
                    ))
            {
                let relative =
                    file_path.strip_prefix(workspace_root).unwrap_or(file_path);
                println!(
                    "Skipping automated edits for {}: contains licensing keywords in comments",
                    relative.display()
                );
                skipped_keyword_count = skipped_keyword_count.saturating_add(1);
                continue;
            }
        }

        let first_line = normalized.lines().next().unwrap_or("");
        let (directive_prefix, rest_after_directive) = if (allow_shebang
            && first_line.starts_with("#!"))
            || (allow_css_charset && is_css_charset_line(first_line))
        {
            let pos = normalized.find('\n').unwrap_or(normalized.len());
            let line = normalized.get(..pos).unwrap_or("");
            let remaining =
                normalized.get(pos.saturating_add(1)..).unwrap_or("");
            (format!("{line}\n"), remaining)
        } else {
            (String::new(), normalized.as_str())
        };

        let rest = rest_after_directive
            .trim_start_matches('\n')
            .strip_prefix("/* SPDX-License-Identifier: AGPL-3.0-or-later */")
            .map_or_else(
                || rest_after_directive.trim_start_matches('\n'),
                |after_spdx| after_spdx.trim_start_matches('\n'),
            );

        let header = if is_pan_file(file_path) {
            PAN_MIT_HEADER
        } else {
            C_AGPL_HEADER
        };

        let mut new_content = directive_prefix;
        new_content.push_str(header);
        new_content.push('\n');
        if !rest.is_empty() {
            new_content.push('\n');
            new_content.push_str(rest);
        }

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added {kind_label} header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, skipped_keyword_count, already_valid_count))
}

/// Add LibreJS `@license` / `@license-end` comments and `C_AGPL_HEADER` to
/// JavaScript files without overwriting existing third-party license headers.
fn add_js_headers(
    js_files: &[PathBuf],
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
) -> Result<(usize, usize, usize)> {
    let mut modified_count: usize = 0;
    let mut skipped_keyword_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in js_files {
        let mut current_violations = Vec::new();
        lint_js_file(file_path, allowed_licenses, &mut current_violations)?;
        if current_violations.is_empty() {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);

        let first_line = normalized.lines().next().unwrap_or("");
        let (shebang_prefix, after_shebang) = if first_line.starts_with("#!") {
            let pos = normalized.find('\n').unwrap_or(normalized.len());
            let line = normalized.get(..pos).unwrap_or("");
            let remaining =
                normalized.get(pos.saturating_add(1)..).unwrap_or("");
            (format!("{line}\n"), remaining)
        } else {
            (String::new(), normalized.as_str())
        };

        let trimmed_after_shebang = after_shebang.trim_start_matches('\n');
        let next_first_line =
            trimmed_after_shebang.lines().next().unwrap_or("");
        let after_agpl_magnet = if next_first_line.starts_with(
            "// @license magnet:?xt=urn:btih:0b31508aeb0634b347b8270c7bee4d411b5d4109&dn=agpl-3.0.txt",
        ) {
            let pos = trimmed_after_shebang
                .find('\n')
                .unwrap_or(trimmed_after_shebang.len());
            trimmed_after_shebang
                .get(pos.saturating_add(1)..)
                .unwrap_or("")
                .trim_start_matches('\n')
        } else {
            trimmed_after_shebang
        };

        let candidate_lines: Vec<&str> = after_agpl_magnet.lines().collect();
        let has_valid_inner_header = if let Ok(parsed) =
            parse_c_or_line_header(&candidate_lines, file_path, true)
        {
            let mut spdx_violations = Vec::new();
            check_spdx_in_lines(
                file_path,
                &candidate_lines,
                0,
                parsed.header_end_line,
                allowed_licenses,
                &mut spdx_violations,
            );
            spdx_violations.is_empty()
                && !matches!(parsed.kind, HeaderKind::AllowNonAgpl)
        } else {
            false
        };

        let mut new_content = if has_valid_inner_header {
            let mut buf = shebang_prefix;
            buf.push_str(JS_LIBREJS_AGPL_START);
            buf.push('\n');
            buf.push_str(after_agpl_magnet);
            buf
        } else {
            if comment_contains_licensing_keywords(&normalized, true) {
                let relative =
                    file_path.strip_prefix(workspace_root).unwrap_or(file_path);
                println!(
                    "Skipping automated edits for {}: contains licensing keywords in comments",
                    relative.display()
                );
                skipped_keyword_count = skipped_keyword_count.saturating_add(1);
                continue;
            }

            let header = if is_pan_file(file_path) {
                PAN_MIT_HEADER
            } else {
                C_AGPL_HEADER
            };

            let mut buf = shebang_prefix;
            buf.push_str(JS_LIBREJS_AGPL_START);
            buf.push('\n');
            buf.push_str(header);
            buf.push('\n');
            if !after_agpl_magnet.is_empty() {
                buf.push('\n');
                buf.push_str(after_agpl_magnet);
            }
            buf
        };

        if !has_trailing_block(&new_content, JS_LIBREJS_END) {
            new_content = append_trailing_block(&new_content, JS_LIBREJS_END);
        } else if !new_content.ends_with('\n') {
            new_content.push('\n');
        }

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added JavaScript header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, skipped_keyword_count, already_valid_count))
}

/// Add `HTML_AGPL_HEADER` (`<!-- ... -->`) to HTML files while preserving
/// leading `<!DOCTYPE ...>` / `<?xml ...?>` declarations and skipping files
/// that already contain licensing keywords in HTML comments.
fn add_html_headers(
    html_files: &[PathBuf],
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
) -> Result<(usize, usize, usize)> {
    let mut modified_count: usize = 0;
    let mut skipped_keyword_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in html_files {
        let mut current_violations = Vec::new();
        lint_html_file(file_path, allowed_licenses, &mut current_violations)?;
        if current_violations.is_empty() {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);

        if html_comment_contains_licensing_keywords(&normalized) {
            let relative =
                file_path.strip_prefix(workspace_root).unwrap_or(file_path);
            println!(
                "Skipping automated edits for {}: contains licensing keywords in comments",
                relative.display()
            );
            skipped_keyword_count = skipped_keyword_count.saturating_add(1);
            continue;
        }

        let trimmed_leading = normalized.trim_start_matches('\n');
        let first_line = trimmed_leading.lines().next().unwrap_or("");
        let (preamble_prefix, rest) = if is_html_preamble_line(first_line) {
            let pos =
                trimmed_leading.find('\n').unwrap_or(trimmed_leading.len());
            let line = trimmed_leading.get(..pos).unwrap_or("");
            let remaining = trimmed_leading
                .get(pos.saturating_add(1)..)
                .unwrap_or("")
                .trim_start_matches('\n');
            (format!("{line}\n"), remaining)
        } else {
            (String::new(), trimmed_leading)
        };

        let mut new_content = preamble_prefix;
        if is_pan_file(file_path) {
            new_content.push_str("<!--\n");
            new_content.push_str(PAN_MIT_HEADER);
            new_content.push_str("\n-->\n");
        } else {
            new_content.push_str(HTML_AGPL_HEADER);
            new_content.push('\n');
        }
        if !rest.is_empty() {
            new_content.push('\n');
            new_content.push_str(rest);
        }

        fs::write(file_path, new_content).with_context(|| {
            format!("failed to write {}", file_path.display())
        })?;

        let relative =
            file_path.strip_prefix(workspace_root).unwrap_or(file_path);
        println!("Added HTML header to {}", relative.display());
        modified_count = modified_count.saturating_add(1);
    }

    Ok((modified_count, skipped_keyword_count, already_valid_count))
}

pub fn run(workspace_root: &Path, do_add_headers: bool) -> Result<()> {
    let allowed_licenses = load_allowed_licenses(workspace_root)?;

    let DiscoveredFiles {
        rs_files,
        scm_files,
        docker_files,
        shell_files,
        python_files,
        wat_files,
        stagel_files,
        em3_files: _,
        c_asm_files,
        js_files,
        ts_files,
        css_files,
        html_files,
        mut violations,
    } = find_files(workspace_root)?;
    let mut mac_additions_files = Vec::new();
    let mut mac_patches_files = Vec::new();
    find_regular_files_sorted(
        &workspace_root.join("vendor/macos-minimal-sdk-additions"),
        &mut mac_additions_files,
    )?;
    find_regular_files_sorted(
        &workspace_root.join("vendor/macos-minimal-sdk-patches"),
        &mut mac_patches_files,
    )?;

    if do_add_headers {
        add_headers(&rs_files, workspace_root)?;
        let (scm_modified, scm_valid) =
            add_scheme_headers(&scm_files, workspace_root)?;
        println!("\nScheme header addition summary:");
        println!("  Modified: {scm_modified}");
        println!("  Already valid: {scm_valid}");

        let (docker_modified, docker_valid) =
            add_docker_headers(&docker_files, workspace_root)?;
        println!("\nDockerfile header addition summary:");
        println!("  Modified: {docker_modified}");
        println!("  Already valid: {docker_valid}");

        let (python_modified, python_valid) =
            add_python_headers(&python_files, workspace_root)?;
        println!("\nPython header addition summary:");
        println!("  Modified: {python_modified}");
        println!("  Already valid: {python_valid}");

        let (shell_modified, shell_valid) =
            add_shell_headers(&shell_files, workspace_root)?;
        println!("\nShell script header addition summary:");
        println!("  Modified: {shell_modified}");
        println!("  Already valid: {shell_valid}");

        let (wat_modified, wat_valid) = add_prefixed_agpl_headers(
            &wat_files,
            workspace_root,
            WAT_AGPL_HEADER,
            ";; SPDX-License-Identifier: AGPL-3.0-or-later",
            "WAT",
        )?;
        println!("\nWAT header addition summary:");
        println!("  Modified: {wat_modified}");
        println!("  Already valid: {wat_valid}");

        let (stagel_modified, stagel_valid) = add_prefixed_agpl_headers(
            &stagel_files,
            workspace_root,
            STAGEL_AGPL_HEADER,
            ": SPDX-License-Identifier: AGPL-3.0-or-later",
            "StageL 3 / StageR 3",
        )?;
        println!("\nStageL 3 / StageR 3 header addition summary:");
        println!("  Modified: {stagel_modified}");
        println!("  Already valid: {stagel_valid}");

        let (c_asm_modified, c_asm_skipped, c_asm_valid) =
            add_block_comment_headers(
                &c_asm_files,
                workspace_root,
                &allowed_licenses,
                BlockHeaderTarget::COrAsm,
            )?;
        println!("\nC/assembly header addition summary:");
        println!("  Modified: {c_asm_modified}");
        println!("  Skipped (licensing keywords): {c_asm_skipped}");
        println!("  Already valid: {c_asm_valid}");

        let (js_modified, js_skipped, js_valid) =
            add_js_headers(&js_files, workspace_root, &allowed_licenses)?;
        println!("\nJavaScript header addition summary:");
        println!("  Modified: {js_modified}");
        println!("  Skipped (licensing keywords): {js_skipped}");
        println!("  Already valid: {js_valid}");

        let (ts_modified, ts_skipped, ts_valid) = add_block_comment_headers(
            &ts_files,
            workspace_root,
            &allowed_licenses,
            BlockHeaderTarget::TypeScript,
        )?;
        println!("\nTypeScript header addition summary:");
        println!("  Modified: {ts_modified}");
        println!("  Skipped (licensing keywords): {ts_skipped}");
        println!("  Already valid: {ts_valid}");

        let (css_modified, css_skipped, css_valid) = add_block_comment_headers(
            &css_files,
            workspace_root,
            &allowed_licenses,
            BlockHeaderTarget::Css,
        )?;
        println!("\nCSS header addition summary:");
        println!("  Modified: {css_modified}");
        println!("  Skipped (licensing keywords): {css_skipped}");
        println!("  Already valid: {css_valid}");

        let (html_modified, html_skipped, html_valid) =
            add_html_headers(&html_files, workspace_root, &allowed_licenses)?;
        println!("\nHTML header addition summary:");
        println!("  Modified: {html_modified}");
        println!("  Skipped (licensing keywords): {html_skipped}");
        println!("  Already valid: {html_valid}");

        let (mac_add_modified, mac_add_valid) =
            add_mac_sysroot_additions_headers(
                &mac_additions_files,
                workspace_root,
            )?;
        println!("\nmacOS sysroot additions header/footer summary:");
        println!("  Modified: {mac_add_modified}");
        println!("  Already valid: {mac_add_valid}");

        let (mac_patch_modified, mac_patch_valid) =
            add_mac_sysroot_patches_footers(
                &mac_patches_files,
                workspace_root,
            )?;
        println!("\nmacOS sysroot patches footer summary:");
        println!("  Modified: {mac_patch_modified}");
        println!("  Already valid: {mac_patch_valid}");
        return Ok(());
    }

    for file_path in &rs_files {
        lint_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &scm_files {
        lint_scm_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &docker_files {
        lint_docker_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &python_files {
        lint_python_file(
            file_path,
            workspace_root,
            &allowed_licenses,
            &mut violations,
        )?;
    }
    for file_path in &shell_files {
        lint_shell_file(
            file_path,
            workspace_root,
            &allowed_licenses,
            &mut violations,
        )?;
    }
    for file_path in &wat_files {
        lint_wat_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &stagel_files {
        lint_stagel_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &c_asm_files {
        lint_c_or_asm_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &js_files {
        lint_js_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &ts_files {
        lint_ts_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &css_files {
        lint_css_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &html_files {
        lint_html_file(file_path, &allowed_licenses, &mut violations)?;
    }
    for file_path in &mac_additions_files {
        lint_mac_sysroot_addition_file(
            file_path,
            &allowed_licenses,
            &mut violations,
        )?;
    }
    for file_path in &mac_patches_files {
        lint_mac_sysroot_patch_file(file_path, &mut violations)?;
    }

    let total_files = rs_files
        .len()
        .saturating_add(scm_files.len())
        .saturating_add(docker_files.len())
        .saturating_add(python_files.len())
        .saturating_add(shell_files.len())
        .saturating_add(wat_files.len())
        .saturating_add(stagel_files.len())
        .saturating_add(c_asm_files.len())
        .saturating_add(js_files.len())
        .saturating_add(ts_files.len())
        .saturating_add(css_files.len())
        .saturating_add(html_files.len())
        .saturating_add(mac_additions_files.len())
        .saturating_add(mac_patches_files.len());

    if violations.is_empty() {
        println!(
            "header and docblock lint passed ({} files checked: {} Rust, {} Scheme, {} Dockerfile, {} Python, {} Shell, {} WAT, {} StageL, {} C/Assembly, {} JS, {} TS, {} CSS, {} HTML, {} MacSDKAdditions, {} MacSDKPatches)",
            total_files,
            rs_files.len(),
            scm_files.len(),
            docker_files.len(),
            python_files.len(),
            shell_files.len(),
            wat_files.len(),
            stagel_files.len(),
            c_asm_files.len(),
            js_files.len(),
            ts_files.len(),
            css_files.len(),
            html_files.len(),
            mac_additions_files.len(),
            mac_patches_files.len()
        );
        return Ok(());
    }

    eprintln!(
        "header and docblock lint failed: found {} violations across {} files.\n",
        violations.len(),
        total_files
    );

    for v in &violations {
        let relative = v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
        eprintln!("  {}:{}: {}", relative.display(), v.line, v.message);
    }

    bail!(
        "header and docblock lint failed with {} violations",
        violations.len()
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

    #[test]
    fn test_lint_shell_file_valid() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_sh_valid_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let sub_dir = temp_dir.join("scripts");
        fs::create_dir_all(&sub_dir).unwrap();
        let script_path = sub_dir.join("test-script");

        let content = format!(
            "#!/usr/bin/env bash\n{HASH_AGPL_HEADER}\n\n# Purpose comment\nset -euo pipefail\n\ncd \"$(dirname \"$(readlink -f \"${{BASH_SOURCE[0]}}\")\")/..\" || exit 1\n"
        );
        fs::write(&script_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_shell_file(&script_path, &temp_dir, &allowed, &mut violations)
            .unwrap();
        assert!(
            violations.is_empty(),
            "Unexpected violations: {violations:?}"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_shell_file_rejects_missing_hash_agpl_header() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_sh_invalid_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let sub_dir = temp_dir.join("scripts");
        fs::create_dir_all(&sub_dir).unwrap();
        let script_path = sub_dir.join("test-compressors-old");

        // Only SPDX-License-Identifier without the required full HASH_AGPL_HEADER block
        let content = "#!/usr/bin/env bash\n# SPDX-License-Identifier: AGPL-3.0-or-later\n#\n# Comment\nset -euo pipefail\n\ncd \"$(dirname \"$(readlink -f \"${BASH_SOURCE[0]}\")\")/..\" || exit 1\n";
        fs::write(&script_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_shell_file(&script_path, &temp_dir, &allowed, &mut violations)
            .unwrap();
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains(
            "Missing or invalid AGPL license header in shell script"
        ));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_shell_file_rejects_invalid_shebang_and_missing_cd() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_sh_shebang_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let script_path = temp_dir.join("bad-script.sh");

        let content = format!(
            "#!/bin/sh\n{HASH_AGPL_HEADER}\n\nset -euo pipefail\n\necho 'missing cd'\n"
        );
        fs::write(&script_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_shell_file(&script_path, &temp_dir, &allowed, &mut violations)
            .unwrap();
        assert!(
            violations.iter().any(|v| v.message.contains(
                "Shell script shebang must be `#!/usr/bin/env bash`"
            ))
        );
        assert!(
            violations
                .iter()
                .any(|v| v.message.contains("Expected `cd"))
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_scm_file_valid() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_scm_valid_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let scm_path = temp_dir.join("patch.scm");

        let content = format!(
            "{SCHEME_GPL_HEADER}\n\n;;; Purpose of this patch module\n(define-module (test))\n"
        );
        fs::write(&scm_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("GPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_scm_file(&scm_path, &allowed, &mut violations).unwrap();
        assert!(
            violations.is_empty(),
            "Unexpected violations: {violations:?}"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_scm_file_rejects_missing_header() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_scm_invalid_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let scm_path = temp_dir.join("patch.scm");

        let content = ";;; Missing GPL header\n(define-module (test))\n";
        fs::write(&scm_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("GPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_scm_file(&scm_path, &allowed, &mut violations).unwrap();
        assert_eq!(violations.len(), 1);
        assert!(
            violations[0]
                .message
                .contains("Missing or invalid Scheme GPL license header")
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_scm_file_rejects_missing_purpose_comment() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_scm_no_comment_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let scm_path = temp_dir.join("patch.scm");

        let content =
            format!("{SCHEME_GPL_HEADER}\n\n(define-module (test))\n");
        fs::write(&scm_path, content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("GPL-3.0-or-later".to_string());
        let mut violations = Vec::new();
        lint_scm_file(&scm_path, &allowed, &mut violations).unwrap();
        assert_eq!(violations.len(), 1);
        assert!(
            violations[0]
                .message
                .contains("Expected file purpose comment")
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_python_file_valid_and_invalid() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_py_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let valid_py = temp_dir.join("valid.py");
        let invalid_py = temp_dir.join("invalid.py");

        let valid_content = format!(
            "#!/usr/bin/env python3\n{HASH_AGPL_HEADER}\n\n\"\"\"Docstring\"\"\"\n"
        );
        fs::write(&valid_py, valid_content).unwrap();

        let invalid_content =
            "#!/usr/bin/env python3\n\"\"\"Docstring without license\"\"\"\n";
        fs::write(&invalid_py, invalid_content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());

        let mut violations = Vec::new();
        lint_python_file(&valid_py, &temp_dir, &allowed, &mut violations)
            .unwrap();
        assert!(violations.is_empty());

        lint_python_file(&invalid_py, &temp_dir, &allowed, &mut violations)
            .unwrap();
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains(
            "Missing or invalid AGPL license header in Python script"
        ));

        let script_dir = temp_dir.join("scripts");
        fs::create_dir_all(&script_dir).unwrap();
        let script_no_cd = script_dir.join("bad.py");
        let script_with_cd = script_dir.join("good.py");

        fs::write(
            &script_no_cd,
            format!(
                "#!/usr/bin/env python3\n{HASH_AGPL_HEADER}\n\nprint('hello')\n"
            ),
        )
        .unwrap();
        fs::write(
            &script_with_cd,
            format!("#!/usr/bin/env python3\n{HASH_AGPL_HEADER}\n\ndef find_repo_root(): pass\n"),
        ).unwrap();

        let mut v_no_cd = Vec::new();
        lint_python_file(&script_no_cd, &temp_dir, &allowed, &mut v_no_cd)
            .unwrap();
        assert_eq!(v_no_cd.len(), 1);
        assert!(v_no_cd[0].message.contains("consistent working directory"));

        let mut v_with_cd = Vec::new();
        lint_python_file(&script_with_cd, &temp_dir, &allowed, &mut v_with_cd)
            .unwrap();
        assert!(v_with_cd.is_empty());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_docker_file_valid_and_invalid() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_lint_docker_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let valid_df = temp_dir.join("Dockerfile");
        let invalid_df = temp_dir.join("Dockerfile.bad");

        let valid_content =
            format!("{HASH_AGPL_HEADER}\n\nFROM alpine:latest\n");
        fs::write(&valid_df, valid_content).unwrap();

        let invalid_content = "FROM alpine:latest\n";
        fs::write(&invalid_df, invalid_content).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());

        let mut violations = Vec::new();
        lint_docker_file(&valid_df, &allowed, &mut violations).unwrap();
        assert!(violations.is_empty());

        lint_docker_file(&invalid_df, &allowed, &mut violations).unwrap();
        assert_eq!(violations.len(), 1);
        assert!(
            violations[0].message.contains(
                "Missing or invalid AGPL license header in Dockerfile"
            )
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_find_files_includes_compression_scripts_and_patches_scheme() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_find_files_coverage_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        // 1. Scheme patch under scripts/guix/patches/
        let patches_dir = temp_dir.join("scripts/guix/patches");
        fs::create_dir_all(&patches_dir).unwrap();
        let patch_file = patches_dir.join("abseil-cpp.scm");
        fs::write(&patch_file, ";;; test patch\n").unwrap();

        // 2. Extensionless script under formats/compression/fixtures/
        let comp_fixtures_dir =
            temp_dir.join("src/formats/compression/fixtures");
        fs::create_dir_all(&comp_fixtures_dir).unwrap();
        let test_compressors = comp_fixtures_dir.join("test-compressors");
        fs::write(&test_compressors, "#!/usr/bin/env bash\necho test\n")
            .unwrap();

        // 3. Python file in compression fixtures
        let oracle_py = comp_fixtures_dir.join("codec-oracle.py");
        fs::write(&oracle_py, "#!/usr/bin/env python3\n").unwrap();

        // 4. Other data directory without Cargo.toml (should be skipped)
        let other_data_dir = temp_dir.join("src/formats/other/data");
        fs::create_dir_all(&other_data_dir).unwrap();
        let other_file = other_data_dir.join("ignored.rs");
        fs::write(&other_file, "fn dummy() {}\n").unwrap();

        // 5. Vendor directory (should be skipped)
        let vendor_dir = temp_dir.join("vendor/some_crate");
        fs::create_dir_all(&vendor_dir).unwrap();
        let vendor_file = vendor_dir.join("lib.rs");
        fs::write(&vendor_file, "fn vendor() {}\n").unwrap();

        let DiscoveredFiles {
            rs_files,
            scm_files,
            shell_files,
            python_files,
            ..
        } = find_files(&temp_dir).unwrap();

        assert_eq!(scm_files, vec![patch_file]);
        assert_eq!(shell_files, vec![test_compressors]);
        assert_eq!(python_files, vec![oracle_py]);
        assert!(
            rs_files.is_empty(),
            "Other data and vendor should be excluded from rs_files"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_repo_find_files_covers_test_compressors_and_scheme_patches() {
        let repo_root = if let Ok(canon) = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
        {
            canon
        } else if let Ok(win_root) = std::env::var("CTB_WIN_TEST_ROOT") {
            let p = PathBuf::from(win_root);
            if !p.join("Cargo.toml").exists() {
                return;
            }
            p
        } else {
            return;
        };

        let DiscoveredFiles {
            scm_files,
            shell_files,
            ..
        } = find_files(&repo_root).unwrap();

        let has_test_compressors = shell_files.iter().any(|p| {
            p.ends_with("src/formats/compression/fixtures/test-compressors")
        });
        assert!(
            has_test_compressors,
            "find_files must include test-compressors in shell_files"
        );

        let has_generate_fixtures = shell_files.iter().any(|p| {
            p.ends_with("src/formats/compression/fixtures/generate-compression-fixtures")
        });
        assert!(
            has_generate_fixtures,
            "find_files must include generate-compression-fixtures in shell_files"
        );

        let patch_scm_count = scm_files
            .iter()
            .filter(|p| {
                p.to_string_lossy()
                    .replace('\\', "/")
                    .contains("scripts/guix/patches")
            })
            .count();
        assert!(
            patch_scm_count >= 80,
            "find_files must find all Scheme files in scripts/guix/patches, found {patch_scm_count}"
        );
    }

    #[test]
    fn test_find_files_skips_only_root_vendor_and_old_not_nested() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_find_files_paths_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        // 1. Root /vendor, /old, /target, /built should be skipped
        let root_vendor = temp_dir.join("vendor/some_pkg");
        fs::create_dir_all(&root_vendor).unwrap();
        fs::write(root_vendor.join("ignored.rs"), "fn ignored() {}\n").unwrap();

        let root_old = temp_dir.join("old/legacy");
        fs::create_dir_all(&root_old).unwrap();
        fs::write(root_old.join("old.rs"), "fn old() {}\n").unwrap();

        let root_target = temp_dir.join("target/debug");
        fs::create_dir_all(&root_target).unwrap();
        fs::write(root_target.join("target.rs"), "fn target() {}\n").unwrap();

        let root_built = temp_dir.join("built/assets");
        fs::create_dir_all(&root_built).unwrap();
        fs::write(root_built.join("built.rs"), "fn built() {}\n").unwrap();

        // 2. Nested directories with names "vendor", "old", "generated" should NOT be skipped
        let nested_vendor = temp_dir.join("src/my_crate/vendor");
        fs::create_dir_all(&nested_vendor).unwrap();
        let nested_vendor_rs = nested_vendor.join("included_vendor.rs");
        fs::write(&nested_vendor_rs, "fn included_vendor() {}\n").unwrap();

        let nested_old = temp_dir.join("scripts/old");
        fs::create_dir_all(&nested_old).unwrap();
        let nested_old_sh = nested_old.join("included_old.sh");
        fs::write(&nested_old_sh, "#!/usr/bin/env bash\necho included\n")
            .unwrap();

        let nested_gen = temp_dir.join("src/my_crate/generated");
        fs::create_dir_all(&nested_gen).unwrap();
        let nested_gen_rs = nested_gen.join("included_gen.rs");
        fs::write(&nested_gen_rs, "fn included_gen() {}\n").unwrap();

        // 3. Known external/generated directories SHOULD be skipped
        let ref_impl = temp_dir.join("docs/reference-implementations");
        fs::create_dir_all(&ref_impl).unwrap();
        fs::write(ref_impl.join("skipped_ref.rs"), "fn skipped() {}\n")
            .unwrap();

        let guix_gen = temp_dir.join("packaging/guix/generated");
        fs::create_dir_all(&guix_gen).unwrap();
        fs::write(guix_gen.join("skipped_guix.scm"), ";;; skipped\n").unwrap();

        // 4. Kaitai generated directory should NOT be skipped (license headers are verified)
        let kaitai_gen = temp_dir.join("src/formats/kaitai/generated");
        fs::create_dir_all(&kaitai_gen).unwrap();
        let kaitai_rs = kaitai_gen.join("included_kaitai.rs");
        fs::write(&kaitai_rs, "fn included() {}\n").unwrap();

        // 5. Data directory in folder with Cargo.toml should be skipped
        let crate_dir = temp_dir.join("src/crate_with_cargo");
        fs::create_dir_all(&crate_dir).unwrap();
        fs::write(crate_dir.join("Cargo.toml"), "[package]\nname = \"test\"\n")
            .unwrap();
        let crate_data = crate_dir.join("data");
        fs::create_dir_all(&crate_data).unwrap();
        fs::write(crate_data.join("sample.rs"), "fn sample() {}\n").unwrap();

        let DiscoveredFiles {
            rs_files,
            scm_files,
            shell_files,
            ..
        } = find_files(&temp_dir).unwrap();

        // Verify nested vendor, nested generated, and kaitai generated rs files are included
        assert!(
            rs_files.contains(&nested_vendor_rs),
            "Nested vendor/ must NOT be skipped"
        );
        assert!(
            rs_files.contains(&nested_gen_rs),
            "Nested generated/ in crate must NOT be skipped"
        );
        assert!(
            rs_files.contains(&kaitai_rs),
            "Kaitai generated/ must NOT be skipped"
        );
        assert_eq!(
            rs_files.len(),
            3,
            "Nested vendor, nested generated, and kaitai generated rs files should be found"
        );

        // Verify nested old shell script is included
        assert_eq!(
            shell_files,
            vec![nested_old_sh],
            "Nested old/ must NOT be skipped"
        );

        // Verify scm_files is empty (guix generated skipped)
        assert!(
            scm_files.is_empty(),
            "packaging/guix/generated must be skipped"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_wat_and_stagel_headers() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_wat_stagel_headers_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());

        let wat_path = temp_dir.join("test.wat");
        fs::write(&wat_path, format!("{WAT_AGPL_HEADER}\n\n(module)\n"))
            .unwrap();
        let mut wat_violations = Vec::new();
        lint_wat_file(&wat_path, &allowed, &mut wat_violations).unwrap();
        assert!(wat_violations.is_empty(), "valid WAT header should pass");

        let bad_wat_path = temp_dir.join("bad.wat");
        fs::write(
            &bad_wat_path,
            ";; SPDX-License-Identifier: AGPL-3.0-or-later\n(module)\n",
        )
        .unwrap();
        let mut bad_wat_violations = Vec::new();
        lint_wat_file(&bad_wat_path, &allowed, &mut bad_wat_violations)
            .unwrap();
        assert_eq!(bad_wat_violations.len(), 1);

        let sl3_path = temp_dir.join("test.sl3");
        fs::write(&sl3_path, format!("{STAGEL_AGPL_HEADER}\n\nns demo/mod.\n"))
            .unwrap();
        let mut sl3_violations = Vec::new();
        lint_stagel_file(&sl3_path, &allowed, &mut sl3_violations).unwrap();
        assert!(
            sl3_violations.is_empty(),
            "valid StageL 3 header should pass"
        );

        let bad_sr3_path = temp_dir.join("bad.sr3");
        fs::write(&bad_sr3_path, ": missing header\nns demo/mod.\n").unwrap();
        let mut bad_sr3_violations = Vec::new();
        lint_stagel_file(&bad_sr3_path, &allowed, &mut bad_sr3_violations)
            .unwrap();
        assert_eq!(bad_sr3_violations.len(), 1);

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_lint_c_and_asm_headers() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_c_asm_headers_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();
        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());

        let c_path = temp_dir.join("valid.c");
        fs::write(&c_path, format!("{C_AGPL_HEADER}\n\nint x = 0;\n")).unwrap();
        let mut c_violations = Vec::new();
        lint_c_or_asm_file(&c_path, &allowed, &mut c_violations).unwrap();
        assert!(c_violations.is_empty(), "valid C header should pass");

        let default_c_path = temp_dir.join("valid_default.c");
        fs::write(
            &default_c_path,
            format!("{DEFAULT_AGPL_HEADER}\n\nint x = 0;\n"),
        )
        .unwrap();
        let mut default_c_violations = Vec::new();
        lint_c_or_asm_file(
            &default_c_path,
            &allowed,
            &mut default_c_violations,
        )
        .unwrap();
        assert!(
            default_c_violations.is_empty(),
            "valid DEFAULT_AGPL_HEADER in C file should pass"
        );

        let asm_path = temp_dir.join("valid.S");
        fs::write(&asm_path, format!("{C_AGPL_HEADER}\n\n.globl start\n"))
            .unwrap();
        let mut asm_violations = Vec::new();
        lint_c_or_asm_file(&asm_path, &allowed, &mut asm_violations).unwrap();
        assert!(asm_violations.is_empty(), "valid .S header should pass");

        let bad_c_path = temp_dir.join("bad.c");
        fs::write(
            &bad_c_path,
            "// SPDX-License-Identifier: AGPL-3.0-or-later\nint x = 0;\n",
        )
        .unwrap();
        let mut bad_c_violations = Vec::new();
        lint_c_or_asm_file(&bad_c_path, &allowed, &mut bad_c_violations)
            .unwrap();
        assert_eq!(bad_c_violations.len(), 1);

        let bad_asm_path = temp_dir.join("bad.S");
        fs::write(&bad_asm_path, ".globl start\n").unwrap();
        let mut bad_asm_violations = Vec::new();
        lint_c_or_asm_file(&bad_asm_path, &allowed, &mut bad_asm_violations)
            .unwrap();
        assert_eq!(bad_asm_violations.len(), 1);

        let DiscoveredFiles { c_asm_files, .. } =
            find_files(&temp_dir).unwrap();
        assert_eq!(c_asm_files.len(), 5);

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_mac_sysroot_additions_patches_and_script_lint_and_add() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_mac_sysroot_headers_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        fs::write(
            temp_dir.join("Cargo.toml"),
            r#"[package]
name = "dummy"
version = "0.1.0"
license = "AGPL-3.0-or-later AND (Apache-2.0 WITH LLVM-exception) AND NCSA AND BSD-2-Clause AND LicenseRef-FreeBSD-former-4-clause"
"#,
        )
        .unwrap();

        let add_dir =
            temp_dir.join("vendor/macos-minimal-sdk-additions/usr/include");
        let patch_dir = temp_dir.join(
            "vendor/macos-minimal-sdk-patches/freebsd-sysroot/usr/include",
        );
        let scripts_dir = temp_dir.join("scripts");
        fs::create_dir_all(&add_dir).unwrap();
        fs::create_dir_all(&patch_dir).unwrap();
        fs::create_dir_all(&scripts_dir).unwrap();

        let add_h = add_dir.join("port.h");
        fs::write(&add_h, format!("{C_AGPL_HEADER}\n\n#pragma once\n"))
            .unwrap();

        let patch_h = patch_dir.join("errno.h");
        fs::write(
            &patch_h,
            "/* SPDX-License-Identifier: BSD-3-Clause */\n#define ENOTSUP 45\n",
        )
        .unwrap();

        let script_py = scripts_dir.join("compile-macos-sysroot.py");
        fs::write(
            &script_py,
            format!(
                "#!/usr/bin/env python3\n{HASH_AGPL_HEADER}\n\nimport os\nos.chdir('.')\n"
            ),
        )
        .unwrap();

        // Initial lint must fail on all 3 files
        assert!(run(&temp_dir, false).is_err());

        // --add-headers must upgrade/populate all 3 files
        run(&temp_dir, true).unwrap();

        // Subsequent lint must pass cleanly
        run(&temp_dir, false).unwrap();

        // Re-running --add-headers must be idempotent (0 modified)
        let before_add = fs::read_to_string(&add_h).unwrap();
        let before_patch = fs::read_to_string(&patch_h).unwrap();
        let before_py = fs::read_to_string(&script_py).unwrap();
        run(&temp_dir, true).unwrap();
        assert_eq!(before_add, fs::read_to_string(&add_h).unwrap());
        assert_eq!(before_patch, fs::read_to_string(&patch_h).unwrap());
        assert_eq!(before_py, fs::read_to_string(&script_py).unwrap());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_js_ts_css_html_lint_and_derived_spdx_headers() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_web_headers_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        let mut allowed = BTreeSet::new();
        allowed.insert("AGPL-3.0-or-later".to_string());
        allowed.insert("MIT".to_string());

        // 1. JavaScript: standard LibreJS + C_AGPL_HEADER + @license-end
        let js_valid = temp_dir.join("app.js");
        fs::write(
            &js_valid,
            format!("{JS_LIBREJS_AGPL_START}\n{C_AGPL_HEADER}\n\nexport const x = 1;\n\n{JS_LIBREJS_END}\n"),
        )
        .unwrap();
        let mut v = Vec::new();
        lint_js_file(&js_valid, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "valid JS should pass: {v:?}");

        // JavaScript: missing @license-end fails
        let js_no_end = temp_dir.join("no_end.js");
        fs::write(
            &js_no_end,
            format!("{JS_LIBREJS_AGPL_START}\n{C_AGPL_HEADER}\n\nexport const x = 1;\n"),
        )
        .unwrap();
        v.clear();
        lint_js_file(&js_no_end, &allowed, &mut v).unwrap();
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains(JS_LIBREJS_END));

        // JavaScript: derived merged SPDX header passes when allowed, fails when unlisted
        let js_derived = temp_dir.join("derived.js");
        let derived_c_header = format!(
            "/* SPDX-License-Identifier: AGPL-3.0-or-later AND MIT */\n/* SPDX-License-Identifier for parts derived from widget-lib: MIT */\n{C_AGPL_COPYRIGHT_BLOCK}"
        );
        fs::write(
            &js_derived,
            format!("{JS_LIBREJS_AGPL_START}\n{derived_c_header}\n\nexport const y = 2;\n\n{JS_LIBREJS_END}\n"),
        )
        .unwrap();
        v.clear();
        lint_js_file(&js_derived, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "derived JS should pass: {v:?}");

        let mut agpl_only_allowed = BTreeSet::new();
        agpl_only_allowed.insert("AGPL-3.0-or-later".to_string());
        v.clear();
        lint_js_file(&js_derived, &agpl_only_allowed, &mut v).unwrap();
        assert!(
            v.iter().any(|err| err.message.contains("`MIT`")),
            "unlisted MIT in derived JS must fail: {v:?}"
        );

        // 2. TypeScript: .d.ts and derived SPDX
        let dts_valid = temp_dir.join("globals.d.ts");
        fs::write(
            &dts_valid,
            format!("{C_AGPL_HEADER}\n\ntype Foo = string;\n"),
        )
        .unwrap();
        v.clear();
        lint_ts_file(&dts_valid, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "valid .d.ts should pass: {v:?}");

        // 3. CSS: C_AGPL_HEADER and @charset valid; // line comments rejected
        let css_valid = temp_dir.join("style.css");
        fs::write(
            &css_valid,
            format!("@charset \"UTF-8\";\n{derived_c_header}\n\nbody {{ margin: 0; }}\n"),
        )
        .unwrap();
        v.clear();
        lint_css_file(&css_valid, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "valid CSS should pass: {v:?}");

        let css_bad_line_comment = temp_dir.join("bad_comment.css");
        fs::write(
            &css_bad_line_comment,
            format!("{DEFAULT_AGPL_HEADER}\n\nbody {{ margin: 0; }}\n"),
        )
        .unwrap();
        v.clear();
        lint_css_file(&css_bad_line_comment, &allowed, &mut v).unwrap();
        assert_eq!(
            v.len(),
            1,
            "CSS must reject // line comments in DEFAULT_AGPL_HEADER"
        );

        // 4. HTML: HTML_AGPL_HEADER, <!DOCTYPE html>, and derived SPDX inside <!-- -->
        let html_valid = temp_dir.join("page.html");
        fs::write(
            &html_valid,
            format!("<!DOCTYPE html>\n{HTML_AGPL_HEADER}\n\n<p>Hello</p>\n"),
        )
        .unwrap();
        v.clear();
        lint_html_file(&html_valid, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "valid HTML should pass: {v:?}");

        let html_derived = temp_dir.join("derived.html");
        fs::write(
            &html_derived,
            format!("<!--\n{derived_c_header}\n-->\n<p>Derived</p>\n"),
        )
        .unwrap();
        v.clear();
        lint_html_file(&html_derived, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "derived HTML should pass: {v:?}");

        v.clear();
        lint_html_file(&html_derived, &agpl_only_allowed, &mut v).unwrap();
        assert!(
            v.iter()
                .any(|err| err.line == 2 && err.message.contains("`MIT`")),
            "unlisted MIT in derived HTML must report line 2: {v:?}"
        );

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn test_add_headers_preserves_existing_licenses_and_skips_notes() {
        let temp_dir = std::env::temp_dir()
            .join(format!("test_web_add_headers_{}", std::process::id()));
        fs::create_dir_all(&temp_dir).unwrap();

        fs::write(
            temp_dir.join("Cargo.toml"),
            "[package]\nname = \"dummy\"\nversion = \"0.1.0\"\nlicense = \"AGPL-3.0-or-later AND MIT\"\n",
        )
        .unwrap();

        // notes/ directory must be skipped entirely
        let notes_dir = temp_dir.join("notes");
        fs::create_dir_all(&notes_dir).unwrap();
        fs::write(notes_dir.join("ref.js"), "var ref = 1;\n").unwrap();

        // boa_host/data must NOT be skipped even though boa_host has Cargo.toml
        let boa_dir = temp_dir.join("src/formats/javascript/boa_host");
        let boa_data = boa_dir.join("data");
        fs::create_dir_all(&boa_data).unwrap();
        fs::write(boa_dir.join("Cargo.toml"), "[package]\nname = \"boa\"\n")
            .unwrap();
        let setup_js = boa_data.join("setup.js");
        fs::write(&setup_js, "globalThis.x = 1;\n").unwrap();

        // JS file with legacy AGPL-3.0 LibreJS tag should be upgraded cleanly without duplicating
        let legacy_magnet_js = temp_dir.join("tool.js");
        fs::write(
            &legacy_magnet_js,
            "// @license magnet:?xt=urn:btih:0b31508aeb0634b347b8270c7bee4d411b5d4109&dn=agpl-3.0.txt AGPL-3.0\n\nexport function f() {}\n\n// @license-end\n",
        )
        .unwrap();

        // Files with existing third-party MIT/SPDX comments must NOT be overwritten by --add-headers
        let third_party_css = temp_dir.join("glass.css");
        let original_css = "/* MIT License\n * Copyright (c) 2023 Example\n */\n.btn { color: red; }\n";
        fs::write(&third_party_css, original_css).unwrap();

        let third_party_js = temp_dir.join("proxy.js");
        let original_js = "// SPDX-License-Identifier for parts derived from Foo: MIT\nconsole.log(1);\n";
        fs::write(&third_party_js, original_js).unwrap();

        let plain_ts = temp_dir.join("types.d.ts");
        fs::write(&plain_ts, "export type Id = string;\n").unwrap();

        let plain_html = temp_dir.join("intro.html");
        fs::write(&plain_html, "<p>Intro</p>\n").unwrap();

        let discovered = find_files(&temp_dir).unwrap();
        assert!(
            !discovered.js_files.iter().any(|p| p.ends_with("ref.js")),
            "notes/ref.js must be skipped"
        );
        assert!(
            discovered.js_files.contains(&setup_js),
            "boa_host/data/setup.js must be discovered"
        );
        assert_eq!(discovered.ts_files, vec![plain_ts.clone()]);
        assert_eq!(discovered.css_files, vec![third_party_css.clone()]);
        assert_eq!(discovered.html_files, vec![plain_html.clone()]);

        run(&temp_dir, true).unwrap();

        // Third-party files must remain completely untouched until manually merged
        assert_eq!(fs::read_to_string(&third_party_css).unwrap(), original_css);
        assert_eq!(fs::read_to_string(&third_party_js).unwrap(), original_js);

        // Plain / legacy-magnet files must now pass linting and have no duplicate @license-end
        let allowed = load_allowed_licenses(&temp_dir).unwrap();
        let mut v = Vec::new();
        lint_js_file(&setup_js, &allowed, &mut v).unwrap();
        lint_js_file(&legacy_magnet_js, &allowed, &mut v).unwrap();
        lint_ts_file(&plain_ts, &allowed, &mut v).unwrap();
        lint_html_file(&plain_html, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "auto-populated files must pass: {v:?}");

        let upgraded_tool = fs::read_to_string(&legacy_magnet_js).unwrap();
        assert_eq!(upgraded_tool.matches("// @license-end").count(), 1);
        assert_eq!(upgraded_tool.matches("// @license magnet:").count(), 1);

        fs::remove_dir_all(&temp_dir).ok();
    }
}
