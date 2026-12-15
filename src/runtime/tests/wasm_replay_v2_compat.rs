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

//! Backwards-compatibility replay suite for historical `accounting_version == 2`
//! [`WasmReplayLog`] (`Dc 1943`..`Dc 1944`) session traces captured prior to
//! `WASM_RESOURCE_ACCOUNTING_VERSION = 3`.

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use anyhow::{Context, Result, ensure};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, WasmResourceInterruption,
};
use ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record;
use ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent;
use ctb_formats_dcstring::{
    DcChar, DcDocumentNavigator, DcMixedEncode, DcMstr, DcMstring, dc,
};
use ctb_runtime::{
    ExecutionContext, PermissionDecision, Privilege, WasmReplayHostResponse,
    WasmReplayLog, WasmTraceEvent,
};
use ctb_utilities::format_id::FormatId;

const FIXTURE_V2_PIN_NODE_ID: u128 = 8_590_053_884;

const FIXTURE_01_LOG_BYTES: &[u8] =
    include_bytes!("fixtures/wasm_replay_v2/01_pure_raw_graph_query_log.dcmm");
const FIXTURE_02_LOG_BYTES: &[u8] = include_bytes!(
    "fixtures/wasm_replay_v2/02_multi_step_quota_allow_deny_log.dcmm"
);
const FIXTURE_03_LOG_BYTES: &[u8] =
    include_bytes!("fixtures/wasm_replay_v2/03_breakout_resume_next_log.dcmm");
const FIXTURE_04_LOG_BYTES: &[u8] = include_bytes!(
    "fixtures/wasm_replay_v2/04_external_step_interruption_log.dcmm"
);
const FIXTURE_05_PROG_BYTES: &[u8] = include_bytes!(
    "fixtures/wasm_replay_v2/05_stagel_loop_cap_program_v2.dcmm"
);
const FIXTURE_05_LOG_BYTES: &[u8] =
    include_bytes!("fixtures/wasm_replay_v2/05_stagel_loop_cap_log.dcmm");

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

fn decode_v2_replay_log(raw_bytes: &[u8]) -> Result<WasmReplayLog> {
    let doc = DcMstr::from_bytes(raw_bytes)?;
    let mut nav = DcDocumentNavigator::from_mstr(doc);
    nav.validate_document_strict()?;
    let log = WasmReplayLog::from_dc_document(doc)?;
    let limits = DcWasmResourceLimits::decode_canonical_config_bytes(
        &log.effective_config_bytes,
    )?;
    ensure!(
        limits.accounting_version == 2,
        "Expected historical V2 accounting_version == 2 in fixture, found {}",
        limits.accounting_version
    );
    Ok(log)
}

#[ctb_utilities::ctb_test]
fn test_historical_v2_replay_logs_replay_identically() -> Result<()> {
    let pinned_resolver = syntax_resolver_at_most_recent(FIXTURE_V2_PIN_NODE_ID)?;
    let mut opposing_ctx = ExecutionContext::new(false)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Deny)
        .with_privilege_decision(Privilege::Network, PermissionDecision::Deny)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );

    // 1. Pure Dc 1961 raw graph query + frame yield at `FIXTURE_V2_PIN_NODE_ID`
    let log1 = decode_v2_replay_log(FIXTURE_01_LOG_BYTES)?;
    ensure!(
        log1.kernel_pin_most_recent_node_id == Some(FIXTURE_V2_PIN_NODE_ID)
            && log1.host_responses.is_empty(),
        "Fixture 01 must be pinned with zero recorded host responses"
    );
    let q_routine = build_one_query_streaming_routine()?;
    let mut s1 = DcWasmSession::from_dc_wasm_with_resolver(
        &q_routine,
        &DcMstring::new(),
        Some(FIXTURE_V2_PIN_NODE_ID),
        pinned_resolver.as_ref(),
    )?;
    let t1 = opposing_ctx.replay_wasm_session_from_log(&mut s1, &log1, None)?;
    ensure!(
        !t1.result.broke_out_early
            && t1.result.frames.len() == 1
            && !t1.result.output.is_empty(),
        "Unexpected Fixture 01 replay outcome"
    );

    // 2. Multi-step tight V2 compute quota (1/step, grant 20) + allow FileIo + deny Network
    let log2 = decode_v2_replay_log(FIXTURE_02_LOG_BYTES)?;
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

    let mut s2 =
        DcWasmSession::from_dc_wasm(&routine2, &DcMstring::new(), None)?;
    let t2 = opposing_ctx.replay_wasm_session_from_log(&mut s2, &log2, None)?;
    ensure!(
        !t2.result.broke_out_early
            && t2.result.frames == vec![fs_input.clone(), net_req]
            && t2.result.output == denied_resp
            && t2.events.iter().any(|e| matches!(
                e,
                WasmTraceEvent::ResourceInterruption {
                    interruption: Some(
                        WasmResourceInterruption::ComputeQuotaExhausted { .. }
                    ),
                    decision: PermissionDecision::Allow,
                    ..
                }
            )),
        "Unexpected Fixture 02 replay outcome"
    );

    // 3. BreakOutResumeNext capability termination (Dc 1952 Dc 1956)
    let log3 = decode_v2_replay_log(FIXTURE_03_LOG_BYTES)?;
    let mut s3 =
        DcWasmSession::from_dc_wasm(&routine2, &DcMstring::new(), None)?;
    let t3 = opposing_ctx.replay_wasm_session_from_log(&mut s3, &log3, None)?;
    ensure!(
        t3.result.broke_out_early && t3.result.frames == vec![fs_input],
        "Unexpected Fixture 03 replay outcome"
    );

    // 4. ExternalStepInterruption after 1 completed logical step (Dc 1953)
    let log4 = decode_v2_replay_log(FIXTURE_04_LOG_BYTES)?;
    ensure!(
        matches!(
            log4.host_responses.as_slice(),
            [WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps: 1,
                decision: PermissionDecision::Deny,
            }]
        ),
        "Unexpected Fixture 04 host_responses: {:?}",
        log4.host_responses
    );
    let mut s4 =
        DcWasmSession::from_dc_wasm(&routine2, &DcMstring::new(), None)?;
    let t4 = opposing_ctx.replay_wasm_session_from_log(&mut s4, &log4, None)?;
    ensure!(
        t4.result.broke_out_early,
        "Expected early breakout in Fixture 04 replay"
    );

    // 5. StageL 3 `while` loop + Dc 2616 `requestCapability` compiled via V2 `f1680`
    let log5 = decode_v2_replay_log(FIXTURE_05_LOG_BYTES)?;
    let prog5 = DcMstr::from_bytes(FIXTURE_05_PROG_BYTES)?;
    let mut s5 = DcWasmSession::from_dc_wasm_with_resolver(
        prog5,
        &DcMstring::new(),
        Some(FIXTURE_V2_PIN_NODE_ID),
        pinned_resolver.as_ref(),
    )?;
    let t5 = opposing_ctx.replay_wasm_session_from_log(&mut s5, &log5, None)?;
    ensure!(
        !t5.result.broke_out_early && t5.result.output.to_string() == "fs_ok:ok66",
        "Unexpected Fixture 05 StageL V2 replay output: {:?}",
        t5.result.output.to_string()
    );
    ensure!(
        t5.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted { .. }
                ),
                decision: PermissionDecision::Allow,
                ..
            }
        )),
        "Expected V2 ComputeQuotaExhausted grant during StageL loop replay in Fixture 05"
    );
    Ok(())
}
