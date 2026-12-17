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

//! Unit and workspace parity tests for the in-graph `Dc 1942` test runner.

#![allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
use super::*;
use crate::stagel3::dc_tokens::sl3_to_dc_tokens;
use crate::stagel3::eval::run_module_inline_tests;
use crate::stagel3::parser::parse_module;
use crate::stagel3::seed_linker::{
    bundle_dc_module_for_wasm_converter, sl3_to_dc_tokens_with_seed_graph,
};
use crate::stagel3::validator::{ModuleInput, parse_and_validate_workspace};
use ctb_formats_dcdata::DcShorthand;
use ctb_formats_dcdata::stagel_dc_alloc::{
    DiscoveredStagelFile, reconcile_stagel_and_csv_in_memory,
};
use ctb_formats_dcdata::wat::{ImplStage, wat_to_dc_shorthands};
use ctb_formats_dcstring::DcMstr;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmSession, WasmStepOutcome, dcmstring_to_wasm,
    expand_graph_wasm_shorthands_to_dcmstring,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn load_stagel3_to_wasm_bytes() -> &'static [u8] {
    static BYTES: OnceLock<Vec<u8>> = OnceLock::new();
    BYTES.get_or_init(|| {
        let wat_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../dcdata/data-src/stage_0_impls/f1680_stagel3_to_wasm.wat",
        );
        let wat_src = std::fs::read_to_string(&wat_path)
            .expect("Failed to read f1680_stagel3_to_wasm.wat");
        let shorthands: Vec<DcShorthand> = wat_to_dc_shorthands(&wat_src)
            .expect("wat_to_dc_shorthands failed on f1680_stagel3_to_wasm.wat");
        let resolver = default_syntax_resolver();
        let compiler_dc_wasm = expand_graph_wasm_shorthands_to_dcmstring(
            &shorthands,
            resolver.as_ref(),
        )
        .expect("expand_graph_wasm_shorthands_to_dcmstring failed");
        dcmstring_to_wasm(&compiler_dc_wasm)
            .expect("dcmstring_to_wasm failed on f1680_stagel3_to_wasm.wat")
    })
}

fn compile_dc_tokens_via_wat_compiler(
    raw_tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    let bundled = bundle_dc_module_for_wasm_converter(
        raw_tokens,
        seed_graph,
        resolver.as_ref(),
    )?;
    let mut input_doc = DcMstring::new();
    for tok in bundled {
        input_doc.push_char(tok);
    }
    let limits = DcWasmResourceLimits {
        max_instructions_per_step: 200_000_000,
        max_memory_pages: 256,
        max_step_output_bytes: 16 * 1024 * 1024,
        max_session_output_bytes: 16 * 1024 * 1024,
        ..DcWasmResourceLimits::default()
    };
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        load_stagel3_to_wasm_bytes(),
        &input_doc,
        None,
        limits,
    )?;
    match session.step()? {
        WasmStepOutcome::Complete(doc) => Ok(doc),
        other => bail!("Unexpected converter step outcome: {other:?}"),
    }
}

fn run_target_with_capabilities(
    wasm_doc: &DcMstr,
    input: &DcMstr,
) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;
    let limits = DcWasmResourceLimits {
        max_instructions_per_step: 200_000_000,
        max_memory_pages: 256,
        ..DcWasmResourceLimits::default()
    };
    let quota = SharedWasmTaskQuota::new(limits);
    let mut session = DcWasmSession::from_dc_wasm_with_limits(
        wasm_doc,
        input,
        sg.system_block_most_recent_node_id(),
        resolver.as_ref(),
        limits,
    )?;
    session.set_shared_task_quota(quota.clone())?;
    ctb_formats_dcstring::converters::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver.as_ref(),
        Some(quota),
    )
}

#[crate::ctb_test]
fn test_in_graph_dc_1942_stagel_ops_traps_captures_and_tail_calls() -> Result<()>
{
    let src = r#"
v/u8/addU8 u8/lhs u8/rhs
    test ok
        in u8:200 u8:55
        out u8:255.
    test overflow
        in u8:200 u8:56
        out fault.
    add u8/lhs u8/rhs.

v/i32/remI32 i32/lhs i32/rhs
    test ok
        in i32:-17 i32:5
        out i32:-2.
    test divZero
        in i32:10 i32:0
        out fault.
    test minMinusOne
        in i32:-2147483648 i32:-1
        out fault.
    rem i32/lhs i32/rhs.

v/l/u8/buildBytes u8/tag
    test ok
        in u8:64
        out b"@Hi!".
    let buf/u8/buf1 bufNew u8: u64:2.
    bufPush buf/u8/buf1 u8/tag.
    bufExtend buf/u8/buf1 b"hi".
    bufSet buf/u8/buf1 u64:1 u8:72.
    let l/u8/frozen bufFreeze buf/u8/buf1.
    concat slice l/u8/frozen u64:0 len l/u8/frozen } } b"!".

v/u8/mutateAfterFreeze
    test frozenPushTraps
        in.
        out fault.
    let buf/u8/buf2 bufFill u8:1 u64:3.
    let l/u8/frozen bufFreeze buf/u8/buf2.
    bufPush buf/u8/buf2 u8:2.
    get l/u8/frozen u64:0.

v/i32/sharedMutableCapture i32/start
    test sharedCell
        in i32:10
        out i32:44.
    let i32/acc i32/start.
    const v/void/bump i32/delta } set i32/acc add i32/acc i32/delta.
    const v/i32/readTwice } add i32/acc i32/acc.
    bump i32:5.
    bump i32:7.
    readTwice.

v/u64/selfTailSum u64/n u64/acc
    test sum50k
        in u64:50000 u64:0
        out u64:1250025000.
    if eq u64/n u64:0
        u64/acc.
    else
        selfTailSum sub u64/n u64:1 } add u64/acc u64/n.
"#;
    let eval_rep = run_module_inline_tests(src)?;
    let eval_passed = eval_rep.ensure_all_passed()?;

    let wasm_rep = run_sl3_inline_tests_wasm(src, WasmTestConfig::default())?;
    let wasm_passed = wasm_rep.ensure_all_passed()?;
    ensure!(wasm_passed == eval_passed, "WASM passed count mismatch");

    let tokens = sl3_to_dc_tokens(src)?;
    let tok_rep =
        run_dc_tokens_inline_tests_wasm(&tokens, WasmTestConfig::default())?;
    ensure!(tok_rep.ensure_all_passed()? == eval_passed);
    Ok(())
}

#[crate::ctb_test]
fn test_in_graph_dc_1942_stager3_workspace_and_decoupled_system_graph_suite()
-> Result<()> {
    let sr3_src = r#"ns demo/sr_runner.
use std/dcs: classifyDc dcKind }.

pub struct pairBox: u32/lo u32/hi.

pub v/result/u32/sumPair pairBox/p
    test sumsNamedStructAndDcKind
        in structNew pairBox: lo: u32:19 hi: u32:23 }
        out result/u32:ok u32:42
    match classifyDc dc:256
        case short u32/_sid: add field /p lo: } field /p hi:.
        else result/u32:err error:parseFailure.
"#;
    let sr_rep =
        run_sr3_inline_tests_wasm(sr3_src, WasmTestConfig::default())
            .context("during run_sr3_inline_tests_wasm(sr3_src)")?;
    ensure!(sr_rep.ensure_all_passed()? == 1);

    let math_mod = r#"ns demo/math.
pub i32/baseVal i32:10.
pub i32/scaleVal mul i32/baseVal i32:3.

pub dc/1936 v/i32/scaleAdd i32/x i32/y
    test baseCase
        in i32:2 i32:5
        out i32:65.
    add mul i32/x i32/scaleVal } i32/y.
"#;
    let app_mod = r#"ns demo/app.
use demo/math: baseVal dc/1936 as scaleFn ::.

pub v/i32/compute i32/valIn
    test importedCall
        in i32:4
        out i32:130.
    scaleFn i32/valIn i32/baseVal.
"#;
    let ws = parse_and_validate_workspace(&[
        ModuleInput {
            source_path: Some("demo/math.sl3"),
            source: math_mod,
        },
        ModuleInput {
            source_path: Some("demo/app.sl3"),
            source: app_mod,
        },
    ])?;
    let ws_rep =
        run_workspace_inline_tests_wasm(&ws, WasmTestConfig::default())
            .context("during run_workspace_inline_tests_wasm(&ws)")?;
    ensure!(ws_rep.ensure_all_passed()? == 2);

    // Execute decoupled `Dc 1942 "Routine test suite"` node from the live System
    // graph (`std/dcs::classifyDc` `l8589987648`, 5 cases).
    let classify_dc = DcChar::from_u128(8_589_987_648);
    let graph_rep =
        run_graph_routine_test_suite_wasm(classify_dc, WasmTestConfig::default())
            .context("during run_graph_routine_test_suite_wasm(classify_dc)")?;
    ensure!(
        graph_rep.ensure_all_passed()? == 5,
        "Expected 5 passing Dc 1942 cases on std/dcs::classifyDc, got {}",
        graph_rep.passed_count
    );
    Ok(())
}

#[crate::ctb_test]
fn test_in_graph_seed_graph_pin_supersession_retraction_and_self_hosted_checks()
-> Result<()> {
    let scripts = BTreeSet::new();
    let v1_lib_src = concat!(
        "ns demo/ver.\n\n",
        "v/u32/privScale u32/x } mul u32/x u32:2.\n\n",
        "pub v/u32/versioned u32/x } add privScale u32/x } u32:10.\n\n",
        "pub v/u32/doomed u32/x } add u32/x u32:7.\n",
    );
    let mut files = vec![DiscoveredStagelFile {
        stage: ImplStage::Stage1,
        disk_path: PathBuf::from("demo/ver.sl3"),
        repo_rel_path:
            "src/formats/dcdata/data-src/stage_1_impls/demo/ver.sl3".to_owned(),
        psr4_rel_path: "demo/ver.sl3".to_owned(),
        raw_bytes: v1_lib_src.as_bytes().to_vec(),
        source: v1_lib_src.to_owned(),
    }];
    let (nodes_v1, _, _) = reconcile_stagel_and_csv_in_memory(
        Vec::new(),
        &mut files,
        &[],
        &[],
        &scripts,
        None,
    )?;
    let idx_v1 = SeedGraphIndex::from_nodes(nodes_v1.clone());
    let pin_v1 = idx_v1
        .system_block_most_recent_node_id()
        .context("Expected pin_v1")?;

    let mut kept_lines = Vec::new();
    let lines: Vec<&str> = files[0].source.lines().collect();
    let mut idx = 0usize;
    while idx < lines.len() {
        if idx + 1 < lines.len()
            && lines[idx].starts_with(": @dc ")
            && lines[idx + 1].contains("v/u32/doomed")
        {
            idx += 2;
            continue;
        }
        kept_lines.push(lines[idx]);
        idx += 1;
    }
    let v2_lib_src = kept_lines.join("\n").replace("u32:10.", "u32:90.");
    files[0].source = format!("{v2_lib_src}\n");
    files[0].raw_bytes = files[0].source.as_bytes().to_vec();

    let (nodes_head, _, _) = reconcile_stagel_and_csv_in_memory(
        nodes_v1,
        &mut files,
        &[],
        &[],
        &scripts,
        None,
    )?;
    let idx_pinned_at_v1 =
        SeedGraphIndex::from_nodes_at_most_recent(nodes_head.clone(), pin_v1);
    let idx_head = SeedGraphIndex::from_nodes(nodes_head);

    let caller_v1_expect = r#"
use demo/ver: versioned doomed ::.

v/u32/checkV1 u32/x
    test v1Behavior
        in u32:5
        out u32:32.
    add versioned u32/x } doomed u32/x.
"#;
    let rep_pinned = run_sl3_inline_tests_wasm_with_seed_graph(
        caller_v1_expect,
        &idx_pinned_at_v1,
        WasmTestConfig::default(),
    )?;
    ensure!(rep_pinned.ensure_all_passed()? == 1);
    ensure!(
        run_sl3_inline_tests_wasm_with_seed_graph(
            caller_v1_expect,
            &idx_head,
            WasmTestConfig::default(),
        )
        .is_err()
    );

    let caller_v2_expect = r#"
use demo/ver: versioned ::.

v/u32/checkV2 u32/x
    test v2Behavior
        in u32:5
        out u32:100.
    versioned u32/x.
"#;
    let rep_head = run_sl3_inline_tests_wasm_with_seed_graph(
        caller_v2_expect,
        &idx_head,
        WasmTestConfig::default(),
    )?;
    ensure!(rep_head.ensure_all_passed()? == 1);

    // Self-hosted `f1680_stagel3_to_wasm.wat` compile-time safety & Dc 2616 capability yield.
    let sg = SeedGraphIndex::shared()?;
    for bad_sl3 in [
        "struct bad: bad.\nv/i32/main :: i32:0.\n",
        "ns bad/mod.\npub struct leak: buf/u8 u32.\n",
        "const i32/valA /valB.\nconst i32/valB /valA.\nv/i32/main :: /valA.\n",
    ] {
        let ast = parse_module(bad_sl3)?;
        let raw_toks = encode_module_to_dc_tokens(&ast)?;
        ensure!(compile_dc_tokens_via_wat_compiler(&raw_toks, sg).is_err());
    }

    let wm = sg
        .system_block_most_recent_node_id()
        .context("Expected non-empty seed graph watermark")?;
    let cap_sl3 = concat!(
        "ns app/cap_sl3.\n",
        "pub v/l/u8/step l/u8/input :: requestCapability /input.\n",
    );
    let mut cap_in = DcMstring::new();
    cap_in.push_char(ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
    cap_in.push_char(
        ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
    );
    cap_in.push_char(ctb_formats_dcdata::dc::DC_WILDCARD_PATTERN);
    let mut expected_out = DcMstring::new();
    expected_out.push_char(
        ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
    );
    expected_out.push_char(DcChar::from_u128(wm));
    let cap_toks = sl3_to_dc_tokens_with_seed_graph(cap_sl3, sg)?;
    let cap_wasm = compile_dc_tokens_via_wat_compiler(&cap_toks, sg)?;
    let cap_out = run_target_with_capabilities(&cap_wasm, &cap_in)?;
    ensure!(cap_out == expected_out);
    Ok(())
}
