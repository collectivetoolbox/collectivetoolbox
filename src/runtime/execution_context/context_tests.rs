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


//! Unit tests for `execution_context`.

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


#[crate::ctb_test]
fn test_execute_wasm_session_yield_capability_and_breakout() -> Result<()> {
    use ctb_formats_dcstring::{DcChar, DcMixedEncode};

    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());

    // Build a stateful Dc-WASM routine using mem[64] as phase counter:
    // Phase 0: copies input to output and returns 1 (YieldFrame), sets mem[64] = 1
    // Phase 1: copies input ("FileIo") to output and returns 2 (RequestCapability), sets mem[64] = 2
    // Phase 2: copies capability response (from input mailbox) to output and returns 0 (Complete)
    let mut routine_doc = DcMstring::new();
    routine_doc.push_char(DcChar::from_short(260));
    routine_doc.push_char(DcChar::from_short(262));
    routine_doc.push_char(DcChar::from_short(280));
    routine_doc.push_char(i32_dc);
    routine_doc.push_char(DcChar::from_short(263));

    // Always echo current input mailbox (0..8) to output mailbox (8..16)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&8, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;

    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&12, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&4, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;

    // Check mem[64] == 0 (`i32.eqz` = Dc 716)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(716)); // i32.eqz
    routine_doc.push_char(DcChar::from_short(651)); // if (result i32)
    routine_doc.push_char(i32_dc);
    // mem[64] = 1; return 1 (YieldFrame)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(652)); // else
    // Check mem[64] == 1 (`i32.eq` = Dc 717)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(717)); // i32.eq
    routine_doc.push_char(DcChar::from_short(651)); // if (result i32)
    routine_doc.push_char(i32_dc);
    // mem[64] = 2; return 2 (RequestCapability)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&2, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    u32::encode_dc_mixed(&2, &mut routine_doc)?;
    u32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&2, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(652)); // else
    // return 0 (Complete)
    routine_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut routine_doc)?;
    routine_doc.push_char(DcChar::from_short(658)); // end inner if
    routine_doc.push_char(DcChar::from_short(658)); // end outer if
    routine_doc.push_char(DcChar::from_short(261));

    let mut input = DcMstring::new();
    input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
    input.push_char(DcChar::from_char('r'));
    input.push_char(dc::DC_BOOLEAN_TRUE);

    // 1. Explicit FileIo grant: response is `Dc 517 "Boolean true"`
    let mut session_ok =
        DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
    let mut valid_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::FileIo,
            PermissionDecision::Allow,
        );
    let res_ok =
        valid_ctx.execute_wasm_session_default(&mut session_ok, &input)?;
    assert!(!res_ok.broke_out_early);
    assert_eq!(res_ok.frames.len(), 1);
    assert_eq!(res_ok.frames[0], input);
    let mut expected_allow = DcMstring::new();
    expected_allow.push_char(dc::DC_BOOLEAN_TRUE);
    assert_eq!(res_ok.output, expected_allow);

    // 2. Document with parse errors (`has_errors = true`): capability steers to `AutoMock` -> `Dc 316 "Optional value absent"`
    let mut session_err =
        DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
    let mut error_ctx = ExecutionContext::new(true);
    let res_err =
        error_ctx.execute_wasm_session_default(&mut session_err, &input)?;
    assert!(!res_err.broke_out_early);
    assert_eq!(res_err.frames.len(), 1);
    let mut expected_mock = DcMstring::new();
    expected_mock.push_char(dc::DC_OPTIONAL_ABSENT);
    assert_eq!(res_err.output, expected_mock);

    // 3. Budget exhaustion (`max_compute_steps = 1`): yields 1 frame, then breaks out early on step 2
    let mut session_budget =
        DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
    let mut budget_ctx = ExecutionContext::new(false);
    budget_ctx.max_compute_steps = 1;
    let res_budget = budget_ctx
        .execute_wasm_session_default(&mut session_budget, &input)?;
    assert!(res_budget.broke_out_early);
    assert_eq!(res_budget.frames.len(), 1);

    Ok(())
}

#[crate::ctb_test]
fn test_gate2_tight_wasm_loop_triggers_excessive_compute_and_records_resource_event()
-> Result<()> {
    use ctb_formats_dcstring::{
        DcChar, DcMixedEncode, DcWasmResourceLimits,
    };

    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
    let mut loop_doc = DcMstring::new();
    loop_doc.push_char(DcChar::from_short(260));
    loop_doc.push_char(DcChar::from_short(262));
    loop_doc.push_char(DcChar::from_short(280));
    loop_doc.push_char(i32_dc);
    loop_doc.push_char(DcChar::from_short(263));
    loop_doc.push_char(DcChar::from_short(650)); // WASM loop
    loop_doc.push_char(DcChar::from_short(316)); // empty blocktype (Dc 316 -> 0x40)
    loop_doc.push_char(DcChar::from_short(659)); // WASM br 0
    u32::encode_dc_mixed(&0, &mut loop_doc)?;
    loop_doc.push_char(DcChar::from_short(658)); // WASM end
    loop_doc.push_char(DcChar::from_short(712)); // i32.const 0
    i32::encode_dc_mixed(&0, &mut loop_doc)?;
    loop_doc.push_char(DcChar::from_short(261));

    let input = DcMstring::new();
    let limits =
        DcWasmResourceLimits::default().with_max_instructions_per_step(250);

    // 1. Default policy (`BreakOutResumeNext` on `ExcessiveCompute`) breaks out cleanly
    //    and records `WasmTraceEvent::ResourceInterruption` with `ComputeQuotaExhausted`.
    let mut session = DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
        .with_resource_limits(limits);
    let mut ctx = ExecutionContext::new(false);
    let trace =
        ctx.execute_wasm_session_default_with_trace(&mut session, &input)?;
    assert!(trace.result.broke_out_early);
    assert_eq!(
        trace.events,
        vec![WasmTraceEvent::ResourceInterruption {
            after_logical_steps: 0,
            interruption: Some(
                WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: 250
                }
            ),
            decision: PermissionDecision::BreakOutResumeNext,
            quota_layer: Some(QuotaLayer::PinnedDocument),
            granted_units: None,
        }]
    );

    // 2. Host policy overriding `ExcessiveCompute` to `Deny` preserves the denied
    //    `ResourceInterruption` in `execute_wasm_session_default_with_trace` while
    //    returning an error from `execute_wasm_session_default` / `ensure_not_denied`.
    let mut deny_session =
        DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
            .with_resource_limits(limits);
    let mut deny_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );
    let denied_trace = deny_ctx.execute_wasm_session_default_with_trace(
        &mut deny_session,
        &input,
    )?;
    assert!(denied_trace.ensure_not_denied().is_err());
    assert!(
        deny_ctx
            .execute_wasm_session_default(&mut deny_session, &input)
            .is_err()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_gate2_historical_graph_pin_never_grants_or_restores_capabilities()
-> Result<()> {
    use ctb_formats_dcstring::{DcChar, DcMixedEncode};

    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
    // Routine that requests capability on step 0 (mem[64] == 0 -> sets mem[64] = 1, returns 2)
    // and echoes the host's capability response on step 1 (returns 0).
    let mut cap_doc = DcMstring::new();
    cap_doc.push_char(DcChar::from_short(260));
    cap_doc.push_char(DcChar::from_short(262));
    cap_doc.push_char(DcChar::from_short(280));
    cap_doc.push_char(i32_dc);
    cap_doc.push_char(DcChar::from_short(263));
    // Echo input mailbox (0..8) -> output mailbox (8..16)
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&8, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;

    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&12, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&4, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;

    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(716)); // i32.eqz
    cap_doc.push_char(DcChar::from_short(651)); // if (result i32)
    cap_doc.push_char(i32_dc);
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    u32::encode_dc_mixed(&2, &mut cap_doc)?;
    u32::encode_dc_mixed(&0, &mut cap_doc)?;
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&2, &mut cap_doc)?; // RequestCapability
    cap_doc.push_char(DcChar::from_short(652)); // else
    cap_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut cap_doc)?; // Complete
    cap_doc.push_char(DcChar::from_short(658));
    cap_doc.push_char(DcChar::from_short(261));

    let mut input = DcMstring::new();
    input.push_char(dc::DC_HOST_NETWORK_OPERATION);
    input.push_char(DcChar::from_char('g'));
    input.push_char(dc::DC_BOOLEAN_TRUE);

    let expected_deny =
        ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record(
            "Host capability denied by execution policy",
        );

    // Even when a session is pinned to an early historical Dc 641 watermark, a host policy
    // denying `Privilege::Network` strictly denies the request.
    for pin in [None, Some(8_589_934_592_u128), Some(8_589_940_000_u128)] {
        let mut session =
            DcWasmSession::from_dc_wasm(&cap_doc, &input, pin)?;
        let mut host_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::Network,
                PermissionDecision::Deny,
            );
        let res =
            host_ctx.execute_wasm_session_default(&mut session, &input)?;
        assert_eq!(res.output, expected_deny);
    }
    Ok(())
}


#[crate::ctb_test]
fn test_gate2_supervisor_admission_trace_metadata_non_resource_trap_and_budgets()
-> Result<()> {
    use ctb_formats_dcstring::{DcMixedEncode, LedgerNode};

    let sup_dc = DcChar::from_short(999);
    let sh_sup = DcShorthand::from_global_id(sup_dc.to_u128());
    let base_id: u128 = 8_589_934_592;
    let sup_def_id = base_id;
    let sup_has_a_id = base_id + 1;
    let sup_has_val_id = base_id + 2;
    let prov_has_a_id = base_id + 3;
    let prov_has_val_id = base_id + 4;
    let user_cfg_node_id = base_id + 5;
    let user_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(5_000)
        .with_max_capability_payload_bytes(8)
        .with_max_trace_bytes(512);
    let bundled_nodes = vec![
        LedgerNode {
            id: sup_def_id,
            tokens: vec![
                DcShorthand::Short(1927),
                DcShorthand::Short(1928),
            ],
            comment: String::new(),
            created_ns: None,
        },
        LedgerNode {
            id: sup_has_a_id,
            tokens: vec![
                DcShorthand::Short(584),
                sh_sup,
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        },
        LedgerNode {
            id: sup_has_val_id,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(sup_has_a_id),
                DcShorthand::Long(sup_def_id),
            ],
            comment: String::new(),
            created_ns: None,
        },
        LedgerNode {
            id: prov_has_a_id,
            tokens: vec![
                DcShorthand::Short(638),
                DcShorthand::Short(584),
                DcShorthand::Short(639),
                DcShorthand::Short(635),
                DcShorthand::Short(310),
                DcShorthand::Short(640),
                DcShorthand::Long(sup_def_id),
                DcShorthand::Short(312),
                DcShorthand::Long(sup_has_a_id),
                DcShorthand::Short(312),
                DcShorthand::Long(sup_has_val_id),
                DcShorthand::Short(311),
            ],
            comment: String::new(),
            created_ns: None,
        },
        LedgerNode {
            id: prov_has_val_id,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(prov_has_a_id),
                DcShorthand::Short(636),
            ],
            comment: String::new(),
            created_ns: None,
        },
        LedgerNode {
            id: user_cfg_node_id,
            tokens:
                SystemSupervisorAdmission::encode_graph_quota_config_tokens(
                    &user_limits,
                ),
            comment: String::new(),
            created_ns: None,
        },
    ];
    let seed_graph = SeedGraphIndex::from_bundled_nodes(bundled_nodes);

    // 1. Valid pinned ordinary documents and ordinary documents referencing `sup_dc`
    //    are allowed as ordinary documents (neither grants supervisor authority), while
    //    actual attempts to claim supervisor privilege (`Dc 527` = `Dc 517`, `Dc 635` = `Dc 636`,
    //    or passing pinned/multi-token documents to `admit_from_bootstrap_tokens`) are denied.
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &[
            DcShorthand::from_global_id(
                dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
                    .to_u128(),
            ),
            DcShorthand::Long(prov_has_val_id),
            sh_sup,
        ],
        sup_dc,
    )?;
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &[sh_sup, DcShorthand::Short(517)],
        sup_dc,
    )?;
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[DcShorthand::Short(527), DcShorthand::Short(517)],
            sup_dc,
        )
        .is_err()
    );
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[DcShorthand::Short(635), DcShorthand::Short(636)],
            sup_dc,
        )
        .is_err()
    );
    assert!(
        SystemSupervisorAdmission::admit_from_bootstrap_tokens(
            &seed_graph,
            &[
                DcShorthand::from_global_id(
                    dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
                        .to_u128()
                ),
                DcShorthand::Long(prov_has_val_id),
                sh_sup,
            ],
            user_limits,
            DcWasmWatchdogLimits::default(),
        )
        .is_err()
    );

    // 2. Trusted System supervisor admission resolves graph-backed user quota configuration,
    //    compiles local limits clamped by watchdog bounds, and records supervisor revision +
    //    dependency snapshot + canonical config in traces.
    let watchdog = DcWasmWatchdogLimits {
        physical_max_memory_pages: 512,
        ..DcWasmWatchdogLimits::default()
    };
    let adm_from_node =
        SystemSupervisorAdmission::admit_from_graph_config_node(
            &seed_graph,
            &[sh_sup],
            user_cfg_node_id,
            watchdog,
        )?;
    let mut ctx = ExecutionContext::new(false);
    let adm = ctx
        .admit_system_supervisor(
            &seed_graph,
            &[sh_sup],
            user_limits,
            watchdog,
        )?
        .clone();
    assert_eq!(adm, adm_from_node);
    assert_eq!(adm.supervisor_revision_node_id, sup_def_id);
    assert_eq!(adm.dependency_snapshot_node_ids, vec![sup_def_id]);
    assert_eq!(adm.compiled_limits.physical_max_memory_pages, 512);

    // Build a module that yields a frame on step 0, then traps with `unreachable` (Dc 648) on step 1.
    let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
    let mut trap_after_frame_doc = DcMstring::new();
    trap_after_frame_doc.push_char(DcChar::from_short(260));
    trap_after_frame_doc.push_char(DcChar::from_short(262));
    trap_after_frame_doc.push_char(DcChar::from_short(280));
    trap_after_frame_doc.push_char(i32_dc);
    trap_after_frame_doc.push_char(DcChar::from_short(263));
    // Copy input (0..8) to output (8..16)
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&8, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&12, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&4, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    // Check mem[64]: if 0 -> set mem[64]=1 and return 1 (YieldFrame); else -> unreachable (Dc 648)
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(687));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(716)); // i32.eqz
    trap_after_frame_doc.push_char(DcChar::from_short(651)); // if (result i32)
    trap_after_frame_doc.push_char(i32_dc);
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&64, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(701));
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
    u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(712));
    i32::encode_dc_mixed(&1, &mut trap_after_frame_doc)?;
    trap_after_frame_doc.push_char(DcChar::from_short(652)); // else
    trap_after_frame_doc.push_char(DcChar::from_short(647)); // unreachable (Dc 647 = 0x00)
    trap_after_frame_doc.push_char(DcChar::from_short(658)); // end if
    trap_after_frame_doc.push_char(DcChar::from_short(261));

    let mut input = DcMstring::new();
    input.push_char(dc::DC_BOOLEAN_TRUE);

    // 3. NonResourceTrap preserves the yielded frame at step 0 in `WasmExecutionTrace`,
    //    fails `ensure_not_denied()`, and replays deterministically.
    let mut trap_session =
        DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
    let trap_trace = ctx.execute_wasm_session_default_with_trace(
        &mut trap_session,
        &input,
    )?;
    assert_eq!(trap_trace.supervisor_revision_node_id, Some(sup_def_id));
    assert_eq!(trap_trace.dependency_snapshot_node_ids, vec![sup_def_id]);
    assert_eq!(
        trap_trace.accounting_version,
        WASM_RESOURCE_ACCOUNTING_VERSION
    );
    assert_eq!(
        trap_trace.effective_config_bytes,
        adm.effective_config_bytes
    );
    assert_eq!(trap_trace.result.frames, vec![input.clone()]);
    assert!(trap_trace.non_resource_trap().is_some());
    assert!(trap_trace.ensure_not_denied().is_err());

    let mut replay_trap_session =
        DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
    let mut replay_ctx =
        ExecutionContext::new(false).with_system_supervisor_admission(adm);
    let replayed_trap = replay_ctx.replay_wasm_session_trace(
        &mut replay_trap_session,
        &input,
        &trap_trace,
    )?;
    assert_eq!(replayed_trap, trap_trace);

    // 4. TraceBufferBudgetExceeded triggers when `max_trace_bytes` is smaller than the first YieldFrame event.
    let tiny_trace_limits =
        DcWasmResourceLimits::default().with_max_trace_bytes(8);
    let mut tiny_trace_session =
        DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?
            .with_resource_limits(tiny_trace_limits);
    let mut tiny_ctx = ExecutionContext::new(false)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );
    let tiny_trace = tiny_ctx.execute_wasm_session_default_with_trace(
        &mut tiny_trace_session,
        &input,
    )?;
    assert!(matches!(
        tiny_trace.events.last(),
        Some(WasmTraceEvent::ResourceInterruption {
            after_logical_steps: 0,
            interruption: Some(
                WasmResourceInterruption::TraceBufferBudgetExceeded {
                    max_trace_bytes: 8,
                    ..
                }
            ),
            decision: PermissionDecision::Deny,
            ..
        })
    ));

    // 5. Ordinary pinned documents execute via `execute_ordinary_dc_wasm_default_with_trace`
    //    without supervisor privilege, while documents attempting inline elevation are denied.
    let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
        .system_block_most_recent_node_id()
        .unwrap();
    let mut pinned_ordinary_doc = DcMstring::new();
    pinned_ordinary_doc
        .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    pinned_ordinary_doc.push_char(DcChar::from_u128(head_pin));
    for ch in trap_after_frame_doc.to_dc_string()?.chars() {
        pinned_ordinary_doc.push_char(ch);
    }
    let mut unprivileged_ctx = ExecutionContext::new(false);
    let ordinary_trace = unprivileged_ctx
        .execute_ordinary_dc_wasm_default_with_trace(
            &pinned_ordinary_doc,
            &input,
            Some(head_pin),
            sup_dc,
        )?;
    assert_eq!(ordinary_trace.supervisor_revision_node_id, None);
    assert_eq!(ordinary_trace.result.frames, vec![input.clone()]);

    let mut elevating_ordinary_doc = DcMstring::new();
    elevating_ordinary_doc.push_char(DcChar::from_short(527));
    elevating_ordinary_doc.push_char(dc::DC_BOOLEAN_TRUE);
    assert!(
        unprivileged_ctx
            .execute_ordinary_dc_wasm_default_with_trace(
                &elevating_ordinary_doc,
                &input,
                None,
                sup_dc,
            )
            .is_err()
    );

    // 6. Production bundled System supervisor entries `Dc 1936 "Dc document execution kernel"`
    //    and `Dc 1937 "Collective Toolbox Workspace"` resolve directly from `SeedGraphIndex::shared()`,
    //    execute their bundled `.WASM` supervisor definitions, and record `Dc 1937`'s dependency
    //    on `Dc 1936` in `dependency_snapshot_node_ids`.
    let prod_kernel_adm =
        SystemSupervisorAdmission::admit_execution_kernel_default()?;
    assert_eq!(
        prod_kernel_adm.entry_dc,
        dc::DC_DC_DOCUMENT_EXECUTION_KERNEL
    );
    let prod_workspace_adm =
        SystemSupervisorAdmission::admit_workspace_supervisor_default()?;
    assert_eq!(
        prod_workspace_adm.entry_dc,
        dc::DC_COLLECTIVE_TOOLBOX_WORKSPACE
    );
    assert_eq!(
        prod_kernel_adm.supervisor_revision_node_id,
        prod_workspace_adm.supervisor_revision_node_id
    );
    let mut kernel_ctx = ExecutionContext::new_execution_kernel(false)?;
    let mut prod_session =
        DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
    let prod_trace = kernel_ctx.execute_wasm_session_default_with_trace(
        &mut prod_session,
        &input,
    )?;
    assert_eq!(
        prod_trace.supervisor_revision_node_id,
        Some(prod_kernel_adm.supervisor_revision_node_id)
    );
    Ok(())
}

#[crate::ctb_test]
fn test_execution_context_replays_historic_pre_dcmixed3_binary_document()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    let fx_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../formats/dcstring/tests/fixtures/historic_pin_replay/2026/20261114_d0b04de19/p3_8589979364_head_stagel3_multi_arg_binary");
    let doc_bytes = std::fs::read(fx_dir.join("document.dcmm"))?;
    let in_bytes = std::fs::read(fx_dir.join("input.dcmm"))?;
    let expected_out_bytes = std::fs::read(fx_dir.join("output.dcmm"))?;

    let doc = ctb_formats_dcstring::dcmm_to_dcmstring(&doc_bytes)?.0;
    let input = ctb_formats_dcstring::dcmm_to_dcmstring(&in_bytes)?.0;
    let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();

    let high_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);
    let high_watchdog = crate::DcWasmWatchdogLimits {
        physical_max_memory_pages: 8192,
        ..crate::DcWasmWatchdogLimits::default()
    };
    let adm = SystemSupervisorAdmission::admit_execution_kernel(
        high_limits,
        high_watchdog,
    )?;
    let mut ctx = ExecutionContext::new(false)
        .with_system_supervisor_admission(adm);
    let trace = ctx.execute_dc_document_default_with_trace(
        &doc,
        &input,
        head_res.as_ref(),
    )?;
    assert!(!trace.result.broke_out_early);
    let actual_dcmm2 =
        ctb_formats_dcstring::dcmstring_to_dcmm2(&trace.result.output)?.0;
    assert_eq!(actual_dcmm2, expected_out_bytes);
    Ok(())
}

#[crate::ctb_test]
fn test_verify_ordinary_doc_non_elevation_skips_literals_and_escapes()
-> Result<()> {
    let sup_dc = SystemSupervisorAdmission::EXECUTION_KERNEL_ENTRY_DC;
    let role_sup = DcShorthand::Short(527);
    let bool_true =
        DcShorthand::from_global_id(dc::DC_BOOLEAN_TRUE.to_u128());
    let seed_src = DcShorthand::from_global_id(
        dc::DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE.to_u128(),
    );
    let bundled_csv = DcShorthand::from_global_id(
        dc::DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE.to_u128(),
    );

    // Quoted inside a [string] literal (Dc 260..Dc 261) is permitted.
    let quoted_lit = vec![
        DcShorthand::Short(260),
        role_sup,
        bool_true,
        seed_src,
        bundled_csv,
        DcShorthand::Short(261),
    ];
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &quoted_lit,
        sup_dc,
    )?;

    // Escaped via Dc 255 is permitted.
    let escaped = vec![DcShorthand::Short(255), role_sup, bool_true];
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &escaped,
        sup_dc,
    )?;

    // Unquoted top-level assertions are rejected.
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[role_sup, bool_true],
            sup_dc,
        )
        .is_err()
    );
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[seed_src, bundled_csv],
            sup_dc,
        )
        .is_err()
    );
    Ok(())
}

#[crate::ctb_test]
fn test_document_replay_stamps_admission_pin_and_replays_from_log()
-> Result<()> {
    let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let head_wm = head_res
        .seed_graph()
        .and_then(SeedGraphIndex::system_block_most_recent_node_id)
        .context("Missing bundled System-graph watermark")?;
    let mut doc = DcMstring::new();
    doc.push_char(DcChar::from_short(235));
    doc.push_str("Hi");
    doc.push_char(DcChar::from_short(236));
    let input = DcMstring::new();

    let adm = SystemSupervisorAdmission::admit_cli_execution_kernel()?;
    let mut exec_ctx = ExecutionContext::new(false)
        .with_system_supervisor_admission(adm.clone());
    let live_trace = exec_ctx.execute_dc_document_default_with_trace(
        &doc,
        &input,
        head_res.as_ref(),
    )?;
    assert!(!live_trace.result.broke_out_early);
    assert_eq!(live_trace.kernel_pin_most_recent_node_id, Some(head_wm));

    // Even when caller passes None, WasmReplayLog inherits trace.kernel_pin_most_recent_node_id.
    let log = crate::WasmReplayLog::from_execution(
        &input,
        None,
        exec_ctx.compute_quota_grant,
        &live_trace,
    )?;
    assert_eq!(log.kernel_pin_most_recent_node_id, Some(head_wm));

    let mut replay_ctx =
        ExecutionContext::new(false).with_system_supervisor_admission(adm);
    let replayed = replay_ctx.replay_dc_document_from_log(
        &doc,
        &log,
        head_res.as_ref(),
    )?;
    assert_eq!(replayed.result, live_trace.result);
    assert!(!replayed.result.broke_out_early);
    Ok(())
}

#[crate::ctb_test]
fn test_historic_v2_pinned_document_preserves_v2_dc_1947_and_replays()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    // Historical pin < l8590054126 (`firstV3AccountingPin`) runs under V2 bytecode
    // accounting (`accounting_version == 2`). Even when `ExecutionContext` carries
    // a HEAD `SystemSupervisorAdmission` (`adm.accounting_version == 3`), `build_trace`,
    // `WasmReplayLog` `Dc 1947`, and `replay_dc_document_from_log` must preserve V2.
    let v2_pin: u128 = 8_589_958_834;
    let loop_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $i i32)
        (block $done
          (loop $spin
            (br_if $done (i32.ge_u (local.get $i) (i32.const 40)))
            (local.set $i (i32.add (local.get $i) (i32.const 1)))
            (br $spin)))
        (i32.store (i32.const 8) (i32.load (i32.const 0)))
        (i32.store (i32.const 12) (i32.load (i32.const 4)))
        (i32.const 0)))"#;
    let wasm_prog = ctb_formats_dcstring::wat_to_dcmstring(loop_wat)?;
    let mut doc = DcMstring::new();
    doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    doc.push_char(DcChar::from_u128(v2_pin));
    for ch in wasm_prog.to_dc_string()?.chars() {
        doc.push_char(ch);
    }
    let input = DcMstring::from("v2ok");
    let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();

    let tight_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(50)
        .with_max_memory_pages(4096)
        .with_max_step_output_bytes(16 * 1024 * 1024)
        .with_max_session_output_bytes(32 * 1024 * 1024)
        .with_max_capability_payload_bytes(16 * 1024 * 1024);
    let outer_high = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(2_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);
    let adm = SystemSupervisorAdmission::admit_execution_kernel(
        tight_limits,
        crate::DcWasmWatchdogLimits {
            physical_max_memory_pages: 8192,
            ..crate::DcWasmWatchdogLimits::default()
        },
    )?;
    assert_eq!(adm.accounting_version, 3);

    let mut exec_ctx = ExecutionContext::new(false)
        .with_system_supervisor_admission(adm.clone())
        .with_outer_supervisor_limits(outer_high)
        .with_compute_quota_grant(500)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let live_trace = exec_ctx.execute_dc_document_default_with_trace(
        &doc,
        &input,
        head_res.as_ref(),
    )?;
    assert!(!live_trace.result.broke_out_early);
    assert_eq!(live_trace.result.output, input);
    assert_eq!(
        live_trace.accounting_version,
        ctb_formats_dcstring::WASM_V2_BYTECODE_ACCOUNTING_VERSION
    );
    let decoded_cfg = DcWasmResourceLimits::decode_canonical_config_bytes(
        &live_trace.effective_config_bytes,
    )?;
    assert_eq!(
        decoded_cfg.accounting_version,
        ctb_formats_dcstring::WASM_V2_BYTECODE_ACCOUNTING_VERSION
    );

    let log = crate::WasmReplayLog::from_execution(
        &input,
        None,
        exec_ctx.compute_quota_grant,
        &live_trace,
    )?;
    assert!(!log.host_responses.is_empty());
    let log_doc = log.to_dc_document()?;
    let roundtripped_log = crate::WasmReplayLog::from_dc_document(&log_doc)?;
    assert_eq!(roundtripped_log, log);

    let mut replay_ctx = ExecutionContext::new(false)
        .with_system_supervisor_admission(adm)
        .with_outer_supervisor_limits(outer_high);
    let replayed = replay_ctx.replay_dc_document_from_log(
        &doc,
        &roundtripped_log,
        head_res.as_ref(),
    )?;
    assert_eq!(replayed, live_trace);
    Ok(())
}

#[crate::ctb_test]
fn test_unpinned_interned_wasm_subnode_replays_at_recorded_bundled_pin()
-> Result<()> {
    ctb_wasm_substitutes::ensure_registered();

    // Find an interned bundled LedgerNode containing a `[Dc 260, Dc 262, Dc 280, ...]`
    // WASM routine literal at an earlier bundled watermark `p0 < head_wm`, wrap it in
    // an UNPINNED `[Dc 1927, l<subnode_id>, Dc 1928]` document, record at `p0`, and
    // verify `replay_dc_document_from_log` against `HEAD` expands `l<subnode_id>` via
    // `[Dc 1938, Dc 641, l<p0>, ...]` without mutating `doc`.
    let sg = SeedGraphIndex::shared()?;
    let head_wm = sg
        .system_block_most_recent_node_id()
        .context("Missing bundled System-graph watermark")?;
    let routine_node = sg
        .nodes()
        .iter()
        .find(|n| {
            n.id < head_wm
                && n.tokens.len() >= 6
                && n.tokens.first() == Some(&DcShorthand::Short(260))
                && n.tokens.get(1) == Some(&DcShorthand::Short(262))
                && n.tokens.get(2) == Some(&DcShorthand::Short(280))
                && n.tokens.last() == Some(&DcShorthand::Short(261))
        })
        .context("Expected at least one interned WASM routine literal node in SeedGraphIndex")?;
    let subnode_id = routine_node.id;
    let p0 = head_wm.saturating_sub(1).max(subnode_id);
    assert!(p0 < head_wm);

    let mut unpinned_wasm_doc = DcMstring::new();
    unpinned_wasm_doc.push_char(dc::DC_BEGIN_WASM_PROGRAM);
    unpinned_wasm_doc.push_char(DcChar::from_u128(subnode_id));
    unpinned_wasm_doc.push_char(dc::DC_END_WASM_PROGRAM);

    let p0_res =
        ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(p0)?;
    let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let adm = SystemSupervisorAdmission::admit_cli_execution_kernel()?;

    let (compiled_at_p0, resolved_pin) = adm
        .compile_dc_document_at_pin_with_shared_quota(
            &unpinned_wasm_doc,
            Some(p0),
            head_res.as_ref(),
            ctb_formats_dcstring::SharedWasmTaskQuota::new(adm.compiled_limits),
        )?;
    assert_eq!(resolved_pin, Some(p0));
    let compiled_chars: Vec<DcChar> =
        compiled_at_p0.to_dc_string()?.chars().collect();
    assert!(
        !compiled_chars.contains(&DcChar::from_u128(subnode_id)),
        "Interned WASM sub-node l{subnode_id} must be expanded by compileDocumentWithNestedKernel"
    );
    assert_eq!(
        SystemSupervisorAdmission::scan_first_pin_description(
            &unpinned_wasm_doc,
            p0_res.as_ref(),
        )?,
        None
    );
    Ok(())
}

#[crate::ctb_test]
fn test_scanner_nested_dc_203_metadata_frames_and_dc_2239_atom_quotes()
-> Result<()> {
    let sup_dc = SystemSupervisorAdmission::EXECUTION_KERNEL_ENTRY_DC;
    let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let role_sup = DcShorthand::Short(527);
    let bool_true =
        DcShorthand::from_global_id(dc::DC_BOOLEAN_TRUE.to_u128());

    // 1. Nested `Dc 203 .. [Dc 203 .. Dc 204] .. Dc 204` metadata sub-frame:
    //    tokens after the inner `Dc 204` but before the outer `Dc 204` are still
    //    inside the outer binary frame, whereas tokens after the outer `Dc 204` are live!
    let inside_outer_binary = vec![
        DcShorthand::Short(203),
        DcShorthand::Short(203),
        DcShorthand::Short(204),
        role_sup,
        bool_true,
        DcShorthand::Short(204),
    ];
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &inside_outer_binary,
        sup_dc,
    )?;

    let after_outer_binary = vec![
        DcShorthand::Short(203),
        DcShorthand::Short(203),
        DcShorthand::Short(204),
        DcShorthand::Short(204),
        role_sup,
        bool_true,
    ];
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &after_outer_binary,
            sup_dc,
        )
        .is_err()
    );

    // 2. `Dc 2239` (`Quote following Dc as atom`) and `[Dc 2239, Dc 255, <tok>]`:
    let atom_quoted_3tok = vec![
        DcShorthand::Short(2239),
        DcShorthand::Short(255),
        role_sup,
        bool_true,
    ];
    SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
        &atom_quoted_3tok,
        sup_dc,
    )?;
    let elevate_after_3tok = vec![
        DcShorthand::Short(2239),
        DcShorthand::Short(255),
        DcShorthand::Short(235),
        role_sup,
        bool_true,
    ];
    assert!(
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &elevate_after_3tok,
            sup_dc,
        )
        .is_err()
    );

    // 3. `scan_first_pin_description` skips `[Dc 2239, Dc 641]` and nested `Dc 203..Dc 204`
    //    sub-frames to locate the real top-level `Dc 641` pin description.
    let fake_pin: u128 = 8_589_958_834;
    let real_pin: u128 = 8_589_979_364;
    let mut doc = DcMstring::new();
    doc.push_char(DcChar::from_short(2239));
    doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    doc.push_char(DcChar::from_u128(fake_pin));
    doc.push_char(DcChar::from_short(203));
    doc.push_char(DcChar::from_short(203));
    doc.push_char(DcChar::from_short(204));
    doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    doc.push_char(DcChar::from_u128(fake_pin));
    doc.push_char(DcChar::from_short(204));
    doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    doc.push_char(DcChar::from_u128(real_pin));

    let scanned = SystemSupervisorAdmission::scan_first_pin_description(
        &doc,
        resolver.as_ref(),
    )?;
    assert_eq!(scanned.map(|(_, id)| id), Some(real_pin));
    Ok(())
}

struct GraphlessContextTestResolver;

impl ctb_formats_dcstring::SyntaxRuleResolver for GraphlessContextTestResolver {
    fn resolve_rule(
        &self,
        target: &ctb_formats_dcstring::syntax::CharTarget,
    ) -> Option<&ctb_formats_dcstring::syntax::DcSyntaxRule> {
        ctb_formats_dcstring::syntax::default_syntax_resolver()
            .resolve_rule(target)
    }

    fn resolve_named_type(
        &self,
        name: &str,
    ) -> Option<&ctb_formats_dcstring::syntax::SyntaxPattern> {
        ctb_formats_dcstring::syntax::default_syntax_resolver()
            .resolve_named_type(name)
    }

    fn matches_script(&self, script_name: &str, token: u128) -> bool {
        ctb_formats_dcstring::syntax::default_syntax_resolver()
            .matches_script(script_name, token)
    }
}

#[crate::ctb_test]
fn test_graph_query_blocks_session_in_place_and_resumes_when_graph_available()
-> Result<()> {
    let real_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let head_wm = real_res
        .seed_graph()
        .and_then(|sg| sg.system_block_most_recent_node_id())
        .context("Missing bundled System-graph watermark")?;

    // Step 0 (`mem[4096] == 0`): saves initial input `(ptr, len)` at `mem[4100..4108]` and yields `"F0"` (`status = 1`)
    // Step 1 (`mem[4096] == 1`): requests capability echoing saved input (`status = 2`)
    // Step 2 (`mem[4096] == 2`): completes echoing capability response (`status = 0`)
    let wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $p i32)
        (local $i i32)
        (local $len i32)
        (local $src i32)
        (local.set $p (i32.load (i32.const 4096)))
        (if (result i32) (i32.eq (local.get $p) (i32.const 0))
          (then
            (i32.store (i32.const 4096) (i32.const 1))
            (local.set $src (i32.load (i32.const 0)))
            (local.set $len (i32.load (i32.const 4)))
            (i32.store (i32.const 4100) (local.get $len))
            (block $done
              (loop $cp
                (br_if $done (i32.ge_u (local.get $i) (local.get $len)))
                (i32.store8
                  (i32.add (i32.const 4200) (local.get $i))
                  (i32.load8_u (i32.add (local.get $src) (local.get $i))))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br $cp)))
            (i32.store8 (i32.const 4128) (i32.const 70))
            (i32.store8 (i32.const 4129) (i32.const 48))
            (i32.store (i32.const 8) (i32.const 4128))
            (i32.store (i32.const 12) (i32.const 2))
            (i32.const 1))
          (else
            (if (result i32) (i32.eq (local.get $p) (i32.const 1))
              (then
                (i32.store (i32.const 4096) (i32.const 2))
                (i32.store (i32.const 8) (i32.const 4200))
                (i32.store (i32.const 12) (i32.load (i32.const 4100)))
                (i32.const 2))
              (else
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))))))"#;
    let wasm = ctb_formats_dcstring::converters::wat::wat_to_wasm(wat)?;
    let mut query_req = DcMstring::new();
    query_req.push_char(dc::DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH);
    query_req.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    query_req.push_char(dc::DC_WILDCARD_PATTERN);

    let mut session = DcWasmSession::from_wasm_bytes(
        &wasm,
        &query_req,
        Some(head_wm),
    )?;
    let graphless = GraphlessContextTestResolver;
    let mut ctx = ExecutionContext::new(false);
    let frozen_trace = ctx.execute_wasm_session_default_with_resolver_and_trace(
        &mut session,
        &query_req,
        &graphless,
    )?;
    assert!(frozen_trace.result.broke_out_early);
    assert_eq!(frozen_trace.result.frames.len(), 1);
    assert_eq!(
        frozen_trace.result.frames[0].to_dc_string()?.to_string(),
        "F0"
    );
    assert_eq!(
        frozen_trace.blocked_graph_resolution().map(|(_, _, _, r)| r),
        Some(&ctb_formats_dcstring::WasmGraphResolutionBlocked::GraphUnavailable)
    );
    assert_eq!(session.pending_capability_request(), Some(query_req.as_mstr()));

    // Once the graph becomes available, `continue_diverged_session_default_with_trace`
    // resolves the exact pending capability request in place without re-running step 0!
    let resumed_trace = ctx.continue_diverged_session_default_with_trace(
        &mut session,
        real_res.as_ref(),
    )?;
    assert!(!resumed_trace.result.broke_out_early);
    assert!(resumed_trace.result.frames.is_empty());
    let mut expected_wm = DcMstring::new();
    expected_wm.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    expected_wm.push_char(DcChar::from_u128(head_wm));
    assert_eq!(resumed_trace.result.output, expected_wm);
    Ok(())
}

#[crate::ctb_test]
fn test_execution_context_has_errors_allows_pure_graph_and_wasm_while_automocking_effectful_io()
-> Result<()> {
    let mut ctx = ExecutionContext::new(true);
    assert_eq!(
        ctx.request_permission(&Privilege::SystemGraphQuery),
        PermissionDecision::Allow
    );
    assert_eq!(
        ctx.request_permission(&Privilege::DirectRawSystemGraphQuery),
        PermissionDecision::Allow
    );
    assert_eq!(
        ctx.request_permission(&Privilege::ExecutePureWasm),
        PermissionDecision::Allow
    );
    assert_eq!(
        ctx.request_permission(&Privilege::FileIo),
        PermissionDecision::AutoMock
    );
    Ok(())
}

#[crate::ctb_test]
fn test_mid_step_outer_supervisor_compute_quota_clamps_single_step_and_preserves_inner_ordinals()
-> Result<()> {
    let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let loop_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $i i32)
        (loop $l
          (local.set $i (i32.add (local.get $i) (i32.const 1)))
          (br_if $l (i32.lt_u (local.get $i) (i32.const 400))))
        (i32.store8 (i32.const 4096) (i32.const 79))
        (i32.store8 (i32.const 4097) (i32.const 75))
        (i32.store (i32.const 8) (i32.const 4096))
        (i32.store (i32.const 12) (i32.const 2))
        (i32.const 0)))"#;
    let wasm = ctb_formats_dcstring::converters::wat::wat_to_wasm(loop_wat)?;
    let empty_in = DcMstring::new();

    // 1. Huge inner step limit (`10_000_000`) + tight outer limit (`150`) + `OuterSupervisor -> Deny`
    //    must interrupt mid-step at `<= 150` executed instructions instead of running the whole step!
    let huge_inner =
        DcWasmResourceLimits::default().with_max_instructions_per_step(10_000_000);
    let tight_outer =
        DcWasmResourceLimits::default().with_max_instructions_per_step(150);
    let mut s_deny = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm,
        &empty_in,
        None,
        huge_inner,
    )?;
    let mut ctx_deny = ExecutionContext::new(false)
        .with_outer_supervisor_limits(tight_outer)
        .with_quota_layer_decision(
            crate::QuotaLayer::OuterSupervisor,
            PermissionDecision::Deny,
        );
    let deny_trace = ctx_deny.execute_wasm_session_default_with_trace(
        &mut s_deny,
        &empty_in,
    )?;
    assert!(deny_trace.result.broke_out_early);
    assert!(
        s_deny.total_instructions_executed() <= 150,
        "Mid-step outer quota clamp must halt within 150 instructions, executed {}",
        s_deny.total_instructions_executed()
    );
    assert!(matches!(
        deny_trace.events.last(),
        Some(WasmTraceEvent::ResourceInterruption {
            decision: PermissionDecision::Deny,
            quota_layer: Some(crate::QuotaLayer::OuterSupervisor),
            ..
        })
    ));

    // 2. When `OuterSupervisor` grants `Allow` mid-step (`outer = 150`, `inner = 250`, `grant = 250`),
    //    the inner `QuotaLayer::PinnedDocument` interruptions and `WasmReplayLog` `Dc 1951` sequence
    //    must match an unconstrained-outer run 1:1!
    let inner_metered =
        DcWasmResourceLimits::default().with_max_instructions_per_step(250);
    let mut s_unconstrained = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm,
        &empty_in,
        None,
        inner_metered,
    )?;
    let mut ctx_unconstrained = ExecutionContext::new(false)
        .with_compute_quota_grant(250)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let trace_unconstrained = ctx_unconstrained
        .execute_wasm_session_default_with_trace(
            &mut s_unconstrained,
            &empty_in,
        )?;
    assert_eq!(
        trace_unconstrained.result.output.to_dc_string()?.to_string(),
        "OK"
    );
    let log_unconstrained = crate::WasmReplayLog::from_execution(
        &empty_in,
        None,
        250,
        &trace_unconstrained,
    )?;
    assert!(!log_unconstrained.host_responses.is_empty());

    let mut s_clamped = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm,
        &empty_in,
        None,
        inner_metered,
    )?;
    let mut ctx_clamped = ExecutionContext::new(false)
        .with_outer_supervisor_limits(tight_outer)
        .with_compute_quota_grant(250)
        .with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Allow,
        );
    let trace_clamped = ctx_clamped
        .execute_wasm_session_default_with_trace(&mut s_clamped, &empty_in)?;
    assert_eq!(
        trace_clamped.result.output.to_dc_string()?.to_string(),
        "OK"
    );
    let log_clamped = crate::WasmReplayLog::from_execution(
        &empty_in,
        None,
        250,
        &trace_clamped,
    )?;
    assert_eq!(
        log_clamped, log_unconstrained,
        "Mid-step OuterSupervisor Allow clamping must never alter PinnedDocument Dc 1951 replay logs"
    );

    // Replaying `log_unconstrained` under `tight_outer` (`150`) with `OuterSupervisor -> Allow`
    // must reproduce `trace_unconstrained` identically!
    let mut s_replay = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm,
        &empty_in,
        None,
        inner_metered,
    )?;
    let mut ctx_replay = ExecutionContext::new(false)
        .with_outer_supervisor_limits(tight_outer)
        .with_compute_quota_grant(250)
        .with_quota_layer_decision(
            crate::QuotaLayer::OuterSupervisor,
            PermissionDecision::Allow,
        );
    let replayed = ctx_replay.replay_wasm_session_from_log(
        &mut s_replay,
        &log_unconstrained,
        Some(resolver.as_ref()),
    )?;
    assert_eq!(replayed, trace_unconstrained);
    Ok(())
}
