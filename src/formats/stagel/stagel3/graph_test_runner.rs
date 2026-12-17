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

//! Host adapter delegating `Dc 1942` (`Dc 2206`..`Dc 2207`) routine `test`
//! compilation (`f1681` -> `f1680`) and WASM execution (`Dc 1940`) to the
//! in-graph `std/formats/stager/workspace_runner::runDcTokensInlineTestsDoc`
//! routine in the System graph.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::ast::{Comment, Module, Span, TopDecl};
use super::dc_tokens::{
    encode_module_to_dc_tokens, sl3_to_dc_tokens, sr3_to_dc_tokens,
};
use super::eval::{TestCaseReport, TestSuiteReport};
use super::seed_linker::{
    parse_and_validate_module_with_seed_graph,
    parse_and_validate_sr3_module_with_seed_graph,
    validate_dc_tokens_with_seed_graph,
};
use super::validator::{ValidatedModule, ValidatedWorkspace};
use ctb_formats_dcdata::dc::{DC_BEGIN_ERROR_RECORD, DC_ROUTINE_TEST_SUITE};
use ctb_formats_dcdata::syntax::default_syntax_resolver;
use ctb_formats_dcdata::{DcChar, SeedGraphIndex};
use ctb_formats_dcstring::DcMstring;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, SharedWasmTaskQuota,
    run_graph_stager_dcs_routine_with_quota,
};

const DEP_MOD_MARKER_TEXT: &str = "__ctb_dep_test_module__";

/// Resource configuration for executing `Dc 1942` inline `test` suites via the
/// in-graph WASM test runner.
#[derive(Debug, Clone, Copy)]
pub struct WasmTestConfig {
    /// Maximum metered WASM compute units allowed across the test invocation.
    pub compute_quota: u64,
    /// Maximum 64 KiB linear memory pages allowed per WASM session.
    pub max_memory_pages: usize,
}

impl Default for WasmTestConfig {
    fn default() -> Self {
        Self {
            compute_quota: 500_000_000,
            max_memory_pages: 512,
        }
    }
}

fn lookup_workspace_test_runner_routine() -> Result<DcChar> {
    let sg = SeedGraphIndex::shared()?;
    let ns = [
        String::from("std"),
        String::from("formats"),
        String::from("stager"),
        String::from("workspace_runner"),
    ];
    let exports = sg.resolve_stagel_namespace_exports(&ns)?;
    let subj = exports
        .get("runDcTokensInlineTestsDoc")
        .and_then(|v| v.first())
        .copied()
        .context(
            "Missing std/formats/stager/workspace_runner::runDcTokensInlineTestsDoc in System graph",
        )?;
    Ok(DcChar::from_u128(subj.to_global_id()?))
}

fn parse_test_suite_report_dcs(out: &DcMstring) -> Result<TestSuiteReport> {
    let dc_str = out.to_dc_string()?;
    let chars: Vec<DcChar> = dc_str.chars().collect();
    if chars.first().copied() == Some(DC_BEGIN_ERROR_RECORD) {
        bail!("In-graph Dc 1942 test runner failed: {out}");
    }
    let text = out.to_string();
    let mut lines = text.lines();
    let header = lines
        .next()
        .context("Empty output from runDcTokensInlineTestsDoc")?;
    let (passed_s, failed_s) = header
        .split_once('\t')
        .with_context(|| format!("Malformed test report header '{header}'"))?;
    let passed_u64: u64 = passed_s.parse()?;
    let failed_u64: u64 = failed_s.parse()?;
    let mut report = TestSuiteReport {
        cases: Vec::new(),
        passed_count: usize::try_from(passed_u64)?,
        failed_count: usize::try_from(failed_u64)?,
    };
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.splitn(6, '\t').collect();
        ensure!(
            fields.len() == 6,
            "Malformed test case row in report: '{line}'"
        );
        let flag = *fields.first().context("Missing passed flag")?;
        let ns_raw = *fields.get(1).context("Missing namespace field")?;
        let routine_raw = *fields.get(2).context("Missing routine field")?;
        let label_raw = *fields.get(3).context("Missing block_label field")?;
        let idx_raw = *fields.get(4).context("Missing case_index field")?;
        let detail_raw = *fields.get(5).context("Missing detail field")?;
        let case_idx_u64: u64 = idx_raw.parse()?;
        report.cases.push(TestCaseReport {
            namespace: if ns_raw.is_empty() {
                None
            } else {
                Some(ns_raw.to_owned())
            },
            routine_name: routine_raw.to_owned(),
            block_label: if label_raw.is_empty() {
                None
            } else {
                Some(label_raw.to_owned())
            },
            case_index: usize::try_from(case_idx_u64)?,
            passed: flag == "1",
            detail: detail_raw.to_owned(),
        });
    }
    Ok(report)
}

fn invoke_in_graph_runner_tokens(
    tokens: &[DcChar],
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    ctb_wasm_substitutes::ensure_registered();
    let routine_dc = lookup_workspace_test_runner_routine()?;
    let resolver = default_syntax_resolver();
    let quota = SharedWasmTaskQuota::new(DcWasmResourceLimits {
        max_instructions_per_step: cfg.compute_quota,
        max_memory_pages: cfg.max_memory_pages,
        max_step_output_bytes: 16 * 1024 * 1024,
        max_session_output_bytes: 16 * 1024 * 1024,
        max_capability_payload_bytes: 16 * 1024 * 1024,
        ..DcWasmResourceLimits::default()
    });
    let out = run_graph_stager_dcs_routine_with_quota(
        routine_dc,
        tokens,
        resolver.as_ref(),
        Some(quota),
    )?
    .context("runDcTokensInlineTestsDoc has no active StageR decomposition")?;
    parse_test_suite_report_dcs(&out)
}

fn module_has_any_tests(module: &Module) -> bool {
    module.items.iter().any(|it| {
        matches!(it, TopDecl::Routine(r) if !r.tests.is_empty())
    })
}

/// Executes all inline `Dc 1942` `test` blocks on a pre-validated
/// [`ValidatedWorkspace`] by encoding its modules and invoking the in-graph
/// `f1681` -> `f1680` + `Dc 1940` runner.
pub fn run_workspace_inline_tests_wasm(
    workspace: &ValidatedWorkspace,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    if !workspace
        .modules
        .iter()
        .any(|vm| module_has_any_tests(&vm.module))
    {
        return Ok(TestSuiteReport::default());
    }
    let marker = Comment {
        inline: false,
        text: String::from(DEP_MOD_MARKER_TEXT),
        span: Span { line: 1, col: 1 },
    };
    let mut stream = Vec::new();
    let empty_marker_mod = Module {
        namespace: Some(vec![String::from("__ctb_prelinked_dep_anchor")]),
        uses: Vec::new(),
        leading_comments: vec![marker.clone()],
        items: Vec::new(),
    };
    stream.extend(encode_module_to_dc_tokens(&empty_marker_mod)?);
    for vm in &workspace.modules {
        let mut m = vm.module.clone();
        if !module_has_any_tests(&m) {
            m.leading_comments.insert(0, marker.clone());
        }
        stream.extend(encode_module_to_dc_tokens(&m)?);
    }
    invoke_in_graph_runner_tokens(&stream, cfg)
}

/// Executes inline `test` blocks on a single [`ValidatedModule`] via the
/// in-graph WASM test runner.
pub fn run_module_inline_tests_wasm(
    module: &ValidatedModule,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let ws = ValidatedWorkspace {
        modules: vec![module.clone()],
    };
    run_workspace_inline_tests_wasm(&ws, cfg)
}

/// Parses `.sl3` `source`, bundles System-graph dependencies in-graph, compiles
/// via `f1680`, and executes all inline `Dc 1942` tests inside `Dc 1940`.
pub fn run_sl3_inline_tests_wasm(
    source: &str,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let tokens = sl3_to_dc_tokens(source)?;
    invoke_in_graph_runner_tokens(&tokens, cfg)
}

/// Parses `.sr3` `source`, bundles System-graph dependencies in-graph, lowers
/// via `f1681`, compiles via `f1680`, and executes inline `Dc 1942` tests.
pub fn run_sr3_inline_tests_wasm(
    source: &str,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let tokens = sr3_to_dc_tokens(source)?;
    invoke_in_graph_runner_tokens(&tokens, cfg)
}

/// Links `.sl3` `source` against `seed_graph` and executes all inline `Dc 1942`
/// tests via the in-graph WASM test runner.
pub fn run_sl3_inline_tests_wasm_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let ws = parse_and_validate_module_with_seed_graph(source, seed_graph)?;
    run_workspace_inline_tests_wasm(&ws, cfg)
}

/// Links `.sr3` `source` against `seed_graph` and executes all inline `Dc 1942`
/// tests via the in-graph WASM test runner.
pub fn run_sr3_inline_tests_wasm_with_seed_graph(
    source: &str,
    seed_graph: &SeedGraphIndex,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let ws = parse_and_validate_sr3_module_with_seed_graph(source, seed_graph)?;
    run_workspace_inline_tests_wasm(&ws, cfg)
}

/// Executes inline `Dc 1942` tests on a Token-Dc module stream (`Dc 2192`..`Dc 2193`
/// or `Dc 2221`..`Dc 2222`), bundling dependencies from `SeedGraphIndex::shared`
/// in-graph.
pub fn run_dc_tokens_inline_tests_wasm(
    tokens: &[DcChar],
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    invoke_in_graph_runner_tokens(tokens, cfg)
}

/// Links Token-Dc module stream `tokens` against `seed_graph` and executes all
/// inline `Dc 1942` tests via the in-graph WASM test runner.
pub fn run_dc_tokens_inline_tests_wasm_with_seed_graph(
    tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    let ws = validate_dc_tokens_with_seed_graph(tokens, seed_graph)?;
    run_workspace_inline_tests_wasm(&ws, cfg)
}

/// Resolves and executes decoupled `Dc 1942 "Routine test suite"` blocks
/// associated with `routine_dc` in the live System graph via `f1681` -> `f1680`
/// + `Dc 1940`.
pub fn run_graph_routine_test_suite_wasm(
    routine_dc: DcChar,
    cfg: WasmTestConfig,
) -> Result<TestSuiteReport> {
    invoke_in_graph_runner_tokens(&[DC_ROUTINE_TEST_SUITE, routine_dc], cfg)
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
mod runner_tests;
