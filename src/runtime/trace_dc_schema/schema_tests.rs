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


//! Unit tests for `trace_dc_schema`.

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
use ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record;
use ctb_formats_dcstring::dc;

/// Builds a 4-phase Dc-WASM routine that:
/// - Step 0 (`mem[64] == 0`): sets `mem[64] = 1`, yields current mailbox as frame #0 (`1`)
/// - Step 1 (`mem[64] == 1`): sets `mem[64] = 2`, requests capability #1 with current mailbox (`2`)
/// - Step 2 (`mem[64] == 2`): sets `mem[64] = 3`, yields capability #1 response as frame #1 (`1`)
/// - Step 3 (`mem[64] == 3`): sets `mem[64] = 4`, requests capability #2 with capability #1 response (`2`)
/// - Step 4 (`mem[64] == 4`): completes (`0`) with capability #2 response
fn build_two_capability_streaming_routine() -> Result<DcMstring> {
    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
    let mut doc = DcMstring::new();
    doc.push_char(DcChar::from_short(260));
    doc.push_char(DcChar::from_short(262));
    doc.push_char(DcChar::from_short(280));
    doc.push_char(i32_dc);
    doc.push_char(DcChar::from_short(263));

    // Echo input mailbox (0..8) -> output mailbox (8..16):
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
            d.push_char(DcChar::from_short(717)); // i32.eq
            d.push_char(DcChar::from_short(651)); // if (result i32)
            d.push_char(i32_dc);
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&64, d)?;
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&(phase + 1), d)?;
            d.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, d)?;
            u32::encode_dc_mixed(&2, d)?;
            u32::encode_dc_mixed(&0, d)?;
            d.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&status, d)?;
            d.push_char(DcChar::from_short(652)); // else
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

fn assert_strict_valid_replay_doc(doc: &DcMstr) -> Result<()> {
    let mut nav = DcDocumentNavigator::from_mstr(doc);
    nav.validate_document_strict()?;
    Ok(())
}

#[crate::ctb_test]
fn test_privilege_classification_uses_semantic_capability_verbs_and_rejects_ascii_strings()
-> Result<()> {
    let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();

    for (verb, expected) in [
        (
            dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            Privilege::SystemGraphQuery,
        ),
        (
            dc::DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
            Privilege::DirectRawSystemGraphQuery,
        ),
        (dc::DC_EXECUTE_PURE_WASM_PROGRAM, Privilege::ExecutePureWasm),
        (dc::DC_HOST_FILESYSTEM_OPERATION, Privilege::FileIo),
        (dc::DC_HOST_NETWORK_OPERATION, Privilege::Network),
        (
            dc::DC_HOST_CLOCK_TIMER_OPERATION,
            Privilege::HighResolutionTimers,
        ),
        (
            dc::DC_REQUEST_ADDITIONAL_COMPUTE_QUOTA,
            Privilege::ExcessiveCompute,
        ),
    ] {
        let mut req = DcMstring::new();
        req.push_char(verb);
        req.push_char(dc::DC_OPTIONAL_ABSENT);
        assert_eq!(
            Privilege::from_request_dc_with_resolver(&req, resolver.as_ref()),
            expected
        );
    }

    // Legacy ASCII capability strings must NOT scrape into privileges; they fail closed to
    // `Privilege::Unrecognized` and default to `PermissionDecision::Deny` with a structured
    // `Dc 552`..`Dc 553` error record.
    for legacy_ascii in [
        "FileIo",
        "file_io",
        "Network",
        "HighResolutionTimers",
        "ExcessiveCompute",
    ] {
        let mut req = DcMstring::new();
        req.push_str(legacy_ascii);
        let first_ch = legacy_ascii.chars().next().map(DcChar::from_char);
        let classified = Privilege::from_request_dc_with_resolver(
            &req,
            resolver.as_ref(),
        );
        assert_eq!(classified, Privilege::Unrecognized(first_ch));
        let ctx = ExecutionContext::new(false);
        assert_eq!(
            ctx.request_permission(&classified),
            PermissionDecision::Deny
        );
    }

    assert_eq!(
        Privilege::from_request_dc(&DcMstring::new()),
        Privilege::Unrecognized(None)
    );

    let deny_resp = ExecutionContext::default_capability_response(
        PermissionDecision::Deny,
    );
    let expected_err =
        encode_capability_error_record("Host capability denied by execution policy");
    assert_eq!(deny_resp, expected_err);
    assert_strict_valid_replay_doc(&deny_resp)?;
    Ok(())
}

#[crate::ctb_test]
fn test_pure_session_and_dc_1939_query_emit_zero_host_responses_and_replay_identically()
-> Result<()> {
    let shared = ctb_formats_dcstring::SeedGraphIndex::shared()?;
    let head_pin = shared
        .system_block_most_recent_node_id()
        .expect("System graph must have a most-recent node ID");
    let pinned_resolver =
        ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
            head_pin,
        )?;

    // Build a 1-capability routine that yields a frame, queries `Dc 1939` (`641 600`
    // watermark), and completes with the watermark response.
    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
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
    // Phase 0 -> status 1 (YieldFrame), Phase 1 -> status 2 (RequestCapability), Phase 2 -> status 0 (Complete)
    doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut doc)?;
    doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut doc)?;
    u32::encode_dc_mixed(&2, &mut doc)?;
    u32::encode_dc_mixed(&0, &mut doc)?;
    doc.push_char(DcChar::from_short(716)); // eqz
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
    doc.push_char(DcChar::from_short(717)); // eq 1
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

    // Initial input is `Dc 1939 Dc 641 Dc 600` (query active snapshot watermark):
    let mut query_input = DcMstring::new();
    query_input.push_char(dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
    query_input
        .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    query_input.push_char(dc::DC_WILDCARD_PATTERN);

    let mut live_session = DcWasmSession::from_dc_wasm_with_resolver(
        &doc,
        &query_input,
        Some(head_pin),
        pinned_resolver.as_ref(),
    )?;
    let mut live_ctx = ExecutionContext::new(false);
    let live_trace = live_ctx
        .execute_wasm_session_default_with_resolver_and_trace(
            &mut live_session,
            &query_input,
            pinned_resolver.as_ref(),
        )?;
    assert!(!live_trace.result.broke_out_early);
    assert_eq!(live_trace.result.frames.len(), 1);
    assert!(!live_trace.result.output.is_empty());
    assert_ne!(live_trace.result.output, query_input);

    let replay_log = WasmReplayLog::from_execution(
        &query_input,
        Some(head_pin),
        live_ctx.compute_quota_grant,
        &live_trace,
    )?;
    // Pure Dc 1939 query + yielded frame + completion output record ZERO host responses!
    assert!(replay_log.host_responses.is_empty());

    let encoded_doc = replay_log.to_dc_document()?;
    assert_strict_valid_replay_doc(&encoded_doc)?;

    let decoded_log = WasmReplayLog::from_dc_document(&encoded_doc)?;
    assert_eq!(decoded_log, replay_log);

    let mut replay_session = DcWasmSession::from_dc_wasm_with_resolver(
        &doc,
        &DcMstring::new(),
        Some(head_pin),
        pinned_resolver.as_ref(),
    )?;
    let mut replay_ctx = ExecutionContext::new(false);
    let replayed_trace = replay_ctx.replay_wasm_session_from_log(
        &mut replay_session,
        &decoded_log,
        None,
    )?;
    assert_eq!(replayed_trace, live_trace);
    Ok(())
}

#[crate::ctb_test]
fn test_effectful_multi_step_quota_denial_and_breakout_replay_from_output_free_dc_log()
-> Result<()> {
    let routine = build_two_capability_streaming_routine()?;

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

    // Tight compute quota (1 instruction/step) forces multiple `ComputeQuotaExhausted`
    // interruptions that must be resumed via recorded `Dc 1951` `HostComputeQuotaGrant`
    // entries during replay!
    let tight_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(1);
    let mut live_session =
        DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?
            .with_resource_limits(tight_limits);
    let mut live_ctx = ExecutionContext::new(false)
        .with_compute_quota_grant(20)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
        .with_privilege_decision(
            Privilege::Network,
            PermissionDecision::Deny,
        )
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let mut call_idx = 0usize;
    let net_req_clone = net_req.clone();
    let denied_clone = denied_resp.clone();
    let live_trace = live_ctx.execute_wasm_session_with_trace(
        &mut live_session,
        &fs_input,
        move |priv_kind, decision, _raw| {
            call_idx += 1;
            if call_idx == 1 {
                assert_eq!(priv_kind, &Privilege::FileIo);
                assert_eq!(decision, PermissionDecision::Allow);
                Ok(net_req_clone.clone())
            } else {
                assert_eq!(priv_kind, &Privilege::Network);
                assert_eq!(decision, PermissionDecision::Deny);
                Ok(denied_clone.clone())
            }
        },
    )?;
    assert!(!live_trace.result.broke_out_early);
    assert_eq!(live_trace.result.frames, vec![fs_input.clone(), net_req]);
    assert_eq!(live_trace.result.output, denied_resp);
    assert!(
        live_trace.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted { .. }
                ),
                decision: PermissionDecision::Allow,
                ..
            }
        )),
        "Expected at least one ComputeQuotaExhausted grant in live_trace"
    );

    let log = WasmReplayLog::from_execution(
        &fs_input,
        None,
        live_ctx.compute_quota_grant,
        &live_trace,
    )?;
    let encoded = log.to_dc_document()?;
    assert_strict_valid_replay_doc(&encoded)?;
    let decoded = WasmReplayLog::from_dc_document(&encoded)?;
    assert_eq!(decoded, log);

    // Replay under a fresh ExecutionContext whose live policies DENY FileIo and
    // ExcessiveCompute: replay must still reproduce `live_trace` strictly from `decoded`!
    let mut replay_session =
        DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
    let mut opposing_ctx = ExecutionContext::new(false)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Deny)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );
    let replayed = opposing_ctx.replay_wasm_session_from_log(
        &mut replay_session,
        &decoded,
        None,
    )?;
    assert_eq!(replayed, live_trace);

    // Also verify `BreakOutResumeNext` on capability interruption (`Dc 1952 Dc 1956`)
    // and external step-budget interruption (`Dc 1953`):
    let mut breakout_session =
        DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
    let mut breakout_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::FileIo,
            PermissionDecision::BreakOutResumeNext,
        );
    let breakout_trace = breakout_ctx
        .execute_wasm_session_default_with_trace(
            &mut breakout_session,
            &fs_input,
        )?;
    assert!(breakout_trace.result.broke_out_early);
    assert_eq!(breakout_trace.result.frames, vec![fs_input.clone()]);

    let breakout_log = WasmReplayLog::from_execution(
        &fs_input,
        None,
        breakout_ctx.compute_quota_grant,
        &breakout_trace,
    )?;
    let breakout_doc = breakout_log.to_dc_document()?;
    assert_strict_valid_replay_doc(&breakout_doc)?;
    let breakout_decoded = WasmReplayLog::from_dc_document(&breakout_doc)?;
    let mut breakout_replay_session =
        DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
    let breakout_replayed = opposing_ctx.replay_wasm_session_from_log(
        &mut breakout_replay_session,
        &breakout_decoded,
        None,
    )?;
    assert_eq!(breakout_replayed, breakout_trace);

    // External host step interruption after 1 completed step (`Dc 1953`):
    let mut ext_session =
        DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
    let mut ext_ctx = ExecutionContext::new(false).with_privilege_decision(
        Privilege::ExcessiveCompute,
        PermissionDecision::Deny,
    );
    ext_ctx.max_compute_steps = 1;
    let ext_trace = ext_ctx
        .execute_wasm_session_default_with_trace(&mut ext_session, &fs_input)?;
    assert!(ext_trace.result.broke_out_early);
    let ext_log = WasmReplayLog::from_execution(
        &fs_input,
        None,
        ext_ctx.compute_quota_grant,
        &ext_trace,
    )?;
    assert_eq!(
        ext_log.host_responses,
        vec![WasmReplayHostResponse::ExternalStepInterruption {
            after_logical_steps: 1,
            decision: PermissionDecision::Deny,
        }]
    );
    let ext_doc = ext_log.to_dc_document()?;
    assert_strict_valid_replay_doc(&ext_doc)?;
    let ext_decoded = WasmReplayLog::from_dc_document(&ext_doc)?;
    let mut ext_replay_session =
        DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
    let ext_replayed = opposing_ctx.replay_wasm_session_from_log(
        &mut ext_replay_session,
        &ext_decoded,
        None,
    )?;
    assert_eq!(ext_replayed, ext_trace);
    Ok(())
}

#[crate::ctb_test]
fn test_replay_log_rejects_unknown_schema_version_invalid_pin_and_trailing_responses()
-> Result<()> {
    let routine = build_two_capability_streaming_routine()?;
    let mut fs_input = DcMstring::new();
    fs_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    fs_input.push_char(DcChar::from_char('r'));
    fs_input.push_char(dc::DC_BOOLEAN_TRUE);

    let mut session =
        DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
    let mut ctx = ExecutionContext::new(false).with_privilege_decision(
        Privilege::FileIo,
        PermissionDecision::Allow,
    );
    let trace =
        ctx.execute_wasm_session_default_with_trace(&mut session, &fs_input)?;
    let log = WasmReplayLog::from_execution(
        &fs_input,
        None,
        ctx.compute_quota_grant,
        &trace,
    )?;

    // 1. Unsupported schema_version rejected on encode, decode, and replay:
    let mut bad_ver = log.clone();
    bad_ver.schema_version = 99;
    assert!(bad_ver.to_dc_document().is_err());

    let mut forged_wire = WasmReplayLogDcV1 {
        schema_version: 99,
        kernel_pin: KernelPinDcV1::Absent,
        effective_config_bytes: BinaryPayload(
            log.effective_config_bytes.clone(),
        ),
        initial_input_dcmm: BinaryPayload(fs_input.as_bytes().to_vec()),
        host_responses: Vec::new(),
    };
    let mut forged_doc = DcMstring::new();
    forged_wire.encode_dc_mixed_to_with_context(
        &mut forged_doc.writer(),
        &SharedValueContext::default(),
    )?;
    let ver_err = WasmReplayLog::from_dc_document(&forged_doc)
        .expect_err("Schema version 99 must be rejected");
    assert!(
        ver_err
            .to_string()
            .contains("Unsupported ExecutionReplaySchemaVersion"),
        "Unexpected error: {ver_err}"
    );

    // 2. Non-System-block `Dc 641` pin rejected (both legacy v3 and v4):
    forged_wire.schema_version = LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION;
    forged_wire.kernel_pin =
        KernelPinDcV1::SystemMostRecent(DcChar::from_u128(4_000_000));
    let mut bad_pin_doc = DcMstring::new();
    forged_wire.encode_dc_mixed_to_with_context(
        &mut bad_pin_doc.writer(),
        &SharedValueContext::default(),
    )?;
    assert!(WasmReplayLog::from_dc_document(&bad_pin_doc).is_err());

    let forged_v4_bad_pin = WasmReplayLogDcV4 {
        schema_version: WASM_REPLAY_LOG_SCHEMA_VERSION,
        kernel_pin: DcOptionalPinDescription(Some(
            DcPinDescription::from_system_node_id(4_000_000),
        )),
        effective_limits: log.effective_limits.clone(),
        initial_input: fs_input.clone(),
        events: Vec::new(),
        observations: Vec::new(),
        extra_critical_items: Vec::new(),
    };
    let mut bad_v4_pin_doc = DcMstring::new();
    forged_v4_bad_pin.encode_dc_mixed_to_with_context(
        &mut bad_v4_pin_doc.writer(),
        &SharedValueContext::default(),
    )?;
    assert!(WasmReplayLog::from_dc_document(&bad_v4_pin_doc).is_err());

    // 3. Trailing unconsumed `host_responses` rejected during replay:
    let mut trailing_log = log;
    trailing_log
        .host_responses
        .push(WasmReplayHostResponse::ComputeQuotaGrant(100));
    let mut replay_session =
        DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
    let mut replay_ctx = ExecutionContext::new(false);
    let trailing_err = replay_ctx
        .replay_wasm_session_from_log(
            &mut replay_session,
            &trailing_log,
            None,
        )
        .expect_err("Unconsumed trailing host responses must fail replay");
    assert!(
        trailing_err
            .to_string()
            .contains("unconsumed host interruption response"),
        "Unexpected error: {trailing_err}"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_replay_shared_quota_dc_1940_compute_quota_grant_roundtrip()
-> Result<()> {
    // Build a 1-capability routine: Step 0 forwards input mailbox as a
    // capability request (`2`), Step 1 completes (`0`) with the response.
    let parent = ctb_formats_dcstring::converters::wat::wat_to_dcmstring(
        r#"(module
          (memory (export "memory") 1)
          (func (export "step") (result i32)
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (if (result i32) (i32.eqz (i32.load (i32.const 64)))
              (then (i32.store (i32.const 64) (i32.const 1)) (i32.const 2))
              (else (i32.const 0)))))"#,
    )?;
    let child = ctb_formats_dcstring::converters::wat::wat_to_dcmstring(
        r#"(module
          (memory (export "memory") 1)
          (func (export "step") (result i32) (local $i i32)
            (loop $l
              (local.set $i (i32.add (local.get $i) (i32.const 1)))
              (br_if $l (i32.lt_u (local.get $i) (i32.const 80))))
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 0)))"#,
    )?;
    let mut req_input = DcMstring::new();
    req_input.push_char(dc::DC_EXECUTE_PURE_WASM_PROGRAM);
    for ch in child.to_dc_string()?.chars() {
        req_input.push_char(ch);
    }
    "!".encode_dc_mixed(&mut req_input)?;

    let limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(50);
    let shared_quota =
        ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
            limits,
        );
    let mut session =
        DcWasmSession::from_dc_wasm(&parent, &req_input, None)?
            .with_shared_task_quota(shared_quota)?;
    let mut ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        )
        .with_compute_quota_grant(500);
    let trace =
        ctx.execute_wasm_session_default_with_trace(&mut session, &req_input)?;
    assert!(!trace.result.broke_out_early);
    assert!(trace.events.iter().any(|e| matches!(
        e,
        WasmTraceEvent::ResourceInterruption {
            interruption: Some(WasmResourceInterruption::ComputeQuotaExhausted { .. }),
            decision: PermissionDecision::Allow,
            ..
        }
    )));

    let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
        .system_block_most_recent_node_id();
    let log = WasmReplayLog::from_execution(
        &req_input,
        head_pin,
        ctx.compute_quota_grant,
        &trace,
    )?;
    let log_doc = log.to_dc_document()?;
    assert_strict_valid_replay_doc(&log_doc)?;
    let decoded = WasmReplayLog::from_dc_document(&log_doc)?;

    let mut replay_session =
        DcWasmSession::from_dc_wasm(&parent, &DcMstring::new(), None)?;
    let mut opposing_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );
    let replayed = opposing_ctx.replay_wasm_session_from_log(
        &mut replay_session,
        &decoded,
        None,
    )?;
    assert_eq!(replayed, trace);
    Ok(())
}

#[crate::ctb_test]
fn test_dual_quota_outer_supervisor_enforced_over_watched_replay() -> Result<()> {
    use ctb_formats_dcstring::converters::wat::wat_to_wasm;

    // Spin 100 loop iterations and return 'Z':
    let wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $i i32)
        (set $i 100)
        (block $done
          (loop $lp
            (br_if $done (i32.eqz $i))
            (set $i (i32.sub $i 1))
            (br $lp)))
        (i32.store8 256 90)
        (i32.store 8 256)
        (i32.store 12 1)
        (i32.const 0)))"#;
    let wasm_bytes = wat_to_wasm(wat)?;
    let input = DcMstring::new();
    let recorded_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(5_000);
    let mut rec_session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        &input,
        None,
        recorded_limits,
    )?;
    let mut rec_ctx = ExecutionContext::new(false);
    let recorded_trace = rec_ctx
        .execute_wasm_session_default_with_trace(&mut rec_session, &input)?;
    assert!(!recorded_trace.result.broke_out_early);

    let log = WasmReplayLog::from_execution(
        &input,
        None,
        rec_ctx.compute_quota_grant,
        &recorded_trace,
    )?;

    // 1. Tight outer (`HEAD`) supervisor quota (`25` units) with `Deny` must stop
    //    watched replay even though the inner recorded `P` quota (`5_000`) was generous.
    let tight_outer =
        DcWasmResourceLimits::default().with_max_instructions_per_step(25);
    let mut deny_session =
        DcWasmSession::from_wasm_bytes(&wasm_bytes, &input, None)?;
    let mut deny_ctx = ExecutionContext::new(false)
        .with_outer_supervisor_limits(tight_outer)
        .with_quota_layer_decision(
            QuotaLayer::OuterSupervisor,
            PermissionDecision::Deny,
        );
    let denied_replay = deny_ctx.replay_wasm_session_from_log(
        &mut deny_session,
        &log,
        None,
    )?;
    assert!(denied_replay.result.broke_out_early);
    assert!(denied_replay.ensure_not_denied().is_err());

    // 2. Auto-allowing `OuterSupervisor` while keeping `PinnedDocument` strict
    //    preserves 1:1 exact watched replay trace events and output.
    let mut allow_session =
        DcWasmSession::from_wasm_bytes(&wasm_bytes, &input, None)?;
    let mut allow_ctx = ExecutionContext::new(false)
        .with_outer_supervisor_limits(tight_outer)
        .with_compute_quota_grant(500)
        .with_quota_layer_decision(
            QuotaLayer::OuterSupervisor,
            PermissionDecision::Allow,
        )
        .with_quota_layer_decision(
            QuotaLayer::PinnedDocument,
            PermissionDecision::Deny,
        );
    let allowed_replay = allow_ctx.replay_wasm_session_from_log(
        &mut allow_session,
        &log,
        None,
    )?;
    assert_eq!(allowed_replay, recorded_trace);
    Ok(())
}

#[crate::ctb_test]
fn test_time_machine_prefix_replay_and_interactive_live_divergence() -> Result<()> {
    let routine_doc = build_two_capability_streaming_routine()?;
    let mut initial_input = DcMstring::new();
    initial_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    initial_input.push_char(DcChar::from_char('1'));

    let mut resp1 = DcMstring::new();
    resp1.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    resp1.push_char(DcChar::from_char('A'));

    let mut resp2_deleted = DcMstring::new();
    resp2_deleted.push_char(DcChar::from_char('X'));

    // Record full session where capability #1 returned `resp1` ("1A" -> frame #1)
    // and capability #2 returned `resp2_deleted` ("X" -> accidentally deleted text).
    let mut rec_session =
        DcWasmSession::from_dc_wasm(&routine_doc, &initial_input, None)?;
    let mut rec_ctx = ExecutionContext::new(false).with_privilege_decision(
        Privilege::FileIo,
        PermissionDecision::Allow,
    );
    let mut cap_turn = 0usize;
    let r1_clone = resp1.clone();
    let r2_clone = resp2_deleted.clone();
    let full_trace = rec_ctx.execute_wasm_session_with_trace(
        &mut rec_session,
        &initial_input,
        move |_priv, _dec, _req| {
            cap_turn += 1;
            if cap_turn == 1 {
                Ok(r1_clone.clone())
            } else {
                Ok(r2_clone.clone())
            }
        },
    )?;
    assert!(!full_trace.result.broke_out_early);
    assert_eq!(full_trace.result.output, resp2_deleted);

    let log = WasmReplayLog::from_execution(
        &initial_input,
        None,
        rec_ctx.compute_quota_grant,
        &full_trace,
    )?;
    assert_eq!(log.host_responses.len(), 2);

    // "Time machine" replay: replay up to `max_host_responses = Some(1)` so frame #0
    // and frame #1 (`resp1`, before deletion!) are reconstructed and the session pauses
    // live right at capability #2!
    let mut live_session =
        DcWasmSession::from_dc_wasm(&routine_doc, &DcMstring::new(), None)?;
    let mut tm_ctx = ExecutionContext::new(false)
        .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
        .with_outer_supervisor_limits(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(50_000),
        );
    let prefix = tm_ctx.replay_wasm_session_prefix_from_log(
        &mut live_session,
        &log,
        Some(1),
        None,
        None,
    )?;
    assert!(prefix.paused_for_live_divergence);
    assert_eq!(prefix.consumed_host_responses, 1);
    assert_eq!(prefix.trace.result.frames, vec![initial_input, resp1.clone()]);
    assert_eq!(prefix.pending_capability_request, Some(resp1));

    // Jump in live: supply `"R"` ("recovered text") instead of `"X"` and continue!
    let mut recovered = DcMstring::new();
    recovered.push_char(DcChar::from_char('R'));
    live_session.provide_capability_response(&recovered)?;
    let diverged_trace = tm_ctx.continue_diverged_session_with_trace(
        &mut live_session,
        None,
        |_priv, _dec, _req| Ok(DcMstring::new()),
    )?;
    assert!(!diverged_trace.result.broke_out_early);
    assert_eq!(diverged_trace.result.output, recovered);
    Ok(())
}

#[crate::ctb_test]
fn test_replay_log_v2_headerless_mailbox_and_v1_dcmm_backward_compat()
-> Result<()> {
    assert_eq!(WASM_REPLAY_LOG_SCHEMA_VERSION, 4);
    let routine_doc = build_two_capability_streaming_routine()?;
    let mut initial_input = DcMstring::new();
    initial_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    initial_input.push_char(DcChar::from_char('h'));

    let mut cap_resp = DcMstring::new();
    cap_resp.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    cap_resp.push_char(DcChar::from_char('K'));

    let mut rec_session =
        DcWasmSession::from_dc_wasm(&routine_doc, &initial_input, None)?;
    let mut rec_ctx = ExecutionContext::new(false).with_privilege_decision(
        Privilege::FileIo,
        PermissionDecision::Allow,
    );
    let resp_clone = cap_resp.clone();
    let live_trace = rec_ctx.execute_wasm_session_with_trace(
        &mut rec_session,
        &initial_input,
        move |_priv, _dec, _req| Ok(resp_clone.clone()),
    )?;

    let v4_log = WasmReplayLog::from_execution(
        &initial_input,
        None,
        rec_ctx.compute_quota_grant,
        &live_trace,
    )?;
    assert_eq!(v4_log.schema_version, 4);
    assert_eq!(v4_log.host_responses.len(), 2);

    let mut v3_log = v4_log.clone();
    v3_log.schema_version = 3;

    let mut v2_log = v4_log.clone();
    v2_log.schema_version = 2;

    let mut v1_log = v4_log.clone();
    v1_log.schema_version = 1;

    let v4_doc = v4_log.to_dc_document()?;
    let v3_doc = v3_log.to_dc_document()?;
    let v2_doc = v2_log.to_dc_document()?;
    let v1_doc = v1_log.to_dc_document()?;
    assert_strict_valid_replay_doc(&v4_doc)?;
    assert_strict_valid_replay_doc(&v3_doc)?;
    assert_strict_valid_replay_doc(&v2_doc)?;
    assert_strict_valid_replay_doc(&v1_doc)?;

    // Schema v4 uses ZERO binary sections for pure semantic sessions!
    assert!(
        v4_doc.chunks().all(|c| matches!(
            c,
            ctb_formats_dcstring::DcMixedChunk::Text(_)
        )),
        "Schema v4 pure semantic replay log must contain zero DcMM binary sections"
    );

    // `--normalize all` must NOT rewrite `!`-deprecated Dc 1947..1950 in v1–v3 logs.
    let (norm_v3, _) =
        ctb_formats_dcstring::normalize_dcmstring_all(&v3_doc, false)?;
    assert_eq!(WasmReplayLog::from_dc_document(&norm_v3)?, v3_log);

    // Schema v3 (and legacy v2) strip the 21-byte `DcMM\0 + UUID` header from `Dc 1948`
    // (`initial_input`) and both `Dc 1950` (`CapabilityResponse`) entries = 63 bytes saved!
    assert_eq!(
        v1_doc.as_bytes().len().saturating_sub(v3_doc.as_bytes().len()),
        3 * ctb_formats_dcstring::DCMM_HEADER_LEN
    );
    assert_eq!(
        v1_doc.as_bytes().len().saturating_sub(v2_doc.as_bytes().len()),
        3 * ctb_formats_dcstring::DCMM_HEADER_LEN
    );

    let decoded_v4 = WasmReplayLog::from_dc_document(&v4_doc)?;
    let decoded_v3 = WasmReplayLog::from_dc_document(&v3_doc)?;
    let decoded_v2 = WasmReplayLog::from_dc_document(&v2_doc)?;
    let decoded_v1 = WasmReplayLog::from_dc_document(&v1_doc)?;
    assert_eq!(decoded_v4, v4_log);
    assert_eq!(decoded_v3, v3_log);
    assert_eq!(decoded_v2, v2_log);
    assert_eq!(decoded_v1, v1_log);

    // Legacy v2 writer MUST reject un-disambiguatable literal Dc 203 + U+0000.
    let mut ambig = DcMstring::new();
    ambig.push_char(DcChar::from_short(203));
    ambig.push_char('\0');
    let mut ambig_v4 = v4_log.clone();
    ambig_v4.initial_input = ambig.clone();
    assert!(ambig_v4.to_dc_document().is_ok());
    let mut ambig_v3 = v3_log.clone();
    ambig_v3.initial_input = ambig.clone();
    assert!(ambig_v3.to_dc_document().is_ok());
    let mut ambig_v2 = v2_log.clone();
    ambig_v2.initial_input = ambig;
    assert!(ambig_v2.to_dc_document().is_err());

    for log_variant in [&decoded_v4, &decoded_v3, &decoded_v2, &decoded_v1] {
        let mut replay_session = DcWasmSession::from_dc_wasm(
            &routine_doc,
            &DcMstring::new(),
            None,
        )?;
        let mut replay_ctx = ExecutionContext::new(false);
        let replayed = replay_ctx.replay_wasm_session_from_log(
            &mut replay_session,
            log_variant,
            None,
        )?;
        assert_eq!(replayed, live_trace);
    }
    Ok(())
}

#[crate::ctb_test]
fn test_unpinned_replay_log_rejects_omitted_pure_graph_allows() -> Result<()> {
    let input = DcMstring::from("q");
    let trace = WasmExecutionTrace {
        supervisor_revision_node_id: None,
        kernel_pin_most_recent_node_id: None,
        dependency_snapshot_node_ids: Vec::new(),
        accounting_version: 3,
        effective_config_bytes:
            DcWasmResourceLimits::default().encode_canonical_config_bytes(),
        result: WasmExecutionResult {
            output: DcMstring::new(),
            frames: Vec::new(),
            broke_out_early: false,
        },
        events: vec![WasmTraceEvent::CapabilityInteraction {
            logical_step: 0,
            request: input.clone(),
            privilege: Privilege::SystemGraphQuery,
            decision: PermissionDecision::Allow,
            response: DcMstring::new(),
        }],
        cumulative_trace_bytes: 0,
        last_interrupted_op_ordinal: None,
        last_interrupted_op_required_cost: None,
    };
    let err = WasmReplayLog::from_execution(&input, None, 100, &trace)
        .expect_err("omitting pure Dc 1939 allow without Dc 1946 pin must fail");
    assert!(
        err.to_string().contains("Dc 1946"),
        "Unexpected error: {err:#}"
    );
    Ok(())
}

#[crate::ctb_test]
fn test_dual_quota_outer_supervisor_allow_and_variable_grants_roundtrip()
-> Result<()> {
    let input = DcMstring::from("x");
    let trace = WasmExecutionTrace {
        supervisor_revision_node_id: None,
        kernel_pin_most_recent_node_id: None,
        dependency_snapshot_node_ids: Vec::new(),
        accounting_version: 3,
        effective_config_bytes:
            DcWasmResourceLimits::default().encode_canonical_config_bytes(),
        result: WasmExecutionResult {
            output: DcMstring::new(),
            frames: Vec::new(),
            broke_out_early: false,
        },
        events: vec![
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 50,
                    },
                ),
                decision: PermissionDecision::Allow,
                quota_layer: Some(QuotaLayer::OuterSupervisor),
                granted_units: Some(999),
            },
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 10,
                    },
                ),
                decision: PermissionDecision::Allow,
                quota_layer: Some(QuotaLayer::PinnedDocument),
                granted_units: Some(25),
            },
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 35,
                    },
                ),
                decision: PermissionDecision::Allow,
                quota_layer: Some(QuotaLayer::PinnedDocument),
                granted_units: Some(77),
            },
        ],
        cumulative_trace_bytes: 0,
        last_interrupted_op_ordinal: None,
        last_interrupted_op_required_cost: None,
    };

    let log = WasmReplayLog::from_execution(&input, None, 1, &trace)?;
    assert_eq!(
        log.host_responses,
        vec![
            WasmReplayHostResponse::ComputeQuotaGrant(25),
            WasmReplayHostResponse::ComputeQuotaGrant(77),
        ]
    );
    Ok(())
}

#[crate::ctb_test]
fn test_outer_supervisor_deny_excluded_from_log_and_pure_cap_pinned_quota_layer()
-> Result<()> {
    // 1. `QuotaLayer::OuterSupervisor` `Deny` and `BreakOutResumeNext` must never be
    //    serialized into `WasmReplayLog.host_responses` (`Dc 1952`).
    let input = DcMstring::from("x");
    for outer_decision in [
        PermissionDecision::Deny,
        PermissionDecision::BreakOutResumeNext,
    ] {
        let trace = WasmExecutionTrace {
            supervisor_revision_node_id: None,
            kernel_pin_most_recent_node_id: None,
            dependency_snapshot_node_ids: Vec::new(),
            accounting_version: 3,
            effective_config_bytes: DcWasmResourceLimits::default()
                .encode_canonical_config_bytes(),
            result: WasmExecutionResult {
                output: DcMstring::new(),
                frames: Vec::new(),
                broke_out_early: true,
            },
            events: vec![WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 50,
                    },
                ),
                decision: outer_decision,
                quota_layer: Some(QuotaLayer::OuterSupervisor),
                granted_units: None,
            }],
            cumulative_trace_bytes: 0,
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
        };
        let log = WasmReplayLog::from_execution(&input, None, 1, &trace)?;
        assert!(
            log.host_responses.is_empty(),
            "OuterSupervisor {outer_decision:?} must not serialize into WasmReplayLog"
        );
    }

    // 2. Pure-graph capability (`Dc 1940 "Execute pure WASM program"`) compute-quota
    //    exhaustion uses `QuotaLayer::PinnedDocument` in both live execution and replay.
    let child_spin_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $i i32)
        (loop $spin
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br_if $spin (i32.lt_u (local.get $i) (i32.const 500))))
        (i32.const 0)))"#;
    let child_prog = ctb_formats_dcstring::wat_to_dcmstring(child_spin_wat)?;
    let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let head_wm = resolver
        .seed_graph()
        .and_then(ctb_formats_dcstring::SeedGraphIndex::system_block_most_recent_node_id)
        .context("Missing bundled System-graph watermark")?;
    let mut cap_req = DcMstring::new();
    cap_req.push_char(dc::DC_EXECUTE_PURE_WASM_PROGRAM);
    for ch in child_prog.to_dc_string()?.chars() {
        cap_req.push_char(ch);
    }
    let quoted_empty =
        crate::SystemSupervisorAdmission::quote_dc_document_as_string_literal(
            &DcMstring::new(),
            resolver.as_ref(),
        )?;
    for ch in quoted_empty {
        cap_req.push_char(ch);
    }

    let caller_wat = r#"(module
      (memory (export "memory") 1)
      (func $__ctb_capability_yield (export "__ctb_capability_yield"))
      (func (export "step") (result i32)
        (i32.store (i32.const 8) (i32.load (i32.const 0)))
        (i32.store (i32.const 12) (i32.load (i32.const 4)))
        (call $__ctb_capability_yield)
        (i32.const 0)))"#;
    let caller_wasm = ctb_formats_dcstring::wat_to_wasm(caller_wat)?;
    let tight_limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(60);
    let mut live_session = DcWasmSession::from_wasm_bytes_with_limits(
        &caller_wasm,
        &cap_req,
        Some(head_wm),
        tight_limits,
    )?;
    // Global ExcessiveCompute is Allow, while QuotaLayer::PinnedDocument is Deny:
    // pure capability quota exhaustion must consult QuotaLayer::PinnedDocument!
    let mut live_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        )
        .with_quota_layer_decision(
            QuotaLayer::PinnedDocument,
            PermissionDecision::Deny,
        );
    let live_trace = live_ctx
        .execute_wasm_session_default_with_resolver_and_trace(
            &mut live_session,
            &cap_req,
            resolver.as_ref(),
        )?;
    assert!(live_trace.result.broke_out_early);
    assert!(matches!(
        live_trace.events.last(),
        Some(WasmTraceEvent::ResourceInterruption {
            decision: PermissionDecision::Deny,
            quota_layer: Some(QuotaLayer::PinnedDocument),
            ..
        })
    ));

    let log = WasmReplayLog::from_execution(
        &cap_req,
        Some(head_wm),
        live_ctx.compute_quota_grant,
        &live_trace,
    )?;
    assert_eq!(
        log.host_responses,
        vec![WasmReplayHostResponse::InterruptionTermination(
            PermissionDecision::Deny
        )]
    );

    let mut replay_session = DcWasmSession::from_wasm_bytes_with_limits(
        &caller_wasm,
        &DcMstring::new(),
        Some(head_wm),
        tight_limits,
    )?;
    let mut replay_ctx = ExecutionContext::new(false);
    let replayed = replay_ctx.replay_wasm_session_from_log(
        &mut replay_session,
        &log,
        Some(resolver.as_ref()),
    )?;
    assert_eq!(replayed, live_trace);
    Ok(())
}

#[crate::ctb_test]
fn test_replay_pin_authority_narrows_head_resolver_and_rejects_contradictory_pins()
-> Result<()> {
    use ctb_formats_dcstring::{DcShorthand, LedgerNode, SeedGraphIndex};
    use ctb_formats_dcstring::syntax::DatasetRuleResolver;

    let base_sg = SeedGraphIndex::shared()?;
    let base_wm = base_sg
        .system_block_most_recent_node_id()
        .context("Missing bundled System-graph watermark")?;
    let pin_old = base_wm;
    let pin_v1 = base_wm.saturating_add(10);
    let pin_v2 = base_wm.saturating_add(20);

    let mut nodes = base_sg.nodes().to_vec();
    nodes.push(LedgerNode {
        id: pin_v1,
        tokens: vec![DcShorthand::Short(260), DcShorthand::Unicode(0x31), DcShorthand::Short(261)],
        comment: String::new(),
        created_ns: None,
    });
    nodes.push(LedgerNode {
        id: pin_v2,
        tokens: vec![DcShorthand::Short(260), DcShorthand::Unicode(0x32), DcShorthand::Short(261)],
        comment: String::new(),
        created_ns: None,
    });

    let sg_old = std::sync::Arc::new(
        SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), pin_old),
    );
    let sg_v1 = std::sync::Arc::new(
        SeedGraphIndex::from_nodes_at_most_recent(nodes.clone(), pin_v1),
    );
    let sg_v2 = std::sync::Arc::new(
        SeedGraphIndex::from_nodes_at_most_recent(nodes, pin_v2),
    );
    let res_old = DatasetRuleResolver::from_seed_graph_arc(sg_old)?;
    let res_v1 = DatasetRuleResolver::from_seed_graph_arc(sg_v1)?;
    let res_v2 = DatasetRuleResolver::from_seed_graph_arc(sg_v2)?;

    // Guest WASM step 0 requests un-wrapped `[Dc 1961, Dc 641, Dc 600]` (watermark query),
    // step 1 echoes response and completes.
    let query_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (if (result i32) (i32.eq (i32.load (i32.const 4096)) (i32.const 0))
          (then
            (i32.store (i32.const 4096) (i32.const 1))
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 2))
          (else
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 0)))))"#;
    let wasm = ctb_formats_dcstring::converters::wat::wat_to_wasm(query_wat)?;
    let mut wm_req = DcMstring::new();
    wm_req.push_char(dc::DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH);
    wm_req.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    wm_req.push_char(dc::DC_WILDCARD_PATTERN);

    // Record live execution at `pin_v1`: response `[Dc 641, l<pin_v1>]` is omitted from `log.host_responses`.
    let mut live_session =
        DcWasmSession::from_wasm_bytes(&wasm, &wm_req, Some(pin_v1))?;
    let mut live_ctx = ExecutionContext::new(false);
    let live_trace = live_ctx
        .execute_wasm_session_default_with_resolver_and_trace(
            &mut live_session,
            &wm_req,
            &res_v1,
        )?;
    let mut expected_v1 = DcMstring::new();
    expected_v1.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    expected_v1.push_char(DcChar::from_u128(pin_v1));
    assert_eq!(live_trace.result.output, expected_v1);

    let log_v1 = WasmReplayLog::from_execution(
        &wm_req,
        Some(pin_v1),
        live_ctx.compute_quota_grant,
        &live_trace,
    )?;
    assert!(log_v1.host_responses.is_empty());

    // 1. Replaying `log_v1` while passing un-narrowed `&res_v2` (`HEAD = pin_v2`) must
    //    narrow `active_resolver` to `pin_v1` (both for an unpinned session and a `pin_v1`
    //    session) so the guest observes `l<pin_v1>`, NEVER `l<pin_v2>`!
    let mut replay_unpinned_sess =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), None)?;
    let mut replay_ctx = ExecutionContext::new(false);
    let replayed_unpinned_on_v2 = replay_ctx.replay_wasm_session_from_log(
        &mut replay_unpinned_sess,
        &log_v1,
        Some(&res_v2),
    )?;
    assert_eq!(replayed_unpinned_on_v2.result, live_trace.result);
    assert_eq!(replayed_unpinned_on_v2.events, live_trace.events);

    let mut replay_pinned_sess =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), Some(pin_v1))?;
    let replayed_on_v2 = replay_ctx.replay_wasm_session_from_log(
        &mut replay_pinned_sess,
        &log_v1,
        Some(&res_v2),
    )?;
    assert_eq!(replayed_on_v2, live_trace);

    // 2. Replaying `log_v1` against `&res_old` (`watermark = pin_old < pin_v1`) must fail explicitly.
    let mut old_sess =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), Some(pin_v1))?;
    let old_err = replay_ctx
        .replay_wasm_session_from_log(&mut old_sess, &log_v1, Some(&res_old))
        .expect_err("Older graph snapshot must be rejected");
    assert!(
        old_err
            .to_string()
            .contains("older than recorded replay pin"),
        "Unexpected error: {old_err:#}"
    );

    // 3. Replaying `log_v1` on a session pre-pinned to `Some(pin_v2)` (`> pin_v1`) must fail.
    let mut contrad_sess =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), Some(pin_v2))?;
    assert!(
        replay_ctx
            .replay_wasm_session_from_log(
                &mut contrad_sess,
                &log_v1,
                Some(&res_v2),
            )
            .is_err()
    );

    // 4. Replaying an unpinned log (`Dc 1946 = None`) on a pinned session (`Some(pin_v1)`) must fail.
    let mut unpinned_log = log_v1.clone();
    unpinned_log.kernel_pin_most_recent_node_id = None;
    let mut pinned_sess_vs_none =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), Some(pin_v1))?;
    assert!(
        replay_ctx
            .replay_wasm_session_from_log(
                &mut pinned_sess_vs_none,
                &unpinned_log,
                Some(&res_v1),
            )
            .is_err()
    );

    // 5. `replay_dc_document_from_log` rejects inline `Dc 641 l<pin_v2>` > `Dc 1946 l<pin_v1>`
    //    and inline `Dc 641 l<pin_v1>` vs. unpinned `Dc 1946 = None`.
    let mut doc_pinned_v2 = DcMstring::new();
    doc_pinned_v2.push_char(dc::DC_BEGIN_PIN_DESCRIPTION);
    doc_pinned_v2.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    doc_pinned_v2.push_char(DcChar::from_u128(pin_v2));
    doc_pinned_v2.push_char(dc::DC_END_PIN_DESCRIPTION);
    doc_pinned_v2.push_char(DcChar::from_char('x'));
    assert!(
        replay_ctx
            .replay_dc_document_from_log(&doc_pinned_v2, &log_v1, &res_v2)
            .is_err()
    );
    assert!(
        replay_ctx
            .replay_dc_document_from_log(&doc_pinned_v2, &unpinned_log, &res_v2)
            .is_err()
    );

    // 6. Policy-blocking `DirectRawSystemGraphQuery` during `replay_wasm_session_from_log`
    //    freezes the session at step 0 (`GraphResolutionBlocked`), and resuming with `Allow`
    //    unfreezes and completes with `expected_v1`!
    let mut blocked_replay_sess =
        DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), Some(pin_v1))?;
    let mut blocked_replay_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::DirectRawSystemGraphQuery,
            PermissionDecision::Deny,
        );
    let frozen_replay = blocked_replay_ctx.replay_wasm_session_from_log(
        &mut blocked_replay_sess,
        &log_v1,
        Some(&res_v2),
    )?;
    assert!(frozen_replay.result.broke_out_early);
    assert!(matches!(
        frozen_replay.blocked_graph_resolution().map(|(_, _, _, r)| r),
        Some(ctb_formats_dcstring::WasmGraphResolutionBlocked::PolicyBlocked { .. })
    ));
    assert_eq!(
        blocked_replay_sess.pending_capability_request(),
        Some(wm_req.as_mstr())
    );

    let mut resume_ctx = ExecutionContext::new(false);
    let unfrozen = resume_ctx.continue_diverged_session_default_with_trace(
        &mut blocked_replay_sess,
        &res_v1,
    )?;
    assert!(!unfrozen.result.broke_out_early);
    assert_eq!(unfrozen.result.output, expected_v1);
    Ok(())
}
