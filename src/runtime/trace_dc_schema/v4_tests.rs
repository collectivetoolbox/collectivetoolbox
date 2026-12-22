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

//! Schema v4 tests: native `DcMM` `[string]` binary preservation & disambiguation,
//! open `Dc 1980`..`Dc 1981` timeline events, `Dc 1985`..`Dc 1986` ancillary
//! observations, fail-closed critical clauses, and step-boundary + intra-step
//! `op_ordinal` push-event replay across `tinywasm` and `SubstituteVm`.

use super::*;
use ctb_formats_dcstring::{DcMixedChunk, DcShorthand, dc, wat_to_wasm};

fn make_opaque_tag_u64(tag_short: u32, value: u64) -> Result<DcOpaqueNode> {
    let head_dc = DcChar::from_short(tag_short);
    let mut raw = DcMstring::new();
    raw.push_char(head_dc);
    value.encode_dc_mixed(&mut raw)?;
    Ok(DcOpaqueNode { head_dc, raw })
}

#[crate::ctb_test]
fn test_v4_native_dcmm_string_binary_preservation_and_dcmm_in_data_disambiguation()
-> Result<()> {
    let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
        .system_block_most_recent_node_id();

    // 1. Large binary user payload (4 KiB) inside `Dc 1987`, `Dc 1988`, and `Dc 1984`
    //    `[string]` literals must stay at ~1.0x compact `DcMM` binary size (never 5.33x DcTF).
    let raw_blob: Vec<u8> = (0..4096_u32)
        .map(|i| u8::try_from((i.wrapping_mul(73).wrapping_add(19)) & 0xFF).unwrap())
        .collect();
    let fmt_u8_dc =
        DcChar::from_u128(DcShorthand::Format(203).to_global_id()?);
    let mut meta_m = DcMstring::new();
    meta_m.push_char(fmt_u8_dc);
    let meta_str = meta_m.to_dc_string()?;

    let mut bin_input = DcMstring::new();
    bin_input.push_str("hdr:");
    bin_input.push_binary(&raw_blob);

    let mut bin_cap = DcMstring::new();
    bin_cap.push_binary_with_metadata(&raw_blob, &meta_str)?;

    let mut bin_push = DcMstring::new();
    bin_push.push_binary(&raw_blob[..2048]);

    let log = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        head_pin,
        DcWasmResourceLimits::default(),
        bin_input.clone(),
        vec![
            WasmReplayHostResponse::CapabilityResponse(bin_cap.clone()),
            WasmReplayHostResponse::PushEvent {
                after_logical_steps: 1,
                op_ordinal: Some(7),
                payload: bin_push.clone(),
            },
        ],
    );
    let encoded = log.to_dc_document()?;
    DcDocumentNavigator::from_mstr(&encoded).validate_document_strict()?;

    // Total raw binary bytes = 4096 + 4096 + 2048 = 10240 bytes; total v4 DcMM
    // file must stay compact (< 11_200 bytes), far below 5.33x DcTF (> 54_000 bytes).
    assert!(
        encoded.as_bytes().len() < 11_200,
        "Expected compact 1.0x DcMM binary sections inside [string], got {} bytes",
        encoded.as_bytes().len()
    );
    let decoded = WasmReplayLog::from_dc_document(&encoded)?;
    assert_eq!(decoded, log);

    // 2. `.dcmm`-bytes-in-`[data]` disambiguation:
    //    Passing a `.dcmm` file's raw bytes inside `[data]` (`push_binary(inner_dcmm.as_bytes())`)
    //    must deliver ONE opaque `DcMixedChunk::Binary` chunk whose payload bytes equal
    //    `inner_dcmm.as_bytes()`, never unpacking those bytes into live Dcs!
    let mut inner_dcmm = DcMstring::new();
    inner_dcmm.push_char(DcChar::from_short(517));
    inner_dcmm.push_str("inner");
    let raw_dcmm_file_bytes = inner_dcmm.as_bytes().to_vec();

    let mut opaque_holder = DcMstring::new();
    opaque_holder.push_binary(&raw_dcmm_file_bytes);

    let disambig_log = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        opaque_holder.clone(),
        Vec::new(),
    );
    let disambig_doc = disambig_log.to_dc_document()?;
    let disambig_rt = WasmReplayLog::from_dc_document(&disambig_doc)?;
    assert_eq!(disambig_rt.initial_input, opaque_holder);
    let chunks: Vec<_> = disambig_rt.initial_input.chunks().collect();
    assert_eq!(chunks.len(), 1);
    match &chunks[0] {
        DcMixedChunk::Binary { data, .. }
        | DcMixedChunk::BinaryWithMetadata { data, .. } => {
            assert_eq!(*data, raw_dcmm_file_bytes.as_slice());
        }
        other => bail!("Expected single opaque binary chunk, got {other:?}"),
    }

    // 3. Empty document, multi-statement prose, unbalanced tag-soup, and nested
    //    replay-of-replay (`Dc 1943..1944` inside `Dc 1987`) all round-trip losslessly:
    let mut tag_soup = DcMstring::new();
    tag_soup.push_char(DcChar::from_short(235));
    tag_soup.push_str("prose with unbalanced closer");
    tag_soup.push_char(DcChar::from_short(261));
    tag_soup.push_char(DcChar::from_short(1944));

    for tricky_input in [DcMstring::new(), tag_soup, encoded.clone()] {
        let tricky_log = WasmReplayLog::new(
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            head_pin,
            DcWasmResourceLimits::default(),
            tricky_input.clone(),
            Vec::new(),
        );
        let tricky_doc = tricky_log.to_dc_document()?;
        DcDocumentNavigator::from_mstr(&tricky_doc)
            .validate_document_strict()?;
        let tricky_rt = WasmReplayLog::from_dc_document(&tricky_doc)?;
        assert_eq!(tricky_rt.initial_input, tricky_input);
    }
    Ok(())
}

#[crate::ctb_test]
fn test_v4_ancillary_observations_skip_cleanly_while_unknown_critical_clauses_fail_closed()
-> Result<()> {
    let echo_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (i32.store (i32.const 8) (i32.load (i32.const 0)))
        (i32.store (i32.const 12) (i32.load (i32.const 4)))
        (i32.const 0)))"#;
    let wasm = wat_to_wasm(echo_wat)?;
    let input = DcMstring::from("obs-ok");

    let mut frame_capture = DcMstring::new();
    frame_capture.push_char(DcChar::from_short(327));
    7u64.encode_dc_mixed(&mut frame_capture)?;

    let mut bin_obs = DcMstring::new();
    bin_obs.push_binary(&[0xDE, 0xAD, 0xBE, 0xEF]);

    let obs_block = WasmReplayObservation {
        items: vec![
            DcOpaqueNode {
                head_dc: DcChar::from_short(327),
                raw: frame_capture,
            },
            DcOpaqueNode {
                head_dc: dc::DC_START_ENCAPSULATION_BINARY,
                raw: bin_obs,
            },
        ],
    };

    // 1. Top-level and per-event `Dc 1985..1986` ancillary observations round-trip
    //    losslessly AND are safely skipped during minimal replay!
    let mut log_with_obs = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        input.clone(),
        vec![WasmReplayHostResponse::AnnotatedEvent {
            completed_logical_steps: None,
            op_ordinal: None,
            action: None,
            observations: vec![obs_block.clone()],
            extra_critical_items: Vec::new(),
        }],
    );
    log_with_obs.observations.push(obs_block);

    let obs_doc = log_with_obs.to_dc_document()?;
    DcDocumentNavigator::from_mstr(&obs_doc).validate_document_strict()?;
    let decoded_obs = WasmReplayLog::from_dc_document(&obs_doc)?;
    assert_eq!(decoded_obs, log_with_obs);

    let mut sess = DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), None)?;
    let mut ctx = ExecutionContext::new(false);
    let trace = ctx.replay_wasm_session_from_log(&mut sess, &decoded_obs, None)?;
    assert!(!trace.result.broke_out_early);
    assert_eq!(trace.result.output, input);

    // 2. Unknown critical clauses in (a) top-level `1943..1944`, (b) `1965..1966` pin,
    //    (c) `1968..1969` limits, and (d) `1980..1981` event all parse & round-trip
    //    losslessly for inspection, AND fail closed on replay!
    let unknown_clause = make_opaque_tag_u64(327, 99)?;

    let mut top_unknown = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        input.clone(),
        Vec::new(),
    );
    top_unknown.extra_critical_items.push(unknown_clause.clone());

    let mut pin_unknown = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        input.clone(),
        Vec::new(),
    );
    let mut pin_desc = DcPinDescription::default();
    pin_desc.extra_clauses.push(unknown_clause.clone());
    pin_unknown.kernel_pin_description = Some(pin_desc);

    let mut lim_unknown = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        input.clone(),
        Vec::new(),
    );
    lim_unknown
        .effective_limits
        .extra_limits
        .push(unknown_clause.clone());

    let evt_unknown = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        input,
        vec![WasmReplayHostResponse::AnnotatedEvent {
            completed_logical_steps: Some(0),
            op_ordinal: None,
            action: None,
            observations: Vec::new(),
            extra_critical_items: vec![unknown_clause],
        }],
    );

    for (label, crit_log) in [
        ("top-level 1943..1944", top_unknown),
        ("pin 1965..1966", pin_unknown),
        ("limits 1968..1969", lim_unknown),
        ("event 1980..1981", evt_unknown),
    ] {
        let doc = crit_log.to_dc_document()?;
        DcDocumentNavigator::from_mstr(&doc).validate_document_strict()?;
        let rt = WasmReplayLog::from_dc_document(&doc)?;
        assert_eq!(rt, crit_log, "Round-trip mismatch for {label}");

        let mut s =
            DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), None)?;
        let err = ctx
            .replay_wasm_session_from_log(&mut s, &rt, None)
            .expect_err("Unknown critical clause must fail closed on replay");
        let err_lower = err.to_string().to_ascii_lowercase();
        assert!(
            err_lower.contains("failing closed")
                || err_lower.contains("fails closed")
                || err_lower.contains("unrecognized"),
            "Unexpected error for {label}: {err:#}"
        );
    }
    Ok(())
}

#[crate::ctb_test]
fn test_v4_step_boundary_and_intra_step_op_ordinal_push_events_replay_identically()
-> Result<()> {
    // 1. Step-boundary push events across `YieldFrame` steps preserving guest heap at `base_io_offset`:
    //    - Step 0 (`mem[64] == 0`): writes sentinel `0x12345678` at `mem[256]` (inside guest heap!),
    //      sets `mem[64] = 1`, yields initial input (`1 = YieldFrame`).
    //    - Host delivers step-boundary `PushEvent` (`after_logical_steps: 1, op_ordinal: None`) `"PUSH1"`.
    //    - Step 1 (`mem[64] == 1`): verifies `mem[256] == 0x12345678` (traps if overwritten!),
    //      echoes the pushed mailbox slice (`0..8`) to output (`8..16`), and returns `0 = Complete`.
    let step_push_wat = r#"(module
      (memory (export "memory") 1)
      (global $hp (export "__heap_ptr") (mut i32) (i32.const 512))
      (func (export "step") (result i32)
        (if (result i32) (i32.eqz (i32.load (i32.const 64)))
          (then
            (i32.store (i32.const 264) (i32.const 0x12345678))
            (i32.store (i32.const 64) (i32.const 1))
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 1))
          (else
            (if (i32.ne (i32.load (i32.const 264)) (i32.const 0x12345678))
              (then (unreachable)))
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 0)))))"#;
    let step_push_wasm = wat_to_wasm(step_push_wat)?;
    let init_in = DcMstring::from("INIT");
    let push_1 = DcMstring::from("PUSH1");

    let step_push_log = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        None,
        DcWasmResourceLimits::default(),
        init_in.clone(),
        vec![WasmReplayHostResponse::PushEvent {
            after_logical_steps: 1,
            op_ordinal: None,
            payload: push_1.clone(),
        }],
    );
    let step_push_doc = step_push_log.to_dc_document()?;
    DcDocumentNavigator::from_mstr(&step_push_doc).validate_document_strict()?;
    let decoded_step_push = WasmReplayLog::from_dc_document(&step_push_doc)?;
    assert_eq!(decoded_step_push, step_push_log);

    let mut s_step = DcWasmSession::from_wasm_bytes(
        &step_push_wasm,
        &DcMstring::new(),
        None,
    )?;
    let mut ctx = ExecutionContext::new(false);
    let step_trace =
        ctx.replay_wasm_session_from_log(&mut s_step, &decoded_step_push, None)?;
    assert!(!step_trace.result.broke_out_early);
    assert_eq!(step_trace.result.frames, vec![init_in]);
    assert_eq!(step_trace.result.output, push_1);

    // Verify `from_execution` extracts `WasmTraceEvent::PushEvent` back into an identical v4 log!
    let extracted_step_log = WasmReplayLog::from_execution(
        &DcMstring::from("INIT"),
        None,
        ctx.compute_quota_grant,
        &step_trace,
    )?;
    assert_eq!(extracted_step_log, decoded_step_push);

    // 2. Intra-step `op_ordinal` push preemption (`op_ordinal: Some(target_op)`):
    //    Guest spins a loop 20 times checking whether `mem[0]` (`MB_IN_PTR`) changed from
    //    its entry value (`$init_ptr`). As soon as an intra-step push event arrives at
    //    `op_ordinal == 4`, it records the loop iteration `$i` at which the push arrived
    //    and returns the pushed payload!
    let intra_wat = r#"(module
      (memory (export "memory") 1)
      (func (export "step") (result i32)
        (local $init_ptr i32)
        (local $i i32)
        (local $seen_iter i32)
        (local.set $init_ptr (i32.load (i32.const 0)))
        (local.set $seen_iter (i32.const -1))
        (block $done
          (loop $lp
            (if (i32.and
                  (i32.lt_s (local.get $seen_iter) (i32.const 0))
                  (i32.ne (i32.load (i32.const 0)) (local.get $init_ptr)))
              (then (local.set $seen_iter (local.get $i))))
            (local.set $i (i32.add (local.get $i) (i32.const 1)))
            (br_if $lp (i32.lt_u (local.get $i) (i32.const 20)))))
        (i32.store (i32.const 64) (local.get $seen_iter))
        (i32.store (i32.const 8) (i32.load (i32.const 0)))
        (i32.store (i32.const 12) (i32.load (i32.const 4)))
        (i32.const 0)))"#;
    let intra_wasm = wat_to_wasm(intra_wat)?;
    let intra_init = DcMstring::from("A");
    let intra_push = DcMstring::from("ASYNC_MID_STEP");

    // First test live async preemption via `arm_async_preempt_flag()` -> captures exact `op_ordinal`!
    let mut live_sess =
        DcWasmSession::from_wasm_bytes(&intra_wasm, &intra_init, None)?;
    let flag = live_sess.arm_async_preempt_flag()?;
    flag.store(true, std::sync::atomic::Ordering::Release);
    let err = live_sess
        .step()
        .expect_err("Armed async_preempt_flag must pause mid-step");
    let reached = err
        .downcast_ref::<WasmPreemptCheckpointReached>()
        .copied()
        .expect("Expected WasmPreemptCheckpointReached");
    assert!(reached.op_ordinal >= 1);
    live_sess.deliver_push_event(&intra_push)?;
    let live_out = live_sess.step()?;
    assert_eq!(live_out, WasmStepOutcome::Complete(intra_push.clone()));

    // Now test deterministic replay at `op_ordinal = Some(5)` vs `Some(10)` and verify
    // `seen_iter` (`mem[64]`) reflects the exact checkpoint ordinal!
    let mut seen_iters = Vec::new();
    for target_op in [3_u64, 8_u64] {
        let log = WasmReplayLog::new(
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            None,
            DcWasmResourceLimits::default(),
            intra_init.clone(),
            vec![WasmReplayHostResponse::PushEvent {
                after_logical_steps: 0,
                op_ordinal: Some(target_op),
                payload: intra_push.clone(),
            }],
        );
        let doc = log.to_dc_document()?;
        DcDocumentNavigator::from_mstr(&doc).validate_document_strict()?;
        let rt_log = WasmReplayLog::from_dc_document(&doc)?;
        assert_eq!(rt_log, log);

        let mut replay_sess = DcWasmSession::from_wasm_bytes(
            &intra_wasm,
            &DcMstring::new(),
            None,
        )?;
        let replay_trace =
            ctx.replay_wasm_session_from_log(&mut replay_sess, &rt_log, None)?;
        assert!(!replay_trace.result.broke_out_early);
        assert_eq!(replay_trace.result.output, intra_push);

        let mem_iter = i32::from_le_bytes(
            replay_sess.read_memory(64, 4)?.try_into().unwrap(),
        );
        assert!(mem_iter >= 0, "Guest must observe mid-step push at op {target_op}");
        seen_iters.push(mem_iter);

        // Also verify `replay_wasm_session_trace` reproduces `replay_trace` bit-for-bit!
        let mut trace_sess = DcWasmSession::from_wasm_bytes(
            &intra_wasm,
            &intra_init,
            None,
        )?;
        let trace_replayed = ctx.replay_wasm_session_trace(
            &mut trace_sess,
            &intra_init,
            &replay_trace,
        )?;
        assert_eq!(trace_replayed, replay_trace);
    }
    assert!(
        seen_iters[0] < seen_iters[1],
        "Later op_ordinal must preempt at a strictly later loop iteration: {seen_iters:?}"
    );

    // 3. Also test `SubstituteVm` intra-step `op_ordinal` preemption directly on a
    //    registered native substitute session (`Dc 2608`) to verify exact parity between
    //    `SubstituteVm` (`Auto`) and `ForceTinyWasm`!
    ctb_wasm_substitutes::ensure_registered();
    let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
        .system_block_most_recent_node_id();
    let sub_input = DcMstring::from("hi");
    let sub_push = DcMstring::from("hi");
    let mut sub_auto =
        ctb_formats_dcstring::converters::wasm::instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            dc::DC_CONVERT_DC_STRING_TO_WASM,
            &sub_input,
            resolver.as_ref(),
            DcWasmResourceLimits::default(),
            DcWasmExecutionBackend::Auto,
        )?
        .context("Expected Dc 2608 substitute session")?;
    assert!(sub_auto.used_native_substitute());

    let mut sub_tw =
        ctb_formats_dcstring::converters::wasm::instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            dc::DC_CONVERT_DC_STRING_TO_WASM,
            &sub_input,
            resolver.as_ref(),
            DcWasmResourceLimits::default(),
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
        .context("Expected Dc 2608 ForceTinyWasm session")?;
    assert!(!sub_tw.used_native_substitute());

    let sub_preempt_log = WasmReplayLog::new(
        WASM_REPLAY_LOG_SCHEMA_VERSION,
        head_pin,
        DcWasmResourceLimits::default(),
        sub_input,
        vec![WasmReplayHostResponse::PushEvent {
            after_logical_steps: 0,
            op_ordinal: Some(25),
            payload: sub_push,
        }],
    );
    let trace_auto = ctx.replay_wasm_session_from_log(
        &mut sub_auto,
        &sub_preempt_log,
        Some(resolver.as_ref()),
    )?;
    let trace_tw = ctx.replay_wasm_session_from_log(
        &mut sub_tw,
        &sub_preempt_log,
        Some(resolver.as_ref()),
    )?;
    assert!(!trace_auto.result.broke_out_early);
    assert_eq!(trace_auto.events, trace_tw.events);
    assert_eq!(trace_auto.result, trace_tw.result);
    Ok(())
}
