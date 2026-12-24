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

//! Per-language license header, shebang, module docblock, and footer validators.

use super::*;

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
pub(crate) fn lint_prefixed_agpl_file(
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

/// Lint a single EM3 (`.em3`) file for the required `#!/usr/bin/env ctoolbox`
/// shebang, optional `@pin(...)` snapshot line, `@EM3Syntax(...)` syntax
/// declaration, SPDX license identifier, and `AGPL_COPYRIGHT_BLOCK`.
pub fn lint_em3_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    let lines: Vec<&str> = normalized.lines().collect();
    if lines.first().copied() != Some("#!/usr/bin/env ctoolbox") {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message:
                "EM3 file must start with `#!/usr/bin/env ctoolbox` on line 1"
                    .to_string(),
        });
        return Ok(());
    }
    let Some(&line2) = lines.get(1) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 2,
            message:
                "EM3 file must have `@EM3Syntax(...)` (or `@pin(...)` followed by `@EM3Syntax(...)`) on line 2"
                    .to_string(),
        });
        return Ok(());
    };
    let syntax_idx = if let Some(pin_body) = line2
        .strip_prefix("@pin(")
        .and_then(|s| s.strip_suffix(')'))
    {
        if pin_body.trim().is_empty() {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: 2,
                message:
                    "EM3 `@pin(...)` declaration on line 2 must contain at least one Dc pin ID"
                        .to_string(),
            });
            return Ok(());
        }
        2usize
    } else {
        1usize
    };
    let syntax_line_no = syntax_idx.saturating_add(1);
    let Some(&syntax_line) = lines.get(syntax_idx) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: syntax_line_no,
            message: format!(
                "EM3 file must have `@EM3Syntax(...)` declaration on line {syntax_line_no}"
            ),
        });
        return Ok(());
    };
    if !syntax_line.starts_with("@EM3Syntax(") || !syntax_line.ends_with(')') {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: syntax_line_no,
            message: format!(
                "EM3 file must have `@EM3Syntax(...)` declaration on line {syntax_line_no}"
            ),
        });
        return Ok(());
    }
    let header_start_idx = syntax_idx.saturating_add(1);
    // Reason for fallback: lines up to header_start_idx were validated above; a header-only file yields an empty slice that fails license parsing cleanly.
    let rest = lines.get(header_start_idx..).unwrap_or(&[]).join("\n");
    let parsed_header = match parse_license_header(&rest, file_path) {
        Ok(h) => h,
        Err((rel_line, err)) => {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: rel_line.saturating_add(header_start_idx),
                message: err,
            });
            return Ok(());
        }
    };
    check_header_licenses(
        file_path,
        &rest,
        &parsed_header,
        allowed_licenses,
        violations,
    );
    Ok(())
}

/// Lint a single C (`.c`) or assembly (`.S`) file for a valid license header.
fn is_mini_wasmrt_file(file_path: &Path) -> bool {
    let norm = file_path.to_string_lossy().replace('\\', "/");
    let Some(file_name) = file_path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let in_mini = norm == format!("hosts/mini/{file_name}")
        || norm.ends_with(&format!("/hosts/mini/{file_name}"));
    if !in_mini {
        return false;
    }
    let is_c_or_h = file_name.ends_with(".c") || file_name.ends_with(".h");
    is_c_or_h && (file_name.starts_with("wr_") || file_name.starts_with("wasm"))
}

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

    if is_mini_wasmrt_file(file_path) {
        let preproc_prefix_len = lines
            .iter()
            .take_while(|l| {
                let trimmed = l.trim();
                trimmed.starts_with("#include ")
                    || trimmed.starts_with("#define ")
                    || trimmed.starts_with("#undef ")
            })
            .count();
        let rest_lines = lines.get(preproc_prefix_len..).unwrap_or_default();
        let expected_lines: Vec<&str> = WASMRT_LICENSE_HEADER.lines().collect();
        if rest_lines.len() >= expected_lines.len()
            && rest_lines[..expected_lines.len()] == expected_lines[..]
        {
            check_spdx_in_lines(
                file_path,
                rest_lines,
                preproc_prefix_len,
                expected_lines.len(),
                allowed_licenses,
                violations,
            );
            let tail = &rest_lines[expected_lines.len()..];
            for (idx, line) in tail.iter().enumerate() {
                if line.contains("SPDX-License-Identifier")
                    || line.contains("Copyright 2026 Abdi Moalim")
                    || line.contains("This file is part of Collective Toolbox")
                {
                    violations.push(Violation {
                        file: file_path.to_path_buf(),
                        line: preproc_prefix_len + expected_lines.len() + idx + 1,
                        message: "Duplicate or additional license header found after WASMRT_LICENSE_HEADER".to_string(),
                    });
                    break;
                }
            }
            return Ok(());
        }
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: preproc_prefix_len + 1,
            message: "hosts/mini/ wr_* and wasm* files must have the exact verbatim WASMRT_LICENSE_HEADER".to_string(),
        });
        return Ok(());
    }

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

    // Pre-ANSI 1974 Research UNIX V5 `/bin/cc` only invokes the C preprocessor
    // when byte 0 of a `.c` source file is `'#'`, so `mini/*.c` files place
    // contiguous `#include` / `#define` / `#undef` lines directly above the
    // standard AGPL license header.
    let preproc_prefix_len = lines
        .iter()
        .take_while(|l| {
            let trimmed = l.trim();
            trimmed.starts_with("#include ")
                || trimmed.starts_with("#define ")
                || trimmed.starts_with("#undef ")
        })
        .count();
    if preproc_prefix_len > 0
        && let Some(after_preproc) = lines.get(preproc_prefix_len..)
        && let Ok(parsed_header) =
            parse_c_or_line_header(after_preproc, file_path, true)
    {
        check_spdx_in_lines(
            file_path,
            after_preproc,
            preproc_prefix_len,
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
pub(crate) fn is_css_charset_line(line: &str) -> bool {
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
pub(crate) fn is_html_preamble_line(line: &str) -> bool {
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

    lint_html_comment_header(
        file_path,
        &lines,
        idx,
        "HTML",
        allowed_licenses,
        violations,
    );

    Ok(())
}

/// Shared validator for a top-of-file `<!-- ... -->` license header block in
/// HTML or Markdown files.
fn lint_html_comment_header(
    file_path: &Path,
    lines: &[&str],
    idx: usize,
    file_kind: &str,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) {
    let Some(first_comment_line) = lines.get(idx) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!(
                "Missing `<!-- ... -->` AGPL license header at top of {file_kind} file"
            ),
        });
        return;
    };

    let Some(after_open) = first_comment_line.trim_start().strip_prefix("<!--")
    else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: idx.saturating_add(1),
            message: format!(
                "Missing `<!-- ... -->` AGPL license header at top of {file_kind} file"
            ),
        });
        return;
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
            message: format!(
                "Unclosed {file_kind} license comment (`<!--` without `-->`)"
            ),
        });
        return;
    }

    for (text, line_idx) in &inner_lines {
        if text.contains("--") {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: line_idx.saturating_add(1),
                message: format!(
                    "Invalid `--` inside {file_kind} license comment"
                ),
            });
            return;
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
                    "Missing or invalid AGPL license header in {file_kind} file: {msg}"
                ),
            });
        }
    }
}

/// Lint a single Markdown file for either an `HTML_AGPL_HEADER`-style
/// `<!-- ... -->` comment header (preferred for first-party-only files) or a
/// visible `MARKDOWN_AGPL_HEADER`-style backtick SPDX line plus fenced AGPL
/// copyright block (for files carrying third-party licenses/attribution).
pub fn lint_markdown_file(
    file_path: &Path,
    allowed_licenses: &BTreeSet<String>,
    violations: &mut Vec<Violation>,
) -> Result<()> {
    let content = fs::read_to_string(file_path)
        .with_context(|| format!("failed to read {}", file_path.display()))?;
    let normalized = normalize_newlines(&content);
    let trimmed_bom = normalized.trim_start_matches('\u{feff}');
    if trimmed_bom.trim_start().is_empty() {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    }

    let lines: Vec<&str> = trimmed_bom.lines().collect();
    let mut idx = 0usize;
    while lines.get(idx).is_some_and(|l| l.trim().is_empty()) {
        idx = idx.saturating_add(1);
    }

    let Some(first_line) = lines.get(idx) else {
        violations.push(Violation {
            file: file_path.to_path_buf(),
            line: 1,
            message: "File is empty".to_string(),
        });
        return Ok(());
    };

    let first_trimmed = first_line.trim();
    if first_trimmed.starts_with("<!--") {
        lint_html_comment_header(
            file_path,
            &lines,
            idx,
            "Markdown",
            allowed_licenses,
            violations,
        );
        return Ok(());
    }

    if first_trimmed.starts_with("`SPDX-License-Identifier:")
        && first_trimmed.ends_with('`')
    {
        let mut scan_idx = idx.saturating_add(1);
        while let Some(line) = lines.get(scan_idx) {
            let t = line.trim();
            if t.starts_with("`SPDX-License-Identifier") && t.ends_with('`') {
                scan_idx = scan_idx.saturating_add(1);
            } else {
                break;
            }
        }
        let spdx_end_line = scan_idx;

        while lines.get(scan_idx).is_some_and(|l| l.trim().is_empty()) {
            scan_idx = scan_idx.saturating_add(1);
        }

        let expected_fenced: Vec<&str> =
            MARKDOWN_AGPL_HEADER.lines().skip(1).collect();
        let remaining = lines.get(scan_idx..).unwrap_or_default();
        if !matches_line_block(remaining, &expected_fenced) {
            violations.push(Violation {
                file: file_path.to_path_buf(),
                line: scan_idx.saturating_add(1),
                message: "Missing or invalid fenced AGPL copyright block after Markdown SPDX header".to_string(),
            });
            return Ok(());
        }

        check_spdx_in_lines(
            file_path,
            &lines,
            0,
            spdx_end_line,
            allowed_licenses,
            violations,
        );
        return Ok(());
    }

    violations.push(Violation {
        file: file_path.to_path_buf(),
        line: idx.saturating_add(1),
        message: "Missing or invalid AGPL license header (`<!-- ... -->` or backtick SPDX + fenced block) at top of Markdown file".to_string(),
    });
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

        // 5. EM3: optional `@pin(...)` on line 2 before `@EM3Syntax(...)` on line 3
        let em3_pinned = temp_dir.join("speakable.em3");
        fs::write(
            &em3_pinned,
            format!(
                "#!/usr/bin/env ctoolbox\n@pin(@l8590018002@)\n@EM3Syntax(Speakable 3.0)\n{DEFAULT_AGPL_HEADER}\n\nreturns void stop\n"
            ),
        )
        .unwrap();
        v.clear();
        lint_em3_file(&em3_pinned, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "pinned EM3 file should pass: {v:?}");

        let em3_empty_pin = temp_dir.join("empty_pin.em3");
        fs::write(
            &em3_empty_pin,
            format!(
                "#!/usr/bin/env ctoolbox\n@pin( )\n@EM3Syntax(Speakable 3.0)\n{DEFAULT_AGPL_HEADER}\n"
            ),
        )
        .unwrap();
        v.clear();
        lint_em3_file(&em3_empty_pin, &allowed, &mut v).unwrap();
        assert_eq!(v.len(), 1, "empty @pin() must fail: {v:?}");

        // 6. Markdown: HTML_AGPL_HEADER, MARKDOWN_AGPL_HEADER, compound/derived backtick SPDX,
        //    exclusions, and --add-headers behavior.
        let md_html = temp_dir.join("README.md");
        fs::write(&md_html, format!("{HTML_AGPL_HEADER}\n\n# Readme\n"))
            .unwrap();
        v.clear();
        lint_markdown_file(&md_html, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "HTML-comment Markdown header should pass: {v:?}");

        let md_visible = temp_dir.join("visible.md");
        fs::write(&md_visible, format!("{MARKDOWN_AGPL_HEADER}\n\n# Spec\n"))
            .unwrap();
        v.clear();
        lint_markdown_file(&md_visible, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "MARKDOWN_AGPL_HEADER should pass: {v:?}");

        let fenced_block: String = MARKDOWN_AGPL_HEADER
            .lines()
            .skip(1)
            .collect::<Vec<&str>>()
            .join("\n");
        let md_compound = temp_dir.join("verify.md");
        fs::write(
            &md_compound,
            format!(
                "`SPDX-License-Identifier: AGPL-3.0-or-later AND MIT`\n{fenced_block}\n\n# Verify\n"
            ),
        )
        .unwrap();
        v.clear();
        lint_markdown_file(&md_compound, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "compound backtick SPDX Markdown should pass: {v:?}");

        v.clear();
        lint_markdown_file(&md_compound, &agpl_only_allowed, &mut v).unwrap();
        assert!(
            v.iter().any(|err| err.line == 1 && err.message.contains("`MIT`")),
            "unlisted MIT in compound Markdown SPDX must fail: {v:?}"
        );

        let md_bad_fenced = temp_dir.join("bad_fenced.md");
        fs::write(
            &md_bad_fenced,
            "`SPDX-License-Identifier: AGPL-3.0-or-later`\n\n# Missing block\n",
        )
        .unwrap();
        v.clear();
        lint_markdown_file(&md_bad_fenced, &allowed, &mut v).unwrap();
        assert_eq!(v.len(), 1, "missing fenced block must fail: {v:?}");

        // Exclusions and --add-headers
        let md_add_dir = temp_dir.join("md_add");
        fs::create_dir_all(md_add_dir.join(".advisory-db")).unwrap();
        fs::create_dir_all(md_add_dir.join("packaging/homebrew-tap")).unwrap();
        fs::create_dir_all(md_add_dir.join("assets/resources/fonts")).unwrap();
        fs::create_dir_all(md_add_dir.join("src/formats/dceutils/docs/converted"))
            .unwrap();
        fs::write(md_add_dir.join("AGENTS.md"), "# Agents\n").unwrap();
        fs::write(md_add_dir.join("TRADEMARKS.md"), "# Trademarks\n").unwrap();
        fs::write(md_add_dir.join("LICENSE.md"), "# License\n").unwrap();
        fs::write(md_add_dir.join(".advisory-db/adv.md"), "# Adv\n").unwrap();
        fs::write(
            md_add_dir.join("packaging/homebrew-tap/README.md"),
            "# Tap\n",
        )
        .unwrap();
        fs::write(
            md_add_dir.join("assets/resources/fonts/LICENSE.md"),
            "# Font\n",
        )
        .unwrap();
        let converted_md =
            md_add_dir.join("src/formats/dceutils/docs/converted/old.md");
        fs::write(&converted_md, "# Converted\n").unwrap();
        let third_party_md = md_add_dir.join("third_party.md");
        let third_party_src =
            "// SPDX-License-Identifier for parts derived from gzip: GPL-3.0-or-later\n\n# Spec\n";
        fs::write(&third_party_md, third_party_src).unwrap();

        let DiscoveredFiles { md_files, .. } = find_files(&md_add_dir).unwrap();
        assert_eq!(
            md_files.len(),
            2,
            "only converted/old.md and third_party.md should be discovered: {md_files:?}"
        );

        let (md_mod, md_skip, md_valid) =
            add_markdown_headers(&md_files, &md_add_dir, &allowed).unwrap();
        assert_eq!((md_mod, md_skip, md_valid), (1, 1, 0));
        assert_eq!(
            fs::read_to_string(&third_party_md).unwrap(),
            third_party_src
        );
        let converted_after = fs::read_to_string(&converted_md).unwrap();
        assert!(converted_after.starts_with(HTML_AGPL_HEADER));
        v.clear();
        lint_markdown_file(&converted_md, &allowed, &mut v).unwrap();
        assert!(v.is_empty(), "auto-populated Markdown must pass: {v:?}");

        fs::remove_dir_all(&temp_dir).ok();
    }
}
