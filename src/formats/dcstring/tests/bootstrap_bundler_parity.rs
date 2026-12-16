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

//! Differential parity tests verifying Stage 0 `f1683` (`BundleStage1ForWasm`)
//! and Stage 1 `f1684` (`BundleStageRBootstrap`) against the reference StageR 3
//! bundler across pure Stage 1 and StageR 3 system routines.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use anyhow::{Context, Result, bail};
use ctb_formats_dcdata::SeedGraphIndex;
use ctb_formats_dcdata::dc::{
    DC_MINIMAL_SYSTEM_GRAPH_QUERY, DC_TYPE_STRING,
};
use ctb_formats_dcdata::stagel3::seed_linker::{
    build_entry_module_for_graph_routine_dc,
    build_stager_dcs_entry_module_for_graph_routine_dc,
    bundle_dc_module_dependencies, bundle_dc_module_for_wasm_converter,
    sl3_to_dc_tokens_with_seed_graph, sr3_to_dc_tokens_with_seed_graph,
};
use ctb_formats_dcdata::syntax::default_syntax_resolver;
use ctb_formats_dcstring::converters::wasm::{
    run_stage0_f1683_on_dcmstr, run_stage1_f1684_on_dcmstr,
};
use ctb_formats_dcstring::{DcChar, DcMstring};
use ctb_utilities::format_id::FormatId;
use std::sync::RwLock;

static BACKEND_MODE_LOCK: RwLock<()> = RwLock::new(());

fn tokens_to_dcmstring(tokens: &[DcChar]) -> DcMstring {
    let mut doc = DcMstring::new();
    for &ch in tokens {
        doc.push_char(ch);
    }
    doc
}

fn format_window(tokens: &[DcChar], center: usize) -> String {
    let start = center.saturating_sub(8);
    let end = center.saturating_add(12).min(tokens.len());
    let mut parts = Vec::new();
    for idx in start..end {
        if let Some(tok) = tokens.get(idx) {
            let marker = if idx == center { ">>" } else { "" };
            parts.push(format!("{marker}[{idx}]={}", tok.to_u128()));
        }
    }
    parts.join(" ")
}

fn assert_token_slices_match(
    label: &str,
    got: &[DcChar],
    expected: &[DcChar],
) -> Result<()> {
    let min_len = got.len().min(expected.len());
    for idx in 0..min_len {
        if got.get(idx) != expected.get(idx) {
            bail!(
                "{label}: token mismatch at index {idx} (got len={}, expected len={})\n  got:      {}\n  expected: {}",
                got.len(),
                expected.len(),
                format_window(got, idx),
                format_window(expected, idx),
            );
        }
    }
    if got.len() != expected.len() {
        bail!(
            "{label}: length mismatch at index {min_len} (got len={}, expected len={})\n  got:      {}\n  expected: {}",
            got.len(),
            expected.len(),
            format_window(got, min_len),
            format_window(expected, min_len),
        );
    }
    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_stage0_f1683_matches_reference_bundler_on_stage1_inputs() -> Result<()> {
    let _mode_guard = BACKEND_MODE_LOCK
        .read()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    let sg = SeedGraphIndex::shared()?;
    let res = default_syntax_resolver();

    let minimal_sl3 = "v/l/u8/step l/u8/input\n    /input.\n";
    let minimal_toks = sl3_to_dc_tokens_with_seed_graph(minimal_sl3, sg)?;
    let expected_min =
        bundle_dc_module_for_wasm_converter(&minimal_toks, sg, res.as_ref())?;
    let got_min: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&minimal_toks), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("minimal_sl3", &got_min, &expected_min)?;

    let math_sl3 = "use std/math: canAdd }.\nv/l/u8/step l/u8/input\n    if canAdd u32:1 u32:2 } /input /input.\n";
    let math_toks = sl3_to_dc_tokens_with_seed_graph(math_sl3, sg)?;
    let expected_math =
        bundle_dc_module_for_wasm_converter(&math_toks, sg, res.as_ref())?;
    let got_math: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&math_toks), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("math_sl3", &got_math, &expected_math)?;

    let f1681_dc = FormatId::StageR3ToStageL3
        .dc_char()
        .context("Missing FormatId::StageR3ToStageL3 DcChar")?;
    let f1681_entry = build_entry_module_for_graph_routine_dc(f1681_dc, sg)?;
    let expected_f1681 =
        bundle_dc_module_for_wasm_converter(&f1681_entry, sg, res.as_ref())?;
    let got_f1681: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&f1681_entry), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("f1681_entry", &got_f1681, &expected_f1681)?;

    let f1684_dc = FormatId::BundleStageRBootstrap
        .dc_char()
        .context("Missing FormatId::BundleStageRBootstrap DcChar")?;
    let f1684_entry = build_entry_module_for_graph_routine_dc(f1684_dc, sg)?;
    let expected_f1684 =
        bundle_dc_module_for_wasm_converter(&f1684_entry, sg, res.as_ref())?;
    let got_f1684: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&f1684_entry), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("f1684_entry", &got_f1684, &expected_f1684)?;

    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_stage1_f1684_matches_reference_bundler_on_stager_inputs() -> Result<()> {
    let _mode_guard = BACKEND_MODE_LOCK
        .read()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    let sg = SeedGraphIndex::shared()?;
    let res = default_syntax_resolver();

    let minimal_sr3 = "v/l/u8/step l/u8/input\n    /input.\n";
    let minimal_toks = sr3_to_dc_tokens_with_seed_graph(minimal_sr3, sg)?;
    let expected_min = bundle_dc_module_dependencies(&minimal_toks, sg)?;
    let got_min: Vec<DcChar> =
        run_stage1_f1684_on_dcmstr(&tokens_to_dcmstring(&minimal_toks), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("minimal_sr3", &got_min, &expected_min)?;

    let math_sr3 = "use std/math: canAdd }.\nv/l/u8/step l/u8/input\n    if canAdd u32:1 u32:2 } /input /input.\n";
    let math_toks = sr3_to_dc_tokens_with_seed_graph(math_sr3, sg)?;
    let expected_math = bundle_dc_module_dependencies(&math_toks, sg)?;
    let got_math: Vec<DcChar> =
        run_stage1_f1684_on_dcmstr(&tokens_to_dcmstring(&math_toks), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("math_sr3", &got_math, &expected_math)?;

    let dc1939_entry = build_stager_dcs_entry_module_for_graph_routine_dc(
        DC_MINIMAL_SYSTEM_GRAPH_QUERY,
        sg,
    )?;
    let expected_dc1939 = bundle_dc_module_dependencies(&dc1939_entry, sg)?;
    let req_dc1939 = [DC_TYPE_STRING, DC_MINIMAL_SYSTEM_GRAPH_QUERY];
    let got_dc1939: Vec<DcChar> =
        run_stage1_f1684_on_dcmstr(&tokens_to_dcmstring(&req_dc1939), res.as_ref())?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("dc1939_entry", &got_dc1939, &expected_dc1939)?;

    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_stage0_f1683_matches_on_full_history_seed_graph() -> Result<()> {
    use ctb_formats_dcdata::syntax::DatasetRuleResolver;
    use std::sync::Arc;

    let _mode_guard = BACKEND_MODE_LOCK
        .read()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    let hist_sg = SeedGraphIndex::shared_with_history()?;
    let hist_res = DatasetRuleResolver::from_seed_graph_arc(Arc::clone(hist_sg))?;

    let minimal_sl3 = "v/l/u8/step l/u8/input\n    /input.\n";
    let minimal_toks = sl3_to_dc_tokens_with_seed_graph(minimal_sl3, hist_sg)?;
    let expected_min =
        bundle_dc_module_for_wasm_converter(&minimal_toks, hist_sg, &hist_res)?;
    let got_min: Vec<DcChar> = run_stage0_f1683_on_dcmstr(
        &tokens_to_dcmstring(&minimal_toks),
        &hist_res,
    )?
    .to_dc_string()?
    .chars()
    .collect();
    assert_token_slices_match("hist_minimal_sl3", &got_min, &expected_min)?;

    let math_sl3 = "use std/math: canAdd }.\nv/l/u8/step l/u8/input\n    if canAdd u32:1 u32:2 } /input /input.\n";
    let math_toks = sl3_to_dc_tokens_with_seed_graph(math_sl3, hist_sg)?;
    let expected_math =
        bundle_dc_module_for_wasm_converter(&math_toks, hist_sg, &hist_res)?;
    let got_math: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&math_toks), &hist_res)?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("hist_math_sl3", &got_math, &expected_math)?;

    let f1684_dc = FormatId::BundleStageRBootstrap
        .dc_char()
        .context("Missing FormatId::BundleStageRBootstrap DcChar")?;
    let f1684_entry =
        build_entry_module_for_graph_routine_dc(f1684_dc, hist_sg)?;
    let expected_f1684 = bundle_dc_module_for_wasm_converter(
        &f1684_entry,
        hist_sg,
        &hist_res,
    )?;
    let got_f1684: Vec<DcChar> =
        run_stage0_f1683_on_dcmstr(&tokens_to_dcmstring(&f1684_entry), &hist_res)?
            .to_dc_string()?
            .chars()
            .collect();
    assert_token_slices_match("hist_f1684_entry", &got_f1684, &expected_f1684)?;

    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_stage1_f1684_compiles_under_force_tinywasm() -> Result<()> {
    use ctb_formats_dcstring::converters::wasm::with_force_tinywasm_backend_for_test;

    let _mode_guard = BACKEND_MODE_LOCK
        .write()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    with_force_tinywasm_backend_for_test(|| {
        let sg = SeedGraphIndex::shared()?;
        let res = default_syntax_resolver();
        let minimal_sr3 = "v/l/u8/step l/u8/input\n    /input.\n";
        let minimal_toks = sr3_to_dc_tokens_with_seed_graph(minimal_sr3, sg)?;
        let expected_min = bundle_dc_module_dependencies(&minimal_toks, sg)?;
        let got_min: Vec<DcChar> = run_stage1_f1684_on_dcmstr(
            &tokens_to_dcmstring(&minimal_toks),
            res.as_ref(),
        )?
        .to_dc_string()?
        .chars()
        .collect();
        assert_token_slices_match("force_tw_minimal_sr3", &got_min, &expected_min)
    })
}

#[ctb_utilities::ctb_test]
fn test_stage1_f1684_matches_on_full_history_seed_graph() -> Result<()> {
    use ctb_formats_dcdata::syntax::DatasetRuleResolver;
    use std::sync::Arc;

    let _mode_guard = BACKEND_MODE_LOCK
        .read()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    let hist_sg = SeedGraphIndex::shared_with_history()?;
    let hist_res = DatasetRuleResolver::from_seed_graph_arc(Arc::clone(hist_sg))?;

    let math_sr3 = "use std/math: canAdd }.\nv/l/u8/step l/u8/input\n    if canAdd u32:1 u32:2 } /input /input.\n";
    let math_toks = sr3_to_dc_tokens_with_seed_graph(math_sr3, hist_sg)?;
    let expected_math = bundle_dc_module_dependencies(&math_toks, hist_sg)?;
    let got_math: Vec<DcChar> = run_stage1_f1684_on_dcmstr(
        &tokens_to_dcmstring(&math_toks),
        &hist_res,
    )?
    .to_dc_string()?
    .chars()
    .collect();
    assert_token_slices_match("hist_math_sr3", &got_math, &expected_math)?;

    let dc1939_entry = build_stager_dcs_entry_module_for_graph_routine_dc(
        DC_MINIMAL_SYSTEM_GRAPH_QUERY,
        hist_sg,
    )?;
    let expected_dc1939 = bundle_dc_module_dependencies(&dc1939_entry, hist_sg)?;
    let req_dc1939 = [DC_TYPE_STRING, DC_MINIMAL_SYSTEM_GRAPH_QUERY];
    let got_dc1939: Vec<DcChar> = run_stage1_f1684_on_dcmstr(
        &tokens_to_dcmstring(&req_dc1939),
        &hist_res,
    )?
    .to_dc_string()?
    .chars()
    .collect();
    assert_token_slices_match("hist_dc1939_entry", &got_dc1939, &expected_dc1939)?;

    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_primary_bundler_entry_matches_reference_bundler_on_stager_compiler()
-> Result<()> {
    use ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota;

    let _mode_guard = BACKEND_MODE_LOCK
        .read()
        .map_err(|e| anyhow::anyhow!("BACKEND_MODE_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();
    let sg = SeedGraphIndex::shared()?;
    let res = default_syntax_resolver();

    let stager_exports = sg.resolve_stagel_namespace_exports(&[
        "std".to_string(),
        "formats".to_string(),
        "stager".to_string(),
        "compile_sl3_doc".to_string(),
    ])?;
    let sl3_sh = stager_exports
        .get("compileSl3DocToDcTokens")
        .and_then(|v| v.first())
        .copied()
        .context("Missing compileSl3DocToDcTokens")?;
    let sl3_dc = DcChar::from_u128(sl3_sh.to_global_id()?);

    let bundler_exports = sg.resolve_stagel_namespace_exports(&[
        "std".to_string(),
        "formats".to_string(),
        "dcstring".to_string(),
        "bundler_entry".to_string(),
    ])?;
    let entry_bundler_dc = DcChar::from_u128(
        bundler_exports
            .get("bundleRoutineEntryForWasmDcs")
            .and_then(|v| v.first())
            .context("Missing bundleRoutineEntryForWasmDcs")?
            .to_global_id()?,
    );

    let ref_entry =
        build_stager_dcs_entry_module_for_graph_routine_dc(sl3_dc, sg)?;
    let ref_bundled = bundle_dc_module_dependencies(&ref_entry, sg)?;
    let got_bundled_doc = run_graph_stager_dcs_routine_with_quota(
        entry_bundler_dc,
        &[DC_TYPE_STRING, sl3_dc],
        res.as_ref(),
        None,
    )?
    .context("Missing bundleRoutineEntryForWasmDcs decomposition")?;
    let got_bundled: Vec<DcChar> =
        got_bundled_doc.to_dc_string()?.chars().collect();
    assert_token_slices_match(
        "sl3_compiler_entry_bundle",
        &got_bundled,
        &ref_bundled,
    )?;

    Ok(())
}
