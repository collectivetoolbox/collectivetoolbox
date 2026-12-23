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

//! Automated `--add-headers` population and top-level header lint runner.

use super::*;

/// Add or upgrade `C_AGPL_HEADER_FOR_ADDITIONS_MAC_SYSROOT` and trailing
/// `LICENSES_ADDITIONAL_MAC_SYSROOT` on files in
/// `vendor/macos-minimal-sdk-additions/`.
pub(crate) fn add_mac_sysroot_additions_headers(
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
pub(crate) fn add_mac_sysroot_patches_footers(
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
pub(crate) fn add_prefixed_agpl_headers(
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
pub(crate) fn add_scheme_headers(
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
pub(crate) fn add_headers(rs_files: &[PathBuf], workspace_root: &Path) -> Result<()> {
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
pub(crate) fn add_docker_headers(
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
pub(crate) fn add_python_headers(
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
pub(crate) fn add_shell_headers(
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
pub(crate) enum BlockHeaderTarget {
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
pub(crate) fn add_block_comment_headers(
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
pub(crate) fn add_js_headers(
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
pub(crate) fn add_html_headers(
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

/// Add `HTML_AGPL_HEADER` (`<!-- ... -->`) to Markdown files that lack a valid
/// license header and do not already carry existing SPDX or comment-embedded
/// licensing notices.
pub(crate) fn add_markdown_headers(
    md_files: &[PathBuf],
    workspace_root: &Path,
    allowed_licenses: &BTreeSet<String>,
) -> Result<(usize, usize, usize)> {
    let mut modified_count: usize = 0;
    let mut skipped_keyword_count: usize = 0;
    let mut already_valid_count: usize = 0;

    for file_path in md_files {
        let mut current_violations = Vec::new();
        lint_markdown_file(
            file_path,
            allowed_licenses,
            &mut current_violations,
        )?;
        if current_violations.is_empty() {
            already_valid_count = already_valid_count.saturating_add(1);
            continue;
        }

        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;
        let normalized = normalize_newlines(&content);
        let first_non_empty = normalized
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(str::trim_start)
            .unwrap_or("");
        let has_existing_notice =
            html_comment_contains_licensing_keywords(&normalized)
                || normalized
                    .to_ascii_lowercase()
                    .contains("spdx-license-identifier")
                || ((first_non_empty.starts_with("//")
                    || first_non_empty.starts_with("/*"))
                    && comment_contains_licensing_keywords(&normalized, true));

        if has_existing_notice {
            let relative =
                file_path.strip_prefix(workspace_root).unwrap_or(file_path);
            println!(
                "Skipping automated edits for {}: contains existing licensing notice",
                relative.display()
            );
            skipped_keyword_count = skipped_keyword_count.saturating_add(1);
            continue;
        }

        let rest = normalized.trim_start_matches('\n');
        let mut new_content = String::new();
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
        println!("Added Markdown header to {}", relative.display());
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
        em3_files,
        c_asm_files,
        js_files,
        ts_files,
        css_files,
        html_files,
        md_files,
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

        let (md_modified, md_skipped, md_valid) =
            add_markdown_headers(&md_files, workspace_root, &allowed_licenses)?;
        println!("\nMarkdown header addition summary:");
        println!("  Modified: {md_modified}");
        println!("  Skipped (licensing keywords): {md_skipped}");
        println!("  Already valid: {md_valid}");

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
    for file_path in &em3_files {
        lint_em3_file(file_path, &allowed_licenses, &mut violations)?;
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
    for file_path in &md_files {
        lint_markdown_file(file_path, &allowed_licenses, &mut violations)?;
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
        .saturating_add(md_files.len())
        .saturating_add(mac_additions_files.len())
        .saturating_add(mac_patches_files.len());

    if violations.is_empty() {
        println!(
            "header and docblock lint passed ({} files checked: {} Rust, {} Scheme, {} Dockerfile, {} Python, {} Shell, {} WAT, {} StageL, {} C/Assembly, {} JS, {} TS, {} CSS, {} HTML, {} Markdown, {} MacSDKAdditions, {} MacSDKPatches)",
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
            md_files.len(),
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
