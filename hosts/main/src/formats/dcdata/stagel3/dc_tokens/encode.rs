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

//! AST -> Token Document Character (`DcChar` stream) encoder for StageL 3
//! (`.sl3`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::super::ast::{
    AnonRoutine, BlockItem, Comment, Expr, ImportTarget, Module, Param,
    RoutineDecl, StageLType, StructTypeRef, SymbolTarget, TestBlock, TestCase,
    TestExpected, TopDecl, TypedIntLit, parse_dc_shorthand,
};
use super::{
    BINARY_OPS, TERNARY_OPS, UNARY_OPS, format_dc_char_opt, lookup_op_dc,
};
use crate::DcChar;
use crate::dc::{
    DC_ASSIGN_SET, DC_BASE64_PADDING, DC_BEGIN_CODE_BLOCK, DC_BEGIN_IDENTIFIER,
    DC_BEGIN_LIST,
    DC_BEGIN_LITERAL, DC_BEGIN_MODULE, DC_BEGIN_POSITIONAL_STRUCT_DECL,
    DC_BEGIN_POSITIONAL_STRUCT_VALUE, DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_CALL,
    DC_BEGIN_ROUTINE_DECL, DC_BEGIN_SINGLE_LINE_COMMENT,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BEGIN_STAGEL_LIST,
    DC_BEGIN_TEST_BLOCK, DC_BEGIN_TEST_CASE, DC_BEGIN_TUPLE, DC_BEGIN_TYPE_DEF,
    DC_BEGIN_USE_IMPORT, DC_BITCAST_OP, DC_BOOLEAN_FALSE, DC_BOOLEAN_TRUE,
    DC_BREAK_LOOP, DC_CONTINUE_LOOP, DC_CONVERT_OP, DC_DECLARE_CONST,
    DC_DECLARE_LET, DC_DECLARE_PUB, DC_EM3_MODULE_NAME, DC_EM3_MODULE_PATH,
    DC_ENCLOSING_ROUTINE, DC_END_CODE_BLOCK, DC_END_ENCAPSULATION_BINARY,
    DC_END_IDENTIFIER, DC_END_LIST, DC_END_LITERAL, DC_END_MODULE,
    DC_END_POSITIONAL_STRUCT_DECL, DC_END_POSITIONAL_STRUCT_VALUE,
    DC_END_ROUTINE, DC_END_ROUTINE_CALL, DC_END_ROUTINE_DECL,
    DC_END_SINGLE_LINE_COMMENT, DC_END_STAGEL_LIST, DC_END_TEST_BLOCK,
    DC_END_TEST_CASE, DC_END_TUPLE, DC_END_TYPE_DEF, DC_END_USE_IMPORT,
    DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM, DC_FAULT_TRAP, DC_FOR_EACH,
    DC_GET_POSITIONAL_FIELD_OP, DC_IF_CONDITIONAL, DC_LIST_ELEMENT_SEPARATOR,
    DC_NAMESPACE_DECL, DC_NEGATIVE, DC_NO_OP, DC_OPTIONAL_ABSENT,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_RETURN_ROUTINE, DC_ROUTINE_PARAM,
    DC_STAGE_L_INTERNAL_ITEM, DC_STAGEL_BUF_NEW, DC_STAGEL_BUF_TYPE,
    DC_STAGEL_LIST_TYPE, DC_START_ENCAPSULATION_BINARY, DC_TEST_EXPECTED_OUT,
    DC_TYPE_ANY, DC_TYPE_STRING, DC_TYPE_STRUCT, DC_TYPE_TUPLE,
    DC_TYPED_VALUE_REF, DC_USE_IMPORT_ITEM, DC_WHILE_LOOP,
    DC_WITH_POSITIONAL_FIELD_OP,
};
use crate::dc_number_minimal::{
    dc_base64_digit_to_char, u128_to_dc_number_chars,
};
use ctb_utilities::format_id::FormatId;
use std::collections::HashSet;

/// Encodes a parsed StageL 3 `Module` AST into a canonical Token Dc stream
/// matching the `em.csv` and `README-named-types.csv` syntax rules.
pub(super) fn encode_module_to_dc_tokens(
    module: &Module,
) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    push_module_tokens(&mut out, module)?;
    Ok(out)
}

/// Encodes a single top-level declaration (`TopDecl`) into its standalone
/// StageL 3 Token Dc stream for System-graph `Dc 611` storage.
pub(super) fn encode_top_decl_to_dc_tokens(
    decl: &TopDecl,
) -> Result<Vec<DcChar>> {
    ensure!(
        !matches!(decl, TopDecl::Comment(_)),
        "Standalone comment cannot be encoded as a top-level item decomposition"
    );
    let mut out = Vec::new();
    push_top_decl(&mut out, decl)?;
    Ok(out)
}

/// Encodes a semantic module namespace path into canonical `Dc 1963`
/// (`EM3 Module Path`) Token Dcs.
pub(super) fn encode_filepath_dc_tokens(
    segments: &[String],
) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    push_filepath(&mut out, segments)?;
    Ok(out)
}

/// Encodes a routine's pure anonymous executable decomposition (`Dc 2240..2241`),
/// omitting name, visibility, doc comments, and inline test blocks, and
/// rewriting direct unshadowed outer self-calls into `Dc 2242`
/// (`DC_ENCLOSING_ROUTINE`).
pub(super) fn encode_routine_decomp_to_dc_tokens(
    r: &RoutineDecl,
) -> Result<Vec<DcChar>> {
    let mut body = r.body.clone();
    let mut shadowed_routines = HashSet::new();
    rewrite_outer_self_calls_to_dc(
        &mut body,
        r.dc_id,
        &r.name,
        &mut shadowed_routines,
    );
    let anon = AnonRoutine {
        return_type: r.return_type.clone(),
        params: r.params.clone(),
        body,
        span: r.span,
    };
    let mut out = Vec::new();
    push_anon_routine(&mut out, &anon)?;
    Ok(out)
}

/// Encodes non-empty routine inline test blocks into a standalone
/// `Dc 2206..2207` Token Dc stream for `Dc 1942` (`Routine test suite`)
/// metadata storage.
pub(super) fn encode_test_suite_to_dc_tokens(
    tests: &[TestBlock],
) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    push_test_blocks(&mut out, tests)?;
    ensure!(
        !out.is_empty(),
        "Routine test suite must contain at least one test case"
    );
    Ok(out)
}

fn rewrite_outer_self_calls_to_dc(
    expr: &mut Expr,
    self_dc: Option<DcChar>,
    self_name: &str,
    shadowed_routines: &mut HashSet<String>,
) {
    match expr {
        // Do not descend into nested or inline routine bodies: inside them,
        // `Dc 2242` denotes the inner routine, not the outer routine.
        Expr::RoutineDecl(_) | Expr::AnonRoutine(_) => {}
        Expr::InlineCall { args, .. } => {
            for arg in args {
                rewrite_outer_self_calls_to_dc(
                    arg,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::Call { target, args, .. } => {
            let is_self = match (self_dc, &*target) {
                (Some(dc), SymbolTarget::Dc(t)) => *t == dc,
                (_, SymbolTarget::Ident(n)) => {
                    n == self_name && !shadowed_routines.contains(n.as_str())
                }
                _ => false,
            };
            if is_self {
                *target = SymbolTarget::Dc(DC_ENCLOSING_ROUTINE);
            }
            for arg in args {
                rewrite_outer_self_calls_to_dc(
                    arg,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::Block { stmts, .. } => {
            let mut newly_shadowed = Vec::new();
            for item in stmts.iter() {
                if let BlockItem::Expr(Expr::RoutineDecl(nr)) = item
                    && shadowed_routines.insert(nr.name.clone())
                {
                    newly_shadowed.push(nr.name.clone());
                }
            }
            for item in stmts {
                if let BlockItem::Expr(e) = item {
                    rewrite_outer_self_calls_to_dc(
                        e,
                        self_dc,
                        self_name,
                        shadowed_routines,
                    );
                }
            }
            for name in newly_shadowed {
                shadowed_routines.remove(&name);
            }
        }
        Expr::List { elements, .. } | Expr::TupleNew { elements, .. } => {
            for el in elements {
                rewrite_outer_self_calls_to_dc(
                    el,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::StructNew { fields, .. } => {
            for f in fields {
                rewrite_outer_self_calls_to_dc(
                    f,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::Field { base, .. }
        | Expr::BufNew { capacity: base, .. }
        | Expr::Const { value: base, .. }
        | Expr::Set { value: base, .. }
        | Expr::Unary { operand: base, .. }
        | Expr::Conv { expr: base, .. }
        | Expr::Bitcast { expr: base, .. } => {
            rewrite_outer_self_calls_to_dc(
                base,
                self_dc,
                self_name,
                shadowed_routines,
            );
        }
        Expr::Let { init, .. } => {
            if let Some(e) = init {
                rewrite_outer_self_calls_to_dc(
                    e,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::Return { value, .. } => {
            if let Some(e) = value {
                rewrite_outer_self_calls_to_dc(
                    e,
                    self_dc,
                    self_name,
                    shadowed_routines,
                );
            }
        }
        Expr::With { base, value, .. }
        | Expr::While {
            cond: base,
            body: value,
            ..
        }
        | Expr::ForEach {
            list: base,
            body: value,
            ..
        }
        | Expr::Binary {
            left: base,
            right: value,
            ..
        } => {
            rewrite_outer_self_calls_to_dc(
                base,
                self_dc,
                self_name,
                shadowed_routines,
            );
            rewrite_outer_self_calls_to_dc(
                value,
                self_dc,
                self_name,
                shadowed_routines,
            );
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        }
        | Expr::Ternary {
            first: cond,
            second: then_branch,
            third: else_branch,
            ..
        } => {
            rewrite_outer_self_calls_to_dc(
                cond,
                self_dc,
                self_name,
                shadowed_routines,
            );
            rewrite_outer_self_calls_to_dc(
                then_branch,
                self_dc,
                self_name,
                shadowed_routines,
            );
            rewrite_outer_self_calls_to_dc(
                else_branch,
                self_dc,
                self_name,
                shadowed_routines,
            );
        }
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. } => {}
    }
}

/// Encodes a StageL 3 static type into its canonical Token Dc sequence.
pub(super) fn encode_stagel_type_dc_tokens(
    ty: &StageLType,
) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    push_stagel_type(&mut out, ty)?;
    Ok(out)
}

fn push_module_tokens(out: &mut Vec<DcChar>, module: &Module) -> Result<()> {
    out.push(DC_BEGIN_MODULE);

    for comment in &module.leading_comments {
        push_comment(out, comment);
    }

    if let Some(ns_segs) = &module.namespace {
        out.push(DC_NAMESPACE_DECL);
        push_filepath(out, ns_segs)?;
    } else {
        out.push(DC_OPTIONAL_ABSENT);
    }

    for use_imp in &module.uses {
        for comment in &use_imp.comments_before {
            push_comment(out, comment);
        }
        out.push(DC_BEGIN_USE_IMPORT);
        push_filepath(out, &use_imp.path)?;
        for item in &use_imp.items {
            out.push(DC_USE_IMPORT_ITEM);
            match &item.target {
                ImportTarget::Name(n) => push_identifier(out, n)?,
                ImportTarget::Dc(dc) => push_atom_dc(out, *dc),
            }
            if let Some(alias) = &item.alias {
                push_identifier(out, alias)?;
            } else {
                out.push(DC_OPTIONAL_ABSENT);
            }
        }
        out.push(DC_END_USE_IMPORT);
    }

    for item in &module.items {
        push_top_decl(out, item)?;
    }

    out.push(DC_END_MODULE);
    Ok(())
}

fn push_bool(out: &mut Vec<DcChar>, val: bool) {
    out.push(if val {
        DC_BOOLEAN_TRUE
    } else {
        DC_BOOLEAN_FALSE
    });
}

fn push_symbol_target(
    out: &mut Vec<DcChar>,
    target: &SymbolTarget,
) -> Result<()> {
    match target {
        SymbolTarget::Ident(n) => push_identifier(out, n)?,
        SymbolTarget::Dc(dc) => push_atom_dc(out, *dc),
    }
    Ok(())
}

fn push_struct_ref(out: &mut Vec<DcChar>, r: &StructTypeRef) -> Result<()> {
    match r {
        StructTypeRef::Canonical {
            namespace: Some(ns),
            name,
        } if ns == "$dc" => {
            let dc = parse_dc_shorthand(name)?;
            push_atom_dc(out, dc);
        }
        StructTypeRef::Ident(n) | StructTypeRef::Canonical { name: n, .. } => {
            push_identifier(out, n)?;
        }
        StructTypeRef::Dc(dc) => push_atom_dc(out, *dc),
    }
    Ok(())
}

fn push_escaped_literal_frame(
    out: &mut Vec<DcChar>,
    type_dc: DcChar,
    payload: impl IntoIterator<Item = DcChar>,
) {
    out.push(DC_BEGIN_LITERAL);
    out.push(DC_BEGIN_TYPE_DEF);
    out.push(type_dc);
    out.push(DC_END_TYPE_DEF);
    for ch in payload {
        if ch == DC_END_LITERAL
            || ch == DC_ESCAPE
            || ch == DC_QUOTE_FOLLOWING_DC_AS_ATOM
        {
            out.push(DC_ESCAPE);
        }
        out.push(ch);
    }
    out.push(DC_END_LITERAL);
}

fn push_top_decl(out: &mut Vec<DcChar>, item: &TopDecl) -> Result<()> {
    match item {
        TopDecl::Struct(s) => {
            ensure!(
                !s.fields.is_empty(),
                "Positional struct '{}' must have at least one slot type",
                s.name
            );
            for comment in &s.comments_before {
                push_comment(out, comment);
            }
            if s.stagel_internal {
                out.push(DC_STAGE_L_INTERNAL_ITEM);
            }
            out.push(DC_BEGIN_POSITIONAL_STRUCT_DECL);
            push_bool(out, s.is_pub);
            push_optional_atom_dc(out, s.dc_id);
            if s.name.is_empty() && s.dc_id.is_some() {
                out.push(DC_OPTIONAL_ABSENT);
            } else {
                push_identifier(out, &s.name)?;
            }
            for fty in &s.fields {
                push_stagel_type(out, fty)?;
            }
            out.push(DC_END_POSITIONAL_STRUCT_DECL);
        }
        TopDecl::Value(val) => {
            for comment in &val.comments_before {
                push_comment(out, comment);
            }
            if val.stagel_internal {
                out.push(DC_STAGE_L_INTERNAL_ITEM);
            }
            out.push(if val.is_pub {
                DC_DECLARE_PUB
            } else {
                DC_DECLARE_CONST
            });
            push_optional_atom_dc(out, val.dc_id);
            push_stagel_type(out, &val.ty)?;
            if val.name.is_empty() && val.dc_id.is_some() {
                out.push(DC_OPTIONAL_ABSENT);
            } else {
                push_identifier(out, &val.name)?;
            }
            push_expr(out, &val.value)?;
        }
        TopDecl::Routine(r) => {
            push_routine(out, r)?;
        }
        TopDecl::Comment(c) => {
            push_comment(out, c);
        }
    }
    Ok(())
}

fn push_comment(out: &mut Vec<DcChar>, comment: &Comment) {
    out.push(if comment.inline {
        DC_BEGIN_SINGLE_LINE_COMMENT
    } else {
        DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
    });
    if comment.text.is_empty() {
        // `[^248 255]+` requires at least one character in the comment body.
        out.push(DcChar::from_char(' '));
    } else {
        for ch in comment.text.chars() {
            let dc = DcChar::from_char(ch);
            if dc == DC_END_SINGLE_LINE_COMMENT
                || dc == DC_ESCAPE
                || dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
            {
                out.push(DC_ESCAPE);
            }
            out.push(dc);
        }
    }
    out.push(DC_END_SINGLE_LINE_COMMENT);
}

fn push_atom_dc(out: &mut Vec<DcChar>, dc: DcChar) {
    if dc == DC_START_ENCAPSULATION_BINARY
        || dc == DC_ESCAPE
        || dc == DC_EVALUATE_VALUE_AS_ATOM
        || dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        out.push(DC_ESCAPE);
    }
    out.push(dc);
}

fn push_optional_atom_dc(out: &mut Vec<DcChar>, opt: Option<DcChar>) {
    match opt {
        Some(dc) => push_atom_dc(out, dc),
        None => out.push(DC_OPTIONAL_ABSENT),
    }
}

fn push_identifier(out: &mut Vec<DcChar>, name: &str) -> Result<()> {
    ensure!(!name.is_empty(), "StageL identifier must not be empty");
    out.push(DC_BEGIN_IDENTIFIER);
    for (idx, ch) in name.chars().enumerate() {
        let dc = DcChar::from_char(ch);
        if dc == DC_ESCAPE
            || dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
            || dc == DC_END_IDENTIFIER
            || (idx == 0 && (dc.is_format() || dc == DC_BEGIN_TYPE_DEF))
        {
            out.push(DC_ESCAPE);
        }
        out.push(dc);
    }
    out.push(DC_END_IDENTIFIER);
    Ok(())
}

fn push_filepath(out: &mut Vec<DcChar>, segments: &[String]) -> Result<()> {
    ensure!(
        !segments.is_empty(),
        "EM3 Module Path requires at least one segment"
    );

    out.push(DC_EM3_MODULE_PATH);
    out.push(DC_BEGIN_LIST);
    out.push(DC_BEGIN_TYPE_DEF);
    out.push(DC_TYPE_ANY);
    out.push(DC_END_TYPE_DEF);

    for (idx, seg) in segments.iter().enumerate() {
        ensure!(
            !seg.is_empty() && !seg.contains('/'),
            "Invalid EM3 Module Name segment '{seg}'"
        );
        if idx > 0 {
            out.push(DC_LIST_ELEMENT_SEPARATOR);
        }
        out.push(DC_EM3_MODULE_NAME);
        push_escaped_literal_frame(
            out,
            DC_TYPE_STRING,
            seg.chars().map(DcChar::from_char),
        );
    }

    out.push(DC_END_LIST);
    Ok(())
}

fn push_stagel_type(out: &mut Vec<DcChar>, ty: &StageLType) -> Result<()> {
    match ty {
        StageLType::B => out.push(format_dc_char_opt(FormatId::Boolean)?),
        StageLType::U8 => out.push(format_dc_char_opt(FormatId::U8)?),
        StageLType::I32 => out.push(format_dc_char_opt(FormatId::I32)?),
        StageLType::U32 => out.push(format_dc_char_opt(FormatId::U32)?),
        StageLType::I64 => out.push(format_dc_char_opt(FormatId::I64)?),
        StageLType::U64 => out.push(format_dc_char_opt(FormatId::U64)?),
        StageLType::Void => out.push(format_dc_char_opt(FormatId::Void)?),
        StageLType::Never => out.push(format_dc_char_opt(FormatId::Never)?),
        StageLType::List(inner) => {
            out.push(DC_STAGEL_LIST_TYPE);
            push_stagel_type(out, inner)?;
        }
        StageLType::Buf(inner) => {
            out.push(DC_STAGEL_BUF_TYPE);
            push_stagel_type(out, inner)?;
        }
        StageLType::Tuple(elems) => {
            out.push(DC_TYPE_TUPLE);
            out.push(DC_BEGIN_LIST);
            out.push(DC_BEGIN_TYPE_DEF);
            out.push(DC_TYPE_ANY);
            out.push(DC_END_TYPE_DEF);
            for (idx, el) in elems.iter().enumerate() {
                if idx > 0 {
                    out.push(DC_LIST_ELEMENT_SEPARATOR);
                }
                push_stagel_type(out, el)?;
            }
            out.push(DC_END_LIST);
        }
        StageLType::Struct(target) => {
            out.push(DC_TYPE_STRUCT);
            push_struct_ref(out, target)?;
        }
    }
    Ok(())
}

fn push_typed_int(out: &mut Vec<DcChar>, lit: &TypedIntLit) -> Result<()> {
    let (fmt, is_neg, mag): (FormatId, bool, u128) = match lit {
        TypedIntLit::U8(v) => (FormatId::U8, false, u128::from(*v)),
        TypedIntLit::U32(v) => (FormatId::U32, false, u128::from(*v)),
        TypedIntLit::U64(v) => (FormatId::U64, false, u128::from(*v)),
        TypedIntLit::I32(v) => {
            (FormatId::I32, *v < 0, u128::from(v.unsigned_abs()))
        }
        TypedIntLit::I64(v) => {
            (FormatId::I64, *v < 0, u128::from(v.unsigned_abs()))
        }
    };
    let mut num_chars = u128_to_dc_number_chars(mag);
    let fmt_dc = format_dc_char_opt(fmt)?;
    if let Some(slot) = num_chars.get_mut(1) {
        *slot = fmt_dc;
    }
    if is_neg {
        num_chars.insert(2, DC_NEGATIVE);
    }
    out.extend(num_chars);
    Ok(())
}

fn push_binary_bytes(out: &mut Vec<DcChar>, bytes: &[u8]) -> Result<()> {
    out.push(DC_START_ENCAPSULATION_BINARY);
    let len_u128 = u128::try_from(bytes.len())
        .context("Byte literal length exceeds u128")?;
    out.extend(u128_to_dc_number_chars(len_u128));

    for chunk in bytes.chunks(3) {
        match *chunk {
            [b0, b1, b2] => {
                out.push(dc_base64_digit_to_char(b0 >> 2));
                out.push(dc_base64_digit_to_char(
                    ((b0 & 0x03) << 4) | (b1 >> 4),
                ));
                out.push(dc_base64_digit_to_char(
                    ((b1 & 0x0F) << 2) | (b2 >> 6),
                ));
                out.push(dc_base64_digit_to_char(b2 & 0x3F));
            }
            [b0, b1] => {
                out.push(dc_base64_digit_to_char(b0 >> 2));
                out.push(dc_base64_digit_to_char(
                    ((b0 & 0x03) << 4) | (b1 >> 4),
                ));
                out.push(dc_base64_digit_to_char((b1 & 0x0F) << 2));
                out.push(DC_BASE64_PADDING);
            }
            [b0] => {
                out.push(dc_base64_digit_to_char(b0 >> 2));
                out.push(dc_base64_digit_to_char((b0 & 0x03) << 4));
                out.push(DC_BASE64_PADDING);
                out.push(DC_BASE64_PADDING);
            }
            _ => {}
        }
    }
    out.push(DC_END_ENCAPSULATION_BINARY);
    Ok(())
}

fn push_test_blocks(out: &mut Vec<DcChar>, tests: &[TestBlock]) -> Result<()> {
    let all_cases: Vec<&TestCase> =
        tests.iter().flat_map(|tb| tb.cases.iter()).collect();
    if all_cases.is_empty() {
        return Ok(());
    }
    out.push(DC_BEGIN_TEST_BLOCK);
    for tc in all_cases {
        out.push(DC_BEGIN_TEST_CASE);
        for inp in &tc.inputs {
            push_expr(out, inp)?;
        }
        out.push(DC_TEST_EXPECTED_OUT);
        match &tc.expected {
            TestExpected::Expr(e) => push_expr(out, e)?,
            TestExpected::Fault(_) => out.push(DC_FAULT_TRAP),
            TestExpected::Void(_) => out.push(DC_OPTIONAL_ABSENT),
        }
        out.push(DC_END_TEST_CASE);
    }
    out.push(DC_END_TEST_BLOCK);
    Ok(())
}

fn push_routine_params(out: &mut Vec<DcChar>, params: &[Param]) -> Result<()> {
    for p in params {
        out.push(DC_ROUTINE_PARAM);
        push_stagel_type(out, &p.ty)?;
        push_identifier(out, &p.name)?;
    }
    Ok(())
}

fn push_anon_routine(out: &mut Vec<DcChar>, r: &AnonRoutine) -> Result<()> {
    out.push(DC_BEGIN_ROUTINE);
    push_stagel_type(out, &r.return_type)?;
    push_routine_params(out, &r.params)?;
    push_expr(out, &r.body)?;
    out.push(DC_END_ROUTINE);
    Ok(())
}

fn push_routine(out: &mut Vec<DcChar>, r: &RoutineDecl) -> Result<()> {
    for comment in &r.comments_before {
        push_comment(out, comment);
    }
    if r.stagel_internal {
        out.push(DC_STAGE_L_INTERNAL_ITEM);
    }
    out.push(DC_BEGIN_ROUTINE_DECL);
    push_bool(out, r.is_pub);
    push_optional_atom_dc(out, r.dc_id);
    push_stagel_type(out, &r.return_type)?;
    push_identifier(out, &r.name)?;
    push_routine_params(out, &r.params)?;

    push_test_blocks(out, &r.tests)?;

    push_expr(out, &r.body)?;
    out.push(DC_END_ROUTINE_DECL);
    Ok(())
}

fn push_expr(out: &mut Vec<DcChar>, expr: &Expr) -> Result<()> {
    match expr {
        Expr::Bool { value, .. } => push_bool(out, *value),
        Expr::Int { value, .. } => push_typed_int(out, value)?,
        Expr::Bytes { value, .. } => push_binary_bytes(out, value)?,
        Expr::List {
            elem_ty, elements, ..
        } => {
            out.push(DC_BEGIN_STAGEL_LIST);
            push_stagel_type(out, elem_ty)?;
            for el in elements {
                push_expr(out, el)?;
            }
            out.push(DC_END_STAGEL_LIST);
        }
        Expr::TupleNew { elements, .. } => {
            out.push(DC_BEGIN_TUPLE);
            let len_u128 = u128::try_from(elements.len())
                .context("Tuple arity exceeds u128")?;
            out.extend(u128_to_dc_number_chars(len_u128));
            for (idx, el) in elements.iter().enumerate() {
                if idx > 0 {
                    out.push(DC_LIST_ELEMENT_SEPARATOR);
                }
                push_expr(out, el)?;
            }
            out.push(DC_END_TUPLE);
        }
        Expr::StructNew { target, fields, .. } => {
            ensure!(
                !fields.is_empty(),
                "Positional struct constructor must have at least one slot expression"
            );
            out.push(DC_BEGIN_POSITIONAL_STRUCT_VALUE);
            push_symbol_target(out, target)?;
            for f in fields {
                push_expr(out, f)?;
            }
            out.push(DC_END_POSITIONAL_STRUCT_VALUE);
        }
        Expr::Field { base, index, .. } => {
            out.push(DC_GET_POSITIONAL_FIELD_OP);
            push_expr(out, base)?;
            out.extend(u128_to_dc_number_chars(u128::from(*index)));
        }
        Expr::With {
            base, index, value, ..
        } => {
            out.push(DC_WITH_POSITIONAL_FIELD_OP);
            push_expr(out, base)?;
            out.extend(u128_to_dc_number_chars(u128::from(*index)));
            push_expr(out, value)?;
        }
        Expr::BufNew {
            elem_ty, capacity, ..
        } => {
            out.push(DC_STAGEL_BUF_NEW);
            push_stagel_type(out, elem_ty)?;
            push_expr(out, capacity)?;
        }
        Expr::ValueRef { ty, target, .. } => {
            out.push(DC_TYPED_VALUE_REF);
            match ty {
                Some(t) => push_stagel_type(out, t)?,
                None => out.push(DC_OPTIONAL_ABSENT),
            }
            push_symbol_target(out, target)?;
        }
        Expr::Let { ty, name, init, .. } => {
            out.push(DC_DECLARE_LET);
            push_stagel_type(out, ty)?;
            push_identifier(out, name)?;
            match init {
                Some(e) => push_expr(out, e)?,
                None => out.push(DC_OPTIONAL_ABSENT),
            }
        }
        Expr::Const {
            dc_id,
            ty,
            name,
            value,
            ..
        } => {
            out.push(DC_DECLARE_CONST);
            push_optional_atom_dc(out, *dc_id);
            push_stagel_type(out, ty)?;
            push_identifier(out, name)?;
            push_expr(out, value)?;
        }
        Expr::Set {
            ty, name, value, ..
        } => {
            out.push(DC_ASSIGN_SET);
            match ty {
                Some(t) => push_stagel_type(out, t)?,
                None => out.push(DC_OPTIONAL_ABSENT),
            }
            push_identifier(out, name)?;
            push_expr(out, value)?;
        }
        Expr::RoutineDecl(r) => push_routine(out, r)?,
        Expr::AnonRoutine(r) => push_anon_routine(out, r)?,
        Expr::InlineCall { routine, args, .. } => {
            out.push(DC_BEGIN_ROUTINE_CALL);
            push_anon_routine(out, routine)?;
            for arg in args {
                push_expr(out, arg)?;
            }
            out.push(DC_END_ROUTINE_CALL);
        }
        Expr::Call { target, args, .. } => {
            out.push(DC_BEGIN_ROUTINE_CALL);
            push_symbol_target(out, target)?;
            for arg in args {
                push_expr(out, arg)?;
            }
            out.push(DC_END_ROUTINE_CALL);
        }
        Expr::Block { stmts, .. } => {
            out.push(DC_BEGIN_CODE_BLOCK);
            for item in stmts {
                match item {
                    BlockItem::Expr(e) => push_expr(out, e)?,
                    BlockItem::Comment(c) => push_comment(out, c),
                }
            }
            out.push(DC_END_CODE_BLOCK);
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            out.push(DC_IF_CONDITIONAL);
            push_expr(out, cond)?;
            push_expr(out, then_branch)?;
            push_expr(out, else_branch)?;
        }
        Expr::While { cond, body, .. } => {
            out.push(DC_WHILE_LOOP);
            push_expr(out, cond)?;
            push_expr(out, body)?;
        }
        Expr::ForEach {
            elem_ty,
            elem_name,
            list,
            body,
            ..
        } => {
            out.push(DC_FOR_EACH);
            push_stagel_type(out, elem_ty)?;
            push_identifier(out, elem_name)?;
            push_expr(out, list)?;
            push_expr(out, body)?;
        }
        Expr::Break { .. } => out.push(DC_BREAK_LOOP),
        Expr::Continue { .. } => out.push(DC_CONTINUE_LOOP),
        Expr::Return { value, .. } => {
            out.push(DC_RETURN_ROUTINE);
            match value {
                Some(e) => push_expr(out, e)?,
                None => out.push(DC_OPTIONAL_ABSENT),
            }
        }
        Expr::Fault { .. } => out.push(DC_FAULT_TRAP),
        Expr::Nop { .. } => out.push(DC_NO_OP),
        Expr::Unary { op, operand, .. } => {
            out.push(lookup_op_dc(UNARY_OPS, op)?);
            push_expr(out, operand)?;
        }
        Expr::Binary {
            op, left, right, ..
        } => {
            out.push(lookup_op_dc(BINARY_OPS, op)?);
            push_expr(out, left)?;
            push_expr(out, right)?;
        }
        Expr::Ternary {
            op,
            first,
            second,
            third,
            ..
        } => {
            out.push(lookup_op_dc(TERNARY_OPS, op)?);
            push_expr(out, first)?;
            push_expr(out, second)?;
            push_expr(out, third)?;
        }
        Expr::Conv {
            expr, target_ty, ..
        } => {
            out.push(DC_CONVERT_OP);
            push_expr(out, expr)?;
            push_stagel_type(out, target_ty)?;
        }
        Expr::Bitcast {
            expr, target_ty, ..
        } => {
            out.push(DC_BITCAST_OP);
            push_expr(out, expr)?;
            push_stagel_type(out, target_ty)?;
        }
    }
    Ok(())
}
