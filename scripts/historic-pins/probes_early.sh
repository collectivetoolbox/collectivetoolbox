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

# Early historic-pin probe templates (60dfe654e..d0b04de19).
# Sourced by scripts/historic-pins/generate_replay_test_cases.

set -euo pipefail

cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/../.." || exit 1

write_probe_early_case() {
    local short_sha="$1"
    local probe_rs="$2"
    case "$short_sha" in
        60dfe654e)
            cat >> "$probe_rs" <<'RS_60DFE654E'
use ctb_formats_dcstring::{DcMstring, DcProjectionPolicy};

fn main() -> Result<()> {
    ensure_pre_asset_bundle_rsrc()?;
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let strict = DcProjectionPolicy::strict();
    let empty_in = DcMstring::new();

    let doc1 = build_p0_8589958834_escaped_literal_doc();
    let out1: DcMstring = doc1.decode(&strict)?;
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
            description: "Oldest pin-system commit (2026-11-04, pre-WASM): Dc 641 l8589958834 header-pinned typed string literal with Dc 255 escape decoded via DcMstr::decode.",
            doc_bytes: doc1.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out1.as_bytes()),
        },
    )?;

    let doc2 = build_p0_8589958851_equiv_397_doc()?;
    let out2: DcMstring = doc2.decode(&strict)?;
    ensure!(out2.as_mstr() == "equiv-pin-60dfe654e", "Unexpected equiv decode");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_head_equiv_397_selection",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_equiv_397_selection"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Oldest pin-system commit (2026-11-04, HEAD l8589958851): Dc 397 equivalent-representation candidate selection under pinned resolver.",
            doc_bytes: doc2.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out2.as_bytes()),
        },
    )?;

    let doc3 = build_p0_8589958851_lexical_scope_doc();
    let out3: DcMstring = doc3.decode(&strict)?;
    ensure!(out3.as_mstr() == "scoped-from-2026-11-04", "Unexpected scoped decode");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p0_8589958851_head_lexical_scope_541_540",
            pin: 8_589_958_851,
            evaluation_mode: "pre_wasm_dcmixed_decode",
            shared_case_id: Some("pin_8589958851_lexical_scope_541_540"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Oldest pin-system commit (2026-11-04, HEAD l8589958851): Dc 541..542 lexical scope Dc 268 binding and Dc 540 variable evaluation.",
            doc_bytes: doc3.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out3.as_bytes()),
        },
    )?;

    Ok(())
}
RS_60DFE654E
            ;;

        50e197ec7)
            cat >> "$probe_rs" <<'RS_50E197EC7'
use ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, WasmStepOutcome, dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::{DcMstring, DcProjectionPolicy};

// Unpinned Stage 0 `.WASM` (`Dc 1927`..`Dc 1928`) body writing `"Z"` into the
// Dc-WASM output mailbox (matching `e1_8589979106_stage0_wasm`'s WASM routine
// body without the leading `Dc 641` token, which pre-`72839d32b` direct
// `dcmstring_to_wasm_with_resolver` did not yet strip).
const DIRECT_WASM_DOC_HEX: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4909e87f49088aff4908493f4908493f4908882f490848e73746570f490848ff49084b8f4908484f4908486f4908498f888a08390f4908487f49084b6f49088b5f888a08390f49084b7f4908b88f4908086f888a08387f4908282f4908087f4908aa8f4908086f888a08387f49081bff4908087f4908a89f49084bcf4908a8af49084bcf4908aa7f4908086f888a08387f49081bff4908087f4908b8cf4908a94f4908086f888a08387f4908280f4908087f4908aa7f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908280f4908087f4908bb2f4908aa8f4908086f888a08387f49081bff4908087f4908a93f4908086f888a08387f49081bff4908087f4908a92f4908a92f4908b88f4908086f888a08387f4908283f49081bff4908087f4908b88f4908086f888a08387f4908280f4908299f4908087f4908b81f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908287f4908087f4908b88f4908086f888a08387f4908283f49081bff4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f490828bf4908087f4908b88f4908086f888a08387f4908280f4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f49081bff4908087f4908485f4908883f49088b0f4909e88";

fn main() -> Result<()> {
    ensure_pre_asset_bundle_rsrc()?;
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let strict = DcProjectionPolicy::strict();
    let empty_in = DcMstring::new();

    // 1. Cross-commit consistency check of 2026-11-04 pin example.
    let doc1 = build_p0_8589958834_escaped_literal_doc();
    let out1: DcMstring = doc1.decode(&strict)?;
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
            description: "Cross-commit verification on 2026-11-08 (50e197ec7) of 2026-11-04 Dc 641 l8589958834 escaped literal projection.",
            doc_bytes: doc1.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out1.as_bytes()),
        },
    )?;

    // 2. Direct Dc-WASM assembly and execution under 50e197ec7's Gate 1/2 snapshot isolation (`HEAD = l8589975776`).
    let pin = 8_589_975_776u128;
    let res = syntax_resolver_at_most_recent(pin)?;
    let wasm_doc = DcMstring::from_bytes(decode_hex_bytes(DIRECT_WASM_DOC_HEX)?)?;
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&wasm_doc, res.as_ref())?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        &empty_in,
        Some(pin),
        DcWasmResourceLimits::default(),
    )?;
    let out_wasm = match session.step()? {
        WasmStepOutcome::Complete(out) => out,
        other => bail!("Expected Complete on 50e197ec7 direct WASM, got {other:?}"),
    };
    ensure!(out_wasm.as_mstr() == "Z", "Expected 'Z' output on 50e197ec7");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p1_8589975776_head_direct_dc_wasm",
            pin,
            evaluation_mode: "direct_dc_wasm",
            shared_case_id: Some("pin_8589975776_direct_dc_wasm"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Gate 1/2 WASM snapshot isolation commit (2026-11-08, HEAD l8589975776): direct Dc 1927..1928 WASM execution.",
            doc_bytes: wasm_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_wasm.as_bytes()),
        },
    )?;

    Ok(())
}
RS_50E197EC7
            ;;

        75344527f)
            cat >> "$probe_rs" <<'RS_75344527F'
use ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent;
use ctb_formats_dcstring::converters::wasm::{
    DcWasmResourceLimits, DcWasmSession, WasmStepOutcome, dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::{
    DcChar, DcDocumentNavigator, DcMstring, DcProjectionPolicy, DefaultDcExpressionEvaluator,
};

const DIRECT_WASM_DOC_HEX: &str = "44634d4d00b0327a84b745492cb39d77c2827e3a6ff4909e87f49088aff4908493f4908493f4908882f490848e73746570f490848ff49084b8f4908484f4908486f4908498f888a08390f4908487f49084b6f49088b5f888a08390f49084b7f4908b88f4908086f888a08387f4908282f4908087f4908aa8f4908086f888a08387f49081bff4908087f4908a89f49084bcf4908a8af49084bcf4908aa7f4908086f888a08387f49081bff4908087f4908b8cf4908a94f4908086f888a08387f4908280f4908087f4908aa7f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908280f4908087f4908bb2f4908aa8f4908086f888a08387f49081bff4908087f4908a93f4908086f888a08387f49081bff4908087f4908a92f4908a92f4908b88f4908086f888a08387f4908283f49081bff4908087f4908b88f4908086f888a08387f4908280f4908299f4908087f4908b81f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f4908287f4908087f4908b88f4908086f888a08387f4908283f49081bff4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f490828bf4908087f4908b88f4908086f888a08387f4908280f4908087f4908abdf4908086f888a08387f49081bff4908087f4908086f888a08387f4908281f4908087f4908086f888a08387f49081bff4908087f4908b88f4908086f888a08387f49081bff4908087f4908485f4908883f49088b0f4909e88";

fn main() -> Result<()> {
    ensure_pre_asset_bundle_rsrc()?;
    let args: Vec<String> = env::args().collect();
    let out_dir = PathBuf::from(args.get(1).context("Missing out_dir")?);
    let commit_sha = args.get(2).context("Missing commit_sha")?;
    let commit_short = args.get(3).context("Missing commit_short")?;
    let commit_date = args.get(4).context("Missing commit_date")?;

    let strict = DcProjectionPolicy::strict();
    let empty_in = DcMstring::new();

    // 1. Cross-commit consistency check of 2026-11-04 Dc 397 example.
    let doc_p0 = build_p0_8589958851_equiv_397_doc()?;
    let out_p0: DcMstring = doc_p0.decode(&strict)?;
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
            description: "Cross-commit verification on 2026-11-10 (75344527f) of 2026-11-04 Dc 641 l8589958851 Dc 397 selection.",
            doc_bytes: doc_p0.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p0.as_bytes()),
        },
    )?;

    // 2. Cross-commit consistency check of 2026-11-08 direct WASM example.
    let pin_p1 = 8_589_975_776u128;
    let res_p1 = syntax_resolver_at_most_recent(pin_p1)?;
    let wasm_doc = DcMstring::from_bytes(decode_hex_bytes(DIRECT_WASM_DOC_HEX)?)?;
    let wasm_bytes = dcmstring_to_wasm_with_resolver(&wasm_doc, res_p1.as_ref())?;
    let mut session = DcWasmSession::from_wasm_bytes_with_limits(
        &wasm_bytes,
        &empty_in,
        Some(pin_p1),
        DcWasmResourceLimits::default(),
    )?;
    let out_p1 = match session.step()? {
        WasmStepOutcome::Complete(out) => out,
        other => bail!("Expected Complete on 75344527f direct WASM, got {other:?}"),
    };
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p1_8589975776_direct_dc_wasm",
            pin: pin_p1,
            evaluation_mode: "direct_dc_wasm",
            shared_case_id: Some("pin_8589975776_direct_dc_wasm"),
            path2_in_graph_narrowing: false,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-11-10 (75344527f) of 2026-11-08 l8589975776 direct Dc-WASM.",
            doc_bytes: wasm_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(out_p1.as_bytes()),
        },
    )?;

    // 3. First self-hosted graph `.WASM` Dc 256 (`lang.say` with trailing LF, `HEAD = l8589975805`).
    let head_pin = 8_589_975_805u128;
    let head_res = syntax_resolver_at_most_recent(head_pin)?;
    let mut say_doc = DcMstring::new();
    for tok in [
        DcChar::from_short(641),
        DcChar::from_u128(head_pin),
        DcChar::from_short(256),
        DcChar::from_short(258),
        DcChar::from_short(260),
        DcChar::from_short(262),
        DcChar::from_short(264),
        DcChar::from_short(263),
    ] {
        say_doc.push_char(tok);
    }
    for ch in "self-hosted-75344527f".chars() {
        say_doc.push_char(DcChar::from(ch));
    }
    say_doc.push_char(DcChar::from_short(261));
    say_doc.push_char(DcChar::from_short(259));

    let mut nav = DcDocumentNavigator::from_mstr(&say_doc);
    ensure!(
        nav.document_most_recent_node_id() == Some(head_pin),
        "Expected Dc 641 header pin l{head_pin}"
    );
    // Advance past leading `Dc 641 l<head_pin>` header tokens before splicing `Dc 256`.
    let _ = nav.read_next_token()?;
    let _ = nav.read_next_token()?;
    let spliced = nav.splice_stream_invocation(
        &DefaultDcExpressionEvaluator,
        head_res.as_ref(),
        &strict,
    )?;
    ensure!(spliced, "Expected Dc 256 stream splice to fire on 75344527f");
    let mut say_out = DcMstring::new();
    while let Some(ch) = nav.read_next_token()? {
        say_out.push_char(ch);
    }
    ensure!(
        say_out.as_mstr() == "self-hosted-75344527f\n",
        "Expected trailing LF from self-hosted Dc 256 on 75344527f"
    );
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p2_8589975805_head_self_hosted_lang_say_256",
            pin: head_pin,
            evaluation_mode: "navigator_stream_splice",
            shared_case_id: Some("pin_8589975805_self_hosted_lang_say"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "First self-hosted graph .WASM Dc 256 (lang.say with trailing LF) commit (2026-11-10, HEAD l8589975805).",
            doc_bytes: say_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(say_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_75344527F
            ;;

        d0b04de19)
            cat >> "$probe_rs" <<'RS_D0B04DE19'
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
    DcWasmResourceLimits, DcWasmSession, WasmStepOutcome, dcmstring_to_wasm_with_resolver,
};
use ctb_formats_dcstring::{
    DcChar, DcCharExt, DcDocumentNavigator, DcExpressionEvaluator, DcMstr,
    DcMstring, DcProjectionPolicy, DcString, DefaultDcExpressionEvaluator,
    SharedQuotaDcExpressionEvaluator,
};

fn compile_and_run_d0b0(
    doc: &DcMstr,
    input: &DcMstr,
    pin: u128,
    res: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut limits = DcWasmResourceLimits::default();
    limits.max_instructions_per_step = 400_000_000;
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
        .context("Dc 2608 splice returned None on d0b04de19")?;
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
        other => bail!("Expected Complete on d0b04de19, got {other:?}"),
    }
}

fn stamp_sl3(src: &str, sg: &SeedGraphIndex, pin: u128) -> Result<DcMstring> {
    let tokens =
        ctb_formats_dcstring::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(src, sg)?;
    let mut s = DcString::new();
    s.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
    s.push(DcChar::from_u128(pin));
    for t in tokens {
        s.push(t);
    }
    DcMstring::from_dc_str(&s)
}

fn main() -> Result<()> {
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
    ensure!(head_pin == 8_589_979_364, "Unexpected d0b04de19 HEAD pin l{head_pin}");

    // 1. Cross-commit consistency check of 2026-11-10 self-hosted Dc 256 (`l8589975805`).
    let say_pin = 8_589_975_805u128;
    let say_res = syntax_resolver_at_most_recent(say_pin)?;
    let mut say_doc = DcMstring::new();
    for tok in [
        DcChar::from_short(641),
        DcChar::from_u128(say_pin),
        DcChar::from_short(256),
        DcChar::from_short(258),
        DcChar::from_short(260),
        DcChar::from_short(262),
        DcChar::from_short(264),
        DcChar::from_short(263),
    ] {
        say_doc.push_char(tok);
    }
    for ch in "self-hosted-75344527f".chars() {
        say_doc.push_char(DcChar::from(ch));
    }
    say_doc.push_char(DcChar::from_short(261));
    say_doc.push_char(DcChar::from_short(259));

    let mut nav = DcDocumentNavigator::from_mstr(&say_doc);
    let _ = nav.read_next_token()?;
    let _ = nav.read_next_token()?;
    let _ = nav.splice_stream_invocation(
        &DefaultDcExpressionEvaluator,
        say_res.as_ref(),
        &strict,
    )?;
    let mut say_out = DcMstring::new();
    while let Some(ch) = nav.read_next_token()? {
        say_out.push_char(ch);
    }
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p2_8589975805_self_hosted_lang_say_256",
            pin: say_pin,
            evaluation_mode: "navigator_stream_splice",
            shared_case_id: Some("pin_8589975805_self_hosted_lang_say"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Cross-commit verification on 2026-11-14 (d0b04de19) of 2026-11-10 l8589975805 self-hosted Dc 256.",
            doc_bytes: say_doc.as_bytes(),
            input_bytes: empty_in.as_bytes(),
            output_bytes: Some(say_out.as_bytes()),
        },
    )?;

    // 2. Stage 0 `f1680` StageL 3 greeting at `l8589979364`.
    let greet_doc = stamp_sl3(
        "v/l/u8/step l/u8/input\n    concat b\"d0b0:\" /input.\n",
        sg,
        head_pin,
    )?;
    let greet_in = DcMstring::from("nov14");
    let greet_out = compile_and_run_d0b0(&greet_doc, &greet_in, head_pin, head_res.as_ref())?;
    ensure!(greet_out.as_mstr() == "d0b0:nov14", "Unexpected greet_out");
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p3_8589979364_head_stage0_stagel3_greeting",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: Some("pin_8589979364_stagel3_greeting"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: None,
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "First Dc 1938 + Dc 2608 + Stage 0 f1680 StageL 3 pinned WASM commit (2026-11-14, HEAD l8589979364).",
            doc_bytes: greet_doc.as_bytes(),
            input_bytes: greet_in.as_bytes(),
            output_bytes: Some(greet_out.as_bytes()),
        },
    )?;

    // 3. Multi-argument binary `(l/u8, u32, l/u8) -> l/u8` StageL 3 function at `l8589979364`.
    let bin_sl3 = r#"
v/l/u8/frameDc203RawBinary l/u8/raw
    do
        let buf/u8/hdr bufNew u8 u64:24.
        bufPush /hdr u8:244.
        bufPush /hdr u8:144.
        bufPush /hdr u8:131.
        bufPush /hdr u8:139.
        let u64/z u64:0.
        while lt /z u64:16
            do
                bufPush /hdr u8:0.
                set /z add /z u64:1.
            ::.
        bufPush /hdr conv len /raw u8.
        concat bufFreeze /hdr /raw.
    ::.

v/l/u8/mixBinaryPayloads l/u8/lhs u32/maskAndRot l/u8/rhs
    do
        let u8/mask conv bitAnd /maskAndRot u32:255 u8.
        let u32/rot bitAnd shr /maskAndRot u32:8 u32:7.
        let buf/u8/outBuf bufNew u8 u64:32.
        let u64/i u64:0.
        while lt /i len /lhs
            do
                bufPush /outBuf rotl bitXor get /lhs /i /mask /rot.
                set /i add /i u64:1.
            ::.
        bufPush /outBuf u8:170.
        let u64/j u64:0.
        while lt /j len /rhs
            do
                bufPush /outBuf bitXor get /rhs /j u8:255.
                set /j add /j u64:1.
            ::.
        bufFreeze /outBuf.
    ::.

v/l/u8/step l/u8/input
    do
        let l/u8/pkt slice /input u64:21 len /input.
        let u64/lhsLen conv get /pkt u64:0 u64.
        let u64/lhsEnd add u64:1 /lhsLen.
        let l/u8/lhs slice /pkt u64:1 /lhsEnd.
        let u32/mLo conv get /pkt /lhsEnd u32.
        let u32/mHi conv get /pkt add /lhsEnd u64:1 u32.
        let u32/maskAndRot bitOr /mLo shl /mHi u32:8.
        let l/u8/rhs slice /pkt add /lhsEnd u64:2 len /pkt.
        let l/u8/mixed mixBinaryPayloads /lhs /maskAndRot /rhs.
        frameDc203RawBinary /mixed.
    ::.
"#;
    let bin_doc = stamp_sl3(bin_sl3, sg, head_pin)?;
    let bin_in = build_raw_binary_dcmstring(&[
        4, 0xDE, 0xAD, 0x00, 0xFF, 0x5A, 0x03, 0x80, 0xFE, 0x01, 0x7F, 0xC3,
    ])?;
    let bin_out = compile_and_run_d0b0(&bin_doc, &bin_in, head_pin, head_res.as_ref())?;
    write_case(
        &out_dir,
        commit_sha,
        commit_short,
        commit_date,
        &CaseSpec {
            name: "p3_8589979364_head_stagel3_multi_arg_binary",
            pin: head_pin,
            evaluation_mode: "dc_2608_wasm",
            shared_case_id: Some("pin_8589979364_stagel3_multi_arg_binary"),
            path2_in_graph_narrowing: true,
            binary_output_payload_hex: Some("24bfd22daa7f01fe803c"),
            expected_error_substring: None,
            verify_compiled_input_hex: None,
            verify_compiled_output_hex: None,
            description: "Multi-argument binary StageL 3 function (l/u8, u32, l/u8) -> l/u8 on 2026-11-14 (d0b04de19, HEAD l8589979364).",
            doc_bytes: bin_doc.as_bytes(),
            input_bytes: bin_in.as_bytes(),
            output_bytes: Some(bin_out.as_bytes()),
        },
    )?;

    Ok(())
}
RS_D0B04DE19
            ;;

        *) return 1 ;;
    esac
}
