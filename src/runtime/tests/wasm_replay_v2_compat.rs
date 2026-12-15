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

//! Backwards-compatibility replay suite for `accounting_version == 2`
//! [`WasmReplayLog`] (`Dc 1943`..`Dc 1944`) session traces.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use anyhow::{Context, Result, ensure};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, WasmResourceInterruption,
    run_active_converter_step_on_dc_slice_with_quota,
};
use ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record;
use ctb_formats_dcstring::stagel3::dc_tokens::sl3_to_dc_tokens;
use ctb_formats_dcstring::syntax::{
    default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::{
    DcChar, DcDocumentNavigator, DcMixedEncode, DcMstr, DcMstring, DcShorthand,
    SeedGraphIndex, dc,
};
use ctb_utilities::format_id::FormatId;
use ctb_runtime::{
    ExecutionContext, PermissionDecision, Privilege, WasmReplayHostResponse,
    WasmReplayLog, WasmTraceEvent,
};

fn build_two_capability_streaming_routine() -> Result<DcMstring> {
    let i32_dc = DcChar::from_u128(
        FormatId::I32
            .dc_id()
            .context("FormatId::I32 must have a Dc ID")?,
    );
    let mut doc = DcMstring::new();
    doc.push_char(DcChar::from_short(260));
    doc.push_char(DcChar::from_short(262));
    doc.push_char(DcChar::from_short(280));
    doc.push_char(i32_dc);
    doc.push_char(DcChar::from_short(263));

    for (dst, src) in [(8_i32, 0_i32), (12_i32, 4_i32)] {
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&dst, &mut doc)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&src, &mut doc)?;
        doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
    }

    let emit_phase =
        |d: &mut DcMstring, phase: i32, status: i32| -> Result<()> {
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&64, d)?;
            d.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, d)?;
            u32::encode_dc_mixed(&2, d)?;
            u32::encode_dc_mixed(&0, d)?;
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&phase, d)?;
            d.push_char(DcChar::from_short(717));
            d.push_char(DcChar::from_short(651));
            d.push_char(i32_dc);
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&64, d)?;
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&phase.saturating_add(1), d)?;
            d.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, d)?;
            u32::encode_dc_mixed(&2, d)?;
            u32::encode_dc_mixed(&0, d)?;
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&status, d)?;
            d.push_char(DcChar::from_short(652));
            Ok(())
        };

    emit_phase(&mut doc, 0, 1)?;
    emit_phase(&mut doc, 1, 2)?;
    emit_phase(&mut doc, 2, 1)?;
    emit_phase(&mut doc, 3, 2)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut doc)?;
    for _ in 0..4 {
        doc.push_char(DcChar::from_short(658));
    }
    doc.push_char(DcChar::from_short(261));
    Ok(doc)
}

fn build_one_query_streaming_routine() -> Result<DcMstring> {
    let i32_dc = DcChar::from_u128(
        FormatId::I32
            .dc_id()
            .context("FormatId::I32 must have a Dc ID")?,
    );
    let mut doc = DcMstring::new();
    doc.push_char(DcChar::from_short(260));
    doc.push_char(DcChar::from_short(262));
    doc.push_char(DcChar::from_short(280));
    doc.push_char(i32_dc);
    doc.push_char(DcChar::from_short(263));
    for (dst, src) in [(8_i32, 0_i32), (12_i32, 4_i32)] {
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&dst, &mut doc)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&src, &mut doc)?;
        doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
    }
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut doc)?;
    doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut doc)?;
    u32::encode_dc_mixed(&2, &mut doc)?;
    u32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(716));
    doc.push_char(DcChar::from_short(651));
    doc.push_char(i32_dc);
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut doc)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut doc)?;
    doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut doc)?;
    u32::encode_dc_mixed(&2, &mut doc)?;
    u32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut doc)?;
    doc.push_char(DcChar::from_short(652));
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut doc)?;
    doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut doc)?;
    u32::encode_dc_mixed(&2, &mut doc)?;
    u32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut doc)?;
    doc.push_char(DcChar::from_short(717));
    doc.push_char(DcChar::from_short(651));
    doc.push_char(i32_dc);
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut doc)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&2, &mut doc)?;
    doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut doc)?;
    u32::encode_dc_mixed(&2, &mut doc)?;
    u32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&2, &mut doc)?;
    doc.push_char(DcChar::from_short(652));
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(658));
    doc.push_char(DcChar::from_short(658));
    doc.push_char(DcChar::from_short(261));
    Ok(doc)
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().saturating_mul(2));
    for &b in bytes {
        use std::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn assert_strict_valid(doc: &DcMstr) -> Result<()> {
    let mut nav = DcDocumentNavigator::from_mstr(doc);
    nav.validate_document_strict()?;
    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_capture_and_verify_v2_replay_fixtures() -> Result<()> {
    let shared = SeedGraphIndex::shared()?;
    let head_pin = shared
        .system_block_most_recent_node_id()
        .context("System graph must have a most-recent node ID")?;
    let pinned_resolver = syntax_resolver_at_most_recent(head_pin)?;

    // 1. Pure Dc 1961 direct raw graph query + frame yield at `head_pin`
    let q_routine = build_one_query_streaming_routine()?;
    let mut query_input = DcMstring::new();
    query_input.push_char(dc::DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH);
    query_input.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    query_input.push_char(dc::DC_WILDCARD_PATTERN);
    let mut s1 = DcWasmSession::from_dc_wasm_with_resolver(
        &q_routine,
        &query_input,
        Some(head_pin),
        pinned_resolver.as_ref(),
    )?;
    let mut c1 = ExecutionContext::new(false);
    let t1 = c1.execute_wasm_session_default_with_resolver_and_trace(
        &mut s1,
        &query_input,
        pinned_resolver.as_ref(),
    )?;
    let l1 = WasmReplayLog::from_execution(
        &query_input,
        Some(head_pin),
        c1.compute_quota_grant,
        &t1,
    )?;
    let d1 = l1.to_dc_document()?;
    assert_strict_valid(&d1)?;

    // 2. Effectful multi-step tight compute quota (1/step, grant 20) + allow FileIo + deny Network
    let routine2 = build_two_capability_streaming_routine()?;
    let mut fs_input = DcMstring::new();
    fs_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    fs_input.push_char(DcChar::from_char('r'));
    fs_input.push_char(dc::DC_BOOLEAN_TRUE);
    let mut net_req = DcMstring::new();
    net_req.push_char(dc::DC_HOST_NETWORK_OPERATION);
    net_req.push_char(DcChar::from_char('g'));
    net_req.push_char(dc::DC_BOOLEAN_TRUE);
    let denied_resp =
        encode_capability_error_record("Host capability denied by execution policy");

    let tight_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(1);
    let mut s2 = DcWasmSession::from_dc_wasm(&routine2, &fs_input, None)?
        .with_resource_limits(tight_limits);
    let mut c2 = ExecutionContext::new(false)
        .with_compute_quota_grant(20)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
        .with_privilege_decision(Privilege::Network, PermissionDecision::Deny)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let mut call_idx = 0usize;
    let net_req_c = net_req.clone();
    let denied_c = denied_resp.clone();
    let t2 = c2.execute_wasm_session_with_trace(
        &mut s2,
        &fs_input,
        move |_priv_kind, _decision, _raw| {
            call_idx = call_idx.saturating_add(1);
            if call_idx == 1 {
                Ok(net_req_c.clone())
            } else {
                Ok(denied_c.clone())
            }
        },
    )?;
    ensure!(
        t2.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted { .. }
                ),
                decision: PermissionDecision::Allow,
                ..
            }
        )),
        "Expected ComputeQuotaExhausted grant in t2"
    );
    let l2 =
        WasmReplayLog::from_execution(&fs_input, None, c2.compute_quota_grant, &t2)?;
    let d2 = l2.to_dc_document()?;
    assert_strict_valid(&d2)?;

    // 3. BreakOutResumeNext termination (Dc 1952)
    let mut s3 = DcWasmSession::from_dc_wasm(&routine2, &fs_input, None)?;
    let mut c3 = ExecutionContext::new(false).with_privilege_decision(
        Privilege::FileIo,
        PermissionDecision::BreakOutResumeNext,
    );
    let t3 = c3.execute_wasm_session_default_with_trace(&mut s3, &fs_input)?;
    let l3 =
        WasmReplayLog::from_execution(&fs_input, None, c3.compute_quota_grant, &t3)?;
    let d3 = l3.to_dc_document()?;
    assert_strict_valid(&d3)?;

    // 4. ExternalStepInterruption (Dc 1953)
    let mut s4 = DcWasmSession::from_dc_wasm(&routine2, &fs_input, None)?;
    let mut c4 = ExecutionContext::new(false)
        .with_privilege_decision(Privilege::ExcessiveCompute, PermissionDecision::Deny);
    c4.max_compute_steps = 1;
    let t4 = c4.execute_wasm_session_default_with_trace(&mut s4, &fs_input)?;
    ensure!(
        l3.host_responses.len() == 1 && !t4.events.is_empty(),
        "Expected breakout/ext events"
    );
    let l4 =
        WasmReplayLog::from_execution(&fs_input, None, c4.compute_quota_grant, &t4)?;
    ensure!(
        matches!(
            l4.host_responses.as_slice(),
            [WasmReplayHostResponse::ExternalStepInterruption { .. }]
        ),
        "Expected ExternalStepInterruption"
    );
    let d4 = l4.to_dc_document()?;
    assert_strict_valid(&d4)?;

    // 5. StageL 3 loop + Dc 2616 `requestCapability` routine compiled through `f1680` at V2 `head_pin`!
    let sl3_src = concat!(
        "v/l/u8/step l/u8/input\n",
        "    let u64/acc u64:0.\n",
        "    let u64/i u64:0.\n",
        "    while lt /i u64:12\n",
        "        set /acc add /acc /i.\n",
        "        set /i add /i u64:1.\n",
        "    const l/u8/resp requestCapability /input.\n",
        "    if eq /acc u64:66 } concat /resp b\":ok66\" else b\":bad\".\n",
    );
    let sl3_tokens = sl3_to_dc_tokens(sl3_src)?;
    let stagel_src_sh = DcShorthand::from_global_id(dc::DC_BEGIN_MODULE.to_u128());
    let wasm_dst_sh =
        DcShorthand::from_global_id(dc::DC_BEGIN_WASM_PROGRAM.to_u128());
    let chain = shared
        .resolve_active_converter_chain(stagel_src_sh, wasm_dst_sh)?
        .context("Missing Stage 0 f1680 converter chain in SeedGraphIndex")?;
    let f1680_step = chain
        .first()
        .context("Empty StageL -> WASM converter chain")?;
    let stagel_dc_wasm_doc = run_active_converter_step_on_dc_slice_with_quota(
        f1680_step,
        &sl3_tokens,
        &shared,
        default_syntax_resolver().as_ref(),
        None,
    )?;
    let mut cap_echo = DcMstring::new();
    cap_echo.push_str("fs_ok");
    let tight_sl3_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(8);
    let mut s5 = DcWasmSession::from_dc_wasm_with_resolver(
        &stagel_dc_wasm_doc,
        &fs_input,
        Some(head_pin),
        pinned_resolver.as_ref(),
    )?
    .with_resource_limits(tight_sl3_limits);
    let mut c5 = ExecutionContext::new(false)
        .with_compute_quota_grant(50)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let cap_echo_c = cap_echo.clone();
    let t5 = c5.execute_wasm_session_with_trace(
        &mut s5,
        &fs_input,
        move |priv_kind, _decision, _raw| {
            ensure!(priv_kind == &Privilege::FileIo, "Expected FileIo");
            Ok(cap_echo_c.clone())
        },
    )?;
    ensure!(
        t5.result.output.to_string() == "fs_ok:ok66",
        "Unexpected StageL V2 output: {:?}",
        t5.result.output.to_string()
    );
    let l5 = WasmReplayLog::from_execution(
        &fs_input,
        Some(head_pin),
        c5.compute_quota_grant,
        &t5,
    )?;
    let d5 = l5.to_dc_document()?;
    assert_strict_valid(&d5)?;

    println!("FIXTURE_HEAD_PIN={head_pin}");
    println!("FIXTURE_1_HEX={}", hex_encode(d1.as_bytes()));
    println!("FIXTURE_2_HEX={}", hex_encode(d2.as_bytes()));
    println!("FIXTURE_3_HEX={}", hex_encode(d3.as_bytes()));
    println!("FIXTURE_4_HEX={}", hex_encode(d4.as_bytes()));
    println!("FIXTURE_5_PROG_HEX={}", hex_encode(stagel_dc_wasm_doc.as_bytes()));
    println!("FIXTURE_5_LOG_HEX={}", hex_encode(d5.as_bytes()));
    Ok(())
}
