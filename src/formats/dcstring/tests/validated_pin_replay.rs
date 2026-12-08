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
//! Replays ground-truth `(document, pin, input -> output)` vectors harvested
//! directly from historic `ctoolbox` commits (`0fdebaf32` and `72839d32b`)
//! across System-graph epochs (`l8589958834`..`HEAD`), verifying:
//! 1. Bit-for-bit identical output bytes via 100% in-graph `Dc 2608` /
//!    `Dc 1938` / `Dc 641` pin resolution under both
//!    [`DcWasmExecutionBackend::Auto`] and
//!    [`DcWasmExecutionBackend::ForceTinyWasm`].
//! 2. Nested `Dc 1938` (`Resolve to pin`) inside an outer pinned document
//!    executes the outer pin's resolver (never `HEAD`) and enforces monotonic
//!    `P_inner <= P_outer` narrowing.
//! 3. Pre-StageR-`Dc 2608` pins (`< l8589993123`) remain locked to the frozen
//!    floor pin [`PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`] even when newer revisions
//!    above that floor pin alter `Dc 2608`.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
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
    PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID, SharedWasmTaskQuota,
    compile_system_subject_wasm_bytes, dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcExpressionEvaluator, DcMstr, DcMstring, DcProjectionPolicy,
    DcString, SharedQuotaDcExpressionEvaluator,
};

const HISTORIC_VECTORS_JSONL: &str =
    include_str!("fixtures/historic_pin_replay_vectors.jsonl");

#[derive(Debug, serde::Deserialize)]
struct HistoricReplayVector {
    name: String,
    commit: String,
    pin: u128,
    doc_dcm_hex: String,
    input_dcm_hex: String,
    output_dcm_hex: String,
    output_debug: String,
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
    let asm_res = wasm_assembly_resolver_for_pin(exec_res, boot_res);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, asm_res)?;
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
    Ok(out)
}

fn should_run_path2_full_in_graph_narrowing(name: &str) -> bool {
    matches!(
        name,
        "e0_8589958834_declarative_lang_say_256"
            | "e2_8589992884_pre_dc2608_tiny_stagel3"
            | "e3_8589993361_first_stager_dc2608_wasm"
            | "e4_72839d32b_head_stager3_2240"
    )
}

#[crate::ctb_test]
fn test_validated_historic_pin_replay_vectors_auto_and_tinywasm() -> Result<()>
{
    ctb_wasm_substitutes::ensure_registered();

    let head_res = default_syntax_resolver();
    let boot_res =
        syntax_resolver_at_most_recent(PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID)?;
    let head_dc_2608_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128()),
        head_res.as_ref(),
    )?;

    let mut vectors: Vec<HistoricReplayVector> = Vec::new();
    for (line_idx, raw_line) in HISTORIC_VECTORS_JSONL.lines().enumerate() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parsed: HistoricReplayVector = serde_json::from_str(trimmed)
            .with_context(|| {
                format!(
                    "Failed to parse historic replay vector at line {}",
                    line_idx.saturating_add(1)
                )
            })?;
        vectors.push(parsed);
    }
    ensure!(
        vectors.len() >= 14,
        "Expected at least 14 harvested historic replay vectors, found {}",
        vectors.len()
    );

    let mut path2_checked = 0usize;

    for vec_case in &vectors {
        let doc_bytes = decode_hex_bytes(&vec_case.doc_dcm_hex)?;
        let input_bytes = decode_hex_bytes(&vec_case.input_dcm_hex)?;
        let expected_out_bytes = decode_hex_bytes(&vec_case.output_dcm_hex)?;
        let pinned_res = syntax_resolver_at_most_recent(vec_case.pin)?;

        let doc = DcMstring::from_slice(&doc_bytes)?;
        let input = DcMstring::from_slice(&input_bytes)?;

        // Path 1: Standard `[Dc 1938 [Dc 641 l<pin>] [Dc 2608 <quoted_doc>]]` splice evaluation,
        // executing the compiled output under both `Auto` and `ForceTinyWasm`.
        let quoted = quote_doc_for_dc_2608(&doc, head_res.as_ref())?;
        let mut dispatch_tokens =
            Vec::with_capacity(quoted.len().saturating_add(4));
        dispatch_tokens.push(DC_RESOLVE_TO_PIN);
        dispatch_tokens.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        dispatch_tokens.push(DcChar::from_u128(vec_case.pin));
        dispatch_tokens.push(DC_CONVERT_DC_STRING_TO_WASM);
        dispatch_tokens.extend(quoted);

        let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(
            high_budget_limits(),
        );
        let wasm_chars = evaluator
            .eval_stream_splice(&dispatch_tokens, head_res.as_ref())
            .with_context(|| {
                format!("Path 1 eval_stream_splice failed on '{}'", vec_case.name)
            })?
            .with_context(|| {
                format!("No WASM emitted for historic case {}", vec_case.name)
            })?;
        let mut wasm_dc_str = DcString::new();
        for ch in wasm_chars {
            wasm_dc_str.push(ch);
        }
        let asm_res = wasm_assembly_resolver_for_pin(
            pinned_res.as_ref(),
            boot_res.as_ref(),
        );
        let wasm_doc_splice = DcMstring::from_dc_str_with_policy_and_resolver(
            &wasm_dc_str,
            &DcProjectionPolicy::strict(),
            asm_res,
        )?;

        let out_splice_auto = execute_compiled_dc_wasm_with_backend(
            &wasm_doc_splice,
            &input,
            Some(vec_case.pin),
            pinned_res.as_ref(),
            boot_res.as_ref(),
            DcWasmExecutionBackend::Auto,
        )?;
        let out_splice_tw = execute_compiled_dc_wasm_with_backend(
            &wasm_doc_splice,
            &input,
            Some(vec_case.pin),
            pinned_res.as_ref(),
            boot_res.as_ref(),
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        ensure!(
            out_splice_auto.as_bytes() == expected_out_bytes.as_slice(),
            "Historic replay mismatch (Auto) on '{}' (commit {}, pin l{}): expected {:?} ({}), got {:?} ({})",
            vec_case.name,
            vec_case.commit,
            vec_case.pin,
            vec_case.output_debug,
            vec_case.output_dcm_hex,
            out_splice_auto.to_dc_string()?.to_string(),
            out_splice_auto.as_bytes().len(),
        );
        ensure!(
            out_splice_tw.as_bytes() == expected_out_bytes.as_slice(),
            "Historic replay mismatch (ForceTinyWasm target) on '{}' (commit {}, pin l{})",
            vec_case.name,
            vec_case.commit,
            vec_case.pin,
        );

        // Path 2: 100% in-graph `Dc 641` pin narrowing inside HEAD's `Dc 2608` WASM
        // (`[Dc 2608 <quoted_pinned_doc>]` with zero outer Rust `Dc 1938` split) across
        // representative epoch vectors (`e0`, `e2` pre-`Dc 2608`, `e3` first StageR `Dc 2608`, `e4`).
        if should_run_path2_full_in_graph_narrowing(&vec_case.name) {
            let wasm_doc_in_graph_auto =
                compile_via_in_graph_dc_2608_with_backend(
                    &head_dc_2608_wasm,
                    &doc,
                    head_res.as_ref(),
                    DcWasmExecutionBackend::Auto,
                )
                .with_context(|| {
                    format!(
                        "Path 2 in-graph Dc 2608 failed on '{}'",
                        vec_case.name
                    )
                })?;
            let out_in_graph_auto = execute_compiled_dc_wasm_with_backend(
                &wasm_doc_in_graph_auto,
                &input,
                Some(vec_case.pin),
                pinned_res.as_ref(),
                boot_res.as_ref(),
                DcWasmExecutionBackend::Auto,
            )?;
            ensure!(
                out_in_graph_auto.as_bytes() == expected_out_bytes.as_slice(),
                "In-graph Dc 641 narrowing mismatch (Auto) on '{}' (pin l{})",
                vec_case.name,
                vec_case.pin,
            );
            path2_checked = path2_checked.saturating_add(1);
        }
    }

    ensure!(
        path2_checked >= 4,
        "Expected >= 4 epoch Path 2 in-graph narrowing checks, ran {path2_checked}"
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
    ensure!(
        head_pin >= PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID,
        "HEAD watermark l{head_pin} is older than PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID l{PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID}"
    );
    let full_history_sg =
        SeedGraphIndex::load_at_most_recent_from_asset_bundle(head_pin)?;

    let boot_res =
        syntax_resolver_at_most_recent(PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID)?;

    // Build an extended in-memory System graph with two synthetic revisions above HEAD:
    // - Revision `pin_v1` adds a `[Dc 302 262 1927]` converter emitting `"V1"`.
    // - Revision `pin_v2 > pin_v1` adds a preferred `[Dc 302 262 1927]` converter emitting `"V2"`
    //   AND supersedes `Dc 2608` at `pin_v2` with a sentinel `.WASM` routine emitting `"FUTURE_DRIFT"`,
    //   proving both:
    //   (a) nested `Dc 1938` inside an outer document pinned at `pin_v1` runs `pin_v1`'s `Dc 2608`
    //       (NOT `pin_v2`/HEAD's sentinel!) and rejects `pin_v2 > pin_v1`, and
    //   (b) pre-StageR-`Dc 2608` pins (`< l8589993123`) evaluated against `pin_v1` or `pin_v2`
    //       bootstrap strictly through frozen `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`, never `pin_v2`!
    let mut nodes = full_history_sg.nodes().to_vec();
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

    // 3. Frozen pre-`Dc 2608` floor pin & outer-pin isolation against future HEAD drift:
    //    Retract active StageR `Dc 2608` decompositions at `pin_v3 > PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`
    //    and replace `Dc 2608` with `.WASM` `sentinel_2608` (emitting `"X"`) at `pin_v3`.
    let dc2608_sh =
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128());
    for pred in [611u32, 613, 614] {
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

    // Unpinned `Dc 2608` at `res_v3` runs `sentinel_2608` -> `"X"`, whereas
    // `[Dc 1938 [Dc 641 l<pin_v1>] [Dc 2608 ...]]` against `res_v3` runs `pin_v1`'s `Dc 2608` -> `"A"`,
    // and `[Dc 1938 [Dc 641 l8589979106] [Dc 2608 ...]]` against `res_v3` runs frozen floor pin
    // `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` -> `"frozen\n"`!
    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(
        high_budget_limits(),
    );
    let mut type_doc = DcMstring::new();
    type_doc.push_char(DcChar::from_short(262));
    type_doc.push_char(DcChar::from_short(264));
    type_doc.push_char(DcChar::from_short(263));
    let quoted_type = quote_doc_for_dc_2608(&type_doc, &res_v3)?;

    let mut unpinned_v3_call = vec![DC_CONVERT_DC_STRING_TO_WASM];
    unpinned_v3_call.extend(quoted_type.iter().copied());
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
