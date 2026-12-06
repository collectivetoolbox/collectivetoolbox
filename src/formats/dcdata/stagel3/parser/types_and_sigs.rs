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

//! Type, binding, routine signature, literal, namespace, and built-in operator
//! parsers for StageL 3 (`.sl3`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::super::ast::{
    BinaryOp, Span, StageLType, StructTypeRef, SymbolTarget, TernaryOp,
    TypedIntLit, UnaryOp, parse_dc_shorthand,
};
use super::lexer::{LexKind, LexToken};
use super::{
    BUILTIN_TYPE_WORDS, check_routine_decl_ident, check_valid_ident,
    contains_ascii_ci, is_valid_ident,
};
use std::str::FromStr;

pub(super) fn parse_type_segments(
    segs: &[&str],
    span: Span,
) -> Result<StageLType> {
    let Some((&head, tail)) = segs.split_first() else {
        bail!("Empty type at {span}");
    };
    if tail.is_empty() {
        return match head {
            "b" => Ok(StageLType::B),
            "u8" => Ok(StageLType::U8),
            "i32" => Ok(StageLType::I32),
            "u32" => Ok(StageLType::U32),
            "i64" => Ok(StageLType::I64),
            "u64" => Ok(StageLType::U64),
            "void" => Ok(StageLType::Void),
            "never" => Ok(StageLType::Never),
            "dc" => {
                bail!(
                    "Bare 'dc' type requires a shorthand (write 'dc/<shorthand>') at {span}"
                )
            }
            "l" | "buf" | "tup" | "v" => {
                bail!(
                    "Parameterized type '{head}' requires a type argument at {span}"
                )
            }
            other if contains_ascii_ci(BUILTIN_TYPE_WORDS, other) => {
                bail!(
                    "Built-in StageR 3 type '{other}' at {span} is not available in StageL 3"
                )
            }
            other if is_valid_ident(other) => {
                Ok(StageLType::Struct(StructTypeRef::Ident(other.to_owned())))
            }
            other => bail!("Unknown type '{other}' at {span}"),
        };
    }
    if head == "dc" && tail.len() == 1 {
        let sh = *tail.first().with_context(|| {
            format!("Missing Dc shorthand in type at {span}")
        })?;
        let dc = parse_dc_shorthand(sh)?;
        return Ok(StageLType::Struct(StructTypeRef::Dc(dc)));
    }
    match head {
        "l" => Ok(StageLType::List(Box::new(parse_type_segments(tail, span)?))),
        "buf" => {
            Ok(StageLType::Buf(Box::new(parse_type_segments(tail, span)?)))
        }
        other => bail!("Unknown compound type constructor '{other}' at {span}"),
    }
}

pub(super) fn parse_tup_type_outer_ctors(word: &str) -> Option<Vec<&str>> {
    let prefix = word.strip_suffix(':')?;
    let segs: Vec<&str> = prefix.split('/').collect();
    if segs.last() != Some(&"tup") {
        return None;
    }
    let outer = segs.get(..segs.len().saturating_sub(1))?;
    let ok = outer.iter().all(|&s| s == "l" || s == "buf");
    if ok { Some(outer.to_vec()) } else { None }
}

fn wrap_outer_type_ctors(mut ty: StageLType, outer: &[&str]) -> StageLType {
    for &ctor in outer.iter().rev() {
        ty = match ctor {
            "l" => StageLType::List(Box::new(ty)),
            _ => StageLType::Buf(Box::new(ty)),
        };
    }
    ty
}

fn skip_non_dc_comments(tokens: &[LexToken], pos: &mut usize) -> Result<()> {
    while let Some(tok) = tokens.get(*pos) {
        let LexKind::Comment { dc_directive, .. } = &tok.kind else {
            break;
        };
        ensure!(
            dc_directive.is_none(),
            "': @dc' directive comment at {} is only allowed directly above top-level declarations",
            tok.span
        );
        *pos = pos.saturating_add(1);
    }
    Ok(())
}

fn parse_tuple_type_tail_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    open_span: Span,
    outer_ctors: &[&str],
) -> Result<(StageLType, LexToken)> {
    let mut elems = Vec::new();
    let close_tok = loop {
        skip_non_dc_comments(tokens, pos)?;
        let next = tokens.get(*pos).with_context(|| {
            format!("Unclosed 'tup:' type starting at {open_span}")
        })?;
        if matches!(next.kind, LexKind::DoubleColon) {
            let ct = next.clone();
            *pos = pos.saturating_add(1);
            break ct;
        }
        let (elem_ty, _) =
            parse_type_from_tokens(tokens, pos, "tuple slot type")?;
        elems.push(elem_ty);
    };
    let ty = wrap_outer_type_ctors(StageLType::Tuple(elems), outer_ctors);
    Ok((ty, close_tok))
}

pub(super) fn parse_type_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    ctx_desc: &str,
) -> Result<(StageLType, LexToken)> {
    skip_non_dc_comments(tokens, pos)?;
    let tok = tokens
        .get(*pos)
        .with_context(|| format!("Expected {ctx_desc}, found EOF"))?
        .clone();
    let LexKind::Word(ref w) = tok.kind else {
        bail!("Expected {ctx_desc} at {}, found {:?}", tok.span, tok.kind);
    };
    *pos = pos.saturating_add(1);
    if let Some(outer_ctors) = parse_tup_type_outer_ctors(w) {
        return parse_tuple_type_tail_from_tokens(
            tokens,
            pos,
            tok.span,
            &outer_ctors,
        );
    }
    let segs: Vec<&str> = w.split('/').collect();
    let ty = parse_type_segments(&segs, tok.span)?;
    Ok((ty, tok))
}

pub(super) fn parse_colon_type_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    ctx_desc: &str,
) -> Result<(StageLType, LexToken)> {
    skip_non_dc_comments(tokens, pos)?;
    let tok = tokens
        .get(*pos)
        .with_context(|| format!("Expected {ctx_desc}, found EOF"))?
        .clone();
    let LexKind::Word(ref w) = tok.kind else {
        bail!("Expected {ctx_desc} at {}, found {:?}", tok.span, tok.kind);
    };
    if parse_tup_type_outer_ctors(w).is_some() {
        let (ty, close_tok) = parse_type_from_tokens(tokens, pos, ctx_desc)?;
        let colon_tok = tokens
            .get(*pos)
            .with_context(|| {
                format!(
                    "Expected ':' immediately after '{ty}' for {ctx_desc} at {}",
                    close_tok.span
                )
            })?
            .clone();
        ensure!(
            colon_tok.span.line == close_tok.span.line
                && colon_tok.span.col == close_tok.end_col
                && matches!(&colon_tok.kind, LexKind::Word(cw) if cw == ":"),
            "Expected ':' attached immediately after '{ty}' for {ctx_desc} at {} (write '{ty}:')",
            close_tok.span
        );
        *pos = pos.saturating_add(1);
        return Ok((ty, tok));
    }
    let without_colon = w.strip_suffix(':').with_context(|| {
        format!(
            "Expected ':' after {ctx_desc} '{w}' at {} (write '{w}:')",
            tok.span
        )
    })?;
    *pos = pos.saturating_add(1);
    let segs: Vec<&str> = without_colon.split('/').collect();
    let ty = parse_type_segments(&segs, tok.span)?;
    Ok((ty, tok))
}

fn parse_typed_name(word: &str, span: Span) -> Result<(StageLType, String)> {
    let segs: Vec<&str> = word.split('/').collect();
    ensure!(
        segs.len() >= 2,
        "Expected 'TYPE/name' identifier at {span}, found '{word}'"
    );
    let Some((&name, type_segs)) = segs.split_last() else {
        bail!("Invalid typed identifier '{word}' at {span}");
    };
    check_valid_ident(name, span, "binding")?;
    let ty = parse_type_segments(type_segs, span)?;
    Ok((ty, name.to_owned()))
}

fn parse_attached_tup_suffix_name(
    tokens: &[LexToken],
    pos: &mut usize,
    close_tok: &LexToken,
    ty: &StageLType,
    is_routine: bool,
    allow_std_builtin_overloads: bool,
) -> Result<String> {
    let subject = if is_routine {
        format!("routine return type '{ty}'")
    } else {
        format!("'{ty}'")
    };
    let after_desc = if is_routine {
        "after routine return type"
    } else {
        "immediately after"
    };
    let name_tok = tokens
        .get(*pos)
        .with_context(|| {
            format!(
                "Expected '/name' immediately after {subject} at {}",
                close_tok.span
            )
        })?
        .clone();
    ensure!(
        name_tok.span.line == close_tok.span.line
            && name_tok.span.col == close_tok.end_col,
        "Expected '/name' attached with no whitespace after {subject} at {}",
        close_tok.span
    );
    let LexKind::Word(ref nw) = name_tok.kind else {
        if is_routine {
            bail!("Expected '/name' {after_desc} at {}", name_tok.span);
        }
        bail!(
            "Expected '/name' {after_desc} {subject} at {}",
            name_tok.span
        );
    };
    let name = nw.strip_prefix('/').with_context(|| {
        if is_routine {
            format!(
                "Expected '/name' {after_desc} at {}, found '{nw}'",
                name_tok.span
            )
        } else {
            format!(
                "Expected '/name' {after_desc} {subject} at {}, found '{nw}'",
                name_tok.span
            )
        }
    })?;
    if is_routine {
        ensure!(
            !name.contains('/'),
            "Invalid routine name '{nw}' at {}",
            name_tok.span
        );
        check_routine_decl_ident(
            name,
            name_tok.span,
            allow_std_builtin_overloads,
        )?;
    } else {
        ensure!(
            !name.contains('/'),
            "Expected single binding name after '{ty}/' at {}, found '{nw}'",
            name_tok.span
        );
        check_valid_ident(name, name_tok.span, "binding")?;
    }
    *pos = pos.saturating_add(1);
    Ok(name.to_owned())
}

pub(super) fn parse_typed_name_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    ctx_desc: &str,
) -> Result<(StageLType, String, Span)> {
    skip_non_dc_comments(tokens, pos)?;
    let tok = tokens
        .get(*pos)
        .with_context(|| format!("Expected 'TYPE/name' {ctx_desc}, found EOF"))?
        .clone();
    let LexKind::Word(ref tw) = tok.kind else {
        bail!("Expected 'TYPE/name' {ctx_desc} at {}", tok.span);
    };
    if parse_tup_type_outer_ctors(tw).is_some() {
        let (ty, close_tok) = parse_type_from_tokens(tokens, pos, ctx_desc)?;
        let name = parse_attached_tup_suffix_name(
            tokens, pos, &close_tok, &ty, false, false,
        )?;
        return Ok((ty, name, tok.span));
    }
    *pos = pos.saturating_add(1);
    let (ty, name) = parse_typed_name(tw, tok.span)?;
    Ok((ty, name, tok.span))
}

pub(super) fn parse_colon_typed_name_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    ctx_desc: &str,
) -> Result<(StageLType, String, Span)> {
    skip_non_dc_comments(tokens, pos)?;
    let tok = tokens
        .get(*pos)
        .with_context(|| {
            format!("Expected 'TYPE/name:' binding {ctx_desc}, found EOF")
        })?
        .clone();
    let LexKind::Word(ref tw) = tok.kind else {
        bail!(
            "Expected 'TYPE/name:' binding {ctx_desc} at {}",
            tok.span
        );
    };
    if parse_tup_type_outer_ctors(tw).is_some() {
        let (ty, close_tok) = parse_type_from_tokens(tokens, pos, ctx_desc)?;
        let name_tok = tokens
            .get(*pos)
            .with_context(|| {
                format!(
                    "Expected '/name:' immediately after '{ty}' at {}",
                    close_tok.span
                )
            })?
            .clone();
        ensure!(
            name_tok.span.line == close_tok.span.line
                && name_tok.span.col == close_tok.end_col,
            "Expected '/name:' attached with no whitespace after '{ty}' at {}",
            close_tok.span
        );
        let LexKind::Word(ref nw) = name_tok.kind else {
            bail!(
                "Expected '/name:' immediately after '{ty}' at {}",
                name_tok.span
            );
        };
        let raw_after_slash = nw.strip_prefix('/').with_context(|| {
            format!(
                "Expected '/name:' immediately after '{ty}' at {}, found '{nw}'",
                name_tok.span
            )
        })?;
        let name = raw_after_slash.strip_suffix(':').with_context(|| {
            format!(
                "Expected ':' after binding '{ty}/{raw_after_slash}' {ctx_desc} at {} (write '{ty}/{raw_after_slash}:')",
                name_tok.span
            )
        })?;
        ensure!(
            !name.contains('/'),
            "Expected single binding name after '{ty}/' at {}, found '{nw}'",
            name_tok.span
        );
        check_valid_ident(name, name_tok.span, "binding")?;
        *pos = pos.saturating_add(1);
        return Ok((ty, name.to_owned(), tok.span));
    }
    let without_colon = tw.strip_suffix(':').with_context(|| {
        format!(
            "Expected ':' after binding '{tw}' {ctx_desc} at {} (write '{tw}:')",
            tok.span
        )
    })?;
    *pos = pos.saturating_add(1);
    let (ty, name) = parse_typed_name(without_colon, tok.span)?;
    Ok((ty, name, tok.span))
}

pub(super) fn parse_optional_typed_name_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    ctx_desc: &str,
) -> Result<(Option<StageLType>, String, Span)> {
    skip_non_dc_comments(tokens, pos)?;
    let tok = tokens
        .get(*pos)
        .with_context(|| {
            format!("Expected '/name' or 'TYPE/name' {ctx_desc}, found EOF")
        })?
        .clone();
    let LexKind::Word(ref tw) = tok.kind else {
        bail!("Expected '/name' or 'TYPE/name' {ctx_desc} at {}", tok.span);
    };
    if let Some(name) = tw.strip_prefix('/') {
        ensure!(
            !name.contains('/'),
            "Expected '/name' or 'TYPE/name' identifier at {}, found '{tw}'",
            tok.span
        );
        check_valid_ident(name, tok.span, "binding")?;
        *pos = pos.saturating_add(1);
        return Ok((None, name.to_owned(), tok.span));
    }
    let (ty, name, sp) = parse_typed_name_from_tokens(tokens, pos, ctx_desc)?;
    Ok((Some(ty), name, sp))
}

pub(super) fn parse_value_ref_word(
    word: &str,
    span: Span,
) -> Result<(Option<StageLType>, SymbolTarget)> {
    if let Some(sh) = word.strip_prefix("/dc/") {
        let dc = parse_dc_shorthand(sh)?;
        return Ok((None, SymbolTarget::Dc(dc)));
    }
    if let Some(name) = word.strip_prefix('/') {
        ensure!(
            !name.contains('/'),
            "Expected '/name' or '/dc/<shorthand>' at {span}, found '{word}'"
        );
        check_valid_ident(name, span, "binding")?;
        return Ok((None, SymbolTarget::Ident(name.to_owned())));
    }
    let segs: Vec<&str> = word.split('/').collect();
    if segs.len() >= 3 && segs.get(segs.len().saturating_sub(2)) == Some(&"dc")
    {
        let type_segs =
            segs.get(..segs.len().saturating_sub(2)).with_context(|| {
                format!("Invalid Dc value reference '{word}' at {span}")
            })?;
        let sh = segs.last().copied().with_context(|| {
            format!("Missing Dc shorthand in '{word}' at {span}")
        })?;
        let ty = parse_type_segments(type_segs, span)?;
        let dc = parse_dc_shorthand(sh)?;
        return Ok((Some(ty), SymbolTarget::Dc(dc)));
    }
    let (ty, name) = parse_typed_name(word, span)?;
    Ok((Some(ty), SymbolTarget::Ident(name)))
}

fn parse_routine_sig_token(
    word: &str,
    span: Span,
    allow_std_builtin_overloads: bool,
) -> Result<(StageLType, String)> {
    let segs: Vec<&str> = word.split('/').collect();
    ensure!(
        segs.len() >= 3 && segs.first() == Some(&"v"),
        "Expected routine signature 'v/RETURN/name' at {span}, found '{word}'"
    );
    let Some((&name, prefix)) = segs.split_last() else {
        bail!("Invalid routine signature '{word}' at {span}");
    };
    check_routine_decl_ident(name, span, allow_std_builtin_overloads)?;
    let ret_segs = prefix.get(1..).with_context(|| {
        format!("Missing return type in routine signature '{word}' at {span}")
    })?;
    let return_type = parse_type_segments(ret_segs, span)?;
    Ok((return_type, name.to_owned()))
}

pub(super) fn parse_routine_sig_from_tokens(
    tokens: &[LexToken],
    pos: &mut usize,
    allow_std_builtin_overloads: bool,
) -> Result<(StageLType, String, Span)> {
    let sig_tok = tokens
        .get(*pos)
        .context("Expected routine signature 'v/RETURN/name'")?
        .clone();
    let LexKind::Word(ref sig_word) = sig_tok.kind else {
        bail!(
            "Expected routine signature 'v/RETURN/name' at {}",
            sig_tok.span
        );
    };
    if let Some(after_v) = sig_word.strip_prefix("v/")
        && let Some(outer_ctors) = parse_tup_type_outer_ctors(after_v)
    {
        *pos = pos.saturating_add(1);
        let (return_type, close_tok) = parse_tuple_type_tail_from_tokens(
            tokens,
            pos,
            sig_tok.span,
            &outer_ctors,
        )?;
        let name = parse_attached_tup_suffix_name(
            tokens,
            pos,
            &close_tok,
            &return_type,
            true,
            allow_std_builtin_overloads,
        )?;
        return Ok((return_type, name, sig_tok.span));
    }
    let (return_type, name) = parse_routine_sig_token(
        sig_word,
        sig_tok.span,
        allow_std_builtin_overloads,
    )?;
    *pos = pos.saturating_add(1);
    Ok((return_type, name, sig_tok.span))
}

fn is_anon_routine_ret_only_at(
    word: &str,
    span: Span,
    tokens: &[LexToken],
    mut after_head: usize,
) -> bool {
    let Some(after_v) = word.strip_prefix("v/") else {
        return false;
    };
    if let Some(outer_ctors) = parse_tup_type_outer_ctors(after_v) {
        let Ok((_, close_tok)) = parse_tuple_type_tail_from_tokens(
            tokens,
            &mut after_head,
            span,
            &outer_ctors,
        ) else {
            return false;
        };
        if let Some(next_tok) = tokens.get(after_head)
            && next_tok.span.line == close_tok.span.line
            && next_tok.span.col == close_tok.end_col
            && let LexKind::Word(ref nw) = next_tok.kind
            && nw.starts_with('/')
        {
            return false;
        }
        return true;
    }
    let ret_segs: Vec<&str> = after_v.split('/').collect();
    parse_type_segments(&ret_segs, span).is_ok()
}

pub(super) fn is_named_routine_sig_at(
    tokens: &[LexToken],
    idx: usize,
    allow_std_builtin_overloads: bool,
) -> bool {
    let Some(tok) = tokens.get(idx) else {
        return false;
    };
    let LexKind::Word(ref w) = tok.kind else {
        return false;
    };
    if !w.starts_with("v/") {
        return false;
    }
    if is_anon_routine_ret_only_at(w, tok.span, tokens, idx.saturating_add(1)) {
        return false;
    }
    let mut sig_pos = idx;
    parse_routine_sig_from_tokens(
        tokens,
        &mut sig_pos,
        allow_std_builtin_overloads,
    )
    .is_ok()
}

fn parse_fixed_int<T>(
    ty_part: &str,
    val_part: &str,
    word: &str,
    span: Span,
) -> Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    val_part.parse().with_context(|| {
        format!("Invalid {ty_part} literal '{word}' at {span}")
    })
}

pub(super) fn parse_typed_int_literal(
    word: &str,
    span: Span,
) -> Result<Option<TypedIntLit>> {
    let Some((ty_part, val_part)) = word.split_once(':') else {
        return Ok(None);
    };
    if val_part.is_empty() {
        return Ok(None);
    }
    let lit = match ty_part {
        "u8" => {
            TypedIntLit::U8(parse_fixed_int(ty_part, val_part, word, span)?)
        }
        "i32" => {
            TypedIntLit::I32(parse_fixed_int(ty_part, val_part, word, span)?)
        }
        "u32" => {
            TypedIntLit::U32(parse_fixed_int(ty_part, val_part, word, span)?)
        }
        "i64" => {
            TypedIntLit::I64(parse_fixed_int(ty_part, val_part, word, span)?)
        }
        "u64" => {
            TypedIntLit::U64(parse_fixed_int(ty_part, val_part, word, span)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(lit))
}

pub(super) fn parse_list_opener(
    word: &str,
    span: Span,
) -> Result<Option<StageLType>> {
    let Some(prefix) = word.strip_suffix(':') else {
        return Ok(None);
    };
    let segs: Vec<&str> = prefix.split('/').collect();
    if segs.first() == Some(&"l")
        && segs.len() >= 2
        && segs.last() != Some(&"tup")
    {
        let elem_segs = segs.get(1..).with_context(|| {
            format!("Missing list element type in '{word}' at {span}")
        })?;
        let elem_ty = parse_type_segments(elem_segs, span)?;
        return Ok(Some(elem_ty));
    }
    Ok(None)
}

pub(super) fn parse_ns_decl_segments(
    raw: &str,
    span: Span,
) -> Result<Vec<String>> {
    if raw.contains('/') {
        ensure!(
            !raw.ends_with(':'),
            "Multi-segment 'ns {raw}' at {span} must not end with ':' (write 'ns {}.')",
            raw.trim_end_matches(':')
        );
        parse_namespace_segments(raw, span)
    } else {
        let single = raw.strip_suffix(':').with_context(|| {
            format!(
                "Single-segment 'ns {raw}' at {span} requires a trailing ':' (write 'ns {raw}:.')"
            )
        })?;
        parse_namespace_segments(single, span)
    }
}

pub(super) fn parse_namespace_segments(
    raw: &str,
    span: Span,
) -> Result<Vec<String>> {
    ensure!(!raw.is_empty(), "Empty namespace path at {span}");
    let mut out = Vec::new();
    for seg in raw.split('/') {
        ensure!(
            !seg.is_empty() && !seg.contains(':') && !seg.contains('\\'),
            "Invalid namespace path segment '{seg}' in '{raw}' at {span}"
        );
        ensure!(
            seg != "." && seg != "..",
            "Relative segment '{seg}' is disallowed in namespace path '{raw}' at {span}"
        );
        out.push(seg.to_owned());
    }
    Ok(out)
}

pub(super) fn match_unary_op(word: &str) -> Option<UnaryOp> {
    let op = match word {
        "neg" => UnaryOp::Neg,
        "bitNot" => UnaryOp::BitNot,
        "not" => UnaryOp::Not,
        "clz" => UnaryOp::Clz,
        "ctz" => UnaryOp::Ctz,
        "popcnt" => UnaryOp::Popcnt,
        "len" => UnaryOp::Len,
        "bufFreeze" => UnaryOp::BufFreeze,
        "requestCapability" => UnaryOp::RequestCapability,
        _ => return None,
    };
    Some(op)
}

pub(super) fn match_binary_op(word: &str) -> Option<BinaryOp> {
    let op = match word {
        "add" => BinaryOp::Add,
        "sub" => BinaryOp::Sub,
        "mul" => BinaryOp::Mul,
        "div" => BinaryOp::Div,
        "rem" => BinaryOp::Rem,
        "wrapAdd" => BinaryOp::WrapAdd,
        "wrapSub" => BinaryOp::WrapSub,
        "wrapMul" => BinaryOp::WrapMul,
        "bitAnd" => BinaryOp::BitAnd,
        "bitOr" => BinaryOp::BitOr,
        "bitXor" => BinaryOp::BitXor,
        "shl" => BinaryOp::Shl,
        "shr" => BinaryOp::Shr,
        "rotl" => BinaryOp::Rotl,
        "rotr" => BinaryOp::Rotr,
        "and" => BinaryOp::And,
        "or" => BinaryOp::Or,
        "eq" => BinaryOp::Eq,
        "ne" => BinaryOp::Ne,
        "lt" => BinaryOp::Lt,
        "le" => BinaryOp::Le,
        "gt" => BinaryOp::Gt,
        "ge" => BinaryOp::Ge,
        "get" => BinaryOp::Get,
        "concat" => BinaryOp::Concat,
        "bufFill" => BinaryOp::BufFill,
        "bufPush" => BinaryOp::BufPush,
        "bufExtend" => BinaryOp::BufExtend,
        _ => return None,
    };
    Some(op)
}

pub(super) fn match_ternary_op(word: &str) -> Option<TernaryOp> {
    let op = match word {
        "slice" => TernaryOp::Slice,
        "bufSet" => TernaryOp::BufSet,
        _ => return None,
    };
    Some(op)
}
