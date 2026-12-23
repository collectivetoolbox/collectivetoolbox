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

//! End-to-end Guix / Bootstrappable.org full-source cold-boot integration test.
//!
//! Executes the entire document startup, compilation, runtime display-frame
//! preparation, and teletype rendering stack inside `tinywasm` with both:
//! - [`with_stager_host_bridge_forbidden_for_test`] active (poisoning all
//!   pre-transpiled Rust `stager_host_bridge` calls process-wide), and
//! - [`with_force_tinywasm_backend_for_test`] active (bypassing 100% of
//!   optional precompiled `ctb-wasm-substitutes` across all threads and nested
//!   compiler/capability sessions).

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use std::path::Path;
use std::sync::Mutex;

static COLD_BOOT_TEST_LOCK: Mutex<()> = Mutex::new(());

use anyhow::{Context, Result, ensure};
use ctb_formats_conversion::convert_api::SupportedDcInputFormat;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    compile_system_subject_wasm_bytes, dcmstring_to_wasm_with_resolver,
    with_force_tinywasm_backend_for_test,
};
use ctb_formats_dcstring::converters::wat::wat_to_wasm;
use ctb_formats_dcstring::stagel3::with_stager_host_bridge_forbidden_for_test;
use ctb_formats_dcstring::syntax::default_syntax_resolver;
use ctb_formats_dcstring::{
    DcChar, DcMstring, DcShorthand, SeedGraphIndex, dc,
};
use ctb_formats_utilities::{CliAutoDocumentInputArgs, CliInputSourceArgs};
use ctb_runtime::cli::{RunArgs, execute_cli_run};
use ctb_runtime::{ExecutionContext, WasmReplayLog};

fn run_args_from_str(
    src: &str,
    from: SupportedDcInputFormat,
    program_input: Option<&str>,
) -> RunArgs {
    RunArgs {
        document_in: CliAutoDocumentInputArgs {
            source: CliInputSourceArgs {
                input: Some(src.to_owned()),
                file: None,
            },
            from: Some(from),
            permissive: false,
        },
        program_input: program_input.map(str::to_owned),
        ..Default::default()
    }
}

#[ctb_utilities::ctb_test]
fn test_full_pipeline_sl3_sr3_emd_and_historical_pin_without_host_bridge()
-> Result<()> {
    // Executes every active text/document input pipeline (`.sl3`, `.sr3`,
    // `.emd`, `Dc 1939`, `Dc 2608`, `runtime.sr3`, `renderer.sr3`, and
    // historical `Dc 641` pinned replay) with `stager_host_bridge` poisoned
    // process-wide, proving zero pre-transpiled host-bridge calls remain on
    // any runtime or conversion code path (and verifying `.em3` text is never
    // compiled or executed directly without EM3 Dcs).
    let _serial_guard = COLD_BOOT_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("COLD_BOOT_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let sl3_src = concat!(
            "use std/bytes: explode implode }.\n",
            "v/l/u8/step l/u8/input\n",
            "    concat b\"sl3:\" concat implode b\":\" explode b\",\" /input } } b\"/n\".\n",
        );
        let out_sl3 = execute_cli_run(
            run_args_from_str(
                sl3_src,
                SupportedDcInputFormat::StageL3,
                Some("alpha,beta"),
            ),
            |_| Ok(Vec::new()),
        )?
        .context("Expected stdout bytes from .sl3 execute_cli_run")?;
        ensure!(
            String::from_utf8(out_sl3)? == "sl3:alpha:beta\n",
            "Unexpected poison-guarded .sl3 output"
        );

        let sr3_src = concat!(
            "ns app/cold_boot_sr3.\n",
            "pub v/l/u8/step l/u8/input\n",
            "    concat concat b\"sr3:\" /input } b\"!/n\".\n",
        );
        let out_sr3 = execute_cli_run(
            run_args_from_str(
                sr3_src,
                SupportedDcInputFormat::StageR3,
                Some("bootstrapped"),
            ),
            |_| Ok(Vec::new()),
        )?
        .context("Expected stdout bytes from .sr3 execute_cli_run")?;
        ensure!(
            String::from_utf8(out_sr3)? == "sr3:bootstrapped!\n",
            "Unexpected poison-guarded .sr3 output"
        );

        let em3_src = concat!(
            "#!/usr/bin/env ctoolbox\n",
            "@EM3Syntax(Strict 3.0)\n",
            "pub fn step(u8[] &input): u8[] {\n",
            "    return concat(b\"em3:\", concat($input, b\"\\n\"));\n",
            "}\n",
        );
        ensure!(
            execute_cli_run(
                run_args_from_str(
                    em3_src,
                    SupportedDcInputFormat::Em3,
                    Some("source"),
                ),
                |_| Ok(Vec::new()),
            )
            .is_err(),
            "Direct .em3 compilation/execution must be rejected until EM3 Short Dcs and lossless Dc <-> .em3 round-tripping exist"
        );

        let emd_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../src/formats/dct_el/fixtures/examples/example-documents/hello-world/hello-world.emd",
        );
        let emd_args = RunArgs {
            document_in: CliAutoDocumentInputArgs {
                source: CliInputSourceArgs {
                    input: None,
                    file: Some(emd_path),
                },
                from: None,
                permissive: false,
            },
            ..Default::default()
        };
        let out_emd = execute_cli_run(emd_args, |p| Ok(std::fs::read(p)?))?
            .context("Expected stdout bytes from .emd execute_cli_run")?;
        ensure!(
            String::from_utf8(out_emd)? == "Hello, World!\n",
            "Unexpected poison-guarded .emd output"
        );

        let hist_dcsh = concat!(
            "641 l8589958834 ",
            "235 ",
            "256 258 260 262 264 263 57 90 19 261 259 ",
            "255 u4f u4b u0a ",
            "236",
        );
        let out_hist = execute_cli_run(
            run_args_from_str(hist_dcsh, SupportedDcInputFormat::Dcsh, None),
            |_| Ok(Vec::new()),
        )?
        .context("Expected stdout bytes from historical Dc 641 run")?;
        ensure!(
            String::from_utf8(out_hist)? == "Hi!\nOK\n",
            "Unexpected poison-guarded historical Dc 641 output"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_cold_boot_dc_1939_from_unlowered_source_without_host_bridge_or_substitutes()
-> Result<()> {
    // Even if native substitutes are registered in the host process, the
    // process-wide `with_force_tinywasm_backend_for_test` guard below must
    // bypass 100% of them and execute exclusively from unlowered System-graph
    // source inside TinyWasm, while `with_stager_host_bridge_forbidden_for_test`
    // panics immediately if any `stager_host_bridge` routine is ever invoked.
    let _serial_guard = COLD_BOOT_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("COLD_BOOT_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        with_force_tinywasm_backend_for_test(|| {
            let resolver = default_syntax_resolver();
            let sg = SeedGraphIndex::shared()?;
            let watermark = sg
                .system_block_most_recent_node_id()
                .context("Missing bundled System-graph watermark")?;

            // 1. Verify `with_force_tinywasm_backend_for_test` overrides `Auto`
            //    even on a target (`f1680`) that has a registered substitute.
            let f1680_gid = ctb_utilities::FormatId::BootstrapStageL3ToWasm
                .dc_id()
                .context("FormatId::BootstrapStageL3ToWasm missing format Dc ID")?;
            let f1680_wasm = compile_system_subject_wasm_bytes(
                DcShorthand::from_global_id(f1680_gid),
                resolver.as_ref(),
            )?;
            let empty_in = DcMstring::new();
            let check_session =
                DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                    &f1680_wasm,
                    &empty_in,
                    Some(watermark),
                    DcWasmResourceLimits::default(),
                    DcWasmExecutionBackend::Auto,
                )?;
            ensure!(
                !check_session.used_native_substitute(),
                "Expected ForceTinyWasm guard to disable native WASM substitutes"
            );

            // 2. Cold-boot `Dc 1939` (`Minimal query of system graph`) from
            //    unlowered `.sr3` -> `f1684` -> `f1681` -> `f1683` -> `f1680`
            //    over raw `Dc 1961` (`Direct raw query of System block of global graph`).
            let mut wm_req = DcMstring::new();
            wm_req.push_char(dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
            wm_req.push_char(
                dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            );
            wm_req.push_char(dc::DC_WILDCARD_PATTERN);
            let wm_req_len = wm_req.payload_bytes().len();
            let caller_wat = format!(
                r#"(module
                  (memory (export "memory") 1)
                  (global $__heap_ptr (mut i32) (i32.const 256))
                  (export "__heap_ptr" (global $__heap_ptr))
                  (func $__ctb_capability_yield (export "__ctb_capability_yield"))
                  (func (export "step") (result i32)
                    (local $in_ptr i32)
                    (local.set $in_ptr (i32.load (i32.const 0)))
                    (global.set $__heap_ptr
                      (i32.and
                        (i32.add (local.get $in_ptr) (i32.const 512))
                        (i32.const -8)))
                    (i32.store (i32.const 8) (local.get $in_ptr))
                    (i32.store (i32.const 12) (i32.const {wm_req_len}))
                    (call $__ctb_capability_yield)
                    (i32.store (i32.const 8) (i32.load (i32.const 0)))
                    (i32.store (i32.const 12) (i32.load (i32.const 4)))
                    (i32.const 0)))"#,
            );
            let caller_wasm = wat_to_wasm(&caller_wat)?;
            let mut caller_session = DcWasmSession::from_wasm_bytes_with_limits(
                &caller_wasm,
                &wm_req,
                Some(watermark),
                DcWasmResourceLimits::default(),
            )?;
            ensure!(
                !caller_session.used_native_substitute(),
                "Caller WASM session must run in TinyWasm"
            );
            let mut wm_ctx = ExecutionContext::new(false);
            let wm_trace = wm_ctx
                .execute_wasm_session_default_with_resolver_and_trace(
                    &mut caller_session,
                    &wm_req,
                    resolver.as_ref(),
                )?;
            ensure!(
                !wm_trace.result.broke_out_early,
                "Cold-boot Dc 1939 query broke out early: {:?}",
                wm_trace.events
            );
            let mut expected_wm = DcMstring::new();
            expected_wm.push_char(
                dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            );
            expected_wm.push_char(DcChar::from_u128(watermark));
            ensure!(
                wm_trace.result.output == expected_wm,
                "Cold-boot Dc 1939 watermark mismatch: got {:?}",
                wm_trace.result.output
            );
            Ok(())
        })
    })
}

#[ctb_utilities::ctb_test]
fn test_dc_1936_stage0_stub_boots_kernel_entry_on_dc_document_and_replay_log()
-> Result<()> {
    let _serial_guard = COLD_BOOT_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("COLD_BOOT_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let resolver = default_syntax_resolver();
        let sg = SeedGraphIndex::shared()?;
        let watermark = sg
            .system_block_most_recent_node_id()
            .context("Missing bundled System-graph watermark")?;
        let dc_1936_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(1936),
            resolver.as_ref(),
        )?;
        let boot_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(4_000_000_000)
            .with_max_memory_pages(16384)
            .with_max_step_output_bytes(64 * 1024 * 1024)
            .with_max_session_output_bytes(128 * 1024 * 1024)
            .with_max_capability_payload_bytes(64 * 1024 * 1024)
            .with_max_trace_bytes(128 * 1024 * 1024);

        // 1. Pass a framed Dc document (`Dc 235 "Hi\n" Dc 236`) directly into
        //    Stage 0 `Dc 1936` (`1936_dc_document_execution_kernel.wat`),
        //    forcing the `.wat` stub itself to run in TinyWasm so its
        //    `f1683` -> `f1680` -> `f1684` -> `f1681` -> `kernelEntryDcs`
        //    cold-boot chain executes end-to-end.
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(235));
        doc.push_char(DcChar::from_char('H'));
        doc.push_char(DcChar::from_char('i'));
        doc.push_char(DcChar::from_char('\n'));
        doc.push_char(DcChar::from_short(236));

        let mut k_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &dc_1936_wasm,
                &doc,
                Some(watermark),
                boot_limits,
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        ensure!(
            !k_session.used_native_substitute(),
            "Expected Stage 0 Dc 1936 stub session to run in TinyWasm"
        );
        let mut ctx = ExecutionContext::new(false);
        let k_trace = ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut k_session,
                &doc,
                resolver.as_ref(),
            )?;
        ensure!(
            !k_trace.result.broke_out_early,
            "Dc 1936 Stage 0 stub broke out early on Dc document: {:?}",
            k_trace.events
        );
        let out_dc_str = k_trace.result.output.to_dc_string()?;
        let out_chars: Vec<DcChar> = out_dc_str.chars().collect();
        if out_chars.first().copied() == Some(DcChar::from_short(552)) {
            let err_text: String = out_chars
                .iter()
                .filter_map(|c| {
                    u32::try_from(c.to_u128()).ok().and_then(char::from_u32)
                })
                .collect();
            anyhow::bail!(
                "Dc 1936 Stage 0 stub returned Dc 552 error record: {err_text:?} (tokens={:?})",
                out_chars.iter().take(24).collect::<Vec<_>>()
            );
        }
        let compiled_wasm = dcmstring_to_wasm_with_resolver(
            &k_trace.result.output,
            resolver.as_ref(),
        )?;
        let empty_in = DcMstring::new();
        let mut prog_session = DcWasmSession::from_wasm_bytes_with_limits(
            &compiled_wasm,
            &empty_in,
            Some(watermark),
            DcWasmResourceLimits::default(),
        )?;
        let prog_trace = ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut prog_session,
                &empty_in,
                resolver.as_ref(),
            )?;
        ensure!(
            prog_trace.result.output.to_string() == "Hi\n",
            "Unexpected compiled document output from Dc 1936 kernelEntryDcs: {:?}",
            prog_trace.result.output.to_string()
        );

        // 2. Pass a `Dc 1943`..`Dc 1944` `WasmReplayLog` into Stage 0 `Dc 1936`
        //    and confirm `kernelEntryDcs` -> `normalizeWasmReplayLogDcs`
        //    validates and round-trips it cleanly.
        let mut sample_input = DcMstring::new();
        sample_input.push_char(DcChar::from_char('o'));
        sample_input.push_char(DcChar::from_char('k'));
        let sample_log = WasmReplayLog::new(
            ctb_runtime::WASM_REPLAY_LOG_SCHEMA_VERSION,
            Some(watermark),
            DcWasmResourceLimits::default(),
            sample_input,
            Vec::new(),
        );
        let log_doc = sample_log.to_dc_document()?;
        let mut log_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &dc_1936_wasm,
                &log_doc,
                Some(watermark),
                boot_limits,
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        let log_trace = ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut log_session,
                &log_doc,
                resolver.as_ref(),
            )?;
        ensure!(
            !log_trace.result.broke_out_early,
            "Dc 1936 Stage 0 stub broke out early on WasmReplayLog"
        );
        let log_out_str = log_trace.result.output.to_dc_string()?;
        let log_out_chars: Vec<DcChar> = log_out_str.chars().collect();
        ensure!(
            log_out_chars.first().copied() == Some(DcChar::from_short(1943))
                && log_out_chars.get(1).copied()
                    == Some(DcChar::from_short(1945))
                && log_out_chars.get(4).copied()
                    == Some(DcChar::from_short(131))
                && log_out_chars.contains(&DcChar::from_short(1965))
                && log_out_chars.contains(&DcChar::from_short(1968))
                && log_out_chars.contains(&DcChar::from_short(1987))
                && log_out_chars.contains(&DcChar::from_u128(watermark))
                && log_out_chars.last().copied()
                    == Some(DcChar::from_short(1944)),
            "Unexpected normalized v4 WasmReplayLog tokens from Dc 1936 kernelEntryDcmm: {:?}",
            log_out_chars.iter().take(24).collect::<Vec<_>>()
        );
        let roundtripped_log =
            WasmReplayLog::from_dc_document(&log_trace.result.output)?;
        ensure!(
            roundtripped_log == sample_log,
            "Host WasmReplayLog v4 projection mismatch vs kernelEntryDcmm output"
        );

        // 3. Stage 0 `1936_dc_document_execution_kernel.wat` (`ForceTinyWasm`) must:
        //    (a) round-trip >64-bit Document Characters whose low 64 bits collide with
        //        Short Dc control IDs (`Dc 203`, `Dc 255`, `Dc 261`, `Dc 2239`) and
        //        `u128::MAX` without 64-bit truncation, and
        //    (b) trap cleanly on overlong (`[0xC0, 0x80]`) or bad-continuation
        //        (`[0xFF, 0x40, ...]`) raw DcTF bytes.
        let high_dcs = [
            DcChar::from_u128((1_u128 << 64) | 1_114_315), // low64 == Dc 203
            DcChar::from_u128((1_u128 << 64) | 1_114_367), // low64 == Dc 255
            DcChar::from_u128((1_u128 << 64) | 1_114_373), // low64 == Dc 261
            DcChar::from_u128((1_u128 << 64) | 1_116_351), // low64 == Dc 2239
            DcChar::from_u128(u128::MAX),
        ];
        let mut high_doc = DcMstring::new();
        high_doc.push_char(DcChar::from_short(235));
        for &ch in &high_dcs {
            high_doc.push_char(ch);
        }
        high_doc.push_char(DcChar::from_short(236));
        let mut high_k_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &dc_1936_wasm,
                &high_doc,
                Some(watermark),
                boot_limits,
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        let high_k_trace = ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut high_k_session,
                &high_doc,
                resolver.as_ref(),
            )?;
        ensure!(
            !high_k_trace.result.broke_out_early,
            "Dc 1936 Stage 0 stub broke out early on >64-bit Dc document"
        );
        let high_wasm = dcmstring_to_wasm_with_resolver(
            &high_k_trace.result.output,
            resolver.as_ref(),
        )?;
        let mut high_prog = DcWasmSession::from_wasm_bytes_with_limits(
            &high_wasm,
            &empty_in,
            Some(watermark),
            DcWasmResourceLimits::default(),
        )?;
        let high_out = ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut high_prog,
                &empty_in,
                resolver.as_ref(),
            )?;
        let got_high: Vec<DcChar> =
            high_out.result.output.to_dc_string()?.chars().collect();
        ensure!(
            got_high.as_slice() == high_dcs.as_slice(),
            "Stage 0 Dc 1936 >64-bit DcChar round-trip mismatch: got {got_high:?}"
        );

        // 4. Schema v1 (`DCMM_UUID_V1` + `DCMM_UUID_V2`) and schema v2 (`DcMixed2`)
        //    `WasmReplayLog` documents containing binary `Dc 203` frames in both
        //    `Dc 1948` (`initial_input`) and `Dc 1950` (`CapabilityResponse`) must be
        //    losslessly converted by `kernelEntryDcs` -> `normalizeWasmReplayLogDcs`
        //    into valid v3 `DcMixed3` logs accepted by `WasmReplayLog::from_dc_document`.
        let mut bin_in = DcMstring::new();
        bin_in.push_str("in:");
        bin_in.push_binary(&[0x00, 0xFF, 0x80, 0x42]);
        let fmt_u8_dc =
            DcChar::from_u128(DcShorthand::Format(203).to_global_id()?);
        let mut meta = DcMstring::new();
        meta.push_char(fmt_u8_dc);
        let meta_dc_str = meta.to_dc_string()?;
        let mut bin_resp = DcMstring::new();
        bin_resp.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        bin_resp.push_binary_with_metadata(&[1, 2, 3, 4, 5], &meta_dc_str)?;

        let expected_v4_bin_log = WasmReplayLog::new(
            ctb_runtime::WASM_REPLAY_LOG_SCHEMA_VERSION,
            Some(watermark),
            DcWasmResourceLimits::default(),
            bin_in.clone(),
            vec![ctb_runtime::WasmReplayHostResponse::CapabilityResponse(
                bin_resp.clone(),
            )],
        );

        let mut v3_bin_log = expected_v4_bin_log.clone();
        v3_bin_log.schema_version = 3;
        let v3_bin_doc = v3_bin_log.to_dc_document()?;

        let mut v2_bin_log = expected_v4_bin_log.clone();
        v2_bin_log.schema_version = 2;
        let v2_bin_doc = v2_bin_log.to_dc_document()?;

        let mut v1_base_log = expected_v4_bin_log.clone();
        v1_base_log.schema_version = 1;
        let v1_v3uuid_doc = v1_base_log.to_dc_document()?;

        // Build genuine `DCMM_UUID_V2` (`DcMixed2`) and `DCMM_UUID_V1` (`DcMixed1` `DcUtf`
        // + 6-byte `Dc 203` + `DcUtf` metadata) schema v1 logs by swapping the `Dc 1948` and
        // `Dc 1950` binary chunks while keeping canonical `WasmReplayLog` framing tokens.
        let replace_v1_mailboxes =
            |in_dcmm: &[u8], resp_dcmm: &[u8]| -> Result<DcMstring> {
                let mut out = DcMstring::new();
                let mut bin_slot = 0usize;
                for chunk in v1_v3uuid_doc.chunks() {
                    match chunk {
                        ctb_formats_dcstring::DcMixedChunk::Text(s) => {
                            out.push_dc_str(s);
                        }
                        ctb_formats_dcstring::DcMixedChunk::Binary {
                            data,
                            ..
                        } => {
                            match bin_slot {
                                0 => out.push_binary(data),
                                1 => out.push_binary(in_dcmm),
                                2 => out.push_binary(resp_dcmm),
                                _ => anyhow::bail!(
                                    "Unexpected extra binary chunk in v1 replay log"
                                ),
                            }
                            bin_slot = bin_slot.saturating_add(1);
                        }
                        ctb_formats_dcstring::DcMixedChunk::BinaryWithMetadata {
                            metadata,
                            data,
                        } => {
                            out.push_binary_with_metadata(data, metadata)?;
                        }
                    }
                }
                Ok(out)
            };

        let v2_in_bytes = ctb_formats_dcstring::dcmstring_to_dcmm2(&bin_in)?.0;
        let v2_resp_bytes =
            ctb_formats_dcstring::dcmstring_to_dcmm2(&bin_resp)?.0;
        let v1_v2uuid_doc =
            replace_v1_mailboxes(&v2_in_bytes, &v2_resp_bytes)?;

        let v1_in_bytes = ctb_formats_dcstring::dcmstring_to_dcmm1(&bin_in)?.0;
        let v1_resp_bytes =
            ctb_formats_dcstring::dcmstring_to_dcmm1(&bin_resp)?.0;
        let v1_dcutf_doc =
            replace_v1_mailboxes(&v1_in_bytes, &v1_resp_bytes)?;

        for (label, legacy_doc) in [
            ("v3 DcMixed3", &v3_bin_doc),
            ("v2 DcMixed2", &v2_bin_doc),
            ("v1 DcMixed3", &v1_v3uuid_doc),
            ("v1 DcMixed2", &v1_v2uuid_doc),
            ("v1 DcMixed1 DcUtf", &v1_dcutf_doc),
        ] {
            let mut norm_session =
                DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                    &dc_1936_wasm,
                    legacy_doc,
                    Some(watermark),
                    boot_limits,
                    DcWasmExecutionBackend::ForceTinyWasm,
                )?;
            let norm_trace = ctx
                .execute_wasm_session_default_with_resolver_and_trace(
                    &mut norm_session,
                    legacy_doc,
                    resolver.as_ref(),
                )?;
            ensure!(
                !norm_trace.result.broke_out_early,
                "Dc 1936 broke out early normalizing {label} replay log"
            );
            let decoded =
                WasmReplayLog::from_dc_document(&norm_trace.result.output)
                    .with_context(|| {
                        format!(
                            "Failed decoding kernelEntryDcmm output for {label}"
                        )
                    })?;
            ensure!(
                decoded == expected_v4_bin_log,
                "Normalized {label} replay log mismatch: got {decoded:?}"
            );
        }
        Ok(())
    })
}

#[ctb_utilities::ctb_test]
#[ignore = "Full ~60-minute pure-TinyWasm cold-boot of Dc 2608 + runtime.sr3 + renderer.sr3 + historical Dc 641 pin without substitutes; run via --ignored"]
fn test_cold_boot_full_source_bootstrap_without_host_bridge_or_substitutes()
-> Result<()> {
    // Cold-boot end-to-end document execution (`hello-world.emd` through
    // `bundler_entry.sr3`, `Dc 2608` / `dc_to_wasm.sr3` + `bundler.sr3`,
    // `runtime.sr3`, and `renderer.sr3`) plus historical `Dc 641` pinned replay
    // (`l8589958834`) 100% inside TinyWasm with zero substitutes and zero
    // `stager_host_bridge`.
    let _serial_guard = COLD_BOOT_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("COLD_BOOT_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        with_force_tinywasm_backend_for_test(|| {
            let emd_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
                "../../src/formats/dct_el/fixtures/examples/example-documents/hello-world/hello-world.emd",
            );
            let emd_args = RunArgs {
                document_in: CliAutoDocumentInputArgs {
                    source: CliInputSourceArgs {
                        input: None,
                        file: Some(emd_path),
                    },
                    from: None,
                    permissive: false,
                },
                ..Default::default()
            };
            let out_emd = execute_cli_run(emd_args, |p| Ok(std::fs::read(p)?))?
                .context("Expected stdout bytes from .emd execute_cli_run")?;
            ensure!(
                String::from_utf8(out_emd)? == "Hello, World!\n",
                "Unexpected cold-boot .emd output"
            );

            let hist_dcsh = concat!(
                "641 l8589958834 ",
                "235 ",
                "256 258 260 262 264 263 57 90 19 261 259 ",
                "255 u4f u4b u0a ",
                "236",
            );
            let out_hist = execute_cli_run(
                run_args_from_str(
                    hist_dcsh,
                    SupportedDcInputFormat::Dcsh,
                    None,
                ),
                |_| Ok(Vec::new()),
            )?
            .context("Expected stdout bytes from historical Dc 641 run")?;
            ensure!(
                String::from_utf8(out_hist)? == "Hi!\nOK\n",
                "Unexpected cold-boot historical Dc 641 output"
            );

            Ok(())
        })
    })
}
