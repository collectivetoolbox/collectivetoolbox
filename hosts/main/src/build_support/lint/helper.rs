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

//! Lint tool to check:
//! - Unsafe filesystem writes in tests without temporary directories.
//! - Inclusion of all workspace crates under `src/` in the root `Cargo.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::workspace_crates;

#[derive(Debug, Clone)]
pub struct TempdirViolation {
    pub file: PathBuf,
    pub line: usize,
    pub fn_name: String,
    pub write_op: String,
}

pub struct TestFnVisitor {
    pub file_path: PathBuf,
    pub file_content: String,
    pub violations: Vec<TempdirViolation>,
}

impl<'ast> Visit<'ast> for TestFnVisitor {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if is_test_fn(node) {
            let start = node.block.span().start();
            let end = node.block.span().end();
            let lines: Vec<&str> = self.file_content.lines().collect();
            if start.line > 0
                && end.line <= lines.len()
                && start.line <= end.line
            {
                let Some(fn_lines) =
                    lines.get(start.line.saturating_sub(1)..end.line)
                else {
                    return;
                };
                let fn_text = fn_lines.join("\n");

                // Check for bypass comment
                if fn_text.contains("bypass-tempdir-lint") {
                    return;
                }

                // Check if tempdir is created/referenced in the function text
                let has_tempdir = fn_text.contains("tempdir")
                    || fn_text.contains("tempfile")
                    || fn_text.contains("temp_dir")
                    || fn_text.contains("TempDir")
                    || fn_text.contains("try_get_test_storage_dir");

                if !has_tempdir {
                    let mut check = WriteCheckVisitor {
                        has_write: false,
                        write_op: String::new(),
                    };
                    check.visit_block(&node.block);

                    if check.has_write {
                        self.violations.push(TempdirViolation {
                            file: self.file_path.clone(),
                            line: node.sig.ident.span().start().line,
                            fn_name: node.sig.ident.to_string(),
                            write_op: check.write_op,
                        });
                    }
                }
            }
        }
        syn::visit::visit_item_fn(self, node);
    }
}

struct WriteCheckVisitor {
    has_write: bool,
    write_op: String,
}

impl<'ast> Visit<'ast> for WriteCheckVisitor {
    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(expr_path) = &*node.func {
            let path_str =
                quote::quote!(#expr_path).to_string().replace(' ', "");
            match path_str.as_str() {
                "std::fs::write"
                | "fs::write"
                | "tokio::fs::write"
                | "tokio::fs::write_all"
                | "std::fs::File::create"
                | "fs::File::create"
                | "File::create"
                | "tokio::fs::File::create"
                | "std::fs::File::create_new"
                | "fs::File::create_new"
                | "File::create_new"
                | "tokio::fs::File::create_new"
                | "std::fs::create_dir"
                | "fs::create_dir"
                | "tokio::fs::create_dir"
                | "std::fs::create_dir_all"
                | "fs::create_dir_all"
                | "tokio::fs::create_dir_all"
                | "std::fs::copy"
                | "fs::copy"
                | "tokio::fs::copy"
                | "std::fs::rename"
                | "fs::rename"
                | "tokio::fs::rename"
                | "std::fs::OpenOptions::new"
                | "fs::OpenOptions::new"
                | "OpenOptions::new"
                | "tokio::fs::OpenOptions::new"
                | "std::fs::File::options"
                | "fs::File::options"
                | "File::options"
                | "tokio::fs::File::options" => {
                    self.has_write = true;
                    self.write_op = path_str;
                    return;
                }
                _ => {}
            }
        }
        syn::visit::visit_expr_call(self, node);
    }
}

/// Canonical test attribute identifiers recognized by [`is_test_fn`] and
/// [`may_have_findings`]. Keep this single slice as the sole source of truth.
const TEST_ATTR_NAMES: &[&str] = &["ctb_test", "test"];

/// Fast conservative precheck derived from [`TEST_ATTR_NAMES`], used only to
/// skip `syn::parse_file` on large `.generated.rs` files that contain no tests.
#[must_use]
pub fn may_have_findings(content: &str) -> bool {
    TEST_ATTR_NAMES.iter().any(|attr| content.contains(attr))
}

pub fn is_test_fn(item: &syn::ItemFn) -> bool {
    item.attrs.iter().any(|attr| {
        let segments = &attr.path().segments;
        if let Some(last_segment) = segments.last() {
            let last_segment_str = last_segment.ident.to_string();
            TEST_ATTR_NAMES.contains(&last_segment_str.as_str())
        } else {
            false
        }
    })
}

/// Checks an individual parsed AST for tempdir violations in test functions.
///
/// ```rust
/// use ctb_build_support::lint::helper::check_file_ast;
/// use std::path::Path;
///
/// let isolated = r#"
/// #[crate::ctb_test]
/// fn isolated_write() {
///     let directory = crate::testing::try_get_test_storage_dir().unwrap();
///     std::fs::write(directory.join("output"), b"value").unwrap();
/// }
/// "#;
/// let syntax = syn::parse_file(isolated)?;
/// let violations = check_file_ast(Path::new("fixture.rs"), isolated, &syntax);
/// assert!(violations.is_empty());
///
/// let unisolated = r#"
/// #[crate::ctb_test]
/// fn unisolated_write() {
///     std::fs::write("output", b"value").unwrap();
/// }
/// "#;
/// let syntax = syn::parse_file(unisolated)?;
/// let violations = check_file_ast(Path::new("fixture.rs"), unisolated, &syntax);
/// assert_eq!(violations.len(), 1);
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn check_file_ast(
    file_path: &Path,
    file_content: &str,
    syntax: &syn::File,
) -> Vec<TempdirViolation> {
    let mut visitor = TestFnVisitor {
        file_path: file_path.to_path_buf(),
        file_content: file_content.to_string(),
        violations: Vec::new(),
    };
    visitor.visit_file(syntax);
    visitor.violations
}

pub fn find_rs_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    find_rs_files_internal(dir, dir, files)
}

fn find_rs_files_internal(
    root: &Path,
    dir: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let rel_path = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel_path.to_string_lossy().replace('\\', "/");
            if rel_str == "target"
                || rel_str == "vendor"
                || rel_str == ".git"
                || rel_str == "old"
                || rel_str == "built"
            {
                continue;
            }
            find_rs_files_internal(root, &path, files)?;
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            files.push(path);
        }
    }
    Ok(())
}

/// Runs helper checks (workspace crates and tempdir write check in tests).
pub fn run(workspace_root: &Path) -> Result<()> {
    let mut rs_files = Vec::new();
    find_rs_files(workspace_root, &mut rs_files)?;

    let mut violations = Vec::new();

    for file_path in rs_files {
        let file_content =
            fs::read_to_string(&file_path).with_context(|| {
                format!("failed to read {}", file_path.display())
            })?;

        let syntax = match syn::parse_file(&file_content) {
            Ok(s) => s,
            Err(e) => {
                bail!("failed to parse {}: {}", file_path.display(), e);
            }
        };

        violations.extend(check_file_ast(&file_path, &file_content, &syntax));
    }

    let ws_violations =
        workspace_crates::check_workspace_crates(workspace_root)?;
    let mut has_failure = false;

    if ws_violations.is_empty() {
        println!("workspace crates lint passed");
    } else {
        has_failure = true;
        eprintln!(
            "workspace crates lint failed: found {} crate(s) in src/ not registered in root Cargo.toml:",
            ws_violations.len()
        );
        for v in &ws_violations {
            eprintln!(
                "  {}: package `{}` is missing from root Cargo.toml",
                v.relative_path.display(),
                v.package_name
            );
        }
        eprintln!(
            "Please register them as dependencies in root Cargo.toml, or add them to [workspace.exclude]."
        );
    }

    if violations.is_empty() {
        println!("tempdir lint passed");
    } else {
        has_failure = true;
        eprintln!(
            "tempdir lint failed: found write operations in tests without creating a tempdir first."
        );
        eprintln!(
            "If this is intentional, add a `//bypass-tempdir-lint` comment inside the test function block."
        );
        for v in &violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!(
                "  {}:{}: function `{}` called `{}` without tempdir",
                relative.display(),
                v.line,
                v.fn_name,
                v.write_op
            );
        }
    }

    if has_failure {
        bail!("lint-helper reported violations");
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
    fn test_may_have_findings_matches_all_test_attr_names() {
        for attr in TEST_ATTR_NAMES {
            let snippet = format!(
                "#[{attr}]\nfn writes() {{ std::fs::write(\"a\", b\"b\").unwrap(); }}\n"
            );
            let syntax = syn::parse_file(&snippet).expect("valid snippet");
            let v = check_file_ast(Path::new("fixture.rs"), &snippet, &syntax);
            assert_eq!(v.len(), 1);
            assert!(may_have_findings(&snippet));
        }
        assert!(!may_have_findings("pub const BYTES: &[u8] = &[0, 1];"));
    }
}
