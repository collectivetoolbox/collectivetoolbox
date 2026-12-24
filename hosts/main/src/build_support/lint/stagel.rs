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

//! Source linters for StageL 3 (`.sl3`), StageR 3 (`.sr3`), and EM3 (`.em3`),
//! delegating analysis to the transpiled in-graph `std/formats/stager/lint`
//! implementation (`ctb_sub_std_formats::host_bridge::lint_source`):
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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

const ZERO_COST_SCALAR_CARRIER_NAMESPACES: &[&str] =
    &["std/dc_val", "std/i128", "std/u128"];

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

    #[must_use]
    const fn bridge_code(self) -> u8 {
        match self {
            Self::StageL3 => 0,
            Self::StageR3 => 1,
            Self::Em3 => 2,
        }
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
                    "target"
                        | "built"
                        | "vendor"
                        | "node_modules"
                        | "ci-logs"
                        | "old"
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

fn decode_raw_lint_items(
    items: &[ctb_sub_std_formats::host_bridge::RawLintItem],
) -> Vec<(String, usize, String)> {
    items
        .iter()
        .map(|(f, ln, m)| {
            (
                String::from_utf8_lossy(f).into_owned(),
                // Reason for fallback: 1-based source line numbers saturate to usize::MAX on 32-bit targets if overflowing.
                usize::try_from(*ln).unwrap_or(usize::MAX),
                String::from_utf8_lossy(m).into_owned(),
            )
        })
        .collect()
}

/// Lints a single `.sl3`, `.sr3`, or `.em3` file's contents via the transpiled
/// in-graph `std/formats/stager/lint` implementation.
#[must_use]
#[allow(
    clippy::unreachable,
    reason = "Deterministic transpiled bridgeLintSource always returns 3 summary counters and 3 diagnostic lists"
)]
pub fn lint_lang_source(
    rel_path: &str,
    kind: LangFileKind,
    content: &str,
) -> StagelLintReport {
    let (counts, lists) = match ctb_sub_std_formats::host_bridge::lint_source(
        kind.bridge_code(),
        rel_path.as_bytes(),
        content.as_bytes(),
    ) {
        Ok(res) => res,
        Err(trap) => {
            return StagelLintReport {
                files_checked: 1,
                style_and_fn_violations: vec![StagelLintViolation {
                    file: rel_path.to_owned(),
                    line: 1,
                    message: format!(
                        "in-graph stagel linter substitute unavailable or trapped ({trap:?}); run ./scripts/generate-wasm-substitutes first"
                    ),
                }],
                ..StagelLintReport::default()
            };
        }
    };
    let &[fc, uo_tot, uo_ver] = counts.as_ref() else {
        unreachable!("bridgeLintSource always returns 3 summary counters");
    };
    let [viol_raw, unv_raw, warn_raw] = lists.as_ref() else {
        unreachable!("bridgeLintSource always returns 3 diagnostic lists");
    };
    let style_and_fn_violations = decode_raw_lint_items(viol_raw)
        .into_iter()
        .map(|(file, line, message)| StagelLintViolation {
            file,
            line,
            message,
        })
        .collect();
    StagelLintReport {
        // Reason for fallback: file and occurrence counts saturate to usize::MAX on 32-bit targets if overflowing.
        files_checked: usize::try_from(fc).unwrap_or(usize::MAX),
        style_and_fn_violations,
        // Reason for fallback: occurrence count saturates to usize::MAX on 32-bit targets if overflowing.
        unwrap_or_total: usize::try_from(uo_tot).unwrap_or(usize::MAX),
        // Reason for fallback: verified count saturates to usize::MAX on 32-bit targets if overflowing.
        unwrap_or_verified: usize::try_from(uo_ver).unwrap_or(usize::MAX),
        unwrap_or_unverified: decode_raw_lint_items(unv_raw),
        unwrap_or_warnings: decode_raw_lint_items(warn_raw),
    }
}

/// Path to the bootstrapping guide relative to the repository root.
pub const BOOTSTRAPPING_DC_REL_PATH: &str = "assets/data/bootstrapping-dc.md";

/// Checks that `content` stays within [`MAX_SL3_SR3_LINE_COLS`] Unicode
/// scalar columns per line.
fn check_line_width_str(rel_path: &str, content: &str) -> Vec<StagelLintViolation> {
    let mut violations = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let cols = line.chars().count();
        if cols > MAX_SL3_SR3_LINE_COLS {
            violations.push(StagelLintViolation {
                file: rel_path.to_owned(),
                line: idx.saturating_add(1),
                message: format!(
                    "line length {cols} exceeds {MAX_SL3_SR3_LINE_COLS}-char limit"
                ),
            });
        }
    }
    violations
}

/// Checks that `assets/data/bootstrapping-dc.md` stays within
/// [`MAX_SL3_SR3_LINE_COLS`] Unicode scalar columns per line.
pub fn check_bootstrapping_dc_line_width(
    workspace_root: &Path,
) -> Result<Vec<StagelLintViolation>> {
    let path = workspace_root.join(BOOTSTRAPPING_DC_REL_PATH);
    let content = fs::read_to_string(&path).with_context(|| {
        format!("failed to read {}", path.display())
    })?;
    Ok(check_line_width_str(BOOTSTRAPPING_DC_REL_PATH, &content))
}

/// Lints all `.sl3`, `.sr3`, and `.em3` files in `workspace_root` and returns
/// the combined [`StagelLintReport`].
pub fn check_workspace(workspace_root: &Path) -> Result<StagelLintReport> {
    use rayon::prelude::*;

    let files = discover_lang_files(workspace_root)?;
    let per_file_reports: Vec<StagelLintReport> = files
        .par_iter()
        .filter_map(|file_path| {
            let kind = LangFileKind::from_path(file_path)?;
            // Reason for fallback: falls back to full path when file_path is outside workspace_root.
            let rel_path = file_path
                .strip_prefix(workspace_root)
                .unwrap_or(file_path)
                .to_string_lossy()
                .replace('\\', "/");
            Some(
                fs::read_to_string(file_path)
                    .with_context(|| {
                        format!("failed to read {}", file_path.display())
                    })
                    .map(|content| lint_lang_source(&rel_path, kind, &content)),
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let mut combined = StagelLintReport::default();
    for file_rep in per_file_reports {
        combined.merge(file_rep);
    }
    check_workspace_module_dag_and_scalar_carriers(
        workspace_root,
        &files,
        &mut combined,
    )?;
    combined
        .style_and_fn_violations
        .extend(check_bootstrapping_dc_line_width(workspace_root)?);
    Ok(combined)
}

#[derive(Debug, Default)]
struct ParsedModuleDeps {
    rel_path: String,
    kind: Option<LangFileKind>,
    ns_line: usize,
    namespace: Option<String>,
    uses: Vec<(usize, String)>,
    while_lines: Vec<usize>,
    forbidden_zero_cost_constructs: Vec<(usize, &'static str)>,
    routine_dcs: Vec<(usize, Option<u128>)>,
}

const fn is_registered_zero_cost_carrier_routine_dc(gid: u128) -> bool {
    matches!(
        gid,
        8_589_980_689..=8_589_980_735
            | 8_589_980_748..=8_589_980_793
            | 8_589_984_709..=8_589_984_719
            | 8_589_984_969..=8_589_984_977
            | 8_589_994_027
    )
}

fn strip_code_line_for_dep_scan(kind: LangFileKind, raw_line: &str) -> &str {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with(':') {
        return "";
    }
    if kind == LangFileKind::Em3
        && (trimmed.starts_with("//")
            || trimmed.starts_with('#')
            || trimmed.starts_with("/*")
            || trimmed.starts_with('*'))
    {
        return "";
    }
    trimmed
}

fn parse_module_deps_for_lint(
    rel_path: &str,
    kind: LangFileKind,
    content: &str,
) -> ParsedModuleDeps {
    let mut out = ParsedModuleDeps {
        rel_path: rel_path.to_owned(),
        kind: Some(kind),
        ..ParsedModuleDeps::default()
    };
    let mut in_test_block = false;
    let mut test_indent = 0usize;
    let mut pending_dc: Option<u128> = None;

    for (idx, raw_line) in content.lines().enumerate() {
        let line_no = idx.saturating_add(1);
        let indent = raw_line.bytes().take_while(|&b| b == b' ').count();
        if indent == 0
            && let Some(raw_id) = raw_line.trim().strip_prefix(": @dc l")
            && let Ok(parsed_id) = raw_id.parse::<u128>()
        {
            pending_dc = Some(parsed_id);
            continue;
        }
        let clean = strip_code_line_for_dep_scan(kind, raw_line);
        if clean.is_empty() {
            continue;
        }
        if indent == 0 {
            let dc_for_item = pending_dc.take();
            if clean.starts_with("v/") || clean.starts_with("pub v/") {
                out.routine_dcs.push((line_no, dc_for_item));
            }
        }
        if in_test_block {
            if indent <= test_indent {
                in_test_block = false;
            } else {
                continue;
            }
        }
        if clean == "test" || clean.starts_with("test ") {
            in_test_block = true;
            test_indent = indent;
            continue;
        }

        if indent == 0
            && out.namespace.is_none()
            && let Some(rest) = clean
                .strip_prefix("ns ")
                .or_else(|| clean.strip_prefix("namespace "))
        {
            let trimmed_ns = rest.trim_end_matches(['.', ';']).trim();
            // Reason for fallback: non-Speakable `ns` lines end in `.`/`;` rather than ` stop`, so keeping `trimmed_ns` unchanged parses `ns path/to/mod`.
            let raw_ns = trimmed_ns
                .strip_suffix(" stop")
                .unwrap_or(trimmed_ns)
                .trim();
            let ns = if raw_ns.contains('/') {
                raw_ns.to_owned()
            } else {
                raw_ns
                    .split_whitespace()
                    .map(|seg| if seg.eq_ignore_ascii_case("standard") { "std" } else { seg })
                    .collect::<Vec<_>>()
                    .join("/")
            };
            if !ns.is_empty() {
                out.ns_line = line_no;
                out.namespace = Some(ns);
            }
            continue;
        }

        if indent == 0
            && let Some(rest) = clean.strip_prefix("use ")
        {
            let target_ns = if let Some((lhs, _)) = rest.split_once(':') {
                lhs.trim().to_owned()
            } else if rest.contains('/') {
                rest.trim_end_matches(['.', ';']).trim().to_owned()
            } else {
                let before_import = rest
                    .split_once(" import ")
                    .map_or(rest, |(lhs, _)| lhs);
                let trimmed_imp =
                    before_import.trim_end_matches(['.', ';']).trim();
                // Reason for fallback: non-Speakable `use` lines without `:` end in `.`/`;` rather than ` stop`, so keeping `trimmed_imp` unchanged parses `use path/to/mod`.
                let before_stop = trimmed_imp
                    .strip_suffix(" stop")
                    .unwrap_or(trimmed_imp);
                before_stop
                    .split_whitespace()
                    .map(|seg| if seg.eq_ignore_ascii_case("standard") { "std" } else { seg })
                    .collect::<Vec<_>>()
                    .join("/")
            };
            if !target_ns.is_empty() {
                out.uses.push((line_no, target_ns));
            }
            continue;
        }

        for tok in clean.split(|c: char| {
            !c.is_ascii_alphanumeric() && c != '_'
        }) {
            match tok {
                "while" => out.while_lines.push(line_no),
                "foreach" => {
                    out.forbidden_zero_cost_constructs.push((line_no, "foreach"));
                }
                "rec" => {
                    out.forbidden_zero_cost_constructs.push((line_no, "rec"));
                }
                "requestCapability" => {
                    out.forbidden_zero_cost_constructs
                        .push((line_no, "requestCapability"));
                }
                "concat" => {
                    out.forbidden_zero_cost_constructs.push((line_no, "concat"));
                }
                "bufFill" => {
                    out.forbidden_zero_cost_constructs.push((line_no, "bufFill"));
                }
                "bufExtend" => {
                    out.forbidden_zero_cost_constructs
                        .push((line_no, "bufExtend"));
                }
                _ => {}
            }
        }
    }
    out
}

fn std_top_domain_crate_for_ns(ns: &str) -> Option<String> {
    let rest = ns.strip_prefix("std/")?;
    let first = rest.split('/').next()?;
    match first {
        "formats" | "renderer" | "runtime" => Some(format!("std/{first}")),
        _ => Some("std::<core>".to_owned()),
    }
}

fn std_formats_subcrate_for_ns(ns: &str) -> Option<String> {
    let rest = ns.strip_prefix("std/formats/")?;
    let sub = rest.split('/').next()?;
    Some(format!("std/formats/{sub}"))
}

fn find_tarjan_cycles(
    adj: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<Vec<String>> {
    struct Tarjan<'a> {
        adj: &'a BTreeMap<String, BTreeSet<String>>,
        index: usize,
        indices: BTreeMap<String, usize>,
        lowlink: BTreeMap<String, usize>,
        stack: Vec<String>,
        on_stack: BTreeSet<String>,
        cycles: Vec<Vec<String>>,
    }

    fn strongconnect(state: &mut Tarjan<'_>, v: &str) {
        let v_idx = state.index;
        state.index = state.index.saturating_add(1);
        state.indices.insert(v.to_owned(), v_idx);
        state.lowlink.insert(v.to_owned(), v_idx);
        state.stack.push(v.to_owned());
        state.on_stack.insert(v.to_owned());

        if let Some(neighbors) = state.adj.get(v) {
            for w in neighbors {
                if w == v {
                    continue;
                }
                if !state.indices.contains_key(w) {
                    strongconnect(state, w);
                    if let (Some(&v_low), Some(&w_low)) =
                        (state.lowlink.get(v), state.lowlink.get(w))
                    {
                        state.lowlink.insert(v.to_owned(), v_low.min(w_low));
                    }
                } else if state.on_stack.contains(w)
                    && let (Some(&v_low), Some(&w_idx)) =
                        (state.lowlink.get(v), state.indices.get(w))
                {
                    state.lowlink.insert(v.to_owned(), v_low.min(w_idx));
                }
            }
        }

        if state.lowlink.get(v) == state.indices.get(v) {
            let mut scc = Vec::new();
            while let Some(w) = state.stack.pop() {
                state.on_stack.remove(&w);
                let done = w == v;
                scc.push(w);
                if done {
                    break;
                }
            }
            if scc.len() >= 2 {
                scc.sort();
                state.cycles.push(scc);
            }
        }
    }

    let mut all_nodes = BTreeSet::new();
    for (k, vs) in adj {
        all_nodes.insert(k.clone());
        for v in vs {
            all_nodes.insert(v.clone());
        }
    }
    let mut state = Tarjan {
        adj,
        index: 0,
        indices: BTreeMap::new(),
        lowlink: BTreeMap::new(),
        stack: Vec::new(),
        on_stack: BTreeSet::new(),
        cycles: Vec::new(),
    };
    for node in all_nodes {
        if !state.indices.contains_key(&node) {
            strongconnect(&mut state, &node);
        }
    }
    state.cycles.sort();
    state.cycles
}

fn is_bootstrap_only_namespace(ns: &str) -> bool {
    ns == "bootstrap"
        || ns.starts_with("bootstrap/")
        || ns == "std/bootstrap_bundler"
        || ns.starts_with("std/bootstrap_bundler/")
        || ns == "std/stager3_to_stagel3"
        || ns.starts_with("std/stager3_to_stagel3/")
        || ns == "std/formats/stagel"
        || ns.starts_with("std/formats/stagel/")
        || ns == "std/formats/stager"
        || ns.starts_with("std/formats/stager/")
        || matches!(
            ns,
            "std/runtime/wasm_quota_mem"
                | "std/runtime/wasm_quota_types"
                | "std/runtime/wasm_quota_v2"
                | "std/runtime/wasm_quota_v3"
        )
        || ns
            .split('/')
            .any(|seg| seg == "bootstrap" || seg.starts_with("bootstrap_"))
}

fn validate_parsed_module_dag_and_carriers(
    parsed_mods: &[ParsedModuleDeps],
    report: &mut StagelLintReport,
) {
    let mut ns_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut domain_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut formats_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut first_loc_for_key: BTreeMap<String, (String, usize)> =
        BTreeMap::new();

    let mut bootstrap_defined_namespaces: BTreeSet<&str> = BTreeSet::new();
    let mut canonical_src_em3_namespaces: BTreeSet<&str> = BTreeSet::new();
    for m in parsed_mods {
        let is_in_src = m.rel_path.starts_with("src/");
        let is_in_bootstrap = m.rel_path.starts_with("bootstrap/");
        if is_in_src && m.kind != Some(LangFileKind::Em3) {
            report.style_and_fn_violations.push(StagelLintViolation {
                file: m.rel_path.clone(),
                line: 1,
                message: String::from(
                    "canonical stdlib directory 'src/' is reserved strictly for @EM3Syntax(Strict 3.0) .em3 modules; move StageL/StageR bootstrap sources to bootstrap/stage2..stage4/",
                ),
            });
        }
        if let Some(ns) = m.namespace.as_deref() {
            if is_in_bootstrap {
                bootstrap_defined_namespaces.insert(ns);
            } else if is_in_src && m.kind == Some(LangFileKind::Em3) {
                canonical_src_em3_namespaces.insert(ns);
            }
        }
    }

    for m in parsed_mods {
        let is_in_src = m.rel_path.starts_with("src/");
        let is_in_bootstrap = m.rel_path.starts_with("bootstrap/");
        if is_in_src {
            for (u_line, u_ns) in &m.uses {
                if is_bootstrap_only_namespace(u_ns)
                    || (bootstrap_defined_namespaces.contains(u_ns.as_str())
                        && !canonical_src_em3_namespaces
                            .contains(u_ns.as_str()))
                {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: m.rel_path.clone(),
                        line: *u_line,
                        message: format!(
                            "canonical stdlib module in 'src/' must not import bootstrap module '{u_ns}' (port '{u_ns}' to canonical @EM3Syntax(Strict 3.0) in 'src/' first; zero imports from src/*.em3 into bootstrap/* are permitted)"
                        ),
                    });
                }
            }
        } else if !is_in_bootstrap && m.kind == Some(LangFileKind::Em3) {
            for (u_line, u_ns) in &m.uses {
                if is_bootstrap_only_namespace(u_ns) {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: m.rel_path.clone(),
                        line: *u_line,
                        message: format!(
                            "non-bootstrap EM3 module must not import bootstrap-only module '{u_ns}'"
                        ),
                    });
                }
            }
        }

        let Some(ns) = m.namespace.as_deref() else {
            continue;
        };
        let line = m.ns_line.max(1);
        first_loc_for_key
            .entry(ns.to_owned())
            .or_insert_with(|| (m.rel_path.clone(), line));
        if let Some(dom) = std_top_domain_crate_for_ns(ns) {
            first_loc_for_key
                .entry(dom.clone())
                .or_insert_with(|| (m.rel_path.clone(), line));
        }
        if let Some(fsub) = std_formats_subcrate_for_ns(ns) {
            first_loc_for_key
                .entry(fsub)
                .or_insert_with(|| (m.rel_path.clone(), line));
        }

        if ZERO_COST_SCALAR_CARRIER_NAMESPACES.contains(&ns) {
            for (u_line, u_ns) in &m.uses {
                if !ZERO_COST_SCALAR_CARRIER_NAMESPACES
                    .contains(&u_ns.as_str())
                {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: m.rel_path.clone(),
                        line: *u_line,
                        message: format!(
                            "zero-cost 128-bit scalar carrier module '{ns}' must not import external metered module '{u_ns}' (breaks V3 compute-quota parity)"
                        ),
                    });
                }
            }
            for (c_line, kw) in &m.forbidden_zero_cost_constructs {
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: m.rel_path.clone(),
                    line: *c_line,
                    message: format!(
                        "zero-cost 128-bit scalar carrier module '{ns}' must not use '{kw}' (breaks V3 compute-quota parity)"
                    ),
                });
            }
            let max_allowed_whiles = usize::from(ns == "std/u128");
            if m.while_lines.len() > max_allowed_whiles
                && let Some(&extra_line) = m.while_lines.get(max_allowed_whiles)
            {
                report.style_and_fn_violations.push(StagelLintViolation {
                    file: m.rel_path.clone(),
                    line: extra_line,
                    message: format!(
                        "zero-cost 128-bit scalar carrier module '{ns}' exceeds constant-bounded while-loop allowance ({} > {max_allowed_whiles})",
                        m.while_lines.len()
                    ),
                });
            }
            for &(r_line, opt_dc) in &m.routine_dcs {
                if let Some(dc_id) = opt_dc
                    && !is_registered_zero_cost_carrier_routine_dc(dc_id)
                {
                    report.style_and_fn_violations.push(StagelLintViolation {
                        file: m.rel_path.clone(),
                        line: r_line,
                        message: format!(
                            "zero-cost 128-bit scalar carrier routine l{dc_id} in '{ns}' must be registered in f1680 and graph_to_rust zero-cost carrier Dc tables"
                        ),
                    });
                }
            }
        }

        for (_, target_ns) in &m.uses {
            if target_ns != ns {
                ns_adj
                    .entry(ns.to_owned())
                    .or_default()
                    .insert(target_ns.clone());
            }
            if let (Some(src_dom), Some(dst_dom)) = (
                std_top_domain_crate_for_ns(ns),
                std_top_domain_crate_for_ns(target_ns),
            ) && src_dom != dst_dom
            {
                domain_adj.entry(src_dom).or_default().insert(dst_dom);
            }
            if let (Some(src_f), Some(dst_f)) = (
                std_formats_subcrate_for_ns(ns),
                std_formats_subcrate_for_ns(target_ns),
            ) && src_f != dst_f
            {
                formats_adj.entry(src_f).or_default().insert(dst_f);
            }
        }
    }

    for (label, cycles) in [
        ("module namespace", find_tarjan_cycles(&ns_adj)),
        ("top-level std/<domain> crate", find_tarjan_cycles(&domain_adj)),
        (
            "3rd-level std/formats/<subcrate>",
            find_tarjan_cycles(&formats_adj),
        ),
    ] {
        for scc in cycles {
            let (file, line) = scc
                .first()
                .and_then(|k| first_loc_for_key.get(k))
                .cloned()
                .unwrap_or_else(|| {
                    // Reason for fallback: SCC always contains at least 2 keys populated from parsed_mods.
                    (String::from("<workspace>"), 1)
                });
            report.style_and_fn_violations.push(StagelLintViolation {
                file,
                line,
                message: format!(
                    "Cargo-style acyclic {label} dependency cycle prohibited: {}",
                    scc.join(" <-> ")
                ),
            });
        }
    }
}

fn check_workspace_module_dag_and_scalar_carriers(
    workspace_root: &Path,
    files: &[PathBuf],
    report: &mut StagelLintReport,
) -> Result<()> {
    let mut parsed_mods = Vec::with_capacity(files.len());
    for file_path in files {
        let Some(kind) = LangFileKind::from_path(file_path) else {
            continue;
        };
        // Reason for fallback: falls back to full path when file_path is outside workspace_root.
        let rel_path = file_path
            .strip_prefix(workspace_root)
            .unwrap_or(file_path)
            .to_string_lossy()
            .replace('\\', "/");
        let content = fs::read_to_string(file_path)
            .with_context(|| format!("failed to read {}", file_path.display()))?;
        parsed_mods.push(parse_module_deps_for_lint(&rel_path, kind, &content));
    }
    validate_parsed_module_dag_and_carriers(&parsed_mods, report);
    Ok(())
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
            body.push_str("    immu u32/tmp /x.\n");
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
            "#!/usr/bin/env ctoolbox\n",
            "@EM3Syntax(Flexible 3.0)\n",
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
        let bad_inner_before = "//! Too early\n@EM3Syntax(Flexible 3.0)\n";
        assert_eq!(
            lint_lang_source("b1.em3", LangFileKind::Em3, bad_inner_before)
                .style_and_fn_violations
                .len(),
            1
        );
        let bad_inner_after = "@EM3Syntax(Flexible 3.0)\nuse std/math: add.\n//! Too late\n";
        assert_eq!(
            lint_lang_source("b2.em3", LangFileKind::Em3, bad_inner_after)
                .style_and_fn_violations
                .len(),
            1
        );
        let bad_inner_as_decl_doc =
            "@EM3Syntax(Flexible 3.0)\n//! Inner doc\nfn missingOwnDoc(): void {}\n";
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

        // `@pin(...)` before `@EM3Syntax(...)`, `[spelled] filedoc ... enddoc`,
        // `fileparams ... returns ... stop`, and `[spelled] docblock ... enddoc`
        // (both multi-line and single-line collapsed continuous speech) work cleanly,
        // whereas detached `comment ... endcomment` does NOT satisfy a docblock.
        let speakable_ok = concat!(
            "#!/usr/bin/env ctoolbox\n",
            "@pin(@l8590018002@)\n",
            "@EM3Syntax(Speakable 3.0)\n",
            "filedoc spoken file description lit enddoc ok enddoc\n",
            "fileparams u32 var count returns out string throws error stop\n",
            "comment detached note endcomment\n",
            "docblock doubles an unsigned integer enddoc\n",
            "fun double params u32 var x returns u32 throws error do\n",
            "    return mulku var x 2 par stop\n",
            "end\n",
            "spelled docblock caps oscar kilo par enddoc fun inlineok returns void do end\n",
        );
        let sp_rep =
            lint_lang_source("speakable.em3", LangFileKind::Em3, speakable_ok);
        assert!(
            sp_rep.style_and_fn_violations.is_empty(),
            "unexpected speakable violations: {:?}",
            sp_rep.style_and_fn_violations
        );

        let detached_comment_not_doc = concat!(
            "@EM3Syntax(Speakable 3.0)\n",
            "comment detached comment only endcomment\n",
            "fun missingdoc returns void do end\n",
        );
        assert_eq!(
            lint_lang_source(
                "b8.em3",
                LangFileKind::Em3,
                detached_comment_not_doc
            )
            .style_and_fn_violations
            .len(),
            1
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

    #[test]
    fn test_transpiled_stagel_linter_workspace_and_edge_cases() {
        let ws_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let rep = check_workspace(ws_root).unwrap();
        assert!(
            rep.files_checked >= 80,
            "expected >= 80 SL3/SR3/EM3 files, found {}",
            rep.files_checked
        );
        assert!(
            !rep.has_failures(),
            "workspace SL3/SR3/EM3 lint reported failures: {:?} / {:?}",
            rep.style_and_fn_violations,
            rep.unwrap_or_unverified
        );

        let within_bounds = concat!(
            "ns demo/wb.\n\n: Doc.\npub v/u32/f option/u32/x\n",
            "    : Reason for fallback: index is always within bounds.\n",
            "    unwrapOr /x u32:0.\n",
        );
        let wb_rep = lint_lang_source("wb.sr3", LangFileKind::StageR3, within_bounds);
        assert_eq!(wb_rep.unwrap_or_warnings.len(), 1);
        assert!(wb_rep.unwrap_or_warnings[0].2.contains("within bounds"));

        let tabs_rep = lint_lang_source(
            "tabs.sl3",
            LangFileKind::StageL3,
            "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n\t/x. \n",
        );
        assert_eq!(tabs_rep.style_and_fn_violations.len(), 2);

        let ind_rep = lint_lang_source(
            "ind.sr3",
            LangFileKind::StageR3,
            "ns a/b.\n\n: Doc.\npub v/u32/f u32/x\n  /x.\n",
        );
        assert_eq!(ind_rep.style_and_fn_violations.len(), 1);
    }

    #[test]
    fn test_cargo_style_dag_and_zero_cost_scalar_carrier_lints() {
        let cyclic_mods = vec![
            parse_module_deps_for_lint(
                "a.sr3",
                LangFileKind::StageR3,
                "ns std/formats/dcdata/client.\nuse std/formats/dcstring/framing: x }.\n",
            ),
            parse_module_deps_for_lint(
                "b.sr3",
                LangFileKind::StageR3,
                "ns std/formats/dcstring/bundler.\nuse std/formats/dcdata/client: y }.\n",
            ),
        ];
        let mut cyc_rep = StagelLintReport::default();
        validate_parsed_module_dag_and_carriers(&cyclic_mods, &mut cyc_rep);
        assert_eq!(cyc_rep.style_and_fn_violations.len(), 1);
        assert!(
            cyc_rep.style_and_fn_violations[0]
                .message
                .contains("std/formats/dcdata <-> std/formats/dcstring")
        );

        let bad_carrier = vec![parse_module_deps_for_lint(
            "dc_val.sl3",
            LangFileKind::StageL3,
            "ns std/dc_val.\nuse std/bigint: x }.\n\n: Doc.\npub v/u64/f u64/n\n    while gt /n u64:0\n        set /n sub /n u64:1.\n    /n.\n",
        )];
        let mut car_rep = StagelLintReport::default();
        validate_parsed_module_dag_and_carriers(&bad_carrier, &mut car_rep);
        assert_eq!(car_rep.style_and_fn_violations.len(), 2);
    }

    #[test]
    fn test_bootstrapping_dc_line_width_enforced() {
        let overlong = "x".repeat(MAX_SL3_SR3_LINE_COLS + 1);
        let ok = "x".repeat(MAX_SL3_SR3_LINE_COLS);
        let violations = check_line_width_str(
            BOOTSTRAPPING_DC_REL_PATH,
            &format!("{ok}\n{overlong}\n"),
        );
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].file, BOOTSTRAPPING_DC_REL_PATH);
        assert_eq!(violations[0].line, 2);
        assert!(violations[0].message.contains("70-char limit"));
    }

    #[test]
    fn test_src_em3_reservation_and_bootstrap_import_ban() {
        // 1. `.sr3` or `.sl3` inside `src/` is rejected.
        let bad_src_sr3 = vec![parse_module_deps_for_lint(
            "src/utilities/seq.sr3",
            LangFileKind::StageR3,
            "ns std/utilities/seq.\n",
        )];
        let mut rep1 = StagelLintReport::default();
        validate_parsed_module_dag_and_carriers(&bad_src_sr3, &mut rep1);
        assert_eq!(rep1.style_and_fn_violations.len(), 1);
        assert!(
            rep1.style_and_fn_violations[0]
                .message
                .contains("reserved strictly for @EM3Syntax(Strict 3.0) .em3")
        );

        // 2. `src/*.em3` importing a module that still only lives in `bootstrap/*`
        //    (before being ported into `src/*.em3`) is rejected.
        let src_imports_unported_bootstrap = vec![
            parse_module_deps_for_lint(
                "bootstrap/stage4/utilities/seq.sr3",
                LangFileKind::StageR3,
                "ns std/utilities/seq.\n",
            ),
            parse_module_deps_for_lint(
                "src/collections/list.em3",
                LangFileKind::Em3,
                "@EM3Syntax(Strict 3.0)\nns std/collections/list;\nuse std/utilities/seq: dcListEq;\n",
            ),
        ];
        let mut rep2 = StagelLintReport::default();
        validate_parsed_module_dag_and_carriers(
            &src_imports_unported_bootstrap,
            &mut rep2,
        );
        assert_eq!(rep2.style_and_fn_violations.len(), 1);
        assert!(
            rep2.style_and_fn_violations[0]
                .message
                .contains("must not import bootstrap module 'std/utilities/seq'")
        );

        // 3. Once `std/utilities/seq` is ported into `src/utilities/seq.em3`,
        //    `src/collections/list.em3` may import `std/utilities/seq`, while
        //    importing bootstrap-only modules (`std/stager3_to_stagel3`,
        //    `std/formats/stager`, `std/bootstrap_bundler`) remains forbidden
        //    for BOTH `src/*.em3` and user `.em3` files.
        let ported_and_bootstrap_only = vec![
            parse_module_deps_for_lint(
                "bootstrap/stage2/stager3_to_stagel3.sl3",
                LangFileKind::StageL3,
                "ns std/stager3_to_stagel3.\n",
            ),
            parse_module_deps_for_lint(
                "bootstrap/stage4/utilities/seq.sr3",
                LangFileKind::StageR3,
                "ns std/utilities/seq.\n",
            ),
            parse_module_deps_for_lint(
                "src/utilities/seq.em3",
                LangFileKind::Em3,
                "@EM3Syntax(Strict 3.0)\nns std/utilities/seq;\n",
            ),
            parse_module_deps_for_lint(
                "src/collections/list.em3",
                LangFileKind::Em3,
                "@EM3Syntax(Strict 3.0)\nns std/collections/list;\nuse std/utilities/seq: dcListEq;\nuse std/stager3_to_stagel3: lowerRoutine;\n",
            ),
            parse_module_deps_for_lint(
                "app/user_doc.em3",
                LangFileKind::Em3,
                "@EM3Syntax(Default 3.0)\nns app/user_doc;\nuse std/collections/list: List;\nuse std/formats/stager/lint: lintSource;\n",
            ),
        ];
        let mut rep3 = StagelLintReport::default();
        validate_parsed_module_dag_and_carriers(
            &ported_and_bootstrap_only,
            &mut rep3,
        );
        assert_eq!(
            rep3.style_and_fn_violations.len(),
            2,
            "expected exactly 2 bootstrap-only import violations, got {:?}",
            rep3.style_and_fn_violations
        );
        assert!(
            rep3.style_and_fn_violations[0]
                .message
                .contains("std/stager3_to_stagel3")
        );
        assert!(
            rep3.style_and_fn_violations[1]
                .message
                .contains("std/formats/stager/lint")
        );
    }
}
