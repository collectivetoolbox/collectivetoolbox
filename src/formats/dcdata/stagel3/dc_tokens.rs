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

//! Bidirectional converter between StageL 3 AST (`.sl3`) and Token Document
//! Characters (`DcChar` stream), plus Token-Dc / `.sr3` bridge helpers backed
//! by transpiled `std/formats/stager`.
//!
//! Strips `: @dc <shorthand>` directive comments from emitted Token Dc comment
//! nodes while encoding the assigned Dc ID in each declaration's header slot,
//! and reconstructs `: @dc <shorthand>` or `pub dc/<shorthand>` when
//! decompiling Token Dcs back to source.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

mod decode;
mod encode;

use super::ast::{
    AnonRoutine, BinaryOp, Expr, Module, RoutineDecl, StageLType, TernaryOp,
    TestBlock, TopDecl, UnaryOp,
};
use super::parser::parse_module;
use super::stager_host_bridge;
use crate::DcChar;
use crate::dc::{
    DC_ADD_OP, DC_BEGIN_BLOCK_COMMENT, DC_BEGIN_BLOCK_COMMENT_NEW_LINE,
    DC_BEGIN_IDENTIFIER, DC_BEGIN_LITERAL, DC_BEGIN_SINGLE_LINE_COMMENT,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BIT_AND_OP, DC_BIT_NOT_OP,
    DC_BIT_OR_OP, DC_BIT_XOR_OP, DC_CLZ_OP, DC_CTZ_OP, DC_DIV_OP,
    DC_END_BLOCK_COMMENT, DC_END_ENCAPSULATION_BINARY, DC_END_IDENTIFIER,
    DC_END_LITERAL, DC_END_SINGLE_LINE_COMMENT, DC_EQ_OP, DC_ESCAPE,
    DC_GE_OP, DC_GT_OP, DC_LE_OP, DC_LOGICAL_AND_OP, DC_LOGICAL_NOT_OP,
    DC_LOGICAL_OR_OP, DC_LT_OP, DC_MUL_OP, DC_NE_OP, DC_NEG_OP, DC_POPCNT_OP,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_REM_OP, DC_REQUEST_HOST_CAPABILITY_OP,
    DC_ROTL_OP, DC_ROTR_OP, DC_SEQ_CONCAT_OP, DC_SEQ_GET_OP, DC_SEQ_LEN_OP,
    DC_SEQ_SLICE_OP, DC_SHL_OP, DC_SHR_OP, DC_STAGEL_BUF_EXTEND,
    DC_STAGEL_BUF_FILL, DC_STAGEL_BUF_FREEZE, DC_STAGEL_BUF_PUSH,
    DC_STAGEL_BUF_SET, DC_START_ENCAPSULATION_BINARY, DC_SUB_OP,
    DC_WRAP_ADD_OP, DC_WRAP_MUL_OP, DC_WRAP_SUB_OP,
};
use crate::syntax::{DcRole, SyntaxRuleResolver};
use ctb_utilities::format_id::FormatId;

pub(super) const UNARY_OPS: &[(UnaryOp, DcChar, DcRole)] = &[
    (UnaryOp::Neg, DC_NEG_OP, DcRole::NegOp),
    (UnaryOp::BitNot, DC_BIT_NOT_OP, DcRole::BitNotOp),
    (UnaryOp::Not, DC_LOGICAL_NOT_OP, DcRole::LogicalNotOp),
    (UnaryOp::Clz, DC_CLZ_OP, DcRole::ClzOp),
    (UnaryOp::Ctz, DC_CTZ_OP, DcRole::CtzOp),
    (UnaryOp::Popcnt, DC_POPCNT_OP, DcRole::PopcntOp),
    (UnaryOp::Len, DC_SEQ_LEN_OP, DcRole::SeqLenOp),
    (
        UnaryOp::BufFreeze,
        DC_STAGEL_BUF_FREEZE,
        DcRole::StagelBufFreeze,
    ),
    (
        UnaryOp::RequestCapability,
        DC_REQUEST_HOST_CAPABILITY_OP,
        DcRole::RequestHostCapabilityOp,
    ),
];

pub(super) const BINARY_OPS: &[(BinaryOp, DcChar, DcRole)] = &[
    (BinaryOp::Add, DC_ADD_OP, DcRole::AddOp),
    (BinaryOp::Sub, DC_SUB_OP, DcRole::SubOp),
    (BinaryOp::Mul, DC_MUL_OP, DcRole::MulOp),
    (BinaryOp::Div, DC_DIV_OP, DcRole::DivOp),
    (BinaryOp::Rem, DC_REM_OP, DcRole::RemOp),
    (BinaryOp::WrapAdd, DC_WRAP_ADD_OP, DcRole::WrapAddOp),
    (BinaryOp::WrapSub, DC_WRAP_SUB_OP, DcRole::WrapSubOp),
    (BinaryOp::WrapMul, DC_WRAP_MUL_OP, DcRole::WrapMulOp),
    (BinaryOp::BitAnd, DC_BIT_AND_OP, DcRole::BitAndOp),
    (BinaryOp::BitOr, DC_BIT_OR_OP, DcRole::BitOrOp),
    (BinaryOp::BitXor, DC_BIT_XOR_OP, DcRole::BitXorOp),
    (BinaryOp::Shl, DC_SHL_OP, DcRole::ShlOp),
    (BinaryOp::Shr, DC_SHR_OP, DcRole::ShrOp),
    (BinaryOp::Rotl, DC_ROTL_OP, DcRole::RotlOp),
    (BinaryOp::Rotr, DC_ROTR_OP, DcRole::RotrOp),
    (BinaryOp::And, DC_LOGICAL_AND_OP, DcRole::LogicalAndOp),
    (BinaryOp::Or, DC_LOGICAL_OR_OP, DcRole::LogicalOrOp),
    (BinaryOp::Eq, DC_EQ_OP, DcRole::EqOp),
    (BinaryOp::Ne, DC_NE_OP, DcRole::NeOp),
    (BinaryOp::Lt, DC_LT_OP, DcRole::LtOp),
    (BinaryOp::Le, DC_LE_OP, DcRole::LeOp),
    (BinaryOp::Gt, DC_GT_OP, DcRole::GtOp),
    (BinaryOp::Ge, DC_GE_OP, DcRole::GeOp),
    (BinaryOp::Get, DC_SEQ_GET_OP, DcRole::SeqGetOp),
    (BinaryOp::Concat, DC_SEQ_CONCAT_OP, DcRole::SeqConcatOp),
    (BinaryOp::BufFill, DC_STAGEL_BUF_FILL, DcRole::StagelBufFill),
    (BinaryOp::BufPush, DC_STAGEL_BUF_PUSH, DcRole::StagelBufPush),
    (
        BinaryOp::BufExtend,
        DC_STAGEL_BUF_EXTEND,
        DcRole::StagelBufExtend,
    ),
];

pub(super) const TERNARY_OPS: &[(TernaryOp, DcChar, DcRole)] = &[
    (TernaryOp::Slice, DC_SEQ_SLICE_OP, DcRole::SeqSliceOp),
    (TernaryOp::BufSet, DC_STAGEL_BUF_SET, DcRole::StagelBufSet),
];

fn lookup_op_dc<T: PartialEq>(
    table: &[(T, DcChar, DcRole)],
    op: &T,
) -> Result<DcChar> {
    table
        .iter()
        .find_map(|(entry_op, dc, _)| (entry_op == op).then_some(*dc))
        .context("Missing operator entry in Token-Dc table")
}

fn lookup_dc_op<T: Copy>(
    table: &[(T, DcChar, DcRole)],
    resolver: &dyn SyntaxRuleResolver,
    tok: DcChar,
) -> Option<T> {
    let tok_id = tok.to_u128();
    table.iter().find_map(|(entry_op, _, role)| {
        resolver
            .token_fills_role(tok_id, *role)
            .then_some(*entry_op)
    })
}

pub(super) fn format_dc_char_opt(fmt: FormatId) -> Result<DcChar> {
    fmt.dc_char()
        .with_context(|| format!("Missing DcChar mapping for {fmt:?}"))
}

fn encode_dc_chars_to_dctf(tokens: &[DcChar]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tokens.len().saturating_mul(4));
    for tok in tokens {
        out.extend_from_slice(&crate::dctf::encode_dctf(tok.0));
    }
    out
}

fn decode_dctf_to_dc_chars(bytes: &[u8]) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tail = bytes.get(pos..).context("DcTF slice out of bounds")?;
        let (cp, used) = crate::dctf::decode_dctf_buf(tail)
            .with_context(|| format!("Invalid DcTF at byte {pos}"))?;
        out.push(DcChar(cp));
        pos = pos.checked_add(used).context("DcTF offset overflow")?;
    }
    Ok(out)
}

/// Converts StageL 3 `.sl3` source (standalone module) into StageL Token Dcs.
pub fn sl3_to_dc_tokens(source: &str) -> Result<Vec<DcChar>> {
    let module = parse_module(source)?;
    encode_module_to_dc_tokens(&module)
}

/// Converts a StageL Token Dc stream back into reconstructed `.sl3` source.
pub fn dc_tokens_to_sl3(tokens: &[DcChar]) -> Result<String> {
    let dctf = encode_dc_chars_to_dctf(tokens);
    let (ok, bytes) =
        stager_host_bridge::format_module_dc_tokens(&dctf, false, false);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Reconstructed .sl3 is not valid UTF-8")
}

/// Converts StageR 3 `.sr3` source (standalone module) into StageR Token Dcs.
pub fn sr3_to_dc_tokens(source: &str) -> Result<Vec<DcChar>> {
    let (ok, dctf, _lines, err_utf8) =
        stager_host_bridge::parse_sr3_with_decl_lines(source.as_bytes());
    ensure!(ok, "{}", String::from_utf8_lossy(&err_utf8));
    decode_dctf_to_dc_chars(&dctf)
}

/// Converts a StageL/StageR Token Dc stream back into reconstructed `.sr3` source.
pub fn dc_tokens_to_sr3(tokens: &[DcChar]) -> Result<String> {
    let dctf = encode_dc_chars_to_dctf(tokens);
    let (ok, bytes) =
        stager_host_bridge::format_module_dc_tokens(&dctf, true, false);
    ensure!(ok, "{}", String::from_utf8_lossy(&bytes));
    String::from_utf8(bytes.to_vec())
        .context("Reconstructed .sr3 is not valid UTF-8")
}

/// Strips `Dc 246`/`Dc 247`..`Dc 248` single-line and `Dc 249`/`Dc 250`..`Dc 251`
/// block source comment frames from a Token Dc slice while preserving literal,
/// identifier, binary-encapsulation, and escaped-atom payloads verbatim.
#[must_use]
pub fn strip_comment_frames(tokens: &[DcChar]) -> Vec<DcChar> {
    fn copy_escape_seq(
        tokens: &[DcChar],
        idx: usize,
        out: &mut Vec<DcChar>,
    ) -> usize {
        if let Some(&tok) = tokens.get(idx) {
            out.push(tok);
            if let Some(&nx) = tokens.get(idx.saturating_add(1)) {
                out.push(nx);
                if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM
                    && nx == DC_ESCAPE
                    && let Some(&esc) = tokens.get(idx.saturating_add(2))
                {
                    out.push(esc);
                    return idx.saturating_add(3);
                }
                return idx.saturating_add(2);
            }
            return idx.saturating_add(1);
        }
        idx
    }

    fn skip_escape_seq(tokens: &[DcChar], idx: usize) -> usize {
        if let Some(&tok) = tokens.get(idx) {
            if let Some(&nx) = tokens.get(idx.saturating_add(1)) {
                if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM
                    && nx == DC_ESCAPE
                    && tokens.get(idx.saturating_add(2)).is_some()
                {
                    return idx.saturating_add(3);
                }
                return idx.saturating_add(2);
            }
            return idx.saturating_add(1);
        }
        idx
    }

    let mut out = Vec::with_capacity(tokens.len());
    let mut idx = 0usize;
    while let Some(&tok) = tokens.get(idx) {
        if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            idx = copy_escape_seq(tokens, idx, &mut out);
            continue;
        }
        let passthrough_close = if tok == DC_BEGIN_LITERAL {
            Some(DC_END_LITERAL)
        } else if tok == DC_BEGIN_IDENTIFIER {
            Some(DC_END_IDENTIFIER)
        } else if tok == DC_START_ENCAPSULATION_BINARY {
            Some(DC_END_ENCAPSULATION_BINARY)
        } else {
            None
        };
        if let Some(close_dc) = passthrough_close {
            out.push(tok);
            idx = idx.saturating_add(1);
            while let Some(&inner) = tokens.get(idx) {
                if inner == DC_ESCAPE || inner == DC_QUOTE_FOLLOWING_DC_AS_ATOM
                {
                    idx = copy_escape_seq(tokens, idx, &mut out);
                    continue;
                }
                out.push(inner);
                idx = idx.saturating_add(1);
                if inner == close_dc {
                    break;
                }
            }
            continue;
        }
        let comment_close = if tok == DC_BEGIN_SINGLE_LINE_COMMENT
            || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
        {
            Some(DC_END_SINGLE_LINE_COMMENT)
        } else if tok == DC_BEGIN_BLOCK_COMMENT
            || tok == DC_BEGIN_BLOCK_COMMENT_NEW_LINE
        {
            Some(DC_END_BLOCK_COMMENT)
        } else {
            None
        };
        if let Some(end_comment) = comment_close {
            idx = idx.saturating_add(1);
            while let Some(&inner) = tokens.get(idx) {
                if inner == DC_ESCAPE || inner == DC_QUOTE_FOLLOWING_DC_AS_ATOM
                {
                    idx = skip_escape_seq(tokens, idx);
                    continue;
                }
                idx = idx.saturating_add(1);
                if inner == end_comment {
                    break;
                }
            }
            continue;
        }
        out.push(tok);
        idx = idx.saturating_add(1);
    }
    out
}

/// Encodes a parsed StageL 3 `Module` AST into a canonical StageL Token Dc
/// stream matching the `em.csv` and `README-named-types.csv` syntax rules.
pub fn encode_module_to_dc_tokens(module: &Module) -> Result<Vec<DcChar>> {
    encode::encode_module_to_dc_tokens(module)
}

/// Encodes a single top-level declaration (`TopDecl`) into its standalone
/// StageL/StageR Token Dc stream for System-graph
/// `Dc 611 "Canonical decomposition"` storage.
pub fn encode_top_decl_to_dc_tokens(decl: &TopDecl) -> Result<Vec<DcChar>> {
    encode::encode_top_decl_to_dc_tokens(decl)
}

/// Encodes a routine's pure anonymous executable decomposition (`Dc 2240..2241`),
/// omitting name, visibility, doc comments, and inline test blocks, and
/// rewriting direct unshadowed outer self-calls into `Dc 599 "Self reference"`.
pub fn encode_routine_decomp_to_dc_tokens(
    r: &RoutineDecl,
) -> Result<Vec<DcChar>> {
    encode::encode_routine_decomp_to_dc_tokens(r)
}

/// Encodes non-empty routine inline test blocks into a standalone
/// `Dc 2206..2207` Token Dc stream for `Dc 1942 "Routine test suite"` storage.
pub fn encode_test_suite_to_dc_tokens(
    tests: &[TestBlock],
) -> Result<Vec<DcChar>> {
    encode::encode_test_suite_to_dc_tokens(tests)
}

/// Encodes a PSR-4 module namespace path into canonical `f229` (`File path`)
/// Token Dcs.
pub fn encode_filepath_dc_tokens(segments: &[String]) -> Result<Vec<DcChar>> {
    encode::encode_filepath_dc_tokens(segments)
}

/// Encodes a StageL 3 static type into its canonical Token Dc sequence.
pub fn encode_stagel_type_dc_tokens(ty: &StageLType) -> Result<Vec<DcChar>> {
    encode::encode_stagel_type_dc_tokens(ty)
}

/// Decodes a StageL Token Dc stream back into a `Module` AST.
pub fn decode_module_from_dc_tokens(tokens: &[DcChar]) -> Result<Module> {
    decode::decode_module_from_dc_tokens(tokens)
}

/// Decodes a non-empty stream of one or more StageL 3 Token Dc modules
/// (`Dc 2192..2193`).
pub fn decode_modules_from_dc_tokens(tokens: &[DcChar]) -> Result<Vec<Module>> {
    decode::decode_modules_from_dc_tokens(tokens)
}

/// Decodes a standalone top-level routine or constant Token Dc stream
/// (`Dc 2203..2204`, `Dc 2199`, or `Dc 2200`, optionally preceded by
/// `Dc 246`/`Dc 247..248` comments).
pub fn decode_top_decl_from_dc_tokens(tokens: &[DcChar]) -> Result<TopDecl> {
    decode_top_decl_from_dc_tokens_at_line(tokens, 1)
}

/// Decodes a standalone top-level declaration Token Dc stream, stamping
/// synthetic source spans with `line` so multiple standalone items assembled
/// into a single reconstructed module never collide on `(line, col)`.
pub fn decode_top_decl_from_dc_tokens_at_line(
    tokens: &[DcChar],
    line: usize,
) -> Result<TopDecl> {
    decode::decode_top_decl_from_dc_tokens_at_line(tokens, line)
}

/// Decodes a standalone anonymous routine (`Dc 2240..2241`) Token Dc stream.
pub fn decode_anon_routine_from_dc_tokens(
    tokens: &[DcChar],
) -> Result<AnonRoutine> {
    decode_anon_routine_from_dc_tokens_at_line(tokens, 1)
}

/// Decodes a standalone anonymous routine (`Dc 2240..2241`) Token Dc stream,
/// stamping synthetic source spans with `line`.
pub fn decode_anon_routine_from_dc_tokens_at_line(
    tokens: &[DcChar],
    line: usize,
) -> Result<AnonRoutine> {
    decode::decode_anon_routine_from_dc_tokens_at_line(tokens, line)
}

/// Decodes a standalone routine test suite (`Dc 2206..2207`) Token Dc stream.
pub fn decode_test_suite_from_dc_tokens(
    tokens: &[DcChar],
) -> Result<Vec<TestBlock>> {
    decode_test_suite_from_dc_tokens_at_line(tokens, 1)
}

/// Decodes a standalone routine test suite (`Dc 2206..2207`) Token Dc stream,
/// stamping synthetic source spans with `line`.
pub fn decode_test_suite_from_dc_tokens_at_line(
    tokens: &[DcChar],
    line: usize,
) -> Result<Vec<TestBlock>> {
    decode::decode_test_suite_from_dc_tokens_at_line(tokens, line)
}

/// Rewrites outer `DcRole::EnclosingRoutine` (`Dc 2242`, or legacy `Dc 599`)
/// call targets inside `expr` (without descending into nested or inline routine
/// bodies) back into `SymbolTarget::Ident(self_name)` for `.sl3` / `.sr3`
/// source reconstruction.
pub fn restore_outer_self_refs_in_expr(expr: &mut Expr, self_name: &str) {
    decode::restore_outer_self_refs_in_expr(expr, self_name);
}

/// Decodes a canonical `f229` (`File path`) Token Dc sequence into path
/// segments.
pub fn decode_filepath_dc_tokens(tokens: &[DcChar]) -> Result<Vec<String>> {
    decode::decode_filepath_dc_tokens(tokens)
}

/// Decodes a canonical StageL 3 static type Token Dc sequence.
pub fn decode_stagel_type_dc_tokens(tokens: &[DcChar]) -> Result<StageLType> {
    decode::decode_stagel_type_dc_tokens(tokens)
}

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
    use super::super::ast::{
        TopDecl, format_dc_shorthand, parse_dc_shorthand,
    };
    use super::super::stager_runner::validate_sr3_source;
    use super::super::validator::validate_module;
    use super::*;
    use crate::dc::{
        DC_BEGIN_CODE_BLOCK, DC_BEGIN_ENUM_DECL, DC_BEGIN_IDENTIFIER,
        DC_BEGIN_LITERAL, DC_BEGIN_MATCH, DC_BEGIN_MODULE,
        DC_BEGIN_NAMED_STRUCT_DECL, DC_BEGIN_NAMED_STRUCT_VALUE,
        DC_BEGIN_POSITIONAL_STRUCT_DECL, DC_BEGIN_POSITIONAL_STRUCT_VALUE,
        DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_CALL, DC_BEGIN_ROUTINE_DECL,
        DC_BEGIN_STAGER_MODULE, DC_BEGIN_TEST_BLOCK, DC_BEGIN_TEST_CASE,
        DC_BEGIN_TUPLE, DC_END_CODE_BLOCK, DC_END_ENUM_DECL, DC_END_IDENTIFIER,
        DC_END_LITERAL, DC_END_MATCH, DC_END_MODULE, DC_END_NAMED_STRUCT_DECL,
        DC_END_NAMED_STRUCT_VALUE, DC_END_POSITIONAL_STRUCT_DECL,
        DC_END_POSITIONAL_STRUCT_VALUE, DC_END_ROUTINE, DC_END_ROUTINE_CALL,
        DC_END_ROUTINE_DECL, DC_END_STAGER_MODULE, DC_END_TEST_BLOCK,
        DC_END_TEST_CASE, DC_END_TUPLE, DC_GET_POSITIONAL_FIELD_OP, DC_NO_OP,
        DC_TYPE_STRUCT, DC_TYPE_TUPLE, DC_WITH_POSITIONAL_FIELD_OP,
    };
    use crate::syntax::{CharTarget, default_syntax_resolver};
    use std::collections::HashSet;

    /// Verifies that every balanced container frame in a stripped Token-Dc
    /// stream closes cleanly (skipping escaped tokens and literal/identifier
    /// frames) and validates the outer module envelope against `dcdata`.
    fn assert_module_token_dc_framing_balanced(
        tokens: &[DcChar],
        is_stager: bool,
    ) {
        let resolver = default_syntax_resolver();
        let (open_mod, close_mod) = if is_stager {
            (DC_BEGIN_STAGER_MODULE, DC_END_STAGER_MODULE)
        } else {
            (DC_BEGIN_MODULE, DC_END_MODULE)
        };
        assert_eq!(tokens.first().copied(), Some(open_mod));
        assert_eq!(tokens.last().copied(), Some(close_mod));

        let stripped = strip_comment_frames(tokens);
        let mut stack: Vec<DcChar> = Vec::new();
        let pairs = [
            (open_mod, close_mod),
            (DC_BEGIN_ROUTINE_DECL, DC_END_ROUTINE_DECL),
            (DC_BEGIN_ROUTINE, DC_END_ROUTINE),
            (DC_BEGIN_ROUTINE_CALL, DC_END_ROUTINE_CALL),
            (DC_BEGIN_CODE_BLOCK, DC_END_CODE_BLOCK),
            (DC_BEGIN_TEST_BLOCK, DC_END_TEST_BLOCK),
            (DC_BEGIN_TEST_CASE, DC_END_TEST_CASE),
            (DC_BEGIN_TUPLE, DC_END_TUPLE),
            (
                DC_BEGIN_POSITIONAL_STRUCT_DECL,
                DC_END_POSITIONAL_STRUCT_DECL,
            ),
            (
                DC_BEGIN_POSITIONAL_STRUCT_VALUE,
                DC_END_POSITIONAL_STRUCT_VALUE,
            ),
            (DC_BEGIN_NAMED_STRUCT_DECL, DC_END_NAMED_STRUCT_DECL),
            (DC_BEGIN_NAMED_STRUCT_VALUE, DC_END_NAMED_STRUCT_VALUE),
            (DC_BEGIN_ENUM_DECL, DC_END_ENUM_DECL),
            (DC_BEGIN_MATCH, DC_END_MATCH),
        ];

        let mut idx = 0usize;
        while let Some(&tok) = stripped.get(idx) {
            if tok == DC_ESCAPE {
                idx = idx.saturating_add(2);
                continue;
            }
            if tok == DC_BEGIN_LITERAL || tok == DC_BEGIN_IDENTIFIER {
                let closer = if tok == DC_BEGIN_LITERAL {
                    DC_END_LITERAL
                } else {
                    DC_END_IDENTIFIER
                };
                idx = idx.saturating_add(1);
                let mut closed = false;
                while let Some(&inner) = stripped.get(idx) {
                    idx = idx.saturating_add(1);
                    if inner == DC_ESCAPE {
                        idx = idx.saturating_add(1);
                        continue;
                    }
                    if inner == closer {
                        closed = true;
                        break;
                    }
                }
                assert!(
                    closed,
                    "Unclosed {} frame in stripped Token Dc stream",
                    format_dc_shorthand(tok)
                );
                continue;
            }

            if let Some((_, closer)) = pairs.iter().find(|(o, _)| *o == tok) {
                stack.push(*closer);
            } else if pairs.iter().any(|(_, c)| *c == tok) {
                let expected = stack.pop().unwrap_or_else(|| {
                    panic!(
                        "Unexpected closer {} in stripped Token Dc stream",
                        format_dc_shorthand(tok)
                    )
                });
                assert_eq!(
                    tok,
                    expected,
                    "Mismatched closer: expected {}, got {}",
                    format_dc_shorthand(expected),
                    format_dc_shorthand(tok)
                );
            }
            idx = idx.saturating_add(1);
        }

        assert!(
            stack.is_empty(),
            "Unclosed Token Dc containers remaining: {:?}",
            stack
                .iter()
                .map(|d| format_dc_shorthand(*d))
                .collect::<Vec<_>>()
        );
        let mod_target = CharTarget::from_u128(open_mod.to_u128())
            .expect("CharTarget for module opener");
        assert!(
            resolver.resolve_rule(&mod_target).is_some(),
            "Expected Dc syntax rule for {} in seed graph",
            format_dc_shorthand(open_mod)
        );
        assert_eq!(
            resolver.closing_opener_for(close_mod.to_u128()),
            Some(&mod_target),
            "Expected {} closing opener to match {}",
            format_dc_shorthand(close_mod),
            format_dc_shorthand(open_mod)
        );
    }

    fn verify_operator_table<T: Copy + PartialEq + std::fmt::Debug>(
        table_name: &str,
        table: &[(T, DcChar, DcRole)],
        resolver: &dyn SyntaxRuleResolver,
        global_dcs: &mut HashSet<u128>,
        global_roles: &mut HashSet<DcRole>,
    ) {
        let mut seen_ops: Vec<T> = Vec::with_capacity(table.len());
        let mut seen_dcs: HashSet<u128> = HashSet::with_capacity(table.len());
        let mut seen_roles: HashSet<DcRole> =
            HashSet::with_capacity(table.len());
        for &(op, dc, role) in table {
            assert!(
                !seen_ops.contains(&op),
                "Duplicate op {op:?} in {table_name}"
            );
            seen_ops.push(op);
            assert!(
                seen_dcs.insert(dc.to_u128()),
                "Duplicate Dc {} in {table_name}",
                format_dc_shorthand(dc)
            );
            assert!(
                global_dcs.insert(dc.to_u128()),
                "Cross-table duplicate Dc {} involving {table_name}",
                format_dc_shorthand(dc)
            );
            assert!(
                seen_roles.insert(role),
                "Duplicate DcRole {role:?} in {table_name}"
            );
            assert!(
                global_roles.insert(role),
                "Cross-table duplicate DcRole {role:?} involving {table_name}"
            );
            assert!(
                resolver.token_fills_role(dc.to_u128(), role),
                "Resolver says Dc {} does not fill role {role:?} in {table_name}",
                format_dc_shorthand(dc)
            );
            assert_eq!(
                role.defining_dc(),
                Some(dc),
                "Role {role:?} defining_dc mismatch in {table_name}"
            );
            assert_eq!(
                lookup_op_dc(table, &op).unwrap(),
                dc,
                "lookup_op_dc mismatch for {op:?} in {table_name}"
            );
            assert_eq!(
                lookup_dc_op(table, resolver, dc),
                Some(op),
                "lookup_dc_op mismatch for Dc {} in {table_name}",
                format_dc_shorthand(dc)
            );
        }
    }

    #[crate::ctb_test]
    fn test_operator_tables_are_bijective_and_resolver_consistent() {
        let resolver = default_syntax_resolver();
        let mut global_dcs = HashSet::new();
        let mut global_roles = HashSet::new();
        verify_operator_table(
            "UNARY_OPS",
            UNARY_OPS,
            resolver.as_ref(),
            &mut global_dcs,
            &mut global_roles,
        );
        verify_operator_table(
            "BINARY_OPS",
            BINARY_OPS,
            resolver.as_ref(),
            &mut global_dcs,
            &mut global_roles,
        );
        verify_operator_table(
            "TERNARY_OPS",
            TERNARY_OPS,
            resolver.as_ref(),
            &mut global_dcs,
            &mut global_roles,
        );
    }

    #[crate::ctb_test]
    fn test_parser_dc_tokens_roundtrip_and_idempotence() {
        let src = r#"ns demo/codec.
: Leading module comment
const u32/baseOffset u32:10.
pub u32/publicFlag u32:7.
: @dc l9000001
pub u32/namedExport u32:42.
pub dc/256 u32/shortExport u32:99.

: Main arithmetic and syntax showcase
: @dc l9000002
pub v/u32/roundTripDemo u32/x i32/y l/u8/raw
    test smoke
        in u32:10 i32:-2 b"hi/n/t///x41/"/0"
        out u32:65.
        in u32:2147483647 i32:1 b"a"
        out fault.
    : Local bindings and literals
    let u32/acc.
    const b/flag true.
    const l/u32/items l/u32: u32:1 u32:2 u32:3 }.
    const i32/minSigned i32:-2147483648.
    const i64/minWide i64:-9223372036854775808.
    const v/u32/helper u32/n } add /n /baseOffset.
    if /flag
        set /acc /x.
        /acc.
    else
        set u32/acc u32:0.
        u32/acc.
    let buf/u8/scratch bufNew u8: u64:4.
    bufPush /scratch u8:65.
    let l/u8/frozen bufFreeze /scratch.
    let u32/extra u32:0.
    foreach u8/itemByte: /frozen
        set /extra wrapAdd /extra conv u32: /itemByte.
    if lt len /raw } u64:1 } fault nop.
    let u8/first get /raw u64:0.
    let u32/discard1 add bitcast u32: /minSigned } wrapSub u32:0 bitcast u32: /y.
    set /acc helper /acc.
    let u32/discard2 add /discard1 /acc.
    add /extra sub get /items u64:1 } u32:2.

v/void/voidRoutine u32/inputVal
    test voidCase
        in u32:1
        out
    if eq /inputVal u32:0 } fault.
"#;

        let mut module1 = parse_module(src).expect("parse_module failed");
        validate_module(&module1).expect("validate_module failed");
        // Inject an explicit empty `Expr::Block` on `voidRoutine`'s `if` else-branch so we also
        // verify empty `2213..2214` Token-Dc blocks normalize cleanly to `DC_NO_OP` on decode.
        if let Some(TopDecl::Routine(vr)) = module1.items.last_mut()
            && let Expr::Block { stmts, .. } = &mut vr.body
            && let Some(crate::stagel3::ast::BlockItem::Expr(Expr::If { else_branch, span, .. })) =
                stmts.first_mut()
        {
            **else_branch = Expr::Block {
                stmts: Vec::new(),
                span: *span,
            };
        }

        let tokens1 =
            encode_module_to_dc_tokens(&module1).expect("encode to dc tokens");
        assert_module_token_dc_framing_balanced(&tokens1, false);
        assert!(
            tokens1.contains(&DC_NO_OP),
            "Expected DC_NO_OP in tokens1 for explicit 'nop'"
        );
        assert!(
            tokens1
                .windows(2)
                .any(|w| w == [DC_BEGIN_CODE_BLOCK, DC_END_CODE_BLOCK]),
            "Expected empty 2213..2214 block in tokens1 from 'do ::'"
        );

        // ': @dc l...' directives MUST be stripped from emitted comment frames.
        let mut i = 0usize;
        while let Some(&tok) = tokens1.get(i) {
            if tok == DC_BEGIN_SINGLE_LINE_COMMENT
                || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
            {
                let mut inner_bytes = Vec::new();
                i = i.saturating_add(1);
                while i < tokens1.len()
                    && tokens1[i] != DC_END_SINGLE_LINE_COMMENT
                {
                    if let Some(ch) = u32::try_from(tokens1[i].to_u128())
                        .ok()
                        .and_then(char::from_u32)
                    {
                        inner_bytes.push(ch);
                    }
                    i = i.saturating_add(1);
                }
                let comment_txt: String = inner_bytes.into_iter().collect();
                assert!(
                    !comment_txt.contains("@dc"),
                    "Comment frame unexpectedly leaked '@dc' directive: {comment_txt:?}"
                );
            }
            i = i.saturating_add(1);
        }

        // Decoding restores AtomDc -> ': @dc l...' and 'pub dc/256', preserves
        // omitted vs explicit value-ref / set types, and normalizes empty 2213..2214 to 'nop'.
        let formatted1 =
            dc_tokens_to_sl3(&tokens1).expect("decode dc tokens to sl3");
        assert!(formatted1.contains(": @dc l9000001"));
        assert!(formatted1.contains(": @dc l9000002"));
        assert!(formatted1.contains("pub dc/256 u32/shortExport u32:99."));
        assert!(formatted1.contains(r#"b"hi/n/t//A/"/0""#));
        assert!(formatted1.contains("i32:-2147483648"));
        assert!(formatted1.contains("i64:-9223372036854775808"));
        assert!(formatted1.contains(": Leading module comment"));
        assert!(formatted1.contains("voidRoutine"));
        assert!(formatted1.contains("set /acc /x."));
        assert!(formatted1.contains("set u32/acc u32:0."));
        assert!(formatted1.contains("if eq /inputVal u32:0 } fault."));

        // Re-encoding normalized text produces DC_NO_OP for both 'nop' sites and is idempotent thereafter.
        let tokens2 = sl3_to_dc_tokens(&formatted1).expect("re-encode failed");
        assert_module_token_dc_framing_balanced(&tokens2, false);
        assert!(
            !tokens2
                .windows(2)
                .any(|w| w == [DC_BEGIN_CODE_BLOCK, DC_END_CODE_BLOCK]),
            "Empty 2213..2214 should normalize to DC_NO_OP after dc_tokens_to_sl3"
        );
        let formatted2 = dc_tokens_to_sl3(&tokens2).expect("re-decode failed");
        assert_eq!(formatted1, formatted2, "Formatted .sl3 is not idempotent");
        let tokens3 =
            sl3_to_dc_tokens(&formatted2).expect("third encode failed");
        assert_eq!(
            strip_comment_frames(&tokens2),
            strip_comment_frames(&tokens3),
            "Token Dc stream is not idempotent across round-trips"
        );

        let decoded =
            decode_module_from_dc_tokens(&tokens2).expect("decode AST");
        let formatted_ast = format_module_to_sl3(&decoded).expect("format AST");
        assert_eq!(formatted1, formatted_ast);

        // Check DC preservation on AST items directly.
        let dcs: Vec<_> = decoded
            .items
            .iter()
            .filter_map(|it| match it {
                TopDecl::Struct(s) => s.dc_id,
                TopDecl::Value(v) => v.dc_id,
                TopDecl::Routine(r) => r.dc_id,
                TopDecl::Comment(_) => None,
            })
            .collect();
        assert_eq!(
            dcs,
            vec![
                parse_dc_shorthand("l9000001").unwrap(),
                parse_dc_shorthand("256").unwrap(),
                parse_dc_shorthand("l9000002").unwrap(),
            ]
        );
    }

    #[crate::ctb_test]
    fn test_tuples_and_positional_structs_token_dc_roundtrip() {
        let src = r#"ns demo/shapes.

: @dc l9000111
pub struct point: i32 i32.

: @dc l9000112
pub struct treeNode:
    point.
    l/treeNode.

pub tup: }/UNIT tupNew: }.
pub point/ORIGIN structNew point: i32:0 i32:0 }.

pub v/tup: i32 b l/u8 }/step point/p
    let tup: i32 }/single tupNew: field /p u32:0 } }.
    const point/moved with /p u32:1 add field /single u32:0 } i32:5.
    const treeNode/root structNew treeNode: /moved l/treeNode: } }.
    tupNew: field field /root u32:0 } u32:1 } eq /moved /ORIGIN } b"ok" }.
"#;
        let tokens1 = sl3_to_dc_tokens(src).expect("encode tuples/structs");
        assert_module_token_dc_framing_balanced(&tokens1, false);
        assert!(tokens1.contains(&DC_BEGIN_POSITIONAL_STRUCT_DECL));
        assert!(tokens1.contains(&DC_END_POSITIONAL_STRUCT_DECL));
        assert!(tokens1.contains(&DC_TYPE_TUPLE));
        assert!(tokens1.contains(&DC_TYPE_STRUCT));
        assert!(tokens1.contains(&DC_BEGIN_TUPLE));
        assert!(tokens1.contains(&DC_END_TUPLE));
        assert!(tokens1.contains(&DC_BEGIN_POSITIONAL_STRUCT_VALUE));
        assert!(tokens1.contains(&DC_END_POSITIONAL_STRUCT_VALUE));
        assert!(tokens1.contains(&DC_GET_POSITIONAL_FIELD_OP));
        assert!(tokens1.contains(&DC_WITH_POSITIONAL_FIELD_OP));

        let formatted1 = dc_tokens_to_sl3(&tokens1).expect("decode to sl3");
        let tokens2 = sl3_to_dc_tokens(&formatted1).expect("re-encode");
        assert_module_token_dc_framing_balanced(&tokens2, false);
        let formatted2 = dc_tokens_to_sl3(&tokens2).expect("re-decode");
        assert_eq!(formatted1, formatted2);
        assert_eq!(
            strip_comment_frames(&tokens1),
            strip_comment_frames(&tokens2)
        );
    }

    #[crate::ctb_test]
    fn test_sr3_parser_and_token_dc_roundtrip() {
        let roundtrip_src = r#": StageR 3 comprehensive syntax & Token-Dc codec roundtrip
ns std/sr3demo.

pub brand i32/meter.
type u64/opaqueId.

pub struct point:
    i32/x.
    i32/y.

struct inlinePair: s/label dcs/key.

pub enum choice:
    :empty.
    point/pt.

enum inlineTag: :noneVal i128/big.

pub enum neverTag: }.

pub i128/WIDE_CONST i128:-123456789012345678901234567890.
const dc/ATOM_CONST dc:256.
const dc/FMT_CONST dc:f657.
const s/EMPTY_STR "".
const s/DCTS_STR "Hi @256@ /" // /n".

v/never/absurd neverTag/n } match /n }.

pub v/result/i32/exerciseOps i32/a i32/rhs
    test checks roundtrip ops
        in i32:4 i32:2
        out result/i32:ok i32:6
    const meter/m wrap meter: /a.
    const i32/unw unwrap /m.
    const point/p structNew point: x: /unw y: /rhs }.
    const point/p2 with /p x: field /p y:.
    const dcs/k dcsFromS "k".
    const inlinePair/ip structNew inlinePair: label: sFromDcs /k } key: /k }.
    const u64/blen byteLen field /ip label:.
    const dc/rd dcFromU128 u128FromDc /ATOM_CONST.
    const option/dc/missing option/dc:none.
    const option/dc/present option/dc:some /FMT_CONST.
    const b/chk1 and eq /rd /ATOM_CONST } and isSome /present } isNone /missing.
    const choice/c choice:empty.
    const choice/c2 choice:pt /p2.
    const result/rat/r makeRat int:123456789012345678901234567890 int:-4.
    const i32/m1 neg? shl? shr? /unw u32:1 } u32:1.
    const i32/m2 truncRem? mod? /m1 /rhs } /rhs.
    const result/i32/fin okOr get l/i32: i32:1 i32:2 } u64:0 } error:parseFailure.
    const i32/finUnw unwrapOr /fin i32:0.
    const option/l/i32/sl slice l/i32: i32:1 i32:2 } u64:0 u64:1.
    const l/s/parts explode ":" "a:b".
    const s/joined implode ":" /parts.
    const b/bok and isOk /fin } isErr result/i32:err error:overflow.
    let buf/i32/scratch bufNew i32: u64:2.
    const result/void/bw bufSet /scratch u64:0 /m2.
    const i32/matched
        match /c2
            case empty: i32:0.
            case pt point/inner: field /inner x:.
    const i32/errVal
        match error:invalidEncoding
            case overflow: i32:1.
            case divisionByZero: i32:2.
            case outOfBounds: i32:3.
            case invalidEncoding: i32:4.
            case numberOutsideDcRange: i32:5.
            case unexpectedNone: i32:6.
            case frozenBuffer: i32:7.
            else i32:8.
    const result/i32/tailCheck
        if or /chk1 /bok
            result/i32:ok /matched.
        else
            result/i32:err error:unexpectedNone.
    const i32/finv
        v/result/i32? }
                const i32/tcVal /tailCheck?.
                result/i32:ok add? /tcVal conv? i32: int:5.
            }.
    result/i32:ok add? add? /finv /finUnw } /errVal.
"#;
        let tokens1 = sr3_to_dc_tokens(roundtrip_src)
            .expect("encode StageR 3 module to Token Dcs");
        assert_module_token_dc_framing_balanced(&tokens1, true);
        let formatted1 =
            dc_tokens_to_sr3(&tokens1).expect("decode Token Dcs to .sr3");
        validate_sr3_source(&formatted1).expect("validate formatted .sr3");
        let tokens2 = sr3_to_dc_tokens(&formatted1)
            .expect("re-encode formatted .sr3 to Token Dcs");
        assert_module_token_dc_framing_balanced(&tokens2, true);
        let formatted2 =
            dc_tokens_to_sr3(&tokens2).expect("re-decode Token Dcs to .sr3");
        assert_eq!(formatted1, formatted2);
        assert_eq!(
            strip_comment_frames(&tokens1),
            strip_comment_frames(&tokens2)
        );
        // Confirm all distinct error tags and literals survive formatting.
        assert!(formatted1.contains("dc:256"));
        assert!(formatted1.contains("dc:f657"));
        assert!(formatted1.contains("\"\""));
        assert!(formatted1.contains("\"Hi @256@ /\" // /n\""));
        assert!(formatted1.contains("brand i32/meter."));
        assert!(formatted1.contains("type u64/opaqueId."));
        assert!(formatted1.contains("enum neverTag: }."));
    }

    #[crate::ctb_test]
    fn test_inline_anon_routine_and_decomp_test_suite_codec_roundtrip() {
        use crate::dc::DC_ENCLOSING_ROUTINE;

        // Inline anonymous routine calls are gated out of the StageL 3 ASCII parser.
        let sl3_rejected = r#"ns demo/inline_anon.

pub v/u32/runInline u32/x
    v/u32 u32/a :: /a :: /x.
"#;
        assert!(
            parse_module(sl3_rejected).is_err(),
            "StageL 3 ASCII parser must reject inline anonymous routine calls"
        );

        // StageL 3 named routines support `rec` (`Dc 2242`) directly, while rejecting `dc/599`.
        let sl3_rec_src = r#"ns demo/sl3_rec.

pub v/u32/countDown u32/n } if eq /n u32:0 } u32:0 rec sub /n u32:1.
"#;
        let sl3_rec_toks =
            sl3_to_dc_tokens(sl3_rec_src).expect("encode sl3 rec");
        assert!(sl3_rec_toks.contains(&DC_ENCLOSING_ROUTINE));
        let sl3_rec_fmt =
            dc_tokens_to_sl3(&sl3_rec_toks).expect("format sl3 rec");
        assert!(sl3_rec_fmt.contains("rec sub /n u32:1"));

        // StageR 3 supports inline anonymous routine calls with +8 body / +4 closer indentation and `rec` / `rec?`.
        let sr3_src = r#"ns demo/inline_sr3.

pub v/result/u32/runSr3Inline u32/x
    let u32/acc /x.
    v/void u32/delta }
            set /acc wrapAdd /acc /delta.
            set /acc wrapAdd /acc u32:0.
        } u32:5.
    const u32/zeroArg v/u32 } u32:7 }.
    const u32/summed v/result/u32? u32/n u32/cur }
            if eq /n u32:0
                result/u32:ok /cur.
            else
                rec sub? /n u32:1 } add? /cur /n.
        } u32:4 /acc.
    add /summed /zeroArg.
"#;
        let sr3_tokens = sr3_to_dc_tokens(sr3_src).expect("encode inline sr3");
        assert_module_token_dc_framing_balanced(&sr3_tokens, true);
        assert!(
            sr3_tokens
                .windows(2)
                .any(|w| w == [DC_BEGIN_ROUTINE_CALL, DC_BEGIN_ROUTINE]),
            "Expected 2211 2240 inline routine call opener sequence"
        );
        assert!(sr3_tokens.contains(&DC_END_ROUTINE));
        assert!(sr3_tokens.contains(&DC_ENCLOSING_ROUTINE));

        let sr3_fmt1 =
            dc_tokens_to_sr3(&sr3_tokens).expect("decode inline sr3");
        assert!(
            sr3_fmt1.contains(
                "    v/void u32/delta }\n            set /acc wrapAdd /acc /delta.\n            set /acc wrapAdd /acc u32:0.\n        } u32:5."
            ),
            "Formatted StageR 3 multi-line inline routine must indent body +8 and closing '}}' +4:\n{sr3_fmt1}"
        );
        assert!(
            sr3_fmt1.contains("rec sub? /n u32:1 } add? /cur /n."),
            "Formatted StageR 3 recursive call must emit 'rec':\n{sr3_fmt1}"
        );
        let sr3_tokens2 =
            sr3_to_dc_tokens(&sr3_fmt1).expect("re-encode inline sr3");
        let sr3_fmt2 =
            dc_tokens_to_sr3(&sr3_tokens2).expect("re-decode inline sr3");
        assert_eq!(sr3_fmt1, sr3_fmt2);
        assert_eq!(
            strip_comment_frames(&sr3_tokens),
            strip_comment_frames(&sr3_tokens2)
        );

        // Verify pure routine decomposition (`2240..2241`) self-call rewrite + shadowing + test suite (`2206..2207`).
        let shadow_src = r#"ns demo/decomp.

: @dc l8589999099
pub v/u32/recur u32/n
    test base_and_step
        in u32:0
        out u32:1.
        in u32:3
        out u32:6.
    test extra_suite
        in u32:4
        out u32:24.
    if eq /n u32:0
        u32:1.
    else
        const v/u32/nestedHelper u32/k
            if eq /k u32:0 } u32:1 rec wrapSub /k u32:1.
        const u32/innerSelf v/u32 u32/m }
                if eq /m u32:0 } nestedHelper u32:2 } rec wrapSub /m u32:1.
            } u32:1.
        wrapMul wrapAdd /n wrapSub /innerSelf u32:1 } } recur wrapSub /n u32:1.
"#;
        validate_sr3_source(shadow_src).expect("validate sr3 decomp module");
        let (art_ok, arts, art_err) = stager_host_bridge::compile_artifacts(&[(
            std::sync::Arc::from(
                &b"src/formats/dcdata/data-src/impls/demo/decomp.sr3"[..],
            ),
            std::sync::Arc::from(shadow_src.as_bytes()),
        )]);
        assert!(
            art_ok,
            "compile_artifacts failed: {}",
            String::from_utf8_lossy(&art_err)
        );
        assert_eq!(arts.len(), 1);
        let decomp_dctf = &arts[0][9];
        let suite_dctf = &arts[0][10];
        let decomp_tokens = decode_dctf_to_dc_chars(decomp_dctf)
            .expect("decode decomp_dctf");
        assert_eq!(decomp_tokens.first().copied(), Some(DC_BEGIN_ROUTINE));
        assert_eq!(decomp_tokens.last().copied(), Some(DC_END_ROUTINE));
        assert!(
            !decomp_tokens.contains(&DC_BEGIN_TEST_BLOCK),
            "Pure routine decomp must not embed test blocks"
        );
        assert!(
            decomp_tokens.contains(&DC_ENCLOSING_ROUTINE),
            "Outer self-call must encode as Dc 2242 EnclosingRoutine"
        );

        let suite_tokens =
            decode_dctf_to_dc_chars(suite_dctf).expect("decode suite_dctf");
        assert_eq!(suite_tokens.first().copied(), Some(DC_BEGIN_TEST_BLOCK));
        assert_eq!(suite_tokens.last().copied(), Some(DC_END_TEST_BLOCK));
        let (rt_ok, rt_suite) =
            stager_host_bridge::roundtrip_test_suite_dc_tokens(suite_dctf);
        assert!(rt_ok, "roundtrip_test_suite_dc_tokens must succeed");
        assert_eq!(rt_suite.as_ref(), suite_dctf.as_ref());

        let (fmt_ok, recon_decl_bytes) =
            stager_host_bridge::format_routine_decomp_dc_tokens(
                decomp_dctf,
                b"recur",
                true,
                false,
                &[],
                true,
            );
        assert!(fmt_ok, "format_routine_decomp_dc_tokens must succeed");
        let recon_mod_src = format!(
            "ns demo/decomp.\n\n{}",
            std::str::from_utf8(&recon_decl_bytes).unwrap()
        );
        validate_sr3_source(&recon_mod_src)
            .expect("validate reconstructed module");
        assert!(recon_mod_src.contains("recur wrapSub /n u32:1"));
    }

    #[crate::ctb_test]
    fn test_strict_79_col_formatter_splits_overlong_literals_and_wraps_headers()
    {
        use super::super::eval::{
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
    fn test_elif_and_else_roundtrip_token_dc_equivalence_and_errors() {
        use super::super::eval::{
            run_module_inline_tests, run_sr3_module_inline_tests,
        };
        use super::super::parser::parse_module;

        // 1. StageL 3 `elif` + `else` encodes to identical Token Dcs as nested `if`.
        let sl3_elif = r#"ns demo/elif_sl3.

pub v/u32/classify u32/x
    test zero
        in u32:0
        out u32:10
    test one
        in u32:1
        out u32:20
    test two
        in u32:2
        out u32:30
    test other
        in u32:9
        out u32:40
    if eq /x u32:0
        u32:10.
    elif eq /x u32:1
        u32:20.
    elif eq /x u32:2
        u32:30.
    else
        u32:40.
"#;
        let sl3_nested = r#"ns demo/elif_sl3.

pub v/u32/classify u32/x
    test zero
        in u32:0
        out u32:10
    test one
        in u32:1
        out u32:20
    test two
        in u32:2
        out u32:30
    test other
        in u32:9
        out u32:40
    if eq /x u32:0
        u32:10.
    else
        if eq /x u32:1
            u32:20.
        else
            if eq /x u32:2
                u32:30.
            else
                u32:40.
"#;
        let mod_elif = parse_module(sl3_elif).expect("parse sl3 elif");
        let mod_nested = parse_module(sl3_nested).expect("parse sl3 nested");
        let toks_elif =
            encode_module_to_dc_tokens(&mod_elif).expect("encode sl3 elif");
        let toks_nested =
            encode_module_to_dc_tokens(&mod_nested).expect("encode sl3 nested");
        assert_eq!(
            toks_elif, toks_nested,
            "`elif .. else` must produce identical Token Dcs to nested `if`"
        );

        let canonical_sl3 =
            dc_tokens_to_sl3(&toks_nested).expect("format nested to elif");
        assert!(
            canonical_sl3.contains("\n    elif eq /x u32:1\n")
                && canonical_sl3.contains("\n    else\n        u32:40.\n"),
            "Formatter must emit flat `elif` and `else`:\n{canonical_sl3}"
        );
        assert_eq!(
            format_sl3_source_strict(&canonical_sl3).expect("idempotent sl3"),
            canonical_sl3
        );
        let sl3_rep = run_module_inline_tests(&canonical_sl3).expect("eval sl3");
        assert_eq!(sl3_rep.ensure_all_passed().expect("sl3 pass"), 4);

        // 2. StageR 3 `if? .. elif .. else` propagation and `if` inside `match` arms.
        let sr3_src = r#"ns demo/elif_sr3.

pub enum tag:
    :a.
    :b.
    :c.

pub v/result/u32/step tag/t u32/x
    test branches and propagates
        in tag:a } u32:1
        out result/u32:ok u32:21
    test match fallback untouched by inner two-way if
        in tag:c } u32:5
        out result/u32:ok u32:99
    match /t
        case a:
            add u32:1
                if? eq /x u32:0
                    result/u32:ok u32:10.
                elif eq /x u32:1
                    result/u32:ok u32:20.
                else
                    result/u32:ok u32:30.
        case b:
            if eq /x u32:0 } u32:1 else u32:2.
        else
            result/u32:ok u32:99.
"#;
        // Fix `case b` type to `result/u32` so all arms unify.
        let sr3_valid = sr3_src.replace(
            "if eq /x u32:0 } u32:1 else u32:2.",
            "if eq /x u32:0 } result/u32:ok u32:1 } result/u32:ok u32:2.",
        );
        let fmt_sr3 = format_sr3_source_strict(&sr3_valid).expect("format sr3");
        assert_eq!(
            format_sr3_source_strict(&fmt_sr3).expect("idempotent sr3"),
            fmt_sr3
        );
        let sr3_rep = run_sr3_module_inline_tests(&fmt_sr3).expect("eval sr3");
        assert_eq!(sr3_rep.ensure_all_passed().expect("sr3 pass"), 2);

        // 3. Error cases: standalone `elif`/`else`, missing `else` after `elif`, and `elif?`.
        assert!(parse_module("v/u32/f b/c :: elif /c u32:1 u32:2.").is_err());
        assert!(parse_module("v/u32/f b/c :: else u32:1.").is_err());
        assert!(
            parse_module("v/u32/f b/c :: if /c u32:1 elif /c u32:2 u32:3.")
                .is_err(),
            "`elif` chain without `else` must be rejected"
        );
        assert!(
            sr3_to_dc_tokens(
                "v/result/u32/f b/c :: if /c result/u32:ok u32:1 elif? /c result/u32:ok u32:2 else result/u32:ok u32:3."
            )
            .is_err(),
            "`elif?` must be rejected in favor of leading `if?`"
        );
    }

    fn collect_sl3_files_recursive(
        dir: &std::path::Path,
        out: &mut Vec<std::path::PathBuf>,
    ) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read stage_1_impls dir")
            .map(|e| e.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                collect_sl3_files_recursive(&path, out);
            } else if path.extension().and_then(|s| s.to_str()) == Some("sl3") {
                out.push(path);
            }
        }
    }

    #[crate::ctb_test]
    fn test_stagel3_self_hosted_parser_matches_rust_across_all_stage1_sl3_files()
    {
        use std::rc::Rc;

        use super::super::eval::{EvalConfig, RoutineOutcome, StageLWorkspaceVm, Value};
        use super::super::parser::parse_module_with_imports;
        use super::super::validator::{
            ImportedSymbol, ModuleInput, parse_and_validate_workspace,
        };

        let stage1_root = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data-src/stage_1_impls"
        ));
        let mut sl3_paths = Vec::new();
        collect_sl3_files_recursive(stage1_root, &mut sl3_paths);
        assert!(
            sl3_paths.len() >= 15,
            "Expected Stage 1 .sl3 corpus, found {} files",
            sl3_paths.len()
        );

        let loaded: Vec<(String, String)> = sl3_paths
            .iter()
            .map(|p| {
                let rel = p
                    .strip_prefix(stage1_root)
                    .expect("rel path")
                    .to_string_lossy()
                    .replace('\\', "/");
                let src = std::fs::read_to_string(p).expect("read .sl3");
                (rel, src)
            })
            .collect();
        let inputs: Vec<ModuleInput<'_>> = loaded
            .iter()
            .map(|(rel, src)| ModuleInput {
                source_path: Some(rel.as_str()),
                source: src.as_str(),
            })
            .collect();
        let ws = parse_and_validate_workspace(&inputs)
            .expect("Stage 1 workspace must validate");
        let mod_idx = ws
            .modules
            .iter()
            .position(|m| {
                m.module.namespace.as_ref().is_some_and(|ns| {
                    ns.iter().map(String::as_str).eq(["std", "formats", "stagel"])
                })
            })
            .expect("std/formats/stagel module");
        let vm = StageLWorkspaceVm::from_validated_workspace(
            &ws,
            EvalConfig {
                compute_quota: 250_000_000,
                max_call_depth: 512,
                max_seq_elems: 4_194_304,
            },
        )
        .expect("build StageLWorkspaceVm");

        for (idx, (rel, src)) in loaded.iter().enumerate() {
            let ws_mod = ws
                .modules
                .iter()
                .find(|m| m.input_index == idx)
                .unwrap_or_else(|| panic!("Missing ws_mod for {rel}"));
            let mut imported_arities = std::collections::HashMap::new();
            for (local_name, syms) in &ws_mod.imports {
                for sym in syms {
                    if let ImportedSymbol::Routine { sig, .. } = sym {
                        imported_arities
                            .insert(local_name.clone(), sig.params.len());
                    }
                }
            }
            let raw_parsed = parse_module_with_imports(src, &imported_arities)
                .unwrap_or_else(|e| panic!("Rust parse({rel}): {e}"));
            let expected = encode_module_to_dc_tokens(&raw_parsed)
                .unwrap_or_else(|e| panic!("Rust encode({rel}): {e}"));
            let arg = Value::List(Rc::new(
                src.as_bytes().iter().copied().map(Value::U8).collect(),
            ));
            let outcome = vm
                .call_routine(mod_idx, "tryCompileSl3SourceToDcVals", vec![arg])
                .unwrap_or_else(|e| panic!("VM call on {rel}: {e}"));
            let RoutineOutcome::Returned(Value::Tuple(fields)) = outcome else {
                panic!("Unexpected outcome on {rel}: {outcome:?}");
            };
            let Value::Bool(ok) = fields[0] else {
                panic!("Expected bool ok slot on {rel}");
            };
            if !ok {
                let Value::List(err_bytes) = &fields[2] else {
                    panic!("Expected err bytes on {rel}");
                };
                let msg: Vec<u8> = err_bytes
                    .iter()
                    .map(|b| match b {
                        Value::U8(x) => *x,
                        other => panic!("Unexpected byte {other:?}"),
                    })
                    .collect();
                panic!(
                    "StageL self-hosted parser failed on {rel}: {}",
                    String::from_utf8_lossy(&msg)
                );
            }
            let Value::List(dc_vals) = &fields[1] else {
                panic!("Expected l/dcVal on {rel}");
            };
            let actual: Vec<DcChar> = dc_vals
                .iter()
                .map(|v| match v {
                    Value::Struct { fields: slots, .. } => {
                        match (&slots[0], &slots[1]) {
                            (Value::U64(lo), Value::U64(hi)) => {
                                DcChar((u128::from(*hi) << 64) | u128::from(*lo))
                            }
                            other => panic!("Unexpected dcVal slots {other:?}"),
                        }
                    }
                    other => panic!("Unexpected dcVal {other:?}"),
                })
                .collect();
            if actual != expected {
                let mismatch = actual
                    .iter()
                    .zip(expected.iter())
                    .position(|(a, b)| a != b)
                    .unwrap_or_else(|| actual.len().min(expected.len()));
                panic!(
                    "Token Dc mismatch on {rel} at index {mismatch} (actual len={}, expected len={}): actual={:?} expected={:?}",
                    actual.len(),
                    expected.len(),
                    actual.get(mismatch..actual.len().min(mismatch + 8)),
                    expected.get(mismatch..expected.len().min(mismatch + 8)),
                );
            }
        }
    }

    #[crate::ctb_test]
    fn test_stager3_slurpy_param_tokens_vm_lowering_and_stagel_rejection() {
        use std::rc::Rc;

        use super::super::eval::{
            EvalConfig, RoutineOutcome, StageLWorkspaceVm, Value,
            run_sr3_module_inline_tests,
        };
        use super::super::parser::parse_module;
        use super::super::seed_linker::{
            bundle_dc_module_dependencies,
            parse_and_validate_module_with_seed_graph,
            validate_dc_tokens_with_seed_graph,
        };
        use super::decode::{
            decode_module_from_dc_tokens, decode_modules_from_dc_tokens,
        };
        use crate::dc::{DC_BEGIN_MODULE, DC_END_MODULE, DC_PARAM_SLURPY};
        use crate::seed_graph::SeedGraphIndex;

        let sr3_slurpy_src = r#"ns demo/slurpy.

pub v/s/cat: l/s/parts
    test
        in
        out "".
        in "solo"
        out "solo".
        in "foo" "bar" "baz" "qux"
        out "foobarbazqux".
    implode "" /parts.

pub v/l/u8/cat: l/l/u8/parts
    test
        in b"x" b"y" b"z"
        out b"xyz".
    implode b"" /parts.

pub v/s/joinWith: s/sep l/s/parts
    test
        in "-"
        out "".
        in "-" "a" "b" "c"
        out "a-b-c".
    implode /sep /parts.

pub v/b/verifySlurpy
    test
        in
        out true.
    and eq cat "a" "b" "c" } joinWith "" "a" "b" "c" } }
        eq cat b"hi" b"!" } b"hi!".
"#;

        // 1. Token Dc roundtrip + formatting.
        let sr3_toks =
            sr3_to_dc_tokens(sr3_slurpy_src).expect("encode slurpy sr3");
        assert!(
            sr3_toks.contains(&DC_PARAM_SLURPY),
            "Encoded StageR Token Dcs must contain Dc 274"
        );
        let formatted_sr3 =
            dc_tokens_to_sr3(&sr3_toks).expect("format slurpy sr3");
        assert!(
            formatted_sr3.contains("pub v/s/cat: l/s/parts")
                && formatted_sr3.contains("pub v/s/joinWith: s/sep l/s/parts"),
            "Formatted StageR source must emit trailing ':' on slurpy routine names:\n{formatted_sr3}"
        );
        assert_eq!(
            strip_comment_frames(&sr3_to_dc_tokens(&formatted_sr3).unwrap()),
            strip_comment_frames(&sr3_toks)
        );

        // 2. Transpiled StageR validator + lowered VM execution.
        let rep = run_sr3_module_inline_tests(&formatted_sr3)
            .expect("validate and run slurpy sr3");
        assert_eq!(rep.ensure_all_passed().unwrap(), 7);

        // 3. Lowering via working-tree `stage_1_impls/std/stager3_to_stagel3.sl3`.
        let sg = SeedGraphIndex::shared().expect("seed graph");
        let data_src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data-src");
        let stager3_files = [
            "stage_1_impls/std/stager3_to_stagel3/types.sl3",
            "stage_1_impls/std/stager3_to_stagel3/parse_expr.sl3",
            "stage_1_impls/std/stager3_to_stagel3/parse_mod.sl3",
            "stage_1_impls/std/stager3_to_stagel3/env.sl3",
            "stage_1_impls/std/stager3_to_stagel3/infer.sl3",
            "stage_1_impls/std/stager3_to_stagel3/lower_unary.sl3",
            "stage_1_impls/std/stager3_to_stagel3/lower_binary.sl3",
            "stage_1_impls/std/stager3_to_stagel3/lower_expr.sl3",
            "stage_1_impls/std/stager3_to_stagel3.sl3",
        ];
        let loaded: Vec<(&str, String)> = stager3_files
            .iter()
            .map(|&rel| {
                std::fs::read_to_string(data_src_dir.join(rel))
                    .map(|s| (rel, s))
            })
            .collect::<std::io::Result<Vec<_>>>()
            .expect("read stager3_to_stagel3 closure");
        let inputs: Vec<super::super::validator::ModuleInput<'_>> = loaded
            .iter()
            .map(|(rel, src)| super::super::validator::ModuleInput {
                source_path: Some(rel),
                source: src.as_str(),
            })
            .collect();
        let compiler_ws =
            super::super::seed_linker::parse_and_validate_workspace_with_seed_graph(&inputs, sg)
                .expect("validate stager3_to_stagel3");
        let compiler_mod_idx = compiler_ws
            .modules
            .iter()
            .position(|m| m.exports.routines.contains_key("stager3ToStagel3"))
            .expect("stager3ToStagel3 module");
        let compiler_vm = StageLWorkspaceVm::from_validated_workspace(
            &compiler_ws,
            EvalConfig {
                compute_quota: 100_000_000,
                max_call_depth: 256,
                max_seq_elems: 4_194_304,
            },
        )
        .expect("compiler vm");
        let bundled =
            bundle_dc_module_dependencies(&sr3_toks, sg).expect("bundle sr3");
        let mut in_bytes = Vec::with_capacity(bundled.len() * 4);
        for t in &bundled {
            in_bytes.extend_from_slice(&ctb_formats_dctf::encode_dctf(t.0));
        }
        let arg = Value::List(Rc::new(
            in_bytes.into_iter().map(Value::U8).collect(),
        ));
        let lowered_out = compiler_vm
            .call_routine(compiler_mod_idx, "stager3ToStagel3", vec![arg])
            .expect("run stager3ToStagel3");
        let RoutineOutcome::Returned(Value::List(out_byte_vals)) = lowered_out
        else {
            panic!("Expected lowered DcTF bytes, got {lowered_out:?}");
        };
        let out_bytes: Vec<u8> = out_byte_vals
            .iter()
            .map(|b| match b {
                Value::U8(x) => *x,
                other => panic!("Unexpected byte {other:?}"),
            })
            .collect();
        let mut lowered_toks = Vec::new();
        let mut pos = 0usize;
        while pos < out_bytes.len() {
            let (cp, used) =
                ctb_formats_dctf::decode_dctf_buf(&out_bytes[pos..])
                    .expect("decode lowered DcTF");
            lowered_toks.push(DcChar(cp));
            pos += used;
        }
        assert!(
            !lowered_toks.contains(&DC_PARAM_SLURPY),
            "Lowered StageL 3 Token Dcs must never contain Dc 274"
        );
        let lowered_mods =
            decode_modules_from_dc_tokens(&lowered_toks).expect("decode lowered");
        assert!(!lowered_mods.is_empty());
        let sl3_ws = validate_dc_tokens_with_seed_graph(&lowered_toks, sg)
            .expect("validate lowered StageL 3");
        let sl3_vm = StageLWorkspaceVm::from_validated_workspace(
            &sl3_ws,
            EvalConfig::default(),
        )
        .expect("build lowered sl3 vm");
        assert!(
            sl3_vm.run_all_tests(&sl3_ws).unwrap().ensure_all_passed().unwrap() >= 7
        );

        // 4. StageL 3 strictly rejects slurpy parameters everywhere!
        assert!(
            parse_module("ns demo/bad_sl3.\npub v/l/u8/cat: l/l/u8/parts } b\"\".\n")
                .is_err(),
            "StageL 3 parser must reject slurpy ':' routine headers"
        );
        let pure_sl3_with_dc274 = {
            let mut base = sl3_to_dc_tokens(
                "ns demo/forged.\npub v/l/u8/cat l/l/u8/parts } b\"\".\n",
            )
            .unwrap();
            let last_idx = base.len() - 1;
            base[0] = DC_BEGIN_MODULE;
            base[last_idx] = DC_END_MODULE;
            // Insert `Dc 274` right before the routine body.
            let end_decl_pos = base
                .iter()
                .rposition(|&d| d == crate::dc::DC_END_ROUTINE_DECL)
                .unwrap();
            base.insert(end_decl_pos - 2, DC_PARAM_SLURPY);
            base
        };
        assert!(
            decode_module_from_dc_tokens(&pure_sl3_with_dc274).is_err(),
            "StageL 3 module decoder must reject Dc 274"
        );
    }

    fn collect_sr3_files_recursive(
        dir: &std::path::Path,
        out: &mut Vec<std::path::PathBuf>,
    ) {
        if !dir.exists() {
            return;
        }
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .expect("read impls dir")
            .map(|e| e.expect("dir entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                collect_sr3_files_recursive(&path, out);
            } else if path.extension().and_then(|s| s.to_str()) == Some("sr3") {
                out.push(path);
            }
        }
    }

    #[crate::ctb_test]
    fn test_stager3_self_hosted_parser_matches_across_all_sr3_files() {
        use std::rc::Rc;

        use super::super::eval::{
            EvalConfig, RoutineOutcome, StageLWorkspaceVm, Value,
        };
        use super::super::validator::{
            ModuleInput, parse_and_validate_workspace,
        };

        let data_src = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data-src"
        ));
        let mut all_paths = Vec::new();
        collect_sl3_files_recursive(&data_src.join("stage_1_impls"), &mut all_paths);
        let stage1_count = all_paths.len();
        collect_sr3_files_recursive(&data_src.join("stage_2_impls"), &mut all_paths);
        collect_sr3_files_recursive(&data_src.join("impls"), &mut all_paths);
        let sr3_count = all_paths.len() - stage1_count;
        assert!(
            sr3_count >= 25,
            "Expected StageR 3 .sr3 corpus, found {sr3_count} files"
        );

        let loaded_all: Vec<(String, String)> = all_paths
            .iter()
            .map(|p| {
                let rel = p
                    .strip_prefix(data_src)
                    .expect("rel path")
                    .to_string_lossy()
                    .replace('\\', "/");
                let src = std::fs::read_to_string(p).expect("read source");
                (rel, src)
            })
            .collect();
        let all_inputs: Vec<ModuleInput<'_>> = loaded_all
            .iter()
            .map(|(rel, src)| ModuleInput {
                source_path: Some(rel.as_str()),
                source: src.as_str(),
            })
            .collect();
        let stage1_ws = parse_and_validate_workspace(&all_inputs[..stage1_count])
            .expect("Stage 1 workspace must validate");
        let stager_mod_idx = stage1_ws
            .modules
            .iter()
            .position(|m| {
                m.module.namespace.as_ref().is_some_and(|ns| {
                    ns.iter().map(String::as_str).eq(["std", "formats", "stager"])
                })
            })
            .expect("std/formats/stager module");
        let vm = StageLWorkspaceVm::from_validated_workspace(
            &stage1_ws,
            EvalConfig {
                compute_quota: 500_000_000,
                max_call_depth: 512,
                max_seq_elems: 4_194_304,
            },
        )
        .expect("build StageLWorkspaceVm");

        for (_idx, (rel, src)) in
            loaded_all.iter().enumerate().skip(stage1_count)
        {
            let expected = sr3_to_dc_tokens(src)
                .unwrap_or_else(|e| panic!("sr3_to_dc_tokens({rel}): {e}"));
            let arg = Value::List(Rc::new(
                src.as_bytes().iter().copied().map(Value::U8).collect(),
            ));
            let outcome = vm
                .call_routine(
                    stager_mod_idx,
                    "tryCompileSr3SourceToDcVals",
                    vec![arg],
                )
                .unwrap_or_else(|e| panic!("VM call on {rel}: {e}"));
            let RoutineOutcome::Returned(Value::Tuple(fields)) = outcome else {
                panic!("Unexpected outcome on {rel}: {outcome:?}");
            };
            let Value::Bool(ok) = fields[0] else {
                panic!("Expected bool ok slot on {rel}");
            };
            if !ok {
                let Value::List(err_bytes) = &fields[2] else {
                    panic!("Expected err bytes on {rel}");
                };
                let msg: Vec<u8> = err_bytes
                    .iter()
                    .map(|b| match b {
                        Value::U8(x) => *x,
                        other => panic!("Unexpected byte {other:?}"),
                    })
                    .collect();
                panic!(
                    "StageR self-hosted parser failed on {rel}: {}",
                    String::from_utf8_lossy(&msg)
                );
            }
            let Value::List(dc_vals) = &fields[1] else {
                panic!("Expected l/dcVal on {rel}");
            };
            let actual: Vec<DcChar> = dc_vals
                .iter()
                .map(|v| match v {
                    Value::Struct { fields: slots, .. } => {
                        match (&slots[0], &slots[1]) {
                            (Value::U64(lo), Value::U64(hi)) => {
                                DcChar((u128::from(*hi) << 64) | u128::from(*lo))
                            }
                            other => panic!("Unexpected dcVal slots {other:?}"),
                        }
                    }
                    other => panic!("Unexpected dcVal {other:?}"),
                })
                .collect();
            if actual != expected {
                let mismatch = actual
                    .iter()
                    .zip(expected.iter())
                    .position(|(a, b)| a != b)
                    .unwrap_or_else(|| actual.len().min(expected.len()));
                panic!(
                    "Token Dc mismatch on {rel} at index {mismatch} (actual len={}, expected len={}): actual={:?} expected={:?}",
                    actual.len(),
                    expected.len(),
                    actual.get(mismatch..actual.len().min(mismatch + 8)),
                    expected.get(mismatch..expected.len().min(mismatch + 8)),
                );
            }
        }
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
