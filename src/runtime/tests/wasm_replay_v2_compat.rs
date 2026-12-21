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
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    WasmResourceInterruption,
};
use ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record;
use ctb_formats_dcstring::converters::wat::wat_to_wasm;
use ctb_formats_dcstring::syntax::{
    default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::{
    DcChar, DcDocumentNavigator, DcMixedEncode, DcMstr, DcMstring, dc,
};
use ctb_runtime::{
    ExecutionContext, PermissionDecision, Privilege, QuotaLayer,
    WasmExecutionTrace, WasmReplayHostResponse, WasmReplayLog, WasmTraceEvent,
};
use ctb_utilities::format_id::FormatId;
use sha2::{Digest, Sha256};

fn encode_hex_sha256(digest: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(digest.len().saturating_mul(2));
    for &b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn absorb_trace_canonical(
    hasher: &mut Sha256,
    trace: &WasmExecutionTrace,
) -> Result<()> {
    hasher.update([u8::from(trace.result.broke_out_early)]);
    // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
    let frame_count = u64::try_from(trace.result.frames.len()).unwrap_or(0);
    hasher.update(frame_count.to_le_bytes());
    for frame in &trace.result.frames {
        let fb = ctb_formats_dcstring::dcmstring_to_dcmm2(frame)?.0;
        // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
        let flen = u64::try_from(fb.len()).unwrap_or(0);
        hasher.update(flen.to_le_bytes());
        hasher.update(&fb);
    }
    let ob = ctb_formats_dcstring::dcmstring_to_dcmm2(&trace.result.output)?.0;
    // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
    let olen = u64::try_from(ob.len()).unwrap_or(0);
    hasher.update(olen.to_le_bytes());
    hasher.update(&ob);
    // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
    let ecnt = u64::try_from(trace.events.len()).unwrap_or(0);
    hasher.update(ecnt.to_le_bytes());
    Ok(())
}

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
    let doc_owned = ctb_formats_dcstring::dcmm_to_dcmstring(raw_bytes)?.0;
    let doc = doc_owned.as_mstr();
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
    let prog5 =
        ctb_formats_dcstring::dcmm_to_dcmstring(FIXTURE_05_PROG_BYTES)?.0;
    let mut s5 = DcWasmSession::from_dc_wasm_with_resolver(
        &prog5,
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

    let mut hasher = Sha256::new();
    for tr in [&t1, &t2, &t3, &t4, &t5] {
        absorb_trace_canonical(&mut hasher, tr)?;
    }
    let digest_hex = encode_hex_sha256(&hasher.finalize());
    const EXPECTED_V2_REPLAY_SHA256: &str =
        "81bd2e9d0753331f432e77bd9801bb709368c3886ed8c163dfdc3edb594aad0a";
    ensure!(
        digest_hex == EXPECTED_V2_REPLAY_SHA256,
        "Cross-arch V2 replay SHA-256 golden mismatch: got {digest_hex}, expected {EXPECTED_V2_REPLAY_SHA256}"
    );
    Ok(())
}

#[ctb_utilities::ctb_test]
fn test_cross_arch_v3_dual_quota_time_machine_and_endianness_sha256()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    // Multi-byte unaligned little-endian `i32`/`i64` load/store + V3 quota
    // loop + capability yield + interactive diverging "time machine" replay.
    let wat = r#"
        (module
          (memory (export "memory") 1)
          (global $phase (mut i32) (i32.const 0))
          (global $__heap_ptr (mut i32) (i32.const 256))
          (export "__heap_ptr" (global $__heap_ptr))
          (func $__ctb_capability_yield (export "__ctb_capability_yield"))
          (func (export "step") (result i32)
            (local $in_ptr i32)
            (local $in_len i32)
            (local $acc i64)
            (local $i i32)
            (local.set $in_ptr (i32.load (i32.const 0)))
            (local.set $in_len (i32.load (i32.const 4)))
            ;; Unaligned multi-byte little-endian stores & loads at odd offset 2049.
            (i64.store align=1 (i32.const 2049) (i64.const 0x0123456789abcdef))
            (local.set $acc (i64.load align=1 (i32.const 2049)))
            (local.set $i (i32.const 0))
            (block $bdone
              (loop $blp
                (br_if $bdone (i32.ge_u (local.get $i) (i32.const 12)))
                (local.set $acc
                  (i64.xor
                    (i64.rotl (local.get $acc) (i64.const 7))
                    (i64.extend_i32_u (i32.load16_u align=1 (i32.add (i32.const 2049) (i32.and (local.get $i) (i32.const 3)))))))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br $blp)))
            (if (i32.eqz (global.get $phase))
              (then
                (global.set $phase (i32.const 1))
                ;; Encode 4 nibbles of $acc as ASCII 'A'..'P' (valid DcMixed2 UTF-8).
                (i32.store8 (i32.const 2064) (i32.add (i32.const 65) (i32.and (i32.wrap_i64 (local.get $acc)) (i32.const 15))))
                (i32.store8 (i32.const 2065) (i32.add (i32.const 65) (i32.and (i32.wrap_i64 (i64.shr_u (local.get $acc) (i64.const 16))) (i32.const 15))))
                (i32.store8 (i32.const 2066) (i32.add (i32.const 65) (i32.and (i32.wrap_i64 (i64.shr_u (local.get $acc) (i64.const 32))) (i32.const 15))))
                (i32.store8 (i32.const 2067) (i32.add (i32.const 65) (i32.and (i32.wrap_i64 (i64.shr_u (local.get $acc) (i64.const 48))) (i32.const 15))))
                (i32.store (i32.const 8) (i32.const 2064))
                (i32.store (i32.const 12) (i32.const 4))
                (return (i32.const 1))))
            (global.set $__heap_ptr
              (i32.and (i32.add (local.get $in_ptr) (i32.add (local.get $in_len) (i32.const 2079))) (i32.const -8)))
            (i32.store (i32.const 8) (local.get $in_ptr))
            (i32.store (i32.const 12) (local.get $in_len))
            (call $__ctb_capability_yield)
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 0)))
    "#;
    let wasm_bytes = wat_to_wasm(wat)?;
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(20);

    let mut req = DcMstring::new();
    req.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    req.push_char(DcChar::from_char('r'));
    req.push_char(dc::DC_BOOLEAN_TRUE);

    let mut live_resp = DcMstring::new();
    live_resp.push_str("recovered-text");

    let mut hasher = Sha256::new();
    for backend in [
        DcWasmExecutionBackend::Auto,
        DcWasmExecutionBackend::ForceTinyWasm,
    ] {
        let mut s_rec = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            &wasm_bytes,
            &req,
            None,
            limits,
            backend,
        )?;
        let mut rec_ctx = ExecutionContext::new(false)
            .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
            .with_quota_layer_decision(
                QuotaLayer::OuterSupervisor,
                PermissionDecision::Allow,
            )
            .with_quota_layer_decision(
                QuotaLayer::PinnedDocument,
                PermissionDecision::Allow,
            );
        let resolver = default_syntax_resolver();
        let rec_trace = rec_ctx.execute_wasm_session_with_trace(
            &mut s_rec,
            &req,
            |_, _, _| Ok(DcMstring::from("orig-deleted")),
        )?;
        let log = WasmReplayLog::from_execution(
            &req,
            None,
            limits.max_instructions_per_step,
            &rec_trace,
        )?;
        absorb_trace_canonical(&mut hasher, &rec_trace)?;

        // 1. Non-interactive watched replay under dual quota.
        let mut s_watch =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &wasm_bytes,
                &DcMstring::new(),
                None,
                DcWasmResourceLimits::default(),
                backend,
            )?;
        let mut watch_ctx = ExecutionContext::new(false)
            .with_quota_layer_decision(
                QuotaLayer::OuterSupervisor,
                PermissionDecision::Allow,
            )
            .with_quota_layer_decision(
                QuotaLayer::PinnedDocument,
                PermissionDecision::Deny,
            );
        let watch_trace =
            watch_ctx.replay_wasm_session_from_log(&mut s_watch, &log, None)?;
        ensure!(
            watch_trace.result == rec_trace.result,
            "Watched replay result mismatch on {backend:?}"
        );
        absorb_trace_canonical(&mut hasher, &watch_trace)?;

        // 2. Interactive "time machine" prefix replay + live divergence.
        let mut s_div = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            &wasm_bytes,
            &DcMstring::new(),
            None,
            DcWasmResourceLimits::default(),
            backend,
        )?;
        let cap_idx = log
            .host_responses
            .iter()
            .position(|r| matches!(r, WasmReplayHostResponse::CapabilityResponse(_)))
            .context("Expected CapabilityResponse in recorded log")?;
        let prefix = watch_ctx.replay_wasm_session_prefix_from_log(
            &mut s_div,
            &log,
            Some(cap_idx),
            None,
            None,
        )?;
        ensure!(
            prefix.paused_for_live_divergence
                && prefix.pending_capability_request == Some(req.clone()),
            "Unexpected time-machine prefix state on {backend:?}"
        );
        s_div.provide_capability_response(&live_resp)?;
        let mut live_ctx = ExecutionContext::new(false)
            .with_quota_layer_decision(
                QuotaLayer::OuterSupervisor,
                PermissionDecision::Allow,
            )
            .with_quota_layer_decision(
                QuotaLayer::PinnedDocument,
                PermissionDecision::Allow,
            );
        let div_trace = live_ctx.continue_diverged_session_default_with_trace(
            &mut s_div,
            resolver.as_ref(),
        )?;
        ensure!(
            div_trace.result.output == live_resp,
            "Unexpected diverged live output on {backend:?}"
        );
        absorb_trace_canonical(&mut hasher, &div_trace)?;
    }
    let digest_hex = encode_hex_sha256(&hasher.finalize());
    const EXPECTED_V3_DUAL_AND_DIVERGE_SHA256: &str =
        "09d59c59a5ec49c341e640c3fa61127e5f0d71871a14891136c9da0baace0639";
    ensure!(
        digest_hex == EXPECTED_V3_DUAL_AND_DIVERGE_SHA256,
        "Cross-arch V3 dual-quota/time-machine SHA-256 golden mismatch: got {digest_hex}, expected {EXPECTED_V3_DUAL_AND_DIVERGE_SHA256}"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_v2_replay_on_substitute_backed_graph_session_downgrades_to_tinywasm()
-> Result<()> {
    let resolver = default_syntax_resolver();
    let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
        .system_block_most_recent_node_id();
    let mut sub_session =
        ctb_formats_dcstring::converters::wasm::instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            ctb_formats_dcstring::dc::DC_CONVERT_DC_STRING_TO_WASM,
            &DcMstring::new(),
            resolver.as_ref(),
            DcWasmResourceLimits::default(),
            DcWasmExecutionBackend::Auto,
        )?
        .context("Expected Dc 2608 graph session")?;
    ensure!(
        sub_session.materialize_raw_wasm_bytes()?.is_some(),
        "Substitute-backed graph session must support lazy raw .wasm materialization"
    );

    let v2_limits = DcWasmResourceLimits {
        accounting_version: ctb_formats_dcstring::converters::wasm::WASM_V2_BYTECODE_ACCOUNTING_VERSION,
        ..DcWasmResourceLimits::default()
    };
    let v2_log = WasmReplayLog {
        schema_version: 2,
        kernel_pin_most_recent_node_id: head_pin,
        effective_config_bytes: v2_limits.encode_canonical_config_bytes(),
        initial_input: DcMstring::new(),
        host_responses: Vec::new(),
    };
    let mut replay_ctx = ExecutionContext::new(false);
    let trace = replay_ctx.replay_wasm_session_from_log(
        &mut sub_session,
        &v2_log,
        Some(resolver.as_ref()),
    )?;
    ensure!(
        !sub_session.used_native_substitute(),
        "V2 replay on substitute-backed session must downgrade to ForceTinyWasm"
    );
    ensure!(
        !trace.result.broke_out_early,
        "V2 downgraded replay should complete cleanly"
    );
    Ok(())
}
