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

//! StageL 3 (`f656` -> `f659` `.sli3`) and StageR 3 (`f657` -> `f660` `.sri3`)
//! source normalizer, AST parser, static validator, Token-Dc codec, and inline
//! test evaluator.
//!
//! Source normalization delegates to the transpiled in-graph
//! `std/formats/stager/normalize` implementation (`stager_host_bridge`).
//! See `src/formats/stagel/docs/sl3.md` and `src/formats/stagel/docs/sr3.md`
//! for the full language and intermediate-format specifications.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

pub use ctb_formats_dcdata::stagel3::{
    ast, dc_tokens, eval, parser, seed_linker, stager_host_bridge, validator,
};
pub mod rust_codegen;
pub mod stager_codegen;
pub mod wasm_codegen;

/// Returns `true` iff `b` belongs to the 32-character StageL 3 intermediate
/// alphabet (`A-Z`, `/`, `:`, `' '`, `'\n'`, `'"'`, `'.'`).
#[must_use]
pub const fn is_sli3_byte(b: u8) -> bool {
    matches!(b, b'A'..=b'Z' | b'/' | b':' | b' ' | b'\n' | b'"' | b'.')
}

/// Decodes the normalized interior bytes (between opening `"` and closing `"`)
/// of a `.sli3` `B"..."` or `.sri3` `"..."` literal back into raw payload bytes.
///
/// # Errors
/// Returns an error if the normalized body contains malformed `/` escapes or
/// bytes outside the 32-character intermediate alphabet.
pub fn decode_sli3_byte_literal_body(body: &[u8]) -> Result<Vec<u8>> {
    let (ok, out) = stager_host_bridge::decode_sri3_body(body);
    if !ok {
        bail!(
            "Invalid normalized byte literal body: {}",
            String::from_utf8_lossy(&out)
        );
    }
    Ok(out.to_vec())
}

/// Normalizes StageL 3 (`.sl3` -> `.sli3`) source bytes into the 32-character
/// StageL 3 intermediate alphabet (`A-Z`, `/`, `:`, space, newline, `"`, `.`).
///
/// # Errors
/// Returns an error if disallowed bytes, bare StageR `"..."` literals, or
/// malformed/unclosed literals appear outside comments.
pub fn normalize(input: &[u8]) -> Result<Vec<u8>> {
    let (ok, out) = stager_host_bridge::normalize_sl3(input);
    if !ok {
        bail!(
            "StageL 3 normalization failed: {}",
            String::from_utf8_lossy(&out)
        );
    }
    Ok(out.to_vec())
}

/// Normalizes StageR 3 (`.sr3` -> `.sri3`) source bytes (including bare `"..."`
/// Dcts string literals) into the 32-character intermediate alphabet.
///
/// # Errors
/// Returns an error if `input` is invalid UTF-8 (for StageR `"..."` Dcts
/// literals) or contains disallowed bytes or malformed literals.
pub fn normalize_stager3(input: &[u8]) -> Result<Vec<u8>> {
    let _ = std::str::from_utf8(input)
        .context("StageR 3 source must be valid UTF-8")?;
    let (ok, out) = stager_host_bridge::normalize_sr3(input);
    if !ok {
        bail!(
            "StageR 3 normalization failed: {}",
            String::from_utf8_lossy(&out)
        );
    }
    Ok(out.to_vec())
}

#[cfg(test)]
#[allow(
    clippy::panic,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::unwrap_in_result,
    clippy::panic_in_result_fn,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Standard repository test boilerplate"
)]
mod tests {
    use super::*;
    use crate::get_stagel_data;

    #[crate::ctb_test]
    fn test_normalize_sl3_fixtures() {
        let input = get_stagel_data("fixtures/sl3/input.sl3")
            .unwrap_or_else(|| panic!("Failed to load fixtures/sl3/input.sl3"));
        let expected = get_stagel_data("fixtures/sl3/output.sli3")
            .unwrap_or_else(|| {
                panic!("Failed to load fixtures/sl3/output.sli3")
            });

        let normalized = normalize(&input).unwrap();
        assert!(
            normalized.iter().copied().all(is_sli3_byte),
            "Every normalized .sli3 byte must belong to the 32-character StageL 3 alphabet"
        );
        assert_eq!(
            String::from_utf8_lossy(&normalized),
            String::from_utf8_lossy(&expected)
        );
    }

    #[crate::ctb_test]
    fn test_normalize_sr3_fixtures() {
        let input = get_stagel_data("fixtures/sr3/input.sr3")
            .unwrap_or_else(|| panic!("Failed to load fixtures/sr3/input.sr3"));
        let expected = get_stagel_data("fixtures/sr3/output.sri3")
            .unwrap_or_else(|| {
                panic!("Failed to load fixtures/sr3/output.sri3")
            });

        let normalized = normalize_stager3(&input).unwrap();
        assert!(
            normalized.iter().copied().all(is_sli3_byte),
            "Every normalized .sri3 byte must belong to the 32-character intermediate alphabet"
        );
        assert_eq!(
            String::from_utf8_lossy(&normalized),
            String::from_utf8_lossy(&expected)
        );
    }

    #[crate::ctb_test]
    fn test_normalize_comments_braces_semicolons_and_alphabet() -> Result<()> {
        let src = b": Line 1 comment with \"quotes\", braces {}, and 42!\r\n  :\r\nv/u32/id u32/x :: do u32/x; }\n";
        let norm = normalize(src)?;
        assert!(norm.iter().copied().all(is_sli3_byte));
        let text = std::str::from_utf8(&norm)?;
        // Line 1 comment quotes must be escaped as `:CHAR:DE:`, never raw `"`
        assert!(!text.lines().next().unwrap().contains('"'));
        // Bare `:` comment on line 2 preserved
        assert_eq!(text.lines().nth(1), Some("  :"));
        // `;` -> `.` and `}` -> `::`
        assert_eq!(
            text.lines().nth(2),
            Some("V/UN:D:N:C:/ID UN:D:N:C:/X :: DO UN:D:N:C:/X. ::")
        );
        // Opening `{` outside comments/literals is rejected
        assert!(normalize(b"v/void/bad { ::\n").is_err());
        // Signed negative typed numbers (`i32:-2147483648`) encode `-` as `N:M:`,
        // whereas hyphens in identifiers (`foo-bar`) remain disallowed.
        let signed = normalize(b"i32:-2147483648.\n")?;
        assert!(signed.iter().copied().all(is_sli3_byte));
        assert_eq!(
            std::str::from_utf8(&signed)?,
            "IN:D:N:C::N:M:N:C:N:B:N:E:N:H:N:E:N:I:N:D:N:G:N:E:N:I:.\n"
        );
        assert!(normalize(b"v/u32/foo-bar :: u32:0.\n").is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_normalize_bytes_and_dcts_literals_preserve_semantics() -> Result<()>
    {
        // Removed `t"..."` letters literals must be rejected in both StageL 3 and StageR 3
        assert!(normalize(b"t\"abc\"").is_err());
        assert!(normalize_stager3(b"t\"abc\"").is_err());

        // `b"..."` preserves lowercase vs uppercase payload bytes losslessly!
        let b_src = b"b\"Abc/0/x1a/x5c/n/\"//\"";
        let b_norm = normalize(b_src)?;
        assert!(b_norm.iter().copied().all(is_sli3_byte));
        assert_eq!(
            std::str::from_utf8(&b_norm)?,
            "B\"A/XGC/XGD/XAA/XBK/XFM/N/\"//\""
        );
        // Strip `B"` and `"` and verify exact byte round-trip
        let body = &b_norm[2..b_norm.len() - 1];
        let decoded = decode_sli3_byte_literal_body(body)?;
        assert_eq!(
            decoded,
            vec![b'A', b'b', b'c', 0x00, 0x1A, 0x5C, b'\n', b'"', b'/']
        );

        // Bare `"..."` is rejected in StageL 3 and accepted in StageR 3 (preserving `@256@` and UTF-8)
        assert!(normalize(b"\"hello @256@\"").is_err());
        let sr_norm = normalize_stager3("s/x \"Hi @256@!\".\n".as_bytes())?;
        assert!(sr_norm.iter().copied().all(is_sli3_byte));
        let q_start = sr_norm.iter().position(|&c| c == b'"').unwrap();
        let q_end = sr_norm.iter().rposition(|&c| c == b'"').unwrap();
        let sr_decoded =
            decode_sli3_byte_literal_body(&sr_norm[q_start + 1..q_end])?;
        assert_eq!(std::str::from_utf8(&sr_decoded)?, "Hi @256@!");

        // StageR 3 `?` trailing error-propagation alias normalizes to `/`,
        // while StageL 3 and non-trailing `?` forms are rejected!
        assert!(normalize(b"add? /x /y.\n").is_err());
        let sr_q =
            normalize_stager3(b"add? /x get? /xs /idx;\ndo? /optVar? }\n")?;
        let sr_slash =
            normalize_stager3(b"add/ /x get/ /xs /idx.\ndo/ /optVar/ ::\n")?;
        assert_eq!(sr_q, sr_slash);
        assert!(normalize_stager3(b"?bad.\n").is_err());
        assert!(normalize_stager3(b"foo?bar.\n").is_err());
        assert!(normalize_stager3(b"u32?:1.\n").is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_normalize_sr3_protects_dcts_strings_paths_and_comments()
    -> Result<()> {
        let src = concat!(
            ": \"quoted\"; } inside s/comment dcs/comment\n",
            "const s/empty \"\".\n",
            "const s/msg \"Hi @256@ /\" // /n; } café\".\n",
            "const dcs/key dcsFromS \"abc\".\n",
        );
        let norm = normalize_stager3(src.as_bytes())?;
        assert!(
            norm.iter().copied().all(is_sli3_byte),
            "normalized .sri3 bytes must stay strictly within the 32-char alphabet"
        );
        let norm_str = std::str::from_utf8(&norm)?;
        let lines: Vec<&str> = norm_str.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(!lines[0].contains('"'));
        assert!(lines[0].contains(":CHAR:"));
        assert!(lines[0].ends_with("S/COMMENT DCS/COMMENT"));
        assert_eq!(lines[1], "CONST S/EMPTY \"\".");
        assert!(lines[2].starts_with("CONST S/MSG \""));
        let msg_start = lines[2].find('"').unwrap();
        let msg_end = lines[2].rfind('"').unwrap();
        let decoded = decode_sli3_byte_literal_body(
            &lines[2].as_bytes()[msg_start + 1..msg_end],
        )?;
        assert_eq!(std::str::from_utf8(&decoded)?, "Hi @256@ \" / \n; } café");
        assert_eq!(lines[3], "CONST DCS/KEY DCSFROMS \"/XGB/XGC/XGD\".");

        // StageL 3 normalizer rejects bare `""` and `"..."` Dcts literals,
        // and StageR 3 rejects unclosed quotes or invalid escape `/q`.
        assert!(normalize(b"\"\"").is_err());
        assert!(normalize_stager3(b"\"unclosed").is_err());
        assert!(normalize_stager3(b"\"bad /q escape\"").is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_stagel3_public_stager3_api_integration() -> Result<()> {
        let program = r#"ns demo/api.

pub brand u64/meter.
pub type u64/nonZeroU64.
pub struct spanVal: u64/start u64/spanLen.
pub enum tag:
    :unit.
    dcs/named.

pub v/result/nonZeroU64/nz u64/n
    if eq /n u64:0
        result/nonZeroU64:err error:parseFailure.
    else
        result/nonZeroU64:ok wrap nonZeroU64: /n.

pub v/u64/readNonZero nonZeroU64/nzVal } unwrap /nzVal.

pub v/result/b/roundtripCheck dc/inDc
    test runs sr3 end to end
        in dc:256
        out result/b:ok true
    const meter/m wrap meter: u64:7.
    const spanVal/sp structNew spanVal: start: unwrap /m } spanLen: u64:2 }.
    const nonZeroU64/nzVal nz? u64:3.
    const dcs/txt dcsFromS "hi".
    const tag/t tag:named /txt.
    const u64/nval
        match /t
            case unit: u64:0.
            case named dcs/inner: len /inner.
    const b/ok1 eq /inDc dc:256.
    const b/ok2 eq readNonZero /nzVal } u64:3.
    const b/ok3 eq /nval u64:2.
    const b/ok4 eq field /sp start: } u64:7.
    result/b:ok and /ok1 and /ok2 and /ok3 /ok4.
"#;
        // 1. Parse, Token-Dc encode/decode, and re-parse through stagel3::dc_tokens
        let tokens1 = dc_tokens::sr3_to_dc_tokens(program)?;
        let text1 = dc_tokens::dc_tokens_to_sr3(&tokens1)?;
        let tokens2 = dc_tokens::sr3_to_dc_tokens(&text1)?;
        assert_eq!(tokens1, tokens2);

        // 2. Direct validator + evaluator entry points
        let (ws_ok, ws_err) = stager_host_bridge::validate_workspace(
            &[(
                true,
                std::sync::Arc::from(&b"demo/api.sr3"[..]),
                std::sync::Arc::from(program.as_bytes()),
            )],
            true,
        );
        assert!(ws_ok, "{}", String::from_utf8_lossy(&ws_err));
        let report = eval::run_sr3_module_inline_tests(program)?;
        assert_eq!(report.ensure_all_passed()?, 1);

        // 3. Seed-graph workspace & single-file evaluation via stagel3::seed_linker
        let sg = ctb_formats_dcdata::SeedGraphIndex::shared()?;
        let sg_report =
            seed_linker::eval_sr3_inline_tests_with_seed_graph(program, sg)?;
        assert_eq!(sg_report.ensure_all_passed()?, 1);

        let caller = r#"ns demo/caller.
use demo/api: nonZeroU64 nz readNonZero }.

pub v/result/u64/doubleNz u64/x
    test uses opaque type across module boundary
        in u64:9
        out result/u64:ok u64:18
    const nonZeroU64/nzVal nz? /x.
    const u64/raw readNonZero /nzVal.
    mul /raw u64:2.
"#;
        let ws_report =
            seed_linker::eval_stager_workspace_inline_tests_with_seed_graph(
                &[
                    validator::ModuleInput {
                        source_path: Some("demo/api.sr3"),
                        source: program,
                    },
                    validator::ModuleInput {
                        source_path: Some("demo/caller.sr3"),
                        source: caller,
                    },
                ],
                sg,
            )?;
        assert_eq!(ws_report.ensure_all_passed()?, 2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_sl3_fixture_parses_validates_roundtrips_and_runs_tests()
    -> Result<()> {
        let src = include_str!("fixtures/sl3/input.sl3");
        let sg = ctb_formats_dcdata::SeedGraphIndex::shared()?;
        let _ws =
            seed_linker::parse_and_validate_module_with_seed_graph(src, sg)?;

        let tokens1 = seed_linker::sl3_to_dc_tokens_with_seed_graph(src, sg)?;
        let text1 = dc_tokens::dc_tokens_to_sl3(&tokens1)?;
        let tokens2 =
            seed_linker::sl3_to_dc_tokens_with_seed_graph(&text1, sg)?;
        let text2 = dc_tokens::dc_tokens_to_sl3(&tokens2)?;
        assert_eq!(text1, text2);
        let tokens3 =
            seed_linker::sl3_to_dc_tokens_with_seed_graph(&text2, sg)?;
        assert_eq!(tokens2, tokens3);

        let report =
            seed_linker::eval_sl3_inline_tests_with_seed_graph(src, sg)?;
        assert_eq!(report.ensure_all_passed()?, 13);
        let roundtrip_report =
            seed_linker::eval_sl3_inline_tests_with_seed_graph(&text1, sg)?;
        assert_eq!(roundtrip_report.ensure_all_passed()?, 13);

        // Inline anonymous routine calls are gated out of the StageL 3 ASCII parser.
        assert!(
            parser::parse_module("v/u32/f :: v/u32 u32/x :: /x :: u32:1.\n")
                .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_sr3_fixture_parses_validates_roundtrips_and_runs_tests()
    -> Result<()> {
        let src = include_str!("fixtures/sr3/input.sr3");
        let (ws_ok, ws_err) = stager_host_bridge::validate_workspace(
            &[(
                false,
                std::sync::Arc::from(&b""[..]),
                std::sync::Arc::from(src.as_bytes()),
            )],
            true,
        );
        assert!(ws_ok, "{}", String::from_utf8_lossy(&ws_err));

        let tokens1 = dc_tokens::sr3_to_dc_tokens(src)?;
        let text1 = dc_tokens::dc_tokens_to_sr3(&tokens1)?;
        let tokens2 = dc_tokens::sr3_to_dc_tokens(&text1)?;
        assert_eq!(tokens1, tokens2);

        let report = eval::run_sr3_module_inline_tests(src)?;
        assert_eq!(report.ensure_all_passed()?, 9);

        let sg = ctb_formats_dcdata::SeedGraphIndex::shared()?;
        let sg_report =
            seed_linker::eval_sr3_inline_tests_with_seed_graph(src, sg)?;
        assert_eq!(sg_report.ensure_all_passed()?, 9);

        // Multi-line inline anonymous routine calls in StageR 3 must indent body +8 and closing "}" +4.
        assert!(
            dc_tokens::sr3_to_dc_tokens(
                "v/void/bad\n    let u32/acc u32:0.\n    v/void u32/d }\n        set /acc wrapAdd /acc /d.\n    } u32:5.\n"
            )
            .is_err()
        );
        assert!(
            dc_tokens::sr3_to_dc_tokens(
                "v/void/badCloser\n    let u32/acc u32:0.\n    v/void u32/d }\n            set /acc wrapAdd /acc /d.\n    } u32:5.\n"
            )
            .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_sl3_and_sr3_allow_contextual_identifiers_and_reject_collisions()
    -> Result<()> {
        let sr3_program = r#"ns demo/idents.

pub struct rec: u64/in u64/out u64/s u64/b u64/len u64/type u64/error.
pub enum tag:
    :in.
    u64/out.
    s/error.

pub v/u64/useFields u64/in u64/out u64/s u64/b u64/len u64/type u64/error
    test checks contextual identifiers in bindings fields and variants
        in u64:1 u64:2 u64:3 u64:4 u64:5 u64:6 u64:7
        out u64:30
    const rec/r structNew rec:
        in: /in
        out: /out
        s: /s
        b: /b
        len: /len
        type: /type
        error: /error
    }.
    const tag/t tag:out field /r in:.
    const u64/v
        match /t
            case in: u64:0.
            case out u64/x: wrapAdd /x u64:2.
            case error s/txt: byteLen /txt.
    wrapAdd /v wrapAdd field /r type: } wrapAdd field /r error: } wrapAdd field /r len: } wrapAdd field /r b: } wrapAdd field /r s: } field /r out:.
"#;
        let tokens1 = dc_tokens::sr3_to_dc_tokens(sr3_program)?;
        let text1 = dc_tokens::dc_tokens_to_sr3(&tokens1)?;
        let tokens2 = dc_tokens::sr3_to_dc_tokens(&text1)?;
        assert_eq!(tokens1, tokens2);
        let report = eval::run_sr3_module_inline_tests(sr3_program)?;
        assert_eq!(report.ensure_all_passed()?, 1);

        let sl3_program = r#"struct rec: u32 u32 u32.
struct boxU32: u32.
v/u32/b u32/x } /x.
v/u32/useIdents u32/in u32/out u32/len u32/type u32/error
    test allows non-type words in StageL 3
        in u32:1 u32:2 u32:3 u32:4 u32:5
        out u32:20
    const rec/r structNew rec: /in /out /len }.
    const boxU32/wrap structNew boxU32: b /error } }.
    add field /r u32:0 } add field /r u32:1 } add field /r u32:2 } add field /wrap u32:0 } add /type /error.
"#;
        let sl3_parsed = parser::parse_module(sl3_program)?;
        let _sl3_validated = validator::validate_module(&sl3_parsed)?;
        let sl3_rep = super::eval::run_module_inline_tests(sl3_program)?;
        assert_eq!(sl3_rep.ensure_all_passed()?, 1);

        let sl3_in_routine = r#"v/u32/in u32/out
    test allows routines named after test keywords
        in u32:4
        out u32:4.
    /out.
"#;
        let in_rep = super::eval::run_module_inline_tests(sl3_in_routine)?;
        assert_eq!(in_rep.ensure_all_passed()?, 1);

        // Built-in type keywords (unified StageL 3 ⊂ StageR 3) must be rejected on type decls
        assert!(dc_tokens::sr3_to_dc_tokens("brand u64/i32.\n").is_err());
        assert!(dc_tokens::sr3_to_dc_tokens("type u64/s.\n").is_err());
        assert!(dc_tokens::sr3_to_dc_tokens("struct option: u64/x.\n").is_err());
        assert!(dc_tokens::sr3_to_dc_tokens("enum result: :unit.\n").is_err());
        assert!(parser::parse_module("struct s: u32.\n").is_err());
        assert!(parser::parse_module("struct option: u32.\n").is_err());
        assert!(parser::parse_module("struct U32: u32.\n").is_err());

        // Built-in head forms and verbs (unified StageL 3 ⊂ StageR 3) must be rejected as routine names
        assert!(dc_tokens::sr3_to_dc_tokens("v/u64/if u64/x :: /x.\n").is_err());
        assert!(dc_tokens::sr3_to_dc_tokens("v/u64/add u64/x :: /x.\n").is_err());
        assert!(
            dc_tokens::sr3_to_dc_tokens("v/u64/match u64/x :: /x.\n").is_err()
        );
        assert!(
            dc_tokens::sr3_to_dc_tokens("v/u64/fault u64/x :: /x.\n").is_err()
        );
        assert!(dc_tokens::sr3_to_dc_tokens("v/u64/rem u64/x :: /x.\n").is_err());
        assert!(
            dc_tokens::sr3_to_dc_tokens("v/u64/bitcast u64/x :: /x.\n").is_err()
        );
        assert!(parser::parse_module("v/u32/add u32/x :: /x.\n").is_err());
        assert!(parser::parse_module("v/u32/ADD u32/x :: /x.\n").is_err());
        assert!(
            parser::parse_module("v/u32/requestCapability u32/x :: /x.\n")
                .is_err()
        );
        assert!(parser::parse_module("v/u32/match u32/x :: /x.\n").is_err());
        assert!(parser::parse_module("v/u32/makeRat u32/x :: /x.\n").is_err());
        assert!(parser::parse_module("v/u32/explode u32/x :: /x.\n").is_err());
        assert!(
            parser::parse_module(
                "ns std/bytes.\npub v/l/u8/explode l/u8/x } /x.\n"
            )
            .is_ok()
        );
        assert!(
            dc_tokens::sr3_to_dc_tokens(
                "ns std/bytes.\npub v/l/u8/explode l/u8/x :: /x.\n"
            )
            .is_err()
        );
        Ok(())
    }
}
