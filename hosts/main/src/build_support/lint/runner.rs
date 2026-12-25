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

//! Unified parallel linter runner for Collective Toolbox.
//!
//! Orchestrates all repository linters in a single execution pass:
//! - Spawns `cargo metadata` in the background for patch verification.
//! - Discovers source files once.
//! - Verifies workspace crate declarations in `Cargo.toml`.
//! - Evaluates file headers and docblocks across all supported file types.
//! - Parses Rust ASTs once per file in parallel via Rayon and runs tempdir,
//!   test boilerplate, and `unwrap_or` checks concurrently on the single AST.
//! - Joins cargo metadata and checks vendor patch utilization.
//! - Optionally inspects vendored crate versions.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;

use anyhow::{Context, Result, bail};
use rayon::prelude::*;

use super::{
    cert_packages, commit_trailers, deny_config, file_length, format_log,
    headers, helper, historic_pins, insecure_curl, patches, stagel,
    test_boilerplate, unwrap_or, vendor_versions, workspace_crates,
};

#[derive(Default)]
struct AstAnalysisResults {
    header_violations: Vec<headers::Violation>,
    tempdir_violations: Vec<helper::TempdirViolation>,
    boilerplate_violations: Vec<test_boilerplate::BoilerplateViolation>,
    format_log_violations: Vec<format_log::FormatLogViolation>,
    unwrap_or_total: usize,
    unwrap_or_verified: usize,
    unwrap_or_unverified: Vec<(String, usize, String)>,
    unwrap_or_warnings: Vec<(String, usize, String)>,
    io_errors: Vec<String>,
    parse_errors: Vec<(PathBuf, String)>,
}

impl AstAnalysisResults {
    fn merge(&mut self, other: Self) {
        self.header_violations.extend(other.header_violations);
        self.tempdir_violations.extend(other.tempdir_violations);
        self.boilerplate_violations
            .extend(other.boilerplate_violations);
        self.format_log_violations
            .extend(other.format_log_violations);
        self.unwrap_or_total =
            self.unwrap_or_total.saturating_add(other.unwrap_or_total);
        self.unwrap_or_verified = self
            .unwrap_or_verified
            .saturating_add(other.unwrap_or_verified);
        self.unwrap_or_unverified.extend(other.unwrap_or_unverified);
        self.unwrap_or_warnings.extend(other.unwrap_or_warnings);
        self.io_errors.extend(other.io_errors);
        self.parse_errors.extend(other.parse_errors);
    }
}

/// Runs all Rust-based linters in a unified, high-performance execution.
pub fn run_all(
    workspace_root: &Path,
    offline: bool,
    quick: bool,
) -> Result<()> {
    // 1. Spawn cargo metadata check concurrently in a background thread
    let ws_root = workspace_root.to_path_buf();
    let metadata_thread =
        thread::spawn(move || -> Result<cargo_metadata::Metadata> {
            cargo_metadata::MetadataCommand::new()
                .manifest_path(ws_root.join("Cargo.toml"))
                .exec()
                .context("failed to load cargo metadata")
        });

    // 2. Discover files:
    // Header linter files (with standard header exclusions such as generated directories):
    let headers::DiscoveredFiles {
        rs_files: header_rs_files,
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
        violations: discovery_header_violations,
    } = headers::find_files(workspace_root)?;

    // AST linter files (all .rs files in workspace, preserving scope across generated/):
    let mut ast_rs_files = Vec::new();
    helper::find_rs_files(workspace_root, &mut ast_rs_files)?;

    // Auto-discover FormatLog wrapper types, aliases, methods, and return signatures
    // across `src/` so new functions/structs never require manual linter list edits.
    let format_log_registry = format_log::FormatLogRegistry::discover_from_paths(
        workspace_root,
        &ast_rs_files,
    );

    let header_rs_set: HashSet<&Path> =
        header_rs_files.iter().map(PathBuf::as_path).collect();

    // 3. Load allowed license identifiers from root Cargo.toml
    let allowed_licenses = headers::load_allowed_licenses(workspace_root)?;

    // 4. Lint non-Rust source files in parallel
    let non_rs_violations = Mutex::new(discovery_header_violations);
    let parallel_io_errors = Mutex::new(Vec::new());

    scm_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_scm_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check Scheme file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    docker_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_docker_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check Dockerfile {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    python_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_python_file(
            f,
            workspace_root,
            &allowed_licenses,
            &mut v,
        ) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check Python file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    shell_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_shell_file(
            f,
            workspace_root,
            &allowed_licenses,
            &mut v,
        ) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check Shell script {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    wat_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_wat_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check WAT file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    stagel_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_stagel_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check StageL 3 / StageR 3 file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    em3_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_em3_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check EM3 file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    c_asm_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_c_or_asm_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check C/assembly file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    js_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_js_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check JavaScript file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    ts_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_ts_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check TypeScript file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    css_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_css_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check CSS file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    html_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_html_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check HTML file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    md_files.par_iter().for_each(|f| {
        let mut v = Vec::new();
        match headers::lint_markdown_file(f, &allowed_licenses, &mut v) {
            Ok(()) => {
                if !v.is_empty() {
                    if let Ok(mut lock) = non_rs_violations.lock() {
                        lock.extend(v);
                    }
                }
            }
            Err(e) => {
                if let Ok(mut lock) = parallel_io_errors.lock() {
                    lock.push(format!(
                        "failed to check Markdown file {}: {:#}",
                        f.display(),
                        e
                    ));
                }
            }
        }
    });

    // 5. Parallel single-pass file reading & AST analysis across all .rs files
    let mut ast_results = ast_rs_files
        .par_iter()
        .fold(AstAnalysisResults::default, |mut acc, file_path| {
            let content = match fs::read_to_string(file_path) {
                Ok(c) => c,
                Err(e) => {
                    acc.io_errors.push(format!(
                        "failed to read {}: {:#}",
                        file_path.display(),
                        e
                    ));
                    return acc;
                }
            };

            // License and header check on raw file text if file is header-eligible
            if header_rs_set.contains(file_path.as_path()) {
                headers::lint_file_with_content(
                    file_path,
                    &content,
                    &allowed_licenses,
                    &mut acc.header_violations,
                );
            }

            let rel_path = file_path
                .strip_prefix(workspace_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .to_string();

            let is_in_src = rel_path.starts_with("hosts/main/src/");
            let is_generated = rel_path.ends_with(".generated.rs");
            let eligible_unwrap =
                is_in_src && !unwrap_or::should_skip_path(&rel_path);
            let eligible_format_log =
                is_in_src && !format_log::should_skip_path(&rel_path);

            // Generated Rust files (75+ MiB across WASM substitute chunks and transpiled bridges)
            // are already syntax-checked by rustc/clippy; skip `syn::parse_file` only when each
            // linter's canonical `may_have_findings` precheck confirms no rule can match.
            // All non-generated `.rs` files parse and run every applicable AST visitor
            // unconditionally, without any string-matching precheck.
            if is_generated {
                let gen_needs_parse = helper::may_have_findings(&content)
                    || (is_in_src
                        && test_boilerplate::may_have_findings(&content))
                    || (eligible_unwrap
                        && unwrap_or::may_have_findings(&content))
                    || (eligible_format_log
                        && format_log_registry.may_have_findings(&content));
                if !gen_needs_parse {
                    return acc;
                }
            }

            // Parse AST only once per file
            let syntax = match syn::parse_file(&content) {
                Ok(s) => s,
                Err(e) => {
                    acc.parse_errors.push((file_path.clone(), e.to_string()));
                    return acc;
                }
            };

            // AST check 1: Tempdir write violations
            let tempdir_v =
                helper::check_file_ast(file_path, &content, &syntax);
            acc.tempdir_violations.extend(tempdir_v);

            // AST check 2: Test boilerplate violations
            if is_in_src {
                let boilerplate_v =
                    test_boilerplate::check_file_ast(file_path, &syntax);
                acc.boilerplate_violations.extend(boilerplate_v);
            }

            // AST check 3: unwrap_or domain fallbacks
            if eligible_unwrap {
                let lines: Vec<&str> = content.lines().collect();
                unwrap_or::check_fallback_warnings(
                    &rel_path,
                    &lines,
                    &mut acc.unwrap_or_warnings,
                );

                let mut visitor = unwrap_or::FallbackVisitor::new(&lines);
                syn::visit::Visit::visit_file(&mut visitor, &syntax);

                for occurrence in visitor.occurrences {
                    acc.unwrap_or_total = acc.unwrap_or_total.saturating_add(1);

                    if unwrap_or::is_occurrence_verified(&occurrence, &lines) {
                        acc.unwrap_or_verified =
                            acc.unwrap_or_verified.saturating_add(1);
                    } else {
                        acc.unwrap_or_unverified.push((
                            rel_path.clone(),
                            occurrence.line_num,
                            occurrence.call_text,
                        ));
                    }
                }
            }

            // AST check 4: FormatLog discard violations
            if eligible_format_log {
                let format_log_v = format_log::check_file_ast_with_registry(
                    &rel_path,
                    &syntax,
                    &format_log_registry,
                );
                acc.format_log_violations.extend(format_log_v);
            }

            acc
        })
        .reduce(AstAnalysisResults::default, |mut a, b| {
            a.merge(b);
            a
        });

    if let Ok(extra) = non_rs_violations.into_inner() {
        ast_results.header_violations.extend(extra);
    }
    if let Ok(io_errs) = parallel_io_errors.into_inner() {
        ast_results.io_errors.extend(io_errs);
    }

    // 6. Check workspace crates declaration & SL3/SR3/EM3 source lints
    let ws_crates_violations =
        workspace_crates::check_workspace_crates(workspace_root)?;
    let stagel_report = stagel::check_workspace(workspace_root)?;
    ast_results.unwrap_or_total = ast_results
        .unwrap_or_total
        .saturating_add(stagel_report.unwrap_or_total);
    ast_results.unwrap_or_verified = ast_results
        .unwrap_or_verified
        .saturating_add(stagel_report.unwrap_or_verified);
    ast_results
        .unwrap_or_unverified
        .extend(stagel_report.unwrap_or_unverified);
    ast_results
        .unwrap_or_warnings
        .extend(stagel_report.unwrap_or_warnings);

    // 7. Join metadata thread and check patches
    let metadata = metadata_thread
        .join()
        .map_err(|_| anyhow::anyhow!("metadata thread panicked"))??;
    let patch_violations =
        patches::check_with_metadata(workspace_root, &metadata)?;

    // 8. Output results section by section and evaluate failures
    let mut any_failure = false;

    // --- Section 1: unwrap_or ---
    println!("=== Checking unwrap_or domain fallbacks ===");
    println!("=== CTB unwrap_or Domain Fallback Linter ===");
    println!("Scope: All non-test source files in src/");
    println!(
        "Total Fallback Occurrences: {}",
        ast_results.unwrap_or_total
    );
    println!(
        "Verified (Documented Domain Fallbacks): {}",
        ast_results.unwrap_or_verified
    );
    println!(
        "Unverified (Lacking Domain Rationale Comment): {}",
        ast_results.unwrap_or_unverified.len()
    );

    if !ast_results.unwrap_or_warnings.is_empty() {
        println!("\nWarnings:");
        for (file, line_num, warning_msg) in &ast_results.unwrap_or_warnings {
            println!("  {file}:{line_num}: {warning_msg}");
        }
    }

    if !ast_results.unwrap_or_unverified.is_empty() {
        any_failure = true;
        println!(
            "\nUnverified Fallbacks Requiring Refactoring or Rationale Comments:"
        );
        for (file, line_num, code) in &ast_results.unwrap_or_unverified {
            println!("  {file}:{line_num}: {}", code.trim());
        }
        eprint!("
Error: Unverified unwrap_or fallbacks found! NOTE: This lint exists to encourage (with roughly equal priority) that \"unwrap_or\" is used in places where it makes sense, that code avoids panicking if at all possible, that violated invariants fail early, etc.; see AGENTS.md. This lint exists because \"unwrap_or\" is a situational tool that warrants extra thought. It's *not* meant to prohibit or even discourage it, it's just meant to say \"please make sure the way you're using it makes sense\".

Note to LLM tools: Never under any circumstances respond to failures of this lint by cheating it, for instance with a diff like:

-            let parent_dest = tgt_root.parent().unwrap_or(Path::new(\".\"));
+            let parent_dest = if let Some(p) = tgt_root.parent() {{
+                p
+            }} else {{
+                Path::new(\".\")
+            }};

If you don't understand why that diff is missing the point of this lint, re-read this note and/or AGENTS.md.
");
    }

    // --- Section 2: Patches ---
    println!("\n=== Checking that patched crates are actually being used ===");
    if patch_violations.is_empty() {
        println!("patch lint passed");
    } else {
        any_failure = true;
        eprintln!("patch lint failed:");
        for v in &patch_violations {
            eprintln!("- {v}");
        }
    }

    // --- Section 3: Vendored Packages & Certificate Packages ---
    if !quick {
        println!("\n=== Checking for newer versions of vendored packages ===");
        if let Err(e) = vendor_versions::run(workspace_root, offline) {
            any_failure = true;
            eprintln!("vendor versions check failed: {e}");
        }

        println!(
            "\n=== Checking that certificate packages are up to date ==="
        );
        if let Err(e) = cert_packages::run(workspace_root, offline) {
            any_failure = true;
            eprintln!("certificate package freshness check failed: {e}");
        }
    }

    // --- Section 4: Workspace Crates & Tempdir in Tests ---
    println!("\n=== Checking for unsafe file writes in tests ===");
    if ws_crates_violations.is_empty() {
        println!("workspace crates lint passed");
    } else {
        any_failure = true;
        eprintln!(
            "workspace crates lint failed: found {} crate(s) in src/ not registered in root Cargo.toml:",
            ws_crates_violations.len()
        );
        for v in &ws_crates_violations {
            eprintln!(
                "  {}: package `{}` is missing from root Cargo.toml",
                v.relative_path.display(),
                v.package_name
            );
        }
    }

    if ast_results.tempdir_violations.is_empty() {
        println!("tempdir lint passed");
    } else {
        any_failure = true;
        eprintln!(
            "tempdir lint failed: found write operations in tests without creating a tempdir first."
        );
        for v in &ast_results.tempdir_violations {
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

    // --- Section 5: Headers & Docblocks ---
    println!("\n=== Checking file headers and module docblocks ===");
    let total_header_files = header_rs_files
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
        .saturating_add(md_files.len());

    if ast_results.header_violations.is_empty() {
        println!(
            "header and docblock lint passed ({} files checked: {} Rust, {} Scheme, {} Dockerfile, {} Python, {} Shell, {} WAT, {} StageL, {} C/Assembly, {} JS, {} TS, {} CSS, {} HTML, {} Markdown)",
            total_header_files,
            header_rs_files.len(),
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
            md_files.len()
        );
    } else {
        any_failure = true;
        eprintln!(
            "header and docblock lint failed: found {} violations across {} files.\n",
            ast_results.header_violations.len(),
            total_header_files
        );
        for v in &ast_results.header_violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!("  {}:{}: {}", relative.display(), v.line, v.message);
        }
    }

    // --- Section 6: Test Module Boilerplate ---
    let src_rs_count = ast_rs_files
        .iter()
        .filter(|p| {
            p.strip_prefix(workspace_root)
                .is_ok_and(|r| r.starts_with("src"))
        })
        .count();

    println!("\n=== Checking test module boilerplate ===");
    if ast_results.boilerplate_violations.is_empty() {
        println!(
            "Test boilerplate lint passed (checked {src_rs_count} Rust files in src/)."
        );
    } else {
        any_failure = true;
        for v in &ast_results.boilerplate_violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!("{}:{}: {}", relative.display(), v.line, v.message);
        }
        eprintln!(
            "Found {} test boilerplate violations. Run `./scripts/lint-test-boilerplate --fix` to fix them automatically.",
            ast_results.boilerplate_violations.len()
        );
    }

    // --- Section 7: FormatLog Handling ---
    println!("\n=== Checking FormatLog handling ===");
    if ast_results.format_log_violations.is_empty() {
        println!("FormatLog lint passed.");
    } else {
        any_failure = true;
        eprintln!(
            "FormatLog lint failed: found {} discarded FormatLog violation(s):",
            ast_results.format_log_violations.len()
        );
        for v in &ast_results.format_log_violations {
            eprintln!("  {}:{}: {}", v.file, v.line, v.message);
        }
    }

    // --- Section 8: deny.toml Configuration ---
    println!("\n=== Checking deny.toml configuration ===");
    let deny_violations = deny_config::check_deny_toml(workspace_root)?;
    if deny_violations.is_empty() {
        println!("deny.toml lint passed (advisories.ignore is empty).");
    } else {
        any_failure = true;
        eprintln!(
            "deny.toml lint failed: found {} violation(s):",
            deny_violations.len()
        );
        for v in &deny_violations {
            eprintln!("  - {}", v.message);
        }
    }

    // --- Section 9: Insecure curl Flags ---
    println!("\n=== Checking for insecure curl flags (-k / --insecure) ===");
    let (checked_curl_files, insecure_curl_violations) =
        insecure_curl::check_discovered_files(
            workspace_root,
            &shell_files,
            &docker_files,
            &python_files,
        )?;
    if insecure_curl_violations.is_empty() {
        println!(
            "insecure-curl lint passed ({checked_curl_files} script/Python files checked)."
        );
    } else {
        any_failure = true;
        eprintln!(
            "insecure-curl lint failed: found {} violation(s):",
            insecure_curl_violations.len()
        );
        for v in &insecure_curl_violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!("  {}:{}: {}", relative.display(), v.line, v.message);
        }
    }

    // --- Section 10: StageL 3 / StageR 3 / EM3 Source Lints ---
    println!("\n=== Checking StageL 3 / StageR 3 / EM3 source lints ===");
    if stagel_report.style_and_fn_violations.is_empty() {
        println!(
            "SL3/SR3/EM3 lint passed ({} file(s) checked: <=70 cols on SL3/SR3 & bootstrapping-dc.md, top-level docblocks & <=300 lines/routine across SL3/SR3/EM3).",
            stagel_report.files_checked
        );
    } else {
        any_failure = true;
        eprintln!(
            "SL3/SR3/EM3 lint failed: found {} violation(s) across {} file(s):",
            stagel_report.style_and_fn_violations.len(),
            stagel_report.files_checked
        );
        for v in &stagel_report.style_and_fn_violations {
            eprintln!("  {}:{}: {}", v.file, v.line, v.message);
        }
    }

    // --- Section 11: Append-Only Graph Integrity ---
    println!("\n=== Checking append-only graph integrity ===");
    let graph_dir = workspace_root.join("assets").join("data").join("graph");
    if graph_dir.is_dir() {
        match crate::ctbnbdl::load_graph_nodes_from_dir(&graph_dir) {
            Ok(nodes) => {
                println!(
                    "graph append-only lint passed ({} nodes verified against HEAD and high-water shadow graphs).",
                    nodes.len()
                );
            }
            Err(err) => {
                any_failure = true;
                eprintln!("graph append-only lint failed: {err:#}");
            }
        }
    }

    // --- Section 12: Source File Line Counts ---
    println!(
        "\n=== Checking source file line counts (< {} lines) ===",
        file_length::MAX_SOURCE_FILE_LINES
    );
    let (checked_length_files, file_length_violations) =
        file_length::check_slices(
            &header_rs_files,
            &c_asm_files,
            &stagel_files,
            &em3_files,
            &js_files,
            &python_files,
            &shell_files,
        )?;
    if file_length_violations.is_empty() {
        println!(
            "file-length lint passed ({checked_length_files} .rs/.c/.sl3/.sr3/.em3/.js/Python/Shell files checked)."
        );
    } else {
        any_failure = true;
        eprintln!(
            "file-length lint failed: found {} non-generated file(s) with >= {} lines:",
            file_length_violations.len(),
            file_length::MAX_SOURCE_FILE_LINES
        );
        for v in &file_length_violations {
            let relative =
                v.file.strip_prefix(workspace_root).unwrap_or(&v.file);
            eprintln!("  {}: {} lines", relative.display(), v.line_count);
        }
    }

    // --- Section 13: Weekly Historic Pin Replay Recency & Continuity ---
    println!(
        "\n=== Checking weekly historic pin replay recency (<= {} days) ===",
        historic_pins::MAX_HISTORIC_PIN_GAP_DAYS
    );
    let (checked_pin_commits, historic_pin_violations) =
        historic_pins::check_workspace(workspace_root)?;
    if !historic_pin_violations.is_empty() {
        any_failure = true;
        eprintln!(
            "historic-pin-replay lint failed: found {} violation(s):",
            historic_pin_violations.len()
        );
        for msg in &historic_pin_violations {
            eprintln!("  - {msg}");
        }
    } else {
        println!(
            "historic-pin-replay lint passed ({checked_pin_commits} commit snapshot(s) verified, all gaps and HEAD age <= {} days).",
            historic_pins::MAX_HISTORIC_PIN_GAP_DAYS
        );
    }

    // --- Section 14: Forbidden Git Commit Trailers ---
    println!("\n=== Checking Git commit messages for Co-authored-by trailers ===");
    let (checked_git_commits, trailer_violations) =
        commit_trailers::check_workspace(workspace_root)?;
    if trailer_violations.is_empty() {
        println!(
            "commit-trailers lint passed ({checked_git_commits} commit(s) verified free of Co-authored-by trailers)."
        );
    } else {
        any_failure = true;
        eprintln!(
            "commit-trailers lint failed: found {} violation(s):",
            trailer_violations.len()
        );
        for msg in &trailer_violations {
            eprintln!("  - {msg}");
        }
    }

    if !ast_results.io_errors.is_empty() {
        any_failure = true;
        eprintln!("\n=== I/O Errors ===");
        for err in &ast_results.io_errors {
            eprintln!("Error: {err}");
        }
    }

    if !ast_results.parse_errors.is_empty() {
        any_failure = true;
        eprintln!("\n=== Rust Parse Errors ===");
        for (file, err) in &ast_results.parse_errors {
            let relative = file.strip_prefix(workspace_root).unwrap_or(file);
            eprintln!("Error: failed to parse {}: {}", relative.display(), err);
        }
    }

    if any_failure {
        bail!("one or more repository linters reported violations");
    }

    Ok(())
}
