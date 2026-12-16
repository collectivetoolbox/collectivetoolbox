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

//! Strict column-bounded `.sl3` and `.sr3` canonical source formatter via Token-Dc roundtripping.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Maximum permitted line length (in Unicode scalar columns) for `.sl3` and `.sr3`.
pub const MAX_STAGEL_LINE_COLS: usize = 70;

/// Renders a StageL 3 `Module` AST into canonical `.sl3` source text via the
/// transpiled `std/formats/stager/format` implementation.
pub fn format_module_to_sl3(module: &Module) -> Result<String> {
    let toks = encode_module_to_dc_tokens(module)?;
    dc_tokens_to_sl3(&toks)
}

/// Renders a StageL 3 `Module` AST and strictly enforces the `<= 70`-column,
/// 4-space-indent, and mandatory-blank-line-before-verb formatting rules.
pub fn format_module_to_sl3_strict(module: &Module) -> Result<String> {
    let toks = encode_module_to_dc_tokens(module)?;
    let dctf = encode_dc_chars_to_dctf(&toks);
    let (ok, bytes) =
        stager_host_bridge::format_module_dc_tokens(&dctf, false, true);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Formatted .sl3 is not valid UTF-8")
}

/// Parses and strictly formats standalone StageL 3 `.sl3` source to `<= 70`
/// columns (splitting overlong byte literals into `concat` chains).
pub fn format_sl3_source_strict(source: &str) -> Result<String> {
    let (ok, bytes) =
        stager_host_bridge::format_source(source.as_bytes(), false, true);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Formatted .sl3 is not valid UTF-8")
}

/// Parses and strictly formats standalone StageR 3 `.sr3` source to `<= 70`
/// columns (splitting overlong string and byte literals into `concat` chains).
pub fn format_sr3_source_strict(source: &str) -> Result<String> {
    let (ok, bytes) =
        stager_host_bridge::format_source(source.as_bytes(), true, true);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Formatted .sr3 is not valid UTF-8")
}

/// Formats a single top-level declaration (`TopDecl`) back into canonical
/// `.sl3` source text.
pub fn format_top_decl_to_sl3(decl: &TopDecl) -> Result<String> {
    let toks = encode_top_decl_to_dc_tokens(decl)?;
    let dctf = encode_dc_chars_to_dctf(&toks);
    let (ok, bytes) =
        stager_host_bridge::format_top_decl_dc_tokens(&dctf, false);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Formatted .sl3 top-level declaration is not valid UTF-8")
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


    #[crate::ctb_test]
    fn test_strict_79_col_formatter_splits_overlong_literals_and_wraps_headers()
    {
        use crate::stagel3::eval::{
            run_module_inline_tests, run_sr3_module_inline_tests,
        };

        let sl3_src = r#"ns demo/wrap_sl3.

pub v/l/u8/longMsg u32/firstParam u32/secondParam u32/thirdParam u32/fourthParam u32/fifthParam
    test splits overlong byte literal losslessly
        in u32:1 u32:2 u32:3 u32:4 u32:5
        out b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-extra-tail-bytes!/n".
    const u32/sum wrapAdd /firstParam wrapAdd /secondParam wrapAdd /thirdParam wrapAdd /fourthParam /fifthParam.
    if eq /sum u32:15
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-extra-tail-bytes!/n".
    else
        b"short".
"#;
        let formatted_sl3 =
            format_sl3_source_strict(sl3_src).expect("strict format .sl3");
        for (idx, line) in formatted_sl3.lines().enumerate() {
            assert!(
                line.chars().count() <= MAX_STAGEL_LINE_COLS,
                "Line {} exceeded 70 cols ({}): {line}",
                idx + 1,
                line.chars().count()
            );
        }
        assert!(
            formatted_sl3.contains("concat\n") && formatted_sl3.contains("b\""),
            "Expected overlong byte literal to split into concat chain:\n{formatted_sl3}"
        );
        let formatted_sl3_2 = format_sl3_source_strict(&formatted_sl3)
            .expect("second strict format .sl3");
        assert_eq!(formatted_sl3, formatted_sl3_2, "Strict .sl3 format must be idempotent");
        let rep_sl3 =
            run_module_inline_tests(&formatted_sl3).expect("eval formatted .sl3");
        assert_eq!(rep_sl3.ensure_all_passed().expect("sl3 tests pass"), 1);

        let sr3_src = r#"ns demo/wrap_sr3.

pub v/s/longDcts u64/alphaParam u64/betaParam u64/gammaParam u64/deltaParam u64/epsilonParam
    test splits overlong dcts literal losslessly
        in u64:1 u64:2 u64:3 u64:4 u64:5
        out "Prefix @256@ middle text that is intentionally well over seventy-nine columns long with /n and /" quotes @f657@ end!".
    if eq wrapAdd /alphaParam /betaParam } u64:3
        "Prefix @256@ middle text that is intentionally well over seventy-nine columns long with /n and /" quotes @f657@ end!".
    else
        "fallback".
"#;
        let formatted_sr3 =
            format_sr3_source_strict(sr3_src).expect("strict format .sr3");
        for (idx, line) in formatted_sr3.lines().enumerate() {
            assert!(
                line.chars().count() <= MAX_STAGEL_LINE_COLS,
                "Line {} exceeded 70 cols ({}): {line}",
                idx + 1,
                line.chars().count()
            );
        }
        assert!(
            formatted_sr3.contains("concat\n") && formatted_sr3.contains("\""),
            "Expected overlong Dcts literal to split into concat chain:\n{formatted_sr3}"
        );
        let formatted_sr3_2 = format_sr3_source_strict(&formatted_sr3)
            .expect("second strict format .sr3");
        assert_eq!(formatted_sr3, formatted_sr3_2, "Strict .sr3 format must be idempotent");
        let rep_sr3 = run_sr3_module_inline_tests(&formatted_sr3)
            .expect("eval formatted .sr3");
        assert_eq!(rep_sr3.ensure_all_passed().expect("sr3 tests pass"), 1);
    }


    #[crate::ctb_test]
    fn test_multiline_if_elif_and_match_condition_indents_one_level() -> Result<()>
    {
        let sl3_src = "\
ns demo/cond_indent.

: Checks wrapped multi-line `if` and `elif` header indentation.
pub v/b/checkCondIndent l/u64/toks u64/alphaLongIdentifier
        u64/betaLongIdentifier
    if
        or
            eq len /toks } /alphaLongIdentifier
            eq len /toks } /betaLongIdentifier
        return true.
    elif
        and
            gt len /toks } /alphaLongIdentifier
            lt len /toks } /betaLongIdentifier
        return true.
    false.
";
        let sl3_fmt = format_sl3_source_strict(sl3_src)?;
        assert_eq!(sl3_fmt, sl3_src);
        assert_eq!(sl3_to_dc_tokens(&sl3_fmt)?, sl3_to_dc_tokens(sl3_src)?);

        let sr3_src = "\
ns demo/match_indent.

: Sample enum for wrapped `match` scrutinee formatting.
enum statusKind: :ready u64/code.

: Helper returning `statusKind` with a long call signature.
v/statusKind/resolveStatusKind u64/firstLongArgument
        u64/secondLongArgument
    if eq /firstLongArgument /secondLongArgument
        statusKind:ready.
    else
        statusKind:code /firstLongArgument.

: Checks wrapped multi-line `match` scrutinee indentation.
pub v/u64/checkMatchIndent u64/firstLongArgument
        u64/secondLongArgument
    match
        resolveStatusKind /firstLongArgument
            wrapAdd /secondLongArgument u64:1
        case ready: u64:0.
        case code u64/v: /v.
";
        let sr3_fmt = format_sr3_source_strict(sr3_src)?;
        assert_eq!(sr3_fmt, sr3_src);
        assert_eq!(sr3_to_dc_tokens(&sr3_fmt)?, sr3_to_dc_tokens(sr3_src)?);
        Ok(())
    }
}
