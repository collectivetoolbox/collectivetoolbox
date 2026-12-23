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

//! Differential parity integration tests verifying bit-for-bit identical
//! outputs, V2 instruction counts, quota interruption ordinals/costs, and
//! Option B capability requests between native substitutes (`Auto`) and
//! `ForceTinyWasm` across `Dc 1936`, `Dc f1680`, `Dc f1681`, `Dc 2608`, and
//! `Dc 641` custom-section fallback.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use anyhow::{Context, Result, bail, ensure};
use ctb_formats_dcdata::DcShorthand;
use ctb_formats_dcdata::SeedGraphIndex;
use ctb_formats_dcdata::dc::{
    DC_BEGIN_IDENTIFIER, DC_BEGIN_LITERAL,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BEGIN_TYPE_DEF,
    DC_CONVERT_DC_STRING_TO_WASM, DC_DC_DOCUMENT_EXECUTION_KERNEL,
    DC_END_IDENTIFIER, DC_END_LITERAL, DC_END_SINGLE_LINE_COMMENT,
    DC_END_TYPE_DEF, DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_TYPE_STRING,
};
use ctb_formats_dcdata::seed_graph::{
    SystemWasmSubstituteTargetKind, discover_graph_wasm_substitute_snapshots,
    discover_graph_wasm_substitute_snapshots_filtered_since,
};
use ctb_formats_dcdata::stagel3::seed_linker::{
    bundle_dc_module_dependencies, bundle_dc_module_for_wasm_converter,
    sl3_to_dc_tokens_with_seed_graph, sr3_to_dc_tokens_with_seed_graph,
};
use ctb_formats_dcdata::syntax::{SyntaxRuleResolver, default_syntax_resolver};
use ctb_formats_dcstring::converters::encode_dc_string_literal;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    SharedWasmTaskQuota, WASM_RESOURCE_ACCOUNTING_VERSION,
    WasmResourceInterruption, WasmStepOutcome,
    compile_graph_substitute_snapshot_wasm_bytes,
    compile_system_subject_wasm_bytes, dcstring_to_wasm_with_resolver,
    instantiate_graph_computable_dc_document_session_with_limits_and_backend,
    instantiate_graph_stager_dcs_routine_session_with_limits_and_backend,
};
use ctb_formats_dcstring::converters::wasm_capabilities::eval_pure_graph_capability_request;
use ctb_formats_dcstring::{DcChar, DcMstr, DcMstring};

fn tokens_to_dcmstring(tokens: &[DcChar]) -> DcMstring {
    let mut doc = DcMstring::new();
    for &ch in tokens {
        doc.push_char(ch);
    }
    doc
}

fn bytes_to_dcmstring(bytes: &[u8]) -> DcMstring {
    let mut doc = DcMstring::new();
    for &b in bytes {
        doc.push_char(DcChar::from_u128(u128::from(b)));
    }
    doc
}

fn create_pair_sessions(
    wasm_bytes: &[u8],
    input: &DcMstr,
    limits: DcWasmResourceLimits,
) -> Result<(DcWasmSession, DcWasmSession)> {
    ctb_wasm_substitutes::ensure_registered();
    let s_auto = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        wasm_bytes,
        input,
        None,
        limits,
        DcWasmExecutionBackend::Auto,
    )?;
    ensure!(
        s_auto.used_native_substitute(),
        "Expected DcWasmExecutionBackend::Auto to hit registered native substitute"
    );
    let s_tw = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        wasm_bytes,
        input,
        None,
        limits,
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    ensure!(
        !s_tw.used_native_substitute(),
        "Expected DcWasmExecutionBackend::ForceTinyWasm to bypass native substitute"
    );
    Ok((s_auto, s_tw))
}

fn drive_pure_session_with_capabilities(
    session: &mut DcWasmSession,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
) -> Result<(DcMstring, Vec<DcMstring>)> {
    let mut caps = Vec::new();
    let cap_quota = SharedWasmTaskQuota::new(limits);
    loop {
        match session.step()? {
            WasmStepOutcome::Complete(out) => return Ok((out, caps)),
            WasmStepOutcome::YieldFrame(_) => {
                bail!("Unexpected YieldFrame in converter or kernel session");
            }
            WasmStepOutcome::RequestCapability(req) => {
                let resp = eval_pure_graph_capability_request(
                    &req,
                    resolver,
                    Some(cap_quota.clone()),
                    0,
                )?;
                caps.push(req);
                session.provide_capability_response(&resp)?;
            }
        }
    }
}

fn run_single_complete_step(session: &mut DcWasmSession) -> Result<DcMstring> {
    match session.step()? {
        WasmStepOutcome::Complete(out) => Ok(out),
        other => bail!("Expected WasmStepOutcome::Complete, got {other:?}"),
    }
}

#[crate::ctb_test]
fn test_substitute_parity_dc_1936_and_dc_641_fallback() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let dc_1936_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_DC_DOCUMENT_EXECUTION_KERNEL.to_u128()),
        resolver.as_ref(),
    )?;
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(5_000_000)
        .with_max_memory_pages(64)
        .with_max_step_output_bytes(1024 * 1024)
        .with_max_session_output_bytes(2 * 1024 * 1024);

    let custom_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(2_000_000);
    let empty_input = DcMstring::new();
    let valid_cfg_input =
        ctb_formats_dcstring::DcResourceLimitsRecord::from(&custom_limits)
            .to_dcmstring()?;
    for valid_input in [&empty_input, &valid_cfg_input] {
        let (mut s_auto, mut s_tw) =
            create_pair_sessions(&dc_1936_wasm, valid_input, limits)?;
        let out_auto = run_single_complete_step(&mut s_auto)?;
        let out_tw = run_single_complete_step(&mut s_tw)?;
        ensure!(out_auto == out_tw, "Dc 1936 output mismatch");
        ensure!(
            s_auto.total_instructions_executed()
                == s_tw.total_instructions_executed(),
            "Dc 1936 instruction count mismatch: {} vs {}",
            s_auto.total_instructions_executed(),
            s_tw.total_instructions_executed()
        );
    }

    // Invalid truncated semantic resource-limits input must trap on both backends.
    let invalid_cfg_input =
        tokens_to_dcmstring(&[DcChar::from_short(1968), DcChar::from_short(1970)]);
    let (mut s_bad_auto, mut s_bad_tw) =
        create_pair_sessions(&dc_1936_wasm, &invalid_cfg_input, limits)?;
    ensure!(
        s_bad_auto.step().is_err(),
        "Expected Dc 1936 Auto to reject invalid short config"
    );
    ensure!(
        s_bad_tw.step().is_err(),
        "Expected Dc 1936 ForceTinyWasm to reject invalid short config"
    );

    // Non-config document input enters the Stage 0 -> kernelEntryDcs cold-boot
    // path with identical capability request and instruction count on both backends.
    let doc_probe_input = bytes_to_dcmstring(b"bad");
    let (mut s_doc_auto, mut s_doc_tw) =
        create_pair_sessions(&dc_1936_wasm, &doc_probe_input, limits)?;
    ensure!(
        s_doc_auto.step()? == s_doc_tw.step()?
            && s_doc_auto.total_instructions_executed()
                == s_doc_tw.total_instructions_executed(),
        "Expected Dc 1936 cold-boot first step parity across Auto and ForceTinyWasm"
    );

    // Append a valid WASM custom section ("pin" -> b"old") simulating a Dc 641
    // pin mismatch against HEAD's substitute table: Auto must fall back to tinywasm.
    let mut modified_wasm = dc_1936_wasm;
    modified_wasm.extend_from_slice(&[
        0x00, 0x07, 0x03, b'p', b'i', b'n', b'o', b'l', b'd',
    ]);
    let mut s_miss = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &modified_wasm,
        &valid_cfg_input,
        None,
        limits,
        DcWasmExecutionBackend::Auto,
    )?;
    ensure!(
        !s_miss.used_native_substitute(),
        "Modified Dc 1936 bytes must miss substitute registry and fall back to tinywasm"
    );
    let out_miss = run_single_complete_step(&mut s_miss)?;
    let (mut s_ref, _) = create_pair_sessions(
        &modified_wasm[..modified_wasm.len().saturating_sub(9)],
        &valid_cfg_input,
        limits,
    )?;
    let out_ref = run_single_complete_step(&mut s_ref)?;
    ensure!(
        out_miss == out_ref,
        "Dc 641 fallback output differed from native substitute"
    );
    ensure!(
        s_miss.total_instructions_executed()
            == s_ref.total_instructions_executed(),
        "Dc 641 fallback instruction count differed from native substitute"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_substitute_parity_f1680_and_tight_quota_resume() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;
    let f1680_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::Format(1680),
        resolver.as_ref(),
    )?;

    let sl3_src = "v/l/u8/step l/u8/input :: concat b\"ok:\" /input.\n";
    let entry_tokens = sl3_to_dc_tokens_with_seed_graph(sl3_src, sg)?;
    let bundled = bundle_dc_module_for_wasm_converter(
        &entry_tokens,
        sg,
        resolver.as_ref(),
    )?;
    let input_doc = tokens_to_dcmstring(&bundled);

    let full_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50_000_000)
        .with_max_memory_pages(512)
        .with_max_step_output_bytes(8 * 1024 * 1024)
        .with_max_session_output_bytes(16 * 1024 * 1024);

    let (mut s_auto, mut s_tw) =
        create_pair_sessions(&f1680_wasm, &input_doc, full_limits)?;
    let full_auto = run_single_complete_step(&mut s_auto)?;
    let full_tw = run_single_complete_step(&mut s_tw)?;
    ensure!(full_auto == full_tw, "f1680 output mismatch");
    let total_auto = s_auto.total_instructions_executed();
    let total_tw = s_tw.total_instructions_executed();
    ensure!(
        total_auto == total_tw && total_auto > 10,
        "f1680 instruction count mismatch: {total_auto} vs {total_tw}"
    );

    // Tight compute-quota interrupt and resume parity.
    let tight_quota = (total_auto / 2).max(1);
    let tight_limits = full_limits.with_max_instructions_per_step(tight_quota);
    let (mut t_auto, mut t_tw) =
        create_pair_sessions(&f1680_wasm, &input_doc, tight_limits)?;
    let err_auto = match t_auto.step() {
        Ok(outcome) => {
            bail!("Expected ComputeQuotaExhausted on Auto, got {outcome:?}")
        }
        Err(err) => err,
    };
    let err_tw = match t_tw.step() {
        Ok(outcome) => bail!(
            "Expected ComputeQuotaExhausted on ForceTinyWasm, got {outcome:?}"
        ),
        Err(err) => err,
    };
    ensure!(
        matches!(
            err_auto.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
        ),
        "Expected ComputeQuotaExhausted error on Auto, got: {err_auto:#}"
    );
    ensure!(
        matches!(
            err_tw.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
        ),
        "Expected ComputeQuotaExhausted error on ForceTinyWasm, got: {err_tw:#}"
    );
    ensure!(
        t_auto.last_interrupted_op_ordinal().is_some()
            && t_auto.last_interrupted_op_ordinal()
                == t_tw.last_interrupted_op_ordinal(),
        "Interrupted op ordinal mismatch: {:?} vs {:?}",
        t_auto.last_interrupted_op_ordinal(),
        t_tw.last_interrupted_op_ordinal()
    );
    ensure!(
        t_auto.last_interrupted_op_required_cost().is_some()
            && t_auto.last_interrupted_op_required_cost()
                == t_tw.last_interrupted_op_required_cost(),
        "Interrupted op required cost mismatch: {:?} vs {:?}",
        t_auto.last_interrupted_op_required_cost(),
        t_tw.last_interrupted_op_required_cost()
    );
    ensure!(
        t_auto.total_instructions_executed()
            == t_tw.total_instructions_executed(),
        "Instruction count at quota interrupt mismatch: {} vs {}",
        t_auto.total_instructions_executed(),
        t_tw.total_instructions_executed()
    );

    let grant = total_auto.saturating_mul(2);
    t_auto.increase_compute_quota(grant);
    t_tw.increase_compute_quota(grant);
    let resumed_auto = run_single_complete_step(&mut t_auto)?;
    let resumed_tw = run_single_complete_step(&mut t_tw)?;
    ensure!(resumed_auto == full_auto && resumed_tw == full_auto);
    ensure!(
        t_auto.total_instructions_executed() == total_auto
            && t_tw.total_instructions_executed() == total_auto,
        "Resumed total instructions mismatch: auto={}, tw={}, expected={total_auto}",
        t_auto.total_instructions_executed(),
        t_tw.total_instructions_executed()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_substitute_parity_f1681() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;
    let f1681_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::Format(1681),
        resolver.as_ref(),
    )?;

    let sr3_src = r#"ns app/parity_f1681.

pub v/l/u8/step l/u8/input
    concat b"[" concat /input b"]".
"#;
    let sr_tokens = sr3_to_dc_tokens_with_seed_graph(sr3_src, sg)?;
    let bundled_sr = bundle_dc_module_dependencies(&sr_tokens, sg)?;
    let input_doc = tokens_to_dcmstring(&bundled_sr);

    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50_000_000)
        .with_max_memory_pages(512)
        .with_max_step_output_bytes(8 * 1024 * 1024)
        .with_max_session_output_bytes(16 * 1024 * 1024);

    let (mut s_auto, mut s_tw) =
        create_pair_sessions(&f1681_wasm, &input_doc, limits)?;
    let out_auto = run_single_complete_step(&mut s_auto)?;
    let out_tw = run_single_complete_step(&mut s_tw)?;
    ensure!(out_auto == out_tw, "f1681 output mismatch");
    ensure!(
        s_auto.total_instructions_executed()
            == s_tw.total_instructions_executed()
            && s_auto.total_instructions_executed() > 0,
        "f1681 instruction count mismatch: {} vs {}",
        s_auto.total_instructions_executed(),
        s_tw.total_instructions_executed()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_substitute_parity_dc_2608_option_b_capabilities() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;
    let dc_2608_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128()),
        resolver.as_ref(),
    )?;

    let tiny_sl3 = "v/l/u8/step l/u8/input :: concat b\"ok:\" /input.\n";
    let sl3_tokens = sl3_to_dc_tokens_with_seed_graph(tiny_sl3, sg)?;
    let encoded_doc_lit = encode_dc_string_literal(&sl3_tokens);
    let mut call_tokens = vec![DC_CONVERT_DC_STRING_TO_WASM];
    call_tokens.extend(encoded_doc_lit.to_dc_string()?.chars());
    let input_doc = tokens_to_dcmstring(&call_tokens);

    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);

    let (mut s_auto, mut s_tw) =
        create_pair_sessions(&dc_2608_wasm, &input_doc, limits)?;
    let (out_auto, reqs_auto) = drive_pure_session_with_capabilities(
        &mut s_auto,
        resolver.as_ref(),
        limits,
    )?;
    let (out_tw, reqs_tw) = drive_pure_session_with_capabilities(
        &mut s_tw,
        resolver.as_ref(),
        limits,
    )?;

    ensure!(
        !reqs_auto.is_empty(),
        "Expected Dc 2608 to issue Option B capability requests"
    );
    ensure!(
        reqs_auto == reqs_tw,
        "Dc 2608 Option B capability request sequence mismatch"
    );
    ensure!(out_auto == out_tw, "Dc 2608 output mismatch");
    ensure!(
        s_auto.total_instructions_executed()
            == s_tw.total_instructions_executed()
            && s_auto.total_instructions_executed() > 0,
        "Dc 2608 instruction count mismatch: {} vs {}",
        s_auto.total_instructions_executed(),
        s_tw.total_instructions_executed()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_substitute_parity_dc_2608_bare_string_extraction_and_dc_2239_quote_atom()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;
    let dc_2608_wasm = compile_system_subject_wasm_bytes(
        DcShorthand::from_global_id(DC_CONVERT_DC_STRING_TO_WASM.to_u128()),
        resolver.as_ref(),
    )?;

    // Locate active bare-payload string value nodes ("step" and "tokens") in the
    // System graph (verifying neither node includes framing Dcs 260/261/270/271).
    let find_bare_str_id = |target: &str| -> Result<u128> {
        let want: Vec<DcShorthand> = target
            .chars()
            .map(|c| DcShorthand::Unicode(u32::from(c)))
            .collect();
        let node = sg
            .nodes()
            .iter()
            .find(|n| sg.get_active_node(n.id).is_some() && n.tokens == want)
            .with_context(|| {
                format!("Expected active bare string node for {target:?} in SeedGraphIndex")
            })?;
        Ok(node.id)
    };
    let bare_step_id = find_bare_str_id("step")?;
    let bare_tokens_id = find_bare_str_id("tokens")?;
    let bare_step_dc = DcChar::from_u128(bare_step_id);
    let bare_tokens_dc = DcChar::from_u128(bare_tokens_id);

    // Build a zero-import StageR 3 module, then splice:
    // 1) a bare-payload comment (`247 l<bare_tokens_id> 248`),
    // 2) a bare-payload routine identifier (`270 l<bare_step_id> 271`), and
    // 3) a `[string]` literal `[260, 262, 264, 263, 2239, l<bare_tokens_id>, l<bare_tokens_id>, 261]`
    //    where the first `l<bare_tokens_id>` is quoted as an atom via `Dc 2239`
    //    (yielding length 1) and the second `l<bare_tokens_id>` normalizes/expands
    //    to `"tokens"` (6 chars, total length 7).
    let template_sr3 = format!(
        "ns app/parity_bare.\n\npub v/l/u8/step l/u8/input\n    immu dcs/d dcsFromS \"X\".\n    immu b/okLen eq len /d }} u64:7.\n    immu b/ok0\n        match get /d u64:0\n            case some dc/c0: eq u128FromDc /c0 }} u128:{bare_tokens_id}.\n            case none: false.\n    immu b/ok1\n        match get /d u64:1\n            case some dc/c1: eq /c1 dc:u74.\n            case none: false.\n    if and /okLen and /ok0 /ok1 }} }} b\"QUOTED_AND_EXPANDED_OK\" b\"MISMATCH\".\n"
    );
    let base_tokens = sr3_to_dc_tokens_with_seed_graph(&template_sr3, sg)?;
    let mut spliced = Vec::with_capacity(base_tokens.len().saturating_add(12));

    let step_ident: Vec<DcChar> = vec![
        DC_BEGIN_IDENTIFIER,
        DcChar::from_char('s'),
        DcChar::from_char('t'),
        DcChar::from_char('e'),
        DcChar::from_char('p'),
        DC_END_IDENTIFIER,
    ];
    let x_lit: Vec<DcChar> = vec![
        DC_BEGIN_LITERAL,
        DC_BEGIN_TYPE_DEF,
        DC_TYPE_STRING,
        DC_END_TYPE_DEF,
        DcChar::from_char('X'),
        DC_END_LITERAL,
    ];
    let mut inserted_comment = false;
    let mut replaced_ident = false;
    let mut replaced_lit = false;
    let mut i = 0usize;
    while i < base_tokens.len() {
        if i == 1 && !inserted_comment {
            // Insert bare-payload comment immediately after `Dc 2221` (`Begin StageR module`).
            spliced.push(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE);
            spliced.push(bare_tokens_dc);
            spliced.push(DC_END_SINGLE_LINE_COMMENT);
            inserted_comment = true;
        }
        if !replaced_ident
            && base_tokens.get(i..i.saturating_add(step_ident.len()))
                == Some(step_ident.as_slice())
        {
            spliced.extend([
                DC_BEGIN_IDENTIFIER,
                bare_step_dc,
                DC_END_IDENTIFIER,
            ]);
            replaced_ident = true;
            i = i.saturating_add(step_ident.len());
            continue;
        }
        if !replaced_lit
            && base_tokens.get(i..i.saturating_add(x_lit.len()))
                == Some(x_lit.as_slice())
        {
            spliced.extend([
                DC_BEGIN_LITERAL,
                DC_BEGIN_TYPE_DEF,
                DC_TYPE_STRING,
                DC_END_TYPE_DEF,
                DC_QUOTE_FOLLOWING_DC_AS_ATOM,
                bare_tokens_dc,
                bare_tokens_dc,
                DC_END_LITERAL,
            ]);
            replaced_lit = true;
            i = i.saturating_add(x_lit.len());
            continue;
        }
        if let Some(&ch) = base_tokens.get(i) {
            spliced.push(ch);
        }
        i = i.saturating_add(1);
    }
    ensure!(replaced_ident && replaced_lit, "Template splice failed");

    let encoded_doc_lit = encode_dc_string_literal(&spliced);
    let mut call_tokens = vec![DC_CONVERT_DC_STRING_TO_WASM];
    call_tokens.extend(encoded_doc_lit.to_dc_string()?.chars());
    let input_doc = tokens_to_dcmstring(&call_tokens);

    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);

    let (mut s_auto, mut s_tw) =
        create_pair_sessions(&dc_2608_wasm, &input_doc, limits)?;
    let (out_auto, reqs_auto) = drive_pure_session_with_capabilities(
        &mut s_auto,
        resolver.as_ref(),
        limits,
    )?;
    let compiled_dc_str = out_auto.to_dc_string()?;
    let compiled_wasm =
        dcstring_to_wasm_with_resolver(&compiled_dc_str, resolver.as_ref())
            .with_context(|| {
                format!("Dc 2608 returned non-WASM output: {compiled_dc_str}")
            })?;
    let empty_in = DcMstring::new();
    let mut run_sess = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &compiled_wasm,
        &empty_in,
        None,
        limits,
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    let run_out = run_single_complete_step(&mut run_sess)?;
    let (out_tw, reqs_tw) = drive_pure_session_with_capabilities(
        &mut s_tw,
        resolver.as_ref(),
        limits,
    )?;
    ensure!(reqs_auto == reqs_tw, "Capability request parity mismatch");
    ensure!(out_auto == out_tw, "Dc 2608 output parity mismatch");
    ensure!(
        s_auto.total_instructions_executed()
            == s_tw.total_instructions_executed(),
        "Dc 2608 instruction count parity mismatch"
    );
    let want_out = bytes_to_dcmstring(b"QUOTED_AND_EXPANDED_OK");
    ensure!(
        run_out == want_out,
        "Expected b\"QUOTED_AND_EXPANDED_OK\", got {:?}",
        String::from_utf8_lossy(run_out.as_bytes())
    );
    Ok(())
}

const ALLOWLISTED_HISTORICAL_STAGE0_PINS: &[u128] = &[
    8_589_958_834,
    8_589_962_286,
    8_589_967_921,
    8_589_975_852,
    8_589_977_976,
    8_589_983_862,
    8_589_990_778,
    8_589_992_884,
];

const ALLOWLISTED_HISTORICAL_STAGER_PINS: &[u128] = &[
    8_589_993_361,
    8_589_994_087,
    8_589_997_484,
    8_589_998_125,
    8_590_004_780,
    8_590_015_381,
    8_590_029_659,
    8_590_046_225,
];

#[crate::ctb_test]
fn test_substitute_parity_historical_dc_641_pin() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let full_hist = SeedGraphIndex::load_with_history_from_asset_bundle()?;
    let snapshots =
        discover_graph_wasm_substitute_snapshots(full_hist.nodes())?;
    let mut checked_historical_count = 0usize;
    let mut succeeded_distinct_historical_f1680 = 0usize;
    let mut ran_tinywasm_historical_kernel = false;
    let mut ran_tinywasm_distinct_historical_f1680 = false;
    let mut resolver_cache = std::collections::BTreeMap::new();
    let head_wasm_f1680 = compile_system_subject_wasm_bytes(
        DcShorthand::Format(1680),
        default_syntax_resolver().as_ref(),
    )?;
    let sl3_src = "v/l/u8/step l/u8/input :: concat b\"hist:\" /input.\n";

    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50_000_000)
        .with_max_memory_pages(512)
        .with_max_step_output_bytes(8 * 1024 * 1024)
        .with_max_session_output_bytes(16 * 1024 * 1024);

    let is_allowlisted_pin = |pin_id: u128| -> bool {
        ALLOWLISTED_HISTORICAL_STAGE0_PINS.contains(&pin_id)
            || ALLOWLISTED_HISTORICAL_STAGER_PINS.contains(&pin_id)
    };

    for snap in snapshots.iter().rev() {
        if snap.is_head || !is_allowlisted_pin(snap.pin_node_id) {
            continue;
        }
        match snap.target.kind {
            SystemWasmSubstituteTargetKind::SupervisorKernel => {
                let Some(hist_wasm) =
                    ctb_formats_dcstring::converters::wasm::compile_graph_substitute_snapshot_wasm_bytes_with_cache(
                        full_hist.nodes(),
                        snap,
                        &mut resolver_cache,
                    )?
                else {
                    continue;
                };
                let empty_doc = DcMstring::new();
                if !ran_tinywasm_historical_kernel {
                    let (mut s_auto, mut s_tw) =
                        create_pair_sessions(&hist_wasm, &empty_doc, limits)?;
                    match (s_auto.step(), s_tw.step()) {
                        (
                            Ok(WasmStepOutcome::Complete(out_auto)),
                            Ok(WasmStepOutcome::Complete(out_tw)),
                        ) => {
                            ensure!(
                                out_auto == out_tw,
                                "Historical Dc 1936 @ l{} output mismatch",
                                snap.pin_node_id
                            );
                            ensure!(
                                s_auto.total_instructions_executed()
                                    == s_tw.total_instructions_executed(),
                                "Historical Dc 1936 @ l{} instruction count mismatch",
                                snap.pin_node_id
                            );
                            ran_tinywasm_historical_kernel = true;
                        }
                        (Err(_), Err(_)) => {}
                        (a, b) => bail!(
                            "Historical Dc 1936 @ l{} outcome mismatch: auto={a:?}, tw={b:?}",
                            snap.pin_node_id
                        ),
                    }
                } else {
                    let mut s_auto =
                        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                            &hist_wasm,
                            &empty_doc,
                            Some(snap.pin_node_id),
                            limits,
                            DcWasmExecutionBackend::Auto,
                        )?;
                    ensure!(
                        s_auto.used_native_substitute(),
                        "Expected historical Dc 1936 @ l{} to hit native substitute",
                        snap.pin_node_id
                    );
                    let _ = s_auto.step();
                }
                checked_historical_count =
                    checked_historical_count.saturating_add(1);
            }
            SystemWasmSubstituteTargetKind::WasmConverter { .. }
                if snap.target.subject == DcShorthand::Format(1680) =>
            {
                let Some(hist_wasm) =
                    ctb_formats_dcstring::converters::wasm::compile_graph_substitute_snapshot_wasm_bytes_with_cache(
                        full_hist.nodes(),
                        snap,
                        &mut resolver_cache,
                    )?
                else {
                    continue;
                };
                let hist_resolver = resolver_cache
                    .get(&snap.pin_node_id)
                    .and_then(|opt| opt.as_ref())
                    .context(
                        "Expected cached DatasetRuleResolver for compiled snapshot",
                    )?;
                let hist_sg = hist_resolver.seed_graph().context(
                    "Expected SeedGraphIndex on cached DatasetRuleResolver",
                )?;
                let entry_tokens =
                    sl3_to_dc_tokens_with_seed_graph(sl3_src, hist_sg)?;
                let bundled = bundle_dc_module_for_wasm_converter(
                    &entry_tokens,
                    hist_sg,
                    hist_resolver.as_ref(),
                )?;
                let f1680_input_doc = tokens_to_dcmstring(&bundled);
                if !ran_tinywasm_distinct_historical_f1680
                    && hist_wasm != head_wasm_f1680
                {
                    let (mut s_auto, mut s_tw) = create_pair_sessions(
                        &hist_wasm,
                        &f1680_input_doc,
                        limits,
                    )?;
                    match (s_auto.step(), s_tw.step()) {
                        (
                            Ok(WasmStepOutcome::Complete(out_auto)),
                            Ok(WasmStepOutcome::Complete(out_tw)),
                        ) => {
                            ensure!(
                                out_auto == out_tw,
                                "Historical f1680 @ l{} output mismatch",
                                snap.pin_node_id
                            );
                            ensure!(
                                s_auto.total_instructions_executed()
                                    == s_tw.total_instructions_executed(),
                                "Historical f1680 @ l{} instruction count mismatch",
                                snap.pin_node_id
                            );
                            succeeded_distinct_historical_f1680 =
                                succeeded_distinct_historical_f1680
                                    .saturating_add(1);
                            ran_tinywasm_distinct_historical_f1680 = true;
                        }
                        (Err(_), Err(_)) => {}
                        (a, b) => bail!(
                            "Historical f1680 @ l{} outcome mismatch: auto={a:?}, tw={b:?}",
                            snap.pin_node_id
                        ),
                    }
                } else {
                    let mut s_auto =
                        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                            &hist_wasm,
                            &f1680_input_doc,
                            Some(snap.pin_node_id),
                            limits,
                            DcWasmExecutionBackend::Auto,
                        )?;
                    ensure!(
                        s_auto.used_native_substitute(),
                        "Expected historical f1680 @ l{} to hit native substitute",
                        snap.pin_node_id
                    );
                    if let Ok(WasmStepOutcome::Complete(_)) = s_auto.step()
                        && hist_wasm != head_wasm_f1680
                    {
                        succeeded_distinct_historical_f1680 =
                            succeeded_distinct_historical_f1680
                                .saturating_add(1);
                    }
                }
                checked_historical_count =
                    checked_historical_count.saturating_add(1);
            }
            _ => {}
        }
    }

    ensure!(
        checked_historical_count > 0
            && succeeded_distinct_historical_f1680 > 0
            && ran_tinywasm_distinct_historical_f1680,
        "Expected allowlisted historical superseded revision snapshots (checked={checked_historical_count}, succeeded_distinct_f1680={succeeded_distinct_historical_f1680})"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_historical_dc_2608_allowlisted_pins_and_wip_exclusion() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let full_hist = SeedGraphIndex::load_with_history_from_asset_bundle()?;
    let dc_2608_gid = DC_CONVERT_DC_STRING_TO_WASM.to_u128();
    let dc_2608_kind_tag =
        SystemWasmSubstituteTargetKind::StageRRoutineDcs.abi_kind_tag();

    // Historical WIP pin `l8589995915` (`8853f856e`, unclosed `dc:260` interning)
    // genuinely failed compilation and must never have an ahistoric substitute registered.
    ensure!(
        ctb_wasm_substitute_rt::lookup_substitute_by_bundled_pin(
            WASM_RESOURCE_ACCOUNTING_VERSION,
            dc_2608_gid,
            dc_2608_kind_tag,
            8_589_995_915,
        )
        .is_none(),
        "Broken WIP pin l8589995915 must not have an ahistoric Dc 2608 substitute registered"
    );

    for &pin_id in ALLOWLISTED_HISTORICAL_STAGER_PINS {
        let desc = ctb_wasm_substitute_rt::lookup_substitute_by_bundled_pin(
            WASM_RESOURCE_ACCOUNTING_VERSION,
            dc_2608_gid,
            dc_2608_kind_tag,
            pin_id,
        )
        .with_context(|| {
            format!(
                "Missing registered Dc 2608 substitute at allowlisted test/fallback pin l{pin_id}"
            )
        })?;
        ensure!(
            desc.meta.accounting_version == WASM_RESOURCE_ACCOUNTING_VERSION,
            "Unexpected accounting_version {} on Dc 2608 @ l{pin_id}",
            desc.meta.accounting_version
        );
    }
    Ok(())
}

#[crate::ctb_test]
fn test_substitute_parity_idiomatic_hello_world_computable_dc_document()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;

    // 1. Verify graph-only 2-pass character-class + 1-layer decomposition discovery
    // finds `l8590053886` (`idiomatic-hello-world`, which has no StageL/StageR
    // module path or filesystem `.sl3`/`.sr3` source file!).
    let hello_gid: u128 = 8_590_053_886;
    let hello_dc = DcChar::from_u128(hello_gid);
    let targets = sg.discover_system_wasm_substitute_targets()?;
    ensure!(
        targets.iter().any(|t| {
            t.global_id == hello_gid
                && t.kind
                    == SystemWasmSubstituteTargetKind::ComputableDcDocument
        }),
        "Expected universal 2-pass graph discovery to find idiomatic-hello-world (l8590053886) as ComputableDcDocument"
    );

    // 2. Verify bit-for-bit output + exact V3 compute-quota parity between
    // `Auto` (native `f1682 -> graph_to_rust` substitute) and `ForceTinyWasm`
    // (`f1682 -> f1681 -> f1680 -> tinywasm`).
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50_000_000)
        .with_max_memory_pages(512)
        .with_max_step_output_bytes(4 * 1024 * 1024)
        .with_max_session_output_bytes(8 * 1024 * 1024);
    let empty_in = DcMstring::new();

    let mut s_auto =
        instantiate_graph_computable_dc_document_session_with_limits_and_backend(
            hello_dc,
            &empty_in,
            resolver.as_ref(),
            limits,
            DcWasmExecutionBackend::Auto,
        )?
        .context("Expected Some(DcWasmSession) for idiomatic-hello-world Auto")?;
    ensure!(
        s_auto.used_native_substitute(),
        "Expected idiomatic-hello-world Auto session to use native graph_to_rust substitute"
    );

    let mut s_tw =
        instantiate_graph_computable_dc_document_session_with_limits_and_backend(
            hello_dc,
            &empty_in,
            resolver.as_ref(),
            limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
        .context("Expected Some(DcWasmSession) for idiomatic-hello-world ForceTinyWasm")?;
    ensure!(
        !s_tw.used_native_substitute(),
        "Expected idiomatic-hello-world ForceTinyWasm session to execute on tinywasm"
    );

    let out_auto = run_single_complete_step(&mut s_auto)?;
    let out_tw = run_single_complete_step(&mut s_tw)?;
    let want = bytes_to_dcmstring(b"Hello, World!\n");
    ensure!(
        out_auto == want && out_tw == want,
        "idiomatic-hello-world output mismatch: auto={:?}, tw={:?}",
        String::from_utf8_lossy(out_auto.as_bytes()),
        String::from_utf8_lossy(out_tw.as_bytes()),
    );
    ensure!(
        s_auto.total_instructions_executed()
            == s_tw.total_instructions_executed()
            && s_auto.total_instructions_executed() > 0,
        "idiomatic-hello-world V3 compute-quota mismatch: auto={} vs tw={}",
        s_auto.total_instructions_executed(),
        s_tw.total_instructions_executed()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_per_node_stager_routine_v3_quota_parity_and_size_metrics() -> Result<()>
{
    ctb_wasm_substitutes::ensure_registered();
    let resolver = default_syntax_resolver();
    let sg = SeedGraphIndex::shared()?;

    // 1. Exercise `f1682` (`Dc string to StageR 3 Dcs`) directly as a per-node
    // StageR 3 `(dcs -> dcs)` substitute across `ctb_sub_std_formats` and
    // `ctb_sub_std_core`, verifying bit-for-bit output, exact V3 compute-quota
    // count, and tight-quota interrupt/resume parity against `ForceTinyWasm`.
    let f1682_dc =
        DcChar::from_u128(DcShorthand::Format(1682).to_global_id()?);
    let (_, doc_chars) = sg
        .resolve_computable_dc_document_decomposition_tokens(DcShorthand::Long(
            8_590_053_886,
        ))?
        .context("Expected idiomatic-hello-world decomposition in SeedGraphIndex")?;
    let input_doc = tokens_to_dcmstring(&doc_chars);

    let full_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50_000_000)
        .with_max_memory_pages(1024)
        .with_max_step_output_bytes(8 * 1024 * 1024)
        .with_max_session_output_bytes(16 * 1024 * 1024);

    let mut s_auto =
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            f1682_dc,
            &input_doc,
            resolver.as_ref(),
            full_limits,
            DcWasmExecutionBackend::Auto,
        )?
        .context("Expected Some(DcWasmSession) for f1682 Auto")?;
    ensure!(
        s_auto.used_native_substitute(),
        "Expected f1682 Auto to dispatch to per-node graph_to_rust substitute"
    );

    let mut s_tw =
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            f1682_dc,
            &input_doc,
            resolver.as_ref(),
            full_limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
        .context("Expected Some(DcWasmSession) for f1682 ForceTinyWasm")?;
    ensure!(
        !s_tw.used_native_substitute(),
        "Expected f1682 ForceTinyWasm to run on tinywasm"
    );

    let (out_auto, reqs_auto) = drive_pure_session_with_capabilities(
        &mut s_auto,
        resolver.as_ref(),
        full_limits,
    )?;
    let (out_tw, reqs_tw) = drive_pure_session_with_capabilities(
        &mut s_tw,
        resolver.as_ref(),
        full_limits,
    )?;
    ensure!(reqs_auto == reqs_tw, "f1682 capability request parity mismatch");
    ensure!(out_auto == out_tw, "f1682 Auto vs ForceTinyWasm output mismatch");
    let total_v3 = s_auto.total_instructions_executed();
    ensure!(
        total_v3 == s_tw.total_instructions_executed() && total_v3 > 10,
        "f1682 V3 compute-quota mismatch: auto={} vs tw={}",
        total_v3,
        s_tw.total_instructions_executed()
    );

    // Tight V3 quota interrupt & resume parity on per-node `graph_to_rust` vs `f1680` WASM:
    let half_limits =
        full_limits.with_max_instructions_per_step((total_v3 / 2).max(1));
    let mut t_auto =
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            f1682_dc,
            &input_doc,
            resolver.as_ref(),
            half_limits,
            DcWasmExecutionBackend::Auto,
        )?
        .context("Expected Some(DcWasmSession) for f1682 tight Auto")?;
    let mut t_tw =
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            f1682_dc,
            &input_doc,
            resolver.as_ref(),
            half_limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
        .context("Expected Some(DcWasmSession) for f1682 tight ForceTinyWasm")?;

    ensure!(
        drive_pure_session_with_capabilities(
            &mut t_auto,
            resolver.as_ref(),
            full_limits,
        )
        .is_err()
            && drive_pure_session_with_capabilities(
                &mut t_tw,
                resolver.as_ref(),
                full_limits,
            )
            .is_err()
    );
    ensure!(
        t_auto.last_interrupted_op_ordinal().is_some()
            && t_auto.last_interrupted_op_ordinal()
                == t_tw.last_interrupted_op_ordinal()
            && t_auto.last_interrupted_op_required_cost()
                == t_tw.last_interrupted_op_required_cost()
            && t_auto.total_instructions_executed()
                == t_tw.total_instructions_executed(),
        "f1682 tight V3 interruption mismatch: auto=({:?}, {:?}, {}) vs tw=({:?}, {:?}, {})",
        t_auto.last_interrupted_op_ordinal(),
        t_auto.last_interrupted_op_required_cost(),
        t_auto.total_instructions_executed(),
        t_tw.last_interrupted_op_ordinal(),
        t_tw.last_interrupted_op_required_cost(),
        t_tw.total_instructions_executed(),
    );
    t_auto.increase_compute_quota(total_v3.saturating_mul(2));
    t_tw.increase_compute_quota(total_v3.saturating_mul(2));
    let (res_auto, _) = drive_pure_session_with_capabilities(
        &mut t_auto,
        resolver.as_ref(),
        full_limits,
    )?;
    let (res_tw, _) = drive_pure_session_with_capabilities(
        &mut t_tw,
        resolver.as_ref(),
        full_limits,
    )?;
    ensure!(
        res_auto == out_auto
            && res_tw == out_auto
            && t_auto.total_instructions_executed() == total_v3
            && t_tw.total_instructions_executed() == total_v3,
        "f1682 resumed total V3 quota mismatch"
    );

    // 2. Quantitative transpiled source code size bound (`<= 1.5x` StageL+StageR source LoC).
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .and_then(std::path::Path::parent)
        .context("Failed resolving workspace root from CARGO_MANIFEST_DIR")?;
    let gen_root = repo_root.join("built/graph-substitutes");
    if gen_root.is_dir() {
        fn count_code_lines_recursive(
            dir: &std::path::Path,
            ext_a: &str,
            ext_b: &str,
            skip_dir_names: &[&str],
        ) -> Result<usize> {
            let mut count = 0usize;
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    if let Some(dn) = path.file_name().and_then(|s| s.to_str())
                        && skip_dir_names.contains(&dn)
                    {
                        continue;
                    }
                    count = count.saturating_add(count_code_lines_recursive(
                        &path,
                        ext_a,
                        ext_b,
                        skip_dir_names,
                    )?);
                } else if let Some(fname) =
                    path.file_name().and_then(|s| s.to_str())
                    && (fname.ends_with(ext_a) || fname.ends_with(ext_b))
                {
                    let text = std::fs::read_to_string(&path)?;
                    for line in text.lines() {
                        let trimmed = line.trim();
                        if !trimmed.is_empty()
                            && !trimmed.starts_with("//")
                            && !trimmed.starts_with(':')
                        {
                            count = count.saturating_add(1);
                        }
                    }
                }
            }
            Ok(count)
        }

        let data_src = repo_root.join("src/formats/dcdata/data-src");
        let src_loc = count_code_lines_recursive(
            &data_src.join("stage_1_impls"),
            ".sl3",
            ".sr3",
            &[],
        )?
        .saturating_add(count_code_lines_recursive(
            &data_src.join("stage_2_impls"),
            ".sl3",
            ".sr3",
            &[],
        )?)
        .saturating_add(count_code_lines_recursive(
            &data_src.join("impls"),
            ".sl3",
            ".sr3",
            &[],
        )?);

        let gen_loc = count_code_lines_recursive(
            &gen_root,
            ".rs",
            ".rs",
            &["stage0_wasm", "historical_pins", "historical_wasm"],
        )?;

        ensure!(
            src_loc > 50_000
                && gen_loc.saturating_mul(2) <= src_loc.saturating_mul(3),
            "Expected transpiled StageL/StageR Rust LoC ({gen_loc}) <= 1.5x StageL/StageR source LoC ({src_loc})"
        );
    }

    Ok(())
}
