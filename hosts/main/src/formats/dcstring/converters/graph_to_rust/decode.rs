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

//! Unified StageL 3 and StageR 3 Token-Dc (`&[DcChar]`) recursive-descent
//! decoder into [`DecodedGraphItem`] and [`DecodedGraphModule`].
//!
//! Adapted from `src/formats/dcdata/stagel3/dc_tokens/decode.rs` and
//! `src/formats/dcdata/data-src/stage_1_impls/std/stager3_to_stagel3.sl3`.
//! Fails early and loudly (`bail!`) on any unrecognized StageL/StageR Token Dc.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_dcdata::dc::{
    DC_ADD_OP, DC_BIT_AND_OP, DC_BIT_NOT_OP, DC_BIT_OR_OP, DC_BIT_XOR_OP,
    DC_BYTE_LEN_OP, DC_CLZ_OP, DC_CTZ_OP, DC_DC_FROM_U128_OP, DC_DCS_FROM_S_OP,
    DC_DIV_OP, DC_ENCLOSING_ROUTINE, DC_EQ_OP, DC_GE_OP, DC_GT_OP, DC_LE_OP,
    DC_LOGICAL_AND_OP, DC_LOGICAL_NOT_OP, DC_LOGICAL_OR_OP, DC_LT_OP,
    DC_MAKE_RAT_OP, DC_MUL_OP, DC_NE_OP, DC_NEG_OP, DC_OPTION_IS_NONE_OP,
    DC_OPTION_IS_SOME_OP, DC_OPTION_OK_OR_OP, DC_POPCNT_OP, DC_REM_OP,
    DC_REQUEST_HOST_CAPABILITY_OP, DC_RESULT_IS_ERR_OP, DC_RESULT_IS_OK_OP,
    DC_ROTL_OP, DC_ROTR_OP, DC_S_FROM_DCS_OP, DC_SELF_REFERENCE,
    DC_SEQ_CONCAT_OP, DC_SEQ_EXPLODE_OP, DC_SEQ_GET_OP, DC_SEQ_IMPLODE_OP,
    DC_SEQ_LEN_OP, DC_SEQ_SLICE_OP, DC_SHL_OP, DC_SHR_OP, DC_STAGEL_BUF_EXTEND,
    DC_STAGEL_BUF_FILL, DC_STAGEL_BUF_FREEZE, DC_STAGEL_BUF_PUSH,
    DC_STAGEL_BUF_SET, DC_SUB_OP, DC_TOTAL_ADD_OP, DC_TOTAL_BUF_SET_OP,
    DC_TOTAL_DIV_OP, DC_TOTAL_MOD_OP, DC_TOTAL_MUL_OP, DC_TOTAL_NEG_OP,
    DC_TOTAL_SEQ_GET_OP, DC_TOTAL_SEQ_SLICE_OP, DC_TOTAL_SHL_OP,
    DC_TOTAL_SHR_OP, DC_TOTAL_SUB_OP, DC_TOTAL_TRUNC_REM_OP, DC_U128_FROM_DC_OP,
    DC_UNWRAP_OR_OP, DC_WRAP_ADD_OP, DC_WRAP_MUL_OP, DC_WRAP_SUB_OP,
    SHORT_DC_REGION_END, SHORT_DC_REGION_START, long_to_short_dc,
};
use ctb_formats_dcdata::dc_number_minimal::{
    dc_base64_char_to_digit_with_resolver, read_dc_number_u128_with_resolver,
};
use ctb_formats_dcdata::stagel3::dc_tokens::strip_comment_frames;
use ctb_formats_dcdata::syntax::{DcRole, SyntaxRuleResolver};
use ctb_formats_dcdata::DcChar;
use ctb_utilities::format_id::FormatId;

use super::ast::{
    DecodedGraphItem, DecodedGraphModule, ExprNode, FieldDecl, FieldInit,
    IntLitValue, MatchArm, ParamDecl, RawBrandDecl, RawConstDecl, RawEnumDecl,
    RawRoutineDecl, RawStructDecl, RawType, SymRef, UseItem, VariantDecl,
};

fn short_id_of(tok: DcChar) -> Option<u32> {
    long_to_short_dc(tok.to_u128())
}

fn format_dc_u128(fmt: FormatId) -> Result<u128> {
    fmt.dc_id()
        .with_context(|| format!("Missing FormatId Dc mapping for {fmt:?}"))
}

const STAGE_1_ERR_FROZEN_BUFFER_DC: u128 = 8_589_980_739;

fn try_error_dc_to_keyword(
    gid: u128,
    resolver: &dyn SyntaxRuleResolver,
) -> Option<&'static str> {
    if gid == STAGE_1_ERR_FROZEN_BUFFER_DC {
        return Some("frozenBuffer");
    }
    for (role, kw) in [
        (DcRole::ErrorOverflow, "overflow"),
        (DcRole::ErrorDivisionByZero, "divisionByZero"),
        (DcRole::ErrorOutOfBounds, "outOfBounds"),
        (DcRole::ErrorInvalidEncoding, "invalidEncoding"),
        (DcRole::ErrorOutsideDcRange, "numberOutsideDcRange"),
        (DcRole::ErrorParseFailure, "parseFailure"),
        (DcRole::ErrorUnexpectedNone, "unexpectedNone"),
        (DcRole::ErrorOutsideShortDcRange, "numberOutsideShortDcRange"),
        (DcRole::ErrorOutsideFormatRange, "numberOutsideFormatRange"),
        (DcRole::ErrorOutsideUnicodeRange, "numberOutsideUnicodeRange"),
    ] {
        if resolver.token_fills_role(gid, role) {
            return Some(kw);
        }
    }
    None
}

fn parse_error_tag_keyword(kw: &str) -> Result<u8> {
    match kw {
        "overflow" => Ok(0),
        "divisionByZero" => Ok(1),
        "outOfBounds" => Ok(2),
        "frozenBuffer" => Ok(3),
        "invalidEncoding" => Ok(4),
        "numberOutsideDcRange" => Ok(5),
        "parseFailure" => Ok(6),
        "unexpectedNone" => Ok(7),
        "numberOutsideShortDcRange" => Ok(8),
        "numberOutsideFormatRange" => Ok(9),
        "numberOutsideUnicodeRange" => Ok(10),
        other => bail!("Unrecognized StageR error tag keyword '{other}'"),
    }
}

fn is_unary_op_sid(sid: u32) -> bool {
    let s = |c: DcChar| short_id_of(c) == Some(sid);
    s(DC_NEG_OP)
        || s(DC_BIT_NOT_OP)
        || s(DC_CLZ_OP)
        || s(DC_CTZ_OP)
        || s(DC_POPCNT_OP)
        || s(DC_LOGICAL_NOT_OP)
        || s(DC_SEQ_LEN_OP)
        || s(DC_STAGEL_BUF_FREEZE)
        || s(DC_REQUEST_HOST_CAPABILITY_OP)
        || s(DC_TOTAL_NEG_OP)
        || s(DC_OPTION_IS_SOME_OP)
        || s(DC_OPTION_IS_NONE_OP)
        || s(DC_RESULT_IS_OK_OP)
        || s(DC_RESULT_IS_ERR_OP)
        || s(DC_BYTE_LEN_OP)
        || s(DC_DC_FROM_U128_OP)
        || s(DC_U128_FROM_DC_OP)
        || s(DC_DCS_FROM_S_OP)
        || s(DC_S_FROM_DCS_OP)
}

fn is_binary_op_sid(sid: u32) -> bool {
    let s = |c: DcChar| short_id_of(c) == Some(sid);
    s(DC_ADD_OP)
        || s(DC_SUB_OP)
        || s(DC_MUL_OP)
        || s(DC_DIV_OP)
        || s(DC_REM_OP)
        || s(DC_WRAP_ADD_OP)
        || s(DC_WRAP_SUB_OP)
        || s(DC_WRAP_MUL_OP)
        || s(DC_BIT_AND_OP)
        || s(DC_BIT_OR_OP)
        || s(DC_BIT_XOR_OP)
        || s(DC_SHL_OP)
        || s(DC_SHR_OP)
        || s(DC_ROTL_OP)
        || s(DC_ROTR_OP)
        || s(DC_LOGICAL_AND_OP)
        || s(DC_LOGICAL_OR_OP)
        || s(DC_EQ_OP)
        || s(DC_NE_OP)
        || s(DC_LT_OP)
        || s(DC_LE_OP)
        || s(DC_GT_OP)
        || s(DC_GE_OP)
        || s(DC_SEQ_GET_OP)
        || s(DC_SEQ_CONCAT_OP)
        || s(DC_STAGEL_BUF_FILL)
        || s(DC_STAGEL_BUF_PUSH)
        || s(DC_STAGEL_BUF_EXTEND)
        || s(DC_TOTAL_ADD_OP)
        || s(DC_TOTAL_SUB_OP)
        || s(DC_TOTAL_MUL_OP)
        || s(DC_TOTAL_DIV_OP)
        || s(DC_TOTAL_MOD_OP)
        || s(DC_TOTAL_TRUNC_REM_OP)
        || s(DC_TOTAL_SHL_OP)
        || s(DC_TOTAL_SHR_OP)
        || s(DC_TOTAL_SEQ_GET_OP)
        || s(DC_UNWRAP_OR_OP)
        || s(DC_OPTION_OK_OR_OP)
        || s(DC_MAKE_RAT_OP)
        || s(DC_SEQ_EXPLODE_OP)
        || s(DC_SEQ_IMPLODE_OP)
}

fn is_ternary_op_sid(sid: u32) -> bool {
    let s = |c: DcChar| short_id_of(c) == Some(sid);
    s(DC_SEQ_SLICE_OP)
        || s(DC_STAGEL_BUF_SET)
        || s(DC_TOTAL_SEQ_SLICE_OP)
        || s(DC_TOTAL_BUF_SET_OP)
}

fn base64_digits_to_bigint_limbs(digits: &[u8]) -> Result<Vec<u32>> {
    // Accumulate base-64 digits into little-endian base-2^32 limbs (`limbs * 64 + d`).
    let mut limbs: Vec<u32> = Vec::new();
    for &d in digits {
        ensure!(d < 64, "Invalid base64 padding digit {d} in integer literal");
        let mut carry = u64::from(d);
        for limb in &mut limbs {
            let cur = u64::from(*limb)
                .checked_mul(64)
                .and_then(|v| v.checked_add(carry))
                .context("BigInt limb multiply overflow")?;
            // Reason for fallback: `cur & 0xFFFF_FFFF` always fits in `u32`.
            *limb = u32::try_from(cur & 0xFFFF_FFFF).unwrap_or(0);
            carry = cur >> 32;
        }
        if carry != 0 {
            let top = u32::try_from(carry).context("BigInt top carry exceeds u32")?;
            limbs.push(top);
        }
    }
    while limbs.last() == Some(&0) {
        let _ = limbs.pop();
    }
    Ok(limbs)
}

fn decode_signed_i32(mag: u128, is_neg: bool) -> Result<i32> {
    if is_neg {
        if mag == 2_147_483_648 {
            Ok(i32::MIN)
        } else {
            let pos = i32::try_from(mag).context("i32 negative literal overflow")?;
            pos.checked_neg().context("i32 negation overflow")
        }
    } else {
        i32::try_from(mag).context("i32 positive literal overflow")
    }
}

fn decode_signed_i64(mag: u128, is_neg: bool) -> Result<i64> {
    if is_neg {
        if mag == 9_223_372_036_854_775_808 {
            Ok(i64::MIN)
        } else {
            let pos = i64::try_from(mag).context("i64 negative literal overflow")?;
            pos.checked_neg().context("i64 negation overflow")
        }
    } else {
        i64::try_from(mag).context("i64 positive literal overflow")
    }
}

fn decode_signed_i128(mag: u128, is_neg: bool) -> Result<i128> {
    let min_abs: u128 = 1u128 << 127;
    if is_neg {
        if mag == min_abs {
            Ok(i128::MIN)
        } else {
            let pos = i128::try_from(mag).context("i128 negative literal overflow")?;
            pos.checked_neg().context("i128 negation overflow")
        }
    } else {
        i128::try_from(mag).context("i128 positive literal overflow")
    }
}

/// Rewrites outer `Dc 2242` (`EnclosingRoutine`) and legacy `Dc 599`
/// (`SelfReference`) call targets inside `expr` to `self_sym`, without
/// descending into nested routine bodies.
pub fn rewrite_outer_self_calls(
    expr: &mut ExprNode,
    self_sym: &SymRef,
    resolver: &dyn SyntaxRuleResolver,
) {
    match expr {
        ExprNode::NestedRoutine(_) => {}
        ExprNode::Call { target, args } => {
            if let SymRef::Dc(gid) = *target
                && (gid == DC_ENCLOSING_ROUTINE.to_u128()
                    || gid == DC_SELF_REFERENCE.to_u128()
                    || resolver.token_fills_role(gid, DcRole::EnclosingRoutine)
                    || resolver.token_fills_role(gid, DcRole::SelfReference))
            {
                *target = self_sym.clone();
            }
            for a in args {
                rewrite_outer_self_calls(a, self_sym, resolver);
            }
        }
        ExprNode::InlineCall { args, .. }
        | ExprNode::TupleNew(args)
        | ExprNode::Block(args) => {
            for a in args {
                rewrite_outer_self_calls(a, self_sym, resolver);
            }
        }
        ExprNode::List { elems, .. } => {
            for e in elems {
                rewrite_outer_self_calls(e, self_sym, resolver);
            }
        }
        ExprNode::PosStructNew { fields, .. } => {
            for f in fields {
                rewrite_outer_self_calls(f, self_sym, resolver);
            }
        }
        ExprNode::NamedStructNew { fields, .. } => {
            for fi in fields {
                rewrite_outer_self_calls(&mut fi.value, self_sym, resolver);
            }
        }
        ExprNode::PosField { base, .. }
        | ExprNode::NamedField { base, .. }
        | ExprNode::BufNew { cap: base, .. }
        | ExprNode::Const { value: base, .. }
        | ExprNode::Set { value: base, .. }
        | ExprNode::Unary { arg: base, .. }
        | ExprNode::CheckedConv { expr: base, .. }
        | ExprNode::Bitcast { expr: base, .. }
        | ExprNode::TotalConv { expr: base, .. }
        | ExprNode::OptionSome { value: base, .. }
        | ExprNode::ResultOk { value: base, .. }
        | ExprNode::ResultErr { err: base, .. }
        | ExprNode::WrapNominal { inner: base, .. }
        | ExprNode::UnwrapNominal(base)
        | ExprNode::Propagate(base) => {
            rewrite_outer_self_calls(base, self_sym, resolver);
        }
        ExprNode::Let { init: Some(e), .. }
        | ExprNode::Return(Some(e))
        | ExprNode::EnumVariant {
            payload: Some(e), ..
        } => {
            rewrite_outer_self_calls(e, self_sym, resolver);
        }
        ExprNode::PosWith { base, value, .. }
        | ExprNode::NamedWith { base, value, .. }
        | ExprNode::While {
            cond: base,
            body: value,
        }
        | ExprNode::ForEach {
            list: base,
            body: value,
            ..
        }
        | ExprNode::Binary {
            left: base,
            right: value,
            ..
        } => {
            rewrite_outer_self_calls(base, self_sym, resolver);
            rewrite_outer_self_calls(value, self_sym, resolver);
        }
        ExprNode::If {
            cond,
            then_br,
            else_br,
        }
        | ExprNode::Ternary {
            a: cond,
            b: then_br,
            c: else_br,
            ..
        } => {
            rewrite_outer_self_calls(cond, self_sym, resolver);
            rewrite_outer_self_calls(then_br, self_sym, resolver);
            rewrite_outer_self_calls(else_br, self_sym, resolver);
        }
        ExprNode::Match {
            scrutinee,
            arms,
            fallback,
        } => {
            rewrite_outer_self_calls(scrutinee, self_sym, resolver);
            for arm in arms {
                rewrite_outer_self_calls(&mut arm.body, self_sym, resolver);
            }
            if let Some(fb) = fallback {
                rewrite_outer_self_calls(fb, self_sym, resolver);
            }
        }
        ExprNode::Bool(_)
        | ExprNode::Int(_)
        | ExprNode::Bytes(_)
        | ExprNode::StringLit(_)
        | ExprNode::DcLit(_)
        | ExprNode::ErrorTag(_)
        | ExprNode::ValueRef { .. }
        | ExprNode::Let { init: None, .. }
        | ExprNode::Break
        | ExprNode::Continue
        | ExprNode::Return(None)
        | ExprNode::Fault
        | ExprNode::Nop
        | ExprNode::EnumVariant { payload: None, .. }
        | ExprNode::OptionNone(_) => {}
    }
}

/// Decodes an expanded StageL 3 or StageR 3 Token-Dc slice (single graph
/// declaration, `Dc 2240..Dc 2241` routine decomposition, or `Dc 2192..2193` /
/// `Dc 2221..2222` module) into a [`DecodedGraphItem`].
///
/// When `fallback_routine_meta` is supplied `(is_pub, dc_id, name)`, an
/// anonymous `Dc 2240..Dc 2241` routine node uses that metadata for its
/// outer self-reference symbol and declaration header.
///
/// # Errors
/// Returns an error if `tokens` is empty, malformed, has trailing tokens, or
/// contains any unrecognized StageL/StageR Token Dc.
pub fn decode_graph_item_tokens(
    tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    fallback_routine_meta: Option<(bool, Option<u128>, &str)>,
) -> Result<DecodedGraphItem> {
    let stripped = strip_comment_frames(tokens);
    ensure!(
        !stripped.is_empty(),
        "Cannot decode empty StageL/StageR Token-Dc stream"
    );
    let mut dec = GraphTokenDecoder {
        tokens: &stripped,
        pos: 0,
        resolver,
        fallback_meta: fallback_routine_meta,
    };
    let first = dec.peek().context("Empty stripped Token-Dc stream")?;
    let item = if dec.token_fills(first, DcRole::BeginModule) {
        DecodedGraphItem::Module(dec.read_module(false)?)
    } else if dec.token_fills(first, DcRole::BeginStagerModule) {
        DecodedGraphItem::Module(dec.read_module(true)?)
    } else if dec.token_fills(first, DcRole::BeginRoutine) {
        // Reason for fallback: uncontextualized standalone `Dc 2240..Dc 2241` value nodes decode as public anonymous routines.
        let (is_pub, dc_id, name) =
            fallback_routine_meta.unwrap_or((true, None, "__anon_routine"));
        DecodedGraphItem::Routine(dec.read_anon_routine(is_pub, dc_id, name)?)
    } else {
        dec.read_top_decl()?
    };
    ensure!(
        dec.pos == stripped.len(),
        "Unexpected trailing Token Dcs at index {} of {} after StageL/StageR item",
        dec.pos,
        stripped.len()
    );
    Ok(item)
}

/// Decodes a non-empty stream of one or more StageL 3 / StageR 3 modules
/// (`Dc 2192..2193` / `Dc 2221..2222`).
///
/// # Errors
/// Returns an error if `tokens` is empty or any module fails Token-Dc decoding.
pub fn decode_graph_module_stream(
    tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DecodedGraphModule>> {
    let stripped = strip_comment_frames(tokens);
    ensure!(
        !stripped.is_empty(),
        "Expected at least one StageL/StageR module in Token-Dc stream"
    );
    let mut dec = GraphTokenDecoder {
        tokens: &stripped,
        pos: 0,
        resolver,
        fallback_meta: None,
    };
    let mut out = Vec::new();
    while let Some(tok) = dec.peek() {
        if dec.token_fills(tok, DcRole::BeginModule) {
            out.push(dec.read_module(false)?);
        } else if dec.token_fills(tok, DcRole::BeginStagerModule) {
            out.push(dec.read_module(true)?);
        } else {
            bail!(
                "Expected Dc 2192 BeginModule or Dc 2221 BeginStagerModule at index {}, found {tok}",
                dec.pos
            );
        }
    }
    Ok(out)
}

struct GraphTokenDecoder<'a> {
    tokens: &'a [DcChar],
    pos: usize,
    resolver: &'a dyn SyntaxRuleResolver,
    fallback_meta: Option<(bool, Option<u128>, &'a str)>,
}

impl GraphTokenDecoder<'_> {
    fn peek(&self) -> Option<DcChar> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self, ctx_msg: &str) -> Result<DcChar> {
        let ch = self.peek().with_context(|| {
            format!(
                "Unexpected end of Token-Dc stream at index {}: {ctx_msg}",
                self.pos
            )
        })?;
        self.pos = self.pos.saturating_add(1);
        Ok(ch)
    }

    fn token_fills(&self, tok: DcChar, role: DcRole) -> bool {
        self.resolver.token_fills_role(tok.to_u128(), role)
    }

    fn peek_fills(&self, role: DcRole) -> bool {
        self.peek().is_some_and(|t| self.token_fills(t, role))
    }

    fn consume_if(&mut self, role: DcRole) -> bool {
        if self.peek_fills(role) {
            self.pos = self.pos.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn expect_role(&mut self, role: DcRole, ctx_msg: &str) -> Result<DcChar> {
        let tok = self.next(ctx_msg)?;
        ensure!(
            self.token_fills(tok, role),
            "{ctx_msg} at index {}, found {tok}",
            self.pos.saturating_sub(1)
        );
        Ok(tok)
    }

    fn read_bool(&mut self, ctx_msg: &str) -> Result<bool> {
        let tok = self.next(ctx_msg)?;
        if self.token_fills(tok, DcRole::BooleanTrue) {
            Ok(true)
        } else if self.token_fills(tok, DcRole::BooleanFalse) {
            Ok(false)
        } else {
            bail!("Expected boolean token ({ctx_msg}), found {tok}");
        }
    }

    fn read_atom_dc_u128(&mut self) -> Result<u128> {
        let tok = self.next("Expected atom Dc")?;
        if self.token_fills(tok, DcRole::Escape) {
            Ok(self.next("Expected escaped atom Dc")?.to_u128())
        } else {
            Ok(tok.to_u128())
        }
    }

    fn read_opt_atom_dc_u128(&mut self) -> Result<Option<u128>> {
        if self.consume_if(DcRole::OptionalAbsent) {
            Ok(None)
        } else {
            Ok(Some(self.read_atom_dc_u128()?))
        }
    }

    fn read_ident(&mut self) -> Result<String> {
        self.expect_role(
            DcRole::BeginIdentifier,
            "Expected BeginIdentifier",
        )?;
        let mut out = String::new();
        loop {
            let tok = self.next("Expected identifier character or EndIdentifier")?;
            if self.token_fills(tok, DcRole::EndIdentifier) {
                break;
            }
            let ch = if self.token_fills(tok, DcRole::Escape) {
                self.next("Expected escaped character inside identifier")?
            } else {
                tok
            };
            let uc = u32::try_from(ch.to_u128())
                .ok()
                .and_then(char::from_u32)
                .with_context(|| format!("Invalid Unicode char {ch} in identifier"))?;
            out.push(uc);
        }
        ensure!(!out.is_empty(), "Decoded empty identifier");
        Ok(out)
    }

    fn read_opt_decl_ident(&mut self, default_name: &str) -> Result<String> {
        if self.consume_if(DcRole::OptionalAbsent) {
            // Reason for fallback: stripped standalone graph declarations supply their programmatic identifier via `fallback_meta` (or `default_name` in uncontextualized unit tests).
            Ok(self
                .fallback_meta
                .map_or_else(|| default_name.to_owned(), |(_, _, n)| n.to_owned()))
        } else {
            self.read_ident()
        }
    }

    fn read_sym_ref(&mut self) -> Result<SymRef> {
        if self.peek_fills(DcRole::BeginIdentifier) {
            Ok(SymRef::Ident(self.read_ident()?))
        } else {
            Ok(SymRef::Dc(self.read_atom_dc_u128()?))
        }
    }

    fn read_member_ident_and_dc(&mut self) -> Result<(String, Option<u128>)> {
        if self.peek_fills(DcRole::BeginIdentifier) {
            Ok((self.read_ident()?, None))
        } else if self.consume_if(DcRole::BeginKvPair) {
            let fgid = self.read_atom_dc_u128()?;
            self.expect_role(
                DcRole::ListElementSeparator,
                "Expected Dc 312 ListElementSeparator in Dc 514 member pair",
            )?;
            let fname = self.read_ident()?;
            self.expect_role(
                DcRole::EndKvPair,
                "Expected Dc 515 EndKvPair closing Dc 514 member pair",
            )?;
            Ok((fname, Some(fgid)))
        } else {
            let fgid = self.read_atom_dc_u128()?;
            Ok((String::new(), Some(fgid)))
        }
    }

    fn read_escaped_literal_payload(&mut self) -> Result<Vec<u128>> {
        let mut out = Vec::new();
        let mut closed = false;
        while let Some(tok) = self.peek() {
            self.pos = self.pos.saturating_add(1);
            if self.token_fills(tok, DcRole::EndLiteral) {
                closed = true;
                break;
            }
            let ch = if self.token_fills(tok, DcRole::Escape) {
                self.next("Expected escaped character inside literal")?
            } else {
                tok
            };
            out.push(ch.to_u128());
        }
        ensure!(closed, "Unclosed Dc 260..Dc 261 literal");
        Ok(out)
    }

    fn read_module_path(&mut self) -> Result<Vec<String>> {
        if self.consume_if(DcRole::Em3ModulePath) {
            self.expect_role(
                DcRole::BeginList,
                "Expected Dc 310 BeginList after Dc 1963 Em3ModulePath",
            )?;
            if self.consume_if(DcRole::BeginTypeDef) {
                let _ = self.next("Expected type token inside Dc 262..Dc 263")?;
                self.expect_role(
                    DcRole::EndTypeDef,
                    "Expected Dc 263 EndTypeDef in Em3ModulePath header",
                )?;
            } else {
                let _ = self.consume_if(DcRole::TypeAny);
            }
            let mut segs = Vec::new();
            loop {
                let _ = self.peek().context("Unclosed Em3ModulePath list")?;
                if self.consume_if(DcRole::EndList) {
                    break;
                }
                if !segs.is_empty() {
                    let _ = self.consume_if(DcRole::ListElementSeparator);
                }
                self.expect_role(
                    DcRole::Em3ModuleName,
                    "Expected Dc 1962 Em3ModuleName",
                )?;
                self.expect_role(
                    DcRole::BeginLiteral,
                    "Expected Dc 260 BeginLiteral in Em3ModuleName",
                )?;
                self.expect_role(DcRole::BeginTypeDef, "Expected Dc 262")?;
                self.expect_role(DcRole::TypeString, "Expected Dc 264")?;
                self.expect_role(DcRole::EndTypeDef, "Expected Dc 263")?;
                let raw = self.read_escaped_literal_payload()?;
                ensure!(!raw.is_empty(), "Empty Em3ModuleName segment");
                let mut seg = String::with_capacity(raw.len());
                for cp in raw {
                    let uc = u32::try_from(cp)
                        .ok()
                        .and_then(char::from_u32)
                        .with_context(|| {
                            format!("Non-Unicode scalar {cp} in Em3ModuleName")
                        })?;
                    seg.push(uc);
                }
                segs.push(seg);
            }
            ensure!(!segs.is_empty(), "Empty Em3ModulePath segment list");
            return Ok(segs);
        }

        // Historical pin fallback: `Dc 511 f229 Dc 310 ... Dc 311 Dc 512`.
        self.expect_role(
            DcRole::BeginFormatRepresentation,
            "Expected Dc 1963 Em3ModulePath or legacy Dc 511 FilePath",
        )?;
        let fmt = self.next("Expected f229 FilePath format")?;
        let fp_gid = format_dc_u128(FormatId::FilePath)?;
        ensure!(
            self.resolver.is_equivalent_to(fmt.to_u128(), fp_gid),
            "Expected f229 FilePath format, found {fmt}"
        );
        self.expect_role(DcRole::BeginList, "Expected Dc 310 BeginList")?;
        let fn_gid = format_dc_u128(FormatId::FileName)?;
        if self.consume_if(DcRole::TypeIntersection)
            && self
                .peek()
                .is_some_and(|p| self.resolver.is_equivalent_to(p.to_u128(), fn_gid))
        {
            self.pos = self.pos.saturating_add(1);
            let _ = self.consume_if(DcRole::FilePathDelimiter);
        }
        let mut segs = Vec::new();
        loop {
            let _ = self.peek().context("Unclosed legacy FilePath list")?;
            if self.consume_if(DcRole::EndList) {
                break;
            }
            if self.consume_if(DcRole::FilePathDelimiter) {
                continue;
            }
            self.expect_role(
                DcRole::BeginFormatRepresentation,
                "Expected Dc 511 for f228 FileName",
            )?;
            let nfmt = self.next("Expected f228 FileName")?;
            ensure!(
                self.resolver.is_equivalent_to(nfmt.to_u128(), fn_gid),
                "Expected f228 FileName, found {nfmt}"
            );
            self.expect_role(DcRole::BeginLiteral, "Expected Dc 260")?;
            self.expect_role(DcRole::BeginTypeDef, "Expected Dc 262")?;
            self.expect_role(DcRole::TypeString, "Expected Dc 264")?;
            self.expect_role(DcRole::EndTypeDef, "Expected Dc 263")?;
            let raw = self.read_escaped_literal_payload()?;
            ensure!(!raw.is_empty(), "Empty FileName segment");
            let mut seg = String::with_capacity(raw.len());
            for cp in raw {
                let uc = u32::try_from(cp)
                    .ok()
                    .and_then(char::from_u32)
                    .with_context(|| format!("Non-Unicode scalar {cp} in FileName"))?;
                seg.push(uc);
            }
            self.expect_role(
                DcRole::EndFormatRepresentation,
                "Expected Dc 512 closing FileName",
            )?;
            segs.push(seg);
        }
        self.expect_role(
            DcRole::EndFormatRepresentation,
            "Expected Dc 512 closing FilePath",
        )?;
        ensure!(!segs.is_empty(), "Empty legacy FilePath segment list");
        Ok(segs)
    }

    fn read_untyped_u64(&mut self) -> Result<u64> {
        let mut end = self.pos;
        while let Some(&tok) = self.tokens.get(end) {
            end = end.saturating_add(1);
            if self.token_fills(tok, DcRole::EndNumber) {
                break;
            }
        }
        ensure!(end > self.pos, "Expected Dc 6..Dc 7 number, found EOF");
        let slice_u128: Vec<u128> = self
            .tokens
            .get(self.pos..end)
            .context("Number slice out of bounds")?
            .iter()
            .copied()
            .map(DcChar::to_u128)
            .collect();
        let (val_u128, consumed) =
            read_dc_number_u128_with_resolver(&slice_u128, self.resolver)?;
        self.pos = self.pos.saturating_add(consumed);
        u64::try_from(val_u128).context("Untyped number literal exceeds u64")
    }

    fn peek_starts_type(&self) -> bool {
        let Some(tok) = self.peek() else {
            return false;
        };
        let u = tok.to_u128();
        tok.is_format()
            || self.resolver.token_fills_role(u, DcRole::BeginTypeDef)
            || self.resolver.token_fills_role(u, DcRole::TypeString)
            || self.resolver.token_fills_role(u, DcRole::TypeAtomDc)
            || self.resolver.token_fills_role(u, DcRole::TypeError)
            || self.resolver.token_fills_role(u, DcRole::StagelListType)
            || self.resolver.token_fills_role(u, DcRole::StagelBufType)
            || self.resolver.token_fills_role(u, DcRole::TypeTuple)
            || self.resolver.token_fills_role(u, DcRole::TypeOption)
            || self.resolver.token_fills_role(u, DcRole::TypeResult)
            || self.resolver.token_fills_role(u, DcRole::TypeStruct)
            || self.resolver.token_fills_role(u, DcRole::TypeNominal)
    }

    fn skip_general_or_raw_type(&mut self) -> Result<()> {
        let tok = self
            .peek()
            .context("Expected general or StageL/StageR type token, found EOF")?;
        if self.token_fills(tok, DcRole::BeginTypeDef) {
            self.pos = self.pos.saturating_add(1);
            let mut depth = 1usize;
            while depth > 0 {
                let t = self.next("Unclosed Dc 262..Dc 263 type header")?;
                if self.token_fills(t, DcRole::Escape) {
                    let _ = self.next("Expected escaped token inside Dc 262")?;
                    continue;
                }
                if self.token_fills(t, DcRole::BeginTypeDef) {
                    depth = depth.saturating_add(1);
                } else if self.token_fills(t, DcRole::EndTypeDef) {
                    depth = depth.saturating_sub(1);
                }
            }
            return Ok(());
        }
        let _ = self.read_raw_type()?;
        Ok(())
    }

    fn read_raw_type(&mut self) -> Result<RawType> {
        let tok = self.next("Expected StageL/StageR type token")?;
        let u = tok.to_u128();
        if self.token_fills(tok, DcRole::BeginTypeDef) {
            let inner = self.read_raw_type()?;
            self.expect_role(DcRole::EndTypeDef, "Expected Dc 263 EndTypeDef")?;
            return Ok(inner);
        }
        if tok.is_format() {
            for (fmt, out) in [
                (FormatId::Void, RawType::Void),
                (FormatId::Never, RawType::Never),
                (FormatId::Boolean, RawType::B),
                (FormatId::U8, RawType::U8),
                (FormatId::I32, RawType::I32),
                (FormatId::U32, RawType::U32),
                (FormatId::I64, RawType::I64),
                (FormatId::U64, RawType::U64),
                (FormatId::I128, RawType::I128),
                (FormatId::U128, RawType::U128),
                (FormatId::Integer, RawType::Int),
                (FormatId::Rational, RawType::Rat),
                (FormatId::DcMixed, RawType::S),
            ] {
                if self
                    .resolver
                    .is_equivalent_to(u, format_dc_u128(fmt)?)
                {
                    return Ok(out);
                }
            }
            bail!("Unrecognized Format Dc {tok} in StageL/StageR type position");
        }
        if self.token_fills(tok, DcRole::TypeAtomDc) {
            return Ok(RawType::Dc);
        }
        if self.token_fills(tok, DcRole::TypeString) {
            return Ok(RawType::Dcs);
        }
        if self.token_fills(tok, DcRole::TypeError) {
            return Ok(RawType::Error);
        }
        if self.token_fills(tok, DcRole::StagelListType) {
            return Ok(RawType::List(Box::new(self.read_raw_type()?)));
        }
        if self.token_fills(tok, DcRole::StagelBufType) {
            return Ok(RawType::Buf(Box::new(self.read_raw_type()?)));
        }
        if self.token_fills(tok, DcRole::TypeOption) {
            return Ok(RawType::Option(Box::new(self.read_raw_type()?)));
        }
        if self.token_fills(tok, DcRole::TypeResult) {
            return Ok(RawType::Result(Box::new(self.read_raw_type()?)));
        }
        if self.token_fills(tok, DcRole::TypeTuple) {
            self.expect_role(
                DcRole::BeginList,
                "Expected Dc 310 BeginList after TypeTuple",
            )?;
            if self.peek_fills(DcRole::BeginNumber) {
                let _ = self.read_untyped_u64()?;
            }
            self.skip_general_or_raw_type()?;
            let mut elems = Vec::new();
            let mut expect_elem = true;
            loop {
                let _ = self.peek().context("Unclosed TypeTuple slot list")?;
                if self.consume_if(DcRole::EndList) {
                    break;
                }
                if self.consume_if(DcRole::ListElementSeparator) {
                    ensure!(!expect_elem, "Unexpected Dc 312 in TypeTuple");
                    expect_elem = true;
                    continue;
                }
                ensure!(expect_elem, "Missing Dc 312 between TypeTuple slots");
                elems.push(self.read_raw_type()?);
                expect_elem = false;
            }
            return Ok(RawType::Tuple(elems));
        }
        if self.token_fills(tok, DcRole::TypeStruct) {
            return Ok(RawType::Struct(self.read_sym_ref()?));
        }
        if self.token_fills(tok, DcRole::TypeNominal) {
            return Ok(RawType::Nominal(self.read_sym_ref()?));
        }
        bail!("Unrecognized StageL/StageR type Token Dc {tok}");
    }

    fn read_typed_number_lit(&mut self) -> Result<IntLitValue> {
        self.expect_role(DcRole::BeginNumber, "Expected Dc 6 BeginNumber")?;
        let fmt_tok = self.next("Expected numeric format token after Dc 6")?;
        let fmt_u = fmt_tok.to_u128();
        let is_neg = self.consume_if(DcRole::Negative);
        let mut digits: Vec<u8> = Vec::new();
        let mut closed = false;
        while let Some(tok) = self.peek() {
            self.pos = self.pos.saturating_add(1);
            if self.token_fills(tok, DcRole::EndNumber) {
                closed = true;
                break;
            }
            let d = dc_base64_char_to_digit_with_resolver(tok, self.resolver)?;
            ensure!(d < 64, "Invalid Base64 padding inside integer literal");
            digits.push(d);
        }
        ensure!(
            closed && !digits.is_empty(),
            "Malformed Dc 6..Dc 7 typed number literal"
        );

        let is_fmt = |fmt: FormatId| -> Result<bool> {
            Ok(self.resolver.is_equivalent_to(fmt_u, format_dc_u128(fmt)?))
        };
        if is_fmt(FormatId::Integer)? {
            let limbs = base64_digits_to_bigint_limbs(&digits)?;
            return Ok(IntLitValue::BigInt {
                is_neg: is_neg && !limbs.is_empty(),
                limbs,
            });
        }

        let mut mag: u128 = 0;
        for &d in &digits {
            mag = mag
                .checked_mul(64)
                .and_then(|v| v.checked_add(u128::from(d)))
                .context("128-bit integer literal overflow")?;
        }
        if is_fmt(FormatId::U8)? {
            ensure!(!is_neg, "u8 literal cannot be negative");
            return Ok(IntLitValue::U8(u8::try_from(mag).context("u8 overflow")?));
        }
        if is_fmt(FormatId::U32)? {
            ensure!(!is_neg, "u32 literal cannot be negative");
            return Ok(IntLitValue::U32(
                u32::try_from(mag).context("u32 overflow")?,
            ));
        }
        if is_fmt(FormatId::U64)? {
            ensure!(!is_neg, "u64 literal cannot be negative");
            return Ok(IntLitValue::U64(
                u64::try_from(mag).context("u64 overflow")?,
            ));
        }
        if is_fmt(FormatId::U128)? {
            ensure!(!is_neg, "u128 literal cannot be negative");
            return Ok(IntLitValue::U128(mag));
        }
        if is_fmt(FormatId::I32)? {
            return Ok(IntLitValue::I32(decode_signed_i32(mag, is_neg)?));
        }
        if is_fmt(FormatId::I64)? {
            return Ok(IntLitValue::I64(decode_signed_i64(mag, is_neg)?));
        }
        if is_fmt(FormatId::I128)? {
            return Ok(IntLitValue::I128(decode_signed_i128(mag, is_neg)?));
        }
        bail!(
            "Unrecognized numeric format Token Dc {fmt_tok} in StageL/StageR literal"
        )
    }

    fn read_binary_bytes(&mut self) -> Result<Vec<u8>> {
        self.expect_role(
            DcRole::StartEncapsulationBinary,
            "Expected StartEncapsulationBinary",
        )?;
        let expected_len = if self.peek_fills(DcRole::BeginNumber) {
            let n = self.read_untyped_u64()?;
            Some(usize::try_from(n).context("Binary literal length exceeds usize")?)
        } else {
            None
        };
        let mut digits = Vec::new();
        let mut closed = false;
        while let Some(tok) = self.peek() {
            self.pos = self.pos.saturating_add(1);
            if self.token_fills(tok, DcRole::EndEncapsulationBinary) {
                closed = true;
                break;
            }
            digits.push(dc_base64_char_to_digit_with_resolver(tok, self.resolver)?);
        }
        ensure!(closed, "Unclosed binary literal");
        ensure!(
            digits.len().is_multiple_of(4),
            "Binary Base64 digit stream length {} is not a multiple of 4",
            digits.len()
        );
        let mut bytes = Vec::with_capacity((digits.len() / 4).saturating_mul(3));
        for chunk in digits.chunks_exact(4) {
            let d0 = *chunk.first().context("Missing base64 d0")?;
            let d1 = *chunk.get(1).context("Missing base64 d1")?;
            let d2 = *chunk.get(2).context("Missing base64 d2")?;
            let d3 = *chunk.get(3).context("Missing base64 d3")?;
            ensure!(d0 < 64 && d1 < 64, "Invalid base64 prefix padding");
            bytes.push((d0 << 2) | (d1 >> 4));
            if d2 < 64 {
                bytes.push(((d1 & 0x0F) << 4) | (d2 >> 2));
                if d3 < 64 {
                    bytes.push(((d2 & 0x03) << 6) | d3);
                }
            }
        }
        if let Some(exp) = expected_len {
            ensure!(
                bytes.len() == exp,
                "Decoded binary literal length {} != header {exp}",
                bytes.len()
            );
        }
        Ok(bytes)
    }

    fn read_params_and_slurpy(&mut self) -> Result<(Vec<ParamDecl>, bool)> {
        let mut params = Vec::new();
        while self.consume_if(DcRole::RoutineParam) {
            let ty = self.read_raw_type()?;
            let name = self.read_ident()?;
            params.push(ParamDecl { ty, name });
        }
        let mut is_slurpy = false;
        if self.consume_if(DcRole::ParamSlurpy) {
            self.expect_role(
                DcRole::RoutineParam,
                "Expected Dc 2205 RoutineParam after Dc 2223 ParamSlurpy",
            )?;
            let ty = self.read_raw_type()?;
            let name = self.read_ident()?;
            params.push(ParamDecl { ty, name });
            ensure!(
                !self.peek_fills(DcRole::RoutineParam)
                    && !self.peek_fills(DcRole::ParamSlurpy),
                "Trailing parameter after slurpy parameter"
            );
            is_slurpy = true;
        }
        Ok((params, is_slurpy))
    }

    fn skip_inline_test_blocks(&mut self) -> Result<()> {
        while self.consume_if(DcRole::BeginTestBlock) {
            let mut depth = 1usize;
            while depth > 0 {
                let t = self.next("Unclosed Dc 2206..Dc 2207 test block")?;
                if self.token_fills(t, DcRole::Escape) {
                    let _ = self.next("Expected escaped token inside test block")?;
                    continue;
                }
                if self.token_fills(t, DcRole::BeginTestBlock) {
                    depth = depth.saturating_add(1);
                } else if self.token_fills(t, DcRole::EndTestBlock) {
                    depth = depth.saturating_sub(1);
                }
            }
        }
        Ok(())
    }

    fn read_routine_decl(&mut self) -> Result<RawRoutineDecl> {
        self.expect_role(
            DcRole::BeginRoutineDecl,
            "Expected Dc 2203 BeginRoutineDecl",
        )?;
        let is_pub = self.read_bool("visibility boolean in Dc 2203")?;
        let dc_id = self.read_opt_atom_dc_u128()?;
        let ret_ty = self.read_raw_type()?;
        let name = self.read_ident()?;
        let (params, is_slurpy) = self.read_params_and_slurpy()?;
        self.skip_inline_test_blocks()?;
        let mut body = self.read_expr()?;
        self.expect_role(
            DcRole::EndRoutineDecl,
            "Expected Dc 2204 EndRoutineDecl",
        )?;
        let self_sym = match dc_id {
            Some(gid) => SymRef::Dc(gid),
            None => SymRef::Ident(name.clone()),
        };
        rewrite_outer_self_calls(&mut body, &self_sym, self.resolver);
        Ok(RawRoutineDecl {
            is_pub,
            dc_id,
            ret_ty,
            name,
            params,
            is_slurpy,
            body,
        })
    }

    fn read_anon_routine(
        &mut self,
        is_pub: bool,
        dc_id: Option<u128>,
        name: &str,
    ) -> Result<RawRoutineDecl> {
        self.expect_role(DcRole::BeginRoutine, "Expected Dc 2240 BeginRoutine")?;
        let ret_ty = self.read_raw_type()?;
        let (params, is_slurpy) = self.read_params_and_slurpy()?;
        self.skip_inline_test_blocks()?;
        let mut body = self.read_expr()?;
        self.expect_role(DcRole::EndRoutine, "Expected Dc 2241 EndRoutine")?;
        let self_sym = match dc_id {
            Some(gid) => SymRef::Dc(gid),
            None => SymRef::Ident(name.to_owned()),
        };
        rewrite_outer_self_calls(&mut body, &self_sym, self.resolver);
        Ok(RawRoutineDecl {
            is_pub,
            dc_id,
            ret_ty,
            name: name.to_owned(),
            params,
            is_slurpy,
            body,
        })
    }

    fn read_top_decl(&mut self) -> Result<DecodedGraphItem> {
        let _is_stagel_internal = self.consume_if(DcRole::StageLInternalItem);
        let tok = self
            .peek()
            .context("Expected top-level StageL/StageR declaration Token Dc")?;
        if self.token_fills(tok, DcRole::DeclareBrandType) {
            self.pos = self.pos.saturating_add(1);
            let is_pub = self.read_bool("isPub in Dc 2230 brand declaration")?;
            let is_opaque =
                self.read_bool("isOpaque in Dc 2230 brand declaration")?;
            let dc_id = self
                .read_opt_atom_dc_u128()?
                .or_else(|| self.fallback_meta.and_then(|(_, d, _)| d));
            let inner_ty = self.read_raw_type()?;
            let name = self.read_opt_decl_ident("__anon_brand")?;
            return Ok(DecodedGraphItem::Brand(RawBrandDecl {
                is_pub,
                is_opaque,
                dc_id,
                name,
                inner_ty,
            }));
        }
        if self.token_fills(tok, DcRole::BeginPositionalStructDecl) {
            self.pos = self.pos.saturating_add(1);
            let is_pub =
                self.read_bool("isPub in Dc 2217 positional struct")?;
            let dc_id = self
                .read_opt_atom_dc_u128()?
                .or_else(|| self.fallback_meta.and_then(|(_, d, _)| d));
            let name = self.read_opt_decl_ident("__anon_struct")?;
            let mut fields = Vec::new();
            while !self.consume_if(DcRole::EndPositionalStructDecl) {
                let ty = self.read_raw_type()?;
                fields.push(FieldDecl {
                    name: String::new(),
                    dc_id: None,
                    ty,
                });
            }
            ensure!(
                !fields.is_empty(),
                "Positional struct '{name}' has zero fields"
            );
            return Ok(DecodedGraphItem::Struct(RawStructDecl {
                is_named: false,
                is_pub,
                dc_id,
                name,
                fields,
            }));
        }
        if self.token_fills(tok, DcRole::BeginNamedStructDecl) {
            self.pos = self.pos.saturating_add(1);
            let is_pub = self.read_bool("isPub in Dc 2231 named struct")?;
            let dc_id = self
                .read_opt_atom_dc_u128()?
                .or_else(|| self.fallback_meta.and_then(|(_, d, _)| d));
            let name = self.read_opt_decl_ident("__anon_struct")?;
            let mut fields = Vec::new();
            while !self.consume_if(DcRole::EndNamedStructDecl) {
                self.expect_role(
                    DcRole::NamedStructFieldDecl,
                    "Expected NamedStructFieldDecl",
                )?;
                let ty = self.read_raw_type()?;
                let (fname, fdc) = self.read_member_ident_and_dc()?;
                fields.push(FieldDecl {
                    name: fname,
                    dc_id: fdc,
                    ty,
                });
            }
            ensure!(!fields.is_empty(), "Named struct '{name}' has zero fields");
            return Ok(DecodedGraphItem::Struct(RawStructDecl {
                is_named: true,
                is_pub,
                dc_id,
                name,
                fields,
            }));
        }
        if self.token_fills(tok, DcRole::BeginEnumDecl) {
            self.pos = self.pos.saturating_add(1);
            let is_pub = self.read_bool("isPub in Dc 2236 enum declaration")?;
            let dc_id = self
                .read_opt_atom_dc_u128()?
                .or_else(|| self.fallback_meta.and_then(|(_, d, _)| d));
            let name = self.read_opt_decl_ident("__anon_enum")?;
            let mut variants = Vec::new();
            while !self.consume_if(DcRole::EndEnumDecl) {
                self.expect_role(
                    DcRole::EnumVariantDecl,
                    "Expected EnumVariantDecl",
                )?;
                let payload = if self.consume_if(DcRole::OptionalAbsent) {
                    None
                } else {
                    Some(self.read_raw_type()?)
                };
                let (vname, vdc) = self.read_member_ident_and_dc()?;
                variants.push(VariantDecl {
                    name: vname,
                    dc_id: vdc,
                    payload,
                });
            }
            ensure!(!variants.is_empty(), "Enum '{name}' has zero variants");
            return Ok(DecodedGraphItem::Enum(RawEnumDecl {
                is_pub,
                dc_id,
                name,
                variants,
            }));
        }
        let is_pub_val = self.token_fills(tok, DcRole::DeclarePub);
        if is_pub_val || self.token_fills(tok, DcRole::DeclareConst) {
            self.pos = self.pos.saturating_add(1);
            let dc_id = self
                .read_opt_atom_dc_u128()?
                .or_else(|| self.fallback_meta.and_then(|(_, d, _)| d));
            let ty = self.read_raw_type()?;
            let name = self.read_opt_decl_ident("__anon_const")?;
            let value = self.read_expr()?;
            return Ok(DecodedGraphItem::Const(RawConstDecl {
                is_pub: is_pub_val,
                dc_id,
                ty,
                name,
                value,
            }));
        }
        if self.token_fills(tok, DcRole::BeginRoutineDecl) {
            return Ok(DecodedGraphItem::Routine(self.read_routine_decl()?));
        }
        bail!(
            "Unrecognized top-level StageL/StageR declaration Token Dc {tok} at index {}",
            self.pos
        )
    }

    fn read_module(&mut self, is_stager: bool) -> Result<DecodedGraphModule> {
        let (open_role, close_role) = if is_stager {
            (DcRole::BeginStagerModule, DcRole::EndStagerModule)
        } else {
            (DcRole::BeginModule, DcRole::EndModule)
        };
        self.expect_role(open_role, "Expected module opener")?;
        let namespace = if self.consume_if(DcRole::OptionalAbsent) {
            None
        } else if self.consume_if(DcRole::NamespaceDecl) {
            Some(self.read_module_path()?)
        } else {
            bail!(
                "Expected Dc 2194 NamespaceDecl or Dc 316 OptionalAbsent after module opener at index {}",
                self.pos
            );
        };

        let mut uses = Vec::new();
        while self.consume_if(DcRole::BeginUseImport) {
            let ns_segs = self.read_module_path()?;
            while !self.consume_if(DcRole::EndUseImport) {
                self.expect_role(
                    DcRole::UseImportItem,
                    "Expected Dc 2197 UseImportItem",
                )?;
                let target = self.read_sym_ref()?;
                let alias = if self.consume_if(DcRole::OptionalAbsent) {
                    None
                } else {
                    Some(self.read_ident()?)
                };
                uses.push(UseItem {
                    ns_segs: ns_segs.clone(),
                    target,
                    alias,
                });
            }
        }

        let mut structs = Vec::new();
        let mut brands = Vec::new();
        let mut enums = Vec::new();
        let mut consts = Vec::new();
        let mut routines = Vec::new();

        while !self.consume_if(close_role) {
            match self.read_top_decl()? {
                DecodedGraphItem::Struct(s) => structs.push(s),
                DecodedGraphItem::Brand(b) => brands.push(b),
                DecodedGraphItem::Enum(e) => enums.push(e),
                DecodedGraphItem::Const(c) => consts.push(c),
                DecodedGraphItem::Routine(r) => routines.push(r),
                DecodedGraphItem::Module(_) => {
                    bail!("Nested modules are forbidden in StageL/StageR")
                }
            }
        }

        Ok(DecodedGraphModule {
            is_stager,
            namespace,
            uses,
            structs,
            brands,
            enums,
            consts,
            routines,
        })
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Complete unified StageL 3 and StageR 3 Token-Dc expression grammar in one exhaustive match"
    )]
    fn read_expr(&mut self) -> Result<ExprNode> {
        let head_pos = self.pos;
        let tok = self.peek().context("Expected StageL/StageR expression")?;

        if self.consume_if(DcRole::BooleanTrue) {
            return Ok(ExprNode::Bool(true));
        }
        if self.consume_if(DcRole::BooleanFalse) {
            return Ok(ExprNode::Bool(false));
        }
        if self.peek_fills(DcRole::BeginNumber) {
            return Ok(ExprNode::Int(self.read_typed_number_lit()?));
        }
        if self.peek_fills(DcRole::StartEncapsulationBinary) {
            return Ok(ExprNode::Bytes(self.read_binary_bytes()?));
        }
        if self.consume_if(DcRole::BeginLiteral) {
            self.expect_role(
                DcRole::BeginTypeDef,
                "Expected Dc 262 BeginTypeDef after Dc 260 BeginLiteral",
            )?;
            let lit_ty_tok = self.next("Expected literal type Dc")?;
            self.expect_role(
                DcRole::EndTypeDef,
                "Expected Dc 263 EndTypeDef in literal header",
            )?;
            let payload = self.read_escaped_literal_payload()?;
            if self.token_fills(lit_ty_tok, DcRole::TypeString) {
                return Ok(ExprNode::StringLit(payload));
            }
            if self.token_fills(lit_ty_tok, DcRole::TypeAtomDc) {
                ensure!(
                    payload.len() == 1,
                    "Expected single atom Dc inside dc:... literal, found {}",
                    payload.len()
                );
                let dc_val = *payload.first().context("Missing dc literal payload")?;
                return Ok(ExprNode::DcLit(dc_val));
            }
            bail!("Unrecognized Dc 260..Dc 261 literal type {lit_ty_tok}");
        }
        if self.consume_if(DcRole::ErrorTagValue) {
            let kw = match self.read_sym_ref()? {
                SymRef::Ident(s) => s,
                SymRef::Dc(gid) => try_error_dc_to_keyword(gid, self.resolver)
                    .with_context(|| {
                        format!("Unrecognized StageR error tag Dc l{gid}")
                    })?
                    .to_owned(),
            };
            return Ok(ExprNode::ErrorTag(parse_error_tag_keyword(&kw)?));
        }
        if self.consume_if(DcRole::BeginStagelList) {
            let elem_ty = self.read_raw_type()?;
            let mut elems = Vec::new();
            while !self.consume_if(DcRole::EndStagelList) {
                elems.push(self.read_expr()?);
            }
            return Ok(ExprNode::List { elem_ty, elems });
        }
        if self.consume_if(DcRole::BeginTuple) {
            let arity_u64 = self.read_untyped_u64()?;
            let arity =
                usize::try_from(arity_u64).context("Tuple arity exceeds usize")?;
            let mut skipped = 0usize;
            while skipped < arity && self.peek_starts_type() {
                self.skip_general_or_raw_type()?;
                skipped = skipped.saturating_add(1);
            }
            let mut elems = Vec::with_capacity(arity);
            for i in 0..arity {
                if i > 0 {
                    self.expect_role(
                        DcRole::ListElementSeparator,
                        "Expected Dc 312 between tuple elements",
                    )?;
                }
                elems.push(self.read_expr()?);
            }
            self.expect_role(DcRole::EndTuple, "Expected EndTuple")?;
            return Ok(ExprNode::TupleNew(elems));
        }
        if self.consume_if(DcRole::BeginPositionalStructValue) {
            let target = self.read_sym_ref()?;
            let mut fields = Vec::new();
            while !self.consume_if(DcRole::EndPositionalStructValue) {
                fields.push(self.read_expr()?);
            }
            ensure!(
                !fields.is_empty(),
                "Positional structNew has zero field expressions"
            );
            return Ok(ExprNode::PosStructNew { target, fields });
        }
        if self.consume_if(DcRole::BeginNamedStructValue) {
            let target = self.read_sym_ref()?;
            let mut fields = Vec::new();
            while !self.consume_if(DcRole::EndNamedStructValue) {
                self.expect_role(
                    DcRole::NamedStructFieldInit,
                    "Expected NamedStructFieldInit",
                )?;
                let ftarget = self.read_sym_ref()?;
                let value = self.read_expr()?;
                fields.push(FieldInit {
                    target: ftarget,
                    value,
                });
            }
            ensure!(
                !fields.is_empty(),
                "Named structNew has zero field initializers"
            );
            return Ok(ExprNode::NamedStructNew { target, fields });
        }
        if self.consume_if(DcRole::GetPositionalFieldOp) {
            let base = Box::new(self.read_expr()?);
            let idx_u64 = self.read_untyped_u64()?;
            let index = u32::try_from(idx_u64)
                .context("Positional field index exceeds u32")?;
            return Ok(ExprNode::PosField { base, index });
        }
        if self.consume_if(DcRole::WithPositionalFieldOp) {
            let base = Box::new(self.read_expr()?);
            let idx_u64 = self.read_untyped_u64()?;
            let index = u32::try_from(idx_u64)
                .context("Positional with index exceeds u32")?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::PosWith { base, index, value });
        }
        if self.consume_if(DcRole::GetNamedFieldOp) {
            let base = Box::new(self.read_expr()?);
            let field = self.read_sym_ref()?;
            return Ok(ExprNode::NamedField { base, field });
        }
        if self.consume_if(DcRole::WithNamedFieldOp) {
            let base = Box::new(self.read_expr()?);
            let field = self.read_sym_ref()?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::NamedWith { base, field, value });
        }
        if self.consume_if(DcRole::StagelBufNew) {
            let elem_ty = self.read_raw_type()?;
            let cap = Box::new(self.read_expr()?);
            return Ok(ExprNode::BufNew { elem_ty, cap });
        }
        if self.consume_if(DcRole::TypedValueRef) {
            let ty = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(self.read_raw_type()?)
            };
            let target = self.read_sym_ref()?;
            return Ok(ExprNode::ValueRef { ty, target });
        }
        if self.consume_if(DcRole::DeclareLet) {
            let ty = self.read_raw_type()?;
            let name = self.read_ident()?;
            let init = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(Box::new(self.read_expr()?))
            };
            return Ok(ExprNode::Let { ty, name, init });
        }
        if self.consume_if(DcRole::DeclareConst) {
            let _dc_id = self.read_opt_atom_dc_u128()?;
            let ty = self.read_raw_type()?;
            let name = self.read_ident()?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::Const { ty, name, value });
        }
        if self.consume_if(DcRole::AssignSet) {
            let ty = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(self.read_raw_type()?)
            };
            let name = self.read_ident()?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::Set { ty, name, value });
        }
        if self.peek_fills(DcRole::BeginRoutineDecl) {
            return Ok(ExprNode::NestedRoutine(Box::new(
                self.read_routine_decl()?,
            )));
        }
        if self.consume_if(DcRole::BeginRoutineCall) {
            if self.peek_fills(DcRole::BeginRoutine) {
                let anon_name = format!("__anon_inline_{head_pos}");
                let routine =
                    Box::new(self.read_anon_routine(false, None, &anon_name)?);
                let mut args = Vec::new();
                while !self.consume_if(DcRole::EndRoutineCall) {
                    args.push(self.read_expr()?);
                }
                return Ok(ExprNode::InlineCall { routine, args });
            }
            let target = self.read_sym_ref()?;
            let mut args = Vec::new();
            while !self.consume_if(DcRole::EndRoutineCall) {
                args.push(self.read_expr()?);
            }
            return Ok(ExprNode::Call { target, args });
        }
        if self.consume_if(DcRole::BeginCodeBlock) {
            let mut stmts = Vec::new();
            while !self.consume_if(DcRole::EndCodeBlock) {
                stmts.push(self.read_expr()?);
            }
            if stmts.is_empty() {
                return Ok(ExprNode::Nop);
            }
            return Ok(ExprNode::Block(stmts));
        }
        if self.consume_if(DcRole::IfConditional) {
            let cond = Box::new(self.read_expr()?);
            let then_br = Box::new(self.read_expr()?);
            let else_br = Box::new(self.read_expr()?);
            return Ok(ExprNode::If {
                cond,
                then_br,
                else_br,
            });
        }
        if self.consume_if(DcRole::WhileLoop) {
            let cond = Box::new(self.read_expr()?);
            let body = Box::new(self.read_expr()?);
            return Ok(ExprNode::While { cond, body });
        }
        if self.consume_if(DcRole::ForEach) {
            let elem_ty = self.read_raw_type()?;
            let elem_name = self.read_ident()?;
            let list = Box::new(self.read_expr()?);
            let body = Box::new(self.read_expr()?);
            return Ok(ExprNode::ForEach {
                elem_ty,
                elem_name,
                list,
                body,
            });
        }
        if self.consume_if(DcRole::BreakLoop) {
            return Ok(ExprNode::Break);
        }
        if self.consume_if(DcRole::ContinueLoop) {
            return Ok(ExprNode::Continue);
        }
        if self.consume_if(DcRole::ReturnRoutine) {
            let val = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(Box::new(self.read_expr()?))
            };
            return Ok(ExprNode::Return(val));
        }
        if self.consume_if(DcRole::FaultTrap) {
            return Ok(ExprNode::Fault);
        }
        if self.consume_if(DcRole::NoOp) {
            return Ok(ExprNode::Nop);
        }
        if self.consume_if(DcRole::ConvertOp) {
            let expr = Box::new(self.read_expr()?);
            let dst_ty = self.read_raw_type()?;
            return Ok(ExprNode::CheckedConv { dst_ty, expr });
        }
        if self.consume_if(DcRole::BitcastOp) {
            let expr = Box::new(self.read_expr()?);
            let dst_ty = self.read_raw_type()?;
            return Ok(ExprNode::Bitcast { dst_ty, expr });
        }
        if self.consume_if(DcRole::TotalConvertOp) {
            let expr = Box::new(self.read_expr()?);
            let dst_ty = self.read_raw_type()?;
            return Ok(ExprNode::TotalConv { dst_ty, expr });
        }
        if self.consume_if(DcRole::EnumVariantValue) {
            let target = self.read_sym_ref()?;
            let variant = self.read_sym_ref()?;
            let payload = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(Box::new(self.read_expr()?))
            };
            return Ok(ExprNode::EnumVariant {
                target,
                variant,
                payload,
            });
        }
        if self.consume_if(DcRole::OptionNoneValue) {
            return Ok(ExprNode::OptionNone(self.read_raw_type()?));
        }
        if self.consume_if(DcRole::OptionSomeValue) {
            let inner_ty = self.read_raw_type()?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::OptionSome { inner_ty, value });
        }
        if self.consume_if(DcRole::ResultOkValue) {
            let ok_ty = self.read_raw_type()?;
            let value = Box::new(self.read_expr()?);
            return Ok(ExprNode::ResultOk { ok_ty, value });
        }
        if self.consume_if(DcRole::ResultErrValue) {
            let ok_ty = self.read_raw_type()?;
            let err = Box::new(self.read_expr()?);
            return Ok(ExprNode::ResultErr { ok_ty, err });
        }
        if self.consume_if(DcRole::WrapNominalOp) {
            let inner = Box::new(self.read_expr()?);
            let target_ty = self.read_raw_type()?;
            return Ok(ExprNode::WrapNominal { target_ty, inner });
        }
        if self.consume_if(DcRole::UnwrapNominalOp) {
            return Ok(ExprNode::UnwrapNominal(Box::new(self.read_expr()?)));
        }
        if self.consume_if(DcRole::PropagateOp) {
            return Ok(ExprNode::Propagate(Box::new(self.read_expr()?)));
        }
        if self.consume_if(DcRole::BeginMatch) {
            let scrutinee = Box::new(self.read_expr()?);
            let mut arms = Vec::new();
            while self.consume_if(DcRole::MatchCaseArm) {
                let variant = match self.read_sym_ref()? {
                    SymRef::Ident(s) => SymRef::Ident(s),
                    SymRef::Dc(gid) => {
                        if let Some(kw) =
                            try_error_dc_to_keyword(gid, self.resolver)
                        {
                            SymRef::Ident(kw.to_owned())
                        } else {
                            SymRef::Dc(gid)
                        }
                    }
                };
                let bind = if self.consume_if(DcRole::OptionalAbsent) {
                    self.expect_role(
                        DcRole::OptionalAbsent,
                        "Expected second Dc 316 OptionalAbsent for unit match arm",
                    )?;
                    None
                } else {
                    let bty = self.read_raw_type()?;
                    let bname = self.read_ident()?;
                    Some((bty, bname))
                };
                let body = self.read_expr()?;
                arms.push(MatchArm {
                    variant,
                    bind,
                    body,
                });
            }
            let fallback = if self.consume_if(DcRole::OptionalAbsent) {
                None
            } else {
                Some(Box::new(self.read_expr()?))
            };
            self.expect_role(DcRole::EndMatch, "Expected Dc 2457 EndMatch")?;
            return Ok(ExprNode::Match {
                scrutinee,
                arms,
                fallback,
            });
        }

        if let Some(sid) = short_id_of(tok) {
            if is_unary_op_sid(sid) {
                self.pos = self.pos.saturating_add(1);
                let arg = Box::new(self.read_expr()?);
                return Ok(ExprNode::Unary { op_sid: sid, arg });
            }
            if is_binary_op_sid(sid) {
                self.pos = self.pos.saturating_add(1);
                let left = Box::new(self.read_expr()?);
                let right = Box::new(self.read_expr()?);
                return Ok(ExprNode::Binary {
                    op_sid: sid,
                    left,
                    right,
                });
            }
            if is_ternary_op_sid(sid) {
                self.pos = self.pos.saturating_add(1);
                let a = Box::new(self.read_expr()?);
                let b = Box::new(self.read_expr()?);
                let c = Box::new(self.read_expr()?);
                return Ok(ExprNode::Ternary {
                    op_sid: sid,
                    a,
                    b,
                    c,
                });
            }
        }

        bail!(
            "Unrecognized StageL/StageR expression Token Dc {tok} at index {head_pos}"
        )
    }
}
