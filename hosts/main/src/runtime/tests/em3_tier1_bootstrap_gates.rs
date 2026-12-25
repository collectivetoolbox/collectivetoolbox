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

//! Acceptance Gates `G0`–`G10` for the Tier 1 EM3 Strict (`@EM3Syntax(Strict 3.0)`)
//! two-pass bootstrap lowerer:
//! - Pass 1 (`compileEm3StrictToDcDcs` `l8590107487` + `formatEm3DcToStrictDcs`
//!   `l8590107488`)
//! - Gate G2 (`auditNoCrossNodeStringLeaksDcs` `l8590107445`)
//! - Pass 2 (`FormatId::BootstrapEm3ToStageR3` `f1685`)

#[expect(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Integration test root"
)]
use ctb_utilities::*;

use std::str::FromStr;
use std::sync::Mutex;

use anyhow::{Context, Result, ensure};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    dcmstring_to_wasm_with_resolver, run_graph_stager_dc_2608_with_quota,
    run_graph_stager_dcs_routine_with_quota,
    with_force_tinywasm_backend_for_test,
};
use ctb_formats_dcstring::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE, DC_TYPE_STRING,
};
use ctb_formats_dcstring::stagel3::with_stager_host_bridge_forbidden_for_test;
use ctb_formats_dcstring::syntax::{
    SyntaxRuleResolver, default_syntax_resolver,
};
use ctb_formats_dcstring::{DcChar, DcMstring, DcShorthand};
use ctb_runtime::{ExecutionContext, WasmReplayLog};

static GATE_TEST_LOCK: Mutex<()> = Mutex::new(());

const PASS1_COMPILE_DCS_ID: u128 = 8_590_107_487;
const PASS1_FORMAT_DCS_ID: u128 = 8_590_107_488;
const GATE_G2_AUDIT_DCS_ID: u128 = 8_590_107_445;

fn chars_from_ascii(s: &str) -> Vec<DcChar> {
    let mut d = DcMstring::new();
    d.push_str(s);
    d.to_dc_string()
        .map(|ds| ds.chars().collect())
        .unwrap_or_default()
}

fn dcs_from_ascii(s: &str) -> DcMstring {
    let mut out = DcMstring::new();
    out.push_str(s);
    out
}

fn run_dcs_routine(routine_dc: DcChar, input: &[DcChar]) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    run_graph_stager_dcs_routine_with_quota(
        routine_dc,
        input,
        resolver.as_ref(),
        None,
    )?
    .with_context(|| {
        format!(
            "Graph routine {} returned None from run_graph_stager_dcs_routine_with_quota",
            routine_dc.to_u128()
        )
    })
}

fn compile_and_run_lowered_stager_tokens(
    sr3_toks: &[DcChar],
    program_input: &DcMstring,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    let sg = resolver
        .seed_graph()
        .context("Missing SeedGraphIndex on default resolver")?;
    let mut call = Vec::with_capacity(sr3_toks.len() + 8);
    call.push(DC_CONVERT_DC_STRING_TO_WASM);
    call.push(DC_BEGIN_LITERAL);
    call.push(DC_BEGIN_TYPE_DEF);
    call.push(DC_TYPE_STRING);
    call.push(DC_END_TYPE_DEF);
    for &tok in sr3_toks {
        if tok == DC_ESCAPE
            || tok == DC_BEGIN_LITERAL
            || tok == DC_END_LITERAL
        {
            call.push(DC_ESCAPE);
        }
        call.push(tok);
    }
    call.push(DC_END_LITERAL);
    let wasm_doc =
        run_graph_stager_dc_2608_with_quota(&call, resolver.as_ref(), None)?
            .context("Dc 2608 returned None while lowering StageR 3 module")?;
    let wasm_bytes =
        dcmstring_to_wasm_with_resolver(&wasm_doc, resolver.as_ref())?;
    let watermark = sg.raw_watermark_at(None);
    let mut ctx = ExecutionContext::new(false);
    let mut session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &wasm_bytes,
        program_input,
        watermark,
        DcWasmResourceLimits::default(),
        backend,
    )?;
    let trace = ctx.execute_wasm_session_default_with_resolver_and_trace(
        &mut session,
        program_input,
        resolver.as_ref(),
    )?;
    ensure!(
        !trace.result.broke_out_early,
        "Executed EM3-lowered WASM session broke out early: events={:?}",
        trace.events
    );
    Ok(trace.result.output)
}

#[ctb_utilities::ctb_test]
fn test_g0_g2_f1685_reconciled_and_zero_cross_node_string_leaks() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let resolver = default_syntax_resolver();
        let sg = resolver
            .seed_graph()
            .context("Missing SeedGraphIndex on default resolver")?;
        let f1685 = DcShorthand::from_str("f1685")?;
        let (_node_id, decomp) = sg
            .resolve_stagel_decomposition_tokens(f1685)?
            .context("f1685 (BootstrapEm3ToStageR3) missing from System graph")?;
        ensure!(
            !decomp.is_empty(),
            "f1685 System graph decomposition must be non-empty"
        );

        // Gate G2: run `auditNoCrossNodeStringLeaksDcs` (l8590107445) in-graph
        // on clean `[atom_dc]` vs leaked `Dc 270` string-callee decompositions.
        let g2_dc = DcChar::from_long(GATE_G2_AUDIT_DCS_ID);
        let clean_out = run_dcs_routine(
            g2_dc,
            &[
                DcChar::from_short(2293),
                DcChar::from_short(255),
                DcChar::from_short(1991),
            ],
        )?;
        ensure!(
            clean_out == dcs_from_ascii("OK"),
            "Gate G2 auditor rejected clean atom_dc stream: {clean_out:?}"
        );

        let leak_out = run_dcs_routine(
            g2_dc,
            &[DcChar::from_short(2293), DcChar::from_short(270)],
        )?;
        ensure!(
            leak_out == dcs_from_ascii("LEAK"),
            "Gate G2 auditor failed to reject Dc 270 leak: {leak_out:?}"
        );

        // Gate G0: run `f1685` (`BootstrapEm3ToStageR3`) directly from the
        // System graph on empty input (must fail closed with empty dcs).
        let empty_out = run_dcs_routine(DcChar::from_format(1685), &[])?;
        ensure!(
            empty_out.is_empty(),
            "f1685 must fail closed (empty dcs) on empty input, got {empty_out:?}"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g1_g3_g4_g9_g10_pass1_and_f1685_end_to_end_and_replay_parity()
-> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let fmt_dc = DcChar::from_long(PASS1_FORMAT_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Gate G1: valid `@EM3Syntax(Strict 3.0)` module -> Dc 2243..2244,
        // zero auto-stamped Dc 641, AND semantic `Dc -> .em3 -> Dc` round-trip!
        let valid_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_smoke;\n",
            "pub fn addOne(u32 $x): u32 {\n",
            "    $x + 1_u32;\n",
            "}\n",
        );
        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(valid_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.len() > 2,
            "Gate G1: Pass 1 failed on valid Strict 3.0 module"
        );
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G1: Pass 1 output must start with Dc 2243 (BeginEm3Module)"
        );
        ensure!(
            raw_toks.last().copied() == Some(DcChar::from_short(2244)),
            "Gate G1: Pass 1 output must end with Dc 2244 (EndEm3Module)"
        );
        ensure!(
            !raw_toks.contains(&DcChar::from_short(641)),
            "Gate G1: Pass 1 must never auto-stamp Dc 641 (Resolve to pin)"
        );

        // Modular `Dc -> .em3 -> Dc` round-trip parity!
        let formatted_em3 = run_dcs_routine(fmt_dc, &raw_toks)?;
        let fmt_chars: Vec<DcChar> =
            formatted_em3.to_dc_string()?.chars().collect();
        ensure!(
            !fmt_chars.is_empty(),
            "Gate G1: formatEm3DcToStrictDcs returned empty output"
        );
        let reparsed_toks = run_dcs_routine(pass1_dc, &fmt_chars)?;
        ensure!(
            reparsed_toks == em3_toks,
            "Gate G1: Dc -> .em3 -> Dc round-trip mismatch"
        );

        // Gate G3: non-Strict profile, Tier-2 `!` operator, and >79-col lines
        // MUST fail closed (empty dcs).
        for (label, bad_src) in [
            (
                "non-Strict Flexible profile",
                "@EM3Syntax(Flexible 3.0)\npub fn f(): void {}\n",
            ),
            (
                "Tier-2 proof-unwrap operator +!",
                "@EM3Syntax(Strict 3.0)\npub fn f(u32 $a): u32 { $a +! 1_u32; }\n",
            ),
            (
                ">79-column line",
                "@EM3Syntax(Strict 3.0)\n// 01234567890123456789012345678901234567890123456789012345678901234567890123456789\npub fn f(): void {}\n",
            ),
        ] {
            let bad_out =
                run_dcs_routine(pass1_dc, &chars_from_ascii(bad_src))?;
            ensure!(
                bad_out.is_empty(),
                "Gate G3 failed: {label} should have been rejected"
            );
        }

        // Gate G4 + G10: run `f1685` (`BootstrapEm3ToStageR3`) on Pass 1's
        // `Dc 2243..2244` tokens under BOTH `Auto` and `ForceTinyWasm`,
        // verifying valid `Dc 2221..2222` output + bit-for-bit replay parity!
        let sr3_auto = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_tiny = with_force_tinywasm_backend_for_test(|| {
            run_dcs_routine(f1685_dc, &raw_toks)
        })?;
        ensure!(
            sr3_auto == sr3_tiny,
            "Gate G10: Auto vs ForceTinyWasm output diverged"
        );
        let sr3_toks: Vec<DcChar> = sr3_auto.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G4: f1685 output must start with Dc 2221 (BeginStagerModule)"
        );
        ensure!(
            sr3_toks.last().copied() == Some(DcChar::from_short(2222)),
            "Gate G4: f1685 output must end with Dc 2222 (EndStagerModule)"
        );

        // Gate G9: aliased `&mut x, &mut x` MUST fail closed in `f1685`.
        let alias_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g9_alias;\n",
            "fn swap(u32 &mut a, u32 &mut b): void {}\n",
            "pub fn bad(): void {\n",
            "    let u32 $x = 1_u32;\n",
            "    swap(&mut x, &mut x);\n",
            "}\n",
        );
        let alias_toks =
            run_dcs_routine(pass1_dc, &chars_from_ascii(alias_em3))?;
        let alias_raw: Vec<DcChar> =
            alias_toks.to_dc_string()?.chars().collect();
        ensure!(
            !alias_raw.is_empty(),
            "Gate G9 setup: Pass 1 should parse syntactically valid aliased call"
        );
        let alias_lowered = run_dcs_routine(f1685_dc, &alias_raw)?;
        ensure!(
            alias_lowered.is_empty(),
            "Gate G9 failed: aliased `&mut x, &mut x` must be rejected by f1685"
        );

        // Gate G9 (closure capture): capturing a mutable `let` local in `=>`
        // MUST fail closed in `f1685`.
        let mut_cap_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g9_cap;\n",
            "pub fn bad(): u32 {\n",
            "    let u32 $k = 1_u32;\n",
            "    immu fn(u32): u32 $f = (u32 $x): u32 => $x + $k;\n",
            "    $k;\n",
            "}\n",
        );
        let cap_toks =
            run_dcs_routine(pass1_dc, &chars_from_ascii(mut_cap_em3))?;
        let cap_raw: Vec<DcChar> = cap_toks.to_dc_string()?.chars().collect();
        ensure!(
            !cap_raw.is_empty(),
            "Gate G9 setup: Pass 1 should parse syntactically valid closure"
        );
        let cap_lowered = run_dcs_routine(f1685_dc, &cap_raw)?;
        ensure!(
            cap_lowered.is_empty(),
            "Gate G9 failed: closure capturing mutable `let` local must be rejected"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g5_g7_g10_execute_lowered_em3_program_end_to_end() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Gate G5 + G7 + G10: End-to-end EM3 Strict 3.0 -> Pass 1 -> Dc 2243..2244
        // -> f1685 -> Dc 2221..2222 -> Dc 2608 (f1681 -> f1680) -> WASM -> execute!
        let exec_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_e2e_exec;\n",
            "struct Pair {\n",
            "    u8[] a;\n",
            "    u8[] b;\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu Pair $p = Pair(a: b\"em3:\", b: $input);\n",
            "    let u8[] $out = $p.a;\n",
            "    (&mut out).append($p.b);\n",
            "    (&mut out).append(b\"!\");\n",
            "    $out;\n",
            "}\n",
        );
        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(exec_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G5: Pass 1 failed on executable EM3 Strict module"
        );

        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G5: f1685 failed on executable EM3 Strict module"
        );

        let prog_in = dcs_from_ascii("ok");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        ensure!(
            out_auto == dcs_from_ascii("em3:ok!"),
            "Gate G5: unexpected runtime output from lowered EM3 program: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm runtime output diverged"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g6_g8_core_a2_b1_b2_b3_generics_mut_writeback_impl_defer() -> Result<()>
{
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - Core B1: generic `struct Wrap/<T>` + generic `fn id/<T>`
        // - Core A2: `impl Tag` method call (`$t.apply(...)`)
        // - Core B2: `&mut` routine parameter write-back (`appendBang(&mut out)`)
        // - Core B3: `defer` inside non-void block preserving block return value
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g6_g8_full;\n",
            "struct Wrap/<T> {\n",
            "    T val;\n",
            "}\n",
            "fn id/<T>(T $x): T {\n",
            "    $x;\n",
            "}\n",
            "struct Tag {\n",
            "    u8[] pfx;\n",
            "}\n",
            "impl Tag {\n",
            "    fn apply(Tag $self, u8[] $s): u8[] {\n",
            "        let u8[] $r = $self.pfx;\n",
            "        (&mut r).append($s);\n",
            "        $r;\n",
            "    }\n",
            "}\n",
            "fn appendBang(u8[] &mut dst): void {\n",
            "    (&mut dst).append(b\"!\");\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu Wrap/<u8[]> $w = Wrap/<u8[]>(val: id/<u8[]>($input));\n",
            "    immu Tag $t = Tag(pfx: b\"em3:\");\n",
            "    let u8[] $out = $t.apply($w.val);\n",
            "    appendBang(&mut out);\n",
            "    defer { nop; };\n",
            "    $out;\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G6/G8: Pass 1 failed on Core B1/B2/B3 EM3 module"
        );

        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G6/G8: f1685 failed on Core B1/B2/B3 EM3 module"
        );

        let prog_in = dcs_from_ascii("ok");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        ensure!(
            out_auto == dcs_from_ascii("em3:ok!"),
            "Gate G6/G8: unexpected runtime output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on Core B1/B2/B3 program"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g7_g8_core_b3_closures_remove_and_early_return_mut() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - Core B1: generic `impl/<T> Box/<T>` method (`$b.get()`)
        // - Core B2: early `return;` inside `&mut` parameter routine
        // - Core B3: first-class snapshot closure capturing `immu` local + indirect `$f(...)` call
        // - Core A2: CoW `.removeFirst` list mutator
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g7_g8_closures;\n",
            "struct Box/<T> {\n",
            "    T v;\n",
            "}\n",
            "impl/<T> Box/<T> {\n",
            "    fn get(Box/<T> $self): T {\n",
            "        $self.v;\n",
            "    }\n",
            "}\n",
            "fn maybeAppend(u8[] &mut dst, u8[] $s, bool $doIt): void {\n",
            "    if (!$doIt) {\n",
            "        return;\n",
            "    }\n",
            "    (&mut dst).append($s);\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu Box/<u8[]> $b = Box/<u8[]>(v: $input);\n",
            "    immu u8[] $pfx = b\"cl:\";\n",
            "    immu fn(u8[]): u8[] $f = (u8[] $x): u8[] => {\n",
            "        let u8[] $r = $pfx;\n",
            "        (&mut r).append($x);\n",
            "        $r;\n",
            "    };\n",
            "    let u8[] $out = $f($b.get());\n",
            "    maybeAppend(&mut out, b\"NO\", false);\n",
            "    maybeAppend(&mut out, b\"!\", true);\n",
            "    (&mut out).removeFirst(58_u8);\n",
            "    $out;\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G7/G8: Pass 1 failed on Core B3 closure/generic-impl module"
        );

        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G7/G8: f1685 failed on Core B3 closure/generic-impl module"
        );

        let prog_in = dcs_from_ascii("ok");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        // "cl:" + "ok" + "!" with first ':' (ASCII 58) removed -> "clok!"
        ensure!(
            out_auto == dcs_from_ascii("clok!"),
            "Gate G7/G8: unexpected runtime output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on Core B3 closure program"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g10_wasm_replay_log_v4_and_pin_invariance() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let resolver = default_syntax_resolver();
        let sg = resolver
            .seed_graph()
            .context("Missing SeedGraphIndex on default resolver")?;
        let watermark = sg
            .raw_watermark_at(None)
            .context("Missing System graph watermark")?;
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        let pinned_em3 = format!(
            "@pin(641: l{watermark})\n\
             @EM3Syntax(Strict 3.0)\n\
             ns app/em3_g10_pin;\n\
             pub fn step(u8[] $input): u8[] {{\n\
                 let u8[] $out = b\"pin:\";\n\
                 (&mut out).append($input);\n\
                 $out;\n\
             }}\n"
        );
        let em3_toks =
            run_dcs_routine(pass1_dc, &chars_from_ascii(&pinned_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(1965)),
            "Gate G10: Pass 1 must preserve leading @pin (Dc 1965)"
        );

        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(1965)),
            "Gate G10: f1685 must preserve leading @pin (Dc 1965)"
        );
        // Strip leading Dc 1965..1966 pin frame before feeding StageR 3 module
        // to Dc 2608, then run & record WasmReplayLog v4 (Dc 1943..1944).
        let mod_start = sr3_toks
            .iter()
            .position(|c| *c == DcChar::from_short(2221))
            .context("Missing Dc 2221 after leading @pin frame")?;
        let mod_toks = &sr3_toks[mod_start..];
        let mut call = Vec::with_capacity(mod_toks.len() + 8);
        call.push(DC_CONVERT_DC_STRING_TO_WASM);
        call.push(DC_BEGIN_LITERAL);
        call.push(DC_BEGIN_TYPE_DEF);
        call.push(DC_TYPE_STRING);
        call.push(DC_END_TYPE_DEF);
        for &tok in mod_toks {
            if tok == DC_ESCAPE
                || tok == DC_BEGIN_LITERAL
                || tok == DC_END_LITERAL
            {
                call.push(DC_ESCAPE);
            }
            call.push(tok);
        }
        call.push(DC_END_LITERAL);
        let wasm_doc =
            run_graph_stager_dc_2608_with_quota(&call, resolver.as_ref(), None)?
                .context("Dc 2608 returned None for pinned EM3 module")?;
        let wasm_bytes =
            dcmstring_to_wasm_with_resolver(&wasm_doc, resolver.as_ref())?;

        let prog_in = dcs_from_ascii("ok");
        let mut live_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &wasm_bytes,
                &prog_in,
                Some(watermark),
                DcWasmResourceLimits::default(),
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        let mut live_ctx = ExecutionContext::new(false);
        let live_trace = live_ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut live_session,
                &prog_in,
                resolver.as_ref(),
            )?;
        ensure!(
            live_trace.result.output == dcs_from_ascii("pin:ok"),
            "Gate G10: unexpected live output: {:?}",
            live_trace.result.output
        );

        let replay_log = WasmReplayLog::from_execution(
            &prog_in,
            Some(watermark),
            DcWasmResourceLimits::default().max_instructions_per_step,
            &live_trace,
        )?;
        let log_dc = replay_log.to_dc_document()?;
        let log_chars: Vec<DcChar> = log_dc.to_dc_string()?.chars().collect();
        ensure!(
            log_chars.first().copied() == Some(DcChar::from_short(1943))
                && log_chars.last().copied() == Some(DcChar::from_short(1944)),
            "Gate G10: WasmReplayLog must encode as Dc 1943..1944"
        );
        let decoded_log = WasmReplayLog::from_dc_document(&log_dc)?;
        ensure!(
            decoded_log == replay_log,
            "Gate G10: WasmReplayLog Dc round-trip mismatch"
        );

        let mut replay_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &wasm_bytes,
                &prog_in,
                Some(watermark),
                DcWasmResourceLimits::default(),
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        let mut replay_ctx = ExecutionContext::new(false);
        let replayed_trace = replay_ctx.replay_wasm_session_trace(
            &mut replay_session,
            &prog_in,
            &live_trace,
        )?;
        ensure!(
            replayed_trace.result.output == live_trace.result.output,
            "Gate G10: replayed output diverged from live output"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g8_type_inference_named_args_narrow_ints_and_cli_sig() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - Omitted-type `immu`/`let` inference (generic struct ctor, fn call, bytes, narrow ints)
        // - Generic function body type substitution (`Box/<T>(v: $x)` inside `wrapBox/<T>`)
        // - Named-argument reordering on routine calls (`join(b: ..., a: ...)`)
        // - Narrow `i8`/`u16`/`i16` checked arithmetic + comparisons
        // - CoW `.remove` and `.removeLast` list mutators
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g8_infer_narrow;\n",
            "struct Box/<T> {\n",
            "    T v;\n",
            "}\n",
            "impl/<T> Box/<T> {\n",
            "    fn get(Box/<T> $self): T {\n",
            "        $self.v;\n",
            "    }\n",
            "}\n",
            "fn wrapBox/<T>(T $x): Box/<T> {\n",
            "    Box/<T>(v: $x);\n",
            "}\n",
            "fn join(u8[] $a, u8[] $b): u8[] {\n",
            "    let $r = $a;\n",
            "    (&mut r).append($b);\n",
            "    $r;\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu $a8 = 10_i8;\n",
            "    immu $b8 = 20_i8;\n",
            "    immu $s8 = $a8 + $b8;\n",
            "    immu $a16 = 100_u16;\n",
            "    immu $b16 = 200_u16;\n",
            "    immu $s16 = $a16 + $b16;\n",
            "    immu $neg16 = -10_i16;\n",
            "    immu $pos16 = 15_i16;\n",
            "    immu $si16 = $neg16 + $pos16;\n",
            "    immu Box/<u8[]> $wb = wrapBox/<u8[]>($input);\n",
            "    immu $b2 = Box/<u8[]>(v: $wb.get());\n",
            "    let $out = join(b: b\":!\", a: $b2.get());\n",
            "    if ($s8 == 30_i8) {\n",
            "        if ($s16 == 300_u16) {\n",
            "            if ($si16 == 5_i16) {\n",
            "                (&mut out).append(b\":!!\");\n",
            "            }\n",
            "        }\n",
            "    }\n",
            "    (&mut out).remove(58_u8);\n",
            "    (&mut out).removeLast(33_u8);\n",
            "    $out;\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G8: Pass 1 failed on infer/narrow/named-args module"
        );
        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G8: f1685 failed on infer/narrow/named-args module"
        );
        let prog_in = dcs_from_ascii("ok");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        // "ok" + ":!" + ":!!" -> remove all ':' -> "ok!!!" -> removeLast '!' -> "ok!!"
        ensure!(
            out_auto == dcs_from_ascii("ok!!"),
            "Gate G8: unexpected infer/narrow output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on infer/narrow program"
        );

        // Exercises whole-file CLI signature (`Dc 2250..2251`) lowered to `pub fn main`.
        let cli_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "fn(u8[] $input): u8[];\n",
            "ns app/em3_g8_cli_sig;\n",
            "let $out = b\"cli:\";\n",
            "(&mut out).append($input);\n",
            "$out;\n",
        );
        let cli_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(cli_em3))?;
        let cli_raw: Vec<DcChar> = cli_toks.to_dc_string()?.chars().collect();
        ensure!(
            cli_raw.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G8: Pass 1 failed on whole-file CLI signature module"
        );
        let cli_sr3 = run_dcs_routine(f1685_dc, &cli_raw)?;
        let cli_sr3_toks: Vec<DcChar> = cli_sr3.to_dc_string()?.chars().collect();
        ensure!(
            cli_sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G8: f1685 failed on whole-file CLI signature module"
        );
        let cli_out = compile_and_run_lowered_stager_tokens(
            &cli_sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        ensure!(
            cli_out == dcs_from_ascii("cli:ok"),
            "Gate G8: unexpected whole-file CLI signature output: {cli_out:?}"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g8_helpers_errdefer_try_catch_and_multimodule() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - `try { ... } catch (error $e) { ... }` on both error and ok paths
        // - Checked-overflow narrow-int `+?` (`100_i8 +? 50_i8` -> `error:overflow`)
        // - `errdefer` cleanup on result-returning routine
        // - `__em3_pow` (`2 ^ 3 == 8`) and `__em3_exact_div` (`10 / 2 == 5`)
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g8_try_math;\n",
            "fn checkedAdd(i8 $a, i8 $b): result/<u8[], error> {\n",
            "    errdefer { nop; };\n",
            "    immu i8 $sum = $a +? $b;\n",
            "    ok(b\"ok\");\n",
            "}\n",
            "fn mathCheck(): result/<u8[], error> {\n",
            "    immu int $p = 2 ^? 3;\n",
            "    immu int $q = 10 /? 2;\n",
            "    if ($p == 8) {\n",
            "        if ($q == 5) {\n",
            "            return ok(b\":m85\");\n",
            "        }\n",
            "    }\n",
            "    ok(b\":bad\");\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    let $out = $input;\n",
            "    immu u8[] $c1 = try {\n",
            "        checkedAdd(100_i8, 50_i8);\n",
            "    } catch (error $e) {\n",
            "        b\":ovf\";\n",
            "    };\n",
            "    immu u8[] $c2 = try {\n",
            "        checkedAdd(10_i8, 20_i8);\n",
            "    } catch (error $e) {\n",
            "        b\":bad\";\n",
            "    };\n",
            "    immu u8[] $c3 = try {\n",
            "        mathCheck();\n",
            "    } catch (error $e) {\n",
            "        b\":err\";\n",
            "    };\n",
            "    (&mut out).append($c1);\n",
            "    (&mut out).append(b\":\");\n",
            "    (&mut out).append($c2);\n",
            "    (&mut out).append($c3);\n",
            "    $out;\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G8: Pass 1 failed on try/catch/errdefer/math module"
        );
        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G8: f1685 failed on try/catch/errdefer/math module"
        );
        let prog_in = dcs_from_ascii("go");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        ensure!(
            out_auto == dcs_from_ascii("go:ovf:ok:m85"),
            "Gate G8: unexpected try/catch/math output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on try/catch/math program"
        );

        // Exercises multi-module `f1685` bundling: a pass-through StageR 3 module
        // (`Dc 2221..2222`) prepended before an EM3 module (`Dc 2243..2244`).
        let mut bundled = Vec::with_capacity(sr3_toks.len() + raw_toks.len());
        bundled.extend_from_slice(&sr3_toks);
        bundled.extend_from_slice(&raw_toks);
        let bundled_out = run_dcs_routine(f1685_dc, &bundled)?;
        let bundled_chars: Vec<DcChar> =
            bundled_out.to_dc_string()?.chars().collect();
        ensure!(
            bundled_chars.len() == sr3_toks.len() * 2
                && bundled_chars.starts_with(&sr3_toks)
                && bundled_chars.ends_with(&sr3_toks),
            "Gate G8: multi-module f1685 pass-through + EM3 lowering mismatch (got {} vs expected {})",
            bundled_chars.len(),
            sr3_toks.len() * 2
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g8_deep_pattern_matching() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - Literal `match` arm (`eq 2_u32 => ...`)
        // - Struct pattern destructuring (`Dc 2311..2312`) with guard (`if ($a == 1_u32)`)
        // - Sequence pattern (`Dc 2313..2315`) with prefix literal + `...$rest`
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g8_match;\n",
            "struct Pt {\n",
            "    u32 x;\n",
            "    u32 y;\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu Pt $p = Pt(x: 1_u32, y: 2_u32);\n",
            "    immu u8[] $s1 = match ($p) {\n",
            "        case Pt(x: 1_u32, y: $b) => match ($b) {\n",
            "            eq 2_u32 => b\"pt:\";\n",
            "            else => b\"no:\";\n",
            "        };\n",
            "        else => b\"bad:\";\n",
            "    };\n",
            "    immu u8[] $s2 = match ($input) {\n",
            "        case [111_u8, ...$rest] => $rest;\n",
            "        else => b\"?\";\n",
            "    };\n",
            "    let $out = $s1;\n",
            "    (&mut out).append($s2);\n",
            "    $out;\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G8: Pass 1 failed on deep pattern-matching module"
        );
        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G8: f1685 failed on deep pattern-matching module"
        );
        // Input "ok" = [111, 107] -> matches [111_u8, ...$rest] with $rest = "k" -> "pt:k"
        let prog_in = dcs_from_ascii("ok");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        ensure!(
            out_auto == dcs_from_ascii("pt:k"),
            "Gate G8: unexpected deep pattern-matching output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on deep pattern-matching program"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g9_negative_corpus_fail_closed() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);

        // 1. Non-Strict header (@EM3Syntax(Flexible 3.0)) must fail Pass 1.
        let non_strict = concat!(
            "@EM3Syntax(Flexible 3.0)\n",
            "ns app/neg_flex;\n",
            "pub fn step(u8[] $x): u8[] { $x; }\n",
        );
        let r1 = run_dcs_routine(pass1_dc, &chars_from_ascii(non_strict))?;
        let t1: Vec<DcChar> = r1.to_dc_string()?.chars().collect();
        ensure!(
            t1.first().copied() != Some(DcChar::from_short(2243)),
            "Gate G9: Flexible 3.0 header was unexpectedly accepted"
        );

        // 2. Physical line > 79 columns must fail Strict 3.0 Pass 1.
        let over_79 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/neg_cols;\n",
            "pub fn step(u8[] $x): u8[] { immu u8[] $very_long_identifier_exceeding_seventy_nine_columns_here = $x; $x; }\n",
        );
        let r2 = run_dcs_routine(pass1_dc, &chars_from_ascii(over_79))?;
        let t2: Vec<DcChar> = r2.to_dc_string()?.chars().collect();
        ensure!(
            t2.first().copied() != Some(DcChar::from_short(2243)),
            "Gate G9: >79-column Strict 3.0 line was unexpectedly accepted"
        );

        // 3. Tier-2 panicking operator `+!` must fail Strict 3.0 Pass 1.
        let tier2_bang = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/neg_bang;\n",
            "pub fn step(i32 $x): i32 { $x +! 1_i32; }\n",
        );
        let r3 = run_dcs_routine(pass1_dc, &chars_from_ascii(tier2_bang))?;
        let t3: Vec<DcChar> = r3.to_dc_string()?.chars().collect();
        ensure!(
            t3.first().copied() != Some(DcChar::from_short(2243)),
            "Gate G9: Tier-2 `+!` operator was unexpectedly accepted"
        );

        Ok(())
    })
}

#[ctb_utilities::ctb_test]
fn test_g4_g5_g6_g10_indirect_ast_cow_errdefer_and_arith_oracle() -> Result<()> {
    let _serial_guard = GATE_TEST_LOCK
        .lock()
        .map_err(|e| anyhow::anyhow!("GATE_TEST_LOCK poisoned: {e}"))?;
    ctb_wasm_substitutes::ensure_registered();

    with_stager_host_bridge_forbidden_for_test(|| {
        let pass1_dc = DcChar::from_long(PASS1_COMPILE_DCS_ID);
        let f1685_dc = DcChar::from_format(1685);

        // Exercises:
        // - Recursive `indirect enum Expr` with multi-payload `Add(Expr, Expr)`
        //   constructed & recursively evaluated via deep `match` (G10)
        // - `r/<u8[], i32>` ordered map literal (G10)
        // - CoW value isolation on `u8[]` (`$b` unchanged after `(&mut a).push`) (G5)
        // - `errdefer` firing on error path and NOT firing on ok path (G6)
        // - Arithmetic error oracle: `1 / 2` err, `10 / 0` err, `0 ^ 0 == 1`,
        //   `2 ^ -1` err (G4)
        let prog_em3 = concat!(
            "@EM3Syntax(Strict 3.0)\n",
            "ns app/em3_g10_stress;\n",
            "indirect enum Expr {\n",
            "    Lit(int),\n",
            "    Add(Expr, Expr)\n",
            "}\n",
            "fn eval(Expr $e): int {\n",
            "    match ($e) {\n",
            "        case Expr::Lit($n) => $n;\n",
            "        case Expr::Add($l, $r) => eval($l) + eval($r);\n",
            "        else => 0;\n",
            "    };\n",
            "}\n",
            "fn exactFail(): int throws error {\n",
            "    immu int $q = 1 /? 2;\n",
            "    ok($q);\n",
            "}\n",
            "fn divZeroFail(): int throws error {\n",
            "    immu int $q = 10 /? 0;\n",
            "    ok($q);\n",
            "}\n",
            "fn negPowFail(): int throws error {\n",
            "    immu int $p = 2 ^? -1;\n",
            "    ok($p);\n",
            "}\n",
            "fn maybeFail(bool $bad, u8[] &mut log): u8[] throws error {\n",
            "    errdefer { (&mut log).push(69_u8); };\n",
            "    if ($bad) {\n",
            "        err(@1998@);\n",
            "    } else {\n",
            "        ok(b\"ok\");\n",
            "    };\n",
            "}\n",
            "pub fn step(u8[] $input): u8[] {\n",
            "    immu Expr $ast = Expr::Add(\n",
            "        Expr::Lit(20),\n",
            "        Expr::Lit(22)\n",
            "    );\n",
            "    immu int $ev = eval($ast);\n",
            "    immu r/<u8[], int> $mp = [b\"k\": 7];\n",
            "    let u8[] $a = b\"ab\";\n",
            "    immu u8[] $b = $a;\n",
            "    (&mut a).push(99_u8);\n",
            "    immu bool $cowOk = ($b == b\"ab\") && ($a == b\"abc\");\n",
            "    let u8[] $log = b\"\";\n",
            "    immu u8[] $r1 = try {\n",
            "        maybeFail(false, &mut log);\n",
            "    } catch (error $e) {\n",
            "        b\"x\";\n",
            "    };\n",
            "    immu u8[] $r2 = try {\n",
            "        maybeFail(true, &mut log);\n",
            "    } catch (error $e) {\n",
            "        b\"!\";\n",
            "    };\n",
            "    immu int $a1 = try { exactFail(); } catch (error $e) { 1; };\n",
            "    immu int $a2 = try { divZeroFail(); } catch (error $e) { 2; };\n",
            "    immu int $a3 = try { negPowFail(); } catch (error $e) { 3; };\n",
            "    immu int $p0 = try { 0 ^ 0; } catch (error $e) { 0; };\n",
            "    if (($ev == 42) && $cowOk && ($a1 == 1)\n",
            "            && ($a2 == 2) && ($a3 == 3)\n",
            "            && ($p0 == 1)) {\n",
            "        let $out = $r1;\n",
            "        (&mut out).append($r2);\n",
            "        (&mut out).append($log);\n",
            "        return $out;\n",
            "    };\n",
            "    b\"fail\";\n",
            "}\n",
        );

        let em3_toks = run_dcs_routine(pass1_dc, &chars_from_ascii(prog_em3))?;
        let raw_toks: Vec<DcChar> = em3_toks.to_dc_string()?.chars().collect();
        ensure!(
            raw_toks.first().copied() == Some(DcChar::from_short(2243)),
            "Gate G10: Pass 1 failed on indirect AST / CoW / errdefer / arith fixture"
        );
        let sr3_doc = run_dcs_routine(f1685_dc, &raw_toks)?;
        let sr3_toks: Vec<DcChar> = sr3_doc.to_dc_string()?.chars().collect();
        ensure!(
            sr3_toks.first().copied() == Some(DcChar::from_short(2221)),
            "Gate G10: f1685 failed on indirect AST / CoW / errdefer / arith fixture"
        );
        let prog_in = dcs_from_ascii("go");
        let out_auto = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::Auto,
        )?;
        let out_tiny = compile_and_run_lowered_stager_tokens(
            &sr3_toks,
            &prog_in,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        // r1="ok", r2="!", log="E" (errdefer fired ONLY on maybeFail(true), NOT on maybeFail(false)!)
        ensure!(
            out_auto == dcs_from_ascii("ok!E"),
            "Gate G10: unexpected stress fixture output: {out_auto:?}"
        );
        ensure!(
            out_auto == out_tiny,
            "Gate G10: Auto vs ForceTinyWasm diverged on stress fixture"
        );

        Ok(())
    })
}
