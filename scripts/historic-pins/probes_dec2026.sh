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

# December 2026 historic-pin probe templates (6af20d8b2..3eaf1621a).
# Sourced by scripts/historic-pins/generate_replay_test_cases.

set -euo pipefail

cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/../.." || exit 1

append_dec2026_v2_helpers() {
    local dst="$1"
    cat >> "$dst" <<'RS_DEC2026_HELPERS'
use ctb_formats_dcdata::dc::{
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_CONVERT_DC_STRING_TO_WASM,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_RESOLVE_TO_PIN,
    DC_TYPE_STRING,
};
use ctb_formats_dcdata::syntax::{DcRole, SyntaxRuleResolver, default_syntax_resolver};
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

fn quote_doc(doc: &DcMstr, resolver: &dyn SyntaxRuleResolver) -> Result<Vec<DcChar>> {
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

fn compile_at_pin(doc: &DcMstr, pin: u128, res: &dyn SyntaxRuleResolver) -> Result<DcMstring> {
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);
    let quoted = quote_doc(doc, res)?;
    let mut dispatch = Vec::with_capacity(quoted.len().saturating_add(4));
    dispatch.push(DC_RESOLVE_TO_PIN);
    dispatch.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    dispatch.push(DcChar::from_u128(pin));
    dispatch.push(DC_CONVERT_DC_STRING_TO_WASM);
    dispatch.extend(quoted);
    let evaluator = SharedQuotaDcExpressionEvaluator::with_resource_limits(limits);
    let chars = evaluator
        .eval_stream_splice(&dispatch, res)?
        .context("Dc 2608 splice returned None")?;
    let mut s = DcString::new();
    for ch in chars {
        s.push(ch);
    }
    DcMstring::from_dc_str_with_policy_and_resolver(&s, &DcProjectionPolicy::strict(), res)
}

fn run_wasm_doc(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(32 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024);
    let quota = SharedWasmTaskQuota::new(limits);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, res)?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        input,
        Some(pin),
        limits,
    )?
    .with_shared_task_quota(quota.clone())?;
    run_wasm_session_pure_with_graph_capabilities(&mut session, res, Some(quota))
}

fn extract_binary_payload(doc: &DcMstr) -> Result<Vec<u8>> {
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

fn stamp_tokens_as_doc(tokens: &[DcChar], pin: u128) -> Result<DcMstring> {
    let mut s = DcString::with_capacity(tokens.len().saturating_mul(4).saturating_add(16));
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(pin));
    for &t in tokens {
        s.push(t);
    }
    DcMstring::from_dc_str(&s)
}
RS_DEC2026_HELPERS
}

write_probe_dec2026_case() {
    local short_sha="$1"
    local probe_rs="$2"
    case "$short_sha" in
        6af20d8b2)
            append_dec2026_v2_helpers "$probe_rs"
            cat >> "$probe_rs" <<'RS_6AF20D8B2'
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

    // 1. Cross-commit consistency with 2026-11-04 Dc 397 equivalent-representation pin.
    let doc_p0_b = build_p0_8589958851_equiv_397_doc()?;
    let out_p0_b: DcMstring = doc_p0_b.decode(&strict)?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_equiv_397_selection",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_equiv_397_selection"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-12-02 (6af20d8b2) of 2026-11-04 Dc 641 l8589958851 Dc 397 equivalent-representation projection.",
            doc_bytes: doc_p0_b.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0_b.as_bytes()),
        },
    )?;

    // 2 & 3. Post-split multi-helper `Dc 2608` (`convert_dc_string_to_wasm.sr3`) & `stager3_to_stagel3.sl3`
    // transpilation and execution on 2026-12-02.
    let split_sr3 = r#"ns app/dec02_split_helpers.

brand u32/metricId.
struct sampleEntry
    metricId/id.
    l/u8/key.
    u32/base.

enum adjustKind
    identity.
    u32/offset.

v/result/u32/computeSample sampleEntry/ent adjustKind/adj
    const metricId/mTag field /ent id.
    const u32/mRaw unwrap /mTag.
    const u32/bVal field /ent base.
    const u32/sum add? /mRaw /bVal.
    match /adj
        case identity result/u32:ok /sum.
        case offset u32/k add /sum /k.
    ::.

pub v/l/u8/step l/u8/input
    const l/l/u8/tokens explode b"|" /input.
    let buf/l/u8/acc bufNew l/u8 len /tokens.
    let u32/ord u32:1.
    foreach l/u8/tok /tokens do
        const result/u32/tLenRes conv len /tok u32.
        : Reason for fallback: test tokens are short ASCII strings.
        const u32/tLen unwrapOr /tLenRes u32:0.
        const u32/idRaw wrapMul /ord u32:4.
        const metricId/mId wrap /idRaw metricId.
        const sampleEntry/ent structNew sampleEntry: id /mId key /tok base /tLen ::.
        const result/u32/valRes computeSample /ent adjustKind:offset u32:1.
        : Reason for fallback: small fixture score cannot overflow u32.
        const u32/val unwrapOr /valRes u32:0.
        const u32/nib bitAnd /val u32:15.
        const u32/chCode if lt /nib u32:10 wrapAdd u32:48 /nib wrapAdd u32:87 /nib.
        const result/u8/chRes conv /chCode u8.
        : Reason for fallback: hex nibble ASCII is always in `48..=102`.
        const u8/ch unwrapOr /chRes u8:48.
        let buf/u8/sfx bufNew u8 u64:2.
        bufPush /sfx u8:58.
        bufPush /sfx /ch.
        const l/u8/sfxBytes bufFreeze /sfx.
        const l/u8/kBytes field /ent key.
        const l/u8/pair concat /kBytes /sfxBytes.
        bufPush /acc /pair.
        set /ord wrapAdd /ord u32:1.
    ::.
    const l/l/u8/pairs bufFreeze /acc.
    const l/u8/body implode b"," /pairs.
    concat b"dec02:" /body.
"#;
    let _ = ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_sr3_module_with_seed_graph(split_sr3, sg)?;
    let split_tokens = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(split_sr3, sg)?;
    let split_doc = stamp_tokens_as_doc(&split_tokens, head_pin)?;
    let split_wasm_dcs = compile_at_pin(&split_doc, head_pin, head_res.as_ref())?;
    let split_in = DcMstring::from("cpu|mem|io");
    let split_out = run_wasm_doc(&split_wasm_dcs, &split_in, head_pin, head_res.as_ref())?;
    ensure!(
        split_out.as_mstr() == "dec02:cpu:8,mem:c,io:f",
        "Unexpected dec02 split StageR 3 output: {:?}",
        split_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec02_transpile_split_helper_stager3_to_wasm_dcs",
            pin: head_pin,
            evaluation_mode: "dc_2608_transpile_only",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: Some(encode_hex_bytes(split_in.as_bytes())),
            verify_compiled_output_hex: Some(encode_hex_bytes(split_out.as_bytes())),
            description: "StageR 3 module transpiled to WASM-Dcs (Dc 1927..Dc 1928) through newly split f1681 and Dc 2608 graph helper routines on 2026-12-02.",
            doc_bytes: split_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(split_wasm_dcs.as_bytes()),
        },
    )?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec02_execute_split_helper_stager3",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "End-to-end compilation and execution of StageR 3 module after 2026-12-02 StageL/StageR routine helper decomposition.",
            doc_bytes: split_doc.as_bytes(),
            input_bytes: split_in.as_bytes(),
            output_bytes: Some(split_out.as_bytes()),
        },
    )?;

    // 4. StageL 3 binary Dc 203 TYPE_BINARY transform on 2026-12-02 HEAD pin.
    let dec02_sl3_bin = r#"
v/l/u8/frameDc203Raw l/u8/raw
    let buf/u8/hdr bufNew u8 u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16 do
        bufPush /hdr u8:0.
        set /z add /z u64:1.
    ::.
    const u8/nByte conv len /raw u8.
    bufPush /hdr /nByte.
    const l/u8/hdrBytes bufFreeze /hdr.
    concat /hdrBytes /raw.

pub v/l/u8/step l/u8/input
    const l/u8/pkt slice /input u64:21 len /input.
    let buf/u8/out bufNew u8 len /pkt.
    let u64/i u64:0.
    while lt /i len /pkt do
        const u8/b get /pkt /i.
        const u8/r rotl /b u32:2.
        const u8/x bitXor /r u8:90.
        bufPush /out /x.
        set /i add /i u64:1.
    ::.
    const l/u8/frozen bufFreeze /out.
    frameDc203Raw /frozen.
"#;
    let sl3_toks = ctb_formats_dcdata::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(dec02_sl3_bin, sg)?;
    let sl3_doc = stamp_tokens_as_doc(&sl3_toks, head_pin)?;
    let sl3_in = build_raw_binary_dcmstring(&[0x80, 0xFF, 0x00, 0xA5, 0x3C, 0xE1, 0x19])?;
    let sl3_wasm = compile_at_pin(&sl3_doc, head_pin, head_res.as_ref())?;
    let sl3_out = run_wasm_doc(&sl3_wasm, &sl3_in, head_pin, head_res.as_ref())?;
    let sl3_raw = extract_binary_payload(&sl3_out)?;
    let sl3_hex = encode_hex_bytes(&sl3_raw);
    ensure!(sl3_raw.len() == 7, "Unexpected dec02 binary len {}", sl3_raw.len());
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec02_stagel3_binary_dc203",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some(&sl3_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageL 3 non-UTF-8 binary Dc 203 TYPE_BINARY transform at 2026-12-02 HEAD pin.",
            doc_bytes: sl3_doc.as_bytes(),
            input_bytes: sl3_in.as_bytes(),
            output_bytes: Some(sl3_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_6AF20D8B2
            ;;
        c7af5e185)
            append_dec2026_v2_helpers "$probe_rs"
            cat >> "$probe_rs" <<'RS_C7AF5E185'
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
    let head_pin = sg
        .system_block_most_recent_node_id()
        .context("Missing HEAD pin")?;
    ensure!(head_pin == 8_590_029_659, "Unexpected c7af5e185 HEAD pin l{head_pin}");

    // 1. Cross-commit consistency with 2026-11-04 pin examples.
    let doc_p0_a = build_p0_8589958834_escaped_literal_doc();
    let out_p0_a: DcMstring = doc_p0_a.decode(&strict)?;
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
            description: "Cross-commit verification on HEAD of 2026-11-04 Dc 641 l8589958834 escaped literal projection.",
            doc_bytes: doc_p0_a.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0_a.as_bytes()),
        },
    )?;

    let doc_p0_b = build_p0_8589958851_equiv_397_doc()?;
    let out_p0_b: DcMstring = doc_p0_b.decode(&strict)?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_equiv_397_selection",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_equiv_397_selection"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on HEAD of 2026-11-04 Dc 641 l8589958851 Dc 397 equivalent-representation projection.",
            doc_bytes: doc_p0_b.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0_b.as_bytes()),
        },
    )?;

    // 2. Multi-argument binary (l/u8, u32, l/u8) -> l/u8 StageL 3 function call at c7af5e185 pin.
    let sl3_bin_src = r#"
v/l/u8/frameDc203RawBinary l/u8/raw
    let buf/u8/hdr bufNew u8: u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16
        bufPush /hdr u8:0.
        set /z add /z u64:1.
    bufPush /hdr conv u8: len /raw.
    concat bufFreeze /hdr } /raw.

v/l/u8/mixBinaryPayloads l/u8/lhs u32/maskAndRot l/u8/rhs
    const u8/mask conv u8: bitAnd /maskAndRot u32:255.
    const u32/rot bitAnd shr /maskAndRot u32:8 } u32:7.
    let buf/u8/outBuf bufNew u8: u64:32.
    let u64/i u64:0.
    while lt /i len /lhs
        bufPush /outBuf rotl bitXor get /lhs /i } /mask } /rot.
        set /i add /i u64:1.
    bufPush /outBuf u8:193.
    let u64/j u64:0.
    while lt /j len /rhs
        bufPush /outBuf bitXor get /rhs /j } u8:255.
        set /j add /j u64:1.
    bufFreeze /outBuf.

pub v/l/u8/step l/u8/input
    const l/u8/pkt slice /input u64:21 len /input.
    const u64/lhsLen conv u64: get /pkt u64:0.
    const u64/lhsEnd add u64:1 /lhsLen.
    const l/u8/lhs slice /pkt u64:1 /lhsEnd.
    const u32/mLo conv u32: get /pkt /lhsEnd.
    const u32/mHi conv u32: get /pkt add /lhsEnd u64:1.
    const u32/maskAndRot bitOr /mLo shl /mHi u32:8.
    const l/u8/rhs slice /pkt add /lhsEnd u64:2 } len /pkt.
    frameDc203RawBinary mixBinaryPayloads /lhs /maskAndRot /rhs.
"#;
    let sl3_bin_tokens =
        ctb_formats_dcdata::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(sl3_bin_src, sg)?;
    let sl3_bin_doc = stamp_tokens_as_doc(&sl3_bin_tokens, head_pin)?;
    let sl3_bin_in = build_raw_binary_dcmstring(&[
        5, 0xC0, 0x00, 0xFE, 0x55, 0x81, 0x3C, 0x01, 0x99, 0xFF, 0x10, 0xE0,
    ])?;
    let sl3_bin_wasm = compile_at_pin(&sl3_bin_doc, head_pin, head_res.as_ref())?;
    let sl3_bin_out = run_wasm_doc(&sl3_bin_wasm, &sl3_bin_in, head_pin, head_res.as_ref())?;
    let sl3_raw_out = extract_binary_payload(&sl3_bin_out)?;
    let sl3_raw_hex = encode_hex_bytes(&sl3_raw_out);
    ensure!(
        sl3_raw_out == [0xF9, 0x78, 0x85, 0xD2, 0x7B, 0xC1, 0x66, 0x00, 0xEF, 0x1F],
        "Unexpected StageL 3 binary output bytes: {sl3_raw_hex}"
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "head_stagel3_multi_arg_binary_fn",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some(&sl3_raw_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageL 3 multi-argument binary function (l/u8, u32, l/u8) -> l/u8 exchanging arbitrary non-UTF-8 byte slices in DcMixed2 Dc 203 TYPE_BINARY chunks.",
            doc_bytes: sl3_bin_doc.as_bytes(),
            input_bytes: sl3_bin_in.as_bytes(),
            output_bytes: Some(sl3_bin_out.as_bytes()),
        },
    )?;

    // 3. Multi-argument binary (l/u8, u64, l/u8, b) -> l/u8 StageR 3 function call at c7af5e185 pin.
    let sr3_bin_src = r#"ns app/stager_binary_multi_arg.

v/l/u8/sliceBytesOrEmpty l/u8/bs u64/start u64/end
    match slice /bs /start /end
        case some l/u8/s: /s.
        case none: b"".

v/l/u8/frameDc203RawBinary l/u8/raw
    let buf/u8/hdr bufNew u8: u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16
        bufPush /hdr u8:0.
        set /z wrapAdd /z u64:1.
    const result/u8/nRes conv u8: len /raw.
    : Reason for fallback: test fixture payload is strictly under 255 bytes.
    const u8/nByte unwrapOr /nRes u8:0.
    bufPush /hdr /nByte.
    const l/u8/hdrBytes bufFreeze /hdr.
    concat /hdrBytes /raw.

v/l/u8/weaveBinaryFrames l/u8/header u64/seed l/u8/body b/appendChecksum
    let buf/u8/outBuf bufNew u8: u64:32.
    const result/u8/accRes conv u8: bitAnd /seed u64:255.
    : Reason for fallback: `bitAnd /seed u64:255` is always in `0..=255`.
    let u8/acc unwrapOr /accRes u8:0.
    foreach u8/hb: /header
        const u8/x bitXor /hb /acc.
        bufPush /outBuf /x.
        set /acc bitXor /x u8:165.
    bufPush /outBuf u8:254.
    foreach u8/bb: /body
        const u8/y bitXor /bb /acc.
        bufPush /outBuf /y.
        set /acc rotl /y u32:1.
    if /appendChecksum
        bufPush /outBuf /acc.
    bufFreeze /outBuf.

pub v/l/u8/step l/u8/input
    const l/u8/pkt sliceBytesOrEmpty /input u64:21 len /input.
    const u8/hdrLenB
        match get /pkt u64:0
            case some u8/v: /v.
            case none: u8:0.
    const u64/hdrLen conv u64: /hdrLenB.
    const u64/hdrEnd wrapAdd u64:1 /hdrLen.
    const l/u8/hdr sliceBytesOrEmpty /pkt u64:1 /hdrEnd.
    const u8/seedB
        match get /pkt /hdrEnd
            case some u8/v: /v.
            case none: u8:0.
    const u64/flagIdx wrapAdd /hdrEnd u64:1.
    const u8/flagB
        match get /pkt /flagIdx
            case some u8/v: /v.
            case none: u8:0.
    const u64/bodyStart wrapAdd /hdrEnd u64:2.
    const l/u8/body sliceBytesOrEmpty /pkt /bodyStart len /pkt.
    const u64/seedU64 conv u64: /seedB.
    const b/wantCsum ne /flagB u8:0.
    const l/u8/woven weaveBinaryFrames /hdr /seedU64 /body /wantCsum.
    frameDc203RawBinary /woven.
"#;
    let sr3_bin_tokens =
        ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(sr3_bin_src, sg)?;
    let sr3_bin_doc = stamp_tokens_as_doc(&sr3_bin_tokens, head_pin)?;
    let sr3_bin_in = build_raw_binary_dcmstring(&[
        3, 0xF5, 0x00, 0xA7, 0x6D, 0x01, 0x80, 0xFF, 0x42, 0xC1,
    ])?;
    let sr3_bin_wasm = compile_at_pin(&sr3_bin_doc, head_pin, head_res.as_ref())?;
    let sr3_bin_out = run_wasm_doc(&sr3_bin_wasm, &sr3_bin_in, head_pin, head_res.as_ref())?;
    let sr3_raw_out = extract_binary_payload(&sr3_bin_out)?;
    let sr3_raw_hex = encode_hex_bytes(&sr3_raw_out);
    ensure!(
        sr3_raw_out.contains(&0xFE) && sr3_raw_out.len() == 9,
        "Unexpected StageR 3 binary output length {}: {sr3_raw_hex}",
        sr3_raw_out.len()
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "head_stager3_multi_arg_binary_fn",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some(&sr3_raw_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 4-argument binary function (l/u8, u64, l/u8, b) -> l/u8 exchanging non-UTF-8 byte slices in DcMixed2 Dc 203 TYPE_BINARY chunks.",
            doc_bytes: sr3_bin_doc.as_bytes(),
            input_bytes: sr3_bin_in.as_bytes(),
            output_bytes: Some(sr3_bin_out.as_bytes()),
        },
    )?;

    // 4 & 5. Complex multi-declaration StageR 3 file on c7af5e185.
    let complex_sr3_src = r#"ns app/transpile_showcase.

brand u32/batchId.

struct recordSpec: batchId/batch l/u8/label u32/weight.

enum summaryOp: :plain u32/scaled.

v/b/canAddU32 u32/a u32/b
    const u32/headroom wrapSub u32:4294967295 /b.
    le /a /headroom.

v/result/u32/scoreRecord recordSpec/rec summaryOp/op
    const batchId/bTag field /rec batch:.
    const u32/idVal unwrap /bTag.
    const u32/wVal field /rec weight:.
    const b/okAdd canAddU32 /idVal /wVal.
    if not /okAdd } return mul u32:0 u32:0.
    const u32/base add? /idVal /wVal.
    match /op
        case plain: result/u32:ok /base.
        case scaled u32/factor: mul /base /factor.

v/l/u8/formatHexU32 u32/val
    if eq /val u32:0 } return b"0".
    let u32/remVal /val.
    let buf/u8/rev bufNew u8: u64:12.
    while gt /remVal u32:0
        const u32/nib bitAnd /remVal u32:15.
        const u32/ascii
            if lt /nib u32:10
                wrapAdd u32:48 /nib.
            else
                wrapAdd u32:87 /nib.
        const result/u8/chRes conv u8: /ascii.
        : Reason for fallback: hex nibble ASCII code is always in `48..=102`.
        const u8/ch unwrapOr /chRes u8:48.
        bufPush /rev /ch.
        const result/u32/shRes shr /remVal u32:4.
        : Reason for fallback: shift count `4 < 32` is always valid for `u32`.
        set /remVal unwrapOr /shRes u32:0.
    const l/u8/revFrozen bufFreeze /rev.
    let buf/u8/fwd bufNew u8: len /revFrozen.
    let u64/k len /revFrozen.
    while gt /k u64:0
        set /k wrapSub /k u64:1.
        match get /revFrozen /k
            case some u8/c: bufPush /fwd /c.
            case none: nop.
    bufFreeze /fwd.

pub v/l/u8/step l/u8/input
    const l/l/u8/items explode b"," /input.
    let buf/l/u8/rendered bufNew l/u8: len /items.
    let u32/idx u32:1.
    foreach l/u8/item: /items
        const result/u32/lenRes conv u32: len /item.
        : Reason for fallback: test input tokens are short ASCII labels.
        const u32/itemLen unwrapOr /lenRes u32:0.
        const u32/batchRaw wrapMul /idx u32:10.
        const batchId/bId wrap batchId: /batchRaw.
        const recordSpec/rec
            structNew recordSpec:
                batch: /bId
                label: /item
                weight: /itemLen
            }.
        const result/u32/scRes scoreRecord /rec summaryOp:scaled u32:3.
        : Reason for fallback: small fixture score cannot overflow `u32`.
        const u32/sc unwrapOr /scRes u32:0.
        const l/u8/scStr formatHexU32 /sc.
        const l/u8/rhs concat b"=" /scStr.
        const l/u8/lbl field /rec label:.
        const l/u8/entry concat /lbl /rhs.
        bufPush /rendered /entry.
        set /idx wrapAdd /idx u32:1.
    const l/l/u8/doneList bufFreeze /rendered.
    const l/u8/joined implode b";" /doneList.
    concat b"batch:" /joined.
"#;
    let _ =
        ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_sr3_module_with_seed_graph(complex_sr3_src, sg)?;
    let complex_tokens =
        ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(complex_sr3_src, sg)?;
    let complex_doc = stamp_tokens_as_doc(&complex_tokens, head_pin)?;
    let transpiled_wasm_dcs = compile_at_pin(&complex_doc, head_pin, head_res.as_ref())?;
    let verify_in = DcMstring::from("alpha,beta,gamma");
    let verify_out = run_wasm_doc(&transpiled_wasm_dcs, &verify_in, head_pin, head_res.as_ref())?;
    ensure!(
        verify_out.as_mstr() == "batch:alpha=2d;beta=48;gamma=69",
        "Unexpected complex StageR 3 execution result: {:?}",
        verify_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "head_transpile_full_stager3_module_to_wasm_dcs",
            pin: head_pin,
            evaluation_mode: "dc_2608_transpile_only",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: Some(encode_hex_bytes(verify_in.as_bytes())),
            verify_compiled_output_hex: Some(encode_hex_bytes(verify_out.as_bytes())),
            description: "Full StageR 3 module (ns, brand, struct, enum, match, ?, loops, buffers, built-in explode/implode std/bytes bundling) transpiled to WASM-Dcs (Dc 1927..Dc 1928) via Dc 2608 at HEAD pin.",
            doc_bytes: complex_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(transpiled_wasm_dcs.as_bytes()),
        },
    )?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "head_execute_full_stager3_module",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "End-to-end compilation and execution of the multi-declaration StageR 3 showcase module at HEAD pin.",
            doc_bytes: complex_doc.as_bytes(),
            input_bytes: verify_in.as_bytes(),
            output_bytes: Some(verify_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_C7AF5E185
            ;;
        07ca4c071)
            append_dec2026_v2_helpers "$probe_rs"
            cat >> "$probe_rs" <<'RS_07CA4C071'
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
    let doc_p0_a = build_p0_8589958834_escaped_literal_doc();
    let out_p0_a: DcMstring = doc_p0_a.decode(&strict)?;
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
            description: "Cross-commit verification on 2026-12-15 (07ca4c071) of 2026-11-04 Dc 641 l8589958834 escaped literal projection.",
            doc_bytes: doc_p0_a.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0_a.as_bytes()),
        },
    )?;

    // 2 & 3. Dc 1962/1963 module-path import + cross-call `buf/u8` reference mutation (`CtbBuf`)
    // + self-tail-recursive accumulator (`SelfTailCall`) on 2026-12-15.
    let dec15_sr3 = r#"ns app/dec15_buf_and_tailcall.
use std/math: canAdd }.

v/u8/hexNibAscii u32/nib
    const u32/code
        if lt /nib u32:10
            wrapAdd u32:48 /nib.
        else
            wrapAdd u32:87 /nib.
    const result/u8/r conv u8: /code.
    : Reason for fallback: hex nibble ASCII is always in `48..=102`.
    unwrapOr /r u8:48.

v/void/pushHexByte buf/u8/dst u32/byteVal
    const result/u32/hiRes shr /byteVal u32:4.
    : Reason for fallback: shift count `4 < 32` is always valid for `u32`.
    const u32/hiShifted unwrapOr /hiRes u32:0.
    const u32/hi bitAnd /hiShifted u32:15.
    const u32/lo bitAnd /byteVal u32:15.
    const u8/hiCh hexNibAscii /hi.
    const u8/loCh hexNibAscii /lo.
    bufPush /dst /hiCh.
    bufPush /dst /loCh.

v/u32/foldChecksum l/u8/bs u64/idx u32/acc
    if ge /idx len /bs } return /acc.
    const u8/b
        match get /bs /idx
            case some u8/v: /v.
            case none: u8:0.
    const u32/b32 conv u32: /b.
    const u32/scaled wrapMul /acc u32:3.
    const u32/nextAcc
        if canAdd /scaled /b32
            wrapAdd /scaled /b32.
        else
            /b32.
    const u64/nextIdx wrapAdd /idx u64:1.
    foldChecksum /bs /nextIdx /nextAcc.

pub v/l/u8/step l/u8/input
    const l/l/u8/segs explode b"+" /input.
    let buf/l/u8/items bufNew l/u8: len /segs.
    foreach l/u8/seg: /segs
        const u32/sum foldChecksum /seg u64:0 u32:7.
        const u32/low bitAnd /sum u32:255.
        let buf/u8/line bufNew u8: u64:8.
        foreach u8/ch: /seg
            bufPush /line /ch.
        bufPush /line u8:61.
        pushHexByte /line /low.
        const l/u8/frozenLine bufFreeze /line.
        bufPush /items /frozenLine.
    const l/l/u8/done bufFreeze /items.
    const l/u8/joined implode b";" /done.
    concat b"dec15:" /joined.
"#;
    let _ = ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_sr3_module_with_seed_graph(dec15_sr3, sg)?;
    let dec15_toks = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(dec15_sr3, sg)?;
    let dec15_doc = stamp_tokens_as_doc(&dec15_toks, head_pin)?;
    let dec15_wasm = compile_at_pin(&dec15_doc, head_pin, head_res.as_ref())?;
    let dec15_in = DcMstring::from("hi+ok");
    let dec15_out = run_wasm_doc(&dec15_wasm, &dec15_in, head_pin, head_res.as_ref())?;
    ensure!(
        dec15_out.as_mstr() == "dec15:hi=e0;ok=f7",
        "Unexpected dec15 output: {:?}",
        dec15_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec15_transpile_dc1963_buf_ref_tailcall_to_wasm_dcs",
            pin: head_pin,
            evaluation_mode: "dc_2608_transpile_only",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: Some(encode_hex_bytes(dec15_in.as_bytes())),
            verify_compiled_output_hex: Some(encode_hex_bytes(dec15_out.as_bytes())),
            description: "StageR 3 module with Dc 1962/1963 module-path import, cross-call buf/u8 mutation, and self-tail-recursion transpiled to WASM-Dcs on 2026-12-15.",
            doc_bytes: dec15_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(dec15_wasm.as_bytes()),
        },
    )?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec15_execute_dc1963_buf_ref_tailcall",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Execution of Dc 1962/1963 module-path import, cross-call buf/u8 mutation (CtbBuf), and self-tail-recursion at 2026-12-15 HEAD pin.",
            doc_bytes: dec15_doc.as_bytes(),
            input_bytes: dec15_in.as_bytes(),
            output_bytes: Some(dec15_out.as_bytes()),
        },
    )?;

    // 4. Binary Dc 203 TYPE_BINARY (pre-DcMixed3 0x00 tag under V3 accounting) on 2026-12-15.
    let dec15_bin_sr3 = r#"ns app/dec15_binary.

v/l/u8/sliceOrEmpty l/u8/bs u64/s u64/e
    match slice /bs /s /e
        case some l/u8/v: /v.
        case none: b"".

v/l/u8/frameDc203 l/u8/raw
    let buf/u8/hdr bufNew u8: u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16
        bufPush /hdr u8:0.
        set /z wrapAdd /z u64:1.
    const result/u8/nRes conv u8: len /raw.
    : Reason for fallback: fixture output is 8 bytes (< 255).
    const u8/nByte unwrapOr /nRes u8:0.
    bufPush /hdr /nByte.
    const l/u8/hdrBytes bufFreeze /hdr.
    concat /hdrBytes /raw.

pub v/l/u8/step l/u8/input
    const l/u8/raw sliceOrEmpty /input u64:21 len /input.
    let buf/u8/out bufNew u8: len /raw.
    let u8/state u8:91.
    foreach u8/b: /raw
        const u8/x bitXor /b /state.
        bufPush /out /x.
        set /state wrapAdd /x u8:37.
    const l/u8/frozen bufFreeze /out.
    frameDc203 /frozen.
"#;
    let bin_toks = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(dec15_bin_sr3, sg)?;
    let bin_doc = stamp_tokens_as_doc(&bin_toks, head_pin)?;
    let bin_in = build_raw_binary_dcmstring(&[0xDE, 0xAD, 0x00, 0x80, 0xFF, 0x01, 0x42, 0x99])?;
    let bin_wasm = compile_at_pin(&bin_doc, head_pin, head_res.as_ref())?;
    let bin_out = run_wasm_doc(&bin_wasm, &bin_in, head_pin, head_res.as_ref())?;
    let bin_raw = extract_binary_payload(&bin_out)?;
    let bin_hex = encode_hex_bytes(&bin_raw);
    ensure!(bin_raw.len() == 8, "Unexpected dec15 binary len {}", bin_raw.len());
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec15_v3_accounting_pre_dcmixed3_binary",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some(&bin_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 binary Dc 203 TYPE_BINARY (0x00) transform in the V3-accounting pre-DcMixed3 window on 2026-12-15.",
            doc_bytes: bin_doc.as_bytes(),
            input_bytes: bin_in.as_bytes(),
            output_bytes: Some(bin_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_07CA4C071
            ;;
        3eaf1621a)
            append_dec2026_v2_helpers "$probe_rs"
            cat >> "$probe_rs" <<'RS_3EAF1621A'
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

    // 1. Cross-commit consistency with 2026-11-04 Dc 397 equivalent-representation pin.
    let doc_p0_b = build_p0_8589958851_equiv_397_doc()?;
    let out_p0_b: DcMstring = doc_p0_b.decode(&strict)?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_equiv_397_selection",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_equiv_397_selection"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-12-16 (3eaf1621a) of 2026-11-04 Dc 641 l8589958851 Dc 397 equivalent-representation projection.",
            doc_bytes: doc_p0_b.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0_b.as_bytes()),
        },
    )?;

    // 2. StageR 3 slurpy variadic parameter (`Dc 274`) + nested-kernel era compilation on 2026-12-16.
    let dec16_sr3 = r#"ns app/dec16_slurpy_nested_kernel.

v/l/u8/joinBracketed: l/u8/open l/u8/close l/l/u8/parts
    const l/u8/inner implode b":" /parts.
    const l/u8/left concat /open /inner.
    concat /left /close.

pub v/l/u8/step l/u8/input
    const result/u32/lenRes conv u32: len /input.
    : Reason for fallback: test input is a short ASCII word.
    const u32/n unwrapOr /lenRes u32:0.
    const u32/n2 wrapMul /n u32:2.
    const u32/n2p1 wrapAdd /n2 u32:1.
    const u32/low bitAnd /n2p1 u32:7.
    const u32/code wrapAdd u32:48 /low.
    const result/u8/dRes conv u8: /code.
    : Reason for fallback: `48 + ((2*n + 1) & 7)` is always in `48..=55`.
    const u8/digit unwrapOr /dRes u8:48.
    let buf/u8/midBuf bufNew u8: u64:3.
    bufPush /midBuf u8:118.
    bufPush /midBuf u8:61.
    bufPush /midBuf /digit.
    const l/u8/mid bufFreeze /midBuf.
    joinBracketed b"[" b"]" b"k1" /mid /input.
"#;
    let _ = ctb_formats_dcdata::stagel3::seed_linker::parse_and_validate_sr3_module_with_seed_graph(dec16_sr3, sg)?;
    let dec16_toks = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(dec16_sr3, sg)?;
    let dec16_doc = stamp_tokens_as_doc(&dec16_toks, head_pin)?;
    let dec16_wasm = compile_at_pin(&dec16_doc, head_pin, head_res.as_ref())?;
    let dec16_in = DcMstring::from("abcd");
    let dec16_out = run_wasm_doc(&dec16_wasm, &dec16_in, head_pin, head_res.as_ref())?;
    ensure!(
        dec16_out.as_mstr() == "[k1:v=1:abcd]",
        "Unexpected dec16 slurpy output: {:?}",
        dec16_out.to_dc_string()?
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec16_stager3_slurpy_variadic_and_nested_kernel",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 slurpy variadic routine (Dc 274) compiled and executed after Phase 1.2 Stage 0 Dc 1936 nested-kernel cutover on 2026-12-16.",
            doc_bytes: dec16_doc.as_bytes(),
            input_bytes: dec16_in.as_bytes(),
            output_bytes: Some(dec16_out.as_bytes()),
        },
    )?;

    // 3. In-graph `wasm_quota_v3` + pre-DcMixed3 (`0x00` tag) binary StageR 3 execution on 2026-12-16.
    let dec16_bin_sr3 = r#"ns app/dec16_quota_v3_binary.

v/l/u8/sliceOrEmpty l/u8/bs u64/s u64/e
    match slice /bs /s /e
        case some l/u8/v: /v.
        case none: b"".

v/l/u8/frameDc203 l/u8/raw
    let buf/u8/hdr bufNew u8: u64:24.
    bufPush /hdr u8:244.
    bufPush /hdr u8:144.
    bufPush /hdr u8:131.
    bufPush /hdr u8:139.
    let u64/z u64:0.
    while lt /z u64:16
        bufPush /hdr u8:0.
        set /z wrapAdd /z u64:1.
    const result/u8/nRes conv u8: len /raw.
    : Reason for fallback: fixture output is 6 bytes (< 255).
    const u8/nByte unwrapOr /nRes u8:0.
    bufPush /hdr /nByte.
    const l/u8/hdrBytes bufFreeze /hdr.
    concat /hdrBytes /raw.

pub v/l/u8/step l/u8/input
    const l/u8/raw sliceOrEmpty /input u64:21 len /input.
    let buf/u8/out bufNew u8: len /raw.
    let u8/acc u8:203.
    foreach u8/b: /raw
        const u8/x bitXor /b /acc.
        const u8/r rotl /x u32:1.
        bufPush /out /r.
        set /acc bitXor /r u8:77.
    const l/u8/frozen bufFreeze /out.
    frameDc203 /frozen.
"#;
    let bin_toks = ctb_formats_dcdata::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(dec16_bin_sr3, sg)?;
    let bin_doc = stamp_tokens_as_doc(&bin_toks, head_pin)?;
    let bin_in = build_raw_binary_dcmstring(&[0xF4, 0x90, 0x00, 0xFF, 0x83, 0x2A])?;
    let bin_wasm = compile_at_pin(&bin_doc, head_pin, head_res.as_ref())?;
    let bin_out = run_wasm_doc(&bin_wasm, &bin_in, head_pin, head_res.as_ref())?;
    let bin_raw = extract_binary_payload(&bin_out)?;
    let bin_hex = encode_hex_bytes(&bin_raw);
    ensure!(bin_raw.len() == 6, "Unexpected dec16 binary len {}", bin_raw.len());
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "dec16_in_graph_quota_v3_pre_dcmixed3_binary",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: None,
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some(&bin_hex),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "StageR 3 binary Dc 203 TYPE_BINARY (0x00) metered by in-graph wasm_quota_v3 prior to DcMixed3 cutover on 2026-12-16.",
            doc_bytes: bin_doc.as_bytes(),
            input_bytes: bin_in.as_bytes(),
            output_bytes: Some(bin_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_3EAF1621A
            ;;
        *) return 1 ;;
    esac
}
