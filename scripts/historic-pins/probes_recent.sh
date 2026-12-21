#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# This file is part of Collective Toolbox, a database and document workspace and utilities.
# Copyright (C) 2026 Collective Toolbox Developers
# Contact: info@collectivetoolbox.com
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY
# WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
# A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along
# with this program.  If not, see <https://www.gnu.org/licenses/>.

# Recent historic-pin probe templates (be91a316e..72839d32b).
# Sourced by scripts/historic-pins/generate_replay_test_cases.

set -euo pipefail

cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/../.." || exit 1

write_probe_recent_case() {
    local short_sha="$1"
    local probe_rs="$2"
    case "$short_sha" in
        be91a316e)
            cat >> "$probe_rs" <<'RS_BE91A316E'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
use ctb_formats_dcdata::syntax::{DcRole, SyntaxRuleResolver, default_syntax_resolver};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, WasmStepOutcome, dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

fn compile_and_run_be91(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 1_500_000_000;
    limits.max_memory_pages = 2048;
    limits.max_step_output_bytes = 32 * 1024 * 1024;
    limits.max_session_output_bytes = 64 * 1024 * 1024;
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut dispatch = Vec::with_capacity(chars.len().saturating_add(10));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.push(DC_BEGIN_LITERAL);
    dispatch.push(DC_BEGIN_TYPE_DEF);
    dispatch.push(DC_TYPE_STRING);
    dispatch.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, res)
            || ch.fills_role_with(DcRole::EndLiteral, res)
        {
            dispatch.push(DC_ESCAPE);
        }
        dispatch.push(ch);
    }
    dispatch.push(DC_END_LITERAL);

    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let wasm_chars = evaluator
        .eval_stream_splice(&dispatch, res)?
        .context("Dc 2608 splice returned None on be91a316e")?;
    let mut wasm_str = DcString::new();
    for ch in wasm_chars {
        wasm_str.push(ch);
    }
    let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
        &wasm_str,
        &DcProjectionPolicy::strict(),
        res,
    )?;
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&wasm_doc, res)?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        input,
        Some(pin),
        limits,
    )?;
    match session.step()? {
        WasmStepOutcome::Complete(out) => Ok(out),
        other => bail!("Expected Complete on be91a316e, got {other:?}"),
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let sg = SeedGraphIndex::shared()?;
    let head_res = default_syntax_resolver();
    let head_pin = sg.system_block_most_recent_node_id().context("Missing HEAD pin")?;
    ensure!(head_pin == 8_589_984_203, "Unexpected be91a316e HEAD pin l{head_pin}");

    let sr3_src = r#"ns app/first_stager3_epoch.

brand u32/tagId.

struct jobSpec
    tagId/id.
    u32/bonus.

enum jobMode
    echo.
    u32/boost.

v/result/u32/evalJob jobSpec/spec jobMode/mode
    const u32/base unwrap field /spec id.
    const u32/sum add? /base field /spec bonus.
    match /mode
        case echo result/u32:ok /sum.
        case boost u32/k add /sum /k.
    ::.

pub v/l/u8/step l/u8/input
    const jobSpec/spec structNew jobSpec:
        bonus u32:2
        id wrap u32:35 tagId
    ::.
    const u32/score unwrapOr evalJob /spec jobMode:boost u32:5 u32:0.
    const s/joined implode ":" explode "," "left,right".
    if and eq /score u32:42 eq /joined "left:right"
        concat b"be91:" /input
        b"bad".
"#;
    let sr_tokens =
        ctb_formats_dcstring::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(sr3_src, sg)?;
    let mut s = DcString::new();
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(head_pin));
    for t in sr_tokens {
        s.push(t);
    }
    let sr_doc = DcMstring::from_dc_str(&s)?;
    let sr_in = DcMstring::from("nov15");
    let sr_out = compile_and_run_be91(&sr_doc, &sr_in, head_pin, head_res.as_ref())?;
    ensure!(sr_out.as_mstr() == "be91:nov15", "Unexpected be91a316e output");

    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p4_8589984203_head_first_stager3_kernel",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: Some("pin_8589984203_stager3_kernel"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "First end-to-end StageR 3 (f1681 -> f1680) WASM commit (2026-11-15, HEAD l8589984203).",
            doc_bytes: sr_doc.as_bytes(),
            input_bytes: sr_in.as_bytes(),
            output_bytes: Some(sr_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_BE91A316E
            ;;

        0fdebaf32)
            cat >> "$probe_rs" <<'RS_0FDEBAF32'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
    dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

const E1_8589979106_STAGE0_WASM_DOC: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ab7a2f4909e87f49088aff4908493f4908493f4908882f490848e73746570f490848ff49084b8f4908484f4908486f4908498f888a08390f4908487f49084b6f49088b5f888a08390f49084b7f4908b88f4908086f888a08387f4908282f4908087f4908aa8f4908086f888a08387f49081bff4908087f4908a89f49084bcf4908a8af49084bcf4908aa7f4908086f888a08387f49081bff4908087f4908b8cf4908a94f4908086f888a08387f4908280f4908087f4908aa7f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908280f4908087f4908bb2f4908aa8f4908086f888a08387f49081bff4908087f4908a93f4908086f888a08387f49081bff4908087f4908a92f4908a92f4908b88f4908086f888a08387f4908283f49081bff4908087f4908b88f4908086f888a08387f4908280f4908299f4908087f4908b81f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908287f4908087f4908b88f4908086f888a08387f4908283f49081bff4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f490828bf4908087f4908b88f4908086f888a08387f4908280f4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f49081bff4908087f4908485f4908883f49088b0f4909e88";
const E2_8589992884_TINY_SL3_DOC: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808e8eb4f490a290f49084bcf490a29bf4908886f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a7b2f490838b0200000000000000000000000000000003000000000000000000000000000000006f6b3af490a29af49084bcf490848e696e707574f490848ff490a29cf490a291";
const E2_8589992884_STD_SL3_DOC: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808e8eb4f490a290f49084bcf490a293f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487737464f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876279746573f4908485f4908880f49084b7f4908880f490a295f490848e6578706c6f6465f490848ff49084bcf490a295f490848e696d706c6f6465f490848ff49084bcf490a294f490a293f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487737464f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876d617468f4908485f4908880f49084b7f4908880f490a295f490848e63616e416464f490848ff49084bcf490a294f490a2a9f4908886f49084bcf490848e70616972546167f490848ff490a890f888a0838bf888a0838ff490a2aaf490a29bf4908886f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a2a5f490a2a5f490a296f490a9b0f49084b6f4908486f4908493f4908487f490a890f490a890f888a0838bf49084b8f888a09690f49084b7f490848e7061727473f490848ff490a2a7f4908086f888a08387f4908281f4908087f490a2a3f490848e6578706c6f6465f490848ff490838b0200000000000000000000000000000001000000000000000000000000000000002cf490a29af49084bcf490848e696e707574f490848ff490a2a4f49084b8f490a2a3f490848e63616e416464f490848ff4908086f888a0838ff4908289f4908087f4908086f888a0838ff4908293f4908087f490a2a4f490a2a8f490a690f490a7a4f490a7b3f490a29af49084bcf490848e7061727473f490848ff4908086f888a08387f4908280f4908087f490a696f490a697f490a296f490a9b1f490848e70616972546167f490848ff490848e7074f490848ff490a2abf490848e70616972546167f490848ff490a2a3f490848e696d706c6f6465f490848ff490838b0200000000000000000000000000000001000000000000000000000000000000003af490a7b3f490a29af49084bcf490848e7061727473f490848ff4908086f888a08387f49081bff4908087f490a2a4f4908086f888a0838ff4908280f4908087f490a2acf490a296f490a9b1f490848e70616972546167f490848ff490848e707432f490848ff490a7b4f490a29af49084bcf490848e7074f490848ff4908086f888a08387f4908280f4908087f4908086f888a0838ff4908281f4908087f490a690f490a7a8f490a7b3f490a29af49084bcf490848e707432f490848ff4908086f888a08387f4908280f4908087f4908086f888a0838ff4908281f4908087f490a696f490a697f490a7b2f490a7b3f490a29af49084bcf490848e707432f490848ff4908086f888a08387f49081bff4908087f490838b020000000000000000000000000000000300000000000000000000000000000000216f6bf490a2a6f490a2a6f490a29cf490a291";

fn compile_and_run_0fde(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
    pinned_res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 2_000_000_000;
    limits.max_memory_pages = 4096;
    limits.max_step_output_bytes = 32 * 1024 * 1024;
    limits.max_session_output_bytes = 64 * 1024 * 1024;

    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut dispatch = Vec::with_capacity(chars.len().saturating_add(10));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.push(DC_BEGIN_LITERAL);
    dispatch.push(DC_BEGIN_TYPE_DEF);
    dispatch.push(DC_TYPE_STRING);
    dispatch.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, head_res)
            || ch.fills_role_with(DcRole::EndLiteral, head_res)
        {
            dispatch.push(DC_ESCAPE);
        }
        dispatch.push(ch);
    }
    dispatch.push(DC_END_LITERAL);

    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let wasm_chars = evaluator
        .eval_stream_splice(&dispatch, head_res)?
        .context("Dc 2608 splice returned None on 0fdebaf32")?;
    let mut wasm_str = DcString::new();
    for ch in wasm_chars {
        wasm_str.push(ch);
    }
    let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
        &wasm_str,
        &DcProjectionPolicy::strict(),
        pinned_res,
    )?;
    // Before 72839d32b, strip leading `Dc 641 l<pin>` if `wasm_doc` carries one.
    let asm_doc = {
        let wc: Vec<DcChar> = wasm_doc.to_dc_string()?.chars().collect();
        if wc.first().copied() == Some(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID) {
            let mut stripped = DcString::new();
            for &ch in wc.get(2..).unwrap_or(&[]) {
                stripped.push(ch);
            }
            DcMstring::from_dc_str_with_policy_and_resolver(
                &stripped,
                &DcProjectionPolicy::strict(),
                pinned_res,
            )?
        } else {
            wasm_doc
        }
    };
    let quota = SharedWasmTaskQuota::new(limits);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&asm_doc, pinned_res)?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        input,
        Some(pin),
        limits,
    )?
    .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(&mut session, pinned_res, Some(quota))
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let strict = DcProjectionPolicy::strict();
    let empty_in = DcMstring::new();
    let head_res = default_syntax_resolver();

    // 1. Original vector 1: `e1_8589979106_stage0_wasm`.
    let pin1 = 8_589_979_106u128;
    let res1 = syntax_resolver_at_most_recent(pin1)?;
    let doc1 = DcMstring::from_bytes(decode_hex_bytes(E1_8589979106_STAGE0_WASM_DOC)?)?;
    let out1 = compile_and_run_0fde(&doc1, &empty_in, pin1, head_res.as_ref(), res1.as_ref())?;
    ensure!(out1.as_mstr() == "Z", "Expected 'Z' for e1_8589979106_stage0_wasm");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e1_8589979106_stage0_wasm",
            pin: pin1,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Stage 0 .WASM routine stamped with Dc 641 l8589979106 compiled and executed on 2026-11-20 (0fdebaf32).",
            doc_bytes: doc1.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out1.as_bytes()),
        },
    )?;

    // 2. Original vector 2: `e2_8589992884_pre_dc2608_tiny_stagel3`.
    let pin2 = 8_589_992_884u128;
    let res2 = syntax_resolver_at_most_recent(pin2)?;
    let doc2 = DcMstring::from_bytes(decode_hex_bytes(E2_8589992884_TINY_SL3_DOC)?)?;
    let in2 = DcMstring::from("hi");
    let out2 = compile_and_run_0fde(&doc2, &in2, pin2, head_res.as_ref(), res2.as_ref())?;
    ensure!(out2.as_mstr() == "ok:hi", "Expected 'ok:hi'");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e2_8589992884_pre_dc2608_tiny_stagel3",
            pin: pin2,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: Some("pin_8589992884_pre_dc2608_tiny_stagel3"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Pre-StageR-Dc-2608 tiny StageL 3 document at pin l8589992884 compiled and executed on 2026-11-20 (0fdebaf32).",
            doc_bytes: doc2.as_bytes(),
            input_bytes: in2.as_bytes(),
            output_bytes: Some(out2.as_bytes()),
        },
    )?;

    // 3. Original vector 3: `e2_8589992884_pre_dc2608_std_stagel3`.
    let doc3 = DcMstring::from_bytes(decode_hex_bytes(E2_8589992884_STD_SL3_DOC)?)?;
    let in3 = DcMstring::from("one,two,three");
    let out3 = compile_and_run_0fde(&doc3, &in3, pin2, head_res.as_ref(), res2.as_ref())?;
    ensure!(out3.as_mstr() == "one:two:three!ok", "Expected 'one:two:three!ok'");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e2_8589992884_pre_dc2608_std_stagel3",
            pin: pin2,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Pre-StageR-Dc-2608 StageL 3 document importing std/bytes and std/math at pin l8589992884 on 2026-11-20 (0fdebaf32).",
            doc_bytes: doc3.as_bytes(),
            input_bytes: in3.as_bytes(),
            output_bytes: Some(out3.as_bytes()),
        },
    )?;

    // 4. Cross-commit consistency check of 2026-11-04 lexical-scope pin example.
    let doc_p0 = build_p0_8589958851_lexical_scope_doc();
    let out_p0: DcMstring = doc_p0.decode(&strict)?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_lexical_scope_541_540",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_lexical_scope_541_540"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-11-20 (0fdebaf32) of 2026-11-04 Dc 541..542 lexical scope projection.",
            doc_bytes: doc_p0.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0.as_bytes()),
        },
    )?;

    // 5. Cross-commit consistency check of 2026-11-15 `be91a316e` StageR 3 pin example (`l8589984203`).
    let be91_case_dir = out_dir
        .parent()
        .context("Missing staged root")?
        .join("20261115_be91a316e")
        .join("p4_8589984203_head_first_stager3_kernel");
    if be91_case_dir.is_dir() {
        let be91_pin = 8_589_984_203u128;
        let be91_res = syntax_resolver_at_most_recent(be91_pin)?;
        let be91_doc = DcMstring::from_bytes(fs::read(be91_case_dir.join("document.dcmm"))?)?;
        let be91_in = DcMstring::from_bytes(fs::read(be91_case_dir.join("input.dcmm"))?)?;
        let be91_out = compile_and_run_0fde(
            &be91_doc,
            &be91_in,
            be91_pin,
            head_res.as_ref(),
            be91_res.as_ref(),
        )?;
        ensure!(be91_out.as_mstr() == "be91:nov15", "Cross-commit be91 mismatch on 0fdebaf32");
        write_case(
            &out_dir,
            commit_sha,
            commit_short,
            commit_date,
            &CaseSpec {
                name: "p4_8589984203_be91a316e_stager3_kernel",
                pin: be91_pin,
                evaluation_mode: "dc_2608_wasm",
                shared_case_id: Some("pin_8589984203_stager3_kernel"),
                path2_in_graph_narrowing: true,
                binary_output_payload_hex: None,
                expected_error_substring: None,
                verify_compiled_input_hex: None,
                verify_compiled_output_hex: None,
                description: "Cross-commit verification on 2026-11-20 (0fdebaf32) of 2026-11-15 l8589984203 StageR 3 example.",
                doc_bytes: be91_doc.as_bytes(),
                input_bytes: be91_in.as_bytes(),
                output_bytes: Some(be91_out.as_bytes()),
            },
        )?;
    }

    Ok(())
}
RS_0FDEBAF32
            ;;

        8853f856e)
            cat >> "$probe_rs" <<'RS_8853F856E'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
    dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

fn try_compile_at_pin(
    doc: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 2_000_000_000;
    limits.max_memory_pages = 4096;
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut dispatch = Vec::with_capacity(chars.len().saturating_add(10));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.push(DC_BEGIN_LITERAL);
    dispatch.push(DC_BEGIN_TYPE_DEF);
    dispatch.push(DC_TYPE_STRING);
    dispatch.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, head_res)
            || ch.fills_role_with(DcRole::EndLiteral, head_res)
        {
            dispatch.push(DC_ESCAPE);
        }
        dispatch.push(ch);
    }
    dispatch.push(DC_END_LITERAL);
    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    evaluator
        .eval_stream_splice(&dispatch, head_res)?
        .context("Dc 2608 splice returned None")
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let sg = SeedGraphIndex::shared()?;
    let head_res = default_syntax_resolver();
    let head_pin = sg.system_block_most_recent_node_id().context("Missing HEAD pin")?;
    ensure!(head_pin == 8_589_995_915, "Unexpected 8853f856e HEAD pin l{head_pin}");

    // 1. Authentic broken-pin verification at `l8589995915` (`0c62a50a4`..`8853f856e`).
    let tokens = ctb_formats_dcstring::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(
        "v/l/u8/step l/u8/input\n    concat b\"wip:\" /input.\n",
        sg,
    )?;
    let mut s = DcString::new();
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(head_pin));
    for t in tokens {
        s.push(t);
    }
    let broken_doc = DcMstring::from_dc_str(&s)?;
    let broken_in = DcMstring::from("check");
    let Err(err) = try_compile_at_pin(&broken_doc, head_pin, head_res.as_ref()) else {
        bail!("Expected 8853f856e HEAD pin l8589995915 to fail Dc 2608 authentically");
    };
    let err_msg = format!("{err:#}");
    ensure!(
        err_msg.contains("Expected Dc 261"),
        "Unexpected error on 8853f856e l8589995915: {err_msg}"
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e3_8589995915_authentic_broken_dc260",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: Some("Executing compiled StageL converter f1681"),
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Authentic negative replay for commits 0c62a50a4..8853f856e (2026-11-21, pin l8589995915), where unclosed dc:260 interning genuinely broke Dc 2608 (historic 8853f856e error: 'Expected Dc 261'; HEAD in-graph f1681 WASM trap: 'Executing compiled StageL converter f1681') until superseded in fe9d129bf.",
            doc_bytes: broken_doc.as_bytes(),
            input_bytes: broken_in.as_bytes(),
            output_bytes: None,
        },
    )?;

    // 2. Verify earlier Stage 0 pin `l8589979364` (`d0b04de19`) still replayed identically on `8853f856e`.
    let d0b0_case = out_dir
        .parent()
        .context("Missing staged root")?
        .join("20261114_d0b04de19")
        .join("p3_8589979364_head_stage0_stagel3_greeting");
    if d0b0_case.is_dir() {
        let p = 8_589_979_364u128;
        let pres = syntax_resolver_at_most_recent(p)?;
        let pdoc = DcMstring::from_bytes(fs::read(d0b0_case.join("document.dcmm"))?)?;
        let pinp = DcMstring::from_bytes(fs::read(d0b0_case.join("input.dcmm"))?)?;
        let wasm_chars = try_compile_at_pin(&pdoc, p, head_res.as_ref())?;
        let mut ws = DcString::new();
        for ch in wasm_chars {
            ws.push(ch);
        }
        let wdoc = DcMstring::from_dc_str_with_policy_and_resolver(
            &ws,
            &DcProjectionPolicy::strict(),
            pres.as_ref(),
        )?;
        let limits = DcWasmResourceLimits::default();
        let quota = SharedWasmTaskQuota::new(limits);
        let wbytes = dcmstring_to_wasm_with_resolver(&wdoc, pres.as_ref())?;
        let mut sess =
            DcWasmSession::from_wasm_bytes_with_limits(&wbytes, &pinp, Some(p), limits)?
                .with_shared_task_quota(quota.clone())?;
        let pout = run_wasm_session_pure_with_graph_capabilities(
            &mut sess,
            pres.as_ref(),
            Some(quota),
        )?;
        ensure!(pout.as_mstr() == "d0b0:nov14", "Expected d0b0:nov14 on 8853f856e");
        write_case(
            &out_dir,
            commit_sha,
            commit_short,
            commit_date,
            &CaseSpec {
                name: "p3_8589979364_stage0_stagel3_greeting",
                pin: p,
                evaluation_mode: "dc_2608_wasm",
                shared_case_id: Some("pin_8589979364_stagel3_greeting"),
                path2_in_graph_narrowing: true,
                binary_output_payload_hex: None,
                expected_error_substring: None,
                verify_compiled_input_hex: None,
                verify_compiled_output_hex: None,
                description: "Cross-commit verification on 8853f856e that earlier Stage 0 pin l8589979364 remained intact while HEAD l8589995915 was broken.",
                doc_bytes: pdoc.as_bytes(),
                input_bytes: pinp.as_bytes(),
                output_bytes: Some(pout.as_bytes()),
            },
        )?;
    }

    Ok(())
}
RS_8853F856E
            ;;

        fe9d129bf)
            cat >> "$probe_rs" <<'RS_FE9D129BF'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
    dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

const E2_8589992884_TINY_SL3_DOC: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808e8eb4f490a290f49084bcf490a29bf4908886f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a7b2f490838b0200000000000000000000000000000003000000000000000000000000000000006f6b3af490a29af49084bcf490848e696e707574f490848ff490a29cf490a291";

fn compile_and_run_fe9d(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
    pinned_res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 3_000_000_000;
    limits.max_memory_pages = 8192;
    limits.max_step_output_bytes = 32 * 1024 * 1024;
    limits.max_session_output_bytes = 64 * 1024 * 1024;
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut dispatch = Vec::with_capacity(chars.len().saturating_add(10));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.push(DC_BEGIN_LITERAL);
    dispatch.push(DC_BEGIN_TYPE_DEF);
    dispatch.push(DC_TYPE_STRING);
    dispatch.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, head_res)
            || ch.fills_role_with(DcRole::EndLiteral, head_res)
        {
            dispatch.push(DC_ESCAPE);
        }
        dispatch.push(ch);
    }
    dispatch.push(DC_END_LITERAL);
    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let wasm_chars = evaluator
        .eval_stream_splice(&dispatch, head_res)?
        .context("Dc 2608 splice returned None on fe9d129bf")?;
    let mut ws = DcString::new();
    for ch in wasm_chars {
        ws.push(ch);
    }
    let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
        &ws,
        &DcProjectionPolicy::strict(),
        pinned_res,
    )?;
    let asm_doc = {
        let wc: Vec<DcChar> = wasm_doc.to_dc_string()?.chars().collect();
        if wc.first().copied() == Some(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID) {
            let mut stripped = DcString::new();
            for &ch in wc.get(2..).unwrap_or(&[]) {
                stripped.push(ch);
            }
            DcMstring::from_dc_str_with_policy_and_resolver(
                &stripped,
                &DcProjectionPolicy::strict(),
                pinned_res,
            )?
        } else {
            wasm_doc
        }
    };
    let quota = SharedWasmTaskQuota::new(limits);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&asm_doc, pinned_res)?;
    let mut session =
        DcWasmSession::from_wasm_bytes_with_limits(&wasm_bytes, input, Some(pin), limits)?
            .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(&mut session, pinned_res, Some(quota))
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let sg = SeedGraphIndex::shared()?;
    let head_res = default_syntax_resolver();
    let head_pin = sg.system_block_most_recent_node_id().context("Missing HEAD pin")?;
    ensure!(head_pin == 8_589_997_484, "Unexpected fe9d129bf HEAD pin l{head_pin}");

    // 1. Repaired interning commit (`fe9d129bf`, `HEAD = l8589997484`) immediately after `8853f856e`.
    let tokens = ctb_formats_dcstring::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(
        "v/l/u8/step l/u8/input\n    concat b\"fe9d-repaired:\" /input.\n",
        sg,
    )?;
    let mut s = DcString::new();
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(head_pin));
    for t in tokens {
        s.push(t);
    }
    let doc1 = DcMstring::from_dc_str(&s)?;
    let in1 = DcMstring::from("ok");
    let out1 = compile_and_run_fe9d(&doc1, &in1, head_pin, head_res.as_ref(), head_res.as_ref())?;
    ensure!(out1.as_mstr() == "fe9d-repaired:ok", "Unexpected fe9d129bf output");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e3_8589997484_head_repaired_dc2608_stagel3",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Commit fe9d129bf (2026-11-21, HEAD l8589997484, immediately after 8853f856e): repaired interning restores Dc 2608 compilation.",
            doc_bytes: doc1.as_bytes(),
            input_bytes: in1.as_bytes(),
            output_bytes: Some(out1.as_bytes()),
        },
    )?;

    // 2. Cross-commit consistency check of `e2_8589992884_pre_dc2608_tiny_stagel3`.
    let pin2 = 8_589_992_884u128;
    let res2 = syntax_resolver_at_most_recent(pin2)?;
    let doc2 = DcMstring::from_bytes(decode_hex_bytes(E2_8589992884_TINY_SL3_DOC)?)?;
    let in2 = DcMstring::from("hi");
    let out2 = compile_and_run_fe9d(&doc2, &in2, pin2, head_res.as_ref(), res2.as_ref())?;
    ensure!(out2.as_mstr() == "ok:hi", "Expected ok:hi on fe9d129bf");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "e2_8589992884_pre_dc2608_tiny_stagel3",
            pin: pin2,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: Some("pin_8589992884_pre_dc2608_tiny_stagel3"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on fe9d129bf of l8589992884 pre-Dc-2608 StageL 3 pin example.",
            doc_bytes: doc2.as_bytes(),
            input_bytes: in2.as_bytes(),
            output_bytes: Some(out2.as_bytes()),
        },
    )?;

    Ok(())
}
RS_FE9D129BF
            ;;

        72839d32b)
            cat >> "$probe_rs" <<'RS_72839D32B'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
    dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

fn compile_and_run_7283(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
    pinned_res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 4_000_000_000;
    limits.max_memory_pages = 8192;
    limits.max_step_output_bytes = 32 * 1024 * 1024;
    limits.max_session_output_bytes = 64 * 1024 * 1024;
    limits.max_capability_payload_bytes = 32 * 1024 * 1024;

    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let mut dispatch = Vec::with_capacity(chars.len().saturating_add(10));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.push(DC_BEGIN_LITERAL);
    dispatch.push(DC_BEGIN_TYPE_DEF);
    dispatch.push(DC_TYPE_STRING);
    dispatch.push(DC_END_TYPE_DEF);
    for ch in chars {
        if ch.fills_role_with(DcRole::Escape, head_res)
            || ch.fills_role_with(DcRole::EndLiteral, head_res)
            || ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, head_res)
        {
            dispatch.push(DC_ESCAPE);
        }
        dispatch.push(ch);
    }
    dispatch.push(DC_END_LITERAL);

    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let wasm_chars = evaluator
        .eval_stream_splice(&dispatch, head_res)?
        .context("Dc 2608 splice returned None on 72839d32b")?;
    let mut ws = DcString::new();
    for ch in wasm_chars {
        ws.push(ch);
    }
    let asm_res = if pinned_res.resolve_named_type("wasm_routine").is_some() {
        pinned_res
    } else {
        head_res
    };
    let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
        &ws,
        &DcProjectionPolicy::strict(),
        asm_res,
    )?;
    let quota = SharedWasmTaskQuota::new(limits);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&wasm_doc, asm_res)?;
    let mut session =
        DcWasmSession::from_wasm_bytes_with_limits(&wasm_bytes, input, Some(pin), limits)?
            .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(&mut session, pinned_res, Some(quota))
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let sg = SeedGraphIndex::shared()?;
    let head_res = default_syntax_resolver();
    let head_pin = sg.system_block_most_recent_node_id().context("Missing HEAD pin")?;
    ensure!(head_pin == 8_590_004_780, "Unexpected 72839d32b HEAD pin l{head_pin}");

    // Reproduce and confirm all 11 original 72839d32b replay vectors.
    let original_vectors: [(&str, u128, bool, &str, &str, &str, &str); 11] = [
        (
            "e0_8589958834_declarative_lang_say_256",
            8_589_958_834,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe88808085bab2f49083abf4908480f4908482f4908484f4908486f4908488f4908487f49080b9f490819af4908093f4908485f4908483f49083bf4f4b0af49083ac",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff49080b9f490819af49080930a4f4b0a",
            "Declarative Dc 235..236 document with pre-Unicode short-Dc Dc 256 lang.say and Dc 255 escape at pin l8589958834.",
        ),
        (
            "e1_8589979106_declarative_containers_escape",
            8_589_979_106,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ab7a2f49083ab486920f49083bff49083ac21f49083ac",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f486920f49083ac21",
            "Declarative Dc 235..236 container with Dc 255-escaped Dc 236 closer at pin l8589979106.",
        ),
        (
            "e1_8589979106_lang_say_256",
            8_589_979_106,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ab7a2f4908480f4908482f4908484f4908486f4908488f49084877361793a3739313036f4908485f4908483",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7361793a37393130360a",
            "Declarative Dc 256 lang.say invocation at Stage 0 pin l8589979106.",
        ),
        (
            "e2_8589992884_pre_dc2608_declarative_say_256",
            8_589_992_884,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808e8eb47072653af4908480f4908482f4908484f4908486f4908488f490848732383834f4908485f4908483",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7072653a323838340a",
            "Mixed text + Dc 256 lang.say document at pre-StageR-Dc-2608 pin l8589992884.",
        ),
        (
            "e3_8589993361_first_stager_dc2608_wasm",
            8_589_993_361,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808e9691f4909e87f49088aff4908493f4908493f4908882f490848e646174615f30f490848ff49084b8f490838b02000000000000000000000000000000010000000000000000000000000000000046f4908883f4908882f490848e73746570f490848ff49084b8f4908484f4908486f4908498f888a08390f4908487f4908b88f4908086f888a08387f4908287f4908087f4908b88f4908086f888a08387f490829ff4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f490828bf4908087f4908b88f4908086f888a08387f4908280f4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f49081bff4908087f4908485f4908883f49088b0f4909e88",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f46",
            "Earliest graph-resident StageR Dc 2608 snapshot (pin l8589993361) compiling a Dc 1927..1928 WASM routine.",
        ),
        (
            "e3_8589994087_0fdebaf32_head_stagel3",
            8_589_994_087,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ea1a7f490a290f49084bcf490a29bf4908886f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a7b2f490838b0200000000000000000000000000000004000000000000000000000000000000007372313af490a29af49084bcf490848e696e707574f490848ff490a29cf490a291",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f776f726c64",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7372313a776f726c64",
            "StageL 3 module compiled through first full StageR Dc 2608 at pin l8589994087.",
        ),
        (
            "e3_8589994087_0fdebaf32_head_std_stagel3",
            8_589_994_087,
            false,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ea1a7f490a290f49084bcf490a293f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487737464f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876279746573f4908485f4908880f49084b7f4908880f490a295f490848e6578706c6f6465f490848ff49084bcf490a295f490848e696d706c6f6465f490848ff49084bcf490a294f490a293f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487737464f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876d617468f4908485f4908880f49084b7f4908880f490a295f490848e63616e416464f490848ff49084bcf490a294f490a2a9f4908886f49084bcf490848e70616972546167f490848ff490a890f888a0838bf888a0838ff490a2aaf490a29bf4908886f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a2a5f490a2a5f490a296f490a9b0f49084b6f4908486f4908493f4908487f490a890f490a890f888a0838bf49084b8f888a09690f49084b7f490848e7061727473f490848ff490a2a7f4908086f888a08387f4908281f4908087f490a2a3f490848e6578706c6f6465f490848ff490838b0200000000000000000000000000000001000000000000000000000000000000002cf490a29af49084bcf490848e696e707574f490848ff490a2a4f49084b8f490a2a3f490848e63616e416464f490848ff4908086f888a0838ff4908289f4908087f4908086f888a0838ff4908293f4908087f490a2a4f490a2a8f490a690f490a7a4f490a7b3f490a29af49084bcf490848e7061727473f490848ff4908086f888a08387f4908280f4908087f490a696f490a697f490a296f490a9b1f490848e70616972546167f490848ff490848e7074f490848ff490a2abf490848e70616972546167f490848ff490a2a3f490848e696d706c6f6465f490848ff490838b0200000000000000000000000000000001000000000000000000000000000000003af490a7b3f490a29af49084bcf490848e7061727473f490848ff4908086f888a08387f49081bff4908087f490a2a4f4908086f888a0838ff4908280f4908087f490a2acf490a296f490a9b1f490848e70616972546167f490848ff490848e707432f490848ff490a7b4f490a29af49084bcf490848e7074f490848ff4908086f888a08387f4908280f4908087f4908086f888a0838ff4908281f4908087f490a690f490a7a8f490a7b3f490a29af49084bcf490848e707432f490848ff4908086f888a08387f4908280f4908087f4908086f888a0838ff4908281f4908087f490a696f490a697f490a7b2f490a7b3f490a29af49084bcf490848e707432f490848ff4908086f888a08387f49081bff4908087f490838b020000000000000000000000000000000300000000000000000000000000000000216f6bf490a2a6f490a2a6f490a29cf490a291",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f612c622c63",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f613a623a63216f6b",
            "StageL 3 module with std/bytes and std/math dependencies compiled at pin l8589994087.",
        ),
        (
            "e3_8589994087_0fdebaf32_head_stager3_2203",
            8_589_994_087,
            false,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808ea1a7f490a2adf490a292f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487617070f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876b65726e656c5f737461676572f4908485f4908880f49084b7f4908880f490a2aff4908886f4908886f49084bcf888a0838ff490848e7461674964f490848ff490a2b0f4908886f49084bcf490848e6a6f6253706563f490848ff490a2b2f490a9b7f490848e7461674964f490848ff490848e6964f490848ff490a2b2f888a08390f490848e6f6666736574f490848ff490a2b1f490a2b6f4908886f49084bcf490848e6a6f624d6f6465f490848ff490a2b8f49084bcf490848e6563686ff490848ff490a2b8f888a08390f490848e626f6f7374f490848ff490a2b7f490a29bf4908886f49084bcf490a9b3f888a08390f490848e6576616c4a6f62f490848ff490a29df490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a29df490a9b7f490848e6a6f624d6f6465f490848ff490848e6d6f6465f490848ff490a2a5f490a297f49084bcf888a08390f490848e62617365f490848ff490a69bf490a882f490a7b8f490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6964f490848ff888a08390f490a297f49084bcf888a08390f490848e73756df490848ff490a69bf490a7b9f490a29af49084bcf490848e62617365f490848ff490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6f6666736574f490848ff490a698f490a29af49084bcf490848e6d6f6465f490848ff490a69af490848e6563686ff490848ff49084bcf49084bcf490a2bcf888a08390f490a29af49084bcf490848e73756df490848ff490a69af490848e626f6f7374f490848ff888a08390f490848e6bf490848ff490a7b9f490a29af49084bcf490848e73756df490848ff490a29af49084bcf490848e6bf490848ff49084bcf490a699f490a2a6f490a29cf490a29bf4908885f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a2a5f490a297f49084bcf490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a2b3f490848e6a6f6253706563f490848ff490a2b5f490848e6f6666736574f490848ff4908086f888a08390f490808bf4908282f4908087f490a2b5f490848e6964f490848ff490a7b7f4908086f888a0838ff49082a7f4908087f490a9b7f490848e7461674964f490848ff490a2b4f490a297f49084bcf888a08390f490848e73636f7265f490848ff490a88af490a2a3f490848e6576616c4a6f62f490848ff490a29af49084bcf490848e73706563f490848ff490a2b9f490848e6a6f624d6f6465f490848ff490848e626f6f7374f490848ff4908086f888a08390f4908284f4908087f490a2a4f4908086f888a08390f49081bff4908087f490a297f49084bcf888a087a4f490848e6a6f696e6564f490848ff490a8b7f4908484f4908486f4908488f49084873af4908485f490a8b6f4908484f4908486f4908488f49084872cf4908485f4908484f4908486f4908488f49084876c6566742c7269676874f4908485f490a690f490a7a5f490a7a7f490a29af49084bcf490848e73636f7265f490848ff4908086f888a08390f49082a9f4908087f490a7a7f490a29af49084bcf490848e6a6f696e6564f490848ff4908484f4908486f4908488f49084876c6566743a7269676874f4908485f490a7b2f490838b0200000000000000000000000000000004000000000000000000000000000000007372333af490a29af49084bcf490848e696e707574f490848ff490838b020000000000000000000000000000000300000000000000000000000000000000626164f490a2a6f490a29cf490a2ae",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f702c71",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7372333a702c71",
            "StageR 3 module compiled against Dc 2203 graph routines at pin l8589994087.",
        ),
        (
            "e4_8589998125_end_of_92792_chunk_stager3_2203",
            8_589_998_125,
            false,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880808fa0adf490a2adf490a292f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487617070f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876b65726e656c5f737461676572f4908485f4908880f49084b7f4908880f490a2aff4908886f4908886f49084bcf888a0838ff490848e7461674964f490848ff490a2b0f4908886f49084bcf490848e6a6f6253706563f490848ff490a2b2f490a9b7f490848e7461674964f490848ff490848e6964f490848ff490a2b2f888a08390f490848e6f6666736574f490848ff490a2b1f490a2b6f4908886f49084bcf490848e6a6f624d6f6465f490848ff490a2b8f49084bcf490848e6563686ff490848ff490a2b8f888a08390f490848e626f6f7374f490848ff490a2b7f490a29bf4908886f49084bcf490a9b3f888a08390f490848e6576616c4a6f62f490848ff490a29df490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a29df490a9b7f490848e6a6f624d6f6465f490848ff490848e6d6f6465f490848ff490a2a5f490a297f49084bcf888a08390f490848e62617365f490848ff490a69bf490a882f490a7b8f490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6964f490848ff888a08390f490a297f49084bcf888a08390f490848e73756df490848ff490a69bf490a7b9f490a29af49084bcf490848e62617365f490848ff490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6f6666736574f490848ff490a698f490a29af49084bcf490848e6d6f6465f490848ff490a69af490848e6563686ff490848ff49084bcf49084bcf490a2bcf888a08390f490a29af49084bcf490848e73756df490848ff490a69af490848e626f6f7374f490848ff888a08390f490848e6bf490848ff490a7b9f490a29af49084bcf490848e73756df490848ff490a29af49084bcf490848e6bf490848ff49084bcf490a699f490a2a6f490a29cf490a29bf4908885f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a2a5f490a297f49084bcf490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a2b3f490848e6a6f6253706563f490848ff490a2b5f490848e6f6666736574f490848ff4908086f888a08390f490808bf4908282f4908087f490a2b5f490848e6964f490848ff490a7b7f4908086f888a0838ff49082a7f4908087f490a9b7f490848e7461674964f490848ff490a2b4f490a297f49084bcf888a08390f490848e73636f7265f490848ff490a88af490a2a3f490848e6576616c4a6f62f490848ff490a29af49084bcf490848e73706563f490848ff490a2b9f490848e6a6f624d6f6465f490848ff490848e626f6f7374f490848ff4908086f888a08390f4908284f4908087f490a2a4f4908086f888a08390f49081bff4908087f490a297f49084bcf888a087a4f490848e6a6f696e6564f490848ff490a8b7f4908484f4908486f4908488f49084873af4908485f490a8b6f4908484f4908486f4908488f49084872cf4908485f4908484f4908486f4908488f49084876c6566742c7269676874f4908485f490a690f490a7a5f490a7a7f490a29af49084bcf490848e73636f7265f490848ff4908086f888a08390f49082a9f4908087f490a7a7f490a29af49084bcf490848e6a6f696e6564f490848ff4908484f4908486f4908488f49084876c6566743a7269676874f4908485f490a7b2f490838b0200000000000000000000000000000004000000000000000000000000000000007372333af490a29af49084bcf490848e696e707574f490848ff490838b020000000000000000000000000000000300000000000000000000000000000000626164f490a2a6f490a29cf490a2ae",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f6d2c6e",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7372333a6d2c6e",
            "StageR 3 module compiled at end of 85899_92792.ctbnodes chunk (pin l8589998125).",
        ),
        (
            "e4_72839d32b_head_stager3_2240",
            8_590_004_780,
            false,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880809188acf490a2adf490a292f49087bff888a083a5f49084b6f4908884f888a083a4f4908881f49087bff888a083a4f4908484f4908486f4908488f4908487617070f4908485f4908880f4908881f49087bff888a083a4f4908484f4908486f4908488f49084876b65726e656c5f737461676572f4908485f4908880f49084b7f4908880f490a2aff4908886f4908886f49084bcf888a0838ff490848e7461674964f490848ff490a2b0f4908886f49084bcf490848e6a6f6253706563f490848ff490a2b2f490a9b7f490848e7461674964f490848ff490848e6964f490848ff490a2b2f888a08390f490848e6f6666736574f490848ff490a2b1f490a2b6f4908886f49084bcf490848e6a6f624d6f6465f490848ff490a2b8f49084bcf490848e6563686ff490848ff490a2b8f888a08390f490848e626f6f7374f490848ff490a2b7f490a29bf4908886f49084bcf490a9b3f888a08390f490848e6576616c4a6f62f490848ff490a29df490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a29df490a9b7f490848e6a6f624d6f6465f490848ff490848e6d6f6465f490848ff490a2a5f490a297f49084bcf888a08390f490848e62617365f490848ff490a69bf490a882f490a7b8f490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6964f490848ff888a08390f490a297f49084bcf888a08390f490848e73756df490848ff490a69bf490a7b9f490a29af49084bcf490848e62617365f490848ff490a7b5f490a29af49084bcf490848e73706563f490848ff490848e6f6666736574f490848ff490a698f490a29af49084bcf490848e6d6f6465f490848ff490a69af490848e6563686ff490848ff49084bcf49084bcf490a2bcf888a08390f490a29af49084bcf490848e73756df490848ff490a69af490848e626f6f7374f490848ff888a08390f490848e6bf490848ff490a7b9f490a29af49084bcf490848e73756df490848ff490a29af49084bcf490848e6bf490848ff49084bcf490a699f490a2a6f490a29cf490a29bf4908885f49084bcf490a890f888a0838bf490848e73746570f490848ff490a29df490a890f888a0838bf490848e696e707574f490848ff490a2a5f490a297f49084bcf490a9b1f490848e6a6f6253706563f490848ff490848e73706563f490848ff490a2b3f490848e6a6f6253706563f490848ff490a2b5f490848e6f6666736574f490848ff4908086f888a08390f490808bf4908282f4908087f490a2b5f490848e6964f490848ff490a7b7f4908086f888a0838ff49082a7f4908087f490a9b7f490848e7461674964f490848ff490a2b4f490a297f49084bcf888a08390f490848e73636f7265f490848ff490a88af490a2a3f490848e6576616c4a6f62f490848ff490a29af49084bcf490848e73706563f490848ff490a2b9f490848e6a6f624d6f6465f490848ff490848e626f6f7374f490848ff4908086f888a08390f4908284f4908087f490a2a4f4908086f888a08390f49081bff4908087f490a297f49084bcf888a087a4f490848e6a6f696e6564f490848ff490a8b7f4908484f4908486f4908488f49084873af4908485f490a8b6f4908484f4908486f4908488f49084872cf4908485f4908484f4908486f4908488f49084876c6566742c7269676874f4908485f490a690f490a7a5f490a7a7f490a29af49084bcf490848e73636f7265f490848ff4908086f888a08390f49082a9f4908087f490a7a7f490a29af49084bcf490848e6a6f696e6564f490848ff4908484f4908486f4908488f49084876c6566743a7269676874f4908485f490a7b2f490838b0200000000000000000000000000000004000000000000000000000000000000007372333af490a29af49084bcf490848e696e707574f490848ff490838b020000000000000000000000000000000300000000000000000000000000000000626164f490a2a6f490a29cf490a2ae",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f752c762c77",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f7372333a752c762c77",
            "StageR 3 module compiled against Dc 2240..2241 graph routine definitions at 72839d32b HEAD pin l8590004780.",
        ),
        (
            "e4_72839d32b_head_declarative_say_256",
            8_590_004_780,
            true,
            "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4908a81fe8880809188acf4908480f4908482f4908484f4908486f4908488f490848768656164373238f4908485f4908483",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f",
            "44634d4d00b0327a84b745492cb39d77c2827e3a6f686561643732380a",
            "Declarative Dc 256 lang.say compiled via StageR Dc 2608 at 72839d32b HEAD pin l8590004780.",
        ),
    ];

    for (name, pin, path2, doc_hex, in_hex, want_out_hex, desc) in original_vectors {
        let pres = syntax_resolver_at_most_recent(pin)?;
        let doc = DcMstring::from_bytes(decode_hex_bytes(doc_hex)?)?;
        let inp = DcMstring::from_bytes(decode_hex_bytes(in_hex)?)?;
        let want_out = decode_hex_bytes(want_out_hex)?;
        let actual_out = compile_and_run_7283(&doc, &inp, pin, head_res.as_ref(), pres.as_ref())?;
        ensure!(
            actual_out.as_bytes() == want_out.as_slice(),
            "72839d32b live confirmation mismatch on {name}: expected {want_out_hex}, got {}",
            encode_hex_bytes(actual_out.as_bytes()),
        );
        write_case(
            &out_dir,
            commit_sha,
            commit_short,
            commit_date,
            &CaseSpec {
                name,
                pin,
                evaluation_mode: "dc_2608_wasm",
                shared_case_id: None,
                path2_in_graph_narrowing: path2,
                binary_output_payload_hex: None,
                expected_error_substring: None,
                verify_compiled_input_hex: None,
                verify_compiled_output_hex: None,
                description: desc,
                doc_bytes: doc.as_bytes(),
                input_bytes: inp.as_bytes(),
                output_bytes: Some(actual_out.as_bytes()),
            },
        )?;
    }

    // 12. Cross-commit consistency check of 2026-11-14 multi-argument binary StageL 3 (`l8589979364`).
    let d0b0_bin_dir = out_dir
        .parent()
        .context("Missing staged root")?
        .join("20261114_d0b04de19")
        .join("p3_8589979364_head_stagel3_multi_arg_binary");
    if d0b0_bin_dir.is_dir() {
        let bin_pin = 8_589_979_364u128;
        let bin_res = syntax_resolver_at_most_recent(bin_pin)?;
        let bin_doc = DcMstring::from_bytes(fs::read(d0b0_bin_dir.join("document.dcmm"))?)?;
        let bin_in = DcMstring::from_bytes(fs::read(d0b0_bin_dir.join("input.dcmm"))?)?;
        let want_bin_out = fs::read(d0b0_bin_dir.join("output.dcmm"))?;
        let actual_bin_out = compile_and_run_7283(
            &bin_doc,
            &bin_in,
            bin_pin,
            head_res.as_ref(),
            bin_res.as_ref(),
        )?;
        ensure!(
            actual_bin_out.as_bytes() == want_bin_out.as_slice(),
            "Cross-commit binary StageL 3 mismatch on 72839d32b"
        );
        write_case(
            &out_dir,
            commit_sha,
            commit_short,
            commit_date,
            &CaseSpec {
                name: "p3_8589979364_stagel3_multi_arg_binary",
                pin: bin_pin,
                evaluation_mode: "dc_2608_wasm",
                shared_case_id: Some("pin_8589979364_stagel3_multi_arg_binary"),
                path2_in_graph_narrowing: true,
                binary_output_payload_hex: Some("24bfd22daa7f01fe803c"),
                expected_error_substring: None,
                verify_compiled_input_hex: None,
                verify_compiled_output_hex: None,
                description: "Cross-commit verification on 2026-11-23 (72839d32b) of 2026-11-14 l8589979364 multi-argument binary StageL 3 function.",
                doc_bytes: bin_doc.as_bytes(),
                input_bytes: bin_in.as_bytes(),
                output_bytes: Some(actual_bin_out.as_bytes()),
            },
        )?;
    }

    Ok(())
}
RS_72839D32B
            ;;
        00f5aee81)
            cat >> "$probe_rs" <<'RS_00F5AEE81'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, default_syntax_resolver, syntax_resolver_at_most_recent,
};
use ctb_formats_dcdata::SeedGraphIndex;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, SharedWasmTaskQuota,
    dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::converters::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcExpressionEvaluator, DcMixedChunk, DcMstr, DcMstring,
    DcProjectionPolicy, DcString, SharedQuotaDcExpressionEvaluator,
};

fn quote_doc_v2(doc: &DcMstr, resolver: &dyn SyntaxRuleResolver) -> Result<Vec<DcChar>> {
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

fn compile_and_run_v2(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    head_res: &dyn SyntaxRuleResolver,
    pinned_res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);
    let quoted = quote_doc_v2(doc, head_res)?;
    let mut dispatch = Vec::with_capacity(quoted.len().saturating_add(4));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.extend(quoted);
    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let chars = evaluator
        .eval_stream_splice(&dispatch, head_res)?
        .context("Dc 2608 splice returned None")?;
    let mut s = DcString::new();
    for ch in chars {
        s.push(ch);
    }
    let asm_res = if pinned_res.resolve_named_type("wasm_routine").is_some() {
        pinned_res
    } else {
        head_res
    };
    let wasm_doc =
        DcMstring::from_dc_str_with_policy_and_resolver(&s, &DcProjectionPolicy::strict(), asm_res)?;
    let quota = SharedWasmTaskQuota::new(limits);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&wasm_doc, asm_res)?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(&wasm_bytes, input, Some(pin), limits)?
        .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(&mut session, pinned_res, Some(quota))
}

fn stamp_tokens_v2(tokens: &[DcChar], pin: u128) -> Result<DcMstring> {
    let mut s = DcString::with_capacity(tokens.len().saturating_mul(4).saturating_add(16));
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(pin));
    for &t in tokens {
        s.push(t);
    }
    DcMstring::from_dc_str(&s)
}

fn extract_bin_v2(doc: &DcMstr) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut found = false;
    for chunk in doc.chunks() {
        match chunk {
            DcMixedChunk::Binary { data, .. }
            | DcMixedChunk::BinaryWithMetadata { data, .. } => {
                found = true;
                out.extend_from_slice(data);
            }
            DcMixedChunk::Text(_) => {}
        }
    }
    ensure!(found, "Expected binary DcMixedChunk in output.dcmm");
    Ok(out)
}

fn main() -> Result<()> {
    ctb_wasm_substitutes::ensure_registered();
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let strict = DcProjectionPolicy::strict();
    let empty_in = DcMstring::new();
    let sg = SeedGraphIndex::shared()?;
    let head_res = default_syntax_resolver();
    let head_pin = sg.system_block_most_recent_node_id().context("Missing HEAD pin")?;

    // 1. Cross-commit consistency with 2026-11-04 pin l8589958834.
    let doc_p0 = build_p0_8589958834_escaped_literal_doc();
    let out_p0: DcMstring = doc_p0.decode(&strict)?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958834_pinned_escaped_literal_decode",
            pin: 8_589_958_834,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958834_escaped_literal_decode"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-11-26 (00f5aee81) of 2026-11-04 Dc 641 l8589958834 escaped literal projection.",
            doc_bytes: doc_p0.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0.as_bytes()),
        },
    )?;

    // 2. Post-VSO Dc 591 stdlib identifier rollback verification (`std/bytes` + `std/math` in StageL 3)
    // plus self-contained StageR 3 nominal types (`brand`, `struct`, `enum`, `match`, `foreach`, `buf/u8`).
    let vso_sl3 = r#"use std/bytes: explode implode ::.
use std/math: canAdd ::.

pub v/l/u8/step l/u8/input
    const l/l/u8/parts explode b":" /input.
    if not canAdd u32:10 u32:20 return b"bad" nop.
    concat b"vso-reverted:" implode b"," /parts.
"#;
    let _ = ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_module_with_seed_graph(vso_sl3, sg)?;
    let vso_sl3_tokens = ctb_formats_dcdata::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(vso_sl3, sg)?;
    let vso_sl3_doc = stamp_tokens_v2(&vso_sl3_tokens, head_pin)?;
    let vso_sl3_in = DcMstring::from("one:two:four");
    let vso_sl3_out = compile_and_run_v2(&vso_sl3_doc, &vso_sl3_in, head_pin, head_res.as_ref(), head_res.as_ref())?;
    ensure!(
        vso_sl3_out.as_mstr() == "vso-reverted:one,two,four",
        "Unexpected 00f5aee81 post-VSO StageL 3 output: {:?}",
        vso_sl3_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "nov26_post_vso_supersede_stagel3_stdlib",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageL 3 module importing reverted std/math and std/bytes identifiers immediately after Dc 591 VSO rollback on 2026-11-26.",
            doc_bytes: vso_sl3_doc.as_bytes(),
            input_bytes: vso_sl3_in.as_bytes(),
            output_bytes: Some(vso_sl3_out.as_bytes()),
        },
    )?;

    let vso_sr3 = r#"ns app/post_vso_stager.

brand u32/seqTag.
struct packetRow
    seqTag/tag.
    u32/delta.

enum rowMode
    keep.
    u32/boost.

v/u32/evalRow packetRow/row rowMode/mode
    const seqTag/tTag field /row tag.
    const u32/base unwrap /tTag.
    const u32/d field /row delta.
    const u32/sum wrapAdd /base /d.
    match /mode
        case keep /sum.
        case boost u32/k wrapAdd /sum /k.
    ::.

pub v/l/u8/step l/u8/input
    let buf/u8/out bufNew u8 u64:16.
    let u32/n u32:1.
    foreach u8/ch /input do
        const u32/c32 conv /ch u32.
        const u32/rawTag wrapMul /n u32:5.
        const seqTag/sTag wrap /rawTag seqTag.
        const packetRow/row structNew packetRow: tag /sTag delta /c32 ::.
        const u32/v evalRow /row rowMode:boost u32:2.
        const u32/lowNib bitAnd /v u32:7.
        const result/u8/dRes conv wrapAdd u32:48 /lowNib u8.
        : Reason for fallback: `48 + (v & 7)` is always in `48..=55`.
        const u8/digit unwrapOr /dRes u8:48.
        bufPush /out /ch.
        bufPush /out /digit.
        set /n wrapAdd /n u32:1.
    ::.
    concat b"sr3:" bufFreeze /out.
"#;
    let _ = ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_sr3_module_with_seed_graph(vso_sr3, sg)?;
    let vso_tokens = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(vso_sr3, sg)?;
    let vso_doc = stamp_tokens_v2(&vso_tokens, head_pin)?;
    let vso_in = DcMstring::from("abc");
    let vso_out = compile_and_run_v2(&vso_doc, &vso_in, head_pin, head_res.as_ref(), head_res.as_ref())?;
    ensure!(
        vso_out.as_mstr() == "sr3:a0b6c4",
        "Unexpected 00f5aee81 StageR 3 output: {:?}",
        vso_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "nov26_post_vso_stager3_nominal_types",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 brand/struct/enum/foreach/buf module compiled via Dc 2608 on 2026-11-26.",
            doc_bytes: vso_doc.as_bytes(),
            input_bytes: vso_in.as_bytes(),
            output_bytes: Some(vso_out.as_bytes()),
        },
    )?;

    // 3. Binary Dc 203 StageR 3 case at 2026-11-26 HEAD pin.
    let bin_sr3 = r#"ns app/nov26_binary.

v/l/u8/sliceOrEmpty l/u8/bs u64/s u64/e
    match slice /bs /s /e
        case some l/u8/v /v.
        case none b"".
    ::.

v/l/u8/frameDc203 l/u8/raw
    let buf/u8/hdr bufNew u8 u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16 do
        bufPush /hdr u8:0.
        set /z wrapAdd /z u64:1.
    ::.
    const result/u8/nRes conv len /raw u8.
    : Reason for fallback: fixture output is 6 bytes (< 255).
    const u8/nByte unwrapOr /nRes u8:0.
    bufPush /hdr /nByte.
    const l/u8/hdrBytes bufFreeze /hdr.
    concat /hdrBytes /raw.

pub v/l/u8/step l/u8/input
    const l/u8/raw sliceOrEmpty /input u64:21 len /input.
    let buf/u8/out bufNew u8 len /raw.
    let u8/key u8:170.
    foreach u8/b /raw do
        const u8/m bitXor /b /key.
        bufPush /out /m.
        set /key rotl /m u32:3.
    ::.
    const l/u8/outBytes bufFreeze /out.
    frameDc203 /outBytes.
"#;
    let bin_tokens = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(bin_sr3, sg)?;
    let bin_doc = stamp_tokens_v2(&bin_tokens, head_pin)?;
    let bin_in = build_raw_binary_dcmstring(&[0xC3, 0x00, 0x7F, 0xFE, 0x81, 0x55])?;
    let bin_out = compile_and_run_v2(&bin_doc, &bin_in, head_pin, head_res.as_ref(), head_res.as_ref())?;
    let bin_raw = extract_bin_v2(&bin_out)?;
    let bin_hex = encode_hex_bytes(&bin_raw);
    ensure!(bin_raw.len() == 6, "Unexpected nov26 binary len {}", bin_raw.len());
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "nov26_stager3_binary_dc203",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: Some(&bin_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 non-UTF-8 binary Dc 203 TYPE_BINARY transform at 2026-11-26 HEAD pin.",
            doc_bytes: bin_doc.as_bytes(),
            input_bytes: bin_in.as_bytes(),
            output_bytes: Some(bin_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_00F5AEE81
            ;;
        *) return 1 ;;
    esac
}
