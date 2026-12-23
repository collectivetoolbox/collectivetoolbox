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

//! Lint tool to check and enforce the standard repository test boilerplate on
//! test modules (`mod tests` / `#[cfg(test)]`).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::standard_boilerplate::{
    REQUIRED_LINTS, get_standard_boilerplate,
    get_standard_repository_test_allows,
};

#[derive(Debug, Clone)]
pub struct BoilerplateViolation {
    pub file: PathBuf,
    pub line: usize,
    pub message: String,
    pub replace_start_line: usize,
    pub replace_end_line: usize,
    pub needs_cfg_test: bool,
    pub mod_line: usize,
}

/// Canonical identifiers matched by [`TestModuleVisitor`] and [`may_have_findings`].
const TESTS_MOD_IDENT: &str = "tests";
const CFG_ATTR_IDENT: &str = "cfg";
const TEST_CFG_TOKEN: &str = "test";

/// Fast conservative precheck derived from [`TESTS_MOD_IDENT`], [`CFG_ATTR_IDENT`],
/// and [`TEST_CFG_TOKEN`], used only to skip `syn::parse_file` on `.generated.rs` files.
#[must_use]
pub fn may_have_findings(content: &str) -> bool {
    content.contains(TESTS_MOD_IDENT)
        || (content.contains(CFG_ATTR_IDENT) && content.contains(TEST_CFG_TOKEN))
}

pub struct TestModuleVisitor<'a> {
    pub file_path: &'a Path,
    pub violations: Vec<BoilerplateViolation>,
}

impl<'ast> Visit<'ast> for TestModuleVisitor<'_> {
    fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
        let is_tests_ident = item_mod.ident == TESTS_MOD_IDENT;
        let has_cfg_test = item_mod.attrs.iter().any(|attr| {
            if attr.path().is_ident(CFG_ATTR_IDENT)
                && let syn::Meta::List(ref list) = attr.meta
            {
                let s = list.tokens.to_string();
                if is_tests_ident {
                    return s.contains(TEST_CFG_TOKEN);
                }
                return s.trim() == TEST_CFG_TOKEN;
            }
            false
        });

        if is_tests_ident || has_cfg_test {
            self.check_test_mod(item_mod, has_cfg_test);
        }

        syn::visit::visit_item_mod(self, item_mod);
    }
}

impl TestModuleVisitor<'_> {
    fn check_test_mod(&mut self, item_mod: &syn::ItemMod, has_cfg_test: bool) {
        let mod_line = item_mod.ident.span().start().line;

        let mut cfg_span: Option<(usize, usize)> = None;
        let mut boilerplate_attr_span: Option<(usize, usize)> = None;
        let mut found_boilerplate_allow = false;
        let mut is_expect = false;
        let mut missing_lints = Vec::new();

        for attr in &item_mod.attrs {
            if attr.path().is_ident("cfg")
                && let syn::Meta::List(ref list) = attr.meta
            {
                let s = list.tokens.to_string();
                if (item_mod.ident == "tests" && s.contains("test"))
                    || s.trim() == "test"
                {
                    cfg_span = Some((
                        attr.span().start().line,
                        attr.span().end().line,
                    ));
                }
            } else if attr.path().is_ident("allow")
                || attr.path().is_ident("expect")
            {
                let attr_tokens = attr.to_token_stream().to_string();
                if attr_tokens.contains("Standard repository test boilerplate")
                    || attr_tokens.contains("test boilerplate")
                    || attr_tokens.contains("tests are allowed")
                {
                    boilerplate_attr_span = Some((
                        attr.span().start().line,
                        attr.span().end().line,
                    ));
                    if attr.path().is_ident("allow") {
                        found_boilerplate_allow = true;
                        let normalized_attr = attr_tokens.replace(' ', "");
                        for required in &REQUIRED_LINTS {
                            let normalized_req = required.replace(' ', "");
                            if !normalized_attr.contains(&normalized_req) {
                                missing_lints.push(*required);
                            }
                        }
                    } else {
                        is_expect = true;
                    }
                }
            }
        }

        let (replace_start, replace_end, needs_cfg) =
            match (cfg_span, boilerplate_attr_span) {
                (Some(_), Some(b_span)) => (b_span.0, b_span.1, false),
                (Some(c_span), None) => {
                    (c_span.1.saturating_add(1), c_span.1, false)
                }
                (None, Some(b_span)) => (b_span.0, b_span.1, true),
                (None, None) => (mod_line, mod_line.saturating_sub(1), true),
            };

        if !has_cfg_test {
            self.violations.push(BoilerplateViolation {
                file: self.file_path.to_path_buf(),
                line: mod_line,
                message: "Test module is missing `#[cfg(test)]` attribute"
                    .to_string(),
                replace_start_line: replace_start,
                replace_end_line: replace_end,
                needs_cfg_test: true,
                mod_line,
            });
            return;
        }

        if is_expect {
            self.violations.push(BoilerplateViolation {
                file: self.file_path.to_path_buf(),
                line: boilerplate_attr_span.map_or(mod_line, |s| s.0),
                message: "Test boilerplate uses `#[expect(...)]` instead of `#[allow(...)]`".to_string(),
                replace_start_line: replace_start,
                replace_end_line: replace_end,
                needs_cfg_test: needs_cfg,
                mod_line,
            });
            return;
        }

        if !found_boilerplate_allow {
            self.violations.push(BoilerplateViolation {
                file: self.file_path.to_path_buf(),
                line: mod_line,
                message: "Test module is missing standard repository test boilerplate `#[allow(..., reason = \"Standard repository test boilerplate\")]`".to_string(),
                replace_start_line: replace_start,
                replace_end_line: replace_end,
                needs_cfg_test: needs_cfg,
                mod_line,
            });
        } else if !missing_lints.is_empty() {
            self.violations.push(BoilerplateViolation {
                file: self.file_path.to_path_buf(),
                line: boilerplate_attr_span.map_or(mod_line, |s| s.0),
                message: format!(
                    "Test boilerplate is missing required lints: {}",
                    missing_lints.join(", ")
                ),
                replace_start_line: replace_start,
                replace_end_line: replace_end,
                needs_cfg_test: needs_cfg,
                mod_line,
            });
        }
    }
}

pub fn check_file_ast(
    file_path: &Path,
    syntax_tree: &syn::File,
) -> Vec<BoilerplateViolation> {
    let mut visitor = TestModuleVisitor {
        file_path,
        violations: Vec::new(),
    };
    visitor.visit_file(syntax_tree);
    visitor.violations
}

pub fn fix_file(
    file_path: &Path,
    violations: &[BoilerplateViolation],
) -> Result<bool> {
    if violations.is_empty() {
        return Ok(false);
    }

    let content = fs::read_to_string(file_path)?;
    let lines: Vec<&str> = content.lines().collect();

    let mut sorted_violations: Vec<&BoilerplateViolation> =
        violations.iter().collect();
    sorted_violations.sort_by(|a, b| b.mod_line.cmp(&a.mod_line));

    let mut new_lines: Vec<String> =
        lines.into_iter().map(String::from).collect();

    let std_boilerplate = get_standard_boilerplate();
    let std_allow = get_standard_repository_test_allows();

    for v in sorted_violations {
        let mod_idx = v.mod_line.saturating_sub(1);
        let start_idx = v.replace_start_line.saturating_sub(1);
        let end_idx = v.replace_end_line.saturating_sub(1);

        let mod_line_str = new_lines.get(mod_idx).cloned().unwrap_or_default();
        let indent: String = mod_line_str
            .chars()
            .take_while(|c| c.is_whitespace())
            .collect();

        let boilerplate_template = if v.needs_cfg_test {
            &std_boilerplate
        } else {
            &std_allow
        };

        let replacement_lines: Vec<String> = boilerplate_template
            .lines()
            .map(|l| format!("{indent}{l}"))
            .collect();

        if start_idx <= end_idx && end_idx < new_lines.len() {
            new_lines.splice(start_idx..=end_idx, replacement_lines);
        } else if start_idx <= new_lines.len() {
            new_lines.splice(start_idx..start_idx, replacement_lines);
        } else if mod_idx < new_lines.len() {
            new_lines.splice(mod_idx..mod_idx, replacement_lines);
        }
    }

    let mut result = new_lines.join("\n");
    if content.ends_with('\n') {
        result.push('\n');
    }

    fs::write(file_path, result)?;
    Ok(true)
}

pub fn find_rs_files(dir: &Path, rs_files: &mut Vec<PathBuf>) -> Result<()> {
    find_rs_files_internal(dir, dir, rs_files)
}

fn find_rs_files_internal(
    root: &Path,
    dir: &Path,
    rs_files: &mut Vec<PathBuf>,
) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            let rel_path = path.strip_prefix(root).unwrap_or(&path);
            let rel_str = rel_path.to_string_lossy().replace('\\', "/");
            if rel_str == "vendor"
                || rel_str == "target"
                || rel_str == ".git"
                || rel_str == "built"
            {
                continue;
            }
            find_rs_files_internal(root, &path, rs_files)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            rs_files.push(path);
        }
    }
    Ok(())
}

/// Runs test boilerplate verification.
pub fn run(workspace_root: &Path, do_fix: bool) -> Result<()> {
    let src_dir = workspace_root.join("hosts/main/src");
    if !src_dir.is_dir() {
        bail!("src directory not found at {}", src_dir.display());
    }

    let mut rs_files = Vec::new();
    find_rs_files(&src_dir, &mut rs_files)?;

    let mut total_violations: usize = 0;
    let mut files_with_violations: usize = 0;
    let mut fixed_files: usize = 0;

    for file_path in &rs_files {
        let content = fs::read_to_string(file_path).with_context(|| {
            format!("failed to read {}", file_path.display())
        })?;

        if !may_have_findings(&content) {
            continue;
        }

        let Ok(syntax_tree) = syn::parse_file(&content) else {
            continue;
        };

        let violations = check_file_ast(file_path, &syntax_tree);

        if !violations.is_empty() {
            files_with_violations = files_with_violations.saturating_add(1);
            total_violations =
                total_violations.saturating_add(violations.len());

            if do_fix {
                if fix_file(file_path, &violations)? {
                    fixed_files = fixed_files.saturating_add(1);
                }
            } else {
                for v in &violations {
                    let relative =
                        v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
                    eprintln!(
                        "{}:{}: {}",
                        relative.display(),
                        v.line,
                        v.message
                    );
                }
            }
        }
    }

    if do_fix {
        println!(
            "Normalized test boilerplate across {fixed_files} files ({total_violations} violations fixed)."
        );
        return Ok(());
    }

    if total_violations == 0 {
        println!(
            "Test boilerplate lint passed (checked {} Rust files in src/).",
            rs_files.len()
        );
        Ok(())
    } else {
        bail!(
            "Found {total_violations} test boilerplate violations across {files_with_violations} files. Run `./scripts/lint-test-boilerplate --fix` to fix them automatically."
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

    #[test]
    fn test_may_have_findings_covers_tests_mod_and_spaced_cfg_test() {
        let snippets = [
            "mod tests { #[test] fn t() {} }",
            "#[cfg( test )] mod custom_suite { #[test] fn t() {} }",
        ];
        for snippet in snippets {
            let syntax = syn::parse_file(snippet).expect("valid snippet");
            let v = check_file_ast(Path::new("src/example.rs"), &syntax);
            assert!(!v.is_empty(), "expected violation on: {snippet}");
            assert!(
                may_have_findings(snippet),
                "may_have_findings missed: {snippet}"
            );
        }
        assert!(!may_have_findings("pub const TABLE: &[u32] = &[1, 2];"));
    }
}
