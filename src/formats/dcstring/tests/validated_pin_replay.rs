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

//! Validated historical pin replay integration suite.
//!
//! Walks the split fixture tree under
//! `src/formats/dcstring/tests/fixtures/historic_pin_replay/<YYYY>/<YYYYMMDD>_<short_commit>/<case_name>/`
//! harvested from historic `ctoolbox` commits (`2026-11-04` `60dfe654e` through
//! `HEAD`) via `scripts/historic-pins/generate_replay_test_cases`, verifying:
//! 1. Bit-for-bit identical output bytes via 100% in-graph `Dc 2608` /
//!    `Dc 1938` / `Dc 641` pin resolution under both
//!    [`DcWasmExecutionBackend::Auto`] and
//!    [`DcWasmExecutionBackend::ForceTinyWasm`], plus pre-WASM
//!    [`DcMstr::decode`] parity on `2026-11-04` `Dc 641` header-pinned cases.
//! 2. Cross-commit consistency across shared pin examples (`shared_case_id`),
//!    binary (`l/u8`) multi-argument StageL 3 and StageR 3 `DcMixed2` `Dc 203`
//!    payload preservation, full StageR 3 -> WASM-Dc transpilation replay, and
//!    authentic error preservation on genuinely broken historic snapshots
//!    (`20261121_8853f856e` at `l8589995915`).
//! 3. Nested `Dc 1938` (`Resolve to pin`) inside an outer pinned document
//!    executes the outer pin's resolver (never `HEAD`) and enforces monotonic
//!    `P_inner <= P_outer` narrowing, while pre-StageR-`Dc 2608` pins
//!    (`< l8589993123`) remain locked to [`PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`].

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_DC_DOCUMENT_EXECUTION_KERNEL, DC_END_LITERAL, DC_END_TYPE_DEF,
    DC_ESCAPE, DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
    DC_RESOLVE_TO_PIN, DC_TYPE_STRING,
};
use ctb_formats_dcdata::graph_ledger::LedgerNode;
use ctb_formats_dcdata::syntax::{
    DatasetRuleResolver, DcRole, SyntaxRuleResolver, default_syntax_resolver,
    syntax_resolver_at_most_recent,
};
use ctb_formats_dcdata::{DcCharExt, DcShorthand, SeedGraphIndex};
use ctb_formats_dcstring::converters::encode_dc_string_literal;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    SharedWasmTaskQuota, WasmStepOutcome, compile_system_subject_wasm_bytes,
    dcmstring_to_wasm_with_resolver,
    instantiate_graph_stager_dcs_routine_session_with_limits_and_backend,
    kernel_pin_constant_u128, run_graph_stager_dcs_routine_with_quota,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::dc_mixed::{DCMM_MAGIC, DCMM_UUID_V2};
use ctb_formats_dcstring::{
    DcChar, DcExpressionEvaluator, DcMixedChunk, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
    dcmm_to_dcmstring, dcmstring_to_dcmm2,
};

fn fixture_output_bytes_for_expected(
    actual: &DcMstring,
    expected_bytes: &[u8],
) -> Result<Vec<u8>> {
    if expected_bytes.starts_with(&DCMM_MAGIC)
        && expected_bytes
            .get(DCMM_MAGIC.len()..DCMM_MAGIC.len().saturating_add(16))
            == Some(DCMM_UUID_V2.as_slice())
    {
        Ok(dcmstring_to_dcmm2(actual)?.0)
    } else {
        Ok(actual.as_bytes().to_vec())
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
struct ReplaySnapshotMeta {
    name: String,
    commit: String,
    commit_short: String,
    commit_date: String,
    pin: u128,
    evaluation_mode: String,
    #[serde(default)]
    shared_case_id: Option<String>,
    #[serde(default)]
    path2_in_graph_narrowing: bool,
    #[serde(default)]
    binary_output_payload_hex: Option<String>,
    #[serde(default)]
    expected_error_substring: Option<String>,
    #[serde(default)]
    verify_compiled_input_hex: Option<String>,
    #[serde(default)]
    verify_compiled_output_hex: Option<String>,
    description: String,
}

struct LoadedReplayFixture {
    commit_dir_name: String,
    case_dir: PathBuf,
    meta: ReplaySnapshotMeta,
    doc_bytes: Vec<u8>,
    input_bytes: Vec<u8>,
    expected_output_bytes: Option<Vec<u8>>,
}

struct SharedCaseBaseline {
    origin_label: String,
    pin: u128,
    doc_bytes: Vec<u8>,
    input_bytes: Vec<u8>,
    output_bytes: Option<Vec<u8>>,
    count: usize,
}

fn decode_hex_bytes(hex: &str) -> Result<Vec<u8>> {
    ensure!(
        hex.len().checked_rem(2) == Some(0),
        "Hex string has odd length {}",
        hex.len()
    );
    let mut out = Vec::with_capacity(hex.len().saturating_div(2));
    let bytes = hex.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        let pair = hex
            .get(idx..idx.saturating_add(2))
            .context("Hex slice out of bounds")?;
        let b = u8::from_str_radix(pair, 16)
            .with_context(|| format!("Invalid hex byte '{pair}'"))?;
        out.push(b);
        idx = idx.saturating_add(2);
    }
    Ok(out)
}

fn encode_hex_bytes(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn fixture_root_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("historic_pin_replay")
}

fn load_all_replay_fixtures(root: &Path) -> Result<Vec<LoadedReplayFixture>> {
    ensure!(
        root.is_dir(),
        "Historic pin replay fixture directory missing: {}",
        root.display()
    );
    ensure!(
        root.join("README.md").is_file(),
        "Expected README.md in {}",
        root.display()
    );

    let mut commit_dirs: Vec<(String, PathBuf)> = Vec::new();
    for year_res in fs::read_dir(root)
        .with_context(|| format!("Failed to read {}", root.display()))?
    {
        let year_entry = year_res?;
        if !year_entry.file_type()?.is_dir() {
            continue;
        }
        let year_name = year_entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("Non-UTF-8 year dir name"))?;
        ensure!(
            year_name.len() == 4
                && year_name.bytes().all(|b| b.is_ascii_digit()),
            "Expected 4-digit year directory under {}, found '{year_name}'",
            root.display()
        );
        let year_path = year_entry.path();
        for entry_res in fs::read_dir(&year_path).with_context(|| {
            format!("Failed to read {}", year_path.display())
        })? {
            let entry = entry_res?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-UTF-8 commit dir name"))?;
            ensure!(
                name.starts_with(&year_name),
                "Commit directory '{name}' does not match parent year directory '{year_name}' in {}",
                year_path.display()
            );
            commit_dirs.push((name, entry.path()));
        }
    }
    commit_dirs.sort_by(|a, b| a.0.cmp(&b.0));

    let mut fixtures = Vec::new();
    for (commit_dir_name, commit_path) in commit_dirs {
        let mut case_dirs: Vec<(String, PathBuf)> = Vec::new();
        for case_res in fs::read_dir(&commit_path).with_context(|| {
            format!("Failed to read {}", commit_path.display())
        })? {
            let entry = case_res?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-UTF-8 case dir name"))?;
            case_dirs.push((name, entry.path()));
        }
        case_dirs.sort_by(|a, b| a.0.cmp(&b.0));
        ensure!(
            !case_dirs.is_empty(),
            "Commit fixture directory {} contains zero case folders",
            commit_path.display()
        );

        for (case_dir_name, case_dir) in case_dirs {
            let snap_path = case_dir.join("snapshot.json");
            let snap_str = fs::read_to_string(&snap_path).with_context(|| {
                format!("Missing snapshot.json in {}", case_dir.display())
            })?;
            let meta: ReplaySnapshotMeta = serde_json::from_str(&snap_str)
                .with_context(|| {
                    format!("Invalid snapshot.json in {}", case_dir.display())
                })?;
            ensure!(
                meta.name == case_dir_name,
                "snapshot.json name '{}' does not match folder '{}' in {}",
                meta.name,
                case_dir_name,
                case_dir.display()
            );
            ensure!(
                meta.commit.len() == 40
                    && meta.commit.starts_with(&meta.commit_short)
                    && commit_dir_name.ends_with(&meta.commit_short)
                    && !meta.commit_date.is_empty()
                    && !meta.description.is_empty(),
                "Malformed commit metadata in {}",
                snap_path.display()
            );

            let doc_bytes =
                fs::read(case_dir.join("document.dcmm")).with_context(|| {
                    format!("Missing document.dcmm in {}", case_dir.display())
                })?;
            let input_bytes =
                fs::read(case_dir.join("input.dcmm")).with_context(|| {
                    format!("Missing input.dcmm in {}", case_dir.display())
                })?;
            let out_path = case_dir.join("output.dcmm");
            let expected_output_bytes = if meta.expected_error_substring.is_some()
            {
                ensure!(
                    !out_path.exists(),
                    "Negative replay fixture {} must not contain output.dcmm",
                    case_dir.display()
                );
                None
            } else {
                Some(fs::read(&out_path).with_context(|| {
                    format!("Missing output.dcmm in {}", case_dir.display())
                })?)
            };

            fixtures.push(LoadedReplayFixture {
                commit_dir_name: commit_dir_name.clone(),
                case_dir,
                meta,
                doc_bytes,
                input_bytes,
                expected_output_bytes,
            });
        }
    }
    Ok(fixtures)
}

fn high_budget_limits() -> DcWasmResourceLimits {
    DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024)
}

fn quote_doc_for_dc_2608(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut out = Vec::with_capacity(chars.len().saturating_add(6));
    out.push(DC_BEGIN_LITERAL);
    out.push(DC_BEGIN_TYPE_DEF);
    out.push(DC_TYPE_STRING);
    out.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, resolver)
            || ch.fills_role_with(DcRole::EndLiteral, resolver)
            || ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
        {
            out.push(DC_ESCAPE);
        }
        out.push(ch);
    }
    out.push(DC_END_LITERAL);
    Ok(out)
}

fn tokens_to_dcmstring(tokens: &[DcChar]) -> DcMstring {
    let mut m = DcMstring::new();
    for &ch in tokens {
        m.push_char(ch);
    }
    m
}

fn wasm_assembly_resolver_for_pin<'a>(
    pinned_res: &'a dyn SyntaxRuleResolver,
    boot_res: &'a dyn SyntaxRuleResolver,
) -> &'a dyn SyntaxRuleResolver {
    if pinned_res.resolve_named_type("wasm_routine").is_some() {
        pinned_res
    } else {
        boot_res
    }
}

fn append_dcmstr(dst: &mut DcMstring, src: &DcMstr) -> Result<()> {
    for chunk in src.chunks() {
        match chunk {
            DcMixedChunk::Text(s) => dst.push_dc_str(s),
            DcMixedChunk::Binary { data, .. } => dst.push_binary(data),
            DcMixedChunk::BinaryWithMetadata { metadata, data } => {
                dst.push_binary_with_metadata(data, metadata)?;
            }
        }
    }
    Ok(())
}

fn resolve_kernel_entry_compile_dc(
    kernel_res: &dyn SyntaxRuleResolver,
) -> Result<DcChar> {
    let sg = kernel_res
        .seed_graph()
        .context("Kernel resolver missing SeedGraphIndex")?;
    let exports = sg.resolve_stagel_namespace_exports(&[
        "std".to_owned(),
        "runtime".to_owned(),
        "kernel_entry".to_owned(),
    ])?;
    let &entry_sh = exports
        .get("compileDocumentWithNestedKernel")
        .and_then(|v| v.first())
        .context("Missing std/runtime/kernel_entry::compileDocumentWithNestedKernel export")?;
    Ok(DcChar::from_u128(entry_sh.to_global_id()?))
}

fn compile_doc_via_dc_1936_kernel_with_backend(
    doc: &DcMstr,
    pin: Option<u128>,
    exec_res: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
    quota: SharedWasmTaskQuota,
    _backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let head_res = default_syntax_resolver();
    let head_wm = head_res
        .seed_graph()
        .and_then(SeedGraphIndex::system_block_most_recent_node_id);
    let use_synthetic_future_res =
        pin.is_some_and(|p| head_wm.is_some_and(|hw| p > hw));
    let kernel_res: &dyn SyntaxRuleResolver = if use_synthetic_future_res {
        exec_res
    } else {
        head_res.as_ref()
    };
    let entry_dc = resolve_kernel_entry_compile_dc(kernel_res)?;

    let doc_dc_str = doc.to_dc_string()?;
    let mut kernel_in_chars: Vec<DcChar> = Vec::new();
    if let Some(pin_id) = pin {
        if doc_dc_str.chars().next()
            != Some(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID)
        {
            kernel_in_chars
                .push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
            kernel_in_chars.push(DcChar::from_u128(pin_id));
        }
    }
    kernel_in_chars.extend(doc_dc_str.chars());

    let wrapped_doc = run_graph_stager_dcs_routine_with_quota(
        entry_dc,
        &kernel_in_chars,
        kernel_res,
        Some(quota),
    )?
    .context("Missing StageR routine decomposition for compileDocumentWithNestedKernel")?;
    let first_tok = wrapped_doc.chunks().next().and_then(|c| match c {
        DcMixedChunk::Text(s) => s.chars().next(),
        DcMixedChunk::Binary { .. }
        | DcMixedChunk::BinaryWithMetadata { .. } => None,
    });
    if first_tok == Some(DcChar::from_short(552)) {
        bail!(
            "Dc 1936 execution kernel returned Dc 552..553 error record: {}",
            wrapped_doc.to_dc_string()?
        );
    }
    Ok(wrapped_doc)
}

fn execute_compiled_dc_wasm_with_backend(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    pin: Option<u128>,
    exec_res: &dyn SyntaxRuleResolver,
    boot_res: &dyn SyntaxRuleResolver,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let limits = high_budget_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let kernel_wasm_doc = compile_doc_via_dc_1936_kernel_with_backend(
        wasm_doc,
        pin,
        exec_res,
        limits,
        quota.clone(),
        backend,
    )?;
    let asm_res = wasm_assembly_resolver_for_pin(exec_res, boot_res);
    let wasm_bytes =
        dcmstring_to_wasm_with_resolver(&kernel_wasm_doc, asm_res)?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &wasm_bytes,
        input,
        pin,
        limits,
        backend,
    )?
    .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        exec_res,
        Some(quota),
    )
}

fn compile_via_in_graph_dc_2608_with_backend(
    dc_2608_wasm_bytes: &[u8],
    doc: &DcMstr,
    outer_res: &dyn SyntaxRuleResolver,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let quoted = quote_doc_for_dc_2608(doc, outer_res)?;
    let mut call_tokens = Vec::with_capacity(quoted.len().saturating_add(1));
    call_tokens.push(DC_CONVERT_DC_STRING_TO_WASM);
    call_tokens.extend(quoted);
    let call_doc = tokens_to_dcmstring(&call_tokens);

    let limits = high_budget_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let most_recent = outer_res
        .seed_graph()
        .and_then(SeedGraphIndex::system_block_most_recent_node_id);
    let mut session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        dc_2608_wasm_bytes,
        &call_doc,
        most_recent,
        limits,
        backend,
    )?
    .with_shared_task_quota(quota.clone())?;
    let out = run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        outer_res,
        Some(quota),
    )?;
    let out_chars: Vec<DcChar> = out.to_dc_string()?.chars().collect();
    if out_chars.first().copied() == Some(DcChar::from_short(552)) {
        bail!(
            "In-graph Dc 2608 returned Dc 552..553 error record: {}",
            out.to_dc_string()?
        );
    }
    ensure!(
        out_chars.first().copied() == Some(DcChar::from_short(1927))
            && out_chars.last().copied() == Some(DcChar::from_short(1928)),
        "In-graph Dc 2608 did not emit a Dc 1927..Dc 1928 WASM program: {}",
        out.to_dc_string()?
    );
    Ok(out)
}

fn compile_via_splice_at_pin(
    doc: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
    asm_res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let quoted = quote_doc_for_dc_2608(doc, head_res)?;
    let mut dispatch_tokens = Vec::with_capacity(quoted.len().saturating_add(4));
    dispatch_tokens.push(DC_RESOLVE_TO_PIN);
    dispatch_tokens.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch_tokens.push(DcChar::from_u128(pin));
    dispatch_tokens.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch_tokens.extend(quoted);

    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(
        high_budget_limits(),
    );
    let wasm_chars = evaluator
        .eval_stream_splice(&dispatch_tokens, head_res)?
        .context("eval_stream_splice returned None for Dc 1938 -> Dc 2608")?;
    let mut wasm_dc_str = DcString::new();
    for ch in wasm_chars {
        wasm_dc_str.push(ch);
    }
    DcMstring::from_dc_str_with_policy_and_resolver(
        &wasm_dc_str,
        &DcProjectionPolicy::strict(),
        asm_res,
    )
}

fn verify_binary_output_chunk(
    out_doc: &DcMstr,
    expected_raw_hex: &str,
    case_label: &str,
) -> Result<()> {
    let expected_raw = decode_hex_bytes(expected_raw_hex)?;
    let mut collected_bin = Vec::new();
    let mut saw_binary_chunk = false;
    for chunk in out_doc.chunks() {
        match chunk {
            DcMixedChunk::Binary { data, .. }
            | DcMixedChunk::BinaryWithMetadata { data, .. } => {
                saw_binary_chunk = true;
                collected_bin.extend_from_slice(data);
            }
            DcMixedChunk::Text(_) => {}
        }
    }
    ensure!(
        saw_binary_chunk && collected_bin == expected_raw,
        "Binary DcMixed2 Dc 203 payload mismatch on {case_label}: expected {} ({} bytes), got {} (saw_binary_chunk={saw_binary_chunk})",
        expected_raw_hex,
        expected_raw.len(),
        encode_hex_bytes(&collected_bin),
    );
    Ok(())
}

#[crate::ctb_test]
#[allow(
    clippy::too_many_lines,
    reason = "Walks all split historic replay commits, modes, binary chunks, transpilation outputs, and cross-commit invariants"
)]
fn test_validated_historic_pin_replay_vectors_auto_and_tinywasm() -> Result<()>
{
    ctb_wasm_substitutes::ensure_registered();

    let head_res = default_syntax_resolver();
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;
    let head_dc_2608_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128()),
        head_res.as_ref(),
    )?;

    let root = fixture_root_dir();
    let fixtures = load_all_replay_fixtures(&root)?;
    ensure!(
        fixtures.len() >= 26,
        "Expected at least 26 split historic replay fixtures across commit epochs, found {}",
        fixtures.len()
    );

    let mut distinct_commits = std::collections::BTreeSet::new();
    let mut shared_baselines: BTreeMap<String, SharedCaseBaseline> =
        BTreeMap::new();
    let mut path2_checked = 0usize;
    let mut pre_wasm_checked = 0usize;
    let mut binary_checked = 0usize;
    let mut transpile_only_checked = 0usize;
    let mut negative_checked = 0usize;

    for fx in &fixtures {
        let case_label = format!(
            "{}/{} (commit {}, pin l{})",
            fx.commit_dir_name, fx.meta.name, fx.meta.commit_short, fx.meta.pin
        );
        distinct_commits.insert(fx.commit_dir_name.clone());

        if let Some(ref shared_id) = fx.meta.shared_case_id {
            if let Some(base) = shared_baselines.get_mut(shared_id) {
                ensure!(
                    base.pin == fx.meta.pin
                        && base.doc_bytes == fx.doc_bytes
                        && base.input_bytes == fx.input_bytes
                        && base.output_bytes == fx.expected_output_bytes,
                    "Cross-commit inconsistency for shared_case_id '{shared_id}' between {} and {case_label}",
                    base.origin_label,
                );
                base.count = base.count.saturating_add(1);
            } else {
                shared_baselines.insert(
                    shared_id.clone(),
                    SharedCaseBaseline {
                        origin_label: case_label.clone(),
                        pin: fx.meta.pin,
                        doc_bytes: fx.doc_bytes.clone(),
                        input_bytes: fx.input_bytes.clone(),
                        output_bytes: fx.expected_output_bytes.clone(),
                        count: 1,
                    },
                );
            }
        }

        let pinned_res = syntax_resolver_at_most_recent(fx.meta.pin)
            .with_context(|| {
                format!("Failed to load resolver for {case_label}")
            })?;
        let asm_res = wasm_assembly_resolver_for_pin(
            pinned_res.as_ref(),
            boot_res.as_ref(),
        );
        let doc = dcmm_to_dcmstring(&fx.doc_bytes)
            .with_context(|| format!("Invalid document.dcmm in {case_label}"))?
            .0;
        let input = dcmm_to_dcmstring(&fx.input_bytes)
            .with_context(|| format!("Invalid input.dcmm in {case_label}"))?
            .0;

        if let Some(ref want_err) = fx.meta.expected_error_substring {
            let res = compile_via_splice_at_pin(
                &doc,
                fx.meta.pin,
                head_res.as_ref(),
                asm_res,
            );
            let Err(err) = res else {
                bail!(
                    "Expected authentic historic failure containing '{want_err}' on {case_label}, but compilation succeeded"
                );
            };
            let err_text = format!("{err:#}");
            ensure!(
                err_text.contains(want_err),
                "Authentic error mismatch on {case_label}: expected substring '{want_err}', got '{err_text}'"
            );
            if fx.meta.path2_in_graph_narrowing {
                ensure!(
                    compile_via_in_graph_dc_2608_with_backend(
                        &head_dc_2608_wasm,
                        &doc,
                        head_res.as_ref(),
                        DcWasmExecutionBackend::Auto,
                    )
                    .is_err(),
                    "Expected in-graph Dc 2608 narrowing to fail on authentic broken pin {case_label}"
                );
            }
            negative_checked = negative_checked.saturating_add(1);
            continue;
        }

        let expected_out_bytes = fx
            .expected_output_bytes
            .as_deref()
            .context("Non-error fixture missing expected_output_bytes")?;

        match fx.meta.evaluation_mode.as_str() {
            "pre_wasm_dcmixed_decode" => {
                let decoded: DcMstring =
                    doc.decode(&DcProjectionPolicy::strict()).with_context(
                        || format!("pre-WASM DcMstr::decode failed on {case_label}"),
                    )?;
                let decoded_bytes = fixture_output_bytes_for_expected(
                    &decoded,
                    expected_out_bytes,
                )?;
                ensure!(
                    decoded_bytes.as_slice() == expected_out_bytes,
                    "Pre-WASM DcMstr::decode mismatch on {case_label}: expected {}, got {}",
                    encode_hex_bytes(expected_out_bytes),
                    encode_hex_bytes(&decoded_bytes),
                );
                pre_wasm_checked = pre_wasm_checked.saturating_add(1);

                if fx.meta.path2_in_graph_narrowing {
                    let wasm_doc = compile_via_splice_at_pin(
                        &doc,
                        fx.meta.pin,
                        head_res.as_ref(),
                        asm_res,
                    )
                    .with_context(|| {
                        format!(
                            "Declarative Dc 2608 bridge failed on pre-WASM case {case_label}"
                        )
                    })?;
                    for backend in [
                        DcWasmExecutionBackend::Auto,
                        DcWasmExecutionBackend::ForceTinyWasm,
                    ] {
                        let out = execute_compiled_dc_wasm_with_backend(
                            &wasm_doc,
                            &input,
                            Some(fx.meta.pin),
                            pinned_res.as_ref(),
                            boot_res.as_ref(),
                            backend,
                        )?;
                        let out_bytes = fixture_output_bytes_for_expected(
                            &out,
                            expected_out_bytes,
                        )?;
                        ensure!(
                            out_bytes.as_slice() == expected_out_bytes,
                            "Declarative WASM parity mismatch ({backend:?}) on pre-WASM case {case_label}"
                        );
                    }
                    path2_checked = path2_checked.saturating_add(1);
                }
            }
            "direct_dc_wasm" | "navigator_stream_splice" | "dc_2608_wasm" => {
                let wasm_doc_splice = compile_via_splice_at_pin(
                    &doc,
                    fx.meta.pin,
                    head_res.as_ref(),
                    asm_res,
                )
                .with_context(|| {
                    format!("Path 1 eval_stream_splice failed on {case_label}")
                })?;

                let out_auto = execute_compiled_dc_wasm_with_backend(
                    &wasm_doc_splice,
                    &input,
                    Some(fx.meta.pin),
                    pinned_res.as_ref(),
                    boot_res.as_ref(),
                    DcWasmExecutionBackend::Auto,
                )?;
                let out_tw = execute_compiled_dc_wasm_with_backend(
                    &wasm_doc_splice,
                    &input,
                    Some(fx.meta.pin),
                    pinned_res.as_ref(),
                    boot_res.as_ref(),
                    DcWasmExecutionBackend::ForceTinyWasm,
                )?;
                let out_auto_bytes = fixture_output_bytes_for_expected(
                    &out_auto,
                    expected_out_bytes,
                )?;
                let out_tw_bytes = fixture_output_bytes_for_expected(
                    &out_tw,
                    expected_out_bytes,
                )?;
                ensure!(
                    out_auto_bytes.as_slice() == expected_out_bytes,
                    "Historic replay mismatch (Auto) on {case_label} ({}): expected {}, got {}",
                    fx.case_dir.display(),
                    encode_hex_bytes(expected_out_bytes),
                    encode_hex_bytes(&out_auto_bytes),
                );
                ensure!(
                    out_tw_bytes.as_slice() == expected_out_bytes,
                    "Historic replay mismatch (ForceTinyWasm) on {case_label}",
                );

                if let Some(ref raw_bin_hex) = fx.meta.binary_output_payload_hex
                {
                    verify_binary_output_chunk(
                        &out_auto,
                        raw_bin_hex,
                        &case_label,
                    )?;
                    verify_binary_output_chunk(
                        &out_tw,
                        raw_bin_hex,
                        &case_label,
                    )?;
                    binary_checked = binary_checked.saturating_add(1);
                }

                if fx.meta.path2_in_graph_narrowing {
                    let wasm_doc_in_graph =
                        compile_via_in_graph_dc_2608_with_backend(
                            &head_dc_2608_wasm,
                            &doc,
                            head_res.as_ref(),
                            DcWasmExecutionBackend::Auto,
                        )
                        .with_context(|| {
                            format!(
                                "Path 2 in-graph Dc 2608 failed on {case_label}"
                            )
                        })?;
                    let out_in_graph = execute_compiled_dc_wasm_with_backend(
                        &wasm_doc_in_graph,
                        &input,
                        Some(fx.meta.pin),
                        pinned_res.as_ref(),
                        boot_res.as_ref(),
                        DcWasmExecutionBackend::Auto,
                    )?;
                    let out_in_graph_bytes = fixture_output_bytes_for_expected(
                        &out_in_graph,
                        expected_out_bytes,
                    )?;
                    ensure!(
                        out_in_graph_bytes.as_slice() == expected_out_bytes,
                        "In-graph Dc 641 narrowing mismatch on {case_label}",
                    );
                    path2_checked = path2_checked.saturating_add(1);
                }
            }
            "dc_2608_transpile_only" => {
                let emitted_splice = compile_via_splice_at_pin(
                    &doc,
                    fx.meta.pin,
                    head_res.as_ref(),
                    asm_res,
                )
                .with_context(|| {
                    format!(
                        "Transpile-only splice failed on {case_label}"
                    )
                })?;
                let emitted_splice_bytes = fixture_output_bytes_for_expected(
                    &emitted_splice,
                    expected_out_bytes,
                )?;
                ensure!(
                    emitted_splice_bytes.as_slice() == expected_out_bytes,
                    "Transpiled WASM-Dc mismatch (splice) on {case_label}: expected {} bytes, got {} bytes",
                    expected_out_bytes.len(),
                    emitted_splice_bytes.len(),
                );

                let emitted_direct = compile_via_in_graph_dc_2608_with_backend(
                    &head_dc_2608_wasm,
                    &doc,
                    head_res.as_ref(),
                    DcWasmExecutionBackend::Auto,
                )?;
                let emitted_direct_bytes = fixture_output_bytes_for_expected(
                    &emitted_direct,
                    expected_out_bytes,
                )?;
                ensure!(
                    emitted_direct_bytes.as_slice() == expected_out_bytes,
                    "Transpiled WASM-Dc mismatch (in-graph Dc 2608) on {case_label}",
                );

                if let (Some(in_hex), Some(out_hex)) = (
                    &fx.meta.verify_compiled_input_hex,
                    &fx.meta.verify_compiled_output_hex,
                ) {
                    let verify_in =
                        dcmm_to_dcmstring(&decode_hex_bytes(in_hex)?)?.0;
                    let want_verify_out = decode_hex_bytes(out_hex)?;
                    for backend in [
                        DcWasmExecutionBackend::Auto,
                        DcWasmExecutionBackend::ForceTinyWasm,
                    ] {
                        let actual_out = execute_compiled_dc_wasm_with_backend(
                            &emitted_splice,
                            &verify_in,
                            Some(fx.meta.pin),
                            pinned_res.as_ref(),
                            boot_res.as_ref(),
                            backend,
                        )?;
                        let actual_bytes = fixture_output_bytes_for_expected(
                            &actual_out,
                            want_verify_out.as_slice(),
                        )?;
                        ensure!(
                            actual_bytes.as_slice()
                                == want_verify_out.as_slice(),
                            "Executing transpiled WASM-Dcs failed ({backend:?}) on {case_label}",
                        );
                    }
                }
                transpile_only_checked =
                    transpile_only_checked.saturating_add(1);
            }
            other => {
                bail!(
                    "Unsupported evaluation_mode '{other}' in {case_label}"
                );
            }
        }
    }

    let multi_commit_shared_groups = shared_baselines
        .values()
        .filter(|b| b.count >= 2)
        .count();
    ensure!(
        distinct_commits.len() >= 9,
        "Expected >= 9 distinct commit directories in historic_pin_replay, found {}",
        distinct_commits.len()
    );
    ensure!(
        pre_wasm_checked >= 3,
        "Expected >= 3 pre-WASM 2026-11-04 pin fixtures, ran {pre_wasm_checked}"
    );
    ensure!(
        binary_checked >= 3,
        "Expected >= 3 multi-argument binary l/u8 pin fixtures, ran {binary_checked}"
    );
    ensure!(
        transpile_only_checked >= 1,
        "Expected >= 1 full StageR -> WASM-Dc transpilation fixture, ran {transpile_only_checked}"
    );
    ensure!(
        negative_checked >= 1,
        "Expected >= 1 authentic broken-pin negative fixture (8853f856e @ l8589995915), ran {negative_checked}"
    );
    ensure!(
        multi_commit_shared_groups >= 5,
        "Expected >= 5 cross-commit shared_case_id consistency groups, found {multi_commit_shared_groups}"
    );
    ensure!(
        path2_checked >= 4,
        "Expected >= 4 Path 2 in-graph Dc 641 narrowing checks, ran {path2_checked}"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_nested_dc_1938_outer_pin_resolver_monotonic_ceiling_and_frozen_floor_pin()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    let shared_sg = SeedGraphIndex::shared()?;
    let head_pin = shared_sg
        .system_block_most_recent_node_id()
        .context("Missing HEAD System-graph watermark")?;
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    ensure!(
        head_pin >= boot_pin,
        "HEAD watermark l{head_pin} is older than preDc2608BootstrapPin l{boot_pin}"
    );
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;
    // `load_at_most_recent_from_asset_bundle(head_pin)` shortcuts to `shared()`
    // (active-only split bundle without superseded historical nodes), so load
    // `head_pin - 1` (`active + history`) and append the `head_pin` node(s) from
    // `shared_sg` so synthetic future graphs retain full historical replay data.
    let history_prefix_sg = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
        head_pin.saturating_sub(1),
    )?;
    let mut nodes = history_prefix_sg.nodes().to_vec();
    drop(history_prefix_sg);
    for n in shared_sg.nodes() {
        if n.id >= head_pin {
            nodes.push(n.clone());
        }
    }
    let mut next_id = head_pin.saturating_add(1);
    macro_rules! alloc_node {
        ($tokens:expr) => {{
            let id = next_id;
            next_id = next_id.saturating_add(1);
            nodes.push(LedgerNode {
                id,
                tokens: $tokens,
                comment: String::new(),
                created_ns: None,
            });
            id
        }};
    }

    let build_const_target_wasm = |output_byte: u8| -> Result<DcMstring> {
        let wat = format!(
            r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
    (i32.store8 256 {output_byte})
    (i32.store 8 256)
    (i32.store 12 1)
    (i32.const 0)))"#
        );
        let shorthands = ctb_formats_dcstring::wat_to_dc_shorthands(&wat)?;
        let mut doc = DcMstring::new();
        for sh in shorthands {
            doc.push_char(DcChar::from_u128(sh.to_global_id()?));
        }
        Ok(doc)
    };
    let build_conv_emitting_wasm =
        |target_wasm: &DcMstr| -> Result<Vec<DcShorthand>> {
            use std::fmt::Write as _;
            let dc_str = target_wasm.to_dc_string()?;
            let raw_dctf = dc_str.as_bytes();
            let mut stores = String::new();
            for (idx, &b) in raw_dctf.iter().enumerate() {
                let addr = 512usize.saturating_add(idx);
                let _ = writeln!(stores, "    (i32.store8 {addr} {b})");
            }
            let wat = format!(
                r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
{stores}    (i32.store 8 512)
    (i32.store 12 {})
    (i32.const 0)))"#,
                raw_dctf.len()
            );
            ctb_formats_dcstring::wat_to_dc_shorthands(&wat)
        };

    let wasm_a = build_const_target_wasm(b'A')?;
    let wasm_b = build_const_target_wasm(b'B')?;
    let wasm_drift = build_const_target_wasm(b'X')?;
    let conv_a = build_conv_emitting_wasm(&wasm_a)?;
    let conv_b = build_conv_emitting_wasm(&wasm_b)?;
    let sentinel_2608 = build_conv_emitting_wasm(&wasm_drift)?;

    let fmt_node = alloc_node!(vec![
        DcShorthand::Short(302),
        DcShorthand::Short(262),
        DcShorthand::Short(1927),
    ]);
    let ent_v1 = alloc_node!(vec![
        DcShorthand::Short(586),
        DcShorthand::Short(615),
        DcShorthand::Short(280),
    ]);
    let fmt_ha_v1 = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Long(ent_v1),
        DcShorthand::Short(595),
    ]);
    let _ = alloc_node!(vec![
        DcShorthand::Short(610),
        DcShorthand::Long(fmt_ha_v1),
        DcShorthand::Long(fmt_node),
    ]);
    let wasm_node_v1 = alloc_node!(conv_a);
    let dec_ha_v1 = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Long(ent_v1),
        DcShorthand::Short(611),
    ]);
    let pin_v1 = alloc_node!(vec![
        DcShorthand::Short(610),
        DcShorthand::Long(dec_ha_v1),
        DcShorthand::Long(wasm_node_v1),
    ]);

    let ent_v2 = alloc_node!(vec![
        DcShorthand::Short(586),
        DcShorthand::Short(615),
        DcShorthand::Short(280),
    ]);
    let fmt_ha_v2 = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Long(ent_v2),
        DcShorthand::Short(595),
    ]);
    let _ = alloc_node!(vec![
        DcShorthand::Short(610),
        DcShorthand::Long(fmt_ha_v2),
        DcShorthand::Long(fmt_node),
    ]);
    let wasm_node_v2 = alloc_node!(conv_b);
    let dec_ha_v2 = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Long(ent_v2),
        DcShorthand::Short(611),
    ]);
    let _ = alloc_node!(vec![
        DcShorthand::Short(610),
        DcShorthand::Long(dec_ha_v2),
        DcShorthand::Long(wasm_node_v2),
    ]);
    let pin_v2_conv = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Long(dec_ha_v2),
        DcShorthand::Short(570),
    ]);

    let head_res = default_syntax_resolver();
    let sg_v2_conv = Arc::new(SeedGraphIndex::from_nodes(nodes.clone()));
    SeedGraphIndex::register_arc(&sg_v2_conv);
    let res_v2_conv = DatasetRuleResolver::from_seed_graph(&sg_v2_conv)?;
    let v1_sg = Arc::new(SeedGraphIndex::from_nodes_at_most_recent(
        nodes.clone(),
        pin_v1,
    ));
    SeedGraphIndex::register_arc(&v1_sg);
    let res_v1 = DatasetRuleResolver::from_seed_graph(&v1_sg)?;
    let dc_2608_v1_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128()),
        head_res.as_ref(),
    )?;

    // 1. Nested `Dc 1938` inside an outer document pinned at `pin_v2_conv` narrowing to `pin_v1`:
    //    `[Dc 641 l<pin_v2_conv>] [Dc 1938 [Dc 641 l<pin_v1>] [Dc 262 264 263]]` -> outputs `"A"`!
    let mut nested_narrow_doc = DcMstring::new();
    nested_narrow_doc.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    nested_narrow_doc.push_char(DcChar::from_u128(pin_v2_conv));
    nested_narrow_doc.push_char(DC_RESOLVE_TO_PIN);
    nested_narrow_doc.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    nested_narrow_doc.push_char(DcChar::from_u128(pin_v1));
    nested_narrow_doc.push_char(DcChar::from_short(262));
    nested_narrow_doc.push_char(DcChar::from_short(264));
    nested_narrow_doc.push_char(DcChar::from_short(263));

    let compiled_nested = compile_via_in_graph_dc_2608_with_backend(
        &dc_2608_v1_wasm,
        &nested_narrow_doc,
        &res_v2_conv,
        DcWasmExecutionBackend::Auto,
    )?;
    for backend in [
        DcWasmExecutionBackend::Auto,
        DcWasmExecutionBackend::ForceTinyWasm,
    ] {
        let out_nested = execute_compiled_dc_wasm_with_backend(
            &compiled_nested,
            &DcMstring::new(),
            Some(pin_v1),
            &res_v1,
            boot_res.as_ref(),
            backend,
        )?;
        ensure!(
            out_nested.to_dc_string()?.to_string() == "A",
            "Expected nested Dc 1938 narrowing to pin_v1 to output 'A' under {backend:?}, got {:?}",
            out_nested.to_dc_string()?.to_string()
        );
    }
    drop(res_v1);
    drop(v1_sg);

    // 2. Monotonic ceiling: outer document pinned at `pin_v1` attempting nested
    //    `[Dc 1938 [Dc 641 l<pin_v2_conv>] ...]` (`pin_v2_conv > pin_v1`) MUST fail!
    let mut illegal_widen_doc = DcMstring::new();
    illegal_widen_doc.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    illegal_widen_doc.push_char(DcChar::from_u128(pin_v1));
    illegal_widen_doc.push_char(DC_RESOLVE_TO_PIN);
    illegal_widen_doc.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    illegal_widen_doc.push_char(DcChar::from_u128(pin_v2_conv));
    illegal_widen_doc.push_char(DcChar::from_short(262));
    illegal_widen_doc.push_char(DcChar::from_short(264));
    illegal_widen_doc.push_char(DcChar::from_short(263));

    ensure!(
        compile_via_in_graph_dc_2608_with_backend(
            &dc_2608_v1_wasm,
            &illegal_widen_doc,
            &res_v2_conv,
            DcWasmExecutionBackend::Auto,
        )
        .is_err(),
        "Nested Dc 1938 widening l{pin_v1} -> l{pin_v2_conv} must be rejected"
    );
    drop(res_v2_conv);

    // 3. Frozen pre-`Dc 2608` floor pin & outer-pin isolation against future HEAD drift:
    //    Retract active StageR `Dc 2608` decompositions at `pin_v3 > PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`
    //    and replace `Dc 2608` with `.WASM` `sentinel_2608` (emitting `"X"`) at `pin_v3`.
    let dc2608_sh =
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128());
    for pred in [611u32, 571, 614] {
        for entry in sg_v2_conv
            .get_multi_properties(dc2608_sh, DcShorthand::Short(pred))
        {
            let _ = alloc_node!(vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(entry.has_val_id),
            ]);
        }
    }
    drop(sg_v2_conv);
    let sentinel_node = alloc_node!(sentinel_2608);
    let sent_ha = alloc_node!(vec![
        DcShorthand::Short(584),
        DcShorthand::Short(2608),
        DcShorthand::Short(611),
    ]);
    let pin_v3 = alloc_node!(vec![
        DcShorthand::Short(610),
        DcShorthand::Long(sent_ha),
        DcShorthand::Long(sentinel_node),
    ]);
    let sg_v3 = Arc::new(SeedGraphIndex::from_nodes(nodes));
    SeedGraphIndex::register_arc(&sg_v3);
    let res_v3 = DatasetRuleResolver::from_seed_graph(&sg_v3)?;

    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(
        high_budget_limits(),
    );
    let mut type_doc = DcMstring::new();
    type_doc.push_char(DcChar::from_short(262));
    type_doc.push_char(DcChar::from_short(264));
    type_doc.push_char(DcChar::from_short(263));
    let quoted_type = quote_doc_for_dc_2608(&type_doc, &res_v3)?;

    let mut unpinned_v3_call = vec![DC_CONVERT_DC_STRING_TO_WASM];
    unpinned_v3_call.extend(quoted_type);
    let unpinned_v3_wasm_chars = evaluator
        .eval_stream_splice(&unpinned_v3_call, &res_v3)?
        .context("Expected sentinel Dc 2608 output at pin_v3")?;
    let unpinned_v3_doc = tokens_to_dcmstring(&unpinned_v3_wasm_chars);
    let out_v3 = execute_compiled_dc_wasm_with_backend(
        &unpinned_v3_doc,
        &DcMstring::new(),
        Some(pin_v3),
        &res_v3,
        boot_res.as_ref(),
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    ensure!(
        out_v3.to_dc_string()?.to_string() == "X",
        "Expected unpinned sentinel Dc 2608 at pin_v3 to output 'X'"
    );

    let pre_pin = 8_589_979_106u128;
    let pre_res = syntax_resolver_at_most_recent(pre_pin)?;
    let say_chars: Vec<DcChar> = "frozen".chars().map(DcChar::from).collect();
    let lit = encode_dc_string_literal(&say_chars);
    let mut pre_body = vec![DcChar::from_short(256), DcChar::from_short(258)];
    for ch in lit.to_dc_string()?.chars() {
        pre_body.push(ch);
    }
    pre_body.push(DcChar::from_short(259));
    let pre_doc = tokens_to_dcmstring(&pre_body);
    let quoted_pre = quote_doc_for_dc_2608(&pre_doc, &res_v3)?;
    let mut pinned_pre_on_v3 = vec![
        DC_RESOLVE_TO_PIN,
        DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        DcChar::from_u128(pre_pin),
        DC_CONVERT_DC_STRING_TO_WASM,
    ];
    pinned_pre_on_v3.extend(quoted_pre);
    let pre_wasm_chars = evaluator
        .eval_stream_splice(&pinned_pre_on_v3, &res_v3)?
        .context("Expected frozen floor pin Dc 2608 compilation on res_v3")?;
    let mut pre_wasm_str = DcString::new();
    for ch in pre_wasm_chars {
        pre_wasm_str.push(ch);
    }
    let compiled_pre = DcMstring::from_dc_str_with_policy_and_resolver(
        &pre_wasm_str,
        &DcProjectionPolicy::strict(),
        boot_res.as_ref(),
    )?;
    for backend in [
        DcWasmExecutionBackend::Auto,
        DcWasmExecutionBackend::ForceTinyWasm,
    ] {
        let out_pre = execute_compiled_dc_wasm_with_backend(
            &compiled_pre,
            &DcMstring::new(),
            Some(pre_pin),
            pre_res.as_ref(),
            boot_res.as_ref(),
            backend,
        )?;
        ensure!(
            out_pre.to_dc_string()?.to_string() == "frozen\n",
            "Expected pre-Dc-2608 floor pin output 'frozen\\n' under {backend:?}, got {:?}",
            out_pre.to_dc_string()?.to_string()
        );
    }

    Ok(())
}

#[crate::ctb_test]
fn test_cross_arch_golden_sha256_historic_pin_replay_digest() -> Result<()> {
    use sha2::{Digest, Sha256};

    ctb_wasm_substitutes::ensure_registered();
    let fixtures = load_all_replay_fixtures(&fixture_root_dir())?;
    let head_res = default_syntax_resolver();
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;

    let mut hasher = Sha256::new();
    let mut saw_pre_wasm = false;
    let mut saw_negative = false;
    let mut saw_binary = false;
    let mut saw_text_wasm = false;

    for fx in &fixtures {
        let is_pre = fx.meta.evaluation_mode == "pre_wasm_dcmixed_decode";
        let is_neg = fx.meta.expected_error_substring.is_some();
        let is_exec = matches!(
            fx.meta.evaluation_mode.as_str(),
            "direct_dc_wasm" | "navigator_stream_splice" | "dc_2608_wasm"
        );
        let is_bin =
            !is_neg && is_exec && fx.meta.binary_output_payload_hex.is_some();
        let is_txt =
            !is_neg && is_exec && fx.meta.binary_output_payload_hex.is_none();

        let take = (is_pre)
            || (is_neg && !saw_negative)
            || (is_bin && !saw_binary)
            || (is_txt && !saw_text_wasm);
        if !take {
            continue;
        }

        hasher.update(fx.commit_dir_name.as_bytes());
        hasher.update([0u8]);
        hasher.update(fx.meta.name.as_bytes());
        hasher.update([0u8]);
        hasher.update(fx.meta.pin.to_le_bytes());

        let doc = dcmm_to_dcmstring(&fx.doc_bytes)?.0;
        let input = dcmm_to_dcmstring(&fx.input_bytes)?.0;
        let pinned_res = syntax_resolver_at_most_recent(fx.meta.pin)?;
        let asm_res = wasm_assembly_resolver_for_pin(
            pinned_res.as_ref(),
            boot_res.as_ref(),
        );

        if let Some(ref want_err) = fx.meta.expected_error_substring {
            let mut call_tokens = vec![
                DC_RESOLVE_TO_PIN,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar::from_u128(fx.meta.pin),
                DC_CONVERT_DC_STRING_TO_WASM,
            ];
            call_tokens.extend(quote_doc_for_dc_2608(&doc, head_res.as_ref())?);
            let evaluator =
                SharedQuotaDcExpressionEvaluator::with_resource_limits(
                    high_budget_limits(),
                );
            let res = evaluator
                .eval_stream_splice(&call_tokens, head_res.as_ref())
                .and_then(|chars_opt| {
                    let chars =
                        chars_opt.context("Expected compiled Dc-WASM tokens")?;
                    let mut s = DcString::new();
                    for ch in chars {
                        s.push(ch);
                    }
                    let m = DcMstring::from_dc_str_with_policy_and_resolver(
                        &s,
                        &DcProjectionPolicy::strict(),
                        asm_res,
                    )?;
                    dcmstring_to_wasm_with_resolver(&m, asm_res)
                });
            let Err(err) = res else {
                bail!("Expected historic broken-pin error on {}", fx.meta.name);
            };
            ensure!(
                format!("{err:#}").contains(want_err),
                "Broken-pin error substring mismatch on {}",
                fx.meta.name
            );
            hasher.update([0xEE]);
            saw_negative = true;
            continue;
        }

        let want_out = fx
            .expected_output_bytes
            .as_deref()
            .context("Expected output.dcmm bytes")?;
        if is_pre {
            let decoded: DcMstring = doc.decode(&DcProjectionPolicy::strict())?;
            let decoded_bytes =
                fixture_output_bytes_for_expected(&decoded, want_out)?;
            ensure!(decoded_bytes.as_slice() == want_out, "Pre-WASM decode mismatch");
            // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
            let len_u64 = u64::try_from(decoded_bytes.len()).unwrap_or(0);
            hasher.update(len_u64.to_le_bytes());
            hasher.update(&decoded_bytes);
            saw_pre_wasm = true;
        } else {
            let mut call_tokens = vec![
                DC_RESOLVE_TO_PIN,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar::from_u128(fx.meta.pin),
                DC_CONVERT_DC_STRING_TO_WASM,
            ];
            call_tokens.extend(quote_doc_for_dc_2608(&doc, head_res.as_ref())?);
            let evaluator =
                SharedQuotaDcExpressionEvaluator::with_resource_limits(
                    high_budget_limits(),
                );
            let wasm_chars = evaluator
                .eval_stream_splice(&call_tokens, head_res.as_ref())?
                .context("Expected compiled Dc-WASM tokens")?;
            let mut wasm_str = DcString::new();
            for ch in wasm_chars {
                wasm_str.push(ch);
            }
            let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
                &wasm_str,
                &DcProjectionPolicy::strict(),
                asm_res,
            )?;
            for backend in [
                DcWasmExecutionBackend::Auto,
                DcWasmExecutionBackend::ForceTinyWasm,
            ] {
                let actual = execute_compiled_dc_wasm_with_backend(
                    &wasm_doc,
                    &input,
                    Some(fx.meta.pin),
                    pinned_res.as_ref(),
                    boot_res.as_ref(),
                    backend,
                )?;
                let actual_bytes =
                    fixture_output_bytes_for_expected(&actual, want_out)?;
                ensure!(
                    actual_bytes.as_slice() == want_out,
                    "Cross-arch pin replay mismatch under {backend:?} on {}",
                    fx.meta.name
                );
                // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
                let len_u64 = u64::try_from(actual_bytes.len()).unwrap_or(0);
                hasher.update(len_u64.to_le_bytes());
                hasher.update(&actual_bytes);
            }
            if is_bin {
                saw_binary = true;
            } else {
                saw_text_wasm = true;
            }
        }
    }

    ensure!(
        saw_pre_wasm && saw_negative && saw_binary && saw_text_wasm,
        "Expected all 4 representative historic pin categories in golden digest"
    );
    let digest_hex = encode_hex_bytes(&hasher.finalize());
    const EXPECTED_HISTORIC_PIN_SHA256: &str =
        "a49d6ded69210a960e18810caedf297f5de7ac5dba564eb0fca3db67c07ce69f";
    ensure!(
        digest_hex == EXPECTED_HISTORIC_PIN_SHA256,
        "Cross-arch historic pin SHA-256 golden mismatch: got {digest_hex}, expected {EXPECTED_HISTORIC_PIN_SHA256}"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_pinned_quota_instrumenter_ignores_head_plus_one_mutations() -> Result<()> {
    use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
    use ctb_formats_dcstring::syntax::{DatasetRuleResolver, default_syntax_resolver};
    use ctb_storage_minimal::shorthand::DcShorthand;

    let head_res = default_syntax_resolver();
    let head_sg = head_res
        .seed_graph()
        .context("Default resolver missing SeedGraphIndex")?;
    let head_wm = head_sg
        .system_block_most_recent_node_id()
        .context("Default SeedGraphIndex missing watermark")?;

    // Synthesize HEAD + 1 superseding `l8590058656` (`instrumentWasmModuleMailbox`)
    // with an empty/invalid decomposition, and verify a resolver pinned at `head_wm`
    // is completely insulated from the HEAD + 1 mutation.
    let mut mut_nodes = head_sg.nodes().to_vec();
    let mut mut_node = mut_nodes.last().cloned().context("empty nodes")?;
    mut_node.id = head_wm.saturating_add(1);
    mut_node.tokens = vec![
        DcShorthand::from_global_id(591), // Dc 591 "Supersedes"
        DcShorthand::from_global_id(8_590_060_136),
        DcShorthand::from_global_id(8_590_058_656),
    ];
    mut_nodes.push(mut_node);
    let mut_sg = std::sync::Arc::new(SeedGraphIndex::from_nodes(mut_nodes));
    let pinned_sg = std::sync::Arc::new(
        SeedGraphIndex::from_nodes_at_most_recent(
            mut_sg.nodes().to_vec(),
            head_wm,
        ),
    );
    let pinned_res = DatasetRuleResolver::from_seed_graph_arc(pinned_sg)?;

    let wat = r#"(module (memory (export "memory") 1) (func (export "step") (result i32) (i32.const 0)))"#;
    let raw_wasm = ctb_formats_dcstring::converters::wat::wat_to_dcmstring(wat)?;
    let raw_bytes = ctb_formats_dcstring::converters::wasm::dcmstring_to_wasm_with_resolver(
        &raw_wasm,
        head_res.as_ref(),
    )?;

    let head_inst = ctb_formats_dcstring::converters::wasm::instrument_wasm_module_bytes(&raw_bytes)?;
    let pinned_inst =
        ctb_formats_dcstring::converters::wasm::instrument_wasm_module_bytes_with_resolver(
            &raw_bytes,
            Some(&pinned_res),
        )?;
    ensure!(
        head_inst.wasm_bytes == pinned_inst.wasm_bytes,
        "Pinned quota instrumentation must stay bit-identical despite HEAD + 1 mutations"
    );
    Ok(())
}

fn build_raw_bytes_emitter_dc_wasm(payload: &[u8]) -> Result<DcMstring> {
    use std::fmt::Write as _;
    let mut stores = String::new();
    for (idx, &b) in payload.iter().enumerate() {
        let addr = 512usize.saturating_add(idx);
        let _ = writeln!(stores, "    (i32.store8 {addr} {b})");
    }
    let wat = format!(
        r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
{stores}    (i32.store 8 512)
    (i32.store 12 {})
    (i32.const 0)))"#,
        payload.len()
    );
    let shorthands = ctb_formats_dcstring::wat_to_dc_shorthands(&wat)?;
    let mut doc = DcMstring::new();
    for sh in shorthands {
        doc.push_char(DcChar::from_u128(sh.to_global_id()?));
    }
    Ok(doc)
}

#[crate::ctb_test]
fn test_direct_dc_1936_kernel_compiles_and_wraps_historic_dcmm2_fixtures()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    let head_res = default_syntax_resolver();
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;
    let limits = high_budget_limits();
    let root = fixture_root_dir();

    let all_fixtures = load_all_replay_fixtures(&root)?;

    for (commit_dir, case_name) in [
        ("20261114_d0b04de19", "p3_8589979364_head_stagel3_multi_arg_binary"),
        ("20261208_c7af5e185", "head_stager3_multi_arg_binary_fn"),
    ] {
        let fx = all_fixtures
            .iter()
            .find(|f| {
                f.commit_dir_name == commit_dir && f.meta.name == case_name
            })
            .with_context(|| {
                format!("Missing historic fixture {commit_dir}/{case_name}")
            })?;
        let meta = &fx.meta;
        let doc = dcmm_to_dcmstring(&fx.doc_bytes)?.0;
        let input = dcmm_to_dcmstring(&fx.input_bytes)?.0;
        let want_out = fx
            .expected_output_bytes
            .as_deref()
            .context("Expected output.dcmm bytes")?;
        let pinned_res = syntax_resolver_at_most_recent(meta.pin)?;

        for backend in [
            DcWasmExecutionBackend::Auto,
            DcWasmExecutionBackend::ForceTinyWasm,
        ] {
            let quota = SharedWasmTaskQuota::new(limits);
            let wrapped_wasm_doc = compile_doc_via_dc_1936_kernel_with_backend(
                &doc,
                Some(meta.pin),
                pinned_res.as_ref(),
                limits,
                quota.clone(),
                backend,
            )?;
            let asm_res = wasm_assembly_resolver_for_pin(
                pinned_res.as_ref(),
                boot_res.as_ref(),
            );
            let wasm_bytes =
                dcmstring_to_wasm_with_resolver(&wrapped_wasm_doc, asm_res)?;
            let mut guest =
                DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                    &wasm_bytes,
                    &input,
                    Some(meta.pin),
                    limits,
                    backend,
                )?
                .with_shared_task_quota(quota.clone())?;
            let actual = run_wasm_session_pure_with_graph_capabilities(
                &mut guest,
                pinned_res.as_ref(),
                Some(quota),
            )?;
            let actual_bytes =
                fixture_output_bytes_for_expected(&actual, &want_out)?;
            ensure!(
                actual_bytes == want_out,
                "Direct Dc 1936 execution mismatch ({backend:?}) on {commit_dir}/{case_name}"
            );
            if let Some(ref raw_hex) = meta.binary_output_payload_hex {
                verify_binary_output_chunk(&actual, raw_hex, case_name)?;
            }
        }
    }

    // Also run `compileDocumentWithNestedKernel` itself in pure TinyWasm bytecode
    // on a minimal pre-DcMixed3 guest to verify bytecode parity of the wrapper emitter.
    let pre_pin = 8_589_979_364u128;
    let pre_res = syntax_resolver_at_most_recent(pre_pin)?;
    let mut raw_dcmm2 = vec![0xF4, 0x90, 0x83, 0x8B, 0x00];
    raw_dcmm2.extend_from_slice(&3u128.to_be_bytes());
    raw_dcmm2.extend_from_slice(b"xyz");
    let guest_wasm_doc = build_raw_bytes_emitter_dc_wasm(&raw_dcmm2)?;
    let mut pinned_guest = DcMstring::new();
    pinned_guest.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    pinned_guest.push_char(DcChar::from_u128(pre_pin));
    append_dcmstr(&mut pinned_guest, &guest_wasm_doc)?;

    let entry_dc = resolve_kernel_entry_compile_dc(head_res.as_ref())?;
    let quota_tw = SharedWasmTaskQuota::new(limits);
    let mut tw_kernel_session =
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            entry_dc,
            &pinned_guest,
            head_res.as_ref(),
            limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
        .context("Expected TinyWasm session for compileDocumentWithNestedKernel")?
        .with_shared_task_quota(quota_tw.clone())?;
    let tw_wrapped = run_wasm_session_pure_with_graph_capabilities(
        &mut tw_kernel_session,
        head_res.as_ref(),
        Some(quota_tw),
    )?;
    let out_tw = execute_compiled_dc_wasm_with_backend(
        &tw_wrapped,
        &DcMstring::new(),
        Some(pre_pin),
        pre_res.as_ref(),
        boot_res.as_ref(),
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    verify_binary_output_chunk(&out_tw, "78797a", "tinywasm_kernel_entry")?;

    // And verify Stage 0 `Dc 1936` (`1936_dc_document_execution_kernel.wat`) cold-boot
    // delegation (`Dc 1936 -> kernelEntryDcs -> compileDocumentWithNestedKernel`) once.
    let dc_1936_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_DC_DOCUMENT_EXECUTION_KERNEL.to_u128()),
        head_res.as_ref(),
    )?;
    let head_wm = head_res
        .seed_graph()
        .and_then(SeedGraphIndex::system_block_most_recent_node_id);
    let quota_s0 = SharedWasmTaskQuota::new(limits);
    let mut s0_session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &dc_1936_wasm,
        &pinned_guest,
        head_wm,
        limits,
        DcWasmExecutionBackend::Auto,
    )?
    .with_shared_task_quota(quota_s0.clone())?;
    let s0_wrapped = run_wasm_session_pure_with_graph_capabilities(
        &mut s0_session,
        head_res.as_ref(),
        Some(quota_s0),
    )?;
    let out_s0 = execute_compiled_dc_wasm_with_backend(
        &s0_wrapped,
        &DcMstring::new(),
        Some(pre_pin),
        pre_res.as_ref(),
        boot_res.as_ref(),
        DcWasmExecutionBackend::Auto,
    )?;
    verify_binary_output_chunk(&out_s0, "78797a", "stage0_dc_1936_entry")?;
    Ok(())
}

#[crate::ctb_test]
fn test_dc_1936_pre_dcmixed3_wrapper_normalizes_types_0_2_3_and_escapes()
-> Result<()> {
    use sha2::{Digest, Sha256};

    ctb_wasm_substitutes::ensure_registered();
    let pre_pin = 8_589_979_364u128;
    let pre_res = syntax_resolver_at_most_recent(pre_pin)?;
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;

    // 1. Frame types 0 (raw), 2 (DcTF metadata), and 3 (SHA-256) in a single stream.
    let mut combined = Vec::new();
    // Type 0: b"raw"
    combined.extend_from_slice(&[0xF4, 0x90, 0x83, 0x8B, 0x00]);
    combined.extend_from_slice(&3u128.to_be_bytes());
    combined.extend_from_slice(b"raw");
    // Type 2: metadata `[Dc f203]` (`FormatId::U8` type tag) + data b"DATA"
    let fmt_u8_dc = DcChar::from_u128(DcShorthand::Format(203).to_global_id()?);
    let mut meta_dc_str = DcString::new();
    meta_dc_str.push(fmt_u8_dc);
    let meta_bytes = meta_dc_str.as_bytes();
    combined.extend_from_slice(&[0xF4, 0x90, 0x83, 0x8B, 0x02]);
    combined.extend_from_slice(&4u128.to_be_bytes());
    // Reason for fallback: 4-byte DcTF slice length always fits into u128.
    let meta_len_u128 = u128::try_from(meta_bytes.len()).unwrap_or(0);
    combined.extend_from_slice(&meta_len_u128.to_be_bytes());
    combined.extend_from_slice(meta_bytes);
    combined.extend_from_slice(b"DATA");
    // Type 3: SHA-256(b"abc") + data b"abc"
    let abc_sha: [u8; 32] = Sha256::digest(b"abc").into();
    combined.extend_from_slice(&[0xF4, 0x90, 0x83, 0x8B, 0x03]);
    combined.extend_from_slice(&3u128.to_be_bytes());
    combined.extend_from_slice(&abc_sha);
    combined.extend_from_slice(b"abc");

    let doc_types = build_raw_bytes_emitter_dc_wasm(&combined)?;
    for backend in [
        DcWasmExecutionBackend::Auto,
        DcWasmExecutionBackend::ForceTinyWasm,
    ] {
        let out = execute_compiled_dc_wasm_with_backend(
            &doc_types,
            &DcMstring::new(),
            Some(pre_pin),
            pre_res.as_ref(),
            boot_res.as_ref(),
            backend,
        )?;
        let chunks: Vec<_> = out.chunks().collect();
        ensure!(
            chunks.len() == 3,
            "Expected 3 binary chunks ({backend:?}), got {}",
            chunks.len()
        );
        match &chunks[0] {
            DcMixedChunk::Binary { data, sha256 } => {
                ensure!(*data == b"raw" && sha256.is_none());
            }
            other => bail!("Unexpected chunk 0: {other:?}"),
        }
        match &chunks[1] {
            DcMixedChunk::BinaryWithMetadata { metadata, data } => {
                let meta_chars: Vec<DcChar> = metadata.chars().collect();
                ensure!(meta_chars == vec![fmt_u8_dc] && *data == b"DATA");
            }
            other => bail!("Unexpected chunk 1: {other:?}"),
        }
        match &chunks[2] {
            DcMixedChunk::Binary { data, sha256 } => {
                ensure!(*data == b"abc" && *sha256 == Some(abc_sha));
            }
            other => bail!("Unexpected chunk 2: {other:?}"),
        }
    }

    // 2. Single `Dc 255` escape before `Dc 203` + `0x00` stays literal text, whereas
    //    double `Dc 255` + `Dc 255` before `Dc 203` + `0x00` normalizes the binary frame.
    let mut esc_payload = Vec::new();
    // Escaped Dc 203 followed by U+0000 ('\0'): must NOT be rewritten to 0x80.
    esc_payload.extend_from_slice(&[
        0xF4, 0x90, 0x83, 0xBF, // Dc 255
        0xF4, 0x90, 0x83, 0x8B, // Dc 203 (escaped literal)
        0x00,                   // U+0000 text char
    ]);
    // Double-escaped Dc 255 followed by an active Dc 203 + 0x00 binary frame b"ok".
    esc_payload.extend_from_slice(&[
        0xF4, 0x90, 0x83, 0xBF, // Dc 255
        0xF4, 0x90, 0x83, 0xBF, // Dc 255 (escaped literal)
        0xF4, 0x90, 0x83, 0x8B, // Dc 203 (active binary frame!)
        0x00,
    ]);
    esc_payload.extend_from_slice(&2u128.to_be_bytes());
    esc_payload.extend_from_slice(b"ok");

    let doc_esc = build_raw_bytes_emitter_dc_wasm(&esc_payload)?;
    let out_esc = execute_compiled_dc_wasm_with_backend(
        &doc_esc,
        &DcMstring::new(),
        Some(pre_pin),
        pre_res.as_ref(),
        boot_res.as_ref(),
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    let esc_chunks: Vec<_> = out_esc.chunks().collect();
    ensure!(esc_chunks.len() == 2, "Expected 1 text chunk + 1 binary chunk");
    match &esc_chunks[0] {
        DcMixedChunk::Text(s) => {
            let chars: Vec<DcChar> = s.chars().collect();
            ensure!(
                chars
                    == vec![
                        DC_ESCAPE,
                        DcChar::from_short(203),
                        DcChar::from('\0'),
                        DC_ESCAPE,
                        DC_ESCAPE,
                    ],
                "Unexpected escaped text prefix: {chars:?}"
            );
        }
        other => bail!("Expected Text chunk 0, got {other:?}"),
    }
    match &esc_chunks[1] {
        DcMixedChunk::Binary { data, .. } => ensure!(*data == b"ok"),
        other => bail!("Expected Binary chunk 1, got {other:?}"),
    }

    // 3. Retired legacy DcUtf text-encapsulation tags (1 and 4), reserved legacy
    //    follower bytes (< 0xF4, e.g. 5 or ASCII 'A'), and < 21-byte truncated
    //    Dc 203 + 0x00 frames must be rejected by the host mailbox decoder rather
    //    than silently parsed as literal Dc 203 + ASCII characters.
    for (bad_payload, want_err_substr) in [
        (
            vec![0xF4, 0x90, 0x83, 0x8B, 0x01],
            "Unsupported legacy DcMixed type 129",
        ),
        (
            vec![0xF4, 0x90, 0x83, 0x8B, 0x04],
            "Unsupported legacy DcMixed type 132",
        ),
        (
            vec![0xF4, 0x90, 0x83, 0x8B, 0x05],
            "Invalid encapsulation type 133",
        ),
        (
            vec![0xF4, 0x90, 0x83, 0x8B, b'A'],
            "Invalid encapsulation type 133",
        ),
        (
            vec![0xF4, 0x90, 0x83, 0x8B, 0x00, 0x00, 0x00],
            "Truncated encapsulation at offset",
        ),
    ] {
        let bad_doc = build_raw_bytes_emitter_dc_wasm(&bad_payload)?;
        let Err(err) = execute_compiled_dc_wasm_with_backend(
            &bad_doc,
            &DcMstring::new(),
            Some(pre_pin),
            pre_res.as_ref(),
            boot_res.as_ref(),
            DcWasmExecutionBackend::ForceTinyWasm,
        ) else {
            bail!(
                "Expected pre-DcMixed3 malformed/retired frame {bad_payload:02x?} to fail with '{want_err_substr}'"
            );
        };
        let err_msg = format!("{err:#}");
        ensure!(
            err_msg.contains(want_err_substr),
            "Expected '{want_err_substr}' for {bad_payload:02x?}, got '{err_msg}'"
        );
    }
    Ok(())
}

#[crate::ctb_test]
fn test_dc_1936_pre_dcmixed3_wrapper_normalizes_yield_frame_streaming()
-> Result<()> {
    use std::fmt::Write as _;

    ctb_wasm_substitutes::ensure_registered();
    let pre_pin = 8_589_979_364u128;
    let pre_res = syntax_resolver_at_most_recent(pre_pin)?;
    let boot_pin = kernel_pin_constant_u128("preDc2608BootstrapPin")?;
    let boot_res = syntax_resolver_at_most_recent(boot_pin)?;
    let limits = high_budget_limits();

    let mut frame1 = vec![0xF4, 0x90, 0x83, 0x8B, 0x00];
    frame1.extend_from_slice(&5u128.to_be_bytes());
    frame1.extend_from_slice(b"part1");
    let mut frame2 = vec![0xF4, 0x90, 0x83, 0x8B, 0x00];
    frame2.extend_from_slice(&5u128.to_be_bytes());
    frame2.extend_from_slice(b"part2");

    let mut s1 = String::new();
    for (idx, &b) in frame1.iter().enumerate() {
        let _ = writeln!(s1, "        (i32.store8 {} {b})", 512 + idx);
    }
    let mut s2 = String::new();
    for (idx, &b) in frame2.iter().enumerate() {
        let _ = writeln!(s2, "        (i32.store8 {} {b})", 640 + idx);
    }
    // Cell 64 tracks phase (0 -> yield frame1 with status 1; 1 -> complete frame2 with status 0).
    let wat = format!(
        r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
    (if (result i32) (i32.eqz (i32.load 64))
      (then
        (i32.store 64 1)
{s1}        (i32.store 8 512)
        (i32.store 12 {})
        (i32.const 1))
      (else
{s2}        (i32.store 8 640)
        (i32.store 12 {})
        (i32.const 0)))))"#,
        frame1.len(),
        frame2.len(),
    );
    let shorthands = ctb_formats_dcstring::wat_to_dc_shorthands(&wat)?;
    let mut raw_doc = DcMstring::new();
    for sh in shorthands {
        raw_doc.push_char(DcChar::from_u128(sh.to_global_id()?));
    }

    for backend in [
        DcWasmExecutionBackend::Auto,
        DcWasmExecutionBackend::ForceTinyWasm,
    ] {
        let quota = SharedWasmTaskQuota::new(limits);
        let wrapped = compile_doc_via_dc_1936_kernel_with_backend(
            &raw_doc,
            Some(pre_pin),
            pre_res.as_ref(),
            limits,
            quota,
            backend,
        )?;
        let asm_res =
            wasm_assembly_resolver_for_pin(pre_res.as_ref(), boot_res.as_ref());
        let wasm_bytes = dcmstring_to_wasm_with_resolver(&wrapped, asm_res)?;
        let mut session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &wasm_bytes,
                &DcMstring::new(),
                Some(pre_pin),
                limits,
                backend,
            )?;
        match session.step()? {
            WasmStepOutcome::YieldFrame(f1) => {
                verify_binary_output_chunk(&f1, "7061727431", "yield_part1")?;
            }
            other => bail!("Expected YieldFrame on step 1, got {other:?}"),
        }
        match session.step()? {
            WasmStepOutcome::Complete(f2) => {
                verify_binary_output_chunk(&f2, "7061727432", "complete_part2")?;
            }
            other => bail!("Expected Complete on step 2, got {other:?}"),
        }
    }
    Ok(())
}
